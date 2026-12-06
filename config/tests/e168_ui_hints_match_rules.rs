// SPDX-License-Identifier: GPL-3.0-or-later
//! E168 — chữ hướng dẫn của tab "Từ điển EN" và "Gõ tắt" phải khớp luật thật của lõi.
//! Từng ghi "tối đa 15 ký tự" cho từ điển EN (Windows + Linux) trong khi `normalize_english_words` KHÔNG giới hạn độ dài
//! (chỉ lọc chữ cái ASCII) — người dùng tin một giới hạn không có. Test này giữ hai phía cùng đúng: luật (dương / âm / biên)
//! và chữ hướng dẫn trong `data/ui/strings.toml` (nguồn duy nhất của chữ giao diện, G22).

use textvn_config::doc::normalize_english_words;

fn catalog() -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/ui/strings.toml");
    std::fs::read_to_string(p).expect("đọc data/ui/strings.toml")
}

/// Giá trị `vi` của một mục `[[string]]` theo `id`.
fn vi_of(toml: &str, id: &str) -> String {
    let mut lines = toml.lines();
    while let Some(l) = lines.next() {
        if l.trim() == format!("id = \"{id}\"") {
            for v in lines.by_ref() {
                if let Some(rest) = v.strip_prefix("vi = \"") {
                    return rest.trim_end_matches('"').to_owned();
                }
            }
        }
    }
    panic!("không có mục {id}");
}

/// Luật thật: không có giới hạn độ dài (biên 15/16/63 ký tự đều được giữ); chỉ chữ cái ASCII, hạ chữ thường, bỏ trùng.
#[test]
fn e168_tu_dien_en_khong_gioi_han_do_dai_chi_loc_chu_cai_ascii() {
    for n in [1usize, 15, 16, 63, 64, 200] {
        let w = "a".repeat(n);
        assert_eq!(normalize_english_words(&w), vec![w.clone()], "{n} ký tự");
    }
    // Âm: có ký tự ngoài a–z thì bỏ dòng đó; dòng ghi chú và dòng trống bị bỏ.
    assert!(normalize_english_words("co-op\ncafé\nwork2\n# ghi chú\n\n").is_empty());
    // Hạ chữ thường + bỏ trùng.
    assert_eq!(
        normalize_english_words("API\napi\nText"),
        vec!["api", "text"]
    );
}

/// Chữ hướng dẫn không hứa giới hạn không có, và vẫn nói đúng luật có thật.
#[test]
fn e168_chu_huong_dan_tu_dien_en_khop_luat() {
    let t = vi_of(&catalog(), "hint_english_words");
    assert!(
        !t.contains("15 ký tự") && !t.contains("tối đa"),
        "hứa giới hạn không có: {t}"
    );
    assert!(
        t.contains("a–z") && t.contains('#'),
        "thiếu luật chữ cái / ghi chú: {t}"
    );
}

/// Tab Gõ tắt: nói cách bung (Tab hoặc Space) và đúng giới hạn nội dung của lõi (`EXPAND_MAX` = 64).
#[test]
fn e168_chu_huong_dan_go_tat_co_cach_bung_va_gioi_han_dung() {
    let t = vi_of(&catalog(), "hint_macros");
    assert!(t.contains("Tab hoặc Space"), "thiếu cách bung: {t}");
    assert!(
        t.contains(&format!("{} ký tự", textvn_config::macro_text::EXPAND_MAX)),
        "giới hạn nội dung phải khớp lõi: {t}"
    );
}
