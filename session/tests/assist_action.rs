// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-18: thao tác của người dùng trên bảng gợi ý Trợ lý qua session (`SessionEvent::AssistAction`) — trước đây
//! session bỏ qua hẳn (`_ => {}`) nên chọn gợi ý ở IBus (Alt+1..3, SF-15) / bảng ứng viên IMK (SF-16) không làm gì.
//! - `Select{index}`: áp ĐÚNG mục đang hiện (một nguồn kế hoạch với Mode 2 / Ctrl+Space), cổng D12 trên chữ trước
//!   caret, ghi cặp sửa vào hồ sơ học (G19), hoàn tác 1 bước được; bảng đóng.
//! - `Dismiss`: đóng bảng, không sửa; `Select` sau đó vô hiệu.
//! - D12 không khớp (app đổi chữ) ⇒ không sửa (fail-safe).
//!
//! Chạy cả session IMK (macOS) lẫn Linux. G8: chỉ câu corpus cố định.

use textvn_session::assist::TIMER_IDLE;
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{AssistAction, Caps, Session, SessionCommand, SessionEvent};

const CFG: &str = r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight"},
    "style_profile":{"enabled":true,"decided":true}}"#;
const TYPED: &str = "tooi tooi ddi hojc ";
const DOC: &str = "tôi tôi đi học ";

#[derive(Clone, Copy, Debug)]
enum Os {
    Imk,
    Linux,
}

