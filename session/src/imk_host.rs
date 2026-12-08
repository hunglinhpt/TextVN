// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-SO pha 2d — chế độ IMK (macOS) của session có engine: engine → kế hoạch [`crate::imk::plan_imk`]
//! → lệnh session, theo ĐÚNG thứ tự adapter IMK áp (`ApplyReplace.execute` + nhánh áp outcome của
//! `TextVNInputController.handle`, được vết vàng `corpus/traces/mac` khoá qua `TraceTests.swift`).
//!
//! IMK có HAI trạng thái "marked": của adapter (`MarkedState` — đầu vào planner) và của app (marked
//! range thật — quyết định lệnh nào thực sự chạm tài liệu). `ClearMarkedState` chỉ xoá cái thứ nhất;
//! `setMarkedText("")` gỡ glyph của app KHÔNG chốt ⇒ [`SessionCommand::RetractPreedit`] (khác
//! `SetPreedit{""}` = ẩn sau khi chốt), `insertText` khi app còn marked ⇒ `Commit` rồi ẩn.

use crate::imk::{plan_imk_ref, ImkOpRef, ImkOutcomeRef, ImkStateRef, ImkStrategy};
use crate::{Commands, SessionCommand};
use textvn_core::{Action, Outcome};

/// LOOP-5f: thay đổi marked của adapter dồn lại tới cuối kế hoạch (kế hoạch còn mượn `marked`).
#[derive(Clone, Copy)]
enum MarkedChange {
    Keep,
    Clear,
    /// `SetMarked` — kế hoạch chỉ phát `SetMarked(preedit)` (`preedit_replace`) ⇒ chép `scratch_preedit`.
    SetPreedit,
}

/// Giới hạn preedit B11 (P2-1 §7): tối đa 8 grapheme trong marked text.
pub const MAX_MARKED_GRAPHEMES: usize = 8;

/// Trạng thái IMK của một session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImkHost {
    strategy: ImkStrategy,
    /// `MarkedState` của adapter (đầu vào planner).
    marked: String,
    /// Marked range thật của app.
    app_marked: String,
    /// LOOP-5f: bộ đệm dùng lại cho `insert` của outcome (`Vec<char>` ⇒ `&str`).
    scratch_insert: String,
    /// LOOP-5f: bộ đệm dùng lại cho `preedit` của outcome.
    scratch_preedit: String,
}

/// Số grapheme theo cách Swift `String.count` đếm cho chữ Việt: ký tự kết hợp (dấu rời Unicode,
/// selector biến thể, ZWJ + ký tự sau nó) dính vào ký tự trước.
#[must_use]
pub fn grapheme_count(s: &str) -> usize {
    let mut n = 0usize;
    let mut join_next = false;
    for c in s.chars() {
        let u = c as u32;
        let combining = matches!(u,
            0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF
            | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0x1F3FB..=0x1F3FF | 0xE0100..=0xE01EF);
        if u == 0x200D {
            join_next = true;
            continue;
        }
        if combining || join_next {
            join_next = false;
            if n == 0 {
                n = 1;
            }
            continue;
        }
        n += 1;
    }
    n
}

impl ImkHost {
    /// Chiến lược xuất đã phân giải (adapter: `effectiveStrategy(resolve(...), non_preedit)`).
    #[must_use]
    pub fn new(strategy: ImkStrategy) -> Self {
        Self {
            strategy,
            marked: String::new(),
            app_marked: String::new(),
            scratch_insert: String::new(),
            scratch_preedit: String::new(),
        }
    }

    /// Đổi chiến lược xuất (config `non_preedit` vừa đổi).
    pub fn set_strategy(&mut self, strategy: ImkStrategy) {
        self.strategy = strategy;
    }

    /// Đang có marked (adapter).
    #[must_use]
    pub fn is_composing(&self) -> bool {
        !self.marked.is_empty()
    }

    /// Chữ marked hiện tại.
    #[must_use]
    pub fn marked(&self) -> &str {
        &self.marked
    }

