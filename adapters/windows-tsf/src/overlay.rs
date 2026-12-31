// SPDX-License-Identifier: GPL-3.0-or-later
//! Overlay Trợ lý ngữ pháp cho Windows TSF (AS-030 · D4 / D30 / D38).
//!
//! **D30:** Windows dùng **overlay tự vẽ** (không `ITfCandidateListUI`), hiện
//! cạnh caret của app đang gõ. Panel vẽ đúng spec `textvn-cli assist show`:
//! câu vừa gõ + lỗi **gạch chân đỏ ngay trong overlay** (D4: không sửa format
//! của app) + thông điệp tiếng Việt + 1–3 gợi ý.
//!
//! Bất biến:
//! - **Không chiếm focus**: `WS_EX_NOACTIVATE` + `ShowWindow(SW_SHOWNOACTIVATE)`
//!   + `WM_MOUSEACTIVATE → MA_NOACTIVATE`; vùng tương tác nhận click
//!     (vòng 27), vùng còn lại `HTTRANSPARENT` (click xuyên qua = đóng panel).
//! - **Không vào accessibility tree** (Fassist-23): `WS_EX_TOOLWINDOW` (không
//!   Alt+Tab) + `WM_GETOBJECT → 0` (không cấp MSAA/UIA object) + không bao giờ
//!   gọi `NotifyWinEvent`/UIA provider ⇒ app khác không đọc được câu qua a11y.
//! - **Tự tắt**: click chuột (ngoài hoặc trong panel), 8 s không tương tác
//!   ([`crate::assist::OVERLAY_IDLE_MS`]), app đổi foreground, gõ tiếp
//!   (`key_event` gọi `hide`), app đổi focus (`tip::OnSetFocus`), `Esc`.
//! - **Không gọi lại COM/TSF** từ window proc/timer (P4-10 · reentrancy): panel
//!   chỉ giữ model RAM ([`OverlayView`]) + Win32/GDI. Mọi lời gọi TSF nằm ở
//!   `edit_session`, trước/sau khi hiện panel.
//! - **Fail-open**: API Win32/GDI lỗi → im lặng bỏ qua, không bao giờ làm app sập.

use crate::assist::OverlayView;
#[cfg(windows)]
use crate::assist::{MAX_OVERLAY_SENTENCE_CHARS, OVERLAY_IDLE_MS};
#[cfg(windows)]
use std::cell::RefCell;

#[cfg(windows)]
use std::cell::Cell;
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::core::*;
#[cfg(windows)]
use windows::Win32::Foundation::*;
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::*;
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(windows)]
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::*;

/// Vị trí neo của panel (toạ độ màn hình) — kiểu thuần để phần còn lại của
/// crate không phụ thuộc `RECT` của Win32.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Anchor {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Anchor {
    pub fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Rect hợp lệ (caret rect từ `ITfContextView::GetTextExt`).
    pub fn is_valid(self) -> bool {
        self.right > self.left && self.bottom > self.top
    }

    /// Rect caret (toạ độ MÀN HÌNH) → anchor. Caret rỗng thường cho rect **bề
    /// rộng 0** (RichEdit, Notepad Win11) — vẫn là vị trí đúng, chỉ nới cho có
    /// kích thước (R2-125: trước đây bị loại → panel không bao giờ hiện). Rect
    /// toàn 0 / ngược chiều = app không đo được.
    pub fn from_caret_rect(left: i32, top: i32, right: i32, bottom: i32) -> Option<Anchor> {
        if (left, top, right, bottom) == (0, 0, 0, 0) || right < left || bottom < top {
            return None;
        }
        let mut a = Anchor::new(left, top, right, bottom);
        if a.right == a.left {
            a.right = a.left + 1;
        }
        if a.bottom == a.top {
            a.bottom = a.top + 16;
        }
        Some(a)
    }

    /// Không đo được caret: neo **góc dưới-trái bên trong** control đang focus
    /// (toạ độ màn hình) — panel hiện ngay dưới control, hết chỗ thì lật lên
    /// trong control (`place`). Thà gần đúng còn hơn không hiện gì (R2-125).
    pub fn inside_bottom_left(left: i32, top: i32, right: i32, bottom: i32) -> Option<Anchor> {
        if right <= left || bottom <= top {
            return None;
        }
        let x = left + ((right - left) / 2).min(12);
        let y = bottom - 2;
        Some(Anchor::new(x, (y - 16).max(top), x + 1, y))
    }
}

#[cfg(windows)]
const OVERLAY_CLASS_NAME: PCWSTR = windows::core::w!("TextVNAssistOverlay");
#[cfg(windows)]
const TIMER_WATCHDOG: usize = 1001;
/// Nhịp kiểm tra tự tắt (click / focus / hết 8 s) — không cần chính xác cao.
#[cfg(windows)]
const WATCHDOG_INTERVAL_MS: u32 = 200;

#[cfg(windows)]
const PAD: i32 = 14;
#[cfg(windows)]
const LINE_H: i32 = 28;
#[cfg(windows)]
const HINT_H: i32 = 24;
/// Dòng tổng kết "N lỗi trong câu vừa gõ" (vòng 26 — kiểu Grammarly).
#[cfg(windows)]
const HEADER_H: i32 = 30;
#[cfg(windows)]
const MIN_W: i32 = 340;
#[cfg(windows)]
const MAX_W: i32 = 760;

/// Kích thước panel đã scale theo DPI của monitor đang neo (vòng 32 — audit
/// F-C: consts cố định 96-DPI làm panel nhỏ ~2/3 so với chữ của app ở màn
/// 150 %; B10 đã scale 3 cửa sổ settings/tray nhưng panel assist bị sót).
/// Mọi công thức layout/paint/hit-test lấy số liệu từ ĐÂY, không dùng consts
/// trực tiếp nữa.
#[cfg(windows)]
struct Metrics {
    pad: i32,
    line_h: i32,
    hint_h: i32,
    header_h: i32,
    min_w: i32,
    max_w: i32,
    font_main: i32,
    font_small: i32,
    font_header: i32,
    font_btn: i32,
    btn_pad: i32,
    /// Biểu tượng TextVN đầu bảng (BRAND-1) và khoảng cách tới chữ.
    icon: i32,
    icon_gap: i32,
    dpi: i32,
}

#[cfg(windows)]
fn metrics_for_hwnd(hwnd: HWND) -> Metrics {
    // Panel luôn PerMonitorV2-aware qua manifest host; fail/Win10-1507 → 96.
    metrics_for_dpi(textvn_win_ui::sys::window_dpi_safe(hwnd) as u32)
}

/// Số liệu panel cho một DPI (thuần — test được, REG-2/R2-127).
#[cfg(windows)]
fn metrics_for_dpi(dpi: u32) -> Metrics {
    let s = |v: i32| (((v as i64) * (dpi as i64) + 48) / 96) as i32;
    Metrics {
        pad: s(PAD),
        line_h: s(LINE_H),
        hint_h: s(HINT_H),
        header_h: s(HEADER_H),
        min_w: s(MIN_W),
        max_w: s(MAX_W),
        // R2-127 (chủ repo 2026-10-26: "popup hơi khó nhìn, cho to ra"):
        // chữ chính 15→20 px, phụ 12→15, tiêu đề 14→18 (≈1,3×, cùng tỉ lệ).
        font_main: s(20),
        font_small: s(15),
        font_header: s(18),
        font_btn: s(16),
        btn_pad: s(20),
        icon: s(textvn_win_ui::brand::SIZE),
        icon_gap: s(8),
        dpi: dpi as i32,
    }
}

