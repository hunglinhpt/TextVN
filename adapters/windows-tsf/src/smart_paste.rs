// SPDX-License-Identifier: GPL-3.0-or-later
//! MATH-4 (G8/G22): Smart Formula Paste (`Ctrl+Alt+V`) — lớp keo đọc clipboard Windows cho TSF.
//!
//! - Luôn kiểm tra cờ bảo mật clipboard Windows TRƯỚC KHI đọc text:
//!   `ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore`, và
//!   `CanIncludeInClipboardHistory` (DWORD == 0) qua `textvn_math::clipboard::windows::classify_privacy_markers`.
//! - Chỉ đọc khi người dùng chủ động nhấn `Ctrl+Alt+V`; tuyệt đối không log nội dung (G8).
//! - Chỉ đọc (read-only), KHÔNG bao giờ `EmptyClipboard` hay ghi đè clipboard của người dùng;
//!   kết quả chuyển đổi được chèn trực tiếp tại caret qua TSF `ITfRange::SetText`.

use textvn_math::clipboard::windows::{
    classify_privacy_markers, PrivacyStatus, CAN_INCLUDE_HISTORY_FORMAT, EXCLUDE_MONITOR_FORMAT,
    VIEWER_IGNORE_FORMAT,
};
use textvn_math::clipboard::MAX_PAYLOAD;
use windows::core::PCWSTR;
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

const CF_UNICODETEXT: u32 = 13;

fn to_wide_nul(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn register_format(name: &str) -> u32 {
    let wide = to_wide_nul(name);
    // SAFETY: wide kết thúc NUL, sống trọn lời gọi Win32.
    unsafe { RegisterClipboardFormatW(PCWSTR(wide.as_ptr())) }
}

/// Kiểm tra cờ bảo mật trên clipboard đang mở (phải gọi trong khối `OpenClipboard`).
unsafe fn is_clipboard_private_open() -> PrivacyStatus {
    let fmt_excl = register_format(EXCLUDE_MONITOR_FORMAT);
    let exclude_monitor = fmt_excl != 0 && IsClipboardFormatAvailable(fmt_excl).is_ok();

    let fmt_ignore = register_format(VIEWER_IGNORE_FORMAT);
    let viewer_ignore = fmt_ignore != 0 && IsClipboardFormatAvailable(fmt_ignore).is_ok();

    let fmt_hist = register_format(CAN_INCLUDE_HISTORY_FORMAT);
    let mut history_allowed = None;
    if fmt_hist != 0 && IsClipboardFormatAvailable(fmt_hist).is_ok() {
        if let Ok(handle) = GetClipboardData(fmt_hist) {
            let h = HGLOBAL(handle.0);
            if GlobalSize(h) >= 4 {
                let ptr = GlobalLock(h) as *const u32;
                if !ptr.is_null() {
                    history_allowed = Some(*ptr);
                    let _ = GlobalUnlock(h);
                }
            }
        }
    }
    classify_privacy_markers(exclude_monitor, viewer_ignore, history_allowed)
}

/// Đọc `CF_UNICODETEXT` từ clipboard Windows SAU KHI xác minh không có cờ bảo mật (G8).
/// Trả `None` nếu clipboard đang bị khoá, đánh dấu riêng tư, trống hoặc vượt `MAX_PAYLOAD`.
pub fn read_clipboard_text_safe() -> Option<String> {
    // SAFETY: chuỗi lệnh OpenClipboard → kiểm bảo mật → GetClipboardData → CloseClipboard chuẩn Win32.
    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result = (|| {
            if is_clipboard_private_open() == PrivacyStatus::Private {
                return None;
            }
            if IsClipboardFormatAvailable(CF_UNICODETEXT).is_err() {
                return None;
            }
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let h = HGLOBAL(handle.0);
            let byte_size = GlobalSize(h);
            // Giới hạn tối đa MAX_PAYLOAD ký tự UTF-16 để tránh đọc dữ liệu khổng lồ.
            if !(2..=MAX_PAYLOAD * 2 + 2).contains(&byte_size) {
                return None;
            }
            let ptr = GlobalLock(h) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let max_u16 = byte_size / 2;
            let slice = std::slice::from_raw_parts(ptr, max_u16);
            let len = slice.iter().position(|&c| c == 0).unwrap_or(max_u16);
            let text = String::from_utf16_lossy(&slice[..len]);
            let _ = GlobalUnlock(h);
            if text.is_empty() || text.len() > MAX_PAYLOAD {
                return None;
            }
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}
