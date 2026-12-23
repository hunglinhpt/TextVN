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

/// Quyết định phím cuối cùng (bỏ qua lệnh chữ mờ đi sau — SF-10 mục 2).
fn decision(cmds: &[SessionCommand]) -> Option<&SessionCommand> {
    cmds.iter()
        .rev()
        .find(|c| matches!(c, SessionCommand::EatKey | SessionCommand::ForwardKey))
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
        matches!(decision(&cmds), Some(SessionCommand::EatKey))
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
    assert_eq!(decision(&space), Some(&SessionCommand::ForwardKey));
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
    assert_eq!(decision(&chord), Some(&SessionCommand::ForwardKey));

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
    assert_eq!(decision(&cmds), Some(&SessionCommand::EatKey));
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

fn session_cfg(policy: ComposePolicy, json: &str) -> Session {
    let cfg = textvn_config::parse_config(json).expect("config hợp lệ");
    Session::with_engine(Caps::none(), policy, options_from_config(cfg))
}

/// E98: tiếng Việt tắt — phím VẪN qua engine khi bật gõ tắt, Math hoặc dự đoán (ngoài terminal),
/// đúng luật chung của TSF `engine_mode` và IBus/Fcitx5 `passthrough_on`. Trước đây session chỉ xét
/// gõ tắt ⇒ Math/dự đoán chết ở Mode EN khi session thay mã cũ.
#[test]
fn e98_vi_off_passthrough_matches_all_adapters() {
    const BASE: &str = r#""config_version":1,"auto_capitalize":false"#;
    // (cấu hình thêm, terminal, phím có tới engine khi tắt tiếng Việt)
    let rows: [(&str, bool, bool); 7] = [
        ("", false, false),
        (r#","allow_macro_when_vi_off":true"#, false, true),
        (r#","allow_macro_when_vi_off":true"#, true, true),
        (r#","math":{"enabled":true}"#, false, true),
        (r#","math":{"enabled":true}"#, true, true),
        (r#","suggest":{"enabled":true}"#, false, true),
        (r#","suggest":{"enabled":true}"#, true, false),
    ];
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        for (extra, terminal, want) in rows {
            let mut s = session_cfg(policy, &format!("{{{BASE}{extra}}}"));
            let role = if terminal {
                textvn_strategy::IME_FIELD_TERMINAL
            } else {
                0
            };
            s.host_mut().unwrap().set_field(false, role, 0, -1, "");
            assert!(
                s.host().unwrap().reaches_engine(0x41, 'a' as u32, 0),
                "Việt bật luôn qua engine"
            );
            s.set_vi_on(false);
            assert_eq!(
                s.host().unwrap().reaches_engine(0x41, 'a' as u32, 0),
                want,
                "{policy:?} cfg={extra} terminal={terminal}"
            );
        }
    }
}

/// E98 (hành vi thấy được): Mode EN + `math.enabled` ⇒ gõ công thức vẫn ra ký hiệu.
#[test]
fn e98_math_works_with_vietnamese_off() {
    let json = r#"{"config_version":1,"auto_capitalize":false,"math":{"enabled":true,"altgr_enabled":false}}"#;
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        let mut s = session_cfg(policy, json);
        s.set_vi_on(false);
        let cmds = type_str(&mut s, "`a ");
        let text: String = commits(&cmds).concat();
        assert!(text.contains('α'), "{policy:?}: {cmds:?}");
    }
}

/// E100: đổi Việt/Anh (phím chuyển hoặc IPC) khi đang soạn ⇒ chốt từ nguyên văn + reset engine
/// TRƯỚC khi đổi — như TSF `toggle_vietnamese` và IBus/Fcitx5 `set_vietnamese`.
#[test]
fn e100_toggle_commits_composition_before_switching() {
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        let mut s = session(policy);
        type_str(&mut s, "vieet");
        let cmds = down(&mut s, 0x20, ' ', 0x2 | 0x1).into_vec(); // Ctrl+Shift+Space
        assert_eq!(
            commits(&cmds),
            vec!["viêt".to_string()],
            "{policy:?}: {cmds:?}"
        );
        let ci = cmds
            .iter()
            .position(|c| matches!(c, SessionCommand::Commit { .. }))
            .unwrap();
        let mi = cmds
            .iter()
            .position(|c| matches!(c, SessionCommand::ModeIndicator { .. }))
            .unwrap();
        assert!(ci < mi, "chốt trước khi báo đổi chế độ: {cmds:?}");
        assert!(!s.host().unwrap().composer().is_composing());

        // IPC từ khay khi đang soạn: cùng luật.
        let mut s = session(policy);
        s.set_vi_on(false);
        let _ = s.event(SessionEvent::Ipc(textvn_ipc::Message::ToggleViEn {
            app_id: "*".into(),
            enabled: true,
        }));
        type_str(&mut s, "vieet");
        let cmds = s
            .event(SessionEvent::Ipc(textvn_ipc::Message::ToggleViEn {
                app_id: "*".into(),
                enabled: false,
            }))
            .into_vec();
        assert_eq!(
            commits(&cmds),
            vec!["viêt".to_string()],
            "{policy:?}: {cmds:?}"
        );
        assert!(!s.vi_on());
        // Engine đã reset: bật lại rồi gõ "t" không nối vào "viêt" cũ.
        let _ = s.event(SessionEvent::Ipc(textvn_ipc::Message::ToggleViEn {
            app_id: "*".into(),
            enabled: true,
        }));
        let again = type_str(&mut s, "vieetj ");
        let all: String = commits(&again).concat();
        assert!(all.starts_with("việt"), "{policy:?}: {again:?}");
    }
}

/// R2-143 trong pipeline: chỉ nhấn-thả RIÊNG `Ctrl` trong ≤ 400 ms mới là Ctrl tap (khôi phục chữ
/// gốc). Giữ Ctrl lâu (Ctrl+click, Ctrl+lăn chuột) rồi nhả KHÔNG được khôi phục — như TSF
/// (`held_too_long`), IBus/Fcitx5 (`LC_CTRL_TAP_MAX_US`) và macOS (`ModifierTap`).
#[test]
fn r2_143_long_ctrl_hold_does_not_restore() {
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        for (hold_ms, want_restore) in [(100u64, true), (1_000, false)] {
            let mut s = session(policy);
            type_str(&mut s, "vieet");
            let before = s
                .host()
                .unwrap()
                .composer()
                .current()
                .iter()
                .collect::<String>();
            let _ = s.event(SessionEvent::KeyDown {
                vk: 0x11,
                ch: 0,
                mods: 0x2,
                now_ms: 10_000,
            });
            let up = s
                .event(SessionEvent::KeyUp {
                    vk: 0x11,
                    mods: 0,
                    now_ms: 10_000 + hold_ms,
                })
                .into_vec();
            let after = s
                .host()
                .unwrap()
                .composer()
                .current()
                .iter()
                .collect::<String>();
            let restored = after != before
                || up
                    .iter()
                    .any(|c| matches!(c, SessionCommand::Commit { .. }));
            assert_eq!(
                restored, want_restore,
                "{policy:?} hold={hold_ms}ms before={before} after={after} cmds={up:?}"
            );
        }
    }
}

/// E103 (nhánh khoá từ hợp lệ — đúng kịch bản e2e `ctrl_hold_case`): `nga` + Ctrl tap + `x` ⇒
/// từ đã khoá, `x` là từ mới (`ngax`); giữ Ctrl 1 s ⇒ không khoá (`ngã`).
#[test]
fn e103_ctrl_tap_locks_word_but_long_hold_does_not() {
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        for (hold_ms, want) in [(50u64, "ngax "), (1_000, "ngã ")] {
            let mut s = session(policy);
            let mut cmds = type_str(&mut s, "nga");
            cmds.extend(
                s.event(SessionEvent::KeyDown {
                    vk: 0x11,
                    ch: 0,
                    mods: 0x2,
                    now_ms: 10_000,
                })
                .into_vec(),
            );
            cmds.extend(
                s.event(SessionEvent::KeyUp {
                    vk: 0x11,
                    mods: 0,
                    now_ms: 10_000 + hold_ms,
                })
                .into_vec(),
            );
            cmds.extend(type_str(&mut s, "x "));
            let doc: String = commits(&cmds).concat();
            let doc = if policy == ComposePolicy::LINUX {
                format!("{doc} ") // Linux forward Space cho app, không commit nó
            } else {
                doc
            };
            assert_eq!(doc, want, "{policy:?} hold={hold_ms}ms cmds={cmds:?}");
        }
    }
}

/// E104: cổng chord của TSF (`key_event.rs`) chừa Ctrl+Space (dự đoán / sửa câu R2-131) và AltGr
/// Math (Ctrl+Alt[+Shift]+chữ khi `math.enabled` + `math.altgr_enabled`), và chặn `VK_PROCESSKEY`
/// (IME khác đã xử lý) như `VK_PACKET`. Session TSF trước đây chặn MỌI chord Ctrl/Alt.
#[test]
fn e104_tsf_gate_keeps_ctrl_space_and_math_altgr() {
    const CTRL: u32 = 0x2;
    const ALT: u32 = 0x4;
    const SHIFT: u32 = 0x1;
    let plain = session(ComposePolicy::TSF);
    let h = plain.host().unwrap();
    assert!(
        h.reaches_engine(0x20, ' ' as u32, CTRL),
        "Ctrl+Space tới engine"
    );
    assert!(
        !h.reaches_engine(0x43, 'c' as u32, CTRL),
        "Ctrl+C vẫn là chord"
    );
    assert!(
        !h.reaches_engine(0x41, 'a' as u32, CTRL | ALT),
        "Ctrl+Alt+A không Math ⇒ chord"
    );
    assert!(!h.reaches_engine(0xE5, 0, 0), "VK_PROCESSKEY ⇒ đi thẳng");
    assert!(
        !h.reaches_engine(0xE7, 'a' as u32, 0),
        "VK_PACKET ⇒ đi thẳng"
    );

    let math = session_cfg(
        ComposePolicy::TSF,
        r#"{"config_version":1,"auto_capitalize":false,"math":{"enabled":true,"altgr_enabled":true}}"#,
    );
    let h = math.host().unwrap();
    assert!(h.reaches_engine(0x41, 'a' as u32, CTRL | ALT), "AltGr Math");
    assert!(
        h.reaches_engine(0x41, 'A' as u32, CTRL | ALT | SHIFT),
        "AltGr Math + Shift"
    );
    assert!(
        !h.reaches_engine(0x41, 'a' as u32, CTRL | ALT | 0x8),
        "Win ⇒ chord"
    );

    // Hành vi: đang soạn, Ctrl+Space KHÔNG bị cổng chord chốt từ rồi đẩy phím cho app.
    let mut s = session(ComposePolicy::TSF);
    type_str(&mut s, "vie");
    let cmds = down(&mut s, 0x20, ' ', CTRL).into_vec();
    assert!(
        !(commits(&cmds) == vec!["vie".to_string()]
            && decision(&cmds) == Some(&SessionCommand::ForwardKey)),
        "Ctrl+Space bị xử như chord: {cmds:?}"
    );
}

/// SF-SO pha 2d: session IMK — gõ "vieetj " (chiến lược Preedit) chốt "việt" rồi Space; mọi phím
/// quyết định đúng một lần; `RetractPreedit` (gỡ marked KHÔNG chốt) được đứng trước `Commit` mà không
/// vi phạm luật R2-167 (`debug_assert` của `Commands::push`). Bằng chứng toàn corpus:
/// `trace-diff` gate macOS (58 vết Swift khớp từng byte).
#[test]
fn imk_session_types_word_and_retract_may_precede_commit() {
    let cfg = textvn_config::parse_config(r#"{"config_version":1,"auto_capitalize":false}"#)
        .expect("config hợp lệ");
    let mut s = Session::with_engine_imk(
        Caps::none(),
        options_from_config(cfg),
        textvn_session::imk::ImkStrategy::Preedit,
    );
    let mut all = Vec::new();
    for c in "vieetj ".chars() {
        let vk = if c == ' ' {
            0x20
        } else {
            c.to_ascii_uppercase() as u32
        };
        let cmds = down(&mut s, vk, c, 0).into_vec();
        let decisions = cmds
            .iter()
            .filter(|c| matches!(c, SessionCommand::EatKey | SessionCommand::ForwardKey))
            .count();
        assert_eq!(decisions, 1, "{cmds:?}");
        all.extend(cmds);
        all.extend(up(&mut s, vk, 0).into_vec());
    }
    let text: String = commits(&all).concat();
    assert!(text.starts_with("việt"), "{all:?}");
    assert!(
        all.iter()
            .any(|c| matches!(c, SessionCommand::RetractPreedit)),
        "chế độ Preedit phải thu hồi marked trước khi chèn: {all:?}"
    );
    assert!(!s.host().unwrap().imk().unwrap().is_composing());
}

/// SF-10 mục 2 (khối ghost P0-6 §5 trong session có engine): chữ mờ = ĐÚNG `peek_completion` của
/// engine (R2-173), vẽ ngay sau phím bộ gõ ăn; phím đi thẳng app ⇒ `GhostAfterKeyUp` rồi vẽ ở key-up
/// (E79); IMK (không có key-up) vẽ ngay; cổng Trợ lý đang hiện / ô secure ⇒ không có chữ mờ.
#[test]
fn sf10_session_emits_ghost_from_engine_peek() {
    fn ghosts(cmds: &[SessionCommand]) -> Vec<String> {
        cmds.iter()
            .filter_map(|c| match c {
                SessionCommand::Ghost { text } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"suggest":{"enabled":true}}"#,
    )
    .expect("config hợp lệ");
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        let mut s = Session::with_engine(Caps::none(), policy, options_from_config(cfg.clone()));
        let cmds = type_str(&mut s, "rele");
        let peek = s.host().unwrap().engine().peek_completion();
        assert!(peek.is_some(), "{policy:?}: 'rele' phải có dự đoán");
        assert_eq!(
            ghosts(&cmds).last().cloned(),
            peek,
            "{policy:?}: chữ mờ = peek nguyên văn (R2-173)"
        );
        // Trợ lý đang hiện ⇒ cổng ASSIST_VISIBLE ⇒ chữ mờ rỗng (ẩn).
        s.host_mut().unwrap().set_assist_visible(true);
        let c = down(&mut s, 0x41, 'a', 0).into_vec();
        assert_eq!(ghosts(&c), vec![String::new()], "{policy:?}");
        s.host_mut().unwrap().set_assist_visible(false);
    }
    // E79: ký tự bộ gõ KHÔNG ăn (dấu phẩy đầu từ) đi thẳng app ⇒ hoãn tới key-up.
    let mut s = Session::with_engine(
        Caps::none(),
        ComposePolicy::TSF,
        options_from_config(cfg.clone()),
    );
    let d = down(&mut s, 0xBC, ',', 0).into_vec();
    assert!(d.contains(&SessionCommand::ForwardKey), "{d:?}");
    assert!(d.contains(&SessionCommand::GhostAfterKeyUp), "{d:?}");
    assert!(ghosts(&d).is_empty());
    let u = up(&mut s, 0xBC, 0).into_vec();
    assert_eq!(ghosts(&u).len(), 1, "vẽ ở key-up của đúng phím đó: {u:?}");
    let u2 = up(&mut s, 0xBC, 0).into_vec();
    assert!(ghosts(&u2).is_empty(), "chỉ một lần");
    // IMK: không có key-up ⇒ vẽ ngay.
    let mut m = Session::with_engine_imk(
        Caps::none(),
        options_from_config(cfg),
        textvn_session::imk_host::output_strategy(0, false),
    );
    let cmds = type_str(&mut m, "rele");
    assert!(!cmds.contains(&SessionCommand::GhostAfterKeyUp));
    assert_eq!(
        ghosts(&cmds).last().cloned(),
        m.host().unwrap().engine().peek_completion()
    );
    // Ô secure: phím bị cổng chặn ⇒ không phát chữ mờ (S3).
    let mut s = session(ComposePolicy::TSF);
    s.host_mut().unwrap().set_field(true, 0, 0, -1, "");
    let c = type_str(&mut s, "rele");
    assert!(ghosts(&c).is_empty() && !c.contains(&SessionCommand::GhostAfterKeyUp));
}

/// SF-10 mục 2b-2: Trợ lý trong session — phím gõ hẹn timer dừng gõ (R2-154/155), `Timer` ⇒ kiểm câu
/// (luật chung 2b-1) ⇒ `AssistShow`; gõ tiếp ⇒ `AssistHide` (P9); cổng secure / tắt / `per_app` /
/// từ đang soạn.
#[test]
fn sf10_session_assist_idle_timer_show_hide() {
    use textvn_session::assist::TIMER_IDLE;
    use textvn_session::TimerId;
    fn timer(s: &mut Session) -> Vec<SessionCommand> {
        s.event(SessionEvent::Timer {
            id: TIMER_IDLE,
            now_ms: 5_000,
        })
        .into_vec()
    }
    fn shows(c: &[SessionCommand]) -> usize {
        c.iter()
            .filter_map(|c| match c {
                SessionCommand::AssistShow { items, .. } => Some(items.len()),
                _ => None,
            })
            .sum()
    }
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight","display":{"idle_ms":700},"per_app":{"Kitty":false}}}"#,
    )
    .unwrap();
    let mk = |policy| {
        let mut s = Session::with_engine(Caps::none(), policy, options_from_config(cfg.clone()));
        s.host_mut()
            .unwrap()
            .set_assist_settings(cfg.assist.clone());
        s
    };
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        let mut s = mk(policy);
        // Câu có lỗi lặp từ ("tôi tôi"), kết thúc bằng dấu cách ⇒ đã chốt, không còn đang soạn.
        let cmds = type_str(&mut s, "tooi tooi ddi hojc ");
        assert!(
            cmds.contains(&SessionCommand::TimerStart {
                id: TIMER_IDLE,
                ms: 700
            }),
            "{policy:?}: phím gõ hẹn timer dừng gõ theo assist.display.idle_ms"
        );
        let t = timer(&mut s);
        assert!(shows(&t) >= 1, "{policy:?}: dừng gõ ⇒ hiện gợi ý: {t:?}");
        // Gõ tiếp ⇒ ẩn bảng (P9) + hẹn lại timer.
        let d = down(&mut s, 0x41, 'a', 0).into_vec();
        assert!(d.contains(&SessionCommand::AssistHide), "{d:?}");
        // Timer khác ⇒ bỏ qua.
        let other = s
            .event(SessionEvent::Timer {
                id: TimerId(99),
                now_ms: 6_000,
            })
            .into_vec();
        assert_eq!(shows(&other), 0);
        // E212: còn từ đang soạn ("a" trong preedit) ⇒ dừng gõ vẫn hiện (chọn gợi ý thì chốt từ trước).
        assert!(shows(&timer(&mut s)) >= 1, "{policy:?}: đang soạn");
    }
    // Kill-switch tắt / ô secure / app bị tắt riêng ⇒ không hẹn timer, không hiện.
    let mut s = mk(ComposePolicy::TSF);
    s.host_mut().unwrap().set_assist_enabled(false);
    let c = type_str(&mut s, "tooi tooi ddi hojc ");
    assert!(!c
        .iter()
        .any(|c| matches!(c, SessionCommand::TimerStart { .. })));
    assert_eq!(shows(&timer(&mut s)), 0);
    let mut s = mk(ComposePolicy::TSF);
    s.host_mut().unwrap().set_field(false, 0, 0, -1, "kitty");
    let _ = type_str(&mut s, "tooi tooi ddi hojc ");
    assert_eq!(shows(&timer(&mut s)), 0, "per_app (E108)");
    let mut s = mk(ComposePolicy::TSF);
    s.host_mut().unwrap().set_field(true, 0, 0, -1, "");
    let _ = type_str(&mut s, "tooi tooi ddi hojc ");
    assert_eq!(shows(&timer(&mut s)), 0, "ô secure (S3)");
    // Chưa giao cài đặt ⇒ Trợ lý không chạy trong session.
    let mut s = Session::with_engine(Caps::none(), ComposePolicy::TSF, options_from_config(cfg));
    let c = type_str(&mut s, "tooi tooi ddi hojc ");
    assert!(!c
        .iter()
        .any(|c| matches!(c, SessionCommand::TimerStart { .. })));
}

/// Chủ repo 2026-11-29: "gợi ý bao gồm cả ở mode tiếng anh" — Trợ lý bật ⇒ phím Mode EN đi qua
/// engine (kể cả khi dự đoán tiếng Anh tắt) ⇒ hẹn timer và hiện gợi ý (crate `assist` tự chọn luật Anh —
/// L0); Trợ lý tắt (`mode: off`) ⇒ Mode EN giữ nguyên đường cũ (phím đi thẳng app).
#[test]
fn sf10_session_assist_runs_in_english_mode() {
    use textvn_session::assist::TIMER_IDLE;
    let run = |json: &str| {
        let cfg = textvn_config::parse_config(json).unwrap();
        let mut s = Session::with_engine(
            Caps::none(),
            ComposePolicy::TSF,
            options_from_config(cfg.clone()),
        );
        s.host_mut()
            .unwrap()
            .set_assist_settings(cfg.assist.clone());
        s.set_vi_on(false);
        let typed = type_str(&mut s, "the the cat ");
        let t = s
            .event(SessionEvent::Timer {
                id: TIMER_IDLE,
                now_ms: 9_000,
            })
            .into_vec();
        (typed, t)
    };
    let (typed, t) = run(
        r#"{"config_version":1,"auto_capitalize":false,"suggest":{"enabled":true},"assist":{"mode":"highlight"}}"#,
    );
    assert!(typed
        .iter()
        .any(|c| matches!(c, SessionCommand::TimerStart { .. })));
    let items = t
        .iter()
        .find_map(|c| match c {
            SessionCommand::AssistShow { items, .. } => Some(items.clone()),
            _ => None,
        })
        .expect("Mode EN có dự đoán ⇒ hiện gợi ý");
    assert!(items.iter().any(|i| i.text.contains("the")), "{items:?}");
    // Dự đoán tiếng Anh TẮT (mặc định) ⇒ vẫn chạy.
    let (typed, t) =
        run(r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight"}}"#);
    assert!(typed
        .iter()
        .any(|c| matches!(c, SessionCommand::TimerStart { .. })));
    assert!(t
        .iter()
        .any(|c| matches!(c, SessionCommand::AssistShow { .. })));
    // Trợ lý tắt ⇒ Mode EN không qua engine, không hẹn timer, phím đi thẳng app.
    let (typed, t) = run(r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"off"}}"#);
    assert!(!typed
        .iter()
        .any(|c| matches!(c, SessionCommand::TimerStart { .. })));
    assert!(typed
        .iter()
        .all(|c| !matches!(c, SessionCommand::SetPreedit { .. })));
    assert!(!t
        .iter()
        .any(|c| matches!(c, SessionCommand::AssistShow { .. })));
}

/// SF-10 mục 2b-3: tự sửa cả câu Mode 2 trong session — phím kết thúc câu lập kế hoạch (luật 2b-1 +
/// `plan_issues` một nguồn) và xin `TimerStart{TIMER_AUTOFIX, 0}`; `Surrounding` + `Timer` áp bằng
/// `DeleteBefore` + `Commit` CHỈ khi chữ trước caret khớp đuôi câu engine biết (D12, fail-safe).
#[test]
fn sf10_session_mode2_auto_fix_with_d12_precondition() {
    use textvn_session::assist::{TIMER_AUTOFIX, TIMER_IDLE};
    let cfg = |mode: &str| {
        textvn_config::parse_config(&format!(
            r#"{{"config_version":1,"auto_capitalize":false,"assist":{{"mode":"{mode}"}}}}"#
        ))
        .unwrap()
    };
    let mk = |mode: &str| {
        let c = cfg(mode);
        let mut s = Session::with_engine(
            Caps::none(),
            ComposePolicy::TSF,
            options_from_config(c.clone()),
        );
        s.host_mut().unwrap().set_assist_settings(c.assist.clone());
        s
    };
    let fire = |s: &mut Session, before: Option<&str>| {
        if let Some(b) = before {
            let _ = s.event(SessionEvent::Surrounding { before: b });
        }
        s.event(SessionEvent::Timer {
            id: TIMER_AUTOFIX,
            now_ms: 7_000,
        })
        .into_vec()
    };
    let typed_doc = "tôi tôi đi học.";
    // Mode 2: dấu chấm ⇒ lập kế hoạch; D12 khớp ⇒ xoá + gõ lại bản sửa (bỏ "tôi" lặp).
    let mut s = mk("autocorrect");
    let cmds = type_str(&mut s, "tooi tooi ddi hojc.");
    assert!(
        cmds.contains(&SessionCommand::TimerStart {
            id: TIMER_AUTOFIX,
            ms: 0
        }),
        "{cmds:?}"
    );
    let applied = fire(&mut s, Some(typed_doc));
    let del = applied.iter().find_map(|c| match c {
        SessionCommand::DeleteBefore { chars } => Some(*chars),
        _ => None,
    });
    let commit = applied.iter().find_map(|c| match c {
        SessionCommand::Commit { text } => Some(text.clone()),
        _ => None,
    });
    assert!(del.unwrap_or(0) > 0, "{applied:?}");
    let commit = commit.expect("gõ lại bản sửa");
    assert!(!commit.contains("tôi tôi"), "{commit}");
    assert!(applied.contains(&SessionCommand::TimerCancel { id: TIMER_IDLE }));
    let undo = s
        .host()
        .unwrap()
        .applied_fix()
        .expect("lưu trạng thái hoàn tác");
    assert_eq!(undo.replacement, commit);
    assert_eq!(undo.applied_ms, 7_000);
    // Áp một lần: timer lặp lại không sửa nữa.
    assert!(fire(&mut s, Some(typed_doc)).is_empty());

    // D12: chữ trước caret KHÁC đuôi câu engine biết (người dùng sửa tay / app đổi) ⇒ không sửa.
    let mut s = mk("autocorrect");
    let _ = type_str(&mut s, "tooi tooi ddi hojc.");
    assert!(fire(&mut s, Some("khác hẳn.")).is_empty());
    // Không đo được chữ trước caret ⇒ không sửa (fail-safe).
    let mut s = mk("autocorrect");
    let _ = type_str(&mut s, "tooi tooi ddi hojc.");
    assert!(fire(&mut s, None).is_empty());
    // Mode 1 (chỉ gợi ý) ⇒ không lập kế hoạch tự sửa.
    let mut s = mk("highlight");
    let cmds = type_str(&mut s, "tooi tooi ddi hojc.");
    assert!(!cmds.contains(&SessionCommand::TimerStart {
        id: TIMER_AUTOFIX,
        ms: 0
    }));
    assert!(fire(&mut s, Some(typed_doc)).is_empty());
}

/// SF-10 mục 2b-4: hoàn tác 1 bước sau tự sửa (R-3/R-4, E105 — Ctrl+Z trong `UNDO_WINDOW_MS`, chữ
/// trước caret phải đúng bản vừa gõ lại) và Ctrl+Space sửa-rồi-dự-đoán (R2-131, kế hoạch `explicit`, D12).
#[test]
fn sf10_session_undo_and_ctrl_space_fix() {
    use textvn_session::assist::{TIMER_AUTOFIX, UNDO_WINDOW_MS};
    const VK_Z: u32 = 0x5A;
    const MOD_CTRL: u32 = 0x2;
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"autocorrect"}}"#,
    )
    .unwrap();
    let mk = || {
        let mut s = Session::with_engine(
            Caps::none(),
            ComposePolicy::TSF,
            options_from_config(cfg.clone()),
        );
        s.host_mut()
            .unwrap()
            .set_assist_settings(cfg.assist.clone());
        s
    };
    let key = |s: &mut Session, vk: u32, ch: u32, mods: u32, now: u64| {
        s.event(SessionEvent::KeyDown {
            vk,
            ch,
            mods,
            now_ms: now,
        })
        .into_vec()
    };
    // Tự sửa ở t=7000 rồi trả về bản đã gõ lại.
    let fixed = |s: &mut Session| -> String {
        let _ = type_str(s, "tooi tooi ddi hojc.");
        let _ = s.event(SessionEvent::Surrounding {
            before: "tôi tôi đi học.",
        });
        let c = s
            .event(SessionEvent::Timer {
                id: TIMER_AUTOFIX,
                now_ms: 7_000,
            })
            .into_vec();
        c.iter()
            .find_map(|c| match c {
                SessionCommand::Commit { text } => Some(text.clone()),
                _ => None,
            })
            .expect("đã tự sửa")
    };
    // 1. Ctrl+Z trong cửa sổ, chữ trước caret đúng bản sửa ⇒ xoá bản sửa, gõ lại đuôi gốc, ăn phím.
    let mut s = mk();
    let rep = fixed(&mut s);
    let _ = key(&mut s, 0x11, 0, 0, 7_100); // Ctrl đứng riêng giữ trạng thái (Q-3)
    let _ = s.event(SessionEvent::Surrounding { before: &rep });
    let u = key(&mut s, VK_Z, 'z' as u32, MOD_CTRL, 7_200);
    assert!(u.contains(&SessionCommand::EatKey), "{u:?}");
    let back = u.iter().find_map(|c| match c {
        SessionCommand::Commit { text } => Some(text.clone()),
        _ => None,
    });
    assert!(back.is_some_and(|t| t.contains("tôi tôi")), "{u:?}");
    assert!(s.host().unwrap().applied_fix().is_none(), "hoàn tác 1 lần");
    // 2. Hết cửa sổ ⇒ không hoàn tác (phím tới app).
    let mut s = mk();
    let rep = fixed(&mut s);
    let _ = s.event(SessionEvent::Surrounding { before: &rep });
    let late = 7_000 + UNDO_WINDOW_MS + 1;
    let u = key(&mut s, VK_Z, 'z' as u32, MOD_CTRL, late);
    assert!(!u.contains(&SessionCommand::EatKey), "{u:?}");
    // 3. Gõ tiếp một chữ ⇒ trạng thái hoàn tác hết hiệu lực.
    let mut s = mk();
    let _ = fixed(&mut s);
    let _ = key(&mut s, 0x41, 'a' as u32, 0, 7_100);
    assert!(s.host().unwrap().applied_fix().is_none());
    // 4. Chữ trước caret không còn là bản sửa ⇒ không xoá (fail-safe).
    let mut s = mk();
    let _ = fixed(&mut s);
    let _ = s.event(SessionEvent::Surrounding {
        before: "đã đổi"
    });
    let u = key(&mut s, VK_Z, 'z' as u32, MOD_CTRL, 7_200);
    assert!(!u.contains(&SessionCommand::EatKey));

    // 5. Ctrl+Space: câu có lỗi lặp từ, đã chốt (dấu cách) và D12 khớp ⇒ sửa cả câu, ăn phím.
    let mut s = mk();
    let _ = type_str(&mut s, "tooi tooi ddi hojc ");
    let _ = s.event(SessionEvent::Surrounding {
        before: "tôi tôi đi học ",
    });
    let c = key(&mut s, 0x20, ' ' as u32, MOD_CTRL, 8_000);
    assert!(c.contains(&SessionCommand::EatKey), "{c:?}");
    assert!(
        c.iter()
            .any(|c| matches!(c, SessionCommand::DeleteBefore { .. })),
        "{c:?}"
    );
    assert!(s.host().unwrap().applied_fix().is_some());
    // 6. Ctrl+Space không đo được chữ trước caret ⇒ engine xử lý như cũ (dự đoán), không sửa.
    let mut s = mk();
    let _ = type_str(&mut s, "tooi tooi ddi hojc ");
    let c = key(&mut s, 0x20, ' ' as u32, MOD_CTRL, 8_000);
    assert!(!c
        .iter()
        .any(|c| matches!(c, SessionCommand::DeleteBefore { .. })));
}

