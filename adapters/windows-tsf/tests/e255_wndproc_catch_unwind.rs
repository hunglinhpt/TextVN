// SPDX-License-Identifier: GPL-3.0-or-later
//! E255 (#507) — Gate chống hồi quy: mọi Win32 callback (`extern "system" fn`) trong `windows-tsf`
//! (trừ điểm vào DLL `DllGetClassObject`/`DllCanUnloadNow` không gọi RefCell) đều phải bọc
//! `catch_unwind`, và các hàm vẽ / xử lý thông điệp của `emoji_picker.rs`, `overlay.rs`, `ghost.rs`,
//! `edit_session::drive_timer_proc` không được gọi `.borrow()` / `.borrow_mut()` dễ panic khi re-enter.

use std::path::Path;

fn src_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Cắt phần mã thật (bỏ `#[cfg(test)]` trở xuống).
fn prod_source(text: &str) -> &str {
    text.split("#[cfg(test)]")
        .next()
        .unwrap_or(text)
        .split("#[cfg(all(test")
        .next()
        .unwrap_or(text)
}

/// Kiểm tra trong đoạn thân hàm (tối đa 25 dòng đầu từ chữ ký) có `catch_unwind`.
fn has_catch_unwind_near(lines: &[&str], start: usize) -> bool {
    let end = (start + 25).min(lines.len());
    lines[start..end].iter().any(|l| l.contains("catch_unwind"))
}

/// E255 P/N/B: mọi Win32 WndProc / TimerProc / WinEventProc trong `windows-tsf` đều có `catch_unwind`,
/// và không có `.borrow()`/`.borrow_mut()` trần trong mã chạy thật của `overlay.rs`, `ghost.rs`, `emoji_picker.rs`.
#[test]
fn e255_all_win32_callbacks_guarded_by_catch_unwind_and_try_borrow_pnb() {
    let dir = src_dir();
    let mut checked_callbacks = 0usize;

    for entry in std::fs::read_dir(&dir).expect("read adapters/windows-tsf/src") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let content = std::fs::read_to_string(&path).expect("read rs");
        let prod = prod_source(&content);
        let lines: Vec<&str> = prod.lines().collect();

        for (i, line) in lines.iter().enumerate() {
            if line.contains("extern \"system\" fn") {
                checked_callbacks += 1;
                assert!(
                    has_catch_unwind_near(&lines, i),
                    "E255/E267: {name}:{} `{}` thiếu `catch_unwind` — panic thoát qua Win32/COM ABI sẽ làm sập ứng dụng chủ!",
                    i + 1,
                    line.trim()
                );
            }
        }
    }

    // P: phải kiểm được đủ >= 9 điểm vào extern "system" (7 callback Win32 + DllGetClassObject + DllCanUnloadNow).
    assert!(
        checked_callbacks >= 9,
        "E255/E267: chỉ thấy {checked_callbacks} hàm extern \"system\" (kỳ vọng >= 9)"
    );

    // N/B: trong mã chạy thật (ngoài test) của overlay.rs, ghost.rs, emoji_picker.rs không còn `.borrow()` / `.borrow_mut()` trần.
    for file in ["overlay.rs", "ghost.rs", "emoji_picker.rs"] {
        let content = std::fs::read_to_string(dir.join(file)).expect("read ui file");
        let prod = prod_source(&content);
        for (i, line) in prod.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            assert!(
                !trimmed.contains(".borrow()") && !trimmed.contains(".borrow_mut()"),
                "E255: {file}:{} còn gọi `.borrow()`/`.borrow_mut()` trần (dùng `try_borrow*` tránh panic re-entrant): {trimmed}",
                i + 1
            );
        }
    }
}

/// E269 (#543): xuất `DllGetClassObject` và `DllCanUnloadNow` qua tệp `.def` với cờ `PRIVATE`
/// để triệt tiêu cảnh báo MSVC `LNK4104` mà vẫn giữ nguyên bảng PE Export cho COM/TSF.
#[test]
fn e269_com_exports_use_private_def_without_pub_no_mangle() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let def_path = manifest_dir.join("exports.def");
    assert!(
        def_path.is_file(),
        "E269: thiếu tệp `adapters/windows-tsf/exports.def` khai báo PRIVATE COM exports"
    );
    let def_text = std::fs::read_to_string(&def_path).expect("read exports.def");
    assert!(
        def_text
            .lines()
            .any(|l| l.trim() == "DllGetClassObject PRIVATE"),
        "E269: exports.def phải có dòng `DllGetClassObject PRIVATE`"
    );
    assert!(
        def_text
            .lines()
            .any(|l| l.trim() == "DllCanUnloadNow PRIVATE"),
        "E269: exports.def phải có dòng `DllCanUnloadNow PRIVATE`"
    );
    let lib_rs = std::fs::read_to_string(manifest_dir.join("src/lib.rs")).expect("read src/lib.rs");
    assert!(
        !lib_rs.contains("pub unsafe extern \"system\" fn DllGetClassObject")
            && !lib_rs.contains("pub unsafe extern \"system\" fn DllCanUnloadNow"),
        "E269: không dùng `#[no_mangle] pub` cho DllGetClassObject/DllCanUnloadNow (sinh symbols.o thiếu PRIVATE gây LNK4104)"
    );
}

