// SPDX-License-Identifier: GPL-3.0-or-later
//! Crate `textvn-tray` — Ứng dụng khay hệ thống, IPC server và điều phối runtime cho TextVN (Windows).
//!
//! Bao gồm các module chức năng:
//! - [`svc`]: Service layer in-process quản lý trạng thái (`state.json`) và cấu hình (`config.json`).
//! - [`ipc_server`]: Named Pipe server (pipe theo phiên + tên cũ `\\.\pipe\textvn-ipc-v1`), broadcast cấu hình và giám sát hook.
//! - [`menu`]: Menu ngữ cảnh khay hệ thống (9 mục chuẩn Win32).
//! - [`autostart`]: Quản lý registry key tự khởi động `HKCU\...\Run\TextVN` (per-user).
//! - [`store`] / `store_win` / [`package_bootstrap`]: kênh Microsoft Store (MSIX) —
//!   stage ra ngoài container, guard gỡ/cập nhật, dọn dẹp.

// Tray = Windows-only (P1-4): trên non-Windows chỉ build để gate CI --workspace,
// các item Win32 không có caller là bình thường — không phải dead code thật.
#![cfg_attr(not(windows), allow(dead_code))]

pub mod assist;
pub mod autostart;
pub mod conflict_notice;
pub mod diag_summary;
pub mod emoji_popup;
pub mod foreground;
pub mod hotkey;
pub mod icons;
pub mod ipc_server;
pub mod menu;
pub mod package_bootstrap;
#[cfg(all(test, windows))]
mod sandbox_e2e;
pub mod sandbox_mirror;
pub mod session_lock;
pub mod settings_dialog;
pub mod store;
#[cfg(windows)]
pub mod store_win;
pub mod style_merge;
pub mod svc;
pub mod ui_snapshot;
pub mod ui_strings_generated;

pub use autostart::{disable_autostart, enable_autostart, is_autostart_enabled};
pub use ipc_server::IpcServer;
pub use menu::TrayMenu;
pub use settings_dialog::show_settings_dialog;
pub use svc::{StateData, SvcManager};

use std::sync::atomic::AtomicIsize;
#[cfg(windows)]
use std::sync::atomic::Ordering;

pub static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
pub const WM_UPDATE_TRAY_STATE: u32 = 0x8000 + 2;
pub const WM_OPEN_SETTINGS: u32 = 0x8000 + 3;
pub const WM_REQUEST_EXIT: u32 = 0x8000 + 4;
/// Yêu cầu khởi động engine hook tương thích. Đây là hành động chủ động theo
/// phiên; bản TextVN chuẩn không tự chạy global keyboard hook.
pub const WM_START_COMPATIBILITY_HOOK: u32 = 0x8000 + 5;
/// LL hook của tray phát hiện Ctrl+Shift tap toàn cục → tray toggle + đổi icon.
pub const WM_TOGGLE_HOTKEY: u32 = 0x8000 + 6;
/// P12: yêu cầu mở cửa sổ Emoji Picker từ tray (hotkey `Ctrl+Alt+E` ở Hook/menu).
pub const WM_OPEN_EMOJI_PICKER: u32 = 0x8000 + 7;

/// Ghi chuỗi UTF-8 sang bộ đệm UTF-16 kèm null terminator.
#[cfg(windows)]
pub fn copy_to_wide_buf(buf: &mut [u16], s: &str) {
    let wide: Vec<u16> = s.encode_utf16().collect();
    let len = wide.len().min(buf.len().saturating_sub(1));
    buf[..len].copy_from_slice(&wide[..len]);
    buf[len] = 0;
}

pub const TRAY_ICON_UID: u32 = 100;

/// R2-138: nội dung nhắc sau khi nâng cấp. DLL bộ gõ (TSF TIP) nạp vào từng ứng
/// dụng lúc ứng dụng mở và không bao giờ được thay khi ứng dụng còn chạy — đo
/// thật: Zalo/VS Code mở từ hôm trước vẫn chạy bộ gõ 0.2.45 qua 3 lần nâng cấp,
/// chủ repo tưởng tính năng mới hỏng.
pub fn upgrade_notice(previous: &str, current: &str) -> (String, String) {
    (
        ui_strings_generated::ui_fmt(
            ui_strings_generated::UPGRADE_TITLE_WIN,
            &[("current", current)],
        ),
        ui_strings_generated::ui_fmt(
            ui_strings_generated::UPGRADE_BODY_WIN,
            &[("previous", previous)],
        ),
    )
}

/// Có cần nhắc mở lại ứng dụng không: chỉ khi bộ gõ được cài SAU lần khởi động
/// máy gần nhất (khởi động lại máy rồi thì mọi ứng dụng đã nạp bản mới).
pub fn needs_reopen_notice(
    installed_at: std::time::SystemTime,
    booted_at: std::time::SystemTime,
) -> bool {
    installed_at > booted_at
}

/// Hiển thị thông báo balloon / toast trên khay hệ thống (P4-2 · AS-023).
#[cfg(windows)]
pub fn show_tray_notification(title: &str, message: &str) {
    let hwnd = TRAY_HWND.load(Ordering::Acquire);
    if hwnd != 0 {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::Shell::{
            Shell_NotifyIconW, NIF_INFO, NIIF_INFO, NIM_MODIFY, NOTIFYICONDATAW,
        };
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: HWND(hwnd as *mut std::ffi::c_void),
            uID: TRAY_ICON_UID,
            uFlags: NIF_INFO,
            dwInfoFlags: NIIF_INFO,
            ..Default::default()
        };
        copy_to_wide_buf(&mut nid.szInfoTitle, title);
        copy_to_wide_buf(&mut nid.szInfo, message);
        let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
    }
}

#[cfg(not(windows))]
pub fn show_tray_notification(_title: &str, _message: &str) {}

/// Debounce chéo nguồn cho toggle Ctrl+Shift: một lần bấm tới tray qua HAI
/// đường (LL hook quan sát + TIP in-process gửi IPC) — nguồn đến sau trong
/// cửa sổ 250ms bị bỏ qua để không toggle đôi (E11). Menu/click chuột không
/// đi qua hàm này (hành động tường minh của người dùng).
/// E82 + G23 (sửa theo lớp): mọi test chạm chống dội toàn cục `LAST_GLOBAL_TOGGLE_MS` (qua IPC
/// `ToggleViEn{"*"}`/`ToggleGlobal`) giữ khoá này — hai test cùng binary không bao giờ chiếm cửa sổ
/// 250 ms của nhau (release-candidate 0.2.93 đỏ 2 lần vì đúng điều đó).
#[cfg(test)]
pub(crate) static GLOBAL_TOGGLE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub static LAST_GLOBAL_TOGGLE_MS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

