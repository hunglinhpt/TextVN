// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB lô 5 — E122: mẫu Math (LaTeX `\frac{}{}`) đặt caret TRONG ngoặc nên session phải phát `CaretLeft { n }` SAU phần
//! chốt của cùng sự kiện. `session/tests/pipeline.rs::e122_math_template_emits_caret_left_after_commit` có ca dương cho 3
//! chính sách (TSF, Linux, IMK). File này thêm ca **âm** (Math tắt; ký hiệu không phải mẫu; backtick thoát) và **biên**
//! (đúng 3 bước, đúng một lần, có chữ đứng trước, phím thừa sau mẫu, không bao giờ `n = 0`). Chuỗi cố định (G8).

use textvn_session::compose::ComposePolicy;
use textvn_session::engine_opts::options_from_config;
use textvn_session::imk::ImkStrategy;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

const ON: &str =
    r#"{"config_version":1,"auto_capitalize":false,"math":{"enabled":true,"output_mode":"Latex"}}"#;
const OFF: &str = r#"{"config_version":1,"auto_capitalize":false}"#;

fn mk(cfg: &str, imk: bool, policy: ComposePolicy) -> Session {
    let opts = options_from_config(textvn_config::parse_config(cfg).expect("config hợp lệ"));
    if imk {
        Session::with_engine_imk(Caps::none(), opts, ImkStrategy::Preedit)
    } else {
        Session::with_engine(Caps::none(), policy, opts)
    }
}

const KINDS: [(bool, ComposePolicy, &str); 3] = [
    (false, ComposePolicy::TSF, "TSF"),
    (false, ComposePolicy::LINUX, "Linux"),
    (true, ComposePolicy::TSF, "IMK"),
];

/// Gõ chuỗi phím (backtick, `/`, dấu cách, chữ) và gom mọi lệnh theo thứ tự.
fn type_keys(s: &mut Session, seq: &str) -> Vec<SessionCommand> {
    let mut all = Vec::new();
    for c in seq.chars() {
        let (vk, ch) = match c {
            '`' => (0xC0u32, '`'),
            '/' => (0xBF, '/'),
            ' ' => (0x20, ' '),
            x => (x.to_ascii_uppercase() as u32, x),
        };
        all.extend(
            s.event(SessionEvent::KeyDown {
                vk,
                ch: ch as u32,
                mods: 0,
                now_ms: 1,
            })
            .into_vec(),
        );
    }
    all
}

fn carets(c: &[SessionCommand]) -> Vec<u16> {
    c.iter()
        .filter_map(|c| match c {
            SessionCommand::CaretLeft { n } => Some(*n),
            _ => None,
        })
        .collect()
}

fn commits(c: &[SessionCommand]) -> Vec<String> {
    c.iter()
        .filter_map(|c| match c {
            SessionCommand::Commit { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// Dương + biên: đúng MỘT `CaretLeft { n: 3 }` (từ cuối mẫu `\frac{}{}` về trong ngoặc đầu), phát sau phần chốt mẫu —
/// kể cả khi có chữ đứng trước và khi gõ thêm phím sau mẫu (không phát lặp).
#[test]
fn e122_duong_bien_dung_3_buoc_mot_lan() {
    for (imk, policy, name) in KINDS {
        for seq in ["`/", "`/x", "`/ ", "a`/"] {
            let mut s = mk(ON, imk, policy);
            let all = type_keys(&mut s, seq);
            assert_eq!(carets(&all), vec![3], "{name} {seq:?}: {all:?}");
            let tpl = commits(&all).iter().any(|t| t == r"\frac{}{}");
            assert!(tpl, "{name} {seq:?}: phải chốt mẫu: {all:?}");
            let ci = all
                .iter()
                .rposition(|c| matches!(c, SessionCommand::Commit { text } if text == r"\frac{}{}"))
                .unwrap();
            let ai = all
                .iter()
                .position(|c| matches!(c, SessionCommand::CaretLeft { .. }))
                .unwrap();
            assert!(ci < ai, "{name} {seq:?}: CaretLeft phải SAU phần chốt mẫu");
        }
    }
}

/// Âm: tắt Math ⇒ phím thường — không chốt mẫu, không dời caret.
#[test]
fn e122_am_tat_math_khong_dich_caret() {
    for (imk, policy, name) in KINDS {
        for seq in ["`/", "`/x", "a`/"] {
            let mut s = mk(OFF, imk, policy);
            let all = type_keys(&mut s, seq);
            assert!(carets(&all).is_empty(), "{name} {seq:?}: {all:?}");
            assert!(
                !commits(&all).iter().any(|t| t.contains("frac")),
                "{name} {seq:?}: không được chốt mẫu khi tắt Math: {all:?}"
            );
        }
    }
}

/// Âm: ký hiệu Math không phải mẫu có ngoặc (`\pi`, `\alpha`) ⇒ không dời caret; backtick kép thoát thành chữ thường.
#[test]
fn e122_am_ky_hieu_khong_phai_mau_va_backtick_thoat() {
    for (imk, policy, name) in KINDS {
        for seq in ["`pi ", "`alpha ", "``/", "`"] {
            let mut s = mk(ON, imk, policy);
            let all = type_keys(&mut s, seq);
            assert!(carets(&all).is_empty(), "{name} {seq:?}: {all:?}");
        }
    }
}

/// Biên: bất biến — KHÔNG BAO GIỜ phát `CaretLeft { n: 0 }` (adapter sẽ gửi 0 phím Left rồi tưởng đã dời).
#[test]
fn e122_bien_khong_bao_gio_n_bang_0() {
    for (imk, policy, name) in KINDS {
        for cfg in [ON, OFF] {
            for seq in ["`/", "`pi ", "``/", "a`/ x", "`/`/"] {
                let mut s = mk(cfg, imk, policy);
                let all = type_keys(&mut s, seq);
                assert!(
                    carets(&all).iter().all(|&n| n > 0),
                    "{name} {seq:?}: {all:?}"
                );
            }
        }
    }
}
