// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1 — vòng lặp Wayland: `zwp_input_method_v2` (+ keyboard grab) và `zwp_virtual_keyboard_v1` (trả phím
//! không bị ăn cho app). Mọi quyết định gõ đến từ `textvn_session::Session` (G22); ở đây chỉ:
//! keycode → keysym (libxkbcommon) → `(vk, ch, mods)` (`textvn_session::xkb`) → `Session::event` →
//! `apply::Applier` → request giao thức. G8: không bao giờ log phím/chữ (chỉ trạng thái/lỗi).

use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use textvn_session::compose::ComposePolicy;
use textvn_session::xkb::{self as keys, ModState};
use textvn_session::{Caps, ResetKind, Session, SessionEvent, TimerId};
use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_keyboard, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_keyboard_grab_v2::{self, ZwpInputMethodKeyboardGrabV2},
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{self, ZwpInputMethodV2},
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};
use xkbcommon::xkb;

use crate::apply::{Applier, ImRequest};
use crate::selection::{self, SelectionOutcome};
use crate::tray::{self, TraySync};

/// WL-2: chu kỳ kiểm `state.json`/`config.json` (một `stat`) và nối lại khay khi mất kết nối.
const TRAY_TICK: Duration = Duration::from_secs(1);

/// WL-2: kết nối IPC tới khay (socket Unix, không chặn).
struct TraySock {
    stream: UnixStream,
    frames: textvn_ipc::client::FrameBuffer,
}

/// `zwp_text_input_v3.content_purpose.password` (8) — ô mật khẩu ⇒ session passthrough (S3).
const PURPOSE_PASSWORD: u32 = 8;
/// `zwp_text_input_v3.content_purpose.pin` (9).
const PURPOSE_PIN: u32 = 9;
/// `wl_keyboard.keymap_format.xkb_v1`.
const KEYMAP_FORMAT_XKB_V1: u32 = 1;

/// Năng lực input-method-v2 khai báo cho session.
fn caps() -> Caps {
    Caps {
        preedit: true,
        surrounding_text: true,
        delete_surrounding: true,
        inline_ghost: false,
        key_up_events: true,
        forward_key: true,
    }
}

/// Trạng thái double-buffer của `zwp_input_method_v2` (áp ở `done`).
#[derive(Default)]
struct Pending {
    active: Option<bool>,
    /// `surrounding_text(text, cursor, anchor)` — byte UTF-8.
    surrounding: Option<(String, u32, u32)>,
    purpose: Option<u32>,
}

struct Keymap {
    state: xkb::State,
}

struct State {
    im: ZwpInputMethodV2,
    vk: ZwpVirtualKeyboardV1,
    grab: Option<ZwpInputMethodKeyboardGrabV2>,
    serial: u32,
    pending: Pending,
    active: bool,
    session: Option<Session>,
    /// E233: mốc Enter của session vừa đóng — ô chat bỏ rồi trả con trỏ ngay sau khi gửi tin.
    enter_mark: textvn_session::reset::ResetTracker,
    applier: Applier,
    /// SEL-4b: surrounding text đầy đủ gần nhất (chữ, caret, anchor — byte) cho `Ctrl+Shift+F7`. Chỉ trong RAM (G8).
    surrounding: Option<(String, u32, u32)>,
    /// Ô mật khẩu/PIN (S3) — không bao giờ đọc vùng chọn.
    secure: bool,
    keymap: Option<Keymap>,
    vk_has_keymap: bool,
    xkb_ctx: xkb::Context,
    start: Instant,
    timers: Vec<(TimerId, Instant)>,
    /// Keycode đã trả cho app lúc nhấn ⇒ trả cả lúc nhả (và ngược lại: phím bị ăn thì nhả cũng ăn).
    forwarded: Vec<u32>,
    /// E124: config đầy đủ (engine + Trợ lý) — trước đây chỉ giữ `EngineOptions` ⇒ Trợ lý không bao giờ chạy.
    config: textvn_config::Config,
    unavailable: bool,
    /// WL-2: chế độ Việt/Anh + Trợ lý theo khay (`state.json` + IPC), đưa vào session bằng `SessionEvent::Ipc`.
    tray: TraySync,
    tray_sock: Option<TraySock>,
    tray_backoff: textvn_ipc::client::ReconnectBackoff,
    tray_reconnect_at: Instant,
    tray_tick_at: Instant,
}

