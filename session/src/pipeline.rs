// SPDX-License-Identifier: GPL-3.0-or-later
//! Session TỰ sở hữu engine (P0-6 §2, task SF-SO): phím → cổng adapter → engine → `Composer` → lệnh.
//!
//! Trước bước này adapter tự gọi engine rồi đưa kết quả cho session; giờ session chạy trọn đường
//! phím, adapter chỉ dịch sự kiện OS và áp [`crate::SessionCommand`]. Thứ tự quyết định khớp đúng mô
//! phỏng adapter đã được vết vàng khoá (`cli replay --adapter tsf|linux`):
//!
//! - **key-down**: phím modifier PASS ⇒ `ForwardKey`; phím bị cổng chặn (phím bơm, chord, ô secure,
//!   tiếng Việt tắt trừ khi còn gõ tắt) ⇒ đóng composition nguyên văn rồi `ForwardKey` (Linux còn
//!   reset engine); còn lại ⇒ engine + [`Composer::key`].
//! - **key-up**: engine thấy key-up (Ctrl tap trả RESTORE ở đây); action ≠ PASS ⇒ áp như phím
//!   `Other`; `WORD_END` khi đang soạn ⇒ đóng composition.

use crate::compose::{ComposePolicy, Composer, EngineStep, KeyKind};
use crate::imk::ImkStrategy;
use crate::imk_host::{without_native_boundary, ImkHost};
use crate::Commands;
use textvn_core::keymap::{
    vk, KeyEvent, MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_META, MOD_SHIFT, MOD_SUPER,
};
use textvn_core::{
    Action, Context, Engine, EngineOptions, Outcome, FLAG_CONSUMED, FLAG_ERROR, FLAG_WORD_END,
};

/// Bit modifier GIẢ đánh dấu phím do phần mềm bơm vào (Windows `VK_PACKET`/`SendInput`, Linux phím
/// tự gửi lại) — engine không biến đổi, adapter không chặn. Nằm ngoài dải `IME_MOD_*` (P0-2 §1).
pub const MOD_INJECTED: u32 = 0x8000_0000;

/// Engine + mô hình composition của một session.
#[derive(Clone)]
pub struct EngineHost {
    engine: Engine,
    composer: Composer,
    ctx: Context,
    /// Chẩn đoán (replay `:expect_preedit`/`:expect_action`): preedit của lần gọi engine gần nhất và
    /// `ACTION_*` của key-down gần nhất. Không log (G8).
    last_preedit: Vec<char>,
    last_down_action: u32,
    /// LOOP-5c: `EngineStep` tái dùng cho composer (không sao chép `insert` mới mỗi phím).
    step: EngineStep,
    /// SF-SO pha 2d: chế độ IMK (macOS) — `Some` thì phím đi đường `plan_imk` thay `Composer`.
    imk: Option<ImkHost>,
    /// SF-10 mục 2 (khối ghost P0-6 §5): Trợ lý đang hiện — cổng `ASSIST_VISIBLE` của chữ mờ (adapter
    /// báo qua [`Self::set_assist_visible`] cho tới khi Trợ lý vào session).
    assist_visible: bool,
    /// E79: chữ mờ hoãn tới key-up của phím (vk) này.
    ghost_after_up: Option<u32>,
    /// SF-10 mục 2b-2: cài đặt Trợ lý (`None` = adapter chưa giao — Trợ lý không chạy trong session).
    assist: Option<textvn_config::AssistSettings>,
    /// Kill-switch D20 (khay/menu) — mặc định bật.
    assist_on: bool,
    /// EMOJI-6a (P0-11): máy trạng thái bảng gợi ý emoji inline khi gõ `:`.
    inline: crate::emoji::InlineEmoji,
    /// MATH-3 (G22): máy trạng thái Quick Math Symbol Palette (`Ctrl+Alt+Space`).
    math_palette: crate::math_palette::MathPalette,
    /// E173: adapter có hỗ trợ popup emoji inline hay không (`false` trên wlroots — tránh nuốt phím).
    inline_emoji_supported: bool,
    /// Chữ ký lần Show cuối (toàn bộ danh sách glyph + selected — tránh phát lại khi không đổi).
    last_inline_sig: Option<(Vec<&'static str>, u8)>,
    /// Bộ kiểm chính tả của OS (`None` = từ điển dấu thanh dựng sẵn — P4-13).
    assist_dict: Option<std::sync::Arc<dyn textvn_assist::dict::Dictionary + Send + Sync>>,
    /// SF-10 mục 2b-3: chữ trước caret adapter vừa đo (`SessionEvent::Surrounding`) — điều kiện D12.
    surrounding: Option<String>,
    /// Bản tự sửa Mode 2 chờ áp ở `Timer{TIMER_AUTOFIX}`.
    pending_fix: Option<crate::assist::PendingFix>,
    /// E212: cặp (sai, đúng) người dùng chọn trên bảng khi từ còn đang soạn — học khi `pending_fix` áp xong.
    pending_learn: Option<(String, String)>,
    /// Bản tự sửa vừa áp (hoàn tác 1 bước — mục 2b-4).
    applied_fix: Option<crate::assist::AppliedFix>,
    /// ASSIST-IDLE-2: nhịp gõ (khoảng cách giữa các phím, không nội dung — G8) để rút thời gian dừng gõ còn 0,5–1 s.
    rhythm: crate::assist::TypingRhythm,
    /// SF-18: bảng gợi ý đang hiện — câu lúc kiểm + lỗi theo đúng thứ tự mục (`AssistAction::Select{index}`).
    shown: Option<ShownAssist>,
    /// Mốc thời gian (ms) của sự kiện đang xử lý — session đặt trước `key_down` (cửa sổ hoàn tác).
    now_ms: u64,
}

/// SF-18: nội dung bảng gợi ý đang hiện (G8: chỉ trong bộ nhớ, không log).
#[derive(Clone)]
struct ShownAssist {
    sentence: String,
    issues: Vec<textvn_assist::Issue>,
}

impl std::fmt::Debug for EngineHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // G8: không in chữ đang soạn.
        f.debug_struct("EngineHost")
            .field("policy", &self.composer.policy())
            .field("composing", &self.composer.is_composing())
            .finish_non_exhaustive()
    }
}

/// `Outcome` của core → [`EngineStep`] (cùng ngữ nghĩa `ime_result_v1` của FFI, P0-2 §2).
#[must_use]
pub fn step_from_outcome(o: &Outcome) -> EngineStep {
    let mut step = EngineStep {
        action: textvn_core::ACTION_PASS,
        delete_count: 0,
        insert: Vec::new(),
        flags: 0,
        cursor_left: 0,
    };
    fill_step(&mut step, o);
    step
}

/// `ACTION_*` của một `Outcome` (không sao chép `insert`).
fn action_code(o: &Outcome) -> u32 {
    match o.action {
        Action::Pass => textvn_core::ACTION_PASS,
        Action::Replace { .. } => textvn_core::ACTION_REPLACE,
        Action::Commit { .. } => textvn_core::ACTION_COMMIT,
        Action::Restore { .. } => textvn_core::ACTION_RESTORE,
    }
}

/// LOOP-5c: ghi `o` vào `step` có sẵn (giữ dung lượng `insert`) — MỘT nguồn cho [`step_from_outcome`].
fn fill_step(step: &mut EngineStep, o: &Outcome) {
    step.action = action_code(o);
    step.insert.clear();
    step.delete_count = 0;
    match &o.action {
        Action::Pass => {}
        Action::Replace {
            delete_count,
            insert,
        }
        | Action::Restore {
            delete_count,
            insert,
        } => {
            step.delete_count = *delete_count;
            step.insert.extend_from_slice(insert);
        }
        Action::Commit { insert } => step.insert.extend_from_slice(insert),
    }
    step.flags = o.flags;
    step.cursor_left = o.cursor_left;
}

fn is_modifier_vk(v: u32) -> bool {
    crate::toggle::is_modifier_vk(v)
}

impl EngineHost {
    /// Engine mới với tuỳ chọn `opts` và chính sách OS `policy`.
    #[must_use]
    pub fn new(policy: ComposePolicy, opts: EngineOptions) -> Self {
        Self {
            engine: Engine::new(opts),
            composer: Composer::new(policy),
            ctx: Context {
                enabled: true,
                secure: false,
                field_role: 0,
                caps: 0,
                hint: -1,
                app_id: String::new(),
            },
            last_preedit: Vec::new(),
            last_down_action: textvn_core::ACTION_PASS,
            step: step_from_outcome(&Outcome {
                action: Action::Pass,
                preedit: Vec::new(),
                flags: 0,
                cursor_left: 0,
            }),
            imk: None,
            assist_visible: false,
            ghost_after_up: None,
            assist: None,
            assist_on: true,
            inline: crate::emoji::InlineEmoji::new(true),
            math_palette: crate::math_palette::MathPalette::default(),
            inline_emoji_supported: true,
            last_inline_sig: None,
            assist_dict: None,
            surrounding: None,
            pending_fix: None,
            pending_learn: None,
            applied_fix: None,
            rhythm: crate::assist::TypingRhythm::default(),
            shown: None,
            now_ms: 0,
        }
    }

    /// Mốc thời gian (ms) của sự kiện đang xử lý (session đặt trước `key_down`).
    /// EMOJI-6a: bật/tắt bảng inline theo `config.suggest.emoji_inline`.
    pub fn set_inline_enabled(&mut self, on: bool) {
        self.inline.set_enabled(on);
    }

    /// E173: adapter khai báo có UI popup inline (`false` trên Wayland wlroots).
    pub fn set_inline_emoji_supported(&mut self, supported: bool) {
        self.inline_emoji_supported = supported;
        if !supported {
            self.inline.force_hide();
            self.last_inline_sig = None;
        }
    }

    #[must_use]
    pub fn inline_open(&self) -> bool {
        self.inline.visible()
    }

    /// MATH-3: Quick Math Symbol Palette (`Ctrl+Alt+Space`) đang mở.
    #[must_use]
    pub fn math_palette_open(&self) -> bool {
        self.math_palette.is_active()
    }

