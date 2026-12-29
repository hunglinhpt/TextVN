// SPDX-License-Identifier: GPL-3.0-or-later
//! Trả lại phím ranh giới cho app IMM32 chạy qua CUAS (Notepad cổ điển, WinForms, Delphi…).
//!
//! Với CUAS, phím mà TIP nhận ở pha test (`OnTestKeyDown` = TRUE) bị đổi thành
//! `VK_PROCESSKEY`: app không bao giờ thấy phím gốc, kể cả khi `OnKeyDown` sau đó trả FALSE
//! (test gõ thật trên Windows: `chaof⏎banj` → `chàoBạn`, mất Enter). Còn nếu để phím đi
//! thẳng ở pha test thì kết quả composition tới SAU phím (`⏎chào`). Nên với Enter, Tab, phím
//! điều hướng, Ctrl+… khi đang composing: TIP nhận phím, commit từ, rồi trả phím gốc về đúng
//! cửa sổ đang focus bằng `PostMessageW(WM_KEYDOWN)`.
//!
//! Thứ tự: thông điệp đi vòng qua một cửa sổ message-only của TIP vài lượt trước khi tới
//! app, để phím nằm SAU các thông điệp kết quả composition mà CUAS đưa vào hàng đợi. Thông
//! điệp posted luôn được lấy trước input phần cứng, nên phím người dùng gõ tiếp không chen
//! vào giữa.
//!
//! An toàn: chỉ post trong CHÍNH process và thread UI của app, tới cửa sổ app đang focus —
//! không `SendInput`, không hook, không đụng process khác.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Instant;

use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::{
    GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
    GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, GetKeyboardState, SetKeyboardState, VK_CONTROL, VK_LCONTROL, VK_LSHIFT,
    VK_LWIN, VK_MENU, VK_RCONTROL, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::TextServices::ITfContext;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, IsWindow, KillTimer,
    PostMessageW, RegisterClassW, SetTimer, TranslateMessage, HWND_MESSAGE, MSG, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_APP, WM_KEYDOWN, WM_KEYUP, WM_TIMER, WNDCLASSW,
};

const CLASS_NAME: PCWSTR = w!("TextVN.TsfKeyReplay");
const WM_REPLAY: u32 = WM_APP + 0x54;
/// E258 (#522): thông báo từ luồng MTA UIA báo đã đọc xong vùng bôi đen để luồng giao diện xử lý.
pub(crate) const WM_TRANSCODE_UIA: u32 = WM_APP + 0x55;
/// Số lượt đi vòng trước khi post phím cho app.
const HOPS: usize = 3;
/// E175: timer chờ Chromium Browser->Renderer Mojo IPC + ProseMirror `scheduleComposeEnd(view, 20)`
/// lắng xuống trước khi phát Enter thường (với Shift/Ctrl+Enter giữ `HOPS = 3` để không rơi modifier).
const TIMER_CHROMIUM_ENTER: usize = 0x5453;
const CHROMIUM_ENTER_DELAY_MS: u32 = 60; // hygiene-session: os (Win32 SetTimer vuot cua so Chromium IPC Browser->Renderer + ProseMirror scheduleComposeEnd)
/// R2-132: timer chờ người dùng nhả Ctrl/Alt/Shift/Win trước khi post Backspace
/// sửa câu (Scintilla: Ctrl+Backspace = xoá cả từ, Alt+Backspace = Undo — đo
/// thật: Alt+1/Ctrl+Space trên Notepad++ xoá thừa một từ). `WM_TIMER` chỉ tới
/// khi hàng đợi trống ⇒ phím nhả (input) đã được app xử lý trước.
const TIMER_MODIFIERS: usize = 0x5452;
const MODIFIER_POLL_MS: u32 = 25;
/// Tối đa ~2 s chờ nhả phím bổ trợ; quá thì bỏ việc (không sửa — fail-safe).
const MODIFIER_POLL_MAX: u32 = 80;
/// E232: phím gõ sát sau Enter trong Chromium phải chờ ứng dụng gửi tin xong. Mở từ mới đúng lúc ô chat bỏ rồi trả con
/// trỏ thì Chromium kẹt ở trạng thái đang soạn: chữ lặp ("di di học") và Enter không bao giờ gửi được nữa (đo trên CI).
const TIMER_HOLD: usize = 0x5454;
const HOLD_POLL_MS: u32 = 10; // hygiene-session: os (nhip Chromium bo roi tra con tro)
/// Phím tới trong khoảng này sau Enter thì giữ lại. Tính theo lúc xử lý, nên gồm cả khi ứng dụng bận rồi xử lý dồn.
const HOLD_START_MS: u128 = 40; // hygiene-session: os (nhip Chromium bo roi tra con tro)
/// Giữ tới mốc này tính từ Enter; ô chat vẫn chưa nhận lại con trỏ thì chờ thêm, tối đa `HOLD_MAX_MS`.
const HOLD_MS: u128 = 80; // hygiene-session: os (nhip Chromium bo roi tra con tro)
const HOLD_MAX_MS: u128 = 300; // hygiene-session: os (nhip Chromium bo roi tra con tro)

/// Việc chờ giao sau `HOPS` lượt: trả phím gốc (CUAS) hoặc sửa đuôi câu
/// (R2-132 — `cuas.rs`, xác minh document feed lúc giao).
enum Pending {
    /// Phím đã preflight ở `OnTestKeyDown`/`OnKeyDown` (CUAS, Qt) — chỉ post/giao về `target`.
    /// `keys`: nếu có (E254 — phím xếp hàng hoãn thêm lượt như `Shift+Enter` ở Qt), giữ trạng thái Shift/Ctrl lúc gõ.
    Key {
        target: isize,
        vk: usize,
        lparam: isize,
        keys: Option<Box<[u8; 256]>>,
    },
    TailFix {
        id: u64,
        job: crate::cuas::Job,
    },
    /// E219: phím gõ ngay sau Enter — bộ gõ xử lý sau khi app đã nhận Enter.
    Typed {
        shared: Rc<crate::edit_session::TsfShared>,
        ctx: ITfContext,
        key: DeferredReplay,
        /// Bàn phím lúc gõ: khi tới lượt, Shift có thể đã nhả.
        keys: Box<[u8; 256]>,
        /// E260: phím này không qua bộ gõ, trình duyệt đã tự chèn chữ thô. Chỉ giao lại sau khi đã gỡ đúng chữ đó.
        raw: Option<char>,
    },
}

/// Phím đã được CUAS / Chromium giữ ở `OnTestKeyDown` hoặc `OnKeyDown`. Capture target/lParam
/// ngay trong callback để không gửi phím tới control mới nếu commit làm app đổi focus.
#[derive(Clone, Copy)]
pub struct DeferredReplay {
    target: isize,
    vk: u32,
    lparam: isize,
    delayed: bool,
    late: bool,
}

impl DeferredReplay {
    pub fn matches_vk(self, vk: u32) -> bool {
        self.vk == vk
    }

    pub fn with_delayed(mut self, delayed: bool) -> Self {
        self.delayed = delayed;
        self
    }

    pub fn is_delayed(self) -> bool {
        self.delayed
    }

    /// E234: Enter Firefox xử lý khi người dùng đã nhả phím.
    pub fn late(mut self) -> Self {
        self.late = true;
        self
    }

    pub fn is_late(self) -> bool {
        self.late
    }
}

/// E234: đánh dấu phím bộ gõ đã xử lý rồi trả lại cho Firefox (bit 25–28 của `lParam` là bit dự trữ, bàn phím thật luôn
/// để 0). Firefox đưa cả phím posted qua bộ gõ lần nữa, khác Chromium; không có dấu này thì phím bị xử lý hai lần.
pub(crate) const OWN_KEY: isize = 1 << 25;

#[must_use]
pub fn is_own_key(lparam: isize) -> bool {
    lparam & OWN_KEY != 0
}

pub(crate) fn is_firefox(hwnd: HWND) -> bool {
    !hwnd.is_invalid() && crate::compose::is_firefox_window_class(&crate::cuas::class_name(hwnd))
}

/// E241: ô đang gõ thuộc một ứng dụng Qt.
pub(crate) fn is_qt(hwnd: HWND) -> bool {
    !hwnd.is_invalid() && crate::compose::is_qt_window_class(&crate::cuas::class_name(hwnd))
}

/// E234: trả ngay một phím đã xử lý xong. Thông điệp posted đi trước mọi phím người dùng gõ sau đó. Không gửi kèm lần
/// nhả: lần nhả thật còn trong hàng đợi, và lần nhả đứng trước ký tự xuống dòng chính là thứ làm Firefox xuống hai dòng.
pub fn post_own_key(event: DeferredReplay) -> bool {
    // SAFETY: cửa sổ đang focus của chính luồng này, lấy ở `prepare`.
    unsafe {
        PostMessageW(
            Some(HWND(event.target as *mut _)),
            WM_KEYDOWN,
            WPARAM(event.vk as usize),
            LPARAM(event.lparam | OWN_KEY),
        )
    }
    .is_ok()
}

/// E175: dựng `lParam` cho `WM_KEYDOWN` bảo đảm bit 30 (previous key state) = 0 khi replay.
#[must_use]
pub(crate) fn keydown_lparam_no_repeat(lparam: isize) -> isize {
    ((lparam as u32) & !(1u32 << 30)) as i32 as isize
}

