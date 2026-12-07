// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-6f (QA-PNB): bảng gợi ý emoji khi gõ `:` có thêm dòng CUỐI "Mở bảng emoji đầy đủ" (glyph 🔍, shortcode rỗng)
//! để người dùng có nhiều lựa chọn hơn. MỘT luật ở session cho 3 OS (TSF, Linux, IMK).
//! Dương: bảng luôn có dòng cuối; click / ↓…Enter / Tab vào dòng đó ⇒ `EmojiOpenBrowser` + xoá `:query` + đóng bảng, KHÔNG chèn gì.
//! Âm: chọn emoji thật không mở bảng đầy đủ; Esc không mở; không học / không MRU / không Dream RSI khi mở; không có gợi ý ⇒ không có dòng.
//! Biên: tối đa 9 dòng (8 emoji + dòng mở); chỉ số ngoài bảng không làm gì; gõ tiếp sau khi mở vẫn hoạt động bình thường.

use textvn_session::compose::ComposePolicy;
use textvn_session::emoji::{is_more_row, INLINE_EMOJI_MAX, INLINE_MAX, INLINE_MORE_GLYPH};
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

#[derive(Clone, Copy, Debug)]
enum Os {
    Tsf,
    Linux,
    Imk,
}
const ALL: [Os; 3] = [Os::Tsf, Os::Linux, Os::Imk];

fn session(os: Os) -> Session {
    let cfg =
        textvn_config::parse_config(r#"{"config_version":1,"suggest":{"emoji_inline":true}}"#)
            .expect("config hợp lệ");
    let opts = options_from_config(cfg.clone());
    let mut s = match os {
        Os::Tsf => Session::with_engine(Caps::none(), ComposePolicy::TSF, opts),
        Os::Linux => Session::with_engine(Caps::none(), ComposePolicy::LINUX, opts),
        Os::Imk => Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit),
    };
    s.configure(cfg);
    s
}

fn key_vk(s: &mut Session, vk: u32, ch: char, now_ms: u64) -> Vec<SessionCommand> {
    let out = s.event(SessionEvent::KeyDown {
        vk,
        ch: ch as u32,
        mods: 0,
        now_ms,
    });
    let _ = s.event(SessionEvent::KeyUp {
        vk,
        mods: 0,
        now_ms: now_ms + 5,
    });
    out.as_slice().to_vec()
}

/// Gõ chuỗi, trả (mọi lệnh, mốc thời gian cuối).
fn type_str(s: &mut Session, text: &str, mut now: u64) -> (Vec<SessionCommand>, u64) {
    let mut all = Vec::new();
    for c in text.chars() {
        now += 50;
        let vk = if c == ' ' {
            0x20
        } else {
            c.to_ascii_uppercase() as u32
        };
        all.extend(key_vk(s, vk, c, now));
    }
    (all, now)
}

fn last_show(cmds: &[SessionCommand]) -> Option<(Vec<(&'static str, &'static str)>, u8)> {
    cmds.iter().rev().find_map(|c| match c {
        SessionCommand::EmojiInlineShow { items, selected } => Some((items.clone(), *selected)),
        _ => None,
    })
}
fn has(cmds: &[SessionCommand], f: impl Fn(&SessionCommand) -> bool) -> bool {
    cmds.iter().any(f)
}
fn opens(cmds: &[SessionCommand]) -> usize {
    cmds.iter()
        .filter(|c| matches!(c, SessionCommand::EmojiOpenBrowser))
        .count()
}
fn commits(cmds: &[SessionCommand]) -> bool {
    has(cmds, |c| matches!(c, SessionCommand::Commit { .. }))
}
fn deleted(cmds: &[SessionCommand]) -> u32 {
    cmds.iter()
        .map(|c| match c {
            SessionCommand::DeleteBefore { chars } => u32::from(*chars),
            _ => 0,
        })
        .sum()
}
fn hidden(cmds: &[SessionCommand]) -> bool {
    has(cmds, |c| matches!(c, SessionCommand::EmojiInlineHide))
}

/// Dương: bảng luôn kết thúc bằng dòng "Mở bảng emoji đầy đủ"; dòng thật không bao giờ có shortcode rỗng.
#[test]
fn duong_bang_co_dong_cuoi_mo_bang_day_du_3_os() {
    for os in ALL {
        for q in ["vui :", "vui :fi", "ok :smile"] {
            let mut s = session(os);
            let (cmds, _) = type_str(&mut s, q, 1_000);
            let (items, _) =
                last_show(&cmds).unwrap_or_else(|| panic!("{os:?} {q:?}: phải có Show"));
            let (g, sc) = *items.last().unwrap();
            assert_eq!((g, sc), (INLINE_MORE_GLYPH, ""), "{os:?} {q:?}: dòng cuối");
            assert!(is_more_row(g, sc));
            let real = &items[..items.len() - 1];
            assert!(!real.is_empty(), "{os:?} {q:?}");
            assert!(
                real.iter().all(|(g, sc)| !is_more_row(g, sc)),
                "{os:?} {q:?}: chỉ dòng cuối mới là dòng mở bảng"
            );
        }
    }
}

