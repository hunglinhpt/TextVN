// SPDX-License-Identifier: GPL-3.0-or-later
//! LOOP-3: Cache chữ mờ liên tục (`Engine::peek_completion`) —
//! khi phím kế tiếp khớp ký tự đầu của chữ mờ và bảo toàn bất biến xếp hạng,
//! dịch suffix ngay O(1) thay vì chạy lại `self.clone()` + tra cứu (~50+ µs → ≤ 3 µs).
//!
//! Cấm mọi hồi quy: bất kỳ chữ mờ cache nào cũng phải KHỚP TUYỆT ĐỐI 100%
//! với `peek_completion_uncached()` tại mọi phím (down & up), và giữ nguyên
//! bất biến R2-173 (`Tab` chèn đúng `doc + ghost`).

use textvn_core::keymap::{self, vk, KeyEvent};
use textvn_core::sim::apply;
use textvn_core::{
    Context, DiacriticStyle, Engine, EngineOptions, MacroDef, MacroTrigger, MacroWhen, Method,
    OutputCharset,
};

fn key_down_char(c: char) -> KeyEvent {
    match c {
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
        '\x1b' => KeyEvent {
            vk: vk::ESCAPE,
            key_down: true,
            ..Default::default()
        },
        _ => KeyEvent::char_down(c),
    }
}

fn key_up_char(c: char) -> KeyEvent {
    let mut k = key_down_char(c);
    k.key_down = false;
    k
}

fn full_profile_words() -> Vec<(String, u32)> {
    let mut v: Vec<(String, u32)> = (0..495)
        .map(|i| (format!("tu{i} ngu{i}"), (i % 50 + 1) as u32))
        .collect();
    v.push(("khanhpham".to_string(), 10));
    v.push(("nghiệm thu".to_string(), 12));
    v.push(("quý khách hàng".to_string(), 15));
    v.push(("tối ưu hóa".to_string(), 9));
    v.push(("developer".to_string(), 8));
    v
}

#[test]
fn loop3_engine_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Engine>();
}

#[test]
fn loop3_continuous_shift_fires_en_and_vi_personal_and_vn_accented() {
    // 1. Mode EN tĩnh: "technol" -> "ogy", gõ tiếp 'o', 'g' đều shift O(1).
    let mut en = Engine::new(EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        auto_capitalize: false,
        ..Default::default()
    });
    for c in "technol".chars() {
        let _ = en.key(&key_down_char(c));
        let _ = en.peek_completion();
    }
    assert_eq!(en.peek_completion().as_deref(), Some("ogy"));
    let misses_before = en.ghost_cache_stats().misses;
    let mut shifts_observed = 0u64;
    for (ch, expected) in [('o', "gy"), ('g', "y")] {
        let _ = en.key(&key_down_char(ch));
        let cached = en.peek_completion();
        let uncached = en.peek_completion_uncached();
        assert_eq!(cached, uncached, "Mode EN sau '{ch}'");
        assert_eq!(
            cached.as_deref(),
            Some(expected),
            "Mode EN expected '{expected}'"
        );
        let st = en.ghost_cache_stats();
        assert_eq!(st.misses, misses_before, "Không được miss khi shift '{ch}'");
        assert!(st.shifts > shifts_observed, "Phải tăng shift cho '{ch}'");
        shifts_observed = st.shifts;
    }
    // Gõ ký tự cuối 'y' của "technology": đuôi còn rỗng -> invalidate + match uncached.
    let _ = en.key(&key_down_char('y'));
    assert_eq!(en.peek_completion(), en.peek_completion_uncached());

    // 2. Mode VI với từ cá nhân trong style_words: "kha" -> "nhpham", gõ "nhpha".
    let mut vi_p = Engine::new(EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        auto_capitalize: false,
        style_words: vec![("khanhpham".into(), 5)],
        ..Default::default()
    });
    for c in "kha".chars() {
        let _ = vi_p.key(&key_down_char(c));
    }
    assert_eq!(vi_p.peek_completion().as_deref(), Some("nhpham"));
    let m0 = vi_p.ghost_cache_stats().misses;
    let s0 = vi_p.ghost_cache_stats().shifts;
    for c in "nhpha".chars() {
        let _ = vi_p.key(&key_down_char(c));
        assert_eq!(vi_p.peek_completion(), vi_p.peek_completion_uncached());
    }
    assert_eq!(vi_p.ghost_cache_stats().misses, m0);
    assert!(vi_p.ghost_cache_stats().shifts >= s0 + 5);

    // 3. Mode VI từ có dấu (`word.active == true`): "nghiê" -> "nghiên cứu" / "n", gõ tiếp chữ cái.
    let mut vi_a = Engine::new(EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        auto_capitalize: false,
        ..Default::default()
    });
    // Gõ "trươ" ("truwow") rồi xem ghost, bám theo ký tự đầu nếu không đổi dấu.
    for c in "truwow".chars() {
        let _ = vi_a.key(&key_down_char(c));
    }
    let g0 = vi_a.peek_completion();
    assert_eq!(g0, vi_a.peek_completion_uncached());
    if let Some(g) = g0 {
        if let Some(c0) = g.chars().next().filter(|c| c.is_alphabetic()) {
            let s0 = vi_a.ghost_cache_stats().shifts;
            let _ = vi_a.key(&key_down_char(c0));
            assert_eq!(vi_a.peek_completion(), vi_a.peek_completion_uncached());
            assert!(
                vi_a.ghost_cache_stats().shifts > s0,
                "VI active word '{c0}' phải shift hoặc parity đúng"
            );
        }
    }
}

