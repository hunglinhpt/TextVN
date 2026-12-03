// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng chọn Emoji nhẹ trên TextVN Tray (P12) — dùng khi mở từ menu khay hệ thống
//! hoặc từ Windows Hook (`Ctrl+Alt+E` ở terminal/MobaXterm/PuTTY).
//!
//! - Render emoji màu thật bằng Direct2D + DirectWrite (`Segoe UI Emoji` +
//!   `D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT`), tự động fallback GDI nếu không có D2D.
//! - Bo góc chuẩn Windows 11 qua DWM (`DWMWCP_ROUND`).
//! - `WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` + `WM_MOUSEACTIVATE => MA_NOACTIVATE`:
//!   KHÔNG bao giờ cướp focus của cửa sổ đang gõ — khi người dùng click chọn emoji,
//!   `SendInput(KEYEVENTF_UNICODE)` bơm cặp UTF-16 surrogate-safe thẳng vào ô gõ đó
//!   kèm `dwExtraInfo = INJECT_TAG` để `textvn-hook` không nuốt ngược (E48).
//! - G8: không ghi log nội dung tìm kiếm hay emoji người dùng chọn; MRU chỉ lưu trong RAM.

// SF-7 (G22): máy trạng thái bộ chọn (nhóm, cuộn, chọn, MRU) là bản dùng chung của
// `textvn-session`; tray chỉ vẽ + hit-test chuột + bơm glyph.
use textvn_core::post::emoji_catalog::EmojiMru;
use textvn_session::emoji::{EmojiPicker, PickerLayout};

use crate::ui_strings_generated as ui;

/// Tab nhóm: `(id nhóm, biểu tượng)` — biểu tượng sinh từ `data/ui/strings.toml`
/// (`emoji_category_icons`, SF-9) nên giống hệt Linux/macOS; id = chỉ số (0 = Gần đây/MRU).
pub const CATEGORY_TABS: [(u8, &str); ui::EMOJI_CATEGORY_ICONS.len()] = {
    let mut tabs = [(0u8, ""); ui::EMOJI_CATEGORY_ICONS.len()];
    let mut i = 0;
    while i < tabs.len() {
        tabs[i] = (i as u8, ui::EMOJI_CATEGORY_ICONS[i]);
        i += 1;
    }
    tabs
};
// Nguồn chữ phải đủ đúng số nhóm của bộ chọn dùng chung (thêm/bớt nhóm ⇒ lỗi biên dịch).
const _: () = assert!(CATEGORY_TABS.len() == textvn_session::emoji::CATEGORY_COUNT as usize);
const _: () = assert!(ui::EMOJI_CATEGORY_LABELS.len() == CATEGORY_TABS.len());

pub const PAD_X: i32 = 10;
pub const CELL_W: i32 = 39;
pub const CELL_H: i32 = 42;
pub const GRID_COLS: usize = PickerLayout::GRID.cols;
pub const GRID_VISIBLE_ROWS: usize = PickerLayout::GRID.visible_rows;
pub const POPUP_WIDTH: i32 = 332;
pub const POPUP_HEIGHT: i32 = 304;
/// EMOJI-6e: "Bảng Emoji đầy đủ" — lưới 10×7 + khung chi tiết bên phải + dòng cách dùng.
pub const BROWSER_COLS: usize = PickerLayout::BROWSER.cols;
pub const BROWSER_ROWS: usize = PickerLayout::BROWSER.visible_rows;
pub const BROWSER_WIDTH: i32 = 560;
pub const BROWSER_HEIGHT: i32 = 460;
/// Khung chi tiết bên phải (logic 96 DPI).
pub const DETAIL_X: i32 = PAD_X + BROWSER_COLS as i32 * CELL_W + 8;
pub const DETAIL_W: i32 = BROWSER_WIDTH - DETAIL_X - PAD_X;
pub const TABS_TOP: i32 = 8;
pub const TABS_HEIGHT: i32 = 34;
pub const GRID_TOP: i32 = TABS_TOP + TABS_HEIGHT + 4;
pub const FOOTER_HEIGHT: i32 = 28;

/// Mã đánh dấu `dwExtraInfo` khớp `textvn_win_hook::INJECT_TAG` ("TVNH").
pub const INJECT_TAG: usize = 0x5456_4E48;

/// Trạng thái bảng Emoji trên Tray — bọc [`EmojiPicker`] dùng chung (SF-7) + ô đang hover
/// (hover là chuyện vẽ của Win32, không phải nghiệp vụ).
#[derive(Debug, Default)]
pub struct TrayEmojiState {
    pub picker: EmojiPicker,
    /// Tray không có engine ⇒ MRU trong RAM (nguồn `EmojiSource` của bộ chọn).
    pub mru: EmojiMru,
    pub hovered: Option<usize>,
    /// EMOJI-6e: true = "Bảng Emoji đầy đủ" (BROWSER), false = bảng nhẹ GRID (Ctrl+Alt+E).
    pub browser: bool,
}