/// E200 vòng 4 (luật TG-01): lần bấm Ctrl+Shift phải tới bộ gõ (hook/TSF) mà KHÔNG chờ luồng UI của khay.
/// Luồng UI có thể kẹt hàng trăm ms (Shell_NotifyIconW chờ Explorer, hộp thoại, timer) — CI đo được
/// 266 ms và ≥ 719 ms giữa lúc nhả Shift và lúc hook nhận trạng thái mới, nên chữ gõ ngay sau đó đi thô.
/// Worker này chạy đổi trạng thái + broadcast trên luồng riêng, theo ĐÚNG thứ tự và ĐÚNG số lần bấm
/// (không gộp: gộp hai lần bấm sẽ làm sai chẵn lẻ Việt/Anh). Luồng UI chỉ còn đổi biểu tượng.
pub struct ToggleWorker {
    tx: std::sync::Mutex<std::sync::mpsc::Sender<u32>>,
}

impl ToggleWorker {
    /// Dựng luồng worker; `apply(tap_time_ms)` chạy cho từng lần bấm đã claim, tuần tự.
    pub fn spawn<F>(mut apply: F) -> std::io::Result<Self>
    where
        F: FnMut(u32) + Send + 'static,
    {
        let (tx, rx) = std::sync::mpsc::channel::<u32>();
        std::thread::Builder::new()
            .name("textvn-toggle".into())
            .spawn(move || {
                for tap_time in rx {
                    apply(tap_time);
                }
            })?;
        Ok(Self {
            tx: std::sync::Mutex::new(tx),
        })
    }

    /// Giao một lần bấm cho worker. `false` = worker đã chết → người gọi tự đổi trạng thái (fallback
    /// về luồng UI như cũ) để lần bấm không bao giờ mất.
    pub fn submit(&self, tap_time: u32) -> bool {
        match self.tx.lock() {
            Ok(tx) => tx.send(tap_time).is_ok(),
            Err(_) => false,
        }
    }
}

/// Thử chiếm lượt toggle toàn cục: `true` khi cách lần trước ≥ 250ms.
pub fn try_claim_global_toggle() -> bool {
    claim_debounced(&LAST_GLOBAL_TOGGLE_MS, system_millis(), 250)
}

fn system_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Cốt lõi debounce (thuần, kiểm thử được với đồng hồ riêng — test không đụng
/// static toàn cục mà test khác chạy song song có thể claim vào).
pub(crate) fn claim_debounced(
    cell: &std::sync::atomic::AtomicU64,
    now: u64,
    window_ms: u64,
) -> bool {
    // E133 (G22): MỘT luật với TSF — đồng hồ lùi không chặn; thread khác vừa claim cùng lúc = trùng lần bấm → bỏ.
    textvn_session::toggle::claim_debounced(cell, now, window_ms)
}

/// `exe` nằm **dưới** một trong `roots` — so tiền tố theo ranh giới thư mục, không
/// phân biệt hoa thường, bỏ tiền tố `\\?\`. Không dùng "chứa chuỗi": với
/// `contains("\\program files\\")` thì `D:\x\Program Files\y\TextVN.exe` (thư mục
/// người dùng tự tạo, ghi được) cũng lọt qua gate nâng quyền SEC-02.
pub fn path_is_under_any(exe: &str, roots: &[String]) -> bool {
    fn norm(p: &str) -> String {
        let p = p.replace('/', "\\");
        let p = p.strip_prefix(r"\\?\").unwrap_or(&p);
        p.trim_end_matches('\\').to_lowercase()
    }
    let exe = norm(exe);
    roots
        .iter()
        .map(|r| norm(r))
        .filter(|r| !r.is_empty())
        .any(|root| {
            exe.len() > root.len() && exe.starts_with(&root) && exe.as_bytes()[root.len()] == b'\\'
        })
}

/// Thư mục cài đặt chỉ admin ghi được — Program Files / Program Files (x86) theo
/// **known folder** (registry HKLM do hệ thống quản lý, không đọc biến môi trường mà
/// người dùng tự đặt được qua `HKCU\Environment`) — nơi duy nhất tray được xin UAC
/// để chạy CLI cạnh nó (SEC-02). R2-03/R2-15: KHÔNG còn `%LOCALAPPDATA%\Programs`
/// (bộ cài per-user, bản Store staged): thư mục đó người dùng ghi được, đăng ký HKLM
/// trỏ vào đó là DLL do user thường kiểm soát nạp vào tiến trình của mọi tài khoản
/// (cả elevated). CLI tự chặn lần nữa (`register --scope machine` → exit 3).
pub fn trusted_install_roots() -> Vec<String> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{
            FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86, SHGetKnownFolderPath, KF_FLAG_DEFAULT,
        };
        let mut roots = Vec::new();
        for id in [FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86] {
            // SAFETY: GUID hằng hợp lệ; chuỗi trả về được giải phóng bằng CoTaskMemFree.
            let Ok(raw) = (unsafe { SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) }) else {
                continue;
            };
            // SAFETY: chuỗi NUL-terminated do shell cấp, còn sống tới CoTaskMemFree.
            let text = unsafe { raw.to_string() }.ok();
            // SAFETY: con trỏ do SHGetKnownFolderPath cấp phát bằng CoTaskMemAlloc.
            unsafe { CoTaskMemFree(Some(raw.0 as *const core::ffi::c_void)) };
            if let Some(text) = text.filter(|t| !t.is_empty()) {
                roots.push(text);
            }
        }
        roots
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// `exe` thuộc bản cài phạm vi máy tin cậy: dưới một trong `roots` (Program Files)
/// và KHÔNG dưới `WindowsApps` (thư mục package Store, đổi theo version).
pub fn is_trusted_machine_install(exe: &str, roots: &[String]) -> bool {
    path_is_under_any(exe, roots)
        && !exe
            .replace('/', "\\")
            .to_lowercase()
            .contains("\\windowsapps\\")
}

/// Máy trạng thái thuần của bộ dò tap `Ctrl + Shift` trong tray (UniKey: nhấn rồi nhả cặp
/// modifier, không kèm phím khác). E184: bản cũ chỉ xoá cờ "phím khác" khi nhả HẾT
/// Ctrl/Shift, nên gõ chữ (không giữ modifier) rồi bấm Ctrl+Shift lần ĐẦU không đổi chế độ —
/// lộ ra khi hook gõ thay TSF (TSF tự bắt tổ hợp trong TIP nên che lỗi này). Nay mở một
/// tổ hợp mới (Ctrl/Shift nhấn khi chưa giữ cái nào) thì xoá cờ.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CtrlShiftTap {
    ctrl: bool,
    shift: bool,
    other: bool,
}

impl CtrlShiftTap {
    /// Trạng thái sạch (dùng cho `static`).
    pub const fn new() -> Self {
        Self {
            ctrl: false,
            shift: false,
            other: false,
        }
    }

