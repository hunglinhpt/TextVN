// SPDX-License-Identifier: GPL-3.0-or-later
//! `cargo xtask preflight` — **bắt buộc exit 0 trước khi commit/tag**.
//!
//! Mô phỏng đúng các gate của `ci-shared` + `repo-hygiene` theo thứ tự, fail
//! fast, in PASS/FAIL từng bước kèm lời giải thích "gate này chặn loại lỗi gì".
//!
//! Nguyên tắc (bài học 2026-10-02 — clippy đỏ 2 lần vì pipe che exit code):
//! mọi bước chạy bằng `Command::status()` — exit code **thật**, không bao giờ
//! gọi qua `| tail`/`| grep`. Chạy trước khi commit = CI sau đó thấy đúng
//! working tree này, nên preflight xanh ⇒ CI xanh (trừ nhiễu runner).

use std::process::Command;

struct Step {
    name: &'static str,
    /// Gate này chặn loại lỗi nào (dẫn sự cố thật đã gặp nếu có).
    guards: &'static str,
    argv: &'static [&'static str],
    /// True = thiếu chương trình local chỉ SKIP (CI ubuntu vẫn chặn thật).
    optional: bool,
}

const STEPS: &[Step] = &[
    Step {
        name: "fmt",
        guards: "định dạng code — rustfmt job",
        argv: &["cargo", "fmt", "--all", "--check"],
        optional: false,
    },
    Step {
        name: "clippy",
        guards: "lint -D warnings — chặn unused-mut… (2 lần đỏ 2026-10-02; E8 not_unsafe_ptr_arg_deref, E37 if_same_then_else, E52 CStr có byte 0)",
        argv: &[
            "cargo",
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        optional: false,
    },
    Step {
        name: "check-linux",
        guards: "cross-compile Linux — chặn cfg(windows) lọt ra ngoài (sự cố E11, E9 import cfg(windows) trên ubuntu CI)",
        argv: &[
            "cargo",
            "check",
            "--workspace",
            "--exclude",
            "textvn-win-hook",
            "--all-targets",
            "--target",
            "x86_64-unknown-linux-gnu",
        ],
        optional: false,
    },
    Step {
        name: "clippy-linux",
        guards: "clippy trên target Linux — chặn dead_code/cfg chỉ lộ ở non-Windows (CI clippy chạy trên ubuntu; 3050cd6; E14 unused import)",
        argv: &[
            "cargo", "clippy", "--workspace", "--exclude", "textvn-win-hook",
            "--all-targets", "--target", "x86_64-unknown-linux-gnu", "--", "-D", "warnings",
        ],
        optional: false,
    },
    Step {
        name: "test",
        guards: "unit + integration toàn workspace",
        argv: &["cargo", "test", "--workspace"],
        optional: false,
    },
    Step {
        name: "verify-abi",
        guards: "header C khớp code Rust + sizeof/offset (P0-2 §6)",
        argv: &["cargo", "run", "-q", "-p", "textvn-cli", "--", "verify"],
        optional: false,
    },
    Step {
        name: "sizes",
        guards: "IME ABI 20/532 — đổi struct phải bump ABI",
        argv: &["cargo", "run", "-q", "-p", "textvn-cli", "--", "sizes"],
        optional: false,
    },
    Step {
        name: "replay-win",
        guards: "corpus engine + Windows adapter (typing smoke CI)",
        argv: &[
            "cargo",
            "run",
            "-q",
            "-p",
            "textvn-cli",
            "--",
            "replay",
            "corpus/shared",
            "corpus/win",
            "--adapter",
            "win",
        ],
        optional: false,
    },
    Step {
        name: "replay-tsf",
        guards: "corpus với preedit/composition TSF thật",
        argv: &[
            "cargo",
            "run",
            "-q",
            "-p",
            "textvn-cli",
            "--",
            "replay",
            "corpus/shared",
            "corpus/win",
            "--adapter",
            "tsf",
        ],
        optional: false,
    },
    Step {
        name: "replay-mac",
        guards: "corpus macOS IMK",
        argv: &[
            "cargo",
            "run",
            "-q",
            "-p",
            "textvn-cli",
            "--",
            "replay",
            "corpus/shared",
            "corpus/mac",
            "--adapter",
            "mac",
        ],
        optional: false,
    },
    Step {
        name: "replay-linux",
        guards: "corpus trên adapter Linux (IBus/Fcitx5) — phủ EN/VI-detect nền tảng Linux (0.2.13)",
        argv: &[
            "cargo", "run", "-q", "-p", "textvn-cli", "--", "replay",
            "corpus/shared", "--adapter", "linux",
        ],
        optional: false,
    },
    Step {
        name: "trace-diff",
        guards: "SF-1f: vết 3 adapter (tsf/linux/mac) khớp ALLOWED_DIFF.md và 136 vết TSF không trôi",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "trace-diff"],
        optional: false,
    },
    Step {
        name: "check-tables",
        guards: "bảng keymap sinh ra khớp generator",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "check-tables"],
        optional: false,
    },
    Step {
        name: "check-ui",
        guards: "SF-9/G22: chữ UI dùng chung 3 OS khớp data/ui/strings.toml và không chép tay",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "check-ui"],
        optional: false,
    },
    Step {
        name: "check-en-office",
        guards: "data/en_office_phrases.tsv khớp generator Rust (E59)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "check-en-office"],
        optional: false,
    },
    Step {
        name: "check-win-corpus",
        guards: "corpus win sinh ra khớp danh sách case",
        argv: &[
            "cargo",
            "run",
            "-q",
            "-p",
            "xtask",
            "--",
            "check-win-corpus",
        ],
        optional: false,
    },
    Step {
        name: "check-mac-corpus",
        guards: "corpus mac sinh ra khớp",
        argv: &[
            "cargo",
            "run",
            "-q",
            "-p",
            "xtask",
            "--",
            "check-mac-corpus",
        ],
        optional: false,
    },
    Step {
        name: "version-sync",
        guards: "17 chỗ ghi version + Cargo.lock + hash AUR/Homebrew khớp Cargo.toml",
        argv: &[
            "cargo",
            "run",
            "-q",
            "-p",
            "xtask",
            "--",
            "check-version-sync",
        ],
        optional: false,
    },
    Step {
        name: "check-predict-confidence",
        guards: "PRED-1 (G22): ngưỡng/trọng số trong predict_confidence_generated.rs phải khớp bản sinh từ corpus/dev (`cargo xtask gen-predict-confidence`)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "check-predict-confidence"],
        optional: false,
    },
    Step {
        name: "perf",
        guards: "hồi quy hiệu năng so baseline (baseline phải re-record từ CI)",
        argv: &[
            "cargo",
            "run",
            "-q",
            "--release",
            "-p",
            "textvn-bench",
            "--",
            "check",
            "perf/baseline-win.json",
        ],
        optional: false,
    },
    Step {
        name: "quality",
        guards: "bảng KPI chung BIZ-1 (Dream RSI oracle + trợ lý recall/FP + nợ hồi quy + rò rỉ eval): KPI tụt so bản trước trong perf/quality/ ⇒ đỏ; bất biến (rò rỉ/đột biến/vi phạm bất biến chữ mờ/nợ todo) phải = 0",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "quality-score"],
        optional: false,
    },
    Step {
        name: "hygiene-apis",
        guards: "API giống malware bị cấm (Farch-3 / AV policy)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "hygiene-apis"],
        optional: false,
    },
    Step {
        name: "store-validate",
        guards: "3 bước manual package validation của Microsoft trên dist/TextVN-setup-*.exe (silent/ARP/bundleware + uninstall) — Checklist S; máy dev: SKIP khi đang cài TextVN, khi dist/ khác version Cargo.toml, hoặc chưa đặt TEXTVN_STORE_VALIDATE=1 (harness cài/gỡ THẬT — E18); CI chạy thật",
        argv: &[
            "powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
            "tools/win/validate-store-package.ps1", "-AllowSkip",
        ],
        optional: false,
    },
    Step {
        name: "iss-tabs",
        guards: ".iss không chứa TAB — escape backslash-t bị ghi thành TAB phá pattern/đường dẫn (B12/B13; ISCC không bắt)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "iss-tabs"],
        optional: false,
    },
    Step {
        name: "pe-imports",
        guards: "E66/E162 (Windows): TextVN.exe / textvn-cli / hook / DLL bộ gõ không link tĩnh d2d1/dwrite/dwmapi, không cần VC++ runtime — trước chỉ job đóng gói CI bắt (0.2.109: DwmGetWindowAttribute gọi thẳng); ngoài Windows SKIP",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "pe-imports-dev"],
        optional: false,
    },
    Step {
        name: "ascii-ps1",
        guards: ".ps1 ASCII-only (G7/A5, E32) — PowerShell 5.1 đọc ANSI, ký tự ngoài ASCII phá cú pháp (sự cố test-portable.ps1 2026-10-03)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "ascii-ps1"],
        optional: false,
    },
    Step {
        name: "ui-literals",
        guards: "AUDIT-110/G22: chữ giao diện tiếng Việt viết cứng trong mã từng OS chỉ được GIẢM (chuyển sang data/ui/strings.toml) — bánh cóc theo thư mục",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "ui-literals"],
        optional: false,
    },
    Step {
        name: "hygiene-session",
        guards: "SF-8/G22 (P0-5 §5.2): định nghĩa nghiệp vụ MỚI trong adapters/ (compose, toggle, trợ lý, chữ mờ, nhận diện ô, hằng thời gian) ⇒ đỏ — nghiệp vụ chỉ viết trong textvn-session; nợ cũ chỉ được giảm",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "hygiene-session"],
        optional: false,
    },
    Step {
        name: "c-literals",
        guards: "E33 (tái diễn a9730f3c): chuỗi/ký tự C/C++ bị cắt ngang dòng hoặc có byte NUL — máy dev Windows không build IBus/Fcitx5 nên chỉ CI Linux thấy",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "c-literals"],
        optional: false,
    },
    Step {
        name: "mojibake",
        guards: "E145: không có chuỗi UTF-8 double-encoded (C3/C2 lặp liên tiếp) trong mã nguồn — double-encode làm hỏng glyph 【】 trên IBus/Fcitx5 (sự cố PR emoji 2026-12-03)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "mojibake"],
        optional: false,
    },
    Step {
        name: "no-python",
        guards: "E59: repo không được chứa file .py (AGENTS.md language policy — mọi tool đã port sang cargo xtask)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "no-python"],
        optional: false,
    },
    Step {
        name: "apt-retry",
        guards: "E153: workflow chạy cargo phải đặt CARGO_NET_RETRY ≥ 5 ở env cấp workflow; E137: apt-get update/install trong workflow CI + scripts/*.sh phải có `-o Acquire::Retries=N` + `Acquire::http(s)::Timeout` 1..=60 s (E137-TO) — mirror Ubuntu rớt mạng làm đỏ 4 run ci-linux liên tiếp (2026-12-01)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "apt-retry"],
        optional: false,
    },
    Step {
        name: "bot-branches",
        guards: "E139: workflow CI + scripts/*.sh không tạo nhánh / mở PR / git push ngoài main-approved-tag — repo cấm Actions tạo PR ⇒ perf-baseline-sync để 41 nhánh mồ côi (2026-12-02); luật R22/G27",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "bot-branches"],
        optional: false,
    },
    Step {
        name: "check-ci-paths",
        guards: "E121 (lớp R2-163): `paths:` của ci-macos/ci-deb/ci-aur/ci-wayland phủ MỌI crate trong closure phụ thuộc của crate nó build (session/** bị sót sau cutover macOS)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "check-ci-paths"],
        optional: false,
    },
    Step {
        name: "eval-leak",
        guards: "RSI-2: tập đánh giá Dream RSI (corpus/eval) không trùng ≥6 token với data/*phrases* — chống KSR thổi phồng (bài học số 22%)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "eval-leak"],
        optional: false,
    },
    Step {
        name: "regression-index",
        guards: "REG-1: mã lỗi đã sửa (E/R/R2/win) ↔ test/gate còn tồn tại — xoá test chặn lỗi cũ hoặc thêm mã không bằng chứng = đỏ (P0-5 §9b)",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "regression-index"],
        optional: false,
    },
    Step {
        name: "hygiene-docs",
        guards: "link markdown nội bộ không hỏng",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "hygiene-docs"],
        optional: false,
    },
    Step {
        name: "hygiene-secrets",
        guards: "chặn rò rỉ private key, token, secret vào git repo",
        argv: &["cargo", "run", "-q", "-p", "xtask", "--", "hygiene-secrets"],
        optional: false,
    },
    Step {
        name: "homebrew",
        guards: "cask Ruby hợp lệ + sha256 đúng định dạng (B7b)",
        argv: &["ruby", "-c", "packaging/homebrew/textvn.rb"],
        // Windows local thường không có ruby — SKIP nếu thiếu (CI ubuntu chặn).
        optional: true,
    },
];

