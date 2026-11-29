// SPDX-License-Identifier: GPL-3.0-or-later
//! RSI-5 (P0-8 §6 M4) — Kiểm thử tích hợp phạt từ chối có bán rã tất định theo `(ngữ cảnh, ứng viên)`.
//!
//! Dùng `textvn_core::sim` (SIM-1 / G22), không nhân bản vòng áp `Action`.

use strategy::{IME_FIELD_TERMINAL, IME_STRATEGY_PASSTHROUGH};
use textvn_core::keymap::{vk, KeyEvent};
use textvn_core::post::rejection::{DECAY_INTERVAL_TICKS, SUPPRESS_THRESHOLD};
use textvn_core::{sim, Context, Engine, EngineOptions};

fn opts_learning() -> EngineOptions {
    EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        style_learning_enabled: true,
        ..Default::default()
    }
}

fn press_key(e: &mut Engine, doc: &mut Vec<char>, k: &KeyEvent) {
    let out = e.key(k);
    sim::apply(doc, &out.action, k);
}

fn press_char(e: &mut Engine, doc: &mut Vec<char>, c: char) {
    let k = match c {
        ' ' => KeyEvent {
            vk: vk::SPACE,
            ch: ' ' as u32,
            key_down: true,
            ..Default::default()
        },
        '\t' => KeyEvent {
            vk: vk::TAB,
            ch: '\t' as u32,
            key_down: true,
            ..Default::default()
        },
        '\n' => KeyEvent {
            vk: vk::RETURN,
            ch: '\n' as u32,
            key_down: true,
            ..Default::default()
        },
        '\u{8}' => KeyEvent {
            vk: vk::BACK,
            key_down: true,
            ..Default::default()
        },
        '\u{1b}' => KeyEvent {
            vk: vk::ESCAPE,
            key_down: true,
            ..Default::default()
        },
        _ => KeyEvent::char_down(c),
    };
    press_key(e, doc, &k);
}

fn type_str(e: &mut Engine, doc: &mut Vec<char>, s: &str) {
    for c in s.chars() {
        press_char(e, doc, c);
    }
}

/// Tìm tiền tố ngắn nhất dài `>= min_chars` trong danh sách thử cho ra chữ mờ rõ ràng.
fn find_prefix_with_ghost<'a>(
    opts: &EngineOptions,
    prefixes: &[&'a str],
) -> (&'a str, String, String) {
    for &pfx in prefixes {
        let mut e = Engine::new(opts.clone());
        let mut doc = Vec::new();
        type_str(&mut e, &mut doc, pfx);
        if let Some(ghost) = e.peek_completion() {
            let full = format!("{}{ghost}", doc.iter().collect::<String>());
            return (pfx, ghost, full);
        }
    }
    panic!("không tìm thấy tiền tố có chữ mờ trong {prefixes:?}");
}

#[test]
fn explicit_reject_backspace_and_esc_suppresses_and_respects_r2_147() {
    let opts = opts_learning();
    let (pfx, first_ghost, first_full) =
        find_prefix_with_ghost(&opts, &["ph", "rele", "dev", "nghi"]);
    let expected_cand = first_full.to_lowercase();
    let ctx_lower = pfx.to_lowercase();

    for reject_key in ['\u{8}', '\u{1b}'] {
        let mut e = Engine::new(opts.clone());
        let mut doc = Vec::new();
        type_str(&mut e, &mut doc, pfx);
        assert_eq!(e.peek_completion().as_deref(), Some(first_ghost.as_str()));

        press_char(&mut e, &mut doc, '\t');
        press_char(&mut e, &mut doc, reject_key);

        assert!(
            e.rejection_stats().explicit_rejects >= 1,
            "reject_key={reject_key:?} phải ghi explicit_rejects"
        );
        let snap = e.rejection_snapshot();
        assert!(
            snap.iter().any(|(c, w, p)| c == &ctx_lower
                && w == &expected_cand
                && *p >= SUPPRESS_THRESHOLD),
            "phải có ({ctx_lower:?}, {expected_cand:?}) trong snapshot: {snap:?}"
        );
        let peek = e.style_peek_json().to_lowercase();
        let learned = peek.split("\"corrections\"").next().unwrap_or(&peek);
        assert!(
            !learned.contains(&expected_cand),
            "R2-147: ứng viên bị từ chối không được HỌC (mảng words): {peek}"
        );
        assert!(
            peek.contains("\"rejections_full\":true") && peek.contains(&expected_cand),
            "RSI-5 Part 2: bảng phạt đổi ⇒ drain mang ảnh chụp đầy đủ để lưu: {peek}"
        );

        // Xoá/tách từ rồi gõ lại đúng tiền tố đó: ứng viên vừa bị từ chối phải biến mất hoặc nhường chỗ.
        type_str(&mut e, &mut doc, " ");
        let mut d2 = Vec::new();
        e.reset();
        type_str(&mut e, &mut d2, pfx);
        let after_ghost = e.peek_completion();
        if let Some(g) = after_ghost {
            let after_full = format!("{}{g}", d2.iter().collect::<String>()).to_lowercase();
            assert_ne!(
                after_full, expected_cand,
                "ứng viên bị từ chối {expected_cand:?} không được gợi ý lại ngay ở {pfx:?}"
            );
        }
    }
}

