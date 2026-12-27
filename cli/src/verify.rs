// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn verify` — chứng minh **header C khớp code Rust** (P0-2 §6).
//!
//! Vì sao cần: `ffi/include/textvn_ffi.h` đang được giữ **tay** (chưa có `xtask cbindgen` —
//! cần crate `cbindgen` + nightly). Nguy cơ thật là sửa struct/hằng ở một bên quên bên kia;
//! test `size_of` không bắt được (thêm 1 trường `u8` có thể không đổi size do padding).
//!
//! Lệnh này kiểm 4 tầng, tất cả **tự suy ra từ code đang chạy** (không hardcode kết quả):
//! 1. **Kích thước/offset** — `size_of`/`offset_of` trên struct thật (giống `sizes`).
//! 2. **Hằng** — mọi `#define IME_*` trong header phải có giá trị **bằng** hằng Rust tương ứng.
//! 3. **Trường struct** — danh sách tên trường trong header phải khớp `stringify!` của struct Rust
//!    (thêm/bớt trường ở Rust mà quên sửa header → biên dịch hỏng hoặc check đỏ).
//! 4. **Hàm export** — danh sách + thứ tự prototype `ime_*` trong header phải khớp
//!    thứ tự khai báo `#[no_mangle] pub extern "C"` trong `ffi/src/lib.rs`
//!    (đổi tên/thêm/bớt/đảo thứ tự ở một bên mà quên bên kia → link sai hoặc
//!    tài liệu vòng đời sai).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::mem::{offset_of, size_of};

use textvn_ffi::*;

/// Tên trường của struct Rust, **tự suy ra lúc biên dịch**: thêm/bớt trường mà quên
/// cập nhật chỗ này → hỏng build (đúng ý đồ: bắt buộc phải xem lại header).
macro_rules! field_names {
    ($t:ty { $($f:ident),+ $(,)? }) => {
        &[$(stringify!($f)),+]
    };
}

