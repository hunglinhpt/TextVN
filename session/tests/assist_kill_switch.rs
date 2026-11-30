// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-16c (D20): kill-switch Trợ lý từ khay/menu tới session có engine qua IPC — khoá `"assist"` của
//! `StateUpdate` / `ToggleViEn` / `Snapshot.state` (cùng khoá Windows TSF, macOS, Linux). Tắt ⇒ không hẹn
//! tự sửa Mode 2, ẩn bảng đang hiện + huỷ timer; bản sửa đã hẹn không được áp; bật lại ⇒ như cũ. `"*"` vẫn là chế
//! độ Việt/Anh (không lẫn).

use std::collections::BTreeMap;

use textvn_ipc::Message;
use textvn_session::assist::TIMER_AUTOFIX;
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent, ASSIST_STATE_KEY};

fn imk_session() -> Session {
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"autocorrect","auto_fix":"safe"}}"#,
    )
    .expect("config hợp lệ");
    let mut s = Session::with_engine_imk(
        Caps::none(),
        options_from_config(cfg.clone()),
        ImkStrategy::Preedit,
    );
    s.host_mut()
        .expect("session có engine")
        .set_assist_settings(cfg.assist.clone());
    s
}

fn typed(s: &mut Session, text: &str) -> Vec<SessionCommand> {
    let mut all = Vec::new();
    for c in text.chars() {
        let vk = match c {
            ' ' => 0x20,
            '.' => 0xBE,
            _ => c.to_ascii_uppercase() as u32,
        };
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
    all
}

fn autofix_armed(cmds: &[SessionCommand]) -> bool {
    cmds.iter()
        .any(|c| matches!(c, SessionCommand::TimerStart { id, .. } if *id == TIMER_AUTOFIX))
}

fn state(app_id: &str, enabled: bool) -> Message {
    Message::StateUpdate {
        app_id: app_id.to_owned(),
        enabled,
        version: 7,
    }
}

const SENTENCE: &str = "tooi tooi ddi hojc.";

#[test]
fn sf16c_kill_switch_tat_khong_hen_tu_sua_va_bat_lai_nhu_cu() {
    // Mặc định bật: Mode 2 hẹn tự sửa ở `.` (E116).
    let mut s = imk_session();
    assert!(
        autofix_armed(&typed(&mut s, SENTENCE)),
        "mặc định Trợ lý bật"
    );

    // Tắt từ khay ⇒ huỷ timer (bảng chưa hiện ⇒ không phát AssistHide thừa — SF-18; ca bảng đang hiện ở
    // `assist_action.rs`); câu mới không hẹn tự sửa.
    let mut s = imk_session();
    let off = s
        .event(SessionEvent::Ipc(state(ASSIST_STATE_KEY, false)))
        .into_vec();
    assert!(!off.contains(&SessionCommand::AssistHide), "{off:?}");
    assert!(
        off.contains(&SessionCommand::TimerCancel { id: TIMER_AUTOFIX }),
        "{off:?}"
    );
    assert!(
        !autofix_armed(&typed(&mut s, SENTENCE)),
        "tắt Trợ lý vẫn hẹn tự sửa"
    );
    assert!(s.vi_on(), "khoá \"assist\" không được đổi chế độ Việt/Anh");

    // Snapshot (kết nối lại khay) mang `state["assist"] = true` ⇒ bật lại.
    let mut snap = BTreeMap::new();
    snap.insert(ASSIST_STATE_KEY.to_owned(), true);
    snap.insert("*".to_owned(), true);
    let _ = s.event(SessionEvent::Ipc(Message::Snapshot {
        config_version: 1,
        state: snap,
        appdb_version: 1,
        channel: "stable".to_owned(),
    }));
    let _ = s.event(SessionEvent::Reset {
        kind: textvn_session::ResetKind::App,
        now_ms: 2,
    });
    assert!(
        autofix_armed(&typed(&mut s, SENTENCE)),
        "bật lại phải như cũ"
    );

    // `ToggleViEn {"assist"}` (client gửi) cũng là kill-switch.
    let _ = s.event(SessionEvent::Ipc(Message::ToggleViEn {
        app_id: ASSIST_STATE_KEY.to_owned(),
        enabled: false,
    }));
    let _ = s.event(SessionEvent::Reset {
        kind: textvn_session::ResetKind::App,
        now_ms: 3,
    });
    assert!(!autofix_armed(&typed(&mut s, SENTENCE)));
}

#[test]
fn sf16c_tat_sau_khi_hen_thi_timer_khong_sua() {
    let mut s = imk_session();
    assert!(autofix_armed(&typed(&mut s, SENTENCE)));
    let _ = s.event(SessionEvent::Ipc(state(ASSIST_STATE_KEY, false)));
    let _ = s.event(SessionEvent::Surrounding {
        before: "tôi tôi đi học.",
    });
    let t = s
        .event(SessionEvent::Timer {
            id: TIMER_AUTOFIX,
            now_ms: 9_000,
        })
        .into_vec();
    assert!(
        !t.iter().any(|c| matches!(
            c,
            SessionCommand::Commit { .. } | SessionCommand::DeleteBefore { .. }
        )),
        "đã tắt Trợ lý mà timer vẫn sửa: {t:?}"
    );
}

#[test]
fn sf16c_khoa_sao_van_la_che_do_viet_anh() {
    let mut s = imk_session();
    let _ = s.event(SessionEvent::Ipc(state("*", false)));
    assert!(!s.vi_on());
    let _ = s.event(SessionEvent::Ipc(state("*", true)));
    assert!(s.vi_on());
    // App khác (không phải khoá toàn cục / Trợ lý) ⇒ không làm gì.
    let none = s
        .event(SessionEvent::Ipc(state("com.apple.TextEdit", false)))
        .into_vec();
    assert!(none.is_empty(), "{none:?}");
    assert!(s.vi_on());
}
