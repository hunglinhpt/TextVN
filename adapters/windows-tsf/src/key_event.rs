// SPDX-License-Identifier: GPL-3.0-or-later
//! `ITfKeyEventSink` của TextVN TSF (WIN-011/014/015).
//!
//! Hai pha `OnTestKeyDown`/`OnKeyDown`: app như Word/Win32 Edit gọi cả hai, còn
//! Notepad (Win11)/Chrome/VS Code chỉ gọi `OnKeyDown` (`docs/specs/tsf-spike.md` #5).
//! Phím được xử lý ĐÚNG MỘT LẦN ở pha tới trước; nếu pha test đã ăn phím thì
//! `OnKeyDown` cùng VK chỉ xác nhận `TRUE` (test TRUE ⇒ app không gửi lại phím,
//! nên không bao giờ "test TRUE rồi keydown bỏ rơi" — finding E6).

#[cfg(windows)]
use std::cell::Cell;
#[cfg(windows)]
use std::rc::Rc;

#[cfg(windows)]
use windows::core::*;
#[cfg(windows)]
use windows::Win32::Foundation::{LPARAM, WPARAM};
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::*;
#[cfg(windows)]
use windows::Win32::UI::TextServices::*;

#[cfg(windows)]
use crate::assist::{overlay_action_for, OverlayAction, PopupKind};
#[cfg(windows)]
use crate::class::ObjGuard;
#[cfg(windows)]
use crate::compose::{is_modifier_vk, vk as vkc, KeyKind};
#[cfg(windows)]
use crate::edit_session::{
    commit_emoji_glyph, hide_assist_overlay, open_emoji_picker, EndCompositionSession, TsfShared,
};
#[cfg(windows)]
use crate::trace;
#[cfg(windows)]
use textvn_ffi::{MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_SHIFT, MOD_SUPER};

#[cfg(windows)]
#[implement(ITfKeyEventSink)]
pub struct KeySink {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
}

#[cfg(windows)]
impl KeySink {
    pub fn new(shared: Rc<TsfShared>) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
        }
    }
}

#[cfg(windows)]
impl ITfKeyEventSink_Impl for KeySink_Impl {
    fn OnSetFocus(&self, _fforeground: BOOL) -> Result<()> {
        crate::replay::invalidate_direct_replace();
        Ok(())
    }

    fn OnTestKeyDown(
        &self,
        pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Result<BOOL> {
        let vk = wparam.0 as u32;
        crate::replay::key_seen();
        // E234: Enter do chính bộ gõ trả lại, đã xử lý xong từ lúc gõ.
        if crate::replay::is_own_key(lparam.0) {
            return Ok(false.into());
        }
        if self.shared.pending_eaten_vk.get() == Some(vk)
            || self
                .shared
                .deferred_replay
                .get()
                .is_some_and(|event| event.matches_vk(vk))
        {
            return Ok(true.into());
        }
        // E175 FIFO: phím mới (không phải modifier hoặc auto-repeat Enter) tới trước hạn timer 60 ms
        // thì xả ngay Enter đang chờ để chữ mới luôn đi SAU Enter.
        // E219: nhận phím ở đây, `OnKeyDown` xếp phím đó sau Enter.
        if crate::replay::claim_for_queue(&self.shared, pic.ok().ok(), vk, lparam.0) {
            return Ok(true.into());
        }
        if !is_modifier_vk(vk) && !(vk == vkc::RETURN && (lparam.0 & (1 << 30)) != 0) {
            if !(vk == crate::assist::VK_F9 && (lparam.0 & (1 << 30)) != 0) {
                crate::replay::invalidate_direct_replace();
            }
            guarded(crate::replay::flush_delayed_enter);
        }
        self.shared.pending_eaten_vk.set(None);
        self.shared.deferred_replay.set(None);
        if let Some(event) =
            guarded_option(|| defer_to_key_down(&self.shared, pic.ok().ok(), vk, lparam))
        {
            self.shared.deferred_replay.set(Some(event));
            trace_key(&self.shared, "test", vk, "deferred");
            return Ok(true.into());
        }
        let eaten = guarded(|| handle_key(&self.shared, pic.ok().ok(), vk, lparam));
        if eaten {
            self.shared.pending_eaten_vk.set(Some(vk));
        }
        trace_key(&self.shared, "test", vk, eaten_label(eaten));
        Ok(eaten.into())
    }

    fn OnTestKeyUp(
        &self,
        pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> Result<BOOL> {
        if self
            .shared
            .deferred_replay
            .get()
            .is_some_and(|event| event.matches_vk(wparam.0 as u32))
        {
            self.shared.deferred_replay.set(None);
        }
        trace_key(&self.shared, "test-up", wparam.0 as u32, "");
        guarded(|| handle_key_up(&self.shared, pic.ok().ok(), wparam.0 as u32));
        // Vòng 30: bôi đen bằng bàn phím → debounce check ngữ pháp vùng chọn.
        let mods = active_modifiers();
        guarded(|| {
            maybe_schedule_selection_check(&self.shared, pic.ok().ok(), wparam.0 as u32, mods)
        });
        Ok(false.into())
    }

    fn OnKeyDown(&self, pic: Ref<'_, ITfContext>, wparam: WPARAM, lparam: LPARAM) -> Result<BOOL> {
        let vk = wparam.0 as u32;
        crate::replay::key_seen();
        if crate::replay::is_own_key(lparam.0) {
            trace_key(&self.shared, "down", vk, "own");
            return Ok(false.into());
        }
        if self.shared.pending_eaten_vk.take() == Some(vk) {
            trace_key(&self.shared, "down", vk, "confirm");
            return Ok(true.into());
        }
        // E219: gõ tiếp ngay sau Enter ⇒ phím này đi sau Enter, không mở từ mới trước khi app thấy Enter.
        if guarded(|| {
            crate::replay::queue_key_behind_enter(&self.shared, pic.ok().ok(), vk, lparam)
        }) {
            trace_key(&self.shared, "down", vk, "after-enter");
            return Ok(true.into());
        }
        // E175 FIFO: xả Enter hoãn nếu có phím mới (app chỉ gọi OnKeyDown như Chromium/Electron).
        if !is_modifier_vk(vk) && !(vk == vkc::RETURN && (lparam.0 & (1 << 30)) != 0) {
            if !(vk == crate::assist::VK_F9 && (lparam.0 & (1 << 30)) != 0) {
                crate::replay::invalidate_direct_replace();
            }
            guarded(crate::replay::flush_delayed_enter);
        }
        let test_deferred = self
            .shared
            .deferred_replay
            .take()
            .filter(|event| event.matches_vk(vk));
        // E170: Chrome/Edge/Electron chỉ gọi `OnKeyDown` (không có pha test) ⇒ quyết định ở đây, TRƯỚC khi
        // `handle_key` chốt từ (sau đó không còn "đang soạn").
        let deferred = test_deferred
            .or_else(|| guarded_option(|| chromium_enter_defer(&self.shared, vk, lparam)));
        // Giữ reference trước khi `handle_key` nhận ownership Ref của callback;
        // nhánh deferred cần nó để commit dự phòng nếu edit session không chạy.
        let fallback_ctx = pic.ok().ok();
        let eaten = guarded(|| handle_key(&self.shared, fallback_ctx, vk, lparam));
        // CUAS đã đổi phím thành VK_PROCESSKEY vì pha test nhận nó: từ đã commit, giờ trả
        // phím gốc về cho app, xếp SAU kết quả composition (`replay.rs`).
        if let Some(event) = deferred {
            if deferred_key_disposition(eaten) == DeferredKey::Consumed {
                // R2-123: TIP đã ĂN phím (Tab hoàn tất/dự đoán, gõ tắt, Ctrl+Space
                // mở trợ lý, ↑/↓ của overlay) — không có "phím gốc" nào phải trả
                // cho app; replay ở đây chèn thêm Tab/Ctrl+Space thừa vào app CUAS.
                trace_key(&self.shared, "down", vk, "consumed");
                return Ok(true.into());
            }
            // Nếu lock/session đã fail sau test TRUE, vẫn đóng composition
            // trước khi replay; CUAS không còn đường nào tự trả phím gốc. Nếu chỉ
            // OnKeyDown giữ lại (Chromium, test_deferred == None) mà phải chốt bất
            // đồng bộ thì để phím đi thẳng, tránh replay vượt trước commit bất đồng bộ.
            let closed_sync = end_composition(&self.shared, fallback_ctx);
            if !closed_sync && test_deferred.is_none() {
                trace_key(&self.shared, "down", vk, "async-end");
                return Ok(false.into());
            }
            let ok = if event.is_late() {
                guarded(|| crate::replay::post_own_key(event))
            } else if event.is_delayed() {
                guarded(|| crate::replay::schedule_delayed_enter(event))
            } else {
                guarded(|| crate::replay::schedule(event))
            };
            // E241: chữ gõ sát sau phải chờ Qt giao Enter này cho ô nhập.
            if ok && vk == vkc::RETURN && focus_is_qt() {
                crate::replay::note_enter();
            }
            if ok {
                let tag = if event.is_delayed() {
                    "replayed-delayed"
                } else {
                    "replayed"
                };
                trace_key(&self.shared, "down", vk, tag);
            } else {
                trace_key(&self.shared, "down", vk, "target-closed");
            }
            return Ok(true.into());
        }
        trace_key(&self.shared, "down", vk, eaten_label(eaten));
        // E232: Enter đi thẳng tới ô chat Chromium (từ cuối đã chốt) cũng làm ô bỏ rồi trả con trỏ.
        if vk == vkc::RETURN
            && !eaten
            && self.shared.enter_just_now()
            && (focus_is_chromium() || focus_is_qt())
        {
            crate::replay::note_enter();
        }
        Ok(eaten.into())
    }

    fn OnKeyUp(&self, pic: Ref<'_, ITfContext>, wparam: WPARAM, _l: LPARAM) -> Result<BOOL> {
        if self
            .shared
            .deferred_replay
            .get()
            .is_some_and(|event| event.matches_vk(wparam.0 as u32))
        {
            self.shared.deferred_replay.set(None);
        }
        // Pha nào tới trước xử lý; `ModifierToggle` chỉ trả true một lần.
        trace_key(&self.shared, "up", wparam.0 as u32, "");
        guarded(|| handle_key_up(&self.shared, pic.ok().ok(), wparam.0 as u32));
        // F2 (audit v30): Notepad/Chrome/VS Code bỏ pha TEST ⇒ OnTestKeyUp
        // không fire — hook selection-check ở CẢ hai pha up (PENDING ghi đè
        // + SetTimer re-arm idempotent).
        let mods = active_modifiers();
        guarded(|| {
            maybe_schedule_selection_check(&self.shared, pic.ok().ok(), wparam.0 as u32, mods)
        });
        Ok(false.into())
    }

    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    fn OnPreservedKey(&self, pic: Ref<'_, ITfContext>, rguid: *const GUID) -> Result<BOOL> {
        if rguid.is_null() {
            return Ok(false.into());
        }
        // SAFETY: rguid do TSF cấp, đã kiểm non-null.
        let guid = unsafe { *rguid };
        // R2-133: Alt+1..3 của trợ lý — chỉ ăn khi popup đang hiện, không thì phím
        // tới app nguyên vẹn (Alt+1 của app…). R2-136: Alt+Space KHÔNG còn là phím
        // của TextVN (đụng menu cửa sổ, PowerToys Run, Copilot, ChatGPT).
        let suggestion = match guid {
            g if g == crate::guids::GUID_PRESERVED_ALT1 => Some(0),
            g if g == crate::guids::GUID_PRESERVED_ALT2 => Some(1),
            g if g == crate::guids::GUID_PRESERVED_ALT3 => Some(2),
            _ => None,
        };
        if let Some(index) = suggestion {
            // Phím chính TIP vừa trả lại cho app quay về đây ⇒ để yên (chống vòng lặp).
            if take_redelivered(0x31 + index as u32) {
                trace::event(self.shared.tid, format_args!("preserved redelivered-again"));
                return Ok(false.into());
            }
            let eaten = guarded(|| {
                if !self.shared.overlay.is_visible() {
                    return false;
                }
                crate::edit_session::apply_assist_index(&self.shared, pic.ok().ok(), index)
            });
            if !eaten {
                redeliver_alt_key(0x31 + index as u32);
            }
            trace::event(
                self.shared.tid,
                format_args!("preserved alt+{} {}", index + 1, eaten_label(eaten)),
            );
            return Ok(eaten.into());
        }
        // E258 (#522): Ctrl+Shift+F9 — gọi thẳng đường chuyển mã, không phụ thuộc lại `GetKeyState`
        // (TSF đã khớp đúng tổ hợp `TF_MOD_CONTROL | TF_MOD_SHIFT + VK_F9`), đồng thời báo session
        // hợp âm để lúc nhả Ctrl+Shift không bật/tắt Việt-Anh.
        if guid == crate::guids::GUID_PRESERVED_TRANSCODE {
            let eaten = guarded(|| handle_transcode_shortcut(&self.shared, pic.ok().ok()));
            trace::event(
                self.shared.tid,
                format_args!("preserved transcode {}", eaten_label(eaten)),
            );
            return Ok(eaten.into());
        }
        // E221 + MATH-3 + MATH-4: Ctrl+Alt+E/M/Space/V đi cùng đường với phím tới qua key sink.
        let chord = match guid {
            g if g == crate::guids::GUID_PRESERVED_EMOJI => Some(0x45),
            g if g == crate::guids::GUID_PRESERVED_MATH_MODE => Some(0x4D),
            g if g == crate::guids::GUID_PRESERVED_MATH_PALETTE => Some(0x20),
            g if g == crate::guids::GUID_PRESERVED_MATH_PASTE => Some(0x56),
            _ => None,
        };
        if let Some(vk) = chord {
            let eaten = guarded(|| handle_key(&self.shared, pic.ok().ok(), vk, LPARAM(0)));
            trace::event(
                self.shared.tid,
                format_args!("preserved shortcut {vk:#x} {}", eaten_label(eaten)),
            );
            return Ok(eaten.into());
        }
        if guid != crate::guids::GUID_PRESERVED_TOGGLE {
            return Ok(false.into());
        }
        // WIN-015: chỉ xử lý ở đây (không xử lý lại trong OnKeyDown → không toggle 2 lần).
        // Space của Ctrl+Shift+Space không tới key sink → báo session hợp âm (huỷ Ctrl+Shift đang chờ + mốc
        // debounce), nếu không nhả Ctrl/Shift sẽ toggle lần nữa (E131).
        session_note_toggle_chord(&self.shared);
        trace::event(self.shared.tid, format_args!("preserved toggle"));
        guarded(|| {
            toggle_vietnamese(&self.shared, pic.ok().ok());
            true
        });
        Ok(true.into())
    }
}

#[cfg(windows)]
thread_local! {
    /// R2-133: phím Alt TIP vừa trả lại cho app (vk + lúc trả).
    static REDELIVERED: Cell<Option<(u32, std::time::Instant)>> = const { Cell::new(None) };
}

/// Phím `vk` có phải chính phím TIP vừa trả lại (≤ 500 ms) không — có thì xoá dấu.
#[cfg(windows)]
fn take_redelivered(vk: u32) -> bool {
    REDELIVERED.with(|cell| match cell.get() {
        Some((v, at)) if v == vk && at.elapsed().as_millis() <= 500 => {
            cell.set(None);
            true
        }
        _ => false,
    })
}

/// R2-133: TSF luôn nuốt preserved key — đo thật: `OnPreservedKey` trả FALSE mà
/// phím vẫn không tới app. Alt+1..3 TextVN không dùng tới (không có popup) phải
/// tự trả lại: post `WM_SYSKEYDOWN`/`WM_SYSKEYUP` (bit 29 = Alt) vào cửa sổ đang
/// focus — app xử lý như phím thật (mnemonic, accelerator Alt+1 của app).
#[cfg(windows)]
fn redeliver_alt_key(vk: u32) {
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_SYSKEYDOWN, WM_SYSKEYUP};
    // SAFETY: gọi trên thread UI của app (callback preserved key).
    let target = unsafe { GetFocus() };
    if target.is_invalid() {
        return;
    }
    // SAFETY: MapVirtualKeyW chỉ tra bảng layout.
    let scan = unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_VSC) } as isize;
    let down = LPARAM(1 | (scan << 16) | (1 << 29));
    let up = LPARAM(1 | (scan << 16) | (1 << 29) | (0b11 << 30));
    REDELIVERED.with(|cell| cell.set(Some((vk, std::time::Instant::now()))));
    // SAFETY: post tới control của app trong cùng process; lỗi bỏ qua.
    unsafe {
        let _ = PostMessageW(Some(target), WM_SYSKEYDOWN, WPARAM(vk as usize), down);
        let _ = PostMessageW(Some(target), WM_SYSKEYUP, WPARAM(vk as usize), up);
    }
}

