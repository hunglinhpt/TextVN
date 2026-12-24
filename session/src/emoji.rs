// SPDX-License-Identifier: GPL-3.0-or-later
//! Khối `emoji` dùng chung 3 OS trong `textvn-session` (P0-6 §5, task SF-7).
//!
//! MỘT máy trạng thái cho bộ chọn Emoji thay 3 bản lệch nhau (`tray/src/emoji_popup.rs`,
//! `adapters/linux-common/src/emoji_picker.c`, `adapters/macos-imk/.../EmojiPickerPanel.swift`):
//! mở/đóng, ô tìm, nhóm, chọn, phím, cuộn, chọn nhanh 1..9 và MRU. Tìm/xếp hạng vẫn là
//! `textvn_core::post::emoji_catalog::search_emojis` (một nguồn). Adapter chỉ:
//! 1. ánh xạ phím OS ⇒ [`PickerKey`], 2. vẽ theo [`EmojiPicker::visible_items`] + nhóm + ô tìm,
//! 3. chèn glyph khi nhận [`PickerOutcome::Commit`].
//!
//! Bố cục là NĂNG LỰC của adapter ([`PickerLayout`]): Linux dùng danh sách ứng viên native
//! (`cols = 1`, 9 dòng/trang, 36 mục), Windows/macOS dùng lưới 8×5. Mũi tên Trái/Phải = ±1,
//! Lên/Xuống = ±`cols` — với `cols = 1` trùng đúng hành vi danh sách Linux cũ.
//!
//! Thuần logic: không I/O, không đồng hồ, không log (G8 — không ghi ô tìm hay emoji được chọn).
//!
//! **MRU không nằm trong bộ chọn** mà ở [`EmojiSource`] do adapter truyền vào mỗi lời gọi: trong
//! tiến trình có engine (TSF/IBus/Fcitx5/IMK) nguồn là `textvn_core::Engine` — `emoji_record_use`
//! vừa ghi MRU dùng chung với gõ tắt `:shortcode:` vừa đếm Dream RSI (`accepts` + `chars_saved`,
//! G19); tray Windows (không có engine) dùng [`EmojiMru`] trong RAM.

use textvn_core::post::emoji_catalog::{search_emojis, EmojiEntry, EmojiMru};

/// Nguồn tìm kiếm + MRU cho bộ chọn (một nguồn xếp hạng `search_emojis`).
pub trait EmojiSource {
    /// Kết quả cho ô tìm `query` (rỗng = theo nhóm) ở nhóm `category`, tối đa `limit`.
    fn search(&self, query: &str, category: u8, limit: usize) -> Vec<&'static EmojiEntry>;
    /// Ghi nhận emoji vừa chèn (MRU; với engine: kèm hook Dream RSI G19).
    fn record_use(&mut self, glyph: &str);
}

/// MRU trong RAM (tray Windows — tiến trình không có engine).
impl EmojiSource for EmojiMru {
    fn search(&self, query: &str, category: u8, limit: usize) -> Vec<&'static EmojiEntry> {
        search_emojis(query, category, self, limit)
    }
    fn record_use(&mut self, glyph: &str) {
        self.record(glyph);
    }
}

/// Engine (TSF/IBus/Fcitx5/IMK): MRU chung với `:shortcode:` + đếm Dream RSI khi chèn (G19).
impl EmojiSource for textvn_core::Engine {
    fn search(&self, query: &str, category: u8, limit: usize) -> Vec<&'static EmojiEntry> {
        self.emoji_search(query, category, limit)
    }
    fn record_use(&mut self, glyph: &str) {
        let _ = self.emoji_record_use(glyph);
    }
}

/// E210: glyph trang đầu (`cells` ô) của từng nhóm cố định, đúng thứ tự bảng hiện ra khi chọn nhóm đó — để bảng
/// dựng sẵn hình trước khi người dùng click. Nhóm Gần đây đổi theo người dùng nên không có ở đây.
#[must_use]
pub fn first_page_glyphs(cells: usize) -> Vec<(u8, Vec<&'static str>)> {
    let none = EmojiMru::default();
    (1..CATEGORY_COUNT)
        .map(|cat| {
            let page = search_emojis("", cat, &none, cells);
            (cat, page.iter().map(|e| e.glyph).collect())
        })
        .collect()
}

/// Số nhóm (0 = Gần đây/MRU, 1..=7 nhóm cố định của `emoji_catalog`).
pub const CATEGORY_COUNT: u8 = 8;
/// Một nấc con lăn chuột của Windows (`WHEEL_DELTA`).
const WHEEL_NOTCH: i32 = 120;
/// Số hàng bảng Emoji cuộn cho một nấc con lăn.
const WHEEL_ROWS: i32 = 2;

/// E210 (EMO-02): đổi độ lăn thành số hàng. Touchpad/chuột mịn gửi nhiều nấc nhỏ (vài đơn vị một lần): cộng dồn
/// thay vì mỗi tin nhảy 2 hàng. Đổi chiều thì bỏ phần dồn cũ để phản hồi ngay.
#[derive(Debug, Clone, Copy, Default)]
pub struct WheelRows {
    acc: i32,
}

