// SPDX-License-Identifier: GPL-3.0-or-later
//! Kiểm tra ngữ pháp **vùng bôi đen** (vòng 30 — yêu cầu chủ repo 2026-10-24):
//! người dùng bôi đen một câu đang soạn thảo → trợ lý check + hiện popup
//! (tổng lỗi + nút "Sửa tất cả") neo cạnh vùng chọn; bấm nút thay toàn bộ
//! vùng bằng câu đã sửa.
//!
//! Phân biệt "bôi đen để đọc/copy" vs "đang soạn thảo":
//! - Chỉ kích hoạt khi selection được tạo/mở rộng bằng **bàn phím**
//!   (Shift+←/→/↑/↓/Home/End — key-up không giữ Ctrl/Win) — người copy
//!   bôi bằng chuột hoặc bấm Ctrl+A/C/X: chuột không qua key sink,
//!   Ctrl+* bị loại theo modifier.
//! - Debounce 500 ms sau phím cuối — gõ dở Shift+→ liên tục không pop.
//! - Chỉ check khi trợ lý Mode 1 bật (highlight/autocorrect), vùng
//!   3..256 ký tự và có chữ cái (không bắt bôi đen số/ảnh).
//!
//! Sửa vùng chọn dùng `SetText` trên đúng range selection (hành vi gõ
//! thường — người dùng đang chọn để thay) — KHÔNG phải engine
//! `SelectionReplace` (D22); undo thuộc app (Ctrl+Z của Notepad/Word).

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use windows::core::{implement, Interface, Result};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::TextServices::{
    ITfContext, ITfContextComposition, ITfEditSession, ITfEditSession_Impl, ITfRange,
    TF_ES_ASYNCDONTCARE, TF_ES_READ, TF_ES_READWRITE, TF_TF_MOVESTART,
};
use windows::Win32::UI::WindowsAndMessaging::{IsWindowUnicode, KillTimer, PostMessageW, SetTimer};

use crate::edit_session::{selection_range, TsfShared};
use crate::overlay::Anchor;

/// Timer ID của panel (không đụng TIMER_WATCHDOG của overlay).
/// Debounce sau phím selection cuối.
const DEBOUNCE_MS: u32 = 500;
/// Giới hạn vùng check (ký tự Unicode / UTF-16) dùng chung từ SEL-1 (`DOCUMENT_MAX_CHARS`).
const MIN_SELECTION_CHARS: usize = 3;
const MIN_EXPLICIT_SELECTION_CHARS: usize = 2;
pub const MAX_SELECTION_CHARS: usize = textvn_session::DOCUMENT_MAX_CHARS;
const READ_CHUNK_UNITS: usize = 4096;
/// Timer ID — overlay WndProc so khớp hằng này (audit F7: không hardcode 2 chỗ).
pub(crate) const TIMER_SELECTION_CHECK: usize = 0x5EC1;

// (Weak<TsfShared>, ctx) chờ debounce — thread UI của app (TSF apartment).
thread_local! {
    static PENDING: RefCell<Option<(Weak<TsfShared>, ITfContext)>> = const { RefCell::new(None) };
}

// Overlay hwnd (để SetTimer) — đăng ký từ `overlay::get_or_create_hwnd`.
thread_local! {
    static TIMER_HWND: RefCell<isize> = const { RefCell::new(0) };
}

/// Ghi nhận hwnd dùng cho timer debounce (gọi khi overlay tạo hwnd).
#[cfg(windows)]
pub fn register_timer_hwnd(hwnd: isize) {
    TIMER_HWND.with(|c| *c.borrow_mut() = hwnd);
}

/// Huỷ timer selection-check đang chờ và xoá PENDING (khi gõ phím mới, đổi
/// focus hoặc huỷ TIP/overlay).
#[cfg(windows)]
pub fn cancel_pending() {
    let hwnd = TIMER_HWND.with(|c| *c.borrow());
    if hwnd != 0 {
        unsafe {
            let _ = KillTimer(
                Some(windows::Win32::Foundation::HWND(
                    hwnd as *mut std::ffi::c_void,
                )),
                TIMER_SELECTION_CHECK,
            );
        }
    }
    PENDING.with(|p| *p.borrow_mut() = None);
}

/// Key-up có khả năng kết thúc một lựa chọn bàn phím không? (không Ctrl/Win —
/// Ctrl+A/C/X/V là chọn-all/copy/cut/paste: bỏ qua để không nhầm "để copy").
#[cfg(windows)]
fn is_selection_key_up(vk: u32, mods: u32) -> bool {
    const MOD_CTRL: u32 = 0x2; // keymap::MOD_CTRL
    const MOD_WIN: u32 = 0x8; // bàn Win
    if mods & (MOD_CTRL | MOD_WIN) != 0 {
        return false;
    }
    const MOD_ALT: u32 = 0x4; // keymap::MOD_ALT (Alt+← = Back của browser)
    if mods & MOD_ALT != 0 {
        return false;
    }
    matches!(
        vk,
        0x10 |          // Shift (nhả sau Shift+←)
        0x25
            ..=0x28 |   // ← ↑ ↓ →
        0x21 | 0x22 |   // PgUp/PgDn
        0x23 | 0x24 // End/Home
    )
    // A10 (vòng 34): BỎ Shift+letter — gõ chữ hoa thường thường ("Ngành")
    // nhả Shift ⇒ debounce 500ms ⇒ session READ vô ích (selection rỗng) ở
    // MỌI lần nghỉ gõ sau chữ hoa. Bôi-đen-đầu-từ bằng Shift+letter thực tế
    // luôn kéo dài bằng mũi tên/Home/End (nó cũng nằm trong danh sách trên).
}

