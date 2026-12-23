// SPDX-License-Identifier: GPL-3.0-or-later
//! HK-11 (E209) — Trợ lý ở chế độ hook (`textvn-hook.exe`), logic thuần, không Win32.
//!
//! Hook không có document (không preedit, không đọc được chữ trước con trỏ như TSF) nên không chạy cả
//! `Session`; mọi LUẬT vẫn lấy từ [`crate::assist`] (G22): nhịp dừng gõ, kiểm câu loại `Idle`, ngữ nghĩa sửa.
//! Phần riêng của hook ở đây:
//! - Trợ lý chỉ chạy ở ô không phải mật khẩu, không phải terminal, app không bị tắt riêng.
//! - Bản sửa chỉ được áp khi câu engine đang giữ ĐÚNG BẰNG câu trên bảng. Click chuột, mũi tên, đổi ô, chord đều
//!   xoá câu của engine (HK-01/HK-05) nên câu còn nguyên nghĩa là con trỏ vẫn ở cuối câu vừa gõ (thay cổng D12).

use crate::assist::{self, CheckKind, PendingFix, TypingRhythm};
use crate::hook_rules::{InjectStep, SELECTION_GUARD_CHAR};
use textvn_config::AssistSettings;
use textvn_core::keymap::vk;

/// Chọn bằng Alt+1..3: nhịp chờ phím bổ trợ nhả hẳn trước khi sửa (mili giây).
pub const APPLY_WAIT_TICK_MS: u32 = 10;
/// Số nhịp chờ tối đa (≈ 0,5 giây vì timer Windows ~15 ms một nhịp); quá thì không sửa.
pub const APPLY_WAIT_TICKS: u32 = 32;

/// App terminal trên Windows: không kiểm câu (lệnh shell không phải văn bản), như `IME_FIELD_TERMINAL` của TSF.
pub const TERMINAL_EXES: &[&str] = &[
    "windowsterminal.exe",
    "openconsole.exe",
    "conhost.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "wezterm-gui.exe",
    "alacritty.exe",
    "mintty.exe",
    "putty.exe",
];

/// Cài đặt + nhịp gõ của Trợ lý trong tiến trình hook.
#[derive(Debug, Clone)]
pub struct HookAssist {
    settings: AssistSettings,
    personal: Vec<(String, String)>,
    auto_capitalize: bool,
    on: bool,
    rhythm: TypingRhythm,
}

impl HookAssist {
    /// Từ cấu hình hiệu lực; công tắc khay mặc định bật (như `IpcState` của TSF).
    #[must_use]
    pub fn new(config: textvn_config::Config) -> Self {
        let settings = config.assist.clone();
        let opts = crate::engine_opts::options_from_config(config);
        Self {
            settings,
            personal: opts.style_corrections,
            auto_capitalize: opts.auto_capitalize,
            on: true,
            rhythm: TypingRhythm::default(),
        }
    }

    /// Nạp lại cấu hình, giữ công tắc khay và nhịp gõ.
    pub fn configure(&mut self, config: textvn_config::Config) {
        let fresh = Self::new(config);
        self.settings = fresh.settings;
        self.personal = fresh.personal;
        self.auto_capitalize = fresh.auto_capitalize;
    }

    /// Công tắc Trợ lý ở khay (D20).
    pub fn set_enabled(&mut self, on: bool) {
        self.on = on;
    }

    /// Trợ lý có chạy ở ô này không.
    #[must_use]
    pub fn active(&self, app_id: &str, secure: bool) -> bool {
        self.on
            && !secure
            && assist::mode1_display_enabled(self.settings.mode)
            && !self.settings.is_app_disabled(app_id)
            && !TERMINAL_EXES.iter().any(|t| t.eq_ignore_ascii_case(app_id))
    }

    /// Một phím gõ chữ/xoá lúc `now_ms`: thời gian dừng gõ (ms) phải hẹn trước khi kiểm câu.
    pub fn note_typing(&mut self, now_ms: u64) -> u32 {
        self.rhythm.note(now_ms);
        assist::adaptive_idle_ms(self.settings.display.idle_ms, self.rhythm.median_gap())
    }

    /// Kiểm câu lúc dừng gõ; `None` = câu sạch hoặc quá ngắn (D11).
    #[must_use]
    pub fn check(&self, sentence: &str) -> Option<HookPanel> {
        let issues = assist::check_sentence(
            sentence,
            textvn_assist::syllables::SyllableTones::builtin(),
            &self.personal,
            CheckKind::Idle,
            self.auto_capitalize,
        );
        (!issues.is_empty()).then(|| HookPanel {
            sentence: sentence.to_owned(),
            issues,
        })
    }

    /// Nút "Sửa tất cả": kế hoạch sửa mọi lỗi sửa được của câu trên bảng.
    #[must_use]
    pub fn plan_all(
        &self,
        panel: &HookPanel,
        live_sentence: &str,
        glyph_len: impl Fn(&str) -> usize,
    ) -> Option<PendingFix> {
        if panel.sentence != live_sentence {
            return None;
        }
        assist::plan_user_fix(
            live_sentence,
            textvn_assist::syllables::SyllableTones::builtin(),
            &self.personal,
            self.auto_capitalize,
            glyph_len,
        )
    }
}

/// Bảng gợi ý đang hiện: câu đã kiểm + lỗi (thứ tự = chỉ số chọn).
#[derive(Debug, Clone)]
pub struct HookPanel {
    /// Câu engine giữ lúc kiểm.
    pub sentence: String,
    /// Lỗi trong câu.
    pub issues: Vec<textvn_assist::Issue>,
}

impl HookPanel {
    /// Kế hoạch sửa lỗi thứ `index`; `None` nếu câu đã đổi (`live_sentence`) hoặc mục chỉ để báo.
    #[must_use]
    pub fn plan_pick(
        &self,
        index: usize,
        live_sentence: &str,
        glyph_len: impl Fn(&str) -> usize,
    ) -> Option<PendingFix> {
        if self.sentence != live_sentence {
            return None;
        }
        assist::plan_pick_fix(&self.sentence, self.issues.get(index)?, glyph_len)
    }
}

/// Chuỗi phím áp bản sửa: ký tự đệm (HK-02), xoá đúng `delete_glyphs`, gõ lại. Khác `plan_injection` (một từ, tối đa
/// 64): đuôi câu dài tới [`assist::SENTENCE_MAX_CHARS`] ký tự, mỗi ký tự tối đa 2 glyph. Quá mức đó, hoặc bản thay
/// có ký tự điều khiển ⇒ `None`, KHÔNG cắt bớt (xoá thiếu là hỏng câu).
#[must_use]
pub fn plan_fix_injection(delete_glyphs: u32, replacement: &str) -> Option<Vec<InjectStep>> {
    let delete = usize::try_from(delete_glyphs).ok()?;
    if delete == 0
        || delete > assist::SENTENCE_MAX_CHARS * 2
        || replacement.chars().any(char::is_control)
    {
        return None;
    }
    let back = InjectStep::Key {
        vk: vk::BACK as u16,
        extended: false,
    };
    let mut steps = Vec::with_capacity(delete + 2 + replacement.len());
    steps.push(InjectStep::Unicode(SELECTION_GUARD_CHAR));
    steps.extend(std::iter::repeat_n(back, delete + 1));
    steps.extend(replacement.encode_utf16().map(InjectStep::Unicode));
    Some(steps)
}
