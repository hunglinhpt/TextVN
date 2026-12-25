// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-22 (G22): mô hình chữ trước caret do SESSION giữ cho adapter có surrounding BẤT ĐỒNG BỘ (IBus/Fcitx5 — cache client
//! gửi TRƯỚC phím, E115; Wayland `zwp_input_method_v2.surrounding_text`). Trước SF-22 mô hình này nằm riêng trong
//! `lc_drive` (C) và Wayland không có ⇒ D12 (Trợ lý Mode 2, hoàn tác, Ctrl+Space) không xác minh được trên Wayland.
//!
//! Nền = chữ trước caret client báo gần nhất; cộng phần session chốt (`Commit`) và phím in được đã forward cho app; trừ
//! `DeleteBefore` / Backspace forward. Mọi thứ làm caret/văn bản đổi mà session không biết (dời caret, phím điều hướng,
//! chord, Enter/Tab, xoá quá phần đã biết, đổi ô) ⇒ "không biết" (fail-safe: D12 không khớp ⇒ không sửa) cho tới lần
//! client báo tiếp. G8: chỉ ở bộ nhớ, không log.

use textvn_core::keymap::{vk, MOD_ALT, MOD_CTRL, MOD_META, MOD_SUPER};

use crate::SessionCommand;

/// Số byte UTF-8 tối đa giữ lại (đuôi) — như `LC_DRIVE_DOC_MAX` cũ; D12 chỉ cần đuôi câu ≤ 256 ký tự.
pub const DOC_MAX_BYTES: usize = 1024;

/// Mô hình chữ trước caret (`None` = không biết).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocModel {
    text: Option<String>,
    echo: Echo,
}

/// E238: chữ ứng dụng PHẢI có sau khi xử lý hết những gì đã gửi, để biết nó đã theo kịp chưa.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Echo {
    /// Đuôi của chữ đó (dùng ở [`EchoState::Sent`]).
    want: String,
    state: EchoState,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum EchoState {
    /// Không chờ gì: ứng dụng đã báo đủ, hoặc văn bản vừa đổi theo cách session không biết.
    #[default]
    Settled,
    /// Đã gửi chữ, ứng dụng chưa báo có chữ đó.
    Sent,
    /// Đã gửi Enter, ứng dụng chưa báo ô trống (gửi tin) hoặc dòng mới.
    Enter,
}

/// Số byte đuôi giữ để đối chiếu; bộ đệm cấp phát một lần nên gõ đều không cấp phát thêm.
const ECHO_BYTES: usize = 128;

/// Hai đuôi chữ trước caret có khớp nhau không (mỗi bên có thể bị cắt bớt phần đầu).
fn same_tail(a: &str, b: &str) -> bool {
    a.is_empty() == b.is_empty() && (a.ends_with(b) || b.ends_with(a))
}

impl Echo {
    /// Vừa gửi `s`; `doc` = chữ trước caret tính cả `s`, nếu biết.
    fn sent(&mut self, s: &str, doc: Option<&str>) {
        if doc.is_some() || self.state != EchoState::Sent {
            self.want.clear();
        }
        if self.want.capacity() == 0 {
            self.want.reserve(4 * ECHO_BYTES);
        }
        self.want.push_str(tail(doc.unwrap_or(s), ECHO_BYTES));
        trim_front(&mut self.want, ECHO_BYTES);
        self.state = EchoState::Sent;
    }

    /// Ứng dụng báo chữ trước caret. Chữ không khớp cũng là chưa theo kịp: Firefox có lúc báo cả phần soạn cũ ("chao" khi
    /// đã chốt "chào "). Người dùng bấm chỗ khác thì hạn `LATE_RESET_MS` lo.
    fn reported(&mut self, before: &str) {
        let done = match self.state {
            EchoState::Settled => true,
            EchoState::Sent => same_tail(before, &self.want),
            EchoState::Enter => before.is_empty() || before.ends_with('\n'),
        };
        if done {
            self.state = EchoState::Settled;
        }
    }
}

/// Tối đa `max` byte cuối của `t`, không cắt giữa ký tự.
fn tail(t: &str, max: usize) -> &str {
    let mut from = t.len().saturating_sub(max);
    while !t.is_char_boundary(from) {
        from += 1;
    }
    &t[from..]
}

fn trim_front(t: &mut String, max: usize) {
    let cut = t.len() - tail(t, max).len();
    t.drain(..cut);
}

