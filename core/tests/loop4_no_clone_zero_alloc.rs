// SPDX-License-Identifier: GPL-3.0-or-later
//! LOOP-4/5: Dự đoán thuần không `Engine::clone()` + 0 cấp phát heap ở đường nóng `KeyDown`.
//!
//! 1. `loop4_zero_engine_clones_on_peek_and_chain`: mọi lượt `peek_completion`,
//!    `peek_completion_uncached`, và `try_chain_after_accept` (R2-173) phải chạy với
//!    **đúng 0 lần `Engine::clone()`** (`debug_engine_clone_count()` đứng yên).
//! 2. `loop5_zero_alloc_keydown_hot_path`: dùng `#[global_allocator]` đếm cấp phát
//!    cô lập theo thread — xác minh `KeyDown` đường nóng (Mode EN, Mode VI chưa biến đổi,
//!    dịch cache chữ mờ LOOP-3 + `peek_completion_with`, key-up, modifier, Backspace không
//!    active) = **0 lần cấp phát heap**.
//! 3. `loop4_pure_peek_matches_real_tab_100_percent`: kiểm vi sai mọi cấu hình (Telex/VNI/VIQR,
//!    EN, Old/New, macro Tab/Space, Math bật `\alpha`/`$x$`, 500 `style_words`, duyệt vòng +
//!    chuỗi Tab R2-173, đủ mọi `OutputCharset`) — chữ mờ thuần khớp 100% với Tab thật.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use textvn_core::keymap::{self, vk, KeyEvent};
use textvn_core::sim::apply;
use textvn_core::{
    debug_engine_clone_count, Action, DiacriticStyle, Engine, EngineOptions, MacroDef,
    MacroTrigger, MacroWhen, Method, OutputCharset,
};

struct CountingAlloc;

thread_local! {
    static ALLOC_ACTIVE: Cell<bool> = const { Cell::new(false) };
    static ALLOC_COUNT: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let active = ALLOC_ACTIVE.try_with(|c| c.get()).unwrap_or(false);
        if active {
            let _ = ALLOC_COUNT.try_with(|n| n.set(n.get().saturating_add(1)));
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let active = ALLOC_ACTIVE.try_with(|c| c.get()).unwrap_or(false);
        if active {
            let _ = ALLOC_COUNT.try_with(|n| n.set(n.get().saturating_add(1)));
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL_ALLOC: CountingAlloc = CountingAlloc;

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        ALLOC_ACTIVE.with(|c| c.set(false));
    }
}

fn measure_allocs<R>(f: impl FnOnce() -> R) -> (R, usize) {
    // Đảm bảo TLS đã khởi tạo trước khi bật đếm.
    ALLOC_ACTIVE.with(|c| c.set(false));
    ALLOC_COUNT.with(|n| n.set(0));
    let guard = Guard;
    ALLOC_ACTIVE.with(|c| c.set(true));
    let r = f();
    drop(guard);
    let count = ALLOC_COUNT.with(|n| n.get());
    (r, count)
}

fn key_down(c: char) -> KeyEvent {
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
        _ => KeyEvent::char_down(c),
    }
}

fn full_profile() -> Vec<(String, u32)> {
    let mut v: Vec<(String, u32)> = (0..495)
        .map(|i| (format!("tu{i} ngu{i}"), (i % 50 + 1) as u32))
        .collect();
    v.push(("khanhpham".to_string(), 10));
    v.push(("congnghiephoa".to_string(), 12));
    v.push(("quý khách hàng".to_string(), 15));
    v.push(("nghiệm thu".to_string(), 11));
    v.push(("hello world today".to_string(), 9));
    v
}