#[cfg(windows)]
const COLOR_BG: COLORREF = COLORREF(0x00F8_F9FA);
/// `COLOR_BG` theo thứ tự R, G, B (nền đặt biểu tượng mờ).
#[cfg(windows)]
const COLOR_BG_RGB: [u8; 3] = [
    COLOR_BG.0 as u8,
    (COLOR_BG.0 >> 8) as u8,
    (COLOR_BG.0 >> 16) as u8,
];
#[cfg(windows)]
const COLOR_BORDER: COLORREF = COLORREF(0x00DC_D7D2);
#[cfg(windows)]
const COLOR_TEXT: COLORREF = COLORREF(0x0020_2020);
#[cfg(windows)]
const COLOR_MUTED: COLORREF = COLORREF(0x0060_6060);
#[cfg(windows)]
const COLOR_ERROR: COLORREF = COLORREF(0x0025_25D9);
#[cfg(windows)]
const COLOR_SELECTED_BG: COLORREF = COLORREF(0x00FE_F0E8);

/// Hành động chuột trên panel (vòng 27 — "như Grammarly": bấm vào được).
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayMouseAction {
    /// Chọn lỗi thứ `i` (click lên từ gạch chân / dòng lỗi chưa chọn).
    Select(usize),
    /// Áp gợi ý của lỗi thứ `i` (click lần nữa trên lỗi đang chọn).
    Apply(usize),
    /// Nút "Sửa tất cả" — tự sửa cả câu (như Mode 2 nhưng user chủ động).
    FixAll,
}

/// Kết quả hit-test thuần — test được không cần Win32.
///
/// - Click vào nút "Sửa tất cả" → [`OverlayMouseAction::FixAll`].
/// - Click vào dòng lỗi `i`: chưa chọn → Select(i); đang chọn → Apply(i).
/// - Click lên ký tự trong span của lỗi `i`: chưa chọn → Select(i);
///   đang chọn → Apply(i).
/// - Ngoài các vùng trên → `None` (click xuyên qua panel).
///
/// Hình học hit-test ghi trong paint (vòng 27) — gom nhóm để hàm hit-test
/// không quá 7 tham số.
#[cfg(windows)]
struct HitGeometry<'a> {
    view: &'a OverlayView,
    skip: usize,
    char_xs: &'a [i32],
    content_top: i32,
    line_h: i32,
    row_rects: &'a [RECT],
    button_rect: Option<RECT>,
    /// Đã có click-chọn trong lần hiện này chưa (vòng 28): `false` → click
    /// lên lỗi được chọn sẵn phải Select chứ không phải Apply.
    mouse_selected: bool,
}

#[cfg(windows)]
fn mouse_hit_test(g: &HitGeometry, x: i32, y: i32) -> Option<OverlayMouseAction> {
    let view = g.view;
    let skip = g.skip;
    let char_xs = g.char_xs;
    let content_top = g.content_top;
    let line_h = g.line_h;
    let row_rects = g.row_rects;
    let button_rect = g.button_rect;
    // 1. Nút "Sửa tất cả".
    if let Some(r) = button_rect {
        if x >= r.left && x <= r.right && y >= r.top && y <= r.bottom {
            return Some(OverlayMouseAction::FixAll);
        }
    }
    // 2. Dòng lỗi: click chọn; click lần nữa trên dòng đang chọn → áp.
    for (i, r) in row_rects.iter().enumerate() {
        if x >= r.left && x <= r.right && y >= r.top && y <= r.bottom {
            return Some(if view.selected == i && g.mouse_selected {
                OverlayMouseAction::Apply(i)
            } else {
                OverlayMouseAction::Select(i)
            });
        }
    }
    // 3. Ký tự trong span lỗi (dòng câu): xác định char index bằng `char_xs`.
    if y >= content_top && y < content_top + line_h && char_xs.len() >= 2 {
        let mut char_idx = None;
        for (ci, w) in char_xs.windows(2).enumerate() {
            if x >= w[0] && x < w[1] {
                char_idx = Some(skip + ci);
                break;
            }
        }
        if let Some(pos) = char_idx {
            for (i, issue) in view.issues.iter().enumerate() {
                if pos >= issue.start && pos < issue.end {
                    return Some(if view.selected == i && g.mouse_selected {
                        OverlayMouseAction::Apply(i)
                    } else {
                        OverlayMouseAction::Select(i)
                    });
                }
            }
        }
    }
    None
}

/// Dispatch hành động chuột về edit_session (gọi từ WndProc — cùng thread UI).
#[cfg(windows)]
fn dispatch_mouse_action(action: OverlayMouseAction) {
    ACTION_SINK.with(|cell| {
        if let Ok(guard) = cell.try_borrow() {
            if let Some(sink) = guard.as_ref() {
                sink(action);
            }
        }
    });
}

/// Model + chủ sở hữu + hạn tự tắt của panel đang hiện (thread UI của app).
#[cfg(windows)]
struct Shown {
    view: OverlayView,
    /// HWND của app lúc hiện panel — foreground đổi ⇒ panel của app cũ phải tắt.
    owner: isize,
    /// `Instant` hết hạn 8 s không tương tác.
    deadline: Instant,
    /// Chỉ **cú bấm mới** mới đóng (giữ chuột từ trước khi panel hiện không làm panel tắt ngay).
    clicks: textvn_win_ui::sys::ClickWatch,
    /// E214: số nhịp watchdog liên tiếp thấy foreground khác app chủ.
    away_ticks: u8,
    /// WM_LBUTTONDOWN vừa được panel xử lý (vùng tương tác) → watchdog
    /// không được coi là click-rời-đi (vòng 28).
    click_handled: bool,
    /// Đã có click-chọn một lỗi lần nào trong lần hiện này (vòng 28):
    /// click ĐẦU TIÊN trên lỗi được chọn sẵn (selected=0) phải là Select
    /// chứ không phải Apply (tránh 1 click vô tình sửa document).
    mouse_selected: bool,
    /// Vòng 26: hình học hit-test ghi trong paint — nút "Sửa tất cả",
    /// các dòng lỗi, toạ độ từng ký tự dòng câu (để bắt click lên từ gạch chân).
    button_rect: Option<RECT>,
    row_rects: Vec<RECT>,
    char_xs: Vec<i32>,
    skip: usize,
    content_top: i32,
    line_h: i32,
}

/// Callback dispatch hành động chuột về edit_session (giữ `Weak<TsfShared>`).
#[cfg(windows)]
type ActionSink = Box<dyn Fn(OverlayMouseAction)>;

#[cfg(windows)]
thread_local! {
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
    /// Đăng ký một lần khi TsfShared dựng — panel không giữ Rc vòng.
    static ACTION_SINK: RefCell<Option<ActionSink>> = const { RefCell::new(None) };
}

/// Panel overlay của MỘT thread UI (TIP in-process: mỗi app một instance).
#[cfg(windows)]
pub struct CandidateOverlay {
    hwnd: Cell<HWND>,
}