/// Dương: click vào dòng cuối ⇒ mở bảng đầy đủ, xoá `:query`, đóng bảng, không chèn emoji.
#[test]
fn duong_click_dong_mo_bang_day_du() {
    for os in ALL {
        let mut s = session(os);
        let (cmds, now) = type_str(&mut s, "vui :fi", 1_000);
        let (items, _) = last_show(&cmds).unwrap();
        let more = items.len() as u32 - 1;
        let cmds = s
            .event(SessionEvent::EmojiAccept {
                idx: more,
                now_ms: now + 20,
            })
            .as_slice()
            .to_vec();
        assert_eq!(opens(&cmds), 1, "{os:?}: đúng một lệnh mở: {cmds:?}");
        assert!(hidden(&cmds), "{os:?}: phải đóng bảng");
        assert!(!commits(&cmds), "{os:?}: không chèn emoji: {cmds:?}");
        assert!(
            deleted(&cmds) <= 3,
            "{os:?}: chỉ xoá tối đa `:fi`: {cmds:?}"
        );
        assert_eq!(s.emoji_picker_query(), None, "{os:?}: picker phải đóng");
    }
}

/// Dương: bàn phím — ↑ từ mục 0 quay về dòng cuối, Enter (đã điều hướng) ⇒ mở bảng đầy đủ + nuốt phím.
#[test]
fn duong_phim_len_enter_va_tab_mo_bang_day_du() {
    for os in ALL {
        for accept_vk in [0x0Du32, 0x09] {
            let mut s = session(os);
            let (cmds, now) = type_str(&mut s, "vui :fi", 1_000);
            let (items, sel) = last_show(&cmds).unwrap();
            assert_eq!(sel, 0);
            let up = key_vk(&mut s, 0x26, '\0', now + 50); // ↑: 0 ⇒ cuối
            let (_, sel2) =
                last_show(&up).unwrap_or_else(|| panic!("{os:?}: ↑ phải cập nhật bảng"));
            assert_eq!(sel2 as usize, items.len() - 1, "{os:?}: ↑ về dòng cuối");
            let cmds = key_vk(&mut s, accept_vk, '\0', now + 100);
            assert_eq!(opens(&cmds), 1, "{os:?} vk {accept_vk:#x}: {cmds:?}");
            assert!(
                has(&cmds, |c| matches!(c, SessionCommand::EatKey)),
                "{os:?}"
            );
            assert!(!commits(&cmds), "{os:?}: không chèn emoji");
            assert!(hidden(&cmds), "{os:?}");
        }
    }
}

/// Âm: chọn emoji thật (kể cả mục cuối thật) KHÔNG mở bảng đầy đủ và vẫn chèn đúng glyph.
#[test]
fn am_chon_emoji_that_khong_mo_bang_day_du() {
    for os in ALL {
        let mut s = session(os);
        let (cmds, now) = type_str(&mut s, "vui :fi", 1_000);
        let (items, _) = last_show(&cmds).unwrap();
        let last_real = items.len() as u32 - 2;
        let cmds = s
            .event(SessionEvent::EmojiAccept {
                idx: last_real,
                now_ms: now + 20,
            })
            .as_slice()
            .to_vec();
        assert_eq!(opens(&cmds), 0, "{os:?}");
        assert!(commits(&cmds), "{os:?}: vẫn chèn glyph");
    }
}

/// Âm: Esc đóng bảng không mở bảng đầy đủ; không có gợi ý (`:zzzzq`) thì không có bảng, cũng không có dòng mở.
#[test]
fn am_esc_va_khong_co_goi_y_khong_mo() {
    for os in ALL {
        let mut s = session(os);
        let (_, now) = type_str(&mut s, "vui :fi", 1_000);
        let esc = key_vk(&mut s, 0x1B, '\0', now + 50);
        assert_eq!(opens(&esc), 0, "{os:?}: Esc không mở");
        assert!(hidden(&esc), "{os:?}");

        let mut s = session(os);
        let (cmds, _) = type_str(&mut s, "vui :zzzzq", 1_000);
        let shown_last = cmds.iter().rev().find_map(|c| match c {
            SessionCommand::EmojiInlineShow { items, .. } => Some(items.len()),
            SessionCommand::EmojiInlineHide => Some(0),
            _ => None,
        });
        assert_ne!(
            shown_last.filter(|n| *n > 0).map(|n| n - 1),
            Some(0),
            "{os:?}: bảng chỉ có mỗi dòng mở là sai (phải ẩn hẳn khi không có emoji)"
        );
    }
}

