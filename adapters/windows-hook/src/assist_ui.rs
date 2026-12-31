// SPDX-License-Identifier: GPL-3.0-or-later
//! HK-11 (E209) — Trợ lý ở chế độ hook: luồng riêng hẹn giờ, kiểm câu, đo chỗ con trỏ và vẽ bảng gợi ý.
//!
//! Callback bàn phím chỉ gửi câu qua kênh (không kiểm, không vẽ — ngân sách 2 ms). Bảng là `CandidateOverlay` của TSF;
//! luật ở `textvn_session::hook_assist`. Áp bản sửa do luồng hook làm (`apply_assist`): [`plan`] kiểm lại cửa sổ, vị trí
//! con trỏ và câu. G8: câu chỉ nằm trong RAM, không ghi log.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::hook_app::{e2e_note, CARET_SEQ, HOOK_MAIN_THREAD_ID};
use textvn_session::assist::{show_command, PendingFix};
use textvn_session::hook_assist::{HookAssist, HookPanel};
use textvn_session::SessionCommand;
use textvn_win_tsf::assist::OverlayView;
use textvn_win_tsf::edit_session::{
    focus_control_anchor, focus_hwnd, gui_thread_info_of, system_caret_anchor,
};
use textvn_win_tsf::overlay::{Anchor, CandidateOverlay, OverlayMouseAction};
use windows::core::Interface;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{AccessibleObjectFromWindow, IAccessible};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, IsWindowVisible,
    KillTimer, PeekMessageW, PostThreadMessageW, SetTimer, TranslateMessage, MSG, OBJID_CARET,
    PM_NOREMOVE, WM_APP, WM_TIMER,
};

/// Tin gửi luồng hook: áp gợi ý (`wParam` = [`Pick`], `lParam` ≠ 0 = chọn bằng chuột).
pub const WM_ASSIST_APPLY: u32 = WM_APP + 0x31;
/// Tin gửi luồng bảng: có sự kiện mới trong kênh.
const WM_WAKE: u32 = WM_APP + 0x32;

/// Gợi ý người dùng chọn.
#[derive(Clone, Copy)]
pub enum Pick {
    /// Lỗi thứ n (từ 0).
    One(usize),
    /// Nút "Sửa tất cả".
    All,
}

impl Pick {
    fn encode(self) -> usize {
        match self {
            Self::One(n) => n + 1,
            Self::All => 0,
        }
    }

    /// Đọc lại từ `wParam`.
    pub fn decode(v: usize) -> Self {
        if v == 0 {
            Self::All
        } else {
            Self::One(v - 1)
        }
    }
}

/// Một phím gõ vừa qua engine.
pub struct Typed {
    pub sentence: String,
    pub app_id: String,
    pub hwnd: isize,
    pub caret_seq: u32,
}

enum Event {
    Typed(Typed, u64),
    Hide(u64),
    Configure(Box<textvn_config::Config>),
}

/// E254: theo dõi lượt hẹn kiểm câu đang chờ để không đánh thức luồng bảng khi bảng đã ẩn và không
/// có lượt chờ nào, nhưng vẫn huỷ được lượt hẹn trước khi đồng hồ nổ (mũi tên/Enter/Esc).
pub(crate) struct PendingWake {
    typed_seq: AtomicU64,
    cleared_seq: AtomicU64,
    hide_sent_seq: AtomicU64,
}

impl PendingWake {
    pub(crate) const fn new() -> Self {
        Self {
            typed_seq: AtomicU64::new(0),
            cleared_seq: AtomicU64::new(0),
            hide_sent_seq: AtomicU64::new(0),
        }
    }

    pub(crate) fn note_typed(&self) -> u64 {
        self.typed_seq.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub(crate) fn mark_cleared(&self, seq: u64) {
        self.cleared_seq.fetch_max(seq, Ordering::AcqRel);
    }

    pub(crate) fn has_pending(&self) -> bool {
        let typed = self.typed_seq.load(Ordering::Acquire);
        let cleared = self.cleared_seq.load(Ordering::Acquire);
        let sent = self.hide_sent_seq.load(Ordering::Acquire);
        typed > cleared && typed > sent
    }

    /// Trả `Some(seq)` nếu cần gửi `Event::Hide(seq)` sang luồng bảng (đang hiện hoặc còn lượt chờ chưa huỷ).
    pub(crate) fn take_hide_if_needed(&self, visible: bool) -> Option<u64> {
        let typed = self.typed_seq.load(Ordering::Acquire);
        let cleared = self.cleared_seq.load(Ordering::Acquire);
        let sent = self.hide_sent_seq.load(Ordering::Acquire);
        let pending = typed > cleared && typed > sent;
        if !visible && !pending {
            return None;
        }
        self.hide_sent_seq.fetch_max(typed, Ordering::AcqRel);
        Some(typed)
    }
}

/// Bảng đang hiện: đủ để luồng hook kiểm lại trước khi sửa.
struct Shown {
    panel: HookPanel,
    hwnd: isize,
    caret_seq: u32,
}

static RULES: Mutex<Option<HookAssist>> = Mutex::new(None);
static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);
static OVERLAY_HWND: AtomicIsize = AtomicIsize::new(0);
static PENDING_WAKE: PendingWake = PendingWake::new();