#[test]
fn repeated_ignore_suppresses_and_improves_precision_while_following_ghost_and_space_do_not_ignore()
{
    let mut e = Engine::new(opts_learning());
    // Seed 1 từ dài >= 3 ký tự để có chữ mờ chắc chắn ở tiền tố 3+ ký tự và đầu chữ mờ rõ ràng.
    let mut seed_doc = Vec::new();
    type_str(&mut e, &mut seed_doc, "zzqalpha ");
    type_str(&mut e, &mut seed_doc, "zzqalpha ");

    // 1) Gõ Space sau tiền tố 3+ ký tự có chữ mờ ⇒ KHÔNG được tính là ignore.
    let mut doc = Vec::new();
    type_str(&mut e, &mut doc, "zzqa");
    assert_eq!(e.peek_completion().as_deref(), Some("lpha"));
    press_char(&mut e, &mut doc, ' ');
    assert_eq!(
        e.rejection_stats().ignores,
        0,
        "Space kết thúc từ ngắn hơn không phải ignore"
    );

    // 2) Đi theo đúng ký tự đầu của chữ mờ ('l') ⇒ KHÔNG được tính là ignore.
    type_str(&mut e, &mut doc, "zzqa");
    assert_eq!(e.peek_completion().as_deref(), Some("lpha"));
    press_char(&mut e, &mut doc, 'l');
    assert_eq!(
        e.rejection_stats().ignores,
        0,
        "gõ khớp chữ đầu của chữ mờ không phải ignore"
    );
    type_str(&mut e, &mut doc, " ");

    // 2b) Tiếng Việt: chữ mờ bắt đầu bằng chữ có dấu (ví dụ 'á'/'ă'/'â'), gõ chữ nền 'a' cũng KHÔNG ignore.
    let mut vi = Engine::new(opts_learning());
    let mut vi_doc = Vec::new();
    type_str(&mut vi, &mut vi_doc, "zzqbán ");
    type_str(&mut vi, &mut vi_doc, "zzqbán ");
    type_str(&mut vi, &mut vi_doc, "zzqb");
    if let Some(g) = vi.peek_completion() {
        let g0 = g.chars().next().unwrap();
        if "áàảãạăằắẳẵặâầấẩẫậ".contains(g0) {
            press_char(&mut vi, &mut vi_doc, 'a');
            assert_eq!(
                vi.rejection_stats().ignores,
                0,
                "gõ nguyên âm nền Telex cho chữ mờ có dấu {g:?} không phải ignore"
            );
        }
    }

    // 3) Gõ chệch chữ cái khác ('x') tại tiền tố "zzqa" đủ SUPPRESS_THRESHOLD lần
    //    rồi reset ngữ cảnh trước khi hoàn tất từ ⇒ đúng một cặp ("zzqa", "zzqalpha") bị ẩn, giảm nhiễu.
    let mut shown_wrong = 0u32;
    let total_trials = usize::from(SUPPRESS_THRESHOLD) + 2;
    for _ in 0..total_trials {
        e.reset();
        doc.clear();
        type_str(&mut e, &mut doc, "zzqa");
        if e.peek_completion().as_deref() == Some("lpha") {
            shown_wrong += 1;
        }
        press_char(&mut e, &mut doc, 'x');
    }
    let st = e.rejection_stats();
    let snap = e.rejection_snapshot();
    assert!(
        shown_wrong <= u32::from(SUPPRESS_THRESHOLD),
        "shown_wrong={shown_wrong}, st={st:?}, snap={snap:?}"
    );
    assert!(
        st.ignores >= u64::from(SUPPRESS_THRESHOLD),
        "st={st:?}, snap={snap:?}"
    );
    assert!(st.suppressions >= 1, "st={st:?}, snap={snap:?}");

    e.reset();
    doc.clear();
    type_str(&mut e, &mut doc, "zzqa");
    assert_ne!(
        e.peek_completion().as_deref(),
        Some("lpha"),
        "sau {SUPPRESS_THRESHOLD} lần bỏ qua, chữ mờ sai phải bị ẩn (giảm nhiễu)"
    );
}

