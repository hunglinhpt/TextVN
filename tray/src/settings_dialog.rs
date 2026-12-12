// SPDX-License-Identifier: GPL-3.0-or-later
//! Giao diện Bảng điều khiển kiểu UniKey/EVKey thuần Win32 (WIN-052 / P1-4 §3).
//!
//! Thiết kế native Win32 GUI:
//! - Khởi động tức thì (<5ms), không tốn RAM, không cần framework nặng.
//! - Bảng điều khiển chuẩn: Kiểu gõ, Bảng mã, Tùy chọn gõ, Bỏ dấu mới/cũ, Khởi động cùng Windows.
//! - Nút "Ẩn vào khay" hoặc nút [X]/Esc ẩn về khay (bộ gõ vẫn chạy); nút "Thoát" tắt hẳn.
//! - Đồng bộ trạng thái tức thì với SvcManager và broadcast IPC reload.

use std::sync::atomic::AtomicIsize;
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
#[cfg(windows)]
use std::sync::Mutex;

#[cfg(windows)]
use textvn_config::{AssistMode, DiacriticStyle, DocError, MacroTrigger, Method, OutputCharset};

#[cfg(windows)]
use crate::autostart;
use crate::ipc_server::IpcServer;
use crate::svc::SvcManager;

#[cfg(windows)]
use windows::core::*;
#[cfg(windows)]
use windows::Win32::Foundation::*;
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::*;
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
#[cfg(windows)]
use windows::Win32::UI::Controls::{NMHDR, TCS_TABS};
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::*;

const SETTINGS_CLASS_NAME: &str = "TextVNSettingsDialogClass";

/// Bố cục được thiết kế trên lưới 900 đơn vị ngang, thu 2/3 rồi nhân DPI khi tạo
/// (manifest PerMonitorV2 → tọa độ là pixel thật, Windows không scale hộ).
/// Kích thước dưới đây là **vùng client**; khung cửa sổ tính bằng AdjustWindowRectEx
/// để thanh tiêu đề dày/mỏng (theme, DPI) không cắt mất hàng nút cuối.
const CLIENT_DESIGN_WIDTH: i32 = 900;
const CLIENT_DESIGN_HEIGHT: i32 = 840;
const COMPACT_SCALE: f64 = 2.0 / 3.0;

// Control IDs — bảng điều khiển
const ID_COMBO_CHARSET: isize = 2001;
const ID_COMBO_METHOD: isize = 2002;
const ID_CHK_AUTO_RESTORE: isize = 2003;
const ID_CHK_FREE_MARKING: isize = 2004;
const ID_CHK_AUTOSTART: isize = 2005;
const ID_CHK_GLOBAL_ENABLED: isize = 2006;
const ID_RAD_DIACRITIC_NEW: isize = 2007;
const ID_RAD_DIACRITIC_OLD: isize = 2008;
const ID_BTN_CLOSE: isize = 2010;
const ID_BTN_DEFAULT: isize = 2011;
const ID_BTN_EXIT: isize = 2012;
const ID_BTN_HELP: isize = 2013;
const ID_BTN_ABOUT: isize = 2014;
const ID_CHK_AUTO_CAPITALIZE: isize = 2016;
const ID_CHK_QUICK_TELEX: isize = 2017;
const ID_CHK_MACRO_WHEN_OFF: isize = 2018;
const ID_CHK_SUGGEST: isize = 2025;
const ID_CHK_SHOW_ON_STARTUP: isize = 2019;
const ID_BTN_MACROS: isize = 2020;
const ID_CHK_CTRL_SHIFT: isize = 2021;
// ID 2022 bỏ trống sau UI-MERGE (từng là nút "Từ điển EN...").
const ID_COMBO_ASSIST_MODE: isize = 2023;
const ID_LBL_ASSIST_HINT: isize = 4103;
// P7/P10 (0.2.74): tự học + Dream RSI nằm trong khung Trợ lý ngữ pháp.
const ID_CHK_STYLE: isize = 2026;
const ID_CHK_MATH: isize = 2028;
const ID_CHK_EMOJI_INLINE: isize = 2035;
const ID_BTN_STYLE_CLEAR: isize = 2027;
const ID_LBL_STYLE_STATS: isize = 4102;
// ID cho STATIC/GROUPBOX (không tương tác) — cần để re-layout theo DPI (WM_DPICHANGED).
const ID_LBL_BASE: isize = 3000;
// Control IDs — cửa sổ Gõ tắt
const ID_RAD_TRIGGER_TAB: isize = 2102;
const ID_RAD_TRIGGER_SPACE: isize = 2103;
/// IsDialogMessage gửi IDCANCEL khi nhấn Esc.
const IDCANCEL_CMD: isize = 2;

// Win32 Button/Edit Styles & Messages
const BS_GROUPBOX: u32 = 0x00000007;
const BS_AUTOCHECKBOX: u32 = 0x00000003;
const BS_AUTORADIOBUTTON: u32 = 0x00000009;
const BS_DEFPUSHBUTTON: u32 = 0x00000001;
const BS_PUSHBUTTON: u32 = 0x00000000;
const CBS_DROPDOWNLIST: u32 = 0x00000003;
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const BM_SETCHECK: u32 = 0x00F1;
const BM_GETCHECK: u32 = 0x00F0;
const BST_CHECKED: usize = 1;
const BST_UNCHECKED: usize = 0;
const CB_ADDSTRING: u32 = 0x0143;
const CB_SETCURSEL: u32 = 0x014E;
const CB_GETCURSEL: u32 = 0x0147;
const CBN_SELCHANGE: u32 = 1;

// SF-9 (P0-6 §5b, G22): nhãn bảng mã, phương thức, trợ lý ngữ pháp, About & URL dùng chung từ `data/ui/strings.toml`.
pub use crate::ui_strings_generated::ASSIST_MODE_HINTS;
use crate::ui_strings_generated::{ABOUT_DETAILS, ABOUT_TAGLINE};
// pub use: dùng ở code cfg(windows) VÀ test mọi OS — không được báo unused trên Linux/macOS.
#[cfg(any(windows, test))]
use crate::ui_strings_generated::{ASSIST_MODE_LABELS, CHARSET_LABELS, METHOD_LABELS};
pub use crate::ui_strings_generated::{
    BTN_WORDS, BTN_WORDS_HINT, TAB_ENGLISH_WORDS, TAB_MACROS, WORDS_WINDOW_TITLE,
};

fn about_text(version: &str) -> String {
    format!(
        "TextVN {version}\r\n{ABOUT_TAGLINE}\r\n\r\n{}",
        ABOUT_DETAILS.join("\r\n")
    )
}

/// Bài hướng dẫn: ghép các đoạn từ `data/ui/strings.toml` (cùng nguồn macOS/Linux; đoạn riêng Windows có hậu tố
/// `_win`). Xuống dòng kiểu Windows (CR LF) vì hộp thoại gốc cần.
fn help_text() -> String {
    use crate::ui_strings_generated as ug;
    let parts = [
        ug::HELP_TOGGLE_WIN.to_string(),
        [ug::HELP_TELEX, ug::HELP_VNI, ug::HELP_QUICK_TELEX].join("\n"),
        ug::HELP_MACRO.to_string(),
        ug::HELP_TRAY_WIN.to_string(),
        format!("{} {}", ug::HELP_MATH_INTRO_WIN, ug::HELP_MATH_BODY),
        ug::HELP_EMOJI_WIN.to_string(),
        ug::HELP_SETUP_WIN.to_string(),
        ug::HELP_DIAG.to_string(),
    ];
    parts.join("\n\n").replace('\n', "\r\n")
}

/// Trang Thảo luận / Báo lỗi / Math & Science — CÙNG URL trên Windows/macOS/Linux (sinh từ `data/ui/strings.toml`).
#[cfg(windows)]
use crate::ui_strings_generated::{
    URL_DISCUSSIONS as DISCUSSIONS_URL, URL_EMOJI_GUIDE as EMOJI_GUIDE_URL,
    URL_ISSUES as REPORT_ISSUE_URL, URL_MATH_GUIDE as MATH_GUIDE_URL,
};

static SETTINGS_HWND: AtomicIsize = AtomicIsize::new(0);

struct DialogContext {
    svc: Arc<SvcManager>,
    ipc: Arc<IpcServer>,
}

static DIALOG_CTX: std::sync::RwLock<Option<DialogContext>> = std::sync::RwLock::new(None);

fn with_ctx<R>(f: impl FnOnce(&DialogContext) -> R) -> Option<R> {
    DIALOG_CTX.read().ok()?.as_ref().map(f)
}

/// Hiển thị cửa sổ Bảng điều khiển TextVN (nếu đang ẩn thì hiện và đưa lên trước).
#[cfg(windows)]
pub fn show_settings_dialog(svc: Arc<SvcManager>, ipc: Arc<IpcServer>) {
    let existing_raw = SETTINGS_HWND.load(Ordering::Acquire);
    if existing_raw != 0 {
        let hwnd = HWND(existing_raw as *mut std::ffi::c_void);
        if unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
            return;
        }
    }

    if let Ok(mut lock) = DIALOG_CTX.write() {
        *lock = Some(DialogContext { svc, ipc });
    }

    create_and_show_window();
}

/// QA-106 `--ui-snapshot`: HWND Bảng điều khiển đang mở.
#[cfg(windows)]
pub(crate) fn snapshot_settings_hwnd() -> HWND {
    HWND(SETTINGS_HWND.load(Ordering::Acquire) as *mut std::ffi::c_void)
}

/// QA-106 `--ui-snapshot`: mở cửa sổ "Gõ tắt & Từ điển" như bấm nút, trả HWND.
#[cfg(windows)]
pub(crate) fn snapshot_open_words(owner: HWND) -> HWND {
    show_words_tabs_dialog(owner);
    HWND(WORDSTABS_HWND.load(Ordering::Acquire) as *mut std::ffi::c_void)
}

/// QA-106 `--ui-snapshot`: chuyển tab như người dùng bấm (cùng đường TCN_SELCHANGE).
#[cfg(windows)]
pub(crate) fn snapshot_words_select_tab(hwnd: HWND, tab: usize) {
    use windows::Win32::UI::Controls::TCM_SETCURSEL;
    let Ok(t) = (unsafe { GetDlgItem(Some(hwnd), ID_TAB_WORDS as i32) }) else {
        return;
    };
    unsafe {
        SendMessageW(t, TCM_SETCURSEL, Some(WPARAM(tab)), Some(LPARAM(0)));
    }
    let st_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WordsTabsState };
    if let Some(st) = unsafe { st_ptr.as_mut() } {
        wordstabs_capture_edit(hwnd, st);
        st.tab = wordstabs_current_tab(hwnd);
        wordstabs_load_tab(hwnd, st);
    }
}

#[cfg(not(windows))]
pub fn show_settings_dialog(_svc: Arc<SvcManager>, _ipc: Arc<IpcServer>) {
    println!("Cài đặt TextVN chỉ khả dụng trên Windows.");
}

#[cfg(windows)]
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Nạp động `GetDpiForSystem` từ `user32.dll` (chỉ có từ Windows 10 1607 — E66):
/// tránh lỗi loader `STATUS_ENTRYPOINT_NOT_FOUND` trên Windows 10 1507/1511/LTSB 2015.
#[cfg(windows)]
fn dynamic_get_dpi_for_system() -> u32 {
    type FnType = unsafe extern "system" fn() -> u32;
    static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
    let f = *FN.get_or_init(|| unsafe {
        let h = GetModuleHandleW(w!("user32.dll")).ok()?;
        let p = GetProcAddress(h, s!("GetDpiForSystem"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            FnType,
        >(p))
    });
    f.map_or(0, |call| unsafe { call() })
}

/// Nạp động `GetDpiForWindow` từ `user32.dll` (Windows 10 1607+ — E66).
#[cfg(windows)]
fn dynamic_get_dpi_for_window(hwnd: HWND) -> u32 {
    type FnType = unsafe extern "system" fn(HWND) -> u32;
    static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
    let f = *FN.get_or_init(|| unsafe {
        let h = GetModuleHandleW(w!("user32.dll")).ok()?;
        let p = GetProcAddress(h, s!("GetDpiForWindow"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            FnType,
        >(p))
    });
    f.map_or(0, |call| unsafe { call(hwnd) })
}

/// DPI để ước lượng TRƯỚC khi có cửa sổ. Dùng `GetDpiForSystem` (nạp động cho
/// Win10 1607+ / Win11, PerMonitorV2); `GetDeviceCaps(LOGPIXELSX)` là fallback
/// cho Win10 1507/1511/LTSB 2015 (B9/B10/E66).
#[cfg(windows)]
fn system_dpi() -> i32 {
    let dpi = dynamic_get_dpi_for_system() as i32;
    if dpi > 0 {
        return dpi;
    }
    unsafe {
        let hdc = GetDC(None);
        if hdc.is_invalid() {
            return 96;
        }
        let dpi = GetDeviceCaps(Some(hdc), LOGPIXELSX);
        let _ = ReleaseDC(None, hdc);
        if dpi <= 0 {
            96
        } else {
            dpi
        }
    }
}

/// DPI thật của cửa sổ đang nằm trên màn hình nào — nguồn chuẩn để layout
/// control SAU khi cửa sổ được tạo (PerMonitorV2: DPI theo monitor).
#[cfg(windows)]
fn window_dpi(hwnd: HWND) -> i32 {
    let dpi = dynamic_get_dpi_for_window(hwnd) as i32;
    if dpi > 0 {
        dpi
    } else {
        system_dpi()
    }
}

/// Tọa độ (x, y) để cửa sổ `width`x`height` nằm giữa vùng làm việc của
/// màn hình chính (tránh thanh tác vụ). Lấy work area qua
/// SystemParametersInfoW(SPI_GETWORKAREA), fallback về tâm màn hình chính.
#[cfg(windows)]
fn center_on_work_area(width: i32, height: i32) -> (i32, i32) {
    let mut wa: RECT = unsafe { std::mem::zeroed() };
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut wa as *mut RECT as *mut std::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    let (cx, cy) = match ok {
        Ok(()) => ((wa.left + wa.right) / 2, (wa.top + wa.bottom) / 2),
        Err(_) => unsafe {
            (
                GetSystemMetrics(SM_CXSCREEN) / 2,
                GetSystemMetrics(SM_CYSCREEN) / 2,
            )
        },
    };
    (cx - width / 2, cy - height / 2)
}

/// Kích thước khung cửa sổ (pixel thật) cho vùng client thiết kế `design_w`x`design_h`.
#[cfg(windows)]
fn window_size_for_client(
    design_w: i32,
    design_h: i32,
    dpi: i32,
    style: WINDOW_STYLE,
) -> (i32, i32) {
    let scale = COMPACT_SCALE * dpi as f64 / 96.0;
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: (design_w as f64 * scale).round() as i32,
        bottom: (design_h as f64 * scale).round() as i32,
    };
    // SAFETY: rc là biến cục bộ hợp lệ trong suốt lời gọi.
    let _ = unsafe { AdjustWindowRectEx(&mut rc, style, false, WINDOW_EX_STYLE::default()) };
    (rc.right - rc.left, rc.bottom - rc.top)
}

#[cfg(windows)]
fn register_class(name: &[u16], proc: WNDPROC, h_instance: HINSTANCE) {
    let wc = WNDCLASSW {
        lpfnWndProc: proc,
        hInstance: h_instance,
        lpszClassName: PCWSTR(name.as_ptr()),
        hbrBackground: HBRUSH((COLOR_BTNFACE.0 + 1) as *mut std::ffi::c_void),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        // Icon title bar / Alt-Tab: trước đây thiếu → cửa sổ dùng icon Windows
        // mặc định thay vì icon TextVN (Windows có sẵn qua tray + PE resource).
        hIcon: crate::icons::load_app_icon(h_instance, crate::icons::IDI_ICON_T, "textvn.ico"),
        ..Default::default()
    };
    // Đăng ký lần hai (mở lại dialog) trả lỗi "class đã tồn tại" — vô hại.
    let _ = unsafe { RegisterClassW(&wc) };
}

#[cfg(windows)]
fn create_and_show_window() {
    let class_name = w(SETTINGS_CLASS_NAME);
    let title = w(crate::ui_strings_generated::TITLE_SETTINGS);
    let h_instance: HINSTANCE = unsafe { GetModuleHandleW(None).unwrap_or_default() }.into();
    register_class(&class_name, Some(dialog_wnd_proc), h_instance);

    let dpi = system_dpi();
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let (width, height) =
        window_size_for_client(CLIENT_DESIGN_WIDTH, CLIENT_DESIGN_HEIGHT, dpi, style);
    // Canh giữa vùng làm việc (không bị thanh tác vụ che)
    let (x, y) = center_on_work_area(width, height);

    let hwnd = match unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            style,
            x,
            y,
            width,
            height,
            None,
            None,
            Some(h_instance),
            None,
        )
    } {
        Ok(h) => h,
        Err(e) => {
            eprintln!("Failed to create settings window: {e}");
            return;
        }
    };

    SETTINGS_HWND.store(hwnd.0 as isize, Ordering::Release);

    // DPI theo MONITOR thật của cửa sổ (khác ước lượng system khi máy có
    // nhiều màn hình scaling khác nhau): resize lại đúng cỡ rồi mới layout
    // control — chống tràn/cắt chữ (B9/B10).
    let win_dpi = window_dpi(hwnd);
    if win_dpi != dpi {
        let (width, height) =
            window_size_for_client(CLIENT_DESIGN_WIDTH, CLIENT_DESIGN_HEIGHT, win_dpi, style);
        let (x, y) = center_on_work_area(width, height);
        let _ = unsafe {
            SetWindowPos(
                HWND(hwnd.0),
                None,
                x,
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    }
    create_dialog_controls(hwnd, h_instance, win_dpi);
    populate_controls_from_config(hwnd);

    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn create_control(
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    id: isize,
    h_instance: HINSTANCE,
) -> HWND {
    create_control_ex(
        WINDOW_EX_STYLE::default(),
        class,
        text,
        style,
        (x, y, w, h),
        parent,
        id,
        h_instance,
    )
}

#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn create_control_ex(
    ex_style: WINDOW_EX_STYLE,
    class: &str,
    text: &str,
    style: u32,
    (x, y, w, h): (i32, i32, i32, i32),
    parent: HWND,
    id: isize,
    h_instance: HINSTANCE,
) -> HWND {
    let class_w = self::w(class);
    // QA-106 (E148): BUTTON/STATIC coi `&` là phím tắt ⇒ nhân đôi để hiện đúng chữ.
    let text_w = if class.eq_ignore_ascii_case("BUTTON") || class.eq_ignore_ascii_case("STATIC") {
        self::w(&win_label(text))
    } else {
        self::w(text)
    };
    unsafe {
        CreateWindowExW(
            ex_style,
            PCWSTR(class_w.as_ptr()),
            PCWSTR(text_w.as_ptr()),
            WINDOW_STYLE(style | WS_CHILD.0 | WS_VISIBLE.0),
            x,
            y,
            w,
            h,
            Some(parent),
            Some(HMENU(id as *mut std::ffi::c_void)),
            Some(h_instance),
            None,
        )
        .unwrap_or_default()
    }
}

/// Font GUI 9pt theo TỪNG DPI (R2-39): Bảng điều khiển và cửa sổ "Gõ tắt..."/"Từ điển
/// EN" có thể nằm trên hai màn hình khác DPI cùng lúc. Bản cũ giữ MỘT font và xoá nó khi
/// DPI khác được yêu cầu — control của cửa sổ kia còn đang dùng font đó nên rơi về font
/// System, chữ bị cắt. Số DPI khác nhau rất ít (≤ số màn hình) → giữ tới khi Bảng điều
/// khiển bị huỷ (cửa sổ con thuộc nó bị huỷ trước).
#[cfg(windows)]
static UI_FONTS: std::sync::Mutex<Vec<(i32, isize)>> = std::sync::Mutex::new(Vec::new());

/// Font GUI 9pt cho DPI yêu cầu (tạo một lần cho mỗi DPI); lỗi thì dùng stock font.
#[cfg(windows)]
fn scaled_gui_font(dpi: i32) -> HGDIOBJ {
    let stock = || unsafe { GetStockObject(DEFAULT_GUI_FONT) };
    let Ok(mut fonts) = UI_FONTS.lock() else {
        return stock();
    };
    if let Some(&(_, font)) = fonts.iter().find(|(d, _)| *d == dpi) {
        return HGDIOBJ(font as *mut std::ffi::c_void);
    }
    let new_font = unsafe {
        let stock = GetStockObject(DEFAULT_GUI_FONT);
        let mut lf: LOGFONTW = std::mem::zeroed();
        let got = GetObjectW(
            stock,
            std::mem::size_of::<LOGFONTW>() as i32,
            Some(&mut lf as *mut LOGFONTW as *mut std::ffi::c_void),
        );
        if got == 0 {
            return stock;
        }
        lf.lfHeight = -(9 * dpi / 72); // 9pt tại DPI hiện tại
        let f = CreateFontIndirectW(&lf);
        if f.is_invalid() {
            return stock;
        }
        HGDIOBJ(f.0)
    };
    fonts.push((dpi, new_font.0 as isize));
    new_font
}

/// Xoá mọi font đã tạo — chỉ gọi khi Bảng điều khiển bị huỷ.
#[cfg(windows)]
fn delete_ui_fonts() {
    if let Ok(mut fonts) = UI_FONTS.lock() {
        for (_, font) in fonts.drain(..) {
            let _ = unsafe { DeleteObject(HGDIOBJ(font as *mut std::ffi::c_void)) };
        }
    }
}

/// Xử lý WM_DPICHANGED: resize theo RECT hệ thống đề xuất, tạo lại font rồi
/// re-layout toàn bộ control theo DPI mới (bug: dialog di chuyển giữa màn
/// hình có độ phân giải/DPI khác nhau bị lệch kích thước hoặc tràn màn hình).
#[cfg(windows)]
unsafe fn apply_dpi_change(hwnd: HWND, wparam: WPARAM, lparam: LPARAM, relayout: fn(HWND, i32)) {
    // HIWORD(wParam) = DPI Y mới (PerMonitorV2).
    let new_dpi = ((wparam.0 >> 16) & 0xffff) as i32;
    if new_dpi <= 0 {
        return;
    }
    let rc = *(lparam.0 as *const RECT);
    let _ = SetWindowPos(
        hwnd,
        None,
        rc.left,
        rc.top,
        rc.right - rc.left,
        rc.bottom - rc.top,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    relayout(hwnd, new_dpi);
}

#[cfg(windows)]
fn set_font(ctrl: HWND, font: HGDIOBJ) {
    unsafe {
        let _ = SendMessageW(
            ctrl,
            WM_SETFONT,
            Some(WPARAM(font.0 as usize)),
            Some(LPARAM(1)),
        );
    }
}

/// QA-106 (E148): control Win32 BUTTON/STATIC (và nút TaskDialog) coi `&` là dấu phím tắt —
/// `"Gõ tắt & Từ điển..."` hiện thành `"Gõ tắt _Từ điển..."` (mất chữ `&`), `"Math & Science"`
/// cũng vậy. Chuỗi chung (strings.toml) giữ `&` tự nhiên cho GTK/AppKit; riêng Windows nhân đôi
/// `&` ở MỘT chỗ khi tạo control. Không dùng phím tắt `&x` ở đâu trong tray.
#[cfg_attr(not(windows), allow(dead_code))]
fn win_label(text: &str) -> String {
    text.replace('&', "&&")
}

/// Hàng nút cuối Bảng điều khiển — thứ tự trái → phải.
#[cfg(windows)]
const BUTTON_ROW_IDS: [isize; 6] = [
    ID_BTN_HELP,
    ID_BTN_ABOUT,
    ID_BTN_MACROS,
    ID_BTN_DEFAULT,
    ID_BTN_CLOSE,
    ID_BTN_EXIT,
];

/// Biểu tượng đầu nhãn nút "Gõ tắt & Từ điển..." — nhãn chữ là hằng chung 3 OS (strings.toml),
/// biểu tượng như 5 nút còn lại thêm ở lớp Windows (Linux/macOS dùng icon native).
#[cfg(windows)]
const BTN_WORDS_ICON: &str = "\u{270E}  ";

/// Chữ hiển thị thật của control (trước khi nhân đôi `&`).
#[cfg(windows)]
fn display_text(c: &Ctl) -> String {
    if c.id == ID_BTN_MACROS {
        format!("{BTN_WORDS_ICON}{}", c.text)
    } else {
        c.text.to_string()
    }
}

/// QA-106: xếp hàng nút từ `left` tới `right` (px), khoảng cách bằng nhau, CÀNG ĐỀU CÀNG TỐT:
/// mọi nút cùng một bề rộng `W`; chỉ nút có chữ (+ 2·`pad`) rộng hơn `W` mới được đúng phần cần
/// (chia kiểu "rót nước"). Không nút nào cắt chữ, hàng chạm đủ hai mép. Chữ quá dài so với cả hàng
/// ⇒ thu theo tỉ lệ (vẫn nằm trọn trong hàng). Trả `(x, rộng)` theo thứ tự đầu vào.
#[cfg_attr(not(windows), allow(dead_code))]
fn button_row_layout(text_w: &[i32], left: i32, right: i32, gap: i32, pad: i32) -> Vec<(i32, i32)> {
    let n = text_w.len();
    if n == 0 {
        return Vec::new();
    }
    let avail = (right - left - gap * (n as i32 - 1)).max(n as i32);
    let need: Vec<i32> = text_w.iter().map(|t| t + 2 * pad).collect();
    let total: i32 = need.iter().sum();
    let widths: Vec<i32> = if total <= avail {
        // Rót nước: tìm W để Σ max(need_i, W) = avail.
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(need[i]));
        let mut fixed_sum = 0;
        let mut k = 0; // số nút giữ đúng `need` (rộng nhất trước)
        let w_eq = loop {
            let w = (avail - fixed_sum) / (n - k) as i32;
            if k < n && need[order[k]] > w {
                fixed_sum += need[order[k]];
                k += 1;
            } else {
                break w;
            }
        };
        let mut ws: Vec<i32> = (0..n)
            .map(|i| {
                if order[..k].contains(&i) {
                    need[i]
                } else {
                    w_eq
                }
            })
            .collect();
        // Phần lẻ (< số nút đều) chia từ trái sang cho các nút đều.
        let mut rest = avail - ws.iter().sum::<i32>();
        for (i, w) in ws.iter_mut().enumerate() {
            if rest == 0 {
                break;
            }
            if !order[..k].contains(&i) {
                *w += 1;
                rest -= 1;
            }
        }
        ws
    } else {
        let mut ws: Vec<i32> = need
            .iter()
            .map(|w| ((*w as i64 * avail as i64) / total as i64) as i32)
            .collect();
        let short = avail - ws.iter().sum::<i32>();
        if let Some(last) = ws.last_mut() {
            *last += short;
        }
        ws
    };
    let mut x = left;
    widths
        .into_iter()
        .map(|w| {
            let r = (x, w);
            x += w + gap;
            r
        })
        .collect()
}

/// Đo chữ từng nút bằng font thật của nút rồi xếp lại hàng nút (lúc tạo + mỗi lần đổi DPI).
#[cfg(windows)]
fn layout_button_row(parent: HWND, dpi: i32) {
    use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC};
    let scale = COMPACT_SCALE * dpi as f64 / 96.0;
    let k = |v: i32| -> i32 { ((v as f64) * scale).round() as i32 };
    let mut hwnds = Vec::with_capacity(BUTTON_ROW_IDS.len());
    let mut text_w = Vec::with_capacity(BUTTON_ROW_IDS.len());
    let font = scaled_gui_font(dpi);
    unsafe {
        let hdc = GetDC(Some(parent));
        let old = SelectObject(hdc, font);
        for id in BUTTON_ROW_IDS {
            let Ok(h) = GetDlgItem(Some(parent), id as i32) else {
                continue;
            };
            let Some(c) = DIALOG_LAYOUT.iter().find(|c| c.id == id) else {
                continue;
            };
            // Đo bằng DrawText(DT_CALCRECT) — CÙNG đường vẽ của nút (có font fallback cho biểu
            // tượng); GetTextExtentPoint32 không fallback nên đo biểu tượng quá rộng.
            let mut wide: Vec<u16> = win_label(&display_text(c)).encode_utf16().collect();
            let mut rc = RECT::default();
            let _ = DrawTextW(hdc, &mut wide, &mut rc, DT_CALCRECT | DT_SINGLELINE);
            hwnds.push((h, c.rect));
            text_w.push(rc.right - rc.left);
        }
        SelectObject(hdc, old);
        ReleaseDC(Some(parent), hdc);
    }
    let first = DIALOG_LAYOUT[0].rect; // groupbox "Điều khiển": mép trái/phải chuẩn
                                       // Đệm 12 đơn vị mỗi bên (≈ 8 px ở 100 %): đủ thoáng mà vẫn để phần dư chia đều cho các nút.
    let slots = button_row_layout(&text_w, k(first.0), k(first.0 + first.2), k(8), k(12));
    for ((h, (_, y, _, ch)), (x, w)) in hwnds.into_iter().zip(slots) {
        let _ = unsafe { SetWindowPos(h, None, x, k(y), w, k(ch), SWP_NOZORDER | SWP_NOACTIVATE) };
    }
}