    /// `setMarkedText` của app (LOOP-5f: hàm tự do trên trường `app_marked` để mượn tách trường).
    fn set_marked_app(app_marked: &mut String, text: &str, out: &mut Commands) {
        if text.is_empty() {
            if !app_marked.is_empty() {
                out.push(SessionCommand::RetractPreedit);
            }
        } else {
            let cursor = u16::try_from(text.chars().count()).unwrap_or(u16::MAX);
            out.push_preedit_str(text, cursor);
        }
        app_marked.clear();
        app_marked.push_str(text);
    }

    /// `insertText` của app: chèn `head` + `tail` như MỘT `Commit` (R2-165), rồi ẩn marked của app.
    fn insert_app(app_marked: &mut String, head: &str, tail: &str, out: &mut Commands) {
        if !head.is_empty() || !tail.is_empty() {
            out.push_commit_parts(head, tail);
        }
        if !app_marked.is_empty() {
            app_marked.clear();
            out.push_preedit_hide();
        }
    }

    /// Chốt marked đang có thành chữ thật (`insert(marked)`) — trả `true` nếu có chốt.
    pub fn commit_marked(&mut self, out: &mut Commands) -> bool {
        if self.marked.is_empty() {
            return false;
        }
        Self::insert_app(&mut self.app_marked, &self.marked, "", out);
        // LOOP-5f: giữ dung lượng bộ đệm (trước đây `mem::take` ⇒ lần marked sau cấp phát lại).
        self.marked.clear();
        true
    }

    /// E173: xoá trạng thái marked (cả adapter lẫn app) sau khi emoji accept/open browser huỷ preedit.
    pub fn clear_marked(&mut self) {
        self.marked.clear();
        self.app_marked.clear();
    }

    /// `ApplyReplace.apply`: REPLACE/COMMIT/RESTORE ⇒ thao tác IMK ⇒ lệnh. Trả `true` nếu kế hoạch đòi
    /// reset engine (B11 commit-early).
    pub fn apply(&mut self, outcome: &Outcome, out: &mut Commands) -> bool {
        // LOOP-5f: mượn tách trường — kế hoạch mượn `marked`/bộ đệm, lệnh ghi `app_marked`/`out`.
        let Self {
            strategy,
            marked,
            app_marked,
            scratch_insert,
            scratch_preedit,
        } = self;
        let strategy = *strategy;
        let fill = |buf: &mut String, chars: &[char]| {
            buf.clear();
            buf.extend(chars.iter().copied());
        };
        let imk = match &outcome.action {
            Action::Pass => return false,
            Action::Replace {
                delete_count,
                insert,
            } => {
                fill(scratch_insert, insert);
                fill(scratch_preedit, &outcome.preedit);
                ImkOutcomeRef::Replace {
                    delete_count: usize::from(*delete_count),
                    insert: scratch_insert,
                    preedit: scratch_preedit,
                }
            }
            Action::Commit { insert } => {
                fill(scratch_insert, insert);
                ImkOutcomeRef::Commit {
                    insert: scratch_insert,
                }
            }
            Action::Restore {
                delete_count,
                insert,
            } => {
                fill(scratch_insert, insert);
                ImkOutcomeRef::Restore {
                    delete_count: usize::from(*delete_count),
                    insert: scratch_insert,
                }
            }
        };
        let over_limit = matches!(imk, ImkOutcomeRef::Replace { preedit, .. }
            if strategy == ImkStrategy::Preedit
                && !preedit.is_empty()
                && grapheme_count(preedit) > MAX_MARKED_GRAPHEMES);
        let marked_range_present = matches!(imk, ImkOutcomeRef::Commit { .. })
            && !marked.is_empty()
            && !app_marked.is_empty();
        let state = ImkStateRef {
            marked,
            marked_range_present,
            selection_nonempty: false,
            preedit_exceeds_limit: over_limit,
        };
        let state_preedit: &str = scratch_preedit;
        let plan = plan_imk_ref(imk, strategy, state);
        let mut reset = false;
        let mut change = MarkedChange::Keep;
        for op in plan.ops() {
            match *op {
                ImkOpRef::RetractMarked => {
                    Self::set_marked_app(app_marked, "", out);
                    change = MarkedChange::Clear;
                }
                ImkOpRef::DeleteBackward(n) => {
                    if n > 0 {
                        out.push(SessionCommand::DeleteBefore {
                            chars: u16::try_from(n).unwrap_or(u16::MAX),
                        });
                    }
                }
                ImkOpRef::SetMarked(text) => {
                    debug_assert!(std::ptr::eq(text, state_preedit));
                    Self::set_marked_app(app_marked, text, out);
                    change = MarkedChange::SetPreedit;
                }
                ImkOpRef::Insert { head, tail, .. } => {
                    Self::insert_app(app_marked, head, tail, out);
                }
                ImkOpRef::ClearMarkedState => change = MarkedChange::Clear,
                ImkOpRef::ResetEngine => reset = true,
            }
        }
        // Áp thay đổi marked SAU kế hoạch: không thao tác nào đọc `marked` giữa chừng (insert/set
        // chỉ chạm `app_marked`), và `SetMarked` chỉ mượn bộ đệm preedit — tương đương thứ tự cũ.
        match change {
            MarkedChange::Keep => {}
            MarkedChange::Clear => marked.clear(),
            MarkedChange::SetPreedit => {
                // Chép vào dung lượng sẵn có của `marked` (không cấp phát ở trạng thái ổn định).
                marked.clear();
                marked.push_str(scratch_preedit);
            }
        }
        reset
    }
}