/// Nhận key-up từ `OnTestKeyUp`/`OnKeyDown`-up path: lên lịch debounce check.
#[cfg(windows)]
pub fn on_key_up(shared: &Rc<TsfShared>, ctx: Option<&ITfContext>, vk: u32, mods: u32) {
    let Some(ctx) = ctx else { return };
    if !is_selection_key_up(vk, mods) {
        return;
    }
    // Chỉ khi trợ lý đang bật (Mode 1 hiển thị) — không đụng gì khi tắt.
    if !shared.is_assist_display_enabled() {
        return;
    }
    let mut hwnd = TIMER_HWND.with(|c| *c.borrow());
    // F4 (audit v30): hwnd có thể chưa được tạo (lần chọn đầu tiên trong phiên)
    // hoặc đã bị DestroyWindow khi TIP deactivate — đảm bảo tạo/làm mới hwnd.
    let alive = hwnd != 0
        && unsafe {
            windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(
                windows::Win32::Foundation::HWND(hwnd as *mut std::ffi::c_void),
            ))
            .as_bool()
        };
    if !alive {
        hwnd = shared.overlay.ensure_timer_hwnd();
        if hwnd == 0 {
            TIMER_HWND.with(|c| *c.borrow_mut() = 0);
            PENDING.with(|p| *p.borrow_mut() = None);
            return;
        }
    }
    PENDING.with(|p| {
        *p.borrow_mut() = Some((Rc::downgrade(shared), ctx.clone()));
    });
    // SAFETY: hwnd thuộc thread này (overlay của cùng TsfShared).
    unsafe {
        let _ = SetTimer(
            Some(windows::Win32::Foundation::HWND(
                hwnd as *mut std::ffi::c_void,
            )),
            TIMER_SELECTION_CHECK,
            DEBOUNCE_MS,
            None,
        );
    }
}

/// Timer fire → chạy check (gọi từ `overlay_wnd_proc` WM_TIMER).
#[cfg(windows)]
pub fn on_timer() {
    let hwnd = TIMER_HWND.with(|c| *c.borrow());
    if hwnd != 0 {
        // SAFETY: một lần fire là đủ — hủy timer.
        unsafe {
            let _ = KillTimer(
                Some(windows::Win32::Foundation::HWND(
                    hwnd as *mut std::ffi::c_void,
                )),
                TIMER_SELECTION_CHECK,
            );
        }
    }
    let Some((weak, ctx)) = PENDING.with(|p| p.borrow_mut().take()) else {
        return;
    };
    let Some(shared) = weak.upgrade() else {
        return;
    };
    let session: ITfEditSession = SelectionCheckSession::new(shared.clone(), ctx.clone()).into();
    // SAFETY: ctx hợp lệ trong callback TSF của thread này.
    let hr =
        unsafe { ctx.RequestEditSession(shared.tid, &session, TF_ES_ASYNCDONTCARE | TF_ES_READ) };
    let _ = hr;
}

/// Đọc toàn bộ UTF-16 từ `sel` theo từng chunk `READ_CHUNK_UNITS` bằng `Clone` +
/// `TF_TF_MOVESTART` (không sửa anchor của `sel`). Trả `None` nếu lỗi COM hoặc
/// vùng chọn vượt quá `max_units`.
#[cfg(windows)]
unsafe fn read_range_utf16(sel: &ITfRange, ec: u32, max_units: usize) -> Option<Vec<u16>> {
    let cur = sel.Clone().ok()?;
    let mut out = Vec::new();
    let mut chunk = vec![0u16; READ_CHUNK_UNITS];
    loop {
        let mut fetched = 0u32;
        if cur
            .GetText(ec, TF_TF_MOVESTART, &mut chunk, &mut fetched)
            .is_err()
        {
            return None;
        }
        let n = (fetched as usize).min(chunk.len());
        if n == 0 {
            break;
        }
        if out.len().saturating_add(n) > max_units {
            return None;
        }
        out.extend_from_slice(&chunk[..n]);
        if n < READ_CHUNK_UNITS {
            break;
        }
    }
    Some(out)
}

/// Session đọc selection + check + hiện popup (SEL-3a: hỗ trợ toàn văn bản tới `DOCUMENT_MAX_CHARS`).
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct SelectionCheckSession {
    _guard: crate::class::ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    explicit: bool,
}

#[cfg(windows)]
impl SelectionCheckSession {
    pub fn new(shared: Rc<TsfShared>, ctx: ITfContext) -> Self {
        Self {
            _guard: crate::class::ObjGuard::new(),
            shared,
            ctx,
            explicit: false,
        }
    }

    pub fn new_explicit(shared: Rc<TsfShared>, ctx: ITfContext) -> Self {
        Self {
            _guard: crate::class::ObjGuard::new(),
            shared,
            ctx,
            explicit: true,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for SelectionCheckSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(ec)));
        Ok(())
    }
}

#[cfg(windows)]
impl SelectionCheckSession {
    fn run(&self, ec: u32) -> bool {
        let allowed = if self.explicit {
            self.shared.is_assist_enabled()
        } else {
            self.shared.is_assist_display_enabled()
        };
        if !allowed {
            return false;
        }
        let (auto_cap, app_disabled) = self
            .shared
            .thread
            .try_borrow()
            .map(|t| {
                (
                    t.auto_capitalize(),
                    t.assist_app_disabled(&t.field_context().app_id),
                )
            })
            .unwrap_or((true, false));
        if app_disabled {
            return false;
        }
        unsafe {
            let Some(sel) = selection_range(&self.ctx, ec) else {
                return false;
            };
            // Vùng chọn rỗng (caret) = không bôi đen → thôi.
            let Ok(empty) = sel.IsEmpty(ec) else {
                return false;
            };
            if empty.as_bool() {
                return false;
            }
            // Security gate S3 + read-only: tuyệt đối không đọc/sửa ô mật khẩu,
            // PIN hoặc trường chỉ-đọc.
            let signals = crate::edit_session::read_field_signals(&self.ctx, ec, &sel);
            if signals.read_only
                || crate::classify_tsf_field(&signals).security
                    != textvn_field_detect::SecurityState::NonSecure
            {
                return false;
            }
            let Some(units) = read_range_utf16(&sel, ec, MAX_SELECTION_CHARS) else {
                return false;
            };
            let min_len = if self.explicit {
                MIN_EXPLICIT_SELECTION_CHARS
            } else {
                MIN_SELECTION_CHARS
            };
            if units.len() < min_len {
                return false; // quá ngắn
            }
            let Some(text) = String::from_utf16(&units).ok() else {
                return false;
            };
            if !text.chars().any(|c| c.is_alphabetic()) {
                return false; // toàn số/ký hiệu — không phải câu
            }
            let Some(doc_check) =
                crate::assist::check_document_selection(&text, auto_cap, Vec::new())
            else {
                crate::edit_session::hide_assist_overlay(&self.shared);
                return false; // câu sạch — không popup (D11)
            };
            // Neo popup cạnh VÙNG CHỌN (GetTextExt trên range chọn).
            let anchor = self.selection_anchor(&sel, ec);
            crate::edit_session::show_assist_overlay_for_document_selection(
                &self.shared,
                &self.ctx,
                ec,
                doc_check,
                sel.clone(),
                anchor,
                self.explicit,
            );
            true
        }
    }

