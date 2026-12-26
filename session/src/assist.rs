// SPDX-License-Identifier: GPL-3.0-or-later
//! Khối `assist` dùng chung 3 OS (P0-6 §5 hàng *assist*, task SF-5) — luật QUYẾT ĐỊNH của Trợ lý
//! ngữ pháp. Chuyển nguyên văn từ TSF `assist.rs`/`panel_idle.rs` (bản đã có test đầy đủ); Linux
//! (`lc_assist_idle_arms`, `lc_assist_live_key`) và macOS (`assistIdleArms`) dùng qua C ABI.
//!
//! Luật (test ở `session/tests/assist.rs` + bộ test TSF dùng lại qua `pub use`):
//! - **D11/AS-022**: trigger theo phím — `. ! ?` kết thúc câu (điểm hiển thị), `space , ; :` điểm
//!   kiểm tra im lặng.
//! - **R2-154/155**: idle 1 s — MỌI phím gõ chữ/dấu câu/xoá (kể cả khi đang soạn) hẹn lại timer khi
//!   tiếng Việt bật; Enter/Tab/Esc/Ctrl+Space/điều hướng không đổi câu nên không hẹn lại.
//! - **R-5/R-6**: Mode 2 tự sửa cả câu CHỈ khi `assist.mode == autocorrect` (mức an toàn); điểm hiển thị
//!   (Mode 1) bật khi `mode != off`; tự sửa chỉ ở trigger kết thúc câu.
//! - **R2-129/P9**: phím khi bảng gợi ý SỐNG đang hiện không chiếm phím gõ (gõ tiếp ⇒ giữ, adapter ẩn
//!   theo P9), `Esc` đóng, `Alt+1..3` áp gợi ý, `Ctrl+Shift+G` gọi lại, phím khác đóng rồi đi tiếp.

use crate::compose::KeyKind;
use textvn_config::AssistMode;
use textvn_core::keymap::{vk, MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_SHIFT, MOD_SUPER};

/// Loại trigger điểm kiểm tra assist (D11 · P4-0 §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssistTrigger {
    /// Không phải trigger.
    None,
    /// Ranh giới từ/vế: `space` `,` `;` `:` — điểm kiểm tra silent.
    Word,
    /// Kết thúc câu: `.` `!` `?` — điểm kiểm tra + điểm hiển thị.
    Sentence,
}

/// Phân loại phím trigger. Chỉ nhận phím **sinh ký tự thật** (`KeyKind::Char`) — Enter/Tab/
/// Backspace gây reset buffer, không phải check.
#[must_use]
pub fn assist_trigger(key: KeyKind) -> AssistTrigger {
    match key {
        KeyKind::Char('.' | '!' | '?') => AssistTrigger::Sentence,
        KeyKind::Char(' ' | ',' | ';' | ':') => AssistTrigger::Word,
        _ => AssistTrigger::None,
    }
}

/// R2-154/155: phím nào (re)lên lịch timer idle — MỌI phím gõ chữ/dấu câu/xoá, kể cả khi đang
/// composing, khi tiếng Việt bật.
#[must_use]
pub fn idle_arms(key: KeyKind, vi_enabled: bool) -> bool {
    vi_enabled && matches!(key, KeyKind::Char(_) | KeyKind::Backspace)
}

/// **Ngữ nghĩa Mode 2 duy nhất cho 3 OS** (R-5 · P4-0 §4.3): tự sửa cả câu bật khi
/// `assist.mode == "autocorrect"` — luôn ở mức **an toàn** (chỉ luật objective — D7). Khoá
/// `assist.auto_fix` còn trong config cho tương thích nhưng KHÔNG còn quyết định gì.
#[must_use]
pub fn mode2_auto_fix_enabled(mode: AssistMode) -> bool {
    mode == AssistMode::Autocorrect
}

/// **Điểm hiển thị (Mode 1) bật khi `assist.mode != "off"`** (R-6 · P4-0 §4.3): ở Mode 2, lỗi
/// **mơ hồ** vẫn phải hiện candidate (chỉ lỗi objective mới tự sửa).
#[must_use]
pub fn mode1_display_enabled(mode: AssistMode) -> bool {
    mode != AssistMode::Off
}

/// Có nên tự sửa cả câu (A3 / Mode 2) tại trigger này (R-5): Mode 2 đầy đủ VÀ trigger kết thúc
/// câu (`.` `!` `?`); space/,/: chỉ là điểm kiểm tra silent (D11).
#[must_use]
pub fn should_auto_fix_sentence(
    trigger: AssistTrigger,
    assist_enabled: bool,
    auto_fix_enabled: bool,
) -> bool {
    assist_enabled && auto_fix_enabled && trigger == AssistTrigger::Sentence
}

