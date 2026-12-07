// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-6a (P0-11 §1.5): C ABI cho bảng gợi ý emoji inline — gõ `:fi` qua `ime_session_event`
//! phải sinh lệnh kind 17 (IME_SCMD_EMOJI_INLINE_SHOW) với payload đúng định dạng
//! `glyph U+001F shortcode` cách nhau bởi U+001E, arg0 = selected; Esc ⇒ kind 18 (HIDE) + EatKey;
//! Enter khi có query ⇒ Commit glyph + HIDE + EatKey; `a:b` không sinh Show.

use std::ffi::c_char;
use std::ptr;
use textvn_ffi::*;

const LINUX: u32 =
    IME_SCAP_ENGINE | IME_SCAP_PREEDIT | IME_SCAP_FORWARD_KEY | IME_SCAP_POLICY_LINUX;

fn session(caps: u32) -> *mut ime_session {
    let json = r#"{"config_version":1}"#;
    let cfg = ime_session_config_v1 {
        abi_version: IME_SESSION_ABI_VERSION,
        caps,
        config_json: json.as_ptr(),
        config_len: json.len(),
    };
    let mut s = ptr::null_mut();
    assert_eq!(ime_session_new(&cfg, &mut s), IME_OK);
    assert!(!s.is_null());
    s
}

fn ctx_ok(s: *mut ime_session) {
    let rc = ime_session_set_context(s, 1, 0, 0, 0, -1, ptr::null(), 0, -1, 0);
    assert!(matches!(rc, IME_OK | IME_ERR_ABI), "rc={rc}");
}

/// Gửi KEYDOWN (lưu vào `out`) rồi KEYUP (bỏ qua) — lệnh Show/Hide phát ở KEYDOWN.
fn key(s: *mut ime_session, vk: u32, ch: u32, now_ms: u64, out: &mut ime_session_out_v1) {
    let e = ime_session_event_v1 {
        abi_version: IME_SESSION_ABI_VERSION,
        kind: IME_SEV_KEYDOWN,
        vk,
        ch,
        mods: 0,
        now_ms,
        text: ptr::null(),
        text_len: 0,
        arg: 0,
    };
    assert_eq!(ime_session_event(s, &e, out), IME_OK);
    let mut sink = ime_session_out_v1::new();
    let e = ime_session_event_v1 {
        kind: IME_SEV_KEYUP,
        now_ms: now_ms + 5,
        ..e
    };
    assert_eq!(ime_session_event(s, &e, &mut sink), IME_OK);
}

fn type_str(s: *mut ime_session, text: &str, base: u64) -> ime_session_out_v1 {
    let mut out = ime_session_out_v1::new();
    let mut now = base;
    for c in text.chars() {
        now += 50;
        key(s, c.to_ascii_uppercase() as u32, c as u32, now, &mut out);
    }
    out
}

fn cmds_of(out: &ime_session_out_v1) -> &[ime_session_cmd_v1] {
    &out.cmds[..out.count as usize]
}

fn cmd_text<'a>(out: &'a ime_session_out_v1, c: &ime_session_cmd_v1) -> &'a str {
    std::str::from_utf8(&out.arena[c.text_off as usize..(c.text_off + c.text_len) as usize])
        .unwrap()
}

fn has_kind(out: &ime_session_out_v1, kind: u32) -> bool {
    cmds_of(out).iter().any(|c| c.kind == kind)
}