fn open_emoji_browser() {
    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("textvn-settings")))
        .filter(|p| p.is_file());
    let mut cmd = match exe {
        Some(p) => std::process::Command::new(p),
        None => std::process::Command::new("textvn-settings"),
    };
    let _ = cmd
        .arg("--emoji")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

fn load_config() -> textvn_config::Config {
    // ENT-POLICY-1: người dùng + chính sách quản trị toàn máy (chưa có tệp ⇒ mặc định công ty).
    let user = textvn_config::config_path().and_then(|p| std::fs::read_to_string(p).ok());
    textvn_config::policy::effective_config(user.as_deref())
        .or_else(|_| textvn_config::policy::effective_config(None))
        .unwrap_or_default()
}

impl State {
    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    fn send(&mut self, reqs: Vec<ImRequest>, key: Option<(u32, u32, u32)>) {
        for r in reqs {
            match r {
                ImRequest::DeleteSurrounding { before, after } => {
                    self.im.delete_surrounding_text(before, after)
                }
                ImRequest::CommitString(t) => self.im.commit_string(t),
                ImRequest::SetPreedit {
                    text,
                    cursor_begin,
                    cursor_end,
                } => self.im.set_preedit_string(text, cursor_begin, cursor_end),
                ImRequest::Commit => self.im.commit(self.serial),
                ImRequest::ForwardKey => {
                    if let Some((time, code, state)) = key {
                        if self.vk_has_keymap {
                            self.vk.key(time, code, state);
                            if state == 1 {
                                self.forwarded.push(code);
                            }
                        }
                    }
                }
                ImRequest::TimerStart { id, ms } => {
                    self.timers.retain(|(t, _)| *t != id);
                    self.timers
                        .push((id, Instant::now() + Duration::from_millis(u64::from(ms))));
                }
                ImRequest::TimerCancel { id } => self.timers.retain(|(t, _)| *t != id),
                ImRequest::Ipc(m) => {
                    self.tray_send(&m);
                    if self.tray_sock.is_none() {
                        self.persist_math_ipc(&m);
                    }
                }
                ImRequest::Mode(vi_on) => self.mode_changed(vi_on),
                ImRequest::CaretLeft(steps) => {
                    if self.vk_has_keymap {
                        // evdev KEY_LEFT = 105 (<linux/input-event-codes.h>).
                        const EVDEV_KEY_LEFT: u32 = 105;
                        let t = self.now_ms() as u32;
                        for _ in 0..steps {
                            self.vk.key(t, EVDEV_KEY_LEFT, 1);
                            self.vk.key(t, EVDEV_KEY_LEFT, 0);
                        }
                    }
                }
                ImRequest::EmojiOpenBrowser => open_emoji_browser(),
                ImRequest::MathSmartPaste => self.perform_math_smart_paste(),
            }
        }
    }

    /// MATH-4 (G8/G22): đọc clipboard Wayland qua `wl-paste` có hạn cứng 250 ms (`poll` + `SIGKILL`)
    /// và fail-closed: BẮT BUỘC `wl-paste --list-types` trả về exit 0 và không chứa
    /// `x-kde-passwordManagerHint` trước khi đọc văn bản.
    fn perform_math_smart_paste(&mut self) {
        let Some(session) = self.session.as_mut() else {
            return;
        };
        const CLIP_TIMEOUT: Duration = Duration::from_millis(250);
        // Fail-closed: nếu --list-types thất bại, quá hạn hoặc có cờ mật khẩu → từ chối ngay.
        let Some(types_bytes) = run_cmd_bounded("wl-paste", &["--list-types"], 4096, CLIP_TIMEOUT)
        else {
            return;
        };
        let types = String::from_utf8_lossy(&types_bytes);
        if types.contains("x-kde-passwordManagerHint") {
            return;
        }
        let clip_bytes = run_cmd_bounded(
            "wl-paste",
            &["--no-newline", "--type", "text/plain;charset=utf-8"],
            65_536,
            CLIP_TIMEOUT,
        )
        .filter(|b| !b.is_empty())
        .or_else(|| run_cmd_bounded("wl-paste", &["--no-newline"], 65_536, CLIP_TIMEOUT))
        .filter(|b| !b.is_empty());
        let Some(clip_bytes) = clip_bytes else {
            return;
        };
        let Ok(clip) = std::str::from_utf8(&clip_bytes) else {
            return;
        };
        let Some(payload) = session.smart_paste_convert(clip) else {
            return;
        };
        if payload.text.is_empty() {
            return;
        }
        self.im.commit_string(payload.text);
        self.im.commit(self.serial);
    }

