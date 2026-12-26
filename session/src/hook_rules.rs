// SPDX-License-Identifier: GPL-3.0-or-later
//! Nghiệp vụ BẮT BUỘC của chế độ hook (HK-01..HK-07) — logic thuần, không Win32.
//!
//! Mỗi lỗi kinh điển của bộ gõ dùng hook bàn phím (UniKey/EVKey/OpenKey…) được viết
//! thành một quy tắc ở đây (G22: nghiệp vụ một nguồn ở `textvn-session`, kể cả hằng thời
//! gian); `adapters/windows-hook/src/main.rs` chỉ đọc trạng thái Win32 rồi hỏi các hàm này.
//! Phân tích 5 Why + 1 How, DFMEA, DRBFM: `docs/release/HOOK-0.2.118-DFMEA-DRBFM.md`.
//!
//! | Mã (lỗi) | Nghiệp vụ |
//! |---|---|
//! | HK-01 (E186) | Click chuột (mọi nút) = con trỏ có thể đã nhảy → bỏ từ đang gõ |
//! | HK-02 (E187) | Trước Backspace thay chữ: chèn ký tự đệm để xoá vùng chọn gợi ý (thanh địa chỉ, Excel, Run…) |
//! | HK-03 (E188) | Windows gỡ hook âm thầm (quá LowLevelHooksTimeout) → tự cài lại |
//! | HK-04 (E189) | Không bơm phím vào cửa sổ có integrity cao hơn (app chạy quyền quản trị) → để phím đi nguyên |
//! | HK-05 (E190) | Đổi desktop (khoá máy, UAC) = bỏ từ đang gõ |
//! | HK-06 (E191) | Dead key của layout (US-International, tiếng Pháp…) → phím kế tiếp đi nguyên cho OS |
//! | HK-07 (E192) | Chữ không biến đổi giữ VK thật (game, phím tắt một chữ); chỉ bơm Unicode khi layout tiếng Việt của Windows đang bật |
//! | HK-11 (E209) | Trợ lý chạy cả ở chế độ hook: dừng gõ thì kiểm câu và hiện bảng gợi ý (`hook_assist.rs`) |

/// HK-02: ký tự đệm (NARROW NO-BREAK SPACE, U+202F) gõ TRƯỚC loạt Backspace. Nếu ô có vùng
/// chọn gợi ý (Chrome/Edge tự hoàn tất địa chỉ, Excel AutoComplete, ô Run/Explorer), ký tự
/// gõ vào THAY vùng chọn, nên Backspace sau đó luôn xoá đúng ký tự. Không có vùng chọn thì
/// ký tự đệm bị xoá ngay bởi Backspace thêm vào. Cùng cách OpenKey "Sửa lỗi gợi ý trình duyệt".
pub const SELECTION_GUARD_CHAR: u16 = 0x202F;

/// Số Backspace tối đa một lần thay chữ (engine giữ ≤ `IME_MAX_TEXT` = 64 ký tự).
pub const MAX_DELETE: usize = 64;
/// Số lần dịch con trỏ trái tối đa (template Math).
pub const MAX_CURSOR_LEFT: usize = 64;

use textvn_core::keymap::vk;

const VK_BACK: u16 = vk::BACK as u16;
const VK_RETURN: u16 = vk::RETURN as u16;
const VK_LEFT: u16 = vk::LEFT as u16;

/// Một bước bơm phím, độc lập Win32 (`main.rs` đổi sang `INPUT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjectStep {
    /// Phím ảo thật (down + up). `extended` = KEYEVENTF_EXTENDEDKEY.
    Key { vk: u16, extended: bool },
    /// Một đơn vị UTF-16 qua KEYEVENTF_UNICODE (down + up).
    Unicode(u16),
}

