// SPDX-License-Identifier: GPL-3.0-or-later
//! RSI-6 (G22) — hồ sơ engine sau drain == hồ sơ config lưu từ CÙNG các lượt drain.
//!
//! Engine hợp nhất trong phiên (`style_clear_pending` → `style_dream_consolidate`), tray/macOS/Linux
//! hợp nhất lúc lưu (`merge_deltas` → `sanitize`). Hai nơi phải ra một kết quả — nếu lệch, người dùng
//! thấy gợi ý trong phiên khác với sau khi khởi động lại.

use textvn_config::{parse_style_drain, Config};
use textvn_core::{Engine, EngineOptions};

fn words() -> Vec<String> {
    let c1 = ['b', 'c', 'd', 'g', 'h', 'k', 'l', 'm', 'n', 'p'];
    let v = ['a', 'e', 'i', 'o', 'u'];
    let c2 = [
        "n", "m", "t", "p", "c", "ng", "nh", "ch", "s", "x", "l", "r", "d", "k",
    ];
    (0..700)
        .map(|i| format!("{}{}{}", c1[i % 10], v[(i / 10) % 5], c2[(i / 50) % 14]))
        .collect()
}

#[test]
fn rsi6_ho_so_engine_sau_drain_khop_ho_so_config_luu() {
    let mut e = Engine::new(EngineOptions {
        enabled: true,
        style_learning_enabled: true,
        ..Default::default()
    });
    let mut cfg = Config::default();
    // Hai đợt học, mỗi đợt drain hết như tray (nhiều lượt — trần mỗi lượt drain).
    for round in 0..2 {
        for (i, w) in words().iter().enumerate() {
            e.style_note_word(w);
            if i % (5 + round) == 0 {
                e.style_note_word("meeting");
            }
            if i % 9 == 0 {
                e.style_note_word("báo cáo");
            }
        }
        for _ in 0..64 {
            let json = e.style_drain_json();
            if json == "{}" {
                break;
            }
            let (ws, cs) = parse_style_drain(&json).expect("drain JSON hợp lệ");
            cfg.style_profile.merge_deltas(&ws, &cs);
        }
        let saved: Vec<(String, u32)> = cfg
            .style_profile
            .words
            .iter()
            .map(|w| (w.word.clone(), w.count))
            .collect();
        assert_eq!(
            e.options().style_words,
            saved,
            "đợt {round}: hồ sơ trong phiên phải đúng bằng hồ sơ lưu config (một luật hợp nhất)"
        );
    }
}
