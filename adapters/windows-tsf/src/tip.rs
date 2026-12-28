// SPDX-License-Identifier: GPL-3.0-or-later
//! `ITfTextInputProcessorEx` + `ITfThreadMgrEventSink` của TextVN TSF (WIN-010/014/015).

#[cfg(windows)]
use std::cell::RefCell;
#[cfg(windows)]
use std::rc::Rc;

#[cfg(windows)]
use windows::core::*;
#[cfg(windows)]
use windows::Win32::Foundation::E_FAIL;
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SPACE;
#[cfg(windows)]
use windows::Win32::UI::TextServices::*;

#[cfg(windows)]
use crate::class::ObjGuard;
#[cfg(windows)]
use crate::edit_session::TsfShared;
#[cfg(windows)]
use crate::guids::GUID_PRESERVED_TOGGLE;
#[cfg(windows)]
use crate::ipc_client::IpcClient;
#[cfg(windows)]
use crate::key_event::{end_composition, KeySink, KeyTraceSink};
#[cfg(windows)]
use crate::ThreadState;

/// Hotkey bật/tắt tiếng Việt trong TSF (khớp `config.hotkeys.toggle_vi_en`).
#[cfg(windows)]
const TOGGLE_KEY: TF_PRESERVEDKEY = TF_PRESERVEDKEY {
    uVKey: VK_SPACE.0 as u32,
    uModifiers: TF_MOD_CONTROL | TF_MOD_SHIFT,
};

/// R2-133: Alt+1..3 hàng số của trợ lý — KHÔNG đăng ký Alt+numpad (đó là nhập
/// mã ký tự Alt+0xxx). `OnPreservedKey` chỉ ăn phím khi popup đang hiện; không
/// thì trả phím lại cho app. R2-136 (chủ repo): KHÔNG đăng ký Alt+Space — tổ hợp
/// đó thuộc menu cửa sổ / PowerToys Run / Copilot / ChatGPT; phím tắt trợ lý chỉ
/// là Ctrl+Space (tới thẳng key sink, rảnh thì app nhận nguyên vẹn).
#[cfg(windows)]
const ASSIST_KEYS: [(GUID, TF_PRESERVEDKEY, &str); 3] = [
    (
        crate::guids::GUID_PRESERVED_ALT1,
        TF_PRESERVEDKEY {
            uVKey: 0x31,
            uModifiers: TF_MOD_ALT,
        },
        "TextVN Suggestion 1",
    ),
    (
        crate::guids::GUID_PRESERVED_ALT2,
        TF_PRESERVEDKEY {
            uVKey: 0x32,
            uModifiers: TF_MOD_ALT,
        },
        "TextVN Suggestion 2",
    ),
    (
        crate::guids::GUID_PRESERVED_ALT3,
        TF_PRESERVEDKEY {
            uVKey: 0x33,
            uModifiers: TF_MOD_ALT,
        },
        "TextVN Suggestion 3",
    ),
];

/// E221: Ctrl + Alt TRÁI + phím. Không đăng ký Alt phải: AltGr là Ctrl trái + Alt phải, AltGr+E phải ra `€` trên bàn phím
/// châu Âu.
#[cfg(windows)]
const fn left_alt_chord(vk: u32, ctrl: u32) -> TF_PRESERVEDKEY {
    TF_PRESERVEDKEY {
        uVKey: vk,
        uModifiers: ctrl | TF_MOD_LALT,
    }
}