/// Có hiện overlay không: chỉ ở điểm hiển thị (kết thúc câu — D11), assist bật (D20), có lỗi.
#[must_use]
pub fn should_show_overlay(
    trigger: AssistTrigger,
    assist_enabled: bool,
    issue_count: usize,
) -> bool {
    assist_enabled && trigger == AssistTrigger::Sentence && issue_count > 0
}

/// Phím tác động lên bảng gợi ý đang hiện (P4-0 §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayAction {
    /// `↑` (hoặc `Shift+Tab`) — lỗi trước.
    Previous,
    /// `↓` (hoặc `Tab`) — lỗi kế.
    Next,
    /// `Enter` — áp dụng gợi ý của lỗi đang chọn.
    Apply,
    /// `Alt+1..3` — chọn + áp dụng gợi ý thứ `n` (0-based).
    Suggestion(usize),
    /// `Esc` — đóng, không sửa.
    Close,
    /// `Ctrl+Shift+G` — gọi lại bảng gợi ý gần nhất.
    Recall,
    /// Phím khác — đóng bảng rồi phím đi tiếp.
    Dismiss,
    /// Bảng sống: phím gõ tiếp — không chiếm phím (adapter ẩn theo P9 và hẹn lại idle).
    Keep,
}

/// Loại bảng gợi ý đang hiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupKind {
    /// Tự hiện theo câu (R2-129: không chiếm phím gõ).
    Live,
    /// Bôi đen + phím tắt.
    Selection,
    /// Gọi bằng phím tắt (Ctrl+Space/Option+Space).
    OnDemand,
}

/// Phím (VK canonical) tác động lên bảng gợi ý tương tác.
#[must_use]
pub fn overlay_action(vk: u32, mods: u32) -> OverlayAction {
    let mods = mods & !MOD_CAPS;
    let alt = mods & MOD_ALT != 0;
    let ctrl = mods & MOD_CTRL != 0;
    let sup = mods & MOD_SUPER != 0;
    let shift = mods & MOD_SHIFT != 0;

    if ctrl && shift && !alt && !sup && vk == VK_G {
        return OverlayAction::Recall;
    }
    if alt && !ctrl && !sup && !shift {
        return match vk {
            0x31..=0x33 => OverlayAction::Suggestion(vk as usize - 0x31),
            0x61..=0x63 => OverlayAction::Suggestion(vk as usize - 0x61),
            _ => OverlayAction::Dismiss,
        };
    }
    if ctrl || alt || sup {
        return OverlayAction::Dismiss;
    }
    match vk {
        vk::UP => OverlayAction::Previous,
        vk::TAB if shift => OverlayAction::Previous,
        vk::DOWN | vk::TAB => OverlayAction::Next,
        vk::RETURN if !shift => OverlayAction::Apply,
        vk::ESCAPE => OverlayAction::Close,
        _ => OverlayAction::Dismiss,
    }
}

/// VK `G` (`Ctrl+Shift+G` gọi lại bảng gợi ý).
pub const VK_G: u32 = 0x47;

/// Phím gõ chữ (VK canonical, không Ctrl/Alt/Win): chữ, số, cách, dấu câu OEM, bàn phím số, xoá.
#[must_use]
pub fn is_typing_key(vk: u32, mods: u32) -> bool {
    if mods & (MOD_CTRL | MOD_ALT | MOD_SUPER) != 0 {
        return false;
    }
    matches!(
        vk,
        0x08 | 0x20 | 0x30..=0x39 | 0x41..=0x5A | 0x60..=0x6F | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2
    )
}

/// E214: phím không đổi chữ, không dời caret — âm lượng/media/trình duyệt, F13..F24 (phần mềm giữ máy thức hay
/// bơm), `0xE8` (phím che), `0xFF` (Fn laptop). Bảng sống không được tắt vì các phím này.
#[must_use]
pub fn is_inert_key(vk: u32) -> bool {
    matches!(vk, 0x7C..=0x87 | 0xA6..=0xB7 | 0xE8 | 0xFF)
}

/// Phím theo loại bảng: bảng SỐNG không chiếm phím gõ (R2-129) — chỉ `Esc`, `Alt+1..3`,
/// `Ctrl+Shift+G` tác động; phím gõ ⇒ `Keep`; phím khác ⇒ `Dismiss`.
#[must_use]
pub fn overlay_action_for(vk: u32, mods: u32, kind: PopupKind) -> OverlayAction {
    match kind {
        PopupKind::OnDemand => overlay_action(vk, mods),
        PopupKind::Selection if vk == vk::TAB => OverlayAction::Dismiss,
        PopupKind::Selection => overlay_action(vk, mods),
        PopupKind::Live => match overlay_action(vk, mods) {
            a @ (OverlayAction::Recall | OverlayAction::Close | OverlayAction::Suggestion(_)) => a,
            _ if is_typing_key(vk, mods) || is_inert_key(vk) => OverlayAction::Keep,
            _ => OverlayAction::Dismiss,
        },
    }
}

