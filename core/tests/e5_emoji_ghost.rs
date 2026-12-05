// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-5 (QA-PNB): gợi ý emoji "hiển thị thêm" khi từ đang gõ là prefix của từ khoá emoji.
//! Mô hình (chủ repo 2026-12-01): KHÔNG đè chữ mờ dự đoán từ — `peek_completion` giữ nguyên,
//! engine cung cấp thêm `emoji_ghost_hint()` để adapter hiển thị glyph bên cạnh chữ mờ.
//! Dương: `cuoi` ⇒ 🥰, `fire` ⇒ 🔥, `ok` ⇒ 👌 (hint). Âm: 1 ký tự, từ không khớp,
//! URL/đường dẫn/mã (`::`, `http`), ô mật khẩu, terminal, math span, đang duyệt vòng dự đoán.
//! Đảm bảo: khi có ghost dự đoán từ thì peek KHÔNG đổi (không bị emoji thế chỗ).

use strategy::{IME_FIELD_SECURE, IME_FIELD_TERMINAL};
use textvn_core::post::emoji_catalog::emoji_ghost_for_prefix;
use textvn_core::{keymap, Action, Context, Engine, EngineOptions, KeyEvent, Method};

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

fn tab(e: &mut Engine, buf: &mut Vec<char>) -> Action {
    let k = KeyEvent::key_down(keymap::vk::TAB);
    let o = e.key(&k);
    apply(buf, &o.action, &k);
    o.action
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

fn text(buf: &[char]) -> String {
    buf.iter().collect()
}

// ---------- P (đơn vị catalog) ----------

#[test]
fn p_duong_prefix_co_glyph() {
    // "fire" là prefix của shortcode "fire" ⇒ 🔥 (ưu tiên shortcode prefix)
    assert_eq!(emoji_ghost_for_prefix("fire"), Some("🔥"));
    // "cuoi" khớp đúng từ khoá "cuoi" của nhiều emoji ⇒ chọn deterministic (entry đầu CATALOG): 🥰
    assert_eq!(emoji_ghost_for_prefix("cuoi"), Some("🥰"));
    // "ok" khớp đúng từ "ok" ⇒ 👌
    assert_eq!(emoji_ghost_for_prefix("ok"), Some("👌"));
    // đúng biên 2 ký tự vẫn hoạt động
    assert!(
        emoji_ghost_for_prefix("ti").is_some(),
        "prefix 2 ký tự phải có hint"
    );
}

#[test]
fn p_dung_dan_khong_dau() {
    // fold không dấu: "cười" khớp như "cuoi"
    assert_eq!(emoji_ghost_for_prefix("cười"), Some("🥰"));
    assert_eq!(
        emoji_ghost_for_prefix("cười"),
        emoji_ghost_for_prefix("cuoi")
    );
}

// ---------- N (âm) ----------

#[test]
fn n_mot_ky_tu_khong_hint() {
    assert_eq!(emoji_ghost_for_prefix("c"), None);
    assert_eq!(emoji_ghost_for_prefix(""), None);
}

#[test]
fn n_tu_khong_khop_khong_hint() {
    assert_eq!(emoji_ghost_for_prefix("xyzzqq"), None);
}

#[test]
fn n_url_path_ma_khong_hint() {
    assert_eq!(emoji_ghost_for_prefix("http"), None);
    assert_eq!(emoji_ghost_for_prefix("https"), None);
    assert_eq!(emoji_ghost_for_prefix("std::ok"), None);
    assert_eq!(emoji_ghost_for_prefix("ab:cd"), None);
}

// ---------- Engine end-to-end: hint riêng, KHÔNG đè peek ----------

#[test]
fn e2e_hint_hien_thi_them_peek_khong_doi() {
    // EMOJI-5b: hint là kênh RIÊNG hiển thị thêm — peek_completion không đổi, Tab không chèn emoji.
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "cuoi");
    assert_eq!(e.emoji_ghost_hint(), Some("🥰"));
    let peek = e.peek_completion();
    assert_ne!(
        peek.as_deref(),
        Some("🥰"),
        "emoji không đè chữ mờ: {peek:?}"
    );
    let a = tab(&mut e, &mut buf);
    assert!(!text(&buf).contains('🥰'), "Tab không chèn emoji: {a:?}");
}

