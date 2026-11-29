// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-8 (P0-5 §3.2/§5.2, G22) — `cargo xtask hygiene-session`: nghiệp vụ chỉ được viết trong
//! `textvn-session`; adapter chỉ áp lệnh + vẽ.
//!
//! Gate "bánh cóc" (ratchet): đếm các mẫu ĐỊNH NGHĨA nghiệp vụ (`data/hygiene/session_business.tsv`)
//! trong mã nguồn `adapters/` (bỏ `tests/`, `Tests/`, tệp sinh mã) và so với nợ cũ đã ghi
//! (`data/hygiene/session_business_baseline.tsv`):
//! - một (mẫu, tệp) có số đếm TĂNG ⇒ đỏ — thêm nghiệp vụ vào adapter, phải chuyển vào session;
//! - số đếm GIẢM ⇒ xanh, nhắc hạ baseline (`--write-baseline`) — nợ chỉ được giảm.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const RULES: &str = "data/hygiene/session_business.tsv";
const BASELINE: &str = "data/hygiene/session_business_baseline.tsv";
/// Dòng có dấu này là năng lực/giao diện RIÊNG của OS (hoạt ảnh, timeout API OS…), không phải nghiệp vụ
/// — người viết phải ghi tường minh, người review thấy được.
pub const OS_MARK: &str = "hygiene-session: os";

/// Một mẫu nghiệp vụ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub needle: String,
    pub why: String,
}

/// (mã mẫu, tệp) → số lần.
pub type Counts = BTreeMap<(String, String), usize>;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask nằm trong repo")
        .to_path_buf()
}

/// Đọc tệp mẫu: `<id>\t<mẫu>\t<lý do>`, bỏ dòng trống/`#`.
pub fn parse_rules(text: &str) -> Result<Vec<Rule>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(3, '\t');
        let (Some(id), Some(needle)) = (parts.next(), parts.next()) else {
            return Err(format!(
                "{RULES}:{}: thiếu cột (cần <id>\\t<mẫu>\\t<lý do>)",
                i + 1
            ));
        };
        if needle.matches('*').count() > 1 || needle.trim().is_empty() {
            return Err(format!("{RULES}:{}: mẫu rỗng hoặc có hơn một `*`", i + 1));
        }
        out.push(Rule {
            id: id.to_owned(),
            needle: needle.to_owned(),
            why: parts.next().unwrap_or("").to_owned(),
        });
    }
    if out.is_empty() {
        return Err(format!("{RULES}: không có mẫu nào"));
    }
    Ok(out)
}

/// Số dòng của `text` khớp `needle` (chuỗi con; một `*` = đoạn bất kỳ trên cùng dòng).
#[must_use]
pub fn count_matches(text: &str, needle: &str) -> usize {
    match needle.split_once('*') {
        None => text
            .lines()
            .filter(|l| !l.contains(OS_MARK) && l.contains(needle))
            .count(),
        Some((pre, post)) => text
            .lines()
            .filter(|l| !l.contains(OS_MARK))
            .filter(|l| {
                l.find(pre)
                    .is_some_and(|i| l[i + pre.len()..].contains(post))
            })
            .count(),
    }
}

fn scanned(rel: &str) -> bool {
    let ext_ok = [".rs", ".c", ".cpp", ".h", ".swift"]
        .iter()
        .any(|e| rel.ends_with(e));
    let skipped = rel.contains("/tests/")
        || rel.contains("/Tests/")
        || rel.contains("Generated")
        || rel.contains("_generated");
    rel.starts_with("adapters/") && ext_ok && !skipped
}

fn list_adapter_sources(root: &Path) -> Result<Vec<String>, String> {
    let out = std::process::Command::new("git")
        .current_dir(root)
        .args(["ls-files", "adapters"])
        .output()
        .map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        return Err("git ls-files adapters thất bại".into());
    }
    let mut files: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .filter(|f| scanned(f))
        .collect();
    files.sort();
    Ok(files)
}

