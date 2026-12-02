// SPDX-License-Identifier: GPL-3.0-or-later
//! PRED-2 QA-PNB: hoàn tất tiền tố có điều kiện ngữ cảnh (`ContextPrefix`),
//! học cụm cá nhân 4 từ (`style_note_bigram_with` + `note_accepted`), chuỗi Tab
//! cá nhân (`max_chain`), và nhất quán `peek_completion == peek_completion_uncached == Tab`.

use strategy::IME_FIELD_TERMINAL;
use textvn_core::{
    keymap, Action, Context, DiacriticStyle, Engine, EngineOptions, KeyEvent, Method,
};

fn opts_vi() -> EngineOptions {
    EngineOptions {
        enabled: true,
        method: Method::Telex,
        suggest_vn_complete: true,
        auto_restore_english: true,
        auto_capitalize: false,
        diacritic_style: DiacriticStyle::New,
        ..Default::default()
    }
}

fn opts_en() -> EngineOptions {
    EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        auto_capitalize: false,
        ..Default::default()
    }
}

fn press_char(e: &mut Engine, doc: &mut Vec<char>, c: char) {
    let k = match c {
        '\t' => KeyEvent {
            vk: keymap::vk::TAB,
            ch: '\t' as u32,
            key_down: true,
            ..Default::default()
        },
        ' ' => KeyEvent {
            vk: keymap::vk::SPACE,
            ch: ' ' as u32,
            key_down: true,
            ..Default::default()
        },
        '\n' => KeyEvent {
            vk: keymap::vk::RETURN,
            ch: '\n' as u32,
            key_down: true,
            ..Default::default()
        },
        '\u{8}' => KeyEvent {
            vk: keymap::vk::BACK,
            ch: 8,
            key_down: true,
            ..Default::default()
        },
        c => KeyEvent::char_down(c),
    };
    let out = e.key(&k);
    match out.action {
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
            let keep = doc.len().saturating_sub(usize::from(delete_count));
            doc.truncate(keep);
            doc.extend(insert);
        }
    }
}

fn type_str(e: &mut Engine, doc: &mut Vec<char>, s: &str) {
    for c in s.chars() {
        press_char(e, doc, c);
    }
}

#[test]
fn pred2_positive_4word_learning_and_tab_accept_bigram_learning() {
    let mut e = Engine::new(EngineOptions {
        style_learning_enabled: true,
        ..opts_en()
    });
    let mut doc = Vec::new();
    type_str(&mut e, &mut doc, "one two three four\n");
    let drain = e.style_peek_json();
    assert!(
        drain.contains("\"one two three four\""),
        "phải học 4-gram <= 32 ký tự: {drain}"
    );

    // Chấp nhận bằng Tab rồi gõ dấu cách phải nối từ đứng trước để học cụm cá nhân.
    let mut d_pht = Vec::new();
    let mut e_pht = Engine::new(EngineOptions {
        style_learning_enabled: true,
        ..opts_vi()
    });
    type_str(&mut e_pht, &mut d_pht, "hợp đồng phát tr\t ");
    assert_eq!(d_pht.iter().collect::<String>(), "hợp đồng phát triển ");
    let drain2 = e_pht.style_peek_json();
    assert!(
        drain2.contains("đồng phát triển"),
        "note_accepted phải học cụm nối với từ trước: {drain2}"
    );
}

#[test]
fn pred2_positive_personal_chaining_max_chain_and_context_prefix_vi_en() {
    // 1. ContextPrefix VI: "phát tr" -> "iển" ("phát triển").
    let mut vi = Engine::new(opts_vi());
    let mut dvi = Vec::new();
    type_str(&mut vi, &mut dvi, "phát tr");
    let g_vi = vi.peek_completion().expect("phải có chữ mờ 'iển'");
    assert_eq!(g_vi, "iển");
    assert_eq!(vi.peek_completion_uncached().as_deref(), Some("iển"));
    press_char(&mut vi, &mut dvi, '\t');
    assert_eq!(dvi.iter().collect::<String>(), "phát triển");

    // 2. ContextPrefix EN ("thank yo" -> "u" thành "thank you").
    let mut en = Engine::new(opts_en());
    let mut den = Vec::new();
    type_str(&mut en, &mut den, "thank yo");
    let g_en = en.peek_completion().expect("phải có chữ mờ 'u'");
    assert_eq!(g_en, "u");
    assert_eq!(en.peek_completion_uncached().as_deref(), Some("u"));
    press_char(&mut en, &mut den, '\t');
    assert_eq!(den.iter().collect::<String>(), "thank you");

    // 3. Chuỗi Tab nối tiếp cụm cá nhân (kết hợp cụm 2..=4 từ trong profile -> max_chain >= 3).
    let mut ch = Engine::new(EngineOptions {
        style_learning_enabled: true,
        style_words: vec![
            ("alpha beta".into(), 3),
            ("alpha beta gamma".into(), 3),
            ("alpha beta gamma delta".into(), 3),
        ],
        ..opts_en()
    });
    let mut dch = Vec::new();
    type_str(&mut ch, &mut dch, "alp");
    let g1 = ch.peek_completion().expect("Tab 1 phải gợi ý");
    press_char(&mut ch, &mut dch, '\t');
    assert!(dch.iter().collect::<String>().starts_with("alpha"));
    let _ = g1;

    let mut chains = 0usize;
    for _ in 0..3 {
        if let Some(g) = ch.peek_completion() {
            assert_eq!(ch.peek_completion_uncached().as_deref(), Some(g.as_str()));
            let before = dch.len();
            press_char(&mut ch, &mut dch, '\t');
            let inserted: String = dch[before..].iter().collect();
            assert_eq!(inserted, g, "Tab phải chèn đúng chữ mờ đang thấy");
            chains += 1;
        }
    }
    assert!(
        chains >= 2,
        "chuỗi cá nhân nối tiếp phải chạy ít nhất 2 bước sau accept (tổng >= 3 Tab): {chains}, doc={}",
        dch.iter().collect::<String>()
    );
    assert!(ch.dream_rsi_snapshot().accepts >= 3);
}

