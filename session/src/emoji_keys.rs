// SPDX-License-Identifier: GPL-3.0-or-later
//! EMO-03 — bàn phím cho Bảng Emoji đầy đủ của khay Windows (bảng nổi, không nhận focus).
//!
//! Khay thấy phím qua bộ dò toàn cục nên phải rất chặt: chỉ giữ mũi tên/Tab/Esc/Enter khi bảng vừa mở và người dùng
//! chưa quay lại gõ. Enter chỉ chèn khi ĐÃ di chuyển lựa chọn (cùng luật danh sách gợi ý khi gõ `:`) — Enter gửi tin
//! nhắn không bao giờ thành chèn emoji. Gõ chữ, bấm tổ hợp phím hay click ra ngoài ⇒ trả bàn phím cho ứng dụng.

use crate::emoji::PickerKey;
use textvn_core::keymap::vk;

/// Ai đang dùng bàn phím.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    /// Ứng dụng (bảng đóng, hoặc người dùng đã quay lại gõ).
    #[default]
    Off,
    /// Bảng vừa mở, chưa di chuyển lựa chọn.
    Armed,
    /// Đã di chuyển lựa chọn ⇒ Enter là chèn.
    Navigated,
}

/// Việc phải làm với một sự kiện phím.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelKey {
    /// Để phím đi tiếp tới ứng dụng.
    Pass,
    /// Giữ phím, không làm gì (nhả phím / lặp phím của phím đã giữ).
    Eat,
    /// Giữ phím và đưa cho bảng.
    Act(PickerKey),
}

/// Máy trạng thái phím của bảng.
#[derive(Debug, Clone, Copy, Default)]
pub struct PanelKeys {
    mode: Mode,
    /// Phím đã giữ lúc bấm xuống (theo bit của `slot`) — lúc nhả cũng phải giữ.
    eaten: u8,
}

fn slot(key: u32) -> Option<(u8, PickerKey)> {
    Some(match key {
        vk::LEFT => (1, PickerKey::Left),
        vk::RIGHT => (2, PickerKey::Right),
        vk::UP => (4, PickerKey::Up),
        vk::DOWN => (8, PickerKey::Down),
        vk::TAB => (16, PickerKey::Tab),
        vk::RETURN => (32, PickerKey::Enter),
        vk::ESCAPE => (64, PickerKey::Escape),
        _ => return None,
    })
}

/// Shift/Ctrl/Alt/Caps/Win tự nó không phải là gõ.
fn is_modifier(key: u32) -> bool {
    matches!(key, 0x10..=0x12 | 0x14 | 0x5B | 0x5C | 0xA0..=0xA5)
}

impl PanelKeys {
    /// Trạng thái ban đầu (dùng cho `static`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            mode: Mode::Off,
            eaten: 0,
        }
    }

    /// Bảng vừa hiện.
    pub fn open(&mut self) {
        self.mode = Mode::Armed;
    }

    /// Bảng đóng, hoặc người dùng click ra ngoài / đổi cửa sổ.
    pub fn release(&mut self) {
        self.mode = Mode::Off;
    }

    /// Đã di chuyển lựa chọn (bảng tô ô đang chọn, Enter là chèn).
    #[must_use]
    pub fn navigated(&self) -> bool {
        self.mode == Mode::Navigated
    }

    /// Một sự kiện phím. `chord` = đang giữ Ctrl/Alt/Win.
    pub fn on_key(&mut self, key: u32, down: bool, shift: bool, chord: bool) -> PanelKey {
        let found = slot(key);
        if let Some((bit, _)) = found {
            if !down {
                let held = self.eaten & bit != 0;
                self.eaten &= !bit;
                return if held { PanelKey::Eat } else { PanelKey::Pass };
            }
            // Giữ Enter: phím lặp sau khi đã chèn không được xuống dòng/gửi tin.
            if self.mode == Mode::Off && self.eaten & bit != 0 {
                return PanelKey::Eat;
            }
        }
        if self.mode == Mode::Off || !down || is_modifier(key) {
            return PanelKey::Pass;
        }
        let act = match found {
            Some((bit, PickerKey::Tab)) if !chord => Some((
                bit,
                if shift {
                    PickerKey::ShiftTab
                } else {
                    PickerKey::Tab
                },
            )),
            // Shift+mũi tên là bôi đen trong ứng dụng, Shift+Enter là xuống dòng.
            Some(_) if chord || shift => None,
            Some((_, PickerKey::Enter)) if self.mode != Mode::Navigated => None,
            other => other,
        };
        let Some((bit, k)) = act else {
            self.release();
            return PanelKey::Pass;
        };
        self.eaten |= bit;
        self.mode = match k {
            PickerKey::Enter | PickerKey::Escape => Mode::Off,
            _ => Mode::Navigated,
        };
        PanelKey::Act(k)
    }
}