#[test]
fn deterministic_integer_decay_releases_suppression() {
    let mut e = Engine::new(opts_learning());
    let mut doc = Vec::new();
    type_str(&mut e, &mut doc, "rele");
    let first_ghost = e.peek_completion().expect("phải có chữ mờ cho 'rele'");
    let expected = format!("rele{first_ghost}").to_lowercase();
    press_char(&mut e, &mut doc, '\t');
    press_char(&mut e, &mut doc, '\u{8}');
    e.reset();

    assert!(e
        .rejection_snapshot()
        .iter()
        .any(|(c, w, p)| c == "rele" && w == &expected && *p >= SUPPRESS_THRESHOLD));

    // 1 chu kỳ bán rã (DECAY_INTERVAL_TICKS ranh giới từ): penalty 5 >> 1 == 2 < SUPPRESS_THRESHOLD => hết ẩn.
    let mut d2 = Vec::new();
    for _ in 0..DECAY_INTERVAL_TICKS {
        type_str(&mut e, &mut d2, "ab ");
    }
    e.reset();
    let mut d3 = Vec::new();
    type_str(&mut e, &mut d3, "rele");
    assert_eq!(
        e.peek_completion().as_deref(),
        Some(first_ghost.as_str()),
        "sau 1 chu kỳ bán rã ({DECAY_INTERVAL_TICKS} từ), gợi ý phải được giải phóng"
    );

    // Thêm 2 chu kỳ nữa => 5 >> 3 == 0 => bị dọn khỏi bảng phạt.
    for _ in 0..(DECAY_INTERVAL_TICKS * 2) {
        type_str(&mut e, &mut d3, "ab ");
    }
    assert!(e.rejection_snapshot().is_empty());
    assert!(e.rejection_stats().decayed_evictions >= 1);
}

#[test]
fn accept_forgives_existing_penalty() {
    let opts = opts_learning();
    let mut probe = Engine::new(opts.clone());
    let mut pdoc = Vec::new();
    type_str(&mut probe, &mut pdoc, "rele");
    let ghost = probe.peek_completion().expect("cần chữ mờ cho 'rele'");
    let cand = format!("rele{ghost}").to_lowercase();

    // Cấy điểm phạt sát ngưỡng (SUPPRESS_THRESHOLD - 1) để gợi ý vẫn hiện và Tab nhận lại được.
    let mut e = Engine::new(opts).with_rejections(&[(
        "rele".to_string(),
        cand.clone(),
        SUPPRESS_THRESHOLD - 1,
    )]);
    assert_eq!(e.rejection_snapshot().len(), 1);

    let mut doc = Vec::new();
    type_str(&mut e, &mut doc, "rele");
    assert_eq!(e.peek_completion().as_deref(), Some(ghost.as_str()));
    press_char(&mut e, &mut doc, '\t');
    press_char(&mut e, &mut doc, ' ');

    assert!(
        e.rejection_snapshot().is_empty(),
        "nhận lại bằng Tab + Space phải tha thứ điểm phạt: {:?}",
        e.rejection_snapshot()
    );
    assert!(e.rejection_stats().forgives >= 1);
}

#[test]
fn g8_privacy_blocks_recording_in_secure_terminal_passthrough_and_learning_off() {
    let cases: [(&str, EngineOptions, Context); 4] = [
        (
            "password_secure",
            opts_learning(),
            Context {
                secure: true,
                ..Default::default()
            },
        ),
        (
            "terminal",
            opts_learning(),
            Context {
                field_role: IME_FIELD_TERMINAL,
                ..Default::default()
            },
        ),
        (
            "passthrough_hint",
            opts_learning(),
            Context {
                hint: IME_STRATEGY_PASSTHROUGH,
                ..Default::default()
            },
        ),
        (
            "learning_off",
            EngineOptions {
                style_learning_enabled: false,
                ..opts_learning()
            },
            Context::default(),
        ),
    ];

    for (name, o, ctx) in cases {
        let mut e = Engine::new(o);
        e.set_context(ctx);
        let mut doc = Vec::new();
        type_str(&mut e, &mut doc, "zzqpriv ");
        type_str(&mut e, &mut doc, "zzqpriv ");
        for _ in 0..(SUPPRESS_THRESHOLD + 2) {
            type_str(&mut e, &mut doc, "zzqp");
            let _ = e.peek_completion();
            press_char(&mut e, &mut doc, 'x');
            press_char(&mut e, &mut doc, ' ');
        }
        type_str(&mut e, &mut doc, "rele\t\u{8} ");
        let st = e.rejection_stats();
        assert_eq!(st.explicit_rejects, 0, "{name}: không được ghi explicit");
        assert_eq!(st.ignores, 0, "{name}: không được ghi ignore");
        assert!(
            e.rejection_snapshot().is_empty(),
            "{name}: snapshot phải rỗng"
        );
    }

    // Tắt style_learning_enabled qua set_options phải xoá sạch bảng phạt hiện có.
    let mut e = Engine::new(opts_learning()).with_rejections(&[(
        "rele".into(),
        "release".into(),
        SUPPRESS_THRESHOLD,
    )]);
    assert!(!e.rejection_snapshot().is_empty());
    e.set_options(EngineOptions {
        style_learning_enabled: false,
        ..opts_learning()
    });
    assert!(e.rejection_snapshot().is_empty());
}

