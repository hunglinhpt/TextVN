// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-4 (QA-PNB): xếp hạng thông minh theo ngữ cảnh câu.
//! Học chỉ lưu cặp (từ khoá fold, emoji) — KHÔNG lưu nội dung câu (G8). Sau khi chọn emoji
//! sau một từ ("chuc mung :tada:" ⇒ 🎉), gõ lại "chuc mung :" thì 🎉 được boost lên đầu
//! `emoji_search_smart`. Âm: từ khác không boost, từ 1 ký tự / toàn số không học,
//! `:shortcode:` đã đóng không bị nhầm thành ngữ cảnh, ctx rỗng ⇒ kết quả y hệt `emoji_search`.

use textvn_core::post::emoji_catalog::{
    apply_context_boost, lookup_shortcode, search_emojis, EmojiContext, EMOJI_CTX_CAP,
};
use textvn_core::{keymap, Action, Engine, EngineOptions, KeyEvent, Method};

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

fn text(buf: &[char]) -> String {
    buf.iter().collect()
}

fn tada() -> &'static str {
    lookup_shortcode("tada").unwrap().glyph
}

// ---------- P (đơn vị EmojiContext / boost) ----------

#[test]
fn p_ctx_record_lookup_fold() {
    let mut ctx = EmojiContext::default();
    assert!(ctx.record("chúc mừng", tada()));
    // fold không dấu: "chuc mung" khớp với "chúc mừng"
    assert!(ctx.lookup("chuc mung").is_some());
    assert!(ctx.lookup("CHUC MUNG").is_some());
    assert!(ctx.lookup("hello").is_none());
    // từ 1 ký tự / rỗng không học
    assert!(!ctx.record("a", tada()));
    assert!(!ctx.record("", tada()));
    // glyph không có trong CATALOG không học
    assert!(!ctx.record("chuc", "🦄🦄not-a-glyph"));
}

#[test]
fn p_ctx_cap_gioi_han() {
    let mut ctx = EmojiContext::default();
    for i in 0..(EMOJI_CTX_CAP + 20) {
        let w = format!("word{i:03}");
        assert!(ctx.record(&w, tada()));
    }
    assert_eq!(ctx.len(), EMOJI_CTX_CAP);
    // từ mới nhất vẫn còn
    assert!(ctx
        .lookup(&format!("word{:03}", EMOJI_CTX_CAP + 19))
        .is_some());
}

#[test]
fn p_boost_dua_len_dau() {
    let mut ctx = EmojiContext::default();
    ctx.record("chuc mung", tada());
    let fire = lookup_shortcode("fire").unwrap();
    let base = vec![fire, lookup_shortcode("smile").unwrap()];
    let out = apply_context_boost(base.clone(), Some("chuc mung"), &ctx);
    assert_eq!(out[0].glyph, tada());
    assert_eq!(
        out.len(),
        3,
        "emoji học được chèn thêm lên đầu khi chưa có trong kết quả"
    );
    // đã có trong kết quả thì chỉ đổi vị trí
    let base2 = vec![fire, lookup_shortcode("tada").unwrap()];
    let out2 = apply_context_boost(base2, Some("chuc mung"), &ctx);
    assert_eq!(out2[0].glyph, tada());
    assert_eq!(out2[1].glyph, fire.glyph);
    // ctx rỗng hoặc từ không học: giữ nguyên
    let out3 = apply_context_boost(base.clone(), Some("hello"), &ctx);
    assert_eq!(out3[0].glyph, fire.glyph);
    let out4 = apply_context_boost(base.clone(), None, &ctx);
    assert_eq!(out4[0].glyph, fire.glyph);
}

// ---------- E2E ----------

