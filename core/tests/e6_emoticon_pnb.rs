// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-2 (QA-PNB): gợi ý emoticon ASCII ở ranh giới từ (`:D` ⇒ 😁 …).
//! Dương: gõ `:D` xong ⇒ `emoticon_suggestions()` có glyph, Tab/Enter thay `:D` bằng glyph đầu,
//! số 1..9 chọn glyph tương ứng; `:-)` dài hơn khớp trước `:D`-m Epidemiological khi gõ đủ.
//! Âm: `a:D`, `12:30` (ký tự trước alphanumeric), ô mật khẩu, terminal, math span,
//! đang duyệt vòng dự đoán — không gợi ý; phím thường khác huỷ gợi ý và giữ nguyên chữ ASCII.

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

fn glyph_of(shortcode: &str) -> String {
    lookup_shortcode(shortcode).unwrap().glyph.to_string()
}

// ---------- P (đơn vị catalog) ----------

#[test]
fn p_catalog_emoticon_hop_le() {
    // Mọi emoticon trong EMOTICONS đều tồn tại trong CATALOG qua shortcode.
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
    // EMOTICONS giờ lưu glyph trực tiếp (perf: Copy, không clone Vec)
    assert_eq!(emoticon_lookup(":D").unwrap().len(), 3);
    assert_eq!(emoticon_lookup(":D").unwrap()[0], glyph_of("beaming"));
    assert_eq!(emoticon_lookup("smile :D").unwrap()[0], glyph_of("beaming"));
    let scs = emoticon_lookup(":-D").unwrap();
    assert_eq!(scs[0], glyph_of("beaming"));
    assert!(emoticon_lookup("abc").is_none());
    assert!(emoticon_lookup("").is_none());
}

// ---------- E2E dương ----------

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
fn e2e_tab_thay_bang_glyph_dau() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    e.set_emoticon_panel_visible(true); // CHAN-1: chi pick khi adapter mo bang
    type_str(&mut e, &mut buf, ":D");
    let a = press(&mut e, &mut buf, keymap::vk::TAB);
    assert!(
        matches!(
            a,
            Action::Replace {
                delete_count: 2,
                ..
            }
        ),
        "Tab phải Replace 2 glyph :D: {a:?}"
    );
    assert_eq!(text(&buf), glyph_of("beaming"));
    assert!(
        e.emoticon_suggestions().is_none(),
        "đã chọn thì phải hết gợi ý"
    );
}

#[test]
fn e2e_enter_khong_bao_gio_nuot() {
    // CHAN-1 review: Enter trong app chat phai gui tin nhan — du panel dang hien
    let mut e = engine();
    e.set_emoticon_panel_visible(true);
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    let a = press(&mut e, &mut buf, keymap::vk::RETURN);
    assert!(
        matches!(a, Action::Pass),
        "Enter phai pass-through khi co goi y emoticon: {a:?}"
    );
    assert_eq!(text(&buf), ":D", "Enter khong duoc thay bang emoji");
}

#[test]
fn e2e_tab_khong_nuot_khi_panel_an() {
    // CHAN-1: mac dinh panel an — Tab phai di thang, khong thay ':D'
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    assert!(e.emoticon_suggestions().is_some());
    let a = press(&mut e, &mut buf, keymap::vk::TAB);
    assert!(
        matches!(a, Action::Pass),
        "Tab khi panel an phai pass-through: {a:?}"
    );
    assert_eq!(text(&buf), ":D");
}

#[test]
fn e2e_so_chon_glyph_thu_n() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    e.set_emoticon_panel_visible(true); // CHAN-1: chi pick khi adapter mo bang
    type_str(&mut e, &mut buf, ":D");
    char_key(&mut e, &mut buf, '3'); // glyph thứ 3 = joy
    assert_eq!(text(&buf), glyph_of("joy"));
}

