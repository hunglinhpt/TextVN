// SPDX-License-Identifier: GPL-3.0-or-later
//! E212/E213: bảng Trợ lý khi người dùng dừng NGAY SAU chữ cuối (chưa gõ dấu cách — từ cuối còn đang soạn) phải hiện;
//! chọn gợi ý / "Sửa tất cả" lúc đó chốt từ trước rồi sửa ở timer (R2-135/R2-165). Phím "trơ" (âm lượng, Fn, F13+)
//! không đóng bảng sống. G8: chỉ câu corpus cố định.

use textvn_session::assist::{
    overlay_action_for, OverlayAction, PopupKind, CTRL_SPACE_FIX_DEFER_MS, TIMER_AUTOFIX,
    TIMER_IDLE,
};
use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{AssistAction, AssistItem, Caps, Session, SessionCommand, SessionEvent};

const TYPED: &str = "tooi tooi ddi hojc";
const DOC: &str = "tôi tôi đi học";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Os {
    Tsf,
    Linux,
    Imk,
}
const ALL: [Os; 3] = [Os::Tsf, Os::Linux, Os::Imk];

fn session(os: Os) -> Session {
    let cfg = textvn_config::parse_config(
        r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"highlight"}}"#,
    )
    .unwrap();
    let opts = options_from_config(cfg.clone());
    let mut s = match os {
        Os::Imk => Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit),
        Os::Tsf => Session::with_engine(Caps::none(), ComposePolicy::TSF, opts),
        Os::Linux => Session::with_engine(Caps::none(), ComposePolicy::LINUX, opts),
    };
    s.host_mut()
        .unwrap()
        .set_assist_settings(cfg.assist.clone());
    s
}

fn typed(s: &mut Session, text: &str) {
    for (i, c) in text.chars().enumerate() {
        let vk = if c == ' ' {
            0x20
        } else {
            c.to_ascii_uppercase() as u32
        };
        let now_ms = 10 + i as u64 * 40;
        let _ = s.event(SessionEvent::KeyDown {
            vk,
            ch: c as u32,
            mods: 0,
            now_ms,
        });
        let _ = s.event(SessionEvent::KeyUp {
            vk,
            mods: 0,
            now_ms: now_ms + 5,
        });
    }
}

fn timer(s: &mut Session, id: textvn_session::TimerId, now_ms: u64) -> Vec<SessionCommand> {
    s.event(SessionEvent::Timer { id, now_ms }).into_vec()
}

fn show(cmds: &[SessionCommand]) -> Option<Vec<AssistItem>> {
    cmds.iter().find_map(|c| match c {
        SessionCommand::AssistShow { items, .. } => Some(items.clone()),
        _ => None,
    })
}

fn act(s: &mut Session, action: AssistAction) -> Vec<SessionCommand> {
    s.event(SessionEvent::AssistAction {
        action,
        now_ms: 3_500,
    })
    .into_vec()
}

