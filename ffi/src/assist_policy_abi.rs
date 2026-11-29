// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-5 (P0-6 §5 hàng *assist*) — C ABI luật quyết định của Trợ lý dùng chung
//! (`textvn_session::assist`) cho IBus/Fcitx5/IMK: phím khi bảng gợi ý SỐNG đang hiện (R2-129/P9) và
//! phím hẹn lại timer idle 1 s (R2-154/155). Thay `lc_assist_live_key`/`lc_assist_idle_arms` (C) và
//! `assistIdleArms` (Swift) — G22.

use std::panic::{catch_unwind, AssertUnwindSafe};

use textvn_session::assist::{
    idle_arms, live_action_vk_ch, undo_key, undo_valid, OverlayAction, UndoKey,
};
use textvn_session::compose::KeyKind;

// Kết quả `ime_assist_live_key` (KEEP/DISMISS/CLOSE/APPLY_1 khớp `LC_LIVE_*` của Linux).
pub const IME_ALIVE_KEEP: i32 = 0;
pub const IME_ALIVE_DISMISS: i32 = 1;
pub const IME_ALIVE_CLOSE: i32 = 2;
pub const IME_ALIVE_RECALL: i32 = 3;
pub const IME_ALIVE_APPLY_1: i32 = 10;

/// Thân `ime_assist_live_key`: `vk` canonical, `ch` ký tự của phím (0 nếu không sinh ký tự),
/// `mods` bit `IME_MOD_*`. Lỗi nội bộ ⇒ `IME_ALIVE_DISMISS` (fail-open: đóng bảng, phím đi tiếp).
pub(crate) fn ime_assist_live_key_impl(vk: u32, ch: u32, mods: u32) -> i32 {
    match catch_unwind(AssertUnwindSafe(|| live_action_vk_ch(vk, ch, mods))) {
        Ok(OverlayAction::Keep) => IME_ALIVE_KEEP,
        Ok(OverlayAction::Close) => IME_ALIVE_CLOSE,
        Ok(OverlayAction::Recall) => IME_ALIVE_RECALL,
        Ok(OverlayAction::Suggestion(n)) => IME_ALIVE_APPLY_1 + n as i32,
        Ok(_) | Err(_) => IME_ALIVE_DISMISS,
    }
}

/// Thân `ime_assist_idle_arms`: 1 = phím này hẹn lại timer idle. Lỗi nội bộ ⇒ 0.
pub(crate) fn ime_assist_idle_arms_impl(vk: u32, ch: u32, mods: u32, vi_on: i32) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        i32::from(idle_arms(
            KeyKind::classify_with_mods(vk, ch, mods),
            vi_on != 0,
        ))
    }))
    .unwrap_or(0)
}

// Kết quả `ime_assist_undo_key` (R-3 / AS-050).
pub const IME_AUNDO_KEEP: i32 = 0;
pub const IME_AUNDO_CLEAR: i32 = 1;
pub const IME_AUNDO_UNDO: i32 = 2;
/// Cửa sổ hoàn tác tự sửa câu (ms) — `textvn_session::assist::UNDO_WINDOW_MS`.
pub const IME_ASSIST_UNDO_WINDOW_MS: i64 = textvn_session::assist::UNDO_WINDOW_MS as i64;

/// Thân `ime_assist_undo_key`: phím tới ảnh hưởng trạng thái hoàn tác thế nào. `mac` ≠ 0 ⇒ phím
/// hoàn tác là `Cmd+Z`. Lỗi nội bộ ⇒ `IME_AUNDO_CLEAR` (fail-safe: không bao giờ hoàn tác nhầm).
pub(crate) fn ime_assist_undo_key_impl(vk: u32, mods: u32, mac: i32) -> i32 {
    match catch_unwind(AssertUnwindSafe(|| undo_key(vk, mods, mac != 0))) {
        Ok(UndoKey::Keep) => IME_AUNDO_KEEP,
        Ok(UndoKey::Undo) => IME_AUNDO_UNDO,
        Ok(UndoKey::Clear) | Err(_) => IME_AUNDO_CLEAR,
    }
}

/// Thân `ime_assist_undo_valid`: 1 = còn trong cửa sổ hoàn tác. Lỗi nội bộ ⇒ 0 (fail-safe).
pub(crate) fn ime_assist_undo_valid_impl(applied_ms: u64, now_ms: u64) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        i32::from(undo_valid(applied_ms, now_ms))
    }))
    .unwrap_or(0)
}