/// E112 (R2-154 + D11): kiểm câu lúc DỪNG GÕ dùng loại `Idle` cho mọi OS — câu đang dở ở dấu phẩy KHÔNG bị
/// báo "dấu phẩy cuối câu" và câu < 3 từ không popup (nếu không, bảng che chữ mờ và chiếm Tab ngay sau một
/// từ — e2e IBus `suggest Tab` đỏ khi thử dùng loại `OnDemand`). Trước E112 Linux/macOS dùng loại Trigger
/// (giữ lỗi dấu phẩy treo), Windows dùng `OnDemand` (popup câu 1 từ).
#[test]
fn e112_idle_check_skips_pending_comma_like_windows() {
    use textvn_session::assist::TIMER_IDLE;
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight"}}"#,
    )
    .unwrap();
    let idle_items = |typed: &str| {
        let mut s = Session::with_engine(
            Caps::none(),
            ComposePolicy::TSF,
            options_from_config(cfg.clone()),
        );
        s.host_mut()
            .unwrap()
            .set_assist_settings(cfg.assist.clone());
        let _ = type_str(&mut s, typed);
        s.event(SessionEvent::Timer {
            id: TIMER_IDLE,
            now_ms: 9_000,
        })
        .into_vec()
        .into_iter()
        .find_map(|c| match c {
            SessionCommand::AssistShow { items, .. } => Some(items),
            _ => None,
        })
        .unwrap_or_default()
    };
    let comma = idle_items("Tooi ddi hojc,");
    assert!(
        !comma.iter().any(|i| i.text.to_lowercase().contains("phẩy")),
        "dừng gõ sau dấu phẩy không được báo dấu phẩy treo: {comma:?}"
    );
    // Câu < 3 từ ⇒ không popup lúc dừng gõ (D11).
    assert!(idle_items("phats ").is_empty(), "một từ không popup");
    assert!(idle_items("tooi tooi ").is_empty(), "hai từ không popup");
    // Câu ≥ 3 từ có lỗi lặp từ ⇒ hiện.
    assert!(!idle_items("tooi tooi ddi ").is_empty());
}