impl WheelRows {
    /// Thêm độ lăn `delta` (dương = lăn lên); trả số hàng cần cuộn (dương = xuống).
    pub fn add(&mut self, delta: i32) -> i64 {
        if self.acc.signum() * delta.signum() < 0 {
            self.acc = 0;
        }
        self.acc = self.acc.saturating_add(delta);
        let per_row = WHEEL_NOTCH / WHEEL_ROWS;
        let rows = self.acc / per_row;
        self.acc -= rows * per_row;
        -i64::from(rows)
    }
}
/// Ô tìm tối đa (ký tự Unicode) — hợp nhất macOS (32 ký tự) và Linux (64 byte ≈ 21..64 ký tự).
pub const QUERY_MAX_CHARS: usize = 32;
/// Phím số chọn nhanh `1..=QUICK_PICK_MAX` trên phần đang hiện (khi ô tìm còn rỗng).
pub const QUICK_PICK_MAX: u8 = 9;

/// Bố cục bộ chọn do adapter khai (năng lực OS, không phải nghiệp vụ).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PickerLayout {
    /// Số cột (1 = danh sách dọc).
    pub cols: usize,
    /// Số hàng hiện cùng lúc.
    pub visible_rows: usize,
    /// Số kết quả tối đa nạp từ `search_emojis`.
    pub max_items: usize,
    /// Cửa sổ nhảy theo TRANG (`visible_rows` hàng) thay vì trượt từng hàng — danh sách ứng viên
    /// native IBus/Fcitx5 hiện trang `selected / page * page`; chọn nhanh `1..9` phải khớp trang đó.
    pub paged: bool,
}

impl PickerLayout {
    /// Lưới 8×5 của Windows tray / macOS panel.
    pub const GRID: Self = Self {
        cols: 8,
        visible_rows: 5,
        max_items: 120,
        paged: false,
    };
    /// Danh sách ứng viên native IBus/Fcitx5 (9 mục/trang, 36 mục — `LC_EMOJI_MAX_ITEMS`).
    pub const LIST: Self = Self {
        cols: 1,
        visible_rows: 9,
        max_items: 36,
        paged: true,
    };
    /// EMOJI-6e: "Bảng Emoji đầy đủ" mở từ khay/menu bar/menu IBus-Fcitx5 — lưới 10×7, nạp TOÀN
    /// nhóm (không cắt ở 36 như LIST), adapter tự cuộn trang trong cửa sổ lớn.
    pub const BROWSER: Self = Self {
        cols: 10,
        visible_rows: 7,
        max_items: usize::MAX,
        paged: false,
    };

    fn sane(self) -> Self {
        Self {
            cols: self.cols.max(1),
            visible_rows: self.visible_rows.max(1),
            max_items: self.max_items.max(1),
            paged: self.paged,
        }
    }
}

/// Phím đã chuẩn hoá bởi adapter (VK canonical / keyCode macOS / keysym ⇒ ý nghĩa).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerKey {
    /// Đóng không chèn.
    Escape,
    /// Chèn mục đang chọn (không có mục ⇒ đóng).
    Enter,
    /// Nhóm kế tiếp (xoay vòng), xoá ô tìm.
    Tab,
    /// Nhóm trước (xoay vòng), xoá ô tìm.
    ShiftTab,
    /// Xoá 1 ký tự cuối của ô tìm.
    Backspace,
    /// Chọn mục trước.
    Left,
    /// Chọn mục sau.
    Right,
    /// Lên 1 hàng (`cols` mục).
    Up,
    /// Xuống 1 hàng (`cols` mục, kẹp ở mục cuối).
    Down,
    /// Ký tự in được (`ch`) — chữ số `1..9` khi ô tìm rỗng = chọn nhanh.
    Char(char),
}

/// Kết quả một thao tác — adapter vẽ lại / chèn / ẩn panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerOutcome {
    /// Panel đang đóng — adapter xử lý phím như bình thường.
    NotOpen,
    /// Trạng thái hiển thị đổi (chọn, cuộn, ô tìm, nhóm) — vẽ lại.
    Redraw,
    /// Chèn glyph này rồi ẩn panel (MRU đã ghi).
    Commit(&'static str),
    /// Đóng panel không chèn gì.
    Closed,
}

/// Máy trạng thái bộ chọn Emoji dùng chung 3 OS.
#[derive(Debug, Clone)]
pub struct EmojiPicker {
    layout: PickerLayout,
    open: bool,
    category: u8,
    query: String,
    items: Vec<&'static EmojiEntry>,
    selected: usize,
    scroll_row: usize,
}

impl Default for EmojiPicker {
    fn default() -> Self {
        Self::new(PickerLayout::GRID)
    }
}

impl EmojiPicker {
    /// Bộ chọn đóng, MRU rỗng.
    #[must_use]
    pub fn new(layout: PickerLayout) -> Self {
        Self {
            layout: layout.sane(),
            open: false,
            category: 0,
            query: String::new(),
            items: Vec::new(),
            selected: 0,
            scroll_row: 0,
        }
    }

