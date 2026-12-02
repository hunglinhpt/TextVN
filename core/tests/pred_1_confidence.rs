// SPDX-License-Identifier: GPL-3.0-or-later
//! PRED-1 QA-PNB: ngưỡng tin cậy chữ mờ, phạt từ chối RSI-5 và hợp đồng ẩn chữ mờ / giữ Tab.

use textvn_core::post::predict::{
    ghost_confidence_score, ghost_meets_confidence, GhostConfidenceInput, GhostKind,
};
use textvn_core::post::predict_confidence_generated::{
    PREDICT_MIN_CONFIDENCE, REJECTION_PENALTY_STEP,
};
use textvn_core::{Action, Engine, EngineOptions, KeyEvent, Method};

fn opts_vi() -> EngineOptions {
    EngineOptions {
        method: Method::Telex,
        enabled: true,
        suggest_vn_complete: true,
        auto_restore_english: true,
        ..Default::default()
    }
}

fn opts_en() -> EngineOptions {
    EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        auto_restore_english: true,
        ..Default::default()
    }
}

fn type_str(e: &mut Engine, doc: &mut Vec<char>, s: &str) {
    for c in s.chars() {
        let k = if c == '\t' {
            KeyEvent {
                vk: textvn_core::keymap::vk::TAB,
                ch: '\t' as u32,
                key_down: true,
                ..KeyEvent::default()
            }
        } else {
            KeyEvent::char_down(c)
        };
        match e.key(&k).action {
            Action::Pass => doc.push(c),
            Action::Commit { insert } => doc.extend(insert),
            Action::Replace {
                delete_count,
                insert,
            }
            | Action::Restore {
                delete_count,
                insert,
            } => {
                let keep = doc.len().saturating_sub(delete_count as usize);
                doc.truncate(keep);
                doc.extend(insert);
            }
        }
    }
}

fn sample_input(kind: GhostKind) -> GhostConfidenceInput {
    GhostConfidenceInput {
        kind,
        typed_chars: 3,
        suffix_chars: 3,
        suffix_starts_with_space: false,
        suffix_is_ascii: true,
        suffix_words: 1,
        has_diacritic: true,
        typed_is_valid_vn_syllable: true,
        typed_is_complete_en_word: false,
        candidate_count: 2,
        personal_count: 0,
        winner_weight: 95,
        second_weight: 89,
        key_words: 1,
        is_chained: false,
        vi_on: true,
        en_context: false,
        at_word_boundary: false,
        rejection_penalty: 0,
    }
}

#[test]
fn pred1_positive_high_confidence_ghosts_show_and_tab_matches() {
    // 1. Âm tiết Việt OPUS tần suất cao: "nguw" -> "người".
    let mut e = Engine::new(opts_vi());
    let mut doc = Vec::new();
    type_str(&mut e, &mut doc, "nguw");
    let ghost = e
        .peek_completion()
        .expect("âm tiết OPUS top 'ngư' phải hiện chữ mờ");
    assert_eq!(ghost, "ời");
    let (_, score) = e.peek_completion_with_score().unwrap();
    assert!(score >= PREDICT_MIN_CONFIDENCE);
    type_str(&mut e, &mut doc, "\t");
    assert_eq!(doc.iter().collect::<String>(), "người");

    // 2. Từ ghép Việt trọng số cao rõ ràng: "cảm" -> " ơn".
    let mut e_comp = Engine::new(opts_vi());
    let mut d_comp = Vec::new();
    type_str(&mut e_comp, &mut d_comp, "camr");
    assert_eq!(e_comp.peek_completion().as_deref(), Some(" ơn"));
    type_str(&mut e_comp, &mut d_comp, "\t");
    assert_eq!(d_comp.iter().collect::<String>(), "cảm ơn");

    // 3. Tiếng Anh tần suất cao: "rele" -> "ase".
    let mut e_en = Engine::new(opts_vi());
    let mut d_en = Vec::new();
    type_str(&mut e_en, &mut d_en, "rele");
    assert_eq!(e_en.peek_completion().as_deref(), Some("ase"));
    type_str(&mut e_en, &mut d_en, "\t");
    assert_eq!(d_en.iter().collect::<String>(), "release");

    // 4. Mode EN compound: "customer" -> " service".
    let mut e_mode_en = Engine::new(opts_en());
    let mut d_mode_en = Vec::new();
    type_str(&mut e_mode_en, &mut d_mode_en, "customer");
    assert_eq!(e_mode_en.peek_completion().as_deref(), Some(" service"));

    // 5. Từ cá nhân đã học trong hồ sơ: "kha" -> "nhpham".
    let mut opts_personal = opts_vi();
    opts_personal.style_words = vec![("khanhpham".to_string(), 2)];
    let mut e_p = Engine::new(opts_personal);
    let mut d_p = Vec::new();
    type_str(&mut e_p, &mut d_p, "kha");
    assert_eq!(e_p.peek_completion().as_deref(), Some("nhpham"));
}

