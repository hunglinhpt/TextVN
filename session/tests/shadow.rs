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

/// SF-11 (2b-5): bóng so kết quả kiểm câu lúc dừng gõ — mã cũ báo (loại, span); khớp ⇒ 0, lệch ⇒
/// `F_ASSIST`, session còn từ đang soạn ⇒ không so.
#[test]
fn sf11_shadow_compares_idle_assist_issues() {
    use textvn_session::shadow::F_ASSIST;
    let cfg = r#"{"config_version":1,"auto_capitalize":false}"#;
    let mut sh = EngineShadow::new(ShadowPolicy::Tsf, Some(cfg));
    let mut legacy = Session::with_engine(
        Caps::none(),
        ComposePolicy::TSF,
        options_from_config(textvn_config::parse_config(cfg).unwrap()),
    );
    let mut pre = String::new();
    let mut now = 10;
    let mut feed = |sh: &mut EngineShadow, legacy: &mut Session, text: &str| {
        for ch in text.chars() {
            now += 30;
            let vk = if ch == ' ' {
                0x20
            } else {
                ch.to_ascii_uppercase() as u32
            };
            let c = legacy.event(SessionEvent::KeyDown {
                vk,
                ch: ch as u32,
                mods: 0,
                now_ms: now,
            });
            track(&mut pre, c.as_slice());
            sh.set_now_ms(now);
            sh.begin(true);
            for cmd in c.as_slice() {
                match cmd {
                    SessionCommand::Commit { text } => sh.legacy_sent(0, text),
                    SessionCommand::DeleteBefore { chars } => sh.legacy_sent(u32::from(*chars), ""),
                    _ => {}
                }
            }
            let _ = sh.key_down(
                vk,
                ch as u32,
                0,
                &Legacy {
                    eaten: c.decision().unwrap_or(false),
                    preedit: &pre,
                    vi_on_after: true,
                },
            );
        }
    };
    // Đang soạn "hojc" ⇒ không so.
    feed(&mut sh, &mut legacy, "tooi tooi ddi hojc");
    assert_eq!(sh.assist_idle(&[]), None);
    // Đã chốt (dấu cách) ⇒ so: danh sách của "mã cũ" (cùng pipeline) khớp.
    feed(&mut sh, &mut legacy, " ");
    let theirs = legacy
        .host()
        .unwrap()
        .idle_check_issues()
        .expect("mã cũ kiểm được");
    assert!(!theirs.is_empty(), "câu có lỗi lặp từ");
    assert_eq!((sh.mismatches, sh.resyncs), (0, 0), "{sh:?}");
    assert_eq!(sh.assist_idle(&theirs), Some(0));
    // Mã cũ báo khác (thiếu một lỗi) ⇒ lệch `assist`.
    let before = sh.mismatches;
    assert_eq!(sh.assist_idle(&theirs[1..]), Some(F_ASSIST));
    assert_eq!(sh.mismatches, before + 1);
    assert_eq!(shadow::field_names(F_ASSIST), "assist");
}
