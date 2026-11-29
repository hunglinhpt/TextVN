// SPDX-License-Identifier: GPL-3.0-or-later
//! LOOP-1 phần 1 — hàng đợi đường chậm `textvn_session::idle` (P0-8 §7): thế hệ + huỷ khi có đầu vào mới,
//! ngân sách theo chi phí khai báo, FIFO tất định, gộp theo khoá, trần hàng đợi.

use textvn_session::idle::{Generation, IdleJob, IdleQueue, Lifetime, PollOutcome, IDLE_QUEUE_CAP};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Job {
    /// Kiểm câu trợ lý cho văn bản lúc xếp (phụ thuộc đầu vào).
    Check(&'static str),
    /// Hợp nhất hồ sơ (không phụ thuộc văn bản).
    Consolidate,
    /// Việc nặng — vượt ngân sách nhỏ.
    Heavy,
    /// Việc đánh số để thử trần.
    N(u32),
}

impl IdleJob for Job {
    fn cost_us(&self) -> u32 {
        match self {
            Job::Check(_) => 300,
            Job::Consolidate => 200,
            Job::Heavy => 5_000,
            Job::N(_) => 10,
        }
    }
    fn key(&self) -> u32 {
        match self {
            Job::Check(_) => 1,
            Job::Consolidate => 2,
            Job::Heavy => 3,
            Job::N(i) => 100 + i,
        }
    }
}

fn drain(q: &mut IdleQueue<Job>, budget: u32) -> (Vec<Job>, PollOutcome) {
    let mut ran = Vec::new();
    let out = q.poll(budget, |j, _| ran.push(j));
    (ran, out)
}

#[test]
fn loop1_dau_vao_moi_huy_viec_phu_thuoc_van_ban_giu_viec_ben_vung() {
    let mut q = IdleQueue::new();
    assert!(q.schedule(Job::Check("xin chao"), Lifetime::UntilInput));
    assert!(q.schedule(Job::Consolidate, Lifetime::Persistent));
    let g0 = q.generation();
    let g1 = q.bump();
    assert_eq!(g1, Generation(g0.0 + 1));
    assert_eq!(q.pending(), 1, "kiểm câu của văn bản cũ phải bị huỷ");
    let (ran, out) = drain(&mut q, 10_000);
    assert_eq!(ran, vec![Job::Consolidate]);
    assert_eq!(
        out,
        PollOutcome {
            ran: 1,
            used_us: 200,
            more: false
        }
    );
    assert_eq!(q.stats().cancelled, 1);
}

#[test]
fn loop1_ngan_sach_theo_chi_phi_khai_bao_hoan_khong_bo() {
    let mut q = IdleQueue::new();
    q.schedule(Job::Check("a"), Lifetime::UntilInput);
    q.schedule(Job::Heavy, Lifetime::Persistent);
    q.schedule(Job::Consolidate, Lifetime::Persistent);
    // 400 µs: chạy kiểm câu (300), việc nặng (5000) vượt ⇒ dừng, giữ FIFO (không nhảy cóc lên Consolidate).
    let (ran, out) = drain(&mut q, 400);
    assert_eq!(ran, vec![Job::Check("a")]);
    assert_eq!(
        out,
        PollOutcome {
            ran: 1,
            used_us: 300,
            more: true
        }
    );
    assert_eq!(q.stats().deferred, 1);
    // Ngân sách nhỏ hơn việc đầu ⇒ không chạy gì, việc vẫn còn.
    let (ran, out) = drain(&mut q, 100);
    assert!(ran.is_empty());
    assert!(out.more);
    assert_eq!(q.pending(), 2);
    // Đủ ngân sách ⇒ chạy hết theo thứ tự.
    let (ran, out) = drain(&mut q, 6_000);
    assert_eq!(ran, vec![Job::Heavy, Job::Consolidate]);
    assert_eq!(
        out,
        PollOutcome {
            ran: 2,
            used_us: 5_200,
            more: false
        }
    );
}

#[test]
fn loop1_xep_trung_khoa_thay_tai_cho_giu_thu_tu() {
    let mut q = IdleQueue::new();
    q.schedule(Job::Check("cu"), Lifetime::UntilInput);
    q.schedule(Job::Consolidate, Lifetime::Persistent);
    q.schedule(Job::Check("moi"), Lifetime::UntilInput);
    assert_eq!(q.pending(), 2);
    let (ran, _) = drain(&mut q, 10_000);
    assert_eq!(
        ran,
        vec![Job::Check("moi"), Job::Consolidate],
        "chỉ kết quả cho văn bản MỚI"
    );
    assert_eq!(q.stats().replaced, 1);
}

#[test]
fn loop1_tran_hang_doi_tu_choi_viec_moi() {
    let mut q = IdleQueue::new();
    for i in 0..IDLE_QUEUE_CAP as u32 {
        assert!(q.schedule(Job::N(i), Lifetime::Persistent));
    }
    assert!(!q.schedule(Job::N(999), Lifetime::Persistent));
    assert_eq!(q.stats().dropped_full, 1);
    // Trùng khoá vẫn thay được khi đầy (không tăng số việc).
    assert!(q.schedule(Job::N(0), Lifetime::Persistent));
    assert_eq!(q.pending(), IDLE_QUEUE_CAP);
}

#[test]
fn loop1_poll_truyen_the_he_hien_tai_va_clear_huy_het() {
    let mut q = IdleQueue::new();
    q.bump();
    q.bump();
    q.schedule(Job::Consolidate, Lifetime::Persistent);
    let mut seen = None;
    q.poll(1_000, |_, g| seen = Some(g));
    assert_eq!(seen, Some(Generation(2)));
    q.schedule(Job::Check("x"), Lifetime::UntilInput);
    q.schedule(Job::Consolidate, Lifetime::Persistent);
    q.clear();
    assert_eq!(q.pending(), 0);
    assert_eq!(q.stats().cancelled, 2);
}

#[test]
fn loop1_tat_dinh_cung_chuoi_thao_tac_cung_ket_qua() {
    let script = |q: &mut IdleQueue<Job>| {
        let mut log = Vec::new();
        q.schedule(Job::Check("a"), Lifetime::UntilInput);
        q.schedule(Job::Heavy, Lifetime::Persistent);
        log.extend(drain(q, 350).0);
        q.bump();
        q.schedule(Job::Consolidate, Lifetime::Persistent);
        log.extend(drain(q, 10_000).0);
        (log, q.stats())
    };
    let a = script(&mut IdleQueue::new());
    let b = script(&mut IdleQueue::new());
    assert_eq!(a, b);
    assert_eq!(a.0, vec![Job::Check("a"), Job::Heavy, Job::Consolidate]);
}