#[test]
fn pred1_negative_low_confidence_or_noise_ghosts_stay_hidden() {
    // 1. Hậu tố 1 chữ ASCII trên từ EN >= 5 chữ đã hoàn chỉnh ("report" -> "s") bị ẩn.
    let mut e_rep = Engine::new(opts_en());
    let mut d_rep = Vec::new();
    type_str(&mut e_rep, &mut d_rep, "report");
    assert_eq!(
        e_rep.peek_completion(),
        None,
        "không hiện chữ mờ hậu tố 1 chữ ASCII trên 'report'"
    );

    // 2. Cụm tĩnh câu dài (>= 4 từ nối tiếp): chữ mờ ẩn để tránh nhiễu, Tab chủ động (R2-120) vẫn hoạt động.
    let mut e_phrase = Engine::new(opts_vi());
    let mut d_phrase = Vec::new();
    type_str(&mut e_phrase, &mut d_phrase, "coongj hoaf");
    assert_eq!(e_phrase.peek_completion(), None);
    if let Some((_, score)) = e_phrase.peek_completion_with_score() {
        assert!(score < PREDICT_MIN_CONFIDENCE);
    }
    type_str(&mut e_phrase, &mut d_phrase, "\t");
    assert_eq!(
        d_phrase.iter().collect::<String>(),
        "cộng hòa xã hội chủ nghĩa Việt Nam"
    );

    // 3. Điểm phạt RSI-5 kéo ứng viên sát ngưỡng xuống dưới PREDICT_MIN_CONFIDENCE.
    let base = GhostConfidenceInput {
        kind: GhostKind::VnStaticPrefix,
        suffix_starts_with_space: true,
        suffix_is_ascii: false,
        winner_weight: 90,
        second_weight: 89,
        candidate_count: 2,
        typed_chars: 3,
        has_diacritic: true,
        rejection_penalty: 0,
        ..sample_input(GhostKind::VnStaticPrefix)
    };
    let s0 = ghost_confidence_score(&base);
    assert!(
        s0 >= PREDICT_MIN_CONFIDENCE,
        "cần base >= {PREDICT_MIN_CONFIDENCE}, thực tế {s0}"
    );
    let penalized = GhostConfidenceInput {
        rejection_penalty: 1,
        ..base
    };
    let s1 = ghost_confidence_score(&penalized);
    assert_eq!(s1, s0.saturating_sub(REJECTION_PENALTY_STEP));
    assert!(!ghost_meets_confidence(&penalized));
}

#[test]
fn pred1_boundary_threshold_exact_edge_and_clamping() {
    // Biên ngay đúng PREDICT_MIN_CONFIDENCE vs PREDICT_MIN_CONFIDENCE - 1 qua hook engine.
    let mut e = Engine::new(opts_vi());
    let mut doc = Vec::new();
    type_str(&mut e, &mut doc, "nguw");
    let (cand_ghost, cand_score) = e
        .peek_completion_with_score()
        .expect("ứng viên nền phải tồn tại");
    assert_eq!(cand_ghost, "ời");

    e.set_predict_min_confidence_override(cand_score);
    assert_eq!(
        e.peek_completion().as_deref(),
        Some("ời"),
        "đúng bằng ngưỡng ({cand_score}) phải hiện chữ mờ"
    );
    e.set_predict_min_confidence_override(cand_score.saturating_add(1));
    assert_eq!(
        e.peek_completion(),
        None,
        "trên 1 bậc ngưỡng ({}) không được hiện chữ mờ",
        cand_score + 1
    );

    // Biên saturating to 0 khi rejection_penalty rất lớn & không vượt 1000.
    let max_input = GhostConfidenceInput {
        kind: GhostKind::PhraseMultiWord,
        is_chained: true,
        personal_count: 5,
        ..sample_input(GhostKind::PhraseMultiWord)
    };
    assert!(ghost_confidence_score(&max_input) <= 1000);
    let zero_input = GhostConfidenceInput {
        rejection_penalty: u16::MAX,
        ..max_input
    };
    assert_eq!(ghost_confidence_score(&zero_input), 0);
    assert!(!ghost_meets_confidence(&zero_input));
}
