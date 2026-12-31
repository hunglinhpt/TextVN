// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn-ffi` — C-ABI v1, **nguồn sự thật duy nhất**: `docs/10-shared/P0-2-engine-ffi-contract.md`.
//!
//! Bất biến (P0-2 §0):
//! 1. Không alloc chéo ranh giới — mọi `*_v1` do caller cấp phát.
//! 2. Không callback từ Rust sang adapter.
//! 3. Fail-open: panic → `IME_OK` + `action=PASS` + `IME_FLAG_ERROR` (ngoại trừ NULL/ABI — lỗi caller).
//! 4. Không network/I/O/global mutable state trong instance.
//! 5. `ime_last_error()` không chứa text người dùng.
//!
//! Panic policy: `catch_unwind` quanh mọi entry (P0-2 §5) — **không** đặt `panic=abort`.
//!
//! `clippy::not_unsafe_ptr_arg_deref`: cố ý allow — các hàm `pub extern "C"` bắt buộc nhận con trỏ
//! thô (header C không có khái niệm `unsafe fn`); mọi entry đều null-check + ABI-check (P0-2 §2).

#![allow(clippy::not_unsafe_ptr_arg_deref)]

/// C API bảng cài đặt — header riêng `textvn_settings.h`, ngoài ABI engine P0-2.
pub mod assist_policy_abi;
pub mod compose_abi;
pub mod document_abi;
pub mod emoji_picker_abi;
pub mod field_detect_abi;
pub mod ghost_abi;
pub mod imk_abi;
pub mod ipc_abi;
pub mod session_abi;
pub mod settings;
pub use assist_policy_abi::*;
pub use compose_abi::*;
pub use document_abi::*;
pub use emoji_picker_abi::*;
pub use ghost_abi::*;
pub use imk_abi::*;
pub use session_abi::*;

use std::ffi::{c_char, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::slice;

use textvn_config::Config;
use textvn_core::{Action, Context, Engine, EngineOptions, KeyEvent, Outcome};
use textvn_strategy::{ResolveInput, Strategy};

/// Hằng modifier — header C gọi là `IME_MOD_*` (`P0-2 §1`).
pub use textvn_core::keymap::{
    MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_FN, MOD_META, MOD_SHIFT, MOD_SUPER,
};
/// OP-007 (P5): bộ chuyển mã vùng bôi đen — adapter (Windows TSF, sau này
/// macOS/Linux) dùng chung, không phải khai báo phụ thuộc `textvn-core`
/// riêng. Hàm thuần logic (S1), không đổi ABI C.
pub use textvn_core::{detect, transcode, Charset, TextCase};
/// Hằng **action** — 1 nguồn sự thật: `core` định nghĩa, header C khai báo `IME_ACTION_*`
/// với cùng giá trị (P0-2 §6). Re-export để adapter Rust, test và fuzz target không
/// phải chép số trần — chép tay là nguồn lệch ABI kinh điển.
pub use textvn_core::{ACTION_COMMIT, ACTION_PASS, ACTION_REPLACE, ACTION_RESTORE};
/// Hằng `field_role` / capability / strategy — header C khai báo đúng tên này
/// (`P0-2 §1`, `P0-3 §2.1`). Nguồn sự thật là crate `textvn-strategy`.
pub use textvn_strategy::{
    IME_CAP_FIELD_DETECT, IME_CAP_INJECT_VK, IME_CAP_PREEDIT, IME_CAP_SELECTION,
    IME_FIELD_ADDRESS_BAR, IME_FIELD_BODY, IME_FIELD_CANDIDATE, IME_FIELD_COMBO, IME_FIELD_EDITBOX,
    IME_FIELD_SEARCH, IME_FIELD_SECURE, IME_FIELD_TERMINAL, IME_FIELD_TEXTAREA, IME_FIELD_UNKNOWN,
    IME_FIELD_WEB, IME_STRATEGY_BACKSPACE_TYPE, IME_STRATEGY_FORWARD_AS_COMMIT,
    IME_STRATEGY_PASSTHROUGH, IME_STRATEGY_PREEDIT, IME_STRATEGY_SELECTION_REPLACE,
};

// ---- hằng số (bản 1-1 với header) ----
pub const IME_ABI_VERSION: u32 = 1;
pub const IME_MAX_TEXT: usize = 64;
pub const IME_MAX_SUGGEST: usize = 8;

pub const IME_OK: i32 = 0;
pub const IME_ERR_INVALID_ARG: i32 = -1;
pub const IME_ERR_CONFIG: i32 = -2;
pub const IME_ERR_ABI: i32 = -3;
pub const IME_ERR_INTERNAL: i32 = -4;
/// SEL-5 (D12): vùng bôi đen thay đổi trong lúc xem trước ⇒ huỷ áp để an toàn.
pub const IME_ERR_STALE_SELECTION: i32 = -6;

pub const IME_FLAG_CONSUMED: u32 = 0x1;
pub const IME_FLAG_WORD_END: u32 = 0x2;
pub const IME_FLAG_ERROR: u32 = 0x4;
pub const IME_FLAG_SUGGEST: u32 = 0x8;

// ---- assist constants (P4-0 §4 / §5) ----
pub const IME_ASSIST_KIND_DUPLICATE_WORD: u32 = 1;
pub const IME_ASSIST_KIND_SPACE_BEFORE_PUNCT: u32 = 2;
pub const IME_ASSIST_KIND_SPACE_AFTER_PUNCT: u32 = 3;
pub const IME_ASSIST_KIND_DOUBLE_SPACE: u32 = 4;
pub const IME_ASSIST_KIND_LOWERCASE_SENTENCE: u32 = 5;
pub const IME_ASSIST_KIND_DIACRITIC_TYPO: u32 = 6;
/// L9 - lap tu o ranh gioi cau (chi goi y).
pub const IME_ASSIST_KIND_SENTENCE_REPEAT: u32 = 7;
/// L10 - phu dinh kep (chi goi y).
pub const IME_ASSIST_KIND_DOUBLE_NEGATIVE: u32 = 8;
/// L12 - dau phay o cuoi cau (chi goi y).
pub const IME_ASSIST_KIND_COMMA_AT_END: u32 = 9;
/// AS-040 - tu la khong co trong tu dien (chi goi y, confidence 60).
pub const IME_ASSIST_KIND_SPELLING: u32 = 10;
/// EN - ma tu "a/an" lech am dau (vong 24; chi chay tren cau En-dominant).
pub const IME_ASSIST_KIND_ARTICLE_AN: u32 = 11;
/// EN vòng 36: cặp từ dễ nhầm ("should of" → "should have"…).
pub const IME_ASSIST_KIND_WORD_CONFUSION: u32 = 12;
/// EN vòng 36: đại từ "i" thường giữa câu → "I".
pub const IME_ASSIST_KIND_LOWERCASE_PRONOUN: u32 = 13;
pub const IME_ASSIST_KIND_INVALID_DATE: u32 = 14;
pub const IME_ASSIST_KIND_INVALID_MONEY: u32 = 15;

pub const IME_MAX_ASSIST_ISSUES: usize = 8;
pub const IME_MAX_ASSIST_MSG: usize = 128;
pub const IME_MAX_ASSIST_SUGGEST: usize = 64;
pub const IME_MAX_SENTENCE_FIX_CHARS: usize = 1024;

pub const IME_ASSIST_TRIGGER_NONE: u32 = 0;
pub const IME_ASSIST_TRIGGER_WORD: u32 = 1;
pub const IME_ASSIST_TRIGGER_SENTENCE: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ime_key_v1 {
    pub abi_version: u32,
    pub vk: u32,
    pub ch: u32,
    pub mods: u32,
    pub key_down: u8,
    pub is_repeat: u8,
    pub is_injected: u8,
    pub _reserved: u8,
}

#[repr(C)]
pub struct ime_context_v1 {
    pub abi_version: u32,
    pub enabled: u32,
    pub secure: u32,
    pub field_role: u32,
    pub caps: u32,
    pub app_id: *const c_char,
    pub element_name: *const c_char,
    pub hint: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ime_result_v1 {
    pub abi_version: u32,
    pub action: u32,
    pub delete_count: u16,
    pub insert_len: u16,
    pub preedit_len: u16,
    /// P11 math: số bước mũi tên trái adapter cần dịch con trỏ sau khi áp
    /// hành động (TSF SetSelection / synthetic VK_LEFT). 0 = không đụng con trỏ.
    /// Dùng vị trí `_reserved` cũ — kích thước struct giữ nguyên 532 (P0-2 §6).
    pub cursor_left: u16,
    pub flags: u32,
    pub insert: [u32; IME_MAX_TEXT],
    pub preedit: [u32; IME_MAX_TEXT],
}

impl ime_result_v1 {
    fn zeroed_pass() -> ime_result_v1 {
        // Toàn bộ số nguyên → an toàn khi zeroed
        unsafe { std::mem::zeroed::<ime_result_v1>() }
    }
}

#[repr(C)]
pub struct ime_suggest_v1 {
    pub abi_version: u32,
    pub count: u32,
    pub lens: [u32; IME_MAX_SUGGEST],
    pub items: [[u32; IME_MAX_TEXT]; IME_MAX_SUGGEST],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ime_assist_issue_v1 {
    pub kind: u32,
    pub start: u32,
    pub end: u32,
    pub auto_fixable: u32,
    pub confidence: u32,
    pub message: [c_char; IME_MAX_ASSIST_MSG],
    pub suggest_len: u32,
    pub suggest: [c_char; IME_MAX_ASSIST_SUGGEST],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ime_assist_result_v1 {
    pub abi_version: u32,
    pub count: u32,
    pub issues: [ime_assist_issue_v1; IME_MAX_ASSIST_ISSUES],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ime_assist_plan_v1 {
    pub abi_version: u32,
    pub fixed_count: u32,
    pub delete_from: u32,
    pub delete_chars: u32,
    pub delete_glyphs: u32,
    pub replacement: [c_char; IME_MAX_SENTENCE_FIX_CHARS],
    pub original_tail: [c_char; IME_MAX_SENTENCE_FIX_CHARS],
}

impl ime_assist_plan_v1 {
    #[allow(dead_code)]
    pub fn zeroed() -> Self {
        unsafe { std::mem::zeroed::<ime_assist_plan_v1>() }
    }
}

/// C-ABI callback provider từ điển cho spell checking OS (P4-10 §5.2 · AS-042).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ime_os_spell_v1 {
    pub abi_version: u32,
    pub contains:
        Option<unsafe extern "C" fn(ctx: *mut c_void, word: *const c_char, byte_len: u32) -> i32>,
    pub suggest: Option<
        unsafe extern "C" fn(
            ctx: *mut c_void,
            word: *const c_char,
            byte_len: u32,
            out: *mut c_char,
            out_len: u32,
            limit: u32,
        ) -> u32,
    >,
    pub ctx: *mut c_void,
}

/// SF-11 (2b-5): [`CSpellProvider`] dùng chung được giữa session bóng và mã cũ. Provider OS là con trỏ
/// hàm + `ctx` do adapter cấp, chỉ gọi trên luồng UI của adapter (một luồng) — như mọi `ime_*` khác.
pub struct SharedSpellProvider(pub CSpellProvider);

// SAFETY: adapter chỉ gọi provider trên MỘT luồng (luồng UI/IME); `Send + Sync` chỉ để thoả kiểu
// `Arc<dyn Dictionary + Send + Sync>` của session, không chia sẻ thật giữa luồng.
unsafe impl Send for SharedSpellProvider {}
// SAFETY: như trên.
unsafe impl Sync for SharedSpellProvider {}

impl textvn_assist::dict::Dictionary for SharedSpellProvider {
    fn contains(&self, word: &str) -> bool {
        self.0.contains(word)
    }

    fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
        self.0.suggest(word, limit)
    }
}

/// Wrapper chuyển C-ABI [`ime_os_spell_v1`] thành [`textvn_assist::dict::Dictionary`].
pub struct CSpellProvider {
    provider: ime_os_spell_v1,
}

impl CSpellProvider {
    pub fn new(provider: ime_os_spell_v1) -> Self {
        Self { provider }
    }
}

impl textvn_assist::dict::Dictionary for CSpellProvider {
    fn contains(&self, word: &str) -> bool {
        let Some(contains_fn) = self.provider.contains else {
            return true;
        };
        let bytes = word.as_bytes();
        let len = bytes.len() as u32;
        let res = catch_unwind(AssertUnwindSafe(|| unsafe {
            contains_fn(self.provider.ctx, bytes.as_ptr() as *const c_char, len)
        }))
        .unwrap_or(1);
        res != 0
    }

    fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
        let Some(suggest_fn) = self.provider.suggest else {
            return Vec::new();
        };
        let bytes = word.as_bytes();
        let len = bytes.len() as u32;
        let mut out_buf = [0u8; 1024];
        let limit_u32 = (limit as u32).min(16);
        let count = catch_unwind(AssertUnwindSafe(|| unsafe {
            suggest_fn(
                self.provider.ctx,
                bytes.as_ptr() as *const c_char,
                len,
                out_buf.as_mut_ptr() as *mut c_char,
                out_buf.len() as u32,
                limit_u32,
            )
        }))
        .unwrap_or(0) as usize;

        if count == 0 {
            return Vec::new();
        }

        let mut results = Vec::with_capacity(count.min(limit));
        let mut slice = &out_buf[..];
        for _ in 0..count {
            if let Some(nul_pos) = slice.iter().position(|&b| b == 0) {
                if nul_pos > 0 {
                    if let Ok(s) = std::str::from_utf8(&slice[..nul_pos]) {
                        results.push(s.to_string());
                    }
                }
                slice = &slice[nul_pos + 1..];
            } else {
                break;
            }
        }
        results
    }
}

impl ime_assist_result_v1 {
    #[allow(dead_code)]
    fn zeroed() -> Self {
        unsafe { std::mem::zeroed::<ime_assist_result_v1>() }
    }
}

/// Loại lỗi → mã C `IME_ASSIST_KIND_*` — bảng DUY NHẤT (SF-21: TSF dựng overlay từ `AssistItem.kind` qua đây).
#[must_use]
pub fn map_issue_kind(kind: textvn_assist::IssueKind) -> u32 {
    match kind {
        textvn_assist::IssueKind::DuplicateWord => IME_ASSIST_KIND_DUPLICATE_WORD,
        textvn_assist::IssueKind::SpaceBeforePunct => IME_ASSIST_KIND_SPACE_BEFORE_PUNCT,
        textvn_assist::IssueKind::SpaceAfterPunct => IME_ASSIST_KIND_SPACE_AFTER_PUNCT,
        textvn_assist::IssueKind::DoubleSpace => IME_ASSIST_KIND_DOUBLE_SPACE,
        textvn_assist::IssueKind::LowercaseSentenceStart => IME_ASSIST_KIND_LOWERCASE_SENTENCE,
        textvn_assist::IssueKind::DiacriticTypo => IME_ASSIST_KIND_DIACRITIC_TYPO,
        textvn_assist::IssueKind::SentenceRepeat => IME_ASSIST_KIND_SENTENCE_REPEAT,
        textvn_assist::IssueKind::DoubleNegative => IME_ASSIST_KIND_DOUBLE_NEGATIVE,
        textvn_assist::IssueKind::CommaAtEnd => IME_ASSIST_KIND_COMMA_AT_END,
        textvn_assist::IssueKind::Spelling => IME_ASSIST_KIND_SPELLING,
        textvn_assist::IssueKind::ArticleAn => IME_ASSIST_KIND_ARTICLE_AN,
        textvn_assist::IssueKind::WordConfusion => IME_ASSIST_KIND_WORD_CONFUSION,
        textvn_assist::IssueKind::LowercasePronoun => IME_ASSIST_KIND_LOWERCASE_PRONOUN,
        textvn_assist::IssueKind::InvalidDate => IME_ASSIST_KIND_INVALID_DATE,
        textvn_assist::IssueKind::InvalidMoney => IME_ASSIST_KIND_INVALID_MONEY,
    }
}

pub(crate) fn copy_str_to_c_buf(src: &str, dst: &mut [c_char]) -> usize {
    let bytes = src.as_bytes();
    let max = dst.len().saturating_sub(1);
    let mut len = bytes.len().min(max);
    while len > 0 && !src.is_char_boundary(len) {
        len -= 1;
    }
    for (d, &b) in dst[..len].iter_mut().zip(&bytes[..len]) {
        *d = b as c_char;
    }
    dst[len] = 0;
    len
}

fn fill_assist_result(issues: &[textvn_assist::Issue], out: &mut ime_assist_result_v1) {
    let selected: Vec<&textvn_assist::Issue> = if issues.len() <= IME_MAX_ASSIST_ISSUES {
        issues.iter().collect()
    } else {
        let mut by_prio: Vec<&textvn_assist::Issue> = issues.iter().collect();
        by_prio.sort_by_key(|i| (!i.auto_fixable, i.span.start, i.span.end, i.kind));
        by_prio.truncate(IME_MAX_ASSIST_ISSUES);
        by_prio.sort_by_key(|i| (i.span.start, i.span.end, i.kind));
        by_prio
    };
    let count = selected.len();
    out.abi_version = IME_ABI_VERSION;
    out.count = count as u32;
    for (i, issue) in selected.into_iter().enumerate() {
        let item = &mut out.issues[i];
        *item = unsafe { std::mem::zeroed::<ime_assist_issue_v1>() };
        item.kind = map_issue_kind(issue.kind);
        item.start = issue.span.start as u32;
        item.end = issue.span.end as u32;
        item.auto_fixable = if issue.auto_fixable { 1 } else { 0 };
        item.confidence = issue.confidence as u32;
        copy_str_to_c_buf(&issue.message, &mut item.message);
        if let Some(sugg) = issue.suggestions.first() {
            let written = copy_str_to_c_buf(sugg, &mut item.suggest);
            item.suggest_len = written as u32;
        }
    }
}

/// Opaque instance (P0-2 §1) — 1 instance = 1 thread (§3).
/// Tên `ime_instance` phải khớp header C (P0-2 §6).
#[allow(non_camel_case_types)]
pub struct ime_instance {
    engine: Engine,
    last_error: CString,
    spell_provider: Option<ime_os_spell_v1>,
}

/// SF-SO (G22): ánh xạ cấu hình → `EngineOptions` là MỘT nguồn trong `textvn-session`
/// (session tự sở hữu engine); FFI dùng lại.
fn options_from_config(cfg: Config) -> EngineOptions {
    textvn_session::engine_opts::options_from_config(cfg)
}

/// Chạy `f` dưới `catch_unwind` — P0-2 §5: MỌI entry chặn panic, kể cả đoạn parse dữ
/// liệu ngoài (config/appdb). Panic vượt `extern "C"` là abort cả process chủ — với TIP
/// in-process đó là app người dùng đang gõ.
fn guarded<T>(f: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(f)).ok()
}

fn set_error(inst: &mut ime_instance, msg: &str) {
    // Chỉ chứa kind — không text người dùng (S2)
    inst.last_error = CString::new(msg).unwrap_or_else(|_| CString::new("").unwrap());
}

// ---- API (P0-2 §1) ----

#[no_mangle]
pub extern "C" fn ime_abi_version() -> u32 {
    IME_ABI_VERSION
}

/// config sai schema → VẪN tạo instance với config mặc định, trả `IME_ERR_CONFIG`
/// (non-fatal — F0-015), `*out` luôn set. Panic → `IME_ERR_INTERNAL`, `*out` = NULL.
#[no_mangle]
pub extern "C" fn ime_instance_new(
    config_utf8: *const u8,
    len: usize,
    out: *mut *mut ime_instance,
) -> i32 {
    if out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    unsafe { *out = std::ptr::null_mut() };

    let cfg_result: Result<Config, ()> = if config_utf8.is_null() {
        if len == 0 {
            // ENT-POLICY-1: máy mới (chưa có tệp) vẫn nhận `defaults` + `locked` của chính sách.
            Ok(guarded(|| textvn_config::policy::effective_config(None))
                .and_then(Result::ok)
                .unwrap_or_default())
        } else {
            return IME_ERR_INVALID_ARG;
        }
    } else {
        let bytes = unsafe { slice::from_raw_parts(config_utf8, len) };
        match std::str::from_utf8(bytes) {
            Ok(s) => guarded(|| textvn_config::policy::effective_config(Some(s)))
                .and_then(Result::ok)
                .ok_or(()),
            Err(_) => Err(()),
        }
    };

    let (options, status, err_msg) = match cfg_result {
        Ok(cfg) => (options_from_config(cfg), IME_OK, ""),
        // Non-fatal: default config + IME_ERR_CONFIG (P0-2 §1/§5)
        Err(()) => (
            EngineOptions::default(),
            IME_ERR_CONFIG,
            "config: invalid schema",
        ),
    };

    let result = catch_unwind(AssertUnwindSafe(|| {
        Box::new(ime_instance {
            engine: Engine::new(options),
            last_error: CString::new("").unwrap(),
            spell_provider: None,
        })
    }));

    match result {
        Ok(boxed) => {
            unsafe { *out = Box::into_raw(boxed) };
            if status == IME_ERR_CONFIG {
                // *out đã set; ghi last_error
                let inst = unsafe { &mut **out };
                set_error(inst, err_msg);
            }
            status
        }
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// `ime_instance_free(NULL)` là no-op (P0-2 §3).
#[no_mangle]
pub extern "C" fn ime_instance_free(inst: *mut ime_instance) {
    if inst.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(inst)) }));
}

#[no_mangle]
pub extern "C" fn ime_set_context(inst: *mut ime_instance, ctx: *const ime_context_v1) -> i32 {
    if inst.is_null() || ctx.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    let ctx = unsafe { &*ctx };
    if ctx.abi_version != IME_ABI_VERSION {
        set_error(inst, "abi mismatch: context");
        return IME_ERR_ABI;
    }
    // IME_FIELD_SECURE = giá trị field_role lớn nhất hợp lệ (trùng hằng
    // `strategy` — trước đây là số ma thuật `10`, lệch khi mở rộng role).
    if ctx.field_role > textvn_strategy::IME_FIELD_SECURE {
        set_error(inst, "invalid field_role");
        return IME_ERR_INVALID_ARG;
    }
    // P11: app_id (C string, bounded 128 char) — math auto-bypass + smart paste.
    let app_id = unsafe {
        let cstr = if ctx.app_id.is_null() {
            c""
        } else {
            CStr::from_ptr(ctx.app_id)
        };
        cstr.to_string_lossy().chars().take(128).collect::<String>()
    };
    let core_ctx = Context {
        enabled: ctx.enabled != 0,
        secure: ctx.secure != 0,
        field_role: ctx.field_role,
        caps: ctx.caps,
        hint: ctx.hint,
        app_id,
    };
    match catch_unwind(AssertUnwindSafe(|| inst.engine.set_context(core_ctx))) {
        Ok(()) => IME_OK,
        Err(_) => {
            inst.engine.reset();
            IME_ERR_INTERNAL
        }
    }
}

/// Entry point nóng — mọi đường đi đều trả lời (fail-open, P0-2 §0.3):
/// - NULL args → `IME_ERR_INVALID_ARG` (out điền PASS+ERROR nếu được).
/// - `k.abi_version` lệch → `IME_ERR_ABI`.
/// - Panic → `IME_OK` + PASS + `IME_FLAG_ERROR` (đúng invariant §0.3).
#[no_mangle]
pub extern "C" fn ime_key(
    inst: *mut ime_instance,
    k: *const ime_key_v1,
    out: *mut ime_result_v1,
) -> i32 {
    if out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let result = unsafe { &mut *out };
    *result = ime_result_v1::zeroed_pass();
    result.abi_version = IME_ABI_VERSION;
    result.action = ACTION_PASS;
    result.flags = IME_FLAG_ERROR;

    if inst.is_null() || k.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    let k = unsafe { &*k };
    if k.abi_version != IME_ABI_VERSION {
        set_error(inst, "abi mismatch: key");
        return IME_ERR_ABI;
    }

    let key = KeyEvent {
        vk: k.vk,
        ch: k.ch,
        mods: k.mods,
        key_down: k.key_down != 0,
        is_repeat: k.is_repeat != 0,
        is_injected: k.is_injected != 0,
    };

    let failure = match catch_unwind(AssertUnwindSafe(|| inst.engine.key(&key))) {
        Ok(outcome) => {
            let filled = fill_result(result, &outcome);
            // LOOP-5: trả bộ đệm `insert`/`preedit` cho engine (phím sau không cấp phát).
            let _ = catch_unwind(AssertUnwindSafe(|| inst.engine.recycle(outcome)));
            if filled {
                return IME_OK;
            }
            // Engine phải tự giữ ≤ IME_MAX_TEXT (P0-2 §2). Cắt bớt `insert` sẽ làm lệch
            // số ký tự engine tin là đang sở hữu → phím sau xoá lẹm text của người dùng;
            // thà bỏ từ đang gõ và cho phím đi thẳng.
            "internal: result overflow"
        }
        Err(_) => "internal: panic caught",
    };
    // Fail-open: trạng thái treo → reset, phím đi thẳng (S4)
    let _ = catch_unwind(AssertUnwindSafe(|| inst.engine.reset()));
    *result = ime_result_v1::zeroed_pass();
    result.abi_version = IME_ABI_VERSION;
    result.action = ACTION_PASS;
    result.flags = IME_FLAG_ERROR;
    set_error(inst, failure);
    IME_OK
}

