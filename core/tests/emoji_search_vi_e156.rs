// SPDX-License-Identifier: GPL-3.0-or-later
//! E156 (AUDIT-108) — tìm emoji bằng từ khoá tiếng Việt. Chuỗi tìm kiếm `hay` từng bị cắt cứng 50 byte
//! (sau shortcode + từ khoá EN) ⇒ từ khoá VI đứng cuối bị mất; shortcode tên thật ở 0.2.107 đẩy thêm
//! ra ngoài: 7 → 83 emoji không tìm được bằng từ khoá VI đầu tiên (vd `:diem` không ra 🛫).
//! Kèm QA-107 #3: dòng chú thích VI lặp chữ ("cười cười chảy nước mắt").

use textvn_core::post::emoji_catalog::{
    fold_search_key, search_emojis, vi_display_keywords, CATALOG,
};

fn first_vi_word(vi: &str) -> Option<String> {
    vi.split(|c: char| c.is_whitespace() || c == ',')
        .find(|w| !w.is_empty())
        .map(fold_search_key)
}

/// Dương: MỌI emoji tìm được bằng từ khoá VI đầu tiên (bỏ dấu) — không còn cắt mất phần VI.
#[test]
fn e156_duong_moi_emoji_tim_duoc_bang_tu_khoa_viet_dau_tien() {
    let mru = Default::default();
    let mut missed = Vec::new();
    for e in CATALOG {
        let Some(w) = first_vi_word(e.vi) else {
            continue;
        };
        if w.chars().count() < 2 {
            continue;
        }
        if !search_emojis(&w, 0xFF, &mru, CATALOG.len())
            .iter()
            .any(|x| x.glyph == e.glyph)
        {
            missed.push(format!("{} `{w}`", e.glyph));
        }
    }
    assert!(
        missed.is_empty(),
        "{} emoji không tìm được bằng từ khoá VI: {:?}",
        missed.len(),
        &missed[..missed.len().min(10)]
    );
}

/// Dương: ví dụ người dùng thật — `diem` ra 🛫, `huou` ra 🦒, `cuoi` ra 😂.
#[test]
fn e156_duong_vi_du_nguoi_dung() {
    let mru = Default::default();
    for (q, g) in [
        ("diem", "🛫"),
        ("huou cao co", "🦒"),
        ("cuoi chay nuoc mat", "😂"),
    ] {
        assert!(
            search_emojis(q, 0xFF, &mru, CATALOG.len())
                .iter()
                .any(|x| x.glyph == g),
            "`{q}` phải ra {g}"
        );
    }
}

/// Âm: dòng chú thích VI không lặp cụm ("cười" đứng riêng rồi lại "cười chảy nước mắt" ⇒ "cười cười …")
/// và không còn thực thể XML thô (`&quot;`). Từ láy trong một cụm ("mãi mãi", "tuk tuk") là hợp lệ.
#[test]
fn e156_am_chu_thich_khong_lap_cum_khong_thuc_the_xml() {
    let mut bad = Vec::new();
    for e in CATALOG {
        let shown = vi_display_keywords(e.vi);
        let phrases: Vec<&str> = shown.split(", ").collect();
        for (i, p) in phrases.iter().enumerate() {
            let inside = phrases
                .iter()
                .enumerate()
                .any(|(j, q)| i != j && p != q && format!(" {q} ").contains(&format!(" {p} ")));
            if inside || phrases[..i].contains(p) {
                bad.push(format!("{} «{p}»", e.glyph));
            }
        }
        for field in [e.vi, e.en, e.hay] {
            if field.contains("&quot;") || field.contains("&amp;") || field.contains("&lt;") {
                bad.push(format!("{} thực thể XML", e.glyph));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} lỗi chú thích: {:?}",
        bad.len(),
        &bad[..bad.len().min(10)]
    );
}

/// Biên: chuỗi tìm kiếm đủ dài cho mọi từ khoá nhưng có trần (≤ 400 byte), cắt ở ranh giới từ.
#[test]
fn e156_bien_chuoi_tim_kiem_co_tran() {
    for e in CATALOG {
        assert!(e.hay.len() <= 400, "{} hay {} byte", e.glyph, e.hay.len());
        assert!(!e.hay.ends_with(' '), "{} hay cắt giữa từ", e.glyph);
    }
}