/// Một control trong bảng layout (tọa độ theo lưới thiết kế 900 đơn vị).
#[cfg(windows)]
struct Ctl {
    class: &'static str,
    text: &'static str,
    style: u32,
    rect: (i32, i32, i32, i32),
    id: isize,
}

#[cfg(windows)]
const fn ctl(
    class: &'static str,
    text: &'static str,
    style: u32,
    rect: (i32, i32, i32, i32),
    id: isize,
) -> Ctl {
    Ctl {
        class,
        text,
        style,
        rect,
        id,
    }
}

#[cfg(windows)]
const CHK: u32 = BS_AUTOCHECKBOX | WS_TABSTOP.0;
#[cfg(windows)]
const BTN: u32 = BS_PUSHBUTTON | WS_TABSTOP.0;
#[cfg(windows)]
const L: i32 = 32; // cột trái
#[cfg(windows)]
const R: i32 = 470; // cột phải
#[cfg(windows)]
const CW: i32 = 420; // bề rộng một ô trong cột

/// Bảng layout bảng điều khiển (tọa độ theo lưới thiết kế 900 đơn vị).
/// Dùng ở MỌI lần tạo control VÀ khi re-layout sau WM_DPICHANGED — sửa một chỗ.
/// Thứ tự trong mảng = thứ tự Tab; WS_GROUP mở nhóm radio mới.
#[cfg(windows)]
const DIALOG_LAYOUT: [Ctl; 36] = [
    // 1. Điều khiển
    ctl(
        "BUTTON",
        crate::ui_strings_generated::GRP_CONTROL,
        BS_GROUPBOX,
        (15, 12, 870, 120),
        ID_LBL_BASE,
    ),
    ctl(
        "STATIC",
        crate::ui_strings_generated::LBL_CHARSET,
        0,
        (L, 49, 85, 30),
        ID_LBL_BASE + 1,
    ),
    ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL.0 | WS_TABSTOP.0 | WS_GROUP.0,
        (122, 46, 300, 200),
        ID_COMBO_CHARSET,
    ),
    ctl(
        "STATIC",
        crate::ui_strings_generated::LBL_METHOD,
        0,
        (R, 49, 85, 30),
        ID_LBL_BASE + 2,
    ),
    ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL.0 | WS_TABSTOP.0,
        (560, 46, 300, 200),
        ID_COMBO_METHOD,
    ),
    ctl(
        "STATIC",
        crate::ui_strings_generated::LBL_SWITCH_KEY,
        0,
        (L, 93, 130, 30),
        ID_LBL_BASE + 3,
    ),
    ctl(
        "STATIC",
        crate::ui_strings_generated::VAL_SWITCH_KEY,
        0,
        (170, 93, 690, 30),
        ID_LBL_BASE + 4,
    ),
    // 2. Tùy chọn gõ — 2 cột, 4 hàng
    ctl(
        "BUTTON",
        crate::ui_strings_generated::GRP_TYPING,
        BS_GROUPBOX,
        (15, 142, 870, 289),
        ID_LBL_BASE + 5,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_VIETNAMESE,
        CHK,
        (L, 176, CW, 32),
        ID_CHK_GLOBAL_ENABLED,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::RADIO_DIACRITIC_NEW,
        BS_AUTORADIOBUTTON | WS_TABSTOP.0 | WS_GROUP.0,
        (R, 176, 400, 32),
        ID_RAD_DIACRITIC_NEW,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::RADIO_DIACRITIC_OLD,
        BS_AUTORADIOBUTTON,
        (R, 218, 400, 32),
        ID_RAD_DIACRITIC_OLD,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_AUTO_RESTORE_ENGLISH,
        CHK | WS_GROUP.0,
        // Full bề rộng cột: nhãn dài bị CẮT khi thu hẹp ("...gõ sa") — sự cố
        // 2026-10-03, xem win-test-common-errors B9. Nút "Từ điển EN..." nằm
        // ở HÀNG NÚT dưới như Linux.
        (L, 218, CW, 32),
        ID_CHK_AUTO_RESTORE,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_FREE_MARKING,
        CHK,
        (L, 260, CW, 32),
        ID_CHK_FREE_MARKING,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_AUTO_CAPITALIZE,
        CHK,
        (R, 260, 400, 32),
        ID_CHK_AUTO_CAPITALIZE,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_QUICK_TELEX,
        CHK,
        (L, 302, CW, 32),
        ID_CHK_QUICK_TELEX,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_MACRO_VI_OFF,
        CHK,
        (R, 302, 400, 32),
        ID_CHK_MACRO_WHEN_OFF,
    ),
    // P6 (parity Windows/macOS/Linux): dự đoán văn bản opt-in — thiếu toggle
    // này làm dự đoán KHÔNG THỂ bật (bug 0.2.49).
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_SUGGEST,
        CHK,
        (L, 344, CW, 32),
        ID_CHK_SUGGEST,
    ),
    // P11: Math & Science — checkbox trong "Tùy chọn gõ", cột phải cùng hàng với
    // "Gợi ý hoàn tất từ" (không nới khung, không cắt nhãn ở DPI nhỏ).
    ctl(
        "BUTTON",
        crate::ui_strings_generated::NAME_MATH_SCIENCE,
        CHK,
        (R, 344, 400, 32),
        ID_CHK_MATH,
    ),
    // EMOJI-6a: gợi ý emoji inline khi gõ `:` — nhãn chung 3 OS từ strings.toml.
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_EMOJI_INLINE,
        CHK,
        (L, 386, CW, 32),
        ID_CHK_EMOJI_INLINE,
    ),
    // 3. Trợ lý ngữ pháp
    ctl(
        "BUTTON",
        crate::ui_strings_generated::GRP_ASSIST,
        BS_GROUPBOX,
        (15, 441, 870, 192),
        ID_LBL_BASE + 7,
    ),
    ctl(
        "STATIC",
        crate::ui_strings_generated::LBL_MODE,
        0,
        (L, 479, 95, 30),
        ID_LBL_BASE + 8,
    ),
    ctl(
        "COMBOBOX",
        "",
        CBS_DROPDOWNLIST | WS_VSCROLL.0 | WS_TABSTOP.0 | WS_GROUP.0,
        (135, 476, 735, 200),
        ID_COMBO_ASSIST_MODE,
    ),
    // Một lựa chọn duy nhất ở trên; dòng này giải thích chế độ đang chọn (đổi theo lựa chọn).
    ctl("STATIC", "", 0, (L, 516, 838, 30), ID_LBL_ASSIST_HINT),
    // Tự học (P7) + Dream RSI (P10): công tắt, nút xoá dữ liệu, dòng số liệu. Bật mặc định
    // (0.2.74); chỉ học trên máy này, không học ở ô mật khẩu/terminal.
    ctl(
        "BUTTON",
        STYLE_CHECKBOX_LABEL,
        CHK,
        (L, 559, 600, 32),
        ID_CHK_STYLE,
    ),
    ctl(
        "BUTTON",
        STYLE_CLEAR_LABEL,
        BTN,
        (650, 555, 220, 38),
        ID_BTN_STYLE_CLEAR,
    ),
    ctl("STATIC", "", 0, (L, 599, 838, 28), ID_LBL_STYLE_STATS),
    // 4. Hệ thống (chỉ Windows — Linux do IBus/Fcitx5 tự khởi động)
    ctl(
        "BUTTON",
        crate::ui_strings_generated::GRP_SYSTEM,
        BS_GROUPBOX,
        (15, 643, 870, 124),
        ID_LBL_BASE + 6,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_AUTOSTART_WIN,
        CHK,
        (L, 677, CW, 32),
        ID_CHK_AUTOSTART,
    ),
    ctl(
        "BUTTON",
        crate::ui_strings_generated::CHK_SHOW_ON_START,
        CHK,
        (R, 677, 400, 32),
        ID_CHK_SHOW_ON_STARTUP,
    ),
    ctl(
        "BUTTON",
        "Dành Ctrl + Shift cho TextVN (tắt phím đổi bàn phím của Windows)",
        CHK,
        (L, 719, 830, 32),
        ID_CHK_CTRL_SHIFT,
    ),
    // 5. Hàng nút: thông tin/công cụ (trái) · thao tác (phải). Mỗi nút có biểu tượng + gợi ý
    // (`BUTTON_HINTS`). "Ẩn vào khay" ≠ "Thoát": tên cũ "Đóng"/"Kết thúc" khiến người dùng
    // tưởng Đóng là tắt ứng dụng.
    ctl(
        "BUTTON",
        "\u{2753}  Hướng dẫn",
        BTN,
        (15, 777, 138, 48),
        ID_BTN_HELP,
    ),
    ctl(
        "BUTTON",
        "\u{2139}  Thông tin",
        BTN,
        (161, 777, 138, 48),
        ID_BTN_ABOUT,
    ),
    // UI-MERGE (P0-11 §4 phương án A): một nút "Gõ tắt & Từ điển..." thay cho hai nút
    // "Gõ tắt..." + "Từ điển EN..."; 6 nút giãn đều trên cùng một hàng (3 OS thống nhất).
    ctl("BUTTON", BTN_WORDS, BTN, (307, 777, 138, 48), ID_BTN_MACROS),
    ctl(
        "BUTTON",
        "\u{21BA}  Mặc định",
        BTN,
        (453, 777, 138, 48),
        ID_BTN_DEFAULT,
    ),
    // Ẩn vào khay đưa cửa sổ về khay (bộ gõ vẫn chạy); Thoát tắt hẳn ứng dụng.
    ctl(
        "BUTTON",
        "\u{2B07}  Ẩn vào khay",
        BS_DEFPUSHBUTTON | WS_TABSTOP.0,
        (599, 777, 138, 48),
        ID_BTN_CLOSE,
    ),
    ctl(
        "BUTTON",
        "\u{23FB}  Thoát",
        BTN,
        (745, 777, 138, 48),
        ID_BTN_EXIT,
    ),
];

/// Đặt lại vị trí/kích thước toàn bộ control theo DPI — chạy lúc tạo VÀ khi
/// dialog bị kéo sang màn hình khác DPI (WM_DPICHANGED, bug di chuyển đa màn).
#[cfg(windows)]
fn layout_dialog_controls(parent: HWND, dpi: i32) {
    let scale = COMPACT_SCALE * dpi as f64 / 96.0;
    let k = |v: i32| -> i32 { ((v as f64) * scale).round() as i32 };
    for c in &DIALOG_LAYOUT {
        let Ok(h) = (unsafe { GetDlgItem(Some(parent), c.id as i32) }) else {
            continue;
        };
        let (x, y, cw, ch) = c.rect;
        let _ = unsafe {
            SetWindowPos(
                h,
                None,
                k(x),
                k(y),
                k(cw),
                k(ch),
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    }
    layout_button_row(parent, dpi);
}

/// Gợiý (tooltip) của hàng nút — người dùng phải phân biệt được "Ẩn vào khay" và "Thoát".
#[cfg(windows)]
const BUTTON_HINTS: [(isize, &str); 6] = [
    (ID_BTN_HELP, crate::ui_strings_generated::TIP_HELP),
    (ID_BTN_ABOUT, crate::ui_strings_generated::TIP_ABOUT),
    (ID_BTN_MACROS, BTN_WORDS_HINT),
    (ID_BTN_DEFAULT, crate::ui_strings_generated::TIP_DEFAULTS),
    (ID_BTN_CLOSE, crate::ui_strings_generated::TIP_CLOSE_WIN),
    (ID_BTN_EXIT, crate::ui_strings_generated::TIP_EXIT_WIN),
];

/// Tooltip cho hàng nút (`TTF_SUBCLASS`: control tự chuyển chuột cho tooltip).
#[cfg(windows)]
fn add_button_tooltips(parent: HWND, h_instance: HINSTANCE) {
    use windows::Win32::UI::Controls::{
        TOOLTIPS_CLASSW, TTDT_INITIAL, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_SETDELAYTIME,
        TTM_SETMAXTIPWIDTH, TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW,
    };
    let tip = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST,
            TOOLTIPS_CLASSW,
            PCWSTR::null(),
            WINDOW_STYLE(WS_POPUP.0 | TTS_ALWAYSTIP | TTS_NOPREFIX),
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            Some(parent),
            None,
            Some(h_instance),
            None,
        )
    };
    let Ok(tip) = tip else {
        return;
    };
    unsafe {
        let _ = SendMessageW(tip, TTM_SETMAXTIPWIDTH, Some(WPARAM(0)), Some(LPARAM(380)));
        let _ = SendMessageW(
            tip,
            TTM_SETDELAYTIME,
            Some(WPARAM(TTDT_INITIAL as usize)),
            Some(LPARAM(300)),
        );
    }
    for (id, text) in BUTTON_HINTS {
        let Ok(button) = (unsafe { GetDlgItem(Some(parent), id as i32) }) else {
            continue;
        };
        let mut wide = w(text);
        let info = TTTOOLINFOW {
            cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
            uFlags: TTF_IDISHWND | TTF_SUBCLASS,
            hwnd: parent,
            uId: button.0 as usize,
            lpszText: PWSTR(wide.as_mut_ptr()),
            ..Default::default()
        };
        // TTM_ADDTOOL chép chuỗi — `wide` chỉ cần sống tới hết lời gọi.
        unsafe {
            let _ = SendMessageW(
                tip,
                TTM_ADDTOOLW,
                Some(WPARAM(0)),
                Some(LPARAM(&info as *const TTTOOLINFOW as isize)),
            );
        }
    }
}