    /// Neo cạnh vùng chọn: `GetTextExt` trên range (nhiều app trả về rect
    /// bao vùng chọn — lấy góc dưới phải). Fallback: anchor caret thường.
    unsafe fn selection_anchor(&self, sel: &ITfRange, ec: u32) -> Option<Anchor> {
        get_selection_anchor(&self.ctx, sel, ec)
    }
}

/// Lấy anchor cạnh vùng chọn bôi đen.
pub(crate) unsafe fn get_selection_anchor(
    ctx: &ITfContext,
    sel: &ITfRange,
    ec: u32,
) -> Option<Anchor> {
    if let Ok(view) = ctx.GetActiveView() {
        let mut rc = RECT::default();
        let mut clipped = windows::core::BOOL::default();
        if view.GetTextExt(ec, sel, &mut rc, &mut clipped).is_ok()
            && rc.right > rc.left
            && rc.bottom > rc.top
        {
            return Some(Anchor::new(rc.left, rc.top, rc.right, rc.bottom));
        }
    }
    None
}

/// Session ÁP "Sửa tất cả" lên vùng chọn (vòng 30): SetText câu đã sửa vào
/// đúng range selection (precondition: text vùng chọn VẪN bằng câu đã check).
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct ApplySelectionFixSession {
    _guard: crate::class::ObjGuard,
    shared: std::rc::Rc<TsfShared>,
    ctx: ITfContext,
    range: ITfRange,
    expect: String,
    fixed: String,
    /// SEL-5b: số lỗi `fixed` chứa (Dream RSI `sel_fixes`, đếm khi `SetText` thành công; 0 = không đếm).
    fixes: u64,
}

#[cfg(windows)]
impl ApplySelectionFixSession {
    pub fn new(
        shared: std::rc::Rc<TsfShared>,
        ctx: ITfContext,
        range: ITfRange,
        expect: String,
        fixed: String,
        fixes: u64,
    ) -> Self {
        Self {
            _guard: crate::class::ObjGuard::new(),
            shared,
            ctx,
            range,
            expect,
            fixed,
            fixes,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for ApplySelectionFixSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(ec)));
        Ok(())
    }
}

#[cfg(windows)]
impl ApplySelectionFixSession {
    fn run(&self, _ec: u32) -> bool {
        unsafe {
            // A6 (vòng 34, parity TranscodeSession/SelectionCheckSession): gate
            // S3 + read-only re-check TRƯỚC khi ghi — ô mật khẩu/PIN/chỉ-đọc.
            let signals = crate::edit_session::read_field_signals(&self.ctx, _ec, &self.range);
            if signals.read_only
                || crate::classify_tsf_field(&signals).security
                    != textvn_field_detect::SecurityState::NonSecure
            {
                return false;
            }
            if !self.shared.is_assist_enabled() {
                return false;
            }
            // Precondition: selection vẫn còn và text vẫn khớp toàn văn bản đã check
            // (D12 TOCTOU fail-safe).
            let Ok(empty) = self.range.IsEmpty(_ec) else {
                return false;
            };
            if empty.as_bool() {
                return false;
            }
            let Some(units) = read_range_utf16(&self.range, _ec, MAX_SELECTION_CHARS) else {
                return false;
            };
            let cur = String::from_utf16(&units).unwrap_or_default();
            if cur != self.expect {
                return false;
            }
            // SetText thay vùng chọn — undo thuộc app (Notepad/Word Ctrl+Z).
            let wide: Vec<u16> = self.fixed.encode_utf16().collect();
            let ok = self.range.SetText(_ec, 0, &wide).is_ok();
            if ok {
                // SEL-5b (G19a): chỉ đếm SAU khi văn bản đã sửa thật sự vào tài liệu.
                if self.fixes > 0 {
                    if let Ok(mut drive) = self.shared.drive.try_borrow_mut() {
                        drive.note_sel_fixes(self.fixes);
                    }
                }
                // F3 (audit v30): document đã đổi — buffer câu engine stale
                // nếu vùng chọn đè lên phần engine tự gõ; reset như A2/A3.
                self.shared.reset_engine();
                self.shared.clear_assist_undo();
                let auto_cap = self
                    .shared
                    .thread
                    .try_borrow()
                    .map(|t| t.auto_capitalize())
                    .unwrap_or(true);
                // Sau fix re-check vùng đã sửa qua SEL-1: còn lỗi thì cập nhật popup,
                // sạch thì thu gọn selection về cuối vùng chọn.
                if let Some(doc_check) =
                    crate::assist::check_document_selection(&self.fixed, auto_cap, Vec::new())
                {
                    let anchor = get_selection_anchor(&self.ctx, &self.range, _ec);
                    crate::edit_session::show_assist_overlay_for_document_selection(
                        &self.shared,
                        &self.ctx,
                        _ec,
                        doc_check,
                        self.range.clone(),
                        anchor,
                        true,
                    );
                } else {
                    crate::edit_session::set_caret_after(&self.ctx, _ec, &self.range);
                }
            }
            ok
        }
    }
}