/// E175: dựng `lParam` chuẩn cho `WM_KEYUP` (repeat = 1, giữ scan code + extended bit, bit 30 + 31 = 1).
#[must_use]
pub(crate) fn keyup_lparam(lparam: isize) -> isize {
    (((lparam as u32) & 0x01FF_0000) | 1 | (1u32 << 30) | (1u32 << 31)) as i32 as isize
}

thread_local! {
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static QUEUE: RefCell<VecDeque<Pending>> = const { RefCell::new(VecDeque::new()) };
    /// E254: bơm `QUEUE` tuần tự từng mục một (`WM_REPLAY` kế tiếp chỉ được hẹn sau khi mục trước đã giao),
    /// bảo đảm phím có Shift giao đồng bộ không bao giờ vượt trước phím thường `PostMessageW` đứng trước nó.
    static QUEUE_ARMED: Cell<bool> = const { Cell::new(false) };
    /// Việc sửa câu đang chờ nhả phím bổ trợ + số lần đã thử.
    static WAITING: RefCell<Option<(u64, crate::cuas::Job, u32)>> = const { RefCell::new(None) };
    /// E257: số thứ tự cho từng việc `TailFix` để huỷ chính xác khi đóng composition lỗi.
    static TAIL_FIX_SEQ: Cell<u64> = const { Cell::new(0) };
    /// E257: thế hệ cho nhánh `DirectReplace` — tăng mỗi khi có phím người dùng hoặc đổi focus xen giữa.
    static DIRECT_EPOCH: Cell<u64> = const { Cell::new(0) };
    /// E175: Enter thường đang chờ timer 60 ms trên Chromium/Electron.
    static DELAYED_ENTER: RefCell<Option<DeferredReplay>> = const { RefCell::new(None) };
    /// E232: lúc Chromium nhận Enter gần nhất, và các phím đang giữ sau Enter đó.
    static LAST_ENTER: Cell<Option<Instant>> = const { Cell::new(None) };
    static HELD: RefCell<VecDeque<Pending>> = const { RefCell::new(VecDeque::new()) };
    /// E241: phím đã nhận ở pha test để giữ sau Enter; pha sau phải giữ nó dù mốc giờ vừa trôi qua.
    static CLAIMED: Cell<Option<u32>> = const { Cell::new(None) };
    /// E260: phím vừa bấm mà bộ gõ chưa được hỏi tới (`OnTestKeyDown`/`OnKeyDown` xoá nó).
    static UNSEEN: RefCell<Option<Pending>> = const { RefCell::new(None) };
}

/// E258: trả HWND cửa sổ message-only của luồng hiện tại (tạo nếu chưa có) để luồng nền UIA báo kết quả.
pub fn message_window_hwnd() -> Option<isize> {
    window().map(|h| h.0 as isize)
}

/// E257 + E258: thế hệ chung cho mọi việc ghi trực tiếp (`DirectReplace` & `DirectSelection`).
#[must_use]
pub fn direct_epoch() -> u64 {
    DIRECT_EPOCH.with(Cell::get)
}

/// E258 (#522): kiểm tra có tác vụ `DirectSelection` đang nằm trong hàng đợi hoặc đang chờ nhả
/// phím bổ trợ không — giúp `OnPreservedKey` bỏ qua phím lặp khi giữ `Ctrl+Shift+F9`.
#[must_use]
pub fn has_pending_direct_selection() -> bool {
    let in_queue = QUEUE.with(|q| {
        q.try_borrow().is_ok_and(|d| {
            d.iter().any(|p| {
                matches!(
                    p,
                    Pending::TailFix {
                        job: crate::cuas::Job::DirectSelection(_),
                        ..
                    }
                )
            })
        })
    });
    if in_queue {
        return true;
    }
    WAITING.with(|w| {
        w.try_borrow().is_ok_and(|slot| {
            matches!(
                slot.as_ref(),
                Some((_, crate::cuas::Job::DirectSelection(_), _))
            )
        })
    })
}

/// E257 + E258: huỷ mọi việc ghi trực tiếp (`DirectReplace` & `DirectSelection`) đang chờ khi có
/// phím thật, bấm chuột, hoặc đổi focus xen giữa.
pub fn invalidate_direct_replace() {
    DIRECT_EPOCH.with(|c| c.set(c.get().wrapping_add(1)));
    let _ = QUEUE.with(|q| {
        q.try_borrow_mut().map(|mut d| {
            d.retain(|p| {
                !matches!(
                    p,
                    Pending::TailFix {
                        job: crate::cuas::Job::Direct(_) | crate::cuas::Job::DirectSelection(_),
                        ..
                    }
                )
            });
        })
    });
    let cleared_waiting = WAITING.with(|w| {
        w.try_borrow_mut().ok().is_some_and(|mut slot| {
            if matches!(
                slot.as_ref(),
                Some((
                    _,
                    crate::cuas::Job::Direct(_) | crate::cuas::Job::DirectSelection(_),
                    _
                ))
            ) {
                slot.take();
                true
            } else {
                false
            }
        })
    });
    if cleared_waiting {
        let wnd = WINDOW.with(Cell::get);
        if wnd != 0 {
            // SAFETY: timer trên cửa sổ message-only của chính thread này.
            let _ = unsafe { KillTimer(Some(HWND(wnd as *mut _)), TIMER_MODIFIERS) };
        }
    }
}

/// Phím bổ trợ đang giữ theo trạng thái hàng đợi của thread (GetKeyState).
fn modifiers_down() -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .iter()
        .any(|vk| {
            // SAFETY: GetKeyState chỉ đọc trạng thái phím của thread hiện tại.
            (unsafe { GetKeyState(i32::from(vk.0)) } as u16 & 0x8000) != 0
        })
}

/// Giao việc sửa câu khi không còn phím bổ trợ; còn giữ thì hẹn timer.
pub(crate) fn run_or_wait(hwnd: HWND, id: u64, mut job: crate::cuas::Job, tries: u32) {
    if !modifiers_down() {
        crate::cuas::run(&mut job);
        return;
    }
    if tries >= MODIFIER_POLL_MAX {
        crate::cuas::give_up(&job, "modifiers held");
        return;
    }
    WAITING.with(|w| {
        if let Ok(mut slot) = w.try_borrow_mut() {
            *slot = Some((id, job, tries + 1));
        }
    });
    // SAFETY: timer trên cửa sổ message-only của chính thread này.
    unsafe { SetTimer(Some(hwnd), TIMER_MODIFIERS, MODIFIER_POLL_MS, None) };
}

/// Dành trước đích replay trước khi `OnTestKeyDown` trả TRUE. Nếu không tạo được
/// message window hoặc không có focus thì caller phải để phím đi thẳng; sau TRUE
/// CUAS đã thay nó bằng VK_PROCESSKEY và không thể "fail open" nữa.
pub fn prepare(vk: u32, lparam: LPARAM) -> Option<DeferredReplay> {
    // SAFETY: gọi trên thread UI của app (callback key sink).
    let target = unsafe { GetFocus() };
    if target.is_invalid() {
        return None;
    }
    window()?;
    Some(DeferredReplay {
        target: target.0 as isize,
        vk,
        lparam: lparam.0,
        delayed: false,
        late: false,
    })
}

/// E175: gửi cặp `WM_KEYDOWN` + `WM_KEYUP` cho Enter thường đã hoãn trên Chromium.
/// E219: phím `vk` gõ khi Enter còn đang chờ có phải xếp sau Enter không. Không xếp: phím bổ trợ, phím trơ, phím do phần
/// mềm bơm (`VK_PACKET`, chữ không nằm trong `vk`), phím kèm Alt (bit 29 — app nhận `WM_SYSKEYDOWN`), và Enter tự lặp.
#[must_use]
pub fn queues_behind_enter(vk: u32, lparam: isize) -> bool {
    use crate::compose::{is_modifier_vk, vk as vkc};
    const ALT_DOWN: isize = 1 << 29;
    const REPEAT: isize = 1 << 30;
    !(is_modifier_vk(vk)
        || textvn_session::assist::is_inert_key(vk)
        || matches!(vk, vkc::PACKET | vkc::PROCESSKEY)
        || lparam & ALT_DOWN != 0
        || (vk == vkc::RETURN && lparam & REPEAT != 0))
}

pub fn has_delayed_enter() -> bool {
    DELAYED_ENTER.with(|c| c.try_borrow().is_ok_and(|s| s.is_some()))
}

/// E232: Chromium vừa nhận một Enter (phím thật hoặc Enter đã hoãn).
pub fn note_enter() {
    key_seen(); // E265: Enter mới ⇒ xoá phím unseen cũ (nếu có) khỏi chu kỳ trước.
    LAST_ENTER.with(|c| c.set(Some(Instant::now())));
}

fn since_enter() -> Option<u128> {
    LAST_ENTER
        .with(|c| c.get())
        .map(|t| t.elapsed().as_millis())
}

pub fn is_holding() -> bool {
    HELD.with(|h| h.try_borrow().is_ok_and(|h| !h.is_empty()))
}

/// E265 (#538): thuần, kiểm tra có cần theo dõi phím thô bị TSF bỏ qua (`OnKeyTraceDown` không có `OnKeyDown`).
/// Phải theo dõi cả khi `HELD` còn rỗng nếu ô chat đã rời focus/IMC trong cửa sổ `HOLD_MAX_MS` sau Enter.
#[must_use]
fn tracks_unseen(holding: bool, in_field: bool, since_enter_ms: Option<u128>) -> bool {
    holding || (!in_field && since_enter_ms.is_some_and(|ms| ms < HOLD_MAX_MS))
}