    /// Đang ghi nhận Ctrl hoặc Shift được giữ (chẩn đoán E2E: chỉ ghi phím khác khi có modifier).
    pub fn holds_modifier(&self) -> bool {
        self.ctrl || self.shift
    }

    /// E200: như [`CtrlShiftTap::step`] nhưng trước hết đối chiếu với trạng thái THẬT của phím
    /// (`ctrl_held`/`shift_held` = đang giữ TRƯỚC sự kiện này; trong LL hook `GetAsyncKeyState` chưa
    /// cập nhật cho sự kiện hiện tại). Windows bỏ qua LL hook khi callback quá `LowLevelHooksTimeout`
    /// ⇒ có thể lỡ một lần NHẢ; cờ Ctrl/Shift kẹt khiến lần tap kế tiếp bị nuốt (E2E hook windows-2025:
    /// Ctrl+Shift → VN mất đúng một lần rồi tự hết). Modifier không còn được giữ ⇒ xoá cờ kẹt.
    pub fn step_synced(
        &mut self,
        is_ctrl: bool,
        is_shift: bool,
        is_down: bool,
        ctrl_held: bool,
        shift_held: bool,
    ) -> bool {
        let stale = (self.ctrl && !ctrl_held) || (self.shift && !shift_held);
        if self.ctrl && !ctrl_held {
            self.ctrl = false;
        }
        if self.shift && !shift_held {
            self.shift = false;
        }
        if stale && !self.ctrl && !self.shift {
            self.other = false;
        }
        self.step(is_ctrl, is_shift, is_down)
    }

    /// Một sự kiện phím; trả `true` khi vừa hoàn tất một lần tap hợp lệ.
    pub fn step(&mut self, is_ctrl: bool, is_shift: bool, is_down: bool) -> bool {
        if is_down {
            if is_ctrl || is_shift {
                if !self.ctrl && !self.shift {
                    self.other = false;
                }
                if is_ctrl {
                    self.ctrl = true;
                } else {
                    self.shift = true;
                }
            } else {
                self.other = true;
            }
            return false;
        }
        if !(is_ctrl || is_shift) {
            return false;
        }
        let fire = self.ctrl && self.shift && !self.other;
        if fire {
            // Lần nhả còn lại của cặp không được tính là tap thứ hai.
            self.other = true;
        }
        if is_ctrl {
            self.ctrl = false;
        } else {
            self.shift = false;
        }
        if !self.ctrl && !self.shift {
            self.other = false;
        }
        fire
    }
}

/// E184: thư mục bản chép DLL TSF của portable dưới Program Files — khớp
/// `PORTABLE_TSF_COPY_DIR` của CLI (`cli/src/register.rs`).
pub const PORTABLE_TSF_COPY_DIR: &str = "TextVN-PortableTSF";

/// `path` nằm dưới `<một Program Files>\TextVN-PortableTSF\` (bản chép portable).
pub fn is_portable_tsf_copy(path: &str, program_files_roots: &[String]) -> bool {
    let copy_roots: Vec<String> = program_files_roots
        .iter()
        .map(|r| {
            format!(
                r"{}\{PORTABLE_TSF_COPY_DIR}",
                r.trim_end_matches(['\\', '/'])
            )
        })
        .collect();
    path_is_under_any(path, &copy_roots)
}

/// Việc tray làm khi Windows TỪ CHỐI bật TSF cho tài khoản này (E184 — Windows chỉ
/// nạp bộ gõ TSF đăng ký phạm vi máy, cần quyền quản trị).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationFallback {
    /// TSF đã dùng được — không làm gì.
    None,
    /// Kênh Store: không bao giờ xin UAC (R2-07), chỉ báo một lần.
    StoreNotice,
    /// Tài khoản có quyền quản trị (UAC): hỏi MỘT lần rồi đăng ký phạm vi máy; bản ở thư
    /// mục người dùng ghi được thì CLI chép DLL vào Program Files trước.
    AskMachineRegistration { copy_to_program_files: bool },
    /// Không có quyền quản trị (hoặc đã từ chối UAC): gõ bằng hook bàn phím.
    StartHook,
    /// Không có hook (ARM64): chỉ báo một lần cách gõ được.
    NoHookNotice,
}

/// Dữ kiện để chọn [`ActivationFallback`].
#[derive(Debug, Clone, Copy, Default)]
pub struct ActivationFallbackInput {
    /// `textvn-cli activate` thành công (hoặc HKLM đã đăng ký đúng DLL).
    pub activation_ok: bool,
    pub store_channel: bool,
    /// Tray chạy từ Program Files (bộ cài phạm vi máy).
    pub trusted_install: bool,
    /// Tài khoản thuộc nhóm Administrators, đang chạy token bị giới hạn (UAC hỏi Có/Không).
    pub can_elevate: bool,
    /// Đã hỏi UAC trước đó (marker `uac_prompt_done`).
    pub uac_already_asked: bool,
    /// Bản chép Program Files hiện có thuộc phiên bản KHÁC (portable vừa nâng cấp):
    /// hỏi lại UAC để chép bản mới, bỏ qua marker.
    pub portable_copy_stale: bool,
    /// Có `textvn-hook.exe` cạnh `TextVN.exe`.
    pub hook_available: bool,
}

/// Quyết định E184 (lựa chọn của chủ repo 2026-12-12): có quyền quản trị → hỏi UAC một
/// lần rồi dùng TSF; không có (hoặc từ chối) → tự chạy hook bàn phím.
pub fn plan_activation_fallback(i: ActivationFallbackInput) -> ActivationFallback {
    if i.activation_ok {
        return ActivationFallback::None;
    }
    if i.store_channel {
        return ActivationFallback::StoreNotice;
    }
    if i.can_elevate && (!i.uac_already_asked || i.portable_copy_stale) {
        return ActivationFallback::AskMachineRegistration {
            copy_to_program_files: !i.trusted_install,
        };
    }
    if i.hook_available {
        ActivationFallback::StartHook
    } else {
        ActivationFallback::NoHookNotice
    }
}

/// Marker `%APPDATA%\TextVN\reinstall_pending`: trình gỡ cài đặt ghi khi gỡ (E225). Lần cài sau
/// khay đọc để biết phải thêm lại TextVN vào danh sách bàn phím của tài khoản này.
pub const REINSTALL_MARKER: &str = "reinstall_pending";

/// Dữ kiện để quyết định khay có chạy `register` cho tài khoản đang dùng không.
#[derive(Debug, Clone, Copy, Default)]
pub struct UserRegistrationInput {
    /// Tài khoản chưa từng chạy khay (chưa có `state.json`) — R2-25.
    pub first_run: bool,
    /// Có [`REINSTALL_MARKER`]: tài khoản này vừa gỡ TextVN rồi cài lại.
    pub reinstalled: bool,
    /// Phiên bản khác lần chạy trước.
    pub version_changed: bool,
    /// Tài khoản còn cây `HKCU\Software\Microsoft\CTF\TIP\{TextVN}`.
    pub user_tree_present: bool,
    /// COM + profile + category trỏ đúng DLL đang có (HKCU hoặc HKLM).
    pub registration_current: bool,
}

