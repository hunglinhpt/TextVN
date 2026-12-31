// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng chọn Emoji nhẹ phong cách Windows 11 / MS Teams / iOS cho TextVN TSF (P12).
//!
//! Thiết kế siêu nhẹ & không cướp focus:
//! - Cửa sổ `WS_POPUP` + `WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` (mọi click
//!   trả `MA_NOACTIVATE`, `WM_GETOBJECT => 0` tránh treo UIA/screen reader).
//! - Vẽ emoji màu thật qua Direct2D + DirectWrite (`D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT`
//!   với font `Segoe UI Emoji`), tự động fallback sang GDI nếu môi trường không có D2D.
//! - Bo góc chuẩn Fluent qua DWM (`DWMWCP_ROUND`).
//! - Điều khiển hoàn toàn bằng bàn phím (gõ lọc trực tiếp không mất focus app, mũi tên `←↑↓→`,
//!   `Tab`/`Shift+Tab` chuyển nhóm, `Enter` chèn, `Esc` đóng) hoặc chuột (click + cuộn bánh xe).
//! - G8: không bao giờ ghi log query tìm kiếm hay emoji người dùng chọn.

use textvn_win_ui::tiles::{TileKey, TileSpec};

/// 8 nhóm hiển thị giống iOS / MS Teams / Windows Emoji Panel: `(id nhóm, biểu tượng, nhãn)` — biểu tượng và nhãn
/// sinh từ `data/ui/strings.toml` (`emoji_category_icons` / `emoji_category_labels`), cùng nguồn khay, macOS, Linux.
pub const CATEGORY_TABS: [(u8, &str, &str);
    crate::ui_strings_generated::EMOJI_CATEGORY_ICONS.len()] = {
    use crate::ui_strings_generated as ui;
    let mut tabs = [(0u8, "", ""); ui::EMOJI_CATEGORY_ICONS.len()];
    let mut i = 0;
    while i < tabs.len() {
        tabs[i] = (
            i as u8,
            ui::EMOJI_CATEGORY_ICONS[i],
            ui::EMOJI_CATEGORY_LABELS[i],
        );
        i += 1;
    }
    tabs
};
const _: () = assert!(
    crate::ui_strings_generated::EMOJI_CATEGORY_LABELS.len()
        == crate::ui_strings_generated::EMOJI_CATEGORY_ICONS.len()
);

pub const GRID_COLS: usize = 8;
pub const GRID_VISIBLE_ROWS: usize = 5;
pub const POPUP_WIDTH: i32 = 332;
pub const POPUP_HEIGHT: i32 = 318;
pub const HEADER_HEIGHT: i32 = 40;
pub const TABS_HEIGHT: i32 = 34;
pub const FOOTER_HEIGHT: i32 = 28;
pub const PAD_X: i32 = 10;
pub const CELL_W: i32 = 39;
pub const CELL_H: i32 = 42;
pub const GRID_TOP: i32 = HEADER_HEIGHT + TABS_HEIGHT + 4;
/// Ô trang đầu của từng nhóm.
fn first_pages() -> &'static [(u8, Vec<TileKey>)] {
    static PAGES: std::sync::OnceLock<Vec<(u8, Vec<TileKey>)>> = std::sync::OnceLock::new();
    PAGES.get_or_init(|| {
        textvn_session::emoji::first_page_glyphs(GRID_COLS * GRID_VISIBLE_ROWS)
            .into_iter()
            .map(|(cat, glyphs)| {
                let keys = glyphs.iter().map(|g| TileKey::new(g, GRID_TILE)).collect();
                (cat, keys)
            })
            .collect()
    })
}

/// Trần bộ nhớ ô emoji của mỗi ứng dụng đã mở bảng: trang đầu của mọi nhóm + trang kế ở 200 %.
pub const TILE_CACHE_BYTES: usize = 9 * 1024 * 1024;

/// Ô emoji của lưới (bằng `CELL_W - 4` × `CELL_H - 4`).
pub const GRID_TILE: TileSpec = TileSpec {
    font: 22,
    w: CELL_W as u16 - 4,
    h: CELL_H as u16 - 4,
};
/// Biểu tượng tab nhóm.
pub const TAB_TILE: TileSpec = TileSpec {
    font: 15,
    w: 26,
    h: 26,
};

/// Một mục emoji đã parse từ kết quả TSV của `ime_emoji_search`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmojiItem {
    pub glyph: String,
    pub shortcode: String,
    pub category: u8,
}

/// Parse chuỗi `glyph\tshortcode\tcategory\n` từ FFI `ime_emoji_search`.
pub fn parse_emoji_tsv(tsv: &str) -> Vec<EmojiItem> {
    let mut out = Vec::new();
    for line in tsv.lines() {
        let mut parts = line.split('\t');
        let Some(glyph) = parts.next() else { continue };
        let Some(shortcode) = parts.next() else {
            continue;
        };
        let category = parts.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(1);
        if !glyph.is_empty() && !shortcode.is_empty() {
            out.push(EmojiItem {
                glyph: glyph.to_string(),
                shortcode: shortcode.to_string(),
                category,
            });
        }
    }
    out
}

/// Kết quả xử lý 1 phím khi Emoji Picker đang mở.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerKeyAction {
    /// Chỉ cập nhật lại giao diện / truy vấn.
    Redraw,
    /// Query hoặc category vừa đổi — caller cần truy vấn lại `ime_emoji_search`.
    Reload,
    /// Người dùng chọn chèn emoji (glyph UTF-8).
    Commit(String),
    /// Đóng bảng chọn.
    Close,
}

/// Kết quả hit-test chuột trên cửa sổ Emoji Picker (tọa độ client logic).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerHit {
    None,
    Tab(usize),
    Cell(usize),
}

/// Trạng thái thuần của Emoji Picker (test được đầy đủ không cần Win32).
#[derive(Debug, Clone, Default)]
pub struct EmojiPickerState {
    pub visible: bool,
    pub query: String,
    pub category: u8,
    pub items: Vec<EmojiItem>,
    pub selected: usize,
    pub hovered: Option<usize>,
    pub scroll_row: usize,
}

impl EmojiPickerState {
    pub fn open(&mut self) {
        self.visible = true;
        self.query.clear();
        self.category = 0;
        self.selected = 0;
        self.hovered = None;
        self.scroll_row = 0;
    }

