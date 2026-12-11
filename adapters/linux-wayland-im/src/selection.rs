// SPDX-License-Identifier: GPL-3.0-or-later
//! SEL-4b (P0-9 §3) — kiểm tra & sửa chính tả/ngữ pháp TOÀN BỘ vùng bôi đen bằng `Ctrl+Shift+F7` trên
//! backend Wayland input-method-v2, cùng hành vi IBus/Fcitx5 (`lc_is_selection_check_hotkey` +
//! `lc_document_fix_selection_counted`) và Windows (`assist::is_selection_check_chord`).
//!
//! Thuần (không Wayland, test trên mọi OS). Nghiệp vụ kiểm tra là MỘT nguồn `textvn_session::document`
//! (G22): ở đây chỉ cắt vùng chọn từ `surrounding_text(text, cursor, anchor)` (byte UTF-8) và đổi kết quả
//! thành request giao thức. Đường áp thẳng (không bảng xem trước) CHỈ áp mục `auto_fixable` (D7).
//! G8: không log chữ.

use textvn_session::document::{
    document_apply_safe, document_check, DocumentPolicy, DOCUMENT_MAX_CHARS,
};
use textvn_session::xkb::ModState;

use crate::apply::ImRequest;

/// Keysym XKB `F7`.
pub const XK_F7: u32 = 0xffc4;

/// `Ctrl+Shift+F7` (không Alt/Super; bỏ qua Caps Lock) — khớp `lc_is_selection_check_hotkey`.
#[must_use]
pub fn is_selection_check_hotkey(keysym: u32, m: ModState) -> bool {
    keysym == XK_F7 && m.ctrl && m.shift && !m.alt && !m.super_ && !m.meta
}

/// Kết quả sửa vùng chọn: lô request (xoá vùng chọn → commit chữ đã sửa → `commit`) + số mục đã sửa
/// (Dream RSI `sel_fixes`, G19a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionFix {
    /// Request giao thức theo thứ tự gửi.
    pub requests: Vec<ImRequest>,
    /// Số mục sửa an toàn đã áp.
    pub fixes: u64,
}

/// Kết quả xử lý phím `Ctrl+Shift+F7`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionOutcome {
    /// Không có vùng chọn đọc được (rỗng, dữ liệu lệch, vượt trần) ⇒ phím đi tiếp tới app (fail-open).
    NoSelection,
    /// Đã đọc vùng chọn nhưng không có sửa an toàn ⇒ ăn phím, không đổi văn bản.
    Clean,
    /// Có sửa ⇒ gửi lô request.
    Fixed(SelectionFix),
}

/// Cắt vùng chọn `[min(cursor, anchor), max(cursor, anchor))` (byte UTF-8 của giao thức). `None` khi không có
/// vùng chọn, chỉ số lệch khỏi ranh giới ký tự/ngoài chuỗi, hoặc dài hơn `max_chars` ký tự (không cắt cụt).
#[must_use]
pub fn selection_range(
    text: &str,
    cursor: u32,
    anchor: u32,
    max_chars: usize,
) -> Option<(usize, usize)> {
    let (c, a) = (cursor as usize, anchor as usize);
    let (start, end) = (c.min(a), c.max(a));
    if start == end || end > text.len() {
        return None;
    }
    if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        return None;
    }
    if text[start..end].chars().count() > max_chars {
        return None;
    }
    Some((start, end))
}

