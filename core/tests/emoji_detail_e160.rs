// SPDX-License-Identifier: GPL-3.0-or-later
//! E160 — dòng chú thích Bảng Emoji (3 OS) hiện chữ người đọc hiểu được.
//! 0.2.108: 😂 ghi "crying face feels" (3 từ khoá CLDR đầu theo vần) và chân bảng hiện dấu backtick thô
//! ("Gõ `:smile:` …") — chuỗi giao diện viết như Markdown.
//!
//! Dương: `en` là tên chuẩn CLDR (😂 "face with tears of joy", 🎉 "party popper"). Âm: không chuỗi giao diện
//! nào chứa backtick. Biên: mọi emoji có `en` không rỗng, chữ thường, không thực thể XML.

use textvn_core::post::emoji_catalog::CATALOG;

fn en_of(glyph: &str) -> &'static str {
    CATALOG
        .iter()
        .find(|e| e.glyph == glyph)
        .unwrap_or_else(|| panic!("thiếu {glyph}"))
        .en
}

#[test]
fn e160_duong_chu_thich_en_la_ten_chuan() {
    assert_eq!(en_of("😂"), "face with tears of joy");
    assert_eq!(en_of("🎉"), "party popper");
    assert_eq!(en_of("🐼"), "panda");
}

#[test]
fn e160_am_chuoi_giao_dien_khong_co_backtick() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let toml = std::fs::read_to_string(root.join("data/ui/strings.toml")).unwrap();
    for line in toml.lines().filter(|l| l.trim_start().starts_with("vi =")) {
        assert!(
            !line.contains('`'),
            "chuỗi giao diện chứa backtick (Markdown thô): {line}"
        );
    }
}

#[test]
fn e160_bien_moi_emoji_co_chu_thich_en_doc_duoc() {
    for e in CATALOG.iter() {
        assert!(
            !e.en.trim().is_empty(),
            "{} :{}: thiếu chú thích EN",
            e.glyph,
            e.shortcode
        );
        assert_eq!(e.en, e.en.to_lowercase(), "{} :{}:", e.glyph, e.shortcode);
        assert!(
            !e.en.contains('&'),
            "{} :{}: thực thể XML: {}",
            e.glyph,
            e.shortcode,
            e.en
        );
    }
}
