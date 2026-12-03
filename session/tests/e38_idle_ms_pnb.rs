// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB lô 2 — E38 (bảng Trợ lý hiện khi dừng gõ, R2-154/155): ở mức `Session`, phím chữ / xoá hẹn
//! `TimerStart { TIMER_IDLE, ms: assist.display.idle_ms }` đúng giá trị cấu hình (dương + biên: 1 ms,
//! `u32::MAX`, thiếu ⇒ mặc định 1000); phím không phải gõ chữ (Enter/Esc/mũi tên) và ô mật khẩu không hẹn (âm).
//! Luật phím ở mức hàm thuần đã có trong `assist.rs::r2_154_*`; tệp này khoá đường đi tới lệnh adapter.

use textvn_session::assist::TIMER_IDLE;
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

fn session(idle_ms: Option<&str>) -> Session {
    let display = idle_ms.map_or(String::new(), |v| {
        format!(r#","display":{{"idle_ms":{v}}}"#)
    });
    let json = format!(
        r#"{{"config_version":1,"auto_capitalize":false,"assist":{{"mode":"highlight"{display}}}}}"#
    );
    let cfg = textvn_config::parse_config(&json).unwrap();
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

fn key(s: &mut Session, vk: u32, ch: char) -> Vec<SessionCommand> {
    let mut v = s
        .event(SessionEvent::KeyDown {
            vk,
            ch: ch as u32,
            mods: 0,
            now_ms: 1,
        })
        .into_vec();
    v.extend(
        s.event(SessionEvent::KeyUp {
            vk,
            mods: 0,
            now_ms: 2,
        })
        .into_vec(),
    );
    v
}

fn idle_starts(cmds: &[SessionCommand]) -> Vec<u32> {
    cmds.iter()
        .filter_map(|c| match c {
            SessionCommand::TimerStart { id, ms } if *id == TIMER_IDLE => Some(*ms),
            _ => None,
        })
        .collect()
}

#[test]
fn e38_duong_va_bien_idle_ms_toi_timer_dung_gia_tri() {
    for (cfg, want) in [
        (None, 1_000u32),                         // thiếu ⇒ mặc định (E106)
        (Some("700"), 700),                       // dương
        (Some("1"), 1),                           // biên dưới khác 0
        (Some(&*u32::MAX.to_string()), u32::MAX), // biên trên
    ] {
        let mut s = session(cfg);
        let c = key(&mut s, 'A' as u32, 'a');
        assert_eq!(idle_starts(&c), vec![want], "idle_ms={cfg:?}");
        // Backspace cũng hẹn lại (R2-154: xoá là gõ).
        let b = key(&mut s, 0x08, '\u{0}');
        assert_eq!(idle_starts(&b), vec![want], "Backspace, idle_ms={cfg:?}");
    }
}

#[test]
fn e38_am_phim_khong_go_chu_va_o_mat_khau_khong_hen_timer() {
    let mut s = session(Some("700"));
    for (vk, name) in [(0x0D, "Enter"), (0x1B, "Esc"), (0x25, "Left")] {
        let c = key(&mut s, vk, '\u{0}');
        assert!(
            idle_starts(&c).is_empty(),
            "{name} không được hẹn timer dừng gõ: {c:?}"
        );
    }
    // Ô mật khẩu: không hẹn timer (S2 — không kiểm chữ trong ô mật khẩu).
    let mut s = session(Some("700"));
    s.host_mut().unwrap().set_field(true, 0, 0, -1, "");
    let c = key(&mut s, 'A' as u32, 'a');
    assert!(idle_starts(&c).is_empty(), "ô mật khẩu: {c:?}");
}
