// SPDX-License-Identifier: GPL-3.0-or-later
//! R2-132 — sửa đuôi câu ở app IMM32 chạy qua CUAS (Notepad++, WinForms, Delphi…).
//!
//! Với CUAS, text store của TSF chỉ chứa composition: `ShiftStart` không lùi qua
//! chữ đã commit (đo thật trên Notepad++: `shift 0/-12`) nên mọi kiểu sửa lùi
//! của trợ lý (A2 chọn gợi ý, A3 "Sửa tất cả", phím tắt) không làm gì. Đường
//! dự phòng ở đây không dùng range TSF:
//!
//! 1. Hẹn việc qua hàng đợi `replay.rs` (đi vòng vài lượt message) để app đã
//!    nhận xong kết quả composition vừa commit.
//! 2. Lúc giao: đọc chữ trước caret bằng `WM_IME_REQUEST/IMR_DOCUMENTFEED`
//!    (Scintilla, RichEdit… hỗ trợ); control họ EDIT không trả document feed
//!    (EDIT chuẩn, WinForms TextBox, Delphi TEdit/TMemo — R2-137, đo thật trên
//!    host 32-bit) ⇒ đọc bằng `EM_GETSEL` + `WM_GETTEXT`. Chỉ sửa khi đuôi đó
//!    **khớp đúng** đuôi câu engine đã phân tích (D12 — chống caret đã bị dời
//!    bằng chuột). Không đọc được ⇒ không sửa (fail-safe).
//! 3. Post `VK_BACK` × số glyph rồi `WM_CHAR` từng code unit của bản sửa vào
//!    chính control đang focus — cùng process, cùng thread UI (như replay.rs:
//!    không `SendInput`, không hook).
//!
//! Chỉ cửa sổ Unicode (`IsWindowUnicode`): `WM_CHAR` của cửa sổ ANSI làm mất
//! chữ Việt. Không ghi nội dung chữ vào trace (S2) — chỉ lý do + số đếm.

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, MapVirtualKeyW, MAPVK_VK_TO_VSC, VK_BACK,
};
use windows::Win32::UI::TextServices::{ITfContext, TF_SS_TRANSITORY};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, IsWindow, IsWindowUnicode, PostMessageW, SendMessageW, WM_CHAR, WM_GETTEXT,
    WM_GETTEXTLENGTH, WM_KEYDOWN, WM_KEYUP,
};

/// `WM_IME_REQUEST` / `IMR_DOCUMENTFEED` (imm.h) — khai báo tại chỗ để không
/// kéo cả feature `Win32_UI_Input_Ime` chỉ vì một hằng và một struct.
const WM_IME_REQUEST: u32 = 0x0288;
const IMR_DOCUMENTFEED: usize = 7;
/// `EM_GETSEL`/`EM_SETSEL`/`EM_REPLACESEL` (winuser.h) — khai báo tại chỗ,
/// không kéo `Win32_UI_Controls`.
const EM_GETSEL: u32 = 0x00B0;
const EM_SETSEL: u32 = 0x00B1;
const EM_REPLACESEL: u32 = 0x00C2;
/// `IMR_RECONVERTSTRING` (imm.h) và thông điệp Scintilla (Scintilla.h).
const IMR_RECONVERTSTRING: usize = 4;
/// `EM_GETSELTEXT` (richedit.h: WM_USER + 62).
const EM_GETSELTEXT: u32 = 0x0400 + 62;
const SCI_GETCODEPAGE: u32 = 2137;
const SCI_GETSELTEXT: u32 = 2161;
const SCI_REPLACESEL: u32 = 2170;
/// Trần vùng chọn chuyển đổi / kiểm tra ngữ pháp toàn văn bản (khớp `MAX_TRANSCODE_CHARS`).
const MAX_SELECTION_UNITS: usize = 64 * 1024;
/// Trần kích thước document feed (một dòng): quá thì không sửa.
const MAX_FEED_BYTES: usize = 64 * 1024;
/// Trần số Backspace một lần sửa (câu trợ lý ≤ 256 ký tự).
const MAX_BACKSPACES: usize = 512;
/// E257: trần số ký tự xoá trước con trỏ ở nhánh dự phòng trực tiếp (`DirectReplace` cho
/// Chromium/Electron khi TSF không lùi được qua chữ đã commit trước composition).
pub const MAX_DIRECT_DELETE: usize = 64;
/// E258 (#522): trần số đơn vị UTF-16 bơm trực tiếp qua `WM_CHAR` / `SendInput` (hàng đợi Windows
/// mặc định chỉ chứa 10 000 tin — giữ dưới 4 000 để không bao giờ bị cắt cụt giữa chừng).
pub const MAX_DIRECT_SELECTION_UNITS: usize = 4000;

/// E258 (#522, G22): kiểm chuỗi thay thế có an toàn để gửi trực tiếp (`WM_CHAR` / `SendInput`)
/// đè lên vùng chọn không — dùng chung cho cả `windows-tsf` và `windows-hook`:
/// - Không rỗng và không vượt `MAX_DIRECT_SELECTION_UNITS` đơn vị UTF-16;
/// - Không chứa ký tự điều khiển (`\r`, `\n`, `\t`, `< 0x20`, `0x7F`…) vốn có thể gửi form/tin
///   nhắn hoặc nhảy sang ô nhập khác.
#[must_use]
pub fn is_safe_direct_selection_text(text: &str) -> bool {
    if text.is_empty() || text.chars().any(char::is_control) {
        return false;
    }
    let units = text.encode_utf16().count();
    units > 0 && units <= MAX_DIRECT_SELECTION_UNITS
}

/// E258 (#522): quyết định thuần (fail-closed) cho kết quả đọc vùng chọn qua UIA:
/// chỉ cho phép khi ô đang bật, KHÔNG phải mật khẩu, có ĐÚNG 1 vùng chọn, không bị đánh dấu
/// chỉ-đọc, và có ít nhất một thuộc tính (`UIA_IsReadOnlyAttributeId` hoặc `ValuePattern.IsReadOnly`)
/// xác nhận rõ ràng ô có thể sửa (`Some(false)`).
#[must_use]
pub fn uia_selection_allowed(
    enabled: bool,
    is_password: bool,
    value_read_only: Option<bool>,
    range_read_only: Option<bool>,
    range_count: i32,
) -> bool {
    if !enabled || is_password || range_count != 1 {
        return false;
    }
    if value_read_only == Some(true) || range_read_only == Some(true) {
        return false;
    }
    range_read_only == Some(false) || value_read_only == Some(false)
}

/// `RECONVERTSTRING` (imm.h) — 8 DWORD, chuỗi UTF-16 nằm sau header.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ReconvertString {
    dw_size: u32,
    dw_version: u32,
    dw_str_len: u32,
    dw_str_offset: u32,
    dw_comp_str_len: u32,
    dw_comp_str_offset: u32,
    dw_target_str_len: u32,
    dw_target_str_offset: u32,
}

/// Việc CUAS / dự phòng chờ giao (hàng đợi `replay.rs`, chờ nhả phím bổ trợ).
pub enum Job {
    /// Sửa đuôi câu trước caret (trợ lý / macro CUAS — R2-132/R2-137/E257).
    Tail(TailFix),
    /// Thay vùng bôi đen bằng bản chuyển đổi (Ctrl+Shift+F9 — R2-139).
    Selection(SelectionFix),
    /// E257: thay `delete_units` ký tự đã commit ngay trước caret bằng `replacement` trên app TSF
    /// không phải CUAS (Chromium/Electron/WebView2…) khi `ITfRange::ShiftStart` không lùi đủ.
    Direct(DirectReplace),
    /// E258 (#522): thay vùng bôi đen trên app TSF không phải CUAS (Chromium/Electron/WebView2…)
    /// bằng `WM_CHAR` sau khi nhả `Ctrl+Shift` (không `SendInput`, không ghi đè clipboard).
    DirectSelection(DirectSelectionReplace),
}

