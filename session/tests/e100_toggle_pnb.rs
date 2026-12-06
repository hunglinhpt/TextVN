// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB lô 4 — E100: đổi Việt/Anh (phím chuyển hoặc IPC khay) khi đang soạn phải CHỐT từ nguyên văn + reset engine
//! TRƯỚC khi đổi. `session/tests/pipeline.rs::e100_toggle_commits_composition_before_switching` có ca dương (đang soạn
//! `vieet` ⇒ commit `viêt` rồi mới báo đổi chế độ). File này thêm ca **âm** (không có gì để chốt; đặt lại đúng chế độ
//! hiện tại là no-op; gõ khi tắt tiếng Việt không soạn gì) và **biên** (chữ 1 ký tự; đổi hai lần rồi gõ lại bình
//! thường — engine không giữ trạng thái cũ). Chuỗi cố định, không chữ người dùng (G8).

use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

const CTRL_SHIFT: u32 = 0x2 | 0x1;

fn session(policy: ComposePolicy) -> Session {
    let cfg = textvn_config::parse_config(r#"{"config_version":1,"auto_capitalize":false}"#)
        .expect("config hợp lệ");
    Session::with_engine(Caps::none(), policy, options_from_config(cfg))
}

fn key(s: &mut Session, vk: u32, ch: char, mods: u32, t: u64) -> Vec<SessionCommand> {
    s.event(SessionEvent::KeyDown {
        vk,
        ch: ch as u32,
        mods,
        now_ms: t,
    })
    .into_vec()
}

fn type_str(s: &mut Session, text: &str, t0: u64) -> Vec<SessionCommand> {
    let mut all = Vec::new();
    for (i, c) in text.chars().enumerate() {
        all.extend(key(
            s,
            c.to_ascii_uppercase() as u32,
            c,
            0,
            t0 + i as u64 * 20,
        ));
    }
    all
}

fn toggle(s: &mut Session, t: u64) -> Vec<SessionCommand> {
    key(s, 0x20, ' ', CTRL_SHIFT, t) // Ctrl+Shift+Space
}

fn commits(c: &[SessionCommand]) -> Vec<String> {
    c.iter()
        .filter_map(|c| match c {
            SessionCommand::Commit { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn mode(c: &[SessionCommand]) -> Vec<bool> {
    c.iter()
        .filter_map(|c| match c {
            SessionCommand::ModeIndicator { vi_on } => Some(*vi_on),
            _ => None,
        })
        .collect()
}

fn composing(s: &Session) -> bool {
    s.host()
        .expect("session có engine")
        .composer()
        .is_composing()
}

fn ipc_vi(s: &mut Session, on: bool) -> Vec<SessionCommand> {
    s.event(SessionEvent::Ipc(textvn_ipc::Message::ToggleViEn {
        app_id: "*".into(),
        enabled: on,
    }))
    .into_vec()
}

const POLICIES: [ComposePolicy; 2] = [ComposePolicy::TSF, ComposePolicy::LINUX];

/// Âm: không có chữ đang soạn ⇒ đổi chế độ KHÔNG chốt gì (không `Commit`), vẫn báo đổi chế độ, không bắt đầu soạn.
#[test]
fn e100_am_khong_dang_soan_thi_khong_chot() {
    for policy in POLICIES {
        let mut s = session(policy);
        let c = toggle(&mut s, 1_000);
        assert!(commits(&c).is_empty(), "{policy:?}: {c:?}");
        assert_eq!(mode(&c), vec![false], "{policy:?}");
        assert!(!composing(&s) && !s.vi_on(), "{policy:?}");
    }
}

/// Âm: khay đặt lại ĐÚNG chế độ đang dùng khi đang soạn ⇒ no-op — không chốt, không báo đổi, từ vẫn đang soạn
/// (nếu không, mỗi lần khay đồng bộ sẽ cắt ngang từ người dùng đang gõ).
#[test]
fn e100_am_ipc_dat_lai_dung_che_do_hien_tai_la_no_op() {
    for policy in POLICIES {
        let mut s = session(policy);
        let _ = type_str(&mut s, "vieet", 10);
        assert!(composing(&s), "{policy:?}");
        let c = ipc_vi(&mut s, true);
        assert!(
            commits(&c).is_empty() && mode(&c).is_empty(),
            "{policy:?}: {c:?}"
        );
        assert!(composing(&s), "{policy:?}: từ phải còn đang soạn");
        // Và đổi thật sau đó vẫn chốt đúng từ.
        let c = toggle(&mut s, 5_000);
        assert_eq!(commits(&c), vec!["viêt".to_string()], "{policy:?}: {c:?}");
    }
}

/// Âm: đang TẮT tiếng Việt thì gõ chữ không soạn gì và không có gì để chốt khi bật lại.
#[test]
fn e100_am_che_do_anh_khong_soan() {
    for policy in POLICIES {
        let mut s = session(policy);
        let _ = toggle(&mut s, 1_000);
        let typed = type_str(&mut s, "vieet", 2_000);
        assert!(commits(&typed).is_empty(), "{policy:?}: {typed:?}");
        assert!(!composing(&s), "{policy:?}");
        let back = toggle(&mut s, 9_000);
        assert!(commits(&back).is_empty(), "{policy:?}: {back:?}");
        assert_eq!(mode(&back), vec![true], "{policy:?}");
    }
}

/// Biên: chữ đang soạn dài đúng 1 ký tự vẫn được chốt nguyên văn.
#[test]
fn e100_bien_mot_ky_tu() {
    for policy in POLICIES {
        let mut s = session(policy);
        let _ = type_str(&mut s, "v", 10);
        assert!(composing(&s), "{policy:?}");
        let c = toggle(&mut s, 1_000);
        assert_eq!(commits(&c), vec!["v".to_string()], "{policy:?}: {c:?}");
        assert!(!composing(&s), "{policy:?}");
    }
}

/// Biên: đổi hai lần (Việt → Anh → Việt, cách nhau quá cửa sổ chống nảy) rồi gõ lại — engine không giữ trạng thái cũ,
/// từ mới vẫn ra đúng và chốt đúng.
#[test]
fn e100_bien_doi_hai_lan_roi_go_lai_binh_thuong() {
    for policy in POLICIES {
        let mut s = session(policy);
        let _ = type_str(&mut s, "vieet", 10);
        let first = toggle(&mut s, 1_000);
        assert_eq!(commits(&first), vec!["viêt".to_string()], "{policy:?}");
        let second = toggle(&mut s, 2_000);
        assert_eq!(mode(&second), vec![true], "{policy:?}: {second:?}");
        assert!(s.vi_on(), "{policy:?}");
        let _ = type_str(&mut s, "tieeng", 3_000);
        let third = toggle(&mut s, 9_000);
        assert_eq!(
            commits(&third),
            vec!["tiêng".to_string()],
            "{policy:?}: engine phải sạch sau hai lần đổi: {third:?}"
        );
    }
}