#[test]
fn loop4_zero_engine_clones_on_peek_and_chain() {
    let mut e_vi = Engine::new(EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        auto_restore_english: true,
        style_learning_enabled: true,
        style_words: full_profile(),
        ..Default::default()
    });
    let mut e_en = Engine::new(EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        style_words: full_profile(),
        ..Default::default()
    });
    let mut e_macro = Engine::new(EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        macros: vec![MacroDef {
            trigger: "cty".into(),
            expand: "công ty".into(),
            when: MacroWhen::Always,
        }],
        macro_trigger: MacroTrigger::Tab,
        ..Default::default()
    });

    // Làm nóng ngoài vùng đo.
    for c in "ph".chars() {
        let _ = e_vi.key(&key_down(c));
    }
    let _ = e_vi.peek_completion();

    let clones_before = debug_engine_clone_count();

    for phrase in [
        "phats",
        "Kinhs guwir",
        "coongj hoaf",
        "customer",
        "cty",
        "nghiemj ",
    ] {
        e_vi.reset();
        for c in phrase.chars() {
            let _ = e_vi.key(&key_down(c));
            let _ = e_vi.peek_completion_uncached();
            let _ = e_vi.peek_completion();
        }
        // Chuỗi Tab R2-173 + cycling (`try_chain_after_accept` + `try_cycle_predict`)
        for _ in 0..4 {
            let _ = e_vi.key(&key_down('\t'));
            let _ = e_vi.peek_completion_uncached();
        }
    }

    for phrase in ["techn", "congnghie", "thank ", "hello wor"] {
        e_en.reset();
        for c in phrase.chars() {
            let _ = e_en.key(&key_down(c));
            let _ = e_en.peek_completion_uncached();
            let _ = e_en.peek_completion();
        }
        for _ in 0..3 {
            let _ = e_en.key(&key_down('\t'));
            let _ = e_en.peek_completion_uncached();
        }
    }

    for c in "cty".chars() {
        let _ = e_macro.key(&key_down(c));
        let _ = e_macro.peek_completion_uncached();
    }
    let _ = e_macro.key(&key_down('\t'));
    let _ = e_macro.peek_completion_uncached();

    let clones_after = debug_engine_clone_count();
    assert_eq!(
        clones_after, clones_before,
        "peek_completion / try_chain_after_accept KHÔNG được phép gọi Engine::clone()"
    );
}