/// E265 (#538): gọi ở `KeyTraceSink::OnKeyTraceDown` trước khi dịch phím.
#[must_use]
pub fn should_track_unseen(shared: &crate::edit_session::TsfShared) -> bool {
    tracks_unseen(is_holding(), in_enter_field(shared), since_enter())
}

/// Phím `vk` có phải xếp hàng sau Enter không: Enter còn đang chờ (E219), đã có phím đang giữ, Enter vừa tới app, hoặc ô
/// chat đang tạm bỏ con trỏ sau khi gửi (phím gõ lúc này vốn mất hẳn, với bàn phím nào cũng vậy).
#[must_use]
pub fn must_queue(
    shared: &crate::edit_session::TsfShared,
    ctx: Option<&ITfContext>,
    vk: u32,
    lparam: isize,
) -> bool {
    let recent = since_enter().filter(|ms| *ms < HOLD_MAX_MS);
    if !(has_delayed_enter() || is_holding() || recent.is_some())
        || !queues_behind_enter(vk, lparam)
    {
        return false;
    }
    if has_delayed_enter() || is_holding() {
        return true;
    }
    let place = match ctx {
        _ if in_enter_field(shared) => Place::EnterField,
        Some(ctx) if !crate::key_event::context_blocks_typing(Some(ctx)) => Place::OtherField,
        _ => Place::Nowhere,
    };
    recent.is_some_and(|ms| starts_hold(ms, place))
}

/// E260: Windows báo phím `vk` được bấm, trước khi hỏi bộ gõ. Lúc ô chat đang bỏ con trỏ, Windows không hỏi bộ gõ mà
/// đưa phím thẳng cho trình duyệt; trình duyệt chậm thì chữ thô đó vào ô TRƯỚC các phím đang giữ ("di Dhocj").
pub fn key_pressed(
    shared: &Rc<crate::edit_session::TsfShared>,
    vk: u32,
    lparam: LPARAM,
    ch: Option<char>,
) {
    settle_unseen();
    let Some(ch) = ch.filter(|c| !c.is_control()) else {
        return;
    };
    if !should_track_unseen(shared) || !queues_behind_enter(vk, lparam.0) {
        return;
    }
    let Some(ctx) = shared.enter_ctx.try_borrow().ok().and_then(|c| c.clone()) else {
        return;
    };
    let Some(key) = prepare(vk, lparam) else {
        return;
    };
    let mut keys = Box::new([0u8; 256]);
    // SAFETY: đọc trạng thái bàn phím của luồng vào buffer cục bộ đủ 256 byte.
    if unsafe { GetKeyboardState(&mut keys) }.is_err() {
        return;
    }
    UNSEEN.with(|u| {
        if let Ok(mut u) = u.try_borrow_mut() {
            *u = Some(Pending::Typed {
                shared: shared.clone(),
                ctx,
                key,
                keys,
                raw: Some(ch),
            });
        }
    });
    // E265 (#538): nếu đây là phím thô đầu tiên khi HELD còn rỗng (ô chat bỏ focus/IMC trước phím 1),
    // hẹn TIMER_HOLD để `poll_held()` gom `UNSEEN` rồi gỡ chữ thô khi con trỏ quay lại ô.
    if !is_holding() {
        if let Some(wnd) = window() {
            // SAFETY: timer trên cửa sổ message-only của chính luồng này.
            let _ = unsafe { SetTimer(Some(wnd), TIMER_HOLD, HOLD_POLL_MS, None) };
        }
    }
}

/// E260: bộ gõ được hỏi về phím này ⇒ nó đi đường thường.
pub fn key_seen() {
    let old = UNSEEN.with(|u| u.try_borrow_mut().ok().and_then(|mut u| u.take()));
    drop(old);
}

/// E260/E265: phím trước đã xong mà bộ gõ không được hỏi ⇒ xếp nó vào đúng chỗ trong hàng đang giữ.
pub fn settle_unseen() {
    let unseen = UNSEEN.with(|u| u.try_borrow_mut().ok().and_then(|mut u| u.take()));
    let keep = is_holding() || since_enter().is_some_and(|ms| ms < HOLD_MAX_MS);
    if let Some(key) = unseen.filter(|_| keep) {
        HELD.with(|h| {
            if let Ok(mut h) = h.try_borrow_mut() {
                h.push_back(key);
            }
        });
    }
}

/// E260: chữ thô các phím đang giữ đã để lại trong ô.
fn raw_text() -> String {
    HELD.with(|h| {
        h.try_borrow().map_or_else(
            |_| String::new(),
            |h| {
                h.iter()
                    .filter_map(|p| match p {
                        Pending::Typed { raw, .. } => *raw,
                        _ => None,
                    })
                    .collect()
            },
        )
    })
}

/// E260: gỡ chữ thô khỏi ô rồi cho các phím đó đi qua bộ gõ như thường. `false` = chưa thấy đúng chữ đó trong ô.
fn take_back_raw(raw: &str) -> bool {
    let shared = HELD.with(|h| {
        h.try_borrow().ok().and_then(|h| match h.front() {
            Some(Pending::Typed { shared, .. }) => Some(shared.clone()),
            _ => None,
        })
    });
    let Some(shared) = shared.filter(|s| in_enter_field(s)) else {
        return false;
    };
    let Some(ctx) = shared.enter_ctx.try_borrow().ok().and_then(|c| c.clone()) else {
        return false;
    };
    if !crate::edit_session::take_back_raw_text(&shared, &ctx, raw) {
        return false;
    }
    HELD.with(|h| {
        if let Ok(mut h) = h.try_borrow_mut() {
            for p in h.iter_mut() {
                if let Pending::Typed { raw, .. } = p {
                    *raw = None;
                }
            }
        }
    });
    true
}

/// Pha test của [`queue_key_behind_enter`]. CUAS đã nuốt phím khi pha test nhận nó, nên phải nhớ để pha sau không trả lại.
pub fn claim_for_queue(
    shared: &crate::edit_session::TsfShared,
    ctx: Option<&ITfContext>,
    vk: u32,
    lparam: isize,
) -> bool {
    let claim = must_queue(shared, ctx, vk, lparam);
    CLAIMED.with(|c| c.set(claim.then_some(vk)));
    claim
}

/// Con trỏ đang ở đâu khi phím tới ngay sau Enter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    EnterField,
    /// Ứng dụng đã chuyển sang ô nhập khác: phím thuộc ô đó, xử lý ngay.
    OtherField,
    Nowhere,
}

#[must_use]
fn starts_hold(since_enter_ms: u128, place: Place) -> bool {
    match place {
        Place::EnterField => since_enter_ms < HOLD_START_MS,
        Place::OtherField => false,
        Place::Nowhere => since_enter_ms < HOLD_MAX_MS,
    }
}

/// Đã thôi giữ được chưa: đủ `HOLD_MS` và con trỏ đã ở ô vừa bấm Enter, hoặc chờ hết mức.
#[must_use]
fn hold_over(since_enter_ms: u128, in_field: bool) -> bool {
    since_enter_ms >= HOLD_MAX_MS || (in_field && since_enter_ms >= HOLD_MS)
}

fn is_focused(shared: &crate::edit_session::TsfShared, ctx: &ITfContext) -> bool {
    // Chưa nhận sự kiện đổi ô nào (bộ gõ vừa bật giữa chừng) ⇒ coi như đang ở đó.
    shared.focus_doc.get().is_none_or(|doc| {
        // SAFETY: chỉ so địa chỉ document manager.
        unsafe { ctx.GetDocumentMgr() }.is_ok_and(|d| d.as_raw() as usize == doc)
    })
}

/// Con trỏ có đang ở ô vừa bấm Enter không.
fn in_enter_field(shared: &crate::edit_session::TsfShared) -> bool {
    shared
        .focus_doc
        .get()
        .is_none_or(|doc| doc != 0 && doc == shared.enter_doc.get())
}

/// Ô nhận phím đang giao: ô vừa bấm Enter nếu con trỏ đã về đó (phím gõ lúc ô bỏ con trỏ mang ô "không có gì"), không
/// thì ô của chính phím đó nếu con trỏ còn ở đó.
fn target_context(shared: &crate::edit_session::TsfShared, ctx: &ITfContext) -> Option<ITfContext> {
    let enter = shared.enter_ctx.try_borrow().ok().and_then(|c| c.clone());
    enter
        .filter(|_| in_enter_field(shared))
        .or_else(|| is_focused(shared, ctx).then(|| ctx.clone()))
}

