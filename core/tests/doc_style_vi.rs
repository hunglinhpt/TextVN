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

/// E247 — gạch đầu dòng là câu: viết hoa chữ đầu, không kết thúc bằng `;`. Dòng mở đầu bằng
/// `code`, chữ số, ký hiệu hay liên kết thì chỉ xét phần cuối dòng.
const LIST_DOCS: &[&str] = &[
    "README.md",
    "CONTRIBUTING.md",
    "SECURITY.md",
    "docs/user-guide.md",
    "docs/TROUBLESHOOTING.md",
    "docs/enterprise-deployment.md",
    "docs/quality.md",
    "docs/MATH_SCIENCE_GUIDE.md",
    "docs/EMOJI_GUIDE.md",
];

fn list_hits(md: &str) -> Vec<(usize, String)> {
    let mut hits = Vec::new();
    let mut fenced = false;
    let lines: Vec<&str> = md.lines().collect();
    for (n, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        let item = t.strip_prefix("- ").or_else(|| t.strip_prefix("* "));
        let Some(item) = item.filter(|_| !fenced) else {
            continue;
        };
        let text = item.split("<!--").next().unwrap_or(item).trim_end();
        let first = text.trim_start_matches(['*', '_', '[', '"', '“', '(']);
        let brand = ["macOS", "iOS"].iter().any(|b| first.starts_with(b));
        // Dòng sau thụt vào mà không phải gạch đầu dòng ⇒ câu còn tiếp, dấu `;` ở giữa câu là đúng.
        let continues = lines
            .get(n + 1)
            .is_some_and(|l| l.starts_with(' ') && !l.trim_start().starts_with(['-', '*']));
        if (first.starts_with(char::is_lowercase) && !brand) || (text.ends_with(';') && !continues)
        {
            hits.push((n + 1, line.to_string()));
        }
    }
    hits
}

#[test]
fn e247_gach_dau_dong_viet_hoa_dau_cau() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut all = Vec::new();
    for doc in LIST_DOCS {
        let md = std::fs::read_to_string(root.join(doc)).unwrap_or_else(|e| panic!("{doc}: {e}"));
        for (n, l) in list_hits(&md) {
            all.push(format!("{doc}:{n}: {l}"));
        }
    }
    assert!(
        all.is_empty(),
        "gạch đầu dòng phải viết hoa chữ đầu và không kết thúc bằng dấu chấm phẩy:\n{}",
        all.join("\n")
    );
}

#[test]
fn e247_bo_bat_gach_dau_dong_am_va_bien() {
    assert_eq!(list_hits("- giữ nguyên từ tiếng Anh.").len(), 1);
    assert_eq!(list_hits("  - đổi kiểu gõ").len(), 1);
    assert_eq!(list_hits("- **gợi ý** cụm từ.").len(), 1);
    assert_eq!(list_hits("- Nhắc lỗi chính tả; <!-- x -->").len(), 1);
    assert!(list_hits("- Đặt dấu đúng chỗ.").is_empty());
    assert!(list_hits("- **macOS:** bấm biểu tượng.").is_empty());
    assert!(list_hits("- Windows vẽ chữ xám;\n  macOS hiện ô.").is_empty());
    assert_eq!(list_hits("- Một;\n- Hai.").len(), 1);
    assert!(list_hits("- `tieengs` ra `tiếng`.\n- 2 cách.").is_empty());
    assert!(list_hits("```yaml\n- name: x;\n```").is_empty());
}

/// E252 — từ kỹ thuật và cách nói thường: ở phần tiếng Việt, dòng đầu tiên có từ đó phải kèm lời giải thích.
const PLAIN_WORDS: &[(&str, &str)] = &[
    ("emoji", "biểu tượng cảm xúc"),
    ("shortcode", "tên gõ nhanh"),
    ("notarize", "apple xác nhận"),
];

fn unexplained(md: &str) -> Vec<(usize, &'static str)> {
    let vi = md.split("\n# English").next().unwrap_or(md);
    PLAIN_WORDS
        .iter()
        .filter_map(|(word, plain)| {
            let (n, line) = vi
                .lines()
                .map(str::to_lowercase)
                .enumerate()
                .find(|(_, l)| !l.starts_with("<!--") && l.contains(word))?;
            (!line.contains(plain)).then_some((n + 1, *word))
        })
        .collect()
}

#[test]
fn e252_tu_ky_thuat_duoc_giai_thich_lan_dau() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for doc in ["README.md", "docs/user-guide.md", "docs/EMOJI_GUIDE.md"] {
        let md = std::fs::read_to_string(root.join(doc)).unwrap_or_else(|e| panic!("{doc}: {e}"));
        let hits = unexplained(&md);
        assert!(
            hits.is_empty(),
            "{doc}: từ kỹ thuật chưa giải thích ở lần đầu: {hits:?}"
        );
    }
}

#[test]
fn e252_bo_bat_tu_ky_thuat_am_va_bien() {
    assert_eq!(unexplained("- Chèn emoji khi gõ `:`."), vec![(1, "emoji")]);
    assert_eq!(
        unexplained("Mở Bảng Emoji.\nBiểu tượng cảm xúc (emoji)."),
        vec![(1, "emoji")]
    );
    assert!(unexplained("Biểu tượng cảm xúc (emoji) như 😄.\nMở Bảng Emoji.").is_empty());
    assert!(unexplained("Không có từ nào.\n# English\nAdds emoji.").is_empty());
}
