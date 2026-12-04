// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-6b (P0-11): bảng gợi ý emoji **inline** khi gõ `:` — adapter Windows TSF.
//!
//! Session (`textvn_session::emoji::InlineEmoji`) là MỘT nguồn trạng thái; adapter chỉ:
//! - nhận `SessionCommand::EmojiInlineShow { items, selected }` → vẽ dải nhỏ dưới caret,
//! - nhận `SessionCommand::EmojiInlineHide` → ẩn,
//! - click chuột lên một mục → gửi `SessionEvent::EmojiAccept { idx }` vào session
//!   (phím ↑↓/Enter/Tab/Esc do session nuốt sẵn, không tới adapter).
//!
//! Cửa sổ `WS_POPUP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` — không cướp
//! focus, không hiện trên taskbar. G8: không ghi log nội dung (query/glyph) người dùng.

/// Model bảng inline — phần thuần, test được không cần Win32.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineEmojiView {
    /// Các mục `(glyph, shortcode)`, tối đa [`textvn_session::emoji::INLINE_MAX`].
    pub items: Vec<(String, String)>,
    /// Mục đang chọn.
    pub selected: usize,
}

impl InlineEmojiView {
    /// Dựng view từ lệnh session; `None` nếu không có mục (coi như Hide).
    #[must_use]
    pub fn from_cmd(items: &[(&'static str, &'static str)], selected: u8) -> Option<Self> {
        if items.is_empty() {
            return None;
        }
        let selected = (selected as usize).min(items.len() - 1);
        Some(Self {
            items: items
                .iter()
                .map(|(g, s)| ((*g).to_string(), (*s).to_string()))
                .collect(),
            selected,
        })
    }

    /// Nhãn một mục: `"😀 smile"`.
    #[must_use]
    pub fn label(&self, idx: usize) -> String {
        match self.items.get(idx) {
            Some((g, s)) => format!("{g} {s}"),
            None => String::new(),
        }
    }
}

// ---- Hình học thuần (test được) ----

/// Chiều cao một hàng của bảng inline (px).
pub const ROW_H: i32 = 30;
/// Đệm ngang mỗi ô (px).
pub const CELL_PAD_X: i32 = 10;
/// Khoảng cách giữa các ô (px).
pub const CELL_GAP: i32 = 4;
/// Bề rộng ô glyph ước lượng (px) — glyph emoji ~ 2 lần ký tự thường.
pub const GLYPH_W: i32 = 22;

/// Ước lượng bề rộng từng ô theo nhãn (phần thuần; bản Win32 đo chính xác bằng GDI).
#[must_use]
pub fn cell_width(label: &str) -> i32 {
    // glyph (1 ký tự, tính 2 đơn vị) + khoảng trắng + shortcode + đệm.
    let units = 2 + 1 + label.chars().count().saturating_sub(1) as i32;
    CELL_PAD_X * 2 + GLYPH_W / 2 + units * 7
}

/// Danh sách toạ độ x bắt đầu từng ô + tổng bề rộng bảng.
#[must_use]
pub fn layout(widths: &[i32]) -> (Vec<i32>, i32) {
    let mut xs = Vec::with_capacity(widths.len());
    let mut x = CELL_PAD_X;
    for w in widths {
        xs.push(x);
        x += w + CELL_GAP;
    }
    let total = if widths.is_empty() {
        CELL_PAD_X * 2
    } else {
        x - CELL_GAP + CELL_PAD_X
    };
    (xs, total)
}

/// Hit-test thuần: trả chỉ số ô tại `(x, y)` với `xs` và `widths` từ [`layout`].
#[must_use]
pub fn hit_test(xs: &[i32], widths: &[i32], x: i32, y: i32) -> Option<usize> {
    if !(0..=ROW_H).contains(&y) {
        return None;
    }
    xs.iter()
        .zip(widths.iter())
        .position(|(&cx, &w)| x >= cx && x < cx + w)
}