/// E219/E232: gõ tiếp sát sau Enter. Xả Enter rồi xử lý phím này SAU khi app nhận Enter và ô chat đã ổn định. Xử lý ngay
/// tại chỗ thì từ mới mở ra trước khi app thấy Enter: Enter rơi vào giữa từ mới, hai tin dính làm một. Không post thẳng
/// phím cho app: Chromium không đưa phím posted qua bộ gõ, chữ sẽ vào thô (đo trên CI).
/// `true` = đã xếp hàng, caller phải nuốt phím.
pub fn queue_key_behind_enter(
    shared: &Rc<crate::edit_session::TsfShared>,
    ctx: Option<&ITfContext>,
    vk: u32,
    lparam: LPARAM,
) -> bool {
    let claimed = CLAIMED.with(Cell::take) == Some(vk);
    if !claimed && !must_queue(shared, ctx, vk, lparam.0) {
        return false;
    }
    let (Some(ctx), Some(key), Some(wnd)) = (ctx, prepare(vk, lparam), window()) else {
        return false;
    };
    let mut keys = Box::new([0u8; 256]);
    // SAFETY: đọc trạng thái bàn phím của luồng vào buffer cục bộ đủ 256 byte.
    let _ = unsafe { GetKeyboardState(&mut keys) };
    let shortcut = [VK_CONTROL, VK_LWIN, VK_RWIN]
        .iter()
        .any(|m| keys[usize::from(m.0)] & 0x80 != 0);
    let queued = HELD.with(|q| {
        q.try_borrow_mut()
            .map(|mut q| {
                q.push_back(Pending::Typed {
                    shared: shared.clone(),
                    ctx: ctx.clone(),
                    key,
                    keys,
                    raw: None,
                })
            })
            .is_ok()
    });
    if !queued {
        return false;
    }
    send_delayed_enter();
    // Phím tắt (Ctrl+…) không giữ được: khi tới lượt Ctrl đã nhả. Trả hết hàng đợi ngay, đúng thứ tự.
    // SAFETY: timer trên cửa sổ message-only của chính luồng này.
    if shortcut || unsafe { SetTimer(Some(wnd), TIMER_HOLD, HOLD_POLL_MS, None) } == 0 {
        release_held();
    }
    true
}

/// Nhịp kiểm tra của phím đang giữ.
fn poll_held() {
    // E265 (#538): WM_TIMER chỉ tới khi hàng đợi phím trống ⇒ phím còn ở UNSEEN đã bị TSF bỏ qua.
    // Gom vào HELD trước để xử lý đúng cả khi phím đầu tiên tới lúc HELD còn rỗng.
    settle_unseen();
    let empty = HELD.with(|h| h.try_borrow().is_ok_and(|h| h.is_empty()));
    if empty {
        if let Some(wnd) = window() {
            // SAFETY: timer trên cửa sổ message-only của chính luồng này.
            let _ = unsafe { KillTimer(Some(wnd), TIMER_HOLD) };
        }
        return;
    }
    let ready = HELD.with(|h| {
        h.try_borrow().map_or(true, |h| match h.front() {
            Some(Pending::Typed { shared, .. }) => {
                hold_over(since_enter().unwrap_or(u128::MAX), in_enter_field(shared))
            }
            _ => true,
        })
    });
    if !ready {
        return;
    }
    let raw = raw_text();
    // E260: trình duyệt báo chữ trong ô trễ hơn con trỏ ⇒ thử lại ở nhịp sau, tới hết hạn giữ.
    if !raw.is_empty() && !take_back_raw(&raw) && since_enter().is_some_and(|ms| ms < HOLD_MAX_MS) {
        return;
    }
    release_until_enter();
}

/// E241: số phím được giao trong lượt này. Ứng dụng Qt nhận chữ trước Enter đang nằm trong hàng đợi của nó, nên phím sau
/// mỗi Enter phải chờ lượt sau; ứng dụng khác nhận hết một lượt như cũ.
#[must_use]
fn batch_len(keys: impl Iterator<Item = u32>, qt: bool) -> usize {
    let mut n = 0;
    for vk in keys {
        n += 1;
        if qt && vk == crate::compose::vk::RETURN {
            break;
        }
    }
    n
}

/// Hết hạn giữ: giao tới Enter kế tiếp (Qt) hoặc giao hết.
fn release_until_enter() {
    let rest = HELD.with(|h| {
        let Ok(mut h) = h.try_borrow_mut() else {
            return VecDeque::new();
        };
        let qt = matches!(h.front(), Some(Pending::Typed { key, .. }) if is_qt(HWND(key.target as *mut _)));
        let n = batch_len(
            h.iter().map(|p| match p {
                Pending::Typed { key, .. } => key.vk,
                _ => 0,
            }),
            qt,
        );
        h.split_off(n)
    });
    release_held();
    if rest.is_empty() {
        return;
    }
    let kept = HELD.with(|h| h.try_borrow_mut().map(|mut h| *h = rest).is_ok());
    note_enter();
    // SAFETY: timer trên cửa sổ message-only của chính luồng này.
    let armed = kept
        && window()
            .is_some_and(|wnd| unsafe { SetTimer(Some(wnd), TIMER_HOLD, HOLD_POLL_MS, None) } != 0);
    if !armed {
        release_held();
    }
}

/// E254: bơm tiếp phần tử đầu `QUEUE` nếu chưa có `WM_REPLAY` nào đang bay.
fn pump_queue(wnd: HWND) -> bool {
    if QUEUE_ARMED.get() {
        return true;
    }
    let empty = QUEUE.with(|q| q.try_borrow().is_ok_and(|q| q.is_empty()));
    if empty {
        return true;
    }
    QUEUE_ARMED.set(true);
    // SAFETY: cửa sổ message-only của chính thread này.
    if unsafe { PostMessageW(Some(wnd), WM_REPLAY, WPARAM(HOPS), LPARAM(0)) }.is_err() {
        QUEUE_ARMED.set(false);
        return false;
    }
    true
}

/// Đưa phím đang giữ vào hàng đợi giao tuần tự từng mục một. Thông điệp posted luôn đi trước input phần cứng ⇒ thứ tự gõ giữ nguyên.
fn release_held() {
    let Some(wnd) = window() else {
        return;
    };
    // SAFETY: timer và cửa sổ của chính luồng này.
    let _ = unsafe { KillTimer(Some(wnd), TIMER_HOLD) };
    let held = HELD.with(|h| h.try_borrow_mut().map(|mut h| std::mem::take(&mut *h)));
    let mut items = held.unwrap_or_default();
    // E260: không gỡ được chữ thô ⇒ chữ đó đã ở trong ô (hoặc trang đã dùng phím); gõ lại là lặp chữ.
    items.retain(|p| !matches!(p, Pending::Typed { raw: Some(_), .. }));
    if items.is_empty() {
        return;
    }
    let pushed = QUEUE.with(|q| {
        q.try_borrow_mut()
            .map(|mut q| {
                for item in items {
                    q.push_back(item);
                }
            })
            .is_ok()
    });
    if pushed && !pump_queue(wnd) {
        // Không gửi được cho chính mình: giao ngay còn hơn mất phím.
        while let Some(p) = QUEUE.with(|q| q.try_borrow_mut().ok().and_then(|mut d| d.pop_front()))
        {
            deliver(&p);
        }
    }
}

fn deliver_enter_pair(event: DeferredReplay) {
    let target = HWND(event.target as *mut _);
    // SAFETY: target đã capture từ GetFocus trên cùng UI thread; IsWindow chặn handle đã huỷ.
    if unsafe { !IsWindow(Some(target)).as_bool() } {
        return;
    }
    note_enter();
    // SAFETY: chỉ post trong chính UI thread tới control đang focus.
    unsafe {
        let _ = PostMessageW(
            Some(target),
            WM_KEYDOWN,
            WPARAM(event.vk as usize),
            LPARAM(keydown_lparam_no_repeat(event.lparam)),
        );
        let _ = PostMessageW(
            Some(target),
            WM_KEYUP,
            WPARAM(event.vk as usize),
            LPARAM(keyup_lparam(event.lparam)),
        );
    }
}

/// E175: xả ngay Enter thường đang chờ (nếu có) và phím giữ sau nó, trước khi xử lý phím mới — giữ đúng thứ tự FIFO.
pub fn flush_delayed_enter() -> bool {
    let sent = send_delayed_enter();
    if is_holding() {
        release_held();
    }
    sent
}

fn send_delayed_enter() -> bool {
    let pending = DELAYED_ENTER.with(|cell| cell.try_borrow_mut().ok().and_then(|mut s| s.take()));
    let Some(event) = pending else {
        return false;
    };
    let wnd = WINDOW.with(|w| w.get());
    if wnd != 0 {
        // SAFETY: cửa sổ message-only của chính thread này.
        let _ = unsafe { KillTimer(Some(HWND(wnd as *mut _)), TIMER_CHROMIUM_ENTER) };
    }
    deliver_enter_pair(event);
    true
}

/// E175: hẹn Enter thường trên Chromium/Electron sau 60 ms (`TIMER_CHROMIUM_ENTER`).
pub fn schedule_delayed_enter(event: DeferredReplay) -> bool {
    let target = HWND(event.target as *mut _);
    if unsafe { !IsWindow(Some(target)).as_bool() } {
        return false;
    }
    // Bấm Enter liên tiếp nhanh: xả Enter cũ trước khi hẹn Enter mới.
    let _ = flush_delayed_enter();
    let Some(wnd) = window() else {
        deliver_enter_pair(event);
        return true;
    };
    let stored = DELAYED_ENTER.with(|c| {
        if let Ok(mut slot) = c.try_borrow_mut() {
            *slot = Some(event);
            true
        } else {
            false
        }
    });
    if !stored {
        deliver_enter_pair(event);
        return true;
    }
    // SAFETY: timer trên cửa sổ message-only của chính thread này.
    if unsafe {
        SetTimer(
            Some(wnd),
            TIMER_CHROMIUM_ENTER,
            CHROMIUM_ENTER_DELAY_MS,
            None,
        )
    } == 0
    {
        let fallback = DELAYED_ENTER.with(|c| c.try_borrow_mut().ok().and_then(|mut s| s.take()));
        if let Some(ev) = fallback {
            deliver_enter_pair(ev);
        }
    }
    true
}