#[cfg(windows)]
fn locate_or_build_tsf_dll() -> std::path::PathBuf {
    // Tìm `textvn_win_tsf.dll` ở bất kỳ thư mục tổ tiên nào của test binary
    // (tương thích cả Cargo < 1.100 `target/<profile>/deps/` lẫn Cargo >= 1.100
    // `target/<profile>/build/<pkg>/<hash>/out/` và cả `target/<triple>/<profile>/`).
    let exe = std::env::current_exe().expect("current_exe");
    for anc in exe.ancestors().skip(1) {
        let cand = anc.join("textvn_win_tsf.dll");
        if cand.is_file() {
            return cand;
        }
        if anc.file_name().and_then(|n| n.to_str()) == Some("target") {
            break;
        }
    }

    // Runner CI sạch chạy `cargo test --workspace` chỉ dựng rlib mà chưa link cdylib:
    // dựng đúng cdylib `textvn-win-tsf` bằng `--message-format=json` để lấy đường dẫn `.dll` chuẩn.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = std::process::Command::new(cargo);
    cmd.args(["build", "--lib", "--message-format=json", "--manifest-path"])
        .arg(&manifest);
    // Nếu test chạy với `--target <triple>` (ví dụ `target/<triple>/debug/...`), giữ đúng target.
    if let Some(target_idx) = exe.components().position(|c| c.as_os_str() == "target") {
        if let Some(next) = exe.components().nth(target_idx + 1) {
            let s = next.as_os_str().to_string_lossy();
            if s.contains('-') && s.matches('-').count() >= 2 {
                cmd.args(["--target", &s]);
            }
        }
    }
    let out = cmd.output().expect("chạy cargo build --lib textvn-win-tsf");
    assert!(
        out.status.success(),
        "E269: `cargo build --lib textvn-win-tsf` thất bại: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in stdout.lines() {
        if !line.contains("\"compiler-artifact\"") || !line.contains("textvn_win_tsf.dll") {
            continue;
        }
        if let Some(pos) = line.find("textvn_win_tsf.dll") {
            let before = &line[..pos];
            if let Some(q) = before.rfind('"') {
                let raw = &line[q + 1..pos + "textvn_win_tsf.dll".len()];
                let unescaped = raw.replace("\\\\", "\\");
                let p = std::path::PathBuf::from(unescaped);
                if p.is_file() {
                    return p;
                }
            }
        }
    }
    panic!("E269: không tìm thấy đường dẫn `textvn_win_tsf.dll` trong output của cargo build");
}

#[cfg(windows)]
#[test]
fn e269_built_tsf_dll_exports_callable_com_entrypoints() {
    use windows::core::{s, PCWSTR};
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    let dll_path = locate_or_build_tsf_dll();
    assert!(
        dll_path.is_file(),
        "E269: không tìm thấy `{}` để kiểm tra bảng PE Export",
        dll_path.display()
    );
    let wide: Vec<u16> = dll_path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let hmod = LoadLibraryW(PCWSTR(wide.as_ptr())).expect("LoadLibraryW textvn_win_tsf.dll");
        let get_cls = GetProcAddress(hmod, s!("DllGetClassObject"));
        let can_unload = GetProcAddress(hmod, s!("DllCanUnloadNow"));
        assert!(
            get_cls.is_some(),
            "E269: textvn_win_tsf.dll mất export `DllGetClassObject`!"
        );
        assert!(
            can_unload.is_some(),
            "E269: textvn_win_tsf.dll mất export `DllCanUnloadNow`!"
        );
        type DllCanUnloadNowFn = unsafe extern "system" fn() -> i32;
        let f: DllCanUnloadNowFn = std::mem::transmute(can_unload.unwrap());
        let hr = f();
        assert!(
            hr == 0 || hr == 1,
            "E269: DllCanUnloadNow phải trả S_OK (0) hoặc S_FALSE (1), thực tế: {hr:#x}"
        );
        let _ = FreeLibrary(hmod);
    }
}
