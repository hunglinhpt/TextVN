// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-2b (QA-PNB): C ABI `ime_session_emoticon_*` / `ime_session_emoji_*` / `ime_session_*picker*`
//! — bản `ime_session` (mọi adapter từ SF-23) của EMOJI-2/4 (đã review DUYỆT MÃ ở PR #20).
//! Dương: gõ `vui :D` ⇒ suggestions có glyph + suggest_len = 2; accept(0) ⇒ 1 + delete=2 + glyph,
//! sau accept hết gợi ý. Gõ `:fi` ⇒ picker query "fi", range hợp lệ, suggestions có mục.
//! Âm: ô secure ⇒ 0; idx ngoài range ⇒ 0; NULL ⇒ IME_ERR_INVALID_ARG; cap 0/quá nhỏ ⇒ 0 hoặc
//! IME_ERR_INVALID_ARG; `a:b` không mở picker.

use std::ffi::c_char;
use std::ptr;
use textvn_ffi::*;

const LINUX: u32 =
    IME_SCAP_ENGINE | IME_SCAP_PREEDIT | IME_SCAP_FORWARD_KEY | IME_SCAP_POLICY_LINUX;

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

fn set_secure(s: *mut ime_session) {
    let rc = ime_session_set_context(s, 1, 1, 0, 0, -1, ptr::null(), 0, -1, 0);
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

/// Đọc chuỗi C (đến NUL) trong buf — một số API trả số mục (không phải byte) nên không dùng n làm độ dài.
fn read_cstr(buf: &[c_char]) -> String {
    let b: Vec<u8> = buf
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8(b).unwrap()
}

#[test]
fn duong_emoticon_suggestions_va_accept() {
    let s = session(LINUX);
    assert!(matches!(
        ime_session_set_context(s, 1, 0, 0, 0, -1, ptr::null(), 0, -1, 0),
        IME_OK | IME_ERR_ABI
    ));
    type_str(s, "vui :D");
    let mut buf = vec![0 as c_char; 256];
    let n = ime_session_emoticon_suggestions(s, buf.as_mut_ptr(), buf.len());
    assert!(n > 0, "phải có gợi ý emoticon sau ':D'");
    let txt = read_cstr(&buf);
    assert!(!txt.is_empty());
    assert_eq!(ime_session_emoticon_suggest_len(s), 2, ":D dài 2 ký tự");

    let mut del = 0u32;
    let mut tbuf = vec![0 as c_char; 64];
    let rc = ime_session_emoji_accept_suggestion(s, 0, &mut del, tbuf.as_mut_ptr(), tbuf.len());
    assert_eq!(rc, 1, "accept(0) phải thành công");
    assert_eq!(del, 2, "phải xoá đúng 2 ký tự ':D' (CHAN-1)");
    let glyph = read_cstr(&tbuf);
    assert!(!glyph.is_empty(), "phải trả glyph đã chèn");

    // Sau accept: hết gợi ý
    let n2 = ime_session_emoticon_suggestions(s, buf.as_mut_ptr(), buf.len());
    assert_eq!(n2, 0, "sau accept phải hết gợi ý");
    assert_eq!(ime_session_emoticon_suggest_len(s), 0);

    // idx ngoài range ⇒ 0, không panic
    type_str(s, ":D");
    let rc2 = ime_session_emoji_accept_suggestion(s, 99, &mut del, tbuf.as_mut_ptr(), tbuf.len());
    assert_eq!(rc2, 0);
}

#[test]
fn duong_picker_query_range_suggestions() {
    let s = session(LINUX);
    assert!(matches!(
        ime_session_set_context(s, 1, 0, 0, 0, -1, ptr::null(), 0, -1, 0),
        IME_OK | IME_ERR_ABI
    ));
    type_str(s, ":fi");
    let mut buf = vec![0 as c_char; 64];
    let n = ime_session_emoji_picker_query(s, buf.as_mut_ptr(), buf.len());
    assert!(n > 0);
    assert_eq!(read_cstr(&buf), "fi");

    let mut a = 0u32;
    let mut b = 0u32;
    assert_eq!(ime_session_picker_query_range(s, &mut a, &mut b), 1);
    assert!(b > a, "range picker phải hợp lệ: {a}..{b}");

    let mut pbuf = vec![0 as c_char; 1024];
    let m = ime_session_emoji_picker_suggestions(s, 8, pbuf.as_mut_ptr(), pbuf.len());
    assert!(m > 0, "picker phải có gợi ý cho 'fi'");
}

#[test]
fn am_secure_null_cap_nho_va_a_bo_dau_hai_cham() {
    let mut buf = vec![0 as c_char; 64];

    // Ô mật khẩu: mọi API emoji trả 0
    let s = session(LINUX);
    set_secure(s);
    type_str(s, ":D");
    assert_eq!(ime_session_emoticon_suggestions(s, buf.as_mut_ptr(), 64), 0);
    assert_eq!(ime_session_emoticon_suggest_len(s), 0);
    assert_eq!(ime_session_emoji_picker_query(s, buf.as_mut_ptr(), 64), 0);
    let mut a = 0u32;
    let mut b = 0u32;
    assert_eq!(ime_session_picker_query_range(s, &mut a, &mut b), 0);

    // NULL ⇒ IME_ERR_INVALID_ARG
    assert_eq!(
        ime_session_emoticon_suggestions(ptr::null(), buf.as_mut_ptr(), 64),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_session_emoticon_suggest_len(ptr::null()),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_session_emoji_accept_suggestion(
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            buf.as_mut_ptr(),
            64
        ),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_session_emoji_picker_query(ptr::null(), buf.as_mut_ptr(), 64),
        IME_ERR_INVALID_ARG
    );

    // cap = 0 ⇒ IME_ERR_INVALID_ARG; cap quá nhỏ (1 byte) ⇒ 0 (không cắt giữa ký tự)
    let s2 = session(LINUX);
    assert!(matches!(
        ime_session_set_context(s2, 1, 0, 0, 0, -1, ptr::null(), 0, -1, 0),
        IME_OK | IME_ERR_ABI
    ));
    type_str(s2, ":D");
    assert_eq!(
        ime_session_emoticon_suggestions(s2, buf.as_mut_ptr(), 0),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(ime_session_emoticon_suggestions(s2, buf.as_mut_ptr(), 1), 0);

    // `a:b` không mở picker (ràng buộc đã review ở EMOJI-1)
    let s3 = session(LINUX);
    assert!(matches!(
        ime_session_set_context(s3, 1, 0, 0, 0, -1, ptr::null(), 0, -1, 0),
        IME_OK | IME_ERR_ABI
    ));
    type_str(s3, "a:b");
    assert_eq!(ime_session_emoji_picker_query(s3, buf.as_mut_ptr(), 64), 0);
    assert_eq!(
        ime_session_emoji_picker_suggestions(s3, 8, buf.as_mut_ptr(), 64),
        0
    );
}