/// Hẹn trả phím đã preflight. Khi message-only window bất ngờ không nhận post,
/// thử post trực tiếp tới đúng HWND đã capture. Kết quả `false` chỉ còn khi đích
/// đã đóng; caller vẫn trả TRUE vì CUAS đã nuốt phím gốc.
pub fn schedule(event: DeferredReplay) -> bool {
    let target = HWND(event.target as *mut _);
    // SAFETY: HWND đã capture từ GetFocus trên cùng UI thread. IsWindow bảo vệ
    // trường hợp control đã bị phá hủy re-entrant giữa hai callback.
    if unsafe { !IsWindow(Some(target)).as_bool() } {
        return false;
    }
    let Some(wnd) = window() else {
        return unsafe {
            PostMessageW(
                Some(target),
                WM_KEYDOWN,
                WPARAM(event.vk as usize),
                LPARAM(event.lparam),
            )
            .is_ok()
        };
    };
    QUEUE.with(|q| {
        q.borrow_mut().push_back(Pending::Key {
            target: event.target,
            vk: event.vk as usize,
            lparam: event.lparam,
            keys: None,
        })
    });
    if !pump_queue(wnd) {
        QUEUE.with(|q| q.borrow_mut().pop_back());
        return unsafe {
            PostMessageW(
                Some(target),
                WM_KEYDOWN,
                WPARAM(event.vk as usize),
                LPARAM(event.lparam),
            )
            .is_ok()
        };
    }
    true
}

/// R2-132 / E257: hẹn sửa đuôi câu — đi vòng `HOPS` lượt để app đã nhận xong kết quả composition
/// (hoặc các `VK_BACK` của pha 1 ở nhánh `DirectReplace`) trước khi chạy; trả `Some(id)` để caller
/// huỷ chính xác nếu bước đóng composition ngay sau đó thất bại.
pub fn schedule_tail_fix_id(job: crate::cuas::Job) -> Option<u64> {
    let wnd = window()?;
    let id = TAIL_FIX_SEQ.with(|c| {
        let next = c.get().wrapping_add(1).max(1);
        c.set(next);
        next
    });
    let pushed = QUEUE.with(|q| {
        q.try_borrow_mut()
            .map(|mut d| d.push_back(Pending::TailFix { id, job }))
            .is_ok()
    });
    if !pushed {
        return None;
    }
    if !pump_queue(wnd) {
        let _ = cancel_tail_fix(id);
        return None;
    }
    Some(id)
}

/// R2-132: hẹn sửa đuôi câu ở app CUAS (gói bool tương thích cho caller không cần huỷ theo id).
pub fn schedule_tail_fix(job: crate::cuas::Job) -> bool {
    schedule_tail_fix_id(job).is_some()
}

/// E257: huỷ một việc `TailFix` đã hẹn (dùng khi `clear_and_end_composition` thất bại để không xoá nhầm
/// ký tự của người dùng).
pub fn cancel_tail_fix(id: u64) -> bool {
    let mut removed = false;
    let _ = QUEUE.with(|q| {
        q.try_borrow_mut().map(|mut d| {
            let before = d.len();
            d.retain(|p| !matches!(p, Pending::TailFix { id: qid, .. } if *qid == id));
            if d.len() != before {
                removed = true;
            }
        })
    });
    let removed_waiting = WAITING.with(|w| {
        w.try_borrow_mut().ok().is_some_and(|mut slot| {
            if matches!(slot.as_ref(), Some((wid, _, _)) if *wid == id) {
                slot.take();
                true
            } else {
                false
            }
        })
    });
    if removed_waiting {
        removed = true;
        let wnd = WINDOW.with(Cell::get);
        if wnd != 0 {
            // SAFETY: timer trên cửa sổ message-only của chính thread này.
            let _ = unsafe { KillTimer(Some(HWND(wnd as *mut _)), TIMER_MODIFIERS) };
        }
    }
    removed
}

/// Huỷ cửa sổ của thread (TIP Deactivate). Phím còn chờ được trả luôn cho app;
/// việc sửa câu còn chờ bị bỏ (TIP sắp đi — không post Backspace mù).
pub fn shutdown() {
    key_seen();
    let _ = flush_delayed_enter();
    WAITING.with(|w| w.borrow_mut().take());
    QUEUE_ARMED.set(false);
    while let Some(p) = QUEUE.with(|q| q.borrow_mut().pop_front()) {
        if let Pending::Key { .. } = p {
            deliver(&p);
        }
    }
    let wnd = WINDOW.with(|w| w.replace(0));
    if wnd != 0 {
        // SAFETY: cửa sổ do thread này tạo.
        let _ = unsafe { DestroyWindow(HWND(wnd as *mut _)) };
    }
    crate::selection_check::clear_uia_transcode_payload();
}

/// E254: đẩy một phím về đầu `QUEUE` để đi thêm `HOPS` lượt trước mọi phím đến sau nó
/// (ví dụ `Shift+Enter` ở Qt cần chờ Qt nhận xong từ vừa chốt mà không để phím sau vượt lên).
fn defer_to_front(key: DeferredReplay, keys: Option<Box<[u8; 256]>>) -> bool {
    let target = HWND(key.target as *mut _);
    // SAFETY: `target` thuộc luồng UI này; `IsWindow` chặn handle đã đóng.
    if target.0.is_null() || unsafe { !IsWindow(Some(target)).as_bool() } {
        return false;
    }
    if window().is_none() {
        return false;
    }
    QUEUE.with(|q| {
        q.try_borrow_mut()
            .map(|mut q| {
                q.push_front(Pending::Key {
                    target: key.target,
                    vk: key.vk as usize,
                    lparam: key.lparam,
                    keys,
                });
            })
            .is_ok()
    })
}

fn deliver(p: &Pending) {
    match p {
        Pending::Key {
            target,
            vk,
            lparam,
            keys,
        } => {
            let hwnd = HWND(*target as *mut _);
            if let Some(keys) = keys.as_deref() {
                forward_key_with_keyboard(hwnd, *vk as u32, *lparam, keys);
            } else {
                // SAFETY: post tới cửa sổ của app trong cùng process; lỗi (cửa sổ đã đóng) bỏ qua.
                let _ =
                    unsafe { PostMessageW(Some(hwnd), WM_KEYDOWN, WPARAM(*vk), LPARAM(*lparam)) };
            }
        }
        // Bộ gõ không dùng phím này (cách, mũi tên, Ctrl+…) ⇒ trả cho app.
        Pending::Typed {
            shared,
            ctx,
            key,
            keys,
            raw: _,
        } => {
            // SAFETY: chỉ đọc HWND đang focus. Enter có thể đã chuyển focus ⇒ không mở từ mới ở ô cũ.
            let same_focus = unsafe { GetFocus() }.0 as isize == key.target;
            let ctx = target_context(shared, ctx).filter(|_| same_focus);
            if !ctx.is_some_and(|ctx| {
                with_keyboard(keys, || {
                    crate::key_event::handle_queued_key(shared, &ctx, key.vk, LPARAM(key.lparam))
                })
            }) {
                let target = HWND(key.target as *mut _);
                // E241/E254: Qt nhận chữ vừa chốt qua hàng đợi ⇒ cả Enter thường lẫn Shift+Enter
                // đều phải đi thêm một vòng `HOPS` trước khi tới app; mang theo `keys` để không rớt Shift.
                if key.vk == crate::compose::vk::RETURN && is_qt(target) {
                    if !has_modifier_down(keys) {
                        note_enter();
                    }
                    if defer_to_front(*key, Some(keys.clone())) {
                        return;
                    }
                }
                forward_key_with_keyboard(target, key.vk, key.lparam, keys);
            }
        }
        // Việc sửa câu đi qua `run_or_wait` (chờ nhả phím bổ trợ), không qua đây.
        Pending::TailFix { .. } => {}
    }
}

/// E254: phím xếp hàng lúc gõ có giữ Shift hoặc Ctrl không.
#[must_use]
fn has_modifier_down(keys: &[u8; 256]) -> bool {
    [
        VK_SHIFT,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_CONTROL,
        VK_LCONTROL,
        VK_RCONTROL,
    ]
    .iter()
    .any(|vk| keys[usize::from(vk.0)] & 0x80 != 0)
}

/// E254: trạng thái Shift/Ctrl lúc gõ có khác trạng thái hiện tại của luồng không.
/// Khi giống nhau (vd người dùng vẫn đang giữ Ctrl cho `Ctrl+O`), giữ đường `PostMessageW` để không
/// chạy đồng bộ vào hộp thoại modal.
#[must_use]
fn modifiers_differ(keys: &[u8; 256], now: &[u8; 256]) -> bool {
    [
        VK_SHIFT,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_CONTROL,
        VK_LCONTROL,
        VK_RCONTROL,
    ]
    .iter()
    .any(|vk| {
        let i = usize::from(vk.0);
        (keys[i] & 0x80) != (now[i] & 0x80)
    })
}

/// E254: sau khi `with_keyboard` chạy xong (kể cả khi bên trong có vòng lặp tin lồng nhau của hộp thoại),
/// chỉ trả lại những phím mình đã đổi mà chưa bị ai đổi thêm trong lúc chạy — không ghi đè lại Ctrl/Shift đã nhả.
#[must_use]
fn merge_keyboard_restore(before: &[u8; 256], applied: &[u8; 256], after: &[u8; 256]) -> [u8; 256] {
    let mut out = *after;
    for i in 0..256 {
        if applied[i] != before[i] && after[i] == applied[i] {
            out[i] = before[i];
        }
    }
    out
}