    fn emit_math_palette_ui(&mut self, out: &mut Commands) {
        use crate::SessionCommand as C;
        let preedit = self.math_palette.preedit_text(self.inline_emoji_supported);
        let cursor = u16::try_from(preedit.encode_utf16().count()).unwrap_or(u16::MAX);
        out.push_preedit_str(&preedit, cursor);
        if self.inline_emoji_supported {
            let items = self.math_palette.items();
            if items.is_empty() {
                self.hide_inline(out);
            } else {
                let selected = self.math_palette.selected() as u8;
                self.last_inline_sig = None;
                out.push(C::EmojiInlineShow { items, selected });
            }
        }
    }

    fn close_math_palette(&mut self, out: &mut Commands) {
        use crate::SessionCommand as C;
        self.math_palette.close();
        self.last_preedit.clear();
        self.composer.cancel();
        if let Some(imk) = self.imk.as_mut() {
            imk.clear_marked();
        }
        if self.inline_emoji_supported {
            self.hide_inline(out);
        }
        out.push(C::RetractPreedit);
    }

    fn commit_math_palette_entry(
        &mut self,
        entry: &'static textvn_math::lexicon::MathEntry,
        query_chars: usize,
        out: &mut Commands,
    ) {
        let mode = self.engine.effective_math_mode();
        let text = crate::math_palette::MathPalette::render_entry(entry, mode);
        // G19 (Dream RSI): ghi nhận lượt chọn palette vào bộ đếm accepts + chars_saved.
        self.engine.math_palette_record_accept(text, query_chars);
        self.last_preedit.clear();
        self.composer.cancel();
        if let Some(imk) = self.imk.as_mut() {
            imk.clear_marked();
        }
        self.surrounding = None;
        if self.inline_emoji_supported {
            self.hide_inline(out);
        }
        // R2-167: Commit phải đứng TRƯỚC khi ẩn preedit.
        out.push_commit_str(text);
        out.push_preedit_hide();
    }

    /// E229: bảng `:` đã mất khỏi màn hình.
    pub fn inline_lost(&mut self) {
        self.inline.force_hide();
        self.last_inline_sig = None;
    }

    fn hide_inline(&mut self, out: &mut Commands) {
        self.last_inline_sig = None;
        out.push(crate::SessionCommand::EmojiInlineHide);
    }

    /// EMOJI-6a + QA-106 (E147): `SessionEvent::EmojiAccept` (click chuột từ adapter). Bảng inline
    /// đang hiện ⇒ chọn ĐÚNG mục đang hiện (đường picker, giống Enter/Tab) VÀ phát
    /// `EmojiInlineHide` — trước QA-106 chỉ đổi trạng thái mà không báo adapter nên bảng treo
    /// trên màn hình sau khi chọn. Không có bảng inline ⇒ đường accept chuẩn (emoticon/picker).
    pub fn emoji_accept_event(&mut self, idx: u32, now_ms: u64, out: &mut Commands) {
        if self.math_palette.is_active() {
            self.set_now_ms(now_ms);
            if let Some((entry, query_chars)) = self.math_palette.accept_index(idx as usize, now_ms)
            {
                self.commit_math_palette_entry(entry, query_chars, out);
            }
            return;
        }
        if self.inline.visible() {
            // Biên: chỉ số ngoài bảng (click lệch / bảng vừa đổi) ⇒ không làm gì, bảng giữ nguyên.
            if idx as usize >= self.inline.items().len() {
                return;
            }
            let more = self.inline.is_more(idx as usize);
            self.inline.after_accept();
            self.hide_inline(out);
            if more {
                self.emoji_open_browser_cmd(now_ms, out);
            } else {
                self.emoji_inline_accept_cmd(idx, now_ms, out);
            }
        } else {
            // Như trước QA-106: MỌI accept đều reset máy inline + chữ ký đã phát — không reset thì bảng
            // `:` gõ sau có cùng danh sách bị coi là "đã phát" và không hiện lại (review QA-106 #2).
            self.inline.after_accept();
            self.last_inline_sig = None;
            self.emoji_accept_cmd(idx, now_ms, out);
        }
    }

    /// EMOJI-6a: đọc picker của engine và cập nhật máy inline; phát Show/Hide khi đổi.
    /// Không phát lại nếu chữ ký (số mục, selected, glyph đầu) y hệt lần trước.
    pub fn refresh_inline(&mut self, out: &mut Commands) {
        use crate::SessionCommand as C;
        if !self.inline_emoji_supported || self.math_palette.is_active() {
            return;
        }
        let picker = self.engine.picker_query_range();
        let query = self.engine.emoji_picker_query();
        let items: Vec<(&'static str, &'static str)> = self
            .engine
            .emoji_picker_suggestions(crate::emoji::INLINE_EMOJI_MAX)
            .into_iter()
            .map(|e| (e.glyph, e.shortcode))
            .collect();
        let picker_ref = picker.map(|(a, _)| (a.saturating_sub(1), query.as_deref().unwrap_or("")));
        let r = self.inline.refresh(picker_ref, items);
        match r {
            crate::emoji::InlineRefresh::Show => {
                let items = self.inline.items().to_vec();
                let selected = self.inline.selected() as u8;
                // CHAN-3: so sánh CẢ danh sách glyph + selected, không chỉ (len, glyph đầu).
                let sig = (items.iter().map(|(g, _)| *g).collect::<Vec<_>>(), selected);
                if self.last_inline_sig.as_ref() == Some(&sig) {
                    return;
                }
                self.last_inline_sig = Some(sig);
                out.push(C::EmojiInlineShow { items, selected });
            }
            crate::emoji::InlineRefresh::Hide => {
                self.hide_inline(out);
            }
            crate::emoji::InlineRefresh::Same => {}
        }
    }

