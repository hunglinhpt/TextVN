// SPDX-License-Identifier: GPL-3.0-or-later
//! E237 — README và hướng dẫn chỉ được chỉ cho người dùng những thứ bấm vào là chạy.
//!
//! - Link tải trong README trỏ thẳng tệp của MỘT bản đã phát hành (mọi bản là pre-release nên
//!   `/releases/latest` của GitHub trả 404), hai nửa VI và EN cùng bộ link, tên tệp chứa đúng số bản.
//! - Phím Math chưa nối vào hệ điều hành nào (dán công thức, bảng ký hiệu — issue #479) không được
//!   quảng cáo như đang chạy.

use std::collections::BTreeSet;
use std::path::Path;

const DOWNLOAD: &str = "https://github.com/hunglinhpt/TextVN/releases/download/v";
const TAG: &str = "https://github.com/hunglinhpt/TextVN/releases/tag/v";

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Mọi link bắt đầu bằng `prefix`, trả phần sau `prefix` tới ký tự đóng link.
fn links<'a>(md: &'a str, prefix: &str) -> BTreeSet<&'a str> {
    md.match_indices(prefix)
        .map(|(i, _)| {
            let s = &md[i + prefix.len()..];
            &s[..s.find([')', '"', ' ', '\n']).unwrap_or(s.len())]
        })
        .collect()
}

/// Lỗi của bộ link tải trong một nửa README; rỗng = đạt.
fn check_half(half: &str, version: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let found = links(half, DOWNLOAD);
    for l in &found {
        match l.split_once('/') {
            Some((v, file)) if v == version && file.contains(version) => {}
            _ => bad.push(format!("link tải `{l}` không thuộc bản {version}")),
        }
    }
    for need in [
        "-windows-x64.exe",
        "-windows-x64-machine.exe",
        "-windows-arm64.exe",
        "TextVN-portable-",
        "TextVN-mac-v",
        "-linux-x86_64.tar.gz",
        "-linux-aarch64.tar.gz",
        "-linux-riscv64.tar.gz",
    ] {
        if !found.iter().any(|l| l.contains(need)) {
            bad.push(format!("thiếu link tải `{need}`"));
        }
    }
    if half.contains("releases/latest") {
        bad.push("`releases/latest` trả 404 vì mọi bản là pre-release".into());
    }
    bad
}

/// Số bản ở dòng "Bản mới nhất" / "Latest release".
fn stated_version<'a>(half: &'a str, label: &str) -> &'a str {
    let line = half
        .lines()
        .find(|l| l.starts_with(label))
        .unwrap_or_else(|| panic!("README thiếu dòng `{label}`"));
    links(line, TAG)
        .into_iter()
        .next()
        .expect("dòng bản mới nhất phải có link release")
}

#[test]
fn readme_download_links_point_to_one_released_version() {
    let readme = read("README.md");
    let (vi, en) = readme
        .split_once("\n# English\n")
        .expect("README có phần # English");
    let version = stated_version(vi, "Bản mới nhất");
    assert_eq!(
        version,
        stated_version(en, "Latest release"),
        "VI và EN ghi hai bản khác nhau"
    );
    for (name, half) in [("VI", vi), ("EN", en)] {
        assert_eq!(
            check_half(half, version),
            Vec::<String>::new(),
            "README nửa {name}"
        );
    }
    assert_eq!(
        links(vi, DOWNLOAD),
        links(en, DOWNLOAD),
        "VI và EN phải có cùng bộ link tải"
    );

    // Tệp chỉ có sau khi phát hành, nên README được đi sau CHANGELOG đúng một bản (bước B7b).
    let changelog = read("CHANGELOG.md");
    let newest: Vec<&str> = changelog
        .lines()
        .filter_map(|l| l.strip_prefix("## [")?.split(']').next())
        .filter(|v| v.starts_with(|c: char| c.is_ascii_digit()))
        .take(2)
        .collect();
    assert!(
        newest.contains(&version),
        "README đang trỏ bản {version}, CHANGELOG mới nhất là {newest:?}: cập nhật link tải (B7b)"
    );
}

#[test]
fn download_link_check_catches_mixed_or_missing_files() {
    let good = read("README.md");
    let (vi, _) = good.split_once("\n# English\n").unwrap();
    let version = stated_version(vi, "Bản mới nhất");
    // Âm: một tệp còn ở bản cũ; tên tệp lệch thư mục; thiếu hẳn một hệ điều hành; link latest.
    let pkg = format!("{DOWNLOAD}{version}/TextVN-mac-v{version}.pkg");
    assert!(vi.contains(&pkg));
    let old = vi.replacen(&pkg, &format!("{DOWNLOAD}0.0.1/TextVN-mac-v0.0.1.pkg"), 1);
    assert_eq!(check_half(&old, version).len(), 1);
    let mixed = vi.replacen(
        &pkg,
        &format!("{DOWNLOAD}{version}/TextVN-mac-v0.0.1.pkg"),
        1,
    );
    assert_eq!(check_half(&mixed, version).len(), 1);
    assert_eq!(
        check_half(&vi.replace(&pkg, ""), version),
        ["thiếu link tải `TextVN-mac-v`"]
    );
    assert_eq!(
        check_half(&format!("{vi}\nreleases/latest/download/x"), version).len(),
        1
    );
}

/// Dòng nhắc phím Math chưa nối mà không nói rõ là chưa dùng được.
fn unwired_key_claims(md: &str) -> Vec<&str> {
    md.lines()
        .filter(|l| {
            let compact: String = l.chars().filter(|c| !c.is_whitespace()).collect();
            let claims = ["Ctrl+Alt+V", "Ctrl+Alt+Space"]
                .iter()
                .any(|k| compact.contains(k));
            claims && !l.contains("chưa") && !l.contains("not work")
        })
        .collect()
}

#[test]
fn e237_docs_do_not_advertise_unwired_math_keys() {
    for doc in [
        "README.md",
        "docs/user-guide.md",
        "docs/MATH_SCIENCE_GUIDE.md",
        "data/ui/strings.toml",
    ] {
        assert_eq!(
            unwired_key_claims(&read(doc)),
            Vec::<&str>::new(),
            "{doc}: phím này chưa chạy trên hệ điều hành nào (issue #479)"
        );
    }
    // E237: chuỗi giao diện (cửa sổ Hướng dẫn / tooltip 3 OS) không được quảng cáo Smart Paste hoặc sticky math.
    let ui_strings = read("data/ui/strings.toml");
    assert!(
        !ui_strings.contains("Smart Paste"),
        "data/ui/strings.toml: Smart Paste chưa nối ở hệ điều hành nào (issue #479)"
    );
    assert!(
        !ui_strings.contains("sticky math"),
        "data/ui/strings.toml: Ctrl+Shift+M là bật/tắt Math & Science trên Windows, không phải sticky math (issue #479)"
    );
    // Âm/dương/biên của chính phép kiểm: có và không có dấu cách quanh `+`, phím khác không bị bắt.
    assert_eq!(
        unwired_key_claims("| Ctrl + Alt + V | Dán công thức |").len(),
        1
    );
    assert_eq!(
        unwired_key_claims("Đầy đủ trong palette (`Ctrl+Alt+Space`)").len(),
        1
    );
    assert!(unwired_key_claims("**Ctrl + Alt + V** chưa hoạt động").is_empty());
    assert!(unwired_key_claims("**Ctrl + Alt + E** mở Bảng Emoji").is_empty());
}
