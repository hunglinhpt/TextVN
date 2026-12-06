// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB lô 3 — E79 (R2-173): chữ mờ của phím mà bộ gõ KHÔNG ăn phải vẽ ở **key-up của đúng phím đó**, không vẽ ở vị
//! trí caret cũ. `session/tests/pipeline.rs::sf10_session_emits_ghost_from_engine_peek` đã có ca dương (đúng phím, một
//! lần). File này thêm ca **âm** (key-up phím khác; phím mới huỷ lượt hoãn) và **biên** (hai lượt hoãn chồng nhau, key-up
//! khi không có lượt hoãn, phím điều khiển) cho thứ tự sự kiện — chỉ dùng chuỗi cố định, không chữ người dùng (G8).

use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::{Caps, ResetKind, Session, SessionCommand, SessionEvent};

const COMMA: u32 = 0xBC;
const PERIOD: u32 = 0xBE;
const VK_A: u32 = 0x41;
const SHIFT: u32 = 0x10;

fn session() -> Session {
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"suggest":{"enabled":true}}"#,
    )
    .expect("config hợp lệ");
    Session::with_engine(Caps::none(), ComposePolicy::TSF, options_from_config(cfg))
}

fn down(s: &mut Session, vk: u32, ch: char, t: u64) -> Vec<SessionCommand> {
    s.event(SessionEvent::KeyDown {
        vk,
        ch: ch as u32,
        mods: 0,
        now_ms: t,
    })
    .into_vec()
}

fn up(s: &mut Session, vk: u32, t: u64) -> Vec<SessionCommand> {
    s.event(SessionEvent::KeyUp {
        vk,
        mods: 0,
        now_ms: t,
    })
    .into_vec()
}

fn ghosts(c: &[SessionCommand]) -> usize {
    c.iter()
        .filter(|c| matches!(c, SessionCommand::Ghost { .. }))
        .count()
}

/// Số lệnh chữ mờ CÓ nội dung (lệnh rỗng chỉ là "ẩn", vô hại).
fn visible_ghosts(c: &[SessionCommand]) -> usize {
    c.iter()
        .filter(|c| matches!(c, SessionCommand::Ghost { text } if !text.is_empty()))
        .count()
}

fn deferred(c: &[SessionCommand]) -> bool {
    c.contains(&SessionCommand::GhostAfterKeyUp)
}

/// Dương (đối chứng cho các ca dưới): dấu phẩy đi thẳng app ⇒ hoãn; key-up đúng phím ⇒ vẽ một lần.
#[test]
fn e79_duong_key_up_dung_phim_ve_mot_lan() {
    let mut s = session();
    assert!(deferred(&down(&mut s, COMMA, ',', 10)));
    assert_eq!(ghosts(&up(&mut s, COMMA, 20)), 1);
    assert_eq!(ghosts(&up(&mut s, COMMA, 30)), 0, "lượt hoãn đã dùng");
}

/// Âm: key-up của phím KHÁC không vẽ và cũng không làm mất lượt hoãn — key-up đúng phím sau đó vẫn vẽ.
#[test]
fn e79_am_key_up_phim_khac_khong_ve_khong_mat_luot_hoan() {
    let mut s = session();
    assert!(deferred(&down(&mut s, COMMA, ',', 10)));
    assert_eq!(ghosts(&up(&mut s, VK_A, 15)), 0, "key-up phím khác");
    assert_eq!(ghosts(&up(&mut s, SHIFT, 16)), 0, "key-up phím điều khiển");
    assert_eq!(ghosts(&up(&mut s, COMMA, 20)), 1, "lượt hoãn còn nguyên");
}

/// Âm: phím mới (bộ gõ ăn ⇒ vẽ ngay) huỷ lượt hoãn cũ — key-up của phím cũ không vẽ thêm lần nữa.
#[test]
fn e79_am_phim_moi_huy_luot_hoan_cu() {
    let mut s = session();
    assert!(deferred(&down(&mut s, COMMA, ',', 10)));
    let a = down(&mut s, VK_A, 'a', 20);
    assert!(!deferred(&a), "phím chữ bị ăn vẽ ngay, không hoãn: {a:?}");
    assert_eq!(ghosts(&a), 1, "vẽ ngay ở phím mới");
    assert_eq!(
        ghosts(&up(&mut s, COMMA, 25)),
        0,
        "lượt hoãn của phím cũ đã bị huỷ"
    );
}

/// Biên: hai lượt hoãn chồng nhau (dấu phẩy rồi dấu chấm, chưa nhả) — chỉ lượt SAU còn hiệu lực.
#[test]
fn e79_bien_hai_luot_hoan_chong_nhau_chi_luot_sau() {
    let mut s = session();
    assert!(deferred(&down(&mut s, COMMA, ',', 10)));
    assert!(deferred(&down(&mut s, PERIOD, '.', 20)));
    assert_eq!(ghosts(&up(&mut s, COMMA, 25)), 0, "lượt đầu đã bị thay");
    assert_eq!(ghosts(&up(&mut s, PERIOD, 30)), 1, "vẽ ở phím hoãn cuối");
    assert_eq!(ghosts(&up(&mut s, PERIOD, 31)), 0, "chỉ một lần");
}

/// Biên: key-up khi KHÔNG có lượt hoãn nào (phiên mới) không vẽ gì.
#[test]
fn e79_bien_key_up_khong_co_luot_hoan() {
    let mut s = session();
    assert_eq!(ghosts(&up(&mut s, COMMA, 5)), 0, "phiên mới");
}

/// Âm (an toàn): đổi ô/focus giữa key-down và key-up ⇒ key-up muộn KHÔNG được vẽ chữ mờ có nội dung ở ô mới
/// (engine đã reset ⇒ không còn dự đoán; cùng lắm là lệnh ẩn rỗng).
#[test]
fn e79_am_doi_o_giua_key_down_va_key_up_khong_ve_chu_co_noi_dung() {
    for kind in [ResetKind::Focus, ResetKind::Toolkit, ResetKind::App] {
        let mut s = session();
        assert!(deferred(&down(&mut s, COMMA, ',', 10)));
        let _ = s.event(SessionEvent::Reset { kind, now_ms: 15 });
        assert_eq!(
            visible_ghosts(&up(&mut s, COMMA, 20)),
            0,
            "{kind:?}: key-up muộn không được hiện chữ mờ ở ô mới"
        );
    }
}