/// E225: đăng ký phạm vi máy còn đủ KHÔNG có nghĩa tài khoản này có TextVN trong danh sách bàn phím:
/// gỡ cài đặt xoá phần của tài khoản nhưng giữ `state.json`, nên sau khi cài lại `first_run` vẫn sai.
/// Bản gỡ cũ không ghi marker ⇒ nhận ra bằng "đổi phiên bản và không còn dấu vết nào của tài khoản".
/// Các trường hợp khác giữ nguyên bàn phím người dùng tự gỡ/xếp lại (R2-33).
pub fn needs_user_registration(i: UserRegistrationInput) -> bool {
    i.first_run
        || i.reinstalled
        || !i.registration_current
        || (i.version_changed && !i.user_tree_present)
}

/// Marker `%APPDATA%\TextVN\ctrl_shift_default_applied`: TextVN đã quyết định về
/// Ctrl + Shift của Windows (lần chạy đầu bản portable/Store, task bộ cài, checkbox).
/// Nội dung:
/// - `freed` + mỗi dòng `<tên giá trị>=<giá trị trước đó>` (rỗng = trước đó không có):
///   TextVN đã gỡ phím tắt của Windows; gỡ cài đặt trả lại ĐÚNG các giá trị đó (R2-40,
///   gồm cả `Language Hotkey`). Đọc cùng định dạng: `installer/windows/portable/
///   uninstall.ps1`, `TextVN-setup.iss` (`RestoreCtrlShift`).
/// - [`CTRL_SHIFT_MARKER_FREED`] (`1`, bản ≤ 0.2.27): như trên, chỉ biết `Layout Hotkey`.
/// - [`CTRL_SHIFT_MARKER_DECLINED`]: người dùng kênh Store chọn "Không" (R2-06) — không
///   hỏi lại, và gỡ cài đặt KHÔNG được đổi phím tắt của họ.
pub const CTRL_SHIFT_MARKER: &str = "ctrl_shift_default_applied";
pub const CTRL_SHIFT_MARKER_FREED: &str = "1";
pub const CTRL_SHIFT_MARKER_RECORD: &str = "freed";
pub const CTRL_SHIFT_MARKER_DECLINED: &str = "declined";

/// Tên giá trị được phép trong marker (file người dùng sửa được — không ghi tên lạ).
const TOGGLE_VALUE_NAMES: [&str; 3] = ["Layout Hotkey", "Language Hotkey", "Hotkey"];

/// Marker dạng bản ghi (R2-40).
pub fn format_ctrl_shift_marker(record: &[hotkey::FreedEntry]) -> String {
    let mut out = format!("{CTRL_SHIFT_MARKER_RECORD}\n");
    for (name, previous) in record {
        out.push_str(name);
        out.push('=');
        out.push_str(previous.as_deref().unwrap_or(""));
        out.push('\n');
    }
    out
}

/// Bản ghi những gì TextVN đã đổi; `None` = marker không nói TextVN lấy Ctrl + Shift
/// (`declined`, rỗng, lạ). Marker `1` của bản cũ = `Layout Hotkey` trước đó không có.
pub fn parse_ctrl_shift_marker(content: &str) -> Option<Vec<hotkey::FreedEntry>> {
    let mut lines = content.lines().map(str::trim);
    match lines.next()? {
        CTRL_SHIFT_MARKER_FREED => Some(vec![("Layout Hotkey".to_string(), None)]),
        CTRL_SHIFT_MARKER_RECORD => Some(
            lines
                .filter_map(|line| {
                    let (name, previous) = line.split_once('=')?;
                    let (name, previous) = (name.trim(), previous.trim());
                    let valid = TOGGLE_VALUE_NAMES.contains(&name)
                        && (previous.is_empty() || matches!(previous, "1" | "2" | "3" | "4"));
                    valid.then(|| {
                        (
                            name.to_string(),
                            (!previous.is_empty()).then(|| previous.to_string()),
                        )
                    })
                })
                .collect(),
        ),
        _ => None,
    }
}

/// Gộp bản ghi mới vào bản cũ: mục lần này đổi dùng giá trị trước-đó mới nhất; mục lần
/// này không đổi (đã "không gán" sẵn) giữ bản ghi cũ.
pub fn merge_ctrl_shift_record(
    old: Vec<hotkey::FreedEntry>,
    new: Vec<hotkey::FreedEntry>,
) -> Vec<hotkey::FreedEntry> {
    let mut out: Vec<hotkey::FreedEntry> = old
        .into_iter()
        .filter(|(name, _)| !new.iter().any(|(n, _)| n == name))
        .collect();
    out.extend(new);
    out
}

/// R2-92: bản ≤ 0.2.27 dành Ctrl + Shift (`Layout Hotkey` = `3`) mà KHÔNG ghi marker —
/// portable mỗi lần khởi động, kênh Store ở lần đầu; gỡ cài đặt của chúng xoá
/// `Layout Hotkey` khi còn là `3`. Nâng cấp lên bản có marker thấy "không gán" sẵn nên
/// `free_ctrl_shift` không đổi gì (bản ghi rỗng) → phải nhận lại đúng mục bản cũ đã đặt,
/// nếu không gỡ cài đặt không trả Ctrl + Shift cho Windows.
pub fn legacy_freed_layout_hotkey(previous_version: Option<&str>, layout: Option<&str>) -> bool {
    layout == Some("3") && previous_version.is_some_and(version_before_ctrl_shift_marker)
}

/// Phiên bản `a.b.c` < 0.2.28 (bản đầu tiên phát hành có marker bản ghi). Không parse
/// được → `false` (không đoán).
fn version_before_ctrl_shift_marker(version: &str) -> bool {
    let mut parts = version.trim().split('.').map(|p| p.parse::<u32>().ok());
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(Some(a)), Some(Some(b)), Some(Some(c)), None) => (a, b, c) < (0, 2, 28),
        _ => false,
    }
}

/// Bản ghi trong marker hiện tại (không có/không phải bản ghi → rỗng).
pub fn read_ctrl_shift_record() -> Vec<hotkey::FreedEntry> {
    ctrl_shift_marker_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|c| parse_ctrl_shift_marker(&c))
        .unwrap_or_default()
}

/// Ghi lại việc TextVN vừa dành Ctrl + Shift (gộp với bản ghi trước đó).
pub fn record_ctrl_shift_freed(record: Vec<hotkey::FreedEntry>) {
    let merged = merge_ctrl_shift_record(read_ctrl_shift_record(), record);
    write_ctrl_shift_marker(&format_ctrl_shift_marker(&merged));
}

