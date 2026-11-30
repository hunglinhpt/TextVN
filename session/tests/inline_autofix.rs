// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-20 (E118/E120 vào session, G22): adapter forward bất đồng bộ (IBus/Fcitx5/Wayland — `ComposePolicy::LINUX`)
//! ⇒ tự sửa Mode 2 áp NGAY trong lệnh của phím trigger: chốt từ + trigger + xoá + gõ lại gộp thành ≤ 1
//! `DeleteBefore` + 1 `Commit` (R2-165), ăn phím, không hẹn `TIMER_AUTOFIX`. Trước đây hai luật này nằm riêng trong
//! `lc_drive` (E118 tự commit trigger, E120 chạy timer 0 ms trong cùng phím).
//! - D12: chữ trước caret (adapter đo TRƯỚC phím) + chữ vừa chốt + trigger phải ghép đúng đuôi câu; lệch / không đo
//!   được ⇒ không sửa, phím đi như thường.
//! - Hoàn tác (Ctrl+Z) về đúng câu gốc.
//! - TSF / IMK (forward đồng bộ) giữ đường timer.
//!
//! G8: chỉ câu corpus cố định.

use textvn_session::assist::TIMER_AUTOFIX;
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

const CFG: &str = r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"autocorrect","auto_fix":"safe"}}"#;
const MOD_CTRL: u32 = 0x2;

fn session(policy: Option<ComposePolicy>) -> Session {
    let cfg = textvn_config::parse_config(CFG).expect("config hợp lệ");
    let opts = options_from_config(cfg.clone());
    let mut s = match policy {
        Some(p) => Session::with_engine(Caps::none(), p, opts),
        None => Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit),
    };
    s.host_mut()
        .expect("session có engine")
        .set_assist_settings(cfg.assist.clone());
    s
}

fn down(s: &mut Session, vk: u32, ch: char, mods: u32, now_ms: u64) -> Vec<SessionCommand> {
    s.event(SessionEvent::KeyDown {
        vk,
        ch: ch as u32,
        mods,
        now_ms,
    })
    .into_vec()
}

fn typed(s: &mut Session, text: &str) {
    for (i, c) in text.chars().enumerate() {
        let vk = if c == ' ' {
            0x20
        } else {
            c.to_ascii_uppercase() as u32
        };
        let _ = down(s, vk, c, 0, 10 + i as u64 * 40);
    }
}

/// Phím `.` sau khi adapter báo chữ trước caret `before` (lc_drive gửi trước MỖI phím).
fn dot(s: &mut Session, before: Option<&str>) -> Vec<SessionCommand> {
    if let Some(before) = before {
        let _ = s.event(SessionEvent::Surrounding { before });
    }
    down(s, 0xBE, '.', 0, 4_000)
}

fn apply(doc: &str, cmds: &[SessionCommand]) -> String {
    let mut d: Vec<char> = doc.chars().collect();
    for c in cmds {
        match c {
            SessionCommand::DeleteBefore { chars } => {
                let n = d.len().saturating_sub(usize::from(*chars));
                d.truncate(n);
            }
            SessionCommand::Commit { text } => d.extend(text.chars()),
            _ => {}
        }
    }
    d.into_iter().collect()
}

fn count(cmds: &[SessionCommand], f: impl Fn(&SessionCommand) -> bool) -> usize {
    cmds.iter().filter(|c| f(c)).count()
}

fn autofix_timer(cmds: &[SessionCommand]) -> bool {
    cmds.iter()
        .any(|c| matches!(c, SessionCommand::TimerStart { id, .. } if *id == TIMER_AUTOFIX))
}

#[test]
fn sf20_linux_ap_ngay_trong_phim_trigger_mot_lo() {
    let mut s = session(Some(ComposePolicy::LINUX));
    typed(&mut s, "tooi tooi ddi hojc");
    let c = dot(&mut s, Some("tôi tôi đi "));
    assert_eq!(apply("tôi tôi đi ", &c), "Tôi đi học.", "{c:?}");
    assert_eq!(
        count(&c, |x| matches!(x, SessionCommand::Commit { .. })),
        1,
        "R2-165: {c:?}"
    );
    assert_eq!(
        count(&c, |x| matches!(x, SessionCommand::DeleteBefore { .. })),
        1,
        "{c:?}"
    );
    assert_eq!(
        count(&c, |x| matches!(
            x,
            SessionCommand::EatKey | SessionCommand::ForwardKey
        )),
        1,
        "đúng MỘT quyết định"
    );
    assert!(
        c.contains(&SessionCommand::EatKey),
        "trigger đã nằm trong bản sửa ⇒ ăn phím: {c:?}"
    );
    assert!(!autofix_timer(&c), "không hẹn TIMER_AUTOFIX nữa: {c:?}");
    // R2-167: Commit đứng trước lệnh ẩn preedit.
    let commit = c
        .iter()
        .position(|x| matches!(x, SessionCommand::Commit { .. }))
        .unwrap();
    let delete = c
        .iter()
        .position(|x| matches!(x, SessionCommand::DeleteBefore { .. }))
        .unwrap();
    assert!(delete < commit, "{c:?}");
    if let Some(hide) = c
        .iter()
        .position(|x| matches!(x, SessionCommand::SetPreedit { text, .. } if text.is_empty()))
    {
        assert!(commit < hide, "{c:?}");
    }

    // Hoàn tác 1 bước (Ctrl+Z) ⇒ về đúng câu gốc (cả trigger).
    let _ = s.event(SessionEvent::Surrounding {
        before: "Tôi đi học.",
    });
    let u = down(&mut s, 0x5A, 'z', MOD_CTRL, 4_500);
    assert_eq!(apply("Tôi đi học.", &u), "tôi tôi đi học.", "{u:?}");
}

#[test]
fn sf20_linux_d12_khong_khop_hoac_khong_do_duoc_thi_khong_sua() {
    for before in [Some("khác hẳn "), None] {
        let mut s = session(Some(ComposePolicy::LINUX));
        typed(&mut s, "tooi tooi ddi hojc");
        let c = dot(&mut s, before);
        assert_eq!(
            count(&c, |x| matches!(x, SessionCommand::DeleteBefore { .. })),
            0,
            "{before:?}: không xác minh được thì không xoá: {c:?}"
        );
        assert!(
            c.contains(&SessionCommand::ForwardKey),
            "{before:?}: phím đi như thường: {c:?}"
        );
        assert!(!autofix_timer(&c), "{before:?}: {c:?}");
        assert!(
            c.contains(&SessionCommand::Commit {
                text: "học".to_owned()
            }),
            "{before:?}: chốt từ như thường: {c:?}"
        );
    }
}

#[test]
fn sf20_tsf_va_imk_giu_duong_timer() {
    for policy in [Some(ComposePolicy::TSF), None] {
        let mut s = session(policy);
        typed(&mut s, "tooi tooi ddi hojc");
        let c = dot(&mut s, Some("tôi tôi đi "));
        assert!(
            autofix_timer(&c),
            "{policy:?}: forward đồng bộ ⇒ timer: {c:?}"
        );
        assert_eq!(
            count(&c, |x| matches!(x, SessionCommand::DeleteBefore { .. })),
            0,
            "{policy:?}: {c:?}"
        );
    }
}