/// Đảo bật/tắt tiếng Việt: commit từ đang gõ, đổi ngay trong process, báo tray.
#[cfg(windows)]
fn toggle_vietnamese(shared: &TsfShared, ctx: Option<&ITfContext>) {
    end_composition(shared, ctx);
    shared.reset_engine();
    // Bấm đôi trong 250ms = MỘT lần bấm (khớp cửa sổ tray) — lần sau giữ state.
    let on = if crate::ipc_client::try_claim_hotkey_toggle() {
        shared.ipc.toggle_global()
    } else {
        shared.ipc.is_enabled()
    };
    trace::event(
        shared.tid,
        format_args!("toggle -> {}", if on { "VI" } else { "EN" }),
    );
}

#[cfg(windows)]
fn trace_key(shared: &TsfShared, phase: &str, vk: u32, result: &str) {
    if !trace::enabled() {
        return;
    }
    trace::event(
        shared.tid,
        format_args!(
            "{phase} {} {result} composing={}",
            trace::vk_label(vk),
            shared.is_composing()
        ),
    );
}

#[cfg(windows)]
fn eaten_label(eaten: bool) -> &'static str {
    if eaten {
        "eaten"
    } else {
        "pass"
    }
}

/// App IMM32 chạy qua CUAS (Notepad cổ điển, WinForms, Delphi…): khi pha test đóng
/// composition rồi trả "không ăn", kết quả composition tới cửa sổ SAU phím gốc
/// (Enter/Tab ra trước chữ — bắt được bằng test gõ thật). Với phím sẽ đóng composition
/// và đi tới app (Enter, Tab, điều hướng, Ctrl+…), pha test nhận phím; `OnKeyDown` commit
/// từ (lúc CUAS đang dịch phím) rồi trả phím gốc qua `replay.rs`. Alt/Win+… là
/// `WM_SYSKEYDOWN`/phím hệ thống — không giữ lại. App TSF-aware không bị ảnh hưởng.
#[cfg(windows)]
fn defer_to_key_down(
    shared: &TsfShared,
    ctx: Option<&ITfContext>,
    vk: u32,
    lparam: LPARAM,
) -> Option<crate::replay::DeferredReplay> {
    // E214: phím trơ không đóng composition ⇒ không có gì phải hoãn (hoãn = chốt từ + tắt bảng Trợ lý).
    if !shared.is_composing() || is_modifier_vk(vk) || textvn_session::assist::is_inert_key(vk) {
        return None;
    }
    let ctx = ctx?;
    // SAFETY: ctx hợp lệ trong callback của key sink.
    let transitory = unsafe { ctx.GetStatus() }
        .map(|st| st.dwStaticFlags & TF_SS_TRANSITORY != 0)
        .unwrap_or(false);
    if !transitory {
        return chromium_enter_defer(shared, vk, lparam);
    }
    let mods = active_modifiers();
    if mods & (MOD_ALT | MOD_SUPER) != 0 {
        return None;
    }
    let needs_replay = mods & MOD_CTRL != 0
        || matches!(
            KeyKind::classify(vk, translate_key(vk, lparam)),
            KeyKind::Enter | KeyKind::Tab | KeyKind::Other
        );
    needs_replay
        .then(|| crate::replay::prepare(vk, lparam))
        .flatten()
}

