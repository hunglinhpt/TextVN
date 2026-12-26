// SPDX-License-Identifier: GPL-3.0-or-later
//! MATH-3 (G22): Quick Math Symbol Palette (`Ctrl+Alt+Space`) — MỘT máy trạng thái trong
//! `textvn-session` dùng chung Windows TSF, macOS IMK, Linux IBus/Fcitx5 và Wayland.
//!
//! - Tìm kiếm trực tiếp trên `textvn_math::lexicon::palette_search` với `ScoreContext` (ưu tiên
//!   ký hiệu dùng gần đây trong phiên).
//! - Tái sử dụng kênh popup inline sẵn có (`EmojiInlineShow` / `EmojiInlineHide`) và `SetPreedit`
//!   (Wayland wlroots tự xoay ứng viên ngay trên preedit mà không cần popup).
//! - G8: chỉ giữ trigger tĩnh từ lexicon cho trọng số cá nhân, không ghi log văn bản người dùng.

use textvn_core::keymap::{vk, MOD_ALT, MOD_CTRL, MOD_META, MOD_SUPER};
use textvn_math::config::MathOutputMode;
use textvn_math::lexicon::{self, MathEntry, ScoreContext};

/// Số dòng tối đa hiển thị trong popup inline (khớp `EMOJI_INLINE_MAX = 9` trên 3 OS).
pub const MATH_PALETTE_MAX: usize = 9;
/// Độ dài tối đa của ô tìm kiếm palette (ký tự Unicode).
pub const MATH_PALETTE_QUERY_MAX: usize = 32;
/// Giới hạn số trigger cá nhân nhớ trong phiên (tránh tăng vô hạn).
const MAX_PERSONAL_WEIGHTS: usize = 64;

/// Nhóm ký hiệu phổ biến hiện ngay khi vừa mở palette (query rỗng).
const DEFAULT_TRIGGERS: &[&str] = &[
    "alpha", "pi", "sum", "int", "sqrt", "pm", "neq", "leq", "geq",
];

/// Nhãn cột phải của mục palette Math (phân biệt với shortcode emoji `:smile:` trên 3 OS).
#[must_use]
pub fn is_math_inline_label(label: &str) -> bool {
    label.starts_with('\\')
}

/// Kết quả xử lý một phím khi Quick Math Palette đang mở.
#[derive(Debug, Clone, Copy)]
pub enum MathPaletteAction {
    /// Cập nhật danh sách / lựa chọn / preedit (ăn phím).
    Update,
    /// Đóng palette, thu hồi preedit, không chèn (ăn phím).
    Close,
    /// Đóng palette, thu hồi preedit, nhưng để phím chord đi tiếp tới app.
    CloseAndForward,
    /// Chấp nhận một ký hiệu/công thức (ăn phím, chèn văn bản, ghi Dream RSI).
    Accept {
        entry: &'static MathEntry,
        query_chars: usize,
    },
}

/// Máy trạng thái Quick Math Symbol Palette trong phiên.
#[derive(Debug, Clone, Default)]
pub struct MathPalette {
    active: bool,
    query: String,
    entries: Vec<&'static MathEntry>,
    selected: usize,
    /// Trọng số sử dụng trong phiên `(trigger_tĩnh, điểm, mốc_ms)` dùng cho `ScoreContext`.
    personal_weights: Vec<(&'static str, f32, u64)>,
}

impl MathPalette {
    /// Palette đang mở hay không.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Chuỗi tìm kiếm hiện tại.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Chỉ số mục đang được chọn.
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Các mục hiện tại đang hiển thị.
    #[must_use]
    pub fn entries(&self) -> &[&'static MathEntry] {
        &self.entries
    }

    /// Mở palette với ô tìm rỗng và danh sách gợi ý mặc định (ưu tiên MRU trong phiên).
    pub fn open(&mut self, max_results: usize, now_ms: u64) {
        self.active = true;
        self.query.clear();
        self.selected = 0;
        self.refresh(max_results, now_ms);
    }

