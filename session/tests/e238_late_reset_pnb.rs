// SPDX-License-Identifier: GPL-3.0-or-later
//! E238 — Firefox trên Linux (IBus) báo reset muộn: từ đang gõ không được mất chữ đầu ("Đi học" thành "Đi ọc").

use textvn_core::keymap::vk;
use textvn_session::compose::ComposePolicy;
use textvn_session::reset::LATE_RESET_MS;
use textvn_session::{Caps, ResetKind, Session, SessionCommand, SessionEvent};

/// Ô nhập của ứng dụng: `text` là chữ đã xử lý, `seen` là chữ nó báo cho bộ gõ (có thể còn cũ).
struct Field {
    s: Session,
    now: u64,
    text: String,
    seen: Option<String>,
}

impl Field {
    fn new() -> Self {
        let cfg = textvn_config::parse_config(
            r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"off"},"suggest":{"enabled":false}}"#,
        )
        .expect("config hợp lệ");
        let caps = Caps {
            surrounding_text: true,
            ..Caps::none()
        };
        let mut s = Session::with_config(caps, ComposePolicy::LINUX, cfg);
        s.set_doc_model(true);
        Self {
            s,
            now: 10_000,
            text: String::new(),
            seen: None,
        }
    }

    fn feed(&mut self, ev: SessionEvent<'_>) -> Vec<SessionCommand> {
        let cmds = self.s.event(ev).into_vec();
        for c in &cmds {
            if let SessionCommand::Commit { text } = c {
                self.text.push_str(text);
            }
        }
        cmds
    }

    /// Như client IBus: báo chữ trước con trỏ rồi mới gửi phím.
    fn keys(&mut self, keys: &str) {
        for c in keys.chars() {
            self.now += 60;
            let before = self.seen.clone().unwrap_or_else(|| self.text.clone());
            self.feed(SessionEvent::Surrounding { before: &before });
            let (vk_, ch) = if c == '\n' {
                (vk::RETURN, '\r')
            } else {
                (c.to_ascii_uppercase() as u32, c)
            };
            let now_ms = self.now;
            let cmds = self.feed(SessionEvent::KeyDown {
                vk: vk_,
                ch: ch as u32,
                mods: 0,
                now_ms,
            });
            if !cmds.contains(&SessionCommand::EatKey) {
                self.text.push(c);
            }
        }
    }

    /// Ứng dụng đứng lại: từ giờ báo mãi chữ `s`.
    fn stuck(&mut self, s: &str) -> &mut Self {
        self.seen = Some(s.into());
        self
    }

    /// Reset của client IBus: không ai chốt chữ đang soạn, nên chữ session chốt ở đây bị bỏ. Trả `true` = giữ từ.
    fn reset(&mut self, kind: ResetKind, after_ms: u64) -> bool {
        let (text, now_ms) = (self.text.clone(), self.now + after_ms);
        let cmds = self.feed(SessionEvent::Reset { kind, now_ms });
        self.text = text;
        self.seen = None;
        cmds.is_empty()
    }
}

#[test]
fn e238_reset_muon_cua_dau_cach_khong_lam_mat_chu() {
    let mut f = Field::new();
    f.keys("ddi ");
    f.stuck("đi").keys("h");
    assert!(f.reset(ResetKind::ToolkitUnseen, 5));
    f.keys("ocj ");
    assert_eq!(f.text, "đi học ");

    // Reset tới sau khi đã gõ hai chữ của từ mới.
    let mut f = Field::new();
    f.keys("ddi ");
    f.stuck("đi").keys("dd");
    assert!(f.reset(ResetKind::ToolkitUnseen, 5));
    f.keys("uwowcj ");
    assert_eq!(f.text, "đi được ");
}

#[test]
fn e238_reset_muon_cua_enter_khong_lam_mat_chu() {
    let mut f = Field::new();
    f.keys("chaof \n");
    f.stuck("chào ").keys("d");
    assert!(f.reset(ResetKind::ToolkitUnseen, 5));
    f.text.clear(); // ô chat đã gửi tin
    f.keys("di ");
    assert_eq!(f.text, "đi ");
}

#[test]
fn e238_reset_that_van_quen_tu() {
    // Ứng dụng đã theo kịp: người dùng bấm chuột giữa từ.
    let mut f = Field::new();
    f.keys("ddi h");
    assert!(!f.reset(ResetKind::ToolkitUnseen, 5));
    // Client tự chốt hoặc compositor chốt thay (Wayland): giữ từ sẽ thành lặp chữ.
    let mut f = Field::new();
    f.keys("ddi ");
    f.stuck("đi").keys("h");
    assert!(!f.reset(ResetKind::Toolkit, 5));
    // Không có từ đang soạn thì không có gì để giữ.
    let mut f = Field::new();
    f.keys("ddi ");
    f.feed(SessionEvent::Surrounding { before: "đi" });
    assert!(!f.reset(ResetKind::ToolkitUnseen, 5));
    // Client không báo chữ trước con trỏ (XIM): không kết luận được, như cũ.
    let mut f = Field::new();
    f.s.set_doc_model(false);
    f.keys("ddi ");
    f.stuck("đi").keys("h");
    assert!(!f.reset(ResetKind::ToolkitUnseen, 5));
}

#[test]
fn e238_het_han_thi_la_reset_that() {
    for (after, kept) in [(LATE_RESET_MS - 61, true), (LATE_RESET_MS - 60, false)] {
        let mut f = Field::new();
        f.keys("ddi ");
        f.stuck("đi").keys("h"); // 60 ms sau dấu cách
        assert_eq!(f.reset(ResetKind::ToolkitUnseen, after), kept, "{after}");
    }
}