fn session(os: Os) -> Session {
    let cfg = textvn_config::parse_config(CFG).expect("config hợp lệ");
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

/// Gõ câu rồi dừng gõ (Timer IDLE) ⇒ số mục bảng gợi ý đang hiện.
fn show_panel(s: &mut Session) -> usize {
    show_panel_for(s, TYPED)
}

fn show_panel_for(s: &mut Session, typed: &str) -> usize {
    for (i, c) in typed.chars().enumerate() {
        key(s, c, 10 + i as u64 * 40);
    }
    let shown = s
        .event(SessionEvent::Timer {
            id: TIMER_IDLE,
            now_ms: 2_000,
        })
        .into_vec();
    shown
        .iter()
        .find_map(|c| match c {
            SessionCommand::AssistShow { items, .. } => Some(items.len()),
            _ => None,
        })
        .expect("câu có lỗi ⇒ bảng phải hiện")
}

fn act(s: &mut Session, action: AssistAction, before: &str, now_ms: u64) -> Vec<SessionCommand> {
    let _ = s.event(SessionEvent::Surrounding { before });
    s.event(SessionEvent::AssistAction { action, now_ms })
        .into_vec()
}

/// Áp lệnh sửa lên tài liệu giả (xoá N ký tự trước caret + chèn).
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

fn edits(cmds: &[SessionCommand]) -> bool {
    cmds.iter().any(|c| {
        matches!(
            c,
            SessionCommand::DeleteBefore { .. } | SessionCommand::Commit { .. }
        )
    })
}

#[test]
fn sf18_select_ap_dung_muc_hoc_va_hoan_tac() {
    for os in [Os::Imk, Os::Linux] {
        let mut s = session(os);
        let n = show_panel(&mut s);
        // Mục nào áp được thì áp đúng một lỗi; mục "lặp từ" phải ra câu không còn "tôi tôi".
        let mut fixed = None;
        for i in 0..n {
            let mut t = session(os);
            show_panel(&mut t);
            let cmds = act(&mut t, AssistAction::Select { index: i as u16 }, DOC, 3_000);
            assert!(
                cmds.contains(&SessionCommand::AssistHide),
                "{os:?}: chọn ⇒ bảng đóng {cmds:?}"
            );
            if edits(&cmds) {
                let after = apply(DOC, &cmds);
                assert_ne!(after, DOC, "{os:?}");
                if after == "tôi đi học " {
                    fixed = Some((i, cmds));
                }
            }
        }
        let (i, cmds) = fixed.unwrap_or_else(|| panic!("{os:?}: không mục nào sửa lặp từ"));
        let after = apply(DOC, &cmds);

        let mut t = session(os);
        show_panel(&mut t);
        let _ = act(&mut t, AssistAction::Select { index: i as u16 }, DOC, 3_000);
        // Lặp từ là lỗi cấu trúc, không phải từ gõ sai ⇒ KHÔNG học cặp nào (lần sau không báo nhầm câu đúng).
        let peek = t.host_mut().unwrap().engine().style_peek_json();
        assert!(
            peek.contains("\"corrections\":[]"),
            "{os:?}: lặp từ không được học: {peek}"
        );

        // Hoàn tác 1 bước (AssistAction::Undo) ⇒ về đúng câu gốc.
        let undo = act(&mut t, AssistAction::Undo, &after, 3_500);
        assert_eq!(apply(&after, &undo), DOC, "{os:?}: hoàn tác {undo:?}");
        // Hoàn tác chỉ một lần.
        assert!(
            !edits(&act(&mut t, AssistAction::Undo, DOC, 3_600)),
            "{os:?}"
        );
        let _ = s;
    }
}

/// G19: chọn gợi ý chính tả (R2-131 — chủ động) ⇒ sửa + ghi cặp sửa vào hồ sơ học (đường lưu
/// `ime_session_style_persist`) như mã cũ macOS/IBus (`style_note_correction`). Cặp "lặp từ" (đoạn có dấu cách
/// đầu/cuối) bị core từ chối đúng luật G8 — không kiểm ở đây.
#[test]
fn sf18_chon_goi_y_chinh_ta_hoc_cap_sua() {
    const TYPED2: &str = "hoom nay meeuf roofi ";
    const DOC2: &str = "hôm nay mều rồi ";
    for os in [Os::Imk, Os::Linux] {
        let mut found = false;
        let mut probe = session(os);
        let n = show_panel_for(&mut probe, TYPED2);
        for i in 0..n {
            let mut t = session(os);
            show_panel_for(&mut t, TYPED2);
            let before = t.host_mut().unwrap().engine().style_peek_json();
            let cmds = act(
                &mut t,
                AssistAction::Select { index: i as u16 },
                DOC2,
                3_000,
            );
            if apply(DOC2, &cmds) == "hôm nay mếu rồi " {
                let peek = t.host_mut().unwrap().engine().style_peek_json();
                assert!(
                    !before.contains("mếu") && peek.contains("mếu"),
                    "{os:?}: chọn gợi ý chính tả phải ghi cặp sửa: {peek}"
                );
                found = true;
            }
        }
        assert!(found, "{os:?}: không mục nào sửa \"mều\" ⇒ \"mếu\" (n={n})");
    }
}

#[test]
fn sf18_dismiss_va_d12_khong_sua() {
    for os in [Os::Imk, Os::Linux] {
        // Dismiss ⇒ đóng, không sửa; chọn sau đó vô hiệu (bảng đã đóng).
        let mut s = session(os);
        let n = show_panel(&mut s);
        let d = act(&mut s, AssistAction::Dismiss, DOC, 3_000);
        assert_eq!(d, vec![SessionCommand::AssistHide], "{os:?}");
        for i in 0..n {
            assert!(
                !edits(&act(
                    &mut s,
                    AssistAction::Select { index: i as u16 },
                    DOC,
                    3_100
                )),
                "{os:?}: chọn sau Dismiss không được sửa"
            );
        }

        // D12: chữ trước caret đã đổi (app/ người dùng sửa) ⇒ không mục nào được sửa.
        for i in 0..n {
            let mut t = session(os);
            show_panel(&mut t);
            let cmds = act(
                &mut t,
                AssistAction::Select { index: i as u16 },
                "khác hẳn ",
                3_000,
            );
            assert!(!edits(&cmds), "{os:?}: D12 không khớp mà vẫn sửa {cmds:?}");
        }

        // Chỉ số ngoài bảng / khi bảng chưa hiện ⇒ không làm gì.
        let mut t = session(os);
        show_panel(&mut t);
        assert!(!edits(&act(
            &mut t,
            AssistAction::Select { index: 99 },
            DOC,
            3_000
        )));
        let mut u = session(os);
        assert!(
            act(&mut u, AssistAction::Select { index: 0 }, DOC, 3_000).is_empty(),
            "{os:?}"
        );
    }
}

#[test]
fn sf18_tat_tro_ly_khi_bang_dang_hien_thi_an_bang() {
    let mut s = session(Os::Imk);
    show_panel(&mut s);
    let off = s
        .event(SessionEvent::Ipc(textvn_ipc::Message::StateUpdate {
            app_id: textvn_session::ASSIST_STATE_KEY.to_owned(),
            enabled: false,
            version: 1,
        }))
        .into_vec();
    assert!(off.contains(&SessionCommand::AssistHide), "{off:?}");
    assert!(!edits(&act(
        &mut s,
        AssistAction::Select { index: 0 },
        DOC,
        3_000
    )));
}