/// Lập kế hoạch bơm cho một kết quả engine.
///
/// - `replaces`: action là REPLACE/RESTORE (được phép xoá).
/// - HK-02: có xoá (`delete_count > 0`) → `Unicode(GUARD)` rồi `delete_count + 1` Backspace.
/// - `\n` cuối chuỗi chèn → phím Enter thật (E62).
/// - Ký tự ngoài Unicode hợp lệ bị bỏ; ký tự ngoài BMP thành cặp surrogate.
pub fn plan_injection(
    replaces: bool,
    delete_count: usize,
    insert: &[u32],
    cursor_left: usize,
) -> Vec<InjectStep> {
    let mut steps = Vec::new();
    let delete_count = if replaces {
        delete_count.min(MAX_DELETE)
    } else {
        0
    };
    if delete_count > 0 {
        steps.push(InjectStep::Unicode(SELECTION_GUARD_CHAR));
        for _ in 0..=delete_count {
            steps.push(InjectStep::Key {
                vk: VK_BACK,
                extended: false,
            });
        }
    }
    let trailing_enter = insert.last() == Some(&('\n' as u32));
    let body = if trailing_enter {
        &insert[..insert.len() - 1]
    } else {
        insert
    };
    for ch in body.iter().filter_map(|&c| char::from_u32(c)) {
        let mut buf = [0u16; 2];
        for unit in ch.encode_utf16(&mut buf) {
            steps.push(InjectStep::Unicode(*unit));
        }
    }
    if trailing_enter {
        steps.push(InjectStep::Key {
            vk: VK_RETURN,
            extended: false,
        });
    }
    for _ in 0..cursor_left.min(MAX_CURSOR_LEFT) {
        steps.push(InjectStep::Key {
            vk: VK_LEFT,
            extended: true,
        });
    }
    steps
}

/// HK-07: primary language của HKL tiếng Việt (`LANG_VIETNAMESE`).
pub const LANG_VIETNAMESE: u16 = 0x2A;

/// HK-07: chữ engine KHÔNG biến đổi có phải bơm lại bằng Unicode không.
///
/// Chỉ khi layout/IME tiếng Việt của Windows đang bật ở cửa sổ đích (P8: Windows VIE IME
/// bắt VK gốc dựng ô composition). Mọi layout khác: giữ VK thật — game nhận WASD, phím tắt
/// một chữ (Photoshop, Gmail, Explorer gõ-để-chọn) còn chạy, dead key còn ghép được.
pub fn letter_needs_unicode_pass(hkl_langid: u16) -> bool {
    hkl_langid & 0x3FF == LANG_VIETNAMESE
}

/// HK-06: trạng thái dead key sau một phím vật lý key-down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadKeyStep {
    /// Không dính dead key: xử lý bình thường.
    Normal,
    /// Phím này là dead key hoặc là phím ghép sau dead key: đi nguyên cho OS, engine bỏ từ.
    PassRaw,
}

/// HK-06: `to_unicode_count` là kết quả `ToUnicodeEx` (không đổi trạng thái): `< 0` = dead key.
/// Modifier (Shift/Ctrl/Alt/Win/Caps) không phá trạng thái chờ — `Shift` + `'` vẫn là dead key
/// và phím ghép kế tiếp vẫn phải tới OS. Trả `(bước, armed mới)`.
pub fn dead_key_step(armed: bool, to_unicode_count: i32, is_modifier: bool) -> (DeadKeyStep, bool) {
    if is_modifier {
        return (
            if armed {
                DeadKeyStep::PassRaw
            } else {
                DeadKeyStep::Normal
            },
            armed,
        );
    }
    if to_unicode_count < 0 {
        // Dead key mới (kể cả dead key thứ hai liên tiếp: OS tự ghép/nhả, ta vẫn chờ phím kế).
        return (DeadKeyStep::PassRaw, true);
    }
    if armed {
        return (DeadKeyStep::PassRaw, false);
    }
    (DeadKeyStep::Normal, false)
}

/// HK-04: mức integrity Windows (RID của nhãn bắt buộc).
pub const IL_UNTRUSTED: u32 = 0x0000;
pub const IL_LOW: u32 = 0x1000;
pub const IL_MEDIUM: u32 = 0x2000;
pub const IL_MEDIUM_PLUS: u32 = 0x2100;
pub const IL_HIGH: u32 = 0x3000;
pub const IL_SYSTEM: u32 = 0x4000;

/// HK-04: hook được phép nuốt phím và bơm thay không.
///
/// UIPI chặn `SendInput` vào cửa sổ integrity cao hơn mà KHÔNG báo lỗi phân biệt; nuốt phím
/// rồi bơm hụt là mất chữ. Không đọc được integrity của đích (`None` — thường chính là app
/// quyền quản trị từ chối mở token) cũng coi là không an toàn: phím đi nguyên (gõ không dấu,
/// không mất chữ). Hook không đọc được integrity của chính mình thì không bao giờ bơm.
pub fn injection_allowed(own_il: Option<u32>, target_il: Option<u32>) -> bool {
    matches!((own_il, target_il), (Some(own), Some(target)) if target <= own)
}

