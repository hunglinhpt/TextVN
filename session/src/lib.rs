// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn-session` — khung session nghiệp vụ dùng chung cho 3 OS (P0-6 §3, task SF-1a).
//!
//! Một [`Session`] là trạng thái nghiệp vụ của MỘT ô nhập (input context): một instance
//! session / context TSF / `IBusEngine` / `fcitx::InputContext` / `IMKInputController`.
//! Adapter dịch sự kiện OS thành [`SessionEvent`] đưa vào [`Session::event`], nhận lại
//! [`SessionCommand`] để áp bằng API OS. Mọi nghiệp vụ chung (toggle, compose, batch,
//! ghost, trợ lý, field, ipc) sẽ nằm ở crate này — adapter KHÔNG ra quyết định nghiệp vụ
//! (P0-6 §2, G22).
//!
//! # Trạng thái hiện tại (SF-2 — toggle + batch)
//!
//! Đã hợp nhất khối `toggle` ([`toggle::ToggleState`]) và `batch` ([`batch::EditBatch`])
//! theo P0-6 §5; luật compose/ghost/assist/field còn lại chuyển tiếp ở SF-3..SF-7.
//! Hợp đồng phím thường vẫn trả [`SessionCommand::ForwardKey`], riêng tổ hợp chuyển
//! Việt/Anh (`Ctrl+Shift` nhấn-thả hoặc `Ctrl+Shift+Space`) phát [`SessionCommand::ModeIndicator`].
//!
//! # Bất biến kiến trúc (P0-6 §2 — giữ nguyên trong mọi SF-*)
//!
//! 1. Không I/O (`std::fs`, mạng), không thread, không đồng hồ hệ thống — thời gian đến
//!    qua sự kiện (`now_ms`) ⇒ tất định, test được, chạy được trong `cli replay`.
//! 2. Adapter chỉ: (a) dịch sự kiện OS → `SessionEvent`, (b) áp `SessionCommand` bằng
//!    API OS, (c) vẽ UI, (d) cấp timer/IPC transport.
//! 3. Không log nội dung gõ (G8) — crate này không có API log nào.
//! 4. Một session = một luồng (thread của context); không `Send` qua FFI.
//! 5. Panic phải bị chặn ở biên FFI (`catch_unwind` — SF-1b), không vượt ra adapter.
//!
//! # Luật đầu ra (P0-6 §3 — dùng chung mọi OS, R2-165/R2-167)
//!
//! - Mỗi sự kiện: tối đa 1 [`SessionCommand::DeleteBefore`], tối đa 1
//!   [`SessionCommand::Commit`]; `Commit` đứng TRƯỚC `SetPreedit { text: "" }` (ẩn
//!   preedit) — [`Commands::push`] chặn bằng `debug_assert`, test thuộc tính ở
//!   `session/tests/invariants.rs`.
//! - Với mỗi [`SessionEvent::KeyDown`]: đúng MỘT trong [`SessionCommand::ForwardKey`] /
//!   [`SessionCommand::EatKey`].
//! - Ô `secure` ⇒ không `Ghost`, không `AssistShow`, không IPC chứa chữ (S3).
#![forbid(unsafe_code)]

pub mod assist;
pub mod batch;
pub mod compose;
pub mod doc;
pub mod document;
pub mod emoji;
pub mod emoji_keys;
pub mod engine_opts;
pub mod ghost;
pub mod hook_assist;
pub mod hook_rules;
pub mod idle;
pub mod imk;
pub mod imk_host;
pub mod math_palette;
pub mod pipeline;
pub mod reset;
pub mod toggle;
pub mod toggle_corpus;
pub mod xkb;

pub use batch::{EditBatch, EDIT_BATCH_MAX_BYTES};
pub use document::{
    apply_checked_with_mask, document_apply_safe, document_check, document_check_with,
    ApplyPreviewError, ApplyPreviewResult, DocumentEdit, DocumentPolicy, DocumentPreview,
    DocumentReport, DocumentStatus, DOCUMENT_MAX_CHARS,
};
pub use toggle::{ToggleOutcome, ToggleState, CTRL_TAP_MAX_MS, TOGGLE_DEBOUNCE_MS};

/// Năng lực adapter khai báo cho session — session chỉ ra lệnh adapter làm được
/// (P0-6 §3). Mỗi adapter lập một `Caps` khi tạo session theo nền tảng của nó.
///
/// Trên TSF `forward_key` thường là `false` (không ăn phím ⇒ phím tự đi tiếp),
/// IBus/Fcitx5 là `true` (phải gọi forward tường minh). `inline_ghost` là `true`
/// duy nhất trên TSF; IBus (aux) và IMK (panel) vẽ chữ mờ ở dòng/phụ-panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Caps {
    /// Vẽ được preedit tại caret (TSF composition · IBus/Fcitx5 preedit · IMK marked text).
    pub preedit: bool,
    /// Đọc được chữ trước caret (surrounding text).
    pub surrounding_text: bool,
    /// Xoá trước caret không cần giả lập Backspace.
    pub delete_surrounding: bool,
    /// Vẽ được chữ mờ TẠI CARET (TSF) — `false`: dòng phụ (IBus aux, IMK panel).
    pub inline_ghost: bool,
    /// Adapter nhận key-up (E79: vẽ chữ mờ ở key-up).
    pub key_up_events: bool,
    /// Trả phím cho app tường minh được (IBus/Fcitx5 forward; TSF "không ăn" là đủ).
    pub forward_key: bool,
}

impl Caps {
    /// Không năng lực gì — passthrough tuyệt đối (ô secure/terminal tối giản).
    #[must_use]
    pub const fn none() -> Self {
        Self {
            preedit: false,
            surrounding_text: false,
            delete_surrounding: false,
            inline_ghost: false,
            key_up_events: false,
            forward_key: false,
        }
    }
}

/// Loại reset toolkit/app yêu cầu (P0-6 §5 hàng *reset*, R2-171/E78).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetKind {
    /// Toolkit chủ động reset (IBus `engine_reset`, Fcitx5 `reset`).
    Toolkit,
    /// Reset do mất/nhận focus.
    Focus,
    /// Reset do app (ví dụ app tự xoá buffer).
    App,
    /// E227: con trỏ rời rồi quay về ĐÚNG ô vừa bấm Enter, không do bấm chuột (Zalo làm vậy sau khi gửi tin).
    /// Adapter xác minh ô và chuột; hạn thời gian và phím xen giữa do session xét.
    FocusReturn,
    /// E238: như [`ResetKind::Toolkit`], ở client chỉ gửi reset này khi CHƯA thấy chữ đang soạn, và không ai chốt chữ đó
    /// thay bộ gõ (GTK + IBus trên X11). Reset do dấu cách hoặc Enter trước đó tới muộn thì session giữ từ đang soạn.
    ToolkitUnseen,
}

/// Định danh timer do adapter cấp (P0-6 §2: adapter là nơi cấp timer thật).
/// Session không có đồng hồ — chỉ đặt/huỷ qua lệnh [`SessionCommand::TimerStart`] /
/// [`SessionCommand::TimerCancel`], nhận lại qua [`SessionEvent::Timer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimerId(pub u32);

/// Hành động người dùng trên Trợ lý ngữ pháp (P0-6 §5 hàng *assist*; SF-5 chốt bộ
/// variant đầy đủ — tên variant hiện tại là bản khung của SF-1a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssistAction {
    /// Chọn gợi ý thứ `index` trong danh sách đang hiện (0-based).
    Select {
        /// Chỉ số gợi ý trong [`SessionCommand::AssistShow`].
        index: u16,
    },
    /// E213: "Sửa tất cả" — áp mọi lỗi sửa được của câu trên bảng (ngữ nghĩa chủ động như Ctrl+Space).
    FixAll,
    /// E216: gọi lại bảng để chọn từng lỗi bằng phím (Ctrl+Shift+G) — kiểm lại câu, hiện nếu có lỗi.
    Recall,
    /// Esc — đóng trợ lý, không áp gì.
    Dismiss,
    /// Ctrl+Z — hoàn tác lần áp gần nhất (R-3: undo chỉ sống tới phím kế).
    Undo,
}

