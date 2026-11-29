// SPDX-License-Identifier: GPL-3.0-or-later
//! RSI-5 Part 2b — vòng lưu bảng phạt từ chối qua ĐÚNG đường thật: engine → `style_drain_json`
//! (`rejections` + `rejections_full`) → `StyleRejectionsDrain::apply` (luật chung tray / macOS / Linux,
//! G22) → `Config.style_profile.rejections` → `options_from_config` → engine mới.
//! Gate chính: tha thứ / bán rã phải XUỐNG ĐƯỢC đĩa (gộp max cũ không bao giờ hạ được điểm).

use textvn_config::{Config, StyleRejectionsDrain};
use textvn_core::keymap::{vk, KeyEvent};
use textvn_core::{Engine, EngineOptions};
use textvn_session::engine_opts::options_from_config;

fn learning() -> EngineOptions {
    EngineOptions {
        enabled: false,
        suggest_vn_complete: true,
        style_learning_enabled: true,
        ..Default::default()
    }
}

fn key(c: char) -> KeyEvent {
    match c {
        ' ' => KeyEvent {
            vk: vk::SPACE,
            ch: ' ' as u32,
            key_down: true,
            ..Default::default()
        },
        '\t' => KeyEvent {
            vk: vk::TAB,
            ch: '\t' as u32,
            key_down: true,
            ..Default::default()
        },
        '\u{8}' => KeyEvent {
            vk: vk::BACK,
            key_down: true,
            ..Default::default()
        },
        _ => KeyEvent::char_down(c),
    }
}

fn typ(e: &mut Engine, s: &str) {
    for c in s.chars() {
        let _ = e.key(&key(c));
    }
}

/// Mọi drain cho tới `{}` gộp vào hồ sơ như tray (một luật — `StyleRejectionsDrain`).
fn persist(e: &mut Engine, cfg: &mut Config) {
    for _ in 0..64 {
        let json = e.style_drain_json();
        if json == "{}" {
            break;
        }
        if let Some((w, c)) = textvn_config::parse_style_drain(&json) {
            cfg.style_profile.merge_deltas(&w, &c);
        }
        StyleRejectionsDrain::parse(&json).apply(&mut cfg.style_profile);
    }
}

fn penalty(cfg: &Config, ctx: &str, cand: &str) -> Option<u16> {
    cfg.style_profile
        .rejections
        .iter()
        .find(|r| r.context == ctx && r.candidate == cand)
        .map(|r| r.penalty)
}

#[test]
fn rsi5_tu_choi_luu_xuong_dia_nap_lai_va_ban_ra_ha_diem_tren_dia() {
    // 1. Ghost "rele" → Tab nhận → Backspace ngay = từ chối tường minh.
    let mut probe = Engine::new(learning());
    typ(&mut probe, "rele");
    let ghost = probe.peek_completion().expect("cần chữ mờ cho 'rele'");
    let cand = format!("rele{ghost}").to_lowercase();
    let mut e = Engine::new(learning());
    typ(&mut e, "rele\t\u{8}");
    let drain = e.style_peek_json();
    assert!(drain.contains("\"rejections_full\":true"), "{drain}");

    // 2. Lưu như tray ⇒ đĩa có cặp đó; lượt drain kế tiếp không lặp lại (đã sạch).
    let mut cfg = Config::default();
    persist(&mut e, &mut cfg);
    let p0 = penalty(&cfg, "rele", &cand).expect("cặp bị từ chối phải xuống đĩa");
    assert!(
        !e.style_peek_json().contains("rejections_full"),
        "đã lưu ⇒ sạch"
    );

    // 3. Khởi động lại qua đúng ánh xạ adapter ⇒ ứng viên vẫn bị ẩn.
    let restored = options_from_config(cfg.clone()).style_rejections;
    assert!(restored.iter().any(|(c, w, _)| c == "rele" && w == &cand));
    let mut e2 = Engine::new(EngineOptions {
        style_rejections: restored,
        ..learning()
    });
    typ(&mut e2, "rele");
    let again = e2
        .peek_completion()
        .map(|g| format!("rele{g}").to_lowercase());
    assert_ne!(
        again.as_deref(),
        Some(cand.as_str()),
        "ẩn sau khởi động lại"
    );

    // 4. Bán rã trong engine (ranh giới từ) ⇒ drain ảnh đầy đủ ⇒ điểm TRÊN ĐĨA giảm (hoặc mất hẳn).
    typ(&mut e2, " ");
    for _ in 0..400 {
        typ(&mut e2, "ok ");
    }
    persist(&mut e2, &mut cfg);
    let p1 = penalty(&cfg, "rele", &cand);
    assert!(
        p1.is_none_or(|p| p < p0),
        "bán rã phải xuống đĩa: trước {p0}, sau {p1:?} (gộp max sẽ giữ nguyên {p0})"
    );
}

/// Drain cũ (không cờ `rejections_full`) vẫn gộp max như Part 2a; ảnh đầy đủ RỖNG xoá hết phạt.
#[test]
fn rsi5_drain_day_du_thay_danh_sach_drain_cu_gop_max() {
    let mut cfg = Config::default();
    let old = r#"{"words":[],"corrections":[],"rejections":[{"context":"rele","candidate":"release","penalty":6}]}"#;
    StyleRejectionsDrain::parse(old).apply(&mut cfg.style_profile);
    let lower = r#"{"words":[],"corrections":[],"rejections":[{"context":"rele","candidate":"release","penalty":2}]}"#;
    StyleRejectionsDrain::parse(lower).apply(&mut cfg.style_profile);
    assert_eq!(
        penalty(&cfg, "rele", "release"),
        Some(6),
        "drain cũ: gộp max"
    );
    let full = r#"{"words":[],"corrections":[],"rejections":[{"context":"rele","candidate":"release","penalty":2}],"rejections_full":true}"#;
    let d = StyleRejectionsDrain::parse(full);
    assert!(d.full && d.has_change());
    d.apply(&mut cfg.style_profile);
    assert_eq!(
        penalty(&cfg, "rele", "release"),
        Some(2),
        "ảnh đầy đủ: thay"
    );
    let empty = r#"{"words":[],"corrections":[],"rejections":[],"rejections_full":true}"#;
    let d = StyleRejectionsDrain::parse(empty);
    assert!(d.has_change(), "ảnh rỗng vẫn là thay đổi (xoá hết)");
    d.apply(&mut cfg.style_profile);
    assert!(cfg.style_profile.rejections.is_empty());
    assert!(!StyleRejectionsDrain::parse("{}").has_change());
}
