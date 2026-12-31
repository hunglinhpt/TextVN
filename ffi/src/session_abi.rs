// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-1b — C ABI `ime_session_*` cho `textvn-session` (P0-6 §4). Thêm vào CÙNG `libtextvn_ffi`
//! (không thư viện thứ hai). Không callback, không cấp phát chéo: adapter cấp
//! [`ime_session_out_v1`] (stack), session ghi vào. Mọi struct có `abi_version`; kích thước/offset
//! kiểm bởi `textvn-cli verify` trên mọi target.
//!
//! Ánh xạ sự kiện → [`SessionEvent`] (trường dùng / bỏ qua):
//!
//! | `kind` | trường |
//! |---|---|
//! | `IME_SEV_KEYDOWN` | `vk`, `ch`, `mods`, `now_ms` |
//! | `IME_SEV_KEYUP` | `vk`, `mods`, `now_ms` |
//! | `IME_SEV_FOCUS_IN` | `text` = app_id, `arg` = field_role, `mods` bit `IME_SFOCUS_SECURE`/`IME_SFOCUS_TERMINAL`, `ch` = caps ngữ cảnh engine (`IME_CAP_*`, session có engine) |
//! | `IME_SEV_FOCUS_OUT` / `IME_SEV_CARET_MOVED` | — |
//! | `IME_SEV_SURROUNDING` | `text` = chữ trước caret |
//! | `IME_SEV_RESET` | `arg` = `IME_SRESET_*`, `now_ms` |
//! | `IME_SEV_TIMER` | `arg` = timer id, `now_ms` |
//! | `IME_SEV_IPC` | `text` = JSON một message IPC v1 (thân frame `textvn-ipc`, không prefix độ dài) |
//! | `IME_SEV_ASSIST_ACTION` | `arg` = `IME_SASSIST_*`, `ch` = chỉ số gợi ý (Select) |
//!
//! Lệnh ra: `kind` = `IME_SCMD_*`; `arg0`/`arg1` = cursor·chars·timer id·ms·vi_on; chữ (preedit,
//! commit, ghost, JSON IPC, mục trợ lý `text\treplace` cách nhau `\n`) nằm ở `arena[text_off..+len]`.
//! Tràn `IME_SESSION_MAX_CMDS` hoặc `IME_SESSION_ARENA` (LOOP-5e, CHỐT HY-LOOP5D-SNAPSHOT → B): bỏ dần lệnh KHÔNG
//! thiết yếu (Ipc → AssistShow → Ghost) rồi trả `IME_OK`; chỉ khi lệnh thiết yếu cũng không vừa (hoặc panic) ⇒
//! `IME_ERR_BUFFER`/`IME_ERR_INTERNAL`, `out.count = 0`, session được reset (`Reset App`) — adapter coi như
//! `ForwardKey`. Không còn ảnh chụp `Session::clone()` mỗi sự kiện (≈ 47 cấp phát/phím + chép engine).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::slice;

use textvn_session::{
    AssistAction, Caps, Commands, ResetKind, Session, SessionCommand, SessionEvent, TimerId,
};

use textvn_session::compose::ComposePolicy;

use crate::{IME_ERR_ABI, IME_ERR_CONFIG, IME_ERR_INTERNAL, IME_ERR_INVALID_ARG, IME_OK};

pub const IME_SESSION_ABI_VERSION: u32 = 1;
pub const IME_SESSION_MAX_CMDS: usize = 16;
pub const IME_SESSION_ARENA: usize = 2048;
/// Kết quả không vừa `ime_session_out_v1` (P0-6 §4) — session giữ nguyên trạng thái.
pub const IME_ERR_BUFFER: i32 = -5;

// Caps (bit) — khớp `textvn_session::Caps`.
pub const IME_SCAP_PREEDIT: u32 = 0x01;
pub const IME_SCAP_SURROUNDING_TEXT: u32 = 0x02;
pub const IME_SCAP_DELETE_SURROUNDING: u32 = 0x04;
pub const IME_SCAP_INLINE_GHOST: u32 = 0x08;
pub const IME_SCAP_KEY_UP_EVENTS: u32 = 0x10;
pub const IME_SCAP_FORWARD_KEY: u32 = 0x20;
/// SF-SO: session TỰ sở hữu engine (đọc `config_json`), `KEYDOWN`/`KEYUP` phát lệnh compose đầy đủ.
pub const IME_SCAP_ENGINE: u32 = 0x40;
/// SF-SO: chính sách compose IBus/Fcitx5 (`ComposePolicy::LINUX`); không bật = TSF.
pub const IME_SCAP_POLICY_LINUX: u32 = 0x80;
/// SF-SO pha 2d: session macOS (IMK) — engine + chế độ IMK (`plan_imk`, `RetractPreedit`). Chiến lược
/// xuất đặt bằng `IME_SEV_OUTPUT_STRATEGY` sau `FOCUS_IN`.
pub const IME_SCAP_POLICY_IMK: u32 = 0x100;
/// SF-22: session giữ mô hình chữ trước caret (adapter có surrounding bất đồng bộ — IBus/Fcitx5/Wayland):
/// `IME_SEV_SURROUNDING` = nền client báo; session tự cộng/trừ phần chốt/xoá và phím đã forward.
pub const IME_SCAP_DOC_MODEL: u32 = 0x200;
/// SF-SO: bit `mods` của `KEYDOWN`/`KEYUP` — phím do phần mềm bơm vào (không biến đổi, không chặn).
pub const IME_SMOD_INJECTED: u32 = textvn_session::pipeline::MOD_INJECTED;

// Sự kiện.
pub const IME_SEV_KEYDOWN: u32 = 1;
pub const IME_SEV_KEYUP: u32 = 2;
pub const IME_SEV_FOCUS_IN: u32 = 3;
pub const IME_SEV_FOCUS_OUT: u32 = 4;
pub const IME_SEV_CARET_MOVED: u32 = 5;
pub const IME_SEV_SURROUNDING: u32 = 6;
pub const IME_SEV_RESET: u32 = 7;
pub const IME_SEV_TIMER: u32 = 8;
pub const IME_SEV_IPC: u32 = 9;
pub const IME_SEV_ASSIST_ACTION: u32 = 10;
pub const IME_SEV_EMOJI_ACCEPT: u32 = 12;
/// E227: `text` = chữ trước con trỏ, `arg` ≠ 0 = sau con trỏ còn chữ.
pub const IME_SEV_CONTEXT_CHECK: u32 = 13;
/// SF-SO pha 2d (IMK): `arg` = hint chiến lược (`i32` bit pattern, −1 = không rõ), `mods` bit 0 =
/// `config.non_preedit`.
pub const IME_SEV_OUTPUT_STRATEGY: u32 = 11;

pub const IME_SFOCUS_SECURE: u32 = 0x1;
pub const IME_SFOCUS_TERMINAL: u32 = 0x2;
pub const IME_SRESET_TOOLKIT: u32 = 0;
pub const IME_SRESET_FOCUS: u32 = 1;
pub const IME_SRESET_APP: u32 = 2;
pub const IME_SRESET_FOCUS_RETURN: u32 = 3;
pub const IME_SRESET_TOOLKIT_UNSEEN: u32 = 4;
pub const IME_SASSIST_SELECT: u32 = 0;
pub const IME_SASSIST_DISMISS: u32 = 1;
pub const IME_SASSIST_UNDO: u32 = 2;