/// SF-11 mục 2 (R2-131 + R2-165 + R2-135): Ctrl+Space khi từ cuối còn đang soạn — sự kiện phím CHỈ chốt từ
/// nguyên văn (một commit, không xoá) và hẹn `TIMER_AUTOFIX`; bản sửa áp ở timer qua cổng D12. Phím mới
/// tới trước timer huỷ bản sửa hẹn (không xoá lệch vị trí); câu sạch ⇒ engine xử lý như cũ. IMK: xem
/// `e116_imk_preedit_keeps_sentence_across_word_ends`.
#[test]
fn sf11_ctrl_space_while_composing_commits_word_then_fixes_at_timer() {
    use textvn_session::assist::{CTRL_SPACE_FIX_DEFER_MS, TIMER_AUTOFIX};
    const CTRL: u32 = 0x2;
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight"}}"#,
    )
    .unwrap();
    let mk = |imk: bool| {
        let opts = options_from_config(cfg.clone());
        let mut s = if imk {
            Session::with_engine_imk(
                Caps::none(),
                opts,
                textvn_session::imk::ImkStrategy::Preedit,
            )
        } else {
            Session::with_engine(Caps::none(), ComposePolicy::TSF, opts)
        };
        s.host_mut()
            .unwrap()
            .set_assist_settings(cfg.assist.clone());
        s
    };
    let timer = |s: &mut Session| {
        s.event(SessionEvent::Timer {
            id: TIMER_AUTOFIX,
            now_ms: 9_000,
        })
        .into_vec()
    };
    for imk in [false, true] {
        // 1. Lặp từ, từ cuối "học" còn đang soạn ⇒ chốt "học", hẹn timer, ăn phím, chưa xoá gì.
        let mut s = mk(imk);
        let _ = type_str(&mut s, "tooi tooi ddi hojc");
        let c = down(&mut s, 0x20, ' ', CTRL).into_vec();
        assert_eq!(commits(&c), vec!["học".to_string()], "imk={imk}: {c:?}");
        assert_eq!(decision(&c), Some(&SessionCommand::EatKey), "{c:?}");
        assert!(
            c.contains(&SessionCommand::TimerStart {
                id: TIMER_AUTOFIX,
                ms: CTRL_SPACE_FIX_DEFER_MS,
            }),
            "{c:?}"
        );
        assert!(
            !c.iter()
                .any(|c| matches!(c, SessionCommand::DeleteBefore { .. })),
            "R2-165: không xoá trong sự kiện đã chốt từ: {c:?}"
        );
        // Timer: chữ trước caret đúng câu gốc ⇒ xoá + gõ lại bản sửa (bỏ từ lặp).
        let _ = s.event(SessionEvent::Surrounding {
            before: "tôi tôi đi học",
        });
        let t = timer(&mut s);
        assert!(
            t.iter()
                .any(|c| matches!(c, SessionCommand::DeleteBefore { .. })),
            "imk={imk}: {t:?}"
        );
        let rep = commits(&t);
        assert_eq!(rep.len(), 1, "{t:?}");
        let low = rep[0].to_lowercase();
        assert!(
            low.contains("tôi đi học") && !low.contains("tôi tôi"),
            "imk={imk}: {rep:?} {t:?} {c:?}"
        );
        assert!(s.host().unwrap().applied_fix().is_some());

        // 2. Gõ tiếp trước timer ⇒ huỷ bản sửa hẹn; timer sau đó không xoá gì dù lần đo cũ khớp.
        let mut s = mk(imk);
        let _ = type_str(&mut s, "tooi tooi ddi hojc");
        let _ = down(&mut s, 0x20, ' ', CTRL);
        let _ = s.event(SessionEvent::Surrounding {
            before: "tôi tôi đi học",
        });
        let k = down(&mut s, 0x41, 'a', 0).into_vec();
        assert!(
            k.contains(&SessionCommand::TimerCancel { id: TIMER_AUTOFIX }),
            "{k:?}"
        );
        let t = timer(&mut s);
        assert!(
            !t.iter()
                .any(|c| matches!(c, SessionCommand::DeleteBefore { .. })),
            "imk={imk}: {t:?}"
        );

        // 3. Câu sạch đang soạn ⇒ Trợ lý không chiếm phím, không hẹn timer sửa.
        let mut s = mk(imk);
        let _ = type_str(&mut s, "Tooi ddi hojc");
        let c = down(&mut s, 0x20, ' ', CTRL).into_vec();
        assert!(
            !c.iter().any(|c| matches!(
                c,
                SessionCommand::TimerStart {
                    id: TIMER_AUTOFIX,
                    ..
                }
            )),
            "imk={imk}: {c:?}"
        );
    }
}

