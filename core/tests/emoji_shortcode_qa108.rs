// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-108 — chất lượng shortcode và emoticon của danh mục emoji (sinh bởi `cargo xtask` bin
//! `gen-emoji`). Ảnh chủ repo 2026-12-05: gõ `:ff` thấy `:animal101:`, `:bae2:` — 758/1477 emoji
//! mang shortcode "nhóm + số" vì bộ sinh lấy từ khoá đầu (CLDR xếp alphabet: "animal", "arrow")
//! rồi đánh số khi trùng. Nay trùng ⇒ dùng tên chính thức (`tts`, "giraffe"). Đi kèm: emoticon
//! `:(` từng gợi ý 🤢 (buồn nôn) đầu tiên.

use textvn_core::post::emoji_catalog::{emoticon_lookup, lookup_shortcode, CATALOG};

fn numbered(sc: &str) -> bool {
    let digits = sc.chars().rev().take_while(char::is_ascii_digit).count();
    digits > 0
        && digits < sc.len()
        && sc[..sc.len() - digits]
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_')
}

/// Dương: emoji quen thuộc có shortcode đúng tên, đoán được.
#[test]
fn qa108_duong_shortcode_theo_ten_chinh_thuc() {
    for (sc, glyph) in [
        ("giraffe", "🦒"),
        ("alpaca", "🦙"),
        ("bison", "🦬"),
        ("water_buffalo", "🐃"),
        ("poodle", "🐩"),
        ("dog", "🐕"),
        ("hot_dog", "🌭"),
        ("bear", "🐻"),
        ("teddy_bear", "🧸"),
        ("face_blowing_a_kiss", "😘"),
    ] {
        let e = lookup_shortcode(sc).unwrap_or_else(|| panic!("thiếu shortcode `{sc}`"));
        assert_eq!(e.glyph, glyph, "`:{sc}:` phải là {glyph}");
    }
}

/// Dương: shortcode cũ không đánh số vẫn giữ (không phá thói quen gõ).
#[test]
fn qa108_duong_shortcode_cu_khong_danh_so_van_giu() {
    for sc in [
        "smile", "fire", "heart", "thumbsup", "angel", "confused", "cry", "joy",
    ] {
        assert!(lookup_shortcode(sc).is_some(), "mất shortcode cũ `{sc}`");
    }
}

/// Âm: không còn shortcode kiểu `animal101`; còn sót tối đa vài mục (tên chính thức cũng trùng).
#[test]
fn qa108_am_khong_con_shortcode_danh_so_hang_loat() {
    let left: Vec<&str> = CATALOG
        .iter()
        .map(|e| e.shortcode)
        .filter(|s| numbered(s))
        .collect();
    assert!(
        left.len() <= 25,
        "{} shortcode đánh số (trước QA-108: 758): {:?}",
        left.len(),
        &left[..left.len().min(30)]
    );
    for bad in [
        "animal101",
        "animal52",
        "bae2",
        "face10",
        "crazy2",
        "arrow23",
    ] {
        assert!(
            lookup_shortcode(bad).is_none(),
            "`{bad}` còn trong danh mục"
        );
    }
}

/// Âm: emoticon mặt buồn không gợi ý 🤢; `-_-` không gợi ý 🤖; `:o)` không gợi ý 😎.
#[test]
fn qa108_am_emoticon_dung_nghia() {
    let first = |e: &str| emoticon_lookup(e).and_then(|g| g.first().copied());
    for sad in [":(", ":-("] {
        let g = emoticon_lookup(sad).expect(sad);
        assert!(!g.contains(&"🤢"), "{sad} không được gợi ý 🤢");
        assert_eq!(first(sad), Some("🙁"), "{sad} gợi ý mặt buồn trước");
    }
    assert!(!emoticon_lookup("-_-").unwrap().contains(&"🤖"));
    assert_eq!(first("-_-"), Some("😑"));
    assert!(!emoticon_lookup(":o)").unwrap().contains(&"😎"));
}

/// Biên: shortcode là duy nhất, ASCII thường/số/`_`, vừa bộ đệm C ABI 32 byte (≤ 31).
#[test]
fn qa108_bien_shortcode_hop_le() {
    let mut seen = std::collections::HashSet::new();
    for e in CATALOG {
        assert!(seen.insert(e.shortcode), "trùng `{}`", e.shortcode);
        assert!(
            e.shortcode.chars().all(|c| c.is_ascii_lowercase()
                || c.is_ascii_digit()
                || c == '_'
                || c == '+'
                || c == '-'),
            "ký tự lạ trong `{}`",
            e.shortcode
        );
        assert!(
            (1..=31).contains(&e.shortcode.len()),
            "độ dài `{}` = {}",
            e.shortcode,
            e.shortcode.len()
        );
    }
}

/// Dương: emoji phổ biến đứng đầu khi cùng kiểu khớp với nhiều mục khác (`pa` ⇒ 🎉 trước `paperclip`);
/// âm: khớp đúng toàn bộ shortcode vẫn thắng mục phổ biến (`panda` ⇒ 🐼).
#[test]
fn qa108_xep_hang_uu_tien_emoji_pho_bien() {
    use textvn_core::post::emoji_catalog::search_emojis;
    let mru = Default::default();
    assert_eq!(
        search_emojis("pa", 0xFF, &mru, 9).first().map(|e| e.glyph),
        Some("🎉")
    );
    assert_eq!(
        search_emojis("panda", 0xFF, &mru, 9)
            .first()
            .map(|e| e.glyph),
        Some("🐼")
    );
}
