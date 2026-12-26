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
    /// EMOJI-6f: dòng cuối (shortcode rỗng) là "Mở bảng emoji đầy đủ…" — chữ lấy từ danh mục chung.
    #[must_use]
    pub fn label(&self, idx: usize) -> String {
        match self.items.get(idx) {
            Some((g, s)) if textvn_session::emoji::is_more_row(g, s) => {
                crate::ui_strings_generated::EMOJI_INLINE_MORE.to_string()
            }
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
/// Dòng đầu bảng: biểu tượng TextVN mờ + tên (BRAND-1), không bấm được (DIP).
pub const HEAD_H: i32 = 20;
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
    let h = PAD * 2 + HEAD_H + ROW_H * text_widths.len().max(1) as i32;
    (w, h)
}

/// Đỉnh hàng `i` (DIP).
#[must_use]
pub fn row_top(i: usize) -> i32 {
    PAD + HEAD_H + ROW_H * i as i32
}

/// Hit-test thuần (DIP): chỉ số hàng tại `(x, y)` trong bảng `n` mục rộng `w`.
#[must_use]
pub fn hit_test(n: usize, w: i32, x: i32, y: i32) -> Option<usize> {
    if x < 0 || x >= w || y < row_top(0) {
        return None;
    }
    let i = ((y - row_top(0)) / ROW_H) as usize;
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

// QA-108 (E154): quyết định chỗ neo bảng `:` là nguyên lý popup dùng chung (G22) — một nguồn ở
// `textvn_session::emoji::{pick_anchor, ANCHOR_CACHE_MS}`; adapter chỉ đo caret và gọi.
pub use textvn_session::emoji::{pick_anchor, CachedAnchor, ScreenRect};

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
        HEAD_H, PAD, ROW_H,
    };
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use textvn_win_ui::{brand, warm};
    use windows::core::w;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D_RECT_F};
    use windows::Win32::Graphics::Direct2D::{
        ID2D1DCRenderTarget, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
        D2D1_ROUNDED_RECT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        IDWriteFactory, IDWriteTextFormat, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_MEASURING_MODE_NATURAL,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_METRICS, DWRITE_WORD_WRAPPING_NO_WRAP,
    };
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
        GetMonitorInfoW, GetSysColor, GetSysColorBrush, InvalidateRect, MonitorFromPoint,
        SelectObject, SetBkMode, SetTextColor, ValidateRect, DEFAULT_CHARSET, DT_END_ELLIPSIS,
        DT_LEFT, DT_SINGLELINE, DT_VCENTER, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT,
        TRANSPARENT,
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
    /// E223: chờ thư viện vẽ nạp xong rồi đo và vẽ lại.
    const TIMER_WARM: usize = 0x6E6A;
    const WATCHDOG_MS: u32 = 500; // hygiene-session: os (watchdog Win32 doi app foreground — TSF khong bao doi app)

    /// Callback click chọn mục — adapter đăng ký từ tip.rs (giữ Weak<TsfShared>). Trả `true` khi sự
    /// kiện `EmojiAccept` ĐÃ tới session (session sẽ ẩn bảng + chèn glyph).
    pub type AcceptSink = Box<dyn Fn(u32) -> bool>;

    thread_local! {
        static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
        static ACCEPT_SINK: RefCell<Option<AcceptSink>> = const { RefCell::new(None) };
        /// E175: `ID2D1DCRenderTarget` là STA COM ⇒ mỗi thread UI có thể hiện tạo riêng, không dùng `OnceLock` toàn cục.
        static INLINE_D2D: std::cell::OnceCell<Option<InlineD2d>> = const { std::cell::OnceCell::new() };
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
        /// E214: số nhịp liên tiếp thấy foreground khác app chủ.
        away_ticks: u8,
        /// E229: bấm chuột ra ngoài bảng ⇒ đóng.
        clicks: textvn_win_ui::sys::ClickWatch,
        /// Cú bấm vừa rồi nằm trong bảng (đã xử lý ở `WM_LBUTTONDOWN`).
        own_click: bool,
    }

    fn dispatch_accept(idx: u32) -> bool {
        ACCEPT_SINK.with(|cell| {
            cell.try_borrow()
                .ok()
                .and_then(|s| s.as_ref().map(|sink| sink(idx)))
                .unwrap_or(false)
        })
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
        if textvn_win_ui::sys::keep_unminimized(hwnd, msg, wparam) {
            return LRESULT(0);
        }
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match msg {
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
                    c.try_borrow_mut().ok()?.as_mut().and_then(|s| {
                        s.own_click = true;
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
            WM_TIMER if wparam.0 == TIMER_WARM => {
                if warm::warm(Duration::ZERO) {
                    unsafe {
                        let _ = KillTimer(Some(hwnd), TIMER_WARM);
                    }
                    let shown = SHOWN.with(|c| {
                        let s = c.try_borrow().ok()?;
                        s.as_ref().map(|s| (s.view.clone(), s.anchor))
                    });
                    if let Some((view, anchor)) = shown {
                        show_at(hwnd, &view, anchor);
                    }
                }
                LRESULT(0)
            }
            WM_TIMER => {
                if wparam.0 == TIMER_WATCHDOG {
                    // Đổi app foreground hoặc bấm chuột ra ngoài ⇒ ẩn (giống overlay). Session biết ở phím kế
                    // (`Session::inline_emoji_lost`).
                    let fg = unsafe { GetForegroundWindow() }.0 as isize;
                    let lost = SHOWN.with(|c| {
                        let mut slot = c.try_borrow_mut().ok()?;
                        let s = slot.as_mut()?;
                        let own = std::mem::take(&mut s.own_click);
                        let away = crate::overlay::left_app(&mut s.away_ticks, fg, s.owner);
                        Some((s.clicks.clicked() && !own) || away)
                    });
                    if lost == Some(true) {
                        hide_hwnd(hwnd);
                    }
                }
                LRESULT(0)
            }
            WM_DESTROY | WM_NCDESTROY => LRESULT(0),
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }))
        .unwrap_or_else(|_| unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) })
    }

    fn hide_hwnd(hwnd: HWND) {
        SHOWN.with(|c| {
            if let Ok(mut slot) = c.try_borrow_mut() {
                *slot = None;
            }
        });
        unsafe {
            let _ = KillTimer(Some(hwnd), TIMER_WATCHDOG);
            let _ = KillTimer(Some(hwnd), TIMER_WARM);
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }

    /// Tài nguyên D2D/DWrite dùng chung trong MỘT thread UI cho popup inline.
    struct InlineD2d {
        rt: ID2D1DCRenderTarget,
        dwrite: IDWriteFactory,
        emoji_fmt: IDWriteTextFormat,
        ui_fmt: IDWriteTextFormat,
    }

    /// `None` = máy không có D2D, hoặc thư viện vẽ còn đang nạp ở luồng riêng (E223: không nạp trên luồng gõ).
    fn with_inline_d2d<R>(f: impl FnOnce(&InlineD2d) -> R) -> Option<R> {
        if !warm::warm(Duration::ZERO) {
            return None;
        }
        INLINE_D2D.with(|cell| {
            let init = cell.get_or_init(|| unsafe {
                let rt = textvn_win_ui::render::software_dc_target()?;
                let dwrite: IDWriteFactory = textvn_win_ui::sys::lazy_dwrite_create_factory()?;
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
            });
            init.as_ref().map(f)
        })
    }

    /// Bề rộng chữ (DIP) đo thật bằng DirectWrite; không có D2D ⇒ ước lượng.
    fn measure_label(label: &str) -> i32 {
        let wide: Vec<u16> = label.encode_utf16().collect();
        with_inline_d2d(|d2d| unsafe {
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
        })
        .unwrap_or_else(|| estimate_text_w(label))
    }

    /// Vẽ bảng inline: nền + mỗi hàng "glyph  :shortcode:" (hàng chọn nền xanh bo góc). Emoji màu
    /// thật qua D2D (`ENABLE_COLOR_FONT`); thiếu D2D thì fallback GDI (emoji đơn sắc).
    unsafe fn paint(hwnd: HWND, hdc: windows::Win32::Graphics::Gdi::HDC) {
        if with_inline_d2d(|d2d| unsafe { paint_d2d(hwnd, hdc, d2d) }) == Some(true) {
            let _ = ValidateRect(Some(hwnd), None);
            return;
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
            let Ok(borrowed) = c.try_borrow() else {
                return false;
            };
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
                let (Ok(bg), Ok(sel), Ok(fg), Ok(white), Ok(muted)) = (
                    d2d.rt.CreateSolidColorBrush(&rgb(0.98, 0.98, 0.98), None),
                    d2d.rt.CreateSolidColorBrush(&rgb(0.0, 0.47, 0.84), None),
                    d2d.rt.CreateSolidColorBrush(&rgb(0.12, 0.12, 0.12), None),
                    d2d.rt.CreateSolidColorBrush(&rgb(1.0, 1.0, 1.0), None),
                    d2d.rt.CreateSolidColorBrush(&rgb(0.55, 0.55, 0.55), None),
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
                // BRAND-1: biểu tượng mờ giữa cột emoji, tên thẳng cột chữ.
                brand::draw_d2d(
                    &d2d.rt,
                    (PAD + (GLYPH_COL - brand::SIZE) / 2) as f32,
                    (PAD + (HEAD_H - brand::SIZE) / 2) as f32,
                    shown.dpi,
                );
                let name: Vec<u16> = brand::NAME.encode_utf16().collect();
                d2d.rt.DrawText(
                    &name,
                    &d2d.ui_fmt,
                    &D2D_RECT_F {
                        left: (PAD + GLYPH_COL) as f32,
                        top: PAD as f32,
                        right: w - PAD as f32,
                        bottom: (PAD + HEAD_H) as f32,
                    },
                    &muted,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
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
            let Ok(borrowed) = c.try_borrow() else {
                return;
            };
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
                let color = GetSysColor(windows::Win32::Graphics::Gdi::SYS_COLOR_INDEX(15));
                brand::draw_gdi(
                    hdc,
                    scale(PAD + (GLYPH_COL - brand::SIZE) / 2, dpi),
                    scale(PAD + (HEAD_H - brand::SIZE) / 2, dpi),
                    dpi,
                    [color as u8, (color >> 8) as u8, (color >> 16) as u8],
                );
                SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x006E6E6E));
                let mut name: Vec<u16> = brand::NAME.encode_utf16().collect();
                let mut head = RECT {
                    left: scale(PAD + GLYPH_COL, dpi),
                    top: scale(PAD, dpi),
                    right: rc.right - scale(PAD, dpi),
                    bottom: scale(PAD + HEAD_H, dpi),
                };
                DrawTextW(
                    hdc,
                    &mut name,
                    &mut head,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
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

    /// Đo chữ, đặt kích thước và hiện bảng.
    fn show_at(hwnd: HWND, view: &InlineEmojiView, anchor: (i32, i32, i32, i32)) {
        let dpi = textvn_win_ui::sys::dpi_at_anchor(hwnd, anchor.0, anchor.3);
        let widths: Vec<i32> = (0..view.items.len())
            .map(|i| measure_label(&view.label(i)))
            .collect();
        let (w_dip, h_dip) = list_size(&widths);
        // WS_BORDER: thêm 1 px mỗi cạnh để vùng client đúng kích thước DIP.
        let (w_px, h_px) = (scale(w_dip, dpi) + 2, scale(h_dip, dpi) + 2);
        let visible = unsafe { IsWindowVisible(hwnd).as_bool() };
        let prev = SHOWN.with(|c| {
            c.try_borrow()
                .ok()
                .and_then(|s| s.as_ref().map(|v| (v.anchor, v.owner)))
        });
        let (anchor, owner) = match prev {
            Some((a, owner)) if visible && a.1 == anchor.1 => (a, owner),
            _ => (anchor, unsafe { GetForegroundWindow() }.0 as isize),
        };
        let work = work_area(anchor.0 + (anchor.2 - anchor.0) / 2, anchor.1);
        let (x, y) = place(anchor, w_px, h_px, work);
        SHOWN.with(|c| {
            if let Ok(mut slot) = c.try_borrow_mut() {
                *slot = Some(Shown {
                    view: view.clone(),
                    w_dip,
                    dpi,
                    anchor,
                    owner,
                    away_ticks: 0,
                    clicks: textvn_win_ui::sys::ClickWatch::start(),
                    own_click: false,
                });
            }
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
            if !warm::warm(Duration::ZERO) {
                let _ = SetTimer(Some(hwnd), TIMER_WARM, warm::POLL_MS, None);
            }
            if !visible {
                let _ = SetTimer(Some(hwnd), TIMER_WATCHDOG, WATCHDOG_MS, None);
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
            ACCEPT_SINK.with(|cell| {
                if let Ok(mut slot) = cell.try_borrow_mut() {
                    *slot = Some(sink);
                }
            });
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
            // Máy đã nóng: xong trong hạn chờ, đo chữ đúng ngay lần đầu.
            if !self.is_visible() {
                let _ = warm::warm(warm::GRACE);
            }
            show_at(hwnd, view, anchor);
        }

        /// Ảnh tài liệu (`examples/doc_snapshot.rs`): cửa sổ đã tạo, nếu có.
        pub fn hwnd(&self) -> Option<HWND> {
            let h = self.hwnd.get();
            (!h.0.is_null()).then_some(h)
        }

        pub fn hide(&self) {
            SHOWN.with(|c| {
                if let Ok(mut slot) = c.try_borrow_mut() {
                    *slot = None;
                }
            });
            let hwnd = self.hwnd.get();
            if !hwnd.0.is_null() && unsafe { IsWindow(Some(hwnd)).as_bool() } {
                unsafe {
                    let _ = KillTimer(Some(hwnd), TIMER_WATCHDOG);
                    let _ = KillTimer(Some(hwnd), TIMER_WARM);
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
        vec![("😃", "smile"), ("😂", "joy"), ("😍", "heart_eyes")]
    }

    #[test]
    fn view_from_cmd_maps_items_and_clamps_selected() {
        let v = InlineEmojiView::from_cmd(&cmd_items(), 9).expect("view");
        assert_eq!(v.items.len(), 3);
        assert_eq!(v.selected, 2);
        assert_eq!(v.label(0), ":smile:");
        assert_eq!(v.label(7), "");
        // EMOJI-6f: dòng cuối shortcode rỗng ⇒ chữ "Mở bảng emoji đầy đủ…" (không phải `::`).
        let mut items = cmd_items();
        items.push((textvn_session::emoji::INLINE_MORE_GLYPH, ""));
        let v = InlineEmojiView::from_cmd(&items, 3).expect("view");
        assert_eq!(v.label(3), crate::ui_strings_generated::EMOJI_INLINE_MORE);
        assert!(!v.label(3).contains("::"));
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
        assert_eq!(h3, PAD * 2 + HEAD_H + ROW_H * 3);
        assert_eq!(h9, PAD * 2 + HEAD_H + ROW_H * 9);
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
        assert_eq!(list_size(&[]).1, PAD * 2 + HEAD_H + ROW_H);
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
        // BRAND-1: bấm vào dòng biểu tượng không chọn mục nào.
        assert_eq!(hit_test(3, w, 10, PAD), None);
        assert_eq!(
            hit_test(3, w, 10, row_top(0) - 1),
            None,
            "sát trên hàng đầu"
        );
        assert_eq!(hit_test(3, w, 10, row_top(0)), Some(0));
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

    #[test]
    fn scale_theo_dpi() {
        assert_eq!(scale(ROW_H, 96), ROW_H);
        assert_eq!(scale(ROW_H, 144), 42);
        assert_eq!(scale(ROW_H, 192), 56);
    }
}
