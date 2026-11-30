// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-19: Ctrl+Space theo yêu cầu + `AssistReport` lên khay từ session (parity mã cũ macOS `processAssist`
//! on-demand / TSF `check_sentence_on_demand`, P4-0 §4.3).
//! - Câu có lỗi nhưng không sửa máy móc được (ở đây: app không cho đọc chữ trước caret ⇒ D12 không xác minh được)
//!   và engine không dự đoán ⇒ HIỆN bảng, ĂN phím (đúng một quyết định), báo khay `auto_fixed = 0`; chọn mục sau đó
//!   sửa được khi đã đọc được chữ (SF-18).
//! - Câu sạch ⇒ không bảng, phím đi tiếp; ô mật khẩu ⇒ không kiểm, không báo (S3).
//! - Mode 2 tự sửa ⇒ báo khay `auto_fixed ≥ 1` (toast "Đã sửa N lỗi").
//!
//! Chạy cả session IMK (macOS) lẫn Linux. G8: chỉ câu corpus cố định.

use textvn_ipc::Message;
use textvn_session::assist::{REPORT_MAX_ISSUES, TIMER_AUTOFIX};
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{AssistAction, Caps, Session, SessionCommand, SessionEvent};

const MOD_CTRL: u32 = 0x2;

#[derive(Clone, Copy, Debug)]
enum Os {
    Imk,
    Linux,
}