/// Thân `ime_assist_app_disabled` (SF-10 mục 5, E108): `cfg` = tài liệu JSON dạng config (đủ, hoặc chỉ
/// `{"assist":{"per_app":{..}}}`), `app_id` UTF-8 (Fcitx5 `program()`, macOS bundle id). 1 = app bị tắt
/// Trợ lý riêng, 0 = không; JSON hỏng / app id không phải UTF-8 / lỗi nội bộ ⇒ 0 (fail-open: Trợ lý
/// chỉ gợi ý, không chặn gõ) — luật `AssistSettings::is_app_disabled` là MỘT nguồn cho 3 OS.
pub(crate) fn ime_assist_app_disabled_impl(cfg: &[u8], app_id: &[u8]) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(app_id) = std::str::from_utf8(app_id) else {
            return 0;
        };
        match textvn_config::AssistSettings::per_app_from_json(cfg) {
            Ok(s) => i32::from(s.is_app_disabled(app_id)),
            Err(_) => 0,
        }
    }))
    .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E108: cùng luật với Windows (`is_app_disabled`) — không phân biệt hoa/thường cả hai phía.
    #[test]
    fn e108_abi_app_disabled() {
        let cfg =
            br#"{"config_version":1,"assist":{"per_app":{"Kitty":false,"org.gnome.Gedit":true}}}"#;
        assert_eq!(ime_assist_app_disabled_impl(cfg, b"kitty"), 1);
        assert_eq!(ime_assist_app_disabled_impl(cfg, b"KITTY"), 1);
        assert_eq!(ime_assist_app_disabled_impl(cfg, b"org.gnome.gedit"), 0);
        assert_eq!(ime_assist_app_disabled_impl(cfg, b""), 0);
        assert_eq!(ime_assist_app_disabled_impl(b"{oops", b"kitty"), 0);
        assert_eq!(ime_assist_app_disabled_impl(cfg, &[0xff, 0xfe]), 0);
        // Swift chỉ gửi khối assist.
        let swift = br#"{"assist":{"per_app":{"com.apple.Safari":false}}}"#;
        assert_eq!(ime_assist_app_disabled_impl(swift, b"com.apple.safari"), 1);
    }

    #[test]
    fn sf5_abi_undo_rule() {
        assert_eq!(ime_assist_undo_key_impl(0x5A, 0x2, 0), IME_AUNDO_UNDO);
        assert_eq!(
            ime_assist_undo_key_impl(0x5A, 0x2 | 0x20, 0),
            IME_AUNDO_UNDO,
            "E105 Caps"
        );
        assert_eq!(
            ime_assist_undo_key_impl(0x5A, 0x10, 1),
            IME_AUNDO_UNDO,
            "macOS Cmd+Z"
        );
        assert_eq!(ime_assist_undo_key_impl(0x5A, 0x2, 1), IME_AUNDO_CLEAR);
        assert_eq!(ime_assist_undo_key_impl(0x11, 0x2, 0), IME_AUNDO_KEEP);
        assert_eq!(ime_assist_undo_key_impl(0x41, 0, 0), IME_AUNDO_CLEAR);
        assert_eq!(ime_assist_undo_valid_impl(0, 5_000), 1);
        assert_eq!(ime_assist_undo_valid_impl(0, 5_001), 0);
        assert_eq!(IME_ASSIST_UNDO_WINDOW_MS, 5_000);
    }

    #[test]
    fn sf5_abi_live_key_codes() {
        assert_eq!(
            ime_assist_live_key_impl(0x41, 'a' as u32, 0),
            IME_ALIVE_KEEP
        );
        assert_eq!(ime_assist_live_key_impl(0x1B, 0, 0), IME_ALIVE_CLOSE);
        assert_eq!(
            ime_assist_live_key_impl(0x32, '2' as u32, 0x4),
            IME_ALIVE_APPLY_1 + 1
        );
        assert_eq!(
            ime_assist_live_key_impl(0x47, 'G' as u32, 0x3),
            IME_ALIVE_RECALL
        );
        assert_eq!(
            ime_assist_live_key_impl(0x0D, '\n' as u32, 0),
            IME_ALIVE_DISMISS
        );
    }

    #[test]
    fn sf5_abi_idle_arms() {
        assert_eq!(ime_assist_idle_arms_impl(0x41, 'a' as u32, 0, 1), 1);
        assert_eq!(ime_assist_idle_arms_impl(0x08, 0, 0, 1), 1);
        assert_eq!(ime_assist_idle_arms_impl(0x0D, 0, 0, 1), 0);
        assert_eq!(ime_assist_idle_arms_impl(0x41, 'a' as u32, 0, 0), 0);
        assert_eq!(
            ime_assist_idle_arms_impl(0x20, ' ' as u32, 0x2, 1),
            0,
            "Ctrl+Space"
        );
        assert_eq!(
            ime_assist_idle_arms_impl(0, 0x85, 0, 1),
            0,
            "C1 không phải chữ"
        );
    }
}