/// E257: pha giao của `DirectReplace` — tách riêng pha xoá `VK_BACK` và pha bơm `WM_CHAR` qua một
/// lượt `WM_REPLAY` (`HOPS`) để Chromium (vốn gọi `PeekMessage(WM_CHAR)` ngay khi xử lý `WM_KEYDOWN`)
/// không nuốt chữ thay thế vào giữa các phím Backspace.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DirectStage {
    Backspaces,
    InsertText,
}

/// E257: việc thay trực tiếp `delete_units` ký tự đã commit trước composition bằng `replacement`.
pub struct DirectReplace {
    tid: u32,
    target: isize,
    delete_units: usize,
    replacement: Vec<u16>,
    /// Thế hệ tại lúc hẹn — lệch (có phím thật / đổi focus xen giữa) ⇒ bỏ ngay.
    epoch: u64,
    /// Theo dõi bấm chuột kể từ lúc hẹn — có bấm chuột xen giữa ⇒ bỏ ngay.
    click_watch: textvn_win_ui::sys::ClickWatch,
    stage: DirectStage,
    #[cfg(test)]
    skip_focus_check: bool,
}

/// E258 (#522): việc bơm `WM_CHAR` đè lên vùng bôi đen hiện hành sau khi người dùng nhả `Ctrl+Shift`.
pub struct DirectSelectionReplace {
    tid: u32,
    target: isize,
    replacement: Vec<u16>,
    epoch: u64,
    click_watch: textvn_win_ui::sys::ClickWatch,
    #[cfg(test)]
    skip_focus_check: bool,
}

/// Cách đọc/thay vùng chọn của control (R2-139).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SelKind {
    /// Họ EDIT: `EM_GETSEL` + `WM_GETTEXT` / `EM_REPLACESEL`.
    Edit,
    /// Scintilla (Notepad++): `SCI_GETSELTEXT` / `SCI_REPLACESEL` (UTF-8).
    Scintilla,
    /// Control IME-aware khác: `IMR_RECONVERTSTRING` / gõ đè `WM_CHAR`.
    Reconvert,
}

/// Việc thay vùng chọn chờ giao.
pub struct SelectionFix {
    tid: u32,
    target: isize,
    kind: SelKind,
    /// Vùng chọn lúc bấm phím (UTF-16) — lúc giao phải còn y nguyên.
    original: Vec<u16>,
    replacement: Vec<u16>,
}

/// Việc sửa đuôi câu chờ giao (giữ trong hàng đợi `replay.rs` vài lượt message).
pub struct TailFix {
    tid: u32,
    target: isize,
    /// Đuôi câu gốc (UTF-16) phải nằm ngay trước caret lúc giao.
    original_tail: Vec<u16>,
    /// Bản sửa (UTF-16) gõ lại sau khi lùi.
    replacement: Vec<u16>,
}

/// Context là CUAS (app IMM32 qua lớp tương thích) — TSF đánh dấu transitory.
pub fn is_transitory(ctx: &ITfContext) -> bool {
    // SAFETY: ctx hợp lệ trong callback/edit session của TSF.
    unsafe { ctx.GetStatus() }
        .map(|st| st.dwStaticFlags & TF_SS_TRANSITORY != 0)
        .unwrap_or(false)
}

/// Hẹn sửa đuôi câu qua đường CUAS, trả `Some(job_id)` để caller huỷ nếu bước đóng composition lỗi.
pub fn schedule_tail_fix_id(
    tid: u32,
    ctx: &ITfContext,
    original_tail: &str,
    delete_glyphs: u32,
    replacement: &str,
) -> Option<u64> {
    if !is_transitory(ctx) {
        return None;
    }
    let tail: Vec<u16> = original_tail.encode_utf16().collect();
    // Một Backspace = một ký tự: chỉ sửa khi glyph của core trùng code unit
    // (bảng mã Unicode dựng sẵn, không surrogate) — lệch thì không đoán.
    if tail.is_empty() || tail.len() != delete_glyphs as usize || tail.len() > MAX_BACKSPACES {
        crate::trace::event(tid, format_args!("assist cuas skip: glyphs"));
        return None;
    }
    // SAFETY: gọi trên thread UI của app (edit session của TIP).
    let target = unsafe { GetFocus() };
    if target.is_invalid() || unsafe { !IsWindowUnicode(target).as_bool() } {
        crate::trace::event(tid, format_args!("assist cuas skip: target"));
        return None;
    }
    let job = Job::Tail(TailFix {
        tid,
        target: target.0 as isize,
        original_tail: tail,
        replacement: replacement.encode_utf16().collect(),
    });
    let id = crate::replay::schedule_tail_fix_id(job);
    crate::trace::event(tid, format_args!("assist cuas scheduled={}", id.is_some()));
    id
}

/// Hẹn sửa đuôi câu qua đường CUAS. `true` = đã nhận việc (kết quả thật quyết
/// định lúc giao, có xác minh document feed); `false` = không áp dụng được
/// (không phải CUAS, cửa sổ không Unicode, số glyph lệch code unit…).
pub fn schedule_tail_fix(
    tid: u32,
    ctx: &ITfContext,
    original_tail: &str,
    delete_glyphs: u32,
    replacement: &str,
) -> bool {
    schedule_tail_fix_id(tid, ctx, original_tail, delete_glyphs, replacement).is_some()
}

/// E257: hẹn thay `delete_units` ký tự đã commit trước composition bằng `replacement` trên cửa sổ
/// Unicode hiện đang nhận focus khi TSF `ShiftStart` không lùi qua được chữ đã commit (ví dụ
/// `=15000000bc` + Tab trong Antigravity/Claude/Chrome/Edge/VS Code). Trả `Some(job_id)` để caller
/// huỷ ngay nếu bước xoá rỗng & đóng composition thất bại.
pub fn schedule_direct_replace(tid: u32, delete_units: u32, replacement: &str) -> Option<u64> {
    let n = delete_units as usize;
    if n == 0 || n > MAX_DIRECT_DELETE {
        crate::trace::event(tid, format_args!("direct replace skip: len={n}"));
        return None;
    }
    // SAFETY: gọi trên thread UI của app (edit session của TIP).
    let target = unsafe { GetFocus() };
    if target.is_invalid() || unsafe { !IsWindowUnicode(target).as_bool() } {
        crate::trace::event(tid, format_args!("direct replace skip: target"));
        return None;
    }
    let job = Job::Direct(DirectReplace {
        tid,
        target: target.0 as isize,
        delete_units: n,
        replacement: replacement.encode_utf16().collect(),
        epoch: crate::replay::direct_epoch(),
        click_watch: textvn_win_ui::sys::ClickWatch::start(),
        stage: DirectStage::Backspaces,
        #[cfg(test)]
        skip_focus_check: false,
    });
    let id = crate::replay::schedule_tail_fix_id(job);
    crate::trace::event(
        tid,
        format_args!("direct replace scheduled={} n={n}", id.is_some()),
    );
    id
}

/// R2-139: Ctrl+Shift+F9 ở app CUAS (Notepad++, ô EDIT/WinForms/Delphi) — text
/// store CUAS không chứa vùng chọn nên đường TSF (`TranscodeSession`) không đọc
/// được. Đọc vùng chọn thẳng từ control ngay lúc bấm phím (cùng thread UI, chỉ
/// đọc), chuyển đổi bằng `convert`, rồi hẹn THAY sau khi nhả phím bổ trợ (xác
/// minh lại vùng chọn lúc giao). `true` = phím đã được xử lý (kể cả khi không có
/// gì để đổi); `false` = không phải CUAS / không đọc được vùng chọn.
pub fn schedule_selection_convert(
    tid: u32,
    ctx: &ITfContext,
    convert: impl FnOnce(&str) -> Option<String>,
) -> bool {
    if !is_transitory(ctx) {
        return false;
    }
    schedule_selection_convert_focus(tid, convert)
}

