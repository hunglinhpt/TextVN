// SPDX-License-Identifier: GPL-3.0-or-later
//! `cargo xtask store-notes <A.B.C> <thư-mục-ra>` — chữ cho trang Microsoft Store của một bản.
//!
//! - `notes.vi.txt` / `notes.en.txt`: mục "What's new", lấy từ `CHANGELOG.md` (đoạn tóm tắt +
//!   các dòng thay đổi trên Windows). Bỏ dòng chỉ của Linux/macOS, mục cho người phát triển,
//!   dòng số đo chất lượng, mã nội bộ `(E244, #489)` và ký hiệu Markdown.
//! - `description.vi.txt` / `description.en.txt`: chép từ `store/listing/` nếu có. Không có tệp
//!   thì workflow giữ nguyên mô tả đang có trên Store.

use std::fs;
use std::path::Path;

/// Giới hạn của Partner Center cho "What's new in this version".
const MAX_NOTES: usize = 1500;
/// Giới hạn của Partner Center cho "Description".
const MAX_DESCRIPTION: usize = 10_000;

const SKIP_SECTIONS: [&str; 2] = ["Dành cho người phát triển", "For developers"];
const SKIP_LINES: [&str; 2] = ["Chất lượng:", "Quality:"];
const OTHER_OS: [&str; 2] = ["Linux", "macOS"];

pub fn run(args: &[String]) -> Result<(), String> {
    let [version, out] = args else {
        return Err("cách dùng: cargo xtask store-notes <A.B.C> <thư-mục-ra>".into());
    };
    let changelog = fs::read_to_string("CHANGELOG.md").map_err(|e| format!("CHANGELOG.md: {e}"))?;
    let (vi, en) = notes(&changelog, version)?;
    let out = Path::new(out);
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let write = |name: &str, text: &str| {
        fs::write(out.join(name), text).map_err(|e| format!("{name}: {e}"))?;
        println!("OK   {name}: {} ký tự", utf16_len(text));
        Ok::<(), String>(())
    };
    write("notes.vi.txt", &vi)?;
    write("notes.en.txt", &en)?;
    for lang in ["vi", "en"] {
        let name = format!("description.{lang}.txt");
        let src = Path::new("store/listing").join(&name);
        if !src.exists() {
            continue;
        }
        let text = fs::read_to_string(&src).map_err(|e| format!("{}: {e}", src.display()))?;
        let text = text.trim();
        let len = utf16_len(text);
        if len == 0 || len > MAX_DESCRIPTION {
            return Err(format!(
                "{}: {len} ký tự (cần 1–{MAX_DESCRIPTION})",
                src.display()
            ));
        }
        write(&name, text)?;
    }
    Ok(())
}

/// Partner Center đếm theo đơn vị UTF-16.
fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// (tiếng Việt, tiếng Anh) của mục `## [version]`.
fn notes(changelog: &str, version: &str) -> Result<(String, String), String> {
    let head = format!("## [{version}]");
    let body: Vec<&str> = changelog
        .lines()
        .skip_while(|l| !l.starts_with(&head))
        .skip(1)
        .take_while(|l| !l.starts_with("## ") && !l.starts_with("[Unreleased]:"))
        .collect();
    let split = body
        .iter()
        .position(|l| l.trim() == "**English**")
        .ok_or_else(|| format!("CHANGELOG.md: không có mục {head} hoặc thiếu phần **English**"))?;
    let vi = compose(&body[..split]);
    let en = compose(&body[split + 1..]);
    if vi.is_empty() || en.is_empty() {
        return Err(format!(
            "CHANGELOG.md {head}: thiếu đoạn tóm tắt tiếng Việt hoặc tiếng Anh"
        ));
    }
    Ok((vi, en))
}

fn compose(lines: &[&str]) -> String {
    // Gộp dòng ngắt giữa đoạn thành từng khối: đoạn văn, tiêu đề hoặc gạch đầu dòng.
    let mut blocks: Vec<String> = Vec::new();
    let mut open = false;
    for line in lines {
        let t = line.trim();
        if t.is_empty() {
            open = false;
        } else if open && !t.starts_with("- ") && !t.starts_with('#') {
            if let Some(last) = blocks.last_mut() {
                last.push(' ');
                last.push_str(t);
            }
        } else {
            blocks.push(t.to_string());
            open = !t.starts_with('#');
        }
    }

    let mut out = String::new();
    let mut skipping = false;
    for block in &blocks {
        if block.starts_with('#') {
            let title = block.trim_start_matches('#').trim();
            skipping = SKIP_SECTIONS.contains(&title);
            continue;
        }
        if skipping || SKIP_LINES.iter().any(|p| block.starts_with(p)) {
            continue;
        }
        let bullet = block.strip_prefix("- ");
        let text = plain(bullet.unwrap_or(block));
        // Chỉ lọc gạch đầu dòng: đoạn tóm tắt luôn giữ để không bao giờ rỗng.
        if bullet.is_some() && other_os_only(&text) {
            continue;
        }
        let piece = match bullet {
            Some(_) => format!("- {text}"),
            None => text,
        };
        let sep = if out.is_empty() { "" } else { "\n" };
        // Cắt ở ranh giới khối, không cắt giữa câu.
        if utf16_len(&out) + utf16_len(sep) + utf16_len(&piece) > MAX_NOTES {
            if out.is_empty() {
                return clip(&piece);
            }
            break;
        }
        out.push_str(sep);
        out.push_str(&piece);
    }
    out
}

/// Nhãn đầu dòng (`Linux:`, `macOS, Linux:`) không nhắc tới Windows.
fn other_os_only(text: &str) -> bool {
    let Some((label, _)) = text.split_once(':') else {
        return false;
    };
    OTHER_OS.iter().any(|os| label.starts_with(os)) && !label.contains("Windows")
}