/// Ghi `outcome` vào `result`; `false` (không ghi gì) nếu text vượt `IME_MAX_TEXT`.
fn fill_result(result: &mut ime_result_v1, outcome: &Outcome) -> bool {
    // LOOP-5: chép thẳng vào mảng cố định của `result` (không qua `Vec<u32>` trung gian).
    let (action, delete_count, insert): (_, u16, &[char]) = match &outcome.action {
        Action::Pass => (ACTION_PASS, 0, &[]),
        Action::Replace {
            delete_count: d,
            insert: i,
        } => (ACTION_REPLACE, *d, i),
        Action::Commit { insert: i } => (ACTION_COMMIT, 0, i),
        Action::Restore {
            delete_count: d,
            insert: i,
        } => (ACTION_RESTORE, *d, i),
    };
    result.action = action;
    if insert.len() > IME_MAX_TEXT || outcome.preedit.len() > IME_MAX_TEXT {
        return false;
    }
    result.delete_count = delete_count;
    result.insert_len = insert.len() as u16;
    result.preedit_len = outcome.preedit.len() as u16;
    result.flags = outcome.flags;
    result.cursor_left = outcome.cursor_left;
    for (dst, &c) in result.insert.iter_mut().zip(insert) {
        *dst = c as u32;
    }
    for (dst, &c) in result.preedit.iter_mut().zip(&outcome.preedit) {
        *dst = c as u32;
    }
    true
}

#[no_mangle]
pub extern "C" fn ime_reset(inst: *mut ime_instance) -> i32 {
    if inst.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    match catch_unwind(AssertUnwindSafe(|| inst.engine.reset())) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// R2-131: `ime_reset` + ghi nhận `utf8` (câu trợ lý vừa sửa, đã nằm trong
/// document trước con trỏ) làm đuôi buffer câu — phím tắt bấm tiếp dự đoán được
/// theo ngữ cảnh. `utf8` NULL/không hợp lệ ⇒ chỉ reset (fail-safe).
#[no_mangle]
pub extern "C" fn ime_reset_with_tail(
    inst: *mut ime_instance,
    utf8: *const c_char,
    len: usize,
) -> i32 {
    if inst.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    let tail = if utf8.is_null() || len == 0 {
        ""
    } else {
        // SAFETY: caller bảo đảm `len` byte đọc được tại `utf8`.
        let bytes = unsafe { std::slice::from_raw_parts(utf8.cast::<u8>(), len) };
        std::str::from_utf8(bytes).unwrap_or("")
    };
    match catch_unwind(AssertUnwindSafe(|| inst.engine.reset_with_tail(tail))) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// P6-11 · R2-134: ghost text — phần chữ Tab SẼ nối thêm sau con trỏ, ghi UTF-8
/// kèm NUL vào `out` (`cap` byte). Trả số byte đã ghi (0 = không có gợi ý /
/// không vừa `cap`); lỗi caller = `IME_ERR_*`. Không đổi trạng thái engine,
/// không log nội dung (S2).
#[no_mangle]
pub extern "C" fn ime_peek_completion(
    inst: *const ime_instance,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    if inst.is_null() || out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &*inst };
    // SAFETY: caller cấp `cap` byte ghi được tại `out`.
    let buf = unsafe { std::slice::from_raw_parts_mut(out.cast::<u8>(), cap) };
    buf[0] = 0;
    let ghost = catch_unwind(AssertUnwindSafe(|| inst.engine.peek_completion()))
        .ok()
        .flatten();
    let Some(ghost) = ghost else {
        return 0;
    };
    let bytes = ghost.as_bytes();
    if bytes.len() + 1 > cap {
        return 0; // không cắt giữa ký tự UTF-8 — không vừa thì không vẽ
    }
    buf[..bytes.len()].copy_from_slice(bytes);
    buf[bytes.len()] = 0;
    bytes.len() as i32
}

/// EMOJI-5c: hint emoji "hiển thị thêm" (EMOJI-5b) — KHÔNG phải chữ mờ Tab sẽ nối.
/// Ghi glyph UTF-8 + NUL vào `out` (`cap` byte). Trả số byte đã ghi; 0 = không có hint /
/// không vừa `cap`. Không đổi trạng thái engine, không log (S2/G8).
#[no_mangle]
pub extern "C" fn ime_emoji_ghost_hint(
    inst: *const ime_instance,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    if inst.is_null() || out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &*inst };
    let hint = catch_unwind(AssertUnwindSafe(|| inst.engine.emoji_ghost_hint()))
        .ok()
        .flatten();
    // SAFETY: đã kiểm `out` khác NULL và `cap > 0`; caller cấp `cap` byte ghi được.
    unsafe { write_emoji_hint(out, cap, hint) }
}

/// EMOJI-5c/5d (G22 — một thân cho bản `ime_instance` và `ime_session`): ghi `hint` + NUL vào `out`.
/// Trả số byte (không tính NUL); 0 = không có hint / không vừa `cap` (không cắt giữa ký tự UTF-8).
///
/// # Safety
/// `out` khác NULL, ghi được `cap > 0` byte.
pub(crate) unsafe fn write_emoji_hint(out: *mut c_char, cap: usize, hint: Option<&str>) -> i32 {
    let buf = unsafe { std::slice::from_raw_parts_mut(out.cast::<u8>(), cap) };
    buf[0] = 0;
    let Some(hint) = hint else {
        return 0;
    };
    let bytes = hint.as_bytes();
    if bytes.len() + 1 > cap {
        return 0;
    }
    buf[..bytes.len()].copy_from_slice(bytes);
    buf[bytes.len()] = 0;
    bytes.len() as i32
}

/// OP-007b · R2-139: chuyển đổi vùng bôi đen theo kiểu gõ + bảng mã của instance
/// (`Engine::convert_selection` — chữ lạ do đọc nhầm UTF-8, bảng mã cũ → bảng mã
/// đang dùng, từ ASCII gõ nhầm chế độ E → gõ lại). Vào/ra UTF-8; ghi kèm NUL vào
/// `out` (`cap` byte). Trả số byte đã ghi; 0 = không đổi gì / không vừa `cap`;
/// lỗi caller = `IME_ERR_*`. Không đổi trạng thái engine, không log nội dung (S2).
#[no_mangle]
pub extern "C" fn ime_convert_selection(
    inst: *const ime_instance,
    text_utf8: *const c_char,
    len: usize,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    if inst.is_null() || text_utf8.is_null() || out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &*inst };
    // SAFETY: caller cấp `len` byte đọc được tại `text_utf8`, `cap` byte ghi được tại `out`.
    let input = unsafe { std::slice::from_raw_parts(text_utf8.cast::<u8>(), len) };
    let buf = unsafe { std::slice::from_raw_parts_mut(out.cast::<u8>(), cap) };
    buf[0] = 0;
    let Ok(text) = std::str::from_utf8(input) else {
        return 0;
    };
    let converted = catch_unwind(AssertUnwindSafe(|| {
        let chars: Vec<char> = text.chars().collect();
        inst.engine
            .convert_selection(&chars)
            .map(|v| v.into_iter().collect::<String>())
    }))
    .ok()
    .flatten();
    let Some(converted) = converted else {
        return 0;
    };
    let bytes = converted.as_bytes();
    if bytes.len() + 1 > cap {
        return 0;
    }
    buf[..bytes.len()].copy_from_slice(bytes);
    buf[bytes.len()] = 0;
    bytes.len() as i32
}

/// Config mới không hợp lệ → **giữ config đang chạy** + `IME_ERR_CONFIG`
/// (P0-3 §1.3 "sai schema → giữ config cũ"; WIN-053).
#[no_mangle]
pub extern "C" fn ime_reload_config(inst: *mut ime_instance, cfg: *const u8, len: usize) -> i32 {
    if inst.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    if cfg.is_null() {
        return if len == 0 {
            IME_OK
        } else {
            IME_ERR_INVALID_ARG
        };
    }
    let inst = unsafe { &mut *inst };
    let bytes = unsafe { slice::from_raw_parts(cfg, len) };
    let parsed = match std::str::from_utf8(bytes) {
        Ok(s) => match guarded(|| textvn_config::policy::effective_config(Some(s))) {
            Some(r) => r,
            None => return IME_ERR_INTERNAL,
        },
        Err(_) => Err(textvn_config::ConfigError::Schema),
    };
    match parsed {
        Ok(c) => match guarded(|| inst.engine.set_options(options_from_config(c))) {
            Some(()) => IME_OK,
            None => IME_ERR_INTERNAL,
        },
        Err(e) => {
            set_error(inst, &e.to_string());
            IME_ERR_CONFIG
        }
    }
}

/// ENT-POLICY-1: các khoá bị chính sách quản trị toàn máy khoá (`a.b\nc`) — Swift/GTK làm mờ mục tương
/// ứng. Trả số byte (0 = không khoá gì); `IME_ERR_INVALID_ARG` khi `out` NULL / `cap` 0 / không đủ chỗ.
#[no_mangle]
pub extern "C" fn ime_policy_locked_keys(out: *mut std::ffi::c_char, cap: usize) -> i32 {
    if out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: caller cấp `cap` byte ghi được tại `out`.
    let buf = unsafe { std::slice::from_raw_parts_mut(out.cast::<u8>(), cap) };
    buf[0] = 0;
    let Some(text) =
        guarded(
            || textvn_config::policy::locked_keys_text(textvn_config::policy::machine_policy()),
        )
    else {
        return IME_ERR_INTERNAL;
    };
    let bytes = text.as_bytes();
    if bytes.len() + 1 > cap {
        return IME_ERR_INVALID_ARG;
    }
    buf[..bytes.len()].copy_from_slice(bytes);
    buf[bytes.len()] = 0;
    bytes.len() as i32
}

/// ENT-POLICY-1: khoá cấu hình `key` (đường chấm, vd `assist.mode`) có bị chính sách quản trị khoá
/// không — kể cả khi cả nhánh cha bị khoá. 1 = khoá, 0 = không, `IME_ERR_INVALID_ARG` khi `key` NULL/không
/// phải UTF-8. Một nguồn luật cho Swift/GTK (G22) — bảng cài đặt gọi cho từng ô.
#[no_mangle]
pub extern "C" fn ime_policy_is_locked(key: *const std::ffi::c_char) -> i32 {
    if key.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: caller cấp chuỗi C kết thúc NUL.
    let Ok(k) = unsafe { std::ffi::CStr::from_ptr(key) }.to_str() else {
        return IME_ERR_INVALID_ARG;
    };
    guarded(|| i32::from(textvn_config::policy::machine_policy().is_locked(k)))
        .unwrap_or(IME_ERR_INTERNAL)
}

/// ENT-POLICY-1: JSON cấu hình để Bảng điều khiển HIỂN THỊ — JSON người dùng (`cfg`, `len` byte UTF-8) +
/// giá trị bị chính sách quản trị khoá, giữ nguyên khoá riêng của OS. Ghi UTF-8 + NUL vào `out` (tối đa
/// `cap` byte), trả số byte; `IME_ERR_INVALID_ARG` khi đối số rỗng/không phải UTF-8/không đủ chỗ.
#[no_mangle]
pub extern "C" fn ime_policy_display_json(
    cfg: *const u8,
    len: usize,
    out: *mut std::ffi::c_char,
    cap: usize,
) -> i32 {
    if cfg.is_null() || out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: caller cấp `len` byte đọc được tại `cfg` và `cap` byte ghi được tại `out`.
    let input = unsafe { slice::from_raw_parts(cfg, len) };
    let buf = unsafe { slice::from_raw_parts_mut(out.cast::<u8>(), cap) };
    buf[0] = 0;
    let Ok(user) = std::str::from_utf8(input) else {
        return IME_ERR_INVALID_ARG;
    };
    let Some(text) = guarded(|| {
        textvn_config::policy::display_json(user, textvn_config::policy::machine_policy())
    }) else {
        return IME_ERR_INTERNAL;
    };
    let bytes = text.as_bytes();
    if bytes.len() + 1 > cap || bytes.len() > i32::MAX as usize {
        return IME_ERR_INVALID_ARG;
    }
    buf[..bytes.len()].copy_from_slice(bytes);
    buf[bytes.len()] = 0;
    bytes.len() as i32
}

/// DIAG-110: tóm tắt chẩn đoán dùng chung (JSON UTF-8 + NUL vào `out`, tối đa `cap` byte): tình trạng
/// `config.json`, chính sách quản trị, số bản ghi panic — bảng "Chẩn đoán & xuất log" của macOS đưa vào báo cáo
/// (G22: không viết lại bằng Swift). Trả số byte; `IME_ERR_INVALID_ARG` khi `out` NULL / `cap` 0 / thiếu chỗ.
/// G8: không nội dung người dùng.
#[no_mangle]
pub extern "C" fn ime_diag_summary_json(out: *mut std::ffi::c_char, cap: usize) -> i32 {
    if out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: caller cấp `cap` byte ghi được tại `out`.
    let buf = unsafe { slice::from_raw_parts_mut(out.cast::<u8>(), cap) };
    buf[0] = 0;
    let Some(text) = guarded(textvn_config::diag::summary_json_default) else {
        return IME_ERR_INTERNAL;
    };
    let bytes = text.as_bytes();
    if bytes.len() + 1 > cap || bytes.len() > i32::MAX as usize {
        return IME_ERR_INVALID_ARG;
    }
    buf[..bytes.len()].copy_from_slice(bytes);
    buf[bytes.len()] = 0;
    bytes.len() as i32
}

/// U-7: kiểm MỘT mục gõ tắt (`trigger` đã trim, `expand` đã bỏ escape; UTF-8, độ dài tính bằng byte; độ dài 0 cho phép
/// con trỏ NULL) bằng đúng luật của `textvn_config::macro_text` — app macOS không còn chép giới hạn 32/64 ký tự.
/// Trả `0` hợp lệ, hoặc mã lỗi ổn định `2..=6, 8` (`MacroLineErrorKind::code`: 2 chưa có gõ tắt, 3 gõ tắt có khoảng
/// trắng, 4 gõ tắt dài quá, 5 chưa có nội dung, 6 nội dung dài quá, 8 bắt đầu bằng '#' hoặc chứa '='); `IME_ERR_INVALID_ARG` khi con trỏ NULL với độ
/// dài > 0 / không phải UTF-8.
#[no_mangle]
pub extern "C" fn ime_macro_validate(
    trigger: *const u8,
    trigger_len: usize,
    expand: *const u8,
    expand_len: usize,
) -> i32 {
    fn text<'a>(p: *const u8, len: usize) -> Option<&'a str> {
        if len == 0 {
            return Some("");
        }
        if p.is_null() {
            return None;
        }
        // SAFETY: caller cấp đúng `len` byte đọc được tại `p`.
        std::str::from_utf8(unsafe { slice::from_raw_parts(p, len) }).ok()
    }
    let (Some(t), Some(e)) = (text(trigger, trigger_len), text(expand, expand_len)) else {
        return IME_ERR_INVALID_ARG;
    };
    match guarded(|| textvn_config::macro_text::validate_entry(t, e)) {
        Some(None) => IME_OK,
        Some(Some(kind)) => kind.code(),
        None => IME_ERR_INTERNAL,
    }
}

/// U-7: câu báo lỗi tiếng Việt cho mã lỗi của [`ime_macro_validate`] (dạng nhập từng mục, không có dấu `=`; UTF-8 + NUL
/// vào `out`, tối đa `cap` byte). Trả số byte (không tính NUL); `IME_ERR_INVALID_ARG` khi `out` NULL / `cap` 0 / thiếu
/// chỗ / mã không có.
#[no_mangle]
pub extern "C" fn ime_macro_error_message(
    code: i32,
    out: *mut std::ffi::c_char,
    cap: usize,
) -> i32 {
    if out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: caller cấp `cap` byte ghi được tại `out`.
    let buf = unsafe { slice::from_raw_parts_mut(out.cast::<u8>(), cap) };
    buf[0] = 0;
    match guarded(|| {
        let Some(kind) = textvn_config::macro_text::MacroLineErrorKind::from_code(code) else {
            return Err(IME_ERR_INVALID_ARG);
        };
        let msg = kind.entry_message_vi();
        let bytes = msg.as_bytes();
        if bytes.len() + 1 > cap || bytes.len() > i32::MAX as usize {
            return Err(IME_ERR_INVALID_ARG);
        }
        buf[..bytes.len()].copy_from_slice(bytes);
        buf[bytes.len()] = 0;
        Ok(bytes.len() as i32)
    }) {
        Some(Ok(n)) => n,
        Some(Err(e)) => e,
        None => IME_ERR_INTERNAL,
    }
}

/// AUDIT-110: ghi `config.json` tại `path` (UTF-8, `path_len` byte) CHỈ với các khoá đổi từ `old_json` sang
/// `new_json` (JSON đầy đủ do UI dựng) — một nguồn với khay Windows (`SettingsDoc::apply_changes`); ghi cả
/// cấu hình làm "mặc định của công ty" (`policy.defaults`) mất tác dụng. Kiểm hợp lệ trước khi ghi nguyên tử.
/// `IME_OK`; `IME_ERR_INVALID_ARG` (con trỏ NULL / không phải UTF-8 / JSON hỏng); `IME_ERR_CONFIG` (giá trị
/// sai schema — tệp giữ nguyên); `IME_ERR_INTERNAL` (lỗi ghi đĩa / panic).
#[no_mangle]
pub extern "C" fn ime_config_write_changes(
    path: *const u8,
    path_len: usize,
    old_json: *const u8,
    old_len: usize,
    new_json: *const u8,
    new_len: usize,
) -> i32 {
    if path.is_null() || old_json.is_null() || new_json.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: caller cấp đúng số byte đọc được tại mỗi con trỏ.
    let (p, o, n) = unsafe {
        (
            slice::from_raw_parts(path, path_len),
            slice::from_raw_parts(old_json, old_len),
            slice::from_raw_parts(new_json, new_len),
        )
    };
    let (Ok(p), Ok(o), Ok(n)) = (
        std::str::from_utf8(p),
        std::str::from_utf8(o),
        std::str::from_utf8(n),
    ) else {
        return IME_ERR_INVALID_ARG;
    };
    match guarded(|| {
        if serde_json::from_str::<serde_json::Value>(o).is_err()
            || serde_json::from_str::<serde_json::Value>(n).is_err()
        {
            return Err(IME_ERR_INVALID_ARG);
        }
        match textvn_config::doc::write_config_changes(std::path::Path::new(p), o, n) {
            Ok(()) => Ok(()),
            Err(textvn_config::DocError::BadValue) => Err(IME_ERR_CONFIG),
            Err(_) => Err(IME_ERR_INTERNAL),
        }
    }) {
        Some(Ok(())) => IME_OK,
        Some(Err(e)) => e,
        None => IME_ERR_INTERNAL,
    }
}

/// U-10 (E165): nút "Mặc định" của app macOS. Nạp `config.json` tại `path` (UTF-8, `path_len` byte), XOÁ mọi khoá
/// tuỳ chọn (giữ gõ tắt, emoji, từ tiếng Anh, dữ liệu tự học, khoá lạ — `SettingsDoc::reset_keys`) rồi ghi nguyên tử.
/// Không ghi giá trị mặc định sản phẩm ⇒ "mặc định của công ty" (`policy.defaults`) còn áp được.
/// `IME_OK` / `IME_ERR_INVALID_ARG` (NULL, không UTF-8) / `IME_ERR_INTERNAL` (lỗi ghi, panic).
#[no_mangle]
pub extern "C" fn ime_config_reset_keys(path: *const u8, path_len: usize) -> i32 {
    if path.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    // SAFETY: caller cấp đúng `path_len` byte đọc được tại `path`.
    let p = unsafe { slice::from_raw_parts(path, path_len) };
    let Ok(p) = std::str::from_utf8(p) else {
        return IME_ERR_INVALID_ARG;
    };
    match guarded(|| textvn_config::doc::reset_config_file(std::path::Path::new(p))) {
        Some(Ok(_)) => IME_OK,
        _ => IME_ERR_INTERNAL,
    }
}

/// Feature `suggest` tắt mặc định → `IME_ERR_INTERNAL` (P0-2 §1, P0-3 §1.1).
#[no_mangle]
pub extern "C" fn ime_suggest(
    inst: *mut ime_instance,
    _word: *const u32,
    _word_len: u32,
    out: *mut ime_suggest_v1,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if inst.is_null() || out.is_null() {
            return IME_ERR_INVALID_ARG;
        }
        let out = unsafe { &mut *out };
        *out = ime_suggest_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            lens: [0; IME_MAX_SUGGEST],
            items: [[0; IME_MAX_TEXT]; IME_MAX_SUGGEST],
        };
        IME_ERR_INTERNAL
    }))
    .unwrap_or(IME_ERR_INTERNAL)
}

/// Kiểm tra appdb trước khi adapter dùng nó. Chưa có `data/preset.pub` trong
/// repository/release artifact, nên hàm cố ý từ chối mọi chữ ký (fail-closed)
/// thay vì nhận một khóa tự sinh hoặc xác thực giả. `ime_strategy_resolve` chỉ
/// nên được gọi sau khi loader nhận `IME_OK` ở một bản phát hành có public key.
///
/// Thứ tự khai báo khớp khối `/* ---- API ---- */` trong header
/// (verify → resolve → last_error, P0-2 §1) — `textvn verify` enforce.
#[no_mangle]
pub extern "C" fn ime_appdb_verify(
    json: *const u8,
    json_len: usize,
    sig: *const u8,
    sig_len: usize,
) -> i32 {
    if (json.is_null() && json_len != 0) || (sig.is_null() && sig_len != 0) {
        return IME_ERR_INVALID_ARG;
    }
    if json.is_null() || sig.is_null() {
        return IME_ERR_INVALID_ARG;
    }

    let json = unsafe { slice::from_raw_parts(json, json_len) };
    let text = match std::str::from_utf8(json) {
        Ok(value) => value,
        Err(_) => return IME_ERR_CONFIG,
    };
    if !guarded(|| textvn_appdb::AppDb::parse(text).is_ok()).unwrap_or(false) {
        return IME_ERR_CONFIG;
    }
    let _signature = unsafe { slice::from_raw_parts(sig, sig_len) };
    IME_ERR_INTERNAL
}

/// Resolve strategy tập trung cho các adapter Swift/C/C++. Không giữ state và
/// không tin dữ liệu appdb: lỗi UTF-8/schema trả `IME_ERR_CONFIG`, còn `*out`
/// luôn được đặt Passthrough trước để adapter có thể fail-open an toàn.
#[no_mangle]
pub extern "C" fn ime_strategy_resolve(
    ctx: *const ime_context_v1,
    appdb_utf8: *const u8,
    len: usize,
    out_strategy: *mut i64,
) -> i32 {
    if out_strategy.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    unsafe { *out_strategy = Strategy::Passthrough.id() };
    if ctx.is_null() || (appdb_utf8.is_null() && len != 0) {
        return IME_ERR_INVALID_ARG;
    }

    let ctx = unsafe { &*ctx };
    if ctx.abi_version != IME_ABI_VERSION {
        return IME_ERR_ABI;
    }
    if ctx.field_role > textvn_strategy::IME_FIELD_SECURE {
        return IME_ERR_INVALID_ARG;
    }

    let app_id = if ctx.app_id.is_null() {
        ""
    } else {
        match unsafe { CStr::from_ptr(ctx.app_id) }.to_str() {
            Ok(value) => value,
            Err(_) => return IME_ERR_INVALID_ARG,
        }
    };
    let db = if appdb_utf8.is_null() {
        None
    } else {
        let bytes = unsafe { slice::from_raw_parts(appdb_utf8, len) };
        let json = match std::str::from_utf8(bytes) {
            Ok(value) => value,
            Err(_) => return IME_ERR_CONFIG,
        };
        match guarded(|| textvn_appdb::AppDb::parse(json)) {
            Some(Ok(value)) => Some(value),
            Some(Err(_)) => return IME_ERR_CONFIG,
            None => return IME_ERR_INTERNAL,
        }
    };

    let input = ResolveInput {
        secure: ctx.secure != 0,
        enabled: ctx.enabled != 0,
        user_preset: None,
        system_preset: None,
        hint: ctx.hint,
        field_role: ctx.field_role,
        caps: ctx.caps,
    };
    match catch_unwind(AssertUnwindSafe(|| match db {
        Some(db) => db.resolve(input, app_id),
        None => textvn_strategy::resolve(input),
    })) {
        Ok(strategy) => {
            unsafe { *out_strategy = strategy.id() };
            IME_OK
        }
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// Trả NULL thay vì panic khi instance NULL (adapter không được crash).
///
/// Đứng cuối file export — khớp khối `/* ---- API ---- */` trong header
/// (verify → resolve → last_error, P0-2 §1). `textvn verify` enforce thứ tự.
///
/// Contract con trỏ: trả về pointer vào bộ đệm `CString` NỘI TẠI instance —
/// hợp lệ cho đến lần gọi `ime_key`/`ime_reload_config`/`ime_*` kế tiếp trên
/// cùng instance (set_error có thể realloc). Caller dùng ngay rồi sao chép,
/// KHÔNG giữ pointer qua các lần gọi sau và KHÔNG free.
#[no_mangle]
pub extern "C" fn ime_last_error(inst: *const ime_instance) -> *const c_char {
    catch_unwind(AssertUnwindSafe(|| {
        if inst.is_null() {
            return c"".as_ptr();
        }
        let inst = unsafe { &*inst };
        inst.last_error.as_ptr()
    }))
    .unwrap_or(c"".as_ptr())
}

/// Xác định loại trigger của ký tự Unicode (D11 · P4-0 §4.1).
///
/// Trả về:
/// - `IME_ASSIST_TRIGGER_SENTENCE` (2): kết thúc câu ('.', '!', '?') -> điểm hiển thị UI.
/// - `IME_ASSIST_TRIGGER_WORD` (1): ranh giới từ/vế (space, ',', ';', ':') -> điểm kiểm tra silent.
/// - `IME_ASSIST_TRIGGER_NONE` (0): không phải trigger.
#[no_mangle]
pub extern "C" fn ime_assist_trigger_kind(ch: u32) -> u32 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(c) = char::from_u32(ch) else {
            return IME_ASSIST_TRIGGER_NONE;
        };
        match c {
            '.' | '!' | '?' => IME_ASSIST_TRIGGER_SENTENCE,
            ' ' | ',' | ';' | ':' => IME_ASSIST_TRIGGER_WORD,
            _ => IME_ASSIST_TRIGGER_NONE,
        }
    }))
    .unwrap_or(IME_ASSIST_TRIGGER_NONE)
}

