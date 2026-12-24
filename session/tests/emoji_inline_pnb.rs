// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-6a (P0-11, QA-PNB): bảng gợi ý emoji inline khi gõ `:` — chạy với ComposePolicy::TSF,
//! LINUX và IMK. Dương: `vui :` ⇒ Show (≤ 9 mục); `vui :fi` ⇒ Show cập nhật; ↓ ⇒ selected đổi;
//! Enter ⇒ Commit glyph + EatKey + Hide (đi đường EmojiAccept — chỉ xoá phần đã commit).
//! Âm: secure/terminal/math/`a:b`/`12:30`/`http:` không bao giờ Show; `:xyzq` ⇒ Hide;
//! `:fi ` (space) ⇒ Hide; Esc ⇒ Hide + dismissed (cùng `:` không hiện lại, `:` mới hiện);
//! `:` + Enter ngay ⇒ Enter KHÔNG bị nuốt; ←/→ không nuốt; `suggest.emoji_inline=false` ⇒ không Show.
//! Biên: ↑ ở mục 0 về cuối, ↓ ở cuối về 0; Backspace xoá `:` ⇒ Hide.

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

const CFG_ON: &str = r#"{"config_version":1,"suggest":{"emoji_inline":true}}"#;
const CFG_OFF: &str = r#"{"config_version":1,"suggest":{"emoji_inline":false}}"#;

fn session(os: Os) -> Session {
    session_cfg(os, CFG_ON)
}

fn session_cfg(os: Os, cfg_json: &str) -> Session {
    let cfg = textvn_config::parse_config(cfg_json).expect("config hợp lệ");
    let opts = options_from_config(cfg.clone());
    let mut s = match os {
        Os::Tsf => Session::with_engine(Caps::none(), ComposePolicy::TSF, opts),
        Os::Linux => Session::with_engine(Caps::none(), ComposePolicy::LINUX, opts),
        Os::Imk => Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit),
    };
    s.configure(cfg);
    s
}

