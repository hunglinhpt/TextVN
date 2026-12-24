// SPDX-License-Identifier: GPL-3.0-or-later
//! E124 (G22): session có engine của adapter PHẢI dựng từ MỘT config — `Session::with_config` /
//! `with_config_imk` / `configure` (engine VÀ Trợ lý). Wayland WL-1 từng dựng bằng `Session::with_engine` rồi quên
//! `set_assist_settings` ⇒ Trợ lý (Mode 2 tự sửa, Ctrl+Space) không bao giờ chạy trên Wayland (ci-wayland đỏ
//! e2b156f7). Gate: (1) không adapter/C ABI nào gọi thẳng `with_engine*` hay tự `set_assist_settings`;
//! (2) `with_config` thật sự bật Trợ lý theo config (Mode 2 tự sửa ngay trong `.` — corpus cố định, G8).

use std::path::{Path, PathBuf};

use textvn_session::compose::ComposePolicy;
use textvn_session::{Caps, Session, SessionCommand, SessionEvent};

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn e124_adapter_khong_dung_session_tach_doi_engine_va_tro_ly() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rs_files(&root.join("adapters"), &mut files);
    rs_files(&root.join("ffi").join("src"), &mut files);
    assert!(
        files.len() > 10,
        "không tìm thấy mã adapter ({} tệp)",
        files.len()
    );
    let banned = [
        "Session::with_engine(",
        "Session::with_engine_imk(",
        ".set_assist_settings(",
    ];
    let mut hits = Vec::new();
    for f in &files {
        let Ok(src) = std::fs::read_to_string(f) else {
            continue;
        };
        for (i, line) in src.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if banned.iter().any(|b| code.contains(b)) {
                hits.push(format!("{}:{}", f.display(), i + 1));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "E124: adapter phải dùng Session::with_config / with_config_imk / configure (engine + Trợ lý MỘT nguồn):\n{}",
        hits.join("\n")
    );
}

const MODE2: &str = r#"{"config_version":1,"auto_capitalize":false,"assist":{"mode":"autocorrect","auto_fix":"safe"}}"#;

fn wayland_like(config: &str) -> Session {
    // Như `textvn-wayland-im` (WL-1): năng lực input-method-v2, chính sách LINUX, kiểm câu ở đường chậm, mô hình
    // chữ trước caret do session giữ (SF-22).
    let caps = Caps {
        preedit: true,
        surrounding_text: true,
        delete_surrounding: true,
        inline_ghost: false,
        key_up_events: true,
        forward_key: true,
    };
    let cfg = textvn_config::parse_config(config).expect("config hợp lệ");
    let mut s = Session::with_config(caps, ComposePolicy::LINUX, cfg);
    s.set_idle_poll(true);
    s.set_doc_model(true);
    let _ = s.event(SessionEvent::FocusIn {
        app_id: "",
        field_role: 0,
        secure: false,
        terminal: false,
        now_ms: 0,
    });
    let _ = s.event(SessionEvent::Surrounding { before: "" });
    s
}

/// Gõ như wtype: nhấn + nhả mỗi phím; trả văn bản client nhận (Commit/DeleteBefore + phím forward in được).
fn type_text(s: &mut Session, text: &str) -> String {
    let mut doc: Vec<char> = Vec::new();
    for (i, c) in text.chars().enumerate() {
        let vk = match c {
            ' ' => 0x20,
            '.' => 0xBE,
            _ => c.to_ascii_uppercase() as u32,
        };
        let now = 10 + i as u64 * 40;
        for ev in [
            SessionEvent::KeyDown {
                vk,
                ch: c as u32,
                mods: 0,
                now_ms: now,
            },
            SessionEvent::KeyUp {
                vk,
                mods: 0,
                now_ms: now + 15,
            },
        ] {
            let down = matches!(ev, SessionEvent::KeyDown { .. });
            let out = s.event(ev);
            for cmd in out.as_slice() {
                match cmd {
                    SessionCommand::DeleteBefore { chars } => {
                        let n = doc.len().saturating_sub(usize::from(*chars));
                        doc.truncate(n);
                    }
                    SessionCommand::Commit { text } => doc.extend(text.chars()),
                    _ => {}
                }
            }
            if down && out.decision() == Some(false) {
                doc.push(c);
            }
        }
    }
    doc.into_iter().collect()
}

#[test]
fn e124_with_config_bat_tro_ly_mode2_nhu_wayland() {
    let mut s = wayland_like(MODE2);
    assert_eq!(
        type_text(&mut s, "tooi tooi ddi hojc."),
        "Tôi đi học.",
        "Mode 2 phải tự sửa ở `.` (ca e2e ci-wayland SF-22)"
    );
    // Đối chứng: Trợ lý tắt ⇒ không sửa.
    let mut off = wayland_like(r#"{"config_version":1,"auto_capitalize":false}"#);
    assert_eq!(
        type_text(&mut off, "tooi tooi ddi hojc."),
        "tôi tôi đi học."
    );
    // `configure` (reload) cũng mang Trợ lý theo.
    let mut r = wayland_like(r#"{"config_version":1,"auto_capitalize":false}"#);
    r.configure(textvn_config::parse_config(MODE2).expect("config hợp lệ"));
    let _ = r.event(SessionEvent::Surrounding { before: "" });
    assert_eq!(type_text(&mut r, "tooi tooi ddi hojc."), "Tôi đi học.");
}