/// Một mục gợi ý Trợ lý ngữ pháp hiển thị trên dòng gợi ý (SF-5 sẽ chốt cấu trúc
/// đầy đủ; panel vẽ ở adapter — G22 dữ liệu dùng chung, vẽ native).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistItem {
    /// Chuỗi hiển thị trên dòng gợi ý (thông điệp lỗi do engine sinh).
    pub text: String,
    /// Văn bản thay thế khi người dùng áp gợi ý này (rỗng = chỉ báo, không có gợi ý).
    pub replace: String,
    /// SF-21: span lỗi (ký tự Unicode, inclusive–exclusive) trong `AssistShow::sentence` — overlay tô sáng.
    pub start: u32,
    /// Cuối span (exclusive).
    pub end: u32,
    /// SF-21: loại lỗi (có kiểu, không mất thông tin) — sửa = xoá hay thay quyết theo loại, không đoán theo chữ
    /// (Q-2). Mã C: `textvn_ffi::map_issue_kind` (một bảng duy nhất).
    pub kind: textvn_assist::IssueKind,
    /// Lỗi objective sửa máy móc được (P4-0 D7) — "Sửa tất cả" / Enter / Alt+n của overlay.
    pub auto_fixable: bool,
    /// Điểm tin cậy 0–100 (D28; P4-13 `EXPLICIT_MIN_CONFIDENCE`).
    pub confidence: u8,
}

/// Sự kiện adapter đưa vào session (P0-6 §3). Thuần dữ liệu — không tham chiếu
/// OS, không owning text ngoài `app_id`/`surrounding` (mượn `&str` từ adapter).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEvent<'a> {
    /// Phím chữ/ký tự gõ xuống. `ch > 0` chỉ với phím sinh ký tự thật (Dream RSI
    /// G19b: loại key-up/injected/modifier/điều hướng ở adapter trước khi đưa vào).
    KeyDown {
        /// Virtual-key code của nền tảng.
        vk: u32,
        /// Mã ký tự Unicode sinh ra (0 nếu không sinh ký tự).
        ch: u32,
        /// Bit cờ modifier (Shift/Ctrl/Alt… — quy ước adapter).
        mods: u32,
        /// Mốc thời gian do adapter cung cấp (ms) — session không có đồng hồ.
        now_ms: u64,
    },
    /// Phím thả (E79: vẽ chữ mờ ở key-up nếu adapter có [`Caps::key_up_events`]).
    KeyUp {
        /// Virtual-key code của nền tảng.
        vk: u32,
        /// Bit cờ modifier.
        mods: u32,
        /// Mốc thời gian do adapter cung cấp (ms).
        now_ms: u64,
    },
    /// Nhận focus cho một ô nhập — adapter khai báo ngữ cảnh ô.
    FocusIn {
        /// Định danh app (không phải nội dung gõ — G8 cho phép log mã định danh).
        app_id: &'a str,
        /// Vai trò ô theo field-detect (u32 để adapter map giá trị OS).
        field_role: u32,
        /// Ô mật khẩu/secure ⇒ passthrough, không ghost/assist/IPC chữ (S3).
        secure: bool,
        /// Terminal ⇒ chiến lược Backspace-type, không dự đoán (R2-144/145).
        terminal: bool,
        /// Mốc thời gian do adapter cung cấp (ms), 0 = không biết. E233: con trỏ về ngay sau Enter ⇒ vẫn là đầu dòng.
        now_ms: u64,
    },
    /// Mất focus — session phải tự dọn composition.
    FocusOut,
    /// Caret di chuyển (click / phím điều hướng / app tự dời) — composition phải
    /// commit nguyên văn (self-heal) nếu rời ranh giới.
    CaretMoved,
    /// Chữ trước caret do adapter đọc được (≤ 256 ký tự).
    Surrounding {
        /// Chữ trước caret.
        before: &'a str,
    },
    /// E227: đối chiếu câu engine đang nhớ với chữ thật trước con trỏ, gửi ngay trước phím khi
    /// [`Session::wants_context_check`] bảo cần. Lệch ⇒ quên câu cũ như [`SessionEvent::CaretMoved`].
    ContextCheck {
        /// Chữ trước con trỏ (vài chục ký tự cuối là đủ).
        before: &'a str,
        /// Sau con trỏ còn chữ.
        text_after: bool,
    },
    /// Reset theo P0-6 §5 (R2-171: reset trong 250 ms sau Enter giữ mốc đầu dòng;
    /// E78: reset khác xoá sạch).
    Reset {
        /// Loại reset.
        kind: ResetKind,
        /// Mốc thời gian do adapter cung cấp (ms).
        now_ms: u64,
    },
    /// Timer adapter cấp nhảy (assist idle 1 s — R2-154/155).
    Timer {
        /// Định danh timer đã đặt bằng [`SessionCommand::TimerStart`].
        id: TimerId,
        /// Mốc thời gian do adapter cung cấp (ms).
        now_ms: u64,
    },
    /// Message IPC v1 từ tray/app đến (codec `textvn-ipc`).
    Ipc(textvn_ipc::Message),
    /// Hành động trợ lý (chọn gợi ý, Esc, Ctrl+Z…).
    AssistAction {
        /// Hành động cụ thể.
        action: AssistAction,
        /// Mốc thời gian (ms) — SF-18: cửa sổ hoàn tác của bản sửa áp từ lựa chọn này.
        now_ms: u64,
    },
    /// EMOJI-2b: adapter tự chặn Tab/số khi bảng emoticon/picker đang hiện rồi báo chọn mục `idx`.
    /// Session xử lý như một sự kiện chuẩn (hủy preedit, DeleteBefore phần đã commit, Commit glyph).
    EmojiAccept {
        /// Chỉ số mục trong bảng đang hiện (0 = Tab/phím đầu).
        idx: u32,
        /// Mốc thời gian do adapter cung cấp (ms).
        now_ms: u64,
    },
    /// SF-SO pha 2d (IMK): chiến lược xuất của ô hiện tại do adapter phân giải (appdb đi kèm app):
    /// `hint` = `ime_strategy_resolve` (−1 = không rõ), `non_preedit` = `config.non_preedit`. Session
    /// tự tính chiến lược hiệu lực ([`imk_host::output_strategy`]).
    OutputStrategy {
        /// Chiến lược `ime_strategy_resolve` trả (`IME_STRATEGY_*`, −1 = không rõ).
        hint: i64,
        /// `config.non_preedit` — Preedit đổi thành BackspaceType.
        non_preedit: bool,
    },
}