/// E258 (#522): đọc/thay vùng bôi đen thẳng từ control đang focus (`EM_GETSEL`, `EM_GETSELTEXT`,
/// `SCI_GETSELTEXT`, `IMR_RECONVERTSTRING`) — luôn kiểm `ES_PASSWORD` (S3) TRƯỚC khi gọi `WM_GETTEXT`.
pub fn schedule_selection_convert_focus(
    tid: u32,
    convert: impl FnOnce(&str) -> Option<String>,
) -> bool {
    // SAFETY: gọi trên thread UI của app (callback phím / edit session của TIP).
    let target = unsafe { GetFocus() };
    schedule_selection_convert_hwnd(tid, target, convert)
}

/// Lõi kiểm mật khẩu S3 + đọc/hẹn thay vùng chọn trên `target` (tách riêng để test `ES_PASSWORD`).
fn schedule_selection_convert_hwnd(
    tid: u32,
    target: HWND,
    convert: impl FnOnce(&str) -> Option<String>,
) -> bool {
    if target.is_invalid()
        || crate::edit_session::is_password_edit_hwnd(target)
        || unsafe { !IsWindowUnicode(target).as_bool() }
    {
        return false;
    }
    let Some((kind, original)) = read_selection(target) else {
        crate::trace::event(tid, format_args!("transcode cuas skip: no selection"));
        return false;
    };
    if original.len() > MAX_SELECTION_UNITS {
        crate::trace::event(tid, format_args!("transcode cuas skip: selection too long"));
        return true;
    }
    let Ok(text) = String::from_utf16(&original) else {
        return true;
    };
    let Some(converted) = convert(&text).filter(|c| *c != text) else {
        crate::trace::event(tid, format_args!("transcode cuas: nothing to change"));
        return true;
    };
    let job = Job::Selection(SelectionFix {
        tid,
        target: target.0 as isize,
        kind,
        original,
        replacement: converted.encode_utf16().collect(),
    });
    let queued = crate::replay::schedule_tail_fix(job);
    crate::trace::event(tid, format_args!("transcode cuas scheduled={queued}"));
    queued
}

/// E258 (#522): tạo việc thay vùng bôi đen bằng `WM_CHAR` (sau khi nhả `Ctrl+Shift`) cho app
/// Chromium/Electron/WebView2 khi TSF `SetText` bị từ chối hoặc vùng chọn đọc qua MTA UIA.
/// Từ chối trước khi gửi bất kỳ ký tự nào nếu vượt `MAX_DIRECT_SELECTION_UNITS` (4 000) hoặc chứa
/// ký tự điều khiển (`\r`, `\n`, `\t`…).
#[must_use]
pub fn make_direct_selection_job(
    tid: u32,
    target: HWND,
    replacement: &str,
    epoch: u64,
    click_watch: textvn_win_ui::sys::ClickWatch,
) -> Option<Job> {
    if !is_safe_direct_selection_text(replacement) {
        return None;
    }
    let units: Vec<u16> = replacement.encode_utf16().collect();
    if target.is_invalid() || unsafe { !IsWindowUnicode(target).as_bool() } {
        return None;
    }
    Some(Job::DirectSelection(DirectSelectionReplace {
        tid,
        target: target.0 as isize,
        replacement: units,
        epoch,
        click_watch,
        #[cfg(test)]
        skip_focus_check: false,
    }))
}

/// E258 (#522): hẹn thay vùng bôi đen trực tiếp bằng `WM_CHAR` sau khi nhả `Ctrl+Shift`.
pub fn schedule_direct_selection_replace(tid: u32, replacement: &str) -> bool {
    // SAFETY: gọi trên thread UI của app.
    let target = unsafe { GetFocus() };
    let Some(job) = make_direct_selection_job(
        tid,
        target,
        replacement,
        crate::replay::direct_epoch(),
        textvn_win_ui::sys::ClickWatch::start(),
    ) else {
        return false;
    };
    let queued = crate::replay::schedule_tail_fix(job);
    crate::trace::event(tid, format_args!("transcode direct scheduled={queued}"));
    queued
}

/// E258 (#522, G22): đọc vùng văn bản đang bôi đen qua `IUIAutomationTextPattern::GetSelection`
/// trên luồng MTA worker (dùng chung cho cả `windows-tsf` và `windows-hook`).
///
/// An toàn S3 & chống ghi nhầm trang chỉ-đọc (fail-closed):
/// - Kiểm `CurrentIsEnabled() == true` và `CurrentIsPassword() == false`;
/// - Nếu `expected_pid` là `Some(pid)` thì kiểm `CurrentProcessId() == pid`;
/// - Chỉ nhận khi `GetSelection()` trả ĐÚNG 1 vùng chọn (`Length == 1`);
/// - Xác nhận ô sửa được qua `UIA_IsReadOnlyAttributeId` / `ValuePattern.IsReadOnly` (`uia_selection_allowed`);
/// - Trần `MAX_DIRECT_SELECTION_UNITS` (4 000) và từ chối ký tự điều khiển.
pub fn read_uia_selected_text(
    tid: u32,
    expected_pid: Option<u32>,
    max_chars: usize,
) -> Option<String> {
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::System::Variant::{VariantClear, VT_BOOL};
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationTextPattern, IUIAutomationValuePattern,
        UIA_IsReadOnlyAttributeId, UIA_TextPatternId, UIA_ValuePatternId,
    };
    let capped = max_chars.clamp(1, MAX_DIRECT_SELECTION_UNITS);
    let limit = i32::try_from(capped).ok()?;
    // SAFETY: gọi trên luồng MTA đã `CoInitializeEx(COINIT_MULTITHREADED)`.
    unsafe {
        let automation: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
        let element = automation.GetFocusedElement().ok()?;
        let enabled = element.CurrentIsEnabled().ok()?.as_bool();
        let is_password = element.CurrentIsPassword().ok()?.as_bool();
        if let Some(pid) = expected_pid {
            let elem_pid = u32::try_from(element.CurrentProcessId().ok()?).ok()?;
            if elem_pid != pid {
                crate::trace::event(tid, format_args!("transcode uia skip: pid mismatch"));
                return None;
            }
        }
        let value_ro = element
            .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .ok()
            .and_then(|v| v.CurrentIsReadOnly().ok().map(|b| b.as_bool()));
        let Ok(pattern) =
            element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
        else {
            crate::trace::event(tid, format_args!("transcode uia skip: no text pattern"));
            return None;
        };
        let ranges = pattern.GetSelection().ok()?;
        let range_count = ranges.Length().ok()?;
        if range_count != 1 {
            crate::trace::event(
                tid,
                format_args!("transcode uia skip: ranges={range_count}"),
            );
            return None;
        }
        let range = ranges.GetElement(0).ok()?;
        let range_ro = range
            .GetAttributeValue(UIA_IsReadOnlyAttributeId)
            .ok()
            .and_then(|mut var| {
                let res = if var.Anonymous.Anonymous.vt == VT_BOOL {
                    Some(var.Anonymous.Anonymous.Anonymous.boolVal.as_bool())
                } else {
                    None
                };
                let _ = VariantClear(&mut var);
                res
            });
        let allowed = uia_selection_allowed(enabled, is_password, value_ro, range_ro, range_count);
        crate::trace::event(
            tid,
            format_args!(
                "transcode uia: en={enabled} pwd={is_password} vro={value_ro:?} rro={range_ro:?} n={range_count} ok={allowed}"
            ),
        );
        if !allowed {
            return None;
        }
        let bstr = range.GetText(limit.saturating_add(1)).ok()?;
        let text = bstr.to_string();
        let len = text.encode_utf16().count();
        if !is_safe_direct_selection_text(&text) || len > capped {
            crate::trace::event(tid, format_args!("transcode uia skip: unsafe len={len}"));
            return None;
        }
        Some(text)
    }
}