/// E170/E175: Enter / Shift+Enter / Ctrl+Enter khi đang soạn trong trình duyệt/Electron (Chromium).
/// Nếu TIP trả `FALSE` trực tiếp trong `OnKeyDown` sau khi chốt composition, `WM_KEYDOWN(VK_RETURN)` vẫn
/// mang trạng thái đang soạn (`isComposing=true` / `keyCode=229`) nên ô chat bỏ qua lần Enter đầu.
/// Shift/Ctrl+Enter dùng `HOPS = 3` (0 ms) để giữ modifier; Enter thường dùng timer 60 ms + cặp
/// `WM_KEYDOWN`/`WM_KEYUP` (`replay::schedule_delayed_enter`) vượt qua cửa sổ Mojo IPC + ProseMirror
/// `scheduleComposeEnd(20)`.
/// E219: xử lý phím gõ ngay sau Enter khi tới lượt trong hàng đợi (`replay.rs`). Trả `true` = bộ gõ đã dùng phím.
#[cfg(windows)]
pub(crate) fn handle_queued_key(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    vk: u32,
    lparam: LPARAM,
) -> bool {
    let eaten = guarded(|| handle_key(shared, Some(ctx), vk, lparam));
    trace_key(shared, "queued", vk, eaten_label(eaten));
    eaten
}

#[cfg(windows)]
fn chromium_enter_defer(
    shared: &TsfShared,
    vk: u32,
    lparam: LPARAM,
) -> Option<crate::replay::DeferredReplay> {
    if !shared.is_composing() || vk != vkc::RETURN {
        return None;
    }
    let mods = active_modifiers();
    // SAFETY: chỉ đọc HWND đang focus của thread này.
    if crate::replay::is_firefox(unsafe { GetFocus() }) {
        return crate::compose::firefox_enter_reposts(vk, mods)
            .then(|| crate::replay::prepare(vk, lparam))
            .flatten()
            .map(crate::replay::DeferredReplay::late);
    }
    match crate::compose::chromium_enter_mode(true, vk, mods, focus_is_chromium()) {
        crate::compose::ChromiumEnterMode::None => None,
        crate::compose::ChromiumEnterMode::Immediate => crate::replay::prepare(vk, lparam),
        crate::compose::ChromiumEnterMode::Delayed => {
            crate::replay::prepare(vk, lparam).map(|ev| ev.with_delayed(true))
        }
    }
}

/// E241: ô đang giữ bàn phím thuộc một ứng dụng Qt.
#[cfg(windows)]
fn focus_is_qt() -> bool {
    // SAFETY: chỉ đọc HWND đang focus của luồng này.
    crate::replay::is_qt(unsafe { GetFocus() })
}

/// E175: kiểm tra focus / root / tối đa 8 parent xem có thuộc lớp Chromium/Electron/WebView2 không
/// (MSIX/WebView2 có thể lồng `Chrome_WidgetWin_*` bên dưới `ApplicationFrameWindow`).
#[cfg(windows)]
fn focus_is_chromium() -> bool {
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetClassNameW, GetGUIThreadInfo, GetParent, GA_ROOT, GUITHREADINFO,
    };
    // SAFETY: chỉ đọc thông tin HWND của thread UI hiện tại.
    unsafe {
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(GetCurrentThreadId(), &mut info).is_err() || info.hwndFocus.0.is_null()
        {
            return false;
        }
        let matches_class = |hwnd: windows::Win32::Foundation::HWND| -> bool {
            if hwnd.0.is_null() {
                return false;
            }
            let mut buf = [0u16; 128];
            let n = GetClassNameW(hwnd, &mut buf);
            n > 0
                && crate::compose::is_chromium_window_class(&String::from_utf16_lossy(
                    &buf[..n as usize],
                ))
        };
        if matches_class(info.hwndFocus) || matches_class(GetAncestor(info.hwndFocus, GA_ROOT)) {
            return true;
        }
        let mut cur = info.hwndFocus;
        for _ in 0..8 {
            let Ok(parent) = GetParent(cur) else {
                break;
            };
            if parent.0.is_null() || parent == cur {
                break;
            }
            if matches_class(parent) {
                return true;
            }
            cur = parent;
        }
        false
    }
}

/// Nhả phím: phím chuyển Ctrl+Shift và Ctrl tap do session quyết; không bao giờ ăn phím.
#[cfg(windows)]
fn handle_key_up(shared: &Rc<TsfShared>, ctx: Option<&ITfContext>, vk: u32) -> bool {
    handle_key_up_drive(shared, ctx, vk);
    false
}

/// SF-17b-2: phím khi bảng Trợ lý của session đang hiện — luật phím MỘT nguồn (`overlay_action_for`); áp/đóng
/// do session (`AssistAction` trong edit session). `None` = phím đi tiếp như thường.
#[cfg(windows)]
fn handle_drive_overlay_key(
    shared: &Rc<TsfShared>,
    ctx: Option<&ITfContext>,
    vk: u32,
    mods: u32,
) -> Option<bool> {
    if is_modifier_vk(vk) {
        return None;
    }
    // E216: Ctrl+Shift+G gọi bảng chọn-sửa, không cần bảng đang hiện.
    if overlay_action_for(vk, mods, PopupKind::Live) == OverlayAction::Recall {
        let ctx = ctx?;
        if !shared.is_assist_enabled() {
            return None;
        }
        crate::edit_session::request_assist_action(
            shared,
            ctx,
            textvn_session::AssistAction::Recall,
        );
        return Some(true);
    }
    if !shared.overlay.is_visible() {
        return None;
    }
    let shown = shared
        .drive_assist
        .try_borrow()
        .ok()?
        .as_ref()
        .map(|a| (a.view.interactive, a.view.issues.len(), a.view.selected));
    let Some((interactive, count, selected)) = shown else {
        return handle_selection_overlay_key(shared, ctx, vk, mods);
    };
    let kind = if interactive {
        PopupKind::OnDemand
    } else {
        PopupKind::Live
    };
    let run = |action: textvn_session::AssistAction| -> bool {
        ctx.is_some_and(|ctx| crate::edit_session::request_assist_action(shared, ctx, action))
    };
    match overlay_action_for(vk, mods, kind) {
        OverlayAction::Suggestion(n) if n < count => {
            crate::edit_session::drive_hide_assist(shared);
            run(textvn_session::AssistAction::Select { index: n as u16 });
            Some(true)
        }
        OverlayAction::Apply if interactive => {
            crate::edit_session::drive_hide_assist(shared);
            run(textvn_session::AssistAction::Select {
                index: selected as u16,
            });
            Some(true)
        }
        OverlayAction::Next | OverlayAction::Previous if interactive => {
            // Chọn lỗi khác trong bảng chọn-sửa (Enter áp lỗi đang chọn).
            if let Ok(mut slot) = shared.drive_assist.try_borrow_mut() {
                if let Some(a) = slot.as_mut() {
                    let n = a.view.issues.len().max(1);
                    a.view.selected =
                        if matches!(overlay_action_for(vk, mods, kind), OverlayAction::Next) {
                            (a.view.selected + 1) % n
                        } else {
                            (a.view.selected + n - 1) % n
                        };
                    shared.overlay.set_view(&a.view);
                }
            }
            Some(true)
        }
        OverlayAction::Close => {
            crate::edit_session::drive_hide_assist(shared);
            run(textvn_session::AssistAction::Dismiss);
            Some(true)
        }
        OverlayAction::Keep => None,
        _ => {
            // Phím khác (gõ tiếp, điều hướng, chord) ⇒ đóng bảng rồi phím đi tiếp.
            crate::edit_session::drive_hide_assist(shared);
            run(textvn_session::AssistAction::Dismiss);
            None
        }
    }
}

/// E216: phím trên bảng của VÙNG BÔI ĐEN (bảng do adapter giữ, không phải session): Enter = "Sửa tất cả", ↑/↓ chọn
/// lỗi, Alt+1..3 áp một lỗi, Esc đóng mà app không nhận; phím khác đóng bảng rồi đi tiếp.
#[cfg(windows)]
fn handle_selection_overlay_key(
    shared: &Rc<TsfShared>,
    ctx: Option<&ITfContext>,
    vk: u32,
    mods: u32,
) -> Option<bool> {
    use crate::edit_session as es;
    let explicit = shared
        .assist
        .try_borrow()
        .ok()?
        .as_ref()
        .map(|a| a.on_demand)?;
    let kind = if explicit {
        PopupKind::OnDemand
    } else {
        PopupKind::Selection
    };
    match overlay_action_for(vk, mods, kind) {
        OverlayAction::Previous => es::select_assist_issue(shared, -1),
        OverlayAction::Next => es::select_assist_issue(shared, 1),
        OverlayAction::Apply => es::apply_sentence_fix_all(shared),
        OverlayAction::Suggestion(index) => {
            es::apply_assist_index(shared, ctx, index);
        }
        OverlayAction::Close => hide_assist_overlay(shared),
        OverlayAction::Keep => return None,
        _ => {
            hide_assist_overlay(shared);
            return None;
        }
    }
    Some(true)
}

