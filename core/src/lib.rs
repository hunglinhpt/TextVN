#![allow(clippy::tabs_in_doc_comments)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn-core` — engine gõ tiếng Việt, thuần logic (P0-1 §2).
//!
//! Bất biến (Handbook S1–S4, P0-2 §0):
//! - **Không** network / file I/O / spawn thread / log nội dung text.
//! - `key()` luôn trả `Outcome` — tầng FFI lo catch_unwind → fail-open.
//! - Không global mutable state: mọi trạng thái nằm trong `Engine`.

pub mod buffer;
pub mod keymap;
pub mod keymap_mac_generated;
pub mod method;
pub mod post;
#[doc(hidden)]
pub mod sim;
pub mod transform;
pub mod validate;

use std::borrow::Cow;
use std::sync::Arc;

use textvn_math::{MathAction as MathActionKind, MathConfig, MathEngine, MathOutputMode};

pub use keymap::KeyEvent;
pub use method::Method;
pub use post::emoji::Emoji;
pub use post::r#macro::{MacroDef, MacroTrigger, MacroWhen};
pub use post::rejection::RejectionStats;
pub use strategy::{ActionKind, Strategy};
pub use transform::{
    detect, repair_mojibake, transcode, Charset, DiacriticStyle, OutputCharset, TextCase,
};

/// `ime_result_v1.action` — khớp hằng số P0-2 §1.
pub const ACTION_PASS: u32 = 0;
pub const ACTION_REPLACE: u32 = 1;
pub const ACTION_COMMIT: u32 = 2;
pub const ACTION_RESTORE: u32 = 3;

/// `ime_result_v1.flags`.
pub const FLAG_CONSUMED: u32 = 0x1;
pub const FLAG_WORD_END: u32 = 0x2;
pub const FLAG_ERROR: u32 = 0x4;
pub const FLAG_SUGGEST: u32 = 0x8;

/// Kết quả xử lý 1 phím — adapter dịch sang `ime_result_v1` (P0-2 §2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Pass,
    /// Xóa `delete_count` ký tự trước con trỏ rồi chèn `insert`.
    Replace {
        delete_count: u16,
        insert: Vec<char>,
    },
    /// Chèn `insert` (không xóa), đóng preedit — Enter trong chat (bug B2).
    Commit {
        insert: Vec<char>,
    },
    /// Gỡ biến đổi: xóa `delete_count`, chèn lại chuỗi gốc (bug B5 / ESC).
    Restore {
        delete_count: u16,
        insert: Vec<char>,
    },
}

impl Action {
    /// Bộ đệm `insert` (rỗng với `Pass`) — LOOP-5 [`Engine::recycle`].
    fn into_insert(self) -> Vec<char> {
        match self {
            Action::Pass => Vec::new(),
            Action::Replace { insert, .. }
            | Action::Commit { insert }
            | Action::Restore { insert, .. } => insert,
        }
    }

    pub fn kind(&self) -> ActionKind {
        match self {
            Action::Pass => ActionKind::Pass,
            Action::Replace { .. } => ActionKind::Replace,
            Action::Commit { .. } => ActionKind::Commit,
            Action::Restore { .. } => ActionKind::Restore,
        }
    }
}

/// Outcome 1 phím: action + preedit đầy đủ + flags (P0-2 §4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub action: Action,
    /// Chuỗi hoàn chỉnh adapter phải hiển thị (không phải delta).
    pub preedit: Vec<char>,
    pub flags: u32,
    /// Math (P11): số bước mũi tên trái adapter cần bơm sau khi áp hành động
    /// (TSF SetSelection hoặc synthetic VK_LEFT). 0 = không đụng con trỏ.
    pub cursor_left: u16,
}

impl Outcome {
    fn pass() -> Outcome {
        Outcome {
            action: Action::Pass,
            preedit: Vec::new(),
            flags: 0,
            cursor_left: 0,
        }
    }
}

type PeekCandidateFull = (
    Option<String>,
    GhostSource,
    Option<(String, String)>,
    u16,
    Option<post::predict::GhostConfidenceInput>,
);

// ============================================================
// P11 — Math Engine hook (logic thuần nằm ở textvn-math; core chỉ
// nối pipeline: treo tiếng Việt trong math span, commit tail, Dream RSI).
// ============================================================
impl Engine {
    /// Phím boundary cho math: mở rộng `lias` / `	emplate` / `=expr=`.
    fn is_math_boundary(c: char) -> bool {
        textvn_math::is_math_boundary(c)
    }

    /// Xử lý phím qua math khi `math.enabled`. `None` = math không quan tâm,
    /// pipeline tiếng Việt chạy như cũ.
    ///
    /// G19: `keys_typed` chỉ đếm đúng 1 lần cho mỗi phím gõ chữ thật (`printable().is_some()`) —
    /// ở đây chỉ đếm khi math **thực sự nhận** phím in được (trả `Some`); `Esc` huỷ chord không
    /// phải phím gõ chữ nên không cộng `keys_typed`.
    fn math_key(&mut self, k: &KeyEvent) -> Option<Outcome> {
        let out = self.math_key_inner(k);
        if out.is_some() && k.printable().is_some() {
            self.dream_rsi.keys_typed = self.dream_rsi.keys_typed.saturating_add(1);
        }
        out
    }

    fn math_key_inner(&mut self, k: &KeyEvent) -> Option<Outcome> {
        // E57a + E62 (C6): đồng bộ word/chord math với Backspace, Escape và phím điều hướng.
        if k.key_down {
            match k.vk {
                keymap::vk::BACK => {
                    self.math.process_backspace();
                    return None;
                }
                keymap::vk::ESCAPE => {
                    if self.math.chord_fsm.state() != textvn_math::ChordState::Idle {
                        self.math.chord_fsm.reset();
                        return Some(Outcome {
                            action: Action::Pass,
                            preedit: Vec::new(),
                            flags: FLAG_CONSUMED,
                            cursor_left: 0,
                        });
                    }
                    self.math.caret_moved();
                    return None;
                }
                keymap::vk::LEFT
                | keymap::vk::RIGHT
                | keymap::vk::UP
                | keymap::vk::DOWN
                | keymap::vk::DELETE
                | keymap::vk::HOME
                | keymap::vk::END => {
                    self.math.caret_moved();
                    return None;
                }
                _ => {}
            }
        }
        let c = k.printable()?;
        // Ô mật khẩu: math tắt hẳn (G8 — không đụng dữ liệu nhạy cảm).
        if self.secure() {
            return None;
        }
        let guard = textvn_math::AppGuard {
            is_mathtype: self.math_profile.is_mathtype,
            is_word_equation: self.math_profile.is_word_equation,
            altgr_blocked: false,
        };
        // AltGr = Ctrl+Alt[+Shift] + ký tự (3 OS); Shift cần cho `+`, `<`, `>`.
        let non_caps_mods = k.mods & !keymap::MOD_CAPS;
        let is_altgr = non_caps_mods == (keymap::MOD_CTRL | keymap::MOD_ALT)
            || non_caps_mods == (keymap::MOD_CTRL | keymap::MOD_ALT | keymap::MOD_SHIFT);
        let plain = non_caps_mods
            & (keymap::MOD_CTRL | keymap::MOD_ALT | keymap::MOD_SUPER | keymap::MOD_META)
            == 0;
        if is_altgr {
            if self.opts.math.altgr_enabled && !guard.blocks_chords() {
                if let Some(action) = textvn_math::chords::altgr_chord(c.to_ascii_lowercase()) {
                    return self.math_outcome(action, None);
                }
            }
            return None;
        }
        if !plain {
            return None;
        }

        // E62 (C8): luôn đồng bộ mode kết xuất hiện hành của ChordFsm (kể cả AutoByApp).
        let eff_mode = self.math_effective_mode();
        if self.math.chord_fsm.mode() != eff_mode {
            self.math.chord_fsm.set_mode_keep_state(eff_mode);
        }

        // E62 (Blocker #4): đang trong `\text{...}` — feed delimiter trước để dấu `}` thoát
        // ra lại `InlineMath`/`BlockMath`, còn bên trong để tiếng Việt chạy bình thường.
        if self.math.context_fsm.in_text_span() {
            self.math.context_fsm.feed_text_char(c);
            self.math.reset_word();
            return None;
        }

        let was_in_math = self.math.context_fsm.in_math();

        // E62 (Blocker #1 & #2): khi `math.enabled = true`, chord leader, `=expr=` và `\alias`
        // luôn hoạt động ngay ở MỌI editor (không cần bật thêm `sticky_math_mode`), và phím chord
        // KHÔNG được truyền làm `boundary` vào `math_outcome` (`\`a` → `α`, không ra `αa`).
        if let Some(action) = self.math.process_char(c, self.math_now_ms, &guard) {
            return self.math_outcome(action, None);
        }
        // Boundary → `\alias` / `\template` (`Some(c)` để xử lý space / dấu câu / Enter).
        if Self::is_math_boundary(c) {
            if let Some(action) = self.math.process_boundary(c, eff_mode, &guard) {
                return self.math_outcome(action, Some(c));
            }
        }

        // Cập nhật context FSM cho mọi ký tự không bị nuốt làm chord (`$...$`, `$$...$$`,
        // `\(...\)`, `\[...\]`, `\begin{...}`, `\text{...}`).
        self.math.context_fsm.feed_text_char(c);
        if self.math.context_fsm.in_text_span() {
            self.math.reset_word();
            self.word.clear();
            self.note_pass(k);
            return Some(Outcome {
                action: Action::Pass,
                preedit: Vec::new(),
                flags: FLAG_WORD_END,
                cursor_left: 0,
            });
        }

        let exited_math = was_in_math && !self.math.context_fsm.in_math();
        // Trong math span (hoặc vừa đóng span, hoặc đang gõ `\...` / `=expr=`): treo tiếng Việt
        // và trả FLAG_WORD_END để adapter commit ký tự ngay thay vì giữ composition gạch chân (C4).
        if exited_math
            || self.math.context_fsm.vietnamese_suspended()
            || self.math.word_is_command()
        {
            self.word.clear();
            self.note_pass(k);
            return Some(Outcome {
                action: Action::Pass,
                preedit: Vec::new(),
                flags: FLAG_WORD_END,
                cursor_left: 0,
            });
        }
        None
    }

    /// Mode kết xuất thực tế: AutoByApp → theo app profile hiện tại.
    fn math_effective_mode(&self) -> MathOutputMode {
        if self.opts.math.output_mode == MathOutputMode::AutoByApp {
            textvn_math::app_bridge::resolve_output_mode(
                &self.math_profile,
                self.math.config.output_mode,
            )
        } else {
            self.opts.math.output_mode
        }
    }

    /// Ghi Dream RSI (G19): accept mới; chars_saved = emit − đã-gõ.
    /// keys_typed đã đếm ở math_key — công thức đúng spec Dream RSI.
    fn dream_rsi_note(&mut self, text: &str, keys_consumed: usize) {
        let saved = text.chars().count().saturating_sub(keys_consumed) as u64;
        self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
        self.dream_rsi.chars_saved = self.dream_rsi.chars_saved.saturating_add(saved);
    }

    /// MATH-3: chế độ đầu ra Math hiện hành sau khi phân giải `AutoByApp`.
    #[must_use]
    pub fn effective_math_mode(&self) -> MathOutputMode {
        self.math_effective_mode()
    }

    /// MATH-3 (G19 Dream RSI): ghi nhận lượt chọn ký hiệu/công thức từ Quick Math Palette
    /// (`Ctrl+Alt+Space`). Chỉ cập nhật `accepts` và `chars_saved` (ít nhất 1 cho ký hiệu không có
    /// trên bàn phím vật lý); không đụng `keys_typed` (G19b). G8: chỉ bộ đếm số, không log text.
    pub fn math_palette_record_accept(&mut self, output: &str, query_chars: usize) {
        let saved = output.chars().count().saturating_sub(query_chars).max(1) as u64;
        self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
        self.dream_rsi.chars_saved = self.dream_rsi.chars_saved.saturating_add(saved);
    }

    /// MathAction → Outcome: commit tail (glyph+unicode), RSI, con trỏ trái.
    fn math_outcome(&mut self, action: MathActionKind, boundary: Option<char>) -> Option<Outcome> {
        match action {
            MathActionKind::Consume => {
                self.word.clear();
                Some(Outcome {
                    action: Action::Pass,
                    preedit: Vec::new(),
                    flags: FLAG_CONSUMED,
                    cursor_left: 0,
                })
            }
            MathActionKind::Emit {
                text,
                cursor_left_steps,
                ..
            } => {
                self.dream_rsi_note(&text, 2);
                self.math_commit(text, cursor_left_steps, 0, boundary)
            }
            MathActionKind::ReplaceBuffer {
                delete_chars,
                text,
                cursor_left_steps,
            } => {
                self.dream_rsi_note(&text, delete_chars + 1);
                self.math_commit(text, cursor_left_steps, delete_chars as u16, boundary)
            }
            MathActionKind::PassThrough => None,
        }
    }

    /// Commit text math: cho phép tới `MAX_MATH_TEXT` (512 ký tự) để các mẫu ma trận/hệ phương trình
    /// (`\mat3x3`, `\hpt3`, `\cases2`…) đi trọn qua `textvn-session` (`IME_SESSION_ARENA = 2048`);
    /// FFI `ime_key` cũ tự chặn an toàn nếu > `IME_MAX_TEXT` (64).
    fn math_commit(
        &mut self,
        mut text: String,
        cursor_left_steps: usize,
        delete_chars: u16,
        boundary: Option<char>,
    ) -> Option<Outcome> {
        if let Some(b) = boundary {
            // Nối boundary cho `\alias`/`\template`: space không double; Tab bị nuốt;
            // Enter giữ `\n` ở cuối `insert` để adapter trả lại phím Enter thật; punct giữ nguyên.
            if b == ' ' {
                if !text.ends_with(' ') {
                    text.push(' ');
                }
            } else if b != '\t' && b != '=' {
                text.push(b);
            }
        }
        let unicode: Vec<char> = text.chars().collect();
        if unicode.is_empty() || unicode.len() > MAX_MATH_TEXT {
            return None;
        }
        let glyph = self.emit(&unicode);
        if glyph.len() > MAX_MATH_TEXT {
            return None;
        }
        self.word.clear();
        self.record(Tail::Replace {
            delete: usize::from(delete_chars),
            glyph: &glyph,
            unicode: &unicode,
        });
        let action = if delete_chars > 0 {
            Action::Replace {
                delete_count: delete_chars,
                insert: unicode,
            }
        } else {
            Action::Commit { insert: unicode }
        };
        Some(Outcome {
            action,
            preedit: Vec::new(),
            flags: FLAG_WORD_END,
            cursor_left: cursor_left_steps.min(usize::from(u16::MAX)) as u16,
        })
    }
}

/// Options từ `config.v1` (textvn-config đã validate — ffi dịch sang đây).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineOptions {
    pub method: Method,
    pub diacritic_style: DiacriticStyle,
    pub free_marking: bool,
    /// Master switch `config.enabled`.
    pub enabled: bool,
    /// `config.auto_restore_english` (bug B5) — xem `post/restore_en.rs`.
    pub auto_restore_english: bool,
    /// `config.auto_capitalize` (P0-3 §1.1) — sau `. ! ?` + Enter.
    pub auto_capitalize: bool,
    /// `config.macro_trigger` — phím mở rộng macro/emoji.
    pub macro_trigger: MacroTrigger,
    /// `config.allow_macro_when_vi_off` (EVKey spec #5).
    pub allow_macro_when_vi_off: bool,
    /// `config.macros[]`.
    pub macros: Vec<MacroDef>,
    /// `config.emoji[]`.
    pub emoji: Vec<Emoji>,
    /// `config.english_words[]` — danh sách từ **tiếng Anh** mà chủ gõ muốn giữ nguyên
    /// khi Telex biến nó thành chuỗi trông như tiếng Việt (`text` → `tết`).
    ///
    /// **Mặc định RỔNG** (không tự bật) vì đây là ca *mơ hồ*: `test` → `tết` đúng là từ
    /// Việt thật, bật sẵn sẽ phá người đang gõ "Tết". Đây là lựa chọn của người dùng
    /// (mẫu danh sách: `data/stop_en.txt`) — xem `post/restore_en.rs`.
    pub english_words: Vec<String>,
    /// Quick Telex (OpenKey): `cc→ch gg→gi kk→kh nn→ng qq→qu pp→ph tt→th` ở phụ âm đầu.
    /// Chỉ áp cho Telex/Simple Telex (VNI/VIQR không gõ phụ âm đôi). Mặc định tắt.
    pub quick_telex: bool,
    /// `config.suggest.enabled` (P0-3 §1.1) — Tab hoàn tất từ tiếng Việt
    /// (`post/suggest_vn.rs`). Mặc định tắt: Tab giữ hành vi cũ (đi qua app).
    pub suggest_vn_complete: bool,
    /// `config.suggest.trigger` (vòng 24) — Space cũng hoàn tất từ khi từ
    /// đang gõ chưa phải từ đúng (kèm dấu cách). Mặc định `false` = chỉ Tab.
    pub suggest_space_complete: bool,
    /// `config.output_charset` — bảng mã chữ đi ra document (`transform/charset.rs`).
    pub output_charset: OutputCharset,
    /// `config.style_profile.words` (P7 — vòng 54): từ cá nhân (từ, count).
    /// Rỗng khi USP tắt/mặc định — hành vi prediction giữ nguyên.
    pub style_words: Vec<(String, u32)>,
    /// `config.style_profile.corrections` (P7): cặp sai→đúng cá nhân
    /// (suggestion-only ở assist — P7-DFMEA F8).
    pub style_corrections: Vec<(String, String)>,
    /// P7: master-switch HỌC (riêng với dùng-dữ-đã-config) — ffi gate theo
    /// `style_profile.enabled`. Mặc định false (G8).
    pub style_learning_enabled: bool,
    /// RSI-5 Part 2: `config.style_profile.rejections` — cặp `(ngữ cảnh, ứng viên)` đã bị phạt
    /// (đã lưu cục bộ, G8). Chỉ nạp khi `style_learning_enabled`.
    pub style_rejections: Vec<(String, String, u16)>,
    /// P11 — cấu hình Math Engine (`config.math`). Mặc định TẮT: hành vi
    /// gõ cũ giữ nguyên 100% khi user không bật.
    pub math: MathConfig,
}

impl EngineOptions {
    /// P7 (vòng 54): USP học chỉ khi enabled (config `style_profile.enabled`
    /// map qua `style_words/style_corrections` non-empty?) — dùng cờ riêng
    /// để tắt học nhưng vẫn giữ boost từ đã-config: learning bật khi CÓ
    /// cấu hình style profile (words/corrections được nạp) — và callers
    /// đặt `style_words` rỗng khi USP tắt (ffi gate).
    pub(crate) fn style_enabled_for_learning(&self) -> bool {
        self.style_learning_enabled
    }
}

impl Default for EngineOptions {
    fn default() -> Self {
        EngineOptions {
            method: Method::Telex,
            diacritic_style: DiacriticStyle::Old,
            free_marking: true,
            enabled: true,
            auto_restore_english: true,
            auto_capitalize: true,
            macro_trigger: MacroTrigger::Tab,
            allow_macro_when_vi_off: false,
            macros: Vec::new(),
            emoji: Vec::new(),
            english_words: Vec::new(),
            quick_telex: false,
            suggest_vn_complete: false,
            suggest_space_complete: false,
            output_charset: OutputCharset::UnicodePrecomposed,
            style_words: Vec::new(),
            style_corrections: Vec::new(),
            style_learning_enabled: false,
            style_rejections: Vec::new(),
            math: MathConfig::default(),
        }
    }
}

/// Context hiện tại (`ime_context_v1` — adapter điền, P0-2 §1).
#[derive(Debug, Clone)]
pub struct Context {
    pub enabled: bool,
    pub secure: bool,
    pub field_role: u32,
    pub caps: u32,
    /// Strategy adapter gợi ý; -1 = engine tự resolve.
    pub hint: i64,
    /// P11 — exe/window-class của app đang focus (math auto-bypass + smart paste).
    /// Rỗng khi adapter không điền — math dùng profile unknown (Unicode).
    pub app_id: String,
}

impl Default for Context {
    fn default() -> Self {
        Context {
            enabled: true,
            secure: false,
            field_role: 0,
            caps: 0,
            hint: -1,
            app_id: String::new(),
        }
    }
}

/// Số ký tự tối đa engine nhớ để khớp trigger macro/emoji (đủ cho mọi trigger hợp lý).
const RECENT_MAX: usize = 64;

/// Số ký tự **Unicode** tối đa của buffer câu (`Engine::sentence`) — D31 (ADR-013).
/// 256 = đủ một câu dài; buffer câu không phải lịch sử văn bản.
const SENTENCE_MAX: usize = 256;

/// Giới hạn `insert`/`preedit` của `ime_result_v1` — P0-2 §2: **engine tự giữ** ≤ 64
/// (FFI còn một lưới an toàn cuối; macro dài hơn 64 ký tự bị cắt tại đây).
pub const MAX_TEXT: usize = 64;
/// MATH-1: độ dài tối đa của 1 mẫu/công thức Math & Science (`\mat5x5`, `\hpt3`, `\cases2`…),
/// vừa gọn trong `IME_SESSION_ARENA` (2048 byte) mà không đụng ABI 64 ký tự của `ime_result_v1`.
pub const MAX_MATH_TEXT: usize = 512;

/// Số phím tối đa của một từ engine còn sở hữu: `raw` + 1 ký tự ranh giới phải vừa
/// `MAX_TEXT` để RESTORE/ESC trả lại đủ chuỗi gõ. Vượt → đóng từ (`close_word`).
const MAX_WORD_KEYS: usize = MAX_TEXT - 1;

/// Trần từ cá nhân sống trong phiên (`opts.style_words`).
const STYLE_SESSION_CAP: usize = 500;
/// Số từ mới nhất được miễn thay thế khi hồ sơ phiên đầy.
const STYLE_FRESH_GUARD: usize = 32;
/// Số lần thay từ giữa hai lần giảm nửa trọng số.
const STYLE_AGE_EVERY: u16 = 64;
/// Trần từ pending giữa hai lần drain.
const STYLE_PENDING_CAP: usize = 2000;
/// Trần mỗi lượt drain — khớp `config::STYLE_WORD_CAP` và trần cặp sửa.
const DRAIN_MAX_WORDS: usize = 200;
const DRAIN_MAX_CORR: usize = 50;

/// Engine — 1 instance = 1 thread (P0-2 §3). `Clone` cho `peek_completion`
/// (chạy thử Tab trên bản sao — trạng thái thật không đổi).
/// EMOJI-2: trạng thái gợi ý emoticon ASCII (`:D` ⇒ 😄 …) sau khi gõ xong ở ranh giới từ.
#[derive(Clone, Copy)]
struct EmoticonSuggest {
    len: u16,
    text: &'static str,
    glyphs: &'static [&'static str],
}

#[derive(Clone)]
pub struct Engine {
    /// `Arc`: `peek_completion` sao chép engine MỖI PHÍM — hồ sơ cá nhân/macro không
    /// được chép theo (R2-140). Ghi qua `Arc::make_mut`.
    opts: Arc<EngineOptions>,
    ctx: Context,
    word: buffer::Word,
    /// Đuôi text engine biết chắc đã nằm trong document (trước con trỏ) — cho macro/emoji
    /// và tự viết hoa đầu câu (`post/caps.rs::sentence_start`).
    ///
    /// Đây là buffer **glyph** (đã encode theo `output_charset`) — khác `sentence`.
    recent: Vec<char>,
    /// Đuôi text **Unicode** của document (ADR-013): buffer câu cho trợ lý ngữ pháp.
    ///
    /// Cap `SENTENCE_MAX` (256 ký tự Unicode). Luôn bật (D31) — chỉ đọc, không I/O.
    sentence: Vec<char>,
    /// Số **glyph** mà mỗi ký tự của `sentence` chiếm trong document (1 hoặc 2:
    /// VNI Windows / Unicode tổ hợp). Song song `sentence` — dùng để xoá đúng số
    /// ký tự Unicode khi engine xoá `delete` glyph khỏi document.
    sentence_widths: Vec<u8>,
    /// Vòng lặp Tab dự đoán từ/cụm từ (P6 Text Prediction).
    /// P11 — Math Engine (chord/alias/eval/bypass). Mọi logic thuần ở textvn-math.
    math: MathEngine,
    /// P11 — profile app hiện tại (set_context điền; resolve AutoByApp + guard).
    math_profile: textvn_math::AppProfile,
    /// MATH-1: đồng hồ đơn điệu (ms) từ `Session` để `MathEngine` hết hạn chord đúng `chord_timeout_ms`.
    math_now_ms: u64,
    last_predict: Option<PredictCycle>,
    /// P7 (vòng 54): dữ liệu học CÁ NHÂN pending (chỉ khi USP bật) —
    /// từ gõ xong + cặp user chấp nhận. Drain qua FFI rồi XÓA (G8: chỉ từ +
    /// count tối thiểu, không giờ/app/câu; Debug không in nội dung).
    style_pending: Arc<StylePending>,
    /// RSI-6 (M5): hồ sơ đã hợp nhất gần nhất (lúc nạp/`set_options` hoặc lần drain trước) — gốc để
    /// hợp nhất `base ⊕ drain` bằng CÙNG luật của config (`post::style_consolidate`). Không lấy từ
    /// `opts.style_words`: danh sách sống trong phiên mất tần suất (churn + chia đôi R2-146).
    /// `None` = gốc rỗng (LOOP-5: `Engine::new` không cấp phát khi hồ sơ trống).
    style_base: Option<Arc<Vec<(String, u32)>>>,
    /// LOOP-5: scratch tái sử dụng cho `fold_current_into` (0 cấp phát mỗi KeyDown).
    fold_scratch: Vec<char>,
    /// Số lần thay từ khi hồ sơ phiên đầy — đủ `STYLE_AGE_EVERY` mới giảm trọng số.
    style_evictions: u16,
    /// Số lần push vào `style_words` kể từ lần nạp options cuối (recency touch +
    /// học từ mới — F-A1-2 audit vòng 59): `min(style_touches, len)` entry **cuối**
    /// danh sách đúng bằng các từ đã được touch ⇒ chỉ chúng được hưởng recency
    /// boost. Sau ConfigReload/load, thứ tự danh sách là count-desc (sanitize
    /// sort) — KHÔNG phải recency — nên boost phải = 0 cho tới khi có touch mới,
    /// nếu không +12/+6 đổ nhầm vào 12–24 từ count THẤP NHẤT (nhiễu).
    style_touches: usize,
    /// Vừa đổi `a--` thành `a—`: ranh giới **ngay** phím kế tiếp không phải chữ ⇒ đó là
    /// code (`i--;`), trả lại `--` (R2-141). `em_dash_next` là cờ đặt ở phím này,
    /// chuyển sang `em_dash_tentative` đúng một phím.
    em_dash_tentative: bool,
    em_dash_next: bool,
    /// Từ vừa đóng có phím ngoặc đã thành nguyên âm (`raw`, chữ hiển thị): nếu ngay sau đó,
    /// không qua khoảng trắng, gặp `]` không có `[` mở thì đó là chỉ mục (`m[n-1]`) — trả
    /// nguyên văn cả cụm (R2-140).
    bracket_word: Option<(Vec<char>, Vec<char>)>,
    /// Vừa học ứng viên: ranh giới Mode EN kế tiếp không học lại chính chữ đó.
    accepted_just_now: bool,
    /// RSI-4: chữ của ứng viên vừa nhận gần nhất — "nhận → Space → cụm nối tiếp" (R2-173) vẫn gợi ý
    /// cụm bảng tĩnh ngay sau dấu cách; dấu cách sau chữ người dùng TỰ gõ thì không (xem
    /// `resolve_next_phrase_matches`).
    last_accepted: Option<String>,

    /// P10 — Dream RSI: counters đo hiệu quả prediction (vĩnh viễn theo
    /// engine instance; drain JSON xuất kèm StyleUpdate — không xóa).
    dream_rsi: DreamRsi,
    /// Phần `dream_rsi` đã giao cho host qua drain (đã `style_clear_pending`) — để mỗi lượt
    /// drain chỉ xuất **delta** (host cộng dồn vào `config.style_profile.rsi`, không đếm đúp).
    rsi_reported: DreamRsi,
    /// Ảnh `dream_rsi` lúc `style_peek_json` xuất gần nhất; `style_clear_pending` chốt nó thành
    /// `rsi_reported` (phím gõ giữa peek và clear không bị mất).
    rsi_peeked: std::cell::Cell<DreamRsi>,
    /// RSI-5 Part 2: `change_seq` của bảng phạt lúc `style_peek_json` xuất ảnh chụp gần nhất
    /// (`None` = lượt đó không xuất) — `style_clear_pending` chỉ đánh dấu đã lưu đúng ảnh đó.
    rejections_peeked: std::cell::Cell<Option<u64>>,
    /// Trạng thái phím Ctrl đơn lẻ (nhấn rồi thả riêng `Ctrl` để khoá từ tiếng Việt hợp lệ
    /// hiện tại và đóng ranh giới từ: `tunx` + `Ctrl` → giữ `tũn`; với âm tiết không hợp lệ
    /// trong tiếng Việt như `sort` → `sỏt`, bấm `Ctrl` sẽ khôi phục về `sort`).
    ctrl_tap_armed: bool,
    /// P12: danh sách emoji dùng gần đây (MRU giới hạn 32 phần tử, chỉ chứa chỉ số mục trong
    /// `emoji_catalog::CATALOG` — tuân thủ G8 không lưu chuỗi tự do).
    emoji_mru: post::emoji_catalog::EmojiMru,
    /// LOOP-3: cache chữ mờ liên tục (`peek_completion`) — phím kế trùng ký tự đầu của chữ mờ
    /// và thoả các bất biến xếp hạng sẽ dịch suffix ngay O(1) thay vì chạy lại `peek`.
    ghost_cache: GhostCacheCell,
    /// LOOP-5: bộ đệm đầu ra tái dùng (`recycle`).
    out_pool: OutPool,
    /// LOOP-5c: bộ đệm học hồ sơ kiểu gõ ở ranh giới từ (không phải trạng thái).
    style_scratch: StyleScratch,
    /// LOOP-3: `opts.style_words` có chứa cụm cá nhân >= 3 từ hay không (để canh ranh giới 2-word next-phrase).
    has_personal_3word_phrases: bool,
    /// RSI-5 (P0-8 §6 M4): bảng phạt từ chối/bỏ qua `(ngữ cảnh, ứng viên)` có bán rã tất định.
    rejections: post::rejection::RejectionTable,
    /// PRED-1: ngưỡng tin cậy hiệu lực cho chữ mờ & plain `Tab` (mặc định `PREDICT_MIN_CONFIDENCE`).
    predict_min_confidence: u16,
    /// EMOJI-2/4: trạng thái UI/ngữ cảnh emoji — gom vào MỘT struct đặt CUỐI Engine để
    /// không làm lệch layout các field hot (recent/word/...) ở đầu struct (perf ime_key).
    emoji_ui: EmojiUiState,
    /// E249: cấu hình mới tới khi đang dở một từ, chờ gõ xong từ mới áp dụng.
    pending_opts: Option<Arc<EngineOptions>>,
}

/// EMOJI-2/4: trạng thái phụ của emoji (panel visible + ngữ cảnh câu đã học).
#[derive(Clone, Default)]
struct EmojiUiState {
    /// EMOJI-4: cặp (từ khoá ⇒ emoji) đã học — `Option<Arc<..>>` = None lúc mới tạo
    /// (zero-prealloc LOOP-5); `Arc` để clone Engine chỉ tăng refcount.
    ctx: Option<std::sync::Arc<post::emoji_catalog::EmojiContext>>,
}

thread_local! {
    static ENGINE_CLONE_COUNT: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// LOOP-4: đếm số lần `Engine::clone` chạy trên thread hiện tại (cô lập khi test song song).
#[doc(hidden)]
pub fn debug_engine_clone_count() -> u64 {
    ENGINE_CLONE_COUNT.with(std::cell::Cell::get)
}

/// RSI-4 — ai hỏi cụm nối tiếp (ngưỡng tin cậy chỉ áp cho chữ mờ).
#[derive(Clone, Copy, PartialEq, Eq)]
enum PhraseAsk {
    /// Vẽ chữ mờ (`peek_completion`).
    Peek,
    /// Phím Tab: chữ mờ đang hiện thì chèn ĐÚNG nó (R2-173); không có chữ mờ thì dự đoán như R2-120.
    Tab,
    /// Ctrl+Space: duyệt mọi ứng viên (không đổi).
    CtrlSpace,
}

/// LOOP-3: nguồn thắng cuộc của `peek_completion` dùng để xác định dịch 1 ký tự an toàn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum GhostSource {
    #[default]
    Unshiftable,
    EnModeTier0 {
        weak: bool,
    },
    EnModeStatic,
    ViModeEnTier0 {
        weak: bool,
    },
    ViModeEnStatic {
        en_context: bool,
    },
    ViModeVnPersonal,
    ViModeVnStatic {
        en_allowed: bool,
    },
}

/// LOOP-3: bộ đếm quan sát cache chữ mờ (G8 — chỉ counter, không nội dung phím).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GhostCacheStats {
    pub hits: u64,
    pub misses: u64,
    pub shifts: u64,
    pub invalidations: u64,
}

#[derive(Default)]
struct GhostCache {
    valid: bool,
    ghost: Option<String>,
    source: GhostSource,
    stats: GhostCacheStats,
    /// RSI-5: `(reject_context, candidate_lower)` của chữ mờ đang hiển thị (chỉ điền khi self-learning bật).
    shown: Option<(String, String)>,
}

#[derive(Default)]
struct GhostCacheCell(std::cell::RefCell<GhostCache>);

/// LOOP-5: bộ đệm `Vec<char>` đầu ra (`insert`/`preedit`) người gọi trả lại qua [`Engine::recycle`] ⇒ phím biến đổi ở
/// trạng thái ổn định không cấp phát. Bản sao engine bắt đầu với pool rỗng (bộ đệm không phải trạng thái).
#[derive(Default)]
struct OutPool(std::cell::RefCell<Vec<Vec<char>>>);

impl Clone for OutPool {
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// LOOP-5c: bộ đệm chuỗi tái dùng cho học hồ sơ kiểu gõ (`on_boundary` → `style_note_word`/`style_note_bigram`).
#[derive(Default, Clone)]
struct StyleScratch {
    current: String,
    tail: String,
    phrase: String,
}

/// Đủ cho `insert` + `preedit` của một phím, cộng dư cho người gọi trả trễ.
const OUT_POOL_MAX: usize = 4;
/// Dung lượng bộ đệm đầu ra: một từ tối đa `MAX_TEXT` ký tự, bảng mã tổ hợp/VNI Windows tới 2 ký tự mỗi chữ.
const OUT_BUF_CAP: usize = MAX_TEXT * 2;

impl Clone for GhostCacheCell {
    fn clone(&self) -> Self {
        ENGINE_CLONE_COUNT.with(|c| c.set(c.get().saturating_add(1)));
        Self::default()
    }
}

/// LOOP-5: chuyển slice `char` thành chữ thường vào buffer stack (0 heap alloc cho từ ≤ 96 B).
/// LOOP-5b: `[char]` → `&str` trên stack (từ ≤ `MAX_TEXT` ký tự); dài hơn ⇒ cấp phát như trước.
fn chars_on_stack<'a>(chars: &[char], buf: &'a mut [u8; 4 * MAX_TEXT]) -> Cow<'a, str> {
    if chars.len() > MAX_TEXT {
        return Cow::Owned(chars.iter().collect());
    }
    let mut len = 0;
    for &c in chars {
        len += c.encode_utf8(&mut buf[len..]).len();
    }
    Cow::Borrowed(std::str::from_utf8(&buf[..len]).unwrap_or(""))
}

pub(crate) fn lower_into_buf<'a>(
    chars: &[char],
    stack: &'a mut [u8; 96],
    heap: &'a mut String,
) -> &'a str {
    let mut len = 0usize;
    let mut overflow = false;
    for &c in chars {
        for lc in c.to_lowercase() {
            let need = lc.len_utf8();
            if len + need <= stack.len() {
                lc.encode_utf8(&mut stack[len..len + need]);
                len += need;
            } else {
                overflow = true;
                break;
            }
        }
        if overflow {
            break;
        }
    }
    if !overflow {
        // Mọi byte vừa được `char::encode_utf8` ghi vào.
        return std::str::from_utf8(&stack[..len]).unwrap_or("");
    }
    heap.clear();
    for &c in chars {
        for lc in c.to_lowercase() {
            heap.push(lc);
        }
    }
    heap.as_str()
}

struct CyclePlan {
    delete: u16,
    out: Vec<char>,
    insert_chars: Vec<char>,
    next_idx: usize,
    cand_char_len: usize,
}

struct NextPhraseMatches {
    sentence_tail: String,
    restore_raw_chars: Option<Vec<char>>,
    matches: Vec<post::predict::PhraseMatch>,
}

struct NextPhrasePlan {
    delete: u16,
    out: Vec<char>,
    insert: Vec<char>,
    phrase_glyphs: usize,
    candidates: Vec<String>,
    last_word: String,
    reject_context: String,
    had_leading_space: bool,
    key_words: usize,
    personal_count: u32,
    winner_weight: u32,
}

struct VnCompletePlan {
    delete: u16,
    out: Vec<char>,
    insert: Vec<char>,
    all_candidates: Vec<String>,
    completion: String,
    raw_sample: String,
    reject_context: String,
    typed_char_len: usize,
    ghost_source: GhostSource,
    personal_count: u32,
    winner_weight: u32,
    second_weight: u32,
    en_context: bool,
}

struct EnCompletePlan {
    delete: u16,
    out: Vec<char>,
    insert: Vec<char>,
    candidates: Vec<String>,
    completion: String,
    typed: String,
    reject_context: String,
    saved: usize,
    ghost_source: GhostSource,
    personal_count: u32,
    winner_weight: u32,
    second_weight: u32,
    typed_is_complete_en_word: bool,
    en_context: bool,
}