/// Yêu cầu kiểm tra toàn bộ vùng bôi đen ngay lập tức (Ctrl+Shift+F7, cả bôi chuột lẫn phím).
#[cfg(windows)]
pub fn request_selection_check(shared: &Rc<TsfShared>, ctx: &ITfContext) -> bool {
    let session: ITfEditSession =
        SelectionCheckSession::new_explicit(shared.clone(), ctx.clone()).into();
    // SAFETY: ctx hợp lệ trong callback của TSF trên thread UI.
    let hr =
        unsafe { ctx.RequestEditSession(shared.tid, &session, TF_ES_ASYNCDONTCARE | TF_ES_READ) };
    matches!(hr, Ok(code) if code.is_ok())
}

/// Yêu cầu áp sửa vùng chọn (gọi từ FixAll khi popup đến từ selection-check). `fixes` = số lỗi
/// `fixed` chứa — đếm vào Dream RSI `sel_fixes` khi `SetText` thành công (SEL-5b; 0 = không đếm).
#[cfg(windows)]
pub fn request_apply_selection_fix(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    range: &ITfRange,
    expect: &str,
    fixed: &str,
    fixes: u64,
) -> bool {
    let session: ITfEditSession = ApplySelectionFixSession::new(
        shared.clone(),
        ctx.clone(),
        range.clone(),
        expect.to_string(),
        fixed.to_string(),
        fixes,
    )
    .into();
    // SAFETY: ctx hợp lệ trên thread UI.
    let hr = unsafe {
        ctx.RequestEditSession(shared.tid, &session, TF_ES_ASYNCDONTCARE | TF_ES_READWRITE)
    };
    matches!(hr, Ok(code) if code.is_ok())
}

/// Trần ký tự cho bộ chuyển mã vùng chọn (OP-007): rộng hơn hạn mức 256 của
/// trợ lý ngữ pháp vì chuyển mã là thao tác văn bản thuần (một đoạn/bảng dài
/// vẫn hợp lệ). 64 000 code unit ≈ 64 KB bộ nhớ tạm — tuyến tính, không lag.
#[cfg(windows)]
pub(crate) const MAX_TRANSCODE_CHARS: usize = 64_000;

/// Session chuyển mã vùng bôi đen sang Unicode dựng sẵn (OP-007 · P5 §7.4).
///
/// Đọc vùng chọn **trong edit lock**, tự nhận diện bảng mã (`core::detect` —
/// fail-safe: mơ hồ ⇒ `UnicodePrecomposed` ⇒ không ghi gì), chuyển mã, rồi
/// ghi lại bằng `SetText` trên đúng range. Undo thuộc app (Ctrl+Z).
///
/// Precondition: đọc-lại vùng chọn phải bằng nội dung đã đọc lúc bắt đầu —
/// người dùng đổi vùng chọn giữa chừng thì **không ghi** (cùng nguyên tắc
/// với `ApplySelectionFixSession`).
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct TranscodeSession {
    _guard: crate::class::ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
}

#[cfg(windows)]
impl TranscodeSession {
    pub fn new(shared: Rc<TsfShared>, ctx: ITfContext) -> Self {
        Self {
            _guard: crate::class::ObjGuard::new(),
            shared,
            ctx,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for TranscodeSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(ec)));
        Ok(())
    }
}

/// E258 (#522): thời gian chờ 1 nhịp duy nhất để Chromium/Electron khởi tạo cây UIA khi lần đầu truy vấn.
const UIA_A11Y_RETRY_MS: u64 = 50; // hygiene-session: os (Win32 MTA UIA doi Chromium kich hoat a11y tree lan dau)

/// E258 (#522): kết quả đọc vùng chọn từ luồng MTA UIA gửi về luồng giao diện của TIP.
struct UiaTranscodePayload {
    tid: u32,
    target: isize,
    epoch: u64,
    posted_at: std::time::Instant,
    click_watch: textvn_win_ui::sys::ClickWatch,
    selected: String,
}

/// E258 (#522): hạn tối đa cho payload UIA nằm trong slot chờ `WM_TRANSCODE_UIA` trước khi coi là
/// quá hạn (tránh kẹt `is_uia_transcode_in_flight()` nếu thông điệp bị mất).
const UIA_TRANSCODE_PAYLOAD_TTL: std::time::Duration = std::time::Duration::from_secs(3);

static UIA_TRANSCODE_BUSY: AtomicBool = AtomicBool::new(false);
static UIA_TRANSCODE_PAYLOAD: Mutex<Option<UiaTranscodePayload>> = Mutex::new(None);

/// E258 (#522): dọn slot payload UIA khi `PostMessageW` lỗi hoặc `replay::shutdown()` huỷ cửa sổ
/// message-only, tránh `is_uia_transcode_in_flight()` bị kẹt `true` vĩnh viễn.
pub(crate) fn clear_uia_transcode_payload() {
    if let Ok(mut slot) = UIA_TRANSCODE_PAYLOAD.lock() {
        *slot = None;
    }
}

/// E258 (#522): có luồng MTA UIA đọc vùng chọn đang chạy hoặc vừa gửi kết quả chờ xử lý trên luồng
/// giao diện không — dùng để `OnPreservedKey` bỏ qua phím lặp khi người dùng giữ `Ctrl+Shift+F9`
/// thay vì huỷ kết quả đang chờ. Payload quá hạn `UIA_TRANSCODE_PAYLOAD_TTL` được tự động dọn.
#[must_use]
pub(crate) fn is_uia_transcode_in_flight() -> bool {
    if UIA_TRANSCODE_BUSY.load(Ordering::Acquire) {
        return true;
    }
    match UIA_TRANSCODE_PAYLOAD.try_lock() {
        Ok(mut slot) => match slot.as_ref() {
            Some(p) if p.posted_at.elapsed() < UIA_TRANSCODE_PAYLOAD_TTL => true,
            Some(_) => {
                *slot = None;
                false
            }
            None => false,
        },
        Err(_) => true,
    }
}