fn session(os: Os, mode: &str) -> Session {
    let json = format!(
        r#"{{"config_version":1,"auto_capitalize":false,"assist":{{"mode":"{mode}","auto_fix":"safe"}}}}"#
    );
    let cfg = textvn_config::parse_config(&json).expect("config hợp lệ");
    let opts = options_from_config(cfg.clone());
    let mut s = match os {
        Os::Imk => Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit),
        Os::Linux => Session::with_engine(Caps::none(), ComposePolicy::LINUX, opts),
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

fn typed(s: &mut Session, text: &str) -> Vec<SessionCommand> {
    let mut all = Vec::new();
    for (i, c) in text.chars().enumerate() {
        let vk = match c {
            ' ' => 0x20,
            '.' => 0xBE,
            _ => c.to_ascii_uppercase() as u32,
        };
        all.extend(down(s, vk, c, 0, 10 + i as u64 * 40));
    }
    all
}

fn ctrl_space(s: &mut Session) -> Vec<SessionCommand> {
    down(s, 0x20, ' ', MOD_CTRL, 5_000)
}

fn decisions(cmds: &[SessionCommand]) -> Vec<bool> {
    cmds.iter()
        .filter_map(|c| match c {
            SessionCommand::EatKey => Some(true),
            SessionCommand::ForwardKey => Some(false),
            _ => None,
        })
        .collect()
}

fn reports(cmds: &[SessionCommand]) -> Vec<(usize, u32)> {
    cmds.iter()
        .filter_map(|c| match c {
            SessionCommand::Ipc(Message::AssistReport { issues, auto_fixed }) => {
                Some((issues.len(), *auto_fixed))
            }
            _ => None,
        })
        .collect()
}

fn shown(cmds: &[SessionCommand]) -> Option<usize> {
    cmds.iter().find_map(|c| match c {
        SessionCommand::AssistShow { items, .. } => Some(items.len()),
        _ => None,
    })
}

#[test]
fn sf19_ctrl_space_hien_bang_an_phim_bao_khay() {
    for os in [Os::Imk, Os::Linux] {
        let mut s = session(os, "highlight");
        let _ = typed(&mut s, "tooi tooi ddi hojc ");
        // Không có Surrounding (app không cho đọc chữ) ⇒ không sửa thẳng được ⇒ bảng theo yêu cầu.
        let c = ctrl_space(&mut s);
        let n = shown(&c).unwrap_or_else(|| panic!("{os:?}: Ctrl+Space phải hiện bảng: {c:?}"));
        assert!(n >= 1);
        assert_eq!(
            decisions(&c),
            vec![true],
            "{os:?}: bảng hiện ⇒ ăn phím, đúng MỘT quyết định"
        );
        let r = reports(&c);
        assert_eq!(r.len(), 1, "{os:?}: {c:?}");
        assert!(
            r[0].0 >= 1 && r[0].0 <= REPORT_MAX_ISSUES && r[0].1 == 0,
            "{os:?}: {r:?}"
        );
        assert!(
            !c.iter()
                .any(|x| matches!(x, SessionCommand::DeleteBefore { .. })),
            "{os:?}: không xác minh được D12 thì không sửa"
        );

        // Chọn mục khi đã đọc được chữ ⇒ sửa lặp từ (SF-18).
        let mut fixed = false;
        for i in 0..n {
            let mut t = session(os, "highlight");
            let _ = typed(&mut t, "tooi tooi ddi hojc ");
            let _ = ctrl_space(&mut t);
            let _ = t.event(SessionEvent::Surrounding {
                before: "tôi tôi đi học ",
            });
            let sel = t
                .event(SessionEvent::AssistAction {
                    action: AssistAction::Select { index: i as u16 },
                    now_ms: 6_000,
                })
                .into_vec();
            fixed |= sel
                .iter()
                .any(|x| matches!(x, SessionCommand::Commit { text } if !text.contains("tôi tôi")));
        }
        assert!(
            fixed,
            "{os:?}: chọn mục của bảng theo yêu cầu phải sửa được"
        );
    }
}

#[test]
fn sf19_cau_sach_va_o_mat_khau_khong_bang() {
    for os in [Os::Imk, Os::Linux] {
        let mut s = session(os, "highlight");
        let _ = typed(&mut s, "Tooi ddi hojc ");
        let c = ctrl_space(&mut s);
        assert!(
            shown(&c).is_none(),
            "{os:?}: câu sạch không hiện bảng: {c:?}"
        );
        assert!(reports(&c).is_empty(), "{os:?}");
        assert_eq!(decisions(&c).len(), 1, "{os:?}: đúng MỘT quyết định");

        let mut p = session(os, "highlight");
        p.host_mut()
            .unwrap()
            .set_field(true, 0, 0, -1, "com.example.login");
        let _ = typed(&mut p, "tooi tooi ddi hojc ");
        let c = ctrl_space(&mut p);
        assert!(
            shown(&c).is_none() && reports(&c).is_empty(),
            "{os:?}: ô mật khẩu (S3): {c:?}"
        );

        // Trợ lý tắt (mode off) ⇒ không kiểm.
        let mut o = session(os, "off");
        let _ = typed(&mut o, "tooi tooi ddi hojc ");
        assert!(shown(&ctrl_space(&mut o)).is_none(), "{os:?}");
    }
}

#[test]
fn sf19_mode2_tu_sua_bao_khay_da_sua() {
    // Linux (forward bất đồng bộ — SF-20): bản sửa áp ngay trong phím `.` ⇒ báo khay ở chính phím đó.
    let mut s = session(Os::Linux, "autocorrect");
    let _ = typed(&mut s, "tooi tooi ddi hojc");
    let _ = s.event(SessionEvent::Surrounding {
        before: "tôi tôi đi ",
    });
    let c = down(&mut s, 0xBE, '.', 0, 4_000);
    let r = reports(&c);
    assert_eq!(r.len(), 1, "Linux: tự sửa phải báo khay: {c:?}");
    assert!(r[0].0 >= 1 && r[0].1 >= 1, "Linux: {r:?}");
    // IMK (forward đồng bộ): hẹn TIMER_AUTOFIX, báo khay khi timer áp.
    {
        let os = Os::Imk;
        let mut s = session(os, "autocorrect");
        let c = typed(&mut s, "tooi tooi ddi hojc.");
        assert!(
            c.contains(&SessionCommand::TimerStart {
                id: TIMER_AUTOFIX,
                ms: 0
            }),
            "{os:?}: {c:?}"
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
        let r = reports(&t);
        assert_eq!(r.len(), 1, "{os:?}: tự sửa phải báo khay: {t:?}");
        assert!(r[0].0 >= 1 && r[0].1 >= 1, "{os:?}: {r:?}");
    }
}