/// E116 (SF-14): session IMK chiến lược Preedit — PASS ở cuối từ (space, dấu câu) chốt marked nhưng GIỮ
/// buffer câu (app chèn đúng ký tự engine đã ghi) ⇒ Trợ lý Mode 2 ở `.` thấy cả câu và tự sửa (trước E116:
/// mỗi cuối từ `engine.reset()` ⇒ câu chỉ còn "học", không hẹn `TIMER_AUTOFIX`). Phím điều hướng / chord vẫn
/// reset (vòng 43); Ctrl+Space khi đang soạn nay chạy cả IMK.
#[test]
fn e116_imk_preedit_keeps_sentence_across_word_ends() {
    use textvn_session::assist::{CTRL_SPACE_FIX_DEFER_MS, TIMER_AUTOFIX};
    use textvn_session::imk::pass_keeps_sentence;
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"autocorrect"}}"#,
    )
    .unwrap();
    let mk = || {
        let mut s = Session::with_engine_imk(
            Caps::none(),
            options_from_config(cfg.clone()),
            textvn_session::imk::ImkStrategy::Preedit,
        );
        s.host_mut()
            .unwrap()
            .set_assist_settings(cfg.assist.clone());
        s
    };
    let typed = |s: &mut Session, text: &str| -> Vec<SessionCommand> {
        let mut all = Vec::new();
        for c in text.chars() {
            let vk = match c {
                ' ' => 0x20,
                '.' => 0xBE,
                _ => c.to_ascii_uppercase() as u32,
            };
            all.extend(down(s, vk, c, 0).into_vec());
        }
        all
    };
    // Mode 2 ở `.`: câu đủ "tôi tôi đi học." ⇒ hẹn tự sửa, áp ở timer qua D12.
    let mut s = mk();
    let c = typed(&mut s, "tooi tooi ddi hojc.");
    assert!(
        c.contains(&SessionCommand::TimerStart {
            id: TIMER_AUTOFIX,
            ms: 0
        }),
        "IMK Preedit mất câu ở cuối từ (E116): {c:?}"
    );
    let _ = s.event(SessionEvent::Surrounding {
        before: "tôi tôi đi học.",
    });
    let t = s
        .event(SessionEvent::Timer {
            id: TIMER_AUTOFIX,
            now_ms: 9_000,
        })
        .into_vec();
    let rep = commits(&t);
    assert_eq!(rep.len(), 1, "{t:?}");
    assert!(!rep[0].to_lowercase().contains("tôi tôi"), "{rep:?}");

    // Ctrl+Space khi đang soạn: IMK nay có ngữ cảnh ⇒ chốt từ + hẹn sửa (không viết hoa sai "học").
    let mut s = mk();
    let _ = typed(&mut s, "tooi tooi ddi hojc");
    let c = down(&mut s, 0x20, ' ', 0x2).into_vec();
    assert!(
        c.contains(&SessionCommand::TimerStart {
            id: TIMER_AUTOFIX,
            ms: CTRL_SPACE_FIX_DEFER_MS,
        }),
        "{c:?}"
    );
    let _ = s.event(SessionEvent::Surrounding {
        before: "tôi tôi đi học",
    });
    let t = s
        .event(SessionEvent::Timer {
            id: TIMER_AUTOFIX,
            now_ms: 9_000,
        })
        .into_vec();
    let rep = commits(&t);
    assert_eq!(rep.len(), 1, "{t:?}");
    let low = rep[0].to_lowercase();
    assert!(
        low.contains("tôi đi học") && !low.contains("tôi tôi"),
        "{rep:?}"
    );

    // Luật: phím sinh chữ giữ câu; điều hướng / chord / Option reset.
    assert!(pass_keeps_sentence(0x20, ' ' as u32, 0));
    assert!(pass_keeps_sentence(0xBE, '.' as u32, 0));
    assert!(pass_keeps_sentence(0x41, 'A' as u32, 0x1), "Shift + chữ");
    assert!(!pass_keeps_sentence(0x25, 0, 0), "mũi tên trái");
    assert!(!pass_keeps_sentence(0x56, 'v' as u32, 0x8), "Cmd+V dán");
    assert!(!pass_keeps_sentence(0x56, 'v' as u32, 0x2), "Ctrl+V");
    assert!(!pass_keeps_sentence(0x45, 'e' as u32, 0x4), "Option+e");
}

