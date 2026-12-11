// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn check-file` — SEL-4c (P0-9 §3): kiểm tra & sửa chính tả/ngữ pháp cả TỆP văn bản, gọi từ menu
//! chuột phải của trình quản lý tệp trên Linux (KDE Dolphin service menu, mục "Mở bằng" của GNOME/Xfce…).
//!
//! Một nguồn nghiệp vụ (G22): `textvn_session::document` — cùng đường SEL-1 với Ctrl+Shift+F7 trên 3 OS.
//! Chỉ áp mục `auto_fixable` (D7, không có bảng xem trước). **Không bao giờ ghi đè tệp gốc**: bản đã sửa
//! ghi cạnh tệp gốc (`ten.textvn.txt`, trùng tên ⇒ `ten.textvn-2.txt`…). G8: không log chữ — chỉ in số lỗi
//! và đường dẫn; danh sách gợi ý chỉ in ra terminal của chính người dùng khi họ chạy tay.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use textvn_session::document::{
    document_apply_safe, document_check, DocumentPolicy, DocumentReport, DocumentStatus,
};

/// Trần kích thước tệp đọc vào (byte) — 200 000 ký tự × 4 byte; lớn hơn ⇒ báo quá dài, không đọc cả tệp.
const MAX_FILE_BYTES: u64 = 800_000;
/// Số gợi ý in tối đa mỗi tệp.
const MAX_PRINT: usize = 50;

/// Kết quả xử lý một tệp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileOutcome {
    /// Không có lỗi.
    Clean,
    /// Có lỗi nhưng không có sửa an toàn (chỉ gợi ý) — không ghi tệp.
    SuggestionsOnly { suggestions: usize },
    /// Đã ghi bản sửa.
    Fixed {
        out: PathBuf,
        fixed: usize,
        suggestions: usize,
    },
    /// Lỗi đọc/ghi, không phải UTF-8, quá dài.
    Error(String),
}

/// Đường dẫn bản đã sửa cạnh `src`, không trùng tệp đã có: `a.txt` ⇒ `a.textvn.txt` ⇒ `a.textvn-2.txt`…
#[must_use]
pub fn output_path(src: &Path, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let dir = src.parent().unwrap_or_else(|| Path::new(""));
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "textvn".to_owned());
    let ext = src
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let mut n = 1u32;
    loop {
        let tag = if n == 1 {
            "textvn".to_owned()
        } else {
            format!("textvn-{n}")
        };
        let cand = dir.join(format!("{stem}.{tag}{ext}"));
        if !exists(&cand) || n >= 999 {
            return cand;
        }
        n += 1;
    }
}

/// Kiểm tra `text` (cả tệp — không phải mảnh giữa câu). Trả báo cáo + bản đã áp mục an toàn (nếu có).
#[must_use]
pub fn check_text(text: &str, auto_capitalize: bool) -> (DocumentReport, Option<String>) {
    let policy = DocumentPolicy {
        auto_capitalize,
        fragment_start: false,
        ..DocumentPolicy::default()
    };
    let report = document_check(text, &policy);
    let fixed = document_apply_safe(text, &report);
    (report, fixed)
}