/// Như [`overlay_action_for`] cho adapter không có VK OEM tin được (IBus/Fcitx5 keysym → `(vk, ch)`):
/// phím gõ = có ký tự in được `ch` hoặc Backspace (thay bảng VK OEM của Windows).
#[must_use]
pub fn live_action_vk_ch(vk: u32, ch: u32, mods: u32) -> OverlayAction {
    match overlay_action(vk, mods) {
        a @ (OverlayAction::Recall | OverlayAction::Close | OverlayAction::Suggestion(_)) => a,
        _ if mods & (MOD_CTRL | MOD_ALT | MOD_SUPER) == 0
            && (vk == vk::BACK || matches!(KeyKind::classify(vk, ch), KeyKind::Char(_))) =>
        {
            OverlayAction::Keep
        }
        _ => OverlayAction::Dismiss,
    }
}

// ---------------------------------------------------------------------------
// R-3 / AS-050 — hoàn tác 1 bước sau khi tự sửa cả câu (Mode 2)
// ---------------------------------------------------------------------------

/// Cửa sổ hoàn tác tự sửa câu (P4-0 §4.3): 5 s kể từ lúc áp bản sửa.
pub const UNDO_WINDOW_MS: u64 = 5_000;

/// Phím `Z` (VK canonical — macOS `kVK_ANSI_Z` cũng map về đây qua bảng sinh mã).
pub const VK_Z: u32 = 0x5A;

/// Phím tới ảnh hưởng thế nào tới trạng thái hoàn tác (R-3 · Q-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UndoKey {
    /// Phím hoàn tác của OS (`Ctrl+Z`; macOS `Cmd+Z`) — thử hoàn tác (adapter xác minh vùng xoá).
    Undo,
    /// Phím khác sinh ra/đổi chữ — trạng thái hoàn tác hết hiệu lực (gõ tiếp không được để `Ctrl+Z`
    /// sau đó xoá nhầm chữ vừa gõ).
    Clear,
    /// Phím modifier đứng riêng (Ctrl/Shift/Alt/Win/Caps) — giữ nguyên (nhấn Ctrl để bấm Z không
    /// được làm chết undo — Q-3).
    Keep,
}

/// Luật R-3 dùng chung 3 OS. `mac`: phím hoàn tác là `Cmd+Z` (bit `MOD_META`) thay vì `Ctrl+Z`.
/// Caps Lock KHÔNG ảnh hưởng (E105: TSF cũ so `mods == Ctrl` tuyệt đối nên bật Caps Lock thì
/// `Ctrl+Z` không hoàn tác được, trong khi IBus/Fcitx5/macOS bỏ qua Caps).
#[must_use]
pub fn undo_key(vk_: u32, mods: u32, mac: bool) -> UndoKey {
    if crate::toggle::is_modifier_vk(vk_) {
        return UndoKey::Keep;
    }
    let m = mods & !MOD_CAPS;
    let chord = if mac {
        textvn_core::keymap::MOD_META
    } else {
        MOD_CTRL
    };
    if vk_ == VK_Z && m == chord {
        UndoKey::Undo
    } else {
        UndoKey::Clear
    }
}

/// Trạng thái hoàn tác còn hiệu lực (áp lúc `applied_ms`, giờ `now_ms`)?
#[must_use]
pub fn undo_valid(applied_ms: u64, now_ms: u64) -> bool {
    now_ms.saturating_sub(applied_ms) <= UNDO_WINDOW_MS
}

// ---------------------------------------------------------------------------
// ASSIST-IDLE-2 (chủ repo 2026-12-03): "người gõ nhanh có thể ở mức nửa giây" — thời gian dừng gõ trước khi hiện
// gợi ý theo NHỊP GÕ của chính người dùng. Một nguồn cho 3 OS (session phát `TimerStart`). Chỉ đo khoảng thời gian
// giữa các phím (không nội dung — G8), chỉ trong bộ nhớ.
// ---------------------------------------------------------------------------

