// SPDX-License-Identifier: GPL-3.0-or-later
//! LOOP-1 (P0-8 §7) — đường chậm hợp tác của session: **hai tốc độ**.
//!
//! - Đường nhanh = [`crate::Session::event`]: biến đổi + dự đoán rẻ, ngân sách cứng (p99 ≤ `ime_key` p99 + 10 µs).
//! - Đường chậm = hàng đợi này: việc tốn kém (kiểm câu trợ lý, chấm lại ứng viên, hợp nhất hồ sơ "giấc mơ")
//!   chỉ chạy khi adapter gọi `poll_idle(budget_us)` lúc rảnh/timer.
//!
//! Luật (P0-6 §0: session không I/O, không thread, không đồng hồ):
//! - Mỗi việc mang **số thế hệ** lúc được xếp. Sự kiện đầu vào mới (phím, caret, focus, reset) gọi
//!   [`IdleQueue::bump`] ⇒ thế hệ tăng và mọi việc [`Lifetime::UntilInput`] bị huỷ ngay — kết quả cũ không
//!   bao giờ được áp lên văn bản đã đổi. `bump` trên hàng đợi rỗng là O(1) (đường nhanh không chậm thêm).
//! - Ngân sách tính bằng **chi phí khai báo** của từng việc ([`IdleJob::cost_us`]) thay cho đồng hồ — tất định,
//!   kiểm được; bench/gate đo chi phí thật của từng loại việc phải ≤ mức khai báo.
//! - FIFO; xếp việc trùng khoá ([`IdleJob::key`]) thì THAY việc cũ tại chỗ (vd. kiểm câu lại sau phím mới);
//!   hàng đợi có trần [`IDLE_QUEUE_CAP`] — đầy thì từ chối việc mới (đếm vào [`IdleStats::dropped_full`]).
//! - Việc có chi phí vượt ngân sách lượt poll này được HOÃN (không bỏ) — adapter phải cấp ngân sách ≥ chi phí
//!   lớn nhất đã khai báo.

use std::collections::VecDeque;

/// Trần số việc chờ trong hàng đợi đường chậm.
pub const IDLE_QUEUE_CAP: usize = 16;

/// Số thế hệ của đầu vào: tăng mỗi khi có sự kiện làm đổi văn bản/ngữ cảnh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Generation(pub u64);

/// Việc sống tới đâu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifetime {
    /// Huỷ khi có đầu vào mới (kết quả phụ thuộc văn bản lúc xếp — vd. kiểm câu, chấm lại chữ mờ).
    UntilInput,
    /// Không phụ thuộc văn bản đang gõ (vd. hợp nhất hồ sơ cá nhân) — chỉ huỷ bằng [`IdleQueue::clear`].
    Persistent,
}

/// Một loại việc đường chậm.
pub trait IdleJob {
    /// Chi phí khai báo (µs) — trần thời gian thật của MỘT lần chạy việc này (gate đo đối chiếu).
    fn cost_us(&self) -> u32;
    /// Khoá gộp: xếp việc cùng khoá thì thay việc đang chờ.
    fn key(&self) -> u32;
}

/// Bộ đếm của hàng đợi (G8: chỉ số đếm, không nội dung).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IdleStats {
    /// Số lần xếp việc thành công (kể cả thay việc cùng khoá).
    pub scheduled: u64,
    /// Số việc đã chạy.
    pub ran: u64,
    /// Số việc bị huỷ vì đầu vào mới hoặc `clear`.
    pub cancelled: u64,
    /// Số việc bị thay bởi việc cùng khoá.
    pub replaced: u64,
    /// Số việc bị từ chối vì hàng đợi đầy.
    pub dropped_full: u64,
    /// Số lượt poll phải dừng vì việc kế tiếp vượt ngân sách còn lại.
    pub deferred: u64,
}

/// Kết quả một lượt [`IdleQueue::poll`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PollOutcome {
    /// Số việc đã chạy trong lượt.
    pub ran: u32,
    /// Tổng chi phí khai báo đã dùng (µs).
    pub used_us: u32,
    /// Còn việc chờ sau lượt này (adapter nên hẹn lượt poll kế).
    pub more: bool,
}

#[derive(Debug, Clone)]
struct Entry<J> {
    job: J,
    lifetime: Lifetime,
}

/// Hàng đợi việc đường chậm của MỘT session.
#[derive(Debug, Clone)]
pub struct IdleQueue<J> {
    generation: Generation,
    jobs: VecDeque<Entry<J>>,
    stats: IdleStats,
}

impl<J> Default for IdleQueue<J> {
    fn default() -> Self {
        Self {
            generation: Generation::default(),
            jobs: VecDeque::new(),
            stats: IdleStats::default(),
        }
    }
}

impl<J: IdleJob> IdleQueue<J> {
    /// Hàng đợi rỗng (0 cấp phát cho tới việc đầu tiên).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Thế hệ đầu vào hiện tại.
    #[must_use]
    pub fn generation(&self) -> Generation {
        self.generation
    }

    /// Số việc đang chờ.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.jobs.len()
    }

    /// Bộ đếm.
    #[must_use]
    pub fn stats(&self) -> IdleStats {
        self.stats
    }

    /// Đầu vào mới (đường nhanh): thế hệ +1, huỷ mọi việc [`Lifetime::UntilInput`]. O(1) khi rỗng.
    pub fn bump(&mut self) -> Generation {
        self.generation = Generation(self.generation.0.wrapping_add(1));
        if !self.jobs.is_empty() {
            let before = self.jobs.len();
            self.jobs.retain(|e| e.lifetime == Lifetime::Persistent);
            self.stats.cancelled += (before - self.jobs.len()) as u64;
        }
        self.generation
    }

    /// Xếp việc. Trùng khoá ⇒ thay việc đang chờ tại chỗ (giữ vị trí FIFO); đầy ⇒ `false`.
    pub fn schedule(&mut self, job: J, lifetime: Lifetime) -> bool {
        let key = job.key();
        if let Some(e) = self.jobs.iter_mut().find(|e| e.job.key() == key) {
            *e = Entry { job, lifetime };
            self.stats.replaced += 1;
            self.stats.scheduled += 1;
            return true;
        }
        if self.jobs.len() >= IDLE_QUEUE_CAP {
            self.stats.dropped_full += 1;
            return false;
        }
        self.jobs.push_back(Entry { job, lifetime });
        self.stats.scheduled += 1;
        true
    }

    /// Huỷ mọi việc (focus out, đổi ô nhập).
    pub fn clear(&mut self) {
        self.stats.cancelled += self.jobs.len() as u64;
        self.jobs.clear();
    }

    /// Chạy việc theo FIFO trong `budget_us` (tổng chi phí khai báo). `run` nhận từng việc đã lấy khỏi hàng
    /// đợi cùng thế hệ hiện tại (để kết quả mang theo — caller bỏ kết quả nếu thế hệ đổi giữa chừng).
    pub fn poll(&mut self, budget_us: u32, mut run: impl FnMut(J, Generation)) -> PollOutcome {
        let mut out = PollOutcome::default();
        while let Some(front) = self.jobs.front() {
            let cost = front.job.cost_us();
            if out.used_us.saturating_add(cost) > budget_us {
                self.stats.deferred += 1;
                break;
            }
            let Some(e) = self.jobs.pop_front() else {
                break;
            };
            out.used_us = out.used_us.saturating_add(cost);
            out.ran += 1;
            self.stats.ran += 1;
            run(e.job, self.generation);
        }
        out.more = !self.jobs.is_empty();
        out
    }
}