fn lock<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Bảng có đang hiện không (đọc cửa sổ thật: bảng tự tắt sau 8 giây hoặc khi click ra ngoài).
pub fn panel_visible() -> bool {
    let h = OVERLAY_HWND.load(Ordering::Acquire);
    // SAFETY: chỉ đọc trạng thái hiện của cửa sổ do luồng bảng tạo.
    h != 0 && unsafe { IsWindowVisible(HWND(h as *mut _)).as_bool() }
}

/// E254: có lượt hẹn kiểm câu đang chờ trên luồng bảng (chưa bị huỷ và chưa xử lý xong) không.
pub fn has_pending() -> bool {
    PENDING_WAKE.has_pending()
}

/// Bảng có lỗi thứ `n` không.
pub fn has_issue(n: usize) -> bool {
    lock(&SHOWN)
        .as_ref()
        .is_some_and(|s| n < s.panel.issues.len())
}

/// Nhờ luồng hook áp gợi ý.
pub fn post_apply(pick: Pick, by_click: bool) {
    let tid = HOOK_MAIN_THREAD_ID.load(Ordering::Acquire);
    // SAFETY: gửi tin tới luồng của chính tiến trình này.
    unsafe {
        let _ = PostThreadMessageW(
            tid,
            WM_ASSIST_APPLY,
            WPARAM(pick.encode()),
            LPARAM(isize::from(by_click)),
        );
    }
}

/// Kế hoạch sửa cho gợi ý đã chọn; `None` nếu cửa sổ, con trỏ hoặc câu đã đổi từ lúc bảng hiện.
pub fn plan(
    pick: Pick,
    hwnd: isize,
    caret_seq: u32,
    live_sentence: &str,
    glyph_len: impl Fn(&str) -> usize,
) -> Option<PendingFix> {
    let shown = lock(&SHOWN);
    let s = shown.as_ref()?;
    if s.hwnd != hwnd || s.caret_seq != caret_seq {
        return None;
    }
    match pick {
        Pick::One(n) => s.panel.plan_pick(n, live_sentence, glyph_len),
        Pick::All => lock(&RULES)
            .as_ref()?
            .plan_all(&s.panel, live_sentence, glyph_len),
    }
}

/// Tay cầm phía luồng hook.
pub struct AssistUi {
    tx: Sender<Event>,
    thread: u32,
}

