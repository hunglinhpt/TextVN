// SPDX-License-Identifier: GPL-3.0-or-later
//! E169 — khoá màn hình rồi mở lại: TextVN phải được chọn lại nếu trước đó đang là bộ gõ đang dùng.
//!
//! Màn hình khoá chạy trên desktop riêng với bàn phím mặc định của hệ thống; khi quay về Windows có thể
//! để lại bàn phím "ENG US" thay vì TextVN VI / TextVN EN (người dùng không gõ được tiếng Việt, phải tự
//! Win+Space). Chọn lại ĐÚNG hồ sơ đã dùng (VI hoặc EN) — không đổi hồ sơ người dùng đã chọn. Khay nhận
//! thông báo phiên (`WM_WTSSESSION_CHANGE`) và chỉ làm hai việc:
//!   - lúc KHOÁ / NGẮT KẾT NỐI: ghi nhớ TextVN có đang là bộ gõ được chọn không, và hồ sơ nào (mã ngôn ngữ);
//!   - lúc MỞ KHOÁ / KẾT NỐI LẠI: nếu trước đó là TextVN thì chọn lại (chậm dần vì Windows đổi bàn phím trễ).
//!
//! Không ép TextVN khi người dùng đang dùng bàn phím khác trước lúc khoá. Luật quyết định nằm ở đây (thuần,
//! không COM/Win32) để test được trên mọi hệ điều hành; phần Win32 ở `main.rs`.

use std::time::Duration;

/// Mã `wParam` của `WM_WTSSESSION_CHANGE` (`WTS_*` trong wtsapi32.h).
pub const WTS_CONSOLE_CONNECT: usize = 0x1;
pub const WTS_CONSOLE_DISCONNECT: usize = 0x2;
pub const WTS_REMOTE_CONNECT: usize = 0x3;
pub const WTS_REMOTE_DISCONNECT: usize = 0x4;
pub const WTS_SESSION_LOGON: usize = 0x5;
pub const WTS_SESSION_LOGOFF: usize = 0x6;
pub const WTS_SESSION_LOCK: usize = 0x7;
pub const WTS_SESSION_UNLOCK: usize = 0x8;

/// Mã ngôn ngữ của hai hồ sơ TextVN (khớp `cli/src/register.rs`: `LANGID_VI` / `LANGID_EN`).
pub const LANG_VI: u16 = 0x042A;
pub const LANG_EN: u16 = 0x0409;

/// Các lần thử chọn lại TextVN sau khi mở khoá (tính từ lúc nhận thông báo). Windows đổi bàn phím trễ sau
/// khi desktop người dùng trở lại, và có thể đổi thêm khi cửa sổ lấy lại tiêu điểm; `activate` là
/// kiểm-rồi-chọn nên lần sau thấy TextVN đã đang dùng thì không làm gì.
pub const RESTORE_DELAYS: [Duration; 3] = [
    Duration::from_millis(700),
    Duration::from_millis(2500),
    Duration::from_millis(6000),
];

/// Việc khay phải làm sau một thông báo phiên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Không làm gì.
    None,
    /// Hỏi xem TextVN có đang là bộ gõ được chọn không rồi gọi `remember`.
    Remember,
    /// Chọn lại hồ sơ TextVN có mã ngôn ngữ `lang` theo `RESTORE_DELAYS`.
    Restore { lang: u16 },
}

/// Trạng thái nhớ qua một lần khoá → mở khoá.
#[derive(Debug, Default)]
pub struct LockMemory {
    /// `Some(Some(lang))` = lúc khoá hồ sơ TextVN mã ngôn ngữ `lang` đang được chọn; `Some(None)` = bàn phím
    /// khác; `None` = chưa khoá.
    was_textvn: Option<Option<u16>>,
    /// Đã có lệnh "hỏi" đang chạy (chống hỏi lần hai khi LOCK rồi DISCONNECT đến sát nhau).
    asking: bool,
}

impl LockMemory {
    pub const fn new() -> Self {
        Self {
            was_textvn: None,
            asking: false,
        }
    }

    /// Xử lý một thông báo phiên. Trả về việc cần làm.
    pub fn on_event(&mut self, code: usize) -> Action {
        match code {
            WTS_SESSION_LOCK | WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => {
                // Đã nhớ (hoặc đang hỏi) từ lần khoá trước thì giữ nguyên: sau khi màn hình khoá hiện ra
                // bàn phím hệ thống không còn là TextVN, hỏi lần hai sẽ ghi đè câu trả lời đúng.
                if self.was_textvn.is_some() || self.asking {
                    Action::None
                } else {
                    self.asking = true;
                    Action::Remember
                }
            }
            WTS_SESSION_UNLOCK | WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT | WTS_SESSION_LOGON => {
                self.asking = false;
                match self.was_textvn.take() {
                    Some(Some(lang)) => Action::Restore { lang },
                    // Chưa khoá lần nào (khay mới chạy lúc đang khoá) hoặc trước đó là bàn phím khác.
                    _ => Action::None,
                }
            }
            _ => Action::None,
        }
    }

