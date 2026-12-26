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
use textvn_session::emoji::{
    first_page_glyphs, EmojiPicker, PickerKey, PickerLayout, PickerOutcome,
};
use textvn_win_ui::tiles::{TileKey, TileSpec};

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
/// EMOJI-6e: "Bảng Emoji đầy đủ" (kiểu bảng duy nhất của khay) — lưới 10×7 + DÒNG CHÚ THÍCH dưới lưới + dòng cách dùng.
pub const BROWSER_COLS: usize = PickerLayout::BROWSER.cols;
pub const BROWSER_ROWS: usize = PickerLayout::BROWSER.visible_rows;
pub const TABS_TOP: i32 = 8;
pub const TABS_HEIGHT: i32 = 34;
pub const GRID_TOP: i32 = TABS_TOP + TABS_HEIGHT + 4;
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
/// Mép trái dòng cách dùng ở chân bảng: sau biểu tượng TextVN mờ (BRAND-1).
pub const FOOTER_TEXT_X: i32 = PAD_X + textvn_win_ui::brand::SIZE + 8;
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
    /// Đang chọn bằng phím ⇒ tô ô `picker.selected()`.
    pub nav: bool,
}

impl TrayEmojiState {
    pub fn is_open(&self) -> bool {
        self.picker.is_open()
    }

    /// EMOJI-6e: mở "Bảng Emoji đầy đủ" (lưới 10×7 toàn nhóm + khung chi tiết).
    pub fn open_browser(&mut self) {
        self.picker = EmojiPicker::new(PickerLayout::BROWSER);
        self.picker.open(&self.mru);
        self.hovered = None;
        self.nav = false;
    }

    /// Kích thước cửa sổ (logic 96 DPI).
    pub fn popup_size(&self) -> (i32, i32) {
        (BROWSER_WIDTH, BROWSER_HEIGHT)
    }