/// SF-17a: key-up khi session điều khiển — Ctrl tap / Ctrl+Shift do session; lệnh đổi document áp trong
/// edit session đồng bộ (không xin được ⇒ bất đồng bộ). Không bao giờ ăn phím nhả.
#[cfg(windows)]
fn handle_key_up_drive(shared: &Rc<TsfShared>, ctx: Option<&ITfContext>, vk: u32) {
    let cmds = match shared.drive.try_borrow_mut() {
        Ok(mut d) => d
            .session
            .event(textvn_session::SessionEvent::KeyUp {
                vk,
                mods: active_modifiers(),
                now_ms: shared.now_ms(),
            })
            .into_vec(),
        Err(_) => return,
    };
    let applied = crate::drive::plan_from_commands(&cmds, shared.is_composing());
    // SF-17b: key-up có thể mang chữ mờ hoãn (R2-173 — session phát `Ghost` ở key-up) hoặc timer.
    let side = cmds.iter().any(|c| {
        matches!(
            c,
            textvn_session::SessionCommand::TimerStart { .. }
                | textvn_session::SessionCommand::TimerCancel { .. }
                | textvn_session::SessionCommand::Ghost { .. }
                | textvn_session::SessionCommand::AssistShow { .. }
                | textvn_session::SessionCommand::AssistHide
                | textvn_session::SessionCommand::EmojiInlineShow { .. }
                | textvn_session::SessionCommand::EmojiInlineHide
                | textvn_session::SessionCommand::EmojiOpenBrowser
                | textvn_session::SessionCommand::Ipc(_)
        )
    });
    if applied.plans.is_empty() && !side {
        if let Some(on) = applied.mode {
            shared.drive_set_mode(on);
        }
        return;
    }
    let Some(ctx) = ctx else {
        return;
    };
    let session: ITfEditSession =
        crate::edit_session::DriveApplySession::new(shared.clone(), ctx.clone(), cmds).into();
    let _ = crate::edit_session::request_sync_or_async(ctx, shared.tid, &session);
}

/// Vòng 30: key-up của phím selection (Shift/mũi tên/Home/End, không Ctrl)
/// lên lịch kiểm tra ngữ pháp vùng bôi đen — cần `Rc<TsfShared>` (PENDING giữ
/// Weak) nên gọi từ `OnTestKeyUp` có `shared: Rc`.
#[cfg(windows)]
pub(crate) fn maybe_schedule_selection_check(
    shared: &std::rc::Rc<TsfShared>,
    ctx: Option<&ITfContext>,
    vk: u32,
    mods: u32,
) -> bool {
    if let Some(ctx) = ctx {
        crate::selection_check::on_key_up(shared, Some(ctx), vk, mods);
    }
    false
}

/// Nhấn phím (key sink VÀ key trace sink): phím modifier tới session — máy trạng thái Ctrl+Shift / Ctrl tap DUY
/// NHẤT (R17/E131: ở app TSF-aware phím tắt đổi bố cục của Windows nuốt Shift trước key sink, chỉ key trace thấy).
/// E263 (#534): phím KHÔNG phải modifier vẫn huỷ trạng thái chờ của `ToggleState` qua
/// `observe_non_modifier_key_down` (không gửi `SessionEvent::KeyDown` tới engine để tránh xử lý đôi),
/// nên `Ctrl+Shift+<phím>` ở ô không có ngữ cảnh TSF (ô chỉ đọc, ngoài ô nhập trình duyệt) không vô tình bật/tắt VI/EN.
#[cfg(windows)]
fn observe_key_down(shared: &TsfShared, vk: u32, mods: u32) {
    if let Ok(mut guard) = shared.drive.try_borrow_mut() {
        let d = &mut *guard;
        if !is_modifier_vk(vk) {
            d.session.observe_non_modifier_key_down(vk);
            return;
        }
        d.session.event_into(
            textvn_session::SessionEvent::KeyDown {
                vk,
                ch: 0,
                mods,
                now_ms: shared.now_ms(),
            },
            &mut d.cmds,
        );
    }
}

/// Ctrl+Shift+Space (preserved key) đã chuyển chế độ: session nhận cùng hợp âm để huỷ Ctrl+Shift đang chờ và ghi mốc
/// debounce (lệnh trả về bỏ qua — chế độ đã đổi qua `toggle_vietnamese`; `vi_on` của session đồng bộ lại ở phím kế).
#[cfg(windows)]
fn session_note_toggle_chord(shared: &TsfShared) {
    if let Ok(mut guard) = shared.drive.try_borrow_mut() {
        let d = &mut *guard;
        d.session.event_into(
            textvn_session::SessionEvent::KeyDown {
                vk: textvn_session::toggle::VK_SPACE,
                ch: textvn_session::toggle::VK_SPACE,
                mods: textvn_session::toggle::MOD_CTRL | textvn_session::toggle::MOD_SHIFT,
                now_ms: shared.now_ms(),
            },
            &mut d.cmds,
        );
    }
}

/// E258 (#522) / E263 (#534): lớp dự phòng huỷ `ToggleState.armed` cho tổ hợp `Ctrl+Shift+<phím>`
/// không phải phím chuyển chế độ (như `Ctrl+Shift+F9` qua `OnPreservedKey`) mà không đụng engine.
#[cfg(windows)]
fn session_disarm_toggle_chord(shared: &TsfShared, vk: u32) {
    if let Ok(mut guard) = shared.drive.try_borrow_mut() {
        guard.session.observe_non_modifier_key_down(vk);
    }
}

/// Thấy MỌI phím trước khi TSF xử lý. Ở app TSF-aware (WordPad, Word…) phím chuyển bố cục
/// Ctrl+Shift của Windows nuốt Shift trước key sink (thấy bằng `TEXTVN_TSF_TRACE` trên
/// Windows thật) nên chỉ nơi này nhận ra lần bấm Ctrl+Shift. Chỉ quan sát, không ăn phím;
/// key sink vẫn cập nhật cùng máy trạng thái — ai thấy lần nhả trước thì chuyển, đúng một lần.
#[cfg(windows)]
#[implement(ITfKeyTraceEventSink)]
pub struct KeyTraceSink {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
}

#[cfg(windows)]
impl KeyTraceSink {
    pub fn new(shared: Rc<TsfShared>) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
        }
    }
}

#[cfg(windows)]
impl ITfKeyTraceEventSink_Impl for KeyTraceSink_Impl {
    fn OnKeyTraceDown(&self, wparam: WPARAM, lparam: LPARAM) -> Result<()> {
        let vk = wparam.0 as u32;
        trace_key(&self.shared, "ktrace", vk, "");
        guarded(|| {
            observe_key_down(&self.shared, vk, active_modifiers());
            // E260/E265: chỉ dịch phím khi đang giữ phím sau Enter hoặc ô vừa rời focus/IMC trong cửa sổ sau Enter.
            if crate::replay::should_track_unseen(&self.shared) {
                let plain = active_modifiers() & (MOD_CTRL | MOD_ALT | MOD_SUPER) == 0;
                let ch = plain
                    .then(|| char::from_u32(translate_key(vk, lparam)))
                    .flatten();
                crate::replay::key_pressed(&self.shared, vk, lparam, ch);
            }
            false
        });
        Ok(())
    }

    fn OnKeyTraceUp(&self, wparam: WPARAM, _lparam: LPARAM) -> Result<()> {
        let vk = wparam.0 as u32;
        trace_key(&self.shared, "ktrace-up", vk, "");
        guarded(|| handle_key_up(&self.shared, None, vk));
        Ok(())
    }
}

/// Mọi đường phím: panic không được thoát qua ranh giới COM (abort app).
#[cfg(windows)]
fn guarded(f: impl FnOnce() -> bool) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(false)
}

#[cfg(windows)]
fn guarded_option<T>(f: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .ok()
        .flatten()
}

/// R-3 + Q-3: phím này có **huỷ** state hoàn tác tự sửa cả câu không?
///
/// - `Ctrl+Z` (chord hoàn tác) ⇒ **không** huỷ (chính là phím áp hoàn tác).
/// - Phím **modifier** (Ctrl/Shift/Alt/Win/Caps) ⇒ **không** huỷ: modifier
///   **không sinh ký tự**; nếu huỷ ở đây thì lần nhấn Ctrl đã xoá state ⇒
///   `Ctrl+Z` ngay sau đó **không bao giờ** hoàn tác được (Q-3 — lệch parity
///   Linux/macOS vốn `return` **trước** khi clear).
/// - Phím **sinh ký tự** ⇒ **huỷ** (gõ tiếp ⇒ không xoá nhầm chữ vừa gõ).
///
/// Luật MỘT nguồn: `textvn_session::assist::undo_key` (SF-5, dùng chung IBus/Fcitx5/macOS).
#[cfg(windows)]
fn clears_assist_undo(vk: u32, mods: u32) -> bool {
    textvn_session::assist::undo_key(vk, mods, false) == textvn_session::assist::UndoKey::Clear
}

/// Cập nhật state hoàn tác khi 1 phím tới (R-3 · Q-3) — tách riêng để **test
/// được** mà không cần dựng TSF.
#[cfg(windows)]
fn update_assist_undo_state(shared: &TsfShared, vk: u32, mods: u32) {
    if clears_assist_undo(vk, mods) {
        shared.clear_assist_undo();
    }
}