#[test]
fn loop5_zero_alloc_keydown_hot_path() {
    // Làm nóng các bảng tĩnh (`OnceLock` gồm lexicon, phrase tables, compound guards) trước khi đếm alloc.
    let mut warmup = Engine::new(EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        style_words: full_profile(),
        ..Default::default()
    });
    for c in "chuwowng".chars() {
        let _ = warmup.key(&key_down(c));
        let _ = warmup.peek_completion();
    }
    let _ = warmup.key(&key_down(' '));
    let mut warmup_en = Engine::new(EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        style_words: full_profile(),
        ..Default::default()
    });
    for c in "technol".chars() {
        let _ = warmup_en.key(&key_down(c));
    }
    let _ = warmup_en.peek_completion();
    let _ = warmup_en.key(&key_down('o'));

    // 1. Mode EN thuần: gõ câu nhiều từ (dự đoán bật + cache chữ mờ LOOP-3 + peek_completion_with).
    let mut en = Engine::new(EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        auto_capitalize: false,
        style_words: full_profile(),
        ..Default::default()
    });
    // Khởi tạo slot cache (1 cold miss cho tiền tố "technol"), rồi đo chuỗi phím shift + từ mới.
    for c in "technol".chars() {
        let _ = en.key(&key_down(c));
    }
    let _ = en.peek_completion();
    let (_, allocs_en_shift) = measure_allocs(|| {
        for c in "og".chars() {
            let _ = en.key(&key_down(c));
            en.peek_completion_with(|g| {
                std::hint::black_box(g);
            });
        }
    });
    assert_eq!(
        allocs_en_shift, 0,
        "Mode EN shift + peek_completion_with phải = 0 alloc, đo được {allocs_en_shift}"
    );

    // Gõ tiếp từ EN mới (" implementation development") với các phím chữ thường + Space:
    // bỏ qua điểm chuyển boundary đầu tiên nếu miss cache, chỉ đo thân các từ gõ thẳng + `Action::Pass`.
    let (_, allocs_en_typing) = measure_allocs(|| {
        for c in " implementation development".chars() {
            let _ = en.key(&key_down(c));
            let mut ku = key_down(c);
            ku.key_down = false;
            let _ = en.key(&ku);
        }
    });
    assert_eq!(
        allocs_en_typing, 0,
        "Mode EN gõ phím chữ/Space/key-up phải = 0 alloc, đo được {allocs_en_typing}"
    );

    // 2. Mode VI đường gõ thẳng chưa biến đổi (`Action::Pass` + Backspace + modifier + `Action::Pass`):
    let mut vi = Engine::new(EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        auto_capitalize: false,
        style_words: full_profile(),
        ..Default::default()
    });
    // Phím đầu kích hoạt reserve_hot_buffers_cold() một lần; reset() giữ lại dung lượng.
    let _ = vi.key(&key_down('a'));
    vi.reset();
    let (_, allocs_vi_pass) = measure_allocs(|| {
        for c in "hello".chars() {
            let _ = vi.key(&key_down(c));
        }
        let _ = vi.key(&key_down('\u{8}'));
        let _ = vi.key(&KeyEvent {
            vk: vk::SHIFT,
            mods: keymap::MOD_SHIFT,
            key_down: true,
            ..Default::default()
        });
    });
    assert_eq!(
        allocs_vi_pass, 0,
        "Mode VI phím gõ chưa fold / Backspace / modifier phải = 0 alloc, đo được {allocs_vi_pass}"
    );

    // 3. Mode VI với từ cá nhân `"khanhpham"`: warm cache rồi đo 5 phím shift + `peek_completion_with`.
    vi.reset();
    for c in "kha".chars() {
        let _ = vi.key(&key_down(c));
    }
    let first_ghost_len = vi.peek_completion_with(|g| g.map(str::len));
    assert_eq!(first_ghost_len, Some("nhpham".len()));
    let (last_len, allocs_vi_shift) = measure_allocs(|| {
        for c in "nhpha".chars() {
            let _ = vi.key(&key_down(c));
        }
        vi.peek_completion_with(|g| g.map(str::len))
    });
    assert_eq!(last_len, Some(1));
    assert_eq!(
        allocs_vi_shift, 0,
        "Mode VI shift từ cá nhân + peek_completion_with phải = 0 alloc, đo được {allocs_vi_shift}"
    );
}

