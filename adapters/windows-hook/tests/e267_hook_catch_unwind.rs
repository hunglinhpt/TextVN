// SPDX-License-Identifier: GPL-3.0-or-later
//! E267 (#541) — Gate chống hồi quy S4: mọi Win32 callback (`extern "system" fn`) trong
//! `adapters/windows-hook` phải bọc `catch_unwind`, và mã chạy thật không được gọi
//! `.borrow()` / `.borrow_mut()` trần trên `RefCell` (dễ panic khi thông điệp Win32 tái nhập).

use std::path::{Path, PathBuf};

fn src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn prod_source(text: &str) -> &str {
    text.split("#[cfg(test)]")
        .next()
        .unwrap_or(text)
        .split("#[cfg(all(test")
        .next()
        .unwrap_or(text)
}

fn has_catch_unwind_near(lines: &[&str], start: usize) -> bool {
    let end = (start + 25).min(lines.len());
    lines[start..end].iter().any(|l| l.contains("catch_unwind"))
}

#[test]
fn e267_all_hook_win32_callbacks_guarded_and_no_panicking_refcell_borrow_pnb() {
    let dir = src_dir();
    let mut checked_callbacks = 0usize;
    let mut missing_unwind = Vec::new();
    let mut bare_borrows = Vec::new();

    for entry in std::fs::read_dir(&dir).expect("read adapters/windows-hook/src") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let content = std::fs::read_to_string(&path).expect("read rs");
        let prod = prod_source(&content);
        let lines: Vec<&str> = prod.lines().collect();

        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.contains("extern \"system\" fn") {
                checked_callbacks += 1;
                if !has_catch_unwind_near(&lines, i) {
                    missing_unwind.push(format!("{name}:{} `{trimmed}`", i + 1));
                }
            }
            if trimmed.contains(".borrow()") || trimmed.contains(".borrow_mut()") {
                bare_borrows.push(format!("{name}:{} `{trimmed}`", i + 1));
            }
        }
    }

    assert!(
        checked_callbacks >= 5,
        "E267: phải kiểm đủ >= 5 Win32 callback của windows-hook, thực tế: {checked_callbacks}"
    );
    assert!(
        missing_unwind.is_empty(),
        "E267: Win32 callback trong windows-hook thiếu `catch_unwind`: {missing_unwind:#?}"
    );
    assert!(
        bare_borrows.is_empty(),
        "E267: mã chạy thật của windows-hook còn gọi `.borrow()`/`.borrow_mut()` trần (dùng `try_borrow*`): {bare_borrows:#?}"
    );
}
