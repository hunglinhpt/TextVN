// SPDX-License-Identifier: GPL-3.0-or-later
//! E227 — chữ đầu tin nhắn lúc viết hoa lúc không, và bấm chuột chỗ khác vẫn dùng câu cũ.

use textvn_core::keymap::vk;
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::{
    Caps, KeyContext, ResetKind, Session, SessionCommand, SessionEvent, CONTEXT_CHECK_IDLE_MS,
};

fn options() -> textvn_core::EngineOptions {
    // Tắt dự đoán: bài này chỉ xét chữ hoa đầu câu, không xét chữ mờ.
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":true,"suggest":{"enabled":false}}"#,
    )
    .expect("config hợp lệ");
    options_from_config(cfg)
}

struct Typist {
    s: Session,
    now: u64,
    out: String,
}

impl Typist {
    fn new() -> Self {
        let mut s = Session::with_engine(Caps::none(), ComposePolicy::TSF, options());
        s.set_key_context(KeyContext {
            secure: false,
            role: 0,
            caps: 0,
            hint: -1,
            app_id: String::new(),
            imk_strategy: None,
        });
        Self {
            s,
            now: 10_000,
            out: String::new(),
        }
    }

    fn apply(&mut self, cmds: &[SessionCommand]) {
        for c in cmds {
            match c {
                SessionCommand::Commit { text } => self.out.push_str(text),
                SessionCommand::DeleteBefore { chars } => {
                    for _ in 0..*chars {
                        self.out.pop();
                    }
                }
                _ => {}
            }
        }
    }

    fn key(&mut self, vk_: u32, ch: char) -> bool {
        self.now += 30;
        let cmds = self
            .s
            .event(SessionEvent::KeyDown {
                vk: vk_,
                ch: ch as u32,
                mods: 0,
                now_ms: self.now,
            })
            .into_vec();
        self.apply(&cmds);
        let eaten = cmds.iter().any(|c| matches!(c, SessionCommand::EatKey));
        if !eaten && ch != '\0' {
            self.out.push(if ch == '\r' { '\n' } else { ch });
        }
        eaten
    }

    fn text(&mut self, s: &str) {
        for c in s.chars() {
            let vk_ = match c {
                '\n' => vk::RETURN,
                '\t' => vk::TAB,
                c => c.to_ascii_uppercase() as u32,
            };
            self.key(vk_, if c == '\n' { '\r' } else { c });
        }
    }

    /// Dừng tay `ms`, rồi adapter đối chiếu nếu session bảo cần.
    fn pause(&mut self, ms: u64, next: char, before: &str, after: bool) -> bool {
        self.now += ms;
        let want = self
            .s
            .wants_context_check(next.to_ascii_uppercase() as u32, self.now + 30);
        if want {
            let cmds = self
                .s
                .event(SessionEvent::ContextCheck {
                    before,
                    text_after: after,
                })
                .into_vec();
            self.apply(&cmds);
        }
        want
    }
}

#[test]
fn e227_bam_chuot_cho_khac_khong_dung_cau_cu() {
    // N: con trỏ về đầu dòng sau "Xong. " ⇒ chữ mới viết thường.
    let mut t = Typist::new();
    t.text("Xong. ");
    assert!(t.pause(600, 'a', "", true));
    t.text("an ");
    assert_eq!(t.out, "Xong. an ");
    // P: con trỏ đứng yên ⇒ vẫn là đầu câu mới.
    let mut t = Typist::new();
    t.text("Xong. ");
    assert!(t.pause(600, 'a', "Xong. ", false));
    t.text("an ");
    assert_eq!(t.out, "Xong. An ");
}

#[test]
fn e227_chi_doi_chieu_khi_can() {
    // B: gõ liền tay, chưa gõ gì, phím bổ trợ, đang soạn dở, ô mật khẩu ⇒ không đọc văn bản.
    let mut t = Typist::new();
    assert!(!t.pause(600, 'a', "", true), "chưa nhớ gì");
    t.text("Xong. ");
    assert!(!t.pause(CONTEXT_CHECK_IDLE_MS - 31, 'a', "", true));
    assert!(t.pause(1, 'a', "Xong. ", false));
    t.now += 600;
    assert!(!t.s.wants_context_check(vk::SHIFT, t.now));
    t.text("vie");
    t.now += 600;
    assert!(!t.s.wants_context_check('E' as u32, t.now), "đang soạn dở");
    let mut t = Typist::new();
    t.text("Xong. ");
    t.s.set_key_context(KeyContext {
        secure: true,
        role: 0,
        caps: 0,
        hint: -1,
        app_id: String::new(),
        imk_strategy: None,
    });
    t.now += 600;
    assert!(!t.s.wants_context_check('A' as u32, t.now), "ô mật khẩu");
}

#[test]
fn e227_o_chat_bo_roi_tra_con_tro_sau_khi_gui() {
    let run = |kind: ResetKind, wait: u64| {
        let mut t = Typist::new();
        t.text("chaof banj\n");
        for (kind, now_ms) in [(ResetKind::App, 0), (kind, t.now + wait)] {
            let cmds = t.s.event(SessionEvent::Reset { kind, now_ms }).into_vec();
            t.apply(&cmds);
        }
        t.now += wait;
        t.text("ddi ");
        t.out
    };
    assert_eq!(run(ResetKind::FocusReturn, 120), "chào bạn\nĐi ");
    // N: sang ô khác. B: quay về quá muộn.
    assert_eq!(run(ResetKind::App, 120), "chào bạn\nđi ");
    assert_eq!(run(ResetKind::FocusReturn, 1_500), "chào bạn\nđi ");
}