#[test]
fn duong_show_sau_dau_phay_va_payload_dung_dang() {
    let s = session(LINUX);
    ctx_ok(s);
    // "vui " rồi ':' ⇒ lệnh kind 17 với >= 1 mục, arg0 = 0 (selected).
    let mut out = type_str(s, "vui ", 1_000);
    key(s, ':' as u32, ':' as u32, 2_000, &mut out);
    let show = cmds_of(&out)
        .iter()
        .find(|c| c.kind == IME_SCMD_EMOJI_INLINE_SHOW)
        .expect("phải có IME_SCMD_EMOJI_INLINE_SHOW sau ':'");
    assert_eq!(show.arg0, 0, "selected ban đầu = 0");
    let payload = cmd_text(&out, show);
    assert!(!payload.is_empty());
    // Định dạng: mục = `glyph U+001F shortcode`, các mục cách nhau U+001E.
    let items: Vec<&str> = payload.split('\u{1E}').collect();
    for (i, item) in items.iter().enumerate() {
        let (glyph, short) = item
            .split_once('\u{1F}')
            .expect("mỗi mục phải có U+001F phân cách glyph/shortcode");
        assert!(!glyph.is_empty(), "mục rỗng: {item:?}");
        // EMOJI-6f: dòng CUỐI là "Mở bảng emoji đầy đủ" (shortcode rỗng); mọi dòng khác phải có shortcode.
        assert_eq!(short.is_empty(), i == items.len() - 1, "mục {i}: {item:?}");
        assert!(glyph.chars().count() >= 1);
    }

    // Gõ tiếp query "fi" ⇒ vẫn có Show (cập nhật), không Hide.
    let out = type_str(s, "fi", 3_000);
    assert!(
        has_kind(&out, IME_SCMD_EMOJI_INLINE_SHOW),
        "có query vẫn phải Show: {:?}",
        cmds_of(&out).iter().map(|c| c.kind).collect::<Vec<_>>()
    );
}

#[test]
fn duong_esc_hide_va_enter_accept_qua_abi() {
    let s = session(LINUX);
    ctx_ok(s);
    let mut out = type_str(s, ":fi", 1_000);
    assert!(has_kind(&out, IME_SCMD_EMOJI_INLINE_SHOW));

    // Esc (VK 0x1B) ⇒ kind 18 + EatKey, không ForwardKey.
    out = ime_session_out_v1::new();
    key(s, 0x1B, 0, 5_000, &mut out);
    assert!(has_kind(&out, IME_SCMD_EMOJI_INLINE_HIDE), "Esc phải Hide");
    assert!(has_kind(&out, IME_SCMD_EAT_KEY), "Esc phải Eat");
    assert!(
        !has_kind(&out, IME_SCMD_FORWARD_KEY),
        "Esc không được đi tiếp"
    );

    // Mở lại bằng cụm mới (space rồi ':'). REVIEW-6a CHAN-2: Enter CHƯA điều hướng thì
    // KHÔNG nuốt (chat ':D' + Enter phải gửi tin nhắn) — Enter đi tiếp như phím thường.
    let mut out = type_str(s, " :fi", 6_000);
    assert!(
        has_kind(&out, IME_SCMD_EMOJI_INLINE_SHOW),
        "cụm ':' mới phải Show lại"
    );
    out = ime_session_out_v1::new();
    key(s, 0x0D, 0, 9_000, &mut out); // VK_RETURN, chưa điều hướng
    assert!(
        !has_kind(&out, IME_SCMD_EAT_KEY) && has_kind(&out, IME_SCMD_FORWARD_KEY),
        "Enter chưa điều hướng phải đi tiếp (không nuốt): {:?}",
        cmds_of(&out).iter().map(|c| c.kind).collect::<Vec<_>>()
    );
    // Enter đi tiếp xuống engine: chữ ":fi" đang soạn được commit nguyên văn như gõ thường
    // (chat gửi tin nhắn kèm ':fi'), KHÔNG chèn glyph emoji.
    let commit_texts: Vec<String> = cmds_of(&out)
        .iter()
        .filter(|c| c.kind == IME_SCMD_COMMIT)
        .map(|c| cmd_text(&out, c).to_string())
        .collect();
    assert!(
        commit_texts
            .iter()
            .all(|t| !t.chars().any(|c| c > '\u{FFFF}')),
        "Enter chưa điều hướng không được commit glyph emoji: {commit_texts:?}"
    );

    // Mở lại bằng cụm ':' mới (Enter trước đã ẩn bảng), rồi ↓ điều hướng ⇒ nuốt, Enter ⇒ Commit.
    out = type_str(s, " :fi", 9_200);
    assert!(
        has_kind(&out, IME_SCMD_EMOJI_INLINE_SHOW),
        "cụm ':' mới phải Show lại lần nữa"
    );
    out = ime_session_out_v1::new();
    key(s, 0x28, 0, 9_500, &mut out); // VK_DOWN
    assert!(has_kind(&out, IME_SCMD_EAT_KEY), "↓ phải nuốt");
    out = ime_session_out_v1::new();
    key(s, 0x0D, 0, 10_000, &mut out); // VK_RETURN sau điều hướng
    assert!(
        has_kind(&out, IME_SCMD_COMMIT),
        "Enter sau điều hướng phải Commit glyph"
    );
    assert!(
        has_kind(&out, IME_SCMD_EMOJI_INLINE_HIDE),
        "sau accept phải Hide"
    );
    assert!(
        has_kind(&out, IME_SCMD_EAT_KEY),
        "Enter sau điều hướng phải bị nuốt"
    );
}