/// Đọc vùng chọn (UTF-16) của control đang focus; `None` = không có / không đọc được.
fn read_selection(target: HWND) -> Option<(SelKind, Vec<u16>)> {
    // RichEdit: vị trí EM_GETSEL tính đoạn bằng CR đơn (và gồm dấu kết đoạn cuối)
    // còn WM_GETTEXT trả CRLF ⇒ cắt từ WM_GETTEXT lệch — lấy thẳng EM_GETSELTEXT.
    if class_name(target).starts_with("richedit") {
        return richedit_selection(target).map(|s| (SelKind::Edit, s));
    }
    if is_edit_family(target) {
        let (start, end) = edit_selection(target)?;
        if start == end {
            return None;
        }
        let text = window_text(target)?;
        let end = end.min(text.len());
        return text
            .get(start..end)
            .filter(|s| !s.is_empty())
            .map(|s| (SelKind::Edit, s.to_vec()));
    }
    if class_name(target) == "scintilla" {
        return scintilla_selection(target).map(|s| (SelKind::Scintilla, s));
    }
    reconvert_selection(target).map(|s| (SelKind::Reconvert, s))
}

pub(crate) fn class_name(target: HWND) -> String {
    let mut buf = [0u16; 128];
    // SAFETY: đọc tên class vào buffer cục bộ.
    let n = unsafe { GetClassNameW(target, &mut buf) };
    let n = usize::try_from(n).unwrap_or(0).min(buf.len());
    String::from_utf16_lossy(&buf[..n]).to_lowercase()
}

/// RichEdit: chữ đang chọn qua `EM_GETSELTEXT` (UTF-16, kết thúc NUL).
fn richedit_selection(target: HWND) -> Option<Vec<u16>> {
    let (start, end) = edit_selection(target)?;
    if start == end || end - start > MAX_SELECTION_UNITS {
        return None;
    }
    let mut buf = vec![0u16; end - start + 2];
    // SAFETY: buffer đủ (end - start) ký tự + NUL; SendMessage cùng thread UI.
    let got = unsafe {
        SendMessageW(
            target,
            EM_GETSELTEXT,
            None,
            Some(LPARAM(buf.as_mut_ptr() as isize)),
        )
    }
    .0;
    let got = usize::try_from(got).ok()?.min(buf.len());
    (got > 0).then(|| buf[..got].to_vec())
}

/// `EM_GETSEL` (vị trí UTF-16 của cửa sổ Unicode).
pub(crate) fn edit_selection(target: HWND) -> Option<(usize, usize)> {
    let mut start = 0u32;
    let mut end = 0u32;
    // SAFETY: SendMessage cùng thread UI; con trỏ tới biến cục bộ sống hết lời gọi.
    unsafe {
        SendMessageW(
            target,
            EM_GETSEL,
            Some(WPARAM(&mut start as *mut u32 as usize)),
            Some(LPARAM(&mut end as *mut u32 as isize)),
        );
    }
    (start <= end).then_some((start as usize, end as usize))
}

/// Toàn bộ chữ của control (`WM_GETTEXT`, tối đa `MAX_FEED_BYTES`).
fn window_text(target: HWND) -> Option<Vec<u16>> {
    // SAFETY: SendMessage cùng thread UI.
    let len = unsafe { SendMessageW(target, WM_GETTEXTLENGTH, None, None) }.0;
    let len = usize::try_from(len).ok()?;
    if len > MAX_FEED_BYTES / 2 {
        return None;
    }
    let mut text = vec![0u16; len + 1];
    // SAFETY: buffer len+1 code unit, WM_GETTEXT ghi tối đa wParam ký tự kể cả NUL.
    let got = unsafe {
        SendMessageW(
            target,
            WM_GETTEXT,
            Some(WPARAM(text.len())),
            Some(LPARAM(text.as_mut_ptr() as isize)),
        )
    }
    .0;
    let got = usize::try_from(got).ok()?.min(len);
    text.truncate(got);
    Some(text)
}

/// Scintilla: `SCI_GETSELTEXT` (byte theo code page tài liệu — chỉ UTF-8).
fn scintilla_selection(target: HWND) -> Option<Vec<u16>> {
    // SAFETY: SendMessage cùng thread UI; buffer cục bộ đủ `need` + NUL.
    unsafe {
        if SendMessageW(target, SCI_GETCODEPAGE, None, None).0 != 65001 {
            return None;
        }
        let need = SendMessageW(target, SCI_GETSELTEXT, None, None).0;
        let need = usize::try_from(need).ok()?;
        if need == 0 || need > MAX_FEED_BYTES {
            return None;
        }
        let mut bytes = vec![0u8; need + 1];
        SendMessageW(
            target,
            SCI_GETSELTEXT,
            None,
            Some(LPARAM(bytes.as_mut_ptr() as isize)),
        );
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        let text = std::str::from_utf8(&bytes[..end]).ok()?;
        (!text.is_empty()).then(|| text.encode_utf16().collect())
    }
}

/// Control IME-aware: vùng chọn qua `WM_IME_REQUEST/IMR_RECONVERTSTRING`.
fn reconvert_selection(target: HWND) -> Option<Vec<u16>> {
    // SAFETY: như `text_before_caret` — SendMessage cùng thread, buffer canh 4 byte.
    let need = unsafe {
        SendMessageW(
            target,
            WM_IME_REQUEST,
            Some(WPARAM(IMR_RECONVERTSTRING)),
            None,
        )
    }
    .0;
    let header = std::mem::size_of::<ReconvertString>();
    let need = usize::try_from(need).ok()?;
    if need <= header || need > MAX_FEED_BYTES {
        return None;
    }
    let mut buf = vec![0u32; need.div_ceil(4) + 1];
    let rc = buf.as_mut_ptr().cast::<ReconvertString>();
    // SAFETY: buf đủ chỗ cho header.
    unsafe {
        (*rc).dw_size = need as u32;
    }
    let got = unsafe {
        SendMessageW(
            target,
            WM_IME_REQUEST,
            Some(WPARAM(IMR_RECONVERTSTRING)),
            Some(LPARAM(rc as isize)),
        )
    }
    .0;
    if got == 0 {
        return None;
    }
    // SAFETY: header do app điền; offset được kiểm trong biên `need`.
    let info = unsafe { *rc };
    let str_off = info.dw_str_offset as usize;
    let str_len = info.dw_str_len as usize;
    let sel_off = info.dw_comp_str_offset as usize / 2;
    let sel_len = info.dw_comp_str_len as usize;
    if !str_off.is_multiple_of(2) || str_off + str_len * 2 > need || sel_off + sel_len > str_len {
        return None;
    }
    // SAFETY: vùng [str_off, str_off + 2*str_len) nằm trong buffer `need` byte.
    let text = unsafe {
        std::slice::from_raw_parts(
            buf.as_ptr().cast::<u8>().add(str_off).cast::<u16>(),
            str_len,
        )
    };
    (sel_len > 0).then(|| text[sel_off..sel_off + sel_len].to_vec())
}