/// Thời gian dừng gõ ngắn nhất (người gõ nhanh): nửa giây.
pub const IDLE_MS_FAST: u32 = 500;
/// Số khoảng cách phím gần nhất dùng để đo nhịp.
pub const RHYTHM_GAPS: usize = 16;
/// Cần ít nhất chừng này khoảng cách mới tin nhịp (trước đó dùng mức cấu hình — 1 s).
pub const RHYTHM_MIN_SAMPLES: usize = 8;
/// Khoảng nghỉ dài hơn mức này là lúc suy nghĩ, không phải nhịp gõ — bỏ qua.
pub const RHYTHM_PAUSE_IGNORE_MS: u64 = 1_500;
/// Dừng gõ = `RHYTHM_FACTOR` × khoảng cách phím điển hình (≈ 4 phím "bỏ lỡ").
pub const RHYTHM_FACTOR: u32 = 4;

/// Nhịp gõ: vòng tròn `RHYTHM_GAPS` khoảng cách gần nhất (ms), không cấp phát.
#[derive(Debug, Clone, Default)]
pub struct TypingRhythm {
    gaps: [u32; RHYTHM_GAPS],
    len: usize,
    next: usize,
    last_ms: Option<u64>,
}

impl TypingRhythm {
    /// Ghi nhận một phím gõ chữ/xoá lúc `now_ms`. Khoảng nghỉ dài (suy nghĩ) và đồng hồ lùi / trùng mốc bị bỏ qua.
    pub fn note(&mut self, now_ms: u64) {
        if let Some(last) = self.last_ms {
            if now_ms > last {
                let gap = now_ms - last;
                if gap <= RHYTHM_PAUSE_IGNORE_MS {
                    self.gaps[self.next] = gap as u32;
                    self.next = (self.next + 1) % RHYTHM_GAPS;
                    self.len = (self.len + 1).min(RHYTHM_GAPS);
                }
            }
        }
        self.last_ms = Some(now_ms);
    }

    /// Khoảng cách phím điển hình (trung vị) — `None` khi chưa đủ mẫu.
    #[must_use]
    pub fn median_gap(&self) -> Option<u32> {
        if self.len < RHYTHM_MIN_SAMPLES {
            return None;
        }
        let mut buf = self.gaps;
        let s = &mut buf[..self.len];
        s.sort_unstable();
        Some(s[self.len / 2])
    }
}

/// Thời gian dừng gõ trước khi hiện gợi ý: `RHYTHM_FACTOR` × nhịp điển hình, kẹp trong [`IDLE_MS_FAST`, `configured`].
/// Chưa đủ mẫu ⇒ `configured` (mặc định 1 s). `configured` ≤ `IDLE_MS_FAST` ⇒ giữ nguyên `configured`.
#[must_use]
pub fn adaptive_idle_ms(configured: u32, median_gap: Option<u32>) -> u32 {
    match median_gap {
        Some(g) if configured > IDLE_MS_FAST => g
            .saturating_mul(RHYTHM_FACTOR)
            .clamp(IDLE_MS_FAST, configured),
        _ => configured,
    }
}

// ---------------------------------------------------------------------------
// SF-10 mục 2b-1: kiểm câu + luật lọc MỘT nguồn (trước đây TSF `check_text*`, Linux
// `lc_assist_filter_auto_capitalize` + đếm từ tay, macOS `filterAutoCapitalizeConflicts` + đếm từ).
// ---------------------------------------------------------------------------

/// Đuôi câu tối đa được kiểm (D31 — engine giữ 256 ký tự Unicode).
pub const SENTENCE_MAX_CHARS: usize = 256;
/// D11 (vòng 32 audit F-G): câu dưới 3 từ không popup/không tự sửa (thiếu ngữ cảnh).
pub const MIN_SENTENCE_WORDS: usize = 3;

/// Loại lần kiểm câu — quyết định bộ lọc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKind {
    /// Phím trigger / dừng gõ: câu ≥ [`MIN_SENTENCE_WORDS`] từ.
    Trigger,
    /// Ctrl+Space (người dùng CHỦ ĐỘNG hỏi — R2-121/R2-131): ≥ 1 từ; câu đang dở ở dấu phẩy thì bỏ lỗi
    /// "dấu phẩy cuối câu" (chỉ đúng với câu đã xong — R2-154).
    OnDemand,
    /// Dừng gõ (timer idle R2-154/155 — E112): ≥ [`MIN_SENTENCE_WORDS`] từ (D11: câu ngắn không popup — nếu
    /// không bảng gợi ý che chữ mờ và chiếm Tab ngay sau một từ) VÀ bỏ "dấu phẩy cuối câu" khi câu dở ở dấu
    /// phẩy (R2-154).
    Idle,
    /// Vùng bôi đen (đoạn giữa câu — vòng 32 audit A7): ≥ 1 từ; bỏ L6 "chữ thường đầu câu" tại vị trí 0
    /// (token 0 không phải đầu câu thật).
    Fragment,
}

