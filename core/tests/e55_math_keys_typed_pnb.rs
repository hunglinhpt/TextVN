// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB lô 2 — E55 (Dream RSI `keys_typed` khi bật Math, G19b): mỗi phím gõ chữ THẬT đếm đúng MỘT lần
//! dù Math pass-through, nuốt (leader chord) hay tắt; không đếm key-up / phím bơm / chord hệ thống / điều hướng
//! (`docs/specs/dream-rsi.md` §3). Bản dương có sẵn ở `p11_math_toggle.rs`; tệp này thêm âm + biên.

use textvn_core::{keymap, Engine, EngineOptions, KeyEvent};

fn engine(math: bool, sticky: bool) -> Engine {
    let mut o = EngineOptions::default();
    o.math.enabled = math;
    o.math.sticky_math_mode = sticky;
    Engine::new(o)
}

fn keys_typed(e: &Engine) -> u64 {
    e.dream_rsi_snapshot().keys_typed
}

fn press(e: &mut Engine, k: KeyEvent) {
    let _ = e.key(&k);
}

#[test]
fn e55_duong_va_am_math_tat_hay_bat_deu_dem_mot_lan() {
    // Dương (đối chứng): Math TẮT ⇒ 5 phím = 5.
    let mut off = engine(false, false);
    for c in "hello".chars() {
        press(&mut off, KeyEvent::char_down(c));
    }
    assert_eq!(keys_typed(&off), 5);
    // Âm E55: Math BẬT, phím pass-through KHÔNG được đếm 2 lần (math_key + pipeline chính).
    let mut on = engine(true, false);
    for c in "hello".chars() {
        press(&mut on, KeyEvent::char_down(c));
    }
    assert_eq!(
        keys_typed(&on),
        5,
        "Math bật không được nhân đôi keys_typed"
    );
}

#[test]
fn e55_am_khong_dem_key_up_phim_bom_chord_dieu_huong_khi_math_bat() {
    let mut e = engine(true, true);
    let before = keys_typed(&e);
    // key-up
    press(
        &mut e,
        KeyEvent {
            ch: 'a' as u32,
            key_down: false,
            ..Default::default()
        },
    );
    // phím adapter tự bơm (P0-3 §6)
    press(
        &mut e,
        KeyEvent {
            is_injected: true,
            ..KeyEvent::char_down('a')
        },
    );
    // chord hệ thống Ctrl+V
    press(
        &mut e,
        KeyEvent {
            vk: 'V' as u32,
            ch: 'v' as u32,
            mods: keymap::MOD_CTRL,
            key_down: true,
            ..Default::default()
        },
    );
    // phím điều hướng (không printable) + Shift đơn
    press(&mut e, KeyEvent::key_down(keymap::vk::LEFT));
    press(&mut e, KeyEvent::key_down(keymap::vk::SHIFT));
    assert_eq!(
        keys_typed(&e),
        before,
        "key-up / phím bơm / Ctrl+V / mũi tên / Shift không phải gõ chữ thật"
    );
}

#[test]
fn e55_bien_leader_bi_nuot_van_la_mot_phim_that() {
    // Biên: sticky Math — leader '`' bị Math nuốt (Consume) rồi 'a' ⇒ "α": người dùng bấm ĐÚNG 2 phím chữ thật
    // ⇒ +2 (phím bị nuốt vẫn là phím thật, không 0, không 2 lần).
    let mut e = engine(true, true);
    let before = keys_typed(&e);
    press(&mut e, KeyEvent::char_down('`'));
    press(&mut e, KeyEvent::char_down('a'));
    assert_eq!(keys_typed(&e) - before, 2);
    // Biên: lặp phím (auto-repeat, is_repeat) vẫn là key-down thật ⇒ đếm mỗi lần một.
    let before = keys_typed(&e);
    for _ in 0..3 {
        press(
            &mut e,
            KeyEvent {
                is_repeat: true,
                ..KeyEvent::char_down('x')
            },
        );
    }
    assert_eq!(keys_typed(&e) - before, 3);
}
