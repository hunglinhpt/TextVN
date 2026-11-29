// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-10 (P0-6 §6 bước 4, G22): C ABI của bộ so shadow MỘT nguồn `textvn_session::shadow` — macOS
//! (IMK) dùng qua Swift, Linux có thể chuyển `lc_engine_shadow` sang sau. Không I/O, không đồng hồ:
//! adapter đưa `now_ms`, nhận mặt nạ trường lệch và tự ghi TÊN trường (G8: không bao giờ chữ).

use std::ffi::{c_char, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::slice;

use textvn_session::shadow::{EngineShadow, Legacy, Route, ShadowPolicy};

use crate::{IME_ERR_INTERNAL, IME_ERR_INVALID_ARG, IME_OK};

/// Bóng session (opaque).
#[allow(non_camel_case_types)]
pub struct ime_shadow(EngineShadow);

pub const IME_SHADOW_POLICY_TSF: u32 = 0;
pub const IME_SHADOW_POLICY_LINUX: u32 = 1;
pub const IME_SHADOW_POLICY_IMK: u32 = 2;

pub const IME_SHADOW_ROUTE_FEED: u32 = 0;
pub const IME_SHADOW_ROUTE_FEED_RESYNC: u32 = 1;
pub const IME_SHADOW_ROUTE_SKIP: u32 = 2;
pub const IME_SHADOW_ROUTE_RESYNC: u32 = 3;

pub const IME_SHADOW_F_EATEN: u32 = textvn_session::shadow::F_EATEN;
pub const IME_SHADOW_F_DELETE: u32 = textvn_session::shadow::F_DELETE;
pub const IME_SHADOW_F_COMMIT: u32 = textvn_session::shadow::F_COMMIT;
pub const IME_SHADOW_F_PREEDIT: u32 = textvn_session::shadow::F_PREEDIT;
pub const IME_SHADOW_F_MODE: u32 = textvn_session::shadow::F_MODE;
pub const IME_SHADOW_F_GHOST: u32 = textvn_session::shadow::F_GHOST;
pub const IME_SHADOW_F_ASSIST: u32 = textvn_session::shadow::F_ASSIST;
/// `ime_shadow_key`: phím không được so (nhánh riêng / resync).
pub const IME_SHADOW_NOT_COMPARED: i32 = -100;

fn guard<T>(f: impl FnOnce() -> T, fallback: T) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(fallback)
}

unsafe fn bytes<'a>(p: *const u8, len: usize) -> &'a [u8] {
    if p.is_null() || len == 0 {
        &[]
    } else {
        // SAFETY: adapter bảo đảm `p` trỏ `len` byte hợp lệ trong lời gọi.
        unsafe { slice::from_raw_parts(p, len) }
    }
}

fn utf8(b: &[u8]) -> Option<&str> {
    std::str::from_utf8(b).ok()
}

pub(crate) fn new_impl(policy: u32, cfg: *const u8, len: usize, out: *mut *mut ime_shadow) -> i32 {
    if out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let policy = match policy {
        IME_SHADOW_POLICY_TSF => ShadowPolicy::Tsf,
        IME_SHADOW_POLICY_LINUX => ShadowPolicy::Linux,
        IME_SHADOW_POLICY_IMK => ShadowPolicy::Imk,
        _ => return IME_ERR_INVALID_ARG,
    };
    // SAFETY: xem `bytes`.
    let cfg = unsafe { bytes(cfg, len) };
    let made = guard(
        || {
            let json = utf8(cfg).filter(|s| !s.is_empty());
            Some(Box::new(ime_shadow(EngineShadow::new(policy, json))))
        },
        None,
    );
    match made {
        Some(b) => {
            // SAFETY: `out` khác NULL (đã kiểm).
            unsafe { *out = Box::into_raw(b) };
            IME_OK
        }
        None => IME_ERR_INTERNAL,
    }
}

pub(crate) fn free_impl(s: *mut ime_shadow) {
    if !s.is_null() {
        // SAFETY: `s` do `ime_shadow_new` cấp và chưa giải phóng.
        drop(unsafe { Box::from_raw(s) });
    }
}

fn with(s: *mut ime_shadow, f: impl FnOnce(&mut EngineShadow) -> i32) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: `s` do `ime_shadow_new` cấp; adapter gọi trên một luồng.
    let sh = unsafe { &mut (*s).0 };
    guard(|| f(sh), IME_ERR_INTERNAL)
}

pub(crate) fn reload_config_impl(s: *mut ime_shadow, cfg: *const u8, len: usize) -> i32 {
    // SAFETY: xem `bytes`.
    let cfg = unsafe { bytes(cfg, len) };
    with(s, |sh| {
        if let Some(j) = utf8(cfg) {
            sh.reload_config(j);
        }
        IME_OK
    })
}