/// E258 (#522): điểm vào duy nhất cho `Ctrl+Shift+F9` (từ cả `OnPreservedKey` lẫn `handle_key`).
/// S3: luôn kiểm `focus_is_password_edit()` ĐẦU TIÊN trước cả nhánh CUAS (`WM_GETTEXT`); khi `ctx`
/// là `None` hoặc `RequestEditSession` thất bại (chưa kiểm được `InputScope`) thì KHÔNG dùng
/// control-message `WM_GETTEXT` mà chỉ dùng dự phòng UIA (có kiểm `CurrentIsPassword == false` và
/// xác nhận ô sửa được).
#[cfg(windows)]
fn handle_transcode_shortcut(shared: &Rc<TsfShared>, ctx: Option<&ITfContext>) -> bool {
    // E258 (#522): luôn huỷ `ToggleState.armed` TRƯỚC mọi nhánh thoát sớm (kể cả ô mật khẩu và
    // phím lặp khi luồng UIA/DirectSelection đang chạy) để lúc nhả Ctrl+Shift không đổi VI->EN.
    session_disarm_toggle_chord(shared, crate::assist::VK_F9);
    if crate::edit_session::focus_is_password_edit() {
        return false;
    }
    // E258 (#522): giữ `Ctrl+Shift+F9` sẽ khiến TSF gọi lặp `OnPreservedKey` (không có `lparam`
    // bit 30). Nếu lượt chuyển mã UIA đang chạy hoặc đang chờ nhả `Ctrl+Shift` để giao, nuốt phím
    // lặp ngay và KHÔNG gọi `invalidate_direct_replace()` để tránh tự huỷ kết quả đang chờ.
    if crate::selection_check::is_uia_transcode_in_flight()
        || crate::replay::has_pending_direct_selection()
    {
        return true;
    }
    crate::replay::invalidate_direct_replace();
    if !shared.is_composing() {
        shared.sync_config();
    }
    if let Some(ctx) = ctx {
        end_composition(shared, Some(ctx));
        // R2-139: app CUAS (Notepad++, ô EDIT/WinForms/Delphi) — text store
        // không chứa vùng chọn ⇒ đọc/thay thẳng qua control (đã qua chốt ES_PASSWORD ở trên).
        if crate::cuas::is_transitory(ctx) {
            let handled = crate::cuas::schedule_selection_convert(shared.tid, ctx, |text| {
                shared
                    .thread
                    .try_borrow()
                    .ok()
                    .and_then(|thread| thread.engine.convert_selection(text))
            });
            if handled {
                shared.reset_engine();
                return true;
            }
        } else if crate::selection_check::request_transcode(shared, ctx) {
            return true;
        }
    }
    crate::selection_check::spawn_uia_transcode_fallback_from_focus(shared)
}

/// Xử lý 1 phím, trả `eaten`. Mọi nhánh lỗi → `false` (phím tới app nguyên vẹn).
#[cfg(windows)]
fn handle_key(shared: &Rc<TsfShared>, ctx: Option<&ITfContext>, vk: u32, lparam: LPARAM) -> bool {
    let _slow = trace::slow_scope(shared.tid, "key");
    handle_key_inner(shared, ctx, vk, lparam)
}

