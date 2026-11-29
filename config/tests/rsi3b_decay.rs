// SPDX-License-Identifier: GPL-3.0-or-later
//! RSI-3b (P0-8 §6 M2; chủ repo 2026-11-29: bán rã theo CHU KỲ HỌC, không lưu ngày giờ) — hồ sơ từ cá
//! nhân phai theo LƯỢNG GÕ: từ không dùng lại trong `STYLE_IDLE_HALF_LIFE` lần-từ học được thì count chia đôi.

use textvn_config::{parse_config, StyleProfileSettings, StyleWord, STYLE_IDLE_HALF_LIFE};

fn profile(words: &[(&str, u32)]) -> StyleProfileSettings {
    StyleProfileSettings {
        words: words
            .iter()
            .map(|(w, c)| StyleWord {
                word: (*w).to_string(),
                count: *c,
                idle: 0,
            })
            .collect(),
        ..Default::default()
    }
}

fn count(p: &StyleProfileSettings, w: &str) -> u32 {
    p.words.iter().find(|e| e.word == w).map_or(0, |e| e.count)
}

fn with_idle(p: &mut StyleProfileSettings, w: &str, idle: u32) {
    p.words.iter_mut().find(|e| e.word == w).unwrap().idle = idle;
}

/// Drain thực tế nhỏ (vài chục lần-từ) — không đụng ngưỡng "giảm nửa toàn hồ sơ" (count ≥ 256).
#[test]
fn rsi3b_dung_lai_reset_idle_khong_dung_thi_chia_doi_sau_moi_chu_ky() {
    let mut p = profile(&[("docker", 40), ("deploy", 40)]);
    p.merge_deltas(&[("deploy".to_string(), 3)], &[]);
    let docker = p.words.iter().find(|e| e.word == "docker").unwrap();
    assert_eq!(
        (docker.count, docker.idle),
        (40, 3),
        "không dùng ⇒ idle cộng lượng học"
    );
    let deploy = p.words.iter().find(|e| e.word == "deploy").unwrap();
    assert_eq!((deploy.count, deploy.idle), (43, 0), "dùng lại ⇒ idle về 0");
    // Sát ngưỡng: thêm đúng phần còn thiếu ⇒ chia đôi đúng MỘT lần, idle quay vòng.
    with_idle(&mut p, "docker", STYLE_IDLE_HALF_LIFE - 5);
    p.merge_deltas(&[("deploy".to_string(), 4)], &[]);
    assert_eq!(count(&p, "docker"), 40, "chưa đủ chu kỳ");
    p.merge_deltas(&[("deploy".to_string(), 1)], &[]);
    assert_eq!(
        count(&p, "docker"),
        20,
        "đủ một chu kỳ không dùng ⇒ chia đôi"
    );
    assert_eq!(p.words.iter().find(|e| e.word == "docker").unwrap().idle, 0);
    // Nhiều chu kỳ một lúc (máy lâu mới drain) ⇒ chia đôi mỗi chu kỳ, tối thiểu 1.
    with_idle(&mut p, "docker", 3 * STYLE_IDLE_HALF_LIFE - 1);
    p.merge_deltas(&[("deploy".to_string(), 1)], &[]);
    assert_eq!(
        count(&p, "docker"),
        2,
        "ba chu kỳ ⇒ 20 / 8 (làm tròn xuống)"
    );
    with_idle(&mut p, "docker", 10 * STYLE_IDLE_HALF_LIFE);
    p.merge_deltas(&[("deploy".to_string(), 1)], &[]);
    assert_eq!(
        count(&p, "docker"),
        1,
        "bán rã không xoá mục (trần/one-off dọn)"
    );
}

/// Đổi chủ đề: từ cũ dùng nhiều nhưng bỏ hẳn ⇒ sau vài chu kỳ nhường hạng cho từ mới hay dùng.
#[test]
fn rsi3b_doi_chu_de_tu_moi_vuot_tu_cu_bo_hang() {
    let mut p = profile(&[("kubernetes", 120), ("terraform", 30)]);
    with_idle(&mut p, "kubernetes", 2 * STYLE_IDLE_HALF_LIFE - 2);
    p.merge_deltas(&[("terraform".to_string(), 2)], &[]);
    p.sanitize();
    assert_eq!(count(&p, "kubernetes"), 30, "hai chu kỳ ⇒ 120 / 4");
    let rank = |w: &str| p.words.iter().position(|e| e.word == w).unwrap();
    assert!(
        rank("terraform") < rank("kubernetes"),
        "từ đang dùng (32) vượt từ đã bỏ (30): {:?}",
        p.words
    );
}

/// Không gõ thì không phai (đo bằng lượng gõ, không bằng đồng hồ); `idle` đi qua tệp cấu hình.
#[test]
fn rsi3b_idle_qua_tep_cau_hinh_va_tep_cu_khong_co_idle() {
    let old = r#"{"config_version":1,"style_profile":{"words":[{"word":"docker","count":7}]}}"#;
    let cfg = parse_config(old).expect("tệp cũ không có idle vẫn đọc được");
    assert_eq!(cfg.style_profile.words[0].idle, 0);
    let mut p = cfg.style_profile;
    p.merge_deltas(&[("deploy".to_string(), 123)], &[]);
    let json = serde_json::to_string(&p).unwrap();
    assert!(json.contains("\"idle\":123"), "{json}");
    assert!(
        json.contains("{\"word\":\"deploy\",\"count\":123}"),
        "idle = 0 không ghi (tệp gọn): {json}"
    );
    let back: StyleProfileSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(back.words, p.words);
    // Drain rỗng/không có từ hợp lệ ⇒ không tăng idle.
    let mut q = back.clone();
    q.merge_deltas(&[("x".to_string(), 0)], &[]);
    assert_eq!(q.words, back.words);
}

/// Trùng khoá khi sanitize: cộng count, `idle` theo lần dùng GẦN nhất.
#[test]
fn rsi3b_sanitize_gop_trung_lay_idle_nho_nhat() {
    let mut p = StyleProfileSettings {
        words: vec![
            StyleWord {
                word: "Docker".into(),
                count: 3,
                idle: 900,
            },
            StyleWord {
                word: "docker".into(),
                count: 2,
                idle: 10,
            },
        ],
        ..Default::default()
    };
    p.sanitize();
    assert_eq!(p.words.len(), 1);
    assert_eq!((p.words[0].count, p.words[0].idle), (5, 10));
}
