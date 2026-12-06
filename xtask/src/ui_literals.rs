// SPDX-License-Identifier: GPL-3.0-or-later
//! AUDIT-110 (G22) — `cargo xtask ui-literals`: gate "bánh cóc" cho chữ giao diện tiếng Việt VIẾT CỨNG trong mã
//! giao diện của từng OS (khay Win32, TSF, SwiftUI, IMK, GTK, IBus, Fcitx5).
//!
//! Nguồn đúng của chữ giao diện là `data/ui/strings.toml` (+ `settings_model.toml`) → hằng sinh mã cho 3 OS.
//! `check-ui` đã bắt chữ ĐÃ có trong `strings.toml` mà còn chép tay; gate này giữ phần CHƯA chuyển không tăng:
//! số chuỗi có chữ tiếng Việt của mỗi thư mục (bỏ tệp sinh mã, `tests/`, `Tests/`) chỉ được GIẢM so với
//! `data/hygiene/ui_literals_baseline.tsv`. Chuyển chữ sang `strings.toml` ⇒ số giảm ⇒ `--write-baseline`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const BASELINE: &str = "data/hygiene/ui_literals_baseline.tsv";

/// Thư mục mã giao diện theo OS.
pub const UI_DIRS: &[&str] = &[
    "tray/src",
    "adapters/windows-tsf/src",
    "adapters/macos-app/Sources",
    "adapters/macos-imk/Sources",
    "adapters/linux-settings/src",
    "adapters/linux-ibus/src",
    "adapters/linux-fcitx5/src",
    "adapters/linux-common/src",
];

const VI_LETTERS: &str = "àáảãạăằắẳẵặâầấẩẫậèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵđÀÁẢÃẠĂẰẮẲẴẶÂẦẤẨẪẬÈÉẺẼẸÊỀẾỂỄỆÌÍỈĨỊÒÓỎÕỌÔỒỐỔỖỘƠỜỚỞỠỢÙÚỦŨỤƯỪỨỬỮỰỲÝỶỸỴĐ";

/// Số chuỗi `"…"` (trên một dòng) có chữ cái tiếng Việt có dấu, bỏ dòng chú thích (`//`, `/*`, `*`, `#`).
pub fn count_vi_literals(src: &str) -> usize {
    let mut n = 0;
    for line in src.lines() {
        let t = line.trim_start();
        if t.starts_with("//") || t.starts_with("/*") || t.starts_with('*') || t.starts_with('#') {
            continue;
        }
        // Tách theo dấu `"` (bỏ `\"` trong chuỗi): phần lẻ là nội dung chuỗi.
        let cleaned = line.replace("\\\"", "");
        for (i, part) in cleaned.split('"').enumerate() {
            if i % 2 == 1 && part.chars().any(|c| VI_LETTERS.contains(c)) {
                n += 1;
            }
        }
    }
    n
}

fn walk(dir: &Path, out: &mut usize) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if name == "tests" || name == "Tests" {
                continue;
            }
            walk(&p, out);
        } else if !name.to_ascii_lowercase().contains("generated")
            && ["rs", "c", "cpp", "h", "swift"]
                .iter()
                .any(|ext| name.ends_with(&format!(".{ext}")))
        {
            if let Ok(s) = fs::read_to_string(&p) {
                // Chỉ mã chạy thật: bỏ module test nội tuyến của Rust (thông báo assert không phải chữ giao diện).
                let prod = if name.ends_with(".rs") {
                    s.find("#[cfg(test)]\nmod tests")
                        .or_else(|| s.find("#[cfg(test)]\r\nmod tests"))
                        .map_or(s.as_str(), |i| &s[..i])
                } else {
                    s.as_str()
                };
                *out += count_vi_literals(prod);
            }
        }
    }
}

/// Số đếm hiện tại theo thư mục.
pub fn current(root: &Path) -> BTreeMap<String, usize> {
    UI_DIRS
        .iter()
        .map(|d| {
            let mut n = 0;
            walk(&root.join(d), &mut n);
            ((*d).to_string(), n)
        })
        .collect()
}

pub fn parse_baseline(text: &str) -> BTreeMap<String, usize> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let (d, n) = l.split_once('\t')?;
            Some((d.to_string(), n.trim().parse().ok()?))
        })
        .collect()
}