/// Lệnh session trả ra để adapter ÁP bằng API OS (P0-6 §3). Adapter không được
/// suy luận thêm lệnh nào ngoài danh sách này.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionCommand {
    /// Đặt/preedit; `text: ""` = ẨN preedit. `cursor` là vị trí caret trong
    /// preedit (UTF-16 code unit — quy ước TSF/IMK).
    SetPreedit {
        /// Nội dung preedit (rỗng = ẩn).
        text: String,
        /// Vị trí caret trong preedit.
        cursor: u16,
    },
    /// Commit chữ vào buffer app (R2-165/R2-167: tối đa 1 mỗi event, đứng trước
    /// ẩn preedit).
    Commit {
        /// Chữ commit.
        text: String,
    },
    /// Xoá `chars` ký tự trước caret (tối đa 1 mỗi event — R2-165 `lc_edit_batch`).
    DeleteBefore {
        /// Số ký tự xoá.
        chars: u16,
    },
    /// Phím hiện tại đi thẳng app (không ăn). Đúng một trong
    /// `ForwardKey`/`EatKey` cho mỗi [`SessionEvent::KeyDown`].
    ForwardKey,
    /// Phím hiện tại bị session ăn. Đúng một trong `ForwardKey`/`EatKey` cho
    /// mỗi [`SessionEvent::KeyDown`].
    EatKey,
    /// Chữ mờ (ghost) — rỗng = ẩn; adapter vẽ theo [`Caps::inline_ghost`]
    /// (R2-173: chữ mờ = đúng phần Tab sẽ nối).
    Ghost {
        /// Phần chữ nối thêm (rỗng = ẩn).
        text: String,
    },
    /// E79: hoãn vẽ chữ mờ tới key-up của phím hiện tại (phím đi thẳng app).
    GhostAfterKeyUp,
    /// Hiện trợ lý với danh sách gợi ý (ô secure ⇒ cấm — S3).
    AssistShow {
        /// Danh sách mục gợi ý (thứ tự = chỉ số `AssistAction::Select`).
        items: Vec<AssistItem>,
        /// SF-21: câu đã kiểm (span của từng mục tính trong chuỗi này) — overlay vẽ câu + tô sáng. Ô secure không
        /// bao giờ có bảng (S3).
        sentence: String,
    },
    /// Ẩn trợ lý (P9: ẩn ngay khi gõ tiếp).
    AssistHide,
    /// Đặt timer `id` nhảy sau `ms` (adapter cấp timer thật — P0-6 §2).
    TimerStart {
        /// Định danh timer.
        id: TimerId,
        /// Thời lượng (ms).
        ms: u32,
    },
    /// Huỷ timer `id`.
    TimerCancel {
        /// Định danh timer.
        id: TimerId,
    },
    /// Message IPC v1 session muốn gửi đi (adapter là transport, không tự thêm
    /// nội dung — E80/E81 sandbox client).
    Ipc(textvn_ipc::Message),
    /// E122: dời caret sang trái `n` bước SAU phần chốt/ẩn preedit của cùng sự kiện (Math template —
    /// `\frac{}{}` đặt caret trong ngoặc). Linux: forward phím Left có keycode (R2-166); IMK: `moveLeft`; TSF:
    /// dời caret trong edit session.
    CaretLeft {
        /// Số bước sang trái.
        n: u16,
    },
    /// Cập nhật chỉ báo chế độ VI/EN trên UI adapter.
    ModeIndicator {
        /// `true` = đang chế độ tiếng Việt.
        vi_on: bool,
    },
    /// SF-3 (R2-171/E78): adapter reset engine sau [`SessionEvent::Reset`]. `line_start` = giữ mốc
    /// đầu dòng (`ime_reset_with_tail("\n")`, reset của toolkit ngay sau Enter); `false` = xoá sạch.
    EngineReset {
        /// Giữ mốc đầu dòng.
        line_start: bool,
    },
    /// SF-SO pha 2d (IMK): THU HỒI preedit — gỡ glyph đang soạn mà KHÔNG chốt (`setMarkedText("")`
    /// của macOS). Khác `SetPreedit{""}` (ẩn SAU khi chốt, R2-167): được đứng trước `Commit` (IMK thu
    /// hồi marked rồi mới chèn chữ thật — `ALLOWED_DIFF` `MAC_IMK_PREEDIT_LIFECYCLE`).
    RetractPreedit,
    /// EMOJI-6a (P0-11): HIỆN bảng gợi ý emoji inline (dưới caret) — phát khi trạng thái đổi.
    /// Adapter chỉ vẽ; chọn bằng ↑↓/Enter/Tab/Esc do session nuốt, click gửi `EmojiAccept`.
    EmojiInlineShow {
        /// Danh sách mục (glyph, shortcode) — tối đa [`crate::emoji::INLINE_MAX`].
        items: Vec<(&'static str, &'static str)>,
        /// Mục đang chọn (chỉ số trong `items`).
        selected: u8,
    },
    /// EMOJI-6a: ẨN bảng gợi ý emoji inline — phát MỘT lần khi chuyển từ hiện sang ẩn.
    EmojiInlineHide,
    /// EMOJI-6f: người dùng chọn dòng "Mở bảng emoji đầy đủ" ở bảng `:` — adapter mở Bảng Emoji đầy đủ của OS
    /// (Windows: lệnh IPC lên khay; Linux: `textvn-settings --emoji`; macOS: thông báo cho TextVN.app).
    /// Đi sau `DeleteBefore` (xoá `:query`); không kèm `Commit`.
    EmojiOpenBrowser,
    /// MATH-4 (G8/G22): người dùng nhấn `Ctrl+Alt+V` (hoặc phím tắt `action = "smart_paste"` trong
    /// `config.math.hotkeys[]`) — adapter kiểm tra cờ bảo mật clipboard OS, đọc text clipboard, gọi
    /// [`Session::smart_paste_convert`] / `ime_session_smart_paste` rồi chèn kết quả phù hợp app đích.
    MathSmartPaste,
}

const POOL_MAX_STRINGS: usize = 8;
const POOL_MAX_CAP: usize = 1024;

/// Chuỗi lệnh trả về cho MỘT sự kiện, chặn luật đầu ra P0-6 §3 ngay lúc dựng
/// (`debug_assert` + test thuộc tính): tối đa 1 xoá, tối đa 1 commit, commit
/// trước ẩn preedit, đúng một quyết định phím.
///
/// Luật vẫn được thắt chặt ở cấp cấu trúc để mọi SF-* sau này không thể phá
/// R2-165/R2-167 một cách vô ý khi thêm logic vào [`Session::event`].
#[derive(Debug, Clone, Default)]
pub struct Commands {
    cmds: Vec<SessionCommand>,
    string_pool: Vec<String>,
    seen_commit: bool,
    seen_delete: bool,
    seen_key_decision: bool,
    hidden_preedit: bool,
}

impl Commands {
    /// Chuỗi lệnh rỗng.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// LOOP-5d: xoá sạch chuỗi lệnh cho sự kiện kế tiếp, giữ lại dung lượng `Vec` và hoàn
    /// trả `String` đã cấp phát (tối đa [`POOL_MAX_STRINGS`], capacity ≤ [`POOL_MAX_CAP`])
    /// vào pool để tái dùng với 0 cấp phát heap.
    pub fn clear(&mut self) {
        let mut drained = std::mem::take(&mut self.cmds);
        for cmd in drained.drain(..) {
            match cmd {
                SessionCommand::SetPreedit { text, .. }
                | SessionCommand::Commit { text }
                | SessionCommand::Ghost { text } => self.recycle_string(text),
                SessionCommand::AssistShow { items, sentence } => {
                    self.recycle_string(sentence);
                    for it in items {
                        self.recycle_string(it.text);
                        self.recycle_string(it.replace);
                    }
                }
                _ => {}
            }
        }
        self.cmds = drained;
        self.seen_commit = false;
        self.seen_delete = false;
        self.seen_key_decision = false;
        self.hidden_preedit = false;
    }

    fn recycle_string(&mut self, mut s: String) {
        if s.capacity() > 0
            && s.capacity() <= POOL_MAX_CAP
            && self.string_pool.len() < POOL_MAX_STRINGS
        {
            s.clear();
            self.string_pool.push(s);
        }
    }

    fn take_string(&mut self) -> String {
        self.string_pool.pop().unwrap_or_default()
    }

    /// LOOP-5d: thêm `Commit` từ `&[char]` bằng buffer tái dùng từ pool.
    pub fn push_commit_chars(&mut self, chars: &[char]) {
        let mut text = self.take_string();
        text.extend(chars.iter().copied());
        self.push(SessionCommand::Commit { text });
    }

    /// LOOP-5d: thêm `Commit` từ `&str` bằng buffer tái dùng từ pool.
    pub fn push_commit_str(&mut self, s: &str) {
        self.push_commit_parts(s, "");
    }

    /// LOOP-5f: thêm MỘT `Commit` = `head` + `tail` bằng buffer tái dùng từ pool (IMK: marked + ranh giới).
    pub fn push_commit_parts(&mut self, head: &str, tail: &str) {
        let mut text = self.take_string();
        text.push_str(head);
        text.push_str(tail);
        self.push(SessionCommand::Commit { text });
    }

    /// LOOP-5d: thêm `SetPreedit` từ `&[char]` bằng buffer tái dùng từ pool (1 vòng đếm UTF-16).
    pub fn push_preedit_chars(&mut self, chars: &[char]) {
        let mut text = self.take_string();
        let mut utf16 = 0usize;
        for &c in chars {
            text.push(c);
            utf16 = utf16.saturating_add(c.len_utf16());
        }
        let cursor = u16::try_from(utf16).unwrap_or(u16::MAX);
        self.push(SessionCommand::SetPreedit { text, cursor });
    }

    /// LOOP-5d: ẩn preedit (`SetPreedit { text: "", cursor: 0 }` — không cấp phát).
    pub fn push_preedit_hide(&mut self) {
        self.push(SessionCommand::SetPreedit {
            text: String::new(),
            cursor: 0,
        });
    }

    /// LOOP-5d: thêm `SetPreedit` từ `&str` bằng buffer tái dùng từ pool.
    pub fn push_preedit_str(&mut self, s: &str, cursor: u16) {
        let text = if s.is_empty() {
            String::new()
        } else {
            let mut buf = self.take_string();
            buf.push_str(s);
            buf
        };
        self.push(SessionCommand::SetPreedit { text, cursor });
    }

    /// LOOP-5d: thêm `Ghost` từ `&str` (`""` không cấp phát; khác rỗng lấy từ pool).
    pub fn push_ghost_str(&mut self, s: &str) {
        let text = if s.is_empty() {
            String::new()
        } else {
            let mut buf = self.take_string();
            buf.push_str(s);
            buf
        };
        self.push(SessionCommand::Ghost { text });
    }