/// E122: Math template (LaTeX `\frac{}{}`) — engine đặt caret TRONG ngoặc (`cursor_left`); session phải phát
/// `CaretLeft { n }` SAU phần chốt của cùng sự kiện cho cả TSF, Linux và IMK (trước đây bị bỏ ⇒ caret ở cuối
/// khi session điều khiển mặc định).
#[test]
fn e122_math_template_emits_caret_left_after_commit() {
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"math":{"enabled":true,"output_mode":"Latex"}}"#,
    )
    .unwrap();
    let mk = |imk: bool, policy: ComposePolicy| {
        let opts = options_from_config(cfg.clone());
        if imk {
            Session::with_engine_imk(
                Caps::none(),
                opts,
                textvn_session::imk::ImkStrategy::Preedit,
            )
        } else {
            Session::with_engine(Caps::none(), policy, opts)
        }
    };
    for (imk, policy, name) in [
        (false, ComposePolicy::TSF, "TSF"),
        (false, ComposePolicy::LINUX, "Linux"),
        (true, ComposePolicy::TSF, "IMK"),
    ] {
        let mut s = mk(imk, policy);
        let mut all = Vec::new();
        for (vk, c) in [(0xC0u32, '`'), (0xBF, '/')] {
            all.extend(
                s.event(SessionEvent::KeyDown {
                    vk,
                    ch: c as u32,
                    mods: 0,
                    now_ms: 1,
                })
                .into_vec(),
            );
        }
        let caret = all
            .iter()
            .position(|c| matches!(c, SessionCommand::CaretLeft { n } if *n > 0));
        assert!(caret.is_some(), "{name}: thiếu CaretLeft: {all:?}");
        let commit = all
            .iter()
            .rposition(|c| matches!(c, SessionCommand::Commit { .. }));
        if let (Some(cm), Some(ca)) = (commit, caret) {
            assert!(cm < ca, "{name}: CaretLeft phải SAU Commit: {all:?}");
        }
    }
}

