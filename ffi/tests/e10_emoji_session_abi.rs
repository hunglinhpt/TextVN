// SPDX-License-Identifier: GPL-3.0-or-later
//! EMOJI-2b (QA-PNB, round 3): C ABI `ime_session_*` cho EMOJI-2/4 — accept đi qua pipeline
//! như sự kiện `IME_SEV_EMOJI_ACCEPT` (CHAN-1/2), picker committed-len (CHAN-3).
//! Dương: gõ `vui :D` ⇒ suggestions=3 glyph, len=2; accept(0) ⇒ rc=1, out có SetPreedit rỗng +
//! DeleteBefore đúng phần đã commit (':' = 1, vì 'D' đang preedit) + Commit glyph; sau accept
//! hết gợi ý. `:fi` ⇒ picker query "fi", committed_len = 0 ('fi' đang preedit).
//! Âm: secure ⇒ 0; idx=99 ⇒ 0 (không đổi state); NULL ⇒ IME_ERR_INVALID_ARG; cap 0 ⇒ ERR;
//! `a:b` không mở picker.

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

fn set_secure(s: *mut ime_session) {
    let rc = ime_session_set_context(s, 1, 1, 0, 0, -1, ptr::null(), 0, -1, 0);
    assert_eq!(rc, IME_OK);
}

fn type_str(s: *mut ime_session, text: &str) {
    let mut out = ime_session_out_v1::new();
    let mut now = 1_000u64;
    for c in text.chars() {
        now += 50;
        for kind in [IME_SEV_KEYDOWN, IME_SEV_KEYUP] {
            let e = ime_session_event_v1 {
                abi_version: IME_SESSION_ABI_VERSION,
                kind,
                vk: c.to_ascii_uppercase() as u32,
                ch: c as u32,
                mods: 0,
                now_ms: now,
                text: ptr::null(),
                text_len: 0,
                arg: 0,
            };
            assert_eq!(ime_session_event(s, &e, &mut out), IME_OK);
        }
    }
}

fn read_cstr(buf: &[c_char]) -> String {
    let b: Vec<u8> = buf
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8(b).unwrap()
}

fn cmd_text<'a>(out: &'a ime_session_out_v1, c: &ime_session_cmd_v1) -> &'a str {
    std::str::from_utf8(&out.arena[c.text_off as usize..(c.text_off + c.text_len) as usize])
        .unwrap()
}

#[test]
fn duong_emoticon_suggestions_va_accept_qua_pipeline() {
    let s = session(LINUX);
    ctx_ok(s);
    type_str(s, "vui :D");
    let mut buf = vec![0 as c_char; 256];
    let n = ime_session_emoticon_suggestions(s, buf.as_mut_ptr(), buf.len());
    assert!(n > 0, "phải có gợi ý emoticon sau ':D'");
    assert!(!read_cstr(&buf).is_empty());
    assert_eq!(ime_session_emoticon_suggest_len(s), 2, ":D dài 2 ký tự");

    // accept(0) qua pipeline: out phải có SetPreedit rỗng + DeleteBefore(1) + Commit(glyph)
    let mut out = ime_session_out_v1::new();
    let rc = ime_session_emoji_accept_suggestion(s, 0, &mut out);
    assert_eq!(rc, 1, "accept(0) phải thành công");
    let cmds = &out.cmds[..out.count as usize];
    let del = cmds
        .iter()
        .find(|c| c.kind == IME_SCMD_DELETE_BEFORE)
        .expect("phải có DeleteBefore phần đã commit");
    assert_eq!(del.arg0, 1, "chỉ ':' đã commit (D đang preedit) — CHAN-1");
    let commit = cmds
        .iter()
        .find(|c| c.kind == IME_SCMD_COMMIT)
        .expect("phải có Commit glyph");
    assert!(!cmd_text(&out, commit).is_empty(), "Commit phải là glyph");
    assert!(
        cmds.iter()
            .any(|c| c.kind == IME_SCMD_SET_PREEDIT && c.text_len == 0),
        "phải hủy preedit"
    );

    // Sau accept: hết gợi ý
    let n2 = ime_session_emoticon_suggestions(s, buf.as_mut_ptr(), buf.len());
    assert_eq!(n2, 0, "sau accept phải hết gợi ý");
    assert_eq!(ime_session_emoticon_suggest_len(s), 0);

    // idx ngoài range ⇒ 0, không đổi state
    type_str(s, ":D");
    let mut out2 = ime_session_out_v1::new();
    let rc2 = ime_session_emoji_accept_suggestion(s, 99, &mut out2);
    assert_eq!(rc2, 0);
    // EMOJI-6a: gõ ":D" có thể sinh lệnh inline Show (kind 17/18) — idx sai không được
    // sinh command accept/commit nào khác ngoài Show/Hide.
    let cmds = &out2.cmds[..out2.count as usize];
    assert!(
        cmds.iter()
            .all(|c| c.kind == IME_SCMD_EMOJI_INLINE_SHOW || c.kind == IME_SCMD_EMOJI_INLINE_HIDE),
        "idx sai không được sinh command khác inline Show/Hide: {cmds:?}"
    );
}