pub fn format_baseline(c: &BTreeMap<String, usize>) -> String {
    let mut s = String::from(
        "# data/hygiene/ui_literals_baseline.tsv — AUDIT-110 (G22): chữ giao diện tiếng Việt còn viết cứng\n\
         # theo thư mục (chưa chuyển sang data/ui/strings.toml). Sinh bằng `cargo xtask ui-literals --write-baseline`;\n\
         # CHỈ được giảm.\n",
    );
    for (d, n) in c {
        s.push_str(&format!("{d}\t{n}\n"));
    }
    s
}

/// (thư mục tăng, thư mục giảm).
pub fn compare(
    base: &BTreeMap<String, usize>,
    now: &BTreeMap<String, usize>,
) -> (Vec<String>, Vec<String>) {
    let mut up = Vec::new();
    let mut down = Vec::new();
    for (d, &n) in now {
        let b = base.get(d).copied().unwrap_or(0);
        if n > b {
            up.push(format!("{d}: {b} → {n}"));
        } else if n < b {
            down.push(format!("{d}: {b} → {n}"));
        }
    }
    (up, down)
}

pub fn run(write_baseline: bool) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("không tìm thấy gốc repo")?;
    let now = current(root);
    let path = root.join(BASELINE);
    if write_baseline {
        fs::write(&path, format_baseline(&now)).map_err(|e| e.to_string())?;
        println!(
            "ui-literals: đã ghi {BASELINE} ({} chuỗi)",
            now.values().sum::<usize>()
        );
        return Ok(());
    }
    let base = parse_baseline(&fs::read_to_string(&path).map_err(|e| format!("{BASELINE}: {e}"))?);
    let (up, down) = compare(&base, &now);
    for d in &down {
        println!("  giảm  {d} — chạy `cargo xtask ui-literals --write-baseline` để hạ mốc");
    }
    if !up.is_empty() {
        return Err(format!(
            "AUDIT-110/G22: chữ giao diện viết cứng TĂNG — thêm chuỗi vào data/ui/strings.toml rồi dùng hằng sinh mã \
             (Rust ui_strings_generated::*, C TV_UI_*, Swift UiStrings.*):\n  {}",
            up.join("\n  ")
        ));
    }
    println!(
        "ui-literals: OK ({} chuỗi viết cứng còn lại, không tăng)",
        now.values().sum::<usize>()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dương: đếm đúng chuỗi có dấu; âm: chuỗi ASCII, chú thích, `\"` trong chuỗi không đếm; biên: hai chuỗi một dòng.
    #[test]
    fn audit110_dem_chuoi_viet_cung() {
        assert_eq!(count_vi_literals(r#"let a = "Bật gõ";"#), 1);
        assert_eq!(count_vi_literals(r#"f("Hướng dẫn", "Thông tin")"#), 2);
        assert_eq!(count_vi_literals(r#"let a = "ascii only";"#), 0);
        assert_eq!(count_vi_literals("// \"Bật gõ\" trong chú thích"), 0);
        assert_eq!(count_vi_literals(r#"x("say \"hi\"", "Đóng")"#), 1);
    }

    /// Âm: thư mục tăng ⇒ báo; giảm ⇒ ghi chú; thư mục mới chưa có mốc ⇒ coi mốc 0.
    #[test]
    fn audit110_banh_coc_chi_duoc_giam() {
        let base = parse_baseline("# c\ntray/src\t10\nadapters/x\t5\n");
        let now: BTreeMap<String, usize> =
            [("tray/src".into(), 11), ("adapters/x".into(), 4)].into();
        let (up, down) = compare(&base, &now);
        assert_eq!(up, vec!["tray/src: 10 → 11"]);
        assert_eq!(down, vec!["adapters/x: 5 → 4"]);
        assert_eq!(parse_baseline(&format_baseline(&now)), now);
    }

    /// Gate thật trên repo: không thư mục nào tăng so với mốc đã ghi.
    #[test]
    fn audit110_repo_khong_tang() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let base = parse_baseline(&fs::read_to_string(root.join(BASELINE)).unwrap());
        let (up, _) = compare(&base, &current(root));
        assert!(up.is_empty(), "{up:?}");
    }
}