thread_local! {
    /// Giữ `Weak<TsfShared>` của luồng giao diện để chuyển mã bằng đúng `Engine` khi MTA UIA trả kết quả.
    static UIA_TRANSCODE_SHARED: RefCell<Option<Weak<TsfShared>>> = const { RefCell::new(None) };
}

/// E258 (#522): chiến lược ghi văn bản đã chuyển mã về tài liệu (hàm thuần dùng chung cho live & test).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TranscodeWritePath {
    SetText,
    CompositionWrap,
    DirectWmChar,
    GiveUp,
}

#[must_use]
pub(crate) fn select_transcode_write_path(
    set_text_ok: bool,
    comp_wrap_ok: bool,
    unicode_target: bool,
) -> TranscodeWritePath {
    if set_text_ok {
        TranscodeWritePath::SetText
    } else if comp_wrap_ok {
        TranscodeWritePath::CompositionWrap
    } else if unicode_target {
        TranscodeWritePath::DirectWmChar
    } else {
        TranscodeWritePath::GiveUp
    }
}

/// E258 (#522): chiến lược dự phòng khi TSF `GetSelection`/`GetText` trả rỗng/lỗi (Chromium/Electron/Monaco).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TranscodeReadFallback {
    None,
    ControlMessage,
    MtaUia,
}

#[must_use]
pub(crate) fn select_transcode_read_fallback(
    tsf_had_text: bool,
    is_secure_or_readonly: bool,
    input_scope_verified: bool,
    control_handled: bool,
    unicode_target: bool,
) -> TranscodeReadFallback {
    if tsf_had_text || is_secure_or_readonly || !unicode_target {
        TranscodeReadFallback::None
    } else if input_scope_verified && control_handled {
        TranscodeReadFallback::ControlMessage
    } else {
        TranscodeReadFallback::MtaUia
    }
}

/// E258 (#522): thử ghi `wide` lên `sel` bằng `ITfContextComposition::StartComposition` → `SetText` →
/// `EndComposition` (Chromium/Electron `TSFTextStore::SetText` từ chối ghi khi chưa mở composition).
#[cfg(windows)]
unsafe fn replace_range_via_composition(
    ctx: &ITfContext,
    ec: u32,
    sel: &ITfRange,
    wide: &[u16],
) -> bool {
    let Ok(comp_ctx) = ctx.cast::<ITfContextComposition>() else {
        return false;
    };
    let Ok(comp) = comp_ctx.StartComposition(ec, sel, None) else {
        return false;
    };
    let wrote = comp.GetRange().and_then(|r| r.SetText(ec, 0, wide)).is_ok();
    let _ = comp.EndComposition(ec);
    wrote
}

/// E258 (#522): khởi chạy truy vấn UIA bất đồng bộ từ cửa sổ đang focus (dùng khi `ctx` là `None`
/// trong `OnPreservedKey` hoặc TSF không đọc được vùng chọn). Luôn kiểm mật khẩu S3 trước.
#[cfg(windows)]
pub(crate) fn spawn_uia_transcode_fallback_from_focus(shared: &Rc<TsfShared>) -> bool {
    if crate::edit_session::focus_is_password_edit() {
        return false;
    }
    // SAFETY: gọi trên thread UI của app.
    let target = unsafe { GetFocus() };
    spawn_uia_transcode_fallback(shared, target)
}

/// E258 (#522): khởi chạy truy vấn UIA bất đồng bộ trên luồng MTA (không chặn luồng giao diện,
/// không deadlock `WM_GETOBJECT`, tối đa 1 lượt tại một thời điểm).
#[cfg(windows)]
fn spawn_uia_transcode_fallback(shared: &Rc<TsfShared>, target: HWND) -> bool {
    if target.is_invalid() || unsafe { !IsWindowUnicode(target).as_bool() } {
        return false;
    }
    let Some(replay_hwnd) = crate::replay::message_window_hwnd() else {
        return false;
    };
    if UIA_TRANSCODE_BUSY
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return false;
    }
    let _ = UIA_TRANSCODE_SHARED.with(|slot| {
        slot.try_borrow_mut()
            .map(|mut s| *s = Some(Rc::downgrade(shared)))
    });
    let tid = shared.tid;
    let target_raw = target.0 as isize;
    let epoch = crate::replay::direct_epoch();
    let click_watch = textvn_win_ui::sys::ClickWatch::start();
    // SAFETY: GetCurrentProcessId là Win32 syscall thuần chỉ đọc.
    let current_pid = unsafe { GetCurrentProcessId() };
    // E258: giữ ObjGuard suốt vòng đời luồng nền để `DllCanUnloadNow` không dỡ DLL giữa chừng.
    let dll_guard = crate::class::ObjGuard::new();
    let spawned = std::thread::Builder::new()
        .name("textvn-uia-transcode".to_string())
        .spawn(move || {
            let _dll_guard = dll_guard;
            struct BusyGuard;
            impl Drop for BusyGuard {
                fn drop(&mut self) {
                    UIA_TRANSCODE_BUSY.store(false, Ordering::Release);
                }
            }
            let _guard = BusyGuard;
            // SAFETY: khởi tạo COM MTA cho chính luồng nền này và giải phóng trước khi thoát.
            let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            if !com_ok {
                return;
            }
            let mut selected = crate::cuas::read_uia_selected_text(
                tid,
                Some(current_pid),
                crate::cuas::MAX_DIRECT_SELECTION_UNITS,
            );
            if selected.is_none() {
                std::thread::sleep(std::time::Duration::from_millis(UIA_A11Y_RETRY_MS));
                selected = crate::cuas::read_uia_selected_text(
                    tid,
                    Some(current_pid),
                    crate::cuas::MAX_DIRECT_SELECTION_UNITS,
                );
            }
            unsafe { CoUninitialize() };
            let Some(selected) = selected else {
                return;
            };
            if let Ok(mut slot) = UIA_TRANSCODE_PAYLOAD.lock() {
                *slot = Some(UiaTranscodePayload {
                    tid,
                    target: target_raw,
                    epoch,
                    posted_at: std::time::Instant::now(),
                    click_watch,
                    selected,
                });
            }
            // SAFETY: post thông điệp nội bộ về cửa sổ message-only của luồng giao diện.
            let posted = unsafe {
                PostMessageW(
                    Some(HWND(replay_hwnd as *mut _)),
                    crate::replay::WM_TRANSCODE_UIA,
                    WPARAM(0),
                    LPARAM(0),
                )
            };
            if posted.is_err() {
                clear_uia_transcode_payload();
            }
        })
        .is_ok();
    if !spawned {
        UIA_TRANSCODE_BUSY.store(false, Ordering::Release);
    }
    spawned
}

