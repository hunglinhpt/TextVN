// SPDX-License-Identifier: GPL-3.0-or-later
//! E249, E250: ứng dụng giả áp đúng lệnh của session, so với bản gõ không có gì xen giữa. Bắt lỗi mất chữ, sai dấu, xoá lẹm
//! và lặp vô tận lúc dừng gõ mà bài gõ từng ca không thấy. G8: chỉ chữ cố định.

use textvn_config::Config;
use textvn_session::assist::TIMER_IDLE;
use textvn_session::compose::ComposePolicy;
use textvn_session::{Caps, Commands, Session, SessionCommand, SessionEvent, TimerId};

const POLICIES: [ComposePolicy; 2] = [ComposePolicy::TSF, ComposePolicy::LINUX];
const BACK: char = '\u{8}';
const ENTER: char = '\r';
const BEFORE: &str = "Chữ có sẵn, ";

fn config(json: &str) -> Config {
    textvn_config::parse_config(json).unwrap()
}

fn highlight() -> Config {
    config(r#"{"config_version":1,"assist":{"mode":"highlight"}}"#)
}

fn autocorrect() -> Config {
    config(
        r#"{"config_version":1,"assist":{"mode":"autocorrect"},"suggest":{"enabled":true},
            "style_profile":{"enabled":true}}"#,
    )
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((z ^ (z >> 31)) % n as u64).unwrap()
    }
}

struct App {
    session: Session,
    doc: String,
    preedit: String,
    timers: Vec<(TimerId, u64)>,
    now: u64,
    /// Lệnh người dùng nhìn thấy, đếm riêng để bắt nhấp nháy lúc dừng gõ.
    visible: usize,
}

impl App {
    fn new(policy: ComposePolicy, cfg: Config) -> Self {
        let caps = Caps {
            preedit: true,
            surrounding_text: true,
            delete_surrounding: true,
            forward_key: true,
            ..Caps::none()
        };
        let mut session = Session::with_config(caps, policy, cfg);
        session.set_client_caps(true, true);
        let mut app = Self {
            session,
            doc: BEFORE.into(),
            preedit: String::new(),
            timers: Vec::new(),
            now: 1_000,
            visible: 0,
        };
        let cmds = app.session.event(SessionEvent::FocusIn {
            app_id: "gedit",
            field_role: 0,
            secure: false,
            terminal: false,
            now_ms: app.now,
        });
        app.apply(cmds, None);
        app
    }

    fn apply(&mut self, cmds: Commands, key: Option<char>) {
        for cmd in cmds.into_vec() {
            self.visible += usize::from(!matches!(
                cmd,
                SessionCommand::TimerStart { .. }
                    | SessionCommand::TimerCancel { .. }
                    | SessionCommand::Ipc(_)
            ));
            match cmd {
                SessionCommand::DeleteBefore { chars } => {
                    for _ in 0..chars {
                        assert!(self.doc.pop().is_some(), "xoá quá đầu văn bản");
                    }
                }
                SessionCommand::Commit { text } => self.doc.push_str(&text),
                SessionCommand::SetPreedit { text, .. } => self.preedit = text,
                SessionCommand::ForwardKey => match key {
                    Some(BACK) => {
                        self.doc.pop();
                    }
                    Some(ENTER) => self.doc.push('\n'),
                    Some(c) => self.doc.push(c),
                    None => {}
                },
                SessionCommand::TimerStart { id, ms } => {
                    self.timers.retain(|t| t.0 != id);
                    self.timers.push((id, self.now + u64::from(ms)));
                }
                SessionCommand::TimerCancel { id } => self.timers.retain(|t| t.0 != id),
                _ => {}
            }
        }
    }

    /// Chạy đồng hồ tới `until`; trả số lần timer nổ.
    fn wait_until(&mut self, until: u64) -> usize {
        let mut fired = 0;
        while let Some(i) = (0..self.timers.len())
            .filter(|&i| self.timers[i].1 <= until)
            .min_by_key(|&i| self.timers[i].1)
        {
            let (id, at) = self.timers.swap_remove(i);
            self.now = self.now.max(at);
            let before = self.doc.clone();
            let cmds = self
                .session
                .event(SessionEvent::Surrounding { before: &before });
            self.apply(cmds, None);
            let cmds = self.session.event(SessionEvent::Timer {
                id,
                now_ms: self.now,
            });
            self.apply(cmds, None);
            fired += 1;
            assert!(fired < 20, "timer tự hẹn lại mãi lúc dừng gõ");
        }
        self.now = self.now.max(until);
        fired
    }

    fn key(&mut self, c: char) {
        self.wait_until(self.now + 60);
        let vk = c.to_ascii_uppercase() as u32;
        let cmds = self.session.event(SessionEvent::KeyDown {
            vk,
            ch: c as u32,
            mods: 0,
            now_ms: self.now,
        });
        self.apply(cmds, Some(c));
        let cmds = self.session.event(SessionEvent::KeyUp {
            vk,
            mods: 0,
            now_ms: self.now + 5,
        });
        self.apply(cmds, None);
    }

    fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.key(c);
        }
    }

    fn shown(&self) -> String {
        format!("{}{}", &self.doc[BEFORE.len()..], self.preedit)
    }

    fn finish(mut self) -> String {
        let cmds = self.session.event(SessionEvent::FocusOut);
        self.apply(cmds, None);
        self.shown()
    }
}

fn typed(policy: ComposePolicy, text: &str) -> App {
    let mut app = App::new(policy, highlight());
    app.type_text(text);
    app
}

// ---- E249: khay ghi lại cấu hình giữa lúc gõ ----

#[test]
fn e249_nap_lai_cau_hinh_o_moi_vi_tri_khong_doi_chu() {
    let text = "tooi ddang vieets tieengs Vieejt, ngheef nghieepj dduowcj nguwowif ta quys ";
    for policy in POLICIES {
        let want = typed(policy, text).finish();
        assert_eq!(
            want,
            "tôi đang viết tiếng Việt, nghề nghiệp được người ta quý "
        );
        for at in 0..text.len() {
            let mut app = App::new(policy, highlight());
            app.type_text(&text[..at]);
            app.session.configure(highlight());
            app.type_text(&text[at..]);
            assert_eq!(app.finish(), want, "nạp lại ở phím {at}");
        }
    }
}

/// Âm: cấu hình mới vẫn có hiệu lực ngay từ kế tiếp; bản tới sau cùng thắng; đổi ô thì áp ngay.
#[test]
fn e249_cau_hinh_moi_co_hieu_luc_tu_tu_ke_tiep() {
    let vni = || config(r#"{"config_version":1,"method":"vni"}"#);
    for policy in POLICIES {
        let mut app = App::new(policy, highlight());
        app.type_text("tie");
        app.session.configure(vni());
        app.type_text("engs tie6ng1 ");
        assert_eq!(app.finish(), "tiếng tiếng ");

        let mut app = App::new(policy, highlight());
        app.type_text("tie");
        app.session.configure(vni());
        app.session.configure(highlight());
        app.type_text("engs tieengs ");
        assert_eq!(app.finish(), "tiếng tiếng ");

        let mut app = App::new(policy, highlight());
        app.type_text("tie");
        app.session.configure(vni());
        let now_ms = app.now;
        let cmds = app.session.event(SessionEvent::FocusOut);
        app.apply(cmds, None);
        let cmds = app.session.event(SessionEvent::FocusIn {
            app_id: "gedit",
            field_role: 0,
            secure: false,
            terminal: false,
            now_ms,
        });
        app.apply(cmds, None);
        app.type_text(" d9i ");
        assert!(app.finish().ends_with(" đi "));
    }
}

/// Biên: nạp lại ở mọi phím, kể cả khi đang xoá lùi.
#[test]
fn e249_nap_lai_o_moi_phim_ke_ca_xoa_lui() {
    for policy in POLICIES {
        for text in [
            "tieengs\u{8}\u{8}ngs ",
            "dduowcj\u{8}c ",
            "microsoft\u{8}t store ",
        ] {
            let want = typed(policy, text).finish();
            let mut app = App::new(policy, highlight());
            for c in text.chars() {
                app.session.configure(highlight());
                app.key(c);
            }
            assert_eq!(app.finish(), want, "{text:?}");
        }
    }
}

// ---- E250: từ tiếng Anh ----

#[test]
fn e250_tieng_anh_hien_dung_ngay_luc_go() {
    for policy in POLICIES {
        for word in [
            "microsoft",
            "Microsoft",
            "store",
            "customer",
            "password",
            "project",
        ] {
            let mut app = App::new(policy, highlight());
            for (i, c) in word.char_indices() {
                app.key(c);
                if i >= 4 {
                    assert_eq!(app.shown(), word[..=i], "{word}");
                }
            }
            app.type_text(" ");
            assert_eq!(app.finish(), format!("{word} "));
        }
        assert_eq!(
            typed(policy, "microsoft store ").finish(),
            "microsoft store "
        );
    }
}

/// Xoá lùi giữa từ rồi gõ lại vẫn ra đúng từ tiếng Anh.
#[test]
fn e250_xoa_lui_roi_go_lai_van_dung() {
    let word = "microsoft";
    for policy in POLICIES {
        for typed_len in 1..=word.len() {
            for back in 1..=typed_len {
                let text = format!(
                    "{}{}{} ",
                    &word[..typed_len],
                    BACK.to_string().repeat(back),
                    &word[typed_len - back..]
                );
                assert_eq!(typed(policy, &text).finish(), "microsoft ", "{text:?}");
            }
        }
    }
}

/// Âm: tiếng Việt trùng phần đầu một từ tiếng Anh không bị đổi; đã tắt "tự trả tiếng Anh" thì giữ như cũ.
#[test]
fn e250_tieng_viet_khong_bi_dong_toi() {
    for policy in POLICIES {
        for (keys, want) in [
            ("chaof ", "chào "),
            ("hoaf ", "hòa "),
            ("queen ", "quên "),
            ("thoongf ", "thồng "),
            ("cuar ", "của "),
            ("toorng ", "tổng "),
            ("poors ", "pố "),
            ("moons ", "mốn "),
        ] {
            assert_eq!(typed(policy, keys).finish(), want, "{keys:?}");
        }
        let mut app = App::new(
            policy,
            config(r#"{"config_version":1,"auto_restore_english":false}"#),
        );
        app.type_text("micros");
        assert_ne!(app.shown(), "micros");
    }
}

/// Biên: từ đúng luật ghép vần nhưng tiếng Việt không có; đủ 4 chữ mới xét.
#[test]
fn e250_am_tiet_khong_co_that_tra_ve_tieng_anh() {
    for policy in POLICIES {
        for (keys, want) in [
            ("trips ", "trips "),
            ("poems ", "poems "),
            ("dir ", "dỉ "),
            ("cats ", "cát "),
        ] {
            assert_eq!(typed(policy, keys).finish(), want, "{keys:?}");
        }
    }
}

// ---- Dừng gõ và sự kiện xen giữa ----

/// Dừng gõ giữa từ hay sau câu, có tự học, gợi ý chữ và tự sửa câu: mỗi timer nổ tối đa một lần, sau đó im hẳn và chữ
/// đứng yên.
#[test]
fn dung_go_lau_thi_im_han() {
    for policy in POLICIES {
        for cfg in [highlight, autocorrect] {
            for text in [
                "tooi ddi ddi hojc ",
                "tooi ddi ddi hoj",
                "hom nay toi di ha nooij choi ",
                "cam own banj ddax quan taam, chuc",
                "microsoft store tair veef",
                "xin chafo :smi",
            ] {
                let mut app = App::new(policy, cfg());
                app.type_text(text);
                assert!(app.wait_until(app.now + 10_000) <= 2, "{text:?}");
                let (doc, preedit, visible) = (app.doc.clone(), app.preedit.clone(), app.visible);
                // Khay nạp lại cấu hình vừa học, các lượt kiểm định kỳ vẫn chạy.
                for _ in 0..50 {
                    app.session.configure(cfg());
                    app.now += 1_000;
                    let mut out = Commands::new();
                    app.session.poll_idle_into(2_000, app.now, &mut out);
                    app.apply(out, None);
                    app.wait_until(app.now);
                }
                assert_eq!((app.doc, app.preedit), (doc, preedit), "{text:?}");
                assert_eq!(
                    app.visible, visible,
                    "vẫn còn lệnh vẽ lúc dừng gõ: {text:?}"
                );
            }
        }
    }
}

const WORDS: &[&str] = &[
    "tooi",
    "ddi",
    "hocj",
    "truwowngf",
    "nguowif",
    "Vieetj",
    "Nam",
    "hello",
    "windows",
    "github",
    "dduwowcj",
    "ddax",
    "quaan",
    "gif",
    "ANH",
    "chaof",
    "2024",
    "a@b.com",
    "x86",
    "http://a.vn",
    "class",
    "test",
    "user",
    "nghieeng",
    "quyeetj",
    "uwowngs",
    "hoaf",
    "tieengs",
    "result",
    "gox",
    "w",
    "tw",
    "aaa",
    "ddd",
    "asz",
    "[",
    "::",
    ":)",
    "microsoft",
    "store",
    "hanoi",
];
const ENDS: &[char] = &[' ', ' ', ' ', ' ', ',', '.', ENTER, '-', '?', '/', '('];

/// Hàng trăm câu ngẫu nhiên, chen cấu hình nạp lại, phím nhả lạ, đo chữ trước con trỏ và lượt kiểm lúc rảnh: chữ ra phải
/// y như không có gì chen vào.
#[test]
fn su_kien_xen_giua_khong_doi_chu() {
    for seed in 0..300 {
        let mut rng = Rng(seed);
        let mut keys = String::new();
        for _ in 0..=rng.below(7) {
            keys.push_str(WORDS[rng.below(WORDS.len())]);
            if rng.below(4) == 0 {
                keys.push(BACK);
            }
            keys.push(ENDS[rng.below(ENDS.len())]);
        }
        for policy in POLICIES {
            let want = typed(policy, &keys).finish();
            let mut app = App::new(policy, highlight());
            for c in keys.chars() {
                for _ in 0..rng.below(3) {
                    let now_ms = app.now;
                    let before = app.doc.clone();
                    let cmds = match rng.below(5) {
                        0 => app.session.event(SessionEvent::KeyUp {
                            vk: 0x41 + u32::try_from(rng.below(26)).unwrap(),
                            mods: 0,
                            now_ms,
                        }),
                        1 => app
                            .session
                            .event(SessionEvent::Surrounding { before: &before }),
                        2 => {
                            app.session.configure(highlight());
                            continue;
                        }
                        3 => {
                            let mut out = Commands::new();
                            app.session.poll_idle_into(500, now_ms, &mut out);
                            out
                        }
                        _ => app.session.event(SessionEvent::Timer {
                            id: TIMER_IDLE,
                            now_ms,
                        }),
                    };
                    app.apply(cmds, None);
                }
                app.key(c);
            }
            assert_eq!(app.finish(), want, "seed {seed}, phím {keys:?}");
        }
    }
}