#[cfg(windows)]
fn create_dialog_controls(parent: HWND, h_instance: HINSTANCE, dpi: i32) {
    let scale = COMPACT_SCALE * dpi as f64 / 96.0;
    let k = |v: i32| -> i32 { ((v as f64) * scale).round() as i32 };
    let font = scaled_gui_font(dpi);

    for c in &DIALOG_LAYOUT {
        let (x, y, cw, ch) = c.rect;
        let hwnd = create_control(
            c.class,
            &display_text(c),
            c.style,
            k(x),
            k(y),
            k(cw),
            k(ch),
            parent,
            c.id,
            h_instance,
        );
        set_font(hwnd, font);
    }
    layout_button_row(parent, dpi);
    add_button_tooltips(parent, h_instance);

    for (id, labels) in [
        (ID_COMBO_CHARSET, &CHARSET_LABELS[..]),
        (ID_COMBO_METHOD, &METHOD_LABELS[..]),
        (ID_COMBO_ASSIST_MODE, &ASSIST_MODE_LABELS[..]),
    ] {
        for label in labels.iter() {
            let text_w = self::w(label);
            send_dlg_msg(parent, id, CB_ADDSTRING, 0, text_w.as_ptr() as isize);
        }
    }
}

#[cfg(windows)]
fn populate_controls_from_config(hwnd: HWND) {
    with_ctx(|ctx| {
        // ENT-POLICY-1: hiện giá trị HIỆU LỰC — mục bị chính sách quản trị khoá hiện đúng giá trị
        // công ty đặt (bộ gõ luôn áp chính sách khi nạp cấu hình, `textvn_config::policy`).
        let policy = textvn_config::policy::machine_policy();
        let cfg = textvn_config::policy::effective_from_config(&ctx.svc.config(), policy);

        let method_idx = match cfg.method {
            Method::Telex => 0,
            Method::Vni => 1,
            Method::Viqr => 2,
            Method::SimpleTelex => 3,
        };
        send_dlg_msg(hwnd, ID_COMBO_METHOD, CB_SETCURSEL, method_idx, 0);

        let charset_idx = match cfg.output_charset {
            OutputCharset::UnicodePrecomposed => 0,
            OutputCharset::UnicodeDecomposed => 1,
            OutputCharset::Tcvn3 => 2,
            OutputCharset::VniWindows => 3,
        };
        send_dlg_msg(hwnd, ID_COMBO_CHARSET, CB_SETCURSEL, charset_idx, 0);

        set_chk(hwnd, ID_CHK_GLOBAL_ENABLED, ctx.svc.is_global_enabled());
        set_chk(hwnd, ID_CHK_AUTO_RESTORE, cfg.auto_restore_english);
        set_chk(hwnd, ID_CHK_FREE_MARKING, cfg.free_marking);
        set_chk(hwnd, ID_CHK_AUTO_CAPITALIZE, cfg.auto_capitalize);
        set_chk(hwnd, ID_CHK_QUICK_TELEX, cfg.quick_telex);
        set_chk(hwnd, ID_CHK_MACRO_WHEN_OFF, cfg.allow_macro_when_vi_off);
        set_chk(hwnd, ID_CHK_SUGGEST, cfg.suggest.enabled);
        set_chk(hwnd, ID_CHK_EMOJI_INLINE, cfg.suggest.emoji_inline);
        set_chk(hwnd, ID_CHK_MATH, cfg.math.enabled);
        set_chk(hwnd, ID_CHK_STYLE, cfg.style_profile.effective_enabled());
        refresh_style_stats(hwnd, &cfg.style_profile);
        set_chk(
            hwnd,
            ID_CHK_AUTOSTART,
            autostart::is_autostart_enabled().unwrap_or(false),
        );
        set_chk(hwnd, ID_CHK_SHOW_ON_STARTUP, cfg.show_dialog_on_startup);
        set_chk(
            hwnd,
            ID_CHK_CTRL_SHIFT,
            !crate::hotkey::current().ctrl_shift_taken(),
        );

        let is_new = cfg.diacritic_style == DiacriticStyle::New;
        set_chk(hwnd, ID_RAD_DIACRITIC_NEW, is_new);
        set_chk(hwnd, ID_RAD_DIACRITIC_OLD, !is_new);

        let assist_mode_idx = match cfg.assist.mode {
            AssistMode::Off => 0,
            AssistMode::Highlight => 1,
            AssistMode::Autocorrect => 2,
        };
        send_dlg_msg(hwnd, ID_COMBO_ASSIST_MODE, CB_SETCURSEL, assist_mode_idx, 0);
        set_assist_hint(hwnd, assist_mode_idx);
        apply_policy_locks(hwnd, policy);
    });
}

/// ENT-POLICY-1: control ↔ khoá cấu hình — mục bị khoá bị vô hiệu hoá (hiện mờ).
#[cfg_attr(not(windows), allow(dead_code))]
const POLICY_CONTROLS: &[(isize, &str)] = &[
    (ID_COMBO_METHOD, "method"),
    (ID_COMBO_CHARSET, "output_charset"),
    (ID_RAD_DIACRITIC_NEW, "diacritic_style"),
    (ID_RAD_DIACRITIC_OLD, "diacritic_style"),
    (ID_CHK_AUTO_RESTORE, "auto_restore_english"),
    (ID_CHK_FREE_MARKING, "free_marking"),
    (ID_CHK_AUTO_CAPITALIZE, "auto_capitalize"),
    (ID_CHK_QUICK_TELEX, "quick_telex"),
    (ID_CHK_MACRO_WHEN_OFF, "allow_macro_when_vi_off"),
    (ID_CHK_SUGGEST, "suggest.enabled"),
    (ID_CHK_EMOJI_INLINE, "suggest.emoji_inline"),
    (ID_CHK_MATH, "math.enabled"),
    (ID_CHK_STYLE, "style_profile.enabled"),
    (ID_COMBO_ASSIST_MODE, "assist.mode"),
    (ID_CHK_SHOW_ON_STARTUP, "show_dialog_on_startup"),
];

#[cfg(windows)]
fn apply_policy_locks(hwnd: HWND, policy: &textvn_config::policy::Policy) {
    if policy.locked.is_empty() {
        return;
    }
    for &(id, key) in POLICY_CONTROLS {
        if let Ok(h) = unsafe { GetDlgItem(Some(hwnd), id as i32) } {
            let _ = unsafe { EnableWindow(h, !policy.is_locked(key)) };
        }
    }
    let title = w(&format!(
        "TextVN - Bảng điều khiển ({})",
        crate::ui_strings_generated::POLICY_LOCKED_TOOLTIP.to_lowercase()
    ));
    let _ = unsafe { SetWindowTextW(hwnd, PCWSTR(title.as_ptr())) };
}

/// Đồng bộ lại bảng điều khiển (nếu đang mở) sau khi trạng thái đổi từ nơi khác —
/// phím tắt Ctrl+Shift, menu khay, IPC từ TSF.
#[cfg(windows)]
pub fn refresh_if_open() {
    let raw = SETTINGS_HWND.load(Ordering::Acquire);
    if raw == 0 {
        return;
    }
    let hwnd = HWND(raw as *mut std::ffi::c_void);
    if unsafe { IsWindow(Some(hwnd)) }.as_bool() {
        populate_controls_from_config(hwnd);
    }
}

#[cfg(not(windows))]
pub fn refresh_if_open() {}

/// Cho phép Tab/Shift+Tab/Esc/Enter/phím mũi tên trong bảng điều khiển và cửa sổ Gõ tắt
/// (chúng là cửa sổ thường, không phải DialogBox). Gọi trong vòng lặp message của tray;
/// trả true nếu message đã được xử lý.
#[cfg(windows)]
pub fn pre_translate_message(msg: &MSG) -> bool {
    // R2-38: cả cửa sổ "Từ điển EN" — thiếu nó thì Tab chèn ký tự Tab vào ô soạn (từ đó
    // bị bỏ khi chuẩn hoá lúc lưu) và Esc không đóng cửa sổ.
    for slot in [&WORDSTABS_HWND, &SETTINGS_HWND] {
        let raw = slot.load(Ordering::Acquire);
        if raw == 0 {
            continue;
        }
        let hwnd = HWND(raw as *mut std::ffi::c_void);
        // SAFETY: msg là MSG hợp lệ từ GetMessageW; hwnd đã kiểm IsWindow.
        unsafe {
            if IsWindow(Some(hwnd)).as_bool()
                && (msg.hwnd == hwnd || IsChild(hwnd, msg.hwnd).as_bool())
                && IsDialogMessageW(hwnd, msg).as_bool()
            {
                return true;
            }
        }
    }
    false
}

#[cfg(windows)]
fn send_dlg_msg(parent: HWND, id: isize, msg: u32, wparam: usize, lparam: isize) -> LRESULT {
    unsafe {
        let ctrl = GetDlgItem(Some(parent), id as i32).unwrap_or_default();
        SendMessageW(ctrl, msg, Some(WPARAM(wparam)), Some(LPARAM(lparam)))
    }
}

#[cfg(windows)]
fn set_chk(parent: HWND, id: isize, checked: bool) {
    let val = if checked { BST_CHECKED } else { BST_UNCHECKED };
    send_dlg_msg(parent, id, BM_SETCHECK, val, 0);
}

#[cfg(windows)]
fn get_chk(parent: HWND, id: isize) -> bool {
    let res = send_dlg_msg(parent, id, BM_GETCHECK, 0, 0);
    res.0 == BST_CHECKED as isize
}

/// Checkbox tuỳ chọn gõ → setter tương ứng (trả version để broadcast `ConfigReload`).
#[cfg(windows)]
fn apply_option_checkbox(
    svc: &SvcManager,
    id: isize,
    checked: bool,
) -> Option<std::result::Result<u64, DocError>> {
    Some(match id {
        ID_CHK_AUTO_RESTORE => svc.set_auto_restore_english(checked),
        ID_CHK_FREE_MARKING => svc.set_free_marking(checked),
        ID_CHK_AUTO_CAPITALIZE => svc.set_auto_capitalize(checked),
        ID_CHK_QUICK_TELEX => svc.set_quick_telex(checked),
        ID_CHK_SUGGEST => svc.set_suggest_enabled(checked),
        ID_CHK_EMOJI_INLINE => svc.set_suggest_emoji_inline(checked),
        ID_CHK_MATH => svc.set_math_enabled(checked),
        ID_CHK_STYLE => svc.set_style_learning(checked),
        ID_CHK_MACRO_WHEN_OFF => svc.set_allow_macro_when_vi_off(checked),
        ID_CHK_SHOW_ON_STARTUP => svc.set_show_dialog_on_startup(checked),
        _ => return None,
    })
}

/// Chỉ báo TSF reload sau khi config đã lưu thành công. Nếu lỗi I/O, trả control
/// về giá trị thật thay vì hiển thị lựa chọn mà engine không thể dùng.
#[cfg(windows)]
fn save_config_change(
    hwnd: HWND,
    change: impl FnOnce(&DialogContext) -> std::result::Result<u64, DocError>,
) -> bool {
    match with_ctx(|ctx| change(ctx).map(|ver| ctx.ipc.broadcast_config_reload(ver))) {
        Some(Ok(())) => true,
        Some(Err(_)) => {
            populate_controls_from_config(hwnd);
            show_information(
                hwnd,
                crate::ui_strings_generated::ERR_SAVE_CONFIG_TITLE,
                crate::ui_strings_generated::ERR_SAVE_CONFIG_WIN,
            );
            false
        }
        None => false,
    }
}