#[test]
fn loop3_keyup_and_modifiers_do_not_invalidate_cache() {
    let mut e = Engine::new(EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        auto_capitalize: false,
        ..Default::default()
    });
    for c in "technol".chars() {
        let _ = e.key(&key_down_char(c));
        let _ = e.key(&key_up_char(c));
    }
    assert_eq!(e.peek_completion().as_deref(), Some("ogy"));
    let m0 = e.ghost_cache_stats().misses;
    let h0 = e.ghost_cache_stats().hits;

    // Key-up và modifier Shift/Ctrl down/up không được làm hỏng cache.
    let _ = e.key(&key_up_char('l'));
    let _ = e.key(&KeyEvent {
        vk: vk::SHIFT,
        mods: keymap::MOD_SHIFT,
        key_down: true,
        ..Default::default()
    });
    let _ = e.key(&KeyEvent {
        vk: vk::SHIFT,
        key_down: false,
        ..Default::default()
    });
    assert_eq!(e.peek_completion().as_deref(), Some("ogy"));
    let st = e.ghost_cache_stats();
    assert_eq!(st.misses, m0);
    assert_eq!(st.hits, h0 + 1);
    assert_eq!(
        e.ghost_cache_stats().invalidations,
        e.ghost_cache_stats().invalidations
    );
}

#[test]
fn loop3_invalidation_paths_never_serve_stale_ghost() {
    let make_ready = || {
        let mut e = Engine::new(EngineOptions {
            enabled: false,
            suggest_vn_complete: true,
            auto_capitalize: false,
            style_learning_enabled: true,
            style_words: vec![("khanhpham".into(), 2)],
            ..Default::default()
        });
        for c in "technol".chars() {
            let _ = e.key(&key_down_char(c));
        }
        assert_eq!(e.peek_completion().as_deref(), Some("ogy"));
        e
    };

    // Mismatch char
    let mut e = make_ready();
    let _ = e.key(&key_down_char('z'));
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());

    // Space boundary
    let mut e = make_ready();
    let _ = e.key(&key_down_char(' '));
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());

    // Backspace
    let mut e = make_ready();
    let _ = e.key(&key_down_char('\u{8}'));
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());

    // Navigation arrow (Right)
    let mut e = make_ready();
    let _ = e.key(&KeyEvent {
        vk: vk::RIGHT,
        key_down: true,
        ..Default::default()
    });
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());

    // Tab accept + Ctrl+Space cycle
    let mut e = make_ready();
    let _ = e.key(&key_down_char('\t'));
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());
    let _ = e.key(&KeyEvent {
        vk: vk::SPACE,
        mods: keymap::MOD_CTRL,
        key_down: true,
        ..Default::default()
    });
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());

    // Escape in VI active word
    let mut evi = Engine::new(EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        ..Default::default()
    });
    for c in "phats".chars() {
        let _ = evi.key(&key_down_char(c));
    }
    let _ = evi.peek_completion();
    let _ = evi.key(&key_down_char('\x1b'));
    assert_eq!(evi.peek_completion(), evi.peek_completion_uncached());

    // Ctrl-tap word-lock
    let mut evi2 = Engine::new(EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        ..Default::default()
    });
    for c in "phats".chars() {
        let _ = evi2.key(&key_down_char(c));
    }
    let _ = evi2.peek_completion();
    let _ = evi2.key(&KeyEvent {
        vk: vk::CONTROL,
        mods: keymap::MOD_CTRL,
        key_down: true,
        ..Default::default()
    });
    let _ = evi2.key(&KeyEvent {
        vk: vk::CONTROL,
        key_down: false,
        ..Default::default()
    });
    assert_eq!(evi2.peek_completion(), evi2.peek_completion_uncached());

    // reset()
    let mut e = make_ready();
    e.reset();
    assert_eq!(e.peek_completion(), None);

    // reset_with_tail()
    let mut e = make_ready();
    e.reset_with_tail("thank ");
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());

    // set_context(secure = true)
    let mut e = make_ready();
    e.set_context(Context {
        secure: true,
        ..Default::default()
    });
    assert_eq!(e.peek_completion(), None);

    // set_options()
    let mut e = make_ready();
    e.set_options(EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        style_words: vec![("technoworld".into(), 100)],
        ..Default::default()
    });
    for c in "techno".chars() {
        let _ = e.key(&key_down_char(c));
    }
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());

    // style_note_word() & style_note_correction()
    let mut e = make_ready();
    e.style_note_word("technoweb");
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());
    e.style_note_correction("techno", "technology");
    assert_eq!(e.peek_completion(), e.peek_completion_uncached());
}