    /// Thêm một lệnh. Vi phạm luật P0-6 §3 ⇒ `debug_assert` chết ngay lúc viết
    /// logic (release vẫn không panic — biên FFI SF-1b lo `catch_unwind`).
    pub fn push(&mut self, cmd: SessionCommand) {
        match &cmd {
            SessionCommand::Commit { .. } => {
                debug_assert!(
                    !self.seen_commit,
                    "R2-165: moi event toi da 1 Commit (da co Commit truoc do)"
                );
                debug_assert!(
                    !self.hidden_preedit,
                    "R2-167: Commit phai dung TRUOC khi an preedit (SetPreedit{{\"\"}} da co)"
                );
                self.seen_commit = true;
            }
            SessionCommand::DeleteBefore { .. } => {
                debug_assert!(
                    !self.seen_delete,
                    "R2-165: moi event toi da 1 DeleteBefore (da co DeleteBefore truoc do)"
                );
                self.seen_delete = true;
            }
            SessionCommand::SetPreedit { text, .. } => {
                if text.is_empty() {
                    self.hidden_preedit = true;
                }
            }
            SessionCommand::ForwardKey | SessionCommand::EatKey => {
                debug_assert!(
                    !self.seen_key_decision,
                    "P0-6 §3: dung MOT trong ForwardKey/EatKey cho moi KeyDown"
                );
                self.seen_key_decision = true;
            }
            _ => {}
        }
        self.cmds.push(cmd);
    }

    /// Số lệnh trong chuỗi.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cmds.len()
    }

    /// Chuỗi rỗng?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cmds.is_empty()
    }

    /// SF-19: đổi quyết định phím đã phát (vd. Ctrl+Space theo yêu cầu: bảng gợi ý hiện ⇒ ăn phím). Giữ đúng
    /// MỘT quyết định cho mỗi KeyDown (P0-6 §3); chưa có quyết định ⇒ thêm.
    pub fn set_decision(&mut self, eat: bool) {
        let cmd = if eat {
            SessionCommand::EatKey
        } else {
            SessionCommand::ForwardKey
        };
        match self
            .cmds
            .iter_mut()
            .rev()
            .find(|c| matches!(c, SessionCommand::EatKey | SessionCommand::ForwardKey))
        {
            Some(slot) => *slot = cmd,
            None => self.push(cmd),
        }
    }

    /// SF-20: gộp bản tự sửa vào lệnh của chính phím — Commit đã có (chốt từ) được THAY bằng `text`, chèn
    /// `DeleteBefore{delete}` ngay trước nó; chưa có Commit ⇒ thêm DeleteBefore + Commit trước lệnh ẩn preedit
    /// (R2-167). Vẫn ≤ 1 xoá + 1 commit (R2-165). Đã có DeleteBefore ⇒ không làm gì, trả `false`.
    pub fn inline_fix(&mut self, delete: u16, text: String) -> bool {
        if self.seen_delete {
            return false;
        }
        let at = match self
            .cmds
            .iter()
            .position(|c| matches!(c, SessionCommand::Commit { .. }))
        {
            Some(i) => {
                self.cmds[i] = SessionCommand::Commit { text };
                i
            }
            None => {
                let i = self
                    .cmds
                    .iter()
                    .position(
                        |c| matches!(c, SessionCommand::SetPreedit { text, .. } if text.is_empty()),
                    )
                    .unwrap_or(self.cmds.len());
                self.cmds.insert(i, SessionCommand::Commit { text });
                self.seen_commit = true;
                i
            }
        };
        if delete > 0 {
            self.cmds
                .insert(at, SessionCommand::DeleteBefore { chars: delete });
            self.seen_delete = true;
        }
        true
    }

    /// Lệnh Commit cuối của chuỗi (chữ đã chốt trong sự kiện này).
    #[must_use]
    pub fn committed_text(&self) -> Option<&str> {
        self.cmds.iter().rev().find_map(|c| match c {
            SessionCommand::Commit { text } => Some(text.as_str()),
            _ => None,
        })
    }

    /// Quyết định phím đã phát: `Some(true)` = `EatKey`, `Some(false)` = `ForwardKey`.
    #[must_use]
    pub fn decision(&self) -> Option<bool> {
        self.cmds.iter().rev().find_map(|c| match c {
            SessionCommand::EatKey => Some(true),
            SessionCommand::ForwardKey => Some(false),
            _ => None,
        })
    }

    /// Xem chuỗi lệnh (adapter iterate qua đây).
    #[must_use]
    pub fn as_slice(&self) -> &[SessionCommand] {
        &self.cmds
    }

    /// Tiêu thụ chuỗi thành `Vec` (shadow mode so sánh/ghi vết dùng).
    #[must_use]
    pub fn into_vec(self) -> Vec<SessionCommand> {
        self.cmds
    }
}

impl IntoIterator for Commands {
    type Item = SessionCommand;
    type IntoIter = std::vec::IntoIter<SessionCommand>;

    fn into_iter(self) -> Self::IntoIter {
        self.cmds.into_iter()
    }
}

/// Session nghiệp vụ của MỘT ô nhập (P0-6 §0/§2). Không I/O, không thread,
/// không đồng hồ; một session sống đúng một luồng của context.
///
/// Từ SF-2: quản lý trạng thái chuyển Việt/Anh (`Ctrl+Shift` / `Ctrl+Shift+Space` /
/// standalone `Ctrl` tap) và [`EditBatch`] tuân thủ R2-165/R2-167.
#[derive(Debug, Clone)]
pub struct Session {
    caps: Caps,
    toggle: ToggleState,
    vi_on: bool,
    last_toggle_outcome: ToggleOutcome,
    reset: reset::ResetTracker,
    /// SF-SO: engine do session sở hữu (`None` = khung cũ, adapter tự gọi engine).
    host: Option<Box<pipeline::EngineHost>>,
    /// LOOP-1: việc đường chậm chờ `poll_idle` (thế hệ tăng ở mỗi đầu vào — kết quả cũ bị huỷ).
    idle: idle::IdleQueue<SlowJob>,
    /// LOOP-1: adapter đã nhận gọi [`Session::poll_idle`] lúc rảnh (mặc định `false` = chạy ngay trong `event`).
    idle_poll: bool,
    /// SF-16: ngữ cảnh ô đã áp gần nhất (đổi ⇒ áp lại; không đổi ⇒ bỏ qua).
    key_ctx: Option<KeyContext>,
    /// SF-22: mô hình chữ trước caret do session giữ (adapter surrounding bất đồng bộ); `None` = adapter tự đo.
    doc: Option<doc::DocModel>,
    /// E227: mốc phím xuống gần nhất, để biết người dùng vừa dừng tay (có thể đã bấm chuột).
    last_key_ms: Option<u64>,
    /// E238: phím gần nhất đã gửi gì đó cho ứng dụng (chốt chữ hoặc trả phím).
    sent_ms: u64,
}

/// E227: dừng tay từ chừng này trở lên thì đối chiếu lại chữ trước con trỏ. Gõ liền tay không đọc văn bản: vừa giữ
/// phím nhanh, vừa tránh đọc lúc ứng dụng chưa kịp ghi phím trước.
pub const CONTEXT_CHECK_IDLE_MS: u64 = 400;

/// SF-16 / SF-15 (cutover): ngữ cảnh ô adapter đo ở MỖI phím — MỘT nguồn cho shadow và C ABI
/// `ime_session_set_context` (G22).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyContext {
    /// Ô mật khẩu/secure (S3).
    pub secure: bool,
    /// Vai trò ô (field-detect, `IME_FIELD_*`).
    pub role: u32,
    /// Năng lực ngữ cảnh engine (`IME_CAP_*`).
    pub caps: u32,
    /// Hint engine (`ime_context_v1.hint`, −1 = không rõ).
    pub hint: i64,
    /// Định danh app (G8: không phải nội dung gõ).
    pub app_id: String,
    /// IMK: `(ime_strategy_resolve, config.non_preedit)` ⇒ chiến lược xuất; `None` = TSF/Linux.
    pub imk_strategy: Option<(i64, bool)>,
}

/// SF-16c (D20): khoá trạng thái kill-switch Trợ lý trong IPC (`ToggleViEn`/`StateUpdate`/`Snapshot.state`).
pub const ASSIST_STATE_KEY: &str = "assist";