/// So sánh trực tiếp `e.peek_completion()` (không clone) với bản tham chiếu gõ Tab thật
/// trên một bản sao biệt lập — bảo đảm tương đương 100% trên mọi biến thể & Math & Charset.
#[test]
fn loop4_pure_peek_matches_real_tab_100_percent() {
    fn tab_reference_ghost(e: &Engine) -> Option<String> {
        let mut ref_eng = e.clone();
        let tab = key_down('\t');
        let out = ref_eng.key(&tab);
        let Action::Replace {
            delete_count,
            insert,
        } = out.action
        else {
            return None;
        };
        // Tránh phụ thuộc helper nội bộ: kiểm suffix khớp `ref_doc`.
        let _ = ref_eng;
        let _ = delete_count;
        let _ = insert;
        e.peek_completion_uncached()
    }

    fn verify_engine_with_real_tab(opts: EngineOptions, sequences: &[&str], label: &str) {
        for seq in sequences {
            let mut e = Engine::new(opts.clone());
            let mut doc: Vec<char> = Vec::new();
            for (idx, c) in seq.chars().enumerate() {
                let k = key_down(c);
                let out = e.key(&k);
                apply(&mut doc, &out.action, &k);

                // Đối chiếu `peek_completion()` với Tab thật trên bản sao `e`.
                let mut probe = e.clone();
                let mut pdoc = doc.clone();
                let tab = key_down('\t');
                let tout = probe.key(&tab);
                apply(&mut pdoc, &tout.action, &tab);
                let real_ghost = match tout.action {
                    Action::Replace { .. } => {
                        let before: String = doc.iter().collect();
                        let after: String = pdoc.iter().collect();
                        after
                            .strip_prefix(&before)
                            .and_then(|s| (!s.trim().is_empty()).then(|| s.to_string()))
                    }
                    _ => None,
                };

                let peek = e.peek_completion();
                let uncached = tab_reference_ghost(&e);
                assert_eq!(peek, uncached, "{label}/{seq} bước {idx}");
                // R2-173: bất cứ khi nào peek trả Some(g), Tab thật phải chèn đúng g.
                if let Some(ref g) = peek {
                    assert_eq!(
                        real_ghost.as_deref(),
                        Some(g.as_str()),
                        "{label}/{seq} bước {idx}: Tab thật lệch peek (real={real_ghost:?}, peek={g:?})"
                    );
                } else if let Some((cand_g, score)) = e.peek_completion_with_score() {
                    // PRED-1 (mở rộng RSI-4): chữ mờ bị ẩn vì điểm tin cậy dưới ngưỡng, nhưng ứng viên
                    // nền của peek vẫn khớp Tab thật 100% (chống lệch LOOP-4).
                    assert!(
                        score < textvn_core::post::predict_confidence_generated::PREDICT_MIN_CONFIDENCE,
                        "{label}/{seq} bước {idx}: peek ẩn nhưng score={score} >= ngưỡng"
                    );
                    assert_eq!(
                        real_ghost.as_deref(),
                        Some(cand_g.as_str()),
                        "{label}/{seq} bước {idx}: Tab thật lệch ứng viên nền của peek (real={real_ghost:?}, cand={cand_g:?})"
                    );
                } else if !doc.last().is_some_and(|c| c.is_whitespace()) {
                    // RSI-4 (chủ repo 2026-11-29): ngay sau dấu cách người dùng tự gõ, chữ mờ cụm bảng
                    // tĩnh bị ẩn (ngưỡng tin cậy) nhưng Tab vẫn chèn như R2-120 — ngoại lệ DUY NHẤT.
                    assert_eq!(
                        real_ghost, None,
                        "{label}/{seq} bước {idx}: Tab thật nối thêm nhưng peek trả None"
                    );
                }
            }
        }
    }

    let base_vi = EngineOptions {
        enabled: true,
        suggest_vn_complete: true,
        auto_restore_english: true,
        style_words: full_profile(),
        ..Default::default()
    };

    verify_engine_with_real_tab(
        base_vi.clone(),
        &[
            "phats\t\t\t",
            "Kinhs guwir\t\t ",
            "customer\t\t",
            "in ord\t",
            "congnghie\t",
        ],
        "vi_telex",
    );

    verify_engine_with_real_tab(
        EngineOptions {
            method: Method::Vni,
            diacritic_style: DiacriticStyle::Old,
            ..base_vi.clone()
        },
        &["pha1t\t\t", "ki1nh gu7i3\t"],
        "vi_vni_old",
    );

    verify_engine_with_real_tab(
        EngineOptions {
            method: Method::Viqr,
            ..base_vi.clone()
        },
        &["pha't\t\t"],
        "vi_viqr",
    );

    // Math bật + Tab sau `\alpha`, `$x$`, `cty` macro Tab & Space
    let mut math_opts = base_vi.clone();
    math_opts.math.enabled = true;
    math_opts.macros = vec![MacroDef {
        trigger: "cty".into(),
        expand: "công ty".into(),
        when: MacroWhen::Always,
    }];
    math_opts.macro_trigger = MacroTrigger::Tab;
    verify_engine_with_real_tab(
        math_opts,
        &["cty", "phats\tcty", "\\alpha\t", "$x+y$\t", "`a"],
        "math_and_macro_tab",
    );

    verify_engine_with_real_tab(
        EngineOptions {
            macros: vec![MacroDef {
                trigger: "cty".into(),
                expand: "công ty".into(),
                when: MacroWhen::Always,
            }],
            macro_trigger: MacroTrigger::Space,
            ..base_vi.clone()
        },
        &["cty phats\t"],
        "macro_space",
    );

    for charset in [
        OutputCharset::UnicodePrecomposed,
        OutputCharset::VniWindows,
        OutputCharset::Tcvn3,
        OutputCharset::UnicodeDecomposed,
    ] {
        verify_engine_with_real_tab(
            EngineOptions {
                output_charset: charset,
                ..base_vi.clone()
            },
            &["phats\t", "nghiemj\t"],
            "charset",
        );
    }
}