    /// Bố cục đang dùng.
    #[must_use]
    pub fn layout(&self) -> PickerLayout {
        self.layout
    }
    /// Panel đang mở?
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// Nhóm hiện tại `0..CATEGORY_COUNT`.
    #[must_use]
    pub fn category(&self) -> u8 {
        self.category
    }
    /// Ô tìm hiện tại (chỉ để vẽ — G8: không log).
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }
    /// Toàn bộ kết quả đã nạp.
    #[must_use]
    pub fn items(&self) -> &[&'static EmojiEntry] {
        &self.items
    }
    /// Chỉ số mục đang chọn (trong [`Self::items`]).
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected
    }
    /// Hàng đầu đang hiện.
    #[must_use]
    pub fn scroll_row(&self) -> usize {
        self.scroll_row
    }
    /// Chỉ số mục đầu tiên đang hiện.
    #[must_use]
    pub fn first_visible(&self) -> usize {
        self.scroll_row * self.layout.cols
    }
    /// Phần kết quả đang hiện (`visible_rows × cols` mục kể từ [`Self::first_visible`]).
    #[must_use]
    pub fn visible_items(&self) -> &[&'static EmojiEntry] {
        let start = self.first_visible().min(self.items.len());
        let end = (start + self.layout.cols * self.layout.visible_rows).min(self.items.len());
        &self.items[start..end]
    }
    /// Mở ở nhóm 0 (Gần đây), ô tìm rỗng.
    pub fn open(&mut self, src: &dyn EmojiSource) {
        self.open = true;
        self.category = 0;
        self.query.clear();
        self.reload(src);
    }

    /// Đóng và xoá ô tìm (G8: không giữ chữ tìm sau khi đóng).
    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
        self.items.clear();
        self.selected = 0;
        self.scroll_row = 0;
    }

    /// Chuyển nhóm (click tab / Tab): xoá ô tìm, nạp lại, về đầu.
    pub fn switch_category(&mut self, src: &dyn EmojiSource, cat: u8) {
        self.category = cat % CATEGORY_COUNT;
        self.query.clear();
        self.reload(src);
    }

    /// Cuộn `delta` hàng (bánh xe chuột), kẹp trong phạm vi.
    pub fn scroll_by(&mut self, delta: i64) {
        let max_row = self.max_scroll_row() as i64;
        self.scroll_row = (self.scroll_row as i64 + delta).clamp(0, max_row) as usize;
    }

    /// Chọn mục `idx` (click chuột / chọn nhanh): ghi MRU, đóng, trả glyph. Sai chỉ số ⇒ `None`.
    pub fn pick(&mut self, src: &mut dyn EmojiSource, idx: usize) -> Option<&'static str> {
        if !self.open {
            return None;
        }
        let glyph = self.items.get(idx)?.glyph;
        src.record_use(glyph);
        self.close();
        Some(glyph)
    }

    /// Xử lý một phím khi panel mở.
    pub fn handle_key(&mut self, src: &mut dyn EmojiSource, key: PickerKey) -> PickerOutcome {
        if !self.open {
            return PickerOutcome::NotOpen;
        }
        match key {
            PickerKey::Escape => {
                self.close();
                PickerOutcome::Closed
            }
            PickerKey::Enter => self.commit_or_close(src, self.selected),
            PickerKey::Tab => {
                self.switch_category(src, (self.category + 1) % CATEGORY_COUNT);
                PickerOutcome::Redraw
            }
            PickerKey::ShiftTab => {
                self.switch_category(src, (self.category + CATEGORY_COUNT - 1) % CATEGORY_COUNT);
                PickerOutcome::Redraw
            }
            PickerKey::Backspace => {
                if self.query.pop().is_some() {
                    self.reload(src);
                }
                PickerOutcome::Redraw
            }
            PickerKey::Left => {
                self.move_to(self.selected.checked_sub(1));
                PickerOutcome::Redraw
            }
            PickerKey::Right => {
                self.move_to(Some(self.selected + 1).filter(|&i| i < self.items.len()));
                PickerOutcome::Redraw
            }
            PickerKey::Up => {
                self.move_to(self.selected.checked_sub(self.layout.cols));
                PickerOutcome::Redraw
            }
            PickerKey::Down => {
                if !self.items.is_empty() {
                    let next = (self.selected + self.layout.cols).min(self.items.len() - 1);
                    self.move_to(Some(next));
                }
                PickerOutcome::Redraw
            }
            PickerKey::Char(c) => self.on_char(src, c),
        }
    }

    fn on_char(&mut self, src: &mut dyn EmojiSource, c: char) -> PickerOutcome {
        if self.query.is_empty() {
            if let Some(d) = c
                .to_digit(10)
                .filter(|d| (1..=u32::from(QUICK_PICK_MAX)).contains(d))
            {
                let idx = self.first_visible() + d as usize - 1;
                return if idx < self.items.len() {
                    self.commit_or_close(src, idx)
                } else {
                    PickerOutcome::Redraw
                };
            }
        }
        if c.is_control() || self.query.chars().count() >= QUERY_MAX_CHARS {
            return PickerOutcome::Redraw;
        }
        self.query.push(c);
        self.reload(src);
        PickerOutcome::Redraw
    }

    fn commit_or_close(&mut self, src: &mut dyn EmojiSource, idx: usize) -> PickerOutcome {
        match self.pick(src, idx) {
            Some(g) => PickerOutcome::Commit(g),
            None => {
                self.close();
                PickerOutcome::Closed
            }
        }
    }

    fn move_to(&mut self, idx: Option<usize>) {
        if let Some(i) = idx {
            self.selected = i;
            self.ensure_visible();
        }
    }

    fn max_scroll_row(&self) -> usize {
        let rows = self.items.len().div_ceil(self.layout.cols);
        rows.saturating_sub(self.layout.visible_rows)
    }

    fn ensure_visible(&mut self) {
        let row = self.selected / self.layout.cols;
        if self.layout.paged {
            self.scroll_row = row / self.layout.visible_rows * self.layout.visible_rows;
            return;
        }
        if row < self.scroll_row {
            self.scroll_row = row;
        } else if row >= self.scroll_row + self.layout.visible_rows {
            self.scroll_row = row + 1 - self.layout.visible_rows;
        }
    }

    fn reload(&mut self, src: &dyn EmojiSource) {
        self.items = src.search(&self.query, self.category, self.layout.max_items);
        self.selected = 0;
        self.scroll_row = 0;
    }
}

