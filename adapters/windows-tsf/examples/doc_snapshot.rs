// SPDX-License-Identifier: GPL-3.0-or-later
//! Ảnh tài liệu (`docs/images/`) cho các bảng nổi của bộ gõ trên Windows: chữ mờ gợi ý, danh sách emoji
//! khi gõ `:`, bảng Trợ lý ngữ pháp (chủ repo 2026-12-05: README và hướng dẫn phải có hình).
//!
//! Chạy PHIÊN GÕ THẬT (`textvn-session`, trợ lý qua C ABI như TSF) trên câu mẫu cố định, hiện ĐÚNG các cửa
//! sổ bảng nổi của bộ gõ cạnh một cửa sổ soạn thảo do chính chương trình tạo. Không gõ vào ứng dụng nào,
//! không đọc màn hình: chụp từng cửa sổ của mình bằng `PrintWindow` rồi ghép. G8: chỉ câu mẫu.
//!
//! `cargo run -p textvn-win-tsf --example doc_snapshot -- <thư mục>` ⇒ `ghost.bmp`, `emoji-inline.bmp`,
//! `assist.bmp`; `scripts/doc-images.ps1` đổi sang PNG vào `docs/images/`.

#[cfg(not(windows))]
fn main() {
    eprintln!("doc_snapshot chỉ chạy trên Windows");
    std::process::exit(2);
}

#[cfg(windows)]
fn main() {
    let dir = std::env::args().nth(1).map_or_else(
        || std::env::temp_dir().join("textvn-doc-snapshot"),
        Into::into,
    );
    // E211: đối tượng Direct2D nằm trong `thread_local`. Chạy trên luồng riêng để chúng được huỷ khi luồng kết thúc;
    // trên luồng chính, việc đó xảy ra lúc `d2d1.dll` đã dỡ và tiến trình thoát với mã 0xC000000D.
    let code = std::thread::spawn(move || win::run(&dir)).join();
    std::process::exit(code.unwrap_or(1));
}

#[cfg(windows)]
mod win {
    use std::cell::RefCell;
    use std::path::Path;

    use textvn_session::compose::ComposePolicy;
    use textvn_session::{Caps, Session, SessionCommand, SessionEvent};
    use textvn_win_tsf::assist::OverlayView;
    use textvn_win_tsf::emoji_inline::{InlineEmojiPopup, InlineEmojiView};
    use textvn_win_tsf::ghost::GhostText;
    use textvn_win_tsf::overlay::{Anchor, CandidateOverlay};
    use windows::core::s;
    use windows::core::w;
    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW,
        CreateSolidBrush, DeleteDC, DeleteObject, EndPaint, FillRect, GetDC, GetDIBits,
        GetMonitorInfoW, GetTextExtentPoint32W, MonitorFromPoint, ReleaseDC, SelectObject,
        SetBkMode, SetTextColor, TextOutW, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CLEARTYPE_QUALITY,
        CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, FF_DONTCARE,
        FW_NORMAL, HDC, HFONT, MONITORINFO, MONITOR_DEFAULTTOPRIMARY, OUT_DEFAULT_PRECIS,
        PAINTSTRUCT, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::Win32::UI::HiDpi::{
        GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetWindowRect,
        PeekMessageW, RegisterClassExW, SetWindowPos, ShowWindow, TranslateMessage, HWND_TOPMOST,
        MSG, PM_REMOVE, SWP_NOACTIVATE, SW_SHOWNOACTIVATE, WM_PAINT, WNDCLASSEXW, WS_CAPTION,
        WS_EX_NOACTIVATE, WS_OVERLAPPED, WS_SYSMENU,
    };

    /// Màu khoá trong suốt của cửa sổ chữ mờ (`ghost.rs`).
    const GHOST_KEY: [u8; 3] = [0xFF, 0x00, 0xFF];
    /// Khung soạn thảo (DIP).
    const EDITOR_W: i32 = 720;
    const EDITOR_H: i32 = 170;
    const TEXT_X: i32 = 24;
    const TEXT_Y: i32 = 28;
    const FONT_DIP: i32 = 22;

