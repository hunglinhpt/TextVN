// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB lô 5 — E119: hồ sơ học (G19/P7) chỉ nhận cặp sửa hợp lệ: cụm 2–32 ký tự **đã trim**, chữ/dấu cách/`-`/`'`, ≤ 4 từ.
//! Lỗi gốc: session chuyển đuôi câu có dấu cách đầu/cuối ⇒ core âm thầm bỏ cặp. Ở đây khoá luật ở tầng core:
//! dương (cặp hợp lệ vào hồ sơ), âm (rỗng/dấu cách thừa/ký tự lạ/trùng/tắt học), biên (độ dài 1/2/32/33, 4/5 từ, lặp cùng cặp).

use textvn_core::{Engine, EngineOptions, Method};

fn engine(learning: bool) -> Engine {
    Engine::new(EngineOptions {
        method: Method::Telex,
        style_learning_enabled: learning,
        ..Default::default()
    })
}

/// Số cặp sửa đang chờ ghi (đếm `"from":` trong bản xem trước) — không xoá hàng chờ.
fn pairs(e: &Engine) -> usize {
    e.style_peek_json().matches("\"from\":").count()
}

#[test]
fn e119_duong_cap_hop_le_vao_ho_so() {
    let mut e = engine(true);
    e.style_note_correction("xử dụng", "sử dụng");
    assert_eq!(pairs(&e), 1);
    let j = e.style_peek_json();
    assert!(j.contains("sử dụng"), "{j}");
}

#[test]
fn e119_am_dau_cach_thua_ky_tu_la_trung_va_tat_hoc() {
    // Dấu cách đầu/cuối (đúng lỗi E119) ⇒ bị từ chối; hai dấu cách liền; rỗng.
    for (from, to) in [
        (" xử dụng", "sử dụng"),
        ("xử dụng ", "sử dụng"),
        ("xử  dụng", "sử dụng"),
        ("xử dụng", " sử dụng"),
        ("", "sử dụng"),
        ("xử dụng", ""),
        ("xử dụng", "sử dụng!"),
        ("xử 1 dụng", "sử dụng"),
    ] {
        let mut e = engine(true);
        e.style_note_correction(from, to);
        assert_eq!(pairs(&e), 0, "({from:?} → {to:?}) phải bị bỏ");
    }
    // Trùng nhau (kể cả chỉ khác hoa/thường) ⇒ không phải lỗi sửa.
    let mut e = engine(true);
    e.style_note_correction("sử dụng", "Sử Dụng");
    assert_eq!(pairs(&e), 0);
    // Tắt học (G8 opt-in) ⇒ không ghi gì.
    let mut off = engine(false);
    off.style_note_correction("xử dụng", "sử dụng");
    assert_eq!(pairs(&off), 0);
}

#[test]
fn e119_bien_do_dai_va_so_tu() {
    // Độ dài: 1 ⇒ bỏ; 2 ⇒ nhận; 32 ⇒ nhận; 33 ⇒ bỏ (chặn đoạn văn).
    let to = "sử dụng";
    for (n, ok) in [(1usize, false), (2, true), (32, true), (33, false)] {
        let from = "a".repeat(n);
        let mut e = engine(true);
        // `from` ASCII phải là từ có hình dạng thật — dùng chữ có dấu để vượt bộ lọc ASCII-rác.
        let from = from.replace('a', "ả");
        e.style_note_correction(&from, to);
        assert_eq!(pairs(&e), usize::from(ok), "độ dài {n}");
    }
    // Số từ: 4 từ ngắn ⇒ nhận; 5 từ ⇒ bỏ.
    let mut e = engine(true);
    e.style_note_correction("ả ả ả ả", "sử dụng");
    assert_eq!(pairs(&e), 1, "4 từ");
    let mut e = engine(true);
    e.style_note_correction("ả ả ả ả ả", "sử dụng");
    assert_eq!(pairs(&e), 0, "5 từ");
}

#[test]
fn e119_bien_lap_cung_cap_khong_nhan_ban() {
    let mut e = engine(true);
    for _ in 0..3 {
        e.style_note_correction("xử dụng", "sử dụng");
    }
    assert_eq!(pairs(&e), 1, "lặp cùng cặp không nhân bản");
}
