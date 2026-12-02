// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-2 (QA-PNB): gợi ý emoticon ASCII ở ranh giới từ (`:D` ⇒ 😄 …).
//! Mô hình adapter-pick (CHAN-1 review): engine KHÔNG chặn phím nào trong hot path —
//! `emoticon_suggestions()` trả gợi ý (pull), adapter tự chặn Tab/số khi bảng đang HIỆN rồi gọi
//! `emoji_accept_suggestion(idx)` để thay emoticon bằng glyph. Enter/Tab/1-9 luôn pass-through
//! nếu adapter không hỏi ⇒ không bao giờ "chiếm phím vô hình".
//! Âm: `a:D`, `12:30`, secure, terminal, math span, đang duyệt vòng dự đoán.

use strategy::{IME_FIELD_SECURE, IME_FIELD_TERMINAL};
use textvn_core::post::emoji_catalog::{emoticon_lookup, lookup_shortcode, CATALOG, EMOTICONS};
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

fn press(e: &mut Engine, buf: &mut Vec<char>, vk: u32) -> Action {
    let k = KeyEvent::key_down(vk);
    let o = e.key(&k);
    apply(buf, &o.action, &k);
    o.action
}

fn char_key(e: &mut Engine, buf: &mut Vec<char>, c: char) -> Action {
    let k = KeyEvent::char_down(c);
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

/// Mô phỏng adapter: bảng đang hiện, user chọn glyph thứ `idx` (Tab = 0, số n = n-1).
fn accept(e: &mut Engine, buf: &mut Vec<char>, idx: usize) -> Action {
    let o = e
        .emoji_accept_suggestion(idx)
        .expect("phải có outcome khi đang có gợi ý");
    let a = o.action.clone();
    apply(buf, &o.action, &KeyEvent::key_down(keymap::vk::TAB));
    a
}

fn glyph_of(shortcode: &str) -> String {
    lookup_shortcode(shortcode).unwrap().glyph.to_string()
}

// ---------- P (đơn vị catalog) ----------

#[test]
fn p_catalog_emoticon_hop_le() {
    // Mọi glyph trong EMOTICONS đều tồn tại trong CATALOG.
    assert!(EMOTICONS.len() >= 20);
    for (emo, glyphs) in EMOTICONS {
        assert!(!emo.is_empty());
        assert!(!glyphs.is_empty());
        for g in *glyphs {
            assert!(
                CATALOG.iter().any(|e| e.glyph == *g),
                "glyph {g} của {emo} phải có trong CATALOG"
            );
        }
    }
    // Sắp xếp: emoticon dài hơn đứng trước (khớp dài nhất trước).
    let lens: Vec<usize> = EMOTICONS.iter().map(|(e, _)| e.chars().count()).collect();
    let mut sorted = lens.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(lens, sorted, "EMOTICONS phải sort độ dài giảm dần");
}

#[test]
fn p_emoticon_lookup_duoi_chuoi() {
    // EMOTICONS lưu glyph trực tiếp (perf: Copy, không clone Vec)
    assert_eq!(emoticon_lookup(":D").unwrap().len(), 3);
    assert_eq!(emoticon_lookup(":D").unwrap()[0], glyph_of("beaming"));
    assert_eq!(emoticon_lookup("smile :D").unwrap()[0], glyph_of("beaming"));
    let scs = emoticon_lookup(":-D").unwrap();
    assert_eq!(scs[0], glyph_of("beaming"));
    assert!(emoticon_lookup("abc").is_none());
    assert!(emoticon_lookup("").is_none());
}

// ---------- E2E dương (adapter-pick) ----------

#[test]
fn e2e_go_xong_emoticon_mo_goi_y() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    assert_eq!(text(&buf), ":D");
    let sug = e.emoticon_suggestions().expect("phải có gợi ý sau :D");
    assert_eq!(sug[0], glyph_of("beaming"));
    assert_eq!(e.emoticon_suggest_len(), 2);
}

#[test]
fn e2e_accept_thay_bang_glyph_dau() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    let a = accept(&mut e, &mut buf, 0); // Tab khi bảng hiện = accept(0)
    assert!(
        matches!(
            a,
            Action::Replace {
                delete_count: 2,
                ..
            }
        ),
        "accept phải Replace 2 glyph :D: {a:?}"
    );
    assert_eq!(text(&buf), glyph_of("beaming"));
}

#[test]
fn e2e_accept_theo_so() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    accept(&mut e, &mut buf, 2); // số 3 = glyph thứ 3 = joy
    assert_eq!(text(&buf), glyph_of("joy"));
}

#[test]
fn e2e_accept_roi_backspace_thi_mat_goi_y() {
    // CHAN-1 review: sau accept, record phải xoá ':D' khỏi recent/sentence.
    // Nếu delete: 0 thì Backspace chỉ xoá glyph, ':D' còn lại -> gợi ý quay lại -> accept lần 2 xoá nhầm chữ.
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "vui :D");
    assert!(e.emoticon_suggestions().is_some());
    accept(&mut e, &mut buf, 0);
    assert_eq!(text(&buf), format!("vui {}", glyph_of("beaming")));
    let a = press(&mut e, &mut buf, keymap::vk::BACK); // user xoá emoji vừa chèn
    if matches!(a, Action::Pass) {
        buf.pop(); // app tự xoá 1 ký tự khi engine trả Pass
    }
    assert_eq!(text(&buf), "vui ");
    assert!(
        e.emoticon_suggestions().is_none(),
        "sau accept+Backspace phải hết gợi ý (recent đã mất ':D')"
    );
    assert!(e.emoji_accept_suggestion(0).is_none());
}