    pub fn grid_geometry_pub(&self) -> (usize, usize, i32, i32) {
        (BROWSER_COLS, BROWSER_ROWS, BROWSER_WIDTH, BROWSER_HEIGHT)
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

    /// EMO-03: một phím đã được bộ dò giữ cho bảng.
    pub fn handle_key(&mut self, key: PickerKey) -> PickerOutcome {
        self.hovered = None;
        self.nav = true;
        self.picker.handle_key(&mut self.mru, key)
    }

    /// Hit-test tọa độ client logic 96 DPI: `Some(Ok(cell_idx))`, `Some(Err(tab_idx))`, hoặc `None`.
    pub fn hit_test(&self, x: i32, y: i32) -> Option<Result<usize, usize>> {
        let (cols, rows, width, _) = self.grid_geometry_pub();
        if (TABS_TOP..TABS_TOP + TABS_HEIGHT).contains(&y) && (PAD_X..width - PAD_X).contains(&x) {
            // Chia theo tỉ lệ như lúc vẽ: làm tròn bề rộng tab trước sẽ lệch dần, tab cuối hụt mép phải.
            let span = width - PAD_X - PAD_X;
            return Some(Err(
                ((x - PAD_X) * CATEGORY_TABS.len() as i32 / span) as usize
            ));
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

    /// EMOJI-6e: vùng nút "[Tài liệu đầy đủ]" ở footer của Bảng Emoji đầy đủ.
    pub fn hit_doc_button(&self, x: i32, y: i32) -> bool {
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

    /// E210 (EMO-01): ô emoji lần vẽ này cần: (đang thấy, dựng trước). Đang thấy = tab + lưới + chú thích; dựng
    /// trước = trang kế, trang đầu của mọi nhóm khác (click tab là có đủ hình), rồi các trang quanh đó.
    pub fn tile_keys(&self) -> (Vec<TileKey>, Vec<TileKey>) {
        let (cols, rows, _, _) = self.grid_geometry_pub();
        let page = cols * rows;
        let items = self.picker.items();
        let start = (self.picker.scroll_row() * cols).min(items.len());
        let slice = |a: usize, b: usize| {
            items[a.min(items.len())..b.min(items.len())]
                .iter()
                .map(|e| TileKey::new(e.glyph, GRID_TILE))
        };
        let mut visible: Vec<TileKey> = slice(start, start + page).collect();
        visible.extend(
            CATEGORY_TABS
                .iter()
                .map(|(_, icon)| TileKey::new(icon, TAB_TILE)),
        );
        if let Some(e) = self.detail_entry() {
            visible.push(TileKey::new(e.glyph, DETAIL_TILE));
        }
        let ahead = slice(start + page, start + 2 * page)
            .chain(
                first_pages()
                    .iter()
                    .filter(|(cat, _)| *cat != self.picker.category())
                    .flat_map(|(_, keys)| keys.iter().cloned()),
            )
            .chain(slice(start + 2 * page, start + 4 * page))
            .chain(slice(start.saturating_sub(page), start))
            .collect();
        (visible, ahead)
    }
}

/// Ô trang đầu của từng nhóm (lưới + hình lớn ở dòng chú thích).
fn first_pages() -> &'static [(u8, Vec<TileKey>)] {
    static PAGES: std::sync::OnceLock<Vec<(u8, Vec<TileKey>)>> = std::sync::OnceLock::new();
    PAGES.get_or_init(|| {
        first_page_glyphs(BROWSER_COLS * BROWSER_ROWS)
            .into_iter()
            .map(|(cat, glyphs)| {
                let detail = glyphs.first().map(|g| TileKey::new(g, DETAIL_TILE));
                let grid = glyphs.iter().map(|g| TileKey::new(g, GRID_TILE));
                (cat, grid.chain(detail).collect())
            })
            .collect()
    })
}

/// Ô emoji của lưới (bằng `CELL_W - 4` × `CELL_H - 4`).
pub const GRID_TILE: TileSpec = TileSpec {
    font: 22,
    w: CELL_W as u16 - 4,
    h: CELL_H as u16 - 4,
};
/// Trần bộ nhớ ô emoji: trang đầu của mọi nhóm + trang kế ở 200 %.
pub const TILE_CACHE_BYTES: usize = 16 * 1024 * 1024;
/// Biểu tượng tab nhóm.
pub const TAB_TILE: TileSpec = TileSpec {
    font: 15,
    w: 26,
    h: 26,
};
/// Emoji lớn ở dòng chú thích.
pub const DETAIL_TILE: TileSpec = TileSpec {
    font: 28,
    w: 44,
    h: DETAIL_H as u16,
};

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
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::{Mutex, MutexGuard, PoisonError};
    use textvn_session::emoji::WheelRows;
    use textvn_session::emoji_keys::{PanelKey, PanelKeys};
    use textvn_win_ui::brand;
    use textvn_win_ui::render::{draw_tile, software_dc_target, Tile, TilePool};
    use textvn_win_ui::sys::{
        dpi_at_anchor, lazy_dwm_round_corners, lazy_dwrite_create_factory, window_dpi_safe,
    };
    use textvn_win_ui::tiles::TileCache;
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowRect, KillTimer, PostMessageW, SetTimer, WM_TIMER,
    };

    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{
        COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
    };
    use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D_RECT_F};
    use windows::Win32::Graphics::Direct2D::{
        ID2D1DCRenderTarget, ID2D1SolidColorBrush, D2D1_DRAW_TEXT_OPTIONS_CLIP,
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        IDWriteTextFormat, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_MEASURING_MODE_NATURAL,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
        DWRITE_WORD_WRAPPING_NO_WRAP,
    };

    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
        GetMonitorInfoW, InvalidateRect, MonitorFromPoint, SelectObject, SetBkMode, SetTextColor,
        CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DEFAULT_QUALITY, DT_CENTER,
        DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, FF_DONTCARE,
        FW_NORMAL, HDC, MONITORINFO, MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS, PAINTSTRUCT,
        TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VIRTUAL_KEY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, GetCursorPos, RegisterClassExW, SetWindowPos, ShowWindow,
        CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST, MA_NOACTIVATE, SWP_NOACTIVATE, SW_HIDE,
        SW_SHOWNOACTIVATE, SW_SHOWNORMAL, WM_APP, WM_ERASEBKGND, WM_GETOBJECT, WM_LBUTTONDOWN,
        WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_RBUTTONDOWN, WNDCLASSEXW,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const CLASS_NAME: PCWSTR = w!("TextVNTrayEmojiPopup");

    struct D2d {
        rt: ID2D1DCRenderTarget,
        /// Vẽ thẳng emoji khi máy không dựng được ô (đường lui).
        emoji_fmt: IDWriteTextFormat,
        small_fmt: IDWriteTextFormat,
        /// Dòng chú thích: một dòng, quá dài thì "…" (không tràn sang ô khác).
        detail_fmt: IDWriteTextFormat,
        /// Từ khoá VI của dòng chú thích: xuống dòng, tối đa 2 dòng rồi "…".
        detail_wrap_fmt: IDWriteTextFormat,
        /// Footer: dòng cách dùng tự xuống dòng (tối đa 2 dòng).
        footer_fmt: IDWriteTextFormat,
    }

