// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-106 (E147): click chuột chọn một mục trên bảng emoji inline (`SessionEvent::EmojiAccept`)
//! phải chèn ĐÚNG mục đang hiện và phát `EmojiInlineHide` — bản 0.2.105 chỉ đổi trạng thái trong
//! session mà không báo adapter nên bảng treo trên màn hình sau khi chọn. Chạy với TSF, LINUX, IMK.
//!
//! Dương: `vui :fi` ⇒ click mục 0 ⇒ Hide + Commit đúng glyph mục 0 của lần Show cuối; click mục
//! cuối ⇒ glyph mục cuối; gõ nhanh `:smile` ⇒ lần Show cuối khớp đúng danh sách của query đầy đủ.
//! Âm: không có bảng (`abc `) ⇒ không Hide, không Commit; sau click, phím kế không làm bảng hiện lại.
//! Biên: chỉ số ngoài bảng (99) ⇒ không Hide, không Commit, bảng vẫn hiện (↓ vẫn bị nuốt).

use textvn_session::compose::ComposePolicy;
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
const CFG_ON: &str = r#"{"config_version":1,"suggest":{"emoji_inline":true}}"#;

fn session(os: Os) -> Session {
    let cfg = textvn_config::parse_config(CFG_ON).expect("config hợp lệ");
    let opts = options_from_config(cfg.clone());
    let mut s = match os {
        Os::Tsf => Session::with_engine(Caps::none(), ComposePolicy::TSF, opts),
        Os::Linux => Session::with_engine(Caps::none(), ComposePolicy::LINUX, opts),
        Os::Imk => Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit),
    };
    s.configure(cfg);
    s
}

fn key(s: &mut Session, vk: u32, ch: u32, now_ms: u64) -> Vec<SessionCommand> {
    let out = s.event(SessionEvent::KeyDown {
        vk,
        ch,
        mods: 0,
        now_ms,
    });
    let _ = s.event(SessionEvent::KeyUp {
        vk,
        mods: 0,
        now_ms: now_ms + 1,
    });
    out.as_slice().to_vec()
}

fn ch_key(s: &mut Session, c: char, now_ms: u64) -> Vec<SessionCommand> {
    let vk = if c == ' ' {
        0x20
    } else {
        c.to_ascii_uppercase() as u32
    };
    key(s, vk, c as u32, now_ms)
}

/// Gõ chuỗi, gom MỌI lệnh; trả (lệnh, mốc thời gian cuối). Khoảng cách 5 ms = gõ rất nhanh.
fn type_fast(s: &mut Session, text: &str, mut now: u64) -> (Vec<SessionCommand>, u64) {
    let mut all = Vec::new();
    for c in text.chars() {
        now += 5;
        all.extend(ch_key(s, c, now));
    }
    (all, now)
}

fn last_show(cmds: &[SessionCommand]) -> Option<Vec<(&'static str, &'static str)>> {
    cmds.iter().rev().find_map(|c| match c {
        SessionCommand::EmojiInlineShow { items, .. } => Some(items.clone()),
        _ => None,
    })
}

fn has_hide(cmds: &[SessionCommand]) -> bool {
    cmds.iter()
        .any(|c| matches!(c, SessionCommand::EmojiInlineHide))
}

fn has_show(cmds: &[SessionCommand]) -> bool {
    cmds.iter()
        .any(|c| matches!(c, SessionCommand::EmojiInlineShow { .. }))
}

fn commit_of(cmds: &[SessionCommand]) -> Option<String> {
    cmds.iter().find_map(|c| match c {
        SessionCommand::Commit { text } => Some(text.clone()),
        _ => None,
    })
}

fn click(s: &mut Session, idx: u32, now_ms: u64) -> Vec<SessionCommand> {
    s.event(SessionEvent::EmojiAccept { idx, now_ms })
        .as_slice()
        .to_vec()
}

#[test]
fn duong_click_muc_dau_an_bang_va_chen_dung_glyph_3_os() {
    for os in ALL {
        let mut s = session(os);
        let (cmds, now) = type_fast(&mut s, "vui :fi", 1_000);
        let items = last_show(&cmds).unwrap_or_else(|| panic!("{os:?}: phải có Show"));
        let cmds = click(&mut s, 0, now + 20);
        assert!(
            has_hide(&cmds),
            "{os:?}: click chọn phải phát EmojiInlineHide: {cmds:?}"
        );
        assert_eq!(
            commit_of(&cmds).as_deref(),
            Some(items[0].0),
            "{os:?}: phải chèn đúng glyph mục đang hiện"
        );
        assert_eq!(s.emoji_picker_query(), None, "{os:?}: picker phải đóng");
    }
}