impl TrayEmojiState {
    pub fn is_open(&self) -> bool {
        self.picker.is_open()
    }

    pub fn open(&mut self) {
        self.browser = false;
        self.picker = EmojiPicker::new(PickerLayout::GRID);
        self.picker.open(&self.mru);
        self.hovered = None;
    }

    /// EMOJI-6e: mở "Bảng Emoji đầy đủ" (lưới 10×7 toàn nhóm + khung chi tiết).
    pub fn open_browser(&mut self) {
        self.browser = true;
        self.picker = EmojiPicker::new(PickerLayout::BROWSER);
        self.picker.open(&self.mru);
        self.hovered = None;
    }

    /// Kích thước cửa sổ theo chế độ (logic 96 DPI).
    pub fn popup_size(&self) -> (i32, i32) {
        if self.browser {
            (BROWSER_WIDTH, BROWSER_HEIGHT)
        } else {
            (POPUP_WIDTH, POPUP_HEIGHT)
        }
    }

    pub fn grid_geometry_pub(&self) -> (usize, usize, i32, i32) {
        self.grid_geometry()
    }

    fn grid_geometry(&self) -> (usize, usize, i32, i32) {
        if self.browser {
            (BROWSER_COLS, BROWSER_ROWS, BROWSER_WIDTH, BROWSER_HEIGHT)
        } else {
            (GRID_COLS, GRID_VISIBLE_ROWS, POPUP_WIDTH, POPUP_HEIGHT)
        }
    }

    pub fn close(&mut self) {
        self.picker.close();
        self.hovered = None;
    }

    pub fn switch_category(&mut self, cat: u8) {
        self.picker.switch_category(&self.mru, cat);
        self.hovered = None;
    }

    pub fn record_pick(&mut self, idx: usize) -> Option<&'static str> {
        self.hovered = None;
        self.picker.pick(&mut self.mru, idx)
    }

    pub fn scroll_by(&mut self, delta: i32) {
        self.picker.scroll_by(i64::from(delta));
    }

    /// Hit-test tọa độ client logic 96 DPI: `Some(Ok(cell_idx))`, `Some(Err(tab_idx))`, hoặc `None`.
    pub fn hit_test(&self, x: i32, y: i32) -> Option<Result<usize, usize>> {
        let (cols, rows, width, _) = self.grid_geometry();
        if (TABS_TOP..TABS_TOP + TABS_HEIGHT).contains(&y) && (PAD_X..width - PAD_X).contains(&x) {
            let tab_w = (width - 2 * PAD_X) / CATEGORY_TABS.len() as i32;
            if tab_w > 0 {
                let idx = ((x - PAD_X) / tab_w) as usize;
                if idx < CATEGORY_TABS.len() {
                    return Some(Err(idx));
                }
            }
        }
        let grid_bottom = GRID_TOP + rows as i32 * CELL_H;
        if (GRID_TOP..grid_bottom).contains(&y)
            && (PAD_X..PAD_X + cols as i32 * CELL_W).contains(&x)
        {
            let col = ((x - PAD_X) / CELL_W) as usize;
            let row = ((y - GRID_TOP) / CELL_H) as usize;
            let idx = (self.picker.scroll_row() + row) * cols + col;
            if idx < self.picker.items().len() {
                return Some(Ok(idx));
            }
        }
        None
    }

    /// EMOJI-6e: vùng nút "[Tài liệu đầy đủ]" ở footer của Bảng Emoji đầy đủ (chỉ mode browser).
    pub fn hit_doc_button(&self, x: i32, y: i32) -> bool {
        if !self.browser {
            return false;
        }
        let fy = BROWSER_HEIGHT - FOOTER_HEIGHT;
        (fy..BROWSER_HEIGHT).contains(&y)
            && (BROWSER_WIDTH - PAD_X - 150..BROWSER_WIDTH - PAD_X).contains(&x)
    }
}