    pub fn close(&mut self) {
        self.visible = false;
        self.query.clear();
        self.hovered = None;
        self.scroll_row = 0;
    }

    pub fn set_items(&mut self, items: Vec<EmojiItem>) {
        self.items = items;
        if self.selected >= self.items.len() {
            self.selected = 0;
        }
        self.scroll_row = 0;
        self.hovered = None;
        self.ensure_selected_visible();
    }

    pub fn selected_item(&self) -> Option<&EmojiItem> {
        self.items.get(self.selected)
    }

    pub fn total_rows(&self) -> usize {
        self.items.len().div_ceil(GRID_COLS)
    }

    pub fn max_scroll_row(&self) -> usize {
        self.total_rows().saturating_sub(GRID_VISIBLE_ROWS)
    }

    fn ensure_selected_visible(&mut self) {
        let row = self.selected / GRID_COLS;
        if row < self.scroll_row {
            self.scroll_row = row;
        } else if row >= self.scroll_row + GRID_VISIBLE_ROWS {
            self.scroll_row = row + 1 - GRID_VISIBLE_ROWS;
        }
        if self.scroll_row > self.max_scroll_row() {
            self.scroll_row = self.max_scroll_row();
        }
    }

    pub fn scroll_by(&mut self, delta_rows: i32) {
        let max_r = self.max_scroll_row() as i32;
        let next = (self.scroll_row as i32 + delta_rows).clamp(0, max_r);
        self.scroll_row = next as usize;
    }

    /// E210 (EMO-01): ô emoji lần vẽ cần: (lưới đang thấy + tab; dựng trước: một trang dưới, rồi trang đầu của mọi nhóm
    /// khác — click tab là có đủ hình).
    pub fn tile_keys(&self) -> (Vec<TileKey>, Vec<TileKey>) {
        let page = GRID_COLS * GRID_VISIBLE_ROWS;
        let start = self.scroll_row * GRID_COLS;
        let slice = |from: usize| {
            self.items
                .iter()
                .skip(from)
                .take(page)
                .map(|e| TileKey::new(&e.glyph, GRID_TILE))
        };
        let visible = slice(start)
            .chain(
                CATEGORY_TABS
                    .iter()
                    .map(|(_, icon, _)| TileKey::new(icon, TAB_TILE)),
            )
            .collect();
        let ahead = slice(start + page)
            .chain(
                first_pages()
                    .iter()
                    .filter(|(cat, _)| *cat != self.category)
                    .flat_map(|(_, keys)| keys.iter().cloned()),
            )
            .collect();
        (visible, ahead)
    }

    pub fn switch_category(&mut self, cat: u8) {
        self.category = cat;
        self.query.clear();
        self.selected = 0;
        self.scroll_row = 0;
        self.hovered = None;
    }

    pub fn cycle_category(&mut self, backward: bool) {
        let cur = CATEGORY_TABS
            .iter()
            .position(|&(id, _, _)| id == self.category)
            .unwrap_or(0);
        let len = CATEGORY_TABS.len();
        let next = if backward {
            (cur + len - 1) % len
        } else {
            (cur + 1) % len
        };
        self.switch_category(CATEGORY_TABS[next].0);
    }

    /// Xử lý phím khi bảng đang mở (VK chuẩn Windows).
    pub fn on_key(&mut self, vk: u32, ch: Option<char>, shift: bool) -> PickerKeyAction {
        match vk {
            0x1B => {
                // VK_ESCAPE
                self.close();
                PickerKeyAction::Close
            }
            0x0D => {
                // VK_RETURN
                if let Some(item) = self.selected_item() {
                    let glyph = item.glyph.clone();
                    self.close();
                    PickerKeyAction::Commit(glyph)
                } else {
                    self.close();
                    PickerKeyAction::Close
                }
            }
            0x09 => {
                // VK_TAB: đổi nhóm emoji
                self.cycle_category(shift);
                PickerKeyAction::Reload
            }
            0x08 => {
                // VK_BACK
                if self.query.pop().is_some() {
                    self.selected = 0;
                    self.scroll_row = 0;
                    PickerKeyAction::Reload
                } else {
                    PickerKeyAction::Redraw
                }
            }
            0x25 => {
                // VK_LEFT
                if self.selected > 0 {
                    self.selected -= 1;
                    self.ensure_selected_visible();
                }
                PickerKeyAction::Redraw
            }
            0x27 => {
                // VK_RIGHT
                if self.selected + 1 < self.items.len() {
                    self.selected += 1;
                    self.ensure_selected_visible();
                }
                PickerKeyAction::Redraw
            }
            0x26 => {
                // VK_UP
                if self.selected >= GRID_COLS {
                    self.selected -= GRID_COLS;
                    self.ensure_selected_visible();
                }
                PickerKeyAction::Redraw
            }
            0x28 => {
                // VK_DOWN
                if !self.items.is_empty() {
                    let next = (self.selected + GRID_COLS).min(self.items.len() - 1);
                    self.selected = next;
                    self.ensure_selected_visible();
                }
                PickerKeyAction::Redraw
            }
            _ => {
                if let Some(c) = ch {
                    if !c.is_control() && self.query.chars().count() < 32 {
                        self.query.push(c);
                        self.selected = 0;
                        self.scroll_row = 0;
                        return PickerKeyAction::Reload;
                    }
                }
                PickerKeyAction::Redraw
            }
        }
    }

    /// Hit-test tọa độ logic `(x, y)` (tính theo pixel 96 DPI).
    pub fn hit_test(&self, x: i32, y: i32) -> PickerHit {
        if (HEADER_HEIGHT..HEADER_HEIGHT + TABS_HEIGHT).contains(&y)
            && (PAD_X..POPUP_WIDTH - PAD_X).contains(&x)
        {
            let tab_w = (POPUP_WIDTH - 2 * PAD_X) / (CATEGORY_TABS.len() as i32);
            if tab_w > 0 {
                let idx = ((x - PAD_X) / tab_w) as usize;
                if idx < CATEGORY_TABS.len() {
                    return PickerHit::Tab(idx);
                }
            }
        }
        let grid_bottom = GRID_TOP + (GRID_VISIBLE_ROWS as i32) * CELL_H;
        if (GRID_TOP..grid_bottom).contains(&y)
            && (PAD_X..PAD_X + (GRID_COLS as i32) * CELL_W).contains(&x)
        {
            let col = ((x - PAD_X) / CELL_W) as usize;
            let vis_row = ((y - GRID_TOP) / CELL_H) as usize;
            let idx = (self.scroll_row + vis_row) * GRID_COLS + col;
            if idx < self.items.len() {
                return PickerHit::Cell(idx);
            }
        }
        PickerHit::None
    }
}

