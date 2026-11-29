// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-10 (P0-6 §6 bước 4): bộ so shadow MỘT nguồn `textvn_session::shadow` — trường chữ mờ (mục 2).

use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::shadow::{self, EngineShadow, Legacy, ShadowPolicy, F_GHOST};
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

/// Preedit sau lệnh của "mã cũ" (session song song).
fn track(pre: &mut String, cmds: &[SessionCommand]) {
    for c in cmds {
        match c {
            SessionCommand::SetPreedit { text, .. } => pre.clone_from(text),
            SessionCommand::Commit { .. } | SessionCommand::RetractPreedit => pre.clear(),
            _ => {}
        }
    }
}

const CFG: &str = r#"{"config_version":1,"auto_capitalize":false,"suggest":{"enabled":true}}"#;

/// Mã cũ báo đúng chữ mờ (peek của engine song song + cổng, kể cả cổng Trợ lý bị bỏ) ⇒ không lệch
/// `ghost`; báo sai ⇒ lệch `ghost`; không báo ⇒ không so.
#[test]
fn sf10_shadow_compares_ghost_only_when_both_redraw() {
    let mut sh = EngineShadow::new(ShadowPolicy::Tsf, Some(CFG));
    let mut legacy = Session::with_engine(
        Caps::none(),
        ComposePolicy::TSF,
        options_from_config(textvn_config::parse_config(CFG).unwrap()),
    );
    let mut now = 10;
    let mut pre = String::new();
    for ch in "rele".chars() {
        now += 30;
        let vk = ch.to_ascii_uppercase() as u32;
        let c = legacy.event(SessionEvent::KeyDown {
            vk,
            ch: ch as u32,
            mods: 0,
            now_ms: now,
        });
        track(&mut pre, c.as_slice());
        let peek = legacy.host().unwrap().engine().peek_completion();
        sh.set_now_ms(now);
        sh.begin(true);
        // Cổng Trợ lý của mã cũ không tính (Trợ lý chưa vào session).
        sh.legacy_ghost(peek.as_deref(), textvn_session::ghost::gate::ASSIST_VISIBLE);
        let r = sh.key_down(
            vk,
            ch as u32,
            0,
            &Legacy {
                eaten: true,
                preedit: &pre,
                vi_on_after: true,
            },
        );
        assert_eq!(
            r,
            Some(0),
            "phím {ch}: {}",
            shadow::field_names(r.unwrap_or(0))
        );
    }
    // Mã cũ vẽ chữ mờ KHÁC ⇒ lệch `ghost`.
    let c = legacy.event(SessionEvent::KeyDown {
        vk: 0x41,
        ch: 'a' as u32,
        mods: 0,
        now_ms: now + 30,
    });
    track(&mut pre, c.as_slice());
    sh.set_now_ms(now + 30);
    sh.begin(true);
    sh.legacy_ghost(Some("xyz"), 0);
    let r = sh.key_down(
        0x41,
        'a' as u32,
        0,
        &Legacy {
            eaten: true,
            preedit: &pre,
            vi_on_after: true,
        },
    );
    assert!(r.unwrap() & F_GHOST != 0);
    assert_eq!(shadow::field_names(F_GHOST), "ghost");
}