impl AssistUi {
    /// Khởi động luồng bảng gợi ý.
    pub fn start(config: textvn_config::Config) -> Option<Self> {
        *lock(&RULES) = Some(HookAssist::new(config));
        let (tx, rx) = mpsc::channel();
        let (id_tx, id_rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("textvn-hook-assist".into())
            .spawn(move || run(&rx, &id_tx))
            .ok()?;
        Some(Self {
            tx,
            thread: id_rx.recv().ok()?,
        })
    }

    fn send(&self, ev: Event) {
        if self.tx.send(ev).is_ok() {
            // SAFETY: luồng đích đã có hàng đợi tin (PeekMessageW trước khi báo id).
            unsafe {
                let _ = PostThreadMessageW(self.thread, WM_WAKE, WPARAM(0), LPARAM(0));
            }
        }
    }

    /// Phím gõ chữ/xoá: ẩn bảng cũ, hẹn kiểm câu khi dừng gõ.
    pub fn typed(&self, t: Typed) {
        let seq = PENDING_WAKE.note_typed();
        self.send(Event::Typed(t, seq));
    }

    /// Ẩn bảng, huỷ hẹn (bỏ qua nếu bảng đã ẩn và không có lượt hẹn nào — E254).
    pub fn hide(&self) {
        let Some(seq) = PENDING_WAKE.take_hide_if_needed(panel_visible()) else {
            return;
        };
        self.send(Event::Hide(seq));
    }

    /// Cấu hình mới.
    pub fn configure(&self, config: textvn_config::Config) {
        self.send(Event::Configure(Box::new(config)));
    }
}

struct Ui {
    overlay: CandidateOverlay,
    timer: usize,
    pending: Option<(Typed, u64)>,
    view: Rc<RefCell<Option<OverlayView>>>,
}

fn run(rx: &Receiver<Event>, id_tx: &Sender<u32>) {
    textvn_win_ui::sys::thread_per_monitor_dpi();
    let mut msg = MSG::default();
    // SAFETY: khởi tạo COM + hàng đợi tin của chính luồng này; luồng sống tới khi tiến trình thoát.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
        if id_tx.send(GetCurrentThreadId()).is_err() {
            return;
        }
    }
    let mut ui = Ui {
        overlay: CandidateOverlay::new(),
        timer: 0,
        pending: None,
        view: Rc::default(),
    };
    let view = Rc::clone(&ui.view);
    ui.overlay
        .set_action_sink(Box::new(move |action| on_mouse(&view, action)));
    // SAFETY: vòng lặp tin chuẩn.
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.hwnd.is_invalid() && msg.message == WM_WAKE {
                while let Ok(ev) = rx.try_recv() {
                    ui.on_event(ev);
                }
                continue;
            }
            if msg.hwnd.is_invalid() && msg.message == WM_TIMER && msg.wParam.0 == ui.timer {
                ui.cancel_timer();
                // Phím vừa gõ còn trong kênh thắng bộ hẹn giờ cũ.
                while let Ok(ev) = rx.try_recv() {
                    ui.on_event(ev);
                }
                if ui.timer == 0 {
                    ui.on_idle();
                }
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

/// Click trên bảng: chọn dòng, hoặc nhờ luồng hook sửa.
fn on_mouse(view: &Rc<RefCell<Option<OverlayView>>>, action: OverlayMouseAction) {
    match action {
        OverlayMouseAction::Select(i) => {
            // Cú click này không làm con trỏ trong app nhảy.
            if let Some(s) = lock(&SHOWN).as_mut() {
                s.caret_seq = s.caret_seq.wrapping_add(1);
            }
            if let Ok(mut b) = view.try_borrow_mut() {
                if let Some(v) = b.as_mut() {
                    v.selected = i;
                    textvn_win_tsf::overlay::set_shown_view(v);
                }
            }
        }
        OverlayMouseAction::Apply(i) => post_apply(Pick::One(i), true),
        OverlayMouseAction::FixAll => post_apply(Pick::All, true),
    }
}

impl Ui {
    fn cancel_timer(&mut self) {
        if self.timer != 0 {
            // SAFETY: timer của chính luồng này.
            unsafe {
                let _ = KillTimer(None, self.timer);
            }
            self.timer = 0;
        }
    }

    fn hide(&mut self) {
        self.cancel_timer();
        if let Some((_, seq)) = self.pending.take() {
            PENDING_WAKE.mark_cleared(seq);
        }
        *lock(&SHOWN) = None;
        if let Ok(mut b) = self.view.try_borrow_mut() {
            *b = None;
        }
        if self.overlay.is_visible() {
            self.overlay.hide();
        }
    }

    fn on_event(&mut self, ev: Event) {
        self.hide();
        match ev {
            Event::Hide(seq) => {
                PENDING_WAKE.mark_cleared(seq);
            }
            Event::Configure(c) => {
                if let Some(r) = lock(&RULES).as_mut() {
                    r.configure(*c);
                }
            }
            Event::Typed(t, seq) => {
                let ms = {
                    let mut rules = lock(&RULES);
                    let Some(r) = rules.as_mut() else {
                        PENDING_WAKE.mark_cleared(seq);
                        return;
                    };
                    // Hook chỉ xử lý phím ở ô UIA xác nhận không phải mật khẩu.
                    if !r.active(&t.app_id, false) {
                        PENDING_WAKE.mark_cleared(seq);
                        return;
                    }
                    // SAFETY: chỉ đọc đồng hồ hệ thống.
                    r.note_typing(unsafe { GetTickCount64() })
                };
                self.pending = Some((t, seq));
                // SAFETY: timer luồng (hwnd rỗng), nhận ở vòng lặp tin.
                self.timer = unsafe { SetTimer(None, 0, ms, None) };
            }
        }
    }

    /// Dừng gõ đủ lâu: kiểm câu, hiện bảng nếu có lỗi.
    fn on_idle(&mut self) {
        let Some((t, seq)) = self.pending.take() else {
            return;
        };
        self.show_pending(t);
        // E254: chốt sau khi cửa sổ đã hiện và lưu OVERLAY_HWND để không hở nhịp giữa has_pending và panel_visible.
        PENDING_WAKE.mark_cleared(seq);
    }

    fn show_pending(&mut self, t: Typed) {
        // SAFETY: chỉ đọc cửa sổ foreground.
        let fg = unsafe { GetForegroundWindow() };
        if fg.0 as isize != t.hwnd || CARET_SEQ.load(Ordering::Acquire) != t.caret_seq {
            return;
        }
        let Some(panel) = lock(&RULES).as_ref().and_then(|r| r.check(&t.sentence)) else {
            return;
        };
        let SessionCommand::AssistShow { sentence, items } =
            show_command(&panel.sentence, &panel.issues)
        else {
            return;
        };
        let Some(view) = textvn_win_tsf::drive::overlay_view(&sentence, &items, false) else {
            return;
        };
        let Some(anchor) = anchor_for(fg) else {
            e2e_note("assist no anchor");
            return;
        };
        e2e_note(&format!("assist show issues={}", panel.issues.len()));
        *lock(&SHOWN) = Some(Shown {
            panel,
            hwnd: t.hwnd,
            caret_seq: t.caret_seq,
        });
        self.overlay.show(&view, anchor, t.hwnd);
        if let Ok(mut b) = self.view.try_borrow_mut() {
            *b = Some(view);
        }
        if let Some(h) = self.overlay.hwnd() {
            OVERLAY_HWND.store(h.0 as isize, Ordering::Release);
        }
    }
}

/// Chỗ neo: con trỏ hệ thống → con trỏ MSAA (Chromium, Electron) → góc ô đang gõ.
fn anchor_for(fg: HWND) -> Option<Anchor> {
    // SAFETY: chỉ đọc id luồng của cửa sổ.
    let info = gui_thread_info_of(unsafe { GetWindowThreadProcessId(fg, None) })?;
    system_caret_anchor(&info)
        .or_else(|| msaa_caret(focus_hwnd(&info)))
        .or_else(|| focus_control_anchor(&info))
}

fn msaa_caret(focus: HWND) -> Option<Anchor> {
    if focus.0.is_null() {
        return None;
    }
    let mut raw = std::ptr::null_mut();
    let (mut l, mut t, mut w, mut h) = (0, 0, 0, 0);
    // SAFETY: con trỏ ra hợp lệ; giao diện nhận về do `IAccessible` sở hữu và tự nhả.
    unsafe {
        AccessibleObjectFromWindow(focus, OBJID_CARET.0 as u32, &IAccessible::IID, &mut raw)
            .ok()?;
        if raw.is_null() {
            return None;
        }
        let acc = IAccessible::from_raw(raw);
        acc.accLocation(&mut l, &mut t, &mut w, &mut h, &VARIANT::from(0i32))
            .ok()?;
    }
    if w == 0 && h == 0 {
        return None;
    }
    Anchor::from_caret_rect(l, t, l.saturating_add(w), t.saturating_add(h))
}

#[cfg(test)]
mod tests {
    use super::PendingWake;

    /// E254 P/N/B: không đánh thức luồng bảng khi đang ẩn và rảnh, nhưng vẫn huỷ lượt hẹn khi
    /// bấm mũi tên/Enter/Esc trước lúc bảng kịp hiện, và không mất huỷ khi có phím mới chen vào.
    #[test]
    fn e254_pending_wake_cancels_pending_without_idle_wakeups_pnb() {
        let w = PendingWake::new();

        // N: rảnh (chưa gõ, bảng ẩn) ⇒ không gửi Hide.
        assert!(!w.has_pending());
        assert_eq!(w.take_hide_if_needed(false), None);

        // P1: vừa gõ xong, bấm mũi tên/Enter/Esc trước khi bảng kịp hiện (visible == false) ⇒ PHẢI gửi Hide để huỷ timer.
        let s1 = w.note_typed();
        assert_eq!(s1, 1);
        assert!(w.has_pending());
        assert_eq!(w.take_hide_if_needed(false), Some(1));

        // P2: giữ phím mũi tên phát lặp trước khi luồng bảng kịp xử lý ⇒ không đánh thức lặp lại.
        assert!(!w.has_pending());
        assert_eq!(w.take_hide_if_needed(false), None);

        // Luồng bảng xử lý xong Event::Hide(1) ⇒ vẫn rảnh.
        w.mark_cleared(1);
        assert!(!w.has_pending());
        assert_eq!(w.take_hide_if_needed(false), None);

        // P3: bảng đang hiện (visible == true) dù đã cleared ⇒ luôn gửi Hide khi bấm Esc/mũi tên.
        assert_eq!(w.take_hide_if_needed(true), Some(1));

        // B: cuộc đua `Typed #2` tới đúng lúc `on_idle` vừa chốt `#1` ⇒ `mark_cleared(1)` KHÔNG được nuốt lượt chờ `#2`.
        let s2 = w.note_typed();
        assert_eq!(s2, 2);
        w.mark_cleared(1);
        assert!(w.has_pending());
        assert_eq!(w.take_hide_if_needed(false), Some(2));
        w.mark_cleared(2);
        assert!(!w.has_pending());
        assert_eq!(w.take_hide_if_needed(false), None);
    }
}