// Lệnh.
pub const IME_SCMD_SET_PREEDIT: u32 = 1;
pub const IME_SCMD_COMMIT: u32 = 2;
pub const IME_SCMD_DELETE_BEFORE: u32 = 3;
pub const IME_SCMD_FORWARD_KEY: u32 = 4;
pub const IME_SCMD_EAT_KEY: u32 = 5;
pub const IME_SCMD_GHOST: u32 = 6;
pub const IME_SCMD_GHOST_AFTER_KEYUP: u32 = 7;
pub const IME_SCMD_ASSIST_SHOW: u32 = 8;
pub const IME_SCMD_ASSIST_HIDE: u32 = 9;
pub const IME_SCMD_TIMER_START: u32 = 10;
pub const IME_SCMD_TIMER_CANCEL: u32 = 11;
pub const IME_SCMD_IPC: u32 = 12;
pub const IME_SCMD_MODE_INDICATOR: u32 = 13;
/// SF-3 (R2-171/E78): `arg0` = 1 giữ mốc đầu dòng (`ime_reset_with_tail("\n")`) / 0 xoá sạch.
pub const IME_SCMD_ENGINE_RESET: u32 = 14;
/// SF-SO pha 2d (IMK): thu hồi preedit KHÔNG chốt (`setMarkedText("")`) — được đứng trước `COMMIT`.
pub const IME_SCMD_RETRACT_PREEDIT: u32 = 15;
/// E122: dời caret sang trái `arg0` bước sau phần chốt của cùng sự kiện (Math template).
pub const IME_SCMD_CARET_LEFT: u32 = 16;
/// EMOJI-6a (P0-11): arg0 = selected; text = các mục `glyph U+001F shortcode` cách nhau U+001E
/// (đúng định dạng `ime_session_emoji_picker_suggestions` của EMOJI-2b — một bộ mã hoá).
pub const IME_SCMD_EMOJI_INLINE_SHOW: u32 = 17;
/// EMOJI-6a: ẩn bảng gợi ý emoji inline.
pub const IME_SCMD_EMOJI_INLINE_HIDE: u32 = 18;
/// EMOJI-6f: người dùng chọn dòng "Mở bảng emoji đầy đủ" của bảng `:` ⇒ adapter mở Bảng Emoji đầy đủ của OS
/// (đi sau `DELETE_BEFORE` xoá `:query`; không có COMMIT).
pub const IME_SCMD_EMOJI_OPEN_BROWSER: u32 = 19;
/// MATH-4 (G8/G22): người dùng nhấn `Ctrl+Alt+V` (Smart Formula Paste) ⇒ adapter kiểm tra cờ bảo mật
/// clipboard OS, đọc text clipboard, gọi `ime_session_smart_paste` rồi chèn kết quả phù hợp app đích.
pub const IME_SCMD_MATH_SMART_PASTE: u32 = 20;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[allow(non_camel_case_types)]
pub struct ime_session_config_v1 {
    pub abi_version: u32,
    pub caps: u32,
    pub config_json: *const u8,
    pub config_len: usize,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[allow(non_camel_case_types)]
pub struct ime_session_event_v1 {
    pub abi_version: u32,
    pub kind: u32,
    pub vk: u32,
    pub ch: u32,
    pub mods: u32,
    pub now_ms: u64,
    pub text: *const u8,
    pub text_len: usize,
    pub arg: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub struct ime_session_cmd_v1 {
    pub kind: u32,
    pub arg0: u32,
    pub arg1: u32,
    pub text_off: u32,
    pub text_len: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
#[allow(non_camel_case_types)]
pub struct ime_session_out_v1 {
    pub abi_version: u32,
    pub count: u32,
    pub cmds: [ime_session_cmd_v1; IME_SESSION_MAX_CMDS],
    pub arena: [u8; IME_SESSION_ARENA],
}

impl ime_session_out_v1 {
    /// Bộ đệm rỗng đúng ABI (test/adapter Rust).
    pub fn new() -> Self {
        Self {
            abi_version: IME_SESSION_ABI_VERSION,
            count: 0,
            cmds: [ime_session_cmd_v1::default(); IME_SESSION_MAX_CMDS],
            arena: [0; IME_SESSION_ARENA],
        }
    }
}

impl Default for ime_session_out_v1 {
    fn default() -> Self {
        Self::new()
    }
}

/// Handle opaque cho C (`typedef struct ime_session ime_session;`).
#[allow(non_camel_case_types)]
pub struct ime_session {
    session: Session,
    /// SF-16: session macOS (`IME_SCAP_POLICY_IMK`) ⇒ `ime_session_set_context` áp cả chiến lược xuất.
    imk: bool,
    /// LOOP-5d: bộ đệm lệnh tái dùng qua các lần gọi `ime_session_event`/`poll_idle` (pool chuỗi).
    cmds_buf: Commands,
    /// LOOP-5e: số lần sự kiện phải hạ cấp (bỏ lệnh không thiết yếu vì tràn) hoặc lỗi (tràn lệnh thiết yếu / panic ⇒
    /// reset session, fail-open). Chỉ bộ đếm — G8.
    degraded: u32,
    faults: u32,
}

fn caps_from_bits(b: u32) -> Caps {
    Caps {
        preedit: b & IME_SCAP_PREEDIT != 0,
        surrounding_text: b & IME_SCAP_SURROUNDING_TEXT != 0,
        delete_surrounding: b & IME_SCAP_DELETE_SURROUNDING != 0,
        inline_ghost: b & IME_SCAP_INLINE_GHOST != 0,
        key_up_events: b & IME_SCAP_KEY_UP_EVENTS != 0,
        forward_key: b & IME_SCAP_FORWARD_KEY != 0,
    }
}

/// Chuỗi UTF-8 mượn từ con trỏ C (`NULL` + 0 = rỗng). Lỗi ⇒ `None`.
///
/// # Safety
/// `ptr` trỏ tới `len` byte đọc được (hoặc `NULL` với `len == 0`).
unsafe fn borrow_str<'a>(ptr: *const u8, len: usize) -> Option<&'a str> {
    if ptr.is_null() {
        return (len == 0).then_some("");
    }
    std::str::from_utf8(unsafe { slice::from_raw_parts(ptr, len) }).ok()
}

/// `ime_session_event_v1` → [`SessionEvent`] (None = kind/tham số lạ).
fn to_event<'a>(ev: &ime_session_event_v1, text: &'a str) -> Option<SessionEvent<'a>> {
    Some(match ev.kind {
        IME_SEV_KEYDOWN => SessionEvent::KeyDown {
            vk: ev.vk,
            ch: ev.ch,
            mods: ev.mods,
            now_ms: ev.now_ms,
        },
        IME_SEV_KEYUP => SessionEvent::KeyUp {
            vk: ev.vk,
            mods: ev.mods,
            now_ms: ev.now_ms,
        },
        IME_SEV_FOCUS_IN => SessionEvent::FocusIn {
            app_id: text,
            field_role: ev.arg,
            secure: ev.mods & IME_SFOCUS_SECURE != 0,
            terminal: ev.mods & IME_SFOCUS_TERMINAL != 0,
            now_ms: ev.now_ms,
        },
        IME_SEV_FOCUS_OUT => SessionEvent::FocusOut,
        IME_SEV_CARET_MOVED => SessionEvent::CaretMoved,
        IME_SEV_SURROUNDING => SessionEvent::Surrounding { before: text },
        IME_SEV_CONTEXT_CHECK => SessionEvent::ContextCheck {
            before: text,
            text_after: ev.arg != 0,
        },
        IME_SEV_RESET => SessionEvent::Reset {
            kind: match ev.arg {
                IME_SRESET_TOOLKIT => ResetKind::Toolkit,
                IME_SRESET_FOCUS => ResetKind::Focus,
                IME_SRESET_APP => ResetKind::App,
                IME_SRESET_FOCUS_RETURN => ResetKind::FocusReturn,
                IME_SRESET_TOOLKIT_UNSEEN => ResetKind::ToolkitUnseen,
                _ => return None,
            },
            now_ms: ev.now_ms,
        },
        IME_SEV_TIMER => SessionEvent::Timer {
            id: TimerId(ev.arg),
            now_ms: ev.now_ms,
        },
        IME_SEV_IPC => {
            // Thân frame `textvn-ipc` (JSON) — dựng lại frame có prefix để dùng ĐÚNG codec chung.
            let mut frame = Vec::with_capacity(4 + text.len());
            frame.extend_from_slice(&u32::try_from(text.len()).ok()?.to_le_bytes());
            frame.extend_from_slice(text.as_bytes());
            SessionEvent::Ipc(textvn_ipc::decode_exact_frame(&frame).ok()?)
        }
        IME_SEV_OUTPUT_STRATEGY => SessionEvent::OutputStrategy {
            hint: i64::from(ev.arg as i32),
            non_preedit: ev.mods & 1 != 0,
        },
        IME_SEV_EMOJI_ACCEPT => SessionEvent::EmojiAccept {
            idx: ev.arg,
            now_ms: ev.now_ms,
        },
        IME_SEV_ASSIST_ACTION => SessionEvent::AssistAction {
            action: match ev.arg {
                IME_SASSIST_SELECT => AssistAction::Select {
                    index: u16::try_from(ev.ch).ok()?,
                },
                IME_SASSIST_DISMISS => AssistAction::Dismiss,
                IME_SASSIST_UNDO => AssistAction::Undo,
                _ => return None,
            },
            now_ms: ev.now_ms,
        },
        _ => return None,
    })
}

/// Ghi chuỗi lệnh vào bộ đệm C. Tràn ⇒ `Err(IME_ERR_BUFFER)` và `out.count = 0`.
pub fn encode_commands(cmds: &[SessionCommand], out: &mut ime_session_out_v1) -> Result<(), i32> {
    encode_filtered(cmds, 0, out)
}

/// LOOP-5e: lệnh KHÔNG thiết yếu theo thứ tự bỏ khi tràn bộ đệm (tái tạo được: báo cáo khay, bảng gợi ý, chữ mờ).
/// Lệnh thiết yếu (Commit/SetPreedit/DeleteBefore/Eat/Forward/CaretLeft/Timer/Mode/Reset…) không bao giờ bị bỏ.
const DEGRADE_ORDER: [u32; 4] = [
    IME_SCMD_IPC,
    IME_SCMD_ASSIST_SHOW,
    IME_SCMD_EMOJI_INLINE_SHOW,
    IME_SCMD_GHOST,
];

fn cmd_kind(c: &SessionCommand) -> u32 {
    match c {
        SessionCommand::Ipc(_) => IME_SCMD_IPC,
        SessionCommand::AssistShow { .. } => IME_SCMD_ASSIST_SHOW,
        SessionCommand::EmojiInlineShow { .. } => IME_SCMD_EMOJI_INLINE_SHOW,
        SessionCommand::Ghost { .. } => IME_SCMD_GHOST,
        _ => 0,
    }
}

/// LOOP-5e (CHỐT HY-LOOP5D-SNAPSHOT → B): mã hoá, tràn ⇒ bỏ dần nhóm lệnh không thiết yếu theo [`DEGRADE_ORDER`] rồi
/// thử lại. Trả số nhóm đã bỏ (0 = đủ chỗ). `Err(IME_ERR_BUFFER)` chỉ khi CẢ lệnh thiết yếu cũng không vừa.
pub fn encode_commands_degrading(
    cmds: &[SessionCommand],
    out: &mut ime_session_out_v1,
) -> Result<u32, i32> {
    for level in 0..=DEGRADE_ORDER.len() {
        match encode_filtered(cmds, level, out) {
            Ok(()) => return Ok(level as u32),
            Err(IME_ERR_BUFFER) => {}
            Err(e) => return Err(e),
        }
    }
    Err(IME_ERR_BUFFER)
}

/// Mã hoá bỏ qua `skip` nhóm đầu của [`DEGRADE_ORDER`]. Không cấp phát với lệnh gõ phím (chữ chép thẳng vào arena).
/// E178: chỉ cập nhật `out.count` sau khi mã hoá trọn vẹn mọi lệnh (tràn giữa chừng luôn giữ `out.count == 0`).
fn encode_filtered(
    cmds: &[SessionCommand],
    skip: usize,
    out: &mut ime_session_out_v1,
) -> Result<(), i32> {
    out.count = 0;
    let dropped = &DEGRADE_ORDER[..skip.min(DEGRADE_ORDER.len())];
    let keep = |c: &&SessionCommand| !dropped.contains(&cmd_kind(c));
    if cmds.iter().filter(keep).count() > IME_SESSION_MAX_CMDS {
        return Err(IME_ERR_BUFFER);
    }
    let mut used = 0usize;
    let mut put = |out: &mut ime_session_out_v1, s: &str| -> Result<(u32, u32), i32> {
        let b = s.as_bytes();
        if used + b.len() > IME_SESSION_ARENA {
            return Err(IME_ERR_BUFFER);
        }
        out.arena[used..used + b.len()].copy_from_slice(b);
        let off = used as u32;
        used += b.len();
        Ok((off, b.len() as u32))
    };
    let mut written = 0u32;
    for (i, c) in cmds.iter().filter(keep).enumerate() {
        let mut rec = ime_session_cmd_v1::default();
        match c {
            SessionCommand::SetPreedit { text, cursor } => {
                rec.kind = IME_SCMD_SET_PREEDIT;
                rec.arg0 = u32::from(*cursor);
                (rec.text_off, rec.text_len) = put(out, text)?;
            }
            SessionCommand::Commit { text } => {
                rec.kind = IME_SCMD_COMMIT;
                (rec.text_off, rec.text_len) = put(out, text)?;
            }
            SessionCommand::DeleteBefore { chars } => {
                rec.kind = IME_SCMD_DELETE_BEFORE;
                rec.arg0 = u32::from(*chars);
            }
            SessionCommand::ForwardKey => rec.kind = IME_SCMD_FORWARD_KEY,
            SessionCommand::EatKey => rec.kind = IME_SCMD_EAT_KEY,
            SessionCommand::Ghost { text } => {
                rec.kind = IME_SCMD_GHOST;
                (rec.text_off, rec.text_len) = put(out, text)?;
            }
            SessionCommand::GhostAfterKeyUp => rec.kind = IME_SCMD_GHOST_AFTER_KEYUP,
            SessionCommand::AssistShow { items, .. } => {
                rec.kind = IME_SCMD_ASSIST_SHOW;
                rec.arg0 = items.len() as u32;
                let joined: Vec<String> = items
                    .iter()
                    .map(|it| format!("{}\t{}", it.text, it.replace))
                    .collect();
                (rec.text_off, rec.text_len) = put(out, &joined.join("\n"))?;
            }
            SessionCommand::AssistHide => rec.kind = IME_SCMD_ASSIST_HIDE,
            SessionCommand::EmojiInlineShow { items, selected } => {
                rec.kind = IME_SCMD_EMOJI_INLINE_SHOW;
                rec.arg0 = *selected as u32;
                let joined = items
                    .iter()
                    .map(|(g, sc)| format!("{g}\u{1F}{sc}"))
                    .collect::<Vec<_>>()
                    .join("\u{1E}");
                (rec.text_off, rec.text_len) = put(out, &joined)?;
            }
            SessionCommand::EmojiInlineHide => rec.kind = IME_SCMD_EMOJI_INLINE_HIDE,
            SessionCommand::EmojiOpenBrowser => rec.kind = IME_SCMD_EMOJI_OPEN_BROWSER,
            SessionCommand::MathSmartPaste => rec.kind = IME_SCMD_MATH_SMART_PASTE,
            SessionCommand::TimerStart { id, ms } => {
                rec.kind = IME_SCMD_TIMER_START;
                rec.arg0 = id.0;
                rec.arg1 = *ms;
            }
            SessionCommand::TimerCancel { id } => {
                rec.kind = IME_SCMD_TIMER_CANCEL;
                rec.arg0 = id.0;
            }
            SessionCommand::Ipc(msg) => {
                rec.kind = IME_SCMD_IPC;
                let frame = textvn_ipc::encode_frame(msg).map_err(|_| IME_ERR_BUFFER)?;
                let json = std::str::from_utf8(&frame[4..]).map_err(|_| IME_ERR_INTERNAL)?;
                (rec.text_off, rec.text_len) = put(out, json)?;
            }
            SessionCommand::ModeIndicator { vi_on } => {
                rec.kind = IME_SCMD_MODE_INDICATOR;
                rec.arg0 = u32::from(*vi_on);
            }
            SessionCommand::EngineReset { line_start } => {
                rec.kind = IME_SCMD_ENGINE_RESET;
                rec.arg0 = u32::from(*line_start);
            }
            SessionCommand::RetractPreedit => rec.kind = IME_SCMD_RETRACT_PREEDIT,
            SessionCommand::CaretLeft { n } => {
                rec.kind = IME_SCMD_CARET_LEFT;
                rec.arg0 = u32::from(*n);
            }
        }
        out.cmds[i] = rec;
        written = (i + 1) as u32;
    }
    out.count = written;
    Ok(())
}

/// LOOP-5e: kết quả của một sự kiện C ABI không còn ảnh chụp. Tràn chỉ-lệnh-không-thiết-yếu ⇒ hạ cấp (IME_OK). Tràn lệnh
/// thiết yếu hoặc panic ⇒ session đã đổi trạng thái mà app không nhận lệnh ⇒ reset (`Reset App` — bỏ từ đang soạn,
/// không đoán chữ của app) rồi trả lỗi để adapter fail-open (phím tới app).
fn finish_event(
    session: &mut Session,
    cmds_buf: &mut Commands,
    degraded: &mut u32,
    faults: &mut u32,
    res: std::thread::Result<Result<u32, i32>>,
    out: &mut ime_session_out_v1,
) -> i32 {
    cmds_buf.clear();
    let code = match res {
        Ok(Ok(0)) => return IME_OK,
        Ok(Ok(_)) => {
            *degraded = degraded.saturating_add(1);
            return IME_OK;
        }
        Ok(Err(code)) => code,
        Err(_) => IME_ERR_INTERNAL,
    };
    out.count = 0;
    *faults = faults.saturating_add(1);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        session.event_into(
            SessionEvent::Reset {
                kind: textvn_session::ResetKind::App,
                now_ms: 0,
            },
            cmds_buf,
        );
    }));
    cmds_buf.clear();
    code
}

