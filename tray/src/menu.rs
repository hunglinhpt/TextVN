// SPDX-License-Identifier: GPL-3.0-or-later
//! Menu khay hệ thống 10 mục cho TextVN Tray (WIN-050 — P1-4 §1, P11 bổ sung mục 5b).
//!
//! Định nghĩa đầy đủ 9 mục menu chuột phải theo bảng chuẩn:
//! 1. Bật/Tắt gõ tiếng Việt (toggle global)
//! 2. Chế độ gõ (Telex, VNI, VIQR, Simple Telex)
//! 3. Dấu (Chuẩn mới / Cổ điển)
//! 4. Cửa sổ đang gõ (Tên app foreground + enable riêng)
//! 5. Game / Compat mode (bật/tắt hook)
//!
//! Bổ sung: Trợ lý ngữ pháp (kill-switch, mục 5b) và Math & Science (P11, mục 5c — ngay dưới "Trợ lý ngữ pháp").
//! 6. Cài đặt... (Mở Settings GUI)
//! 7. Sức khỏe / Trạng thái (Health submenu: Engine, Hook, Pipe, Version)
//! 8. Gỡ cài đặt (bản cài: `unins000.exe`; bản Store: dọn phần ngoài gói rồi mở Cài đặt ›
//!    Ứng dụng; bản portable: gỡ đăng ký TSF rồi thoát)
//! 9. Thoát (Đóng tray và dừng hook)

use std::sync::Arc;
use textvn_config::{DiacriticStyle, Method};

use crate::ipc_server::IpcServer;
use crate::svc::SvcManager;

#[cfg(windows)]
use windows::core::*;
#[cfg(windows)]
use windows::Win32::Foundation::*;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::*;

pub const ID_TOGGLE_GLOBAL: u32 = 1001;
pub const ID_METHOD_TELEX: u32 = 1010;
pub const ID_METHOD_VNI: u32 = 1011;
pub const ID_METHOD_VIQR: u32 = 1012;
pub const ID_METHOD_SIMPLE_TELEX: u32 = 1013;
pub const ID_DIACRITIC_NEW: u32 = 1020;
pub const ID_DIACRITIC_OLD: u32 = 1021;
pub const ID_CURRENT_APP_TOGGLE: u32 = 1030;
pub const ID_HOOK_COMPAT_MODE: u32 = 1040;
pub const ID_TOGGLE_ASSIST: u32 = 1045;
pub const ID_TOGGLE_MATH: u32 = 1046;
pub const ID_OPEN_EMOJI_PICKER: u32 = 1047;
/// QA-106: nhãn MỘT mục Emoji trên menu khay (mở bảng đầy đủ).
pub const EMOJI_MENU_LABEL: &str = crate::ui_strings_generated::MENU_EMOJI_PICKER_WIN;
pub const ID_OPEN_SETTINGS: u32 = 1050;
pub const ID_HEALTH_STATUS: u32 = 1060;
/// E70: Sức khỏe › Xuất log chẩn đoán (cùng luồng nút trong Hướng dẫn).
pub const ID_EXPORT_DIAG: u32 = 1061;
pub const ID_UNINSTALL: u32 = 1070;
pub const ID_EXIT: u32 = 1080;

pub struct TrayMenu {
    svc: Arc<SvcManager>,
    ipc: Arc<IpcServer>,
}

impl TrayMenu {
    pub fn new(svc: Arc<SvcManager>, ipc: Arc<IpcServer>) -> Self {
        Self { svc, ipc }
    }

