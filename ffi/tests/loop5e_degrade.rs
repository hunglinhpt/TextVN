// SPDX-License-Identifier: GPL-3.0-or-later
//! LOOP-5e (CHỐT HY-LOOP5D-SNAPSHOT → B, P0-6 §4 bản mới; EMOJI-6a: thêm nhóm EmojiInlineShow) — mã hoá lệnh
//! C ABI khi tràn bộ đệm: bỏ dần lệnh KHÔNG thiết yếu (Ipc → AssistShow → EmojiInlineShow → Ghost), không bao giờ
//! bỏ lệnh thiết yếu; chỉ lỗi khi chính lệnh thiết yếu không vừa.
//! Dương / âm / biên (16 lệnh, arena 2048 byte).

use textvn_ffi::{
    encode_commands_degrading, ime_session_out_v1, IME_ERR_BUFFER, IME_SCMD_ASSIST_SHOW,
    IME_SCMD_COMMIT, IME_SCMD_EAT_KEY, IME_SCMD_GHOST, IME_SCMD_IPC, IME_SCMD_SET_PREEDIT,
    IME_SESSION_ARENA, IME_SESSION_MAX_CMDS,
};
use textvn_session::{AssistItem, SessionCommand};

fn kinds(out: &ime_session_out_v1) -> Vec<u32> {
    out.cmds[..out.count as usize]
        .iter()
        .map(|c| c.kind)
        .collect()
}

fn text_of(out: &ime_session_out_v1, i: usize) -> String {
    let c = out.cmds[i];
    String::from_utf8(out.arena[c.text_off as usize..][..c.text_len as usize].to_vec()).unwrap()
}

fn commit(n: usize) -> SessionCommand {
    SessionCommand::Commit {
        text: "x".repeat(n),
    }
}

fn assist_show(bytes: usize) -> SessionCommand {
    SessionCommand::AssistShow {
        items: vec![AssistItem {
            text: "y".repeat(bytes),
            replace: String::new(),
            start: 0,
            end: 1,
            kind: textvn_assist::IssueKind::Spelling,
            auto_fixable: false,
            confidence: 60,
        }],
        sentence: String::new(),
    }
}

fn ipc(bytes: usize) -> SessionCommand {
    SessionCommand::Ipc(textvn_ipc::Message::StyleUpdate {
        json: "z".repeat(bytes),
    })
}

/// EMOJI-6a: lệnh inline Show với payload ~6 byte/mục (glyph 4B + 0x1F + shortcode).
fn inline_show(items: usize) -> SessionCommand {
    SessionCommand::EmojiInlineShow {
        items: vec![("\u{1F600}", "a"); items],
        selected: 0,
    }
}

#[test]
fn loop5e_duong_vua_cho_khong_bo_gi() {
    let mut out = ime_session_out_v1::new();
    let cmds = [
        commit(10),
        SessionCommand::Ghost { text: "ab".into() },
        SessionCommand::EatKey,
    ];
    assert_eq!(encode_commands_degrading(&cmds, &mut out), Ok(0));
    assert_eq!(
        kinds(&out),
        [IME_SCMD_COMMIT, IME_SCMD_GHOST, IME_SCMD_EAT_KEY]
    );
    assert_eq!(text_of(&out, 0), "x".repeat(10));
}