/// Tu dien du phong mac dinh 3 tang (OS/runtime-enchant -> tu dien trinh duyet
/// .bdic / Hunspell .dic -> SyllableTones + BuiltInEnDict) — khoi tao luoi qua
/// OnceLock o lan kiem tra dau tien (0 I/O / 0 cap phat luc tao session hay go phim).
fn builtin_dict() -> &'static dyn textvn_assist::dict::Dictionary {
    textvn_dict::FallbackSpellChain::shared()
}

/// Kiểm tra ngữ pháp chuỗi UTF-8 bất kỳ (D23).
///
/// Caller cấp phát `out` trên stack với `out.abi_version = IME_ABI_VERSION`.
/// Fail-open: panic hoặc lỗi UTF-8 -> `count = 0` + mã lỗi tương ứng.
#[no_mangle]
pub extern "C" fn ime_assist_check(
    text_utf8: *const c_char,
    len: usize,
    out: *mut ime_assist_result_v1,
) -> i32 {
    if out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let out = unsafe { &mut *out };
    if out.abi_version != IME_ABI_VERSION {
        return IME_ERR_ABI;
    }
    if text_utf8.is_null() {
        return if len == 0 {
            out.count = 0;
            IME_OK
        } else {
            IME_ERR_INVALID_ARG
        };
    }
    let bytes = unsafe { slice::from_raw_parts(text_utf8 as *const u8, len) };
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(_) => return IME_ERR_INVALID_ARG,
    };
    match catch_unwind(AssertUnwindSafe(|| {
        let issues = textvn_assist::check_sentence_with(text, builtin_dict());
        fill_assist_result(&issues, out);
    })) {
        Ok(()) => IME_OK,
        Err(_) => {
            out.count = 0;
            IME_ERR_INTERNAL
        }
    }
}

/// Kiểm tra buffer câu hiện tại của instance (D23 · D24).
///
/// Đọc `sentence_tail(256)` từ engine của instance, chạy bộ kiểm tra ngữ pháp.
#[no_mangle]
pub extern "C" fn ime_assist_check_instance(
    inst: *mut ime_instance,
    out: *mut ime_assist_result_v1,
) -> i32 {
    if inst.is_null() || out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let out = unsafe { &mut *out };
    if out.abi_version != IME_ABI_VERSION {
        return IME_ERR_ABI;
    }
    let inst = unsafe { &mut *inst };
    match catch_unwind(AssertUnwindSafe(|| {
        let text = inst.engine.sentence_tail(256);
        // P7 (vòng 54): cặp sai→đúng CÁ NHÂN — rỗng khi USP tắt (hành vi cũ).
        let personal = inst.engine.options_style_corrections();
        let issues = match inst.spell_provider {
            Some(ref sp) => {
                let provider = CSpellProvider::new(*sp);
                textvn_assist::check_sentence_with_style(&text, &provider, &personal)
            }
            None => textvn_assist::check_sentence_with_style(&text, builtin_dict(), &personal),
        };
        fill_assist_result(&issues, out);
    })) {
        Ok(()) => IME_OK,
        Err(_) => {
            out.count = 0;
            IME_ERR_INTERNAL
        }
    }
}

// ---- SF-10 mục 2b-1: kiểm câu + luật lọc MỘT nguồn (`textvn_session::assist`) ----

/// Loại kiểm câu (`textvn_session::assist::CheckKind`).
pub const IME_ACHECK_TRIGGER: u32 = 0;
pub const IME_ACHECK_ON_DEMAND: u32 = 1;
pub const IME_ACHECK_FRAGMENT: u32 = 2;
/// Dừng gõ (E112): ≥ 3 từ (D11) + bỏ "dấu phẩy cuối câu" khi câu dở ở dấu phẩy (R2-154).
pub const IME_ACHECK_IDLE: u32 = 3;

fn check_kind(kind: u32) -> Option<textvn_session::assist::CheckKind> {
    use textvn_session::assist::CheckKind;
    match kind {
        IME_ACHECK_TRIGGER => Some(CheckKind::Trigger),
        IME_ACHECK_ON_DEMAND => Some(CheckKind::OnDemand),
        IME_ACHECK_FRAGMENT => Some(CheckKind::Fragment),
        IME_ACHECK_IDLE => Some(CheckKind::Idle),
        _ => None,
    }
}

/// Ngược của `map_issue_kind` (mã wire ⇒ loại lỗi của crate `assist`); mã lạ ⇒ `None`.
pub fn issue_kind_from_wire(kind: u32) -> Option<textvn_assist::IssueKind> {
    use textvn_assist::IssueKind as K;
    [
        K::DuplicateWord,
        K::SpaceBeforePunct,
        K::SpaceAfterPunct,
        K::DoubleSpace,
        K::LowercaseSentenceStart,
        K::DiacriticTypo,
        K::SentenceRepeat,
        K::DoubleNegative,
        K::CommaAtEnd,
        K::Spelling,
        K::ArticleAn,
        K::WordConfusion,
        K::LowercasePronoun,
        K::InvalidDate,
        K::InvalidMoney,
    ]
    .into_iter()
    .find(|k| map_issue_kind(*k) == kind)
}

/// Lọc TẠI CHỖ kết quả kiểm câu theo luật chung (D16 tự viết hoa, Ctrl+Space bỏ "dấu phẩy cuối câu"
/// khi câu dở ở dấu phẩy, đoạn bôi đen bỏ L6 tại 0, câu thiếu từ ⇒ rỗng). `sentence` (UTF-8) = câu đã
/// kiểm; NULL ⇒ chỉ áp luật không cần câu (D16, L6 tại 0) và KHÔNG xét số từ. Trả số lỗi còn lại
/// (âm = lỗi tham số). Thứ tự các lỗi được giữ.
#[no_mangle]
pub extern "C" fn ime_assist_filter_result(
    sentence: *const c_char,
    len: usize,
    kind: u32,
    auto_capitalize: i32,
    result: *mut ime_assist_result_v1,
) -> i32 {
    if result.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let Some(check) = check_kind(kind) else {
        return IME_ERR_INVALID_ARG;
    };
    let res = unsafe { &mut *result };
    let sentence = if sentence.is_null() {
        None
    } else {
        let bytes = unsafe { slice::from_raw_parts(sentence as *const u8, len) };
        match std::str::from_utf8(bytes) {
            Ok(s) => Some(s),
            Err(_) => return IME_ERR_INVALID_ARG,
        }
    };
    guarded(|| {
        let n = (res.count as usize).min(res.issues.len());
        if sentence.is_some_and(|s| !textvn_session::assist::enough_words(s, check)) {
            let zero = unsafe { std::mem::zeroed::<ime_assist_issue_v1>() };
            for slot in res.issues.iter_mut().take(n) {
                *slot = zero;
            }
            res.count = 0;
            return 0;
        }
        let mut kept = 0usize;
        for i in 0..n {
            let issue = res.issues[i];
            let keep = issue_kind_from_wire(issue.kind).is_none_or(|k| {
                textvn_session::assist::keep_issue(
                    sentence,
                    k,
                    issue.start as usize,
                    check,
                    auto_capitalize != 0,
                )
            });
            if keep {
                res.issues[kept] = issue;
                kept += 1;
            }
        }
        // Fail-safe: xoá phần đuôi không còn dùng (không để lỗi cũ sót lại) — `ime_assist_issue_v1` chỉ
        // gồm số nguyên + mảng `c_char` ⇒ zero hợp lệ.
        let zero = unsafe { std::mem::zeroed::<ime_assist_issue_v1>() };
        for slot in res.issues.iter_mut().take(n).skip(kept) {
            *slot = zero;
        }
        res.count = kept as u32;
        kept as i32
    })
    .unwrap_or(IME_ERR_INTERNAL)
}

/// Kiểm câu đang gõ của instance (đuôi 256 ký tự, bộ kiểm chính tả của instance hoặc từ điển dựng
/// sẵn, cặp cá nhân P7) VÀ lọc theo luật chung — MỘT đường cho Linux/macOS (thay
/// `ime_assist_check_instance` + bộ lọc tự viết của adapter).
#[no_mangle]
pub extern "C" fn ime_assist_check_instance_ex(
    inst: *mut ime_instance,
    kind: u32,
    auto_capitalize: i32,
    out: *mut ime_assist_result_v1,
) -> i32 {
    if inst.is_null() || out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let Some(check) = check_kind(kind) else {
        return IME_ERR_INVALID_ARG;
    };
    let out = unsafe { &mut *out };
    if out.abi_version != IME_ABI_VERSION {
        return IME_ERR_ABI;
    }
    let inst = unsafe { &mut *inst };
    match catch_unwind(AssertUnwindSafe(|| {
        let text = inst
            .engine
            .sentence_tail(textvn_session::assist::SENTENCE_MAX_CHARS);
        let personal = inst.engine.options_style_corrections();
        let issues = match inst.spell_provider {
            Some(ref sp) => textvn_session::assist::check_sentence(
                &text,
                &CSpellProvider::new(*sp),
                &personal,
                check,
                auto_capitalize != 0,
            ),
            None => textvn_session::assist::check_sentence(
                &text,
                builtin_dict(),
                &personal,
                check,
                auto_capitalize != 0,
            ),
        };
        fill_assist_result(&issues, out);
    })) {
        Ok(()) => IME_OK,
        Err(_) => {
            out.count = 0;
            IME_ERR_INTERNAL
        }
    }
}

/// Lấy phần đuôi buffer câu của instance dưới dạng chuỗi UTF-8 (Fassist-76).
///
/// Ghi tối đa `buf_len - 1` byte vào `out_buf` kèm byte 0 kết thúc.
/// `*out_len` nhận số byte UTF-8 thực tế (không tính byte 0).
/// Nếu `out_buf == NULL && buf_len == 0`, hàm chỉ ghi độ dài cần thiết vào `*out_len`.
#[no_mangle]
pub extern "C" fn ime_assist_sentence_tail(
    inst: *const ime_instance,
    max_chars: usize,
    out_buf: *mut c_char,
    buf_len: usize,
    out_len: *mut usize,
) -> i32 {
    if inst.is_null() || out_len.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &*inst };
    match catch_unwind(AssertUnwindSafe(|| {
        let text = inst.engine.sentence_tail(max_chars);
        let bytes = text.as_bytes();
        unsafe { *out_len = bytes.len() };
        if !out_buf.is_null() && buf_len > 0 {
            let mut copy_len = bytes.len().min(buf_len.saturating_sub(1));
            while copy_len > 0 && !text.is_char_boundary(copy_len) {
                copy_len -= 1;
            }
            let out_slice = unsafe { slice::from_raw_parts_mut(out_buf as *mut u8, buf_len) };
            out_slice[..copy_len].copy_from_slice(&bytes[..copy_len]);
            out_slice[copy_len] = 0;
        }
    })) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// Tính số ký tự glyph (đã encode theo bảng mã xuất của instance) của chuỗi Unicode (D27).
///
/// Dùng để adapter biết cần xoá bao nhiêu ký tự trong document khi áp dụng gợi ý.
#[no_mangle]
pub extern "C" fn ime_assist_glyph_len(
    inst: *const ime_instance,
    text_utf8: *const c_char,
    len: usize,
    out_glyphs: *mut usize,
) -> i32 {
    if inst.is_null() || out_glyphs.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    if text_utf8.is_null() && len != 0 {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &*inst };
    let text = if len == 0 || text_utf8.is_null() {
        ""
    } else {
        let bytes = unsafe { slice::from_raw_parts(text_utf8 as *const u8, len) };
        match std::str::from_utf8(bytes) {
            Ok(t) => t,
            Err(_) => return IME_ERR_INVALID_ARG,
        }
    };
    match catch_unwind(AssertUnwindSafe(|| {
        let chars: Vec<char> = text.chars().collect();
        let glyphs = inst.engine.glyph_len_of(&chars);
        unsafe { *out_glyphs = glyphs };
    })) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// Gắn provider spell-check của hệ điều hành vào instance (AS-042 · P4-10 §5.2).
///
/// Truyền `provider = NULL` để hủy provider hiện tại (quay về từ điển dấu thanh dựng sẵn, P4-13).
#[no_mangle]
pub extern "C" fn ime_assist_set_spell_provider(
    inst: *mut ime_instance,
    provider: *const ime_os_spell_v1,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if inst.is_null() {
            return IME_ERR_INVALID_ARG;
        }
        let inst = unsafe { &mut *inst };
        if provider.is_null() {
            inst.spell_provider = None;
            return IME_OK;
        }
        let p = unsafe { *provider };
        if p.abi_version != IME_ABI_VERSION {
            return IME_ERR_ABI;
        }
        inst.spell_provider = Some(p);
        IME_OK
    }))
    .unwrap_or(IME_ERR_INTERNAL)
}

/// Chuyển UTF-16 thành `String` — trả `Err` khi dãy lệch (unpaired surrogate).
fn utf16_to_string(units: &[u16]) -> Result<String, ()> {
    String::from_utf16(units).map_err(|_| ())
}

/// Kiểm tra ngữ pháp câu ở dạng **UTF-16** (D29 — biên chuẩn TSF/AX/NSString),
/// trả về **số issue** đã ghi vào `*out` (0..`IME_MAX_ASSIST_ISSUES`).
///
/// Contract:
/// - `out` do caller cấp phát, đặt `abi_version = IME_ABI_VERSION` trước khi gọi.
/// - Lỗi caller (NULL out, `text` NULL với `len != 0`, ABI lệch) → mã `IME_ERR_*`
///   như các entry P0-2 khác; **không panic**.
/// - Lỗi dữ liệu/runtime (UTF-16 lệch, panic bên trong) → **fail-open**: ghi
///   `out.count = 0` và trả 0 (S4 — "thà im lặng còn hơn báo sai/chặn app").
/// - Offset trong issue là **char Unicode** (D27), đã quy đổi từ UTF-16 trong
///   hàm — adapter không phải tự đếm lại.
/// - Không log nội dung câu (S2).
#[no_mangle]
pub extern "C" fn ime_assist_check_v1(
    text_utf16: *const u16,
    len: i32,
    out: *mut ime_assist_result_v1,
) -> i32 {
    if out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let out = unsafe { &mut *out };
    if out.abi_version != IME_ABI_VERSION {
        out.count = 0;
        return IME_ERR_ABI;
    }
    if text_utf16.is_null() {
        return if len == 0 {
            out.count = 0;
            IME_OK
        } else {
            IME_ERR_INVALID_ARG
        };
    }
    out.count = 0;
    if len < 0 {
        return IME_OK; // fail-open: len âm là dữ liệu bất định → 0 issue
    }
    let units = unsafe { slice::from_raw_parts(text_utf16, len as usize) };
    let text = match guarded(|| utf16_to_string(units)) {
        Some(Ok(text)) => text,
        _ => return IME_OK, // fail-open: UTF-16 lệch → 0 issue, không panic
    };
    let count = match catch_unwind(AssertUnwindSafe(|| {
        let issues = textvn_assist::check_sentence_with(&text, builtin_dict());
        fill_assist_result(&issues, out);
        issues.len().min(IME_MAX_ASSIST_ISSUES)
    })) {
        Ok(issue_count) => issue_count,
        Err(_) => {
            out.count = 0; // fail-open: mọi panic → 0 issue (S4)
            0
        }
    };
    count as i32
}

/// Như [`ime_assist_check_v1`] nhưng nhận **provider từ điển OS** tùy chọn
/// (D39 · P4-10 §5.2): `provider == NULL` ⇒ từ điển dấu thanh dựng sẵn (P4-13; trước đó `NoDictionary`); ABI
/// lệch ⇒ `IME_ERR_ABI`. Provider chỉ mở khóa luật `spelling` (chỉ-gợi ý,
/// confidence 60 — A1/D12: không tự sửa) trên từ tiếng Việt có dấu — mọi gate
/// FPR khác nằm trong luật + adapter (cổng capability `vi-VN`, W2).
#[no_mangle]
pub extern "C" fn ime_assist_check_v1_with(
    text_utf16: *const u16,
    len: i32,
    provider: *const ime_os_spell_v1,
    out: *mut ime_assist_result_v1,
) -> i32 {
    if out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let out = unsafe { &mut *out };
    if out.abi_version != IME_ABI_VERSION {
        out.count = 0;
        return IME_ERR_ABI;
    }
    if text_utf16.is_null() {
        return if len == 0 {
            out.count = 0;
            IME_OK
        } else {
            IME_ERR_INVALID_ARG
        };
    }
    out.count = 0;
    if len < 0 {
        return IME_OK; // fail-open: len âm là dữ liệu bất định → 0 issue
    }
    let units = unsafe { slice::from_raw_parts(text_utf16, len as usize) };
    let text = match guarded(|| utf16_to_string(units)) {
        Some(Ok(text)) => text,
        _ => return IME_OK, // fail-open: UTF-16 lệch → 0 issue, không panic
    };
    // Provider hỏng (ABI lệch / trỏ tới dữ liệu rác) → im lặng theo provider,
    // KHÔNG làm chết đường check chính: `CSpellProvider` fail-open mọi callback.
    let provider = if provider.is_null() {
        None
    } else {
        let p = unsafe { *provider };
        if p.abi_version != IME_ABI_VERSION {
            return IME_ERR_ABI;
        }
        Some(CSpellProvider::new(p))
    };
    let count = match catch_unwind(AssertUnwindSafe(|| {
        let issues = match provider {
            Some(ref p) => textvn_assist::check_sentence_with(&text, p),
            None => textvn_assist::check_sentence_with(&text, builtin_dict()),
        };
        fill_assist_result(&issues, out);
        issues.len().min(IME_MAX_ASSIST_ISSUES)
    })) {
        Ok(issue_count) => issue_count,
        Err(_) => {
            out.count = 0; // fail-open: mọi panic → 0 issue (S4)
            0
        }
    };
    count as i32
}

/// Lấy **phần đuôi câu** của chuỗi UTF-16, tối đa `max_chars` ký tự Unicode
/// (phần tử cuối của `Engine::sentence_tail` — cho adapter dùng làm "câu vừa gõ").
///
/// Ghi dạng UTF-16 kèm **NUL kết thúc** vào `out_utf16` (cap = `out_cap` code unit,
/// chừa 1 unit cho NUL); trả về **số code unit đã ghi** (không tính NUL).
/// Cắt luôn tại **ranh giới ký tự**: không bao giờ ở giữa surrogate pair (astral).
/// Lỗi caller (NULL out / cap ≤ 0 / `text` NULL với `len != 0`) → `IME_ERR_*`;
/// lỗi dữ liệu (UTF-16 lệch, panic) → trả 0 (fail-open, không panic). Không log câu (S2).
#[no_mangle]
pub extern "C" fn ime_assist_sentence_tail_v1(
    text_utf16: *const u16,
    len: i32,
    max_chars: i32,
    out_utf16: *mut u16,
    out_cap: i32,
) -> i32 {
    if out_utf16.is_null() || out_cap <= 0 {
        return IME_ERR_INVALID_ARG;
    }
    let out = unsafe { slice::from_raw_parts_mut(out_utf16, out_cap as usize) };
    if text_utf16.is_null() {
        return if len == 0 {
            out[0] = 0;
            0
        } else {
            IME_ERR_INVALID_ARG
        };
    }
    out[0] = 0;
    if len < 0 || max_chars <= 0 {
        return 0; // fail-open: dữ liệu bất định → đuôi rỗng
    }
    let units = unsafe { slice::from_raw_parts(text_utf16, len as usize) };
    let max_chars = max_chars as usize;
    let cap_units = out_cap.saturating_sub(1) as usize; // chừa NUL
    match catch_unwind(AssertUnwindSafe(|| {
        let text = match utf16_to_string(units) {
            Ok(text) => text,
            // fail-open: UTF-16 lệch → đuôi rỗng, không panic
            Err(_) => return 0usize,
        };
        let chars: Vec<char> = text.chars().collect();
        let take = max_chars.min(chars.len());
        // Đi TỪ CUỐI về đầu (đuôi câu ưu tiên, đúng chiều cắt) chỉ để TÌM viền
        // cắt; sau đó encode XUÔI để cặp surrogate giữ đúng thứ tự D83C-DF9C —
        // đóng gói ngược rồi reverse() sẽ chẻ nối D83C-DF9C thành DF9C-D83C.
        let mut start = chars.len();
        let mut acc = 0usize;
        for &ch in chars[(chars.len() - take)..].iter().rev() {
            let cost = ch.len_utf16();
            if acc + cost > cap_units {
                break;
            }
            acc += cost;
            start -= 1;
        }
        let tail: String = chars[start..].iter().collect();
        let packed: Vec<u16> = tail.encode_utf16().collect();
        let end = packed.len();
        out[..end].copy_from_slice(&packed);
        out[end] = 0;
        end
    })) {
        Ok(written) => written as i32,
        Err(_) => {
            out[0] = 0; // fail-open: mọi panic → đuôi rỗng
            0
        }
    }
}

/// Một lỗi "thô" đầu vào cho kế hoạch sửa câu — **biên chung** của
/// [`ime_assist_result_v1`] (FFI) và `IssueView` (Windows TSF).
///
/// R-7 (G15 — một quyết định, một nơi): toàn bộ logic "sửa kiểu gì, xoá đâu"
/// chỉ còn **MỘT** bản sống trong [`plan_issues_from_raw`]; macOS/Linux đi qua
/// FFI (`ime_assist_plan_sentence_fix`), Windows đi qua hàm này rồi tự bọc
/// [`textvn_assist::plan_sentence_fix`]. Trước đây logic này chép ở 2 nơi
/// (ffi + windows-tsf) ⇒ sớm muộn lệch nhau (và đã lệch lần: Q-2 heuristic).
#[derive(Debug, Clone)]
pub struct PlanIssueRaw {
    /// `IME_ASSIST_KIND_*` — quyết định `Fix::Delete` hay `Fix::Replace`.
    pub kind: u32,
    /// Span trong câu (char Unicode, inclusive-exclusive).
    pub start: usize,
    pub end: usize,
    /// Chỉ lỗi auto-fixable mới vào kế hoạch.
    pub auto_fixable: bool,
    pub confidence: u8,
    /// Gợi ý đầu tiên (rỗng = không có).
    pub suggest: String,
}

/// Cờ của [`ime_assist_plan_sentence_fix_ex`]: kế hoạch cho hành động **người
/// dùng chủ động** (nút "Sửa tất cả", phím tắt, chọn một gợi ý) — gồm cả lỗi
/// chỉ-gợi-ý có cách sửa máy móc ([`explicit_fix_text`]). Không cờ = Mode 2 tự
/// sửa: chỉ lỗi objective (`auto_fixable`).
pub const IME_ASSIST_PLAN_EXPLICIT: u32 = 1;

/// Ngưỡng `confidence` tối thiểu để hành động chủ động ("Sửa tất cả") tự áp một lỗi chính tả
/// (P4-13): provider OS = 60 (qua), tra cứu thanh duy nhất = 80 (qua), mơ hồ = 55 (bỏ qua).
pub const EXPLICIT_MIN_CONFIDENCE: u8 = textvn_session::assist::EXPLICIT_MIN_CONFIDENCE;

/// Chữ thay span khi **người dùng chủ động** sửa một lỗi chỉ-gợi-ý (R2-131).
///
/// Chỉ loại có cách sửa máy móc: chính tả (gợi ý đầu = từ thay thế) và dấu phẩy
/// cuối câu (thay bằng dấu chấm — gợi ý của luật là câu hướng dẫn, không phải
/// chữ thay). Phủ định kép / câu lặp cần viết lại ⇒ `None` (chỉ hiển thị).
pub fn explicit_fix_text(kind: u32, suggest: &str) -> Option<String> {
    textvn_session::assist::explicit_fix_text(issue_kind_from_wire(kind)?, suggest)
}

/// Quy đổi lỗi thô → list [`textvn_assist::Issue`] kèm `Fix` — **nguồn duy nhất**
/// của ngữ nghĩa sửa (theo `kind`, KHÔNG đoán bằng text — Q-2).
pub fn plan_issues_from_raw(sentence: &str, raws: &[PlanIssueRaw]) -> Vec<textvn_assist::Issue> {
    plan_issues_from_raw_ex(sentence, raws, false)
}

/// Như [`plan_issues_from_raw`]; `explicit` = hành động người dùng chủ động
/// (R2-131): lỗi chỉ-gợi-ý có [`explicit_fix_text`] cũng vào kế hoạch.
pub fn plan_issues_from_raw_ex(
    sentence: &str,
    raws: &[PlanIssueRaw],
    explicit: bool,
) -> Vec<textvn_assist::Issue> {
    // SF-10 mục 2b-3: logic sửa MỘT nguồn ở `textvn_session::assist::plan_issues`; FFI chỉ đổi mã
    // wire `IME_ASSIST_KIND_*` sang loại lỗi (mã lạ bị bỏ — như trước).
    let issues: Vec<textvn_session::assist::PlanIssue> = raws
        .iter()
        .filter_map(|r| {
            Some(textvn_session::assist::PlanIssue {
                kind: issue_kind_from_wire(r.kind)?,
                start: r.start,
                end: r.end,
                auto_fixable: r.auto_fixable,
                confidence: r.confidence,
                suggest: r.suggest.clone(),
            })
        })
        .collect();
    textvn_session::assist::plan_issues(sentence, &issues, explicit)
}

