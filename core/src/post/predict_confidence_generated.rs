// SPDX-License-Identifier: GPL-3.0-or-later
//! PRED-1 — Ngưỡng & trọng số tin cậy cho chữ mờ (ghost text), sinh tự động từ
//! `cargo xtask gen-predict-confidence` (P0-9 §2 PRED-1, G22 — không hằng số tay rời rạc).
//!
//! Nguồn học: chỉ tập `corpus/dev/*.txt` (`eval-leak` cấm tuyệt đối `corpus/eval/`).
//! Đừng sửa tay tệp này — chạy lại `cargo xtask gen-predict-confidence`.

/// Ngưỡng tin cậy tối thiểu `[0..=1000]` để hiển thị chữ mờ (học từ `corpus/dev/`).
pub const PREDICT_MIN_CONFIDENCE: u16 = 530;

/// Độ phạt cho mỗi điểm `RejectionTable::penalty_for(...)` (RSI-5).
pub const REJECTION_PENALTY_STEP: u16 = 25;

/// Tham số đánh giá dùng lúc sinh `PREDICT_MIN_CONFIDENCE` trên dev (ghi provenance).
pub const PREDICT_LAMBDA_NUM: u64 = 1;
pub const PREDICT_LAMBDA_DEN: u64 = 3;
pub const DEV_TUNED_PRECISION_TENTHS: u64 = 420;
pub const DEV_TUNED_SAVED_KEYS: u64 = 431;
pub const DEV_TUNED_NOISE: u64 = 297;