/// PERF-1: ánh xạ `(arch, os)` sang Rust target triple chuẩn.
pub fn target_triple_for(arch: &str, os: &str) -> &'static str {
    match (arch, os) {
        ("x86_64", "windows") => "x86_64-pc-windows-msvc",
        ("aarch64", "windows") => "aarch64-pc-windows-msvc",
        ("x86", "windows") => "i686-pc-windows-msvc",
        ("x86_64", "linux") => "x86_64-unknown-linux-gnu",
        ("aarch64", "linux") => "aarch64-unknown-linux-gnu",
        ("aarch64", "macos") => "aarch64-apple-darwin",
        ("x86_64", "macos") => "x86_64-apple-darwin",
        _ => "unknown",
    }
}

/// Chọn baseline theo máy đang chạy (R2-176): file đúng triple nếu có; fallback
/// `perf/baseline-win.json` CHỈ khi host chính là x86_64-windows (đó là số thật của
/// triple đó). Host khác mà thiếu baseline arch mình ⇒ `None` — bước perf phải SKIP
/// có cảnh báo, tuyệt đối không so số chéo arch (gate vô nghĩa = fail-open).
pub fn baseline_path_for(root: &std::path::Path, arch: &str, os: &str) -> Option<String> {
    let triple = target_triple_for(arch, os);
    let rel = format!("perf/baseline-{triple}.json");
    if root
        .join("perf")
        .join(format!("baseline-{triple}.json"))
        .is_file()
    {
        return Some(rel);
    }
    (triple == "x86_64-pc-windows-msvc").then(|| "perf/baseline-win.json".to_string())
}

