// SPDX-License-Identifier: GPL-3.0-or-later
//! Edit session của TextVN TSF (WIN-012/013/014/017/018/019).
//!
//! Mỗi phím cần sửa text chạy trọn trong MỘT edit session đồng bộ
//! ([`KeyEditSession`]): đọc selection → tự chữa lệch (self-heal) → security gate
//! từ InputScope/`ES_PASSWORD` → gọi engine → áp [`CompositionPlan`]. Engine chỉ
//! được gọi *bên trong* session: nếu TSF không cấp lock, engine không hề thấy phím
//! và phím đi thẳng tới app (fail-open, không lệch buffer).

#[cfg(windows)]
use std::cell::{Cell, RefCell};
#[cfg(windows)]
use std::rc::{Rc, Weak};

#[cfg(windows)]
use windows::core::*;
#[cfg(windows)]
use windows::Win32::Foundation::E_FAIL;
#[cfg(windows)]
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Variant::{VariantClear, VT_UNKNOWN};
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
#[cfg(windows)]
use windows::Win32::UI::TextServices::*;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetGUIThreadInfo, GetWindowLongW, ES_PASSWORD, GUITHREADINFO, GWL_STYLE,
};

#[cfg(windows)]
use crate::assist::{
    can_apply_fix, plan_fix, plan_sentence_user_fix, AssistCheck, AssistTrigger, AssistUndoState,
    FixPlan, FixPrecondition, OverlayView, SentenceFixPlan, SENTENCE_MAX_CHARS,
};
#[cfg(windows)]
use crate::class::ObjGuard;
#[cfg(windows)]
use crate::compose::CompositionPlan;
#[cfg(windows)]
use crate::ipc_client::IpcClient;
#[cfg(windows)]
use crate::overlay::Anchor;
#[cfg(windows)]
use crate::{classify_tsf_field, ThreadState, TsfFieldSignals};
#[cfg(windows)]
use textvn_strategy::Strategy;

/// Trạng thái overlay đang hiện của thread + mọi thứ A2 cần để xác minh **vị trí**
/// trước khi sửa (D12): câu trong buffer core lúc hiển thị và caret lúc đó.
///
/// Không giữ nội dung document của app (D8): câu là buffer **của ta**
/// (`Engine::sentence_tail`) — thứ duy nhất ta biết chắc mình đã gõ.
#[cfg(windows)]
pub struct ActiveAssist {
    /// Model hiển thị (câu + lỗi + lỗi đang chọn). Mỗi lỗi mang **kind**
    /// FFI (`IME_ASSIST_KIND_*`) ⇒ biết lỗi nào engine sửa bằng `Fix::Delete`
    /// (xoá span) thay vì thay span — không đoán bằng text (Q-2).
    pub view: OverlayView,
    /// Câu lúc hiện overlay — precondition `buffer_is_ours`.
    pub sentence: String,
    /// Caret (range rỗng) lúc hiện overlay — A2 chỉ so **vị trí**
    /// (`CompareStart`/`CompareEnd`), không đọc chữ.
    pub caret: ITfRange,
    /// Context lúc hiện overlay — click chuột trên panel xin edit session
    /// riêng qua `request_sync_or_async` (vòng 27: panel bấm được).
    pub ctx: ITfContext,
    /// Kết quả FFI nguyên vẹn lúc show — FixAll từ chuột dùng lại
    /// (`ApplySentenceFixSession` chỉ đọc `check.sentence`).
    pub check: AssistCheck,
    /// Vòng 30: popup đến từ **selection-check** (bôi đen) — range chọn
    /// (`None` = popup thường theo luồng gõ). FixAll từ chuột rẽ nhánh
    /// SetText-vùng-chọn thay vì Backspace+Type.
    pub selection: Option<windows::Win32::UI::TextServices::ITfRange>,
    /// SEL-3a: báo cáo toàn văn bản từ `textvn-session::document_check_with`
    /// (`Some` ⇒ dùng SEL-1 apply từng mục / tất cả thay cho `plan_sentence_user_fix`).
    pub document_report: Option<textvn_session::DocumentReport>,
    /// Popup được dựng từ `recheck_after_fix` (sau khi sửa lần 1, buffer engine
    /// đã `reset()` nhưng document tại caret vẫn khớp `sentence`).
    pub from_recheck: bool,
    /// Popup do người dùng **chủ động gọi** (Ctrl+Space). Chỉ popup này mới
    /// dùng Tab để chuyển lỗi; popup tự hiện sau dấu câu để Tab tới app
    /// (chuyển ô form/Excel, thụt lề) — R2-122.
    pub on_demand: bool,
}

/// E230/E254: nhịp tối thiểu giữa hai lần thử nạp lại tệp cấu hình khi tệp đang bị khoá.
pub(crate) const CONFIG_RETRY_INTERVAL_MS: u64 = 500; // hygiene-session: os (tep cau hinh dang bi tien trinh khac khoa)

/// E230/E254: theo dõi phiên bản cấu hình đã nạp và trạng thái thử lại khi đọc tệp hụt.
/// Tách thành máy trạng thái thuần để kiểm P/N/B không cần COM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfigSyncState {
    seen: u64,
    retry_pending: bool,
    failed_version: Option<u64>,
    next_retry_ms: u64,
}

impl ConfigSyncState {
    #[must_use]
    pub const fn new(initial_loaded: bool, initial_version: u64) -> Self {
        if initial_loaded {
            Self {
                seen: initial_version,
                retry_pending: false,
                failed_version: None,
                next_retry_ms: 0,
            }
        } else {
            Self {
                seen: 0,
                retry_pending: true,
                failed_version: None,
                next_retry_ms: 0,
            }
        }
    }

    /// Có cần đọc lại tệp cấu hình ở thời điểm `now_ms` với phiên bản IPC `latest` không.
    #[must_use]
    pub(crate) const fn should_reload(&self, latest: u64, now_ms: u64) -> bool {
        let version_changed = latest != 0 && latest != self.seen;
        if version_changed {
            match self.failed_version {
                Some(v) if v == latest => now_ms >= self.next_retry_ms,
                _ => true,
            }
        } else {
            self.retry_pending && now_ms >= self.next_retry_ms
        }
    }

    /// Ghi nhận kết quả nạp lại tệp cấu hình (thành công: chốt phiên bản; hụt: giãn nhịp thử lại).
    pub(crate) fn note_result(&mut self, latest: u64, ok: bool, now_ms: u64) {
        if ok {
            self.seen = latest;
            self.retry_pending = false;
            self.failed_version = None;
            self.next_retry_ms = 0;
        } else {
            self.retry_pending = true;
            self.failed_version = Some(latest);
            self.next_retry_ms = now_ms.saturating_add(CONFIG_RETRY_INTERVAL_MS);
        }
    }
}

/// State của TIP trên MỘT thread UI. Chia sẻ (Rc) giữa Tip, KeySink, CompSink và
/// edit session; mọi RefCell chỉ mượn trong phạm vi ngắn, không giữ qua lời gọi
/// COM có thể re-entrant. Không `unwrap`/`borrow_mut` có thể panic trong callback.
#[cfg(windows)]
pub struct TsfShared {
    pub tid: u32,
    pub ipc: &'static IpcClient,
    pub thread: RefCell<ThreadState>,
    /// Composition TIP đang sở hữu (None = không composing).
    pub composition: RefCell<Option<ITfComposition>>,
    /// Model text của composition (nguồn sự thật cho `plan_key`).
    pub comp_text: RefCell<Vec<char>>,
    /// P8 (vòng 55): dead key (`Ctrl+'`…) vừa đi qua Pass — chờ letter kế
    /// forward cho OS dựng dấu (`é`, `ê`, `ñ`…). Xem process().
    pub dead_key_armed: Cell<bool>,
    /// P7 (vòng 57): đếm phím ranh giới để throttle drain mỗi 20 (R2-120h).
    pub style_key_counter: Cell<u32>,
    /// VK đã được ăn ở `OnTestKeyDown`, chờ `OnKeyDown` tương ứng.
    pub pending_eaten_vk: Cell<Option<u32>>,
    /// Phím/đích được giữ lại ở `OnTestKeyDown` để xử lý ở `OnKeyDown` (app
    /// IMM32/CUAS, xem `key_event::defer_to_key_down`).
    pub deferred_replay: Cell<Option<crate::replay::DeferredReplay>>,
    /// App chủ là terminal do hook sở hữu, không hỗ trợ composition inline (MobaXterm, PuTTY…): TIP
    /// nhường phím, không dựng composition (R2-161). Đặt một lần lúc Activate theo tên exe.
    pub hook_owned: Cell<bool>,
    /// E230/E254: phiên bản config đã nạp và trạng thái thử lại (kể cả khi IPC version = 0).
    pub config_sync: Cell<ConfigSyncState>,
    /// App/TSF kết thúc composition của ta (OnCompositionTerminated).
    pub terminated: Cell<bool>,
    /// Overlay hiển thị gợi ý trợ lý ngữ pháp (AS-030 · Mode 1).
    pub overlay: crate::overlay::CandidateOverlay,
    /// R2-134: chữ mờ gợi ý sẵn (ghost text) sau con trỏ.
    pub ghost: crate::ghost::GhostText,
    /// R2-173: phím vừa đi thẳng cho app (TIP không ăn — Space/Backspace sau chữ đã chốt): app
    /// chèn/xoá ký tự SAU khi edit session của phím trả về, nên vẽ chữ mờ lúc đó là vẽ ở vị
    /// trí con trỏ CŨ. Chữ mờ được vẽ ở key-up của đúng VK này; phím mới nào cũng huỷ.
    pub ghost_on_key_up: Cell<Option<u32>>,
    /// P12: Bảng chọn Emoji nhẹ (Direct2D/DirectWrite màu thật, không cướp focus).
    pub emoji_picker: crate::emoji_picker::EmojiPicker,
    /// EMOJI-6b: bảng gợi ý emoji inline khi gõ `:` (vẽ từ SessionCommand 17/18).
    pub emoji_inline: crate::emoji_inline::InlineEmojiPopup,
    /// Ngữ cảnh TSF khi mở Emoji Picker (dùng cho callback click chuột).
    pub emoji_ctx: RefCell<Option<ITfContext>>,
    /// QA-108 (E154): caret đúng gần nhất cho bảng emoji `:` — (hwnd focus, rect, lúc đo).
    pub emoji_anchor_cache:
        Cell<Option<(isize, crate::emoji_inline::ScreenRect, std::time::Instant)>>,
    /// Lỗi/câu/caret của overlay đang hiện (AS-031 · A2). `None` = overlay tắt.
    pub assist: RefCell<Option<ActiveAssist>>,
    /// Trạng thái hoàn tác tự sửa cả câu (AS-050 · Mode 2 / A3). `None` = không có undo hoặc đã hết hạn.
    pub assist_undo: RefCell<Option<crate::assist::AssistUndoState>>,
    /// Gốc đồng hồ `now_ms` của sự kiện session (timer Trợ lý / phím chuyển).
    pub clock_origin: std::time::Instant,
    /// SF-17/SF-23b: `textvn-session` điều khiển gõ — đường DUY NHẤT (mã cũ đã gỡ).
    pub drive: RefCell<crate::drive::Drive>,
    /// SF-17b-2: bảng Trợ lý session đang hiện (`None` = không có).
    pub drive_assist: RefCell<Option<DriveAssist>>,
    /// E176: cache trạng thái ô nhập (`(ctx_ptr, focus_hwnd, allowed, terminal)`) chỉ dùng lại
    /// khi `comp.is_some()` — idle (phím đầu của từ) luôn đọc COM tươi để bảo toàn ô mật khẩu.
    pub field_cache: Cell<Option<(usize, isize, bool, bool)>>,
    /// E176: cache `estimate_font_px` theo `(focus_hwnd, caret_h)` tránh `GetTextExt`+`GetText(8)` lặp lại.
    pub font_px_cache: Cell<Option<(isize, i32, i32)>>,
    /// E227: ô (`ITfDocumentMgr`, chỉ so địa chỉ) nơi vừa bấm Enter; 0 = chưa có.
    pub enter_doc: Cell<usize>,
    /// E227: cửa sổ và lúc bấm Enter đó (Firefox tạo `ITfDocumentMgr` mới mỗi lần con trỏ vào ô).
    pub enter_at: Cell<(isize, u64)>,
    /// E232: ô vừa bấm Enter, để giao phím gõ lúc ô đó tạm bỏ con trỏ.
    pub enter_ctx: RefCell<Option<ITfContext>>,
    /// E232: `ITfDocumentMgr` đang giữ con trỏ (0 = không ô nào); `None` = chưa biết.
    pub focus_doc: Cell<Option<usize>>,
    /// E231: ô `Edit` và vị trí con trỏ lúc mở từ đang soạn (`click_away.rs`).
    pub edit_anchor: Cell<Option<crate::click_away::Anchor>>,
    pub click_watch: Cell<Option<textvn_win_ui::sys::ClickWatch>>,
    pub caret_watch: RefCell<Option<crate::click_away::CaretWatch>>,
}

#[cfg(windows)]
impl TsfShared {
    pub fn new(tid: u32, ipc: &'static IpcClient, thread: ThreadState) -> Self {
        let drive = crate::drive::Drive::new(thread.last_config_json());
        Self {
            tid,
            ipc,
            thread: RefCell::new(thread),
            composition: RefCell::new(None),
            comp_text: RefCell::new(Vec::new()),
            dead_key_armed: Cell::new(false),
            style_key_counter: Cell::new(0),
            pending_eaten_vk: Cell::new(None),
            deferred_replay: Cell::new(None),
            hook_owned: Cell::new(false),
            config_sync: Cell::new(ConfigSyncState::new(true, 0)),
            terminated: Cell::new(false),
            overlay: crate::overlay::CandidateOverlay::new(),
            ghost: crate::ghost::GhostText::new(),
            ghost_on_key_up: Cell::new(None),
            emoji_picker: crate::emoji_picker::EmojiPicker::new(),
            emoji_inline: crate::emoji_inline::InlineEmojiPopup::new(),
            emoji_ctx: RefCell::new(None),
            emoji_anchor_cache: Cell::new(None),
            assist: RefCell::new(None),
            assist_undo: RefCell::new(None),
            clock_origin: std::time::Instant::now(),
            drive: RefCell::new(drive),
            drive_assist: RefCell::new(None),
            field_cache: Cell::new(None),
            font_px_cache: Cell::new(None),
            enter_doc: Cell::new(0),
            enter_at: Cell::new((0, 0)),
            enter_ctx: RefCell::new(None),
            focus_doc: Cell::new(None),
            edit_anchor: Cell::new(None),
            click_watch: Cell::new(None),
            caret_watch: RefCell::new(None),
        }
    }

    /// Mode 2 (A3 Whole-Sentence Auto-Correction) có đang bật hay không.
    ///
    /// R-5: ngữ nghĩa **duy nhất cho 3 OS** — `assist.mode == "autocorrect"` **và**
    /// `assist.auto_fix == "safe"` (P4-0 §4.3). Chỉ cần `auto_fix` là lệch với
    /// macOS/Linux ⇒ 1 config, 3 hành vi khác nhau.
    pub fn is_assist_auto_fix_enabled(&self) -> bool {
        self.ipc.is_assist_enabled()
            && self
                .thread
                .try_borrow()
                .map(|t| crate::assist::mode2_auto_fix_enabled(t.assist_mode()))
                .unwrap_or(false)
    }

    /// Trợ lý ngữ pháp có đang **hoạt động** không: kill-switch D20 **và**
    /// `assist.mode != "off"` (P4-0 §7 — `mode: off` = tắt hoàn toàn).
    ///
    /// Cùng ngữ nghĩa với `lc_assist_is_active` (Linux) và `isAssistActive`
    /// (macOS) ⇒ 1 config, 3 hành vi giống nhau (R-5).
    pub fn is_assist_enabled(&self) -> bool {
        self.ipc.is_assist_enabled()
            && self
                .thread
                .try_borrow()
                .map(|t| crate::assist::mode1_display_enabled(t.assist_mode()))
                .unwrap_or(false)
    }

    /// Điểm **hiển thị** (Mode 1 — overlay) có bật không (R-6: giống macOS/Linux).
    pub fn is_assist_display_enabled(&self) -> bool {
        self.is_assist_enabled()
    }

    /// Xoá trạng thái hoàn tác tự sửa cả câu (R-3).
    ///
    /// Gọi khi người dùng gõ **phím khác** (không phải Ctrl+Z): giữ state quá
    /// lâu ⇒ Ctrl+Z sau đó xoá nhầm cả chữ vừa gõ và ăn luôn Ctrl+Z của app.
    pub fn clear_assist_undo(&self) {
        if let Ok(mut slot) = self.assist_undo.try_borrow_mut() {
            *slot = None;
        }
    }

    pub fn is_composing(&self) -> bool {
        self.comp_text
            .try_borrow()
            .map(|t| !t.is_empty())
            .unwrap_or(false)
            || self
                .composition
                .try_borrow()
                .map(|c| c.is_some())
                .unwrap_or(false)
    }

    /// Xóa từ đang gõ trong engine (không đụng text của app).
    /// `Some(vi_on)` = phím đi qua engine (VN bật, hoặc VN tắt nhưng còn gõ tắt / dự đoán
    /// tiếng Anh — `allow_macro_when_vi_off` / `suggest.enabled`); `None` = phím đi thẳng cho app.
    pub fn engine_mode(&self) -> Option<bool> {
        let vi_on = self.ipc.is_enabled();
        let passthrough_on = !vi_on
            && self
                .thread
                .try_borrow()
                .map(|t| {
                    // Terminal: Mode EN đưa phím thẳng cho app (vim, less) trừ khi Math hoặc macro_when_off bật.
                    t.macro_when_off()
                        || t.math_enabled()
                        || (t.suggest_enabled() && !t.engine.is_terminal())
                })
                .unwrap_or(false);
        (vi_on || passthrough_on).then_some(vi_on)
    }

    #[track_caller]
    pub fn reset_engine(&self) {
        self.field_cache.set(None);
        // Chẩn đoán (`TEXTVN_TSF_TRACE`): chỉ vị trí gọi, không chữ (S2).
        crate::trace::event(
            self.tid,
            format_args!(
                "reset_engine from line {}",
                std::panic::Location::caller().line()
            ),
        );
        if let Ok(mut thread) = self.thread.try_borrow_mut() {
            thread.engine.reset();
        }
        // SF-17a: composition đã chốt/đóng ⇒ session quên từ đang soạn (bỏ lệnh của nó).
        if let Ok(mut guard) = self.drive.try_borrow_mut() {
            let d = &mut *guard;
            d.session.event_into(
                textvn_session::SessionEvent::Reset {
                    kind: textvn_session::ResetKind::App,
                    now_ms: 0,
                },
                &mut d.cmds,
            );
        }
    }

    /// E227: con trỏ vừa vào ô `doc`. Đúng ô vừa bấm Enter và không phải do bấm chuột ⇒ báo session để giữ mốc đầu
    /// dòng (Zalo bỏ rồi trả con trỏ cho ô soạn sau mỗi tin). Gọi SAU `reset_engine` của lần đổi ô.
    pub fn note_focus_return(&self, doc: usize) {
        if doc == 0 || textvn_win_ui::sys::mouse_down() {
            return;
        }
        if doc != self.enter_doc.get() && !self.firefox_refocus() {
            return;
        }
        if let Ok(mut guard) = self.drive.try_borrow_mut() {
            let d = &mut *guard;
            d.session.event_into(
                textvn_session::SessionEvent::Reset {
                    kind: textvn_session::ResetKind::FocusReturn,
                    now_ms: self.now_ms(),
                },
                &mut d.cmds,
            );
        }
        crate::trace::event(self.tid, format_args!("focus back to enter field"));
    }

    /// E232: ô vừa bấm Enter đã đóng, hoặc bộ gõ sắp tắt ⇒ không giữ tham chiếu tới ô đó.
    pub fn forget_enter(&self) {
        let old = self
            .enter_ctx
            .try_borrow_mut()
            .ok()
            .and_then(|mut c| c.take());
        drop(old);
    }

    /// Phím đang xử lý là Enter trong một ô nhập chữ được phép gõ.
    pub fn enter_just_now(&self) -> bool {
        let (hwnd, at) = self.enter_at.get();
        hwnd != 0 && self.now_ms().saturating_sub(at) < 50
    }

    /// E227: Firefox dựng `ITfDocumentMgr` mới mỗi lần con trỏ vào ô nên không so địa chỉ được. Coi là quay về ô cũ khi
    /// vẫn cửa sổ đó và chỉ vừa bấm Enter; quá mốc này có thể là người dùng đã sang ô khác.
    fn firefox_refocus(&self) -> bool {
        const FIREFOX_REFOCUS_MS: u64 = 300; // hygiene-session: os (nhip Firefox bo roi tra con tro)
        let (hwnd, at) = self.enter_at.get();
        // SAFETY: chỉ đọc HWND đang giữ bàn phím của luồng này.
        let now = unsafe { GetFocus() };
        hwnd != 0
            && hwnd == now.0 as isize
            && self.now_ms().saturating_sub(at) <= FIREFOX_REFOCUS_MS
            && crate::replay::is_firefox(now)
    }

    /// E231: rời ô nhập ⇒ thôi nghe con trỏ của ô đó.
    pub fn leave_edit(&self) {
        self.edit_anchor.set(None);
        let watch = self
            .caret_watch
            .try_borrow_mut()
            .ok()
            .and_then(|mut w| w.take());
        drop(watch);
    }

