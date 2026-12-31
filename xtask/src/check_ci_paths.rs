// SPDX-License-Identifier: GPL-3.0-or-later
//! E121 (lớp lỗi R2-163): workflow CI có bộ lọc `paths:` phải phủ MỌI crate workspace mà nó build.
//!
//! - R2-163: ci-macos thiếu `math/**`.
//! - E121: sau khi macOS chạy bằng `textvn-session` (SF-16), ci-macos / ci-deb / ci-aur thiếu `session/**` (và vài crate
//!   khác trong đồ thị phụ thuộc của `textvn-ffi`) ⇒ commit chỉ sửa session KHÔNG chạy CI của nền tảng dùng nó.
//!
//! Gate: với mỗi workflow có lọc và crate gốc nó build, lấy closure phụ thuộc `path = "…"` (không tính dev-dependencies —
//! các workflow này không chạy test của crate gốc), rồi buộc từng danh sách `paths:` (`push` lẫn `pull_request`) phủ
//! thư mục của mọi crate trong closure. Không tìm thấy danh sách nào ⇒ ĐỎ (E94: gate quét 0 đối tượng phải đỏ).

use std::collections::BTreeSet;
use std::path::Path;

/// Workflow có lọc `paths:` → crate gốc (thư mục, tính từ gốc repo) mà workflow build.
const WORKFLOWS: &[(&str, &[&str])] = &[
    // staticlib engine (ffi) + replay corpus (cli).
    ("ci-macos", &["ffi", "cli"]),
    // debian/rules và PKGBUILD: `cargo build -p textvn-ffi` + `-p textvn-cli`.
    ("ci-deb", &["ffi", "cli"]),
    ("ci-aur", &["ffi", "cli"]),
    ("ci-wayland", &["adapters/linux-wayland-im"]),
];

/// Chuẩn hoá đường dẫn tương đối kiểu `a/b/../c` ⇒ `a/c` (dấu `/`).
fn normalize(p: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for part in p.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            x => out.push(x),
        }
    }
    out.join("/")
}

/// Các phụ thuộc `path = "…"` (không phải dev) trong một `Cargo.toml`, trả đường dẫn tương đối của crate đích.
#[must_use]
pub fn path_deps(crate_dir: &str, cargo_toml: &str) -> Vec<String> {
    let mut deps = Vec::new();
    let mut in_deps = false;
    for raw in cargo_toml.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            let h = line.trim_matches(|c| c == '[' || c == ']');
            in_deps = h.contains("dependencies") && !h.contains("dev-dependencies");
            continue;
        }
        if !in_deps || line.starts_with('#') {
            continue;
        }
        let Some(i) = line.find("path") else {
            continue;
        };
        let rest = line[i + 4..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            continue;
        };
        let body = &rest[1..];
        let Some(end) = body.find(q) else {
            continue;
        };
        deps.push(normalize(&format!("{crate_dir}/{}", &body[..end])));
    }
    deps
}

/// Closure phụ thuộc (gồm cả crate gốc) — thư mục tương đối tính từ `root`.
pub fn crate_closure(root: &Path, roots: &[&str]) -> Result<BTreeSet<String>, String> {
    let mut seen = BTreeSet::new();
    let mut todo: Vec<String> = roots.iter().map(|r| normalize(r)).collect();
    while let Some(dir) = todo.pop() {
        if !seen.insert(dir.clone()) {
            continue;
        }
        let manifest = root.join(&dir).join("Cargo.toml");
        let text = std::fs::read_to_string(&manifest)
            .map_err(|e| format!("không đọc được {}: {e}", manifest.display()))?;
        for d in path_deps(&dir, &text) {
            if !seen.contains(&d) {
                todo.push(d);
            }
        }
    }
    Ok(seen)
}

/// Các danh sách `paths:` dưới `on.push` / `on.pull_request` của một workflow: `(sự kiện, mẫu)`.
#[must_use]
pub fn filter_lists(yaml: &str) -> Vec<(String, Vec<String>)> {
    let mut lists: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_on = false;
    let mut event: Option<String> = None;
    let mut collecting = false;
    for raw in yaml.lines() {
        if raw.trim().is_empty() || raw.trim_start().starts_with('#') {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        let line = raw.trim();
        if indent == 0 {
            in_on = line == "on:";
            event = None;
            collecting = false;
            continue;
        }
        if !in_on {
            continue;
        }
        if indent == 2 {
            collecting = false;
            event = line.strip_suffix(':').map(str::to_owned);
            continue;
        }
        if indent == 4 {
            collecting = line == "paths:";
            if collecting {
                if let Some(ev) = &event {
                    lists.push((ev.clone(), Vec::new()));
                }
            }
            continue;
        }
        if collecting {
            if let Some(item) = line.strip_prefix("- ") {
                let item = item.trim().trim_matches(|c| c == '"' || c == '\'');
                if let Some((_, l)) = lists.last_mut() {
                    l.push(item.to_owned());
                }
            }
        }
    }
    lists
}

/// `dir` có được một mẫu `x/**` (hoặc `**`) trong `patterns` phủ không.
#[must_use]
pub fn covered(dir: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|p| {
        if p == "**" {
            return true;
        }
        p.strip_suffix("/**")
            .is_some_and(|prefix| dir == prefix || dir.starts_with(&format!("{prefix}/")))
    })
}