    /// Câu trả lời của `Action::Remember`: `Some(lang)` nếu TextVN đang được chọn (mã ngôn ngữ hồ sơ), `None`
    /// nếu bàn phím khác. Nếu mở khoá đã đến trước câu trả lời (`asking` đã bị xoá) thì bỏ qua.
    pub fn remembered(&mut self, active_lang: Option<u16>) {
        if self.asking {
            self.asking = false;
            self.was_textvn = Some(active_lang);
        }
    }

    pub fn is_pending(&self) -> bool {
        self.was_textvn.is_some() || self.asking
    }
}

/// Đọc đầu ra `textvn-cli activate --check` (`lang=0xHHHH`): mã ngôn ngữ hồ sơ TextVN đang được chọn.
/// Chỉ nhận hai hồ sơ TextVN (VI / EN); đầu ra rỗng / lạ ⇒ `None` (coi như bàn phím khác).
pub fn parse_check_output(out: &str) -> Option<u16> {
    let v = out.lines().find_map(|l| l.trim().strip_prefix("lang="))?;
    let hex = v.trim().trim_start_matches("0x").trim_start_matches("0X");
    let lang = u16::from_str_radix(hex, 16).ok()?;
    (lang == LANG_VI || lang == LANG_EN).then_some(lang)
}