/// E254: trả phím không bị bộ gõ nuốt về đúng cửa sổ đích.
/// - Nếu trạng thái Shift/Ctrl hiện tại đã khớp lúc gõ: giữ đường `PostMessageW` cũ.
/// - Nếu Shift/Ctrl đã đổi (vd người dùng đã nhả Shift sau `Shift+Enter`, `?`, `!`, `(`):
///   chạy `TranslateMessage` + `DispatchMessageW` ngay trong `with_keyboard(keys)` để app thấy đúng
///   `GetKeyState(VK_SHIFT)` và nhận đúng `WM_CHAR`. Vì `QUEUE` bơm tuần tự từng mục một, mọi phím
///   đứng trước đã được app xử lý xong và mọi phím đứng sau chờ lượt kế tiếp.
fn forward_key_with_keyboard(target: HWND, vk: u32, lparam: isize, keys: &[u8; 256]) {
    // SAFETY: `target` thuộc chính luồng UI này; `IsWindow` chặn handle đã đóng.
    if target.0.is_null() || unsafe { !IsWindow(Some(target)).as_bool() } {
        return;
    }
    let mut now = [0u8; 256];
    let diff = unsafe { GetKeyboardState(&mut now) }.is_ok() && modifiers_differ(keys, &now);
    if diff {
        let _ = with_keyboard(keys, || {
            let msg = MSG {
                hwnd: target,
                message: WM_KEYDOWN,
                wParam: WPARAM(vk as usize),
                lParam: LPARAM(lparam),
                ..Default::default()
            };
            // SAFETY: gọi trên chính luồng UI sở hữu `target`, với `keys` đã cài qua `with_keyboard`.
            unsafe {
                let _ = TranslateMessage(&msg);
                let _ = DispatchMessageW(&msg);
            }
            true
        });
        return;
    }
    // SAFETY: post tới cửa sổ của app trong cùng process; lỗi (cửa sổ đã đóng) bỏ qua.
    let _ = unsafe {
        PostMessageW(
            Some(target),
            WM_KEYDOWN,
            WPARAM(vk as usize),
            LPARAM(lparam),
        )
    };
}

/// Chạy `f` với bàn phím như lúc người dùng gõ phím đang giao (Shift, Caps Lock), rồi trả lại
/// an toàn các phím mình đã đổi (không làm kẹt Ctrl/Shift nếu vòng lặp tin lồng nhau đã đổi chúng).
fn with_keyboard(keys: &[u8; 256], f: impl FnOnce() -> bool) -> bool {
    let mut before = [0u8; 256];
    // SAFETY: chỉ đổi bảng trạng thái phím của chính luồng này, trả lại ngay sau `f`.
    unsafe {
        if GetKeyboardState(&mut before).is_err() || SetKeyboardState(keys).is_err() {
            return f();
        }
    }
    let used = f();
    let mut after = [0u8; 256];
    // SAFETY: đọc trạng thái sau `f` để không ghi đè thay đổi xảy ra bên trong hộp thoại modal.
    unsafe {
        if GetKeyboardState(&mut after).is_ok() {
            let restored = merge_keyboard_restore(&before, keys, &after);
            let _ = SetKeyboardState(&restored);
        } else {
            let _ = SetKeyboardState(&before);
        }
    }
    used
}

fn window() -> Option<HWND> {
    let existing = WINDOW.with(|w| w.get());
    if existing != 0 {
        return Some(HWND(existing as *mut _));
    }
    // SAFETY: đăng ký class (lần đầu trong process; lần sau trả lỗi "đã tồn tại", bỏ qua)
    // và tạo cửa sổ message-only trên thread hiện tại, với HINSTANCE của chính DLL này.
    unsafe {
        let hinst = module_instance();
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        let _ = RegisterClassW(&class);
        let wnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS_NAME,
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
        .ok()?;
        WINDOW.with(|w| w.set(wnd.0 as isize));
        Some(wnd)
    }
}