/// Vị trí đặt bảng so với caret rect: ưu tiên DƯỚI-trái caret; tràn phải ⇒ dịch
/// sang trái; tràn dưới ⇒ hiện TRÊN caret. Trả `(x, y)`.
#[must_use]
pub fn place(
    anchor: (i32, i32, i32, i32),
    width: i32,
    height: i32,
    screen_w: i32,
    screen_h: i32,
) -> (i32, i32) {
    let (left, top, right, bottom) = anchor;
    let mut x = left;
    if x + width > screen_w {
        x = (right - width).max(0);
    }
    let mut y = bottom + 2;
    if y + height > screen_h {
        y = (top - height - 2).max(0);
    }
    (x, y)
}

// ================= Win32 popup =================

#[cfg(windows)]
mod imp {
    use super::{cell_width, hit_test, layout, InlineEmojiView, CELL_GAP, CELL_PAD_X, ROW_H};
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows::core::w;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F,
    };
    use windows::Win32::Graphics::Direct2D::{
        ID2D1DCRenderTarget, ID2D1Factory, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
        D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
        D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        IDWriteFactory, IDWriteTextFormat, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_MEASURING_MODE_NATURAL,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, DeleteObject, DrawTextW, EndPaint, FillRect, GetSysColorBrush,
        InvalidateRect, SelectObject, SetBkMode, SetTextColor, ValidateRect, DEFAULT_CHARSET,
        DT_LEFT, DT_SINGLELINE, DT_VCENTER, PAINTSTRUCT, TRANSPARENT,
    };
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, IsWindow, IsWindowVisible, KillTimer, LoadCursorW,
        RegisterClassExW, SetTimer, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST,
        IDC_ARROW, MA_NOACTIVATE, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, WM_DESTROY,
        WM_LBUTTONDOWN, WM_MOUSEACTIVATE, WM_NCDESTROY, WM_PAINT, WM_TIMER, WNDCLASSEXW, WS_BORDER,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    pub const INLINE_CLASS: windows::core::PCWSTR = w!("TextVNInlineEmojiWnd");
    const TIMER_WATCHDOG: usize = 0x6E69; // 'in'
    const WATCHDOG_MS: u32 = 500; // hygiene-session: os (watchdog Win32 doi app foreground — TSF khong bao doi app)

    /// Callback click chọn mục — adapter đăng ký từ tip.rs (giữ Weak<TsfShared>).
    pub type AcceptSink = Box<dyn Fn(u32)>;

    thread_local! {
        static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
        static ACCEPT_SINK: RefCell<Option<AcceptSink>> = const { RefCell::new(None) };
    }

    struct Shown {
        view: InlineEmojiView,
        /// Toạ độ x từng ô + bề rộng từng ô (để hit-test chuột).
        xs: Vec<i32>,
        widths: Vec<i32>,
        /// HWND app đang foreground lúc hiện — đổi app thì ẩn (watchdog).
        owner: isize,
    }

    fn dispatch_accept(idx: u32) {
        ACCEPT_SINK.with(|cell| {
            if let Some(sink) = cell.borrow().as_ref() {
                sink(idx);
            }
        });
    }

    /// Đăng ký class một lần/process.
    fn ensure_class() -> bool {
        static REGISTERED: AtomicBool = AtomicBool::new(false);
        if REGISTERED.load(Ordering::Acquire) {
            return true;
        }
        unsafe {
            let hinst = GetModuleHandleW(None).unwrap_or_default();
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(inline_wnd_proc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: INLINE_CLASS,
                ..Default::default()
            };
            if RegisterClassExW(&wc) != 0 {
                REGISTERED.store(true, Ordering::Release);
                true
            } else {
                false
            }
        }
    }

    unsafe extern "system" fn inline_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                paint(hwnd, hdc);
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let hit = SHOWN.with(|c| {
                    c.borrow()
                        .as_ref()
                        .and_then(|s| hit_test(&s.xs, &s.widths, x, y).map(|i| i as u32))
                });
                if let Some(idx) = hit {
                    dispatch_accept(idx);
                }
                LRESULT(0)
            }
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_TIMER => {
                if wparam.0 == TIMER_WATCHDOG {
                    // Đổi app foreground ⇒ ẩn (giống overlay).
                    let fg =
                        unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() };
                    let owner = SHOWN.with(|c| c.borrow().as_ref().map(|s| s.owner));
                    if let Some(owner) = owner {
                        if owner != 0 && fg.0 as isize != owner {
                            hide_hwnd(hwnd);
                        }
                    }
                }
                LRESULT(0)
            }
            WM_DESTROY | WM_NCDESTROY => LRESULT(0),
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    fn hide_hwnd(hwnd: HWND) {
        SHOWN.with(|c| *c.borrow_mut() = None);
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }

    /// Tài nguyên D2D/DWrite dùng chung cho popup inline (tạo một lần mỗi process).
    struct InlineD2d {
        rt: ID2D1DCRenderTarget,
        emoji_fmt: IDWriteTextFormat,
        ui_fmt: IDWriteTextFormat,
    }

    fn lazy_inline_d2d() -> Option<&'static InlineD2d> {
        static CELL: std::sync::OnceLock<Option<InlineD2d>> = std::sync::OnceLock::new();
        CELL.get_or_init(|| unsafe {
            let d2d: ID2D1Factory = crate::emoji_picker::win::lazy_d2d1_create_factory()?;
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let rt = d2d.CreateDCRenderTarget(&props).ok()?;
            let dwrite: IDWriteFactory = crate::emoji_picker::win::lazy_dwrite_create_factory()?;
            let mk_fmt = |face: &str,
                          size: f32,
                          align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT| {
                let f = dwrite
                    .CreateTextFormat(
                        &windows::core::HSTRING::from(face),
                        None,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        size,
                        windows::core::w!(""),
                    )
                    .ok()?;
                let _ = f.SetTextAlignment(align);
                let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                Some(f)
            };
            let emoji_fmt = mk_fmt("Segoe UI Emoji", 16.0, DWRITE_TEXT_ALIGNMENT_CENTER)?;
            let ui_fmt = mk_fmt("Segoe UI", 12.0, DWRITE_TEXT_ALIGNMENT_LEADING)?;
            Some(InlineD2d {
                rt,
                emoji_fmt,
                ui_fmt,
            })
        })
        .as_ref()
    }

    /// Vẽ bảng inline: nền + từng mục "glyph shortcode" (mục chọn nền xanh bo góc). Emoji màu
    /// thật qua D2D (`ENABLE_COLOR_FONT`); thiếu D2D thì fallback GDI (emoji đơn sắc).
    unsafe fn paint(hwnd: HWND, hdc: windows::Win32::Graphics::Gdi::HDC) {
        let d2d = lazy_inline_d2d();
        if let Some(d2d) = d2d {
            if unsafe { paint_d2d(hwnd, hdc, d2d) } {
                let _ = ValidateRect(Some(hwnd), None);
                return;
            }
        }
        unsafe { paint_gdi(hwnd, hdc) };
        let _ = ValidateRect(Some(hwnd), None);
    }

    /// Trả true nếu đã vẽ xong bằng D2D.
    unsafe fn paint_d2d(
        hwnd: HWND,
        hdc: windows::Win32::Graphics::Gdi::HDC,
        d2d: &InlineD2d,
    ) -> bool {
        let mut rc: RECT = RECT::default();
        let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
        unsafe {
            if d2d.rt.BindDC(hdc, &rc).is_err() {
                return false;
            }
            d2d.rt.BeginDraw();
            if let Ok(bg) = d2d.rt.CreateSolidColorBrush(
                &D2D1_COLOR_F {
                    r: 0.98,
                    g: 0.98,
                    b: 0.98,
                    a: 1.0,
                },
                None,
            ) {
                d2d.rt.FillRectangle(
                    &D2D_RECT_F {
                        left: rc.left as f32,
                        top: rc.top as f32,
                        right: rc.right as f32,
                        bottom: rc.bottom as f32,
                    },
                    &bg,
                );
            }
            SHOWN.with(|c| {
                let borrowed = c.borrow();
                let Some(shown) = borrowed.as_ref() else {
                    return;
                };
                let mut x = CELL_PAD_X as f32;
                for (i, (glyph, sc)) in shown.view.items.iter().enumerate() {
                    let w = shown.widths.get(i).copied().unwrap_or(60) as f32;
                    if i == shown.view.selected {
                        if let Ok(sel_brush) = d2d.rt.CreateSolidColorBrush(
                            &D2D1_COLOR_F {
                                r: 0.0,
                                g: 0.47,
                                b: 0.84,
                                a: 1.0,
                            },
                            None,
                        ) {
                            d2d.rt.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: D2D_RECT_F {
                                        left: x,
                                        top: 3.0,
                                        right: x + w,
                                        bottom: ROW_H as f32 - 3.0,
                                    },
                                    radiusX: 5.0,
                                    radiusY: 5.0,
                                },
                                &sel_brush,
                            );
                        }
                    }
                    let glyph_u16: Vec<u16> =
                        glyph.encode_utf16().chain(std::iter::once(0)).collect();
                    if let Ok(brush) = d2d.rt.CreateSolidColorBrush(
                        &D2D1_COLOR_F {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: 1.0,
                        },
                        None,
                    ) {
                        d2d.rt.DrawText(
                            &glyph_u16,
                            &d2d.emoji_fmt,
                            &D2D_RECT_F {
                                left: x,
                                top: 0.0,
                                right: x + 24.0,
                                bottom: ROW_H as f32,
                            },
                            &brush,
                            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    }
                    let sc_u16: Vec<u16> = sc.encode_utf16().chain(std::iter::once(0)).collect();
                    let text_col = if i == shown.view.selected {
                        D2D1_COLOR_F {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: 1.0,
                        }
                    } else {
                        D2D1_COLOR_F {
                            r: 0.12,
                            g: 0.12,
                            b: 0.12,
                            a: 1.0,
                        }
                    };
                    if let Ok(brush) = d2d.rt.CreateSolidColorBrush(&text_col, None) {
                        d2d.rt.DrawText(
                            &sc_u16,
                            &d2d.ui_fmt,
                            &D2D_RECT_F {
                                left: x + 26.0,
                                top: 0.0,
                                right: x + w,
                                bottom: ROW_H as f32,
                            },
                            &brush,
                            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    }
                    x += w + CELL_GAP as f32;
                }
            });
            let end = d2d.rt.EndDraw(None, None);
            let _ = d2d
                .rt
                .BindDC(windows::Win32::Graphics::Gdi::HDC::default(), &rc);
            end.is_ok()
        }
    }

    /// Fallback GDI (khi không có D2D): emoji đơn sắc.
    unsafe fn paint_gdi(hwnd: HWND, hdc: windows::Win32::Graphics::Gdi::HDC) {
        SHOWN.with(|c| {
            let borrowed = c.borrow();
            let Some(shown) = borrowed.as_ref() else {
                return;
            };
            let mut rc: RECT = RECT::default();
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
            unsafe {
                let brush = GetSysColorBrush(windows::Win32::Graphics::Gdi::SYS_COLOR_INDEX(15));
                FillRect(hdc, &rc, brush);
            }
            let font = unsafe {
                CreateFontW(
                    -13,
                    0,
                    0,
                    0,
                    400,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    windows::Win32::Graphics::Gdi::OUT_DEFAULT_PRECIS,
                    windows::Win32::Graphics::Gdi::CLIP_DEFAULT_PRECIS,
                    windows::Win32::Graphics::Gdi::DEFAULT_QUALITY,
                    0,
                    w!("Segoe UI"),
                )
            };
            let old = unsafe { SelectObject(hdc, font.into()) };
            unsafe {
                SetBkMode(hdc, TRANSPARENT);
            }
            let mut x = CELL_PAD_X;
            for (i, (glyph, sc)) in shown.view.items.iter().enumerate() {
                let w = shown.widths.get(i).copied().unwrap_or(60);
                let mut cell = RECT {
                    left: x,
                    top: 0,
                    right: x + w,
                    bottom: ROW_H,
                };
                if i == shown.view.selected {
                    unsafe {
                        let brush = windows::Win32::Graphics::Gdi::CreateSolidBrush(
                            windows::Win32::Foundation::COLORREF(0x00D77800),
                        );
                        FillRect(hdc, &cell, brush);
                        let _ = DeleteObject(brush.into());
                        SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x00FFFFFF));
                    }
                } else {
                    unsafe {
                        SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x00201F1E));
                    }
                }
                let label = format!("{glyph} {sc}");
                let mut wide: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
                unsafe {
                    DrawTextW(
                        hdc,
                        &mut wide,
                        &mut cell,
                        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
                    );
                }
                x += w + CELL_GAP;
            }
            unsafe {
                SelectObject(hdc, old);
                let _ = DeleteObject(font.into());
            }
        });
    }

    /// Panel inline của MỘT thread UI.
    pub struct InlineEmojiPopup {
        hwnd: Cell<HWND>,
    }

    impl Default for InlineEmojiPopup {
        fn default() -> Self {
            Self::new()
        }
    }

    impl InlineEmojiPopup {
        pub fn new() -> Self {
            Self {
                hwnd: Cell::new(HWND::default()),
            }
        }

        pub fn set_accept_sink(&self, sink: AcceptSink) {
            ACCEPT_SINK.with(|cell| *cell.borrow_mut() = Some(sink));
        }

        fn get_or_create_hwnd(&self) -> HWND {
            let cur = self.hwnd.get();
            if !cur.0.is_null() && unsafe { IsWindow(Some(cur)).as_bool() } {
                return cur;
            }
            if !ensure_class() {
                return HWND::default();
            }
            unsafe {
                let hinst = GetModuleHandleW(None).unwrap_or_default();
                match CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                    INLINE_CLASS,
                    w!("TextVN"),
                    WS_POPUP | WS_BORDER,
                    0,
                    0,
                    100,
                    ROW_H,
                    None,
                    None,
                    Some(hinst.into()),
                    None,
                ) {
                    Ok(h) => {
                        self.hwnd.set(h);
                        h
                    }
                    Err(_) => HWND::default(),
                }
            }
        }

        /// Hiện/cập nhật bảng tại `anchor` (rect caret, screen coords).
        pub fn show(&self, view: &InlineEmojiView, anchor: (i32, i32, i32, i32)) {
            let hwnd = self.get_or_create_hwnd();
            if hwnd.0.is_null() {
                return;
            }
            let widths: Vec<i32> = (0..view.items.len())
                .map(|i| cell_width(&view.label(i)))
                .collect();
            let (xs, total) = layout(&widths);
            // REVIEW-6bcd CHAN-3: neo theo VÙNG LÀM VIỆC của monitor chứa caret (đa màn hình),
            // không phải màn hình chính (SM_CXSCREEN).
            let (sw, sh) = unsafe {
                let mon = MonitorFromPoint(
                    POINT {
                        x: anchor.0 + (anchor.2 - anchor.0) / 2,
                        y: anchor.1,
                    },
                    MONITOR_DEFAULTTONEAREST,
                );
                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(mon, &mut mi).as_bool() {
                    (
                        mi.rcWork.right - mi.rcWork.left,
                        mi.rcWork.bottom - mi.rcWork.top,
                    )
                } else {
                    (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
                }
            };
            let (x, y) = super::place(anchor, total, ROW_H, sw, sh);
            let owner = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0
                as isize;
            SHOWN.with(|c| {
                *c.borrow_mut() = Some(Shown {
                    view: view.clone(),
                    xs,
                    widths,
                    owner,
                })
            });
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    x,
                    y,
                    total,
                    ROW_H,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                let _ = InvalidateRect(Some(hwnd), None, true);
                let _ = SetTimer(Some(hwnd), TIMER_WATCHDOG, WATCHDOG_MS, None);
            }
        }

        /// Cập nhật mục chọn (session đổi selected) — vẽ lại, giữ vị trí.
        pub fn set_view(&self, view: &InlineEmojiView) {
            let hwnd = self.hwnd.get();
            if hwnd.0.is_null() || !unsafe { IsWindowVisible(hwnd).as_bool() } {
                return;
            }
            SHOWN.with(|c| {
                if let Some(shown) = c.borrow_mut().as_mut() {
                    shown.view = view.clone();
                }
            });
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, true);
            }
        }

        pub fn hide(&self) {
            SHOWN.with(|c| *c.borrow_mut() = None);
            let hwnd = self.hwnd.get();
            if !hwnd.0.is_null() && unsafe { IsWindow(Some(hwnd)).as_bool() } {
                unsafe {
                    let _ = KillTimer(Some(hwnd), TIMER_WATCHDOG);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
        }

        pub fn is_visible(&self) -> bool {
            let hwnd = self.hwnd.get();
            !hwnd.0.is_null()
                && unsafe { IsWindow(Some(hwnd)).as_bool() }
                && unsafe { IsWindowVisible(hwnd).as_bool() }
        }
    }
}

