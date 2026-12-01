// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-3 pha 3b — kế hoạch áp outcome engine cho macOS IMK (từ `ApplyReplace.swift`, P2-1 §6).
//!
//! IMK không có "composition do TIP sở hữu" như TSF/Linux: engine trả `preedit` riêng, adapter thu
//! hồi marked (`setMarkedText("")` — gỡ glyph KHÔNG commit) rồi xoá phần chữ THẬT bằng
//! `deleteBackward:`. Hàm ở đây chỉ QUYẾT ĐỊNH chuỗi thao tác; adapter Swift thực thi trên
//! `IMKTextInput` và báo lỗi khi app từ chối xoá (fail-open ở caller).
//!
//! Công thức cốt lõi (review R1 F3/F4): `delete_count` = phần engine sở hữu = chữ thật đã vào
//! document + marked đang hiển thị ⇒ chữ thật cần xoá = `delete_count - marked_scalars`.
//! Đơn vị: `delete_count` và `marked_scalars` đếm code point (Rust `char`).
//!
//! Đo đạc phụ thuộc OS (do adapter cung cấp, không đoán): marked range còn trong app không, app giữ
//! selection không rỗng không, preedit mới vượt giới hạn B11 (8 grapheme — Swift `String.count`).

/// Chiến lược xuất (khớp `OutputStrategy` của macOS / `textvn_strategy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImkStrategy {
    /// Marked text (`setMarkedText`).
    Preedit,
    /// `deleteBackward:` ×n + chèn.
    BackspaceType,
    /// Thay selection thật (B1), không backspace.
    SelectionReplace,
    /// Như BackspaceType trên macOS (P2-1 §6.3).
    ForwardAsCommit,
    /// Không đụng text (trừ REPLACE + preedit rỗng: Mode EN/gõ tắt).
    Passthrough,
}

/// Outcome engine đã giải mã.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImkOutcome {
    /// PASS.
    Pass,
    /// REPLACE.
    Replace {
        /// Số code point engine sở hữu cần xoá.
        delete_count: usize,
        /// Text chèn khi áp như chữ thật.
        insert: String,
        /// Preedit mới (rỗng = thay đổi text THẬT: macro, auto-capitalize — F5).
        preedit: String,
    },
    /// COMMIT (ký tự ranh giới, B2).
    Commit {
        /// Ký tự ranh giới.
        insert: String,
    },
    /// RESTORE (B5/Esc).
    Restore {
        /// Số code point cần xoá.
        delete_count: usize,
        /// Chuỗi gõ gốc.
        insert: String,
    },
}

/// Trạng thái/đo đạc phía adapter lúc áp.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImkState {
    /// Marked adapter đang theo dõi (`MarkedState.text`).
    pub marked: String,
    /// App còn marked range (`markedRange().location != NSNotFound`).
    pub marked_range_present: bool,
    /// App giữ selection không rỗng.
    pub selection_nonempty: bool,
    /// Preedit mới vượt giới hạn B11 (adapter đếm grapheme).
    pub preedit_exceeds_limit: bool,
}

/// Nơi chèn text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertAt {
    /// Tại caret (`replacementRange = NSNotFound`).
    Caret,
    /// Thay nguyên marked range của app.
    MarkedRange,
    /// Thay selection hiện tại (B1).
    Selection,
}

/// Một thao tác adapter thực thi theo thứ tự.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImkOp {
    /// `setMarkedText("")` + xoá marked của adapter (gỡ glyph, KHÔNG commit).
    RetractMarked,
    /// `deleteBackward:` ×n; app từ chối ⇒ adapter dừng và fail-open.
    DeleteBackward(usize),
    /// `setMarkedText(text)` (caret cuối) + ghi marked của adapter.
    SetMarked(String),
    /// Chèn text.
    Insert {
        /// Text.
        text: String,
        /// Vị trí.
        at: InsertAt,
    },
    /// Xoá marked của adapter (không đụng app).
    ClearMarkedState,
    /// Adapter reset engine (B11 commit-early).
    ResetEngine,
}

