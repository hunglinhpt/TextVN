// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-2b round 3 (CHAN-1 review): `SessionEvent::EmojiAccept` là sự kiện session chuẩn —
//! hủy preedit, chỉ xoá phần emoticon/picker ĐÃ COMMIT trong document, rồi Commit glyph.
//! Chạy cả Linux lẫn IMK (macOS). P/N/B: (P) preedit còn 'D' ⇒ DeleteBefore đúng 1 (chỉ ':');
//! sau accept gõ tiếp không còn preedit 'D'. (P) picker ':fi' ⇒ DeleteBefore 0 (query đang preedit).
//! (N) không có gợi ý ⇒ không sinh Commit/DeleteBefore.

use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

const CFG: &str = r#"{"config_version":1}"#;

#[derive(Clone, Copy, Debug)]
enum Os {
    Linux,
    Imk,
}

fn session(os: Os) -> Session {
    let cfg = textvn_config::parse_config(CFG).expect("config hợp lệ");
    let opts = options_from_config(cfg);
    match os {
        Os::Linux => Session::with_engine(Caps::none(), ComposePolicy::LINUX, opts),
        Os::Imk => Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit),
    }
}

fn key(s: &mut Session, c: char, now_ms: u64) {
    let vk = if c == ' ' {
        0x20
    } else {
        c.to_ascii_uppercase() as u32
    };
    let _ = s.event(SessionEvent::KeyDown {
        vk,
        ch: c as u32,
        mods: 0,
        now_ms,
    });
    let _ = s.event(SessionEvent::KeyUp {
        vk,
        mods: 0,
        now_ms: now_ms + 5,
    });
}

fn type_str(s: &mut Session, text: &str, mut now: u64) -> u64 {
    for c in text.chars() {
        now += 50;
        key(s, c, now);
    }
    now
}

fn last_preedit(s: &Session, cmds: &[SessionCommand]) -> String {
    let _ = s;
    cmds.iter()
        .rev()
        .find_map(|c| match c {
            SessionCommand::SetPreedit { text, .. } => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn delete_before(cmds: &[SessionCommand]) -> Option<u16> {
    cmds.iter().find_map(|c| match c {
        SessionCommand::DeleteBefore { chars } => Some(*chars),
        _ => None,
    })
}

fn commit_text(cmds: &[SessionCommand]) -> Option<String> {
    cmds.iter().find_map(|c| match c {
        SessionCommand::Commit { text } => Some(text.clone()),
        _ => None,
    })
}

#[test]
fn duong_accept_emoticon_chi_xoa_phan_da_commit_ca_linux_va_imk() {
    for os in [Os::Linux, Os::Imk] {
        let mut s = session(os);
        let now = type_str(&mut s, "vui :D", 1_000);
        assert!(
            s.emoticon_suggestions().is_some(),
            "{:?}: phải có gợi ý emoticon sau ':D'",
            os
        );
        assert_eq!(s.emoticon_suggest_len(), 2);

        let cmds = s.event(SessionEvent::EmojiAccept {
            idx: 0,
            now_ms: now + 10,
        });
        // CHAN-1: chỉ xoá phần ĐÃ COMMIT. LINUX: 'D' đang trong Composer (chưa commit) ⇒ 1 (chỉ ':').
        // IMK (Preedit strategy ở đây forward thẳng) ⇒ cả ':D' đã vào document ⇒ 2.
        let expect = match os {
            Os::Linux => 1,
            Os::Imk => 2,
        };
        assert_eq!(
            delete_before(cmds.as_slice()),
            Some(expect),
            "{:?}: chỉ phần đã commit mới bị xoá: {cmds:?}",
            os
        );
        assert!(
            cmds.as_slice()
                .iter()
                .any(|c| matches!(c, SessionCommand::SetPreedit { text, .. } if text.is_empty())),
            "{:?}: phải hủy preedit: {cmds:?}",
            os
        );
        assert!(
            commit_text(cmds.as_slice()).is_some_and(|t| !t.is_empty()),
            "{:?}: phải commit glyph: {cmds:?}",
            os
        );
        // Sau accept: hết gợi ý
        assert!(s.emoticon_suggestions().is_none(), "{:?}", os);

        // Gõ tiếp 'x': preedit mới không dính 'D' cũ (mirror đúng)
        let now2 = now + 100;
        let cmds2 = s.event(SessionEvent::KeyDown {
            vk: 'X' as u32,
            ch: 'x' as u32,
            mods: 0,
            now_ms: now2,
        });
        let pre = last_preedit(&s, cmds2.as_slice());
        assert!(
            !pre.starts_with('D'),
            "{:?}: preedit sau accept+gõ tiếp không được dính 'D': {pre:?}",
            os
        );
    }
}

#[test]
fn duong_accept_picker_theo_os_linux_commit_het_imk_con_preedit() {
    // Cụm bị thay gồm cả dấu ':'. LINUX: "fi" đang trong Composer ⇒ committed = 1 (chỉ ':').
    // IMK (forward thẳng): cả ":fi" đã vào document ⇒ committed = 3.
    for (os, expect_committed) in [(Os::Linux, 1u16), (Os::Imk, 3u16)] {
        let mut s = session(os);
        let now = type_str(&mut s, ":fi", 1_000);
        assert_eq!(s.emoji_picker_query().as_deref(), Some("fi"), "{os:?}");
        assert_eq!(
            s.emoji_picker_committed_len() as u16,
            expect_committed,
            "{os:?}"
        );
        let cmds = s.event(SessionEvent::EmojiAccept {
            idx: 0,
            now_ms: now + 10,
        });
        assert_eq!(
            delete_before(cmds.as_slice()),
            (expect_committed > 0).then_some(expect_committed),
            "{os:?}: {cmds:?}"
        );
        assert!(
            commit_text(cmds.as_slice()).is_some_and(|t| !t.is_empty()),
            "{os:?}"
        );
        assert_eq!(
            s.emoji_picker_query(),
            None,
            "{os:?}: sau accept picker phải đóng"
        );
    }
}

#[test]
fn am_khong_co_goi_y_thi_khong_sinh_lenh_sua() {
    let mut s = session(Os::Linux);
    let now = type_str(&mut s, "abc ", 1_000);
    assert!(s.emoticon_suggestions().is_none());
    assert_eq!(s.emoji_picker_query(), None);
    let cmds = s.event(SessionEvent::EmojiAccept {
        idx: 0,
        now_ms: now + 10,
    });
    assert!(
        !cmds.as_slice().iter().any(|c| matches!(
            c,
            SessionCommand::Commit { .. } | SessionCommand::DeleteBefore { .. }
        )),
        "không có gợi ý thì không được sửa gì: {cmds:?}"
    );
    // idx ngoài range cũng vậy
    let mut s2 = session(Os::Linux);
    let now2 = type_str(&mut s2, ":D", 1_000);
    let cmds2 = s2.event(SessionEvent::EmojiAccept {
        idx: 99,
        now_ms: now2 + 10,
    });
    assert!(
        !cmds2.as_slice().iter().any(|c| matches!(
            c,
            SessionCommand::Commit { .. } | SessionCommand::DeleteBefore { .. }
        )),
        "idx sai không đổi state: {cmds2:?}"
    );
    assert!(
        s2.emoticon_suggestions().is_some(),
        "gợi ý vẫn còn sau idx sai"
    );
}
