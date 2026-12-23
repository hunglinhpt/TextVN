// SPDX-License-Identifier: GPL-3.0-or-later
//! Nạp lười API đồ hoạ Windows và đo DPI (E66, E158).

use windows::core::{s, w, Interface, GUID, HRESULT};
use windows::Win32::Foundation::{HWND, POINT};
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
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowPos, SWP_NOACTIVATE, SWP_NOREDRAW, SWP_NOZORDER,
};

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