/// HK-03: nhịp watchdog kiểm hook còn sống (ms) — timer trên thread hook.
pub const HOOK_WATCHDOG_TICK_MS: u32 = 500;
/// HK-03: khoảng chờ để callback hook kịp chạy cho input mới nhất (ms).
pub const HOOK_STALE_MS: u32 = 1000;
/// HK-03: dung sai giữa giờ `GetLastInputInfo` và giờ sự kiện hook nhận (ms). Input mới hơn
/// sự kiện cuối hook thấy không quá mức này coi là đã thấy — chặn báo nhầm làm cài lại (và bỏ
/// từ) khi hai đồng hồ lệch vài tick.
pub const HOOK_INPUT_SLACK_MS: u32 = 50;
/// HK-03: tối thiểu giữa hai lần cài lại (ms) — chặn vòng cài lại liên tục.
pub const HOOK_REINSTALL_MIN_GAP_MS: u32 = 2000;

/// So sánh tick 32-bit kiểu `GetTickCount` (quay vòng sau 49,7 ngày): `a` sau `b` bao nhiêu ms
/// (âm nếu `a` trước `b`).
pub fn tick_diff(a: u32, b: u32) -> i64 {
    i64::from(a.wrapping_sub(b) as i32)
}

/// HK-03: hook có bị Windows gỡ không (input mới hơn mọi sự kiện hook từng thấy, đã đủ lâu để
/// callback lẽ ra phải chạy, và chưa cài lại trong khoảng tối thiểu).
///
/// - `last_input`: `GetLastInputInfo().dwTime` (giờ sự kiện, cùng đồng hồ với `KBDLLHOOKSTRUCT.time`).
/// - `last_seen`: giờ sự kiện mới nhất hook bàn phím HOẶC chuột đã nhận (mọi nguồn).
/// - `now`: `GetTickCount()`; `last_reinstall`: lần cài lại gần nhất (`None` = chưa từng).
///
/// Báo nhầm (input ở desktop bảo mật, cửa sổ quyền cao) chỉ làm cài lại hook — vô hại.
pub fn hook_needs_reinstall(
    last_input: u32,
    last_seen: u32,
    now: u32,
    last_reinstall: Option<u32>,
) -> bool {
    let unseen = tick_diff(last_input, last_seen) > i64::from(HOOK_INPUT_SLACK_MS);
    let settled = tick_diff(now, last_input) >= i64::from(HOOK_STALE_MS);
    let gap_ok =
        last_reinstall.is_none_or(|t| tick_diff(now, t) >= i64::from(HOOK_REINSTALL_MIN_GAP_MS));
    unseen && settled && gap_ok
}

/// E184-b: worker UIA bận quá ngưỡng này (ms, app đích treo) thì probe focus mới chạy ở thread
/// riêng thay vì xếp hàng sau probe treo.
pub const PROBE_WORKER_STUCK_MS: u32 = 300;

/// HK-01: thông điệp chuột cấp thấp nào làm con trỏ văn bản có thể nhảy (mọi nút bấm xuống,
/// cả vùng non-client). Di chuột/cuộn KHÔNG đổi con trỏ nên không bỏ từ.
pub fn mouse_message_resets_word(msg: u32) -> bool {
    matches!(
        msg,
        0x0201 // WM_LBUTTONDOWN
            | 0x0204 // WM_RBUTTONDOWN
            | 0x0207 // WM_MBUTTONDOWN
            | 0x020B // WM_XBUTTONDOWN
            | 0x00A1 // WM_NCLBUTTONDOWN
            | 0x00A4 // WM_NCRBUTTONDOWN
            | 0x00A7 // WM_NCMBUTTONDOWN
            | 0x00AB // WM_NCXBUTTONDOWN
    )
}