fn process(src: &Path, auto_capitalize: bool, verbose: bool) -> FileOutcome {
    match std::fs::metadata(src) {
        Ok(m) if !m.is_file() => return FileOutcome::Error("không phải tệp".into()),
        Ok(m) if m.len() > MAX_FILE_BYTES => {
            return FileOutcome::Error("tệp quá dài (tối đa 200.000 ký tự)".into())
        }
        Ok(_) => {}
        Err(e) => return FileOutcome::Error(format!("không đọc được: {e}")),
    }
    let bytes = match std::fs::read(src) {
        Ok(b) => b,
        Err(e) => return FileOutcome::Error(format!("không đọc được: {e}")),
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return FileOutcome::Error("không phải văn bản UTF-8".into());
    };
    let (report, fixed) = check_text(&text, auto_capitalize);
    if report.status == DocumentStatus::TooLong {
        return FileOutcome::Error("tệp quá dài (tối đa 200.000 ký tự)".into());
    }
    let safe = if fixed.is_some() {
        report.safe_fix_count()
    } else {
        0
    };
    let suggestions = report.edits.len() - safe;
    if verbose {
        print_suggestions(&text, &report, safe > 0);
    }
    let Some(fixed) = fixed else {
        return if suggestions == 0 {
            FileOutcome::Clean
        } else {
            FileOutcome::SuggestionsOnly { suggestions }
        };
    };
    let out = output_path(src, |p| p.exists());
    match std::fs::write(&out, fixed) {
        Ok(()) => FileOutcome::Fixed {
            out,
            fixed: safe,
            suggestions,
        },
        Err(e) => FileOutcome::Error(format!("không ghi được bản sửa: {e}")),
    }
}

/// In các mục chỉ-gợi-ý (người dùng tự chạy trong terminal — không phải log, G8).
fn print_suggestions(text: &str, report: &DocumentReport, safe_applied: bool) {
    let mut shown = 0usize;
    for e in &report.edits {
        if safe_applied && e.auto_fixable && e.replacement.is_some() {
            continue;
        }
        if shown == MAX_PRINT {
            println!("    …");
            break;
        }
        let line = text[..e.byte_start].matches('\n').count() + 1;
        let mut s = format!("    dòng {line}: «{}»", e.original);
        if let Some(r) = e.replacement.as_deref() {
            let _ = write!(s, " → «{r}»");
        }
        let _ = write!(s, " — {}", e.message);
        println!("{s}");
        shown += 1;
    }
}

fn summary_line(name: &str, o: &FileOutcome) -> String {
    match o {
        FileOutcome::Clean => format!("{name}: không thấy lỗi."),
        FileOutcome::SuggestionsOnly { suggestions } => {
            format!("{name}: không có lỗi tự sửa được, {suggestions} gợi ý cần bạn xem.")
        }
        FileOutcome::Fixed {
            out,
            fixed,
            suggestions,
        } => {
            let out_name = out
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let mut s = format!("{name}: đã sửa {fixed} lỗi, lưu thành {out_name}");
            if *suggestions > 0 {
                let _ = write!(s, " ({suggestions} gợi ý cần bạn xem)");
            }
            s.push('.');
            s
        }
        FileOutcome::Error(e) => format!("{name}: {e}."),
    }
}