    /// Đồng hồ DUY NHẤT của sự kiện session (phím xuống/nhả, timer, hành động Trợ lý): mili-giây đơn điệu
    /// từ lúc dựng TIP. Trước SF-23b phím xuống/timer dùng giờ hệ thống còn phím nhả dùng đồng hồ này —
    /// so mốc chéo (debounce phím chuyển, hạn hoàn tác) giữa hai gốc là sai (E129).
    pub fn now_ms(&self) -> u64 {
        u64::try_from(self.clock_origin.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// SF-17a: session đổi chế độ (phím chuyển) ⇒ đổi trạng thái chung + báo khay (như `toggle_vietnamese`).
    pub fn drive_set_mode(&self, on: bool) {
        if self.ipc.is_enabled() != on && crate::ipc_client::try_claim_hotkey_toggle() {
            let _ = self.ipc.toggle_global();
        }
    }

    /// R2-131: sau khi trợ lý sửa câu ngay trong document — reset engine rồi nạp
    /// câu đã sửa làm ngữ cảnh (phím tắt bấm tiếp dự đoán được; câu cũ không còn).
    pub fn reset_engine_with_tail(&self, tail: &str) {
        if let Ok(mut thread) = self.thread.try_borrow_mut() {
            thread.engine.reset_with_tail(tail);
        }
    }

    /// Bỏ composition khỏi state; trả về object để caller kết thúc nó trong session.
    pub fn take_composition(&self) -> Option<ITfComposition> {
        if let Ok(mut text) = self.comp_text.try_borrow_mut() {
            text.clear();
        }
        self.composition
            .try_borrow_mut()
            .ok()
            .and_then(|mut c| c.take())
    }

    /// Nạp lại config khi tray báo phiên bản mới (WIN-016) hoặc khi lần đọc đầu bị hụt (E230/E254).
    pub fn sync_config(&self) {
        let latest = self.ipc.config_version();
        let now_ms = self.clock_origin.elapsed().as_millis() as u64;
        let mut sync = self.config_sync.get();
        if !sync.should_reload(latest, now_ms) {
            return;
        }
        let started = std::time::Instant::now();
        self.field_cache.set(None);
        self.font_px_cache.set(None);
        let mut loaded = false;
        if let Ok(mut thread) = self.thread.try_borrow_mut() {
            if thread.reload_config_from_file().is_ok() {
                loaded = true;
                if let Some(json) = thread.last_config_json() {
                    let json = json.to_owned();
                    // SF-17a: session điều khiển nạp cùng config.
                    if let Ok(mut d) = self.drive.try_borrow_mut() {
                        d.reload_config(&json);
                    }
                }
            }
        }
        sync.note_result(latest, loaded, now_ms);
        self.config_sync.set(sync);
        crate::trace::slow(self.tid, "config-reload", started);
    }

    /// Đồng bộ state khi composition bị bên ngoài kết thúc.
    fn absorb_termination(&self, comp: &mut Option<ITfComposition>) {
        if self.terminated.take() {
            *comp = None;
            if let Ok(mut text) = self.comp_text.try_borrow_mut() {
                text.clear();
            }
            self.reset_engine();
        }
    }
}

/// Sink nhận thông báo app kết thúc composition (click chuột, đổi focus, Undo…).
#[cfg(windows)]
#[implement(ITfCompositionSink)]
pub struct CompSink {
    _guard: ObjGuard,
    shared: Weak<TsfShared>,
}

#[cfg(windows)]
impl CompSink {
    pub fn new(shared: Weak<TsfShared>) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
        }
    }
}

#[cfg(windows)]
impl ITfCompositionSink_Impl for CompSink_Impl {
    fn OnCompositionTerminated(
        &self,
        _ecwrite: u32,
        _pcomposition: Ref<'_, ITfComposition>,
    ) -> Result<()> {
        if let Some(shared) = self.shared.upgrade() {
            // Không đoán text app đã giữ lại: chỉ bỏ ownership + reset engine (§4 P1-1).
            shared.terminated.set(true);
            // Composition đang nằm trong slot (không có session nào giữ nó) → dọn
            // ngay. Nếu một KeyEditSession đang giữ nó, cờ `terminated` được session
            // hấp thụ trước khi trả composition về slot.
            if let Ok(mut comp) = shared.composition.try_borrow_mut() {
                if comp.is_some() {
                    shared.absorb_termination(&mut comp);
                }
            }
        }
        Ok(())
    }
}

/// Cỡ chữ (px, chiều cao em) để chữ mờ trông như chữ của app. Caret rect gồm cả
/// giãn dòng (Notepad Win11: caret ~2× chữ — đo thật), nên lấy thêm ước lượng từ
/// bề rộng của từ vừa gõ (≈ 0,43 em/ký tự — trung bình chữ Việt thường ở font tỉ
/// lệ; font đơn cách rộng hơn chút) và chọn số nhỏ hơn.
#[cfg(windows)]
fn estimate_font_px(ctx: &ITfContext, ec: u32, caret_h: i32) -> i32 {
    let by_caret = (caret_h * 4 / 5).max(10);
    // SAFETY: trong edit session; chỉ đọc chữ/toạ độ tối đa 8 ký tự trước caret.
    let by_word = unsafe {
        (|| -> Option<i32> {
            let view = ctx.GetActiveView().ok()?;
            let sel = selection_range(ctx, ec)?;
            let back = sel.Clone().ok()?;
            back.Collapse(ec, TF_ANCHOR_END).ok()?;
            let mut shifted = 0i32;
            back.ShiftStart(ec, -8, &mut shifted, std::ptr::null())
                .ok()?;
            let mut buf = [0u16; 16];
            let mut fetched = 0u32;
            back.GetText(ec, 0, &mut buf, &mut fetched).ok()?;
            let text = &buf[..(fetched as usize).min(buf.len())];
            // Chỉ phần chữ liền trước caret (từ vừa gõ), không qua khoảng trắng.
            let word = text
                .iter()
                .rev()
                .take_while(|&&u| u > 0x20 && !(0xD800..=0xDFFF).contains(&u))
                .count();
            if word < 2 {
                return None;
            }
            let start = word as i32 - text.len() as i32;
            let mut moved = 0i32;
            back.ShiftStart(ec, -start, &mut moved, std::ptr::null())
                .ok()?;
            let mut rc = windows::Win32::Foundation::RECT::default();
            let mut clipped = windows::core::BOOL::default();
            view.GetTextExt(ec, &back, &mut rc, &mut clipped).ok()?;
            let width = rc.right - rc.left;
            (width > 0).then(|| width * 23 / (10 * word as i32))
        })()
    };
    by_word.map_or(by_caret, |w| w.clamp(8, by_caret))
}

/// Sau caret còn chữ NHÌN THẤY trên cùng dòng (đang sửa giữa câu) không —
/// khoảng trắng cuối dòng không tính (vẽ đè lên khoảng trống không che chữ).
/// VS Code/Monaco: textarea ẩn không phản ánh đúng chữ sau caret (đo thật) ⇒
/// coi như còn chữ ⇒ không vẽ (editor đó vốn có chữ mờ riêng — Copilot).
#[cfg(windows)]
fn text_after_caret(ctx: &ITfContext, ec: u32) -> bool {
    let Some(sel) = selection_range(ctx, ec) else {
        return true; // không biết ⇒ không vẽ
    };
    // SAFETY: trong edit session (ec hợp lệ); chỉ đọc 1 ký tự sau caret.
    unsafe {
        let Ok(next) = sel.Clone() else {
            return true;
        };
        let _ = next.Collapse(ec, TF_ANCHOR_END);
        let mut shifted = 0i32;
        if next
            .ShiftEnd(ec, 32, &mut shifted, std::ptr::null())
            .is_err()
            || shifted <= 0
        {
            return false; // cuối document
        }
        let mut buf = [0u16; 34];
        let mut fetched = 0u32;
        if next.GetText(ec, 0, &mut buf, &mut fetched).is_err() || fetched == 0 {
            return false;
        }
        let after = &buf[..(fetched as usize).min(buf.len())];
        after
            .iter()
            .take_while(|&&u| !matches!(u, 0x0D | 0x0A | 0x0B))
            .any(|&u| !matches!(u, 0x20 | 0x09 | 0xA0))
    }
}

/// Timer của bước sửa hẹn giờ (R2-135) — overlay WndProc so khớp hằng này.
#[cfg(windows)]
pub(crate) const TIMER_DEFERRED_FIX: usize = 0x5EC2;
/// Đủ để Chromium/Monaco nhận chữ vừa chốt và vẽ lại textarea (đo thật VS Code).
#[cfg(windows)]
const DEFERRED_FIX_MS: u32 = 120;

#[cfg(windows)]
thread_local! {
    /// Bước sửa câu đang chờ timer (thread UI của app).
    static DEFERRED_FIX: RefCell<Option<(std::rc::Weak<TsfShared>, ITfContext, ITfEditSession)>> =
        const { RefCell::new(None) };
}

/// Hẹn chạy `session` sau `DEFERRED_FIX_MS` trên timer của overlay (ngoài luồng
/// phím, như click chuột — `request_sync_or_async`).
#[cfg(windows)]
fn schedule_deferred_fix(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    session: impl Into<ITfEditSession>,
) -> bool {
    let hwnd = shared.overlay.ensure_timer_hwnd();
    if hwnd == 0 {
        return false;
    }
    let session: ITfEditSession = session.into();
    DEFERRED_FIX
        .with(|slot| *slot.borrow_mut() = Some((Rc::downgrade(shared), ctx.clone(), session)));
    // SAFETY: hwnd là overlay của chính thread này.
    let timer = unsafe {
        windows::Win32::UI::WindowsAndMessaging::SetTimer(
            Some(windows::Win32::Foundation::HWND(hwnd as *mut _)),
            TIMER_DEFERRED_FIX,
            DEFERRED_FIX_MS,
            None,
        )
    };
    timer != 0
}

/// Timer fire (gọi từ `overlay_wnd_proc` WM_TIMER) → xin session sửa câu.
#[cfg(windows)]
pub(crate) fn on_deferred_fix_timer(hwnd: windows::Win32::Foundation::HWND) {
    // SAFETY: timer của chính cửa sổ này; một lần fire là đủ.
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(Some(hwnd), TIMER_DEFERRED_FIX);
    }
    let Some((weak, ctx, session)) = DEFERRED_FIX.with(|slot| slot.borrow_mut().take()) else {
        return;
    };
    let Some(shared) = weak.upgrade() else {
        return;
    };
    let requested = request_sync_or_async(&ctx, shared.tid, &session);
    crate::trace::event(
        shared.tid,
        format_args!("assist hotkey fix: timer requested={requested}"),
    );
}

/// Session kết thúc composition (focus đổi, chord, tắt bộ gõ, Deactivate).
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct EndCompositionSession {
    _guard: ObjGuard,
    composition: ITfComposition,
}

#[cfg(windows)]
impl EndCompositionSession {
    pub fn new(composition: ITfComposition) -> Self {
        Self {
            _guard: ObjGuard::new(),
            composition,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for EndCompositionSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        // SAFETY: composition thuộc TIP này, ec do TSF cấp cho session hiện hành.
        unsafe { self.composition.EndComposition(ec) }
    }
}

// ---------------------------------------------------------------------------
// L3 (P4-0 §5.1) — "thừa khoảng trắng trước dấu câu": `Fix::Delete` ≠ thay span
// ---------------------------------------------------------------------------

// Engine sửa L3 bằng `Fix::Delete` — **XOÁ** span (khoảng trắng thừa); `suggest`
// của lỗi này chỉ là **đầu câu để HIỂN THỊ** (dấu câu), KHÔNG phải text thay
// thế. Adapter coi `suggest` là text thay thế ⇒ sinh "chào bạn,," (nhân đôi
// dấu câu) — lệch với mô hình Rust (`assist/src/rules/space_before_punct.rs`)
// và với `adapters/linux-common/src/compose.c` (đã sửa) ⇒ lệch parity 3 OS.
//
// Xem `assist/src/rules/space_before_punct.rs`: span = khoảng trắng, fix =
// `Fix::Delete { start, end }`, suggestion = text của dấu câu.
//
// A2 **không** cần nhánh riêng: [`crate::assist::plan_fix`] đã quyết định theo
// **kind** (`IME_ASSIST_KIND_SPACE_BEFORE_PUNCT` ⇒ xoá span) — cùng nguồn với
// A3 ([`crate::assist::plan_sentence_auto_fix`]) ⇒ không lệch parity 3 OS.

// ---------------------------------------------------------------------------
// AS-030 (Mode 1) — overlay cạnh caret
// ---------------------------------------------------------------------------

/// Ẩn overlay + bỏ model (câu người dùng không nằm lại RAM lâu hơn cần — S2).
#[cfg(windows)]
pub fn hide_assist_overlay(shared: &TsfShared) {
    shared.overlay.hide();
    shared.emoji_picker.hide();
    shared.emoji_inline.hide();
    if let Ok(mut slot) = shared.emoji_ctx.try_borrow_mut() {
        *slot = None;
    }
    if let Ok(mut slot) = shared.assist.try_borrow_mut() {
        *slot = None;
    }
    if let Ok(mut slot) = shared.drive_assist.try_borrow_mut() {
        *slot = None;
    }
}

/// P12: mở hoặc đóng bảng chọn Emoji (Ctrl+Alt+E) neo gần vị trí caret hiện tại.
#[cfg(windows)]
pub fn open_emoji_picker(shared: &Rc<TsfShared>, ctx: Option<&ITfContext>) {
    if shared.emoji_picker.is_visible() {
        shared.emoji_picker.hide();
        if let Ok(mut slot) = shared.emoji_ctx.try_borrow_mut() {
            *slot = None;
        }
        return;
    }
    let weak = Rc::downgrade(shared);
    shared.emoji_picker.set_click_handler(move |ev| {
        let Some(sh) = weak.upgrade() else { return };
        match ev {
            crate::emoji_picker::ClickEvent::SwitchTab(cat) => {
                let items = sh
                    .thread
                    .try_borrow()
                    .map(|t| t.engine.emoji_search("", cat, 120))
                    .unwrap_or_default();
                sh.emoji_picker.set_items_and_redraw(items);
            }
            crate::emoji_picker::ClickEvent::CommitGlyph(glyph) => {
                let saved_ctx = sh
                    .emoji_ctx
                    .try_borrow_mut()
                    .ok()
                    .and_then(|mut s| s.take());
                commit_emoji_glyph(&sh, saved_ctx.as_ref(), &glyph);
            }
        }
    });
    if let Ok(mut slot) = shared.emoji_ctx.try_borrow_mut() {
        *slot = ctx.cloned();
    }
    let started = std::time::Instant::now();
    let items = shared
        .thread
        .try_borrow()
        .map(|t| t.engine.emoji_search("", 0, 120))
        .unwrap_or_default();
    crate::trace::slow(shared.tid, "emoji-search", started);
    let anchor = caret_screen_anchor();
    {
        let _slow = crate::trace::slow_scope(shared.tid, "emoji-show");
        shared.emoji_picker.show(anchor, items);
    }
}

/// P12: lấy tọa độ màn hình của caret (GetGUIThreadInfo + ClientToScreen), không cần edit session.
#[cfg(windows)]
fn caret_screen_anchor() -> Option<(i32, i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{GetGUIThreadInfo, GUITHREADINFO};
    unsafe {
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(0, &mut info).is_ok()
            && !info.hwndCaret.is_invalid()
            && (info.rcCaret.right > info.rcCaret.left || info.rcCaret.bottom > info.rcCaret.top)
        {
            let mut tl = POINT {
                x: info.rcCaret.left,
                y: info.rcCaret.top,
            };
            let mut br = POINT {
                x: info.rcCaret.right,
                y: info.rcCaret.bottom,
            };
            if ClientToScreen(info.hwndCaret, &mut tl).as_bool()
                && ClientToScreen(info.hwndCaret, &mut br).as_bool()
            {
                return Some((tl.x, tl.y, br.y.max(tl.y + 18)));
            }
        }
    }
    None
}

/// P12: chèn 1 glyph emoji (UTF-16 surrogate-safe) vào vị trí con trỏ qua `ITfEditSession`
/// và ghi nhận MRU + Dream RSI (G19).
#[cfg(windows)]
pub fn commit_emoji_glyph(shared: &Rc<TsfShared>, ctx: Option<&ITfContext>, glyph: &str) {
    if glyph.is_empty() {
        return;
    }
    if let Ok(mut thread) = shared.thread.try_borrow_mut() {
        thread.engine.emoji_record_use(glyph);
    }
    let Some(ctx) = ctx else {
        return;
    };
    let session: ITfEditSession =
        EmojiCommitSession::new(shared.clone(), ctx.clone(), glyph.to_string()).into();
    let _ = request_sync_or_async(ctx, shared.tid, &session);
}

#[cfg(windows)]
#[implement(ITfEditSession)]
struct EmojiCommitSession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    glyph: String,
}

#[cfg(windows)]
impl EmojiCommitSession {
    fn new(shared: Rc<TsfShared>, ctx: ITfContext, glyph: String) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            glyph,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for EmojiCommitSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let chars: Vec<char> = self.glyph.chars().collect();
        let wide = to_wide_nul(&chars);
        let body = &wide[..wide.len().saturating_sub(1)];
        if body.is_empty() {
            return Ok(());
        }
        // SAFETY: gọi trong edit session với `ec` hợp lệ; kết thúc mọi composition cũ trước khi chèn.
        unsafe {
            if let Ok(mut comp) = self.shared.composition.try_borrow_mut() {
                if let Some(c) = comp.take() {
                    let _ = c.EndComposition(ec);
                }
            }
            if let Ok(mut text) = self.shared.comp_text.try_borrow_mut() {
                text.clear();
            }
            if let Some(sel) = selection_range(&self.ctx, ec) {
                let _ = sel.SetText(ec, 0, body);
                set_caret_after(&self.ctx, ec, &sel);
            }
        }
        Ok(())
    }
}

/// Hiện overlay cho kết quả kiểm tra vừa có (chỉ **điểm hiển thị** — D11/D38).
///
/// Gọi trong `DoEditSession`: chỉ đọc TSF (caret rect + selection) rồi hiện
/// panel Win32; **không** gọi TSF từ window proc/timer (P4-10 · reentrancy).
/// Trả `true` = panel đang hiện và đã giữ state cho A2.
#[cfg(windows)]
pub(crate) fn show_assist_overlay_with_recheck(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    ec: u32,
    check: &AssistCheck,
    from_recheck: bool,
) -> bool {
    // Trace chẩn đoán (`TEXTVN_TSF_TRACE`): chỉ LÝ DO + số đếm, không chữ (S2).
    let skip = |why: &str| {
        crate::trace::event(shared.tid, format_args!("assist overlay skip: {why}"));
        false
    };
    if !shared.is_assist_display_enabled() {
        return skip("display off"); // D20 kill-switch + `assist.mode` (R-6: giống macOS/Linux)
    }
    let Some(view) = check.view() else {
        return skip("no view");
    };
    if !crate::assist::should_show_overlay(AssistTrigger::Sentence, true, view.issues.len()) {
        return skip("no issue");
    }
    let Some(anchor) = caret_anchor(ctx, ec, shared.tid) else {
        return skip("no anchor"); // không neo được (app không cho toạ độ) → im lặng
    };
    let Some(caret) = selection_range(ctx, ec) else {
        return skip("no selection");
    };
    // Chỉ neo khi selection là caret rỗng: bôi đen = người dùng đang chọn text,
    // sửa lúc này là ghi đè lựa chọn của họ (D12 fail-safe).
    if !matches!(unsafe { caret.IsEmpty(ec) }, Ok(empty) if empty.as_bool()) {
        return skip("selection not empty");
    }
    // SAFETY: foreground window chỉ để watchdog biết "app đổi foreground"; 0 =
    // không kiểm tra (không lấy được).
    let owner =
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0 as isize;
    let model = ActiveAssist {
        view: view.clone(),
        sentence: check.sentence.clone(),
        caret,
        ctx: ctx.clone(),
        check: check.clone(),
        selection: None,
        document_report: None,
        from_recheck,
        on_demand: false,
    };
    let Ok(mut slot) = shared.assist.try_borrow_mut() else {
        return false;
    };
    *slot = Some(model);
    drop(slot);
    shared.overlay.show(&view, anchor, owner);
    if !shared.overlay.is_visible() {
        // Không tạo được cửa sổ (thiếu quyền/GDI lỗi): bỏ state, không để A2
        // sửa text mà người dùng không thấy gì.
        hide_assist_overlay(shared);
        return skip("window not visible");
    }
    crate::trace::event(
        shared.tid,
        format_args!("assist overlay shown issues={}", view.issues.len()),
    );
    true
}

/// SEL-3a: hiện popup cho **toàn bộ vùng bôi đen** từ `SEL-1` (`DocumentSelectionCheck`).
#[cfg(windows)]
pub fn show_assist_overlay_for_document_selection(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    ec: u32,
    doc_check: crate::assist::DocumentSelectionCheck,
    range: windows::Win32::UI::TextServices::ITfRange,
    anchor: Option<crate::overlay::Anchor>,
    explicit: bool,
) -> bool {
    let allowed = if explicit {
        shared.is_assist_enabled()
    } else {
        shared.is_assist_display_enabled()
    };
    if !allowed {
        return false;
    }
    let mut view = doc_check.view;
    view.interactive = true;
    let owner =
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0 as isize;
    let Some(caret) = selection_range(ctx, ec) else {
        return false;
    };
    let model = ActiveAssist {
        view: view.clone(),
        sentence: doc_check.original,
        caret,
        ctx: ctx.clone(),
        check: AssistCheck::empty(),
        selection: Some(range),
        document_report: Some(doc_check.report),
        from_recheck: false,
        on_demand: explicit,
    };
    {
        let Ok(mut slot) = shared.assist.try_borrow_mut() else {
            return false;
        };
        *slot = Some(model);
    }
    // Cùng một cửa sổ: bảng bôi đen thay bảng của session (phím/chuột đọc đúng một chủ).
    if let Ok(mut slot) = shared.drive_assist.try_borrow_mut() {
        *slot = None;
    }
    let anchor = anchor.or_else(|| caret_anchor(ctx, ec, shared.tid));
    let Some(anchor) = anchor else {
        if let Ok(mut s) = shared.assist.try_borrow_mut() {
            *s = None;
        }
        return false;
    };
    shared.overlay.show(&view, anchor, owner);
    if !shared.overlay.is_visible() {
        hide_assist_overlay(shared);
        return false;
    }
    true
}