/// Hằng ABI: (tên trong header C, giá trị lấy từ Rust).
fn abi_constants() -> Vec<(&'static str, i64)> {
    vec![
        // version / giới hạn
        ("IME_ABI_VERSION", IME_ABI_VERSION as i64),
        ("IME_MAX_TEXT", IME_MAX_TEXT as i64),
        ("IME_MAX_SUGGEST", IME_MAX_SUGGEST as i64),
        // error codes
        ("IME_OK", IME_OK as i64),
        ("IME_ERR_INVALID_ARG", IME_ERR_INVALID_ARG as i64),
        ("IME_ERR_CONFIG", IME_ERR_CONFIG as i64),
        ("IME_ERR_ABI", IME_ERR_ABI as i64),
        ("IME_ERR_INTERNAL", IME_ERR_INTERNAL as i64),
        ("IME_ERR_STALE_SELECTION", IME_ERR_STALE_SELECTION as i64),
        // action
        ("IME_ACTION_PASS", ACTION_PASS as i64),
        ("IME_ACTION_REPLACE", ACTION_REPLACE as i64),
        ("IME_ACTION_COMMIT", ACTION_COMMIT as i64),
        ("IME_ACTION_RESTORE", ACTION_RESTORE as i64),
        // flags
        ("IME_FLAG_CONSUMED", IME_FLAG_CONSUMED as i64),
        ("IME_FLAG_WORD_END", IME_FLAG_WORD_END as i64),
        ("IME_FLAG_ERROR", IME_FLAG_ERROR as i64),
        ("IME_FLAG_SUGGEST", IME_FLAG_SUGGEST as i64),
        // modifier (core đặt tên MOD_*, header đặt tên IME_MOD_*)
        ("IME_MOD_SHIFT", MOD_SHIFT as i64),
        ("IME_MOD_CTRL", MOD_CTRL as i64),
        ("IME_MOD_ALT", MOD_ALT as i64),
        ("IME_MOD_SUPER", MOD_SUPER as i64),
        ("IME_MOD_META", MOD_META as i64),
        ("IME_MOD_CAPS", MOD_CAPS as i64),
        ("IME_MOD_FN", MOD_FN as i64),
        // field role
        ("IME_FIELD_UNKNOWN", IME_FIELD_UNKNOWN as i64),
        ("IME_FIELD_BODY", IME_FIELD_BODY as i64),
        ("IME_FIELD_EDITBOX", IME_FIELD_EDITBOX as i64),
        ("IME_FIELD_ADDRESS_BAR", IME_FIELD_ADDRESS_BAR as i64),
        ("IME_FIELD_SEARCH", IME_FIELD_SEARCH as i64),
        ("IME_FIELD_COMBO", IME_FIELD_COMBO as i64),
        ("IME_FIELD_CANDIDATE", IME_FIELD_CANDIDATE as i64),
        ("IME_FIELD_TEXTAREA", IME_FIELD_TEXTAREA as i64),
        ("IME_FIELD_WEB", IME_FIELD_WEB as i64),
        ("IME_FIELD_TERMINAL", IME_FIELD_TERMINAL as i64),
        ("IME_FIELD_SECURE", IME_FIELD_SECURE as i64),
        // capability
        ("IME_CAP_PREEDIT", IME_CAP_PREEDIT as i64),
        ("IME_CAP_SELECTION", IME_CAP_SELECTION as i64),
        ("IME_CAP_FIELD_DETECT", IME_CAP_FIELD_DETECT as i64),
        ("IME_CAP_INJECT_VK", IME_CAP_INJECT_VK as i64),
        // strategy
        ("IME_STRATEGY_PREEDIT", IME_STRATEGY_PREEDIT),
        ("IME_STRATEGY_BACKSPACE_TYPE", IME_STRATEGY_BACKSPACE_TYPE),
        (
            "IME_STRATEGY_SELECTION_REPLACE",
            IME_STRATEGY_SELECTION_REPLACE,
        ),
        (
            "IME_STRATEGY_FORWARD_AS_COMMIT",
            IME_STRATEGY_FORWARD_AS_COMMIT,
        ),
        ("IME_STRATEGY_PASSTHROUGH", IME_STRATEGY_PASSTHROUGH),
        // assist constants (P4-0 §4 / §5)
        (
            "IME_ASSIST_KIND_DUPLICATE_WORD",
            IME_ASSIST_KIND_DUPLICATE_WORD as i64,
        ),
        (
            "IME_ASSIST_KIND_SPACE_BEFORE_PUNCT",
            IME_ASSIST_KIND_SPACE_BEFORE_PUNCT as i64,
        ),
        (
            "IME_ASSIST_KIND_SPACE_AFTER_PUNCT",
            IME_ASSIST_KIND_SPACE_AFTER_PUNCT as i64,
        ),
        (
            "IME_ASSIST_KIND_DOUBLE_SPACE",
            IME_ASSIST_KIND_DOUBLE_SPACE as i64,
        ),
        (
            "IME_ASSIST_KIND_LOWERCASE_SENTENCE",
            IME_ASSIST_KIND_LOWERCASE_SENTENCE as i64,
        ),
        (
            "IME_ASSIST_KIND_DIACRITIC_TYPO",
            IME_ASSIST_KIND_DIACRITIC_TYPO as i64,
        ),
        (
            "IME_ASSIST_KIND_SENTENCE_REPEAT",
            IME_ASSIST_KIND_SENTENCE_REPEAT as i64,
        ),
        (
            "IME_ASSIST_KIND_DOUBLE_NEGATIVE",
            IME_ASSIST_KIND_DOUBLE_NEGATIVE as i64,
        ),
        (
            "IME_ASSIST_KIND_COMMA_AT_END",
            IME_ASSIST_KIND_COMMA_AT_END as i64,
        ),
        ("IME_ASSIST_KIND_SPELLING", IME_ASSIST_KIND_SPELLING as i64),
        (
            "IME_ASSIST_KIND_ARTICLE_AN",
            IME_ASSIST_KIND_ARTICLE_AN as i64,
        ),
        (
            "IME_ASSIST_KIND_WORD_CONFUSION",
            IME_ASSIST_KIND_WORD_CONFUSION as i64,
        ),
        (
            "IME_ASSIST_KIND_LOWERCASE_PRONOUN",
            IME_ASSIST_KIND_LOWERCASE_PRONOUN as i64,
        ),
        (
            "IME_ASSIST_KIND_INVALID_DATE",
            IME_ASSIST_KIND_INVALID_DATE as i64,
        ),
        (
            "IME_ASSIST_KIND_INVALID_MONEY",
            IME_ASSIST_KIND_INVALID_MONEY as i64,
        ),
        ("IME_MAX_ASSIST_ISSUES", IME_MAX_ASSIST_ISSUES as i64),
        ("IME_MAX_ASSIST_MSG", IME_MAX_ASSIST_MSG as i64),
        ("IME_MAX_ASSIST_SUGGEST", IME_MAX_ASSIST_SUGGEST as i64),
        (
            "IME_MAX_SENTENCE_FIX_CHARS",
            IME_MAX_SENTENCE_FIX_CHARS as i64,
        ),
        ("IME_ASSIST_TRIGGER_NONE", IME_ASSIST_TRIGGER_NONE as i64),
        ("IME_ASSIST_TRIGGER_WORD", IME_ASSIST_TRIGGER_WORD as i64),
        (
            "IME_ASSIST_TRIGGER_SENTENCE",
            IME_ASSIST_TRIGGER_SENTENCE as i64,
        ),
        ("IME_ASSIST_PLAN_EXPLICIT", IME_ASSIST_PLAN_EXPLICIT as i64),
        // SF-1b (P0-6 §4): session nghiệp vụ dùng chung.
        ("IME_SESSION_ABI_VERSION", IME_SESSION_ABI_VERSION as i64),
        ("IME_SESSION_MAX_CMDS", IME_SESSION_MAX_CMDS as i64),
        ("IME_SESSION_ARENA", IME_SESSION_ARENA as i64),
        ("IME_ERR_BUFFER", IME_ERR_BUFFER as i64),
        ("IME_SCAP_PREEDIT", IME_SCAP_PREEDIT as i64),
        (
            "IME_SCAP_SURROUNDING_TEXT",
            IME_SCAP_SURROUNDING_TEXT as i64,
        ),
        (
            "IME_SCAP_DELETE_SURROUNDING",
            IME_SCAP_DELETE_SURROUNDING as i64,
        ),
        ("IME_SCAP_INLINE_GHOST", IME_SCAP_INLINE_GHOST as i64),
        ("IME_SCAP_KEY_UP_EVENTS", IME_SCAP_KEY_UP_EVENTS as i64),
        ("IME_SCAP_FORWARD_KEY", IME_SCAP_FORWARD_KEY as i64),
        // SF-SO: session tự sở hữu engine.
        ("IME_SCAP_ENGINE", IME_SCAP_ENGINE as i64),
        ("IME_SCAP_POLICY_LINUX", IME_SCAP_POLICY_LINUX as i64),
        ("IME_SCAP_POLICY_IMK", IME_SCAP_POLICY_IMK as i64),
        ("IME_SCAP_DOC_MODEL", IME_SCAP_DOC_MODEL as i64),
        // SEL-1 (P0-9 §3): kiểm tra & sửa toàn văn bản bôi đen.
        ("IME_DOCUMENT_ABI_VERSION", IME_DOCUMENT_ABI_VERSION as i64),
        ("IME_DOCUMENT_MAX_CHARS", IME_DOCUMENT_MAX_CHARS as i64),
        (
            "IME_DOC_FLAG_AUTO_CAPITALIZE",
            IME_DOC_FLAG_AUTO_CAPITALIZE as i64,
        ),
        (
            "IME_DOC_FLAG_FRAGMENT_START",
            IME_DOC_FLAG_FRAGMENT_START as i64,
        ),
        (
            "IME_DOC_FLAG_INCLUDE_SUGGESTIONS",
            IME_DOC_FLAG_INCLUDE_SUGGESTIONS as i64,
        ),
        ("IME_DOC_STATUS_OK", IME_DOC_STATUS_OK as i64),
        ("IME_DOC_STATUS_TOO_LONG", IME_DOC_STATUS_TOO_LONG as i64),
        ("IME_SCAP_DOC_MODEL", IME_SCAP_DOC_MODEL as i64),
        // SEL-1 (P0-9 §3): kiểm tra & sửa toàn văn bản bôi đen.
        ("IME_DOCUMENT_ABI_VERSION", IME_DOCUMENT_ABI_VERSION as i64),
        ("IME_DOCUMENT_MAX_CHARS", IME_DOCUMENT_MAX_CHARS as i64),
        (
            "IME_DOC_FLAG_AUTO_CAPITALIZE",
            IME_DOC_FLAG_AUTO_CAPITALIZE as i64,
        ),
        (
            "IME_DOC_FLAG_FRAGMENT_START",
            IME_DOC_FLAG_FRAGMENT_START as i64,
        ),
        (
            "IME_DOC_FLAG_INCLUDE_SUGGESTIONS",
            IME_DOC_FLAG_INCLUDE_SUGGESTIONS as i64,
        ),
        ("IME_DOC_STATUS_OK", IME_DOC_STATUS_OK as i64),
        ("IME_DOC_STATUS_TOO_LONG", IME_DOC_STATUS_TOO_LONG as i64),
        ("IME_SMOD_INJECTED", IME_SMOD_INJECTED as i64),
        ("IME_SEV_KEYDOWN", IME_SEV_KEYDOWN as i64),
        ("IME_SEV_KEYUP", IME_SEV_KEYUP as i64),
        ("IME_SEV_FOCUS_IN", IME_SEV_FOCUS_IN as i64),
        ("IME_SEV_FOCUS_OUT", IME_SEV_FOCUS_OUT as i64),
        ("IME_SEV_CARET_MOVED", IME_SEV_CARET_MOVED as i64),
        ("IME_SEV_SURROUNDING", IME_SEV_SURROUNDING as i64),
        ("IME_SEV_RESET", IME_SEV_RESET as i64),
        ("IME_SEV_TIMER", IME_SEV_TIMER as i64),
        ("IME_SEV_IPC", IME_SEV_IPC as i64),
        ("IME_SEV_ASSIST_ACTION", IME_SEV_ASSIST_ACTION as i64),
        ("IME_SEV_OUTPUT_STRATEGY", IME_SEV_OUTPUT_STRATEGY as i64),
        ("IME_SEV_EMOJI_ACCEPT", IME_SEV_EMOJI_ACCEPT as i64),
        ("IME_SEV_CONTEXT_CHECK", IME_SEV_CONTEXT_CHECK as i64),
        ("IME_SFOCUS_SECURE", IME_SFOCUS_SECURE as i64),
        ("IME_SFOCUS_TERMINAL", IME_SFOCUS_TERMINAL as i64),
        ("IME_SRESET_TOOLKIT", IME_SRESET_TOOLKIT as i64),
        ("IME_SRESET_FOCUS", IME_SRESET_FOCUS as i64),
        ("IME_SRESET_APP", IME_SRESET_APP as i64),
        ("IME_SRESET_FOCUS_RETURN", IME_SRESET_FOCUS_RETURN as i64),
        (
            "IME_SRESET_TOOLKIT_UNSEEN",
            IME_SRESET_TOOLKIT_UNSEEN as i64,
        ),
        ("IME_SASSIST_SELECT", IME_SASSIST_SELECT as i64),
        ("IME_SASSIST_DISMISS", IME_SASSIST_DISMISS as i64),
        ("IME_SASSIST_UNDO", IME_SASSIST_UNDO as i64),
        ("IME_SCMD_SET_PREEDIT", IME_SCMD_SET_PREEDIT as i64),
        ("IME_SCMD_COMMIT", IME_SCMD_COMMIT as i64),
        ("IME_SCMD_DELETE_BEFORE", IME_SCMD_DELETE_BEFORE as i64),
        ("IME_SCMD_FORWARD_KEY", IME_SCMD_FORWARD_KEY as i64),
        ("IME_SCMD_EAT_KEY", IME_SCMD_EAT_KEY as i64),
        ("IME_SCMD_GHOST", IME_SCMD_GHOST as i64),
        (
            "IME_SCMD_GHOST_AFTER_KEYUP",
            IME_SCMD_GHOST_AFTER_KEYUP as i64,
        ),
        ("IME_SCMD_ASSIST_SHOW", IME_SCMD_ASSIST_SHOW as i64),
        ("IME_SCMD_ASSIST_HIDE", IME_SCMD_ASSIST_HIDE as i64),
        ("IME_SCMD_TIMER_START", IME_SCMD_TIMER_START as i64),
        ("IME_SCMD_TIMER_CANCEL", IME_SCMD_TIMER_CANCEL as i64),
        ("IME_SCMD_IPC", IME_SCMD_IPC as i64),
        ("IME_SCMD_MODE_INDICATOR", IME_SCMD_MODE_INDICATOR as i64),
        ("IME_SCMD_ENGINE_RESET", IME_SCMD_ENGINE_RESET as i64),
        ("IME_SCMD_RETRACT_PREEDIT", IME_SCMD_RETRACT_PREEDIT as i64),
        ("IME_SCMD_CARET_LEFT", IME_SCMD_CARET_LEFT as i64),
        (
            "IME_SCMD_EMOJI_INLINE_SHOW",
            IME_SCMD_EMOJI_INLINE_SHOW as i64,
        ),
        (
            "IME_SCMD_EMOJI_INLINE_HIDE",
            IME_SCMD_EMOJI_INLINE_HIDE as i64,
        ),
        (
            "IME_SCMD_EMOJI_OPEN_BROWSER",
            IME_SCMD_EMOJI_OPEN_BROWSER as i64,
        ),
        (
            "IME_SCMD_MATH_SMART_PASTE",
            IME_SCMD_MATH_SMART_PASTE as i64,
        ),
        // SF-3 (P0-6 §5 compose): planner dùng chung.
        ("IME_COMPOSE_ABI_VERSION", IME_COMPOSE_ABI_VERSION as i64),
        ("IME_COMPOSE_MAX", IME_COMPOSE_MAX as i64),
        ("IME_COMPOSE_POLICY_TSF", IME_COMPOSE_POLICY_TSF as i64),
        ("IME_COMPOSE_POLICY_LINUX", IME_COMPOSE_POLICY_LINUX as i64),
        ("IME_CKEY_CHAR", IME_CKEY_CHAR as i64),
        ("IME_CKEY_BACKSPACE", IME_CKEY_BACKSPACE as i64),
        ("IME_CKEY_ESCAPE", IME_CKEY_ESCAPE as i64),
        ("IME_CKEY_ENTER", IME_CKEY_ENTER as i64),
        ("IME_CKEY_TAB", IME_CKEY_TAB as i64),
        ("IME_CKEY_CTRL_SPACE", IME_CKEY_CTRL_SPACE as i64),
        ("IME_CKEY_OTHER", IME_CKEY_OTHER as i64),
        ("IME_CKEY_ALTGR", IME_CKEY_ALTGR as i64),
        // SF-3 pha 3b: kế hoạch áp outcome macOS IMK.
        ("IME_IMK_ABI_VERSION", IME_IMK_ABI_VERSION as i64),
        ("IME_IMK_MAX_OPS", IME_IMK_MAX_OPS as i64),
        ("IME_IMK_ARENA", IME_IMK_ARENA as i64),
        ("IME_IMK_PASS", IME_IMK_PASS as i64),
        ("IME_IMK_REPLACE", IME_IMK_REPLACE as i64),
        ("IME_IMK_COMMIT", IME_IMK_COMMIT as i64),
        ("IME_IMK_RESTORE", IME_IMK_RESTORE as i64),
        ("IME_IMK_STRATEGY_PREEDIT", IME_IMK_STRATEGY_PREEDIT as i64),
        (
            "IME_IMK_STRATEGY_BACKSPACE_TYPE",
            IME_IMK_STRATEGY_BACKSPACE_TYPE as i64,
        ),
        (
            "IME_IMK_STRATEGY_SELECTION_REPLACE",
            IME_IMK_STRATEGY_SELECTION_REPLACE as i64,
        ),
        (
            "IME_IMK_STRATEGY_FORWARD_AS_COMMIT",
            IME_IMK_STRATEGY_FORWARD_AS_COMMIT as i64,
        ),
        (
            "IME_IMK_STRATEGY_PASSTHROUGH",
            IME_IMK_STRATEGY_PASSTHROUGH as i64,
        ),
        ("IME_IMK_MARKED_RANGE", IME_IMK_MARKED_RANGE as i64),
        ("IME_IMK_SELECTION", IME_IMK_SELECTION as i64),
        (
            "IME_IMK_PREEDIT_OVER_LIMIT",
            IME_IMK_PREEDIT_OVER_LIMIT as i64,
        ),
        (
            "IME_IMK_OP_RETRACT_MARKED",
            IME_IMK_OP_RETRACT_MARKED as i64,
        ),
        (
            "IME_IMK_OP_DELETE_BACKWARD",
            IME_IMK_OP_DELETE_BACKWARD as i64,
        ),
        ("IME_IMK_OP_SET_MARKED", IME_IMK_OP_SET_MARKED as i64),
        ("IME_IMK_OP_INSERT", IME_IMK_OP_INSERT as i64),
        (
            "IME_IMK_OP_CLEAR_MARKED_STATE",
            IME_IMK_OP_CLEAR_MARKED_STATE as i64,
        ),
        ("IME_IMK_OP_RESET_ENGINE", IME_IMK_OP_RESET_ENGINE as i64),
        ("IME_IMK_AT_CARET", IME_IMK_AT_CARET as i64),
        ("IME_IMK_AT_MARKED_RANGE", IME_IMK_AT_MARKED_RANGE as i64),
        ("IME_IMK_AT_SELECTION", IME_IMK_AT_SELECTION as i64),
        // SF-4: cổng chữ mờ.
        ("IME_GHOST_SECURE", IME_GHOST_SECURE as i64),
        ("IME_GHOST_TERMINAL", IME_GHOST_TERMINAL as i64),
        ("IME_GHOST_ASSIST_VISIBLE", IME_GHOST_ASSIST_VISIBLE as i64),
        ("IME_GHOST_SUGGEST_OFF", IME_GHOST_SUGGEST_OFF as i64),
        (
            "IME_GHOST_TEXT_AFTER_CARET",
            IME_GHOST_TEXT_AFTER_CARET as i64,
        ),
        // SF-5: luật phím bảng gợi ý sống.
        ("IME_ALIVE_KEEP", IME_ALIVE_KEEP as i64),
        ("IME_ALIVE_DISMISS", IME_ALIVE_DISMISS as i64),
        ("IME_ALIVE_CLOSE", IME_ALIVE_CLOSE as i64),
        ("IME_ALIVE_RECALL", IME_ALIVE_RECALL as i64),
        ("IME_ALIVE_APPLY_1", IME_ALIVE_APPLY_1 as i64),
        ("IME_AUNDO_KEEP", IME_AUNDO_KEEP as i64),
        ("IME_AUNDO_CLEAR", IME_AUNDO_CLEAR as i64),
        ("IME_AUNDO_UNDO", IME_AUNDO_UNDO as i64),
        ("IME_ASSIST_UNDO_WINDOW_MS", IME_ASSIST_UNDO_WINDOW_MS),
        ("IME_ACHECK_TRIGGER", IME_ACHECK_TRIGGER as i64),
        ("IME_ACHECK_ON_DEMAND", IME_ACHECK_ON_DEMAND as i64),
        ("IME_ACHECK_FRAGMENT", IME_ACHECK_FRAGMENT as i64),
        ("IME_ACHECK_IDLE", IME_ACHECK_IDLE as i64),
        // SF-7: bộ chọn Emoji dùng chung.
        (
            "IME_EMOJI_PICKER_ABI_VERSION",
            IME_EMOJI_PICKER_ABI_VERSION as i64,
        ),
        ("IME_EPK_LAYOUT_GRID", IME_EPK_LAYOUT_GRID as i64),
        ("IME_EPK_LAYOUT_LIST", IME_EPK_LAYOUT_LIST as i64),
        ("IME_EPK_LAYOUT_BROWSER", IME_EPK_LAYOUT_BROWSER as i64), // EMOJI-6e
        ("IME_EPK_KEY_ESCAPE", IME_EPK_KEY_ESCAPE as i64),
        ("IME_EPK_KEY_ENTER", IME_EPK_KEY_ENTER as i64),
        ("IME_EPK_KEY_TAB", IME_EPK_KEY_TAB as i64),
        ("IME_EPK_KEY_SHIFT_TAB", IME_EPK_KEY_SHIFT_TAB as i64),
        ("IME_EPK_KEY_BACKSPACE", IME_EPK_KEY_BACKSPACE as i64),
        ("IME_EPK_KEY_LEFT", IME_EPK_KEY_LEFT as i64),
        ("IME_EPK_KEY_RIGHT", IME_EPK_KEY_RIGHT as i64),
        ("IME_EPK_KEY_UP", IME_EPK_KEY_UP as i64),
        ("IME_EPK_KEY_DOWN", IME_EPK_KEY_DOWN as i64),
        ("IME_EPK_KEY_CHAR", IME_EPK_KEY_CHAR as i64),
        ("IME_EPK_NOT_OPEN", IME_EPK_NOT_OPEN as i64),
        ("IME_EPK_REDRAW", IME_EPK_REDRAW as i64),
        ("IME_EPK_COMMIT", IME_EPK_COMMIT as i64),
        ("IME_EPK_CLOSED", IME_EPK_CLOSED as i64),
        ("IME_EPK_VIEW_MAX", IME_EPK_VIEW_MAX as i64),
        ("IME_EPK_TEXT_MAX", IME_EPK_TEXT_MAX as i64),
        ("IME_EPK_QUERY_MAX", IME_EPK_QUERY_MAX as i64),
        ("IME_EPK_DETAIL_TEXT_MAX", IME_EPK_DETAIL_TEXT_MAX as i64), // EMOJI-6e
    ]
}