/// Tạo session. `cfg->config_json` dành cho SF-2+ (session khung chưa đọc cấu hình).
pub(crate) fn ime_session_new_impl(
    cfg: *const ime_session_config_v1,
    out: *mut *mut ime_session,
) -> i32 {
    if cfg.is_null() || out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    unsafe { *out = std::ptr::null_mut() };
    let cfg = unsafe { &*cfg };
    if cfg.abi_version != IME_SESSION_ABI_VERSION {
        return IME_ERR_ABI;
    }
    let Some(json) = (unsafe { borrow_str(cfg.config_json, cfg.config_len) }) else {
        return IME_ERR_INVALID_ARG;
    };
    let caps = caps_from_bits(cfg.caps);
    let engine = cfg.caps & IME_SCAP_ENGINE != 0;
    let policy = if cfg.caps & IME_SCAP_POLICY_LINUX != 0 {
        ComposePolicy::LINUX
    } else {
        ComposePolicy::TSF
    };
    match catch_unwind(AssertUnwindSafe(|| {
        // Config sai ⇒ VẪN tạo session với cấu hình mặc định, trả IME_ERR_CONFIG (như
        // `ime_instance_new` — F0-015, non-fatal).
        // ENT-POLICY-1: chính sách quản trị toàn máy áp MỘT chỗ (`effective_config`).
        let fresh = || textvn_config::policy::effective_config(None).unwrap_or_default();
        let (config, status) = if json.is_empty() {
            (fresh(), IME_OK)
        } else {
            match textvn_config::policy::effective_config(Some(json)) {
                Ok(c) => (c, IME_OK),
                Err(_) => (fresh(), IME_ERR_CONFIG),
            }
        };
        // SF-11/E124: session có engine nhận engine VÀ cài đặt Trợ lý từ MỘT config (`with_config*`).
        let mut session = if engine && cfg.caps & IME_SCAP_POLICY_IMK != 0 {
            Session::with_config_imk(caps, config, textvn_session::imk::ImkStrategy::Preedit)
        } else if engine {
            Session::with_config(caps, policy, config)
        } else {
            Session::new(caps)
        };
        session.set_doc_model(cfg.caps & IME_SCAP_DOC_MODEL != 0);
        if let Some(h) = session.host_mut() {
            h.set_assist_dictionary(Some(textvn_dict::FallbackSpellChain::shared_arc()));
        }
        let imk = engine && cfg.caps & IME_SCAP_POLICY_IMK != 0;
        (
            Box::into_raw(Box::new(ime_session {
                session,
                imk,
                cmds_buf: Commands::new(),
                degraded: 0,
                faults: 0,
            })),
            status,
        )
    })) {
        Ok((p, status)) => {
            unsafe { *out = p };
            status
        }
        Err(_) => IME_ERR_INTERNAL,
    }
}

pub(crate) fn ime_session_free_impl(s: *mut ime_session) {
    if s.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(s)) }));
}

/// Một sự kiện ⇒ chuỗi lệnh trong `out`. Lỗi ⇒ `out->count = 0` (adapter coi như ForwardKey).
pub(crate) fn ime_session_event_impl(
    s: *mut ime_session,
    ev: *const ime_session_event_v1,
    out: *mut ime_session_out_v1,
) -> i32 {
    if s.is_null() || ev.is_null() || out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let (s, ev, out) = unsafe { (&mut *s, &*ev, &mut *out) };
    out.count = 0;
    if ev.abi_version != IME_SESSION_ABI_VERSION || out.abi_version != IME_SESSION_ABI_VERSION {
        return IME_ERR_ABI;
    }
    let Some(text) = (unsafe { borrow_str(ev.text, ev.text_len) }) else {
        return IME_ERR_INVALID_ARG;
    };
    let Some(event) = to_event(ev, text) else {
        return IME_ERR_INVALID_ARG;
    };
    // LOOP-5e (CHỐT HY-LOOP5D-SNAPSHOT → B, P0-6 §4 bản mới): KHÔNG còn ảnh chụp `Session::clone()` mỗi sự kiện (≈ 47
    // cấp phát/phím + chép cả engine trên Linux/macOS). Tràn ⇒ hạ cấp mềm; lỗi thật ⇒ reset + fail-open (`finish_event`).
    let ime_session {
        session,
        cmds_buf,
        degraded,
        faults,
        ..
    } = s;
    let res = catch_unwind(AssertUnwindSafe(|| {
        if ev.kind == IME_SEV_FOCUS_IN {
            // SF-SO: ngữ cảnh ô cho engine do session sở hữu — `ch` = caps ngữ cảnh (`IME_CAP_*`).
            if let Some(h) = session.host_mut() {
                h.set_field(ev.mods & IME_SFOCUS_SECURE != 0, ev.arg, ev.ch, -1, text);
            }
        }
        session.event_into(event, cmds_buf);
        encode_commands_degrading(cmds_buf.as_slice(), out)
    }));
    finish_event(session, cmds_buf, degraded, faults, res, out)
}

/// E227: trước phím `vk` có nên đọc chữ quanh con trỏ và gửi `IME_SEV_CONTEXT_CHECK` không (1/0). Lỗi ⇒ 0.
pub(crate) fn ime_session_wants_context_check_impl(
    s: *const ime_session,
    vk: u32,
    now_ms: u64,
) -> i32 {
    if s.is_null() {
        return 0;
    }
    let s = unsafe { &*s };
    catch_unwind(AssertUnwindSafe(|| {
        i32::from(s.session.wants_context_check(vk, now_ms))
    }))
    .unwrap_or(0)
}

/// SF-15c: năng lực client đo lúc chạy — bit `IME_SCAP_SURROUNDING_TEXT` / `IME_SCAP_DELETE_SURROUNDING` (bit
/// khác bỏ qua). Không xoá được ⇒ composer chốt nguyên văn + phím tới app thay vì `DeleteBefore`.
pub(crate) fn ime_session_set_client_caps_impl(s: *mut ime_session, caps: u32) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &mut *s };
    match catch_unwind(AssertUnwindSafe(|| {
        s.session.set_client_caps(
            caps & IME_SCAP_SURROUNDING_TEXT != 0,
            caps & IME_SCAP_DELETE_SURROUNDING != 0,
        );
    })) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// SF-16 / SF-15 (cutover): ngữ cảnh ô của phím sắp tới — chế độ Việt/Anh (`vi_on < 0` = giữ nguyên), ô secure,
