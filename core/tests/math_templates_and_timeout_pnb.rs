// SPDX-License-Identifier: GPL-3.0-or-later
//! MATH-1 P/N/B: kiểm chứng các bản sửa lõi Math & Science:
//! - Mẫu LaTeX dài hơn 64 ký tự (`\mat3x3`, `\bmat2x3`, `\det3`, `\hpt3`, `\cases2`) bung đủ.
//! - `cf_html` tính đúng byte offset cho cả ASCII lẫn UTF-8 đa byte.
//! - `ast::parse_latex` gắn `^`/`_` (`Sup`/`Sub`/`SubSup`/`UnderOver`) và `\begin{matrix}` + `to_unicode`/`to_mathml`/`to_typst`.
//! - `clipboard::smart_convert` theo `AppProfile` (Word/MathML, Code/LaTeX, Typst, Chat/Unicode) & hard-reject.
//! - `Engine::set_now_ms` giúp `chord_timeout_ms` (1500 ms) thật sự hết hạn.
//! - `SupChain`/`SubChain` mở rộng chữ cái (`eˣ`, `aₖ`, `xᵃ`).

use textvn_core::{keymap, sim, Action, Engine, EngineOptions, KeyEvent, FLAG_CONSUMED};
use textvn_math::app_bridge::AppProfile;
use textvn_math::ast::{parse_latex, MathNode};
use textvn_math::clipboard::smart_convert;
use textvn_math::config::MathOutputMode;
use textvn_math::converter::{cf_html, to_latex, to_mathml, to_typst, to_unicode};

fn type_math(mode: MathOutputMode, keys: &str) -> String {
    let mut o = EngineOptions::default();
    o.math.enabled = true;
    o.math.output_mode = mode;
    let mut e = Engine::new(o);
    let mut buf: Vec<char> = Vec::new();
    for c in keys.chars().chain([' ']) {
        let k = match c {
            ' ' => KeyEvent {
                vk: keymap::vk::SPACE,
                ch: ' ' as u32,
                key_down: true,
                ..Default::default()
            },
            _ => KeyEvent::char_down(c),
        };
        let out = e.key(&k);
        if out.flags & FLAG_CONSUMED == 0 || out.action != Action::Pass {
            sim::apply(&mut buf, &out.action, &k);
        }
    }
    buf.iter().collect::<String>().trim_end().to_string()
}

#[test]
fn math1_long_latex_templates_expand_past_64_chars_pnb() {
    // P: các mẫu dài >= 64 ký tự bung đầy đủ ở chế độ LaTeX (trước MATH-1 bị MAX_TEXT=64 bỏ rơi).
    for (cmd, needle) in [
        ("\\mat3x3", "\\begin{matrix}"),
        ("\\bmat2x3", "\\begin{bmatrix}"),
        ("\\pmat2x2", "\\begin{pmatrix}"),
        ("\\pmat3x3", "\\begin{pmatrix}"),
        ("\\det3", "\\begin{vmatrix}"),
        ("\\hpt4", "\\begin{cases}"),
    ] {
        let got = type_math(MathOutputMode::Latex, cmd);
        assert!(
            got.contains(needle) && got.len() >= 64,
            "mẫu `{cmd}` phải bung >= 64 ký tự và chứa `{needle}`, nhận `{got}` (len={})",
            got.len()
        );
    }
    assert!(type_math(MathOutputMode::Latex, "\\hpt3").contains("\\begin{cases}"));
    assert!(type_math(MathOutputMode::Latex, "\\cases2").contains("\\begin{cases}"));

    // N: tắt Math & Science thì chuỗi giữ nguyên.
    let mut e = Engine::new(EngineOptions::default());
    let mut buf = Vec::new();
    for c in "\\mat3x3 ".chars() {
        let k = KeyEvent::char_down(c);
        let out = e.key(&k);
        sim::apply(&mut buf, &out.action, &k);
    }
    assert_eq!(buf.iter().collect::<String>(), "\\mat3x3 ");
}

#[test]
fn math1_cf_html_exact_byte_offsets_ascii_and_utf8() {
    for body in [
        "<math><mi>x</mi></math>",
        "<math xmlns=\"http://www.w3.org/1998/Math/MathML\"><mi>α</mi><mo>+</mo><mtext>H₂SO₄</mtext></math>",
    ] {
        let out = cf_html(body);
        let read_off = |tag: &str| -> usize {
            let line = out
                .lines()
                .find(|l| l.starts_with(tag))
                .expect("có header offset");
            line[tag.len()..].trim().parse().expect("số nguyên offset")
        };
        let sh = read_off("StartHTML:");
        let eh = read_off("EndHTML:");
        let sf = read_off("StartFragment:");
        let ef = read_off("EndFragment:");
        assert_eq!(&out[sf..ef], body, "StartFragment..EndFragment phải khớp đúng body");
        assert!(out[sh..eh].starts_with("<html><body><!--StartFragment-->"));
        assert!(out[sh..eh].ends_with("<!--EndFragment--></body></html>"));
        assert_eq!(eh, out.len());
    }
}