/// Đếm mọi mẫu trên các tệp (đường dẫn tương đối → nội dung).
#[must_use]
pub fn count_all(rules: &[Rule], files: &[(String, String)]) -> Counts {
    let mut c = Counts::new();
    for (rel, text) in files {
        for r in rules {
            let n = count_matches(text, &r.needle);
            if n > 0 {
                c.insert((r.id.clone(), rel.clone()), n);
            }
        }
    }
    c
}

pub fn parse_baseline(text: &str) -> Result<Counts, String> {
    let mut c = Counts::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('\t').collect();
        let [id, rel, n] = parts[..] else {
            return Err(format!("{BASELINE}:{}: cần <id>\\t<tệp>\\t<số>", i + 1));
        };
        let n: usize = n
            .parse()
            .map_err(|_| format!("{BASELINE}:{}: số không hợp lệ `{n}`", i + 1))?;
        c.insert((id.to_owned(), rel.to_owned()), n);
    }
    Ok(c)
}

#[must_use]
pub fn format_baseline(c: &Counts) -> String {
    let mut s = String::from(
        "# data/hygiene/session_business_baseline.tsv — SF-8: nợ nghiệp vụ còn lại trong adapters/\n\
         # (chờ SF-10 xoá). Sinh bằng `cargo xtask hygiene-session --write-baseline`; CHỈ được giảm.\n",
    );
    for ((id, rel), n) in c {
        s.push_str(&format!("{id}\t{rel}\t{n}\n"));
    }
    s
}

/// So số đếm hiện tại với baseline: (vi phạm — tăng, ghi chú — giảm).
#[must_use]
pub fn compare(now: &Counts, base: &Counts, rules: &[Rule]) -> (Vec<String>, Vec<String>) {
    let why = |id: &str| {
        rules
            .iter()
            .find(|r| r.id == id)
            .map_or("", |r| r.why.as_str())
            .to_owned()
    };
    let mut bad = Vec::new();
    let mut notes = Vec::new();
    for ((id, rel), &n) in now {
        let b = base.get(&(id.clone(), rel.clone())).copied().unwrap_or(0);
        if n > b {
            bad.push(format!("{rel}: `{id}` {b} → {n} — {}", why(id)));
        } else if n < b {
            notes.push(format!("{rel}: `{id}` {b} → {n}"));
        }
    }
    for ((id, rel), &b) in base {
        if !now.contains_key(&(id.clone(), rel.clone())) {
            notes.push(format!("{rel}: `{id}` {b} → 0"));
        }
    }
    (bad, notes)
}