/// E178: `CaretMoved` kết thúc composition đang soạn, reset engine (`EngineReset`) và làm `DocModel` quên
/// chữ cũ trước caret.
#[test]
fn e178_caret_moved_resets_composition_and_forgets_doc_model() {
    let mut s = Session::with_config(
        Caps::none(),
        ComposePolicy::LINUX,
        textvn_config::Config::default(),
    );
    s.set_doc_model(true);
    let _ = s.event(SessionEvent::Surrounding { before: "cu " });
    assert_eq!(s.doc_known(), Some("cu "));
    let before = type_str(&mut s, "viee");
    assert!(
        before
            .iter()
            .any(|c| matches!(c, SessionCommand::SetPreedit { text, .. } if !text.is_empty())),
        "đang soạn preedit: {before:?}"
    );

    let out = s.event(SessionEvent::CaretMoved).into_vec();
    assert!(
        s.doc_known().is_none(),
        "DocModel phải forget sau CaretMoved"
    );
    assert!(
        out.contains(&SessionCommand::EngineReset { line_start: false }),
        "phải phát EngineReset: {out:?}"
    );
    assert!(
        commits(&out) == vec!["viê".to_string()]
            || out
                .iter()
                .any(|c| matches!(c, SessionCommand::SetPreedit { text, .. } if text.is_empty())),
        "phải đóng/chốt preedit đang dở: {out:?}"
    );
    let after = down(&mut s, 0x20, ' ', 0).into_vec();
    assert!(
        commits(&after).is_empty(),
        "sau CaretMoved engine đã reset nên Space không chốt từ cũ: {after:?}"
    );
}