/// Thay vùng chọn (lúc giao, sau khi nhả phím bổ trợ) — xác minh lại trước.
fn run_selection(job: &SelectionFix) {
    let target = HWND(job.target as *mut _);
    // SAFETY: HWND capture từ GetFocus cùng thread; IsWindow chặn control đã huỷ.
    if unsafe { !IsWindow(Some(target)).as_bool() } {
        crate::trace::event(job.tid, format_args!("transcode cuas skip: gone"));
        return;
    }
    match read_selection(target) {
        Some((kind, now)) if kind == job.kind && now == job.original => {}
        _ => {
            crate::trace::event(
                job.tid,
                format_args!("transcode cuas skip: selection changed"),
            );
            return;
        }
    }
    // SAFETY: SendMessage/post cùng thread UI (ngoài callback TSF); buffer NUL sống
    // hết lời gọi.
    unsafe {
        match job.kind {
            SelKind::Edit => {
                let mut text = job.replacement.clone();
                text.push(0);
                SendMessageW(
                    target,
                    EM_REPLACESEL,
                    Some(WPARAM(1)),
                    Some(LPARAM(text.as_ptr() as isize)),
                );
            }
            SelKind::Scintilla => {
                let mut utf8 = String::from_utf16_lossy(&job.replacement).into_bytes();
                utf8.push(0);
                SendMessageW(
                    target,
                    SCI_REPLACESEL,
                    None,
                    Some(LPARAM(utf8.as_ptr() as isize)),
                );
            }
            SelKind::Reconvert => {
                for &unit in &job.replacement {
                    post(target, WM_CHAR, WPARAM(unit as usize), LPARAM(1));
                }
            }
        }
    }
    crate::trace::event(
        job.tid,
        format_args!("transcode cuas applied: {} units", job.original.len()),
    );
}

/// Giao việc CUAS / dự phòng E257 + E258 (gọi từ cửa sổ message của replay.rs, ngoài edit session).
pub fn run(job: &mut Job) {
    match job {
        Job::Tail(tail) => run_tail(tail),
        Job::Selection(selection) => run_selection(selection),
        Job::Direct(direct) => run_direct(direct),
        Job::DirectSelection(direct) => run_direct_selection(direct),
    }
}

/// E257: kiểm điều kiện an toàn cho cả 2 pha của `DirectReplace` — huỷ ngay nếu có phím thật,
/// bấm chuột, đổi focus, hoặc cửa sổ đích đã đóng xen giữa.
fn direct_can_proceed(job: &mut DirectReplace, target: HWND) -> bool {
    if job.epoch != crate::replay::direct_epoch() {
        crate::trace::event(job.tid, format_args!("direct replace skip: interrupted"));
        return false;
    }
    if job.click_watch.clicked() || textvn_win_ui::sys::mouse_down() {
        crate::trace::event(job.tid, format_args!("direct replace skip: mouse click"));
        return false;
    }
    // SAFETY: HWND capture từ GetFocus cùng thread; kiểm còn sống và vẫn đang giữ focus.
    if unsafe { !IsWindow(Some(target)).as_bool() } {
        crate::trace::event(job.tid, format_args!("direct replace skip: gone"));
        return false;
    }
    #[cfg(test)]
    if job.skip_focus_check {
        return true;
    }
    if unsafe { GetFocus() != target } {
        crate::trace::event(job.tid, format_args!("direct replace skip: focus gone"));
        return false;
    }
    true
}

/// E257: giao việc thay trực tiếp theo 2 pha cho cửa sổ không phải CUAS (Chromium/Electron/WebView2…).
/// - Pha 1 (`Backspaces`): với họ EDIT dùng `EM_SETSEL`+`EM_REPLACESEL`; với app khác chỉ post
///   `VK_BACK` (`OWN_KEY`), KHÔNG xếp kèm `WM_CHAR` cùng lượt (tránh Chromium `PeekMessage(WM_CHAR)`
///   trong lúc xử lý `WM_KEYDOWN(VK_BACK)` nuốt chữ thay thế rồi xoá mất ở các Backspace kế tiếp),
///   sau đó hẹn pha 2 qua `WM_REPLAY` (`HOPS`) để chạy SAU khi mọi `VK_BACK` đã xử lý xong.
/// - Pha 2 (`InsertText`): kiểm lại focus/epoch/chuột rồi mới post `WM_CHAR`.
fn run_direct(job: &mut DirectReplace) {
    let target = HWND(job.target as *mut _);
    if !direct_can_proceed(job, target) {
        return;
    }
    match job.stage {
        DirectStage::Backspaces => {
            if let Some(before) = edit_text_before_caret(target) {
                if before.len() >= job.delete_units {
                    let caret = before.len();
                    let from = caret - job.delete_units;
                    let mut text = job.replacement.clone();
                    text.push(0);
                    // SAFETY: SendMessage cùng thread UI; buffer NUL sống trọn lời gọi.
                    unsafe {
                        SendMessageW(
                            target,
                            EM_SETSEL,
                            Some(WPARAM(from)),
                            Some(LPARAM(caret as isize)),
                        );
                        SendMessageW(
                            target,
                            EM_REPLACESEL,
                            Some(WPARAM(1)),
                            Some(LPARAM(text.as_ptr() as isize)),
                        );
                    }
                    crate::trace::event(
                        job.tid,
                        format_args!(
                            "direct replace applied (edit): -{} +{}",
                            job.delete_units,
                            job.replacement.len()
                        ),
                    );
                    return;
                }
            }
            // SAFETY: MapVirtualKeyW thuần tra bảng layout.
            let scan = unsafe { MapVirtualKeyW(u32::from(VK_BACK.0), MAPVK_VK_TO_VSC) } as isize;
            let down = LPARAM(1 | (scan << 16) | crate::replay::OWN_KEY);
            let up = LPARAM(1 | (scan << 16) | (0b11 << 30) | crate::replay::OWN_KEY);
            for _ in 0..job.delete_units {
                post(target, WM_KEYDOWN, WPARAM(VK_BACK.0 as usize), down);
                post(target, WM_KEYUP, WPARAM(VK_BACK.0 as usize), up);
            }
            let replacement = std::mem::take(&mut job.replacement);
            if !replacement.is_empty() {
                let phase2 = Job::Direct(DirectReplace {
                    tid: job.tid,
                    target: job.target,
                    delete_units: 0,
                    replacement,
                    epoch: job.epoch,
                    click_watch: job.click_watch,
                    stage: DirectStage::InsertText,
                    #[cfg(test)]
                    skip_focus_check: job.skip_focus_check,
                });
                let _ = crate::replay::schedule_tail_fix_id(phase2);
            }
            crate::trace::event(
                job.tid,
                format_args!("direct replace phase1 backspaces: -{}", job.delete_units),
            );
        }
        DirectStage::InsertText => {
            for &unit in &job.replacement {
                post(target, WM_CHAR, WPARAM(unit as usize), LPARAM(1));
            }
            crate::trace::event(
                job.tid,
                format_args!("direct replace phase2 insert: +{}", job.replacement.len()),
            );
        }
    }
}

/// E258 (#522): bơm `WM_CHAR` đè lên vùng đang bôi đen sau khi người dùng đã nhả `Ctrl+Shift`.
/// Huỷ ngay nếu có phím thật, bấm chuột, đổi focus, hoặc cửa sổ đã đóng xen giữa.
fn run_direct_selection(job: &mut DirectSelectionReplace) {
    if job.epoch != crate::replay::direct_epoch() {
        crate::trace::event(job.tid, format_args!("transcode direct skip: interrupted"));
        return;
    }
    if job.click_watch.clicked() || textvn_win_ui::sys::mouse_down() {
        crate::trace::event(job.tid, format_args!("transcode direct skip: mouse click"));
        return;
    }
    let target = HWND(job.target as *mut _);
    // SAFETY: HWND capture từ GetFocus cùng thread; kiểm còn sống và vẫn đang giữ focus.
    if unsafe { !IsWindow(Some(target)).as_bool() } {
        crate::trace::event(job.tid, format_args!("transcode direct skip: gone"));
        return;
    }
    #[cfg(test)]
    let focus_ok = job.skip_focus_check || unsafe { GetFocus() == target };
    #[cfg(not(test))]
    let focus_ok = unsafe { GetFocus() == target };
    if !focus_ok {
        crate::trace::event(job.tid, format_args!("transcode direct skip: focus gone"));
        return;
    }
    for &unit in &job.replacement {
        post(target, WM_CHAR, WPARAM(unit as usize), LPARAM(1));
    }
    crate::trace::event(
        job.tid,
        format_args!("transcode direct applied: +{} units", job.replacement.len()),
    );
}