pub fn run(write_baseline: bool) -> Result<(), String> {
    let root = repo_root();
    let rules_text =
        fs::read_to_string(root.join(RULES)).map_err(|e| format!("đọc {RULES}: {e}"))?;
    let rules = parse_rules(&rules_text)?;
    let mut files = Vec::new();
    for rel in list_adapter_sources(&root)? {
        if let Ok(text) = fs::read_to_string(root.join(&rel)) {
            files.push((rel, text));
        }
    }
    let now = count_all(&rules, &files);
    if write_baseline {
        fs::write(root.join(BASELINE), format_baseline(&now))
            .map_err(|e| format!("ghi {BASELINE}: {e}"))?;
        println!(
            "hygiene-session: đã ghi baseline ({} mục nợ, {} tệp adapter)",
            now.len(),
            files.len()
        );
        return Ok(());
    }
    let base_text =
        fs::read_to_string(root.join(BASELINE)).map_err(|e| format!("đọc {BASELINE}: {e}"))?;
    let base = parse_baseline(&base_text)?;
    let (bad, notes) = compare(&now, &base, &rules);
    if !bad.is_empty() {
        return Err(format!(
            "SF-8/G22: nghiệp vụ MỚI trong adapters/ — đưa vào textvn-session (adapter chỉ áp lệnh + vẽ):\n  {}",
            bad.join("\n  ")
        ));
    }
    for n in &notes {
        println!("  giảm nợ: {n}");
    }
    if !notes.is_empty() {
        println!("  ⇒ hạ baseline: cargo xtask hygiene-session --write-baseline");
    }
    println!(
        "hygiene-session: OK ({} mẫu, {} tệp adapter, {} mục nợ cũ, 0 thêm mới)",
        rules.len(),
        files.len(),
        now.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Vec<Rule> {
        parse_rules("# c\nplan\tfn plan_key(\tcompose\ntime\tconst *_MS: \ttiming\n").unwrap()
    }

    #[test]
    fn sf8_matches_definitions_and_wildcard_on_one_line() {
        assert_eq!(
            count_matches("fn plan_key(a)\nplan_key(x)\n", "fn plan_key("),
            1
        );
        assert_eq!(
            count_matches(
                "pub const IDLE_MS: u32 = 1;\nconst X: u32 = 2;\n",
                "const *_MS: "
            ),
            1
        );
        // `*` không vượt dòng.
        assert_eq!(count_matches("const A\n_MS: u32\n", "const *_MS: "), 0);
        // Dấu năng lực OS tường minh ⇒ không tính.
        assert_eq!(
            count_matches(
                "const FADE_MS: u32 = 120; // hygiene-session: os (hoạt ảnh)\n",
                "const *_MS: "
            ),
            0
        );
    }

    #[test]
    fn sf8_ratchet_fails_on_growth_and_notes_reduction() {
        let r = rules();
        let base =
            parse_baseline("plan\tadapters/x/src/a.rs\t1\ntime\tadapters/y/src/b.c\t2\n").unwrap();
        let files = vec![
            (
                "adapters/x/src/a.rs".to_owned(),
                "fn plan_key(\nfn plan_key(\n".to_owned(),
            ),
            (
                "adapters/y/src/b.c".to_owned(),
                "const A_MS: 1\n".to_owned(),
            ),
        ];
        let now = count_all(&r, &files);
        let (bad, notes) = compare(&now, &base, &r);
        assert_eq!(bad.len(), 1, "{bad:?}");
        assert!(bad[0].contains("`plan` 1 → 2"));
        assert_eq!(notes.len(), 1, "{notes:?}");
        // Tệp mới thêm nghiệp vụ (không có trong baseline) ⇒ đỏ.
        let files = vec![(
            "adapters/z/src/new.swift".to_owned(),
            "fn plan_key(\n".to_owned(),
        )];
        let (bad, _) = compare(&count_all(&r, &files), &Counts::new(), &r);
        assert_eq!(bad.len(), 1);
        // Baseline ghi ra rồi đọc lại khớp.
        assert_eq!(parse_baseline(&format_baseline(&now)).unwrap(), now);
    }

    #[test]
    fn sf8_scans_only_adapter_sources() {
        assert!(scanned("adapters/windows-tsf/src/compose.rs"));
        assert!(scanned("adapters/macos-imk/Sources/IMKLib/Marked.swift"));
        assert!(!scanned("adapters/linux-common/tests/test_compose.c"));
        assert!(!scanned("adapters/macos-imk/Tests/IMKLibTests/X.swift"));
        assert!(!scanned(
            "adapters/macos-imk/Sources/IMKLib/UiStringsGenerated.swift"
        ));
        assert!(!scanned(
            "adapters/linux-common/include/ui_strings_generated.h"
        ));
        assert!(!scanned("session/src/compose.rs"));
        assert!(!scanned("adapters/linux-ibus/README.md"));
    }

    #[test]
    fn sf8_real_rules_file_parses() {
        let text = fs::read_to_string(repo_root().join(RULES)).unwrap();
        let r = parse_rules(&text).unwrap();
        assert!(r.len() >= 20, "{}", r.len());
        assert!(r.iter().all(|x| !x.why.is_empty()), "mọi mẫu cần lý do");
    }
}