#[test]
fn math1_ast_scripts_matrix_and_converters_pnb() {
    // P: x^2, a_k, x_i^2, \sum_{i=1}^{n}, \begin{matrix}
    let sup = parse_latex("x^2").expect("x^2");
    assert!(matches!(sup, MathNode::Sup(_, _)));
    assert_eq!(to_unicode(&sup), "x²");
    assert_eq!(to_latex(&sup), "x^{2}");
    assert!(to_mathml(&sup, false).contains("<msup>"));

    let sub = parse_latex("a_k").expect("a_k");
    assert!(matches!(sub, MathNode::Sub(_, _)));
    assert_eq!(to_unicode(&sub), "aₖ");

    let sum = parse_latex("\\sum_{i=1}^{n} \\alpha_i").expect("sum");
    let u = to_unicode(&sum);
    assert!(u.contains('∑') && u.contains('α'), "unicode: {u}");
    let mml = to_mathml(&sum, true);
    assert!(
        mml.contains("<munderover>") && mml.contains("<mi>α</mi>"),
        "mathml: {mml}"
    );
    let typ = to_typst(&parse_latex("\\alpha \\leq \\infty").unwrap());
    assert_eq!(typ, "alpha <= infinity");

    let mat = parse_latex("\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}").expect("matrix");
    assert!(
        matches!(mat, MathNode::EnvMatrix { ref env, ref rows } if env == "pmatrix" && rows.len() == 2 && rows[0].len() == 2)
    );
    assert!(to_mathml(&mat, true).contains("<mtable>"));
    assert_eq!(to_unicode(&mat), "(a  b; c  d)");
    assert_eq!(
        to_latex(&mat),
        "\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix}"
    );

    // Review PR #513: toàn bộ 8 ca hồi quy AST / grouping / \text tiếng Việt / môi trường / đệ quy sâu
    assert_eq!(
        to_unicode(&parse_latex("\\frac{a+b}{c}").unwrap()),
        "(a + b)/c"
    );
    assert_eq!(
        to_unicode(&parse_latex("\\frac{a}{b+c}+1").unwrap()),
        "a/(b + c) + 1"
    );
    assert_eq!(
        to_unicode(&parse_latex("\\sqrt{a+b}c").unwrap()),
        "√(a + b) c"
    );
    assert_eq!(to_unicode(&parse_latex("x^{n+1}").unwrap()), "xⁿ⁺¹");
    assert_eq!(
        to_unicode(&parse_latex("e^{i\\pi}+1=0").unwrap()),
        "e^(i π) + 1 = 0"
    );
    assert!(
        parse_latex("x^2 } y + 1").is_none(),
        "còn ký tự thừa chưa phân tích phải trả None"
    );
    assert!(
        parse_latex("{a + b").is_none(),
        "ngoặc mở chưa đóng phải trả None"
    );
    assert_eq!(
        to_unicode(&parse_latex("a^2 + b^2 \\text{ với } a > 0").unwrap()),
        "a² + b² với a > 0"
    );
    assert_eq!(
        to_latex(&parse_latex("\\text{ với }").unwrap()),
        "\\text{ với }"
    );
    let cases = parse_latex("\\begin{cases} x & x > 0 \\\\ -x & x \\leq 0 \\end{cases}").unwrap();
    assert!(
        to_latex(&cases).starts_with("\\begin{cases}")
            && to_latex(&cases).ends_with("\\end{cases}")
    );
    // Review PR #513 vòng 2 (MEDIUM): \vec{a}, \hat{x}, \bar{y} sang Unicode không lặp ký tự gốc.
    assert_eq!(to_unicode(&parse_latex("\\vec{a}").unwrap()), "a\u{20D7}");
    assert_eq!(to_unicode(&parse_latex("\\vec{v}").unwrap()), "v\u{20D7}");
    assert_eq!(to_unicode(&parse_latex("\\hat{x}").unwrap()), "x\u{0302}");
    assert_eq!(to_unicode(&parse_latex("\\bar{y}").unwrap()), "y\u{0304}");
    assert_eq!(to_latex(&parse_latex("\\vec{a}").unwrap()), "\\vec{a}");
    // Depth guard: 200 lần lặp \left., \left , \sqrt, \frac không bao giờ tràn stack (kể cả debug build).
    assert!(parse_latex(&format!("{}x", "\\left.".repeat(200))).is_none());
    assert!(parse_latex(&format!("{}x", "\\left ".repeat(200))).is_none());
    assert!(parse_latex(&format!("{}x", "\\sqrt".repeat(200))).is_none());
    assert!(parse_latex(&format!("{}x", "\\frac".repeat(200))).is_none());
}