    /// Đóng palette và xoá trạng thái tìm kiếm tạm (giữ `personal_weights` cho lần mở sau).
    pub fn close(&mut self) {
        self.active = false;
        self.query.clear();
        self.entries.clear();
        self.selected = 0;
    }

    /// Danh sách cặp `(glyph, label)` đưa qua `SessionCommand::EmojiInlineShow`.
    /// Ưu tiên `entry.latex` (bắt đầu bằng `\`) để 3 OS nhận biết là nhãn Math (không bọc `:...:`).
    #[must_use]
    pub fn items(&self) -> Vec<(&'static str, &'static str)> {
        self.entries
            .iter()
            .map(|e| {
                let label = if e.latex.starts_with('\\') {
                    e.latex
                } else {
                    e.trigger
                };
                (e.unicode, label)
            })
            .collect()
    }

    /// Chuỗi preedit hiển thị tại caret:
    /// - Có popup inline (TSF/IMK/IBus/Fcitx5): `"∑ <query>"`
    /// - Không có popup (Wayland wlroots): `"∑ <query> → <glyph> (<trigger>)"` để chọn trực tiếp.
    #[must_use]
    pub fn preedit_text(&self, inline_popup: bool) -> String {
        if inline_popup {
            if self.query.is_empty() {
                "∑ ".to_string()
            } else {
                format!("∑ {}", self.query)
            }
        } else if let Some(cur) = self.entries.get(self.selected) {
            if self.query.is_empty() {
                format!("∑ → {} ({})", cur.unicode, cur.trigger)
            } else {
                format!("∑ {} → {} ({})", self.query, cur.unicode, cur.trigger)
            }
        } else {
            format!("∑ {}", self.query)
        }
    }

    /// Kết xuất một mục theo chế độ Math hiện hành (`Normal`/`UnicodeMath` → Unicode, `Latex`, `Typst`).
    #[must_use]
    pub fn render_entry(entry: &MathEntry, mode: MathOutputMode) -> &'static str {
        match mode {
            MathOutputMode::Latex => entry.latex,
            MathOutputMode::Typst => entry.typst,
            MathOutputMode::Normal | MathOutputMode::UnicodeMath | MathOutputMode::AutoByApp => {
                entry.unicode
            }
        }
    }

    /// Chấp nhận mục theo chỉ số (dùng cho click chuột `EmojiAccept` lẫn Enter/Tab/phím số).
    pub fn accept_index(&mut self, idx: usize, now_ms: u64) -> Option<(&'static MathEntry, usize)> {
        if !self.active {
            return None;
        }
        let entry = *self.entries.get(idx)?;
        let query_chars = self.query.chars().count();
        self.record_use(entry.trigger, now_ms);
        self.close();
        Some((entry, query_chars))
    }

