// SPDX-License-Identifier: GPL-3.0-or-later
//! R2-154 — mã chạy ngoài luồng phím (timer, chuột, IPC) phải xin edit session thật: không có edit cookie giả
//! `ec: u32 = 0` trong mã nguồn TSF (`GetSelection`/`GetText` với cookie 0 luôn lỗi ⇒ popup im lặng biến mất).
//! SF-23b-2: lịch idle 1 s của mã cũ (`panel_idle`) đã gỡ — session hẹn timer `TIMER_IDLE` (luật `idle_arms` một
//! nguồn, test ở `session/tests/assist.rs` + `session/tests/idle_matrix.rs`), TSF nhảy timer qua `DriveTimerSession`.

/// Timer/click không có edit cookie. Gọi hàm TSF cần `ec` với `0` biên dịch được nhưng mọi
/// `GetSelection`/`GetText` đều lỗi — popup im lặng biến mất (R2-154). Mã chạy ngoài luồng
/// phím phải xin session (`request_sync_or_async`).
#[test]
fn khong_co_edit_cookie_gia_trong_ma_nguon() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut scanned = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (i, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            assert!(
                !code.contains("ec: u32 = 0"),
                "{}:{} — edit cookie giả `0`: xin session thay vì gọi thẳng",
                path.display(),
                i + 1
            );
        }
        scanned += 1;
    }
    assert!(scanned > 10);
}
