// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-22: session giữ mô hình chữ trước caret (`Session::set_doc_model`) cho adapter có surrounding bất đồng bộ. Adapter chỉ
//! báo NỀN một lần (cache client), KHÔNG gửi `Surrounding` trước mỗi phím — session tự cộng phần chốt + phím in được đã
//! forward ⇒ Trợ lý Mode 2 (tự sửa ngay trong phím `.` — SF-20) và hoàn tác Ctrl+Z xác minh được D12.
//! Đối chứng: mô hình tắt / đổi ô / phím điều hướng ⇒ không biết ⇒ KHÔNG sửa (fail-safe). G8: chỉ câu corpus cố định.

use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

const CFG: &str = r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"autocorrect","auto_fix":"safe"}}"#;

fn linux(doc_model: bool) -> Session {
    let cfg = textvn_config::parse_config(CFG).expect("config hợp lệ");
    let mut s = Session::with_engine(
        Caps::none(),
        ComposePolicy::LINUX,
        options_from_config(cfg.clone()),
    );
    s.host_mut()
        .expect("session có engine")
        .set_assist_settings(cfg.assist.clone());
    s.set_doc_model(doc_model);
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

fn fixed(cmds: &[SessionCommand]) -> bool {
    cmds.iter()
        .any(|c| matches!(c, SessionCommand::DeleteBefore { .. }))
}

#[test]
fn sf22_mo_hinh_cung_cap_d12_cho_mode2_va_hoan_tac() {
    let mut s = linux(true);
    assert_eq!(s.doc_known(), None, "chưa có nền");
    // Ô trống: client báo nền MỘT lần, sau đó không gửi gì trước mỗi phím.
    let _ = s.event(SessionEvent::Surrounding { before: "" });
    typed(&mut s, "tooi tooi ddi hojc");
    assert_eq!(
        s.doc_known(),
        Some("tôi tôi đi "),
        "cộng phần chốt + phím cách đã forward"
    );
    let dot = down(&mut s, 0xBE, '.', 0, 4_000);
    assert!(fixed(&dot), "Mode 2 phải tự sửa nhờ mô hình: {dot:?}");
    assert_eq!(apply("tôi tôi đi ", &dot), "Tôi đi học.");
    assert_eq!(s.doc_known(), Some("Tôi đi học."), "mô hình theo bản sửa");
    // Hoàn tác Ctrl+Z — D12 trên mô hình.
    let undo = down(&mut s, 0x5A, 'z', 0x2, 4_500);
    assert_eq!(apply("Tôi đi học.", &undo), "tôi tôi đi học.", "{undo:?}");
    assert_eq!(s.doc_known(), Some("tôi tôi đi học."));
}

#[test]
fn sf22_khong_biet_thi_khong_sua() {
    // Mô hình tắt (đối chứng): không ai báo chữ trước caret ⇒ không sửa.
    let mut off = linux(false);
    let _ = off.event(SessionEvent::Surrounding { before: "" });
    typed(&mut off, "tooi tooi ddi hojc");
    assert!(!fixed(&down(&mut off, 0xBE, '.', 0, 4_000)), "mô hình tắt");

    // Đổi ô sau khi có nền ⇒ không biết.
    let mut s = linux(true);
    let _ = s.event(SessionEvent::Surrounding { before: "" });
    let _ = s.event(SessionEvent::FocusIn {
        app_id: "org.gnome.TextEditor",
        field_role: 0,
        secure: false,
        terminal: false,
        now_ms: 0,
    });
    typed(&mut s, "tooi tooi ddi hojc");
    assert_eq!(s.doc_known(), None);
    assert!(!fixed(&down(&mut s, 0xBE, '.', 0, 4_000)), "đổi ô");

    // Phím điều hướng forward (caret dời) ⇒ không biết cho tới nền mới; nền mới ⇒ biết lại.
    let mut n = linux(true);
    let _ = n.event(SessionEvent::Surrounding { before: "" });
    typed(&mut n, "tooi tooi ");
    let _ = down(&mut n, 0x25, '\0', 0, 900);
    assert_eq!(n.doc_known(), None, "Left");
    // Left làm engine bắt đầu câu mới (D11: Mode 2 cần ≥ 3 từ) ⇒ gõ lại cả câu sau nền mới client báo.
    let _ = n.event(SessionEvent::Surrounding {
        before: "x tôi tôi ",
    });
    typed(&mut n, "tooi tooi ddi hojc");
    let dot = down(&mut n, 0xBE, '.', 0, 4_000);
    assert!(fixed(&dot), "nền mới ⇒ sửa lại được: {dot:?}");
    assert_eq!(
        apply("x tôi tôi tôi tôi đi ", &dot),
        "x tôi tôi Tôi đi học."
    );
}