    // ---- WL-2: khay (state.json + IPC) ----

    /// Session đổi chế độ (phím tắt) ⇒ lưu `state.json` (hấp thụ lần ghi của chính mình) + báo khay — như
    /// `drive_op_mode` của IBus. Trạng thái do session quyết; ở đây chỉ lưu và báo.
    fn mode_changed(&mut self, vi_on: bool) {
        self.tray.local_vi(vi_on);
        if let Some(p) = textvn_config::textvn_file_path("state.json") {
            if tray::write_state_bool(&p, tray::STATE_KEY_VI, vi_on).is_ok() {
                self.tray.absorb_state_write(&p);
            }
        }
        self.tray_send(&textvn_ipc::Message::ToggleViEn {
            app_id: textvn_ipc::client::GLOBAL_APP_ID.to_owned(),
            enabled: vi_on,
        });
    }

    fn tray_send(&mut self, m: &textvn_ipc::Message) {
        let Some(sock) = self.tray_sock.as_mut() else {
            return;
        };
        let Ok(frame) = textvn_ipc::encode_frame(m) else {
            return;
        };
        if sock.stream.write_all(&frame).is_err() {
            self.tray_drop();
        }
    }

    /// MATH-2: khi Wayland chạy độc lập không có khay, lưu `ToggleMath`/`CycleMathMode` nguyên tử
    /// vào `config.json` để bền qua khởi động lại và các cửa sổ khác tự tải lại.
    fn persist_math_ipc(&self, m: &textvn_ipc::Message) {
        let (enabled, mode) = match m {
            textvn_ipc::Message::ToggleMath => {
                let Some(h) = self.session.as_ref().and_then(|s| s.host()) else {
                    return;
                };
                (Some(h.engine().options().math.enabled), None)
            }
            textvn_ipc::Message::CycleMathMode => {
                let Some(h) = self.session.as_ref().and_then(|s| s.host()) else {
                    return;
                };
                (None, Some(h.engine().options().math.output_mode))
            }
            _ => return,
        };
        if let Some(p) = textvn_config::config_path() {
            let _ = textvn_config::doc::persist_math_state(&p, enabled, mode);
        }
    }

    fn tray_drop(&mut self) {
        self.tray_sock = None;
        self.tray_reconnect_at = Instant::now() + self.tray_backoff.next_delay();
    }

    fn tray_connect(&mut self) {
        if self.tray_sock.is_some() || Instant::now() < self.tray_reconnect_at {
            return;
        }
        let env = |k: &str| std::env::var(k).ok();
        // SAFETY: getuid không lỗi, không đụng bộ nhớ.
        let uid = unsafe { libc::getuid() };
        let path = textvn_ipc::client::resolve_linux_socket_path(
            env("TEXTVN_IPC_SOCKET").as_deref(),
            env("XDG_RUNTIME_DIR").as_deref(),
            env("XDG_CONFIG_HOME").as_deref(),
            env("HOME").as_deref(),
            uid,
        );
        let Ok(mut stream) = UnixStream::connect(&path) else {
            self.tray_reconnect_at = Instant::now() + self.tray_backoff.next_delay();
            return;
        };
        if stream
            .write_all(&tray::handshake(std::process::id()))
            .is_err()
            || stream.set_nonblocking(true).is_err()
        {
            self.tray_reconnect_at = Instant::now() + self.tray_backoff.next_delay();
            return;
        }
        self.tray_backoff.reset();
        self.tray_sock = Some(TraySock {
            stream,
            frames: textvn_ipc::client::FrameBuffer::new(),
        });
        eprintln!("textvn-wayland-im: đã nối khay (IPC)");
    }

