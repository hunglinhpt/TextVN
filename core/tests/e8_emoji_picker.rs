// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-1 (core, QA-PNB): picker emoji sau dấu `:` — `emoji_picker_query()` trả chuỗi đang gõ
//! sau `:` mở, `emoji_picker_suggestions()` trả danh sách gợi ý (đã boost ngữ cảnh EMOJI-4).
//! Âm: `a:b`, `12:30` (giờ), `std::fmt`, `http:`, `:fire:` đã đóng (inline), ô mật khẩu,
//! terminal, passthrough, math span ⇒ không mở picker.

use strategy::{IME_FIELD_SECURE, IME_FIELD_TERMINAL, IME_STRATEGY_PASSTHROUGH};
use textvn_core::post::emoji_catalog::lookup_shortcode;
use textvn_core::{Action, Context, Engine, EngineOptions, KeyEvent, Method};

fn engine() -> Engine {
    Engine::new(EngineOptions {
        method: Method::Telex,
        suggest_vn_complete: true,
        ..Default::default()
    })
}

fn type_str(e: &mut Engine, buf: &mut Vec<char>, s: &str) {
    for c in s.chars() {
        let k = KeyEvent::char_down(c);
        let o = e.key(&k);
        apply(buf, &o.action, &k);
    }
}

fn apply(buf: &mut Vec<char>, action: &Action, k: &KeyEvent) {
    match action {
        Action::Pass => {
            if k.key_down {
                if let Some(c) = k.printable().filter(|c| !c.is_control()) {
                    buf.push(c);
                }
            }
        }
        Action::Commit { insert } => buf.extend(insert.iter()),
        Action::Replace {
            delete_count,
            insert,
        }
        | Action::Restore {
            delete_count,
            insert,
        } => {
            let n = (*delete_count as usize).min(buf.len());
            for _ in 0..n {
                buf.pop();
            }
            buf.extend(insert.iter());
        }
    }
}

// ---------- Dương ----------

#[test]
fn duong_goi_dau_colon_mo_picker() {
    let mut e = engine();
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, ":");
    assert_eq!(e.emoji_picker_query().as_deref(), Some(""));
    let sug = e.emoji_picker_suggestions(10);
    assert!(!sug.is_empty(), "vừa gõ : phải có gợi ý mặc định");
}

#[test]
fn duong_query_sau_colon() {
    // SimpleTelex: query giữ nguyên ký tự (Telex biến r thành dấu hỏi)
    let mut e = Engine::new(EngineOptions {
        method: Method::SimpleTelex, // không biến đổi dấu như Telex
        ..Default::default()
    });
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, ":fi");
    assert_eq!(e.emoji_picker_query().as_deref(), Some("fi"));
    let sug = e.emoji_picker_suggestions(30);
    assert!(
        sug.iter().any(|x| x.shortcode == "fire"),
        "query 'fi' phải có fire: {:?}",
        sug.iter().map(|x| x.shortcode).collect::<Vec<_>>()
    );
}

#[test]
fn duong_sau_tu_co_dau_cach() {
    let mut e = engine();
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, "chuc mung :pa");
    assert_eq!(e.emoji_picker_query().as_deref(), Some("pa"));
    let sug = e.emoji_picker_suggestions(10);
    let tada = lookup_shortcode("tada").unwrap().glyph; // glyph của party/tada = 🎉
    assert!(
        sug.iter().any(|x| x.glyph == tada),
        "query 'pa' phải có party/tada"
    );
}

#[test]
fn duong_boost_ngu_canh_trong_picker() {
    // học "chuc mung" ⇒ 🎉 trước, rồi mở picker sau "chuc mung :" phải thấy 🎉 đầu danh sách
    let mut e = engine();
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, "chuc mung :tada:");
    type_str(&mut e, &mut buf, " chuc mung :");
    let sug = e.emoji_picker_suggestions(10);
    let tada = lookup_shortcode("tada").unwrap().glyph;
    assert_eq!(sug[0].glyph, tada, "picker phải boost theo ngữ cảnh");
}

// ---------- Âm ----------

#[test]
fn am_ky_tu_truoc_colon_la_chu() {
    let mut e = engine();
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, "a:b");
    assert_eq!(e.emoji_picker_query(), None, "a:b không mở picker");
}

#[test]
fn am_gio_12_30() {
    let mut e = engine();
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, "12:30");
    assert_eq!(
        e.emoji_picker_query(),
        None,
        "12:30 là giờ, không mở picker"
    );
    type_str(&mut e, &mut buf, "0");
    assert_eq!(e.emoji_picker_query(), None, "12:300 vẫn là giờ");
}

#[test]
fn am_std_scope_va_url() {
    let mut e = engine();
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, "std::");
    assert_eq!(e.emoji_picker_query(), None, ":: không mở picker");
    let mut e2 = engine();
    let mut buf2 = Vec::new();
    type_str(&mut e2, &mut buf2, "http:");
    assert_eq!(e2.emoji_picker_query(), None, "http: không mở picker");
}

#[test]
fn am_shortcode_da_dong() {
    let mut e = engine();
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, ":fire:");
    assert_eq!(
        e.emoji_picker_query(),
        None,
        ":fire: đã inline thành 🔥, không còn picker"
    );
}

#[test]
fn am_o_mat_khau_terminal_passthrough() {
    for role in [IME_FIELD_SECURE, IME_FIELD_TERMINAL] {
        let mut e = engine();
        e.set_context(Context {
            field_role: role,
            ..Default::default()
        });
        let mut buf = Vec::new();
        type_str(&mut e, &mut buf, ":fi");
        assert_eq!(e.emoji_picker_query(), None);
    }
    let mut e = engine();
    e.set_context(Context {
        hint: IME_STRATEGY_PASSTHROUGH,
        ..Default::default()
    });
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, ":fi");
    assert_eq!(e.emoji_picker_query(), None);
}

#[test]
fn am_math_span() {
    let mut opts = EngineOptions {
        method: Method::Telex,
        suggest_vn_complete: true,
        ..Default::default()
    };
    opts.math.enabled = true;
    let mut e = Engine::new(opts);
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, "$:fi");
    assert_eq!(
        e.emoji_picker_query(),
        None,
        "trong math span không mở picker"
    );
}

#[test]
fn bien_1_ky_tu_sau_colon_van_mo() {
    // ":f" — 1 ký tự sau : vẫn mở (biên: không phải số)
    let mut e = engine();
    let mut buf = Vec::new();
    type_str(&mut e, &mut buf, ":f");
    assert_eq!(e.emoji_picker_query().as_deref(), Some("f"));
}

// ---------- CHAN-4 (review EMOJI-2b round 3): khoảng trắng sau ':' ⇒ picker đóng ----------

#[test]
fn chan4_khoang_trang_sau_colon_dong_picker() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ": fi");
    assert_eq!(
        e.emoji_picker_query(),
        None,
        "': fi' (khoảng trắng sau :) phải đóng picker"
    );

    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":fi ");
    assert_eq!(
        e.emoji_picker_query(),
        None,
        "':fi ' (dấu cách cuối) phải đóng picker"
    );

    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "vui :D ");
    assert_eq!(
        e.emoji_picker_query(),
        None,
        "':D ' (dấu cách sau emoticon) phải đóng picker, không để query 'D '"
    );

    // ':' cuối câu vẫn mở picker với query rỗng
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "ghi :");
    assert_eq!(e.emoji_picker_query().as_deref(), Some(""));

    // ':fi' vẫn mở bình thường
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":fi");
    assert_eq!(e.emoji_picker_query().as_deref(), Some("fi"));
}
