// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-SO · session TỰ sở hữu engine (P0-6 §2): KeyDown/KeyUp/Reset/FocusOut chạy engine + compose +
//! cổng adapter ngay trong session. Bằng chứng toàn corpus: `cargo xtask trace-diff` (136 vết TSF +
//! 58 vết Linux sinh bằng `replay`, nay chạy CHÍNH session, khớp từng byte).

use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::pipeline::MOD_INJECTED;
use textvn_session::{Caps, Commands, ResetKind, Session, SessionCommand, SessionEvent};

fn session(policy: ComposePolicy) -> Session {
    let cfg = textvn_config::parse_config(r#"{"config_version":1,"auto_capitalize":false}"#)
        .expect("config hợp lệ");
    Session::with_engine(Caps::none(), policy, options_from_config(cfg))
}

fn down(s: &mut Session, vk: u32, ch: char, mods: u32) -> Commands {
    s.event(SessionEvent::KeyDown {
        vk,
        ch: ch as u32,
        mods,
        now_ms: 1,
    })
}

fn up(s: &mut Session, vk: u32, mods: u32) -> Commands {
    s.event(SessionEvent::KeyUp {
        vk,
        mods,
        now_ms: 2,
    })
}

/// Gõ chuỗi (down + up mỗi phím), trả các lệnh theo thứ tự.
fn type_str(s: &mut Session, text: &str) -> Vec<SessionCommand> {
    let mut all = Vec::new();
    for c in text.chars() {
        let vk = if c == ' ' {
            0x20
        } else {
            c.to_ascii_uppercase() as u32
        };
        all.extend(down(s, vk, c, 0).into_vec());
        all.extend(up(s, vk, 0).into_vec());
    }
    all
}

fn commits(cmds: &[SessionCommand]) -> Vec<String> {
    cmds.iter()
        .filter_map(|c| match c {
            SessionCommand::Commit { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn tsf_types_word_and_commits_with_boundary() {
    let mut s = session(ComposePolicy::TSF);
    let cmds = type_str(&mut s, "vieetj ");
    assert_eq!(commits(&cmds), vec!["việt ".to_string()], "{cmds:?}");
    assert!(
        matches!(cmds.last(), Some(SessionCommand::EatKey))
            || cmds.iter().any(|c| matches!(c, SessionCommand::EatKey))
    );
    assert!(!s.host().unwrap().composer().is_composing());
}

#[test]
fn linux_commits_word_then_forwards_boundary() {
    let mut s = session(ComposePolicy::LINUX);
    let cmds = type_str(&mut s, "vieetj");
    assert!(commits(&cmds).is_empty());
    let space = down(&mut s, 0x20, ' ', 0).into_vec();
    assert_eq!(commits(&space), vec!["việt".to_string()]);
    assert_eq!(space.last(), Some(&SessionCommand::ForwardKey));
}

#[test]
fn every_keydown_decides_exactly_once() {
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        let mut s = session(policy);
        for (vk, ch, mods) in [
            (0x41, 'a', 0),
            (0x10, '\0', 0),
            (0x43, 'c', 0x2),
            (0x08, '\u{8}', 0),
            (0x41, 'a', MOD_INJECTED),
            (0x20, ' ', 0),
        ] {
            let cmds = down(&mut s, vk, ch, mods).into_vec();
            let decisions = cmds
                .iter()
                .filter(|c| matches!(c, SessionCommand::EatKey | SessionCommand::ForwardKey))
                .count();
            assert_eq!(decisions, 1, "{policy:?} vk={vk:#x}: {cmds:?}");
            let _ = up(&mut s, vk, mods);
        }
    }
}

#[test]
fn chord_secure_and_injected_close_composition_and_forward() {
    let mut s = session(ComposePolicy::TSF);
    type_str(&mut s, "vie");
    let chord = down(&mut s, 0x43, 'c', 0x2).into_vec(); // Ctrl+C
    assert_eq!(commits(&chord), vec!["vie".to_string()]);
    assert_eq!(chord.last(), Some(&SessionCommand::ForwardKey));

    let mut s = session(ComposePolicy::TSF);
    s.host_mut().unwrap().set_field(true, 0, 0, -1, "");
    let cmds = type_str(&mut s, "aa");
    assert!(commits(&cmds).is_empty());
    assert!(
        cmds.iter().all(|c| matches!(c, SessionCommand::ForwardKey)),
        "{cmds:?}"
    );

    let mut s = session(ComposePolicy::TSF);
    let inj = down(&mut s, 0x41, 'a', MOD_INJECTED).into_vec();
    assert_eq!(inj, vec![SessionCommand::ForwardKey]);
}

#[test]
fn toggle_chord_eats_key_and_turns_engine_off() {
    let mut s = session(ComposePolicy::TSF);
    let cmds = down(&mut s, 0x20, ' ', 0x2 | 0x1).into_vec(); // Ctrl+Shift+Space
    assert!(cmds.contains(&SessionCommand::ModeIndicator { vi_on: false }));
    assert_eq!(cmds.last(), Some(&SessionCommand::EatKey));
    assert!(!s.vi_on());
    // Tiếng Việt tắt ⇒ "aa" đi thẳng app, không thành "â".
    let typed = type_str(&mut s, "aa");
    assert!(commits(&typed).is_empty());
    assert!(typed
        .iter()
        .all(|c| matches!(c, SessionCommand::ForwardKey)));
}

#[test]
fn reset_and_focus_out_commit_before_hiding() {
    for ev in [
        SessionEvent::Reset {
            kind: ResetKind::Focus,
            now_ms: 5,
        },
        SessionEvent::FocusOut,
    ] {
        let mut s = session(ComposePolicy::TSF);
        type_str(&mut s, "vieetj");
        let cmds = s.event(ev).into_vec();
        assert_eq!(commits(&cmds), vec!["việt".to_string()], "{cmds:?}");
        let ci = cmds
            .iter()
            .position(|c| matches!(c, SessionCommand::Commit { .. }))
            .unwrap();
        let hi = cmds
            .iter()
            .position(|c| matches!(c, SessionCommand::SetPreedit { text, .. } if text.is_empty()))
            .unwrap();
        assert!(ci < hi, "R2-167: commit trước ẩn preedit");
        assert!(!s.host().unwrap().composer().is_composing());
    }
}

#[test]
fn session_without_engine_keeps_skeleton_contract() {
    let mut s = Session::new(Caps::none());
    assert!(s.host().is_none());
    assert_eq!(
        down(&mut s, 0x41, 'a', 0).into_vec(),
        vec![SessionCommand::ForwardKey]
    );
}
