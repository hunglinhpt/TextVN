// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-106: chụp ảnh giao diện tray để REVIEW BẰNG MẮT (`TextVN.exe --ui-snapshot <thư mục>`).
//!
//! Lỗi 0.2.105 (nút mất chữ, cửa sổ "Gõ tắt & Từ điển" trống, ô gợi ý emoji bị che, khung chi tiết
//! cắt chữ) lọt qua review vì không ai NHÌN giao diện. Lệnh này mở Bảng điều khiển, cửa sổ
//! "Gõ tắt & Từ điển" (2 tab) và Bảng Emoji đầy đủ với cấu hình TẠM (không đụng cấu hình người
//! dùng, không mở pipe IPC, không cần tắt tray đang chạy), chụp từng cửa sổ ra `.bmp` rồi thoát.
//! G8: không đọc/ghi chữ người dùng — cấu hình tạm chỉ có giá trị mặc định.

use std::path::Path;

#[cfg(windows)]
mod win {
    use super::*;
    use windows::core::{s, w};
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::Graphics::Dwm::DWMWA_EXTENDED_FRAME_BOUNDS;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
        ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HDC,
    };
    use windows::Win32::System::LibraryLoader::{
        GetModuleHandleW, GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetWindowRect, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
    };

    /// Bơm message ~`ms` mili-giây để cửa sổ vẽ xong.
    pub fn pump(ms: u64) {
        let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        let mut msg = MSG::default();
        while std::time::Instant::now() < until {
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// `PrintWindow` nạp động (E66 — không thêm feature crate); `PW_RENDERFULLCONTENT` = 2 chụp cả
    /// nội dung Direct2D/DWM của cửa sổ dù bị che.
    fn print_window(hwnd: HWND, hdc: HDC) -> bool {
        type FnType = unsafe extern "system" fn(HWND, HDC, u32) -> i32;
        static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
        let f = *FN.get_or_init(|| unsafe {
            let h = GetModuleHandleW(w!("user32.dll")).ok()?;
            let p = GetProcAddress(h, s!("PrintWindow"))?;
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                FnType,
            >(p))
        });
        f.is_some_and(|call| unsafe { call(hwnd, hdc, 2) } != 0)
    }

    /// Tâm cửa sổ (toạ độ màn hình) — neo Bảng Emoji cùng màn hình với Bảng điều khiển.
    pub fn center(hwnd: HWND) -> (i32, i32) {
        let mut rc = RECT::default();
        let _ = unsafe { GetWindowRect(hwnd, &mut rc) };
        ((rc.left + rc.right) / 2, (rc.top + rc.bottom) / 2)
    }

    /// Chụp một cửa sổ (cả khung) ra BMP 32 bpp.
    pub fn capture(hwnd: HWND, path: &Path) -> Result<(u32, u32), String> {
        if hwnd.0.is_null() {
            return Err("không có cửa sổ".into());
        }
        let mut rc = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut rc) }.map_err(|e| format!("GetWindowRect: {e}"))?;
        let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
        if w <= 0 || h <= 0 {
            return Err("cửa sổ rỗng".into());
        }
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        unsafe {
            let screen = GetDC(None);
            let mem = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(mem, bmp.into());
            let ok = print_window(hwnd, mem);
            let mut bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            SelectObject(mem, old);
            let lines = GetDIBits(
                mem,
                bmp,
                0,
                h as u32,
                Some(pixels.as_mut_ptr() as *mut core::ffi::c_void),
                &mut bi,
                DIB_RGB_COLORS,
            );
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            if !ok || lines == 0 {
                return Err("PrintWindow/GetDIBits thất bại".into());
            }
        }
        let (vw, vh, pixels) = crop_to_visible(hwnd, rc, pixels);
        write_bmp(path, vw, vh, &pixels).map_err(|e| e.to_string())?;
        Ok((vw, vh))
    }

    /// `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)` nạp lười từ System32 (E66: `TextVN.exe` không
    /// được liên kết tĩnh `dwmapi.dll`).
    fn dwm_frame_bounds(hwnd: HWND, out: &mut RECT) -> bool {
        type FnType = unsafe extern "system" fn(HWND, u32, *mut core::ffi::c_void, u32) -> i32;
        static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
        let Some(f) = *FN.get_or_init(|| unsafe {
            let h = LoadLibraryExW(w!("dwmapi.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let p = GetProcAddress(h, s!("DwmGetWindowAttribute"))?;
            Some(std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                FnType,
            >(p))
        }) else {
            return false;
        };
        let hr = unsafe {
            f(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS.0 as u32,
                (out as *mut RECT).cast(),
                std::mem::size_of::<RECT>() as u32,
            )
        };
        hr >= 0
    }

    /// Bỏ viền vô hình (resize border) của cửa sổ có khung: `PrintWindow` vẽ nó thành dải đen ở mép ảnh
    /// (ảnh tài liệu). Cùng cách với `adapters/windows-tsf/examples/doc_snapshot.rs`.
    fn crop_to_visible(hwnd: HWND, rc: RECT, px: Vec<u8>) -> (u32, u32, Vec<u8>) {
        let (w, h) = ((rc.right - rc.left) as u32, (rc.bottom - rc.top) as u32);
        let mut vis = RECT::default();
        let got = dwm_frame_bounds(hwnd, &mut vis);
        let inside = vis.left >= rc.left
            && vis.top >= rc.top
            && vis.right <= rc.right
            && vis.bottom <= rc.bottom
            && vis.right > vis.left
            && vis.bottom > vis.top;
        if !got || !inside || vis == rc {
            return (w, h, px);
        }
        let sw = w as usize;
        let (vw, vh) = (
            (vis.right - vis.left) as usize,
            (vis.bottom - vis.top) as usize,
        );
        let (ox, oy) = ((vis.left - rc.left) as usize, (vis.top - rc.top) as usize);
        let mut out = Vec::with_capacity(vw * vh * 4);
        for y in 0..vh {
            let s = ((oy + y) * sw + ox) * 4;
            out.extend_from_slice(&px[s..s + vw * 4]);
        }
        (vw as u32, vh as u32, out)
    }
}

/// Ghi BMP 32 bpp top-down (BGRA) — định dạng tối thiểu, không thêm crate.
pub fn write_bmp(path: &Path, w: u32, h: u32, bgra: &[u8]) -> std::io::Result<()> {
    let data = (w * h * 4) as usize;
    if bgra.len() < data {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "thiếu dữ liệu ảnh",
        ));
    }
    let mut out = Vec::with_capacity(54 + data);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(54 + data as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&[0u8; 24]); // BI_RGB, kích thước, độ phân giải, bảng màu
    out.extend_from_slice(&bgra[..data]);
    std::fs::write(path, out)
}

