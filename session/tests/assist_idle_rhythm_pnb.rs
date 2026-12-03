// SPDX-License-Identifier: GPL-3.0-or-later
//! ASSIST-IDLE-2 (chủ repo 2026-12-03): "người gõ nhanh có thể ở mức nửa giây". Thời gian dừng gõ trước khi Trợ lý
//! hiện gợi ý = 4 × khoảng cách phím điển hình của CHÍNH người dùng, kẹp trong 0,5 s … 1 s (mặc định 1 s — chủ repo:
//! 1 s không làm phiền, ≥ 2 s quá xa). Một nguồn trong session cho 3 OS (lệnh `TimerStart`). Chỉ đo thời gian (G8).

use textvn_session::assist::{
    adaptive_idle_ms, TypingRhythm, IDLE_MS_FAST, RHYTHM_MIN_SAMPLES, TIMER_IDLE,
};
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

fn session() -> Session {
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight"}}"#,
    )
    .unwrap();
    let mut s = Session::with_engine(
        Caps::none(),
        ComposePolicy::TSF,
        options_from_config(cfg.clone()),
    );
    s.host_mut()
        .unwrap()
        .set_assist_settings(cfg.assist.clone());
    s
}

/// Gõ `n` phím chữ cách nhau `gap_ms`; trả `ms` của `TimerStart` dừng gõ sau phím cuối.
fn type_with_gap(s: &mut Session, start: &mut u64, n: usize, gap_ms: u64) -> u32 {
    let mut last = 0;
    for i in 0..n {
        *start += gap_ms;
        let c = (b'a' + (i % 26) as u8) as char;
        let cmds = s
            .event(SessionEvent::KeyDown {
                vk: c.to_ascii_uppercase() as u32,
                ch: c as u32,
                mods: 0,
                now_ms: *start,
            })
            .into_vec();
        for cmd in cmds {
            if let SessionCommand::TimerStart { id, ms } = cmd {
                if id == TIMER_IDLE {
                    last = ms;
                }
            }
        }
        let _ = s.event(SessionEvent::KeyUp {
            vk: c.to_ascii_uppercase() as u32,
            mods: 0,
            now_ms: *start + 1,
        });
    }
    last
}

#[test]
fn assist_idle2_duong_go_nhanh_doi_nua_giay() {
    // Dương: 10 phím/giây (100 ms) ⇒ 4 × 100 = 400 → kẹp lên 0,5 s.
    let mut s = session();
    let mut t = 10_000;
    assert_eq!(type_with_gap(&mut s, &mut t, 20, 100), IDLE_MS_FAST);
    // Dương: 150 ms/phím ⇒ 600 ms (giữa 0,5 và 1 s).
    let mut s = session();
    let mut t = 10_000;
    assert_eq!(type_with_gap(&mut s, &mut t, 20, 150), 600);
}

#[test]
fn assist_idle2_am_go_cham_hoac_chua_du_mau_giu_1_giay() {
    // Âm: gõ chậm 300 ms/phím ⇒ 1 200 → kẹp xuống mức cấu hình 1 s (không bao giờ quá 1 s).
    let mut s = session();
    let mut t = 10_000;
    assert_eq!(type_with_gap(&mut s, &mut t, 20, 300), 1_000);
    // Âm: mới gõ vài phím (chưa đủ mẫu) ⇒ 1 s dù gõ nhanh.
    let mut s = session();
    let mut t = 10_000;
    assert_eq!(
        type_with_gap(&mut s, &mut t, RHYTHM_MIN_SAMPLES, 100),
        1_000,
        "{RHYTHM_MIN_SAMPLES} phím = {} khoảng cách < đủ mẫu",
        RHYTHM_MIN_SAMPLES - 1
    );
    // Âm: khoảng nghỉ suy nghĩ (2 s) không kéo nhịp chậm lại — vẫn nửa giây.
    let mut s = session();
    let mut t = 10_000;
    type_with_gap(&mut s, &mut t, 12, 100);
    t += 2_000;
    assert_eq!(type_with_gap(&mut s, &mut t, 4, 100), IDLE_MS_FAST);
}

#[test]
fn assist_idle2_bien_nguong_va_dong_ho() {
    // Biên công thức thuần: 125 ms ⇒ đúng 500; 250 ⇒ đúng 1 000; 249 ⇒ 996; 124 ⇒ kẹp 500.
    assert_eq!(adaptive_idle_ms(1_000, Some(125)), 500);
    assert_eq!(adaptive_idle_ms(1_000, Some(250)), 1_000);
    assert_eq!(adaptive_idle_ms(1_000, Some(249)), 996);
    assert_eq!(adaptive_idle_ms(1_000, Some(124)), 500);
    // Mức cấu hình là trần; cấu hình ≤ 0,5 s ⇒ giữ nguyên (không bao giờ dài hơn cấu hình).
    assert_eq!(adaptive_idle_ms(700, Some(300)), 700);
    assert_eq!(adaptive_idle_ms(300, Some(100)), 300);
    assert_eq!(adaptive_idle_ms(1_000, None), 1_000);
    assert_eq!(adaptive_idle_ms(1_000, Some(u32::MAX)), 1_000, "không tràn");
    // Đồng hồ lùi / trùng mốc không thành khoảng cách (E133 — không làm nhịp sai).
    let mut r = TypingRhythm::default();
    r.note(5_000);
    r.note(4_000);
    r.note(4_000);
    assert_eq!(r.median_gap(), None);
    // Đúng RHYTHM_MIN_SAMPLES khoảng cách ⇒ có nhịp; ít hơn 1 ⇒ chưa.
    let mut r = TypingRhythm::default();
    for i in 0..RHYTHM_MIN_SAMPLES as u64 {
        r.note(1_000 + i * 120);
    }
    assert_eq!(
        r.median_gap(),
        None,
        "{} khoảng cách",
        RHYTHM_MIN_SAMPLES - 1
    );
    r.note(1_000 + RHYTHM_MIN_SAMPLES as u64 * 120);
    assert_eq!(r.median_gap(), Some(120));
}