/// vai trò, caps engine, hint engine, app id, và (session IMK) chiến lược xuất `(strategy_hint, non_preedit)`.
/// Một nguồn với bóng (`Session::set_key_context`, G22). Không đổi ⇒ không làm gì.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ime_session_set_context_impl(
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
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let Some(app) = (unsafe { borrow_str(app_id, app_id_len) }) else {
        return IME_ERR_INVALID_ARG;
    };
    let s = unsafe { &mut *s };
    let imk = s.imk;
    match catch_unwind(AssertUnwindSafe(|| {
        if vi_on >= 0 && s.session.vi_on() != (vi_on != 0) {
            s.session.set_vi_on(vi_on != 0);
        }
        s.session.set_key_context(textvn_session::KeyContext {
            secure: secure != 0,
            role,
            caps,
            hint: engine_hint,
            app_id: app.to_owned(),
            imk_strategy: imk.then_some((strategy_hint, non_preedit != 0)),
        });
    })) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// SF-16c (P4-13): bộ kiểm chính tả của OS cho Trợ lý trong session — CÙNG chuyển đổi với bóng
/// ([`crate::spell_dictionary`], G22). Session không có engine ⇒ `IME_OK` (không có Trợ lý).
pub(crate) fn ime_session_set_spell_provider_impl(
    s: *mut ime_session,
    provider: *const crate::ime_os_spell_v1,
) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let dict = match crate::spell_dictionary(provider) {
        Ok(d) => d,
        Err(rc) => return rc,
    };
    let s = unsafe { &mut *s };
    match catch_unwind(AssertUnwindSafe(|| {
        if let Some(h) = s.session.host_mut() {
            h.set_assist_dictionary(dict);
        }
    })) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// SF-18 (G19): lưu hồ sơ học của engine trong session — CÙNG thân với `ime_style_profile_persist`
/// ([`crate::persist_style_profile`], G22).
pub(crate) fn ime_session_style_persist_impl(
    s: *mut ime_session,
    path_utf8: *const u8,
    path_len: usize,
) -> i32 {
    if s.is_null() || path_utf8.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let Some(path) = (unsafe { borrow_str(path_utf8, path_len) }) else {
        return IME_ERR_INVALID_ARG;
    };
    let s = unsafe { &mut *s };
    match catch_unwind(AssertUnwindSafe(|| {
        s.session
            .host_mut()
            .is_none_or(|h| crate::persist_style_profile(h.engine_mut(), path))
    })) {
        Ok(true) => IME_OK,
        _ => IME_ERR_INTERNAL,
    }
}

/// MATH-2 (G22): lưu thay đổi cấu hình từ lệnh `IME_SCMD_IPC` (`ToggleMath`, `CycleMathMode`)
/// xuống `config.json` tại `path_utf8` (ghi nguyên tử, tôn trọng `machine_policy`) cho adapter Linux
/// không chạy khay (`IBus`/`Fcitx5`), để trạng thái bền qua khởi động lại và lan sang mọi cửa sổ khác.
/// Lệnh IPC khác (`AssistReport`…) hoặc session không có engine ⇒ `IME_OK` (không ghi).
pub(crate) fn ime_session_ipc_persist_impl(
    s: *mut ime_session,
    msg_json: *const u8,
    msg_len: usize,
    path_utf8: *const u8,
    path_len: usize,
) -> i32 {
    if s.is_null() || msg_json.is_null() || msg_len == 0 || path_utf8.is_null() || path_len == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let Some(json) = (unsafe { borrow_str(msg_json, msg_len) }) else {
        return IME_ERR_INVALID_ARG;
    };
    let Some(path) = (unsafe { borrow_str(path_utf8, path_len) }) else {
        return IME_ERR_INVALID_ARG;
    };
    let s = unsafe { &mut *s };
    match catch_unwind(AssertUnwindSafe(|| {
        let Ok(msg) = serde_json::from_str::<textvn_ipc::Message>(json) else {
            return true;
        };
        let Some(host) = s.session.host() else {
            return true;
        };
        let math = &host.engine().options().math;
        match msg {
            textvn_ipc::Message::ToggleMath => textvn_config::doc::persist_math_state(
                std::path::Path::new(path),
                Some(math.enabled),
                None,
            )
            .is_ok(),
            textvn_ipc::Message::CycleMathMode => textvn_config::doc::persist_math_state(
                std::path::Path::new(path),
                None,
                Some(math.output_mode),
            )
            .is_ok(),
            _ => true,
        }
    })) {
        Ok(true) => IME_OK,
        _ => IME_ERR_INTERNAL,
    }
}

/// SEL-5b (G19a): cộng `n` lỗi vừa áp từ kiểm tra vùng chọn vào Dream RSI của engine trong session —
/// xuất qua drain (`rsi_delta.sel_fixes`) như mọi bộ đếm. Session không có engine ⇒ `IME_OK` (không làm gì).
pub(crate) fn ime_session_note_sel_fixes_impl(s: *mut ime_session, n: u64) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &mut *s };
    match catch_unwind(AssertUnwindSafe(|| {
        if let Some(h) = s.session.host_mut() {
            h.engine_mut().note_sel_fixes(n);
        }
    })) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// EMOJI-5d: hint emoji của engine trong session (`EngineHost::emoji_ghost_hint` — rào secure/terminal/URL
/// nằm trong core). NULL / `cap == 0` ⇒ `IME_ERR_INVALID_ARG`; không có engine ⇒ 0.
pub(crate) fn ime_session_emoji_ghost_hint_impl(
    s: *const ime_session,
    out: *mut std::ffi::c_char,
    cap: usize,
) -> i32 {
    if s.is_null() || out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &*s };
    let hint = catch_unwind(AssertUnwindSafe(|| {
        s.session.host().and_then(|h| h.emoji_ghost_hint())
    }))
    .ok()
    .flatten();
    // SAFETY: đã kiểm `out` khác NULL và `cap > 0`; caller cấp `cap` byte ghi được.
    unsafe { crate::write_emoji_hint(out, cap, hint) }
}

/// EMOJI-2b: danh sách glyph emoticon đang gợi ý — ghi vào `out` các glyph cách nhau bằng
/// U+001F + NUL; trả số glyph; 0 = bảng ẩn / không có engine / không vừa `cap`.
pub(crate) fn ime_session_emoticon_suggestions_impl(
    s: *const ime_session,
    out: *mut std::ffi::c_char,
    cap: usize,
) -> i32 {
    if s.is_null() || out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &*s };
    let glyphs = catch_unwind(AssertUnwindSafe(|| {
        s.session
            .host()
            .and_then(|h| h.emoticon_suggestions().map(<[_]>::to_vec))
    }))
    .ok()
    .flatten();
    let Some(glyphs) = glyphs else { return 0 };
    let joined = glyphs.join("\u{1F}");
    // SAFETY: đã kiểm out/cap; ghi chuỗi + NUL, không cắt giữa ký tự UTF-8.
    let n = unsafe { crate::write_emoji_hint(out, cap, Some(&joined)) };
    if n > 0 {
        glyphs.len() as i32
    } else {
        0
    }
}

/// EMOJI-2b: số ký tự của emoticon trong document; 0 = không có gợi ý / không có engine.
pub(crate) fn ime_session_emoticon_suggest_len_impl(s: *const ime_session) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &*s };
    catch_unwind(AssertUnwindSafe(|| {
        i32::from(s.session.host().map_or(0, |h| h.emoticon_suggest_len()))
    }))
    .unwrap_or(0)
}

/// EMOJI-2b (CHAN-1/2 round 3): accept glyph thứ `idx` đi qua pipeline như một sự kiện session
/// (`IME_SEV_EMOJI_ACCEPT`) — kết quả ghi vào `out` đúng chuẩn `ime_session_out_v1`
/// (SetPreedit rỗng + DeleteBefore phần đã commit + Commit glyph). Trả 1 nếu có Commit/DeleteBefore,
/// 0 = không có gợi ý / idx ngoài range (không đổi state). NULL / idx < 0 ⇒ IME_ERR_INVALID_ARG.
pub(crate) fn ime_session_emoji_accept_suggestion_impl(
    s: *mut ime_session,
    idx: i32,
    out: *mut ime_session_out_v1,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        if s.is_null() || out.is_null() || idx < 0 {
            return IME_ERR_INVALID_ARG;
        }
        let ev = ime_session_event_v1 {
            abi_version: IME_SESSION_ABI_VERSION,
            kind: IME_SEV_EMOJI_ACCEPT,
            vk: 0,
            ch: 0,
            mods: 0,
            now_ms: 0,
            text: std::ptr::null(),
            text_len: 0,
            arg: idx as u32,
        };
        let rc = ime_session_event_impl(s, &ev, out);
        if rc != IME_OK {
            return rc;
        }
        let out_ref = unsafe { &*out };
        let count = (out_ref.count as usize).min(out_ref.cmds.len());
        let has_edit = out_ref.cmds[..count]
            .iter()
            .any(|c| matches!(c.kind, IME_SCMD_COMMIT | IME_SCMD_DELETE_BEFORE));
        i32::from(has_edit)
    }))
    .unwrap_or(IME_ERR_INTERNAL)
}

/// EMOJI-2b: query picker hiện tại (word sau `:`) — ghi UTF-8 + NUL, trả số byte;
/// 0 = picker đang đóng / không có engine / không vừa `cap`.
pub(crate) fn ime_session_emoji_picker_query_impl(
    s: *const ime_session,
    out: *mut std::ffi::c_char,
    cap: usize,
) -> i32 {
    if s.is_null() || out.is_null() || cap == 0 {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &*s };
    let q = catch_unwind(AssertUnwindSafe(|| {
        s.session.host().and_then(|h| h.emoji_picker_query())
    }))
    .ok()
    .flatten();
    // SAFETY: đã kiểm out/cap.
    unsafe { crate::write_emoji_hint(out, cap, q.as_deref()) }
}

/// EMOJI-2b (CHAN-3): số ký tự của query picker đã commit trong document
/// (để adapter DeleteBefore trước khi commit glyph). 0 = picker đóng / không có engine.
pub(crate) fn ime_session_emoji_picker_committed_len_impl(s: *const ime_session) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &*s };
    catch_unwind(AssertUnwindSafe(|| {
        s.session
            .host()
            .map_or(0, |h| h.emoji_picker_committed_len())
    }))
    .unwrap_or(0)
}