/// Đoạn tóm tắt dài quá giới hạn: cắt ở cuối câu gần nhất.
fn clip(text: &str) -> String {
    let mut len = 0;
    let mut end = 0;
    let mut sentence = 0;
    for (i, c) in text.char_indices() {
        len += c.len_utf16();
        if len > MAX_NOTES {
            break;
        }
        end = i + c.len_utf8();
        if c == '.' && text[end..].starts_with(' ') {
            sentence = end;
        }
    }
    text[..if sentence > 0 { sentence } else { end }].to_string()
}

/// Bỏ mã nội bộ cuối dòng, `**`, dấu nháy ngược và liên kết Markdown.
fn plain(text: &str) -> String {
    let mut s = text.trim();
    while let Some(open) = s.rfind(" (") {
        let inner = &s[open + 2..];
        let Some(inner) = inner.strip_suffix(')') else {
            break;
        };
        if !inner.split(',').all(|p| is_code(p.trim())) {
            break;
        }
        s = s[..open].trim_end();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        let label = &rest[open + 1..];
        // Chỉ là liên kết khi dấu `]` gần nhất đi liền với `(…)`; `[Enter]` là chữ thường, giữ nguyên.
        let link = label.find(['[', ']']).and_then(|end| {
            let url = label[end..].strip_prefix("](")?;
            Some((end, &url[url.find(')')? + 1..]))
        });
        match link {
            Some((end, after)) => {
                out.push_str(&rest[..open]);
                out.push_str(&label[..end]);
                rest = after;
            }
            None => {
                out.push_str(&rest[..=open]);
                rest = label;
            }
        }
    }
    out.push_str(rest);
    out.replace("**", "").replace('`', "")
}

/// `E244`, `#489`, `R2-13`: mã tra cứu, người dùng Store không cần.
fn is_code(s: &str) -> bool {
    let digits = s.trim_start_matches(|c: char| c == '#' || c.is_ascii_uppercase());
    digits.len() < s.len()
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
## [Unreleased]

## [1.2.3] — 2026-01-02

Tóm tắt **mới**, xem [hướng dẫn](docs/a.md).

### Sửa lỗi

- Windows: gõ `chaof` ra `chào`. (E1, #2)
- Linux: chỉ Linux. (E3)
- macOS, Linux: hai hệ khác.
- Linux và Windows: có cả Windows (bản mới).
- Bảng gợi ý hiện nhanh hơn
  trong mọi ứng dụng. (#7)

### Dành cho người phát triển

- Windows: nội bộ.

Chất lượng: 12 %.

**English**

Summary.

### Fixed

- Windows: fixed. (E1, #2)
- macOS: only mac.

### For developers

- Internal.

Quality: 12%.

## [1.2.2] — 2026-01-01

Bản cũ.

**English**

Old.
";

    #[test]
    fn plain_keeps_brackets_that_are_not_links() {
        assert_eq!(
            plain("Bấm [Enter] xem [hướng dẫn](docs/a.md)."),
            "Bấm [Enter] xem hướng dẫn."
        );
        assert_eq!(plain("[a](b) và [c](d)"), "a và c");
        assert_eq!(plain("[[x](y)]"), "[x]");
        assert_eq!(plain("còn dở [x](y"), "còn dở [x](y");
        assert_eq!(plain("mảng [0] (cũ)"), "mảng [0] (cũ)");
    }

    #[test]
    fn keeps_windows_and_common_lines_only() {
        let (vi, en) = notes(SAMPLE, "1.2.3").unwrap();
        assert_eq!(
            vi,
            "Tóm tắt mới, xem hướng dẫn.\n\
             - Windows: gõ chaof ra chào.\n\
             - Linux và Windows: có cả Windows (bản mới).\n\
             - Bảng gợi ý hiện nhanh hơn trong mọi ứng dụng."
        );
        assert_eq!(en, "Summary.\n- Windows: fixed.");
    }

    #[test]
    fn last_entry_and_missing_version() {
        assert_eq!(notes(SAMPLE, "1.2.2").unwrap().1, "Old.");
        assert!(notes(SAMPLE, "1.2").is_err());
        assert!(notes(SAMPLE, "9.9.9").is_err());
    }

    #[test]
    fn missing_english_is_an_error() {
        let one = "## [1.0.0]\n\nChỉ tiếng Việt.\n\n## [0.9.0]\n\nCũ.\n\n**English**\n\nOld.\n";
        assert!(notes(one, "1.0.0").is_err());
    }

    #[test]
    fn limit_cuts_at_block_then_sentence() {
        let line = format!("- Windows: {}", "a".repeat(700));
        let text = compose(&["Đầu.", "", &line, &line, &line]);
        assert_eq!(text.lines().count(), 3);
        assert!(utf16_len(&text) <= MAX_NOTES);

        let long = "Câu dài đủ chữ. ".repeat(200);
        let text = compose(&[&long]);
        assert!(utf16_len(&text) <= MAX_NOTES && text.ends_with("chữ."));

        // Đúng biên 1500 (đơn vị UTF-16) thì không cắt.
        let exact = "😀".repeat(MAX_NOTES / 2);
        assert_eq!(compose(&[&exact]), exact);
    }

    #[test]
    fn real_changelog_is_usable() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../CHANGELOG.md");
        let text = fs::read_to_string(path).unwrap();
        let version = env!("CARGO_PKG_VERSION");
        let (vi, en) = notes(&text, version).unwrap();
        for t in [&vi, &en] {
            assert!(utf16_len(t) <= MAX_NOTES);
            assert!(!t.contains('`') && !t.contains("(E"));
        }
        assert_ne!(vi, en);
    }
}