/// `wParam` của `WM_WTSSESSION_CHANGE` có nghĩa với khay không (để bỏ qua nhanh mã khác như LOGOFF).
pub fn is_relevant(code: usize) -> bool {
    matches!(
        code,
        WTS_SESSION_LOCK
            | WTS_SESSION_UNLOCK
            | WTS_CONSOLE_CONNECT
            | WTS_CONSOLE_DISCONNECT
            | WTS_REMOTE_CONNECT
            | WTS_REMOTE_DISCONNECT
            | WTS_SESSION_LOGON
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E169 dương: đang dùng TextVN → khoá → mở khoá ⇒ chọn lại TextVN.
    #[test]
    fn e169_khoa_roi_mo_khoa_chon_lai_textvn() {
        let mut m = LockMemory::new();
        assert_eq!(m.on_event(WTS_SESSION_LOCK), Action::Remember);
        m.remembered(Some(LANG_VI));
        assert_eq!(
            m.on_event(WTS_SESSION_UNLOCK),
            Action::Restore { lang: LANG_VI }
        );
        assert!(!m.is_pending(), "xong một vòng thì quên");
    }

    /// E169 âm: trước lúc khoá đang dùng bàn phím khác ⇒ KHÔNG ép TextVN khi mở khoá.
    #[test]
    fn e169_khong_ep_textvn_khi_truoc_do_dung_ban_phim_khac() {
        let mut m = LockMemory::new();
        assert_eq!(m.on_event(WTS_SESSION_LOCK), Action::Remember);
        m.remembered(None);
        assert_eq!(m.on_event(WTS_SESSION_UNLOCK), Action::None);
    }

    /// E169 dương (báo cáo thực tế: sau mở khoá nhận "ENG US" thay vì TextVN EN hoặc TextVN VI): chọn lại
    /// ĐÚNG hồ sơ trước khoá — hồ sơ EN không bị đổi thành VI và ngược lại.
    #[test]
    fn e169_chon_lai_dung_ho_so_vi_hoac_en() {
        for lang in [LANG_VI, LANG_EN] {
            let mut m = LockMemory::new();
            assert_eq!(m.on_event(WTS_SESSION_LOCK), Action::Remember);
            m.remembered(Some(lang));
            assert_eq!(m.on_event(WTS_SESSION_UNLOCK), Action::Restore { lang });
        }
    }

    /// E169 âm: mở khoá mà chưa từng khoá (khay vừa chạy lúc màn hình đang khoá, hoặc thông báo thừa).
    #[test]
    fn e169_mo_khoa_khi_chua_tung_khoa_khong_lam_gi() {
        let mut m = LockMemory::new();
        assert_eq!(m.on_event(WTS_SESSION_UNLOCK), Action::None);
        assert_eq!(m.on_event(WTS_CONSOLE_CONNECT), Action::None);
        assert_eq!(m.on_event(WTS_SESSION_LOGOFF), Action::None);
        assert_eq!(m.on_event(0xFFFF), Action::None);
    }

    /// E169 biên: LOCK rồi DISCONNECT sát nhau (khoá + tắt màn hình/RDP ngắt) chỉ hỏi MỘT lần, và câu trả lời
    /// đúng (TextVN) không bị ghi đè bởi lần hỏi thứ hai sau khi màn hình khoá đã hiện.
    #[test]
    fn e169_khoa_roi_ngat_ket_noi_chi_hoi_mot_lan() {
        let mut m = LockMemory::new();
        assert_eq!(m.on_event(WTS_SESSION_LOCK), Action::Remember);
        // Câu trả lời chưa về mà DISCONNECT đã đến: không hỏi lại.
        assert_eq!(m.on_event(WTS_CONSOLE_DISCONNECT), Action::None);
        m.remembered(Some(LANG_EN));
        // Đã nhớ rồi mà REMOTE_DISCONNECT đến: vẫn không hỏi lại / không ghi đè.
        assert_eq!(m.on_event(WTS_REMOTE_DISCONNECT), Action::None);
        assert_eq!(
            m.on_event(WTS_CONSOLE_CONNECT),
            Action::Restore { lang: LANG_EN }
        );
    }

    /// E169 biên: kết nối lại RDP / chuyển người dùng nhanh (DISCONNECT → CONNECT) cũng chọn lại.
    #[test]
    fn e169_ngat_roi_ket_noi_lai_cung_chon_lai() {
        let mut m = LockMemory::new();
        assert_eq!(m.on_event(WTS_REMOTE_DISCONNECT), Action::Remember);
        m.remembered(Some(LANG_VI));
        assert_eq!(
            m.on_event(WTS_REMOTE_CONNECT),
            Action::Restore { lang: LANG_VI }
        );
    }

    /// E169 biên: mở khoá đến TRƯỚC câu trả lời "đang dùng TextVN?" (hỏi chậm hơn người dùng gõ mật khẩu):
    /// câu trả lời muộn bị bỏ, vòng sau vẫn hỏi lại bình thường (không kẹt ở trạng thái đang hỏi).
    #[test]
    fn e169_tra_loi_muon_sau_mo_khoa_bi_bo() {
        let mut m = LockMemory::new();
        assert_eq!(m.on_event(WTS_SESSION_LOCK), Action::Remember);
        assert_eq!(m.on_event(WTS_SESSION_UNLOCK), Action::None);
        m.remembered(Some(LANG_VI));
        assert!(
            !m.is_pending(),
            "câu trả lời muộn không được treo trạng thái"
        );
        assert_eq!(m.on_event(WTS_SESSION_LOCK), Action::Remember);
        m.remembered(Some(LANG_VI));
        assert_eq!(
            m.on_event(WTS_SESSION_UNLOCK),
            Action::Restore { lang: LANG_VI }
        );
    }

    /// E169 biên: hai vòng khoá liên tiếp độc lập; mỗi vòng chọn lại đúng một lần.
    #[test]
    fn e169_hai_vong_khoa_doc_lap() {
        let mut m = LockMemory::new();
        for _ in 0..2 {
            assert_eq!(m.on_event(WTS_SESSION_LOCK), Action::Remember);
            m.remembered(Some(LANG_VI));
            assert_eq!(
                m.on_event(WTS_SESSION_UNLOCK),
                Action::Restore { lang: LANG_VI }
            );
            assert_eq!(
                m.on_event(WTS_SESSION_UNLOCK),
                Action::None,
                "thông báo lặp không chọn lại hai lần"
            );
        }
    }

    /// Các lần thử sau mở khoá tăng dần, lần đầu không quá 1 giây (người dùng gõ ngay) và tổng ≤ 10 giây.
    #[test]
    fn e169_nhip_chon_lai_tang_dan_va_co_tran() {
        assert!(RESTORE_DELAYS.windows(2).all(|w| w[0] < w[1]));
        assert!(RESTORE_DELAYS[0] <= Duration::from_secs(1));
        assert!(*RESTORE_DELAYS.last().unwrap() <= Duration::from_secs(10));
    }

    /// Đầu ra của `activate --check`: hợp lệ, lạ, rỗng, hồ sơ không phải của TextVN, số hỏng.
    #[test]
    fn e169_doc_dau_ra_activate_check() {
        assert_eq!(parse_check_output("lang=0x042A\n"), Some(LANG_VI));
        assert_eq!(parse_check_output("lang=0x0409"), Some(LANG_EN));
        assert_eq!(parse_check_output("  lang=0409  \r\n"), Some(LANG_EN));
        assert_eq!(parse_check_output(""), None);
        assert_eq!(
            parse_check_output("=== TextVN đã là bộ gõ active ==="),
            None
        );
        assert_eq!(
            parse_check_output("lang=0x0C0A"),
            None,
            "không phải hồ sơ TextVN"
        );
        assert_eq!(parse_check_output("lang=zz"), None);
        assert_eq!(parse_check_output("lang=0x"), None);
    }

    #[test]
    fn e169_is_relevant_loai_logoff() {
        for c in [
            WTS_SESSION_LOCK,
            WTS_SESSION_UNLOCK,
            WTS_CONSOLE_CONNECT,
            WTS_CONSOLE_DISCONNECT,
            WTS_REMOTE_CONNECT,
            WTS_REMOTE_DISCONNECT,
            WTS_SESSION_LOGON,
        ] {
            assert!(is_relevant(c));
        }
        assert!(!is_relevant(WTS_SESSION_LOGOFF));
        assert!(!is_relevant(0));
    }
}