    #[cfg(windows)]
    pub fn show_popup(&self, hwnd: HWND, x: i32, y: i32, current_app: Option<&str>) {
        // SAFETY: Tạo Win32 Popup Menu
        unsafe {
            let menu = match CreatePopupMenu() {
                Ok(m) => m,
                Err(_) => return,
            };

            // 1. Bật/Tắt gõ tiếng Việt
            let global_enabled = self.svc.is_global_enabled();
            let toggle_text = w(&state_label(
                crate::ui_strings_generated::MENU_TOGGLE_VI,
                global_enabled,
            ));
            let mut flags = MF_STRING;
            if global_enabled {
                flags |= MF_CHECKED;
            }
            let _ = AppendMenuW(
                menu,
                flags,
                ID_TOGGLE_GLOBAL as usize,
                PCWSTR(toggle_text.as_ptr()),
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

            let policy = textvn_config::policy::machine_policy();
            // 2. Chế độ gõ (Submenu: Telex, VNI, VIQR, Simple Telex)
            let method_menu = CreatePopupMenu().unwrap_or_default();
            let cur_method = self.svc.config().method;
            add_radio_menu_item(
                method_menu,
                crate::ui_strings_generated::METHOD_LABELS[0],
                ID_METHOD_TELEX,
                cur_method == Method::Telex,
            );
            add_radio_menu_item(
                method_menu,
                crate::ui_strings_generated::METHOD_LABELS[1],
                ID_METHOD_VNI,
                cur_method == Method::Vni,
            );
            add_radio_menu_item(
                method_menu,
                crate::ui_strings_generated::METHOD_LABELS[2],
                ID_METHOD_VIQR,
                cur_method == Method::Viqr,
            );
            add_radio_menu_item(
                method_menu,
                crate::ui_strings_generated::MENU_SIMPLE_TELEX,
                ID_METHOD_SIMPLE_TELEX,
                cur_method == Method::SimpleTelex,
            );
            let method_flags = if policy.is_locked("method") {
                MF_POPUP | MF_GRAYED
            } else {
                MF_POPUP
            };
            let _ = AppendMenuW(
                menu,
                method_flags,
                method_menu.0 as usize,
                PCWSTR(w(crate::ui_strings_generated::MENU_TYPING_MODE).as_ptr()),
            );

            // 3. Kiểu bỏ dấu (Submenu: Chuẩn mới / Cổ điển)
            let diacritic_menu = CreatePopupMenu().unwrap_or_default();
            let cur_style = self.svc.config().diacritic_style;
            add_radio_menu_item(
                diacritic_menu,
                crate::ui_strings_generated::RADIO_DIACRITIC_NEW,
                ID_DIACRITIC_NEW,
                cur_style == DiacriticStyle::New,
            );
            add_radio_menu_item(
                diacritic_menu,
                crate::ui_strings_generated::RADIO_DIACRITIC_OLD,
                ID_DIACRITIC_OLD,
                cur_style == DiacriticStyle::Old,
            );
            let diacritic_flags = if policy.is_locked("diacritic_style") {
                MF_POPUP | MF_GRAYED
            } else {
                MF_POPUP
            };
            let _ = AppendMenuW(
                menu,
                diacritic_flags,
                diacritic_menu.0 as usize,
                PCWSTR(w(crate::ui_strings_generated::MENU_DIACRITIC).as_ptr()),
            );

            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

            // 4. Per-app toggle cho app foreground gần nhất — nguồn là
            // `foreground::last_app()` (EVENT_SYSTEM_FOREGROUND, bỏ qua shell/tray).
            if let Some(app) = current_app {
                // R2-28: dấu tích = cái TIP thực sự làm (toàn cục AND override); toàn cục
                // đang E thì mục này mờ — override chỉ TẮT riêng được một app.
                let global_on = self.svc.is_global_enabled();
                let app_enabled = self.svc.effective_app_enabled(app);
                let app_label = crate::ui_strings_generated::ui_fmt(
                    if global_on {
                        crate::ui_strings_generated::MENU_VI_FOR_APP
                    } else {
                        crate::ui_strings_generated::MENU_VI_FOR_APP_GLOBAL_OFF
                    },
                    &[("app", app)],
                );
                let mut app_flags = MF_STRING;
                if app_enabled {
                    app_flags |= MF_CHECKED;
                }
                if !global_on {
                    app_flags |= MF_GRAYED;
                }
                let _ = AppendMenuW(
                    menu,
                    app_flags,
                    ID_CURRENT_APP_TOGGLE as usize,
                    PCWSTR(w(&app_label).as_ptr()),
                );
            }

            // 5. Hook legacy chỉ theo yêu cầu rõ ràng. Hook toàn cục + SendInput
            // là fallback cho game/app cũ, không phải đường mặc định TSF.
            let hook_available = crate::compatibility_hook_path().is_some();
            let hook_label = if hook_available {
                crate::ui_strings_generated::MENU_HOOK_ON_WIN
            } else {
                crate::ui_strings_generated::MENU_HOOK_NEEDS_PKG_WIN
            };
            let hook_flags = if hook_available {
                MF_STRING
            } else {
                MF_STRING | MF_GRAYED
            };
            let _ = AppendMenuW(
                menu,
                hook_flags,
                ID_HOOK_COMPAT_MODE as usize,
                PCWSTR(w(hook_label).as_ptr()),
            );

            // 5b. Trợ lý ngữ pháp (D20 kill-switch 1 bước · AS-023)
            let assist_enabled = self.svc.is_assist_enabled();
            let assist_label = state_label(crate::ui_strings_generated::GRP_ASSIST, assist_enabled);
            let mut assist_flags = MF_STRING;
            if assist_enabled {
                assist_flags |= MF_CHECKED;
            }
            let _ = AppendMenuW(
                menu,
                assist_flags,
                ID_TOGGLE_ASSIST as usize,
                PCWSTR(w(&assist_label).as_ptr()),
            );

            // 5c. Math & Science (P11) — ngay dưới "Trợ lý ngữ pháp", checkmark theo
            // `math.enabled` (nguồn sự thật: config; UI chính cũng đọc cùng khoá).
            let math_enabled = self.svc.is_math_enabled();
            let math_label =
                state_label(crate::ui_strings_generated::NAME_MATH_SCIENCE, math_enabled);
            let mut math_flags = MF_STRING;
            if math_enabled {
                math_flags |= MF_CHECKED;
            }
            if policy.is_locked("math.enabled") {
                math_flags |= MF_GRAYED;
            }
            let _ = AppendMenuW(
                menu,
                math_flags,
                ID_TOGGLE_MATH as usize,
                PCWSTR(w(&math_label).as_ptr()),
            );

            // 5d. QA-106: MỘT mục Emoji (như trước 0.2.105) — mở BẢNG ĐẦY ĐỦ (mọi nhóm, dòng chú
            // thích, tài liệu); không cướp focus. Bản 0.2.105 có 2 mục (bảng nhẹ + bảng đầy đủ).
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                ID_OPEN_EMOJI_PICKER as usize,
                PCWSTR(w(EMOJI_MENU_LABEL).as_ptr()),
            );

            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

            // 6. Cài đặt...
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                ID_OPEN_SETTINGS as usize,
                PCWSTR(w(crate::ui_strings_generated::MENU_SETTINGS).as_ptr()),
            );

            // 6b. Chẩn đoán & xuất log... — đặt thẳng ở cấp 1 menu khay (không giấu sâu trong submenu).
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                ID_EXPORT_DIAG as usize,
                PCWSTR(w(crate::ui_strings_generated::MENU_DIAG_DOTS).as_ptr()),
            );

