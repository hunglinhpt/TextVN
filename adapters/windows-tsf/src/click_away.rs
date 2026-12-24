// SPDX-License-Identifier: GPL-3.0-or-later
//! E231: bấm chuột sang chỗ khác khi từ cuối còn đang soạn, ở ô nhập kiểu cũ (lớp `Edit` của Windows, chạy qua CUAS).
//!
//! Ô `Edit` không tự chốt từ đang soạn khi con trỏ bị dời: CUAS vẽ từ đó ở con trỏ MỚI, rồi chốt ở đó. Gõ "tôi đi học",
//! bấm về đầu dòng, gõ tiếp "an" thì "học" biến khỏi cuối câu và dính vào chữ mới thành "hocjan" (đo trên CI). Ứng dụng
//! nhận TSF, Scintilla, Qt tự chốt nên không cần đường này.
//!
//! Cách làm: lúc mở từ, ghi vị trí con trỏ của ô. Windows báo con trỏ nhấp nháy vừa dời (`EVENT_OBJECT_LOCATIONCHANGE`,
//! chỉ luồng này) và vừa có cú bấm chuột ⇒ huỷ phần đang soạn, trả từ về vị trí cũ, đưa con trỏ lại đúng chỗ vừa bấm.
//! Không đủ chắc chắn (chữ trong ô đã đổi, ô chỉ đọc, không phải lớp `Edit`) ⇒ để nguyên như trước.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use windows::core::{implement, Result};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::TextServices::{
    ITfComposition, ITfContext, ITfEditSession, ITfEditSession_Impl, TF_ES_READWRITE, TF_ES_SYNC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongW, IsWindowUnicode, SendMessageW, EVENT_OBJECT_LOCATIONCHANGE, GWL_STYLE,
    OBJID_CARET, WINEVENT_OUTOFCONTEXT, WM_CHAR, WM_GETTEXTLENGTH,
};

use crate::class::ObjGuard;
use crate::edit_session::TsfShared;

const EM_SETSEL: u32 = 0x00B1;
const EM_LINESCROLL: u32 = 0x00B6;
const EM_GETFIRSTVISIBLELINE: u32 = 0x00CE;
const ES_READONLY: i32 = 0x0800;

/// Ô `Edit` và vị trí con trỏ lúc bắt đầu soạn một từ (chỉ số, không chữ — G8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    hwnd: isize,
    /// Vùng chọn (UTF-16); rỗng = con trỏ. Từ chốt sẽ thay vùng này.
    sel: (usize, usize),
    len: usize,
}

/// Lớp `Edit` chuẩn và các bản dựng lại trên nó (WinForms `WindowsForms10.EDIT.…`, Delphi `TEdit`/`TMemo`). RichEdit tự
/// chốt; `SynEdit` chỉ trùng tên. `class` viết thường.
fn is_plain_edit(class: &str) -> bool {
    !class.contains("richedit")
        && !class.contains("synedit")
        && (class == "edit"
            || class.contains(".edit.")
            || (class.starts_with('t') && (class.ends_with("edit") || class.ends_with("memo"))))
}

/// Vị trí `p` của con trỏ sau khi vùng cũ `old` được thay bằng `n` đơn vị UTF-16.
fn shift_position(p: usize, old: (usize, usize), n: usize) -> usize {
    if p <= old.0 {
        p
    } else if p >= old.1 {
        p - (old.1 - old.0) + n
    } else {
        old.0 + n
    }
}

fn text_len(hwnd: HWND) -> usize {
    // SAFETY: SendMessage cùng luồng giao diện.
    usize::try_from(unsafe { SendMessageW(hwnd, WM_GETTEXTLENGTH, None, None) }.0).unwrap_or(0)
}

fn select(hwnd: HWND, (start, end): (usize, usize)) {
    // SAFETY: SendMessage cùng luồng giao diện, tham số là số.
    unsafe {
        SendMessageW(
            hwnd,
            EM_SETSEL,
            Some(WPARAM(start)),
            Some(LPARAM(end as isize)),
        );
    }
}

fn first_line(hwnd: HWND) -> isize {
    // SAFETY: như trên.
    unsafe { SendMessageW(hwnd, EM_GETFIRSTVISIBLELINE, None, None) }.0
}