// ---------- EMOJI-6a (P0-11): InlineEmoji — bảng gợi ý emoji inline khi gõ `:` ----------

use textvn_core::keymap::vk;

/// Rect màn hình `(left, top, right, bottom)`.
pub type ScreenRect = (i32, i32, i32, i32);
/// QA-108 (E154): caret đúng gần nhất — `(hwnd focus, rect, tuổi ms)`.
pub type CachedAnchor = (isize, ScreenRect, u64);

/// QA-108 (E154): nhớ caret đo được tối đa bao lâu để dùng lại khi ứng dụng tạm không trả vị trí.
pub const ANCHOR_CACHE_MS: u64 = 15_000;

/// QA-108 (E154): chọn chỗ neo bảng `:`. Chromium/WebView2 (Teams, Edge, Electron) hay trả
/// "chưa có layout" khi gõ nhanh; trước đây khi đó bảng neo vào góc dưới-trái CẢ cửa sổ ứng dụng
/// (với Teams là toàn vùng nội dung) nên hiện xa chỗ gõ. Thứ tự: caret vừa đo được → caret đúng
/// gần nhất của CÙNG cửa sổ focus trong `ANCHOR_CACHE_MS` → không có (adapter ẩn bảng — thà không
/// hiện còn hơn hiện sai chỗ). `cached = (hwnd focus, anchor, tuổi ms)`; `focus = 0` = không rõ.
#[must_use]
pub fn pick_anchor(
    measured: Option<ScreenRect>,
    cached: Option<CachedAnchor>,
    focus: isize,
) -> Option<ScreenRect> {
    if measured.is_some() {
        return measured;
    }
    match cached {
        Some((hwnd, anchor, age_ms))
            if focus != 0 && hwnd == focus && age_ms <= ANCHOR_CACHE_MS =>
        {
            Some(anchor)
        }
        _ => None,
    }
}

/// Số dòng tối đa của bảng inline (khớp danh sách ứng viên native Linux 9 mục/trang), gồm dòng
/// "Mở bảng emoji đầy đủ" cuối bảng (EMOJI-6f) ⇒ tối đa `INLINE_MAX - 1` emoji thật.
pub const INLINE_MAX: usize = 9;

/// EMOJI-6f: số emoji thật tối đa của bảng inline (chừa một dòng cho "Mở bảng emoji đầy đủ").
pub const INLINE_EMOJI_MAX: usize = INLINE_MAX - 1;

/// EMOJI-6f: glyph của dòng "Mở bảng emoji đầy đủ" (kính lúp 🔍). Trùng glyph với emoji 🔍 thật, nên dòng mở được nhận diện
/// bằng SHORTCODE RỖNG ([`is_more_row`]), không bằng glyph.
pub const INLINE_MORE_GLYPH: &str = "\u{1F50D}";

/// EMOJI-6f: dòng "Mở bảng emoji đầy đủ" = mục có shortcode RỖNG — adapter vẽ nhãn
/// `emoji_inline_more` thay cho `:shortcode:`. MỘT luật cho 3 OS (G22).
#[must_use]
pub fn is_more_row(_glyph: &str, shortcode: &str) -> bool {
    shortcode.is_empty()
}

/// Kết quả xử lý một phím khi bảng inline đang hiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineKey {
    /// Không phải phím của bảng — pipeline xử lý tiếp (phím đi thẳng app).
    Pass,
    /// Ăn phím (đã đổi `selected` hoặc đã ẩn bảng) — adapter không làm gì thêm.
    Eat,
    /// Ăn phím và CHẤP NHẬN mục đang chọn (đi đường `EmojiAccept{idx}` — EMOJI-2b).
    Accept,
}

/// Kết quả `refresh` — có phát lệnh Show/Hide ra adapter không.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineRefresh {
    /// Không đổi trạng thái hiển thị.
    Same,
    /// Chuyển sang HIỆN (danh sách trong `items`).
    Show,
    /// Chuyển sang ẨN.
    Hide,
}

/// Máy trạng thái bảng gợi ý inline khi gõ `:` (MỘT nguồn cho 3 OS — G22).
/// Adapter chỉ vẽ theo `items`/`selected` và gửi phím/EmojiAccept vào session.
#[derive(Debug, Clone)]
pub struct InlineEmoji {
    enabled: bool,
    visible: bool,
    items: Vec<(&'static str, &'static str)>,
    selected: usize,
    navigated: bool,
    query: String,
    colon_pos: usize,
    /// Vị trí `:` bị Esc dismiss — ở cùng `:` đó không hiện lại; `:` mới (vị trí khác) thì hết.
    dismissed: Option<usize>,
}