/// E116 (SF-14): engine trả PASS khi marked còn mở — adapter chốt marked thành text thật; có reset engine
/// không? Phím SINH CHỮ (space, dấu câu, chữ — `KeyKind::Char`) ⇒ GIỮ engine: app tự chèn đúng ký tự engine
/// đã ghi vào buffer câu, document khớp ⇒ Trợ lý (Mode 2 ở `.`, Ctrl+Space), dự đoán, viết hoa đầu câu còn
/// ngữ cảnh (như TSF/Linux). Phím khác (điều hướng, F-key, phím chết…) ⇒ reset như cũ (vòng 43 — app có
/// thể dời caret mà engine không thấy). Trước E116 mọi PASS có marked đều reset ⇒ chiến lược Preedit mất
/// câu ở mỗi cuối từ.
/// Chord (Cmd/Ctrl/Option/Meta + phím — dán, phím tắt app, ký tự Option) ⇒ reset như cũ.
#[must_use]
pub fn pass_keeps_sentence(vk: u32, ch: u32, mods: u32) -> bool {
    use textvn_core::keymap::{MOD_ALT, MOD_CTRL, MOD_META, MOD_SUPER};
    mods & (MOD_CTRL | MOD_ALT | MOD_SUPER | MOD_META) == 0
        && matches!(
            crate::compose::KeyKind::classify_with_mods(vk, ch, mods),
            crate::compose::KeyKind::Char(_)
        )
}

/// LOOP-5f: outcome dạng MƯỢN (không chép chuỗi) — đầu vào của [`plan_imk_ref`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImkOutcomeRef<'a> {
    /// PASS.
    Pass,
    /// REPLACE (xem [`ImkOutcome::Replace`]).
    Replace {
        /// Số code point engine sở hữu cần xoá.
        delete_count: usize,
        /// Text chèn khi áp như chữ thật.
        insert: &'a str,
        /// Preedit mới.
        preedit: &'a str,
    },
    /// COMMIT.
    Commit {
        /// Ký tự ranh giới.
        insert: &'a str,
    },
    /// RESTORE.
    Restore {
        /// Số code point cần xoá.
        delete_count: usize,
        /// Chuỗi gõ gốc.
        insert: &'a str,
    },
}

/// LOOP-5f: trạng thái adapter dạng MƯỢN (xem [`ImkState`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImkStateRef<'a> {
    /// Marked adapter đang theo dõi.
    pub marked: &'a str,
    /// App còn marked range.
    pub marked_range_present: bool,
    /// App giữ selection không rỗng.
    pub selection_nonempty: bool,
    /// Preedit mới vượt giới hạn B11.
    pub preedit_exceeds_limit: bool,
}

/// LOOP-5f: một thao tác dạng MƯỢN (xem [`ImkOp`]). `Insert` chèn `head` rồi `tail` như MỘT lần chèn
/// (COMMIT khi app còn marked = marked + ranh giới — trước đây `format!`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImkOpRef<'a> {
    /// Xem [`ImkOp::RetractMarked`].
    RetractMarked,
    /// Xem [`ImkOp::DeleteBackward`].
    DeleteBackward(usize),
    /// Xem [`ImkOp::SetMarked`].
    SetMarked(&'a str),
    /// Xem [`ImkOp::Insert`]; text = `head` + `tail`.
    Insert {
        /// Phần đầu.
        head: &'a str,
        /// Phần sau (thường rỗng).
        tail: &'a str,
        /// Vị trí.
        at: InsertAt,
    },
    /// Xem [`ImkOp::ClearMarkedState`].
    ClearMarkedState,
    /// Xem [`ImkOp::ResetEngine`].
    ResetEngine,
}

/// Số thao tác tối đa của một kế hoạch (Retract + Delete + Insert + Reset — B11).
pub const IMK_PLAN_MAX_OPS: usize = 4;

/// LOOP-5f: kế hoạch IMK cỡ cố định trên ngăn xếp — 0 cấp phát.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImkPlan<'a> {
    ops: [ImkOpRef<'a>; IMK_PLAN_MAX_OPS],
    len: usize,
}

impl<'a> ImkPlan<'a> {
    fn new() -> Self {
        Self {
            ops: [ImkOpRef::ClearMarkedState; IMK_PLAN_MAX_OPS],
            len: 0,
        }
    }

    fn push(&mut self, op: ImkOpRef<'a>) {
        // Bất biến: mọi nhánh của `plan_imk_ref` đẩy ≤ IMK_PLAN_MAX_OPS thao tác (test khoá).
        debug_assert!(self.len < IMK_PLAN_MAX_OPS, "ImkPlan tràn");
        if self.len < IMK_PLAN_MAX_OPS {
            self.ops[self.len] = op;
            self.len += 1;
        }
    }