#[test]
fn duong_click_muc_cuoi_chen_glyph_muc_cuoi() {
    for os in ALL {
        let mut s = session(os);
        let (cmds, now) = type_fast(&mut s, "vui :", 1_000);
        let items = last_show(&cmds).unwrap_or_else(|| panic!("{os:?}: phải có Show"));
        // EMOJI-6f: dòng cuối của bảng là "Mở bảng emoji đầy đủ" — emoji thật cuối là dòng áp chót.
        let last = items.len() - 2;
        let cmds = click(&mut s, last as u32, now + 20);
        assert!(has_hide(&cmds), "{os:?}");
        assert_eq!(commit_of(&cmds).as_deref(), Some(items[last].0), "{os:?}");
    }
}

#[test]
fn duong_go_nhanh_show_cuoi_khop_query_day_du() {
    for os in ALL {
        let mut s = session(os);
        let (cmds, _) = type_fast(&mut s, "ok :smile", 1_000);
        let shown = last_show(&cmds).unwrap_or_else(|| panic!("{os:?}: phải có Show"));
        assert_eq!(s.emoji_picker_query().as_deref(), Some("smile"), "{os:?}");
        let mut want = s.emoji_picker_suggestions(textvn_session::emoji::INLINE_EMOJI_MAX);
        want.push((textvn_session::emoji::INLINE_MORE_GLYPH, "")); // EMOJI-6f
        assert_eq!(
            shown, want,
            "{os:?}: bảng phải phản ánh ĐỦ query vừa gõ, không dừng ở query cũ"
        );
    }
}

#[test]
fn am_khong_co_bang_thi_click_khong_an_khong_chen() {
    for os in ALL {
        let mut s = session(os);
        let (_, now) = type_fast(&mut s, "abc ", 1_000);
        let cmds = click(&mut s, 0, now + 20);
        assert!(
            !has_hide(&cmds),
            "{os:?}: không có bảng thì không phát Hide"
        );
        assert!(
            commit_of(&cmds).is_none(),
            "{os:?}: không có gợi ý thì không chèn"
        );
    }
}

#[test]
fn am_sau_click_phim_ke_khong_hien_lai_bang() {
    for os in ALL {
        let mut s = session(os);
        let (_, now) = type_fast(&mut s, "vui :fi", 1_000);
        let _ = click(&mut s, 0, now + 20);
        let cmds = ch_key(&mut s, ' ', now + 40);
        assert!(
            !has_show(&cmds),
            "{os:?}: bảng không được hiện lại sau khi đã chọn"
        );
        // ↓ không còn bị nuốt (bảng đã đóng trong session)
        let cmds = key(&mut s, 0x28, 0, now + 60);
        assert!(
            !cmds.iter().any(|c| matches!(c, SessionCommand::EatKey)),
            "{os:?}: ↓ sau khi đóng bảng không được bị nuốt"
        );
    }
}

#[test]
fn bien_chi_so_ngoai_bang_khong_doi_gi() {
    for os in ALL {
        let mut s = session(os);
        let (_, now) = type_fast(&mut s, "vui :fi", 1_000);
        let cmds = click(&mut s, 99, now + 20);
        assert!(!has_hide(&cmds), "{os:?}: idx sai không được ẩn bảng");
        assert!(
            commit_of(&cmds).is_none(),
            "{os:?}: idx sai không được chèn"
        );
        let cmds = key(&mut s, 0x28, 0, now + 40);
        assert!(
            cmds.iter().any(|c| matches!(c, SessionCommand::EatKey)),
            "{os:?}: bảng vẫn hiện ⇒ ↓ vẫn bị nuốt"
        );
    }
}

/// Review QA-106 #2 (P/N/B): accept KHÔNG qua bảng inline (bảng đã Esc, chọn bằng đường picker/emoticon)
/// vẫn phải reset máy inline — gõ `:fi` lần nữa với CÙNG danh sách phải hiện lại bảng.
#[test]
fn duong_accept_ngoai_bang_inline_go_lai_hai_cham_hien_lai_bang() {
    for os in ALL {
        let mut s = session(os);
        let (cmds, now) = type_fast(&mut s, "vui :fi", 1_000);
        let first = last_show(&cmds).unwrap_or_else(|| panic!("{os:?}: phải có Show"));
        // Esc ⇒ bảng inline ẩn (dismiss tại `:` này).
        let esc = key(&mut s, 0x1B, 0, now + 10);
        assert!(has_hide(&esc), "{os:?}: Esc phải ẩn bảng: {esc:?}");
        // Click/accept đi đường thường (bảng inline không hiện) — có thể chèn hoặc không, tuỳ picker.
        let _ = click(&mut s, 0, now + 20);
        // Gõ lại `:fi` ⇒ bảng PHẢI hiện lại với cùng danh sách (không bị khoá bởi chữ ký cũ / dismiss cũ).
        let (again, _) = type_fast(&mut s, " :fi", now + 40);
        let second = last_show(&again)
            .unwrap_or_else(|| panic!("{os:?}: gõ lại `:fi` phải hiện lại bảng: {again:?}"));
        assert_eq!(second, first, "{os:?}: cùng query ⇒ cùng danh sách");
    }
}