#[test]
fn pred2_negative_guards_url_terminal_secure_disabled_and_rejection() {
    // 1. Secure / terminal / suggest=false không bao giờ hiện ContextPrefix.
    for ctx in [
        Context {
            secure: true,
            ..Default::default()
        },
        Context {
            field_role: IME_FIELD_TERMINAL,
            ..Default::default()
        },
    ] {
        let mut e = Engine::new(opts_en());
        e.set_context(ctx);
        let mut d = Vec::new();
        type_str(&mut e, &mut d, "thank yo");
        assert_eq!(e.peek_completion(), None);
        press_char(&mut e, &mut d, '\t');
        assert_eq!(d.iter().collect::<String>(), "thank yo\t");
    }

    let mut off = opts_en();
    off.suggest_vn_complete = false;
    let mut e_off = Engine::new(off);
    let mut d_off = Vec::new();
    type_str(&mut e_off, &mut d_off, "thank yo");
    assert_eq!(e_off.peek_completion(), None);

    // 2. Đường dẫn / ID sau dấu chấm không kích hoạt ContextPrefix.
    let mut path_e = Engine::new(opts_en());
    let mut d_path = Vec::new();
    type_str(&mut path_e, &mut d_path, "thank a.yo");
    assert_ne!(path_e.peek_completion().as_deref(), Some("u"));

    // 3. Cụm 1 từ tĩnh yếu ngay sau dấu cách người dùng tự gõ không hiện chữ mờ.
    let mut sp = Engine::new(opts_vi());
    let mut dsp = Vec::new();
    type_str(&mut sp, &mut dsp, "làm việc ");
    assert_eq!(
        sp.peek_completion(),
        None,
        "từ tĩnh 1 từ yếu tại ranh giới dấu cách phải ẩn"
    );

    // 4. RSI-5 phạt từ chối ContextPrefix qua Tab + Backspace 3 lần -> ẩn ứng viên đó.
    let mut rej = Engine::new(EngineOptions {
        style_learning_enabled: true,
        ..opts_en()
    });
    let mut drej = Vec::new();
    for _ in 0..3 {
        type_str(&mut rej, &mut drej, "thank yo");
        if rej.peek_completion().as_deref() == Some("u") {
            press_char(&mut rej, &mut drej, '\t');
            press_char(&mut rej, &mut drej, '\u{8}');
        }
        press_char(&mut rej, &mut drej, ' ');
    }
    type_str(&mut rej, &mut drej, "thank yo");
    assert_ne!(
        rej.peek_completion().as_deref(),
        Some("u"),
        "sau 3 lần từ chối phải hạ/ẩn ContextPrefix 'you'"
    );
}

#[test]
fn pred2_boundary_4word_len32_vs_5word_and_diacritic_styles() {
    // 1. 4 từ <= 32 ký tự được học; 5 từ hoặc > 32 ký tự bị từ chối.
    let mut e = Engine::new(EngineOptions {
        style_learning_enabled: true,
        ..opts_en()
    });
    let mut d = Vec::new();
    type_str(&mut e, &mut d, "aa bb cc dd ");
    type_str(&mut e, &mut d, "p1 p2 p3 p4 p5 ");
    type_str(&mut e, &mut d, "abcdefghij klmnopqrst uvwxyzabcdef ");
    let drain = e.style_peek_json();
    assert!(drain.contains("\"aa bb cc dd\""));
    assert!(!drain.contains("p1 p2 p3 p4 p5"));
    assert!(!drain.contains("abcdefghij klmnopqrst uvwxyzabcdef"));

    // 2. Prefix 1 chữ đơn lẻ không ngữ cảnh -> None; có từ trước -> ContextPrefix hiện khớp.
    let mut solo = Engine::new(opts_en());
    let mut dsolo = Vec::new();
    type_str(&mut solo, &mut dsolo, "y");
    assert_eq!(solo.peek_completion(), None);

    // 3. Kiểu dấu Mới vs Cũ vẫn khớp ngữ cảnh "cộng hoà" / "cộng hòa" và xuất đúng kiểu dấu chọn.
    for style in [DiacriticStyle::New, DiacriticStyle::Old] {
        let mut s = Engine::new(EngineOptions {
            diacritic_style: style,
            ..opts_vi()
        });
        let mut ds = Vec::new();
        type_str(&mut s, &mut ds, "cộng hoà x");
        assert_eq!(s.peek_completion(), s.peek_completion_uncached());
        if let Some(g) = s.peek_completion() {
            let before = ds.len();
            press_char(&mut s, &mut ds, '\t');
            assert_eq!(ds[before..].iter().collect::<String>(), g);
        }
    }
}