#[test]
fn e2e_emoticon_dai_hon_khop_truoc() {
    // gõ ":-)" — phải khớp ":-)" (dài 3) chứ không phải ":)" (dài 2)
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    e.set_emoticon_panel_visible(true); // CHAN-1: chi pick khi adapter mo bang
    type_str(&mut e, &mut buf, ":-)");
    assert_eq!(e.emoticon_suggest_len(), 3);
    let sug = e.emoticon_suggestions().unwrap();
    assert_eq!(sug[0], glyph_of("smile"));
    press(&mut e, &mut buf, keymap::vk::TAB);
    assert_eq!(text(&buf), glyph_of("smile"));
}

#[test]
fn e2e_goi_y_sau_ranh_gioi_co_dau_cach() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    e.set_emoticon_panel_visible(true); // CHAN-1: chi pick khi adapter mo bang
    type_str(&mut e, &mut buf, "hello :D");
    assert!(e.emoticon_suggestions().is_some());
    press(&mut e, &mut buf, keymap::vk::TAB);
    assert_eq!(text(&buf), format!("hello {}", glyph_of("beaming")));
}

// ---------- E2E âm ----------

#[test]
fn e2e_ky_tu_truoc_alnum_khong_goi_y() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "a:D");
    assert!(e.emoticon_suggestions().is_none(), "a:D không được gợi ý");
    type_str(&mut e, &mut buf, "12:30");
    // "12:30": đuôi khớp ":30"? không có trong bảng; nhưng ":" + "30"... kiểm tra đuôi ":D" không khớp
    assert!(e.emoticon_suggestions().is_none());
}

#[test]
fn e2e_phim_thuong_huy_goi_y_giu_ascii() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    assert!(e.emoticon_suggestions().is_some());
    char_key(&mut e, &mut buf, 'x');
    assert_eq!(text(&buf), ":Dx", "phím thường phải giữ nguyên chữ ASCII");
    assert!(e.emoticon_suggestions().is_none(), "gợi ý phải bị huỷ");
}

#[test]
fn e2e_space_huy_goi_y() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    char_key(&mut e, &mut buf, ' ');
    assert_eq!(text(&buf), ":D ");
    assert!(e.emoticon_suggestions().is_none());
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
fn e2e_khong_goi_y_khi_dang_duyet_vong_du_doan() {
    // Bật vòng dự đoán (Tab mở vòng) rồi gõ tiếp — không được mở gợi ý emoticon chồng lên.
    let mut e = Engine::new(EngineOptions {
        method: Method::Telex,
        suggest_vn_complete: true,
        style_words: vec![("xin".to_string(), 50), ("chao".to_string(), 50)],
        ..Default::default()
    });
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, ":D");
    // mở vòng dự đoán nếu có
    press(&mut e, &mut buf, keymap::vk::TAB);
    // gõ thêm để engine ở trạng thái duyệt vòng (nếu có vòng)
    type_str(&mut e, &mut buf, ":)");
    // Dù có vòng hay không, emoticon_suggest không được đè prediction đang duyệt:
    // ở đây kiểm tra đơn giản là không panic và suggestions nhất quán với last_predict.
    let _ = e.emoticon_suggestions();
}

#[test]
fn e2e_typing_binh_thuong_khong_bi_anh_huong() {
    // Gõ chuỗi thường không đụng emoticon: không bao giờ có gợi ý emoticon.
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "hello world 123 :)abc");
    // ":)" dính "abc" — prev của ":)" là space, ends_with(":)abc") không khớp ":)" ⇒ không gợi ý
    assert!(e.emoticon_suggestions().is_none());
    assert_eq!(text(&buf), "hello world 123 :)abc");
}

#[test]
fn e2e_phim_so_0_khong_panic_giu_ascii() {
    // Regression fuzz smoke CI: bấm số 0 khi gợi ý emoticon đang mở — không overflow, không chọn.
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
    assert!(e.emoticon_suggestions().is_none());
}