    thread_local! {
        static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn pump(ms: u64) {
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

    fn scale(v: i32, dpi: u32) -> i32 {
        (v * dpi as i32 + 48) / 96
    }

    fn font(dpi: u32) -> HFONT {
        unsafe {
            CreateFontW(
                -scale(FONT_DIP, dpi),
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                w!("Segoe UI"),
            )
        }
    }

    extern "system" fn editor_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if msg == WM_PAINT {
            unsafe {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let dpi = GetDpiForWindow(hwnd).max(96);
                let bg = CreateSolidBrush(COLORREF(0x00FF_FFFF));
                FillRect(hdc, &ps.rcPaint, bg);
                let _ = DeleteObject(bg.into());
                let f = font(dpi);
                let old = SelectObject(hdc, f.into());
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, COLORREF(0x0020_2020));
                let text: Vec<u16> = TEXT.with(|t| t.borrow().encode_utf16().collect());
                let _ = TextOutW(hdc, scale(TEXT_X, dpi), scale(TEXT_Y, dpi), &text);
                // Con trỏ soạn thảo ngay sau chữ.
                let x = scale(TEXT_X, dpi) + text_width(hdc, &text);
                let caret = RECT {
                    left: x,
                    top: scale(TEXT_Y, dpi),
                    right: x + scale(1, dpi).max(1),
                    bottom: scale(TEXT_Y + FONT_DIP + 6, dpi),
                };
                let cb = CreateSolidBrush(COLORREF(0x0000_0000));
                FillRect(hdc, &caret, cb);
                let _ = DeleteObject(cb.into());
                SelectObject(hdc, old);
                let _ = DeleteObject(f.into());
                let _ = EndPaint(hwnd, &ps);
            }
            return LRESULT(0);
        }
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }

    fn text_width(hdc: HDC, text: &[u16]) -> i32 {
        let mut sz = SIZE::default();
        unsafe {
            let _ = GetTextExtentPoint32W(hdc, text, &mut sz);
        }
        sz.cx
    }

