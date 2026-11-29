// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-6 phần 2 — C ABI `ime_field_*` cho nhận diện ô nhập dùng chung (`textvn-field-detect`).
//!
//! Thay bản luật viết lặp ở `adapters/linux-common/src/field_detect.c` và
//! `adapters/macos-imk/Sources/IMKLib/FieldDetect.swift` bằng MỘT nguồn trong Rust (G22).
//! Mọi entry đều có `catch_unwind` và kiểm con trỏ/buffer (P0-2 §5).

use std::ffi::{c_char, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};

use textvn_field_detect::rules_linux::{self, AtspiSnapshot};
use textvn_field_detect::rules_mac::{self, AxSnapshot};
use textvn_field_detect::SecurityState;

use crate::session_abi::IME_ERR_BUFFER;
use crate::{IME_ERR_INTERNAL, IME_ERR_INVALID_ARG, IME_OK};

fn cstr_opt(p: *const c_char) -> Option<String> {
    if p.is_null() {
        return None;
    }
    // SAFETY: Caller C/Swift đảm bảo chuỗi kết thúc NUL hợp lệ trong suốt lời gọi.
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy();
    Some(s.into_owned())
}

pub(crate) fn write_cstr(s: &str, out: *mut u8, cap: usize) -> i32 {
    if out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let bytes = s.as_bytes();
    if bytes.len() + 1 > cap || bytes.len() > i32::MAX as usize {
        return IME_ERR_BUFFER;
    }
    // SAFETY: `out` hợp lệ tối thiểu `cap` byte, `bytes.len() + 1 <= cap`.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
        *out.add(bytes.len()) = 0;
    }
    bytes.len() as i32
}