/// Mã hoá chuỗi emoji sang UTF-16 (giữ nguyên cặp surrogate cho emoji ngoài BMP).
pub fn encode_emoji_utf16(glyph: &str) -> Vec<u16> {
    glyph.encode_utf16().collect()
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::cell::RefCell;

    use windows::core::{s, w, Interface, GUID, HRESULT, PCWSTR};
    use windows::Win32::Foundation::{
        COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
    };
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F,
    };
    use windows::Win32::Graphics::Direct2D::{
        ID2D1DCRenderTarget, ID2D1Factory, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
        D2D1_FACTORY_OPTIONS, D2D1_FACTORY_TYPE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
        D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
        D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE, DWRITE_FACTORY_TYPE_SHARED,
        DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
        DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    };
    use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
        GetMonitorInfoW, InvalidateRect, MonitorFromPoint, SelectObject, SetBkMode, SetTextColor,
        CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DEFAULT_QUALITY, DT_CENTER,
        DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_NORMAL, HDC,
        MONITORINFO, MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::{
        GetModuleHandleW, GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VIRTUAL_KEY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, GetCursorPos, RegisterClassExW, SetWindowPos, ShowWindow,
        CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST, MA_NOACTIVATE, SWP_NOACTIVATE, SW_HIDE,
        SW_SHOWNOACTIVATE, SW_SHOWNORMAL, WM_ERASEBKGND, WM_GETOBJECT, WM_LBUTTONDOWN,
        WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_RBUTTONDOWN, WNDCLASSEXW,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const CLASS_NAME: PCWSTR = w!("TextVNTrayEmojiPopup");

    /// E66: nạp động `GetDpiForWindow` (Win10 1607+) — Win10 1507/LTSB 2015 rơi về 96 DPI.
    fn window_dpi_safe(hwnd: HWND) -> i32 {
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
        f.map_or(96, |call| unsafe { call(hwnd) }).max(96) as i32
    }

    /// E66: nạp lười `d2d1.dll` từ System32 chỉ khi mở Emoji Popup.
    fn lazy_d2d1_create_factory() -> Option<ID2D1Factory> {
        type FnType = unsafe extern "system" fn(
            D2D1_FACTORY_TYPE,
            *const GUID,
            *const D2D1_FACTORY_OPTIONS,
            *mut *mut core::ffi::c_void,
        ) -> HRESULT;
        static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
        let f = (*FN.get_or_init(|| unsafe {
            let h = LoadLibraryExW(w!("d2d1.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let p = GetProcAddress(h, s!("D2D1CreateFactory"))?;
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                FnType,
            >(p))
        }))?;
        let mut raw: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = unsafe {
            f(
                D2D1_FACTORY_TYPE_SINGLE_THREADED,
                &ID2D1Factory::IID,
                std::ptr::null(),
                &mut raw,
            )
        };
        if hr.is_ok() && !raw.is_null() {
            Some(unsafe { ID2D1Factory::from_raw(raw) })
        } else {
            None
        }
    }

    /// E66: nạp lười `dwrite.dll` từ System32 chỉ khi mở Emoji Popup.
    fn lazy_dwrite_create_factory() -> Option<IDWriteFactory> {
        type FnType = unsafe extern "system" fn(
            DWRITE_FACTORY_TYPE,
            *const GUID,
            *mut *mut core::ffi::c_void,
        ) -> HRESULT;
        static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
        let f = (*FN.get_or_init(|| unsafe {
            let h = LoadLibraryExW(w!("dwrite.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let p = GetProcAddress(h, s!("DWriteCreateFactory"))?;
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                FnType,
            >(p))
        }))?;
        let mut raw: *mut core::ffi::c_void = std::ptr::null_mut();
        let hr = unsafe { f(DWRITE_FACTORY_TYPE_SHARED, &IDWriteFactory::IID, &mut raw) };
        if hr.is_ok() && !raw.is_null() {
            Some(unsafe { IDWriteFactory::from_raw(raw) })
        } else {
            None
        }
    }

    /// E66: bo góc Win11 qua `dwmapi.dll` nạp lười (Win10 bỏ qua êm).
    fn lazy_dwm_round_corners(hwnd: HWND) {
        type FnType =
            unsafe extern "system" fn(HWND, u32, *const core::ffi::c_void, u32) -> HRESULT;
        static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
        let Some(f) = *FN.get_or_init(|| unsafe {
            let h = LoadLibraryExW(w!("dwmapi.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let p = GetProcAddress(h, s!("DwmSetWindowAttribute"))?;
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                FnType,
            >(p))
        }) else {
            return;
        };
        let pref = DWMWCP_ROUND;
        let _ = unsafe {
            f(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE.0 as u32,
                (&pref as *const _) as *const core::ffi::c_void,
                std::mem::size_of_val(&pref) as u32,
            )
        };
    }

    struct D2d {
        rt: ID2D1DCRenderTarget,
        emoji_fmt: IDWriteTextFormat,
        tab_fmt: IDWriteTextFormat,
        small_fmt: IDWriteTextFormat,
    }

    impl D2d {
        fn new() -> Option<Self> {
            unsafe {
                let d2d = lazy_d2d1_create_factory()?;
                let props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    usage: D2D1_RENDER_TARGET_USAGE_NONE,
                    minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
                };
                let rt = d2d.CreateDCRenderTarget(&props).ok()?;
                let dw = lazy_dwrite_create_factory()?;
                let emoji_fmt = dw
                    .CreateTextFormat(
                        w!("Segoe UI Emoji"),
                        None,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        22.0,
                        w!(""),
                    )
                    .ok()?;
                let _ = emoji_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                let _ = emoji_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

                let tab_fmt = dw
                    .CreateTextFormat(
                        w!("Segoe UI Emoji"),
                        None,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        15.0,
                        w!(""),
                    )
                    .ok()?;
                let _ = tab_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                let _ = tab_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

                let small_fmt = dw
                    .CreateTextFormat(
                        w!("Segoe UI"),
                        None,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        11.5,
                        w!(""),
                    )
                    .ok()?;
                let _ = small_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                let _ = small_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

                Some(Self {
                    rt,
                    emoji_fmt,
                    tab_fmt,
                    small_fmt,
                })
            }
        }
    }

    struct PopupSlot {
        hwnd: HWND,
        state: TrayEmojiState,
        d2d: Option<D2d>,
    }

    thread_local! {
        static POPUP: RefCell<Option<PopupSlot>> = const { RefCell::new(None) };
    }

    /// Mở hoặc đóng bảng Emoji nổi trên thread giao diện của Tray (không cướp focus).
    pub fn toggle_tray_emoji_popup() {
        toggle_with(false)
    }

    /// EMOJI-6e: mở/đóng "Bảng Emoji đầy đủ" (BROWSER) từ menu khay.
    pub fn toggle_tray_emoji_popup_browser() {
        toggle_with(true)
    }

    fn toggle_with(browser: bool) {
        POPUP.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                if let Some(hwnd) = create_window() {
                    *slot = Some(PopupSlot {
                        hwnd,
                        state: TrayEmojiState::default(),
                        d2d: D2d::new(),
                    });
                } else {
                    return;
                }
            }
            let Some(p) = slot.as_mut() else { return };
            if p.state.is_open() {
                p.state.close();
                unsafe {
                    let _ = ShowWindow(p.hwnd, SW_HIDE);
                }
                return;
            }
            if browser {
                p.state.open_browser();
            } else {
                p.state.open();
            }
            let mut pt = POINT::default();
            unsafe {
                let _ = GetCursorPos(&mut pt);
            }
            let dpi = window_dpi_safe(p.hwnd);
            let (w_logic, h_logic) = p.state.popup_size();
            let w_px = (w_logic * dpi) / 96;
            let h_px = (h_logic * dpi) / 96;
            let (x, y) = clamp_near_point(pt.x, pt.y, w_px, h_px);
            unsafe {
                let _ = SetWindowPos(p.hwnd, Some(HWND_TOPMOST), x, y, w_px, h_px, SWP_NOACTIVATE);
                let _ = ShowWindow(p.hwnd, SW_SHOWNOACTIVATE);
                let _ = InvalidateRect(Some(p.hwnd), None, false);
            }
        });
    }

    fn clamp_near_point(px: i32, py: i32, w: i32, h: i32) -> (i32, i32) {
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = unsafe {
            let hmon = MonitorFromPoint(POINT { x: px, y: py }, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                mi.rcWork
            } else {
                RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1080,
                }
            }
        };
        let x = (px - w / 2).clamp(work.left + 8, (work.right - w - 8).max(work.left + 8));
        let y = if py - h - 12 >= work.top {
            py - h - 12
        } else {
            (py + 12).clamp(work.top + 8, (work.bottom - h - 8).max(work.top + 8))
        };
        (x, y)
    }

    fn create_window() -> Option<HWND> {
        unsafe {
            let hmod = GetModuleHandleW(None).ok()?;
            let hinst = HINSTANCE(hmod.0);
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinst,
                lpszClassName: CLASS_NAME,
                ..Default::default()
            };
            let _ = RegisterClassExW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS_NAME,
                w!("TextVN Emoji"),
                WS_POPUP,
                0,
                0,
                POPUP_WIDTH,
                POPUP_HEIGHT,
                None,
                None,
                Some(hinst),
                None,
            )
            .ok()?;
            lazy_dwm_round_corners(hwnd);
            Some(hwnd)
        }
    }

    fn inject_unicode_emoji(glyph: &str) {
        let units = encode_emoji_utf16(glyph);
        if units.is_empty() {
            return;
        }
        let mut inputs = Vec::with_capacity(units.len() * 2);
        for u in units {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: u,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: INJECT_TAG,
                    },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: u,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: INJECT_TAG,
                    },
                },
            });
        }
        unsafe {
            let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_GETOBJECT => LRESULT(0),
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_ERASEBKGND => LRESULT(1),
            WM_RBUTTONDOWN => {
                POPUP.with(|cell| {
                    if let Some(p) = cell.borrow_mut().as_mut() {
                        p.state.close();
                    }
                });
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                POPUP.with(|cell| {
                    if let Some(p) = cell.borrow().as_ref() {
                        paint(hwnd, hdc, p);
                    }
                });
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let dpi = window_dpi_safe(hwnd);
                let lx = ((lparam.0 as i16) as i32 * 96) / dpi;
                let ly = (((lparam.0 >> 16) as i16) as i32 * 96) / dpi;
                POPUP.with(|cell| {
                    if let Some(p) = cell.borrow_mut().as_mut() {
                        let next = match p.state.hit_test(lx, ly) {
                            Some(Ok(i)) => Some(i),
                            _ => None,
                        };
                        if p.state.hovered != next {
                            p.state.hovered = next;
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                });
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam.0 >> 16) as i16) as i32;
                let step = if delta > 0 { -2 } else { 2 };
                POPUP.with(|cell| {
                    if let Some(p) = cell.borrow_mut().as_mut() {
                        p.state.scroll_by(step);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                });
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let dpi = window_dpi_safe(hwnd);
                let lx = ((lparam.0 as i16) as i32 * 96) / dpi;
                let ly = (((lparam.0 >> 16) as i16) as i32 * 96) / dpi;
                let mut picked: Option<&'static str> = None;
                POPUP.with(|cell| {
                    if let Some(p) = cell.borrow_mut().as_mut() {
                        if p.state.hit_doc_button(lx, ly) {
                            // EMOJI-6e: mở tài liệu emoji đầy đủ (https, chuỗi sinh từ strings.toml).
                            open_url_https(ui::URL_EMOJI_GUIDE);
                            return;
                        }
                        match p.state.hit_test(lx, ly) {
                            Some(Err(tab_idx)) => {
                                p.state.switch_category(CATEGORY_TABS[tab_idx].0);
                                let _ = InvalidateRect(Some(hwnd), None, false);
                            }
                            Some(Ok(cell_idx)) => {
                                picked = p.state.record_pick(cell_idx);
                                let _ = ShowWindow(hwnd, SW_HIDE);
                            }
                            None => {}
                        }
                    }
                });
                if let Some(glyph) = picked {
                    inject_unicode_emoji(glyph);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a,
        }
    }

    unsafe fn paint(hwnd: HWND, hdc: HDC, p: &PopupSlot) {
        let dpi = window_dpi_safe(hwnd);
        let (w_logic, h_logic) = p.state.popup_size();
        let rc = RECT {
            left: 0,
            top: 0,
            right: (w_logic * dpi) / 96,
            bottom: (h_logic * dpi) / 96,
        };
        if let Some(d2d) = p.d2d.as_ref() {
            if paint_d2d(d2d, hdc, &rc, dpi as f32, &p.state).is_ok() {
                return;
            }
        }
        let bg = CreateSolidBrush(COLORREF(0x0026_201E));
        FillRect(hdc, &rc, bg);
        let _ = DeleteObject(bg.into());
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(0x00F6_F1EE));
        let font = CreateFontW(
            -(18 * dpi / 96),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            DEFAULT_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Segoe UI Emoji"),
        );
        let old = SelectObject(hdc, font.into());
        let (cols, rows, _, _) = p.state.grid_geometry_pub();
        let start = p.state.picker.scroll_row() * cols;
        for row in 0..rows {
            for col in 0..cols {
                let Some(it) = p.state.picker.items().get(start + row * cols + col) else {
                    break;
                };
                let mut cell = RECT {
                    left: ((PAD_X + col as i32 * CELL_W) * dpi) / 96,
                    top: ((GRID_TOP + row as i32 * CELL_H) * dpi) / 96,
                    right: ((PAD_X + (col as i32 + 1) * CELL_W) * dpi) / 96,
                    bottom: ((GRID_TOP + (row as i32 + 1) * CELL_H) * dpi) / 96,
                };
                let mut u16s = encode_emoji_utf16(it.glyph);
                let _ = DrawTextW(
                    hdc,
                    &mut u16s,
                    &mut cell,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
            }
        }
        let _ = SelectObject(hdc, old);
        let _ = DeleteObject(font.into());
        if p.state.browser {
            paint_detail_gdi(hdc, dpi, &p.state);
            paint_footer_browser_gdi(hdc, dpi);
        }
    }

    /// EMOJI-6e (GDI fallback): khung chi tiết mục đang hover/chọn của Bảng Emoji đầy đủ.
    unsafe fn paint_detail_gdi(hdc: HDC, dpi: i32, state: &TrayEmojiState) {
        let entry = state
            .hovered
            .and_then(|i| state.picker.items().get(i))
            .or_else(|| state.picker.items().get(state.picker.selected()));
        let Some(e) = entry else { return };
        let x0 = (DETAIL_X * dpi) / 96;
        let w = (DETAIL_W * dpi) / 96;
        let bg = CreateSolidBrush(COLORREF(0x003E_424E));
        let r = RECT {
            left: x0,
            top: (GRID_TOP * dpi) / 96,
            right: x0 + w,
            bottom: ((BROWSER_HEIGHT - FOOTER_HEIGHT) * dpi) / 96,
        };
        FillRect(hdc, &r, bg);
        let _ = DeleteObject(bg.into());
        let big = CreateFontW(
            -(34 * dpi / 96),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            DEFAULT_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Segoe UI Emoji"),
        );
        let old = SelectObject(hdc, big.into());
        let mut cell = RECT {
            left: x0,
            top: ((GRID_TOP + 6) * dpi) / 96,
            right: x0 + w,
            bottom: ((GRID_TOP + 52) * dpi) / 96,
        };
        let mut g = encode_emoji_utf16(e.glyph);
        let _ = DrawTextW(
            hdc,
            &mut g,
            &mut cell,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        let _ = SelectObject(hdc, old);
        let _ = DeleteObject(big.into());
        let small = CreateFontW(
            -(11 * dpi / 96),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            DEFAULT_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Segoe UI"),
        );
        let old = SelectObject(hdc, small.into());
        let vi = textvn_core::post::emoji_catalog::vi_display_keywords(e.vi);
        let lines = [format!(":{}:", e.shortcode), vi, e.en.to_string()];
        for (k, txt) in lines.iter().enumerate() {
            let mut u = encode_emoji_utf16(txt);
            let mut cell = RECT {
                left: x0 + (6 * dpi) / 96,
                top: ((GRID_TOP + 56 + k as i32 * 18) * dpi) / 96,
                right: x0 + w - (4 * dpi) / 96,
                bottom: ((GRID_TOP + 56 + (k as i32 + 1) * 18) * dpi) / 96,
            };
            let _ = DrawTextW(
                hdc,
                &mut u,
                &mut cell,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
        let _ = SelectObject(hdc, old);
        let _ = DeleteObject(small.into());
    }

    /// EMOJI-6e (GDI fallback): footer Bảng Emoji đầy đủ — dòng cách dùng + nút tài liệu.
    unsafe fn paint_footer_browser_gdi(hdc: HDC, dpi: i32) {
        let fy = ((BROWSER_HEIGHT - FOOTER_HEIGHT) * dpi) / 96;
        let line = CreateSolidBrush(COLORREF(0x003E_424E));
        let r = RECT {
            left: (PAD_X * dpi) / 96,
            top: fy,
            right: ((BROWSER_WIDTH - PAD_X) * dpi) / 96,
            bottom: fy + 1,
        };
        FillRect(hdc, &r, line);
        let _ = DeleteObject(line.into());
        let font = CreateFontW(
            -(11 * dpi / 96),
            0,
            0,
            0,
            FW_NORMAL.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            DEFAULT_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Segoe UI"),
        );
        let old = SelectObject(hdc, font.into());
        let mut u = encode_emoji_utf16(ui::EMOJI_BROWSER_USAGE);
        let mut cell = RECT {
            left: (PAD_X * dpi) / 96,
            top: fy + 2,
            right: ((BROWSER_WIDTH - PAD_X - 160) * dpi) / 96,
            bottom: ((BROWSER_HEIGHT - 2) * dpi) / 96,
        };
        let _ = DrawTextW(hdc, &mut u, &mut cell, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let mut d = encode_emoji_utf16("[Tài liệu đầy đủ]");
        let mut dbtn = RECT {
            left: ((BROWSER_WIDTH - PAD_X - 150) * dpi) / 96,
            top: fy + 2,
            right: ((BROWSER_WIDTH - PAD_X) * dpi) / 96,
            bottom: ((BROWSER_HEIGHT - 2) * dpi) / 96,
        };
        let _ = DrawTextW(
            hdc,
            &mut d,
            &mut dbtn,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
        );
        let _ = SelectObject(hdc, old);
        let _ = DeleteObject(font.into());
    }

    /// Chỉ mở URL `https://` bằng trình duyệt mặc định (không nhận chuỗi người dùng tự do).
    fn open_url_https(url: &str) {
        if !url.starts_with("https://") {
            return;
        }
        let target: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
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

    unsafe fn paint_d2d(
        d2d: &D2d,
        hdc: HDC,
        rc: &RECT,
        dpi: f32,
        state: &TrayEmojiState,
    ) -> windows::core::Result<()> {
        d2d.rt.BindDC(hdc, rc)?;
        d2d.rt.SetDpi(dpi, dpi);
        d2d.rt.BeginDraw();
        d2d.rt.Clear(Some(&rgba(30, 32, 38, 1.0)));
        let border = d2d.rt.CreateSolidColorBrush(&rgba(62, 66, 78, 1.0), None)?;
        let accent = d2d
            .rt
            .CreateSolidColorBrush(&rgba(56, 132, 244, 0.35), None)?;
        let line = d2d
            .rt
            .CreateSolidColorBrush(&rgba(88, 166, 255, 1.0), None)?;
        let hover = d2d
            .rt
            .CreateSolidColorBrush(&rgba(255, 255, 255, 0.10), None)?;
        let text = d2d
            .rt
            .CreateSolidColorBrush(&rgba(238, 241, 246, 1.0), None)?;
        let muted = d2d
            .rt
            .CreateSolidColorBrush(&rgba(154, 162, 178, 1.0), None)?;

        let (cols, rows, width, height) = state.grid_geometry_pub();
        d2d.rt.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: 0.5,
                    top: 0.5,
                    right: width as f32 - 0.5,
                    bottom: height as f32 - 0.5,
                },
                radiusX: 8.0,
                radiusY: 8.0,
            },
            &border,
            1.0,
            None,
        );

        let tab_w = (width - 2 * PAD_X) as f32 / CATEGORY_TABS.len() as f32;
        for (i, &(cat_id, icon)) in CATEGORY_TABS.iter().enumerate() {
            let x0 = PAD_X as f32 + i as f32 * tab_w;
            let tr = D2D_RECT_F {
                left: x0,
                top: TABS_TOP as f32,
                right: x0 + tab_w,
                bottom: (TABS_TOP + TABS_HEIGHT) as f32,
            };
            if state.picker.category() == cat_id {
                d2d.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: tr.left + 2.0,
                            top: tr.top + 2.0,
                            right: tr.right - 2.0,
                            bottom: tr.bottom - 4.0,
                        },
                        radiusX: 5.0,
                        radiusY: 5.0,
                    },
                    &accent,
                );
                d2d.rt.FillRectangle(
                    &D2D_RECT_F {
                        left: tr.left + 8.0,
                        top: tr.bottom - 3.0,
                        right: tr.right - 8.0,
                        bottom: tr.bottom - 1.0,
                    },
                    &line,
                );
            }
            let u16s = encode_emoji_utf16(icon);
            d2d.rt.DrawText(
                &u16s,
                &d2d.tab_fmt,
                &tr,
                &text,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }

        let start = state.picker.scroll_row() * cols;
        for row in 0..rows {
            for col in 0..cols {
                let idx = start + row * cols + col;
                let Some(it) = state.picker.items().get(idx) else {
                    break;
                };
                let cell = D2D_RECT_F {
                    left: (PAD_X + col as i32 * CELL_W) as f32 + 2.0,
                    top: (GRID_TOP + row as i32 * CELL_H) as f32 + 2.0,
                    right: (PAD_X + (col as i32 + 1) * CELL_W) as f32 - 2.0,
                    bottom: (GRID_TOP + (row as i32 + 1) * CELL_H) as f32 - 2.0,
                };
                if state.hovered == Some(idx) {
                    d2d.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: cell,
                            radiusX: 6.0,
                            radiusY: 6.0,
                        },
                        &hover,
                    );
                }
                let u16s = encode_emoji_utf16(it.glyph);
                d2d.rt.DrawText(
                    &u16s,
                    &d2d.emoji_fmt,
                    &cell,
                    &text,
                    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }

        let fy = (height - FOOTER_HEIGHT) as f32;
        d2d.rt.FillRectangle(
            &D2D_RECT_F {
                left: PAD_X as f32,
                top: fy,
                right: (width - PAD_X) as f32,
                bottom: fy + 1.0,
            },
            &border,
        );
        if state.browser {
            // Khung chi tiết mục đang hover/chọn (bên phải lưới).
            let dr = D2D_RECT_F {
                left: DETAIL_X as f32,
                top: GRID_TOP as f32,
                right: (DETAIL_X + DETAIL_W) as f32,
                bottom: (height - FOOTER_HEIGHT) as f32,
            };
            d2d.rt.FillRectangle(&dr, &border);
            if let Some(e) = state
                .hovered
                .and_then(|i| state.picker.items().get(i))
                .or_else(|| state.picker.items().get(state.picker.selected()))
            {
                let g16 = encode_emoji_utf16(e.glyph);
                d2d.rt.DrawText(
                    &g16,
                    &d2d.emoji_fmt,
                    &D2D_RECT_F {
                        left: dr.left,
                        top: dr.top + 6.0,
                        right: dr.right,
                        bottom: dr.top + 52.0,
                    },
                    &text,
                    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                let vi = textvn_core::post::emoji_catalog::vi_display_keywords(e.vi);
                let lines = [format!(":{}:", e.shortcode), vi, e.en.to_string()];
                for (k, t) in lines.iter().enumerate() {
                    let u = encode_emoji_utf16(t);
                    d2d.rt.DrawText(
                        &u,
                        &d2d.small_fmt,
                        &D2D_RECT_F {
                            left: dr.left + 6.0,
                            top: dr.top + 56.0 + k as f32 * 18.0,
                            right: dr.right - 4.0,
                            bottom: dr.top + 56.0 + (k as f32 + 1.0) * 18.0,
                        },
                        &muted,
                        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
            }
            let fu16 = encode_emoji_utf16(ui::EMOJI_BROWSER_USAGE);
            d2d.rt.DrawText(
                &fu16,
                &d2d.small_fmt,
                &D2D_RECT_F {
                    left: PAD_X as f32,
                    top: fy + 2.0,
                    right: (width - PAD_X - 160) as f32,
                    bottom: height as f32 - 2.0,
                },
                &muted,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            let doc16 = encode_emoji_utf16("[Tài liệu đầy đủ]");
            d2d.rt.DrawText(
                &doc16,
                &d2d.small_fmt,
                &D2D_RECT_F {
                    left: (width - PAD_X - 150) as f32,
                    top: fy + 2.0,
                    right: (width - PAD_X) as f32,
                    bottom: height as f32 - 2.0,
                },
                &line,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        } else {
            let footer = match state.hovered.and_then(|i| state.picker.items().get(i)) {
                Some(it) => format!(":{}:  ·  Click chèn · Chuột phải đóng", it.shortcode),
                None => "Bảng Emoji TextVN  ·  Click chèn · Chuột phải đóng".to_string(),
            };
            let fu16 = encode_emoji_utf16(&footer);
            d2d.rt.DrawText(
                &fu16,
                &d2d.small_fmt,
                &D2D_RECT_F {
                    left: PAD_X as f32,
                    top: fy + 2.0,
                    right: (width - PAD_X) as f32,
                    bottom: height as f32 - 2.0,
                },
                &muted,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        d2d.rt.EndDraw(None, None)
    }
}

#[cfg(windows)]
pub use win::{toggle_tray_emoji_popup, toggle_tray_emoji_popup_browser};

#[cfg(not(windows))]
pub fn toggle_tray_emoji_popup() {}

#[cfg(not(windows))]
pub fn toggle_tray_emoji_popup_browser() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_emoji_state_pick_and_surrogate_utf16() {
        let mut st = TrayEmojiState::default();
        st.open();
        assert!(st.is_open());
        assert!(!st.picker.items().is_empty());

        // Catalog mới (CLDR đầy đủ, ~1500 mục) không còn bảo đảm 🚀 nằm trong
        // `max_items` đầu của một nhóm — khẳng định bằng search theo shortcode.
        let hits = textvn_core::post::emoji_catalog::search_emojis(
            "rocket",
            0xFF,
            &textvn_core::post::emoji_catalog::EmojiMru::default(),
            10,
        );
        assert!(
            hits.iter().any(|e| e.glyph == "🚀"),
            "rocket searchable by shortcode"
        );

        let first = st.picker.items()[0].glyph;
        assert_eq!(st.record_pick(0), Some(first));
        assert!(!st.is_open());

        // 🚀 (U+1F680) là cặp surrogate 2 code unit UTF-16.
        assert_eq!(encode_emoji_utf16("🚀"), vec![0xD83D, 0xDE80]);

        st.open();
        assert!(!st.picker.items().is_empty());
        // Bố cục tray = lưới dùng chung của session (một nguồn số cột/hàng).
        assert_eq!((GRID_COLS, GRID_VISIBLE_ROWS), (8, 5));
    }

    #[test]
    fn e6e_browser_mode_geometry_va_hit_test() {
        let mut st = TrayEmojiState::default();
        st.open_browser();
        assert!(st.browser);
        assert_eq!(st.popup_size(), (BROWSER_WIDTH, BROWSER_HEIGHT));
        assert_eq!((BROWSER_COLS, BROWSER_ROWS), (10, 7));
        // Mở nhóm 1: toàn nhóm (không cắt 36).
        st.switch_category(1);
        let full = textvn_core::post::emoji_catalog::CATALOG
            .iter()
            .filter(|e| e.category == 1)
            .count();
        assert_eq!(st.picker.items().len(), full);
        // Hit-test: ô đầu tiên của lưới 10 cột.
        assert_eq!(st.hit_test(PAD_X + 2, GRID_TOP + 2), Some(Ok(0)));
        // Ô hàng 1 cột 0 = chỉ số 10.
        assert_eq!(st.hit_test(PAD_X + 2, GRID_TOP + CELL_H + 2), Some(Ok(10)));
        // Tab: toạ độ trong dải tab ⇒ Some(Err(idx)).
        assert!(matches!(st.hit_test(PAD_X + 2, TABS_TOP + 2), Some(Err(_))));
        // Nút tài liệu ở footer phải; ngoài footer ⇒ false.
        assert!(st.hit_doc_button(BROWSER_WIDTH - PAD_X - 10, BROWSER_HEIGHT - 4));
        assert!(!st.hit_doc_button(BROWSER_WIDTH - PAD_X - 10, 10));
        // Mode thường: không có nút tài liệu, kích thước cũ.
        st.open();
        assert!(!st.browser);
        assert_eq!(st.popup_size(), (POPUP_WIDTH, POPUP_HEIGHT));
        assert!(!st.hit_doc_button(BROWSER_WIDTH - PAD_X - 10, BROWSER_HEIGHT - 4));
        // DETAIL_X không đè lên lưới 10 cột (kiểm tra ở compile-time bên dưới).
        const { assert!(DETAIL_X >= PAD_X + BROWSER_COLS as i32 * CELL_W) };
        const { assert!(DETAIL_X + DETAIL_W <= BROWSER_WIDTH) };
    }
}
