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

    /// Nhãn chữ một mục (cột phải, cạnh glyph): `":smile:"` — đúng dạng người dùng đang gõ.
    #[must_use]
    pub fn label(&self, idx: usize) -> String {
        match self.items.get(idx) {
            Some((_, s)) => format!(":{s}:"),
            None => String::new(),
        }
    }
}

// ---- Hình học thuần (test được) — đơn vị DIP (96 DPI), Win32 nhân theo DPI cửa sổ ----
//
// QA-106 (E147): bảng là DANH SÁCH DỌC (mỗi mục một hàng, ↑/↓ khớp hướng điều hướng) và được
// ĐO LẠI + ĐỔI KÍCH THƯỚC ở MỌI lần cập nhật. Bản 0.2.105 là dải ngang giữ nguyên kích thước lần
// hiện đầu ⇒ gõ nhanh `:smile` các mục mới bị cắt mất, trông như bảng không theo chữ vừa gõ.

/// Chiều cao một hàng (DIP).
pub const ROW_H: i32 = 28;
/// Đệm quanh danh sách (DIP).
pub const PAD: i32 = 4;
/// Cột glyph (DIP).
pub const GLYPH_COL: i32 = 32;
/// Đệm phải sau chữ (DIP).
pub const TEXT_PAD_R: i32 = 14;
/// Bề rộng tối thiểu / tối đa của bảng (DIP).
pub const MIN_W: i32 = 150;
pub const MAX_W: i32 = 420;

/// Ước lượng bề rộng chữ (DIP) khi không đo được bằng DirectWrite (Segoe UI 12: ~7 DIP/ký tự).
#[must_use]
pub fn estimate_text_w(label: &str) -> i32 {
    label.chars().count() as i32 * 7
}

/// Kích thước bảng (DIP) cho các bề rộng chữ đã đo: `(rộng, cao)`.
#[must_use]
pub fn list_size(text_widths: &[i32]) -> (i32, i32) {
    let widest = text_widths.iter().copied().max().unwrap_or(0);
    let w = (PAD * 2 + GLYPH_COL + widest + TEXT_PAD_R).clamp(MIN_W, MAX_W);
    let h = PAD * 2 + ROW_H * text_widths.len().max(1) as i32;
    (w, h)
}

/// Đỉnh hàng `i` (DIP).
#[must_use]
pub fn row_top(i: usize) -> i32 {
    PAD + ROW_H * i as i32
}

/// Hit-test thuần (DIP): chỉ số hàng tại `(x, y)` trong bảng `n` mục rộng `w`.
#[must_use]
pub fn hit_test(n: usize, w: i32, x: i32, y: i32) -> Option<usize> {
    if x < 0 || x >= w || y < PAD {
        return None;
    }
    let i = ((y - PAD) / ROW_H) as usize;
    (i < n).then_some(i)
}

/// Vị trí đặt bảng so với caret rect trong vùng làm việc `work = (l, t, r, b)` của monitor chứa
/// caret (toạ độ màn hình tuyệt đối — đa màn hình có thể âm): ưu tiên DƯỚI-trái caret; tràn phải ⇒
/// dịch trái; tràn dưới ⇒ hiện TRÊN caret. Trả `(x, y)`.
#[must_use]
pub fn place(
    anchor: (i32, i32, i32, i32),
    width: i32,
    height: i32,
    work: (i32, i32, i32, i32),
) -> (i32, i32) {
    let (left, top, _right, bottom) = anchor;
    let (wl, wt, wr, wb) = work;
    let mut x = left;
    if x + width > wr {
        x = wr - width;
    }
    x = x.max(wl);
    let mut y = bottom + 2;
    if y + height > wb {
        y = (top - height - 2).max(wt);
    }
    (x, y)
}

/// Rect màn hình `(left, top, right, bottom)`.
pub type ScreenRect = (i32, i32, i32, i32);
/// QA-108 (E154): caret đúng gần nhất — `(hwnd focus, rect, tuổi ms)`.
pub type CachedAnchor = (isize, ScreenRect, u64);

/// QA-108 (E154): nhớ caret đo được tối đa bao lâu để dùng lại khi ứng dụng tạm không trả vị trí.
pub const ANCHOR_CACHE_MS: u64 = 15_000;