            // 7. Sức khỏe / Trạng thái (Submenu)
            let health_menu = CreatePopupMenu().unwrap_or_default();
            let clients_count = self.ipc.active_clients();
            let clients_label = crate::ui_strings_generated::ui_fmt(
                crate::ui_strings_generated::MENU_CLIENTS,
                &[("n", &clients_count.to_string())],
            );
            let _ = AppendMenuW(
                health_menu,
                MF_STRING | MF_GRAYED,
                0,
                PCWSTR(w(&clients_label).as_ptr()),
            );
            let ver_label = crate::ui_strings_generated::ui_fmt(
                crate::ui_strings_generated::MENU_VERSION,
                &[("version", env!("CARGO_PKG_VERSION"))],
            );
            let _ = AppendMenuW(
                health_menu,
                MF_STRING | MF_GRAYED,
                0,
                PCWSTR(w(&ver_label).as_ptr()),
            );
            let _ = AppendMenuW(health_menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(
                health_menu,
                MF_STRING,
                ID_EXPORT_DIAG as usize,
                PCWSTR(w(crate::ui_strings_generated::MENU_DIAG_DOTS).as_ptr()),
            );
            let _ = AppendMenuW(
                menu,
                MF_POPUP,
                health_menu.0 as usize,
                PCWSTR(w(crate::ui_strings_generated::MENU_HEALTH_WIN).as_ptr()),
            );

            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

            // 8. Gỡ cài đặt
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                ID_UNINSTALL as usize,
                PCWSTR(w(crate::ui_strings_generated::MENU_UNINSTALL).as_ptr()),
            );