/// `outputStrategy(hint, nonPreedit)` của adapter IMK (MỘT nguồn — G22): hint = chiến lược
/// `ime_strategy_resolve` trả (−1 = lỗi/không rõ); hint lạ ⇒ BackspaceType; `non_preedit` đổi
/// Preedit ⇒ BackspaceType (`effectiveStrategy`).
#[must_use]
pub fn output_strategy(hint: i64, non_preedit: bool) -> ImkStrategy {
    let s = match hint {
        0 => ImkStrategy::Preedit,
        2 => ImkStrategy::SelectionReplace,
        3 => ImkStrategy::ForwardAsCommit,
        4 => ImkStrategy::Passthrough,
        _ => ImkStrategy::BackspaceType,
    };
    if non_preedit && s == ImkStrategy::Preedit {
        ImkStrategy::BackspaceType
    } else {
        s
    }
}

/// `withoutNativeBoundary`: COMMIT/RESTORE kết thúc bằng `\n` `\r` `\t` ⇒ bản bỏ ký tự đó (app nhận
/// phím thật); outcome khác ⇒ `None`.
#[must_use]
pub fn without_native_boundary(o: &Outcome) -> Option<Outcome> {
    fn strip(t: &[char]) -> Option<Vec<char>> {
        match t.last() {
            Some('\n' | '\r' | '\t') => Some(t[..t.len() - 1].to_vec()),
            _ => None,
        }
    }
    let action = match &o.action {
        Action::Commit { insert } => Action::Commit {
            insert: strip(insert)?,
        },
        Action::Restore {
            delete_count,
            insert,
        } => Action::Restore {
            delete_count: *delete_count,
            insert: strip(insert)?,
        },
        _ => return None,
    };
    Some(Outcome {
        action,
        preedit: o.preedit.clone(),
        flags: o.flags,
        cursor_left: o.cursor_left,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_strategy_matches_swift_effective_strategy() {
        assert_eq!(output_strategy(0, false), ImkStrategy::Preedit);
        assert_eq!(output_strategy(0, true), ImkStrategy::BackspaceType);
        assert_eq!(output_strategy(1, false), ImkStrategy::BackspaceType);
        assert_eq!(output_strategy(2, true), ImkStrategy::SelectionReplace);
        assert_eq!(output_strategy(3, false), ImkStrategy::ForwardAsCommit);
        assert_eq!(output_strategy(4, false), ImkStrategy::Passthrough);
        assert_eq!(output_strategy(-1, false), ImkStrategy::BackspaceType);
        assert_eq!(output_strategy(99, false), ImkStrategy::BackspaceType);
    }

    #[test]
    fn grapheme_count_matches_swift_for_vietnamese() {
        assert_eq!(grapheme_count("việt"), 4);
        assert_eq!(
            grapheme_count("vie\u{0302}\u{0323}t"),
            4,
            "dấu rời Unicode tổ hợp"
        );
        assert_eq!(grapheme_count("nghiêng"), 7);
        assert_eq!(grapheme_count(""), 0);
        assert_eq!(grapheme_count("👍🏽"), 1);
    }
}