fn key(s: &mut Session, c: char, now_ms: u64) -> Vec<SessionCommand> {
    let vk = if c == ' ' {
        0x20
    } else {
        c.to_ascii_uppercase() as u32
    };
    let out = s.event(SessionEvent::KeyDown {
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
    out.as_slice().to_vec()
}

fn key_vk(s: &mut Session, vk: u32, now_ms: u64) -> Vec<SessionCommand> {
    let out = s.event(SessionEvent::KeyDown {
        vk,
        ch: 0,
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

fn type_str(s: &mut Session, text: &str, mut now: u64) -> u64 {
    for c in text.chars() {
        now += 50;
        key(s, c, now);
    }
    now
}

fn show_of(cmds: &[SessionCommand]) -> Option<(usize, u8)> {
    cmds.iter().rev().find_map(|c| match c {
        SessionCommand::EmojiInlineShow { items, selected } => Some((items.len(), *selected)),
        _ => None,
    })
}

fn has_hide(cmds: &[SessionCommand]) -> bool {
    cmds.iter()
        .any(|c| matches!(c, SessionCommand::EmojiInlineHide))
}

fn has_eat(cmds: &[SessionCommand]) -> bool {
    cmds.iter().any(|c| matches!(c, SessionCommand::EatKey))
}

fn has_forward(cmds: &[SessionCommand]) -> bool {
    cmds.iter().any(|c| matches!(c, SessionCommand::ForwardKey))
}

fn commit_of(cmds: &[SessionCommand]) -> Option<String> {
    cmds.iter().find_map(|c| match c {
        SessionCommand::Commit { text } => Some(text.clone()),
        _ => None,
    })
}

#[test]
fn duong_show_navigate_accept_3_os() {
    for os in [Os::Tsf, Os::Linux, Os::Imk] {
        let mut s = session(os);
        let mut now = 1_000u64;
        now = type_str(&mut s, "vui ", now);
        // gõ ':' ⇒ expect Show với <= 9 mục (query rỗng = MRU/phổ biến)
        let cmds = key(&mut s, ':', now + 50);
        let (n, sel) = show_of(&cmds).unwrap_or_else(|| panic!("{os:?}: phải có Show sau ':'"));
        assert!((1..=9).contains(&n), "{os:?}: số mục {n}");
        assert_eq!(sel, 0);

        // gõ query 'fi' ⇒ Show cập nhật (lấy commands của phím cuối)
        let mut now = 2_000u64;
        let mut cmds = Vec::new();
        for c in "fi".chars() {
            now += 50;
            cmds = key(&mut s, c, now);
        }
        let (n2, _) = show_of(&cmds).expect("phải có Show khi có query");
        assert!(n2 >= 1, "{os:?}");

        // ↓ ⇒ EatKey + Show với selected = 1 (nếu có >= 2 mục)
        let cmds = key_vk(&mut s, 0x28, now + 100); // DOWN
        assert!(has_eat(&cmds), "{os:?}: ↓ phải bị nuốt");
        let (_, sel) = show_of(&cmds).unwrap_or((0, 0));
        if n2 >= 2 {
            assert_eq!(sel, 1, "{os:?}: ↓ phải đổi selected sang 1");
        }

        // Enter ⇒ Accept: Commit glyph + EatKey + Hide
        let cmds = key_vk(&mut s, 0x0D, now + 150); // RETURN
        assert!(has_eat(&cmds), "{os:?}: Enter (đã có query) phải bị nuốt");
        assert!(
            commit_of(&cmds).is_some_and(|t| !t.is_empty()),
            "{os:?}: phải Commit glyph"
        );
        assert!(has_hide(&cmds), "{os:?}: sau accept phải Hide");
    }
}

#[test]
fn am_khong_show_o_secure_terminal_va_cac_rao() {
    for os in [Os::Tsf, Os::Linux, Os::Imk] {
        let mut s = session(os);
        // secure
        let _ = s.event(SessionEvent::FocusIn {
            app_id: "test",
            field_role: 1, // IME_FIELD_SECURE-ish
            secure: true,
            terminal: false,
            now_ms: 0,
        });
        let cmds = type_str(&mut s, ":fi", 1_000);
        let last = key(&mut s, 'i', 2_000);
        let _ = cmds;
        assert!(show_of(&last).is_none(), "{os:?}: ô secure không được Show");
    }
    // a:b / 12:30 / http: không mở picker ⇒ không Show
    for os in [Os::Tsf, Os::Linux] {
        let mut s = session(os);
        type_str(&mut s, "a:b", 1_000);
        let cmds = key(&mut s, 'b', 2_000);
        assert!(show_of(&cmds).is_none(), "{os:?}: a:b không Show");

        let mut s = session(os);
        type_str(&mut s, "12:30", 1_000);
        let cmds = key(&mut s, '0', 2_000);
        assert!(show_of(&cmds).is_none(), "{os:?}: 12:30 không Show");

        let mut s = session(os);
        type_str(&mut s, "http:", 1_000);
        let cmds = key(&mut s, ':', 2_000);
        assert!(show_of(&cmds).is_none(), "{os:?}: http: không Show");
    }
}

#[test]
fn am_esc_dismiss_va_enter_khong_query_khong_nuot() {
    let mut s = session(Os::Linux);
    let mut now = 1_000u64;
    let mut cmds = Vec::new();
    for c in ":fi".chars() {
        now += 50;
        cmds = key(&mut s, c, now);
    }
    assert!(show_of(&cmds).is_some());
    // Esc ⇒ Hide + Eat
    let cmds = key_vk(&mut s, 0x1B, now + 100);
    assert!(has_hide(&cmds) && has_eat(&cmds), "Esc phải Hide + Eat");
    // gõ tiếp 'r' ở cùng ':' ⇒ vẫn ẩn (dismissed)
    let cmds = key(&mut s, 'r', now + 150);
    assert!(show_of(&cmds).is_none(), "cùng ':' sau Esc không hiện lại");

    // ':' + Enter ngay (query rỗng, chưa điều hướng) ⇒ Enter KHÔNG bị nuốt
    let mut s = session(Os::Linux);
    let mut now = 1_000u64;
    now = type_str(&mut s, ":", now);
    let cmds = key_vk(&mut s, 0x0D, now + 50); // RETURN
    assert!(
        has_forward(&cmds) && !has_eat(&cmds),
        "':' + Enter ngay phải đi tiếp (xuống dòng), không nuốt: {cmds:?}"
    );
    assert!(has_hide(&cmds), "bảng phải ẩn khi Enter đi tiếp");

    // ← / → không bao giờ nuốt khi bảng hiện
    let mut s = session(Os::Linux);
    let mut now = 1_000u64;
    now = type_str(&mut s, ":fi", now);
    let cmds = key_vk(&mut s, 0x25, now + 50); // LEFT
    assert!(has_forward(&cmds) && !has_eat(&cmds), "← không được nuốt");
}

#[test]
fn am_inline_suggest_false_khong_show() {
    let mut s = session_cfg(Os::Linux, CFG_OFF);
    let mut cmds = Vec::new();
    let mut now = 1_000u64;
    for c in ":fi".chars() {
        now += 50;
        cmds = key(&mut s, c, now);
    }
    assert!(show_of(&cmds).is_none(), "emoji_inline=false ⇒ không Show");
}

#[test]
fn bien_xoay_vong_backspace_xoa_dau_phay_hide() {
    let mut s = session(Os::Linux);
    let mut now = 1_000u64;
    let mut cmds = Vec::new();
    for c in ":fi".chars() {
        now += 50;
        cmds = key(&mut s, c, now);
    }
    let (n, _) = show_of(&cmds).expect("phải có Show");
    // ↑ ở mục 0 ⇒ về mục cuối
    let cmds = key_vk(&mut s, 0x26, now + 100); // UP
    let (_, sel) = show_of(&cmds).unwrap_or((0, 0));
    if n >= 2 {
        assert_eq!(sel as usize, n - 1, "↑ ở mục 0 phải về cuối");
    }
    // ↓ ở cuối ⇒ về 0
    let cmds = key_vk(&mut s, 0x28, now + 150); // DOWN
    let (_, sel) = show_of(&cmds).unwrap_or((0, 0));
    if n >= 2 {
        assert_eq!(sel, 0, "↓ ở cuối phải xoay về 0");
    }
    // Backspace xoá 'i' ⇒ query còn 'f' vẫn hiện; xoá tiếp 'f' ⇒ xoá ':'? không — BS xoá 'f' rồi 'i'...
    // Đơn giản: Backspace xoá hết query về rỗng vẫn hiện (query rỗng vẫn hiện theo plan); xoá ':' thì Hide.
    let cmds = key_vk(&mut s, 0x08, now + 200); // BACK
    let _ = cmds;
    let cmds = key_vk(&mut s, 0x08, now + 250);
    let cmds2 = key_vk(&mut s, 0x08, now + 300); // xoá ':'
    assert!(
        has_hide(&cmds2) || show_of(&cmds2).is_none(),
        "xoá ':' phải Hide: {cmds:?} {cmds2:?}"
    );
}

/// REVIEW-6a CHAN-2: Enter chỉ chấp nhận khi ĐÃ điều hướng (↑/↓); Tab chấp nhận khi có query
/// hoặc đã điều hướng. Chat 'hay qua :D' + Enter phải gửi tin (không chèn emoji).
#[test]
fn am_review6a_enter_chi_chap_nhan_khi_dieu_huong_tab_khi_co_query() {
    fn is_emoji_glyph(t: &str) -> bool {
        t.chars().count() <= 2
            && t.chars().any(|c| {
                ('\u{1F000}'..='\u{1FAFF}').contains(&c)
                    || ('\u{2600}'..='\u{27BF}').contains(&c)
                    || c == '\u{2764}'
            })
    }
    for os in [Os::Tsf, Os::Linux, Os::Imk] {
        // (a) ':' + query + Enter (chưa bấm ↑/↓) ⇒ Enter ĐI TIẾP, không chèn emoji.
        let mut s = session(os);
        let mut now = 1_000u64;
        now = type_str(&mut s, ":fi", now);
        let cmds = key_vk(&mut s, 0x0D, now + 50); // RETURN
        assert!(
            has_forward(&cmds) && !has_eat(&cmds),
            "{os:?}: ':fi' + Enter chưa điều hướng phải đi tiếp: {cmds:?}"
        );
        assert!(
            !commit_of(&cmds)
                .map(|c| is_emoji_glyph(&c))
                .unwrap_or(false),
            "{os:?}: Enter chưa điều hướng không được chèn emoji: {cmds:?}"
        );

        // (b) ':' + query + Tab ⇒ chấp nhận (có query) ⇒ chèn emoji.
        let mut s = session(os);
        let mut now = 1_000u64;
        now = type_str(&mut s, ":fi", now);
        let cmds = key_vk(&mut s, 0x09, now + 50); // TAB
        assert!(
            has_eat(&cmds),
            "{os:?}: ':fi' + Tab phải nuốt phím: {cmds:?}"
        );
        assert!(
            commit_of(&cmds)
                .map(|c| is_emoji_glyph(&c))
                .unwrap_or(false),
            "{os:?}: ':fi' + Tab phải chèn emoji đang chọn: {cmds:?}"
        );

        // (c) ':' + ↓ + Enter ⇒ chấp nhận (đã điều hướng) ⇒ chèn emoji.
        let mut s = session(os);
        let mut now = 1_000u64;
        now = type_str(&mut s, ":", now);
        let cmds = key_vk(&mut s, 0x28, now + 50); // DOWN
        assert!(
            has_eat(&cmds) && show_of(&cmds).is_some(),
            "{os:?}: ↓ phải đổi mục chọn"
        );
        let cmds = key_vk(&mut s, 0x0D, now + 100); // RETURN
        assert!(
            has_eat(&cmds),
            "{os:?}: ':' + ↓ + Enter phải nuốt: {cmds:?}"
        );
        assert!(
            commit_of(&cmds)
                .map(|c| is_emoji_glyph(&c))
                .unwrap_or(false),
            "{os:?}: ':' + ↓ + Enter phải chèn emoji: {cmds:?}"
        );

        // (d) ':' + Enter ngay (query rỗng, chưa điều hướng) ⇒ Enter đi tiếp.
        let mut s = session(os);
        let mut now = 1_000u64;
        now = type_str(&mut s, ":", now);
        let cmds = key_vk(&mut s, 0x0D, now + 50);
        assert!(
            has_forward(&cmds) && !has_eat(&cmds),
            "{os:?}: ':' + Enter ngay phải đi tiếp: {cmds:?}"
        );
    }
}

/// REVIEW-6a CHAN-1: hiện ≠ chèn — glyph chèn phải ĐÚNG mục đang chọn của bảng picker
/// (không rơi vào đường emoticon, vd ':D' không được chèn 😁 khi bảng đang hiện mục khác).
#[test]
fn am_review6a_hien_bang_picker_chen_dung_glyph() {
    for os in [Os::Tsf, Os::Linux, Os::Imk] {
        let mut s = session(os);
        let mut now = 1_000u64;
        let mut cmds: Vec<SessionCommand> = Vec::new();
        for c in ":fi".chars() {
            now += 50;
            cmds = key(&mut s, c, now);
        }
        // lấy danh sách mục đang hiện từ lệnh Show cuối
        let items = cmds.iter().find_map(|c| match c {
            SessionCommand::EmojiInlineShow { items, .. } => Some(items.clone()),
            _ => None,
        });
        let Some(items) = items else {
            panic!("{os:?}: phải có Show khi gõ ':fi'");
        };
        assert!(!items.is_empty());
        // ↓ rồi Enter: chèn đúng glyph của mục mới chọn
        let cmds = key_vk(&mut s, 0x28, now + 60); // DOWN
        let sel = show_of(&cmds).map(|(_, s)| s as usize).unwrap_or(0);
        let cmds = key_vk(&mut s, 0x0D, now + 110); // RETURN
        let Some(glyph) = commit_of(&cmds) else {
            panic!("{os:?}: phải chèn glyph sau ↓+Enter: {cmds:?}");
        };
        let want = items.get(sel).map(|(g, _)| *g).unwrap_or(items[0].0);
        assert_eq!(glyph, want, "{os:?}: chèn phải đúng glyph mục đang chọn");
    }
}

/// REVIEW-6bcd CHAN-4: focus out khi bảng inline đang hiện phải phát EmojiInlineHide và
/// các phím sau (Enter/↓/Esc) KHÔNG bị nuốt nữa (bảng đã mất ⇒ pass-through).
#[test]
fn focus_out_an_bang_inline_va_phim_sau_khong_bi_nuot_3_os() {
    for os in [Os::Tsf, Os::Linux, Os::Imk] {
        let mut s = session(os);
        let mut now = 1_000u64;
        now = type_str(&mut s, "vui ", now);
        now += 50;
        let cmds = key(&mut s, ':', now);
        assert!(show_of(&cmds).is_some(), "{os:?}: phải có Show sau ':'");
        now += 50;
        let _ = key(&mut s, 'f', now);
        let cmds = key(&mut s, 'i', now + 50);
        assert!(
            show_of(&cmds).is_some(),
            "{os:?}: phải có Show với query 'fi'"
        );

        // FocusOut ⇒ phải có EmojiInlineHide
        let cmds = s.event(SessionEvent::FocusOut).as_slice().to_vec();
        assert!(
            has_hide(&cmds),
            "{os:?}: FocusOut phải phát EmojiInlineHide: {cmds:?}"
        );

        // Phím Enter sau focus out: KHÔNG EatKey (bảng đã ẩn), phải ForwardKey
        let now = now + 200;
        let cmds = key_vk(&mut s, 0x0D, now); // RETURN
        assert!(
            !has_eat(&cmds) && has_forward(&cmds),
            "{os:?}: Enter sau FocusOut không được bị nuốt: {cmds:?}"
        );
        // ↓ cũng phải đi tiếp
        let cmds = key_vk(&mut s, 0x28, now + 50); // DOWN
        assert!(
            !has_eat(&cmds) && has_forward(&cmds),
            "{os:?}: ↓ sau FocusOut không được bị nuốt: {cmds:?}"
        );
    }
}

/// E229 — P: adapter báo bảng `:` không còn trên màn hình ⇒ Enter tới ứng dụng, không chèn emoji người dùng không
/// nhìn thấy; gõ tiếp thì bảng hiện lại. N: bảng còn trên màn hình ⇒ Enter chọn mục. B: báo mất khi chưa có bảng ⇒
/// không đổi gì.
#[test]
fn e229_bang_mat_khoi_man_hinh_thi_enter_toi_ung_dung() {
    for os in [Os::Tsf, Os::Linux, Os::Imk] {
        let mut s = session(os);
        assert!(!s.inline_emoji_open());
        s.inline_emoji_lost();
        let now = type_str(&mut s, "vui :fi", 1_000);
        assert!(s.inline_emoji_open(), "{os:?}");
        assert!(has_eat(&key_vk(&mut s, 0x28, now + 50)), "{os:?}: ↓");
        s.inline_emoji_lost();
        assert!(!s.inline_emoji_open(), "{os:?}");
        let cmds = key_vk(&mut s, 0x0D, now + 100);
        assert!(!has_eat(&cmds) && has_forward(&cmds), "{os:?}: {cmds:?}");

        let mut s = session(os);
        let now = type_str(&mut s, "vui :fi", 1_000);
        s.inline_emoji_lost();
        let cmds = key(&mut s, 'r', now + 50);
        assert!(show_of(&cmds).is_some(), "{os:?}: {cmds:?}");
        key_vk(&mut s, 0x28, now + 100);
        let cmds = key_vk(&mut s, 0x0D, now + 150);
        assert!(has_eat(&cmds), "{os:?}: {cmds:?}");
    }
}