/// Số lần đo lại trước khi kết luận hồi quy hiệu năng (E97).
pub const PERF_ATTEMPTS: usize = 3;

/// E138 ([CHỐT] HY-E138-A1000 → A): trên máy dev (không có biến `CI`) preflight nới trần thời gian của test nặng
/// (`assist/tests/abnormal_1000.rs`) ×2 — máy chung nhiều agent build song song làm suite 1000 case vượt 60 s dù
/// không hồi quy. CI (biến `CI` khác rỗng) giữ trần gốc; người dùng tự đặt `TEXTVN_TEST_TIME_SCALE` ⇒ giữ nguyên.
#[must_use]
pub fn local_time_scale(ci: Option<&str>, existing: Option<&str>) -> Option<&'static str> {
    let on_ci = ci.is_some_and(|v| !v.trim().is_empty() && v.trim() != "0" && v.trim() != "false");
    (!on_ci && existing.is_none()).then_some("2")
}

/// E155: trên máy dev (không có biến `CI`) preflight giới hạn cargo còn 2 luồng biên dịch khi người dùng chưa đặt
/// `CARGO_BUILD_JOBS` — `cargo clippy --workspace --all-targets` mặc định chạy theo số lõi, trên máy 16 GB (bộ nhớ ảo
/// còn ~3 GB) cạn bộ nhớ (`OS Error 1453`, `memory allocation … failed`) rồi để lại metadata hỏng
/// (`E0786 invalid metadata`) ⇒ 2224 lỗi biên dịch giả. CI giữ mặc định; tự đặt `CARGO_BUILD_JOBS` ⇒ giữ nguyên.
#[must_use]
pub fn local_build_jobs(ci: Option<&str>, existing: Option<&str>) -> Option<&'static str> {
    local_time_scale(ci, existing).map(|_| "2")
}

