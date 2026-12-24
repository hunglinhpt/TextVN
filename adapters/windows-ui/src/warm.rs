// SPDX-License-Identifier: GPL-3.0-or-later
//! E223: làm nóng phần vẽ (`d2d1.dll`, `dwrite.dll`, font emoji) ngoài luồng gõ của ứng dụng.
//!
//! Lần đầu sau khi bật máy, ứng dụng 32-bit phải nạp bản 32-bit của các thư viện vẽ từ đĩa: CI đo 0,5 đến 1,7 giây.
//! Trước E223 việc này chạy ngay trong lần bấm phím nên ứng dụng đứng hình. Nay một luồng ngắn hạn làm, bảng hiện
//! ngay với khung trống rồi tự vẽ lại khi xong.

use crate::render::TileRenderer;
use crate::tiles::{TileKey, TileSpec};
use std::sync::{Condvar, Mutex, OnceLock, PoisonError};
use std::time::Duration;

/// Bảng chờ tối đa chừng này trước khi hiện khung trống: máy đã nóng thì xong trong khoảng này, không nháy.
pub const GRACE: Duration = Duration::from_millis(40);

/// Nhịp bảng đang mở hỏi lại xem phần vẽ đã xong chưa.
pub const POLL_MS: u32 = 15; // hygiene-session: os (nhip hoi lai cua so Win32 trong luc nap thu vien ve)

/// Một việc chạy đúng một lần ở luồng riêng; nơi gọi chờ có hạn.
#[derive(Default)]
struct Once {
    started: OnceLock<()>,
    done: Mutex<bool>,
    wake: Condvar,
}

/// Đánh dấu xong cả khi việc bị panic: bảng không kẹt mãi ở khung trống.
struct Finish(&'static Once);

impl Drop for Finish {
    fn drop(&mut self) {
        *self.0.done.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.0.wake.notify_all();
    }
}

impl Once {
    fn run(&'static self, grace: Duration, job: fn()) -> bool {
        self.started.get_or_init(|| {
            let spawned = std::thread::Builder::new()
                .name("textvn-warm".into())
                .spawn(move || {
                    let _finish = Finish(self);
                    job();
                });
            if spawned.is_err() {
                // Không tạo được luồng: nơi gọi tự nạp như trước.
                drop(Finish(self));
            }
        });
        let done = self.done.lock().unwrap_or_else(PoisonError::into_inner);
        *self
            .wake
            .wait_timeout_while(done, grace, |done| !*done)
            .unwrap_or_else(PoisonError::into_inner)
            .0
    }
}

/// Bắt đầu làm nóng nếu chưa, chờ tối đa `grace`. `true` = tạo tài nguyên vẽ trên luồng này không còn phải đợi đĩa.
pub fn warm(grace: Duration) -> bool {
    static WARM: OnceLock<Once> = OnceLock::new();
    WARM.get_or_init(Once::default).run(grace, || {
        // Dựng thử một ô: nạp thư viện, tìm font và giải mã hình màu đầu tiên.
        let key = TileKey::new(
            "\u{1F600}",
            TileSpec {
                font: 22,
                w: 35,
                h: 38,
            },
        );
        let _ = TileRenderer::new(96).and_then(|mut r| r.render(&key));
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Instant;

    fn leak() -> &'static Once {
        Box::leak(Box::default())
    }

    /// E223: việc nạp chậm không giữ luồng gọi quá hạn chờ; xong thì mọi lần gọi sau thấy ngay; chỉ chạy một lần.
    #[test]
    fn e223_nap_cham_khong_giu_luong_goi() {
        static RUNS: AtomicU32 = AtomicU32::new(0);
        fn slow() {
            RUNS.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(1500));
        }
        let once = leak();
        let t = Instant::now();
        assert!(!once.run(Duration::from_millis(20), slow));
        assert!(!once.run(Duration::ZERO, slow));
        assert!(t.elapsed() < Duration::from_millis(1000));
        assert!(once.run(Duration::from_secs(20), slow));
        assert!(once.run(Duration::ZERO, slow));
        assert_eq!(RUNS.load(Ordering::SeqCst), 1);
    }

    /// Máy đã nóng: xong trong hạn chờ thì trả lời luôn, bảng không qua bước khung trống.
    #[test]
    fn e223_nap_nhanh_xong_trong_han_cho() {
        assert!(leak().run(Duration::from_secs(20), || {}));
    }

    /// Việc nạp hỏng (panic) vẫn báo xong.
    #[test]
    fn e223_nap_hong_van_bao_xong() {
        assert!(leak().run(Duration::from_secs(20), || panic!("thu")));
    }

    /// Đường thật: thư viện vẽ nạp xong ở luồng riêng.
    #[test]
    fn e223_lam_nong_that() {
        assert!(warm(Duration::from_secs(60)));
        assert!(warm(Duration::ZERO));
    }
}