/// E220: sự kiện focus (`EVENT_OBJECT_FOCUS`) đến từ danh sách gợi ý nổi của ứng dụng (tự hoàn tất từ của Notepad++…)
/// chứ không phải ô nhập khác: cửa sổ phát là một danh sách, nằm ở cửa sổ gốc khác, và bàn phím vẫn ở ô cũ. Người dùng
/// vẫn gõ tiếp từ đó nên không được bỏ từ, câu đang giữ. Danh sách không bao giờ là ô mật khẩu; lớp lạ ⇒ `false`.
#[must_use]
pub fn focus_event_is_popup_list(
    event_class: &str,
    same_root_as_focus: bool,
    keyboard_focus_unchanged: bool,
) -> bool {
    const LIST_CLASSES: [&str; 3] = ["ListBox", "ComboLBox", "SysListView32"];
    keyboard_focus_unchanged
        && !same_root_as_focus
        && LIST_CLASSES
            .iter()
            .any(|c| c.eq_ignore_ascii_case(event_class))
}

/// Lớp `Edit` chuẩn của Windows và các bản dựng lại trên nó (WinForms `WindowsForms10.EDIT.…`, Delphi `TEdit`/`TMemo`).
/// `SynEdit` chỉ trùng tên. `class` viết thường.
#[must_use]
pub fn is_plain_edit(class: &str) -> bool {
    !class.contains("richedit")
        && !class.contains("synedit")
        && (class == "edit"
            || class.contains(".edit.")
            || (class.starts_with('t') && (class.ends_with("edit") || class.ends_with("memo"))))
}

/// E235: ô `Edit` của Windows tự nói có phải ô mật khẩu không qua kiểu cửa sổ (`ES_PASSWORD`), đọc được ngay mà không
/// phải hỏi ứng dụng. Ứng dụng đổi ký tự che lúc đang chạy (`EM_SETPASSWORDCHAR`): `Edit` và `RICHEDIT50W` đổi cờ theo,
/// `RichEdit20W` thì không (đo trên Windows 11). `None` = không kết luận được, chờ UI Automation: RichEdit không cờ, ô tự
/// vẽ, trình duyệt. `class` viết thường.
///
/// E248: `Scintilla` (Notepad++, SciTE) là ô soạn mã, không có chế độ che chữ nên không bao giờ là ô mật khẩu.
#[must_use]
pub fn native_edit_is_password(class: &str, style: u32) -> Option<bool> {
    const ES_PASSWORD: u32 = 0x0020;
    let plain = is_plain_edit(class);
    if style & ES_PASSWORD != 0 && (plain || class.contains("richedit")) {
        return Some(true);
    }
    (plain || class == "scintilla").then_some(false)
}

/// E235: Windows báo focus nhiều lần cho cùng một ô lúc cửa sổ vừa mở (đo: 3 lần trong 30 ms). Ô `Edit` đang gõ được, bàn
/// phím vẫn ở đúng ô đó và ô không thành ô mật khẩu ⇒ giữ từ đang gõ. Ô khác loại có thể chứa nhiều ô con (trang web)
/// nên luôn dò lại.
#[must_use]
pub fn focus_event_keeps_word(
    keyboard_focus_unchanged: bool,
    known_not_password: bool,
    native_password: Option<bool>,
) -> bool {
    keyboard_focus_unchanged && known_not_password && native_password == Some(false)
}

/// HK-05: WinEvent `EVENT_SYSTEM_DESKTOPSWITCH` (khoá máy, UAC, Ctrl+Alt+Del).
pub const EVENT_SYSTEM_DESKTOPSWITCH: u32 = 0x0020;

#[cfg(test)]
mod tests {
    use super::*;

    fn bs() -> InjectStep {
        InjectStep::Key {
            vk: VK_BACK,
            extended: false,
        }
    }

    // ---- HK-02 ----

    #[test]
    fn hk02_positive_replace_guards_selection_before_backspace() {
        // `d` + `d` → xoá 1, chèn `đ`.
        let plan = plan_injection(true, 1, &[0x111], 0);
        assert_eq!(
            plan,
            vec![
                InjectStep::Unicode(SELECTION_GUARD_CHAR),
                bs(),
                bs(),
                InjectStep::Unicode(0x111)
            ]
        );
        // Ký tự đệm luôn đứng TRƯỚC mọi Backspace, Backspace = delete + 1.
        for d in 1..=10usize {
            let p = plan_injection(true, d, &[0x61], 0);
            assert_eq!(p[0], InjectStep::Unicode(SELECTION_GUARD_CHAR));
            assert_eq!(p.iter().filter(|s| **s == bs()).count(), d + 1);
            assert!(p[1..=d + 1].iter().all(|s| *s == bs()));
        }
    }