/// Giao việc sửa đuôi câu.
fn run_tail(job: &TailFix) {
    let target = HWND(job.target as *mut _);
    // SAFETY: HWND capture từ GetFocus cùng thread; IsWindow chặn control đã huỷ.
    if unsafe { !IsWindow(Some(target)).as_bool() } {
        crate::trace::event(job.tid, format_args!("assist cuas skip: gone"));
        return;
    }
    // Họ EDIT (R2-137): đọc + sửa bằng EM_* — chọn đúng đuôi rồi EM_REPLACESEL
    // (một thao tác, Ctrl+Z của control hoàn tác được). Backspace post kiểu
    // Scintilla KHÔNG dùng được ở đây: EDIT xoá ở WM_CHAR 0x08 mà TranslateMessage
    // xếp SAU các WM_CHAR đã post ⇒ chữ mới bị chèn trước rồi bị xoá (đo thật).
    if let Some(before) = edit_text_before_caret(target) {
        if !before.ends_with(&job.original_tail) {
            crate::trace::event(
                job.tid,
                format_args!("assist cuas skip: tail mismatch ({} units)", before.len()),
            );
            return;
        }
        let caret = before.len();
        let from = caret - job.original_tail.len();
        let mut text = job.replacement.clone();
        text.push(0);
        // SAFETY: SendMessage cùng thread UI (ngoài callback TSF); buffer NUL sống
        // hết lời gọi.
        unsafe {
            SendMessageW(
                target,
                EM_SETSEL,
                Some(WPARAM(from)),
                Some(LPARAM(caret as isize)),
            );
            SendMessageW(
                target,
                EM_REPLACESEL,
                Some(WPARAM(1)),
                Some(LPARAM(text.as_ptr() as isize)),
            );
        }
        crate::trace::event(
            job.tid,
            format_args!(
                "assist cuas applied (edit): -{} +{}",
                job.original_tail.len(),
                job.replacement.len()
            ),
        );
        return;
    }
    let Some(before) = text_before_caret(target) else {
        crate::trace::event(job.tid, format_args!("assist cuas skip: no feed"));
        return;
    };
    if !before.ends_with(&job.original_tail) {
        crate::trace::event(
            job.tid,
            format_args!("assist cuas skip: tail mismatch ({} units)", before.len()),
        );
        return;
    }
    // SAFETY: MapVirtualKeyW thuần tra bảng layout.
    let scan = unsafe { MapVirtualKeyW(u32::from(VK_BACK.0), MAPVK_VK_TO_VSC) } as isize;
    let down = LPARAM(1 | (scan << 16) | crate::replay::OWN_KEY);
    let up = LPARAM(1 | (scan << 16) | (0b11 << 30) | crate::replay::OWN_KEY);
    for _ in 0..job.original_tail.len() {
        post(target, WM_KEYDOWN, WPARAM(VK_BACK.0 as usize), down);
        post(target, WM_KEYUP, WPARAM(VK_BACK.0 as usize), up);
    }
    for &unit in &job.replacement {
        post(target, WM_CHAR, WPARAM(unit as usize), LPARAM(1));
    }
    crate::trace::event(
        job.tid,
        format_args!(
            "assist cuas applied: -{} +{}",
            job.original_tail.len(),
            job.replacement.len()
        ),
    );
}

/// Bỏ việc (trace lý do — không chữ, S2).
pub fn give_up(job: &Job, why: &str) {
    let tid = match job {
        Job::Tail(tail) => tail.tid,
        Job::Selection(selection) => selection.tid,
        Job::Direct(direct) => direct.tid,
        Job::DirectSelection(direct) => direct.tid,
    };
    crate::trace::event(tid, format_args!("cuas skip: {why}"));
}

fn post(target: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) {
    // SAFETY: post tới control của app trong cùng process; lỗi bỏ qua.
    let _ = unsafe { PostMessageW(Some(target), msg, wparam, lparam) };
}

/// Control thuộc họ EDIT (EDIT chuẩn, `WindowsForms10.EDIT…`, `RichEdit20W`,
/// Delphi `TEdit`/`TMemo`) — hiểu `EM_GETSEL`/`WM_GETTEXT` theo nghĩa EDIT.
fn is_edit_family(target: HWND) -> bool {
    let class = class_name(target);
    class.contains("edit") || class.contains("memo")
}

/// R2-137: chữ trước caret của control họ EDIT (không trả document feed) qua
/// `EM_GETSEL` (vị trí UTF-16 của cửa sổ Unicode) + `WM_GETTEXT`. Có vùng chọn
/// (start ≠ end) ⇒ None (precondition "không bôi đen").
fn edit_text_before_caret(target: HWND) -> Option<Vec<u16>> {
    if !is_edit_family(target) {
        return None;
    }
    let (start, end) = edit_selection(target)?;
    if start != end {
        return None;
    }
    let text = window_text(target)?;
    text.get(..end.min(text.len())).map(<[u16]>::to_vec)
}

/// E217: chữ trước caret (≤ `max` UTF-16) đọc THẲNG từ control ở app CUAS — text store CUAS chỉ có vùng đang soạn
/// nên TSF không đọc được chữ đã chốt (session thấy rỗng ⇒ D12 không cho sửa). Gọi khi KHÔNG đang soạn, trên thread
/// UI. `None` = không phải CUAS / không đọc được ⇒ người gọi giữ đường TSF.
pub fn committed_before(ctx: &ITfContext, max: usize) -> Option<Vec<u16>> {
    if !is_transitory(ctx) {
        return None;
    }
    // SAFETY: gọi trên thread UI của app (edit session của TIP).
    let target = unsafe { GetFocus() };
    if target.is_invalid() || unsafe { !IsWindowUnicode(target).as_bool() } {
        return None;
    }
    let before = edit_text_before_caret(target).or_else(|| text_before_caret(target))?;
    Some(last_units(&before, max).to_vec())
}

/// `max` code unit cuối, không cắt đôi cặp surrogate.
fn last_units(text: &[u16], max: usize) -> &[u16] {
    let mut from = text.len().saturating_sub(max);
    if text
        .get(from)
        .is_some_and(|u| from > 0 && (0xDC00..=0xDFFF).contains(u))
    {
        from += 1;
    }
    &text[from..]
}