            // 9. Thoát
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                ID_EXIT as usize,
                PCWSTR(w(crate::ui_strings_generated::MENU_QUIT).as_ptr()),
            );

            let _ = SetForegroundWindow(hwnd);
            let _ = TrackPopupMenuEx(menu, TPM_RIGHTBUTTON.0, x, y, hwnd, None);
            // KB135788: sau TrackPopupMenuEx phải PostMessageW(WM_NULL) — nếu không
            // tray giữ foreground và click kế tiếp bị nuốt một lần (review R3 minor 7).
            let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
        }
    }

    /// Lưu xong thì báo các ứng dụng nạp lại; ghi tệp lỗi thì nói cho người dùng biết (E230), không im lặng.
    fn config_saved(&self, saved: std::result::Result<u64, textvn_config::DocError>) {
        match saved {
            Ok(ver) => self.ipc.broadcast_config_reload(ver),
            Err(textvn_config::DocError::Io) => crate::show_tray_notification(
                "TextVN",
                crate::ui_strings_generated::ERR_SAVE_CONFIG_MENU,
            ),
            // Mục bị chính sách của công ty khoá: giữ nguyên.
            Err(_) => {}
        }
    }

    /// Xử lý các command ID khi người dùng click vào mục menu.
    pub fn handle_command(&self, cmd_id: u32, current_app: Option<&str>) {
        match cmd_id {
            ID_TOGGLE_GLOBAL => {
                let (enabled, ver) = self.svc.toggle_global_enabled();
                self.ipc.broadcast_state_update("*", enabled, ver);
            }
            ID_METHOD_TELEX => {
                self.config_saved(self.svc.set_method(Method::Telex));
            }
            ID_METHOD_VNI => {
                self.config_saved(self.svc.set_method(Method::Vni));
            }
            ID_METHOD_VIQR => {
                self.config_saved(self.svc.set_method(Method::Viqr));
            }
            ID_METHOD_SIMPLE_TELEX => {
                self.config_saved(self.svc.set_method(Method::SimpleTelex));
            }
            ID_DIACRITIC_NEW => {
                self.config_saved(self.svc.set_diacritic_style(DiacriticStyle::New));
            }
            ID_DIACRITIC_OLD => {
                self.config_saved(self.svc.set_diacritic_style(DiacriticStyle::Old));
            }
            ID_CURRENT_APP_TOGGLE => {
                if let Some(app) = current_app {
                    // Đảo OVERRIDE (thiếu = bật); broadcast đúng giá trị override vì TIP
                    // lưu nó làm override của app (ipc_client::apply_update).
                    let next = !self.svc.app_override(app).unwrap_or(true);
                    let ver = self.svc.set_app_enabled(app, next);
                    // Ghi đĩa lỗi thì svc rollback — phát giá trị thực đang giữ.
                    let actual = self.svc.app_override(app).unwrap_or(true);
                    self.ipc.broadcast_state_update(app, actual, ver);
                }
            }
            ID_HOOK_COMPAT_MODE => {
                if crate::compatibility_hook_path().is_some() {
                    crate::notify_start_compatibility_hook();
                }
            }
            ID_TOGGLE_ASSIST => {
                let (enabled, ver) = self.svc.toggle_assist_enabled();
                self.ipc.broadcast_state_update("assist", enabled, ver);
                let msg = if enabled {
                    crate::ui_strings_generated::TOAST_ASSIST_ON
                } else {
                    crate::ui_strings_generated::TOAST_ASSIST_OFF
                };
                crate::show_tray_notification("TextVN", msg);
            }
            ID_TOGGLE_MATH => {
                // P11: toggle `math.enabled` — lưu config + ConfigReload để engine
                // nạp lại ngay; cửa sổ Cài đặt đang mở tự refresh qua refresh_if_open.
                if textvn_config::policy::machine_policy().is_locked("math.enabled") {
                    return;
                }
                let next = !self.svc.is_math_enabled();
                match self.svc.set_math_enabled(next) {
                    Ok(ver) => {
                        self.ipc.broadcast_config_reload(ver);
                        crate::settings_dialog::refresh_if_open();
                        let msg = if next {
                            crate::ui_strings_generated::TOAST_MATH_ON
                        } else {
                            crate::ui_strings_generated::TOAST_MATH_OFF
                        };
                        crate::show_tray_notification("TextVN", msg);
                    }
                    Err(_) => {
                        crate::show_tray_notification(
                            "TextVN",
                            crate::ui_strings_generated::ERR_SAVE_CONFIG_MENU,
                        );
                    }
                }
            }
            ID_OPEN_EMOJI_PICKER => {
                crate::emoji_popup::toggle_tray_emoji_popup();
            }
            ID_OPEN_SETTINGS => {
                crate::settings_dialog::show_settings_dialog(self.svc.clone(), self.ipc.clone());
            }
            ID_EXPORT_DIAG => {
                #[cfg(windows)]
                crate::settings_dialog::start_diag_export_detached();
            }
            ID_UNINSTALL => uninstall(&self.ipc),
            ID_EXIT => {
                #[cfg(windows)]
                unsafe {
                    PostQuitMessage(0);
                }
            }
            _ => {}
        }
    }
}