/// E173: Đóng bảng emoji inline bằng phím (`Esc` / `Enter` rỗng / `Enter` chấp nhận / `Tab`) phải
/// xoá `last_inline_sig` để lần gõ `:` kế tiếp (kể cả cùng danh sách) LUÔN phát `EmojiInlineShow`;
/// trên IMK, chấp nhận emoji hoặc mở Bảng Emoji đầy đủ phải xoá `ImkHost::marked`; trên Wayland
/// (`set_inline_emoji_supported(false)`), gõ `:` không phát Show và không nuốt phím mũi tên/Esc/Tab.
#[test]
fn e173_emoji_inline_reopen_imk_clear_and_wayland_disable() {
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"suggest":{"emoji_inline":true}}"#,
    )
    .unwrap();

    // 1. Esc rồi gõ ' ' + ':' ⇒ lần 2 vẫn phải phát EmojiInlineShow.
    let mut s = Session::with_engine(
        Caps::none(),
        ComposePolicy::LINUX,
        options_from_config(cfg.clone()),
    );
    s.configure(cfg.clone());
    let first = down(&mut s, 0xBA, ':', 0).into_vec();
    assert!(
        first
            .iter()
            .any(|c| matches!(c, SessionCommand::EmojiInlineShow { .. })),
        "lần 1 ':' phải phát Show: {first:?}"
    );
    let esc = down(&mut s, 0x1B, '\u{0}', 0).into_vec();
    assert!(
        esc.iter()
            .any(|c| matches!(c, SessionCommand::EmojiInlineHide)),
        "Esc phải phát Hide: {esc:?}"
    );
    let _ = down(&mut s, 0x20, ' ', 0);
    let second = down(&mut s, 0xBA, ':', 0).into_vec();
    assert!(
        second
            .iter()
            .any(|c| matches!(c, SessionCommand::EmojiInlineShow { .. })),
        "E173: ':' sau Esc phải phát Show lại (không bị chặn bởi last_inline_sig): {second:?}"
    );

    // Chọn bằng ↓ + Enter rồi gõ ' ' + ':' ⇒ vẫn phải phát Show lại.
    let _ = down(&mut s, 0x28, '\u{0}', 0);
    let acc = down(&mut s, 0x0D, '\r', 0).into_vec();
    assert!(acc
        .iter()
        .any(|c| matches!(c, SessionCommand::EmojiInlineHide)));
    let _ = down(&mut s, 0x20, ' ', 0);
    let third = down(&mut s, 0xBA, ':', 0).into_vec();
    assert!(
        third
            .iter()
            .any(|c| matches!(c, SessionCommand::EmojiInlineShow { .. })),
        "E173: ':' sau khi chọn bằng Enter phải phát Show lại: {third:?}"
    );

    // 2. IMK: accept emoji hoặc OpenBrowser phải xoá marked — phím thường kế tiếp không mang ":fi" cũ.
    for open_more in [false, true] {
        let mut imk = Session::with_engine_imk(
            Caps::none(),
            options_from_config(cfg.clone()),
            textvn_session::imk::ImkStrategy::Preedit,
        );
        imk.configure(cfg.clone());
        let mut last_items = 0usize;
        for (vk, ch) in [(0xBAu32, ':'), (0x46, 'f'), (0x49, 'i')] {
            for c in down(&mut imk, vk, ch, 0).into_vec() {
                if let SessionCommand::EmojiInlineShow { items, .. } = c {
                    last_items = items.len();
                }
            }
            let _ = up(&mut imk, vk, 0);
        }
        assert!(last_items >= 2, "cần ít nhất 1 emoji + dòng Mở bảng");
        let idx = if open_more {
            (last_items - 1) as u32
        } else {
            0
        };
        let ev = imk
            .event(SessionEvent::EmojiAccept { idx, now_ms: 100 })
            .into_vec();
        if open_more {
            assert!(ev
                .iter()
                .any(|c| matches!(c, SessionCommand::EmojiOpenBrowser)));
        } else {
            assert!(ev
                .iter()
                .any(|c| matches!(c, SessionCommand::Commit { .. })));
        }
        let next = down(&mut imk, 0x41, 'a', 0).into_vec();
        let leaked = next.iter().any(|c| {
            matches!(
                c,
                SessionCommand::SetPreedit { text, .. } | SessionCommand::Commit { text }
                    if text.contains(':') || text.contains("fi")
            )
        });
        assert!(
            !leaked
                && !next
                    .iter()
                    .any(|c| matches!(c, SessionCommand::DeleteBefore { .. })),
            "E173 IMK (open_more={open_more}) không được rò marked cũ ở phím kế: {next:?}"
        );
    }

    // 3. Wayland (`set_inline_emoji_supported(false)`): không phát Show và không nuốt phím ↑/↓/Esc/Tab.
    let mut wl = Session::with_engine(
        Caps::none(),
        ComposePolicy::LINUX,
        options_from_config(cfg.clone()),
    );
    wl.configure(cfg);
    wl.set_inline_emoji_supported(false);
    let colon = down(&mut wl, 0xBA, ':', 0).into_vec();
    assert!(!colon
        .iter()
        .any(|c| matches!(c, SessionCommand::EmojiInlineShow { .. })));
    for vk in [0x26u32, 0x28, 0x1B, 0x09] {
        let out = down(&mut wl, vk, '\u{0}', 0).into_vec();
        assert!(
            out.iter().any(|c| matches!(c, SessionCommand::ForwardKey)),
            "Wayland tắt inline thì vk={vk:#x} phải đi thẳng, không bị nuốt: {out:?}"
        );
    }
}
