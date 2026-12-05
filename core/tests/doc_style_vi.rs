// SPDX-License-Identifier: GPL-3.0-or-later
//! E161 — tài liệu người dùng tiếng Việt không dùng đại từ "nó" (chủ repo 2026-12-05: "nên tránh chữ 'nó', sử
//! dụng các từ bộ gõ hay đại loại thế để chỉ chính xác và lịch sự với người nghe"). Gọi đúng tên: "bộ gõ",
//! "TextVN", "trợ lý", "tính năng này"… (`docs/10-shared/DOC-STYLE.md` §2).
//!
//! Dương: các tài liệu người dùng sạch. Âm: câu có "nó"/"Nó" đứng riêng ⇒ bắt. Biên: chữ trong `code`
//! (câu ví dụ kiểm thử `Nó đi đi học`) và từ chứa "nó" như một phần (`nóng`, `nói`) không tính.

use std::path::Path;

const DOCS: &[&str] = &[
    "README.md",
    "CHANGELOG.md",
    "docs/user-guide.md",
    "docs/TROUBLESHOOTING.md",
    "docs/enterprise-deployment.md",
    "docs/10-shared/DOC-STYLE.md",
];

/// Các dòng (số dòng, nội dung) có đại từ "nó" đứng riêng, ngoài đoạn `code`.
fn pronoun_hits(md: &str) -> Vec<(usize, String)> {
    let mut hits = Vec::new();
    let mut fenced = false;
    for (n, line) in md.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        // Bỏ phần nằm giữa hai dấu ` (mã, câu ví dụ).
        let plain: String = line
            .split('`')
            .enumerate()
            .filter(|(i, _)| i % 2 == 0)
            .map(|(_, s)| s)
            .collect::<Vec<_>>()
            .join(" ");
        let chars: Vec<char> = plain.chars().collect();
        for i in 0..chars.len().saturating_sub(1) {
            let word = (chars[i] == 'n' || chars[i] == 'N') && chars[i + 1] == 'ó';
            let before = i == 0 || !chars[i - 1].is_alphanumeric();
            let after = chars.get(i + 2).is_none_or(|c| !c.is_alphanumeric());
            if word && before && after {
                hits.push((n + 1, line.to_string()));
                break;
            }
        }
    }
    hits
}

#[test]
fn e161_tai_lieu_khong_dung_dai_tu_no() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut all = Vec::new();
    for doc in DOCS {
        let md = std::fs::read_to_string(root.join(doc)).unwrap_or_else(|e| panic!("{doc}: {e}"));
        for (n, l) in pronoun_hits(&md) {
            all.push(format!("{doc}:{n}: {l}"));
        }
    }
    assert!(
        all.is_empty(),
        "dùng tên đối tượng (\"bộ gõ\", \"TextVN\", \"trợ lý\"…) thay cho \"nó\":\n{}",
        all.join("\n")
    );
}

#[test]
fn e161_bo_bat_dai_tu_am_va_bien() {
    assert_eq!(pronoun_hits("Gõ tiếp thì nó biến mất.").len(), 1);
    assert_eq!(pronoun_hits("Nó hiện ngay.").len(), 1);
    assert!(pronoun_hits("Trời nóng, bạn nói gì?").is_empty());
    assert!(pronoun_hits("Bắt lặp từ (`Nó đi đi học`).").is_empty());
    assert!(pronoun_hits("```\nnó\n```").is_empty());
}
