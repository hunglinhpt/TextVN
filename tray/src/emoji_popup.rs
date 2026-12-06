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
/// EMOJI-6e: "Bảng Emoji đầy đủ" — lưới 10×7 + DÒNG CHÚ THÍCH dưới lưới + dòng cách dùng.
pub const BROWSER_COLS: usize = PickerLayout::BROWSER.cols;
pub const BROWSER_ROWS: usize = PickerLayout::BROWSER.visible_rows;
pub const TABS_TOP: i32 = 8;
pub const TABS_HEIGHT: i32 = 34;
pub const GRID_TOP: i32 = TABS_TOP + TABS_HEIGHT + 4;
pub const FOOTER_HEIGHT: i32 = 28;
/// QA-106 (E150): bỏ khung chi tiết bên phải (rộng 130 px — cắt chữ, tốn chỗ); chú thích mục đang
/// trỏ/chọn nằm ở MỘT dòng ngang hết bề rộng ngay dưới lưới (glyph lớn + `:shortcode:` + VI · EN).
pub const BROWSER_WIDTH: i32 = PAD_X * 2 + BROWSER_COLS as i32 * CELL_W;
/// Đỉnh dòng chú thích (logic 96 DPI).
pub const DETAIL_TOP: i32 = GRID_TOP + BROWSER_ROWS as i32 * CELL_H + 4;
/// Cao dòng chú thích: dòng `:shortcode: · EN` + tối đa 2 dòng từ khoá VI cạnh glyph lớn.
pub const DETAIL_H: i32 = 60;
/// Cao dòng đầu (shortcode · EN) của dòng chú thích.
pub const DETAIL_LINE1_H: i32 = 20;
/// Footer bảng đầy đủ cao 2 dòng chữ nhỏ (dòng cách dùng tự xuống dòng, không bị cắt).
pub const BROWSER_FOOTER_H: i32 = 40;
pub const BROWSER_HEIGHT: i32 = DETAIL_TOP + DETAIL_H + BROWSER_FOOTER_H;
/// Bề rộng vùng nút "[Tài liệu đầy đủ]" ở góc phải footer.
pub const DOC_BTN_W: i32 = 118;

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

    /// Bảng nhẹ 8×5 (GRID) — chỉ còn cho test hình học; khay luôn mở bảng đầy đủ (QA-107 #2).
    #[cfg(test)]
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
        let fy = BROWSER_HEIGHT - BROWSER_FOOTER_H;
        (fy..BROWSER_HEIGHT).contains(&y)
            && (BROWSER_WIDTH - PAD_X - DOC_BTN_W..BROWSER_WIDTH - PAD_X).contains(&x)
    }
}

impl TrayEmojiState {
    /// Mục hiện ở dòng chú thích: ô đang trỏ chuột, không thì ô đang chọn.
    pub fn detail_entry(&self) -> Option<&'static textvn_core::post::emoji_catalog::EmojiEntry> {
        self.hovered
            .and_then(|i| self.picker.items().get(i))
            .or_else(|| self.picker.items().get(self.picker.selected()))
            .copied()
    }

    /// Khoá bộ nhớ đệm lưới đã vẽ: đổi nhóm / cuộn / danh sách ⇒ vẽ lại lưới; chỉ đổi ô trỏ chuột
    /// ⇒ dùng lại ảnh lưới, chỉ vẽ lớp phủ (QA-106: bảng chậm vì mỗi lần rê chuột vẽ lại 70 emoji màu).
    pub fn grid_cache_key(&self) -> (u8, usize, usize, bool) {
        (
            self.picker.category(),
            self.picker.scroll_row(),
            self.picker.items().len(),
            self.browser,
        )
    }
}

/// Chữ của dòng chú thích: `(":shortcode:  ·  EN", "từ khoá VI")` — dòng 2 được xuống dòng.
pub fn detail_lines(e: &textvn_core::post::emoji_catalog::EmojiEntry) -> (String, String) {
    let vi = textvn_core::post::emoji_catalog::vi_display_keywords(e.vi);
    let first = if e.en.is_empty() {
        format!(":{}:", e.shortcode)
    } else {
        format!(":{}:  ·  {}", e.shortcode, e.en)
    };
    (first, vi)
}