impl InlineEmoji {
    /// Bộ inline, bật/tắt theo `config.suggest.emoji_inline` (mặc định true).
    #[must_use]
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            visible: false,
            items: Vec::new(),
            selected: 0,
            navigated: false,
            query: String::new(),
            colon_pos: 0,
            dismissed: None,
        }
    }

    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        if !on {
            self.force_hide();
        }
    }

    #[must_use]
    pub fn visible(&self) -> bool {
        self.visible
    }
    #[must_use]
    pub fn items(&self) -> &[(&'static str, &'static str)] {
        &self.items
    }
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// EMOJI-6f: mục `idx` có phải dòng "Mở bảng emoji đầy đủ" không (gọi TRƯỚC `after_accept`).
    #[must_use]
    pub fn is_more(&self, idx: usize) -> bool {
        self.items.get(idx).is_some_and(|(g, s)| is_more_row(g, s))
    }

    /// Ẩn vô điều kiện (focus out / reset / đổi VI) — không set dismissed.
    pub fn force_hide(&mut self) {
        self.visible = false;
        self.items.clear();
        self.selected = 0;
        self.navigated = false;
        self.query.clear();
    }

    /// Cập nhật sau MỖI sự kiện đổi văn bản. `picker` = `picker_query_range` + query của engine
    /// (`None` = picker đóng: secure/terminal/math/khoảng trắng/`a:b`… — rào ở core).
    /// `items` = `emoji_picker_suggestions(INLINE_MAX)` (đúng nguồn với bộ chọn lớn).
    pub fn refresh(
        &mut self,
        picker: Option<(usize, &str)>,
        items: Vec<(&'static str, &'static str)>,
    ) -> InlineRefresh {
        // Hiện khi picker mở, chưa dismiss đúng ':' đó, và có mục.
        let (colon, q) = match picker {
            Some((c, q)) => (c, q),
            None => {
                return if self.visible {
                    self.force_hide();
                    InlineRefresh::Hide
                } else {
                    InlineRefresh::Same
                };
            }
        };
        if !self.enabled || self.dismissed == Some(colon) || items.is_empty() {
            return if self.visible {
                self.force_hide();
                InlineRefresh::Hide
            } else {
                InlineRefresh::Same
            };
        }
        // EMOJI-6f: dòng cuối "Mở bảng emoji đầy đủ" — luôn có mặt khi bảng hiện, không nằm trong `items` của core.
        let mut items = items;
        items.truncate(INLINE_EMOJI_MAX);
        items.push((INLINE_MORE_GLYPH, ""));
        // Giữ mục đang chọn nếu glyph cũ còn trong danh sách mới (so theo glyph).
        let old_glyph = self.items.get(self.selected).copied();
        self.colon_pos = colon;
        self.query = q.to_string();
        self.items = items;
        self.selected = old_glyph
            .and_then(|g| self.items.iter().position(|it| *it == g))
            .unwrap_or(0);
        if self.selected >= self.items.len() {
            self.selected = 0;
        }
        if self.visible {
            InlineRefresh::Show // cập nhật lại (danh sách/selected có thể đổi)
        } else {
            self.visible = true;
            InlineRefresh::Show
        }
    }

    /// Xử lý phím khi bảng đang HIỆN. Trả `Accept` ⇒ pipeline đi đường `EmojiAccept{selected}`.
    pub fn on_key(&mut self, vk_: u32) -> InlineKey {
        if !self.visible {
            return InlineKey::Pass;
        }
        match vk_ {
            vk::UP => {
                let n = self.items.len();
                self.selected = if n == 0 {
                    0
                } else {
                    (self.selected + n - 1) % n
                };
                self.navigated = true;
                InlineKey::Eat
            }
            vk::DOWN => {
                let n = self.items.len();
                self.selected = if n == 0 { 0 } else { (self.selected + 1) % n };
                self.navigated = true;
                InlineKey::Eat
            }
            vk::ESCAPE => {
                self.dismissed = Some(self.colon_pos);
                self.force_hide();
                InlineKey::Eat
            }
            vk::RETURN => {
                // REVIEW-6a CHAN-2: Enter chỉ chấp nhận khi ĐÃ điều hướng (↑/↓) — chat 'hay qua :D'
                // + Enter phải gửi tin (xuống dòng), không chèn emoji.
                if self.navigated {
                    InlineKey::Accept
                } else {
                    self.force_hide();
                    InlineKey::Pass
                }
            }
            vk::TAB => {
                // Tab chấp nhận khi có query hoặc đã điều hướng.
                if !self.query.is_empty() || self.navigated {
                    InlineKey::Accept
                } else {
                    self.force_hide();
                    InlineKey::Pass
                }
            }
            _ => InlineKey::Pass, // ←/→/phím chữ… đi tiếp
        }
    }

    /// Sau khi accept thành công: ẩn bảng, xoá trạng thái điều hướng.
    pub fn after_accept(&mut self) {
        self.force_hide();
        self.dismissed = None;
    }
}

#[cfg(test)]
mod anchor_tests {
    use super::{pick_anchor, ANCHOR_CACHE_MS};