/// A2: áp gợi ý của lỗi `issue_index`. Trả `true` = đã xử lý phím (overlay đóng);
/// `false` = không sửa được (fail-safe — chỉ gợi ý, D12).
#[cfg(windows)]
pub fn apply_assist_suggestion(
    shared: &Rc<TsfShared>,
    ctx: Option<&ITfContext>,
    issue_index: usize,
) -> bool {
    let taken = shared
        .assist
        .try_borrow_mut()
        .ok()
        .and_then(|mut slot| slot.take());
    hide_assist_overlay(shared);
    let Some(active) = taken else {
        return false;
    };
    // Backspace+Type cần edit session; không có ctx = không sửa (không đoán).
    let Some(ctx) = ctx else {
        return false;
    };
    if let (Some(range), Some(doc_rpt)) =
        (active.selection.as_ref(), active.document_report.as_ref())
    {
        let Some((fixed, fixes)) =
            crate::assist::apply_document_selection_single(&active.sentence, doc_rpt, issue_index)
        else {
            return false;
        };
        if let Some(edit) = doc_rpt.edits.get(issue_index) {
            if let Some(repl) = edit
                .replacement
                .as_deref()
                .filter(|s| !s.is_empty() && *s != edit.original)
            {
                if let Ok(mut drive) = shared.drive.try_borrow_mut() {
                    drive.style_note_correction(&edit.original, repl);
                }
            }
        }
        return crate::selection_check::request_apply_selection_fix(
            shared,
            &active.ctx,
            range,
            &active.sentence,
            &fixed,
            fixes,
        );
    }
    // Số glyph cần xoá do **core** tính trên câu của ta (D27) — không tự đổi
    // char → glyph ở adapter.
    let plan = {
        let Ok(thread) = shared.thread.try_borrow() else {
            return false;
        };
        let glyph_len = |text: &str| thread.engine.glyph_len_of(text);
        // Ngữ nghĩa `Fix` quyết định theo **kind** FFI (mỗi lỗi trong `view` mang
        // kind): `Fix::Delete` (L3/lặp từ) ⇒ **xoá** span; `Fix::Replace` ⇒
        // **thay** span bằng gợi ý. KHÔNG đoán bằng text (Q-2: so sánh
        // `span.to_lowercase() == suggest.to_lowercase()` làm L6 rơi vào nhánh xoá
        // ⇒ mất 1 ký tự).
        plan_fix(&active.view, issue_index, glyph_len)
    };
    let Some(plan) = plan else {
        return false; // không có gợi ý / gợi ý vô nghĩa → chỉ hiển thị (A1)
    };
    // P7 (vòng 57): user CHẤP NHẬN suggestion → học cặp sai→đúng (G8: chỉ
    // từ/cụm trong span, đã có guard validation phía engine). Chỉ học Replace
    // (Delete không có "đúng" thay thế).
    if plan.delete_chars > 0 {
        let from: String = active
            .sentence
            .chars()
            .skip(
                active
                    .sentence
                    .chars()
                    .count()
                    .saturating_sub(plan.delete_chars),
            )
            .collect();
        let to: String = plan.replacement.iter().collect();
        if let Ok(mut drive) = shared.drive.try_borrow_mut() {
            drive.style_note_correction(&from, &to);
        }
    }
    if let Some(range) = active.selection.clone() {
        let head_len = active
            .sentence
            .chars()
            .count()
            .saturating_sub(plan.delete_chars);
        let head: String = active.sentence.chars().take(head_len).collect();
        let fixed = head + &plan.replacement.iter().collect::<String>();
        // Đường cũ (vùng chọn ngắn, không qua SEL-1): đúng MỘT lỗi được áp.
        return crate::selection_check::request_apply_selection_fix(
            shared,
            &active.ctx,
            &range,
            &active.sentence,
            &fixed,
            1,
        );
    }
    let session: ITfEditSession =
        ApplyAssistFixSession::new(shared.clone(), ctx.clone(), active, plan).into();
    request_fix_after_settle(shared, ctx, session)
}

/// Xin edit session: ưu tiên đồng bộ (biết ngay kết quả); TSF từ chối thì xin
/// bất đồng bộ. `false` = không session nào được cấp.
#[cfg(windows)]
pub(crate) fn request_sync_or_async(ctx: &ITfContext, tid: u32, session: &ITfEditSession) -> bool {
    // SAFETY: `ctx`/`session` hợp lệ trong callback của TSF.
    let hr = unsafe { ctx.RequestEditSession(tid, session, TF_ES_SYNC | TF_ES_READWRITE) };
    if matches!(hr, Ok(code) if code.is_ok()) {
        return true;
    }
    matches!(
        unsafe { ctx.RequestEditSession(tid, session, TF_ES_ASYNCDONTCARE | TF_ES_READWRITE) },
        Ok(code) if code.is_ok()
    )
}

// ---------------------------------------------------------------------------
// AS-031 (A2) — sửa MỘT từ bằng Backspace+Type (D12/D22/D27)
// ---------------------------------------------------------------------------

/// Session áp dụng sửa lỗi ngữ pháp một từ (AS-031 · A2 / D12).
///
/// **D22:** chỉ Backspace+Type — lùi `delete_glyphs` glyph (D27) rồi gõ lại
/// `suggestion + đuôi` **nguyên văn** từ buffer của core; **không**
/// `SelectionReplace`. Cả xoá lẫn gõ lại nằm trong **một** edit session ⇒
/// Ctrl+Z hoàn tác trọn một lần.
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct ApplyAssistFixSession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    /// Model + câu + caret đã chụp lúc hiện overlay (precondition D12).
    active: ActiveAssist,
    plan: FixPlan,
    /// Câu đầy đủ sau fix (head + replacement) — re-check sau session.
    fixed_sentence: String,
}

/// Vòng 28 — re-check sau khi A2/A3 sửa xong: chạy `check_text` trên câu
/// đầy đủ đã sửa (head giữ nguyên + đuôi mới), còn lỗi thì hiện lại panel
/// với tổng lỗi mới; sạch thì panel giữ ẩn. `was_auto_fix` = chỉ lần tự sửa
/// tự động của Mode 2 mới tôn trọng `hide_on_auto_fix`; người dùng chủ động
/// sửa (A2 / nút "Sửa tất cả") vẫn hiện lại nếu còn lỗi.
#[cfg(windows)]
pub(crate) fn recheck_after_fix(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    ec: u32,
    fixed_sentence: &str,
    was_auto_fix: bool,
) {
    let (auto_capitalize, hide_on_auto_fix, mode2) = {
        let Ok(thread) = shared.thread.try_borrow() else {
            return;
        };
        (
            thread.auto_capitalize(),
            thread.assist_display_hide_on_auto_fix(),
            crate::assist::mode2_auto_fix_enabled(thread.assist_mode()),
        )
    };
    if was_auto_fix && mode2 && hide_on_auto_fix {
        return; // người dùng chọn ẩn panel khi auto-fix đang chạy
    }
    // Câu đầy đủ sau fix = phần đầu giữ nguyên + đuôi mới (engine đã reset,
    // không đọc lại buffer — ta BIẾT chắc text vừa ghi).
    let Some(new_check) = super::assist::check_text(fixed_sentence, auto_capitalize) else {
        return; // câu sạch → panel giữ ẩn
    };
    let _ = show_assist_overlay_with_recheck(shared, ctx, ec, &new_check, true);
}

#[cfg(windows)]
impl ApplyAssistFixSession {
    pub fn new(
        shared: Rc<TsfShared>,
        ctx: ITfContext,
        active: ActiveAssist,
        plan: FixPlan,
    ) -> Self {
        // Câu sau fix = head (giữ nguyên trước issue.start) + đuôi mới.
        let head_len = active.sentence.chars().count() - plan.delete_chars;
        let head: String = active.sentence.chars().take(head_len).collect();
        let fixed = head + &plan.replacement.iter().collect::<String>();
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            active,
            plan,
            fixed_sentence: fixed,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for ApplyAssistFixSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let applied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.apply(ec)))
            .unwrap_or(false);
        // Dù sửa được hay không, sau khi session này chạm document thì buffer
        // engine không còn chắc khớp: xoá để phím sau bắt đầu sạch (không lệch);
        // sửa xong thì nạp câu đã sửa làm ngữ cảnh dự đoán (R2-131).
        if applied {
            self.shared.reset_engine_with_tail(&self.fixed_sentence);
        } else {
            self.shared.reset_engine();
        }
        self.shared.clear_assist_undo();
        if applied {
            crate::trace::event(self.shared.tid, format_args!("assist A2 applied"));
            // Vòng 28: re-check câu ĐÃ sửa — sạch thì panel tự tắt (đã ẩn
            // trước session), còn lỗi thì panel cập nhật hiển thị phần còn lại.
            recheck_after_fix(&self.shared, &self.ctx, ec, &self.fixed_sentence, false);
        }
        Ok(())
    }
}

#[cfg(windows)]
impl ApplyAssistFixSession {
    /// Trả `true` = document đã nhận text thay thế. Mọi điều kiện sai → `false`
    /// và **không** đụng document.
    fn apply(&self, ec: u32) -> bool {
        // SAFETY: mọi lời gọi TSF dưới đây nằm trong DoEditSession với `ec` hợp lệ.
        unsafe {
            let Some(sel) = selection_range(&self.ctx, ec) else {
                return false;
            };
            // -- Precondition 1: selection là caret rỗng (không bôi đen) --
            let selection_empty = matches!(sel.IsEmpty(ec), Ok(empty) if empty.as_bool());
            // -- Precondition 2: caret vẫn đúng vị trí đã chụp (chỉ so vị trí) --
            let caret_unchanged = self
                .active
                .caret
                .CompareStart(ec, &sel, TF_ANCHOR_START)
                .map(|c| c == 0)
                .unwrap_or(false)
                && self
                    .active
                    .caret
                    .CompareEnd(ec, &sel, TF_ANCHOR_END)
                    .map(|c| c == 0)
                    .unwrap_or(false);
            // -- Precondition 3: buffer câu của core vẫn là câu lúc hiện overlay
            //    (hoặc popup được dựng ngay từ `recheck_after_fix`, khi đó
            //    Precondition 5 `verify_delete_range` bên dưới xác minh nội dung
            //    thật trong document trước caret). --
            let tail_now = self
                .shared
                .thread
                .try_borrow()
                .ok()
                .map(|t| t.engine.sentence_tail(SENTENCE_MAX_CHARS));
            let buffer_is_ours = assist_buffer_is_ours(
                self.active.from_recheck,
                tail_now.as_deref(),
                &self.active.sentence,
            );

            // -- Precondition 4: text store cho lùi ĐÚNG delete_glyphs glyph --
            let Some(want) = backspace_shift(self.plan.delete_glyphs) else {
                return false; // 0 glyph / tràn i32 → không sửa
            };
            let Ok(del) = sel.Clone() else {
                return false;
            };
            let mut shifted = 0i32;
            let backspace_shift_ok = del
                .ShiftStart(ec, want, &mut shifted, std::ptr::null())
                .is_ok()
                && shifted == want;
            // R2-132: app CUAS (Notepad++…) không cho lùi qua chữ đã commit —
            // hẹn sửa bằng Backspace + WM_CHAR, xác minh document feed lúc giao
            // (thay cho `caret_unchanged`/snapshot không đọc được qua TSF).
            if !backspace_shift_ok && selection_empty && buffer_is_ours {
                let keep = self
                    .active
                    .sentence
                    .chars()
                    .count()
                    .saturating_sub(self.plan.delete_chars);
                let tail: String = self.active.sentence.chars().skip(keep).collect();
                let replacement: String = self.plan.replacement.iter().collect();
                if crate::cuas::schedule_tail_fix(
                    self.shared.tid,
                    &self.ctx,
                    &tail,
                    self.plan.delete_glyphs,
                    &replacement,
                ) {
                    return false; // đã hẹn — DoEditSession reset engine như mọi lần
                }
            }

            let pre = FixPrecondition {
                selection_empty,
                caret_unchanged,
                buffer_is_ours,
                backspace_shift_ok,
            };
            if !can_apply_fix(pre) {
                crate::trace::event(self.shared.tid, format_args!("assist A2 skip: pre"));
                return false;
            }

            // Chụp vùng sắp xoá để hoàn tác nếu gõ lại thất bại TRƯỚC khi text
            // mới vào document (R2-103). 1 glyph ≤ 2 UTF-16 unit (emoji) → 2×.
            let mut buf = vec![0u16; self.plan.delete_glyphs as usize * 2 + 2];
            let mut fetched = 0u32;
            let Some(snapshot) = del
                .GetText(ec, 0, &mut buf, &mut fetched)
                .ok()
                .map(|_| buf[..(fetched as usize).min(buf.len())].to_vec())
                .filter(|text| !text.is_empty())
            else {
                // Không đọc được vùng sắp xoá ⇒ **không xác minh được ⇒ không sửa**
                // (D12 fail-safe) — và không có bản sao để hoàn tác.
                crate::trace::event(self.shared.tid, format_args!("assist A2 skip: no snapshot"));
                return false;
            };

            // -- Precondition 5 (R-2): vùng sắp xoá phải **đúng** là đuôi câu mà
            //    engine biết (chúng ta tự gõ). Lệch ⇒ caret không ở cuối câu
            //    (user bấm chuột đặt caret chỗ khác, app tự sửa…) ⇒ KHÔNG xoá.
            let expected = expected_tail(&self.active.sentence, self.plan.delete_chars);
            if !verify_delete_range(&snapshot, &expected, self.plan.delete_glyphs) {
                crate::trace::event(
                    self.shared.tid,
                    format_args!("assist A2 skip: tail mismatch"),
                );
                return false;
            }

            // -- Backspace: xoá đúng vùng từ issue.start tới hết câu --
            let empty = [0u16; 1];
            if del.SetText(ec, 0, &empty[..0]).is_err() {
                return false;
            }

            // -- Type: gõ lại `suggestion + đuôi` qua composition --
            let inserted = (|| -> Result<()> {
                let ctxcomp: ITfContextComposition = self.ctx.cast()?;
                let sink: ITfCompositionSink = CompSink::new(Rc::downgrade(&self.shared)).into();
                let start = sel.Clone()?;
                let comp = ctxcomp.StartComposition(ec, &start, &sink)?;
                let range = comp.GetRange()?;
                let wide = to_wide_nul(&self.plan.replacement);
                range.SetText(ec, 0, &wide[..wide.len() - 1])?;
                // KHÔNG gắn display attribute: text này là text thật của app,
                // không được đổi format (D4) — gạch đỏ chỉ nằm trong overlay.
                set_caret_after(&self.ctx, ec, &range);
                // Text đã vào document: lỗi EndComposition KHÔNG kích hoạt hoàn
                // tác (R2-103) — app kết thúc composition là nguyên nhân thường
                // gặp, hoàn tác lúc này sẽ nhân đôi chữ.
                let _ = comp.EndComposition(ec);
                Ok(())
            })();

            if inserted.is_err() {
                crate::trace::event(self.shared.tid, format_args!("assist A2 restore"));
                let _ = del.SetText(ec, 0, &snapshot);
                set_caret_after(&self.ctx, ec, &del);
                return false;
            }
            true
        }
    }
}

/// Số UTF-16 unit phải lùi (âm) để Backspace đúng `delete_glyphs` glyph; `None`
/// = 0 hoặc vượt `i32` ⇒ **không sửa** (fail-safe).
#[cfg(windows)]
fn backspace_shift(delete_glyphs: u32) -> Option<i32> {
    if delete_glyphs == 0 {
        return None;
    }
    i32::try_from(delete_glyphs).ok().map(|n| -n)
}

/// Đuôi câu (Unicode) mà engine biết: `delete_chars` ký tự cuối của `sentence`.
///
/// `delete_chars` do `plan_fix` tính từ **đuôi** của câu lúc hiện overlay ⇒
/// đuôi `sentence` chính là vùng sắp xoá (D12 · R-2).
#[cfg(windows)]
fn expected_tail(sentence: &str, delete_chars: usize) -> String {
    let chars: Vec<char> = sentence.chars().collect();
    let take = delete_chars.min(chars.len());
    chars[chars.len() - take..].iter().collect()
}

/// **Xác minh vùng sắp xoá** (R-2 · D12 fail-safe).
///
/// `snapshot` = text thật trong document (UTF-16) của vùng sắp lùi `delete_glyphs`
/// code unit; `expected` = đuôi câu mà **engine** biết (Unicode).
///
/// - Không đọc được / lệch ⇒ **không sửa** (fail-safe): đây là chốt chặn
///   "xoá nhầm text lạ" khi engine buffer stale (user bấm chuột đặt caret chỗ
///   khác rồi gõ `.`).
/// - `expected` là **Unicode**, document chứa **glyph** theo bảng mã xuất. Với
///   `unicode_precomposed` (mặc định) 1 char = 1 code unit nên so trực tiếp;
///   bảng mã khác (TCVN3/VNI/Unicode tổ hợp) ⇒ số code unit lệch ⇒ **không
///   xác minh được ⇒ không sửa** (an toàn hơn là sửa nhầm).
#[cfg(windows)]
fn verify_delete_range(snapshot: &[u16], expected: &str, delete_glyphs: u32) -> bool {
    if snapshot.is_empty() || delete_glyphs == 0 {
        return false; // vùng rỗng ⇒ không xác minh được ⇒ không sửa
    }
    let expected_utf16: Vec<u16> = expected.encode_utf16().collect();
    if expected_utf16.len() != delete_glyphs as usize {
        return false; // số glyph ≠ số code unit ⇒ không xác minh được
    }
    snapshot == expected_utf16.as_slice()
}

// ---------------------------------------------------------------------------
// AS-050 (A3) — tự sửa cả câu bằng Backspace+Type (Mode 2 / Precondition D12)
// ---------------------------------------------------------------------------

/// Session áp dụng tự sửa cả câu (AS-050 · Mode 2 / A3).
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct ApplySentenceFixSession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    check: AssistCheck,
    plan: SentenceFixPlan,
    /// Câu đầy đủ sau fix (head + replacement) — re-check sau session.
    fixed_sentence: String,
    from_recheck: bool,
    was_auto_fix: bool,
}

#[cfg(windows)]
impl ApplySentenceFixSession {
    pub fn new(
        shared: Rc<TsfShared>,
        ctx: ITfContext,
        check: AssistCheck,
        plan: SentenceFixPlan,
        from_recheck: bool,
        was_auto_fix: bool,
    ) -> Self {
        // Câu sau fix = head (trước delete_from) + đuôi đã sửa.
        let head: String = check.sentence.chars().take(plan.delete_from).collect();
        let fixed = head + &plan.replacement.iter().collect::<String>();
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            check,
            plan,
            fixed_sentence: fixed,
            from_recheck,
            was_auto_fix,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for ApplySentenceFixSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.apply_outcome(ec)))
                .unwrap_or(FixOutcome::Skipped);
        if outcome == FixOutcome::Applied {
            recheck_after_fix(
                &self.shared,
                &self.ctx,
                ec,
                &self.fixed_sentence,
                self.was_auto_fix,
            );
        }
        Ok(())
    }
}

/// Kết quả một lần sửa câu (A3) — R2-132: app CUAS sửa qua đường hẹn
/// (`cuas.rs`), kết quả thật quyết định lúc giao.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FixOutcome {
    /// Document đã nhận bản sửa trong session này.
    Applied,
    /// Đã hẹn sửa qua đường CUAS (xác minh document feed lúc giao).
    Scheduled,
    /// Không sửa (precondition sai) — document không bị đụng.
    Skipped,
}

#[cfg(windows)]
impl ApplySentenceFixSession {
    pub fn apply(&self, ec: u32) -> bool {
        self.apply_outcome(ec) == FixOutcome::Applied
    }

    pub(crate) fn apply_outcome(&self, ec: u32) -> FixOutcome {
        unsafe {
            // Trace chẩn đoán: chỉ MÃ lý do + số đếm, không chữ (S2).
            let skip = |why: std::fmt::Arguments| {
                crate::trace::event(self.shared.tid, format_args!("assist A3 skip: {why}"));
                FixOutcome::Skipped
            };
            let Some(sel) = selection_range(&self.ctx, ec) else {
                return skip(format_args!("no selection"));
            };
            // Precondition 1: selection là caret rỗng (không bôi đen)
            let selection_empty = matches!(sel.IsEmpty(ec), Ok(empty) if empty.as_bool());
            if !selection_empty {
                return skip(format_args!("selection not empty"));
            }

            // Precondition 2: buffer câu của core vẫn là câu đang kiểm tra (D8/D12)
            // (hoặc popup đến từ `recheck_after_fix` và Precondition D12
            // `verify_delete_range` bên dưới xác minh nội dung thật trong document).
            let buffer_is_ours = self.from_recheck
                || self
                    .shared
                    .thread
                    .try_borrow()
                    .map(|t| t.engine.sentence_tail(SENTENCE_MAX_CHARS) == self.check.sentence)
                    .unwrap_or(false);
            if !buffer_is_ours {
                return skip(format_args!("buffer changed"));
            }

            // Precondition 3: text store cho lùi đúng delete_glyphs glyph
            let Some(want) = backspace_shift(self.plan.delete_glyphs) else {
                return skip(format_args!("glyphs"));
            };
            let Ok(del) = sel.Clone() else {
                return FixOutcome::Skipped;
            };
            let mut shifted = 0i32;
            let shift_hr = del.ShiftStart(ec, want, &mut shifted, std::ptr::null());
            if shift_hr.is_err() || shifted != want {
                // R2-132: app CUAS (Notepad++…) không cho lùi qua chữ đã commit
                // ⇒ hẹn sửa bằng Backspace + WM_CHAR, xác minh lúc giao.
                let replacement: String = self.plan.replacement.iter().collect();
                if crate::cuas::schedule_tail_fix(
                    self.shared.tid,
                    &self.ctx,
                    &self.plan.original_tail,
                    self.plan.delete_glyphs,
                    &replacement,
                ) {
                    // Nạp sẵn câu đã sửa (lạc quan): việc giao sau tự xác minh
                    // document feed; phím tắt bấm tiếp vẫn dự đoán theo ngữ cảnh.
                    self.shared.reset_engine_with_tail(&self.fixed_sentence);
                    return FixOutcome::Scheduled;
                }
                return skip(format_args!(
                    "shift {shifted}/{want} hr={:?}",
                    shift_hr.err().map(|e| e.code())
                ));
            }

            // Chụp vùng sắp xoá để snapshot/hoàn tác
            let mut buf = vec![0u16; self.plan.delete_glyphs as usize * 2 + 2];
            let mut fetched = 0u32;
            let snapshot = del
                .GetText(ec, 0, &mut buf, &mut fetched)
                .ok()
                .map(|_| buf[..(fetched as usize).min(buf.len())].to_vec())
                .filter(|text| !text.is_empty());

            // Precondition D12 (an toàn văn bản): Vùng sắp xoá trong document phải khớp chính xác
            // với đoạn câu đuôi gốc mà engine đã phân tích (chống trường hợp dời chuột sang vị trí khác).
            // R-2: đọc được snapshot + số glyph khớp số code unit mới được so; lệch
            // ⇒ **không xác minh được ⇒ không sửa** (fail-safe, D12).
            let Some(snapshot) = snapshot else {
                crate::trace::event(self.shared.tid, format_args!("assist A3 skip: no snapshot"));
                return FixOutcome::Skipped;
            };
            if !verify_delete_range(&snapshot, &self.plan.original_tail, self.plan.delete_glyphs) {
                crate::trace::event(
                    self.shared.tid,
                    format_args!("assist A3 skip: tail mismatch"),
                );
                return FixOutcome::Skipped;
            }

            // Backspace: xoá đúng vùng cần thay
            let empty = [0u16; 1];
            if let Err(e) = del.SetText(ec, 0, &empty[..0]) {
                return skip(format_args!("delete hr={:?}", e.code()));
            }

            // Type: gõ lại replacement qua composition
            let inserted = (|| -> Result<()> {
                let ctxcomp: ITfContextComposition = self.ctx.cast()?;
                let sink: ITfCompositionSink = CompSink::new(Rc::downgrade(&self.shared)).into();
                let start = sel.Clone()?;
                let comp = ctxcomp.StartComposition(ec, &start, &sink)?;
                let range = comp.GetRange()?;
                let wide = to_wide_nul(&self.plan.replacement);
                range.SetText(ec, 0, &wide[..wide.len() - 1])?;
                set_caret_after(&self.ctx, ec, &range);
                let _ = comp.EndComposition(ec);
                Ok(())
            })();

            if inserted.is_err() {
                crate::trace::event(self.shared.tid, format_args!("assist A3 restore"));
                let _ = del.SetText(ec, 0, &snapshot);
                set_caret_after(&self.ctx, ec, &del);
                return FixOutcome::Skipped;
            }

            // Lưu trạng thái hoàn tác (Ctrl+Z trong 5 giây)
            let repl_str: String = self.plan.replacement.iter().collect();
            // R-11: không đếm được glyph ⇒ **không lưu** state hoàn tác (số glyph
            // sai ⇒ hoàn tác xoá lệch vị trí). Fail-safe: bỏ undo còn hơn xoá nhầm.
            let repl_glyphs = self
                .shared
                .thread
                .try_borrow()
                .map(|t| t.engine.glyph_len_of(&repl_str) as u32)
                .unwrap_or(0);

            if repl_glyphs > 0 {
                if let Ok(mut undo_slot) = self.shared.assist_undo.try_borrow_mut() {
                    *undo_slot = Some(AssistUndoState::new(
                        self.plan.original_tail.clone(),
                        repl_str.clone(),
                        repl_glyphs,
                        self.plan.fixed_count,
                    ));
                }
            }

            // Buffer engine = câu đã sửa (đúng document trước caret) — R2-131.
            self.shared.reset_engine_with_tail(&self.fixed_sentence);

            // Toast khay DUY NHẤT của assist (vòng 26): Mode 2 vừa TỰ sửa —
            // cooldown 60 s, chỉ mang số lỗi (S2 — không log nội dung câu).
            // Người dùng tự bấm sửa (nút/phím tắt) thì không toast (R2-131).
            if self.was_auto_fix {
                super::assist::notify_auto_fixed(self.plan.fixed_count);
            }
            crate::trace::event(
                self.shared.tid,
                format_args!("assist A3 applied: {} issues", self.plan.fixed_count),
            );

            FixOutcome::Applied
        }
    }
}