    /// Đọc mọi frame đang có từ khay; mất kết nối ⇒ hẹn nối lại.
    fn tray_read(&mut self) {
        let mut buf = [0u8; 4096];
        let mut msgs = Vec::new();
        let mut lost = false;
        if let Some(sock) = self.tray_sock.as_mut() {
            loop {
                match sock.stream.read(&mut buf) {
                    Ok(0) => {
                        lost = true;
                        break;
                    }
                    Ok(n) => sock.frames.push(&buf[..n]),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => {
                        lost = true;
                        break;
                    }
                }
            }
            loop {
                match sock.frames.next_frame() {
                    Ok(Some(m)) => msgs.push(m),
                    Ok(None) => break,
                    Err(_) => {
                        lost = true;
                        break;
                    }
                }
            }
        }
        if lost {
            self.tray_drop();
        }
        let mut reload = false;
        for m in &msgs {
            reload |= self.tray.apply_ipc(m);
        }
        if reload {
            self.reload_config();
        }
        self.tray_feed();
    }

    /// Chu kỳ chậm: `state.json` / `config.json` đổi (bảng cài đặt, khay không chạy) + nối lại khay.
    fn tray_tick(&mut self) {
        let now = Instant::now();
        if now < self.tray_tick_at {
            return;
        }
        self.tray_tick_at = now + TRAY_TICK;
        self.tray_poll_files();
        self.tray_connect();
    }

    fn tray_poll_files(&mut self) {
        if let Some(p) = textvn_config::textvn_file_path("state.json") {
            self.tray.poll_state(&p);
        }
        if let Some(p) = textvn_config::config_path() {
            if self.tray.poll_config(&p) {
                self.reload_config();
            }
        }
        self.tray_feed();
    }

    fn reload_config(&mut self) {
        self.config = load_config();
        if let Some(s) = self.session.as_mut() {
            // E124: engine + Trợ lý từ MỘT config.
            s.configure(self.config.clone());
        }
    }

    /// Đưa phần trạng thái khay ĐỔI vào session (session quyết định chế độ & Trợ lý).
    fn tray_feed(&mut self) {
        if self.session.is_none() {
            return;
        }
        for m in self.tray.session_events() {
            self.feed(SessionEvent::Ipc(m), None);
        }
    }

    fn feed(&mut self, ev: SessionEvent<'_>, key: Option<(u32, u32, u32)>) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let cmds = s.event(ev);
        let reqs = self.applier.apply(cmds.as_slice());
        self.send(reqs, key);
    }

    fn on_done(&mut self, qh: &QueueHandle<Self>) {
        self.serial = self.serial.wrapping_add(1);
        let p = std::mem::take(&mut self.pending);
        if let Some(active) = p.active {
            if active && !self.active {
                self.active = true;
                self.applier = Applier::new();
                // E124: engine + Trợ lý từ MỘT config (`Session::with_config`) — bật Mode 2 / Ctrl+Space trên Wayland.
                let mut s = Session::with_config(caps(), ComposePolicy::LINUX, self.config.clone());
                // E173: input-method-v2 chưa có popup emoji inline trên wlroots — tắt để phím ↑/↓/Esc/Tab đi tiếp.
                s.set_inline_emoji_supported(false);
                // LOOP-1: kiểm câu lúc dừng gõ chạy ở đường chậm (`run_idle`), không trong đường phím.
                s.set_idle_poll(true);
                // SF-22: `surrounding_text` của input-method-v2 đến bất đồng bộ (sau `done`) ⇒ session giữ mô hình chữ
                // trước caret (D12 của Trợ lý Mode 2 / hoàn tác / Ctrl+Space) — trước đây Wayland không báo gì.
                s.set_doc_model(true);
                let secure = matches!(p.purpose, Some(PURPOSE_PASSWORD | PURPOSE_PIN));
                self.secure = secure;
                self.surrounding = None;
                s.restore_enter_mark(self.enter_mark);
                let _ = s.event(SessionEvent::FocusIn {
                    app_id: "",
                    field_role: 0,
                    secure,
                    terminal: false,
                    now_ms: self.now_ms(),
                });
                self.session = Some(s);
                // WL-2: session mới ⇒ theo khay ngay (state.json mới nhất + trạng thái IPC đã biết).
                self.tray.session_reset();
                self.tray_poll_files();
                if self.grab.is_none() {
                    self.grab = Some(self.im.grab_keyboard(qh, ()));
                }
            } else if !active && self.active {
                self.feed(SessionEvent::FocusOut, None);
                self.active = false;
                if let Some(s) = self.session.take() {
                    self.enter_mark = s.enter_mark();
                }
                self.surrounding = None;
                self.secure = false;
                self.timers.clear();
                if let Some(g) = self.grab.take() {
                    g.release();
                }
            }
        }
        if let Some(purpose) = p.purpose {
            self.secure = matches!(purpose, PURPOSE_PASSWORD | PURPOSE_PIN);
        }
        if let Some((text, cursor, anchor)) = p.surrounding {
            self.applier.set_surrounding(&text, cursor);
            self.surrounding = Some((text.clone(), cursor, anchor));
            // SF-22: nền mô hình chữ trước caret của session (cùng chuỗi đã cắt tại caret).
            if let Some(before) = self.applier.surrounding_before().map(str::to_owned) {
                self.feed(SessionEvent::Surrounding { before: &before }, None);
            }
        }
    }

