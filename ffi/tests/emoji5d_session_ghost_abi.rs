// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-5d (QA-PNB): `ime_session_emoji_ghost_hint` — bản `ime_session` (mọi adapter từ SF-23) của
//! `ime_emoji_ghost_hint`. Dương: gõ `cuoi` qua session ⇒ 🥰, trùng bản `ime_instance` (G22 một thân).
//! Âm: ô secure / từ không khớp / session không có engine ⇒ 0. Biên: cap vừa khít / thiếu 1 byte, NULL.

use std::ffi::c_char;
use std::ptr;
use textvn_ffi::*;

const LINUX: u32 = IME_SCAP_PREEDIT | IME_SCAP_FORWARD_KEY | IME_SCAP_POLICY_LINUX;

fn session(caps: u32) -> *mut ime_session {
    let json = r#"{"config_version":1}"#;
    let cfg = ime_session_config_v1 {
        abi_version: IME_SESSION_ABI_VERSION,
        caps,
        config_json: json.as_ptr(),
        config_len: json.len(),
    };
    let mut s = ptr::null_mut();
    assert_eq!(ime_session_new(&cfg, &mut s), IME_OK);
    assert!(!s.is_null());
    s
}

fn set_secure(s: *mut ime_session, secure: i32) {
    let rc = ime_session_set_context(s, 1, secure, 0, 0, -1, ptr::null(), 0, -1, 0);
    assert_eq!(rc, IME_OK);
}

fn type_str(s: *mut ime_session, text: &str) {
    let mut out = ime_session_out_v1::new();
    let mut now = 1_000u64;
    for c in text.chars() {
        now += 50;
        for kind in [IME_SEV_KEYDOWN, IME_SEV_KEYUP] {
            let e = ime_session_event_v1 {
                abi_version: IME_SESSION_ABI_VERSION,
                kind,
                vk: c.to_ascii_uppercase() as u32,
                ch: c as u32,
                mods: 0,
                now_ms: now,
                text: ptr::null(),
                text_len: 0,
                arg: 0,
            };
            assert_eq!(ime_session_event(s, &e, &mut out), IME_OK);
        }
    }
}

fn hint(s: *const ime_session, cap: usize) -> (i32, String) {
    let mut buf = vec![0 as c_char; cap.max(1)];
    let n = ime_session_emoji_ghost_hint(s, buf.as_mut_ptr(), cap);
    let text = if n > 0 {
        let b = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), n as usize) };
        assert_eq!(buf[n as usize], 0, "phải có NUL sau glyph");
        String::from_utf8(b.to_vec()).unwrap()
    } else {
        String::new()
    };
    (n, text)
}

fn instance_hint(text: &str) -> String {
    let mut inst: *mut ime_instance = ptr::null_mut();
    assert_eq!(ime_instance_new(ptr::null(), 0, &mut inst), IME_OK);
    let mut out = ime_result_v1 {
        abi_version: 0,
        action: 0,
        delete_count: 0,
        insert_len: 0,
        preedit_len: 0,
        cursor_left: 0,
        flags: 0,
        insert: [0; IME_MAX_TEXT],
        preedit: [0; IME_MAX_TEXT],
    };
    for c in text.chars() {
        let k = ime_key_v1 {
            abi_version: IME_ABI_VERSION,
            vk: 0,
            ch: c as u32,
            mods: 0,
            key_down: 1,
            is_repeat: 0,
            is_injected: 0,
            _reserved: 0,
        };
        ime_key(inst, &k, &mut out);
    }
    let mut buf = [0 as c_char; 16];
    let n = ime_emoji_ghost_hint(inst, buf.as_mut_ptr(), buf.len());
    let s = if n > 0 {
        let b = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), n as usize) };
        String::from_utf8(b.to_vec()).unwrap()
    } else {
        String::new()
    };
    ime_instance_free(inst);
    s
}

#[test]
fn emoji5d_duong_session_tra_hint_trung_ban_instance() {
    let s = session(IME_SCAP_ENGINE | LINUX);
    set_secure(s, 0);
    type_str(s, "cuoi");
    let (n, glyph) = hint(s, 16);
    assert_eq!(glyph, "🥰");
    assert_eq!(n as usize, "🥰".len());
    assert_eq!(
        glyph,
        instance_hint("cuoi"),
        "G22: session và instance cùng một nguồn"
    );
    ime_session_free(s);
}

#[test]
fn emoji5d_am_secure_tu_khong_khop_va_khong_engine() {
    let s = session(IME_SCAP_ENGINE | LINUX);
    set_secure(s, 1);
    type_str(s, "cuoi");
    assert_eq!(hint(s, 16).0, 0, "ô mật khẩu không có hint");
    ime_session_free(s);

    let s = session(IME_SCAP_ENGINE | LINUX);
    set_secure(s, 0);
    type_str(s, "xyzzq");
    assert_eq!(hint(s, 16).0, 0, "từ không khớp không có hint");
    ime_session_free(s);

    let s = session(LINUX); // không IME_SCAP_ENGINE ⇒ không có engine
    assert_eq!(hint(s, 16), (0, String::new()));
    ime_session_free(s);
}

#[test]
fn emoji5d_bien_cap_vua_khit_thieu_mot_byte_va_null() {
    let s = session(IME_SCAP_ENGINE | LINUX);
    set_secure(s, 0);
    type_str(s, "cuoi");
    let len = "🥰".len();
    assert_eq!(
        hint(s, len).0,
        0,
        "thiếu chỗ cho NUL ⇒ 0, không cắt giữa ký tự"
    );
    assert_eq!(hint(s, len + 1).0 as usize, len, "vừa khít glyph + NUL");
    let mut buf = [0 as c_char; 8];
    assert_eq!(
        ime_session_emoji_ghost_hint(ptr::null(), buf.as_mut_ptr(), 8),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_session_emoji_ghost_hint(s, ptr::null_mut(), 8),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_session_emoji_ghost_hint(s, buf.as_mut_ptr(), 0),
        IME_ERR_INVALID_ARG
    );
    ime_session_free(s);
}
