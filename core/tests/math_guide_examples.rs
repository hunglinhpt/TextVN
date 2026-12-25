// SPDX-License-Identifier: GPL-3.0-or-later
//! E237 — mọi ví dụ "bạn gõ → kết quả" trong `docs/MATH_SCIENCE_GUIDE.md` và mục 11 của
//! `docs/user-guide.md` phải đúng khi gõ thật vào lõi với cấu hình mặc định (chỉ bật Math & Science).

use std::path::Path;
use textvn_core::{keymap, sim, Engine, EngineOptions, KeyEvent, FLAG_CONSUMED};

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Chữ hiện ra khi gõ `keys` rồi dấu cách (bỏ dấu cách cuối).
fn typed(keys: &str) -> String {
    let mut o = EngineOptions::default();
    o.math.enabled = true;
    let mut e = Engine::new(o);
    let mut buf: Vec<char> = Vec::new();
    for c in keys.chars().chain([' ']) {
        let k = match c {
            ' ' => KeyEvent {
                vk: keymap::vk::SPACE,
                ch: ' ' as u32,
                key_down: true,
                ..Default::default()
            },
            _ => KeyEvent::char_down(c),
        };
        let out = e.key(&k);
        if out.flags & FLAG_CONSUMED == 0 || out.action != textvn_core::Action::Pass {
            sim::apply(&mut buf, &out.action, &k);
        }
    }
    buf.iter().collect::<String>().trim_end().to_string()
}

/// Các đoạn mã trong một ô: `` `x` `` hoặc ``` ``x`` ```.
fn code_spans(cell: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = cell;
    while let Some(i) = rest.find('`') {
        let s = &rest[i..];
        let fence = &s[..s.len() - s.trim_start_matches('`').len()];
        let body = &s[fence.len()..];
        let Some(j) = body.find(fence) else { break };
        out.push(body[..j].trim().to_string());
        rest = &body[j + fence.len()..];
    }
    out
}

/// Cặp (gõ, kết quả) trong một dòng của bảng hoặc dòng "**Hoá học:**".
fn examples(line: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if line.starts_with("**Hoá học") || line.starts_with("**Chemistry") {
        for item in line.trim_end_matches('.').split(", ") {
            if let Some((l, r)) = item.split_once(" → ") {
                out.push((code_spans(l)[0].clone(), r.to_string()));
            }
        }
    } else if line.starts_with("| **") {
        // Bảng phím sau dấu huyền: "`a` α · `b` β".
        let chars: Vec<char> = line.chars().collect();
        for w in chars.windows(5) {
            if let ['`', key, '`', ' ', sym] = w {
                out.push((format!("`{key}"), sym.to_string()));
            }
        }
    } else if line.starts_with('|') {
        let cells: Vec<&str> = line.trim_matches('|').split(" | ").map(str::trim).collect();
        for pair in cells.chunks(2) {
            let [input, result] = pair else { continue };
            let (keys, shown) = (code_spans(input), code_spans(result));
            for (i, k) in keys.iter().enumerate() {
                let want = match shown.len() {
                    0 => result.to_string(),
                    1 => shown[0].clone(),
                    _ => shown[i].clone(),
                };
                out.push((k.clone(), want));
            }
        }
    }
    out
}

fn check(text: &str) -> (usize, Vec<String>) {
    let all: Vec<_> = text.lines().flat_map(examples).collect();
    let bad = all
        .iter()
        .filter(|(k, want)| typed(k) != *want)
        .map(|(k, want)| format!("gõ `{k}`: tài liệu ghi `{want}`, thật ra `{}`", typed(k)))
        .collect();
    (all.len(), bad)
}

#[test]
fn math_guide_examples_match_engine() {
    let guide = read("docs/MATH_SCIENCE_GUIDE.md");
    let (vi, en) = guide
        .split_once("\n# English\n")
        .expect("có phần # English");
    let (n_vi, bad_vi) = check(vi);
    let (n_en, bad_en) = check(en);
    assert_eq!(bad_vi, Vec::<String>::new());
    assert_eq!(bad_en, Vec::<String>::new());
    assert_eq!(n_vi, n_en, "VI và EN phải có cùng số ví dụ");
    assert!(
        n_vi > 80,
        "chỉ đọc được {n_vi} ví dụ: định dạng bảng đã đổi?"
    );
}

#[test]
fn user_guide_math_examples_match_engine() {
    let guide = read("docs/user-guide.md");
    let from = guide.find("\n## 11. ").expect("có mục 11");
    let to = guide[from..].find("\n## 12. ").expect("có mục 12") + from;
    let (n, bad) = check(&guide[from..to]);
    assert_eq!(bad, Vec::<String>::new());
    assert!(n >= 10, "chỉ đọc được {n} ví dụ");
}

#[test]
fn checker_catches_wrong_examples() {
    // Hai câu sai có thật trong bản hướng dẫn trước đây.
    assert_eq!(check("| `x^2` | `x²` |").1.len(), 1);
    assert_eq!(check("| `\\vc` | vector |").1.len(), 1);
    assert_eq!(check("| ``x`^2`` | `x²` |").1, Vec::<String>::new());
    assert_eq!(check("Câu văn thường nhắc `x^2`.").0, 0);
}