/// "Gỡ cài đặt": bản cài bằng Inno Setup có `unins000.exe` cạnh `TextVN.exe`; bản portable
/// không có trình gỡ → hỏi xác nhận, gỡ đăng ký TSF (HKCU) rồi thoát, để người dùng xoá
/// thư mục. Bản cũ gọi `TextVN-setup.exe /UNINSTALL` — file không tồn tại, bấm không có gì.
#[cfg(windows)]
fn uninstall(ipc: &crate::ipc_server::IpcServer) {
    let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
    else {
        return;
    };
    let unins = dir.join("unins000.exe");
    if unins.is_file() {
        // R2-99: mở trình gỡ rồi THOÁT tray ngay — tray còn chạy trong lúc gỡ thì khoá
        // TextVN.exe/DLL (gỡ không sạch). ShellExecute thay vì CreateProcess: trình gỡ
        // bản cài cho mọi người dùng cần UAC. Người dùng huỷ UAC → tray giữ nguyên.
        let file = w(&unins.to_string_lossy());
        // SAFETY: chuỗi NUL-terminated sống suốt lời gọi đồng bộ.
        let launched = unsafe {
            windows::Win32::UI::Shell::ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(file.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            )
        }
        .0 as isize
            > 32;
        if launched {
            ipc.broadcast_shutdown();
            // SAFETY: chỉ post message vào hàng đợi của thread UI hiện tại.
            unsafe { PostQuitMessage(0) };
        }
        return;
    }
    // Kênh Store (R2-04): MSIX không có hook gỡ cài đặt cho app full-trust — dọn phần
    // TextVN ghi NGOÀI gói (đăng ký TSF HKCU, Run value, Ctrl + Shift, thư mục
    // TextVN-Store/staging) rồi mở Cài đặt › Ứng dụng để gỡ chính gói Store.
    if let Some(ctx) = crate::store_win::detect_store_context() {
        let text = w(crate::ui_strings_generated::UNINSTALL_STORE_ASK_WIN);
        let title = w(crate::ui_strings_generated::MENU_UNINSTALL_WIN);
        // SAFETY: chuỗi NUL-terminated sống suốt lời gọi đồng bộ.
        let answer = unsafe {
            MessageBoxW(
                None,
                PCWSTR(text.as_ptr()),
                PCWSTR(title.as_ptr()),
                MB_YESNO | MB_ICONQUESTION,
            )
        };
        if answer != IDYES {
            return;
        }
        crate::store_win::store_cleanup(&ctx, false);
        crate::store_win::open_apps_settings();
        ipc.broadcast_shutdown();
        // SAFETY: chỉ post message vào hàng đợi của thread UI hiện tại.
        unsafe { PostQuitMessage(0) };
        return;
    }
    let text = w(crate::ui_strings_generated::UNINSTALL_PORTABLE_ASK_WIN);
    let title = w(crate::ui_strings_generated::MENU_UNINSTALL_WIN);
    // SAFETY: chuỗi NUL-terminated sống suốt lời gọi đồng bộ.
    let answer = unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_YESNO | MB_ICONQUESTION,
        )
    };
    if answer != IDYES {
        return;
    }
    // Mục tự khởi động trỏ vào thư mục sắp xoá thì bỏ luôn (bản cài khác giữ nguyên).
    let _ = crate::autostart::disable_autostart_for_dir(&dir);
    // Bản portable đã tự "dành Ctrl + Shift" ở lần chạy đầu (marker do tray ghi) → trả
    // lại phím tắt đổi bố cục cho Windows, như bộ cài làm khi gỡ (BUG-07). Marker
    // "declined" (người dùng từng chọn Không) thì không đụng phím tắt của họ.
    crate::restore_ctrl_shift_if_we_freed();
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // R2-30: chỉ gỡ đăng ký TIP nếu nó thuộc thư mục này (hoặc mồ côi) — gỡ một
    // thư mục portable cũ không được tắt bộ gõ của bản cài/Store đang dùng.
    let _ = std::process::Command::new(dir.join("textvn-cli.exe"))
        .arg("unregister")
        .arg("--if-owned-by")
        .arg(&dir)
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    // Các đường thoát khác đều broadcast Shutdown cho engine trước khi quit —
    // đường gỡ cài đặt từng bỏ sót nên hook mồ côi tới heartbeat timeout.
    ipc.broadcast_shutdown();
    // SAFETY: chỉ post message vào hàng đợi của thread UI hiện tại.
    unsafe { PostQuitMessage(0) };
}