/// Chạy chế độ chụp: trả mã thoát (0 = đủ ảnh). In mỗi ảnh một dòng `ok <tệp> <rộng>x<cao>`.
pub fn run(out_dir: &Path) -> i32 {
    #[cfg(windows)]
    {
        let _ = std::fs::create_dir_all(out_dir);
        let cfg_dir =
            std::env::temp_dir().join(format!("textvn-ui-snapshot-{}", std::process::id()));
        let svc = crate::svc::SvcManager::new(Some(cfg_dir.clone()));
        let ipc = crate::ipc_server::IpcServer::new(svc.clone());
        let mut shots: Vec<(String, windows::Win32::Foundation::HWND)> = Vec::new();
        crate::settings_dialog::show_settings_dialog(svc, ipc);
        win::pump(600);
        let main = crate::settings_dialog::snapshot_settings_hwnd();
        shots.push(("settings".into(), main));
        let words = crate::settings_dialog::snapshot_open_words(main);
        win::pump(500);
        shots.push(("words-tab0-macros".into(), words));
        let mut failed = 0;
        let mut save = |name: &str, hwnd| {
            let path: std::path::PathBuf = out_dir.join(format!("{name}.bmp"));
            match win::capture(hwnd, &path) {
                Ok((w, h)) => println!("ok {} {w}x{h}", path.display()),
                Err(e) => {
                    println!("FAIL {name}: {e}");
                    failed += 1;
                }
            }
        };
        for (name, hwnd) in &shots {
            save(name, *hwnd);
        }
        crate::settings_dialog::snapshot_words_select_tab(words, 1);
        win::pump(400);
        save("words-tab1-english", words);
        let (cx, cy) = win::center(main);
        crate::emoji_popup::snapshot_open_browser_at(cx, cy);
        win::pump(700);
        if let Some(h) = crate::emoji_popup::snapshot_popup_hwnd() {
            save("emoji-browser", h);
            // Trang đầy của một nhóm (E210: mọi ô phải đã dựng xong).
            crate::emoji_popup::snapshot_select_tab(1);
            // EMO-03: →, ↓ đi đúng đường của bộ dò phím ⇒ ảnh có khung ô đang chọn.
            for vk in [0x27, 0x28] {
                crate::emoji_popup::panel_key(vk, true, 0);
                crate::emoji_popup::panel_key(vk, false, 0);
            }
            win::pump(1500);
            save("emoji-group", h);
        } else {
            println!("FAIL emoji-browser: không mở được");
            failed += 1;
        }
        // Giữ cửa sổ mở thêm N ms để công cụ đọc cây trợ năng (UIA, vd `agent-desktop snapshot`)
        // kiểm tra nhãn/trạng thái thật — `TEXTVN_UI_SNAPSHOT_HOLD_MS`, mặc định 0, tối đa 10 phút.
        let hold = std::env::var("TEXTVN_UI_SNAPSHOT_HOLD_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
            .min(600_000);
        if hold > 0 {
            win::pump(hold);
        }
        crate::emoji_popup::release_tray_emoji_popup();
        let _ = std::fs::remove_dir_all(&cfg_dir);
        i32::from(failed > 0)
    }
    #[cfg(not(windows))]
    {
        let _ = out_dir;
        eprintln!("--ui-snapshot chỉ có trên Windows");
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_bmp_header_dung_va_tu_choi_thieu_du_lieu() {
        let dir = std::env::temp_dir().join(format!("textvn-bmp-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("a.bmp");
        write_bmp(&p, 2, 1, &[1, 2, 3, 255, 4, 5, 6, 255]).unwrap();
        let b = std::fs::read(&p).unwrap();
        assert_eq!(&b[..2], b"BM");
        assert_eq!(b.len(), 54 + 8);
        assert_eq!(u32::from_le_bytes(b[2..6].try_into().unwrap()), 62);
        assert_eq!(
            i32::from_le_bytes(b[22..26].try_into().unwrap()),
            -1,
            "top-down"
        );
        // Âm: thiếu pixel ⇒ lỗi, không ghi tệp hỏng.
        assert!(write_bmp(&dir.join("b.bmp"), 4, 4, &[0; 8]).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
