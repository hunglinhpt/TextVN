// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn-hook.exe` — Process-isolated Low-Level Keyboard Hook adapter cho Windows (WIN-040..045).
//!
//! Vai trò: chế độ tương thích cho app không dùng được TSF (console cmd/pwsh, terminal cũ, game).
//! Chạy trong tiến trình độc lập, kết nối tới Tray qua IPC pipe, có watchdog heartbeat và orphan timeout (30s).
//! An toàn fail-open tuyệt đối: loop guard chống tự nuốt phím, latency timebox 2ms.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod assist_ui;

#[cfg(windows)]
mod hook_app {
    use std::cell::RefCell;
    use std::io::{Read, Write};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use crate::assist_ui::{self, AssistUi};
    use textvn_appdb::AppDb;
    use textvn_ffi::{ACTION_PASS, ACTION_REPLACE, ACTION_RESTORE, IME_FIELD_BODY};
    use textvn_field_detect::SecurityState;
    use textvn_ipc::{decode_exact_frame, encode_frame, Message, MAX_FRAME_BYTES};
    use textvn_session::assist::{is_typing_key, overlay_action_for, OverlayAction, PopupKind};
    use textvn_session::hook_assist::plan_fix_injection;
    use textvn_win_hook::rules::{
        dead_key_step, focus_event_is_popup_list, focus_event_keeps_word, hook_needs_reinstall,
        injection_allowed, letter_needs_unicode_pass, mouse_message_resets_word,
        native_edit_is_password, plan_injection, DeadKeyStep, InjectStep,
        EVENT_SYSTEM_DESKTOPSWITCH, HOOK_WATCHDOG_TICK_MS,
    };
    use textvn_win_hook::{
        caps_toggle_step, classify_origin_for_run, e2e_accept_injected, keyboard_state_for,
        CallbackDecision, EngineOutcome, HookEngine, HookMode, HookState, KeyEvent, KeyOrigin,
        E2E_ACCEPT_INJECTED_ENV, INJECT_TAG,
    };

    use windows::core::*;
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::{
        GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TokenIntegrityLevel,
        TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
    };
    use windows::Win32::System::Com::*;
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::System::Threading::*;
    use windows::Win32::UI::Accessibility::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::WindowsAndMessaging::*;

    /// Chỉ ghi khi cờ E2E bật (kiểm nguyên tử trước — đường thường không cấp phát, không khoá).
    macro_rules! e2e_diag {
        ($($arg:tt)*) => {
            if E2E_ACCEPT_INJECTED.load(Ordering::Relaxed) {
                e2e_diag_write(&format!($($arg)*));
            }
        };
    }

    /// Cờ bảo vệ chống đệ quy khi chính TextVN đang gọi `SendInput` (WIN-041).
    static IN_INJECTION: AtomicBool = AtomicBool::new(false);

    static CAPS_TOGGLED: AtomicBool = AtomicBool::new(false);
    static CAPS_HELD: AtomicBool = AtomicBool::new(false);