pub(crate) fn begin_impl(s: *mut ime_shadow, vi_on: i32, now_ms: u64) -> i32 {
    with(s, |sh| {
        sh.set_now_ms(now_ms);
        sh.begin(vi_on != 0);
        IME_OK
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn set_context_impl(
    s: *mut ime_shadow,
    secure: i32,
    role: u32,
    caps: u32,
    hint: i64,
    app_id: *const c_char,
    strategy_hint: i64,
    non_preedit: i32,
) -> i32 {
    let app = if app_id.is_null() {
        String::new()
    } else {
        // SAFETY: C string do adapter cấp.
        unsafe { CStr::from_ptr(app_id) }
            .to_string_lossy()
            .into_owned()
    };
    with(s, |sh| {
        sh.set_context(
            secure != 0,
            role,
            caps,
            hint,
            &app,
            strategy_hint,
            non_preedit != 0,
        );
        IME_OK
    })
}

pub(crate) fn note_impl(s: *mut ime_shadow, route: u32) -> i32 {
    let route = match route {
        IME_SHADOW_ROUTE_FEED => Route::Feed,
        IME_SHADOW_ROUTE_FEED_RESYNC => Route::FeedResync,
        IME_SHADOW_ROUTE_SKIP => Route::Skip,
        IME_SHADOW_ROUTE_RESYNC => Route::Resync,
        _ => return IME_ERR_INVALID_ARG,
    };
    with(s, |sh| {
        sh.note(route);
        IME_OK
    })
}

pub(crate) fn legacy_sent_impl(s: *mut ime_shadow, del: u32, text: *const u8, len: usize) -> i32 {
    // SAFETY: xem `bytes`.
    let text = unsafe { bytes(text, len) };
    with(s, |sh| {
        // Chữ không phải UTF-8 hợp lệ ⇒ ghi dạng lossy (vẫn lệch được, không chặn).
        sh.legacy_sent(del, &String::from_utf8_lossy(text));
        IME_OK
    })
}

pub(crate) fn legacy_ghost_impl(
    s: *mut ime_shadow,
    peek: *const u8,
    len: usize,
    gates: u32,
) -> i32 {
    let none = peek.is_null();
    // SAFETY: xem `bytes`.
    let text = unsafe { bytes(peek, len) };
    with(s, |sh| {
        let t = String::from_utf8_lossy(text);
        sh.legacy_ghost((!none).then_some(&*t), gates);
        IME_OK
    })
}

pub(crate) fn resync_impl(s: *mut ime_shadow, only_if_idle: i32, now_ms: u64) -> i32 {
    with(s, |sh| {
        sh.set_now_ms(now_ms);
        if only_if_idle != 0 {
            sh.resync_if_idle();
        } else {
            sh.resync();
        }
        IME_OK
    })
}

pub(crate) fn toolkit_reset_impl(s: *mut ime_shadow, now_ms: u64) -> i32 {
    with(s, |sh| {
        sh.set_now_ms(now_ms);
        sh.toolkit_reset();
        IME_OK
    })
}

pub(crate) fn focus_out_impl(s: *mut ime_shadow) -> i32 {
    with(s, |sh| {
        sh.focus_out();
        IME_OK
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn key_impl(
    s: *mut ime_shadow,
    down: i32,
    vk: u32,
    ch: u32,
    mods: u32,
    now_ms: u64,
    legacy_eaten: i32,
    legacy_preedit: *const u8,
    len: usize,
    legacy_vi_on: i32,
) -> i32 {
    // SAFETY: xem `bytes`.
    let pre = unsafe { bytes(legacy_preedit, len) };
    with(s, |sh| {
        sh.set_now_ms(now_ms);
        let pre = String::from_utf8_lossy(pre);
        let legacy = Legacy {
            eaten: legacy_eaten != 0,
            preedit: &pre,
            vi_on_after: legacy_vi_on != 0,
        };
        let r = if down != 0 {
            sh.key_down(vk, ch, mods, &legacy)
        } else {
            sh.key_up(vk, mods, &legacy)
        };
        r.map_or(IME_SHADOW_NOT_COMPARED, |m| m as i32)
    })
}

pub(crate) fn set_spell_provider_impl(
    s: *mut ime_shadow,
    provider: *const crate::ime_os_spell_v1,
) -> i32 {
    let dict: Option<std::sync::Arc<dyn textvn_assist::dict::Dictionary + Send + Sync>> =
        if provider.is_null() {
            None
        } else {
            // SAFETY: adapter cấp provider hợp lệ trong lời gọi; struct được sao chép.
            let p = unsafe { *provider };
            if p.abi_version != crate::IME_ABI_VERSION {
                return crate::IME_ERR_ABI;
            }
            Some(std::sync::Arc::new(crate::SharedSpellProvider(
                crate::CSpellProvider::new(p),
            )))
        };
    with(s, |sh| {
        sh.set_assist_dictionary(dict);
        IME_OK
    })
}

pub(crate) fn assist_idle_impl(
    s: *mut ime_shadow,
    kinds: *const u32,
    starts: *const u32,
    ends: *const u32,
    n: usize,
) -> i32 {
    if n > 0 && (kinds.is_null() || starts.is_null() || ends.is_null()) {
        return IME_ERR_INVALID_ARG;
    }
    let (k, a, b) = if n == 0 {
        (&[][..], &[][..], &[][..])
    } else {
        // SAFETY: adapter cấp 3 mảng `n` phần tử hợp lệ trong lời gọi.
        unsafe {
            (
                slice::from_raw_parts(kinds, n),
                slice::from_raw_parts(starts, n),
                slice::from_raw_parts(ends, n),
            )
        }
    };
    let legacy: Vec<(textvn_assist::IssueKind, usize, usize)> = (0..n)
        .filter_map(|i| {
            Some((
                crate::issue_kind_from_wire(k[i])?,
                a[i] as usize,
                b[i] as usize,
            ))
        })
        .collect();
    with(s, |sh| {
        sh.assist_idle(&legacy)
            .map_or(IME_SHADOW_NOT_COMPARED, |m| m as i32)
    })
}

pub(crate) fn stats_impl(
    s: *const ime_shadow,
    keys: *mut u32,
    mismatches: *mut u32,
    resyncs: *mut u32,
) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: `s` do `ime_shadow_new` cấp.
    let sh = unsafe { &(*s).0 };
    // SAFETY: con trỏ ra NULL được bỏ qua.
    unsafe {
        if !keys.is_null() {
            *keys = sh.keys;
        }
        if !mismatches.is_null() {
            *mismatches = sh.mismatches;
        }
        if !resyncs.is_null() {
            *resyncs = sh.resyncs;
        }
    }
    IME_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Linux: mỗi key-up được so (chỉ TSF chống trùng); toolkit reset là sự kiện, không phải resync.
    #[test]
    fn sf10_abi_shadow_linux_keyups_and_toolkit_reset() {
        let mut p: *mut ime_shadow = std::ptr::null_mut();
        assert_eq!(
            new_impl(IME_SHADOW_POLICY_LINUX, std::ptr::null(), 0, &mut p),
            IME_OK
        );
        for _ in 0..2 {
            assert_eq!(begin_impl(p, 1, 10), IME_OK);
            let r = key_impl(p, 0, 0x41, 0, 0, 10, 0, std::ptr::null(), 0, 1);
            assert_eq!(r, 0, "key-up Linux phải được so");
        }
        let (mut k, mut rs) = (0, 0);
        assert_eq!(stats_impl(p, &mut k, std::ptr::null_mut(), &mut rs), IME_OK);
        assert_eq!(k, 2);
        assert_eq!(toolkit_reset_impl(p, 20), IME_OK);
        let mut rs2 = 0;
        assert_eq!(
            stats_impl(p, std::ptr::null_mut(), std::ptr::null_mut(), &mut rs2),
            IME_OK
        );
        assert_eq!(rs2, rs, "toolkit reset không tính resync");
        free_impl(p);
    }

    /// Bóng IMK: mã cũ "đúng" (preedit theo engine) ⇒ 0 lệch; mã cũ sai preedit ⇒ mặt nạ PREEDIT.
    #[test]
    fn sf10_abi_shadow_imk_roundtrip() {
        let mut p: *mut ime_shadow = std::ptr::null_mut();
        let cfg = br#"{"config_version":1}"#;
        assert_eq!(
            new_impl(IME_SHADOW_POLICY_IMK, cfg.as_ptr(), cfg.len(), &mut p),
            IME_OK
        );
        let app = std::ffi::CString::new("com.apple.TextEdit").unwrap();
        assert_eq!(
            set_context_impl(p, 0, 0, 0x1, 0, app.as_ptr(), 0, 0),
            IME_OK
        );
        assert_eq!(begin_impl(p, 1, 10), IME_OK);
        // 'a' (VK 0x41) — IMK để app tự chèn chữ thường (forward, không marked) như mã cũ.
        let r = key_impl(p, 1, 0x41, u32::from('a'), 0, 10, 0, b"".as_ptr(), 0, 1);
        assert_eq!(r, 0, "mã cũ đúng ⇒ 0 lệch (mặt nạ {r})");
        assert_eq!(begin_impl(p, 1, 20), IME_OK);
        let r2 = key_impl(p, 1, 0x42, u32::from('b'), 0, 20, 0, b"x".as_ptr(), 1, 1);
        assert!(
            r2 & IME_SHADOW_F_PREEDIT as i32 != 0,
            "preedit sai phải lệch: {r2}"
        );
        let (mut k, mut m, mut rs) = (0, 0, 0);
        assert_eq!(stats_impl(p, &mut k, &mut m, &mut rs), IME_OK);
        assert_eq!(k, 2);
        assert!(m >= 1);
        assert!(rs >= 1, "lệch ⇒ resync");
        // Nhánh riêng: không so.
        assert_eq!(begin_impl(p, 1, 30), IME_OK);
        assert_eq!(note_impl(p, IME_SHADOW_ROUTE_SKIP), IME_OK);
        assert_eq!(
            key_impl(p, 1, 0x41, u32::from('a'), 0, 30, 0, b"".as_ptr(), 0, 1),
            IME_SHADOW_NOT_COMPARED
        );
        assert_eq!(note_impl(p, 99), IME_ERR_INVALID_ARG);
        free_impl(p);
        assert_eq!(
            new_impl(7, std::ptr::null(), 0, &mut p),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(begin_impl(std::ptr::null_mut(), 1, 0), IME_ERR_INVALID_ARG);
    }
}
