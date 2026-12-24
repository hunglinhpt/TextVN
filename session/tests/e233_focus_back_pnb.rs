// SPDX-License-Identifier: GPL-3.0-or-later
//! E233 — ô chat gửi tin xong bỏ rồi trả con trỏ: chữ đầu tin sau vẫn viết hoa (Linux, macOS, Wayland).

use textvn_core::keymap::vk;
use textvn_session::compose::ComposePolicy;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

fn session() -> Session {
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":true,"assist":{"mode":"off"},"suggest":{"enabled":false}}"#,
    )
    .expect("config hợp lệ");
    Session::with_config(Caps::none(), ComposePolicy::LINUX, cfg)
}

fn feed(s: &mut Session, ev: SessionEvent<'_>, out: &mut String) -> bool {
    let cmds = s.event(ev).into_vec();
    for c in &cmds {
        if let SessionCommand::Commit { text } = c {
            out.push_str(text);
        }
    }
    cmds.iter().any(|c| matches!(c, SessionCommand::EatKey))
}

fn text(s: &mut Session, keys: &str, now: &mut u64) -> String {
    let mut out = String::new();
    for c in keys.chars() {
        *now += 30;
        let (vk_, ch) = if c == '\n' {
            (vk::RETURN, '\r')
        } else {
            (c.to_ascii_uppercase() as u32, c)
        };
        let ev = SessionEvent::KeyDown {
            vk: vk_,
            ch: ch as u32,
            mods: 0,
            now_ms: *now,
        };
        if !feed(s, ev, &mut out) {
            out.push(c);
        }
    }
    out
}

fn focus(s: &mut Session, now_ms: u64, secure: bool, terminal: bool) {
    let mut none = String::new();
    let ev = SessionEvent::FocusIn {
        app_id: "chrome",
        field_role: 0,
        secure,
        terminal,
        now_ms,
    };
    feed(s, ev, &mut none);
    assert_eq!(none, "", "nhận con trỏ không được chèn chữ");
}

/// Gõ `first`, rời ô, quay lại sau `gap` ms rồi gõ "ddi ".
fn after_focus_back(first: &str, gap: u64) -> String {
    let (mut s, mut now) = (session(), 10_000);
    focus(&mut s, now, false, false);
    text(&mut s, first, &mut now);
    feed(&mut s, SessionEvent::FocusOut, &mut String::new());
    now += gap;
    focus(&mut s, now, false, false);
    text(&mut s, "ddi ", &mut now)
}

#[test]
fn e233_con_tro_ve_ngay_sau_enter() {
    assert_eq!(after_focus_back("chaof\n", 30), "Đi ");
    // N: không phải Enter, hoặc có phím khác sau Enter.
    assert_eq!(after_focus_back("chaof ", 30), "đi ");
    assert_eq!(after_focus_back("chaof\nb ", 30), "đi ");
    // B: đúng hạn 250 ms thì hết hiệu lực.
    assert_eq!(after_focus_back("chaof\n", 249), "Đi ");
    assert_eq!(after_focus_back("chaof\n", 250), "đi ");
}

#[test]
fn e233_di_qua_o_tam_cua_ibus() {
    // ibus-daemon chuyển engine qua một ô tạm khi ứng dụng bỏ con trỏ: hai lượt rời/vào.
    let (mut s, mut now) = (session(), 10_000);
    focus(&mut s, now, false, false);
    text(&mut s, "chaof\n", &mut now);
    for _ in 0..2 {
        feed(&mut s, SessionEvent::FocusOut, &mut String::new());
        now += 20;
        focus(&mut s, now, false, false);
    }
    assert_eq!(text(&mut s, "ddi ", &mut now), "Đi ");
}

#[test]
fn e233_khong_ap_dung() {
    let run = |now_known: bool, secure: bool, terminal: bool, caret: bool| {
        let (mut s, mut now) = (session(), 10_000);
        focus(&mut s, now, false, false);
        text(&mut s, "chaof\n", &mut now);
        if caret {
            feed(&mut s, SessionEvent::CaretMoved, &mut String::new());
        }
        feed(&mut s, SessionEvent::FocusOut, &mut String::new());
        now += 30;
        focus(&mut s, if now_known { now } else { 0 }, secure, terminal);
        text(&mut s, "ddi ", &mut now)
    };
    assert_eq!(run(true, false, false, false), "Đi ", "đối chứng");
    assert_eq!(run(false, false, false, false), "đi ", "không biết giờ");
    assert_eq!(run(true, false, false, true), "đi ", "con trỏ đã bị dời");
    for (secure, terminal) in [(true, false), (false, true)] {
        assert_ne!(run(true, secure, terminal, false), "Đi ");
    }
}

#[test]
fn e233_session_moi_nhan_lai_moc_enter() {
    // Wayland dựng session mới ở mỗi lần nhận con trỏ.
    let run = |keep: bool| {
        let (mut old, mut now) = (session(), 10_000);
        focus(&mut old, now, false, false);
        text(&mut old, "chaof\n", &mut now);
        feed(&mut old, SessionEvent::FocusOut, &mut String::new());
        let mut s = session();
        if keep {
            s.restore_enter_mark(old.enter_mark());
        }
        now += 30;
        focus(&mut s, now, false, false);
        text(&mut s, "ddi ", &mut now)
    };
    assert_eq!(run(true), "Đi ");
    assert_eq!(run(false), "đi ");
}