pub fn ctrl_shift_marker_path() -> Option<std::path::PathBuf> {
    std::env::var_os("APPDATA")
        .filter(|v| !v.is_empty())
        .map(|d| {
            std::path::PathBuf::from(d)
                .join("TextVN")
                .join(CTRL_SHIFT_MARKER)
        })
}

/// Marker cho biết chính TextVN đã gỡ Ctrl + Shift khỏi Windows.
pub fn ctrl_shift_marker_says_freed(content: &str) -> bool {
    parse_ctrl_shift_marker(content).is_some()
}

/// Ghi marker (tạo `%APPDATA%\TextVN` nếu thiếu).
pub fn write_ctrl_shift_marker(value: &str) {
    if let Some(marker) = ctrl_shift_marker_path() {
        if let Some(dir) = marker.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&marker, value.as_bytes());
    }
}

/// Gỡ cài đặt (portable/Store): trả Ctrl + Shift cho Windows CHỈ khi marker nói TextVN
/// đã lấy nó (BUG-07), rồi xoá marker (cài lại sẽ hỏi/áp lại từ đầu).
pub fn restore_ctrl_shift_if_we_freed() {
    #[cfg(windows)]
    {
        let Some(marker) = ctrl_shift_marker_path() else {
            return;
        };
        let Ok(content) = std::fs::read_to_string(&marker) else {
            return;
        };
        match parse_ctrl_shift_marker(&content) {
            Some(record) => {
                if hotkey::restore_freed(&record).is_ok() {
                    let _ = std::fs::remove_file(&marker);
                }
            }
            None => {
                let _ = std::fs::remove_file(&marker);
            }
        }
    }
}

/// Checkbox "Dành Ctrl + Shift cho TextVN" bỏ chọn: trả lại theo bản ghi, rồi chắc chắn
/// Windows giữ Ctrl + Shift (người dùng chủ động chọn). Marker vẫn còn (bản ghi rỗng) để
/// lần khởi động sau không áp lại mặc định.
#[cfg(windows)]
pub fn give_ctrl_shift_back_to_windows() -> Result<(), String> {
    hotkey::restore_freed(&read_ctrl_shift_record())?;
    if !hotkey::current().ctrl_shift_taken() {
        hotkey::restore_windows_ctrl_shift()?;
    }
    write_ctrl_shift_marker(&format_ctrl_shift_marker(&[]));
    Ok(())
}

/// Vị trí duy nhất được chấp nhận cho compatibility hook: cạnh `TextVN.exe`.
/// Không tìm trong working directory hay `target/` để bản phát hành không thể
/// vô tình khởi chạy một binary cùng tên nhưng không thuộc gói đang chạy.
pub fn compatibility_hook_path() -> Option<std::path::PathBuf> {
    let mut exe = std::env::current_exe().ok()?;
    exe.pop();
    let hook = exe.join("textvn-hook.exe");
    hook.is_file().then_some(hook)
}

/// Gửi thông điệp cập nhật icon và tooltip cho Tray Window (thread-safe).
pub fn notify_tray_state_changed() {
    #[cfg(windows)]
    {
        let raw = TRAY_HWND.load(Ordering::Acquire);
        if raw != 0 {
            use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
            let hwnd = HWND(raw as *mut _);
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_UPDATE_TRAY_STATE, WPARAM(0), LPARAM(0));
            }
        }
    }
}

/// P12: yêu cầu mở Emoji Picker từ thread IPC (Windows Hook) hoặc phím tắt.
pub fn notify_open_emoji_picker() {
    #[cfg(windows)]
    {
        let raw = TRAY_HWND.load(Ordering::Acquire);
        if raw != 0 {
            use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
            let hwnd = HWND(raw as *mut _);
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_OPEN_EMOJI_PICKER, WPARAM(0), LPARAM(0));
            }
        }
    }
}

/// Request orderly tray shutdown from an IPC worker thread.
pub fn notify_tray_exit_requested() {
    #[cfg(windows)]
    {
        let raw = TRAY_HWND.load(Ordering::Acquire);
        if raw != 0 {
            use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
            let hwnd = HWND(raw as *mut _);
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_REQUEST_EXIT, WPARAM(0), LPARAM(0));
            }
        } else {
            // Cửa sổ tray CHƯA tồn tại (đang khởi động: đăng ký TSF + dò
            // activation, có thể mất >1s). Trước đây yêu cầu thoát bị MẤT ÂM
            // THẦM → `--stop` ngay sau khi start không có tác dụng (build smoke
            // 0.2.21 bắt được: "Runtime smoke did not stop cleanly"). Ghi thành
            // cờ chờ; tray tiêu thụ ngay trước vòng lặp thông điệp (B17).
            TRAY_EXIT_PENDING.store(true, std::sync::atomic::Ordering::Release);
        }
    }
}

/// Yêu cầu thoát đến khi cửa sổ tray chưa tồn tại (B17). Tray gọi
/// `take_tray_exit_pending()` ngay trước vòng lặp để không bỏ mất `--stop`
/// phát ra trong lúc khởi động.
pub static TRAY_EXIT_PENDING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Lấy (và xoá) yêu cầu thoát đến sớm.
pub fn take_tray_exit_pending() -> bool {
    TRAY_EXIT_PENDING.swap(false, std::sync::atomic::Ordering::AcqRel)
}