impl DocModel {
    /// Chữ trước caret nếu biết chắc.
    #[must_use]
    pub fn known(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// Client báo chữ trước caret (nền mới).
    pub fn set_base(&mut self, before: &str) {
        self.echo.reported(before);
        let mut t = self.text.take().unwrap_or_default();
        t.clear();
        t.push_str(before);
        trim_front(&mut t, DOC_MAX_BYTES);
        self.text = Some(t);
    }

    /// E238: ứng dụng chưa xử lý xong phần bộ gõ vừa gửi (chữ nó báo còn thiếu dấu cách, hoặc vẫn như trước Enter).
    /// Im lặng cũng là chưa: ibus-daemon không chuyển tiếp chữ giống lần trước.
    #[must_use]
    pub fn client_behind(&self) -> bool {
        self.echo.state != EchoState::Settled
    }

    /// Không còn biết chắc (đổi ô, dời caret…).
    pub fn forget(&mut self) {
        self.text = None;
        self.echo.state = EchoState::Settled;
    }

    fn append(&mut self, s: &str) {
        if let Some(t) = self.text.as_mut() {
            t.push_str(s);
            trim_front(t, DOC_MAX_BYTES);
        }
        self.echo.sent(s, self.text.as_deref());
    }

    fn delete_chars(&mut self, n: usize) {
        if n > 0 {
            self.echo.state = EchoState::Settled;
        }
        let Some(t) = self.text.as_mut() else {
            return;
        };
        for _ in 0..n {
            if t.pop().is_none() {
                // Xoá quá đầu phần đã biết ⇒ không còn biết chắc.
                self.text = None;
                return;
            }
        }
    }

    /// Lệnh session của một sự kiện, theo thứ tự (adapter thực thi y như vậy).
    pub fn apply(&mut self, cmds: &[SessionCommand]) {
        for c in cmds {
            match c {
                SessionCommand::Commit { text } => self.append(text),
                SessionCommand::DeleteBefore { chars } => self.delete_chars(usize::from(*chars)),
                // E122: caret lùi vào trong template ⇒ chữ trước caret không còn là đuôi document.
                SessionCommand::CaretLeft { .. } => self.forget(),
                _ => {}
            }
        }
    }

    /// Phím session trả cho app (`ForwardKey`) — app tự xử lý SAU các lệnh của sự kiện.
    pub fn on_forwarded_key(&mut self, vk_: u32, ch: u32, mods: u32) {
        if crate::toggle::is_modifier_vk(vk_) || vk_ == vk::ESCAPE {
            return;
        }
        if mods & (MOD_CTRL | MOD_ALT | MOD_SUPER | MOD_META) != 0 {
            // Chord (Ctrl+V, Ctrl+A, Alt+…) đổi văn bản/caret theo cách session không biết.
            self.forget();
            return;
        }
        if vk_ == vk::BACK {
            self.delete_chars(1);
            return;
        }
        if vk_ == vk::RETURN {
            // Ô trống trước và sau Enter giống hệt nhau, không có gì để chờ.
            self.echo.state = if self.text.as_deref() == Some("") {
                EchoState::Settled
            } else {
                EchoState::Enter
            };
            self.text = None;
            return;
        }
        match char::from_u32(ch) {
            Some(c) if ch >= 0x20 && ch != 0x7F => {
                let mut buf = [0u8; 4];
                self.append(c.encode_utf8(&mut buf));
            }
            // Tab / Delete / điều hướng: caret hoặc văn bản đổi ngoài tầm nhìn.
            _ => self.forget(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nen_cong_commit_phim_forward_tru_xoa() {
        let mut d = DocModel::default();
        assert_eq!(d.known(), None);
        d.set_base("tôi tôi ");
        d.apply(&[SessionCommand::Commit { text: "đi".into() }]);
        d.on_forwarded_key(0x20, ' ' as u32, 0);
        assert_eq!(d.known(), Some("tôi tôi đi "));
        d.apply(&[SessionCommand::DeleteBefore { chars: 3 }]);
        assert_eq!(d.known(), Some("tôi tôi "));
        d.on_forwarded_key(vk::BACK, 0x08, 0);
        assert_eq!(d.known(), Some("tôi tôi"));
        // Shift không phải chord.
        d.on_forwarded_key('A' as u32, 'A' as u32, textvn_core::keymap::MOD_SHIFT);
        assert_eq!(d.known(), Some("tôi tôiA"));
    }

    #[test]
    fn khong_biet_khi_doi_caret_chord_enter_xoa_qua() {
        for f in [
            |d: &mut DocModel| d.apply(&[SessionCommand::CaretLeft { n: 1 }]),
            |d: &mut DocModel| d.on_forwarded_key(0x25, 0, 0),
            |d: &mut DocModel| d.on_forwarded_key('V' as u32, 'v' as u32, MOD_CTRL),
            |d: &mut DocModel| d.on_forwarded_key(vk::RETURN, 0x0D, 0),
            |d: &mut DocModel| d.apply(&[SessionCommand::DeleteBefore { chars: 9 }]),
        ] {
            let mut d = DocModel::default();
            d.set_base("abc");
            f(&mut d);
            assert_eq!(d.known(), None);
            // Không biết thì commit sau đó cũng không "đoán" ra văn bản.
            d.apply(&[SessionCommand::Commit { text: "x".into() }]);
            assert_eq!(d.known(), None);
        }
        // Modifier đứng riêng / Esc không đổi gì.
        let mut d = DocModel::default();
        d.set_base("abc");
        d.on_forwarded_key(0x10, 0, 0);
        d.on_forwarded_key(vk::ESCAPE, 0x1B, 0);
        assert_eq!(d.known(), Some("abc"));
    }

    /// E238 — P: ứng dụng im lặng, báo chữ thiếu dấu cách vừa gửi, báo phần soạn cũ, hoặc còn nguyên chữ trước Enter.
    /// N: báo đủ, sau xoá hoặc phím điều hướng, chưa gửi gì. B: chữ dài hơn bộ đệm, client cắt đầu, chưa biết chữ nền.
    #[test]
    fn e238_ung_dung_con_cham_pnb() {
        let sent = |base: Option<&str>| {
            let mut d = DocModel::default();
            assert!(!d.client_behind());
            if let Some(b) = base {
                d.set_base(b);
            }
            d.apply(&[SessionCommand::Commit { text: "Đi".into() }]);
            d.on_forwarded_key(0x20, ' ' as u32, 0);
            d
        };
        let report = |mut d: DocModel, before: &str| {
            assert!(d.client_behind(), "chưa báo gì");
            d.set_base(before);
            d.client_behind()
        };
        let xin = Some("xin ");
        for stale in ["xin Đi", "xin ", "xin di", ""] {
            assert!(report(sent(xin), stale), "{stale}");
        }
        assert!(!report(sent(xin), "xin Đi "));
        assert!(!report(sent(Some("")), "Đi "));
        // Báo cũ rồi báo đủ.
        let mut d = sent(xin);
        d.set_base("xin di");
        d.set_base("xin Đi");
        assert!(report(d.clone(), "xin Đi"));
        assert!(!report(d, "xin Đi "));
        // Chưa biết chữ nền: chỉ so phần vừa gửi.
        assert!(!report(sent(None), "xin Đi "));
        assert!(report(sent(None), "xin Đi"));

        let entered = |base| {
            let mut d = sent(base);
            d.on_forwarded_key(vk::RETURN, 0x0D, 0);
            assert_eq!(d.known(), None);
            d
        };
        for base in [Some(""), None] {
            assert!(report(entered(base), "Đi "));
            assert!(report(entered(base), "Di"));
            assert!(!report(entered(base), ""));
            assert!(!report(entered(base), "Đi \n"));
        }
        let mut d = DocModel::default();
        d.set_base("");
        d.on_forwarded_key(vk::RETURN, 0x0D, 0);
        assert!(!d.client_behind(), "Enter ở ô trống");

        for (key, ch) in [(vk::BACK, 0x08), (0x25, 0)] {
            let mut d = sent(xin);
            d.on_forwarded_key(key, ch, 0);
            assert!(!d.client_behind());
        }

        let long = "ệ ".repeat(600);
        assert!(report(sent(Some(&long)), &format!("{long}Đi")));
        assert!(!report(sent(Some(&long)), &format!("{long}Đi ")));
        assert!(!report(sent(Some(&long)), "ệ ệ Đi "));
    }

    #[test]
    fn gioi_han_byte_cat_dung_bien_ky_tu() {
        let mut d = DocModel::default();
        d.set_base(&"ệ".repeat(600)); // 3 byte mỗi ký tự = 1800 byte
        let t = d.known().unwrap();
        assert!(t.len() <= DOC_MAX_BYTES && t.chars().all(|c| c == 'ệ'));
    }
}