/// E258 (#522): nhận kết quả đọc vùng chọn từ luồng MTA UIA trên luồng giao diện, chuyển mã bằng
/// đúng `Engine` của phiên rồi giao qua `replay::run_or_wait` (đợi nhả `Ctrl+Shift` rồi gửi `WM_CHAR`).
#[cfg(windows)]
pub(crate) fn on_uia_transcode_ready(replay_hwnd: HWND) {
    let payload = UIA_TRANSCODE_PAYLOAD
        .lock()
        .ok()
        .and_then(|mut slot| slot.take());
    let Some(mut p) = payload else {
        return;
    };
    if p.posted_at.elapsed() >= UIA_TRANSCODE_PAYLOAD_TTL
        || p.epoch != crate::replay::direct_epoch()
        || p.click_watch.clicked()
        || textvn_win_ui::sys::mouse_down()
    {
        crate::trace::event(p.tid, format_args!("transcode uia skip: stale"));
        return;
    }
    let shared = UIA_TRANSCODE_SHARED
        .with(|slot| slot.try_borrow().ok().and_then(|s| s.clone()))
        .and_then(|w| w.upgrade());
    let Some(shared) = shared else {
        return;
    };
    let converted = shared
        .thread
        .try_borrow()
        .ok()
        .and_then(|thread| thread.engine.convert_selection(&p.selected));
    let Some(converted) = converted.filter(|c| *c != p.selected) else {
        crate::trace::event(p.tid, format_args!("transcode uia: nothing to change"));
        return;
    };
    let target = HWND(p.target as *mut _);
    let Some(job) =
        crate::cuas::make_direct_selection_job(p.tid, target, &converted, p.epoch, p.click_watch)
    else {
        return;
    };
    shared.reset_engine();
    shared.clear_assist_undo();
    crate::replay::run_or_wait(replay_hwnd, 0, job, 0);
}

#[cfg(windows)]
impl TranscodeSession {
    fn fallback_unreadable_selection(
        &self,
        is_secure_or_readonly: bool,
        input_scope_verified: bool,
    ) -> bool {
        // SAFETY: gọi trên thread UI của app.
        let target = unsafe { GetFocus() };
        let unicode_target = !target.is_invalid() && unsafe { IsWindowUnicode(target).as_bool() };
        if is_secure_or_readonly || !unicode_target {
            return false;
        }
        // S3: chỉ gọi control-message `WM_GETTEXT` khi đã xác nhận `InputScope` không phải mật khẩu;
        // nếu `sel` là `None` (chưa rõ InputScope) thì chỉ dùng đường MTA UIA (kiểm `CurrentIsPassword`).
        let control_handled = input_scope_verified
            && crate::cuas::schedule_selection_convert_focus(self.shared.tid, |t| {
                self.shared
                    .thread
                    .try_borrow()
                    .ok()
                    .and_then(|thread| thread.engine.convert_selection(t))
            });
        match select_transcode_read_fallback(
            false,
            is_secure_or_readonly,
            input_scope_verified,
            control_handled,
            unicode_target,
        ) {
            TranscodeReadFallback::ControlMessage => {
                self.shared.reset_engine();
                self.shared.clear_assist_undo();
                true
            }
            TranscodeReadFallback::MtaUia => spawn_uia_transcode_fallback(&self.shared, target),
            TranscodeReadFallback::None => false,
        }
    }

