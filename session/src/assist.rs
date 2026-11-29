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
            _ if is_typing_key(vk, mods) => OverlayAction::Keep,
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
    /// Vùng bôi đen (đoạn giữa câu — vòng 32 audit A7): ≥ 1 từ; bỏ L6 "chữ thường đầu câu" tại vị trí 0
    /// (token 0 không phải đầu câu thật).
    Fragment,
}

impl CheckKind {
    /// Số từ tối thiểu của loại kiểm này.
    #[must_use]
    pub fn min_words(self) -> usize {
        match self {
            CheckKind::Trigger => MIN_SENTENCE_WORDS,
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
    if check == CheckKind::OnDemand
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
    }
}
