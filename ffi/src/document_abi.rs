// SPDX-License-Identifier: GPL-3.0-or-later
//! SEL-1 (P0-9 §3 / G22): C ABI `ime_document_*` cho toàn văn bản bôi đen (macOS NSServices /
//! SwiftUI, Windows Explorer / UIA, Linux GTK/Qt/IBus/Fcitx5). Không callback, không log chữ (G8),
//! bọc `catch_unwind` ở mọi entry (P0-2 §5).

use std::ffi::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::slice;

use textvn_session::{
    document_check_with, DocumentPolicy, DocumentReport, DocumentStatus, DOCUMENT_MAX_CHARS,
};

use crate::{
    builtin_dict, copy_str_to_c_buf, ime_instance, ime_os_spell_v1, map_issue_kind, CSpellProvider,
    IME_ABI_VERSION, IME_ERR_ABI, IME_ERR_BUFFER, IME_ERR_INTERNAL, IME_ERR_INVALID_ARG,
    IME_ERR_STALE_SELECTION, IME_OK,
};

/// Phiên bản ABI tài liệu toàn văn bản (P0-9 SEL-1).
pub const IME_DOCUMENT_ABI_VERSION: u32 = 1;
/// Trần cứng số ký tự Unicode mỗi lần kiểm toàn văn bản.
pub const IME_DOCUMENT_MAX_CHARS: usize = DOCUMENT_MAX_CHARS;

/// Cờ `ime_document_policy_v1.flags`.
pub const IME_DOC_FLAG_AUTO_CAPITALIZE: u32 = 0x01;
pub const IME_DOC_FLAG_FRAGMENT_START: u32 = 0x02;
pub const IME_DOC_FLAG_INCLUDE_SUGGESTIONS: u32 = 0x04;

/// Trạng thái trả về ở `*out_status` của `ime_document_report_summary`.
pub const IME_DOC_STATUS_OK: u32 = 0;
pub const IME_DOC_STATUS_TOO_LONG: u32 = 1;

/// Chính sách kiểm tra văn bản từ caller C/Swift.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub struct ime_document_policy_v1 {
    pub abi_version: u32,
    pub flags: u32,
    pub max_chars: u32,
}

/// Siêu dữ liệu một mục lỗi/sửa (offset đồng nhất byte / char / UTF-16).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub struct ime_document_edit_v1 {
    pub abi_version: u32,
    pub kind: u32,
    pub confidence: u32,
    pub auto_fixable: u32,
    pub has_replacement: u32,
    pub byte_start: u32,
    pub byte_end: u32,
    pub char_start: u32,
    pub char_end: u32,
    pub utf16_start: u32,
    pub utf16_end: u32,
    pub orig_len: u32,
    pub repl_len: u32,
    pub msg_len: u32,
}

/// Handle opaque chứa báo cáo kiểm toàn văn bản (`ime_document_report_free` để giải phóng).
#[allow(non_camel_case_types)]
pub struct ime_document_report {
    original: String,
    report: DocumentReport,
}

unsafe fn borrow_utf8<'a>(ptr: *const u8, len: usize) -> Option<&'a str> {
    if ptr.is_null() {
        return (len == 0).then_some("");
    }
    std::str::from_utf8(unsafe { slice::from_raw_parts(ptr, len) }).ok()
}