struct ContextPrefixPlan {
    delete: u16,
    out: Vec<char>,
    insert: Vec<char>,
    candidates: Vec<String>,
    completion: String,
    sample: String,
    reject_context: String,
    typed_char_len: usize,
}

struct ShiftPre {
    ch: char,
    source: GhostSource,
    vi_on: bool,
    rest_chars_1: bool,
    rest_ascii: bool,
    old_recent_len: usize,
    old_word_active: bool,
    old_display_len: usize,
    old_display_hash: u64,
    old_owned: usize,
    old_passed_len: usize,
    old_word_len: usize,
    old_style_len: usize,
}

fn fnv1a_chars(chars: &[char]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &c in chars {
        let code = c as u32;
        h ^= u64::from(code);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn style_has_3word_phrases(words: &[(String, u32)]) -> bool {
    words
        .iter()
        .any(|(w, _)| w.split_whitespace().nth(2).is_some())
}

fn valid_style_text(s: &str) -> bool {
    let n = s.chars().count();
    if !(2..=32).contains(&n) {
        return false;
    }
    // Vòng 59: cho phép cụm cá nhân 4 từ (≤32 ký tự vẫn chặn đoạn văn G8) —
    // bộ so khớp next-phrase P7 hỗ trợ 2-4 từ ("as per our discussion").
    if s != s.trim() || s.contains("  ") || s.split_whitespace().count() > 4 {
        return false;
    }
    s.chars()
        .all(|c| c.is_alphabetic() || c == ' ' || c == '-' || c == '\'')
}

/// Hình dạng có thể là một từ thật (không phải gõ nhầm/rác bàn phím) — lọc trước khi HỌC từ ASCII:
/// không lặp một chữ ≥ 3 lần liền (`aaaa`, `wwwww`), không chuỗi phụ âm dài ≥ 6 (`sdfghjk`), và từ dài
/// hơn 4 chữ phải có nguyên âm (viết tắt `npm`, `ssh`, `css` thì không cần). Học nhầm rác làm gợi ý
/// sau này đề xuất rác — hồ sơ cá nhân càng dùng càng phải tốt hơn, không tệ đi.
/// RSI-6: ảnh chụp gốc hợp nhất — rỗng ⇒ `None` (0 cấp phát, LOOP-5).
fn style_base_of(words: &[(String, u32)]) -> Option<Arc<Vec<(String, u32)>>> {
    (!words.is_empty()).then(|| Arc::new(words.to_vec()))
}

fn plausible_ascii_word(tok: &str) -> bool {
    // LOOP-5c: chữ cái trên stack (`valid_style_text` giới hạn cả mục ≤ 32 ký tự).
    let mut buf = ['\0'; 32];
    let letters = chars_into(
        tok.chars()
            .filter(|c| c.is_ascii_alphabetic())
            .map(|c| c.to_ascii_lowercase()),
        &mut buf,
    );
    let Some(letters) = letters else {
        return false;
    };
    if letters.windows(3).any(|w| w[0] == w[1] && w[1] == w[2]) {
        return false;
    }
    let is_vowel = |c: &char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    if letters.len() > 4 && !letters.iter().any(is_vowel) {
        return false;
    }
    let mut run = 0usize;
    for c in letters {
        run = if is_vowel(c) { 0 } else { run + 1 };
        if run >= 6 {
            return false;
        }
    }
    true
}

/// P7: entry hợp lệ để HỌC vào từ điển cá nhân (`style_words`) — chặn G8 (đoạn văn),
/// số, dấu câu, điều khiển, và chặn tuyệt đối các âm tiết có dấu nhưng sai cấu trúc
/// âm vị học tiếng Việt (như `sỏt`, `cútomer`, `fỏwad` bị Telex biến đổi tạm thời).
/// LOOP-5c: chép ký tự vào mảng stack; `None` khi quá 32 ký tự (mọi chỗ gọi đã giới hạn mục học ≤ 32 ký tự bằng
/// `valid_style_text` trước — chuỗi dài hơn vốn bị loại).
fn chars_into(it: impl Iterator<Item = char>, buf: &mut [char; 32]) -> Option<&[char]> {
    let mut n = 0;
    for c in it {
        *buf.get_mut(n)? = c;
        n += 1;
    }
    Some(&buf[..n])
}

fn valid_style_entry(s: &str) -> bool {
    if !valid_style_text(s) {
        return false;
    }
    for tok in s.split_whitespace() {
        if tok.is_ascii() && !plausible_ascii_word(tok) {
            return false;
        }
        if !tok.is_ascii() {
            for part in tok.split('-').filter(|p| !p.is_empty() && !p.is_ascii()) {
                let mut buf = ['\0'; 32];
                match chars_into(part.chars(), &mut buf) {
                    Some(chars) if validate::is_valid_word(chars) => {}
                    _ => return false,
                }
            }
        }
    }
    true
}

/// Pending learning — P7. `words`: từ → delta count; `corrections`: (from,to) → delta.
#[derive(Default, Clone)]
pub struct StylePending {
    words: std::collections::BTreeMap<String, u32>,
    corrections: std::collections::BTreeMap<(String, String), u32>,
}

/// P10 — Dream RSI (vòng 58): đo **số phím tiết kiệm** nhờ prediction.
///
/// Mục tiêu "Dream": bộ gõ tự học ngày càng đoán đúng ⇒ savings rate
/// (chars_saved / keys_typed) **luôn tiến hóa tăng dần**. G8: chỉ counter
/// tổng hợp, không có từ/ nội dung.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DreamRsi {
    /// Phím user gõ thật (không đếm phím engine inject).
    pub keys_typed: u64,
    /// Số lần user nhận prediction (Tab/Space/Ctrl+Space/cycle).
    pub accepts: u64,
    /// Tổng ký tự không phải gõ nhờ prediction hoàn tất.
    pub chars_saved: u64,
    /// SEL-5b: số lỗi người dùng đã sửa qua kiểm tra vùng chọn (SEL-1/SEL-5 — áp từ bảng xem
    /// trước hoặc đường sửa an toàn). Chỉ đếm (G8); KHÔNG tính vào `savings_rate_pct`.
    pub sel_fixes: u64,
}

impl DreamRsi {
    /// Savings rate phần trăm: chars_saved / (chars_saved + keys_typed).
    /// 0 khi chưa có dữ liệu (không chia 0 panic — fail-open).
    pub fn savings_rate_pct(&self) -> u64 {
        let total = self.chars_saved.saturating_add(self.keys_typed);
        if total == 0 {
            return 0;
        }
        self.chars_saved.saturating_mul(100) / total
    }
}

impl std::fmt::Debug for StylePending {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // G8: KHÔNG in từ/cặp — chỉ số lượng.
        f.debug_struct("StylePending")
            .field("words", &self.words.len())
            .field("corrections", &self.corrections.len())
            .finish()
    }
}

#[derive(Debug, Clone)]
struct PredictCycle {
    inserted_glyphs: usize,
    /// Ứng viên đã đặt dấu theo kiểu người dùng (`predict::restyle`).
    candidates: Vec<String>,
    current_index: usize,
    sample: String,
    had_leading_space: bool,
    /// `true` = cụm nối tiếp (next-phrase): chữ hoa theo
    /// `adapt_continuation_case`; `false` = hoàn tất chính từ đang gõ.
    continuation: bool,
    /// Phần vòng duyệt này đã cộng vào Dream RSI — gỡ lại nếu người dùng từ chối.
    rsi_accepts: u64,
    rsi_saved: u64,
    /// Ứng viên dài nhất đã chèn: duyệt dài → ngắn → dài không tính tiết kiệm hai lần.
    peak_glyphs: usize,
    /// RSI-5: khoá ngữ cảnh lowercase dùng cho phạt từ chối / tha thứ khi chốt.
    reject_context: String,
}

/// Phần chữ `Replace { delete_count, insert }` NỐI THÊM sau con trỏ: phần bị "xoá" phải
/// đúng là chữ đang nằm trước con trỏ (`recent`) ⇒ hành động chỉ thêm chữ, không sửa
/// chữ người dùng. `None` khi không phải nối thêm thuần hoặc phần thêm chỉ là khoảng trắng.
fn appended_part(recent: &[char], delete_count: u16, insert: &[char]) -> Option<String> {
    let n = usize::from(delete_count);
    if insert.len() <= n || n > recent.len() {
        return None;
    }
    if insert[..n] != recent[recent.len() - n..] {
        return None;
    }
    let ghost: String = insert[n..].iter().collect();
    (!ghost.trim().is_empty()).then_some(ghost)
}

/// Gõ `chunk` + một dấu cách qua engine mới, mô phỏng document (Replace/Restore
/// xoá rồi chèn, Commit chèn, Pass chèn chính ký tự) rồi bỏ dấu cách cuối.
fn retype_chunk(opts: &EngineOptions, chunk: &[char]) -> Vec<char> {
    let mut engine = Engine::new(opts.clone());
    let mut doc: Vec<char> = Vec::with_capacity(chunk.len() + 1);
    for &c in chunk.iter().chain(std::iter::once(&' ')) {
        let key = if c == ' ' {
            KeyEvent {
                vk: keymap::vk::SPACE,
                ch: ' ' as u32,
                key_down: true,
                ..KeyEvent::default()
            }
        } else {
            KeyEvent::char_down(c)
        };
        match engine.key(&key).action {
            Action::Pass => doc.push(c),
            Action::Replace {
                delete_count,
                insert,
            }
            | Action::Restore {
                delete_count,
                insert,
            } => {
                let keep = doc.len().saturating_sub(usize::from(delete_count));
                doc.truncate(keep);
                doc.extend(insert);
            }
            Action::Commit { insert } => doc.extend(insert),
        }
    }
    if doc.last() == Some(&' ') {
        doc.pop();
    }
    doc
}

/// Thay đổi đuôi document mà engine ghi nhận (P4-2a · ADR-013).
///
/// `recent` (glyph) và `sentence` (Unicode) là **hai buffer tách bạch**: app làm việc
/// trên **glyph** (bảng mã xuất), trợ lý ngữ pháp làm việc trên **char Unicode**.
enum Tail<'a> {
    /// Xoá `delete` **glyph** cuối của document rồi thêm phần mới.
    Replace {
        /// Số glyph bị xoá (bằng `delete_count` của `Action`).
        delete: usize,
        /// Chính chuỗi **glyph** app nhận vào document (đã encode theo `output_charset`).
        glyph: &'a [char],
        /// Bản **Unicode** tương ứng — nuôi buffer câu (`sentence`).
        unicode: &'a [char],
    },
    /// Xoá hết đuôi engine còn nhớ (focus chuyển, con trỏ nhảy, chord…).
    Clear,
    /// App xoá 1 glyph (Backspace) — xoá 1 glyph + 1 ký tự Unicode (F66).
    Pop,
}

impl Engine {
    pub fn new(opts: EngineOptions) -> Engine {
        let math_config = opts.math.clone();
        let has_personal_3word_phrases = style_has_3word_phrases(&opts.style_words);
        // RSI-5 Part 2: bảng phạt đã lưu (`config.style_profile.rejections`) chỉ dùng khi bật tự học.
        let rejections = if opts.style_learning_enabled {
            post::rejection::RejectionTable::from_persisted(&opts.style_rejections)
        } else {
            post::rejection::RejectionTable::new()
        };
        let style_base = style_base_of(&opts.style_words);
        Engine {
            opts: Arc::new(opts),
            style_pending: Arc::default(),
            style_base,
            fold_scratch: Vec::new(),
            style_evictions: 0,
            style_touches: 0,
            em_dash_tentative: false,
            em_dash_next: false,
            bracket_word: None,
            accepted_just_now: false,
            last_accepted: None,
            dream_rsi: DreamRsi::default(),
            rsi_reported: DreamRsi::default(),
            rsi_peeked: std::cell::Cell::new(DreamRsi::default()),
            rejections_peeked: std::cell::Cell::new(None),
            ctx: Context::default(),
            word: buffer::Word::default(),
            recent: Vec::new(),
            sentence: Vec::new(),
            sentence_widths: Vec::new(),
            last_predict: None,
            ctrl_tap_armed: false,
            emoji_mru: post::emoji_catalog::EmojiMru::default(),
            emoji_ui: EmojiUiState::default(),
            ghost_cache: GhostCacheCell::default(),
            out_pool: OutPool::default(),
            style_scratch: StyleScratch::default(),
            has_personal_3word_phrases,
            rejections,
            predict_min_confidence: post::predict_confidence_generated::PREDICT_MIN_CONFIDENCE,
            math: MathEngine::new(math_config),
            math_profile: textvn_math::AppProfile::unknown(),
            pending_opts: None,
            math_now_ms: 0,
        }
    }

    /// MATH-1: cập nhật mốc thời gian (ms) trước khi xử lý phím để `MathEngine` kiểm timeout chord.
    pub fn set_now_ms(&mut self, now_ms: u64) {
        self.math_now_ms = now_ms;
    }

    /// `ime_reload_config` — đổi options giữa chừng; đang dở một từ thì chờ hết từ (E249).
    /// P7 (vòng 54): cặp sai→đúng cá nhân cho assist (rỗng khi tắt/mặc định).
    pub fn options_style_corrections(&self) -> Vec<(String, String)> {
        self.opts.style_corrections.clone()
    }

    /// Có được học từ phím vừa gõ không. Ngoài opt-in của người dùng còn loại mọi
    /// ngữ cảnh có thể là bí mật hoặc không phải văn bản: ô mật khẩu, app passthrough,
    /// **terminal** (`sudo` hỏi mật khẩu không phải ô secure — G8, R2-145).
    pub(crate) fn style_enabled_for_learning(&self) -> bool {
        self.opts.style_enabled_for_learning() && !self.prediction_blocked()
    }

    /// Ngữ cảnh không được dự đoán/chiếm Tab: ô mật khẩu, app passthrough, terminal
    /// (Tab là hoàn tất của shell — `git che`+Tab không được ra `git chef`, R2-144).
    fn prediction_blocked(&self) -> bool {
        self.secure()
            || self.ctx.hint == strategy::IME_STRATEGY_PASSTHROUGH
            || self.ctx.field_role == strategy::IME_FIELD_TERMINAL
    }

    /// P7: ghi cặp user chấp nhận (validate: 2..=32 ký tự, alphabetic+space).
    /// Chỉ ghi khi tính năng học style_profile.enabled bật (G8 opt-in).
    pub fn style_note_correction(&mut self, from: &str, to: &str) {
        if !self.style_enabled_for_learning() {
            return;
        }
        if !valid_style_text(from) || !valid_style_entry(to) {
            return;
        }
        if from.eq_ignore_ascii_case(to) {
            return; // from == to (kể cả chỉ khác hoa/thường) — không phải lỗi sửa
        }
        let pair = (from.trim().to_lowercase(), to.trim().to_lowercase());
        *Arc::make_mut(&mut self.style_pending)
            .corrections
            .entry(pair.clone())
            .or_insert(0) += 1;
        if !self
            .opts
            .style_corrections
            .iter()
            .any(|(f, t)| f == &pair.0 && t == &pair.1)
            && self.opts.style_corrections.len() < 50
        {
            Arc::make_mut(&mut self.opts).style_corrections.push(pair);
        }
        self.invalidate_ghost_cache();
    }