impl CheckKind {
    /// Số từ tối thiểu của loại kiểm này.
    #[must_use]
    pub fn min_words(self) -> usize {
        match self {
            CheckKind::Trigger | CheckKind::Idle => MIN_SENTENCE_WORDS,
            CheckKind::OnDemand | CheckKind::Fragment => 1,
        }
    }
}

/// Số từ (tách theo khoảng trắng Unicode).
#[must_use]
pub fn word_count(sentence: &str) -> usize {
    sentence.split_whitespace().count()
}

/// Câu đủ ngữ cảnh để kiểm (theo [`CheckKind::min_words`]).
#[must_use]
pub fn enough_words(sentence: &str, kind: CheckKind) -> bool {
    word_count(sentence) >= kind.min_words()
}

/// Giữ lỗi này không. `sentence` = câu đã kiểm (`None` = không có — chỉ áp luật không cần câu, như
/// D16); `start` = vị trí bắt đầu lỗi (ký tự Unicode).
/// - **D16** (Fassist-20): `auto_capitalize` bật ⇒ bỏ L6 (IME/app đã tự viết hoa — trùng chức năng).
/// - [`CheckKind::OnDemand`]: câu kết thúc bằng `,` ⇒ bỏ "dấu phẩy cuối câu".
/// - [`CheckKind::Fragment`]: bỏ L6 tại vị trí 0.
#[must_use]
pub fn keep_issue(
    sentence: Option<&str>,
    kind: textvn_assist::IssueKind,
    start: usize,
    check: CheckKind,
    auto_capitalize: bool,
) -> bool {
    use textvn_assist::IssueKind as K;
    if kind == K::LowercaseSentenceStart
        && (auto_capitalize || (check == CheckKind::Fragment && start == 0))
    {
        return false;
    }
    if matches!(check, CheckKind::OnDemand | CheckKind::Idle)
        && kind == K::CommaAtEnd
        && sentence.is_some_and(|s| s.trim_end().ends_with(','))
    {
        return false;
    }
    true
}

/// Kiểm câu + lọc (MỘT đường cho 3 OS): câu thiếu từ ⇒ rỗng; còn lại `check_sentence_with_style`
/// (`dict` = bộ kiểm chính tả của OS hoặc từ điển dựng sẵn, `personal` = cặp sai→đúng cá nhân P7) rồi
/// [`keep_issue`].
#[must_use]
pub fn check_sentence(
    sentence: &str,
    dict: &dyn textvn_assist::dict::Dictionary,
    personal: &[(String, String)],
    check: CheckKind,
    auto_capitalize: bool,
) -> Vec<textvn_assist::Issue> {
    if !enough_words(sentence, check) {
        return Vec::new();
    }
    let mut issues = textvn_assist::check_sentence_with_style(sentence, dict, personal);
    issues.retain(|i| keep_issue(Some(sentence), i.kind, i.span.start, check, auto_capitalize));
    issues
}

/// SF-10 mục 2b-2: timer "dừng gõ" của bảng gợi ý (R2-154/155) — adapter cấp timer thật.
pub const TIMER_IDLE: crate::TimerId = crate::TimerId(1);

/// Mục bảng gợi ý từ một lỗi: `text` = thông điệp, `replace` = gợi ý sửa đầu tiên (rỗng = chỉ báo).
#[must_use]
pub fn item_from_issue(issue: &textvn_assist::Issue) -> crate::AssistItem {
    crate::AssistItem {
        text: issue.message.clone(),
        replace: issue.suggestions.first().cloned().unwrap_or_default(),
        start: u32::try_from(issue.span.start).unwrap_or(u32::MAX),
        end: u32::try_from(issue.span.end).unwrap_or(u32::MAX),
        kind: issue.kind,
        auto_fixable: issue.auto_fixable,
        confidence: issue.confidence,
    }
}

/// SF-21: lệnh hiện bảng — MỘT chỗ dựng mục từ đúng tập lỗi đã lọc (idle / on-demand) ⇒ chỉ số `Select` khớp.
#[must_use]
pub fn show_command(sentence: &str, issues: &[textvn_assist::Issue]) -> crate::SessionCommand {
    crate::SessionCommand::AssistShow {
        items: issues.iter().map(item_from_issue).collect(),
        sentence: sentence.to_owned(),
    }
}

// ---------------------------------------------------------------------------
// SF-10 mục 2b-3: kế hoạch sửa câu MỘT nguồn (R-7 / G15 — chuyển nguyên văn từ
// `textvn_ffi::plan_issues_from_raw_ex`; FFI và TSF nay đi qua đây).
// ---------------------------------------------------------------------------