pub(crate) fn ime_field_is_terminal_linux_impl(app_id: *const c_char) -> i32 {
    let Some(app_id) = cstr_opt(app_id) else {
        return 0;
    };
    catch_unwind(AssertUnwindSafe(|| {
        i32::from(rules_linux::is_terminal_app(&app_id))
    }))
    .unwrap_or(0)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ime_field_classify_linux_impl(
    app_id: *const c_char,
    role_name: *const c_char,
    state_flags: u64,
    name: *const c_char,
    description: *const c_char,
    out_role: *mut u32,
    out_secure: *mut u32,
    out_strategy_hint: *mut i64,
) -> i32 {
    if out_role.is_null() || out_secure.is_null() || out_strategy_hint.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let snap = AtspiSnapshot {
        app_id: cstr_opt(app_id).unwrap_or_default(),
        role: cstr_opt(role_name).unwrap_or_default(),
        name: cstr_opt(name).unwrap_or_default(),
        description: cstr_opt(description).unwrap_or_default(),
        state_flags,
    };
    let Ok(res) = catch_unwind(AssertUnwindSafe(|| rules_linux::classify(Some(&snap)))) else {
        return IME_ERR_INTERNAL;
    };
    // SAFETY: Đã kiểm non-null cho 3 con trỏ đầu ra ở trên.
    unsafe {
        *out_role = res.field_role;
        *out_secure = u32::from(res.security == SecurityState::Secure);
        *out_strategy_hint = res.strategy_hint;
    }
    IME_OK
}

pub(crate) fn ime_field_is_terminal_mac_impl(bundle_id: *const c_char) -> i32 {
    let Some(bundle_id) = cstr_opt(bundle_id) else {
        return 0;
    };
    catch_unwind(AssertUnwindSafe(|| {
        i32::from(rules_mac::is_terminal_app(&bundle_id))
    }))
    .unwrap_or(0)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ime_field_classify_mac_impl(
    role: *const c_char,
    subrole: *const c_char,
    placeholder: *const c_char,
    description: *const c_char,
    title: *const c_char,
    identifier: *const c_char,
    secure_input_mode: i32,
    out_role: *mut u32,
    out_secure: *mut u32,
) -> i32 {
    if out_role.is_null() || out_secure.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let snap = AxSnapshot {
        role: cstr_opt(role),
        subrole: cstr_opt(subrole),
        placeholder: cstr_opt(placeholder),
        description: cstr_opt(description),
        title: cstr_opt(title),
        identifier: cstr_opt(identifier),
        secure_input_mode: secure_input_mode != 0,
    };
    let Ok(res) = catch_unwind(AssertUnwindSafe(|| rules_mac::classify(Some(&snap)))) else {
        return IME_ERR_INTERNAL;
    };
    // SAFETY: Đã kiểm non-null cho `out_role` và `out_secure`.
    unsafe {
        *out_role = res.field_role;
        *out_secure = u32::from(res.security == SecurityState::Secure);
    }
    IME_OK
}

pub(crate) fn ime_field_normalize_app_id_mac_impl(
    bundle_id: *const c_char,
    executable_name: *const c_char,
    out: *mut u8,
    cap: usize,
) -> i32 {
    if out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let b = cstr_opt(bundle_id);
    let e = cstr_opt(executable_name);
    let Ok(normalized) = catch_unwind(AssertUnwindSafe(|| {
        rules_mac::normalize_mac_app_id(b.as_deref(), e.as_deref())
    })) else {
        return IME_ERR_INTERNAL;
    };
    write_cstr(&normalized, out, cap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;
    use textvn_strategy::{
        IME_FIELD_ADDRESS_BAR, IME_FIELD_SECURE, IME_FIELD_TERMINAL, IME_STRATEGY_PASSTHROUGH,
        IME_STRATEGY_SELECTION_REPLACE,
    };

    #[test]
    fn sf6_abi_linux_terminal_password_and_unicode_address() {
        assert_eq!(ime_field_is_terminal_linux_impl(std::ptr::null()), 0);
        let gnome_console = CString::new("org.gnome.Console").unwrap();
        let footage = CString::new("footage-editor").unwrap();
        assert_eq!(ime_field_is_terminal_linux_impl(gnome_console.as_ptr()), 1);
        assert_eq!(ime_field_is_terminal_linux_impl(footage.as_ptr()), 0);

        let mut role = 0u32;
        let mut secure = 0u32;
        let mut hint = -1i64;
        assert_eq!(
            ime_field_classify_linux_impl(
                std::ptr::null(),
                std::ptr::null(),
                0,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                &mut secure,
                &mut hint,
            ),
            IME_ERR_INVALID_ARG
        );

        let app = CString::new("firefox").unwrap();
        let entry = CString::new("entry").unwrap();
        let name = CString::new("Thanh Địa chỉ").unwrap();
        assert_eq!(
            ime_field_classify_linux_impl(
                app.as_ptr(),
                entry.as_ptr(),
                0,
                name.as_ptr(),
                std::ptr::null(),
                &mut role,
                &mut secure,
                &mut hint,
            ),
            IME_OK
        );
        assert_eq!(role, IME_FIELD_ADDRESS_BAR);
        assert_eq!(secure, 0);
        assert_eq!(hint, IME_STRATEGY_SELECTION_REPLACE);

        assert_eq!(
            ime_field_classify_linux_impl(
                app.as_ptr(),
                entry.as_ptr(),
                0x1,
                name.as_ptr(),
                std::ptr::null(),
                &mut role,
                &mut secure,
                &mut hint,
            ),
            IME_OK
        );
        assert_eq!(role, IME_FIELD_SECURE);
        assert_eq!(secure, 1);
        assert_eq!(hint, IME_STRATEGY_PASSTHROUGH);
    }

    #[test]
    fn sf6_abi_macos_terminal_classify_and_normalize() {
        assert_eq!(ime_field_is_terminal_mac_impl(std::ptr::null()), 0);
        let ghostty = CString::new("com.mitchellh.ghostty").unwrap();
        let safari = CString::new("com.apple.Safari").unwrap();
        assert_eq!(ime_field_is_terminal_mac_impl(ghostty.as_ptr()), 1);
        assert_eq!(ime_field_is_terminal_mac_impl(safari.as_ptr()), 0);

        let ax_tf = CString::new("AXTextField").unwrap();
        let ph = CString::new("Enter URL").unwrap();
        let mut role = 0u32;
        let mut secure = 1u32;
        assert_eq!(
            ime_field_classify_mac_impl(
                ax_tf.as_ptr(),
                std::ptr::null(),
                ph.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                &mut role,
                &mut secure,
            ),
            IME_OK
        );
        assert_eq!(role, IME_FIELD_ADDRESS_BAR);
        assert_eq!(secure, 0);

        let ax_ta = CString::new("AXTextArea").unwrap();
        let id = CString::new("terminal-pane").unwrap();
        assert_eq!(
            ime_field_classify_mac_impl(
                ax_ta.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                id.as_ptr(),
                0,
                &mut role,
                &mut secure,
            ),
            IME_OK
        );
        assert_eq!(role, IME_FIELD_TERMINAL);

        let bundle = CString::new("Com.Google.Chrome").unwrap();
        let mut buf = [0u8; 64];
        let n = ime_field_normalize_app_id_mac_impl(
            bundle.as_ptr(),
            std::ptr::null(),
            buf.as_mut_ptr(),
            buf.len(),
        );
        assert_eq!(n, "com.google.chrome".len() as i32);
        assert_eq!(
            std::str::from_utf8(&buf[..n as usize]).unwrap(),
            "com.google.chrome"
        );

        let mut tiny = [0u8; 4];
        assert_eq!(
            ime_field_normalize_app_id_mac_impl(
                bundle.as_ptr(),
                std::ptr::null(),
                tiny.as_mut_ptr(),
                tiny.len(),
            ),
            IME_ERR_BUFFER
        );
    }
}