/// Danh sách hàm C xuất ra — **1 nguồn sự thật cho cả 2 phía** (P0-2 §1/§6).
/// Thứ tự là thứ tự **chuẩn** (canonical): khớp khối `/* ---- API ---- */`
/// trong `ffi/include/textvn_ffi.h` (vốn theo P0-2 §1: verify → resolve →
/// last_error ở cuối) và khớp thứ tự khai báo `#[no_mangle] pub extern "C"`
/// trong `ffi/src/lib.rs`. Đổi thứ tự/thêm/bớt/đổi tên hàm ở một bên mà quên
/// bên kia → `verify` đỏ.
///
/// Vì sao cần: `ffi/include/textvn_ffi.h` đang giữ **tay** (chưa có
/// `cargo xtask cbindgen`). Test size/offset không bắt được việc đổi tên hàm
/// (`ime_reset` → `ime_clear`) hay đảo thứ tự khai báo — nhưng adapter C/C++
/// link theo tên, còn người đọc header tin vào thứ tự để hiểu vòng đời.
fn abi_exports() -> Vec<&'static str> {
    vec![
        "ime_abi_version",
        "ime_instance_new",
        "ime_instance_free",
        "ime_set_context",
        "ime_key",
        "ime_reset",
        "ime_reset_with_tail",
        "ime_peek_completion",
        "ime_emoji_ghost_hint",
        "ime_convert_selection",
        "ime_reload_config",
        // ENT-POLICY-1: chính sách quản trị doanh nghiệp (khai báo ngay sau ime_reload_config trong header).
        "ime_policy_locked_keys",
        "ime_policy_is_locked",
        "ime_policy_display_json",
        "ime_diag_summary_json",
        "ime_macro_validate",
        "ime_macro_error_message",
        "ime_config_write_changes",
        "ime_config_reset_keys",
        "ime_suggest",
        "ime_appdb_verify",
        "ime_strategy_resolve",
        "ime_last_error",
        "ime_assist_trigger_kind",
        "ime_assist_check",
        "ime_assist_check_instance",
        // SF-10 mục 2b-1: kiểm câu + luật lọc một nguồn.
        "ime_assist_filter_result",
        "ime_assist_check_instance_ex",
        "ime_assist_sentence_tail",
        "ime_assist_glyph_len",
        "ime_assist_set_spell_provider",
        "ime_assist_check_v1",
        "ime_assist_check_v1_with",
        "ime_assist_sentence_tail_v1",
        "ime_assist_plan_sentence_fix",
        "ime_assist_plan_sentence_fix_ex",
        // P7 (vòng 54): User Style Profile — học (note) + drain JSON.
        "ime_style_note_correction",
        "ime_style_profile_drain",
        // SEL-5b: app macOS (không engine) cộng sel_fixes thẳng vào config.json.
        "ime_style_add_sel_fixes",
        "ime_style_profile_persist",
        // P12: Emoji Picker nhẹ — tìm kiếm VI/EN không dấu + ghi nhận MRU/Dream RSI.
        "ime_emoji_search",
        "ime_emoji_record_use",
        // SF-1b (P0-6 §4): C ABI session dùng chung 3 OS.
        "ime_session_new",
        "ime_session_free",
        "ime_session_event",
        "ime_session_reload_config",
        // E227: đối chiếu chữ quanh con trỏ sau khi dừng tay.
        "ime_session_wants_context_check",
        // SF-16/SF-15: ngữ cảnh ô mỗi phím cho cutover.
        // SF-15c: năng lực client lúc chạy (xoá được chữ đã commit không).
        "ime_session_set_client_caps",
        "ime_session_set_context",
        // SF-16c: bộ kiểm chính tả của OS cho Trợ lý trong session.
        "ime_session_set_spell_provider",
        // SF-18: lưu hồ sơ học của engine trong session.
        "ime_session_style_persist",
        // MATH-2: lưu cấu hình Math từ lệnh IME_SCMD_IPC (IBus/Fcitx5).
        "ime_session_ipc_persist",
        // SEL-5b: đếm lỗi đã sửa từ kiểm tra vùng chọn (Dream RSI sel_fixes).
        "ime_session_note_sel_fixes",
        "ime_note_sel_fixes",
        "ime_session_emoji_ghost_hint",
        "ime_session_emoticon_suggestions",
        "ime_session_emoticon_suggest_len",
        "ime_session_emoji_accept_suggestion",
        "ime_session_emoji_picker_query",
        "ime_session_emoji_picker_committed_len",
        "ime_session_emoji_picker_suggestions",
        // LOOP-1 phần 2b: đường chậm của session.
        "ime_session_set_idle_poll",
        "ime_session_poll_idle",
        // MATH-4: Smart Formula Paste (G8/G22).
        "ime_session_smart_paste",
        // SF-3 (P0-6 §5 compose).
        "ime_compose_plan",
        "ime_imk_plan",
        "ime_ghost_label",
        // SF-5: luật quyết định Trợ lý dùng chung.
        "ime_assist_live_key",
        "ime_assist_idle_arms",
        "ime_assist_undo_key",
        "ime_assist_undo_valid",
        // SF-10 mục 5 (E108): cổng Trợ lý theo app dùng chung.
        "ime_assist_app_disabled",
        // E116 (SF-14): IMK PASS có marked giữ buffer câu.
        "ime_imk_pass_keeps_sentence",
        // SF-12 (G22): ánh xạ phím Linux một nguồn.
        "ime_keysym_to_vk_ch",
        // SF-7: bộ chọn Emoji dùng chung 3 OS.
        "ime_emoji_picker_new",
        "ime_emoji_picker_free",
        "ime_emoji_picker_open",
        "ime_emoji_picker_close",
        "ime_emoji_picker_switch_category",
        "ime_emoji_picker_scroll",
        "ime_emoji_picker_key",
        "ime_emoji_picker_pick",
        "ime_emoji_picker_view",
        "ime_emoji_entry_detail", // EMOJI-6e
        // SF-6 (P0-6 §5): nhận diện ô nhập + đường dẫn socket IPC dùng chung 3 OS.
        "ime_field_is_terminal_linux",
        "ime_field_classify_linux",
        "ime_field_is_terminal_mac",
        "ime_field_classify_mac",
        "ime_field_normalize_app_id_mac",
        "ime_ipc_resolve_linux_socket_path",
        "ime_ipc_resolve_macos_socket_path",
        // SEL-1 (P0-9 §3).
        "ime_document_check_v1",
        "ime_document_report_free",
        "ime_document_report_summary",
        "ime_document_report_get_edit",
        "ime_document_report_apply",
        "ime_document_report_apply_checked",
    ]
}