/// LOOP-1: chi phí khai báo của một lần kiểm câu trợ lý (ngân sách perf spec trợ lý: p99 ≤ 10 ms / 256 ký tự).
pub const ASSIST_CHECK_COST_US: u32 = 10_000;

/// LOOP-1 (P0-8 §7): việc tốn kém của session chạy ở đường chậm [`Session::poll_idle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlowJob {
    /// Kiểm câu lúc dừng gõ (Timer `assist::TIMER_IDLE`) ⇒ `AssistShow`/`AssistHide`.
    AssistIdleCheck,
}

impl idle::IdleJob for SlowJob {
    fn cost_us(&self) -> u32 {
        match self {
            SlowJob::AssistIdleCheck => ASSIST_CHECK_COST_US,
        }
    }
    fn key(&self) -> u32 {
        match self {
            SlowJob::AssistIdleCheck => 1,
        }
    }
}

impl Session {
    /// Tạo session cho một ô nhập với năng lực adapter khai báo (mặc định bật tiếng Việt).
    #[must_use]
    pub fn new(caps: Caps) -> Self {
        Self {
            caps,
            toggle: ToggleState::new(),
            vi_on: true,
            last_toggle_outcome: ToggleOutcome::None,
            reset: reset::ResetTracker::new(),
            host: None,
            idle: idle::IdleQueue::new(),
            idle_poll: false,
            key_ctx: None,
            doc: None,
            last_key_ms: None,
            sent_ms: 0,
        }
    }

    /// SF-SO (P0-6 §2): session TỰ chạy engine với tuỳ chọn `opts` và chính sách OS `policy` —
    /// `KeyDown`/`KeyUp`/`Reset`/`FocusOut` phát lệnh compose đầy đủ.
    #[must_use]
    pub fn with_engine(
        caps: Caps,
        policy: compose::ComposePolicy,
        opts: textvn_core::EngineOptions,
    ) -> Self {
        let mut s = Self::new(caps);
        s.host = Some(Box::new(pipeline::EngineHost::new(policy, opts)));
        s
    }

    /// SF-SO pha 2d: session macOS (IMK) có engine, chiến lược xuất đã phân giải (adapter:
    /// `effectiveStrategy(resolve(app, role, caps, enabled, secure), non_preedit)`).
    #[must_use]
    pub fn with_engine_imk(
        caps: Caps,
        opts: textvn_core::EngineOptions,
        strategy: imk::ImkStrategy,
    ) -> Self {
        let mut s = Self::new(caps);
        s.host = Some(Box::new(pipeline::EngineHost::new_imk(opts, strategy)));
        s
    }

    /// E124: session có engine dựng từ MỘT config — tuỳ chọn engine VÀ cài đặt Trợ lý (`config.assist`) cùng lúc.
    /// Adapter PHẢI dùng hàm này (hoặc [`Self::with_config_imk`]) thay vì [`Self::with_engine`]: dựng bằng
    /// `with_engine` rồi quên `set_assist_settings` ⇒ Trợ lý (Mode 2, Ctrl+Space) không bao giờ chạy (Wayland
    /// WL-1 trước E124). Gate `session/tests/config_single_source.rs`.
    #[must_use]
    pub fn with_config(
        caps: Caps,
        policy: compose::ComposePolicy,
        config: textvn_config::Config,
    ) -> Self {
        let assist = config.assist.clone();
        let inline = config.suggest.emoji_inline;
        let mut s = Self::with_engine(caps, policy, engine_opts::options_from_config(config));
        if let Some(h) = s.host.as_deref_mut() {
            h.set_assist_settings(assist);
            h.set_inline_enabled(inline); // EMOJI-6a
        }
        s
    }

    /// E124: như [`Self::with_config`] cho session macOS (IMK).
    #[must_use]
    pub fn with_config_imk(
        caps: Caps,
        config: textvn_config::Config,
        strategy: imk::ImkStrategy,
    ) -> Self {
        let assist = config.assist.clone();
        let inline = config.suggest.emoji_inline;
        let mut s = Self::with_engine_imk(caps, engine_opts::options_from_config(config), strategy);
        if let Some(h) = s.host.as_deref_mut() {
            h.set_assist_settings(assist);
            h.set_inline_enabled(inline); // EMOJI-6a
        }
        s
    }

    /// E124: config đổi (khay/IPC/tệp) ⇒ nạp lại tuỳ chọn engine VÀ cài đặt Trợ lý — MỘT chỗ cho mọi adapter.
    /// Session khung (không engine) bỏ qua.
    pub fn configure(&mut self, config: textvn_config::Config) {
        if let Some(h) = self.host.as_deref_mut() {
            h.set_assist_settings(config.assist.clone());
            h.set_inline_enabled(config.suggest.emoji_inline);
            h.set_options(engine_opts::options_from_config(config));
        }
    }

    /// Engine do session sở hữu (nếu có).
    #[must_use]
    pub fn host(&self) -> Option<&pipeline::EngineHost> {
        self.host.as_deref()
    }

    /// Engine do session sở hữu (ghi: ngữ cảnh ô, config reload, API chưa vào session).
    pub fn host_mut(&mut self) -> Option<&mut pipeline::EngineHost> {
        self.host.as_deref_mut()
    }