// ---------------------------------------------------------------------------
// AS-050 — Hoàn tác tự sửa cả câu qua Ctrl+Z
// ---------------------------------------------------------------------------

/// Áp dụng hoàn tác tự sửa cả câu nếu còn trong 5 giây. Trả `true` nếu đã xử lý.
///
/// R-3 (undo destructive):
/// - **Không `take()` state khi chưa chắc chắn**: nếu TSF không cấp edit session
///   thì state phải còn nguyên (và phím Ctrl+Z phải tới app) — nuốt phím mà
///   không hoàn tác được là mất chức năng Undo của app.
/// - Chỉ xoá state khi hoàn tác **đã áp dụng** thành công.
#[cfg(windows)]
pub fn apply_assist_undo(shared: &Rc<TsfShared>, ctx: &ITfContext) -> bool {
    // Peek (không take) — state chỉ bị xoá khi thực sự áp dụng được.
    let state = shared
        .assist_undo
        .try_borrow()
        .ok()
        .and_then(|slot| slot.clone());
    let Some(state) = state else {
        return false;
    };
    if !state.is_valid() {
        // Hết hạn 5 s ⇒ xoá state, để Ctrl+Z tới app (không nuốt phím).
        shared.clear_assist_undo();
        return false;
    }
    let result = Rc::new(Cell::new(None));
    let session: ITfEditSession =
        ApplyAssistUndoSession::new(shared.clone(), ctx.clone(), state, result.clone()).into();
    // Ưu tiên đồng bộ: biết ngay kết quả áp dụng (không áp được ⇒ trả false ⇒
    // phím tới app, Ctrl+Z của app vẫn chạy).
    // SAFETY: ctx/session hợp lệ trong callback của TSF.
    let hr = unsafe { ctx.RequestEditSession(shared.tid, &session, TF_ES_SYNC | TF_ES_READWRITE) };
    match (hr, result.get()) {
        (Ok(code), Some(applied)) if code.is_ok() => {
            if applied {
                shared.clear_assist_undo();
            }
            return applied;
        }
        _ => {}
    }
    // Không chạy được đồng bộ ⇒ thử bất đồng bộ. Nếu cũng không được ⇒ **không
    // nuốt phím** (trả false) và **giữ state** cho lần sau.
    let granted = matches!(
        unsafe { ctx.RequestEditSession(shared.tid, &session, TF_ES_ASYNCDONTCARE | TF_ES_READWRITE) },
        Ok(code) if code.is_ok()
    );
    if granted {
        // Audit vòng 1 (W3): KHÔNG xoá state ngay khi session được cấp bất đồng bộ
        // — kết quả áp dụng chỉ biết khi `DoEditSession` chạy; session tự xoá
        // state khi hoàn tác thành công. Xoá sớm ⇒ session fail thì vừa nuốt
        // phím Ctrl+Z vừa mất khả năng hoàn tác. State còn sót sẽ tự hết hạn
        // sau 5 s (`AssistUndoState::is_valid`).
        true
    } else {
        false
    }
}

/// Session hoàn tác tự sửa cả câu bằng Backspace+Type (AS-050).
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct ApplyAssistUndoSession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    undo: AssistUndoState,
    /// Kết quả áp dụng (`Some(true)` = đã hoàn tác) — để caller biết có nên
    /// nuốt phím hay không (R-3).
    result: Rc<Cell<Option<bool>>>,
}

#[cfg(windows)]
impl ApplyAssistUndoSession {
    pub fn new(
        shared: Rc<TsfShared>,
        ctx: ITfContext,
        undo: AssistUndoState,
        result: Rc<Cell<Option<bool>>>,
    ) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            undo,
            result,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for ApplyAssistUndoSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let applied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.apply(ec)))
            .unwrap_or(false);
        self.shared.reset_engine();
        // W3: session tự xoá state khi hoàn tác THÀNH CÔNG — đúng cho cả đường
        // đồng bộ lẫn bất đồng bộ (nhánh bất đồng bộ của caller không chờ biết
        // kết quả ⇒ chỉ session nơi này biết và được phép xoá; dự phòng cho
        // đường đồng bộ, `clear_assist_undo` idempotent).
        if applied {
            self.shared.clear_assist_undo();
        }
        self.result.set(Some(applied));
        if applied {
            crate::trace::event(self.shared.tid, format_args!("assist A3 undo applied"));
        }
        Ok(())
    }
}

#[cfg(windows)]
impl ApplyAssistUndoSession {
    fn apply(&self, ec: u32) -> bool {
        unsafe {
            let Some(sel) = selection_range(&self.ctx, ec) else {
                return false;
            };
            if !matches!(sel.IsEmpty(ec), Ok(empty) if empty.as_bool()) {
                return false;
            }
            let Some(want) = backspace_shift(self.undo.replacement_glyphs) else {
                return false;
            };
            let Ok(del) = sel.Clone() else {
                return false;
            };
            let mut shifted = 0i32;
            if del
                .ShiftStart(ec, want, &mut shifted, std::ptr::null())
                .is_err()
                || shifted != want
            {
                return false;
            }

            // R-3 (fail-safe): vùng sắp xoá phải **đúng** là text ta vừa gõ lại
            // sau khi sửa. Nếu người dùng đã gõ thêm (hoặc app tự sửa) ⇒ vùng
            // này không còn là của ta ⇒ **không xoá** (tránh nuốt chữ người dùng).
            let mut buf = vec![0u16; self.undo.replacement_glyphs as usize * 2 + 2];
            let mut fetched = 0u32;
            let Some(snapshot) = del
                .GetText(ec, 0, &mut buf, &mut fetched)
                .ok()
                .map(|_| buf[..(fetched as usize).min(buf.len())].to_vec())
                .filter(|text| !text.is_empty())
            else {
                return false; // không đọc được ⇒ không xác minh được ⇒ không xoá
            };
            if !verify_delete_range(
                &snapshot,
                &self.undo.replacement,
                self.undo.replacement_glyphs,
            ) {
                crate::trace::event(
                    self.shared.tid,
                    format_args!("assist A3 undo skip: mismatch"),
                );
                return false;
            }

            let empty = [0u16; 1];
            if del.SetText(ec, 0, &empty[..0]).is_err() {
                return false;
            }
            let inserted = (|| -> Result<()> {
                let ctxcomp: ITfContextComposition = self.ctx.cast()?;
                let sink: ITfCompositionSink = CompSink::new(Rc::downgrade(&self.shared)).into();
                let start = sel.Clone()?;
                let comp = ctxcomp.StartComposition(ec, &start, &sink)?;
                let range = comp.GetRange()?;
                let chars: Vec<char> = self.undo.original_tail.chars().collect();
                let wide = to_wide_nul(&chars);
                range.SetText(ec, 0, &wide[..wide.len() - 1])?;
                set_caret_after(&self.ctx, ec, &range);
                let _ = comp.EndComposition(ec);
                Ok(())
            })();
            if inserted.is_err() {
                // Gõ lại thất bại ⇒ hoàn tác phần đã xoá (không mất chữ).
                crate::trace::event(self.shared.tid, format_args!("assist A3 undo restore"));
                let _ = del.SetText(ec, 0, &snapshot);
                set_caret_after(&self.ctx, ec, &del);
                return false;
            }
            inserted.is_ok()
        }
    }
}

/// Chốt composition đang mở (nguyên văn, KHÔNG reset engine) rồi hẹn chạy `then` sau
/// `DEFERRED_FIX_MS` — đường chung cho click "Sửa tất cả"/áp một gợi ý khi popup hiện
/// giữa từ đang gõ. Cùng lý do với `hotkey_fix_sentence` (R2-135: Monaco vẽ lại textarea
/// bất đồng bộ nên không sửa ngay trong session chốt).
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct SettleThenFixSession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    then: RefCell<Option<ITfEditSession>>,
}

#[cfg(windows)]
impl SettleThenFixSession {
    pub fn new(shared: Rc<TsfShared>, ctx: ITfContext, then: ITfEditSession) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            then: RefCell::new(Some(then)),
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for SettleThenFixSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let shared = &self.shared;
            let comp = shared
                .composition
                .try_borrow_mut()
                .ok()
                .and_then(|mut c| c.take());
            if let Some(c) = comp {
                // SAFETY: trong DoEditSession với ec hợp lệ; composition của TIP.
                let _ = unsafe { c.EndComposition(ec) };
            }
            if let Ok(mut text) = shared.comp_text.try_borrow_mut() {
                text.clear();
            }
            let then = self.then.borrow_mut().take();
            let scheduled = then
                .map(|s| schedule_deferred_fix(shared, &self.ctx, s))
                .unwrap_or(false);
            crate::trace::event(
                shared.tid,
                format_args!("assist settle-then-fix: scheduled={scheduled}"),
            );
            if !scheduled {
                shared.reset_engine();
            }
        }));
        Ok(())
    }
}

/// Xin chạy `fix` an toàn: composition đang mở (popup hiện giữa từ) ⇒ chốt trước rồi sửa
/// hẹn giờ; không composing ⇒ chạy ngay như cũ.
#[cfg(windows)]
fn request_fix_after_settle(shared: &Rc<TsfShared>, ctx: &ITfContext, fix: ITfEditSession) -> bool {
    if !shared.is_composing() {
        return request_sync_or_async(ctx, shared.tid, &fix);
    }
    let settle: ITfEditSession = SettleThenFixSession::new(shared.clone(), ctx.clone(), fix).into();
    request_sync_or_async(ctx, shared.tid, &settle)
}

/// Commit composition đang mở (nguyên văn) và dọn model + engine. KHÔNG dời
/// caret: khi self-heal, người dùng vừa click sang chỗ khác và từ mới phải bắt
/// đầu đúng tại đó; khi gõ bình thường caret vốn đã ở cuối composition.
#[cfg(windows)]
fn finish(ec: u32, comp: &mut Option<ITfComposition>, shared: &TsfShared) {
    // P8 (vòng 55): dead-key state thuộc OS keyboard thread của field cũ —
    // composition kết thúc/focus đổi phải disarm để letter kế không bị
    // forward nhầm (OS dead-key đã hủy theo context).
    shared.dead_key_armed.set(false);
    if let Some(c) = comp.take() {
        // SAFETY: đang ở trong DoEditSession với ec hợp lệ.
        let _ = unsafe { c.EndComposition(ec) };
    }
    if let Ok(mut text) = shared.comp_text.try_borrow_mut() {
        text.clear();
    }
    shared.reset_engine();
}

// ---- SF-17a/c + SF-23b: session điều khiển TSF (đường gõ duy nhất, `crate::drive`) ----

/// E130 (G19): dữ liệu học của engine trong session lên khay mỗi 20 phím chữ/Backspace (R2-120h — không spawn
/// IPC mỗi phím; khay gộp vào `config.json`, kết nối sandbox chỉ gửi bộ đếm RSI — G8).
#[cfg(windows)]
fn drive_style_drain(shared: &TsfShared, vk: u32, ch: u32, mods: u32) {
    if !crate::drive::counts_for_style_drain(vk, ch, mods) {
        return;
    }
    let (next, due) = style_drain_due(shared.style_key_counter.get());
    shared.style_key_counter.set(next);
    if due {
        let json = shared
            .drive
            .try_borrow_mut()
            .map(|mut d| d.style_drain_json())
            .unwrap_or_default();
        crate::ipc_client::send_style_update_async(json);
    }
}

/// E257: quyết định chiến lược xoá `delete_before > 0` trước composition khi áp kế hoạch TSF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeleteBeforeStrategy {
    /// Không có `delete_before`: đi đường bình thường.
    None,
    /// TSF lùi đủ `delete_before` và (không có composition hoặc `ITfComposition::ShiftStart` thành công).
    TsfAtomic,
    /// TSF lùi đủ `delete_before` nhưng `ITfComposition::ShiftStart` bị ứng dụng từ chối khi `end == true`:
    /// xoá rỗng + đóng composition trước rồi xoá `delete_before` và chèn văn bản mới bằng TSF.
    TsfCloseThenReplace,
    /// App CUAS không lùi được qua chữ đã commit bằng TSF: xác minh đuôi qua control rồi xoá rỗng composition
    /// (nếu có) và giao việc thay đuôi cho `cuas::schedule_tail_fix` (E217 + E257).
    CuasSchedule,
    /// App TSF không phải CUAS (Chromium/Electron/WebView2…) có `ShiftStart` không lùi đủ khi `end == true`
    /// (vd. `=15000000bc` + Tab trong Antigravity/Claude/Chrome/VS Code): xoá rỗng + đóng composition trước,
    /// rồi giao việc bơm `VK_BACK` × `delete_before` (`OWN_KEY`) + `WM_CHAR` trên luồng UI.
    DirectBackAndChar,
    /// Không đủ điều kiện an toàn ⇒ fail-open, không xoá nhầm chữ của ứng dụng.
    FailOpen,
}

/// E257: hàm thuần chọn chiến lược xử lý `delete_before` (test được trên mọi OS, không cần COM).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub(crate) fn select_delete_before_strategy(
    delete_before: u16,
    end: bool,
    cursor_left: u16,
    has_text: bool,
    has_comp: bool,
    is_transitory: bool,
    tsf_shifted_ok: bool,
    tsf_extend_comp_ok: bool,
    cuas_tail_ok: bool,
    direct_target_ok: bool,
) -> DeleteBeforeStrategy {
    if delete_before == 0 {
        return DeleteBeforeStrategy::None;
    }
    if tsf_shifted_ok {
        if !has_comp || tsf_extend_comp_ok {
            return DeleteBeforeStrategy::TsfAtomic;
        }
        return if end {
            DeleteBeforeStrategy::TsfCloseThenReplace
        } else {
            DeleteBeforeStrategy::FailOpen
        };
    }
    if !end || cursor_left != 0 || !has_text {
        return DeleteBeforeStrategy::FailOpen;
    }
    if is_transitory {
        return if cuas_tail_ok {
            DeleteBeforeStrategy::CuasSchedule
        } else {
            DeleteBeforeStrategy::FailOpen
        };
    }
    if usize::from(delete_before) <= 64 && direct_target_ok {
        DeleteBeforeStrategy::DirectBackAndChar
    } else {
        DeleteBeforeStrategy::FailOpen
    }
}

/// E257: kiểm tra TSF text store có lùi được đủ `delete_before` ký tự trước điểm neo không (chỉ đọc).
#[cfg(windows)]
fn tsf_can_shift_before(
    ec: u32,
    sel: &ITfRange,
    comp: Option<&ITfComposition>,
    delete_before: u16,
) -> bool {
    if delete_before == 0 {
        return true;
    }
    // SAFETY: trong DoEditSession với `ec` hợp lệ; chỉ dò trên bản sao của range, không đổi document.
    unsafe {
        let anchor = match comp {
            Some(c) => match c.GetRange() {
                Ok(r) => r,
                Err(_) => return false,
            },
            None => match sel.Clone() {
                Ok(r) => r,
                Err(_) => return false,
            },
        };
        let mut shifted = 0i32;
        anchor
            .Clone()
            .and_then(|r| {
                r.Collapse(ec, TF_ANCHOR_START)?;
                r.ShiftStart(
                    ec,
                    -i32::from(delete_before),
                    &mut shifted,
                    std::ptr::null(),
                )
            })
            .is_ok()
            && shifted == -i32::from(delete_before)
    }
}

/// E257: xoá rỗng phần composition hiện hành và đóng composition ngay để chỉ còn đúng phần chữ đã commit.
/// Chỉ gỡ `*comp` khi cả `SetText` lẫn `EndComposition` đều thành công; lỗi ⇒ caller huỷ việc đã hẹn.
#[cfg(windows)]
fn clear_and_end_composition(ec: u32, comp: &mut Option<ITfComposition>) -> Result<()> {
    let Some(c) = comp.as_ref() else {
        return Ok(());
    };
    let empty = [0u16; 1];
    // SAFETY: gọi trong DoEditSession với `ec` hợp lệ.
    unsafe {
        let range = c.GetRange()?;
        range.SetText(ec, 0, &empty[..0])?;
        c.EndComposition(ec)?;
    }
    *comp = None;
    Ok(())
}

/// Áp các kế hoạch của một sự kiện session; lỗi ⇒ `Err` (caller fail-open như mã cũ).
#[cfg(windows)]
fn drive_apply_plans(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    ec: u32,
    sel: &ITfRange,
    comp: &mut Option<ITfComposition>,
    applied: &crate::drive::Applied,
) -> Result<()> {
    for plan in &applied.plans {
        // E217 + E257: app CUAS không lùi được qua chữ đã commit bằng TSF — kể cả khi đang mở composition
        // (vd. `=15000000bc` + Tab: `=15000000` đã commit, `bc` đang trong composition) ⇒ hẹn CUAS trước,
        // rồi xoá rỗng + đóng composition ngay trong edit session.
        if cuas_replace_tail(shared, ctx, ec, sel, comp, plan) {
            continue;
        }
        match apply_plan_inner(shared, ctx, ec, sel, comp, plan) {
            Ok(()) => {}
            Err(e) => {
                // E257: app TSF không phải CUAS (Chromium/Electron/WebView2 như Antigravity, Claude,
                // Chrome, Edge, VS Code…) khi `ShiftStart` không lùi đủ qua chữ đã commit trước
                // composition (`=15000000bc` + Tab) ⇒ hẹn bơm `VK_BACK` (`OWN_KEY`) + `WM_CHAR`,
                // rồi xoá rỗng + đóng composition ngay.
                if direct_replace_tail(shared, ctx, ec, comp, plan) {
                    continue;
                }
                return Err(e);
            }
        }
    }
    if let Some(p) = &applied.preedit_after {
        if let Ok(mut text) = shared.comp_text.try_borrow_mut() {
            *text = if comp.is_some() {
                p.clone()
            } else {
                Vec::new()
            };
        }
    }
    if let Some(on) = applied.mode {
        shared.drive_set_mode(on);
    }
    Ok(())
}

/// E217 + E257: bản sửa "xoá N chữ trước caret + chốt chữ mới" ở app CUAS, nơi TSF không lùi được qua chữ đã
/// commit (kể cả khi `comp.is_some()`, vd. `=15000000bc` + Tab) ⇒ hẹn `cuas::schedule_tail_fix` trước rồi
/// xoá rỗng & đóng composition hiện hành. `true` = đã hẹn.
#[cfg(windows)]
fn cuas_replace_tail(
    shared: &TsfShared,
    ctx: &ITfContext,
    ec: u32,
    sel: &ITfRange,
    comp: &mut Option<ITfComposition>,
    plan: &CompositionPlan,
) -> bool {
    // Trả về sớm trước khi gọi COM `is_transitory` ở mọi phím thường (`delete_before == 0`).
    if plan.delete_before == 0 || !plan.end || plan.cursor_left != 0 || plan.text.is_none() {
        return false;
    }
    let is_transitory = crate::cuas::is_transitory(ctx);
    let tsf_shifted_ok =
        !is_transitory || tsf_can_shift_before(ec, sel, comp.as_ref(), plan.delete_before);
    let pre = select_delete_before_strategy(
        plan.delete_before,
        plan.end,
        plan.cursor_left,
        plan.text.is_some(),
        comp.is_some(),
        is_transitory,
        tsf_shifted_ok,
        true,
        true,
        false,
    );
    if pre != DeleteBeforeStrategy::CuasSchedule {
        return false;
    }
    let n = usize::from(plan.delete_before);
    let Some(text) = plan.text.as_ref() else {
        return false;
    };
    let Some(tail) = crate::cuas::committed_before(ctx, n)
        .filter(|t| t.len() == n)
        .and_then(|t| String::from_utf16(&t).ok())
    else {
        return false;
    };
    let replacement: String = text.iter().collect();
    let Some(job_id) = crate::cuas::schedule_tail_fix_id(
        shared.tid,
        ctx,
        &tail,
        u32::from(plan.delete_before),
        &replacement,
    ) else {
        return false;
    };
    if clear_and_end_composition(ec, comp).is_err() {
        crate::replay::cancel_tail_fix(job_id);
        return false;
    }
    true
}

