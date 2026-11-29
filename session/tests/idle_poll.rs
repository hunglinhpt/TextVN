// SPDX-License-Identifier: GPL-3.0-or-later
//! LOOP-1 phần 2a — `Session::poll_idle`: kiểm câu lúc dừng gõ (Timer `TIMER_IDLE`) rời đường phím khi adapter
//! nhận gọi đường chậm; đầu vào mới huỷ kết quả cũ (thế hệ); mặc định giữ nguyên hành vi cũ (shadow 0 lệch).

use textvn_session::assist::TIMER_IDLE;
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent, ASSIST_CHECK_COST_US};

fn mk() -> Session {
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight","display":{"idle_ms":700}}}"#,
    )
    .unwrap();
    let mut s = Session::with_engine(
        Caps::none(),
        ComposePolicy::LINUX,
        options_from_config(cfg.clone()),
    );
    s.host_mut().unwrap().set_assist_settings(cfg.assist);
    s
}

fn type_str(s: &mut Session, text: &str) {
    for c in text.chars() {
        let vk = if c == ' ' {
            0x20
        } else {
            c.to_ascii_uppercase() as u32
        };
        s.event(SessionEvent::KeyDown {
            vk,
            ch: c as u32,
            mods: 0,
            now_ms: 1,
        });
        s.event(SessionEvent::KeyUp {
            vk,
            mods: 0,
            now_ms: 2,
        });
    }
}

fn timer(s: &mut Session) -> Vec<SessionCommand> {
    s.event(SessionEvent::Timer {
        id: TIMER_IDLE,
        now_ms: 5_000,
    })
    .into_vec()
}

fn shows(c: &[SessionCommand]) -> usize {
    c.iter()
        .filter(|c| matches!(c, SessionCommand::AssistShow { .. }))
        .count()
}

/// Câu có lỗi lặp từ, đã chốt bằng dấu cách (không còn đang soạn).
const CAU_LOI: &str = "tooi tooi ddi hojc ";

#[test]
fn loop1_mac_dinh_timer_chay_ngay_nhu_cu() {
    let mut s = mk();
    type_str(&mut s, CAU_LOI);
    assert_eq!(
        shows(&timer(&mut s)),
        1,
        "không bật đường chậm ⇒ hành vi cũ"
    );
    assert!(!s.idle_pending());
}

#[test]
fn loop1_bat_duong_cham_timer_chi_xep_viec_poll_moi_hien() {
    let mut a = mk();
    let mut b = mk();
    b.set_idle_poll(true);
    type_str(&mut a, CAU_LOI);
    type_str(&mut b, CAU_LOI);
    let inline = timer(&mut a);
    let t = timer(&mut b);
    assert_eq!(shows(&t), 0, "đường phím không chạy kiểm câu: {t:?}");
    assert!(b.idle_pending());
    let polled = b.poll_idle(ASSIST_CHECK_COST_US, 5_000).into_vec();
    assert_eq!(polled, inline, "cùng kết quả, chỉ khác thời điểm chạy");
    assert!(!b.idle_pending());
    assert_eq!(b.idle_stats().ran, 1);
}

#[test]
fn loop1_dau_vao_moi_huy_ket_qua_cu() {
    let mut s = mk();
    s.set_idle_poll(true);
    type_str(&mut s, CAU_LOI);
    timer(&mut s);
    assert!(s.idle_pending());
    // Người dùng gõ tiếp trước khi adapter kịp poll ⇒ kiểm câu cho văn bản cũ bị huỷ.
    type_str(&mut s, "a");
    assert!(!s.idle_pending());
    assert!(s.poll_idle(ASSIST_CHECK_COST_US, 6_000).is_empty());
    assert_eq!(s.idle_stats().cancelled, 1);
    // Caret dời / focus out cũng huỷ.
    for ev in [SessionEvent::CaretMoved, SessionEvent::FocusOut] {
        timer(&mut s);
        assert!(s.idle_pending());
        s.event(ev);
        assert!(!s.idle_pending());
    }
}

#[test]
fn loop1_ngan_sach_nho_hon_chi_phi_thi_hoan_khong_bo() {
    let mut s = mk();
    s.set_idle_poll(true);
    type_str(&mut s, CAU_LOI);
    timer(&mut s);
    assert!(s.poll_idle(ASSIST_CHECK_COST_US - 1, 5_000).is_empty());
    assert!(s.idle_pending(), "hoãn, không bỏ");
    assert_eq!(
        shows(&s.poll_idle(ASSIST_CHECK_COST_US, 5_000).into_vec()),
        1
    );
}

#[test]
fn loop1_tat_duong_cham_xoa_viec_dang_cho() {
    let mut s = mk();
    s.set_idle_poll(true);
    type_str(&mut s, CAU_LOI);
    timer(&mut s);
    s.set_idle_poll(false);
    assert!(!s.idle_pending());
    assert_eq!(shows(&timer(&mut s)), 1, "tắt lại ⇒ về hành vi cũ");
}