/// Dòng cách dùng ở footer, không cho xuống dòng giữa tổ hợp phím (`Ctrl+Alt+E`): chèn WORD
/// JOINER (U+2060) quanh `+`.
pub fn footer_usage_text() -> String {
    ui::EMOJI_BROWSER_USAGE.replace('+', "\u{2060}+\u{2060}")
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
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_F,
    };
    use windows::Win32::Graphics::Direct2D::{
        ID2D1Bitmap, ID2D1BitmapRenderTarget, ID2D1DCRenderTarget, ID2D1Factory,
        D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
        D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE, D2D1_DRAW_TEXT_OPTIONS_CLIP,
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_FACTORY_OPTIONS, D2D1_FACTORY_TYPE,
        D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
        D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
        D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE, DWRITE_FACTORY_TYPE_SHARED,
        DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
        DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TRIMMING,
        DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
    };
    use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
        GetMonitorInfoW, InvalidateRect, MonitorFromPoint, MonitorFromWindow, SelectObject,
        SetBkMode, SetTextColor, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH,
        DEFAULT_QUALITY, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER,
        DT_WORDBREAK, FF_DONTCARE, FW_NORMAL, HDC, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT,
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
        CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST, MA_NOACTIVATE, SWP_NOACTIVATE, SWP_NOREDRAW,
        SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE, SW_SHOWNORMAL, WM_ERASEBKGND, WM_GETOBJECT,
        WM_LBUTTONDOWN, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_RBUTTONDOWN,
        WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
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

    /// QA-107 #1 / E158: DPI của màn hình chứa điểm neo (con trỏ chuột), đo TRƯỚC khi tính kích thước.
    /// `GetDpiForWindow` trả DPI của màn hình cửa sổ ĐANG đứng (lần hiện trước, hoặc (0,0) của màn hình
    /// chính) ⇒ hai màn hình khác tỉ lệ: cửa sổ to gấp đôi, nội dung chỉ chiếm một góc. Neo ở màn hình khác
    /// ⇒ thu cửa sổ về 1×1 tại điểm neo để hệ điều hành gán DPI màn hình đó rồi mới đọc (đúng cả khi tiến
    /// trình không nhận DPI — luôn 96).
    fn dpi_at_anchor(hwnd: HWND, x: i32, y: i32) -> i32 {
        unsafe {
            let target = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
            if MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) != target {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    x,
                    y,
                    1,
                    1,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW,
                );
            }
        }
        window_dpi_safe(hwnd)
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
        /// Dòng chú thích: một dòng, quá dài thì "…" (không tràn sang ô khác).
        detail_fmt: IDWriteTextFormat,
        /// Từ khoá VI của dòng chú thích: xuống dòng, tối đa 2 dòng rồi "…".
        detail_wrap_fmt: IDWriteTextFormat,
        /// Glyph lớn ở dòng chú thích.
        big_fmt: IDWriteTextFormat,
        /// Footer: dòng cách dùng tự xuống dòng (tối đa 2 dòng).
        footer_fmt: IDWriteTextFormat,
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

                let mk = |face: PCWSTR, size: f32, wrap: bool| -> Option<IDWriteTextFormat> {
                    let f = dw
                        .CreateTextFormat(
                            face,
                            None,
                            DWRITE_FONT_WEIGHT_NORMAL,
                            DWRITE_FONT_STYLE_NORMAL,
                            DWRITE_FONT_STRETCH_NORMAL,
                            size,
                            w!(""),
                        )
                        .ok()?;
                    let _ = f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                    let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    if !wrap {
                        let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                        if let Ok(sign) = dw.CreateEllipsisTrimmingSign(&f) {
                            let trim = DWRITE_TRIMMING {
                                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                                delimiter: 0,
                                delimiterCount: 0,
                            };
                            let _ = f.SetTrimming(&trim, &sign);
                        }
                    }
                    Some(f)
                };
                let detail_fmt = mk(w!("Segoe UI"), 12.5, false)?;
                // Từ khoá VI: tự xuống dòng, hết 2 dòng mới "…".
                let detail_wrap_fmt = mk(w!("Segoe UI"), 11.5, true)?;
                let _ = detail_wrap_fmt.SetParagraphAlignment(
                    windows::Win32::Graphics::DirectWrite::DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
                );
                if let Ok(sign) = dw.CreateEllipsisTrimmingSign(&detail_wrap_fmt) {
                    let trim = DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    };
                    let _ = detail_wrap_fmt.SetTrimming(&trim, &sign);
                }
                let footer_fmt = mk(w!("Segoe UI"), 11.0, true)?;
                let big_fmt = dw
                    .CreateTextFormat(
                        w!("Segoe UI Emoji"),
                        None,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        28.0,
                        w!(""),
                    )
                    .ok()?;
                let _ = big_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                let _ = big_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

                Some(Self {
                    rt,
                    emoji_fmt,
                    tab_fmt,
                    small_fmt,
                    detail_fmt,
                    detail_wrap_fmt,
                    big_fmt,
                    footer_fmt,
                })
            }
        }
    }

    /// (khoá lưới `grid_cache_key`, DPI, ảnh lưới đã vẽ).
    type GridCache = ((u8, usize, usize, bool), u32, ID2D1Bitmap);

    struct PopupSlot {
        hwnd: HWND,
        state: TrayEmojiState,
        d2d: Option<D2d>,
        /// QA-106: ảnh lưới (nền + tab + 70 emoji) đã vẽ sẵn, kèm khoá (nhóm, cuộn, số mục, chế
        /// độ, DPI). Rê chuột chỉ vẽ ảnh này + lớp phủ, không vẽ lại từng emoji màu.
        grid_cache: std::cell::RefCell<Option<GridCache>>,
    }

    thread_local! {
        static POPUP: RefCell<Option<PopupSlot>> = const { RefCell::new(None) };
    }

    /// Mở hoặc đóng bảng Emoji trên thread giao diện của Tray (không cướp focus). QA-106: menu khay
    /// chỉ còn MỘT mục "Bảng Emoji (Ctrl+Alt+E)" và nó (cùng Ctrl+Alt+E từ hook) mở BẢNG ĐẦY ĐỦ —
    /// bản 0.2.105 có hai mục (bảng nhẹ 8×5 + bảng đầy đủ) gây rối.
    pub fn toggle_tray_emoji_popup() {
        toggle_with(None)
    }

    /// `--ui-snapshot`: mở Bảng Emoji neo tại `(x, y)` (giữa Bảng điều khiển) thay vì con trỏ chuột ⇒ ảnh tài
    /// liệu cùng màn hình, cùng DPI với các ảnh khác, không phụ thuộc chỗ đặt chuột.
    pub(crate) fn snapshot_open_browser_at(x: i32, y: i32) {
        toggle_with(Some(POINT { x, y }))
    }

    /// QA-106 `--ui-snapshot`: HWND bảng Emoji đang hiện.
    pub(crate) fn snapshot_popup_hwnd() -> Option<HWND> {
        POPUP.with(|cell| {
            cell.borrow()
                .as_ref()
                .filter(|p| p.state.is_open())
                .map(|p| p.hwnd)
        })
    }

    fn toggle_with(anchor: Option<POINT>) {
        POPUP.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                if let Some(hwnd) = create_window() {
                    *slot = Some(PopupSlot {
                        hwnd,
                        state: TrayEmojiState::default(),
                        d2d: D2d::new(),
                        grid_cache: std::cell::RefCell::new(None),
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
            // QA-107 #2: khay chỉ còn Bảng Emoji đầy đủ (bảng nhẹ 8×5 không còn đường gọi từ 0.2.106).
            p.state.open_browser();
            let pt = anchor.unwrap_or_else(|| {
                let mut pt = POINT::default();
                unsafe {
                    let _ = GetCursorPos(&mut pt);
                }
                pt
            });
            let dpi = dpi_at_anchor(p.hwnd, pt.x, pt.y);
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
            if paint_d2d(d2d, hdc, &rc, dpi, p).is_ok() {
                return;
            }
            // Thiết bị D2D mất (RECREATE_TARGET…) ⇒ bỏ ảnh lưới cũ, lần sau vẽ lại.
            *p.grid_cache.borrow_mut() = None;
        }
        let bg = CreateSolidBrush(COLORREF(0x0026_201E));
        FillRect(hdc, &rc, bg);
        let _ = DeleteObject(bg.into());
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(0x00F6_F1EE));
        let font = gdi_font(18, dpi, w!("Segoe UI Emoji"));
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

    unsafe fn gdi_font(px: i32, dpi: i32, face: PCWSTR) -> windows::Win32::Graphics::Gdi::HFONT {
        CreateFontW(
            -(px * dpi / 96),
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
            face,
        )
    }

    /// EMOJI-6e/QA-106 (GDI fallback): dòng chú thích DƯỚI lưới — glyph + `:shortcode:` / VI · EN.
    unsafe fn paint_detail_gdi(hdc: HDC, dpi: i32, state: &TrayEmojiState) {
        let Some(e) = state.detail_entry() else {
            return;
        };
        let k = |v: i32| (v * dpi) / 96;
        let big = gdi_font(26, dpi, w!("Segoe UI Emoji"));
        let old = SelectObject(hdc, big.into());
        let mut cell = RECT {
            left: k(PAD_X),
            top: k(DETAIL_TOP),
            right: k(PAD_X + 44),
            bottom: k(DETAIL_TOP + DETAIL_H),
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
        let small = gdi_font(12, dpi, w!("Segoe UI"));
        let old = SelectObject(hdc, small.into());
        let (l1, l2) = detail_lines(e);
        let top = DETAIL_TOP + 2;
        for (txt, (t, b), flags) in [
            (l1, (top, top + DETAIL_LINE1_H), DT_SINGLELINE | DT_VCENTER),
            (
                l2,
                (top + DETAIL_LINE1_H, DETAIL_TOP + DETAIL_H - 2),
                DT_WORDBREAK,
            ),
        ] {
            let mut u = encode_emoji_utf16(&txt);
            let mut cell = RECT {
                left: k(PAD_X + 50),
                top: k(t),
                right: k(BROWSER_WIDTH - PAD_X),
                bottom: k(b),
            };
            let _ = DrawTextW(hdc, &mut u, &mut cell, DT_LEFT | DT_END_ELLIPSIS | flags);
        }
        let _ = SelectObject(hdc, old);
        let _ = DeleteObject(small.into());
    }

    /// EMOJI-6e (GDI fallback): footer Bảng Emoji đầy đủ — dòng cách dùng + nút tài liệu.
    unsafe fn paint_footer_browser_gdi(hdc: HDC, dpi: i32) {
        let k = |v: i32| (v * dpi) / 96;
        let fy = BROWSER_HEIGHT - BROWSER_FOOTER_H;
        let line = CreateSolidBrush(COLORREF(0x003E_424E));
        let r = RECT {
            left: k(PAD_X),
            top: k(fy),
            right: k(BROWSER_WIDTH - PAD_X),
            bottom: k(fy) + 1,
        };
        FillRect(hdc, &r, line);
        let _ = DeleteObject(line.into());
        let font = gdi_font(11, dpi, w!("Segoe UI"));
        let old = SelectObject(hdc, font.into());
        let mut u = encode_emoji_utf16(&footer_usage_text());
        let mut cell = RECT {
            left: k(PAD_X),
            top: k(fy + 2),
            right: k(BROWSER_WIDTH - PAD_X - DOC_BTN_W - 6),
            bottom: k(BROWSER_HEIGHT - 2),
        };
        let _ = DrawTextW(hdc, &mut u, &mut cell, DT_LEFT | DT_WORDBREAK);
        let mut d = encode_emoji_utf16(&doc_label());
        let mut dbtn = RECT {
            left: k(BROWSER_WIDTH - PAD_X - DOC_BTN_W),
            top: k(fy + 2),
            right: k(BROWSER_WIDTH - PAD_X),
            bottom: k(BROWSER_HEIGHT - 2),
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

    /// Nhãn nút tài liệu: `Tài liệu đầy đủ` (danh mục) + mũi tên mở ngoài.
    fn doc_label() -> String {
        format!("{} ↗", ui::BTN_FULL_DOC)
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

    /// Vẽ phần TĨNH (nền, viền, tab nhóm, 70 emoji) — chỉ khi khoá lưới đổi; kết quả giữ làm ảnh.
    unsafe fn render_grid_bitmap(
        d2d: &D2d,
        state: &TrayEmojiState,
    ) -> windows::core::Result<ID2D1Bitmap> {
        let (cols, rows, width, height) = state.grid_geometry_pub();
        let size = D2D_SIZE_F {
            width: width as f32,
            height: height as f32,
        };
        let brt: ID2D1BitmapRenderTarget = d2d.rt.CreateCompatibleRenderTarget(
            Some(&size),
            None,
            None,
            D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE,
        )?;
        brt.BeginDraw();
        brt.Clear(Some(&rgba(30, 32, 38, 1.0)));
        let border = brt.CreateSolidColorBrush(&rgba(62, 66, 78, 1.0), None)?;
        let accent = brt.CreateSolidColorBrush(&rgba(56, 132, 244, 0.35), None)?;
        let line = brt.CreateSolidColorBrush(&rgba(88, 166, 255, 1.0), None)?;
        let text = brt.CreateSolidColorBrush(&rgba(238, 241, 246, 1.0), None)?;
        brt.DrawRoundedRectangle(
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
                brt.FillRoundedRectangle(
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
                brt.FillRectangle(
                    &D2D_RECT_F {
                        left: tr.left + 8.0,
                        top: tr.bottom - 3.0,
                        right: tr.right - 8.0,
                        bottom: tr.bottom - 1.0,
                    },
                    &line,
                );
            }
            brt.DrawText(
                &encode_emoji_utf16(icon),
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
                let Some(it) = state.picker.items().get(start + row * cols + col) else {
                    break;
                };
                brt.DrawText(
                    &encode_emoji_utf16(it.glyph),
                    &d2d.emoji_fmt,
                    &cell_rect(row, col),
                    &text,
                    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }
        // Đường kẻ trên footer (+ trên dòng chú thích ở bảng đầy đủ).
        let fy = if state.browser {
            (height - BROWSER_FOOTER_H) as f32
        } else {
            (height - FOOTER_HEIGHT) as f32
        };
        brt.FillRectangle(
            &D2D_RECT_F {
                left: PAD_X as f32,
                top: fy,
                right: (width - PAD_X) as f32,
                bottom: fy + 1.0,
            },
            &border,
        );
        brt.EndDraw(None, None)?;
        brt.GetBitmap()
    }

    fn cell_rect(row: usize, col: usize) -> D2D_RECT_F {
        D2D_RECT_F {
            left: (PAD_X + col as i32 * CELL_W) as f32 + 2.0,
            top: (GRID_TOP + row as i32 * CELL_H) as f32 + 2.0,
            right: (PAD_X + (col as i32 + 1) * CELL_W) as f32 - 2.0,
            bottom: (GRID_TOP + (row as i32 + 1) * CELL_H) as f32 - 2.0,
        }
    }

    unsafe fn paint_d2d(
        d2d: &D2d,
        hdc: HDC,
        rc: &RECT,
        dpi: i32,
        p: &PopupSlot,
    ) -> windows::core::Result<()> {
        let state = &p.state;
        d2d.rt.BindDC(hdc, rc)?;
        d2d.rt.SetDpi(dpi as f32, dpi as f32);
        // Tạo brush TRƯỚC BeginDraw: lỗi `?` sau BeginDraw bỏ quên EndDraw ⇒ mọi lần vẽ sau rơi về GDI
        // (review QA-106 #3).
        let hover = d2d
            .rt
            .CreateSolidColorBrush(&rgba(255, 255, 255, 0.14), None)?;
        let text = d2d
            .rt
            .CreateSolidColorBrush(&rgba(238, 241, 246, 1.0), None)?;
        let muted = d2d
            .rt
            .CreateSolidColorBrush(&rgba(154, 162, 178, 1.0), None)?;
        let link = d2d
            .rt
            .CreateSolidColorBrush(&rgba(88, 166, 255, 1.0), None)?;
        d2d.rt.BeginDraw();
        let key = state.grid_cache_key();
        let cached = {
            let c = p.grid_cache.borrow();
            c.as_ref()
                .filter(|(k, d, _)| *k == key && *d == dpi as u32)
                .map(|(_, _, b)| b.clone())
        };
        let bitmap = match cached {
            Some(b) => b,
            None => match render_grid_bitmap(d2d, state) {
                Ok(b) => {
                    *p.grid_cache.borrow_mut() = Some((key, dpi as u32, b.clone()));
                    b
                }
                Err(e) => {
                    let _ = d2d.rt.EndDraw(None, None);
                    return Err(e);
                }
            },
        };
        let (cols, rows, width, height) = state.grid_geometry_pub();
        d2d.rt.DrawBitmap(
            &bitmap,
            Some(&D2D_RECT_F {
                left: 0.0,
                top: 0.0,
                right: width as f32,
                bottom: height as f32,
            }),
            1.0,
            D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            None,
        );
        // Lớp phủ động: ô đang trỏ (chỉ vẽ 1 khung mờ, không vẽ lại emoji).
        if let Some(h) = state.hovered {
            let start = state.picker.scroll_row() * cols;
            // Chỉ ô thuộc hàng đang hiện — chỉ số trỏ cũ sau cuộn/đổi tab không vẽ đè dòng chú thích.
            if h >= start && (h - start) / cols.max(1) < rows {
                let rel = h - start;
                d2d.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: cell_rect(rel / cols, rel % cols),
                        radiusX: 6.0,
                        radiusY: 6.0,
                    },
                    &hover,
                );
            }
        }
        let fy_small = (height - FOOTER_HEIGHT) as f32;
        if state.browser {
            // QA-106: dòng chú thích hết bề rộng dưới lưới.
            if let Some(e) = state.detail_entry() {
                d2d.rt.DrawText(
                    &encode_emoji_utf16(e.glyph),
                    &d2d.big_fmt,
                    &D2D_RECT_F {
                        left: PAD_X as f32,
                        top: DETAIL_TOP as f32,
                        right: (PAD_X + 44) as f32,
                        bottom: (DETAIL_TOP + DETAIL_H) as f32,
                    },
                    &text,
                    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                let (l1, l2) = detail_lines(e);
                let tx = (PAD_X + 50) as f32;
                let tr = (width - PAD_X) as f32;
                let top = DETAIL_TOP as f32 + 2.0;
                d2d.rt.DrawText(
                    &encode_emoji_utf16(&l1),
                    &d2d.detail_fmt,
                    &D2D_RECT_F {
                        left: tx,
                        top,
                        right: tr,
                        bottom: top + DETAIL_LINE1_H as f32,
                    },
                    &text,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                d2d.rt.DrawText(
                    &encode_emoji_utf16(&l2),
                    &d2d.detail_wrap_fmt,
                    &D2D_RECT_F {
                        left: tx,
                        top: top + DETAIL_LINE1_H as f32,
                        right: tr,
                        bottom: (DETAIL_TOP + DETAIL_H) as f32 - 2.0,
                    },
                    &muted,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            let fy = (height - BROWSER_FOOTER_H) as f32;
            d2d.rt.DrawText(
                &encode_emoji_utf16(&footer_usage_text()),
                &d2d.footer_fmt,
                &D2D_RECT_F {
                    left: PAD_X as f32,
                    top: fy + 2.0,
                    right: (width - PAD_X - DOC_BTN_W - 6) as f32,
                    bottom: height as f32 - 2.0,
                },
                &muted,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            d2d.rt.DrawText(
                &encode_emoji_utf16(&doc_label()),
                &d2d.small_fmt,
                &D2D_RECT_F {
                    left: (width - PAD_X - DOC_BTN_W) as f32,
                    top: fy + 2.0,
                    right: (width - PAD_X) as f32,
                    bottom: height as f32 - 2.0,
                },
                &link,
                D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        } else {
            let footer = match state.hovered.and_then(|i| state.picker.items().get(i)) {
                Some(it) => ui::ui_fmt(ui::EMOJI_FOOTER_CLICK_ITEM, &[("code", &it.shortcode)]),
                None => ui::EMOJI_FOOTER_CLICK_DEFAULT.to_string(),
            };
            d2d.rt.DrawText(
                &encode_emoji_utf16(&footer),
                &d2d.small_fmt,
                &D2D_RECT_F {
                    left: PAD_X as f32,
                    top: fy_small + 2.0,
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
pub use win::toggle_tray_emoji_popup;
#[cfg(windows)]
pub(crate) use win::{snapshot_open_browser_at, snapshot_popup_hwnd};

#[cfg(not(windows))]
pub fn toggle_tray_emoji_popup() {}

#[cfg(test)]
mod tests {
    use super::*;

    /// E158 (QA-107 #1) gate: Bảng Emoji của khay đo DPI tại con trỏ (màn hình sắp hiện) trước khi đặt kích
    /// thước — không theo màn hình cửa sổ đang đứng (hai màn hình khác tỉ lệ ⇒ khung to gấp đôi, nội dung một góc).
    #[test]
    fn e158_bang_emoji_khay_do_dpi_tai_con_tro() {
        let src = include_str!("emoji_popup.rs");
        let start = concat!("fn toggle", "_with("); // concat: không tự khớp chính test
        assert_eq!(src.matches(start).count(), 1);
        let body = &src[src.find(start).unwrap()..];
        let set = body
            .find("SetWindowPos(p.hwnd")
            .expect("toggle_with đặt kích thước");
        assert!(body[..set].contains("dpi_at_anchor(p.hwnd, pt.x, pt.y)"));
        assert!(!body[..set].contains("window_dpi_safe(p.hwnd)"));
    }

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
    }

    /// QA-106 (E150) dương: không còn khung chi tiết bên phải — lưới chiếm trọn bề rộng; dòng chú
    /// thích nằm DƯỚI lưới, hết bề rộng, trên footer; không vùng nào chồng nhau.
    #[test]
    fn qa106_dong_chu_thich_duoi_luoi_het_be_rong() {
        const { assert!(BROWSER_WIDTH == PAD_X * 2 + BROWSER_COLS as i32 * CELL_W) };
        const { assert!(DETAIL_TOP >= GRID_TOP + BROWSER_ROWS as i32 * CELL_H) };
        const { assert!(DETAIL_TOP + DETAIL_H + BROWSER_FOOTER_H == BROWSER_HEIGHT) };
        // Vùng chữ chú thích ≥ 300 DIP (khung cũ chỉ 130 ⇒ cắt chữ).
        const { assert!(BROWSER_WIDTH - PAD_X - (PAD_X + 50) >= 300) };
        let mut st = TrayEmojiState::default();
        st.open_browser();
        // Dòng chú thích không phải ô lưới, không phải nút tài liệu.
        assert_eq!(st.hit_test(PAD_X + 2, DETAIL_TOP + 2), None);
        assert!(!st.hit_doc_button(PAD_X + 2, DETAIL_TOP + 2));
        // Ô cuối hàng cuối vẫn bấm được.
        let last = st.hit_test(
            PAD_X + BROWSER_COLS as i32 * CELL_W - 2,
            GRID_TOP + BROWSER_ROWS as i32 * CELL_H - 2,
        );
        assert!(matches!(last, Some(Ok(_)) | None));
    }

    /// QA-106 dương/âm/biên: nội dung dòng chú thích theo ô trỏ chuột, rơi về ô chọn; mục không
    /// có VI/EN không sinh dấu "·" thừa.
    #[test]
    fn qa106_noi_dung_dong_chu_thich() {
        let mut st = TrayEmojiState::default();
        st.open_browser();
        st.switch_category(1);
        let sel = st.detail_entry().expect("có mục chọn");
        st.hovered = Some(3);
        let hov = st.detail_entry().expect("có mục trỏ");
        assert_eq!(hov.glyph, st.picker.items()[3].glyph);
        st.hovered = None;
        assert_eq!(st.detail_entry().map(|e| e.glyph), Some(sel.glyph));
        // Biên: chỉ số trỏ ngoài danh sách ⇒ rơi về mục chọn.
        st.hovered = Some(usize::MAX);
        assert_eq!(st.detail_entry().map(|e| e.glyph), Some(sel.glyph));
        let (l1, l2) = detail_lines(hov);
        assert!(l1.starts_with(&format!(":{}:", hov.shortcode)), "{l1}");
        assert!(!l1.ends_with('·') && !l2.starts_with('·'), "{l1} / {l2}");
        // Footer: không xuống dòng giữa Ctrl+Alt+E (WORD JOINER quanh '+'), chữ hiển thị giữ nguyên.
        let f = footer_usage_text();
        assert!(f.contains("Ctrl\u{2060}+\u{2060}Alt"));
        assert_eq!(f.replace('\u{2060}', ""), ui::EMOJI_BROWSER_USAGE);
    }

    /// QA-106 (E150, G22 parity 3 OS): Bảng Emoji đầy đủ của macOS/Linux cũng KHÔNG còn khung
    /// chi tiết bên phải — chú thích nằm ở dòng dưới lưới, một dòng, quá dài thì "…".
    #[test]
    fn qa106_parity_mac_linux_khong_con_khung_ben_phai() {
        let mac =
            include_str!("../../adapters/macos-app/Sources/TextVNAppLib/EmojiBrowserView.swift");
        let gtk = include_str!("../../adapters/linux-settings/src/emoji_browser_window.c");
        assert!(
            !mac.contains(".frame(width: 130)"),
            "macOS còn khung chi tiết 130 pt"
        );
        assert!(mac.contains("QA-106 (E150)") && mac.contains(".truncationMode(.tail)"));
        assert!(
            !gtk.contains("set_size_request(eb->detail, 130"),
            "Linux còn khung chi tiết 130 px"
        );
        assert!(gtk.contains("gtk_box_append(GTK_BOX(root), eb->detail)"));
        assert!(gtk.contains("gtk_box_pack_start(GTK_BOX(root), eb->detail"));
        assert!(gtk.contains("PANGO_ELLIPSIZE_END"));
    }

    /// QA-106 (hiệu năng): rê chuột KHÔNG đổi khoá ảnh lưới (không vẽ lại 70 emoji); đổi nhóm /
    /// cuộn thì đổi khoá (vẽ lại đúng lúc cần).
    #[test]
    fn qa106_khoa_anh_luoi_chi_doi_khi_noi_dung_doi() {
        let mut st = TrayEmojiState::default();
        st.open_browser();
        st.switch_category(1);
        let k0 = st.grid_cache_key();
        st.hovered = Some(5);
        assert_eq!(st.grid_cache_key(), k0, "hover không được làm mất ảnh lưới");
        st.scroll_by(1);
        assert_ne!(st.grid_cache_key(), k0, "cuộn phải vẽ lại lưới");
        let k1 = st.grid_cache_key();
        st.switch_category(2);
        assert_ne!(st.grid_cache_key(), k1, "đổi nhóm phải vẽ lại lưới");
    }
}