/// E257: dự phòng cho app TSF không phải CUAS (Chromium/Electron/WebView2…) khi `apply_plan_inner`
/// thất bại ở bước xoá `plan.delete_before` ký tự đã commit trước composition (`=15000000bc` + Tab).
#[cfg(windows)]
fn direct_replace_tail(
    shared: &TsfShared,
    ctx: &ITfContext,
    ec: u32,
    comp: &mut Option<ITfComposition>,
    plan: &CompositionPlan,
) -> bool {
    if plan.delete_before == 0 || !plan.end || plan.cursor_left != 0 || plan.text.is_none() {
        return false;
    }
    let strategy = select_delete_before_strategy(
        plan.delete_before,
        plan.end,
        plan.cursor_left,
        plan.text.is_some(),
        comp.is_some(),
        crate::cuas::is_transitory(ctx),
        false,
        false,
        false,
        true,
    );
    if strategy != DeleteBeforeStrategy::DirectBackAndChar {
        return false;
    }
    let Some(text) = plan.text.as_ref() else {
        return false;
    };
    let replacement: String = text.iter().collect();
    let Some(job_id) = crate::cuas::schedule_direct_replace(
        shared.tid,
        u32::from(plan.delete_before),
        &replacement,
    ) else {
        return false;
    };
    if clear_and_end_composition(ec, comp).is_err() {
        crate::replay::cancel_tail_fix(job_id);
        return false;
    }
    true
}

/// SF-17a: phím xuống khi session điều khiển — cùng vị trí `KeyEditSession` của mã cũ (mọi cổng năng lực
/// OS trước đó giữ nguyên trong `key_event`). Trong edit session: đo ngữ cảnh ô, đưa phím cho session, áp
/// lệnh bằng đường áp của mã cũ, trả quyết định ăn/forward của session.
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct DriveKeySession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    vk: u32,
    ch: u32,
    mods: u32,
    result: Rc<Cell<Option<bool>>>,
}

#[cfg(windows)]
impl DriveKeySession {
    pub fn new(
        shared: Rc<TsfShared>,
        ctx: ITfContext,
        vk: u32,
        ch: u32,
        mods: u32,
        result: Rc<Cell<Option<bool>>>,
    ) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            vk,
            ch,
            mods,
            result,
        }
    }

    fn run(&self, ec: u32) -> bool {
        let shared = &*self.shared;
        let mut comp = shared
            .composition
            .try_borrow_mut()
            .ok()
            .and_then(|mut c| c.take());
        shared.absorb_termination(&mut comp);
        let eaten = self.process(ec, &mut comp);
        shared.absorb_termination(&mut comp);
        if let Ok(mut slot) = shared.composition.try_borrow_mut() {
            *slot = comp;
        }
        eaten
    }

    fn process(&self, ec: u32, comp: &mut Option<ITfComposition>) -> bool {
        let shared = &*self.shared;
        let Some(sel) = selection_range(&self.ctx, ec) else {
            finish(ec, comp, shared);
            return false;
        };
        // Self-heal: caret đã rời composition ⇒ chốt nguyên văn (mã cũ), session reset theo.
        if let Some(c) = comp.as_ref() {
            if !caret_at_composition_end(ec, c, &sel) {
                finish(ec, comp, shared);
            }
        }
        // Ngữ cảnh ô (S3 + field-detect): E176 cache (ctx_ptr, focus_hwnd) khi đang composing (`comp.is_some()`);
        // khi idle (`comp.is_none()` = phím đầu của từ / đổi ô nhập) luôn đo COM tươi để giữ bảo mật ô mật khẩu.
        let ctx_ptr = self.ctx.as_raw() as usize;
        // SAFETY: GetFocus chỉ đọc HWND đang focus của thread UI hiện tại.
        let focus_hwnd = unsafe { GetFocus() }.0 as isize;
        let cached = if comp.is_some() && focus_hwnd != 0 {
            shared
                .field_cache
                .get()
                .and_then(|(c, h, allowed, terminal)| {
                    (c == ctx_ptr && h == focus_hwnd).then_some((allowed, terminal))
                })
        } else {
            None
        };
        // Từng chặng của một phím vào nhật ký chẩn đoán khi chạy lâu (`trace::slow`), để biết ứng dụng khựng ở đâu.
        let stage = std::time::Instant::now();
        let (allowed, terminal) = if let Some(pair) = cached {
            pair
        } else {
            let signals = read_field_signals(&self.ctx, ec, &sel);
            let pair = match shared.thread.try_borrow_mut() {
                Ok(mut thread) => {
                    thread.apply_tsf_probe(classify_tsf_field(&signals));
                    let open = thread.resolve_strategy_with_state(Some(true), None)
                        != Strategy::Passthrough;
                    (open, thread.engine.is_terminal())
                }
                Err(_) => (false, false),
            };
            if focus_hwnd != 0 {
                shared
                    .field_cache
                    .set(Some((ctx_ptr, focus_hwnd, pair.0, pair.1)));
            } else {
                shared.field_cache.set(None);
            }
            pair
        };
        crate::trace::slow(shared.tid, "key-field", stage);
        let stage = std::time::Instant::now();
        let vi_on = shared.ipc.is_enabled();
        // SF-17b/E176: chỉ đọc 256 ký tự trước caret khi phím có thể dùng surrounding.
        if crate::drive::should_feed_surrounding_on_key(
            self.vk,
            self.ch,
            self.mods,
            shared.is_assist_auto_fix_enabled(),
        ) {
            drive_feed_surrounding(shared, &self.ctx, ec, &sel, comp.is_none());
        }
        crate::trace::slow(shared.tid, "key-surrounding", stage);
        let stage = std::time::Instant::now();
        let mut cmds = {
            let Ok(mut guard) = shared.drive.try_borrow_mut() else {
                return false;
            };
            let drive = &mut *guard;
            if drive.session.vi_on() != vi_on {
                drive.session.set_vi_on(vi_on);
            }
            if self.vk == crate::compose::vk::RETURN {
                // SAFETY: chỉ lấy địa chỉ của document manager để so ở `OnSetFocus`.
                let doc = unsafe { self.ctx.GetDocumentMgr() };
                shared.enter_doc.set(doc.map_or(0, |d| d.as_raw() as usize));
                if allowed && !terminal {
                    shared.enter_at.set((focus_hwnd, shared.now_ms()));
                    if let Ok(mut c) = shared.enter_ctx.try_borrow_mut() {
                        *c = Some(self.ctx.clone());
                    }
                }
            }
            // E229: bảng `:` đã đóng mà session chưa biết (bấm chuột ra ngoài, phần mềm khác chiếm màn hình, ứng dụng
            // không cho biết con trỏ ở đâu) ⇒ Enter phải tới ứng dụng, không chọn emoji người dùng không nhìn thấy.
            if drive.session.inline_emoji_open() && !shared.emoji_inline.is_visible() {
                drive.session.inline_emoji_lost();
                crate::trace::event(shared.tid, format_args!("emoji list gone"));
            }
            // E227: người dùng vừa dừng tay, có thể đã bấm chuột sang chỗ khác trong cùng ô.
            let now_ms = shared.now_ms();
            if allowed
                && !terminal
                && comp.is_none()
                && drive.session.wants_context_check(self.vk, now_ms)
            {
                if let Some((before, text_after)) = context_around_caret(&self.ctx, ec, &sel) {
                    let had = drive
                        .session
                        .host()
                        .is_some_and(|h| h.engine().has_context());
                    drive.session.event_into(
                        textvn_session::SessionEvent::ContextCheck {
                            before: &before,
                            text_after,
                        },
                        &mut drive.cmds,
                    );
                    drive.cmds.clear();
                    if had
                        && drive
                            .session
                            .host()
                            .is_some_and(|h| !h.engine().has_context())
                    {
                        // Lệnh ẩn của lượt quên câu đã bỏ ở trên: tự ẩn chữ mờ và bảng gợi ý của câu cũ.
                        shared.ghost.hide();
                        shared.emoji_inline.hide();
                        crate::trace::event(shared.tid, format_args!("caret moved while idle"));
                    }
                }
            }
            let role = if terminal {
                textvn_ffi::IME_FIELD_TERMINAL
            } else {
                textvn_ffi::IME_FIELD_BODY
            };
            let caps = textvn_ffi::IME_CAP_PREEDIT | textvn_ffi::IME_CAP_SELECTION;
            match shared.thread.try_borrow() {
                Ok(t) => {
                    drive.session.set_key_context_ref(
                        !allowed,
                        role,
                        caps,
                        -1,
                        t.field_context().app_id.as_str(),
                        None,
                    );
                }
                Err(_) => {
                    drive
                        .session
                        .set_key_context_ref(!allowed, role, caps, -1, "", None);
                }
            }
            let mut cmds = std::mem::take(&mut drive.cmds);
            drive.session.event_into(
                textvn_session::SessionEvent::KeyDown {
                    vk: self.vk,
                    ch: self.ch,
                    mods: self.mods,
                    now_ms: shared.now_ms(),
                },
                &mut cmds,
            );
            cmds
        };
        crate::trace::slow(shared.tid, "key-session", stage);
        let (applied, apply_res) = {
            let _apply_slow = crate::trace::slow_scope(shared.tid, "key-apply");
            let applied = crate::drive::plan_from_commands(cmds.as_slice(), comp.is_some());
            let apply_res = drive_apply_plans(&self.shared, &self.ctx, ec, &sel, comp, &applied);
            if apply_res.is_ok() {
                drive_side_effects(&self.shared, &self.ctx, ec, cmds.as_slice(), true);
            }
            (applied, apply_res)
        };
        cmds.clear();
        if let Ok(mut guard) = shared.drive.try_borrow_mut() {
            guard.cmds = cmds;
        }
        match apply_res {
            Ok(()) => {
                drive_style_drain(shared, self.vk, self.ch, self.mods);
                applied.eaten.unwrap_or(false)
            }
            Err(_) => {
                // Áp thất bại giữa chừng: như mã cũ — chốt phần đang có, reset, phím đi thẳng.
                finish(ec, comp, shared);
                false
            }
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for DriveKeySession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        crate::trace::take_over();
        let eaten = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(ec)))
            .unwrap_or(false);
        self.result.set(Some(eaten));
        crate::trace::hand_over();
        Ok(())
    }
}

/// SF-17a: áp lệnh session đã tính sẵn (key-up: Ctrl tap khôi phục/chốt) trong edit session.
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct DriveApplySession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    cmds: Vec<textvn_session::SessionCommand>,
}

#[cfg(windows)]
impl DriveApplySession {
    pub fn new(
        shared: Rc<TsfShared>,
        ctx: ITfContext,
        cmds: Vec<textvn_session::SessionCommand>,
    ) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            cmds,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for DriveApplySession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let shared = &*self.shared;
            let mut comp = shared
                .composition
                .try_borrow_mut()
                .ok()
                .and_then(|mut c| c.take());
            shared.absorb_termination(&mut comp);
            if let Some(sel) = selection_range(&self.ctx, ec) {
                let applied = crate::drive::plan_from_commands(&self.cmds, comp.is_some());
                if drive_apply_plans(&self.shared, &self.ctx, ec, &sel, &mut comp, &applied)
                    .is_err()
                {
                    finish(ec, &mut comp, shared);
                } else {
                    drive_side_effects(&self.shared, &self.ctx, ec, &self.cmds, false);
                }
            }
            if let Ok(mut slot) = shared.composition.try_borrow_mut() {
                *slot = comp;
            }
        }));
        Ok(())
    }
}

// ---- SF-17b: chữ mờ + timer + chữ trước caret từ lệnh session ----

/// Chữ TRƯỚC caret trong document (≤ `max` UTF-16) — `SessionEvent::Surrounding` cho D12 (tự sửa Mode 2,
/// hoàn tác, Ctrl+Space). Không đọc được ⇒ `None` (session fail-safe, không sửa). Chỉ đưa session (G8).
#[cfg(windows)]
fn drive_text_before(ec: u32, sel: &ITfRange, max: usize) -> Option<String> {
    const MAX_SURROUNDING: usize = 256;
    let cap = max.min(MAX_SURROUNDING);
    // SAFETY: trong DoEditSession với `ec` hợp lệ; chỉ đọc vào buffer stack cố định.
    unsafe {
        let r = sel.Clone().ok()?;
        r.Collapse(ec, TF_ANCHOR_START).ok()?;
        let mut shifted = 0i32;
        r.ShiftStart(ec, -(cap as i32), &mut shifted, std::ptr::null())
            .ok()?;
        let mut buf = [0u16; MAX_SURROUNDING];
        let mut fetched = 0u32;
        r.GetText(ec, 0, &mut buf[..cap], &mut fetched).ok()?;
        String::from_utf16(&buf[..(fetched as usize).min(cap)]).ok()
    }
}

/// E260: gỡ `raw` ngay trước con trỏ, chỉ khi dòng đang gõ có đúng chữ đó. Không khớp hoặc không đọc được ⇒ không đổi gì.
#[cfg(windows)]
#[implement(ITfEditSession)]
struct TakeBackSession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    raw: String,
    done: Rc<Cell<bool>>,
}

#[cfg(windows)]
impl ITfEditSession_Impl for TakeBackSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if self.shared.is_composing() {
                return false;
            }
            let Some(sel) = selection_range(&self.ctx, ec) else {
                return false;
            };
            let units = self.raw.encode_utf16().count();
            let matches = drive_text_before(ec, &sel, units + 8)
                .is_some_and(|before| crate::compose::raw_line_matches(&before, &self.raw));
            matches && delete_units_before(ec, &sel, units).is_ok()
        }))
        .unwrap_or(false);
        self.done.set(done);
        Ok(())
    }
}

/// Xoá đúng `units` đơn vị UTF-16 trước con trỏ; không lùi được đủ thì không xoá.
#[cfg(windows)]
fn delete_units_before(ec: u32, sel: &ITfRange, units: usize) -> Result<()> {
    let want = -i32::try_from(units).map_err(|_| Error::from(E_FAIL))?;
    // SAFETY: trong DoEditSession với `ec` hợp lệ.
    unsafe {
        let del = sel.Clone()?;
        del.Collapse(ec, TF_ANCHOR_START)?;
        let mut shifted = 0i32;
        del.ShiftStart(ec, want, &mut shifted, std::ptr::null())?;
        if shifted != want {
            return Err(Error::from(E_FAIL));
        }
        let empty = [0u16; 1];
        del.SetText(ec, 0, &empty[..0])
    }
}

/// E260: xem [`TakeBackSession`]. Chỉ nhận edit session đồng bộ: phím đang chờ phải biết ngay kết quả.
#[cfg(windows)]
pub(crate) fn take_back_raw_text(shared: &Rc<TsfShared>, ctx: &ITfContext, raw: &str) -> bool {
    let done = Rc::new(Cell::new(false));
    let session: ITfEditSession = TakeBackSession {
        _guard: ObjGuard::new(),
        shared: shared.clone(),
        ctx: ctx.clone(),
        raw: raw.to_owned(),
        done: done.clone(),
    }
    .into();
    // SAFETY: `ctx` của ô vừa bấm Enter, con trỏ đã về ô đó.
    let hr = unsafe { ctx.RequestEditSession(shared.tid, &session, TF_ES_SYNC | TF_ES_READWRITE) };
    let ok = matches!(hr, Ok(code) if code.is_ok()) && done.get();
    // G8: chỉ ghi số chữ.
    crate::trace::event(
        shared.tid,
        format_args!("raw keys taken back: {ok} n={}", raw.chars().count()),
    );
    ok
}

/// E227: (32 ký tự trước con trỏ, sau con trỏ còn chữ) khi KHÔNG đang soạn. `None` = ứng dụng không cho đọc.
#[cfg(windows)]
fn context_around_caret(ctx: &ITfContext, ec: u32, sel: &ITfRange) -> Option<(String, bool)> {
    const N: usize = 32;
    if crate::cuas::is_transitory(ctx) {
        // Đọc thẳng từ control nên rỗng nghĩa là con trỏ ở đầu thật.
        let before = String::from_utf16_lossy(&crate::cuas::committed_before(ctx, N)?);
        return Some((before, true));
    }
    let before = drive_text_before(ec, sel, N)?;
    // SAFETY: trong DoEditSession với `ec` hợp lệ; chỉ dò trên bản sao của range.
    let text_after = unsafe {
        let next = sel.Clone().ok()?;
        next.Collapse(ec, TF_ANCHOR_END).ok()?;
        let mut shifted = 0i32;
        next.ShiftEnd(ec, 1, &mut shifted, std::ptr::null()).is_ok() && shifted > 0
    };
    Some((before, text_after))
}

/// Đưa chữ trước caret cho session (trước phím / timer).
#[cfg(windows)]
fn drive_feed_surrounding(
    shared: &TsfShared,
    ctx: &ITfContext,
    ec: u32,
    sel: &ITfRange,
    idle: bool,
) {
    // E217: app CUAS (EDIT, WinForms, Notepad++…) không cho đọc chữ đã chốt qua TSF ⇒ đọc từ control.
    let from_control = idle
        .then(|| crate::cuas::committed_before(ctx, 256))
        .flatten()
        .and_then(|u| String::from_utf16(&u).ok());
    let Some(before) = from_control.or_else(|| drive_text_before(ec, sel, 256)) else {
        return;
    };
    if let Ok(mut guard) = shared.drive.try_borrow_mut() {
        let d = &mut *guard;
        d.session.event_into(
            textvn_session::SessionEvent::Surrounding { before: &before },
            &mut d.cmds,
        );
    }
}

/// Vẽ chữ mờ session đưa (rỗng = ẩn). Chữ sau caret / không đo được caret ⇒ ẩn (năng lực OS, như mã cũ).
#[cfg(windows)]
fn drive_draw_ghost(shared: &TsfShared, ctx: &ITfContext, ec: u32, text: &str) {
    if text.is_empty() || text_after_caret(ctx, ec) {
        shared.ghost.hide();
        return;
    }
    match tsf_caret_anchor(ctx, ec) {
        Some(anchor) => {
            // SAFETY: GetFocus/GetForegroundWindow chỉ đọc HWND của thread UI.
            let focus = unsafe { GetFocus() }.0 as isize;
            if focus != 0 {
                // E215: caret đúng gần nhất — bảng Trợ lý/emoji dùng lại khi app tạm chưa có layout.
                shared.emoji_anchor_cache.set(Some((
                    focus,
                    (anchor.left, anchor.top, anchor.right, anchor.bottom),
                    std::time::Instant::now(),
                )));
            }
            let caret_h = anchor.bottom - anchor.top;
            let font_px = if focus != 0 {
                shared
                    .font_px_cache
                    .get()
                    .and_then(|(h, ch, px)| (h == focus && ch == caret_h).then_some(px))
                    .unwrap_or_else(|| {
                        let px = estimate_font_px(ctx, ec, caret_h);
                        shared.font_px_cache.set(Some((focus, caret_h, px)));
                        px
                    })
            } else {
                estimate_font_px(ctx, ec, caret_h)
            };
            let owner = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0
                as isize;
            shared.ghost.show(text, anchor, owner, font_px);
        }
        None => shared.ghost.hide(),
    }
}

#[cfg(windows)]
type DriveTimerEntry = (usize, u32, std::rc::Weak<TsfShared>, ITfContext);

#[cfg(windows)]
thread_local! {
    /// Timer session đang treo: (id timer OS, id timer session, TIP, context).
    static DRIVE_TIMERS: RefCell<Vec<DriveTimerEntry>> = const { RefCell::new(Vec::new()) };
}

#[cfg(windows)]
unsafe extern "system" fn drive_timer_proc(
    _hwnd: windows::Win32::Foundation::HWND,
    _msg: u32,
    os_id: usize,
    _time: u32,
) {
    // E255: không để panic thoát qua ranh giới Win32 TIMERPROC ABI (abort cả tiến trình chủ).
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // SAFETY: timer của chính thread này; một lần là đủ.
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(None, os_id);
        }
        let entry = DRIVE_TIMERS.with(|t| {
            let mut v = t.try_borrow_mut().ok()?;
            let pos = v.iter().position(|e| e.0 == os_id)?;
            Some(v.remove(pos))
        });
        let Some((_, sid, weak, ctx)) = entry else {
            return;
        };
        let Some(shared) = weak.upgrade() else {
            return;
        };
        let _slow = crate::trace::slow_scope(shared.tid, "timer");
        let session: ITfEditSession =
            DriveTimerSession::new(shared.clone(), ctx.clone(), sid).into();
        crate::trace::hand_over();
        let _ = request_sync_or_async(&ctx, shared.tid, &session);
        crate::trace::take_over();
    }));
}

#[cfg(windows)]
fn drive_timer_cancel(sid: u32) {
    let gone: Vec<usize> = DRIVE_TIMERS.with(|t| {
        let Ok(mut v) = t.try_borrow_mut() else {
            return Vec::new();
        };
        let ids = v.iter().filter(|e| e.1 == sid).map(|e| e.0).collect();
        v.retain(|e| e.1 != sid);
        ids
    });
    for os_id in gone {
        // SAFETY: timer thread do chính ta tạo.
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(None, os_id);
        }
    }
}

#[cfg(windows)]
fn drive_timer_start(shared: &Rc<TsfShared>, ctx: &ITfContext, sid: u32, ms: u32) {
    drive_timer_cancel(sid);
    // SAFETY: timer thread (hwnd None) với TIMERPROC của module; vòng lặp tin nhắn của app gọi lại.
    let os_id = unsafe {
        windows::Win32::UI::WindowsAndMessaging::SetTimer(None, 0, ms, Some(drive_timer_proc))
    };
    if os_id != 0 {
        DRIVE_TIMERS.with(|t| {
            t.borrow_mut()
                .push((os_id, sid, Rc::downgrade(shared), ctx.clone()))
        });
    }
}