#[cfg(windows)]
unsafe extern "system" fn dialog_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let cmd_id = (wparam.0 & 0xffff) as isize;
            let notify_code = ((wparam.0 >> 16) & 0xffff) as u32;

            match cmd_id {
                ID_BTN_CLOSE | IDCANCEL_CMD => {
                    // Đóng / Esc: ẩn về khay (Minimize to Tray)
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
                ID_BTN_EXIT => {
                    // Kết thúc: đóng hẳn ứng dụng
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    PostQuitMessage(0);
                }
                ID_BTN_HELP => show_help(hwnd),
                ID_BTN_ABOUT => show_information(
                    hwnd,
                    crate::ui_strings_generated::TITLE_ABOUT,
                    &about_text(env!("CARGO_PKG_VERSION")),
                ),
                ID_BTN_MACROS => show_words_tabs_dialog(hwnd),
                ID_BTN_STYLE_CLEAR => {
                    // Xoá không hoàn tác được → hỏi lại (mặc định "Không").
                    let title = w(crate::ui_strings_generated::CONFIRM_CLEAR_TITLE);
                    let body = w(STYLE_CLEAR_CONFIRM);
                    let answer = MessageBoxW(
                        Some(hwnd),
                        PCWSTR(body.as_ptr()),
                        PCWSTR(title.as_ptr()),
                        MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
                    );
                    if answer == IDYES
                        && save_config_change(hwnd, |ctx| ctx.svc.clear_learned_style())
                    {
                        populate_controls_from_config(hwnd);
                    }
                }

                ID_BTN_DEFAULT => {
                    if save_config_change(hwnd, |ctx| ctx.svc.reset_config_defaults()) {
                        populate_controls_from_config(hwnd);
                        crate::notify_tray_state_changed();
                    }
                }
                ID_COMBO_METHOD if notify_code == CBN_SELCHANGE => {
                    let sel = send_dlg_msg(hwnd, ID_COMBO_METHOD, CB_GETCURSEL, 0, 0).0;
                    let m = match sel {
                        1 => Method::Vni,
                        2 => Method::Viqr,
                        3 => Method::SimpleTelex,
                        _ => Method::Telex,
                    };
                    if save_config_change(hwnd, |ctx| ctx.svc.set_method(m)) {
                        crate::notify_tray_state_changed();
                    }
                }
                ID_COMBO_CHARSET if notify_code == CBN_SELCHANGE => {
                    let sel = send_dlg_msg(hwnd, ID_COMBO_CHARSET, CB_GETCURSEL, 0, 0).0;
                    let cs = match sel {
                        1 => OutputCharset::UnicodeDecomposed,
                        2 => OutputCharset::Tcvn3,
                        3 => OutputCharset::VniWindows,
                        _ => OutputCharset::UnicodePrecomposed,
                    };
                    let _ = save_config_change(hwnd, |ctx| ctx.svc.set_output_charset(cs));
                }
                ID_COMBO_ASSIST_MODE if notify_code == CBN_SELCHANGE => {
                    let sel = send_dlg_msg(hwnd, ID_COMBO_ASSIST_MODE, CB_GETCURSEL, 0, 0).0;
                    let mode = match sel {
                        1 => AssistMode::Highlight,
                        2 => AssistMode::Autocorrect,
                        _ => AssistMode::Off,
                    };
                    let _ = save_config_change(hwnd, |ctx| ctx.svc.set_assist_mode(mode));
                    set_assist_hint(hwnd, sel.clamp(0, 2) as usize);
                }
                ID_CHK_AUTOSTART => {
                    let checked = get_chk(hwnd, ID_CHK_AUTOSTART);
                    let result = if checked {
                        autostart::enable_autostart(None)
                    } else {
                        autostart::disable_autostart()
                    };
                    if result.is_err() {
                        // Không ghi được HKCU\...\Run → trả checkbox về trạng thái thật.
                        set_chk(
                            hwnd,
                            ID_CHK_AUTOSTART,
                            autostart::is_autostart_enabled().unwrap_or(false),
                        );
                    }
                }
                ID_CHK_CTRL_SHIFT => {
                    // Phím tắt đổi bố cục của Windows nuốt Ctrl + Shift trước TextVN.
                    // R2-40: ghi lại giá trị cũ để gỡ cài đặt trả đúng; bỏ chọn trả theo
                    // bản ghi (cả Language Hotkey) rồi chắc chắn Windows giữ Ctrl + Shift.
                    let result = if get_chk(hwnd, ID_CHK_CTRL_SHIFT) {
                        crate::hotkey::free_ctrl_shift().map(crate::record_ctrl_shift_freed)
                    } else {
                        crate::give_ctrl_shift_back_to_windows()
                    };
                    if result.is_err() {
                        set_chk(
                            hwnd,
                            ID_CHK_CTRL_SHIFT,
                            !crate::hotkey::current().ctrl_shift_taken(),
                        );
                    }
                }
                ID_CHK_GLOBAL_ENABLED => {
                    let checked = get_chk(hwnd, ID_CHK_GLOBAL_ENABLED);
                    with_ctx(|ctx| {
                        let (actual, ver) = ctx.svc.set_global_enabled(checked);
                        ctx.ipc.broadcast_state_update("*", actual, ver);
                    });
                    crate::notify_tray_state_changed();
                }
                ID_RAD_DIACRITIC_NEW | ID_RAD_DIACRITIC_OLD => {
                    let style = if cmd_id == ID_RAD_DIACRITIC_NEW {
                        DiacriticStyle::New
                    } else {
                        DiacriticStyle::Old
                    };
                    let _ = save_config_change(hwnd, |ctx| ctx.svc.set_diacritic_style(style));
                }
                id => {
                    let checked = get_chk(hwnd, id);
                    let saved = with_ctx(|ctx| {
                        apply_option_checkbox(&ctx.svc, id, checked)
                            .map(|result| result.map(|ver| ctx.ipc.broadcast_config_reload(ver)))
                    });
                    if matches!(saved, Some(Some(Err(_)))) {
                        populate_controls_from_config(hwnd);
                        show_information(
                            hwnd,
                            crate::ui_strings_generated::ERR_SAVE_CONFIG_TITLE,
                            crate::ui_strings_generated::ERR_SAVE_CONFIG_WIN,
                        );
                    }
                }
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            // Kéo dialog sang màn hình khác DPI: resize + re-layout + font mới.
            apply_dpi_change(hwnd, wparam, lparam, layout_dialog_controls);
            for c in &DIALOG_LAYOUT {
                let Ok(ctl_h) = (unsafe { GetDlgItem(Some(hwnd), c.id as i32) }) else {
                    continue;
                };
                set_font(ctl_h, scaled_gui_font(((wparam.0 >> 16) & 0xffff) as i32));
            }
            LRESULT(0)
        }
        WM_TSF_SETUP_DONE => {
            handle_tsf_setup_done(hwnd);
            LRESULT(0)
        }
        WM_DIAG_EXPORT_DONE => {
            handle_diag_export_done(hwnd);
            LRESULT(0)
        }
        WM_CLOSE => {
            // Nút [X]: ẩn về khay hệ thống thay vì thoát
            let _ = ShowWindow(hwnd, SW_HIDE);
            LRESULT(0)
        }
        WM_DESTROY => {
            SETTINGS_HWND.store(0, Ordering::Release);
            // Controls con đã bị hủy trước khi parent nhận WM_DESTROY
            // nên font không còn được tham chiếu - an toàn để xóa.
            delete_ui_fonts();
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ---------------------------------------------------------------------------
// Cửa sổ Gõ tắt — cùng định dạng với bảng cài đặt Linux (`textvn_config::macro_text`).
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// UI-MERGE (P0-11 §4, phương án A — chủ repo xác nhận 2026-12-03): MỘT nút
// "Gõ tắt & Từ điển..." mở MỘT cửa sổ có 2 tab — "Gõ tắt" (`config.macros`) và
// "Từ điển EN" (`config.english_words`). Lưu ghi CẢ HAI danh sách một lần qua
// một lần `update_config` + một broadcast IPC (không ghi file 2 lần).
// ---------------------------------------------------------------------------

#[cfg(windows)]
const WORDSTABS_CLASS_NAME: &str = "TextVNWordsTabsClass";
#[cfg(windows)]
static WORDSTABS_HWND: AtomicIsize = AtomicIsize::new(0);
// QA-106 (E149): cùng lưới thiết kế + `COMPACT_SCALE` với Bảng điều khiển — bản 0.2.105 đặt cửa sổ
// theo `COMPACT_SCALE` nhưng control theo `dpi/96` (lớn hơn 1,5 lần) ⇒ tràn ra ngoài cửa sổ.
#[cfg(windows)]
const WORDSTABS_DESIGN_WIDTH: i32 = 900;
#[cfg(windows)]
const WORDSTABS_DESIGN_HEIGHT: i32 = 690;
#[cfg(windows)]
const ID_TAB_WORDS: isize = WORDSTABS_ID_TAB;
#[cfg(windows)]
const ID_EDIT_WORDS: isize = WORDSTABS_ID_EDIT;
#[cfg(windows)]
const ID_BTN_WORDS_SAVE: isize = WORDSTABS_ID_SAVE;
#[cfg(windows)]
const ID_BTN_WORDS_CANCEL: isize = WORDSTABS_ID_CANCEL;
#[cfg(windows)]
const ID_LBL_WORDS_HINT: isize = WORDSTABS_ID_HINT;
// Tái dùng ID_RAD_TRIGGER_TAB (2102) / ID_RAD_TRIGGER_SPACE (2103) — chỉ hiện ở tab "Gõ tắt".

/// Trạng thái runtime của cửa sổ 2 tab (giữ nội dung cả hai tab khi chuyển qua lại).
#[cfg(windows)]
struct WordsTabsState {
    tab: usize,          // 0 = Gõ tắt, 1 = Từ điển EN
    macros_text: String, // nội dung tab Gõ tắt (chuẩn hoá LF)
    words_text: String,  // nội dung tab Từ điển EN (CRLF như EDIT)
    trigger: MacroTrigger,
}

#[cfg(windows)]
fn wordstabs_hint(tab: usize) -> String {
    to_crlf(if tab == 0 {
        crate::ui_strings_generated::HINT_MACROS
    } else {
        crate::ui_strings_generated::HINT_ENGLISH_WORDS
    })
}

/// Toạ độ thiết kế (lưới 900×690, cùng thang `COMPACT_SCALE` với Bảng điều khiển) của một control.
/// Khung tab bao trọn phần nội dung của tab (gợi ý + ô soạn + phím kết thúc); Lưu/Hủy ở dưới khung.
#[cfg_attr(not(windows), allow(dead_code))]
fn wordstabs_design_rect(id: isize) -> (i32, i32, i32, i32) {
    match id {
        WORDSTABS_ID_TAB => (15, 12, 870, 600),
        WORDSTABS_ID_HINT => (35, 62, 830, 56),
        WORDSTABS_ID_EDIT => (35, 124, 830, 416),
        WORDSTABS_ID_RAD_TAB => (35, 556, 280, 36),
        WORDSTABS_ID_RAD_SPACE => (330, 556, 300, 36),
        WORDSTABS_ID_SAVE => (585, 628, 145, 48),
        WORDSTABS_ID_CANCEL => (740, 628, 145, 48),
        _ => (0, 0, 0, 0),
    }
}

/// ID control cửa sổ 2 tab (thuần — test hình học chạy mọi OS).
#[cfg_attr(not(windows), allow(dead_code))]
const WORDSTABS_ID_TAB: isize = 2030;
#[cfg_attr(not(windows), allow(dead_code))]
const WORDSTABS_ID_EDIT: isize = 2031;
#[cfg_attr(not(windows), allow(dead_code))]
const WORDSTABS_ID_SAVE: isize = 2032;
#[cfg_attr(not(windows), allow(dead_code))]
const WORDSTABS_ID_CANCEL: isize = 2033;
#[cfg_attr(not(windows), allow(dead_code))]
const WORDSTABS_ID_HINT: isize = 2034;
#[cfg_attr(not(windows), allow(dead_code))]
const WORDSTABS_ID_RAD_TAB: isize = 2102;
#[cfg_attr(not(windows), allow(dead_code))]
const WORDSTABS_ID_RAD_SPACE: isize = 2103;
/// Thứ tự = thứ tự Tab của bàn phím; khung tab đứng ĐẦU để nằm DƯỚI cùng theo z-order.
#[cfg_attr(not(windows), allow(dead_code))]
const WORDSTABS_IDS: [isize; 7] = [
    WORDSTABS_ID_TAB,
    WORDSTABS_ID_HINT,
    WORDSTABS_ID_EDIT,
    WORDSTABS_ID_RAD_TAB,
    WORDSTABS_ID_RAD_SPACE,
    WORDSTABS_ID_SAVE,
    WORDSTABS_ID_CANCEL,
];

#[cfg(windows)]
fn wordstabs_rect(id: isize, dpi: i32) -> (i32, i32, i32, i32) {
    let scale = COMPACT_SCALE * dpi as f64 / 96.0;
    let k = |v: i32| -> i32 { ((v as f64) * scale).round() as i32 };
    let (x, y, w, h) = wordstabs_design_rect(id);
    (k(x), k(y), k(w), k(h))
}

/// QA-106 (E149): mọi control tạo qua `create_control` (CÓ `WS_VISIBLE`, nhân đôi `&`) và gắn
/// font GUI theo DPI — bản 0.2.105 thiếu `WS_VISIBLE` + font + đăng ký lớp tab ⇒ cửa sổ trống.
#[cfg(windows)]
fn wordstabs_create_controls(hwnd: HWND, dpi: i32) {
    use windows::Win32::UI::Controls::{
        InitCommonControlsEx, ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, ICC_TAB_CLASSES,
        INITCOMMONCONTROLSEX, TCIF_TEXT, TCITEMW, TCM_INSERTITEMW,
    };
    let icc = INITCOMMONCONTROLSEX {
        dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_TAB_CLASSES | ICC_BAR_CLASSES | ICC_STANDARD_CLASSES,
    };
    let _ = unsafe { InitCommonControlsEx(&icc) };
    let h_instance: HINSTANCE = unsafe { GetModuleHandleW(None).unwrap_or_default() }.into();
    let font = scaled_gui_font(dpi);
    let mk = |class: &str, label: &str, style: u32, id: isize| -> HWND {
        let (x, y, w, h) = wordstabs_rect(id, dpi);
        let c = create_control(class, label, style, x, y, w, h, hwnd, id, h_instance);
        set_font(c, font);
        c
    };
    let tab = mk(
        "SysTabControl32",
        "",
        TCS_TABS | WS_TABSTOP.0 | WS_CLIPSIBLINGS.0,
        WORDSTABS_ID_TAB,
    );
    if !tab.0.is_null() {
        for (i, label) in [TAB_MACROS, TAB_ENGLISH_WORDS].into_iter().enumerate() {
            let text = w(&win_label(label));
            let item = TCITEMW {
                mask: TCIF_TEXT,
                pszText: PWSTR(text.as_ptr() as *mut u16),
                ..Default::default()
            };
            // TCM_INSERTITEM chép chuỗi — `text` chỉ cần sống tới hết lời gọi.
            unsafe {
                SendMessageW(
                    tab,
                    TCM_INSERTITEMW,
                    Some(WPARAM(i)),
                    Some(LPARAM(&item as *const _ as isize)),
                )
            };
        }
    }
    mk("STATIC", &wordstabs_hint(0), 0, WORDSTABS_ID_HINT);
    mk(
        "EDIT",
        "",
        WS_BORDER.0
            | WS_VSCROLL.0
            | ES_MULTILINE
            | ES_AUTOVSCROLL
            | ES_WANTRETURN as u32
            | WS_TABSTOP.0,
        WORDSTABS_ID_EDIT,
    );
    mk(
        "BUTTON",
        crate::ui_strings_generated::MACRO_END_TAB,
        BS_AUTORADIOBUTTON | WS_TABSTOP.0 | WS_GROUP.0,
        WORDSTABS_ID_RAD_TAB,
    );
    mk(
        "BUTTON",
        crate::ui_strings_generated::MACRO_END_SPACE,
        BS_AUTORADIOBUTTON,
        WORDSTABS_ID_RAD_SPACE,
    );
    mk(
        "BUTTON",
        crate::ui_strings_generated::BTN_SAVE,
        BS_DEFPUSHBUTTON | WS_TABSTOP.0 | WS_GROUP.0,
        WORDSTABS_ID_SAVE,
    );
    mk(
        "BUTTON",
        crate::ui_strings_generated::BTN_CANCEL,
        BTN,
        WORDSTABS_ID_CANCEL,
    );
    // Khung tab nằm DƯỚI nội dung (z-order) — nội dung không bị khung vẽ đè.
    if !tab.0.is_null() {
        let _ = unsafe {
            SetWindowPos(
                tab,
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
        };
    }
}

#[cfg(windows)]
fn wordstabs_current_tab(hwnd: HWND) -> usize {
    use windows::Win32::UI::Controls::TCM_GETCURSEL;
    let tab = unsafe { GetDlgItem(Some(hwnd), ID_TAB_WORDS as i32) }.unwrap_or_default();
    if tab.0.is_null() {
        return 0;
    }
    unsafe { SendMessageW(tab, TCM_GETCURSEL, Some(WPARAM(0)), Some(LPARAM(0))).0 as usize }
}

/// Nạp nội dung tab vào EDIT + radio + hint; hiện/ẩn radio theo tab.
#[cfg(windows)]
fn wordstabs_load_tab(hwnd: HWND, st: &WordsTabsState) {
    let edit = unsafe { GetDlgItem(Some(hwnd), ID_EDIT_WORDS as i32) }.unwrap_or_default();
    let text = if st.tab == 0 {
        to_crlf(&st.macros_text)
    } else {
        st.words_text.clone()
    };
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = SetWindowTextW(edit, PCWSTR(wide.as_ptr()));
    };
    // STATIC ⇒ `win_label` như lúc tạo (E148: `&` không bị nuốt khi đổi tab); ô EDIT ở trên giữ nguyên.
    let hw: Vec<u16> = win_label(&wordstabs_hint(st.tab))
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    if let Ok(lbl) = unsafe { GetDlgItem(Some(hwnd), ID_LBL_WORDS_HINT as i32) } {
        unsafe {
            let _ = SetWindowTextW(lbl, PCWSTR(hw.as_ptr()));
        };
    }
    let show_radios = st.tab == 0;
    for id in [ID_RAD_TRIGGER_TAB, ID_RAD_TRIGGER_SPACE] {
        if let Ok(c) = unsafe { GetDlgItem(Some(hwnd), id as i32) } {
            unsafe {
                let _ = ShowWindow(c, if show_radios { SW_SHOW } else { SW_HIDE });
            };
        }
    }
    if st.tab == 0 {
        set_chk(hwnd, ID_RAD_TRIGGER_TAB, st.trigger == MacroTrigger::Tab);
        set_chk(
            hwnd,
            ID_RAD_TRIGGER_SPACE,
            st.trigger == MacroTrigger::Space,
        );
    }
}

/// Đọc EDIT hiện tại vào state theo tab đang mở.
#[cfg(windows)]
fn wordstabs_capture_edit(hwnd: HWND, st: &mut WordsTabsState) {
    let edit = unsafe { GetDlgItem(Some(hwnd), ID_EDIT_WORDS as i32) }.unwrap_or_default();
    let text = read_window_text(edit);
    if st.tab == 0 {
        st.macros_text = text.replace("\r\n", "\n");
    } else {
        st.words_text = text;
    }
}

/// Lưu CẢ hai danh sách một lần (một `update_config` + một broadcast).
#[cfg(windows)]
fn wordstabs_save(hwnd: HWND, st: &WordsTabsState) -> bool {
    let trigger = if get_chk(hwnd, ID_RAD_TRIGGER_SPACE) {
        MacroTrigger::Space
    } else {
        MacroTrigger::Tab
    };
    let result = with_ctx(|ctx| {
        let previous = ctx.svc.config().macros;
        let macros = match textvn_config::macro_text::parse(&st.macros_text, &previous) {
            Ok(m) => m,
            Err(e) => return Err(Some(e)),
        };
        let words = normalize_word_list(&st.words_text);
        ctx.svc
            .update_config(|c| {
                c.macros = macros;
                c.macro_trigger = trigger;
                c.english_words = words;
            })
            .map(|ver| ctx.ipc.broadcast_config_reload(ver))
            .map_err(|_| None)
    });
    match result {
        Some(Ok(())) => true,
        Some(Err(Some(e))) => {
            show_information(
                hwnd,
                crate::ui_strings_generated::MACRO_INVALID_TITLE,
                &e.message_vi(),
            );
            false
        }
        _ => {
            show_information(
                hwnd,
                crate::ui_strings_generated::ERR_SAVE_CONFIG_TITLE,
                crate::ui_strings_generated::ERR_SAVE_CONFIG_WIN,
            );
            false
        }
    }
}

#[cfg(windows)]
fn show_words_tabs_dialog(owner: HWND) {
    let existing = WORDSTABS_HWND.load(Ordering::Acquire);
    if existing != 0 {
        let hwnd = HWND(existing as *mut std::ffi::c_void);
        if unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
            return;
        }
    }
    let Some((macros_text, words_text, trigger)) = with_ctx(|ctx| {
        let cfg = ctx.svc.config();
        (
            textvn_config::macro_text::format(&cfg.macros),
            cfg.english_words.join("\r\n"),
            cfg.macro_trigger,
        )
    }) else {
        return;
    };
    let class_name = w(WORDSTABS_CLASS_NAME);
    let title = w(WORDS_WINDOW_TITLE);
    let h_instance: HINSTANCE = unsafe { GetModuleHandleW(None).unwrap_or_default() }.into();
    register_class(&class_name, Some(wordstabs_wnd_proc), h_instance);
    let dpi = system_dpi();
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    let (width, height) =
        window_size_for_client(WORDSTABS_DESIGN_WIDTH, WORDSTABS_DESIGN_HEIGHT, dpi, style);
    let (x, y) = center_on_work_area(width, height);
    let Ok(hwnd) = (unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            style,
            x,
            y,
            width,
            height,
            Some(owner),
            None,
            Some(h_instance),
            None,
        )
    }) else {
        return;
    };
    WORDSTABS_HWND.store(hwnd.0 as isize, Ordering::Release);
    let st = Box::new(WordsTabsState {
        tab: 0,
        macros_text,
        words_text,
        trigger,
    });
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(st) as isize);
    }
    let dpi2 = window_dpi(hwnd);
    if dpi2 != system_dpi() {
        let (width, height) =
            window_size_for_client(WORDSTABS_DESIGN_WIDTH, WORDSTABS_DESIGN_HEIGHT, dpi2, style);
        let (x, y) = center_on_work_area(width, height);
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                None,
                x,
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
    }
    wordstabs_create_controls(hwnd, window_dpi(hwnd));
    if let Some(st) =
        unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WordsTabsState).as_mut() }
    {
        wordstabs_load_tab(hwnd, st);
    }
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }
}

