// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB lô 5 — E103 / R2-143: nhấn-thả RIÊNG `Ctrl` trong ≤ `CTRL_TAP_MAX_MS` (400 ms) chốt từ; giữ lâu hơn (Ctrl+click, Ctrl+lăn
//! chuột) thì KHÔNG chốt. Đã có ca 50 ms / 100 ms ⇒ chốt và 1000 ms ⇒ không (pipeline.rs); file này thêm **biên ±1 ms**,
//! **âm** (phím khác không phải Ctrl) và **đồng hồ lùi**. Ba policy: TSF, Linux (macOS dùng `ModifierTap` cùng ngưỡng).

use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent, CTRL_TAP_MAX_MS};

fn session(policy: ComposePolicy) -> Session {
    let cfg = textvn_config::parse_config(r#"{"config_version":1,"auto_capitalize":false}"#)
        .expect("config hợp lệ");
    Session::with_engine(Caps::none(), policy, options_from_config(cfg))
}

fn key(
    s: &mut Session,
    vk: u32,
    ch: char,
    mods: u32,
    down: bool,
    now_ms: u64,
) -> Vec<SessionCommand> {
    if down {
        s.event(SessionEvent::KeyDown {
            vk,
            ch: ch as u32,
            mods,
            now_ms,
        })
        .into_vec()
    } else {
        s.event(SessionEvent::KeyUp { vk, mods, now_ms }).into_vec()
    }
}

fn type_str(s: &mut Session, text: &str) -> Vec<SessionCommand> {
    let mut all = Vec::new();
    for c in text.chars() {
        let vk = if c == ' ' {
            0x20
        } else {
            c.to_ascii_uppercase() as u32
        };
        all.extend(key(s, vk, c, 0, true, 1));
        all.extend(key(s, vk, c, 0, false, 2));
    }
    all
}

fn doc(policy: ComposePolicy, cmds: &[SessionCommand]) -> String {
    let d: String = cmds
        .iter()
        .filter_map(|c| match c {
            SessionCommand::Commit { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // Linux forward Space cho ứng dụng (không commit nó).
    if policy == ComposePolicy::LINUX {
        format!("{d} ")
    } else {
        d
    }
}

/// `nga` + [phím điều biến nhấn lúc `t0`, nhả lúc `t1`] + `x `: `ngax ` nếu từ đã chốt, `ngã ` nếu chưa.
fn run(policy: ComposePolicy, vk: u32, t0: u64, t1: u64) -> String {
    let mut s = session(policy);
    let mut cmds = type_str(&mut s, "nga");
    let mods = if vk == 0x11 { 0x2 } else { 0x4 };
    cmds.extend(key(&mut s, vk, '\0', mods, true, t0));
    cmds.extend(key(&mut s, vk, '\0', 0, false, t1));
    cmds.extend(type_str(&mut s, "x "));
    doc(policy, &cmds)
}

/// Dương + biên: đúng 400 ms vẫn là tap (chốt từ); 399 ms cũng vậy; 401 ms KHÔNG còn là tap.
#[test]
fn e103_bien_400ms_chot_tu_401ms_khong_chot() {
    assert_eq!(CTRL_TAP_MAX_MS, 400, "ngưỡng đổi ⇒ cập nhật test + 3 OS");
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        let t0 = 10_000;
        for (hold, want) in [
            (0, "ngax "),
            (CTRL_TAP_MAX_MS - 1, "ngax "),
            (CTRL_TAP_MAX_MS, "ngax "),
            (CTRL_TAP_MAX_MS + 1, "ngã "),
            (CTRL_TAP_MAX_MS * 10, "ngã "),
        ] {
            assert_eq!(
                run(policy, 0x11, t0, t0 + hold),
                want,
                "{policy:?} giữ Ctrl {hold} ms"
            );
        }
    }
}

/// Âm: chỉ `Ctrl` mới chốt từ — nhấn-thả riêng `Alt` (0x12) trong 50 ms KHÔNG chốt (từ vẫn đang soạn ⇒ `ngã`).
#[test]
fn e103_alt_tap_khong_chot_tu() {
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        assert_eq!(run(policy, 0x12, 10_000, 10_050), "ngã ", "{policy:?}");
    }
}

/// Biên: đồng hồ lùi (nhả TRƯỚC lúc nhấn theo `now_ms`) — không panic và hiểu là tap ngắn (hiệu bão hoà về 0), không phải giữ vô hạn.
#[test]
fn e103_dong_ho_lui_khong_panic_va_la_tap_ngan() {
    for policy in [ComposePolicy::TSF, ComposePolicy::LINUX] {
        assert_eq!(run(policy, 0x11, 10_000, 9_000), "ngax ", "{policy:?}");
        assert_eq!(
            run(policy, 0x11, u64::MAX, 0),
            "ngax ",
            "{policy:?} u64::MAX"
        );
    }
}