#[test]
fn e2e_hoc_ngu_canh_va_boost() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    // gõ "chuc mung :tada:" — inline shortcode thay bằng 🎉 và học ngữ cảnh "mung" ⇒ 🎉
    type_str(&mut e, &mut buf, "chuc mung :tada:");
    assert_eq!(text(&buf), format!("chuc mung {}", tada()));
    // gõ tiếp " chuc mung :" — từ trước `:` mở là "mung" ⇒ boost 🎉 lên đầu
    type_str(&mut e, &mut buf, " chuc mung :");
    let smart = e.emoji_search_smart("", 0xFF, 10);
    assert_eq!(
        smart[0].glyph,
        tada(),
        "emoji đã học theo ngữ cảnh phải lên đầu: {:?}",
        smart.iter().map(|x| x.glyph).collect::<Vec<_>>()
    );
}

#[test]
fn e2e_tu_khac_khong_boost() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "hello :tada:");
    type_str(&mut e, &mut buf, " bye :");
    let smart = e.emoji_search_smart("", 0xFF, 10);
    let plain = e.emoji_search("", 0xFF, 10);
    // 'bye' chưa được học ⇒ smart phải GIỐNG plain (MRU vẫn đầu, không boost thêm)
    assert_eq!(
        smart.iter().map(|x| x.glyph).collect::<Vec<_>>(),
        plain.iter().map(|x| x.glyph).collect::<Vec<_>>(),
        "từ 'bye' chưa học thì không được boost"
    );
}

#[test]
fn e2e_khong_hoc_tu_1_ky_tu_hoac_so() {
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "a :tada:");
    type_str(&mut e, &mut buf, " a :");
    let smart = e.emoji_search_smart("", 0xFF, 10);
    let plain = e.emoji_search("", 0xFF, 10);
    assert_eq!(
        smart.iter().map(|x| x.glyph).collect::<Vec<_>>(),
        plain.iter().map(|x| x.glyph).collect::<Vec<_>>(),
        "từ 1 ký tự không được học ngữ cảnh"
    );

    let mut e2 = engine();
    let mut buf2: Vec<char> = Vec::new();
    type_str(&mut e2, &mut buf2, "12:30"); // không phải cặp :word: mở
    type_str(&mut e2, &mut buf2, " 12 :");
    let smart2 = e2.emoji_search_smart("", 0xFF, 10);
    let plain2 = e2.emoji_search("", 0xFF, 10);
    assert_eq!(
        smart2.iter().map(|x| x.glyph).collect::<Vec<_>>(),
        plain2.iter().map(|x| x.glyph).collect::<Vec<_>>(),
        "từ toàn số không được học ngữ cảnh"
    );
}

#[test]
fn e2e_emoticon_cung_hoc_ngu_canh() {
    // EMOJI-2 + EMOJI-4: chọn emoticon `:D` sau một từ thì từ đó ⇒ emoji được học.
    let mut e = engine();
    let mut buf: Vec<char> = Vec::new();
    type_str(&mut e, &mut buf, "vui :D");
    e.set_emoticon_panel_visible(true); // CHAN-1: chi pick khi adapter mo bang
    let k = KeyEvent::key_down(keymap::vk::TAB);
    let o = e.key(&k);
    apply(&mut buf, &o.action, &k);
    let beaming = lookup_shortcode("beaming").unwrap().glyph;
    assert_eq!(text(&buf), format!("vui {}", beaming));
    // gõ lại "vui :" — ngữ cảnh "vui" đã học ⇒ 😁 lên đầu danh sách gợi ý
    type_str(&mut e, &mut buf, " vui :");
    let smart = e.emoji_search_smart("", 0xFF, 10);
    assert_eq!(smart[0].glyph, beaming);
}

#[test]
fn e2e_search_binh_thuong_khong_doi_khi_khong_co_ctx() {
    let e = engine();
    let a = e.emoji_search_smart("fire", 0xFF, 5);
    let b = e.emoji_search("fire", 0xFF, 5);
    let mru = textvn_core::post::emoji_catalog::EmojiMru::default();
    let c = search_emojis("fire", 0xFF, &mru, 5);
    assert_eq!(
        a.iter().map(|x| x.glyph).collect::<Vec<_>>(),
        b.iter().map(|x| x.glyph).collect::<Vec<_>>()
    );
    assert_eq!(
        b.iter().map(|x| x.glyph).collect::<Vec<_>>(),
        c.iter().map(|x| x.glyph).collect::<Vec<_>>()
    );
}