/// Tính kế hoạch tự sửa cả câu cho các lỗi objective (G15 / AS-050 · D12 · D22 · D27).
///
/// Bọc trong catch_unwind (P0-2 §5).
/// Trả về 1 nếu có kế hoạch hợp lệ ghi vào out_plan, 0 nếu không có hoặc lỗi.
#[no_mangle]
pub extern "C" fn ime_assist_plan_sentence_fix(
    inst: *const ime_instance,
    sentence_utf8: *const c_char,
    result: *const ime_assist_result_v1,
    out_plan: *mut ime_assist_plan_v1,
) -> i32 {
    ime_assist_plan_sentence_fix_ex(inst, sentence_utf8, result, 0, out_plan)
}

/// Như [`ime_assist_plan_sentence_fix`] kèm `flags`: [`IME_ASSIST_PLAN_EXPLICIT`]
/// = kế hoạch cho hành động người dùng chủ động (R2-131 — nút "Sửa tất cả",
/// phím tắt sửa câu, chọn một gợi ý): gồm cả lỗi chính tả có gợi ý.
#[no_mangle]
pub extern "C" fn ime_assist_plan_sentence_fix_ex(
    inst: *const ime_instance,
    sentence_utf8: *const c_char,
    result: *const ime_assist_result_v1,
    flags: u32,
    out_plan: *mut ime_assist_plan_v1,
) -> i32 {
    if sentence_utf8.is_null() || result.is_null() || out_plan.is_null() {
        return 0;
    }
    let res = unsafe { &*result };
    if res.abi_version != IME_ABI_VERSION {
        return 0;
    }
    let out = unsafe { &mut *out_plan };
    out.abi_version = IME_ABI_VERSION;

    catch_unwind(AssertUnwindSafe(|| {
        let c_str = unsafe { CStr::from_ptr(sentence_utf8) };
        let sentence = match c_str.to_str() {
            Ok(s) => s,
            Err(_) => return 0,
        };
        if sentence.is_empty() {
            return 0;
        }

        // Quy đổi C-ABI → biên chung (R-7): toàn bộ quyết định sửa nằm trong
        // [`plan_issues_from_raw`] — một bản cho cả 3 OS.
        let count = (res.count as usize).min(res.issues.len());
        let raws: Vec<PlanIssueRaw> = res.issues[..count]
            .iter()
            .map(|raw| {
                // Vòng 41 (Pass B PB-2): chặn đọc theo `suggest_len` — struct
                // `result` do caller cấp (macOS có lúc tự dựng raw issue);
                // suggest không NUL-terminated sẽ over-read ra ngoài struct.
                // Đường chuẩn check→plan luôn NUL-đúng; thiếu NUL ⇒ cắt tại
                // trần (fail-open giữ nguyên).
                let max_suggest =
                    (raw.suggest_len as usize).min(IME_MAX_ASSIST_SUGGEST.saturating_sub(1));
                let bytes = unsafe {
                    std::slice::from_raw_parts(raw.suggest.as_ptr().cast(), max_suggest + 1)
                };
                let nul = bytes
                    .iter()
                    .position(|&b| b == 0)
                    .unwrap_or(max_suggest)
                    .min(max_suggest);
                let suggest = String::from_utf8_lossy(&bytes[..nul]).to_string();
                PlanIssueRaw {
                    kind: raw.kind,
                    start: raw.start as usize,
                    end: raw.end as usize,
                    auto_fixable: raw.auto_fixable != 0,
                    confidence: raw.confidence.min(100) as u8,
                    suggest,
                }
            })
            .collect();
        let explicit = flags & IME_ASSIST_PLAN_EXPLICIT != 0;
        let issues = plan_issues_from_raw_ex(sentence, &raws, explicit);

        let Some(plan) = textvn_assist::plan_sentence_fix(sentence, &issues) else {
            return 0;
        };

        if plan.replacement.len() >= IME_MAX_SENTENCE_FIX_CHARS
            || plan.original_tail.len() >= IME_MAX_SENTENCE_FIX_CHARS
        {
            return 0;
        }

        let tail_chars: Vec<char> = plan.original_tail.chars().collect();
        let glyphs = if !inst.is_null() {
            let inst_ref = unsafe { &*inst };
            inst_ref.engine.glyph_len_of(&tail_chars) as u32
        } else {
            plan.delete_chars as u32
        };

        if glyphs == 0 {
            return 0;
        }

        // Audit vòng 1 (tháng 10-2026): số glyph cần xoá phải **trùng** số char
        // Unicode của phần bị xoá. Khi bảng mã xuất vẫn là Unicode thì luôn khớp;
        // bảng mã khác (VNI/TCVN3: 1 chữ Việt = 2 glyph) ⇒ Linux xoá theo CHAR sẽ
        // xoá thừa ⇒ **không có kế hoạch** (fail-safe — cùng triết lý với
        // `verify_delete_range` của Windows chặn ở biên document).
        if glyphs as usize != tail_chars.len() {
            return 0;
        }

        out.fixed_count = plan.fixed_count as u32;
        out.delete_from = plan.delete_from as u32;
        out.delete_chars = plan.delete_chars as u32;
        out.delete_glyphs = glyphs;
        copy_str_to_c_buf(&plan.replacement, &mut out.replacement);
        copy_str_to_c_buf(&plan.original_tail, &mut out.original_tail);

        1
    }))
    .unwrap_or(0)
}

/// P7 (vòng 54): GHI cặp sai→đúng user CHẤP NHẬN vào pending của engine
/// (learning). `from`/`to` UTF-8 ≤ 32 ký tự; từ có số/dấu câu bị từ chối
/// (IME_ERR_INVALID_ARG). Guard secure: ô mật khẩu không học (S3/G8).
#[no_mangle]
pub extern "C" fn ime_style_note_correction(
    inst: *mut ime_instance,
    from_utf8: *const u8,
    from_len: usize,
    to_utf8: *const u8,
    to_len: usize,
) -> i32 {
    if inst.is_null() || from_utf8.is_null() || to_utf8.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    if from_len == 0 || from_len > 128 || to_len == 0 || to_len > 128 {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    let from = match guarded(|| {
        String::from_utf8_lossy(unsafe { slice::from_raw_parts(from_utf8, from_len) }).to_string()
    }) {
        Some(f) => f,
        None => return IME_ERR_INVALID_ARG,
    };
    let to = match guarded(|| {
        String::from_utf8_lossy(unsafe { slice::from_raw_parts(to_utf8, to_len) }).to_string()
    }) {
        Some(t) => t,
        None => return IME_ERR_INVALID_ARG,
    };
    if from.trim() == to.trim() {
        return IME_ERR_INVALID_ARG;
    }
    match guarded(|| {
        inst.engine.style_note_correction(&from, &to);
    }) {
        Some(_) => IME_OK,
        None => IME_ERR_INTERNAL,
    }
}

/// P7 (vòng 54): DRAIN dữ liệu học pending (từ + cặp) dạng JSON rồi XÓA
/// pending — tray/IMK/settings gọi định kỳ để persist vào config.
/// `out_buf == NULL && buf_len == 0` → chỉ ghi `*out_len` cần thiết mà KHÔNG xóa pending.
/// Không pending → `*out_len = 0`, IME_OK.
#[no_mangle]
pub extern "C" fn ime_style_profile_drain(
    inst: *mut ime_instance,
    out_buf: *mut u8,
    buf_len: usize,
    out_len: *mut usize,
) -> i32 {
    if inst.is_null() || out_len.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    let json = match guarded(|| inst.engine.style_peek_json()) {
        Some(j) => j,
        None => return IME_ERR_INTERNAL,
    };
    let bytes = json.as_bytes();
    unsafe { *out_len = bytes.len() };
    if out_buf.is_null() {
        return IME_OK;
    }
    if bytes.len() > buf_len {
        return IME_ERR_INTERNAL; // buffer nhỏ hơn JSON — caller cấp lại (pending chưa xóa)
    }
    if !bytes.is_empty() {
        unsafe {
            slice::from_raw_parts_mut(out_buf, bytes.len()).copy_from_slice(bytes);
        }
        let _ = guarded(|| inst.engine.style_clear_pending());
    }
    IME_OK
}

/// SEL-5b (G19a) — nơi KHÔNG có engine (app macOS: Services menu chạy trong tiến trình app) cộng `n` lỗi vừa
/// sửa qua kiểm tra vùng chọn thẳng vào `style_profile.rsi.sel_fixes` của `config.json` ở `path_utf8`: đọc
/// bản đang có trên đĩa rồi gộp bằng ĐÚNG `merge_style_drain` (drain `{"rsi_delta":{"sel_fixes":n}}` — G22,
/// cùng luật với engine), ghi nguyên tử — không ghi đè phần học IMK vừa lưu. `n = 0`, chưa có config, tự học
/// đang tắt hoặc config hỏng ⇒ `IME_OK`, không ghi. Lỗi ghi ⇒ `IME_ERR_INTERNAL`.
#[no_mangle]
pub extern "C" fn ime_style_add_sel_fixes(path_utf8: *const u8, path_len: usize, n: u64) -> i32 {
    if path_utf8.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let path = unsafe { slice::from_raw_parts(path_utf8, path_len) };
    let Ok(path) = std::str::from_utf8(path) else {
        return IME_ERR_INVALID_ARG;
    };
    if n == 0 {
        return IME_OK;
    }
    let ok = guarded(|| {
        let drain = format!("{{\"rsi_delta\":{{\"sel_fixes\":{n}}}}}");
        // E196: cùng đường đọc-gộp-ghi so dấu vết tệp với engine.
        match textvn_config::doc::update_file_cas(std::path::Path::new(path), |config| {
            textvn_config::merge_style_drain(config, &drain)
        }) {
            Ok(_) => true,
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        }
    });
    match ok {
        Some(true) => IME_OK,
        _ => IME_ERR_INTERNAL,
    }
}

/// R2-152 — lưu dữ liệu học pending vào file `config.json` ở `path_utf8`: đường lưu của
/// macOS/Linux (Windows gộp ở tray). Ghi nguyên tử, quyền 0600 (`config::doc::atomic_write`);
/// pending chỉ bị xoá **sau khi** ghi xong, ghi lỗi thì lần sau thử lại.
/// Không có gì để lưu (pending rỗng, chưa bật `style_profile`, config hỏng) → `IME_OK`.
#[no_mangle]
pub extern "C" fn ime_style_profile_persist(
    inst: *mut ime_instance,
    path_utf8: *const u8,
    path_len: usize,
) -> i32 {
    if inst.is_null() || path_utf8.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    let path = unsafe { slice::from_raw_parts(path_utf8, path_len) };
    let Ok(path) = std::str::from_utf8(path) else {
        return IME_ERR_INVALID_ARG;
    };
    match guarded(|| persist_style_profile(&mut inst.engine, path)) {
        Some(true) => IME_OK,
        _ => IME_ERR_INTERNAL,
    }
}

/// Gộp phần học đang chờ của `engine` vào `config.json` ở `path` (ghi nguyên tử) rồi xoá phần chờ — MỘT thân cho
/// `ime_style_profile_persist` (engine của instance) và `ime_session_style_persist` (engine trong session, SF-18 —
/// G22). Không có gì mới / chưa có config ⇒ `true` (không ghi). `false` = lỗi đọc/ghi (phần chờ giữ nguyên).
pub(crate) fn persist_style_profile(engine: &mut textvn_core::Engine, path: &str) -> bool {
    let drain = engine.style_peek_json();
    // SEL-5b: lỗi vừa sửa từ kiểm tra vùng chọn (sự kiện hiếm) cũng đủ lý do ghi — nếu không,
    // `sel_fixes` chỉ xuống đĩa khi tình cờ có từ học được cùng lượt.
    if !drain.contains("\"word\"")
        && !drain.contains("\"from\"")
        && !drain.contains("\"rsi5\"")
        && textvn_config::parse_style_rsi_delta(&drain).is_zero()
    {
        return true;
    }
    // E196: đọc-gộp-ghi so dấu vết tệp — bảng cài đặt lưu config.json đúng lúc rời ô không bị đè mất.
    match textvn_config::doc::update_file_cas(std::path::Path::new(path), |config| {
        textvn_config::merge_style_drain(config, &drain)
    }) {
        Ok(true) => {
            engine.style_clear_pending();
            true
        }
        Ok(false) => true,
        // Chưa có config.json = chưa bật style_profile (mặc định tắt) — không có gì để lưu.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        Err(_) => false,
    }
}

/// P12 — Tìm kiếm emoji nhẹ (song ngữ VI/EN không dấu + nhóm `0` Gần đây, `1..=7` nhóm, `0xFF` tất cả).
///
/// - `inst` có thể `NULL` (trả thứ tự danh mục mặc định không MRU — tiện cho Tray/UI độc lập).
/// - `query_utf8` có thể `NULL` khi `query_len == 0` (truy vấn rỗng).
/// - Ghi các dòng UTF-8 dạng `glyph\tshortcode\tcategory\n` (kết thúc bằng NUL) vào `out_buf`,
///   luôn cắt tại ranh giới dòng (không bao giờ chẻ UTF-8). `*out_len` = số byte dữ liệu (không tính NUL).
#[no_mangle]
pub extern "C" fn ime_emoji_search(
    inst: *const ime_instance,
    query_utf8: *const u8,
    query_len: usize,
    category: u8,
    limit: u32,
    out_buf: *mut u8,
    buf_len: usize,
    out_len: *mut usize,
) -> i32 {
    if out_buf.is_null() || out_len.is_null() || buf_len == 0 {
        return IME_ERR_INVALID_ARG;
    }
    if query_len > 0 && query_utf8.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let query = if query_len == 0 {
        ""
    } else {
        // E178: giải mã UTF-8 trước (tối đa 512 byte), rồi mới cắt tại ranh giới char ≤ 128 byte
        // để ký tự tiếng Việt đa byte vắt qua byte 128 không làm rớt `IME_ERR_INVALID_ARG`.
        let bytes = unsafe { slice::from_raw_parts(query_utf8, query_len.min(512)) };
        let Ok(s) = std::str::from_utf8(bytes) else {
            return IME_ERR_INVALID_ARG;
        };
        let mut end = s.len().min(128);
        while end > 0 && !s.is_char_boundary(end) {
            end -= 1;
        }
        &s[..end]
    };
    let cap = (limit as usize).clamp(1, 320);
    let inst_ref = if inst.is_null() {
        None
    } else {
        Some(unsafe { &*inst })
    };
    let res = guarded(|| {
        let entries = match inst_ref {
            Some(i) => i.engine.emoji_search(query, category, cap),
            None => textvn_core::post::emoji_catalog::search_emojis(
                query,
                category,
                &textvn_core::post::emoji_catalog::EmojiMru::default(),
                cap,
            ),
        };
        let mut buf = Vec::with_capacity(buf_len.min(4096));
        for e in entries {
            let line_len = e.glyph.len() + 1 + e.shortcode.len() + 3; // \t + \t + digit + \n
            if buf.len() + line_len + 1 > buf_len {
                break;
            }
            buf.extend_from_slice(e.glyph.as_bytes());
            buf.push(b'\t');
            buf.extend_from_slice(e.shortcode.as_bytes());
            buf.push(b'\t');
            buf.push(b'0' + (e.category.min(9)));
            buf.push(b'\n');
        }
        buf
    });
    match res {
        Some(bytes) => {
            let n = bytes.len();
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_buf, n);
                *out_buf.add(n) = 0;
                *out_len = n;
            }
            IME_OK
        }
        None => {
            unsafe {
                *out_buf = 0;
                *out_len = 0;
            }
            IME_ERR_INTERNAL
        }
    }
}

/// P12 + G19 — Ghi nhận 1 emoji vừa chọn từ Emoji Picker (cập nhật MRU + Dream RSI).
/// G8: chỉ ghi nhận nếu glyph nằm trong danh mục tĩnh, không lưu văn bản tự do.
#[no_mangle]
pub extern "C" fn ime_emoji_record_use(
    inst: *mut ime_instance,
    glyph_utf8: *const u8,
    glyph_len: usize,
) -> i32 {
    if inst.is_null() || glyph_utf8.is_null() || glyph_len == 0 || glyph_len > 32 {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    let bytes = unsafe { slice::from_raw_parts(glyph_utf8, glyph_len) };
    let Ok(glyph) = std::str::from_utf8(bytes) else {
        return IME_ERR_INVALID_ARG;
    };
    match guarded(|| {
        inst.engine.emoji_record_use(glyph);
    }) {
        Some(()) => IME_OK,
        None => IME_ERR_INTERNAL,
    }
}

// ---- SF-1b (P0-6 §4): C ABI `ime_session_*` — thân hàm ở `session_abi.rs`; khai báo
// `#[no_mangle]` đặt ở đây để `textvn-cli verify` đối chiếu thứ tự export với header. ----

#[no_mangle]
pub extern "C" fn ime_session_new(
    cfg: *const ime_session_config_v1,
    out: *mut *mut ime_session,
) -> i32 {
    session_abi::ime_session_new_impl(cfg, out)
}

#[no_mangle]
pub extern "C" fn ime_session_free(s: *mut ime_session) {
    session_abi::ime_session_free_impl(s)
}

#[no_mangle]
pub extern "C" fn ime_session_event(
    s: *mut ime_session,
    ev: *const ime_session_event_v1,
    out: *mut ime_session_out_v1,
) -> i32 {
    session_abi::ime_session_event_impl(s, ev, out)
}

#[no_mangle]
pub extern "C" fn ime_session_reload_config(
    s: *mut ime_session,
    json: *const u8,
    len: usize,
) -> i32 {
    session_abi::ime_session_reload_config_impl(s, json, len)
}

/// E227: trước phím này có nên đối chiếu chữ quanh con trỏ (`IME_SEV_CONTEXT_CHECK`) không — 1/0.
#[no_mangle]
pub extern "C" fn ime_session_wants_context_check(
    s: *const ime_session,
    vk: u32,
    now_ms: u64,
) -> i32 {
    session_abi::ime_session_wants_context_check_impl(s, vk, now_ms)
}

/// SF-15c: năng lực client lúc chạy (`IME_SCAP_SURROUNDING_TEXT` / `IME_SCAP_DELETE_SURROUNDING`).
#[no_mangle]
pub extern "C" fn ime_session_set_client_caps(s: *mut ime_session, caps: u32) -> i32 {
    session_abi::ime_session_set_client_caps_impl(s, caps)
}

/// SF-16 / SF-15 (cutover): ngữ cảnh ô của phím sắp tới (vi_on < 0 = giữ nguyên chế độ).
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn ime_session_set_context(
    s: *mut ime_session,
    vi_on: i32,
    secure: i32,
    role: u32,
    caps: u32,
    engine_hint: i64,
    app_id: *const u8,
    app_id_len: usize,
    strategy_hint: i64,
    non_preedit: i32,
) -> i32 {
    session_abi::ime_session_set_context_impl(
        s,
        vi_on,
        secure,
        role,
        caps,
        engine_hint,
        app_id,
        app_id_len,
        strategy_hint,
        non_preedit,
    )
}

/// Bộ kiểm chính tả của OS (`ime_os_spell_v1`, NULL = gỡ ⇒ từ điển dựng sẵn) thành từ điển cho Trợ lý — MỘT
/// nguồn cho session (`ime_session_set_spell_provider`, SF-16c — G22).
pub(crate) type SpellDict =
    Option<std::sync::Arc<dyn textvn_assist::dict::Dictionary + Send + Sync>>;

pub(crate) fn spell_dictionary(provider: *const ime_os_spell_v1) -> Result<SpellDict, i32> {
    if provider.is_null() {
        return Ok(Some(textvn_dict::FallbackSpellChain::shared_arc()));
    }
    // SAFETY: adapter cấp provider hợp lệ trong lời gọi; struct được sao chép.
    let p = unsafe { *provider };
    if p.abi_version != IME_ABI_VERSION {
        return Err(IME_ERR_ABI);
    }
    Ok(Some(std::sync::Arc::new(SharedSpellProvider(
        CSpellProvider::new(p),
    ))))
}

/// SF-16c (P4-13): bộ kiểm chính tả của OS cho Trợ lý của engine trong session (NULL = từ điển dựng sẵn) — như
/// `ime_assist_set_spell_provider` của instance; adapter cutover gọi đúng chỗ mã cũ đăng ký provider.
#[no_mangle]
pub extern "C" fn ime_session_set_spell_provider(
    s: *mut ime_session,
    provider: *const ime_os_spell_v1,
) -> i32 {
    session_abi::ime_session_set_spell_provider_impl(s, provider)
}

/// SF-18 (G19): lưu hồ sơ học của engine do session sở hữu vào `config.json` ở `path` (UTF-8) — adapter cutover
/// gọi đúng lúc mã cũ gọi `ime_style_profile_persist` (rời ô / định kỳ). Session không có engine ⇒ `IME_OK`.
#[no_mangle]
pub extern "C" fn ime_session_style_persist(
    s: *mut ime_session,
    path_utf8: *const u8,
    path_len: usize,
) -> i32 {
    session_abi::ime_session_style_persist_impl(s, path_utf8, path_len)
}

/// MATH-2 (G22): lưu thay đổi cấu hình từ lệnh `IME_SCMD_IPC` (`ToggleMath`, `CycleMathMode`)
/// xuống `config.json` ở `path` (UTF-8) cho adapter Linux không chạy khay (IBus/Fcitx5).
#[no_mangle]
pub extern "C" fn ime_session_ipc_persist(
    s: *mut ime_session,
    msg_json: *const u8,
    msg_len: usize,
    path_utf8: *const u8,
    path_len: usize,
) -> i32 {
    session_abi::ime_session_ipc_persist_impl(s, msg_json, msg_len, path_utf8, path_len)
}

/// SEL-5b (G19a): cộng `n` lỗi vừa áp từ kiểm tra vùng chọn (bảng xem trước SEL-5 / sửa an toàn) vào
/// Dream RSI của engine trong session — adapter gọi ngay sau khi chèn văn bản đã sửa thành công, với
/// `fixes_applied` do `ime_document_report_apply_checked` trả. Chỉ đếm (G8).
#[no_mangle]
pub extern "C" fn ime_session_note_sel_fixes(s: *mut ime_session, n: u64) -> i32 {
    session_abi::ime_session_note_sel_fixes_impl(s, n)
}

/// SEL-5b (G19a): như [`ime_session_note_sel_fixes`] cho adapter còn dùng `ime_instance`.
#[no_mangle]
pub extern "C" fn ime_note_sel_fixes(inst: *mut ime_instance, n: u64) -> i32 {
    if inst.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let inst = unsafe { &mut *inst };
    match guarded(|| inst.engine.note_sel_fixes(n)) {
        Some(()) => IME_OK,
        None => IME_ERR_INTERNAL,
    }
}

/// EMOJI-5d: [`ime_emoji_ghost_hint`] cho adapter dùng `ime_session` (mọi adapter từ SF-23) — hint emoji
/// "hiển thị thêm" cạnh chữ mờ (EMOJI-5b), KHÔNG phải chữ Tab sẽ nối. Ghi glyph UTF-8 + NUL vào `out`;
/// trả số byte, 0 = không có hint / không vừa `cap` / session không có engine. Chỉ đọc, không log (G8).
#[no_mangle]
pub extern "C" fn ime_session_emoji_ghost_hint(
    s: *const ime_session,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    session_abi::ime_session_emoji_ghost_hint_impl(s, out, cap)
}

/// EMOJI-2b: danh sách glyph emoticon đang gợi ý (adapter vẽ bảng), cách nhau U+001F + NUL;
/// trả số glyph, 0 = bảng ẩn. Chỉ đọc, không log (G8).
#[no_mangle]
pub extern "C" fn ime_session_emoticon_suggestions(
    s: *const ime_session,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    session_abi::ime_session_emoticon_suggestions_impl(s, out, cap)
}

/// EMOJI-2b: số ký tự của emoticon trong document (để Replace khi accept); 0 = không có gợi ý.
#[no_mangle]
pub extern "C" fn ime_session_emoticon_suggest_len(s: *const ime_session) -> i32 {
    session_abi::ime_session_emoticon_suggest_len_impl(s)
}

/// EMOJI-2b: accept glyph thứ `idx` qua pipeline session (sự kiện IME_SEV_EMOJI_ACCEPT) — kết quả
/// ghi vào `out` chuẩn `ime_session_out_v1` (SetPreedit rỗng + DeleteBefore phần đã commit + Commit).
/// Trả 1 nếu có Commit/DeleteBefore, 0 = không có gợi ý / idx sai.
#[no_mangle]
pub extern "C" fn ime_session_emoji_accept_suggestion(
    s: *mut ime_session,
    idx: i32,
    out: *mut ime_session_out_v1,
) -> i32 {
    session_abi::ime_session_emoji_accept_suggestion_impl(s, idx, out)
}

/// EMOJI-2b: query picker hiện tại (word sau `:`); trả số byte ghi vào out, 0 = picker đóng.
#[no_mangle]
pub extern "C" fn ime_session_emoji_picker_query(
    s: *const ime_session,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    session_abi::ime_session_emoji_picker_query_impl(s, out, cap)
}

/// EMOJI-2b: số ký tự của query picker đã commit trong document (để DeleteBefore khi accept);
/// 0 = picker đóng.
#[no_mangle]
pub extern "C" fn ime_session_emoji_picker_committed_len(s: *const ime_session) -> i32 {
    session_abi::ime_session_emoji_picker_committed_len_impl(s)
}

/// EMOJI-2b: gợi ý picker — mỗi mục `glyph U+001F shortcode`, cách nhau U+001E + NUL; trả số mục.
#[no_mangle]
pub extern "C" fn ime_session_emoji_picker_suggestions(
    s: *const ime_session,
    limit: i32,
    out: *mut c_char,
    cap: usize,
) -> i32 {
    session_abi::ime_session_emoji_picker_suggestions_impl(s, limit, out, cap)
}

/// LOOP-1 phần 2b: bật/tắt đường chậm của session (adapter gọi `ime_session_poll_idle` lúc rảnh).
#[no_mangle]
pub extern "C" fn ime_session_set_idle_poll(s: *mut ime_session, on: i32) -> i32 {
    session_abi::ime_session_set_idle_poll_impl(s, on)
}

/// LOOP-1 phần 2b: chạy việc đường chậm trong `budget_us`; `pending` (NULL được) = còn việc chờ.
#[no_mangle]
pub extern "C" fn ime_session_poll_idle(
    s: *mut ime_session,
    budget_us: u32,
    now_ms: u64,
    out: *mut ime_session_out_v1,
    pending: *mut i32,
) -> i32 {
    session_abi::ime_session_poll_idle_impl(s, budget_us, now_ms, out, pending)
}

/// MATH-4 (G22): chuyển đổi công thức từ clipboard theo app/mode hiện hành của session + Dream RSI.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn ime_session_smart_paste(
    s: *mut ime_session,
    clip_utf8: *const u8,
    clip_len: usize,
    out_text: *mut u8,
    text_cap: usize,
    out_text_len: *mut usize,
    out_mathml: *mut u8,
    mathml_cap: usize,
    out_mathml_len: *mut usize,
    out_html: *mut u8,
    html_cap: usize,
    out_html_len: *mut usize,
) -> i32 {
    session_abi::ime_session_smart_paste_impl(
        s,
        clip_utf8,
        clip_len,
        out_text,
        text_cap,
        out_text_len,
        out_mathml,
        mathml_cap,
        out_mathml_len,
        out_html,
        html_cap,
        out_html_len,
    )
}