    #[test]
    fn hk02_negative_no_delete_no_guard() {
        // Chèn thuần (PassUnicode, chèn đầu từ): không ký tự đệm, không Backspace.
        assert_eq!(
            plan_injection(true, 0, &[0x61], 0),
            vec![InjectStep::Unicode(0x61)]
        );
        // Action PASS không bao giờ xoá dù delete_count rác.
        assert_eq!(
            plan_injection(false, 5, &[0x61], 0),
            vec![InjectStep::Unicode(0x61)]
        );
        assert!(plan_injection(false, 0, &[], 0).is_empty());
    }

    #[test]
    fn hk02_boundary_delete_cap_enter_surrogate_cursor() {
        // Cap 64 (+1 cho ký tự đệm).
        let p = plan_injection(true, 10_000, &[], 0);
        assert_eq!(p.len(), 1 + MAX_DELETE + 1);
        // `\n` cuối = Enter thật; `\n` giữa chuỗi vẫn là Unicode.
        let p = plan_injection(true, 0, &[0x61, 0x0A], 0);
        assert_eq!(
            p,
            vec![
                InjectStep::Unicode(0x61),
                InjectStep::Key {
                    vk: VK_RETURN,
                    extended: false
                }
            ]
        );
        let p = plan_injection(true, 0, &[0x0A, 0x61], 0);
        assert_eq!(
            p,
            vec![InjectStep::Unicode(0x0A), InjectStep::Unicode(0x61)]
        );
        // Chỉ một `\n`: chỉ Enter.
        assert_eq!(
            plan_injection(true, 0, &[0x0A], 0),
            vec![InjectStep::Key {
                vk: VK_RETURN,
                extended: false
            }]
        );
        // Ngoài BMP → surrogate; scalar không hợp lệ bị bỏ.
        let p = plan_injection(true, 0, &[0x1F600, 0xD800, 0x110000], 0);
        assert_eq!(
            p,
            vec![InjectStep::Unicode(0xD83D), InjectStep::Unicode(0xDE00)]
        );
        // cursor_left cap 64, phím mở rộng.
        let p = plan_injection(true, 0, &[], 1000);
        assert_eq!(p.len(), MAX_CURSOR_LEFT);
        assert!(p.iter().all(|s| *s
            == InjectStep::Key {
                vk: VK_LEFT,
                extended: true
            }));
    }

    // ---- HK-07 ----

    #[test]
    fn hk07_unicode_pass_only_for_vietnamese_layout() {
        // Positive: vi-VN (0x042A) và mọi sublang của LANG_VIETNAMESE.
        assert!(letter_needs_unicode_pass(0x042A));
        assert!(letter_needs_unicode_pass(0x082A));
        // Negative: en-US, US-Intl (cùng langid 0x0409), Pháp, Đức, Nhật, Trung.
        for lang in [0x0409u16, 0x040C, 0x0407, 0x0411, 0x0804, 0x0809] {
            assert!(!letter_needs_unicode_pass(lang), "{lang:#x}");
        }
        // Boundary: 0 (không đọc được HKL) → giữ VK thật; 0x2B/0x29 kề 0x2A.
        assert!(!letter_needs_unicode_pass(0));
        assert!(!letter_needs_unicode_pass(0x042B));
        assert!(!letter_needs_unicode_pass(0x0429));
        assert!(!letter_needs_unicode_pass(0xFFFF));
    }

    // ---- HK-06 ----

    #[test]
    fn hk06_dead_key_sequences() {
        // Positive: `'` (dead) → `e` đi nguyên rồi trả bình thường.
        let (s, a) = dead_key_step(false, -1, false);
        assert_eq!((s, a), (DeadKeyStep::PassRaw, true));
        let (s, a) = dead_key_step(a, 1, false);
        assert_eq!((s, a), (DeadKeyStep::PassRaw, false));
        assert_eq!(dead_key_step(a, 1, false), (DeadKeyStep::Normal, false));
        // Shift giữa dead key và chữ không phá trạng thái chờ.
        let (_, a) = dead_key_step(false, -1, false);
        assert_eq!(dead_key_step(a, 0, true), (DeadKeyStep::PassRaw, true));
        // Negative: chữ thường, phím không sinh ký tự (count 0), modifier khi chưa armed.
        assert_eq!(dead_key_step(false, 1, false), (DeadKeyStep::Normal, false));
        assert_eq!(dead_key_step(false, 0, false), (DeadKeyStep::Normal, false));
        assert_eq!(dead_key_step(false, 0, true), (DeadKeyStep::Normal, false));
        // Boundary: hai dead key liên tiếp vẫn chờ; count 2 (ký tự ghép thất bại) nhả trạng thái.
        let (_, a) = dead_key_step(false, -1, false);
        assert_eq!(dead_key_step(a, -1, false), (DeadKeyStep::PassRaw, true));
        assert_eq!(dead_key_step(true, 2, false), (DeadKeyStep::PassRaw, false));
        assert_eq!(
            dead_key_step(false, i32::MIN, false),
            (DeadKeyStep::PassRaw, true)
        );
    }