    /// EMOJI-2b: glyph emoticon đang gợi ý (adapter vẽ bảng); `None` = ẩn / không có engine.
    #[must_use]
    pub fn emoticon_suggestions(&self) -> Option<&'static [&'static str]> {
        self.host().and_then(|h| h.emoticon_suggestions())
    }

    /// EMOJI-2b: số ký tự emoticon trong document; 0 = không có gợi ý / không có engine.
    #[must_use]
    pub fn emoticon_suggest_len(&self) -> u16 {
        self.host().map_or(0, |h| h.emoticon_suggest_len())
    }

    /// EMOJI-2b (CHAN-1 round 3): accept glyph thứ `idx` qua sự kiện session chuẩn —
    /// kết quả (SetPreedit rỗng / DeleteBefore / Commit) ghi vào `out` như mọi event.
    pub fn emoji_accept_suggestion(&mut self, idx: u32, out: &mut Commands) {
        self.event_into(SessionEvent::EmojiAccept { idx, now_ms: 0 }, out);
    }

    /// EMOJI-2b: query picker hiện tại (word sau `:`); `None` = picker đóng / không có engine.
    #[must_use]
    pub fn emoji_picker_query(&self) -> Option<String> {
        self.host().and_then(|h| h.emoji_picker_query())
    }

    /// EMOJI-2b (CHAN-3): số ký tự của query picker đã commit trong document
    /// (để adapter DeleteBefore trước khi commit glyph). 0 = picker đóng.
    #[must_use]
    pub fn emoji_picker_committed_len(&self) -> i32 {
        self.host().map_or(0, |h| h.emoji_picker_committed_len())
    }

    /// EMOJI-2b: gợi ý picker dạng (glyph, shortcode), tối đa `limit` mục.
    #[must_use]
    pub fn emoji_picker_suggestions(&self, limit: usize) -> Vec<(&'static str, &'static str)> {
        self.host()
            .map_or_else(Vec::new, |h| h.emoji_picker_suggestions(limit))
    }

    /// Đặt chế độ tiếng Việt (IPC, `:enabled`, khay) — đồng bộ engine.
    pub fn set_vi_on(&mut self, on: bool) {
        self.vi_on = on;
        if let Some(h) = self.host.as_deref_mut() {
            h.set_enabled(on);
        }
    }

    /// Đổi chế độ tiếng Việt từ sự kiện (phím chuyển, IPC). E100: đổi thật ⇒ chốt từ đang gõ nguyên
    /// văn rồi reset engine TRƯỚC khi đổi — đúng cả 3 adapter cũ (TSF `toggle_vietnamese`:
    /// `end_composition` + `reset_engine`; IBus/Fcitx5 `set_vietnamese`: `finish_word`). Không có
    /// thì composition mở ở chế độ cũ treo sang chế độ mới.
    fn change_vi(&mut self, on: bool, out: &mut Commands) {
        if on == self.vi_on {
            return;
        }
        if let Some(h) = self.host.as_deref_mut() {
            h.end(out);
            h.engine_mut().reset();
        }
        self.set_vi_on(on);
    }

    /// Năng lực adapter đang khai báo cho session này.
    #[must_use]
    pub fn caps(&self) -> Caps {
        self.caps
    }

    /// Chế độ tiếng Việt hiện tại của session.
    #[must_use]
    pub fn vi_on(&self) -> bool {
        self.vi_on
    }

    /// Kết quả toggle/Ctrl-tap của sự kiện gần nhất.
    #[must_use]
    pub fn last_toggle_outcome(&self) -> ToggleOutcome {
        self.last_toggle_outcome
    }

    /// Xem trạng thái toggle (phục vụ shadow-check không sửa state).
    #[must_use]
    pub fn toggle_state(&self) -> &ToggleState {
        &self.toggle
    }

    /// E263 (#534): quan sát phím KHÔNG phải modifier từ `KeyTraceSink` (nhất là ở ô không có
    /// ngữ cảnh soạn thảo TSF như `<textarea readonly>` hoặc thanh địa chỉ trình duyệt).
    /// Chỉ huỷ trạng thái chờ của `ToggleState` (`Ctrl+Shift` / `Ctrl` tap) và tuyệt đối KHÔNG
    /// đụng tới engine, bộ soạn hay `last_key_ms` — để khi có ngữ cảnh TSF thì `OnKeyDown` kế
    /// tiếp vẫn xử lý phím đúng một lần, còn khi không có ngữ cảnh thì nhả `Ctrl+Shift` sau
    /// `Ctrl+Shift+T`/`F9` không vô tình bật/tắt Việt-Anh.
    pub fn observe_non_modifier_key_down(&mut self, vk: u32) {
        if !toggle::is_modifier_vk(vk) {
            self.toggle.reset();
            self.last_toggle_outcome = ToggleOutcome::None;
        }
    }

    /// SF-15c: năng lực client đo lúc chạy (IBus/Fcitx5 đổi theo app/ô): surrounding text + xoá chữ trước
    /// caret. Không xoá được ⇒ composer không phát `DeleteBefore` (chốt nguyên văn + phím tới app như mã cũ).
    pub fn set_client_caps(&mut self, surrounding_text: bool, delete_surrounding: bool) {
        self.caps.surrounding_text = surrounding_text;
        self.caps.delete_surrounding = delete_surrounding;
        if let Some(h) = self.host.as_deref_mut() {
            h.set_can_delete(delete_surrounding);
        }
    }

    /// SF-16: áp ngữ cảnh ô của phím sắp tới cho engine do session sở hữu (`set_field` + chiến lược IMK).
    /// Ngữ cảnh không đổi ⇒ không làm gì. Trả `true` nếu đã áp. `FocusIn` giữ nguyên hành vi (lc_drive, Wayland).
    pub fn set_key_context(&mut self, ctx: KeyContext) -> bool {
        if self.key_ctx.as_ref() == Some(&ctx) {
            return false;
        }
        if let Some(h) = self.host.as_deref_mut() {
            h.set_field(ctx.secure, ctx.role, ctx.caps, ctx.hint, &ctx.app_id);
            if let Some((strategy_hint, non_preedit)) = ctx.imk_strategy {
                h.set_imk_strategy(imk_host::output_strategy(strategy_hint, non_preedit));
            }
        }
        self.key_ctx = Some(ctx);
        true
    }

    /// Như [`Self::set_key_context`] nhưng nhận `&str` cho `app_id` để đường nóng mỗi phím
    /// (Windows TSF) không cấp phát `String` khi ngữ cảnh chưa đổi (PERF-3).
    pub fn set_key_context_ref(
        &mut self,
        secure: bool,
        role: u32,
        caps: u32,
        hint: i64,
        app_id: &str,
        imk_strategy: Option<(i64, bool)>,
    ) -> bool {
        if let Some(cur) = self.key_ctx.as_ref() {
            if cur.secure == secure
                && cur.role == role
                && cur.caps == caps
                && cur.hint == hint
                && cur.app_id == app_id
                && cur.imk_strategy == imk_strategy
            {
                return false;
            }
        }
        self.set_key_context(KeyContext {
            secure,
            role,
            caps,
            hint,
            app_id: app_id.to_owned(),
            imk_strategy,
        })
    }

    /// E233: mốc Enter gần nhất, cho adapter dựng session mới ở mỗi lần nhận con trỏ (Wayland).
    #[must_use]
    pub fn enter_mark(&self) -> reset::ResetTracker {
        self.reset
    }

    /// Nhận lại mốc của [`Self::enter_mark`], gọi trước `FocusIn`.
    pub fn restore_enter_mark(&mut self, mark: reset::ResetTracker) {
        self.reset = mark;
    }

    /// E227: trước phím này có nên gửi [`SessionEvent::ContextCheck`] không: đã dừng tay, không đang soạn, engine còn
    /// nhớ câu, ô không phải mật khẩu (terminal: adapter tự bỏ qua), phím không phải phím bổ trợ. Adapter chỉ đọc văn bản khi `true`.
    #[must_use]
    pub fn wants_context_check(&self, vk: u32, now_ms: u64) -> bool {
        let Some(h) = self.host.as_deref() else {
            return false;
        };
        !toggle::is_modifier_vk(vk)
            && self
                .last_key_ms
                .is_some_and(|t| now_ms.saturating_sub(t) >= CONTEXT_CHECK_IDLE_MS)
            && !self.key_ctx.as_ref().is_some_and(|c| c.secure)
            && !h.is_composing()
            && h.engine().has_context()
    }

    /// LOOP-1: adapter gọi [`Session::poll_idle`] lúc rảnh ⇒ việc tốn kém (kiểm câu lúc dừng gõ) rời
    /// đường phím. Mặc định `false`: `Timer` chạy việc ngay trong [`Session::event`] như trước.
    pub fn set_idle_poll(&mut self, on: bool) {
        self.idle_poll = on;
        if !on {
            self.idle.clear();
        }
    }

    /// Session đang coi bảng emoji `:` là mở (↑ ↓ Enter Tab Esc thuộc về bảng).
    #[must_use]
    pub fn inline_emoji_open(&self) -> bool {
        self.host.as_deref().is_some_and(|h| h.inline_open())
    }

    /// MATH-2 (G22): tra cứu hành động phím tắt Math từ `config.math.hotkeys[]` (dùng chung cho
    /// adapter cần xử lý trước khi mở edit session, vd. Windows TSF `handle_key`).
    #[must_use]
    pub fn math_hotkey_action(&self, vk: u32, mods: u32) -> Option<&str> {
        self.host
            .as_deref()
            .and_then(|h| h.math_hotkey_action(vk, mods))
    }

    /// MATH-3: Quick Math Symbol Palette (`Ctrl+Alt+Space`) đang mở trong session.
    #[must_use]
    pub fn math_palette_open(&self) -> bool {
        self.host.as_deref().is_some_and(|h| h.math_palette_open())
    }

    /// MATH-4 (G22): chuyển đổi công thức từ chuỗi clipboard theo ngữ cảnh app/mode của session
    /// và ghi nhận Dream RSI (G19). Trả `None` khi tính năng tắt, ô secure, hoặc clipboard không
    /// phải công thức hợp lệ / bị từ chối cứng (URL, đường dẫn, mật khẩu…).
    pub fn smart_paste_convert(
        &mut self,
        clipboard_utf8: &str,
    ) -> Option<textvn_math::clipboard::SmartPastePayload> {
        self.host
            .as_deref_mut()
            .and_then(|h| h.smart_paste_convert(clipboard_utf8))
    }

    /// E229: adapter báo bảng emoji `:` không còn trên màn hình ⇒ phím kế đi như khi không có bảng. Gõ tiếp chữ sau
    /// `:` thì bảng hiện lại.
    pub fn inline_emoji_lost(&mut self) {
        if let Some(h) = self.host.as_deref_mut() {
            h.inline_lost();
        }
    }

    /// E173: bật/tắt popup emoji inline theo năng lực adapter (`false` trên wlroots).
    pub fn set_inline_emoji_supported(&mut self, supported: bool) {
        if let Some(h) = self.host.as_deref_mut() {
            h.set_inline_emoji_supported(supported);
        }
    }

    /// LOOP-1: còn việc đường chậm chờ chạy (adapter nên hẹn lượt [`Session::poll_idle`]).
    #[must_use]
    pub fn idle_pending(&self) -> bool {
        self.idle.pending() > 0
    }

    /// LOOP-1: bộ đếm hàng đợi đường chậm (G8: chỉ số đếm).
    #[must_use]
    pub fn idle_stats(&self) -> idle::IdleStats {
        self.idle.stats()
    }

    /// LOOP-1 (P0-8 §7) — đường chậm hợp tác: chạy việc đang chờ trong `budget_us` (chi phí khai báo), trả lệnh
    /// để adapter áp như lệnh của một sự kiện. Việc của văn bản cũ đã bị huỷ ở đầu vào mới (thế hệ).
    pub fn poll_idle(&mut self, budget_us: u32, now_ms: u64) -> Commands {
        let mut out = Commands::new();
        self.poll_idle_into(budget_us, now_ms, &mut out);
        out
    }

    /// LOOP-5d: chạy việc đường chậm vào `out` tái dùng ([`Self::poll_idle`] uỷ quyền — G22).
    pub fn poll_idle_into(&mut self, budget_us: u32, now_ms: u64, out: &mut Commands) {
        out.clear();
        let mut due = Vec::new();
        self.idle.poll(budget_us, |job, _| due.push(job));
        for job in due {
            match job {
                SlowJob::AssistIdleCheck => {
                    if let Some(h) = self.host.as_deref_mut() {
                        h.on_timer(assist::TIMER_IDLE, now_ms, out);
                    }
                }
            }
        }
    }

    /// Đưa một sự kiện vào session, nhận chuỗi lệnh để adapter áp.
    ///
    /// Tất định: cùng event stream ⇒ cùng chuỗi lệnh (G22: uỷ quyền [`Self::event_into`]).
    pub fn event(&mut self, event: SessionEvent<'_>) -> Commands {
        let mut out = Commands::new();
        self.event_into(event, &mut out);
        out
    }

    /// LOOP-5d: đưa một sự kiện vào session, ghi chuỗi lệnh vào `out` tái dùng (xoá `out` và hoàn
    /// trả buffer chuỗi cũ vào pool trước khi chạy — 0 cấp phát ở trạng thái ổn định).
    pub fn event_into(&mut self, event: SessionEvent<'_>, out: &mut Commands) {
        out.clear();
        // SF-22: mô hình chữ trước caret — dùng làm D12 trước phím/timer/thao tác Trợ lý; cập nhật sau sự kiện.
        let forwarded = match event {
            SessionEvent::KeyDown { vk, ch, mods, .. } => Some((vk, ch, mods)),
            _ => None,
        };
        let doc_base = match &event {
            SessionEvent::Surrounding { before } => Some(*before),
            _ => None,
        };
        let focus_in = matches!(event, SessionEvent::FocusIn { .. });
        let caret_moved = matches!(event, SessionEvent::CaretMoved);
        if let (Some(d), Some(h)) = (self.doc.as_ref(), self.host.as_deref_mut()) {
            if matches!(
                event,
                SessionEvent::KeyDown { .. }
                    | SessionEvent::Timer { .. }
                    | SessionEvent::AssistAction { .. }
                    | SessionEvent::EmojiAccept { .. }
            ) {
                if let Some(t) = d.known() {
                    h.set_surrounding(t);
                }
            }
        }
        // LOOP-1: đầu vào mới ⇒ thế hệ +1, huỷ việc đường chậm phụ thuộc văn bản cũ (O(1) khi rỗng).
        if matches!(
            event,
            SessionEvent::KeyDown { .. }
                | SessionEvent::FocusIn { .. }
                | SessionEvent::FocusOut
                | SessionEvent::CaretMoved
                | SessionEvent::Surrounding { .. }
                | SessionEvent::ContextCheck { .. }
                | SessionEvent::Reset { .. }
                | SessionEvent::AssistAction { .. }
                | SessionEvent::EmojiAccept { .. }
        ) {
            self.idle.bump();
        }
        match event {
            SessionEvent::KeyDown {
                vk,
                ch,
                mods,
                now_ms,
            } => {
                self.reset
                    .on_key_down(vk == textvn_core::keymap::vk::RETURN, now_ms);
                if !toggle::is_modifier_vk(vk) {
                    self.last_key_ms = Some(now_ms);
                }
                let outcome = self.toggle.on_key_down(vk, mods, now_ms);
                self.last_toggle_outcome = outcome;
                if toggle::is_toggle_chord(vk, mods) {
                    if outcome == ToggleOutcome::ToggleViEn {
                        self.change_vi(!self.vi_on, out);
                        out.push(SessionCommand::ModeIndicator { vi_on: self.vi_on });
                    }
                    out.push(SessionCommand::EatKey);
                } else if let Some(h) = self.host.as_deref_mut() {
                    h.set_now_ms(now_ms);
                    h.key_down(vk, ch, mods, out);
                } else {
                    out.push(SessionCommand::ForwardKey);
                }
            }
            SessionEvent::KeyUp { vk, mods, now_ms } => {
                let outcome = self.toggle.on_key_up(vk, now_ms);
                self.last_toggle_outcome = outcome;
                // E103 (R2-143): engine tự khôi phục/chốt từ ở MỌI lần nhả Ctrl đã "armed" (không đo
                // thời gian). Chỉ nhấn-thả riêng Ctrl ≤ 400 ms mới là Ctrl tap — như TSF
                // (`held_too_long`), IBus/Fcitx5 (`LC_CTRL_TAP_MAX_US`), macOS (`ModifierTap`): giữ
                // Ctrl lâu (Ctrl+click, Ctrl+lăn chuột) KHÔNG đưa key-up của Ctrl cho engine. Engine tự
                // bỏ "armed" ở phím kế tiếp.
                let ctrl_not_tap = toggle::is_ctrl_vk(vk) && outcome != ToggleOutcome::CtrlTap;
                if let Some(h) = self.host.as_deref_mut() {
                    if !ctrl_not_tap {
                        h.key_up(vk, 0, mods, out);
                    }
                }
                if outcome == ToggleOutcome::ToggleViEn {
                    self.change_vi(!self.vi_on, out);
                    out.push(SessionCommand::ModeIndicator { vi_on: self.vi_on });
                }
            }
            SessionEvent::FocusOut | SessionEvent::CaretMoved => {
                let is_caret = matches!(event, SessionEvent::CaretMoved);
                self.toggle.reset();
                self.last_toggle_outcome = ToggleOutcome::None;
                if is_caret {
                    self.reset.on_context_change();
                } else {
                    self.reset.on_focus_out();
                }
                if let Some(h) = self.host.as_deref_mut() {
                    h.reset(false, out);
                    if is_caret {
                        out.push(SessionCommand::EngineReset { line_start: false });
                    }
                }
            }
            // E233: ô chat gửi tin xong bỏ rồi trả con trỏ ngay ⇒ dòng mới của cùng cuộc gõ, không phải ô lạ.
            SessionEvent::FocusIn {
                secure,
                terminal,
                now_ms,
                ..
            } => {
                if self.reset.on_focus_in(now_ms) && !secure && !terminal {
                    if let Some(h) = self.host.as_deref_mut() {
                        h.reset(true, out);
                    }
                    out.push(SessionCommand::EngineReset { line_start: true });
                }
            }
            // E238: ứng dụng báo reset vì dấu cách hoặc Enter ta gửi TRƯỚC từ này, chỉ là báo muộn. Bỏ từ lúc này là mất
            // chữ người dùng vừa gõ.
            SessionEvent::Reset {
                kind: ResetKind::ToolkitUnseen,
                now_ms,
            } if self.reset_is_late(now_ms) => {}
            SessionEvent::Reset { kind, now_ms } => {
                self.toggle.reset();
                self.last_toggle_outcome = ToggleOutcome::None;
                let line_start = self.reset.on_reset(kind, now_ms);
                if let Some(h) = self.host.as_deref_mut() {
                    h.reset(line_start, out);
                }
                out.push(SessionCommand::EngineReset { line_start });
            }
            SessionEvent::Timer { id, now_ms } => {
                if self.idle_poll && id == assist::TIMER_IDLE {
                    // LOOP-1: kiểm câu là việc tốn kém ⇒ đường chậm, chạy ở `poll_idle` lúc adapter rảnh.
                    self.idle
                        .schedule(SlowJob::AssistIdleCheck, idle::Lifetime::UntilInput);
                } else if let Some(h) = self.host.as_deref_mut() {
                    h.on_timer(id, now_ms, out);
                }
            }
            SessionEvent::Surrounding { before } => {
                if let Some(h) = self.host.as_deref_mut() {
                    h.set_surrounding(before);
                }
            }
            SessionEvent::ContextCheck { before, text_after } => {
                if let Some(h) = self.host.as_deref_mut() {
                    if !h.is_composing() && !h.engine().context_matches(before, text_after) {
                        h.reset(false, out);
                        out.push(SessionCommand::EngineReset { line_start: false });
                    }
                }
            }
            SessionEvent::OutputStrategy { hint, non_preedit } => {
                if let Some(h) = self.host.as_deref_mut() {
                    h.set_hint(hint);
                    h.set_imk_strategy(imk_host::output_strategy(hint, non_preedit));
                }
            }
            SessionEvent::Ipc(textvn_ipc::Message::ToggleViEn { app_id, enabled })
            | SessionEvent::Ipc(textvn_ipc::Message::StateUpdate {
                app_id, enabled, ..
            }) if app_id == "*" => {
                self.change_vi(enabled, out);
            }
            // SF-16c (D20): kill-switch Trợ lý từ khay/menu — CÙNG khoá `"assist"` với Windows TSF
            // (`states["assist"]`), macOS (`IpcMessage.assistAppID`) và Linux (state.json `assist_enabled`).
            SessionEvent::Ipc(textvn_ipc::Message::ToggleViEn { app_id, enabled })
            | SessionEvent::Ipc(textvn_ipc::Message::StateUpdate {
                app_id, enabled, ..
            }) if app_id == ASSIST_STATE_KEY => {
                self.set_assist_enabled(enabled, out);
            }
            SessionEvent::AssistAction { action, now_ms } => {
                // E216: adapter nuốt phím của hợp âm (Ctrl+Shift+G) ⇒ lần nhả Ctrl+Shift sau đó không phải phím chuyển.
                self.toggle.reset();
                if let Some(h) = self.host.as_deref_mut() {
                    h.assist_action(action, now_ms, out);
                }
            }
            SessionEvent::EmojiAccept { idx, now_ms } => {
                if let Some(h) = self.host.as_deref_mut() {
                    h.emoji_accept_event(idx, now_ms, out);
                }
            }
            SessionEvent::Ipc(textvn_ipc::Message::Snapshot { state, .. }) => {
                if let Some(&on) = state.get(ASSIST_STATE_KEY) {
                    self.set_assist_enabled(on, out);
                }
            }
            _ => {}
        }
        // EMOJI-6a: cập nhật bảng gợi ý inline sau MỌI sự kiện (kể cả phím bị nuốt ở trên).
        if let Some(h) = self.host.as_deref_mut() {
            h.refresh_inline(out);
        }
        if let Some(d) = self.doc.as_mut() {
            if focus_in || caret_moved {
                d.forget();
            }
            if let Some(b) = doc_base {
                d.set_base(b);
            }
            d.apply(out.as_slice());
            if let Some((vk_, ch, mods)) = forwarded {
                let committed = || {
                    out.as_slice()
                        .iter()
                        .any(|c| matches!(c, SessionCommand::Commit { .. }))
                };
                if !toggle::is_modifier_vk(vk_) && (out.decision() == Some(false) || committed()) {
                    self.sent_ms = self.last_key_ms.unwrap_or(0);
                }
                if out.decision() == Some(false) {
                    d.on_forwarded_key(vk_, ch, mods);
                }
            }
        }
    }

    /// E238: đang soạn một từ mà ứng dụng còn chưa xử lý xong phần gửi ngay trước từ đó.
    fn reset_is_late(&self, now_ms: u64) -> bool {
        self.caps.surrounding_text
            && now_ms.saturating_sub(self.sent_ms) < reset::LATE_RESET_MS
            && self.host.as_deref().is_some_and(|h| h.is_composing())
            && self.doc.as_ref().is_some_and(doc::DocModel::client_behind)
    }

    /// SF-22: bật/tắt mô hình chữ trước caret do session giữ (IBus/Fcitx5/Wayland — surrounding bất đồng bộ). Bật ⇒
    /// `Surrounding` là nền do client báo; session tự cộng/trừ phần mình chốt/xoá và phím đã forward.
    pub fn set_doc_model(&mut self, on: bool) {
        self.doc = on.then(doc::DocModel::default);
    }

    /// SF-22: chữ trước caret session đang biết (chẩn đoán/test; `None` = không biết hoặc mô hình tắt).
    #[must_use]
    pub fn doc_known(&self) -> Option<&str> {
        self.doc.as_ref().and_then(doc::DocModel::known)
    }

    /// SF-16c (D20): bật/tắt Trợ lý cho session có engine. Tắt ⇒ ẩn bảng đang hiện + huỷ timer kiểm câu /
    /// tự sửa đang hẹn (không sửa gì sau khi người dùng đã tắt).
    fn set_assist_enabled(&mut self, on: bool, out: &mut Commands) {
        let Some(h) = self.host.as_deref_mut() else {
            return;
        };
        h.set_assist_enabled(on);
        if !on {
            h.hide_assist(out);
            out.push(SessionCommand::TimerCancel {
                id: assist::TIMER_IDLE,
            });
            out.push(SessionCommand::TimerCancel {
                id: assist::TIMER_AUTOFIX,
            });
        }
    }
}