/// Thay nội dung bảng đang hiện của luồng này (đổi dòng chọn) và dời hạn tự tắt. Trong sink chuột, cửa sổ tự vẽ lại
/// ngay sau đó.
#[cfg(windows)]
pub fn set_shown_view(view: &OverlayView) {
    SHOWN.with(|cell| {
        if let Ok(mut slot) = cell.try_borrow_mut() {
            if let Some(shown) = slot.as_mut() {
                shown.view = view.clone();
                shown.deadline = Instant::now() + Duration::from_millis(OVERLAY_IDLE_MS);
            }
        }
    });
}

#[cfg(windows)]
impl CandidateOverlay {
    pub fn new() -> Self {
        Self {
            hwnd: Cell::new(HWND::default()),
        }
    }

    /// Ghi hwnd cho selection-check debounce timer (vòng 30 — gọi mỗi lần
    /// hwnd được tạo/làm mới trong `get_or_create_hwnd`).
    fn register_selection_timer(hwnd: HWND) {
        if !hwnd.0.is_null() {
            crate::selection_check::register_timer_hwnd(hwnd.0 as isize);
        }
    }

    /// Đăng ký nơi nhận hành động chuột (gọi MỘT lần khi dựng `TsfShared`;
    /// closure giữ `Weak<TsfShared>` — panel không giữ Rc vòng).
    pub fn set_action_sink(&self, sink: ActionSink) {
        ACTION_SINK.with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                *slot = Some(sink);
            }
        });
    }

    /// Đăng ký window class một lần trong process (fail-open: `false` = bỏ).
    fn ensure_class_registered() -> bool {
        static REGISTERED: AtomicBool = AtomicBool::new(false);
        if REGISTERED.load(Ordering::Acquire) {
            return true;
        }
        unsafe {
            let _ho = crate::trace::handed_over_scope();
            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW,
                lpfnWndProc: Some(overlay_wnd_proc),
                hInstance: hinstance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: OVERLAY_CLASS_NAME,
                ..Default::default()
            };
            if RegisterClassExW(&wc) != 0 || GetLastError() == ERROR_CLASS_ALREADY_EXISTS {
                REGISTERED.store(true, Ordering::Release);
                true
            } else {
                false
            }
        }
    }

    /// Đảm bảo HWND tồn tại cho selection-check debounce timer ngay cả trước
    /// lần hiện popup đầu tiên trong phiên.
    pub fn ensure_timer_hwnd(&self) -> isize {
        self.get_or_create_hwnd().0 as isize
    }

    /// HWND của panel (tạo lần đầu, fail-open: HWND rỗng nếu lỗi).
    fn get_or_create_hwnd(&self) -> HWND {
        let current = self.hwnd.get();
        if !current.0.is_null() && unsafe { IsWindow(Some(current)).as_bool() } {
            Self::register_selection_timer(current);
            return current;
        }
        if !Self::ensure_class_registered() {
            return HWND::default();
        }
        unsafe {
            let _ho = crate::trace::handed_over_scope();
            let hinstance = GetModuleHandleW(None).unwrap_or_default();
            // Tiêu đề KHÔNG chứa nội dung người dùng (Fassist-23): nó là tên
            // window, không phải câu đang sửa.
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                OVERLAY_CLASS_NAME,
                windows::core::w!("TextVN"),
                WS_POPUP | WS_BORDER,
                0,
                0,
                MIN_W,
                80,
                None,
                None,
                Some(hinstance.into()),
                None,
            );
            match hwnd {
                Ok(h) => {
                    self.hwnd.set(h);
                    Self::register_selection_timer(h);
                    h
                }
                Err(_) => HWND::default(),
            }
        }
    }

    /// Hiện (hoặc cập nhật) panel cạnh caret `anchor`, thuộc cửa sổ app `owner`
    /// (`0` = không kiểm tra foreground).
    ///
    /// Gọi **trong `DoEditSession`** — chỉ Win32/GDI, không gọi lại TSF.
    pub fn show(&self, view: &OverlayView, anchor: Anchor, owner: isize) {
        let hwnd = self.get_or_create_hwnd();
        if hwnd.0.is_null() {
            return;
        }
        // QA-107 #1 / E158: đưa panel về màn hình của caret TRƯỚC khi đo (metrics theo DPI cửa sổ).
        let _ = textvn_win_ui::sys::dpi_at_anchor(hwnd, anchor.left, anchor.bottom);
        let m = metrics_for_hwnd(hwnd);
        let (width, height) = measure(hwnd, view);
        let (x, y) = place(hwnd, anchor, width, height);

        SHOWN.with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                *slot = Some(Shown {
                    view: view.clone(),
                    owner,
                    deadline: Instant::now() + Duration::from_millis(OVERLAY_IDLE_MS),
                    clicks: textvn_win_ui::sys::ClickWatch::start(),
                    away_ticks: 0,
                    button_rect: None,
                    row_rects: Vec::new(),
                    char_xs: Vec::new(),
                    skip: 0,
                    content_top: 0,
                    line_h: m.line_h,
                    click_handled: false,
                    mouse_selected: false,
                });
            }
        });

        unsafe {
            let _ho = crate::trace::handed_over_scope();
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(Some(hwnd), None, true);
            let _ = SetTimer(Some(hwnd), TIMER_WATCHDOG, WATCHDOG_INTERVAL_MS, None);
        }
    }

    /// Đổi lỗi đang chọn (↑/↓, Alt+1..3) — vẽ lại, coi như có tương tác (dời
    /// hạn 8 s).
    pub fn set_view(&self, view: &OverlayView) {
        let hwnd = self.hwnd.get();
        if hwnd.0.is_null() || !unsafe { IsWindowVisible(hwnd).as_bool() } {
            return;
        }
        set_shown_view(view);
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, true);
        }
    }

    /// Ghi nhận tương tác (dời hạn 8 s) — không vẽ lại.
    pub fn touch(&self) {
        SHOWN.with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                if let Some(shown) = slot.as_mut() {
                    shown.deadline = Instant::now() + Duration::from_millis(OVERLAY_IDLE_MS);
                }
            }
        });
    }

    /// Ẩn panel + bỏ model (không giữ text người dùng trong RAM lâu hơn cần).
    /// Ảnh tài liệu (`examples/doc_snapshot.rs`): cửa sổ đã tạo, nếu có.
    pub fn hwnd(&self) -> Option<HWND> {
        let h = self.hwnd.get();
        (!h.0.is_null()).then_some(h)
    }

    pub fn hide(&self) {
        SHOWN.with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                *slot = None;
            }
        });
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
        if !hwnd.0.is_null() && unsafe { IsWindow(Some(hwnd)).as_bool() } {
            unsafe { IsWindowVisible(hwnd).as_bool() }
        } else {
            false
        }
    }
}

#[cfg(windows)]
impl Default for CandidateOverlay {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(windows)]
impl Drop for CandidateOverlay {
    fn drop(&mut self) {
        crate::selection_check::cancel_pending();
        let hwnd = self.hwnd.get();
        if !hwnd.0.is_null() && unsafe { IsWindow(Some(hwnd)).as_bool() } {
            let _ = unsafe { DestroyWindow(hwnd) };
        }
        SHOWN.with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                *slot = None;
            }
        });
    }
}