/// Re-layout control theo DPI mới (SetWindowPos, không tạo lại — EDIT giữ nội dung).
#[cfg(windows)]
fn wordstabs_relayout(hwnd: HWND, dpi: i32) {
    let font = scaled_gui_font(dpi);
    for id in WORDSTABS_IDS {
        if let Ok(c) = unsafe { GetDlgItem(Some(hwnd), id as i32) } {
            let (x, y, w, h) = wordstabs_rect(id, dpi);
            unsafe {
                let _ = SetWindowPos(c, None, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            }
            set_font(c, font);
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn wordstabs_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::Controls::TCN_SELCHANGE;
    match msg {
        WM_NOTIFY => {
            let nmhdr = unsafe { &*(lparam.0 as *const NMHDR) };
            if nmhdr.idFrom as isize == ID_TAB_WORDS && nmhdr.code == TCN_SELCHANGE {
                let st_ptr =
                    unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WordsTabsState };
                if let Some(st) = unsafe { st_ptr.as_mut() } {
                    wordstabs_capture_edit(hwnd, st);
                    st.tab = wordstabs_current_tab(hwnd);
                    wordstabs_load_tab(hwnd, st);
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as isize;
            match id {
                ID_BTN_WORDS_SAVE => {
                    let st_ptr =
                        unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WordsTabsState };
                    if let Some(st) = unsafe { st_ptr.as_mut() } {
                        wordstabs_capture_edit(hwnd, st);
                        if wordstabs_save(hwnd, st) {
                            unsafe {
                                let _ = DestroyWindow(hwnd);
                            };
                        }
                    }
                    LRESULT(0)
                }
                ID_BTN_WORDS_CANCEL => {
                    unsafe {
                        let _ = DestroyWindow(hwnd);
                    };
                    LRESULT(0)
                }
                _ => LRESULT(0),
            }
        }
        // QA-106: nhãn gợi ý + radio nằm trên trang tab (nền sáng) — tô cùng màu nền trang thay vì
        // nền xám mặc định của cửa sổ (bản đầu QA-106 hiện các ô xám lệch màu).
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let hdc = HDC(wparam.0 as *mut std::ffi::c_void);
            unsafe {
                let _ = SetBkColor(hdc, COLORREF(GetSysColor(COLOR_WINDOW)));
            }
            LRESULT(unsafe { GetSysColorBrush(COLOR_WINDOW) }.0 as isize)
        }
        WM_DPICHANGED => {
            // QA-106: đổi cả KÍCH THƯỚC cửa sổ theo RECT đề xuất (không chỉ xếp lại control).
            unsafe { apply_dpi_change(hwnd, wparam, lparam, wordstabs_relayout) };
            LRESULT(0)
        }
        WM_CLOSE | WM_DESTROY => {
            WORDSTABS_HWND.store(0, Ordering::Release);
            let st_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WordsTabsState };
            if !st_ptr.is_null() {
                unsafe { drop(Box::from_raw(st_ptr)) };
                unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
            }
            if msg == WM_CLOSE {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                };
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// Nhãn công tắt tự học — CÙNG chữ trên Windows/Linux/macOS (test `labels_match_linux_settings_panel`).
pub const STYLE_CHECKBOX_LABEL: &str = crate::ui_strings_generated::CHK_STYLE_PROFILE;

/// Nhãn nút xoá dữ liệu học — cùng chữ 3 nền tảng.
pub const STYLE_CLEAR_LABEL: &str = crate::ui_strings_generated::BTN_STYLE_CLEAR;

/// Hộp thoại xác nhận xoá — cùng nội dung 3 nền tảng.
pub const STYLE_CLEAR_CONFIRM: &str = crate::ui_strings_generated::CONFIRM_CLEAR_BODY;

/// Dòng số liệu dưới công tắt tự học (cùng định dạng 3 nền tảng): số mục đã học + Dream RSI.
pub fn style_stats_text(
    words: usize,
    corrections: usize,
    rsi: &textvn_config::RsiTotals,
) -> String {
    use crate::ui_strings_generated as ug;
    let mut base = ug::ui_fmt(
        ug::RSI_LINE,
        &[
            ("words", &words.to_string()),
            ("corrections", &corrections.to_string()),
            ("pct", &rsi.savings_rate_pct().to_string()),
            ("chars", &rsi.chars_saved.to_string()),
        ],
    );
    if rsi.sel_fixes > 0 {
        base.push_str(&ug::ui_fmt(
            ug::RSI_SEL_SUFFIX,
            &[("fixes", &rsi.sel_fixes.to_string())],
        ));
    }
    base
}

/// Text của EDIT nhiều dòng dùng CRLF; bảng gõ tắt lưu LF.
fn to_crlf(s: &str) -> String {
    s.replace('\n', "\r\n")
}

#[cfg(windows)]
fn read_window_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd).max(0) as usize;
        let mut buf = vec![0u16; len + 1];
        let got = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
        String::from_utf16_lossy(&buf[..got.min(len)])
    }
}

/// Chuẩn hoá danh sách từ người dùng nhập: trim, bỏ dòng trống/`#`, lowercase,
/// chỉ giữ chữ cái ASCII, khử trùng lặp (giữ thứ tự nhập).
fn normalize_word_list(text: &str) -> Vec<String> {
    textvn_config::doc::normalize_english_words(text)
}

/// Dòng mô tả dưới ô Chế độ theo chế độ đang chọn (0 = Tắt, 1 = Chỉ gợi ý, 2 = Tự sửa lỗi an toàn).
#[cfg(windows)]
fn set_assist_hint(hwnd: HWND, mode_idx: usize) {
    let text = w(&win_label(
        ASSIST_MODE_HINTS[mode_idx.min(ASSIST_MODE_HINTS.len() - 1)],
    ));
    if let Ok(h) = unsafe { GetDlgItem(Some(hwnd), ID_LBL_ASSIST_HINT as i32) } {
        let _ = unsafe { SetWindowTextW(h, PCWSTR(text.as_ptr())) };
    }
}

/// Cập nhật dòng số liệu + trạng thái nút xoá theo hồ sơ hiện tại.
#[cfg(windows)]
fn refresh_style_stats(hwnd: HWND, profile: &textvn_config::StyleProfileSettings) {
    let text = w(&win_label(&style_stats_text(
        profile.words.len(),
        profile.corrections.len(),
        &profile.rsi,
    )));
    if let Ok(h) = unsafe { GetDlgItem(Some(hwnd), ID_LBL_STYLE_STATS as i32) } {
        let _ = unsafe { SetWindowTextW(h, PCWSTR(text.as_ptr())) };
    }
    let has_data =
        !profile.words.is_empty() || !profile.corrections.is_empty() || !profile.rsi.is_zero();
    if let Ok(h) = unsafe { GetDlgItem(Some(hwnd), ID_BTN_STYLE_CLEAR as i32) } {
        let _ = unsafe { EnableWindow(h, has_data) };
    }
}

#[cfg(windows)]
fn show_information(owner: HWND, title: &str, content: &str) {
    let title = w(title);
    let content = w(content);
    // SAFETY: buffers are NUL-terminated and live for this synchronous call.
    unsafe {
        let _ = MessageBoxW(
            Some(owner),
            PCWSTR(content.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

/// Mở URL bằng trình duyệt mặc định. Chỉ nhận `https://` (không bao giờ truyền
/// chuỗi do người dùng nhập vào ShellExecute).
#[cfg(windows)]
fn open_url(url: &str) {
    if !url.starts_with("https://") {
        return;
    }
    let target = w(url);
    // SAFETY: buffer NUL-terminated, sống suốt lời gọi đồng bộ.
    unsafe {
        let _ = windows::Win32::UI::Shell::ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(target.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(windows)]
const WM_TSF_SETUP_DONE: u32 = WM_APP + 10;
#[cfg(windows)]
const WM_DIAG_EXPORT_DONE: u32 = WM_APP + 11;
#[cfg(windows)]
const HELP_BTN_SETUP_TSF: i32 = 999;
#[cfg(windows)]
const HELP_BTN_MATH: i32 = 1000;
#[cfg(windows)]
const HELP_BTN_DISCUSS: i32 = 1001;
#[cfg(windows)]
const HELP_BTN_REPORT: i32 = 1002;
#[cfg(windows)]
const HELP_BTN_DIAG: i32 = 1004;
#[cfg(windows)]
const HELP_BTN_EMOJI: i32 = 1005;
/// UI-HELP-2 (chủ repo 2026-12-03): cửa sổ Hướng dẫn RỘNG thay vì cao — bề rộng vùng nội dung TaskDialog (DLU, ~630 px ở
/// 100 %). `TDF_SIZE_TO_CONTENT` cũ co hẹp hộp theo nút ⇒ ~2 000 ký tự hướng dẫn thành cột cao, mất cân đối.
// Không cfg(windows): test kiểm tra ở mọi OS (E0425 trên macOS/Linux khi const chỉ có ở Windows).
const HELP_DIALOG_WIDTH_DLU: u32 = 420;

#[cfg(windows)]
enum TsfSetupOutcome {
    Activated,
    RegisteredNeedsManualActivate(String),
    Failed(String),
}

#[cfg(windows)]
static TSF_SETUP_IN_PROGRESS: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static TSF_SETUP_RESULT: Mutex<Option<TsfSetupOutcome>> = Mutex::new(None);
#[cfg(windows)]
static DIAG_EXPORT_IN_PROGRESS: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
#[cfg(windows)]
struct DiagExportSuccess {
    message: String,
    summary: String,
    zip_path: String,
}

#[cfg(windows)]
static DIAG_EXPORT_RESULT: Mutex<Option<std::result::Result<DiagExportSuccess, String>>> =
    Mutex::new(None);

/// Cửa sổ "Hướng dẫn": nội dung + các nút Command Link rõ ràng, xếp dọc toàn chiều rộng
/// (không bao giờ bị tràn/cắt nút ở mọi mức DPI) — đặt [Chẩn đoán & xuất log] lên vị trí #1
/// và [Cài & bật TSF] ngay kế dưới để người dùng không rành kỹ thuật bấm 1 chạm là xong.
#[cfg(windows)]
fn show_help(owner: HWND) {
    use windows::Win32::UI::Controls::{
        TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TDCBF_CLOSE_BUTTON,
        TDF_ALLOW_DIALOG_CANCELLATION, TDF_SIZE_TO_CONTENT, TDF_USE_COMMAND_LINKS,
    };
    let title = w(crate::ui_strings_generated::TITLE_HELP);
    let content = w(&help_text().replace("\r\n", "\n"));
    // QA-106 (E148): nút TaskDialog cũng coi `&` là phím tắt ⇒ `win_label`.
    let b_diag = w(&win_label(&format!(
        "{}\n{}",
        crate::ui_strings_generated::BTN_DIAG,
        crate::ui_strings_generated::TIP_DIAG
    )));
    let b_tsf = w(&win_label(&format!(
        "{}\n{}",
        crate::ui_strings_generated::BTN_SETUP_WIN,
        crate::ui_strings_generated::TIP_SETUP_WIN
    )));
    let b_math = w(&win_label(&format!(
        "{} — {}",
        crate::ui_strings_generated::NAME_MATH_SCIENCE,
        crate::ui_strings_generated::TIP_MATH_GUIDE
    )));
    let b_emoji = w(&win_label(&format!(
        "Emoji — {}",
        crate::ui_strings_generated::TIP_EMOJI_GUIDE
    )));
    let b_discuss = w(&format!(
        "{} — {}",
        crate::ui_strings_generated::BTN_DISCUSS,
        crate::ui_strings_generated::TIP_DISCUSS
    ));
    let b_report = w(&format!(
        "{} — {}",
        crate::ui_strings_generated::BTN_REPORT_BUG,
        crate::ui_strings_generated::TIP_REPORT
    ));
    // Đặt [Chẩn đoán & xuất log] nổi bật đầu tiên; giữ Math & Science ngay trước Thảo luận (P11).
    let buttons = [
        TASKDIALOG_BUTTON {
            nButtonID: HELP_BTN_DIAG,
            pszButtonText: PCWSTR(b_diag.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: HELP_BTN_SETUP_TSF,
            pszButtonText: PCWSTR(b_tsf.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: HELP_BTN_MATH,
            pszButtonText: PCWSTR(b_math.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: HELP_BTN_EMOJI,
            pszButtonText: PCWSTR(b_emoji.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: HELP_BTN_DISCUSS,
            pszButtonText: PCWSTR(b_discuss.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: HELP_BTN_REPORT,
            pszButtonText: PCWSTR(b_report.as_ptr()),
        },
    ];
    let cfg = TASKDIALOGCONFIG {
        cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: owner,
        // cxWidth ≠ 0 ⇒ Windows bỏ qua TDF_SIZE_TO_CONTENT (tài liệu TASKDIALOGCONFIG) — giữ cờ làm dự phòng nếu
        // cxWidth = 0; Command Links tự xuống dòng nên không cắt nút ở DPI cao.
        dwFlags: TDF_USE_COMMAND_LINKS | TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT,
        cxWidth: HELP_DIALOG_WIDTH_DLU,
        dwCommonButtons: TDCBF_CLOSE_BUTTON,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        pszContent: PCWSTR(content.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: IDCLOSE.0,
        ..Default::default()
    };
    let mut pressed: i32 = 0;
    // SAFETY: mọi buffer/mảng trên stack sống suốt lời gọi modal đồng bộ.
    let ok = unsafe { TaskDialogIndirect(&cfg, Some(&mut pressed), None, None) }.is_ok();
    if !ok {
        show_information(owner, crate::ui_strings_generated::TITLE_HELP, &help_text());
        return;
    }
    match pressed {
        HELP_BTN_DIAG => start_diag_export(owner),
        HELP_BTN_SETUP_TSF => start_tsf_setup(owner),
        HELP_BTN_MATH => open_url(MATH_GUIDE_URL),
        HELP_BTN_EMOJI => open_url(EMOJI_GUIDE_URL),
        HELP_BTN_DISCUSS => open_url(DISCUSSIONS_URL),
        HELP_BTN_REPORT => open_url(REPORT_ISSUE_URL),
        _ => {}
    }
}

/// E69: chạy `textvn-cli.exe doctor --export auto` ở thread nền (không chặn UI/LL hook),
/// trả kết quả qua `WM_DIAG_EXPORT_DONE`.
#[cfg(windows)]
fn start_diag_export(hwnd: HWND) {
    if DIAG_EXPORT_IN_PROGRESS
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        show_information(
            hwnd,
            crate::ui_strings_generated::MSG_EXPORTING_DIAG_WIN,
            crate::ui_strings_generated::MSG_DIAG_BUSY_WIN,
        );
        return;
    }
    let raw = hwnd.0 as isize;
    let spawned = std::thread::Builder::new()
        .name("textvn-diag-export".into())
        .spawn(move || {
            let outcome = run_diag_export_cli();
            if let Ok(mut slot) = DIAG_EXPORT_RESULT.lock() {
                *slot = Some(outcome);
            }
            DIAG_EXPORT_IN_PROGRESS.store(false, Ordering::Release);
            let target = HWND(raw as *mut std::ffi::c_void);
            // SAFETY: PostMessageW tới cửa sổ cài đặt nếu còn tồn tại.
            let posted = unsafe {
                IsWindow(Some(target)).as_bool()
                    && PostMessageW(Some(target), WM_DIAG_EXPORT_DONE, WPARAM(0), LPARAM(0)).is_ok()
            };
            if !posted {
                if let Ok(mut slot) = DIAG_EXPORT_RESULT.lock() {
                    if let Some(res) = slot.take() {
                        present_diag_export_outcome(HWND::default(), res);
                    }
                }
            }
        });
    if spawned.is_err() {
        DIAG_EXPORT_IN_PROGRESS.store(false, Ordering::Release);
        show_information(
            hwnd,
            crate::ui_strings_generated::TITLE_DIAG_FAILED,
            crate::ui_strings_generated::ERR_THREAD_WIN,
        );
    }
}

/// E70: menu khay › Sức khỏe › Xuất log chẩn đoán — không có cửa sổ chủ; kết quả hiện
/// thẳng từ luồng nền (`IsWindow(NULL)` = false → `present_diag_export_outcome`).
#[cfg(windows)]
pub fn start_diag_export_detached() {
    start_diag_export(HWND::default());
}

#[cfg(windows)]
fn run_diag_export_cli() -> std::result::Result<DiagExportSuccess, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .ok_or_else(|| crate::ui_strings_generated::ERR_EXE_DIR_WIN.to_string())?;
    let cli_path = exe_dir.join("textvn-cli.exe");
    if !cli_path.is_file() {
        return Err(format!(
            "Không tìm thấy textvn-cli.exe tại: {}",
            cli_path.display()
        ));
    }
    let out = std::process::Command::new(&cli_path)
        .args(["doctor", "--export", "auto"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Không chạy được textvn-cli.exe: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let saved_line = stdout
        .lines()
        .find(|l| l.starts_with(crate::ui_strings_generated::DIAG_EXPORTED_PREFIX))
        .map(|s| s.to_string());
    if let Some(line) = saved_line {
        let mut highlights = Vec::new();
        for l in stdout.lines() {
            let trimmed = l.trim();
            if trimmed.starts_with(crate::ui_strings_generated::DIAG_TAG_ERROR)
                || trimmed.starts_with(crate::ui_strings_generated::DIAG_TAG_WARNING)
                || trimmed.starts_with(crate::ui_strings_generated::DIAG_TAG_HINT)
                || trimmed.starts_with("conflicts")
            {
                highlights.push(trimmed.to_string());
            }
        }
        let mut msg = format!(
            "{line}\n\n{}\n{}",
            crate::ui_strings_generated::DIAG_PRIVACY_NOTE,
            crate::ui_strings_generated::ui_fmt(
                crate::ui_strings_generated::DIAG_ATTACH_REPORT,
                &[("url", REPORT_ISSUE_URL)]
            )
        )
        .replace('\n', "\r\n");
        if !highlights.is_empty() {
            msg.push_str(&format!(
                "\r\n\r\n{}\r\n",
                crate::ui_strings_generated::DIAG_HIGHLIGHTS_TITLE
            ));
            for h in highlights.iter().take(10) {
                msg.push_str("  ");
                msg.push_str(h);
                msg.push_str("\r\n");
            }
        }
        let zip_path = line
            .trim_start_matches(crate::ui_strings_generated::DIAG_EXPORTED_PREFIX)
            .split(" (")
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        let summary = crate::diag_summary::build_issue_summary(
            env!("CARGO_PKG_VERSION"),
            &zip_path,
            &highlights,
            &crate::diag_summary::current_user_tokens(),
        );
        Ok(DiagExportSuccess {
            message: msg,
            summary,
            zip_path,
        })
    } else {
        Err(format!(
            "textvn-cli doctor --export thất bại (exit {:?}).\r\n{}",
            out.status.code(),
            stderr.trim()
        ))
    }
}

#[cfg(windows)]
fn handle_diag_export_done(hwnd: HWND) {
    let outcome = DIAG_EXPORT_RESULT.lock().ok().and_then(|mut s| s.take());
    if let Some(res) = outcome {
        present_diag_export_outcome(hwnd, res);
    }
}

#[cfg(windows)]
fn present_diag_export_outcome(
    hwnd: HWND,
    outcome: std::result::Result<DiagExportSuccess, String>,
) {
    match outcome {
        Ok(ok) => present_diag_export_success(hwnd, &ok.message, &ok.summary, &ok.zip_path),
        Err(err) => show_information(hwnd, crate::ui_strings_generated::TITLE_DIAG_FAILED, &err),
    }
}

#[cfg(windows)]
const DIAG_BTN_COPY: i32 = 2001;
#[cfg(windows)]
const DIAG_BTN_REPORT: i32 = 2002;
#[cfg(windows)]
const DIAG_BTN_CLOSE: i32 = 2003;
#[cfg(windows)]
const DIAG_BTN_OPEN_FOLDER: i32 = 2004;

/// Mở File Explorer và chọn sẵn tệp ZIP chẩn đoán để người dùng kéo thả trực tiếp khi báo lỗi.
#[cfg(windows)]
fn reveal_file_in_explorer(path: &str) {
    use windows::Win32::UI::Shell::ShellExecuteW;
    let trimmed = path.trim();
    if trimmed.is_empty() || !std::path::Path::new(trimmed).exists() {
        return;
    }
    let clean = trimmed.replace('"', "");
    let op = w("open");
    let exe = w("explorer.exe");
    let params = w(&format!("/select,\"{clean}\""));
    // SAFETY: chuỗi NUL-terminated sống suốt lời gọi ShellExecuteW.
    unsafe {
        ShellExecuteW(
            None,
            PCWSTR(op.as_ptr()),
            PCWSTR(exe.as_ptr()),
            PCWSTR(params.as_ptr()),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

/// E70/E72: kết quả chẩn đoán & xuất log với [Mở thư mục tệp ZIP] [Copy tóm tắt lỗi]
/// [Mở trang báo lỗi] [Đóng] — dùng `TDF_SIZE_TO_CONTENT` để không bao giờ cắt nút.
#[cfg(windows)]
fn present_diag_export_success(owner: HWND, msg: &str, summary: &str, zip_path: &str) {
    use windows::Win32::UI::Controls::{
        TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION,
        TDF_SIZE_TO_CONTENT,
    };
    let title = w(crate::ui_strings_generated::TITLE_DIAG_RESULT);
    let content = w(&msg.replace("\r\n", "\n"));
    let b_folder = w(crate::ui_strings_generated::BTN_OPEN_ZIP_DIR);
    let b_copy = w(crate::ui_strings_generated::BTN_COPY_SUMMARY);
    let b_report = w(crate::ui_strings_generated::BTN_OPEN_REPORT_PAGE);
    let b_close = w(crate::ui_strings_generated::BTN_CLOSE);
    let buttons = [
        TASKDIALOG_BUTTON {
            nButtonID: DIAG_BTN_OPEN_FOLDER,
            pszButtonText: PCWSTR(b_folder.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: DIAG_BTN_COPY,
            pszButtonText: PCWSTR(b_copy.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: DIAG_BTN_REPORT,
            pszButtonText: PCWSTR(b_report.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: DIAG_BTN_CLOSE,
            pszButtonText: PCWSTR(b_close.as_ptr()),
        },
    ];
    let cfg = TASKDIALOGCONFIG {
        cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: owner,
        dwFlags: TDF_ALLOW_DIALOG_CANCELLATION | TDF_SIZE_TO_CONTENT,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        pszContent: PCWSTR(content.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: DIAG_BTN_OPEN_FOLDER,
        ..Default::default()
    };
    loop {
        let mut pressed: i32 = 0;
        // SAFETY: mọi buffer/mảng trên stack sống suốt lời gọi modal đồng bộ.
        let ok = unsafe { TaskDialogIndirect(&cfg, Some(&mut pressed), None, None) }.is_ok();
        if !ok {
            show_information(owner, crate::ui_strings_generated::TITLE_DIAG_RESULT, msg);
            return;
        }
        match pressed {
            DIAG_BTN_OPEN_FOLDER => {
                reveal_file_in_explorer(zip_path);
                // Quay lại hộp thoại để người dùng có thể bấm tiếp [Copy tóm tắt lỗi] hoặc [Mở trang báo lỗi].
            }
            DIAG_BTN_COPY => {
                if copy_text_to_clipboard(owner, summary) {
                    show_information(
                        owner,
                        crate::ui_strings_generated::MSG_SUMMARY_COPIED,
                        crate::ui_strings_generated::DIAG_SUMMARY_COPIED_BODY,
                    );
                } else {
                    show_information(
                        owner,
                        crate::ui_strings_generated::ERR_COPY_FAILED_WIN,
                        crate::ui_strings_generated::ERR_CLIPBOARD_BUSY_WIN,
                    );
                }
                // Quay lại hộp thoại để người dùng bấm tiếp [Mở trang báo lỗi].
            }
            DIAG_BTN_REPORT => {
                open_url(REPORT_ISSUE_URL);
                return;
            }
            _ => return,
        }
    }
}

/// Chép văn bản Unicode vào clipboard (CF_UNICODETEXT = 13). Chỉ gọi khi người dùng bấm
/// [Copy tóm tắt lỗi] — không bao giờ đọc clipboard (G8).
#[cfg(windows)]
fn copy_text_to_clipboard(owner: HWND, text: &str) -> bool {
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    const CF_UNICODETEXT: u32 = 13;
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    // SAFETY: chuỗi Win32 clipboard chuẩn; vùng nhớ HGLOBAL chuyển quyền sở hữu cho hệ
    // thống khi SetClipboardData thành công, tự giải phóng khi thất bại.
    unsafe {
        let owner_opt = if owner.0.is_null() { None } else { Some(owner) };
        if OpenClipboard(owner_opt).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let ok = match GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) {
            Ok(h) => {
                let p = GlobalLock(h) as *mut u16;
                if p.is_null() {
                    let _ = GlobalFree(Some(h));
                    false
                } else {
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), p, wide.len());
                    let _ = GlobalUnlock(h);
                    if SetClipboardData(CF_UNICODETEXT, Some(HANDLE(h.0))).is_ok() {
                        true
                    } else {
                        let _ = GlobalFree(Some(HGLOBAL(h.0)));
                        false
                    }
                }
            }
            Err(_) => false,
        };
        let _ = CloseClipboard();
        ok
    }
}

/// R2-32 + E65: chạy `textvn-cli register --dll <dll>` + `textvn-cli activate` ở thread nền
/// (không bao giờ chặn thread UI đang giữ LL hook), rồi báo kết quả qua `WM_TSF_SETUP_DONE`.
#[cfg(windows)]
fn start_tsf_setup(hwnd: HWND) {
    if TSF_SETUP_IN_PROGRESS
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        show_information(
            hwnd,
            crate::ui_strings_generated::MSG_INSTALLING_TSF_WIN,
            crate::ui_strings_generated::MSG_TSF_BUSY_WIN,
        );
        return;
    }
    let raw = hwnd.0 as isize;
    let spawned = std::thread::Builder::new()
        .name("textvn-tsf-setup".into())
        .spawn(move || {
            let outcome = register_and_activate_tsf();
            if let Ok(mut slot) = TSF_SETUP_RESULT.lock() {
                *slot = Some(outcome);
            }
            TSF_SETUP_IN_PROGRESS.store(false, Ordering::Release);
            let target = HWND(raw as *mut std::ffi::c_void);
            // SAFETY: PostMessageW tới cửa sổ cài đặt (nếu còn tồn tại).
            let posted = unsafe {
                IsWindow(Some(target)).as_bool()
                    && PostMessageW(Some(target), WM_TSF_SETUP_DONE, WPARAM(0), LPARAM(0)).is_ok()
            };
            if !posted {
                // Cửa sổ cài đặt đã đóng trong lúc chờ → vẫn hiện kết quả cho người dùng.
                handle_tsf_setup_done(HWND::default());
            }
        });
    if spawned.is_err() {
        TSF_SETUP_IN_PROGRESS.store(false, Ordering::Release);
        show_information(
            hwnd,
            crate::ui_strings_generated::ERR_REGISTER_TSF_TITLE_WIN,
            crate::ui_strings_generated::ERR_SPAWN_CLI_WIN,
        );
    }
}

#[cfg(windows)]
fn handle_tsf_setup_done(owner: HWND) {
    let outcome = TSF_SETUP_RESULT
        .lock()
        .ok()
        .and_then(|mut slot| slot.take());
    let Some(outcome) = outcome else {
        return;
    };
    let parent = if owner.is_invalid() {
        None
    } else {
        Some(owner)
    };
    let show_msg = |title: &str, body: &str, flags: MESSAGEBOX_STYLE| {
        let t = w(title);
        let b = w(body);
        // SAFETY: chuỗi NUL-terminated sống suốt lời gọi MessageBoxW.
        unsafe {
            MessageBoxW(parent, PCWSTR(b.as_ptr()), PCWSTR(t.as_ptr()), flags);
        }
    };
    match outcome {
        TsfSetupOutcome::Activated => {
            // B7: sau khi cài & bật TSF thành công, đảm bảo chế độ đang ở tiếng Việt [V].
            if let Some((enabled, ver)) = with_ctx(|ctx| {
                let (e, v) = ctx.svc.set_global_enabled(true);
                ctx.ipc.broadcast_state_update("*", e, v);
                (e, v)
            }) {
                let _ = (enabled, ver);
                crate::notify_tray_state_changed();
            }
            show_msg(
                crate::ui_strings_generated::TSF_OK_TITLE_WIN,
                crate::ui_strings_generated::TSF_OK_BODY_WIN,
                MB_OK | MB_ICONINFORMATION,
            );
        }
        TsfSetupOutcome::RegisteredNeedsManualActivate(detail) => {
            show_msg(
                crate::ui_strings_generated::TSF_MANUAL_TITLE_WIN,
                &detail,
                MB_OK | MB_ICONWARNING,
            );
        }
        TsfSetupOutcome::Failed(detail) => {
            show_msg(
                crate::ui_strings_generated::ERR_REGISTER_TSF_TITLE_WIN,
                &detail,
                MB_OK | MB_ICONWARNING,
            );
        }
    }
}

#[cfg(windows)]
fn register_and_activate_tsf() -> TsfSetupOutcome {
    if crate::store_win::refuse_if_packaged(crate::ui_strings_generated::TSF_MANUAL_REGISTER_WIN) {
        return TsfSetupOutcome::Failed(
            crate::ui_strings_generated::TSF_STORE_REFUSED_WIN.to_string(),
        );
    }
    let Ok(exe) = std::env::current_exe() else {
        return TsfSetupOutcome::Failed(
            crate::ui_strings_generated::TSF_EXE_UNKNOWN_WIN.to_string(),
        );
    };
    let Some(dir) = exe.parent() else {
        return TsfSetupOutcome::Failed(crate::ui_strings_generated::ERR_EXE_DIR_WIN.to_string());
    };
    let cli_path = dir.join("textvn-cli.exe");
    if !cli_path.is_file() {
        return TsfSetupOutcome::Failed(crate::ui_strings_generated::ui_fmt(
            crate::ui_strings_generated::TSF_CLI_MISSING_WIN,
            &[("path", &cli_path.display().to_string())],
        ));
    }
    let Some(dll_path) = ["textvn-tsf.dll", "textvn_win_tsf.dll"]
        .iter()
        .map(|n| dir.join(n))
        .find(|p| p.is_file())
    else {
        return TsfSetupOutcome::Failed(crate::ui_strings_generated::ui_fmt(
            crate::ui_strings_generated::TSF_DLL_MISSING_WIN,
            &[("dir", &dir.display().to_string())],
        ));
    };

    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let reg_status = std::process::Command::new(&cli_path)
        .arg("register")
        .arg("--dll")
        .arg(&dll_path)
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    let exit_code = match reg_status {
        Ok(st) if st.success() => 0,
        Ok(st) => st.code().unwrap_or(-1),
        Err(err) => {
            return TsfSetupOutcome::Failed(crate::ui_strings_generated::ui_fmt(
                crate::ui_strings_generated::TSF_CLI_RUN_FAILED_WIN,
                &[("err", &err.to_string())],
            ));
        }
    };

    if exit_code != 0 {
        let mut message = crate::ui_strings_generated::ui_fmt(
            crate::ui_strings_generated::TSF_REGISTER_FAILED_WIN,
            &[("code", &exit_code.to_string())],
        );
        append_register_log_tail(&mut message);
        message.push_str("\r\n\r\n");
        message.push_str(&advice_for_failure(exit_code, &message));
        return TsfSetupOutcome::Failed(message);
    }

    // Bước 2: kiểm tra kích hoạt thật (B7 / E65 trên Windows 11 Enterprise 23H2 & 24H2+).
    std::thread::sleep(std::time::Duration::from_millis(300));
    let act_ok = std::process::Command::new(&cli_path)
        .arg("activate")
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .is_ok_and(|s| s.success());
    if act_ok {
        return TsfSetupOutcome::Activated;
    }

    let latest_run = register_log_path().and_then(|p| read_log_tail(&p, usize::MAX));
    // E184: tài khoản này không thể dùng TSF (thiếu đăng ký phạm vi máy) → bật ngay chế
    // độ tương thích (hook) để người dùng gõ được, giống luồng khởi động của tray.
    if is_e184_run(latest_run.as_deref()) && crate::compatibility_hook_path().is_some() {
        crate::notify_start_compatibility_hook();
    }
    let mut message = String::from(activation_failure_text(latest_run.as_deref()));
    append_register_log_tail(&mut message);
    TsfSetupOutcome::RegisteredNeedsManualActivate(message)
}

/// Lần đăng ký mới nhất có dòng E184 của CLI (tài khoản không ghi được HKLM, máy chưa có
/// đăng ký phạm vi máy).
#[cfg_attr(not(windows), allow(dead_code))]
fn is_e184_run(latest_register_run: Option<&str>) -> bool {
    latest_register_run.is_some_and(|log| log.contains("(E184)"))
}

/// E184 → lời giải thích riêng (TextVN tự chuyển sang hook; có quyền quản trị thì đồng ý
/// UAC một lần). Khác thì giữ lời khuyên chung khi Windows từ chối kích hoạt.
#[cfg_attr(not(windows), allow(dead_code))]
fn activation_failure_text(latest_register_run: Option<&str>) -> &'static str {
    if is_e184_run(latest_register_run) {
        crate::ui_strings_generated::TSF_NEEDS_ADMIN_WIN
    } else {
        crate::ui_strings_generated::TSF_ACTIVATE_FAILED_WIN
    }
}

#[cfg(windows)]
fn append_register_log_tail(message: &mut String) {
    match register_log_path() {
        Some(path) => {
            if let Some(tail) = read_log_tail(&path, 12) {
                message.push_str(crate::ui_strings_generated::TSF_LOG_DETAIL_WIN);
                message.push_str(&tail);
            } else {
                message.push_str(crate::ui_strings_generated::TSF_LOG_UNREADABLE_WIN);
            }
            message.push_str(&crate::ui_strings_generated::ui_fmt(
                crate::ui_strings_generated::TSF_LOG_FULL_WIN,
                &[("path", &path.display().to_string())],
            ));
        }
        None => message.push_str(crate::ui_strings_generated::TSF_LOG_NO_APPDATA_WIN),
    }
}

/// `%LOCALAPPDATA%\TextVN\logs\register.log` — CLI ghi mọi bước vào đây (kể cả
/// khi chạy ẩn console, lý do thật chỉ nằm trong file).
#[cfg_attr(not(windows), allow(dead_code))]
fn register_log_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(
        std::path::PathBuf::from(base)
            .join("TextVN")
            .join("logs")
            .join("register.log"),
    )
}

/// `max_lines` dòng cuối của lần đăng ký mới nhất trong log (thuần path → test mọi OS).
#[cfg_attr(not(windows), allow(dead_code))]
fn read_log_tail(path: &std::path::Path, max_lines: usize) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;
    let lines: Vec<&str> = content.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        return None;
    }
    // register.log được append qua nhiều lần chạy — chỉ lấy từ ranh giới run mới nhất.
    let run_start = lines
        .iter()
        .rposition(|line| line.contains("=== TextVN register ("))
        .unwrap_or(0);
    let start = lines.len().saturating_sub(max_lines).max(run_start);
    Some(lines[start..].join("\r\n"))
}

/// Gợi ý theo nguyên nhân THẬT trong log/exit code (E65: cập nhật khớp log thực tế
/// của CLI hiện tại — `RegisterProfile qua API TSF` và `InstallLayoutOrTip` trên
/// Windows 11 Enterprise 23H2/24H2+, đồng thời giữ tương thích chuỗi log bản cũ).
#[cfg_attr(not(windows), allow(dead_code))]
fn advice_for_failure(exit_code: i32, detail: &str) -> String {
    if exit_code == 3 {
        return crate::ui_strings_generated::TSF_ADVICE_ADMIN_WIN.to_string();
    }
    if detail.contains("InstallLayoutOrTip")
        && detail.contains(crate::ui_strings_generated::TSF_PROFILE_ADD_FAILED_WIN)
    {
        return crate::ui_strings_generated::TSF_ADVICE_HKLM_WIN.to_string();
    }
    if (detail.contains("RegisterProfile qua API TSF →")
        || detail.contains("Đăng ký qua API TSF → 0x80004005"))
        && detail.contains(crate::ui_strings_generated::TSF_POST_CHECK_FAILED_WIN)
    {
        return crate::ui_strings_generated::TSF_ADVICE_NOT_RECOGNIZED_WIN.to_string();
    }
    if detail.contains("ACCESS_DENIED") || detail.contains("0x00000005") {
        return crate::ui_strings_generated::TSF_ADVICE_DENIED_WIN.to_string();
    }
    if detail.contains(crate::ui_strings_generated::ERR_TSF_DLL_MISSING_WIN) {
        return crate::ui_strings_generated::TSF_ADVICE_DLL_WIN.to_string();
    }
    crate::ui_strings_generated::TSF_ADVICE_DEFAULT_WIN.to_string()
}

#[cfg(test)]
mod tests {
    use crate::ui_strings_generated as ug;

    /// U-2: bài hướng dẫn ghép từ cùng các đoạn trong `strings.toml` ở cả 3 hệ điều hành.
    /// Dương: mỗi hệ điều hành tham chiếu đủ đoạn chung; âm: không còn bản chép chữ; biên: Windows dùng CR LF.
    #[test]
    fn u2_bai_huong_dan_mot_nguon() {
        let linux = include_str!("../../adapters/linux-settings/src/settings_model.c");
        let mac = include_str!("../../adapters/macos-app/Sources/TextVNAppLib/AppInfo.swift");
        for (id, camel) in [
            ("HELP_TELEX", "helpTelex"),
            ("HELP_VNI", "helpVni"),
            ("HELP_QUICK_TELEX", "helpQuickTelex"),
            ("HELP_MACRO", "helpMacro"),
            ("HELP_MATH_BODY", "helpMathBody"),
            ("HELP_DIAG", "helpDiag"),
        ] {
            assert!(linux.contains(&format!("TV_UI_{id}")), "Linux thiếu {id}");
            assert!(
                mac.contains(&format!("UiStrings.{camel}")),
                "macOS thiếu {id}"
            );
        }
        for (os, src) in [("Linux", linux), ("macOS", mac)] {
            assert!(
                !src.contains(ug::HELP_VNI),
                "{os} còn chép chữ bài hướng dẫn"
            );
        }
        let win = help_text();
        assert!(win.contains(&ug::HELP_VNI.replace('\n', "\r\n")));
        assert!(!win.contains('\n') || win.matches("\r\n").count() == win.matches('\n').count());
        assert!(win.contains(ug::HELP_TOGGLE_WIN) && !win.contains(ug::HELP_TOGGLE_LINUX));
    }

    /// U-1: `ui_fmt` — dương (thay đủ), âm (chỗ giữ lạ để nguyên), biên (không tham số, tham số thừa).
    #[test]
    fn u1_ui_fmt_duong_am_bien() {
        assert_eq!(
            ug::ui_fmt("Chào {ten}, {ten}!", &[("ten", "An")]),
            "Chào An, An!"
        );
        assert_eq!(ug::ui_fmt("Chào {la}", &[("ten", "An")]), "Chào {la}");
        assert_eq!(ug::ui_fmt("x", &[]), "x");
        assert_eq!(ug::ui_fmt("x", &[("thua", "y")]), "x");
    }

    /// G22 (UI-STR-1): chữ giao diện dùng chung nằm ở `data/ui/strings.toml`; mã của từng OS tham chiếu hằng sinh mã
    /// (Rust `ui_strings_generated::ID`, C `TV_UI_ID`, Swift `UiStrings.id`). Tệp nguồn "có nhãn" khi chứa chữ thật
    /// HOẶC tên hằng tương ứng.
    fn has_label(src: &str, text: &str) -> bool {
        const IDS: &[(&str, &str)] = &[
            (ug::GRP_TYPING, "grp_typing"),
            (ug::NAME_MATH_SCIENCE, "name_math_science"),
            (ug::GRP_ASSIST, "grp_assist"),
            (ug::LBL_MODE, "lbl_mode"),
            (ug::LBL_SWITCH_KEY, "lbl_switch_key"),
            (ug::VAL_SWITCH_KEY, "val_switch_key"),
            (ug::BTN_DISCUSS, "btn_discuss"),
            (ug::BTN_REPORT_BUG, "btn_report_bug"),
            (ug::BTN_DIAG, "btn_diag"),
            (ug::MENU_DIAG_DOTS, "menu_diag_dots"),
            (ug::BTN_OPEN_ZIP_DIR, "btn_open_zip_dir"),
        ];
        let id = IDS.iter().find(|(t, _)| *t == text).map(|(_, i)| *i);
        let camel = |id: &str| {
            let mut parts = id.split('_');
            let mut out = parts.next().unwrap_or("").to_string();
            for p in parts {
                let mut cs = p.chars();
                if let Some(f) = cs.next() {
                    out.push(f.to_ascii_uppercase());
                    out.push_str(cs.as_str());
                }
            }
            out
        };
        src.contains(text)
            || id.is_some_and(|i| {
                src.contains(&format!("TV_UI_{}", i.to_ascii_uppercase()))
                    || src.contains(&format!("UiStrings.{}", camel(i)))
                    || src.contains(&format!("ui_strings_generated::{}", i.to_ascii_uppercase()))
            })
    }

    /// ENT-POLICY-1: mọi khoá trong `POLICY_CONTROLS` là khoá thật của `config.v1` — khoá nó trong
    /// chính sách cho ra cấu hình hợp lệ và `is_locked` nhận đúng (đổi tên trường mà quên bảng ⇒ đỏ).
    #[test]
    fn ent_policy_bang_control_khop_schema() {
        let schema = include_str!("../../schemas/config.v1.schema.json");
        for &(_, key) in POLICY_CONTROLS {
            let leaf = key.rsplit('.').next().unwrap();
            assert!(
                schema.contains(&format!("\"{leaf}\"")),
                "khoá `{key}` không có trong schema"
            );
            let mut nested = String::from("true");
            for part in key.split('.').rev() {
                nested = format!("{{\"{part}\": {nested}}}");
            }
            let p = textvn_config::policy::Policy {
                locked: serde_json::from_str::<serde_json::Value>(&nested)
                    .unwrap()
                    .as_object()
                    .unwrap()
                    .clone(),
                defaults: Default::default(),
            };
            assert!(p.is_locked(key), "{key}");
        }
    }

    use super::*;

    #[test]
    fn control_ids_are_distinct() {
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut ids = vec![
            ID_COMBO_CHARSET,
            ID_COMBO_METHOD,
            ID_CHK_AUTO_RESTORE,
            ID_CHK_FREE_MARKING,
            ID_CHK_AUTOSTART,
            ID_CHK_CTRL_SHIFT,
            ID_CHK_GLOBAL_ENABLED,
            ID_RAD_DIACRITIC_NEW,
            ID_RAD_DIACRITIC_OLD,
            ID_BTN_CLOSE,
            ID_BTN_DEFAULT,
            ID_BTN_EXIT,
            ID_BTN_HELP,
            ID_BTN_ABOUT,
            ID_CHK_AUTO_CAPITALIZE,
            ID_CHK_QUICK_TELEX,
            ID_CHK_MACRO_WHEN_OFF,
            ID_CHK_SHOW_ON_STARTUP,
            ID_BTN_MACROS,
            ID_COMBO_ASSIST_MODE,
            ID_LBL_ASSIST_HINT,
            ID_CHK_STYLE,
            ID_CHK_MATH,
            ID_CHK_EMOJI_INLINE,
            ID_BTN_STYLE_CLEAR,
            ID_LBL_STYLE_STATS,
            ID_RAD_TRIGGER_TAB,
            ID_RAD_TRIGGER_SPACE,
        ];
        #[cfg(windows)]
        ids.extend([
            ID_TAB_WORDS,
            ID_EDIT_WORDS,
            ID_LBL_WORDS_HINT,
            ID_BTN_WORDS_SAVE,
            ID_BTN_WORDS_CANCEL,
        ]);
        let mut set = std::collections::HashSet::new();
        for id in ids {
            assert!(set.insert(id), "Duplicate dialog control ID: {id}");
            // IDOK/IDCANCEL (1/2) do IsDialogMessage tự gửi — không được trùng.
            assert!(id > IDCANCEL_CMD);
        }
    }

    /// Nhãn phải khớp bảng cài đặt Linux từng chữ (UI thống nhất — ui-spec.md).
    #[test]
    fn labels_match_linux_settings_panel() {
        let linux = [
            include_str!("../../adapters/linux-settings/src/settings_window.c"),
            include_str!("../../adapters/linux-settings/src/settings_model.c"),
        ]
        .concat();
        // 0.2.14: kiểm luôn macOS — ba nền tảng PHẢI cùng nhãn (yêu cầu chủ repo:
        // "thống nhất UI cho cả 3 nền tảng, buộc phải giống nhau").
        let macos =
            include_str!("../../adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift");
        // R2-106: bảng mã/kiểu gõ phải CÙNG nhãn VÀ CÙNG thứ tự trên cả Linux lẫn macOS
        // (trước chỉ kiểm Linux — macOS lệch từ đầu: "1. Unicode dựng sẵn", TCVN3 đứng
        // thứ 2, "4. Microsoft" thay "Telex đơn giản").
        let same_order = |src: &str, labels: &[&str], wrap: &dyn Fn(&str) -> String, os: &str| {
            let mut last = 0usize;
            for label in labels {
                let pos = src
                    .find(&wrap(label))
                    .unwrap_or_else(|| panic!("nhãn `{label}` thiếu trong bảng cài đặt {os}"));
                assert!(
                    pos >= last,
                    "nhãn `{label}` sai thứ tự trong bảng cài đặt {os}"
                );
                last = pos;
            }
        };
        // SF-9: charset_labels, method_labels & assist_mode_labels dùng hằng sinh từ `data/ui/strings.toml`
        // trên cả 3 OS (Rust `ui_strings_generated`, C `TV_UI_*`, Swift `UiStrings.*`).
        let raw = |l: &str| l.to_string();
        assert_eq!(CHARSET_LABELS.len(), 4);
        assert_eq!(METHOD_LABELS.len(), 4);
        assert_eq!(ASSIST_MODE_LABELS.len(), 3);
        same_order(
            &linux,
            &[
                "TV_UI_CHARSET_LABELS_0",
                "TV_UI_CHARSET_LABELS_1",
                "TV_UI_CHARSET_LABELS_2",
                "TV_UI_CHARSET_LABELS_3",
            ],
            &raw,
            "Linux",
        );
        same_order(
            macos,
            &[
                "Text(UiStrings.charsetLabels[0])",
                "Text(UiStrings.charsetLabels[1])",
                "Text(UiStrings.charsetLabels[2])",
                "Text(UiStrings.charsetLabels[3])",
            ],
            &raw,
            "macOS",
        );
        same_order(
            &linux,
            &[
                "TV_UI_METHOD_LABELS_0",
                "TV_UI_METHOD_LABELS_1",
                "TV_UI_METHOD_LABELS_2",
                "TV_UI_METHOD_LABELS_3",
            ],
            &raw,
            "Linux",
        );
        same_order(
            &linux,
            &[
                "TV_UI_ASSIST_MODE_LABELS_0",
                "TV_UI_ASSIST_MODE_LABELS_1",
                "TV_UI_ASSIST_MODE_LABELS_2",
            ],
            &raw,
            "Linux",
        );
        same_order(
            macos,
            &[
                "Text(UiStrings.methodLabels[0])",
                "Text(UiStrings.methodLabels[1])",
                "Text(UiStrings.methodLabels[2])",
                "Text(UiStrings.methodLabels[3])",
            ],
            &raw,
            "macOS",
        );
        same_order(
            macos,
            &[
                "Text(UiStrings.assistModeLabels[0])",
                "Text(UiStrings.assistModeLabels[1])",
                "Text(UiStrings.assistModeLabels[2])",
            ],
            &raw,
            "macOS",
        );
        // P11: checkbox "Math & Science" trong "Tùy chọn gõ" phải có đủ trên 3 nền tảng.
        for (os, src) in [("Linux", linux.as_str()), ("macOS", macos)] {
            assert!(
                has_label(src, ug::NAME_MATH_SCIENCE),
                "thiếu checkbox Math & Science ({os})"
            );
        }
        assert!(
            has_label(include_str!("settings_dialog.rs"), ug::NAME_MATH_SCIENCE),
            "thiếu checkbox Math & Science (Windows)"
        );
        // Khung + nhãn hàng của Trợ lý ngữ pháp (AS-060, parity-checklist §58).
        for label in [ug::GRP_ASSIST, ug::LBL_MODE] {
            assert!(has_label(&linux, label), "thiếu `{label}` (Linux)");
            assert!(has_label(macos, label), "thiếu `{label}` (macOS)");
        }
        // Phím chuyển CỐ ĐỊNH (ui-spec.md §1) — macOS từng có 3 nút riêng
        // Ctrl + Shift / Alt + Z / Caps Lock mà Windows/Linux không có.
        let switch_hint = ug::VAL_SWITCH_KEY;
        for (os, src) in [("Linux", linux.as_str()), ("macOS", macos)] {
            assert!(
                has_label(src, ug::LBL_SWITCH_KEY),
                "thiếu hàng Phím chuyển ({os})"
            );
            assert!(
                has_label(src, switch_hint),
                "Phím chuyển phải ghi `{switch_hint}` ({os})"
            );
        }
        assert!(
            !macos.contains("\"Alt + Z\"") && !macos.contains("\"Caps Lock\""),
            "macOS không được có lựa chọn phím chuyển riêng (R2-106)"
        );
        // AUDIT-110 (G22): nhãn Bảng điều khiển MỘT nguồn (`data/ui/strings.toml`) — 3 OS dùng hằng sinh mã;
        // còn sót chuỗi chép tay thì `cargo xtask check-ui` báo đỏ.
        for (c_name, swift_name) in [
            ("TV_UI_CHK_VIETNAMESE", "UiStrings.chkVietnamese"),
            ("TV_UI_RADIO_DIACRITIC_NEW", "UiStrings.radioDiacriticNew"),
            ("TV_UI_RADIO_DIACRITIC_OLD", "UiStrings.radioDiacriticOld"),
            (
                "TV_UI_CHK_AUTO_RESTORE_ENGLISH",
                "UiStrings.chkAutoRestoreEnglish",
            ),
            ("TV_UI_CHK_FREE_MARKING", "UiStrings.chkFreeMarking"),
            ("TV_UI_CHK_AUTO_CAPITALIZE", "UiStrings.chkAutoCapitalize"),
            ("TV_UI_CHK_QUICK_TELEX", "UiStrings.chkQuickTelex"),
            ("TV_UI_CHK_SUGGEST", "UiStrings.chkSuggest"),
            ("TV_UI_CHK_MACRO_VI_OFF", "UiStrings.chkMacroViOff"),
            ("TV_UI_CHK_STYLE_PROFILE", "UiStrings.chkStyleProfile"),
            ("TV_UI_BTN_STYLE_CLEAR", "UiStrings.btnStyleClear"),
            ("TV_UI_LBL_CHARSET", "UiStrings.lblCharset"),
            ("TV_UI_LBL_METHOD", "UiStrings.lblMethod"),
        ] {
            assert!(linux.contains(c_name), "Linux thiếu hằng {c_name}");
            assert!(macos.contains(swift_name), "macOS thiếu {swift_name}");
        }
        assert_eq!(
            STYLE_CHECKBOX_LABEL,
            crate::ui_strings_generated::CHK_STYLE_PROFILE
        );
        assert_eq!(
            STYLE_CLEAR_LABEL,
            crate::ui_strings_generated::BTN_STYLE_CLEAR
        );
        // EMOJI-6a: nhãn checkbox emoji inline đi qua hằng sinh từ strings.toml — kiểm theo TÊN hằng.
        let linux_all = [
            include_str!("../../adapters/linux-settings/src/settings_model.c"),
            include_str!("../../adapters/linux-settings/src/settings_window.c"),
            include_str!("../../adapters/linux-common/include/ui_strings_generated.h"),
        ]
        .concat();
        assert!(
            linux_all.contains("TV_UI_CHK_EMOJI_INLINE"),
            "Linux thiếu hằng TV_UI_CHK_EMOJI_INLINE"
        );
        assert!(
            macos.contains("UiStrings.chkEmojiInline"),
            "macOS thiếu UiStrings.chkEmojiInline"
        );
        assert!(
            linux_all.contains(crate::ui_strings_generated::CHK_EMOJI_INLINE),
            "ui_strings_generated.h phải chứa đúng chuỗi nhãn"
        );
        // UI-MERGE: nhãn nút "Gõ tắt & Từ điển..." phải đi qua hằng sinh từ strings.toml ở cả
        // Linux (TV_UI_BTN_WORDS) và macOS (UiStrings.btnWords) — không chép tay literal.
        assert!(
            linux.contains("TV_UI_BTN_WORDS"),
            "Linux thiếu hằng TV_UI_BTN_WORDS"
        );
        assert!(
            macos.contains("UiStrings.btnWords"),
            "macOS thiếu hằng UiStrings.btnWords"
        );
        assert!(
            linux.contains("TV_UI_TAB_MACROS") && linux.contains("TV_UI_TAB_ENGLISH_WORDS"),
            "Linux thiếu hằng nhãn 2 tab"
        );
        assert!(
            macos.contains("UiStrings.tabMacros") && macos.contains("UiStrings.tabEnglishWords"),
            "macOS thiếu hằng nhãn 2 tab"
        );
    }

    /// 0.2.75: không còn ô "Tự động sửa" — ba chế độ dùng chung `assist_mode_hints` trên 3 OS (SF-9) và không OS nào còn nhãn cũ.
    #[test]
    fn assist_mode_hints_match_every_platform() {
        let linux = [
            include_str!("../../adapters/linux-settings/src/settings_model.c"),
            include_str!("../../adapters/linux-settings/src/settings_window.c"),
        ]
        .concat();
        let mac = include_str!("../../adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift");
        assert_eq!(ASSIST_MODE_HINTS.len(), 3);
        for (i, hint) in ASSIST_MODE_HINTS.iter().enumerate() {
            assert!(
                hint.chars().count() <= 55,
                "mô tả phải vừa MỘT dòng: `{hint}`"
            );
            let c_sym = format!("TV_UI_ASSIST_MODE_HINTS_{i}");
            let sw_sym = format!("UiStrings.assistModeHints[{i}]");
            assert!(linux.contains(&c_sym), "Linux thiếu hằng `{c_sym}`");
            assert!(mac.contains(&sw_sym), "macOS thiếu hằng `{sw_sym}`");
        }
        for src in [linux.as_str(), mac] {
            assert!(!src.contains("Tự động sửa:"), "còn nhãn `Tự động sửa:`");
            assert!(!src.contains("An toàn (lỗi khách quan)"));
        }
        #[cfg(windows)]
        assert!(!DIALOG_LAYOUT.iter().any(|c| c.text == "Tự động sửa:"));
        assert!(
            ASSIST_MODE_LABELS[2].contains("Tự sửa") && ASSIST_MODE_LABELS[2].contains("an toàn")
        );
    }

    /// Dòng số liệu tự học + Dream RSI: cùng định dạng 3 nền tảng (macOS dựng ở `ConfigModel.swift`).
    #[test]
    fn style_stats_line_matches_every_platform() {
        let linux = include_str!("../../adapters/linux-settings/src/settings_window.c");
        let mac = include_str!("../../adapters/macos-app/Sources/TextVNAppLib/ConfigModel.swift");
        // U-3: cả 3 hệ điều hành dùng chung chữ `rsi_line` / `rsi_sel_suffix` trong strings.toml.
        assert!(linux.contains("TV_UI_RSI_LINE") && linux.contains("TV_UI_RSI_SEL_SUFFIX"));
        assert!(mac.contains("UiStrings.rsiLine") && mac.contains("UiStrings.rsiSelSuffix"));
        assert!(!linux.contains("Dream RSI: tiết kiệm") && !mac.contains("Dream RSI: tiết kiệm"));
        let rsi = textvn_config::RsiTotals {
            keys_typed: 60,
            accepts: 4,
            chars_saved: 40,
            sel_fixes: 0,
        };
        assert_eq!(
            style_stats_text(1, 0, &rsi),
            "Đã học: 1 từ · 0 cặp sửa  |  Dream RSI: tiết kiệm 40% số phím (40 ký tự)"
        );
        let rsi_sel = textvn_config::RsiTotals {
            sel_fixes: 3,
            ..rsi
        };
        assert_eq!(
            style_stats_text(1, 0, &rsi_sel),
            "Đã học: 1 từ · 0 cặp sửa  |  Dream RSI: tiết kiệm 40% số phím (40 ký tự) · SEL: 3 lỗi đã sửa"
        );
        assert_eq!(
            style_stats_text(0, 0, &textvn_config::RsiTotals::default()),
            "Đã học: 0 từ · 0 cặp sửa  |  Dream RSI: tiết kiệm 0% số phím (0 ký tự)"
        );
        // Hộp thoại xác nhận cùng nội dung 3 nền tảng.
        assert!(linux.contains("TV_UI_CONFIRM_CLEAR_BODY"));
        assert!(
            include_str!("../../adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift")
                .contains("UiStrings.confirmClearBody")
        );
        assert!(STYLE_CLEAR_CONFIRM
            .contains("Xóa toàn bộ từ, cặp sửa và số liệu Dream RSI đã học trên máy này?"));
    }

    /// Popup "Thông tin": CÙNG nội dung từ `data/ui/strings.toml` trên 3 nền tảng (SF-9).
    #[test]
    fn about_text_matches_every_platform() {
        let linux = include_str!("../../adapters/linux-settings/src/settings_model.c");
        let mac_info = include_str!("../../adapters/macos-app/Sources/TextVNAppLib/AppInfo.swift");
        let mac_settings =
            include_str!("../../adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift");
        let mac_delegate =
            include_str!("../../adapters/macos-app/Sources/TextVNAppLib/AppDelegate.swift");
        let windows = about_text("9.9.9");
        assert!(windows.starts_with("TextVN 9.9.9\r\n"));
        for part in std::iter::once(ABOUT_TAGLINE).chain(ABOUT_DETAILS) {
            assert!(windows.contains(part), "Windows thiếu `{part}`");
        }
        assert!(
            linux.contains("TV_UI_ABOUT_TAGLINE"),
            "Linux thiếu TV_UI_ABOUT_TAGLINE"
        );
        for i in 0..ABOUT_DETAILS.len() {
            assert!(
                linux.contains(&format!("TV_UI_ABOUT_DETAILS_{i}")),
                "Linux thiếu TV_UI_ABOUT_DETAILS_{i}"
            );
        }
        assert!(
            mac_info.contains("UiStrings.aboutTagline"),
            "macOS thiếu UiStrings.aboutTagline"
        );
        assert!(
            mac_info.contains("UiStrings.aboutDetails"),
            "macOS thiếu UiStrings.aboutDetails"
        );
        // Hai popup macOS (Settings + menu bar) cùng đọc AppInfo — không chép chuỗi riêng.
        for src in [mac_settings, mac_delegate] {
            assert!(src.contains("AppInfo.aboutMessage"));
        }
        for (os, src) in [
            ("Windows", windows.as_str()),
            ("Linux", linux),
            ("macOS", mac_settings),
            ("macOS", mac_delegate),
        ] {
            assert!(
                !src.contains("Bộ gõ tiếng Việt cho "),
                "{os} còn câu giới thiệu riêng theo nền tảng"
            );
        }
    }

    /// Cửa sổ "Hướng dẫn" có nút Thảo luận + Báo lỗi trên CẢ 3 nền tảng, cùng URL từ `data/ui/strings.toml` (SF-9).
    #[test]
    fn help_window_links_match_every_platform() {
        use crate::ui_strings_generated::{
            URL_DISCUSSIONS, URL_EMOJI_GUIDE, URL_ISSUES, URL_MATH_GUIDE,
        };
        assert!(URL_DISCUSSIONS.ends_with("/discussions"));
        assert!(URL_ISSUES.ends_with("/issues"));
        assert!(URL_MATH_GUIDE.ends_with("/MATH_SCIENCE_GUIDE.md"));
        // UI-HELP-2: tài liệu toàn bộ emoji (sinh từ danh mục — core/tests/emoji_guide_doc.rs).
        assert!(URL_EMOJI_GUIDE.ends_with("/docs/EMOJI_GUIDE.md"));
        let windows = include_str!("settings_dialog.rs");
        let linux_model = include_str!("../../adapters/linux-settings/src/settings_model.c");
        let linux_win = include_str!("../../adapters/linux-settings/src/settings_window.c");
        let mac_info = include_str!("../../adapters/macos-app/Sources/TextVNAppLib/AppInfo.swift");
        let mac_view =
            include_str!("../../adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift");
        for sym in [
            "URL_DISCUSSIONS",
            "URL_ISSUES",
            "URL_MATH_GUIDE",
            "URL_EMOJI_GUIDE",
        ] {
            assert!(windows.contains(sym), "Windows thiếu `{sym}`");
            let c_sym = format!("TV_UI_{sym}");
            assert!(linux_model.contains(&c_sym), "Linux thiếu `{c_sym}`");
        }
        for sym in [
            "UiStrings.urlDiscussions",
            "UiStrings.urlIssues",
            "UiStrings.urlMathGuide",
            "UiStrings.urlEmojiGuide",
        ] {
            assert!(mac_info.contains(sym), "macOS thiếu `{sym}`");
        }
        for (os, src) in [
            ("Windows", windows),
            ("Linux GTK4/GTK3 (một nguồn)", linux_win),
            ("macOS", mac_view),
        ] {
            assert!(has_label(src, ug::BTN_DISCUSS), "{os} thiếu nút Thảo luận");
            assert!(has_label(src, ug::BTN_REPORT_BUG), "{os} thiếu nút Báo lỗi");
            assert!(
                has_label(src, ug::BTN_DIAG),
                "{os} thiếu nút Chẩn đoán & xuất log (E69/E72)"
            );
            // P11: nút Math & Science trong cửa sổ Hướng dẫn, ngay bên trái Thảo luận.
            assert!(
                has_label(src, ug::NAME_MATH_SCIENCE),
                "{os} thiếu nút Math & Science"
            );
        }
        // Windows: dùng Command Links + TDF_SIZE_TO_CONTENT để không bao giờ cắt nút ở DPI cao.
        assert!(
            windows.contains("TDF_USE_COMMAND_LINKS"),
            "Windows Hướng dẫn phải dùng TDF_USE_COMMAND_LINKS tránh tràn 6 nút ngang"
        );
        assert!(
            windows.contains("TDF_SIZE_TO_CONTENT"),
            "Windows Hướng dẫn phải bật TDF_SIZE_TO_CONTENT"
        );
        // UI-HELP-2: Hướng dẫn RỘNG thay vì cao (chủ repo 2026-12-03) — bề rộng cố định đủ lớn.
        assert!(windows.contains("cxWidth: HELP_DIALOG_WIDTH_DLU"));
        // Hằng chỉ tồn tại trên Windows (TaskDialog) — test này còn chạy trên Linux/macOS CI (E11).
        #[cfg(windows)]
        const {
            assert!(HELP_DIALOG_WIDTH_DLU >= 400)
        };
        assert!(
            has_label(windows, ug::BTN_OPEN_ZIP_DIR),
            "Windows kết quả chẩn đoán phải có nút Mở thư mục tệp ZIP"
        );
        assert!(
            has_label(linux_win, ug::BTN_OPEN_ZIP_DIR),
            "Linux GTK4/GTK3 kết quả chẩn đoán phải có nút Mở thư mục tệp ZIP"
        );
        // Cả 3 OS đều phải có mục [Chẩn đoán & xuất log] ngay cấp 1 menu khay / thanh menu (không giấu sâu).
        let win_menu = include_str!("menu.rs");
        let mac_delegate =
            include_str!("../../adapters/macos-app/Sources/TextVNAppLib/AppDelegate.swift");
        let linux_ibus = include_str!("../../adapters/linux-ibus/src/engine.c");
        let linux_fcitx5 = include_str!("../../adapters/linux-fcitx5/src/engine.cpp");
        for (target, src) in [
            ("Windows tray menu", win_menu),
            ("macOS menu bar", mac_delegate),
            ("Linux IBus menu", linux_ibus),
            ("Linux Fcitx5 menu", linux_fcitx5),
        ] {
            assert!(
                has_label(src, ug::MENU_DIAG_DOTS),
                "{target} thiếu mục Chẩn đoán & xuất log ở menu khay"
            );
        }
        // Thứ tự nút trong hàng nút Hướng dẫn: Math & Science đứng ngay bên TRÁI Thảo luận.
        // (marker theo từng OS vì nhãn "Math & Science" còn xuất hiện ở cả bảng cài đặt)
        let math_marker = |src: &str| {
            src.find("HELP_BTN_MATH")
                .map(|_| src.find("nButtonID: HELP_BTN_MATH").unwrap())
        };
        assert!(
            windows.find("nButtonID: HELP_BTN_MATH").unwrap()
                < windows.find("nButtonID: HELP_BTN_DISCUSS").unwrap(),
            "Windows: nút Math & Science phải trước nút Thảo luận"
        );
        let _ = math_marker;
        assert!(
            linux_win
                .find("gtk_button_new_with_label(TV_UI_NAME_MATH_SCIENCE)")
                .unwrap()
                < linux_win
                    .find("gtk_button_new_with_label(TV_UI_BTN_DISCUSS)")
                    .unwrap(),
            "Linux: nút Math & Science phải trước nút Thảo luận"
        );
        // macOS NSAlert hiển thị nút theo thứ tự ngược lại mã nguồn: muốn Math & Science
        // nằm bên TRÁI Thảo luận thì phải addButton SAU Thảo luận.
        assert!(
            mac_view
                .find("addButton(withTitle: UiStrings.btnDiscuss)")
                .unwrap()
                < mac_view
                    .find("addButton(withTitle: UiStrings.nameMathScience)")
                    .unwrap(),
            "macOS: addButton Math & Science phải sau Thảo luận (để hiện bên trái)"
        );
        // Không còn nút riêng ở hàng nút chính (Windows/Linux) — chỉ nằm trong cửa sổ Hướng dẫn.
        assert!(!windows.contains(concat!("ID_BTN_", "DISCUSS")));
        assert!(!linux_win.contains("internet-discussion-symbolic"));
        assert!(!linux_win.contains("on_discuss"));
        // Hàng nút Windows vẫn đủ "Gõ tắt..." (hồi quy da4cdfe0).
        assert!(windows.contains(BTN_WORDS));
    }

    /// Hàng nút (0.2.72): mỗi nút có biểu tượng + gợi ý; "Ẩn vào khay" và "Thoát" không còn dễ
    /// nhầm là cùng tắt ứng dụng; không còn nút "Cài & bật TSF" (tray tự đăng ký khi khởi động).
    #[cfg(windows)]
    #[test]
    fn button_row_has_icons_hints_and_no_tsf_button() {
        let row = [
            (ID_BTN_HELP, ug::BTN_HELP),
            (ID_BTN_ABOUT, ug::BTN_ABOUT),
            (ID_BTN_MACROS, BTN_WORDS),
            (ID_BTN_DEFAULT, ug::BTN_DEFAULTS),
            (ID_BTN_CLOSE, "Ẩn vào khay"),
            (ID_BTN_EXIT, "Thoát"),
        ];
        let find = |id: isize| {
            DIALOG_LAYOUT
                .iter()
                .find(|c| c.id == id)
                .expect("thiếu nút")
        };
        for (id, label) in row {
            let text = find(id).text;
            if id == ID_BTN_MACROS {
                // UI-MERGE: nhãn nút đi qua hằng BTN_WORDS (strings.toml) — icon hiển thị
                // riêng theo OS (Linux/Swift có icon native), Windows không hardcode icon.
                assert_eq!(text, BTN_WORDS, "nút phải dùng hằng BTN_WORDS");
            } else {
                let first = text.chars().next().unwrap();
                assert!(!first.is_ascii(), "`{text}` thiếu biểu tượng đầu nhãn");
                assert!(
                    text.split_once("  ").is_some_and(|(_, rest)| rest == label),
                    "{text}"
                );
            }
            let hint = BUTTON_HINTS.iter().find(|(h, _)| *h == id).map(|(_, t)| *t);
            assert!(
                hint.is_some_and(|t| t.chars().count() > 15),
                "nút `{label}` thiếu gợi ý"
            );
        }
        assert_eq!(BUTTON_HINTS.len(), row.len());
        for c in &DIALOG_LAYOUT {
            assert!(!c.text.contains("TSF"), "còn nút/nhãn TSF: {}", c.text);
            assert_ne!(
                c.text.trim(),
                ug::BTN_CLOSE,
                "nhãn `Đóng` gây hiểu nhầm là tắt ứng dụng"
            );
            assert_ne!(c.text.trim(), "Kết thúc");
        }
        let hint = |id: isize| BUTTON_HINTS.iter().find(|(h, _)| *h == id).unwrap().1;
        assert!(hint(ID_BTN_CLOSE).contains("VẪN CHẠY"));
        assert!(hint(ID_BTN_EXIT).contains("Tắt hẳn"));
        // Không nút nào chồng lên nút khác và không tràn bề rộng thiết kế.
        let mut rects: Vec<_> = row.iter().map(|(id, _)| find(*id).rect).collect();
        rects.sort();
        for pair in rects.windows(2) {
            assert!(
                pair[0].0 + pair[0].2 <= pair[1].0,
                "nút chồng nhau: {pair:?}"
            );
        }
        let last = rects.last().unwrap();
        assert!(last.0 + last.2 <= CLIENT_DESIGN_WIDTH);
        // E65/E72: nút "Cài & bật TSF" và "Chẩn đoán & xuất log" nằm trong panel Hướng dẫn.
        assert!(help_text().contains(ug::BTN_SETUP_WIN));
        assert!(help_text().contains(ug::BTN_DIAG));
        let src = include_str!("settings_dialog.rs");
        assert!(src.contains("nButtonID: HELP_BTN_SETUP_TSF"));
        assert!(src.contains("nButtonID: HELP_BTN_DIAG"));
        assert!(src.contains("ui_strings_generated::BTN_SETUP_WIN"));
        assert!(src.contains("ui_strings_generated::TIP_DIAG"));
    }

    /// E65: `read_log_tail` chỉ đọc đuôi của lần chạy mới nhất trong `register.log`.
    #[test]
    fn register_log_tail_reads_last_lines() {
        let dir = std::env::temp_dir().join(format!("textvn-reglog-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let log = dir.join("register.log");
        let content = (1..=20)
            .map(|i| format!("line-{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(&log, content).unwrap();
        let tail = read_log_tail(&log, 5).expect("phải đọc được log");
        assert_eq!(tail.lines().count(), 5, "chỉ lấy 5 dòng cuối");
        assert!(tail.contains("line-20"), "dòng mới nhất phải có");
        assert!(!tail.contains("line-14"), "dòng cũ hơn ngoài cửa sổ bị cắt");

        std::fs::write(
            &log,
            "[pid=1] === TextVN register (HKCU) ===\n[pid=1] Registry create → FAIL 0x00000005\n[pid=2] === TextVN register (HKCU) ===\n[pid=2] COM server HKCU → OK\n[pid=2] FAIL: hậu kiểm đăng ký TSF không đạt\n",
        )
        .unwrap();
        let latest = read_log_tail(&log, 12).unwrap();
        assert!(
            !latest.contains("0x00000005"),
            "không trộn lỗi của lần trước"
        );
        assert!(latest.contains(crate::ui_strings_generated::TSF_POST_CHECK_FAILED_WIN));

        std::fs::write(&log, "  \n\n").unwrap();
        assert!(read_log_tail(&log, 5).is_none(), "log rỗng → None");
        assert!(read_log_tail(&dir.join("missing.log"), 5).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E65: gợi ý trong hộp thoại `[Cài & bật TSF]` phải khớp nguyên nhân THẬT từ `register.log`,
    /// bao gồm chuỗi log mới (`RegisterProfile qua API TSF` / `InstallLayoutOrTip`) trên Win11 Enterprise 23H2.
    #[test]
    fn advice_matches_real_cause() {
        assert!(advice_for_failure(3, "").contains("Administrator"));
        assert!(advice_for_failure(
            1,
            "FAIL: Windows không thêm được TextVN vào danh sách bàn phím (InstallLayoutOrTip)"
        )
        .contains("Program Files"));
        assert!(advice_for_failure(
            1,
            "  Registry create HKCU\\Software\\Classes\\CLSID\\{6F2B…} → \
             FAIL 0x00000005 (ERROR_ACCESS_DENIED)"
        )
        .contains("Classes\\CLSID"));
        assert!(advice_for_failure(
            1,
            "  Registry create Software\\Classes\\CLSID\\{…} → FAIL 0x00000005"
        )
        .contains("Classes\\CLSID"));
        assert!(
            advice_for_failure(1, "Không tìm thấy textvn-tsf.dll (hoặc textvn_win_tsf.dll)")
                .contains("textvn-tsf.dll")
        );
        let tsf_log_new = "COM server HKCU → OK\nRegisterProfile qua API TSF → 0x80070005 (fallback per-user sẽ ghi)\nFAIL: hậu kiểm đăng ký TSF không đạt";
        assert!(advice_for_failure(1, tsf_log_new).contains("không phải lỗi quyền ghi HKCU"));
        let tsf_log_old = "COM server HKCU → OK\nĐăng ký qua API TSF → 0x80004005 (cần quyền admin cho HKLM)\nFAIL: hậu kiểm đăng ký TSF không đạt";
        assert!(advice_for_failure(1, tsf_log_old).contains("không phải lỗi quyền ghi HKCU"));
        assert!(advice_for_failure(1, "lỗi lạ").contains("register.log"));
    }

    /// E184 P/N/B: log có dòng E184 → giải thích chế độ hook/UAC; log khác / không đọc được
    /// log → lời khuyên chung; dòng E184 của CLI thật phải khớp được.
    #[test]
    fn e184_activation_failure_text_matches_cli_log() {
        use crate::ui_strings_generated as ug;
        let cli_line = textvn_cli_e184_line();
        let log = format!("=== TextVN register (HKCU) ===\n{cli_line}\n  WOW64 mirror → OK");
        assert_eq!(activation_failure_text(Some(&log)), ug::TSF_NEEDS_ADMIN_WIN);
        assert!(ug::TSF_NEEDS_ADMIN_WIN.contains("hook bàn phím"));
        assert!(is_e184_run(Some(&log)));
        assert!(!is_e184_run(None));
        assert_eq!(
            activation_failure_text(Some("  WARN: chưa kích hoạt được cho phiên này")),
            ug::TSF_ACTIVATE_FAILED_WIN
        );
        assert_eq!(activation_failure_text(None), ug::TSF_ACTIVATE_FAILED_WIN);
    }

    /// Bản sao dòng log E184 của `cli/src/register.rs` (`NEEDS_MACHINE_REGISTRATION_MSG`) — đọc thẳng nguồn
    /// để đổi chữ bên CLI mà quên khay thì test đỏ.
    fn textvn_cli_e184_line() -> String {
        let src = include_str!("../../cli/src/register.rs");
        let start = src
            .find("pub const NEEDS_MACHINE_REGISTRATION_MSG: &str = \"")
            .expect("CLI còn hằng NEEDS_MACHINE_REGISTRATION_MSG");
        let rest = &src[start..];
        let open = rest.find('"').unwrap() + 1;
        let close = rest[open..].find('"').unwrap();
        rest[open..open + close].to_string()
    }

    /// U-9b-A: thông báo "Cài & bật TSF" lấy từ `strings.toml`. Dương: chỗ giữ `{path}`/`{dir}`/`{err}`/`{code}` được thay;
    /// âm: không còn `{` thừa sau khi thay và không còn CR trong danh mục (MessageBox tự hiểu LF); biên: tham số rỗng.
    #[test]
    fn u9b_a_thong_bao_tsf_tu_danh_muc() {
        use crate::ui_strings_generated as ug;
        let m = ug::ui_fmt(
            ug::TSF_CLI_MISSING_WIN,
            &[("path", r"C:\TextVN\textvn-cli.exe")],
        );
        assert!(
            m.contains(r"(C:\TextVN\textvn-cli.exe)") && !m.contains('{'),
            "{m}"
        );
        let m = ug::ui_fmt(ug::TSF_DLL_MISSING_WIN, &[("dir", "")]);
        assert!(
            m.contains("()") && !m.contains('{'),
            "tham số rỗng vẫn thay: {m}"
        );
        let m = ug::ui_fmt(ug::TSF_CLI_RUN_FAILED_WIN, &[("err", "access denied")]);
        assert!(
            m.starts_with("Không chạy được textvn-cli.exe: access denied"),
            "{m}"
        );
        let m = ug::ui_fmt(ug::TSF_REGISTER_FAILED_WIN, &[("code", "-1")]);
        assert!(m.contains("exit code -1") && !m.contains('{'), "{m}");
        for s in [
            ug::TSF_OK_BODY_WIN,
            ug::TSF_ACTIVATE_FAILED_WIN,
            ug::TSF_STORE_REFUSED_WIN,
            ug::TSF_ADVICE_DENIED_WIN,
            ug::TSF_ADVICE_DEFAULT_WIN,
        ] {
            assert!(!s.contains('\r') && !s.is_empty(), "{s}");
        }
        // Gợi ý "bị từ chối ghi" giữ đủ một dấu gạch chéo ngược giữa các khoá registry.
        assert!(ug::TSF_ADVICE_DENIED_WIN.contains(r"HKCU\Software\Classes\CLSID"));
    }

    #[test]
    fn crlf_conversion_round_trips() {
        let lf = "vn = Việt Nam\ncty = Công ty\n";
        assert_eq!(to_crlf(lf).replace("\r\n", "\n"), lf);
    }
    /// UI-MERGE: hàng nút chính còn 6 nút (đã gộp "Gõ tắt..." + "Từ điển EN..." thành một),
    /// không còn ID 2022 cũ, hints khớp 6 nút.
    #[cfg(windows)]
    #[test]
    fn uimerge_button_row_merged_words_button() {
        let ids: Vec<isize> = DIALOG_LAYOUT.iter().map(|c| c.id).collect();
        assert_eq!(
            ids.len(),
            36,
            "37 control moi(main co them checkbox emoji inline) − 1 nut gop"
        );
        assert!(
            !ids.contains(&2022),
            "ID 2022 (Từ điển EN cũ) phải được giải phóng"
        );
        assert_eq!(BUTTON_HINTS.len(), 6);
        for b in [
            ID_BTN_HELP,
            ID_BTN_ABOUT,
            ID_BTN_MACROS,
            ID_BTN_DEFAULT,
            ID_BTN_CLOSE,
            ID_BTN_EXIT,
        ] {
            assert!(ids.contains(&b), "thiếu nút {b}");
        }
        let words = DIALOG_LAYOUT
            .iter()
            .find(|c| c.id == ID_BTN_MACROS)
            .unwrap();
        assert!(words.text.contains(BTN_WORDS));
    }
}

#[cfg(test)]
mod word_list_tests {
    use super::normalize_word_list;

    /// Lần 1/3: chuẩn hoá cơ bản — trim, bỏ comment/trống, lowercase.
    #[test]
    fn normalize_trims_lowercases_and_skips_comments() {
        assert_eq!(
            normalize_word_list("# ghi chú\r\n\r\n  Text  \r\nTEST\n\ndownload\n"),
            vec![
                "text".to_string(),
                "test".to_string(),
                "download".to_string()
            ]
        );
        // Text/Text trùng thật → chỉ giữ một
        assert_eq!(
            normalize_word_list("Text\r\nTEXT\ntext\n"),
            vec!["text".to_string()]
        );
    }

    /// Lần 1/3: khử trùng lặp giữ thứ tự + bỏ từ có ký tự lạ.
    #[test]
    fn normalize_dedupes_and_drops_invalid() {
        assert_eq!(
            normalize_word_list(
                "cow
Cow
ców
co w
cow2
"
            ),
            vec!["cow".to_string()]
        );
    }

    /// Lần 1/3: rỗng/không có gì hợp lệ → danh sách rỗng (lưu được, xoá sạch).
    #[test]
    fn normalize_empty_input_yields_empty_list() {
        assert!(normalize_word_list("").is_empty());
        assert!(normalize_word_list(
            "# chỉ có ghi chú

"
        )
        .is_empty());
    }
}

/// QA-106 (E148/E149): cổng chống tái diễn lỗi bố cục bản 0.2.105 — nút mất chữ `&`, hàng nút
/// lệch/lỗ hổng, ô "Gợi ý emoji khi gõ :" tràn khỏi khung, cửa sổ "Gõ tắt & Từ điển" trống.
#[cfg(test)]
mod qa106_layout_tests {
    use super::*;

    #[test]
    fn win_label_nhan_doi_dau_va() {
        // Dương: "&" hiện đúng trên Win32 (không thành gạch chân phím tắt).
        assert_eq!(
            win_label(crate::ui_strings_generated::BTN_WORDS),
            crate::ui_strings_generated::BTN_WORDS.replace('&', "&&")
        );
        assert!(win_label(crate::ui_strings_generated::BTN_WORDS).contains("&&"));
        assert_eq!(
            win_label(crate::ui_strings_generated::NAME_MATH_SCIENCE),
            "Math && Science"
        );
        // Âm: không có "&" ⇒ giữ nguyên.
        assert_eq!(
            win_label(crate::ui_strings_generated::BTN_HELP),
            crate::ui_strings_generated::BTN_HELP
        );
        // Biên: chuỗi rỗng, "&" cuối chuỗi, nhiều "&".
        assert_eq!(win_label(""), "");
        assert_eq!(win_label("a&"), "a&&");
        assert_eq!(win_label("&&"), "&&&&");
    }

    /// Hàng nút: lấp kín [left, right], khoảng cách đều, mỗi nút ≥ chữ + đệm, phần dư chia đều.
    #[test]
    fn button_row_deu_va_khong_cat_chu() {
        let text = [70, 64, 120, 66, 82, 46];
        let (left, right, gap, pad) = (10, 640, 5, 11);
        let row = button_row_layout(&text, left, right, gap, pad);
        assert_eq!(row.len(), 6);
        assert_eq!(row[0].0, left);
        let last = row.last().unwrap();
        assert_eq!(
            last.0 + last.1,
            right,
            "hàng nút phải chạm mép phải (không lỗ hổng)"
        );
        for (i, pair) in row.windows(2).enumerate() {
            assert_eq!(
                pair[0].0 + pair[0].1 + gap,
                pair[1].0,
                "khoảng cách {i} không đều"
            );
        }
        for ((_, w), t) in row.iter().zip(text) {
            assert!(*w >= t + 2 * pad, "nút bị cắt chữ: {row:?}");
        }
        // Đều nhất có thể: nút được nới (rộng hơn phần chữ cần) đều CÙNG bề rộng W (±1 px lẻ);
        // nút không nới chỉ vì chữ của nó cần hơn W (đúng bằng phần cần).
        let stretched: Vec<i32> = row
            .iter()
            .zip(text)
            .filter(|((_, w), t)| *w > t + 2 * pad)
            .map(|((_, w), _)| *w)
            .collect();
        assert!(!stretched.is_empty());
        let (mn, mx) = (
            stretched.iter().min().unwrap(),
            stretched.iter().max().unwrap(),
        );
        assert!(mx - mn <= 1, "các nút được nới phải bằng nhau: {row:?}");
        for ((_, w), t) in row.iter().zip(text) {
            if *w == t + 2 * pad {
                assert!(*w >= mn - 1, "nút giữ đúng phần cần phải ≥ W: {row:?}");
            }
        }
        // Đủ chỗ cho tất cả ⇒ cả 6 nút bằng nhau.
        let roomy = button_row_layout(&[40, 40, 60, 40, 50, 30], 0, 1000, 10, 10);
        let ws: Vec<i32> = roomy.iter().map(|(_, w)| *w).collect();
        assert!(
            ws.iter().max().unwrap() - ws.iter().min().unwrap() <= 1,
            "{ws:?}"
        );
    }

    /// Biên: chữ quá dài so với hàng ⇒ thu theo tỉ lệ, vẫn nằm trọn trong hàng; hàng rỗng.
    #[test]
    fn button_row_bien_tran_va_rong() {
        let row = button_row_layout(&[400, 400, 400], 0, 600, 10, 10);
        let last = row.last().unwrap();
        assert_eq!(last.0 + last.1, 600);
        assert!(row.iter().all(|(_, w)| *w > 0));
        assert!(button_row_layout(&[], 0, 600, 10, 10).is_empty());
        let one = button_row_layout(&[50], 0, 600, 10, 10);
        assert_eq!(one, vec![(0, 600)]);
    }

    #[cfg(windows)]
    fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
        a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
    }

    /// Cửa sổ "Gõ tắt & Từ điển": nội dung tab nằm TRONG khung tab (dưới dải tiêu đề tab),
    /// Lưu/Hủy dưới khung, mọi control trong cửa sổ, không chồng nhau.
    #[cfg(windows)]
    #[test]
    fn wordstabs_hinh_hoc_trong_khung() {
        let tab = wordstabs_design_rect(WORDSTABS_ID_TAB);
        let inside = [
            WORDSTABS_ID_HINT,
            WORDSTABS_ID_EDIT,
            WORDSTABS_ID_RAD_TAB,
            WORDSTABS_ID_RAD_SPACE,
        ];
        for id in inside {
            let r = wordstabs_design_rect(id);
            assert!(r.2 > 0 && r.3 > 0, "control {id} không có kích thước");
            assert!(
                r.0 >= tab.0 + 8 && r.0 + r.2 <= tab.0 + tab.2 - 8,
                "{id} tràn ngang khung tab"
            );
            assert!(r.1 >= tab.1 + 40, "{id} đè dải tiêu đề tab");
            assert!(r.1 + r.3 <= tab.1 + tab.3 - 4, "{id} tràn đáy khung tab");
        }
        for id in [WORDSTABS_ID_SAVE, WORDSTABS_ID_CANCEL] {
            let r = wordstabs_design_rect(id);
            assert!(r.1 >= tab.1 + tab.3, "{id} phải nằm dưới khung tab");
        }
        for id in WORDSTABS_IDS {
            let r = wordstabs_design_rect(id);
            assert!(r.0 + r.2 <= WORDSTABS_DESIGN_WIDTH && r.1 + r.3 <= WORDSTABS_DESIGN_HEIGHT);
        }
        let others: Vec<_> = WORDSTABS_IDS[1..]
            .iter()
            .map(|id| wordstabs_design_rect(*id))
            .collect();
        for (i, a) in others.iter().enumerate() {
            for b in &others[i + 1..] {
                assert!(!overlap(*a, *b), "chồng nhau: {a:?} {b:?}");
            }
        }
        // Gợi ý đủ cao cho 2 dòng (chữ dài không bị cắt).
        assert!(wordstabs_design_rect(WORDSTABS_ID_HINT).3 >= 50);
    }

    /// E149: control con PHẢI có WS_VISIBLE + font — mọi control đi qua `create_control_ex`
    /// (đặt `WS_VISIBLE`); cửa sổ 2 tab không tự gọi `CreateWindowExW` và có gắn font.
    #[cfg(windows)]
    #[test]
    fn wordstabs_control_hien_va_co_font() {
        let src = include_str!("settings_dialog.rs");
        let start = src.find("fn wordstabs_create_controls").unwrap();
        let body = &src[start..];
        let body = &body[..body.find("\nfn ").unwrap_or(body.len())];
        assert!(
            !body.contains("CreateWindowExW"),
            "phải tạo qua create_control (WS_VISIBLE)"
        );
        assert!(body.contains("set_font("), "control phải có font GUI");
        assert!(
            body.contains("InitCommonControlsEx"),
            "phải đăng ký lớp tab"
        );
        let prod = &src[..src.find("mod qa106_layout_tests").unwrap()];
        assert_eq!(
            prod.matches("| WS_CHILD.0").count(),
            1,
            "chỉ một chỗ tạo control con"
        );
        // Chỉ soát mã sản phẩm (review QA-106 #5: `src` chứa cả chính chuỗi trong test ⇒ luôn qua).
        assert!(prod.contains("WINDOW_STYLE(style | WS_CHILD.0 | WS_VISIBLE.0)"));
        // E148 (review QA-106 #4): nhãn STATIC cập nhật lúc chạy cũng phải qua `win_label`.
        assert!(prod.contains("win_label(&wordstabs_hint("));
        assert!(prod.contains("win_label(&style_stats_text("));
        let i = prod
            .find("ASSIST_MODE_HINTS[mode_idx")
            .expect("set_assist_hint");
        assert!(
            prod[i.saturating_sub(40)..i].contains("win_label("),
            "gợi ý chế độ Trợ lý phải qua win_label"
        );
    }

    #[cfg(windows)]
    fn is_group(c: &Ctl) -> bool {
        c.class == "BUTTON" && (c.style & 0xF) == BS_GROUPBOX
    }

    /// E148/E150-class: mọi control nằm trọn trong MỘT khung nhóm (dưới tiêu đề khung), hoặc ở
    /// hàng nút dưới cùng; không control nào chồng control khác; mọi thứ nằm trong vùng client.
    #[cfg(windows)]
    #[test]
    fn bang_dieu_khien_moi_control_trong_khung_khong_chong() {
        let groups: Vec<&Ctl> = DIALOG_LAYOUT.iter().filter(|c| is_group(c)).collect();
        assert_eq!(groups.len(), 4);
        let eff = |c: &Ctl| {
            let (x, y, w, h) = c.rect;
            // COMBOBOX: h = chiều cao danh sách thả xuống; ô hiển thị ~30.
            (x, y, w, if c.class == "COMBOBOX" { 30 } else { h })
        };
        let last_group_bottom = groups.iter().map(|g| g.rect.1 + g.rect.3).max().unwrap();
        let items: Vec<&Ctl> = DIALOG_LAYOUT.iter().filter(|c| !is_group(c)).collect();
        for c in &items {
            let r = eff(c);
            assert!(
                r.0 >= 0 && r.0 + r.2 <= CLIENT_DESIGN_WIDTH && r.1 + r.3 <= CLIENT_DESIGN_HEIGHT,
                "`{}` tràn vùng client",
                c.text
            );
            if BUTTON_ROW_IDS.contains(&c.id) {
                assert!(r.1 >= last_group_bottom, "nút `{}` đè khung nhóm", c.text);
                continue;
            }
            let owner = groups.iter().find(|g| {
                let (gx, gy, gw, gh) = g.rect;
                r.0 >= gx + 8
                    && r.0 + r.2 <= gx + gw - 8
                    && r.1 >= gy + 20
                    && r.1 + r.3 <= gy + gh - 2
            });
            assert!(
                owner.is_some(),
                "`{}` {:?} không nằm trọn trong khung nhóm nào",
                c.text,
                r
            );
        }
        for (i, a) in items.iter().enumerate() {
            for b in &items[i + 1..] {
                assert!(
                    !overlap(eff(a), eff(b)),
                    "chồng nhau: `{}` {:?} và `{}` {:?}",
                    a.text,
                    eff(a),
                    b.text,
                    eff(b)
                );
            }
        }
        // Ô "Gợi ý emoji khi gõ :" (lỗi 0.2.105) nằm trong khung "Tùy chọn gõ".
        let emoji = DIALOG_LAYOUT
            .iter()
            .find(|c| c.id == ID_CHK_EMOJI_INLINE)
            .unwrap();
        let typing = groups
            .iter()
            .find(|g| g.text == crate::ui_strings_generated::GRP_TYPING)
            .unwrap();
        assert!(emoji.rect.1 + emoji.rect.3 <= typing.rect.1 + typing.rect.3 - 2);
    }

    /// Hàng nút: đủ 6 nút cùng hàng, cùng cao; nút "Gõ tắt & Từ điển" có biểu tượng như 5 nút kia.
    #[cfg(windows)]
    #[test]
    fn hang_nut_cung_hang_va_co_bieu_tuong() {
        let row: Vec<&Ctl> = BUTTON_ROW_IDS
            .iter()
            .map(|id| DIALOG_LAYOUT.iter().find(|c| c.id == *id).unwrap())
            .collect();
        assert!(row
            .windows(2)
            .all(|p| p[0].rect.1 == p[1].rect.1 && p[0].rect.3 == p[1].rect.3));
        for c in row {
            let t = display_text(c);
            assert!(
                !t.chars().next().unwrap().is_ascii(),
                "`{t}` thiếu biểu tượng"
            );
            assert!(t.contains("  "), "`{t}`: biểu tượng + 2 khoảng trắng + chữ");
        }
        assert!(display_text(
            DIALOG_LAYOUT
                .iter()
                .find(|c| c.id == ID_BTN_MACROS)
                .unwrap()
        )
        .ends_with(BTN_WORDS));
    }
}