    /// QA-108 (E154) dương: đo được caret ⇒ dùng đúng caret đó, bỏ qua bản nhớ cũ (kể cả cùng cửa sổ).
    #[test]
    fn e154_duong_caret_do_duoc_luon_thang() {
        let caret = (950, 440, 951, 470);
        let old = (10, 300, 11, 330);
        assert_eq!(pick_anchor(Some(caret), None, 0x10), Some(caret));
        assert_eq!(
            pick_anchor(Some(caret), Some((0x10, old, 0)), 0x10),
            Some(caret)
        );
    }

    /// QA-108 (E154) dương: Teams/WebView2 tạm báo "chưa có layout" ⇒ dùng caret đúng gần nhất của
    /// CÙNG cửa sổ — không neo vào góc dưới-trái cả cửa sổ ứng dụng như trước.
    #[test]
    fn e154_duong_app_tam_khong_tra_caret_dung_caret_gan_nhat() {
        let last = (950, 440, 951, 470);
        assert_eq!(pick_anchor(None, Some((0x10, last, 120)), 0x10), Some(last));
    }

    /// QA-108 (E154) âm: không đo được và không có bản nhớ hợp lệ ⇒ KHÔNG hiện (thà không hiện còn
    /// hơn hiện xa chỗ gõ): khác cửa sổ, không rõ cửa sổ, chưa từng đo.
    #[test]
    fn e154_am_khong_co_caret_tin_cay_thi_khong_hien() {
        let last = (950, 440, 951, 470);
        assert_eq!(pick_anchor(None, None, 0x10), None);
        assert_eq!(
            pick_anchor(None, Some((0x20, last, 10)), 0x10),
            None,
            "khác cửa sổ"
        );
        assert_eq!(
            pick_anchor(None, Some((0, last, 10)), 0),
            None,
            "không rõ cửa sổ"
        );
    }