#[test]
fn persistence_round_trip_via_snapshot_and_with_rejections() {
    let opts = opts_learning();
    let mut e1 = Engine::new(opts.clone());
    let mut doc = Vec::new();
    type_str(&mut e1, &mut doc, "rele");
    let first_ghost = e1.peek_completion().expect("cần chữ mờ 'rele'");
    let suppressed_full = format!("rele{first_ghost}").to_lowercase();
    press_char(&mut e1, &mut doc, '\t');
    press_char(&mut e1, &mut doc, '\u{8}');

    let snap = e1.rejection_snapshot();
    assert!(!snap.is_empty());

    // Nạp sang engine mới + kèm mục bẩn vi phạm G8 ⇒ mục hợp lệ giữ nguyên, mục bẩn bị lọc bỏ.
    let mut dirty_and_snap = snap.clone();
    dirty_and_snap.push(("pass123".into(), "secret".into(), 9));
    dirty_and_snap.push(("same".into(), "same".into(), 9));
    dirty_and_snap.push(("ok\nbad".into(), "cand".into(), 9));
    let mut e2 = Engine::new(opts).with_rejections(&dirty_and_snap);
    assert_eq!(e2.rejection_snapshot(), snap);

    let mut d2 = Vec::new();
    type_str(&mut e2, &mut d2, "rele");
    if let Some(g) = e2.peek_completion() {
        let full = format!("{}{g}", d2.iter().collect::<String>()).to_lowercase();
        assert_ne!(full, suppressed_full);
    }
}

#[test]
fn next_phrase_rejection_and_r2_173_ghost_equals_real_tab_parity() {
    // 1) Từ chối tường minh cho gợi ý cụm tiếp theo (next-phrase): thử cả ngữ cảnh 1 và 2 từ.
    let mut e = Engine::new(opts_learning());
    e.style_note_word("alpha beta gamma");
    e.style_note_word("alpha beta gamma");
    e.style_note_word("alpha beta delta");
    e.style_note_word("alpha beta delta");
    let _ = e.style_drain_json();

    let mut doc = Vec::new();
    type_str(&mut e, &mut doc, "alpha beta ");
    let np_ghost = e
        .peek_completion()
        .expect("phải gợi ý cụm tiếp theo sau 'alpha beta '");
    assert_eq!(
        e.peek_completion_uncached().as_deref(),
        Some(np_ghost.as_str())
    );

    press_char(&mut e, &mut doc, '\t');
    press_char(&mut e, &mut doc, '\u{8}');
    assert!(e.rejection_stats().explicit_rejects >= 1);

    // Ngữ cảnh 2 từ 'alpha beta' ghi chính xác để lần sau gõ lại 'alpha beta ' không lặp lại ứng viên vừa huỷ.
    let rejected_word = np_ghost.trim().to_lowercase();
    e.reset();
    let mut doc2 = Vec::new();
    type_str(&mut e, &mut doc2, "alpha beta ");
    if let Some(g2) = e.peek_completion() {
        assert_ne!(g2.trim().to_lowercase(), rejected_word);
    }

    // 2) R2-173 parity khi có bảng phạt sống trên cả đường hoàn thành từ và cụm tiếp theo:
    //    peek_completion == peek_completion_uncached == chuỗi Tab thật chèn thêm.
    let mut p = Engine::new(opts_learning());
    let mut pdoc = Vec::new();
    type_str(&mut p, &mut pdoc, "rele\t\u{8} ");
    for probe in ["rele", "ph", "dev", "nghi"] {
        let mut pe = p.clone();
        let mut pd = pdoc.clone();
        type_str(&mut pe, &mut pd, probe);
        let cached = pe.peek_completion();
        let uncached = pe.peek_completion_uncached();
        assert_eq!(
            cached, uncached,
            "peek cached != uncached tại {probe:?} khi có rejection active"
        );
        if let Some(g) = cached {
            let before = pd.len();
            press_char(&mut pe, &mut pd, '\t');
            let inserted: String = pd[before..].iter().collect();
            assert_eq!(
                inserted, g,
                "Tab thật ({inserted:?}) ≠ chữ mờ ({g:?}) tại {probe:?}"
            );
        }
    }
}