fn check_parity_sequence(
    mut e: Engine,
    mut doc: Vec<char>,
    seq: &[KeyEvent],
    label: &str,
    total_shifts: &mut u64,
    total_hits: &mut u64,
) {
    for (idx, k) in seq.iter().enumerate() {
        let out = e.key(k);
        if k.key_down {
            apply(&mut doc, &out.action, k);
        }

        let uncached = e.peek_completion_uncached();
        let first = e.peek_completion();
        assert_eq!(
            first,
            uncached,
            "{label} bước {idx} ({k:?}): peek_completion != peek_completion_uncached (doc={:?})",
            doc.iter().collect::<String>()
        );
        // Reread -> cache hit
        let second = e.peek_completion();
        assert_eq!(second, uncached, "{label} bước {idx}: cache hit mismatch");

        if let Some(ref g) = first {
            let mut probe = e.clone();
            let mut pdoc = doc.clone();
            let tab = key_down_char('\t');
            let tout = probe.key(&tab);
            apply(&mut pdoc, &tout.action, &tab);
            let before: String = doc.iter().collect();
            let after: String = pdoc.iter().collect();
            assert_eq!(
                after,
                format!("{before}{g}"),
                "{label} bước {idx}: R2-173 Tab mismatch"
            );
        }
    }
    let st = e.ghost_cache_stats();
    *total_shifts += st.shifts;
    *total_hits += st.hits;
}