    /// QA-108 (E154) biên: đúng hạn nhớ vẫn dùng, quá 1 ms là bỏ.
    #[test]
    fn e154_bien_han_nho_caret() {
        let last = (950, 440, 951, 470);
        assert_eq!(
            pick_anchor(None, Some((0x10, last, ANCHOR_CACHE_MS)), 0x10),
            Some(last)
        );
        assert_eq!(
            pick_anchor(None, Some((0x10, last, ANCHOR_CACHE_MS + 1)), 0x10),
            None
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened_custom(layout: PickerLayout, m: &EmojiMru) -> EmojiPicker {
        opened(layout, m)
    }

    fn opened(layout: PickerLayout, m: &EmojiMru) -> EmojiPicker {
        let mut p = EmojiPicker::new(layout);
        p.open(m);
        p
    }

    #[test]
    fn e6e_browser_toan_nhom_khong_cat_36_va_dieu_huong_10_cot() {
        use textvn_core::post::emoji_catalog::{CATALOG, CAT_SMILEYS};
        let m = EmojiMru::default();
        let mut p = opened(PickerLayout::BROWSER, &m);
        // Mở nhóm 1 (Smileys): số mục = đúng số emoji nhóm đó trong CATALOG, KHÔNG bị cắt ở 36.
        p.switch_category(&m, CAT_SMILEYS);
        let full = CATALOG.iter().filter(|e| e.category == CAT_SMILEYS).count();
        assert_eq!(p.items().len(), full, "BROWSER phải nạp toàn nhóm");
        assert!(p.layout().max_items > 36);
        // Khung 10×7 ⇒ hiện tối đa 70 mục từ hàng đầu.
        assert_eq!(p.visible_items().len(), 70.min(full));
        // ↓ nhảy đúng 10 mục (1 hàng), kẹp ở cuối.
        let n = p.items().len();
        assert_eq!(
            p.handle_key(&mut m.clone(), PickerKey::Down),
            PickerOutcome::Redraw
        );
        assert_eq!(p.selected(), 10.min(n.saturating_sub(1)));
        // Tìm không bị cắt: query "a" có thể > 36 kết quả với BROWSER.
        let mut p2 = EmojiPicker::new(PickerLayout::BROWSER);
        p2.open(&m);
        for c in "fire".chars() {
            let _ = p2.handle_key(&mut m.clone(), PickerKey::Char(c));
        }
        assert!(!p2.items().is_empty());
        assert!(p2.items().len() <= CATALOG.len());
        // LIST vẫn cắt 36 (hành vi cũ không đổi).
        let mut pl = EmojiPicker::new(PickerLayout::LIST);
        pl.open(&m);
        for c in "a".chars() {
            let _ = pl.handle_key(&mut m.clone(), PickerKey::Char(c));
        }
        assert!(pl.items().len() <= 36, "LIST giữ nguyên max 36");
    }

    #[test]
    fn sf7_dong_thi_khong_xu_ly_phim() {
        let mut m = EmojiMru::default();
        let mut p = EmojiPicker::new(PickerLayout::GRID);
        assert_eq!(
            p.handle_key(&mut m, PickerKey::Enter),
            PickerOutcome::NotOpen
        );
        assert_eq!(p.pick(&mut m, 0), None);
    }

    #[test]
    fn sf7_mo_nhom_gan_day_co_ket_qua_va_esc_xoa_o_tim() {
        let mut m = EmojiMru::default();
        let mut p = opened(PickerLayout::GRID, &m);
        assert!(p.is_open() && p.category() == 0 && !p.items().is_empty());
        p.handle_key(&mut m, PickerKey::Tab);
        p.handle_key(&mut m, PickerKey::Char('t'));
        assert_eq!(p.query(), "t");
        assert_eq!(
            p.handle_key(&mut m, PickerKey::Escape),
            PickerOutcome::Closed
        );
        assert!(
            !p.is_open() && p.query().is_empty() && p.items().is_empty(),
            "G8: đóng là xoá ô tìm"
        );
    }

    #[test]
    fn sf7_tab_xoay_vong_8_nhom_va_xoa_o_tim() {
        let mut m = EmojiMru::default();
        let mut p = opened(PickerLayout::LIST, &m);
        p.handle_key(&mut m, PickerKey::Char('x'));
        p.handle_key(&mut m, PickerKey::ShiftTab);
        assert_eq!(p.category(), 7);
        assert!(p.query().is_empty());
        for want in [0, 1, 2, 3, 4, 5, 6, 7, 0] {
            p.handle_key(&mut m, PickerKey::Tab);
            assert_eq!(p.category(), want);
        }
    }

    #[test]
    fn sf7_tim_rocket_enter_chen_va_mru_len_dau() {
        let mut m = EmojiMru::default();
        let mut p = opened(PickerLayout::GRID, &m);
        for c in "rocket".chars() {
            p.handle_key(&mut m, PickerKey::Char(c));
        }
        assert_eq!(p.items().first().map(|e| e.glyph), Some("🚀"));
        assert_eq!(
            p.handle_key(&mut m, PickerKey::Enter),
            PickerOutcome::Commit("🚀")
        );
        assert!(!p.is_open());
        p.open(&m);
        assert_eq!(p.items()[0].glyph, "🚀", "MRU đứng đầu nhóm Gần đây");
    }

    #[test]
    fn sf7_enter_khi_khong_co_ket_qua_thi_dong() {
        let mut m = EmojiMru::default();
        let mut p = opened(PickerLayout::GRID, &m);
        for c in "zzzzqqqqxxxx".chars() {
            p.handle_key(&mut m, PickerKey::Char(c));
        }
        assert!(p.items().is_empty());
        assert_eq!(
            p.handle_key(&mut m, PickerKey::Enter),
            PickerOutcome::Closed
        );
    }

    #[test]
    fn sf7_so_1_9_chon_nhanh_chi_khi_o_tim_rong() {
        let mut m = EmojiMru::default();
        let mut p = opened(PickerLayout::LIST, &m);
        let third = p.items()[2].glyph;
        assert_eq!(
            p.handle_key(&mut m, PickerKey::Char('3')),
            PickerOutcome::Commit(third)
        );
        // Ô tìm đã có chữ ⇒ số là chữ tìm, không chọn nhanh.
        let mut p = opened(PickerLayout::GRID, &m);
        p.handle_key(&mut m, PickerKey::Char('a'));
        assert_eq!(
            p.handle_key(&mut m, PickerKey::Char('1')),
            PickerOutcome::Redraw
        );
        assert!(p.is_open());
        assert_eq!(p.query(), "a1");
    }

    #[test]
    fn sf7_so_0_va_so_ngoai_trang_khong_chon() {
        let mut m = EmojiMru::default();
        let mut p = opened(PickerLayout::LIST, &m);
        assert_eq!(
            p.handle_key(&mut m, PickerKey::Char('0')),
            PickerOutcome::Redraw
        );
        assert_eq!(p.query(), "0", "0 không phải phím chọn nhanh ⇒ là chữ tìm");
    }

    #[test]
    fn sf7_mui_ten_luoi_va_danh_sach() {
        let mut m = EmojiMru::default();
        let mut g = opened(PickerLayout::GRID, &m);
        g.switch_category(&m, 1);
        assert!(g.items().len() > 20);
        g.handle_key(&mut m, PickerKey::Down);
        assert_eq!(g.selected(), 8);
        g.handle_key(&mut m, PickerKey::Right);
        assert_eq!(g.selected(), 9);
        g.handle_key(&mut m, PickerKey::Up);
        assert_eq!(g.selected(), 1);
        g.handle_key(&mut m, PickerKey::Up);
        assert_eq!(g.selected(), 1, "Lên ở hàng đầu = giữ nguyên");
        g.handle_key(&mut m, PickerKey::Left);
        g.handle_key(&mut m, PickerKey::Left);
        assert_eq!(g.selected(), 0, "Trái ở đầu = giữ nguyên");
        // Danh sách (cols = 1): Lên/Xuống = ±1 như Linux cũ.
        let mut l = opened(PickerLayout::LIST, &m);
        l.handle_key(&mut m, PickerKey::Down);
        l.handle_key(&mut m, PickerKey::Down);
        assert_eq!(l.selected(), 2);
        l.handle_key(&mut m, PickerKey::Up);
        assert_eq!(l.selected(), 1);
    }

    #[test]
    fn sf7_xuong_ke_o_muc_cuoi_va_cuon_theo_chon() {
        let mut m = EmojiMru::default();
        let mut g = opened(PickerLayout::GRID, &m);
        g.switch_category(&m, 1);
        let n = g.items().len();
        for _ in 0..1000 {
            g.handle_key(&mut m, PickerKey::Down);
        }
        assert_eq!(g.selected(), n - 1, "Xuống kẹp ở mục cuối");
        let row = g.selected() / 8;
        assert!(
            row >= g.scroll_row() && row < g.scroll_row() + 5,
            "mục chọn luôn đang hiện"
        );
        assert!(g.visible_items().len() <= 40);
        assert!(g
            .visible_items()
            .iter()
            .any(|e| e.glyph == g.items()[n - 1].glyph));
        // Chọn nhanh tính theo phần ĐANG HIỆN.
        let first = g.visible_items()[0].glyph;
        assert_eq!(
            g.handle_key(&mut m, PickerKey::Char('1')),
            PickerOutcome::Commit(first)
        );
    }

    #[test]
    fn sf7_cuon_chuot_kep_bien() {
        let m = EmojiMru::default();
        let mut g = opened(PickerLayout::GRID, &m);
        g.switch_category(&m, 1);
        g.scroll_by(-5);
        assert_eq!(g.scroll_row(), 0);
        g.scroll_by(10_000);
        let rows = g.items().len().div_ceil(8);
        assert_eq!(g.scroll_row(), rows.saturating_sub(5));
    }

    #[test]
    fn sf7_o_tim_toi_da_32_ky_tu_va_bo_ky_tu_dieu_khien() {
        let mut m = EmojiMru::default();
        let mut p = opened(PickerLayout::GRID, &m);
        p.handle_key(&mut m, PickerKey::Char('a'));
        for _ in 0..100 {
            p.handle_key(&mut m, PickerKey::Char('ơ'));
        }
        assert_eq!(p.query().chars().count(), QUERY_MAX_CHARS);
        p.handle_key(&mut m, PickerKey::Char('\u{7f}'));
        p.handle_key(&mut m, PickerKey::Char('\n'));
        assert_eq!(p.query().chars().count(), QUERY_MAX_CHARS);
        for _ in 0..40 {
            p.handle_key(&mut m, PickerKey::Backspace);
        }
        assert!(p.query().is_empty());
        assert_eq!(
            p.handle_key(&mut m, PickerKey::Backspace),
            PickerOutcome::Redraw
        );
    }

    #[test]
    fn sf7_bo_cuc_suy_bien_khong_chia_cho_0() {
        let mut m = EmojiMru::default();
        let mut p = opened_custom(
            PickerLayout {
                cols: 0,
                visible_rows: 0,
                max_items: 0,
                paged: false,
            },
            &m,
        );
        p.handle_key(&mut m, PickerKey::Down);
        p.scroll_by(3);
        assert_eq!(p.layout().cols, 1);
        assert!(p.visible_items().len() <= 1);
    }

    /// Danh sách Linux phân trang 9: cửa sổ = trang chứa mục chọn; chọn nhanh theo trang đó
    /// (khớp `page_start = selected / 9 * 9` của IBus/Fcitx5 cũ).
    #[test]
    fn sf7_danh_sach_phan_trang_va_chon_nhanh_theo_trang() {
        let mut m = EmojiMru::default();
        let mut l = opened(PickerLayout::LIST, &m);
        l.switch_category(&m, 1);
        assert!(l.items().len() > 20);
        for _ in 0..9 {
            l.handle_key(&mut m, PickerKey::Down);
        }
        assert_eq!((l.selected(), l.first_visible()), (9, 9), "sang trang 2");
        l.handle_key(&mut m, PickerKey::Down);
        assert_eq!(
            (l.selected(), l.first_visible()),
            (10, 9),
            "vẫn trang 2 (không trượt)"
        );
        l.handle_key(&mut m, PickerKey::Up);
        l.handle_key(&mut m, PickerKey::Up);
        assert_eq!((l.selected(), l.first_visible()), (8, 0), "về trang 1");
        l.handle_key(&mut m, PickerKey::Down);
        assert_eq!(l.first_visible(), 9);
        let want = l.items()[9 + 2].glyph;
        assert_eq!(
            l.handle_key(&mut m, PickerKey::Char('3')),
            PickerOutcome::Commit(want)
        );
    }

    /// G19: chèn emoji qua bộ chọn trong tiến trình có engine phải đếm Dream RSI (accepts +
    /// chars_saved) và đưa emoji lên MRU dùng chung với `:shortcode:`.
    #[test]
    fn sf7_nguon_engine_dem_dream_rsi_va_mru_chung() {
        let mut eng = textvn_core::Engine::new(textvn_core::EngineOptions::default());
        let before = eng.dream_rsi_snapshot();
        let mut p = EmojiPicker::new(PickerLayout::LIST);
        p.open(&eng);
        for c in "rocket".chars() {
            p.handle_key(&mut eng, PickerKey::Char(c));
        }
        assert_eq!(
            p.handle_key(&mut eng, PickerKey::Enter),
            PickerOutcome::Commit("🚀")
        );
        let after = eng.dream_rsi_snapshot();
        assert_eq!(
            after.accepts,
            before.accepts + 1,
            "G19: accept emoji phải được đếm"
        );
        assert_eq!(after.chars_saved, before.chars_saved + 1);
        p.open(&eng);
        assert_eq!(
            p.items()[0].glyph,
            "🚀",
            "MRU của engine (chung với :shortcode:)"
        );
    }
}