    /// Các thao tác theo thứ tự áp.
    #[must_use]
    pub fn ops(&self) -> &[ImkOpRef<'a>] {
        &self.ops[..self.len]
    }
}

/// Kế hoạch áp `outcome` theo `strategy` (thứ tự quyết định = `ApplyReplace.apply`) — bản sở hữu cho
/// C ABI `ime_imk_plan` và test; quyết định nằm DUY NHẤT ở [`plan_imk_ref`] (G22).
#[must_use]
pub fn plan_imk(outcome: &ImkOutcome, strategy: ImkStrategy, st: &ImkState) -> Vec<ImkOp> {
    let o = match outcome {
        ImkOutcome::Pass => ImkOutcomeRef::Pass,
        ImkOutcome::Replace {
            delete_count,
            insert,
            preedit,
        } => ImkOutcomeRef::Replace {
            delete_count: *delete_count,
            insert,
            preedit,
        },
        ImkOutcome::Commit { insert } => ImkOutcomeRef::Commit { insert },
        ImkOutcome::Restore {
            delete_count,
            insert,
        } => ImkOutcomeRef::Restore {
            delete_count: *delete_count,
            insert,
        },
    };
    let s = ImkStateRef {
        marked: &st.marked,
        marked_range_present: st.marked_range_present,
        selection_nonempty: st.selection_nonempty,
        preedit_exceeds_limit: st.preedit_exceeds_limit,
    };
    plan_imk_ref(o, strategy, s)
        .ops()
        .iter()
        .map(|op| match *op {
            ImkOpRef::RetractMarked => ImkOp::RetractMarked,
            ImkOpRef::DeleteBackward(n) => ImkOp::DeleteBackward(n),
            ImkOpRef::SetMarked(t) => ImkOp::SetMarked(t.to_owned()),
            ImkOpRef::Insert { head, tail, at } => ImkOp::Insert {
                text: [head, tail].concat(),
                at,
            },
            ImkOpRef::ClearMarkedState => ImkOp::ClearMarkedState,
            ImkOpRef::ResetEngine => ImkOp::ResetEngine,
        })
        .collect()
}

/// LOOP-5f: kế hoạch áp trên dữ liệu MƯỢN — nguồn quyết định duy nhất, 0 cấp phát.
#[must_use]
pub fn plan_imk_ref<'a>(
    outcome: ImkOutcomeRef<'a>,
    strategy: ImkStrategy,
    st: ImkStateRef<'a>,
) -> ImkPlan<'a> {
    let mut ops = ImkPlan::new();
    match outcome {
        ImkOutcomeRef::Pass => {}
        ImkOutcomeRef::Replace {
            delete_count,
            insert,
            preedit,
        } => match strategy {
            ImkStrategy::Preedit if preedit.is_empty() => {
                backspace_type(&mut ops, delete_count, insert, st);
            }
            ImkStrategy::Preedit => preedit_replace(&mut ops, delete_count, preedit, st),
            ImkStrategy::SelectionReplace => {
                if st.selection_nonempty && st.marked.is_empty() {
                    ops.push(ImkOpRef::Insert {
                        head: insert,
                        tail: "",
                        at: InsertAt::Selection,
                    });
                } else {
                    backspace_type(&mut ops, delete_count, insert, st);
                }
            }
            ImkStrategy::BackspaceType | ImkStrategy::ForwardAsCommit => {
                backspace_type(&mut ops, delete_count, insert, st);
            }
            ImkStrategy::Passthrough => {
                if preedit.is_empty() {
                    backspace_type(&mut ops, delete_count, insert, st);
                }
            }
        },
        ImkOutcomeRef::Commit { insert } => {
            let at = if st.marked.is_empty() || !st.marked_range_present {
                // Không marked, hoặc app đã tự commit marked (F9) — chèn thêm pending là nhân đôi.
                ImkOpRef::Insert {
                    head: insert,
                    tail: "",
                    at: InsertAt::Caret,
                }
            } else {
                ImkOpRef::Insert {
                    head: st.marked,
                    tail: insert,
                    at: InsertAt::MarkedRange,
                }
            };
            ops.push(at);
            ops.push(ImkOpRef::ClearMarkedState);
        }
        ImkOutcomeRef::Restore {
            delete_count,
            insert,
        } => backspace_type(&mut ops, delete_count, insert, st),
    }
    ops
}