    fn run(&self, ec: u32) -> bool {
        unsafe {
            // S3: kiểm mật khẩu cửa sổ EDIT ngay cả khi TSF không trả selection.
            if crate::edit_session::focus_is_password_edit() {
                return false;
            }
            let sel = selection_range(&self.ctx, ec);
            let mut secure_or_readonly = false;
            let input_scope_verified = sel.is_some();
            if let Some(sel) = sel.as_ref() {
                let signals = crate::edit_session::read_field_signals(&self.ctx, ec, sel);
                secure_or_readonly = signals.read_only
                    || crate::classify_tsf_field(&signals).security
                        != textvn_field_detect::SecurityState::NonSecure;
                if secure_or_readonly {
                    return false;
                }
            } else if let Ok(status) = self.ctx.GetStatus() {
                if status.dwDynamicFlags & windows::Win32::UI::TextServices::TF_SD_READONLY != 0 {
                    return false;
                }
            }

            let tsf_units = sel.as_ref().and_then(|sel| {
                let empty = sel.IsEmpty(ec).ok()?;
                if empty.as_bool() {
                    return None;
                }
                read_range_utf16(sel, ec, MAX_TRANSCODE_CHARS).filter(|u| !u.is_empty())
            });

            let (Some(sel), Some(units)) = (sel, tsf_units) else {
                crate::trace::event(
                    self.shared.tid,
                    format_args!("transcode tsf unreadable -> fallback"),
                );
                return self
                    .fallback_unreadable_selection(secure_or_readonly, input_scope_verified);
            };
            let Some(text) = String::from_utf16(&units).ok() else {
                return false;
            };
            // R2-139: chuyển đổi THÔNG MINH theo kiểu gõ + bảng mã đang dùng —
            // chữ lạ do đọc nhầm UTF-8, bảng mã cũ → bảng mã đang dùng, từ ASCII gõ
            // nhầm chế độ E → gõ lại (logic duy nhất trong core, dùng chung 3 OS).
            let converted = self
                .shared
                .thread
                .try_borrow()
                .ok()
                .and_then(|thread| thread.engine.convert_selection(&text));
            let Some(converted) = converted.filter(|c| *c != text) else {
                return false; // không đổi gì ⇒ không ghi document
            };
            // Đọc-lại NGAY TRONG lock trước khi ghi — chống TOCTOU.
            if read_range_utf16(&sel, ec, MAX_TRANSCODE_CHARS).as_deref() != Some(units.as_slice())
            {
                return false;
            }
            let wide: Vec<u16> = converted.encode_utf16().collect();
            let set_text_ok = sel.SetText(ec, 0, &wide).is_ok();
            let comp_wrap_ok =
                !set_text_ok && replace_range_via_composition(&self.ctx, ec, &sel, &wide);
            let target = GetFocus();
            let unicode_target = !target.is_invalid() && IsWindowUnicode(target).as_bool();
            let applied =
                match select_transcode_write_path(set_text_ok, comp_wrap_ok, unicode_target) {
                    TranscodeWritePath::SetText | TranscodeWritePath::CompositionWrap => true,
                    TranscodeWritePath::DirectWmChar => {
                        crate::cuas::schedule_direct_selection_replace(self.shared.tid, &converted)
                    }
                    TranscodeWritePath::GiveUp => false,
                };
            if !applied {
                return false;
            }
            // Document đã đổi: buffer câu engine stale + undo A3 không còn đúng.
            self.shared.reset_engine();
            self.shared.clear_assist_undo();
            crate::trace::event(
                self.shared.tid,
                format_args!("transcode applied: {} units", units.len()),
            );
            true
        }
    }
}

/// OP-007 — yêu cầu chuyển mã vùng bôi đen (gọi từ chord Ctrl+Shift+F9).
/// `true` = đã xin được session (phím nên bị nuốt).
#[cfg(windows)]
pub fn request_transcode(shared: &Rc<TsfShared>, ctx: &ITfContext) -> bool {
    let session: ITfEditSession = TranscodeSession::new(shared.clone(), ctx.clone()).into();
    let hr = unsafe {
        ctx.RequestEditSession(shared.tid, &session, TF_ES_ASYNCDONTCARE | TF_ES_READWRITE)
    };
    matches!(hr, Ok(code) if code.is_ok())
}

#[cfg(all(test, windows))]
mod tests {
    use super::{
        is_selection_key_up, select_transcode_read_fallback, select_transcode_write_path,
        TranscodeReadFallback, TranscodeWritePath,
    };

    /// E258 (#522) P/N/B: chiến lược đọc/ghi cho `Ctrl+Shift+F9` (kể cả Chromium/Electron từ chối
    /// `SetText` ngoài composition hoặc trả `GetSelection` rỗng) và FFI `convert_selection` thật trên
    /// chuỗi lỗi font UTF-8/CP1252 (`MOJIBAKE` → `Tiếng Việt`).
    #[test]
    fn e258_transcode_strategy_and_mojibake_pnb() {
        // P: ghi trực tiếp -> SetText; Chromium từ chối SetText nhưng nhận StartComposition -> CompositionWrap;
        // cả hai lỗi trên cửa sổ Unicode -> DirectWmChar; cửa sổ không Unicode -> GiveUp.
        assert_eq!(
            select_transcode_write_path(true, false, true),
            TranscodeWritePath::SetText
        );
        assert_eq!(
            select_transcode_write_path(false, true, true),
            TranscodeWritePath::CompositionWrap
        );
        assert_eq!(
            select_transcode_write_path(false, false, true),
            TranscodeWritePath::DirectWmChar
        );
        assert_eq!(
            select_transcode_write_path(false, false, false),
            TranscodeWritePath::GiveUp
        );

        // P/N/B dự phòng khi TSF GetSelection rỗng/lỗi: chỉ dùng ControlMessage khi đã xác nhận InputScope;
        // khi chưa rõ InputScope (sel == None) chỉ đi MTA UIA; ô mật khẩu/chỉ-đọc (S3) luôn None.
        assert_eq!(
            select_transcode_read_fallback(false, false, true, true, true),
            TranscodeReadFallback::ControlMessage
        );
        assert_eq!(
            select_transcode_read_fallback(false, false, false, true, true),
            TranscodeReadFallback::MtaUia
        );
        assert_eq!(
            select_transcode_read_fallback(false, false, true, false, true),
            TranscodeReadFallback::MtaUia
        );
        assert_eq!(
            select_transcode_read_fallback(false, true, true, false, true),
            TranscodeReadFallback::None
        );
        assert_eq!(
            select_transcode_read_fallback(false, true, true, true, true),
            TranscodeReadFallback::None
        );
        assert_eq!(
            select_transcode_read_fallback(true, false, true, false, true),
            TranscodeReadFallback::None
        );
        assert_eq!(
            select_transcode_read_fallback(false, false, true, false, false),
            TranscodeReadFallback::None
        );

        // Kiểm FFI thật của `windows-tsf::EngineSession::convert_selection` với đúng chuỗi chủ repo báo.
        const MOJIBAKE: &str = "Ti\u{00e1}\u{00ba}\u{00bf}ng Vi\u{00e1}\u{00bb}\u{2021}t";
        const VN_WANT: &str = "Ti\u{1ebf}ng Vi\u{1ec7}t";
        const DI_HOC: &str = "t\u{00f4}i \u{0111}i h\u{1ecd}c";
        let engine = crate::EngineSession::new().expect("create TSF engine");
        assert_eq!(engine.convert_selection(MOJIBAKE).as_deref(), Some(VN_WANT));
        assert_eq!(
            engine.convert_selection("tooi ddi hocj").as_deref(),
            Some(DI_HOC)
        );
        assert_eq!(engine.convert_selection(VN_WANT), None);
    }