pub(crate) fn ime_document_check_v1_impl(
    text_utf8: *const u8,
    text_len: usize,
    policy: *const ime_document_policy_v1,
    provider: *const ime_os_spell_v1,
    inst: *const ime_instance,
    out_report: *mut *mut ime_document_report,
) -> i32 {
    if out_report.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    unsafe { *out_report = std::ptr::null_mut() };

    let Some(text) = (unsafe { borrow_utf8(text_utf8, text_len) }) else {
        return IME_ERR_INVALID_ARG;
    };

    let doc_policy = if policy.is_null() {
        DocumentPolicy::default()
    } else {
        let p = unsafe { &*policy };
        if p.abi_version != IME_DOCUMENT_ABI_VERSION {
            return IME_ERR_ABI;
        }
        DocumentPolicy {
            auto_capitalize: p.flags & IME_DOC_FLAG_AUTO_CAPITALIZE != 0,
            fragment_start: p.flags & IME_DOC_FLAG_FRAGMENT_START != 0,
            include_suggestions: p.flags & IME_DOC_FLAG_INCLUDE_SUGGESTIONS != 0,
            max_chars: if p.max_chars == 0 {
                IME_DOCUMENT_MAX_CHARS
            } else {
                (p.max_chars as usize).min(IME_DOCUMENT_MAX_CHARS)
            },
            personal_corrections: Vec::new(),
        }
    };

    let raw_provider = if !provider.is_null() {
        let p = unsafe { *provider };
        if p.abi_version != IME_ABI_VERSION {
            return IME_ERR_ABI;
        }
        Some(CSpellProvider::new(p))
    } else if !inst.is_null() {
        unsafe { (&*inst).spell_provider.map(CSpellProvider::new) }
    } else {
        None
    };

    match catch_unwind(AssertUnwindSafe(|| {
        let mut pol = doc_policy;
        if !inst.is_null() {
            pol.personal_corrections = unsafe { (&*inst).engine.options_style_corrections() };
        }
        let report = match raw_provider {
            Some(ref p) => document_check_with(text, &pol, p),
            None => document_check_with(text, &pol, builtin_dict()),
        };
        let original = if report.status == DocumentStatus::TooLong {
            String::new()
        } else {
            text.to_owned()
        };
        Box::into_raw(Box::new(ime_document_report { original, report }))
    })) {
        Ok(ptr) => {
            unsafe { *out_report = ptr };
            IME_OK
        }
        Err(_) => IME_ERR_INTERNAL,
    }
}

pub(crate) fn ime_document_report_free_impl(report: *mut ime_document_report) {
    if report.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(report)) }));
}