    fn create_editor() -> HWND {
        unsafe {
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(editor_proc),
                hInstance: hinst.into(),
                lpszClassName: w!("TextVNDocEditor"),
                ..Default::default()
            };
            let _ = RegisterClassExW(&wc);
            // Màn hình chính: ảnh cùng DPI với `--ui-snapshot`.
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let mon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
            let _ = GetMonitorInfoW(mon, &mut mi);
            CreateWindowExW(
                WS_EX_NOACTIVATE,
                w!("TextVNDocEditor"),
                w!("Ghi chú"),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
                mi.rcWork.left + 120,
                mi.rcWork.top + 120,
                400,
                200,
                None,
                None,
                Some(hinst.into()),
                None,
            )
            .unwrap_or_default()
        }
    }

    /// Hiện cửa sổ soạn thảo với `text`, trả rect caret (toạ độ màn hình) + cỡ chữ px.
    fn show_editor(hwnd: HWND, text: &str) -> (Anchor, i32) {
        TEXT.with(|t| *t.borrow_mut() = text.to_string());
        unsafe {
            let dpi = GetDpiForWindow(hwnd).max(96);
            let mut rc = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rc);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                rc.left,
                rc.top,
                scale(EDITOR_W, dpi),
                scale(EDITOR_H, dpi),
                SWP_NOACTIVATE,
            );
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            pump(150);
            let hdc = GetDC(Some(hwnd));
            let f = font(dpi);
            let old = SelectObject(hdc, f.into());
            let units: Vec<u16> = text.encode_utf16().collect();
            let x = scale(TEXT_X, dpi) + text_width(hdc, &units);
            SelectObject(hdc, old);
            let _ = DeleteObject(f.into());
            ReleaseDC(Some(hwnd), hdc);
            let mut tl = POINT {
                x,
                y: scale(TEXT_Y, dpi),
            };
            let _ = ClientToScreen(hwnd, &mut tl);
            let h = scale(FONT_DIP + 6, dpi);
            (
                Anchor::new(tl.x, tl.y, tl.x + 1, tl.y + h),
                scale(FONT_DIP, dpi),
            )
        }
    }

    /// `PrintWindow(PW_RENDERFULLCONTENT)` nạp động (như `--ui-snapshot` của khay).
    fn print_window(hwnd: HWND, hdc: HDC) -> bool {
        type FnType = unsafe extern "system" fn(HWND, HDC, u32) -> i32;
        unsafe {
            let Ok(h) = GetModuleHandleW(w!("user32.dll")) else {
                return false;
            };
            let Some(p) = GetProcAddress(h, s!("PrintWindow")) else {
                return false;
            };
            let f = std::mem::transmute::<unsafe extern "system" fn() -> isize, FnType>(p);
            f(hwnd, hdc, 2) != 0
        }
    }

    /// Ảnh BGRA của một cửa sổ + rect màn hình.
    fn grab(hwnd: HWND) -> Option<(RECT, Vec<u8>)> {
        let mut rc = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut rc) }.ok()?;
        let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
        if w <= 0 || h <= 0 {
            return None;
        }
        let mut px = vec![0u8; (w * h * 4) as usize];
        unsafe {
            let screen = GetDC(None);
            let mem = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(mem, bmp.into());
            let ok = print_window(hwnd, mem);
            SelectObject(mem, old);
            let mut bi = bmi(w, h);
            let lines = GetDIBits(
                mem,
                bmp,
                0,
                h as u32,
                Some(px.as_mut_ptr().cast()),
                &mut bi,
                DIB_RGB_COLORS,
            );
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            if !ok || lines == 0 {
                return None;
            }
        }
        Some(crop_to_visible(hwnd, rc, px))
    }

    /// Bỏ viền vô hình (resize border) của cửa sổ có khung — `PrintWindow` vẽ nó thành dải đen. Cùng cách
    /// với `tray/src/ui_snapshot.rs` (công cụ phát triển, hai crate không phụ thuộc nhau).
    fn crop_to_visible(hwnd: HWND, rc: RECT, px: Vec<u8>) -> (RECT, Vec<u8>) {
        let mut vis = RECT::default();
        let got = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                (&mut vis as *mut RECT).cast(),
                std::mem::size_of::<RECT>() as u32,
            )
        };
        let inside = vis.left >= rc.left
            && vis.top >= rc.top
            && vis.right <= rc.right
            && vis.bottom <= rc.bottom
            && vis.right > vis.left
            && vis.bottom > vis.top;
        if got.is_err() || !inside || vis == rc {
            return (rc, px);
        }
        let sw = (rc.right - rc.left) as usize;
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
        (vis, out)
    }

    fn bmi(w: i32, h: i32) -> BITMAPINFO {
        BITMAPINFO {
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
        }
    }

    /// Ghép cửa sổ soạn thảo + bảng nổi trên nền xám nhạt, lề `pad`; `keyed` = bỏ điểm màu khoá (chữ mờ).
    fn compose(parts: &[(RECT, Vec<u8>, bool)], pad: i32) -> (i32, i32, Vec<u8>) {
        let left = parts.iter().map(|p| p.0.left).min().unwrap_or(0) - pad;
        let top = parts.iter().map(|p| p.0.top).min().unwrap_or(0) - pad;
        let right = parts.iter().map(|p| p.0.right).max().unwrap_or(0) + pad;
        let bottom = parts.iter().map(|p| p.0.bottom).max().unwrap_or(0) + pad;
        let (w, h) = (right - left, bottom - top);
        let mut out = [0xF3u8, 0xF3, 0xF3, 0xFF].repeat((w * h) as usize);
        for (rc, src, keyed) in parts {
            let sw = rc.right - rc.left;
            for y in 0..(rc.bottom - rc.top) {
                for x in 0..sw {
                    let s = ((y * sw + x) * 4) as usize;
                    let p = &src[s..s + 4];
                    // Chữ mờ: nền màu khoá (PrintWindow của cửa sổ layered trả đen) = trong suốt.
                    let key = p[0] == GHOST_KEY[2] && p[1] == GHOST_KEY[1] && p[2] == GHOST_KEY[0];
                    if *keyed && (key || p[..3] == [0, 0, 0]) {
                        continue;
                    }
                    let d = (((rc.top - top + y) * w + (rc.left - left + x)) * 4) as usize;
                    out[d..d + 3].copy_from_slice(&p[..3]);
                    out[d + 3] = 0xFF;
                }
            }
        }
        (w, h, out)
    }

    fn write_bmp(path: &Path, w: i32, h: i32, px: &[u8]) -> std::io::Result<()> {
        let size = 54 + px.len() as u32;
        let mut out = Vec::with_capacity(size as usize);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&(-h).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&[0u8; 24]);
        out.extend_from_slice(px);
        std::fs::write(path, out)
    }

    fn save(dir: &Path, name: &str, parts: Vec<Option<(RECT, Vec<u8>, bool)>>) -> bool {
        let parts: Option<Vec<_>> = parts.into_iter().collect();
        let Some(parts) = parts else {
            println!("FAIL {name}: không chụp được cửa sổ");
            return false;
        };
        let pad = 24;
        let (w, h, px) = compose(&parts, pad);
        let path = dir.join(format!("{name}.bmp"));
        match write_bmp(&path, w, h, &px) {
            Ok(()) => {
                println!("ok {} {w}x{h}", path.display());
                true
            }
            Err(e) => {
                println!("FAIL {name}: {e}");
                false
            }
        }
    }

    fn session(cfg_json: &str) -> Session {
        let cfg = textvn_config::parse_config(cfg_json).expect("cấu hình mẫu hợp lệ");
        // E124: engine + Trợ lý cùng MỘT nguồn cấu hình, như TSF thật.
        Session::with_config(Caps::none(), ComposePolicy::TSF, cfg)
    }

    /// Gõ `keys` (Telex) qua phiên thật; trả lệnh của phím cuối.
    fn type_keys(s: &mut Session, keys: &str) -> Vec<SessionCommand> {
        let mut now = 1_000u64;
        let mut last = Vec::new();
        for c in keys.chars() {
            now += 60;
            // Như test phiên (`session/tests/emoji_inline_pnb.rs`): vk = ký tự hoa, không modifier.
            let vk = if c == ' ' {
                0x20
            } else {
                c.to_ascii_uppercase() as u32
            };
            let mods = 0;
            last = s
                .event(SessionEvent::KeyDown {
                    vk,
                    ch: c as u32,
                    mods,
                    now_ms: now,
                })
                .as_slice()
                .to_vec();
            let _ = s.event(SessionEvent::KeyUp {
                vk,
                mods,
                now_ms: now + 5,
            });
        }
        last
    }

    fn assist_view(sentence: &str) -> Option<OverlayView> {
        use textvn_ffi::*;
        let units: Vec<u16> = sentence.encode_utf16().collect();
        let mut result = ime_assist_result_v1 {
            abi_version: IME_ABI_VERSION,
            count: 0,
            issues: [ime_assist_issue_v1 {
                kind: 0,
                start: 0,
                end: 0,
                auto_fixable: 0,
                confidence: 0,
                message: [0; IME_MAX_ASSIST_MSG],
                suggest_len: 0,
                suggest: [0; IME_MAX_ASSIST_SUGGEST],
            }; IME_MAX_ASSIST_ISSUES],
        };
        let n = ime_assist_check_v1_with(
            units.as_ptr(),
            units.len() as i32,
            std::ptr::null(),
            &mut result,
        );
        if n <= 0 {
            return None;
        }
        OverlayView::from_ffi(&result, sentence)
    }

    pub fn run(dir: &Path) -> i32 {
        let _ = std::fs::create_dir_all(dir);
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let editor = create_editor();
        if editor.0.is_null() {
            println!("FAIL: không tạo được cửa sổ soạn thảo");
            return 1;
        }
        let mut ok = true;

        // 1) Chữ mờ gợi ý: bật gợi ý (mặc định tắt), gõ `phát`.
        {
            let mut s = session(r#"{"config_version":1,"suggest":{"enabled":true}}"#);
            let _ = type_keys(&mut s, "phats");
            let ghost_text = s.host().map(|h| h.ghost_now()).unwrap_or_default();
            println!("ghost: phát + {ghost_text:?}");
            let (caret, font_px) = show_editor(editor, "Kế hoạch phát");
            let ghost = GhostText::new();
            ghost.show(&ghost_text, caret, 0, font_px);
            pump(300);
            let g = ghost.hwnd();
            ok &= save(
                dir,
                "ghost",
                vec![
                    grab(editor).map(|(r, p)| (r, p, false)),
                    g.and_then(grab).map(|(r, p)| (r, p, true)),
                ],
            );
            ghost.hide();
        }

        // 2) Danh sách emoji khi gõ `:` (mặc định bật): `Chúc mừng sinh nhật :pa`.
        {
            let mut s = session(r#"{"config_version":1}"#);
            let cmds = type_keys(&mut s, "Chucs mungwf sinh nhatj :pa");
            let items = cmds.iter().rev().find_map(|c| match c {
                SessionCommand::EmojiInlineShow { items, selected } => {
                    InlineEmojiView::from_cmd(items, *selected)
                }
                _ => None,
            });
            let Some(view) = items else {
                println!("FAIL emoji-inline: phiên không hiện danh sách");
                return 1;
            };
            let (caret, _) = show_editor(editor, "Chúc mừng sinh nhật :pa");
            let popup = InlineEmojiPopup::new();
            popup.show(&view, (caret.left, caret.top, caret.right, caret.bottom));
            pump(400);
            ok &= save(
                dir,
                "emoji-inline",
                vec![
                    grab(editor).map(|(r, p)| (r, p, false)),
                    popup.hwnd().and_then(grab).map(|(r, p)| (r, p, false)),
                ],
            );
            popup.hide();
        }

        // 2b) Bảng Emoji mở trong ứng dụng (Ctrl+Alt+E), nhóm 1 — kiểm bằng mắt, không dùng trong tài liệu.
        {
            let items = textvn_session::emoji::first_page_glyphs(40)
                .remove(0)
                .1
                .iter()
                .flat_map(|g| {
                    textvn_win_tsf::emoji_picker::parse_emoji_tsv(&format!("{g}\tx\t1\n"))
                })
                .collect();
            let picker = textvn_win_tsf::emoji_picker::EmojiPicker::new();
            picker.show(Some((400, 300, 330)), items);
            pump(3000);
            let hwnd = unsafe {
                windows::Win32::UI::WindowsAndMessaging::FindWindowW(
                    w!("TextVNEmojiPickerWnd"),
                    None,
                )
            };
            ok &= save(
                dir,
                "emoji-picker",
                vec![hwnd.ok().and_then(grab).map(|(r, p)| (r, p, false))],
            );
            picker.hide();
        }

        // 3) Trợ lý ngữ pháp (mặc định "Chỉ gợi ý").
        {
            let sentence = "Hôm nay tôi chềt mệt vì họp họp cả ngày.";
            let Some(view) = assist_view(sentence) else {
                println!("FAIL assist: trợ lý không báo lỗi nào");
                return 1;
            };
            let (caret, _) = show_editor(editor, sentence);
            let overlay = CandidateOverlay::new();
            overlay.show(&view, caret, 0);
            pump(400);
            ok &= save(
                dir,
                "assist",
                vec![
                    grab(editor).map(|(r, p)| (r, p, false)),
                    overlay.hwnd().and_then(grab).map(|(r, p)| (r, p, false)),
                ],
            );
            overlay.hide();
        }

        unsafe {
            let _ = DestroyWindow(editor);
        }
        i32::from(!ok)
    }
}