/// Chữ trên dòng hiện tại tới caret (UTF-16) qua `IMR_DOCUMENTFEED`.
fn text_before_caret(target: HWND) -> Option<Vec<u16>> {
    // SAFETY: SendMessage cùng thread UI (gọi thẳng WndProc của control); lần
    // đầu lParam = 0 ⇒ app trả kích thước cần cấp.
    let need =
        unsafe { SendMessageW(target, WM_IME_REQUEST, Some(WPARAM(IMR_DOCUMENTFEED)), None) }.0;
    let header = std::mem::size_of::<ReconvertString>();
    let need = usize::try_from(need).ok()?;
    if need <= header || need > MAX_FEED_BYTES {
        return None;
    }
    // Vec<u32> để buffer canh 4 byte cho header DWORD.
    let mut buf = vec![0u32; need.div_ceil(4) + 1];
    let rc = buf.as_mut_ptr().cast::<ReconvertString>();
    // SAFETY: buf đủ chỗ cho header (need > header) và canh 4 byte.
    unsafe {
        (*rc).dw_size = need as u32;
        (*rc).dw_version = 0;
    }
    let got = unsafe {
        SendMessageW(
            target,
            WM_IME_REQUEST,
            Some(WPARAM(IMR_DOCUMENTFEED)),
            Some(LPARAM(rc as isize)),
        )
    }
    .0;
    if got == 0 {
        return None;
    }
    // SAFETY: app đã điền header; mọi offset được kiểm trong biên `need` dưới đây.
    let info = unsafe { *rc };
    let str_off = info.dw_str_offset as usize;
    let str_len = info.dw_str_len as usize;
    let caret = info.dw_comp_str_offset as usize / 2;
    if !str_off.is_multiple_of(2) || str_off + str_len * 2 > need || caret > str_len {
        return None;
    }
    // SAFETY: vùng [str_off, str_off + 2*str_len) nằm trong buffer `need` byte.
    let text = unsafe {
        std::slice::from_raw_parts(
            buf.as_ptr().cast::<u8>().add(str_off).cast::<u16>(),
            str_len,
        )
    };
    Some(text[..caret].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{HINSTANCE, LRESULT};
    use windows::Win32::System::LibraryLoader::{
        GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
        GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, PeekMessageW,
        RegisterClassW, HWND_MESSAGE, MSG, PM_REMOVE, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW,
    };

    thread_local! {
        /// Bộ đệm UTF-16 giả lập ô nhập Chromium/Electron trong test `e257_run_direct_*`.
        static FAKE_CHROMIUM_BUF: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
        /// Đếm số lần `WM_KEYDOWN(VK_BACK)` thấy `WM_CHAR` đã xếp sẵn trong hàng đợi (lỗi nếu > 0).
        static FAKE_CHROMIUM_PREMATURE_CHARS: Cell<usize> = const { Cell::new(0) };
        /// Bộ đệm giả lập ô có vùng bôi đen trong test `e258_direct_selection_*`.
        static FAKE_SEL_BUF: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
        static FAKE_SEL_ACTIVE: Cell<bool> = const { Cell::new(false) };
    }

    /// Giả lập `WndProc` của Chromium: khi nhận `WM_KEYDOWN(VK_BACK)` sẽ gọi `PeekMessageW(WM_CHAR, PM_REMOVE)`
    /// gom hết các `WM_CHAR` đang chờ (y hệt `InputMethodWinBase::ProcessUnhandledKeyEvent`) TRƯỚC khi xoá 1 ký tự.
    unsafe extern "system" fn fake_chromium_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_KEYDOWN if wparam.0 == usize::from(VK_BACK.0) => {
                assert!(crate::replay::is_own_key(lparam.0));
                let mut ch_msg = MSG::default();
                while PeekMessageW(&mut ch_msg, Some(hwnd), WM_CHAR, WM_CHAR, PM_REMOVE).as_bool() {
                    FAKE_CHROMIUM_PREMATURE_CHARS.with(|c| c.set(c.get() + 1));
                    FAKE_CHROMIUM_BUF.with(|b| b.borrow_mut().push(ch_msg.wParam.0 as u16));
                }
                FAKE_CHROMIUM_BUF.with(|b| {
                    b.borrow_mut().pop();
                });
                LRESULT(0)
            }
            WM_CHAR => {
                FAKE_CHROMIUM_BUF.with(|b| b.borrow_mut().push(wparam.0 as u16));
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    /// Giả lập ô nhập Unicode có vùng đang bôi đen: `WM_CHAR` đầu tiên thay trọn vùng đang bôi đen.
    unsafe extern "system" fn fake_selection_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_CHAR {
            FAKE_SEL_BUF.with(|b| {
                let mut buf = b.borrow_mut();
                if FAKE_SEL_ACTIVE.with(|s| s.replace(false)) {
                    buf.clear();
                }
                buf.push(wparam.0 as u16);
            });
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    fn create_test_window(
        class_name: PCWSTR,
        proc_fn: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
    ) -> HWND {
        unsafe {
            let mut module = Default::default();
            let _ = GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                    | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                PCWSTR(proc_fn as *const u16),
                &mut module,
            );
            let hinst: HINSTANCE = module.into();
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc_fn),
                hInstance: hinst,
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassW(&class);
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class_name,
                PCWSTR::null(),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(hinst),
                None,
            )
            .expect("create test window")
        }
    }

    fn pump_thread_messages() {
        let mut msg = MSG::default();
        for _ in 0..512 {
            let has = unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() };
            if !has {
                break;
            }
            unsafe {
                DispatchMessageW(&msg);
            }
        }
    }

    /// E217 P/N/B: lấy đúng đuôi; ngắn hơn/rỗng ⇒ cả chuỗi; không cắt đôi emoji.
    #[test]
    fn e217_duoi_chu_truoc_caret() {
        let u = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        assert_eq!(last_units(&u("tôi đi đi học"), 6), u("đi học"));
        assert_eq!(last_units(&u("học"), 3), u("học"));
        assert_eq!(last_units(&u("học"), 256), u("học"));
        assert_eq!(last_units(&u("học"), 0), u(""));
        assert_eq!(last_units(&[], 5), u(""));
        assert_eq!(last_units(&u("a😀b"), 2), u("b"));
        assert_eq!(last_units(&u("a😀b"), 3), u("😀b"));
    }

    /// E257 P/N/B: kiểm `run_direct` hai pha trên vòng thông điệp Win32 thật giả lập Chromium
    /// (`WM_KEYDOWN(VK_BACK)` gọi `PeekMessageW(WM_CHAR)`), kèm huỷ theo `cancel_tail_fix` và
    /// `invalidate_direct_replace` khi có phím/đổi focus xen giữa.
    #[test]
    fn e257_run_direct_two_phase_chromium_peek_and_cancel_pnb() {
        let hwnd = create_test_window(w!("TextVN.TestFakeChromiumE257"), fake_chromium_wndproc);
        let seed = |s: &str| {
            FAKE_CHROMIUM_BUF.with(|b| *b.borrow_mut() = s.encode_utf16().collect());
            FAKE_CHROMIUM_PREMATURE_CHARS.with(|c| c.set(0));
        };
        let read_buf = || FAKE_CHROMIUM_BUF.with(|b| String::from_utf16_lossy(&b.borrow()));
        let make_job = |delete_units: usize, replacement: &str| {
            Job::Direct(DirectReplace {
                tid: 0,
                target: hwnd.0 as isize,
                delete_units,
                replacement: replacement.encode_utf16().collect(),
                epoch: crate::replay::direct_epoch(),
                click_watch: textvn_win_ui::sys::ClickWatch::start(),
                stage: DirectStage::Backspaces,
                skip_focus_check: true,
            })
        };

        // P: `=15000000` đã commit (9 ký tự), `bc` trong composition đã xoá rỗng; pha 1 gửi 9× VK_BACK
        // mà KHÔNG có WM_CHAR nào nằm sẵn trong hàng đợi (premature == 0), rồi pha 2 mới chèn đủ câu.
        const MONEY_WANT: &str =
            "M\u{01b0}\u{1edd}i l\u{0103}m tri\u{1ec7}u \u{0111}\u{1ed3}ng ch\u{1eb5}n";
        seed("=15000000");
        let id = crate::replay::schedule_tail_fix_id(make_job(9, MONEY_WANT))
            .expect("schedule direct replace");
        assert!(id > 0);
        pump_thread_messages();
        assert_eq!(
            FAKE_CHROMIUM_PREMATURE_CHARS.with(Cell::get),
            0,
            "Chromium PeekMessage(WM_CHAR) must NOT see replacement chars during VK_BACK phase"
        );
        assert_eq!(read_buf(), MONEY_WANT);

        // N1: đóng composition lỗi ⇒ caller gọi `cancel_tail_fix(id)` ⇒ không xoá nhầm ký tự nào.
        seed("=15000000");
        let id = crate::replay::schedule_tail_fix_id(make_job(9, MONEY_WANT))
            .expect("schedule direct replace");
        assert!(crate::replay::cancel_tail_fix(id));
        pump_thread_messages();
        assert_eq!(read_buf(), "=15000000");

        // N2: người dùng gõ thêm phím / đổi focus xen giữa ⇒ `invalidate_direct_replace()` huỷ việc ngay.
        seed("=15000000");
        let _id = crate::replay::schedule_tail_fix_id(make_job(9, MONEY_WANT))
            .expect("schedule direct replace");
        crate::replay::invalidate_direct_replace();
        pump_thread_messages();
        assert_eq!(read_buf(), "=15000000");

        // B: vượt trần `MAX_DIRECT_DELETE` hoặc `delete_units == 0` ⇒ từ chối ngay ở `schedule_direct_replace`.
        assert!(schedule_direct_replace(0, 0, "x").is_none());
        assert!(schedule_direct_replace(0, (MAX_DIRECT_DELETE + 1) as u32, "x").is_none());

        crate::replay::shutdown();
        let _ = unsafe { DestroyWindow(hwnd) };
    }

    /// E258 (#522) P/N/B: thay vùng bôi đen chữ lỗi font UTF-8/CP1252 bằng `WM_CHAR` qua `replay.rs`, huỷ
    /// khi có phím/đổi focus xen giữa, từ chối vùng > trần 4 000, từ chối ký tự điều khiển
    /// (`\n`/`\r`/`\t`), từ chối UIA chỉ-đọc / nhiều vùng chọn, và chặn ô `EDIT` mật khẩu trước `WM_GETTEXT`.
    #[test]
    fn e258_direct_selection_wm_char_and_invalidation_pnb() {
        let hwnd = create_test_window(w!("TextVN.TestFakeSelectionE258"), fake_selection_wndproc);
        let seed_selected = |s: &str| {
            FAKE_SEL_BUF.with(|b| *b.borrow_mut() = s.encode_utf16().collect());
            FAKE_SEL_ACTIVE.with(|a| a.set(true));
        };
        let read_buf = || FAKE_SEL_BUF.with(|b| String::from_utf16_lossy(&b.borrow()));
        let make_test_job = |replacement: &str| {
            Job::DirectSelection(DirectSelectionReplace {
                tid: 0,
                target: hwnd.0 as isize,
                replacement: replacement.encode_utf16().collect(),
                epoch: crate::replay::direct_epoch(),
                click_watch: textvn_win_ui::sys::ClickWatch::start(),
                skip_focus_check: true,
            })
        };

        const MOJIBAKE: &str = "Ti\u{00e1}\u{00ba}\u{00bf}ng Vi\u{00e1}\u{00bb}\u{2021}t";
        const VN_WANT: &str = "Ti\u{1ebf}ng Vi\u{1ec7}t";

        // P: vùng chọn chữ lỗi font UTF-8/CP1252 được thay trọn bằng `Tiếng Việt`.
        seed_selected(MOJIBAKE);
        assert!(crate::replay::schedule_tail_fix(make_test_job(VN_WANT)));
        pump_thread_messages();
        assert_eq!(read_buf(), VN_WANT);

        // N1: có phím thật hoặc đổi focus xen giữa ⇒ `invalidate_direct_replace()` huỷ việc, không ghi đè.
        seed_selected(MOJIBAKE);
        assert!(crate::replay::schedule_tail_fix(make_test_job(VN_WANT)));
        crate::replay::invalidate_direct_replace();
        pump_thread_messages();
        assert_eq!(read_buf(), MOJIBAKE);

        // N2: từ chối ký tự điều khiển (`\n`, `\r`, `\t`, `\0`, `\x7f`) trước khi gửi ký tự đầu tiên.
        for bad in ["line 1\nline 2", "a\rb", "col 1\tcol 2", "a\0b", "a\x7fb"] {
            assert!(!is_safe_direct_selection_text(bad), "{bad:?}");
            assert!(make_direct_selection_job(
                0,
                hwnd,
                bad,
                crate::replay::direct_epoch(),
                textvn_win_ui::sys::ClickWatch::start()
            )
            .is_none());
        }

        // B: đúng trần `MAX_DIRECT_SELECTION_UNITS` (4 000) cho qua; rỗng và 4 001 bị từ chối.
        let at_cap = "a".repeat(MAX_DIRECT_SELECTION_UNITS);
        let over_cap = "a".repeat(MAX_DIRECT_SELECTION_UNITS + 1);
        assert!(is_safe_direct_selection_text(&at_cap));
        assert!(!is_safe_direct_selection_text(&over_cap));
        assert!(make_direct_selection_job(
            0,
            hwnd,
            &at_cap,
            crate::replay::direct_epoch(),
            textvn_win_ui::sys::ClickWatch::start()
        )
        .is_some());
        assert!(make_direct_selection_job(
            0,
            hwnd,
            &over_cap,
            crate::replay::direct_epoch(),
            textvn_win_ui::sys::ClickWatch::start()
        )
        .is_none());
        assert!(make_direct_selection_job(
            0,
            hwnd,
            "",
            crate::replay::direct_epoch(),
            textvn_win_ui::sys::ClickWatch::start()
        )
        .is_none());

        // N3: UIA chỉ-đọc, không rõ sửa được, tắt, mật khẩu, hoặc nhiều vùng chọn (2 vùng) ⇒ từ chối.
        assert!(uia_selection_allowed(true, false, None, Some(false), 1));
        assert!(uia_selection_allowed(true, false, Some(false), None, 1));
        assert!(!uia_selection_allowed(
            true,
            false,
            Some(true),
            Some(false),
            1
        ));
        assert!(!uia_selection_allowed(
            true,
            false,
            Some(false),
            Some(true),
            1
        ));
        assert!(!uia_selection_allowed(true, false, None, None, 1));
        assert!(!uia_selection_allowed(
            false,
            false,
            Some(false),
            Some(false),
            1
        ));
        assert!(!uia_selection_allowed(
            true,
            true,
            Some(false),
            Some(false),
            1
        ));
        assert!(!uia_selection_allowed(
            true,
            false,
            Some(false),
            Some(false),
            2
        ));
        assert!(!uia_selection_allowed(
            true,
            false,
            Some(false),
            Some(false),
            0
        ));

        // N4 (S3): ô `EDIT` mang cờ `ES_PASSWORD` phải bị chặn TRƯỚC khi đọc `WM_GETTEXT` ở nhánh CUAS.
        const ES_PASSWORD_STYLE: u32 = 0x0020;
        let pwd_hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("EDIT"),
                w!("tooi ddi hocj"),
                WINDOW_STYLE(ES_PASSWORD_STYLE),
                0,
                0,
                100,
                24,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
            .expect("create hidden password EDIT")
        };
        unsafe {
            SendMessageW(pwd_hwnd, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(13)));
        }
        let mut convert_called = false;
        let handled = schedule_selection_convert_hwnd(0, pwd_hwnd, |_| {
            convert_called = true;
            Some(VN_WANT.to_string())
        });
        assert!(
            !handled,
            "ES_PASSWORD EDIT must be rejected by CUAS S3 gate"
        );
        assert!(
            !convert_called,
            "convert closure must never see password text"
        );
        let _ = unsafe { DestroyWindow(pwd_hwnd) };

        crate::replay::shutdown();
        let _ = unsafe { DestroyWindow(hwnd) };
    }
}