/// E221 + MATH-3 + MATH-4 + E258: phím tắt toàn cục của TextVN (cùng `OnPreservedKey` với Alt+1..3).
#[cfg(windows)]
const CTRL_ALT_KEYS: [(GUID, TF_PRESERVEDKEY, &str); 9] = [
    (
        crate::guids::GUID_PRESERVED_EMOJI,
        left_alt_chord(0x45, TF_MOD_LCONTROL),
        "TextVN Emoji",
    ),
    (
        crate::guids::GUID_PRESERVED_EMOJI,
        left_alt_chord(0x45, TF_MOD_RCONTROL),
        "TextVN Emoji",
    ),
    (
        crate::guids::GUID_PRESERVED_MATH_MODE,
        left_alt_chord(0x4D, TF_MOD_LCONTROL),
        "TextVN Math Mode",
    ),
    (
        crate::guids::GUID_PRESERVED_MATH_MODE,
        left_alt_chord(0x4D, TF_MOD_RCONTROL),
        "TextVN Math Mode",
    ),
    (
        crate::guids::GUID_PRESERVED_MATH_PALETTE,
        left_alt_chord(0x20, TF_MOD_LCONTROL),
        "TextVN Math Palette",
    ),
    (
        crate::guids::GUID_PRESERVED_MATH_PALETTE,
        left_alt_chord(0x20, TF_MOD_RCONTROL),
        "TextVN Math Palette",
    ),
    (
        crate::guids::GUID_PRESERVED_MATH_PASTE,
        left_alt_chord(0x56, TF_MOD_LCONTROL),
        "TextVN Math Smart Paste",
    ),
    (
        crate::guids::GUID_PRESERVED_MATH_PASTE,
        left_alt_chord(0x56, TF_MOD_RCONTROL),
        "TextVN Math Smart Paste",
    ),
    (
        crate::guids::GUID_PRESERVED_TRANSCODE,
        TF_PRESERVEDKEY {
            uVKey: crate::assist::VK_F9,
            uModifiers: TF_MOD_CONTROL | TF_MOD_SHIFT,
        },
        "TextVN Convert Selection",
    ),
];

#[cfg(windows)]
#[derive(Default)]
struct TipInner {
    tid: u32,
    keymgr: Option<ITfKeystrokeMgr>,
    shared: Option<Rc<TsfShared>>,
    source: Option<ITfSource>,
    sink_cookie: u32,
    trace_cookie: u32,
}

#[cfg(windows)]
#[implement(
    ITfTextInputProcessorEx,
    ITfTextInputProcessor,
    ITfThreadMgrEventSink,
    ITfDisplayAttributeProvider
)]
pub struct Tip {
    _guard: ObjGuard,
    inner: RefCell<TipInner>,
}

#[cfg(windows)]
impl Tip {
    pub fn new() -> Self {
        Self {
            _guard: ObjGuard::new(),
            inner: RefCell::new(TipInner::default()),
        }
    }

    fn shared(&self) -> Option<Rc<TsfShared>> {
        self.inner.try_borrow().ok().and_then(|i| i.shared.clone())
    }
}

#[cfg(windows)]
impl Default for Tip {
    fn default() -> Self {
        Self::new()
    }
}

/// A10: chạy một callback COM trong `catch_unwind`. Panic thoát qua ranh giới
/// COM/ABI sẽ `abort` tiến trình host (Notepad, Chrome…). Fail-open: panic →
/// trả `E_FAIL` (host coi như thao tác thất bại, không sập). Khớp cách
/// `DoEditSession` (edit_session.rs) đã bảo vệ đường phím.
#[cfg(windows)]
fn run_guarded<F>(name: &str, f: F) -> Result<()>
where
    F: FnOnce() -> Result<()>,
{
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => {
            crate::trace::event(0, format_args!("panic trong {name} - fail-open"));
            Err(Error::from_hresult(E_FAIL))
        }
    }
}

#[cfg(windows)]
fn current_exe_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .unwrap_or_else(|| "unknown.exe".into())
}

#[cfg(windows)]
impl ITfTextInputProcessor_Impl for Tip_Impl {
    fn Activate(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32) -> Result<()> {
        // Đường vào chung khi host không hỗ trợ ITfTextInputProcessorEx.
        run_guarded("Activate", || self.activate_ex(ptim, tid, 0))
    }