/// Vừa mở một từ trong `ctx`: ghi mốc nếu là ô `Edit` qua CUAS. Gọi trong edit session, sau `StartComposition`.
pub fn note_start(shared: &Rc<TsfShared>, ctx: &ITfContext) {
    let anchor = capture(ctx);
    if anchor.is_some() {
        // Đọc trước để cú bấm cũ (bấm vào ô rồi mới gõ) không bị tính là bấm giữa lúc soạn.
        shared
            .click_watch
            .set(Some(textvn_win_ui::sys::ClickWatch::start()));
        if let Ok(mut watch) = shared.caret_watch.try_borrow_mut() {
            if watch.is_none() {
                *watch = CaretWatch::start(shared);
            }
        }
    }
    shared.edit_anchor.set(anchor);
}

fn capture(ctx: &ITfContext) -> Option<Anchor> {
    if !crate::cuas::is_transitory(ctx) {
        return None;
    }
    // SAFETY: gọi trên luồng giao diện của ứng dụng.
    let hwnd = unsafe { GetFocus() };
    if hwnd.is_invalid()
        || !is_plain_edit(&crate::cuas::class_name(hwnd))
        // SAFETY: chỉ đọc thuộc tính cửa sổ.
        || unsafe { !IsWindowUnicode(hwnd).as_bool() || GetWindowLongW(hwnd, GWL_STYLE) & ES_READONLY != 0 }
    {
        return None;
    }
    Some(Anchor {
        hwnd: hwnd.0 as isize,
        sel: crate::cuas::edit_selection(hwnd)?,
        len: text_len(hwnd),
    })
}

/// Con trỏ của ô đang soạn đã bị chuột dời ⇒ trả từ về chỗ cũ. `true` = đã làm (không còn đang soạn).
pub fn settle(shared: &TsfShared) -> bool {
    let Some(anchor) = shared.edit_anchor.get() else {
        return false;
    };
    if !shared.is_composing() {
        shared.edit_anchor.set(None);
        return false;
    }
    let hwnd = HWND(anchor.hwnd as *mut _);
    // SAFETY: chỉ đọc HWND đang giữ bàn phím của luồng này.
    if unsafe { GetFocus() } != hwnd {
        return false;
    }
    let Some(now) = crate::cuas::edit_selection(hwnd) else {
        return false;
    };
    if now == anchor.sel || text_len(hwnd) != anchor.len {
        return false;
    }
    // Chỉ khi do chuột: ứng dụng tự dời con trỏ (kiểm tra dữ liệu, tự điền) thì để nguyên đường cũ.
    let clicked = shared.click_watch.get().is_some_and(|mut w| {
        let c = w.clicked();
        shared.click_watch.set(Some(w));
        c
    });
    if !clicked && !textvn_win_ui::sys::mouse_down() {
        return false;
    }
    let Some(text) = shared
        .comp_text
        .try_borrow()
        .ok()
        .map(|t| t.iter().collect::<String>())
        .filter(|t| !t.is_empty())
    else {
        return false;
    };
    if !cancel_composition(shared) {
        return false;
    }
    shared.edit_anchor.set(None);
    let top = first_line(hwnd);
    select(hwnd, anchor.sel);
    // Gõ qua WM_CHAR như kết quả bộ gõ thường: ô vẫn áp giới hạn độ dài, chữ hoa, và báo ứng dụng "chữ đã đổi".
    for unit in text.encode_utf16() {
        // SAFETY: SendMessage cùng luồng giao diện, ngoài edit session.
        unsafe {
            SendMessageW(
                hwnd,
                WM_CHAR,
                Some(WPARAM(usize::from(unit))),
                Some(LPARAM(1)),
            )
        };
    }
    let n = (text_len(hwnd) + (anchor.sel.1 - anchor.sel.0)).saturating_sub(anchor.len);
    select(
        hwnd,
        (
            shift_position(now.0, anchor.sel, n),
            shift_position(now.1, anchor.sel, n),
        ),
    );
    let moved = top - first_line(hwnd);
    if moved != 0 {
        // SAFETY: như trên; trả ô về dòng người dùng đang xem.
        unsafe { SendMessageW(hwnd, EM_LINESCROLL, Some(WPARAM(0)), Some(LPARAM(moved))) };
    }
    if let Ok(mut guard) = shared.drive.try_borrow_mut() {
        let d = &mut *guard;
        d.session
            .event_into(textvn_session::SessionEvent::CaretMoved, &mut d.cmds);
        d.cmds.clear();
    }
    crate::edit_session::hide_assist_overlay(shared);
    shared.ghost.hide();
    crate::trace::event(shared.tid, format_args!("click away: word kept, {n} units"));
    true
}

