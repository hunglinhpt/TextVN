// SPDX-License-Identifier: GPL-3.0-or-later
//! E210 (EMO-02): con lăn bảng Emoji — positive / negative / boundary.
use textvn_session::emoji::WheelRows;

#[test]
fn e210_p_mot_nac_hai_hang() {
    let mut w = WheelRows::default();
    assert_eq!(w.add(-120), 2);
    assert_eq!(w.add(120), -2);
    assert_eq!(w.add(-360), 6);
}

#[test]
fn e210_n_nac_nho_khong_nhay_hai_hang_moi_tin() {
    // Touchpad: 40 tin × 3 đơn vị = đúng một nấc ⇒ 2 hàng (bản cũ: 80 hàng).
    let mut w = WheelRows::default();
    let rows: i64 = (0..40).map(|_| w.add(-3)).sum();
    assert_eq!(rows, 2);
    assert_eq!(w.add(0), 0);
}

#[test]
fn e210_b_doi_chieu_va_nguong_mot_hang() {
    let mut w = WheelRows::default();
    assert_eq!(w.add(-59), 0);
    assert_eq!(w.add(-1), 1);
    assert_eq!(w.add(-59), 0);
    // Đổi chiều: phần dồn cũ không nuốt cú lăn mới.
    assert_eq!(w.add(60), -1);
    let mut m = WheelRows::default();
    assert!(m.add(i32::MIN) > 0);
    let _ = m.add(i32::MIN);
}