/// Một lỗi "thô" đầu vào cho kế hoạch sửa câu (biên chung của kết quả FFI, `IssueView` TSF và
/// `Issue` của session).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanIssue {
    /// Loại lỗi — quyết định `Fix::Delete` hay `Fix::Replace`.
    pub kind: textvn_assist::IssueKind,
    /// Span trong câu (char Unicode, inclusive-exclusive).
    pub start: usize,
    pub end: usize,
    /// Chỉ lỗi auto-fixable mới vào kế hoạch tự sửa.
    pub auto_fixable: bool,
    pub confidence: u8,
    /// Gợi ý đầu tiên (rỗng = không có).
    pub suggest: String,
}

impl PlanIssue {
    /// Từ một lỗi của crate `assist` (gợi ý đầu tiên).
    #[must_use]
    pub fn from_issue(issue: &textvn_assist::Issue) -> Self {
        Self {
            kind: issue.kind,
            start: issue.span.start,
            end: issue.span.end,
            auto_fixable: issue.auto_fixable,
            confidence: issue.confidence,
            suggest: issue.suggestions.first().cloned().unwrap_or_default(),
        }
    }
}

/// Ngưỡng `confidence` tối thiểu để hành động chủ động ("Sửa tất cả") tự áp một lỗi chính tả
/// (P4-13): provider OS = 60 (qua), tra cứu thanh duy nhất = 80 (qua), mơ hồ = 55 (bỏ qua).
pub const EXPLICIT_MIN_CONFIDENCE: u8 = 60;

/// Chữ thay span khi **người dùng chủ động** sửa một lỗi chỉ-gợi-ý (R2-131): chính tả (gợi ý đầu =
/// từ thay thế) và dấu phẩy cuối câu (thay bằng dấu chấm). Phủ định kép / câu lặp cần viết lại ⇒
/// `None` (chỉ hiển thị).
#[must_use]
pub fn explicit_fix_text(kind: textvn_assist::IssueKind, suggest: &str) -> Option<String> {
    use textvn_assist::IssueKind as K;
    match kind {
        K::Spelling => (!suggest.is_empty() && !suggest.chars().any(char::is_control))
            .then(|| suggest.to_string()),
        K::CommaAtEnd => Some(".".to_string()),
        _ => None,
    }
}

/// Quy đổi lỗi thô → list `Issue` kèm `Fix` — **nguồn duy nhất** của ngữ nghĩa sửa (theo `kind`,
/// KHÔNG đoán bằng text — Q-2). `explicit` = hành động người dùng chủ động (R2-131): lỗi chỉ-gợi-ý
/// có [`explicit_fix_text`] cũng vào kế hoạch.
#[must_use]
pub fn plan_issues(
    sentence: &str,
    raws: &[PlanIssue],
    explicit: bool,
) -> Vec<textvn_assist::Issue> {
    use textvn_assist::IssueKind as K;
    let chars: Vec<char> = sentence.chars().collect();
    let mut issues = Vec::new();

    for raw in raws {
        if !raw.auto_fixable {
            if !explicit {
                continue;
            }
            let (start, end) = (raw.start, raw.end);
            if start >= end || end > chars.len() {
                continue;
            }
            let Some(text) = explicit_fix_text(raw.kind, &raw.suggest) else {
                continue;
            };
            // P4-13: gợi ý mơ hồ (confidence < 60, nhiều thanh khả dĩ) KHÔNG tự áp hàng loạt —
            // người dùng chọn thủ công trong panel. Không áp cho dấu phẩy cuối câu.
            if raw.kind == K::Spelling && raw.confidence < EXPLICIT_MIN_CONFIDENCE {
                continue;
            }
            if chars[start..end].iter().copied().eq(text.chars()) {
                continue;
            }
            let kind = if raw.kind == K::CommaAtEnd {
                K::CommaAtEnd
            } else {
                K::Spelling
            };
            issues.push(textvn_assist::Issue {
                kind,
                span: textvn_assist::Span { start, end },
                message: String::new(),
                suggestions: vec![text.clone()],
                auto_fixable: true,
                confidence: raw.confidence,
                fix: Some(textvn_assist::Fix::Replace { start, end, text }),
            });
            continue;
        }
        let start = raw.start;
        let end = raw.end;
        if start >= end || end > chars.len() {
            continue;
        }
        let suggest_str = &raw.suggest;
        if suggest_str.chars().any(char::is_control) {
            continue;
        }

        let issue_kind = raw.kind;

        let fix = if raw.kind == K::DuplicateWord && start > 0 && chars[start - 1] == ' ' {
            Some(textvn_assist::Fix::Delete {
                start: start - 1,
                end,
            })
        } else if raw.kind == K::DuplicateWord || raw.kind == K::SpaceBeforePunct {
            Some(textvn_assist::Fix::Delete { start, end })
        } else if raw.kind == K::DoubleSpace {
            if start > 0 && chars[start - 1] == ' ' {
                Some(textvn_assist::Fix::Delete { start, end })
            } else {
                Some(textvn_assist::Fix::Replace {
                    start,
                    end,
                    text: " ".to_string(),
                })
            }
        } else if raw.kind == K::SpaceAfterPunct {
            Some(textvn_assist::Fix::Insert {
                at: end,
                text: " ".to_string(),
            })
        } else {
            let span_text: String = chars[start..end].iter().collect();
            if span_text == *suggest_str {
                None
            } else {
                Some(textvn_assist::Fix::Replace {
                    start,
                    end,
                    text: suggest_str.to_string(),
                })
            }
        };

        let Some(fix) = fix else {
            continue;
        };

        issues.push(textvn_assist::Issue {
            kind: issue_kind,
            span: textvn_assist::Span { start, end },
            message: String::new(),
            suggestions: vec![suggest_str.to_string()],
            auto_fixable: true,
            confidence: raw.confidence,
            fix: Some(fix),
        });
    }

    issues
}