/// EMOJI-2b: gợi ý picker — mỗi mục `glyph U+001F shortcode`, các mục cách nhau U+001E + NUL;
/// trả số mục; 0 = picker đóng / không vừa `cap`. `limit <= 0` ⇒ 0.
pub(crate) fn ime_session_emoji_picker_suggestions_impl(
    s: *const ime_session,
    limit: i32,
    out: *mut std::ffi::c_char,
    cap: usize,
) -> i32 {
    if s.is_null() || out.is_null() || cap == 0 || limit <= 0 {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &*s };
    let items = catch_unwind(AssertUnwindSafe(|| {
        s.session
            .host()
            .map_or_else(Vec::new, |h| h.emoji_picker_suggestions(limit as usize))
    }))
    .unwrap_or_default();
    if items.is_empty() {
        return 0;
    }
    let joined = items
        .iter()
        .map(|(g, sc)| format!("{g}\u{1F}{sc}"))
        .collect::<Vec<_>>()
        .join("\u{1E}");
    // SAFETY: đã kiểm out/cap.
    let n = unsafe { crate::write_emoji_hint(out, cap, Some(&joined)) };
    if n > 0 {
        items.len() as i32
    } else {
        0
    }
}

/// LOOP-1 phần 2b: adapter nhận gọi [`ime_session_poll_idle_impl`] lúc rảnh (`on != 0`) — việc tốn kém (kiểm câu
/// lúc dừng gõ) rời đường phím. Mặc định tắt (hành vi cũ).
pub(crate) fn ime_session_set_idle_poll_impl(s: *mut ime_session, on: i32) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let s = unsafe { &mut *s };
    match catch_unwind(AssertUnwindSafe(|| s.session.set_idle_poll(on != 0))) {
        Ok(()) => IME_OK,
        Err(_) => IME_ERR_INTERNAL,
    }
}

/// LOOP-1 phần 2b: chạy việc đường chậm trong `budget_us` (chi phí khai báo), lệnh ghi vào `out` như
/// [`ime_session_event_impl`]; `pending` (có thể NULL) = còn việc chờ sau lượt này (adapter hẹn lượt kế).
pub(crate) fn ime_session_poll_idle_impl(
    s: *mut ime_session,
    budget_us: u32,
    now_ms: u64,
    out: *mut ime_session_out_v1,
    pending: *mut i32,
) -> i32 {
    if s.is_null() || out.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let (s, out) = unsafe { (&mut *s, &mut *out) };
    out.count = 0;
    if out.abi_version != IME_SESSION_ABI_VERSION {
        return IME_ERR_ABI;
    }
    // LOOP-5e: như `ime_session_event` — không ảnh chụp, tràn ⇒ hạ cấp, lỗi thật ⇒ reset + fail-open.
    let ime_session {
        session,
        cmds_buf,
        degraded,
        faults,
        ..
    } = s;
    let res = catch_unwind(AssertUnwindSafe(|| {
        session.poll_idle_into(budget_us, now_ms, cmds_buf);
        encode_commands_degrading(cmds_buf.as_slice(), out)
    }));
    let rc = finish_event(session, cmds_buf, degraded, faults, res, out);
    if !pending.is_null() {
        unsafe { *pending = i32::from(s.session.idle_pending()) };
    }
    rc
}

/// Ghi chuỗi UTF-8 + NUL vào bộ đệm caller (hoặc trả `IME_ERR_BUFFER` nếu không đủ chỗ).
unsafe fn write_utf8_cstr(src: &str, dst: *mut u8, cap: usize, out_len: *mut usize) -> i32 {
    if !out_len.is_null() {
        *out_len = 0;
    }
    if dst.is_null() || cap == 0 {
        return IME_OK;
    }
    let bytes = src.as_bytes();
    if bytes.len() + 1 > cap {
        *dst = 0;
        return IME_ERR_BUFFER;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
    *dst.add(bytes.len()) = 0;
    if !out_len.is_null() {
        *out_len = bytes.len();
    }
    IME_OK
}

/// MATH-4 (G22): chuyển đổi công thức từ clipboard theo app/mode hiện hành của session + Dream RSI.
/// Trả `IME_OK` với `*out_text_len > 0` khi chuyển được, `*out_text_len == 0` khi clipboard không
/// phải công thức / bị từ chối cứng / tắt / ô secure.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ime_session_smart_paste_impl(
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
    if s.is_null() || out_text.is_null() || text_cap == 0 || out_text_len.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    if clip_len > 0 && clip_utf8.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    unsafe {
        *out_text = 0;
        *out_text_len = 0;
        if !out_mathml.is_null() && mathml_cap > 0 {
            *out_mathml = 0;
        }
        if !out_mathml_len.is_null() {
            *out_mathml_len = 0;
        }
        if !out_html.is_null() && html_cap > 0 {
            *out_html = 0;
        }
        if !out_html_len.is_null() {
            *out_html_len = 0;
        }
    }
    if clip_len == 0 {
        return IME_OK;
    }
    let slice = unsafe { std::slice::from_raw_parts(clip_utf8, clip_len) };
    let Ok(clip_str) = std::str::from_utf8(slice) else {
        return IME_ERR_INVALID_ARG;
    };
    let s = unsafe { &mut *s };
    let res = catch_unwind(AssertUnwindSafe(|| s.session.smart_paste_convert(clip_str)));
    let Ok(converted) = res else {
        return IME_ERR_INTERNAL;
    };
    let Some(payload) = converted else {
        return IME_OK;
    };
    unsafe {
        let rc_text = write_utf8_cstr(&payload.text, out_text, text_cap, out_text_len);
        if rc_text != IME_OK {
            return rc_text;
        }
        if let Some(ref mml) = payload.mathml {
            let rc_mml = write_utf8_cstr(mml, out_mathml, mathml_cap, out_mathml_len);
            if rc_mml != IME_OK {
                return rc_mml;
            }
        }
        if let Some(ref html) = payload.html {
            let rc_html = write_utf8_cstr(html, out_html, html_cap, out_html_len);
            if rc_html != IME_OK {
                return rc_html;
            }
        }
    }
    IME_OK
}

