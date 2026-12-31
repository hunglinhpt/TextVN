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
    /// E261: tổng thời gian một lượt sửa chữ nằm ngoài tay bộ gõ: Windows và ứng dụng chưa cho sửa, hoặc đang nhận chữ.
    static APP_TIME: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::ZERO) };
    static HANDED_OVER: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
    /// E268: độ sâu lồng nhau của [`HandOverGuard`] trên luồng hiện tại.
    static HAND_OVER_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// E261: bộ gõ giao việc cho Windows (xin quyền sửa chữ, hoặc đã sửa xong).
#[cfg(windows)]
pub fn hand_over() {
    HANDED_OVER.with(|d| {
        if d.get().is_none() {
            d.set(Some(std::time::Instant::now()));
        }
    });
}

/// E261: Windows trả việc lại cho bộ gõ (cho phép sửa, hoặc đã giao chữ xong).
#[cfg(windows)]
pub fn take_over() {
    if let Some(at) = HANDED_OVER.with(std::cell::Cell::take) {
        APP_TIME.with(|t| t.set(t.get() + at.elapsed()));
    }
}

/// E268: RAII guard đánh dấu khoảng thời gian luồng gõ nhường điều khiển đồng bộ cho Win32/DWM
/// (`CreateWindowExW`, `DwmSetWindowAttribute`, `SetWindowPos`, `ShowWindow`).
///
/// An toàn khi lồng nhau hoặc nằm trong một cặp `hand_over()` / `take_over()` thủ công có sẵn:
/// chỉ guard mở đầu một đợt nhường mới (`started == true`) mới chốt `take_over()` khi `Drop`.
#[cfg(windows)]
#[must_use = "guard phải sống suốt lời gọi Win32/DWM cần tách khỏi thời gian riêng của bộ gõ"]
pub struct HandOverGuard {
    started: bool,
}

#[cfg(windows)]
pub fn handed_over_scope() -> HandOverGuard {
    let already_handed = HANDED_OVER.with(|d| d.get().is_some());
    let depth = HAND_OVER_DEPTH.with(|c| {
        let cur = c.get();
        c.set(cur.saturating_add(1));
        cur
    });
    let started = depth == 0 && !already_handed;
    if started {
        HANDED_OVER.with(|d| d.set(Some(std::time::Instant::now())));
    }
    HandOverGuard { started }
}

#[cfg(windows)]
impl Drop for HandOverGuard {
    fn drop(&mut self) {
        HAND_OVER_DEPTH.with(|c| c.set(c.get().saturating_sub(1)));
        if self.started {
            take_over();
        }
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
impl SlowScope {
    /// Phần thời gian chờ ngoài bộ gõ (`APP_TIME`) đã tích luỹ kể từ khi mở scope này.
    #[must_use]
    pub fn app_elapsed(&self) -> std::time::Duration {
        APP_TIME
            .with(std::cell::Cell::get)
            .saturating_sub(self.app_before)
    }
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
        let app = self.app_elapsed();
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

    #[cfg(windows)]
    #[test]
    fn e268_handed_over_scope_accounts_nested_slow_scopes_without_double_counting_pnb() {
        use std::time::Duration;

        // Reset trạng thái đồng hồ thread-local của luồng test.
        let _ = super::HANDED_OVER.with(std::cell::Cell::take);

        // P + B1: `key` bọc `emoji-show`, bên trong có 2 tầng `handed_over_scope()` lồng nhau ngủ 30 ms.
        // Cả `emoji-show` và `key` đều phải nhận ~30 ms vào `app_elapsed` (không = 0, và không cộng đôi thành 60 ms).
        let outer = super::slow_scope(0, "key");
        {
            let inner = super::slow_scope(0, "emoji-show");
            {
                let _g1 = super::handed_over_scope();
                {
                    let _g2 = super::handed_over_scope();
                    std::thread::sleep(Duration::from_millis(30));
                }
            }
            let inner_app = inner.app_elapsed();
            assert!(
                inner_app >= Duration::from_millis(25) && inner_app < Duration::from_millis(58),
                "E268 (P/B1): inner slow_scope phải ghi nhận đúng 1 lần thời gian nhường OS (~30ms), thực tế: {inner_app:?}"
            );
        }
        let outer_app = outer.app_elapsed();
        assert!(
            outer_app >= Duration::from_millis(25) && outer_app < Duration::from_millis(58),
            "E268 (P): outer slow_scope cũng phải nhận đủ app_elapsed từ inner, thực tế: {outer_app:?}"
        );
        drop(outer);

        // N: Công việc riêng của bộ gõ (không bọc `handed_over_scope`) tuyệt đối KHÔNG được cộng vào `app_elapsed`.
        let pure_ime = super::slow_scope(0, "emoji-search");
        std::thread::sleep(Duration::from_millis(15));
        assert_eq!(
            pure_ime.app_elapsed(),
            Duration::ZERO,
            "E268 (N): việc riêng của bộ gõ không được trừ vào app-time"
        );
        drop(pure_ime);

        // B2: `handed_over_scope()` nằm trong một cặp `hand_over()` / `take_over()` thủ công có sẵn không làm đứt cặp ngoài.
        let manual_outer = super::slow_scope(0, "manual-edit");
        super::hand_over();
        std::thread::sleep(Duration::from_millis(15));
        {
            let _nested = super::handed_over_scope();
            std::thread::sleep(Duration::from_millis(15));
        }
        assert!(
            super::HANDED_OVER.with(|c| c.get().is_some()),
            "E268 (B2): drop guard con không được làm mất mốc hand_over thủ công bên ngoài"
        );
        super::take_over();
        assert!(
            manual_outer.app_elapsed() >= Duration::from_millis(25),
            "E268 (B2): cặp hand_over..take_over ngoài phải thu đủ tổng thời gian, thực tế: {:?}",
            manual_outer.app_elapsed()
        );
    }
}
