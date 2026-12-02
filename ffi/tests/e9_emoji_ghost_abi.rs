// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-5c (QA-PNB): C ABI `ime_emoji_ghost_hint` — hint emoji "hiển thị thêm" bên cạnh chữ mờ.
//! Dương: gõ `cuoi` ⇒ trả glyph 🥰 (UTF-8 + NUL). Âm: ô secure ⇒ 0, từ không khớp ⇒ 0,
//! cap quá nhỏ ⇒ 0 (không cắt giữa ký tự), inst/out null ⇒ IME_ERR_INVALID_ARG.
//! Khẳng định: hint KHÔNG đổi `ime_peek_completion` (peek vẫn là chữ mờ thường).

use std::ffi::c_char;
use std::ptr;
use textvn_ffi::*;

fn new_inst() -> *mut ime_instance {
    let mut inst: *mut ime_instance = ptr::null_mut();
    let rc = ime_instance_new(ptr::null(), 0, &mut inst);
    assert_eq!(rc, IME_OK);
    assert!(!inst.is_null());
    inst
}

fn set_ctx(inst: *mut ime_instance, secure: u32) {
    let ctx = ime_context_v1 {
        abi_version: IME_ABI_VERSION,
        enabled: 1,
        secure,
        field_role: 0,
        caps: 0,
        app_id: ptr::null(),
        element_name: ptr::null(),
        hint: -1,
    };
    let rc = ime_set_context(inst, &ctx);
    assert!(rc == IME_OK || rc == IME_ERR_ABI, "rc={rc}");
}

fn type_str(inst: *mut ime_instance, s: &str) {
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
    for c in s.chars() {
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
        let rc = ime_key(inst, &k, &mut out);
        assert!(rc == IME_OK || rc == IME_ERR_INTERNAL, "rc={rc}");
    }
}

fn ghost_hint(inst: *const ime_instance, cap: usize) -> (i32, String) {
    let mut buf = vec![0u8 as c_char; cap];
    let n = ime_emoji_ghost_hint(inst, buf.as_mut_ptr(), cap);
    let s = if n > 0 {
        let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), n as usize) };
        String::from_utf8(bytes.to_vec()).unwrap()
    } else {
        String::new()
    };
    (n, s)
}

#[test]
fn duong_hint_sau_prefix_emoji() {
    let inst = new_inst();
    set_ctx(inst, 0);
    type_str(inst, "cuoi");
    let (n, s) = ghost_hint(inst, 16);
    assert_eq!(s, "🥰", "hint phải là glyph của từ khoá 'cuoi'");
    assert_eq!(n as usize, "🥰".len());
    // peek không đổi: vẫn là chữ mờ thường (ở đây có thể rỗng hoặc từ dự đoán), KHÔNG phải emoji
    let mut pbuf = [0u8 as c_char; 256];
    let pn = ime_peek_completion(inst, pbuf.as_mut_ptr(), 256);
    let peek = if pn > 0 {
        let b = unsafe { std::slice::from_raw_parts(pbuf.as_ptr().cast::<u8>(), pn as usize) };
        String::from_utf8(b.to_vec()).unwrap()
    } else {
        String::new()
    };
    assert_ne!(peek, "🥰", "hint emoji không được đè peek_completion");
    ime_instance_free(inst);
}

#[test]
fn am_secure_va_tu_khong_khop() {
    let inst = new_inst();
    set_ctx(inst, 1); // secure
    type_str(inst, "cuoi");
    assert_eq!(ghost_hint(inst, 16).0, 0, "ô mật khẩu không có hint");

    set_ctx(inst, 0);
    let inst2 = new_inst();
    set_ctx(inst2, 0);
    type_str(inst2, "xyzzq");
    assert_eq!(ghost_hint(inst2, 16).0, 0, "từ không khớp không có hint");
    ime_instance_free(inst);
    ime_instance_free(inst2);
}

#[test]
fn bien_cap_qua_nho_va_null() {
    let inst = new_inst();
    set_ctx(inst, 0);
    type_str(inst, "cuoi");
    // cap = 3 < 4 byte của 🥰 + NUL ⇒ 0, không cắt giữa ký tự
    assert_eq!(ghost_hint(inst, 3).0, 0);
    assert_eq!(ghost_hint(inst, 5).0 as usize, 4);
    // null arg
    let mut buf = [0u8 as c_char; 8];
    assert_eq!(
        ime_emoji_ghost_hint(ptr::null(), buf.as_mut_ptr(), 8),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_emoji_ghost_hint(inst, ptr::null_mut(), 8),
        IME_ERR_INVALID_ARG
    );
    ime_instance_free(inst);
}