/// Danh sách trường struct Rust (tự sinh) + tên `typedef` tương ứng trong header.
fn abi_structs() -> Vec<(&'static str, &'static [&'static str])> {
    vec![
        (
            "ime_key_v1",
            field_names!(ime_key_v1 {
                abi_version,
                vk,
                ch,
                mods,
                key_down,
                is_repeat,
                is_injected,
                _reserved,
            }),
        ),
        (
            "ime_result_v1",
            field_names!(ime_result_v1 {
                abi_version,
                action,
                delete_count,
                insert_len,
                preedit_len,
                cursor_left,
                flags,
                insert,
                preedit,
            }),
        ),
        (
            "ime_context_v1",
            field_names!(ime_context_v1 {
                abi_version,
                enabled,
                secure,
                field_role,
                caps,
                app_id,
                element_name,
                hint,
            }),
        ),
        (
            "ime_suggest_v1",
            field_names!(ime_suggest_v1 {
                abi_version,
                count,
                lens,
                items,
            }),
        ),
        (
            "ime_assist_issue_v1",
            field_names!(ime_assist_issue_v1 {
                kind,
                start,
                end,
                auto_fixable,
                confidence,
                message,
                suggest_len,
                suggest,
            }),
        ),
        (
            "ime_assist_result_v1",
            field_names!(ime_assist_result_v1 {
                abi_version,
                count,
                issues,
            }),
        ),
        (
            "ime_os_spell_v1",
            field_names!(ime_os_spell_v1 {
                abi_version,
                contains,
                suggest,
                ctx,
            }),
        ),
        (
            "ime_assist_plan_v1",
            field_names!(ime_assist_plan_v1 {
                abi_version,
                fixed_count,
                delete_from,
                delete_chars,
                delete_glyphs,
                replacement,
                original_tail,
            }),
        ),
        (
            "ime_session_config_v1",
            field_names!(ime_session_config_v1 {
                abi_version,
                caps,
                config_json,
                config_len,
            }),
        ),
        (
            "ime_session_event_v1",
            field_names!(ime_session_event_v1 {
                abi_version,
                kind,
                vk,
                ch,
                mods,
                now_ms,
                text,
                text_len,
                arg,
            }),
        ),
        (
            "ime_session_cmd_v1",
            field_names!(ime_session_cmd_v1 {
                kind,
                arg0,
                arg1,
                text_off,
                text_len,
            }),
        ),
        (
            "ime_session_out_v1",
            field_names!(ime_session_out_v1 {
                abi_version,
                count,
                cmds,
                arena,
            }),
        ),
        (
            "ime_compose_plan_v1",
            field_names!(ime_compose_plan_v1 {
                abi_version,
                delete_before,
                cursor_left,
                has_text,
                end,
                eaten,
                reset_engine,
                text_len,
                text,
            }),
        ),
        (
            "ime_imk_input_v1",
            field_names!(ime_imk_input_v1 {
                abi_version,
                action,
                strategy,
                state,
                delete_count,
                insert,
                insert_len,
                preedit,
                preedit_len,
                marked,
                marked_len,
            }),
        ),
        (
            "ime_imk_op_v1",
            field_names!(ime_imk_op_v1 {
                kind,
                arg,
                text_off,
                text_len,
            }),
        ),
        (
            "ime_imk_plan_v1",
            field_names!(ime_imk_plan_v1 {
                abi_version,
                count,
                ops,
                arena,
            }),
        ),
        (
            "ime_emoji_item_v1",
            field_names!(ime_emoji_item_v1 { glyph, shortcode }),
        ),
        (
            "ime_emoji_view_v1",
            field_names!(ime_emoji_view_v1 {
                abi_version,
                open,
                category,
                selected,
                first_visible,
                total,
                count,
                query_len,
                query,
                items,
            }),
        ),
        (
            "ime_document_policy_v1",
            field_names!(ime_document_policy_v1 {
                abi_version,
                flags,
                max_chars,
            }),
        ),
        (
            "ime_document_edit_v1",
            field_names!(ime_document_edit_v1 {
                abi_version,
                kind,
                confidence,
                auto_fixable,
                has_replacement,
                byte_start,
                byte_end,
                char_start,
                char_end,
                utf16_start,
                utf16_end,
                orig_len,
                repl_len,
                msg_len,
            }),
        ),
    ]
}

/// Bỏ **toàn bộ** comment C khỏi mã: `/* ... */` (nhiều dòng) và `// ...`.
///
/// Phải strip cả khối nhiều dòng *trước khi* tách dòng: nếu strip theo dòng, dòng tiếp theo
/// của một khối comment (` * ime_key_v1 (20)…`) sẽ bị đọc như một field của struct.
fn strip_all_comments(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let mut in_block = false;
    while i < b.len() {
        if in_block {
            if b[i] == '*' && b.get(i + 1) == Some(&'/') {
                in_block = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if b[i] == '/' && b.get(i + 1) == Some(&'*') {
            in_block = true;
            i += 2;
            continue;
        }
        if b[i] == '/' && b.get(i + 1) == Some(&'/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// `#define NAME VALUE` trong header → map tên → giá trị số (bỏ hậu tố `u`/`UL`, chấp nhận hex).
fn parse_defines(src: &str) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    let code = strip_all_comments(src);
    for line in code.lines() {
        let Some(rest) = line.trim().strip_prefix("#define") else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let (Some(name), Some(value)) = (parts.next(), parts.next()) else {
            continue; // `#define` không có giá trị (vd guard header) → bỏ qua
        };
        if let Some(v) = parse_c_int(value) {
            out.insert(name.to_string(), v);
        }
    }
    out
}

fn parse_c_int(raw: &str) -> Option<i64> {
    let t = raw.trim().trim_end_matches(['u', 'U', 'l', 'L']).trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return i64::from_str_radix(hex, 16).ok();
    }
    t.parse::<i64>().ok()
}

/// Tên trường trong `typedef struct ime_key { ... } ime_key_v1;`.
///
/// Header dùng **tên khác** cho struct tag và typedef (`typedef struct ime_key {…} ime_key_v1;`)
/// → tìm theo `} <typedef>;` rồi lùi về `typedef struct` phía trên (không giả định tên trùng).
fn parse_struct_fields(src: &str, typedef: &str) -> Option<Vec<String>> {
    let code = strip_all_comments(src);
    let close = code.find(&format!("}} {typedef};"))?;
    let head = code[..close].rfind("typedef struct")?;
    let body_start = code[head..close].find('{')? + head + 1;
    let mut out = Vec::new();
    for entry in code[body_start..close].split(';') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let field = if let Some(open) = entry.find("(*") {
            let after = &entry[open + 2..];
            let close = after.find(')').unwrap_or(after.len());
            after[..close].trim().trim_start_matches('*')
        } else {
            let Some(field) = entry.split_whitespace().last() else {
                continue;
            };
            let field = field.trim().trim_start_matches('*');
            field.split('[').next().unwrap_or(field).trim()
        };
        if !field.is_empty() {
            out.push(field.to_string());
        }
    }
    Some(out)
}

/// Tên hàm trong khối `/* ---- API ---- */` của header, **giữ đúng thứ tự khai báo**.
///
/// Chỉ quét từ dòng `/* ---- API ---- */` trở đi (không quét struct/hằng phía
/// trên — tên type `ime_key_v1` trong `typedef` không phải hàm). Mỗi prototype
/// C có dạng `<kiểu trả về> ime_tên(<tham số>);` — có thể xuống dòng giữa chừng
/// (`ime_suggest`, `ime_appdb_verify`, `ime_strategy_resolve` đều xuống dòng),
/// nên gom theo dấu `;`: tên hàm = token `ime_*` đầu tiên trong mỗi chunk.
/// Bỏ qua từ khoá `typedef`/`struct` và tên type trong comment đã strip.
/// Dòng `extern "C" {` chứa `C` viết hoa — không nhầm vì chỉ nhận token bắt đầu
/// bằng `ime_` thường.
fn parse_header_exports(src: &str) -> Vec<String> {
    let code = strip_all_comments(src);
    let marker = "/* ---- API ---- */";
    let from = code.find(marker).map(|i| i + marker.len()).unwrap_or(0);
    let api = &code[from..];
    let mut out = Vec::new();
    for chunk in api.split(';') {
        // Mỗi prototype kết thúc bằng `;` (kể cả prototype xuống nhiều dòng).
        // Tên hàm = token `ime_*` đi kèm `(` mở ngay sau (bỏ tên type như
        // `ime_instance`, `ime_key_v1` trong tham số). Chunk comment lẻ
        // (`/* luôn IME_ABI_VERSION */`) đã strip → không nhiễu.
        if let Some(name) = first_call_name(chunk) {
            out.push(name);
        }
    }
    out
}

/// Tên hàm đầu tiên dạng `ime_xxx (` trong chunk (bỏ `ime_instance`, `ime_key_v1`
/// là tên type — chúng không đi kèm `(` mở ngay sau).
fn first_call_name(chunk: &str) -> Option<String> {
    let bytes = chunk.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if chunk[i..].starts_with("ime_") {
            let mut j = i + 4;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let name = &chunk[i..j];
            // Tên type (`ime_instance`, `ime_key_v1`, `ime_context_v1`,
            // `ime_result_v1`, `ime_suggest_v1`) không bao giờ đi kèm `(` ngay
            // sau trong prototype — tên hàm thì có.
            let mut k = j;
            while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < bytes.len() && bytes[k] == b'(' && !is_type_name(name) {
                return Some(name.to_string());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    None
}

fn is_type_name(name: &str) -> bool {
    matches!(
        name,
        "ime_instance"
            | "ime_key_v1"
            | "ime_context_v1"
            | "ime_result_v1"
            | "ime_suggest_v1"
            | "ime_assist_issue_v1"
            | "ime_assist_result_v1"
            | "ime_os_spell_v1"
            | "ime_session"
            | "ime_session_config_v1"
            | "ime_session_event_v1"
            | "ime_session_out_v1"
            | "ime_compose_plan_v1"
            | "ime_imk_input_v1"
            | "ime_imk_plan_v1"
            | "ime_emoji_picker"
            | "ime_emoji_item_v1"
            | "ime_emoji_view_v1"
            | "ime_document_report"
            | "ime_document_policy_v1"
            | "ime_document_edit_v1"
    )
}

/// Một phát hiện sai lệch.
struct Mismatch {
    what: String,
    header: String,
    rust: String,
}

/// Chạy toàn bộ check. `Ok(report)` = khớp hết; `Err` = danh sách sai lệch (đã format).
pub fn run(header_path: &str, as_json: bool) -> Result<String, Vec<String>> {
    let src = std::fs::read_to_string(header_path)
        .map_err(|e| vec![format!("không đọc được header `{header_path}`: {e}")])?;

    let mut bad: Vec<Mismatch> = Vec::new();

    // 1) kích thước struct (P0-2 §6)
    let key_size = size_of::<ime_key_v1>();
    let result_size = size_of::<ime_result_v1>();
    if key_size != 20 {
        bad.push(Mismatch {
            what: "sizeof(ime_key_v1)".into(),
            header: "20".into(),
            rust: key_size.to_string(),
        });
    }
    if result_size != 532 {
        bad.push(Mismatch {
            what: "sizeof(ime_result_v1)".into(),
            header: "532".into(),
            rust: result_size.to_string(),
        });
    }

    // 1b) SF-1b: kích thước/offset 4 struct session trên MỌI target (P0-6 §4): 64-bit
    // (x86_64/aarch64 — Windows/Linux/macOS); i686 MSVC (TIP x86: u64 canh 8); i386 SysV (u64
    // canh 4 trong struct). Bộ (config, event, now_ms, text, arg) — header C dùng cùng quy tắc.
    #[cfg(target_pointer_width = "64")]
    let sl: (usize, usize, usize, usize, usize) = (24, 56, 24, 32, 48);
    #[cfg(all(target_pointer_width = "32", target_env = "msvc"))]
    let sl: (usize, usize, usize, usize, usize) = (16, 48, 24, 32, 40);
    #[cfg(all(target_pointer_width = "32", not(target_env = "msvc")))]
    let sl: (usize, usize, usize, usize, usize) = (16, 40, 20, 28, 36);
    for (what, got, want) in [
        (
            "sizeof(ime_session_config_v1)",
            size_of::<ime_session_config_v1>(),
            sl.0,
        ),
        (
            "sizeof(ime_session_event_v1)",
            size_of::<ime_session_event_v1>(),
            sl.1,
        ),
        (
            "sizeof(ime_session_cmd_v1)",
            size_of::<ime_session_cmd_v1>(),
            20,
        ),
        (
            "sizeof(ime_session_out_v1)",
            size_of::<ime_session_out_v1>(),
            8 + 16 * 20 + 2048,
        ),
        (
            "sizeof(ime_compose_plan_v1)",
            size_of::<ime_compose_plan_v1>(),
            8 * 4 + IME_COMPOSE_MAX * 4,
        ),
        ("sizeof(ime_imk_op_v1)", size_of::<ime_imk_op_v1>(), 16),
        (
            "sizeof(ime_imk_plan_v1)",
            size_of::<ime_imk_plan_v1>(),
            8 + IME_IMK_MAX_OPS * 16 + IME_IMK_ARENA,
        ),
        (
            "offsetof(ime_session_event_v1, now_ms)",
            offset_of!(ime_session_event_v1, now_ms),
            sl.2,
        ),
        (
            "offsetof(ime_session_event_v1, text)",
            offset_of!(ime_session_event_v1, text),
            sl.3,
        ),
        (
            "offsetof(ime_session_event_v1, arg)",
            offset_of!(ime_session_event_v1, arg),
            sl.4,
        ),
        (
            "offsetof(ime_session_out_v1, arena)",
            offset_of!(ime_session_out_v1, arena),
            8 + 16 * 20,
        ),
    ] {
        if got != want {
            bad.push(Mismatch {
                what: what.into(),
                header: want.to_string(),
                rust: got.to_string(),
            });
        }
    }

    // 1c) SF-7: bộ chọn Emoji — chỉ u8/u32 nên MỌI target cùng kích thước/offset.
    for (what, got, want) in [
        (
            "sizeof(ime_emoji_item_v1)",
            size_of::<ime_emoji_item_v1>(),
            64usize,
        ),
        (
            "sizeof(ime_emoji_view_v1)",
            size_of::<ime_emoji_view_v1>(),
            32 + 132 + IME_EPK_VIEW_MAX * 64, // EMOJI-6e: VIEW_MAX = 70 (BROWSER 10×7)
        ),
        (
            "offsetof(ime_emoji_view_v1, query)",
            offset_of!(ime_emoji_view_v1, query),
            32,
        ),
        (
            "offsetof(ime_emoji_view_v1, items)",
            offset_of!(ime_emoji_view_v1, items),
            32 + 132,
        ),
    ] {
        if got != want {
            bad.push(Mismatch {
                what: what.into(),
                header: want.to_string(),
                rust: got.to_string(),
            });
        }
    }

    // 2) hằng: header ↔ Rust (mọi hằng ABI phải khớp giá trị)
    let defines = parse_defines(&src);
    for (name, rust_value) in abi_constants() {
        match defines.get(name) {
            Some(h) if *h == rust_value => {}
            Some(h) => bad.push(Mismatch {
                what: format!("#define {name}"),
                header: h.to_string(),
                rust: rust_value.to_string(),
            }),
            None => bad.push(Mismatch {
                what: format!("#define {name}"),
                header: "(thiếu)".into(),
                rust: rust_value.to_string(),
            }),
        }
    }
    // Hằng `IME_*` có trong header mà Rust chưa biết → vừa thêm, cần khai báo vào bảng.
    let known: Vec<&str> = abi_constants().iter().map(|(n, _)| *n).collect();
    for (name, value) in &defines {
        if name.starts_with("IME_") && !known.contains(&name.as_str()) {
            bad.push(Mismatch {
                what: format!("#define {name}"),
                header: value.to_string(),
                rust: "(chưa khai báo trong verify)".into(),
            });
        }
    }

    // 3) trường struct: thứ tự + tên phải khớp
    for (typedef, rust_fields) in abi_structs() {
        match parse_struct_fields(&src, typedef) {
            Some(header_fields) if header_fields == rust_fields => {}
            Some(header_fields) => bad.push(Mismatch {
                what: format!("trường của {typedef}"),
                header: header_fields.join(","),
                rust: rust_fields.join(","),
            }),
            None => bad.push(Mismatch {
                what: format!("typedef struct {typedef}"),
                header: "(không tìm thấy)".into(),
                rust: format!("{} trường", rust_fields.len()),
            }),
        }
    }

    // 4) hàm export: danh sách + thứ tự prototype trong header phải khớp
    //    thứ tự khai báo `#[no_mangle]` trong Rust (P0-2 §1/§6).
    let rust_exports: Vec<String> = abi_exports().iter().map(|s| s.to_string()).collect();
    let header_exports = parse_header_exports(&src);
    if header_exports != rust_exports {
        bad.push(Mismatch {
            what: "thứ tự hàm export".into(),
            header: if header_exports.is_empty() {
                "(không tìm thấy khối API)".into()
            } else {
                header_exports.join(",")
            },
            rust: rust_exports.join(","),
        });
    }

    if !bad.is_empty() {
        return Err(bad
            .iter()
            .map(|m| format!("  {} · header={} · rust={}", m.what, m.header, m.rust))
            .collect());
    }
    Ok(report(
        header_path,
        key_size,
        result_size,
        defines.len(),
        header_exports.len(),
        as_json,
    ))
}

fn report(
    header_path: &str,
    key_size: usize,
    result_size: usize,
    defines: usize,
    exports: usize,
    json: bool,
) -> String {
    let mut text = String::new();
    if json {
        let _ = write!(
            text,
            "{{\"ok\":true,\"abi\":{},\"key\":{key_size},\"result\":{result_size},\"defines\":{defines},\"exports\":{exports},\"structs\":{{",
            IME_ABI_VERSION
        );
        for (i, (name, fields)) in abi_structs().iter().enumerate() {
            if i > 0 {
                text.push(',');
            }
            let _ = write!(text, "\"{name}\":{}", fields.len());
        }
        text.push_str("}}");
        return text;
    }
    let _ = writeln!(text, "ABI v{} — header khớp code Rust", IME_ABI_VERSION);
    let _ = writeln!(
        text,
        "  header  : {header_path} ({defines} hằng `IME_*` + {exports} hàm export đã kiểm)"
    );
    let _ = writeln!(
        text,
        "  sizeof  : ime_key_v1={key_size} · ime_result_v1={result_size} (kỳ vọng 20/532)"
    );
    let _ = writeln!(
        text,
        "  offsets : result.insert={} result.preedit={} key.ch={} key.mods={}",
        offset_of!(ime_result_v1, insert),
        offset_of!(ime_result_v1, preedit),
        offset_of!(ime_key_v1, ch),
        offset_of!(ime_key_v1, mods),
    );
    for (name, fields) in abi_structs() {
        let _ = writeln!(
            text,
            "  struct  : {name} — {} trường, thứ tự khớp",
            fields.len()
        );
    }
    let _ = writeln!(
        text,
        "  exports : {} hàm, thứ tự khớp ({}…{})",
        exports,
        abi_exports().first().unwrap_or(&"?"),
        abi_exports().last().unwrap_or(&"?"),
    );
    text.trim_end().to_string()
}

/// Header mặc định — tìm cạnh binary (`../include/...`) rồi tới gốc repo.
pub fn default_header() -> String {
    const REL: &str = "ffi/include/textvn_ffi.h";
    let mut dir = std::env::current_dir().unwrap_or_default();
    loop {
        let cand = dir.join(REL);
        if cand.is_file() {
            return cand.display().to_string();
        }
        if !dir.pop() {
            break;
        }
    }
    // Không tìm thấy → trả đường dẫn tương đối; `run` sẽ báo lỗi đọc file kèm đường dẫn.
    REL.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = r#"
#define IME_ABI_VERSION      1u
#define IME_MAX_TEXT         64
#define IME_FLAG_ERROR      0x4u   /* lỗi engine */
#define TEXTVN_FFI_H              /* guard: không có giá trị → bỏ qua */
#define IME_FLAG_WEIRD 0x10u
typedef struct ime_key {
  uint32_t abi_version;
  uint32_t ch;
  /* khối comment nhiều dòng
   * ime_key_v1 (20) — dòng này KHÔNG phải field
   */
  uint8_t  key_down;
  uint16_t _reserved;
} ime_key_v1;
typedef struct ime_result {
  uint32_t action;
  uint32_t insert[IME_MAX_TEXT]; /* UTF-32 */
  const char *app_id;
} ime_result_v1;
"#;

    #[test]
    fn define_boc_comment_va_bo_guard() {
        let d = parse_defines(HEADER);
        assert_eq!(d.get("IME_ABI_VERSION"), Some(&1));
        assert_eq!(d.get("IME_MAX_TEXT"), Some(&64));
        assert_eq!(
            d.get("IME_FLAG_ERROR"),
            Some(&4),
            "hằng trong comment phải lấy đúng"
        );
        assert!(
            !d.contains_key("TEXTVN_FFI_H"),
            "#define không có giá trị phải bỏ qua"
        );
    }

    #[test]
    fn truong_struct_bo_comment_nhieu_dong_con_tro_va_mang() {
        let f = parse_struct_fields(HEADER, "ime_key_v1").expect("phải tìm thấy struct");
        assert_eq!(f, vec!["abi_version", "ch", "key_down", "_reserved"]);
        let r = parse_struct_fields(HEADER, "ime_result_v1").expect("phải tìm thấy struct");
        assert_eq!(
            r,
            vec!["action", "insert", "app_id"],
            "mảng + con trỏ phải lấy tên"
        );
    }

    #[test]
    fn struct_khong_ton_tai_tra_none() {
        assert!(parse_struct_fields(HEADER, "ime_suggest_v1").is_none());
    }

    #[test]
    fn verify_header_that_bat_doi_chieu_hang_moi() {
        // Header thật trong repo phải khớp (gate CI chạy lệnh này qua `textvn verify`).
        let path = default_header();
        assert!(
            std::path::Path::new(&path).is_file(),
            "không tìm thấy header: {path}"
        );
        if let Err(list) = run(&path, false) {
            panic!("header lệch với code Rust:\n{}", list.join("\n"));
        }
    }

    #[test]
    fn verify_bat_hang_la_khong_khai_bao() {
        // `IME_FLAG_WEIRD` trong HEADER là hằng lạ → phải bị báo, không bỏ qua im lặng.
        let mut list = Vec::new();
        let known: Vec<&str> = abi_constants().iter().map(|(n, _)| *n).collect();
        for name in parse_defines(HEADER).keys() {
            if name.starts_with("IME_") && !known.contains(&name.as_str()) {
                list.push(name.clone());
            }
        }
        assert_eq!(list, vec!["IME_FLAG_WEIRD".to_string()]);
    }

    /// Header mẫu cho parser export: prototype xuống dòng, comment xen giữa,
    /// tên type `ime_*` trong tham số (không phải hàm), khối API ở cuối.
    const HEADER_API: &str = r#"
typedef struct ime_key {
  uint32_t abi_version;
} ime_key_v1;
/* ---- API ---- */
uint32_t     ime_abi_version(void);                     /* luôn IME_ABI_VERSION của lib */
int32_t      ime_instance_new(const uint8_t *config_utf8, size_t len, ime_instance **out);
void         ime_instance_free(ime_instance *inst);
int32_t      ime_key(ime_instance *inst, const ime_key_v1 *k, ime_result_v1 *out);
int32_t      ime_suggest(ime_instance *inst, const uint32_t *word, uint32_t word_len,
                         ime_suggest_v1 *out);          /* xuống dòng giữa prototype */
const char  *ime_last_error(const ime_instance *inst);
"#;

    #[test]
    fn export_giu_thu_tu_bo_type_va_chiu_xuong_dong() {
        assert_eq!(
            parse_header_exports(HEADER_API),
            vec![
                "ime_abi_version",
                "ime_instance_new",
                "ime_instance_free",
                "ime_key",
                "ime_suggest",
                "ime_last_error",
            ]
        );
    }

    #[test]
    fn export_dao_thu_tu_bi_phat_hien() {
        // Đảo 2 hàm trong header mẫu → danh sách khác `abi_exports()`-thu-nhỏ.
        let swapped = HEADER_API
            .replace("ime_key(", "ime_tmp(")
            .replace("ime_suggest(ime_instance", "ime_key(ime_instance");
        let swapped = swapped.replace("ime_tmp(", "ime_suggest(");
        let got = parse_header_exports(&swapped);
        let want = parse_header_exports(HEADER_API);
        assert_ne!(got, want, "đảo thứ tự phải đổi danh sách parse được");
        assert_eq!(got[3], "ime_suggest");
        assert_eq!(got[4], "ime_key");
    }

    #[test]
    fn export_thieu_ham_bi_phat_hien() {
        // Xoá 1 prototype → danh sách ngắn hơn, `run()` thật sẽ báo mismatch.
        let cut: Vec<&str> = HEADER_API
            .lines()
            .filter(|l| !l.contains("ime_instance_free"))
            .collect();
        let got = parse_header_exports(&cut.join("\n"));
        assert!(
            !got.iter().any(|i| i == "ime_instance_free"),
            "xoá prototype phải mất tên trong danh sách"
        );
        assert_eq!(got.len(), parse_header_exports(HEADER_API).len() - 1);
    }

    #[test]
    fn export_rust_dung_thu_tu_header_that() {
        // `abi_exports()` (thứ tự chuẩn) phải khớp header thật trong repo —
        // chính là điều `run()` kiểm ở tầng 4. Test này chốt thứ tự chuẩn vào
        // code: ai đảo thứ tự `#[no_mangle]` trong `ffi/src/lib.rs` mà quên
        // sửa `abi_exports()` → `verify` đỏ trước cả khi chạy `verify`.
        let path = default_header();
        let src = std::fs::read_to_string(&path).expect("phải đọc được header thật");
        assert_eq!(
            parse_header_exports(&src),
            abi_exports(),
            "thứ tự hàm trong header thật phải khớp abi_exports()"
        );
        // Và thứ tự khai báo `#[no_mangle]` trong `ffi/src/lib.rs` thật cũng
        // phải khớp — đọc source Rust, quét `pub extern "C" fn ime_*` theo thứ
        // tự xuất hiện (không hardcode lại danh sách ở chỗ khác).
        let root = std::path::Path::new(&path)
            .parent()
            .and_then(|p| p.parent())
            .expect("header phải nằm trong ffi/include/")
            .join("src/lib.rs");
        let rust = std::fs::read_to_string(&root).expect("phải đọc được ffi/src/lib.rs");
        assert_eq!(
            parse_rust_exports(&rust),
            abi_exports(),
            "thứ tự #[no_mangle] trong ffi/src/lib.rs phải khớp abi_exports()"
        );
    }
}

/// Tên hàm `ime_*` sau mỗi `pub extern "C" fn` trong source Rust, giữ thứ tự.
///
/// Parser tối giản (không cần `syn` — 0 dependency): tìm chuỗi
/// `pub extern "C" fn ime_`, đọc tên tới ký tự không phải `[A-Za-z0-9_]`.
/// Chỉ dùng trong test (đọc `ffi/src/lib.rs` thật để đối chiếu) — `run()` kiểm
/// header ↔ `abi_exports()`, còn test này kiểm `abi_exports()` ↔ source Rust.
#[cfg(test)]
fn parse_rust_exports(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut search_from = 0;
    let needle = "pub extern \"C\" fn ime_";
    while let Some(rel) = src[search_from..].find(needle) {
        let name_start = search_from + rel + "pub extern \"C\" fn ".len();
        let mut name_end = name_start;
        while name_end < src.len()
            && (src.as_bytes()[name_end].is_ascii_alphanumeric()
                || src.as_bytes()[name_end] == b'_')
        {
            name_end += 1;
        }
        let name = &src[name_start..name_end];
        // Chấp nhận mọi `pub extern "C" fn ime_*` — trong crate này tất cả đều
        // là export `#[no_mangle]` (không có helper `pub extern` nội bộ).
        out.push(name.to_string());
        search_from = name_end;
    }
    out
}

#[cfg(test)]
mod rust_export_tests {
    use super::parse_rust_exports;

    const RUST_SRC: &str = r#"
#[no_mangle]
pub extern "C" fn ime_abi_version() -> u32 {
    IME_ABI_VERSION
}
/// comment xen giữa
#[no_mangle]
pub extern "C" fn ime_key(
    inst: *mut ime_instance,
) -> i32 {
    IME_OK
}
"#;

    #[test]
    fn rust_parser_giu_thu_tu_va_bo_comment() {
        assert_eq!(
            parse_rust_exports(RUST_SRC),
            vec!["ime_abi_version", "ime_key"]
        );
    }

    #[test]
    fn rust_parser_dao_thu_tu_bi_phat_hien() {
        // Đảo 2 hàm trong source mẫu → danh sách parse khác thứ tự chuẩn.
        let swapped = RUST_SRC
            .replace("ime_abi_version(", "ime_tmp(")
            .replace("ime_key(", "ime_abi_version(")
            .replace("ime_tmp(", "ime_key(");
        let got = parse_rust_exports(&swapped);
        assert_eq!(got, vec!["ime_key", "ime_abi_version"]);
        assert_ne!(got, vec!["ime_abi_version", "ime_key"]);
    }
}
