// SPDX-License-Identifier: GPL-3.0-or-later
//! RSI-6 (P0-8 §6 M5) — "giấc mơ" hợp nhất hồ sơ cá nhân ở đường chậm (lúc host drain).
//!
//! Lỗi gốc đo được (bench `dream-rsi`, lượt học cá nhân): hồ sơ TRONG phiên (trần 500) bị xáo liên tục,
//! cứ 64 lần thay từ thì mọi count chia đôi (R2-146) ⇒ sau phiên dài mọi mục về count 1 — gõ lại cùng
//! nội dung trong phiên chỉ tiết kiệm VI 9,6% / EN 9,3%, trong khi hồ sơ lưu config (hợp nhất count
//! thật) cho 11,4% / 17,1% sau khởi động lại. Sau RSI-6: drain dựng lại hồ sơ phiên bằng CÙNG luật.

use textvn_core::post::style_consolidate::{consolidate, STYLE_ONEOFF_KEEP, STYLE_WORD_CAP};
use textvn_core::{Engine, EngineOptions};

fn learn_opts() -> EngineOptions {
    EngineOptions {
        enabled: true,
        style_learning_enabled: true,
        ..Default::default()
    }
}

/// 700 từ ASCII hợp lệ, khác nhau (phụ âm + nguyên âm + phụ âm cuối).
fn distinct_words() -> Vec<String> {
    let c1 = ['b', 'c', 'd', 'g', 'h', 'k', 'l', 'm', 'n', 'p'];
    let v = ['a', 'e', 'i', 'o', 'u'];
    let c2 = [
        "n", "m", "t", "p", "c", "ng", "nh", "ch", "s", "x", "l", "r", "d", "k",
    ];
    (0..700)
        .map(|i| format!("{}{}{}", c1[i % 10], v[(i / 10) % 5], c2[(i / 50) % 14]))
        .collect()
}

/// Phiên dài: 3 từ "thói quen" gõ 100/60/30 lần xen giữa 700 từ dùng một lần ⇒ hồ sơ phiên xáo trộn.
fn churned_engine() -> Engine {
    let mut e = Engine::new(learn_opts());
    let words = distinct_words();
    for (i, w) in words.iter().enumerate() {
        e.style_note_word(w);
        if i % 7 == 0 {
            e.style_note_word("meeting");
        }
        if i % 12 == 0 {
            e.style_note_word("report");
        }
        if i % 24 == 0 {
            e.style_note_word("deadline");
        }
    }
    e
}

fn count_of(e: &Engine, w: &str) -> Option<u32> {
    e.options()
        .style_words
        .iter()
        .find(|(x, _)| x == w)
        .map(|(_, c)| *c)
}

#[test]
fn rsi6_ho_so_phien_bi_xao_mat_tan_suat_truoc_khi_drain() {
    let e = churned_engine();
    let ws = &e.options().style_words;
    assert!(
        ws.len() > STYLE_WORD_CAP,
        "hồ sơ phiên vượt trần lưu (trần phiên 500): {}",
        ws.len()
    );
    // Bằng chứng lỗi gốc: thói quen 100 lần mà count trong phiên đã bị chia đôi nhiều lần.
    let meeting = count_of(&e, "meeting").unwrap_or(0);
    assert!(
        meeting < 100,
        "count phiên của `meeting` phải đã mất tần suất (thấy {meeting})"
    );
}

#[test]
fn rsi6_drain_dung_lai_ho_so_bang_count_that_va_dung_luat_hop_nhat() {
    let mut e = churned_engine();
    // Host drain hết pending (tray/macOS/Linux) — đường chậm.
    for _ in 0..16 {
        if e.style_drain_json() == "{}" {
            break;
        }
    }
    let ws = e.options().style_words.clone();
    assert!(
        ws.len() <= STYLE_WORD_CAP,
        "sau hợp nhất ≤ trần lưu: {}",
        ws.len()
    );
    assert_eq!(
        count_of(&e, "meeting"),
        Some(100),
        "count thật của thói quen được khôi phục"
    );
    assert_eq!(count_of(&e, "report"), Some(59));
    assert_eq!(count_of(&e, "deadline"), Some(30));
    assert!(
        ws.iter().filter(|(_, c)| *c <= 1).count() <= STYLE_ONEOFF_KEEP,
        "mục dùng một lần bị tỉa còn ≤ {STYLE_ONEOFF_KEEP}"
    );
    assert_eq!(
        ws[0].0, "meeting",
        "count-desc: thói quen mạnh nhất đứng đầu"
    );
    // Idempotent: hợp nhất lại chính hồ sơ này không đổi gì (G22 — cùng luật với config).
    let again: Vec<(String, u32)> = consolidate(ws.iter().map(|(w, c)| (w.clone(), *c, 0)))
        .into_iter()
        .map(|(w, c, _)| (w, c))
        .collect();
    assert_eq!(again, ws);
}

#[test]
fn rsi6_drain_lan_sau_cong_tren_goc_da_hop_nhat_khong_dem_doi() {
    let mut e = churned_engine();
    while e.style_drain_json() != "{}" {}
    for _ in 0..5 {
        e.style_note_word("meeting");
    }
    while e.style_drain_json() != "{}" {}
    assert_eq!(
        count_of(&e, "meeting"),
        Some(105),
        "gốc 100 (lần drain trước) + 5 mới — không cộng lại phần đã hợp nhất"
    );
}

#[test]
fn rsi6_tat_tu_hoc_thi_drain_khong_dung_ho_so() {
    let base = vec![("meeting".to_string(), 3u32)];
    let mut e = Engine::new(EngineOptions {
        style_learning_enabled: false,
        style_words: base.clone(),
        ..learn_opts()
    });
    e.style_note_word("report");
    assert_eq!(e.style_drain_json(), "{}");
    assert_eq!(e.options().style_words, base);
}