    fn Deactivate(&self) -> Result<()> {
        // A10: panic trong callback này thoát qua ABI COM = abort host (Notepad/Chrome).
        // Bọc như `DoEditSession` (edit_session.rs) để fail-open thay vì sập app.
        run_guarded("Deactivate", || self.deactivate())
    }
}

#[cfg(windows)]
impl Tip_Impl {
    fn deactivate(&self) -> Result<()> {
        let Ok(mut inner) = self.inner.try_borrow_mut() else {
            return Ok(());
        };
        let inner = std::mem::take(&mut *inner);
        crate::selection_check::cancel_pending();
        if let Some(shared) = &inner.shared {
            // B2: không bỏ lại chữ đang soạn khi người dùng đổi bộ gõ.
            end_composition(shared, None);
            shared.leave_edit();
            shared.forget_enter();
            shared.reset_engine();
        }
        // SAFETY: gỡ đúng các sink/hotkey đã đăng ký trong ActivateEx.
        unsafe {
            if let Some(src) = &inner.source {
                if inner.sink_cookie != 0 {
                    let _ = src.UnadviseSink(inner.sink_cookie);
                }
                if inner.trace_cookie != 0 {
                    let _ = src.UnadviseSink(inner.trace_cookie);
                }
            }
            if let Some(km) = &inner.keymgr {
                let _ = km.UnpreserveKey(&GUID_PRESERVED_TOGGLE, &TOGGLE_KEY);
                for (guid, key, _) in ASSIST_KEYS.iter().chain(&CTRL_ALT_KEYS) {
                    let _ = km.UnpreserveKey(guid, key);
                }
                let _ = km.UnadviseKeyEventSink(inner.tid);
            }
        }
        // Phím CUAS còn chờ trả cho app được giao luôn; huỷ cửa sổ message-only của thread.
        crate::replay::shutdown();
        // IPC client là của process và KHÔNG bị join ở đây (join từng treo app).
        Ok(())
    }
}

#[cfg(windows)]
impl ITfTextInputProcessorEx_Impl for Tip_Impl {
    fn ActivateEx(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32, _dwflags: u32) -> Result<()> {
        // A10: panic thoát qua ranh giới COM = abort host. `activate_ex` là hàm
        // thân; guard ở đây và cũng guard `Activate` (đường gọi chung).
        run_guarded("ActivateEx", || self.activate_ex(ptim, tid, _dwflags))
    }
}