// ---- SF-3 (P0-6 §5 compose): planner preedit/commit dùng chung — thân ở `compose_abi.rs`. ----

#[no_mangle]
pub extern "C" fn ime_compose_plan(
    policy: u32,
    cur: *const u32,
    cur_len: usize,
    key_kind: u32,
    key_ch: u32,
    r: *const ime_result_v1,
    out: *mut ime_compose_plan_v1,
) -> i32 {
    compose_abi::ime_compose_plan_impl(policy, cur, cur_len, key_kind, key_ch, r, out)
}

// ---- SF-3 pha 3b: kế hoạch áp outcome cho macOS IMK — thân ở `imk_abi.rs`. ----

#[no_mangle]
pub extern "C" fn ime_imk_plan(input: *const ime_imk_input_v1, out: *mut ime_imk_plan_v1) -> i32 {
    imk_abi::ime_imk_plan_impl(input, out)
}

// ---- SF-4 (P0-6 §5 ghost): cổng + nhãn xem trước chữ mờ — thân ở `ghost_abi.rs`. ----

#[no_mangle]
pub extern "C" fn ime_ghost_label(
    ghost: *const u8,
    len: usize,
    gates: u32,
    out: *mut u8,
    cap: usize,
) -> i32 {
    ghost_abi::ime_ghost_label_impl(ghost, len, gates, out, cap)
}

// ---- SF-5 (P0-6 §5 assist): luật phím bảng gợi ý sống + idle — thân ở `assist_policy_abi.rs`. ----

#[no_mangle]
pub extern "C" fn ime_assist_live_key(vk: u32, ch: u32, mods: u32) -> i32 {
    assist_policy_abi::ime_assist_live_key_impl(vk, ch, mods)
}

#[no_mangle]
pub extern "C" fn ime_assist_idle_arms(vk: u32, ch: u32, mods: u32, vi_on: i32) -> i32 {
    assist_policy_abi::ime_assist_idle_arms_impl(vk, ch, mods, vi_on)
}

#[no_mangle]
pub extern "C" fn ime_assist_undo_key(vk: u32, mods: u32, mac: i32) -> i32 {
    assist_policy_abi::ime_assist_undo_key_impl(vk, mods, mac)
}

#[no_mangle]
pub extern "C" fn ime_assist_undo_valid(applied_ms: u64, now_ms: u64) -> i32 {
    assist_policy_abi::ime_assist_undo_valid_impl(applied_ms, now_ms)
}

/// SF-10 mục 5 (E108): app có bị tắt Trợ lý riêng (`assist.per_app`) không — luật chung 3 OS.
/// `cfg`/`len` = JSON dạng config; `app_id` C string UTF-8. NULL ⇒ 0.
#[no_mangle]
pub extern "C" fn ime_assist_app_disabled(
    cfg: *const u8,
    len: usize,
    app_id: *const c_char,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if cfg.is_null() || app_id.is_null() {
            return 0;
        }
        let cfg = unsafe { slice::from_raw_parts(cfg, len) };
        let app = unsafe { std::ffi::CStr::from_ptr(app_id) };
        assist_policy_abi::ime_assist_app_disabled_impl(cfg, app.to_bytes())
    }))
    .unwrap_or(0)
}

// ---- E116 (SF-14): IMK — PASS khi marked còn mở có giữ buffer câu không (`textvn_session::imk`) ----

/// 1 = phím sinh chữ (space, dấu câu, chữ; không chord Cmd/Ctrl/Option/Meta) ⇒ adapter chốt marked rồi GIỮ
/// engine (app chèn đúng ký tự engine đã ghi); 0 = reset engine như cũ (điều hướng, F-key, chord). Lỗi
/// nội bộ ⇒ 0 (fail-safe: reset như trước E116).
#[no_mangle]
pub extern "C" fn ime_imk_pass_keeps_sentence(vk: u32, ch: u32, mods: u32) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        i32::from(textvn_session::imk::pass_keeps_sentence(vk, ch, mods))
    }))
    .unwrap_or(0)
}

// ---- SF-12 (G22): ánh xạ phím Linux một nguồn (`textvn_session::xkb`) ----

/// keysym X11/XKB → `(vk, ch)` chuẩn của engine (P0-2 §1) cho IBus/Fcitx5/phím sống Trợ lý Linux.
/// `toolkit_ch` = Unicode theo bảng của toolkit (`ibus_keyval_to_unicode`, `Key::keySymToUnicode`;
/// 0 = không biết ⇒ bảng dựng sẵn). `vk`/`ch` NULL ⇒ `IME_ERR_INVALID_ARG`; panic nội bộ ⇒ `(0, 0)` + `IME_ERR_INTERNAL`.
#[no_mangle]
pub extern "C" fn ime_keysym_to_vk_ch(
    keysym: u32,
    toolkit_ch: u32,
    vk: *mut u32,
    ch: *mut u32,
) -> i32 {
    if vk.is_null() || ch.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let (rc, (v, c)) = match catch_unwind(AssertUnwindSafe(|| {
        textvn_session::xkb::keysym_to_vk_ch_with(keysym, toolkit_ch)
    })) {
        Ok(pair) => (IME_OK, pair),
        Err(_) => (IME_ERR_INTERNAL, (0, 0)),
    };
    // SAFETY: `vk`/`ch` khác NULL (kiểm ở trên), caller cấp ô u32 hợp lệ (hợp đồng header).
    unsafe {
        *vk = v;
        *ch = c;
    }
    rc
}

// ---- SF-7 (P0-6 §5): bộ chọn Emoji dùng chung — cài đặt ở `emoji_picker_abi` ----

/// Tạo bộ chọn (`IME_EPK_LAYOUT_GRID` / `IME_EPK_LAYOUT_LIST` / `IME_EPK_LAYOUT_BROWSER`).
#[no_mangle]
pub extern "C" fn ime_emoji_picker_new(layout: u32, out: *mut *mut ime_emoji_picker) -> i32 {
    emoji_picker_abi::ime_emoji_picker_new_impl(layout, out)
}

/// Giải phóng (NULL = bỏ qua).
#[no_mangle]
pub extern "C" fn ime_emoji_picker_free(p: *mut ime_emoji_picker) {
    emoji_picker_abi::ime_emoji_picker_free_impl(p)
}

/// Mở ở nhóm Gần đây (MRU của engine `inst`).
#[no_mangle]
pub extern "C" fn ime_emoji_picker_open(
    p: *mut ime_emoji_picker,
    inst: *const ime_instance,
) -> i32 {
    emoji_picker_abi::ime_emoji_picker_open_impl(p, inst)
}

/// Đóng + xoá ô tìm (G8).
#[no_mangle]
pub extern "C" fn ime_emoji_picker_close(p: *mut ime_emoji_picker) -> i32 {
    emoji_picker_abi::ime_emoji_picker_close_impl(p)
}

/// Chuyển nhóm (click tab).
#[no_mangle]
pub extern "C" fn ime_emoji_picker_switch_category(
    p: *mut ime_emoji_picker,
    inst: *const ime_instance,
    category: u32,
) -> i32 {
    emoji_picker_abi::ime_emoji_picker_switch_category_impl(p, inst, category)
}

/// Cuộn `rows` hàng (bánh xe chuột).
#[no_mangle]
pub extern "C" fn ime_emoji_picker_scroll(p: *mut ime_emoji_picker, rows: i32) -> i32 {
    emoji_picker_abi::ime_emoji_picker_scroll_impl(p, rows)
}

/// Một phím chuẩn hoá (`IME_EPK_KEY_*`). `IME_EPK_COMMIT` ⇒ glyph đã ở `glyph_out`.
#[no_mangle]
pub extern "C" fn ime_emoji_picker_key(
    p: *mut ime_emoji_picker,
    inst: *mut ime_instance,
    key: u32,
    ch: u32,
    glyph_out: *mut u8,
    glyph_cap: usize,
    glyph_len: *mut usize,
) -> i32 {
    emoji_picker_abi::ime_emoji_picker_key_impl(p, inst, key, ch, glyph_out, glyph_cap, glyph_len)
}

/// Chọn trực tiếp mục `idx` (click chuột).
#[no_mangle]
pub extern "C" fn ime_emoji_picker_pick(
    p: *mut ime_emoji_picker,
    inst: *mut ime_instance,
    idx: u32,
    glyph_out: *mut u8,
    glyph_cap: usize,
    glyph_len: *mut usize,
) -> i32 {
    emoji_picker_abi::ime_emoji_picker_pick_impl(p, inst, idx, glyph_out, glyph_cap, glyph_len)
}

/// Ảnh chụp để vẽ (adapter đặt `out->abi_version`).
#[no_mangle]
pub extern "C" fn ime_emoji_picker_view(
    p: *const ime_emoji_picker,
    out: *mut ime_emoji_view_v1,
) -> i32 {
    emoji_picker_abi::ime_emoji_picker_view_impl(p, out)
}

/// EMOJI-6e: chi tiết một glyph (shortcode + từ khoá VI/EN) cho khung chi tiết của Bảng Emoji đầy đủ.
#[no_mangle]
pub extern "C" fn ime_emoji_entry_detail(
    glyph: *const u8,
    glyph_len: usize,
    out: *mut emoji_picker_abi::ime_emoji_detail_v1,
) -> i32 {
    // REVIEW-6e CHAN: bọc catch_unwind — panic qua FFI là UB, phải biến thành mã lỗi.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        emoji_picker_abi::ime_emoji_entry_detail_impl(glyph, glyph_len, out)
    }))
    .unwrap_or(IME_ERR_INTERNAL)
}

/// Kiểm tra app Linux có phải terminal đã biết hay không (`0` / `1`).
#[no_mangle]
pub extern "C" fn ime_field_is_terminal_linux(app_id: *const c_char) -> i32 {
    field_detect_abi::ime_field_is_terminal_linux_impl(app_id)
}

/// Phân loại ô nhập Linux AT-SPI (`textvn-field-detect::rules_linux`).
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn ime_field_classify_linux(
    app_id: *const c_char,
    role_name: *const c_char,
    state_flags: u64,
    name: *const c_char,
    description: *const c_char,
    out_role: *mut u32,
    out_secure: *mut u32,
    out_strategy_hint: *mut i64,
) -> i32 {
    field_detect_abi::ime_field_classify_linux_impl(
        app_id,
        role_name,
        state_flags,
        name,
        description,
        out_role,
        out_secure,
        out_strategy_hint,
    )
}

/// Kiểm tra bundle ID macOS có thuộc danh sách terminal chuẩn hay không (`0` / `1`).
#[no_mangle]
pub extern "C" fn ime_field_is_terminal_mac(bundle_id: *const c_char) -> i32 {
    field_detect_abi::ime_field_is_terminal_mac_impl(bundle_id)
}

/// Phân loại snapshot Accessibility macOS (`textvn-field-detect::rules_mac`).
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn ime_field_classify_mac(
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
    field_detect_abi::ime_field_classify_mac_impl(
        role,
        subrole,
        placeholder,
        description,
        title,
        identifier,
        secure_input_mode,
        out_role,
        out_secure,
    )
}

/// Chuẩn hoá app ID macOS (`bundle_id` chữ thường → fallback `executable_name` → `"unknown"`).
#[no_mangle]
pub extern "C" fn ime_field_normalize_app_id_mac(
    bundle_id: *const c_char,
    executable_name: *const c_char,
    out: *mut u8,
    cap: usize,
) -> i32 {
    field_detect_abi::ime_field_normalize_app_id_mac_impl(bundle_id, executable_name, out, cap)
}

/// Giải đường dẫn Unix socket IPC trên Linux kèm guard C9 (`XDG_RUNTIME_DIR` → `XDG_CONFIG_HOME` → `HOME` → `/tmp/textvn-<uid>`).
#[no_mangle]
pub extern "C" fn ime_ipc_resolve_linux_socket_path(
    custom_path: *const c_char,
    xdg_runtime_dir: *const c_char,
    xdg_config_home: *const c_char,
    home: *const c_char,
    uid: u32,
    out: *mut u8,
    cap: usize,
) -> i32 {
    ipc_abi::ime_ipc_resolve_linux_socket_path_impl(
        custom_path,
        xdg_runtime_dir,
        xdg_config_home,
        home,
        uid,
        out,
        cap,
    )
}

/// Giải đường dẫn Unix socket IPC trên macOS (`custom_path` hoặc `$HOME/Library/Application Support/TextVN/ipc.sock`).
#[no_mangle]
pub extern "C" fn ime_ipc_resolve_macos_socket_path(
    custom_path: *const c_char,
    home: *const c_char,
    out: *mut u8,
    cap: usize,
) -> i32 {
    ipc_abi::ime_ipc_resolve_macos_socket_path_impl(custom_path, home, out, cap)
}

/* ---- SEL-1 (P0-9 §3 / G22): kiểm tra & áp sửa toàn văn bản bôi đen ---- */

#[no_mangle]
pub extern "C" fn ime_document_check_v1(
    text_utf8: *const u8,
    text_len: usize,
    policy: *const ime_document_policy_v1,
    provider: *const ime_os_spell_v1,
    inst: *const ime_instance,
    out_report: *mut *mut ime_document_report,
) -> i32 {
    document_abi::ime_document_check_v1_impl(
        text_utf8, text_len, policy, provider, inst, out_report,
    )
}

#[no_mangle]
pub extern "C" fn ime_document_report_free(report: *mut ime_document_report) {
    document_abi::ime_document_report_free_impl(report)
}

#[no_mangle]
pub extern "C" fn ime_document_report_summary(
    report: *const ime_document_report,
    out_status: *mut u32,
    out_total_chars: *mut u32,
    out_edit_count: *mut u32,
) -> i32 {
    document_abi::ime_document_report_summary_impl(
        report,
        out_status,
        out_total_chars,
        out_edit_count,
    )
}

#[no_mangle]
pub extern "C" fn ime_document_report_get_edit(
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
    document_abi::ime_document_report_get_edit_impl(
        report, index, out_meta, orig_buf, orig_cap, repl_buf, repl_cap, msg_buf, msg_cap,
    )
}