/// Âm (G19): mở bảng đầy đủ không phải một lần nhận gợi ý — không ghi MRU/Dream RSI.
#[test]
fn am_mo_bang_day_du_khong_tinh_dream_rsi() {
    for os in ALL {
        let mut s = session(os);
        let (cmds, now) = type_str(&mut s, "vui :fi", 1_000);
        let (items, _) = last_show(&cmds).unwrap();
        let before = s.host_mut().unwrap().engine().dream_rsi_snapshot();
        let _ = s.event(SessionEvent::EmojiAccept {
            idx: items.len() as u32 - 1,
            now_ms: now + 20,
        });
        let after = s.host_mut().unwrap().engine().dream_rsi_snapshot();
        assert_eq!(before.accepts, after.accepts, "{os:?}: accepts");
        assert_eq!(before.chars_saved, after.chars_saved, "{os:?}: chars_saved");
    }
}

/// Biên: bảng tối đa 9 dòng = 8 emoji + dòng mở (query rỗng cho nhiều mục nhất); chỉ số ngoài bảng không làm gì.
#[test]
fn bien_toi_da_9_dong_va_chi_so_ngoai_bang() {
    assert_eq!(INLINE_MAX, 9);
    assert_eq!(INLINE_EMOJI_MAX, 8);
    for os in ALL {
        let mut s = session(os);
        let (cmds, now) = type_str(&mut s, "vui :", 1_000);
        let (items, _) = last_show(&cmds).unwrap();
        assert!(items.len() <= INLINE_MAX, "{os:?}: {} dòng", items.len());
        let out = s
            .event(SessionEvent::EmojiAccept {
                idx: items.len() as u32, // ngay sau dòng cuối
                now_ms: now + 20,
            })
            .as_slice()
            .to_vec();
        assert_eq!(opens(&out), 0, "{os:?}");
        assert!(!commits(&out), "{os:?}");
        assert!(!hidden(&out), "{os:?}: click lệch không đóng bảng");
    }
}

/// Biên: sau khi mở bảng đầy đủ, gõ tiếp bình thường (phím không bị nuốt, bảng `:` mới hiện lại được).
#[test]
fn bien_go_tiep_sau_khi_mo_van_binh_thuong() {
    for os in ALL {
        let mut s = session(os);
        let (cmds, now) = type_str(&mut s, "vui :fi", 1_000);
        let (items, _) = last_show(&cmds).unwrap();
        let _ = s.event(SessionEvent::EmojiAccept {
            idx: items.len() as u32 - 1,
            now_ms: now + 20,
        });
        let (cmds, _) = type_str(&mut s, " :fi", now + 100);
        let (items2, _) =
            last_show(&cmds).unwrap_or_else(|| panic!("{os:?}: `:` mới phải hiện bảng"));
        assert!(is_more_row(
            items2.last().unwrap().0,
            items2.last().unwrap().1
        ));
    }
}

/// Biên: dòng mở dùng glyph 🔍 trùng emoji 🔍 thật (`:glass:`) — đang chọn dòng mở mà gõ tiếp thì vẫn ở dòng mở
/// (giữ mục theo cặp glyph+shortcode, không nhảy sang 🔍 thật).
#[test]
fn bien_dang_chon_dong_mo_gap_emoji_trung_glyph_van_giu_dong_mo() {
    for os in ALL {
        let mut s = session(os);
        let (_, now) = type_str(&mut s, "vui :", 1_000);
        let up = key_vk(&mut s, 0x26, '\0', now + 50); // ↑ ⇒ dòng cuối (dòng mở)
        let (items, sel) = last_show(&up).unwrap();
        assert_eq!(sel as usize, items.len() - 1, "{os:?}");
        let (cmds, _) = type_str(&mut s, "glass", now + 100);
        let (items, sel) = last_show(&cmds).unwrap_or_else(|| panic!("{os:?}: phải còn bảng"));
        assert!(
            items
                .iter()
                .any(|(g, sc)| *g == INLINE_MORE_GLYPH && !sc.is_empty()),
            "{os:?}: `:glass` phải có emoji 🔍 thật: {items:?}"
        );
        assert_eq!(sel as usize, items.len() - 1, "{os:?}: vẫn ở dòng mở");
    }
}