/// Lệnh phụ của một sự kiện (không đổi document): timer, chữ mờ. Bảng Trợ lý / IPC: lát 17b-2.
#[cfg(windows)]
fn drive_side_effects(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    ec: u32,
    cmds: &[textvn_session::SessionCommand],
    interactive: bool,
) {
    use textvn_session::SessionCommand as C;
    for c in cmds {
        match c {
            C::TimerStart { id, ms } => drive_timer_start(shared, ctx, id.0, *ms),
            C::TimerCancel { id } => drive_timer_cancel(id.0),
            C::Ghost { text } => drive_draw_ghost(shared, ctx, ec, text),
            // E79/R2-173: session tự phát `Ghost` ở key-up của phím này (đường key-up ⇒ `DriveApplySession`).
            C::GhostAfterKeyUp => shared.ghost.hide(),
            // SF-17b-2: bảng Trợ lý — hiện trong phím (Ctrl+Space theo yêu cầu) = chọn-sửa; từ timer = bảng sống.
            C::AssistShow { items, sentence } => {
                drive_show_assist(shared, ctx, ec, sentence, items, interactive)
            }
            C::AssistHide => drive_hide_assist(shared),
            // EMOJI-6b: bảng emoji inline — session là nguồn, adapter chỉ vẽ/ẩn.
            C::EmojiInlineShow { items, selected } => {
                drive_show_emoji_inline(shared, ctx, ec, items, *selected)
            }
            C::EmojiInlineHide => shared.emoji_inline.hide(),
            // EMOJI-6f: dòng "Mở bảng emoji đầy đủ" — khay (đã có Bảng Emoji đầy đủ, không cướp focus) mở bảng; sandbox bị
            // `send_command_async` chặn (R2-26) như `OpenEmojiPicker` từ hook.
            C::EmojiOpenBrowser => {
                crate::ipc_client::send_command_async(textvn_ipc::Message::OpenEmojiPicker)
            }
            // MATH-4 (G8/G22): Smart Formula Paste (`Ctrl+Alt+V`) — kiểm bảo mật clipboard, chuyển đổi
            // qua session (AutoByApp / output_mode + Dream RSI), nạp MathML+CF_HTML cho Word/MathType
            // hoặc chèn trực tiếp tại caret cho app LaTeX/Typst/Chat.
            C::MathSmartPaste => drive_math_smart_paste(shared, ctx, ec),
            // SF-17b-2: báo khay (StyleUpdate, AssistReport…) — luồng riêng, không chặn phím.
            C::Ipc(msg) => crate::ipc_client::send_command_async(msg.clone()),
            _ => {}
        }
    }
}

#[cfg(windows)]
fn drive_math_smart_paste(shared: &Rc<TsfShared>, ctx: &ITfContext, ec: u32) {
    let Some(clip) = crate::smart_paste::read_clipboard_text_safe() else {
        return;
    };
    let payload = match shared.drive.try_borrow_mut() {
        Ok(mut d) => d.session.smart_paste_convert(&clip),
        Err(_) => None,
    };
    let Some(payload) = payload else {
        return;
    };
    // Chèn trực tiếp tại caret qua TSF (không ghi đè clipboard người dùng và không dựa vào WM_PASTE).
    let chars: Vec<char> = payload.text.chars().collect();
    let wide = to_wide_nul(&chars);
    let body = &wide[..wide.len().saturating_sub(1)];
    if body.is_empty() {
        return;
    }
    // SAFETY: gọi trong edit session với `ec` hợp lệ; chèn kết quả ngay tại caret.
    unsafe {
        if let Some(sel) = selection_range(ctx, ec) {
            let _ = sel.SetText(ec, 0, body);
            set_caret_after(ctx, ec, &sel);
        }
    }
}

/// SF-17b: timer session nổ (dừng gõ, tự sửa Mode 2, Ctrl+Space hoãn) — trong edit session: đưa chữ trước
/// caret (D12) rồi `Timer`, áp lệnh như phím.
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct DriveTimerSession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    sid: u32,
}

#[cfg(windows)]
impl DriveTimerSession {
    pub fn new(shared: Rc<TsfShared>, ctx: ITfContext, sid: u32) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            sid,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for DriveTimerSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        crate::trace::take_over();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let shared = &*self.shared;
            let mut comp = shared
                .composition
                .try_borrow_mut()
                .ok()
                .and_then(|mut c| c.take());
            shared.absorb_termination(&mut comp);
            if let Some(sel) = selection_range(&self.ctx, ec) {
                drive_feed_surrounding(shared, &self.ctx, ec, &sel, comp.is_none());
                let cmds = match shared.drive.try_borrow_mut() {
                    Ok(mut d) => Some({
                        d.session
                            .event(textvn_session::SessionEvent::Timer {
                                id: textvn_session::TimerId(self.sid),
                                now_ms: shared.now_ms(),
                            })
                            .into_vec()
                    }),
                    Err(_) => None,
                };
                if let Some(cmds) = cmds {
                    let applied = crate::drive::plan_from_commands(&cmds, comp.is_some());
                    if drive_apply_plans(&self.shared, &self.ctx, ec, &sel, &mut comp, &applied)
                        .is_err()
                    {
                        finish(ec, &mut comp, shared);
                    } else {
                        drive_side_effects(&self.shared, &self.ctx, ec, &cmds, false);
                    }
                }
            }
            if let Ok(mut slot) = shared.composition.try_borrow_mut() {
                *slot = comp;
            }
        }));
        crate::trace::hand_over();
        Ok(())
    }
}

// ---- SF-17b-2: bảng Trợ lý + IPC từ lệnh session ----

/// Bảng Trợ lý session đang hiện (chế độ session điều khiển): view TSF dựng từ `AssistShow`.
#[cfg(windows)]
pub struct DriveAssist {
    pub view: crate::assist::OverlayView,
    /// E213: click chuột không có edit cookie — nhớ context để xin edit session khi chọn.
    pub ctx: ITfContext,
}

#[cfg(windows)]
fn drive_show_assist(
    shared: &TsfShared,
    ctx: &ITfContext,
    ec: u32,
    sentence: &str,
    items: &[textvn_session::AssistItem],
    interactive: bool,
) {
    let Some(view) = crate::drive::overlay_view(sentence, items, interactive) else {
        crate::trace::event(shared.tid, format_args!("assist show: skip view"));
        return;
    };
    // E215: như bảng emoji (E154) — app tạm chưa có layout thì dùng caret đúng gần nhất của cùng ô, trước khi
    // lùi về góc ô nhập (với Chromium/WebView2 là góc cả cửa sổ, xa chỗ gõ).
    let anchor = recent_caret_anchor(shared, ctx, ec)
        .map(|(l, t, r, b)| Anchor::new(l, t, r, b))
        .or_else(|| gui_thread_info().as_ref().and_then(focus_control_anchor));
    let Some(anchor) = anchor else {
        crate::trace::event(shared.tid, format_args!("assist show: skip anchor"));
        return; // không neo được ⇒ im lặng (như mã cũ)
    };
    // SAFETY: chỉ đọc HWND foreground để watchdog tắt khi đổi app.
    let owner =
        unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0 as isize;
    shared.ghost.hide();
    if let Ok(mut slot) = shared.assist.try_borrow_mut() {
        *slot = None;
    }
    shared.overlay.show(&view, anchor, owner);
    if let Ok(mut slot) = shared.drive_assist.try_borrow_mut() {
        *slot = shared.overlay.is_visible().then(|| DriveAssist {
            view,
            ctx: ctx.clone(),
        });
    }
    crate::trace::event(
        shared.tid,
        format_args!(
            "assist show: visible={} owner={} n={}",
            shared.overlay.is_visible(),
            owner != 0,
            items.len()
        ),
    );
}

/// Ẩn bảng Trợ lý của session.
#[cfg(windows)]
pub fn drive_hide_assist(shared: &TsfShared) {
    shared.overlay.hide();
    if let Ok(mut slot) = shared.drive_assist.try_borrow_mut() {
        *slot = None;
    }
}

/// EMOJI-6b: hiện/cập nhật bảng emoji inline dưới caret (neo bằng caret rect của ctx).
#[cfg(windows)]
fn drive_show_emoji_inline(
    shared: &TsfShared,
    ctx: &ITfContext,
    ec: u32,
    items: &[(&'static str, &'static str)],
    selected: u8,
) {
    let Some(view) = crate::emoji_inline::InlineEmojiView::from_cmd(items, selected) else {
        shared.emoji_inline.hide();
        return;
    };
    // QA-108 (E154): KHÔNG dùng `caret_anchor` — bước cuối của nó neo góc dưới-trái cả cửa sổ
    // focus (Teams/WebView2 = toàn vùng nội dung) nên bảng hiện xa chỗ gõ khi app tạm chưa có
    // layout. Chỉ caret thật (TSF → caret hệ thống) hoặc caret đúng gần nhất của cùng cửa sổ.
    let Some(a) = recent_caret_anchor(shared, ctx, ec) else {
        shared.emoji_inline.hide();
        return;
    };
    // Click chuột không có edit cookie từ TSF — nhớ ctx để xin session khi accept.
    *shared.emoji_ctx.borrow_mut() = Some(ctx.clone());
    // QA-106: `show` vừa hiện vừa cập nhật — luôn đo lại + đổi kích thước theo danh sách mới.
    shared.emoji_inline.show(&view, a);
}

/// EMOJI-6b: click chọn một mục trên bảng inline — đưa `EmojiAccept` vào session
/// rồi áp lệnh như một phím (chuột không có edit cookie nên tự xin session).
#[cfg(windows)]
/// Trả `true` khi `EmojiAccept` đã vào session (bảng inline sẽ được session ẩn) — `false` (mất ngữ
/// cảnh / drive đang bận) ⇒ adapter GIỮ bảng để hai bên cùng trạng thái (review QA-106 #1).
pub(crate) fn handle_emoji_inline_accept(shared: &Rc<TsfShared>, idx: u32) -> bool {
    let ctx = shared.emoji_ctx.borrow().clone();
    let Some(ctx) = ctx else { return false };
    let cmds = match shared.drive.try_borrow_mut() {
        Ok(mut d) => d
            .session
            .event(textvn_session::SessionEvent::EmojiAccept {
                idx,
                now_ms: shared.now_ms(),
            })
            .into_vec(),
        Err(_) => return false,
    };
    let session: ITfEditSession = DriveApplySession::new(shared.clone(), ctx.clone(), cmds).into();
    let _ = request_sync_or_async(&ctx, shared.tid, &session);
    true
}

/// SF-17b-2: hành động trên bảng Trợ lý (chọn gợi ý / Esc / hoàn tác) — trong edit session: chữ trước caret
/// (D12) rồi `AssistAction`, áp lệnh như phím.
#[cfg(windows)]
#[implement(ITfEditSession)]
pub struct DriveAssistActionSession {
    _guard: ObjGuard,
    shared: Rc<TsfShared>,
    ctx: ITfContext,
    action: textvn_session::AssistAction,
    /// `true` khi hành động đã đổi document (hoàn tác chỉ nuốt phím khi áp được — E218).
    applied: Rc<Cell<bool>>,
}

#[cfg(windows)]
impl DriveAssistActionSession {
    pub fn new(
        shared: Rc<TsfShared>,
        ctx: ITfContext,
        action: textvn_session::AssistAction,
        applied: Rc<Cell<bool>>,
    ) -> Self {
        Self {
            _guard: ObjGuard::new(),
            shared,
            ctx,
            action,
            applied,
        }
    }
}

#[cfg(windows)]
impl ITfEditSession_Impl for DriveAssistActionSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let shared = &*self.shared;
            let mut comp = shared
                .composition
                .try_borrow_mut()
                .ok()
                .and_then(|mut c| c.take());
            shared.absorb_termination(&mut comp);
            if let Some(sel) = selection_range(&self.ctx, ec) {
                drive_feed_surrounding(shared, &self.ctx, ec, &sel, comp.is_none());
                let cmds = match shared.drive.try_borrow_mut() {
                    Ok(mut d) => Some({
                        d.session
                            .event(textvn_session::SessionEvent::AssistAction {
                                action: self.action,
                                now_ms: shared.now_ms(),
                            })
                            .into_vec()
                    }),
                    Err(_) => None,
                };
                if let Some(cmds) = cmds {
                    let applied = crate::drive::plan_from_commands(&cmds, comp.is_some());
                    if drive_apply_plans(&self.shared, &self.ctx, ec, &sel, &mut comp, &applied)
                        .is_err()
                    {
                        finish(ec, &mut comp, shared);
                    } else {
                        self.applied.set(!applied.plans.is_empty());
                        drive_side_effects(&self.shared, &self.ctx, ec, &cmds, true);
                    }
                }
            }
            if let Ok(mut slot) = shared.composition.try_borrow_mut() {
                *slot = comp;
            }
        }));
        Ok(())
    }
}

#[cfg(windows)]
fn apply_plan_inner(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    ec: u32,
    sel: &ITfRange,
    comp: &mut Option<ITfComposition>,
    plan: &CompositionPlan,
) -> Result<()> {
    // SAFETY: mọi lời gọi TSF dưới đây nằm trong DoEditSession với `ec` hợp lệ;
    // buffer UTF-16 luôn có 0 đệm sau (finding S3-2: TSF đọc bằng wcslen()).
    unsafe {
        // Vòng 16 (audit A9): text vùng xoá được chụp TRƯỚC khi xoá — nếu chèn
        // thất bại thì hoàn tác (SetText ngược lại), không mất chữ một nhịp gõ.
        let mut restore: Option<(ITfRange, Vec<u16>)> = None;
        let mut sel_after_close: Option<ITfRange> = None;
        if plan.delete_before > 0 {
            let anchor = match comp.as_ref() {
                Some(c) => c.GetRange()?,
                None => sel.Clone()?,
            };
            let mut del = anchor.Clone()?;
            del.Collapse(ec, TF_ANCHOR_START)?;
            let want = -i32::from(plan.delete_before);
            let mut shifted = 0i32;
            if let Err(e) = del.ShiftStart(ec, want, &mut shifted, std::ptr::null()) {
                crate::trace::event(
                    shared.tid,
                    format_args!("delete_before shift err {:#x}", e.code().0),
                );
                return Err(e);
            }
            // Text store không cho lùi đủ (app IMM32/Chromium): không xóa gì cả ở tầng TSF.
            if shifted != want {
                crate::trace::event(
                    shared.tid,
                    format_args!("delete_before shifted {shifted} want {want}"),
                );
                return Err(Error::from(E_FAIL));
            }
            let extended = if let Some(c) = comp.as_ref() {
                // R2-128: TIP đang giữ composition chỉ được sửa text TRONG
                // composition của mình — SetText vùng trước nó bị từ chối
                // `TF_E_RANGE_NOT_COVERED` (0x80040507, bắt bằng trace trên
                // Notepad Win11/Word: `=15000000bc`+Space không bung). Cách
                // chuẩn TSF: NỚI composition ra trước phủ phần cần xoá; SetText
                // composition bên dưới thay cả khối (không xoá rời → không cần
                // hoàn tác A9: lỗi thì text cũ vẫn nguyên trong composition).
                match c.ShiftStart(ec, &del) {
                    Ok(()) => true,
                    Err(e) => {
                        crate::trace::event(
                            shared.tid,
                            format_args!("delete_before extend composition err {:#x}", e.code().0),
                        );
                        // E257 (Tầng 2): một số TextStore (Chromium/Electron/WebView2) từ chối
                        // `ITfComposition::ShiftStart` lùi vào chữ đã commit. Khi `plan.end` (chốt
                        // thay thế luôn), xoá rỗng + đóng composition trước rồi xoá `delete_before`
                        // qua `del.SetText("")` kèm snapshot hoàn tác A9.
                        if select_delete_before_strategy(
                            plan.delete_before,
                            plan.end,
                            plan.cursor_left,
                            plan.text.is_some(),
                            true,
                            false,
                            true,
                            false,
                            false,
                            false,
                        ) != DeleteBeforeStrategy::TsfCloseThenReplace
                        {
                            return Err(e);
                        }
                        clear_and_end_composition(ec, comp)?;
                        let fresh = selection_range(ctx, ec).ok_or(Error::from(E_FAIL))?;
                        let fresh_del = fresh.Clone()?;
                        fresh_del.Collapse(ec, TF_ANCHOR_START)?;
                        let mut shifted2 = 0i32;
                        fresh_del.ShiftStart(ec, want, &mut shifted2, std::ptr::null())?;
                        if shifted2 != want {
                            return Err(Error::from(E_FAIL));
                        }
                        del = fresh_del;
                        sel_after_close = Some(fresh);
                        false
                    }
                }
            } else {
                false
            };
            if !extended {
                let snap = del.Clone()?;
                let mut buf = vec![0u16; plan.delete_before as usize];
                let mut fetched = 0u32;
                // Vòng 40 (audit Windows T-1): KHÔNG xoá khi không chụp được
                // snapshot hoàn tác — GetText lỗi/thiếu mà xoá rồi thì lỗi
                // insert sau đó không có gì trả lại (mất chữ đã commit).
                // Cùng triết lý "không xác minh được ⇒ không sửa" như
                // verify_delete_range.
                match snap.GetText(ec, 0, &mut buf, &mut fetched) {
                    Ok(()) if fetched as usize == plan.delete_before as usize => {
                        restore = Some((del.Clone()?, buf[..fetched as usize].to_vec()));
                    }
                    Ok(()) => {
                        crate::trace::event(
                            shared.tid,
                            format_args!(
                                "delete_before gettext short {fetched}/{} - bo khong xoa",
                                plan.delete_before
                            ),
                        );
                        return Err(Error::from(E_FAIL));
                    }
                    Err(e) => {
                        crate::trace::event(
                            shared.tid,
                            format_args!(
                                "delete_before gettext err {:#x} - bo khong xoa",
                                e.code().0
                            ),
                        );
                        return Err(e);
                    }
                }
                let empty = [0u16; 1];
                if let Err(e) = del.SetText(ec, 0, &empty[..0]) {
                    crate::trace::event(
                        shared.tid,
                        format_args!("delete_before settext err {:#x}", e.code().0),
                    );
                    return Err(e);
                }
            }
        }
        let insert_sel = sel_after_close.as_ref().unwrap_or(sel);

        // Chèn + kết thúc composition đặt trong closure để hoàn tác A9 khi lỗi. Mọi
        // lỗi có thể trả về trong closure đều xảy ra TRƯỚC khi text mới vào document
        // (R2-103) — hoàn tác chỉ trả lại đúng phần vừa xoá, không bao giờ nhân đôi.
        let insert_result: Result<()> = (|| {
            if let Some(text) = &plan.text {
                let wide = to_wide_nul(text);
                let body = &wide[..wide.len() - 1];
                if comp.is_none() && !text.is_empty() {
                    let ctxcomp: ITfContextComposition = ctx.cast()?;
                    let sink: ITfCompositionSink = CompSink::new(Rc::downgrade(shared)).into();
                    let start = insert_sel.Clone()?;
                    *comp = Some(ctxcomp.StartComposition(ec, &start, &sink)?);
                    crate::click_away::note_start(shared, ctx);
                }
                if let Some(c) = comp.as_ref() {
                    let range = c.GetRange()?;
                    range.SetText(ec, 0, body)?;
                    apply_display_attribute(ctx, ec, &range);
                    set_caret_after(ctx, ec, &range);
                }
            }

            // R2-103: tới đây text đã nằm trong document. Lỗi EndComposition KHÔNG
            // được kích hoạt hoàn tác bên dưới — hoàn tác lúc này chèn lại phần đã
            // xoá cạnh từ mới ("vie" + "việ" → lặp chữ), hoặc trả lại chữ mà Backspace
            // vừa xoá có chủ đích. Bỏ qua lỗi như `finish()` (composition đã bị app
            // kết thúc là nguyên nhân thường gặp).
            if plan.end {
                if let Some(c) = comp.take() {
                    if let Ok(range) = c.GetRange() {
                        // P11/E62 math: dịch con trỏ trái N ký tự (path TSF-Aware spec §3.2).
                        // Chỉ fallback sang set_caret_after khi cursor_left == 0 hoặc shift thất bại.
                        if !shift_caret_left(ctx, ec, &range, plan.cursor_left) {
                            set_caret_after(ctx, ec, &range);
                        }
                    }
                    let _ = c.EndComposition(ec);
                }
            }
            Ok(())
        })();

        if let Err(err) = insert_result {
            if let Some((range, text)) = restore.take() {
                crate::trace::event(
                    shared.tid,
                    format_args!("insert fail - hoan tac text da xoa"),
                );
                let _ = range.SetText(ec, 0, &text);
            }
            return Err(err);
        }
    }
    Ok(())
}

#[cfg(windows)]
fn to_wide_nul(text: &[char]) -> Vec<u16> {
    let mut wide = Vec::with_capacity(text.len() + 1);
    let mut buf = [0u16; 2];
    for ch in text {
        wide.extend_from_slice(ch.encode_utf16(&mut buf));
    }
    wide.push(0);
    wide
}

/// Selection mặc định của context (caret/vùng chọn). S3-1: KHÔNG dùng `GetStart`.
#[cfg(windows)]
pub(crate) fn selection_range(ctx: &ITfContext, ec: u32) -> Option<ITfRange> {
    let mut sel = [TF_SELECTION::default()];
    let mut fetched = 0u32;
    // SAFETY: buffer 1 phần tử + ec hợp lệ trong edit session.
    let ok = unsafe { ctx.GetSelection(ec, TF_DEFAULT_SELECTION, &mut sel, &mut fetched) }.is_ok();
    // TF_SELECTION.range là ManuallyDrop: luôn lấy ra để Release đúng một lần.
    let range = std::mem::ManuallyDrop::into_inner(std::mem::replace(
        &mut sel[0].range,
        std::mem::ManuallyDrop::new(None),
    ));
    if ok && fetched > 0 {
        range
    } else {
        None
    }
}

/// Neo panel cạnh caret — chỉ **vị trí**, không đọc chữ của app (D8). Thứ tự
/// (R2-125 — trước đây Notepad Win11 rơi hết các nhánh nên panel không bao giờ
/// hiện, chỉ còn toast):
/// 1. `ITfContextView::GetTextExt` của caret (rect bề rộng 0 vẫn nhận);
/// 2. `GetTextExt` của **ký tự ngay trước caret** (app không đo range rỗng) —
///    neo cạnh phải ký tự đó;
/// 3. `GetGUIThreadInfo(thread hiện tại).rcCaret` (app IMM32/legacy) đổi
///    **client → màn hình**;
/// 4. góc dưới-trái bên trong control đang focus (gần đúng, vẫn hơn không hiện).
#[cfg(windows)]
pub(crate) fn caret_anchor(ctx: &ITfContext, ec: u32, _client_id: u32) -> Option<Anchor> {
    if let Some(anchor) = tsf_caret_anchor(ctx, ec) {
        return Some(anchor);
    }
    let info = gui_thread_info()?;
    system_caret_anchor(&info).or_else(|| focus_control_anchor(&info))
}