/// SF-10 mục 2b-3: timer áp bản tự sửa Mode 2 (0 ms) — adapter gửi `Surrounding` (chữ trước caret)
/// rồi `Timer` khi document đã có ký tự kết thúc câu.
pub const TIMER_AUTOFIX: crate::TimerId = crate::TimerId(2);

/// Bản tự sửa cả câu đang chờ áp (Mode 2 — A3 / AS-050).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingFix {
    /// Đuôi câu gốc sẽ bị xoá (điều kiện D12: chữ trước caret phải kết thúc bằng đúng chuỗi này).
    pub original_tail: String,
    /// Chữ gõ lại.
    pub replacement: String,
    /// Số glyph xoá lùi trong document (theo bảng mã xuất của engine).
    pub delete_glyphs: u32,
    /// Số lỗi được sửa.
    pub fixed_count: usize,
    /// SF-19: lỗi báo lên khay (`AssistReport.issues`, ≤ 3) — kết quả kiểm câu đã lập kế hoạch này.
    pub report: Vec<textvn_ipc::AssistIssue>,
}

/// SF-19: số lỗi tối đa trong một `AssistReport` (P4-0 §6 — bảng ≤ 3 mục; khay chỉ hiển thị).
pub const REPORT_MAX_ISSUES: usize = 3;

/// SF-19 (P4-0 §4.3): lỗi engine → wire format `AssistReport` — MỘT nguồn (trước đây macOS `reportIssues`).
/// Chỉ mã lỗi, span, thông điệp và gợi ý đầu do engine sinh; KHÔNG câu người dùng (D8/S2).
#[must_use]
pub fn report_issues(issues: &[textvn_assist::Issue]) -> Vec<textvn_ipc::AssistIssue> {
    issues
        .iter()
        .take(REPORT_MAX_ISSUES)
        .map(|i| textvn_ipc::AssistIssue {
            kind: i.kind.as_str().to_owned(),
            span_start: u32::try_from(i.span.start).unwrap_or(u32::MAX),
            span_end: u32::try_from(i.span.end).unwrap_or(u32::MAX),
            message: i.message.clone(),
            suggestions: i.suggestions.first().cloned().into_iter().collect(),
            auto_fixable: i.auto_fixable,
            confidence: i.confidence,
        })
        .collect()
}

/// Bản tự sửa vừa áp — trạng thái hoàn tác 1 bước (R-3/R-4, cửa sổ [`UNDO_WINDOW_MS`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedFix {
    pub original_tail: String,
    pub replacement: String,
    pub replacement_glyphs: u32,
    pub applied_ms: u64,
}

/// Kế hoạch tự sửa cả câu (Mode 2, chỉ lỗi objective): kiểm câu (luật 2b-1) → `plan_issues`
/// (MỘT nguồn ngữ nghĩa sửa) → `textvn_assist::plan_sentence_fix`. `glyph_len` = độ dài glyph trong
/// document của một chuỗi (0 ⇒ không sửa — R-11).
#[must_use]
pub fn plan_auto_fix(
    sentence: &str,
    dict: &dyn textvn_assist::dict::Dictionary,
    personal: &[(String, String)],
    auto_capitalize: bool,
    glyph_len: impl Fn(&str) -> usize,
) -> Option<PendingFix> {
    plan_fix(
        sentence,
        dict,
        personal,
        auto_capitalize,
        glyph_len,
        CheckKind::Trigger,
        false,
    )
}