#[cfg(windows)]
fn handle_key_inner(
    shared: &Rc<TsfShared>,
    ctx: Option<&ITfContext>,
    vk: u32,
    lparam: LPARAM,
) -> bool {
    let mods = active_modifiers();
    observe_key_down(shared, vk, mods);

    // R-3 (undo destructive): trạng thái hoàn tác tự sửa cả câu chỉ sống cho
    // **phím kế tiếp**. Gõ tiếp (bất kỳ phím nào khác Ctrl+Z) ⇒ huỷ state, để
    // Ctrl+Z sau đó KHÔNG xoá nhầm cả chữ vừa gõ và không ăn Ctrl+Z của app.
    // (macOS đã làm đúng như vậy — giữ hành vi giống nhau cho 3 OS.)
    //
    // Q-3: chỉ phím **sinh ký tự** mới huỷ state; phím modifier (Ctrl/Shift/…)
    // bị bỏ qua, nếu không thì nhấn Ctrl đã xoá state ⇒ undo A3 chết.
    // E105: Caps Lock không làm mất Ctrl+Z (luật chung `undo_key`).
    let is_assist_undo_chord =
        textvn_session::assist::undo_key(vk, mods, false) == textvn_session::assist::UndoKey::Undo;
    update_assist_undo_state(shared, vk, mods);
    if !is_modifier_vk(vk) {
        // E231: dự phòng khi Windows không báo con trỏ đã dời: phím này thuộc chỗ mới, từ cũ ở lại chỗ cũ.
        crate::click_away::settle(shared);
        crate::selection_check::cancel_pending();
        // R2-134: chữ mờ chỉ sống tới phím kế tiếp (phím gõ vẽ lại nếu còn gợi ý).
        // R2-173: phím mới huỷ lượt vẽ hoãn tới key-up của phím trước (gõ nhanh chồng phím).
        shared.ghost_on_key_up.set(None);
        shared.ghost.hide();
    }

    // E214: phím trơ (âm lượng, media, F13..F24, 0xE8, Fn) không đổi chữ ⇒ đi thẳng tới app: không chốt từ đang soạn,
    // không đóng bảng Trợ lý.
    if textvn_session::assist::is_inert_key(vk) {
        return false;
    }

    // AS-030/AS-031 (Mode 1 + A2): phím của overlay (↑/↓, Enter, Alt+1..3, Esc,
    // Ctrl+Shift+G). Bản đồ phím là hàm THUẦN `assist::overlay_action`; mọi lời
    // gọi TSF nằm trong edit session, không trong window proc của panel.
    if let Some(decided) = handle_drive_overlay_key(shared, ctx, vk, mods) {
        return decided;
    }

    if is_modifier_vk(vk) {
        // SF-17a/E131: key-down modifier đã tới session ở `observe_key_down` (đầu hàm) — không đổi document.
        return false;
    }

    // AS-050: Hoàn tác tự sửa cả câu nếu người dùng bấm Ctrl+Z trong vòng 5 giây.
    // R-3: chỉ nuốt phím khi hoàn tác **thực sự áp dụng** được; nếu không (hết
    // hạn / không xin được edit session / vùng cần xoá không còn là của ta) ⇒
    // phím tới app ⇒ Ctrl+Z của app vẫn hoạt động bình thường.
    if is_assist_undo_chord {
        if let Some(ctx) = ctx {
            if crate::edit_session::apply_assist_undo(shared, ctx)
                || crate::edit_session::undo_drive_fix(shared, ctx)
            {
                return true;
            }
        }
    }

    // OP-007 (P5) + E258 (#522): Ctrl+Shift+F9 — chuyển mã / sửa chữ lỗi font vùng bôi đen.
    // Bỏ qua auto-repeat (bit 30) khi người dùng giữ phím F9 để không huỷ lượt đang chạy.
    if crate::assist::is_transcode_chord(vk, mods) {
        session_disarm_toggle_chord(shared, crate::assist::VK_F9);
        if (lparam.0 & (1 << 30)) != 0 {
            return true;
        }
        if handle_transcode_shortcut(shared, ctx) {
            return true;
        }
    }

    // SEL-3a (P0-9 §3): Ctrl+Shift+F7 — kiểm tra & sửa chính tả/ngữ pháp toàn bộ vùng bôi đen
    // (cả bôi bằng chuột lẫn bàn phím, không giới hạn 256 ký tự).
    if crate::assist::is_selection_check_chord(vk, mods) && shared.is_assist_enabled() {
        if let Some(ctx) = ctx {
            end_composition(shared, Some(ctx));
            if crate::cuas::is_transitory(ctx) {
                let auto_cap = shared
                    .thread
                    .try_borrow()
                    .map(|t| t.auto_capitalize())
                    .unwrap_or(true);
                let handled =
                    crate::cuas::schedule_selection_convert(shared.tid, ctx, move |text| {
                        crate::assist::fix_document_selection_text(text, auto_cap, Vec::new())
                    });
                if handled {
                    shared.reset_engine();
                    return true;
                }
            } else if crate::selection_check::request_selection_check(shared, ctx) {
                return true;
            }
        }
    }

    // P11/E62: Ctrl+Shift+M bật/tắt nhanh Math & Science; Ctrl+Alt+M xoay vòng định dạng công thức.
    // P12: Ctrl+Alt+E mở/đóng Bảng Emoji nhẹ (tìm kiếm không mất focus app).
    let mods_no_caps = mods & !MOD_CAPS;
    if vk == 0x45 && mods_no_caps == (MOD_CTRL | MOD_ALT) {
        shared.dead_key_armed.set(false);
        end_composition(shared, ctx);
        shared.reset_engine();
        open_emoji_picker(shared, ctx);
        return true;
    }
    if shared.emoji_picker.is_visible() {
        // Phím tắt hệ thống (Alt+Tab, Ctrl+C, Win+D...): đóng bảng Emoji và nhả phím cho OS/app.
        if (mods & (MOD_CTRL | MOD_ALT | MOD_SUPER)) != 0 {
            shared.emoji_picker.hide();
            if let Ok(mut slot) = shared.emoji_ctx.try_borrow_mut() {
                *slot = None;
            }
            return false;
        }
        let ch_opt = char::from_u32(translate_key(vk, lparam)).filter(|c| !c.is_control());
        let shift = (mods & MOD_SHIFT) != 0;
        match shared.emoji_picker.handle_key(vk, ch_opt, shift) {
            crate::emoji_picker::PickerKeyAction::Redraw => {}
            crate::emoji_picker::PickerKeyAction::Reload => {
                let (q, cat) = shared.emoji_picker.query_and_category();
                let items = shared
                    .thread
                    .try_borrow()
                    .map(|t| t.engine.emoji_search(&q, cat, 120))
                    .unwrap_or_default();
                shared.emoji_picker.set_items_and_redraw(items);
            }
            crate::emoji_picker::PickerKeyAction::Commit(glyph) => {
                commit_emoji_glyph(shared, ctx, &glyph);
            }
            crate::emoji_picker::PickerKeyAction::Close => {
                if let Ok(mut slot) = shared.emoji_ctx.try_borrow_mut() {
                    *slot = None;
                }
            }
        }
        return true;
    }
    // MATH-2 (G22): tra cứu phím tắt Math từ một nguồn trong session (`config.math.hotkeys[]`) —
    // giữ chạy được cả khi không có ô văn bản hoặc cả tiếng Việt lẫn Math đang tắt.
    // Chỉ dùng fallback mặc định khi borrow `drive` bận; nếu user remap/xoá hotkey thì tôn trọng config.
    let math_action = match shared.drive.try_borrow() {
        Ok(d) => d
            .session
            .math_hotkey_action(vk, mods)
            .map(std::string::ToString::to_string),
        Err(_) => {
            if vk == 0x4D && mods_no_caps == (MOD_CTRL | MOD_SHIFT) {
                Some("toggle_sticky".to_string())
            } else if vk == 0x4D && mods_no_caps == (MOD_CTRL | MOD_ALT) {
                Some("cycle_mode".to_string())
            } else {
                None
            }
        }
    };
    match math_action.as_deref() {
        Some("toggle_sticky" | "toggle_math") => {
            shared.dead_key_armed.set(false);
            end_composition(shared, ctx);
            shared.reset_engine();
            crate::ipc_client::send_command_async(textvn_ipc::Message::ToggleMath);
            return true;
        }
        Some("cycle_mode") => {
            shared.dead_key_armed.set(false);
            end_composition(shared, ctx);
            shared.reset_engine();
            crate::ipc_client::send_command_async(textvn_ipc::Message::CycleMathMode);
            return true;
        }
        _ => {}
    }

    let is_math_palette = math_action.as_deref() == Some("palette");
    let is_math_smart_paste = math_action.as_deref() == Some("smart_paste");
    let math_palette_open = shared
        .drive
        .try_borrow()
        .map(|d| d.session.math_palette_open())
        .unwrap_or(false);

    // Reload config xóa từ trong engine → chỉ làm ở ranh giới từ (đặt trước kiểm tra AltGr để đọc cờ mới).
    if !shared.is_composing() && !math_palette_open {
        shared.sync_config();
    }

    // Chord hệ thống (B6), phím do phần mềm bơm vào (VK_PACKET) hoặc IME khác đã
    // xử lý: commit từ đang gõ rồi để app nhận phím.
    // Ngoại lệ:
    // - Ctrl+Space được giữ lại cho Text Prediction & Text Correct.
    // - AltGr (Ctrl+Alt+<phím in được>) được giữ lại khi Math & Science + AltGr bật.
    // - Ctrl+Alt+Space (Quick Math Palette), Ctrl+Alt+V (Smart Paste) và mọi phím khi palette mở đi qua session.
    let is_ctrl_space = vk == 0x20 && mods_no_caps == MOD_CTRL;
    let is_math_altgr = (mods_no_caps == (MOD_CTRL | MOD_ALT)
        || mods_no_caps == (MOD_CTRL | MOD_ALT | MOD_SHIFT))
        && shared
            .thread
            .try_borrow()
            .map(|t| t.math_enabled() && t.math_altgr_enabled())
            .unwrap_or(false);
    if !math_palette_open
        && ((mods & (MOD_CTRL | MOD_ALT | MOD_SUPER) != 0
            && !is_ctrl_space
            && !is_math_altgr
            && !is_math_palette
            && !is_math_smart_paste)
            || vk == vkc::PACKET
            || vk == vkc::PROCESSKEY)
    {
        shared.dead_key_armed.set(false);
        end_composition(shared, ctx);
        shared.reset_engine();
        return false;
    }

    if !is_math_palette
        && !is_math_smart_paste
        && !math_palette_open
        && shared.engine_mode().is_none()
    {
        shared.dead_key_armed.set(false);
        end_composition(shared, ctx);
        shared.reset_engine();
        return false;
    }

    let ch = if is_math_altgr {
        let direct = translate_key(vk, lparam);
        if direct != 0 {
            direct
        } else {
            translate_key_base(vk, lparam)
        }
    } else {
        translate_key(vk, lparam)
    };
    let key = KeyKind::classify_with_mods(vk, ch, mods);
    if trace::enabled() && !shared.is_composing() && key.needs_session_when_idle() {
        trace_context_signals(shared, ctx);
    }
    // R2-159 / R2-161 / E49: focus đang ở control KHÔNG nhập văn bản, terminal/X11 do hook sở hữu,
    // hoặc TSF context rỗng/disabled/chỉ đọc → không mở composition; phím tới app nguyên vẹn.
    // Mở composition ở đó làm TSF/MSCTFIME UI vẽ khung `CiceroUIWndFrame` ở (0,0).
    if !shared.is_composing() && key.needs_session_when_idle() {
        // R2-161: terminal do hook sở hữu theo exe (MobaXterm, MoTTY, PuTTY…) không có composition inline → nhường.
        if shared.hook_owned.get() {
            // SF-SO: ô do hook sở hữu — năng lực OS, phím không tới session.
            if trace::enabled() {
                trace::event(shared.tid, format_args!("skip hook-owned app"));
            }
            shared.dead_key_armed.set(false);
            shared.reset_engine();
            return false;
        }
        let (class, root) = focus_window_classes();
        let ctx_blocked = context_blocks_typing(ctx);
        if crate::compose::should_yield_when_idle(
            false,
            class.as_deref(),
            root.as_deref(),
            ctx_blocked,
        ) {
            // SF-SO: focus không phải ô nhập văn bản — năng lực OS, phím không tới session.
            if trace::enabled() {
                // S2/G8: chỉ ghi tên lớp cửa sổ và cờ context (không bao giờ ghi nội dung gõ).
                trace::event(
                    shared.tid,
                    format_args!(
                        "skip non-text focus class={} root={} ctx_blocked={ctx_blocked}",
                        class.as_deref().unwrap_or(""),
                        root.as_deref().unwrap_or("")
                    ),
                );
            }
            shared.dead_key_armed.set(false);
            shared.reset_engine();
            return false;
        }
    }
    let Some(ctx) = ctx else {
        return false;
    };
    let result = Rc::new(Cell::new(None));
    // SF-17a: session điều khiển — truyền `ch` đã dịch (gồm cả AltGr `translate_key_base`, tránh dịch 2 lần).
    let session: ITfEditSession = crate::edit_session::DriveKeySession::new(
        shared.clone(),
        ctx.clone(),
        vk,
        ch,
        mods,
        result.clone(),
    )
    .into();
    // SAFETY: ctx hợp lệ; session đồng bộ để biết `eaten` trước khi trả lời TSF.
    trace::hand_over();
    let hr = unsafe { ctx.RequestEditSession(shared.tid, &session, TF_ES_SYNC | TF_ES_READWRITE) };
    trace::take_over();
    match (hr, result.get()) {
        (Ok(code), Some(eaten)) if code.is_ok() => eaten,
        // Không được cấp lock đồng bộ: engine chưa thấy phím → không lệch buffer.
        _ => false,
    }
}

/// Kết thúc composition đang mở (nếu có) — ưu tiên đồng bộ để app nhận phím sau
/// khi text đã commit (B2); không được thì xin session bất đồng bộ.
/// Trả `true` nếu không có composition mở hoặc đã đóng **đồng bộ**.
#[cfg(windows)]
pub fn end_composition(shared: &TsfShared, fallback_ctx: Option<&ITfContext>) -> bool {
    shared.dead_key_armed.set(false);
    hide_assist_overlay(shared);
    shared.ghost.hide();
    let Some(comp) = shared.take_composition() else {
        return true;
    };
    // SAFETY: composition thuộc TIP; context lấy từ chính range của nó.
    let closed_sync = unsafe {
        let ctx = comp
            .GetRange()
            .and_then(|r| r.GetContext())
            .ok()
            .or_else(|| fallback_ctx.cloned());
        if let Some(ctx) = ctx {
            let session: ITfEditSession = EndCompositionSession::new(comp).into();
            let sync = ctx.RequestEditSession(shared.tid, &session, TF_ES_SYNC | TF_ES_READWRITE);
            if matches!(sync, Ok(code) if code.is_ok()) {
                true
            } else {
                let _ = ctx.RequestEditSession(
                    shared.tid,
                    &session,
                    TF_ES_ASYNCDONTCARE | TF_ES_READWRITE,
                );
                false
            }
        } else {
            false
        }
    };
    shared.reset_engine();
    closed_sync
}

/// Giá trị compartment kiểu số của một `ITfCompartmentMgr` (`None` = không đọc được / chưa đặt).
#[cfg(windows)]
fn compartment_i32(mgr: &ITfCompartmentMgr, guid: &GUID) -> Option<i32> {
    use windows::Win32::System::Variant::{VariantClear, VT_BOOL, VT_I4};
    // SAFETY: đọc compartment của context trong callback key sink; VARIANT được VariantClear.
    unsafe {
        let compartment = mgr.GetCompartment(guid).ok()?;
        let mut var = compartment.GetValue().ok()?;
        let vt = var.Anonymous.Anonymous.vt;
        let out = if vt == VT_I4 {
            Some(var.Anonymous.Anonymous.Anonymous.lVal)
        } else if vt == VT_BOOL {
            Some(i32::from(
                var.Anonymous.Anonymous.Anonymous.boolVal.as_bool(),
            ))
        } else {
            None
        };
        let _ = VariantClear(&mut var);
        out
    }
}