/// E157: `target` có nằm NGOÀI `repo` không (đường dẫn tương đối = trong repo). So sánh không phân biệt
/// hoa thường và dấu `\`/`/` (Windows), bỏ tiền tố `\\?\`.
#[must_use]
pub fn target_dir_outside_repo(target: &std::path::Path, repo: &std::path::Path) -> bool {
    // Tuyệt đối theo MỌI OS (test chạy cả trên Linux/macOS CI): `/…`, `\\…`, `\\?\…` hoặc ổ đĩa `X:`.
    // `Path::is_relative` coi `D:/…` là tương đối trên Linux ⇒ không dùng.
    let raw = target.to_string_lossy();
    let b = raw.as_bytes();
    let absolute = raw.starts_with('/')
        || raw.starts_with('\\')
        || (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':');
    if !absolute {
        return false;
    }
    let norm = |p: &std::path::Path| {
        let s = p.to_string_lossy().replace('\\', "/").to_lowercase();
        let s = s
            .trim_start_matches("//?/")
            .trim_end_matches('/')
            .to_string();
        format!("{s}/")
    };
    !norm(target).starts_with(&norm(repo))
}

/// E97: bước perf build bench rồi chạy THẲNG binary (không qua `cargo run` — trên máy dev Windows,
/// cùng một binary chạy qua `cargo run` đo `ime_key` p50 725–750 ns, chạy thẳng 587 ns; commit chỉ
/// sửa board.jsonl cũng nhảy 587 → 1412 ns). Nhiễu chỉ làm số TĂNG, hồi quy thật thì lần đo nào cũng
/// thấy ⇒ chỉ FAIL khi cả [`PERF_ATTEMPTS`] lần đều vượt ngưỡng.
fn run_perf_check(baseline: &str) -> std::io::Result<std::process::ExitStatus> {
    let mut build = Command::new("cargo");
    build.args(["build", "-q", "--release", "-p", "textvn-bench"]);
    if let Some(jobs) = local_build_jobs(
        std::env::var("CI").ok().as_deref(),
        std::env::var("CARGO_BUILD_JOBS").ok().as_deref(),
    ) {
        build.env("CARGO_BUILD_JOBS", jobs);
    }
    let build = build.status()?;
    if !build.success() {
        return Ok(build);
    }
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("target"));
    let exe = target
        .join("release")
        .join(format!("textvn-bench{}", std::env::consts::EXE_SUFFIX));
    let mut last = None;
    for attempt in 1..=PERF_ATTEMPTS {
        let status = Command::new(&exe).args(["check", baseline]).status()?;
        if status.success() {
            if attempt > 1 {
                print!("(lần đo {attempt}/{PERF_ATTEMPTS} — các lần trước là nhiễu, E97) ");
            }
            return Ok(status);
        }
        last = Some(status);
    }
    Ok(last.expect("PERF_ATTEMPTS >= 1"))
}