/// QA-108 (E154): chọn chỗ neo bảng `:`. Chromium/WebView2 (Teams, Edge, Electron) hay trả
/// "chưa có layout" khi gõ nhanh; trước đây khi đó bảng neo vào góc dưới-trái CẢ cửa sổ ứng dụng
/// (với Teams là toàn vùng nội dung) nên hiện xa chỗ gõ. Thứ tự: caret vừa đo được → caret đúng
/// gần nhất của CÙNG cửa sổ focus trong `ANCHOR_CACHE_MS` → không có (adapter ẩn bảng — thà không
/// hiện còn hơn hiện sai chỗ). `cached = (hwnd focus, anchor, tuổi ms)`; `focus = 0` = không rõ.
#[must_use]
pub fn pick_anchor(
    measured: Option<ScreenRect>,
    cached: Option<CachedAnchor>,
    focus: isize,
) -> Option<ScreenRect> {
    if measured.is_some() {
        return measured;
    }
    match cached {
        Some((hwnd, anchor, age_ms))
            if focus != 0 && hwnd == focus && age_ms <= ANCHOR_CACHE_MS =>
        {
            Some(anchor)
        }
        _ => None,
    }
}

/// Quy đổi DIP → pixel theo DPI (làm tròn).
#[must_use]
pub fn scale(v: i32, dpi: i32) -> i32 {
    ((v as i64 * dpi as i64 + 48) / 96) as i32
}

// ================= Win32 popup =================