#[test]
fn e2e_telex_co_dau_vua_raw_vua_display() {
    // CHAN-1: gõ Telex "cười" = raw "cuowif" (không khớp), display "cười" fold = "cuoi" (khớp)
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "cuowif"); // Telex của "cười"
    assert_eq!(text(&buf), "cười");
    assert_eq!(
        e.emoji_ghost_hint(),
        Some("🥰"),
        "phải khớp qua chữ hiển thị đã fold"
    );
}

#[test]
fn e2e_vni_co_dau_vua_raw_vua_display() {
    // NIT review (claude-opus): thêm e2e VNI — gõ VNI "cuo7i2" = "cười", fold "cuoi" phải khớp
    let mut e = Engine::new(EngineOptions {
        method: Method::Vni,
        suggest_vn_complete: true,
        ..Default::default()
    });
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "cuo7i2"); // VNI của "cười"
    assert_eq!(text(&buf), "cười");
    assert_eq!(
        e.emoji_ghost_hint(),
        Some("🥰"),
        "VNI: phải khớp qua chữ hiển thị đã fold"
    );
}

#[test]
fn e2e_hint_cho_cuoi() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "cuoi");
    assert_eq!(e.emoji_ghost_hint(), Some("🥰"));
}

#[test]
fn e2e_khong_hint_khi_tu_khong_khop() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "xyzzqq");
    assert_eq!(e.emoji_ghost_hint(), None);
}

#[test]
fn e2e_khong_hint_trong_math_span() {
    let mut opts = EngineOptions {
        method: Method::Telex,
        suggest_vn_complete: true,
        ..Default::default()
    };
    opts.math.enabled = true;
    let mut e = Engine::new(opts);
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "$cuoi");
    assert_eq!(e.emoji_ghost_hint(), None);
}

#[test]
fn e2e_khong_hint_o_mat_khau() {
    let mut e = engine();
    e.set_context(Context {
        field_role: IME_FIELD_SECURE,
        ..Default::default()
    });
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "cuoi");
    assert_eq!(e.emoji_ghost_hint(), None);
}

#[test]
fn e2e_khong_hint_o_terminal() {
    let mut e = engine();
    e.set_context(Context {
        field_role: IME_FIELD_TERMINAL,
        ..Default::default()
    });
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "fire");
    assert_eq!(e.emoji_ghost_hint(), None);
}

#[test]
fn e2e_peek_van_hoat_dong_binh_thuong_khi_co_hint() {
    // Khi từ vừa là prefix emoji vừa có dự đoán: peek vẫn là dự đoán từ (không bị đè).
    let mut e = Engine::new(EngineOptions {
        method: Method::Telex,
        suggest_vn_complete: true,
        style_words: vec![("phat".to_string(), 50)],
        ..Default::default()
    });
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "ph");
    let hint = e.emoji_ghost_hint();
    // QA-108: chỉ cần CÓ hint — glyph cụ thể phụ thuộc thứ tự shortcode trong danh mục sinh tự động
    // (⏯ từng mang `arrow22` nên đứng trước 👢 `boot`; nay là `play_or_pause_button`).
    assert!(hint.is_some(), "ph vẫn có hint emoji");
    assert_eq!(
        e.peek_completion().as_deref(),
        Some("at"),
        "peek ưu tiên chữ mờ dự đoán từ khi có ghost khác, không bị emoji đè"
    );
    // Tab vẫn nhận đúng chữ mờ dự đoán từ ("at" → "phat"), emoji không can thiệp
    let a = tab(&mut e, &mut buf);
    assert_eq!(text(&buf), "phat", "Tab phải nhận ghost từ: {a:?}");
}
