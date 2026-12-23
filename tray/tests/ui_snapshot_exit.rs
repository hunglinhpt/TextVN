// SPDX-License-Identifier: GPL-3.0-or-later
//! E211: tiến trình khay đã mở Bảng Emoji phải thoát bình thường, không sập khi huỷ đối tượng Direct2D.
#![cfg(windows)]

use std::process::Command;

#[test]
fn e211_mo_bang_emoji_roi_thoat_khong_sap() {
    let dir = std::env::temp_dir().join(format!("textvn-e211-{}", std::process::id()));
    let out = Command::new(env!("CARGO_BIN_EXE_TextVN"))
        .arg("--ui-snapshot")
        .arg(&dir)
        .output()
        .expect("chạy TextVN --ui-snapshot");
    let has_emoji = dir.join("emoji-group.bmp").exists();
    let _ = std::fs::remove_dir_all(&dir);
    if !has_emoji {
        eprintln!("BO QUA: phiên không có màn hình để mở bảng");
        return;
    }
    assert_eq!(
        out.status.code(),
        Some(0),
        "mã thoát {:x?}",
        out.status.code()
    );
}