/// Đọc trạng thái static/dynamic và 2 compartment chặn gõ từ `ITfContext` (dùng chung cho gate + trace).
#[cfg(windows)]
fn read_context_signals(ctx: &ITfContext) -> (u32, u32, Option<i32>, Option<i32>) {
    // SAFETY: ctx hợp lệ trong callback key sink.
    let (stat, dynamic) = unsafe { ctx.GetStatus() }
        .map(|st| (st.dwStaticFlags, st.dwDynamicFlags))
        .unwrap_or((0, 0));
    let ctx_mgr = ctx.cast::<ITfCompartmentMgr>().ok();
    let disabled = ctx_mgr
        .as_ref()
        .and_then(|m| compartment_i32(m, &GUID_COMPARTMENT_KEYBOARD_DISABLED));
    let empty = ctx_mgr
        .as_ref()
        .and_then(|m| compartment_i32(m, &GUID_COMPARTMENT_EMPTYCONTEXT));
    (stat, dynamic, disabled, empty)
}

/// E49: context rỗng, bàn phím bị vô hiệu hóa hoặc chỉ đọc → không mở composition mới.
#[cfg(windows)]
pub(crate) fn context_blocks_typing(ctx: Option<&ITfContext>) -> bool {
    ctx.is_some_and(|c| {
        let (_, dynamic, disabled, empty) = read_context_signals(c);
        crate::compose::is_context_disabled_or_empty(disabled, empty, dynamic, TF_SD_READONLY)
    })
}

/// Chẩn đoán (chỉ khi `TEXTVN_TSF_TRACE` bật; S2: không ghi nội dung gõ): tín hiệu của context +
/// lớp cửa sổ focus tại phím chữ đầu tiên của một từ — để tìm dấu hiệu phân biệt "ô nhập thật" với
/// "chỗ không nhập được" (thanh tác vụ, terminal MobaXterm) khi TSF vẫn đưa context cho TIP.
#[cfg(windows)]
fn trace_context_signals(shared: &TsfShared, ctx: Option<&ITfContext>) {
    let class = focus_window_class().unwrap_or_default();
    let Some(ctx) = ctx else {
        trace::event(shared.tid, format_args!("ctx none class={class}"));
        return;
    };
    let (stat, dynamic, disabled, empty) = read_context_signals(ctx);
    trace::event(
        shared.tid,
        format_args!(
            "ctx class={class} static={stat:#x} dynamic={dynamic:#x} kbd_disabled={disabled:?} empty_ctx={empty:?}"
        ),
    );
}

/// Tên lớp cửa sổ đang giữ focus bàn phím của thread UI hiện tại và lớp của cửa sổ GỐC chứa nó
/// (`None` = không đọc được / không có focus — khi đó coi là ô nhập như trước đây).
#[cfg(windows)]
fn focus_window_classes() -> (Option<String>, Option<String>) {
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetClassNameW, GetGUIThreadInfo, GA_ROOT, GUITHREADINFO,
    };
    // SAFETY: chỉ đọc trạng thái GUI của thread hiện tại; buffer cục bộ đủ lớn.
    unsafe {
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(GetCurrentThreadId(), &mut info).is_err() || info.hwndFocus.0.is_null()
        {
            return (None, None);
        }
        let class_of = |hwnd: windows::Win32::Foundation::HWND| -> Option<String> {
            if hwnd.0.is_null() {
                return None;
            }
            let mut buf = [0u16; 128];
            let n = GetClassNameW(hwnd, &mut buf);
            (n > 0).then(|| String::from_utf16_lossy(&buf[..n as usize]))
        };
        (
            class_of(info.hwndFocus),
            class_of(GetAncestor(info.hwndFocus, GA_ROOT)),
        )
    }
}

#[cfg(windows)]
fn focus_window_class() -> Option<String> {
    focus_window_classes().0
}

#[cfg(windows)]
fn active_modifiers() -> u32 {
    let down = |vk: VIRTUAL_KEY| {
        // SAFETY: GetKeyState đọc trạng thái phím của message queue thread hiện tại.
        (unsafe { GetKeyState(vk.0 as i32) } as u16 & 0x8000) != 0
    };
    let mut mods = 0u32;
    if down(VK_SHIFT) {
        mods |= MOD_SHIFT;
    }
    if down(VK_CONTROL) {
        mods |= MOD_CTRL;
    }
    if down(VK_MENU) {
        mods |= MOD_ALT;
    }
    if down(VK_LWIN) || down(VK_RWIN) {
        mods |= MOD_SUPER;
    }
    // Caps Lock đang bật (bit toggle): engine coi phím dấu Telex viết hoa là phím dấu.
    // SAFETY: như trên.
    if (unsafe { GetKeyState(VK_CAPITAL.0 as i32) } & 1) != 0 {
        mods |= MOD_CAPS;
    }
    mods
}

/// VK → ký tự theo layout bàn phím hiện hành của thread (hỗ trợ layout khác US).
/// `wFlags = 0x4` (Win10 1607+): KHÔNG đổi trạng thái dead-key của app. Trả 0 khi
/// phím không sinh đúng một ký tự (bản cũ trả `vk` → Delete thành '.', F1 thành 'p').
#[cfg(windows)]
fn translate_key(vk: u32, lparam: LPARAM) -> u32 {
    const TOUNICODE_NO_STATE_CHANGE: u32 = 0x4;
    let raw = lparam.0 as u32;
    let mut scan = (raw >> 16) & 0xFF;
    if raw & (1 << 24) != 0 {
        scan |= 0xE000;
    }
    let mut state = [0u8; 256];
    let mut buf = [0u16; 8];
    // SAFETY: buffer cố định trên stack; layout của chính thread UI.
    let n = unsafe {
        if GetKeyboardState(&mut state).is_err() {
            return 0;
        }
        ToUnicodeEx(
            vk,
            scan,
            &state,
            &mut buf,
            TOUNICODE_NO_STATE_CHANGE,
            Some(GetKeyboardLayout(0)),
        )
    };
    match n {
        1 => u32::from(buf[0]),
        // Ký tự ngoài BMP (cặp surrogate); hai ký tự rời (ligature) → không nhận.
        2 if (0xD800..0xDC00).contains(&buf[0]) => char::decode_utf16(buf[..2].iter().copied())
            .next()
            .and_then(|r| r.ok())
            .map_or(0, u32::from),
        _ => 0,
    }
}

/// Dịch phím bỏ qua trạng thái Ctrl/Alt (dùng cho AltGr `Ctrl+Alt+<phím>` trên layout US-QWERTY
/// nơi `ToUnicodeEx` trả 0 khi Ctrl+Alt đang giữ). Giữ nguyên Shift/CapsLock và layout hiện hành.
#[cfg(windows)]
fn translate_key_base(vk: u32, lparam: LPARAM) -> u32 {
    const TOUNICODE_NO_STATE_CHANGE: u32 = 0x4;
    let raw = lparam.0 as u32;
    let mut scan = (raw >> 16) & 0xFF;
    if raw & (1 << 24) != 0 {
        scan |= 0xE000;
    }
    let mut state = [0u8; 256];
    let mut buf = [0u16; 8];
    // SAFETY: buffer cố định trên stack; layout của chính thread UI.
    let n = unsafe {
        if GetKeyboardState(&mut state).is_err() {
            return 0;
        }
        for k in [0x11usize, 0x12, 0xA2, 0xA3, 0xA4, 0xA5] {
            state[k] = 0;
        }
        ToUnicodeEx(
            vk,
            scan,
            &state,
            &mut buf,
            TOUNICODE_NO_STATE_CHANGE,
            Some(GetKeyboardLayout(0)),
        )
    };
    match n {
        1 => u32::from(buf[0]),
        _ => 0,
    }
}

/// Phím CUAS được giữ lại ở `OnTestKeyDown` (app IMM32: Notepad++, WinForms…) xử lý thế nào ở
/// `OnKeyDown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeferredKey {
    /// TIP đã ăn phím (Tab hoàn tất/dự đoán, gõ tắt, Ctrl+Space mở trợ lý, ↑/↓ overlay): không có
    /// "phím gốc" nào phải trả cho app.
    Consumed,
    /// Phím đi qua: đóng composition rồi trả phím gốc cho app (`replay.rs`).
    Replay,
}