/// Kiểm tra vùng chọn và lập lô request áp sửa. `auto_capitalize` = cấu hình tự viết hoa đầu câu (D16).
#[must_use]
pub fn plan_selection_fix(
    text: &str,
    cursor: u32,
    anchor: u32,
    auto_capitalize: bool,
) -> SelectionOutcome {
    let Some((start, end)) = selection_range(text, cursor, anchor, DOCUMENT_MAX_CHARS) else {
        return SelectionOutcome::NoSelection;
    };
    let selected = &text[start..end];
    let report = document_check(selected, &DocumentPolicy::for_selection(auto_capitalize));
    let Some(fixed) = document_apply_safe(selected, &report) else {
        return SelectionOutcome::Clean;
    };
    let len = (end - start) as u32;
    // Caret luôn là MỘT đầu vùng chọn: caret ở cuối ⇒ xoá phía trước, caret ở đầu ⇒ xoá phía sau.
    let (before, after) = if cursor >= anchor { (len, 0) } else { (0, len) };
    SelectionOutcome::Fixed(SelectionFix {
        requests: vec![
            ImRequest::DeleteSurrounding { before, after },
            ImRequest::CommitString(fixed),
            ImRequest::Commit,
        ],
        fixes: report.safe_fix_count() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mods(ctrl: bool, shift: bool, alt: bool, super_: bool) -> ModState {
        ModState {
            ctrl,
            shift,
            alt,
            super_,
            ..ModState::default()
        }
    }

    /// Dương/âm/biên phím tắt — cùng bảng với `test_selection_check_hotkey` (C) và `sel3a_selection_check_chord_pnb`.
    #[test]
    fn hotkey_pnb() {
        assert!(is_selection_check_hotkey(
            XK_F7,
            mods(true, true, false, false)
        ));
        let caps = ModState {
            caps: true,
            ..mods(true, true, false, false)
        };
        assert!(is_selection_check_hotkey(XK_F7, caps));
        assert!(!is_selection_check_hotkey(
            XK_F7,
            mods(true, true, true, false)
        ));
        assert!(!is_selection_check_hotkey(
            XK_F7,
            mods(true, true, false, true)
        ));
        assert!(!is_selection_check_hotkey(
            XK_F7,
            mods(true, false, false, false)
        ));
        assert!(!is_selection_check_hotkey(
            XK_F7,
            mods(false, true, false, false)
        ));
        assert!(!is_selection_check_hotkey(XK_F7, ModState::default()));
        assert!(!is_selection_check_hotkey(
            0xffc6,
            mods(true, true, false, false)
        )); // F9
    }

    #[test]
    fn range_pnb() {
        let t = "Tiếng Việt";
        // "Tiếng" = 7 byte (ế = 3 byte).
        assert_eq!(selection_range(t, 7, 0, 100), Some((0, 7)));
        assert_eq!(selection_range(t, 0, 7, 100), Some((0, 7)));
        assert_eq!(selection_range(t, 3, 3, 100), None); // không vùng chọn
        assert_eq!(selection_range(t, 4, 0, 100), None); // giữa ký tự "ế"
        assert_eq!(selection_range(t, 99, 0, 100), None); // ngoài chuỗi
        assert_eq!(selection_range(t, 7, 0, 4), None); // vượt trần (5 ký tự > 4)
        assert_eq!(selection_range(t, 7, 0, 5), Some((0, 7))); // đúng trần
        assert_eq!(
            selection_range(t, t.len() as u32, 0, 100),
            Some((0, t.len()))
        );
    }

    #[test]
    fn clean_and_empty() {
        assert_eq!(
            plan_selection_fix("", 0, 0, false),
            SelectionOutcome::NoSelection
        );
        let clean = "Hôm nay trời đẹp.";
        assert_eq!(
            plan_selection_fix(clean, clean.len() as u32, 0, false),
            SelectionOutcome::Clean
        );
        // URL không bị đụng.
        let url = "https://example.com/toi/toi";
        assert_eq!(
            plan_selection_fix(url, url.len() as u32, 0, false),
            SelectionOutcome::Clean
        );
    }

    /// Lặp từ là sửa an toàn (`auto_fixable`) — cùng mẫu `repeat` của `test_document_fix_selection_pnb`.
    #[test]
    fn fixes_repeated_word_both_caret_ends() {
        let prefix = "Ghi chú: ";
        let sel = "tôi tôi đi học.";
        let text = format!("{prefix}{sel} Hết");
        let start = prefix.len() as u32;
        let end = start + sel.len() as u32;
        let SelectionOutcome::Fixed(fix) = plan_selection_fix(&text, end, start, true) else {
            panic!("phải có sửa");
        };
        assert!(fix.fixes >= 1);
        assert_eq!(
            fix.requests[0],
            ImRequest::DeleteSurrounding {
                before: sel.len() as u32,
                after: 0
            }
        );
        let ImRequest::CommitString(out) = &fix.requests[1] else {
            panic!("thiếu commit_string");
        };
        assert!(!out.contains("tôi tôi"));
        assert_eq!(fix.requests[2], ImRequest::Commit);

        // Caret ở đầu vùng chọn ⇒ xoá phía sau.
        let SelectionOutcome::Fixed(fix2) = plan_selection_fix(&text, start, end, true) else {
            panic!("phải có sửa");
        };
        assert_eq!(
            fix2.requests[0],
            ImRequest::DeleteSurrounding {
                before: 0,
                after: sel.len() as u32
            }
        );
        assert_eq!(fix2.requests[1], fix.requests[1]);
    }

    /// Cùng ca `repeat` của C: "tôi tôi đi học ." ⇒ "tôi đi học." (2 lỗi an toàn).
    #[test]
    fn exact_output_matches_linux_c_path() {
        let sel = "tôi tôi đi học .";
        let SelectionOutcome::Fixed(fix) = plan_selection_fix(sel, sel.len() as u32, 0, true)
        else {
            panic!("phải có sửa");
        };
        assert_eq!(
            fix.requests[1],
            ImRequest::CommitString("tôi đi học.".to_owned())
        );
        assert_eq!(fix.fixes, 2);
        // Âm (D7): dấu phẩy cuối câu là gợi ý mơ hồ ⇒ không tự áp.
        let ambig = "Tôi đi học,";
        assert_eq!(
            plan_selection_fix(ambig, ambig.len() as u32, 0, false),
            SelectionOutcome::Clean
        );
    }

    /// Vùng chọn dài hơn trần 256 ký tự cũ (SEL-1 bỏ trần) vẫn sửa được.
    #[test]
    fn long_selection_over_old_cap() {
        let mut text = "Hôm nay trời đẹp. ".repeat(20);
        text.push_str("tôi tôi đi học.");
        assert!(text.chars().count() > 256);
        let SelectionOutcome::Fixed(fix) = plan_selection_fix(&text, text.len() as u32, 0, true)
        else {
            panic!("phải có sửa");
        };
        let ImRequest::CommitString(out) = &fix.requests[1] else {
            panic!("thiếu commit_string");
        };
        assert!(out.starts_with("Hôm nay trời đẹp. "));
        assert!(!out.contains("tôi tôi"));
    }
}