/// Font UI của panel; caller phải `DeleteObject`.
#[cfg(windows)]
unsafe fn create_font(height: i32, weight: FONT_WEIGHT) -> HFONT {
    CreateFontW(
        -height,
        0,
        0,
        0,
        weight.0 as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY,
        DEFAULT_PITCH.0 as u32,
        windows::core::w!("Segoe UI"),
    )
}

/// Bề rộng một dòng chữ bằng font đang chọn trong `dc`.
#[cfg(windows)]
unsafe fn text_width(dc: HDC, text: &str) -> i32 {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut size = SIZE::default();
    if GetTextExtentPoint32W(dc, &units, &mut size).as_bool() {
        size.cx
    } else {
        0
    }
}

/// Kích thước panel theo nội dung (đo trên DC màn hình, không cần HWND).
#[cfg(windows)]
fn measure(hwnd: HWND, view: &OverlayView) -> (i32, i32) {
    let m = metrics_for_hwnd(hwnd);
    let dc = unsafe { GetDC(None) };
    let mut max_w = m.min_w - m.pad * 2;
    let mut text_h = m.line_h;
    if !dc.is_invalid() {
        unsafe {
            let font = create_font(m.font_main, FW_NORMAL);
            let old = SelectObject(dc, font.into());
            let (_, visible) = view.visible_sentence(MAX_OVERLAY_SENTENCE_CHARS);
            let mut sentence_w = 0;
            for ch in visible {
                let mut buf = [0u16; 2];
                let units = ch.encode_utf16(&mut buf);
                let mut size = SIZE::default();
                if GetTextExtentPoint32W(dc, units, &mut size).as_bool() {
                    sentence_w += size.cx;
                    text_h = m.line_h.max(size.cy + 4);
                }
            }
            max_w = max_w.max(sentence_w);
            for i in 0..view.issues.len() {
                let mut text: Vec<u16> = view.issue_line(i).encode_utf16().collect();
                let mut rc = RECT::default();
                let h = DrawTextW(
                    dc,
                    &mut text,
                    &mut rc,
                    DT_CALCRECT | DT_SINGLELINE | DT_LEFT,
                );
                // Dư nửa lề như dòng nhắc phím (DT_END_ELLIPSIS lúc vẽ).
                max_w = max_w.max(rc.right - rc.left + m.pad / 2);
                text_h = text_h.max(h + 4);
            }
            // Dòng đầu: biểu tượng + tổng kết + nút "Sửa tất cả" cùng hàng, không đè nhau (BRAND-1).
            let header_font = create_font(m.font_header, FW_SEMIBOLD);
            SelectObject(dc, header_font.into());
            let mut header_w = m.icon + m.icon_gap + text_width(dc, &summary_text(view));
            if view.issues.iter().any(|i| i.user_fixable()) {
                let btn_font = create_font(m.font_btn, FW_SEMIBOLD);
                SelectObject(dc, btn_font.into());
                header_w += m.pad
                    + m.btn_pad
                    + text_width(dc, crate::ui_strings_generated::OVERLAY_FIX_ALL);
                SelectObject(dc, header_font.into());
                let _ = DeleteObject(btn_font.into());
            }
            max_w = max_w.max(header_w);
            // Dòng nhắc phím vẽ bằng font nhỏ: đo đúng cỡ đó để panel đủ rộng
            // (không cắt mất phím tắt quan trọng).
            let small = create_font(m.font_small, FW_NORMAL);
            SelectObject(dc, small.into());
            let _ = DeleteObject(header_font.into());
            let mut hint: Vec<u16> = view.hint().encode_utf16().collect();
            let mut hint_rc = RECT::default();
            let _ = DrawTextW(
                dc,
                &mut hint,
                &mut hint_rc,
                DT_CALCRECT | DT_SINGLELINE | DT_LEFT,
            );
            // Dư nửa lề: DrawTextW lúc vẽ có thể rộng hơn đo vài px (ClearType/
            // overhang) → DT_END_ELLIPSIS cắt mất "Esc đóng" (thấy ở ảnh chụp).
            max_w = max_w.max(hint_rc.right - hint_rc.left + m.pad / 2);
            SelectObject(dc, old);
            let _ = DeleteObject(small.into());
            let _ = DeleteObject(font.into());
        }
        unsafe {
            ReleaseDC(None, dc);
        }
    }
    let lines = view.issues.len() as i32 + i32::from(view.hidden_count() > 0);
    let height = m.pad * 2 + m.header_h + text_h + lines * m.line_h + m.hint_h;
    let width = (max_w + m.pad * 2).clamp(m.min_w, m.max_w);
    (width, height)
}