// =========================================================================
// Win32 Native Floating Popup (Direct2D/DirectWrite Color Emoji + GDI fallback)
// =========================================================================

#[cfg(windows)]
pub(crate) mod win {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;
    use textvn_session::emoji::WheelRows;
    use textvn_win_ui::render::{draw_tile, software_dc_target, SliceRenderer, Tile};
    use textvn_win_ui::sys::{
        dpi_at_anchor, lazy_dwm_round_corners, lazy_dwrite_create_factory, window_dpi_safe,
    };
    use textvn_win_ui::tiles::TileCache;
    use textvn_win_ui::warm;

    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{
        COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
    };
    use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D_RECT_F};
    use windows::Win32::Graphics::Direct2D::{
        ID2D1DCRenderTarget, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        IDWriteTextFormat, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    };

    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
        GetMonitorInfoW, InvalidateRect, MonitorFromPoint, SelectObject, SetBkMode, SetTextColor,
        CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DEFAULT_QUALITY, DT_CENTER, DT_LEFT,
        DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_NORMAL, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        OUT_DEFAULT_PRECIS, PAINTSTRUCT, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, GetCursorPos, GetWindowLongPtrW, KillTimer,
        RegisterClassExW, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, CREATESTRUCTW,
        CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, MA_NOACTIVATE, SWP_NOACTIVATE,
        SW_HIDE, SW_SHOWNOACTIVATE, WM_ERASEBKGND, WM_GETOBJECT, WM_LBUTTONDOWN, WM_MOUSEACTIVATE,
        WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCREATE, WM_PAINT, WM_TIMER, WNDCLASSEXW,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const CLASS_NAME: PCWSTR = w!("TextVNEmojiPickerWnd");

    type ClickCallback = Rc<dyn Fn(PickerClickEvent)>;

    #[derive(Debug, Clone)]
    pub enum PickerClickEvent {
        SwitchTab(u8),
        CommitGlyph(String),
    }

    struct D2dResources {
        rt: ID2D1DCRenderTarget,
        emoji_fmt: IDWriteTextFormat,
        ui_fmt: IDWriteTextFormat,
        small_fmt: IDWriteTextFormat,
    }

    impl D2dResources {
        fn new() -> Option<Self> {
            unsafe {
                let rt = software_dc_target()?;
                let dwrite = lazy_dwrite_create_factory()?;

                let emoji_fmt = dwrite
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

                let ui_fmt = dwrite
                    .CreateTextFormat(
                        w!("Segoe UI"),
                        None,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        13.0,
                        w!(""),
                    )
                    .ok()?;
                let _ = ui_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                let _ = ui_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

                let small_fmt = dwrite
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
                    ui_fmt,
                    small_fmt,
                })
            }
        }
    }

    struct Inner {
        hwnd: HWND,
        state: EmojiPickerState,
        d2d: Option<D2dResources>,
        /// E223: đã thử tạo `d2d` (máy không có D2D thì vẽ GDI luôn, không thử lại).
        d2d_tried: bool,
        on_click: Option<ClickCallback>,
        /// E210 (EMO-01): ô emoji đã dựng; ô thiếu dựng theo lát thời gian ở `TIMER_TILES`, không trong lần vẽ.
        tiles: RefCell<TileCache<Tile>>,
        slice: SliceRenderer,
        wheel: WheelRows,
    }

    /// Hẹn giờ dựng ô emoji còn thiếu.
    const TIMER_TILES: usize = 0x7E1;
    /// E223: hẹn giờ chờ phần vẽ nạp xong ở luồng riêng.
    const TIMER_WARM: usize = 0x7E2;
    /// Mỗi lát dựng tối đa chừng này rồi trả luồng cho ứng dụng.
    const TILE_SLICE: Duration = Duration::from_millis(12);

    impl Inner {
        /// E223: tạo tài nguyên vẽ khi thư viện đã nạp xong ở luồng riêng; `false` = còn phải chờ.
        fn ensure_d2d(&mut self, grace: Duration) -> bool {
            if self.d2d_tried {
                return true;
            }
            if !warm::warm(grace) {
                return false;
            }
            self.d2d_tried = true;
            self.d2d = D2dResources::new();
            true
        }

        /// Ô còn thiếu của lần vẽ này (đang thấy trước, 1 trang dưới sau).
        fn missing_tiles(&self) -> Vec<TileKey> {
            let (visible, ahead) = self.state.tile_keys();
            self.tiles
                .try_borrow_mut()
                .map(|mut t| t.plan(&visible, &ahead))
                .unwrap_or_default()
        }
    }

    /// Quản lý vòng đời cửa sổ Emoji Picker cho 1 luồng UI TSF.
    pub struct EmojiPicker {
        inner: Rc<RefCell<Inner>>,
    }

    impl Default for EmojiPicker {
        fn default() -> Self {
            Self::new()
        }
    }

    impl EmojiPicker {
        pub fn new() -> Self {
            Self {
                inner: Rc::new(RefCell::new(Inner {
                    hwnd: HWND::default(),
                    state: EmojiPickerState::default(),
                    d2d: None,
                    d2d_tried: false,
                    on_click: None,
                    tiles: RefCell::new(TileCache::new(TILE_CACHE_BYTES)),
                    slice: SliceRenderer::default(),
                    wheel: WheelRows::default(),
                })),
            }
        }

        pub fn set_click_handler<F: Fn(PickerClickEvent) + 'static>(&self, f: F) {
            if let Ok(mut inner) = self.inner.try_borrow_mut() {
                inner.on_click = Some(Rc::new(f));
            }
        }

        pub fn is_visible(&self) -> bool {
            self.inner
                .try_borrow()
                .map(|i| i.state.visible)
                .unwrap_or(false)
        }

        pub fn query_and_category(&self) -> (String, u8) {
            self.inner
                .try_borrow()
                .map(|i| (i.state.query.clone(), i.state.category))
                .unwrap_or_else(|_| (String::new(), 0))
        }

        pub fn show(&self, anchor: Option<(i32, i32, i32)>, items: Vec<EmojiItem>) {
            let Ok(mut inner) = self.inner.try_borrow_mut() else {
                return;
            };
            if inner.hwnd.is_invalid() {
                let raw = Rc::as_ptr(&self.inner) as isize;
                if let Some(hwnd) = create_popup_window(raw) {
                    inner.hwnd = hwnd;
                } else {
                    return;
                }
            }
            inner.state.open();
            inner.state.set_items(items);

            let hwnd = inner.hwnd;
            if !inner.ensure_d2d(warm::GRACE) {
                unsafe {
                    let _ = SetTimer(Some(hwnd), TIMER_WARM, warm::POLL_MS, None);
                }
            }
            let (ax, ay_top, ay_bot) = anchor.unwrap_or_else(|| {
                let mut pt = POINT::default();
                unsafe {
                    let _ = GetCursorPos(&mut pt);
                }
                (pt.x, pt.y, pt.y + 20)
            });
            let dpi = dpi_at_anchor(hwnd, ax, ay_bot);
            let w_px = (POPUP_WIDTH * dpi) / 96;
            let h_px = (POPUP_HEIGHT * dpi) / 96;
            let (x, y) = clamp_to_monitor(ax, ay_top, ay_bot, w_px, h_px);
            unsafe {
                let _ho = crate::trace::handed_over_scope();
                let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w_px, h_px, SWP_NOACTIVATE);
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }

        pub fn hide(&self) {
            let Ok(mut inner) = self.inner.try_borrow_mut() else {
                return;
            };
            inner.state.close();
            if !inner.hwnd.is_invalid() {
                unsafe {
                    let _ = ShowWindow(inner.hwnd, SW_HIDE);
                }
            }
        }

        pub fn set_items_and_redraw(&self, items: Vec<EmojiItem>) {
            let Ok(mut inner) = self.inner.try_borrow_mut() else {
                return;
            };
            inner.state.set_items(items);
            if !inner.hwnd.is_invalid() && inner.state.visible {
                unsafe {
                    let _ = InvalidateRect(Some(inner.hwnd), None, false);
                }
            }
        }

        pub fn handle_key(&self, vk: u32, ch: Option<char>, shift: bool) -> PickerKeyAction {
            let Ok(mut inner) = self.inner.try_borrow_mut() else {
                return PickerKeyAction::Close;
            };
            let action = inner.state.on_key(vk, ch, shift);
            let hwnd = inner.hwnd;
            match &action {
                PickerKeyAction::Close | PickerKeyAction::Commit(_) => {
                    if !hwnd.is_invalid() {
                        unsafe {
                            let _ = ShowWindow(hwnd, SW_HIDE);
                        }
                    }
                }
                PickerKeyAction::Redraw | PickerKeyAction::Reload => {
                    if !hwnd.is_invalid() {
                        unsafe {
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                }
            }
            action
        }
    }

    /// Trên x86 (32-bit), `SetWindowLongPtrW` alias sang `SetWindowLongW(..., i32)`;
    /// trên x64 (64-bit) nhận `isize`. Tách helper để build sạch cả x86 lẫn x64.
    unsafe fn set_user_data(hwnd: HWND, ptr: isize) {
        #[cfg(target_pointer_width = "64")]
        {
            let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr);
        }
        #[cfg(target_pointer_width = "32")]
        {
            let _ = SetWindowLongPtrW(hwnd, GWLP_USERDATA, ptr as i32);
        }
    }

    impl Drop for EmojiPicker {
        fn drop(&mut self) {
            if let Ok(mut inner) = self.inner.try_borrow_mut() {
                if !inner.hwnd.is_invalid() {
                    let hwnd = inner.hwnd;
                    inner.hwnd = HWND::default();
                    unsafe {
                        set_user_data(hwnd, 0);
                        let _ = DestroyWindow(hwnd);
                    }
                }
            }
        }
    }

    fn clamp_to_monitor(ax: i32, ay_top: i32, ay_bot: i32, w: i32, h: i32) -> (i32, i32) {
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = unsafe {
            let hmon = MonitorFromPoint(POINT { x: ax, y: ay_bot }, MONITOR_DEFAULTTONEAREST);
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
        let mut x = ax;
        if x + w > work.right {
            x = work.right - w - 6;
        }
        if x < work.left {
            x = work.left + 6;
        }
        let y = if ay_bot + 6 + h <= work.bottom {
            ay_bot + 6
        } else if ay_top - 6 - h >= work.top {
            ay_top - 6 - h
        } else {
            (work.bottom - h - 6).max(work.top + 6)
        };
        (x, y)
    }

    fn create_popup_window(user_data: isize) -> Option<HWND> {
        let _ho = crate::trace::handed_over_scope();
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
                Some(user_data as *const std::ffi::c_void),
            )
            .ok()?;
            lazy_dwm_round_corners(hwnd);
            Some(hwnd)
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        // E255: không để panic thoát qua ranh giới Win32 ABI (abort cả tiến trình chủ).
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if textvn_win_ui::sys::keep_unminimized(hwnd, msg, wparam) {
                return LRESULT(0);
            }
            match msg {
                WM_NCCREATE => {
                    let cs = lparam.0 as *const CREATESTRUCTW;
                    if !cs.is_null() {
                        let ptr = (*cs).lpCreateParams as isize;
                        set_user_data(hwnd, ptr);
                    }
                    DefWindowProcW(hwnd, msg, wparam, lparam)
                }
                WM_GETOBJECT => LRESULT(0),
                WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
                WM_ERASEBKGND => LRESULT(1),
                WM_PAINT => {
                    let mut ps = PAINTSTRUCT::default();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<Inner>;
                    if !ptr.is_null() {
                        if let Ok(inner) = (*ptr).try_borrow() {
                            paint_popup(hwnd, hdc, &inner);
                        }
                    }
                    let _ = EndPaint(hwnd, &ps);
                    LRESULT(0)
                }
                WM_MOUSEMOVE => {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<Inner>;
                    if !ptr.is_null() {
                        let dpi = window_dpi_safe(hwnd);
                        let lx = ((lparam.0 as i16) as i32 * 96) / dpi;
                        let ly = (((lparam.0 >> 16) as i16) as i32 * 96) / dpi;
                        if let Ok(mut inner) = (*ptr).try_borrow_mut() {
                            let next = match inner.state.hit_test(lx, ly) {
                                PickerHit::Cell(idx) => Some(idx),
                                _ => None,
                            };
                            if inner.state.hovered != next {
                                inner.state.hovered = next;
                                let _ = InvalidateRect(Some(hwnd), None, false);
                            }
                        }
                    }
                    LRESULT(0)
                }
                WM_MOUSEWHEEL => {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<Inner>;
                    if !ptr.is_null() {
                        let delta = ((wparam.0 >> 16) as i16) as i32;
                        if let Ok(mut inner) = (*ptr).try_borrow_mut() {
                            let before = inner.state.scroll_row;
                            let rows = inner.wheel.add(delta);
                            inner.state.scroll_by(rows as i32);
                            if inner.state.scroll_row != before {
                                let _ = InvalidateRect(Some(hwnd), None, false);
                            }
                        }
                    }
                    LRESULT(0)
                }
                WM_TIMER if wparam.0 == TIMER_WARM => {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<Inner>;
                    if !ptr.is_null() {
                        if let Ok(mut inner) = (*ptr).try_borrow_mut() {
                            // Bảng đã đóng thì thôi: lần mở sau tự kiểm lại.
                            if !inner.state.visible || inner.ensure_d2d(Duration::ZERO) {
                                let _ = KillTimer(Some(hwnd), TIMER_WARM);
                                let _ = InvalidateRect(Some(hwnd), None, false);
                            }
                        }
                    }
                    LRESULT(0)
                }
                WM_TIMER if wparam.0 == TIMER_TILES => {
                    let _ = KillTimer(Some(hwnd), TIMER_TILES);
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<Inner>;
                    if !ptr.is_null() {
                        if let Ok(inner) = (*ptr).try_borrow() {
                            if inner.state.visible && render_slice(&inner) {
                                // Lần vẽ kế tiếp tự hẹn lát sau nếu còn thiếu.
                                let _ = InvalidateRect(Some(hwnd), None, false);
                            }
                        }
                    }
                    LRESULT(0)
                }
                WM_LBUTTONDOWN => {
                    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<Inner>;
                    if !ptr.is_null() {
                        let dpi = window_dpi_safe(hwnd);
                        let lx = ((lparam.0 as i16) as i32 * 96) / dpi;
                        let ly = (((lparam.0 >> 16) as i16) as i32 * 96) / dpi;
                        let mut event: Option<PickerClickEvent> = None;
                        if let Ok(mut inner) = (*ptr).try_borrow_mut() {
                            match inner.state.hit_test(lx, ly) {
                                PickerHit::Tab(idx) => {
                                    let cat = CATEGORY_TABS[idx].0;
                                    inner.state.switch_category(cat);
                                    event = Some(PickerClickEvent::SwitchTab(cat));
                                }
                                PickerHit::Cell(idx) => {
                                    if let Some(item) = inner.state.items.get(idx) {
                                        let glyph = item.glyph.clone();
                                        inner.state.close();
                                        let _ = ShowWindow(hwnd, SW_HIDE);
                                        event = Some(PickerClickEvent::CommitGlyph(glyph));
                                    }
                                }
                                PickerHit::None => {}
                            }
                        }
                        if let Some(ev) = event {
                            // Clone Rc và thả Ref TRƯỚC khi gọi callback để callback có thể
                            // borrow_mut (vd. SwitchTab -> set_items_and_redraw) không bị RefCell conflict.
                            let cb = (*ptr)
                                .try_borrow()
                                .ok()
                                .and_then(|inner| inner.on_click.clone());
                            if let Some(cb) = cb {
                                cb(ev);
                            }
                        }
                    }
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        }))
        .unwrap_or_else(|_| DefWindowProcW(hwnd, msg, wparam, lparam))
    }

    fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a,
        }
    }

    fn to_utf16(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    /// Đo bảng emoji trong ứng dụng: `cargo test --release -p textvn-win-tsf do_bang_emoji -- --ignored --nocapture`.
    #[cfg(test)]
    #[test]
    #[ignore = "đo hiệu năng — cần màn hình"]
    fn do_bang_emoji_tsf() {
        use std::time::Instant;
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
        // 1400 emoji thật liên tiếp từ U+1F300 (crate này không phụ thuộc kho emoji của core).
        let tsv: String = (0..1400u32)
            .filter_map(|i| char::from_u32(0x1F300 + i))
            .map(|c| format!("{c}\tx\t1\n"))
            .collect();
        let picker = EmojiPicker::new();
        let t = Instant::now();
        picker.show(Some((100, 100, 120)), parse_emoji_tsv(&tsv));
        println!("tsf show {:.2} ms", ms(t));
        unsafe {
            let hwnd = picker.inner.borrow().hwnd;
            let hdc = windows::Win32::Graphics::Gdi::GetDC(Some(hwnd));
            let paint = || {
                let t = Instant::now();
                paint_popup(hwnd, hdc, &picker.inner.borrow());
                ms(t)
            };
            let start = Instant::now();
            println!("tsf first paint {:.2} ms", paint());
            let mut slices = Vec::new();
            while !picker.inner.borrow().missing_tiles().is_empty() {
                let t = Instant::now();
                render_slice(&picker.inner.borrow());
                slices.push(ms(t));
            }
            println!(
                "tsf du_hinh {:.0} ms, {} lat, lat dai nhat {:.1} ms",
                ms(start),
                slices.len(),
                slices.iter().copied().fold(0.0, f64::max)
            );
            for cat in 1..8u8 {
                let t = Instant::now();
                let items = textvn_session::emoji::first_page_glyphs(120)
                    .remove(usize::from(cat) - 1)
                    .1
                    .iter()
                    .map(|g| parse_emoji_tsv(&format!("{g}\tx\t1\n")).remove(0))
                    .collect();
                picker.inner.borrow_mut().state.switch_category(cat);
                picker.inner.borrow_mut().state.set_items(items);
                let missing = {
                    let inner = picker.inner.borrow();
                    let keys = inner.state.tile_keys().0;
                    let n = inner.tiles.borrow_mut().plan(&keys, &[]).len();
                    n
                };
                paint();
                println!("tsf click tab={cat} {:.2} ms, thieu {missing} o", ms(t));
            }
            for what in ["hover", "scroll"] {
                let mut v = Vec::new();
                for i in 0..20usize {
                    {
                        let mut inner = picker.inner.borrow_mut();
                        if what == "hover" {
                            inner.state.hovered = Some(i);
                        } else {
                            inner.state.scroll_by(2);
                        }
                    }
                    v.push(paint());
                }
                v.sort_by(f64::total_cmp);
                println!("tsf {what} p50={:.2} max={:.2}", v[10], v[19]);
            }
            windows::Win32::Graphics::Gdi::ReleaseDC(Some(hwnd), hdc);
        }
    }

    unsafe fn paint_popup(hwnd: HWND, hdc: windows::Win32::Graphics::Gdi::HDC, inner: &Inner) {
        let dpi = window_dpi_safe(hwnd);
        let w_px = (POPUP_WIDTH * dpi) / 96;
        let h_px = (POPUP_HEIGHT * dpi) / 96;
        let rc = RECT {
            left: 0,
            top: 0,
            right: w_px,
            bottom: h_px,
        };
        if let Some(d2d) = inner.d2d.as_ref() {
            if let Ok(mut tiles) = inner.tiles.try_borrow_mut() {
                tiles.begin_frame(dpi as u32);
            }
            if paint_d2d(d2d, hdc, &rc, dpi as f32, inner).is_ok() {
                if !inner.missing_tiles().is_empty() {
                    let _ = SetTimer(Some(hwnd), TIMER_TILES, 10, None);
                }
                return;
            }
            if let Ok(mut tiles) = inner.tiles.try_borrow_mut() {
                tiles.clear();
            }
        }
        paint_gdi_fallback(hdc, &rc, dpi, &inner.state, !inner.d2d_tried);
    }

    /// Dựng một lát ô còn thiếu; `true` = có ô mới.
    fn render_slice(inner: &Inner) -> bool {
        let missing = inner.missing_tiles();
        let Some(d2d) = inner.d2d.as_ref() else {
            return false;
        };
        let Ok(mut tiles) = inner.tiles.try_borrow_mut() else {
            return false;
        };
        inner.slice.run(&d2d.rt, &mut tiles, &missing, TILE_SLICE) > 0
    }

    unsafe fn paint_d2d(
        d2d: &D2dResources,
        hdc: windows::Win32::Graphics::Gdi::HDC,
        rc: &RECT,
        dpi: f32,
        inner: &Inner,
    ) -> windows::core::Result<()> {
        let state = &inner.state;
        let Ok(mut tiles) = inner.tiles.try_borrow_mut() else {
            return Ok(());
        };
        d2d.rt.BindDC(hdc, rc)?;
        d2d.rt.SetDpi(dpi, dpi);
        // Cọ tạo TRƯỚC BeginDraw: lỗi `?` sau BeginDraw bỏ quên EndDraw ⇒ mọi lần vẽ sau hỏng.
        let border_brush = d2d.rt.CreateSolidColorBrush(&rgba(62, 66, 78, 1.0), None)?;
        let surface_brush = d2d.rt.CreateSolidColorBrush(&rgba(43, 46, 56, 1.0), None)?;
        let accent_brush = d2d
            .rt
            .CreateSolidColorBrush(&rgba(56, 132, 244, 0.35), None)?;
        let accent_line = d2d
            .rt
            .CreateSolidColorBrush(&rgba(88, 166, 255, 1.0), None)?;
        let hover_brush = d2d
            .rt
            .CreateSolidColorBrush(&rgba(255, 255, 255, 0.10), None)?;
        let text_brush = d2d
            .rt
            .CreateSolidColorBrush(&rgba(238, 241, 246, 1.0), None)?;
        let muted_brush = d2d
            .rt
            .CreateSolidColorBrush(&rgba(154, 162, 178, 1.0), None)?;
        let placeholder = d2d
            .rt
            .CreateSolidColorBrush(&rgba(255, 255, 255, 0.05), None)?;
        d2d.rt.BeginDraw();
        d2d.rt.Clear(Some(&rgba(30, 32, 38, 1.0)));

        // Viền ngoài mảnh.
        d2d.rt.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: 0.5,
                    top: 0.5,
                    right: POPUP_WIDTH as f32 - 0.5,
                    bottom: POPUP_HEIGHT as f32 - 0.5,
                },
                radiusX: 8.0,
                radiusY: 8.0,
            },
            &border_brush,
            1.0,
            None,
        );

        // Thanh tìm kiếm.
        let search_rect = D2D_RECT_F {
            left: PAD_X as f32,
            top: 8.0,
            right: (POPUP_WIDTH - PAD_X) as f32,
            bottom: 34.0,
        };
        d2d.rt.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: search_rect,
                radiusX: 6.0,
                radiusY: 6.0,
            },
            &surface_brush,
        );
        let search_text = if state.query.is_empty() {
            crate::ui_strings_generated::EMOJI_SEARCH_HINT.to_string()
        } else {
            format!("🔍 {}", state.query)
        };
        let search_u16 = to_utf16(&search_text);
        d2d.rt.DrawText(
            &search_u16,
            &d2d.ui_fmt,
            &D2D_RECT_F {
                left: search_rect.left + 8.0,
                top: search_rect.top,
                right: search_rect.right - 8.0,
                bottom: search_rect.bottom,
            },
            if state.query.is_empty() {
                &muted_brush
            } else {
                &text_brush
            },
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
        );

        // Dải 8 tab danh mục.
        let tab_w = (POPUP_WIDTH - 2 * PAD_X) as f32 / CATEGORY_TABS.len() as f32;
        for (i, &(cat_id, icon, _)) in CATEGORY_TABS.iter().enumerate() {
            let x0 = PAD_X as f32 + i as f32 * tab_w;
            let tr = D2D_RECT_F {
                left: x0,
                top: HEADER_HEIGHT as f32,
                right: x0 + tab_w,
                bottom: (HEADER_HEIGHT + TABS_HEIGHT) as f32,
            };
            if state.query.is_empty() && state.category == cat_id {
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
                    &accent_brush,
                );
                d2d.rt.FillRectangle(
                    &D2D_RECT_F {
                        left: tr.left + 8.0,
                        top: tr.bottom - 3.0,
                        right: tr.right - 8.0,
                        bottom: tr.bottom - 1.0,
                    },
                    &accent_line,
                );
            }
            let (tw, th) = (f32::from(TAB_TILE.w), f32::from(TAB_TILE.h));
            let (tl, tt) = (
                (tr.left + tr.right - tw) / 2.0,
                (tr.top + tr.bottom - th) / 2.0,
            );
            draw_tile(
                &d2d.rt,
                &mut tiles,
                &TileKey::new(icon, TAB_TILE),
                &D2D_RECT_F {
                    left: tl,
                    top: tt,
                    right: tl + tw,
                    bottom: tt + th,
                },
                &placeholder,
                (&d2d.emoji_fmt, &text_brush),
            );
        }

        // Lưới 8×5 emoji màu thật.
        let start_idx = state.scroll_row * GRID_COLS;
        for vis_row in 0..GRID_VISIBLE_ROWS {
            for col in 0..GRID_COLS {
                let idx = start_idx + vis_row * GRID_COLS + col;
                let Some(item) = state.items.get(idx) else {
                    break;
                };
                let x0 = (PAD_X + (col as i32) * CELL_W) as f32;
                let y0 = (GRID_TOP + (vis_row as i32) * CELL_H) as f32;
                let cell = D2D_RECT_F {
                    left: x0 + 2.0,
                    top: y0 + 2.0,
                    right: x0 + CELL_W as f32 - 2.0,
                    bottom: y0 + CELL_H as f32 - 2.0,
                };
                if idx == state.selected {
                    d2d.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: cell,
                            radiusX: 6.0,
                            radiusY: 6.0,
                        },
                        &accent_brush,
                    );
                } else if state.hovered == Some(idx) {
                    d2d.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: cell,
                            radiusX: 6.0,
                            radiusY: 6.0,
                        },
                        &hover_brush,
                    );
                }
                draw_tile(
                    &d2d.rt,
                    &mut tiles,
                    &TileKey::new(&item.glyph, GRID_TILE),
                    &cell,
                    &placeholder,
                    (&d2d.emoji_fmt, &text_brush),
                );
            }
        }

        // Thanh chân: shortcode & phím tắt.
        let footer_y = (POPUP_HEIGHT - FOOTER_HEIGHT) as f32;
        d2d.rt.FillRectangle(
            &D2D_RECT_F {
                left: PAD_X as f32,
                top: footer_y,
                right: (POPUP_WIDTH - PAD_X) as f32,
                bottom: footer_y + 1.0,
            },
            &border_brush,
        );
        let active = state
            .hovered
            .and_then(|i| state.items.get(i))
            .or_else(|| state.selected_item());
        let footer_text = match active {
            Some(it) => crate::ui_strings_generated::ui_fmt(
                crate::ui_strings_generated::EMOJI_FOOTER_ITEM,
                &[("code", &it.shortcode)],
            ),
            None => crate::ui_strings_generated::EMOJI_NONE.to_string(),
        };
        let footer_u16 = to_utf16(&footer_text);
        d2d.rt.DrawText(
            &footer_u16,
            &d2d.small_fmt,
            &D2D_RECT_F {
                left: PAD_X as f32,
                top: footer_y + 2.0,
                right: (POPUP_WIDTH - PAD_X) as f32,
                bottom: POPUP_HEIGHT as f32 - 2.0,
            },
            &muted_brush,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
        );

        d2d.rt.EndDraw(None, None)
    }

    unsafe fn paint_gdi_fallback(
        hdc: windows::Win32::Graphics::Gdi::HDC,
        rc: &RECT,
        dpi: i32,
        state: &EmojiPickerState,
        warming: bool,
    ) {
        let bg = CreateSolidBrush(COLORREF(0x0026_201E));
        FillRect(hdc, rc, bg);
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
        let start_idx = state.scroll_row * GRID_COLS;
        for vis_row in 0..GRID_VISIBLE_ROWS {
            for col in 0..GRID_COLS {
                let idx = start_idx + vis_row * GRID_COLS + col;
                let Some(item) = state.items.get(idx) else {
                    break;
                };
                let mut cell = RECT {
                    left: ((PAD_X + (col as i32) * CELL_W) * dpi) / 96,
                    top: ((GRID_TOP + (vis_row as i32) * CELL_H) * dpi) / 96,
                    right: ((PAD_X + ((col + 1) as i32) * CELL_W) * dpi) / 96,
                    bottom: ((GRID_TOP + ((vis_row + 1) as i32) * CELL_H) * dpi) / 96,
                };
                // E223: đang nạp thư viện vẽ thì chỉ khung trống (như ô chưa dựng ở D2D) + nền ô đang chọn.
                if warming {
                    if idx == state.selected {
                        let sel = CreateSolidBrush(COLORREF(0x0074_4928));
                        FillRect(hdc, &cell, sel);
                        let _ = DeleteObject(sel.into());
                    }
                    let (cx, cy) = ((cell.left + cell.right) / 2, (cell.top + cell.bottom) / 2);
                    let r = 10 * dpi / 96;
                    let hole = CreateSolidBrush(COLORREF(0x0031_2B29));
                    let hole_rc = RECT {
                        left: cx - r,
                        top: cy - r,
                        right: cx + r,
                        bottom: cy + r,
                    };
                    FillRect(hdc, &hole_rc, hole);
                    let _ = DeleteObject(hole.into());
                    continue;
                }
                let mut u16s = to_utf16(&item.glyph);
                let _ = DrawTextW(
                    hdc,
                    &mut u16s,
                    &mut cell,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
            }
        }
        let mut hdr = RECT {
            left: (PAD_X * dpi) / 96,
            top: (8 * dpi) / 96,
            right: ((POPUP_WIDTH - PAD_X) * dpi) / 96,
            bottom: (34 * dpi) / 96,
        };
        if warming {
            let _ = SetTextColor(hdc, COLORREF(0x00B2_A29A));
        }
        let mut q = to_utf16(if state.query.is_empty() {
            if warming {
                crate::ui_strings_generated::EMOJI_SEARCH_HINT
            } else {
                crate::ui_strings_generated::EMOJI_SEARCH_IDLE_WIN
            }
        } else {
            &state.query
        });
        let _ = DrawTextW(hdc, &mut q, &mut hdr, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let _ = SelectObject(hdc, old);
        let _ = DeleteObject(font.into());
    }

    pub use PickerClickEvent as ClickEvent;
}

#[cfg(windows)]
pub use win::{ClickEvent, EmojiPicker};

#[cfg(test)]
mod tests {
    use super::*;

    /// E210: mở bảng là dựng sẵn trang đầu của mọi nhóm trong trần bộ nhớ ở 200 % ⇒ click tab không phải chờ;
    /// trang tính sẵn phải khớp trang engine trả về.
    #[test]
    fn e210_dung_san_trang_dau_moi_nhom() {
        let engine = crate::EngineSession::new().expect("engine");
        let mut st = EmojiPickerState::default();
        st.open();
        let mut cache: textvn_win_ui::tiles::TileCache<u8> =
            textvn_win_ui::tiles::TileCache::new(TILE_CACHE_BYTES);
        cache.begin_frame(192);
        let (visible, ahead) = st.tile_keys();
        let planned = cache.plan(&visible, &ahead);
        for (cat, _, _) in CATEGORY_TABS.iter().skip(1) {
            let page = engine.emoji_search("", *cat, 120);
            assert!(!page.is_empty());
            for e in page.iter().take(GRID_COLS * GRID_VISIBLE_ROWS) {
                assert!(
                    planned.contains(&TileKey::new(&e.glyph, GRID_TILE)),
                    "nhóm {cat}"
                );
            }
        }
    }

    /// E158 (QA-107 #1) gate: mọi bảng nổi của bộ gõ đo DPI TẠI ĐIỂM NEO trước khi đặt kích thước — đo theo
    /// màn hình cửa sổ đang đứng làm bảng to/nhỏ gấp đôi trên hai màn hình khác tỉ lệ.
    /// Dương: cả 3 đường `show` gọi `dpi_at_anchor` trước `SetWindowPos`; âm: đoạn trước đó không đọc
    /// `window_dpi_safe(hwnd)` để tính kích thước; biên: mẫu tìm là duy nhất (không trúng bản rỗng non-Windows).
    #[test]
    fn e158_bang_noi_do_dpi_tai_diem_neo() {
        for (name, src, start) in [
            (
                "emoji_inline.rs",
                include_str!("emoji_inline.rs"),
                concat!("fn show_at(hwnd: HWND, view: &Inline", "EmojiView"),
            ),
            (
                "emoji_picker.rs",
                include_str!("emoji_picker.rs"),
                concat!("pub fn show(&self, anchor: ", "Option<(i32, i32, i32)>"),
            ),
            (
                "overlay.rs",
                include_str!("overlay.rs"),
                concat!("pub fn show(&self, view: &Overlay", "View"),
            ),
        ] {
            assert_eq!(
                src.matches(start).count(),
                1,
                "{name}: mẫu `{start}` phải duy nhất"
            );
            let body = &src[src.find(start).unwrap()..];
            let set = body
                .find("SetWindowPos(")
                .unwrap_or_else(|| panic!("{name}: show không đặt kích thước"));
            let before = &body[..set];
            assert!(
                before.contains("dpi_at_anchor("),
                "{name}: show phải đo DPI tại điểm neo"
            );
            assert!(
                !before.contains("window_dpi_safe(hwnd)"),
                "{name}: show tính kích thước theo DPI màn hình cũ"
            );
        }
    }

    fn sample_items(n: usize) -> Vec<EmojiItem> {
        (0..n)
            .map(|i| EmojiItem {
                glyph: format!("😀{i}"),
                shortcode: format!("e{i}"),
                category: 1,
            })
            .collect()
    }

    #[test]
    fn parse_tsv_handles_valid_and_malformed_lines() {
        let items = parse_emoji_tsv("🔥\tfire\t3\n🚀\trocket\t7\nbadline\n\t\t\n");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].glyph, "🔥");
        assert_eq!(items[0].shortcode, "fire");
        assert_eq!(items[0].category, 3);
        assert_eq!(items[1].glyph, "🚀");
    }

    #[test]
    fn keyboard_navigation_scrolling_search_and_commit() {
        let mut st = EmojiPickerState::default();
        st.open();
        st.set_items(sample_items(50));
        assert!(st.visible);
        assert_eq!(st.selected, 0);

        // Đi xuống 5 hàng (selected = 40) → scroll_row tự dịch xuống 1.
        for _ in 0..5 {
            assert_eq!(st.on_key(0x28, None, false), PickerKeyAction::Redraw);
        }
        assert_eq!(st.selected, 40);
        assert_eq!(st.scroll_row, 1);

        // Sang phải 1 ô, rồi Enter → Commit đúng mục 41 và đóng.
        assert_eq!(st.on_key(0x27, None, false), PickerKeyAction::Redraw);
        assert_eq!(
            st.on_key(0x0D, None, false),
            PickerKeyAction::Commit("😀41".to_string())
        );
        assert!(!st.visible);

        // Mở lại, gõ tìm kiếm 'f','i', Backspace, Tab đổi nhóm, Esc đóng.
        st.open();
        st.set_items(sample_items(10));
        assert_eq!(st.on_key(0x46, Some('f'), false), PickerKeyAction::Reload);
        assert_eq!(st.query, "f");
        assert_eq!(st.on_key(0x08, None, false), PickerKeyAction::Reload);
        assert_eq!(st.query, "");
        assert_eq!(st.on_key(0x09, None, false), PickerKeyAction::Reload);
        assert_eq!(st.category, 1);
        assert_eq!(st.on_key(0x1B, None, false), PickerKeyAction::Close);
        assert!(!st.visible);
    }

    #[test]
    fn hit_test_tabs_and_grid_cells() {
        let mut st = EmojiPickerState::default();
        st.open();
        st.set_items(sample_items(20));
        assert_eq!(
            st.hit_test(PAD_X + 5, HEADER_HEIGHT + 10),
            PickerHit::Tab(0)
        );
        assert_eq!(st.hit_test(PAD_X + 5, GRID_TOP + 5), PickerHit::Cell(0));
        assert_eq!(
            st.hit_test(PAD_X + CELL_W + 5, GRID_TOP + CELL_H + 5),
            PickerHit::Cell(GRID_COLS + 1)
        );
        assert_eq!(st.hit_test(0, 0), PickerHit::None);
    }
}