/// Huỷ phần đang soạn, không chốt chữ nào. Không xin được quyền sửa ngay ⇒ giữ nguyên, trả `false`.
fn cancel_composition(shared: &TsfShared) -> bool {
    let Some(comp) = shared.composition.try_borrow().ok().and_then(|c| c.clone()) else {
        return false;
    };
    // SAFETY: composition của TIP này; context lấy từ chính vùng của nó.
    let done = unsafe {
        let Ok(ctx) = comp.GetRange().and_then(|r| r.GetContext()) else {
            return false;
        };
        let session: ITfEditSession = CancelSession {
            _guard: ObjGuard::new(),
            comp,
        }
        .into();
        ctx.RequestEditSession(shared.tid, &session, TF_ES_SYNC | TF_ES_READWRITE)
    };
    if !matches!(done, Ok(code) if code.is_ok()) {
        crate::trace::event(shared.tid, format_args!("click away: no lock"));
        return false;
    }
    let _ = shared.take_composition();
    shared.terminated.set(false);
    shared.reset_engine();
    true
}

#[implement(ITfEditSession)]
struct CancelSession {
    _guard: ObjGuard,
    comp: ITfComposition,
}

impl ITfEditSession_Impl for CancelSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let empty = [0u16; 1];
        // SAFETY: `ec` do TSF cấp cho phiên này; buffer có số 0 đệm sau.
        unsafe {
            self.comp.GetRange()?.SetText(ec, 0, &empty[..0])?;
            self.comp.EndComposition(ec)
        }
    }
}

thread_local! {
    static OWNER: RefCell<Weak<TsfShared>> = const { RefCell::new(Weak::new()) };
}

/// Nghe con trỏ nhấp nháy của riêng luồng này; sống từ từ đầu tiên trong ô `Edit` tới khi rời ô (`OnSetFocus`).
pub struct CaretWatch(HWINEVENTHOOK);

impl CaretWatch {
    fn start(shared: &Rc<TsfShared>) -> Option<Self> {
        OWNER.with(|o| *o.borrow_mut() = Rc::downgrade(shared));
        // SAFETY: callback ngoài ngữ cảnh, chạy trong vòng thông điệp của chính luồng này; gỡ ở Drop.
        let hook = unsafe {
            SetWinEventHook(
                EVENT_OBJECT_LOCATIONCHANGE,
                EVENT_OBJECT_LOCATIONCHANGE,
                None,
                Some(on_caret),
                windows::Win32::System::Threading::GetCurrentProcessId(),
                windows::Win32::System::Threading::GetCurrentThreadId(),
                WINEVENT_OUTOFCONTEXT,
            )
        };
        (!hook.is_invalid()).then_some(Self(hook))
    }
}

impl Drop for CaretWatch {
    fn drop(&mut self) {
        // SAFETY: hook do SetWinEventHook trả về, gỡ đúng một lần, trên luồng đã đặt.
        let _ = unsafe { UnhookWinEvent(self.0) };
    }
}

unsafe extern "system" fn on_caret(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if id_object != OBJID_CARET.0 {
        return;
    }
    // Panic qua ranh giới hệ thống = sập ứng dụng đang gõ (A10).
    let _ = std::panic::catch_unwind(|| {
        if let Some(shared) = OWNER.with(|o| o.try_borrow().ok().and_then(|w| w.upgrade())) {
            settle(&shared);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e231_vi_tri_con_tro_sau_khi_tra_tu_ve_cho_cu_pnb() {
        // P: bấm về đầu dòng thì con trỏ ở yên; bấm sau chỗ cũ thì dời theo số chữ vừa thêm.
        assert_eq!(shift_position(0, (9, 9), 3), 0);
        assert_eq!(shift_position(12, (9, 9), 3), 15);
        // B: đúng ngay chỗ cũ (không dời), và từ thay một vùng đang bôi đen.
        assert_eq!(shift_position(9, (9, 9), 3), 9);
        assert_eq!(shift_position(14, (4, 10), 3), 11);
        assert_eq!(shift_position(10, (4, 10), 3), 7);
        // N: bấm vào giữa vùng vừa bị thay ⇒ con trỏ đứng sau từ mới.
        assert_eq!(shift_position(6, (4, 10), 3), 7);
    }

    #[test]
    fn e231_chi_o_edit_that_pnb() {
        for class in [
            "edit",
            "windowsforms10.edit.app.0.141b42a_r7_ad1",
            "tedit",
            "tmemo",
            "tlabelededit",
        ] {
            assert!(is_plain_edit(class), "{class}");
        }
        for class in [
            "richedit20w",
            "windowsforms10.richedit20w.app.0.1",
            "richeditd2dpt",
            "trichedit",
            "tsynedit",
            "scintilla",
            "chrome_widgetwin_1",
            "",
        ] {
            assert!(!is_plain_edit(class), "{class}");
        }
    }
}