/// Thiếu sót của một workflow: `(sự kiện, thư mục crate không được phủ)`.
pub fn missing(yaml: &str, closure: &BTreeSet<String>) -> Result<Vec<(String, String)>, String> {
    let lists = filter_lists(yaml);
    if lists.is_empty() {
        return Err(
            "không thấy danh sách `paths:` nào dưới `on:` (E94: gate quét 0 đối tượng phải đỏ)"
                .into(),
        );
    }
    let mut out = Vec::new();
    for (ev, pats) in &lists {
        for dir in closure {
            if !covered(dir, pats) {
                out.push((ev.clone(), dir.clone()));
            }
        }
    }
    Ok(out)
}

/// `cargo xtask check-ci-paths`.
pub fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("không tìm được gốc repo")?;
    let mut problems = Vec::new();
    let mut crates = 0usize;
    for (wf, roots) in WORKFLOWS {
        let file = root.join(".github/workflows").join(format!("{wf}.yml"));
        let yaml = std::fs::read_to_string(&file)
            .map_err(|e| format!("không đọc được {}: {e}", file.display()))?;
        let closure = crate_closure(root, roots)?;
        crates += closure.len();
        match missing(&yaml, &closure) {
            Ok(m) => {
                for (ev, dir) in m {
                    problems.push(format!("  {wf}.yml on.{ev}.paths thiếu \"{dir}/**\""));
                }
            }
            Err(e) => problems.push(format!("  {wf}.yml: {e}")),
        }
    }
    if problems.is_empty() {
        println!(
            "check-ci-paths: OK ({} workflow có lọc, {crates} crate-trong-closure đều được phủ)",
            WORKFLOWS.len()
        );
        Ok(())
    } else {
        Err(format!(
            "check-ci-paths (E121/R2-163): bộ lọc `paths:` không phủ crate mà workflow build — commit chỉ sửa crate đó sẽ \
             KHÔNG chạy CI:\n{}",
            problems.join("\n")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YAML: &str = "name: x\non:\n  push:\n    branches: [main]\n    paths:\n      - \"core/**\"\n      # chú thích\n      - 'ffi/**'\n  pull_request:\n    paths:\n      - \"core/**\"\n  workflow_dispatch:\n\njobs:\n  a:\n    paths:\n      - \"không/tính/**\"\n";

    #[test]
    fn doc_danh_sach_paths_push_va_pr() {
        let l = filter_lists(YAML);
        assert_eq!(l.len(), 2, "{l:?}");
        assert_eq!(
            l[0],
            ("push".into(), vec!["core/**".into(), "ffi/**".into()])
        );
        assert_eq!(l[1], ("pull_request".into(), vec!["core/**".into()]));
    }

    #[test]
    fn thieu_thu_muc_bi_bao_theo_tung_su_kien() {
        let closure: BTreeSet<String> = ["core", "ffi", "session"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let m = missing(YAML, &closure).unwrap();
        assert!(m.contains(&("push".into(), "session".into())), "{m:?}");
        assert!(m.contains(&("pull_request".into(), "ffi".into())), "{m:?}");
        assert!(!m.contains(&("push".into(), "core".into())));
    }

    #[test]
    fn khong_co_paths_la_do() {
        assert!(missing("on:\n  push:\n    branches: [main]\n", &BTreeSet::new()).is_err());
    }

    #[test]
    fn mau_phu_thu_muc_con_va_khong_phu_tien_to_gia() {
        let pats = vec!["adapters/**".to_owned()];
        assert!(covered("adapters/linux-wayland-im", &pats));
        assert!(!covered("adapters-x", &pats));
        assert!(!covered("core", &pats));
    }

    #[test]
    fn path_deps_bo_dev_va_chuan_hoa() {
        let toml = "[package]\nname=\"x\"\n[dependencies]\na = { path = \"../core\" }\nb = \"1\"\n[dev-dependencies]\nc = { path = \"../dev\" }\n[target.'cfg(unix)'.dependencies]\nd = { path = '../strategy', optional = true }\n";
        assert_eq!(
            path_deps("ffi", toml),
            vec!["core".to_owned(), "strategy".to_owned()]
        );
    }

    /// Gate trên repo thật: closure của ffi phải có session (crate mà E121 bỏ sót) — chặn closure rỗng/sai.
    #[test]
    fn closure_ffi_that_co_session_va_core() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let c = crate_closure(root, &["ffi"]).unwrap();
        for need in ["ffi", "core", "session", "config"] {
            assert!(c.contains(need), "thiếu {need}: {c:?}");
        }
    }

    /// E271 (#545): ci-windows và ci-linux bỏ qua commit B7b chỉ chạm packaging/homebrew & packaging/arch,
    /// còn ci-macos giữ runner macos-26-intel cho package-candidate và perf-3-abs (giảm kẹt arm64).
    #[test]
    fn e271_windows_and_linux_ignore_homebrew_and_arch_on_push() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for wf in ["ci-windows.yml", "ci-linux.yml"] {
            let text = std::fs::read_to_string(root.join(".github/workflows").join(wf))
                .expect("read workflow");
            assert!(
                text.contains("'packaging/homebrew/**'") && text.contains("'packaging/arch/**'"),
                "E271: {wf} phải bỏ qua packaging/homebrew/** và packaging/arch/** khi push"
            );
        }
        let mac = std::fs::read_to_string(root.join(".github/workflows/ci-macos.yml"))
            .expect("read ci-macos.yml");
        assert!(
            mac.contains("runs-on: macos-26-intel"),
            "E271: ci-macos.yml phải dùng macos-26-intel cho job không phụ thuộc phần cứng arm64"
        );
    }
}