/// Yêu cầu Tray khởi động Hook tương thích sau khi người dùng chọn rõ ràng từ
/// menu. Giữ việc tạo tiến trình trong UI thread để menu không có quyền spawn
/// một tiến trình global-hook trực tiếp.
pub fn notify_start_compatibility_hook() {
    #[cfg(windows)]
    {
        let raw = TRAY_HWND.load(Ordering::Acquire);
        if raw != 0 {
            use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
            let hwnd = HWND(raw as *mut _);
            unsafe {
                let _ = PostMessageW(
                    Some(hwnd),
                    WM_START_COMPATIBILITY_HOOK,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R2-138: nhắc mở lại ứng dụng chỉ khi máy chưa khởi động lại kể từ lúc cài;
    /// nội dung nêu cả bản mới lẫn bản cũ app đang chạy (và vừa giới hạn balloon).
    #[test]
    fn r2_138_nhac_mo_lai_ung_dung_sau_nang_cap() {
        use std::time::{Duration, SystemTime};
        let boot = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        assert!(needs_reopen_notice(boot + Duration::from_secs(60), boot));
        assert!(!needs_reopen_notice(boot - Duration::from_secs(60), boot));
        let (title, msg) = upgrade_notice("0.2.45", "0.2.49");
        assert!(title.contains("0.2.49"));
        assert!(msg.contains("0.2.45") && msg.contains("Mở lại"));
        assert!(
            title.encode_utf16().count() < 64,
            "szInfoTitle 64 code unit"
        );
        assert!(msg.encode_utf16().count() < 256, "szInfo 256 code unit");
    }

    /// U-9b lô C: nhắc nâng cấp lấy từ danh mục — thay đủ `{current}`/`{previous}`, không sót ngoặc; tham số rỗng vẫn không panic.
    #[test]
    fn u9b_c_nhac_nang_cap_tu_danh_muc() {
        let (title, msg) = upgrade_notice("0.2.45", "0.2.49");
        assert_eq!(title, "TextVN đã cập nhật lên 0.2.49");
        assert!(msg.ends_with("bộ gõ bản 0.2.45."), "{msg}");
        let (t0, m0) = upgrade_notice("", "");
        assert!(!t0.contains('{') && !m0.contains('{'));
    }

    #[test]
    fn trusted_install_gate_is_prefix_not_substring() {
        let roots = vec![
            r"C:\Program Files".to_string(),
            r"C:\Program Files (x86)".to_string(),
        ];
        for ok in [
            r"C:\Program Files\TextVN\TextVN.exe",
            r"c:\program files (x86)\TextVN\TextVN.exe",
            r"\\?\C:\Program Files\TextVN\TextVN.exe",
        ] {
            assert!(path_is_under_any(ok, &roots), "{ok}");
            assert!(is_trusted_machine_install(ok, &roots), "{ok}");
        }
        for bad in [
            r"D:\x\Program Files\TextVN\TextVN.exe",
            r"C:\Users\a\Downloads\program files\TextVN.exe",
            r"C:\Program FilesEvil\TextVN.exe",
            r"C:\Program Files",
            // R2-03/R2-15: bộ cài per-user + bản Store staged — người dùng ghi được.
            r"C:\Users\a\AppData\Local\Programs\TextVN\TextVN.exe",
            r"C:\Users\a\AppData\Local\Programs\TextVN-Store\1.2.27.0\TextVN.exe",
        ] {
            assert!(!is_trusted_machine_install(bad, &roots), "{bad}");
        }
        // WindowsApps nằm dưới Program Files nhưng không phải bản cài máy tin cậy.
        let pkg = r"C:\Program Files\WindowsApps\TextVN_0.2.27\TextVN.exe";
        assert!(path_is_under_any(pkg, &roots));
        assert!(!is_trusted_machine_install(pkg, &roots));
        assert!(!path_is_under_any(r"C:\x\TextVN.exe", &[String::new()]));
    }

    /// Không còn gốc nào lấy từ LOCALAPPDATA (R2-03/R2-15).
    #[test]
    fn trusted_roots_never_include_localappdata() {
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        for root in trusted_install_roots() {
            assert!(!root.to_lowercase().contains("appdata"), "{root}");
            if !local.is_empty() {
                assert!(!root.eq_ignore_ascii_case(&format!("{local}\\Programs")));
            }
        }
    }

    /// R2-06: chỉ marker "1" (TextVN đã gỡ phím tắt) mới khiến gỡ cài đặt trả lại
    /// Ctrl + Shift; "declined" (người dùng Store chọn Không) thì không đụng.
    #[test]
    fn ctrl_shift_marker_content_semantics() {
        assert!(ctrl_shift_marker_says_freed("1"));
        assert!(ctrl_shift_marker_says_freed("1\r\n"));
        assert!(ctrl_shift_marker_says_freed("freed\n"));
        assert!(!ctrl_shift_marker_says_freed(CTRL_SHIFT_MARKER_DECLINED));
        assert!(!ctrl_shift_marker_says_freed(""));
    }

    /// R2-40: bản ghi đi vòng format → parse; marker `1` của bản cũ = `Layout Hotkey`
    /// trước đó không có; tên/giá trị lạ trong file bị bỏ qua.
    #[test]
    fn ctrl_shift_marker_record_round_trip() {
        let record = vec![
            ("Layout Hotkey".to_string(), None),
            ("Language Hotkey".to_string(), Some("2".to_string())),
        ];
        let text = format_ctrl_shift_marker(&record);
        assert_eq!(text, "freed\nLayout Hotkey=\nLanguage Hotkey=2\n");
        assert_eq!(parse_ctrl_shift_marker(&text), Some(record));
        assert_eq!(
            parse_ctrl_shift_marker("1\r\n"),
            Some(vec![("Layout Hotkey".to_string(), None)])
        );
        assert_eq!(
            parse_ctrl_shift_marker("freed\r\nEvil=2\r\nHotkey=x\r\nHotkey=1\r\n"),
            Some(vec![("Hotkey".to_string(), Some("1".to_string()))])
        );
        assert_eq!(parse_ctrl_shift_marker("freed"), Some(vec![]));
        assert_eq!(parse_ctrl_shift_marker("declined"), None);
    }

    #[test]
    fn ctrl_shift_record_merge_keeps_untouched_entries() {
        let old = vec![
            ("Layout Hotkey".to_string(), None),
            ("Language Hotkey".to_string(), Some("2".to_string())),
        ];
        let new = vec![("Layout Hotkey".to_string(), Some("2".to_string()))];
        assert_eq!(
            merge_ctrl_shift_record(old, new),
            vec![
                ("Language Hotkey".to_string(), Some("2".to_string())),
                ("Layout Hotkey".to_string(), Some("2".to_string())),
            ]
        );
    }

    /// R2-92: nâng cấp từ bản ≤ 0.2.27 (không marker) mà Layout Hotkey đã là 3 → nhận
    /// lại mục bản cũ; bản mới hơn, lần đầu chạy, hay người dùng tự đặt khác 3 → không.
    #[test]
    fn legacy_freed_layout_hotkey_only_for_pre_marker_upgrades() {
        assert!(legacy_freed_layout_hotkey(Some("0.2.27"), Some("3")));
        assert!(legacy_freed_layout_hotkey(Some("0.2.9"), Some("3")));
        assert!(legacy_freed_layout_hotkey(Some(" 0.1.40 "), Some("3")));
        assert!(!legacy_freed_layout_hotkey(Some("0.2.28"), Some("3")));
        assert!(!legacy_freed_layout_hotkey(Some("0.3.0"), Some("3")));
        assert!(!legacy_freed_layout_hotkey(None, Some("3")));
        assert!(!legacy_freed_layout_hotkey(Some("0.2.27"), Some("2")));
        assert!(!legacy_freed_layout_hotkey(Some("0.2.27"), None));
        assert!(!legacy_freed_layout_hotkey(Some("0.2.27-dev"), Some("3")));
        assert!(!legacy_freed_layout_hotkey(Some("garbage"), Some("3")));
    }

    /// Debounce chéo nguồn: lần đầu claim được; trong 250ms claim lại phải
    /// thất bại (E11 — nguồn sau của CÙNG lần bấm không được toggle lần hai).
    /// Dùng cell RIÊNG + đồng hồ tiêm vào: không nhiễu với test khác chạy song
    /// song claim vào static thật (flake CI 2026-10-02).
    #[test]
    fn global_toggle_claim_debounces_within_window() {
        let cell = std::sync::atomic::AtomicU64::new(0);
        assert!(claim_debounced(&cell, 1_000, 250), "claim đầu tiên phải OK");
        assert!(
            !claim_debounced(&cell, 1_100, 250),
            "claim trong cửa sổ phải bị chặn"
        );
        assert!(
            claim_debounced(&cell, 1_300, 250),
            "claim sau khi hết cửa sổ phải OK"
        );
        // KHÔNG assert trên static toàn cục ở đây: test khác chạy song song
        // (toggle_global_responds_...) cũng claim static thật → flake CI
        // 2026-10-03. Đường thật đã được phủ bởi chính test ipc_server đó.
    }

    /// R2-114 — gate chống tái diễn lớp lỗi A11: lock bị poison (một luồng panic khi
    /// đang giữ) không được biến thành panic dây chuyền trong tray (wnd_proc, luồng
    /// client IPC). A11 sửa rồi vẫn sót 3 chỗ → kiểm tự động toàn bộ mã chạy thật
    /// (phần trước `#[cfg(test)]` đầu tiên của mỗi file, bỏ khoảng trắng để bắt cả
    /// chuỗi gọi xuống dòng).
    #[test]
    fn no_poison_panicking_lock_unwrap_in_tray() {
        let sources = [
            ("autostart.rs", include_str!("autostart.rs")),
            ("foreground.rs", include_str!("foreground.rs")),
            ("hotkey.rs", include_str!("hotkey.rs")),
            ("icons.rs", include_str!("icons.rs")),
            ("ipc_server.rs", include_str!("ipc_server.rs")),
            ("lib.rs", include_str!("lib.rs")),
            ("main.rs", include_str!("main.rs")),
            ("menu.rs", include_str!("menu.rs")),
            ("package_bootstrap.rs", include_str!("package_bootstrap.rs")),
            ("settings_dialog.rs", include_str!("settings_dialog.rs")),
            ("store.rs", include_str!("store.rs")),
            ("store_win.rs", include_str!("store_win.rs")),
            ("svc.rs", include_str!("svc.rs")),
        ];
        for (name, src) in sources {
            let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
            let compact: String = prod.chars().filter(|c| !c.is_whitespace()).collect();
            for pat in [".lock().unwrap()", ".read().unwrap()", ".write().unwrap()"] {
                assert!(
                    !compact.contains(pat),
                    "{name}: `{pat}` — dùng `unwrap_or_else(|e| e.into_inner())` (A11/R2-114)"
                );
            }
        }
    }

    /// E225 (P/N/B): khi nào khay phải đăng ký lại cho tài khoản đang dùng.
    #[test]
    fn e225_needs_user_registration_pnb() {
        let settled = UserRegistrationInput {
            user_tree_present: true,
            registration_current: true,
            ..Default::default()
        };
        // P: tài khoản mới; gỡ rồi cài lại cùng phiên bản; gỡ bằng bản cũ rồi cài bản mới; đăng ký lệch.
        for i in [
            UserRegistrationInput {
                first_run: true,
                ..settled
            },
            UserRegistrationInput {
                reinstalled: true,
                user_tree_present: false,
                ..settled
            },
            UserRegistrationInput {
                version_changed: true,
                user_tree_present: false,
                ..settled
            },
            UserRegistrationInput {
                registration_current: false,
                ..settled
            },
        ] {
            assert!(needs_user_registration(i), "{i:?}");
        }
        // N: chạy bình thường và nâng cấp tại chỗ không đụng danh sách bàn phím (R2-33).
        assert!(!needs_user_registration(settled));
        assert!(!needs_user_registration(UserRegistrationInput {
            version_changed: true,
            ..settled
        }));
        // B: cùng phiên bản, không còn cây của tài khoản, không có marker = người dùng tự gỡ bàn phím.
        assert!(!needs_user_registration(UserRegistrationInput {
            user_tree_present: false,
            ..settled
        }));
    }

    /// E184: ma trận quyết định khi Windows từ chối bật TSF.
    #[test]
    fn e184_activation_fallback_matrix() {
        use ActivationFallback as F;
        let base = ActivationFallbackInput {
            hook_available: true,
            ..Default::default()
        };
        let ok = ActivationFallbackInput {
            activation_ok: true,
            can_elevate: true,
            ..base
        };
        assert_eq!(plan_activation_fallback(ok), F::None);
        let store = ActivationFallbackInput {
            store_channel: true,
            can_elevate: true,
            ..base
        };
        assert_eq!(plan_activation_fallback(store), F::StoreNotice);
        // Admin + portable (thư mục người dùng): hỏi UAC, chép vào Program Files.
        let admin = ActivationFallbackInput {
            can_elevate: true,
            ..base
        };
        assert_eq!(
            plan_activation_fallback(admin),
            F::AskMachineRegistration {
                copy_to_program_files: true
            }
        );
        // Admin + bộ cài Program Files: hỏi UAC, đăng ký tại chỗ.
        let admin_pf = ActivationFallbackInput {
            trusted_install: true,
            ..admin
        };
        assert_eq!(
            plan_activation_fallback(admin_pf),
            F::AskMachineRegistration {
                copy_to_program_files: false
            }
        );
        // Đã hỏi (từ chối/huỷ) → hook; nâng cấp portable có bản chép cũ → hỏi lại.
        let asked = ActivationFallbackInput {
            uac_already_asked: true,
            ..admin
        };
        assert_eq!(plan_activation_fallback(asked), F::StartHook);
        let stale = ActivationFallbackInput {
            portable_copy_stale: true,
            ..asked
        };
        assert!(matches!(
            plan_activation_fallback(stale),
            F::AskMachineRegistration { .. }
        ));
        // Tài khoản thường (máy công ty): hook ngay, không bao giờ hiện UAC.
        assert_eq!(plan_activation_fallback(base), F::StartHook);
        let trusted_std = ActivationFallbackInput {
            trusted_install: true,
            ..base
        };
        assert_eq!(plan_activation_fallback(trusted_std), F::StartHook);
        // ARM64 không có hook.
        let arm = ActivationFallbackInput {
            hook_available: false,
            ..base
        };
        assert_eq!(plan_activation_fallback(arm), F::NoHookNotice);
    }

    #[test]
    fn e184_portable_tsf_copy_path() {
        let roots = vec![r"C:\Program Files".to_string()];
        assert!(is_portable_tsf_copy(
            r"C:\Program Files\TextVN-PortableTSF\0.2.118\textvn-tsf.dll",
            &roots
        ));
        assert!(!is_portable_tsf_copy(
            r"C:\Program Files\TextVN\textvn-tsf.dll",
            &roots
        ));
        assert!(!is_portable_tsf_copy(r"D:\software\textvn-tsf.dll", &roots));
        // Cùng tên thư mục với CLI (CLI chép, tray nhận diện).
        assert!(include_str!("../../cli/src/register.rs").contains(&format!(
            "pub const PORTABLE_TSF_COPY_DIR: &str = \"{PORTABLE_TSF_COPY_DIR}\";"
        )));
    }

    /// E200 vòng 4 / TG-01 (P): luồng UI đang kẹt thì lần bấm vẫn được áp dụng ngay trên worker.
    #[test]
    fn tg01_toggle_khong_cho_luong_ui() {
        let ui = std::sync::Arc::new(std::sync::Mutex::new(()));
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let w = ToggleWorker::spawn(move |t| {
            let _ = done_tx.send(t);
        })
        .expect("spawn");
        let _ui_busy = ui.lock().unwrap(); // "luồng UI" đang bận suốt lần bấm
        assert!(w.submit(7));
        assert_eq!(
            done_rx.recv_timeout(std::time::Duration::from_secs(2)),
            Ok(7)
        );
    }

    /// TG-01 (B): nhiều lần bấm liên tiếp giữ đúng thứ tự và đúng số lần (không gộp — chẵn lẻ Việt/Anh).
    #[test]
    fn tg01_giu_thu_tu_va_so_lan_bam() {
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let w = ToggleWorker::spawn(move |t| {
            std::thread::sleep(std::time::Duration::from_millis(2));
            let _ = done_tx.send(t);
        })
        .expect("spawn");
        for t in 0..50u32 {
            assert!(w.submit(t));
        }
        let got: Vec<u32> = (0..50)
            .map(|_| {
                done_rx
                    .recv_timeout(std::time::Duration::from_secs(5))
                    .expect("mỗi lần bấm phải được áp dụng")
            })
            .collect();
        assert_eq!(got, (0..50).collect::<Vec<_>>());
        assert!(done_rx
            .recv_timeout(std::time::Duration::from_millis(100))
            .is_err());
    }

    /// TG-01 (N): worker chết (panic) thì `submit` trả `false` để người gọi tự đổi trạng thái — không mất lần bấm.
    #[test]
    fn tg01_worker_chet_thi_bao_fallback() {
        let w = ToggleWorker::spawn(|_| panic!("worker hỏng (giả lập)")).expect("spawn");
        let _ = w.submit(1);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut fell_back = false;
        while std::time::Instant::now() < deadline {
            if !w.submit(2) {
                fell_back = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(fell_back, "worker chết mà submit vẫn báo thành công");
    }

    /// E200 (P/N/B): lỡ một sự kiện NHẢ (Windows bỏ qua LL hook quá hạn) không được nuốt lần tap sau.
    #[test]
    fn e200_lo_su_kien_nha_khong_nuot_tap_sau() {
        // Tái hiện lỗi với `step` cũ: tap 1 lỡ Ctrl up ⇒ gõ "as " ⇒ tap 2 KHÔNG đổi chế độ.
        let mut old = CtrlShiftTap::default();
        old.step(true, false, true);
        old.step(false, true, true);
        assert!(old.step(false, true, false), "tap 1");
        // (Ctrl up bị Windows bỏ qua)
        for _ in 0..3 {
            old.step(false, false, true);
            old.step(false, false, false);
        }
        old.step(true, false, true);
        old.step(false, true, true);
        assert!(!old.step(false, true, false), "lỗi gốc: tap 2 bị nuốt");

        // Dương: cùng chuỗi với `step_synced` + trạng thái thật ⇒ tap 2 vẫn đổi chế độ.
        let mut t = CtrlShiftTap::default();
        assert!(!t.step_synced(true, false, true, false, false)); // Ctrl down
        assert!(!t.step_synced(false, true, true, true, false)); // Shift down
        assert!(t.step_synced(false, true, false, true, true)); // Shift up -> tap 1
                                                                // Ctrl up bị bỏ qua; phím thật đã nhả.
        for _ in 0..3 {
            assert!(!t.step_synced(false, false, true, false, false));
            assert!(!t.step_synced(false, false, false, false, false));
        }
        assert!(!t.step_synced(true, false, true, false, false)); // Ctrl down
        assert!(!t.step_synced(false, true, true, true, false)); // Shift down
        assert!(
            t.step_synced(false, true, false, true, true),
            "tap 2 phải đổi chế độ"
        );
        assert!(!t.step_synced(true, false, false, true, false)); // Ctrl up: không tap lần hai

        // Âm: Ctrl+Shift+S với trạng thái thật khớp ⇒ không phải tap.
        let mut n = CtrlShiftTap::default();
        n.step_synced(true, false, true, false, false);
        n.step_synced(false, true, true, true, false);
        n.step_synced(false, false, true, true, true);
        assert!(!n.step_synced(false, true, false, true, true));
        assert!(!n.step_synced(true, false, false, true, false));

        // Biên: lỡ Shift up giữa chừng khi CTRL VẪN GIỮ thật ⇒ chỉ xoá cờ Shift, giữ cờ "phím khác"
        // (đang trong cùng một tổ hợp Ctrl+phím) ⇒ không tạo tap giả.
        let mut b = CtrlShiftTap::default();
        b.step_synced(true, false, true, false, false); // Ctrl down
        b.step_synced(false, true, true, true, false); // Shift down
        b.step_synced(false, false, true, true, true); // S down (Ctrl+Shift+S)
                                                       // Shift up bị bỏ qua; Ctrl vẫn giữ.
        assert!(!b.step_synced(false, true, true, true, false)); // Shift down lại
        assert!(
            !b.step_synced(false, true, false, true, true),
            "không tap giả trong Ctrl+S"
        );
    }

    /// E184: gõ chữ rồi bấm Ctrl+Shift lần đầu phải đổi chế độ; Ctrl+Shift+phím khác thì không.
    #[test]
    fn e184_ctrl_shift_tap_after_typing() {
        let mut t = CtrlShiftTap::default();
        // gõ "as" (không giữ modifier)
        for _ in 0..2 {
            assert!(!t.step(false, false, true));
            assert!(!t.step(false, false, false));
        }
        assert!(!t.step(true, false, true)); // Ctrl down
        assert!(!t.step(false, true, true)); // Shift down
        assert!(t.step(false, true, false)); // Shift up -> tap
        assert!(!t.step(true, false, false)); // Ctrl up: không tap lần hai
                                              // Ctrl+Shift+S: không phải tap
        t.step(true, false, true);
        t.step(false, true, true);
        t.step(false, false, true);
        assert!(!t.step(false, true, false));
        assert!(!t.step(true, false, false));
        // giữ Ctrl (auto-repeat) rồi Shift: vẫn là tap
        t.step(true, false, true);
        t.step(true, false, true);
        t.step(false, true, true);
        assert!(t.step(true, false, false));
        assert!(!t.step(false, true, false));
    }
}