    // ---- HK-04 ----

    #[test]
    fn hk04_injection_allowed_matrix() {
        // Positive: cùng mức hoặc đích thấp hơn.
        assert!(injection_allowed(Some(IL_MEDIUM), Some(IL_MEDIUM)));
        assert!(injection_allowed(Some(IL_MEDIUM), Some(IL_LOW)));
        assert!(injection_allowed(Some(IL_HIGH), Some(IL_MEDIUM)));
        assert!(injection_allowed(Some(IL_MEDIUM), Some(IL_UNTRUSTED)));
        // Negative: đích cao hơn (app quyền quản trị, dịch vụ).
        assert!(!injection_allowed(Some(IL_MEDIUM), Some(IL_HIGH)));
        assert!(!injection_allowed(Some(IL_MEDIUM), Some(IL_SYSTEM)));
        assert!(!injection_allowed(Some(IL_LOW), Some(IL_MEDIUM)));
        // Boundary: MEDIUM_PLUS (uiAccess) cao hơn MEDIUM một bậc; không đọc được = không bơm.
        assert!(!injection_allowed(Some(IL_MEDIUM), Some(IL_MEDIUM_PLUS)));
        assert!(injection_allowed(
            Some(IL_MEDIUM_PLUS),
            Some(IL_MEDIUM_PLUS)
        ));
        assert!(!injection_allowed(Some(IL_HIGH), None));
        assert!(!injection_allowed(None, Some(IL_LOW)));
        assert!(!injection_allowed(None, None));
    }

    // ---- HK-03 ----

    #[test]
    fn hk03_reinstall_positive_negative_boundary() {
        // Positive: input lúc 5000 hook không thấy, giờ 6000 → cài lại.
        assert!(hook_needs_reinstall(5000, 4000, 6000, None));
        assert!(hook_needs_reinstall(5000, 4000, 9000, Some(1000)));
        // Negative: hook đã thấy input mới nhất (bằng hoặc sau).
        assert!(!hook_needs_reinstall(5000, 5000, 9000, None));
        assert!(!hook_needs_reinstall(5000, 5001, 9000, None));
        // Boundary dung sai: lệch đúng 50 ms = đã thấy; 51 ms = không thấy.
        assert!(!hook_needs_reinstall(5050, 5000, 9000, None));
        assert!(hook_needs_reinstall(5051, 5000, 9000, None));
        // Negative: input quá mới, callback chưa kịp chạy (999 ms).
        assert!(!hook_needs_reinstall(5000, 4000, 5999, None));
        // Boundary: đúng 1000 ms.
        assert!(hook_needs_reinstall(5000, 4000, 6000, None));
        // Rate limit: vừa cài lại 1999 ms trước → chưa; 2000 ms → được.
        assert!(!hook_needs_reinstall(5000, 4000, 8000, Some(6001)));
        assert!(hook_needs_reinstall(5000, 4000, 8000, Some(6000)));
        // Boundary quay vòng 49,7 ngày: tick vượt u32::MAX.
        let last_seen = u32::MAX - 100;
        let last_input = 50; // sau quay vòng: mới hơn last_seen 151 ms
        assert!(hook_needs_reinstall(last_input, last_seen, 1050, None));
        assert!(!hook_needs_reinstall(last_input, last_seen, 1049, None));
        assert!(!hook_needs_reinstall(last_seen, last_input, 5000, None));
        assert_eq!(tick_diff(5, u32::MAX), 6);
        assert_eq!(tick_diff(u32::MAX, 5), -6);
    }

    // ---- E220 ----