#[test]
fn math1_smart_convert_targets_and_hard_reject_pnb() {
    let word = AppProfile::new("WINWORD.EXE", "", "");
    let code = AppProfile::new("Code.exe", "", "");
    let ts_types = AppProfile::new("Code.exe", "", "api.types.ts - Visual Studio Code");
    let typst = AppProfile::new("Code.exe", "", "paper.typ — Visual Studio Code");
    let chat = AppProfile::new("Zalo.exe", "", "");

    // Review PR #513: `api.types.ts` KHÔNG được nhận nhầm là Typst (phải là LaTeX vì Code.exe).
    assert_eq!(ts_types.format, textvn_math::AppFormatKind::Latex);
    assert_eq!(typst.format, textvn_math::AppFormatKind::Typst);

    // P: LaTeX → Word (MathML + CF_HTML + Unicode), Code (LaTeX), Typst, Chat (Unicode).
    let w = smart_convert("\\frac{a}{b}", &word, false).expect("Word MathML");
    assert!(w.mathml.as_deref().unwrap_or("").contains("<mfrac>"));
    assert!(w.html.as_deref().unwrap_or("").contains("StartFragment:"));
    assert_eq!(w.text, "a/b");

    let c = smart_convert("$\\alpha + \\beta$", &code, true).expect("Code LaTeX");
    assert_eq!(c.text, "\\alpha + \\beta");
    // Review PR #513 vòng 2 (MAJOR): nguồn LaTeX → đích LaTeX giữ nguyên văn (chỉ bỏ dấu $ bọc ngoài).
    for raw in [
        "\\left\\{ x^2 \\right\\}",
        "x^2 \\\\ y^2",
        "\\sum_{i=1}^{n} x_i",
        "\\begin{array}{cc} a & b \\\\ c & d \\end{array}",
    ] {
        let kept = smart_convert(raw, &code, true).expect("LaTeX passthrough");
        assert_eq!(kept.text, raw, "nguồn LaTeX sang LaTeX không được làm hỏng");
    }
    let stripped = smart_convert("$$\\sum_{i=1}^{n} x_i$$", &code, true).expect("strip $$");
    assert_eq!(stripped.text, "\\sum_{i=1}^{n} x_i");

    let t = smart_convert("\\frac{a}{b}", &typst, false).expect("Typst");
    assert_eq!(t.text, "frac(a, b)");

    let ch = smart_convert("x^2 + y^2", &chat, true).expect("Chat explicit Unicode");
    assert_eq!(ch.text, "x² + y²");

    // N: hard reject (đường dẫn, URL, tiền tệ, JSON) bị từ chối kể cả khi explicit=true.
    for bad in [
        "C:\\Users\\alpha",
        "https://example.com/x^2",
        "$50 - $100",
        r#"{"a": 1}"#,
    ] {
        assert!(
            smart_convert(bad, &word, true).is_none(),
            "phải chặn `{bad}`"
        );
    }
}

#[test]
fn math1_chord_timeout_expires_with_real_now_ms_and_sup_sub_letters() {
    // P: `to_unicode` hỗ trợ chữ cái đầy đủ (`eˣ`, `aₖ`), còn gõ chuỗi `^`/`_` trực tiếp dừng ở chữ cái thường (`x²y`).
    assert_eq!(to_unicode(&parse_latex("e^x").unwrap()), "eˣ");
    assert_eq!(to_unicode(&parse_latex("a_k").unwrap()), "aₖ");
    assert_eq!(type_math(MathOutputMode::Normal, "x`^2y"), "x²y");

    // P/B: leader `` ` `` rồi đợi quá 1500 ms (set_now_ms) ⇒ chord hết hạn, phím `a` không còn thành `α`.
    let mut o = EngineOptions::default();
    o.math.enabled = true;
    o.math.chord_timeout_ms = 1500;
    let mut e = Engine::new(o);
    e.set_now_ms(1000);
    let _ = e.key(&KeyEvent::char_down('`'));
    e.set_now_ms(2600); // > 1500 ms
    let out = e.key(&KeyEvent::char_down('a'));
    let emitted: String = match &out.action {
        Action::Commit { insert } | Action::Replace { insert, .. } => insert.iter().collect(),
        _ => String::new(),
    };
    assert_ne!(
        emitted, "α",
        "chord quá 1500 ms không được biến `a` thành `α`"
    );
}