#[cfg(windows)]
mod imp {
    use super::{
        estimate_text_w, hit_test, list_size, place, row_top, scale, InlineEmojiView, GLYPH_COL,
        PAD, ROW_H,
    };
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows::core::w;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F,
    };
    use windows::Win32::Graphics::Direct2D::{
        ID2D1DCRenderTarget, ID2D1Factory, D2D1_DRAW_TEXT_OPTIONS_CLIP,
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_FEATURE_LEVEL_DEFAULT,
        D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
        D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        IDWriteFactory, IDWriteTextFormat, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_MEASURING_MODE_NATURAL,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_METRICS, DWRITE_WORD_WRAPPING_NO_WRAP,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
        GetMonitorInfoW, GetSysColorBrush, InvalidateRect, MonitorFromPoint, SelectObject,
        SetBkMode, SetTextColor, ValidateRect, DEFAULT_CHARSET, DT_END_ELLIPSIS, DT_LEFT,
        DT_SINGLELINE, DT_VCENTER, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, GetClientRect, GetForegroundWindow, GetSystemMetrics,
        IsWindow, IsWindowVisible, KillTimer, LoadCursorW, RegisterClassExW, SetTimer,
        SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST, IDC_ARROW, MA_NOACTIVATE,
        SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, WM_DESTROY,
        WM_ERASEBKGND, WM_LBUTTONDOWN, WM_MOUSEACTIVATE, WM_NCDESTROY, WM_PAINT, WM_TIMER,
        WNDCLASSEXW, WS_BORDER, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    pub const INLINE_CLASS: windows::core::PCWSTR = w!("TextVNInlineEmojiWnd");
    const TIMER_WATCHDOG: usize = 0x6E69; // 'in'
    const WATCHDOG_MS: u32 = 500; // hygiene-session: os (watchdog Win32 doi app foreground — TSF khong bao doi app)

    /// Callback click chọn mục — adapter đăng ký từ tip.rs (giữ Weak<TsfShared>). Trả `true` khi sự
    /// kiện `EmojiAccept` ĐÃ tới session (session sẽ ẩn bảng + chèn glyph).
    pub type AcceptSink = Box<dyn Fn(u32) -> bool>;

    thread_local! {
        static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
        static ACCEPT_SINK: RefCell<Option<AcceptSink>> = const { RefCell::new(None) };
    }

    struct Shown {
        view: InlineEmojiView,
        /// Bề rộng bảng (DIP) — để hit-test chuột.
        w_dip: i32,
        /// DPI cửa sổ lúc đặt kích thước.
        dpi: i32,
        /// Caret rect lần hiện đầu ở dòng này — giữ bảng đứng yên khi caret chạy theo chữ gõ.
        anchor: (i32, i32, i32, i32),
        /// HWND app đang foreground lúc hiện — đổi app thì ẩn (watchdog).
        owner: isize,
    }

    fn dispatch_accept(idx: u32) -> bool {
        ACCEPT_SINK.with(|cell| cell.borrow().as_ref().is_some_and(|sink| sink(idx)))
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
            // Nền vẽ trọn trong WM_PAINT — bỏ xoá nền để không nháy khi đổi kích thước.
            WM_ERASEBKGND => LRESULT(1),
            WM_LBUTTONDOWN => {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let hit = SHOWN.with(|c| {
                    c.borrow().as_ref().and_then(|s| {
                        // pixel → DIP
                        let xd = x * 96 / s.dpi.max(96);
                        let yd = y * 96 / s.dpi.max(96);
                        hit_test(s.view.items.len(), s.w_dip, xd, yd).map(|i| i as u32)
                    })
                });
                if let Some(idx) = hit {
                    // QA-106: session đã nhận click ⇒ ẩn NGAY cho phản hồi tức thì (edit session có thể
                    // chạy bất đồng bộ; session cũng phát EmojiInlineHide). Click KHÔNG tới được session
                    // (mất ngữ cảnh / đang bận) ⇒ GIỮ bảng — ẩn cục bộ lúc đó làm session vẫn tưởng bảng
                    // hiện và nuốt Enter/Tab/↑↓ vô hình (review QA-106 #1).
                    if dispatch_accept(idx) {
                        hide_hwnd(hwnd);
                    }
                }
                LRESULT(0)
            }
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_TIMER => {
                if wparam.0 == TIMER_WATCHDOG {
                    // Đổi app foreground ⇒ ẩn (giống overlay).
                    let fg = unsafe { GetForegroundWindow() };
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
            let _ = KillTimer(Some(hwnd), TIMER_WATCHDOG);
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }

    /// Tài nguyên D2D/DWrite dùng chung cho popup inline (tạo một lần mỗi process).
    struct InlineD2d {
        rt: ID2D1DCRenderTarget,
        dwrite: IDWriteFactory,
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
                let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                Some(f)
            };
            let emoji_fmt = mk_fmt("Segoe UI Emoji", 16.0, DWRITE_TEXT_ALIGNMENT_CENTER)?;
            let ui_fmt = mk_fmt("Segoe UI", 12.0, DWRITE_TEXT_ALIGNMENT_LEADING)?;
            Some(InlineD2d {
                rt,
                dwrite,
                emoji_fmt,
                ui_fmt,
            })
        })
        .as_ref()
    }

    /// Bề rộng chữ (DIP) đo thật bằng DirectWrite; không có D2D ⇒ ước lượng.
    fn measure_label(label: &str) -> i32 {
        let Some(d2d) = lazy_inline_d2d() else {
            return estimate_text_w(label);
        };
        let wide: Vec<u16> = label.encode_utf16().collect();
        unsafe {
            let Ok(layout) = d2d
                .dwrite
                .CreateTextLayout(&wide, &d2d.ui_fmt, 2000.0, ROW_H as f32)
            else {
                return estimate_text_w(label);
            };
            let mut m = DWRITE_TEXT_METRICS::default();
            if layout.GetMetrics(&mut m).is_err() {
                return estimate_text_w(label);
            }
            m.widthIncludingTrailingWhitespace.ceil() as i32
        }
    }

    /// Vẽ bảng inline: nền + mỗi hàng "glyph  :shortcode:" (hàng chọn nền xanh bo góc). Emoji màu
    /// thật qua D2D (`ENABLE_COLOR_FONT`); thiếu D2D thì fallback GDI (emoji đơn sắc).
    unsafe fn paint(hwnd: HWND, hdc: windows::Win32::Graphics::Gdi::HDC) {
        if let Some(d2d) = lazy_inline_d2d() {
            if unsafe { paint_d2d(hwnd, hdc, d2d) } {
                let _ = ValidateRect(Some(hwnd), None);
                return;
            }
        }
        unsafe { paint_gdi(hwnd, hdc) };
        let _ = ValidateRect(Some(hwnd), None);
    }

    const fn rgb(r: f32, g: f32, b: f32) -> D2D1_COLOR_F {
        D2D1_COLOR_F { r, g, b, a: 1.0 }
    }

    /// Trả true nếu đã vẽ xong bằng D2D.
    unsafe fn paint_d2d(
        hwnd: HWND,
        hdc: windows::Win32::Graphics::Gdi::HDC,
        d2d: &InlineD2d,
    ) -> bool {
        let mut rc: RECT = RECT::default();
        let _ = unsafe { GetClientRect(hwnd, &mut rc) };
        SHOWN.with(|c| {
            let borrowed = c.borrow();
            let Some(shown) = borrowed.as_ref() else {
                return false;
            };
            unsafe {
                // Toạ độ vẽ theo DIP; render target nhân DPI ⇒ sắc nét ở 125/150/200 %.
                d2d.rt.SetDpi(shown.dpi as f32, shown.dpi as f32);
                if d2d.rt.BindDC(hdc, &rc).is_err() {
                    return false;
                }
                d2d.rt.BeginDraw();
                let (Ok(bg), Ok(sel), Ok(fg), Ok(white)) = (
                    d2d.rt.CreateSolidColorBrush(&rgb(0.98, 0.98, 0.98), None),
                    d2d.rt.CreateSolidColorBrush(&rgb(0.0, 0.47, 0.84), None),
                    d2d.rt.CreateSolidColorBrush(&rgb(0.12, 0.12, 0.12), None),
                    d2d.rt.CreateSolidColorBrush(&rgb(1.0, 1.0, 1.0), None),
                ) else {
                    let _ = d2d.rt.EndDraw(None, None);
                    return false;
                };
                let w = shown.w_dip as f32;
                let h = list_size(&vec![0; shown.view.items.len()]).1 as f32;
                d2d.rt.FillRectangle(
                    &D2D_RECT_F {
                        left: 0.0,
                        top: 0.0,
                        right: w,
                        bottom: h,
                    },
                    &bg,
                );
                for (i, (glyph, _)) in shown.view.items.iter().enumerate() {
                    let top = row_top(i) as f32;
                    let bottom = top + ROW_H as f32;
                    let selected = i == shown.view.selected;
                    if selected {
                        d2d.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: PAD as f32,
                                    top: top + 1.0,
                                    right: w - PAD as f32,
                                    bottom: bottom - 1.0,
                                },
                                radiusX: 5.0,
                                radiusY: 5.0,
                            },
                            &sel,
                        );
                    }
                    let glyph_u16: Vec<u16> = glyph.encode_utf16().collect();
                    d2d.rt.DrawText(
                        &glyph_u16,
                        &d2d.emoji_fmt,
                        &D2D_RECT_F {
                            left: PAD as f32,
                            top,
                            right: (PAD + GLYPH_COL) as f32,
                            bottom,
                        },
                        &white,
                        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                    let label_u16: Vec<u16> = shown.view.label(i).encode_utf16().collect();
                    d2d.rt.DrawText(
                        &label_u16,
                        &d2d.ui_fmt,
                        &D2D_RECT_F {
                            left: (PAD + GLYPH_COL) as f32,
                            top,
                            right: w - PAD as f32,
                            bottom,
                        },
                        if selected { &white } else { &fg },
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                let end = d2d.rt.EndDraw(None, None);
                let _ = d2d
                    .rt
                    .BindDC(windows::Win32::Graphics::Gdi::HDC::default(), &rc);
                end.is_ok()
            }
        })
    }

    /// Fallback GDI (khi không có D2D): emoji đơn sắc, cùng bố cục dọc.
    unsafe fn paint_gdi(hwnd: HWND, hdc: windows::Win32::Graphics::Gdi::HDC) {
        SHOWN.with(|c| {
            let borrowed = c.borrow();
            let Some(shown) = borrowed.as_ref() else {
                return;
            };
            let dpi = shown.dpi;
            let mut rc: RECT = RECT::default();
            unsafe {
                let _ = GetClientRect(hwnd, &mut rc);
                let brush = GetSysColorBrush(windows::Win32::Graphics::Gdi::SYS_COLOR_INDEX(15));
                FillRect(hdc, &rc, brush);
            }
            let font = unsafe {
                CreateFontW(
                    -scale(13, dpi),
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
            for (i, (glyph, _)) in shown.view.items.iter().enumerate() {
                let top = scale(row_top(i), dpi);
                let mut cell = RECT {
                    left: scale(PAD, dpi),
                    top,
                    right: rc.right - scale(PAD, dpi),
                    bottom: top + scale(ROW_H, dpi),
                };
                unsafe {
                    if i == shown.view.selected {
                        let brush =
                            CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x00D77800));
                        FillRect(hdc, &cell, brush);
                        let _ = DeleteObject(brush.into());
                        SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x00FFFFFF));
                    } else {
                        SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x00201F1E));
                    }
                }
                let text = format!("{glyph}  {}", shown.view.label(i));
                let mut wide: Vec<u16> = text.encode_utf16().collect();
                cell.left += scale(4, dpi);
                unsafe {
                    DrawTextW(
                        hdc,
                        &mut wide,
                        &mut cell,
                        DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                    );
                }
            }
            unsafe {
                SelectObject(hdc, old);
                let _ = DeleteObject(font.into());
            }
        });
    }

    /// Vùng làm việc của monitor chứa điểm (toạ độ tuyệt đối, đa màn hình).
    fn work_area(x: i32, y: i32) -> (i32, i32, i32, i32) {
        unsafe {
            let mon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(mon, &mut mi).as_bool() {
                let r = mi.rcWork;
                (r.left, r.top, r.right, r.bottom)
            } else {
                (
                    0,
                    0,
                    GetSystemMetrics(SM_CXSCREEN),
                    GetSystemMetrics(SM_CYSCREEN),
                )
            }
        }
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

        /// Hiện HOẶC cập nhật bảng tại `anchor` (rect caret, screen coords). QA-106: mọi lần cập
        /// nhật đều đo lại chữ và đổi kích thước cửa sổ theo đúng danh sách mới (không giữ kích
        /// thước cũ); bảng đứng yên theo caret của lần hiện đầu khi vẫn cùng dòng.
        pub fn show(&self, view: &InlineEmojiView, anchor: (i32, i32, i32, i32)) {
            let hwnd = self.get_or_create_hwnd();
            if hwnd.0.is_null() {
                return;
            }
            let dpi = crate::emoji_picker::win::window_dpi_safe(hwnd);
            let widths: Vec<i32> = (0..view.items.len())
                .map(|i| measure_label(&view.label(i)))
                .collect();
            let (w_dip, h_dip) = list_size(&widths);
            // WS_BORDER: thêm 1 px mỗi cạnh để vùng client đúng kích thước DIP.
            let (w_px, h_px) = (scale(w_dip, dpi) + 2, scale(h_dip, dpi) + 2);
            let visible = unsafe { IsWindowVisible(hwnd).as_bool() };
            let prev = SHOWN.with(|c| c.borrow().as_ref().map(|s| (s.anchor, s.owner)));
            let (anchor, owner) = match prev {
                Some((a, owner)) if visible && a.1 == anchor.1 => (a, owner),
                _ => (anchor, unsafe { GetForegroundWindow() }.0 as isize),
            };
            let work = work_area(anchor.0 + (anchor.2 - anchor.0) / 2, anchor.1);
            let (x, y) = place(anchor, w_px, h_px, work);
            SHOWN.with(|c| {
                *c.borrow_mut() = Some(Shown {
                    view: view.clone(),
                    w_dip,
                    dpi,
                    anchor,
                    owner,
                })
            });
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    x,
                    y,
                    w_px,
                    h_px,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                let _ = InvalidateRect(Some(hwnd), None, false);
                if !visible {
                    let _ = SetTimer(Some(hwnd), TIMER_WATCHDOG, WATCHDOG_MS, None);
                }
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
        assert_eq!(v.label(0), ":smile:");
        assert_eq!(v.label(7), "");
        assert!(InlineEmojiView::from_cmd(&[], 0).is_none());
    }

    /// QA-106 dương: kích thước đổi theo danh sách MỚI — thêm mục ⇒ cao hơn, nhãn dài ⇒ rộng hơn.
    #[test]
    fn qa106_kich_thuoc_theo_danh_sach_moi() {
        let short = vec![estimate_text_w(":joy:"); 3];
        let more = vec![estimate_text_w(":joy:"); 9];
        let long = vec![estimate_text_w(":smiling_face_with_heart_eyes:"); 3];
        let (w3, h3) = list_size(&short);
        let (w9, h9) = list_size(&more);
        let (wl, hl) = list_size(&long);
        assert_eq!(h3, PAD * 2 + ROW_H * 3);
        assert_eq!(h9, PAD * 2 + ROW_H * 9);
        assert_eq!(w3, w9, "cùng nhãn ⇒ cùng rộng");
        assert!(wl > w3, "nhãn dài hơn ⇒ bảng rộng hơn (không cắt chữ)");
        assert_eq!(hl, h3);
        // Nhãn dài nhất vừa trong vùng chữ.
        assert!(wl - PAD * 2 - GLYPH_COL >= estimate_text_w(":smiling_face_with_heart_eyes:"));
    }

    /// QA-106 biên: rộng bị kẹp [MIN_W, MAX_W]; 0 mục vẫn cao tối thiểu 1 hàng.
    #[test]
    fn qa106_bien_kep_rong_va_cao() {
        assert_eq!(list_size(&[1]).0, MIN_W);
        assert_eq!(list_size(&[10_000]).0, MAX_W);
        assert_eq!(list_size(&[]).1, PAD * 2 + ROW_H);
    }

    /// Hit-test dọc: dương từng hàng; âm ngoài bảng / đệm trên / dưới hàng cuối.
    #[test]
    fn hit_test_doc_theo_hang() {
        let (w, _) = list_size(&[60, 60, 60]);
        assert_eq!(hit_test(3, w, 10, row_top(0) + 1), Some(0));
        assert_eq!(hit_test(3, w, 10, row_top(1) + ROW_H / 2), Some(1));
        assert_eq!(hit_test(3, w, w - 1, row_top(2) + ROW_H - 1), Some(2));
        assert_eq!(hit_test(3, w, 10, row_top(3) + 1), None, "dưới hàng cuối");
        assert_eq!(hit_test(3, w, 10, PAD - 1), None, "đệm trên");
        assert_eq!(hit_test(3, w, -1, row_top(0) + 1), None);
        assert_eq!(hit_test(3, w, w, row_top(0) + 1), None);
    }

    #[test]
    fn place_prefers_below_caret_and_flips_on_overflow() {
        let work = (0, 0, 1920, 1040);
        // Đủ chỗ: dưới caret.
        assert_eq!(place((100, 100, 110, 120), 200, 100, work), (100, 122));
        // Tràn phải: dời sang trái, vẫn trong vùng làm việc.
        assert_eq!(place((1800, 100, 1810, 120), 200, 100, work), (1720, 122));
        // Tràn dưới: hiện trên caret.
        assert_eq!(place((100, 1000, 110, 1020), 200, 100, work), (100, 898));
    }

    /// Biên đa màn hình: monitor trái có toạ độ âm — bảng không bị kéo về x = 0 của màn hình chính.
    #[test]
    fn place_monitor_toa_do_am() {
        let work = (-1920, 0, 0, 1040);
        assert_eq!(place((-500, 100, -490, 120), 200, 100, work), (-500, 122));
        assert_eq!(place((-50, 100, -40, 120), 200, 100, work), (-200, 122));
    }

    /// QA-108 (E154) dương: đo được caret ⇒ dùng đúng caret đó, bỏ qua bản nhớ cũ (kể cả cùng cửa sổ).
    #[test]
    fn e154_duong_caret_do_duoc_luon_thang() {
        let caret = (950, 440, 951, 470);
        let old = (10, 300, 11, 330);
        assert_eq!(pick_anchor(Some(caret), None, 0x10), Some(caret));
        assert_eq!(
            pick_anchor(Some(caret), Some((0x10, old, 0)), 0x10),
            Some(caret)
        );
    }

    /// QA-108 (E154) dương: Teams/WebView2 tạm báo "chưa có layout" ⇒ dùng caret đúng gần nhất của
    /// CÙNG cửa sổ — không neo vào góc dưới-trái cả cửa sổ ứng dụng như trước.
    #[test]
    fn e154_duong_app_tam_khong_tra_caret_dung_caret_gan_nhat() {
        let last = (950, 440, 951, 470);
        assert_eq!(pick_anchor(None, Some((0x10, last, 120)), 0x10), Some(last));
    }

    /// QA-108 (E154) âm: không đo được và không có bản nhớ hợp lệ ⇒ KHÔNG hiện (thà không hiện còn
    /// hơn hiện xa chỗ gõ): khác cửa sổ, không rõ cửa sổ, chưa từng đo.
    #[test]
    fn e154_am_khong_co_caret_tin_cay_thi_khong_hien() {
        let last = (950, 440, 951, 470);
        assert_eq!(pick_anchor(None, None, 0x10), None);
        assert_eq!(
            pick_anchor(None, Some((0x20, last, 10)), 0x10),
            None,
            "khác cửa sổ"
        );
        assert_eq!(
            pick_anchor(None, Some((0, last, 10)), 0),
            None,
            "không rõ cửa sổ"
        );
    }

    /// QA-108 (E154) biên: đúng hạn nhớ vẫn dùng, quá 1 ms là bỏ.
    #[test]
    fn e154_bien_han_nho_caret() {
        let last = (950, 440, 951, 470);
        assert_eq!(
            pick_anchor(None, Some((0x10, last, ANCHOR_CACHE_MS)), 0x10),
            Some(last)
        );
        assert_eq!(
            pick_anchor(None, Some((0x10, last, ANCHOR_CACHE_MS + 1)), 0x10),
            None
        );
    }

    #[test]
    fn scale_theo_dpi() {
        assert_eq!(scale(ROW_H, 96), ROW_H);
        assert_eq!(scale(ROW_H, 144), 42);
        assert_eq!(scale(ROW_H, 192), 56);
    }
}