/// Thông báo màn hình (file manager không có terminal). `notify-send` có sẵn trên desktop Linux; thiếu ⇒ bỏ qua.
fn notify(body: &str, error: bool) {
    let _ = std::process::Command::new("notify-send")
        .args([
            "--app-name=TextVN",
            "--icon=textvn_v",
            if error {
                "--urgency=normal"
            } else {
                "--urgency=low"
            },
            "TextVN — Kiểm tra chính tả",
            body,
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// `textvn check-file [--notify] <tệp...>` — exit 0 sạch/đã sửa hết · 1 còn gợi ý cần xem · 2 lỗi dùng/đọc-ghi.
pub fn cmd_check_file(rest: &[String]) -> i32 {
    let mut notify_on = false;
    let mut files = Vec::new();
    for a in rest {
        match a.as_str() {
            "--notify" => notify_on = true,
            "--help" | "-h" => {
                println!("dùng: textvn check-file [--notify] <tệp...>");
                return 0;
            }
            s if s.starts_with("--") => {
                eprintln!("error: cờ lạ `{s}`");
                return 2;
            }
            s => files.push(PathBuf::from(s)),
        }
    }
    if files.is_empty() {
        eprintln!("dùng: textvn check-file [--notify] <tệp...>");
        return 2;
    }
    // D16 (bỏ L6 khi IME tự viết hoa) chỉ dành cho chữ bộ gõ vừa gõ; tệp có sẵn thì kiểm cả viết hoa đầu câu.
    let auto_cap = false;
    let mut code = 0;
    let mut lines = Vec::new();
    let mut any_error = false;
    for f in &files {
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| f.display().to_string());
        let o = process(f, auto_cap, !notify_on);
        match &o {
            FileOutcome::Error(_) => {
                any_error = true;
                code = 2;
            }
            FileOutcome::SuggestionsOnly { .. }
            | FileOutcome::Fixed {
                suggestions: 1.., ..
            } if code == 0 => code = 1,
            _ => {}
        }
        let line = summary_line(&name, &o);
        println!("{line}");
        lines.push(line);
    }
    if notify_on {
        notify(&lines.join("\n"), any_error);
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_path_never_overwrites() {
        let src = Path::new("/tmp/x/bai viet.md");
        assert_eq!(
            output_path(src, |_| false),
            PathBuf::from("/tmp/x/bai viet.textvn.md")
        );
        let taken = |p: &Path| p.ends_with("bai viet.textvn.md");
        assert_eq!(
            output_path(src, taken),
            PathBuf::from("/tmp/x/bai viet.textvn-2.md")
        );
        assert_eq!(
            output_path(Path::new("ghichu"), |_| false),
            PathBuf::from("ghichu.textvn")
        );
        assert_ne!(output_path(src, |_| false), src);
    }

    /// Cùng ca với Ctrl+Shift+F7 (C `test_document_fix_selection_pnb`, Rust `selection::tests`).
    #[test]
    fn check_text_pnb() {
        let (r, fixed) = check_text("Tôi tôi đi học .", true);
        assert_eq!(fixed.as_deref(), Some("Tôi đi học."));
        assert_eq!(r.safe_fix_count(), 2);

        let (r, fixed) = check_text(
            "Hôm nay trời đẹp.\nTôi đi học tại https://example.com/a.b.\n",
            true,
        );
        assert!(fixed.is_none());
        assert!(r.edits.is_empty());

        // D7: dấu phẩy cuối câu chỉ là gợi ý — không tự áp.
        let (r, fixed) = check_text("Tôi đi học,", false);
        assert!(fixed.is_none());
        assert!(!r.edits.is_empty());

        // Cả tệp không do bộ gõ viết ⇒ viết hoa đầu câu được sửa (D16 chỉ áp cho chữ IME vừa gõ).
        let (_, fixed) = check_text("tôi đi học. hôm nay vui.", false);
        assert_eq!(fixed.as_deref(), Some("Tôi đi học. Hôm nay vui."));

        let (_, fixed) = check_text("", false);
        assert!(fixed.is_none());
    }

    #[test]
    fn process_writes_sibling_and_keeps_original() {
        let dir = std::env::temp_dir().join(format!("textvn-check-file-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("a.txt");
        std::fs::write(&src, "Tôi tôi đi học .\nCâu này cần xem,").unwrap();
        let FileOutcome::Fixed {
            out,
            fixed,
            suggestions,
        } = process(&src, true, false)
        else {
            panic!("phải có bản sửa");
        };
        assert_eq!(out, dir.join("a.textvn.txt"));
        assert_eq!(fixed, 2);
        assert!(suggestions >= 1);
        assert_eq!(
            std::fs::read_to_string(&src).unwrap(),
            "Tôi tôi đi học .\nCâu này cần xem,"
        );
        assert!(std::fs::read_to_string(&out)
            .unwrap()
            .starts_with("Tôi đi học.\n"));
        // Chạy lần hai không ghi đè bản trước.
        let FileOutcome::Fixed { out: out2, .. } = process(&src, true, false) else {
            panic!("phải có bản sửa");
        };
        assert_eq!(out2, dir.join("a.textvn-2.txt"));

        std::fs::write(dir.join("bin.txt"), [0xffu8, 0xfe, 0x00]).unwrap();
        assert!(matches!(
            process(&dir.join("bin.txt"), true, false),
            FileOutcome::Error(_)
        ));
        assert!(matches!(
            process(&dir.join("khong-co.txt"), true, false),
            FileOutcome::Error(_)
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
