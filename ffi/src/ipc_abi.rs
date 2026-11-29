// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-6 phần 2 — C ABI `ime_ipc_resolve_*_socket_path` dùng chung (`textvn-ipc::client`).
//!
//! Thay logic chọn đường dẫn socket viết lặp ở `adapters/linux-common/src/ipc_client.c`
//! và `adapters/macos-imk/Sources/IMKLib/IpcClient.swift` bằng MỘT nguồn trong Rust (G22, C9).

use std::ffi::{c_char, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};

use textvn_ipc::client::{resolve_linux_socket_path, resolve_macos_socket_path};

use crate::field_detect_abi::write_cstr;
use crate::{IME_ERR_INTERNAL, IME_ERR_INVALID_ARG};

fn cstr_opt(p: *const c_char) -> Option<String> {
    if p.is_null() {
        return None;
    }
    // SAFETY: Caller C/Swift đảm bảo chuỗi kết thúc NUL hợp lệ trong suốt lời gọi.
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy();
    Some(s.into_owned())
}

pub(crate) fn ime_ipc_resolve_linux_socket_path_impl(
    custom_path: *const c_char,
    xdg_runtime_dir: *const c_char,
    xdg_config_home: *const c_char,
    home: *const c_char,
    uid: u32,
    out: *mut u8,
    cap: usize,
) -> i32 {
    if out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let c = cstr_opt(custom_path);
    let rt = cstr_opt(xdg_runtime_dir);
    let cfg = cstr_opt(xdg_config_home);
    let h = cstr_opt(home);
    let Ok(resolved) = catch_unwind(AssertUnwindSafe(|| {
        resolve_linux_socket_path(
            c.as_deref(),
            rt.as_deref(),
            cfg.as_deref(),
            h.as_deref(),
            uid,
        )
    })) else {
        return IME_ERR_INTERNAL;
    };
    write_cstr(&resolved, out, cap)
}

pub(crate) fn ime_ipc_resolve_macos_socket_path_impl(
    custom_path: *const c_char,
    home: *const c_char,
    out: *mut u8,
    cap: usize,
) -> i32 {
    if out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let c = cstr_opt(custom_path);
    let h = cstr_opt(home);
    let Ok(resolved) = catch_unwind(AssertUnwindSafe(|| {
        resolve_macos_socket_path(c.as_deref(), h.as_deref())
    })) else {
        return IME_ERR_INTERNAL;
    };
    match resolved {
        Some(path) => write_cstr(&path, out, cap),
        None => {
            // SAFETY: `out != NULL` và `cap > 0`.
            unsafe { *out = 0 };
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_abi::IME_ERR_BUFFER;
    use std::ffi::CString;

    #[test]
    fn sf6_ipc_abi_linux_and_macos_paths() {
        let mut buf = [0u8; 256];
        let rel = CString::new("relative/cfg").unwrap();
        let n = ime_ipc_resolve_linux_socket_path_impl(
            std::ptr::null(),
            std::ptr::null(),
            rel.as_ptr(),
            std::ptr::null(),
            1000,
            buf.as_mut_ptr(),
            buf.len(),
        );
        assert!(n > 0);
        assert_eq!(
            std::str::from_utf8(&buf[..n as usize]).unwrap(),
            "/tmp/textvn-1000/ipc.sock"
        );

        let rt = CString::new("/run/user/1000").unwrap();
        let n2 = ime_ipc_resolve_linux_socket_path_impl(
            std::ptr::null(),
            rt.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1000,
            buf.as_mut_ptr(),
            buf.len(),
        );
        assert_eq!(
            std::str::from_utf8(&buf[..n2 as usize]).unwrap(),
            "/run/user/1000/TextVN/ipc.sock"
        );

        let home = CString::new("/Users/dev").unwrap();
        let n3 = ime_ipc_resolve_macos_socket_path_impl(
            std::ptr::null(),
            home.as_ptr(),
            buf.as_mut_ptr(),
            buf.len(),
        );
        assert_eq!(
            std::str::from_utf8(&buf[..n3 as usize]).unwrap(),
            "/Users/dev/Library/Application Support/TextVN/ipc.sock"
        );

        assert_eq!(
            ime_ipc_resolve_macos_socket_path_impl(
                std::ptr::null(),
                std::ptr::null(),
                buf.as_mut_ptr(),
                buf.len(),
            ),
            0
        );

        let mut tiny = [0u8; 8];
        assert_eq!(
            ime_ipc_resolve_macos_socket_path_impl(
                std::ptr::null(),
                home.as_ptr(),
                tiny.as_mut_ptr(),
                tiny.len(),
            ),
            IME_ERR_BUFFER
        );
    }
}