    fn on_key(&mut self, time: u32, code: u32, pressed: bool) {
        let Some(km) = self.keymap.as_ref() else {
            return;
        };
        let keysym = km.state.key_get_one_sym(xkb::Keycode::new(code + 8)).raw();
        let mods = mod_state(&km.state).mods();
        let (vk, ch) = keys::key(keysym);
        let key = Some((time, code, u32::from(pressed)));
        let sel_hotkey =
            pressed && selection::is_selection_check_hotkey(keysym, mod_state(&km.state));
        // Nhả F7 không được forward vì lần nhấn chưa từng forward.
        if sel_hotkey && self.selection_check() {
            return;
        }
        if pressed {
            let now = self.now_ms();
            self.feed(
                SessionEvent::KeyDown {
                    vk,
                    ch,
                    mods,
                    now_ms: now,
                },
                key,
            );
        } else {
            let now = self.now_ms();
            let was_forwarded = self.forwarded.contains(&code);
            self.forwarded.retain(|c| *c != code);
            self.feed(
                SessionEvent::KeyUp {
                    vk,
                    mods,
                    now_ms: now,
                },
                None,
            );
            if was_forwarded && self.vk_has_keymap {
                self.vk.key(time, code, 0);
            }
        }
    }

    /// SEL-4b (P0-9 §3): `Ctrl+Shift+F7` — kiểm tra & sửa toàn vùng bôi đen, như IBus/Fcitx5
    /// (`perform_selection_check`). `true` = đã đọc được vùng chọn ⇒ ăn phím (kể cả khi văn bản sạch);
    /// `false` = Trợ lý tắt / ô mật khẩu / không có vùng chọn ⇒ phím đi tiếp như thường (fail-open).
    fn selection_check(&mut self) -> bool {
        // Đang soạn chữ (preedit) thì offset vùng chọn của client chưa ổn định ⇒ để phím đi tiếp.
        if self.secure || self.session.is_none() || self.applier.preedit_visible() {
            return false;
        }
        let (_, assist_on) = self.tray.effective();
        if !assist_on || self.config.assist.mode == textvn_config::AssistMode::Off {
            return false;
        }
        let Some((text, cursor, anchor)) = self.surrounding.as_ref() else {
            return false;
        };
        let outcome =
            selection::plan_selection_fix(text, *cursor, *anchor, self.config.auto_capitalize);
        let fix = match outcome {
            SelectionOutcome::NoSelection => return false,
            SelectionOutcome::Clean => return true,
            SelectionOutcome::Fixed(fix) => fix,
        };
        // Session quên từ vừa gõ trước khi văn bản bị thay (không còn preedit nên không sinh chữ).
        let now_ms = self.now_ms();
        self.feed(
            SessionEvent::Reset {
                kind: ResetKind::App,
                now_ms,
            },
            None,
        );
        self.send(fix.requests, None);
        // Văn bản đã đổi: chờ surrounding text mới của client, không dùng bản cũ cho lần bấm kế.
        self.surrounding = None;
        if let Some(h) = self.session.as_mut().and_then(|s| s.host_mut()) {
            // G19a: Dream RSI `sel_fixes`.
            h.engine_mut().note_sel_fixes(fix.fixes);
        }
        true
    }

