// SPDX-License-Identifier: GPL-3.0-or-later
//! Khối `reset` dùng chung (P0-6 §5 hàng *reset*, task SF-3; R2-171, E78).
//!
//! GtkTextView (và toolkit tương tự) reset input context NGAY khi chèn dòng mới — cùng phím Enter,
//! vài ms sau. Reset đó tới trong [`RESET_AFTER_ENTER_MS`] sau Enter, không phím nào khác và không
//! đổi focus xen giữa ⇒ giữ mốc "đầu dòng" (adapter gọi `ime_reset_with_tail("\n")`) để chữ đầu
//! dòng mới vẫn tự viết hoa. Mọi reset khác xoá sạch ngữ cảnh (E78). Trước SF-3 luật này được viết
//! lặp ở IBus (`engine_reset`) và Fcitx5 (`TextVNEngine::reset`).

use crate::ResetKind;

/// Cửa sổ "reset ngay sau Enter" (= `LC_RESET_AFTER_ENTER_US` / 1000).
pub const RESET_AFTER_ENTER_MS: u64 = 250;

/// E227: cửa sổ "con trỏ quay về đúng ô vừa bấm Enter". Dài hơn [`RESET_AFTER_ENTER_MS`] vì ô chat trong trình duyệt
/// nhận Enter chậm 60 ms (E175) rồi mới gửi tin, bỏ và trả con trỏ.
pub const FOCUS_RETURN_AFTER_ENTER_MS: u64 = 1_000;

/// E238: reset của ứng dụng tới trong khoảng này sau dấu cách hoặc Enter vừa gửi có thể là do chính phím đó.
pub const LATE_RESET_MS: u64 = 1_000;

/// Theo dõi mốc nhấn Enter gần nhất (thuần, thời gian đến qua `now_ms`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResetTracker {
    enter_at_ms: Option<u64>,
    /// Đã mất focus sau Enter và chưa về: reset tới lúc này không phải của Enter.
    left: bool,
}

impl ResetTracker {
    /// Tracker sạch.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            enter_at_ms: None,
            left: false,
        }
    }

    /// Mọi key-down (kể cả modifier): Enter ghi mốc, phím khác xoá mốc — reset tới sau đó không
    /// còn là reset của Enter.
    pub fn on_key_down(&mut self, is_enter: bool, now_ms: u64) {
        self.enter_at_ms = is_enter.then_some(now_ms);
        self.left = false;
    }

    /// Mất focus: giữ mốc để [`Self::on_focus_in`] quyết.
    pub fn on_focus_out(&mut self) {
        self.left = true;
    }

    /// E233: con trỏ vào ô. `true` = về ngay sau Enter (ô chat gửi tin xong bỏ rồi trả con trỏ), vẫn là đầu dòng. Người
    /// dùng không kịp bấm chuột sang ô khác trong khoảng này. Muộn hơn ⇒ ô mới, quên mốc.
    pub fn on_focus_in(&mut self, now_ms: u64) -> bool {
        self.left = false;
        let back = self.on_reset(ResetKind::Toolkit, now_ms);
        if !back {
            self.enter_at_ms = None;
        }
        back
    }

    /// Con trỏ bị dời trong ô ⇒ ngữ cảnh mới.
    pub fn on_context_change(&mut self) {
        self.enter_at_ms = None;
    }

    /// Quyết định một reset: `true` = giữ mốc đầu dòng (chỉ reset của toolkit trong cửa sổ sau
    /// Enter); `false` = xoá sạch. Reset do focus cũng xoá mốc.
    pub fn on_reset(&mut self, kind: ResetKind, now_ms: u64) -> bool {
        let window = match kind {
            ResetKind::Toolkit | ResetKind::ToolkitUnseen if self.left => 0,
            ResetKind::Toolkit | ResetKind::ToolkitUnseen => RESET_AFTER_ENTER_MS,
            ResetKind::FocusReturn => FOCUS_RETURN_AFTER_ENTER_MS,
            ResetKind::Focus | ResetKind::App => 0,
        };
        let line_start = self
            .enter_at_ms
            .and_then(|t| now_ms.checked_sub(t))
            .is_some_and(|since| since < window);
        if kind == ResetKind::Focus {
            self.enter_at_ms = None;
        }
        line_start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E227 — P: con trỏ quay về ô vừa Enter thì vẫn là đầu dòng, kể cả khi trước đó có reset lúc rời ô.
    /// N: có phím xen giữa, hoặc đổi sang ô khác. B: đúng hạn thì hết hiệu lực.
    #[test]
    fn e227_con_tro_quay_ve_o_vua_enter_pnb() {
        let mut r = ResetTracker::new();
        r.on_key_down(true, 1_000);
        assert!(!r.on_reset(ResetKind::App, 0));
        assert!(!r.on_reset(ResetKind::App, 1_100));
        assert!(r.on_reset(ResetKind::FocusReturn, 1_130));
        assert!(r.on_reset(ResetKind::FocusReturn, 999 + FOCUS_RETURN_AFTER_ENTER_MS));
        assert!(!r.on_reset(ResetKind::FocusReturn, 1_000 + FOCUS_RETURN_AFTER_ENTER_MS));
        r.on_key_down(true, 5_000);
        r.on_key_down(false, 5_050);
        assert!(!r.on_reset(ResetKind::FocusReturn, 5_060));
        r.on_key_down(true, 9_000);
        assert!(!r.on_reset(ResetKind::Focus, 9_010));
        assert!(!r.on_reset(ResetKind::FocusReturn, 9_020));
    }
}
