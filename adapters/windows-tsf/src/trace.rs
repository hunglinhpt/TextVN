// SPDX-License-Identifier: GPL-3.0-or-later
//! Nhật ký chẩn đoán của key sink — TẮT mặc định, không tốn gì khi tắt.
//!
//! Bật bằng biến môi trường `TEXTVN_TSF_TRACE=<đường dẫn file>` (hoặc file cờ `%LOCALAPPDATA%/TextVN/tsf-trace.on`)
//! cho process của app
//! (app kế thừa từ launcher/phiên đăng nhập). Dùng khi báo lỗi "phím tới sai thứ tự",
//! "Ctrl+Shift không chuyển" — thấy được pha nào (`test`/`down`/`up`) tới, kết quả
//! eaten, context có phải CUAS (transitory) không.
//!
//! S2: KHÔNG BAO GIỜ ghi nội dung gõ. Phím sinh ký tự chỉ ghi lớp `chr`; chỉ modifier
//! và phím điều khiển (Enter, Tab, mũi tên…) mới ghi mã VK.

use std::io::Write;
use std::sync::{Mutex, OnceLock};

fn sink() -> Option<&'static Mutex<std::fs::File>> {
    static SINK: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    SINK.get_or_init(|| {
        // Bật bằng biến môi trường, HOẶC bằng file cờ `%LOCALAPPDATA%/TextVN/tsf-trace.on` (khi cần
        // chẩn đoán process đã chạy sẵn như explorer/thanh tác vụ — không đặt được biến môi trường;
        // log ghi `%LOCALAPPDATA%\TextVN/tsf-trace.log`). Chỉ đọc lúc process nạp TIP lần đầu.
        let path = std::env::var_os("TEXTVN_TSF_TRACE").or_else(|| {
            let dir = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("TextVN");
            dir.join("tsf-trace.on")
                .is_file()
                .then(|| dir.join("tsf-trace.log").into_os_string())
        })?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    })
    .as_ref()
}

/// Nhật ký có bật không (để caller khỏi dựng chuỗi khi tắt).
pub fn enabled() -> bool {
    sink().is_some()
}

/// Ghi một dòng (`pid tid ms sự-kiện`). Không làm gì khi tắt.
pub fn event(tid: u32, args: std::fmt::Arguments<'_>) {
    let Some(file) = sink() else { return };
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() % 1_000_000)
        .unwrap_or(0);
    if let Ok(mut f) = file.lock() {
        let _ = writeln!(f, "{} {tid} {ms:06} {args}", std::process::id());
    }
}

#[cfg(windows)]
const SLOW_MS: u128 = 100; // hygiene-session: os (nguong ghi nhat ky chan doan, khong phai luat go)

/// Ghi việc `what` nếu chạy lâu trên luồng gõ của app (chỉ thời gian, G8). CI 2026-12-23 có một lần ô nhập đứng 5,3 s mà
/// nhật ký không cho biết đứng ở đâu.
#[cfg(windows)]
pub fn slow(tid: u32, what: &str, since: std::time::Instant) {
    let ms = since.elapsed().as_millis();
    if ms >= SLOW_MS {
        event(tid, format_args!("slow {what} {ms} ms"));
    }
}

#[cfg(windows)]
thread_local! {
    /// E261: tổng thời gian Windows giao chữ cho ứng dụng sau khi bộ gõ đã làm xong phần mình.
    static APP_TIME: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::ZERO) };
    static EDIT_DONE: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}

/// E261: sắp xin quyền sửa chữ.
#[cfg(windows)]
pub fn edit_start() {
    EDIT_DONE.with(|d| d.set(None));
}

/// E261: bộ gõ đã sửa xong; từ đây tới lúc Windows trả lời là việc của ứng dụng (vẽ lại, xử lý thông điệp).
#[cfg(windows)]
pub fn edit_done() {
    EDIT_DONE.with(|d| d.set(Some(std::time::Instant::now())));
}

/// E261: Windows đã trả lời.
#[cfg(windows)]
pub fn edit_returned() {
    if let Some(at) = EDIT_DONE.with(std::cell::Cell::take) {
        APP_TIME.with(|t| t.set(t.get() + at.elapsed()));
    }
}

/// Như [`slow`] cho cả thân hàm: ghi khi biến này ra khỏi phạm vi. Dùng ở các đường không phải phím (hẹn giờ, bảng nổi, bấm
/// chuột), để khi ứng dụng đứng hình thì biết có phải do bộ gõ hay không (E239).
#[cfg(windows)]
#[must_use = "biến phải sống tới hết việc cần đo"]
pub struct SlowScope {
    tid: u32,
    what: &'static str,
    since: std::time::Instant,
    app_before: std::time::Duration,
}

#[cfg(windows)]
pub fn slow_scope(tid: u32, what: &'static str) -> SlowScope {
    SlowScope {
        tid,
        what,
        since: std::time::Instant::now(),
        app_before: APP_TIME.with(std::cell::Cell::get),
    }
}

#[cfg(windows)]
impl Drop for SlowScope {
    fn drop(&mut self) {
        slow(self.tid, self.what, self.since);
        let app = APP_TIME.with(std::cell::Cell::get) - self.app_before;
        if app.as_millis() >= SLOW_MS {
            event(
                self.tid,
                format_args!("app-time {} {} ms", self.what, app.as_millis()),
            );
        }
    }
}

/// Nhãn VK an toàn để ghi: phím có thể sinh ký tự → `chr`, còn lại → `vkXX`.
pub fn vk_label(vk: u32) -> String {
    let produces_char = matches!(
        vk,
        0x20 | 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6F | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2
    );
    if produces_char {
        "chr".to_string()
    } else {
        format!("vk{vk:02X}")
    }
}

#[cfg(test)]
mod tests {
    use super::vk_label;

    #[test]
    fn character_keys_are_never_logged_by_code() {
        for vk in [
            0x20, 0x30, 0x39, 0x41, 0x5A, 0x60, 0x6F, 0xBA, 0xBC, 0xC0, 0xDB, 0xDE, 0xE2,
        ] {
            assert_eq!(vk_label(vk), "chr", "vk {vk:#x}");
        }
        assert_eq!(vk_label(0x0D), "vk0D");
        assert_eq!(vk_label(0x10), "vk10");
        assert_eq!(vk_label(0xA2), "vkA2");
        assert_eq!(vk_label(0x25), "vk25");
    }
}