#[no_mangle]
pub extern "C" fn ime_document_report_apply(
    report: *const ime_document_report,
    selected_flags: *const u8,
    selected_len: usize,
    safe_only: i32,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> i32 {
    document_abi::ime_document_report_apply_impl(
        report,
        selected_flags,
        selected_len,
        safe_only,
        out_buf,
        out_cap,
        out_len,
    )
}

#[no_mangle]
pub extern "C" fn ime_document_report_apply_checked(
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
    document_abi::ime_document_report_apply_checked_impl(
        report,
        current_utf8,
        current_len,
        selected_flags,
        selected_len,
        safe_only,
        out_buf,
        out_cap,
        out_len,
        out_fixes_applied,
    )
}

/// Bọc Rust cho [`ime_assist_sentence_tail`]: câu engine đang giữ (tối đa `max_chars`), rỗng khi lỗi. Một chỗ cho các
/// adapter Rust giữ `ime_instance` (TSF, hook).
#[must_use]
pub fn sentence_tail_string(inst: *mut ime_instance, max_chars: usize) -> String {
    let mut needed = 0usize;
    if ime_assist_sentence_tail(inst, max_chars, std::ptr::null_mut(), 0, &mut needed) != IME_OK
        || needed == 0
    {
        return String::new();
    }
    let mut buf = vec![0u8; needed + 1];
    let mut actual = 0usize;
    let status = ime_assist_sentence_tail(
        inst,
        max_chars,
        buf.as_mut_ptr().cast(),
        buf.len(),
        &mut actual,
    );
    if status != IME_OK {
        return String::new();
    }
    buf.truncate(actual);
    String::from_utf8(buf).unwrap_or_default()
}

/// Bọc Rust cho [`ime_assist_glyph_len`]; lỗi ⇒ 0 (kế hoạch sửa bị từ chối, không xoá lệch — Q-5).
#[must_use]
pub fn glyph_len_or_zero(inst: *mut ime_instance, text: &str) -> usize {
    let mut out = 0usize;
    if ime_assist_glyph_len(inst, text.as_ptr().cast(), text.len(), &mut out) == IME_OK {
        out
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ENT-POLICY-1 âm/biên: đối số rỗng ⇒ IME_ERR_INVALID_ARG; máy không có chính sách ⇒ 0 byte,
    /// chuỗi rỗng kết thúc NUL (bộ đệm 1 byte vẫn đủ).
    /// ENT-POLICY-1 âm: NULL ⇒ lỗi; máy không có chính sách ⇒ mọi khoá 0.
    /// ENT-POLICY-1: JSON hiển thị — máy không có chính sách ⇒ trả nguyên văn; đối số rỗng/thiếu chỗ ⇒ lỗi.
    #[test]
    fn ent_policy_display_json_abi() {
        let user = br#"{"config_version":1,"method":"vni"}"#;
        let mut out = [0 as std::ffi::c_char; 128];
        assert_eq!(
            ime_policy_display_json(std::ptr::null(), 0, out.as_mut_ptr(), 128),
            IME_ERR_INVALID_ARG
        );
        let mut tiny = [0 as std::ffi::c_char; 4];
        if textvn_config::policy::machine_policy().is_empty() {
            let n = ime_policy_display_json(user.as_ptr(), user.len(), out.as_mut_ptr(), 128);
            assert_eq!(n as usize, user.len());
            let got = unsafe { std::ffi::CStr::from_ptr(out.as_ptr()) }
                .to_str()
                .unwrap();
            assert_eq!(got.as_bytes(), user);
            assert_eq!(
                ime_policy_display_json(user.as_ptr(), user.len(), tiny.as_mut_ptr(), 4),
                IME_ERR_INVALID_ARG
            );
        }
    }

    /// DIAG-110: tóm tắt chẩn đoán qua C ABI — JSON hợp lệ có 3 nhóm; đối số sai / thiếu chỗ ⇒ lỗi.
    #[test]
    fn diag110_summary_json_abi() {
        let mut out = vec![0 as std::ffi::c_char; 8192];
        let n = ime_diag_summary_json(out.as_mut_ptr(), out.len());
        assert!(n > 0);
        let s = unsafe { std::ffi::CStr::from_ptr(out.as_ptr()) }
            .to_str()
            .unwrap();
        let v: serde_json::Value = serde_json::from_str(s).unwrap();
        for k in ["config", "policy", "panic"] {
            assert!(v.get(k).is_some(), "thiếu {k}");
        }
        assert_eq!(
            ime_diag_summary_json(std::ptr::null_mut(), 10),
            IME_ERR_INVALID_ARG
        );
        let mut tiny = [0 as std::ffi::c_char; 4];
        assert_eq!(
            ime_diag_summary_json(tiny.as_mut_ptr(), tiny.len()),
            IME_ERR_INVALID_ARG
        );
    }

    /// AUDIT-110: ghi chỉ khoá đổi qua C ABI — dương (khoá đổi có, khoá không đổi không), âm (JSON hỏng / con
    /// trỏ NULL / giá trị sai schema ⇒ mã lỗi, tệp giữ nguyên).
    #[test]
    fn audit110_config_write_changes_abi() {
        let dir = std::env::temp_dir().join(format!("textvn-ffi-a110-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("config.json");
        let _ = std::fs::remove_file(&path);
        let p = path.to_string_lossy().into_owned();
        let old = br#"{"method":"telex","non_preedit":false}"#;
        let new = br#"{"method":"telex","non_preedit":true}"#;
        assert_eq!(
            ime_config_write_changes(
                p.as_ptr(),
                p.len(),
                old.as_ptr(),
                old.len(),
                new.as_ptr(),
                new.len()
            ),
            IME_OK
        );
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(v["non_preedit"], true);
        assert!(v.get("method").is_none());
        let bad = br#"{"method":"khong-co"}"#;
        assert_eq!(
            ime_config_write_changes(
                p.as_ptr(),
                p.len(),
                old.as_ptr(),
                old.len(),
                bad.as_ptr(),
                bad.len()
            ),
            IME_ERR_CONFIG
        );
        let broken = b"{oops";
        assert_eq!(
            ime_config_write_changes(
                p.as_ptr(),
                p.len(),
                broken.as_ptr(),
                broken.len(),
                new.as_ptr(),
                new.len()
            ),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_config_write_changes(
                std::ptr::null(),
                0,
                old.as_ptr(),
                old.len(),
                new.as_ptr(),
                new.len()
            ),
            IME_ERR_INVALID_ARG
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// U-7: luật gõ tắt macOS đi qua C ABI — dương, âm, biên (mốc 32/64, ký tự ngoài BMP, độ dài 0 với NULL).
    #[test]
    fn u7_macro_validate_abi() {
        let v = |t: &str, e: &str| ime_macro_validate(t.as_ptr(), t.len(), e.as_ptr(), e.len());
        assert_eq!(v("vn", "Việt Nam"), IME_OK);
        assert_eq!(v("", "x"), 2);
        assert_eq!(v("a b", "x"), 3);
        assert_eq!(v(&"a".repeat(33), "x"), 4);
        assert_eq!(v(&"a".repeat(32), "x"), IME_OK, "biên 32");
        assert_eq!(v("dc", ""), 5);
        assert_eq!(v("x", &"ệ".repeat(65)), 6);
        assert_eq!(
            v("x", &"ệ".repeat(64)),
            IME_OK,
            "biên 64 ký tự, không phải byte"
        );
        assert_eq!(
            v("x", &"😀".repeat(64)),
            IME_OK,
            "ký tự ngoài BMP là một ký tự"
        );
        // Độ dài 0 cho phép NULL (Swift gửi mảng rỗng).
        assert_eq!(ime_macro_validate(std::ptr::null(), 0, b"x".as_ptr(), 1), 2);
        assert_eq!(v("#bad", "x"), 8);
        assert_eq!(v("a=b", "x"), 8);
        // Âm: NULL với độ dài > 0, không phải UTF-8.
        assert_eq!(
            ime_macro_validate(std::ptr::null(), 3, b"x".as_ptr(), 1),
            IME_ERR_INVALID_ARG
        );
        let bad = [0xffu8, 0xfe];
        assert_eq!(
            ime_macro_validate(bad.as_ptr(), 2, b"x".as_ptr(), 1),
            IME_ERR_INVALID_ARG
        );
        // Câu báo lỗi: đúng chữ cũ của Swift, đủ chỗ / thiếu chỗ / mã lạ / NULL.
        let msg = |code: i32, cap: usize| -> (i32, String) {
            let mut buf = vec![0 as std::ffi::c_char; cap];
            let n = ime_macro_error_message(code, buf.as_mut_ptr(), cap);
            let s = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()) }
                .to_string_lossy()
                .into_owned();
            (n, s)
        };
        assert_eq!(msg(4, 256).1, "chữ gõ tắt dài quá 32 ký tự");
        assert_eq!(msg(6, 256).1, "nội dung dài quá 64 ký tự");
        assert_eq!(msg(2, 4).0, IME_ERR_INVALID_ARG, "thiếu chỗ");
        assert_eq!(msg(99, 256).0, IME_ERR_INVALID_ARG, "mã lạ");
        assert_eq!(
            ime_macro_error_message(2, std::ptr::null_mut(), 8),
            IME_ERR_INVALID_ARG
        );
    }

    /// U-10 (E165): nút "Mặc định" qua C ABI — dương (khoá tuỳ chọn bị xoá, gõ tắt giữ), âm (con trỏ NULL, không
    /// phải UTF-8), biên (tệp chưa có ⇒ tạo tệp tối thiểu; gọi lặp lại không đổi).
    #[test]
    fn u10_config_reset_keys_abi() {
        let dir = std::env::temp_dir().join(format!("textvn-ffi-u10-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("config.json");
        std::fs::write(
            &path,
            r#"{"config_version":1,"method":"vni","quick_telex":true,"macros":[{"trigger":"a","expand":"b"}]}"#,
        )
        .unwrap();
        let p = path.to_string_lossy().into_owned();
        assert_eq!(ime_config_reset_keys(p.as_ptr(), p.len()), IME_OK);
        let read = || -> serde_json::Value {
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
        };
        let v = read();
        assert!(
            v.get("method").is_none() && v.get("quick_telex").is_none(),
            "{v}"
        );
        assert_eq!(v["macros"][0]["trigger"], "a", "gõ tắt được giữ");
        // Biên: gọi lặp lại giữ nguyên kết quả.
        assert_eq!(ime_config_reset_keys(p.as_ptr(), p.len()), IME_OK);
        assert_eq!(read(), v);
        // Biên: tệp chưa có ⇒ tạo tệp tối thiểu, không ghi khoá tuỳ chọn.
        let _ = std::fs::remove_file(&path);
        assert_eq!(ime_config_reset_keys(p.as_ptr(), p.len()), IME_OK);
        assert_eq!(read(), serde_json::json!({"config_version": 1}));
        // Âm.
        assert_eq!(
            ime_config_reset_keys(std::ptr::null(), 0),
            IME_ERR_INVALID_ARG
        );
        let bad = [0xffu8, 0xfe, 0xfd];
        assert_eq!(
            ime_config_reset_keys(bad.as_ptr(), bad.len()),
            IME_ERR_INVALID_ARG
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ent_policy_is_locked_abi() {
        assert_eq!(ime_policy_is_locked(std::ptr::null()), IME_ERR_INVALID_ARG);
        if textvn_config::policy::machine_policy().is_empty() {
            assert_eq!(ime_policy_is_locked(c"method".as_ptr()), 0);
            assert_eq!(ime_policy_is_locked(c"assist.mode".as_ptr()), 0);
        }
    }

    #[test]
    fn ent_policy_locked_keys_abi() {
        assert_eq!(
            ime_policy_locked_keys(std::ptr::null_mut(), 16),
            IME_ERR_INVALID_ARG
        );
        let mut one = [7 as std::ffi::c_char; 1];
        assert_eq!(
            ime_policy_locked_keys(one.as_mut_ptr(), 0),
            IME_ERR_INVALID_ARG
        );
        if textvn_config::policy::machine_policy().is_empty() {
            assert_eq!(ime_policy_locked_keys(one.as_mut_ptr(), 1), 0);
            assert_eq!(one[0], 0);
        }
    }
    use std::mem::{offset_of, size_of};

    /// E116 (SF-14): luật giữ buffer câu khi PASS có marked — cùng một nguồn cho session IMK và Swift cũ.
    #[test]
    fn e116_imk_pass_keeps_sentence_abi() {
        assert_eq!(ime_imk_pass_keeps_sentence(0x20, u32::from(b' '), 0), 1);
        assert_eq!(ime_imk_pass_keeps_sentence(0xBE, u32::from(b'.'), 0), 1);
        assert_eq!(ime_imk_pass_keeps_sentence(0x25, 0, 0), 0, "mũi tên");
        assert_eq!(
            ime_imk_pass_keeps_sentence(0x56, u32::from(b'v'), 0x8),
            0,
            "Cmd+V"
        );
    }

    /// SF-12 (G22): ánh xạ phím Linux một nguồn qua C ABI — NULL bị từ chối, toolkit chỉ góp `ch`.
    #[test]
    fn sf12_keysym_to_vk_ch_abi() {
        let (mut vk, mut ch) = (7u32, 7u32);
        assert_eq!(ime_keysym_to_vk_ch(0xff0d, 0x0d, &mut vk, &mut ch), IME_OK);
        assert_eq!(
            (vk, ch),
            (0x0D, 0),
            "Return: luật phím một nguồn bỏ qua toolkit_ch"
        );
        assert_eq!(
            ime_keysym_to_vk_ch(u32::from(b'a'), 0, &mut vk, &mut ch),
            IME_OK
        );
        assert_eq!((vk, ch), (u32::from(b'A'), u32::from(b'a')));
        assert_eq!(ime_keysym_to_vk_ch(0x1b1, 0x105, &mut vk, &mut ch), IME_OK);
        assert_eq!((vk, ch), (0, 0x105), "Latin-2 theo bảng toolkit");
        assert_eq!(
            ime_keysym_to_vk_ch(0x61, 0, std::ptr::null_mut(), &mut ch),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_keysym_to_vk_ch(0x61, 0, &mut vk, std::ptr::null_mut()),
            IME_ERR_INVALID_ARG
        );
    }

    /// SF-10 mục 2b-1: lọc kết quả kiểm câu theo luật chung qua C ABI (Linux/macOS/TSF dùng chung).
    #[test]
    fn sf10_assist_filter_result_one_source() {
        let mut res: ime_assist_result_v1 = unsafe { std::mem::zeroed() };
        res.abi_version = IME_ABI_VERSION;
        let s = "tôi đi học tôi đi học";
        let c = std::ffi::CString::new(s).unwrap();
        assert_eq!(ime_assist_check(c.as_ptr(), s.len(), &mut res), IME_OK);
        let l6 = |r: &ime_assist_result_v1| {
            r.issues[..r.count as usize]
                .iter()
                .any(|i| i.kind == IME_ASSIST_KIND_LOWERCASE_SENTENCE)
        };
        assert!(l6(&res), "câu thường đầu phải có L6");
        let before = res.count as i32;
        // Tự viết hoa tắt ⇒ giữ nguyên.
        let mut keep = res;
        assert_eq!(
            ime_assist_filter_result(c.as_ptr(), s.len(), IME_ACHECK_TRIGGER, 0, &mut keep),
            before
        );
        // D16 ⇒ bỏ L6 (kể cả khi không truyền câu).
        let mut d16 = res;
        let n = ime_assist_filter_result(std::ptr::null(), 0, IME_ACHECK_TRIGGER, 1, &mut d16);
        assert_eq!(n, before - 1);
        assert!(!l6(&d16));
        // Câu thiếu từ ⇒ rỗng ở TRIGGER, giữ ở ON_DEMAND.
        let short = "tôi đi";
        let mut t = res;
        assert_eq!(
            ime_assist_filter_result(
                short.as_ptr().cast(),
                short.len(),
                IME_ACHECK_TRIGGER,
                0,
                &mut t
            ),
            0
        );
        let mut o = res;
        assert_eq!(
            ime_assist_filter_result(
                short.as_ptr().cast(),
                short.len(),
                IME_ACHECK_ON_DEMAND,
                0,
                &mut o
            ),
            before
        );
        // Tham số sai.
        assert_eq!(
            ime_assist_filter_result(std::ptr::null(), 0, 9, 0, &mut o),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_assist_filter_result(std::ptr::null(), 0, 0, 0, std::ptr::null_mut()),
            IME_ERR_INVALID_ARG
        );
    }

    // ---- P0-2 §6: CI enforce kích thước & thứ tự field ----
    #[test]
    fn abi_sizes_match_contract() {
        assert_eq!(size_of::<ime_result_v1>(), 532);
        assert_eq!(size_of::<ime_key_v1>(), 20);
    }

    #[test]
    fn abi_result_field_offsets() {
        assert_eq!(offset_of!(ime_result_v1, abi_version), 0);
        assert_eq!(offset_of!(ime_result_v1, action), 4);
        assert_eq!(offset_of!(ime_result_v1, delete_count), 8);
        assert_eq!(offset_of!(ime_result_v1, insert_len), 10);
        assert_eq!(offset_of!(ime_result_v1, preedit_len), 12);
        assert_eq!(offset_of!(ime_result_v1, cursor_left), 14);
        assert_eq!(offset_of!(ime_result_v1, flags), 16);
        assert_eq!(offset_of!(ime_result_v1, insert), 20);
        assert_eq!(offset_of!(ime_result_v1, preedit), 20 + 64 * 4);
    }

    #[test]
    fn abi_key_field_offsets() {
        assert_eq!(offset_of!(ime_key_v1, abi_version), 0);
        assert_eq!(offset_of!(ime_key_v1, vk), 4);
        assert_eq!(offset_of!(ime_key_v1, ch), 8);
        assert_eq!(offset_of!(ime_key_v1, mods), 12);
        assert_eq!(offset_of!(ime_key_v1, key_down), 16);
        assert_eq!(offset_of!(ime_key_v1, is_repeat), 17);
        assert_eq!(offset_of!(ime_key_v1, is_injected), 18);
        assert_eq!(offset_of!(ime_key_v1, _reserved), 19);
    }

    fn new_default() -> *mut ime_instance {
        let mut inst: *mut ime_instance = std::ptr::null_mut();
        let rc = ime_instance_new(std::ptr::null(), 0, &mut inst);
        assert_eq!(rc, IME_OK);
        assert!(!inst.is_null());
        inst
    }

    fn key_char(inst: *mut ime_instance, c: char) -> ime_result_v1 {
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
        let mut out = ime_result_v1::zeroed_pass();
        let rc = ime_key(inst, &k, &mut out);
        assert_eq!(rc, IME_OK);
        out
    }

    fn result_text(r: &ime_result_v1) -> String {
        r.insert[..r.insert_len as usize]
            .iter()
            .filter_map(|&u| char::from_u32(u))
            .collect()
    }

    fn resolve_context(app_id: *const c_char, field_role: u32, caps: u32) -> ime_context_v1 {
        ime_context_v1 {
            abi_version: IME_ABI_VERSION,
            enabled: 1,
            secure: 0,
            field_role,
            caps,
            app_id,
            element_name: std::ptr::null(),
            hint: -1,
        }
    }

    #[test]
    fn flow_new_key_reset_free() {
        let inst = new_default();
        let mut buf: Vec<char> = Vec::new();
        for c in "dduocj".chars() {
            let r = key_char(inst, c);
            match r.action {
                ACTION_PASS => buf.push(c),
                ACTION_REPLACE => {
                    buf.truncate(buf.len() - r.delete_count as usize);
                    buf.extend(result_text(&r).chars());
                }
                other => panic!("unexpected action {other}"),
            }
        }
        assert_eq!(buf.into_iter().collect::<String>(), "được");
        assert_eq!(ime_reset(inst), IME_OK);
        ime_instance_free(inst);
        ime_instance_free(std::ptr::null_mut()); // no-op
    }

    /// Lưới an toàn cuối: kết quả vượt `IME_MAX_TEXT` bị TỪ CHỐI (adapter nhận PASS +
    /// ERROR) chứ không cắt bớt — cắt làm lệch số ký tự engine sở hữu.
    #[test]
    fn oversized_outcome_is_rejected_not_truncated() {
        let mut r = ime_result_v1::zeroed_pass();
        let too_long = Outcome {
            action: Action::Replace {
                delete_count: 1,
                insert: vec!['a'; IME_MAX_TEXT + 1],
            },
            preedit: Vec::new(),
            flags: 0,
            cursor_left: 0,
        };
        assert!(!fill_result(&mut r, &too_long));
        let fits = Outcome {
            action: Action::Replace {
                delete_count: 1,
                insert: vec!['a'; IME_MAX_TEXT],
            },
            preedit: vec!['a'; IME_MAX_TEXT],
            flags: 0,
            cursor_left: 0,
        };
        assert!(fill_result(&mut r, &fits));
        assert_eq!(usize::from(r.insert_len), IME_MAX_TEXT);
        assert_eq!(usize::from(r.preedit_len), IME_MAX_TEXT);
    }

    /// `dej` + giữ `p`: mọi kết quả qua ABI thật vừa 64 ký tự và không bao giờ xoá
    /// nhiều hơn phần đã gõ.
    #[test]
    fn held_key_long_word_never_deletes_past_typed_text() {
        let inst = new_default();
        let mut buf: Vec<char> = Vec::new();
        for c in format!("dej{}", "p".repeat(100)).chars() {
            let r = key_char(inst, c);
            assert_eq!(r.flags & IME_FLAG_ERROR, 0);
            match r.action {
                ACTION_PASS => buf.push(c),
                ACTION_REPLACE | ACTION_COMMIT => {
                    let d = usize::from(r.delete_count);
                    assert!(d <= buf.len(), "delete {d} > {}", buf.len());
                    buf.truncate(buf.len() - d);
                    buf.extend(result_text(&r).chars());
                }
                other => panic!("unexpected action {other}"),
            }
        }
        assert_eq!(
            buf.into_iter().collect::<String>(),
            format!("dẹ{}", "p".repeat(100))
        );
        ime_instance_free(inst);
    }

    #[test]
    fn invalid_config_nonfatal_with_default_instance() {
        let cfg = b"{\"method\":\"dvorak\"}";
        let mut inst: *mut ime_instance = std::ptr::null_mut();
        let rc = ime_instance_new(cfg.as_ptr(), cfg.len(), &mut inst);
        assert_eq!(rc, IME_ERR_CONFIG);
        assert!(!inst.is_null(), "instance vẫn phải tạo (F0-015)");
        let err = unsafe { std::ffi::CStr::from_ptr(ime_last_error(inst)) };
        assert_eq!(err.to_str().unwrap(), "config: invalid schema");
        let r = key_char(inst, 'x');
        assert_eq!(r.action, ACTION_PASS);
        ime_instance_free(inst);
    }

    #[test]
    fn null_args_and_abi_errors_fail_open() {
        let mut out = ime_result_v1::zeroed_pass();
        let rc = ime_key(std::ptr::null_mut(), std::ptr::null(), &mut out);
        assert_eq!(rc, IME_ERR_INVALID_ARG);
        assert_eq!(out.action, ACTION_PASS);
        assert_ne!(out.flags & IME_FLAG_ERROR, 0);

        let inst = new_default();
        let mut k = ime_key_v1 {
            abi_version: 99,
            vk: 0,
            ch: 'a' as u32,
            mods: 0,
            key_down: 1,
            is_repeat: 0,
            is_injected: 0,
            _reserved: 0,
        };
        let mut out = ime_result_v1::zeroed_pass();
        assert_eq!(ime_key(inst, &k, &mut out), IME_ERR_ABI);
        assert_eq!(out.action, ACTION_PASS);

        let ctx = ime_context_v1 {
            abi_version: 99,
            enabled: 1,
            secure: 0,
            field_role: 1,
            caps: 0,
            app_id: std::ptr::null(),
            element_name: std::ptr::null(),
            hint: -1,
        };
        assert_eq!(ime_set_context(inst, &ctx), IME_ERR_ABI);
        assert_eq!(ime_set_context(inst, std::ptr::null()), IME_ERR_INVALID_ARG);

        k.abi_version = IME_ABI_VERSION;
        let _ = k;
        ime_instance_free(inst);
    }

    #[test]
    fn reload_config_keeps_old_on_error() {
        let inst = new_default();
        let bad = b"{\"config_version\":9}";
        assert_eq!(
            ime_reload_config(inst, bad.as_ptr(), bad.len()),
            IME_ERR_CONFIG
        );
        let r = key_char(inst, 'a');
        assert_eq!(r.action, ACTION_PASS);
        ime_instance_free(inst);
    }

    #[test]
    fn suggest_feature_disabled() {
        let inst = new_default();
        let mut s = ime_suggest_v1 {
            abi_version: 0,
            count: 0,
            lens: [0; IME_MAX_SUGGEST],
            items: [[0; IME_MAX_TEXT]; IME_MAX_SUGGEST],
        };
        assert_eq!(
            ime_suggest(inst, std::ptr::null(), 0, &mut s),
            IME_ERR_INTERNAL
        );
        assert_eq!(s.count, 0);
        ime_instance_free(inst);
    }

    #[test]
    fn strategy_resolve_uses_appdb_and_applies_gates() {
        let app_id = c"chrome.exe";
        let db = br#"{
          "appdb_version": 1,
          "entries": [{
            "match": {"exe": "chrome.exe"},
            "when": {"field_role": "address_bar"},
            "strategy": "SelectionReplace"
          }]
        }"#;
        let mut ctx = resolve_context(
            app_id.as_ptr(),
            textvn_strategy::IME_FIELD_ADDRESS_BAR,
            textvn_strategy::IME_CAP_SELECTION,
        );
        let mut strategy = -1;
        assert_eq!(
            ime_strategy_resolve(&ctx, db.as_ptr(), db.len(), &mut strategy),
            IME_OK
        );
        assert_eq!(strategy, textvn_strategy::IME_STRATEGY_SELECTION_REPLACE);

        ctx.secure = 1;
        assert_eq!(
            ime_strategy_resolve(&ctx, db.as_ptr(), db.len(), &mut strategy),
            IME_OK
        );
        assert_eq!(strategy, textvn_strategy::IME_STRATEGY_PASSTHROUGH);
    }

    #[test]
    fn strategy_resolve_rejects_bad_input_with_safe_output() {
        let mut strategy = -1;
        let ctx = resolve_context(
            std::ptr::null(),
            textvn_strategy::IME_FIELD_BODY,
            textvn_strategy::IME_CAP_PREEDIT,
        );
        let malformed = b"{}";
        assert_eq!(
            ime_strategy_resolve(&ctx, malformed.as_ptr(), malformed.len(), &mut strategy),
            IME_ERR_CONFIG
        );
        assert_eq!(strategy, textvn_strategy::IME_STRATEGY_PASSTHROUGH);
        assert_eq!(
            ime_strategy_resolve(&ctx, std::ptr::null(), 1, &mut strategy),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(strategy, textvn_strategy::IME_STRATEGY_PASSTHROUGH);
    }

    #[test]
    fn appdb_verify_is_fail_closed_without_release_public_key() {
        let db = br#"{"appdb_version":1,"entries":[]}"#;
        let signature = [0_u8; 64];
        assert_eq!(
            ime_appdb_verify(db.as_ptr(), db.len(), signature.as_ptr(), signature.len()),
            IME_ERR_INTERNAL
        );
        assert_eq!(
            ime_appdb_verify(std::ptr::null(), 0, signature.as_ptr(), signature.len()),
            IME_ERR_INVALID_ARG
        );
    }

    #[test]
    fn assist_abi_sizes_and_offsets() {
        assert_eq!(size_of::<ime_assist_issue_v1>(), 216);
        assert_eq!(size_of::<ime_assist_result_v1>(), 8 + 8 * 216);
        assert_eq!(
            size_of::<ime_assist_plan_v1>(),
            20 + 2 * IME_MAX_SENTENCE_FIX_CHARS
        );

        assert_eq!(offset_of!(ime_assist_issue_v1, kind), 0);
        assert_eq!(offset_of!(ime_assist_issue_v1, start), 4);
        assert_eq!(offset_of!(ime_assist_issue_v1, end), 8);
        assert_eq!(offset_of!(ime_assist_issue_v1, auto_fixable), 12);
        assert_eq!(offset_of!(ime_assist_issue_v1, confidence), 16);
        assert_eq!(offset_of!(ime_assist_issue_v1, message), 20);
        assert_eq!(offset_of!(ime_assist_issue_v1, suggest_len), 148);
        assert_eq!(offset_of!(ime_assist_issue_v1, suggest), 152);

        assert_eq!(offset_of!(ime_assist_result_v1, abi_version), 0);
        assert_eq!(offset_of!(ime_assist_result_v1, count), 4);
        assert_eq!(offset_of!(ime_assist_result_v1, issues), 8);

        assert_eq!(offset_of!(ime_assist_plan_v1, abi_version), 0);
        assert_eq!(offset_of!(ime_assist_plan_v1, fixed_count), 4);
        assert_eq!(offset_of!(ime_assist_plan_v1, delete_from), 8);
        assert_eq!(offset_of!(ime_assist_plan_v1, delete_chars), 12);
        assert_eq!(offset_of!(ime_assist_plan_v1, delete_glyphs), 16);
        assert_eq!(offset_of!(ime_assist_plan_v1, replacement), 20);
        assert_eq!(
            offset_of!(ime_assist_plan_v1, original_tail),
            20 + IME_MAX_SENTENCE_FIX_CHARS
        );
    }

    #[test]
    fn assist_trigger_kind_classification() {
        assert_eq!(
            ime_assist_trigger_kind('.' as u32),
            IME_ASSIST_TRIGGER_SENTENCE
        );
        assert_eq!(
            ime_assist_trigger_kind('!' as u32),
            IME_ASSIST_TRIGGER_SENTENCE
        );
        assert_eq!(
            ime_assist_trigger_kind('?' as u32),
            IME_ASSIST_TRIGGER_SENTENCE
        );

        assert_eq!(ime_assist_trigger_kind(' ' as u32), IME_ASSIST_TRIGGER_WORD);
        assert_eq!(ime_assist_trigger_kind(',' as u32), IME_ASSIST_TRIGGER_WORD);
        assert_eq!(ime_assist_trigger_kind(';' as u32), IME_ASSIST_TRIGGER_WORD);
        assert_eq!(ime_assist_trigger_kind(':' as u32), IME_ASSIST_TRIGGER_WORD);

        assert_eq!(ime_assist_trigger_kind('a' as u32), IME_ASSIST_TRIGGER_NONE);
        assert_eq!(ime_assist_trigger_kind('z' as u32), IME_ASSIST_TRIGGER_NONE);
        assert_eq!(ime_assist_trigger_kind(0x110000), IME_ASSIST_TRIGGER_NONE);
    }

    #[test]
    fn assist_check_finds_vietnamese_issue() {
        let sample = "Tôi tôi đi học";
        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        let code = ime_assist_check(sample.as_ptr() as *const c_char, sample.len(), &mut res);
        assert_eq!(code, IME_OK);
        assert_eq!(res.count, 1);
        let issue = &res.issues[0];
        assert_eq!(issue.kind, IME_ASSIST_KIND_DUPLICATE_WORD);
        assert_eq!(issue.start, 4);
        assert_eq!(issue.end, 7);
        assert_eq!(issue.auto_fixable, 1);
        assert_eq!(issue.confidence, 100);
        let msg = unsafe { CStr::from_ptr(issue.message.as_ptr()) }
            .to_str()
            .unwrap();
        assert!(msg.contains("Lặp từ"));
        let sugg = unsafe { CStr::from_ptr(issue.suggest.as_ptr()) }
            .to_str()
            .unwrap();
        assert_eq!(sugg, "Tôi");
    }

    #[test]
    fn assist_check_ignores_clean_or_english_text() {
        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        let clean = "Tôi đi học ở trường Bách Khoa.";
        assert_eq!(
            ime_assist_check(clean.as_ptr() as *const c_char, clean.len(), &mut res),
            IME_OK
        );
        assert_eq!(res.count, 0);

        let english = "This is a clean English sentence.";
        assert_eq!(
            ime_assist_check(english.as_ptr() as *const c_char, english.len(), &mut res),
            IME_OK
        );
        assert_eq!(res.count, 0);
    }

    #[test]
    fn assist_check_instance_reads_sentence_buffer() {
        let inst = new_default();
        let _ = key_char(inst, 'T');
        let _ = key_char(inst, 'o');
        let _ = key_char(inst, 'o');
        let _ = key_char(inst, 'i');
        let _ = key_char(inst, ' ');
        let _ = key_char(inst, 't');
        let _ = key_char(inst, 'o');
        let _ = key_char(inst, 'o');
        let _ = key_char(inst, 'i');

        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        assert_eq!(ime_assist_check_instance(inst, &mut res), IME_OK);
        assert_eq!(res.count, 1);
        assert_eq!(res.issues[0].kind, IME_ASSIST_KIND_DUPLICATE_WORD);
        ime_instance_free(inst);
    }

    #[test]
    fn assist_sentence_tail_and_glyph_len() {
        let inst = new_default();
        let _ = key_char(inst, 'x');
        let _ = key_char(inst, 'i');
        let _ = key_char(inst, 'n');
        let _ = key_char(inst, ' ');
        let _ = key_char(inst, 'c');
        let _ = key_char(inst, 'h');
        let _ = key_char(inst, 'a');
        let _ = key_char(inst, 'o');

        let mut out_len = 0usize;
        assert_eq!(
            ime_assist_sentence_tail(inst, 8, std::ptr::null_mut(), 0, &mut out_len),
            IME_OK
        );
        assert_eq!(out_len, "xin chao".len());

        let mut buf = [0 as c_char; 32];
        assert_eq!(
            ime_assist_sentence_tail(inst, 8, buf.as_mut_ptr(), buf.len(), &mut out_len),
            IME_OK
        );
        let s = unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap();
        assert_eq!(s, "xin chao");

        let word = "được";
        let mut glyphs = 0usize;
        assert_eq!(
            ime_assist_glyph_len(
                inst,
                word.as_ptr() as *const c_char,
                word.len(),
                &mut glyphs
            ),
            IME_OK
        );
        assert_eq!(glyphs, 4);

        ime_instance_free(inst);
    }

    #[test]
    fn assist_rejects_bad_args() {
        let mut res = ime_assist_result_v1 {
            abi_version: 999, // Bad ABI
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        let sample = "tôi tôi";
        assert_eq!(
            ime_assist_check(sample.as_ptr() as *const c_char, sample.len(), &mut res),
            IME_ERR_ABI
        );
        assert_eq!(
            ime_assist_check(
                sample.as_ptr() as *const c_char,
                sample.len(),
                std::ptr::null_mut()
            ),
            IME_ERR_INVALID_ARG
        );

        res.abi_version = IME_ABI_VERSION;
        assert_eq!(
            ime_assist_check_instance(std::ptr::null_mut(), &mut res),
            IME_ERR_INVALID_ARG
        );

        let mut len = 0usize;
        assert_eq!(
            ime_assist_sentence_tail(std::ptr::null(), 10, std::ptr::null_mut(), 0, &mut len),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_assist_glyph_len(
                std::ptr::null(),
                sample.as_ptr() as *const c_char,
                sample.len(),
                &mut len
            ),
            IME_ERR_INVALID_ARG
        );
    }

    fn fresh_assist_result() -> ime_assist_result_v1 {
        ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        }
    }

    /// D29: kiểm quy đổi offset trong câu tiếng Việt có ký tự astral —
    /// offset issue phải đếm theo CHAR Unicode (emoji astral = 2 code unit UTF-16 nhưng 1 char).
    #[test]
    fn assist_check_v1_utf16_offset_is_char_not_utf16() {
        let text = "Xin chào \u{1F600} tôi tôi nhé";
        let units: Vec<u16> = text.encode_utf16().collect();
        let char_len = text.chars().count();
        assert_ne!(char_len, units.len(), "cần chữ astral để lệch 2 đơn vị");

        let mut res = fresh_assist_result();
        let count = ime_assist_check_v1(units.as_ptr(), units.len() as i32, &mut res);
        assert_eq!(count, 1);
        assert_eq!(usize::try_from(count).unwrap(), res.count as usize);
        let issue = &res.issues[0];
        assert_eq!(issue.kind, IME_ASSIST_KIND_DUPLICATE_WORD);
        // "Xin chào 😀 " = 11 chars; từ "tôi" thứ hai đứng tại char 15..18
        // (nếu đếm UTF-16 sẽ là 16..19 → lệch 1 vì emoji chiếm 2 units).
        assert_eq!(issue.start, 15);
        assert_eq!(issue.end, 18);
    }

    /// D29: round-trip UTF-8 → UTF-16 giữ nguyên kết quả so với bản UTF-8.
    #[test]
    fn assist_check_v1_matches_utf8_path() {
        let sample = "Tôi tôi đi học";
        let units: Vec<u16> = sample.encode_utf16().collect();
        let mut via_utf16 = fresh_assist_result();
        assert_eq!(
            ime_assist_check_v1(units.as_ptr(), units.len() as i32, &mut via_utf16),
            1
        );
        let mut via_utf8 = fresh_assist_result();
        assert_eq!(
            ime_assist_check(
                sample.as_ptr() as *const c_char,
                sample.len(),
                &mut via_utf8
            ),
            IME_OK
        );
        assert_eq!(via_utf16.count, via_utf8.count);
        assert_eq!(via_utf16.issues[0].kind, via_utf8.issues[0].kind);
        assert_eq!(via_utf16.issues[0].start, via_utf8.issues[0].start);
    }

    /// Fail-open: input rỗng/null/UTF-16 lệch → 0 issue hoặc mã lỗi caller,
    /// tuyệt đối không panic.
    #[test]
    fn assist_check_v1_fail_open_on_empty_null_and_bad_utf16() {
        // text NULL + len 0 → 0 issue, IME_OK
        let mut res = fresh_assist_result();
        assert_eq!(ime_assist_check_v1(std::ptr::null(), 0, &mut res), IME_OK);
        assert_eq!(res.count, 0);

        // text NULL + len > 0 → lỗi caller (P0-2 §0: NULL là lỗi caller, không fail-open)
        res = fresh_assist_result();
        assert_eq!(
            ime_assist_check_v1(std::ptr::null(), 4, &mut res),
            IME_ERR_INVALID_ARG
        );

        // out NULL → lỗi caller
        let sample: Vec<u16> = "tôi tôi".encode_utf16().collect();
        assert_eq!(
            ime_assist_check_v1(sample.as_ptr(), sample.len() as i32, std::ptr::null_mut()),
            IME_ERR_INVALID_ARG
        );

        // abi lệch → IME_ERR_ABI
        res = fresh_assist_result();
        res.abi_version = 999;
        assert_eq!(
            ime_assist_check_v1(sample.as_ptr(), sample.len() as i32, &mut res),
            IME_ERR_ABI
        );
        assert_eq!(res.count, 0);

        // len âm → fail-open: 0 issue
        res = fresh_assist_result();
        assert_eq!(ime_assist_check_v1(sample.as_ptr(), -1, &mut res), IME_OK);
        assert_eq!(res.count, 0);

        // UTF-16 có unpaired surrogate → fail-open: 0 issue, không panic
        res = fresh_assist_result();
        let broken: [u16; 2] = [0x0041, 0xD800];
        assert_eq!(
            ime_assist_check_v1(broken.as_ptr(), broken.len() as i32, &mut res),
            IME_OK
        );
        assert_eq!(res.count, 0);
    }

    /// Cắt đuôi câu đếm theo CHAR Unicode, giữ nguyên surrogate pair của ký tự astral.
    #[test]
    fn assist_sentence_tail_v1_caps_in_chars_and_keeps_astral() {
        let text = "abc\u{1F600}def"; // 7 chars, 8 UTF-16 units
        let units: Vec<u16> = text.encode_utf16().collect();

        // max 4 chars → "😀 def": emoji (2 units) + "def" (3 units) = 5 units
        let mut out = [0_u16; 16];
        let written = ime_assist_sentence_tail_v1(
            units.as_ptr(),
            units.len() as i32,
            4,
            out.as_mut_ptr(),
            out.len() as i32,
        );
        assert_eq!(written, 5);
        assert_eq!(
            String::from_utf16_lossy(&out[..written as usize]),
            "\u{1F600}def"
        );
        assert_eq!(out[written as usize], 0, "phải NUL kết thúc");

        // max lớn hơn độ dài → nguyên văn toàn bộ (7 chars = 8 units)
        out = [0_u16; 16];
        let written = ime_assist_sentence_tail_v1(
            units.as_ptr(),
            units.len() as i32,
            100,
            out.as_mut_ptr(),
            out.len() as i32,
        );
        assert_eq!(written, 8);
        assert_eq!(String::from_utf16_lossy(&out[..written as usize]), text);

        // out_cap không đủ chỗ cho cả emoji → cắt ranh giới char (bỏ emoji), không chẻ pair
        let mut out4 = [0_u16; 4]; // cap 4: chừa NUL còn 1 unit — emoji cần 2 → chỉ lấy đuôi fits
        let written = ime_assist_sentence_tail_v1(
            units.as_ptr(),
            units.len() as i32,
            7,
            out4.as_mut_ptr(),
            out4.len() as i32,
        );
        assert_eq!(String::from_utf16_lossy(&out4[..written as usize]), "def");

        // input rỗng → 0, NUL an toàn
        let mut rets = [0u16; 4];
        assert_eq!(
            ime_assist_sentence_tail_v1(
                std::ptr::null(),
                0,
                8,
                rets.as_mut_ptr(),
                rets.len() as i32
            ),
            0
        );

        // UTF-16 lệch (surrogate cô đơn) → fail-open: 0
        let broken: [u16; 2] = [0xD800, 0x0041];
        assert_eq!(
            ime_assist_sentence_tail_v1(
                broken.as_ptr(),
                broken.len() as i32,
                8,
                rets.as_mut_ptr(),
                rets.len() as i32
            ),
            0
        );
        assert_eq!(rets[0], 0);

        // lỗi caller: out NULL / cap ≤ 0 → IME_ERR_INVALID_ARG
        let full: Vec<u16> = "xin chào".encode_utf16().collect();
        assert_eq!(
            ime_assist_sentence_tail_v1(
                full.as_ptr(),
                full.len() as i32,
                8,
                std::ptr::null_mut(),
                8
            ),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_assist_sentence_tail_v1(full.as_ptr(), full.len() as i32, 8, out.as_mut_ptr(), 0),
            IME_ERR_INVALID_ARG
        );
    }

    unsafe extern "C" fn mock_contains(
        _ctx: *mut c_void,
        word: *const c_char,
        byte_len: u32,
    ) -> i32 {
        let slice = unsafe { std::slice::from_raw_parts(word as *const u8, byte_len as usize) };
        if let Ok(s) = std::str::from_utf8(slice) {
            // Giả lập từ "quẫn" bị coi là sai chính tả
            if s == "quẫn" {
                return 0;
            }
        }
        1
    }

    unsafe extern "C" fn mock_suggest(
        _ctx: *mut c_void,
        word: *const c_char,
        byte_len: u32,
        out: *mut c_char,
        out_len: u32,
        limit: u32,
    ) -> u32 {
        let slice = unsafe { std::slice::from_raw_parts(word as *const u8, byte_len as usize) };
        if let Ok(s) = std::str::from_utf8(slice) {
            if s == "quẫn" && limit >= 1 {
                let sugg = b"qu\xC3\xA2n\0"; // "quân" UTF-8
                if (out_len as usize) >= sugg.len() {
                    let out_slice =
                        unsafe { std::slice::from_raw_parts_mut(out as *mut u8, sugg.len()) };
                    out_slice.copy_from_slice(sugg);
                    return 1;
                }
            }
        }
        0
    }

    /// Chạy `ime_assist_check_v1` (không provider) trên chuỗi → (kind, start, end, suggest, confidence).
    fn check_v1_issues(text: &str) -> Vec<(u32, usize, usize, String, u32)> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        assert!(ime_assist_check_v1(units.as_ptr(), units.len() as i32, &mut res) >= 0);
        (0..res.count as usize)
            .map(|i| {
                let it = &res.issues[i];
                let sugg = unsafe { CStr::from_ptr(it.suggest.as_ptr()) }
                    .to_str()
                    .unwrap()
                    .to_string();
                (
                    it.kind,
                    it.start as usize,
                    it.end as usize,
                    sugg,
                    it.confidence,
                )
            })
            .collect()
    }

    /// P4-13: KHÔNG provider OS vẫn bắt lỗi dấu thanh bằng từ điển dựng sẵn.
    #[test]
    fn builtin_dictionary_flags_tone_errors_without_os_provider() {
        // `chềt`: khoá `chêt` chỉ có thanh sắc (`chết`) → một ứng viên → confidence 80.
        let issues = check_v1_issues("Hôm nay tôi chềt mệt rồi");
        let sp: Vec<_> = issues
            .iter()
            .filter(|i| i.0 == IME_ASSIST_KIND_SPELLING)
            .collect();
        assert_eq!(sp.len(), 1, "{issues:?}");
        assert_eq!((sp[0].1, sp[0].2), (12, 16));
        assert_eq!(sp[0].3, "chết");
        assert_eq!(sp[0].4, 80);
        // Hoa đầu từ giữ nguyên kiểu hoa; thanh ngã/nặng nhiều ứng viên → 55.
        let issues = check_v1_issues("Chềt rồi");
        assert!(issues
            .iter()
            .any(|i| i.0 == IME_ASSIST_KIND_SPELLING && i.3 == "Chết"));
        let issues = check_v1_issues("Tôi hõc bài");
        let amb = issues
            .iter()
            .find(|i| i.0 == IME_ASSIST_KIND_SPELLING)
            .expect("hõc phải bị báo");
        assert_eq!(amb.4, 55, "nhiều thanh khả dĩ → mơ hồ");
    }

    /// P4-13: câu sạch + từ mượn/tên riêng/chữ Anh KHÔNG bị báo; đầu vào bất thường không panic.
    #[test]
    fn builtin_dictionary_is_silent_on_clean_and_abnormal_input() {
        for clean in [
            "Hôm nay trời đẹp, tôi đi học.",
            "Anh đi ôtô còn em đi môtô.",
            "Tôi ở Hà Nội, thích café sữa.",
            "Quân hóa học ở tòa nhà mới.",
            "",
            "   ",
            "\u{0}",
            "Tôi tên Qua\u{0302}n", // NFD: nguyên âm + dấu kết hợp rời → khoá lạ → im lặng
        ] {
            let issues = check_v1_issues(clean);
            assert!(
                issues.iter().all(|i| i.0 != IME_ASSIST_KIND_SPELLING),
                "{clean:?} → {issues:?}"
            );
        }
        let long = "chềt ".repeat(2_000);
        let _ = check_v1_issues(&long); // dài bất thường: không panic, bị chặn ở IME_MAX_ASSIST_ISSUES
    }

    /// P4-13: "Sửa tất cả" (explicit) chỉ áp gợi ý chính tả đủ chắc (confidence ≥ 60).
    #[test]
    fn explicit_fix_all_skips_ambiguous_spelling_but_applies_confident_ones() {
        let sentence = "tôi chềt hõc";
        let mk = |start, end, confidence, suggest: &str| PlanIssueRaw {
            kind: IME_ASSIST_KIND_SPELLING,
            start,
            end,
            auto_fixable: false,
            confidence,
            suggest: suggest.to_string(),
        };
        let plan = |raws: &[PlanIssueRaw]| plan_issues_from_raw_ex(sentence, raws, true);
        assert_eq!(plan(&[mk(4, 8, 80, "chết")]).len(), 1, "một ứng viên → áp");
        assert_eq!(plan(&[mk(9, 12, 55, "học")]).len(), 0, "mơ hồ → bỏ qua");
        assert_eq!(
            plan(&[mk(9, 12, 60, "học")]).len(),
            1,
            "provider OS = 60 → áp"
        );
        assert_eq!(
            plan(&[mk(4, 8, 80, "chết"), mk(9, 12, 55, "học")]).len(),
            1,
            "trộn: chỉ áp ca chắc chắn"
        );
        // Không explicit thì không bao giờ áp lỗi chỉ-gợi-ý.
        assert!(plan_issues_from_raw_ex(sentence, &[mk(4, 8, 80, "chết")], false).is_empty());
    }

    #[test]
    fn assist_set_spell_provider_and_check_instance() {
        let inst = new_default();

        assert_eq!(
            ime_assist_set_spell_provider(std::ptr::null_mut(), std::ptr::null()),
            IME_ERR_INVALID_ARG
        );

        let bad_provider = ime_os_spell_v1 {
            abi_version: 999,
            contains: Some(mock_contains),
            suggest: Some(mock_suggest),
            ctx: std::ptr::null_mut(),
        };
        assert_eq!(
            ime_assist_set_spell_provider(inst, &bad_provider),
            IME_ERR_ABI
        );

        let provider = ime_os_spell_v1 {
            abi_version: IME_ABI_VERSION,
            contains: Some(mock_contains),
            suggest: Some(mock_suggest),
            ctx: std::ptr::null_mut(),
        };
        assert_eq!(ime_assist_set_spell_provider(inst, &provider), IME_OK);

        // Gõ "Tôi quẫn "
        let _ = key_char(inst, 'T');
        let _ = key_char(inst, 'o');
        let _ = key_char(inst, 'o');
        let _ = key_char(inst, 'i');
        let _ = key_char(inst, ' ');
        let _ = key_char(inst, 'q');
        let _ = key_char(inst, 'u');
        let _ = key_char(inst, 'a');
        let _ = key_char(inst, 'a');
        let _ = key_char(inst, 'n');
        let _ = key_char(inst, 'x');
        let _ = key_char(inst, ' ');

        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        assert_eq!(ime_assist_check_instance(inst, &mut res), IME_OK);
        assert_eq!(res.count, 1);
        assert_eq!(res.issues[0].kind, IME_ASSIST_KIND_SPELLING);
        let sugg = unsafe { CStr::from_ptr(res.issues[0].suggest.as_ptr()) }
            .to_str()
            .unwrap();
        assert_eq!(sugg, "quân");

        assert_eq!(
            ime_assist_set_spell_provider(inst, std::ptr::null()),
            IME_OK
        );
        let mut res2 = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        assert_eq!(ime_assist_check_instance(inst, &mut res2), IME_OK);
        assert_eq!(res2.count, 0);

        ime_instance_free(inst);
    }

    unsafe extern "C" fn mock_error_contains(
        _ctx: *mut c_void,
        _word: *const c_char,
        _byte_len: u32,
    ) -> i32 {
        -1 // Mã lỗi / không rõ -> fail-open
    }

    #[test]
    fn assist_spell_provider_fail_open_on_error() {
        let inst = new_default();
        let error_provider = ime_os_spell_v1 {
            abi_version: IME_ABI_VERSION,
            contains: Some(mock_error_contains),
            suggest: None,
            ctx: std::ptr::null_mut(),
        };
        assert_eq!(ime_assist_set_spell_provider(inst, &error_provider), IME_OK);

        let _ = key_char(inst, 'T');
        let _ = key_char(inst, 'o');
        let _ = key_char(inst, 'o');
        let _ = key_char(inst, 'i');
        let _ = key_char(inst, ' ');
        let _ = key_char(inst, 'q');
        let _ = key_char(inst, 'u');
        let _ = key_char(inst, 'a');
        let _ = key_char(inst, 'a');
        let _ = key_char(inst, 'n');
        let _ = key_char(inst, 'x');
        let _ = key_char(inst, ' ');

        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        // Mã lỗi -1 trong callback C -> fail-open: coi từ là đúng -> 0 issue
        assert_eq!(ime_assist_check_instance(inst, &mut res), IME_OK);
        assert_eq!(res.count, 0);

        ime_instance_free(inst);
    }

    /// Dựng 1 lỗi thô cho test kế hoạch (span char Unicode).
    fn raw_issue(
        kind: u32,
        start: u32,
        end: u32,
        auto_fixable: bool,
        suggest: &str,
    ) -> ime_assist_issue_v1 {
        let mut issue: ime_assist_issue_v1 = unsafe { std::mem::zeroed() };
        issue.kind = kind;
        issue.start = start;
        issue.end = end;
        issue.auto_fixable = u32::from(auto_fixable);
        issue.confidence = if auto_fixable { 100 } else { 60 };
        copy_str_to_c_buf(suggest, &mut issue.suggest);
        issue.suggest_len = suggest.len() as u32;
        issue
    }

    fn plan_text(plan: &ime_assist_plan_v1) -> String {
        unsafe { CStr::from_ptr(plan.replacement.as_ptr()) }
            .to_str()
            .unwrap()
            .to_string()
    }

    /// R2-131 (chủ repo: "chưa bấm được nút sửa tất cả"): lỗi chính tả là lỗi
    /// chỉ-gợi-ý — Mode 2 tự sửa KHÔNG đụng tới, nhưng hành động người dùng chủ
    /// động (nút/phím tắt/chọn gợi ý) phải sửa được cả câu.
    #[test]
    fn r2_152_persist_ghi_file_giu_khoa_khac_va_xoa_pending() {
        let dir = std::env::temp_dir().join(format!("textvn-persist-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let cfg =
            r#"{"config_version":1,"auto_capitalize":false,"style_profile":{"enabled":true}}"#;
        std::fs::write(&path, cfg).unwrap();
        let inst = new_default();
        assert_eq!(ime_reload_config(inst, cfg.as_ptr(), cfg.len()), 0);
        let (from, to) = (b"nghanh", "ngành".as_bytes());
        assert_eq!(
            ime_style_note_correction(inst, from.as_ptr(), from.len(), to.as_ptr(), to.len()),
            0
        );
        let p = path.to_str().unwrap();
        assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(
            saved.contains("auto_capitalize"),
            "khoá khác phải giữ nguyên"
        );
        assert!(saved.contains("ngành"), "{saved}");

        // Pending đã xoá: lần sau file không đổi.
        std::fs::write(&path, cfg).unwrap();
        assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), cfg);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// SEL-5b (G19a) — `ime_note_sel_fixes` tới tận `config.json`: dương (chỉ có `sel_fixes`, không từ
    /// học nào, vẫn được ghi và cộng dồn), âm (người dùng đã tắt tự học ⇒ không ghi; NULL ⇒ lỗi tham
    /// số), biên (`n = 0` ⇒ không đụng tệp).
    #[test]
    fn sel5b_note_sel_fixes_toi_config_pnb() {
        let dir = std::env::temp_dir().join(format!("textvn-sel5b-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let p = path.to_str().unwrap();
        let read_sel = || {
            textvn_config::parse_config(&std::fs::read_to_string(&path).unwrap())
                .unwrap()
                .style_profile
                .rsi
                .sel_fixes
        };

        // Dương: chỉ sel_fixes (không gõ chữ nào) vẫn xuống đĩa, lần sau cộng dồn.
        let cfg = r#"{"config_version":1}"#;
        std::fs::write(&path, cfg).unwrap();
        let inst = new_default();
        assert_eq!(ime_reload_config(inst, cfg.as_ptr(), cfg.len()), 0);
        assert_eq!(ime_note_sel_fixes(inst, 2), IME_OK);
        assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
        assert_eq!(read_sel(), 2);
        assert_eq!(ime_note_sel_fixes(inst, 3), IME_OK);
        assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
        assert_eq!(read_sel(), 5, "cộng dồn delta, không đếm đúp");

        // Biên: n = 0 ⇒ không có gì mới ⇒ tệp giữ nguyên byte.
        let before = std::fs::read(&path).unwrap();
        assert_eq!(ime_note_sel_fixes(inst, 0), IME_OK);
        assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        ime_instance_free(inst);

        // Âm: người dùng đã tắt tự học (decided) ⇒ không ghi; NULL ⇒ IME_ERR_INVALID_ARG.
        let off = r#"{"config_version":1,"style_profile":{"enabled":false,"decided":true}}"#;
        std::fs::write(&path, off).unwrap();
        let inst = new_default();
        assert_eq!(ime_reload_config(inst, off.as_ptr(), off.len()), 0);
        assert_eq!(ime_note_sel_fixes(inst, 4), IME_OK);
        assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), off);
        ime_instance_free(inst);
        assert_eq!(
            ime_note_sel_fixes(std::ptr::null_mut(), 1),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_session_note_sel_fixes(std::ptr::null_mut(), 1),
            IME_ERR_INVALID_ARG
        );

        // ime_style_add_sel_fixes (app macOS, không engine): dương cộng dồn vào tệp, giữ khoá khác.
        let with_word = r#"{"config_version":1,"method":"vni","style_profile":{"words":[{"word":"blorp","count":3}]}}"#;
        std::fs::write(&path, with_word).unwrap();
        assert_eq!(ime_style_add_sel_fixes(p.as_ptr(), p.len(), 3), IME_OK);
        assert_eq!(ime_style_add_sel_fixes(p.as_ptr(), p.len(), 2), IME_OK);
        let cfg = textvn_config::parse_config(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(cfg.style_profile.rsi.sel_fixes, 5);
        assert_eq!(
            cfg.style_profile.words[0].word, "blorp",
            "không mất phần học có sẵn"
        );
        assert_eq!(cfg.method, textvn_config::Method::Vni, "giữ khoá khác");
        // Biên: n = 0 ⇒ không đụng tệp; chưa có config ⇒ OK, không tạo tệp.
        let before = std::fs::read(&path).unwrap();
        assert_eq!(ime_style_add_sel_fixes(p.as_ptr(), p.len(), 0), IME_OK);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let missing = dir.join("khong-co.json");
        let m = missing.to_str().unwrap();
        assert_eq!(ime_style_add_sel_fixes(m.as_ptr(), m.len(), 1), IME_OK);
        assert!(!missing.exists());
        // Âm: tự học tắt ⇒ không ghi; NULL / UTF-8 hỏng ⇒ lỗi tham số.
        std::fs::write(&path, off).unwrap();
        assert_eq!(ime_style_add_sel_fixes(p.as_ptr(), p.len(), 1), IME_OK);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), off);
        assert_eq!(
            ime_style_add_sel_fixes(std::ptr::null(), 0, 1),
            IME_ERR_INVALID_ARG
        );
        let bad = [0xffu8, 0xfe];
        assert_eq!(
            ime_style_add_sel_fixes(bad.as_ptr(), bad.len(), 1),
            IME_ERR_INVALID_ARG
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 0.2.74: config KHÔNG có khối style_profile (mặc định) → tự học BẬT; file cũ ghi
    /// `enabled:false` chưa `decided` cũng bật; `decided:true` + tắt → không ghi gì. Số đo Dream RSI
    /// đi theo dạng delta và cộng dồn qua hai lần lưu.
    #[test]
    fn p7_tu_hoc_bat_mac_dinh_luu_kem_dream_rsi_delta() {
        let dir = std::env::temp_dir().join(format!("textvn-p7on-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let p = path.to_str().unwrap();
        let type_word = |inst: *mut ime_instance, w: &str| {
            for c in w.chars() {
                let _ = key_char(inst, c);
            }
            let _ = key_char(inst, ' ');
        };
        for (cfg, expect_learn) in [
            (r#"{"config_version":1}"#, true),
            (
                r#"{"config_version":1,"style_profile":{"enabled":false}}"#,
                true,
            ),
            (
                r#"{"config_version":1,"style_profile":{"enabled":false,"decided":true}}"#,
                false,
            ),
        ] {
            std::fs::write(&path, cfg).unwrap();
            let inst = new_default();
            assert_eq!(ime_reload_config(inst, cfg.as_ptr(), cfg.len()), 0);
            type_word(inst, "blorptastic");
            assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
            let saved = std::fs::read_to_string(&path).unwrap();
            assert_eq!(
                saved.contains("blorptastic"),
                expect_learn,
                "{cfg} → {saved}"
            );
            if expect_learn {
                let cfg2 = textvn_config::parse_config(&saved).unwrap();
                assert_eq!(cfg2.style_profile.words[0].word, "blorptastic");
                assert!(cfg2.style_profile.rsi.keys_typed >= 11, "{saved}");
                let first = cfg2.style_profile.rsi.keys_typed;
                // Gõ thêm rồi lưu lần hai: cộng dồn delta, không đếm đúp phần đã lưu.
                type_word(inst, "ab");
                assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
                let again =
                    textvn_config::parse_config(&std::fs::read_to_string(&path).unwrap()).unwrap();
                assert_eq!(
                    again.style_profile.rsi.keys_typed,
                    first + 3,
                    "\"ab\" + dấu cách"
                );
            }
            ime_instance_free(inst);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn r2_152_persist_loi_giu_pending_va_tham_so_hong() {
        let cfg = r#"{"config_version":1,"style_profile":{"enabled":true}}"#;
        let inst = new_default();
        assert_eq!(ime_reload_config(inst, cfg.as_ptr(), cfg.len()), 0);
        let (from, to) = (b"nghanh", "ngành".as_bytes());
        assert_eq!(
            ime_style_note_correction(inst, from.as_ptr(), from.len(), to.as_ptr(), to.len()),
            0
        );
        // File đọc lỗi (không phải "chưa có file") → báo lỗi, giữ pending.
        let bad_file = std::env::temp_dir().join(format!("textvn-bad-{}.json", std::process::id()));
        std::fs::write(&bad_file, [0xFFu8, 0xFE, 0x00]).unwrap();
        let unreadable = bad_file.to_str().unwrap();
        assert_ne!(
            ime_style_profile_persist(inst, unreadable.as_ptr(), unreadable.len()),
            0,
            "đọc/ghi không được phải báo lỗi"
        );
        let _ = std::fs::remove_file(&bad_file);
        let missing = "/khong/co/thu/muc/nay/config.json";
        assert_eq!(
            ime_style_profile_persist(inst, missing.as_ptr(), missing.len()),
            0,
            "chưa có config.json = chưa bật học, không có gì để lưu"
        );
        let mut need = 0usize;
        assert_eq!(
            ime_style_profile_drain(inst, std::ptr::null_mut(), 0, &mut need),
            0
        );
        assert!(need > 2, "ghi lỗi không được mất pending");
        let bad = [0xFFu8, 0xFE];
        assert_ne!(ime_style_profile_persist(inst, bad.as_ptr(), bad.len()), 0);
        assert_ne!(
            ime_style_profile_persist(std::ptr::null_mut(), cfg.as_ptr(), cfg.len()),
            0
        );
    }

    /// R2-131: kế hoạch sửa tường minh chạy cả loại Mode 2 từ chối.
    #[test]
    fn r2_131_explicit_plan_sua_ca_loi_chinh_ta_mode2_thi_khong() {
        let inst = new_default();
        let sentence = "ngành nghề nghành tôi";
        let sentence_c = CString::new(sentence).unwrap();
        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 1,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        res.issues[0] = raw_issue(IME_ASSIST_KIND_SPELLING, 11, 17, false, "ngành");

        let mut plan = ime_assist_plan_v1::zeroed();
        assert_eq!(
            ime_assist_plan_sentence_fix(inst, sentence_c.as_ptr(), &res, &mut plan),
            0,
            "Mode 2 (không cờ) không tự sửa lỗi chỉ-gợi-ý"
        );
        let mut plan = ime_assist_plan_v1::zeroed();
        assert_eq!(
            ime_assist_plan_sentence_fix_ex(
                inst,
                sentence_c.as_ptr(),
                &res,
                IME_ASSIST_PLAN_EXPLICIT,
                &mut plan
            ),
            1
        );
        assert_eq!(plan.delete_from, 11);
        assert_eq!(plan_text(&plan), "ngành tôi");
        ime_instance_free(inst);
    }

    /// R2-131: dấu phẩy cuối câu → dấu chấm (gợi ý của luật là câu hướng dẫn,
    /// không phải chữ thay); phủ định kép cần viết lại ⇒ không có kế hoạch;
    /// lỗi objective + chính tả cùng câu ⇒ sửa hết trong MỘT kế hoạch.
    #[test]
    fn r2_131_explicit_plan_dau_phay_cuoi_va_phu_dinh_kep() {
        let inst = new_default();
        let sentence = "tôi tôi đi họcc,";
        let sentence_c = CString::new(sentence).unwrap();
        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 3,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        res.issues[0] = raw_issue(IME_ASSIST_KIND_DUPLICATE_WORD, 4, 7, true, "tôi");
        res.issues[1] = raw_issue(IME_ASSIST_KIND_SPELLING, 11, 15, false, "học");
        res.issues[2] = raw_issue(
            IME_ASSIST_KIND_COMMA_AT_END,
            15,
            16,
            false,
            "Đổi thành dấu chấm câu",
        );
        let mut plan = ime_assist_plan_v1::zeroed();
        assert_eq!(
            ime_assist_plan_sentence_fix_ex(
                inst,
                sentence_c.as_ptr(),
                &res,
                IME_ASSIST_PLAN_EXPLICIT,
                &mut plan
            ),
            1
        );
        assert_eq!(plan.fixed_count, 3);
        assert_eq!(plan.delete_from, 3);
        assert_eq!(plan_text(&plan), " đi học.");

        res.count = 1;
        res.issues[0] = raw_issue(
            IME_ASSIST_KIND_DOUBLE_NEGATIVE,
            0,
            3,
            false,
            "Cân nhắc viết lại để tránh phủ định kép",
        );
        let mut plan = ime_assist_plan_v1::zeroed();
        assert_eq!(
            ime_assist_plan_sentence_fix_ex(
                inst,
                sentence_c.as_ptr(),
                &res,
                IME_ASSIST_PLAN_EXPLICIT,
                &mut plan
            ),
            0,
            "phủ định kép không có cách sửa máy móc"
        );
        assert_eq!(explicit_fix_text(IME_ASSIST_KIND_SPELLING, ""), None);
        ime_instance_free(inst);
    }

    #[test]
    fn assist_plan_sentence_fix_happy_path() {
        let inst = new_default();
        let sentence = "tôi tôi đi học.";
        let sentence_c = CString::new(sentence).unwrap();

        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        assert_eq!(
            ime_assist_check(sentence_c.as_ptr(), sentence.len(), &mut res),
            IME_OK
        );
        assert_eq!(res.count, 2);

        let mut plan = ime_assist_plan_v1::zeroed();
        let ok = ime_assist_plan_sentence_fix(inst, sentence_c.as_ptr(), &res, &mut plan);
        assert_eq!(ok, 1);
        assert_eq!(plan.abi_version, IME_ABI_VERSION);
        assert_eq!(plan.fixed_count, 2);
        assert_eq!(plan.delete_from, 0);
        assert_eq!(plan.delete_chars, sentence.chars().count() as u32);
        assert_eq!(plan.delete_glyphs, sentence.chars().count() as u32);

        let rep = unsafe { CStr::from_ptr(plan.replacement.as_ptr()) }
            .to_str()
            .unwrap();
        let tail = unsafe { CStr::from_ptr(plan.original_tail.as_ptr()) }
            .to_str()
            .unwrap();
        assert_eq!(rep, "Tôi đi học.");
        assert_eq!(tail, "tôi tôi đi học.");

        ime_instance_free(inst);
    }

    #[test]
    fn assist_plan_sentence_fix_tail_only_and_null_inst() {
        let inst = new_default();
        let sentence = "Tôi tôi đi học.";
        let sentence_c = CString::new(sentence).unwrap();

        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        assert_eq!(
            ime_assist_check(sentence_c.as_ptr(), sentence.len(), &mut res),
            IME_OK
        );
        assert_eq!(res.count, 1);

        // Test with valid inst
        let mut plan = ime_assist_plan_v1::zeroed();
        let ok = ime_assist_plan_sentence_fix(inst, sentence_c.as_ptr(), &res, &mut plan);
        assert_eq!(ok, 1);
        assert_eq!(plan.fixed_count, 1);
        assert_eq!(plan.delete_from, 3);
        assert_eq!(plan.delete_chars, 12);
        assert_eq!(plan.delete_glyphs, 12);

        let rep = unsafe { CStr::from_ptr(plan.replacement.as_ptr()) }
            .to_str()
            .unwrap();
        let tail = unsafe { CStr::from_ptr(plan.original_tail.as_ptr()) }
            .to_str()
            .unwrap();
        assert_eq!(rep, " đi học.");
        assert_eq!(tail, " tôi đi học.");

        // Test with NULL inst (fallback to char count)
        let mut plan_no_inst = ime_assist_plan_v1::zeroed();
        let ok2 = ime_assist_plan_sentence_fix(
            std::ptr::null(),
            sentence_c.as_ptr(),
            &res,
            &mut plan_no_inst,
        );
        assert_eq!(ok2, 1);
        assert_eq!(plan_no_inst.delete_glyphs, 12);

        ime_instance_free(inst);
    }

    #[test]
    fn assist_plan_sentence_fix_space_before_punct() {
        let sentence = "đi học .";
        let sentence_c = CString::new(sentence).unwrap();

        let mut res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        assert_eq!(
            ime_assist_check(sentence_c.as_ptr(), sentence.len(), &mut res),
            IME_OK
        );
        assert_eq!(res.count, 2); // lowercase sentence start + space before punct

        let mut plan = ime_assist_plan_v1::zeroed();
        let ok =
            ime_assist_plan_sentence_fix(std::ptr::null(), sentence_c.as_ptr(), &res, &mut plan);
        assert_eq!(ok, 1);
        assert_eq!(plan.fixed_count, 2);
        let rep = unsafe { CStr::from_ptr(plan.replacement.as_ptr()) }
            .to_str()
            .unwrap();
        assert_eq!(rep, "Đi học.");
    }

    #[test]
    fn assist_plan_sentence_fix_no_issues_and_rejects_bad_args() {
        let clean = "Tôi đi học.";
        let clean_c = CString::new(clean).unwrap();

        let mut empty_res = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [unsafe { std::mem::zeroed() }; IME_MAX_ASSIST_ISSUES],
        };
        let mut plan = ime_assist_plan_v1::zeroed();

        // No issues -> 0
        assert_eq!(
            ime_assist_plan_sentence_fix(std::ptr::null(), clean_c.as_ptr(), &empty_res, &mut plan),
            0
        );

        // Null sentence -> 0
        assert_eq!(
            ime_assist_plan_sentence_fix(std::ptr::null(), std::ptr::null(), &empty_res, &mut plan),
            0
        );

        // Null result -> 0
        assert_eq!(
            ime_assist_plan_sentence_fix(
                std::ptr::null(),
                clean_c.as_ptr(),
                std::ptr::null(),
                &mut plan
            ),
            0
        );

        // Null out_plan -> 0
        assert_eq!(
            ime_assist_plan_sentence_fix(
                std::ptr::null(),
                clean_c.as_ptr(),
                &empty_res,
                std::ptr::null_mut()
            ),
            0
        );

        // Bad ABI version -> 0
        empty_res.abi_version = 999;
        assert_eq!(
            ime_assist_plan_sentence_fix(std::ptr::null(), clean_c.as_ptr(), &empty_res, &mut plan),
            0
        );
    }

    /// R-7 (audit vòng 3, 2026-10-23): `plan_issues_from_raw` là **nguồn duy nhất**
    /// của ngữ nghĩa sửa (FFI + Windows). Test khoá các luật lọc để sửa một nơi
    /// là cả 3 OS đổi theo: không auto-fixable · kind lạ · span ngoài câu ·
    /// span == gợi ý · gợi ý chứa ký tự điều khiển · lặp từ nuốt luôn dấu cách
    /// đứng trước.
    #[test]
    fn plan_issues_from_raw_loc_va_ngu_nghia_sua() {
        let sentence = "tôi tôi đi học .";
        let raws = vec![
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_DUPLICATE_WORD,
                start: 4,
                end: 7,
                auto_fixable: true,
                confidence: 90,
                suggest: "tôi".to_string(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_SPELLING,
                start: 8,
                end: 10,
                auto_fixable: false,
                confidence: 50,
                suggest: String::new(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_DIACRITIC_TYPO,
                start: 8,
                end: 10,
                auto_fixable: true,
                confidence: 80,
                suggest: "đi".to_string(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_DIACRITIC_TYPO,
                start: 11,
                end: 14,
                auto_fixable: true,
                confidence: 80,
                suggest: "học\n".to_string(),
            },
            PlanIssueRaw {
                kind: 9_999,
                start: 11,
                end: 14,
                auto_fixable: true,
                confidence: 80,
                suggest: "học".to_string(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_DIACRITIC_TYPO,
                start: 14,
                end: 99,
                auto_fixable: true,
                confidence: 80,
                suggest: ".".to_string(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_SPACE_BEFORE_PUNCT,
                start: 14,
                end: 15,
                auto_fixable: true,
                confidence: 95,
                suggest: String::new(),
            },
        ];

        let issues = plan_issues_from_raw(sentence, &raws);
        assert_eq!(issues.len(), 2, "chỉ lỗi hợp lệ mới vào kế hoạch");
        assert_eq!(issues[0].kind, textvn_assist::IssueKind::DuplicateWord);
        assert_eq!(issues[0].confidence, 90);
        assert!(
            matches!(
                issues[0].fix,
                Some(textvn_assist::Fix::Delete { start: 3, end: 7 })
            ),
            "lặp từ phải nuốt luôn dấu cách trước nó: {:?}",
            issues[0].fix
        );
        assert_eq!(issues[1].kind, textvn_assist::IssueKind::SpaceBeforePunct);
        assert!(
            matches!(
                issues[1].fix,
                Some(textvn_assist::Fix::Delete { start: 14, end: 15 })
            ),
            "xoá đúng dấu cách trước dấu chấm: {:?}",
            issues[1].fix
        );
        // `message` rỗng là chủ ý (kế hoạch sửa không dùng câu thông báo);
        // gợi ý vẫn giữ nguyên để adapter hiển thị nếu cần.
        assert!(issues.iter().all(|i| i.message.is_empty()));
        assert_eq!(issues[0].suggestions, vec!["tôi".to_string()]);
    }

    #[test]
    fn plan_issues_from_raw_double_space_va_space_after_punct() {
        let sentence = "Tôi  đi,học.";
        let raws = vec![
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_DOUBLE_SPACE,
                start: 4,
                end: 5,
                auto_fixable: true,
                confidence: 100,
                suggest: " ".to_string(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_SPACE_AFTER_PUNCT,
                start: 7,
                end: 8,
                auto_fixable: true,
                confidence: 100,
                suggest: ", ".to_string(),
            },
        ];
        let issues = plan_issues_from_raw(sentence, &raws);
        assert_eq!(issues.len(), 2);
        let plan = textvn_assist::plan_sentence_fix(sentence, &issues).expect("phai co plan");
        assert_eq!(plan.fixed_count, 2);
        assert_eq!(plan.delete_from, 4);
        assert_eq!(plan.replacement, "đi, học.");
        let head: String = sentence.chars().take(plan.delete_from).collect();
        assert_eq!(format!("{head}{}", plan.replacement), "Tôi đi, học.");

        // Synthetic span bao trùm cả chuỗi dấu cách (như AssistTests.swift trên macOS: 3..5)
        let sentence_full_span = "Tôi  đi học.";
        let raws_full_span = vec![PlanIssueRaw {
            kind: IME_ASSIST_KIND_DOUBLE_SPACE,
            start: 3,
            end: 5,
            auto_fixable: true,
            confidence: 85,
            suggest: " ".to_string(),
        }];
        let issues_full = plan_issues_from_raw(sentence_full_span, &raws_full_span);
        let plan_full =
            textvn_assist::plan_sentence_fix(sentence_full_span, &issues_full).expect("plan");
        assert_eq!(plan_full.fixed_count, 1);
        assert_eq!(plan_full.delete_from, 3);
        assert_eq!(plan_full.original_tail, "  đi học.");
        assert_eq!(plan_full.replacement, " đi học.");
    }

    #[test]
    fn e29_am_plan_issues_bo_raw_hong_khong_panic() {
        // QA-PNB lô sau — âm E29: raw lỗi (kind lạ, span vượt câu, start>end,
        // auto_fixable=false khi không explicit) phải bị bỏ êm, không panic, không issue rác.
        let sentence = "Tôi  đi,học.";
        let raws = vec![
            PlanIssueRaw {
                kind: 999, // kind lạ — mã wire không biết
                start: 0,
                end: 1,
                auto_fixable: true,
                confidence: 100,
                suggest: "x".to_string(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_DOUBLE_SPACE,
                start: 100, // vượt độ dài câu
                end: 200,
                auto_fixable: true,
                confidence: 100,
                suggest: " ".to_string(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_DOUBLE_SPACE,
                start: 5,
                end: 2, // start > end
                auto_fixable: true,
                confidence: 100,
                suggest: " ".to_string(),
            },
            PlanIssueRaw {
                kind: IME_ASSIST_KIND_DOUBLE_SPACE,
                start: 4,
                end: 5,
                auto_fixable: false, // chỉ-gợi-ý: không vào plan tự động
                confidence: 100,
                suggest: " ".to_string(),
            },
        ];
        let issues = plan_issues_from_raw(sentence, &raws);
        assert!(
            issues.is_empty(),
            "raw hỏng / không auto-fixable phải không sinh issue ở mode tự động: {issues:?}"
        );
        // chế độ explicit: lỗi auto_fixable=false với span hợp lệ vẫn không tự thêm
        // (DOUBLE_SPACE không phải lỗi chỉ-gợi-ý có explicit_fix_text)
        let issues_ex = plan_issues_from_raw_ex(sentence, &raws, true);
        assert!(
            issues_ex.is_empty(),
            "explicit không được nở thêm từ raw hỏng: {issues_ex:?}"
        );
        // chuỗi rỗng + raw hợp lệ: không panic
        let issues_empty = plan_issues_from_raw(
            "",
            &[PlanIssueRaw {
                kind: IME_ASSIST_KIND_DOUBLE_SPACE,
                start: 0,
                end: 1,
                auto_fixable: true,
                confidence: 100,
                suggest: " ".to_string(),
            }],
        );
        assert!(issues_empty.is_empty());
    }

    #[test]
    fn e29_am_double_space_auto_fixable_moi_vao_plan() {
        // Âm: DOUBLE_SPACE với auto_fixable=false không tự sửa ở mode 2.
        let sentence = "Tôi  đi,học.";
        let mk = |auto| PlanIssueRaw {
            kind: IME_ASSIST_KIND_DOUBLE_SPACE,
            start: 4,
            end: 5,
            auto_fixable: auto,
            confidence: 100,
            suggest: " ".to_string(),
        };
        let off = plan_issues_from_raw(sentence, &[mk(false)]);
        assert!(
            off.is_empty(),
            "auto_fixable=false phải không vào plan tự động"
        );
        // Dương kiểm chứng: đủ 2 lỗi auto_fixable thì plan có cả 2 (double space + space after punct)
        let on = plan_issues_from_raw(
            sentence,
            &[
                mk(true),
                PlanIssueRaw {
                    kind: IME_ASSIST_KIND_SPACE_AFTER_PUNCT,
                    start: 7,
                    end: 8,
                    auto_fixable: true,
                    confidence: 100,
                    suggest: ", ".to_string(),
                },
            ],
        );
        assert_eq!(on.len(), 2);
        let plan = textvn_assist::plan_sentence_fix(sentence, &on).expect("plan");
        assert_eq!(plan.fixed_count, 2);
        assert_eq!(plan.replacement, "đi, học.");
    }

    #[test]
    fn e29_am_end_bang_len_hop_le_con_end_len1_bi_bo() {
        // Biên E29: end == số ký tự câu là HỢP LỆ (được nhận), end == len+1 bị bỏ.
        let sentence = "Tôi  đi,học."; // 12 ký tự
        let len = sentence.chars().count();
        assert_eq!(len, 12);
        let mk = |end| PlanIssueRaw {
            kind: IME_ASSIST_KIND_SPACE_AFTER_PUNCT,
            start: 11, // dấu "." cuối câu
            end,
            auto_fixable: true,
            confidence: 100,
            suggest: String::new(),
        };
        // end == len: hợp lệ -> issue được sinh (Insert " " tại end)
        let ok = plan_issues_from_raw(sentence, &[mk(len)]);
        assert_eq!(ok.len(), 1, "end == len phải hợp lệ: {ok:?}");
        // end == len+1: vượt -> bị bỏ êm
        let bad = plan_issues_from_raw(sentence, &[mk(len + 1)]);
        assert!(bad.is_empty(), "end == len+1 phải bị bỏ: {bad:?}");
    }

    #[test]
    fn copy_str_to_c_buf_khong_cat_giua_codepoint_utf8() {
        // "đ" (2 byte) + "ể" (3 byte): tổng 5 byte. Buffer 5 byte (max 4 byte)
        // không được cắt giữa "ể" ở byte 4 mà phải lùi về ranh giới byte 2.
        let mut buf = [0 as c_char; 5];
        let n = copy_str_to_c_buf("để", &mut buf);
        assert_eq!(n, 2);
        let cstr = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()) };
        assert_eq!(cstr.to_str().unwrap(), "đ");
    }

    #[test]
    fn emoji_ffi_search_and_record_use_safe_bounds() {
        let mut inst: *mut ime_instance = std::ptr::null_mut();
        assert_eq!(ime_instance_new(std::ptr::null(), 0, &mut inst), IME_OK);
        assert!(!inst.is_null());

        // 1) Tìm kiếm với `inst == NULL` và từ khóa tiếng Việt có dấu.
        let q = "cười";
        let mut buf = [0u8; 512];
        let mut out_len = 0usize;
        assert_eq!(
            ime_emoji_search(
                std::ptr::null(),
                q.as_ptr(),
                q.len(),
                0,
                5,
                buf.as_mut_ptr(),
                buf.len(),
                &mut out_len
            ),
            IME_OK
        );
        let text = std::str::from_utf8(&buf[..out_len]).unwrap();
        assert!(text.contains('\t') && text.ends_with('\n'));
        assert_eq!(buf[out_len], 0);

        // 2) Ghi nhận dùng 🚀 và kiểm tra MRU đẩy 🚀 lên đầu nhóm Gần đây (0).
        let rocket = "🚀";
        assert_eq!(
            ime_emoji_record_use(inst, rocket.as_ptr(), rocket.len()),
            IME_OK
        );
        assert_eq!(
            ime_emoji_search(
                inst,
                std::ptr::null(),
                0,
                0,
                5,
                buf.as_mut_ptr(),
                buf.len(),
                &mut out_len
            ),
            IME_OK
        );
        let recent = std::str::from_utf8(&buf[..out_len]).unwrap();
        assert!(recent.starts_with("🚀\trocket\t7\n"), "recent={recent}");

        // 3) Buffer quá nhỏ: không bao giờ cắt giữa UTF-8 hoặc ghi tràn.
        let mut tiny = [0u8; 4];
        assert_eq!(
            ime_emoji_search(
                inst,
                std::ptr::null(),
                0,
                0,
                5,
                tiny.as_mut_ptr(),
                tiny.len(),
                &mut out_len
            ),
            IME_OK
        );
        assert_eq!(out_len, 0);
        assert_eq!(tiny[0], 0);

        // 4) Tham số lỗi → IME_ERR_INVALID_ARG.
        assert_eq!(
            ime_emoji_search(
                inst,
                std::ptr::null(),
                3,
                0,
                5,
                buf.as_mut_ptr(),
                buf.len(),
                &mut out_len
            ),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_emoji_record_use(std::ptr::null_mut(), rocket.as_ptr(), rocket.len()),
            IME_ERR_INVALID_ARG
        );

        ime_instance_free(inst);
    }

    /// E178: query tiếng Việt > 128 byte có char vắt qua byte 128 vẫn trả `IME_OK` (cắt ở ranh giới UTF-8);
    /// bytes UTF-8 hỏng trả `IME_ERR_INVALID_ARG`; Dream RSI `keys_typed` được lưu kể cả khi chưa học từ mới.
    #[test]
    fn e178_emoji_search_truncates_utf8_at_char_boundary() {
        let inst = new_default();
        // 42 * "a" (42 byte) + 29 * "á" (58 byte) + "ă" + ... -> đảm bảo có ký tự 2/3 byte vắt qua mốc 128.
        let mut q = "a".repeat(127);
        q.push('ệ'); // 3 bytes tại 127..130!
        q.push_str("abc");
        let mut buf = [0u8; 512];
        let mut out_len = 0usize;
        assert_eq!(
            ime_emoji_search(
                inst,
                q.as_ptr(),
                q.len(),
                0xFF,
                5,
                buf.as_mut_ptr(),
                buf.len(),
                &mut out_len
            ),
            IME_OK
        );
        let bad_utf8 = [0xFFu8, 0xFE];
        assert_eq!(
            ime_emoji_search(
                inst,
                bad_utf8.as_ptr(),
                bad_utf8.len(),
                0xFF,
                5,
                buf.as_mut_ptr(),
                buf.len(),
                &mut out_len
            ),
            IME_ERR_INVALID_ARG
        );
        ime_instance_free(inst);
    }

    #[test]
    fn e178_persist_style_profile_saves_rsi_keys_without_new_words() {
        let dir = std::env::temp_dir().join(format!("textvn-e178-rsi-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let cfg = r#"{"config_version":1,"auto_capitalize":false}"#;
        std::fs::write(&path, cfg).unwrap();
        let inst = new_default();
        assert_eq!(ime_reload_config(inst, cfg.as_ptr(), cfg.len()), 0);
        let mut out = ime_result_v1::zeroed_pass();
        for (vk, ch) in [(b'A' as u32, b'a' as u32), (0x20, b' ' as u32)] {
            let k = ime_key_v1 {
                abi_version: IME_ABI_VERSION,
                vk,
                ch,
                mods: 0,
                key_down: 1,
                is_repeat: 0,
                is_injected: 0,
                _reserved: 0,
            };
            assert_eq!(ime_key(inst, &k, &mut out), IME_OK);
        }
        let p = path.to_str().unwrap();
        assert_eq!(ime_style_profile_persist(inst, p.as_ptr(), p.len()), 0);
        let parsed = textvn_config::parse_config(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(parsed.style_profile.rsi.keys_typed > 0);
        ime_instance_free(inst);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