pub fn run() -> Result<(), String> {
    println!("preflight — mirror các gate CI, chạy trước khi commit/tag");

    // E157: thư mục build ngoài repo (dùng chung với worktree khác) ⇒ cargo có thể dùng lại binary
    // build từ MÃ NGUỒN của worktree kia (fingerprint nhớ đường dẫn nguồn cũ) ⇒ "xanh" giả.
    if let (Some(target), Ok(repo)) = (
        std::env::var_os("CARGO_TARGET_DIR"),
        std::env::current_dir(),
    ) {
        if target_dir_outside_repo(std::path::Path::new(&target), &repo) {
            return Err(format!(
                "E157: CARGO_TARGET_DIR={} nằm ngoài repo {} — dùng chung thư mục build giữa các \
                 worktree làm preflight chạy nhầm mã của worktree khác. Bỏ biến này (dùng target/ \
                 của chính worktree) rồi chạy lại.",
                std::path::Path::new(&target).display(),
                repo.display()
            ));
        }
    }
    println!("(không pipe, fail-fast; working tree = những gì CI sẽ thấy)\n");

    let perf_baseline = baseline_path_for(
        std::path::Path::new("."),
        std::env::consts::ARCH,
        std::env::consts::OS,
    );
    let mut failed: Vec<String> = Vec::new();
    let mut skipped: usize = 0;
    for (i, step) in STEPS.iter().enumerate() {
        print!(
            "[{:>2}/{}] {:<15} — {} … ",
            i + 1,
            STEPS.len(),
            step.name,
            step.guards
        );
        if step.name == "perf" {
            let Some(baseline) = perf_baseline.as_deref() else {
                println!(
                    "SKIP — chưa có baseline re-record từ CI cho arch này (R2-176); CI ghi số thật bằng `textvn-bench write --auto` + artifact"
                );
                skipped += 1;
                continue;
            };
            match run_perf_check(baseline) {
                Ok(s) if s.success() => println!("PASS"),
                Ok(s) => {
                    println!("FAIL (exit {})", s.code().unwrap_or(-1));
                    failed.push(step.name.to_string());
                    break; // fail-fast: sửa hết lỗi này đã rồi mới tới lỗi kế
                }
                Err(e) => {
                    println!("KHÔNG CHẠY ĐƯỢC ({e})");
                    failed.push(format!("{}: {e}", step.name));
                    break;
                }
            }
            continue;
        }
        let mut cmd = Command::new(step.argv[0]);
        cmd.args(&step.argv[1..]);
        if let Some(scale) = local_time_scale(
            std::env::var("CI").ok().as_deref(),
            std::env::var("TEXTVN_TEST_TIME_SCALE").ok().as_deref(),
        ) {
            cmd.env("TEXTVN_TEST_TIME_SCALE", scale);
        }
        if let Some(jobs) = local_build_jobs(
            std::env::var("CI").ok().as_deref(),
            std::env::var("CARGO_BUILD_JOBS").ok().as_deref(),
        ) {
            cmd.env("CARGO_BUILD_JOBS", jobs);
        }
        let status = cmd.status();
        match status {
            Ok(s) if s.success() => println!("PASS"),
            Ok(s) => {
                println!("FAIL (exit {})", s.code().unwrap_or(-1));
                failed.push(step.name.to_string());
                break; // fail-fast: sửa hết lỗi này đã rồi mới tới lỗi kế
            }
            Err(e) if step.optional => {
                println!("SKIP (thiếu chương trình local: {e}) — CI sẽ chặn thật")
            }
            Err(e) => {
                println!("KHÔNG CHẠY ĐƯỢC ({e})");
                failed.push(format!("{}: {e}", step.name));
                break;
            }
        }
    }

    if failed.is_empty() {
        if skipped > 0 {
            println!(
                "\nOK — {} bước PASS, {skipped} SKIP (thiếu baseline arch này — R2-176). An toàn để commit/tag (CI sẽ thấy đúng cây này).",
                STEPS.len() - skipped
            );
        } else {
            println!(
                "\nOK — {} bước PASS. An toàn để commit/tag (CI sẽ thấy đúng cây này).",
                STEPS.len()
            );
        }
        Ok(())
    } else {
        Err(format!(
            "\nFAIL tại: {}. Sửa xong chạy lại `cargo xtask preflight` trước khi commit.",
            failed.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E157 dương: target trong repo (mặc định `target/`, đường tương đối, khác hoa thường) ⇒ cho chạy.
    /// âm: target của worktree khác ⇒ chặn; biên: tiền tố trùng tên (`TextVN-doc` vs `TextVN`) không lọt.
    #[test]
    fn e157_preflight_chan_target_dung_chung_giua_worktree() {
        use std::path::Path;
        let repo = Path::new("D:/AppAI/TextVN-a108");
        assert!(!target_dir_outside_repo(Path::new("target"), repo));
        assert!(!target_dir_outside_repo(
            Path::new("D:/AppAI/TextVN-a108/target"),
            repo
        ));
        assert!(!target_dir_outside_repo(
            Path::new(r"d:\appai\textvn-a108\target"),
            repo
        ));
        assert!(!target_dir_outside_repo(
            Path::new(r"\\?\D:\AppAI\TextVN-a108\target"),
            Path::new(r"D:\AppAI\TextVN-a108")
        ));
        assert!(target_dir_outside_repo(
            Path::new("D:/AppAI/TextVN-doc/target"),
            repo
        ));
        assert!(target_dir_outside_repo(
            Path::new("D:/AppAI/TextVN/target"),
            Path::new("D:/AppAI/TextVN-doc")
        ));
        assert!(target_dir_outside_repo(
            Path::new("D:/AppAI/TextVN-doc2/target"),
            Path::new("D:/AppAI/TextVN-doc")
        ));
    }

    #[test]
    fn e155_preflight_gioi_han_luong_bien_dich_tren_may_dev() {
        // Dương: máy dev chưa đặt CARGO_BUILD_JOBS ⇒ 2 luồng (tránh cạn bộ nhớ ⇒ lỗi biên dịch giả).
        assert_eq!(local_build_jobs(None, None), Some("2"));
        // Âm: CI giữ mặc định của runner; người dùng tự đặt ⇒ không ghi đè.
        assert_eq!(local_build_jobs(Some("true"), None), None);
        assert_eq!(local_build_jobs(None, Some("8")), None);
        // Biên: CI=0/false coi như máy dev; CI=1 là CI.
        assert_eq!(local_build_jobs(Some("false"), None), Some("2"));
        assert_eq!(local_build_jobs(Some("1"), None), None);
        // Mọi bước cargo của preflight (kể cả build bench) đều nhận giới hạn.
        let src = include_str!("preflight.rs");
        assert_eq!(
            src.matches("cmd.env(\"CARGO_BUILD_JOBS\", jobs)").count(),
            1
        );
        assert_eq!(
            src.matches("build.env(\"CARGO_BUILD_JOBS\", jobs)").count(),
            1
        );
    }

    #[test]
    fn e138_preflight_noi_tran_thoi_gian_chi_khi_khong_ci() {
        // Dương: máy dev, chưa đặt gì ⇒ 2.
        assert_eq!(local_time_scale(None, None), Some("2"));
        assert_eq!(local_time_scale(Some(""), None), Some("2"));
        // Âm: GitHub Actions (CI=true) ⇒ giữ trần gốc; người dùng đã tự đặt ⇒ không ghi đè.
        assert_eq!(local_time_scale(Some("true"), None), None);
        assert_eq!(local_time_scale(None, Some("5")), None);
        // Biên: CI=0 / CI=false coi như không phải CI; CI=1 là CI.
        assert_eq!(local_time_scale(Some("0"), None), Some("2"));
        assert_eq!(local_time_scale(Some("false"), None), Some("2"));
        assert_eq!(local_time_scale(Some("1"), None), None);
    }

    /// E97: gate perf local chỉ FAIL khi MỌI lần đo đều vượt ngưỡng (≥ 3 lần) và chạy thẳng binary
    /// bench (không `cargo run`) — một lần đo nhiễu không được làm đỏ preflight.
    #[test]
    fn e97_perf_gate_retries_and_runs_binary_directly() {
        const { assert!(PERF_ATTEMPTS >= 3) };
        let src = include_str!("preflight.rs");
        let body = &src[src.find("fn run_perf_check").unwrap()..];
        let body = &body[..body
            .find(
                "
pub fn run()",
            )
            .unwrap()];
        assert!(
            body.contains("EXE_SUFFIX"),
            "phải chạy thẳng binary textvn-bench"
        );
        assert!(!body.contains("\"run\""), "không được đo qua `cargo run`");
    }

    #[test]
    fn perf1_preflight_chon_dung_baseline_theo_may() {
        let dir =
            std::env::temp_dir().join(format!("textvn-perf1-preflight-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("perf")).unwrap();

        for (arch, os, triple) in [
            ("x86_64", "windows", "x86_64-pc-windows-msvc"),
            ("aarch64", "windows", "aarch64-pc-windows-msvc"),
            ("aarch64", "linux", "aarch64-unknown-linux-gnu"),
            ("x86_64", "linux", "x86_64-unknown-linux-gnu"),
            ("aarch64", "macos", "aarch64-apple-darwin"),
        ] {
            let name = format!("baseline-{triple}.json");
            std::fs::write(dir.join("perf").join(&name), "{}").unwrap();
            assert_eq!(
                baseline_path_for(&dir, arch, os),
                Some(format!("perf/{name}"))
            );
        }

        // R2-176: KHÔNG có file đúng triple ⇒ chỉ x86_64-windows được dùng baseline-win
        // (số thật của đúng arch đó); arch khác ⇒ None (bước perf SKIP có cảnh báo,
        // cấm so số chéo arch). File x86_64-windows cụ thể do vòng lặp tạo ra ở trên
        // phải xoá để chạm đúng nhánh fallback.
        std::fs::remove_file(
            dir.join("perf")
                .join("baseline-x86_64-pc-windows-msvc.json"),
        )
        .unwrap();
        assert_eq!(
            baseline_path_for(&dir, "x86_64", "windows"),
            Some("perf/baseline-win.json".to_string())
        );
        assert_eq!(baseline_path_for(&dir, "riscv64", "linux"), None);
        // Xoá các file triple cụ thể ⇒ arch tương ứng chuyển sang None (bước perf SKIP
        // có cảnh báo) — đúng trạng thái repo sau khi bỏ baseline số liệu giả (R2-176).
        for (arch, os, triple) in [
            ("aarch64", "windows", "aarch64-pc-windows-msvc"),
            ("aarch64", "linux", "aarch64-unknown-linux-gnu"),
            ("x86_64", "linux", "x86_64-unknown-linux-gnu"),
            ("aarch64", "macos", "aarch64-apple-darwin"),
        ] {
            std::fs::remove_file(dir.join("perf").join(format!("baseline-{triple}.json"))).unwrap();
            assert_eq!(baseline_path_for(&dir, arch, os), None);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