    static GLOBAL_ENABLED: AtomicBool = AtomicBool::new(true);
    static GLOBAL_MATH_ENABLED: AtomicBool = AtomicBool::new(false);
    static GLOBAL_MATH_ALTGR: AtomicBool = AtomicBool::new(false);
    static RELOAD_CONFIG_PENDING: AtomicBool = AtomicBool::new(false);
    pub static HOOK_MAIN_THREAD_ID: std::sync::atomic::AtomicU32 =
        std::sync::atomic::AtomicU32::new(0);
    /// E184: chỉ CI E2E bật (env [`E2E_ACCEPT_INJECTED_ENV`]) — đọc MỘT lần lúc khởi động.
    static E2E_ACCEPT_INJECTED: AtomicBool = AtomicBool::new(false);
    /// HK-01/HK-05: click chuột hoặc đổi desktop — phím kế tiếp phải bắt đầu từ mới.
    /// Callback chuột chỉ đặt cờ (không mượn `HOOK_CTX`, không làm chậm chuột).
    static WORD_RESET_PENDING: AtomicBool = AtomicBool::new(false);
    /// HK-11: tăng mỗi lần con trỏ có thể đã nhảy ngoài bàn phím (click, đổi desktop) — bảng gợi ý dựng trước đó
    /// không còn đúng chỗ.
    pub static CARET_SEQ: AtomicU32 = AtomicU32::new(0);
    /// HK-11: công tắc Trợ lý ở khay (D20), nhận qua IPC.
    static ASSIST_ON: AtomicBool = AtomicBool::new(true);
    /// HK-11: gợi ý đã chọn bằng Alt+1..3, chờ nhả Alt mới sửa (Alt còn giữ thì Backspace thành Alt+Backspace).
    /// 0 = không có, n = gợi ý thứ n.
    static ASSIST_PICK_WAIT_ALT: AtomicU32 = AtomicU32::new(0);
    /// HK-06: vừa có dead key của layout — phím ghép kế tiếp đi nguyên cho OS.
    static DEAD_KEY_ARMED: AtomicBool = AtomicBool::new(false);
    /// HK-03: giờ sự kiện (cùng đồng hồ `GetLastInputInfo`) mới nhất hook bàn phím/chuột nhận.
    static LAST_SEEN_INPUT: AtomicU32 = AtomicU32::new(0);
    static LAST_REINSTALL: AtomicU32 = AtomicU32::new(0);
    static HAS_REINSTALLED: AtomicBool = AtomicBool::new(false);
    /// HK-03: số lần đã tự cài lại hook (chẩn đoán, không chứa nội dung gõ — G8).
    static REINSTALL_COUNT: AtomicU32 = AtomicU32::new(0);
    /// HK-04: integrity của chính hook (đọc một lần).
    /// E184-b: tick lúc worker UIA bắt đầu probe hiện tại (0 = rảnh). App treo làm UIA chờ
    /// lâu: khi worker bận quá lâu, probe focus mới chạy ở thread riêng (không xếp hàng sau).
    static PROBE_BUSY_SINCE: AtomicU32 = AtomicU32::new(0);
    /// Chẩn đoán CHỈ khi cờ E2E bật: `%TEMP%\textvn-hook-e2e.log`, chỉ trạng thái/quyết định
    /// (thế hệ focus, integrity, lý do cho phím đi nguyên) — KHÔNG mã phím, không chữ (G8).
    static E2E_DIAG: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);
    static OWN_INTEGRITY: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    /// HK-03 (chỉ CI E2E): sự kiện tên `Local\TextVNHookE2EDropHooks` giả lập Windows gỡ hook.
    const E2E_DROP_EVENT: &str = r"Local\TextVNHookE2EDropHooks";

    fn sync_math_flags_from_json(json: &str) {
        if let Ok(cfg) = textvn_config::policy::effective_config(Some(json)) {
            GLOBAL_MATH_ENABLED.store(cfg.math.enabled, Ordering::Release);
            GLOBAL_MATH_ALTGR.store(cfg.math.altgr_enabled, Ordering::Release);
        }
    }

    #[derive(Clone, Copy)]
    struct FocusProbe {
        generation: u64,
        field_role: u32,
        security: SecurityState,
    }

    fn user_config_path() -> Option<std::path::PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(
            std::path::PathBuf::from(appdata)
                .join("TextVN")
                .join("config.json"),
        )
    }

    fn config_exists() -> bool {
        user_config_path().is_some_and(|p| p.exists())
    }

    fn load_user_config() -> Option<String> {
        std::fs::read_to_string(user_config_path()?).ok()
    }

    /// Cấu hình hiệu lực (gồm chính sách tổ chức) cho Trợ lý.
    fn assist_config(json: Option<&str>) -> textvn_config::Config {
        textvn_config::policy::effective_config(json).unwrap_or_default()
    }

    fn send_ipc_to_tray(msg: textvn_ipc::Message) {
        std::thread::spawn(move || {
            use std::io::Write;
            use textvn_ipc::encode_frame;
            for name in textvn_ipc::candidate_pipe_names() {
                if let Ok(mut stream) = textvn_ipc::pipe_client_options().open(&name) {
                    if let Ok(frame) = encode_frame(&msg) {
                        let _ = stream.write_all(&frame);
                        let _ = stream.flush();
                    }
                    break;
                }
            }
        });
    }

    /// Trạng thái Hook toàn cục trong thread hook của tiến trình.
    struct GlobalHookContext {
        engine: HookEngine,
        state: HookState,
        appdb: Option<AppDb>,
        hook_handle: HHOOK,
        /// HK-01: hook chuột cấp thấp (chỉ quan sát, không bao giờ nuốt).
        mouse_hook_handle: HHOOK,
        /// HK-03 (E2E): event giả lập Windows gỡ hook; `None` ngoài CI.
        e2e_drop_event: Option<HANDLE>,
        /// HK-04: được bơm vào cửa sổ foreground hiện tại không.
        inject_allowed: bool,
        start_time: Instant,
        current_hwnd: HWND,
        /// E220: ô giữ bàn phím lúc đổi focus gần nhất.
        current_focus: HWND,
        current_app_id: String,
        focus_probe_tx: Sender<FocusProbe>,
        /// E184-b: yêu cầu probe gửi cho worker UIA thường trực (COM + IUIAutomation tạo
        /// MỘT lần) — probe mỗi lần đổi focus chỉ còn GetFocusedElement + IsPassword.
        probe_req_tx: Sender<u64>,
        focus_probe_rx: Receiver<FocusProbe>,
        /// HK-11: luồng kiểm câu + bảng gợi ý; `None` = không tạo được (gõ vẫn bình thường).
        assist: Option<AssistUi>,
    }

    impl GlobalHookContext {
        /// Ẩn bảng gợi ý và huỷ hẹn kiểm câu.
        fn assist_hide(&self) {
            if let Some(a) = &self.assist {
                a.hide();
            }
        }
    }

    thread_local! {
        static HOOK_CTX: RefCell<Option<GlobalHookContext>> = const { RefCell::new(None) };
    }

    /// Entry point chính của `textvn-hook.exe`.
    pub fn run() -> Result<()> {
        let mutex_name_wide: Vec<u16> = r"Local\TextVNHookMutex"
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let mutex_handle = unsafe { CreateMutexW(None, true, PCWSTR(mutex_name_wide.as_ptr())) };
        let mutex = match mutex_handle {
            Ok(h) => h,
            Err(_) => return Ok(()),
        };
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            let _ = unsafe { CloseHandle(mutex) };
            return Ok(());
        }

        HOOK_MAIN_THREAD_ID.store(unsafe { GetCurrentThreadId() }, Ordering::Release);
        E2E_ACCEPT_INJECTED.store(
            e2e_accept_injected(std::env::var(E2E_ACCEPT_INJECTED_ENV).ok().as_deref()),
            Ordering::Release,
        );

        let now = Instant::now();
        let user_config = load_user_config();
        // E230: khởi động đúng lúc tệp đang bị giữ ⇒ đọc lại ở phím đầu tiên.
        RELOAD_CONFIG_PENDING.store(user_config.is_none() && config_exists(), Ordering::Release);
        let engine = if let Some(ref json) = user_config {
            sync_math_flags_from_json(json);
            HookEngine::new_with_config(json).unwrap_or_else(|_| HookEngine::new().unwrap())
        } else {
            HookEngine::new().unwrap()
        };

        // Hook is the usable fallback when the TSF TIP is not selected. The
        // pending security gate still blocks every key until native UIA has
        // classified the focused element; `Always` never bypasses that gate.
        let appdb = load_default_appdb();
        let state = HookState::new("unknown.exe", 0, HookMode::Always, Duration::ZERO);
        let (focus_probe_tx, focus_probe_rx) = mpsc::channel();
        let (probe_req_tx, probe_req_rx) = mpsc::channel::<u64>();
        {
            let tx = focus_probe_tx.clone();
            std::thread::spawn(move || run_probe_worker(probe_req_rx, tx));
        }

        HOOK_CTX.with(|cell| {
            if let Ok(mut b) = cell.try_borrow_mut() {
                *b = Some(GlobalHookContext {
                    engine,
                    state,
                    appdb,
                    hook_handle: HHOOK::default(),
                    mouse_hook_handle: HHOOK::default(),
                    e2e_drop_event: None,
                    inject_allowed: false,
                    start_time: now,
                    current_hwnd: HWND::default(),
                    current_focus: HWND::default(),
                    current_app_id: String::new(),
                    focus_probe_tx,
                    probe_req_tx,
                    focus_probe_rx,
                    assist: AssistUi::start(assist_config(user_config.as_deref())),
                });
            }
        });

        // Khởi tạo trạng thái Caps Lock ban đầu trước khi cài hook
        CAPS_TOGGLED.store(
            unsafe { (GetKeyState(VK_CAPITAL.0 as i32) & 1) != 0 },
            Ordering::Release,
        );

        OWN_INTEGRITY.get_or_init(own_integrity_level);

        // SAFETY: Cài đặt WH_KEYBOARD_LL hook trên desktop hiện tại
        let hook =
            unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), None, 0)? };
        // HK-01: hook chuột chỉ quan sát nút bấm. Thiếu được (fail-safe: như bản cũ).
        let mouse_hook =
            unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(low_level_mouse_proc), None, 0) }
                .unwrap_or_default();
        // HK-03 (CI): chỉ khi cờ E2E bật mới tạo event giả lập Windows gỡ hook.
        let e2e_drop_event = if E2E_ACCEPT_INJECTED.load(Ordering::Acquire) {
            let name: Vec<u16> = E2E_DROP_EVENT.encode_utf16().chain(Some(0)).collect();
            unsafe { CreateEventW(None, false, false, PCWSTR(name.as_ptr())) }.ok()
        } else {
            None
        };
        LAST_SEEN_INPUT.store(unsafe { GetTickCount() }, Ordering::Release);
        if E2E_ACCEPT_INJECTED.load(Ordering::Acquire) {
            if let Some(tmp) = std::env::var_os("TEMP") {
                let path = std::path::PathBuf::from(tmp).join("textvn-hook-e2e.log");
                if let Ok(f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                {
                    if let Ok(mut g) = E2E_DIAG.lock() {
                        *g = Some(f);
                    }
                }
            }
            e2e_diag!("start own_il={:?}", OWN_INTEGRITY.get());
        }

        HOOK_CTX.with(|cell| {
            if let Ok(mut b) = cell.try_borrow_mut() {
                if let Some(ctx) = b.as_mut() {
                    ctx.hook_handle = hook;
                    ctx.mouse_hook_handle = mouse_hook;
                    ctx.e2e_drop_event = e2e_drop_event;
                }
            }
        });
        // HK-03: watchdog trên chính thread hook (TimerProc chạy trong DispatchMessage).
        let watchdog =
            unsafe { SetTimer(None, 0, HOOK_WATCHDOG_TICK_MS, Some(hook_watchdog_proc)) };

        // E184: probe UIA lúc đổi cửa sổ/ô nhập (xem `focus_event_proc`). Thiếu được
        // (fail-safe): khi đó phím đầu tiên ở cửa sổ mới vẫn khởi động probe như cũ.
        let win_events: Vec<HWINEVENTHOOK> = [
            EVENT_SYSTEM_FOREGROUND,
            EVENT_OBJECT_FOCUS,
            EVENT_SYSTEM_DESKTOPSWITCH,
        ]
        .into_iter()
        .map(|ev| unsafe {
            SetWinEventHook(
                ev,
                ev,
                None,
                Some(focus_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        })
        .filter(|h| !h.is_invalid())
        .collect();
        // Cửa sổ đang có focus lúc hook khởi động.
        HOOK_CTX.with(|cell| {
            if let Ok(mut b) = cell.try_borrow_mut() {
                if let Some(ctx) = b.as_mut() {
                    refresh_focus(ctx, unsafe { GetForegroundWindow() }, false);
                }
            }
        });

        // Bắt đầu background thread quản lý IPC & Heartbeat watchdog (WIN-040)
        let running = Arc::new(AtomicBool::new(true));
        let running_clone = running.clone();
        let _ipc_thread = std::thread::spawn(move || {
            run_ipc_heartbeat_loop(running_clone);
        });

        // Message loop cho low-level hook thread
        let mut msg = MSG::default();
        // SAFETY: Standard Windows message pump
        unsafe {
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if msg.hwnd.is_invalid() && msg.message == assist_ui::WM_ASSIST_APPLY {
                    begin_apply(assist_ui::Pick::decode(msg.wParam.0), msg.lParam.0 != 0);
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        running.store(false, Ordering::Release);
        if watchdog != 0 {
            let _ = unsafe { KillTimer(None, watchdog) };
        }
        for h in win_events {
            // SAFETY: handle do SetWinEventHook trả về, gỡ đúng một lần.
            let _ = unsafe { UnhookWinEvent(h) };
        }

        // SAFETY: Dọn dẹp hook trước khi thoát
        HOOK_CTX.with(|cell| {
            if let Ok(mut b) = cell.try_borrow_mut() {
                if let Some(ctx) = b.take() {
                    if !ctx.hook_handle.is_invalid() {
                        let _ = unsafe { UnhookWindowsHookEx(ctx.hook_handle) };
                    }
                    if !ctx.mouse_hook_handle.is_invalid() {
                        let _ = unsafe { UnhookWindowsHookEx(ctx.mouse_hook_handle) };
                    }
                    if let Some(ev) = ctx.e2e_drop_event {
                        let _ = unsafe { CloseHandle(ev) };
                    }
                }
            }
        });

        let _ = unsafe { CloseHandle(mutex) };

        Ok(())
    }

    /// Callback xử lý phím hệ thống cấp thấp (WH_KEYBOARD_LL).
    /// Tuân thủ luật bất biến tại P1-2 §3 + S4/E267: timebox 2ms, loop guard, catch_unwind fail-open.
    unsafe extern "system" fn low_level_keyboard_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            low_level_keyboard_proc_inner(code, wparam, lparam)
        }))
        .unwrap_or_else(|_| CallNextHookEx(None, code, wparam, lparam))
    }

    unsafe fn low_level_keyboard_proc_inner(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code < 0 || lparam.0 == 0 {
            return CallNextHookEx(None, code, wparam, lparam);
        }

        let kbd = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        // HK-03: mọi sự kiện (cả phím tự bơm) chứng minh hook còn sống.
        LAST_SEEN_INPUT.store(kbd.time, Ordering::Release);

        // 1. Loop guard (E48): chỉ phím THẬT mới được vào engine. LLKHF_INJECTED là 0x10 (0x01 là
        // LLKHF_EXTENDED — bản cũ nhầm bit nên phím tự bơm tới callback SAU khi SendInput trả về
        // bị engine nuốt lại → `Tex`+`x` nhân đôi). Phím của TextVN còn mang dwExtraInfo = INJECT_TAG.
        if classify_origin_for_run(
            kbd.flags.0,
            kbd.dwExtraInfo,
            IN_INJECTION.load(Ordering::Acquire),
            E2E_ACCEPT_INJECTED.load(Ordering::Acquire),
        ) != KeyOrigin::Physical
        {
            return CallNextHookEx(None, code, wparam, lparam);
        }

        // Tự động nạp lại config nếu có thông báo từ IPC hoặc file thay đổi
        if RELOAD_CONFIG_PENDING.swap(false, Ordering::AcqRel) {
            if let Some(cfg) = load_user_config() {
                sync_math_flags_from_json(&cfg);
                HOOK_CTX.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(ctx) = b.as_mut() {
                            let _ = ctx.engine.reload_config(&cfg);
                            if let Some(a) = &ctx.assist {
                                a.configure(assist_config(Some(&cfg)));
                            }
                        }
                    }
                });
            } else if config_exists() {
                // E230: tệp đang bị phần mềm khác giữ ⇒ phím sau đọc lại, không bỏ lỡ cài đặt mới.
                RELOAD_CONFIG_PENDING.store(true, Ordering::Release);
            }
        }

        let vk = kbd.vkCode;
        let is_down = wparam.0 == WM_KEYDOWN as usize || wparam.0 == WM_SYSKEYDOWN as usize;
        let is_up = wparam.0 == WM_KEYUP as usize || wparam.0 == WM_SYSKEYUP as usize;

        if vk == VK_CAPITAL.0 as u32 && (is_down || is_up) {
            let (t, h) = caps_toggle_step(
                CAPS_TOGGLED.load(Ordering::Acquire),
                CAPS_HELD.load(Ordering::Acquire),
                vk,
                is_down,
            );
            CAPS_TOGGLED.store(t, Ordering::Release);
            CAPS_HELD.store(h, Ordering::Release);
        }

        // Ctrl + Shift (bật/tắt tiếng Việt): KHÔNG xử lý ở đây — bộ dò tap chỉ quan sát
        // trong tray (`tray/src/main.rs` `tray_ll_keyboard_proc`) đã nhận tổ hợp này ở mọi
        // app và phát StateUpdate cho hook. E184: hook từng gửi thêm `ToggleGlobal` qua
        // một kết nối pipe mới; tới tray chậm hơn cửa sổ chống trùng 250 ms là đổi HAI lần
        // (E2E: Ctrl+Shift → EN vẫn ra `á`).

        // 2. Chỉ xử lý khi key down (WM_KEYDOWN hoặc WM_SYSKEYDOWN)
        if !is_down {
            // HK-11: nhả Alt sau Alt+1..3 ⇒ sửa SAU khi sự kiện nhả đã tới app (tin xếp hàng, không sửa trong callback).
            if is_alt_vk(vk) {
                let pick = ASSIST_PICK_WAIT_ALT.swap(0, Ordering::AcqRel);
                if pick != 0 {
                    assist_ui::post_apply(assist_ui::Pick::One(pick as usize - 1), false);
                }
            }
            return CallNextHookEx(None, code, wparam, lparam);
        }
        let mods = get_active_modifiers();
        if assist_key(vk, mods) {
            return LRESULT(1);
        }

        // P11/E62/P12 hotkeys toàn cục trong chế độ Hook:
        // Ctrl+Shift+M = bật/tắt Math & Science; Ctrl+Alt+M = đổi chế độ Math; Ctrl+Alt+E = Emoji Picker.
        if vk == 0x4D && mods == (0x1 | 0x2) {
            reset_hook_engine();
            send_ipc_to_tray(Message::ToggleMath);
            return LRESULT(1);
        }
        if vk == 0x4D && mods == (0x2 | 0x4) {
            reset_hook_engine();
            send_ipc_to_tray(Message::CycleMathMode);
            return LRESULT(1);
        }
        if vk == 0x45 && mods == (0x2 | 0x4) {
            reset_hook_engine();
            send_ipc_to_tray(Message::OpenEmojiPicker);
            return LRESULT(1);
        }

        // Nếu cả tiếng Việt và Math & Science đều tắt, không can thiệp, chuyển ngay cho OS.
        let vi_enabled = GLOBAL_ENABLED.load(Ordering::Acquire);
        let math_enabled = GLOBAL_MATH_ENABLED.load(Ordering::Acquire);
        if !vi_enabled && !math_enabled {
            DEAD_KEY_ARMED.store(false, Ordering::Release);
            return CallNextHookEx(None, code, wparam, lparam);
        }

        // 3. Chord hệ thống (Ctrl, Alt, Win) -> PASS lập tức (B6).
        // Ngoại lệ: AltGr (Ctrl+Alt+<phím>) khi Math & Science + altgr_enabled bật.
        let is_math_altgr = math_enabled
            && GLOBAL_MATH_ALTGR.load(Ordering::Acquire)
            && ((mods & (0x2 | 0x4)) == (0x2 | 0x4))
            && ((mods & 0x8) == 0)
            && !is_modifier_vk(vk);
        let system_chord = (mods & (0x2 | 0x4 | 0x8)) != 0 && !is_math_altgr;
        if system_chord {
            if !is_modifier_vk(vk) {
                DEAD_KEY_ARMED.store(false, Ordering::Release);
                reset_hook_engine();
            }
            return CallNextHookEx(None, code, wparam, lparam);
        }

        // HK-06: dead key của layout (US-International, tiếng Pháp…). Phím dead key và
        // phím ghép ngay sau nó đi NGUYÊN cho OS (bơm Unicode thay phím ghép là mất `é`).
        let tr = translate_key(vk, kbd.scanCode);
        let (dead_step, armed) = dead_key_step(
            DEAD_KEY_ARMED.load(Ordering::Acquire),
            tr.count,
            is_modifier_vk(vk),
        );
        DEAD_KEY_ARMED.store(armed, Ordering::Release);
        if dead_step == DeadKeyStep::PassRaw {
            if !is_modifier_vk(vk) {
                reset_hook_engine();
            }
            return CallNextHookEx(None, code, wparam, lparam);
        }

        let mut outcome_to_inject = None;
        let mut consumed_silent = false;

        HOOK_CTX.with(|cell| {
            let Ok(mut borrow) = cell.try_borrow_mut() else {
                return;
            };
            let ctx = match borrow.as_mut() {
                Some(c) => c,
                None => return,
            };

            let start_cb = Instant::now();
            let _now_dur = ctx.start_time.elapsed();

            // Apply only UIA results that match the active focus generation.
            // A delayed worker result therefore cannot unlock a newer field.
            // HK-01/HK-05: click chuột / đổi desktop từ phím trước → con trỏ có thể đã nhảy.
            if WORD_RESET_PENDING.swap(false, Ordering::AcqRel) {
                ctx.engine.reset();
            }
            while let Ok(probe) = ctx.focus_probe_rx.try_recv() {
                let ok =
                    ctx.state
                        .publish_probe(probe.generation, probe.field_role, probe.security);
                e2e_diag!(
                    "probe gen={} sec={:?} ok={ok:?}",
                    probe.generation,
                    probe.security
                );
            }

            // Cập nhật foreground app nếu cửa sổ đổi (dự phòng: thường WinEvent đã làm
            // việc này ngay lúc đổi cửa sổ, trước phím đầu tiên).
            refresh_focus(ctx, GetForegroundWindow(), false);

            // HK-04: cửa sổ integrity cao hơn (app quyền quản trị) — UIPI chặn SendInput
            // không báo lỗi; nuốt phím là mất chữ. Phím đi nguyên.
            if !ctx.inject_allowed {
                e2e_diag!("key pass: integrity");
                ctx.engine.reset();
                return;
            }

            let ch = tr.ch;
            // Caps Lock: suy từ ký tự layout trả về (hoa mà không giữ Shift, hoặc ngược lại)
            // — trạng thái toggle đọc từ thread hook không đáng tin. Engine cần biết để
            // `VIEETJ` (Caps Lock) → `VIỆT` mà `USA` (Shift) vẫn là `USA`.
            let mods = mods | caps_lock_bit(ch, mods);
            let event = KeyEvent {
                key_down: true,
                injected: false,
                system_chord,
                vk,
                ch,
                mods,
            };

            // Kiểm tra quyết định từ Hook policy thuần
            if ctx.state.decide(event, ctx.appdb.as_ref()) != CallbackDecision::Process {
                let f = ctx.state.field_context();
                e2e_diag!("key pass: policy gen={} sec={:?}", f.generation, f.security);
                return;
            }

            let mut result = empty_ime_result();
            ctx.engine.set_context(&ctx.current_app_id, vi_enabled);
            let outcome = ctx
                .engine
                .process(&ctx.state, event, ctx.appdb.as_ref(), &mut result);

            let elapsed = start_cb.elapsed();
            if ctx.state.record_callback_duration(elapsed) == CallbackDecision::SelfDisabled {
                // Đã tốn quá budget liên tiếp: không inject outcome hiện hành;
                // caller forward key gốc và để watchdog/tray xử lý tiếp.
                outcome_to_inject = None;
                return;
            }

            // HK-11: câu sau phím này ⇒ hẹn kiểm khi dừng gõ (luồng khác kiểm + vẽ, phím không bị chậm).
            if vi_enabled && ASSIST_ON.load(Ordering::Acquire) && is_typing_key(vk, mods) {
                if let Some(a) = &ctx.assist {
                    a.typed(assist_ui::Typed {
                        sentence: ctx.engine.sentence_tail(),
                        app_id: ctx.current_app_id.clone(),
                        hwnd: ctx.current_hwnd.0 as isize,
                        caret_seq: CARET_SEQ.load(Ordering::Acquire),
                    });
                }
            }

            match outcome {
                EngineOutcome::Transform => outcome_to_inject = Some(result),
                EngineOutcome::Consumed => consumed_silent = true,
                // P8 (vòng 55): Pass trên letter thuần → vẫn nuốt + inject lại
                // chính ký tự gõ qua KEYEVENTF_UNICODE — chặn Windows VIE IME
                // bắt VK gốc dựng composition box (xung đột 2 bộ gõ trên
                // TSF-bypass apps: ô chữ nhật nhỏ/mũi tên xanh).
                // HK-07: chỉ khi layout/IME tiếng Việt của Windows đang bật ở cửa sổ đích.
                // Layout khác: giữ VK thật (game WASD, phím tắt một chữ, dead key).
                EngineOutcome::PassUnicode if !letter_needs_unicode_pass(tr.lang) => {}
                EngineOutcome::PassUnicode => {
                    let mut pass_result = result;
                    pass_result.action = ACTION_PASS;
                    pass_result.insert[0] = event.ch;
                    pass_result.insert_len = 1;
                    pass_result.delete_count = 0;
                    outcome_to_inject = Some(pass_result);
                }
                EngineOutcome::Pass => {}
            }
        });

        // E62: engine nuốt phím im lặng (vd. `` ` `` arm chord hoặc Esc huỷ chord).
        if consumed_silent {
            return LRESULT(1);
        }

        // 4. Nếu engine yêu cầu thay đổi ký tự -> nuốt phím gốc (return 1) và thực hiện inject
        if let Some(res) = outcome_to_inject {
            // Chỉ nuốt key gốc sau khi SendInput xác nhận đã gửi đủ event.
            // Nếu inject bị UIPI/partial failure, forward key gốc thay vì mất text —
            // và engine phải quên từ: nó đã tính như thể REPLACE đã tới app.
            if inject_engine_result(&res) {
                return LRESULT(1);
            }
            reset_hook_engine();
        }

        CallNextHookEx(None, code, wparam, lparam)
    }

    /// Bắt đầu một thế hệ focus mới và chạy UIA probe nền. `force` = focus đổi TRONG
    /// cùng cửa sổ (EVENT_OBJECT_FOCUS: ô thường → ô mật khẩu) — phải probe lại.
    fn refresh_focus(ctx: &mut GlobalHookContext, fg_hwnd: HWND, force: bool) {
        let same_window = fg_hwnd == ctx.current_hwnd;
        if same_window && !force {
            return;
        }
        let focus = keyboard_focus_of(fg_hwnd);
        let native = native_edit_password(focus);
        if focus_event_keeps_word(
            same_window && focus == ctx.current_focus,
            ctx.state.field_context().security == SecurityState::NonSecure,
            native,
        ) {
            e2e_diag!("focus same edit ignored");
            return;
        }
        // Từ đang gõ thuộc ô/cửa sổ cũ: giữ lại thì phím dấu đầu tiên ở chỗ mới gửi
        // Backspace xoá chữ của chỗ mới.
        ctx.engine.reset();
        ctx.assist_hide();
        if !same_window {
            ctx.current_hwnd = fg_hwnd;
            ctx.current_app_id = get_process_name_for_window(fg_hwnd);
            ctx.inject_allowed = injection_allowed(
                OWN_INTEGRITY.get().copied().flatten(),
                window_integrity_level(fg_hwnd),
            );
        }
        ctx.current_focus = focus;
        let gen = ctx.state.begin_focus(&ctx.current_app_id, 0);
        e2e_diag!(
            "focus gen={gen} force={force} app={} inject={}",
            ctx.current_app_id,
            ctx.inject_allowed
        );
        // E235: UI Automation có lúc mất gần một giây (ứng dụng vừa mở, máy chậm), và phím gõ trong lúc đó đi nguyên, từ
        // đầu tiên ra không dấu. Ô nhập chuẩn của Windows thì biết được ngay.
        if let Some(password) = native {
            let security = if password {
                SecurityState::Secure
            } else {
                SecurityState::NonSecure
            };
            ctx.state.publish_probe(gen, IME_FIELD_BODY, security);
            e2e_diag!("native gen={gen} sec={security:?}");
        }
        let busy = PROBE_BUSY_SINCE.load(Ordering::Acquire);
        let stuck = busy != 0
            && textvn_win_hook::rules::tick_diff(unsafe { GetTickCount() }, busy)
                > i64::from(textvn_win_hook::rules::PROBE_WORKER_STUCK_MS);
        if !stuck && ctx.probe_req_tx.send(gen).is_ok() {
            return;
        }
        // Worker chết (không bao giờ xảy ra bình thường): probe một lần như cũ.
        let tx = ctx.focus_probe_tx.clone();
        std::thread::spawn(move || {
            let (field_role, security) = probe_focused_element();
            let _ = tx.send(FocusProbe {
                generation: gen,
                field_role,
                security,
            });
        });
    }

    /// E235: ô `focus` có phải ô mật khẩu không, theo lớp và kiểu cửa sổ. Hai lời gọi này chỉ đọc bảng cửa sổ của Windows,
    /// không gửi thông điệp nên ứng dụng đang treo cũng không làm chậm phím.
    fn native_edit_password(focus: HWND) -> Option<bool> {
        if focus.is_invalid() {
            return None;
        }
        let mut class = [0u16; 128];
        // SAFETY: chỉ đọc tên lớp và kiểu của cửa sổ.
        let (n, style) = unsafe {
            (
                GetClassNameW(focus, &mut class).max(0) as usize,
                GetWindowLongW(focus, GWL_STYLE) as u32,
            )
        };
        native_edit_is_password(
            &String::from_utf16_lossy(&class[..n]).to_ascii_lowercase(),
            style,
        )
    }

    /// Ô đang giữ bàn phím trong cửa sổ `fg` (rỗng = không đọc được).
    fn keyboard_focus_of(fg: HWND) -> HWND {
        // SAFETY: chỉ đọc id luồng của cửa sổ.
        textvn_win_tsf::edit_session::gui_thread_info_of(unsafe {
            GetWindowThreadProcessId(fg, None)
        })
        .map(|i| i.hwndFocus)
        .unwrap_or_default()
    }

    /// E220: `hwnd` là danh sách gợi ý nổi của ứng dụng, ô đang gõ không đổi.
    fn is_popup_list_event(ctx: &GlobalHookContext, fg: HWND, hwnd: HWND) -> bool {
        if fg != ctx.current_hwnd || hwnd.is_invalid() || ctx.current_focus.is_invalid() {
            return false;
        }
        let focus = keyboard_focus_of(fg);
        let mut class = [0u16; 64];
        // SAFETY: chỉ đọc tên lớp và cửa sổ gốc.
        let (class, same_root) = unsafe {
            let n = GetClassNameW(hwnd, &mut class).max(0) as usize;
            (
                String::from_utf16_lossy(&class[..n]),
                GetAncestor(hwnd, GA_ROOT) == GetAncestor(focus, GA_ROOT),
            )
        };
        focus_event_is_popup_list(&class, same_root, focus == ctx.current_focus)
    }

    /// E184: probe UIA ngay khi đổi cửa sổ / đổi ô nhập (WinEvent out-of-context, giao
    /// trên chính thread hook khi bơm message) thay vì đợi phím đầu tiên — trước đây
    /// mọi phím gõ trong lúc probe chưa xong đều đi thẳng (`dduocj` ra nguyên văn ở
    /// từ đầu tiên sau khi chuyển cửa sổ).
    unsafe extern "system" fn focus_event_proc(
        _hook: HWINEVENTHOOK,
        event: u32,
        hwnd: HWND,
        _id_object: i32,
        _id_child: i32,
        _thread: u32,
        _time: u32,
    ) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if event == EVENT_SYSTEM_DESKTOPSWITCH {
                // HK-05: khoá máy / UAC / Ctrl+Alt+Del — phím gõ ở desktop kia hook không thấy.
                WORD_RESET_PENDING.store(true, Ordering::Release);
                CARET_SEQ.fetch_add(1, Ordering::AcqRel);
                DEAD_KEY_ARMED.store(false, Ordering::Release);
                return;
            }
            let fg = GetForegroundWindow();
            HOOK_CTX.with(|cell| {
                if let Ok(mut borrow) = cell.try_borrow_mut() {
                    if let Some(ctx) = borrow.as_mut() {
                        if event == EVENT_OBJECT_FOCUS && is_popup_list_event(ctx, fg, hwnd) {
                            e2e_diag!("focus popup-list ignored");
                            return;
                        }
                        refresh_focus(ctx, fg, event == EVENT_OBJECT_FOCUS);
                    }
                }
            });
        }));
    }

    fn reset_hook_engine() {
        HOOK_CTX.with(|cell| {
            if let Ok(mut borrow) = cell.try_borrow_mut() {
                if let Some(ctx) = borrow.as_mut() {
                    ctx.engine.reset();
                }
            }
        });
    }

    fn is_alt_vk(vk: u32) -> bool {
        matches!(VIRTUAL_KEY(vk as u16), VK_MENU | VK_LMENU | VK_RMENU)
    }

    /// HK-11: phím tác động lên bảng gợi ý (cùng luật [`overlay_action_for`] với TSF). `true` = nuốt phím.
    fn assist_key(vk: u32, mods: u32) -> bool {
        if is_modifier_vk(vk) {
            return false;
        }
        let action = overlay_action_for(vk, mods, PopupKind::Live);
        // Giữ phím số khi Alt chưa nhả: phím lặp không được lọt xuống app (Alt+1 = đổi tab ở trình duyệt).
        if ASSIST_PICK_WAIT_ALT.load(Ordering::Acquire) != 0 {
            if matches!(action, OverlayAction::Suggestion(_)) {
                return true;
            }
            ASSIST_PICK_WAIT_ALT.store(0, Ordering::Release);
        }
        let visible = assist_ui::panel_visible();
        match action {
            // Phím gõ: `typed` ẩn bảng và hẹn lại.
            OverlayAction::Keep => return false,
            OverlayAction::Suggestion(n) if visible && assist_ui::has_issue(n) => {
                ASSIST_PICK_WAIT_ALT.store(n as u32 + 1, Ordering::Release);
                mask_alt_release();
                return true;
            }
            _ => {}
        }
        // E254: không đánh thức luồng bảng ở mọi phím điều hướng/Enter toàn OS khi bảng đang ẩn
        // và không có lượt hẹn kiểm câu nào (nếu đang chờ hẹn thì vẫn phải gửi Hide để huỷ timer).
        if visible || assist_ui::has_pending() {
            HOOK_CTX.with(|cell| {
                if let Ok(borrow) = cell.try_borrow() {
                    if let Some(ctx) = borrow.as_ref() {
                        ctx.assist_hide();
                    }
                }
            });
        }
        visible && action == OverlayAction::Close
    }

    /// Alt bấm rồi nhả mà app không thấy phím nào ở giữa ⇒ app mở thanh menu. Gửi một phím không gán (0xE8) ở giữa.
    fn mask_alt_release() {
        const VK_UNASSIGNED: u16 = 0xE8;
        let _ = send_steps(&[InjectStep::Key {
            vk: VK_UNASSIGNED,
            extended: false,
        }]);
    }

    thread_local! {
        /// Gợi ý đang chờ phím bổ trợ nhả hẳn: (gợi ý, chọn bằng chuột, id timer, số lần còn thử).
        static APPLY_WAIT: std::cell::Cell<Option<(assist_ui::Pick, bool, usize, u32)>> =
            const { std::cell::Cell::new(None) };
    }

    /// Callback `WH_KEYBOARD_LL` chạy TRƯỚC khi Windows cập nhật trạng thái phím: tin "Alt đã nhả" tới đây có thể
    /// sớm hơn chính trạng thái nhả. Còn Ctrl/Alt/Win thì Backspace thành Alt+Backspace ⇒ chờ, không bỏ cuộc.
    fn modifiers_held() -> bool {
        const CTRL_ALT_WIN: u32 = 0x2 | 0x4 | 0x8;
        get_active_modifiers() & CTRL_ALT_WIN != 0
    }

    fn cancel_apply_wait() {
        if let Some((_, _, id, _)) = APPLY_WAIT.take() {
            // SAFETY: timer do chính luồng này đặt.
            let _ = unsafe { KillTimer(None, id) };
        }
    }

    fn begin_apply(pick: assist_ui::Pick, by_click: bool) {
        cancel_apply_wait();
        if !modifiers_held() {
            apply_assist(pick, by_click);
            return;
        }
        // SAFETY: timer luồng, gọi `apply_wait_proc` qua vòng lặp tin của luồng này.
        let id = unsafe {
            SetTimer(
                None,
                0,
                textvn_session::hook_assist::APPLY_WAIT_TICK_MS,
                Some(apply_wait_proc),
            )
        };
        if id != 0 {
            APPLY_WAIT.set(Some((
                pick,
                by_click,
                id,
                textvn_session::hook_assist::APPLY_WAIT_TICKS,
            )));
        }
    }

    unsafe extern "system" fn apply_wait_proc(_hwnd: HWND, _msg: u32, _id: usize, _time: u32) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let Some((pick, by_click, id, left)) = APPLY_WAIT.get() else {
                return;
            };
            if modifiers_held() {
                if left == 0 {
                    cancel_apply_wait();
                    e2e_diag!("assist apply: modifiers held");
                } else {
                    APPLY_WAIT.set(Some((pick, by_click, id, left - 1)));
                }
                return;
            }
            cancel_apply_wait();
            apply_assist(pick, by_click);
        }));
    }

    /// HK-11: áp gợi ý đã chọn. Chạy ở vòng lặp tin của luồng hook (chủ engine), không trong callback phím.
    fn apply_assist(pick: assist_ui::Pick, by_click: bool) {
        HOOK_CTX.with(|cell| {
            let Ok(mut borrow) = cell.try_borrow_mut() else {
                return;
            };
            let Some(ctx) = borrow.as_mut() else { return };
            let steps = (|| {
                if modifiers_held() || !ctx.inject_allowed {
                    return None;
                }
                // SAFETY: chỉ đọc cửa sổ foreground.
                let fg = unsafe { GetForegroundWindow() };
                if fg != ctx.current_hwnd {
                    e2e_diag!("assist apply: window changed");
                    return None;
                }
                let fix = assist_ui::plan(
                    pick,
                    fg.0 as isize,
                    // Cú click lên chính bảng gợi ý cũng đi qua hook chuột.
                    CARET_SEQ
                        .load(Ordering::Acquire)
                        .wrapping_sub(u32::from(by_click)),
                    &ctx.engine.sentence_tail(),
                    |t| ctx.engine.glyph_len(t),
                )?;
                plan_fix_injection(fix.delete_glyphs, &fix.replacement)
            })();
            ctx.assist_hide();
            let ok = steps.is_some_and(|s| send_steps(&s));
            e2e_diag!("assist apply ok={ok}");
            if ok {
                // Chữ trước con trỏ đã đổi ngoài tầm nhìn của engine.
                ctx.engine.reset();
            }
        });
    }

    fn is_modifier_vk(vk: u32) -> bool {
        matches!(
            VIRTUAL_KEY(vk as u16),
            VK_SHIFT
                | VK_LSHIFT
                | VK_RSHIFT
                | VK_CONTROL
                | VK_LCONTROL
                | VK_RCONTROL
                | VK_MENU
                | VK_LMENU
                | VK_RMENU
                | VK_LWIN
                | VK_RWIN
                | VK_CAPITAL
        )
    }

    /// Bơm phím thay thế qua SendInput với loop guard an toàn (WIN-042).
    fn inject_engine_result(result: &textvn_ffi::ime_result_v1) -> bool {
        let insert_len = (result.insert_len as usize).min(result.insert.len());
        // HK-02 + E62: kế hoạch thuần (`rules::plan_injection`) — ký tự đệm trước Backspace,
        // `\n` cuối = Enter thật, dịch con trỏ cho template Math.
        let plan = plan_injection(
            result.action == ACTION_REPLACE || result.action == ACTION_RESTORE,
            result.delete_count as usize,
            &result.insert[..insert_len],
            result.cursor_left as usize,
        );
        send_steps(&plan)
    }

    /// Gửi chuỗi phím trong MỘT lần `SendInput` (không phím nào của người dùng chen vào giữa).
    fn send_steps(plan: &[InjectStep]) -> bool {
        if plan.is_empty() {
            return false;
        }
        let mut inputs = Vec::with_capacity(plan.len() * 2);
        for step in plan {
            let (vk, scan, flags) = match *step {
                InjectStep::Key { vk, extended } => (
                    VIRTUAL_KEY(vk),
                    0u16,
                    if extended {
                        KEYEVENTF_EXTENDEDKEY
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    },
                ),
                InjectStep::Unicode(unit) => (VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE),
            };
            for up in [false, true] {
                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: vk,
                            wScan: scan,
                            dwFlags: if up { flags | KEYEVENTF_KEYUP } else { flags },
                            time: 0,
                            dwExtraInfo: INJECT_TAG,
                        },
                    },
                });
            }
        }

        IN_INJECTION.store(true, Ordering::Release);
        // SAFETY: inputs là mảng INPUT hợp lệ
        let sent_all = unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) as usize == inputs.len()
        };
        IN_INJECTION.store(false, Ordering::Release);
        sent_all
    }

    /// Chẩn đoán E2E của bảng gợi ý (chỉ số lượng — G8).
    pub fn e2e_note(line: &str) {
        e2e_diag!("{line}");
    }

    fn e2e_diag_write(line: &str) {
        if let Ok(mut g) = E2E_DIAG.lock() {
            if let Some(f) = g.as_mut() {
                let _ = writeln!(f, "{} {line}", unsafe { GetTickCount() });
            }
        }
    }

    /// HK-01: hook chuột cấp thấp — CHỈ quan sát. Nút bấm xuống (mọi nút, cả vùng
    /// non-client) đặt cờ bỏ từ; mọi sự kiện cập nhật nhịp sống cho watchdog HK-03.
    /// Không mượn `HOOK_CTX`, không IPC/IO: chuột không bao giờ bị làm chậm.
    unsafe extern "system" fn low_level_mouse_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if code >= 0 && lparam.0 != 0 {
                let ms = &*(lparam.0 as *const MSLLHOOKSTRUCT);
                LAST_SEEN_INPUT.store(ms.time, Ordering::Release);
                if mouse_message_resets_word(wparam.0 as u32) {
                    WORD_RESET_PENDING.store(true, Ordering::Release);
                    CARET_SEQ.fetch_add(1, Ordering::AcqRel);
                    DEAD_KEY_ARMED.store(false, Ordering::Release);
                }
            }
            CallNextHookEx(None, code, wparam, lparam)
        }))
        .unwrap_or_else(|_| CallNextHookEx(None, code, wparam, lparam))
    }

    /// HK-03: Windows gỡ hook cấp thấp ÂM THẦM khi callback quá `LowLevelHooksTimeout`
    /// (máy chậm, swap). Có input mới mà cả hai hook đều không thấy ⇒ cài lại cả hai.
    unsafe extern "system" fn hook_watchdog_proc(_hwnd: HWND, _msg: u32, _id: usize, _time: u32) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            hook_watchdog_proc_inner();
        }));
    }

    unsafe fn hook_watchdog_proc_inner() {
        HOOK_CTX.with(|cell| {
            let Ok(mut borrow) = cell.try_borrow_mut() else {
                return;
            };
            let Some(ctx) = borrow.as_mut() else {
                return;
            };
            // CI E2E: giả lập Windows gỡ hook bàn phím (không báo cho ai, như thật).
            if let Some(ev) = ctx.e2e_drop_event {
                if WaitForSingleObject(ev, 0) == WAIT_OBJECT_0 && !ctx.hook_handle.is_invalid() {
                    let _ = UnhookWindowsHookEx(ctx.hook_handle);
                    ctx.hook_handle = HHOOK::default();
                }
            }
            let mut lii = LASTINPUTINFO {
                cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                dwTime: 0,
            };
            if !GetLastInputInfo(&mut lii).as_bool() {
                return;
            }
            let now = GetTickCount();
            let last_reinstall = HAS_REINSTALLED
                .load(Ordering::Acquire)
                .then(|| LAST_REINSTALL.load(Ordering::Acquire));
            if !hook_needs_reinstall(
                lii.dwTime,
                LAST_SEEN_INPUT.load(Ordering::Acquire),
                now,
                last_reinstall,
            ) {
                return;
            }
            if !ctx.hook_handle.is_invalid() {
                let _ = UnhookWindowsHookEx(ctx.hook_handle);
            }
            if !ctx.mouse_hook_handle.is_invalid() {
                let _ = UnhookWindowsHookEx(ctx.mouse_hook_handle);
            }
            ctx.hook_handle =
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), None, 0)
                    .unwrap_or_default();
            ctx.mouse_hook_handle =
                SetWindowsHookExW(WH_MOUSE_LL, Some(low_level_mouse_proc), None, 0)
                    .unwrap_or_default();
            // Phím gõ trong lúc hook chết đã tới app nguyên văn: từ engine nhớ không còn đúng.
            ctx.engine.reset();
            DEAD_KEY_ARMED.store(false, Ordering::Release);
            LAST_SEEN_INPUT.store(lii.dwTime, Ordering::Release);
            LAST_REINSTALL.store(now, Ordering::Release);
            HAS_REINSTALLED.store(true, Ordering::Release);
            REINSTALL_COUNT.fetch_add(1, Ordering::AcqRel);
        });
    }

    /// HK-04: RID integrity của một token tiến trình.
    fn token_integrity(process: HANDLE) -> Option<u32> {
        let mut token = HANDLE::default();
        // SAFETY: handle tiến trình hợp lệ do caller mở; token đóng ngay sau khi đọc.
        unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()? };
        let mut buf = [0u8; 128];
        let mut needed = 0u32;
        let ok = unsafe {
            GetTokenInformation(
                token,
                TokenIntegrityLevel,
                Some(buf.as_mut_ptr().cast()),
                buf.len() as u32,
                &mut needed,
            )
        };
        let result = ok.ok().and_then(|_| {
            // SAFETY: GetTokenInformation thành công ghi TOKEN_MANDATORY_LABEL đầu buffer;
            // SID nằm trong cùng buffer (needed ≤ 128 với SID nhãn 1 sub-authority).
            unsafe {
                let label = &*(buf.as_ptr() as *const TOKEN_MANDATORY_LABEL);
                let sid = label.Label.Sid;
                let count = *GetSidSubAuthorityCount(sid);
                if count == 0 {
                    return None;
                }
                Some(*GetSidSubAuthority(sid, u32::from(count) - 1))
            }
        });
        let _ = unsafe { CloseHandle(token) };
        result
    }

    fn own_integrity_level() -> Option<u32> {
        token_integrity(unsafe { GetCurrentProcess() })
    }

    /// HK-04: integrity của tiến trình sở hữu cửa sổ; `None` khi không mở được token
    /// (chính là trường hợp app quyền quản trị với hook quyền thường).
    fn window_integrity_level(hwnd: HWND) -> Option<u32> {
        let mut pid = 0u32;
        unsafe {
            let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
        }
        if pid == 0 {
            return None;
        }
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
        let il = token_integrity(handle);
        let _ = unsafe { CloseHandle(handle) };
        il
    }

    /// `IME_MOD_CAPS` nếu chữ cái gõ ra có hoa/thường ngược với trạng thái Shift.
    fn caps_lock_bit(ch: u32, mods: u32) -> u32 {
        const MOD_SHIFT: u32 = 0x1;
        const MOD_CAPS: u32 = 0x20;
        match char::from_u32(ch) {
            Some(c) if c.is_alphabetic() && c.is_uppercase() != (mods & MOD_SHIFT != 0) => MOD_CAPS,
            _ => 0,
        }
    }

    fn get_active_modifiers() -> u32 {
        let mut mods = 0u32;
        // SAFETY: trạng thái phần cứng TỨC THỜI. `GetKeyState` đọc bảng của thread hook — trong
        // callback WH_KEYBOARD_LL bảng này chưa cập nhật phím vừa bấm → gõ nhanh `VN` mất hoa (E48).
        unsafe {
            if (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0 {
                mods |= 0x1;
            }
            if (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0 {
                mods |= 0x2;
            }
            if (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0 {
                mods |= 0x4;
            }
            if (GetAsyncKeyState(VK_LWIN.0 as i32) as u16 & 0x8000) != 0
                || (GetAsyncKeyState(VK_RWIN.0 as i32) as u16 & 0x8000) != 0
            {
                mods |= 0x8;
            }
        }
        mods
    }

    /// Kết quả dịch một phím theo layout của cửa sổ foreground.
    struct KeyTranslation {
        /// Giá trị trả của `ToUnicodeEx`: `< 0` = dead key (HK-06).
        count: i32,
        /// Ký tự in được (0 nếu phím không sinh ký tự đơn).
        ch: u32,
        /// LANGID của HKL foreground (HK-07).
        lang: u16,
    }

    /// VK → ký tự theo layout của cửa sổ foreground. `wFlags = 0x4`: không đổi
    /// trạng thái dead-key. Phím không sinh ký tự trả 0 — bản cũ trả `vk`, biến
    /// Delete thành '.', F1 thành 'p' và làm engine nuốt/biến đổi nhầm.
    fn translate_key(vk: u32, scan: u32) -> KeyTranslation {
        const TOUNICODE_NO_STATE_CHANGE: u32 = 0x4;
        let mut chars = [0u16; 8];
        // SAFETY: buffer cố định trên stack; HKL của thread sở hữu cửa sổ foreground. Bảng phím
        // dựng từ Shift THẬT + Caps tracking (không dùng GetKeyboardState — xem keyboard_state_for).
        let (count, hkl) = unsafe {
            let shift = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
            let caps = CAPS_TOGGLED.load(Ordering::Acquire);
            let kbd_state = keyboard_state_for(shift, caps);
            let fg_thread = GetWindowThreadProcessId(GetForegroundWindow(), None);
            let hkl = GetKeyboardLayout(fg_thread);
            (
                ToUnicodeEx(
                    vk,
                    scan,
                    &kbd_state,
                    &mut chars,
                    TOUNICODE_NO_STATE_CHANGE,
                    Some(hkl),
                ),
                hkl,
            )
        };
        let ch = if count == 1 && chars[0] >= 0x20 && chars[0] != 0x7F {
            u32::from(chars[0])
        } else {
            0
        };
        KeyTranslation {
            count,
            ch,
            lang: (hkl.0 as usize & 0xFFFF) as u16,
        }
    }

    fn get_process_name_for_window(hwnd: HWND) -> String {
        let mut pid = 0u32;
        // SAFETY: Lấy PID của cửa sổ
        unsafe {
            let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
        }
        if pid == 0 {
            return "unknown.exe".into();
        }

        // SAFETY: Mở process với quyền giới hạn để lấy image path
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) };
        let handle = match handle {
            Ok(h) => h,
            Err(_) => return "unknown.exe".into(),
        };

        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        // SAFETY: Query full process image name
        let success = unsafe {
            QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_FORMAT(0),
                PWSTR(buf.as_mut_ptr()),
                &mut size,
            )
        };
        let _ = unsafe { CloseHandle(handle) };

        if success.is_ok() && size > 0 {
            let full_path = String::from_utf16_lossy(&buf[..size as usize]);
            Path::new(&full_path)
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_else(|| "unknown.exe".into())
        } else {
            "unknown.exe".into()
        }
    }

    fn load_default_appdb() -> Option<AppDb> {
        let default_json = include_str!("../../../data/appdb.default.json");
        AppDb::parse(default_json).ok()
    }

    /// E184-b: worker UIA thường trực. Chỉ thế hệ focus MỚI NHẤT được probe (dồn yêu cầu):
    /// đổi focus liên tục không xếp hàng probe cũ. Không tạo được IUIAutomation thì mỗi yêu
    /// cầu dùng `probe_focused_element` (fail-safe như cũ).
    fn run_probe_worker(rx: Receiver<u64>, tx: Sender<FocusProbe>) {
        let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let automation: Option<IUIAutomation> = if com_ok {
            unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok() }
        } else {
            None
        };
        while let Ok(mut gen) = rx.recv() {
            while let Ok(newer) = rx.try_recv() {
                gen = newer;
            }
            PROBE_BUSY_SINCE.store(unsafe { GetTickCount() }.max(1), Ordering::Release);
            let (field_role, security) = match automation.as_ref() {
                Some(a) => probe_with(a),
                None => probe_focused_element(),
            };
            PROBE_BUSY_SINCE.store(0, Ordering::Release);
            if tx
                .send(FocusProbe {
                    generation: gen,
                    field_role,
                    security,
                })
                .is_err()
            {
                break;
            }
        }
        drop(automation);
        if com_ok {
            unsafe { CoUninitialize() };
        }
    }

    fn probe_with(automation: &IUIAutomation) -> (u32, SecurityState) {
        let r = (|| {
            let element = unsafe { automation.GetFocusedElement().ok()? };
            let is_password = unsafe { element.CurrentIsPassword().ok()? }.as_bool();
            Some(if is_password {
                (IME_FIELD_BODY, SecurityState::Secure)
            } else {
                (IME_FIELD_BODY, SecurityState::NonSecure)
            })
        })();
        r.unwrap_or((IME_FIELD_BODY, SecurityState::Unknown))
    }

    /// Query UIA off the keyboard-hook thread. On any COM/UIA failure this
    /// returns Unknown, which keeps the hook fail-open instead of risking a
    /// password field. UIA's IsPassword property is the security authority.
    fn probe_focused_element() -> (u32, SecurityState) {
        let initialized = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        if !initialized {
            return (IME_FIELD_BODY, SecurityState::Unknown);
        }
        let result = (|| {
            let automation: IUIAutomation =
                unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()? };
            let element = unsafe { automation.GetFocusedElement().ok()? };
            let is_password = unsafe { element.CurrentIsPassword().ok()? }.as_bool();
            Some(if is_password {
                (IME_FIELD_BODY, SecurityState::Secure)
            } else {
                (IME_FIELD_BODY, SecurityState::NonSecure)
            })
        })();
        unsafe { CoUninitialize() };
        result.unwrap_or((IME_FIELD_BODY, SecurityState::Unknown))
    }

    fn empty_ime_result() -> textvn_ffi::ime_result_v1 {
        textvn_ffi::ime_result_v1 {
            abi_version: textvn_ffi::IME_ABI_VERSION,
            action: ACTION_PASS,
            delete_count: 0,
            insert_len: 0,
            preedit_len: 0,
            cursor_left: 0,
            flags: 0,
            insert: [0; 64],
            preedit: [0; 64],
        }
    }

    /// Vòng lặp IPC Heartbeat: kết nối pipe tới Tray, nhận Snapshot, StateUpdate, ConfigReload, Shutdown (WIN-040).
    fn run_ipc_heartbeat_loop(running: Arc<AtomicBool>) {
        let pid = std::process::id();
        let mut last_tray_contact = Instant::now();
        while running.load(Ordering::Acquire) {
            let mut stream_opt = None;
            for name in textvn_ipc::candidate_pipe_names() {
                if let Ok(stream) = textvn_ipc::pipe_client_options().open(&name) {
                    stream_opt = Some(stream);
                    break;
                }
            }

            match stream_opt {
                Some(mut stream) => {
                    let hello = Message::Hello {
                        pid,
                        abi: textvn_ffi::IME_ABI_VERSION,
                        version: env!("CARGO_PKG_VERSION").into(),
                    };
                    if send_message(&mut stream, &hello).is_err() {
                        std::thread::sleep(Duration::from_millis(500));
                        continue;
                    }
                    last_tray_contact = Instant::now();

                    let sub = Message::Subscribe { pid };
                    if send_message(&mut stream, &sub).is_err() {
                        std::thread::sleep(Duration::from_millis(500));
                        continue;
                    }

                    while running.load(Ordering::Acquire) {
                        match read_next_message(&mut stream) {
                            Ok(msg) => match msg {
                                Message::ConfigReload { .. } => {
                                    RELOAD_CONFIG_PENDING.store(true, Ordering::Release);
                                }
                                Message::Snapshot { ref state, .. } => {
                                    last_tray_contact = Instant::now();
                                    if let Some(&enabled) = state.get("*") {
                                        GLOBAL_ENABLED.store(enabled, Ordering::Release);
                                    }
                                    ASSIST_ON.store(
                                        state
                                            .get(textvn_ipc::client::ASSIST_APP_ID)
                                            .copied()
                                            .unwrap_or(true),
                                        Ordering::Release,
                                    );
                                    // E200 audit: trạng thái Việt/Anh hook nhận (không mã phím — G8).
                                    e2e_diag!("ipc snapshot vi={:?}", state.get("*"));
                                    RELOAD_CONFIG_PENDING.store(true, Ordering::Release);
                                }
                                Message::StateUpdate {
                                    ref app_id,
                                    enabled,
                                    ..
                                } => {
                                    last_tray_contact = Instant::now();
                                    if app_id == "*" {
                                        GLOBAL_ENABLED.store(enabled, Ordering::Release);
                                        e2e_diag!("ipc state vi={enabled}");
                                    } else if app_id == textvn_ipc::client::ASSIST_APP_ID {
                                        ASSIST_ON.store(enabled, Ordering::Release);
                                    }
                                }
                                Message::Shutdown => {
                                    running.store(false, Ordering::Release);
                                    let tid = HOOK_MAIN_THREAD_ID.load(Ordering::Acquire);
                                    if tid != 0 {
                                        unsafe {
                                            let _ = PostThreadMessageW(
                                                tid,
                                                WM_QUIT,
                                                WPARAM(0),
                                                LPARAM(0),
                                            );
                                        }
                                    }
                                    return;
                                }
                                Message::Ping => {
                                    let pong = Message::Pong { uptime_ms: 0 };
                                    let _ = send_message(&mut stream, &pong);
                                }
                                _ => {}
                            },
                            Err(_) => {
                                // Mất kết nối hoặc tray đóng pipe
                                e2e_diag!("ipc lost");
                                break;
                            }
                        }
                    }
                }
                None => {
                    if last_tray_contact.elapsed() >= Duration::from_secs(30) {
                        // Không giữ low-level hook mồ côi sau khi tray đã dừng.
                        running.store(false, Ordering::Release);
                        let tid = HOOK_MAIN_THREAD_ID.load(Ordering::Acquire);
                        if tid != 0 {
                            unsafe {
                                let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
                            }
                        }
                        return;
                    }
                    // Pipe chưa sẵn sàng, ngủ một lát rồi thử lại
                    for _ in 0..10 {
                        if !running.load(Ordering::Acquire) {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(100));
                    }
                }
            }
        }
    }

    fn send_message<W: Write>(writer: &mut W, msg: &Message) -> std::io::Result<()> {
        let frame = encode_frame(msg)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{e:?}")))?;
        writer.write_all(&frame)?;
        writer.flush()?;
        Ok(())
    }

    fn read_next_message<R: Read>(reader: &mut R) -> std::io::Result<Message> {
        let mut len_buf = [0u8; 4];
        reader.read_exact(&mut len_buf)?;
        let length = u32::from_le_bytes(len_buf) as usize;
        if length > MAX_FRAME_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Frame oversize",
            ));
        }

        let mut frame = vec![0u8; 4 + length];
        frame[..4].copy_from_slice(&len_buf);
        reader.read_exact(&mut frame[4..])?;

        decode_exact_frame(&frame)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{e:?}")))
    }
}

fn main() {
    // E70: panic → panic.log trong thư mục log TextVN (không payload động — G8).
    textvn_config::crash::install_panic_hook("hook", env!("CARGO_PKG_VERSION"));
    #[cfg(windows)]
    {
        if let Err(e) = hook_app::run() {
            eprintln!("TextVN hook error: {e:?}");
            std::process::exit(1);
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("TextVN hook chỉ hỗ trợ trên hệ điều hành Windows.");
    }
}