fn commits(c: &[SessionCommand]) -> Vec<String> {
    c.iter()
        .filter_map(|c| match c {
            SessionCommand::Commit { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn deletes(c: &[SessionCommand]) -> bool {
    c.iter()
        .any(|c| matches!(c, SessionCommand::DeleteBefore { .. }))
}

#[test]
fn e212_duong_dung_ngay_sau_chu_cuoi_bang_van_hien() {
    for os in ALL {
        let mut s = session(os);
        typed(&mut s, TYPED);
        assert!(show(&timer(&mut s, TIMER_IDLE, 3_000)).is_some(), "{os:?}");
    }
}

#[test]
fn e212_am_cau_sach_hoac_qua_ngan_khong_hien() {
    for os in ALL {
        for t in ["Tooi ddi hojc", "Tooi tooi", "Phats"] {
            let mut s = session(os);
            typed(&mut s, t);
            assert!(
                show(&timer(&mut s, TIMER_IDLE, 3_000)).is_none(),
                "{os:?} {t}"
            );
        }
    }
}

/// Biên: đang gõ dở một từ (chưa thành tiếng) mà dừng nghĩ ⇒ không báo lỗi trên chính từ dở.
#[test]
fn e212_bien_tu_dang_go_do_khong_bi_bao_loi() {
    for os in ALL {
        for t in [
            "Tooi ddi ngh",
            "Tooi ddi tr",
            "Tooi ddi hoj",
            "Tooi ddi hocj nguw",
        ] {
            let mut s = session(os);
            typed(&mut s, t);
            let c = timer(&mut s, TIMER_IDLE, 3_000);
            assert!(show(&c).is_none(), "{os:?} {t}: {c:?}");
        }
    }
}

#[test]
fn e212_chon_muc_va_sua_tat_ca_khi_dang_soan_chot_tu_roi_sua() {
    for os in ALL {
        for all in [false, true] {
            let label = format!("{os:?} all={all}");
            let mut s = session(os);
            typed(&mut s, TYPED);
            let items = show(&timer(&mut s, TIMER_IDLE, 3_000)).expect("bảng");
            let dup = items
                .iter()
                .position(|i| i.kind == textvn_assist::IssueKind::DuplicateWord)
                .expect("lặp từ");
            // Alt được nhấn trước (Alt+1) không làm mất bảng / từ đang soạn. macOS không gửi phím modifier vào
            // session (`flagsChanged` xử lý riêng).
            if os != Os::Imk {
                let alt = s
                    .event(SessionEvent::KeyDown {
                        vk: 0x12,
                        ch: 0,
                        mods: 0x4,
                        now_ms: 3_400,
                    })
                    .into_vec();
                assert!(!alt.contains(&SessionCommand::AssistHide), "{label}");
            }
            let c = act(
                &mut s,
                if all {
                    AssistAction::FixAll
                } else {
                    AssistAction::Select { index: dup as u16 }
                },
            );
            assert_eq!(commits(&c), vec!["học".to_string()], "{label}: {c:?}");
            assert!(!deletes(&c), "{label}: không xoá trong lượt chốt: {c:?}");
            assert!(
                c.contains(&SessionCommand::TimerStart {
                    id: TIMER_AUTOFIX,
                    ms: CTRL_SPACE_FIX_DEFER_MS
                }),
                "{label}: {c:?}"
            );
            let _ = s.event(SessionEvent::KeyUp {
                vk: 0x12,
                mods: 0,
                now_ms: 3_510,
            });
            let _ = s.event(SessionEvent::Surrounding { before: DOC });
            let t = timer(&mut s, TIMER_AUTOFIX, 3_600);
            assert!(deletes(&t), "{label}: {t:?}");
            assert!(
                commits(&t)
                    .iter()
                    .any(|x| x.ends_with("đi học") && !x.contains("tôi tôi")),
                "{label}: {t:?}"
            );
        }
    }
}

/// Âm: chữ trước caret đã khác (người dùng bấm chỗ khác) ⇒ không xoá gì (D12).
#[test]
fn e212_am_chu_truoc_caret_da_doi_khong_sua() {
    for os in ALL {
        let mut s = session(os);
        typed(&mut s, TYPED);
        let _ = timer(&mut s, TIMER_IDLE, 3_000);
        let _ = act(&mut s, AssistAction::FixAll);
        let _ = s.event(SessionEvent::Surrounding {
            before: "chỗ khác hẳn",
        });
        assert!(!deletes(&timer(&mut s, TIMER_AUTOFIX, 3_600)), "{os:?}");
    }
}

/// "Sửa tất cả" sau dấu cách (đã chốt) áp ngay; không có bảng ⇒ không làm gì.
#[test]
fn e213_sua_tat_ca_khi_da_chot_ap_ngay() {
    for os in ALL {
        let mut s = session(os);
        assert!(act(&mut s, AssistAction::FixAll).is_empty(), "{os:?}");
        typed(&mut s, "tooi tooi ddi hojc ");
        assert!(show(&timer(&mut s, TIMER_IDLE, 3_000)).is_some());
        let _ = s.event(SessionEvent::Surrounding {
            before: "tôi tôi đi học ",
        });
        let c = act(&mut s, AssistAction::FixAll);
        assert!(deletes(&c), "{os:?}: {c:?}");
        assert!(commits(&c).iter().any(|x| !x.contains("tôi tôi")), "{c:?}");
    }
}

#[test]
fn e214_phim_tro_giu_bang_song_phim_dieu_huong_dong() {
    // Âm lượng/media, F13..F24, VK phần cứng 0xFF (Fn laptop), 0xE8 (phím che của phần mềm chạy nền).
    for vk in [
        0xAD, 0xAE, 0xAF, 0xB0, 0xB3, 0xB7, 0x7C, 0x7E, 0x87, 0xFF, 0xE8,
    ] {
        assert_eq!(
            overlay_action_for(vk, 0, PopupKind::Live),
            OverlayAction::Keep,
            "{vk:#x}"
        );
    }
    // Biên: F12 (0x7B), mũi tên, Enter, Tab vẫn đóng; Esc vẫn là Close.
    for vk in [0x7B, 0x25, 0x26, 0x0D, 0x09] {
        assert_eq!(
            overlay_action_for(vk, 0, PopupKind::Live),
            OverlayAction::Dismiss,
            "{vk:#x}"
        );
    }
    assert_eq!(
        overlay_action_for(0x1B, 0, PopupKind::Live),
        OverlayAction::Close
    );
}

/// Ctrl+Shift+G gọi bảng chọn-sửa (kể cả đang soạn) và huỷ timer dừng gõ cũ; câu sạch ⇒ không hiện.
#[test]
fn e216_goi_lai_bang_bang_phim() {
    for os in ALL {
        for t in [TYPED, "tooi tooi ddi hojc "] {
            let mut s = session(os);
            typed(&mut s, t);
            let c = act(&mut s, AssistAction::Recall);
            assert!(show(&c).is_some(), "{os:?} {t:?}: {c:?}");
            assert!(
                c.contains(&SessionCommand::TimerCancel { id: TIMER_IDLE }),
                "{os:?}: {c:?}"
            );
        }
        let mut s = session(os);
        typed(&mut s, "Tooi ddi hojc");
        assert!(show(&act(&mut s, AssistAction::Recall)).is_none(), "{os:?}");
    }
}

/// E216: Ctrl+Shift+G do adapter giao thẳng (session không thấy phím G) ⇒ nhả Ctrl+Shift sau đó KHÔNG được đổi
/// Việt/Anh; đối chứng: Ctrl+Shift nhấn-thả riêng vẫn đổi.
#[test]
fn e216_nha_ctrl_shift_sau_goi_bang_khong_doi_che_do() {
    for recall in [true, false] {
        let mut s = session(Os::Tsf);
        typed(&mut s, TYPED);
        let vi = s.vi_on();
        for (vk, mods) in [(0x11, 0), (0x10, textvn_session::toggle::MOD_CTRL)] {
            let _ = s.event(SessionEvent::KeyDown {
                vk,
                ch: 0,
                mods,
                now_ms: 3_000,
            });
        }
        if recall {
            assert!(show(&act(&mut s, AssistAction::Recall)).is_some());
        }
        for vk in [0x10, 0x11] {
            let _ = s.event(SessionEvent::KeyUp {
                vk,
                mods: 0,
                now_ms: 3_600,
            });
        }
        assert_eq!(s.vi_on() == vi, recall, "recall={recall}");
    }
}
