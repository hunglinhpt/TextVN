// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-SO pha 2d — chế độ IMK (macOS) của session có engine: engine → kế hoạch [`crate::imk::plan_imk`]
//! → lệnh session, theo ĐÚNG thứ tự adapter IMK áp (`ApplyReplace.execute` + nhánh áp outcome của
//! `TextVNInputController.handle`, được vết vàng `corpus/traces/mac` khoá qua `TraceTests.swift`).
//!
//! IMK có HAI trạng thái "marked": của adapter (`MarkedState` — đầu vào planner) và của app (marked
//! range thật — quyết định lệnh nào thực sự chạm tài liệu). `ClearMarkedState` chỉ xoá cái thứ nhất;
//! `setMarkedText("")` gỡ glyph của app KHÔNG chốt ⇒ [`SessionCommand::RetractPreedit`] (khác
//! `SetPreedit{""}` = ẩn sau khi chốt), `insertText` khi app còn marked ⇒ `Commit` rồi ẩn.

use crate::imk::{plan_imk, ImkOp, ImkOutcome, ImkState, ImkStrategy};
use crate::{Commands, SessionCommand};
use textvn_core::{Action, Outcome};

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

    fn set_marked_app(&mut self, text: &str, out: &mut Commands) {
        if text.is_empty() {
            if !self.app_marked.is_empty() {
                out.push(SessionCommand::RetractPreedit);
            }
        } else {
            out.push(SessionCommand::SetPreedit {
                text: text.to_owned(),
                cursor: u16::try_from(text.chars().count()).unwrap_or(u16::MAX),
            });
        }
        text.clone_into(&mut self.app_marked);
    }

    fn insert_app(&mut self, text: &str, out: &mut Commands) {
        if !text.is_empty() {
            out.push(SessionCommand::Commit {
                text: text.to_owned(),
            });
        }
        if !self.app_marked.is_empty() {
            self.app_marked.clear();
            out.push(SessionCommand::SetPreedit {
                text: String::new(),
                cursor: 0,
            });
        }
    }

    /// Chốt marked đang có thành chữ thật (`insert(marked)`) — trả `true` nếu có chốt.
    pub fn commit_marked(&mut self, out: &mut Commands) -> bool {
        if self.marked.is_empty() {
            return false;
        }
        let text = std::mem::take(&mut self.marked);
        self.insert_app(&text, out);
        true
    }

    /// `ApplyReplace.apply`: REPLACE/COMMIT/RESTORE ⇒ thao tác IMK ⇒ lệnh. Trả `true` nếu kế hoạch đòi
    /// reset engine (B11 commit-early).
    pub fn apply(&mut self, outcome: &Outcome, out: &mut Commands) -> bool {
        let imk = match &outcome.action {
            Action::Pass => return false,
            Action::Replace {
                delete_count,
                insert,
            } => ImkOutcome::Replace {
                delete_count: usize::from(*delete_count),
                insert: insert.iter().collect(),
                preedit: outcome.preedit.iter().collect(),
            },
            Action::Commit { insert } => ImkOutcome::Commit {
                insert: insert.iter().collect(),
            },
            Action::Restore {
                delete_count,
                insert,
            } => ImkOutcome::Restore {
                delete_count: usize::from(*delete_count),
                insert: insert.iter().collect(),
            },
        };
        let over_limit = matches!(&imk, ImkOutcome::Replace { preedit, .. }
            if self.strategy == ImkStrategy::Preedit
                && !preedit.is_empty()
                && grapheme_count(preedit) > MAX_MARKED_GRAPHEMES);
        let marked_range_present = matches!(imk, ImkOutcome::Commit { .. })
            && !self.marked.is_empty()
            && !self.app_marked.is_empty();
        let state = ImkState {
            marked: self.marked.clone(),
            marked_range_present,
            selection_nonempty: false,
            preedit_exceeds_limit: over_limit,
        };
        let mut reset = false;
        for op in plan_imk(&imk, self.strategy, &state) {
            match op {
                ImkOp::RetractMarked => {
                    self.set_marked_app("", out);
                    self.marked.clear();
                }
                ImkOp::DeleteBackward(n) => {
                    if n > 0 {
                        out.push(SessionCommand::DeleteBefore {
                            chars: u16::try_from(n).unwrap_or(u16::MAX),
                        });
                    }
                }
                ImkOp::SetMarked(text) => {
                    self.set_marked_app(&text, out);
                    self.marked = text;
                }
                ImkOp::Insert { text, .. } => self.insert_app(&text, out),
                ImkOp::ClearMarkedState => self.marked.clear(),
                ImkOp::ResetEngine => reset = true,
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