/// Bước cuối của [`caret_anchor`]: góc dưới-trái ô đang focus.
#[cfg(windows)]
pub fn focus_control_anchor(info: &GUITHREADINFO) -> Option<Anchor> {
    let focus = focus_hwnd(info);
    if focus.0.is_null() {
        return None;
    }
    let mut rc = RECT::default();
    // SAFETY: GetWindowRect chỉ đọc toạ độ cửa sổ.
    if unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowRect(focus, &mut rc) }.is_err() {
        return None;
    }
    Anchor::inside_bottom_left(rc.left, rc.top, rc.right, rc.bottom)
}

/// `GetGUIThreadInfo` của thread UI hiện tại (edit session chạy trên thread đó).
#[cfg(windows)]
fn gui_thread_info() -> Option<GUITHREADINFO> {
    // SAFETY: chỉ đọc id của thread hiện tại.
    gui_thread_info_of(unsafe { windows::Win32::System::Threading::GetCurrentThreadId() })
}

/// `GetGUIThreadInfo` của thread `thread` (hook đọc thread của cửa sổ đang gõ).
#[cfg(windows)]
pub fn gui_thread_info_of(thread: u32) -> Option<GUITHREADINFO> {
    let mut info = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // GetGUIThreadInfo nhận THREAD ID Win32 — `TsfShared::tid` là TfClientId
    // của TSF (đối số `RequestEditSession`), truyền vào đây luôn thất bại.
    // SAFETY: chỉ đọc trạng thái GUI của thread.
    unsafe { GetGUIThreadInfo(thread, &mut info).ok()? };
    Some(info)
}

/// Cửa sổ đang focus của thread (không có thì cửa sổ active).
#[cfg(windows)]
pub fn focus_hwnd(info: &GUITHREADINFO) -> windows::Win32::Foundation::HWND {
    if info.hwndFocus.0.is_null() {
        info.hwndActive
    } else {
        info.hwndFocus
    }
}

/// Bước 3 của [`caret_anchor`]: caret hệ thống (app IMM32/legacy), client → màn hình.
#[cfg(windows)]
pub fn system_caret_anchor(info: &GUITHREADINFO) -> Option<Anchor> {
    if info.hwndCaret.0.is_null() {
        return None;
    }
    // rcCaret là toạ độ CLIENT của hwndCaret.
    let mut tl = windows::Win32::Foundation::POINT {
        x: info.rcCaret.left,
        y: info.rcCaret.top,
    };
    let mut br = windows::Win32::Foundation::POINT {
        x: info.rcCaret.right,
        y: info.rcCaret.bottom,
    };
    // SAFETY: ClientToScreen chỉ đọc toạ độ cửa sổ.
    let ok = unsafe {
        windows::Win32::Graphics::Gdi::ClientToScreen(info.hwndCaret, &mut tl).as_bool()
            && windows::Win32::Graphics::Gdi::ClientToScreen(info.hwndCaret, &mut br).as_bool()
    };
    if !ok {
        return None;
    }
    Anchor::from_caret_rect(tl.x, tl.y, br.x, br.y)
}

/// QA-108 (E154): chỗ neo bảng gợi ý emoji `:` — chỉ caret THẬT (TSF → caret hệ thống), hoặc
/// caret đúng gần nhất của cùng cửa sổ focus khi app tạm chưa trả vị trí (Chromium/WebView2 lúc
/// gõ nhanh). Không bao giờ dùng bước 4 của [`caret_anchor`] (góc cả cửa sổ) — quyết định ở
/// [`crate::emoji_inline::pick_anchor`] (test P/N/B).
#[cfg(windows)]
fn recent_caret_anchor(
    shared: &TsfShared,
    ctx: &ITfContext,
    ec: u32,
) -> Option<(i32, i32, i32, i32)> {
    let info = gui_thread_info();
    let focus = info.as_ref().map_or(0, |i| focus_hwnd(i).0 as isize);
    let measured = tsf_caret_anchor(ctx, ec)
        .or_else(|| info.as_ref().and_then(system_caret_anchor))
        .map(|a| (a.left, a.top, a.right, a.bottom));
    let now = std::time::Instant::now();
    let cached = shared.emoji_anchor_cache.get().map(|(hwnd, anchor, at)| {
        let age = u64::try_from(now.saturating_duration_since(at).as_millis()).unwrap_or(u64::MAX);
        (hwnd, anchor, age)
    });
    let picked = crate::emoji_inline::pick_anchor(measured, cached, focus);
    if let Some(anchor) = measured {
        if focus != 0 {
            shared.emoji_anchor_cache.set(Some((focus, anchor, now)));
        }
    }
    picked
}

/// Bước 1–2 của [`caret_anchor`]: đo caret qua TSF (toạ độ màn hình).
#[cfg(windows)]
fn tsf_caret_anchor(ctx: &ITfContext, ec: u32) -> Option<Anchor> {
    // SAFETY: gọi trong edit session (ec hợp lệ); chỉ đọc toạ độ.
    unsafe {
        let view = ctx.GetActiveView().ok()?;
        let sel = selection_range(ctx, ec)?;
        let mut rc = RECT::default();
        let mut clipped = windows::core::BOOL::default();
        if view.GetTextExt(ec, &sel, &mut rc, &mut clipped).is_ok() {
            if let Some(anchor) = Anchor::from_caret_rect(rc.left, rc.top, rc.right, rc.bottom) {
                return Some(anchor);
            }
        }
        let prev = sel.Clone().ok()?;
        let mut shifted = 0i32;
        if prev
            .ShiftStart(ec, -1, &mut shifted, std::ptr::null())
            .is_ok()
            && shifted == -1
            && view.GetTextExt(ec, &prev, &mut rc, &mut clipped).is_ok()
        {
            return Anchor::from_caret_rect(rc.right, rc.top, rc.right, rc.bottom);
        }
        None
    }
}

/// P11/E62 math — dịch con trỏ trái `steps` ký tự sau khi commit text math
/// (con trỏ rơi vào placeholder đầu tiên của template `\frac{}{}`).
/// Trả `true` khi đã đặt selection thành công; `false` → caller fallback `set_caret_after`.
#[cfg(windows)]
pub(crate) fn shift_caret_left(ctx: &ITfContext, ec: u32, range: &ITfRange, steps: u16) -> bool {
    if steps == 0 {
        return false;
    }
    // SAFETY: gọi trong edit session với `ec` hợp lệ (cùng lưới set_caret_after).
    unsafe {
        let Ok(caret) = range.Clone() else {
            return false;
        };
        if caret.Collapse(ec, TF_ANCHOR_END).is_err() {
            return false;
        }
        let n = -(i32::from(steps.min(64)));
        let mut shifted: i32 = 0;
        if caret
            .ShiftStart(ec, n, &mut shifted, std::ptr::null())
            .is_err()
        {
            return false;
        }
        if caret.Collapse(ec, TF_ANCHOR_START).is_err() {
            return false;
        }
        let mut sel = [TF_SELECTION {
            range: std::mem::ManuallyDrop::new(Some(caret)),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: false.into(),
            },
        }];
        let ok = ctx.SetSelection(ec, &sel).is_ok();
        drop(std::mem::ManuallyDrop::into_inner(std::mem::replace(
            &mut sel[0].range,
            std::mem::ManuallyDrop::new(None),
        )));
        ok
    }
}

pub(crate) fn set_caret_after(ctx: &ITfContext, ec: u32, range: &ITfRange) {
    // SAFETY: gọi trong edit session; ManuallyDrop được giải phóng thủ công bên dưới.
    unsafe {
        let Ok(caret) = range.Clone() else { return };
        if caret.Collapse(ec, TF_ANCHOR_END).is_err() {
            return;
        }
        let mut sel = [TF_SELECTION {
            range: std::mem::ManuallyDrop::new(Some(caret)),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: false.into(),
            },
        }];
        let _ = ctx.SetSelection(ec, &sel);
        drop(std::mem::ManuallyDrop::into_inner(std::mem::replace(
            &mut sel[0].range,
            std::mem::ManuallyDrop::new(None),
        )));
    }
}

/// Chỉ tiếp tục sửa composition khi selection là caret rỗng đúng tại cuối range
/// của TIP. Click vào giữa từ hoặc chọn một phần composition phải commit trước,
/// nếu không `apply_plan` sẽ ghi đè phần người dùng đang sửa/chọn. Với text store
/// tối giản không trả được vị trí, giữ chính sách cũ: không tự chữa chỉ vì lỗi đọc.
#[cfg(windows)]
fn caret_at_composition_end(ec: u32, comp: &ITfComposition, sel: &ITfRange) -> bool {
    // SAFETY: gọi trong edit session.
    unsafe {
        let Ok(range) = comp.GetRange() else {
            return true;
        };
        // Cả start và end của selection phải trùng comp.end. Điều này đồng thời
        // yêu cầu selection rỗng; bất kỳ kết quả khác 0 nào đều là caret/selection
        // do app hoặc người dùng di chuyển.
        let start_at_end = range
            .CompareEnd(ec, sel, TF_ANCHOR_START)
            .map(|c| c == 0)
            .unwrap_or(true);
        let end_at_end = range
            .CompareEnd(ec, sel, TF_ANCHOR_END)
            .map(|c| c == 0)
            .unwrap_or(true);
        start_at_end && end_at_end
    }
}

/// Tín hiệu field in-proc: read-only, InputScope, style `ES_PASSWORD` của HWND focus.
#[cfg(windows)]
pub(crate) fn read_field_signals(ctx: &ITfContext, ec: u32, sel: &ITfRange) -> TsfFieldSignals {
    let mut signals = TsfFieldSignals::default();
    // SAFETY: các lời gọi đọc trong edit session; VARIANT được VariantClear đúng một lần.
    unsafe {
        if let Ok(status) = ctx.GetStatus() {
            signals.read_only = status.dwDynamicFlags & TF_SD_READONLY != 0;
        }
        if let Ok(prop) = ctx.GetProperty(&GUID_PROP_INPUTSCOPE) {
            if let Ok(mut var) = prop.GetValue(ec, sel) {
                if var.Anonymous.Anonymous.vt == VT_UNKNOWN {
                    let unk: Option<&IUnknown> = var.Anonymous.Anonymous.Anonymous.punkVal.as_ref();
                    if let Some(scope) = unk.and_then(|u| u.cast::<ITfInputScope>().ok()) {
                        signals.input_scopes = input_scopes(&scope);
                    }
                }
                let _ = VariantClear(&mut var);
            }
        }
    }
    signals.password_style = focus_is_password_edit();
    signals
}

#[cfg(windows)]
unsafe fn input_scopes(scope: &ITfInputScope) -> Vec<i32> {
    let mut ptr: *mut InputScope = std::ptr::null_mut();
    let mut count = 0u32;
    if scope.GetInputScopes(&mut ptr, &mut count).is_err() || ptr.is_null() {
        return Vec::new();
    }
    // SAFETY: TSF cấp mảng `count` phần tử bằng CoTaskMemAlloc; copy rồi giải phóng.
    let out = std::slice::from_raw_parts(ptr, count as usize)
        .iter()
        .map(|s| s.0)
        .collect();
    windows::Win32::System::Com::CoTaskMemFree(Some(ptr as *const _));
    out
}

/// Edit/RichEdit (Win32, WinForms, Delphi…) có `ES_PASSWORD`: UIA `IsPassword`
/// không đáng tin cho các control này (`docs/specs/tsf-spike.md` #9), còn style thì
/// đọc được ngay trong process, cùng thread UI.
#[cfg(windows)]
pub(crate) fn is_password_edit_hwnd(hwnd: windows::Win32::Foundation::HWND) -> bool {
    if hwnd.is_invalid() {
        return false;
    }
    // SAFETY: GetWindowLongW/GetClassNameW chỉ đọc thuộc tính HWND.
    unsafe {
        if GetWindowLongW(hwnd, GWL_STYLE) & ES_PASSWORD == 0 {
            return false;
        }
        let mut class = [0u16; 64];
        let len = GetClassNameW(hwnd, &mut class).max(0) as usize;
        String::from_utf16_lossy(&class[..len.min(class.len())])
            .to_ascii_lowercase()
            .contains("edit")
    }
}

#[cfg(windows)]
pub(crate) fn focus_is_password_edit() -> bool {
    // SAFETY: GetFocus chỉ đọc HWND đang focus của thread hiện tại.
    is_password_edit_hwnd(unsafe { GetFocus() })
}

#[cfg(windows)]
fn apply_display_attribute(ctx: &ITfContext, ec: u32, range: &ITfRange) {
    use crate::guids::DISPATTR_TEXTVN;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::TextServices::{
        CLSID_TF_CategoryMgr, ITfCategoryMgr, GUID_PROP_ATTRIBUTE,
    };

    thread_local! {
        /// Atom của `DISPATTR_TEXTVN` — đăng ký MỘT lần mỗi thread UI (như SampleIME
        /// lưu `_gaDisplayAttributeInput` lúc Activate) thay vì `CoCreateInstance` +
        /// `RegisterGUID` ở mỗi phím. 0 = chưa đăng ký được (thử lại lần sau).
        static ATOM: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }
    let mut atom = ATOM.with(|a| a.get());
    // SAFETY: COM đã khởi tạo; ctx và range hợp lệ trong edit session.
    unsafe {
        if atom == 0 {
            if let Ok(cat) = CoCreateInstance::<_, ITfCategoryMgr>(
                &CLSID_TF_CategoryMgr,
                None,
                CLSCTX_INPROC_SERVER,
            ) {
                atom = cat.RegisterGUID(&DISPATTR_TEXTVN).unwrap_or(0);
                ATOM.with(|a| a.set(atom));
            }
        }
        if atom != 0 {
            if let Ok(prop) = ctx.GetProperty(&GUID_PROP_ATTRIBUTE) {
                let var = VARIANT::from(atom as i32);
                let _ = prop.SetValue(ec, range, &var);
            }
        }
    }
}

/// Vòng 27 — dispatch hành động chuột từ panel assist (gọi trên thread UI của
/// app, nơi panel sống): Select → vẽ lại; Apply → A2 sửa một từ; FixAll →
/// A3 tự sửa cả câu (như Mode 2 nhưng **user chủ động** — precondition và
/// Undo 5 giây giống hệt).
#[cfg(windows)]
pub(crate) fn handle_overlay_mouse_action(
    shared: &Rc<TsfShared>,
    action: crate::overlay::OverlayMouseAction,
) {
    crate::trace::event(shared.tid, format_args!("assist mouse {action:?}"));
    if handle_drive_overlay_mouse(shared, action) {
        return;
    }
    match action {
        crate::overlay::OverlayMouseAction::Select(issue_index) => {
            // Chọn lỗi trong model + vẽ lại panel (không đụng document).
            if let Ok(mut slot) = shared.assist.try_borrow_mut() {
                if let Some(active) = slot.as_mut() {
                    if active.view.select_index(issue_index) {
                        let view = active.view.clone();
                        shared.overlay.set_view(&view);
                    }
                }
            }
        }
        crate::overlay::OverlayMouseAction::Apply(issue_index) => {
            // A2: ctx lưu trong ActiveAssist lúc show — click chuột KHÔNG có
            // edit cookie từ TSF nên tự xin session (sync → async).
            let ctx = shared
                .assist
                .try_borrow()
                .ok()
                .and_then(|slot| slot.as_ref().map(|a| a.ctx.clone()));
            let _ = apply_assist_suggestion(shared, ctx.as_ref(), issue_index);
        }
        crate::overlay::OverlayMouseAction::FixAll => {
            apply_sentence_fix_all(shared);
        }
    }
}

/// E213: chuột trên bảng Trợ lý do session hiện — chọn dòng thì vẽ lại, áp một lỗi / "Sửa tất cả" thì giao session
/// (một đường với Alt+1..3). `false` = bảng này không phải của session (bôi đen — đường riêng bên dưới).
#[cfg(windows)]
fn handle_drive_overlay_mouse(
    shared: &Rc<TsfShared>,
    action: crate::overlay::OverlayMouseAction,
) -> bool {
    use crate::overlay::OverlayMouseAction as M;
    let (ctx, assist_action) = {
        let Ok(mut slot) = shared.drive_assist.try_borrow_mut() else {
            return false;
        };
        let Some(a) = slot.as_mut() else {
            return false;
        };
        let assist_action = match action {
            M::Select(i) => {
                if a.view.select_index(i) {
                    shared.overlay.set_view(&a.view);
                }
                return true;
            }
            M::Apply(i) => match u16::try_from(i) {
                Ok(index) => textvn_session::AssistAction::Select { index },
                Err(_) => return true,
            },
            M::FixAll => textvn_session::AssistAction::FixAll,
        };
        (a.ctx.clone(), assist_action)
    };
    drive_hide_assist(shared);
    request_assist_action(shared, &ctx, assist_action);
    true
}

/// Giao một hành động trên bảng Trợ lý cho session (trong edit session) — một đường cho phím, chuột và phím giữ
/// chỗ Alt+1..3.
#[cfg(windows)]
pub(crate) fn request_assist_action(
    shared: &Rc<TsfShared>,
    ctx: &ITfContext,
    action: textvn_session::AssistAction,
) -> bool {
    let session: ITfEditSession =
        DriveAssistActionSession::new(shared.clone(), ctx.clone(), action, Rc::default()).into();
    let ok = request_sync_or_async(ctx, shared.tid, &session);
    crate::trace::event(shared.tid, format_args!("assist action session={ok}"));
    ok
}

/// E218: Ctrl+Z ngay sau bản sửa do session áp ⇒ session hoàn tác (cửa sổ thời gian + đối chiếu chữ của session).
/// `true` = đã hoàn tác (nuốt phím); `false` = không có gì để hoàn tác / không áp được ⇒ Ctrl+Z tới app.
#[cfg(windows)]
pub(crate) fn undo_drive_fix(shared: &Rc<TsfShared>, ctx: &ITfContext) -> bool {
    let pending = shared
        .drive
        .try_borrow()
        .is_ok_and(|d| d.session.host().is_some_and(|h| h.applied_fix().is_some()));
    if !pending {
        return false;
    }
    let applied = Rc::new(Cell::new(false));
    let session: ITfEditSession = DriveAssistActionSession::new(
        shared.clone(),
        ctx.clone(),
        textvn_session::AssistAction::Undo,
        applied.clone(),
    )
    .into();
    // CHỈ đồng bộ: phải biết kết quả trước khi trả lời phím (bất đồng bộ + Ctrl+Z của app = hoàn tác hai lần).
    // SAFETY: ctx/session hợp lệ trong callback của TSF.
    let hr = unsafe { ctx.RequestEditSession(shared.tid, &session, TF_ES_SYNC | TF_ES_READWRITE) };
    matches!(hr, Ok(code) if code.is_ok()) && applied.get()
}

/// E213: Alt+1..3 (kể cả tới qua phím giữ chỗ `OnPreservedKey`). Bảng của session ⇒ giao session; bảng bôi đen ⇒
/// đường riêng. `false` = không có mục thứ `index` (phím trả lại cho app).
#[cfg(windows)]
pub(crate) fn apply_assist_index(
    shared: &Rc<TsfShared>,
    ctx: Option<&ITfContext>,
    index: usize,
) -> bool {
    let drive = shared
        .drive_assist
        .try_borrow()
        .ok()
        .and_then(|s| s.as_ref().map(|a| (a.ctx.clone(), a.view.issues.len())));
    let Some((shown_ctx, count)) = drive else {
        apply_assist_suggestion(shared, ctx, index);
        return true;
    };
    let Some(index) = u16::try_from(index)
        .ok()
        .filter(|i| usize::from(*i) < count)
    else {
        return false;
    };
    drive_hide_assist(shared);
    request_assist_action(
        shared,
        ctx.unwrap_or(&shown_ctx),
        textvn_session::AssistAction::Select { index },
    );
    true
}

/// `↑`/`↓` trên bảng của vùng bôi đen: đổi lỗi đang chọn (vòng tròn) rồi vẽ lại.
#[cfg(windows)]
pub(crate) fn select_assist_issue(shared: &TsfShared, delta: isize) {
    let updated = shared.assist.try_borrow_mut().ok().and_then(|mut slot| {
        let active = slot.as_mut()?;
        active.view.select(delta).then(|| active.view.clone())
    });
    // `set_view` gọi Win32 — chỉ sau khi đã trả borrow.
    if let Some(view) = updated {
        shared.overlay.set_view(&view);
    }
}

