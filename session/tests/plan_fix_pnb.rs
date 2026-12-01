// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-23b-2 + QA-PNB — luật LẬP KẾ HOẠCH sửa câu của Trợ lý, kiểm trên nguồn DUY NHẤT (`textvn_session::assist`:
//! `plan_issues` → `textvn_assist::plan_sentence_fix`, `plan_auto_fix`, `plan_user_fix`). Trước SF-23b-2 các ca này chỉ
//! có ở bản sao mã cũ của TSF (`plan_sentence_auto_fix` trong `adapters/windows-tsf/src/assist.rs` — đã gỡ); nay chuyển
//! sang session để luật vẫn được khoá khi chỉ còn một đường gõ. Dương / âm / biên:
//! - E26: nhiều lỗi objective trong một câu sửa hết một lần, đúng thứ tự, không chồng lấn.
//! - Chỉ sửa phần ĐUÔI từ lỗi đầu tiên (không gõ lại cả câu).
//! - Lỗi chỉ-gợi-ý (chính tả `auto_fixable = false`) KHÔNG vào Mode 2; vào khi người dùng chủ động (R2-131).
//! - Q-2: L6 (chữ thường đầu câu) ở vị trí > 0 THAY ký tự, không XOÁ.
//! - Q-5 / R-11: không đếm được glyph (0) ⇒ không sửa.
//! - Biên: câu rỗng, không lỗi, lỗi ở ký tự cuối, span chạm biên câu.

use textvn_assist::IssueKind as K;
use textvn_session::assist::{plan_issues, PlanIssue};

fn raw(kind: K, start: usize, end: usize, suggest: &str) -> PlanIssue {
    PlanIssue {
        kind,
        start,
        end,
        auto_fixable: true,
        confidence: 90,
        suggest: suggest.to_string(),
    }
}

fn apply(sentence: &str, raws: &[PlanIssue], explicit: bool) -> Option<(usize, String, usize)> {
    let issues = plan_issues(sentence, raws, explicit);
    let p = textvn_assist::plan_sentence_fix(sentence, &issues)?;
    let prefix: String = sentence.chars().take(p.delete_from).collect();
    Some((
        p.delete_from,
        format!("{prefix}{}", p.replacement),
        p.fixed_count,
    ))
}

#[test]
fn e26_nhieu_loi_objective_sua_het_mot_lan() {
    // "hôm nay tôi tôi đi  học ." — L6 0..3, lặp từ 12..15, khoảng trắng kép 18..20, thừa cách trước dấu 23..24.
    let s = "hôm nay tôi tôi đi  học .";
    let raws = [
        raw(K::LowercaseSentenceStart, 0, 3, "Hôm"),
        raw(K::DuplicateWord, 12, 15, "tôi"),
        raw(K::DoubleSpace, 18, 20, " "),
        raw(K::SpaceBeforePunct, 23, 24, ""),
    ];
    let (from, fixed, n) = apply(s, &raws, false).expect("kế hoạch");
    assert_eq!(fixed, "Hôm nay tôi đi học.");
    assert_eq!((from, n), (0, 4));
}

#[test]
fn chi_sua_phan_duoi_tu_loi_dau_tien() {
    let s = "Tôi nghĩ rằng nghiã là đúng.";
    let (from, fixed, n) =
        apply(s, &[raw(K::DiacriticTypo, 14, 19, "nghĩa")], false).expect("kế hoạch");
    assert_eq!(fixed, "Tôi nghĩ rằng nghĩa là đúng.");
    assert_eq!(
        (from, n),
        (14, 1),
        "chỉ gõ lại từ lỗi đầu tiên tới cuối câu"
    );
}

#[test]
fn loi_chi_goi_y_khong_tu_sua_nhung_nguoi_dung_chu_dong_thi_sua() {
    let s = "Hôm nay tôi thấy môt con mèo.";
    let mut sp = raw(K::Spelling, 17, 20, "một");
    sp.auto_fixable = false;
    assert_eq!(
        apply(s, &[sp.clone()], false),
        None,
        "Mode 2 không sửa lỗi chỉ-gợi-ý"
    );
    let (_, fixed, _) = apply(s, &[sp.clone()], true).expect("R2-131: người dùng bấm Sửa");
    assert_eq!(fixed, "Hôm nay tôi thấy một con mèo.");
    // Âm: chính tả không có gợi ý / gợi ý chứa ký tự điều khiển ⇒ không có gì để sửa kể cả khi chủ động.
    let mut empty = sp.clone();
    empty.suggest.clear();
    assert_eq!(apply(s, &[empty], true), None);
    let mut ctrl = sp;
    ctrl.suggest = "m\u{7}t".into();
    assert_eq!(apply(s, &[ctrl], true), None);
}

#[test]
fn q2_l6_giua_doan_thay_ky_tu_khong_xoa() {
    let s = "Xin chào. bạn khỏe không";
    let (from, fixed, _) =
        apply(s, &[raw(K::LowercaseSentenceStart, 10, 11, "B")], false).expect("kế hoạch");
    assert_eq!(
        fixed, "Xin chào. Bạn khỏe không",
        "L6 ở vị trí > 0 phải THAY, không XOÁ (Q-2)"
    );
    assert_eq!(from, 10);
}

#[test]
fn q5_khong_dem_duoc_glyph_thi_khong_sua() {
    let dict = textvn_assist::syllables::SyllableTones::builtin();
    let s = "hôm nay tôi tôi đi học.";
    assert!(
        textvn_session::assist::plan_auto_fix(s, dict, &[], false, |t| t.chars().count()).is_some(),
        "dương: đếm được glyph ⇒ có kế hoạch"
    );
    assert_eq!(
        textvn_session::assist::plan_auto_fix(s, dict, &[], false, |_| 0),
        None,
        "glyph = 0 ⇒ không sửa (fail-safe Q-5 / R-11)"
    );
    assert_eq!(
        textvn_session::assist::plan_user_fix(s, dict, &[], false, |_| 0),
        None
    );
}

#[test]
fn bien_cau_rong_khong_loi_loi_o_cuoi() {
    assert_eq!(
        apply("", &[raw(K::DuplicateWord, 0, 0, "")], false),
        None,
        "câu rỗng"
    );
    assert_eq!(
        apply("Tôi đi học.", &[], false),
        None,
        "không lỗi ⇒ không kế hoạch"
    );
    // Lỗi chạm ký tự cuối câu.
    let (from, fixed, _) = apply(
        "Tôi đi học ,",
        &[raw(K::SpaceBeforePunct, 10, 11, "")],
        false,
    )
    .expect("kế hoạch");
    assert_eq!(fixed, "Tôi đi học,");
    assert_eq!(from, 10);
    // Âm: span vượt câu ⇒ bị bỏ, không panic, không sửa bừa.
    assert_eq!(
        apply("Tôi đi", &[raw(K::DuplicateWord, 4, 99, "đi")], false),
        None
    );
}

#[test]
fn l3_xoa_khoang_trang_khong_chen_goi_y_khong_nhan_doi_dau_cau() {
    // Âm: `suggest` của L3 chỉ để HIỂN THỊ (dấu câu) — kế hoạch XOÁ span, không chèn (chèn ⇒ "xin chào,, bạn").
    let (from, fixed, _) = apply(
        "xin chào , bạn",
        &[raw(K::SpaceBeforePunct, 8, 9, ",")],
        false,
    )
    .expect("kế hoạch");
    assert_eq!(fixed, "xin chào, bạn");
    assert_eq!(from, 8);
}