    /// E258 (#522) P/N/B: giữ `Ctrl+Shift+F9` gọi lặp `OnPreservedKey` không huỷ luồng UIA đang
    /// đọc hoặc `DirectSelection` đang chờ nhả phím bổ trợ.
    #[cfg(windows)]
    #[test]
    fn e258_preserved_key_repeat_does_not_invalidate_in_flight_pnb() {
        use super::{
            clear_uia_transcode_payload, is_uia_transcode_in_flight, UiaTranscodePayload,
            UIA_TRANSCODE_BUSY, UIA_TRANSCODE_PAYLOAD, UIA_TRANSCODE_PAYLOAD_TTL,
        };
        use std::sync::atomic::Ordering;

        // N: bình thường không có luồng UIA hay tác vụ DirectSelection đang chờ.
        UIA_TRANSCODE_BUSY.store(false, Ordering::Release);
        clear_uia_transcode_payload();
        crate::replay::invalidate_direct_replace();
        assert!(!is_uia_transcode_in_flight());
        assert!(!crate::replay::has_pending_direct_selection());

        // P1: đang chạy luồng MTA UIA (`UIA_TRANSCODE_BUSY == true`).
        UIA_TRANSCODE_BUSY.store(true, Ordering::Release);
        assert!(is_uia_transcode_in_flight());
        UIA_TRANSCODE_BUSY.store(false, Ordering::Release);
        assert!(!is_uia_transcode_in_flight());

        // P2: luồng MTA vừa ghi xong payload còn hạn vào slot chờ `WM_TRANSCODE_UIA`.
        const MOJIBAKE: &str = "Ti\u{00e1}\u{00ba}\u{00bf}ng Vi\u{00e1}\u{00bb}\u{2021}t";
        if let Ok(mut slot) = UIA_TRANSCODE_PAYLOAD.lock() {
            *slot = Some(UiaTranscodePayload {
                tid: 0,
                target: 0,
                epoch: crate::replay::direct_epoch(),
                posted_at: std::time::Instant::now(),
                click_watch: textvn_win_ui::sys::ClickWatch::start(),
                selected: MOJIBAKE.to_string(),
            });
        }
        assert!(is_uia_transcode_in_flight());

        // N1: `PostMessageW` lỗi hoặc `replay::shutdown()` gọi `clear_uia_transcode_payload()`
        // ⇒ slot được dọn ngay, không kẹt `Ctrl+Shift+F9` vĩnh viễn.
        clear_uia_transcode_payload();
        assert!(!is_uia_transcode_in_flight());

        // N2: payload bị bỏ quên quá `UIA_TRANSCODE_PAYLOAD_TTL` ⇒ tự động hết hạn & tự dọn slot.
        if let Some(expired) = std::time::Instant::now()
            .checked_sub(UIA_TRANSCODE_PAYLOAD_TTL + std::time::Duration::from_secs(1))
        {
            if let Ok(mut slot) = UIA_TRANSCODE_PAYLOAD.lock() {
                *slot = Some(UiaTranscodePayload {
                    tid: 0,
                    target: 0,
                    epoch: crate::replay::direct_epoch(),
                    posted_at: expired,
                    click_watch: textvn_win_ui::sys::ClickWatch::start(),
                    selected: MOJIBAKE.to_string(),
                });
            }
            assert!(!is_uia_transcode_in_flight());
            assert!(UIA_TRANSCODE_PAYLOAD
                .lock()
                .expect("payload lock")
                .is_none());
        }
    }

    /// Vòng 30 — phân biệt bôi-đen-để-sửa vs đọc/copy: chỉ key-up
    /// selection KHÔNG Ctrl/Win (Ctrl+A/C/X = copy ops → bỏ).
    #[test]
    fn chi_selection_key_khong_ctrl() {
        const SHIFT: u32 = 0x1;
        const CTRL: u32 = 0x2;
        const WIN: u32 = 0x8;
        // Shift + mũi tên/Home/End → là.
        assert!(is_selection_key_up(0x25, SHIFT)); // ←
        assert!(is_selection_key_up(0x27, SHIFT)); // →
        assert!(is_selection_key_up(0x23, SHIFT)); // End
        assert!(is_selection_key_up(0x24, SHIFT)); // Home
        assert!(is_selection_key_up(0x10, 0)); // Shift tự nhả
                                               // Ctrl giữ (Ctrl+C/Ctrl+X/Ctrl+A) → KHÔNG (tránh nhầm copy).
        assert!(!is_selection_key_up(0x43, CTRL)); // C
        assert!(!is_selection_key_up(0x58, CTRL)); // X
        assert!(!is_selection_key_up(0x25, CTRL)); // Ctrl+← (word-nav)
                                                   // Win giữ → không.
        assert!(!is_selection_key_up(0x25, WIN));
        // Phím thường không Shift (gõ chữ) → không kích hoạt.
        assert!(!is_selection_key_up(0x41, 0)); // 'a'
                                                // A10: Shift+letter không còn là tín hiệu selection (gõ chữ hoa thường
                                                // thường nhả Shift ⇒ session READ vô ích; bôi-đen bằng Shift+letter
                                                // thực tế luôn kéo dài bằng mũi tên — nằm trong danh sách phím trên).
        assert!(!is_selection_key_up(0x41, 0x1)); // Shift+a
                                                  // F-key bị lọc (audit v30 F5: bôi đen bằng chuột rồi bấm F5
                                                  // không được coi là "đang soạn thảo").
        assert!(!is_selection_key_up(0x70, 0));
        // Alt+← (Back browser) → KHÔNG.
        assert!(!is_selection_key_up(0x25, 0x4));
    }
}
