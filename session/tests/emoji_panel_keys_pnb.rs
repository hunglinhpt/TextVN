// SPDX-License-Identifier: GPL-3.0-or-later
//! EMO-03: chọn emoji ở Bảng Emoji của khay bằng bàn phím (yêu cầu chủ repo 2026-12-23).

use textvn_core::keymap::vk;
use textvn_session::emoji::PickerKey;
use textvn_session::emoji_keys::{PanelKey, PanelKeys};

fn opened() -> PanelKeys {
    let mut k = PanelKeys::new();
    k.open();
    k
}

fn down(k: &mut PanelKeys, key: u32) -> PanelKey {
    k.on_key(key, true, false, false)
}

/// Dương: mũi tên rồi Enter là chèn; nhả và lặp phím cũng không lọt xuống ứng dụng.
#[test]
fn emo03_p_mui_ten_roi_enter_la_chon() {
    let mut k = opened();
    assert_eq!(down(&mut k, vk::RIGHT), PanelKey::Act(PickerKey::Right));
    assert!(k.navigated());
    assert_eq!(k.on_key(vk::RIGHT, false, false, false), PanelKey::Eat);
    assert_eq!(down(&mut k, vk::DOWN), PanelKey::Act(PickerKey::Down));
    assert_eq!(down(&mut k, vk::RETURN), PanelKey::Act(PickerKey::Enter));
    assert_eq!(down(&mut k, vk::RETURN), PanelKey::Eat, "giữ Enter");
    assert_eq!(k.on_key(vk::RETURN, false, false, false), PanelKey::Eat);
    assert_eq!(
        down(&mut k, vk::RETURN),
        PanelKey::Pass,
        "Enter lần sau của app"
    );
}

/// Dương: Tab / Shift+Tab đổi nhóm, Esc đóng.
#[test]
fn emo03_p_tab_va_esc() {
    let mut k = opened();
    assert_eq!(down(&mut k, vk::TAB), PanelKey::Act(PickerKey::Tab));
    assert_eq!(
        k.on_key(vk::TAB, true, true, false),
        PanelKey::Act(PickerKey::ShiftTab)
    );
    assert_eq!(down(&mut k, vk::ESCAPE), PanelKey::Act(PickerKey::Escape));
    assert_eq!(down(&mut k, vk::LEFT), PanelKey::Pass);
}

/// Âm: chưa di chuyển lựa chọn thì Enter là của ứng dụng (gửi tin); đang gõ chữ thì bàn phím về ứng dụng.
#[test]
fn emo03_n_enter_chua_chon_va_dang_go_chu() {
    let mut k = opened();
    assert_eq!(down(&mut k, vk::RETURN), PanelKey::Pass);
    assert_eq!(down(&mut k, vk::RIGHT), PanelKey::Pass);
    let mut k = opened();
    let _ = down(&mut k, vk::RIGHT);
    assert_eq!(down(&mut k, u32::from(b'A')), PanelKey::Pass);
    assert_eq!(down(&mut k, vk::RETURN), PanelKey::Pass);
}

/// Âm: tổ hợp phím và Shift+mũi tên không bị giữ; click ra ngoài (`release`) trả bàn phím.
#[test]
fn emo03_n_to_hop_phim_va_click_ngoai() {
    for (key, shift, chord) in [
        (vk::TAB, false, true),
        (vk::RIGHT, true, false),
        (vk::RIGHT, false, true),
        (vk::RETURN, true, false),
    ] {
        let mut k = opened();
        let _ = down(&mut k, vk::DOWN);
        assert_eq!(k.on_key(key, true, shift, chord), PanelKey::Pass);
        assert_eq!(
            down(&mut k, vk::DOWN),
            PanelKey::Eat,
            "phím còn giữ từ trước"
        );
        assert!(!k.navigated());
    }
    let mut k = opened();
    k.release();
    assert_eq!(down(&mut k, vk::DOWN), PanelKey::Pass);
}

/// Biên: bấm riêng Shift/Ctrl/Alt không tắt; bảng chưa mở thì mọi phím đi qua, kể cả lúc nhả.
#[test]
fn emo03_b_modifier_rieng_va_bang_dong() {
    let mut k = opened();
    let _ = down(&mut k, vk::DOWN);
    for m in [0xA0, 0xA2, 0xA4, 0x14] {
        assert_eq!(k.on_key(m, true, false, false), PanelKey::Pass);
    }
    assert_eq!(down(&mut k, vk::RETURN), PanelKey::Act(PickerKey::Enter));
    let mut k = PanelKeys::new();
    for key in [vk::DOWN, vk::RETURN, vk::ESCAPE, vk::TAB] {
        assert_eq!(down(&mut k, key), PanelKey::Pass);
        assert_eq!(k.on_key(key, false, false, false), PanelKey::Pass);
    }
}