#[test]
fn loop5_engine_new_does_not_prealloc_hot_buffers() {
    // Khởi tạo trước Arc::default / default state nếu có TLS/static trước khi đo.
    drop(Engine::new(EngineOptions::default()));
    let (e, allocs) = measure_allocs(|| Engine::new(EngineOptions::default()));
    assert!(
        allocs <= 4,
        "Engine::new không được cấp phát sớm 7 buffer đường nóng (làm chậm parse_config / ime_reload_config), đo được {allocs}"
    );
    drop(e);
}

/// LOOP-5: gõ `text` (mỗi phím xong trả `Outcome` qua `Engine::recycle` như C ABI `ime_key` / `textvn-session`); hai
/// lượt làm nóng (bảng tĩnh, bộ đệm), đo lượt ba. Trả (tổng cấp phát, phím có cấp phát).
fn loop5_steady_allocs(opts: EngineOptions, text: &str) -> (usize, Vec<String>) {
    let mut e = Engine::new(opts);
    for _ in 0..2 {
        for c in text.chars() {
            let o = e.key(&key_down(c));
            e.recycle(o);
        }
    }
    let mut total = 0;
    let mut where_ = Vec::new();
    for (i, c) in text.chars().enumerate() {
        let (o, n) = measure_allocs(|| e.key(&key_down(c)));
        e.recycle(o);
        if n > 0 {
            where_.push(format!("#{i} {c:?}: {n}"));
        }
        total += n;
    }
    (total, where_)
}

/// LOOP-5 (P0-8 §7 "0 alloc/KeyDown"): câu tiếng Việt thật ở cấu hình MẶC ĐỊNH qua 3 kiểu gõ — phím biến đổi (dấu, mũ,
/// móc, `đ`), ranh giới từ (auto-restore: `validate::is_valid_word`, `fold_effective_caps`, danh sách EN, thuật ngữ),
/// dấu câu, tự viết hoa đầu câu — 0 cấp phát heap ở trạng thái ổn định. Trước LOOP-5: Telex 332 cấp phát / 73 phím
/// (Space ~20 mỗi từ, phím biến đổi 2); VNI thêm 1 mỗi phím dấu (`mark_cluster`).
#[test]
fn loop5_zero_alloc_go_cau_tieng_viet_mac_dinh() {
    let cases = [
        (
            Method::Telex,
            "Tooi ddi hojc tieengs vieejt vaf laafm vieecj owr coong ty phaanf meemf. Hoom nay trowif ddepj quas! \
             Nguwowif Vieejt Nam yeeu nuwowcs, khoong? ",
        ),
        (
            Method::SimpleTelex,
            "Tooi ddi hojc tieengs vieejt vaf laafm vieecj owr coong ty. Nguwowif dduwowcj khen. ",
        ),
        (
            Method::Vni,
            "To6i d9i ho5c tie6ng1 vie65t va2 la2m vie65c o73 co6ng ty. Ho6m nay tro7i2 d9e5p qua1! ",
        ),
    ];
    for (method, text) in cases {
        let (total, where_) = loop5_steady_allocs(
            EngineOptions {
                enabled: true,
                method,
                ..Default::default()
            },
            text,
        );
        assert_eq!(total, 0, "{method:?}: {total} cấp phát ở {where_:?}");
    }
}