    /// LOOP-1: đường chậm — chạy việc session đang chờ khi vòng lặp rảnh (sau khi đã xử lý hết sự kiện).
    fn run_idle(&mut self) {
        let now_ms = self.now_ms();
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if !s.idle_pending() {
            return;
        }
        let cmds = s.poll_idle(textvn_session::ASSIST_CHECK_COST_US, now_ms);
        let reqs = self.applier.apply(cmds.as_slice());
        self.send(reqs, None);
    }

    fn fire_timers(&mut self) {
        let now = Instant::now();
        let due: Vec<TimerId> = self
            .timers
            .iter()
            .filter(|(_, at)| *at <= now)
            .map(|(id, _)| *id)
            .collect();
        self.timers.retain(|(_, at)| *at > now);
        for id in due {
            let now_ms = self.now_ms();
            self.feed(SessionEvent::Timer { id, now_ms }, None);
        }
    }

    fn next_timeout_ms(&self) -> i32 {
        let now = Instant::now();
        self.timers
            .iter()
            .map(|(_, at)| *at)
            .chain(std::iter::once(self.tray_tick_at))
            .map(|at| at.saturating_duration_since(now).as_millis().min(60_000) as i32)
            .min()
            .unwrap_or(-1)
    }
}

fn mod_state(st: &xkb::State) -> ModState {
    let on = |name: &str| st.mod_name_is_active(name, xkb::STATE_MODS_EFFECTIVE);
    ModState {
        shift: on(xkb::MOD_NAME_SHIFT),
        ctrl: on(xkb::MOD_NAME_CTRL),
        alt: on(xkb::MOD_NAME_ALT),
        super_: on(xkb::MOD_NAME_LOGO),
        meta: false,
        caps: on(xkb::MOD_NAME_CAPS),
    }
}

