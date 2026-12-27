// SPDX-License-Identifier: GPL-3.0-or-later
//! Quy chuẩn đánh dấu bảo mật clipboard trên Windows (G8) — thuần logic, test được đa nền tảng.
//!
//! Adapter Windows (`adapters/windows-tsf`) gọi Win32 `RegisterClipboardFormatW` +
//! `IsClipboardFormatAvailable` / `GetClipboardData` với các hằng số dưới đây, rồi truyền kết quả
//! vào [`classify_privacy_markers`] TRƯỚC KHI đọc `CF_UNICODETEXT`.

/// Tên định dạng clipboard Windows chuẩn yêu cầu phần mềm giám sát bỏ qua (KeePass, 1Password, Bitwarden…).
pub const EXCLUDE_MONITOR_FORMAT: &str = "ExcludeClipboardContentFromMonitorProcessing";
/// Tên định dạng lịch sử clipboard Windows 10/11: giá trị DWORD == 0 nghĩa là nội dung nhạy cảm.
pub const CAN_INCLUDE_HISTORY_FORMAT: &str = "CanIncludeInClipboardHistory";
/// Tên định dạng cũ được nhiều trình quản lý mật khẩu dùng để chặn đọc clipboard.
pub const VIEWER_IGNORE_FORMAT: &str = "Clipboard Viewer Ignore";

/// Kết quả kiểm tra cờ bảo mật clipboard (G8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivacyStatus {
    /// An toàn để phân tích công thức.
    Safe,
    /// Đánh dấu nhạy cảm (trình quản lý mật khẩu, dữ liệu ẩn…) — TUYỆT ĐỐI không đọc/chuyển đổi.
    Private,
}

/// Phân loại cờ bảo mật clipboard Windows (thuần, dùng chung test + adapter Win32):
/// - `exclude_monitor` (`ExcludeClipboardContentFromMonitorProcessing` tồn tại) ⇒ `Private`
/// - `viewer_ignore` (`Clipboard Viewer Ignore` tồn tại) ⇒ `Private`
/// - `history_allowed == Some(0)` (`CanIncludeInClipboardHistory` = DWORD 0) ⇒ `Private`
#[must_use]
pub const fn classify_privacy_markers(
    exclude_monitor: bool,
    viewer_ignore: bool,
    history_allowed: Option<u32>,
) -> PrivacyStatus {
    if exclude_monitor || viewer_ignore || matches!(history_allowed, Some(0)) {
        PrivacyStatus::Private
    } else {
        PrivacyStatus::Safe
    }
}

/// Kiểm tra cờ bảo mật cho nền tảng chưa truyền metadata tường minh (giữ tương thích API cũ).
#[must_use]
pub fn check_privacy_markers(_content: &str) -> PrivacyStatus {
    PrivacyStatus::Safe
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privacy_markers_block_password_managers_and_allow_normal_text() {
        assert_eq!(
            classify_privacy_markers(false, false, None),
            PrivacyStatus::Safe
        );
        assert_eq!(
            classify_privacy_markers(false, false, Some(1)),
            PrivacyStatus::Safe
        );
        assert_eq!(
            classify_privacy_markers(true, false, None),
            PrivacyStatus::Private
        );
        assert_eq!(
            classify_privacy_markers(false, true, Some(1)),
            PrivacyStatus::Private
        );
        assert_eq!(
            classify_privacy_markers(false, false, Some(0)),
            PrivacyStatus::Private
        );
        assert_eq!(check_privacy_markers("test"), PrivacyStatus::Safe);
    }
}