#[test]
fn e2e_accept_lan_2_tra_none_khong_xoa_nham() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    accept(&mut e, &mut buf, 0);
    assert!(
        e.emoji_accept_suggestion(0).is_none(),
        "accept lần 2 phải None vì đã hết gợi ý"
    );
    assert_eq!(text(&buf), glyph_of("beaming"));
}

#[test]
fn e2e_accept_roi_go_tiep_khong_mat_chu() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    accept(&mut e, &mut buf, 0);
    char_key(&mut e, &mut buf, 'x');
    assert_eq!(text(&buf), format!("{}x", glyph_of("beaming")));
}

#[test]
fn e2e_emoticon_dai_hon_khop_truoc() {
    // gõ ":-)" — phải khớp ":-)" (dài 3) chứ không phải ":)" (dài 2)
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":-)");
    assert_eq!(e.emoticon_suggest_len(), 3);
    let sug = e.emoticon_suggestions().unwrap();
    assert_eq!(sug[0], glyph_of("smile"));
    accept(&mut e, &mut buf, 0);
    assert_eq!(text(&buf), glyph_of("smile"));
}

#[test]
fn e2e_goi_y_sau_ranh_gioi_co_dau_cach() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "hello :D");
    assert!(e.emoticon_suggestions().is_some());
    accept(&mut e, &mut buf, 0);
    assert_eq!(text(&buf), format!("hello {}", glyph_of("beaming")));
}

// ---------- E2E âm ----------

#[test]
fn e2e_tab_enter_luon_pass_through() {
    // CHAN-1: engine không bao giờ tự chặn Tab/Enter — phím đi thẳng
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    assert!(e.emoticon_suggestions().is_some());
    let a = press(&mut e, &mut buf, keymap::vk::TAB);
    assert!(matches!(a, Action::Pass), "Tab phải pass-through: {a:?}");
    let a = press(&mut e, &mut buf, keymap::vk::RETURN);
    assert!(matches!(a, Action::Pass), "Enter phải pass-through: {a:?}");
    assert_eq!(text(&buf), ":D");
}

#[test]
fn e2e_ky_tu_truoc_alnum_khong_goi_y() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "a:D");
    assert!(e.emoticon_suggestions().is_none(), "a:D không được gợi ý");
    type_str(&mut e, &mut buf, "12:30");
    assert!(e.emoticon_suggestions().is_none());
}

#[test]
fn e2e_phim_thuong_giu_ascii() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    assert!(e.emoticon_suggestions().is_some());
    char_key(&mut e, &mut buf, 'x');
    assert_eq!(text(&buf), ":Dx", "phím thường phải giữ nguyên chữ ASCII");
    assert!(
        e.emoticon_suggestions().is_none(),
        "gợi ý phải hết sau khi gõ thêm"
    );
}

#[test]
fn e2e_space_giu_ascii() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    char_key(&mut e, &mut buf, ' ');
    assert_eq!(text(&buf), ":D ");
    assert!(e.emoticon_suggestions().is_none());
}

#[test]
fn e2e_phim_so_0_khong_panic() {
    // Regression fuzz smoke CI: số 0 không được gây overflow/panic
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    assert!(e.emoticon_suggestions().is_some());
    char_key(&mut e, &mut buf, '0');
    assert_eq!(
        text(&buf),
        ":D0",
        "phím 0 phải giữ nguyên chữ ASCII, không panic"
    );
    // accept với idx ngoài rango -> None, không panic
    assert!(e.emoji_accept_suggestion(99).is_none());
}

#[test]
fn e2e_khong_goi_y_o_mat_khau() {
    let mut e = engine();
    e.set_context(Context {
        field_role: IME_FIELD_SECURE,
        ..Default::default()
    });
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    assert!(e.emoticon_suggestions().is_none());
}

#[test]
fn e2e_khong_goi_y_o_terminal() {
    let mut e = engine();
    e.set_context(Context {
        field_role: IME_FIELD_TERMINAL,
        ..Default::default()
    });
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    assert!(e.emoticon_suggestions().is_none());
}

#[test]
fn e2e_khong_goi_y_trong_math_span() {
    let mut opts = EngineOptions {
        method: Method::Telex,
        suggest_vn_complete: true,
        ..Default::default()
    };
    opts.math.enabled = true;
    let mut e = Engine::new(opts);
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "$:D");
    assert!(
        e.emoticon_suggestions().is_none(),
        "trong math span ($...) không gợi ý emoticon"
    );
}

#[test]
fn e2e_typing_binh_thuong_khong_bi_anh_huong() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "hello world 123 :)abc");
    assert!(e.emoticon_suggestions().is_none());
    assert_eq!(text(&buf), "hello world 123 :)abc");
}