/// Ctrl+Space khi từ cuối còn đang soạn (SF-11 mục 2): hẹn sửa câu sau khi chốt từ (R2-135 — đủ để
/// Chromium/Monaco nhận chữ vừa chốt và vẽ lại textarea; khớp `DEFERRED_FIX_MS` của Windows).
pub const CTRL_SPACE_FIX_DEFER_MS: u32 = 120;
/// E251: chữ mờ chỉ hiện khi tay đã ngừng gõ chừng này. Mỗi phím ẩn chữ mờ, hiện lại ngay thì chỉ là chớp: đo trên máy thật
/// 44/50 lần hiện dưới 200 ms, chưa kịp đọc.
pub const GHOST_REVEAL_DELAY_MS: u32 = 200;

/// Kế hoạch "sửa hết" do người dùng chủ động (Ctrl+Space — R2-131): kiểm loại `OnDemand` (≥ 1 từ) và
/// gồm cả lỗi chỉ-gợi-ý có cách sửa máy móc (`explicit`).
#[must_use]
pub fn plan_user_fix(
    sentence: &str,
    dict: &dyn textvn_assist::dict::Dictionary,
    personal: &[(String, String)],
    auto_capitalize: bool,
    glyph_len: impl Fn(&str) -> usize,
) -> Option<PendingFix> {
    plan_fix(
        sentence,
        dict,
        personal,
        auto_capitalize,
        glyph_len,
        CheckKind::OnDemand,
        true,
    )
}

fn plan_fix(
    sentence: &str,
    dict: &dyn textvn_assist::dict::Dictionary,
    personal: &[(String, String)],
    auto_capitalize: bool,
    glyph_len: impl Fn(&str) -> usize,
    kind: CheckKind,
    explicit: bool,
) -> Option<PendingFix> {
    let issues = check_sentence(sentence, dict, personal, kind, auto_capitalize);
    let raws: Vec<PlanIssue> = issues.iter().map(PlanIssue::from_issue).collect();
    let mut fix = finish_plan(sentence, &plan_issues(sentence, &raws, explicit), glyph_len)?;
    fix.report = report_issues(&issues);
    Some(fix)
}

/// SF-18: người dùng CHỌN một mục trong bảng gợi ý (`AssistAction::Select`) — kế hoạch sửa CHỈ lỗi đó, ngữ
/// nghĩa chủ động (`explicit`, R2-131: gồm cả lỗi chính tả có gợi ý; mơ hồ < 60 không áp — P4-13). Một nguồn
/// với Mode 2 / Ctrl+Space ([`plan_issues`] → `plan_sentence_fix`). `None` = mục chỉ báo (cần viết lại).
#[must_use]
pub fn plan_pick_fix(
    sentence: &str,
    issue: &textvn_assist::Issue,
    glyph_len: impl Fn(&str) -> usize,
) -> Option<PendingFix> {
    let raws = [PlanIssue::from_issue(issue)];
    finish_plan(sentence, &plan_issues(sentence, &raws, true), glyph_len)
}

/// SF-18 (G19): cặp sửa người dùng vừa chọn để HỌC — mức TỪ (chữ trong span → gợi ý), chỉ lỗi chính tả / dấu
/// thanh. Đuôi câu nguyên văn (mã cũ macOS/IBus truyền) có dấu cách đầu/cuối nên `style_note_correction` luôn từ
/// chối; còn lỗi cấu trúc (lặp từ, dấu cách, dấu câu) không phải "từ gõ sai" — học sẽ khiến lần sau báo nhầm câu đúng.
#[must_use]
pub fn pick_correction(sentence: &str, issue: &textvn_assist::Issue) -> Option<(String, String)> {
    use textvn_assist::IssueKind as K;
    if !matches!(issue.kind, K::Spelling | K::DiacriticTypo) {
        return None;
    }
    let from: String = sentence
        .chars()
        .skip(issue.span.start)
        .take(issue.span.end.saturating_sub(issue.span.start))
        .collect();
    let to = issue.suggestions.first()?.clone();
    (!from.is_empty() && from != to).then_some((from, to))
}

/// Kế hoạch lỗi đã có `Fix` → bản sửa cả đuôi câu + số glyph xoá lùi (0 ⇒ không sửa — R-11).
fn finish_plan(
    sentence: &str,
    planned: &[textvn_assist::Issue],
    glyph_len: impl Fn(&str) -> usize,
) -> Option<PendingFix> {
    let p = textvn_assist::plan_sentence_fix(sentence, planned)?;
    let glyphs = u32::try_from(glyph_len(&p.original_tail)).ok()?;
    if glyphs == 0 {
        return None;
    }
    Some(PendingFix {
        original_tail: p.original_tail,
        replacement: p.replacement,
        delete_glyphs: glyphs,
        fixed_count: p.fixed_count,
        report: Vec::new(),
    })
}
