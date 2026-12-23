// SPDX-License-Identifier: GPL-3.0-or-later
//! E222: tự học lưu từ mới (khoảng mỗi 20 chữ) làm khay ghi `config.json`, bộ gõ nạp lại cấu hình ngay giữa câu. Nạp lại
//! không được làm bộ gõ quên câu đang gõ: quên thì bảng Trợ lý không hiện và chữ đầu dòng không tự viết hoa.
//! G8: chỉ câu corpus cố định.

use textvn_session::assist::TIMER_IDLE;
use textvn_session::compose::ComposePolicy;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

const POLICIES: [ComposePolicy; 2] = [ComposePolicy::TSF, ComposePolicy::LINUX];
const BASE: &str = r#"{"config_version":1,"assist":{"mode":"highlight"}}"#;
const LEARNED: &str = r#"{"config_version":1,"assist":{"mode":"highlight"},
    "style_profile":{"words":[["phở bò",3]]}}"#;
const VNI_FONT: &str =
    r#"{"config_version":1,"assist":{"mode":"highlight"},"output_charset":"vni_windows"}"#;

fn config(json: &str) -> textvn_config::Config {
    textvn_config::parse_config(json).unwrap()
}

fn session(policy: ComposePolicy) -> Session {
    Session::with_config(Caps::none(), policy, config(BASE))
}

/// Gõ `text`, trả chữ session chốt hoặc đang soạn ở phím cuối.
fn typed(s: &mut Session, text: &str) -> String {
    let mut last = String::new();
    for (i, c) in text.chars().enumerate() {
        let (vk, ch) = match c {
            ' ' => (0x20, 0x20),
            '\n' => (0x0D, 0x0D),
            _ => (c.to_ascii_uppercase() as u32, c as u32),
        };
        let now_ms = 10 + i as u64 * 40;
        for cmd in s
            .event(SessionEvent::KeyDown {
                vk,
                ch,
                mods: 0,
                now_ms,
            })
            .into_vec()
        {
            if let SessionCommand::SetPreedit { text, .. } = cmd {
                last = text;
            }
        }
        let _ = s.event(SessionEvent::KeyUp {
            vk,
            mods: 0,
            now_ms: now_ms + 5,
        });
    }
    last
}

fn panel_shows(s: &mut Session) -> bool {
    s.event(SessionEvent::Timer {
        id: TIMER_IDLE,
        now_ms: 9_000,
    })
    .into_vec()
    .iter()
    .any(|c| matches!(c, SessionCommand::AssistShow { .. }))
}

#[test]
fn e222_nap_lai_giua_cau_bang_tro_ly_van_hien() {
    for p in POLICIES {
        for json in [BASE, LEARNED] {
            let mut s = session(p);
            let _ = typed(&mut s, "tooi tooi ");
            s.configure(config(json));
            let _ = typed(&mut s, "ddi hojc");
            assert!(panel_shows(&mut s), "{p:?} {json}");
        }
    }
}

#[test]
fn e222_nap_lai_sau_enter_chu_dau_dong_van_viet_hoa() {
    for p in POLICIES {
        let mut s = session(p);
        let _ = typed(&mut s, "chaof banj\n");
        s.configure(config(LEARNED));
        assert_eq!(typed(&mut s, "hocj"), "Học", "{p:?}");
    }
}

/// Âm: câu sạch vẫn không báo lỗi, giữa dòng vẫn không tự viết hoa.
#[test]
fn e222_am_nap_lai_khong_tao_loi_hay_chu_hoa_moi() {
    for p in POLICIES {
        let mut s = session(p);
        let _ = typed(&mut s, "Tooi ddi ");
        s.configure(config(LEARNED));
        assert_eq!(typed(&mut s, "hocj"), "học", "{p:?}");
        assert!(!panel_shows(&mut s), "{p:?}");
    }
}

/// Biên: đổi bảng mã đầu ra làm độ dài chữ đã gõ khác đi; nạp lại giữa từ thì đuôi văn bản không còn đủ. Cả hai phải quên
/// câu cũ, nếu không bản sửa xoá nhầm chữ.
#[test]
fn e222_bien_doi_bang_ma_hoac_giua_tu_thi_quen_cau_cu() {
    for p in POLICIES {
        let mut s = session(p);
        let _ = typed(&mut s, "tooi tooi ddi hojc ");
        s.configure(config(VNI_FONT));
        assert!(!panel_shows(&mut s), "đổi bảng mã {p:?}");

        let mut s = session(p);
        let _ = typed(&mut s, "tooi tooi ddi hojc");
        s.configure(config(LEARNED));
        assert!(!panel_shows(&mut s), "giữa từ {p:?}");
    }
}