    impl D2d {
        fn new() -> Option<Self> {
            unsafe {
                let rt = software_dc_target()?;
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
                Some(Self {
                    rt,
                    emoji_fmt,
                    small_fmt,
                    detail_fmt,
                    detail_wrap_fmt,
                    footer_fmt,
                })
            }
        }
    }

    /// Tin nội bộ: luồng nền vừa dựng xong ô emoji.
    const WM_TILES_READY: u32 = WM_APP + 0x21;

    /// EMO-03: bộ dò phím giao một phím (`wParam` = chỉ số trong [`PANEL_KEYS`]).
    const WM_PANEL_KEY: u32 = WM_APP + 0x22;
    /// Theo dõi click ra ngoài / đổi cửa sổ khi bảng đang giữ bàn phím.
    const TIMER_KEYS: usize = 0x7E2;
    const PANEL_KEYS: [PickerKey; 8] = [
        PickerKey::Left,
        PickerKey::Right,
        PickerKey::Up,
        PickerKey::Down,
        PickerKey::Tab,
        PickerKey::ShiftTab,
        PickerKey::Enter,
        PickerKey::Escape,
    ];
    static KEYS: Mutex<PanelKeys> = Mutex::new(PanelKeys::new());
    static KEYS_HWND: AtomicIsize = AtomicIsize::new(0);