/// R2-123: replay phím đã bị TIP ăn từng chèn THÊM một Tab/Ctrl+Space thừa vào app CUAS.
pub(crate) fn deferred_key_disposition(eaten: bool) -> DeferredKey {
    if eaten {
        DeferredKey::Consumed
    } else {
        DeferredKey::Replay
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// R2-123: phím TIP đã ăn KHÔNG được replay cho app CUAS (Tab/Ctrl+Space thừa); phím đi qua
    /// thì trả lại đúng một lần.
    #[test]
    fn r2_123_phim_tip_da_an_khong_replay_cho_app_cuas() {
        assert_eq!(deferred_key_disposition(true), DeferredKey::Consumed);
        assert_eq!(deferred_key_disposition(false), DeferredKey::Replay);
    }

    /// Q-3 (MAJOR): nhấn **Ctrl** (modifier) KHÔNG được huỷ state hoàn tác.
    ///
    /// Lỗi cũ: `handle_key` clear state **trước** khi kiểm `is_modifier_vk` ⇒
    /// nhấn Ctrl đã xoá state ⇒ `Ctrl+Z` ngay sau đó **không bao giờ** hoàn
    /// tác được (undo A3 chết). Linux/macOS `return` trước khi clear ⇒ lệch
    /// parity.
    #[test]
    fn q3_ctrl_roi_z_trong_5s_thi_undo_van_ap_dung() {
        let client = crate::ipc_client::IpcClient::global("test_assist_undo_chord.exe");
        let thread = crate::ThreadState::new("test_assist_undo_chord.exe", 0).unwrap();
        let shared = TsfShared::new(3, client, thread);
        *shared.assist_undo.try_borrow_mut().unwrap() = Some(crate::assist::AssistUndoState::new(
            "hôm nay tôi tôi đi học .".to_string(),
            "Hôm nay tôi đi học.".to_string(),
            19,
            2,
        ));

        // Nhấn Ctrl (modifier — không sinh ký tự) ⇒ state phải còn.
        update_assist_undo_state(&shared, vkc::CONTROL, MOD_CTRL);
        assert!(
            shared.assist_undo.try_borrow().unwrap().is_some(),
            "phím modifier KHÔNG được huỷ state hoàn tác (Q-3)"
        );

        // Nhấn Z kèm Ctrl (chord hoàn tác) ⇒ state phải còn để undo áp dụng.
        update_assist_undo_state(&shared, 0x5A, MOD_CTRL);
        assert!(
            shared.assist_undo.try_borrow().unwrap().is_some(),
            "chord Ctrl+Z KHÔNG được huỷ state hoàn tác"
        );

        // Gõ tiếp (phím sinh ký tự) ⇒ state bị huỷ (không xoá nhầm chữ vừa gõ).
        update_assist_undo_state(&shared, 0x41, 0);
        assert!(
            shared.assist_undo.try_borrow().unwrap().is_none(),
            "phím sinh ký tự phải huỷ state hoàn tác (R-3)"
        );
    }

    /// Bảng quyết định: chỉ phím **sinh ký tự** mới huỷ state hoàn tác.
    #[test]
    fn q3_bang_quyet_dinh_huy_state_hoan_tac() {
        // Modifier (Ctrl/Shift/Alt/Win/Caps + các phím chức năng tương ứng).
        assert!(!clears_assist_undo(vkc::CONTROL, MOD_CTRL));
        assert!(!clears_assist_undo(vkc::SHIFT, MOD_SHIFT));
        assert!(!clears_assist_undo(vkc::MENU, MOD_ALT));
        assert!(!clears_assist_undo(vkc::LWIN, MOD_SUPER));
        assert!(!clears_assist_undo(vkc::CAPITAL, MOD_CAPS));
        // Chord hoàn tác (kể cả khi bật Caps Lock — E105).
        assert!(!clears_assist_undo(0x5A, MOD_CTRL));
        assert!(!clears_assist_undo(0x5A, MOD_CTRL | MOD_CAPS));
        // Phím sinh ký tự ⇒ huỷ.
        assert!(clears_assist_undo(0x41, 0));
        assert!(clears_assist_undo(0x20, 0));
        assert!(clears_assist_undo(0x5A, 0));
    }

    /// E258 (#522) P/N/B: `Ctrl+Shift+F9` (kể cả lặp nhiều lần khi giữ F9) phải huỷ
    /// `ToggleState.armed` của session để lúc nhả `Ctrl+Shift` không đổi chế độ Việt→Anh.
    #[test]
    fn e258_ctrl_shift_f9_disarms_toggle_state_pnb() {
        use textvn_session::{SessionCommand, SessionEvent, ToggleOutcome};

        let make_shared = || {
            let client = crate::ipc_client::IpcClient::global("test_e258_disarm.exe");
            let thread = crate::ThreadState::new("test_e258_disarm.exe", 0).unwrap();
            TsfShared::new(9, client, thread)
        };
        let has_toggle = |shared: &TsfShared, vk_up: u32| -> bool {
            let mut guard = shared.drive.borrow_mut();
            let d = &mut *guard;
            d.session.event_into(
                SessionEvent::KeyUp {
                    vk: vk_up,
                    mods: 0,
                    now_ms: shared.now_ms(),
                },
                &mut d.cmds,
            );
            d.session.last_toggle_outcome() == ToggleOutcome::ToggleViEn
                || d.cmds
                    .as_slice()
                    .iter()
                    .any(|c| matches!(c, SessionCommand::ModeIndicator { .. }))
        };

        // Control: Ctrl+Shift without F9 arms ToggleState and toggles on Shift release.
        let ctrl_only = make_shared();
        observe_key_down(&ctrl_only, vkc::CONTROL, MOD_CTRL);
        observe_key_down(&ctrl_only, vkc::SHIFT, MOD_CTRL | MOD_SHIFT);
        assert!(
            has_toggle(&ctrl_only, vkc::SHIFT),
            "plain Ctrl+Shift release must still toggle"
        );

        // N1: Ctrl+Shift+F9 tap disarms ToggleState so Shift/Ctrl release never toggles.
        let tap = make_shared();
        observe_key_down(&tap, vkc::CONTROL, MOD_CTRL);
        observe_key_down(&tap, vkc::SHIFT, MOD_CTRL | MOD_SHIFT);
        session_disarm_toggle_chord(&tap, crate::assist::VK_F9);
        assert!(
            !has_toggle(&tap, vkc::SHIFT),
            "Shift release after Ctrl+Shift+F9 must NOT toggle"
        );
        assert!(
            !has_toggle(&tap, vkc::CONTROL),
            "Ctrl release after Ctrl+Shift+F9 must NOT toggle"
        );

        // B: repeated F9 (hold ~1s) keeps ToggleState disarmed through release.
        let hold = make_shared();
        observe_key_down(&hold, vkc::CONTROL, MOD_CTRL);
        observe_key_down(&hold, vkc::SHIFT, MOD_CTRL | MOD_SHIFT);
        for _ in 0..5 {
            session_disarm_toggle_chord(&hold, crate::assist::VK_F9);
        }
        assert!(
            !has_toggle(&hold, vkc::SHIFT),
            "Shift release after held Ctrl+Shift+F9 must NOT toggle"
        );
        assert!(
            !has_toggle(&hold, vkc::CONTROL),
            "Ctrl release after held Ctrl+Shift+F9 must NOT toggle"
        );
    }

    #[cfg(windows)]
    #[test]
    fn e263_ktrace_non_modifier_disarms_toggle_pnb() {
        use textvn_session::toggle::{ToggleOutcome, MOD_CTRL, MOD_SHIFT};
        use textvn_session::{SessionCommand, SessionEvent};

        let make_shared = || {
            let client = crate::ipc_client::IpcClient::global("test_e263_ktrace.exe");
            let thread = crate::ThreadState::new("test_e263_ktrace.exe", 0).unwrap();
            TsfShared::new(11, client, thread)
        };
        let key_up_outcome = |shared: &TsfShared, vk_up: u32| -> (ToggleOutcome, bool) {
            let mut guard = shared.drive.borrow_mut();
            let d = &mut *guard;
            d.session.event_into(
                SessionEvent::KeyUp {
                    vk: vk_up,
                    mods: 0,
                    now_ms: shared.now_ms(),
                },
                &mut d.cmds,
            );
            let indicator = d
                .cmds
                .as_slice()
                .iter()
                .any(|c| matches!(c, SessionCommand::ModeIndicator { .. }));
            (d.session.last_toggle_outcome(), indicator)
        };

        // P1: Ctrl+Shift+T purely through ktrace (no OnKeyDown / no TSF edit context) must NOT toggle.
        let cs_t = make_shared();
        observe_key_down(&cs_t, vkc::CONTROL, MOD_CTRL);
        observe_key_down(&cs_t, vkc::SHIFT, MOD_CTRL | MOD_SHIFT);
        observe_key_down(&cs_t, 0x54, MOD_CTRL | MOD_SHIFT);
        assert_eq!(
            key_up_outcome(&cs_t, vkc::SHIFT),
            (ToggleOutcome::None, false),
            "Shift release after ktrace Ctrl+Shift+T must NOT toggle"
        );
        assert_eq!(
            key_up_outcome(&cs_t, vkc::CONTROL),
            (ToggleOutcome::None, false),
            "Ctrl release after ktrace Ctrl+Shift+T must NOT toggle"
        );

        // P2: Ctrl+Shift+F9 purely through ktrace (e.g. readonly textarea) must NOT toggle.
        let cs_f9 = make_shared();
        observe_key_down(&cs_f9, vkc::CONTROL, MOD_CTRL);
        observe_key_down(&cs_f9, vkc::SHIFT, MOD_CTRL | MOD_SHIFT);
        observe_key_down(&cs_f9, crate::assist::VK_F9, MOD_CTRL | MOD_SHIFT);
        assert_eq!(
            key_up_outcome(&cs_f9, vkc::SHIFT),
            (ToggleOutcome::None, false),
            "Shift release after ktrace Ctrl+Shift+F9 must NOT toggle"
        );

        // P3: Ctrl+C purely through ktrace must NOT fire CtrlTap.
        let ctrl_c = make_shared();
        observe_key_down(&ctrl_c, vkc::CONTROL, MOD_CTRL);
        observe_key_down(&ctrl_c, 0x43, MOD_CTRL);
        assert_eq!(
            key_up_outcome(&ctrl_c, vkc::CONTROL),
            (ToggleOutcome::None, false),
            "Ctrl release after ktrace Ctrl+C must NOT fire CtrlTap"
        );

        // N1: plain Ctrl+Shift through ktrace STILL toggles VI/EN.
        let plain_cs = make_shared();
        observe_key_down(&plain_cs, vkc::CONTROL, MOD_CTRL);
        observe_key_down(&plain_cs, vkc::SHIFT, MOD_CTRL | MOD_SHIFT);
        assert_eq!(
            key_up_outcome(&plain_cs, vkc::SHIFT).0,
            ToggleOutcome::ToggleViEn,
            "plain Ctrl+Shift via ktrace must still toggle"
        );

        // B: bare Ctrl tap through ktrace STILL fires CtrlTap.
        let bare_ctrl = make_shared();
        observe_key_down(&bare_ctrl, vkc::CONTROL, MOD_CTRL);
        assert_eq!(
            key_up_outcome(&bare_ctrl, vkc::CONTROL).0,
            ToggleOutcome::CtrlTap,
            "bare Ctrl tap via ktrace must still fire CtrlTap"
        );
    }
}