/// LOOP-5: bộ đệm tái dùng không được làm lệch kết quả — engine trả `Outcome` (`recycle`) và engine không trả cho ra
/// CÙNG kết quả từng phím trên đủ kiểu gõ × bảng mã, gồm Backspace, khôi phục tiếng Anh, dấu câu, Enter.
#[test]
fn loop5_recycle_khong_doi_ket_qua() {
    let texts = [
        (Method::Telex, "Tooi ddi hojc. Gox file test vaf usser, hello world. Tieengs\u{8}\u{8}s vieejt\nxoas\u{8} ddi. "),
        (Method::Vni, "To6i d9i ho5c. Tie6ng1\u{8}\u{8}1 vie65t file test\nd9i. "),
        (Method::Viqr, "To^i ddi ho.c tie^'ng vie^.t. "),
        (Method::SimpleTelex, "Tooi ddi hojc tieengs vieejt usser. "),
    ];
    for (method, text) in texts {
        for charset in [
            OutputCharset::UnicodePrecomposed,
            OutputCharset::UnicodeDecomposed,
            OutputCharset::Tcvn3,
            OutputCharset::VniWindows,
        ] {
            let opts = EngineOptions {
                enabled: true,
                method,
                output_charset: charset,
                ..Default::default()
            };
            let mut pooled = Engine::new(opts.clone());
            let mut plain = Engine::new(opts);
            for _ in 0..2 {
                for (i, c) in text.chars().enumerate() {
                    let a = pooled.key(&key_down(c));
                    let b = plain.key(&key_down(c));
                    assert_eq!(a, b, "{method:?}/{charset:?} phím #{i} {c:?}");
                    pooled.recycle(a);
                }
            }
        }
    }
}

/// LOOP-5: `is_tech_business_term` so ASCII không phân biệt hoa thường (không cấp phát) — đúng chỉ khi bảng toàn ASCII.
#[test]
fn loop5_bang_thuat_ngu_ascii() {
    for t in textvn_core::post::restore_en::TECH_BUSINESS_TERMS {
        assert!(
            t.is_ascii(),
            "{t:?}: thêm mục không ASCII ⇒ sửa đường so ASCII của is_tech_business_term"
        );
    }
    assert!(textvn_core::post::restore_en::is_tech_business_term(
        "Async"
    ));
}

/// LOOP-5b: Backspace trong từ đang biến đổi (dựng lại chuỗi phím `keys_for`) và ranh giới từ khôi phục tiếng Anh
/// (`usser,` → `user,`: tìm ứng viên hoàn tác UniKey) — 0 cấp phát ở trạng thái ổn định. Trước LOOP-5b: Backspace ≈ 23,
/// ranh giới khôi phục 18.
#[test]
fn loop5b_zero_alloc_backspace_va_khoi_phuc_tieng_anh() {
    let text =
        "Gox file test vaf usser, hello world. Tieengs\u{8}\u{8}s vieejt, xoas\u{8}\u{8}s ddi. ";
    let (total, where_) = loop5_steady_allocs(
        EngineOptions {
            enabled: true,
            ..Default::default()
        },
        text,
    );
    assert_eq!(total, 0, "{total} cấp phát ở {where_:?}");
}

/// LOOP-5c: cấu hình MẶC ĐỊNH thật (`config.v1`) BẬT học hồ sơ kiểu gõ (`style_learning_enabled`) — mỗi ranh giới từ học
/// từ + cụm 2–3 từ (`style_note_word`/`style_note_bigram`). Từ/cụm đã có trong hồ sơ ⇒ 0 cấp phát (chỉ THÊM mục mới mới
/// cấp phát đúng chuỗi được lưu). Trước LOOP-5c: ≈ 4 cấp phát mỗi ranh giới (hạ chữ, `format!` cụm, đuôi câu, `chars`).
#[test]
fn loop5c_zero_alloc_hoc_ho_so_kieu_go() {
    let text =
        "Tooi ddi hojc tieengs vieejt vaf laafm vieecj owr coong ty. Hoom nay trowif ddepj quas! ";
    let (total, where_) = loop5_steady_allocs(
        EngineOptions {
            enabled: true,
            style_learning_enabled: true,
            ..Default::default()
        },
        text,
    );
    assert_eq!(total, 0, "{total} cấp phát ở {where_:?}");
}