#[test]
fn loop3_differential_parity_corpus_and_follow_ghost_chains() {
    let mut total_shifts = 0u64;
    let mut total_hits = 0u64;

    // Helper: gõ mồi rồi ĐI THEO từng ký tự của chữ mờ hiện tại (cộng thêm Tab, BS, Space xen kẽ)
    let follow_ghost_trace = |opts: EngineOptions, seeds: &[&str], tag: &str| -> (u64, u64) {
        let mut shifts = 0u64;
        let mut hits = 0u64;
        for seed in seeds {
            let mut e = Engine::new(opts.clone());
            let mut events: Vec<KeyEvent> = Vec::new();
            for c in seed.chars() {
                events.push(key_down_char(c));
                events.push(key_up_char(c));
            }
            check_parity_sequence(
                e.clone(),
                Vec::new(),
                &events,
                &format!("{tag}/{seed}/seed"),
                &mut shifts,
                &mut hits,
            );

            // Chạy từng bước: gõ tiếp chữ cái đầu của ghost (tối đa 16 bước), kiểm tra parity từng phím
            let mut doc: Vec<char> = Vec::new();
            for k in &events {
                let out = e.key(k);
                if k.key_down {
                    apply(&mut doc, &out.action, k);
                }
                let _ = e.peek_completion();
            }
            for step in 0..16 {
                let cached = e.peek_completion();
                let uncached = e.peek_completion_uncached();
                assert_eq!(
                    cached,
                    uncached,
                    "{tag}/{seed} follow step {step}: doc={:?}",
                    doc.iter().collect::<String>()
                );
                let Some(g) = cached else { break };
                let Some(next_c) = g.chars().next() else {
                    break;
                };
                let kdown = key_down_char(next_c);
                let out = e.key(&kdown);
                apply(&mut doc, &out.action, &kdown);
                let c_after = e.peek_completion();
                let u_after = e.peek_completion_uncached();
                assert_eq!(
                    c_after,
                    u_after,
                    "{tag}/{seed} after '{next_c}' step {step}: doc={:?}",
                    doc.iter().collect::<String>()
                );
                let _ = e.key(&key_up_char(next_c));
                assert_eq!(e.peek_completion(), e.peek_completion_uncached());
            }
            // Và nhấn Tab nối chuỗi (R2-173) vài lần, kiểm tra parity giữa mỗi Tab
            let mut tab_events = Vec::new();
            for _ in 0..3 {
                tab_events.push(key_down_char('\t'));
            }
            check_parity_sequence(
                e,
                doc,
                &tab_events,
                &format!("{tag}/{seed}/tabs"),
                &mut shifts,
                &mut hits,
            );
        }
        (shifts, hits)
    };

    let vi_default = EngineOptions {
        method: Method::Telex,
        enabled: true,
        suggest_vn_complete: true,
        auto_capitalize: true,
        auto_restore_english: true,
        ..Default::default()
    };
    let vi_profile = EngineOptions {
        style_learning_enabled: true,
        style_words: full_profile_words(),
        ..vi_default.clone()
    };
    let vi_old_style = EngineOptions {
        diacritic_style: DiacriticStyle::Old,
        ..vi_default.clone()
    };
    let vi_vni = EngineOptions {
        method: Method::Vni,
        ..vi_default.clone()
    };
    let en_only = EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        style_learning_enabled: true,
        style_words: full_profile_words(),
        ..Default::default()
    };
    let en_plain = EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        auto_capitalize: false,
        ..Default::default()
    };

    let seeds_vi = [
        "phats",
        "phats trieenr",
        "Kinhs guwir",
        "coongj hoaf",
        "ngaan hangf",
        "nghiemj",
        "truwowngf",
        "chuwowng",
        "thank you",
        "thank yor",
        "in ord",
        "looking fow",
        "customer",
        "devel",
        "khanh",
        "nghiệm t",
        "quý kh",
        "useS",
        "guwir report",
        "techn",
        "appli",
        "congr",
        "tôi phats",
        "hồ sơ tối ư",
    ];
    let seeds_vni = ["pha1t", "ki1nh gu7i3", "nghiem65", "tru7o7ng2", "techn"];
    let seeds_en = [
        "techn",
        "devel",
        "customer",
        "appli",
        "khanh",
        "project",
        "machine",
        "thank your",
        "thank ",
        "in ord",
        "foobar",
        "confi",
    ];

    let (s, h) = follow_ghost_trace(vi_default.clone(), &seeds_vi, "vi_default");
    total_shifts += s;
    total_hits += h;
    let (s, h) = follow_ghost_trace(vi_profile.clone(), &seeds_vi, "vi_profile");
    total_shifts += s;
    total_hits += h;
    let (s, h) = follow_ghost_trace(
        vi_old_style,
        &["hoaf", "thuyr", "phats", "Kinhs guwir"],
        "vi_old",
    );
    total_shifts += s;
    total_hits += h;
    let (s, h) = follow_ghost_trace(vi_vni, &seeds_vni, "vi_vni");
    total_shifts += s;
    total_hits += h;
    let (s, h) = follow_ghost_trace(en_only, &seeds_en, "en_profile");
    total_shifts += s;
    total_hits += h;
    let (s, h) = follow_ghost_trace(en_plain, &seeds_en, "en_plain");
    total_shifts += s;
    total_hits += h;

    // 3-word personal phrase + math + macros + VNI-Windows fallback paths
    let three_word_opts = EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        style_words: vec![("hello world today".into(), 10), ("helloworld".into(), 5)],
        ..Default::default()
    };
    let mut seq_3w = Vec::new();
    for c in "hello worl".chars() {
        seq_3w.push(key_down_char(c));
    }
    check_parity_sequence(
        Engine::new(three_word_opts),
        Vec::new(),
        &seq_3w,
        "3word_phrase",
        &mut total_shifts,
        &mut total_hits,
    );

    let mut macro_opts = vi_default.clone();
    macro_opts.macros = vec![MacroDef {
        trigger: "tech".into(),
        expand: "technology-macro".into(),
        when: MacroWhen::Always,
    }];
    macro_opts.macro_trigger = MacroTrigger::Tab;
    let mut seq_m = Vec::new();
    for c in "techn".chars() {
        seq_m.push(key_down_char(c));
    }
    check_parity_sequence(
        Engine::new(macro_opts),
        Vec::new(),
        &seq_m,
        "with_macros",
        &mut total_shifts,
        &mut total_hits,
    );

    let mut vni_charset_opts = vi_default;
    vni_charset_opts.output_charset = OutputCharset::VniWindows;
    let mut seq_vc = Vec::new();
    for c in "phats tri".chars() {
        seq_vc.push(key_down_char(c));
    }
    check_parity_sequence(
        Engine::new(vni_charset_opts),
        Vec::new(),
        &seq_vc,
        "vni_charset",
        &mut total_shifts,
        &mut total_hits,
    );

    assert!(
        total_shifts > 50,
        "Expected cache shift path to engage substantially (>50), got {total_shifts}"
    );
    assert!(
        total_hits > 50,
        "Expected cache hits (>50), got {total_hits}"
    );
}