    /// P7: học từ user gõ xong (gọi tại word-end khi USP bật).
    pub fn style_note_word(&mut self, word: &str) {
        if !self.style_enabled_for_learning() {
            return;
        }
        if !valid_style_entry(word) {
            return;
        }
        // LOOP-5c: hạ chữ trên stack; chỉ cấp phát `String` khi THÊM mục mới (từ đã biết: 0 cấp phát). Mục hợp lệ chỉ có
        // chữ cái Latin/Việt (`valid_style_text`) ⇒ hạ từng ký tự như `to_lowercase`.
        let mut wchars = ['\0'; 32];
        let Some(wchars) = chars_into(word.chars(), &mut wchars) else {
            return;
        };
        let (mut lstack, mut lheap) = ([0u8; 96], String::new());
        let lower = lower_into_buf(wchars, &mut lstack, &mut lheap);
        // Host không drain (chưa nối) thì pending vẫn có trần — không phình theo phiên.
        let pending = Arc::make_mut(&mut self.style_pending);
        if let Some(n) = pending.words.get_mut(lower) {
            *n += 1;
        } else if pending.words.len() < STYLE_PENDING_CAP {
            pending.words.insert(lower.to_owned(), 1);
        }

        // Tiến hóa gợi ý thời gian thực trong phiên (in-session continuous learning):
        // Cập nhật opts.style_words ngay lập tức để các lần gõ tiếp theo nhận được dự đoán
        // từ mới mà không cần đợi host app drain và nạp lại cấu hình.
        let mut need_decay = false;
        let opts = Arc::make_mut(&mut self.opts);
        if let Some(pos) = opts.style_words.iter().position(|(w, _)| w == lower) {
            // F-P10-1 (recency touch — vòng 59): gõ lại từ cũ phải **làm mới vị trí**
            // (đẩy về cuối danh sách). Thứ tự danh sách = thứ tự dùng gần nhất
            // (mới nhất cuối) — phần CŨ khi hồ sơ đầy luôn là từ LÂU KHÔNG DÙNG,
            // và prediction đọc vị trí để cộng boost recency (F-P10-1) mà không
            // cần thêm trường giờ vào config (G8: chỉ từ + count).
            let mut entry = opts.style_words.remove(pos);
            entry.1 = entry.1.saturating_add(1);
            if entry.1 >= 256 {
                need_decay = true;
            }
            opts.style_words.push(entry);
            self.style_touches = self.style_touches.saturating_add(1);
        } else {
            if opts.style_words.len() >= STYLE_SESSION_CAP {
                // Đầy: thay từ ít dùng nhất trong phần CŨ của danh sách (thứ tự = thứ tự
                // **dùng gần nhất** sau recency touch F-P10-1 — từ vừa gõ lại không bao giờ
                // nằm trong phần cũ). Trọng số chỉ giảm nửa sau mỗi
                // `STYLE_AGE_EVERY` lần thay: giảm mỗi lần thì vài từ mới đủ xoá lịch sử
                // của từ dùng nhiều nhất (R2-146).
                let old = opts.style_words.len().saturating_sub(STYLE_FRESH_GUARD);
                if let Some(min_idx) = opts.style_words[..old]
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, (_, count))| *count)
                    .map(|(idx, _)| idx)
                {
                    opts.style_words.remove(min_idx);
                }
                self.style_evictions = self.style_evictions.saturating_add(1);
                if self.style_evictions >= STYLE_AGE_EVERY {
                    self.style_evictions = 0;
                    need_decay = true;
                }
            }
            opts.style_words.push((lower.to_owned(), 1));
            self.style_touches = self.style_touches.saturating_add(1);
        }
        if need_decay {
            for (_, c) in &mut opts.style_words {
                *c = (*c / 2).max(1);
            }
        }
        self.has_personal_3word_phrases = style_has_3word_phrases(&self.opts.style_words);
        self.invalidate_ghost_cache();
    }

    /// Học cụm hai từ `<từ trước> <current>` khi từ `current` đóng tại `before_idx` trong
    /// buffer câu. Phải có **khoảng trắng thật** ngay trước (`abc-def`, tách từ bằng Ctrl
    /// không phải cụm) và từ trước phải là chữ trọn vẹn, không dính dấu câu.
    fn style_note_bigram(&mut self, before_idx: usize, current: &str) {
        // LOOP-5c: bộ đệm tái dùng (đuôi câu, cụm) — lấy ra rồi trả lại để gọi `style_note_word(&mut self)`.
        let mut tail = std::mem::take(&mut self.style_scratch.tail);
        let mut phrase = std::mem::take(&mut self.style_scratch.phrase);
        self.style_note_bigram_with(before_idx, current, &mut tail, &mut phrase);
        self.style_scratch.tail = tail;
        self.style_scratch.phrase = phrase;
    }

    fn style_note_bigram_with(
        &mut self,
        before_idx: usize,
        current: &str,
        tail: &mut String,
        phrase: &mut String,
    ) {
        if before_idx == 0 || !matches!(self.sentence[before_idx - 1], ' ' | '\t') {
            return;
        }
        let lookback = before_idx.saturating_sub(40);
        tail.clear();
        tail.extend(self.sentence[lookback..before_idx].iter());
        // Trim đuôi gồm cả whitespace Unicode (NBSP, U+3000…) — nếu chỉ trim
        // ' '/'\t' thì `split_whitespace().last()` trả token KHÔNG phải suffix
        // của `same_line` ⇒ prev_end rơi lệch, trigram học rác `prev2 == prev`
        // (F-A1-3 audit vòng 59). Giữ `\n`/`\r`: học KHÔNG vượt ranh giới dòng.
        let same_line = tail.trim_end_matches(|c: char| {
            c == ' ' || c == '\t' || (c.is_whitespace() && c != '\n' && c != '\r')
        });
        if same_line.ends_with(['\n', '\r']) {
            return;
        }
        let Some(prev) = same_line.split_whitespace().last() else {
            return;
        };
        let word_like = prev.chars().all(|ch| ch.is_alphabetic() || ch == '-')
            && !prev.starts_with('-')
            && !prev.ends_with('-');
        if word_like {
            phrase.clear();
            phrase.push_str(prev);
            phrase.push(' ');
            phrase.push_str(current);
            if valid_style_entry(phrase) {
                self.style_note_word(phrase);
            }
            // F-P10-2 (vòng 59): học **trigram** `<prev2> <prev> <current>` — ngữ
            // cảnh 2 từ dự đoán từ thứ 3 mạnh hơn bigram (next-phrase khớp khoá
            // dài hơn trước nên trigram thắng khi có đủ ngữ cảnh). prev2 phải là
            // token chữ trọn vẹn đứng trước prev: byte NGAY trước prev phải là
            // đúng 1 khoảng trắng `' '` (tab trước prev = không học); GIỮA prev2
            // và prev chỉ cần ranh giới whitespace (tab/nhiều dấu cách vẫn học).
            let prev_end = same_line.len() - prev.len();
            if prev_end >= 2 && same_line.as_bytes()[prev_end - 1] == b' ' {
                let head = same_line[..prev_end - 1].trim_end_matches(' ');
                if let Some(prev2) = head.split_whitespace().last() {
                    let word_like2 = prev2.chars().all(|ch| ch.is_alphabetic() || ch == '-')
                        && !prev2.starts_with('-')
                        && !prev2.ends_with('-');
                    if word_like2 {
                        phrase.clear();
                        phrase.push_str(prev2);
                        phrase.push(' ');
                        phrase.push_str(prev);
                        phrase.push(' ');
                        phrase.push_str(current);
                        if valid_style_entry(phrase) {
                            self.style_note_word(phrase);
                        }
                        // PRED-2: học 4-gram `<prev3> <prev2> <prev> <current>` (cùng rào
                        // single-space và <= 32 ký tự trong `valid_style_entry`).
                        let prev2_end = head.len() - prev2.len();
                        if prev2_end >= 2 && head.as_bytes()[prev2_end - 1] == b' ' {
                            let head3 = head[..prev2_end - 1].trim_end_matches(' ');
                            if let Some(prev3) = head3.split_whitespace().last() {
                                let word_like3 =
                                    prev3.chars().all(|ch| ch.is_alphabetic() || ch == '-')
                                        && !prev3.starts_with('-')
                                        && !prev3.ends_with('-');
                                if word_like3 {
                                    phrase.clear();
                                    phrase.push_str(prev3);
                                    phrase.push(' ');
                                    phrase.push_str(prev2);
                                    phrase.push(' ');
                                    phrase.push_str(prev);
                                    phrase.push(' ');
                                    phrase.push_str(current);
                                    if valid_style_entry(phrase) {
                                        self.style_note_word(phrase);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Chốt vòng duyệt ứng viên. Ứng viên đang hiển thị được học ở đây chứ không phải
    /// lúc chèn: ứng viên bị Tab bỏ qua không được vào hồ sơ, và xoá ngay (Backspace/Esc)
    /// là từ chối (R2-147).
    fn settle_predict(&mut self, accepted: bool) {
        let Some(cycle) = self.last_predict.take() else {
            return;
        };
        if !accepted {
            // Bị từ chối: gỡ phần đã tính vào Dream RSI — số đo chỉ gồm chữ người dùng giữ.
            self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_sub(cycle.rsi_accepts);
            self.dream_rsi.chars_saved = self.dream_rsi.chars_saved.saturating_sub(cycle.rsi_saved);
            // RSI-5: ghi phạt từ chối cho (ngữ cảnh, ứng viên); KHÔNG đưa vào style_peek_json (R2-147).
            if self.style_enabled_for_learning() {
                if let Some(cand) = cycle.candidates.get(cycle.current_index) {
                    self.rejections
                        .record_explicit_reject(&cycle.reject_context, cand);
                }
                self.invalidate_ghost_cache();
            }
            return;
        }
        if let Some(cand) = cycle.candidates.get(cycle.current_index) {
            self.note_accepted(cand, &cycle.sample, cycle.continuation);
            if self.style_enabled_for_learning() {
                self.rejections.record_accept(&cycle.reject_context, cand);
            }
        }
    }

    /// P7 Hook 2: học ứng viên người dùng nhận (bản lowercase chuẩn). Cụm nối tiếp học
    /// cả dạng `<từ trước> <cụm>` để lần sau khớp theo ngữ cảnh.
    fn note_accepted(&mut self, cand: &str, sample: &str, continuation: bool) {
        self.accepted_just_now = true;
        self.ghost_cache.0.borrow_mut().shown = None;
        self.last_accepted = Some(cand.to_string());
        let cand_lower = cand.to_lowercase();
        if continuation {
            let full_phrase = format!("{sample} {cand}");
            if valid_style_entry(&full_phrase) {
                self.style_note_word(&full_phrase.to_lowercase());
            }
            if valid_style_entry(cand) {
                self.style_note_word(&cand_lower);
            }
        } else {
            self.style_note_word(&cand_lower);
            // PRED-2: nối từ vừa nhận với 1..=3 từ đứng trước để học cụm 2..=4 từ khi Tab/Space.
            let cur_len = if self.word.active {
                self.word.display.len()
            } else if !self.word.passed.is_empty() {
                self.word.passed.len()
            } else {
                cand.chars().count()
            };
            let before_idx = self.sentence.len().saturating_sub(cur_len);
            if before_idx > 0 {
                self.style_note_bigram(before_idx, &cand_lower);
            }
        }
    }

    /// Trả từ đang mở về chuỗi gõ (`boundary` nếu có đi theo sau) — dùng chung cho Ctrl
    /// tap, Ctrl+Space và ranh giới từ (RESTORE = REPLACE, P0-4 §3).
    fn restore_raw(&mut self, boundary: Option<char>) -> Outcome {
        let delete = self.word.owned as u16;
        let mut insert = self.out_buf();
        let src = self.restore_source_ref();
        insert.extend_from_slice(&src);
        if let Cow::Owned(v) = src {
            self.recycle_buf(v);
        }
        insert.extend(boundary);
        self.word.clear();
        // Document nhận đúng chuỗi gõ (không encode) → glyph = Unicode.
        self.record(Tail::Replace {
            delete: delete as usize,
            glyph: &insert,
            unicode: &insert,
        });
        Outcome {
            action: Action::Restore {
                delete_count: delete,
                insert,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        }
    }

    /// Phím ngoặc Telex (`[` → `ơ`, `]` → `ư`) là **dấu ngoặc thật** (ranh giới từ): ở đầu
    /// từ (ngoặc mở thật phổ biến hơn hẳn vần ơ/ư — những vần đó gõ `ow`/`uw`), khi đóng một
    /// `[` đang mở trên dòng, khi không tạo được âm tiết Việt, hay trong ô lệnh. Giữ
    /// `arr[0]`, `[1, 2, 3]`, `- [ ] việc`, `[a, b]`, `[tôi]` nguyên vẹn (R2-140).
    fn bracket_is_boundary(&self, c: char) -> bool {
        if !matches!(c, '[' | ']') || self.opts.method != Method::Telex {
            return false;
        }
        if self.word.is_empty()
            || self.word.identifier
            || matches!(
                self.ctx.field_role,
                strategy::IME_FIELD_TERMINAL | strategy::IME_FIELD_ADDRESS_BAR
            )
        {
            return true;
        }
        // Bấm lại đúng phím vừa thành nguyên âm = gỡ về dấu ngoặc (`m[[` → `m[`).
        let vowel_undo = self.word.raw.last() == Some(&c)
            && self
                .word
                .display
                .last()
                .is_some_and(|&d| transform::tone::is_vowel(d));
        if vowel_undo {
            return false;
        }
        // Đóng `[` đang mở: `[x]`, `[a, b]`. Từ Việt trong ngoặc (`[… ch]a …]`) có ít nhất
        // hai phím trước `]` — một chữ cái đơn trước `]` là mục danh sách/checkbox.
        if c == ']' && self.word.raw.len() < 2 && self.open_bracket_in_line() {
            return true;
        }
        let mut raw = self.word.raw.clone();
        raw.push(c);
        let mut display = self.fold_keys(&raw);
        if validate::is_valid_word(&display) {
            return false;
        }
        // Âm tiết còn dở cần âm cuối (`thươ` của `th][ng`).
        display.push('n');
        !validate::is_valid_word(&display)
    }

    /// Dòng đang gõ còn `[` mở chưa đóng. Chỉ tính `[` mở cụm (đầu dòng, sau khoảng trắng
    /// hay dấu câu) — `[` dính sau chữ (`m[[` gỡ nguyên âm, `arr[`) là chỉ mục, không phải
    /// ngoặc bao chữ.
    fn open_bracket_in_line(&self) -> bool {
        let mut closes = 0usize;
        for (i, &c) in self.sentence.iter().enumerate().rev() {
            match c {
                '\n' | '\r' => return false,
                ']' => closes += 1,
                '[' if closes > 0 => closes -= 1,
                '[' => {
                    let opens_group = i == 0 || !self.sentence[i - 1].is_alphanumeric();
                    if opens_group {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// `]` ngay sau một từ có phím ngoặc đã thành nguyên âm, không qua khoảng trắng và không
    /// có `[` mở: trả nguyên văn cả cụm chỉ mục — `m[n-1]`, `s[:5]`, `d["k"]`, `x[1]`. Chữ
    /// Việt (`chơi: `, `hơn-kém `) không bao giờ gặp `]` kiểu này nên không bị đụng.
    fn restore_bracket_index(&mut self) -> Option<Outcome> {
        let (raw, display) = self.bracket_word.take()?;
        let n = self.sentence.len();
        let start = n.checked_sub(display.len())?;
        let mut at = None;
        for s in (n.saturating_sub(display.len() + 24)..=start).rev() {
            if self.sentence[s..s + display.len()] == display[..] {
                at = Some(s);
                break;
            }
        }
        let at = at?;
        let rest: Vec<char> = self.sentence[at + display.len()..].to_vec();
        // `chơi[1]` (chú thích): `[` mới mở trong phần sau là ngoặc riêng, chữ trước giữ nguyên.
        if rest.iter().any(|c| c.is_whitespace() || *c == '[') {
            return None;
        }
        let delete = self.glyph_count(&display) + self.glyph_count(&rest);
        if delete > self.recent.len() {
            return None;
        }
        // Chữ chưa biến đổi sau dấu (`s[i:j]` — `j` đã đi thẳng vào document) nằm trong `rest`.
        self.word.clear();
        let mut insert = raw;
        insert.extend(rest);
        insert.push(']');
        let glyph = self.emit(&insert);
        self.record(Tail::Replace {
            delete,
            glyph: &glyph,
            unicode: &insert,
        });
        Some(Outcome {
            action: Action::Replace {
                delete_count: delete as u16,
                insert: glyph,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        })
    }

    /// Từ đang mở có phím `[` đã thành nguyên âm, gặp `]` cho thấy đây là chỉ mục: không có
    /// `[` mở (`s[i]`) hoặc `[` dính sau định danh (`foo[bar]`) → trả lại nguyên văn. Chỉ mục
    /// có ký tự khác ở giữa (`m[n-1]`) do `restore_bracket_index` xử lý khi gặp `]`.
    fn bracket_word_is_code(&self, c: char) -> bool {
        let raw = &self.word.raw;
        if !self.word.active || self.word.rebuilt {
            // E47: raw đã dựng lại (Backspace) — không có chuỗi gõ thật để trả.
            return false;
        }
        // `foo[bar]`: `[` dính sau định danh là chỉ mục, không phải ngoặc văn xuôi `[đây]`.
        let index_close = c == ']'
            && self
                .sentence
                .len()
                .checked_sub(self.word.display.len() + 2)
                .is_some_and(|i| self.sentence[i].is_alphanumeric() && self.sentence[i + 1] == '[');
        let unmatched_close = c == ']' && raw.contains(&'[') && !self.open_bracket_in_line();
        index_close || unmatched_close
    }

    /// P7: xem JSON pending hiện tại mà KHÔNG xóa (dùng cho FFI 2 pha / probe size).
    pub fn style_peek_json(&self) -> String {
        let delta = DreamRsi {
            keys_typed: self
                .dream_rsi
                .keys_typed
                .saturating_sub(self.rsi_reported.keys_typed),
            accepts: self
                .dream_rsi
                .accepts
                .saturating_sub(self.rsi_reported.accepts),
            chars_saved: self
                .dream_rsi
                .chars_saved
                .saturating_sub(self.rsi_reported.chars_saved),
            sel_fixes: self
                .dream_rsi
                .sel_fixes
                .saturating_sub(self.rsi_reported.sel_fixes),
        };
        let rejections_dirty = self.rejections.is_dirty();
        if self.style_pending.words.is_empty()
            && self.style_pending.corrections.is_empty()
            && delta.sel_fixes == 0
            && delta.keys_typed == 0
            && delta.accepts == 0
            && delta.chars_saved == 0
            && !rejections_dirty
        {
            return "{}".to_string();
        }
        self.rsi_peeked.set(self.dream_rsi);
        // RSI-5 Part 2: bảng phạt đổi ⇒ xuất ẢNH CHỤP ĐẦY ĐỦ (`rejections_full`) để nơi lưu THAY
        // danh sách — tha thứ/bán rã mới được ghi xuống đĩa (gộp max thì không bao giờ giảm được).
        // Khoá đã lọc `valid_key` (chữ cái + dấu cách) nên không cần thoát JSON.
        let rejections_json = if rejections_dirty {
            self.rejections_peeked
                .set(Some(self.rejections.change_seq()));
            let items: Vec<String> = self
                .rejections
                .snapshot()
                .into_iter()
                .map(|(c, w, p)| {
                    format!("{{\"context\":\"{c}\",\"candidate\":\"{w}\",\"penalty\":{p}}}")
                })
                .collect();
            format!(
                ",\"rejections\":[{}],\"rejections_full\":true",
                items.join(",")
            )
        } else {
            self.rejections_peeked.set(None);
            String::new()
        };
        let words: Vec<String> = self
            .drain_words()
            .into_iter()
            .map(|(w, n)| format!("{{\"word\":\"{w}\",\"count\":{n}}}"))
            .collect();
        let corr: Vec<String> = self
            .drain_corrections()
            .into_iter()
            .map(|((f, t), n)| format!("{{\"from\":\"{f}\",\"to\":\"{t}\",\"count\":{n}}}"))
            .collect();
        format!(
            "{{\"words\":[{}],\"corrections\":[{}],\"rsi\":{{\"keys_typed\":{},\"accepts\":{},\"chars_saved\":{},\"savings_rate_pct\":{},\"sel_fixes\":{}}},\"rsi_delta\":{{\"keys_typed\":{},\"accepts\":{},\"chars_saved\":{},\"sel_fixes\":{}}}{}}}",
            words.join(","),
            corr.join(","),
            self.dream_rsi.keys_typed,
            self.dream_rsi.accepts,
            self.dream_rsi.chars_saved,
            self.dream_rsi.savings_rate_pct(),
            self.dream_rsi.sel_fixes,
            delta.keys_typed,
            delta.accepts,
            delta.chars_saved,
            delta.sel_fixes,
            rejections_json
        )
    }

    /// Lượt drain lấy các từ pending nhiều lần gõ nhất trước (trước đây cắt theo vần
    /// ABC — từ cuối bảng chữ cái luôn mất); JSON vẫn xếp ABC cho ổn định.
    fn drain_words(&self) -> Vec<(&String, &u32)> {
        let mut words: Vec<(&String, &u32)> = self.style_pending.words.iter().collect();
        words.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
        words.truncate(DRAIN_MAX_WORDS);
        words.sort();
        words
    }

    fn drain_corrections(&self) -> Vec<(&(String, String), &u32)> {
        let mut corr: Vec<(&(String, String), &u32)> =
            self.style_pending.corrections.iter().collect();
        corr.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
        corr.truncate(DRAIN_MAX_CORR);
        corr.sort();
        corr
    }

    /// P7: xóa đúng phần `style_peek_json` vừa xuất sau khi caller đã copy thành công —
    /// phần vượt trần drain ở lại cho lượt sau, không mất (R2-148).
    pub fn style_clear_pending(&mut self) {
        let words: Vec<(String, u32)> = self
            .drain_words()
            .into_iter()
            .map(|(w, c)| (w.clone(), *c))
            .collect();
        let corr: Vec<(String, String)> = self
            .drain_corrections()
            .into_iter()
            .map(|(p, _)| p.clone())
            .collect();
        let pending = Arc::make_mut(&mut self.style_pending);
        for (w, _) in &words {
            pending.words.remove(w);
        }
        for p in &corr {
            pending.corrections.remove(p);
        }
        // RSI-5 Part 2: ảnh chụp bảng phạt đã giao cùng lượt peek ⇒ sạch (nếu không có đổi mới sau đó).
        if let Some(seq) = self.rejections_peeked.take() {
            self.rejections.mark_saved(seq);
        }
        // Số đo Dream RSI đã giao cùng lượt peek: lượt sau chỉ xuất phần tăng thêm.
        let peeked = self.rsi_peeked.get();
        self.rsi_reported = DreamRsi {
            keys_typed: self.rsi_reported.keys_typed.max(peeked.keys_typed),
            accepts: self.rsi_reported.accepts.max(peeked.accepts),
            chars_saved: self.rsi_reported.chars_saved.max(peeked.chars_saved),
            sel_fixes: self.rsi_reported.sel_fixes.max(peeked.sel_fixes),
        };
        self.style_dream_consolidate(&words);
    }

    /// RSI-6 (P0-8 §6 M5) — "giấc mơ" hợp nhất ở đường chậm: hồ sơ trong phiên = hợp nhất(`base` ⊕
    /// phần host vừa nhận) — đúng hồ sơ mà lần khởi động sau mới nạp (tray/macOS/Linux lưu config bằng
    /// CÙNG luật `post::style_consolidate`, G22). Chạy khi host xoá pending sau drain/persist (tray gom
    /// ≤ 1 lần/60 s) — không bao giờ ở đường phím.
    fn style_dream_consolidate(&mut self, drained: &[(String, u32)]) {
        if drained.is_empty() || !self.opts.style_learning_enabled {
            return;
        }
        let merged = post::style_consolidate::consolidate(
            self.style_base
                .iter()
                .flat_map(|b| b.iter())
                .map(|(w, c)| (w.clone(), *c, 0))
                .chain(drained.iter().map(|(w, c)| (w.clone(), *c, 0))),
        );
        let words: Vec<(String, u32)> = merged.into_iter().map(|(w, c, _)| (w, c)).collect();
        self.has_personal_3word_phrases = style_has_3word_phrases(&words);
        self.style_base = style_base_of(&words);
        Arc::make_mut(&mut self.opts).style_words = words;
        // Thứ tự mới là count-desc (như lúc nạp config) ⇒ bỏ recency boost tới touch kế (F-A1-2);
        // bộ đếm thay-từ về 0 (hồ sơ vừa gọn lại dưới trần phiên).
        self.style_touches = 0;
        self.style_evictions = 0;
        self.invalidate_ghost_cache();
    }

    /// P7: drain pending dạng JSON `{"words":[..],"corrections":[..]}` rồi XÓA.
    /// Rỗng → `"{}"`. JSON tối thiểu, không thư viện ngoài.
    pub fn style_drain_json(&mut self) -> String {
        let json = self.style_peek_json();
        if json != "{}" {
            self.style_clear_pending();
        }
        json
    }

    /// P10 — Dream RSI: snapshot counters (không xóa — vĩnh viễn theo engine).
    pub fn dream_rsi_snapshot(&self) -> DreamRsi {
        self.dream_rsi
    }

    /// SEL-5b (G19a): ghi nhận `n` lỗi vừa được áp từ kiểm tra vùng chọn (bảng xem trước SEL-5 hoặc
    /// đường sửa an toàn) — xuất qua `rsi_delta.sel_fixes` của drain như mọi bộ đếm Dream RSI, nơi
    /// lưu (tray / `merge_style_drain`) cộng vào `style_profile.rsi.sel_fixes`. Chỉ đếm (G8).
    pub fn note_sel_fixes(&mut self, n: u64) {
        self.dream_rsi.sel_fixes = self.dream_rsi.sel_fixes.saturating_add(n);
    }

    /// P12: tìm kiếm emoji theo từ khóa song ngữ VI/EN không dấu và nhóm (`0` = Gần đây,
    /// `1..=7` = 7 nhóm, `0xFF` = tất cả), xếp hạng có ưu tiên MRU của người dùng.
    pub fn emoji_search(
        &self,
        query: &str,
        category: u8,
        limit: usize,
    ) -> Vec<&'static post::emoji_catalog::EmojiEntry> {
        post::emoji_catalog::search_emojis(query, category, &self.emoji_mru, limit)
    }

    /// EMOJI-4: từ khoá (đã có trong `recent`) đứng ngay trước dấu `:` cuối cùng — ngữ cảnh câu
    /// để boost emoji ("chúc mừng :" ⇒ 🎉). Trả về chuỗi raw (chưa fold).
    fn last_word_before_colon(&self) -> Option<String> {
        let r: &[char] = &self.recent;
        let mut end = r.len();
        loop {
            let p = r[..end].iter().rposition(|&c| c == ':')?;
            // p là dấu `:` ĐÓNG của cặp `:word:` nếu có dấu `:` mở q < p và giữa q..p
            // toàn ký tự của một từ — lùi qua để tìm dấu `:` mở thật sự.
            let is_close = r[..p].iter().rposition(|&c| c == ':').is_some_and(|q| {
                q + 1 < p
                    && r[q + 1..p]
                        .iter()
                        .all(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
            });
            if is_close {
                end = p;
                continue;
            }
            // p là dấu `:` MỞ (picker/emoticon) — lấy từ ngay trước p.
            if p == 0 {
                return None;
            }
            let word: Vec<char> = r[..p]
                .iter()
                .rev()
                .take_while(|&&c| c.is_alphanumeric() || c == '_' || c == '-')
                .copied()
                .collect();
            // cần >= 2 ký tự và có ít nhất 1 chữ cái (chặn "12:30" học ngữ cảnh số)
            if word.len() < 2 || !word.iter().any(|c| c.is_alphabetic()) {
                return None;
            }
            return Some(word.iter().rev().collect());
        }
    }

    /// EMOJI-4: học cặp (từ trước `:`/emoticon, emoji vừa chọn) — chỉ lưu cặp từ-khoá ⇒ emoji (G8).
    fn learn_emoji_context(&mut self, glyph: &str) {
        let word = self.last_word_before_colon().or_else(|| {
            // fallback: từ hiện tại đang gõ (trường hợp emoticon `:D`)
            if self.word.active && self.word.raw.len() >= 2 {
                Some(self.word.raw.iter().collect::<String>())
            } else {
                None
            }
        });
        if let Some(w) = word {
            // ghi qua clone-on-write; tạo lười khi học lần đầu — Engine::new không cấp phát (LOOP-5)
            let ctx = self.emoji_ui.ctx.get_or_insert_with(|| {
                std::sync::Arc::new(post::emoji_catalog::EmojiContext::default())
            });
            std::sync::Arc::make_mut(ctx).record(&w, glyph);
        }
    }

    /// EMOJI-1 (core): trạng thái picker emoji sau dấu `:` — trả `Some(query)` nếu đang mở,
    /// trong đó `query` là chuỗi đang gõ sau dấu `:` mở (vd gõ `:fi` ⇒ Some("fi")).
    /// Rào: ô mật khẩu / terminal / passthrough / math span; `:` dính chữ hai bên (`a:b`,
    /// `12:30` — giờ), `::` (C++/URL), và `http:` không mở picker.
    pub fn emoji_picker_query(&self) -> Option<String> {
        let (a, b) = self.picker_query_range()?;
        Some(self.recent[a..b].iter().collect())
    }

    /// EMOJI-1: range (start, end) của query picker trong `recent` — không cấp phát,
    /// adapter đọc trực tiếp slice. Trả `None` nếu picker không mở.
    pub fn picker_query_range(&self) -> Option<(usize, usize)> {
        if self.secure()
            || self.ctx.hint == strategy::IME_STRATEGY_PASSTHROUGH
            || self.ctx.field_role == strategy::IME_FIELD_TERMINAL
            || self.math.context_fsm.vietnamese_suspended()
        {
            return None;
        }
        let r: &[char] = &self.recent;
        // dấu `:` mở hợp lệ: ký tự TRƯỚC nó không phải chữ/số (hoặc ở đầu buffer)
        let colon = r.iter().rposition(|&c| c == ':')?;
        if colon + 1 < r.len() {
            // có gì đó sau `:` — nếu toàn số thì là giờ (12:30) ⇒ không mở
            if r[colon + 1..].iter().all(|c| c.is_ascii_digit()) && r[colon + 1..].len() >= 2 {
                return None;
            }
            // CHAN-4 (review EMOJI-2b): khoảng trắng/xuống dòng sau ':' ⇒ picker đóng ngay,
            // không nuốt cả cụm " hom nay troi dep" thành query.
            if r[colon + 1..].iter().any(|c| c.is_whitespace()) {
                return None;
            }
        }
        if colon > 0 && r[colon - 1].is_alphanumeric() {
            return None; // a:b, 12:30, std::fmt
        }
        if colon > 0 && r[colon - 1] == ':' {
            return None; // :: (C++ scope / URL)
        }
        if colon >= 4 && r[colon - 4..colon] == ['h', 't', 't', 'p'] {
            return None; // http: / https: — URL
        }
        // dấu `:` này đã bị đóng thành cặp :word: (có `:` khác sau nó, giữa toàn word char) ⇒ đã inline
        if r[colon + 1..]
            .iter()
            .position(|&c| c == ':')
            .is_some_and(|off| {
                r[colon + 1..colon + 1 + off]
                    .iter()
                    .all(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
            })
        {
            return None;
        }
        Some((colon + 1, r.len()))
    }

    /// EMOJI-1 (core): danh sách gợi ý emoji cho picker đang mở (query = chuỗi sau `:`),
    /// đã boost theo ngữ cảnh câu (EMOJI-4). Trả rỗng nếu picker không mở.
    pub fn emoji_picker_suggestions(
        &self,
        limit: usize,
    ) -> Vec<&'static post::emoji_catalog::EmojiEntry> {
        match self.emoji_picker_query() {
            Some(q) => self.emoji_search_smart(&q, 0xFF, limit),
            None => Vec::new(),
        }
    }

    /// EMOJI-2b: accept mục picker thứ `idx` — thay query (chuỗi sau `:`) bằng glyph.
    /// Trả `Outcome::Replace` với `delete_count` = độ dài query (ký tự trong `recent`).
    pub fn emoji_picker_accept(&mut self, idx: usize) -> Option<Outcome> {
        let (a, b) = self.picker_query_range()?;
        let item = self.emoji_picker_suggestions(idx + 1).get(idx).copied()?;
        let glyph_chars: Vec<char> = item.glyph.chars().collect();
        // Xoá CẢ dấu ':' mở picker (a = vị trí sau ':' ⇒ cụm cần xoá là [a-1, b) = qlen+1 ký tự)
        let qlen = u16::try_from(b - a + 1).ok()?;
        if glyph_chars.is_empty() || glyph_chars.len() > MAX_TEXT || qlen == 0 {
            return None;
        }
        self.word.clear();
        self.record(Tail::Replace {
            delete: qlen as usize,
            glyph: &glyph_chars,
            unicode: &glyph_chars,
        });
        self.emoji_mru.record(item.glyph);
        self.learn_emoji_context(item.glyph);
        self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
        // G19 đường #7: chars_saved += query.chars − glyph.chars (saturating, không max(1))
        self.dream_rsi.chars_saved = self
            .dream_rsi
            .chars_saved
            .saturating_add((qlen as u64).saturating_sub(glyph_chars.len() as u64));
        Some(Outcome {
            action: Action::Replace {
                delete_count: qlen,
                insert: glyph_chars,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        })
    }

    /// EMOJI-6f: người dùng chọn dòng "Mở bảng emoji đầy đủ" của bảng `:` — bỏ cụm `:query` khỏi bộ nhớ engine
    /// (KHÔNG ghi MRU / học ngữ cảnh / Dream RSI: không có emoji nào được chèn). Trả số glyph `:query` cần xoá khỏi
    /// tài liệu; `None` khi picker không mở.
    pub fn emoji_picker_dismiss(&mut self) -> Option<u16> {
        let (a, b) = self.picker_query_range()?;
        let n = u16::try_from(b - a + 1).ok()?;
        self.word.clear();
        self.record(Tail::Replace {
            delete: n as usize,
            glyph: &[],
            unicode: &[],
        });
        Some(n)
    }

    /// EMOJI-4: tìm kiếm emoji có boost theo ngữ cảnh câu hiện tại (từ trước `:` cuối trong
    /// `recent`). Giống `emoji_search` nhưng emoji đã học với từ ngữ cảnh được đưa lên đầu.
    pub fn emoji_search_smart(
        &self,
        query: &str,
        category: u8,
        limit: usize,
    ) -> Vec<&'static post::emoji_catalog::EmojiEntry> {
        let base = post::emoji_catalog::search_emojis(query, category, &self.emoji_mru, limit);
        post::emoji_catalog::apply_context_boost(
            base,
            self.last_word_before_colon().as_deref(),
            self.emoji_ui
                .ctx
                .as_deref()
                .unwrap_or(&post::emoji_catalog::EMPTY_EMOJI_CTX),
        )
    }

    /// P12 + G19: ghi nhận 1 emoji vừa được chọn từ Emoji Picker (cập nhật MRU + Dream RSI).
    /// Trả `true` nếu glyph nằm trong danh mục chuẩn.
    pub fn emoji_record_use(&mut self, glyph: &str) -> bool {
        self.learn_emoji_context(glyph);
        if self.emoji_mru.record(glyph) {
            self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
            self.dream_rsi.chars_saved = self.dream_rsi.chars_saved.saturating_add(1);
            true
        } else {
            false
        }
    }

    /// P12: mở rộng nhanh `:shortcode:` ngay khi gõ dấu `:` đóng (cả trong chế độ VI lẫn EN).
    /// Hoạt động kể cả khi từ giữa hai dấu `:` bị Telex tạm biến dấu (vd. `:fire:` → `:fỉe` → `🔥`).
    fn try_inline_emoji_shortcode(&mut self) -> Option<Outcome> {
        let owned = if self.word.active {
            self.word.owned.min(self.recent.len())
        } else {
            0
        };
        let prefix_len = self.recent.len() - owned;
        let mut candidate = Vec::with_capacity(prefix_len.min(32) + self.word.raw.len());
        let prefix_start = prefix_len.saturating_sub(32);
        candidate.extend_from_slice(&self.recent[prefix_start..prefix_len]);
        if owned > 0 {
            let eff = self.restore_source();
            candidate.extend_from_slice(&eff);
        }
        let (raw_del, entry) = post::emoji_catalog::match_inline_shortcode(&candidate)?;
        // Vị trí dấu `:` mở nằm trong phần `prefix` (trước từ active vì `:` không phải ký tự từ).
        let open_in_cand = candidate.len().checked_sub(raw_del)?;
        let open_in_recent = prefix_start + open_in_cand;
        if open_in_recent >= prefix_len {
            return None;
        }
        let doc_del = self.recent.len() - open_in_recent;
        if doc_del == 0 || doc_del > u16::MAX as usize {
            return None;
        }
        let glyph_chars: Vec<char> = entry.glyph.chars().collect();
        if glyph_chars.is_empty() || glyph_chars.len() > MAX_TEXT {
            return None;
        }
        self.word.clear();
        self.record(Tail::Replace {
            delete: doc_del,
            glyph: &glyph_chars,
            unicode: &glyph_chars,
        });
        self.emoji_mru.record(entry.glyph);
        self.learn_emoji_context(entry.glyph);
        self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
        self.dream_rsi.chars_saved = self.dream_rsi.chars_saved.saturating_add(1);
        Some(Outcome {
            action: Action::Replace {
                delete_count: doc_del as u16,
                insert: glyph_chars,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        })
    }

    pub fn set_options(&mut self, opts: EngineOptions) {
        // E249: khay ghi lại config.json bất cứ lúc nào (tự học lưu từ mới). Áp ngay giữa từ là quên các phím đã gõ, từ đó
        // ra sai dấu (`tieengs` thành `tieéng`). Đợi hết từ; bản tới sau thay bản đang chờ.
        if !self.word.is_empty() {
            self.pending_opts = Some(Arc::new(opts));
            return;
        }
        self.pending_opts = None;
        self.apply_options(opts);
    }

    /// E249: áp cấu hình đang chờ khi không còn dở từ nào.
    fn apply_pending_options(&mut self) {
        if self.word.is_empty() {
            if let Some(opts) = self.pending_opts.take() {
                self.apply_options(Arc::unwrap_or_clone(opts));
            }
        }
    }

    fn apply_options(&mut self, opts: EngineOptions) {
        self.settle_predict(true);
        // E222: tự học lưu từ mới thì cấu hình nạp lại ngay giữa câu ⇒ giữ câu đang gõ. Chỉ quên khi đuôi đang nhớ không
        // còn khớp văn bản: đang dở một từ, hoặc đổi bảng mã (độ dài chữ đã gõ khác đi).
        let keep_tail = self.word.is_empty() && opts.output_charset == self.opts.output_charset;
        self.has_personal_3word_phrases = style_has_3word_phrases(&opts.style_words);
        self.opts = Arc::new(opts);
        // RSI-6: hồ sơ vừa nạp (config đã hợp nhất bằng cùng luật) là gốc mới cho lần drain kế.
        self.style_base = style_base_of(&self.opts.style_words);
        // F-A1-2 (audit vòng 59): thứ tự `style_words` mới nạp là count-desc
        // (sanitize sort lúc parse) — recency chỉ sống trong phiên cũ ⇒ đếm
        // touch về 0 để predict bỏ recency boost cho tới khi có touch mới.
        self.style_touches = 0;
        // P11: math config đổi mới reset FSM math (giữ nguyên nếu chỉ đổi option khác).
        if self.opts.math != self.math.config {
            let was_enabled = self.math.config.enabled;
            let now_enabled = self.opts.math.enabled;
            self.math.set_config(self.opts.math.clone());
            // Tắt math (enabled true→false): dọn sạch mọi state armed (chord/HUD/
            // context) để pass-through 100% ngay lập tức, không để sót chord treo.
            if was_enabled && !now_enabled {
                self.math.reset_all();
            }
        }
        self.word.clear();
        if !keep_tail {
            self.record(Tail::Clear);
        }
        if !self.opts.style_learning_enabled {
            self.rejections.clear();
        } else if !self.opts.style_rejections.is_empty() {
            // RSI-5 Part 2: nạp lại cấu hình (ConfigReload) — chỉ THÊM cặp đã lưu mà bộ nhớ chưa có
            // (điểm cục bộ mới hơn giữ nguyên; tha thứ/bán rã cục bộ sẽ được lưu ở lượt drain sau).
            let opts = Arc::clone(&self.opts);
            self.rejections.absorb_persisted(&opts.style_rejections);
        }
        self.invalidate_ghost_cache();
    }

    /// RSI-5: nạp bảng phạt từ chối đã lưu vào engine (G8: tự lọc mục sai quy tắc).
    pub fn set_rejections(&mut self, items: &[(String, String, u16)]) {
        self.rejections = post::rejection::RejectionTable::from_persisted(items);
        self.invalidate_ghost_cache();
    }

    /// RSI-5: builder tiện lợi để nạp sẵn bảng phạt khi khởi tạo `Engine`.
    pub fn with_rejections(mut self, items: &[(String, String, u16)]) -> Self {
        self.set_rejections(items);
        self
    }

    /// RSI-5: ảnh chụp tất định các mục phạt còn hiệu lực để host lưu cấu hình cục bộ.
    pub fn rejection_snapshot(&self) -> Vec<(String, String, u16)> {
        self.rejections.snapshot()
    }

    /// RSI-5: bộ đếm quan sát phạt từ chối (G8 — chỉ counter, không nội dung phím/từ).
    pub fn rejection_stats(&self) -> RejectionStats {
        self.rejections.stats()
    }

    pub fn options(&self) -> &EngineOptions {
        &self.opts
    }

    /// OP-007b · R2-139 (chủ repo: "bôi đen văn bản ở bảng mã khác chuyển về Telex
    /// hoặc mode đang chạy", "mở file lên nhưng chữ bị biến thành ký tự lạ") —
    /// chuyển đổi THÔNG MINH một vùng bôi đen, theo thứ tự:
    ///
    /// 1. chữ lạ do app đọc nhầm UTF-8 theo cp1252/cp1258 → khôi phục
    ///    (`repair_mojibake`);
    /// 2. bảng mã cũ (TCVN3/ABC, VNI-Windows, Unicode tổ hợp — `detect`) → giải mã;
    /// 3. kết quả xuất sang **bảng mã TextVN đang dùng** (`output_charset`);
    /// 4. không có gì ở 1–3 ⇒ các từ **thuần ASCII** được gõ lại theo kiểu gõ
    ///    đang dùng (`tooi ddi hocj` → `tôi đi học` — gõ nhầm chế độ E); từ đã có
    ///    dấu giữ nguyên.
    ///
    /// `None` = không đổi gì (caller không ghi document). Không đổi trạng thái
    /// engine thật (gõ lại chạy trên engine riêng).
    pub fn convert_selection(&self, text: &[char]) -> Option<Vec<char>> {
        let unicode = repair_mojibake(text).or_else(|| match detect(text) {
            Charset::UnicodePrecomposed => None,
            from => Some(transcode(
                text,
                from,
                Charset::UnicodePrecomposed,
                TextCase::AsIs,
            )),
        });
        let encoded = self.emit(unicode.as_deref().unwrap_or(text));
        if encoded != text {
            return Some(encoded);
        }
        let retyped = self.retype_ascii_words(text);
        (retyped != text).then_some(retyped)
    }

    /// Gõ lại từng cụm thuần ASCII (ngăn bởi khoảng trắng) qua một engine mới cùng
    /// kiểu gõ/bảng mã/kiểu dấu — kết quả y như người dùng gõ cụm đó ở chế độ V.
    /// Tắt gõ tắt/emoji/tự viết hoa/hoàn tất bằng Space: chỉ chuyển phím, không
    /// thêm chữ.
    fn retype_ascii_words(&self, text: &[char]) -> Vec<char> {
        let mut opts = EngineOptions::clone(&self.opts);
        opts.enabled = true;
        opts.macros.clear();
        opts.emoji.clear();
        opts.auto_capitalize = false;
        opts.suggest_space_complete = false;
        // Gõ lại không dự đoán, không học: bỏ hồ sơ cá nhân khỏi bản sao (mỗi cụm một engine).
        opts.style_learning_enabled = false;
        opts.style_words.clear();
        opts.style_corrections.clear();
        let mut out = Vec::with_capacity(text.len());
        let mut i = 0;
        while i < text.len() {
            if text[i].is_whitespace() {
                out.push(text[i]);
                i += 1;
                continue;
            }
            let start = i;
            while i < text.len() && !text[i].is_whitespace() {
                i += 1;
            }
            let chunk = &text[start..i];
            if chunk.iter().all(|c| c.is_ascii_graphic()) {
                out.extend(retype_chunk(&opts, chunk));
            } else {
                out.extend_from_slice(chunk);
            }
        }
        out
    }

    pub fn set_context(&mut self, ctx: Context) {
        // P11: app đổi → profile math mới + reset FSM (zero stuck-chord khi chuyển app).
        if ctx.app_id != self.ctx.app_id {
            self.math_profile = if ctx.app_id.is_empty() {
                textvn_math::AppProfile::unknown()
            } else {
                textvn_math::app_bridge::AppProfile::new(&ctx.app_id, "", "")
            };
            self.math.reset_all();
        }
        self.ctx = ctx;
        self.invalidate_ghost_cache();
    }

    pub fn context(&self) -> &Context {
        &self.ctx
    }

    /// Ô mật khẩu: cờ `secure` HOẶC role `secure` (adapter quên một trong hai vẫn an toàn — S3).
    fn secure(&self) -> bool {
        self.ctx.secure || self.ctx.field_role == strategy::IME_FIELD_SECURE
    }

    /// `ime_reset` — xóa trạng thái từ (focus change). Không đụng buffer của app.
    pub fn reset(&mut self) {
        // Đổi focus/click sau khi nhận ứng viên = giữ ứng viên đó.
        self.settle_predict(true);
        self.bracket_word = None;
        self.word.clear();
        self.math.reset_all();
        self.record(Tail::Clear);
        self.apply_pending_options();
        self.invalidate_ghost_cache();
    }

    /// LOOP-3: thống kê hit/miss/shift/invalidation của cache chữ mờ (G8 — chỉ counter).
    pub fn ghost_cache_stats(&self) -> GhostCacheStats {
        self.ghost_cache.0.borrow().stats
    }

    /// LOOP-3 (internal test/bench helper): tính chữ mờ không đọc/ghi `ghost_cache`.
    #[doc(hidden)]
    pub fn peek_completion_uncached(&self) -> Option<String> {
        if !self.opts.suggest_vn_complete {
            return None;
        }
        self.compute_peek_completion().0
    }

    /// PRED-1 (cho `xtask gen-predict-confidence` / `textvn-core` test): trả `(ghost, score)`
    /// trước khi cắt theo `PREDICT_MIN_CONFIDENCE` — cùng nguồn sự thật với `peek_completion`.
    #[doc(hidden)]
    pub fn peek_completion_with_score(&self) -> Option<(String, u16)> {
        if !self.opts.suggest_vn_complete {
            return None;
        }
        let (ghost, _, _, score) = self.compute_peek_candidate();
        ghost.map(|g| (g, score))
    }

    /// PRED-1: trả đầy đủ `(ghost, Option<GhostConfidenceInput>, score)` cho phân tích trên `corpus/dev/`.
    #[doc(hidden)]
    pub fn peek_confidence_debug(
        &self,
    ) -> Option<(String, Option<post::predict::GhostConfidenceInput>, u16)> {
        if !self.opts.suggest_vn_complete {
            return None;
        }
        let (ghost, _, _, score, input) = self.compute_peek_candidate_full();
        ghost.map(|g| (g, input, score))
    }

    fn invalidate_ghost_cache(&self) {
        let mut c = self.ghost_cache.0.borrow_mut();
        if c.valid {
            c.valid = false;
            c.ghost = None;
            c.source = GhostSource::Unshiftable;
            c.shown = None;
            c.stats.invalidations = c.stats.invalidations.saturating_add(1);
        } else {
            c.shown = None;
        }
    }

    fn preview_math_outcome(
        &self,
        action: MathActionKind,
        boundary: Option<char>,
    ) -> Option<Option<String>> {
        match action {
            MathActionKind::PassThrough => None,
            MathActionKind::Consume => Some(None),
            MathActionKind::Emit { text, .. } => {
                let mut t = text;
                if let Some(b) = boundary {
                    if b == ' ' {
                        if !t.ends_with(' ') {
                            t.push(' ');
                        }
                    } else if b != '\t' && b != '=' {
                        t.push(b);
                    }
                }
                let unicode: Vec<char> = t.chars().collect();
                if unicode.is_empty() || unicode.len() > MAX_TEXT {
                    return None;
                }
                if self.glyph_count(&unicode) > MAX_TEXT {
                    return None;
                }
                Some(None)
            }
            MathActionKind::ReplaceBuffer {
                delete_chars,
                mut text,
                ..
            } => {
                if let Some(b) = boundary {
                    if b == ' ' {
                        if !text.ends_with(' ') {
                            text.push(' ');
                        }
                    } else if b != '\t' && b != '=' {
                        text.push(b);
                    }
                }
                let unicode: Vec<char> = text.chars().collect();
                if unicode.is_empty() || unicode.len() > MAX_TEXT {
                    return None;
                }
                if self.glyph_count(&unicode) > MAX_TEXT {
                    return None;
                }
                if delete_chars > 0 {
                    Some(appended_part(&self.recent, delete_chars as u16, &unicode))
                } else {
                    Some(None)
                }
            }
        }
    }

    /// LOOP-4: chạy thử riêng `MathEngine` (nhẹ, không `Engine::clone`) cho phím `Tab`.
    /// `None` = math không xử lý (đi tiếp sang macro/prediction);
    /// `Some(ghost)` = math đã nuốt phím (`ghost = None` nếu Pass/Commit, `Some` nếu Replace nối tiếp).
    fn peek_math_tab(&self, k: &KeyEvent) -> Option<Option<String>> {
        if !self.opts.math.enabled || !k.key_down || self.secure() {
            return None;
        }
        let c = k.printable()?;
        let guard = textvn_math::AppGuard {
            is_mathtype: self.math_profile.is_mathtype,
            is_word_equation: self.math_profile.is_word_equation,
            altgr_blocked: false,
        };
        let non_caps_mods = k.mods & !keymap::MOD_CAPS;
        let is_altgr = non_caps_mods == (keymap::MOD_CTRL | keymap::MOD_ALT)
            || non_caps_mods == (keymap::MOD_CTRL | keymap::MOD_ALT | keymap::MOD_SHIFT);
        let plain = non_caps_mods
            & (keymap::MOD_CTRL | keymap::MOD_ALT | keymap::MOD_SUPER | keymap::MOD_META)
            == 0;
        let mut m = self.math.clone();
        let eff_mode = self.math_effective_mode();
        if is_altgr {
            if self.opts.math.altgr_enabled && !guard.blocks_chords() {
                if let Some(action) = textvn_math::chords::altgr_chord(c.to_ascii_lowercase()) {
                    return self.preview_math_outcome(action, None);
                }
            }
            return None;
        }
        if !plain {
            return None;
        }
        if m.chord_fsm.mode() != eff_mode {
            m.chord_fsm.set_mode_keep_state(eff_mode);
        }
        if m.context_fsm.in_text_span() {
            return None;
        }
        let was_in_math = m.context_fsm.in_math();
        if let Some(action) = m.process_char(c, 0, &guard) {
            return self.preview_math_outcome(action, None);
        }
        if Self::is_math_boundary(c) {
            if let Some(action) = m.process_boundary(c, eff_mode, &guard) {
                return self.preview_math_outcome(action, Some(c));
            }
        }
        m.context_fsm.feed_text_char(c);
        if m.context_fsm.in_text_span() {
            return Some(None);
        }
        let exited_math = was_in_math && !m.context_fsm.in_math();
        if exited_math || m.context_fsm.vietnamese_suspended() || m.word_is_command() {
            return Some(None);
        }
        None
    }

    /// PRED-1: cho phép `xtask gen-predict-confidence` quét ngưỡng trên tập dev qua đúng luật `Tab == peek`.
    #[doc(hidden)]
    pub fn set_predict_min_confidence_override(&mut self, min: u16) {
        self.predict_min_confidence = min;
        self.invalidate_ghost_cache();
    }

    fn compute_peek_completion(&self) -> (Option<String>, GhostSource, Option<(String, String)>) {
        let (ghost, source, shown, score) = self.compute_peek_candidate();
        if score >= self.predict_min_confidence {
            (ghost, source, shown)
        } else {
            (None, GhostSource::Unshiftable, None)
        }
    }

    fn compute_peek_candidate(
        &self,
    ) -> (Option<String>, GhostSource, Option<(String, String)>, u16) {
        let (g, s, sh, sc, _) = self.compute_peek_candidate_full();
        (g, s, sh, sc)
    }

    fn confidence_for_next_phrase(
        &self,
        plan: &NextPhrasePlan,
        ghost: &str,
        is_chained: bool,
        vi_on: bool,
    ) -> (u16, post::predict::GhostConfidenceInput, String) {
        let cand_lower = plan.candidates[0].to_lowercase();
        let penalty = self
            .rejections
            .penalty_for(&plan.reject_context, &cand_lower);
        let input = post::predict::GhostConfidenceInput {
            kind: if plan.key_words >= 2 {
                post::predict::GhostKind::PhraseMultiWord
            } else {
                post::predict::GhostKind::PhraseOneWord
            },
            typed_chars: plan.last_word.chars().count(),
            suffix_chars: ghost.chars().count(),
            suffix_starts_with_space: ghost.starts_with(' '),
            suffix_is_ascii: ghost.is_ascii(),
            suffix_words: ghost.split_whitespace().count(),
            has_diacritic: !plan.last_word.is_ascii(),
            typed_is_valid_vn_syllable: false,
            typed_is_complete_en_word: false,
            candidate_count: plan.candidates.len(),
            personal_count: plan.personal_count,
            winner_weight: plan.winner_weight,
            second_weight: 0,
            key_words: plan.key_words,
            is_chained,
            vi_on,
            en_context: false,
            at_word_boundary: self.sentence.last().is_some_and(|c| c.is_whitespace()),
            rejection_penalty: penalty,
        };
        let score = post::predict::ghost_confidence_score(&input);
        (score, input, cand_lower)
    }

    fn confidence_for_vn_complete(
        &self,
        plan: &VnCompletePlan,
        ghost: &str,
        vi_on: bool,
    ) -> (u16, post::predict::GhostConfidenceInput, String) {
        let cand_lower = plan.completion.to_lowercase();
        let penalty = self
            .rejections
            .penalty_for(&plan.reject_context, &cand_lower);
        let kind = if plan.personal_count >= post::predict::PERSONAL_STRONG_MIN_COUNT {
            post::predict::GhostKind::VnPersonalStrong
        } else if plan.personal_count == 1 {
            post::predict::GhostKind::VnPersonalWeak
        } else {
            post::predict::GhostKind::VnStaticPrefix
        };
        let input = post::predict::GhostConfidenceInput {
            kind,
            typed_chars: plan.typed_char_len,
            suffix_chars: ghost.chars().count(),
            suffix_starts_with_space: ghost.starts_with(' '),
            suffix_is_ascii: ghost.is_ascii(),
            suffix_words: ghost.split_whitespace().count(),
            has_diacritic: !plan.reject_context.is_ascii(),
            typed_is_valid_vn_syllable: validate::is_valid_word(&self.word.display),
            typed_is_complete_en_word: false,
            candidate_count: plan.all_candidates.len(),
            personal_count: plan.personal_count,
            winner_weight: plan.winner_weight,
            second_weight: plan.second_weight,
            key_words: 1,
            is_chained: false,
            vi_on,
            en_context: plan.en_context,
            at_word_boundary: false,
            rejection_penalty: penalty,
        };
        let score = post::predict::ghost_confidence_score(&input);
        (score, input, cand_lower)
    }

    fn confidence_for_en_complete(
        &self,
        plan: &EnCompletePlan,
        ghost: &str,
        vi_on: bool,
    ) -> (u16, post::predict::GhostConfidenceInput, String) {
        let cand_lower = plan.completion.to_lowercase();
        let penalty = self
            .rejections
            .penalty_for(&plan.reject_context, &cand_lower);
        let input = post::predict::GhostConfidenceInput {
            kind: post::predict::GhostKind::EnPrefix,
            typed_chars: plan.typed.chars().count(),
            suffix_chars: ghost.chars().count(),
            suffix_starts_with_space: ghost.starts_with(' '),
            suffix_is_ascii: ghost.is_ascii(),
            suffix_words: ghost.split_whitespace().count(),
            has_diacritic: false,
            typed_is_valid_vn_syllable: false,
            typed_is_complete_en_word: plan.typed_is_complete_en_word,
            candidate_count: plan.candidates.len(),
            personal_count: plan.personal_count,
            winner_weight: plan.winner_weight,
            second_weight: plan.second_weight,
            key_words: 1,
            is_chained: false,
            vi_on,
            en_context: plan.en_context,
            at_word_boundary: false,
            rejection_penalty: penalty,
        };
        let score = post::predict::ghost_confidence_score(&input);
        (score, input, cand_lower)
    }

    fn compute_peek_candidate_full(&self) -> PeekCandidateFull {
        let mut found = self.find_peek_candidate();
        // E250: từ hiện nguyên văn thay cho bản có dấu thì không vẽ chữ mờ, như trước khi có E250: ở đây gợi ý sai nhiều
        // hơn đúng (đo: 39 đúng, 67 sai). Tab vẫn hoàn tất được.
        if self.opts.enabled && self.word.literal {
            found.3 = 0;
        }
        found
    }

    fn find_peek_candidate(&self) -> PeekCandidateFull {
        let tab = KeyEvent {
            vk: keymap::vk::TAB,
            ch: '\t' as u32,
            key_down: true,
            ..KeyEvent::default()
        };
        if self.opts.math.enabled {
            if let Some(ghost) = self.peek_math_tab(&tab) {
                return (ghost, GhostSource::Unshiftable, None, 1000, None);
            }
        }
        let strategy = self.strategy();
        let vi_on = self.opts.enabled && self.ctx.enabled;
        let passthrough_only = self.prediction_blocked();
        let word_cleared = strategy == Strategy::Passthrough;
        let track_ignore = self.style_enabled_for_learning();

        let mut cached_pm: Option<Option<NextPhraseMatches>> = None;
        let has_two_words = self.sentence_has_two_words();
        let format_pm = |cache: &mut Option<Option<NextPhraseMatches>>, min_kw: usize| {
            if min_kw >= 2 && !has_two_words {
                return None;
            }
            cache
                .get_or_insert_with(|| {
                    self.resolve_next_phrase_matches(vi_on, word_cleared, PhraseAsk::Peek)
                })
                .as_ref()
                .and_then(|pm| self.format_next_phrase(pm, min_kw, word_cleared))
        };

        // Bước A: đang mở vòng dự đoán (`last_predict`) — thử chain R2-173 trước, rồi duyệt vòng.
        if self.last_predict.is_some() {
            if let Some((del, insert, _)) = self.resolve_macro(&tab, strategy, vi_on) {
                if let Some(ghost) = appended_part(&self.recent, del as u16, &insert) {
                    return (Some(ghost), GhostSource::Unshiftable, None, 1000, None);
                }
            }
            if !passthrough_only {
                let chained = format_pm(&mut cached_pm, 2).or_else(|| {
                    if self.opts.style_words.is_empty() {
                        return None;
                    }
                    let p = format_pm(&mut cached_pm, 1)?;
                    if p.personal_count == 0 {
                        return None;
                    }
                    let ghost = appended_part(&self.recent, p.delete, &p.out)?;
                    let (score, _, _) = self.confidence_for_next_phrase(&p, &ghost, true, vi_on);
                    (score >= self.predict_min_confidence).then_some(p)
                });
                if let Some(plan) = chained {
                    if let Some(ghost) = appended_part(&self.recent, plan.delete, &plan.out) {
                        let (score, input, cand_lower) =
                            self.confidence_for_next_phrase(&plan, &ghost, true, vi_on);
                        let shown = track_ignore.then(|| (plan.reject_context.clone(), cand_lower));
                        return (
                            Some(ghost),
                            GhostSource::Unshiftable,
                            shown,
                            score,
                            Some(input),
                        );
                    }
                }
                if let Some(cycle) = self.resolve_cycle_predict() {
                    return (
                        appended_part(&self.recent, cycle.delete, &cycle.out),
                        GhostSource::Unshiftable,
                        None,
                        1000,
                        None,
                    );
                }
            }
        }

        // Bước B: gõ tắt / emoji / shorthand.
        if let Some((del, insert, _)) = self.resolve_macro(&tab, strategy, vi_on) {
            return (
                appended_part(&self.recent, del as u16, &insert),
                GhostSource::Unshiftable,
                None,
                1000,
                None,
            );
        }

        // Bước C: đường dự đoán thuần (`&self`, 0 `Engine::clone`).
        if passthrough_only {
            return (None, GhostSource::Unshiftable, None, 0, None);
        }
        if let Some(plan) = format_pm(&mut cached_pm, 2) {
            let ghost = appended_part(&self.recent, plan.delete, &plan.out);
            let Some(ghost) = ghost else {
                return (None, GhostSource::Unshiftable, None, 0, None);
            };
            let (score, input, cand_lower) =
                self.confidence_for_next_phrase(&plan, &ghost, false, vi_on);
            let shown = track_ignore.then_some((plan.reject_context, cand_lower));
            return (
                Some(ghost),
                GhostSource::Unshiftable,
                shown,
                score,
                Some(input),
            );
        }
        let ctx_prefix = self.resolve_context_prefix(&tab, vi_on);
        let ctx_personal = ctx_prefix
            .as_ref()
            .is_some_and(|(_, _, _, input, _)| input.personal_count >= 1);
        let vn_plan = if !ctx_personal && !word_cleared {
            self.resolve_vn_complete(&tab, vi_on, None)
        } else {
            None
        };
        let en_plan = if !ctx_personal && vn_plan.is_none() {
            self.resolve_english_complete(&tab, vi_on, None)
        } else {
            None
        };
        let has_personal_word = vn_plan.as_ref().is_some_and(|p| p.personal_count >= 1)
            || en_plan.as_ref().is_some_and(|p| p.personal_count >= 1);
        if ctx_personal || !has_personal_word {
            if let Some((plan, ghost, score, input, cand_lower)) = ctx_prefix {
                let shown = (track_ignore && plan.reject_context.chars().count() >= 3)
                    .then_some((plan.reject_context, cand_lower));
                return (
                    Some(ghost),
                    GhostSource::Unshiftable,
                    shown,
                    score,
                    Some(input),
                );
            }
        }
        if let Some(plan) = vn_plan {
            let Some(ghost) = appended_part(&self.recent, plan.delete, &plan.out) else {
                return (None, GhostSource::Unshiftable, None, 0, None);
            };
            let (score, input, cand_lower) = self.confidence_for_vn_complete(&plan, &ghost, vi_on);
            let mut source = plan.ghost_source;
            if !self.rejections.is_empty()
                && self.rejections.has_any_penalty_for_candidate(&cand_lower)
            {
                source = GhostSource::Unshiftable;
            }
            let shown = (track_ignore && plan.reject_context.chars().count() >= 3)
                .then_some((plan.reject_context, cand_lower));
            return (Some(ghost), source, shown, score, Some(input));
        }
        if let Some(plan) = en_plan {
            let Some(ghost) = appended_part(&self.recent, plan.delete, &plan.out) else {
                return (None, GhostSource::Unshiftable, None, 0, None);
            };
            let (score, input, cand_lower) = self.confidence_for_en_complete(&plan, &ghost, vi_on);
            let mut source = plan.ghost_source;
            if !self.rejections.is_empty()
                && self.rejections.has_any_penalty_for_candidate(&cand_lower)
            {
                source = GhostSource::Unshiftable;
            }
            let shown = (track_ignore && plan.reject_context.chars().count() >= 3)
                .then_some((plan.reject_context, cand_lower));
            return (Some(ghost), source, shown, score, Some(input));
        }
        if let Some(plan) = format_pm(&mut cached_pm, 1) {
            let Some(ghost) = appended_part(&self.recent, plan.delete, &plan.out) else {
                return (None, GhostSource::Unshiftable, None, 0, None);
            };
            let (score, input, cand_lower) =
                self.confidence_for_next_phrase(&plan, &ghost, false, vi_on);
            let shown = (track_ignore && plan.reject_context.chars().count() >= 4)
                .then_some((plan.reject_context, cand_lower));
            return (
                Some(ghost),
                GhostSource::Unshiftable,
                shown,
                score,
                Some(input),
            );
        }
        (None, GhostSource::Unshiftable, None, 0, None)
    }

    /// EMOJI-5: gợi ý emoji HIỂN THỊ THÊM khi từ đang gõ là prefix của từ khoá emoji.
    /// KHÔNG đè chữ mờ dự đoán từ (`peek_completion` không đổi) — adapter hiển thị glyph
    /// này bên cạnh chữ mờ chính. Trả `None` khi secure / passthrough / terminal /
    /// math span / đang duyệt vòng dự đoán / từ < 2 ký tự.
    pub fn emoji_ghost_hint(&self) -> Option<&'static str> {
        if self.secure()
            || self.last_predict.is_some()
            || self.ctx.hint == strategy::IME_STRATEGY_PASSTHROUGH
            || self.ctx.field_role == strategy::IME_FIELD_TERMINAL
            || self.math.context_fsm.vietnamese_suspended()
        {
            return None;
        }
        self.emoji_ghost_hint_inner()
    }

    /// EMOJI-5b/CHAN-1: thử lần lượt từ RAW (phím thật — "fire" không thành "fỉe"),
    /// rồi chữ ĐANG HIỂN THỊ đã fold (gõ Telex "cuowif" hiển thị "cười" ⇒ fold "cuoi"),
    /// rồi đuôi `recent`. Trả glyph đầu tiên khớp — không cấp phát (dùng &[char]).
    fn emoji_ghost_hint_inner(&self) -> Option<&'static str> {
        // CHAN-1: thử cả raw (phím thật) lẫn display (đã fold) rồi tới recent.
        if self.word.active && !self.word.raw.is_empty() {
            if let Some(g) = post::emoji_catalog::emoji_ghost_for_chars(&self.word.raw) {
                return Some(g);
            }
            if !self.word.display.is_empty() {
                if let Some(g) = post::emoji_catalog::emoji_ghost_for_chars(&self.word.display) {
                    return Some(g);
                }
            }
        }
        self.recent_tail_word_hint()
    }

    /// Chỉ đọc `recent` (ổn định giữa các lần compute — cache == uncached, LOOP-3/4).
    fn recent_tail_word_hint(&self) -> Option<&'static str> {
        let mut end = self.recent.len();
        while end > 0 && self.recent[end - 1].is_ascii_alphanumeric() {
            end -= 1;
        }
        post::emoji_catalog::emoji_ghost_for_chars(&self.recent[end..])
    }

    /// LOOP-4/5: đọc chữ mờ qua callback `Option<&str>` — 0 cấp phát chuỗi khi cache hit.
    pub fn peek_completion_with<R>(&self, f: impl FnOnce(Option<&str>) -> R) -> R {
        if !self.opts.suggest_vn_complete {
            return f(None);
        }
        {
            let mut c = self.ghost_cache.0.borrow_mut();
            if c.valid {
                c.stats.hits = c.stats.hits.saturating_add(1);
                let g = c.ghost.as_deref();
                return f(g);
            }
        }
        let (ghost, source, shown) = self.compute_peek_completion();
        let mut c = self.ghost_cache.0.borrow_mut();
        c.valid = true;
        c.ghost = ghost;
        c.source = if c.ghost.is_some() {
            source
        } else {
            GhostSource::Unshiftable
        };
        c.shown = shown;
        c.stats.misses = c.stats.misses.saturating_add(1);
        let g = c.ghost.as_deref();
        f(g)
    }

    /// `ime_peek_completion` (P6-11 · R2-134, chủ repo: "chữ mờ gợi ý sẵn") —
    /// phần chữ mà Tab **sẽ** nối thêm ngay sau con trỏ, để adapter vẽ mờ (ghost
    /// text) trước khi người dùng nhấn. Chạy thử thuần `&self` (LOOP-4: 0 `Engine::clone()`,
    /// giữ nguyên trạng thái thật + cache chữ mờ liên tục LOOP-3).
    /// `None` khi dự đoán tắt, Tab không khớp gì, hoặc kết quả không phải nối
    /// thêm thuần (Tab đổi chữ đã gõ — duyệt vòng, khôi phục tiếng Anh) ⇒ không vẽ.
    pub fn peek_completion(&self) -> Option<String> {
        self.peek_completion_with(|s| s.map(str::to_owned))
    }

    /// R2-173 — **gợi ý nối tiếp gợi ý** (chủ repo: "dùng text prediction xong thì gợi ý
    /// sau đó cũng bị tắt"). Ngay sau khi nhận một gợi ý bằng Tab, engine ở vòng duyệt
    /// ứng viên nên Tab kế tiếp từng luôn ĐỔI ứng viên — chữ mờ (`peek_completion` = "Tab
    /// sẽ làm gì") vì thế tắt hẳn. Giờ: nếu sau chữ vừa nhận còn CỤM NỐI TIẾP thì chữ mờ
    /// hiện cụm đó và Tab nhận nó (chuỗi gợi ý như Copilot); không còn cụm nối tiếp thì
    /// Tab vẫn duyệt vòng như cũ, Ctrl+Space luôn duyệt vòng. Luật duy nhất: **Tab chèn
    /// đúng chữ mờ đang thấy**.
    ///
    /// Giải thuật thuần (0 `Engine::clone` — LOOP-4): chỉ nhận khi kết quả là NỐI THÊM
    /// thuần sau con trỏ — không bao giờ xoá chữ người dùng; khi khớp thì mới chốt
    /// `last_predict` (accept) và áp dụng cụm nối tiếp (cùng Dream RSI — G19).
    fn try_chain_after_accept(&mut self, k: &KeyEvent) -> Option<Outcome> {
        if self.last_predict.is_none()
            || !k.key_down
            || k.is_injected
            || k.vk != keymap::vk::TAB
            || k.mods & !keymap::MOD_CAPS != 0
        {
            return None;
        }
        // Chỉ cụm nối tiếp khoá ≥ 2 từ ("phát triển" → "phần mềm", "khách hàng" → "tiềm
        // năng"): khoá 1 từ quá yếu để tự nối (đo thật: "customer"+Tab đã khôi phục từ, Tab
        // kế từng ra "customer service" bằng duyệt vòng — khoá 1 từ lại ra một câu dài lạc
        // đề). Không khớp → Tab duyệt vòng như cũ.
        if self.opts.math.enabled {
            match self.peek_math_tab(k) {
                Some(Some(_)) => {
                    self.em_dash_tentative = std::mem::take(&mut self.em_dash_next);
                    self.settle_predict(true);
                    self.ctrl_tap_armed = false;
                    return self.math_key(k);
                }
                Some(None) => return None,
                None => {}
            }
        }
        let strategy = self.strategy();
        let vi_on = self.opts.enabled && self.ctx.enabled;
        let passthrough_only = self.prediction_blocked();
        let word_cleared = strategy == Strategy::Passthrough;

        if let Some((len, insert, unicode)) = self.resolve_macro(k, strategy, vi_on) {
            appended_part(&self.recent, len as u16, &insert)?;
            self.em_dash_tentative = std::mem::take(&mut self.em_dash_next);
            self.settle_predict(true);
            self.ctrl_tap_armed = false;
            self.dream_rsi.keys_typed = self.dream_rsi.keys_typed.saturating_add(1);
            return Some(self.apply_macro_plan(len, insert, unicode));
        }

        if passthrough_only || (!self.sentence_has_two_words() && self.opts.style_words.is_empty())
        {
            return None;
        }
        let pm = self.resolve_next_phrase_matches(vi_on, word_cleared, PhraseAsk::Tab)?;
        let plan = if self.sentence_has_two_words() {
            self.format_next_phrase(&pm, 2, word_cleared)
        } else {
            None
        }
        .or_else(|| {
            if self.opts.style_words.is_empty() {
                return None;
            }
            let p = self.format_next_phrase(&pm, 1, word_cleared)?;
            if p.personal_count == 0 {
                return None;
            }
            let ghost = appended_part(&self.recent, p.delete, &p.out)?;
            let (score, _, _) = self.confidence_for_next_phrase(&p, &ghost, true, vi_on);
            (score >= self.predict_min_confidence).then_some(p)
        })?;
        appended_part(&self.recent, plan.delete, &plan.out)?;
        self.em_dash_tentative = std::mem::take(&mut self.em_dash_next);
        self.settle_predict(true);
        self.ctrl_tap_armed = false;
        self.dream_rsi.keys_typed = self.dream_rsi.keys_typed.saturating_add(1);
        if word_cleared && !self.word.is_empty() {
            self.word.clear();
        }
        Some(self.apply_next_phrase_plan(plan))
    }

    /// E227: chữ thật trước con trỏ có còn khớp câu đang nhớ không ([`post::context_match`]). `false` = con trỏ đã
    /// dời mà không có phím nào (bấm chuột), session phải quên câu.
    #[must_use]
    pub fn context_matches(&self, before: &str, text_after: bool) -> bool {
        post::context_match::context_matches(&self.recent, before, text_after)
    }

    /// E227: engine có đang nhớ chữ nào trước con trỏ không.
    #[must_use]
    pub fn has_context(&self) -> bool {
        !self.recent.is_empty()
    }

    /// `ime_reset_with_tail` (R2-131) — reset rồi ghi nhận `unicode_tail` là đuôi
    /// document ngay trước con trỏ. Adapter gọi sau khi trợ lý sửa câu (nút "Sửa
    /// tất cả", phím tắt): document giờ chứa câu ĐÃ sửa — nạp lại để lần dự đoán
    /// kế tiếp còn ngữ cảnh ("sửa hết rồi dự đoán" bằng cùng một phím) và lượt
    /// kiểm tra sau không thấy câu cũ. Không mở từ mới (từ đã chốt).
    pub fn reset_with_tail(&mut self, unicode_tail: &str) {
        self.reset();
        // R2-171 (fcitx5-lotus#597): tail đúng bằng "\n" = "con trỏ ở ĐẦU DÒNG mới".
        // GtkTextView reset input context ngay khi chèn dòng mới; adapter Linux nhận ra reset
        // đó (tới trong vài trăm ms sau Enter, không đổi focus, không phím nào xen giữa) và
        // gọi `ime_reset_with_tail("\n")` để chữ đầu dòng vẫn được tự viết hoa. Reset khác
        // (click, đổi focus) vẫn dùng `ime_reset` — không đoán ngữ cảnh.
        if unicode_tail == "\n" {
            self.recent.push('\n');
            self.invalidate_ghost_cache();
            return;
        }
        let unicode: Vec<char> = unicode_tail.chars().collect();
        if unicode.is_empty() || unicode.iter().any(|c| c.is_control()) {
            self.invalidate_ghost_cache();
            return;
        }
        let glyph = self.emit(&unicode);
        self.record(Tail::Replace {
            delete: 0,
            glyph: &glyph,
            unicode: &unicode,
        });
        // P11: dựng lại ngữ cảnh math từ đuôi document ($...$ / \text{...} —
        // chỉ 256 ký tự cuối, bounded, zero-alloc FSM).
        if self.opts.math.enabled {
            let start = unicode.len().saturating_sub(256);
            let tail: String = unicode[start..].iter().collect();
            self.math.context_fsm.feed_text(&tail);
        }
        self.invalidate_ghost_cache();
    }

    /// Ghi nhận thay đổi đuôi document vào **cả hai** buffer (`recent` glyph +
    /// `sentence` Unicode) — chỗ **duy nhất** được sửa chúng (P4-2a · ADR-013).
    ///
    /// - `recent`: đếm trên **glyph** (đúng thứ app nhận) — giữ nguyên semantics của
    ///   `recent_replace` cũ, không đổi hành vi gõ.
    /// - `sentence`: đếm trên **char Unicode** (bộ trợ lý ngữ pháp đọc câu này).
    ///
    /// Hai buffer **tách bạch**: 1 chữ có thể là 2 glyph (VNI Windows / Unicode tổ hợp)
    /// nên số ký tự xoá của `sentence` không suy ra được từ số glyph của `recent`
    /// → giữ chiều rộng từng ký tự trong `sentence_widths`.
    /// EMOJI-2: nếu đuôi `recent` khớp một emoticon ở ranh giới từ (ký tự ngay trước không
    /// phải chữ/số — chặn `a:D`, `12:30`) thì mở gợi ý. Rào: secure/terminal/passthrough/
    /// math span/đang duyệt vòng dự đoán. Mặc định CHỈ gợi ý, không tự thay.
    fn refresh_emoticon_suggest(&self) -> Option<EmoticonSuggest> {
        if self.secure()
            || self.ctx.hint == strategy::IME_STRATEGY_PASSTHROUGH
            || self.ctx.field_role == strategy::IME_FIELD_TERMINAL
            || self.math.context_fsm.vietnamese_suspended()
            || self.last_predict.is_some()
        {
            return None;
        }
        // Zero-alloc hot path + perf gate O(1): nếu ký tự CUỐI không phải là ký tự kết thúc
        // của bất kỳ emoticon nào thì return ngay — không duyệt bảng, không cấp phát.
        let recent: &[char] = &self.recent;
        if recent.len() < 2 {
            return None;
        }
        if !post::emoji_catalog::EMOTICON_END_CHARS.contains(&recent[recent.len() - 1]) {
            return None;
        }
        let &(emo, glyphs) = post::emoji_catalog::EMOTICONS.iter().find(|(e, _)| {
            let n = e.chars().count();
            !e.is_empty()
                && recent.len() >= n
                && recent[recent.len() - n..]
                    .iter()
                    .copied()
                    .zip(e.chars())
                    .all(|(a, b)| a == b)
        })?;
        let n = emo.chars().count();
        if recent.len() > n && recent[recent.len() - n - 1].is_alphanumeric() {
            return None;
        }
        if glyphs.is_empty() {
            return None;
        }
        // Copy thuần (16 byte) — không cấp phát, không làm Engine clone ở peek_completion đắt hơn.
        Some(EmoticonSuggest {
            len: n.min(u16::MAX as usize) as u16,
            text: emo,
            glyphs,
        })
    }

    /// EMOJI-2 pull model: tính gợi ý on-demand (adapter hỏi mới tính) — hot path `key()`
    /// không đụng gì. Gate O(1) bằng const fn `is_emoticon_end_char` (jump-table).
    #[inline]
    fn compute_emoticon_suggest(&self) -> Option<EmoticonSuggest> {
        if !self
            .recent
            .last()
            .is_some_and(|c| post::emoji_catalog::is_emoticon_end_char(*c))
        {
            return None;
        }
        self.refresh_emoticon_suggest()
    }

    /// EMOJI-2: danh sách glyph ứng viên đang gợi ý cho emoticon (adapter vẽ bảng native).
    pub fn emoticon_suggestions(&self) -> Option<&'static [&'static str]> {
        self.compute_emoticon_suggest().map(|s| s.glyphs)
    }

    /// EMOJI-2: số glyph của emoticon trong document (để thay thế khi chọn).
    pub fn emoticon_suggest_len(&self) -> u16 {
        self.compute_emoticon_suggest().map_or(0, |s| s.len)
    }

    /// EMOJI-2b: chuỗi emoticon đang khớp trong document (vd ":D"); `None` = không có gợi ý.
    pub fn emoticon_text(&self) -> Option<&'static str> {
        self.compute_emoticon_suggest().map(|s| s.text)
    }

    /// EMOJI-2: Tab/Enter chọn glyph đầu; phím số 1..=9 chọn glyph tương ứng — thay emoticon
    /// trong document bằng emoji (Replace). Phím khác ⇒ huỷ gợi ý, giữ nguyên chữ ASCII.
    /// EMOJI-2 (adapter-pick model, CHAN-1 review): adapter tự chặn Tab/số khi bảng gợi ý
    /// đang HIỆN rồi gọi hàm này để nhận `Outcome` thay emoticon bằng glyph thứ `idx`.
    /// Engine KHÔNG bao giờ tự chặn phím trong hot path — Tab/Enter/1-9 luôn đi thẳng.
    pub fn emoji_accept_suggestion(&mut self, idx: usize) -> Option<Outcome> {
        let sug = self.compute_emoticon_suggest()?;
        let &glyph = sug.glyphs.get(idx)?;
        let glyph_chars: Vec<char> = glyph.chars().collect();
        if glyph_chars.is_empty() || glyph_chars.len() > MAX_TEXT || sug.len == 0 {
            return None;
        }
        self.word.clear();
        // CHAN-1 (review EMOJI-2): phải xoá đúng `sug.len` glyph của emoticon khỏi
        // recent/sentence — nếu delete: 0 thì sau Backspace gợi ý ':D' quay lại, mirror lệch
        // (accept lần 2 xoá nhầm ký tự người dùng gõ thật).
        self.record(Tail::Replace {
            delete: sug.len as usize,
            glyph: &glyph_chars,
            unicode: &glyph_chars,
        });
        self.emoji_mru.record(glyph);
        self.learn_emoji_context(glyph);
        self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
        // G19/CHAN-3: đúng công thức §2 (đường accept mới #7):
        // chars_saved += emoticon.chars − glyph.chars (saturating, không max(1))
        self.dream_rsi.chars_saved = self
            .dream_rsi
            .chars_saved
            .saturating_add((sug.len as u64).saturating_sub(glyph_chars.len() as u64));
        Some(Outcome {
            action: Action::Replace {
                delete_count: sug.len,
                insert: glyph_chars,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        })
    }

    fn record(&mut self, edit: Tail<'_>) {
        match edit {
            Tail::Clear => {
                self.recent.clear();
                self.sentence.clear();
                self.sentence_widths.clear();
            }
            Tail::Pop => {
                // App xoá 1 glyph: `recent` bỏ 1 glyph, `sentence` bỏ 1 ký tự Unicode
                // (F66: 1 chữ 2 byte TCVN3/VNI = 1 glyph nhưng 1 ký tự Unicode).
                self.recent.pop();
                self.sentence.pop();
                self.sentence_widths.pop();
            }
            Tail::Replace {
                delete,
                glyph,
                unicode,
            } => {
                // --- buffer glyph (`recent`): giữ nguyên semantics cũ ---
                let keep = self.recent.len().saturating_sub(delete);
                self.recent.truncate(keep);
                self.recent.extend_from_slice(glyph);
                if self.recent.len() > RECENT_MAX {
                    let drop = self.recent.len() - RECENT_MAX;
                    self.recent.drain(..drop);
                }

                // --- buffer câu (`sentence`): đếm trên ký tự Unicode ---
                // Xoá `delete` glyph cuối: 1 ký tự Unicode có thể chiếm 2 glyph
                // → xoá đúng số ký tự Unicode tương ứng (không đồng nhất với glyph).
                let mut left = delete;
                while left > 0 {
                    match self.sentence_widths.pop() {
                        Some(w) => {
                            self.sentence.pop();
                            left = left.saturating_sub(usize::from(w));
                        }
                        None => break,
                    }
                }
                // Thêm phần mới: mỗi ký tự Unicode chiếm `w` glyph trong document.
                for &c in unicode {
                    // Document nhận đúng chuỗi Unicode (không encode) → 1 ký tự = 1 glyph;
                    // document nhận bản đã encode → độ rộng theo bảng mã (1–2 glyph/chữ).
                    let w = if glyph.len() == unicode.len() {
                        1
                    } else {
                        self.glyph_count(&[c]) as u8
                    };
                    self.sentence.push(c);
                    self.sentence_widths.push(w);
                }
                // Cap `SENTENCE_MAX` (D31): giữ phần đuôi (gần con trỏ nhất).
                if self.sentence.len() > SENTENCE_MAX {
                    let drop = self.sentence.len() - SENTENCE_MAX;
                    self.sentence.drain(..drop);
                    self.sentence_widths.drain(..drop);
                }
            }
        }
        // Bat bien: `sentence` va `sentence_widths` luon cung do dai (F75).
        debug_assert_eq!(self.sentence.len(), self.sentence_widths.len());
    }

    /// Số ký tự **glyph** (đã encode theo `output_charset`) của chuỗi Unicode.
    ///
    /// Adapter cần biết xoá bao nhiêu ký tự trong document khi áp dụng một gợi ý:
    /// trợ lý ngữ pháp trả **char Unicode**, app nhận **glyph** (D27 · ADR-013).
    pub fn glyph_len_of(&self, unicode: &[char]) -> usize {
        self.glyph_count(unicode)
    }

    /// Phần cuối buffer câu (Unicode), tối đa `max` ký tự — chỉ phục vụ vỡ câu.
    ///
    /// Không I/O, không log nội dung (Handbook S1–S4).
    pub fn sentence_tail(&self, max: usize) -> String {
        let start = self.sentence.len().saturating_sub(max);
        self.sentence[start..].iter().collect()
    }

    /// View tham chiếu đến phần cuối buffer câu (Unicode), tối đa `max` ký tự (Fassist-76).
    ///
    /// Không cấp phát heap (0-alloc), dùng làm nguồn câu cho các lần kiểm tra tức thì.
    pub fn sentence_tail_chars(&self, max: usize) -> &[char] {
        let start = self.sentence.len().saturating_sub(max);
        &self.sentence[start..]
    }

    /// Phần **Unicode** tương ứng với `glyph_len` ký tự **glyph** đầu của `unicode`.
    ///
    /// Bảng mã 2 ký tự/chữ (VNI Windows) → cắt theo glyph có thể rơi giữa một chữ:
    /// hàm này chỉ lấy chữ nào **vừa đủ** (`glyph_len` glyph), để buffer câu khớp
    /// đúng phần app đã nhận.
    fn unicode_prefix(&self, unicode: &[char], glyph_len: usize) -> Vec<char> {
        let mut out = Vec::new();
        let mut used = 0usize;
        for &c in unicode {
            let w = self.glyph_count(&[c]);
            if used + w > glyph_len {
                break;
            }
            out.push(c);
            used += w;
        }
        out
    }

    /// Ghi nhận một phím **PASS** (adapter tự chèn) vào đuôi text cho macro/emoji.
    ///
    /// Ô mật khẩu (`secure`) → **không** giữ tail nào (S3).
    fn note_pass(&mut self, k: &KeyEvent) {
        if self.secure() {
            return;
        }
        match k.vk {
            keymap::vk::BACK => {
                self.record(Tail::Pop);
            }
            keymap::vk::DELETE
            | keymap::vk::LEFT
            | keymap::vk::RIGHT
            | keymap::vk::UP
            | keymap::vk::DOWN => self.record(Tail::Clear),
            _ => match k.printable() {
                Some(c) if !c.is_control() || matches!(c, ' ' | '\n' | '\t') => {
                    self.record(Tail::Replace {
                        delete: 0,
                        glyph: &[c],
                        unicode: &[c],
                    });
                }
                Some(_) => {}
                // Home/End/PageUp/F-key…: con trỏ có thể đã nhảy — đuôi text engine nhớ
                // không còn nằm ngay trước con trỏ, gõ tắt sau đó sẽ xoá nhầm chỗ.
                None => self.record(Tail::Clear),
            },
        }
    }

    /// Resolve strategy hiện tại (P0-3 §3.1).
    pub fn strategy(&self) -> Strategy {
        strategy::resolve(strategy::ResolveInput {
            secure: self.secure(),
            enabled: self.opts.enabled && self.ctx.enabled,
            user_preset: None,
            system_preset: None,
            hint: self.ctx.hint,
            field_role: self.ctx.field_role,
            caps: self.ctx.caps,
        })
    }

    fn preedit(&self) -> Vec<char> {
        if self.word.active {
            self.emit_out(&self.word.display)
        } else {
            Vec::new()
        }
    }

    /// Chữ đi ra document theo bảng mã xuất. `word.owned`/`delete_count`/`recent` luôn
    /// đếm trên chuỗi này (một chữ Việt có thể là 2 ký tự ở VNI Windows/Unicode tổ hợp).
    /// LOOP-5c: số glyph `emit` sẽ cho (không dựng chuỗi, không lấy bộ đệm pool).
    fn glyph_count(&self, text: &[char]) -> usize {
        transform::charset::encoded_len(text, self.opts.output_charset)
    }

    fn emit(&self, text: &[char]) -> Vec<char> {
        transform::charset::encode(text, self.opts.output_charset)
    }

    /// LOOP-5c: như [`Self::emit`] nhưng vào bộ đệm pool — CHỈ cho `insert`/`preedit` của `Outcome` (người gọi trả qua
    /// `recycle`); chỗ dùng xong bỏ (chữ mờ, gợi ý, đếm) dùng `emit` để không rút cạn pool.
    fn emit_out(&self, text: &[char]) -> Vec<char> {
        let mut out = self.out_buf();
        transform::charset::encode_into(text, self.opts.output_charset, &mut out);
        out
    }

    /// LOOP-5: bộ đệm rỗng từ pool (hoặc mới nếu pool cạn).
    fn out_buf(&self) -> Vec<char> {
        self.out_pool
            .0
            .borrow_mut()
            .pop()
            .unwrap_or_else(|| Vec::with_capacity(OUT_BUF_CAP))
    }

    /// LOOP-5 (P0-8 §7): trả `Outcome` đã dùng xong để engine tái dùng bộ đệm `insert`/`preedit` — người gọi đường
    /// nóng (C ABI `ime_key`, `textvn-session`) gọi sau khi đã chép kết quả ⇒ phím biến đổi không cấp phát. Không gọi
    /// thì engine chỉ cấp phát như trước (không đổi hành vi).
    pub fn recycle(&self, out: Outcome) {
        let Outcome {
            action, preedit, ..
        } = out;
        self.recycle_buf(action.into_insert());
        self.recycle_buf(preedit);
    }

    /// Một bộ đệm về pool — chỉ giữ bộ đệm đủ lớn cho một từ (bộ đệm nhỏ từ đường hiếm sẽ phải nới ⇒ cấp phát lại).
    fn recycle_buf(&self, mut v: Vec<char>) {
        let mut pool = self.out_pool.0.borrow_mut();
        if v.capacity() >= OUT_BUF_CAP && pool.len() < OUT_POOL_MAX {
            v.clear();
            pool.push(v);
        }
    }

    fn fold_current_into(&mut self) {
        let mut out = std::mem::take(&mut self.fold_scratch);
        self.fold_keys_into(&self.word.raw, &mut out);
        self.word.literal = false;
        if self.word.raw.len() >= post::restore_en::EN_LIVE_MIN_CHARS
            && !self.word.not_english
            && !self.word.rebuilt
            && out != self.word.raw
        {
            self.word.not_english = !post::restore_en::is_en_word_prefix(&self.word.raw);
            self.word.literal =
                !self.word.not_english && self.shows_typed_english(&self.word.raw, &out);
        }
        if self.word.literal {
            out.clear();
            out.extend_from_slice(&self.word.raw);
        }
        self.fold_scratch = out;
    }

    /// E250: đang gõ dở một từ tiếng Anh và bản có dấu không thể là tiếng Việt (`microsoft` thành `micồt`) ⇒ hiện nguyên
    /// văn ngay, không đợi hết từ. Bản có dấu còn gõ tiếp thành âm tiết thật (`sôn` thành `sông`) thì giữ như đang gõ tiếng Việt. Hết từ thì đằng nào cũng trả lại nguyên văn; đợi thì người gõ tưởng sai và xoá lùi.
    fn shows_typed_english(&self, raw: &[char], folded: &[char]) -> bool {
        if !self.opts.auto_restore_english
            || folded == raw
            || !post::restore_en::is_en_word_prefix(raw)
            || !post::restore_en::should_restore(raw, folded, &self.opts.english_words)
            || post::predict::grows_into_vn_syllable(folded)
        {
            return false;
        }
        // Gõ đúp phím dấu để bỏ dấu (`starr` ra `star`): bản đã bỏ dấu là một từ thì giữ bản đó, trừ khi chính chuỗi gõ
        // cũng là một từ (`stress`).
        !(folded.iter().all(char::is_ascii)
            && self.is_typed_english_word(folded)
            && !self.is_typed_english_word(raw))
    }

    fn is_typed_english_word(&self, word: &[char]) -> bool {
        let mut buf = [0u8; 4 * MAX_TEXT];
        post::restore_en::is_english_lexicon_word(
            &chars_on_stack(word, &mut buf),
            &self.opts.english_words,
        )
    }

    /// E250: chữ còn lại sau Backspace là đúng phần đầu chuỗi phím đã gõ và chuỗi đó vẫn hiện như vậy ⇒ giữ phím thật thay
    /// vì dựng lại, để hết từ vẫn trả lại được tiếng Anh.
    fn keeps_typed_keys(&mut self, raw: &[char], target: &[char]) -> bool {
        self.word.not_english = false;
        if self.word.rebuilt || !raw.starts_with(target) {
            return false;
        }
        let mut out = std::mem::take(&mut self.fold_scratch);
        self.fold_keys_into(target, &mut out);
        let literal = self.shows_typed_english(target, &out);
        let same = literal || out == target;
        self.fold_scratch = out;
        self.word.literal = same && literal;
        same
    }

    /// Fold một chuỗi phím bất kỳ với đúng tuỳ chọn của từ đang gõ (kiểu gõ, kiểu dấu,
    /// đặt dấu tự do, Caps Lock, Quick Telex).
    fn fold_keys(&self, raw: &[char]) -> Vec<char> {
        let mut display = Vec::with_capacity(raw.len());
        self.fold_keys_into(raw, &mut display);
        display
    }

    /// Như [`Self::fold_keys`] nhưng ghi vào `out` (xoá trước) — một bản cho mọi đường fold (G22, LOOP-5).
    fn fold_keys_into(&self, raw: &[char], out: &mut Vec<char>) {
        method::fold_caps_into(
            raw,
            self.opts.method,
            self.opts.diacritic_style,
            self.opts.free_marking,
            self.word.caps_lock,
            out,
        );
        if self.opts.quick_telex && matches!(self.opts.method, Method::Telex | Method::SimpleTelex)
        {
            post::quick_telex::apply(out);
        }
    }

    fn fold_effective_keys(&self, raw: &[char]) -> method::FoldEffective {
        method::fold_effective_caps(
            raw,
            self.opts.method,
            self.opts.diacritic_style,
            self.opts.free_marking,
            self.word.caps_lock,
            self.opts.quick_telex,
        )
    }

    /// Chọn chuỗi phím gốc hiệu lực cho đường restore/định danh (E50/E60):
    /// ưu tiên `raw` nếu bản thân nó là từ EN đã biết; ngược lại luôn bỏ các vị trí hoàn tác
    /// chắc chắn (`unambiguous_drops`) và tìm tập con nhỏ nhất các vị trí hoàn tác mơ hồ
    /// (`s`/`f`/`r` sau nguyên âm) cần bỏ để khớp từ EN chuẩn (`Sirr`→`Sir`, `Tassk`→`Task`,
    /// `addrress`→`address`, `proffessional`→`professional`, `exxpress`→`express`), bảo vệ
    /// nguyên vẹn phụ âm đôi hợp lệ cuối từ.
    /// LOOP-5: không cần bỏ phím nào (đa số từ) ⇒ mượn `raw`, không cấp phát.
    fn choose_restore_source<'a>(&self, raw: &'a [char]) -> Cow<'a, [char]> {
        let eff = self.fold_effective_keys(raw);
        if eff.unambiguous_drops.is_empty()
            && eff.ambiguous_drops.is_empty()
            && eff.overwritten_tone_drops.is_empty()
        {
            return Cow::Borrowed(raw);
        }
        // LOOP-5b: tìm ứng viên trên stack (từ ≤ `MAX_WORD_KEYS` phím ⇒ cờ bỏ vừa `u64`, chuỗi ≤ 4 byte/ký tự).
        let mut raw_buf = [0u8; 4 * MAX_TEXT];
        let raw_s = chars_on_stack(raw, &mut raw_buf);
        if post::restore_en::is_english_lexicon_word(&raw_s, &self.opts.english_words) {
            return Cow::Borrowed(raw);
        }
        debug_assert!(raw.len() <= 64, "raw <= MAX_WORD_KEYS");
        let build = |amb_mask: usize, out: &mut [u8; 4 * MAX_TEXT]| -> (usize, u64) {
            let mut drop = 0u64;
            for &idx in &eff.unambiguous_drops {
                drop |= 1u64 << idx.min(63);
            }
            for (bit, &idx) in eff.ambiguous_drops.iter().enumerate() {
                if (amb_mask >> bit) & 1 != 0 {
                    drop |= 1u64 << idx.min(63);
                }
            }
            let mut len = 0;
            for (i, &c) in raw.iter().enumerate() {
                if drop & (1u64 << i.min(63)) == 0 {
                    len += c.encode_utf8(&mut out[len..]).len();
                }
            }
            (len, drop)
        };
        let kept = |drop: u64| -> Vec<char> {
            let mut v = self.out_buf();
            v.extend(
                raw.iter()
                    .enumerate()
                    .filter_map(|(i, &c)| (drop & (1u64 << i.min(63)) == 0).then_some(c)),
            );
            v
        };

        let amb_n = eff.ambiguous_drops.len().min(4);
        let max_mask = 1usize << amb_n;
        for target_drops in 0..=amb_n {
            for mask in 0..max_mask {
                if mask.count_ones() as usize != target_drops {
                    continue;
                }
                if eff.unambiguous_drops.is_empty() && mask == 0 {
                    continue;
                }
                let mut cand_buf = [0u8; 4 * MAX_TEXT];
                let (len, drop) = build(mask, &mut cand_buf);
                let cand_s = std::str::from_utf8(&cand_buf[..len]).unwrap_or("");
                if post::restore_en::is_real_english_word_for_undo(cand_s, &self.opts.english_words)
                {
                    return Cow::Owned(kept(drop));
                }
            }
        }

        if !eff.unambiguous_drops.is_empty() || !eff.overwritten_tone_drops.is_empty() {
            let mut drop_flags = vec![false; raw.len()];
            for &idx in &eff.unambiguous_drops {
                drop_flags[idx] = true;
            }
            for &idx in &eff.overwritten_tone_drops {
                drop_flags[idx] = true;
            }
            return Cow::Owned(
                raw.iter()
                    .enumerate()
                    .filter_map(|(i, &c)| (!drop_flags[i]).then_some(c))
                    .collect(),
            );
        }
        // E63: từ không nằm trong từ điển EN (`!is_english_lexicon_word(raw)`), dài >= 5
        // và kết thúc bằng một cặp hoàn tác `-rr` ở cuối từ (`Eulerr`→`Euler`, `Fourierr`→`Fourier`,
        // `Tensorr`→`Tensor`, `Shaderr`→`Shader`, `Solverr`→`Solver`, `compilerr`→`compiler`…)
        // — trong tiếng Anh hầu như không có từ >= 5 ký tự kết thúc bằng `-rr` ngoài các ngoại lệ
        // đã được bảo vệ phía trên (`whirr`, `stderr`).
        if raw.len() >= 5 && eff.ambiguous_drops.len() == 1 {
            let idx = eff.ambiguous_drops[0];
            if idx + 2 == raw.len() && raw[idx].eq_ignore_ascii_case(&'r') {
                return Cow::Owned(
                    raw.iter()
                        .enumerate()
                        .filter_map(|(i, &c)| (i != idx).then_some(c))
                        .collect(),
                );
            }
        }
        Cow::Borrowed(raw)
    }

    fn is_intentional_tone_strip(&self) -> bool {
        if !self.word.active {
            return false;
        }
        let eff = self.fold_effective_keys(&self.word.raw);
        if !eff.tone_strip_at_end {
            return false;
        }
        let raw_s: String = self.word.raw.iter().collect();
        !post::restore_en::is_english_lexicon_word(&raw_s, &self.opts.english_words)
    }

    fn restore_source(&self) -> Vec<char> {
        self.restore_source_ref().into_owned()
    }

    /// Như [`Self::restore_source`] nhưng mượn khi không phải bỏ phím (LOOP-5: ranh giới từ không cấp phát).
    fn restore_source_ref(&self) -> Cow<'_, [char]> {
        // Khi đã khóa làm identifier (camelCase, `TextVN`…), `self.word.raw` đã được
        // chuẩn hóa thành chuỗi định danh khớp document (`display == raw`) — không chạy
        // lại `fold_effective_keys` kẻo hai lần tách undo làm rớt ký tự trên identifier.
        if self.word.identifier {
            return Cow::Borrowed(&self.word.raw);
        }
        self.choose_restore_source(&self.word.raw)
    }
}

fn matches_ghost_head(typed: char, ghost_first: char) -> bool {
    if typed == ghost_first {
        return true;
    }
    if typed.is_ascii() && ghost_first.is_ascii() {
        return typed.eq_ignore_ascii_case(&ghost_first);
    }
    let vn_base = match ghost_first {
        'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ' | 'ẩ'
        | 'ẫ' | 'ậ' | 'À' | 'Á' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ằ' | 'Ắ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â'
        | 'Ầ' | 'Ấ' | 'Ẩ' | 'Ẫ' | 'Ậ' => Some('a'),
        'đ' | 'Đ' => Some('d'),
        'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' | 'È' | 'É' | 'Ẻ' | 'Ẽ'
        | 'Ẹ' | 'Ê' | 'Ề' | 'Ế' | 'Ể' | 'Ễ' | 'Ệ' => Some('e'),
        'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' | 'Ì' | 'Í' | 'Ỉ' | 'Ĩ' | 'Ị' => Some('i'),
        'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ' | 'ở'
        | 'ỡ' | 'ợ' | 'Ò' | 'Ó' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ồ' | 'Ố' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ'
        | 'Ờ' | 'Ớ' | 'Ở' | 'Ỡ' | 'Ợ' => Some('o'),
        'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' | 'Ù' | 'Ú' | 'Ủ' | 'Ũ'
        | 'Ụ' | 'Ư' | 'Ừ' | 'Ứ' | 'Ử' | 'Ữ' | 'Ự' => Some('u'),
        'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' | 'Ỳ' | 'Ý' | 'Ỷ' | 'Ỹ' | 'Ỵ' => Some('y'),
        _ => None,
    };
    if let Some(base) = vn_base {
        return typed.to_ascii_lowercase() == base;
    }
    typed.to_lowercase().eq(ghost_first.to_lowercase())
}

impl Engine {
    fn prepare_ghost_shift(&self, k: &KeyEvent) -> Option<ShiftPre> {
        if !k.key_down || k.is_chord() || k.is_injected {
            return None;
        }
        let ch = k.printable().filter(|c| c.is_alphabetic())?;
        if self.opts.math.enabled
            || !self.opts.macros.is_empty()
            || self.last_predict.is_some()
            || self.prediction_blocked()
            || self.opts.output_charset != OutputCharset::UnicodePrecomposed
        {
            return None;
        }
        let c = self.ghost_cache.0.borrow();
        if !c.valid || c.source == GhostSource::Unshiftable {
            return None;
        }
        let ghost = c.ghost.as_deref()?;
        let rest = ghost.strip_prefix(ch)?;
        if rest.trim().is_empty() {
            return None;
        }
        let vi_on = self.opts.enabled && self.ctx.enabled;
        let old_word_len = if self.word.active {
            self.word.display.len()
        } else if vi_on {
            self.word.passed.len()
        } else {
            let mut end = self.sentence.len();
            while end > 0 && self.sentence[end - 1].is_ascii_alphabetic() {
                end -= 1;
            }
            self.sentence.len() - end
        };
        if old_word_len < 2 {
            return None;
        }
        let rest_chars_1 = rest.chars().count() == 1;
        let rest_ascii = rest.is_ascii();
        Some(ShiftPre {
            ch,
            source: c.source,
            vi_on,
            rest_chars_1,
            rest_ascii,
            old_recent_len: self.recent.len(),
            old_word_active: self.word.active,
            old_display_len: self.word.display.len(),
            old_display_hash: if self.word.active {
                fnv1a_chars(&self.word.display)
            } else {
                0
            },
            old_owned: self.word.owned,
            old_passed_len: self.word.passed.len(),
            old_word_len,
            old_style_len: self.opts.style_words.len(),
        })
    }

    fn can_shift_ghost(&self, pre: &ShiftPre, out: &Outcome) -> bool {
        if out.flags & FLAG_WORD_END != 0
            || self.last_predict.is_some()
            || self.prediction_blocked()
            || self.opts.style_words.len() != pre.old_style_len
            || self.word.active != pre.old_word_active
            || (self.opts.enabled && self.ctx.enabled) != pre.vi_on
            || (pre.vi_on && self.word.literal)
        {
            return false;
        }
        if !self.word.active {
            if !matches!(out.action, Action::Pass)
                || self.recent.last() != Some(&pre.ch)
                || self.sentence.last() != Some(&pre.ch)
                || self.recent.len() != (pre.old_recent_len + 1).min(RECENT_MAX)
                || self.word.passed.len() != pre.old_passed_len + usize::from(pre.vi_on)
            {
                return false;
            }
        } else {
            let Action::Replace {
                delete_count,
                ref insert,
            } = out.action
            else {
                return false;
            };
            if usize::from(delete_count) != pre.old_owned
                || insert.len() != pre.old_display_len + 1
                || self.word.display.len() != pre.old_display_len + 1
                || self.word.display.last() != Some(&pre.ch)
                || fnv1a_chars(&self.word.display[..pre.old_display_len]) != pre.old_display_hash
            {
                return false;
            }
        }

        let (word_chars, word_start_in_sentence): (&[char], usize) = if self.word.active {
            let len = self.word.display.len();
            if self.sentence.len() < len {
                return false;
            }
            (&self.word.display, self.sentence.len() - len)
        } else if pre.vi_on {
            let len = self.word.passed.len();
            if self.sentence.len() < len {
                return false;
            }
            (&self.word.passed, self.sentence.len() - len)
        } else {
            let mut start = self.sentence.len();
            while start > 0 && self.sentence[start - 1].is_ascii_alphabetic() {
                start -= 1;
            }
            let len = self.sentence.len() - start;
            if len != pre.old_word_len + 1 || len > self.recent.len() {
                return false;
            }
            (&self.sentence[start..], start)
        };

        let tail_start = self.sentence.len().saturating_sub(64);
        let before_end = word_start_in_sentence.max(tail_start);
        let has_prev_word = self.sentence[tail_start..before_end]
            .iter()
            .any(|c| !c.is_whitespace());

        let mut word_lower_stack = [0u8; 96];
        let mut word_lower_heap = String::new();
        let new_word_lower =
            lower_into_buf(word_chars, &mut word_lower_stack, &mut word_lower_heap);

        if has_prev_word
            && (self.has_personal_3word_phrases
                || post::predict::may_end_two_word_phrase(new_word_lower))
        {
            return false;
        }

        if has_prev_word && self.has_context_prefix_key(pre.vi_on) {
            return false;
        }

        match pre.source {
            GhostSource::Unshiftable => false,
            GhostSource::EnModeTier0 { weak } => {
                !pre.vi_on
                    && !self.word_after_id_boundary()
                    && !(pre.rest_chars_1 && weak)
                    && !(pre.rest_chars_1
                        && pre.rest_ascii
                        && new_word_lower.len() >= 5
                        && post::restore_en::is_complete_en_word(new_word_lower))
            }
            GhostSource::EnModeStatic => {
                !pre.vi_on
                    && !self.word_after_id_boundary()
                    && !post::restore_en::is_en_compound_first_word(new_word_lower)
                    && !(pre.rest_chars_1
                        && pre.rest_ascii
                        && new_word_lower.len() >= 5
                        && post::restore_en::is_complete_en_word(new_word_lower))
            }
            GhostSource::ViModeEnTier0 { weak } => {
                pre.vi_on
                    && !self.word.active
                    && !self.word_after_id_boundary()
                    && !post::restore_en::vn_common_contains(new_word_lower)
                    && !(pre.rest_chars_1 && weak)
                    && !(pre.rest_chars_1
                        && pre.rest_ascii
                        && new_word_lower.len() >= 5
                        && post::restore_en::is_complete_en_word(new_word_lower))
            }
            GhostSource::ViModeEnStatic { en_context } => {
                pre.vi_on
                    && !self.word.active
                    && !self.word_after_id_boundary()
                    && !post::restore_en::vn_common_contains(new_word_lower)
                    && !post::restore_en::is_en_compound_first_word(new_word_lower)
                    && (en_context || !validate::is_valid_word(&self.word.passed))
                    && !(pre.rest_chars_1
                        && pre.rest_ascii
                        && new_word_lower.len() >= 5
                        && post::restore_en::is_complete_en_word(new_word_lower))
            }
            GhostSource::ViModeVnPersonal => {
                pre.vi_on
                    && self.word.active
                    && !self.restorable()
                    && !self.word_after_id_boundary()
                    && !post::predict::is_vn_ext_first_word(new_word_lower)
                    && !pre.rest_chars_1
            }
            GhostSource::ViModeVnStatic { en_allowed } => {
                pre.vi_on
                    && self.word.active
                    && !self.restorable()
                    && !self.word_after_id_boundary()
                    && !post::predict::is_vn_ext_first_word(new_word_lower)
                    && !validate::is_valid_word(word_chars)
                    && (en_allowed || post::predict::vn_prefix_possible(new_word_lower))
            }
        }
    }

    #[inline]
    fn ensure_hot_buffers(&mut self) {
        if self.fold_scratch.capacity() == 0 {
            self.reserve_hot_buffers_cold();
        }
    }

    #[cold]
    fn reserve_hot_buffers_cold(&mut self) {
        self.fold_scratch.reserve(MAX_WORD_KEYS);
        self.word.raw.reserve(MAX_WORD_KEYS);
        self.word.passed.reserve(MAX_WORD_KEYS);
        self.word.display.reserve(MAX_WORD_KEYS);
        self.recent.reserve(RECENT_MAX);
        // LOOP-5: `record` đẩy phần mới TRƯỚC khi cắt về `SENTENCE_MAX` ⇒ chừa thêm một từ để không nới lại.
        self.sentence.reserve(SENTENCE_MAX + MAX_TEXT);
        self.sentence_widths.reserve(SENTENCE_MAX + MAX_TEXT);
    }

    /// Xử lý 1 phím — luôn trả Outcome (fail-open do FFI đảm nhiệm, engine không panic).
    pub fn key(&mut self, k: &KeyEvent) -> Outcome {
        let out = self.key_with_current_options(k);
        // E249: phím vừa rồi kết thúc từ ⇒ chữ mờ và Trợ lý hỏi ngay sau đó phải thấy cấu hình mới.
        if self.pending_opts.is_some() {
            self.apply_pending_options();
        }
        out
    }

    fn key_with_current_options(&mut self, k: &KeyEvent) -> Outcome {
        let was_ctrl_tap_armed = self.ctrl_tap_armed;
        if k.is_injected
            || (!k.key_down && !(k.is_ctrl_key() && was_ctrl_tap_armed))
            || (k.key_down && k.is_modifier())
        {
            // E102: phím bổ trợ xuống / phím tự bơm vẫn CHỐT vòng dự đoán đang mở
            // (`settle_predict` trong `key_inner` — đổi việc Tab sẽ làm) ⇒ còn vòng thì huỷ cache;
            // không có vòng thì giữ (tối ưu LOOP-3: Shift trước chữ hoa không tính lại chữ mờ).
            let had_predict = self.last_predict.is_some();
            let out = self.key_inner(k);
            if had_predict {
                self.invalidate_ghost_cache();
            }
            return out;
        }
        self.ensure_hot_buffers();
        let track_ignore = self.style_enabled_for_learning()
            && k.key_down
            && k.vk != keymap::vk::TAB
            && k.vk != keymap::vk::BACK
            && k.vk != keymap::vk::ESCAPE
            && !(k.vk == keymap::vk::SPACE && (k.mods & keymap::MOD_CTRL) != 0)
            && k.printable().is_some_and(char::is_alphabetic);
        let (pending_ignore, ghost_first_char) = if track_ignore {
            let mut c = self.ghost_cache.0.borrow_mut();
            let first = c.ghost.as_deref().and_then(|g| g.chars().next());
            (c.shown.take(), first)
        } else {
            (None, None)
        };
        let accepts_before = self.dream_rsi.accepts;
        let pre = self.prepare_ghost_shift(k);
        let out = self.key_inner(k);
        if (out.flags & FLAG_WORD_END != 0) && !self.rejections.is_empty() {
            self.rejections.tick();
        }
        if let Some(pre) = pre {
            if self.can_shift_ghost(&pre, &out) {
                let mut c = self.ghost_cache.0.borrow_mut();
                if let Some(ref mut g) = c.ghost {
                    g.drain(..pre.ch.len_utf8());
                }
                c.shown = None;
                c.stats.shifts = c.stats.shifts.saturating_add(1);
                return out;
            }
        }
        if let Some((ctx, cand)) = pending_ignore {
            let followed_ghost = k
                .printable()
                .zip(ghost_first_char)
                .is_some_and(|(ch, g0)| matches_ghost_head(ch, g0));
            if self.dream_rsi.accepts == accepts_before && !followed_ghost {
                self.rejections.record_ignore(&ctx, &cand);
            }
        }
        self.invalidate_ghost_cache();
        out
    }

    fn key_inner(&mut self, k: &KeyEvent) -> Outcome {
        if let Some(out) = self.try_chain_after_accept(k) {
            return out;
        }
        // Key-up: xử lý nhả riêng phím Ctrl (Ctrl tap word-lock: `tunx`, Ctrl -> `tũn`,
        // khoá từ tiếng Việt hợp lệ hiện tại và tách từ mới; nếu từ đang active là âm tiết
        // KHÔNG hợp lệ trong tiếng Việt như `sort` -> `sỏt`, khôi phục ngay về `sort`).
        if !k.key_down {
            if k.is_ctrl_key() && self.ctrl_tap_armed {
                self.ctrl_tap_armed = false;
                if !self.word.is_empty() {
                    if self.word.active
                        && !validate::is_valid_word(&self.word.display)
                        && self.restorable()
                    {
                        let raw_str: String = self.restore_source().iter().collect();
                        self.style_note_word(&raw_str);
                        return self.restore_raw(None);
                    }
                    if self.style_enabled_for_learning() {
                        let current = if self.word.active {
                            self.word.display.iter().collect::<String>()
                        } else {
                            self.word.passed.iter().collect::<String>()
                        };
                        if !current.is_empty() {
                            self.style_note_word(&current);
                        }
                    }
                    self.word.clear();
                    return Outcome {
                        action: Action::Pass,
                        preedit: Vec::new(),
                        flags: FLAG_WORD_END,
                        cursor_left: 0,
                    };
                }
            }
            return Outcome {
                action: Action::Pass,
                preedit: self.preedit(),
                flags: 0,
                cursor_left: 0,
            };
        }
        self.em_dash_tentative = std::mem::take(&mut self.em_dash_next);
        // P6 Text Prediction: Bất kỳ phím nào khác Tab hoặc Ctrl+Space đều chốt vòng duyệt;
        // Backspace/Esc ngay sau khi chèn là từ chối ứng viên — không học.
        if k.vk != keymap::vk::TAB && !k.is_ctrl_space() {
            self.settle_predict(!matches!(k.vk, keymap::vk::BACK | keymap::vk::ESCAPE));
        }
        // Chống loop (P0-3 §6): phím adapter tự bơm → PASS tuyệt đối.
        if k.is_injected {
            return Outcome::pass();
        }
        // Chord hệ thống / modifier đơn (S9, bug B6) — không bao giờ nuốt.
        if k.is_modifier() {
            self.ctrl_tap_armed =
                k.is_ctrl_key() && (k.mods & !(keymap::MOD_CTRL | keymap::MOD_CAPS)) == 0;
            return Outcome::pass();
        }
        self.ctrl_tap_armed = false;
        // P11 Math Engine — fast-path: `enabled == false` chỉ tốn 1 đọc bool
        // (SLA <5 µs, 0 alloc). Hook đứng TRƯỚC kiểm `is_chord` để AltGr
        // (Ctrl+Alt + ký tự) còn được math xử lý trước khi bị coi là chord hệ thống.
        if self.opts.math.enabled {
            if let Some(out) = self.math_key(k) {
                return out;
            }
        }
        if k.is_chord() && !k.is_ctrl_space() {
            // Ctrl+V/Ctrl+Z/Ctrl+←/Ctrl+Backspace/Alt+Tab… đổi text hoặc vị trí con trỏ mà
            // engine không thấy: bỏ quyền sở hữu từ đang gõ (như phím điều hướng — B7) để
            // phím kế tiếp không REPLACE `owned` ký tự ở chỗ khác, và quên đuôi text để gõ
            // tắt kế tiếp không xoá nhầm (`vn` Ctrl+V `abc` Tab ≠ bung `vn`).
            self.word.clear();
            self.record(Tail::Clear);
            return Outcome::pass();
        }
        // P10 Dream RSI: đếm phím gõ chữ thật (đã loại key-up/injected/
        // modifier/chord/điều hướng — printable=None). G8: chỉ counter, không nội dung.
        if k.printable().is_some() && !k.is_ctrl_space() {
            self.dream_rsi.keys_typed = self.dream_rsi.keys_typed.saturating_add(1);
        }

        let strategy = self.strategy();
        let vi_on = self.opts.enabled && self.ctx.enabled;
        // Ô mật khẩu, terminal hoặc app yêu cầu passthrough tuyệt đối (Game...):
        // không chạy dự đoán/duyệt vòng ứng viên. Ngược lại, khi chỉ tắt tiếng Việt
        // (Mode EN: `vi_on == false`), bộ dự đoán tiếng Anh vẫn hoạt động đầy đủ!
        let passthrough_only = self.prediction_blocked();

        // P6: đang duyệt vòng ứng viên → Tab/Ctrl+Space kế tiếp đổi ứng viên,
        // ƯU TIÊN hơn gõ tắt: đuôi `recent` lúc này là ứng viên vừa chèn, không
        // phải trigger người dùng gõ (R2-120).
        if self.last_predict.is_some()
            && (k.vk == keymap::vk::TAB || k.is_ctrl_space())
            && k.mods & keymap::MOD_SHIFT == 0
            && !passthrough_only
        {
            if let Some(out) = self.try_cycle_predict() {
                return out;
            }
            // Một ứng viên: Tab kế tiếp không có gì để đổi — ứng viên đó coi như đã nhận.
            self.settle_predict(true);
        }

        // Gõ tắt / emoji (P0-3 §1.1) — chạy cả khi VN tắt nếu `allow_macro_when_vi_off`
        // (EVKey spec #5); `secure` tuyệt đối không (S3).
        if let Some(out) = self.try_macro(k, strategy, vi_on) {
            return out;
        }

        // P12: mở rộng nhanh `:shortcode:` (vd. `:smile:`, `:fire:`, `:ok:`, `:tim:`)
        // khi không ở ô mật khẩu (`secure`), không ở terminal và không ở trong span toán `$...$`.
        if k.printable() == Some(':')
            && !self.secure()
            && self.ctx.field_role != strategy::IME_FIELD_TERMINAL
            && !self.math.context_fsm.vietnamese_suspended()
        {
            if let Some(out) = self.try_inline_emoji_shortcode() {
                return out;
            }
        }

        if strategy == Strategy::Passthrough {
            if !self.word.is_empty() {
                self.word.clear();
            }
            if !passthrough_only
                && matches!(
                    k.vk,
                    keymap::vk::RETURN | keymap::vk::SPACE | keymap::vk::TAB
                )
            {
                let is_ctrl_space = k.is_ctrl_space();
                let is_tab_or_ctrl_space = k.vk == keymap::vk::TAB || is_ctrl_space;
                let c = k.printable().unwrap_or(' ');
                let space_complete =
                    k.vk == keymap::vk::SPACE && !is_ctrl_space && self.opts.suggest_space_complete;
                if is_tab_or_ctrl_space || space_complete {
                    let append: Option<char> = space_complete.then_some(c);
                    if is_tab_or_ctrl_space {
                        if let Some(out) = self.try_predict_next_phrase(k, vi_on, 2) {
                            return out;
                        }
                        if let Some(out) = self.try_tab_word_or_context_complete(k, vi_on) {
                            return out;
                        }
                        if let Some(out) = self.try_predict_next_phrase(k, vi_on, 1) {
                            return out;
                        }
                    } else if let Some(out) = self.try_english_complete(k, vi_on, append) {
                        return out;
                    }
                }
            }
            // Ctrl+Space là phím lệnh (không chèn chữ chắc chắn): như chord —
            // quên đuôi text thay vì ghi một dấu cách ảo vào `recent`/`sentence`.
            if k.is_ctrl_space() {
                self.record(Tail::Clear);
                return Outcome::pass();
            }
            // Ranh giới từ (Space, dấu câu, Enter, phím điều hướng…) báo WORD_END: adapter
            // giữ từ trong composition để bung gõ tắt khi VN tắt sẽ commit từ ở đây thay vì
            // kéo gạch chân sang từ kế tiếp.
            // Tiếng Việt tắt thì không có phím dấu: chỉ chữ cái mới thuộc từ. Ký tự điều
            // khiển (layout macOS trả `\x08`, `\x1C`… cho Backspace/mũi tên) không phải
            // ranh giới in được — học ở đó là học tiền tố dở dang.
            let ends_word = |c: char| !c.is_alphabetic();
            let boundary = k.printable().is_none_or(ends_word);
            // Dấu nháy giữa từ (`don't`) không kết thúc từ để học — học `don` là học rác.
            let learn_boundary = k.printable().is_some_and(|c| {
                ends_word(c)
                    && !matches!(c, '\'' | '’')
                    && (!c.is_control() || matches!(c, '\n' | '\r' | '\t'))
            });
            let just_accepted = std::mem::take(&mut self.accepted_just_now);
            // P7 / Dream RSI: Học từ/cụm tiếng Anh người dùng gõ xong ở Mode EN (khi ranh giới từ in được đến).
            if learn_boundary && !just_accepted && self.style_enabled_for_learning() {
                let mut end = self.sentence.len();
                while end > 0 && self.sentence[end - 1].is_ascii_alphabetic() {
                    end -= 1;
                }
                if self.sentence.len() - end >= 2 {
                    let current: String = self.sentence[end..].iter().collect();
                    self.style_note_word(&current);
                    self.style_note_bigram(end, &current);
                }
            }
            // Vẫn ghi nhận text đi thẳng: macro `always` có thể chạy khi VN tắt
            // (`allow_macro_when_vi_off`) — EVKey spec #5.
            self.note_pass(k);
            return Outcome {
                flags: if boundary { FLAG_WORD_END } else { 0 },
                cursor_left: 0,
                ..Outcome::pass()
            };
        }

        match k.vk {
            keymap::vk::BACK => return self.on_backspace(),
            keymap::vk::ESCAPE => return self.on_escape(),
            keymap::vk::RETURN | keymap::vk::SPACE | keymap::vk::TAB => {
                let is_ctrl_space = k.is_ctrl_space();
                let is_tab_or_ctrl_space = k.vk == keymap::vk::TAB || is_ctrl_space;
                let c = k.printable().unwrap_or(' ');
                // (Duyệt vòng ứng viên P6 đã chạy ở đầu `key()`, trước gõ tắt.)
                // Vòng 24 (`suggest.trigger = "tab_and_space"`): Space cũng
                // hoàn tất từ — nhưng **nghiêm ngặt hơn Tab** (Space là phím
                // ngầm định, người dùng không yêu cầu gì): chỉ hoàn tất khi từ
                // đang gõ CHƯA phải từ đúng hoàn chỉnh, và kèm chính dấu cách.
                let space_complete =
                    k.vk == keymap::vk::SPACE && !is_ctrl_space && self.opts.suggest_space_complete;
                if is_tab_or_ctrl_space || space_complete {
                    let append: Option<char> = space_complete.then_some(c);
                    // R2-120: ngữ cảnh NHIỀU TỪ vừa gõ xong ("phát triển",
                    // "hợp đồng", "kính gửi") → cụm nối tiếp đi TRƯỚC hoàn tất
                    // tiền tố của riêng âm tiết cuối (trước đây "phát triển"+Tab
                    // ra "phát triển khai", "hợp đồng"+Tab ra "hợp đồng ý").
                    if is_tab_or_ctrl_space {
                        if let Some(out) = self.try_predict_next_phrase(k, vi_on, 2) {
                            return out;
                        }
                        if let Some(out) = self.try_tab_word_or_context_complete(k, vi_on) {
                            return out;
                        }
                        // P6 Text Prediction: cụm nối tiếp theo khoá một từ ("xin" → "chào").
                        if let Some(out) = self.try_predict_next_phrase(k, vi_on, 1) {
                            return out;
                        }
                    } else {
                        if let Some(out) = self.try_vn_complete(k, vi_on, append) {
                            return out;
                        }
                        if let Some(out) = self.try_english_complete(k, vi_on, append) {
                            return out;
                        }
                    }
                }
                if is_ctrl_space {
                    // Nếu từ đang active là từ tiếng Anh bị Telex biến đổi sai cấu trúc Việt
                    // (ví dụ `sort` -> `sỏt`) mà không khớp dự đoán nào,
                    // phải hoàn nguyên về từ tiếng Anh gốc trước khi nhả quyền sở hữu từ!
                    if self.word.active && self.restorable() {
                        let raw_str: String = self.restore_source().iter().collect();
                        self.style_note_word(&raw_str);
                        return self.restore_raw(None);
                    }
                    // Ctrl+Space không khớp dự đoán: KHÔNG chèn khoảng trắng; adapter
                    // kích hoạt Trợ lý ngữ pháp (Text Correct) hoặc để app nhận phím.
                    // Bỏ quyền sở hữu từ (như chord — app có thể đổi text/caret với
                    // phím này) nhưng GIỮ buffer câu cho lượt kiểm tra on-demand;
                    // WORD_END = adapter chốt composition/preedit trước (R2-121).
                    self.word.clear();
                    return Outcome {
                        flags: FLAG_WORD_END,
                        cursor_left: 0,
                        ..Outcome::pass()
                    };
                }
                self.settle_predict(true);
                return self.on_boundary(c, strategy);
            }
            _ => {}
        }

        // Ký tự điều khiển KHÔNG phải chữ hay ranh giới in được: layout macOS trả
        // `\x1C`–`\x1F` cho mũi tên, `\x01`/`\x04` Home/End, `\x7F` Delete xuôi,
        // `\x03` Enter bàn phím số… Coi là ranh giới thì ở Preedit engine trả
        // COMMIT{"\x1C"} — adapter chèn ký tự điều khiển vào văn bản và nuốt phím.
        // Chỉ `\n` `\r` `\t` (Enter/Tab gửi qua `ch`) còn là ranh giới.
        let printable = k
            .printable()
            .filter(|&c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'));
        let Some(c) = printable else {
            // Delete/arrow/F-key…: app có thể đã đổi selection/cursor mà engine
            // không quan sát được. Bỏ composition ownership trước khi PASS; nếu
            // giữ `word`, key kế tiếp sẽ REPLACE một suffix ở vị trí cũ (B7).
            self.word.clear();
            self.note_pass(k);
            return Outcome::pass();
        };

        if c == ']' && !self.word.active && !self.open_bracket_in_line() {
            if let Some(out) = self.restore_bracket_index() {
                return out;
            }
        }
        if !method::is_word_char(c, self.opts.method) || self.bracket_is_boundary(c) {
            // Số/punctuation (theo method): đóng từ (nếu có) rồi cho ký tự đi thẳng.
            return self.on_boundary(c, strategy);
        }

        // --- Chữ cái: fold path ---
        // Từ dài bất thường (giữ phím lặp `đẹpppp…` trong chat, chuỗi chữ dài không ranh
        // giới): kết quả sẽ không vừa `ime_result_v1` (MAX_TEXT). FFI mà cắt `insert` thì
        // `owned` lệch document và phím kế tiếp xoá lẹm sang chữ phía trước → đóng từ
        // (giữ nguyên trong document), phím này đi vào như ký tự thường.
        if self.word.raw.len() >= MAX_WORD_KEYS {
            return self.close_word(c, strategy);
        }

        // OP-002 (P5): bảo vệ tên hàm công thức bảng tính — từ bắt đầu NGAY SAU
        // dấu `=` ở đầu ô/đầu dòng (`=sum`, `=if`, `=vlookup`) gõ thẳng raw,
        // không fold (Telex `=sum(` → `=ũm(`). KHÔNG chặn sau chữ số (R2-2:
        // VNI dùng `1..9` làm phím dấu — `d9u7o7ng2` → `đường`). Dấu `(` là
        // ranh giới đóng từ nên bên trong ngoặc vẫn gõ tiếng Việt bình thường.
        if self.is_excel_formula_name() {
            self.word.raw.push(c);
            self.word.passed.push(c);
            self.record(Tail::Replace {
                delete: 0,
                glyph: &[c],
                unicode: &[c],
            });
            return Outcome::pass();
        }

        // Auto-capitalize (P0-3 §1.1): chỉ áp cho **chữ đầu từ** ở đầu câu — sau `. ! ?` +
        // khoảng trắng hoặc Enter (R2-59: `google.com`, `3.5 kg` không phải đầu câu).
        // Nếu người dùng đã tự gõ chữ hoa (`cap == c`, ví dụ `. TextVN`), giữ nguyên
        // không bật `auto_capped` để nhận diện camelCase (`OP-006`) vẫn giữ nguyên từ.
        let mut caps_fired = false;
        let c = if self.opts.auto_capitalize
            && self.word.is_empty()
            && post::caps::sentence_start(&self.recent)
        {
            let cap = post::caps::capitalize(c);
            if cap != c {
                caps_fired = true;
                self.word.auto_capped = true; // OP-006: camel không fire trên từ engine vừa tự hoa
            }
            cap
        } else {
            c
        };

        if k.mods & keymap::MOD_CAPS != 0 {
            self.word.caps_lock = true;
        }

        // OP-006 (P5): identifier kỹ thuật — chữ HOA giữa từ ("use" + 'S' của
        // `useState`, "on" + 'P' của `onPress`, "Mc" + 'D' của `McDonald`).
        // Nhận diện MỘT lần là áp cho trọn từ (word.identifier): phần còn lại
        // ("tate", "ress") gõ thẳng raw — không identifier flag thì "ress"
        // thành "rés" ('s' sau nguyên âm là dấu sắc). Từ đã fold thì hoàn
        // nguyên raw trước ("úe" → "use"). auto_capped chặn từ engine vừa tự
        // viết hoa ("bAn" sau dấu chấm — R1-4).
        // Chỉ CẮM CỜ ở đây: việc hoàn nguyên raw làm nhánh identifier NGAY
        // DƯỚI bằng đúng MỘT `Replace` trọn từ trong cùng phím này. Record kép
        // trong một phím (Replace camel + Replace identifier) khiến adapter chỉ
        // nhận action sau với `delete_count` tính theo raw trong khi document
        // còn giữ glyph precomposed trước fold — lệch sổ ("useState": doc "úe"
        // 2 glyph, delete 3 theo raw 3 phím) đã lọt qua test bisect OP-006.
        // BUG-5 + E61 Pass-2 Audit: nếu từ vừa tự viết hoa đầu câu ĐÃ hoàn tác UniKey hoặc
        // gỡ dấu thanh `z`/`0` ở cuối (`Hello. varrName `, `Hello. aszzBar `), vẫn cho nhận diện
        // camelCase để tách đoạn đầu đã undo thành identifier sạch; từ chưa từng undo (`Hello. bAn `)
        // vẫn giữ khóa OP-006.
        let allow_auto_capped_camel = self.word.auto_capped && self.word.active && {
            let eff = self.fold_effective_keys(&self.word.raw);
            !eff.unambiguous_drops.is_empty()
                || !eff.ambiguous_drops.is_empty()
                || eff.tone_strip_at_end
        };
        if !self.word.identifier
            && (!self.word.auto_capped || allow_auto_capped_camel)
            && self.is_camel_case_transition(c)
        {
            if self.word.active {
                // E50: đồng bộ `raw` về phần hiển thị/hiệu lực TRƯỚC khi bật
                // `identifier` để không hồi sinh phím undo (`TexxtVN`) hoặc chuỗi
                // `keys_for` tổng hợp sau Backspace (`Text`+BS*2+`VN`, E47).
                let next_raw = if (self.word.rebuilt
                    && self.word.display.iter().all(|c| c.is_ascii()))
                    || self.is_intentional_tone_strip()
                {
                    self.word.display.clone()
                } else {
                    self.restore_source()
                };
                self.word.raw = next_raw;
                self.word.rebuilt = false;
            }
            self.word.identifier = true;
        }

        self.word.raw.push(c);

        // OP-006: identifier đã nhận diện — gõ thẳng raw (không fold), đồng bộ
        // document bằng Replace trọn từ (cơ chế như fold path nhưng
        // display = raw, nên auto-restore ở ranh giới là no-op).
        if self.word.identifier {
            if self.word.active {
                let out = self.emit_out(&self.word.raw);
                if out.len() > MAX_TEXT {
                    self.word.raw.pop();
                    return self.close_word(c, strategy);
                }
                let delete = self.word.owned as u16;
                self.fold_scratch.clear();
                self.fold_scratch.extend_from_slice(&self.word.raw);
                let unicode = std::mem::take(&mut self.fold_scratch);
                self.record(Tail::Replace {
                    delete: self.word.owned,
                    glyph: &out,
                    unicode: &unicode,
                });
                self.word.display.clear();
                self.word.display.extend_from_slice(&unicode);
                self.fold_scratch = unicode;
                self.word.owned = out.len();
                return Outcome {
                    action: Action::Replace {
                        delete_count: delete,
                        insert: out.clone(),
                    },
                    preedit: out,
                    flags: FLAG_CONSUMED,
                    cursor_left: 0,
                };
            }
            // Chưa active: các ký tự trước đã PASS — chữ này pass tiếp.
            self.word.passed.push(c);
            self.word.display.clear();
            self.word.display.extend_from_slice(&self.word.raw);
            self.record(Tail::Replace {
                delete: 0,
                glyph: &[c],
                unicode: &[c],
            });
            return Outcome::pass();
        }

        self.fold_current_into();

        if !self.word.active && self.fold_scratch == self.word.raw {
            // Chưa có transform nào → chữ đi thẳng (tiếng Anh không đổi — WIN-011).
            self.word.passed.push(c);
            self.word.display.clear();
            self.word.display.extend_from_slice(&self.fold_scratch);
            if caps_fired {
                // Chữ đã bị engine ĐỔI (hoa) → không thể PASS (PASS = adapter chèn phím gốc).
                // `delete_count = 0`: chèn `insert` tại con trỏ; `passed` giữ đúng ký tự này
                // để lần activate sau xoá đúng số ký tự engine đã đưa vào document.
                let unicode = std::mem::take(&mut self.fold_scratch);
                let out = self.emit_out(&unicode);
                self.record(Tail::Replace {
                    delete: 0,
                    glyph: &out,
                    unicode: &unicode,
                });
                self.fold_scratch = unicode;
                return Outcome {
                    action: Action::Replace {
                        delete_count: 0,
                        insert: out,
                    },
                    preedit: Vec::new(),
                    flags: FLAG_CONSUMED,
                    cursor_left: 0,
                };
            }
            self.record(Tail::Replace {
                delete: 0,
                glyph: &[c],
                unicode: &[c],
            });
            return Outcome::pass();
        }

        let out = self.emit_out(&self.fold_scratch);
        if out.len() > MAX_TEXT {
            // Bảng mã 2 ký tự/chữ (Unicode tổ hợp, VNI Windows) làm từ ngắn hơn
            // MAX_WORD_KEYS phím vẫn tràn — cùng cách xử lý như trên.
            self.word.raw.pop();
            return self.close_word(c, strategy);
        }
        let delete = if self.word.active {
            self.word.owned as u16
        } else {
            self.word.pending_delete() // activate: xóa những ký tự đã PASS trong từ
        };
        // `display` (Unicode) là nguồn cho buffer câu; `out` (glyph) là thứ app nhận.
        let display = std::mem::take(&mut self.fold_scratch);
        self.record(Tail::Replace {
            delete: delete as usize,
            glyph: &out,
            unicode: &display,
        });
        self.word.active = true;
        self.word.passed.clear();
        self.word.display.clear();
        self.word.display.extend_from_slice(&display);
        self.fold_scratch = display;
        self.word.owned = out.len();
        let mut insert = self.out_buf();
        insert.extend_from_slice(&out);
        Outcome {
            action: Action::Replace {
                delete_count: delete,
                insert,
            },
            preedit: out,
            flags: FLAG_CONSUMED,
            cursor_left: 0,
        }
    }

    /// OP-002 (P5): từ hiện tại có phải **tên hàm công thức bảng tính** dính
    /// liền sau dấu `=` ở đầu ô/đầu dòng không (`=sum`, `=if`, `=or`,
    /// `=vlookup`). Đầu ô = `=` ở đầu buffer hoặc ngay sau `\n`/`\t`; dấu `=`
    /// sau chữ/số/gạch dưới (`x==1`, `a=b`) KHÔNG phải công thức.
    fn is_excel_formula_name(&self) -> bool {
        let word_glyphs = if self.word.active {
            self.word.owned
        } else {
            self.word.passed.len()
        };
        if self.recent.len() <= word_glyphs {
            return false;
        }
        let eq_idx = self.recent.len() - word_glyphs - 1;
        if self.recent[eq_idx] != '=' {
            return false;
        }
        eq_idx == 0 || matches!(self.recent[eq_idx - 1], '\n' | '\t')
    }

    /// OP-006 (P5): ký tự `c` vừa gõ có tạo **ranh giới camelCase** không —
    /// chữ in hoa NGAY SAU chữ thường trong cùng từ (`use` + 'S', `on` + 'P',
    /// `Mc` + 'D'). Câu tiếng Việt viết hoa ĐẦU từ không bao giờ dính (raw
    /// rỗng ở chữ đầu); acronym toàn hoa (`USA`, `NDA`) không dính ('U' hoa
    /// trước 'S' hoa). `_`/`.`/`-` là ranh giới từ riêng nên không cần soi.
    fn is_camel_case_transition(&self, c: char) -> bool {
        if self.word.raw.is_empty() {
            return false;
        }
        let last = *self.word.raw.last().unwrap();
        last.is_lowercase() && c.is_uppercase()
    }

    /// Trigger key của macro/emoji → mở rộng text (P0-3 §1.1, `post/macro.rs`).
    ///
    /// Trigger key bị **nuốt**; `Shift`+trigger = combo hệ thống → không đụng (S9, bug B6).
    fn resolve_macro(
        &self,
        k: &KeyEvent,
        strategy: Strategy,
        vi_on: bool,
    ) -> Option<(usize, Vec<char>, Vec<char>)> {
        let is_trigger = matches!(
            (k.vk, self.opts.macro_trigger),
            (keymap::vk::TAB, MacroTrigger::Tab) | (keymap::vk::SPACE, MacroTrigger::Space)
        );
        if !is_trigger || k.mods & keymap::MOD_SHIFT != 0 {
            return None;
        }
        if strategy == Strategy::Passthrough
            && !(self.opts.allow_macro_when_vi_off && !self.secure())
        {
            return None;
        }
        let match_display =
            post::r#macro::find(&self.opts.macros, &self.opts.emoji, &self.recent, vi_on);
        // Trigger ASCII co the da bi Telex/VNI fold truoc khi bam Tab:
        // "too" -> "tô" trong document. Thu khop raw cua dung tu dang
        // active; xoa so glyph DA PHAT RA (owned), khong phai do dai raw.
        let match_raw = if self.word.active {
            post::r#macro::find(&self.opts.macros, &[], &self.word.raw, vi_on)
                .filter(|(raw_len, _)| *raw_len == self.word.raw.len())
                .map(|(_, text)| (self.word.owned, text))
        } else {
            None
        };
        // OP-001 (P5): thích ứng hoa/thường theo cách gõ trigger thực tế —
        // display match gõ `Hd`/`HD`; raw match (từ đã fold, "hd"→"hợp đồng"
        // trong document) dùng `self.word.raw` làm "cách gõ". Phân biệt theo
        // NGUỒN match (display/raw), không theo độ dài — `owned` của raw match
        // có thể ≤ recent.len() và slice recent lúc đó là text đã fold, không
        // phải trigger người dùng gõ.
        let (len, expanded) = if let Some((len, text)) = match_display {
            let start = self.recent.len().saturating_sub(len);
            let expanded = post::r#macro::apply_macro_case(&self.recent[start..], text);
            (len, expanded)
        } else if let Some((owned, text)) = match_raw {
            let expanded = post::r#macro::apply_macro_case(&self.word.raw, text);
            (owned, expanded)
        } else {
            // OP-003 (P5) + OP-010 (vòng 56): không khớp macro/emoji → thử
            // cú pháp ngày/tháng (`=ngay`/`=thang`/`=nam`) rồi số tiền
            // `=<số>(d|vnd|bc)`. Vượt MAX_TEXT khi encode → fail-open (R1-2:
            // KHÔNG cắt cụt câu số tiền như đường macro).
            let (sh_len, sh_str) =
                if let Some((dl, dt)) = post::number_vn::find_date_shorthand(&self.recent) {
                    (dl, dt)
                } else {
                    post::number_vn::find_number_shorthand(&self.recent)?
                };
            let sh_chars: Vec<char> = sh_str.chars().collect();
            if self.glyph_count(&sh_chars) > MAX_TEXT {
                return None;
            }
            (sh_len, sh_chars)
        };
        // ⚠️ `MAX_TEXT` cat SAU encode (F65): phan app nhan vao document bi cat o day,
        // nen phan Unicode cua buffer cau phai cat theo cung quy tac (chi lay chu vua du).
        let insert: Vec<char> = self.emit(&expanded).into_iter().take(MAX_TEXT).collect();
        let unicode = self.unicode_prefix(&expanded, insert.len());
        Some((len, insert, unicode))
    }

    fn apply_macro_plan(&mut self, len: usize, insert: Vec<char>, unicode: Vec<char>) -> Outcome {
        self.word.clear();
        self.record(Tail::Replace {
            delete: len,
            glyph: &insert,
            unicode: &unicode,
        });
        Outcome {
            action: Action::Replace {
                delete_count: len as u16,
                insert,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        }
    }

    fn try_macro(&mut self, k: &KeyEvent, strategy: Strategy, vi_on: bool) -> Option<Outcome> {
        let (len, insert, unicode) = self.resolve_macro(k, strategy, vi_on)?;
        Some(self.apply_macro_plan(len, insert, unicode))
    }

    /// Ranh giới từ: Space/Enter/Tab/punct (P0-2 §4, bug B2 cho Enter+Preedit).
    ///
    /// Thứ tự (stage 7 pipeline): auto-restore EN (B5) → đóng từ. Viết hoa đầu câu đọc lại
    /// đuôi text (`recent`) khi chữ kế tiếp được gõ.
    fn on_boundary(&mut self, c: char, strategy: Strategy) -> Outcome {
        let was_active = self.word.active;
        let will_restore = was_active
            && (self.restorable()
                || self.bracket_word_is_code(c)
                || self.digit_glued_to_non_word(c));

        // P7 (vòng 54): học từ/cụm từ user GÕ XONG (word-end, USP bật) — khi
        // `will_restore` = true thì học chuỗi EN thật (`self.word.raw`), tuyệt đối
        // không học chuỗi bị Telex biến đổi sai cấu trúc (`self.word.display` như `sỏt`).
        // G8: chỉ từ đơn/cụm ngắn <= 4 từ + count (vòng 59); secure check ở caller key()
        // đã chặn ô mật khẩu (đường này không chạy khi secure — engine không nhận context secure).
        if self.style_enabled_for_learning() {
            // LOOP-5c: `current` dựng trong bộ đệm tái dùng.
            let mut current = std::mem::take(&mut self.style_scratch.current);
            current.clear();
            let sentence_cur_len = if will_restore {
                let src = self.restore_source_ref();
                current.extend(src.iter());
                if let Cow::Owned(v) = src {
                    self.recycle_buf(v);
                }
                self.word.display.len()
            } else if was_active {
                current.extend(self.word.display.iter());
                self.word.display.len()
            } else if !self.word.passed.is_empty() {
                current.extend(self.word.passed.iter());
                self.word.passed.len()
            } else {
                0
            };
            if !current.is_empty() {
                self.style_note_word(&current);
                if let Some(before_idx) = self.sentence.len().checked_sub(sentence_cur_len) {
                    self.style_note_bigram(before_idx, &current);
                }
            }
            self.style_scratch.current = current;
        }

        // Auto-restore EN (bug B5): kết quả fold không phải âm tiết Việt → trả lại chuỗi gõ.
        if will_restore {
            return self.restore_raw(Some(c)); // ranh giới vẫn phải vào document
        }

        self.close_word(c, strategy)
    }

    /// R2-168 (ngosen#613): chữ số gõ DÍNH LIỀN sau một từ đã biến đổi mà kết quả
    /// không phải âm tiết có thật (`Sose2026` → `Sóe` + `2`) ⇒ đó là mã/tên riêng
    /// (`Sose2026`, `Wifi6`…), trả lại phím đã gõ ngay tại chữ số — `sóe` đúng luật
    /// ghép vần nên `restorable()` không bắt. Âm tiết có thật giữ nguyên như UniKey
    /// (`cos2` → `có2`, `lớp12`). Chỉ Telex/kiểu gõ coi chữ số là ranh giới mới tới
    /// đây (VNI dùng chữ số làm phím dấu). (R2-169 `booots` xử lý bằng luật ghép vần
    /// `validate::oo_coda_ok`, không bằng từ điển — từ thật `Thoòng`/`voọc` không có trong
    /// `vn_syllables.txt` vẫn phải gõ được.)
    fn digit_glued_to_non_word(&self, c: char) -> bool {
        if !c.is_ascii_digit()
            || self.word.identifier
            || self.word.rebuilt
            || !self.opts.auto_restore_english
            || self.is_intentional_tone_strip()
        {
            return false;
        }
        let display = &self.word.display;
        // `50đ2`, `ĐT1`: token không nguyên âm (chỉ có `đ`) giữ như `should_restore`.
        if !display.iter().any(|&ch| transform::tone::is_vowel(ch)) {
            return false;
        }
        let raw = self.restore_source();
        if raw.is_empty() || raw == *display {
            return false;
        }
        let folded: String = display.iter().collect();
        !post::predict::is_known_vn_syllable(&folded)
    }

    /// Từ đứng trước ` --` ở đuôi document có chữ Việt (có dấu) không.
    fn word_before_dashes_is_vietnamese(&self) -> bool {
        let before = self.recent.len().saturating_sub(3);
        self.recent[..before]
            .iter()
            .rev()
            .take_while(|c| !c.is_whitespace())
            .any(|c| !c.is_ascii())
    }

    /// Từ đang mở có nên trả về chuỗi gõ không (auto-restore tiếng Anh, bug B5).
    ///
    /// E47: raw do Backspace dựng lại (`keys_for`) là chuỗi phím **tổng hợp**,
    /// không phải cái người dùng gõ — restore sẽ đưa phím lạ vào document
    /// (`"dduocj⌫j"` + Space cũ ra `"dduwowjj"`). Từ đã dựng lại thì giữ nguyên
    /// phần hiển thị trong document (close_word) — đúng cái người dùng đang thấy.
    fn restorable(&self) -> bool {
        if self.word.identifier
            || self.word.rebuilt
            || !self.opts.auto_restore_english
            || self.is_intentional_tone_strip()
        {
            return false;
        }
        let raw = self.restore_source_ref();
        let restore =
            post::restore_en::should_restore(&raw, &self.word.display, &self.opts.english_words);
        if let Cow::Owned(v) = raw {
            self.recycle_buf(v);
        }
        restore
    }

    /// Gạch nối dài từ hai dấu `-` (R2-141). Chỉ hai dạng văn xuôi: `a--b` (dính liền
    /// chữ — đổi ngay, ranh giới kế tiếp không phải chữ thì trả lại) và `Nội -- TP` (cách
    /// hai bên sau chữ Việt — đổi khi có dấu cách thứ hai). Không đụng `--force`, `i--;`,
    /// `<!-- -->`, `|--|`, `=A1--B1`, `-- comment`. `---` luôn giữ nguyên cho Markdown.
    fn em_dash_outcome(&mut self, c: char, tentative: bool) -> Option<Outcome> {
        const EM: char = '\u{2014}';
        // RESTORE: adapter tách Enter/Tab cuối `insert` thành phím thật (chat vẫn gửi được).
        let replace = |delete: usize, text: &[char], engine: &mut Engine| {
            engine.record(Tail::Replace {
                delete,
                glyph: text,
                unicode: text,
            });
            Outcome {
                action: Action::Restore {
                    delete_count: delete as u16,
                    insert: text.to_vec(),
                },
                preedit: Vec::new(),
                flags: FLAG_CONSUMED | FLAG_WORD_END,
                cursor_left: 0,
            }
        };
        let tail = self.recent.as_slice();
        if tentative && tail.last() == Some(&EM) {
            let text: Vec<char> = if c == '-' {
                vec!['-', '-', '-']
            } else {
                vec!['-', '-', c]
            };
            return Some(replace(1, &text, self)); // `a---` hoặc `i--;`
        }
        if !self.opts.enabled
            || !self.ctx.enabled
            || !matches!(
                self.opts.output_charset,
                OutputCharset::UnicodePrecomposed | OutputCharset::UnicodeDecomposed
            )
            || matches!(
                self.ctx.field_role,
                strategy::IME_FIELD_TERMINAL
                    | strategy::IME_FIELD_ADDRESS_BAR
                    | strategy::IME_FIELD_SEARCH
                    | strategy::IME_FIELD_CANDIDATE
            )
        {
            return None;
        }
        let is_letter = |ch: char| ch.is_alphabetic() || ('\u{300}'..='\u{36F}').contains(&ch);
        // `.btn--primary`, `block__elem--mod`: định danh (CSS BEM, biến) — không phải văn xuôi.
        let in_identifier = || {
            let letters = tail[..tail.len().saturating_sub(1)]
                .iter()
                .rev()
                .take_while(|c| is_letter(**c) || c.is_ascii_digit())
                .count();
            let at = tail.len().saturating_sub(1 + letters);
            at > 0 && matches!(tail[at - 1], '.' | '_' | '-' | '#' | '$' | '@' | ':' | '/')
        };
        match (c, tail) {
            ('-', [.., before, '-']) if is_letter(*before) && !in_identifier() => {
                self.em_dash_next = true;
                Some(replace(1, &[EM], self))
            }
            // Dạng cách hai bên chỉ sau chữ Việt: sau ASCII là `x = 1 -- comment`, `git
            // checkout -- file` — code/lệnh, đổi là hỏng.
            (' ', [.., ' ', '-', '-']) if self.word_before_dashes_is_vietnamese() => {
                Some(replace(2, &[EM, ' '], self))
            }
            _ => None,
        }
    }

    /// Đóng từ đang gõ **giữ nguyên** kết quả trong document, rồi cho `c` vào sau nó
    /// (không auto-restore, không đổi cờ viết hoa — phần đó thuộc `on_boundary`).
    fn close_word(&mut self, c: char, strategy: Strategy) -> Outcome {
        let was_active = self.word.active;
        let was_empty = self.word.is_empty();
        let bracket_word = (was_active && self.word.raw.iter().any(|c| matches!(c, '[' | ']')))
            .then(|| (self.word.raw.clone(), self.word.display.clone()));
        self.word.clear();
        if c.is_whitespace() {
            self.bracket_word = None;
        } else if bracket_word.is_some() {
            self.bracket_word = bracket_word;
        }

        let tentative = std::mem::take(&mut self.em_dash_tentative);
        if was_empty {
            if let Some(out) = self.em_dash_outcome(c, tentative) {
                return out;
            }
        }

        self.record(Tail::Replace {
            delete: 0,
            glyph: &[c],
            unicode: &[c],
        });
        if !was_active {
            return Outcome {
                action: Action::Pass,
                preedit: Vec::new(),
                flags: FLAG_WORD_END,
                cursor_left: 0,
            };
        }
        match strategy {
            // Preedit: đóng composition (preedit thành text) rồi chèn `c`.
            Strategy::Preedit => Outcome {
                action: Action::Commit { insert: vec![c] },
                preedit: Vec::new(),
                flags: FLAG_CONSUMED | FLAG_WORD_END,
                cursor_left: 0,
            },
            // Các strategy khác: từ đã nằm trong document → chỉ cho `c` đi qua.
            _ => Outcome {
                action: Action::Pass,
                preedit: Vec::new(),
                flags: FLAG_WORD_END,
                cursor_left: 0,
            },
        }
    }

    /// **Tab gợi ý hoàn tất từ tiếng Việt** (`suggest.enabled` — 0.2.33): từ đang gõ
    /// (phần hiển thị đã fold) là tiền tố nghiêm ngặt của một âm tiết tần suất cao
    /// (`post/suggest_vn::complete_vn_word`) → thay toàn bộ từ bằng âm tiết hoàn
    /// chỉnh và đóng từ. Gõ tắt (macro) có ưu tiên cao hơn (đã chạy trước trong
    /// `key()`); Tab không khớp → đi qua cho app.
    /// P8/F3 (vòng 55 — username identity): từ hiện hành đứng NGAY SAU dấu
    /// chấm/@/_/-/slash/colon (như `truong.giap`, `t.ho`, `ngoc.pt`, đường
    /// dẫn `a/b`) thì **không hoàn tất** — người dùng đang gõ username/id/
    /// đường dẫn, Space/Tab phải giữ nguyên ký tự (chuẩn UniKey: Space không
    /// đổi chữ). Trả `true` = có ranh giới id-boundary ngay trước từ.
    fn word_after_id_boundary(&self) -> bool {
        // P8/F3: từ hiện hành chứa punctuation kiểu id (`truong.giap`, `t.ho`,
        // `ngoc.pt`, đường dẫn `a/b`) → KHÔNG hoàn tất. Space path: word đã
        // nhả — từ hiện hành là suffix của sentence sau space cuối;
        // Tab path: word active — kiểm trực tiếp display.
        const ID_PUNCT: [char; 6] = ['.', '@', '_', '-', '/', ':'];
        if self.word.active {
            return self.word.display.iter().any(|c| ID_PUNCT.contains(c));
        }
        let last_space = self.sentence.iter().rposition(|&c| c == ' ');
        let start = last_space.map(|i| i + 1).unwrap_or(0);
        self.sentence[start..].iter().any(|c| ID_PUNCT.contains(c))
    }

    fn should_skip_space_complete(&self) -> bool {
        if self.is_intentional_tone_strip() {
            return true;
        }
        let restore_src = self.restore_source();
        let typed_s: String = restore_src.iter().collect();
        let undo_kept_ascii =
            self.word.active && self.word.display.iter().all(|ch| ch.is_ascii()) && {
                let eff = self.fold_effective_keys(&self.word.raw);
                eff.tone_strip_at_end
                    || ((!eff.unambiguous_drops.is_empty() || !eff.ambiguous_drops.is_empty())
                        && restore_src == self.word.display)
            };
        // R2-174: từ Việt gõ ASCII thuần (không phím nào biến đổi ⇒ `word.active = false`)
        // vẫn là từ đúng — `ta`, `ra`, `gia`, `tra` không được thành `taw`/`raw`/`giai`/`trao`.
        // Từ tiếng Anh đã gõ TRỌN (có trong từ điển 10k hoặc từ của người dùng) cũng là từ
        // đúng: `confirm␠` giữ nguyên, không thành `confirmed␠` (Tab vẫn hoàn tất như cũ).
        let typed_lower_s = typed_s.to_lowercase();
        let typed_lower: Vec<char> = typed_lower_s.chars().collect();
        let in_user_words = self
            .opts
            .english_words
            .iter()
            .any(|w| w.trim().eq_ignore_ascii_case(&typed_lower_s))
            || self
                .opts
                .style_words
                .iter()
                .any(|(w, _)| w.trim().eq_ignore_ascii_case(&typed_lower_s));
        undo_kept_ascii
            || post::restore_en::is_known_en_word(&typed_lower_s)
            || post::restore_en::en_words10k_contains(&typed_lower_s)
            || in_user_words
            || (self.word.active && validate::is_valid_word(&self.word.display))
            || (!self.word.active && validate::is_valid_word(&typed_lower))
            || (self.word.active
                && self.word.raw != restore_src
                && post::restore_en::is_real_english_word_for_undo(
                    &typed_s,
                    &self.opts.english_words,
                ))
    }

    fn resolve_vn_complete(
        &self,
        k: &KeyEvent,
        vi_on: bool,
        append: Option<char>,
    ) -> Option<VnCompletePlan> {
        if !vi_on || !self.opts.suggest_vn_complete || self.prediction_blocked() {
            return None;
        }
        if k.mods & keymap::MOD_SHIFT != 0 {
            return None;
        }
        if !self.word.active || self.word.display.len() < 2 {
            return None;
        }
        // P8/F3: username/id sau dấu chấm — KHÔNG hoàn tất.
        if self.word_after_id_boundary() {
            return None;
        }
        // Space (append) nghiêm ngặt hơn Tab: bỏ qua từ đã hoàn tác UniKey / gỡ dấu `z`/`0`,
        // từ EN đã biết hoặc âm tiết Việt hợp lệ để `try_vn_complete` không cướp quyền `try_english_complete`.
        if append.is_some() && self.should_skip_space_complete() {
            return None;
        }
        let typed: String = self.word.display.iter().collect::<String>().to_lowercase();
        // Nếu từ đang active là một từ tiếng Anh bị Telex fold nhầm (`should_restore` = true,
        // ví dụ `"see"` → `"sê"`, `"is"` → `"í"`, `"yes"` → `"yé"`, `"file"` → `"fỉle"`, `"user"` → `"úer"`)
        // và không phải từ cá nhân người dùng đã học trong `style_words`, nhường cho
        // `try_english_complete` xử lý thay vì hoàn tất nhầm thành từ tiếng Việt!
        if self.restorable()
            && !self
                .opts
                .style_words
                .iter()
                .any(|(w, _)| w.starts_with(&typed) && w != &typed)
        {
            return None;
        }
        // Space (append) nghiêm ngặt hơn Tab: từ ĐÃ là âm tiết hợp lệ
        // ("không", "đi"…) không được viết lại — người dùng gõ đúng rồi.
        if append.is_some() && validate::is_valid_word(&self.word.display) {
            return None;
        }
        // P7 (vòng 54): từ cá nhân (style_profile) tham gia ứng viên —
        // list rỗng (mặc định) → hành vi cũ byte-for-byte.
        // RSI-7: tính ngữ cảnh EN (từ ngay trước là từ tiếng Anh thật) cho cổng
        // ngôn ngữ — cùng cách `try_english_complete` tính `before_word`.
        let tail = self.sentence_tail(64);
        let prefix_char_count = tail.chars().count().saturating_sub(self.word.display.len());
        let before_word: String = tail.chars().take(prefix_char_count).collect();
        let en_context = post::restore_en::has_en_context(&before_word);
        let (candidates, meta) = post::predict::predict_prefix_candidates_with_meta(
            &typed,
            true,
            5,
            &self.opts.style_words,
            self.style_touches,
            en_context,
        );
        let (candidates, used_fallback) = if !candidates.is_empty() {
            (candidates, false)
        } else {
            (vec![post::suggest_vn::complete_vn_word(&typed)?], true)
        };
        let ghost_source = if used_fallback
            || meta.from_unacc
            || meta.has_ext
            || self.word.display.iter().all(|c| c.is_ascii())
        {
            GhostSource::Unshiftable
        } else if meta.personal {
            if meta.personal_hits_len == 1 {
                GhostSource::ViModeVnPersonal
            } else {
                GhostSource::Unshiftable
            }
        } else {
            GhostSource::ViModeVnStatic {
                en_allowed: meta.en_allowed,
            }
        };
        // Dữ liệu viết kiểu dấu cũ → chèn theo kiểu người dùng chọn (R2-120).
        let mut all_candidates: Vec<String> = candidates
            .iter()
            .map(|c| post::predict::restyle(c, self.opts.diacritic_style))
            .collect();
        let reject_context = typed.to_lowercase();
        let mut ghost_source = ghost_source;
        if !self.rejections.is_empty() {
            let orig_len = all_candidates.len();
            all_candidates.retain(|c| {
                !self
                    .rejections
                    .is_suppressed(&reject_context, &c.to_lowercase())
            });
            if all_candidates.is_empty() {
                return None;
            }
            if all_candidates.len() < orig_len
                || self
                    .rejections
                    .has_active_for_candidate(&all_candidates[0].to_lowercase())
            {
                ghost_source = GhostSource::Unshiftable;
            }
        }
        let completion = all_candidates[0].clone();
        let raw_sample: String = self.restore_source().iter().collect();
        let adapted = post::predict::adapt_capitalization(&raw_sample, &completion);
        let mut insert: Vec<char> = adapted.chars().collect();
        if let Some(c) = append {
            insert.push(c); // Space: hoàn tất + chính dấu cách (như restore-EN)
        }
        let out = self.emit(&insert);
        if out.len() > MAX_TEXT {
            return None;
        }
        Some(VnCompletePlan {
            delete: self.word.owned as u16,
            out,
            insert,
            all_candidates,
            completion,
            raw_sample,
            reject_context,
            typed_char_len: typed.chars().count(),
            ghost_source,
            personal_count: meta.personal_count,
            winner_weight: meta.winner_weight,
            second_weight: meta.second_weight,
            en_context,
        })
    }

    fn apply_vn_complete_plan(&mut self, plan: VnCompletePlan, append: Option<char>) -> Outcome {
        // P7 (vòng 54, Hook 2): học prediction-accept — ứng viên user bấm
        // Tab/Space nhận = tín hiệu "tôi hay dùng từ này" (đếm trên bản
        // lowercase chuẩn của completion, G8: chỉ từ + count). Tab chờ người dùng
        // chốt (`settle_predict`); Space đã chốt ngay trong phím này.
        if append.is_some() {
            self.note_accepted(&plan.completion, &plan.raw_sample, false);
            if self.style_enabled_for_learning() {
                self.rejections
                    .record_accept(&plan.reject_context, &plan.completion);
            }
        }
        // P10 — Dream RSI: accept tiết kiệm (completion − typed) ký tự.
        let saved = plan
            .completion
            .chars()
            .count()
            .saturating_sub(plan.typed_char_len) as u64;
        self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
        self.dream_rsi.chars_saved = self.dream_rsi.chars_saved.saturating_add(saved);
        self.word.clear();

        if append.is_none() {
            self.last_predict = Some(PredictCycle {
                inserted_glyphs: plan.out.len(),
                candidates: plan.all_candidates,
                current_index: 0,
                sample: plan.raw_sample,
                had_leading_space: false,
                continuation: false,
                rsi_accepts: 1,
                rsi_saved: saved,
                peak_glyphs: plan.out.len(),
                reject_context: plan.reject_context,
            });
        } else {
            self.last_predict = None;
        }

        // Document nhận bản đã encode (`out`), buffer câu nhận bản Unicode (`insert`).
        self.record(Tail::Replace {
            delete: plan.delete as usize,
            glyph: &plan.out,
            unicode: &plan.insert,
        });
        Outcome {
            action: Action::Replace {
                delete_count: plan.delete,
                insert: plan.out,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        }
    }

    fn try_vn_complete(
        &mut self,
        k: &KeyEvent,
        vi_on: bool,
        append: Option<char>,
    ) -> Option<Outcome> {
        let plan = self.resolve_vn_complete(k, vi_on, append)?;
        Some(self.apply_vn_complete_plan(plan, append))
    }

    fn resolve_context_prefix(
        &self,
        k: &KeyEvent,
        vi_on: bool,
    ) -> Option<(
        ContextPrefixPlan,
        String,
        u16,
        post::predict::GhostConfidenceInput,
        String,
    )> {
        if !self.opts.suggest_vn_complete
            || self.prediction_blocked()
            || (k.mods & keymap::MOD_SHIFT != 0)
            || self.word_after_id_boundary()
        {
            return None;
        }
        let (typed, sample, delete, cur_unicode_len) = if vi_on {
            if self.word.is_empty() {
                return None;
            }
            let del = if self.word.active {
                self.word.owned as u16
            } else {
                self.word.pending_delete()
            };
            let restore_src = self.restore_source();
            let raw_sample: String = restore_src.iter().collect();
            let cur_len = if self.word.active {
                self.word.display.len()
            } else {
                self.word.passed.len()
            };
            let typed_s = if self.word.active {
                if self.restorable() {
                    raw_sample.clone()
                } else {
                    self.word.display.iter().collect()
                }
            } else {
                self.word.passed.iter().collect()
            };
            (typed_s, raw_sample, del, cur_len)
        } else {
            let mut end = self.sentence.len();
            while end > 0 && self.sentence[end - 1].is_ascii_alphabetic() {
                end -= 1;
            }
            let cur_len = self.sentence.len() - end;
            if cur_len == 0 || cur_len > self.recent.len() {
                return None;
            }
            let typed_s: String = self.sentence[end..].iter().collect();
            (typed_s.clone(), typed_s, cur_len as u16, cur_len)
        };
        let typed_char_len = typed.chars().count();
        if typed_char_len == 0 || cur_unicode_len == 0 {
            return None;
        }
        let word_start = self.sentence.len().checked_sub(cur_unicode_len)?;
        if word_start == 0 || !matches!(self.sentence[word_start - 1], ' ' | '\t') {
            return None;
        }
        let tail_start = word_start.saturating_sub(64);
        let prev_tail: String = self.sentence[tail_start..word_start].iter().collect();
        let meta = post::predict::complete_context_prefix_with_meta(
            &prev_tail,
            &typed,
            &self.opts.style_words,
            5,
        )?;
        let prev1_lower = prev_tail
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_lowercase();
        let typed_lower = typed.to_lowercase();
        let reject_context = format!("{prev1_lower} {typed_lower}");
        let mut candidates: Vec<String> = meta
            .candidates
            .iter()
            .map(|c| post::predict::restyle(c, self.opts.diacritic_style))
            .collect();
        if !self.rejections.is_empty() {
            candidates.retain(|c| {
                !self
                    .rejections
                    .is_suppressed(&reject_context, &c.to_lowercase())
            });
            if candidates.is_empty() {
                return None;
            }
        }
        let completion = candidates[0].clone();
        let adapted = post::predict::adapt_capitalization(&sample, &completion);
        let insert: Vec<char> = adapted.chars().collect();
        let out = self.emit(&insert);
        if out.len() > MAX_TEXT {
            return None;
        }
        let ghost = appended_part(&self.recent, delete, &out)?;
        let cand_lower = completion.to_lowercase();
        let penalty = self.rejections.penalty_for(&reject_context, &cand_lower);
        let typed_is_complete_en_word = post::restore_en::is_complete_en_word(&typed_lower);
        let input = post::predict::GhostConfidenceInput {
            kind: post::predict::GhostKind::ContextPrefix,
            typed_chars: typed_char_len,
            suffix_chars: ghost.chars().count(),
            suffix_starts_with_space: ghost.starts_with(' '),
            suffix_is_ascii: ghost.is_ascii(),
            suffix_words: ghost.split_whitespace().count(),
            has_diacritic: !typed.is_ascii() || !cand_lower.is_ascii(),
            typed_is_valid_vn_syllable: self.word.active
                && validate::is_valid_word(&self.word.display),
            typed_is_complete_en_word,
            candidate_count: meta.candidate_count,
            personal_count: meta.personal_count,
            winner_weight: meta.winner_weight,
            second_weight: meta.second_weight,
            key_words: meta.key_words,
            is_chained: false,
            vi_on,
            en_context: post::restore_en::has_en_context(&prev_tail),
            at_word_boundary: false,
            rejection_penalty: penalty,
        };
        let score = post::predict::ghost_confidence_score(&input);
        if score < self.predict_min_confidence {
            return None;
        }
        let plan = ContextPrefixPlan {
            delete,
            out,
            insert,
            candidates,
            completion,
            sample,
            reject_context,
            typed_char_len,
        };
        Some((plan, ghost, score, input, cand_lower))
    }

    fn apply_context_prefix_plan(&mut self, plan: ContextPrefixPlan) -> Outcome {
        let saved = plan
            .completion
            .chars()
            .count()
            .saturating_sub(plan.typed_char_len) as u64;
        self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
        self.dream_rsi.chars_saved = self.dream_rsi.chars_saved.saturating_add(saved);
        self.word.clear();
        self.last_predict = Some(PredictCycle {
            inserted_glyphs: plan.out.len(),
            candidates: plan.candidates,
            current_index: 0,
            sample: plan.sample,
            had_leading_space: false,
            continuation: false,
            rsi_accepts: 1,
            rsi_saved: saved,
            peak_glyphs: plan.out.len(),
            reject_context: plan.reject_context,
        });
        self.record(Tail::Replace {
            delete: plan.delete as usize,
            glyph: &plan.out,
            unicode: &plan.insert,
        });
        Outcome {
            action: Action::Replace {
                delete_count: plan.delete,
                insert: plan.out,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        }
    }

    fn try_tab_word_or_context_complete(&mut self, k: &KeyEvent, vi_on: bool) -> Option<Outcome> {
        let ctx_prefix = self.resolve_context_prefix(k, vi_on);
        let ctx_personal = ctx_prefix
            .as_ref()
            .is_some_and(|(_, _, _, input, _)| input.personal_count >= 1);
        if ctx_personal {
            if let Some((plan, _, _, _, _)) = ctx_prefix {
                return Some(self.apply_context_prefix_plan(plan));
            }
        }
        let word_cleared = self.strategy() == Strategy::Passthrough;
        let vn_plan = if !word_cleared {
            self.resolve_vn_complete(k, vi_on, None)
        } else {
            None
        };
        let en_plan = if vn_plan.is_none() {
            self.resolve_english_complete(k, vi_on, None)
        } else {
            None
        };
        let has_personal_word = vn_plan.as_ref().is_some_and(|p| p.personal_count >= 1)
            || en_plan.as_ref().is_some_and(|p| p.personal_count >= 1);
        if !has_personal_word {
            if let Some((plan, _, _, _, _)) = ctx_prefix {
                return Some(self.apply_context_prefix_plan(plan));
            }
        }
        if let Some(plan) = vn_plan {
            return Some(self.apply_vn_complete_plan(plan, None));
        }
        if let Some(plan) = en_plan {
            return Some(self.apply_en_complete_plan(plan, None));
        }
        None
    }

    fn has_context_prefix_key(&self, vi_on: bool) -> bool {
        let cur_len = if vi_on {
            if self.word.active {
                self.word.display.len()
            } else {
                self.word.passed.len()
            }
        } else {
            let mut end = self.sentence.len();
            while end > 0 && self.sentence[end - 1].is_ascii_alphabetic() {
                end -= 1;
            }
            self.sentence.len() - end
        };
        let Some(word_start) = self.sentence.len().checked_sub(cur_len) else {
            return false;
        };
        if cur_len == 0 || word_start == 0 || !matches!(self.sentence[word_start - 1], ' ' | '\t') {
            return false;
        }
        let tab = KeyEvent {
            vk: keymap::vk::TAB,
            ch: '\t' as u32,
            key_down: true,
            ..KeyEvent::default()
        };
        if !self.opts.style_words.is_empty() {
            return self.resolve_context_prefix(&tab, vi_on).is_some();
        }
        let mut p1_end = word_start;
        while p1_end > 0 && matches!(self.sentence[p1_end - 1], ' ' | '\t') {
            p1_end -= 1;
        }
        if p1_end == 0 || matches!(self.sentence[p1_end - 1], '\n' | '\r') {
            return false;
        }
        let mut p1_start = p1_end;
        while p1_start > 0 && !self.sentence[p1_start - 1].is_whitespace() {
            p1_start -= 1;
        }
        let mut b1 = [0u8; 64];
        let mut n1 = 0usize;
        for &ch in &self.sentence[p1_start..p1_end] {
            if !ch.is_ascii() || n1 >= b1.len() {
                return self.resolve_context_prefix(&tab, vi_on).is_some();
            }
            b1[n1] = (ch as u8).to_ascii_lowercase();
            n1 += 1;
        }
        let prev1 = std::str::from_utf8(&b1[..n1]).unwrap_or("");
        let has1 = post::predict::context1_next_words().contains_key(prev1);
        let has2 = if p1_start > 0 && self.sentence[p1_start - 1] == ' ' {
            let mut p2_end = p1_start - 1;
            while p2_end > 0 && matches!(self.sentence[p2_end - 1], ' ' | '\t') {
                p2_end -= 1;
            }
            let mut p2_start = p2_end;
            while p2_start > 0 && !self.sentence[p2_start - 1].is_whitespace() {
                p2_start -= 1;
            }
            let p2_len = p2_end - p2_start;
            let mut b2 = [0u8; 128];
            if p2_len > 0 && p2_len + 1 + n1 <= b2.len() {
                let mut n2 = 0usize;
                for &ch in &self.sentence[p2_start..p2_end] {
                    if !ch.is_ascii() {
                        return self.resolve_context_prefix(&tab, vi_on).is_some();
                    }
                    b2[n2] = (ch as u8).to_ascii_lowercase();
                    n2 += 1;
                }
                b2[n2] = b' ';
                n2 += 1;
                b2[n2..n2 + n1].copy_from_slice(&b1[..n1]);
                n2 += n1;
                let prev2 = std::str::from_utf8(&b2[..n2]).unwrap_or("");
                post::predict::context2_next_words().contains_key(prev2)
            } else {
                false
            }
        } else {
            false
        };
        if has1 || has2 {
            self.resolve_context_prefix(&tab, vi_on).is_some()
        } else {
            false
        }
    }

    fn resolve_cycle_predict(&self) -> Option<CyclePlan> {
        let cycle = self.last_predict.as_ref()?;
        if cycle.candidates.len() <= 1 {
            return None;
        }
        let next_idx = (cycle.current_index + 1) % cycle.candidates.len();
        let cand = &cycle.candidates[next_idx];
        let adapted = if cycle.continuation {
            post::predict::adapt_continuation_case(&cycle.sample, cand)
        } else {
            post::predict::adapt_capitalization(&cycle.sample, cand)
        };
        let mut insert_chars: Vec<char> = Vec::new();
        if cycle.had_leading_space {
            insert_chars.push(' ');
        }
        insert_chars.extend(adapted.chars());

        let out = self.emit(&insert_chars);
        if out.len() > MAX_TEXT {
            return None;
        }
        Some(CyclePlan {
            delete: cycle.inserted_glyphs as u16,
            out,
            insert_chars,
            next_idx,
            cand_char_len: cand.chars().count(),
        })
    }

    /// P6 Text Prediction: Duyệt vòng các ứng viên thay thế khi nhấn Tab liên tiếp.
    fn try_cycle_predict(&mut self) -> Option<Outcome> {
        let plan = self.resolve_cycle_predict()?;
        let cycle = self.last_predict.as_mut()?;
        let seen_glyphs = cycle.peak_glyphs.max(cycle.inserted_glyphs) as u64;
        cycle.peak_glyphs = cycle.peak_glyphs.max(plan.out.len());
        cycle.inserted_glyphs = plan.out.len();
        cycle.current_index = plan.next_idx;
        let gained = (plan.cand_char_len as u64).saturating_sub(seen_glyphs);
        cycle.rsi_saved += gained;
        // P10 — Dream RSI: cycle sang candidate dài hơn = tiết kiệm thêm
        // (cand mới − phần đã chèn của candidate cũ).
        // Duyệt vòng không phải lượt nhận mới: `accepts` đếm một lần cho cả vòng.

        self.dream_rsi.chars_saved = self.dream_rsi.chars_saved.saturating_add(gained);

        self.record(Tail::Replace {
            delete: plan.delete as usize,
            glyph: &plan.out,
            unicode: &plan.insert_chars,
        });

        // WORD_END: mỗi ứng viên là text đã chốt (adapter commit ngay, như lần
        // hoàn tất đầu) — không để composition mở chứa cả cụm ứng viên.
        Some(Outcome {
            action: Action::Replace {
                delete_count: plan.delete,
                insert: plan.out,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        })
    }

    /// RSI-4: văn bản trước con trỏ = ứng viên vừa nhận + đúng MỘT ký tự trắng.
    fn space_right_after_accept(&self) -> bool {
        let Some(acc) = self.last_accepted.as_deref() else {
            return false;
        };
        let n = self.sentence.len();
        let acc: Vec<char> = acc.chars().collect();
        n > acc.len()
            && self.sentence[n - 1].is_whitespace()
            && self.sentence[n - 1 - acc.len()..n - 1]
                .iter()
                .zip(&acc)
                .all(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
    }

    /// `ask`: ai hỏi (RSI-4 — ngưỡng tin cậy chỉ áp cho chữ mờ; Tab nhất quán với chữ mờ đang hiện).
    fn resolve_next_phrase_matches(
        &self,
        vi_on: bool,
        word_cleared: bool,
        ask: PhraseAsk,
    ) -> Option<NextPhraseMatches> {
        if self.prediction_blocked() || !self.opts.suggest_vn_complete {
            return None;
        }
        // RSI-4 (P0-8 §6 M3 — ngưỡng tin cậy; chủ repo chọn 2026-11-29: phương án B + "Tab vẫn chèn"):
        // CHỮ MỜ cụm BẢNG TĨNH ngay sau dấu cách người dùng TỰ gõ ("chúc bạn " → "một ngày tốt lành")
        // đúng 0/~850 lần trên corpus dev + eval (≈ 1/4 chữ mờ sai) ⇒ không vẽ; chỉ cụm CÁ NHÂN (người
        // dùng từng gõ) được vẽ ở đó. Tab: chữ mờ cá nhân đang hiện ⇒ chèn ĐÚNG nó (R2-173); không có
        // chữ mờ ⇒ vẫn dự đoán như R2-120 ("Thank you " + Tab → "very much"). Ctrl+Space không đổi.
        // Không áp ngay sau khi nhận + một dấu cách (chuỗi R2-173) và ở cuối từ (không dấu cách).
        let word_start_gate = ask != PhraseAsk::CtrlSpace
            && self.sentence.last().is_some_and(|c| c.is_whitespace())
            && !self.space_right_after_accept();
        let mut sentence_tail = self.sentence_tail(64);
        if sentence_tail.trim().is_empty() {
            return None;
        }
        // Ở Mode VI (`vi_on == true`), khi người dùng đang gõ câu tiếng Anh mà từ cuối
        // chưa bấm Space bị Telex fold nhầm (ví dụ `"looking forward"` → `"looking fỏwad"`,
        // `"in order"` → `"in ỏder"`, `"feel free"` → `"feel frê"`, `"i would"` → `"i ưould"`),
        // khôi phục từ cuối về `raw` để khớp chính xác bảng mẫu câu tiếng Anh `en_phrases.tsv`
        // và hoàn nguyên luôn từ đó trong cùng một `Action::Replace`!
        let restore_active_en = !word_cleared && vi_on && self.word.active && self.restorable();
        let restore_raw_chars = restore_active_en.then(|| self.restore_source());
        if let Some(ref raw_chars) = restore_raw_chars {
            let disp_str: String = self.word.display.iter().collect();
            let raw_str: String = raw_chars.iter().collect();
            if let Some(prefix) = sentence_tail.strip_suffix(&disp_str) {
                sentence_tail = format!("{prefix}{raw_str}");
            }
        }
        let personal_only = word_start_gate
            .then(|| {
                post::predict::predict_next_phrase_matches_personal_only(
                    &sentence_tail,
                    5,
                    &self.opts.style_words,
                )
            })
            .filter(|m| !m.is_empty());
        let matches = if let Some(m) = personal_only {
            m
        } else {
            post::predict::predict_next_phrase_matches_with_personal(
                &sentence_tail,
                5,
                &self.opts.style_words,
            )
        };
        Some(NextPhraseMatches {
            sentence_tail,
            restore_raw_chars,
            matches,
        })
    }

    fn format_next_phrase(
        &self,
        pm: &NextPhraseMatches,
        min_key_words: usize,
        word_cleared: bool,
    ) -> Option<NextPhrasePlan> {
        if pm
            .matches
            .first()
            .is_none_or(|m| m.key_words < min_key_words)
        {
            return None;
        }
        let matched_kw = pm.matches[0].key_words;
        let mut rev = pm.sentence_tail.split_whitespace().rev();
        let last_word = rev.next().unwrap_or("");
        let prev_word = (matched_kw >= 2).then(|| rev.next()).flatten();
        let reject_context = match prev_word {
            Some(prev) => format!("{prev} {last_word}").to_lowercase(),
            None => last_word.to_lowercase(),
        };
        let mut candidates: Vec<String> = pm
            .matches
            .iter()
            .map(|m| post::predict::restyle(&m.prediction, self.opts.diacritic_style))
            .collect();
        if !self.rejections.is_empty() {
            candidates.retain(|c| {
                !self
                    .rejections
                    .is_suppressed(&reject_context, &c.to_lowercase())
            });
            if candidates.is_empty() {
                return None;
            }
        }
        let adapted = post::predict::adapt_continuation_case(last_word, &candidates[0]);

        let had_leading_space = !pm.sentence_tail.ends_with(char::is_whitespace);
        let mut phrase: Vec<char> = Vec::new();
        if had_leading_space {
            phrase.push(' ');
        }
        phrase.extend(adapted.chars());
        let phrase_glyphs = self.glyph_count(&phrase);

        // Từ đang mở: chốt nguyên trạng (active → phần hiển thị hoặc raw nếu là từ EN bị fold;
        // chưa biến đổi → ký tự đã PASS) rồi nối cụm vào sau, trong cùng một Replace.
        let (delete, insert) = if word_cleared || self.word.is_empty() {
            (0usize, phrase)
        } else if self.word.active {
            let mut text = if let Some(ref raw_chars) = pm.restore_raw_chars {
                raw_chars.clone()
            } else {
                self.word.display.clone()
            };
            text.extend(phrase);
            (self.word.owned, text)
        } else {
            let mut text = self.word.passed.clone();
            text.extend(phrase);
            (usize::from(self.word.pending_delete()), text)
        };
        let out = self.emit(&insert);
        if out.len() > MAX_TEXT {
            return None;
        }
        let (personal_count, key_words, winner_weight) = pm
            .matches
            .iter()
            .find(|m| {
                post::predict::restyle(&m.prediction, self.opts.diacritic_style) == candidates[0]
            })
            .map(|m| (m.personal_count, m.key_words, m.weight))
            .unwrap_or((
                pm.matches[0].personal_count,
                matched_kw,
                pm.matches[0].weight,
            ));
        Some(NextPhrasePlan {
            delete: delete as u16,
            out,
            insert,
            phrase_glyphs,
            candidates,
            last_word: last_word.to_string(),
            reject_context,
            had_leading_space,
            key_words,
            personal_count,
            winner_weight,
        })
    }

    fn apply_next_phrase_plan(&mut self, plan: NextPhrasePlan) -> Outcome {
        self.word.clear();
        // P10 — Dream RSI: nhận cụm next-phrase (Space/dấu sau từ) = tiết kiệm
        // nguyên phần glyph engine chèn (phrase, gồm cả space engine thêm).
        self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
        self.dream_rsi.chars_saved = self
            .dream_rsi
            .chars_saved
            .saturating_add(plan.phrase_glyphs as u64);

        // P7: học khi người dùng chốt (`settle_predict`).
        self.last_predict = Some(PredictCycle {
            inserted_glyphs: plan.phrase_glyphs,
            candidates: plan.candidates,
            current_index: 0,
            sample: plan.last_word,
            had_leading_space: plan.had_leading_space,
            continuation: true,
            rsi_accepts: 1,
            rsi_saved: plan.phrase_glyphs as u64,
            peak_glyphs: plan.phrase_glyphs,
            reject_context: plan.reject_context,
        });

        self.record(Tail::Replace {
            delete: plan.delete as usize,
            glyph: &plan.out,
            unicode: &plan.insert,
        });

        Outcome {
            action: Action::Replace {
                delete_count: plan.delete,
                insert: plan.out,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        }
    }

    /// P6 Text Prediction: Dự đoán cụm từ tiếp theo theo ngữ cảnh (Next-Word / Phrase Prediction).
    ///
    /// `min_key_words`: khoá ngữ cảnh khớp tốt nhất phải có ít nhất ngần ấy từ
    /// (2 = lượt chạy TRƯỚC hoàn tất tiền tố, 1 = lượt dự phòng sau cùng).
    ///
    /// Chạy được cả khi từ cuối **vừa gõ xong, chưa có dấu cách** (`Kính gửi`+Tab,
    /// `Thank you`+Tab — R2-120): từ đang mở được chốt nguyên trạng trong cùng một
    /// `Replace` (xoá đúng phần engine đã đưa vào document rồi chèn lại từ + " " +
    /// cụm) — cùng hình dạng action với Tab hoàn tất từ nên mọi adapter/strategy
    /// áp được như nhau.
    fn sentence_has_two_words(&self) -> bool {
        let start = self.sentence.len().saturating_sub(64);
        let slice = &self.sentence[start..];
        let mut end = slice.len();
        while end > 0 && matches!(slice[end - 1], ' ' | '\t') {
            end -= 1;
        }
        let Some(ws) = slice[..end].iter().rposition(|c| c.is_whitespace()) else {
            return false;
        };
        slice[..ws].iter().any(|c| !c.is_whitespace())
    }

    fn try_predict_next_phrase(
        &mut self,
        k: &KeyEvent,
        vi_on: bool,
        min_key_words: usize,
    ) -> Option<Outcome> {
        if k.mods & keymap::MOD_SHIFT != 0 {
            return None;
        }
        if min_key_words >= 2 && !self.sentence_has_two_words() {
            return None;
        }
        let ask = if k.is_ctrl_space() {
            PhraseAsk::CtrlSpace
        } else {
            PhraseAsk::Tab
        };
        let pm = self.resolve_next_phrase_matches(vi_on, false, ask)?;
        let plan = self.format_next_phrase(&pm, min_key_words, false)?;
        Some(self.apply_next_phrase_plan(plan))
    }

    fn resolve_english_complete(
        &self,
        k: &KeyEvent,
        vi_on: bool,
        append: Option<char>,
    ) -> Option<EnCompletePlan> {
        if self.prediction_blocked() {
            return None;
        }
        if vi_on && !self.opts.auto_restore_english {
            return None;
        }
        // Mode EN: chỉ Tab/Ctrl+Space khi dự đoán bật. Space không bao giờ viết lại chữ —
        // người dùng tắt tiếng Việt để gõ đúng chữ mình gõ (`func impl cfg`, tên riêng),
        // và Tab không tự nhận khi dự đoán tắt (thụt lề IDE, chuyển ô Excel — R2-144).
        if !vi_on && (!self.opts.suggest_vn_complete || append.is_some()) {
            return None;
        }
        if k.mods & keymap::MOD_SHIFT != 0 {
            return None;
        }
        // P8/F3 (vòng 55): username/id sau dấu chấm — KHÔNG hoàn tất EN
        // (`t.ho` + Space phải giữ `t.ho `, không ra `t.horse `).
        if self.word_after_id_boundary() {
            return None;
        }
        let space_mode = append.is_some();
        let prediction_on = self.opts.suggest_vn_complete;

        // Trích xuất `(typed, folded, delete_count, en_context)` cho cả Mode VI và Mode EN:
        let (typed, folded, delete, en_context) = if vi_on {
            // `sort`+Ctrl+Space khi dự đoán tắt: nhường bước khôi phục về từ gốc (không
            // kéo dài thành `sorted`); các từ khác vẫn hoàn tất theo yêu cầu (`ebit` → `EBITDA`).
            // E250: từ đã hiện sẵn nguyên văn cũng vậy.
            if k.is_ctrl_space()
                && !prediction_on
                && self.word.active
                && (self.restorable()
                    || (self.word.display == self.word.raw
                        && self.is_typed_english_word(&self.word.raw)))
            {
                return None;
            }
            if !self.word.active && !space_mode && !k.is_ctrl_space() && !prediction_on {
                return None;
            }
            if self.word.is_empty() || self.word.raw.len() < 2 {
                return None;
            }
            let restore_src = self.restore_source();
            let typed_s: String = restore_src.iter().collect();
            if space_mode && self.should_skip_space_complete() {
                return None;
            }
            let folded_s: String = if self.word.active {
                self.word.display.iter().collect()
            } else {
                typed_s.clone()
            };
            let del = if self.word.active {
                self.word.owned as u16
            } else {
                self.word.pending_delete()
            };
            let tail = self.sentence_tail(64);
            let cur_len = if self.word.active {
                self.word.display.len()
            } else {
                self.word.passed.len()
            };
            let prefix_char_count = tail.chars().count().saturating_sub(cur_len);
            let before_word: String = tail.chars().take(prefix_char_count).collect();
            let en_ctx = post::restore_en::has_en_context(&before_word);
            (typed_s, folded_s, del, en_ctx)
        } else {
            // Mode EN (`!vi_on`): các phím chữ đã đi qua `note_pass` vào `self.sentence` / `self.recent`.
            // Tách từ tiếng Anh ASCII ngay sát trước con trỏ.
            let mut end = self.sentence.len();
            while end > 0 && self.sentence[end - 1].is_ascii_alphabetic() {
                end -= 1;
            }
            let word_len = self.sentence.len() - end;
            if word_len < 2 || word_len > self.recent.len() {
                return None;
            }
            if end > 0
                && !matches!(
                    self.sentence[end - 1],
                    ' ' | '\t' | '\n' | '\r' | '(' | '[' | '"' | '\''
                )
            {
                return None;
            }
            let typed_s: String = self.sentence[end..].iter().collect();
            (typed_s.clone(), typed_s, word_len as u16, true)
        };

        let (candidates, en_meta) = if prediction_on {
            post::restore_en::complete_word_candidates_with_meta(
                &typed.to_lowercase(),
                &folded.to_lowercase(),
                &self.opts.english_words,
                &self.opts.style_words,
                self.style_touches,
                vi_on,
                space_mode,
                en_context,
                5,
            )
        } else {
            let mut en_words: Vec<String> = self
                .opts
                .style_words
                .iter()
                .map(|(w, _)| w.clone())
                .collect();
            en_words.extend(self.opts.english_words.iter().cloned());
            let cands: Vec<String> = post::restore_en::complete_word(
                &typed.to_lowercase(),
                &folded.to_lowercase(),
                &en_words,
            )
            .into_iter()
            .collect();
            (
                cands,
                post::restore_en::EnWinnerMeta {
                    tier: u8::MAX,
                    allow_full_en: false,
                    winner_weight: 0,
                    second_weight: 0,
                    personal_count: 0,
                },
            )
        };
        let mut candidates = candidates;
        if candidates.is_empty() {
            return None;
        }
        let completion_pre = &candidates[0];
        let personal_count = if en_meta.tier == 0 {
            if en_meta.personal_count > 1 {
                en_meta.personal_count
            } else if en_meta.personal_count == 1
                && self
                    .opts
                    .english_words
                    .iter()
                    .any(|w| w.eq_ignore_ascii_case(completion_pre))
            {
                post::predict::PERSONAL_STRONG_MIN_COUNT
            } else {
                en_meta.personal_count
            }
        } else {
            0
        };
        let weak_personal = personal_count < post::predict::PERSONAL_STRONG_MIN_COUNT;
        let ghost_source = if !prediction_on {
            GhostSource::Unshiftable
        } else if !vi_on {
            match en_meta.tier {
                0 => GhostSource::EnModeTier0 {
                    weak: weak_personal,
                },
                2 | 3 => GhostSource::EnModeStatic,
                _ => GhostSource::Unshiftable,
            }
        } else if !self.word.active {
            match en_meta.tier {
                0 => GhostSource::ViModeEnTier0 {
                    weak: weak_personal,
                },
                2 | 3 if en_meta.allow_full_en => GhostSource::ViModeEnStatic { en_context },
                _ => GhostSource::Unshiftable,
            }
        } else {
            GhostSource::Unshiftable
        };
        let reject_context = typed.to_lowercase();
        let mut ghost_source = ghost_source;
        if prediction_on
            && append.is_none()
            && !self.rejections.is_empty()
            && !candidates.is_empty()
        {
            let orig_len = candidates.len();
            candidates.retain(|c| {
                !self
                    .rejections
                    .is_suppressed(&reject_context, &c.to_lowercase())
            });
            if candidates.is_empty() {
                return None;
            }
            if candidates.len() < orig_len
                || self
                    .rejections
                    .has_active_for_candidate(&candidates[0].to_lowercase())
            {
                ghost_source = GhostSource::Unshiftable;
            }
        }
        if candidates.is_empty() {
            return None;
        }
        // Chỉ có đúng từ đã gõ: Tab không thêm gì — để ranh giới từ trả từ gốc rồi Tab tới app
        // (chuyển ô, thụt lề) thay vì nuốt phím. Chỉ khi ranh giới chắc chắn trả từ gốc.
        if candidates.len() == 1
            && candidates[0].eq_ignore_ascii_case(&typed)
            && (!vi_on || self.restorable())
        {
            return None;
        }
        let completion = candidates[0].clone();
        let adapted = post::predict::adapt_capitalization(&typed, &completion);
        let mut insert: Vec<char> = adapted.chars().collect();
        if let Some(c) = append {
            insert.push(c); // Space: hoàn tất + dấu cách
        }
        let out = self.emit(&insert);
        if out.len() > MAX_TEXT {
            return None;
        }
        let saved = completion
            .chars()
            .count()
            .saturating_sub(typed.chars().count());
        let typed_is_complete_en_word =
            post::restore_en::is_complete_en_word(&typed.to_lowercase());
        Some(EnCompletePlan {
            delete,
            out,
            insert,
            candidates,
            completion,
            typed,
            reject_context,
            saved,
            ghost_source,
            personal_count,
            winner_weight: en_meta.winner_weight,
            second_weight: en_meta.second_weight,
            typed_is_complete_en_word,
            en_context,
        })
    }

    fn apply_en_complete_plan(&mut self, plan: EnCompletePlan, append: Option<char>) -> Outcome {
        // P7 Hook 2: Tab chờ người dùng chốt (`settle_predict`); Space chốt ngay.
        if append.is_some() {
            self.note_accepted(&plan.completion, &plan.typed, false);
            if self.style_enabled_for_learning() {
                self.rejections
                    .record_accept(&plan.reject_context, &plan.completion);
            }
        }
        // P10 — Dream RSI: EN accept tiết kiệm ký tự khi hoàn tất từ dài hơn chuỗi đã gõ.
        if plan.saved > 0 {
            self.dream_rsi.accepts = self.dream_rsi.accepts.saturating_add(1);
            self.dream_rsi.chars_saved =
                self.dream_rsi.chars_saved.saturating_add(plan.saved as u64);
        }
        self.word.clear();

        if append.is_none() {
            self.last_predict = Some(PredictCycle {
                inserted_glyphs: plan.out.len(),
                candidates: plan.candidates,
                current_index: 0,
                sample: plan.typed,
                had_leading_space: false,
                continuation: false,
                rsi_accepts: u64::from(plan.saved > 0),
                rsi_saved: plan.saved as u64,
                peak_glyphs: plan.out.len(),
                reject_context: plan.reject_context,
            });
        } else {
            self.last_predict = None;
        }

        // Document nhận bản đã encode (`out`), buffer câu nhận bản Unicode (`insert`).
        self.record(Tail::Replace {
            delete: plan.delete as usize,
            glyph: &plan.out,
            unicode: &plan.insert,
        });
        Outcome {
            action: Action::Replace {
                delete_count: plan.delete,
                insert: plan.out,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        }
    }

    /// **Tab gợi ý hoàn tất từ tiếng Anh** (2026-10-02): từ đang gõ đã bị
    /// transform (word active), chuỗi gõ là tiền tố nghiêm ngặt của một từ EN
    /// thông dụng (`post/restore_en::complete_word`) và fold không đụng âm
    /// tiết Việt thông dụng → thay toàn bộ từ bằng từ hoàn chỉnh và đóng từ.
    /// Macro có ưu tiên cao hơn (đã chạy trước trong `key()`); `Shift`+Tab =
    /// phím hệ thống (S9) — không đụng.
    fn try_english_complete(
        &mut self,
        k: &KeyEvent,
        vi_on: bool,
        append: Option<char>,
    ) -> Option<Outcome> {
        let plan = self.resolve_english_complete(k, vi_on, append)?;
        Some(self.apply_en_complete_plan(plan, append))
    }

    /// ESC: khôi phục chuỗi đã gõ (bug B5 / PLAN §8 "ESC khôi phục").
    fn on_escape(&mut self) -> Outcome {
        if !self.word.active {
            return Outcome::pass();
        }
        // E47: raw đã bị Backspace dựng lại thành chuỗi tổng hợp — ESC không có
        // "chuỗi đã gõ" thật để trả; giữ nguyên phần hiển thị trong document và
        // trong buffer câu (không record — buffer câu đã đúng phần hiển thị),
        // đóng từ; phím ESC vẫn bị nuốt để composition đóng sạch như ESC thường.
        if self.word.rebuilt || self.is_intentional_tone_strip() {
            self.word.clear();
            return Outcome {
                action: Action::Commit { insert: Vec::new() },
                preedit: Vec::new(),
                flags: FLAG_CONSUMED | FLAG_WORD_END,
                cursor_left: 0,
            };
        }
        let raw = self.restore_source();
        let delete = self.word.owned as u16;
        self.word.clear();
        // Document nhận đúng chuỗi gõ (không encode) → glyph = Unicode.
        self.record(Tail::Replace {
            delete: delete as usize,
            glyph: &raw,
            unicode: &raw,
        });
        Outcome {
            action: Action::Restore {
                delete_count: delete,
                insert: raw,
            },
            preedit: Vec::new(),
            flags: FLAG_CONSUMED | FLAG_WORD_END,
            cursor_left: 0,
        }
    }

    /// Backspace: từ đang active → xoá **ký tự cuối đang hiển thị** (như UniKey
    /// `processBackspace`, R2-55); chưa active → bỏ ký tự đã PASS.
    ///
    /// Dấu thanh nằm trên ký tự vừa xoá thì mất theo; còn lại dời về đúng chỗ của phần còn
    /// lại (`tiếng` → `tiến`, `hoán` → `hoá`, kiểu cũ `hóan` → `hóa`). `raw` được dựng lại
    /// thành chuỗi phím gõ ra đúng chữ còn lại (`method::keys_for`) để phím gõ tiếp vẫn biến
    /// đổi đúng. Bản cũ bỏ **phím** cuối rồi fold lại: `ass`+BS → `á` (thêm dấu), `tiếng`+BS →
    /// `tiêng`, xoá `được` (`dduwowcj`) cần 8 lần Backspace.
    fn on_backspace(&mut self) -> Outcome {
        if self.word.active {
            let delete = self.word.owned as u16;
            // LOOP-5b: dựng lại trên chính bộ đệm của từ (giữ dung lượng) — Backspace không cấp phát.
            let mut target = std::mem::take(&mut self.word.display);
            target.pop();
            transform::tone::normalize_tone(&mut target, self.opts.diacritic_style);
            if target.is_empty() {
                self.word.display = target;
                self.word.clear();
                self.record(Tail::Replace {
                    delete: delete as usize,
                    glyph: &[],
                    unicode: &[],
                });
                return Outcome {
                    action: Action::Replace {
                        delete_count: delete,
                        insert: Vec::new(),
                    },
                    preedit: Vec::new(),
                    flags: FLAG_CONSUMED,
                    cursor_left: 0,
                };
            }
            let out = self.emit_out(&target);
            if out.len() > MAX_TEXT {
                // Dời dấu thanh ở bảng mã tổ hợp không làm từ dài thêm, nhưng giữ lưới an
                // toàn: không vừa result → thôi sở hữu từ, app tự xoá 1 ký tự như thường.
                self.word.display = target;
                self.word.clear();
                self.record(Tail::Pop);
                return Outcome::pass();
            }
            let mut raw = std::mem::take(&mut self.word.raw);
            let (found, rebuilt) = if self.word.identifier {
                // E50: trong chế độ định danh không bao giờ dùng `keys_for` tổng hợp
                // (tránh biến `"TextVN"` sau BS thành `"Texxt"` khi gõ tiếp).
                raw.clear();
                raw.extend_from_slice(&target);
                (true, false)
            } else if self.keeps_typed_keys(&raw, &target) {
                raw.truncate(target.len());
                (true, false)
            } else {
                let ok = method::keys_for_into(
                    &target,
                    self.opts.method,
                    self.opts.diacritic_style,
                    |k, o| self.fold_keys_into(k, o),
                    &mut raw,
                );
                (ok && raw.len() <= MAX_WORD_KEYS, true)
            };
            if !found {
                // Không có chuỗi phím nào gõ ra đúng chữ còn lại (chữ literal hiếm như `uo`
                // sau `uoww`): giữ chữ trong document, thôi sở hữu từ (như bung gõ tắt).
                self.word.raw = raw;
                self.word.clear();
                self.record(Tail::Replace {
                    delete: delete as usize,
                    glyph: &out,
                    unicode: &target,
                });
                target.clear();
                self.word.display = target;
                return Outcome {
                    action: Action::Replace {
                        delete_count: delete,
                        insert: out,
                    },
                    preedit: Vec::new(),
                    flags: FLAG_CONSUMED | FLAG_WORD_END,
                    cursor_left: 0,
                };
            }
            // `target` (Unicode) là nguồn buffer câu; `out` (glyph) là thứ app nhận.
            self.record(Tail::Replace {
                delete: delete as usize,
                glyph: &out,
                unicode: &target,
            });
            self.word.raw = raw;
            self.word.display = target;
            self.word.owned = out.len();
            // E47: raw giờ là chuỗi tổng hợp (keys_for) — cắm cờ để mọi đường
            // restore (`restorable()`, ESC) không đưa chuỗi này vào document.
            self.word.rebuilt = rebuilt;
            let mut insert = self.out_buf();
            insert.extend_from_slice(&out);
            return Outcome {
                action: Action::Replace {
                    delete_count: delete,
                    insert,
                },
                preedit: out,
                flags: FLAG_CONSUMED,
                cursor_left: 0,
            };
        }
        // Chưa activate: bỏ 1 ký tự đã gõ thẳng. Đuôi text `recent` bớt theo nên viết hoa
        // đầu câu tự đúng (`hi.<Backspace>ban` → `hiban`).
        self.word.raw.pop();
        self.word.passed.pop();
        self.word.display.clear();
        self.record(Tail::Pop);
        Outcome::pass()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keymap::{MOD_CTRL, MOD_SHIFT};
    use transform::DiacriticStyle;

    use crate::sim::apply;

    /// Gõ cả down+up từng ký tự (đúng mô tả P0-4 §2.2), áp action vào buffer.
    fn type_keys(e: &mut Engine, input: &str) -> (String, String) {
        let mut buf: Vec<char> = Vec::new();
        let mut preedit = String::new();
        for c in input.chars() {
            for down in [true, false] {
                let k = KeyEvent {
                    ch: c as u32,
                    key_down: down,
                    ..Default::default()
                };
                let o = e.key(&k);
                if down {
                    apply(&mut buf, &o.action, &k);
                    preedit = o.preedit.iter().collect();
                }
            }
        }
        (buf.into_iter().collect(), preedit)
    }

    fn engine() -> Engine {
        Engine::new(EngineOptions::default())
    }

    #[test]
    fn golden_duocj_with_preedit() {
        let mut e = engine();
        let (buf, preedit) = type_keys(&mut e, "dduocj");
        assert_eq!(buf, "được");
        assert_eq!(preedit, "được");
    }

    #[test]
    fn english_passes_through_untouched() {
        let mut e = engine();
        let (buf, preedit) = type_keys(&mut e, "hello");
        assert_eq!(buf, "hello");
        assert_eq!(preedit, "");
    }

    #[test]
    fn secure_context_all_pass() {
        let mut e = engine();
        e.set_context(Context {
            secure: true,
            ..Default::default()
        });
        let (buf, _) = type_keys(&mut e, "ass");
        assert_eq!(buf, "ass");
        assert_eq!(e.strategy(), Strategy::Passthrough);
    }

    #[test]
    fn secure_role_without_flag_is_still_secure() {
        // Adapter đặt role `secure` nhưng quên cờ: macro (kể cả `allow_macro_when_vi_off`)
        // không được chạy, phím không được biến đổi.
        let mut opts = macro_opts(MacroTrigger::Tab);
        opts.allow_macro_when_vi_off = true;
        let mut e = Engine::new(opts);
        e.set_context(Context {
            field_role: strategy::IME_FIELD_SECURE,
            caps: strategy::IME_CAP_PREEDIT | strategy::IME_CAP_FIELD_DETECT,
            hint: strategy::IME_STRATEGY_PREEDIT,
            ..Default::default()
        });
        assert_eq!(e.strategy(), Strategy::Passthrough);
        let mut buf = type_buf(&mut e, "cty");
        assert_eq!(press(&mut e, &mut buf, keymap::vk::TAB), Action::Pass);
        assert_eq!(text(&buf), "cty\t");
    }

    #[test]
    fn disabled_all_pass() {
        let mut e = engine();
        e.set_options(EngineOptions {
            enabled: false,
            ..Default::default()
        });
        let (buf, _) = type_keys(&mut e, "duocj");
        assert_eq!(buf, "duocj");
    }

    #[test]
    fn injected_key_always_pass() {
        let mut e = engine();
        let k = KeyEvent {
            ch: 's' as u32,
            key_down: true,
            is_injected: true,
            ..Default::default()
        };
        assert_eq!(e.key(&k).action, Action::Pass);
    }

    #[test]
    fn chord_never_eaten() {
        let mut e = engine();
        let k = KeyEvent {
            vk: keymap::vk::SPACE,
            mods: MOD_CTRL | MOD_SHIFT,
            key_down: true,
            ..Default::default()
        };
        assert_eq!(e.key(&k).action, Action::Pass);
    }

    /// Bấm Backspace `n` lần, trả document sau mỗi lần.
    fn backspaces(e: &mut Engine, buf: &mut Vec<char>, n: usize) -> Vec<String> {
        (0..n)
            .map(|_| {
                let k = KeyEvent::key_down(keymap::vk::BACK);
                let o = e.key(&k);
                // PASS: app tự xoá 1 ký tự — bộ mô phỏng chung làm việc đó (SIM-1).
                apply(buf, &o.action, &k);
                text(buf)
            })
            .collect()
    }

    /// R2-55: Backspace xoá **một ký tự đang hiển thị** (UniKey `processBackspace`), không
    /// bỏ phím cuối rồi fold lại.
    #[test]
    fn backspace_deletes_last_visible_char() {
        // Xoá cả từ cần đúng số Backspace bằng số chữ, bất kể đã gõ bao nhiêu phím.
        let mut e = engine();
        let mut buf = type_buf(&mut e, "dduwowcj");
        assert_eq!(text(&buf), "được");
        assert_eq!(backspaces(&mut e, &mut buf, 4), ["đượ", "đư", "đ", ""]);

        let mut e = engine();
        let mut buf = type_buf(&mut e, "nguwowif");
        assert_eq!(
            backspaces(&mut e, &mut buf, 5),
            ["ngườ", "ngư", "ng", "n", ""]
        );

        // Không bao giờ thêm dấu: phím undo không "sống lại".
        for (keys, shown, after) in [("ass", "as", "a"), ("asss", "ass", "as")] {
            let mut e = engine();
            let mut buf = type_buf(&mut e, keys);
            assert_eq!(text(&buf), shown, "{keys}");
            assert_eq!(backspaces(&mut e, &mut buf, 1), [after], "{keys}");
        }

        // Dấu thanh không nằm trên chữ vừa xoá → giữ (dời về đúng chỗ nếu cần);
        // nằm trên chữ vừa xoá → mất theo.
        // Style New ghim tường minh: nhóm này kiểm cơ chế backspace, không phụ
        // thuộc default dấu (0.2.33 đổi mặc định sang dấu cũ).
        for (keys, after) in [
            ("tieengs", "tiến"),
            ("hoafn", "hoà"),
            ("hoaf", "ho"),
            ("chaof", "chà"),
            ("vieetj", "việ"),
        ] {
            let mut e = Engine::new(EngineOptions {
                diacritic_style: DiacriticStyle::New,
                ..Default::default()
            });
            let mut buf = type_buf(&mut e, keys);
            assert_eq!(backspaces(&mut e, &mut buf, 1), [after], "{keys}");
        }
        let mut e = Engine::new(EngineOptions {
            diacritic_style: DiacriticStyle::Old,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "hoafn");
        assert_eq!(text(&buf), "hoàn");
        assert_eq!(backspaces(&mut e, &mut buf, 1), ["hòa"], "kiểu cũ: dời dấu");

        // VNI giống hệt.
        let mut e = Engine::new(EngineOptions {
            method: Method::Vni,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "d9u7o7c5");
        assert_eq!(text(&buf), "được");
        assert_eq!(backspaces(&mut e, &mut buf, 4), ["đượ", "đư", "đ", ""]);
    }

    /// Sau Backspace, phím gõ tiếp vẫn biến đổi trên chữ còn lại.
    #[test]
    fn typing_continues_after_backspace() {
        for (method, keys, fix, want) in [
            (Method::Telex, "dduocj", "c", "được"),
            (Method::Telex, "tieengs", "g", "tiếng"),
            (Method::Telex, "chaof", "o", "chào"),
            (Method::Telex, "ddaatj", "c", "đậc"),
            // Dấu cũ: BS xoá 'a' nhưng huyền còn trên 'o' (`hòa` BS → `hò`) — gõ lại `a` là đủ.
            (Method::Telex, "hoaf", "a", "hòa"),
            // Gõ tiếp `f` khi từ đã có huyền = phím undo (như `ass` → `as`): gỡ dấu + `f` literal.
            (Method::Telex, "hoaf", "af", "hoaf"),
            (Method::Telex, "ass", "s", "á"),
            (Method::Vni, "d9u7o7c5", "c", "được"),
            (Method::Viqr, "ddu+o+c.", "c", "được"),
        ] {
            let mut e = Engine::new(EngineOptions {
                method,
                ..Default::default()
            });
            let mut buf = type_buf(&mut e, keys);
            backspaces(&mut e, &mut buf, 1);
            for c in fix.chars() {
                let k = KeyEvent::char_down(c);
                let o = e.key(&k);
                apply(&mut buf, &o.action, &k);
            }
            assert_eq!(text(&buf), want, "{method:?} {keys}+BS+{fix}");
        }
    }

    #[test]
    fn escape_restores_raw() {
        let mut e = engine();
        let (buf, _) = type_keys(&mut e, "dduocj");
        assert_eq!(buf, "được");
        let mut buf: Vec<char> = buf.chars().collect();
        let k = KeyEvent::key_down(keymap::vk::ESCAPE);
        let o = e.key(&k);
        assert_eq!(o.action.kind(), ActionKind::Restore);
        apply(&mut buf, &o.action, &k);
        assert_eq!(buf.into_iter().collect::<String>(), "dduocj");
    }

    #[test]
    fn navigation_cancels_preedit_before_next_typing() {
        let mut e = engine();
        let (buf, _) = type_keys(&mut e, "tooi");
        assert_eq!(buf, "tôi");

        assert_eq!(
            e.key(&KeyEvent::key_down(keymap::vk::LEFT)).action,
            Action::Pass
        );
        // Không còn owner range sau khi cursor đã di chuyển; x phải PASS, không
        // được REPLACE `tôi` bằng delete_count theo vị trí con trỏ cũ.
        assert_eq!(e.key(&KeyEvent::char_down('x')).action, Action::Pass);
    }

    #[test]
    fn chord_drops_word_ownership() {
        // `tooi` → `tôi` (engine sở hữu 3 ký tự) rồi Ctrl+← (con trỏ nhảy về đầu từ):
        // `s` kế tiếp không được REPLACE 3 ký tự ở vị trí mới.
        let mut e = engine();
        let (buf, _) = type_keys(&mut e, "tooi");
        assert_eq!(buf, "tôi");
        let ctrl_left = KeyEvent {
            vk: keymap::vk::LEFT,
            mods: MOD_CTRL,
            key_down: true,
            ..Default::default()
        };
        assert_eq!(e.key(&ctrl_left).action, Action::Pass);
        assert_eq!(e.key(&KeyEvent::char_down('s')).action, Action::Pass);
    }

    #[test]
    fn control_chars_from_layout_are_navigation_not_boundary() {
        // macOS UCKeyTranslate: mũi tên trái = `\x1C`. Ở Preedit, bản cũ trả
        // COMMIT{"\x1C"} → adapter chèn ký tự điều khiển vào văn bản.
        let mut e = engine();
        e.set_context(Context {
            caps: strategy::IME_CAP_PREEDIT | strategy::IME_CAP_FIELD_DETECT,
            ..Default::default()
        });
        let _ = type_keys(&mut e, "tooi");
        for (vk, ch) in [(keymap::vk::LEFT, 0x1Cu32), (0, 0x7F), (0, 0x03)] {
            let o = e.key(&KeyEvent {
                vk,
                ch,
                key_down: true,
                ..Default::default()
            });
            assert_eq!(o.action, Action::Pass, "ch={ch:#x}");
            assert!(o.preedit.is_empty());
        }
        // Từ đã bỏ sở hữu: phím kế tiếp không REPLACE chữ cũ.
        assert_eq!(e.key(&KeyEvent::char_down('s')).action, Action::Pass);
    }

    #[test]
    fn boundary_space_pass_with_default_caps() {
        let mut e = engine(); // caps=0 → BackspaceType → ranh giới = PASS
        let mut buf: Vec<char> = Vec::new();
        for c in "dduocj".chars() {
            let k = KeyEvent::char_down(c);
            let o = e.key(&k);
            apply(&mut buf, &o.action, &k);
        }
        let sp = KeyEvent {
            vk: keymap::vk::SPACE,
            key_down: true,
            ..Default::default()
        };
        let o = e.key(&sp);
        assert_eq!(o.action, Action::Pass);
        apply(&mut buf, &o.action, &sp);
        assert_eq!(buf.into_iter().collect::<String>(), "được ");
        assert!(o.preedit.is_empty(), "preedit phải clear sau ranh giới");
    }

    #[test]
    fn boundary_space_commits_with_preedit_cap() {
        let mut e = engine();
        e.set_context(Context {
            caps: strategy::IME_CAP_PREEDIT | strategy::IME_CAP_FIELD_DETECT,
            ..Default::default()
        });
        assert_eq!(e.strategy(), Strategy::Preedit);
        let mut buf: Vec<char> = Vec::new();
        for c in "dduocj".chars() {
            let k = KeyEvent::char_down(c);
            let o = e.key(&k);
            apply(&mut buf, &o.action, &k);
        }
        let sp = KeyEvent {
            vk: keymap::vk::SPACE,
            key_down: true,
            ..Default::default()
        };
        let o = e.key(&sp);
        assert_eq!(o.action.kind(), ActionKind::Commit);
        apply(&mut buf, &o.action, &sp);
        assert_eq!(buf.into_iter().collect::<String>(), "được ");
    }

    /// Gõ chuỗi ký tự và trả **buffer** (để test tiếp ranh giới/trigger key).
    fn type_buf(e: &mut Engine, input: &str) -> Vec<char> {
        let mut buf: Vec<char> = Vec::new();
        for c in input.chars() {
            let k = KeyEvent::char_down(c);
            let o = e.key(&k);
            apply(&mut buf, &o.action, &k);
        }
        buf
    }

    /// Bấm 1 phím đặc biệt, trả action (đã áp vào `buf`).
    fn press(e: &mut Engine, buf: &mut Vec<char>, vk: u32) -> Action {
        let k = KeyEvent::key_down(vk);
        let o = e.key(&k);
        apply(buf, &o.action, &k);
        o.action
    }

    fn text(buf: &[char]) -> String {
        buf.iter().collect()
    }

    // ---- stage 7: auto-restore EN (bug B5) ----

    #[test]
    fn restore_en_at_boundary_on_invalid_word() {
        let mut e = engine();
        let mut buf = type_buf(&mut e, "asdf");
        assert_eq!(text(&buf), "àd"); // fold tạm: không phải âm tiết Việt
        let action = press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(action.kind(), ActionKind::Restore);
        assert_eq!(text(&buf), "asdf "); // trả lại chuỗi gõ + ranh giới
    }

    #[test]
    fn restore_en_keeps_valid_vietnamese() {
        let mut e = engine();
        let mut buf = type_buf(&mut e, "dduocj");
        assert_eq!(text(&buf), "được");
        let action = press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(action, Action::Pass, "từ hợp lệ → không restore");
        assert_eq!(text(&buf), "được ");
    }

    #[test]
    fn restore_en_can_be_disabled() {
        let mut e = Engine::new(EngineOptions {
            auto_restore_english: false,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "asdf");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "àd "); // tắt option → giữ kết quả fold
    }

    /// Tab hoàn tất từ tiếng Việt (`suggest.enabled` — 0.2.33): mặc định TẮT
    /// (Tab đi qua), bật thì tiền tố âm tiết → từ tần suất cao, giữ hoa đầu từ.
    #[test]
    fn vn_tab_complete() {
        // Mặc định tắt: Tab không hoàn tất — đi qua như ranh giới thường.
        let mut e = engine();
        let mut buf = type_buf(&mut e, "nguw");
        assert_eq!(text(&buf), "ngư");
        press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(text(&buf), "ngư\t", "suggest tắt → Tab đi qua");
        assert!(!e.word.active, "Tab đóng từ");

        // Bật: "nguw" → `ngư` + Tab → `người` (tần suất OPUS trong pool mở rộng).
        let mut e = Engine::new(EngineOptions {
            suggest_vn_complete: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "nguw");
        let action = press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(text(&buf), "người");
        assert!(
            matches!(action, Action::Replace { .. }),
            "phải REPLACE toàn bộ từ"
        );
        assert!(!e.word.active, "hoàn tất xong phải đóng từ");

        // Hoa đầu từ được giữ: "Nguw" + Tab → "Người".
        let mut e = Engine::new(EngineOptions {
            suggest_vn_complete: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "Nguw");
        press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(text(&buf), "Người");

        // Tiền tố không khớp ứng viên nào → Tab đi qua (indent/chuyển ô).
        let mut e = Engine::new(EngineOptions {
            suggest_vn_complete: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "zz");
        press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(text(&buf), "zz\t");

        // Vòng 52: pool âm tiết VN mở rộng — "tes" gõ Telex ra "té" và nay có
        // âm tiết dài hơn ("téc") → VN hoàn tất trước EN (R2-56: VN thắng).
        // Đối chứng EN vẫn hoạt động với tiền tố KHÔNG có ứng viên VN ("rel").
        let mut e = Engine::new(EngineOptions {
            suggest_vn_complete: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "tes");
        press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(text(&buf), "téc", "VN pool mở rộng hoàn tất trước");
        let mut e2 = Engine::new(EngineOptions {
            suggest_vn_complete: true,
            ..Default::default()
        });
        let mut buf2 = type_buf(&mut e2, "rele");
        press(&mut e2, &mut buf2, keymap::vk::TAB);
        assert_eq!(text(&buf2), "release", "EN completion vẫn hoạt động");
    }

    /// Vòng 24 (`suggest.trigger = "tab_and_space"`): Space cũng hoàn tất từ.
    #[test]
    fn space_complete_khi_bat_tab_and_space() {
        // Mặc định (chỉ Tab): Space là ranh giới thường — không hoàn tất.
        let mut e = Engine::new(EngineOptions {
            suggest_vn_complete: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "rep");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "rep ", "mặc định Space không hoàn tất");

        // Bật Space — VN: display "ngư" (gõ "nguw") ĐÃ là âm tiết hợp lệ
        // → guard chặn viết lại (an toàn); Space đi qua như ranh giới.
        // (Hoàn tất VN qua Space gần như không bao giờ kích hoạt — đúng thiết
        // kế "không bao giờ viết lại từ đúng"; giá trị chính là đường EN.)
        let mut e = Engine::new(EngineOptions {
            suggest_vn_complete: true,
            suggest_space_complete: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "nguw");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "ngư ", "âm tiết hợp lệ + Space = giữ nguyên");

        // Gõ trực tiếp từ có dấu đúng + Space → giữ nguyên.
        let mut buf = type_buf(&mut e, "không");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "không ", "từ đã đúng + Space = giữ nguyên");

        // EN: "examp" (chưa phải từ) + Space → "example " (kèm space).
        let mut e = Engine::new(EngineOptions {
            suggest_space_complete: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "examp");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "example ");

        // EN từ đã đầy đủ trong từ điển ("report", "test") + Space → KHÔNG
        // kéo dài ("reports ", "testing ").
        let mut buf = type_buf(&mut e, "report");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "report ");
        let mut buf = type_buf(&mut e, "test");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "test ", "từ điển biết \"test\" — không kéo dài");

        // Không khớp ứng viên ("zz") + Space → ranh giới thường.
        let mut buf = type_buf(&mut e, "zz");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "zz ");

        // Tab vẫn hoạt động khi bật Space (đường cũ không đổi).
        let mut e = Engine::new(EngineOptions {
            suggest_vn_complete: true,
            suggest_space_complete: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "nguw");
        press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(text(&buf), "người", "Tab vẫn hoàn tất");

        // Bảo vệ từ tiếng Việt hợp lệ ("em", "con", "cho", "cá", "nó", "chó")
        // khỏi bị biến thành từ tiếng Anh trong EN_FREQ_DATA ("email", "confirm",
        // "choice", "case", "nose", "choose") khi bấm Space hoặc Tab.
        for (keys, expected_space, expected_tab) in [
            ("em", "em ", "em\t"),
            ("con", "con ", "con\t"),
            ("cho", "cho ", "cho\t"),
            ("cas", "cá ", "cá\t"),
            ("nos", "nó ", "nó\t"),
            ("chos", "chó ", "chó\t"),
        ] {
            let mut e_sp = Engine::new(EngineOptions {
                suggest_vn_complete: false,
                suggest_space_complete: true,
                ..Default::default()
            });
            let mut buf_sp = type_buf(&mut e_sp, keys);
            press(&mut e_sp, &mut buf_sp, keymap::vk::SPACE);
            assert_eq!(text(&buf_sp), expected_space, "{keys}+Space");

            let mut e_tab = Engine::new(EngineOptions::default());
            let mut buf_tab = type_buf(&mut e_tab, keys);
            press(&mut e_tab, &mut buf_tab, keymap::vk::TAB);
            assert_eq!(text(&buf_tab), expected_tab, "{keys}+Tab");
        }
    }

    /// Nhánh từ điển B5: danh sách từ EN do chủ gõ khai báo → `text` trả lại `text`
    /// dù kết quả fold (`tết`) **hợp lệ về cấu trúc**.
    /// E249: từ kết thúc ở dấu cách thì cấu hình đang chờ có hiệu lực ngay, không đợi thêm một phím.
    #[test]
    fn e249_ap_cau_hinh_ngay_khi_het_tu() {
        let mut e = Engine::new(EngineOptions::default());
        let mut buf = type_buf(&mut e, "tieeng");
        let vni = EngineOptions {
            method: Method::Vni,
            ..Default::default()
        };
        e.set_options(vni);
        assert_ne!(e.opts.method, Method::Vni);
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "tiêng ");
        assert_eq!(e.opts.method, Method::Vni);
        assert!(e.pending_opts.is_none());
    }

    #[test]
    fn restore_en_danh_sach_tieng_anh() {
        let mut e = Engine::new(EngineOptions {
            english_words: vec!["text".to_string()],
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "tex");
        assert_eq!(text(&buf), "tẽ"); // dưới 4 chữ: vẫn là kết quả fold
        for c in "t".chars() {
            let k = KeyEvent::char_down(c);
            let o = e.key(&k);
            apply(&mut buf, &o.action, &k);
        }
        assert_eq!(text(&buf), "text"); // E250: hiện nguyên văn ngay, không đợi dấu cách
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "text ");
    }

    #[test]
    fn macro_trigger_matches_raw_even_after_telex_fold() {
        let mut e = Engine::new(EngineOptions {
            macros: vec![post::r#macro::MacroDef {
                trigger: "too".into(),
                expand: "TOOO".into(),
                when: post::r#macro::MacroWhen::Always,
            }],
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "too");
        assert_eq!(text(&buf), "tô");
        let action = press(&mut e, &mut buf, keymap::vk::TAB);
        assert!(matches!(
            action,
            Action::Replace {
                delete_count: 2,
                ..
            }
        ));
        assert_eq!(text(&buf), "TOOO");
    }

    /// Từ điển EN thông dụng dựng sẵn (2026-10-02): `test` được restore dù
    /// người dùng chưa khai báo gì; từ Việt thật vẫn giữ fold.
    #[test]
    fn danh_sach_khong_dung_cho_tu_khac() {
        // `test` ∈ en_common (bật mặc định) → Space → trả lại "test"
        let mut e = Engine::new(EngineOptions::default());
        let mut buf = type_buf(&mut e, "test");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "test ");

        // Cặp mơ hồ hai chiều vẫn ưu tiên tiếng Việt: `cow` là cách gõ Telex
        // của `cơ` → giữ fold, KHÔNG restore
        let mut e = Engine::new(EngineOptions::default());
        let mut buf = type_buf(&mut e, "cow");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "cơ ");

        // và từ Việt thật vẫn đúng
        let mut e = engine();
        let mut buf = type_buf(&mut e, "dduocj");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "được ");
    }

    /// Ưu tiên CẤP 5 (user dict thắng vn_common): người dùng khai báo "cow"
    /// trong english_words → Space trả lại "cow" dù fold "cơ" là âm tiết Việt
    /// thông dụng. Xem docs/specs/language-detection.md.
    #[test]
    fn user_dictionary_beats_vn_common_protection() {
        let mut e = Engine::new(EngineOptions {
            english_words: vec!["cow".to_string()],
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "cow");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "cow ");
    }

    /// Tắt `auto_restore_english` → giữ fold kiểu UniKey cổ điển; Escape vẫn cứu.
    #[test]
    fn restore_tat_thi_giu_fold() {
        let mut e = Engine::new(EngineOptions {
            auto_restore_english: false,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "text");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "tẽt ");
    }

    /// Tab gợi ý hoàn tất từ EN: "tes" (fold "té") + Tab → "test" và đóng từ;
    /// Shift+Tab không đụng (phím hệ thống S9).
    #[test]
    fn tab_hoan_tat_tu_en_va_escape_restore() {
        let mut e = Engine::new(EngineOptions::default());
        let mut buf = type_buf(&mut e, "tes");
        assert_eq!(text(&buf), "té");
        press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(text(&buf), "test");

        // ESC: restore raw của từ đang active
        let mut e = Engine::new(EngineOptions::default());
        let mut buf = type_buf(&mut e, "dduocj");
        press(&mut e, &mut buf, keymap::vk::ESCAPE);
        assert_eq!(text(&buf), "dduocj");
    }

    // ---- stage 7: auto-capitalize (P0-3 §1.1) ----

    #[test]
    fn auto_capitalize_after_dot_and_enter() {
        let mut e = engine();
        let mut buf = type_buf(&mut e, "chao.");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        buf.extend(type_buf(&mut e, "ban"));
        assert_eq!(text(&buf), "chao. Ban"); // sau `.` → viết hoa

        let mut e = engine();
        let mut buf = type_buf(&mut e, "chao");
        press(&mut e, &mut buf, keymap::vk::RETURN);
        buf.extend(type_buf(&mut e, "ban"));
        assert_eq!(text(&buf), "chao\nBan"); // sau Enter → viết hoa
    }

    #[test]
    fn auto_capitalize_only_first_letter_of_word() {
        let mut e = engine();
        let mut buf = type_buf(&mut e, "hi.");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        buf.extend(type_buf(&mut e, "bAn"));
        assert_eq!(text(&buf), "hi. BAn"); // chỉ chữ đầu bị đổi
    }

    #[test]
    fn backspace_after_sentence_end_cancels_auto_capitalize() {
        let mut e = engine();
        let mut buf = type_buf(&mut e, "hi.");
        // BACK là PASS: app xoá glyph — bộ mô phỏng chung `sim::apply` làm việc đó (SIM-1).
        press(&mut e, &mut buf, keymap::vk::BACK);
        buf.extend(type_buf(&mut e, "ban"));
        assert_eq!(text(&buf), "hiban");
    }

    /// Gõ cả chuỗi (Space là phím Space) với cấu hình mặc định, trả document.
    fn type_doc(e: &mut Engine, input: &str) -> String {
        let mut buf: Vec<char> = Vec::new();
        for c in input.chars() {
            let k = if c == ' ' {
                KeyEvent::key_down(keymap::vk::SPACE)
            } else {
                KeyEvent::char_down(c)
            };
            let o = e.key(&k);
            apply(&mut buf, &o.action, &k);
        }
        text(&buf)
    }

    /// R2-59: dấu chấm không kèm khoảng trắng (URL, e-mail, tên file, số thập phân, `v.v.`)
    /// không kết câu; `. ` / `.") ` / Enter vẫn viết hoa chữ kế tiếp.
    #[test]
    fn auto_capitalize_needs_space_after_dot() {
        let mut e = engine();
        assert_eq!(
            type_doc(&mut e, "google.com file.txt a@b.com gias 3.5 kg v.v... ok"),
            "google.com file.txt a@b.com giá 3.5 kg v.v... Ok"
        );
        let mut e = engine();
        assert_eq!(type_doc(&mut e, "chao.\") ban"), "chao.\") Ban");
        // Xoá Space sau dấu chấm → hết đầu câu; gõ lại Space → đầu câu lại.
        let mut e = engine();
        let mut buf = type_buf(&mut e, "hi.");
        press(&mut e, &mut buf, keymap::vk::SPACE);
        press(&mut e, &mut buf, keymap::vk::BACK);
        buf.extend(type_buf(&mut e, "com"));
        assert_eq!(text(&buf), "hi.com");
    }

    #[test]
    fn keyup_does_not_change_state() {
        let mut e = engine();
        let k = KeyEvent {
            ch: 'd' as u32,
            key_down: false,
            ..Default::default()
        };
        assert_eq!(e.key(&k).action, Action::Pass);
        let (buf, _) = type_keys(&mut e, "d");
        assert_eq!(buf, "d");
    }

    // ---- stage 7: gõ tắt / emoji ----

    fn macro_opts(trigger: MacroTrigger) -> EngineOptions {
        EngineOptions {
            macro_trigger: trigger,
            macros: vec![MacroDef {
                trigger: "cty".into(),
                expand: "Công ty TNHH".into(),
                when: MacroWhen::Always,
            }],
            emoji: vec![Emoji {
                trigger: ":smile".into(),
                glyph: "😊".into(),
            }],
            ..Default::default()
        }
    }

    #[test]
    fn macro_expands_on_tab_and_eats_trigger() {
        let mut e = Engine::new(macro_opts(MacroTrigger::Tab));
        let mut buf = type_buf(&mut e, "cty");
        let action = press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(
            action,
            Action::Replace {
                delete_count: 3,
                insert: "Công ty TNHH".chars().collect()
            }
        );
        assert_eq!(text(&buf), "Công ty TNHH");
    }

    #[test]
    fn emoji_expands_on_space_trigger() {
        let mut e = Engine::new(macro_opts(MacroTrigger::Space));
        let mut buf = type_buf(&mut e, ":smile");
        let action = press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(
            action,
            Action::Replace {
                delete_count: 6,
                insert: "😊".chars().collect()
            }
        );
        assert_eq!(text(&buf), "😊");
    }

    #[test]
    fn macro_trigger_without_match_passes_through() {
        let mut e = Engine::new(macro_opts(MacroTrigger::Tab));
        let mut buf = type_buf(&mut e, "abc");
        assert_eq!(press(&mut e, &mut buf, keymap::vk::TAB), Action::Pass);
        assert_eq!(text(&buf), "abc\t");
    }

    #[test]
    fn macro_not_expanded_after_caret_jump_or_chord() {
        // `vn` rồi Home (0x24) → con trỏ đã ở đầu dòng: Tab không được xoá 2 ký tự
        // của dòng trước. Tương tự sau Ctrl+V (text dán vào engine không thấy).
        const HOME: u32 = 0x24;
        let mut opts = macro_opts(MacroTrigger::Tab);
        opts.macros.push(MacroDef {
            trigger: "vn".into(),
            expand: "Việt Nam".into(),
            when: MacroWhen::Always,
        });
        let mut e = Engine::new(opts.clone());
        let mut buf = type_buf(&mut e, "vn");
        let _ = e.key(&KeyEvent::key_down(HOME));
        assert_eq!(press(&mut e, &mut buf, keymap::vk::TAB), Action::Pass);

        let mut e = Engine::new(opts.clone());
        let _ = type_buf(&mut e, "vn");
        let paste = KeyEvent {
            vk: 0x56,
            ch: 'v' as u32,
            mods: keymap::MOD_CTRL,
            key_down: true,
            ..Default::default()
        };
        let _ = e.key(&paste);
        let mut buf = Vec::new();
        assert_eq!(press(&mut e, &mut buf, keymap::vk::TAB), Action::Pass);

        // Không có bước nhảy → vẫn bung bình thường.
        let mut e = Engine::new(opts);
        let mut buf = type_buf(&mut e, "vn");
        assert_eq!(
            press(&mut e, &mut buf, keymap::vk::TAB).kind(),
            ActionKind::Replace
        );
        assert_eq!(text(&buf), "Việt Nam");
    }

    #[test]
    fn passthrough_marks_word_boundaries() {
        let mut e = Engine::new(EngineOptions {
            enabled: false,
            ..Default::default()
        });
        let letter = e.key(&KeyEvent::char_down('a'));
        assert_eq!(letter.action, Action::Pass);
        assert_eq!(letter.flags & FLAG_WORD_END, 0);
        for k in [
            KeyEvent::char_down(' '),
            KeyEvent::char_down('.'),
            KeyEvent::key_down(keymap::vk::LEFT),
        ] {
            let o = e.key(&k);
            assert_eq!(o.action, Action::Pass);
            assert_ne!(o.flags & FLAG_WORD_END, 0, "{k:?}");
        }
    }

    #[test]
    fn macro_when_vi_off_follows_allow_flag() {
        // VN tắt + không cho phép → Tab đi thẳng
        let mut opts = macro_opts(MacroTrigger::Tab);
        opts.enabled = false;
        let mut e = Engine::new(opts.clone());
        let mut buf = type_buf(&mut e, "cty");
        assert_eq!(press(&mut e, &mut buf, keymap::vk::TAB), Action::Pass);
        assert_eq!(text(&buf), "cty\t");

        // VN tắt + allow_macro_when_vi_off → macro vẫn chạy (EVKey spec #5)
        opts.allow_macro_when_vi_off = true;
        let mut e = Engine::new(opts);
        let mut buf = type_buf(&mut e, "cty");
        assert_eq!(
            press(&mut e, &mut buf, keymap::vk::TAB).kind(),
            ActionKind::Replace
        );
        assert_eq!(text(&buf), "Công ty TNHH");
    }

    #[test]
    fn macro_never_runs_in_secure_field() {
        let mut opts = macro_opts(MacroTrigger::Tab);
        opts.allow_macro_when_vi_off = true;
        let mut e = Engine::new(opts);
        e.set_context(Context {
            secure: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "cty");
        assert_eq!(press(&mut e, &mut buf, keymap::vk::TAB), Action::Pass);
        assert_eq!(text(&buf), "cty\t");
    }

    // ---- method khác đi qua engine (digit/marker là ký tự của từ) ----

    #[test]
    fn vni_digits_are_word_chars() {
        let mut e = Engine::new(EngineOptions {
            method: Method::Vni,
            ..Default::default()
        });
        let buf = type_buf(&mut e, "d9uo7ng2");
        assert_eq!(text(&buf), "đường");
    }

    #[test]
    fn viqr_markers_are_word_chars() {
        let mut e = Engine::new(EngineOptions {
            method: Method::Viqr,
            ..Default::default()
        });
        let buf = type_buf(&mut e, "ddu+o+ng`");
        assert_eq!(text(&buf), "đường");
    }

    /// R2-61: Simple Telex vẫn gõ được ă/ơ/ư bằng `w` (UniKey `vneHookAll`), kể cả khi
    /// auto-restore bật mặc định.
    #[test]
    fn simple_telex_w_is_horn_through_engine() {
        let mut e = Engine::new(EngineOptions {
            method: Method::SimpleTelex,
            auto_capitalize: false,
            ..Default::default()
        });
        let buf = type_buf(&mut e, "trawngs mowf tuw muwa nawm cuwar ");
        assert_eq!(text(&buf), "trắng mờ tư mưa năm cửa ");
    }

    // ---- P4-2a: buffer cau Unicode (`sentence`) + `glyph_len_of` (ADR-013) ----

    /// Buffer cau giu **Unicode** va khop dung duoi document (khong phai glyph).
    #[test]
    fn sentence_buffer_mirrors_typed_text() {
        let mut e = engine();
        let doc = type_doc(&mut e, "chaof ban");
        assert_eq!(doc, "chào ban");
        assert_eq!(e.sentence_tail(100), "chào ban");
    }

    /// Bat bien: `sentence` va `sentence_widths` luon cung do dai (F75).
    /// 3 buffer phai dong bo — lech la mau hong im lang.
    #[test]
    fn sentence_widths_stay_in_sync() {
        let mut e = Engine::new(EngineOptions {
            output_charset: OutputCharset::VniWindows,
            ..Default::default()
        });
        let _ = type_doc(&mut e, "dduocj ban ");
        assert_eq!(e.sentence.len(), e.sentence_widths.len());
        let _ = type_doc(&mut e, "abc");
        assert_eq!(e.sentence.len(), e.sentence_widths.len());
        e.reset();
        assert_eq!(e.sentence.len(), e.sentence_widths.len());
    }

    /// Buffer cau giu **Unicode** du bang ma xuat la 2 byte/chu (VNI Windows):
    /// app nhan glyph, tro ly ngu phap nhan char Unicode.
    #[test]
    fn sentence_keeps_unicode_under_legacy_charset() {
        let mut e = Engine::new(EngineOptions {
            output_charset: OutputCharset::VniWindows,
            ..Default::default()
        });
        let doc = type_doc(&mut e, "dduocj");
        assert_eq!(doc, "\u{f1}\u{f6}\u{f4}\u{ef}c", "document nhan glyph VNI");
        assert_eq!(e.sentence_tail(100), "được", "buffer cau giu Unicode");
    }

    /// `glyph_len_of` = so ky tu **glyph** app phai xoa khi ap dung goi y Unicode (D27).
    #[test]
    fn glyph_len_of_counts_encoded_glyphs() {
        let word: Vec<char> = "được".chars().collect();
        for (charset, want) in [
            (OutputCharset::UnicodePrecomposed, 4),
            (OutputCharset::UnicodeDecomposed, 5),
            (OutputCharset::Tcvn3, 4),
            (OutputCharset::VniWindows, 5),
        ] {
            let e = Engine::new(EngineOptions {
                output_charset: charset,
                ..Default::default()
            });
            assert_eq!(e.glyph_len_of(&word), want, "{charset:?}");
        }
    }

    /// `glyph_len_of` phai bang dung do dai `insert` ma engine tra ve cho app.
    #[test]
    fn glyph_len_of_matches_engine_insert() {
        for charset in [
            OutputCharset::UnicodePrecomposed,
            OutputCharset::UnicodeDecomposed,
            OutputCharset::Tcvn3,
            OutputCharset::VniWindows,
        ] {
            let mut e = Engine::new(EngineOptions {
                output_charset: charset,
                ..Default::default()
            });
            let mut insert_len = 0usize;
            for c in "dduocj".chars() {
                let k = KeyEvent::char_down(c);
                let o = e.key(&k);
                if let Action::Replace { insert, .. } = &o.action {
                    insert_len = insert.len();
                }
            }
            assert_eq!(
                e.glyph_len_of(&"được".chars().collect::<Vec<_>>()),
                insert_len
            );
        }
    }

    /// Focus chuyen / con tro nhay → xoa het ca 2 buffer.
    #[test]
    fn sentence_cleared_on_reset() {
        let mut e = engine();
        let _ = type_doc(&mut e, "chao");
        assert!(!e.sentence_tail(100).is_empty());
        e.reset();
        assert_eq!(e.sentence_tail(100), "");
    }

    /// Backspace xoa 1 **glyph** (`recent`) va 1 **ky tu Unicode** (`sentence`) — 2 buffer
    /// tach bach (F66).
    #[test]
    fn sentence_backspace_pops_one_unicode_char() {
        let mut e = engine();
        let _ = type_doc(&mut e, "abc");
        assert_eq!(e.sentence_tail(100), "abc");
        let _ = e.key(&KeyEvent::key_down(keymap::vk::BACK));
        assert_eq!(e.sentence_tail(100), "ab");
    }

    /// Buffer cau cap 256 ky tu Unicode (D31) — giu phan duoi.
    #[test]
    fn sentence_capped_at_256_chars() {
        let mut e = engine();
        // `b` khong phai dau Telex → moi ky tu giong 1 ky tu trong document.
        let doc = type_doc(&mut e, &"b".repeat(400));
        assert_eq!(doc.len(), 400);
        let tail = e.sentence_tail(1000);
        assert_eq!(tail.chars().count(), 256);
        assert_eq!(tail, "b".repeat(256));
    }

    /// Ghi tat (macro) cung vao buffer cau (Unicode), thay cho chuoi trigger da go.
    #[test]
    fn sentence_includes_macro_expansion() {
        let mut e = Engine::new(macro_opts(MacroTrigger::Tab));
        let mut buf = type_buf(&mut e, "cty");
        press(&mut e, &mut buf, keymap::vk::TAB);
        assert_eq!(text(&buf), "Công ty TNHH");
        assert_eq!(e.sentence_tail(100), "Công ty TNHH");
    }

    /// Thay tu: buffer cau giu chu **hien thi** (Unicode), khong phai chuoi phim go.
    #[test]
    fn sentence_holds_display_text_not_typed_keys() {
        let mut e = engine();
        let _ = type_doc(&mut e, "dduocj");
        assert_eq!(e.sentence_tail(100), "được");
    }

    /// sentence_tail_chars tra ve &[char] khong cap phat heap (Fassist-76).
    #[test]
    fn sentence_tail_chars_zero_alloc() {
        let mut e = engine();
        let _ = type_doc(&mut e, "xin chao");
        let chars = e.sentence_tail_chars(4);
        assert_eq!(chars, &['c', 'h', 'a', 'o']);
    }

    #[test]
    fn telex_bracket_keys_and_double_bracket_escape_in_engine() {
        let mut e = Engine::new(EngineOptions {
            auto_capitalize: false,
            ..Default::default()
        });
        assert_eq!(type_doc(&mut e, "ch]a "), "chưa ");
        assert_eq!(type_doc(&mut e, "m[f "), "mờ ");
        assert_eq!(type_doc(&mut e, "h[n "), "hơn ");
        assert_eq!(type_doc(&mut e, "th][ng "), "thương ");
        // Đầu từ ngoặc là ngoặc thật — không có gì để gỡ, `[[link]]` giữ nguyên (R2-140).
        assert_eq!(type_doc(&mut e, "[[ "), "[[ ");
        assert_eq!(type_doc(&mut e, "]] "), "]] ");
        assert_eq!(type_doc(&mut e, "[] "), "[] ");

        // Sau phụ âm ngoặc đã thành nguyên âm: bấm lại gỡ về dấu ngoặc.
        e.reset();
        assert_eq!(type_doc(&mut e, "m[[ "), "m[ ");
        e.reset();

        // Backspace giữa từ dùng `[` `]` rồi gõ tiếp vẫn giữ dấu sừng và ghép vần đúng.
        let mut buf = type_buf(&mut e, "ch]a");
        assert_eq!(text(&buf), "chưa");
        press(&mut e, &mut buf, keymap::vk::BACK);
        assert_eq!(text(&buf), "chư");
        for c in "af ".chars() {
            let k = KeyEvent::char_down(c);
            let o = e.key(&k);
            apply(&mut buf, &o.action, &k);
        }
        assert_eq!(text(&buf), "chừa ");
    }

    #[test]
    fn standalone_ctrl_tap_locks_word_and_prevents_auto_restore() {
        let mut e = Engine::new(EngineOptions {
            auto_capitalize: false,
            auto_restore_english: true,
            ..Default::default()
        });
        let mut buf = type_buf(&mut e, "tunx");
        assert_eq!(text(&buf), "tũn");
        let _ = e.key(&KeyEvent::key_down(keymap::vk::CONTROL));
        let out_up = e.key(&KeyEvent::key_up(keymap::vk::CONTROL));
        assert_eq!(out_up.flags & FLAG_WORD_END, FLAG_WORD_END);
        press(&mut e, &mut buf, keymap::vk::SPACE);
        assert_eq!(text(&buf), "tũn ");

        // `see` -> `sê` là âm tiết Việt hợp lệ về cấu trúc (`validate::is_valid_word("sê") == true`),
        // bình thường tự restore về `see ` do nằm trong `en_common`, nhưng nếu chủ đích bấm thả Ctrl
        // thì khoá giữ nguyên âm tiết Việt hợp lệ `sê `.
        let mut e_valid = Engine::new(EngineOptions {
            auto_capitalize: false,
            auto_restore_english: true,
            ..Default::default()
        });
        let mut buf_valid = type_buf(&mut e_valid, "see");
        assert_eq!(text(&buf_valid), "sê");
        let _ = e_valid.key(&KeyEvent::key_down(keymap::vk::CONTROL));
        let _ = e_valid.key(&KeyEvent::key_up(keymap::vk::CONTROL));
        press(&mut e_valid, &mut buf_valid, keymap::vk::SPACE);
        assert_eq!(text(&buf_valid), "sê ");

        // Ngược lại, `sort` -> `sỏt` KHÔNG phải âm tiết Việt hợp lệ ("sỏt" không có nghĩa trong tiếng Việt:
        // âm cuối tắc `-t` không thể đi với thanh hỏi). Bấm thả riêng `Ctrl` rồi `Space` hoặc bấm `Ctrl+Space`
        // bắt buộc phải trả về `sort` chứ tuyệt đối không được giữ nguyên `sỏt`!
        let mut e2 = Engine::new(EngineOptions {
            auto_capitalize: false,
            auto_restore_english: true,
            ..Default::default()
        });
        let mut buf2 = type_buf(&mut e2, "sort");
        assert_eq!(text(&buf2), "sort"); // E250: hiện nguyên văn ngay từ lúc gõ
        let _ = e2.key(&KeyEvent::key_down(keymap::vk::CONTROL));
        let ctrl_up = e2.key(&KeyEvent::key_up(keymap::vk::CONTROL));
        assert_eq!(ctrl_up.action, Action::Pass);
        assert_eq!(ctrl_up.flags & FLAG_WORD_END, FLAG_WORD_END);
        apply(
            &mut buf2,
            &ctrl_up.action,
            &KeyEvent::key_up(keymap::vk::CONTROL),
        );
        assert_eq!(text(&buf2), "sort");
        press(&mut e2, &mut buf2, keymap::vk::SPACE);
        assert_eq!(text(&buf2), "sort ");

        // Từ không có trong từ điển Anh vẫn hiện dấu lúc gõ, nên Ctrl phải trả lại nguyên văn
        // (`horp` -> `hỏp` + Ctrl -> `horp`). Test macOS/Linux dùng chung từ này.
        let mut e_r = Engine::new(EngineOptions {
            auto_capitalize: false,
            auto_restore_english: true,
            ..Default::default()
        });
        let mut buf_r = type_buf(&mut e_r, "horp");
        assert_eq!(text(&buf_r), "hỏp");
        let up = KeyEvent::key_up(keymap::vk::CONTROL);
        let _ = e_r.key(&KeyEvent::key_down(keymap::vk::CONTROL));
        let out_r = e_r.key(&up);
        assert!(matches!(out_r.action, Action::Restore { .. }), "{out_r:?}");
        apply(&mut buf_r, &out_r.action, &up);
        assert_eq!(text(&buf_r), "horp");

        // `sort` + `Ctrl+Space` (chord) không bao giờ ra `sỏt`.
        for suggest_on in [false, true] {
            let mut e_cs = Engine::new(EngineOptions {
                auto_capitalize: false,
                auto_restore_english: true,
                suggest_vn_complete: suggest_on,
                ..Default::default()
            });
            let mut buf_cs = type_buf(&mut e_cs, "sort");
            assert_eq!(text(&buf_cs), "sort");
            let cs = KeyEvent {
                vk: keymap::vk::SPACE,
                mods: keymap::MOD_CTRL,
                key_down: true,
                ..Default::default()
            };
            let out_cs = e_cs.key(&cs);
            apply(&mut buf_cs, &out_cs.action, &cs);
            // E250: chữ đã đúng nên khi dự đoán bật, Ctrl+Space nhận chữ mờ đang hiện như với mọi từ khác.
            let want = if suggest_on { "sorted" } else { "sort" };
            assert_eq!(text(&buf_cs), want, "Ctrl+Space với suggest={suggest_on}");
        }

        // `tun` + Ctrl tap + `x` -> `tunx` (x không còn ghép dấu ngã vào `tun`).
        let mut e3 = Engine::new(EngineOptions {
            auto_capitalize: false,
            ..Default::default()
        });
        let mut buf3 = type_buf(&mut e3, "tun");
        let _ = e3.key(&KeyEvent::key_down(keymap::vk::CONTROL));
        let _ = e3.key(&KeyEvent::key_up(keymap::vk::CONTROL));
        for c in "x ".chars() {
            let k = KeyEvent::char_down(c);
            let o = e3.key(&k);
            apply(&mut buf3, &o.action, &k);
        }
        assert_eq!(text(&buf3), "tunx ");
    }

    #[test]
    fn fast_double_dash_becomes_em_dash_and_triple_dash_restores() {
        let mut e = Engine::new(EngineOptions {
            auto_capitalize: false,
            ..Default::default()
        });
        assert_eq!(type_doc(&mut e, "a--b"), "a—b");
        e.reset();
        assert_eq!(type_doc(&mut e, "Hà Nội -- TP.HCM"), "Hà Nội — TP.HCM");
        e.reset();
        assert_eq!(type_doc(&mut e, "---"), "---");
    }

    #[test]
    fn mode_en_backspace_does_not_learn_incomplete_prefix() {
        let mut e = Engine::new(EngineOptions {
            auto_capitalize: false,
            style_learning_enabled: true,
            ..Default::default()
        });
        e.set_context(Context {
            enabled: false,
            ..Default::default()
        });
        for c in "devel".chars() {
            let _ = e.key(&KeyEvent::char_down(c));
        }
        // Backspace xóa 'l' — không được ghi nhận "devel" vào style profile.
        let _ = e.key(&KeyEvent::key_down(keymap::vk::BACK));
        let drained_after_bs = e.style_drain_json();
        assert!(
            !drained_after_bs.contains("\"devel\""),
            "Backspace ở Mode EN không được học tiền tố dở dang: {drained_after_bs}"
        );
        // Gõ tiếp "lopment " (Space là ranh giới từ in được) → học "development".
        for c in "lopment ".chars() {
            let _ = e.key(&KeyEvent::char_down(c));
        }
        let drained_after_space = e.style_drain_json();
        assert!(
            drained_after_space.contains("\"development\""),
            "Space ở Mode EN phải học từ hoàn chỉnh: {drained_after_space}"
        );
    }
}
