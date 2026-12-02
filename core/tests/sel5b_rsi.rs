// SPDX-License-Identifier: GPL-3.0-or-later
//! SEL-5b (G19a) — bộ đếm Dream RSI `sel_fixes`: số lỗi người dùng đã sửa qua kiểm tra vùng chọn
//! (SEL-1/SEL-5) đi qua drain `rsi_delta.sel_fixes` giống `accepts`/`chars_saved`.

use textvn_core::{Engine, EngineOptions};

fn engine() -> Engine {
    Engine::new(EngineOptions::default())
}

/// Lấy số nguyên của khoá `key` bên trong object `obj` của JSON drain (JSON phẳng, không phụ thuộc serde).
fn field(json: &str, obj: &str, key: &str) -> Option<u64> {
    let start = json.find(&format!("\"{obj}\":{{"))?;
    let body = &json[start..];
    let end = body.find('}')?;
    let body = &body[..end];
    let k = body.find(&format!("\"{key}\":"))? + key.len() + 3;
    body[k..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .ok()
}

/// Dương: ghi nhận ⇒ drain xuất delta; lượt sau chỉ xuất phần tăng thêm; tổng `rsi.sel_fixes` cộng dồn.
#[test]
fn sel5b_sel_fixes_qua_drain_duong() {
    let mut e = engine();
    e.note_sel_fixes(3);
    assert_eq!(e.dream_rsi_snapshot().sel_fixes, 3);
    let first = e.style_drain_json();
    assert_eq!(field(&first, "rsi_delta", "sel_fixes"), Some(3), "{first}");
    assert_eq!(field(&first, "rsi", "sel_fixes"), Some(3));
    e.note_sel_fixes(2);
    let second = e.style_drain_json();
    assert_eq!(
        field(&second, "rsi_delta", "sel_fixes"),
        Some(2),
        "{second}"
    );
    assert_eq!(field(&second, "rsi", "sel_fixes"), Some(5));
    // Không có gì mới ⇒ drain rỗng (không ghi đĩa vô ích).
    assert_eq!(e.style_drain_json(), "{}");
}

/// Âm: `n = 0` không tạo drain; drain chỉ có số (G8 — không có chữ người dùng).
#[test]
fn sel5b_sel_fixes_am_khong_tao_drain_va_khong_noi_dung() {
    let mut e = engine();
    e.note_sel_fixes(0);
    assert_eq!(e.dream_rsi_snapshot().sel_fixes, 0);
    assert_eq!(e.style_drain_json(), "{}");
    e.note_sel_fixes(1);
    let d = e.style_drain_json();
    assert!(
        !d.contains("\"word\":\"") && !d.contains("\"from\":\""),
        "{d}"
    );
    // sel_fixes không làm đổi savings_rate (bộ đếm riêng).
    assert_eq!(e.dream_rsi_snapshot().savings_rate_pct(), 0);
}

/// Biên: bão hoà ở u64::MAX (không panic); lỗi ghi nhận GIỮA peek và clear không bị mất.
#[test]
fn sel5b_sel_fixes_bien_bao_hoa_va_peek_clear() {
    let mut e = engine();
    e.note_sel_fixes(u64::MAX);
    e.note_sel_fixes(5);
    assert_eq!(e.dream_rsi_snapshot().sel_fixes, u64::MAX);

    let mut e = engine();
    e.note_sel_fixes(4);
    let peeked = e.style_peek_json();
    assert_eq!(field(&peeked, "rsi_delta", "sel_fixes"), Some(4));
    e.note_sel_fixes(1); // tới sau lượt peek, trước clear
    e.style_clear_pending();
    let next = e.style_drain_json();
    assert_eq!(field(&next, "rsi_delta", "sel_fixes"), Some(1), "{next}");
}