#[test]
fn duong_picker_query_va_committed_len() {
    let s = session(LINUX);
    ctx_ok(s);
    type_str(s, ":fi");
    let mut buf = vec![0 as c_char; 64];
    let n = ime_session_emoji_picker_query(s, buf.as_mut_ptr(), buf.len());
    assert!(n > 0);
    assert_eq!(read_cstr(&buf), "fi");
    // Cụm picker gồm cả ':' — 'f','i' đang preedit ⇒ chỉ ':' đã commit
    assert_eq!(ime_session_emoji_picker_committed_len(s), 1);

    let mut pbuf = vec![0 as c_char; 1024];
    let m = ime_session_emoji_picker_suggestions(s, 8, pbuf.as_mut_ptr(), pbuf.len());
    assert!(m > 0, "picker phải có gợi ý cho 'fi'");

    // accept picker qua pipeline: hủy preedit + Commit glyph (chỉ ':' đã commit ⇒ DeleteBefore ≤ 1)
    let mut out = ime_session_out_v1::new();
    let rc = ime_session_emoji_accept_suggestion(s, 0, &mut out);
    assert_eq!(rc, 1, "accept picker(0) phải thành công");
    let cmds = &out.cmds[..out.count as usize];
    assert!(
        cmds.iter().any(|c| c.kind == IME_SCMD_COMMIT),
        "phải Commit glyph picker"
    );
    let del = cmds.iter().find(|c| c.kind == IME_SCMD_DELETE_BEFORE);
    assert!(
        del.is_none_or(|c| c.arg0 == 1),
        "chỉ ':' đã commit ⇒ DeleteBefore tối đa 1: {cmds:?}"
    );
}

#[test]
fn am_secure_null_cap_nho_va_a_bo_dau_hai_cham() {
    let mut buf = vec![0 as c_char; 64];

    // Ô mật khẩu: mọi API emoji trả 0
    let s = session(LINUX);
    set_secure(s);
    type_str(s, ":D");
    assert_eq!(ime_session_emoticon_suggestions(s, buf.as_mut_ptr(), 64), 0);
    assert_eq!(ime_session_emoticon_suggest_len(s), 0);
    assert_eq!(ime_session_emoji_picker_query(s, buf.as_mut_ptr(), 64), 0);
    assert_eq!(ime_session_emoji_picker_committed_len(s), 0);

    // NULL ⇒ IME_ERR_INVALID_ARG
    assert_eq!(
        ime_session_emoticon_suggestions(ptr::null(), buf.as_mut_ptr(), 64),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_session_emoticon_suggest_len(ptr::null()),
        IME_ERR_INVALID_ARG
    );
    let mut out = ime_session_out_v1::new();
    assert_eq!(
        ime_session_emoji_accept_suggestion(ptr::null_mut(), 0, &mut out),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_session_emoji_picker_query(ptr::null(), buf.as_mut_ptr(), 64),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(
        ime_session_emoji_picker_committed_len(ptr::null()),
        IME_ERR_INVALID_ARG
    );

    // cap = 0 ⇒ IME_ERR_INVALID_ARG; cap quá nhỏ (1 byte) ⇒ 0 (không cắt giữa ký tự)
    let s2 = session(LINUX);
    ctx_ok(s2);
    type_str(s2, ":D");
    assert_eq!(
        ime_session_emoticon_suggestions(s2, buf.as_mut_ptr(), 0),
        IME_ERR_INVALID_ARG
    );
    assert_eq!(ime_session_emoticon_suggestions(s2, buf.as_mut_ptr(), 1), 0);

    // `a:b` không mở picker (ràng buộc đã review ở EMOJI-1)
    let s3 = session(LINUX);
    ctx_ok(s3);
    type_str(s3, "a:b");
    assert_eq!(ime_session_emoji_picker_query(s3, buf.as_mut_ptr(), 64), 0);
    assert_eq!(
        ime_session_emoji_picker_suggestions(s3, 8, buf.as_mut_ptr(), 64),
        0
    );
    assert_eq!(ime_session_emoji_picker_committed_len(s3), 0);
}