/// Nạp lại cấu hình (SF-2+ dùng). Khung SF-1a chỉ kiểm UTF-8 hợp lệ.
pub(crate) fn ime_session_reload_config_impl(
    s: *mut ime_session,
    json: *const u8,
    len: usize,
) -> i32 {
    if s.is_null() {
        return IME_ERR_INVALID_ARG;
    }
    let Some(text) = (unsafe { borrow_str(json, len) }) else {
        return IME_ERR_INVALID_ARG;
    };
    let s = unsafe { &mut *s };
    if s.session.host().is_none() {
        return IME_OK; // session khung: chưa đọc cấu hình
    }
    // Config sai ⇒ giữ cấu hình cũ (P0-3 §1.3).
    match catch_unwind(AssertUnwindSafe(|| {
        textvn_config::policy::effective_config(Some(text)).map(|c| s.session.configure(c))
    })) {
        // SF-11/E124: engine + Trợ lý theo config mới (`Session::configure`).
        Ok(Ok(())) => IME_OK,
        Ok(Err(_)) => IME_ERR_CONFIG,
        Err(_) => IME_ERR_INTERNAL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ime_session_event, ime_session_free, ime_session_ipc_persist, ime_session_new,
        ime_session_poll_idle, ime_session_reload_config, ime_session_set_client_caps,
        ime_session_set_context, ime_session_set_idle_poll, ime_session_set_spell_provider,
        ime_session_style_persist, ime_session_wants_context_check,
    };
    use textvn_session::AssistItem;

    fn ev(kind: u32) -> ime_session_event_v1 {
        ime_session_event_v1 {
            abi_version: IME_SESSION_ABI_VERSION,
            kind,
            vk: 0x41,
            ch: 'a' as u32,
            mods: 0,
            now_ms: 1,
            text: std::ptr::null(),
            text_len: 0,
            arg: 0,
        }
    }

    /// E227 — N: chưa nhớ chữ nào, con trỏ null. P: gõ xong một từ rồi dừng tay. B: đối chiếu lệch thì quên câu,
    /// không hỏi lại nữa.
    #[test]
    fn e227_context_check_qua_c_abi() {
        assert_eq!(
            ime_session_wants_context_check(std::ptr::null(), 0x41, 9_999),
            0
        );
        let (s, rc) = engine_session(0, r#"{"config_version":1}"#);
        assert_eq!(rc, IME_OK);
        let mut out = Box::new(unsafe { std::mem::zeroed::<ime_session_out_v1>() });
        out.abi_version = IME_SESSION_ABI_VERSION;
        assert_eq!(ime_session_wants_context_check(s, 0x41, 9_999), 0);
        for (i, c) in "ok. ".chars().enumerate() {
            let mut e = ev(IME_SEV_KEYDOWN);
            e.vk = c.to_ascii_uppercase() as u32;
            e.ch = c as u32;
            e.now_ms = 1_000 + i as u64;
            assert_eq!(ime_session_event(s, &e, &mut *out), IME_OK);
        }
        assert_eq!(ime_session_wants_context_check(s, 0x41, 1_010), 0);
        assert_eq!(ime_session_wants_context_check(s, 0x41, 2_000), 1);
        let mut e = ev(IME_SEV_CONTEXT_CHECK);
        let before = "Ok. ";
        e.text = before.as_ptr();
        e.text_len = before.len();
        assert_eq!(ime_session_event(s, &e, &mut *out), IME_OK);
        assert_eq!(ime_session_wants_context_check(s, 0x41, 2_000), 1);
        e.text_len = 0;
        e.arg = 1;
        assert_eq!(ime_session_event(s, &e, &mut *out), IME_OK);
        assert_eq!(ime_session_wants_context_check(s, 0x41, 2_000), 0);
        ime_session_free(s);
    }

    fn new_session() -> *mut ime_session {
        let cfg = ime_session_config_v1 {
            abi_version: IME_SESSION_ABI_VERSION,
            caps: IME_SCAP_PREEDIT | IME_SCAP_FORWARD_KEY,
            config_json: std::ptr::null(),
            config_len: 0,
        };
        let mut s = std::ptr::null_mut();
        assert_eq!(ime_session_new(&cfg, &mut s), IME_OK);
        s
    }

    fn engine_session(caps: u32, json: &str) -> (*mut ime_session, i32) {
        let cfg = ime_session_config_v1 {
            abi_version: IME_SESSION_ABI_VERSION,
            caps: IME_SCAP_ENGINE | caps,
            config_json: json.as_ptr(),
            config_len: json.len(),
        };
        let mut s = std::ptr::null_mut();
        let rc = ime_session_new(&cfg, &mut s);
        (s, rc)
    }

    /// Gõ `text` (down + up) qua ABI; trả (commit nối lại, lệnh cuối của phím cuối).
    fn type_abi(s: *mut ime_session, text: &str) -> (String, u32) {
        let mut commits = String::new();
        let mut last = 0;
        for c in text.chars() {
            let mut e = ev(IME_SEV_KEYDOWN);
            e.vk = if c == ' ' {
                0x20
            } else {
                c.to_ascii_uppercase() as u32
            };
            e.ch = c as u32;
            for kind in [IME_SEV_KEYDOWN, IME_SEV_KEYUP] {
                e.kind = kind;
                let mut out = ime_session_out_v1::new();
                assert_eq!(ime_session_event(s, &e, &mut out), IME_OK);
                for cmd in &out.cmds[..out.count as usize] {
                    if cmd.kind == IME_SCMD_COMMIT {
                        let b = &out.arena[cmd.text_off as usize..][..cmd.text_len as usize];
                        commits.push_str(std::str::from_utf8(b).unwrap());
                    }
                    // Quyết định phím (chữ mờ đi sau — SF-10 mục 2).
                    if kind == IME_SEV_KEYDOWN
                        && (cmd.kind == IME_SCMD_EAT_KEY || cmd.kind == IME_SCMD_FORWARD_KEY)
                    {
                        last = cmd.kind;
                    }
                }
            }
        }
        (commits, last)
    }

    /// SF-16c: `ime_session_set_spell_provider` — NULL = gỡ (từ điển dựng sẵn) OK; sai `abi_version` ⇒ IME_ERR_ABI
    /// (không đổi gì); NULL handle ⇒ lỗi tham số; session vẫn gõ bình thường sau đó.
    #[test]
    fn sf16c_abi_set_spell_provider_hop_dong() {
        let (s, rc) = engine_session(
            IME_SCAP_PREEDIT,
            r#"{"config_version":1,"auto_capitalize":false}"#,
        );
        assert_eq!(rc, IME_OK);
        assert_eq!(ime_session_set_spell_provider(s, std::ptr::null()), IME_OK);
        // SAFETY: struct POD, mọi trường 0 hợp lệ (con trỏ hàm NULL) — chỉ để kiểm abi_version.
        let mut bad: crate::ime_os_spell_v1 = unsafe { std::mem::zeroed() };
        bad.abi_version = crate::IME_ABI_VERSION + 1;
        assert_eq!(ime_session_set_spell_provider(s, &bad), crate::IME_ERR_ABI);
        assert_eq!(
            ime_session_set_spell_provider(std::ptr::null_mut(), std::ptr::null()),
            IME_ERR_INVALID_ARG
        );
        let (commits, _) = type_abi(s, "vieejt ");
        assert!(commits.contains("việt"), "{commits:?}");
        ime_session_free(s);
    }

    /// SF-18 (G19): `ime_session_style_persist` — từ đã học của engine TRONG session được gộp vào config.json
    /// (cùng thân với `ime_style_profile_persist`); lưu xong phần chờ được xoá (lần 2 không ghi lại); chưa có
    /// config ⇒ OK không tạo tệp; NULL / đường dẫn sai UTF-8 ⇒ lỗi tham số.
    #[test]
    fn sf18_abi_style_persist_luu_tu_hoc_cua_session() {
        let cfg = r#"{"config_version":1,"auto_capitalize":false,"style_profile":{"enabled":true,"decided":true}}"#;
        let (s, rc) = engine_session(IME_SCAP_PREEDIT, cfg);
        assert_eq!(rc, IME_OK);
        let _ = type_abi(s, "vieejt nam xin chaof ");
        let dir = std::env::temp_dir().join(format!("textvn-sf18-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let p = path.to_str().unwrap();

        // Chưa có config ⇒ OK, không tạo tệp (style_profile mặc định chưa bật trên máy).
        assert_eq!(ime_session_style_persist(s, p.as_ptr(), p.len()), IME_OK);
        assert!(!path.exists());

        std::fs::write(&path, cfg).unwrap();
        assert_eq!(ime_session_style_persist(s, p.as_ptr(), p.len()), IME_OK);
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(saved.contains("việt"), "từ đã học phải vào config: {saved}");
        // Phần chờ đã xoá ⇒ lần lưu kế không đổi tệp.
        assert_eq!(ime_session_style_persist(s, p.as_ptr(), p.len()), IME_OK);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), saved);

        let bad = [0xffu8, 0xfe];
        assert_eq!(
            ime_session_style_persist(s, bad.as_ptr(), bad.len()),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_session_style_persist(std::ptr::null_mut(), p.as_ptr(), p.len()),
            IME_ERR_INVALID_ARG
        );
        ime_session_free(s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// MATH-2: `Ctrl+Shift+M` / `Ctrl+Alt+M` phát `IME_SCMD_IPC`; gọi `ime_session_ipc_persist`
    /// ghi nguyên tử xuống `config.json` (tạo mới hoặc giữ khoá khác), session thứ 2 nạp lại thấy đúng
    /// `math.enabled` và `math.output_mode` mới. Lệnh IPC không liên quan ⇒ không ghi đè.
    #[test]
    fn math2_abi_ipc_persist_saves_toggle_and_cycle_across_sessions() {
        let cfg = r#"{"config_version":1,"auto_capitalize":false,"math":{"enabled":false,"output_mode":"Normal"}}"#;
        let (s1, rc) = engine_session(IME_SCAP_PREEDIT | IME_SCAP_POLICY_LINUX, cfg);
        assert_eq!(rc, IME_OK);
        let dir = std::env::temp_dir().join(format!("textvn-math2-persist-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let p = path.to_str().unwrap();

        // 1) Ctrl+Shift+M trên s1 (file chưa tồn tại) → bật math.enabled=true và tạo config.json.
        let mut e = ev(IME_SEV_KEYDOWN);
        e.vk = 0x4D; // 'M'
        e.ch = 'm' as u32;
        e.mods = textvn_core::keymap::MOD_CTRL | textvn_core::keymap::MOD_SHIFT;
        let mut out = ime_session_out_v1::default();
        assert_eq!(ime_session_event(s1, &e, &mut out), IME_OK);
        let ipc1 = (0..out.count as usize)
            .map(|i| out.cmds[i])
            .find(|c| c.kind == IME_SCMD_IPC)
            .expect("Ctrl+Shift+M phải phát IME_SCMD_IPC");
        let json1 =
            out.arena[ipc1.text_off as usize..(ipc1.text_off + ipc1.text_len) as usize].to_vec();
        assert_eq!(
            ime_session_ipc_persist(s1, json1.as_ptr(), json1.len(), p.as_ptr(), p.len()),
            IME_OK
        );
        let saved1 = std::fs::read_to_string(&path).unwrap();
        let parsed1 = textvn_config::parse_config(&saved1).unwrap();
        assert!(parsed1.math.enabled, "math.enabled phải được lưu là true");

        // 2) Ctrl+Alt+M trên s1 → xoay output_mode Normal -> Latex và lưu xuống config.json.
        e.mods = textvn_core::keymap::MOD_CTRL | textvn_core::keymap::MOD_ALT;
        out = ime_session_out_v1::default();
        assert_eq!(ime_session_event(s1, &e, &mut out), IME_OK);
        let ipc2 = (0..out.count as usize)
            .map(|i| out.cmds[i])
            .find(|c| c.kind == IME_SCMD_IPC)
            .expect("Ctrl+Alt+M phải phát IME_SCMD_IPC");
        let json2 = &out.arena[ipc2.text_off as usize..(ipc2.text_off + ipc2.text_len) as usize];
        assert_eq!(
            ime_session_ipc_persist(s1, json2.as_ptr(), json2.len(), p.as_ptr(), p.len()),
            IME_OK
        );
        let saved2 = std::fs::read_to_string(&path).unwrap();
        let parsed2 = textvn_config::parse_config(&saved2).unwrap();
        assert!(parsed2.math.enabled);
        assert_eq!(
            parsed2.math.output_mode,
            textvn_config::MathOutputMode::Latex
        );

        // 3) Session thứ 2 nạp lại chính config.json vừa lưu → nhận đúng trạng thái mới
        //    (bấm Ctrl+Alt+M một lần nữa phải xoay từ Latex → UnicodeMath, chứng minh s2 đã nạp Latex).
        let (s2, rc2) = engine_session(IME_SCAP_PREEDIT | IME_SCAP_POLICY_LINUX, &saved2);
        assert_eq!(rc2, IME_OK);
        out = ime_session_out_v1::default();
        assert_eq!(ime_session_event(s2, &e, &mut out), IME_OK);
        let ipc3 = (0..out.count as usize)
            .map(|i| out.cmds[i])
            .find(|c| c.kind == IME_SCMD_IPC)
            .expect("Ctrl+Alt+M trên s2 phải phát IME_SCMD_IPC");
        let json3 = &out.arena[ipc3.text_off as usize..(ipc3.text_off + ipc3.text_len) as usize];
        assert_eq!(
            ime_session_ipc_persist(s2, json3.as_ptr(), json3.len(), p.as_ptr(), p.len()),
            IME_OK
        );
        let saved3 = std::fs::read_to_string(&path).unwrap();
        let parsed3 = textvn_config::parse_config(&saved3).unwrap();
        assert!(parsed3.math.enabled);
        assert_eq!(
            parsed3.math.output_mode,
            textvn_config::MathOutputMode::UnicodeMath
        );

        // 4) Tham số NULL / UTF-8 sai → IME_ERR_INVALID_ARG.
        assert_eq!(
            ime_session_ipc_persist(
                std::ptr::null_mut(),
                json1.as_ptr(),
                json1.len(),
                p.as_ptr(),
                p.len()
            ),
            IME_ERR_INVALID_ARG
        );
        ime_session_free(s1);
        ime_session_free(s2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// MATH-4 (G8/G22): `ime_session_smart_paste` C ABI — Word trả đủ text + MathML + CF_HTML,
    /// Typst trả cú pháp Typst, chuỗi từ chối cứng (URL) trả len=0, tham số NULL/UTF-8 sai/buffer nhỏ trả mã lỗi.
    #[test]
    fn math4_abi_smart_paste_pnb() {
        let cfg = r#"{"config_version":1,"math":{"enabled":true,"clipboard_smart_paste":true,"output_mode":"AutoByApp"}}"#;
        let (s, rc) = engine_session(IME_SCAP_PREEDIT, cfg);
        assert_eq!(rc, IME_OK);
        let app = "winword.exe";
        assert_eq!(
            ime_session_set_context(s, 1, 0, 0, 0, -1, app.as_ptr(), app.len(), -1, 0),
            IME_OK
        );

        let clip = b"\\frac{a}{b}";
        let mut tbuf = [0u8; 256];
        let mut mbuf = [0u8; 1024];
        let mut hbuf = [0u8; 2048];
        let (mut tlen, mut mlen, mut hlen) = (0usize, 0usize, 0usize);
        let rc = ime_session_smart_paste_impl(
            s,
            clip.as_ptr(),
            clip.len(),
            tbuf.as_mut_ptr(),
            tbuf.len(),
            &mut tlen,
            mbuf.as_mut_ptr(),
            mbuf.len(),
            &mut mlen,
            hbuf.as_mut_ptr(),
            hbuf.len(),
            &mut hlen,
        );
        assert_eq!(rc, IME_OK);
        assert_eq!(std::str::from_utf8(&tbuf[..tlen]).unwrap(), "a/b");
        assert!(std::str::from_utf8(&mbuf[..mlen])
            .unwrap()
            .contains("<mfrac>"));
        assert!(std::str::from_utf8(&hbuf[..hlen])
            .unwrap()
            .contains("StartFragment:"));

        // Hard reject URL -> IME_OK + tlen == 0
        let url = b"https://example.com/a/b";
        assert_eq!(
            ime_session_smart_paste_impl(
                s,
                url.as_ptr(),
                url.len(),
                tbuf.as_mut_ptr(),
                tbuf.len(),
                &mut tlen,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
            ),
            IME_OK
        );
        assert_eq!(tlen, 0);

        // Buffer quá nhỏ -> IME_ERR_BUFFER
        let mut tiny = [0u8; 2];
        assert_eq!(
            ime_session_smart_paste_impl(
                s,
                clip.as_ptr(),
                clip.len(),
                tiny.as_mut_ptr(),
                tiny.len(),
                &mut tlen,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
            ),
            IME_ERR_BUFFER
        );

        // NULL handle -> IME_ERR_INVALID_ARG
        assert_eq!(
            ime_session_smart_paste_impl(
                std::ptr::null_mut(),
                clip.as_ptr(),
                clip.len(),
                tbuf.as_mut_ptr(),
                tbuf.len(),
                &mut tlen,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
            ),
            IME_ERR_INVALID_ARG
        );
        ime_session_free(s);
    }

    /// SF-16: `ime_session_set_context` — tắt tiếng Việt qua ngữ cảnh ⇒ không biến đổi Telex; bật lại ⇒
    /// gõ Telex như cũ; `vi_on = -1` giữ nguyên; app id sai UTF-8 / NULL handle ⇒ lỗi tham số.
    #[test]
    fn sf16_abi_set_context_vi_on_va_tham_so() {
        let (s, rc) = engine_session(
            IME_SCAP_PREEDIT,
            r#"{"config_version":1,"auto_capitalize":false}"#,
        );
        assert_eq!(rc, IME_OK);
        let app = "com.apple.TextEdit";
        let set = |s, vi: i32| {
            ime_session_set_context(s, vi, 0, 0, 0, -1, app.as_ptr(), app.len(), -1, 0)
        };
        assert_eq!(set(s, 0), IME_OK);
        // Tắt tiếng Việt: không biến đổi Telex (phím có thể vẫn qua engine cho dự đoán tiếng Anh — E98).
        let (commits, _) = type_abi(s, "vieejt ");
        assert!(
            !commits.contains("việt"),
            "tiếng Việt tắt ⇒ không biến đổi Telex: {commits:?}"
        );
        assert_eq!(set(s, 1), IME_OK);
        assert_eq!(set(s, -1), IME_OK, "giữ nguyên chế độ");
        let (commits, _) = type_abi(s, "vieejt ");
        assert!(commits.contains("việt"), "bật lại ⇒ gõ Telex: {commits:?}");
        let bad = [0xffu8, 0xfe];
        assert_eq!(
            ime_session_set_context(s, 1, 0, 0, 0, -1, bad.as_ptr(), bad.len(), -1, 0),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_session_set_context(
                std::ptr::null_mut(),
                1,
                0,
                0,
                0,
                -1,
                app.as_ptr(),
                app.len(),
                -1,
                0
            ),
            IME_ERR_INVALID_ARG
        );
        ime_session_free(s);
    }

    /// LOOP-1 phần 2b: đường ống C ABI — bật đường chậm ⇒ Timer idle chỉ xếp việc (`pending`), phím mới huỷ,
    /// poll chạy và trả `pending = 0`; tham số sai ⇒ lỗi rõ ràng, không panic qua FFI.
    #[test]
    fn loop1_abi_poll_idle_xep_huy_chay() {
        let (s, rc) = engine_session(IME_SCAP_PREEDIT, r#"{"config_version":1}"#);
        assert_eq!(rc, IME_OK);
        let timer = |s| {
            let mut e = ev(IME_SEV_TIMER);
            e.arg = textvn_session::assist::TIMER_IDLE.0;
            e.now_ms = 5_000;
            let mut out = ime_session_out_v1::new();
            assert_eq!(ime_session_event(s, &e, &mut out), IME_OK);
            out.count
        };
        let poll = |s, budget| {
            let mut out = ime_session_out_v1::new();
            let mut pending = -1;
            let rc = ime_session_poll_idle(s, budget, 5_000, &mut out, &mut pending);
            (rc, out.count, pending)
        };
        // Mặc định tắt: Timer không xếp việc.
        timer(s);
        assert_eq!(poll(s, u32::MAX), (IME_OK, 0, 0));
        assert_eq!(ime_session_set_idle_poll(s, 1), IME_OK);
        assert_eq!(timer(s), 0, "đường phím không chạy kiểm câu");
        assert_eq!(poll(s, 0), (IME_OK, 0, 1), "ngân sách 0 ⇒ hoãn, còn việc");
        type_abi(s, "a");
        assert_eq!(
            poll(s, u32::MAX),
            (IME_OK, 0, 0),
            "phím mới huỷ việc của văn bản cũ"
        );
        timer(s);
        assert_eq!(poll(s, u32::MAX), (IME_OK, 0, 0), "chạy xong ⇒ hết việc");
        // NULL ⇒ lỗi tham số; `pending` NULL được phép.
        let mut out = ime_session_out_v1::new();
        assert_eq!(
            ime_session_poll_idle(std::ptr::null_mut(), 1, 1, &mut out, std::ptr::null_mut()),
            IME_ERR_INVALID_ARG
        );
        assert_eq!(
            ime_session_poll_idle(s, 1, 1, &mut out, std::ptr::null_mut()),
            IME_OK
        );
        assert_eq!(
            ime_session_set_idle_poll(std::ptr::null_mut(), 1),
            IME_ERR_INVALID_ARG
        );
        ime_session_free(s);
    }

    #[test]
    fn so_engine_session_types_through_abi_tsf_and_linux() {
        let cfg = r#"{"config_version":1,"auto_capitalize":false}"#;
        let (s, rc) = engine_session(IME_SCAP_PREEDIT, cfg);
        assert_eq!(rc, IME_OK);
        let (commits, last) = type_abi(s, "vieetj ");
        assert_eq!(commits, "việt ", "TSF: ranh giới commit cùng từ");
        assert_eq!(last, IME_SCMD_EAT_KEY);
        ime_session_free(s);

        let (s, rc) = engine_session(IME_SCAP_PREEDIT | IME_SCAP_POLICY_LINUX, cfg);
        assert_eq!(rc, IME_OK);
        let (commits, last) = type_abi(s, "vieetj ");
        assert_eq!(commits, "việt", "Linux: commit từ rồi forward phím");
        assert_eq!(last, IME_SCMD_FORWARD_KEY);
        ime_session_free(s);
    }

    /// SF-SO pha 2d: session macOS qua ABI — `POLICY_IMK` + `OUTPUT_STRATEGY` (hint Preedit) ⇒ marked
    /// text: có `RETRACT_PREEDIT` (gỡ marked KHÔNG chốt) và chốt "việt"; `non_preedit` ⇒ BackspaceType
    /// (xoá + chèn, không preedit).
    #[test]
    fn so_imk_session_through_abi_retracts_and_commits() {
        let cfg = r#"{"config_version":1,"auto_capitalize":false}"#;
        for (non_preedit, want_retract, want_preedit) in [(0u32, true, true), (1, false, false)] {
            let (s, rc) = engine_session(IME_SCAP_PREEDIT | IME_SCAP_POLICY_IMK, cfg);
            assert_eq!(rc, IME_OK);
            let mut e = ev(IME_SEV_OUTPUT_STRATEGY);
            e.arg = 0; // IME_STRATEGY_PREEDIT
            e.mods = non_preedit;
            let mut out = ime_session_out_v1::new();
            assert_eq!(ime_session_event(s, &e, &mut out), IME_OK);
            let mut kinds = Vec::new();
            let mut commits = String::new();
            for c in "vieetj ".chars() {
                let mut k = ev(IME_SEV_KEYDOWN);
                k.vk = if c == ' ' {
                    0x20
                } else {
                    c.to_ascii_uppercase() as u32
                };
                k.ch = c as u32;
                let mut out = ime_session_out_v1::new();
                assert_eq!(ime_session_event(s, &k, &mut out), IME_OK);
                for cmd in &out.cmds[..out.count as usize] {
                    kinds.push(cmd.kind);
                    if cmd.kind == IME_SCMD_COMMIT {
                        let b = &out.arena[cmd.text_off as usize..][..cmd.text_len as usize];
                        commits.push_str(std::str::from_utf8(b).unwrap());
                    }
                }
            }
            assert_eq!(
                kinds.contains(&IME_SCMD_RETRACT_PREEDIT),
                want_retract,
                "non_preedit={non_preedit}: {kinds:?}"
            );
            assert_eq!(
                kinds.contains(&IME_SCMD_SET_PREEDIT),
                want_preedit,
                "non_preedit={non_preedit}: {kinds:?}"
            );
            assert!(
                commits.contains("việt"),
                "non_preedit={non_preedit}: {commits:?}"
            );
            ime_session_free(s);
        }
    }

    #[test]
    fn so_engine_session_bad_config_is_non_fatal_and_reload_applies() {
        let (s, rc) = engine_session(IME_SCAP_PREEDIT, "{not json");
        assert_eq!(
            rc, IME_ERR_CONFIG,
            "config sai: vẫn tạo session với mặc định"
        );
        assert!(!s.is_null());
        let vni = r#"{"config_version":1,"auto_capitalize":false,"method":"vni"}"#;
        assert_eq!(
            ime_session_reload_config(s, vni.as_ptr(), vni.len()),
            IME_OK
        );
        let (commits, _) = type_abi(s, "viet65 ");
        assert_eq!(commits, "việt ", "VNI sau reload");
        let bad = "{";
        assert_eq!(
            ime_session_reload_config(s, bad.as_ptr(), bad.len()),
            IME_ERR_CONFIG
        );
        let (commits, _) = type_abi(s, "viet65 ");
        assert_eq!(commits, "việt ", "config sai giữ cấu hình cũ");
        ime_session_free(s);
    }

    #[test]
    fn sf15c_set_client_caps_abi() {
        // SF-15c: năng lực client lúc chạy — NULL bị từ chối; bit khác bỏ qua; luật nằm ở composer
        // (`session/tests/compose.rs::sf15c_composer_without_delete_commits_verbatim_and_forwards`).
        assert_eq!(
            ime_session_set_client_caps(std::ptr::null_mut(), 0),
            IME_ERR_INVALID_ARG
        );
        let (s, rc) = engine_session(IME_SCAP_PREEDIT | IME_SCAP_POLICY_LINUX, "");
        assert_eq!(rc, IME_OK);
        assert_eq!(ime_session_set_client_caps(s, 0), IME_OK);
        assert_eq!(
            ime_session_set_client_caps(
                s,
                IME_SCAP_SURROUNDING_TEXT | IME_SCAP_DELETE_SURROUNDING | 0x8000
            ),
            IME_OK
        );
        // Gõ vẫn chạy bình thường sau khi đổi năng lực.
        let (commits, _) = type_abi(s, "vieetj ");
        assert!(commits.contains("việt"), "{commits:?}");
        ime_session_free(s);
    }

    #[test]
    fn sf11_session_abi_nap_assist_tu_config_new_va_reload() {
        // SF-11: adapter đi qua C ABI phải nhận `config.assist` — trước đây chỉ host Rust gọi
        // `set_assist_settings`, session qua ABI không bao giờ bật Trợ lý.
        let on = r#"{"config_version":1,"assist":{"mode":"highlight"}}"#;
        let (s, rc) = engine_session(IME_SCAP_PREEDIT, on);
        assert_eq!(rc, IME_OK);
        let active = |s: *mut ime_session| {
            // SAFETY: `s` là session hợp lệ vừa tạo qua ABI trong test, chưa free.
            unsafe { &*s }
                .session
                .host()
                .is_some_and(|h| h.assist_display_active())
        };
        assert!(
            active(s),
            "assist.mode=highlight qua ime_session_new ⇒ Trợ lý bật"
        );
        let off = r#"{"config_version":1,"assist":{"mode":"off"}}"#;
        assert_eq!(
            ime_session_reload_config(s, off.as_ptr(), off.len()),
            IME_OK
        );
        assert!(!active(s), "reload assist.mode=off ⇒ Trợ lý tắt");
        assert_eq!(ime_session_reload_config(s, on.as_ptr(), on.len()), IME_OK);
        assert!(active(s), "reload assist.mode=highlight ⇒ bật lại");
        ime_session_free(s);
    }

    #[test]
    fn so_focus_in_secure_makes_keys_pass_through() {
        let (s, _) = engine_session(IME_SCAP_PREEDIT, "");
        let mut f = ev(IME_SEV_FOCUS_IN);
        f.mods = IME_SFOCUS_SECURE;
        let mut out = ime_session_out_v1::new();
        assert_eq!(ime_session_event(s, &f, &mut out), IME_OK);
        let (commits, last) = type_abi(s, "aa");
        assert!(commits.is_empty());
        assert_eq!(last, IME_SCMD_FORWARD_KEY);
        ime_session_free(s);
    }

    #[test]
    fn sf_1b_keydown_qua_abi_ra_forward_key() {
        let s = new_session();
        let mut out = ime_session_out_v1::new();
        assert_eq!(ime_session_event(s, &ev(IME_SEV_KEYDOWN), &mut out), IME_OK);
        assert_eq!(out.count, 1);
        assert_eq!(out.cmds[0].kind, IME_SCMD_FORWARD_KEY);
        // Sự kiện khác ⇒ rỗng (hợp đồng khung SF-1a).
        assert_eq!(
            ime_session_event(s, &ev(IME_SEV_FOCUS_OUT), &mut out),
            IME_OK
        );
        assert_eq!(out.count, 0);
        ime_session_free(s);
    }

    #[test]
    fn sf_1b_tham_so_sai_va_abi_lech() {
        let s = new_session();
        let mut out = ime_session_out_v1::new();
        let mut bad = ev(IME_SEV_KEYDOWN);
        bad.abi_version = 99;
        assert_eq!(ime_session_event(s, &bad, &mut out), IME_ERR_ABI);
        assert_eq!(
            ime_session_event(s, &ev(999), &mut out),
            IME_ERR_INVALID_ARG
        );
        let mut rst = ev(IME_SEV_RESET);
        rst.arg = 7;
        assert_eq!(ime_session_event(s, &rst, &mut out), IME_ERR_INVALID_ARG);
        let bytes = [0xffu8, 0xfe];
        let mut utf = ev(IME_SEV_SURROUNDING);
        utf.text = bytes.as_ptr();
        utf.text_len = 2;
        assert_eq!(
            ime_session_event(s, &utf, &mut out),
            IME_ERR_INVALID_ARG,
            "UTF-8 sai"
        );
        assert_eq!(
            ime_session_event(std::ptr::null_mut(), &ev(IME_SEV_KEYDOWN), &mut out),
            IME_ERR_INVALID_ARG
        );
        ime_session_free(s);
        ime_session_free(std::ptr::null_mut());
    }

    #[test]
    fn sf_1b_tran_max_cmds_va_arena_tra_err_buffer() {
        let mut out = ime_session_out_v1::new();
        let many = vec![SessionCommand::AssistHide; IME_SESSION_MAX_CMDS + 1];
        assert_eq!(encode_commands(&many, &mut out), Err(IME_ERR_BUFFER));
        assert_eq!(out.count, 0);
        let big = vec![SessionCommand::Commit {
            text: "đ".repeat(IME_SESSION_ARENA),
        }];
        assert_eq!(encode_commands(&big, &mut out), Err(IME_ERR_BUFFER));
        assert_eq!(out.count, 0);
        // Vừa khít arena ⇒ đạt.
        let fit = vec![SessionCommand::Commit {
            text: "a".repeat(IME_SESSION_ARENA),
        }];
        assert_eq!(encode_commands(&fit, &mut out), Ok(()));
        assert_eq!(
            (out.count, out.cmds[0].text_len),
            (1, IME_SESSION_ARENA as u32)
        );
    }

    #[test]
    fn sf_1b_ma_hoa_moi_lenh_va_arena_utf8() {
        let cmds = vec![
            SessionCommand::DeleteBefore { chars: 2 },
            SessionCommand::Commit {
                text: "được".into(),
            },
            SessionCommand::SetPreedit {
                text: String::new(),
                cursor: 0,
            },
            SessionCommand::Ghost {
                text: " thêm".into(),
            },
            SessionCommand::AssistShow {
                items: vec![AssistItem {
                    text: "Sửa".into(),
                    replace: "sửa".into(),
                    start: 0,
                    end: 3,
                    kind: textvn_assist::IssueKind::Spelling,
                    auto_fixable: false,
                    confidence: 80,
                }],
                sentence: "Sửa".into(),
            },
            SessionCommand::TimerStart {
                id: TimerId(7),
                ms: 1000,
            },
            SessionCommand::ModeIndicator { vi_on: true },
            SessionCommand::EatKey,
        ];
        let mut out = ime_session_out_v1::new();
        assert_eq!(encode_commands(&cmds, &mut out), Ok(()));
        assert_eq!(out.count, 8);
        let text = |c: &ime_session_cmd_v1| {
            std::str::from_utf8(&out.arena[c.text_off as usize..(c.text_off + c.text_len) as usize])
                .unwrap()
                .to_string()
        };
        assert_eq!(
            (out.cmds[0].kind, out.cmds[0].arg0),
            (IME_SCMD_DELETE_BEFORE, 2)
        );
        assert_eq!(text(&out.cmds[1]), "được");
        assert_eq!(
            (out.cmds[2].kind, out.cmds[2].text_len),
            (IME_SCMD_SET_PREEDIT, 0)
        );
        assert_eq!(text(&out.cmds[3]), " thêm");
        assert_eq!(text(&out.cmds[4]), "Sửa\tsửa");
        assert_eq!((out.cmds[5].arg0, out.cmds[5].arg1), (7, 1000));
        assert_eq!(
            (out.cmds[6].kind, out.cmds[6].arg0),
            (IME_SCMD_MODE_INDICATOR, 1)
        );
        assert_eq!(out.cmds[7].kind, IME_SCMD_EAT_KEY);
    }

    #[test]
    fn sf_1b_ma_hoa_5_lenh_con_lai_du_13_loai() {
        // Cùng test trên: đủ 13 IME_SCMD_* (P0-6 §3) — không loại lệnh nào thiếu bộ mã hoá.
        let cmds = vec![
            SessionCommand::ForwardKey,
            SessionCommand::GhostAfterKeyUp,
            SessionCommand::AssistHide,
            SessionCommand::TimerCancel { id: TimerId(9) },
            SessionCommand::Ipc(textvn_ipc::Message::Ping),
        ];
        let mut out = ime_session_out_v1::new();
        assert_eq!(encode_commands(&cmds, &mut out), Ok(()));
        let kinds: Vec<u32> = out.cmds[..out.count as usize]
            .iter()
            .map(|c| c.kind)
            .collect();
        assert_eq!(
            kinds,
            [
                IME_SCMD_FORWARD_KEY,
                IME_SCMD_GHOST_AFTER_KEYUP,
                IME_SCMD_ASSIST_HIDE,
                IME_SCMD_TIMER_CANCEL,
                IME_SCMD_IPC
            ]
        );
        assert_eq!(out.cmds[3].arg0, 9);
        // JSON IPC trong arena = đúng thân frame của codec chung (G22: một bộ mã hoá).
        let c = &out.cmds[4];
        let json = &out.arena[c.text_off as usize..(c.text_off + c.text_len) as usize];
        let frame = textvn_ipc::encode_frame(&textvn_ipc::Message::Ping).unwrap();
        assert_eq!(json, &frame[4..]);
    }

    #[test]
    fn sf_1b_su_kien_ipc_qua_codec_chung() {
        let s = new_session();
        let mut out = ime_session_out_v1::new();
        let msg = textvn_ipc::Message::Ping;
        let frame = textvn_ipc::encode_frame(&msg).unwrap();
        let body = &frame[4..];
        let mut e = ev(IME_SEV_IPC);
        e.text = body.as_ptr();
        e.text_len = body.len();
        assert_eq!(ime_session_event(s, &e, &mut out), IME_OK);
        let junk = b"{not json";
        e.text = junk.as_ptr();
        e.text_len = junk.len();
        assert_eq!(ime_session_event(s, &e, &mut out), IME_ERR_INVALID_ARG);
        ime_session_free(s);
    }

    /// E178: tràn arena ở lệnh thứ 2 trả `IME_ERR_BUFFER` và GIỮ `out.count == 0`.
    #[test]
    fn e178_encode_commands_overflow_keeps_count_zero() {
        let half = "a".repeat(IME_SESSION_ARENA / 2 + 16);
        let cmds = vec![
            SessionCommand::Commit { text: "ok".into() },
            SessionCommand::SetPreedit {
                text: half.clone(),
                cursor: 0,
            },
            SessionCommand::SetPreedit {
                text: half,
                cursor: 0,
            },
        ];
        let mut out = ime_session_out_v1::new();
        assert_eq!(encode_commands(&cmds, &mut out), Err(IME_ERR_BUFFER));
        assert_eq!(out.count, 0);
    }
}