    #[test]
    fn e220_danh_sach_goi_y_noi_khong_phai_doi_o() {
        // Đúng: danh sách tự hoàn tất bật lên khi bàn phím vẫn ở ô cũ.
        assert!(focus_event_is_popup_list("ListBox", false, true));
        assert!(focus_event_is_popup_list("syslistview32", false, true));
        // Sai: bàn phím đã sang ô khác (Tab, click), hoặc danh sách nằm ngay trong cửa sổ đang gõ.
        assert!(!focus_event_is_popup_list("ListBox", false, false));
        assert!(!focus_event_is_popup_list("ListBox", true, true));
        // Biên: ô nhập, Chromium, lớp rỗng hoặc chỉ giống một phần ⇒ luôn coi là đổi ô (dò lại mật khẩu).
        for c in [
            "Edit",
            "Chrome_RenderWidgetHostHWND",
            "",
            "ListBoxX",
            "List",
        ] {
            assert!(!focus_event_is_popup_list(c, false, true), "{c}");
        }
    }

    // ---- E235 ----

    /// P: ô `Edit` thường gõ được ngay. N: ô mật khẩu, ô phải chờ UI Automation. B: cờ 0x20 ở lớp khác mang nghĩa khác.
    #[test]
    fn e235_o_edit_tu_noi_co_phai_mat_khau_pnb() {
        const PASSWORD: u32 = 0x5001_00A0;
        const TEXT: u32 = 0x5021_0044;
        for class in ["edit", "windowsforms10.edit.app.0.141b42a_r7_ad1", "tedit"] {
            assert_eq!(native_edit_is_password(class, TEXT), Some(false), "{class}");
            assert_eq!(
                native_edit_is_password(class, PASSWORD),
                Some(true),
                "{class}"
            );
        }
        assert_eq!(native_edit_is_password("richedit50w", PASSWORD), Some(true));
        assert_eq!(native_edit_is_password("richedit50w", TEXT), None);
        for class in ["tsynedit", "chrome_widgetwin_1", ""] {
            assert_eq!(native_edit_is_password(class, PASSWORD), None, "{class}");
            assert_eq!(native_edit_is_password(class, TEXT), None, "{class}");
        }
    }

    /// E248. P: Notepad++ gõ được ngay từ phím đầu. N: lớp tên gần giống vẫn phải chờ. B: cờ 0x20 không làm nó thành ô mật
    /// khẩu, và báo focus lại đúng ô thì giữ từ đang gõ.
    #[test]
    fn e248_o_soan_ma_scintilla_khong_phai_o_mat_khau_pnb() {
        for style in [0x5001_0000, 0x5001_0020] {
            assert_eq!(native_edit_is_password("scintilla", style), Some(false));
        }
        for class in ["scintillapassword", "myscintilla", "scintilla.popup"] {
            assert_eq!(native_edit_is_password(class, 0), None, "{class}");
        }
        assert!(focus_event_keeps_word(
            true,
            true,
            native_edit_is_password("scintilla", 0)
        ));
    }

    /// P: báo lại đúng ô `Edit` đang gõ. N: bàn phím đã sang ô khác, ô vừa thành ô mật khẩu. B: chưa biết gì về ô, hoặc ô
    /// phải chờ UI Automation.
    #[test]
    fn e235_bao_focus_lai_dung_o_dang_go_pnb() {
        assert!(focus_event_keeps_word(true, true, Some(false)));
        assert!(!focus_event_keeps_word(false, true, Some(false)));
        assert!(!focus_event_keeps_word(true, true, Some(true)));
        assert!(!focus_event_keeps_word(true, false, Some(false)));
        assert!(!focus_event_keeps_word(true, true, None));
    }

    // ---- HK-01 ----

    #[test]
    fn hk01_mouse_messages() {
        for m in [
            0x0201u32, 0x0204, 0x0207, 0x020B, 0x00A1, 0x00A4, 0x00A7, 0x00AB,
        ] {
            assert!(mouse_message_resets_word(m), "{m:#x}");
        }
        // Negative: di chuột, nhả nút, cuộn, double-click (luôn đi sau một BUTTONDOWN).
        for m in [
            0x0200u32, 0x0202, 0x0205, 0x0208, 0x020C, 0x020A, 0x020E, 0x0203,
        ] {
            assert!(!mouse_message_resets_word(m), "{m:#x}");
        }
        // Boundary: 0 và giá trị lân cận.
        assert!(!mouse_message_resets_word(0));
        assert!(!mouse_message_resets_word(0x0206));
        assert!(!mouse_message_resets_word(0x00A0));
    }
}