/// Thu hồi marked (nếu có) rồi xoá phần chữ thật.
fn retract_and_delete(ops: &mut ImkPlan<'_>, delete_count: usize, st: ImkStateRef<'_>) {
    let marked_cp = st.marked.chars().count();
    if marked_cp > 0 {
        ops.push(ImkOpRef::RetractMarked);
    }
    let real = delete_count.saturating_sub(marked_cp);
    if real > 0 {
        ops.push(ImkOpRef::DeleteBackward(real));
    }
}

fn backspace_type<'a>(
    ops: &mut ImkPlan<'a>,
    delete_count: usize,
    insert: &'a str,
    st: ImkStateRef<'a>,
) {
    retract_and_delete(ops, delete_count, st);
    ops.push(ImkOpRef::Insert {
        head: insert,
        tail: "",
        at: InsertAt::Caret,
    });
}

fn preedit_replace<'a>(
    ops: &mut ImkPlan<'a>,
    delete_count: usize,
    preedit: &'a str,
    st: ImkStateRef<'a>,
) {
    retract_and_delete(ops, delete_count, st);
    if st.preedit_exceeds_limit {
        // B11 (P2-1 §7): commit TOÀN BỘ preedit mới (gồm phím vừa gõ) thành text thật rồi reset
        // engine — chỉ commit marked cũ rồi nuốt phím là mất ký tự thứ 9 (MAC-032).
        ops.push(ImkOpRef::Insert {
            head: preedit,
            tail: "",
            at: InsertAt::Caret,
        });
        ops.push(ImkOpRef::ResetEngine);
    } else {
        ops.push(ImkOpRef::SetMarked(preedit));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(marked: &str) -> ImkState {
        ImkState {
            marked: marked.into(),
            marked_range_present: !marked.is_empty(),
            ..ImkState::default()
        }
    }

    fn replace(del: usize, insert: &str, preedit: &str) -> ImkOutcome {
        ImkOutcome::Replace {
            delete_count: del,
            insert: insert.into(),
            preedit: preedit.into(),
        }
    }

    #[test]
    fn preedit_retracts_marked_then_deletes_only_real_text_f3() {
        // `passed` "ti" đã vào document + marked "e" ⇒ owned 3; xoá thật 2.
        let ops = plan_imk(&replace(3, "tiê", "tiê"), ImkStrategy::Preedit, &st("e"));
        assert_eq!(
            ops,
            vec![
                ImkOp::RetractMarked,
                ImkOp::DeleteBackward(2),
                ImkOp::SetMarked("tiê".into())
            ]
        );
    }

    #[test]
    fn preedit_empty_replace_is_real_text_change_f5() {
        let ops = plan_imk(&replace(2, "Ko", ""), ImkStrategy::Preedit, &st(""));
        assert_eq!(
            ops,
            vec![
                ImkOp::DeleteBackward(2),
                ImkOp::Insert {
                    text: "Ko".into(),
                    at: InsertAt::Caret
                }
            ]
        );
    }

    #[test]
    fn b11_commit_early_then_reset() {
        let mut s = st("nghiêngg");
        s.preedit_exceeds_limit = true;
        let ops = plan_imk(&replace(8, "", "nghiênggx"), ImkStrategy::Preedit, &s);
        assert_eq!(
            ops,
            vec![
                ImkOp::RetractMarked,
                ImkOp::Insert {
                    text: "nghiênggx".into(),
                    at: InsertAt::Caret
                },
                ImkOp::ResetEngine
            ]
        );
    }

    #[test]
    fn commit_replaces_marked_range_or_only_boundary_when_app_committed_f9() {
        let ops = plan_imk(
            &ImkOutcome::Commit { insert: " ".into() },
            ImkStrategy::Preedit,
            &st("việt"),
        );
        assert_eq!(
            ops,
            vec![
                ImkOp::Insert {
                    text: "việt ".into(),
                    at: InsertAt::MarkedRange
                },
                ImkOp::ClearMarkedState
            ]
        );
        let mut gone = st("việt");
        gone.marked_range_present = false;
        let ops = plan_imk(
            &ImkOutcome::Commit { insert: " ".into() },
            ImkStrategy::Preedit,
            &gone,
        );
        assert_eq!(
            ops[0],
            ImkOp::Insert {
                text: " ".into(),
                at: InsertAt::Caret
            }
        );
    }

    #[test]
    fn selection_replace_only_with_real_selection_and_no_marked_b1() {
        let mut s = st("");
        s.selection_nonempty = true;
        let ops = plan_imk(&replace(3, "abc", ""), ImkStrategy::SelectionReplace, &s);
        assert_eq!(
            ops,
            vec![ImkOp::Insert {
                text: "abc".into(),
                at: InsertAt::Selection
            }]
        );
        let ops = plan_imk(
            &replace(3, "abc", ""),
            ImkStrategy::SelectionReplace,
            &st("x"),
        );
        assert_eq!(ops[0], ImkOp::RetractMarked);
    }

    #[test]
    fn passthrough_only_applies_mode_en_replace_and_pass_is_noop() {
        assert!(plan_imk(&replace(1, "a", "b"), ImkStrategy::Passthrough, &st("")).is_empty());
        assert_eq!(
            plan_imk(&replace(1, "the", ""), ImkStrategy::Passthrough, &st("")).len(),
            2
        );
        assert!(plan_imk(&ImkOutcome::Pass, ImkStrategy::Preedit, &st("x")).is_empty());
    }

    const ALL_STRATEGIES: [ImkStrategy; 5] = [
        ImkStrategy::Preedit,
        ImkStrategy::BackspaceType,
        ImkStrategy::SelectionReplace,
        ImkStrategy::ForwardAsCommit,
        ImkStrategy::Passthrough,
    ];

    fn all_outcomes() -> Vec<ImkOutcome> {
        vec![
            ImkOutcome::Pass,
            replace(0, "a", "a"),
            replace(3, "tiê", "tiê"),
            replace(2, "Ko", ""),
            replace(8, "", "nghiênggx"),
            ImkOutcome::Commit { insert: " ".into() },
            ImkOutcome::Commit {
                insert: String::new(),
            },
            ImkOutcome::Restore {
                delete_count: 3,
                insert: "sort".into(),
            },
        ]
    }

    fn all_states() -> Vec<ImkState> {
        let mut v = Vec::new();
        for marked in ["", "e", "việt", "nghiêngg"] {
            for bits in 0u8..8 {
                v.push(ImkState {
                    marked: marked.into(),
                    marked_range_present: bits & 1 != 0,
                    selection_nonempty: bits & 2 != 0,
                    preedit_exceeds_limit: bits & 4 != 0,
                });
            }
        }
        v
    }

    fn to_ref(o: &ImkOutcome) -> ImkOutcomeRef<'_> {
        match o {
            ImkOutcome::Pass => ImkOutcomeRef::Pass,
            ImkOutcome::Replace {
                delete_count,
                insert,
                preedit,
            } => ImkOutcomeRef::Replace {
                delete_count: *delete_count,
                insert,
                preedit,
            },
            ImkOutcome::Commit { insert } => ImkOutcomeRef::Commit { insert },
            ImkOutcome::Restore {
                delete_count,
                insert,
            } => ImkOutcomeRef::Restore {
                delete_count: *delete_count,
                insert,
            },
        }
    }

    /// LOOP-5f dương: bản mượn và bản sở hữu cho CÙNG chuỗi thao tác trên toàn ma trận
    /// chiến lược × outcome × trạng thái (một nguồn quyết định — G22).
    #[test]
    fn loop5f_plan_ref_matches_owned_plan_everywhere() {
        let mut checked = 0usize;
        for o in all_outcomes() {
            for s in ALL_STRATEGIES {
                for st in all_states() {
                    let owned = plan_imk(&o, s, &st);
                    let sr = ImkStateRef {
                        marked: &st.marked,
                        marked_range_present: st.marked_range_present,
                        selection_nonempty: st.selection_nonempty,
                        preedit_exceeds_limit: st.preedit_exceeds_limit,
                    };
                    let plan = plan_imk_ref(to_ref(&o), s, sr);
                    assert_eq!(plan.ops().len(), owned.len(), "{o:?} {s:?} {st:?}");
                    for (r, w) in plan.ops().iter().zip(&owned) {
                        let same = match (*r, w) {
                            (
                                ImkOpRef::Insert { head, tail, at },
                                ImkOp::Insert { text, at: a2 },
                            ) => format!("{head}{tail}") == *text && at == *a2,
                            (ImkOpRef::SetMarked(t), ImkOp::SetMarked(t2)) => t == t2,
                            (ImkOpRef::DeleteBackward(n), ImkOp::DeleteBackward(n2)) => n == *n2,
                            (ImkOpRef::RetractMarked, ImkOp::RetractMarked)
                            | (ImkOpRef::ClearMarkedState, ImkOp::ClearMarkedState)
                            | (ImkOpRef::ResetEngine, ImkOp::ResetEngine) => true,
                            _ => false,
                        };
                        assert!(same, "{r:?} != {w:?} cho {o:?} {s:?} {st:?}");
                    }
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 8 * 5 * 32);
    }

    /// LOOP-5f biên: kế hoạch không bao giờ vượt `IMK_PLAN_MAX_OPS`, và B11 có marked chạm đúng trần.
    #[test]
    fn loop5f_plan_never_exceeds_fixed_capacity_and_b11_hits_it() {
        let mut max_seen = 0usize;
        for o in all_outcomes() {
            for s in ALL_STRATEGIES {
                for st in all_states() {
                    max_seen = max_seen.max(plan_imk(&o, s, &st).len());
                }
            }
        }
        assert_eq!(max_seen, IMK_PLAN_MAX_OPS);
        let st = ImkStateRef {
            marked: "e",
            preedit_exceeds_limit: true,
            ..ImkStateRef::default()
        };
        let plan = plan_imk_ref(
            ImkOutcomeRef::Replace {
                delete_count: 3,
                insert: "",
                preedit: "nghiênggx",
            },
            ImkStrategy::Preedit,
            st,
        );
        assert_eq!(
            plan.ops(),
            &[
                ImkOpRef::RetractMarked,
                ImkOpRef::DeleteBackward(2),
                ImkOpRef::Insert {
                    head: "nghiênggx",
                    tail: "",
                    at: InsertAt::Caret
                },
                ImkOpRef::ResetEngine
            ]
        );
    }

    /// LOOP-5f âm: COMMIT khi app đã tự commit marked (F9) KHÔNG chèn lại marked; COMMIT có marked
    /// chèn marked + ranh giới là MỘT thao tác (head/tail), không tách hai lần chèn.
    #[test]
    fn loop5f_commit_head_tail_single_insert_and_no_duplicate_marked() {
        let gone = ImkStateRef {
            marked: "việt",
            marked_range_present: false,
            ..ImkStateRef::default()
        };
        let plan = plan_imk_ref(
            ImkOutcomeRef::Commit { insert: " " },
            ImkStrategy::Preedit,
            gone,
        );
        assert_eq!(
            plan.ops()[0],
            ImkOpRef::Insert {
                head: " ",
                tail: "",
                at: InsertAt::Caret
            }
        );
        let live = ImkStateRef {
            marked_range_present: true,
            ..gone
        };
        let plan = plan_imk_ref(
            ImkOutcomeRef::Commit { insert: " " },
            ImkStrategy::Preedit,
            live,
        );
        assert_eq!(
            plan.ops(),
            &[
                ImkOpRef::Insert {
                    head: "việt",
                    tail: " ",
                    at: InsertAt::MarkedRange
                },
                ImkOpRef::ClearMarkedState
            ]
        );
    }

    #[test]
    fn restore_uses_backspace_type_for_every_strategy() {
        for s in [
            ImkStrategy::Preedit,
            ImkStrategy::BackspaceType,
            ImkStrategy::SelectionReplace,
            ImkStrategy::ForwardAsCommit,
            ImkStrategy::Passthrough,
        ] {
            let ops = plan_imk(
                &ImkOutcome::Restore {
                    delete_count: 3,
                    insert: "sort".into(),
                },
                s,
                &st("sỏ"),
            );
            assert_eq!(
                ops,
                vec![
                    ImkOp::RetractMarked,
                    ImkOp::DeleteBackward(1),
                    ImkOp::Insert {
                        text: "sort".into(),
                        at: InsertAt::Caret
                    }
                ]
            );
        }
    }
}
