// SPDX-License-Identifier: GPL-3.0-or-later
//! Nạp lười API đồ hoạ Windows và đo DPI (E66, E158).

use windows::core::{s, w, Interface, GUID, HRESULT};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Factory, D2D1_FACTORY_OPTIONS, D2D1_FACTORY_TYPE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory, DWRITE_FACTORY_TYPE, DWRITE_FACTORY_TYPE_SHARED,
};
use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
use windows::Win32::Graphics::Gdi::{
    MonitorFromPoint, MonitorFromWindow, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::LibraryLoader::{
    GetModuleHandleW, GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    IsIconic, IsWindowVisible, PostMessageW, SetWindowPos, ShowWindow, SIZE_MINIMIZED,
    SWP_NOACTIVATE, SWP_NOREDRAW, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE, WM_APP, WM_SIZE,
};

/// Tin nhắn riêng của [`keep_unminimized`]; các bảng nổi không dùng số này cho việc khác.
const WM_RESTORE_POPUP: u32 = WM_APP + 0x7A;

/// E226: phần mềm khác (thu nhỏ mọi cửa sổ, quản lý cửa sổ, công cụ chụp màn hình) gọi được
/// `ShowWindow(SW_MINIMIZE)` lên bảng nổi của TextVN. Bảng không có nút trên thanh tác vụ nên không ai mở
/// lại được: chỉ còn một vệt "TextVN" ở góc và từ đó bảng không hiện nữa cho tới khi mở lại ứng dụng.
/// Mọi thủ tục cửa sổ của bảng nổi gọi hàm này đầu tiên: bị thu nhỏ thì tự trả về như cũ, không lấy
/// focus. Khôi phục qua tin nhắn gửi sau, vì `ShowWindow` ngay trong `WM_SIZE` bị lệnh thu nhỏ đang chạy
/// ghi đè. Trả `true` = tin nhắn đã xử lý xong.
pub fn keep_unminimized(hwnd: HWND, msg: u32, wparam: WPARAM) -> bool {
    // SAFETY: hwnd là cửa sổ đang nhận tin nhắn trên chính luồng này.
    unsafe {
        if msg == WM_SIZE && wparam.0 == SIZE_MINIMIZED as usize {
            let _ = PostMessageW(Some(hwnd), WM_RESTORE_POPUP, WPARAM(0), LPARAM(0));
            return false;
        }
        if msg != WM_RESTORE_POPUP {
            return false;
        }
        if IsIconic(hwnd).as_bool() {
            let visible = IsWindowVisible(hwnd).as_bool();
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            if !visible {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
        true
    }
}

/// E229: nhận ra cú bấm chuột giữa hai nhịp hẹn giờ của bảng nổi. Một cú bấm thường chỉ kéo dài khoảng 100 ms, ngắn
/// hơn nhịp 200–500 ms, nên chỉ nhìn "nút đang giữ" thì bỏ sót: bảng nằm lại ở chỗ cũ sau khi con trỏ đã đi nơi khác.
/// Xét cả ba nút, đúng cả khi người dùng đổi nút trái/phải.
#[derive(Debug, Clone, Copy)]
pub struct ClickWatch {
    seen: u32,
}

impl ClickWatch {
    /// Bắt đầu theo dõi lúc bảng hiện: cú bấm trước đó không tính.
    #[must_use]
    pub fn start() -> Self {
        Self {
            seen: poll_mouse().1,
        }
    }

    /// Có cú bấm mới kể từ nhịp trước không.
    pub fn clicked(&mut self) -> bool {
        let now = poll_mouse().1;
        std::mem::replace(&mut self.seen, now) != now
    }
}

/// Có nút chuột nào đang giữ không.
#[must_use]
pub fn mouse_down() -> bool {
    poll_mouse().0
}

/// (đang giữ nút, số cú bấm luồng này đã thấy). Bit "vừa bấm" của `GetAsyncKeyState` mất ngay khi đọc, nên các bảng
/// trong cùng luồng đọc chung một bộ đếm để không lấy mất cú bấm của nhau.
fn poll_mouse() -> (bool, u32) {
    thread_local! {
        static MOUSE: std::cell::Cell<Clicks> = const { std::cell::Cell::new(Clicks { down: false, flips: None, n: 0 }) };
    }
    let mut now = (false, false, 0u8);
    for (i, vk) in [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].iter().enumerate() {
        // SAFETY: chỉ đọc trạng thái nút chuột của phiên người dùng và của luồng này.
        let (s, own) = unsafe {
            (
                GetAsyncKeyState(i32::from(vk.0)) as u16,
                GetKeyState(i32::from(vk.0)) as u16,
            )
        };
        now.0 |= s & 0x8000 != 0;
        now.1 |= s & 1 != 0;
        now.2 |= u8::from(own & 1 != 0) << i;
    }
    MOUSE.with(|m| {
        let next = m.get().next(now.0, now.1, now.2);
        m.set(next);
        (next.down, next.n)
    })
}

/// Bộ đếm cú bấm của một luồng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Clicks {
    down: bool,
    /// Bit "lật mỗi lần bấm" của `GetKeyState`, mỗi nút một bit; `None` = chưa đọc lần nào.
    flips: Option<u8>,
    n: u32,
}

impl Clicks {
    /// `pressed` = đã bấm kể từ lần đọc trước. Ứng dụng đọc trước thì bit đó mất (WordPad, ô RichEdit tự hỏi nút chuột
    /// khi xử lý cú bấm); khi đó dựa vào lúc nút chuyển sang giữ, và vào `flips`, bit không ai lấy mất được.
    fn next(self, down: bool, pressed: bool, flips: u8) -> Self {
        let click =
            pressed || (down && !self.down) || self.flips.is_some_and(|before| before != flips);
        Self {
            down,
            flips: Some(flips),
            n: self.n.wrapping_add(u32::from(click)),
        }
    }
}

/// E66: nạp động `GetDpiForWindow` (Win10 1607+) — Win10 1507/LTSB 2015 rơi về 96 DPI.
pub fn window_dpi_safe(hwnd: HWND) -> i32 {
    type FnType = unsafe extern "system" fn(HWND) -> u32;
    static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
    let f = *FN.get_or_init(|| unsafe {
        let h = GetModuleHandleW(w!("user32.dll")).ok()?;
        let p = GetProcAddress(h, s!("GetDpiForWindow"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            FnType,
        >(p))
    });
    f.map_or(96, |call| unsafe { call(hwnd) }).max(96) as i32
}

/// QA-107 #1 / E158: DPI của màn hình chứa điểm neo (caret/con trỏ), đo TRƯỚC khi tính kích thước.
/// `GetDpiForWindow` trả DPI của màn hình cửa sổ ĐANG đứng (lần hiện trước, hoặc (0,0) của màn hình
/// chính) ⇒ hai màn hình khác tỉ lệ: bảng to/nhỏ gấp đôi, nội dung chỉ chiếm một góc. Neo ở màn hình
/// khác ⇒ thu cửa sổ về 1×1 tại điểm neo để hệ điều hành gán DPI màn hình đó rồi mới đọc. Đúng cả khi
/// ứng dụng chủ không nhận DPI (`GetDpiForWindow` luôn 96, toạ độ ảo hoá). Dùng chung cho bảng `:`,
/// bảng Emoji và bảng Trợ lý.
pub fn dpi_at_anchor(hwnd: HWND, x: i32, y: i32) -> i32 {
    unsafe {
        let target = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        if MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) != target {
            let _ = SetWindowPos(
                hwnd,
                None,
                x,
                y,
                1,
                1,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW,
            );
        }
    }
    window_dpi_safe(hwnd)
}

/// E66: nạp lười `d2d1.dll` từ System32 chỉ khi mở Emoji Picker — `textvn-tsf.dll`
/// không kéo `d2d1.dll` vào mọi tiến trình host (an toàn cho Win10/11 Enterprise/VDI/sandbox).
pub fn lazy_d2d1_create_factory() -> Option<ID2D1Factory> {
    type FnType = unsafe extern "system" fn(
        D2D1_FACTORY_TYPE,
        *const GUID,
        *const D2D1_FACTORY_OPTIONS,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT;
    static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
    let f = (*FN.get_or_init(|| unsafe {
        let h = LoadLibraryExW(w!("d2d1.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let p = GetProcAddress(h, s!("D2D1CreateFactory"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            FnType,
        >(p))
    }))?;
    let mut raw: *mut core::ffi::c_void = std::ptr::null_mut();
    let hr = unsafe {
        f(
            D2D1_FACTORY_TYPE_SINGLE_THREADED,
            &ID2D1Factory::IID,
            std::ptr::null(),
            &mut raw,
        )
    };
    if hr.is_ok() && !raw.is_null() {
        Some(unsafe { ID2D1Factory::from_raw(raw) })
    } else {
        None
    }
}

/// E66: nạp lười `dwrite.dll` từ System32 chỉ khi mở Emoji Picker.
pub fn lazy_dwrite_create_factory() -> Option<IDWriteFactory> {
    type FnType = unsafe extern "system" fn(
        DWRITE_FACTORY_TYPE,
        *const GUID,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT;
    static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
    let f = (*FN.get_or_init(|| unsafe {
        let h = LoadLibraryExW(w!("dwrite.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let p = GetProcAddress(h, s!("DWriteCreateFactory"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            FnType,
        >(p))
    }))?;
    let mut raw: *mut core::ffi::c_void = std::ptr::null_mut();
    let hr = unsafe { f(DWRITE_FACTORY_TYPE_SHARED, &IDWriteFactory::IID, &mut raw) };
    if hr.is_ok() && !raw.is_null() {
        Some(unsafe { IDWriteFactory::from_raw(raw) })
    } else {
        None
    }
}

/// E66: bo góc Win11 qua `dwmapi.dll` nạp lười (Win10 bỏ qua êm).
pub fn lazy_dwm_round_corners(hwnd: HWND) {
    type FnType = unsafe extern "system" fn(HWND, u32, *const core::ffi::c_void, u32) -> HRESULT;
    static FN: std::sync::OnceLock<Option<FnType>> = std::sync::OnceLock::new();
    let Some(f) = *FN.get_or_init(|| unsafe {
        let h = LoadLibraryExW(w!("dwmapi.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let p = GetProcAddress(h, s!("DwmSetWindowAttribute"))?;
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            FnType,
        >(p))
    }) else {
        return;
    };
    let pref = DWMWCP_ROUND;
    let _ = unsafe {
        f(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE.0 as u32,
            (&pref as *const _) as *const core::ffi::c_void,
            std::mem::size_of_val(&pref) as u32,
        )
    };
}

/// Cho luồng hiện tại vẽ theo DPI từng màn hình (tiến trình không khai DPI trong manifest). Nạp động — Windows 10 bản
/// cũ hơn 1607 bỏ qua.
pub fn thread_per_monitor_dpi() {
    type FnType = unsafe extern "system" fn(isize) -> isize;
    // SAFETY: chữ ký đúng tài liệu; -4/-3 = PER_MONITOR_AWARE_V2/PER_MONITOR_AWARE.
    unsafe {
        let Ok(h) = GetModuleHandleW(w!("user32.dll")) else {
            return;
        };
        let Some(p) = GetProcAddress(h, s!("SetThreadDpiAwarenessContext")) else {
            return;
        };
        let f = std::mem::transmute::<unsafe extern "system" fn() -> isize, FnType>(p);
        if f(-4) == 0 {
            f(-3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LRESULT, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetWindowRect,
        PeekMessageW, RegisterClassW, MSG, PM_REMOVE, SW_MINIMIZE, WNDCLASSW, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_POPUP,
    };

    unsafe extern "system" fn guarded(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if keep_unminimized(h, m, w) {
            return LRESULT(0);
        }
        DefWindowProcW(h, m, w, l)
    }

    unsafe extern "system" fn plain(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        DefWindowProcW(h, m, w, l)
    }

    type Proc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

    /// Tạo bảng nổi, (hiện), thu nhỏ từ ngoài, bơm tin nhắn; trả (còn thu nhỏ, đang hiện, vị trí như cũ).
    fn minimize(class: PCWSTR, proc: Proc, show: bool) -> (bool, bool, bool) {
        unsafe {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(proc),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                w!("TextVN"),
                WS_POPUP,
                120,
                130,
                200,
                40,
                None,
                None,
                None,
                None,
            )
            .expect("cửa sổ thử");
            if show {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            let mut before = RECT::default();
            let _ = GetWindowRect(hwnd, &mut before);
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
            if !show {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, Some(hwnd), 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
            let mut after = RECT::default();
            let _ = GetWindowRect(hwnd, &mut after);
            let out = (
                IsIconic(hwnd).as_bool(),
                IsWindowVisible(hwnd).as_bool(),
                before == after,
            );
            let _ = DestroyWindow(hwnd);
            out
        }
    }

    /// E229 — P: cú bấm ngắn nằm gọn giữa hai nhịp; bấm rồi giữ. N: không bấm; giữ từ trước hay giữ lâu không tính
    /// thành nhiều cú. B: phần mềm khác đã đọc mất bit "vừa bấm"; thả rồi bấm lại giữa hai nhịp.
    #[test]
    fn e229_dem_cu_bam_chuot_giua_hai_nhip_pnb() {
        let idle = Clicks {
            down: false,
            flips: Some(0),
            n: 0,
        };
        assert_eq!(idle.next(false, false, 0), idle);
        assert_eq!(idle.next(false, true, 1).n, 1, "bấm nhanh");
        let held = idle.next(true, true, 1);
        assert_eq!((held.down, held.n), (true, 1));
        assert_eq!(held.next(true, false, 1), held, "đang giữ");
        assert_eq!(held.next(false, false, 1).n, 1, "thả");
        assert_eq!(idle.next(true, false, 1).n, 1, "mất bit, còn đang giữ");
        assert_eq!(held.next(true, true, 0).n, 2, "bấm lại");
        // Ứng dụng lấy mất bit "vừa bấm" và nút đã thả trước nhịp này: chỉ còn bit lật.
        assert_eq!(idle.next(false, false, 1).n, 1);
        assert_eq!(idle.next(false, false, 0b100).n, 1, "nút giữa");
        let first = Clicks {
            flips: None,
            ..idle
        };
        assert_eq!(first.next(false, false, 1).n, 0, "lần đọc đầu không tính");
    }

    /// E226 — P: bảng đang hiện bị thu nhỏ thì trở lại đúng chỗ. B: bảng đang ẩn bị thu nhỏ thì hết thu nhỏ
    /// nhưng vẫn ẩn. N: không gọi hàm thì cửa sổ kẹt ở trạng thái thu nhỏ (chứng minh bài thử có nghĩa).
    #[test]
    fn e226_bang_noi_bi_thu_nho_tu_tro_lai_pnb() {
        assert_eq!(
            minimize(w!("TextVNE226P"), guarded, true),
            (false, true, true)
        );
        assert_eq!(
            minimize(w!("TextVNE226B"), guarded, false),
            (false, false, true)
        );
        assert!(minimize(w!("TextVNE226N"), plain, true).0);
    }
}