#[cfg(not(windows))]
fn uninstall(_ipc: &crate::ipc_server::IpcServer) {}

/// Nhãn mục bật/tắt có trạng thái: `Trợ lý ngữ pháp (Đang bật)` — mẫu chữ lấy từ `data/ui/strings.toml`.
fn state_label(name: &str, on: bool) -> String {
    crate::ui_strings_generated::ui_fmt(
        if on {
            crate::ui_strings_generated::MENU_STATE_ON
        } else {
            crate::ui_strings_generated::MENU_STATE_OFF
        },
        &[("name", name)],
    )
}

#[cfg(windows)]
fn add_radio_menu_item(menu: HMENU, label: &str, id: u32, checked: bool) {
    let mut flags = MF_STRING;
    if checked {
        flags |= MF_CHECKED;
    }
    unsafe {
        let _ = AppendMenuW(menu, flags, id as usize, PCWSTR(w(label).as_ptr()));
    }
}

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_are_distinct_and_sequential() {
        let ids = [
            ID_TOGGLE_GLOBAL,
            ID_METHOD_TELEX,
            ID_METHOD_VNI,
            ID_METHOD_VIQR,
            ID_METHOD_SIMPLE_TELEX,
            ID_DIACRITIC_NEW,
            ID_DIACRITIC_OLD,
            ID_CURRENT_APP_TOGGLE,
            ID_HOOK_COMPAT_MODE,
            ID_TOGGLE_ASSIST,
            ID_TOGGLE_MATH,
            ID_OPEN_SETTINGS,
            ID_HEALTH_STATUS,
            ID_EXPORT_DIAG,
            ID_UNINSTALL,
            ID_EXIT,
        ];
        let mut set = std::collections::HashSet::new();
        for id in ids {
            assert!(set.insert(id), "Duplicate menu ID: {id}");
        }
        assert_eq!(ids.len(), 16);
    }

    /// QA-106 (E150): menu chuột phải chỉ có MỘT mục Emoji (0.2.105 có 2 mục gây rối) và mục đó mở
    /// Bảng Emoji ĐẦY ĐỦ. Dương: đúng 1 lần thêm mục emoji; âm: không còn id/handler bảng thứ hai;
    /// biên: nhãn có phím tắt để người dùng biết gọi nhanh.
    #[test]
    fn qa106_menu_chi_mot_muc_emoji_mo_bang_day_du() {
        let src = include_str!("menu.rs");
        let prod = &src[..src.find("#[cfg(test)]").expect("có mod test")];
        assert_eq!(
            prod.matches("ID_OPEN_EMOJI_PICKER as usize").count(),
            1,
            "đúng một mục Emoji trong menu"
        );
        assert!(
            !prod.contains("ID_OPEN_EMOJI_BROWSER"),
            "không còn mục thứ hai"
        );
        assert!(!prod.contains("toggle_tray_emoji_popup_browser"));
        assert!(prod.contains("crate::emoji_popup::toggle_tray_emoji_popup();"));
        assert!(EMOJI_MENU_LABEL.contains("Ctrl+Alt+E"));
        assert!(!EMOJI_MENU_LABEL.contains('&'), "nhãn menu không nuốt chữ");
    }
}