/// Đặt panel dưới caret; hết chỗ thì lên trên; luôn nằm trong work area.
#[cfg(windows)]
fn place(hwnd: HWND, anchor: Anchor, width: i32, height: i32) -> (i32, i32) {
    let anchor_rect = RECT {
        left: anchor.left,
        top: anchor.top,
        right: anchor.right,
        bottom: anchor.bottom,
    };
    let mut work = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    unsafe {
        let mon = MonitorFromRect(&anchor_rect, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(mon, &mut info).as_bool() {
            work = info.rcWork;
        }
    }
    let _ = hwnd;
    place_in_work(anchor, width, height, work)
}

/// Pure (work area là tham số) — unit test được mà không cần màn hình thật.
#[cfg(windows)]
fn place_in_work(anchor: Anchor, width: i32, height: i32, work: RECT) -> (i32, i32) {
    let mut x = anchor.left;
    let mut y = anchor.bottom.saturating_add(4);
    if x.saturating_add(width) > work.right {
        x = work.right - width;
    }
    if y.saturating_add(height) > work.bottom {
        y = anchor.top.saturating_sub(height + 4);
    }
    x = x.max(work.left);
    y = y.max(work.top);
    // Vòng 49 (user: "panel che mất vùng gõ"): clamp work-area có thể đẩy
    // panel ĐÈ lên dòng caret (caret gần đỉnh màn hình + panel cao —
    // flip-trên bị clamp xuống). Xung đột dòng caret ⇒ về chỗ dưới caret:
    // tràn mép dưới chấp nhận được, che dòng đang gõ thì không.
    let overlaps_caret_line = y < anchor.bottom && y.saturating_add(height) > anchor.top;
    if overlaps_caret_line {
        // TH1 (Pass E3): saturating — app hostile có thể trả caret ≈ i32::MAX
        // qua Anchor::from_caret_rect; cộng tràn = panic (debug) / wrap.
        y = anchor.bottom.saturating_add(4);
    }
    // E215: app trả rect cao bằng cả ô nhập ⇒ "dưới caret" là ngoài màn hình. Thấy chưa tới nửa bảng thì kéo hẳn
    // vào vùng làm việc: che một phần ô còn hơn bảng mở mà không ai thấy.
    if work.bottom.saturating_sub(y) < height / 2 {
        y = (work.bottom - height).max(work.top);
    }
    (x, y)
}

/// Có nên tự tắt panel ngay bây giờ (hết 8 s · app mất foreground · click chuột).
#[cfg(windows)]
fn should_dismiss(_hwnd: HWND) -> bool {
    // SAFETY: chỉ đọc HWND foreground.
    let foreground = unsafe { GetForegroundWindow() }.0 as isize;
    SHOWN.with(|cell| {
        let Ok(mut borrowed) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(shown) = borrowed.as_mut() else {
            return false;
        };
        // Vòng 26+28: click NGOÀI panel (HTTRANSPARENT — đi vào app) hoặc
        // click vùng KHÔNG tương tác trong panel → đóng. Click vùng tương tác
        // do WndProc xử lý (đặt `click_handled`) → không đóng.
        let clicked = shown.clicks.clicked();
        let handled = clicked && shown.click_handled;
        shown.click_handled = false;
        let left = left_app(&mut shown.away_ticks, foreground, shown.owner);
        let reason = if Instant::now() >= shown.deadline {
            "expired"
        } else if clicked && !handled {
            "click"
        } else if left {
            "foreground"
        } else {
            return false;
        };
        crate::trace::event(0, format_args!("assist dismiss: {reason}"));
        true
    })
}

/// Số nhịp watchdog liên tiếp (200 ms) foreground khác app chủ thì mới coi là người dùng đã rời app.
#[cfg(any(windows, test))]
const AWAY_TICKS: u8 = 2;

/// E214: người dùng đã rời app chủ chưa. Cửa sổ khác (thông báo, bảng của phần mềm chạy nền) giành foreground
/// thoáng qua rồi trả lại, hay Windows tạm không có foreground (`0`), không phải là rời app — trước đây bảng tắt
/// ngay ở nhịp đầu.
#[cfg(any(windows, test))]
pub(crate) fn left_app(away_ticks: &mut u8, foreground: isize, owner: isize) -> bool {
    if owner == 0 || foreground == owner {
        *away_ticks = 0;
        return false;
    }
    if foreground != 0 {
        *away_ticks = away_ticks.saturating_add(1);
    }
    *away_ticks >= AWAY_TICKS
}

#[cfg(windows)]
unsafe extern "system" fn overlay_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // E255: không để panic thoát qua ranh giới Win32 ABI (abort cả tiến trình chủ).
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if textvn_win_ui::sys::keep_unminimized(hwnd, msg, wparam) {
            return LRESULT(0);
        }
        let _slow = crate::trace::slow_scope(0, "panel");
        match msg {
            // Fassist-23: KHÔNG cấp MSAA/UIA object ⇒ nội dung overlay không vào
            // accessibility tree (app khác không đọc được câu người dùng).
            WM_GETOBJECT => LRESULT(0),
            // Vòng 26: panel NHẬN chuột trên vùng tương tác (nút "Sửa tất cả",
            // dòng lỗi, từ gạch chân) — vùng còn lại click xuyên qua như cũ.
            WM_NCHITTEST => {
                let pt = POINT {
                    x: (lparam.0 & 0xFFFF) as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
                };
                let mut client = pt;
                let _ = ScreenToClient(hwnd, &mut client);
                let interactive = SHOWN.with(|cell| {
                    cell.try_borrow().ok().is_some_and(|guard| {
                        guard.as_ref().is_some_and(|shown| {
                            let g = HitGeometry {
                                view: &shown.view,
                                skip: shown.skip,
                                char_xs: &shown.char_xs,
                                content_top: shown.content_top,
                                line_h: shown.line_h,
                                row_rects: &shown.row_rects,
                                button_rect: shown.button_rect,
                                mouse_selected: shown.mouse_selected,
                            };
                            mouse_hit_test(&g, client.x, client.y).is_some()
                        })
                    })
                });
                if interactive {
                    LRESULT(HTCLIENT as isize)
                } else {
                    LRESULT(HTTRANSPARENT as isize)
                }
            }
            WM_LBUTTONDOWN => {
                let pt = POINT {
                    x: (lparam.0 & 0xFFFF) as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
                };
                let action = SHOWN.with(|cell| {
                    cell.try_borrow().ok().and_then(|guard| {
                        guard.as_ref().and_then(|shown| {
                            let g = HitGeometry {
                                view: &shown.view,
                                skip: shown.skip,
                                char_xs: &shown.char_xs,
                                content_top: shown.content_top,
                                line_h: shown.line_h,
                                row_rects: &shown.row_rects,
                                button_rect: shown.button_rect,
                                mouse_selected: shown.mouse_selected,
                            };
                            mouse_hit_test(&g, pt.x, pt.y)
                        })
                    })
                });
                if let Some(action) = action {
                    SHOWN.with(|cell| {
                        if let Ok(mut shown) = cell.try_borrow_mut() {
                            if let Some(shown) = shown.as_mut() {
                                shown.click_handled = true;
                                if matches!(action, OverlayMouseAction::Select(_)) {
                                    shown.mouse_selected = true;
                                }
                            }
                        }
                    });
                    dispatch_mouse_action(action);
                    let _ = InvalidateRect(Some(hwnd), None, true);
                }
                LRESULT(0)
            }
            // Không bao giờ activate — focus ở lại app đang gõ.
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_TIMER => {
                // Vòng 30: debounce check vùng bôi đen (timer riêng của
                // selection_check — không đụng watchdog).
                if wparam.0 == crate::selection_check::TIMER_SELECTION_CHECK {
                    crate::selection_check::on_timer();
                    return LRESULT(0);
                }
                // R2-135: bước sửa câu của phím tắt hẹn giờ (Electron/Monaco).
                if wparam.0 == crate::edit_session::TIMER_DEFERRED_FIX {
                    crate::edit_session::on_deferred_fix_timer(hwnd);
                    return LRESULT(0);
                }
                if wparam.0 == TIMER_WATCHDOG && should_dismiss(hwnd) {
                    let _ = KillTimer(Some(hwnd), TIMER_WATCHDOG);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    SHOWN.with(|cell| {
                        if let Ok(mut slot) = cell.try_borrow_mut() {
                            *slot = None;
                        }
                    });
                }
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                if !hdc.is_invalid() {
                    paint_overlay(hwnd, hdc);
                }
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            // Vòng 32 (F-C): panel kéo qua monitor khác DPI — vẽ lại theo metrics
            // mới (kích thước cửa sổ chỉnh lại ở lần show kế tiếp; panel chỉ sống
            // ~8 s nên không giữ anchor để relayout tại đây).
            WM_DPICHANGED => {
                let _ = InvalidateRect(Some(hwnd), None, true);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }))
    .unwrap_or_else(|_| DefWindowProcW(hwnd, msg, wparam, lparam))
}

/// Dòng tổng kết kiểu Grammarly (vòng 26): đếm lỗi hiện + ẩn.
#[cfg(windows)]
fn summary_text(view: &OverlayView) -> String {
    let total = view.total_issues;
    let hidden = view.hidden_count();
    if hidden > 0 {
        crate::ui_strings_generated::ui_fmt(
            crate::ui_strings_generated::OVERLAY_SUMMARY_MORE_WIN,
            &[
                ("total", &total.to_string()),
                ("hidden", &hidden.to_string()),
            ],
        )
    } else if total > 1 {
        crate::ui_strings_generated::ui_fmt(
            crate::ui_strings_generated::OVERLAY_SUMMARY_N_WIN,
            &[("total", &total.to_string())],
        )
    } else {
        crate::ui_strings_generated::OVERLAY_SUMMARY_ONE_WIN.to_string()
    }
}

/// Mép phải của chữ tổng kết: có nút "Sửa tất cả" thì dừng trước nút nửa lề (lúc đo bề rộng bảng chừa
/// cả lề, nên chữ vừa bảng không bị cắt oan vì sai số vẽ).
#[cfg(any(windows, test))]
fn summary_right(right: i32, btn_w: Option<i32>, pad: i32) -> i32 {
    btn_w.map_or(right, |w| right - w - pad / 2)
}