    fn keys() -> MutexGuard<'static, PanelKeys> {
        KEYS.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gọi từ `WH_KEYBOARD_LL` của khay cho mọi phím; `true` = giữ phím lại. Chỉ chạy máy trạng thái + PostMessage.
    pub fn panel_key(vk: u32, down: bool, extra: usize) -> bool {
        if extra == INJECT_TAG {
            return false;
        }
        let held = |k: i32| unsafe { GetAsyncKeyState(k) as u16 & 0x8000 != 0 };
        let chord = held(0x11) || held(0x12) || held(0x5B) || held(0x5C);
        let act = match keys().on_key(vk, down, held(0x10), chord) {
            PanelKey::Pass => return false,
            PanelKey::Eat => return true,
            PanelKey::Act(k) => k,
        };
        if let Some(i) = PANEL_KEYS.iter().position(|k| *k == act) {
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(KEYS_HWND.load(Ordering::Acquire) as *mut _)),
                    WM_PANEL_KEY,
                    WPARAM(i),
                    LPARAM(0),
                );
            }
        }
        true
    }

    struct PopupSlot {
        hwnd: HWND,
        state: TrayEmojiState,
        d2d: Option<D2d>,
        /// E210 (EMO-01): ô emoji đã dựng; lần vẽ chỉ dán ô có sẵn, ô thiếu do `pool` dựng ở luồng nền.
        tiles: RefCell<TileCache<Tile>>,
        pool: TilePool,
        wheel: WheelRows,
        /// Lần hẹn giờ trước: (nút chuột đang bấm, cửa sổ foreground).
        watch: (bool, isize),
    }

    fn buttons_down() -> bool {
        [0x01, 0x02, 0x04]
            .iter()
            .any(|b| unsafe { GetAsyncKeyState(*b) as u16 & 0x8000 != 0 })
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

    /// `--ui-snapshot`: mở nhóm thứ `tab` (0 = Gần đây).
    pub(crate) fn snapshot_select_tab(tab: usize) {
        POPUP.with(|cell| {
            if let Some(p) = cell.borrow_mut().as_mut() {
                p.state.switch_category(CATEGORY_TABS[tab].0);
                unsafe {
                    let _ = InvalidateRect(Some(p.hwnd), None, false);
                }
            }
        });
    }

    /// E211: huỷ bảng và mọi đối tượng Direct2D TRƯỚC khi tiến trình thoát. Để `thread_local` tự huỷ thì việc đó
    /// chạy lúc `d2d1.dll` đã dỡ ⇒ tiến trình sập ở bước thoát.
    pub fn release_tray_emoji_popup() {
        keys().release();
        if let Some(slot) = POPUP.with(|cell| cell.borrow_mut().take()) {
            let hwnd = slot.hwnd;
            drop(slot);
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
            }
        }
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
                        tiles: RefCell::new(TileCache::new(TILE_CACHE_BYTES)),
                        pool: TilePool::default(),
                        wheel: WheelRows::default(),
                        watch: (false, 0),
                    });
                } else {
                    return;
                }
            }
            let Some(p) = slot.as_mut() else { return };
            if p.state.is_open() {
                p.state.close();
                hide(p.hwnd);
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
                let _ = SetTimer(Some(p.hwnd), TIMER_KEYS, 50, None);
            }
            p.watch = (buttons_down(), 0);
            KEYS_HWND.store(p.hwnd.0 as isize, Ordering::Release);
            keys().open();
        });
    }

    /// Ẩn bảng và trả bàn phím cho ứng dụng.
    fn hide(hwnd: HWND) {
        keys().release();
        unsafe {
            let _ = KillTimer(Some(hwnd), TIMER_KEYS);
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }

    /// Click ngoài bảng, hoặc đổi cửa sổ sau khi đã chọn bằng phím ⇒ bàn phím về ứng dụng; bảng vẫn mở để dùng chuột.
    fn watch_outside(p: &mut PopupSlot) {
        let (was_down, was_fg) = p.watch;
        let down = buttons_down();
        let navigated = keys().navigated();
        let (outside, fg) = unsafe {
            let (mut pt, mut rc) = (POINT::default(), RECT::default());
            let ok = GetCursorPos(&mut pt).is_ok() && GetWindowRect(p.hwnd, &mut rc).is_ok();
            let inside = pt.x >= rc.left && pt.x < rc.right && pt.y >= rc.top && pt.y < rc.bottom;
            (ok && !inside, GetForegroundWindow().0 as isize)
        };
        // Gõ chữ cũng trả bàn phím ⇒ bỏ khung chọn.
        if p.state.nav && !navigated {
            p.state.nav = false;
            unsafe {
                let _ = InvalidateRect(Some(p.hwnd), None, false);
            }
        }
        p.watch = (down, if navigated { fg } else { 0 });
        if (down && !was_down && outside) || (navigated && was_fg != 0 && was_fg != fg) {
            keys().release();
            p.state.nav = false;
            unsafe {
                let _ = KillTimer(Some(p.hwnd), TIMER_KEYS);
                let _ = InvalidateRect(Some(p.hwnd), None, false);
            }
        }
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
                BROWSER_WIDTH,
                BROWSER_HEIGHT,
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
        if textvn_win_ui::sys::keep_unminimized(hwnd, msg, wparam) {
            return LRESULT(0);
        }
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
                hide(hwnd);
                LRESULT(0)
            }
            WM_PANEL_KEY => {
                let mut picked = None;
                POPUP.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let (Some(p), Some(key)) = (slot.as_mut(), PANEL_KEYS.get(wparam.0)) else {
                        return;
                    };
                    match p.state.handle_key(*key) {
                        PickerOutcome::Commit(g) => {
                            picked = Some(g);
                            hide(hwnd);
                        }
                        PickerOutcome::Closed => hide(hwnd),
                        PickerOutcome::Redraw => {
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                        PickerOutcome::NotOpen => {}
                    }
                });
                if let Some(glyph) = picked {
                    inject_unicode_emoji(glyph);
                }
                LRESULT(0)
            }
            WM_TIMER if wparam.0 == TIMER_KEYS => {
                POPUP.with(|cell| {
                    if let Some(p) = cell.borrow_mut().as_mut() {
                        watch_outside(p);
                    }
                });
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
                POPUP.with(|cell| {
                    if let Some(p) = cell.borrow_mut().as_mut() {
                        let before = p.state.picker.scroll_row();
                        let rows = p.wheel.add(delta);
                        p.state.scroll_by(rows as i32);
                        if p.state.picker.scroll_row() != before {
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                });
                LRESULT(0)
            }
            WM_TILES_READY => {
                POPUP.with(|cell| {
                    if let Some(p) = cell.borrow().as_ref() {
                        if let Some(d) = p.d2d.as_ref() {
                            if p.pool.collect(&d.rt, &mut p.tiles.borrow_mut()) > 0 {
                                let _ = InvalidateRect(Some(hwnd), None, false);
                            }
                        }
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
                                hide(hwnd);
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
            // Đích vẽ D2D lỗi ⇒ bỏ ô cũ, lần sau dựng lại.
            p.tiles.borrow_mut().clear();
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
        paint_detail_gdi(hdc, dpi, &p.state);
        paint_footer_browser_gdi(hdc, dpi);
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
        brand::draw_gdi(
            hdc,
            k(PAD_X),
            k(fy + (BROWSER_FOOTER_H - brand::SIZE) / 2),
            dpi,
            [0x1E, 0x20, 0x26],
        );
        let font = gdi_font(11, dpi, w!("Segoe UI"));
        let old = SelectObject(hdc, font.into());
        let mut u = encode_emoji_utf16(&footer_usage_text());
        let mut cell = RECT {
            left: k(FOOTER_TEXT_X),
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

    /// Nền, viền, tab nhóm và lưới emoji. Gọi giữa `BeginDraw`/`EndDraw`; emoji chỉ dán từ kho (EMO-01).
    unsafe fn draw_grid(
        d2d: &D2d,
        state: &TrayEmojiState,
        tiles: &mut TileCache<Tile>,
        b: &Brushes,
    ) {
        let (cols, rows, width, height) = state.grid_geometry_pub();
        let brt = &d2d.rt;
        brt.Clear(Some(&rgba(30, 32, 38, 1.0)));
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
            &b.border,
            1.0,
            None,
        );
        let tab_w = (width - PAD_X - PAD_X) as f32 / CATEGORY_TABS.len() as f32;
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
                    &b.accent,
                );
                brt.FillRectangle(
                    &D2D_RECT_F {
                        left: tr.left + 8.0,
                        top: tr.bottom - 3.0,
                        right: tr.right - 8.0,
                        bottom: tr.bottom - 1.0,
                    },
                    &b.link,
                );
            }
            draw_tile(
                brt,
                tiles,
                &TileKey::new(icon, TAB_TILE),
                &centered(&tr, TAB_TILE),
                &b.placeholder,
                (&d2d.emoji_fmt, &b.text),
            );
        }
        let start = state.picker.scroll_row() * cols;
        for row in 0..rows {
            for col in 0..cols {
                let Some(it) = state.picker.items().get(start + row * cols + col) else {
                    break;
                };
                draw_tile(
                    brt,
                    tiles,
                    &TileKey::new(it.glyph, GRID_TILE),
                    &cell_rect(row, col),
                    &b.placeholder,
                    (&d2d.emoji_fmt, &b.text),
                );
            }
        }
        // Đường kẻ trên footer (+ trên dòng chú thích ở bảng đầy đủ).
        let fy = (height - BROWSER_FOOTER_H) as f32;
        brt.FillRectangle(
            &D2D_RECT_F {
                left: PAD_X as f32,
                top: fy,
                right: (width - PAD_X) as f32,
                bottom: fy + 1.0,
            },
            &b.border,
        );
    }

    /// Ô `spec` canh giữa vùng `r`.
    fn centered(r: &D2D_RECT_F, spec: TileSpec) -> D2D_RECT_F {
        let (w, h) = (f32::from(spec.w), f32::from(spec.h));
        let left = (r.left + r.right - w) / 2.0;
        let top = (r.top + r.bottom - h) / 2.0;
        D2D_RECT_F {
            left,
            top,
            right: left + w,
            bottom: top + h,
        }
    }

    struct Brushes {
        border: ID2D1SolidColorBrush,
        accent: ID2D1SolidColorBrush,
        link: ID2D1SolidColorBrush,
        text: ID2D1SolidColorBrush,
        muted: ID2D1SolidColorBrush,
        hover: ID2D1SolidColorBrush,
        placeholder: ID2D1SolidColorBrush,
    }

    impl Brushes {
        unsafe fn new(rt: &ID2D1DCRenderTarget) -> windows::core::Result<Self> {
            let mk = |c: D2D1_COLOR_F| rt.CreateSolidColorBrush(&c, None);
            Ok(Self {
                border: mk(rgba(62, 66, 78, 1.0))?,
                accent: mk(rgba(56, 132, 244, 0.35))?,
                link: mk(rgba(88, 166, 255, 1.0))?,
                text: mk(rgba(238, 241, 246, 1.0))?,
                muted: mk(rgba(154, 162, 178, 1.0))?,
                hover: mk(rgba(255, 255, 255, 0.14))?,
                placeholder: mk(rgba(255, 255, 255, 0.05))?,
            })
        }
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
        let b = Brushes::new(&d2d.rt)?;
        let mut tiles = p.tiles.borrow_mut();
        tiles.begin_frame(dpi as u32);
        let (visible, ahead) = state.tile_keys();
        let missing = tiles.plan(&visible, &ahead);
        if !missing.is_empty() {
            p.pool.request(p.hwnd, WM_TILES_READY, dpi as u32, missing);
        }
        d2d.rt.BeginDraw();
        draw_grid(d2d, state, &mut tiles, &b);
        let (cols, rows, width, height) = state.grid_geometry_pub();
        // EMO-03: ô đang chọn bằng phím (chỉ tô khi Enter sẽ chèn đúng ô đó).
        if state.nav {
            let start = state.picker.scroll_row() * cols;
            let sel = state.picker.selected();
            if sel >= start && (sel - start) / cols.max(1) < rows {
                let rel = sel - start;
                let shape = D2D1_ROUNDED_RECT {
                    rect: cell_rect(rel / cols, rel % cols),
                    radiusX: 6.0,
                    radiusY: 6.0,
                };
                d2d.rt.DrawRoundedRectangle(&shape, &b.link, 2.0, None);
            }
        }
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
                    &b.hover,
                );
            }
        }
        // QA-106: dòng chú thích hết bề rộng dưới lưới.
        if let Some(e) = state.detail_entry() {
            draw_tile(
                &d2d.rt,
                &mut tiles,
                &TileKey::new(e.glyph, DETAIL_TILE),
                &D2D_RECT_F {
                    left: PAD_X as f32,
                    top: DETAIL_TOP as f32,
                    right: PAD_X as f32 + f32::from(DETAIL_TILE.w),
                    bottom: (DETAIL_TOP + DETAIL_H) as f32,
                },
                &b.placeholder,
                (&d2d.emoji_fmt, &b.text),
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
                &b.text,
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
                &b.muted,
                D2D1_DRAW_TEXT_OPTIONS_CLIP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        let fy = (height - BROWSER_FOOTER_H) as f32;
        // BRAND-1: biểu tượng TextVN mờ ở dưới cùng bảng.
        brand::draw_d2d(
            &d2d.rt,
            PAD_X as f32,
            fy + (BROWSER_FOOTER_H - brand::SIZE) as f32 / 2.0,
            dpi,
        );
        d2d.rt.DrawText(
            &encode_emoji_utf16(&footer_usage_text()),
            &d2d.footer_fmt,
            &D2D_RECT_F {
                left: FOOTER_TEXT_X as f32,
                top: fy + 2.0,
                right: (width - PAD_X - DOC_BTN_W - 6) as f32,
                bottom: height as f32 - 2.0,
            },
            &b.muted,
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
            &b.link,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        d2d.rt.EndDraw(None, None)
    }

    /// Đo bảng emoji khay trên máy thật: `cargo test --release -p textvn-tray do_bang_emoji -- --ignored --nocapture`.
    #[cfg(test)]
    #[test]
    #[ignore = "đo hiệu năng — cần màn hình"]
    fn do_bang_emoji_khay() {
        use std::time::Instant;
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
        unsafe {
            let t = Instant::now();
            let hwnd = create_window().expect("window");
            println!("tray create_window {:.2} ms", ms(t));
            let t = Instant::now();
            let d2d = D2d::new();
            println!("tray D2d::new ok={} {:.2} ms", d2d.is_some(), ms(t));
            let t = Instant::now();
            let mut state = TrayEmojiState::default();
            state.open_browser();
            println!("tray open_browser {:.3} ms", ms(t));
            let mut p = PopupSlot {
                hwnd,
                state,
                d2d,
                tiles: RefCell::new(TileCache::new(TILE_CACHE_BYTES)),
                pool: TilePool::default(),
                wheel: WheelRows::default(),
                watch: (false, 0),
            };
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                BROWSER_WIDTH,
                BROWSER_HEIGHT,
                SWP_NOACTIVATE,
            );
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let hdc = windows::Win32::Graphics::Gdi::GetDC(Some(hwnd));
            for (cat, _) in CATEGORY_TABS.iter() {
                let t = Instant::now();
                p.state.switch_category(*cat);
                let sw = ms(t);
                let t = Instant::now();
                paint(hwnd, hdc, &p);
                let first = ms(t);
                // Chờ luồng nền dựng đủ trang đang thấy.
                let full = loop {
                    {
                        let mut tiles = p.tiles.borrow_mut();
                        p.pool.collect(&p.d2d.as_ref().unwrap().rt, &mut tiles);
                        if tiles.plan(&p.state.tile_keys().0, &[]).is_empty() {
                            break ms(t);
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_millis(1));
                };
                let mut scroll = Vec::new();
                for _ in 0..12 {
                    p.state.scroll_by(2);
                    let t = Instant::now();
                    paint(hwnd, hdc, &p);
                    scroll.push(ms(t));
                }
                let mut hover = Vec::new();
                for i in 0..20 {
                    p.state.hovered = Some(p.state.picker.first_visible() + i);
                    let t = Instant::now();
                    paint(hwnd, hdc, &p);
                    hover.push(ms(t));
                }
                scroll.sort_by(f64::total_cmp);
                hover.sort_by(f64::total_cmp);
                println!(
                    "tray cat={cat} switch={sw:.3} first={first:.2} du_hinh={full:.0} scroll p50={:.2} max={:.2} hover p50={:.2} max={:.2}",
                    scroll[6], scroll[11], hover[10], hover[19]
                );
            }
            // Người dùng thật: mở bảng, chờ dựng nền xong, rồi click lần lượt từng tab (kho mới).
            *p.tiles.borrow_mut() = TileCache::new(TILE_CACHE_BYTES);
            p.state.open_browser();
            let t = Instant::now();
            paint(hwnd, hdc, &p);
            loop {
                let mut tiles = p.tiles.borrow_mut();
                p.pool.collect(&p.d2d.as_ref().unwrap().rt, &mut tiles);
                let (v, a) = p.state.tile_keys();
                if tiles.plan(&v, &a).is_empty() {
                    break;
                }
                drop(tiles);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            println!("tray dung san moi nhom {:.0} ms", ms(t));
            for (cat, _) in CATEGORY_TABS.iter().skip(1) {
                let t = Instant::now();
                p.state.switch_category(*cat);
                let missing = {
                    let mut tiles = p.tiles.borrow_mut();
                    tiles.plan(&p.state.tile_keys().0, &[]).len()
                };
                paint(hwnd, hdc, &p);
                println!("tray click tab={cat} {:.2} ms, thieu {missing} o", ms(t));
            }
            windows::Win32::Graphics::Gdi::ReleaseDC(Some(hwnd), hdc);
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
        }
    }
}

#[cfg(windows)]
pub use win::{panel_key, release_tray_emoji_popup, toggle_tray_emoji_popup};
#[cfg(windows)]
pub(crate) use win::{snapshot_open_browser_at, snapshot_popup_hwnd, snapshot_select_tab};

#[cfg(not(windows))]
pub fn toggle_tray_emoji_popup() {}

#[cfg(test)]
mod tests {
    use super::*;
    use textvn_win_ui::tiles::TileCache;

    /// E210: mở bảng là dựng sẵn trang đầu của mọi nhóm trong trần bộ nhớ ở 200 % ⇒ click tab không phải chờ;
    /// trang đầu tính sẵn phải khớp đúng trang bộ chọn hiện ra.
    #[test]
    fn e210_dung_san_trang_dau_moi_nhom() {
        let mut st = TrayEmojiState::default();
        st.open_browser();
        let mut cache: TileCache<u8> = TileCache::new(TILE_CACHE_BYTES);
        cache.begin_frame(192);
        let (visible, ahead) = st.tile_keys();
        let planned = cache.plan(&visible, &ahead);
        for (cat, _) in CATEGORY_TABS.iter().skip(1) {
            st.switch_category(*cat);
            let grid = st.tile_keys().0;
            assert!(!grid.is_empty());
            assert!(grid.iter().all(|k| planned.contains(k)), "nhóm {cat}");
        }
    }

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
        st.open_browser();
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

        st.open_browser();
        assert!(!st.picker.items().is_empty());
        // Bố cục tray = lưới BROWSER dùng chung của session (một nguồn số cột/hàng).
        assert_eq!((BROWSER_COLS, BROWSER_ROWS), (10, 7));
    }

    #[test]
    fn e6e_browser_mode_geometry_va_hit_test() {
        let mut st = TrayEmojiState::default();
        st.open_browser();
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
        assert!(matches!(st.hit_test(PAD_X + 2, TABS_TOP + 2), Some(Err(0))));
        // Vùng bấm của tab khớp hình vẽ, tới hết mép phải.
        let tab_w = (BROWSER_WIDTH - PAD_X - PAD_X) as f32 / CATEGORY_TABS.len() as f32;
        for i in 0..CATEGORY_TABS.len() {
            let left = PAD_X as f32 + i as f32 * tab_w;
            for x in [left.ceil() as i32, (left + tab_w).ceil() as i32 - 1] {
                assert_eq!(st.hit_test(x, TABS_TOP + 2), Some(Err(i)), "x={x}");
            }
        }
        assert!(st.hit_test(BROWSER_WIDTH - PAD_X, TABS_TOP + 2).is_none());
        // Nút tài liệu ở footer phải; ngoài footer ⇒ false.
        assert!(st.hit_doc_button(BROWSER_WIDTH - PAD_X - 10, BROWSER_HEIGHT - 4));
        assert!(!st.hit_doc_button(BROWSER_WIDTH - PAD_X - 10, 10));
        // Biên: ngoài cửa sổ (trái nút, trên footer) ⇒ không phải nút tài liệu.
        assert!(!st.hit_doc_button(PAD_X, BROWSER_HEIGHT - 4));
        assert!(!st.hit_doc_button(BROWSER_WIDTH + 1, BROWSER_HEIGHT - 4));
    }

    /// AUDIT-108 mục D (âm): chế độ "bảng nhẹ 8×5" đã gỡ hẳn khỏi khay — không còn hằng, trường hay
    /// nhánh vẽ riêng cho nó (khay chỉ có Bảng Emoji đầy đủ; mã chết dễ làm lệch hình học hai chế độ).
    #[test]
    fn audit108_d_khay_khong_con_che_do_luoi_nhe() {
        let src = include_str!("emoji_popup.rs");
        let banned = [
            concat!("GRID", "_COLS"),
            concat!("GRID_VISIBLE", "_ROWS"),
            concat!("POPUP", "_WIDTH"),
            concat!("POPUP", "_HEIGHT"),
            concat!("FOOTER", "_HEIGHT"),
            concat!("PickerLayout::", "GRID"),
            concat!("state", ".browser"),
            concat!("EMOJI_FOOTER", "_CLICK"),
        ];
        // Bỏ phần test (chứa chính các chuỗi cấm ở dạng ghép) khi đếm.
        let prod = &src[..src
            .find(
                "#[cfg(test)]
mod tests",
            )
            .unwrap()];
        for b in banned {
            assert!(!prod.contains(b), "light grid mode leftovers: {b}");
        }
        // Dương: mọi lần mở đều là kích thước Bảng đầy đủ.
        let mut st = TrayEmojiState::default();
        st.open_browser();
        assert_eq!(st.popup_size(), (BROWSER_WIDTH, BROWSER_HEIGHT));
        assert_eq!(
            st.grid_geometry_pub(),
            (BROWSER_COLS, BROWSER_ROWS, BROWSER_WIDTH, BROWSER_HEIGHT)
        );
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

    /// QA-106 (hiệu năng) + E210: rê chuột không cần dựng lại ô lưới nào (chỉ thêm emoji lớn của ô đang trỏ);
    /// cuộn trong phần dựng trước chỉ dùng ô đã có; đổi nhóm mới cần ô mới.
    #[test]
    fn qa106_khoa_anh_luoi_chi_doi_khi_noi_dung_doi() {
        let mut st = TrayEmojiState::default();
        st.open_browser();
        st.switch_category(1);
        let mut c: TileCache<()> = TileCache::new(16 * 1024 * 1024);
        let mut frame = |st: &TrayEmojiState| {
            c.begin_frame(192);
            let (v, a) = st.tile_keys();
            let miss = c.plan(&v, &a);
            for k in &miss {
                c.insert(k.clone(), 192, ());
            }
            (miss, v)
        };
        let (first, visible) = frame(&st);
        // Dương: trang đang thấy đứng đầu hàng đợi.
        assert_eq!(first[..70], visible[..70]);
        assert!(frame(&st).0.is_empty(), "vẽ lại không dựng gì thêm");
        st.hovered = Some(5);
        let (hover, _) = frame(&st);
        assert_eq!(hover.len(), 1, "rê chuột không được dựng lại lưới");
        assert_eq!(hover[0].spec, DETAIL_TILE);
        st.hovered = None;
        st.scroll_by(2);
        let (scroll, visible) = frame(&st);
        assert!(
            scroll.iter().all(|k| !visible.contains(k)),
            "cuộn: mọi ô đang thấy đã dựng trước"
        );
        st.switch_category(2);
        assert!(!frame(&st).0.is_empty(), "đổi nhóm cần ô mới");
    }

    /// E210 (EMO-01) gate: hàm vẽ của hai bảng không tự dựng emoji lưới (chỉ `draw_tile`) và con lăn đi qua
    /// `WheelRows`.
    #[test]
    fn e210_lan_ve_khong_dung_emoji() {
        for (name, src, from, to) in [
            (
                "tray",
                include_str!("emoji_popup.rs"),
                "unsafe fn draw_grid(",
                "mod tests {",
            ),
            (
                "tsf",
                include_str!("../../adapters/windows-tsf/src/emoji_picker.rs"),
                "unsafe fn paint_d2d(",
                "unsafe fn paint_gdi_fallback(",
            ),
        ] {
            let prod = &src[..src.find("mod tests {").unwrap()];
            let rest = &src[src.find(from).unwrap()..];
            let paint = &rest[..rest.find(to).unwrap()];
            assert!(paint.contains("draw_tile("), "{name}");
            for bad in ["encode_emoji_utf16(it.glyph)", "to_utf16(&item.glyph)"] {
                assert!(!paint.contains(bad), "{name}: {bad}");
            }
            assert!(!prod.contains("if delta > 0 { -2 }"), "{name}: con lăn");
            assert!(prod.contains("wheel.add("), "{name}: con lăn");
        }
    }
}