#[cfg(windows)]
impl Tip_Impl {
    fn activate_ex(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32, _dwflags: u32) -> Result<()> {
        let mgr = ptim.ok()?.clone();
        let keymgr: ITfKeystrokeMgr = mgr.cast()?;

        let exe_name = current_exe_name();
        let mut thread = ThreadState::new(exe_name.clone(), textvn_strategy::IME_CAP_PREEDIT)
            .map_err(|e| Error::from_hresult(HRESULT(e)))?;
        // Config của người dùng có hiệu lực ngay cả khi tray chưa chạy.
        let config_loaded = thread.reload_config_from_file().is_ok();

        let ipc = IpcClient::global(&exe_name);
        let shared = Rc::new(TsfShared::new(tid, ipc, thread));
        // R2-161: terminal do hook sở hữu (MobaXterm…) không hỗ trợ composition inline → TIP nhường phím.
        shared
            .hook_owned
            .set(crate::compose::is_hook_owned_exe(&exe_name));
        // Vòng 27: panel assist NHẬN chuột (nút "Sửa tất cả", click từ gạch
        // chân/dòng lỗi) — dispatch về edit_session qua Weak (không cycle Rc).
        {
            let weak = Rc::downgrade(&shared);
            shared.overlay.set_action_sink(Box::new(move |action| {
                if let Some(shared) = weak.upgrade() {
                    crate::edit_session::handle_overlay_mouse_action(&shared, action);
                }
            }));
        }
        // EMOJI-6b: click chọn mục trên bảng emoji inline → EmojiAccept vào session.
        {
            let weak = Rc::downgrade(&shared);
            shared.emoji_inline.set_accept_sink(Box::new(move |idx| {
                weak.upgrade().is_some_and(|shared| {
                    crate::edit_session::handle_emoji_inline_accept(&shared, idx)
                })
            }));
        }
        // E230/E254: đọc hụt (tệp đang bị giữ) ⇒ đánh dấu chờ thử lại (kể cả khi `config_version() == 0`).
        shared
            .config_sync
            .set(crate::edit_session::ConfigSyncState::new(
                config_loaded,
                ipc.config_version(),
            ));

        let sink: ITfKeyEventSink = KeySink::new(shared.clone()).into();
        // SAFETY: keymgr là ITfKeystrokeMgr hợp lệ của thread hiện tại.
        unsafe { keymgr.AdviseKeyEventSink(tid, &sink, true) }?;

        // WIN-015: Ctrl+Shift+Space. Mô tả null-terminated (S3-2: TSF đọc bằng wcslen).
        let desc: Vec<u16> = "TextVN Toggle".encode_utf16().chain(Some(0)).collect();
        // SAFETY: keymgr hợp lệ; desc sống tới hết lời gọi.
        unsafe {
            let _ = keymgr.PreserveKey(
                tid,
                &GUID_PRESERVED_TOGGLE,
                &TOGGLE_KEY,
                &desc[..desc.len() - 1],
            );
            for (guid, key, name) in ASSIST_KEYS.iter().chain(&CTRL_ALT_KEYS) {
                let desc: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
                let _ = keymgr.PreserveKey(tid, guid, key, &desc[..desc.len() - 1]);
            }
        }

        // WIN-014: OnSetFocus → commit trước khi đổi document (B2).
        // Ctrl+Shift ở app TSF-aware chỉ thấy được qua key trace (xem `KeyTraceSink`).
        let (source, sink_cookie, trace_cookie) = match mgr.cast::<ITfSource>() {
            Ok(src) => {
                let event_sink: ITfThreadMgrEventSink = self.to_interface();
                let trace_sink: ITfKeyTraceEventSink = KeyTraceSink::new(shared.clone()).into();
                // SAFETY: src hợp lệ; cookie được Unadvise trong Deactivate.
                let cookie = unsafe { src.AdviseSink(&ITfThreadMgrEventSink::IID, &event_sink) }
                    .unwrap_or(0);
                let trace =
                    unsafe { src.AdviseSink(&ITfKeyTraceEventSink::IID, &trace_sink) }.unwrap_or(0);
                (Some(src), cookie, trace)
            }
            Err(_) => (None, 0, 0),
        };

        // A10: nếu không lấy được `inner` thì KHÔNG được trả Ok — Advise đã thực
        // hiện nhưng cookie không lưu → Deactivate sẽ không Unadvise (leak tới hết
        // thread). Trả E_FAIL để TSF gọi Deactivate/gỡ sạch.
        let Ok(mut inner) = self.inner.try_borrow_mut() else {
            return Err(Error::from_hresult(E_FAIL));
        };
        *inner = TipInner {
            tid,
            keymgr: Some(keymgr),
            shared: Some(shared),
            source,
            sink_cookie,
            trace_cookie,
        };
        Ok(())
    }
}

#[cfg(windows)]
impl ITfThreadMgrEventSink_Impl for Tip_Impl {
    fn OnInitDocumentMgr(&self, _pdim: Ref<'_, ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, pdim: Ref<'_, ITfDocumentMgr>) -> Result<()> {
        // E232: ô vừa bấm Enter sắp đóng ⇒ nhả tham chiếu, và không nhận nhầm ô mới cấp ở cùng địa chỉ.
        run_guarded("OnUninitDocumentMgr", || {
            if let (Some(shared), Ok(doc)) = (self.shared(), pdim.ok()) {
                if shared.enter_doc.get() == doc.as_raw() as usize {
                    shared.enter_doc.set(0);
                    shared.forget_enter();
                }
            }
            Ok(())
        })
    }