#[test]
fn loop5e_tran_bo_dan_khong_thiet_yeu_theo_thu_tu() {
    let mut out = ime_session_out_v1::new();
    // Ipc quá lớn ⇒ bỏ MỘT nhóm (Ipc), giữ bảng + chữ mờ + lệnh thiết yếu.
    let cmds = [
        commit(100),
        assist_show(100),
        SessionCommand::Ghost { text: "g".into() },
        ipc(5_000),
        SessionCommand::EatKey,
    ];
    assert_eq!(encode_commands_degrading(&cmds, &mut out), Ok(1));
    assert_eq!(
        kinds(&out),
        [
            IME_SCMD_COMMIT,
            IME_SCMD_ASSIST_SHOW,
            IME_SCMD_GHOST,
            IME_SCMD_EAT_KEY
        ]
    );
    // Bảng cũng quá lớn ⇒ bỏ hai nhóm (Ipc + AssistShow), chữ mờ còn.
    let cmds = [
        commit(100),
        assist_show(5_000),
        SessionCommand::Ghost { text: "g".into() },
        ipc(10),
        SessionCommand::EatKey,
    ];
    assert_eq!(encode_commands_degrading(&cmds, &mut out), Ok(2));
    assert_eq!(
        kinds(&out),
        [IME_SCMD_COMMIT, IME_SCMD_GHOST, IME_SCMD_EAT_KEY]
    );
    // Bảng inline + chữ mờ cũng quá lớn ⇒ bỏ cả bốn nhóm không thiết yếu (Ipc → AssistShow →
    // EmojiInlineShow → Ghost), lệnh thiết yếu nguyên vẹn + đúng thứ tự.
    let cmds = [
        commit(100),
        assist_show(5_000),
        inline_show(500),
        SessionCommand::Ghost {
            text: "g".repeat(5_000),
        },
        ipc(5_000),
        SessionCommand::EatKey,
    ];
    assert_eq!(encode_commands_degrading(&cmds, &mut out), Ok(4));
    assert_eq!(kinds(&out), [IME_SCMD_COMMIT, IME_SCMD_EAT_KEY]);
    assert_eq!(text_of(&out, 0), "x".repeat(100));
}

#[test]
fn loop5e_am_lenh_thiet_yeu_khong_vua_thi_loi_khong_bo() {
    let mut out = ime_session_out_v1::new();
    // Chữ chốt vượt arena ⇒ KHÔNG được bỏ Commit để "vừa" — lỗi để adapter fail-open.
    let cmds = [commit(IME_SESSION_ARENA + 1), SessionCommand::EatKey];
    assert_eq!(
        encode_commands_degrading(&cmds, &mut out),
        Err(IME_ERR_BUFFER)
    );
    assert_eq!(out.count, 0, "lỗi ⇒ không lệnh nào được áp");
}

#[test]
fn loop5e_bien_arena_va_so_lenh() {
    let mut out = ime_session_out_v1::new();
    // Đúng 2048 byte chữ thiết yếu (chốt + preedit chia đôi) ⇒ vừa.
    let half = IME_SESSION_ARENA / 2;
    let cmds = [
        commit(half),
        SessionCommand::SetPreedit {
            text: "p".repeat(half),
            cursor: 0,
        },
        SessionCommand::EatKey,
    ];
    assert_eq!(encode_commands_degrading(&cmds, &mut out), Ok(0));
    assert_eq!(
        kinds(&out),
        [IME_SCMD_COMMIT, IME_SCMD_SET_PREEDIT, IME_SCMD_EAT_KEY]
    );
    // +1 byte ⇒ lệnh thiết yếu không vừa ⇒ lỗi.
    let cmds = [
        commit(half + 1),
        SessionCommand::SetPreedit {
            text: "p".repeat(half),
            cursor: 0,
        },
    ];
    assert_eq!(
        encode_commands_degrading(&cmds, &mut out),
        Err(IME_ERR_BUFFER)
    );
    // Đúng 16 lệnh ⇒ vừa; 17 lệnh mà có chữ mờ ⇒ bỏ chữ mờ cho vừa; 17 lệnh thiết yếu ⇒ lỗi.
    let mut sixteen: Vec<SessionCommand> = (0..IME_SESSION_MAX_CMDS)
        .map(|_| SessionCommand::EatKey)
        .collect();
    assert_eq!(encode_commands_degrading(&sixteen, &mut out), Ok(0));
    sixteen.push(inline_show(1));
    sixteen.push(SessionCommand::Ghost { text: "g".into() });
    assert_eq!(
        encode_commands_degrading(&sixteen, &mut out),
        Ok(4),
        "phải qua đủ 4 cấp degrade (Ipc, AssistShow, InlineShow, Ghost) tới khi số lệnh vừa"
    );
    assert_eq!(out.count as usize, IME_SESSION_MAX_CMDS);
    sixteen.pop();
    sixteen.push(SessionCommand::ForwardKey);
    assert_eq!(
        encode_commands_degrading(&sixteen, &mut out),
        Err(IME_ERR_BUFFER)
    );
    // Không có lệnh ⇒ 0 lệnh, OK.
    assert_eq!(encode_commands_degrading(&[], &mut out), Ok(0));
    assert_eq!(out.count, 0);
    let _ = IME_SCMD_IPC;
}