#[cfg(windows)]
pub use imp::{AcceptSink, InlineEmojiPopup};

#[cfg(not(windows))]
mod imp {
    use super::InlineEmojiView;
    pub type AcceptSink = Box<dyn Fn(u32)>;
    pub struct InlineEmojiPopup;
    impl Default for InlineEmojiPopup {
        fn default() -> Self {
            Self::new()
        }
    }
    impl InlineEmojiPopup {
        pub fn new() -> Self {
            Self
        }
        pub fn set_accept_sink(&self, _sink: AcceptSink) {}
        pub fn show(&self, _view: &InlineEmojiView, _anchor: (i32, i32, i32, i32)) {}
        pub fn set_view(&self, _view: &InlineEmojiView) {}
        pub fn hide(&self) {}
        pub fn is_visible(&self) -> bool {
            false
        }
    }
}

#[cfg(not(windows))]
pub use imp::{AcceptSink, InlineEmojiPopup};

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd_items() -> Vec<(&'static str, &'static str)> {
        vec![("😀", "smile"), ("😂", "joy"), ("😍", "heart_eyes")]
    }

    #[test]
    fn view_from_cmd_maps_items_and_clamps_selected() {
        let v = InlineEmojiView::from_cmd(&cmd_items(), 9).expect("view");
        assert_eq!(v.items.len(), 3);
        assert_eq!(v.selected, 2);
        assert_eq!(v.label(0), "😀 smile");
        assert!(InlineEmojiView::from_cmd(&[], 0).is_none());
    }

    #[test]
    fn layout_and_hit_test_are_consistent() {
        let widths = vec![cell_width("😀 smile"), cell_width("😂 joy")];
        let (xs, total) = layout(&widths);
        assert_eq!(xs.len(), 2);
        assert!(total > xs[1]);
        assert_eq!(hit_test(&xs, &widths, xs[0] + 1, ROW_H / 2), Some(0));
        assert_eq!(hit_test(&xs, &widths, xs[1] + 1, 5), Some(1));
        assert_eq!(hit_test(&xs, &widths, xs[1] + widths[1] + 1, 5), None);
        assert_eq!(hit_test(&xs, &widths, xs[0], -1), None);
        assert_eq!(hit_test(&xs, &widths, xs[0], ROW_H + 1), None);
    }

    #[test]
    fn place_prefers_below_caret_and_flips_on_overflow() {
        // Đủ chỗ: dưới caret.
        assert_eq!(
            place((100, 100, 110, 120), 200, ROW_H, 1920, 1080),
            (100, 122)
        );
        // Tràn phải: dời sang trái theo right edge.
        assert_eq!(
            place((1800, 100, 1810, 120), 200, ROW_H, 1920, 1080),
            (1610, 122)
        );
        // Tràn dưới: hiện trên caret.
        assert_eq!(
            place((100, 1040, 110, 1060), 200, ROW_H, 1920, 1080),
            (100, 1008)
        );
    }
}