    fn OnSetFocus(
        &self,
        pdimnew: Ref<'_, ITfDocumentMgr>,
        _pdimprev: Ref<'_, ITfDocumentMgr>,
    ) -> Result<()> {
        // A10: callback này chạy trong message loop của host — panic = abort host.
        run_guarded("OnSetFocus", || {
            // Mọi lần đổi document (kể cả mất focus): commit từ đang soạn vào đúng
            // document cũ, rồi bắt đầu sạch ở document mới — không mang buffer sang.
            if let Some(shared) = self.shared() {
                crate::replay::invalidate_direct_replace();
                crate::selection_check::cancel_pending();
                end_composition(&shared, None);
                shared.leave_edit();
                shared.dead_key_armed.set(false);
                shared.reset_engine();
                let doc = pdimnew.ok().map_or(0, |d| d.as_raw() as usize);
                shared.focus_doc.set(Some(doc));
                if crate::trace::enabled() {
                    // E260: lúc con trỏ không ở ô nào, Windows có hỏi bộ gõ về phím hay không tuỳ tài liệu này có gì.
                    // SAFETY: chỉ hỏi ngữ cảnh trên cùng của tài liệu vừa nhận con trỏ.
                    let top = pdimnew.ok().map(|d| unsafe { d.GetTop() }.is_ok());
                    crate::trace::event(shared.tid, format_args!("focus doc context={top:?}"));
                }
                shared.note_focus_return(doc);
                shared.pending_eaten_vk.set(None);
                shared.deferred_replay.set(None);
            }
            Ok(())
        })
    }

    fn OnPushContext(&self, _pic: Ref<'_, ITfContext>) -> Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, pic: Ref<'_, ITfContext>) -> Result<()> {
        // E49: context bị pop giữa composition (đóng tab/control/X11 popup) → kết thúc
        // composition thuộc context đó ngay thay vì để TSF/MSCTFIME UI treo khung (0,0).
        run_guarded("OnPopContext", || {
            if let Some(shared) = self.shared() {
                let popped = pic.ok().ok();
                let same_ctx = shared
                    .composition
                    .try_borrow()
                    .ok()
                    .and_then(|c| {
                        c.as_ref()
                            .map(|comp| unsafe { comp.GetRange().and_then(|r| r.GetContext()) })
                    })
                    .is_some_and(|ctx_res| match (ctx_res, popped) {
                        (Ok(comp_ctx), Some(p)) => comp_ctx.as_raw() == p.as_raw(),
                        (Err(_), _) => true, // composition đã mất range/context → dọn sạch
                        _ => false,
                    });
                if same_ctx || (!shared.is_composing() && shared.dead_key_armed.get()) {
                    crate::selection_check::cancel_pending();
                    end_composition(&shared, popped);
                    shared.dead_key_armed.set(false);
                    shared.reset_engine();
                    shared.pending_eaten_vk.set(None);
                    shared.deferred_replay.set(None);
                }
            }
            Ok(())
        })
    }
}

#[cfg(windows)]
#[allow(clippy::not_unsafe_ptr_arg_deref)]
impl ITfDisplayAttributeProvider_Impl for Tip_Impl {
    fn EnumDisplayAttributeInfo(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        let info: ITfDisplayAttributeInfo =
            crate::display_attr::TextVNDisplayAttributeInfo::new().into();
        Ok(crate::display_attr::TextVNEnumDisplayAttributeInfo::new(vec![info]).into())
    }

    fn GetDisplayAttributeInfo(&self, guid: *const GUID) -> Result<ITfDisplayAttributeInfo> {
        if guid.is_null() {
            return Err(Error::from_hresult(windows::Win32::Foundation::E_POINTER));
        }
        let g = unsafe { *guid };
        if g == crate::guids::DISPATTR_TEXTVN {
            Ok(crate::display_attr::TextVNDisplayAttributeInfo::new().into())
        } else {
            Err(Error::from_hresult(
                windows::Win32::Foundation::E_INVALIDARG,
            ))
        }
    }
}