#[cfg(test)]
mod e263_tests {
    use super::*;
    use crate::toggle::{MOD_CTRL, MOD_SHIFT, VK_CONTROL, VK_SHIFT};

    #[test]
    fn e263_observe_non_modifier_key_down_disarms_toggle_without_touching_engine_pnb() {
        let mut s = Session::new(Caps::default());
        let mut cmds = Commands::new();

        // P1: Ctrl+Shift + non-modifier (T = 0x54) via trace -> releasing Shift/Ctrl does NOT toggle.
        s.event_into(
            SessionEvent::KeyDown {
                vk: VK_CONTROL,
                ch: 0,
                mods: MOD_CTRL,
                now_ms: 100,
            },
            &mut cmds,
        );
        s.event_into(
            SessionEvent::KeyDown {
                vk: VK_SHIFT,
                ch: 0,
                mods: MOD_CTRL | MOD_SHIFT,
                now_ms: 110,
            },
            &mut cmds,
        );
        s.observe_non_modifier_key_down(0x54);
        s.event_into(
            SessionEvent::KeyUp {
                vk: VK_SHIFT,
                mods: MOD_CTRL,
                now_ms: 140,
            },
            &mut cmds,
        );
        assert_eq!(s.last_toggle_outcome(), ToggleOutcome::None);
        assert!(s.vi_on());
        s.event_into(
            SessionEvent::KeyUp {
                vk: VK_CONTROL,
                mods: 0,
                now_ms: 150,
            },
            &mut cmds,
        );
        assert_eq!(s.last_toggle_outcome(), ToggleOutcome::None);
        assert!(s.vi_on());

        // P2: Ctrl + C (0x43) via trace -> releasing Ctrl does NOT trigger CtrlTap.
        s.event_into(
            SessionEvent::KeyDown {
                vk: VK_CONTROL,
                ch: 0,
                mods: MOD_CTRL,
                now_ms: 600,
            },
            &mut cmds,
        );
        s.observe_non_modifier_key_down(0x43);
        s.event_into(
            SessionEvent::KeyUp {
                vk: VK_CONTROL,
                mods: 0,
                now_ms: 650,
            },
            &mut cmds,
        );
        assert_eq!(s.last_toggle_outcome(), ToggleOutcome::None);

        // N: modifier VKs passed to observe_non_modifier_key_down must NOT disarm armed Ctrl+Shift.
        s.event_into(
            SessionEvent::KeyDown {
                vk: VK_CONTROL,
                ch: 0,
                mods: MOD_CTRL,
                now_ms: 1200,
            },
            &mut cmds,
        );
        s.event_into(
            SessionEvent::KeyDown {
                vk: VK_SHIFT,
                ch: 0,
                mods: MOD_CTRL | MOD_SHIFT,
                now_ms: 1210,
            },
            &mut cmds,
        );
        s.observe_non_modifier_key_down(VK_CONTROL);
        s.observe_non_modifier_key_down(VK_SHIFT);
        s.event_into(
            SessionEvent::KeyUp {
                vk: VK_SHIFT,
                mods: MOD_CTRL,
                now_ms: 1240,
            },
            &mut cmds,
        );
        assert_eq!(s.last_toggle_outcome(), ToggleOutcome::ToggleViEn);
        assert!(!s.vi_on());

        // B: bare Ctrl tap (<= 400 ms) still triggers CtrlTap.
        s.event_into(
            SessionEvent::KeyDown {
                vk: VK_CONTROL,
                ch: 0,
                mods: MOD_CTRL,
                now_ms: 2000,
            },
            &mut cmds,
        );
        s.event_into(
            SessionEvent::KeyUp {
                vk: VK_CONTROL,
                mods: 0,
                now_ms: 2100,
            },
            &mut cmds,
        );
        assert_eq!(s.last_toggle_outcome(), ToggleOutcome::CtrlTap);
    }
}