pub(crate) fn ime_document_report_summary_impl(
    report: *const ime_document_report,
    out_status: *mut u32,
    out_total_chars: *mut u32,
    out_edit_count: *mut u32,
) -> i32 {
    if report.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let r = unsafe { &*report };
    match catch_unwind(AssertUnwindSafe(|| {
        if !out_status.is_null() {
            unsafe {
                *out_status = match r.report.status {
                    DocumentStatus::Ok => IME_DOC_STATUS_OK,
                    DocumentStatus::TooLong => IME_DOC_STATUS_TOO_LONG,
                };
            }
        }
        if !out_total_chars.is_null() {
            unsafe {
                *out_total_chars = u32::try_from(r.report.total_chars).unwrap_or(u32::MAX);
            }
        }
        if !out_edit_count.is_null() {
            unsafe {
                *out_edit_count = u32::try_from(r.report.edits.len()).unwrap_or(u32::MAX);
            }
        }
    })) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ime_document_report_get_edit_impl(
    report: *const ime_document_report,
    index: usize,
    out_meta: *mut ime_document_edit_v1,
    orig_buf: *mut c_char,
    orig_cap: usize,
    repl_buf: *mut c_char,
    repl_cap: usize,
    msg_buf: *mut c_char,
    msg_cap: usize,
) -> i32 {
    if report.is_null() || out_meta.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let r = unsafe { &*report };
    let meta = unsafe { &mut *out_meta };
    if meta.abi_version != IME_DOCUMENT_ABI_VERSION {
        return IME_ERR_ABI;
    }
    let Some(edit) = r.report.edits.get(index) else {
        return IME_ERR_INVALID_ARG;
    };

    match catch_unwind(AssertUnwindSafe(|| {
        let repl_str = edit.replacement.as_deref().unwrap_or("");
        *meta = ime_document_edit_v1 {
            abi_version: IME_DOCUMENT_ABI_VERSION,
            kind: map_issue_kind(edit.kind),
            confidence: u32::from(edit.confidence),
            auto_fixable: u32::from(edit.auto_fixable),
            has_replacement: u32::from(edit.replacement.is_some()),
            byte_start: u32::try_from(edit.byte_start).unwrap_or(u32::MAX),
            byte_end: u32::try_from(edit.byte_end).unwrap_or(u32::MAX),
            char_start: u32::try_from(edit.char_start).unwrap_or(u32::MAX),
            char_end: u32::try_from(edit.char_end).unwrap_or(u32::MAX),
            utf16_start: u32::try_from(edit.utf16_start).unwrap_or(u32::MAX),
            utf16_end: u32::try_from(edit.utf16_end).unwrap_or(u32::MAX),
            orig_len: u32::try_from(edit.original.len()).unwrap_or(u32::MAX),
            repl_len: u32::try_from(repl_str.len()).unwrap_or(u32::MAX),
            msg_len: u32::try_from(edit.message.len()).unwrap_or(u32::MAX),
        };
        if !orig_buf.is_null() && orig_cap > 0 {
            let dst = unsafe { slice::from_raw_parts_mut(orig_buf, orig_cap) };
            copy_str_to_c_buf(&edit.original, dst);
        }
        if !repl_buf.is_null() && repl_cap > 0 {
            let dst = unsafe { slice::from_raw_parts_mut(repl_buf, repl_cap) };
            copy_str_to_c_buf(repl_str, dst);
        }
        if !msg_buf.is_null() && msg_cap > 0 {
            let dst = unsafe { slice::from_raw_parts_mut(msg_buf, msg_cap) };
            copy_str_to_c_buf(&edit.message, dst);
        }
    })) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

pub(crate) fn ime_document_report_apply_impl(
    report: *const ime_document_report,
    selected_flags: *const u8,
    selected_len: usize,
    safe_only: i32,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> i32 {
    if report.is_null() || out_len.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    if selected_flags.is_null() && selected_len > 0 {
        return IME_ERR_INVALID_ARG;
    }
    let r = unsafe { &*report };
    if r.report.status == DocumentStatus::TooLong {
        return IME_ERR_INVALID_ARG;
    }
    let flags_slice = if selected_flags.is_null() {
        &[]
    } else {
        unsafe { slice::from_raw_parts(selected_flags, selected_len) }
    };

    match catch_unwind(AssertUnwindSafe(|| {
        let applied = if safe_only != 0 {
            textvn_session::document_apply_safe(&r.original, &r.report)
                .unwrap_or_else(|| r.original.clone())
        } else if flags_slice.is_empty() && selected_flags.is_null() {
            r.report.apply_all_fixable(&r.original)
        } else {
            let sel: Vec<bool> = flags_slice.iter().map(|&b| b != 0).collect();
            r.report.apply_selected(&r.original, &sel)
        };
        let bytes = applied.as_bytes();
        unsafe { *out_len = bytes.len() };
        if out_buf.is_null() || out_cap < bytes.len() {
            return IME_ERR_BUFFER;
        }
        let dst = unsafe { slice::from_raw_parts_mut(out_buf, out_cap) };
        dst[..bytes.len()].copy_from_slice(bytes);
        IME_OK
    })) {
        Ok(rc) => rc,
        Err(_) => IME_ERR_INTERNAL,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ime_document_report_apply_checked_impl(
    report: *const ime_document_report,
    current_utf8: *const u8,
    current_len: usize,
    selected_flags: *const u8,
    selected_len: usize,
    safe_only: i32,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    out_fixes_applied: *mut u64,
) -> i32 {
    if !out_fixes_applied.is_null() {
        unsafe { *out_fixes_applied = 0 };
    }
    if report.is_null() || out_len.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    if selected_flags.is_null() && selected_len > 0 {
        return IME_ERR_INVALID_ARG;
    }
    let Some(current) = (unsafe { borrow_utf8(current_utf8, current_len) }) else {
        return IME_ERR_INVALID_ARG;
    };
    let r = unsafe { &*report };
    if r.report.status == DocumentStatus::TooLong {
        return IME_ERR_INVALID_ARG;
    }
    let flags_slice = if selected_flags.is_null() {
        &[]
    } else {
        unsafe { slice::from_raw_parts(selected_flags, selected_len) }
    };

    match catch_unwind(AssertUnwindSafe(|| {
        let sel: Vec<bool> = if safe_only != 0 {
            r.report
                .edits
                .iter()
                .map(|e| e.auto_fixable && e.replacement.is_some())
                .collect()
        } else if flags_slice.is_empty() && selected_flags.is_null() {
            r.report
                .edits
                .iter()
                .map(|e| e.replacement.is_some())
                .collect()
        } else {
            flags_slice.iter().map(|&b| b != 0).collect()
        };

        let (applied, fixes) =
            match textvn_session::apply_checked_with_mask(&r.original, &r.report, current, &sel) {
                Ok(res) => (res.text, res.fixes_applied),
                Err(textvn_session::ApplyPreviewError::StaleSelection) => {
                    return IME_ERR_STALE_SELECTION;
                }
                Err(textvn_session::ApplyPreviewError::TooLong) => {
                    return IME_ERR_INVALID_ARG;
                }
                Err(textvn_session::ApplyPreviewError::NothingSelected) => (r.original.clone(), 0),
            };

        if !out_fixes_applied.is_null() {
            unsafe { *out_fixes_applied = fixes };
        }
        let bytes = applied.as_bytes();
        unsafe { *out_len = bytes.len() };
        if out_buf.is_null() || out_cap < bytes.len() {
            return IME_ERR_BUFFER;
        }
        let dst = unsafe { slice::from_raw_parts_mut(out_buf, out_cap) };
        dst[..bytes.len()].copy_from_slice(bytes);
        IME_OK
    })) {
        Ok(rc) => rc,
        Err(_) => IME_ERR_INTERNAL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ime_document_check_v1, ime_document_report_apply, ime_document_report_free,
        ime_document_report_get_edit, ime_document_report_summary, IME_ASSIST_KIND_SPELLING,
    };

    /// SEL-5b: đúng chuỗi lệnh `lc_document_fix_selection_counted` (Linux) dùng — check với chính sách vùng
    /// chọn rồi `ime_document_report_apply_checked(safe_only=1)` — trả đúng số lỗi thực áp (dương 2, âm
    /// mơ hồ 0, biên vùng chọn đổi ⇒ STALE + 0).
    #[test]
    fn sel5b_apply_checked_tra_so_loi_cho_linux() {
        let pol = ime_document_policy_v1 {
            abi_version: IME_DOCUMENT_ABI_VERSION,
            flags: IME_DOC_FLAG_FRAGMENT_START
                | IME_DOC_FLAG_INCLUDE_SUGGESTIONS
                | IME_DOC_FLAG_AUTO_CAPITALIZE,
            max_chars: 0,
        };
        let check = |text: &str| {
            let mut rpt: *mut ime_document_report = std::ptr::null_mut();
            assert_eq!(
                crate::ime_document_check_v1(
                    text.as_ptr(),
                    text.len(),
                    &pol,
                    std::ptr::null(),
                    std::ptr::null(),
                    &mut rpt
                ),
                IME_OK
            );
            rpt
        };
        let apply = |rpt, current: &str| {
            let mut buf = vec![0u8; 256];
            let (mut len, mut fixes) = (0usize, 999u64);
            let rc = crate::ime_document_report_apply_checked(
                rpt,
                current.as_ptr(),
                current.len(),
                std::ptr::null(),
                0,
                1,
                buf.as_mut_ptr(),
                buf.len(),
                &mut len,
                &mut fixes,
            );
            buf.truncate(len);
            (rc, String::from_utf8(buf).unwrap_or_default(), fixes)
        };
        // Dương: lặp từ + dấu cách trước dấu chấm ⇒ 2 lỗi an toàn.
        let doc = "tôi tôi đi học .";
        let rpt = check(doc);
        let (rc, out, fixes) = apply(rpt, doc);
        assert_eq!((rc, out.as_str(), fixes), (IME_OK, "tôi đi học.", 2));
        // Biên: vùng chọn đổi lúc xem trước ⇒ STALE, không áp, 0 lỗi.
        let (rc, _, fixes) = apply(rpt, "tôi tôi đi học");
        assert_eq!((rc, fixes), (crate::IME_ERR_STALE_SELECTION, 0));
        ime_document_report_free(rpt);
        // Âm: chỉ có gợi ý mơ hồ (dấu phẩy cuối) ⇒ an toàn không áp gì ⇒ 0 lỗi.
        let amb = "Tôi đi học,";
        let rpt = check(amb);
        let (rc, out, fixes) = apply(rpt, amb);
        assert_eq!((rc, out.as_str(), fixes), (IME_OK, amb, 0));
        ime_document_report_free(rpt);
    }

    unsafe extern "C" fn test_spell_contains(
        _ctx: *mut std::ffi::c_void,
        word_utf8: *const c_char,
        byte_len: u32,
    ) -> i32 {
        let bytes = unsafe { slice::from_raw_parts(word_utf8.cast::<u8>(), byte_len as usize) };
        let s = std::str::from_utf8(bytes).unwrap_or("");
        i32::from(s == "Tôi" || s == "tôi")
    }

    #[test]
    fn sel1_abi_check_get_edit_and_two_step_apply() {
        let doc = "😀 Tôi tôi đi học .\nhôm nay  vui.";
        let pol = ime_document_policy_v1 {
            abi_version: IME_DOCUMENT_ABI_VERSION,
            flags: IME_DOC_FLAG_INCLUDE_SUGGESTIONS,
            max_chars: 0,
        };
        let mut rpt: *mut ime_document_report = std::ptr::null_mut();
        assert_eq!(
            ime_document_check_v1(
                doc.as_ptr(),
                doc.len(),
                &pol,
                std::ptr::null(),
                std::ptr::null(),
                &mut rpt,
            ),
            IME_OK
        );
        assert!(!rpt.is_null());

        let (mut st, mut chars, mut cnt) = (99u32, 0u32, 0u32);
        assert_eq!(
            ime_document_report_summary(rpt, &mut st, &mut chars, &mut cnt),
            IME_OK
        );
        assert_eq!(st, IME_DOC_STATUS_OK);
        assert_eq!(chars as usize, doc.chars().count());
        assert!(cnt >= 2, "expected multiple edits: {cnt}");

        // Verify emoji UTF-16 offset (+2 for 😀 before space + text).
        let mut meta = ime_document_edit_v1 {
            abi_version: IME_DOCUMENT_ABI_VERSION,
            ..Default::default()
        };
        let mut orig = [0 as c_char; 64];
        let mut repl = [0 as c_char; 64];
        let mut msg = [0 as c_char; 128];
        assert_eq!(
            ime_document_report_get_edit(
                rpt,
                0,
                &mut meta,
                orig.as_mut_ptr(),
                orig.len(),
                repl.as_mut_ptr(),
                repl.len(),
                msg.as_mut_ptr(),
                msg.len(),
            ),
            IME_OK
        );
        // First char is '😀' (4 bytes, 2 UTF-16 units) + ' ' (1 byte, 1 UTF-16 unit).
        assert!(meta.utf16_start >= 3 && meta.byte_start >= 5);

        // Step 1 size query with NULL buffer -> IME_ERR_BUFFER + exact needed byte len.
        let mut need = 0usize;
        assert_eq!(
            ime_document_report_apply(
                rpt,
                std::ptr::null(),
                0,
                1,
                std::ptr::null_mut(),
                0,
                &mut need
            ),
            IME_ERR_BUFFER
        );
        let mut buf = vec![0u8; need];
        let mut written = 0usize;
        assert_eq!(
            ime_document_report_apply(
                rpt,
                std::ptr::null(),
                0,
                1,
                buf.as_mut_ptr(),
                buf.len(),
                &mut written,
            ),
            IME_OK
        );
        assert_eq!(written, need);
        let fixed = std::str::from_utf8(&buf[..written]).unwrap();
        assert_eq!(fixed, "😀 Tôi đi học.\nHôm nay vui.");

        // Partial selection: only apply first edit ("tôi tôi" -> "tôi").
        let sel = [1u8];
        let mut part_buf = vec![0u8; 64];
        let mut part_len = 0usize;
        assert_eq!(
            ime_document_report_apply(
                rpt,
                sel.as_ptr(),
                sel.len(),
                0,
                part_buf.as_mut_ptr(),
                part_buf.len(),
                &mut part_len,
            ),
            IME_OK
        );
        assert_eq!(
            std::str::from_utf8(&part_buf[..part_len]).unwrap(),
            "😀 Tôi đi học .\nhôm nay  vui."
        );

        ime_document_report_free(rpt);
        ime_document_report_free(std::ptr::null_mut());
    }

    #[test]
    fn sel1_abi_rejects_bad_args_and_handles_too_long_and_os_spell() {
        let mut rpt: *mut ime_document_report = std::ptr::null_mut();
        assert_eq!(
            ime_document_check_v1(
                std::ptr::null(),
                0,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
            ),
            IME_ERR_INVALID_ARG
        );
        let bad_utf8 = [0xffu8, 0xfe];
        assert_eq!(
            ime_document_check_v1(
                bad_utf8.as_ptr(),
                bad_utf8.len(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                &mut rpt,
            ),
            IME_ERR_INVALID_ARG
        );
        let bad_pol = ime_document_policy_v1 {
            abi_version: 99,
            flags: 0,
            max_chars: 0,
        };
        assert_eq!(
            ime_document_check_v1(
                b"".as_ptr(),
                0,
                &bad_pol,
                std::ptr::null(),
                std::ptr::null(),
                &mut rpt,
            ),
            IME_ERR_ABI
        );

        // Boundary: TooLong via max_chars=5.
        let pol_short = ime_document_policy_v1 {
            abi_version: IME_DOCUMENT_ABI_VERSION,
            flags: IME_DOC_FLAG_INCLUDE_SUGGESTIONS,
            max_chars: 5,
        };
        let txt = "Tôi đi học";
        assert_eq!(
            ime_document_check_v1(
                txt.as_ptr(),
                txt.len(),
                &pol_short,
                std::ptr::null(),
                std::ptr::null(),
                &mut rpt,
            ),
            IME_OK
        );
        let (mut st, mut chars, mut cnt) = (0u32, 0u32, 99u32);
        assert_eq!(
            ime_document_report_summary(rpt, &mut st, &mut chars, &mut cnt),
            IME_OK
        );
        assert_eq!(
            (st, chars as usize, cnt),
            (IME_DOC_STATUS_TOO_LONG, txt.chars().count(), 0)
        );
        // Out-of-bounds edit index & bad meta abi_version.
        let mut bad_meta = ime_document_edit_v1 {
            abi_version: 99,
            ..Default::default()
        };
        assert_eq!(
            ime_document_report_get_edit(
                rpt,
                0,
                &mut bad_meta,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                0,
            ),
            IME_ERR_ABI
        );
        bad_meta.abi_version = IME_DOCUMENT_ABI_VERSION;
        assert_eq!(
            ime_document_report_get_edit(
                rpt,
                0,
                &mut bad_meta,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                0,
            ),
            IME_ERR_INVALID_ARG
        );
        let mut dummy_len = 0usize;
        assert_eq!(
            ime_document_report_apply(
                rpt,
                std::ptr::null(),
                0,
                1,
                std::ptr::null_mut(),
                0,
                &mut dummy_len,
            ),
            IME_ERR_INVALID_ARG
        );
        ime_document_report_free(rpt);

        // OS spell provider detects unknown Vietnamese word.
        let prov = ime_os_spell_v1 {
            abi_version: IME_ABI_VERSION,
            contains: Some(test_spell_contains),
            suggest: None,
            ctx: std::ptr::null_mut(),
        };
        let sample = "Tôi quẫn.";
        assert_eq!(
            ime_document_check_v1(
                sample.as_ptr(),
                sample.len(),
                std::ptr::null(),
                &prov,
                std::ptr::null(),
                &mut rpt,
            ),
            IME_OK
        );
        assert_eq!(
            ime_document_report_summary(rpt, &mut st, &mut chars, &mut cnt),
            IME_OK
        );
        assert!(cnt >= 1);
        let mut meta = ime_document_edit_v1 {
            abi_version: IME_DOCUMENT_ABI_VERSION,
            ..Default::default()
        };
        assert_eq!(
            ime_document_report_get_edit(
                rpt,
                0,
                &mut meta,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                0,
            ),
            IME_OK
        );
        assert_eq!(meta.kind, IME_ASSIST_KIND_SPELLING);
        ime_document_report_free(rpt);
    }

    #[test]
    fn sel5_abi_checked_apply_enforces_d12_and_counts_fixes() {
        let doc = "😀 Tôi tôi đi học .";
        let pol = ime_document_policy_v1 {
            abi_version: IME_DOCUMENT_ABI_VERSION,
            flags: IME_DOC_FLAG_INCLUDE_SUGGESTIONS,
            max_chars: 0,
        };
        let mut rpt: *mut ime_document_report = std::ptr::null_mut();
        assert_eq!(
            crate::ime_document_check_v1(
                doc.as_ptr(),
                doc.len(),
                &pol,
                std::ptr::null(),
                std::ptr::null(),
                &mut rpt,
            ),
            IME_OK
        );

        // Âm (D12): vùng chọn hiện tại khác bản gốc -> IME_ERR_STALE_SELECTION, fixes = 0.
        let stale = "😀 Tôi tôi đi chơi .";
        let mut out_len: usize = 0;
        let mut fixes: u64 = 99;
        assert_eq!(
            crate::ime_document_report_apply_checked(
                rpt,
                stale.as_ptr(),
                stale.len(),
                std::ptr::null(),
                0,
                1,
                std::ptr::null_mut(),
                0,
                &mut out_len,
                &mut fixes,
            ),
            IME_ERR_STALE_SELECTION
        );
        assert_eq!(fixes, 0);

        // Dương: cùng vùng chọn gốc, bước 1 hỏi kích thước (IME_ERR_BUFFER) -> bước 2 ghi đầy đủ.
        assert_eq!(
            crate::ime_document_report_apply_checked(
                rpt,
                doc.as_ptr(),
                doc.len(),
                std::ptr::null(),
                0,
                1,
                std::ptr::null_mut(),
                0,
                &mut out_len,
                &mut fixes,
            ),
            IME_ERR_BUFFER
        );
        assert!(fixes >= 1);
        let mut buf = vec![0u8; out_len];
        fixes = 0;
        assert_eq!(
            crate::ime_document_report_apply_checked(
                rpt,
                doc.as_ptr(),
                doc.len(),
                std::ptr::null(),
                0,
                1,
                buf.as_mut_ptr(),
                buf.len(),
                &mut out_len,
                &mut fixes,
            ),
            IME_OK
        );
        let applied = std::str::from_utf8(&buf[..out_len]).unwrap();
        assert_eq!(applied, "😀 Tôi đi học.");
        assert!(fixes >= 2);

        // Biên: chọn cờ toàn 0 -> áp giữ nguyên gốc, fixes = 0.
        let zeros = [0u8; 4];
        let mut buf2 = vec![0u8; doc.len() + 8];
        assert_eq!(
            crate::ime_document_report_apply_checked(
                rpt,
                doc.as_ptr(),
                doc.len(),
                zeros.as_ptr(),
                zeros.len(),
                0,
                buf2.as_mut_ptr(),
                buf2.len(),
                &mut out_len,
                &mut fixes,
            ),
            IME_OK
        );
        assert_eq!(fixes, 0);
        assert_eq!(std::str::from_utf8(&buf2[..out_len]).unwrap(), doc);

        ime_document_report_free(rpt);
    }
}