unsafe fn module_instance() -> HINSTANCE {
    let mut module = Default::default();
    let _ = GetModuleHandleExW(
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        PCWSTR(wndproc as *const u16),
        &mut module,
    );
    module.into()
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if msg == WM_TIMER && wparam.0 == TIMER_CHROMIUM_ENTER {
            let _ = KillTimer(Some(hwnd), TIMER_CHROMIUM_ENTER);
            if let Some(ev) =
                DELAYED_ENTER.with(|c| c.try_borrow_mut().ok().and_then(|mut s| s.take()))
            {
                deliver_enter_pair(ev);
            }
            return LRESULT(0);
        }
        if msg == WM_TIMER && wparam.0 == TIMER_HOLD {
            poll_held();
            return LRESULT(0);
        }
        if msg == WM_TIMER && wparam.0 == TIMER_MODIFIERS {
            let _ = KillTimer(Some(hwnd), TIMER_MODIFIERS);
            if let Some((id, job, tries)) =
                WAITING.with(|w| w.try_borrow_mut().ok().and_then(|mut s| s.take()))
            {
                run_or_wait(hwnd, id, job, tries);
            }
            return LRESULT(0);
        }
        if msg == WM_TRANSCODE_UIA {
            crate::selection_check::on_uia_transcode_ready(hwnd);
            return LRESULT(0);
        }
        if msg != WM_REPLAY {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let hops = wparam.0;
        if hops > 1 && PostMessageW(Some(hwnd), WM_REPLAY, WPARAM(hops - 1), lparam).is_ok() {
            return LRESULT(0);
        }
        QUEUE_ARMED.set(false);
        let next = QUEUE.with(|q| q.try_borrow_mut().ok().and_then(|mut d| d.pop_front()));
        match next {
            Some(Pending::TailFix { id, job }) => run_or_wait(hwnd, id, job, 0),
            Some(p) => deliver(&p),
            None => {}
        }
        if !pump_queue(hwnd) {
            while let Some(p) =
                QUEUE.with(|q| q.try_borrow_mut().ok().and_then(|mut d| d.pop_front()))
            {
                if !matches!(p, Pending::TailFix { .. }) {
                    deliver(&p);
                }
            }
        }
        LRESULT(0)
    }))
    .unwrap_or_else(|_| DefWindowProcW(hwnd, msg, wparam, lparam))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E219 P/N/B: phím nào phải xếp sau Enter đang chờ.
    #[test]
    fn e219_phim_go_tiep_xep_sau_enter() {
        let first = 0x0023_0001_isize;
        // Dương: chữ, số, cách, Backspace, mũi tên, Enter thứ hai, chữ tự lặp.
        for vk in [0x48, 0x31, 0x20, 0x08, 0x25, 0x0D] {
            assert!(queues_behind_enter(vk, first), "vk {vk:#x}");
        }
        assert!(queues_behind_enter(0x48, first | (1 << 30)));
        // Âm: phím bổ trợ, phím trơ, phím bơm, Alt+chữ, Enter tự lặp.
        for vk in [0x10, 0x11, 0xA0, 0xAF, 0xE7, 0xE5] {
            assert!(!queues_behind_enter(vk, first), "vk {vk:#x}");
        }
        assert!(!queues_behind_enter(0x48, first | (1 << 29)));
        assert!(!queues_behind_enter(0x0D, first | (1 << 30)));
        // Biên: không có Enter nào đang chờ ⇒ phím đi đường thường.
        assert!(!has_delayed_enter());
    }

    /// E232 P/N/B: phím gõ sát sau Enter được giữ bao lâu.
    #[test]
    fn e232_giu_phim_toi_khi_o_chat_on_dinh_pnb() {
        // P: đủ thời gian và con trỏ đã về ô chat.
        assert!(hold_over(HOLD_MS, true));
        // N: chưa đủ thời gian, hoặc ô chat còn đang bỏ con trỏ.
        assert!(!hold_over(HOLD_MS - 1, true));
        assert!(!hold_over(HOLD_MS + 50, false));
        // B: con trỏ không quay lại (app chuyển ô) ⇒ không giữ mãi.
        assert!(!hold_over(HOLD_MAX_MS - 1, false));
        assert!(hold_over(HOLD_MAX_MS, false));
        // Bắt đầu giữ: sát sau Enter ở chính ô đó, hoặc suốt lúc ô bỏ con trỏ; ô khác thì phím đi thẳng.
        assert!(starts_hold(0, Place::EnterField));
        assert!(!starts_hold(HOLD_START_MS, Place::EnterField));
        assert!(starts_hold(HOLD_MAX_MS - 1, Place::Nowhere));
        assert!(!starts_hold(HOLD_MAX_MS, Place::Nowhere));
        assert!(!starts_hold(0, Place::OtherField));
    }

    /// E241 — P: cửa sổ Qt 5/6, phím sau mỗi Enter chờ lượt sau. N: ứng dụng khác giao hết một lượt. B: Enter đứng cuối,
    /// hàng đợi rỗng.
    #[test]
    fn e241_phim_sau_enter_trong_qt_cho_luot_sau_pnb() {
        let keys = [0x44, 0x49, 0x0D, 0x48, 0x0D, 0x41];
        assert_eq!(batch_len(keys.into_iter(), true), 3);
        assert_eq!(batch_len(keys[3..].iter().copied(), true), 2);
        assert_eq!(batch_len(keys.into_iter(), false), keys.len());
        assert_eq!(batch_len(keys[..3].iter().copied(), true), 3);
        assert_eq!(batch_len([0x0D].into_iter(), true), 1);
        assert_eq!(batch_len(std::iter::empty(), true), 0);
    }

    /// E234 — P: phím trả lại cho Firefox mang dấu riêng. N: phím từ bàn phím, kể cả Numpad, tự lặp, nhả. B: dấu không
    /// đụng số lần lặp và mã quét.
    #[test]
    fn e234_dau_phim_cua_bo_go_pnb() {
        for real in [0x001C_0001_isize, 0x011C_0001, 0x401C_0002, 0xC01C_0001] {
            assert!(!is_own_key(real), "{real:#x}");
            assert!(is_own_key(real | OWN_KEY));
            assert_eq!((real | OWN_KEY) & 0x01FF_FFFF, real & 0x01FF_FFFF);
        }
    }

    /// E175 P/N/B: chuẩn hoá bit `lParam` cho cặp `WM_KEYDOWN`/`WM_KEYUP` khi replay Enter.
    #[test]
    fn e175_replay_lparam_bits() {
        let base = 0x001C_0001_isize; // scan 0x1C, repeat 1
        let ext = 0x011C_0001_isize; // Numpad Enter (extended bit 24)
        let repeat = base | (1isize << 30);

        // Dương: keydown xoá bit 30, giữ scan + extended; keyup đặt repeat=1 và bits 30|31.
        assert_eq!(keydown_lparam_no_repeat(repeat) & (1isize << 30), 0);
        assert_eq!(keydown_lparam_no_repeat(ext) & 0x01FF_0000, 0x011C_0000);
        let up = keyup_lparam(ext);
        assert_eq!(up & 0xFFFF, 1);
        assert_eq!(up & 0x01FF_0000, 0x011C_0000);
        assert_ne!((up as u32) & (1u32 << 30), 0);
        assert_ne!((up as u32) & (1u32 << 31), 0);

        // Âm / Biên: bit repeat count lớn bị chuẩn về 1 khi keyup; keydown không chạm bit khác.
        let multi = 0x001C_0005_isize | (1isize << 30);
        assert_eq!(keyup_lparam(multi) & 0xFFFF, 1);
        assert_eq!(keydown_lparam_no_repeat(base), base);
    }

    /// E254 P/N/B: phím có Shift (`Shift+Enter`, `Shift+A`) xếp hàng sau khi người dùng đã nhả Shift vẫn tới app
    /// với `GetKeyState(VK_SHIFT) < 0` và `WM_CHAR` hoa đúng, rồi trả trạng thái phím luồng về như cũ.
    #[test]
    fn e254_queued_shift_enter_and_shifted_key_keep_shift_pnb() {
        use windows::Win32::UI::WindowsAndMessaging::{PeekMessageW, PM_REMOVE, WM_CHAR};

        thread_local! {
            static KEYDOWNS: RefCell<Vec<(u32, bool)>> = const { RefCell::new(Vec::new()) };
            static CHARS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
        }

        unsafe extern "system" fn probe_wndproc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            if msg == WM_KEYDOWN {
                let shift_down = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                KEYDOWNS.with(|v| v.borrow_mut().push((wparam.0 as u32, shift_down)));
                return LRESULT(0);
            }
            if msg == WM_CHAR {
                CHARS.with(|v| v.borrow_mut().push(wparam.0 as u32));
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }

        let probe_class = w!("TextVN.E254ShiftProbe");
        let hinst = unsafe { module_instance() };
        let wc = WNDCLASSW {
            lpfnWndProc: Some(probe_wndproc),
            hInstance: hinst,
            lpszClassName: probe_class,
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassW(&wc);
        }
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                probe_class,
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
            .expect("create probe hwnd")
        };

        // Đảm bảo trạng thái trực tiếp của luồng đang NHẢ Shift.
        let mut orig = [0u8; 256];
        unsafe {
            let _ = GetKeyboardState(&mut orig);
            let mut released = orig;
            released[usize::from(VK_SHIFT.0)] = 0;
            released[usize::from(VK_LSHIFT.0)] = 0;
            released[usize::from(VK_RSHIFT.0)] = 0;
            let _ = SetKeyboardState(&released);
        }

        KEYDOWNS.with(|v| v.borrow_mut().clear());
        CHARS.with(|v| v.borrow_mut().clear());

        let mut shifted_keys = [0u8; 256];
        shifted_keys[usize::from(VK_SHIFT.0)] = 0x80;
        shifted_keys[usize::from(VK_LSHIFT.0)] = 0x80;
        let plain_keys = [0u8; 256];

        assert!(has_modifier_down(&shifted_keys));
        assert!(!has_modifier_down(&plain_keys));

        // P1: Shift+Enter trong khi Shift thực đã nhả ⇒ app vẫn nhận WM_KEYDOWN(RETURN) với shift_down=true.
        forward_key_with_keyboard(hwnd, 0x0D, 0x001C_0001, &shifted_keys);
        let shift_after = unsafe { (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0 };
        assert!(
            !shift_after,
            "with_keyboard phải trả Shift về trạng thái nhả"
        );

        // P2: Shift+A trong khi Shift thực đã nhả ⇒ WM_KEYDOWN với shift_down=true và WM_CHAR('A').
        forward_key_with_keyboard(hwnd, 0x41, 0x001E_0001, &shifted_keys);

        // N: Enter thường không giữ Shift ⇒ đi đường PostMessageW, nhận shift_down=false.
        forward_key_with_keyboard(hwnd, 0x0D, 0x001C_0001, &plain_keys);

        // Bơm hàng đợi để nhận WM_CHAR (từ TranslateMessage) và WM_KEYDOWN (từ PostMessageW).
        let mut msg = MSG::default();
        while unsafe { PeekMessageW(&mut msg, Some(hwnd), 0, 0, PM_REMOVE).as_bool() } {
            unsafe {
                let _ = TranslateMessage(&msg);
                let _ = DispatchMessageW(&msg);
            }
        }

        KEYDOWNS.with(|v| {
            let events = v.borrow();
            assert_eq!(
                *events,
                vec![(0x0D, true), (0x41, true), (0x0D, false)],
                "Shift+Enter và Shift+A phải giữ Shift; Enter thường không giữ Shift"
            );
        });
        CHARS.with(|v| {
            let chars = v.borrow();
            assert!(
                chars.contains(&(u32::from(b'A'))),
                "Shift+A phải sinh WM_CHAR('A'), nhận: {chars:?}"
            );
            assert!(
                !chars.contains(&(u32::from(b'a'))),
                "Shift+A không được rơi thành 'a', nhận: {chars:?}"
            );
        });

        // B: cửa sổ đã huỷ ⇒ không panic, không ghi thêm sự kiện.
        unsafe {
            let _ = DestroyWindow(hwnd);
            let _ = SetKeyboardState(&orig);
        }
        forward_key_with_keyboard(hwnd, 0x0D, 0x001C_0001, &shifted_keys);
        KEYDOWNS.with(|v| assert_eq!(v.borrow().len(), 3));
    }

    /// E254 (soát chéo PR #509) P/N/B:
    /// 1) Cách rồi Shift+A (`chào ?`) và Cách rồi Shift+Enter đi qua `QUEUE` tuần tự — phím Shift KHÔNG vượt trước dấu cách.
    /// 2) `defer_to_front` (nhánh Qt `Shift+Enter`) chạy SAU chữ vừa chốt đã post vào hàng đợi, giữ Shift và đứng TRƯỚC phím kế tiếp.
    /// 3) `merge_keyboard_restore` và `with_keyboard` khi có vòng lặp tin lồng nhau nhả Ctrl (hộp thoại `Ctrl+O`) KHÔNG làm kẹt Ctrl.
    #[test]
    fn e254_queue_ordering_qt_shift_enter_and_modal_ctrl_restore_pnb() {
        use windows::Win32::UI::WindowsAndMessaging::{PeekMessageW, PM_REMOVE, WM_CHAR};

        thread_local! {
            static EVENTS: RefCell<Vec<(u32, u32, bool)>> = const { RefCell::new(Vec::new()) };
        }

        unsafe extern "system" fn order_wndproc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            if msg == WM_KEYDOWN {
                let shift_down = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                EVENTS.with(|v| {
                    v.borrow_mut()
                        .push((WM_KEYDOWN, wparam.0 as u32, shift_down))
                });
                return LRESULT(0);
            }
            if msg == WM_CHAR {
                EVENTS.with(|v| v.borrow_mut().push((WM_CHAR, wparam.0 as u32, false)));
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }

        let probe_class = w!("TextVN.E254OrderProbe");
        let hinst = unsafe { module_instance() };
        let wc = WNDCLASSW {
            lpfnWndProc: Some(order_wndproc),
            hInstance: hinst,
            lpszClassName: probe_class,
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassW(&wc);
        }
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                probe_class,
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
            .expect("create order probe hwnd")
        };

        let mut orig = [0u8; 256];
        unsafe {
            let _ = GetKeyboardState(&mut orig);
            let mut released = orig;
            for vk in [
                VK_SHIFT,
                VK_LSHIFT,
                VK_RSHIFT,
                VK_CONTROL,
                VK_LCONTROL,
                VK_RCONTROL,
            ] {
                released[usize::from(vk.0)] = 0;
            }
            let _ = SetKeyboardState(&released);
        }

        let pump_all = || {
            let mut msg = MSG::default();
            while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() } {
                unsafe {
                    let _ = TranslateMessage(&msg);
                    let _ = DispatchMessageW(&msg);
                }
            }
        };

        let mut shifted_keys = [0u8; 256];
        shifted_keys[usize::from(VK_SHIFT.0)] = 0x80;
        shifted_keys[usize::from(VK_LSHIFT.0)] = 0x80;
        let plain_keys = [0u8; 256];

        let wnd = window().expect("replay window");

        // Ca 1: Cách rồi Shift+A rồi 'b' (mô phỏng `chào ?b`) đi qua QUEUE tuần tự.
        EVENTS.with(|v| v.borrow_mut().clear());
        QUEUE.with(|q| {
            let mut q = q.borrow_mut();
            q.clear();
            q.push_back(Pending::Key {
                target: hwnd.0 as isize,
                vk: 0x20, // Space
                lparam: 0x0039_0001,
                keys: Some(Box::new(plain_keys)),
            });
            q.push_back(Pending::Key {
                target: hwnd.0 as isize,
                vk: 0x41, // Shift+A
                lparam: 0x001E_0001,
                keys: Some(Box::new(shifted_keys)),
            });
            q.push_back(Pending::Key {
                target: hwnd.0 as isize,
                vk: 0x42, // 'b'
                lparam: 0x0030_0001,
                keys: Some(Box::new(plain_keys)),
            });
        });
        QUEUE_ARMED.set(false);
        assert!(pump_queue(wnd));
        pump_all();
        EVENTS.with(|v| {
            let evs = v.borrow();
            let chars: Vec<u32> = evs
                .iter()
                .filter(|(m, _, _)| *m == WM_CHAR)
                .map(|(_, c, _)| *c)
                .collect();
            assert_eq!(
                chars,
                vec![u32::from(b' '), u32::from(b'A'), u32::from(b'b')],
                "phím có Shift KHÔNG được vượt trước dấu cách, và phím sau phải đứng sau nó: {evs:?}"
            );
            let downs: Vec<(u32, bool)> = evs
                .iter()
                .filter(|(m, _, _)| *m == WM_KEYDOWN)
                .map(|(_, vk, sh)| (*vk, *sh))
                .collect();
            assert_eq!(downs, vec![(0x20, false), (0x41, true), (0x42, false)]);
        });

        // Ca 2: Cách rồi Shift+Enter đi qua QUEUE tuần tự ⇒ Space tới trước, Shift+Enter tới sau với Shift=true.
        EVENTS.with(|v| v.borrow_mut().clear());
        QUEUE.with(|q| {
            let mut q = q.borrow_mut();
            q.clear();
            q.push_back(Pending::Key {
                target: hwnd.0 as isize,
                vk: 0x20,
                lparam: 0x0039_0001,
                keys: Some(Box::new(plain_keys)),
            });
            q.push_back(Pending::Key {
                target: hwnd.0 as isize,
                vk: 0x0D,
                lparam: 0x001C_0001,
                keys: Some(Box::new(shifted_keys)),
            });
        });
        QUEUE_ARMED.set(false);
        assert!(pump_queue(wnd));
        pump_all();
        EVENTS.with(|v| {
            let downs: Vec<(u32, bool)> = v
                .borrow()
                .iter()
                .filter(|(m, _, _)| *m == WM_KEYDOWN)
                .map(|(_, vk, sh)| (*vk, *sh))
                .collect();
            assert_eq!(downs, vec![(0x20, false), (0x0D, true)]);
        });

        // Ca 3: Nhánh Qt `defer_to_front` cho `Shift+Enter` — chờ chữ vừa chốt (`WM_CHAR('x')`) xong rồi mới chạy,
        // giữ Shift=true và chạy TRƯỚC phím kế tiếp (`'b'`) đang đợi trong QUEUE.
        EVENTS.with(|v| v.borrow_mut().clear());
        let _ = unsafe { PostMessageW(Some(hwnd), WM_CHAR, WPARAM(usize::from(b'x')), LPARAM(0)) };
        QUEUE.with(|q| {
            let mut q = q.borrow_mut();
            q.clear();
            q.push_back(Pending::Key {
                target: hwnd.0 as isize,
                vk: 0x42,
                lparam: 0x0030_0001,
                keys: Some(Box::new(plain_keys)),
            });
        });
        let qt_shift_enter = DeferredReplay {
            target: hwnd.0 as isize,
            vk: 0x0D,
            lparam: 0x001C_0001,
            delayed: false,
            late: false,
        };
        assert!(defer_to_front(qt_shift_enter, Some(Box::new(shifted_keys))));
        QUEUE_ARMED.set(false);
        assert!(pump_queue(wnd));
        pump_all();
        EVENTS.with(|v| {
            let evs = v.borrow();
            let pos_x = evs
                .iter()
                .position(|&(m, w, _)| m == WM_CHAR && w == u32::from(b'x'))
                .expect("chữ vừa chốt 'x'");
            let pos_enter = evs
                .iter()
                .position(|&(m, w, sh)| m == WM_KEYDOWN && w == 0x0D && sh)
                .expect("Shift+Enter với shift_down=true");
            let pos_b = evs
                .iter()
                .position(|&(m, w, _)| m == WM_CHAR && w == u32::from(b'b'))
                .expect("phím sau 'b'");
            assert!(
                pos_x < pos_enter && pos_enter < pos_b,
                "Qt Shift+Enter phải đứng SAU chữ vừa chốt và TRƯỚC phím kế tiếp: {evs:?}"
            );
        });

        // Ca 4: `merge_keyboard_restore` + `with_keyboard` khi hộp thoại modal nhả Ctrl bên trong ⇒ KHÔNG kẹt Ctrl.
        let mut before_ctrl = [0u8; 256];
        before_ctrl[usize::from(VK_CONTROL.0)] = 0x80;
        let mut applied_ctrl = before_ctrl;
        applied_ctrl[usize::from(VK_SHIFT.0)] = 0x80;
        let mut after_modal = applied_ctrl;
        after_modal[usize::from(VK_CONTROL.0)] = 0x00; // người dùng nhả Ctrl trong hộp thoại
        let merged = merge_keyboard_restore(&before_ctrl, &applied_ctrl, &after_modal);
        assert_eq!(
            merged[usize::from(VK_CONTROL.0)],
            0x00,
            "Ctrl đã nhả trong hộp thoại KHÔNG được bị ghi đè thành giữ"
        );
        assert_eq!(
            merged[usize::from(VK_SHIFT.0)],
            0x00,
            "Shift do mình tạm đổi mà chưa ai đụng phải trả lại về 0"
        );

        // Chạy thật qua `with_keyboard`: bắt đầu với Ctrl giữ, bên trong giả lập hộp thoại nhả Ctrl.
        unsafe {
            let _ = SetKeyboardState(&before_ctrl);
        }
        assert!(!modifiers_differ(&before_ctrl, &before_ctrl));
        assert!(modifiers_differ(&applied_ctrl, &before_ctrl));
        let _ = with_keyboard(&applied_ctrl, || {
            let mut cur = [0u8; 256];
            unsafe {
                let _ = GetKeyboardState(&mut cur);
                cur[usize::from(VK_CONTROL.0)] = 0;
                cur[usize::from(VK_LCONTROL.0)] = 0;
                let _ = SetKeyboardState(&cur);
            }
            true
        });
        let ctrl_after = unsafe { (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0 };
        let shift_after = unsafe { (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0 };
        assert!(
            !ctrl_after,
            "Ctrl nhả trong vòng lặp lồng nhau không được kẹt"
        );
        assert!(!shift_after, "Shift tạm gán phải trả về nhả");

        shutdown();
        unsafe {
            let _ = DestroyWindow(hwnd);
            let _ = SetKeyboardState(&orig);
        }
    }

    /// E265 (#538) P/N/B: khi ô chat bỏ focus/IMC ngay sau Enter TRƯỚC lúc phím đầu tiên tới (`HELD` còn rỗng),
    /// `tracks_unseen` vẫn phải trả `true` để gom toàn bộ chuỗi phím thô (`ddi`, `raw=3`) và gỡ lại khi focus quay về.
    #[test]
    fn e265_unseen_first_key_after_enter_tracked_when_blurred_pnb() {
        // P1: HELD rỗng, ô vừa mất focus/IMC trong cửa sổ HOLD_MAX_MS sau Enter ⇒ theo dõi phím thô đầu tiên.
        assert!(tracks_unseen(false, false, Some(0)));
        assert!(tracks_unseen(false, false, Some(15)));
        assert!(tracks_unseen(false, false, Some(HOLD_MAX_MS - 1)));
        // P2: đã có phím trong HELD ⇒ luôn theo dõi (kể cả khi focus đang ở ô hoặc mốc thời gian đã qua).
        assert!(tracks_unseen(true, true, Some(500)));
        assert!(tracks_unseen(true, false, None));
        // N: gõ thường (HELD rỗng, vẫn ở trong ô hoặc chưa từng bấm Enter) ⇒ không thêm việc cho phím thường.
        assert!(!tracks_unseen(false, true, Some(10)));
        assert!(!tracks_unseen(false, true, None));
        assert!(!tracks_unseen(false, false, None));
        // B: đúng hạn HOLD_MAX_MS khi HELD rỗng ⇒ ngừng theo dõi.
        assert!(!tracks_unseen(false, false, Some(HOLD_MAX_MS)));
        assert!(!tracks_unseen(false, false, Some(HOLD_MAX_MS + 1)));
    }
}