#[cfg(windows)]
unsafe fn paint_overlay(hwnd: HWND, hdc: HDC) {
    let mut rect = RECT::default();
    if GetClientRect(hwnd, &mut rect).is_err() {
        return;
    }
    let m = metrics_for_hwnd(hwnd);
    let bg = CreateSolidBrush(COLOR_BG);
    let _ = FillRect(hdc, &rect, bg);
    let _ = DeleteObject(bg.into());
    let border = CreateSolidBrush(COLOR_BORDER);
    let _ = FrameRect(hdc, &rect, border);
    let _ = DeleteObject(border.into());

    let font = create_font(m.font_main, FW_NORMAL);
    let small = create_font(m.font_small, FW_NORMAL);
    let old_font = SelectObject(hdc, font.into());
    let _ = SetBkMode(hdc, TRANSPARENT);

    SHOWN.with(|cell| {
        let Ok(mut borrowed) = cell.try_borrow_mut() else {
            return;
        };
        let Some(shown) = borrowed.as_mut() else {
            return;
        };
        let view = &shown.view;
        let left = rect.left + m.pad;
        let right = rect.right - m.pad;
        shown.button_rect = None;
        shown.row_rects.clear();
        shown.char_xs.clear();

        // --- tổng kết kiểu Grammarly (vòng 26): "N lỗi trong câu vừa gõ" ---
        {
            // Đo nút "Sửa tất cả" trước: bảng chạm bề rộng tối đa thì cắt chữ tổng kết, không đè nút.
            let btn_w = view.issues.iter().any(|i| i.user_fixable()).then(|| {
                let btn_font = create_font(m.font_btn, FW_SEMIBOLD);
                SelectObject(hdc, btn_font.into());
                let w = text_width(hdc, crate::ui_strings_generated::OVERLAY_FIX_ALL) + m.btn_pad;
                SelectObject(hdc, font.into());
                let _ = DeleteObject(btn_font.into());
                w
            });
            let header_font = create_font(m.font_header, FW_SEMIBOLD);
            SelectObject(hdc, header_font.into());
            let mut header: Vec<u16> = summary_text(view).encode_utf16().collect();
            let head_top = rect.top + m.pad - 2;
            textvn_win_ui::brand::draw_gdi(
                hdc,
                left,
                head_top + (m.header_h - m.icon) / 2,
                m.dpi,
                COLOR_BG_RGB,
            );
            let mut hr = RECT {
                left: left + m.icon + m.icon_gap,
                top: head_top,
                right: summary_right(right, btn_w, m.pad),
                bottom: head_top + m.header_h,
            };
            let _ = SetTextColor(hdc, COLOR_ERROR);
            let _ = DrawTextW(
                hdc,
                &mut header,
                &mut hr,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            );
            // R2-127: chọn lại FONT CHÍNH (không phải `old_font` = font gốc
            // của DC): trước đây câu + danh sách lỗi bị vẽ bằng font hệ thống
            // nhỏ, không có glyph tiếng Việt ("đi học" hiện "li hlc") và gạch
            // đỏ lệch vì vị trí ký tự đo bằng font khác.
            SelectObject(hdc, font.into());
            let _ = DeleteObject(header_font.into());
            // Nút "Sửa tất cả" (vòng 26): hiện khi có ≥1 lỗi người dùng sửa
            // được (R2-131: gồm cả lỗi chính tả có gợi ý) — click → FixAll
            // (áp cả câu, có Undo 5 giây).
            if let Some(bw) = btn_w {
                let btn_font = create_font(m.font_btn, FW_SEMIBOLD);
                SelectObject(hdc, btn_font.into());
                let mut units: Vec<u16> = crate::ui_strings_generated::OVERLAY_FIX_ALL
                    .encode_utf16()
                    .collect();
                let bh = m.header_h - 2;
                let br = RECT {
                    left: right - bw,
                    top: rect.top + m.pad - 3,
                    right,
                    bottom: rect.top + m.pad - 3 + bh,
                };
                let bg = CreateSolidBrush(COLOR_SELECTED_BG);
                let _ = FillRect(hdc, &br, bg);
                let _ = DeleteObject(bg.into());
                let border = CreateSolidBrush(COLOR_BORDER);
                let _ = FrameRect(hdc, &br, border);
                let _ = DeleteObject(border.into());
                let _ = SetTextColor(hdc, COLOR_TEXT);
                let mut tr = br;
                let _ = DrawTextW(
                    hdc,
                    &mut units,
                    &mut tr,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER,
                );
                SelectObject(hdc, font.into());
                let _ = DeleteObject(btn_font.into());
                shown.button_rect = Some(br);
            }
        }
        let content_top = rect.top + m.pad + m.header_h;

        // --- câu vừa gõ + gạch chân đỏ đúng span (char Unicode) ---
        let (skip, visible) = view.visible_sentence(MAX_OVERLAY_SENTENCE_CHARS);
        let mut xs = Vec::with_capacity(visible.len() + 1);
        let mut x = left;
        let mut line_h = m.line_h;
        for ch in visible {
            let mut buf = [0u16; 2];
            let units = ch.encode_utf16(&mut buf);
            let mut size = SIZE::default();
            let width = if GetTextExtentPoint32W(hdc, units, &mut size).as_bool() {
                line_h = line_h.max(size.cy + 4);
                size.cx
            } else {
                0
            };
            if x + width > right {
                break; // panel hẹp: cắt phần đầu dòng, không tràn
            }
            xs.push(x);
            let _ = SetTextColor(hdc, COLOR_TEXT);
            let _ = TextOutW(hdc, x, content_top, units);
            x += width;
        }
        xs.push(x);
        shown.char_xs = xs.clone();
        shown.skip = skip;
        shown.content_top = content_top;
        shown.line_h = line_h;

        // Nét gạch đỏ dày theo cỡ chữ (2 px ở 96 DPI cỡ cũ → ~3 px cỡ mới).
        let pen = CreatePen(PS_SOLID, (m.font_main / 7).max(2), COLOR_ERROR);
        let old_pen = SelectObject(hdc, pen.into());
        for issue in &view.issues {
            let a = issue.start.saturating_sub(skip).min(xs.len() - 1);
            let b = issue.end.saturating_sub(skip).min(xs.len() - 1);
            if a < b {
                let y = content_top + line_h - 3;
                // GDI: MoveToEx + LineTo (không dùng font underline để chỉ đúng span).
                let _ = MoveToEx(hdc, xs[a], y, None);
                let _ = LineTo(hdc, xs[b], y);
            }
        }
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(pen.into());

        // --- danh sách lỗi + gợi ý (chọn bằng ↑/↓, Alt+1..3) ---
        let mut y = content_top + line_h + 2;
        shown.row_rects.clear();
        for (idx, _) in view.issues.iter().enumerate() {
            if idx == view.selected {
                let sel = CreateSolidBrush(COLOR_SELECTED_BG);
                let row = RECT {
                    left: rect.left + 4,
                    top: y - 2,
                    right: rect.right - 4,
                    bottom: y + m.line_h - 2,
                };
                let _ = FillRect(hdc, &row, sel);
                let _ = DeleteObject(sel.into());
            }
            let mut text: Vec<u16> = view.issue_line(idx).encode_utf16().collect();
            let mut r = RECT {
                left,
                top: y,
                right,
                bottom: y + m.line_h,
            };
            let _ = SetTextColor(
                hdc,
                if idx == view.selected {
                    COLOR_TEXT
                } else {
                    COLOR_MUTED
                },
            );
            let _ = DrawTextW(
                hdc,
                &mut text,
                &mut r,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            );
            shown.row_rects.push(r);
            y += m.line_h;
        }
        if view.hidden_count() > 0 {
            let mut text: Vec<u16> = format!(
                "  {}",
                crate::ui_strings_generated::ui_fmt(
                    crate::ui_strings_generated::ASSIST_MORE_ISSUES_WIN,
                    &[("n", &view.hidden_count().to_string())],
                )
            )
            .encode_utf16()
            .collect();
            let mut r = RECT {
                left,
                top: y,
                right,
                bottom: y + m.line_h,
            };
            let _ = SetTextColor(hdc, COLOR_MUTED);
            let _ = DrawTextW(
                hdc,
                &mut text,
                &mut r,
                DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        // --- nhắc phím ---
        SelectObject(hdc, small.into());
        let mut hint: Vec<u16> = view.hint().encode_utf16().collect();
        let mut r = RECT {
            left,
            top: rect.bottom - m.pad - m.hint_h,
            right,
            bottom: rect.bottom - m.pad,
        };
        let _ = SetTextColor(hdc, COLOR_MUTED);
        let _ = DrawTextW(
            hdc,
            &mut hint,
            &mut r,
            DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    });

    SelectObject(hdc, old_font);
    let _ = DeleteObject(font.into());
    let _ = DeleteObject(small.into());
}

#[cfg(not(windows))]
pub struct CandidateOverlay;

#[cfg(not(windows))]
impl CandidateOverlay {
    pub fn new() -> Self {
        Self
    }
    pub fn show(&self, _view: &OverlayView, _anchor: Anchor, _owner: isize) {}
    pub fn set_view(&self, _view: &OverlayView) {}
    pub fn touch(&self) {}
    pub fn hide(&self) {}
    pub fn is_visible(&self) -> bool {
        false
    }
}

#[cfg(not(windows))]
impl Default for CandidateOverlay {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(all(test, windows))]
mod mouse_tests {
    use super::*;
    use crate::assist::IssueView;

    fn view() -> OverlayView {
        let chars: Vec<char> = "tôi tôi đi".chars().collect();
        let issues = vec![IssueView {
            start: 4,
            end: 7,
            message: crate::ui_strings_generated::OVERLAY_REPEAT_WORD.into(),
            suggestion: Some("tôi".into()),
            auto_fixable: true,
            kind: textvn_ffi::IME_ASSIST_KIND_DIACRITIC_TYPO,
            confidence: 100,
        }];
        OverlayView::from_parts(chars, issues, 1).expect("view")
    }

    /// Vòng 27 — hit-test thuần: nút / dòng lỗi / từ gạch chân / ngoài panel.
    #[test]
    fn hit_test_vung_tuong_tac() {
        let v = view();
        let rows = vec![RECT {
            left: 10,
            top: 40,
            right: 200,
            bottom: 60,
        }];
        let button = Some(RECT {
            left: 150,
            top: 6,
            right: 230,
            bottom: 28,
        });
        // Click nút "Sửa tất cả" → FixAll.
        macro_rules! geo {
            ($v:expr, $char_xs:expr, $rows:expr, $button:expr) => {
                HitGeometry {
                    view: $v,
                    skip: 0,
                    char_xs: $char_xs,
                    content_top: 30,
                    line_h: 20,
                    row_rects: $rows,
                    button_rect: $button,
                    mouse_selected: false,
                }
            };
        }
        macro_rules! geo_sel {
            ($v:expr, $char_xs:expr, $rows:expr, $button:expr) => {
                HitGeometry {
                    view: $v,
                    skip: 0,
                    char_xs: $char_xs,
                    content_top: 30,
                    line_h: 20,
                    row_rects: $rows,
                    button_rect: $button,
                    mouse_selected: true,
                }
            };
        }
        assert_eq!(
            mouse_hit_test(&geo!(&v, &[0, 10], &rows, button), 200, 20),
            Some(OverlayMouseAction::FixAll)
        );
        // Vòng 28: click ĐẦU TIÊN trên lỗi được chọn sẵn (selected=0) →
        // Select (không phải Apply — 1 click vô tình không sửa document).
        assert_eq!(
            mouse_hit_test(&geo!(&v, &[0, 10], &rows, button), 100, 50),
            Some(OverlayMouseAction::Select(0))
        );
        // Sau khi đã click-chọn (mouse_selected=true) → click lại = Apply.
        assert_eq!(
            mouse_hit_test(&geo_sel!(&v, &[0, 10], &rows, button), 100, 50),
            Some(OverlayMouseAction::Apply(0))
        );
        // Click dòng chưa chọn → Select.
        let mut v_other = v.clone();
        v_other.selected = 0;
        let rows2 = vec![
            RECT {
                left: 10,
                top: 40,
                right: 200,
                bottom: 60,
            },
            RECT {
                left: 10,
                top: 60,
                right: 200,
                bottom: 80,
            },
        ];
        assert_eq!(
            mouse_hit_test(&geo!(&v_other, &[0, 10], &rows2, button), 100, 70),
            Some(OverlayMouseAction::Select(1))
        );
        // Click lên ký tự trong span (char_xs phủ span 4..7) → lỗi đang chọn
        // → Apply(0).
        let char_xs = vec![0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110];
        assert_eq!(
            mouse_hit_test(&geo_sel!(&v, &char_xs, &rows, button), 45, 35),
            Some(OverlayMouseAction::Apply(0))
        );
        // Click ngoài panel → None (xuyên qua như cũ).
        assert_eq!(
            mouse_hit_test(&geo!(&v, &char_xs, &rows, button), 5, 300),
            None
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::assist::IssueView;

    /// BRAND-1: chữ tổng kết không bao giờ chạm nút "Sửa tất cả"; không có nút thì dùng hết hàng.
    #[test]
    fn brand1_chu_tong_ket_dung_truoc_nut_sua_tat_ca() {
        assert_eq!(summary_right(500, None, 12), 500);
        for (btn_w, pad) in [(0, 0), (90, 12), (270, 36)] {
            let end = summary_right(500, Some(btn_w), pad);
            assert!(end <= 500 - btn_w, "đè nút {btn_w}");
            assert!(end >= 500 - btn_w - pad, "cắt oan chữ vừa bảng {btn_w}");
        }
    }

    /// R2-127 (chủ repo 2026-10-26: "popup hơi khó nhìn, cho to ra"): chữ panel ≈1,3× bản cũ
    /// (15/12/14 px → 20/15/18 px ở 96 DPI) và scale đúng theo DPI màn (150 % ⇒ 30 px).
    #[cfg(windows)]
    #[test]
    fn r2_127_panel_chu_to_va_scale_theo_dpi() {
        let m = metrics_for_dpi(96);
        assert_eq!(
            (m.font_main, m.font_small, m.font_header),
            (20, 15, 18),
            "cỡ chữ panel ở 96 DPI (R2-127) — không được nhỏ lại"
        );
        assert!(m.font_btn >= 16, "chữ nút ≥ 16 px");
        let big = metrics_for_dpi(144);
        assert_eq!(
            (big.font_main, big.font_small, big.font_header),
            (30, 23, 27)
        );
        assert!(
            big.line_h > m.line_h && big.max_w > m.max_w,
            "mọi kích thước scale theo DPI"
        );
    }

    /// R2-125: caret rỗng cho rect bề rộng 0 (Notepad Win11/RichEdit) vẫn là
    /// vị trí hợp lệ — trước đây bị loại nên panel không bao giờ hiện.
    // Vòng 49 (user: "panel che mất vùng gõ"): place_in_work không được đè
    // lên dòng caret sau clamp work-area. RECT/win32 — chỉ Windows.
    #[cfg(windows)]
    #[test]
    fn v49_panel_khong_che_dong_caret_khi_caret_ganh_dinh() {
        let anchor = Anchor::new(400, 60, 402, 76); // caret gần đỉnh màn hình
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        // Panel cao 500px — không đủ chỗ phía trên ⇒ clamp về work.top.
        let (x, y) = place_in_work(anchor, 420, 500, work);
        // Bất biến: panel KHÔNG giao dòng caret (anchor.top..anchor.bottom).
        assert!(
            y + 500 <= anchor.top || y >= anchor.bottom,
            "panel ({x},{y},+420,+500) đè dòng caret (60..76)"
        );
        // Fallback phải là chỗ DƯỚI caret.
        assert_eq!(y, anchor.bottom + 4);
        assert!(x >= work.left);
    }

    #[cfg(windows)]
    #[test]
    fn v49_panel_duoi_caret_binh_thuong() {
        let anchor = Anchor::new(400, 300, 402, 316);
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let (x, y) = place_in_work(anchor, 420, 200, work);
        assert_eq!(y, anchor.bottom + 4);
        assert!(y + 200 <= work.bottom);
        assert!(x >= work.left);
    }

    // Vòng 49-E3 T2: phủ nhánh fallback — panel cao 1000px, caret gần đỉnh:
    // dưới tràn ⇒ flip-trên bị clamp xuống ĐÈ dòng caret ⇒ fallback dưới
    // caret (không re-clamp work.top — self-protection đã chứng minh).
    #[cfg(windows)]
    #[test]
    fn v49_panel_fallback_khi_panel_cao_hon_khong_gian_tren() {
        let anchor = Anchor::new(400, 60, 402, 76); // caret gần đỉnh
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let (_, y) = place_in_work(anchor, 420, 1000, work);
        // Bất biến: KHÔNG giao dòng caret (60..76) — fallback y=80.
        assert_eq!(y, anchor.bottom + 4);
        assert!(y >= anchor.bottom, "panel đáy phải dưới caret top");
    }

    #[cfg(windows)]
    #[test]
    fn v49_panel_flip_tren_khi_het_cho_duoi() {
        let anchor = Anchor::new(400, 980, 402, 996); // gần đáy work area
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let (x, y) = place_in_work(anchor, 420, 200, work);
        // Flip lên trên: đáy panel = anchor.top - 4.
        assert_eq!(y + 200, anchor.top - 4);
        assert!(x >= work.left);
    }

    /// E215: rect "caret" cao bằng cả ô nhập ⇒ bảng vẫn phải nằm trong màn hình.
    #[cfg(windows)]
    #[test]
    fn e215_rect_cao_bang_ca_o_bang_van_trong_man_hinh() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        for (top, bottom) in [(100, 1030), (0, 1040), (150, 2_000), (150, i32::MAX)] {
            let (_, y) = place_in_work(Anchor::new(400, top, 402, bottom), 420, 200, work);
            assert!(y >= 0 && y + 200 <= 1040, "caret {top}..{bottom}: y={y}");
        }
        // Biên: caret bình thường sát đáy vẫn lật lên trên, không che dòng gõ.
        let (_, y) = place_in_work(Anchor::new(400, 1020, 402, 1036), 420, 200, work);
        assert_eq!(y + 200, 1016);
    }

    /// E214: mất foreground thoáng qua không đóng bảng; rời app thật thì đóng.
    #[test]
    fn e214_foreground_thoang_qua_khong_dong_bang() {
        let mut n = 0;
        assert!(!left_app(&mut n, 7, 5), "nhịp đầu");
        assert!(!left_app(&mut n, 5, 5), "đã trả lại");
        assert!(!left_app(&mut n, 7, 5), "đếm lại từ đầu");
        assert!(left_app(&mut n, 7, 5), "hai nhịp liên tiếp = rời app");
        let mut n = 0;
        for _ in 0..10 {
            assert!(!left_app(&mut n, 0, 5), "không có foreground ≠ rời app");
            assert!(!left_app(&mut n, 9, 0), "không rõ chủ");
        }
    }

    #[cfg(windows)]
    #[test]
    fn v49_panel_x_clamp_phai_right() {
        let anchor = Anchor::new(1880, 300, 1882, 316);
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let (x, y) = place_in_work(anchor, 420, 200, work);
        assert_eq!(x + 420, work.right);
        assert_eq!(y, anchor.bottom + 4);
    }

    #[test]
    fn r2_125_caret_rect_be_rong_0_van_neo_duoc() {
        assert_eq!(
            Anchor::from_caret_rect(500, 300, 500, 320),
            Some(Anchor::new(500, 300, 501, 320))
        );
        assert_eq!(
            Anchor::from_caret_rect(500, 300, 500, 300),
            Some(Anchor::new(500, 300, 501, 316))
        );
        assert_eq!(Anchor::from_caret_rect(0, 0, 0, 0), None);
        assert_eq!(Anchor::from_caret_rect(10, 10, 5, 20), None);
        // Không biết caret: góc dưới-trái bên trong control.
        let a = Anchor::inside_bottom_left(100, 100, 900, 700).unwrap();
        assert!(a.is_valid() && a.left == 112 && a.bottom == 698 && a.top >= 100);
        assert_eq!(Anchor::inside_bottom_left(0, 0, 0, 0), None);
    }

    fn sample() -> OverlayView {
        OverlayView::from_parts(
            "Hôm nay tôi tôi đi học .".chars().collect(),
            vec![IssueView {
                start: 12,
                end: 15,
                message: "Lặp từ: \"tôi\"".into(),
                suggestion: Some("tôi".into()),
                auto_fixable: true,
                kind: textvn_ffi::IME_ASSIST_KIND_DUPLICATE_WORD,
                confidence: 100,
            }],
            1,
        )
        .expect("view")
    }

    #[test]
    fn overlay_creation_and_visibility() {
        let overlay = CandidateOverlay::new();
        assert!(!overlay.is_visible());
        overlay.hide();
        assert!(!overlay.is_visible());
    }

    #[test]
    fn overlay_shows_view_and_hides() {
        let overlay = CandidateOverlay::new();
        assert!(!overlay.is_visible());
        overlay.show(&sample(), Anchor::new(100, 200, 102, 220), 0);
        overlay.set_view(&sample());
        overlay.touch();
        overlay.hide();
        assert!(!overlay.is_visible());
    }

    #[test]
    fn anchor_hop_le_khi_co_be_rong() {
        assert!(Anchor::new(10, 10, 12, 30).is_valid());
        assert!(!Anchor::new(10, 10, 10, 30).is_valid());
        assert!(!Anchor::default().is_valid());
    }
}