    pub fn set_now_ms(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    /// Áp một bản sửa câu (tự sửa Mode 2 hoặc Ctrl+Space): xoá đuôi gốc, gõ lại bản sửa, reset
    /// engine, nhớ trạng thái hoàn tác.
    fn apply_fix(&mut self, fix: crate::assist::PendingFix, out: &mut Commands) -> bool {
        use crate::SessionCommand as C;
        let Ok(del) = u16::try_from(fix.delete_glyphs) else {
            return false;
        };
        out.push(C::DeleteBefore { chars: del });
        out.push(C::Commit {
            text: fix.replacement.clone(),
        });
        self.note_applied_fix(fix);
        true
    }

    /// Bản sửa đã vào document: reset engine (câu cũ hết hiệu lực), nhớ hoàn tác 1 bước (R-3/R-4).
    fn note_applied_fix(&mut self, fix: crate::assist::PendingFix) {
        self.engine.reset();
        let replacement_glyphs = u32::try_from(
            self.engine
                .glyph_len_of(&fix.replacement.chars().collect::<Vec<_>>()),
        )
        .unwrap_or(0);
        self.applied_fix = (replacement_glyphs > 0).then_some(crate::assist::AppliedFix {
            original_tail: fix.original_tail,
            replacement: fix.replacement,
            replacement_glyphs,
            applied_ms: self.now_ms,
        });
    }

    /// R-3/R-4 hoàn tác 1 bước bản sửa vừa áp — MỘT nguồn cho phím hoàn tác (Ctrl+Z / Cmd+Z) và
    /// `AssistAction::Undo` (SF-18): chỉ khi còn trong cửa sổ, không đang soạn và chữ trước caret kết thúc bằng
    /// đúng bản đã gõ lại (fail-safe). Trạng thái hoàn tác luôn bị tiêu thụ.
    fn undo_applied_fix(&mut self, out: &mut Commands) -> bool {
        use crate::SessionCommand as C;
        let Some(fix) = self.applied_fix.take() else {
            return false;
        };
        let before = self.surrounding.take();
        if !(crate::assist::undo_valid(fix.applied_ms, self.now_ms)
            && !self.composing()
            && before.is_some_and(|b| b.ends_with(&fix.replacement)))
        {
            return false;
        }
        let Ok(del) = u16::try_from(fix.replacement_glyphs) else {
            return false;
        };
        out.push(C::DeleteBefore { chars: del });
        out.push(C::Commit {
            text: fix.original_tail,
        });
        self.engine.reset();
        true
    }

    /// SF-18: người dùng thao tác trên bảng gợi ý (P0-6 §5 hàng *assist*).
    /// - `Select{index}`: áp đúng mục đang hiện ([`crate::assist::plan_pick_fix`], cổng D12 trên chữ trước
    ///   caret như Mode 2), ghi cặp sửa vào hồ sơ học (R2-131 — như mã cũ macOS/IBus `style_note_correction`),
    ///   nhớ hoàn tác 1 bước; mục chỉ báo / D12 không khớp ⇒ không sửa (fail-safe). Bảng luôn đóng.
    /// - `Dismiss`: đóng bảng, không áp gì.
    /// - `Undo`: hoàn tác bản sửa vừa áp ([`Self::undo_applied_fix`]).
    pub fn assist_action(&mut self, action: crate::AssistAction, now_ms: u64, out: &mut Commands) {
        self.now_ms = now_ms;
        match action {
            crate::AssistAction::Select { index } => {
                let Some(shown) = self.take_shown(out) else {
                    return;
                };
                let Some(issue) = shown.issues.get(usize::from(index)) else {
                    return;
                };
                let engine = &self.engine;
                let fix = crate::assist::plan_pick_fix(&shown.sentence, issue, |t| {
                    engine.glyph_len_of(&t.chars().collect::<Vec<_>>())
                });
                let learned = crate::assist::pick_correction(&shown.sentence, issue);
                self.apply_user_fix(fix, learned, out);
            }
            crate::AssistAction::FixAll => {
                let Some(shown) = self.take_shown(out) else {
                    return;
                };
                let personal = self.engine.options_style_corrections();
                let auto_capitalize = self.engine.options().auto_capitalize;
                let engine = &self.engine;
                let fix = crate::assist::plan_user_fix(
                    &shown.sentence,
                    self.dict(),
                    &personal,
                    auto_capitalize,
                    |t| engine.glyph_len_of(&t.chars().collect::<Vec<_>>()),
                );
                self.apply_user_fix(fix, None, out);
            }
            crate::AssistAction::Recall => match self.explicit_snapshot() {
                Some(snap) => self.show_on_demand(snap, out),
                None => self.hide_assist(out),
            },
            crate::AssistAction::Dismiss => self.hide_assist(out),
            crate::AssistAction::Undo => {
                let _ = self.undo_applied_fix(out);
            }
        }
    }

    /// Lấy nội dung bảng đang hiện rồi đóng bảng; `None` = không có bảng nào đang hiện.
    fn take_shown(&mut self, out: &mut Commands) -> Option<ShownAssist> {
        let shown = self.shown.take();
        let visible = self.assist_visible;
        self.hide_assist(out);
        shown.filter(|_| visible)
    }

    /// E212/E213: áp bản sửa người dùng chọn trên bảng. Từ cuối còn đang soạn ⇒ lượt này CHỈ chốt từ, sửa ở
    /// `Timer{TIMER_AUTOFIX}` ([`Self::commit_word_then_fix`]); đã chốt ⇒ áp ngay khi D12 khớp.
    fn apply_user_fix(
        &mut self,
        fix: Option<crate::assist::PendingFix>,
        learned: Option<(String, String)>,
        out: &mut Commands,
    ) {
        let before = self.surrounding.take();
        let Some(fix) = fix else {
            return;
        };
        if self.composing() {
            self.commit_word_then_fix(fix, out);
            self.pending_learn = learned;
            return;
        }
        if !before.is_some_and(|b| b.ends_with(&fix.original_tail)) {
            return;
        }
        if self.apply_fix(fix, out) {
            if let Some((from, to)) = learned {
                self.engine.style_note_correction(&from, &to);
            }
            out.push(crate::SessionCommand::TimerCancel {
                id: crate::assist::TIMER_IDLE,
            });
        }
    }

    /// Đóng bảng gợi ý (nếu đang hiện) và quên nội dung của nó.
    pub fn hide_assist(&mut self, out: &mut Commands) {
        self.shown = None;
        if self.assist_visible {
            self.assist_visible = false;
            out.push(crate::SessionCommand::AssistHide);
        }
    }

    /// SF-10 mục 2b-4 — phím của Trợ lý xử lý TRƯỚC engine:
    /// - **R-3/R-4 hoàn tác 1 bước** (E105 `undo_key`, cửa sổ `UNDO_WINDOW_MS`): phím hoàn tác ngay sau
    ///   bản sửa ⇒ CHỈ khi chữ trước caret kết thúc bằng đúng bản đã gõ lại (fail-safe) — xoá bản sửa, gõ
    ///   lại đuôi gốc, ăn phím; phím khác (không phải modifier) ⇒ hết hiệu lực.
    /// - **R2-131 Ctrl+Space sửa-rồi-dự-đoán** (chạy cả Mode EN — R2-143): câu có lỗi người dùng sửa được
    ///   (kế hoạch `explicit`) và D12 khớp ⇒ sửa cả câu, ăn phím; không ⇒ engine dự đoán như Tab. Khi còn
    ///   từ đang soạn: [`Self::ctrl_space_fix_while_composing`] (chốt từ, sửa ở timer — R2-165/R2-135).
    ///
    /// Trả `true` = đã xử lý (đã phát `EatKey`).
    fn assist_key_before_engine(
        &mut self,
        vk_: u32,
        ch: u32,
        mods: u32,
        out: &mut Commands,
    ) -> bool {
        use crate::assist::{undo_key, UndoKey};
        use crate::SessionCommand as C;
        let raw = mods & !MOD_INJECTED;
        if mods & MOD_INJECTED != 0 {
            return false;
        }
        if self.applied_fix.is_some() {
            match undo_key(vk_, raw, self.imk.is_some()) {
                UndoKey::Keep => {}
                UndoKey::Clear => self.applied_fix = None,
                UndoKey::Undo => {
                    if self.undo_applied_fix(out) {
                        out.push(C::EatKey);
                        return true;
                    }
                }
            }
        }
        let ctrl_space = KeyKind::classify_with_mods(vk_, ch, raw) == KeyKind::CtrlSpace
            || (self.linux() && linux_ctrl_space(vk_, ch, raw));
        if !ctrl_space || !self.assist_configured() {
            return false;
        }
        if self.composing() {
            return self.ctrl_space_fix_while_composing(out);
        }
        let Some(before) = self.surrounding.take() else {
            return false;
        };
        let sentence = self.engine.sentence_tail(crate::assist::SENTENCE_MAX_CHARS);
        let personal = self.engine.options_style_corrections();
        let auto_capitalize = self.engine.options().auto_capitalize;
        let engine = &self.engine;
        let plan =
            crate::assist::plan_user_fix(&sentence, self.dict(), &personal, auto_capitalize, |t| {
                engine.glyph_len_of(&t.chars().collect::<Vec<_>>())
            });
        match plan {
            Some(fix) if before.ends_with(&fix.original_tail) => {
                if self.apply_fix(fix, out) {
                    out.push(C::TimerCancel {
                        id: crate::assist::TIMER_IDLE,
                    });
                    out.push(C::EatKey);
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    /// SF-11 mục 2 — Ctrl+Space khi từ cuối còn đang soạn (R2-131): câu (kể cả từ đang soạn) có lỗi người
    /// dùng sửa được ⇒ sự kiện này CHỈ chốt từ nguyên văn (R2-165: một commit) + hẹn
    /// `Timer{TIMER_AUTOFIX}` sau [`crate::assist::CTRL_SPACE_FIX_DEFER_MS`] (R2-135: app Electron/Monaco
    /// dựng lại textarea bất đồng bộ sau khi composition đóng — như Windows `schedule_deferred_fix`); bản
    /// sửa áp ở timer qua cùng cổng D12 của Mode 2 ([`Self::apply_pending_fix`]). Engine reset ngay: kế
    /// hoạch đã giữ đủ (đuôi gốc, bản thay, số glyph) và phím gõ tiếp không được nối vào từ đã chốt.
    /// Câu sạch ⇒ `false` (engine dự đoán như Tab). IMK chạy được từ E116 (cuối từ giữ buffer câu).
    fn ctrl_space_fix_while_composing(&mut self, out: &mut Commands) -> bool {
        use crate::SessionCommand as C;
        let sentence = self.engine.sentence_tail(crate::assist::SENTENCE_MAX_CHARS);
        let personal = self.engine.options_style_corrections();
        let auto_capitalize = self.engine.options().auto_capitalize;
        let engine = &self.engine;
        let Some(fix) =
            crate::assist::plan_user_fix(&sentence, self.dict(), &personal, auto_capitalize, |t| {
                engine.glyph_len_of(&t.chars().collect::<Vec<_>>())
            })
        else {
            return false;
        };
        self.commit_word_then_fix(fix, out);
        out.push(C::EatKey);
        true
    }

    /// Chốt từ đang soạn (một commit, không xoá — R2-165) và hẹn áp `fix` ở `Timer{TIMER_AUTOFIX}` (R2-135). Một
    /// đường cho Ctrl+Space và chọn trên bảng (E212).
    fn commit_word_then_fix(&mut self, fix: crate::assist::PendingFix, out: &mut Commands) {
        use crate::SessionCommand as C;
        self.end(out);
        self.engine.reset();
        // Chữ trước caret đo TRƯỚC khi chốt từ đã cũ — timer chỉ tin lần đo mới.
        self.surrounding = None;
        self.pending_fix = Some(fix);
        self.pending_learn = None;
        out.push(C::TimerCancel {
            id: crate::assist::TIMER_IDLE,
        });
        out.push(C::TimerStart {
            id: crate::assist::TIMER_AUTOFIX,
            ms: crate::assist::CTRL_SPACE_FIX_DEFER_MS,
        });
    }

    /// Chữ trước caret do adapter đo (`SessionEvent::Surrounding`) — điều kiện D12 của bản tự sửa.
    pub fn set_surrounding(&mut self, before: &str) {
        match self.surrounding.as_mut() {
            Some(buf) => {
                buf.clear();
                buf.push_str(before);
            }
            None => self.surrounding = Some(before.to_owned()),
        }
    }

    /// Bản tự sửa vừa áp (hoàn tác 1 bước) — `None` khi chưa có / đã hết hiệu lực.
    #[must_use]
    pub fn applied_fix(&self) -> Option<&crate::assist::AppliedFix> {
        self.applied_fix.as_ref()
    }

    /// Lần kiểm câu lúc dừng gõ (luật 2b-1, loại `Idle` — E112) trên câu engine đang giữ.
    fn idle_issues(&self) -> Vec<textvn_assist::Issue> {
        let sentence = self.engine.sentence_tail(crate::assist::SENTENCE_MAX_CHARS);
        let personal = self.engine.options_style_corrections();
        crate::assist::check_sentence(
            &sentence,
            self.dict(),
            &personal,
            crate::assist::CheckKind::Idle,
            self.engine.options().auto_capitalize,
        )
    }

    /// Bộ kiểm chính tả đang dùng (OS hoặc từ điển dựng sẵn).
    fn dict(&self) -> &dyn textvn_assist::dict::Dictionary {
        match self.assist_dict.as_deref() {
            Some(d) => d,
            None => textvn_assist::syllables::SyllableTones::builtin(),
        }
    }

    /// Mode 2 (R-5): phím kết thúc câu (`.` `!` `?`) ⇒ lập kế hoạch tự sửa cả câu; áp ở
    /// `Timer{TIMER_AUTOFIX}` SAU khi document đã có ký tự kết thúc câu (R2-165: mỗi sự kiện tối đa
    /// một commit — phím này đã chốt từ).
    fn plan_auto_fix_after_down(&mut self, key: KeyKind, out: &mut Commands) {
        let Some(a) = self.assist.as_ref() else {
            return;
        };
        if !(self.assist_display_active()
            && crate::assist::mode2_auto_fix_enabled(a.mode)
            && crate::assist::assist_trigger(key) == crate::assist::AssistTrigger::Sentence)
        {
            return;
        }
        let sentence = self.engine.sentence_tail(crate::assist::SENTENCE_MAX_CHARS);
        let personal = self.engine.options_style_corrections();
        let auto_capitalize = self.engine.options().auto_capitalize;
        let engine = &self.engine;
        let plan =
            crate::assist::plan_auto_fix(&sentence, self.dict(), &personal, auto_capitalize, |t| {
                engine.glyph_len_of(&t.chars().collect::<Vec<_>>())
            });
        if let Some(p) = plan {
            if self.imk.is_none() && self.composer.policy().inline_auto_fix {
                self.inline_auto_fix(key, p, out);
                return;
            }
            self.pending_fix = Some(p);
            self.pending_learn = None;
            out.push(crate::SessionCommand::TimerStart {
                id: crate::assist::TIMER_AUTOFIX,
                ms: 0,
            });
        }
    }

    /// SF-20 (E118/E120): forward bất đồng bộ ⇒ áp bản tự sửa NGAY trong lệnh của phím trigger. Document
    /// (chữ trước caret adapter đo TRƯỚC phím — D12) + chữ vừa chốt ở phím này + ký tự trigger phải ghép thành
    /// đúng đuôi câu engine biết; chỉ xoá phần ĐÃ có trong document, commit bản sửa (gồm trigger), ăn phím.
    /// Không xác minh được ⇒ không sửa (fail-safe; phím đi như thường).
    fn inline_auto_fix(
        &mut self,
        key: KeyKind,
        fix: crate::assist::PendingFix,
        out: &mut Commands,
    ) {
        use crate::SessionCommand as C;
        let KeyKind::Char(trigger) = key else {
            return;
        };
        let Some(before) = self.surrounding.take() else {
            return;
        };
        let mut landed = out.committed_text().unwrap_or_default().to_owned();
        landed.push(trigger);
        let Some(in_doc) = fix.original_tail.strip_suffix(landed.as_str()) else {
            return;
        };
        if self.composing() || !before.ends_with(in_doc) {
            return;
        }
        let glyphs = self
            .engine
            .glyph_len_of(&in_doc.chars().collect::<Vec<_>>());
        let Ok(delete) = u16::try_from(glyphs) else {
            return;
        };
        let (report, fixed) = (fix.report.clone(), fix.fixed_count);
        if !out.inline_fix(delete, fix.replacement.clone()) {
            return;
        }
        out.set_decision(true);
        self.note_applied_fix(fix);
        out.push(C::TimerCancel {
            id: crate::assist::TIMER_IDLE,
        });
        out.push(C::Ipc(textvn_ipc::Message::AssistReport {
            issues: report,
            auto_fixed: u32::try_from(fixed).unwrap_or(u32::MAX),
        }));
    }

    /// Áp bản tự sửa đang chờ — CHỈ khi chữ trước caret (adapter đo) kết thúc bằng đúng đuôi câu
    /// engine biết (D12, fail-safe: không đo được / lệch ⇒ không sửa) và không còn từ đang soạn.
    fn apply_pending_fix(&mut self, now_ms: u64, out: &mut Commands) {
        use crate::SessionCommand as C;
        let learned = self.pending_learn.take();
        let Some(fix) = self.pending_fix.take() else {
            return;
        };
        let before = self.surrounding.take();
        let ok = before
            .as_deref()
            .is_some_and(|b| b.ends_with(&fix.original_tail));
        if !ok || self.composing() || !self.assist_display_active() {
            return;
        }
        self.now_ms = now_ms;
        let (report, fixed) = (fix.report.clone(), fix.fixed_count);
        if self.apply_fix(fix, out) {
            if let Some((from, to)) = learned {
                self.engine.style_note_correction(&from, &to);
            }
            // Không hẹn bảng gợi ý chồng lên câu vừa sửa.
            out.push(C::TimerCancel {
                id: crate::assist::TIMER_IDLE,
            });
            // SF-19 (P4-0 §4.3): khay hiện "Đã sửa N lỗi".
            out.push(C::Ipc(textvn_ipc::Message::AssistReport {
                issues: report,
                auto_fixed: u32::try_from(fixed).unwrap_or(u32::MAX),
            }));
        }
    }

    /// SF-19: Ctrl+Space theo yêu cầu — câu (kể cả từ đang soạn) TRƯỚC khi engine xử lý phím; `None` = không
    /// phải Ctrl+Space / Trợ lý không chạy ở ô này / câu sạch.
    fn on_demand_snapshot(&self, vk_: u32, ch: u32, raw: u32) -> Option<ShownAssist> {
        let ctrl_space = KeyKind::classify_with_mods(vk_, ch, raw) == KeyKind::CtrlSpace
            || (self.linux() && linux_ctrl_space(vk_, ch, raw));
        if !ctrl_space {
            return None;
        }
        self.explicit_snapshot()
    }

    /// Kiểm câu theo yêu cầu (Ctrl+Space, Ctrl+Shift+G); `None` = Trợ lý không chạy ở ô này / câu sạch.
    fn explicit_snapshot(&self) -> Option<ShownAssist> {
        if !self.assist_configured() {
            return None;
        }
        let sentence = self.engine.sentence_tail(crate::assist::SENTENCE_MAX_CHARS);
        let issues = crate::assist::check_sentence(
            &sentence,
            self.dict(),
            &self.engine.options_style_corrections(),
            crate::assist::CheckKind::OnDemand,
            self.engine.options().auto_capitalize,
        );
        (!issues.is_empty()).then_some(ShownAssist { sentence, issues })
    }

    /// SF-19 (R2-121, parity mã cũ macOS `processAssist` on-demand / TSF `check_sentence_on_demand`):
    /// Ctrl+Space không sửa máy móc được và engine không dự đoán (PASS) ⇒ HIỆN bảng gợi ý của câu, ăn phím, báo
    /// khay; không có lỗi ⇒ phím đi tiếp như cũ.
    fn on_demand_show(&mut self, snap: Option<ShownAssist>, out: &mut Commands) {
        let Some(snap) = snap else {
            return;
        };
        if self.last_down_action != textvn_core::ACTION_PASS {
            return;
        }
        self.show_on_demand(snap, out);
        out.set_decision(true);
    }

    /// Hiện bảng chọn-sửa theo yêu cầu và báo khay.
    fn show_on_demand(&mut self, snap: ShownAssist, out: &mut Commands) {
        use crate::SessionCommand as C;
        out.push(crate::assist::show_command(&snap.sentence, &snap.issues));
        out.push(C::Ipc(textvn_ipc::Message::AssistReport {
            issues: crate::assist::report_issues(&snap.issues),
            auto_fixed: 0,
        }));
        // E214: timer dừng gõ của phím trước không được thay bảng chọn-sửa bằng bảng sống (mất phím Enter/Tab/↑↓).
        out.push(C::TimerCancel {
            id: crate::assist::TIMER_IDLE,
        });
        self.assist_visible = true;
        self.shown = Some(snap);
    }

    /// SF-10 mục 2b-2: giao cài đặt Trợ lý (`config.assist`) cho session.
    pub fn set_assist_settings(&mut self, settings: textvn_config::AssistSettings) {
        self.assist = Some(settings);
    }

    /// Kill-switch D20 (bật/tắt Trợ lý từ khay/menu).
    pub fn set_assist_enabled(&mut self, on: bool) {
        self.assist_on = on;
    }

    /// Bộ kiểm chính tả của OS cho Trợ lý (`None` = từ điển dựng sẵn).
    pub fn set_assist_dictionary(
        &mut self,
        dict: Option<std::sync::Arc<dyn textvn_assist::dict::Dictionary + Send + Sync>>,
    ) {
        self.assist_dict = dict;
    }

    /// Trợ lý được hiển thị ở ngữ cảnh này: đã giao cài đặt, kill-switch bật, `mode != off` (R-6), ô
    /// không secure (S3), không phải terminal, app không bị tắt riêng (`per_app` — E108). Chạy ở CẢ Mode
    /// EN (chủ repo 2026-11-29: "gợi ý bao gồm cả ở mode tiếng anh" — phím EN đi qua engine, xem
    /// [`Self::vi_off_passthrough`]; crate `assist` tự chọn bộ luật Việt/Anh theo câu — L0).
    #[must_use]
    pub fn assist_display_active(&self) -> bool {
        self.assist_configured()
    }

    /// Trợ lý được bật cho ngữ cảnh này (không phụ thuộc chế độ Việt/Anh).
    fn assist_configured(&self) -> bool {
        let Some(a) = self.assist.as_ref() else {
            return false;
        };
        self.assist_on
            && crate::assist::mode1_display_enabled(a.mode)
            && !self.ctx.secure
            && self.ctx.field_role != textvn_strategy::IME_FIELD_TERMINAL
            && !a.is_app_disabled(&self.ctx.app_id)
    }

    /// Còn từ đang soạn (preedit/marked) — bản sửa không xoá/gõ lại lúc này mà chốt từ trước
    /// ([`Self::commit_word_then_fix`]).
    fn composing(&self) -> bool {
        match self.imk.as_ref() {
            Some(imk) => !imk.marked().is_empty(),
            None => self.composer.is_composing(),
        }
    }

    /// R2-154/155 + P9: phím gõ chữ/dấu câu/xoá ẩn bảng đang hiện và hẹn lại timer dừng gõ.
    fn assist_after_down(&mut self, key: KeyKind, out: &mut Commands) {
        use crate::SessionCommand as C;
        if !(self.assist_display_active() && crate::assist::idle_arms(key, true)) {
            return;
        }
        self.hide_assist(out);
        // ASSIST-IDLE-2: người gõ nhanh đợi ngắn hơn (tới nửa giây) — nhịp đo từ chính các phím này (G8: chỉ mốc thời gian).
        self.rhythm.note(self.now_ms);
        let configured = self
            .assist
            .as_ref()
            .map_or(textvn_config::ASSIST_IDLE_MS_DEFAULT, |a| a.display.idle_ms);
        let ms = crate::assist::adaptive_idle_ms(configured, self.rhythm.median_gap());
        out.push(C::TimerStart {
            id: crate::assist::TIMER_IDLE,
            ms,
        });
    }

    /// Timer adapter cấp đã nhảy: dừng gõ đủ lâu ⇒ kiểm câu (luật chung 2b-1, loại `Idle` — E112:
    /// ≥ 3 từ như D11, câu đang dở ở dấu phẩy không bị báo "dấu phẩy cuối câu" — R2-154) và hiện bảng gợi ý nếu có lỗi.
    /// E212: từ cuối còn đang soạn (chưa gõ dấu cách) vẫn kiểm — người dùng thường dừng ngay sau chữ cuối.
    pub fn on_timer(&mut self, id: crate::TimerId, now_ms: u64, out: &mut Commands) {
        if id == crate::assist::TIMER_AUTOFIX {
            self.apply_pending_fix(now_ms, out);
            return;
        }
        // Đang chọn emoji inline (`:tên`) hoặc Quick Math Palette ⇒ không chồng bảng Trợ lý lên.
        if id != crate::assist::TIMER_IDLE
            || !self.assist_display_active()
            || self.inline.visible()
            || self.math_palette.is_active()
        {
            return;
        }
        let issues = self.idle_issues();
        if issues.is_empty() {
            self.hide_assist(out);
            return;
        }
        self.assist_visible = true;
        // Cùng câu mà `idle_issues` vừa kiểm (span của mục tính trong chuỗi này).
        let sentence = self.engine.sentence_tail(crate::assist::SENTENCE_MAX_CHARS);
        out.push(crate::assist::show_command(&sentence, &issues));
        self.shown = Some(ShownAssist { sentence, issues });
    }

    /// Trợ lý đang hiện / vừa ẩn (cổng chữ mờ `ASSIST_VISIBLE`).
    pub fn set_assist_visible(&mut self, visible: bool) {
        self.assist_visible = visible;
    }

    /// Cổng chữ mờ session biết được (P0-6 §5): ô secure, terminal, Trợ lý đang hiện, tiếng Việt tắt
    /// mà gợi ý cũng tắt. `TEXT_AFTER_CARET` là phép đo của OS — adapter áp khi vẽ.
    #[must_use]
    pub fn ghost_gates(&self) -> u32 {
        use crate::ghost::gate;
        let mut g = 0;
        if self.ctx.secure {
            g |= gate::SECURE;
        }
        if self.ctx.field_role == textvn_strategy::IME_FIELD_TERMINAL {
            g |= gate::TERMINAL;
        }
        if self.assist_visible {
            g |= gate::ASSIST_VISIBLE;
        }
        if !(self.ctx.enabled || self.engine.options().suggest_vn_complete) {
            g |= gate::SUGGEST_OFF;
        }
        g
    }

    /// EMOJI-5c: hint emoji "hiển thị thêm" bên cạnh chữ mờ (EMOJI-5b, KHÔNG đè `ghost_now`).
    /// Adapter vẽ glyph này cạnh chữ mờ nếu muốn; Tab vẫn chèn đúng chữ mờ (R2-173).
    /// Rào (secure/terminal/math/URL/đang duyệt vòng) đã nằm trong `Engine::emoji_ghost_hint`.
    #[must_use]
    pub fn emoji_ghost_hint(&self) -> Option<&'static str> {
        self.engine.emoji_ghost_hint()
    }

    /// EMOJI-2b: danh sách glyph emoticon đang gợi ý cho adapter vẽ bảng; `None` = bảng ẩn.
    #[must_use]
    pub fn emoticon_suggestions(&self) -> Option<&'static [&'static str]> {
        self.engine.emoticon_suggestions()
    }

    /// EMOJI-2b: số ký tự của emoticon đang nằm trong document (để Replace khi accept).
    #[must_use]
    pub fn emoticon_suggest_len(&self) -> u16 {
        self.engine.emoticon_suggest_len()
    }

    /// EMOJI-2b (review round 3, CHAN-1): accept emoticon/picker như một SỰ KIỆN session —
    /// hủy preedit, chỉ xoá phần ĐÃ COMMIT trong document, rồi commit glyph (đúng pipeline,
    /// adapter áp qua SessionCommand như mọi event khác). Ưu tiên emoticon đang khớp, nếu
    /// không thì tới picker đang mở.
    pub fn emoji_accept_cmd(&mut self, idx: u32, now_ms: u64, out: &mut Commands) {
        self.emoji_accept_inner(idx, now_ms, false, out);
    }

    /// REVIEW-6a CHAN-1: chấp nhận mục bảng inline — `force_picker = true` ⇒ LUÔN đi đường picker
    /// (glyph đúng mục đang hiện), không qua đường emoticon (có thể chèn glyph khác, vd `:D`).
    pub fn emoji_inline_accept_cmd(&mut self, idx: u32, now_ms: u64, out: &mut Commands) {
        self.emoji_accept_inner(idx, now_ms, true, out);
    }

    /// EMOJI-6f: chọn dòng "Mở bảng emoji đầy đủ" ở bảng `:` — xoá `:query` đã gõ (không chèn emoji, không học)
    /// rồi báo adapter mở Bảng Emoji đầy đủ (`EmojiOpenBrowser`).
    pub fn emoji_open_browser_cmd(&mut self, now_ms: u64, out: &mut Commands) {
        use crate::SessionCommand as C;
        self.set_now_ms(now_ms);
        let Some(q) = self.engine.emoji_picker_query() else {
            return;
        };
        let Some(_) = self.engine.emoji_picker_dismiss() else {
            return;
        };
        let mut tail: Vec<char> = Vec::with_capacity(q.len() + 1);
        tail.push(':');
        tail.extend(q.chars());
        let committed = u16::try_from(tail.len() - self.preedit_overlap(&tail)).unwrap_or(u16::MAX);
        self.last_preedit.clear();
        self.composer.cancel();
        if let Some(imk) = self.imk.as_mut() {
            imk.clear_marked();
        }
        self.surrounding = None;
        if committed > 0 {
            out.push(C::DeleteBefore { chars: committed });
        }
        out.push(C::SetPreedit {
            text: String::new(),
            cursor: 0,
        });
        out.push(C::EmojiOpenBrowser);
    }

    fn emoji_accept_inner(
        &mut self,
        idx: u32,
        now_ms: u64,
        force_picker: bool,
        out: &mut Commands,
    ) {
        use crate::SessionCommand as C;
        self.set_now_ms(now_ms);
        let emo_text = if force_picker {
            None
        } else {
            self.engine.emoticon_text()
        };
        let (tail, glyph) = if let Some(emo) = emo_text {
            let Some(o) = self.engine.emoji_accept_suggestion(idx as usize) else {
                return;
            };
            let Action::Replace { insert, .. } = o.action else {
                return;
            };
            (
                emo.chars().collect::<Vec<char>>(),
                insert.into_iter().collect::<String>(),
            )
        } else {
            let Some(q) = self.engine.emoji_picker_query() else {
                return;
            };
            let Some(o) = self.engine.emoji_picker_accept(idx as usize) else {
                return;
            };
            let Action::Replace { insert, .. } = o.action else {
                return;
            };
            // Cụm bị thay là cả dấu ':' mở picker ⇒ tail = ':' + query
            let mut tail: Vec<char> = Vec::with_capacity(q.len() + 1);
            tail.push(':');
            tail.extend(q.chars());
            (tail, insert.into_iter().collect::<String>())
        };
        // Phần đang preedit = overlap của đuôi chuỗi với preedit hiện tại (xem preedit_overlap);
        // chỉ phần CÒN LẠI (đã commit vào document) mới được DeleteBefore.
        let committed = u16::try_from(tail.len() - self.preedit_overlap(&tail)).unwrap_or(u16::MAX);
        self.last_preedit.clear();
        self.composer.cancel(); // hủy phần đang preedit — glyph thay toàn bộ, không commit chữ thô
        if let Some(imk) = self.imk.as_mut() {
            imk.clear_marked();
        }
        self.surrounding = None; // NIT review: D12 không dùng chữ trước caret cũ sau khi đã sửa tài liệu
                                 // R2-167: Commit phải đúng TRƯỚC khi ẩn preedit.
        if committed > 0 {
            out.push(C::DeleteBefore { chars: committed });
        }
        out.push(C::Commit { text: glyph });
        out.push(C::SetPreedit {
            text: String::new(),
            cursor: 0,
        });
    }

    /// EMOJI-2b: overlap của đuôi `tail` với phần đang preedit (Composer và last_preedit —
    /// IMK theo last_preedit, LINUX/TSF theo Composer; lấy max để không bỏ sót).
    fn preedit_overlap(&self, tail: &[char]) -> usize {
        let imk_marked: Vec<char> = self
            .imk()
            .map(|i| i.marked().chars().collect())
            .unwrap_or_default();
        let mut k = 0usize;
        for pre in [
            self.composer.current(),
            &self.last_preedit[..],
            &imk_marked[..],
        ] {
            let mut kk = 0usize;
            while kk < tail.len()
                && kk < pre.len()
                && tail[tail.len() - 1 - kk] == pre[pre.len() - 1 - kk]
            {
                kk += 1;
            }
            k = k.max(kk);
        }
        k
    }

    /// EMOJI-2b (CHAN-3): số ký tự của query picker đã commit trong document
    /// (= độ dài query trừ phần đang nằm trong preedit). 0 = picker đóng.
    #[must_use]
    pub fn emoji_picker_committed_len(&self) -> i32 {
        let Some(q) = self.engine.emoji_picker_query() else {
            return 0;
        };
        let mut tail: Vec<char> = Vec::with_capacity(q.len() + 1);
        tail.push(':');
        tail.extend(q.chars());
        (tail.len() - self.preedit_overlap(&tail)) as i32
    }

    /// EMOJI-2b: query của emoji picker (word sau `:`); `None` = picker đang đóng.
    #[must_use]
    pub fn emoji_picker_query(&self) -> Option<String> {
        self.engine.emoji_picker_query()
    }

    /// EMOJI-2b: range (start, end) của query picker trong buffer `recent` của engine
    /// (nội bộ — KHÔNG phải offset tài liệu; adapter dùng [`EngineHost::emoji_picker_committed_len`]).
    #[must_use]
    pub fn picker_query_range(&self) -> Option<(usize, usize)> {
        self.engine.picker_query_range()
    }

    /// EMOJI-2b: gợi ý picker dạng (glyph, shortcode), tối đa `limit` mục.
    #[must_use]
    pub fn emoji_picker_suggestions(&self, limit: usize) -> Vec<(&'static str, &'static str)> {
        self.engine
            .emoji_picker_suggestions(limit)
            .into_iter()
            .map(|e| (e.glyph, e.shortcode))
            .collect()
    }

    /// Chữ mờ hiện tại (R2-173: đúng phần Tab sẽ nối) sau cổng; rỗng = ẩn.
    #[must_use]
    pub fn ghost_now(&self) -> String {
        crate::ghost::ghost_text(self.engine.peek_completion().as_deref(), self.ghost_gates())
            .unwrap_or_default()
    }

    /// LOOP-5d: ghi lệnh `Ghost` bằng chuỗi mượn từ `peek_completion_with` + pool của `out` (0 cấp phát).
    fn push_ghost(&self, out: &mut Commands) {
        let gates = self.ghost_gates();
        self.engine.peek_completion_with(|p| {
            let g = crate::ghost::ghost_str(p, gates).unwrap_or("");
            out.push_ghost_str(g);
        });
    }

    /// Sau quyết định của key-down: vẽ chữ mờ ngay, hoãn tới key-up (E79) hoặc giữ nguyên (R2-134).
    fn ghost_after_down(&mut self, key: KeyKind, vk_: u32, out: &mut Commands) {
        use crate::ghost::{ghost_timing, GhostTiming};
        use crate::SessionCommand as C;
        let eaten = out.decision().unwrap_or(false);
        let mut timing = ghost_timing(key, eaten);
        if self.imk.is_some() && timing == GhostTiming::AfterKeyUp {
            // IMK không nhận key-up và vẽ ở bảng ứng viên (không neo caret) ⇒ vẽ ngay như
            // `updatePredictionPreview` của mã cũ.
            timing = GhostTiming::Now;
        }
        match timing {
            GhostTiming::Now => {
                self.ghost_after_up = None;
                self.push_ghost(out);
            }
            GhostTiming::AfterKeyUp => {
                self.ghost_after_up = Some(vk_);
                out.push(C::GhostAfterKeyUp);
            }
            GhostTiming::Keep => {}
        }
    }

    /// Key-up của phím đang hoãn chữ mờ (E79) ⇒ vẽ.
    fn ghost_after_key_up(&mut self, vk_: u32, out: &mut Commands) {
        if self.ghost_after_up == Some(vk_) {
            self.ghost_after_up = None;
            self.push_ghost(out);
        }
    }

    /// SF-SO pha 2d: engine + chế độ IMK (macOS) với chiến lược xuất đã phân giải.
    #[must_use]
    pub fn new_imk(opts: EngineOptions, strategy: ImkStrategy) -> Self {
        let mut h = Self::new(ComposePolicy::TSF, opts);
        h.imk = Some(ImkHost::new(strategy));
        h
    }

    /// Hint chiến lược của ngữ cảnh engine (IMK: chiến lược `ime_strategy_resolve` trả).
    pub fn set_hint(&mut self, hint: i64) {
        if self.ctx.hint != hint {
            self.ctx.hint = hint;
            self.engine.set_context(self.ctx.clone());
        }
    }

    /// Đổi chiến lược xuất IMK (config `non_preedit` vừa đổi).
    pub fn set_imk_strategy(&mut self, strategy: ImkStrategy) {
        if let Some(imk) = self.imk.as_mut() {
            imk.set_strategy(strategy);
        }
    }

    /// Trạng thái IMK (nếu là session macOS).
    #[must_use]
    pub fn imk(&self) -> Option<&ImkHost> {
        self.imk.as_ref()
    }

    /// Thay engine mới (adapter tạo lại instance) — giữ ngữ cảnh ô và composition đang mở.
    pub fn renew(&mut self, opts: EngineOptions) {
        self.engine = Engine::new(opts);
        self.engine.set_context(self.ctx.clone());
    }

    /// Đóng composition nguyên văn (commit trước khi ẩn), không đụng engine.
    pub fn end(&mut self, out: &mut Commands) {
        if let Some(imk) = self.imk.as_mut() {
            imk.commit_marked(out);
            return;
        }
        self.composer.end(out);
    }

    /// Preedit engine trả ở lần gọi gần nhất.
    #[must_use]
    pub fn last_preedit(&self) -> String {
        self.last_preedit.iter().collect()
    }

    /// `ACTION_*` của key-down gần nhất.
    #[must_use]
    pub fn last_down_action(&self) -> u32 {
        self.last_down_action
    }

    /// Engine (đọc — dự đoán, trợ lý…).
    #[must_use]
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Đang có từ soạn dở (preedit/marked) hay không.
    #[must_use]
    pub fn is_composing(&self) -> bool {
        self.composer.is_composing()
            || self
                .imk
                .as_ref()
                .is_some_and(crate::imk_host::ImkHost::is_composing)
    }

    /// Engine (ghi — adapter còn cần cho các API chưa vào session).
    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }

    /// Chữ đang soạn.
    #[must_use]
    pub fn composer(&self) -> &Composer {
        &self.composer
    }

    fn linux(&self) -> bool {
        self.composer.policy() == ComposePolicy::LINUX
    }

    /// Đổi tuỳ chọn engine (config reload).
    pub fn set_options(&mut self, opts: EngineOptions) {
        self.engine.set_options(opts);
    }

    /// SF-15c: client xoá được chữ đã commit không ([`Composer::set_can_delete`]).
    pub fn set_can_delete(&mut self, on: bool) {
        self.composer.set_can_delete(on);
    }

    /// Ngữ cảnh ô nhập (adapter đo): secure, vai trò ô, caps ứng dụng, hint, app id. `enabled` lấy từ
    /// chế độ Việt/Anh của session.
    pub fn set_field(&mut self, secure: bool, field_role: u32, caps: u32, hint: i64, app_id: &str) {
        self.ctx.secure = secure;
        self.ctx.field_role = field_role;
        self.ctx.caps = caps;
        self.ctx.hint = hint;
        self.ctx.app_id = app_id.chars().take(128).collect();
        self.engine.set_context(self.ctx.clone());
    }

    /// Bật/tắt tiếng Việt cho engine.
    pub fn set_enabled(&mut self, on: bool) {
        if self.ctx.enabled != on {
            self.ctx.enabled = on;
            self.engine.set_context(self.ctx.clone());
        }
    }

    /// Tiếng Việt tắt nhưng phím vẫn qua engine (E98 — luật chung của CẢ 3 adapter cũ: TSF
    /// `engine_mode`, IBus/Fcitx5 `passthrough_on`): còn gõ tắt (`allow_macro_when_vi_off`), Math
    /// (`math.enabled`) hoặc dự đoán tiếng Anh (`suggest.enabled`) ngoài terminal (Tab của shell,
    /// R2-144).
    /// SF-10 (chủ repo 2026-11-29): Trợ lý bật ⇒ phím Mode EN cũng qua engine để engine có câu tiếng
    /// Anh mà kiểm (chữ EN thành preedit như khi bật dự đoán tiếng Anh).
    fn vi_off_passthrough(&self) -> bool {
        let o = self.engine.options();
        let terminal = self.ctx.field_role == textvn_strategy::IME_FIELD_TERMINAL;
        o.allow_macro_when_vi_off
            || o.math.enabled
            || (o.suggest_vn_complete && !terminal)
            || self.assist_configured()
    }

    /// Phím có tới engine không (ngược của cổng adapter) — adapter/shadow dùng để đối chiếu.
    #[must_use]
    pub fn reaches_engine(&self, vk_: u32, ch: u32, mods: u32) -> bool {
        !self.gated(vk_, ch, mods)
    }

    /// AltGr của Math (3 OS): Ctrl+Alt[+Shift] + phím in được khi `math.enabled` và
    /// `math.altgr_enabled` (E62 / MATH-2 — thống nhất Windows, macOS, Linux).
    fn math_altgr_allowed(&self, mods: u32) -> bool {
        let m = mods & !MOD_CAPS;
        let o = self.engine.options();
        (m == (MOD_CTRL | MOD_ALT) || m == (MOD_CTRL | MOD_ALT | MOD_SHIFT))
            && o.math.enabled
            && o.math.altgr_enabled
    }

    /// MATH-2: tra cứu tổ hợp phím tắt Math trong `config.math.hotkeys[]` (G22: một nguồn cho 3 OS).
    /// Ô secure hoặc phím bơm (`MOD_INJECTED`) ⇒ `None`.
    #[must_use]
    pub fn math_hotkey_action(&self, vk_: u32, mods: u32) -> Option<&str> {
        if self.ctx.secure || mods & MOD_INJECTED != 0 {
            return None;
        }
        match_math_hotkey(&self.engine.options().math.hotkeys, vk_, mods)
    }

    /// MATH-4 (G22): chuyển đổi công thức clipboard theo app/mode hiện hành của session và ghi
    /// Dream RSI (G19). Từ chối tuyệt đối khi ô secure (G8), khi Math hoặc Smart Paste đang tắt,
    /// hoặc khi nội dung bị từ chối cứng (`is_hard_reject`).
    pub fn smart_paste_convert(
        &mut self,
        clipboard_utf8: &str,
    ) -> Option<textvn_math::clipboard::SmartPastePayload> {
        let m = &self.engine.options().math;
        if self.ctx.secure || !m.enabled || !m.clipboard_smart_paste {
            return None;
        }
        let profile = match m.output_mode {
            textvn_math::MathOutputMode::AutoByApp => {
                textvn_math::app_bridge::AppProfile::new(&self.ctx.app_id, "", "")
            }
            textvn_math::MathOutputMode::Latex => textvn_math::app_bridge::AppProfile {
                format: textvn_math::app_bridge::AppFormatKind::Latex,
                ..textvn_math::app_bridge::AppProfile::default()
            },
            textvn_math::MathOutputMode::Typst => textvn_math::app_bridge::AppProfile {
                format: textvn_math::app_bridge::AppFormatKind::Typst,
                ..textvn_math::app_bridge::AppProfile::default()
            },
            textvn_math::MathOutputMode::Normal | textvn_math::MathOutputMode::UnicodeMath => {
                textvn_math::app_bridge::AppProfile {
                    format: textvn_math::app_bridge::AppFormatKind::Unicode,
                    ..textvn_math::app_bridge::AppProfile::default()
                }
            }
        };
        let payload = textvn_math::clipboard::smart_convert(clipboard_utf8, &profile, true)?;
        self.engine.math_palette_record_accept(&payload.text, 0);
        Some(payload)
    }

    /// MATH-2 + MATH-3 + MATH-4: xử lý tổ hợp phím tắt Math (`toggle_sticky`/`toggle_math`,
    /// `cycle_mode`, `palette`, `smart_paste`) ngay trong session cho mọi nền tảng (Windows, macOS
    /// IMK, Linux IBus/Fcitx5/Wayland): chốt từ đang soạn, cập nhật tuỳ chọn tại chỗ để hiệu lực
    /// tức thì (kể cả Linux không có tray), đồng thời phát `SessionCommand::Ipc` / `MathSmartPaste`.
    fn try_math_hotkey(&mut self, vk_: u32, mods: u32, out: &mut Commands) -> bool {
        use crate::SessionCommand as C;
        let action = match self.math_hotkey_action(vk_, mods) {
            Some("toggle_sticky" | "toggle_math") => 1u8,
            Some("cycle_mode") => 2u8,
            Some("palette") => 3u8,
            Some("smart_paste") => 4u8,
            _ => return false,
        };
        if action == 4 {
            let m = &self.engine.options().math;
            if !(m.enabled && m.clipboard_smart_paste) {
                return false;
            }
            self.reset(false, out);
            self.hide_assist(out);
            out.push(C::MathSmartPaste);
            out.push(C::EatKey);
            return true;
        }
        if action == 3 {
            let m = &self.engine.options().math;
            if !(m.enabled || m.palette_enabled) {
                return false;
            }
            if self.math_palette.is_active() {
                self.close_math_palette(out);
            } else {
                let max_results = m.palette_max_results;
                self.reset(false, out);
                self.hide_assist(out);
                self.math_palette.open(max_results, self.now_ms);
                self.emit_math_palette_ui(out);
            }
            out.push(C::EatKey);
            return true;
        }
        self.reset(false, out);
        let mut opts = self.engine.options().clone();
        match action {
            1 => {
                opts.math.enabled = !opts.math.enabled;
                self.engine.set_options(opts);
                out.push(C::Ipc(textvn_ipc::Message::ToggleMath));
            }
            2 => {
                opts.math.output_mode = cycle_math_output_mode(opts.math.output_mode);
                self.engine.set_options(opts);
                out.push(C::Ipc(textvn_ipc::Message::CycleMathMode));
            }
            _ => unreachable!(),
        }
        out.push(C::EatKey);
        true
    }

    /// Phím bị cổng adapter chặn: phím bơm (`VK_PACKET`/`VK_PROCESSKEY` trên Windows), chord (TSF:
    /// Ctrl/Alt/Win trừ Ctrl+Space và AltGr Math — E104; Linux: chừa Ctrl+Space và AltGr Math, tính Meta), ô
    /// secure, tiếng Việt tắt (trừ [`Self::vi_off_passthrough`]).
    fn gated(&self, vk_: u32, ch: u32, mods: u32) -> bool {
        let injected = mods & MOD_INJECTED != 0;
        let mods = mods & !MOD_INJECTED;
        let chord = if self.linux() {
            mods & (MOD_CTRL | MOD_ALT | MOD_SUPER | MOD_META) != 0
                && !linux_ctrl_space(vk_, ch, mods)
                && !self.math_altgr_allowed(mods)
        } else {
            let ctrl_space = vk_ == vk::SPACE && (mods & !MOD_CAPS) == MOD_CTRL;
            (mods & (MOD_CTRL | MOD_ALT | MOD_SUPER) != 0
                && !ctrl_space
                && !self.math_altgr_allowed(mods))
                || vk_ == vk::PACKET
                || vk_ == vk::PROCESSKEY
        };
        injected || chord || self.ctx.secure || !(self.ctx.enabled || self.vi_off_passthrough())
    }

    /// Key-down qua engine; luôn phát đúng một `EatKey`/`ForwardKey`.
    pub fn key_down(&mut self, vk_: u32, ch: u32, mods: u32, out: &mut Commands) {
        use crate::SessionCommand as C;
        if self.pending_fix.is_some() && !is_modifier_vk(vk_) {
            // Phím mới tới trước timer: chữ trước caret đã/sẽ đổi ⇒ bản sửa hẹn (Mode 2 ở `.`, Ctrl+Space
            // khi đang soạn) hết hiệu lực — không để lần đo cũ khớp D12 rồi xoá lệch vị trí.
            self.pending_fix = None;
            out.push(C::TimerCancel {
                id: crate::assist::TIMER_AUTOFIX,
            });
        }
        if self.try_math_hotkey(vk_, mods, out) {
            return;
        }
        // MATH-3: Quick Math Symbol Palette đang mở ⇒ mọi phím lọc/điều hướng/chọn/đóng xử lý một nguồn.
        if self.math_palette.is_active() {
            if is_modifier_vk(vk_) {
                out.push(C::ForwardKey);
                return;
            }
            let max_results = self.engine.options().math.palette_max_results;
            match self
                .math_palette
                .on_key(vk_, ch, mods & !MOD_INJECTED, max_results, self.now_ms)
            {
                crate::math_palette::MathPaletteAction::Update => {
                    self.emit_math_palette_ui(out);
                    out.push(C::EatKey);
                    return;
                }
                crate::math_palette::MathPaletteAction::Close => {
                    self.close_math_palette(out);
                    out.push(C::EatKey);
                    return;
                }
                crate::math_palette::MathPaletteAction::Accept { entry, query_chars } => {
                    self.commit_math_palette_entry(entry, query_chars, out);
                    out.push(C::EatKey);
                    return;
                }
                crate::math_palette::MathPaletteAction::CloseAndForward => {
                    self.close_math_palette(out);
                    out.push(C::ForwardKey);
                    return;
                }
            }
        }
        if self.assist_key_before_engine(vk_, ch, mods, out) {
            return;
        }
        // EMOJI-6a: bảng inline đang hiện ⇒ session tự nuốt phím điều hướng/chọn/đóng.
        if self.inline.visible() {
            match self.inline.on_key(vk_) {
                crate::emoji::InlineKey::Eat => {
                    // Esc (đóng bảng) cũng cần báo adapter ẩn ⇒ phát Hide nếu vừa ẩn và xoá chữ ký.
                    if !self.inline.visible() {
                        self.hide_inline(out);
                    }
                    out.push(C::EatKey);
                    return;
                }
                crate::emoji::InlineKey::Accept => {
                    let idx = self.inline.selected() as u32;
                    let more = self.inline.is_more(idx as usize);
                    self.inline.after_accept();
                    self.hide_inline(out);
                    if more {
                        // EMOJI-6f: dòng "Mở bảng emoji đầy đủ" — xoá `:query`, không chèn emoji.
                        self.emoji_open_browser_cmd(self.now_ms, out);
                    } else {
                        // CHAN-1: đi đường picker tường minh — chèn đúng glyph mục đang hiện.
                        self.emoji_inline_accept_cmd(idx, self.now_ms, out);
                    }
                    out.push(C::EatKey);
                    return;
                }
                crate::emoji::InlineKey::Pass => {
                    // Enter với query rỗng: bảng vừa ẩn để phím đi tiếp ⇒ báo adapter ẩn và xoá chữ ký.
                    if !self.inline.visible() {
                        self.hide_inline(out);
                    }
                }
            }
        }
        let on_demand = (mods & MOD_INJECTED == 0)
            .then(|| self.on_demand_snapshot(vk_, ch, mods))
            .flatten();
        if self.imk.is_some() {
            self.imk_key_down(vk_, ch, mods, out);
            self.on_demand_show(on_demand, out);
            return;
        }
        let injected = mods & MOD_INJECTED != 0;
        let raw = mods & !MOD_INJECTED;
        let gated = self.gated(vk_, ch, mods);
        // IBus/Fcitx5 gửi engine phím đã chuẩn hoá ở đường thường (`lc_key_to_ime`).
        let linux_key = (self.linux() && !is_modifier_vk(vk_) && !gated)
            .then(|| linux_key_to_engine(vk_, ch, raw));
        // TSF (`KeyEditSession`): phím phân loại KÈM modifier (Ctrl+Space, AltGr) — E104.
        let tsf_key = (!self.linux() && !is_modifier_vk(vk_) && !gated)
            .then(|| KeyKind::classify_with_mods(vk_, ch, raw));
        let (evk, ech) = linux_key.map_or((vk_, ch), |(_, v, c)| (v, c));
        self.engine.set_now_ms(self.now_ms);
        let outcome = self.engine.key(&KeyEvent {
            vk: evk,
            ch: ech,
            mods: raw,
            key_down: true,
            is_repeat: false,
            is_injected: injected,
        });
        self.last_preedit.clone_from(&outcome.preedit);
        self.last_down_action = action_code(&outcome);
        if is_modifier_vk(vk_) && matches!(outcome.action, Action::Pass) {
            out.push(C::ForwardKey);
            return;
        }
        if gated {
            self.composer.end(out);
            if self.linux() {
                self.engine.reset();
            }
            out.push(C::ForwardKey);
            return;
        }
        let key = match (linux_key, tsf_key) {
            (Some((k, _, _)), _) => k,
            (None, Some(k)) => k,
            (None, None) => KeyKind::classify(vk_, ch),
        };
        fill_step(&mut self.step, &outcome);
        let plan = self.composer.key_meta(key, &self.step, true, out);
        // LOOP-5: trả bộ đệm `insert`/`preedit` cho engine (phím biến đổi kế không cấp phát).
        self.engine.recycle(outcome);
        if plan.reset_engine {
            self.engine.reset();
        }
        self.ghost_after_down(key, vk_, out);
        self.assist_after_down(key, out);
        self.plan_auto_fix_after_down(key, out);
        self.on_demand_show(on_demand, out);
    }

    /// Key-up qua engine (Ctrl tap RESTORE, chốt từ ở key-up).
    pub fn key_up(&mut self, vk_: u32, ch: u32, mods: u32, out: &mut Commands) {
        if self.imk.is_some() {
            self.imk_key_up(vk_, ch, mods, out);
        } else {
            self.compose_key_up(vk_, ch, mods, out);
        }
        self.ghost_after_key_up(vk_, out);
    }

    fn compose_key_up(&mut self, vk_: u32, ch: u32, mods: u32, out: &mut Commands) {
        let injected = mods & MOD_INJECTED != 0;
        let raw = mods & !MOD_INJECTED;
        let outcome = self.engine.key(&KeyEvent {
            vk: vk_,
            ch,
            mods: raw,
            key_down: false,
            is_repeat: false,
            is_injected: injected,
        });
        self.last_preedit.clone_from(&outcome.preedit);
        if !matches!(outcome.action, Action::Pass) {
            if !self.gated(vk_, ch, mods) {
                let key = if self.linux() {
                    KeyKind::Other
                } else {
                    KeyKind::classify(vk_, ch)
                };
                fill_step(&mut self.step, &outcome);
                let plan = self.composer.key_meta(key, &self.step, false, out);
                if plan.reset_engine {
                    self.engine.reset();
                }
            } else {
                self.composer.end(out);
            }
        } else if outcome.flags & FLAG_WORD_END != 0 {
            self.composer.end(out);
        }
        // LOOP-5c: key-up cũng mang `preedit` từ pool của engine ⇒ trả lại.
        self.engine.recycle(outcome);
    }

    /// Đóng composition nguyên văn (mất focus, `:reset`) rồi reset engine; `line_start` = giữ mốc đầu
    /// dòng (R2-171).
    pub fn reset(&mut self, line_start: bool, out: &mut Commands) {
        // MATH-3: mất focus / reset khi Quick Math Palette đang mở ⇒ thu hồi preedit tìm kiếm, không chốt chữ tạm.
        if self.math_palette.is_active() {
            self.close_math_palette(out);
        }
        // REVIEW-6bcd CHAN-4: focus out / reset phải ẩn bảng inline QUA session (adapter chỉ vẽ theo
        // lệnh Hide) — nếu không, phím ↑↓/Enter/Esc vẫn bị nuốt trong khi bảng đã mất.
        if self.inline.visible() {
            self.inline.force_hide();
            self.hide_inline(out);
        }
        if let Some(imk) = self.imk.as_mut() {
            imk.commit_marked(out);
        } else {
            self.composer.end(out);
        }
        if line_start {
            self.engine.reset_with_tail("\n");
        } else {
            self.engine.reset();
        }
    }
}

impl EngineHost {
    /// IMK key-down (`TextVNInputController.handle`, nhánh áp outcome — trợ lý tắt; cổng phím riêng
    /// của macOS chưa vào session): Ctrl đứng riêng chỉ đi qua (tap xử lý ở key-up); lỗi engine ⇒ đi
    /// qua; COMMIT/RESTORE kết thúc bằng Enter/Tab ⇒ bỏ ký tự đó và để app nhận phím thật.
    fn imk_key_down(&mut self, vk_: u32, ch: u32, mods: u32, out: &mut Commands) {
        use crate::SessionCommand as C;
        let injected = mods & MOD_INJECTED != 0;
        let raw = mods & !MOD_INJECTED;
        if vk_ == vk::CONTROL && ch == 0 && raw == 0 {
            out.push(C::ForwardKey);
            return;
        }
        let o = self.engine.key(&KeyEvent {
            vk: vk_,
            ch,
            mods: raw,
            key_down: true,
            is_repeat: false,
            is_injected: injected,
        });
        self.last_preedit.clone_from(&o.preedit);
        self.last_down_action = action_code(&o);
        if o.flags & FLAG_ERROR != 0 {
            self.engine.recycle(o);
            out.push(C::ForwardKey);
            return;
        }
        let mut stripped: Option<Outcome> = None;
        let forward = if o.flags & FLAG_WORD_END != 0 && (vk_ == vk::RETURN || vk_ == vk::TAB) {
            stripped = without_native_boundary(&o);
            stripped.is_some()
        } else {
            false
        };
        let apply = stripped.as_ref().unwrap_or(&o);
        let Some(imk) = self.imk.as_mut() else {
            self.engine.recycle(o);
            return;
        };
        let eaten = if matches!(apply.action, Action::Pass) {
            let consumed = apply.flags & FLAG_CONSUMED != 0;
            // E116: phím sinh chữ giữ buffer câu (app chèn đúng ký tự engine đã ghi).
            if imk.commit_marked(out) && !consumed && !crate::imk::pass_keeps_sentence(vk_, ch, raw)
            {
                self.engine.reset();
            }
            consumed
        } else {
            if imk.apply(apply, out) {
                self.engine.reset();
            }
            // E122: Math template (IMK `target.moveLeft` như mã cũ `TextVNInputController`).
            if apply.cursor_left > 0 {
                out.push(C::CaretLeft {
                    n: apply.cursor_left,
                });
            }
            !forward
        };
        self.engine.recycle(o);
        out.push(if eaten { C::EatKey } else { C::ForwardKey });
        let key = KeyKind::classify_with_mods(vk_, ch, raw);
        self.ghost_after_down(key, vk_, out);
        self.assist_after_down(key, out);
        self.plan_auto_fix_after_down(key, out);
    }

    /// IMK key-up: chỉ Ctrl đứng riêng (Ctrl tap ≤ 400 ms đã được `Session` lọc — E103) ⇒ engine thấy
    /// cặp Ctrl xuống/lên (`ImeEngine.ctrlTap`); key-up khác không tới engine.
    fn imk_key_up(&mut self, vk_: u32, ch: u32, mods: u32, out: &mut Commands) {
        let raw = mods & !MOD_INJECTED;
        if !(vk_ == vk::CONTROL && ch == 0 && raw == 0) {
            return;
        }
        let o_down = self.engine.key(&KeyEvent {
            vk: vk::CONTROL,
            ch: 0,
            mods: MOD_CTRL,
            key_down: true,
            is_repeat: false,
            is_injected: false,
        });
        self.engine.recycle(o_down);
        let o = self.engine.key(&KeyEvent {
            vk: vk::CONTROL,
            ch: 0,
            mods: 0,
            key_down: false,
            is_repeat: false,
            is_injected: false,
        });
        self.last_preedit.clone_from(&o.preedit);
        let Some(imk) = self.imk.as_mut() else {
            self.engine.recycle(o);
            return;
        };
        if matches!(o.action, Action::Pass) {
            if o.flags & FLAG_WORD_END != 0 {
                imk.commit_marked(out);
            }
        } else if imk.apply(&o, out) {
            self.engine.reset();
        }
        self.engine.recycle(o);
    }
}

/// Ctrl+Space của adapter Linux (Space theo vk HOẶC ch).
fn linux_ctrl_space(vk_: u32, ch: u32, mods: u32) -> bool {
    (vk_ == vk::SPACE || ch == ' ' as u32) && (mods & !MOD_CAPS) == MOD_CTRL
}

/// `lc_key_classify_with_mods` + `lc_key_to_ime`: loại phím và (vk, ch) gửi engine của IBus/Fcitx5.
#[must_use]
pub fn linux_key_to_engine(vk_: u32, ch: u32, mods: u32) -> (KeyKind, u32, u32) {
    let key = if linux_ctrl_space(vk_, ch, mods) {
        KeyKind::CtrlSpace
    } else {
        KeyKind::classify_with_mods(vk_, ch, mods)
    };
    let evk = match key {
        KeyKind::Backspace => vk::BACK,
        KeyKind::Tab => vk::TAB,
        KeyKind::Enter => vk::RETURN,
        KeyKind::Escape => vk::ESCAPE,
        KeyKind::CtrlSpace | KeyKind::Char(' ') => vk::SPACE,
        _ => vk_,
    };
    (key, evk, key.engine_ch())
}

/// MATH-2 (G22): phân tích chuỗi tổ hợp phím trong `config.math.hotkeys[]` (vd. `"Ctrl+Shift+M"`,
/// `"Ctrl+Alt+Space"`, `"Ctrl+Alt+F8"`) thành `(vk_chuẩn, mods_mask)`. Yêu cầu ít nhất 1 phím bổ
/// trợ và đúng 1 phím chính; chuỗi sai trả `None` (fail-safe).
#[must_use]
pub fn parse_hotkey_combo(combo: &str) -> Option<(u32, u32)> {
    let mut mods = 0u32;
    let mut key: Option<u32> = None;
    for raw in combo.split('+') {
        let tok = raw.trim();
        if tok.is_empty() {
            return None;
        }
        if tok.eq_ignore_ascii_case("ctrl") || tok.eq_ignore_ascii_case("control") {
            mods |= MOD_CTRL;
        } else if tok.eq_ignore_ascii_case("alt")
            || tok.eq_ignore_ascii_case("option")
            || tok.eq_ignore_ascii_case("opt")
        {
            mods |= MOD_ALT;
        } else if tok.eq_ignore_ascii_case("shift") {
            mods |= MOD_SHIFT;
        } else if tok.eq_ignore_ascii_case("super") || tok.eq_ignore_ascii_case("win") {
            mods |= MOD_SUPER;
        } else if tok.eq_ignore_ascii_case("meta")
            || tok.eq_ignore_ascii_case("cmd")
            || tok.eq_ignore_ascii_case("command")
        {
            mods |= MOD_META;
        } else {
            if key.is_some() {
                return None;
            }
            let vk_parsed = if tok.len() == 1 {
                let b = tok.as_bytes()[0];
                if b.is_ascii_alphabetic() {
                    u32::from(b.to_ascii_uppercase())
                } else if b.is_ascii_digit() {
                    u32::from(b)
                } else {
                    return None;
                }
            } else if tok.eq_ignore_ascii_case("space") {
                vk::SPACE
            } else if tok.eq_ignore_ascii_case("tab") {
                vk::TAB
            } else if tok.eq_ignore_ascii_case("enter") || tok.eq_ignore_ascii_case("return") {
                vk::RETURN
            } else if tok.eq_ignore_ascii_case("esc") || tok.eq_ignore_ascii_case("escape") {
                vk::ESCAPE
            } else if (tok.starts_with('F') || tok.starts_with('f')) && tok.len() <= 3 {
                let num: u32 = tok[1..].parse().ok()?;
                if (1..=12).contains(&num) {
                    0x6F + num
                } else {
                    return None;
                }
            } else {
                return None;
            };
            key = Some(vk_parsed);
        }
    }
    let vk_val = key?;
    if mods == 0 {
        return None;
    }
    Some((vk_val, mods))
}

/// MATH-2: tìm hành động Math khớp `(vk, mods)` trong danh sách `config.math.hotkeys`.
/// Bỏ qua `MOD_CAPS` và `MOD_INJECTED` khi so modifier.
#[must_use]
pub fn match_math_hotkey(
    hotkeys: &[textvn_math::config::HotkeySpec],
    vk_: u32,
    mods: u32,
) -> Option<&str> {
    let want_mods = mods & !(MOD_CAPS | MOD_INJECTED);
    if want_mods == 0 {
        return None;
    }
    for spec in hotkeys {
        if let Some((hvk, hmods)) = parse_hotkey_combo(&spec.combo) {
            if hvk == vk_ && hmods == want_mods {
                return Some(spec.action.as_ref());
            }
        }
    }
    None
}

/// MATH-2: thứ tự xoay vòng chế độ đầu ra Math thống nhất với `tray/src/svc.rs`:
/// `AutoByApp → Normal → Latex → UnicodeMath → Typst → AutoByApp`.
#[must_use]
pub const fn cycle_math_output_mode(
    cur: textvn_math::MathOutputMode,
) -> textvn_math::MathOutputMode {
    use textvn_math::MathOutputMode as M;
    match cur {
        M::AutoByApp => M::Normal,
        M::Normal => M::Latex,
        M::Latex => M::UnicodeMath,
        M::UnicodeMath => M::Typst,
        M::Typst => M::AutoByApp,
    }
}