#[test]
fn am_khong_show_sau_a_hai_cham_va_secure() {
    // a:b ⇒ không Show
    let s = session(LINUX);
    ctx_ok(s);
    let out = type_str(s, "a:b", 1_000);
    assert!(
        !has_kind(&out, IME_SCMD_EMOJI_INLINE_SHOW),
        "a:b không Show"
    );

    // ô secure ⇒ không Show
    let s = session(LINUX);
    let rc = ime_session_set_context(s, 1, 1, 0, 0, -1, ptr::null(), 0, -1, 0);
    assert_eq!(rc, IME_OK);
    let out = type_str(s, ":fi", 1_000);
    assert!(
        !has_kind(&out, IME_SCMD_EMOJI_INLINE_SHOW),
        "ô secure không được Show"
    );
}

#[test]
fn am_emoji_inline_tat_bang_config_khong_show() {
    // config tắt emoji_inline ⇒ không Show (mặc định bật).
    let json = r#"{"config_version":1,"suggest":{"emoji_inline":false}}"#;
    let cfg = ime_session_config_v1 {
        abi_version: IME_SESSION_ABI_VERSION,
        caps: LINUX,
        config_json: json.as_ptr(),
        config_len: json.len(),
    };
    let mut s = ptr::null_mut();
    assert_eq!(ime_session_new(&cfg, &mut s), IME_OK);
    ctx_ok(s);
    let out = type_str(s, ":fi", 1_000);
    assert!(
        !has_kind(&out, IME_SCMD_EMOJI_INLINE_SHOW),
        "emoji_inline=false ⇒ không Show"
    );
    let _ = c_char::default;
}

/// EMOJI-6f: chọn dòng cuối "Mở bảng emoji đầy đủ" qua ABI ⇒ kind 19 (OPEN_BROWSER), không COMMIT, có HIDE.
#[test]
fn duong_chon_dong_mo_bang_day_du_phat_kind_19() {
    let s = session(LINUX);
    ctx_ok(s);
    let out = type_str(s, "vui :fi", 1_000);
    let show = cmds_of(&out)
        .iter()
        .rev()
        .find(|c| c.kind == IME_SCMD_EMOJI_INLINE_SHOW)
        .expect("phải có Show");
    let n = cmd_text(&out, show).split('\u{1E}').count() as u32;
    let e = ime_session_event_v1 {
        abi_version: IME_SESSION_ABI_VERSION,
        kind: IME_SEV_EMOJI_ACCEPT,
        vk: 0,
        ch: n - 1,
        mods: 0,
        now_ms: 5_000,
        text: ptr::null(),
        text_len: 0,
        arg: n - 1,
    };
    let mut out = ime_session_out_v1::new();
    assert_eq!(ime_session_event(s, &e, &mut out), IME_OK);
    assert!(has_kind(&out, IME_SCMD_EMOJI_OPEN_BROWSER), "kind 19");
    assert!(has_kind(&out, IME_SCMD_EMOJI_INLINE_HIDE));
    assert!(!has_kind(&out, IME_SCMD_COMMIT), "không chèn emoji");
    assert_eq!(IME_SCMD_EMOJI_OPEN_BROWSER, 19);
}