/// Chạy bộ gõ tới khi compositor báo `unavailable` (đã có bộ gõ khác) hoặc mất kết nối.
pub fn run() -> Result<(), String> {
    let conn =
        Connection::connect_to_env().map_err(|e| format!("không kết nối được Wayland: {e}"))?;
    let (globals, mut queue): (_, EventQueue<State>) =
        registry_queue_init(&conn).map_err(|e| format!("registry: {e}"))?;
    let qh = queue.handle();
    let seat: wl_seat::WlSeat = globals
        .bind(&qh, 1..=7, ())
        .map_err(|e| format!("thiếu wl_seat: {e}"))?;
    let imm: ZwpInputMethodManagerV2 = globals.bind(&qh, 1..=1, ()).map_err(|e| {
        format!("compositor không có zwp_input_method_manager_v2 (cần wlroots): {e}")
    })?;
    let vkm: ZwpVirtualKeyboardManagerV1 = globals
        .bind(&qh, 1..=1, ())
        .map_err(|e| format!("compositor không có zwp_virtual_keyboard_manager_v1: {e}"))?;
    let im = imm.get_input_method(&seat, &qh, ());
    let vk = vkm.create_virtual_keyboard(&seat, &qh, ());
    let mut state = State {
        im,
        vk,
        grab: None,
        serial: 0,
        pending: Pending::default(),
        active: false,
        session: None,
        enter_mark: textvn_session::reset::ResetTracker::new(),
        applier: Applier::new(),
        surrounding: None,
        secure: false,
        keymap: None,
        vk_has_keymap: false,
        xkb_ctx: xkb::Context::new(xkb::CONTEXT_NO_FLAGS),
        start: Instant::now(),
        timers: Vec::new(),
        forwarded: Vec::new(),
        config: load_config(),
        unavailable: false,
        tray: TraySync::new(),
        tray_sock: None,
        tray_backoff: textvn_ipc::client::ReconnectBackoff::new(
            Duration::from_millis(500),
            Duration::from_secs(30),
        ),
        tray_reconnect_at: Instant::now(),
        tray_tick_at: Instant::now(),
    };
    eprintln!("textvn-wayland-im: sẵn sàng (input-method-v2)");
    while !state.unavailable {
        queue.flush().map_err(|e| format!("flush: {e}"))?;
        queue
            .dispatch_pending(&mut state)
            .map_err(|e| format!("dispatch: {e}"))?;
        if let Some(guard) = queue.prepare_read() {
            let fd = guard.connection_fd().as_raw_fd();
            // WL-2: chờ cả socket khay (nếu đang nối) cùng fd Wayland.
            let tray_fd = state.tray_sock.as_ref().map(|t| t.stream.as_raw_fd());
            let mut pfds = [
                libc::pollfd {
                    fd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: tray_fd.unwrap_or(-1),
                    events: libc::POLLIN,
                    revents: 0,
                },
            ];
            let nfds: libc::nfds_t = if tray_fd.is_some() { 2 } else { 1 };
            // SAFETY: mảng pollfd hợp lệ trên stack, các fd sống trong suốt lời gọi (guard giữ kết nối Wayland,
            // `state.tray_sock` giữ socket khay).
            let n = unsafe { libc::poll(pfds.as_mut_ptr(), nfds, state.next_timeout_ms()) };
            if n > 0 && pfds[0].revents != 0 {
                guard.read().map_err(|e| format!("đọc Wayland: {e}"))?;
            } else {
                drop(guard);
            }
            if n > 0 && tray_fd.is_some() && pfds[1].revents != 0 {
                state.tray_read();
            }
        }
        queue
            .dispatch_pending(&mut state)
            .map_err(|e| format!("dispatch: {e}"))?;
        state.fire_timers();
        state.tray_tick();
        state.run_idle();
    }
    Err("compositor báo bộ gõ không khả dụng (đã có input method khác)".into())
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(
        _: &mut Self,
        _: &wl_seat::WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpInputMethodManagerV2, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpInputMethodManagerV2,
        _: <ZwpInputMethodManagerV2 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpVirtualKeyboardManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpVirtualKeyboardManagerV1,
        _: <ZwpVirtualKeyboardManagerV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpVirtualKeyboardV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpVirtualKeyboardV1,
        _: <ZwpVirtualKeyboardV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpInputMethodV2, ()> for State {
    fn event(
        st: &mut Self,
        _: &ZwpInputMethodV2,
        event: zwp_input_method_v2::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        use zwp_input_method_v2::Event;
        match event {
            Event::Activate => st.pending.active = Some(true),
            Event::Deactivate => st.pending.active = Some(false),
            Event::SurroundingText {
                text,
                cursor,
                anchor,
            } => st.pending.surrounding = Some((text, cursor, anchor)),
            Event::ContentType { purpose, .. } => st.pending.purpose = Some(enum_u32(purpose)),
            Event::Done => st.on_done(qh),
            Event::Unavailable => st.unavailable = true,
            _ => {}
        }
    }
}

/// Enum chéo giao thức (`zwp_text_input_v3.content_purpose`) có thể sinh ra `WEnum<_>` hoặc `u32`.
fn enum_u32<T: Into<u32>>(v: WEnum<T>) -> u32 {
    match v {
        WEnum::Value(x) => x.into(),
        WEnum::Unknown(x) => x,
    }
}

impl Dispatch<ZwpInputMethodKeyboardGrabV2, ()> for State {
    fn event(
        st: &mut Self,
        _: &ZwpInputMethodKeyboardGrabV2,
        event: zwp_input_method_keyboard_grab_v2::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwp_input_method_keyboard_grab_v2::Event;
        match event {
            Event::Keymap { format, fd, size } => st.on_keymap(format, fd, size),
            Event::Key {
                time, key, state, ..
            } => {
                let pressed = matches!(state, WEnum::Value(wl_keyboard::KeyState::Pressed));
                st.on_key(time, key, pressed);
            }
            Event::Modifiers {
                mods_depressed,
                mods_latched,
                mods_locked,
                group,
                ..
            } => {
                if let Some(km) = st.keymap.as_mut() {
                    km.state
                        .update_mask(mods_depressed, mods_latched, mods_locked, 0, 0, group);
                }
                if st.vk_has_keymap {
                    st.vk
                        .modifiers(mods_depressed, mods_latched, mods_locked, group);
                }
            }
            _ => {}
        }
    }
}

impl State {
    fn on_keymap(&mut self, format: WEnum<wl_keyboard::KeymapFormat>, fd: OwnedFd, size: u32) {
        if !matches!(format, WEnum::Value(wl_keyboard::KeymapFormat::XkbV1)) {
            return;
        }
        // Bàn phím ảo dùng CÙNG keymap của bàn phím thật ⇒ phím trả lại cho app giữ nguyên layout.
        self.vk.keymap(KEYMAP_FORMAT_XKB_V1, fd.as_fd(), size);
        self.vk_has_keymap = true;
        // SAFETY: fd/size do compositor gửi theo giao thức wl_keyboard.keymap (xkb_v1, mmap được).
        let km = unsafe {
            xkb::Keymap::new_from_fd(
                &self.xkb_ctx,
                fd,
                size as usize,
                xkb::KEYMAP_FORMAT_TEXT_V1,
                xkb::KEYMAP_COMPILE_NO_FLAGS,
            )
        };
        match km {
            Ok(Some(km)) => {
                self.keymap = Some(Keymap {
                    state: xkb::State::new(&km),
                })
            }
            _ => eprintln!(
                "textvn-wayland-im: keymap không đọc được — bỏ qua phím tới khi có keymap mới"
            ),
        }
    }
}

/// MATH-4 (review PR #516 BLOCKER 1): chạy tiến trình phụ (`wl-paste`) với hạn cứng `timeout`
/// bằng `O_NONBLOCK` + `poll` + `SIGKILL` khi quá hạn hoặc vượt `max_bytes`, tránh treo/deadlock
/// khi chính ứng dụng đang focus giữ clipboard.
fn run_cmd_bounded(
    program: &str,
    args: &[&str],
    max_bytes: usize,
    timeout: Duration,
) -> Option<Vec<u8>> {
    use std::process::{Command, Stdio};
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let fd = stdout.as_raw_fd();
    // SAFETY: `fd` là descriptor pipe hợp lệ thuộc sở hữu của `stdout`.
    unsafe {
        let fl = libc::fcntl(fd, libc::F_GETFL);
        if fl >= 0 {
            let _ = libc::fcntl(fd, libc::F_SETFL, fl | libc::O_NONBLOCK);
        }
    }
    let deadline = Instant::now() + timeout;
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    let mut aborted = false;
    loop {
        let now = Instant::now();
        if now >= deadline {
            aborted = true;
            break;
        }
        let rem_ms = deadline
            .duration_since(now)
            .as_millis()
            .min(i32::MAX as u128) as i32;
        let mut pfd = libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: con trỏ `pfd` hợp lệ, nfds = 1.
        let pr = unsafe { libc::poll(&mut pfd, 1, rem_ms) };
        if pr < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            aborted = true;
            break;
        }
        if pr == 0 {
            aborted = true;
            break;
        }
        loop {
            match stdout.read(&mut buf) {
                Ok(0) => {
                    drop(stdout);
                    // Đợi tiến trình kết thúc trong phần thời gian còn lại.
                    loop {
                        match child.try_wait() {
                            Ok(Some(st)) => return st.success().then_some(out),
                            Ok(None) => {
                                if Instant::now() >= deadline {
                                    let _ = child.kill();
                                    let _ = child.wait();
                                    return None;
                                }
                                std::thread::sleep(Duration::from_millis(5));
                            }
                            Err(_) => {
                                let _ = child.kill();
                                let _ = child.wait();
                                return None;
                            }
                        }
                    }
                }
                Ok(n) => {
                    if out.len().saturating_add(n) > max_bytes {
                        aborted = true;
                        break;
                    }
                    out.extend_from_slice(&buf[..n]);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    aborted = true;
                    break;
                }
            }
        }
        if aborted {
            break;
        }
    }
    drop(stdout);
    let _ = child.kill();
    let _ = child.wait();
    None
}

#[cfg(test)]
mod clip_timeout_tests {
    use super::*;

    #[test]
    fn math4_run_cmd_bounded_kills_hanging_child_fast() {
        let start = Instant::now();
        let res = run_cmd_bounded("sleep", &["5"], 4096, Duration::from_millis(120));
        assert!(res.is_none(), "lệnh treo quá hạn phải bị huỷ");
        assert!(
            start.elapsed() < Duration::from_millis(1000),
            "phải kết thúc nhanh sau hạn 120ms, thực tế: {:?}",
            start.elapsed()
        );
    }
}