/// "Sửa tất cả" — nút chuột lẫn Enter trên popup (Vòng 31): tính kế hoạch A3
/// từ model đang hiện rồi xin edit session áp dụng qua `request_sync_or_async`
/// (chuột/phím không có edit cookie từ TSF). `ApplySentenceFixSession::apply`
/// tự kiểm precondition (selection rỗng, buffer còn là câu của ta) và lưu
/// Undo 5 giây; popup từ bôi đen đi nhánh `ApplySelectionFixSession`.
#[cfg(windows)]
pub(crate) fn apply_sentence_fix_all(shared: &Rc<TsfShared>) {
    // Vòng 32: tính plan TRƯỚC khi take — popup chỉ chứa lỗi chỉ-gợi ý (không
    // có lỗi objective) thì "Sửa tất cả" không làm được gì ⇒ GIỮ nguyên popup
    // (người dùng còn bấm được từng gợi ý), thay vì đóng mà không có gì xảy
    // ra — trước đây Enter trên popup selection như vậy bị nuốt phím oan.
    let has_plan = shared.assist.try_borrow().ok().and_then(|slot| {
        let active = slot.as_ref()?;
        let thread = shared.thread.try_borrow().ok()?;
        let glyph_len = |text: &str| thread.engine.glyph_len_of(text);
        let all_issues = active.check.all_issue_views();
        plan_sentence_user_fix(&active.sentence, &all_issues, glyph_len)
            .map(|_| ())
            .or_else(|| {
                active
                    .selection
                    .as_ref()
                    .and_then(|_| plan_fix(&active.view, active.view.selected, glyph_len))
                    .map(|_| ())
            })
    });
    if has_plan.is_none() {
        crate::trace::event(shared.tid, format_args!("assist fix-all: no plan"));
        return;
    }
    let Some(active) = shared
        .assist
        .try_borrow_mut()
        .ok()
        .and_then(|mut slot| slot.take())
    else {
        return;
    };
    hide_assist_overlay(shared);
    let all_issues = active.check.all_issue_views();
    // Vòng 30: popup đến từ bôi đen → sửa bằng SetText đúng vùng chọn
    // (precondition: text vùng chọn vẫn bằng câu đã check — session tự kiểm).
    if let Some(range) = active.selection.clone() {
        if let Some(doc_rpt) = active.document_report.as_ref() {
            if let Some((fixed, fixes)) =
                crate::assist::apply_document_selection_fix_all(&active.sentence, doc_rpt)
            {
                crate::selection_check::request_apply_selection_fix(
                    shared,
                    &active.ctx,
                    &range,
                    &active.sentence,
                    &fixed,
                    fixes,
                );
            }
            return;
        }
        // Đường cũ (không qua SEL-1): sửa cả câu ⇒ không biết chính xác số lỗi đã áp ⇒ 0 (không thổi
        // phồng `sel_fixes`, G19c); sửa một mục ⇒ đúng 1.
        let fixed = {
            let Ok(thread) = shared.thread.try_borrow() else {
                return;
            };
            let glyph_len = |text: &str| thread.engine.glyph_len_of(text);
            if let Some(plan) = plan_sentence_user_fix(&active.sentence, &all_issues, glyph_len) {
                let head: String = active.sentence.chars().take(plan.delete_from).collect();
                Some((head + &plan.replacement.iter().collect::<String>(), 0))
            } else {
                plan_fix(&active.view, active.view.selected, glyph_len).map(|plan| {
                    let head_len = active
                        .sentence
                        .chars()
                        .count()
                        .saturating_sub(plan.delete_chars);
                    let head: String = active.sentence.chars().take(head_len).collect();
                    (head + &plan.replacement.iter().collect::<String>(), 1)
                })
            }
        };
        let Some((fixed, fixes)) = fixed else {
            return;
        };
        crate::selection_check::request_apply_selection_fix(
            shared,
            &active.ctx,
            &range,
            &active.sentence,
            &fixed,
            fixes,
        );
        return;
    }
    let plan = {
        let Ok(thread) = shared.thread.try_borrow() else {
            return;
        };
        let glyph_len = |text: &str| thread.engine.glyph_len_of(text);
        // Kế hoạch chỉ áp **lỗi objective** (auto_fixable) — lỗi chỉ-gợi ý giữ
        // lại cho người dùng quyết (A1), đúng ngữ nghĩa Mode 2.
        plan_sentence_user_fix(&active.sentence, &all_issues, glyph_len)
    };
    let Some(plan) = plan else {
        return;
    };
    let session: ITfEditSession = ApplySentenceFixSession::new(
        shared.clone(),
        active.ctx.clone(),
        active.check.clone(),
        plan,
        active.from_recheck,
        false,
    )
    .into();
    let requested = request_fix_after_settle(shared, &active.ctx, session);
    crate::trace::event(
        shared.tid,
        format_args!("assist fix-all: session requested={requested}"),
    );
}

/// R2-120h — throttle drain dữ liệu học: drain mỗi phím sẽ spawn thread IPC liên tục khi gõ nhanh.
/// Nhận bộ đếm hiện tại, trả `(bộ đếm mới, có drain lúc này)`: drain ở phím thứ 20 rồi về 0
/// (không dùng `%`/`is_multiple_of` — R2-120a: rustc Debian trixie).
pub(crate) fn style_drain_due(counter: u32) -> (u32, bool) {
    let n = counter.saturating_add(1);
    if n >= 20 {
        (0, true)
    } else {
        (n, false)
    }
}

/// E30 — Precondition 3 của sửa câu: buffer câu của core vẫn là câu lúc hiện overlay, HOẶC
/// popup được dựng từ `recheck_after_fix` (lần sửa trước đã đổi buffer; Precondition 5
/// `verify_delete_range` vẫn xác minh nội dung thật trước caret). Thiếu nhánh re-check thì lần
/// sửa thứ hai trong popup re-check không bao giờ chạy.
pub(crate) fn assist_buffer_is_ours(
    from_recheck: bool,
    tail_now: Option<&str>,
    sentence: &str,
) -> bool {
    from_recheck || tail_now == Some(sentence)
}

#[cfg(all(test, windows))]
mod tests {
    use crate::input_scope;
    use windows::Win32::UI::TextServices::*;

    /// R2-120h: drain dữ liệu học mỗi 20 phím ranh giới — không phải mỗi phím.
    #[test]
    fn r2_120h_drain_hoc_moi_20_phim() {
        use super::style_drain_due;
        let mut c = 0;
        let mut drains = 0;
        for _ in 0..100 {
            let (next, due) = style_drain_due(c);
            c = next;
            drains += u32::from(due);
        }
        assert_eq!(drains, 5, "100 phím ⇒ đúng 5 lần drain");
        assert_eq!(style_drain_due(18), (19, false));
        assert_eq!(style_drain_due(19), (0, true));
        assert_eq!(style_drain_due(u32::MAX), (0, true), "không tràn");
    }

    /// E30: popup re-check sau lần sửa đầu phải sửa tiếp được (buffer đã đổi); ngoài re-check,
    /// buffer lệch câu lúc hiện overlay ⇒ không sửa.
    #[test]
    fn e30_recheck_van_sua_tiep_khi_buffer_da_doi() {
        use super::assist_buffer_is_ours;
        assert!(assist_buffer_is_ours(
            true,
            Some("câu sau khi sửa"),
            "câu lúc hiện popup"
        ));
        assert!(assist_buffer_is_ours(true, None, "câu"));
        assert!(assist_buffer_is_ours(false, Some("câu"), "câu"));
        assert!(!assist_buffer_is_ours(false, Some("câu khác"), "câu"));
        assert!(
            !assist_buffer_is_ours(false, None, "câu"),
            "không mượn được engine ⇒ không sửa"
        );
    }

    #[test]
    fn input_scope_constants_match_sdk() {
        assert_eq!(input_scope::IS_URL, IS_URL.0);
        assert_eq!(input_scope::IS_PASSWORD, IS_PASSWORD.0);
        assert_eq!(input_scope::IS_SEARCH, IS_SEARCH.0);
        assert_eq!(input_scope::IS_NUMERIC_PASSWORD, IS_NUMERIC_PASSWORD.0);
        assert_eq!(input_scope::IS_NUMERIC_PIN, IS_NUMERIC_PIN.0);
        assert_eq!(input_scope::IS_ALPHANUMERIC_PIN, IS_ALPHANUMERIC_PIN.0);
        assert_eq!(
            input_scope::IS_ALPHANUMERIC_PIN_SET,
            IS_ALPHANUMERIC_PIN_SET.0
        );
    }

    /// D27: số Backspace lấy từ glyph của core; 0/tràn `i32` ⇒ không sửa.
    #[test]
    fn backspace_shift_tu_glyph_va_tu_choi_so_vo_ly() {
        assert_eq!(super::backspace_shift(1), Some(-1));
        assert_eq!(super::backspace_shift(5), Some(-5));
        assert_eq!(super::backspace_shift(0), None, "0 glyph = không sửa");
        assert_eq!(
            super::backspace_shift(u32::MAX),
            None,
            "không biểu diễn được trong i32 = không sửa"
        );
    }

    /// R-2 (fail-safe): vùng sắp xoá phải **đúng** bằng đuôi câu engine biết.
    #[test]
    fn verify_delete_range_fail_safe_khi_lenh() {
        let tail = "tôi tôi đi học .";
        let wide: Vec<u16> = tail.encode_utf16().collect();
        // Khớp ⇒ được phép sửa.
        assert!(super::verify_delete_range(&wide, tail, wide.len() as u32));
        // Lệch (caret ở chỗ khác / app tự sửa) ⇒ KHÔNG sửa.
        assert!(!super::verify_delete_range(
            &wide,
            "tôi tôi đi học",
            wide.len() as u32
        ));
        assert!(!super::verify_delete_range(
            &wide[..4],
            tail,
            wide.len() as u32
        ));
        // Số glyph ≠ số code unit ⇒ không xác minh được ⇒ không sửa (emoji/legacy).
        assert!(!super::verify_delete_range(
            &wide,
            tail,
            wide.len() as u32 + 1
        ));
        // Rỗng ⇒ không sửa.
        assert!(!super::verify_delete_range(&[], "", 0));
    }

    /// Đuôi câu engine biết = `delete_chars` ký tự cuối của câu.
    #[test]
    fn expected_tail_lay_duoi_cau() {
        assert_eq!(super::expected_tail("tôi tôi đi học .", 9), " đi học .");
        assert_eq!(super::expected_tail("tôi tôi đi học .", 0), "");
        // `delete_chars` vượt độ dài câu ⇒ lấy hết (không panic).
        assert_eq!(super::expected_tail("abc", 99), "abc");
    }

    /// R-3: state hoàn tác phải bị xoá khi người dùng gõ phím khác.
    #[test]
    fn clear_assist_undo_xoa_state() {
        let client = crate::ipc_client::IpcClient::global("test_undo_clear.exe");
        let thread = crate::ThreadState::new("test_undo_clear.exe", 0).unwrap();
        let shared = super::TsfShared::new(2, client, thread);
        assert!(shared.assist_undo.try_borrow().unwrap().is_none());
        *shared.assist_undo.try_borrow_mut().unwrap() = Some(crate::assist::AssistUndoState::new(
            "tôi tôi".to_string(),
            "tôi".to_string(),
            3,
            1,
        ));
        assert!(shared.assist_undo.try_borrow().unwrap().is_some());
        shared.clear_assist_undo();
        assert!(shared.assist_undo.try_borrow().unwrap().is_none());
    }

    /// R-5: ngữ nghĩa Mode 2 **duy nhất** cho 3 OS — chỉ phụ thuộc `assist.mode` (0.2.75).
    #[test]
    fn mode_2_chi_phu_thuoc_che_do_autocorrect() {
        use textvn_config::AssistMode;
        assert!(crate::assist::mode2_auto_fix_enabled(
            AssistMode::Autocorrect
        ));
        // highlight chỉ gợi ý; off tắt hẳn — `assist.auto_fix` không còn ảnh hưởng.
        assert!(!crate::assist::mode2_auto_fix_enabled(
            AssistMode::Highlight
        ));
        assert!(!crate::assist::mode2_auto_fix_enabled(AssistMode::Off));
        // Mode 1 (điểm hiển thị) bật khi mode != off.
        assert!(crate::assist::mode1_display_enabled(AssistMode::Highlight));
        assert!(crate::assist::mode1_display_enabled(
            AssistMode::Autocorrect
        ));
        assert!(!crate::assist::mode1_display_enabled(AssistMode::Off));
    }

    /// L3 (P4-0 §5.1): engine sửa bằng `Fix::Delete` — **xoá** span (khoảng
    /// trắng thừa); `suggest` chỉ là đầu câu để hiển thị. Adapter KHÔNG được
    /// chèn `suggest` (chèn ⇒ nhân đôi dấu câu "xin chào,, bạn").
    #[test]
    fn l3_xoa_span_khong_nhan_doi_dau_cau() {
        let sentence = "xin chào , bạn";
        // Span THẬT của engine cho L3 = khoảng trắng thừa (8..9); `suggest` =
        // dấu câu (chỉ để hiển thị) — xem `assist/src/rules/space_before_punct.rs`.
        let issue = crate::assist::IssueView {
            start: 8,
            end: 9,
            message: "Thừa khoảng trắng trước dấu câu".to_string(),
            suggestion: Some(",".to_string()),
            auto_fixable: true,
            kind: textvn_ffi::IME_ASSIST_KIND_SPACE_BEFORE_PUNCT,
            confidence: 100,
        };
        let view =
            crate::assist::OverlayView::from_parts(sentence.chars().collect(), vec![issue], 1)
                .expect("view");

        // Mode 2 (A3): theo kind ⇒ kế hoạch XOÁ span (không chèn `suggest`).
        let plan =
            crate::assist::plan_sentence_user_fix(sentence, &view.issues, |t| t.chars().count())
                .expect("plan");
        assert_eq!(plan.delete_from, 8);
        assert_eq!(plan.original_tail, " , bạn");
        let replacement: String = plan.replacement.iter().collect();
        assert_eq!(replacement, ", bạn");
        let prefix: String = sentence.chars().take(plan.delete_from).collect();
        assert_eq!(
            format!("{prefix}{replacement}"),
            "xin chào, bạn",
            "dấu câu KHÔNG được nhân đôi"
        );

        // Mode 1 (A2): cùng ngữ nghĩa `Fix::Delete` (kind) ⇒ xoá span, KHÔNG
        // chèn `suggest` (không cần nhánh riêng cho L3).
        let a2 =
            crate::assist::plan_fix(&view, 0, |t: &str| t.chars().count()).expect("kế hoạch A2");
        assert_eq!(a2.delete_chars, " , bạn".chars().count());
        assert_eq!(a2.delete_glyphs, 6);
        assert_eq!(a2.replacement.iter().collect::<String>(), ", bạn");
    }

    #[test]
    fn tsf_shared_assist_auto_fix_state_tracking() {
        let client = crate::ipc_client::IpcClient::global("test_autofix.exe");
        let thread = crate::ThreadState::new("test_autofix.exe", 0).unwrap();
        let shared = super::TsfShared::new(1, client, thread);

        // Ban đầu assist tắt
        assert!(!shared.is_assist_auto_fix_enabled());

        // Bật assist trong IPC
        client
            .state
            .assist_enabled
            .store(true, std::sync::atomic::Ordering::Release);
        // Nhưng auto_fix mặc định là Off -> vẫn false
        assert!(!shared.is_assist_auto_fix_enabled());

        // Nạp config với mode = autocorrect và auto_fix = safe (chuẩn Mode 2)
        let cfg_json = br#"{"config_version":1,"assist":{"mode":"autocorrect","auto_fix":"safe"}}"#;
        shared
            .thread
            .borrow_mut()
            .reload_config_bytes(cfg_json)
            .unwrap();
        assert!(shared.is_assist_auto_fix_enabled());

        // Tắt assist từ tray kill-switch -> false
        client
            .state
            .assist_enabled
            .store(false, std::sync::atomic::Ordering::Release);
        assert!(!shared.is_assist_auto_fix_enabled());
    }

    /// E254 P/N/B: thử nạp lại tệp cấu hình cả khi IPC `config_version() == 0`, có giãn nhịp khi tệp còn bị khoá.
    #[test]
    fn e254_config_reload_retry_when_ipc_zero_and_backoff_pnb() {
        use super::{ConfigSyncState, CONFIG_RETRY_INTERVAL_MS};

        // P1: đọc hụt lúc khởi động khi khay chưa chạy (latest == 0) ⇒ phím đầu tiên phải thử lại ngay.
        let mut s = ConfigSyncState::new(false, 0);
        assert!(s.should_reload(0, 0));
        assert!(s.should_reload(0, 10));

        // P2: lần thử lại vẫn hụt (tệp bị khoá) ⇒ giãn nhịp CONFIG_RETRY_INTERVAL_MS, không mở tệp ở mọi phím.
        s.note_result(0, false, 10);
        assert!(!s.should_reload(0, 10));
        assert!(!s.should_reload(0, 10 + CONFIG_RETRY_INTERVAL_MS - 1));
        assert!(s.should_reload(0, 10 + CONFIG_RETRY_INTERVAL_MS));

        // P3: nạp lại thành công ở latest == 0 ⇒ không đọc lại nữa khi version chưa đổi.
        s.note_result(0, true, 10 + CONFIG_RETRY_INTERVAL_MS);
        assert!(!s.should_reload(0, 10 + CONFIG_RETRY_INTERVAL_MS));
        assert!(!s.should_reload(0, 10_000));

        // N: khởi động đọc thành công (latest == 0 hoặc latest == 3) ⇒ không đọc lại vô ích.
        let clean_zero = ConfigSyncState::new(true, 0);
        assert!(!clean_zero.should_reload(0, 0));
        assert!(!clean_zero.should_reload(0, 9999));
        let clean_v3 = ConfigSyncState::new(true, 3);
        assert!(!clean_v3.should_reload(3, 500));
        assert!(!clean_v3.should_reload(0, 500));

        // B: tray lưu bản mới trong lúc bản cũ đang giãn nhịp hụt ⇒ bản mới hơn nạp ngay, không chờ hết hạn.
        let mut bumped = ConfigSyncState::new(true, 1);
        assert!(bumped.should_reload(2, 100));
        bumped.note_result(2, false, 100);
        assert!(!bumped.should_reload(2, 200));
        assert!(bumped.should_reload(3, 200));
        bumped.note_result(3, true, 200);
        assert!(!bumped.should_reload(3, 200));
        assert!(!bumped.should_reload(3, 200 + CONFIG_RETRY_INTERVAL_MS));
    }

    /// E257 (P/N/B): chọn chiến lược xoá `delete_before` trên TSF cho cả 3 lớp ứng dụng:
    /// Notepad/Word (TsfAtomic), TextStore từ chối `ITfComposition::ShiftStart` (TsfCloseThenReplace),
    /// CUAS kể cả khi `comp.is_some()` (CuasSchedule), và Chromium/Electron khi TSF không lùi được
    /// qua chữ đã commit (DirectBackAndChar), kèm biên an toàn (`MAX_DIRECT_DELETE = 64`, `cursor_left`,
    /// `end = false`, mất cửa sổ đích).
    #[test]
    fn e257_delete_before_strategy_covers_tsf_cuas_and_chromium_pnb() {
        use super::{select_delete_before_strategy, DeleteBeforeStrategy as S};

        // Không có delete_before → None.
        assert_eq!(
            select_delete_before_strategy(0, true, 0, true, true, false, false, false, false, true),
            S::None
        );
        // P1: Word / Notepad Win11 — TSF lùi đủ & nới composition thành công → TsfAtomic.
        assert_eq!(
            select_delete_before_strategy(9, true, 0, true, true, false, true, true, false, true),
            S::TsfAtomic
        );
        // P2: TSF lùi đủ nhưng `ITfComposition::ShiftStart` bị từ chối khi chốt (`end=true`) → TsfCloseThenReplace.
        assert_eq!(
            select_delete_before_strategy(9, true, 0, true, true, false, true, false, false, true),
            S::TsfCloseThenReplace
        );
        // P3: CUAS (Notepad++/WinForms/Edit) kể cả khi `has_comp=true` (`=15000000bc` + Tab) → CuasSchedule.
        assert_eq!(
            select_delete_before_strategy(9, true, 0, true, true, true, false, false, true, false),
            S::CuasSchedule
        );
        // P4: Chromium/Electron (Antigravity/Claude/Chrome/VS Code) — `!is_transitory` & `!tsf_shifted_ok` → DirectBackAndChar.
        assert_eq!(
            select_delete_before_strategy(9, true, 0, true, true, false, false, false, false, true),
            S::DirectBackAndChar
        );

        // N/B: không đủ điều kiện an toàn → FailOpen.
        assert_eq!(
            select_delete_before_strategy(9, false, 0, true, true, false, true, false, false, true),
            S::FailOpen,
            "end=false must not force close composition"
        );
        assert_eq!(
            select_delete_before_strategy(9, true, 1, true, true, false, false, false, false, true),
            S::FailOpen,
            "cursor_left > 0 must not use direct path"
        );
        assert_eq!(
            select_delete_before_strategy(
                9, true, 0, false, true, false, false, false, false, true
            ),
            S::FailOpen,
            "missing replacement text must not use direct path"
        );
        assert_eq!(
            select_delete_before_strategy(9, true, 0, true, true, true, false, false, false, true),
            S::FailOpen,
            "CUAS without committed_before verification must not blind-delete"
        );
        assert_eq!(
            select_delete_before_strategy(
                64, true, 0, true, true, false, false, false, false, true
            ),
            S::DirectBackAndChar,
            "boundary at MAX_DIRECT_DELETE = 64"
        );
        assert_eq!(
            select_delete_before_strategy(
                65, true, 0, true, true, false, false, false, false, true
            ),
            S::FailOpen,
            "exceeding 65 chars must FailOpen"
        );
        assert_eq!(
            select_delete_before_strategy(
                9, true, 0, true, true, false, false, false, false, false
            ),
            S::FailOpen,
            "missing valid Unicode target window must FailOpen"
        );
    }

    /// E257: chạy đúng chuỗi `=15000000bc` + Tab qua `Drive::new(None)` (cấu hình mặc định sản phẩm)
    /// xác nhận `comp` đang mở `"bc"` và phím Tab sinh đúng `delete_before = 9`, `end = true`,
    /// `eaten = true`, `text = "Mười lăm triệu đồng chẵn"`.
    #[test]
    fn e257_money_shorthand_default_config_tab_plan_pnb() {
        use textvn_session::{SessionCommand, SessionEvent};
        let mut drive = crate::drive::Drive::new(None);
        let mut composing = false;
        let mut now_ms = 1_000u64;
        for ch in "=15000000bc".chars() {
            let vk = match ch {
                '=' => 0xBBu32,
                '0'..='9' => ch as u32,
                'a'..='z' => (ch as u8 - b'a' + b'A') as u32,
                _ => unreachable!(),
            };
            let cmds = drive.session.event(SessionEvent::KeyDown {
                vk,
                ch: ch as u32,
                mods: 0,
                now_ms,
            });
            now_ms += 40;
            let applied = crate::drive::plan_from_commands(cmds.as_slice(), composing);
            if let Some(p) = applied.preedit_after {
                composing = !p.is_empty();
            }
        }
        assert!(composing, "`bc` must be composing before Tab");

        now_ms += 40;
        let cmds = drive.session.event(SessionEvent::KeyDown {
            vk: crate::compose::vk::TAB,
            ch: '\t' as u32,
            mods: 0,
            now_ms,
        });
        assert!(
            cmds.as_slice()
                .iter()
                .any(|c| matches!(c, SessionCommand::EatKey)),
            "Tab expanding =15000000bc must be eaten"
        );
        let applied = crate::drive::plan_from_commands(cmds.as_slice(), composing);
        assert_eq!(applied.eaten, Some(true));
        assert_eq!(applied.plans.len(), 1);
        let p = &applied.plans[0];
        assert_eq!(p.delete_before, 9, "must delete 9 committed chars");
        assert!(p.end);
        assert_eq!(p.cursor_left, 0);
        assert_eq!(
            p.text
                .as_ref()
                .map(|v| v.iter().collect::<String>())
                .as_deref(),
            Some("M\u{01b0}\u{1edd}i l\u{0103}m tri\u{1ec7}u \u{0111}\u{1ed3}ng ch\u{1eb5}n")
        );
    }
}