    /// Xử lý một phím nhấn khi palette đang mở.
    pub fn on_key(
        &mut self,
        vk_: u32,
        ch: u32,
        mods: u32,
        max_results: usize,
        now_ms: u64,
    ) -> MathPaletteAction {
        if !self.active {
            return MathPaletteAction::Close;
        }
        // Tổ hợp hệ thống (Ctrl/Alt/Super/Meta) khi palette đang mở ⇒ đóng sạch và nhường app.
        if mods & (MOD_CTRL | MOD_ALT | MOD_SUPER | MOD_META) != 0 {
            self.close();
            return MathPaletteAction::CloseAndForward;
        }
        match vk_ {
            vk::ESCAPE => {
                self.close();
                MathPaletteAction::Close
            }
            vk::UP => {
                if !self.entries.is_empty() {
                    let n = self.entries.len();
                    self.selected = (self.selected + n - 1) % n;
                }
                MathPaletteAction::Update
            }
            vk::DOWN => {
                if !self.entries.is_empty() {
                    self.selected = (self.selected + 1) % self.entries.len();
                }
                MathPaletteAction::Update
            }
            vk::RETURN | vk::TAB => match self.accept_index(self.selected, now_ms) {
                Some((entry, query_chars)) => MathPaletteAction::Accept { entry, query_chars },
                None => {
                    self.close();
                    MathPaletteAction::Close
                }
            },
            vk::BACK => {
                if self.query.is_empty() {
                    self.close();
                    MathPaletteAction::Close
                } else {
                    self.query.pop();
                    self.selected = 0;
                    self.refresh(max_results, now_ms);
                    MathPaletteAction::Update
                }
            }
            _ => {
                let Some(c) = char::from_u32(ch) else {
                    return MathPaletteAction::Update;
                };
                if c.is_control() {
                    return MathPaletteAction::Update;
                }
                // Chọn nhanh 1..9 khi ô tìm còn rỗng (khớp hành vi bộ chọn Emoji SF-7).
                if self.query.is_empty() && ('1'..='9').contains(&c) {
                    let idx = (c as u8 - b'1') as usize;
                    if let Some((entry, query_chars)) = self.accept_index(idx, now_ms) {
                        return MathPaletteAction::Accept { entry, query_chars };
                    }
                    return MathPaletteAction::Update;
                }
                if self.query.chars().count() < MATH_PALETTE_QUERY_MAX {
                    self.query.push(c);
                    self.selected = 0;
                    self.refresh(max_results, now_ms);
                }
                MathPaletteAction::Update
            }
        }
    }

    fn record_use(&mut self, trigger: &'static str, now_ms: u64) {
        if let Some(slot) = self
            .personal_weights
            .iter_mut()
            .find(|(t, _, _)| *t == trigger)
        {
            slot.1 = (slot.1 + 1.0).min(10.0);
            slot.2 = now_ms;
            return;
        }
        if self.personal_weights.len() >= MAX_PERSONAL_WEIGHTS {
            // Bỏ mục cũ nhất theo timestamp.
            if let Some((oldest_idx, _)) = self
                .personal_weights
                .iter()
                .enumerate()
                .min_by_key(|(_, (_, _, ts))| *ts)
            {
                self.personal_weights.swap_remove(oldest_idx);
            }
        }
        self.personal_weights.push((trigger, 1.0, now_ms));
    }

    fn refresh(&mut self, max_results: usize, now_ms: u64) {
        let limit = max_results.clamp(1, MATH_PALETTE_MAX);
        let q = self.query.trim();
        if q.is_empty() {
            // Ưu tiên ký hiệu đã dùng gần đây, sau đó bổ sung danh sách phổ biến mặc định.
            let mut out: Vec<&'static MathEntry> = Vec::with_capacity(limit);
            let mut recent = self.personal_weights.clone();
            recent.sort_by_key(|a| std::cmp::Reverse(a.2));
            for (trig, _, _) in recent {
                if out.len() >= limit {
                    break;
                }
                if let Some(entry) = lexicon::lookup_token(trig) {
                    if !out.iter().any(|e| e.trigger == entry.trigger) {
                        out.push(entry);
                    }
                }
            }
            for &trig in DEFAULT_TRIGGERS {
                if out.len() >= limit {
                    break;
                }
                if let Some(entry) = lexicon::lookup_token(trig) {
                    if !out.iter().any(|e| e.trigger == entry.trigger) {
                        out.push(entry);
                    }
                }
            }
            self.entries = out;
        } else {
            let lower = q.to_lowercase();
            let ctx = ScoreContext {
                discipline_affinity: &[],
                personal_weights: &self.personal_weights,
                now_ms,
            };
            self.entries = lexicon::palette_search(&lower, limit, &ctx);
        }
        if self.entries.is_empty() {
            self.selected = 0;
        } else if self.selected >= self.entries.len() {
            self.selected = self.entries.len() - 1;
        }
    }
}
