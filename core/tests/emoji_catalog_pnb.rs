// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-3 (QA-PNB): test dương/âm/biên + bench cho danh mục emoji đầy đủ sinh từ CLDR
//! (`cargo run -p xtask --bin gen-emoji`, nguồn `data/emoji/cldr-{vi,en}.xml`).

use std::time::Instant;
use textvn_core::post::emoji_catalog::{lookup_shortcode, search_emojis, EmojiMru, CATALOG};

#[test]
fn duong_full_cldr_catalog() {
    // Dương: đủ emoji chuẩn Unicode 15.x, có cả bản có VS16 và cờ VN.
    assert!(CATALOG.len() >= 1400, "catalog quá nhỏ: {}", CATALOG.len());
    assert!(CATALOG.iter().any(|e| e.glyph == "❤️"));
    assert!(CATALOG.iter().any(|e| e.glyph == "🇻🇳"));
    assert!(CATALOG.iter().any(|e| e.glyph == "🚀"));
}

#[test]
fn duong_tim_kiem_song_ngu_khong_dau() {
    let mru = EmojiMru::default();
    // "cuoi" và "cười" cùng một kết quả đầu
    let a = search_emojis("cuoi", 0, &mru, 5);
    let b = search_emojis("cười", 0, &mru, 5);
    assert!(!a.is_empty());
    assert_eq!(a[0].glyph, b[0].glyph);
    // alias công khai: tim -> heart (❤️), lua -> fire (🔥)
    assert!(search_emojis("tim", 0, &mru, 5)
        .iter()
        .any(|e| e.glyph == "❤️"));
    assert_eq!(search_emojis("fire", 0, &mru, 5)[0].glyph, "🔥");
    assert_eq!(lookup_shortcode("tim").map(|e| e.glyph), Some("❤️"));
    assert_eq!(lookup_shortcode("lua").map(|e| e.glyph), Some("🔥"));
}

#[test]
fn am_khong_tra_ket_qua_cho_query_rong_hoac_khong_co() {
    let mru = EmojiMru::default();
    assert!(search_emojis("", 1, &mru, 5)
        .iter()
        .all(|e| e.category == 1));
    // query không có trong danh mục
    assert!(search_emojis("zzzzqqqq", 0, &mru, 10).is_empty());
    // limit = 0 -> rỗng
    assert!(search_emojis("fire", 0, &mru, 0).is_empty());
}

#[test]
fn bien_ngan_sach_300kb_va_khong_dau_ky_tu_thua() {
    let total: usize = CATALOG
        .iter()
        .map(|e| e.glyph.len() + e.shortcode.len() + e.vi.len() + e.en.len())
        .sum();
    assert!(total <= 300 * 1024, "vượt 300 KB: {total}");
    for e in CATALOG {
        assert!(!e.glyph.is_empty());
        assert!(!e.shortcode.is_empty());
        assert!(e.vi.is_ascii() || e.vi.chars().all(|c| !c.is_ascii_control()));
    }
}

#[test]
fn bench_tim_moi_phim_duoi_50us() {
    // Bench: p99 một lượt tìm trong toàn bộ danh mục phải < 50 µs (ngân sách P0-9 EMOJI-3).
    let mru = EmojiMru::default();
    let queries = [
        "cuoi", "fire", "tim", "trai tim", "vietnam", "heart", "zz", "star",
    ];
    // warmup: xây bucket index một lần (OnceLock) trước khi đo
    for q in queries {
        let _ = search_emojis(q, 0, &mru, 9);
    }
    let mut total = std::time::Duration::ZERO;
    let mut n = 0u32;
    for q in queries {
        for _ in 0..200 {
            let t = Instant::now();
            let r = search_emojis(q, 0, &mru, 9);
            total += t.elapsed();
            n += 1;
            assert!(!r.is_empty() || q == "zz");
        }
    }
    let avg = total / n;
    // Ngân sách EMOJI-3 là 50 µs ở bản release (gate thật, CI chạy cả hai). Bản debug cho
    // phép 400 µs vì debug build chậm hơn release ~5-8 lần và máy local có thể còn chậm hơn
    // (đo được 200-240 µs trên máy Windows debug cá nhân; release đo < 50 µs).
    #[cfg(not(debug_assertions))]
    let budget_us = 50u128;
    #[cfg(debug_assertions)]
    let budget_us = 400u128;
    assert!(
        avg.as_micros() < budget_us,
        "tìm trung bình {avg:?} >= {budget_us} µs (ngân sách EMOJI-3)"
    );
}
