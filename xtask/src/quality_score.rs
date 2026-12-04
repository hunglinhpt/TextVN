// SPDX-License-Identifier: GPL-3.0-or-later
//! BIZ-1 — bảng điểm chất lượng chung (P0-8 §5/§8, `cargo xtask quality-score`).
//!
//! Gom KPI từ công cụ ĐÃ CÓ (G22 — không đo lại theo cách khác):
//! - Dream RSI KSR-oracle / precision / nhiễu: `textvn-bench dream-rsi` (RSI-1, corpus `corpus/eval/` RSI-2);
//! - trợ lý ngữ pháp recall / FPR: `xtask assist-score --json`;
//! - chống tái diễn: số mã lỗi + nợ `todo:REG-2` (`regression_index`, REG-1);
//! - rò rỉ tập đánh giá (`eval_leak`, RSI-2).
//!
//! `quality-score` so với tệp của bản TRƯỚC trong `perf/quality/` (KPI tất định so tuyệt đối): tiết
//! kiệm phím, phát hiện lỗi không được GIẢM; nhiễu, FPR, nợ không được TĂNG; bất biến/lệch đích = 0.
//! KPI Dream RSI chỉ so khi `eval_hash` (corpus đánh giá + từ bench) trùng — đổi corpus = baseline mới.
//! `--write` ghi `perf/quality/<version>.json` + nối `perf/quality/history.jsonl` (bước B4b phát hành).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("CARGO_MANIFEST_DIR luôn nằm trong repo")
        .to_path_buf()
}

/// Số nguyên/thực của khoá phẳng `"key":<số>` đầu tiên trong `text`.
fn num(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{key}\":");
    let p = text.find(&pat)? + pat.len();
    let s: String = text[p..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | 'e' | 'E' | '+'))
        .collect();
    s.parse().ok()
}

/// FNV-1a 64 — dấu vân tay corpus đánh giá (không cần crate băm).
fn fnv64(parts: &[&[u8]]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in parts {
        for b in p.iter() {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn workspace_version(root: &Path) -> Result<String, String> {
    let t = fs::read_to_string(root.join("Cargo.toml")).map_err(|e| format!("Cargo.toml: {e}"))?;
    t.lines()
        .find_map(|l| {
            let l = l.trim();
            l.strip_prefix("version = \"")
                .and_then(|r| r.strip_suffix('"'))
                .map(str::to_string)
        })
        .ok_or_else(|| "Cargo.toml: thiếu version".into())
}

fn eval_hash(root: &Path) -> Result<String, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(root.join("corpus/eval"))
        .map_err(|e| format!("corpus/eval: {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .collect();
    files.sort();
    files.push(root.join("tools/bench/src/main.rs")); // RSI_WORDS + chính sách oracle
    let blobs: Vec<Vec<u8>> = files
        .iter()
        .map(|p| fs::read(p).map(|b| b.into_iter().filter(|c| *c != b'\r').collect()))
        .collect::<Result<_, _>>()
        .map_err(|e| format!("eval_hash: {e}"))?;
    let refs: Vec<&[u8]> = blobs.iter().map(Vec::as_slice).collect();
    Ok(format!("{:016x}", fnv64(&refs)))
}

fn run_capture(root: &Path, argv: &[&str]) -> Result<String, String> {
    let out = Command::new(argv[0])
        .args(&argv[1..])
        .current_dir(root)
        .output()
        .map_err(|e| format!("{}: {e}", argv.join(" ")))?;
    if !out.status.success() {
        return Err(format!(
            "{} thất bại ({}): {}",
            argv.join(" "),
            out.status,
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .last()
                .unwrap_or("")
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Bảng KPI phẳng: tên → giá trị.
pub type Kpis = BTreeMap<String, f64>;

/// Hướng tốt của một KPI: `+1` cao hơn là tốt, `-1` thấp hơn là tốt, `0` chỉ ghi (không gate).
pub fn direction(key: &str) -> i8 {
    match key {
        "rsi_saved_keys" | "rsi_vi_saved" | "rsi_en_saved" | "rsi_accepts" | "assist_detected"
        | "regression_codes" => 1,
        // `precision` KHÔNG phải khoá KPI trong `perf/quality/*.json` (`collect`/`render`
        // không bao giờ sinh) — chỉ là khoá hiển thị của bảng xu hướng BIZ-3 cho hàng
        // precision % (`quality_trend`). Thêm vào đây không đổi gate `quality-score`
        // (G22: một nguồn hướng cho gate lẫn mũi tên, không bản sao).
        "precision" => 1,
        "rsi_noise"
        | "rsi_invariant_breaks"
        | "rsi_diverged"
        | "assist_fp_hard"
        | "regression_todo"
        | "eval_leak" => -1,
        _ => 0,
    }
}

/// KPI chỉ so được khi corpus của nó không đổi (BIZ-3 tái dùng cho hàng phụ thuộc corpus).
pub fn needs_same_eval(key: &str) -> bool {
    key.starts_with("rsi_")
}

/// Ngưỡng tối thiểu cho độ chính xác chữ mờ P0-9 PRED-1 (`ghosts_good / ghosts_shown`).
pub const MIN_GHOST_PRECISION_PCT: f64 = 35.0;

/// Ngưỡng tối thiểu cho tỷ lệ tiết kiệm phím P0-9 PRED-2 (`saved_keys / baseline_keys`).
pub const MIN_KSR_PCT: f64 = 10.0;

/// So với bản trước: danh sách KPI tụt (rỗng = đạt).
pub fn regressions(prev: &Kpis, prev_eval: &str, cur: &Kpis, cur_eval: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (k, v) in cur {
        let Some(old) = prev.get(k) else { continue };
        if needs_same_eval(k) && prev_eval != cur_eval {
            continue;
        }
        let worse = match direction(k) {
            1 => v < old,
            -1 => v > old,
            _ => false,
        };
        if worse {
            out.push(format!("{k}: {old} → {v}"));
        }
    }
    // Bất biến tuyệt đối (không phụ thuộc bản trước).
    for k in [
        "rsi_invariant_breaks",
        "rsi_diverged",
        "eval_leak",
        "regression_todo",
    ] {
        if cur.get(k).copied().unwrap_or(0.0) > 0.0 {
            out.push(format!("{k} = {} (phải = 0)", cur[k]));
        }
    }
    // PRED-1 (P0-9 §2): độ chính xác chữ mờ (`ghosts_good / ghosts_shown`) tối thiểu 35.0%
    // và PRED-2 (P0-9 §2): KSR tối thiểu 10.0% khi cùng corpus đánh giá (hoặc đo độc lập `prev_eval` rỗng).
    if prev_eval.is_empty() || prev_eval == cur_eval {
        if let (Some(&shown), Some(&good)) =
            (cur.get("rsi_ghosts_shown"), cur.get("rsi_ghosts_good"))
        {
            if shown > 0.0 {
                let prec = 100.0 * good / shown;
                if prec + 1e-9 < MIN_GHOST_PRECISION_PCT {
                    out.push(format!(
                        "rsi_ghost_precision = {prec:.1}% ({good:.0}/{shown:.0}, phải >= {MIN_GHOST_PRECISION_PCT:.1}%)"
                    ));
                }
            }
        }
        if let (Some(&base_keys), Some(&saved_keys)) =
            (cur.get("rsi_baseline_keys"), cur.get("rsi_saved_keys"))
        {
            if base_keys > 0.0 {
                let ksr = 100.0 * saved_keys / base_keys;
                if ksr + 1e-9 < MIN_KSR_PCT {
                    out.push(format!(
                        "rsi_ksr_pct = {ksr:.1}% ({saved_keys:.0}/{base_keys:.0}, phải >= {MIN_KSR_PCT:.1}%)"
                    ));
                }
            }
        }
    }
    out
}

fn collect(root: &Path) -> Result<Kpis, String> {
    let mut k = Kpis::new();
    let rsi = run_capture(
        root,
        &[
            "cargo",
            "run",
            "-q",
            "--release",
            "-p",
            "textvn-bench",
            "--",
            "dream-rsi",
        ],
    )?;
    let json = rsi.lines().next().unwrap_or("");
    for (dst, src) in [
        ("rsi_baseline_keys", "baseline_keys"),
        ("rsi_saved_keys", "saved_keys"),
        ("rsi_vi_baseline", "vi_baseline"),
        ("rsi_vi_saved", "vi_saved"),
        ("rsi_en_baseline", "en_baseline"),
        ("rsi_en_saved", "en_saved"),
        ("rsi_ghosts_shown", "ghosts_shown"),
        ("rsi_ghosts_good", "ghosts_good"),
        ("rsi_accepts", "accepts"),
        ("rsi_invariant_breaks", "invariant_breaks"),
        ("rsi_diverged", "diverged"),
        ("rsi_max_chain", "max_chain"),
    ] {
        k.insert(
            dst.into(),
            num(json, src).ok_or_else(|| format!("dream-rsi thiếu `{src}`"))?,
        );
    }
    k.insert(
        "rsi_noise".into(),
        k["rsi_ghosts_shown"] - k["rsi_ghosts_good"],
    );
    let assist = run_capture(
        root,
        &[
            "cargo",
            "run",
            "-q",
            "-p",
            "xtask",
            "--",
            "assist-score",
            "--json",
            "--mode",
            "check",
        ],
    )?;
    let a = &assist[assist.find('[').unwrap_or(0)..];
    for (dst, src) in [
        ("assist_errors", "errors"),
        ("assist_detected", "detected_errors"),
        ("assist_clean", "clean"),
        ("assist_fp_hard", "flagged_clean_hard"),
    ] {
        k.insert(
            dst.into(),
            num(a, src).ok_or_else(|| format!("assist-score thiếu `{src}`"))?,
        );
    }
    let codes = crate::regression_index::collect_codes(root);
    let idx = fs::read_to_string(root.join("docs/specs/regression-index.md"))
        .map_err(|e| format!("regression-index: {e}"))?;
    let todo = crate::regression_index::parse_index(&idx)?
        .rows
        .values()
        .filter(|(_, r)| r.contains(&crate::regression_index::Ref::Todo))
        .count();
    k.insert("regression_codes".into(), codes.len() as f64);
    k.insert("regression_todo".into(), todo as f64);
    k.insert(
        "eval_leak".into(),
        crate::eval_leak::scan(root)?.leaks.len() as f64,
    );
    Ok(k)
}

fn render(version: &str, eval: &str, k: &Kpis) -> String {
    let body: Vec<String> = k.iter().map(|(n, v)| format!("\"{n}\":{v}")).collect();
    format!(
        "{{\"version\":\"{version}\",\"eval_hash\":\"{eval}\",{}}}",
        body.join(",")
    )
}

pub fn parse_file(text: &str) -> (String, Kpis) {
    let eval = text
        .find("\"eval_hash\":\"")
        .map(|p| text[p + 13..].chars().take_while(|c| *c != '"').collect())
        .unwrap_or_default();
    let mut k = Kpis::new();
    for part in text
        .trim()
        .trim_matches(|c| c == '{' || c == '}')
        .split(',')
    {
        if let Some((n, v)) = part.split_once(':') {
            let n = n.trim().trim_matches('"');
            if let Ok(v) = v.trim().parse::<f64>() {
                k.insert(n.to_string(), v);
            }
        }
    }
    (eval, k)
}

/// So khoá phiên bản `a.b.c` (số).
pub fn ver_key(v: &str) -> Vec<u64> {
    v.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

/// Tệp của bản so sánh gần nhất. `include_equal`:
/// - `false` (khi `--write`): bản TRƯỚC `version` — đang ghi đè chính nó, không tự so mình.
/// - `true` (đo lường thường): bản GẦN NHẤT ≤ `version` (gồm chính nó) — sau phát hành,
///   commit dev kế tiếp (cùng version tới khi bump) phải so với bản vừa phát hành,
///   không được lùi về bản cũ hơn rồi "đạt" (review BIZ-1 2026-11-28).
fn previous_file(dir: &Path, version: &str, include_equal: bool) -> Option<(String, PathBuf)> {
    let cur = ver_key(version);
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let v = name.strip_suffix(".json")?.to_string();
            let newer_than_cur = ver_key(&v) > cur;
            let keep = v.chars().all(|c| c.is_ascii_digit() || c == '.')
                && (if include_equal {
                    !newer_than_cur
                } else {
                    ver_key(&v) < cur
                });
            keep.then(|| (v, e.path()))
        })
        .max_by_key(|(v, _)| ver_key(v))
}

/// Mười giá trị hiển thị suy ra từ KPI thô — **DUY NHẤT** nơi định nghĩa công thức cho
/// cả chuỗi in `quality-score` lẫn bảng xu hướng `quality-trend` (BIZ-3, G22 — cấm bản
/// sao công thức). Tên phần tử: `KSR`, `KSR_VI`, `KSR_EN`, `PRECISION`, `NOISE`,
/// `RECALL`, `FP`, `CODES`, `DEBT`, `LEAK`. % = 100·a/b (mẫu số 0 ⇒ 0 — như công thức
/// cũ trong `cli`). Khoá thô thiếu ⇒ 0: nhánh không xảy ra với `collect()` (đủ khoá mới
/// trả Ok); bảng xu hướng tự kiểm presence trước khi dùng (hàng thiếu ⇒ `—`).
pub fn derived_display(k: &Kpis) -> Vec<(&'static str, f64)> {
    let g = |name: &str| k.get(name).copied().unwrap_or(0.0);
    let pct = |a: f64, b: f64| if b > 0.0 { 100.0 * a / b } else { 0.0 };
    vec![
        ("KSR", pct(g("rsi_saved_keys"), g("rsi_baseline_keys"))),
        ("KSR_VI", pct(g("rsi_vi_saved"), g("rsi_vi_baseline"))),
        ("KSR_EN", pct(g("rsi_en_saved"), g("rsi_en_baseline"))),
        (
            "PRECISION",
            pct(g("rsi_ghosts_good"), g("rsi_ghosts_shown")),
        ),
        ("NOISE", g("rsi_noise")),
        ("RECALL", pct(g("assist_detected"), g("assist_errors"))),
        ("FP", g("assist_fp_hard")),
        ("CODES", g("regression_codes")),
        ("DEBT", g("regression_todo")),
        ("LEAK", g("eval_leak")),
    ]
}

/// E151: mọi bản có entry `## [X.Y.Z]` trong `CHANGELOG.md` — kể từ bản SỚM NHẤT đã có trong
/// `perf/quality/` — phải có `perf/quality/X.Y.Z.json`. v0.2.105 bỏ bước B4c (`--write`) ⇒ bảng xu hướng
/// README nhảy từ 0.2.104 sang bản sau, gate so-bản-trước so nhầm bản. Trả các bản còn thiếu (tăng dần).
pub fn missing_snapshots(changelog: &str, have: &[String]) -> Vec<String> {
    let Some(min) = have.iter().map(|v| ver_key(v)).min() else {
        return Vec::new();
    };
    let mut out: Vec<String> = changelog
        .lines()
        .filter_map(|l| l.strip_prefix("## ["))
        .filter_map(|r| r.split(']').next())
        .filter(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .filter(|v| ver_key(v) >= min && !have.iter().any(|h| h == v))
        .map(str::to_string)
        .collect();
    out.sort_by_key(|v| ver_key(v));
    out.dedup();
    out
}

pub fn cli(args: &[String]) -> Result<(), String> {
    let root = repo_root();
    let write = args.iter().any(|a| a == "--write");
    let version = workspace_version(&root)?;
    let eval = eval_hash(&root)?;
    let kpis = collect(&root)?;
    let d: BTreeMap<&'static str, f64> = derived_display(&kpis).into_iter().collect();
    println!(
        "quality-score {version}: KSR {:.1}% (VI {:.1}% · EN {:.1}%) · precision {:.1}% · nhiễu {} · trợ lý recall {:.1}% FP {} · mã lỗi {} (nợ {}) · rò rỉ eval {}",
        d["KSR"],
        d["KSR_VI"],
        d["KSR_EN"],
        d["PRECISION"],
        d["NOISE"],
        d["RECALL"],
        d["FP"],
        d["CODES"],
        d["DEBT"],
        d["LEAK"],
    );
    let dir = root.join("perf/quality");
    let mut bad = Vec::new();
    match previous_file(&dir, &version, !write) {
        Some((pv, p)) => {
            let (pe, pk) =
                parse_file(&fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?);
            if pe != eval {
                println!("  so với {pv}: corpus đánh giá đổi (eval_hash {pe} → {eval}) — KPI Dream RSI là baseline mới, KPI khác vẫn so");
            } else {
                println!("  so với {pv}: cùng corpus đánh giá");
            }
            bad = regressions(&pk, &pe, &kpis, &eval);
        }
        None => {
            println!("  chưa có bản trước trong perf/quality/ — `--write` ở B4b để ghi baseline");
            bad.extend(regressions(&Kpis::new(), "", &kpis, &eval));
        }
    }
    if write {
        fs::create_dir_all(&dir).map_err(|e| format!("perf/quality: {e}"))?;
        let line = render(&version, &eval, &kpis);
        fs::write(dir.join(format!("{version}.json")), format!("{line}\n"))
            .map_err(|e| format!("perf/quality/{version}.json: {e}"))?;
        let hist = dir.join("history.jsonl");
        let mut h = fs::read_to_string(&hist).unwrap_or_default();
        if !h
            .lines()
            .any(|l| l.contains(&format!("\"version\":\"{version}\"")))
        {
            h.push_str(&line);
            h.push('\n');
            fs::write(&hist, h).map_err(|e| format!("history.jsonl: {e}"))?;
        }
        println!("  đã ghi perf/quality/{version}.json + history.jsonl");
    }
    let have: Vec<String> = fs::read_dir(&dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    n.strip_suffix(".json").map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default();
    let changelog = fs::read_to_string(root.join("CHANGELOG.md")).unwrap_or_default();
    for v in missing_snapshots(&changelog, &have) {
        bad.push(format!(
            "E151: CHANGELOG có bản {v} nhưng thiếu perf/quality/{v}.json — chạy `cargo xtask quality-score --write` (B4c) trong cùng commit phát hành"
        ));
    }
    if bad.is_empty() {
        Ok(())
    } else {
        for b in &bad {
            eprintln!("  TỤT: {b}");
        }
        Err(format!(
            "quality-score: {} KPI tụt — không phát hành (G19/G23)",
            bad.len()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E151 P/N/B: bản phát hành nào cũng phải có ảnh KPI.
    #[test]
    fn e151_ban_phat_hanh_thieu_anh_kpi_bi_bat() {
        let cl = "# Changelog
## [Unreleased]
## [0.2.106] — x
## [0.2.105] — x
## [0.2.104] — x
## [0.2.3] — cũ
";
        let have = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // Dương: đủ ảnh ⇒ không thiếu.
        assert!(missing_snapshots(cl, &have(&["0.2.104", "0.2.105", "0.2.106"])).is_empty());
        // Âm: thiếu bản giữa (sự cố 0.2.105) và bản mới chưa `--write` ⇒ liệt kê tăng dần.
        assert_eq!(
            missing_snapshots(cl, &have(&["0.2.104"])),
            vec!["0.2.105".to_string(), "0.2.106".to_string()]
        );
        // Biên: bản cũ hơn ảnh sớm nhất và `[Unreleased]` bỏ qua; chưa có ảnh nào ⇒ không đòi.
        assert!(
            missing_snapshots(cl, &have(&["0.2.104", "0.2.105", "0.2.106"]))
                .iter()
                .all(|v| v != "0.2.3")
        );
        assert!(missing_snapshots(cl, &[]).is_empty());
        // Biên: so theo số (0.2.10 > 0.2.9), không theo chuỗi.
        let cl2 = "## [0.2.10]
## [0.2.9]
";
        assert_eq!(
            missing_snapshots(cl2, &have(&["0.2.9"])),
            vec!["0.2.10".to_string()]
        );
    }

    fn k(pairs: &[(&str, f64)]) -> Kpis {
        pairs.iter().map(|(n, v)| (n.to_string(), *v)).collect()
    }

    #[test]
    fn biz_1_kpi_tut_thi_do_theo_huong_tot() {
        let prev = k(&[
            ("rsi_saved_keys", 600.0),
            ("rsi_noise", 100.0),
            ("assist_detected", 41.0),
        ]);
        // Tiết kiệm giảm + nhiễu tăng + phát hiện giảm ⇒ 3 KPI tụt.
        let cur = k(&[
            ("rsi_saved_keys", 599.0),
            ("rsi_noise", 101.0),
            ("assist_detected", 40.0),
        ]);
        assert_eq!(regressions(&prev, "h", &cur, "h").len(), 3);
        // Cải thiện ⇒ đạt.
        let better = k(&[
            ("rsi_saved_keys", 700.0),
            ("rsi_noise", 90.0),
            ("assist_detected", 42.0),
        ]);
        assert!(regressions(&prev, "h", &better, "h").is_empty());
        // Corpus đánh giá đổi ⇒ KPI Dream RSI không so; KPI trợ lý vẫn so.
        let r = regressions(&prev, "h1", &cur, "h2");
        assert_eq!(r.len(), 1);
        assert!(r[0].starts_with("assist_detected"));
        // Bất biến tuyệt đối kể cả khi không có bản trước.
        assert_eq!(
            regressions(&Kpis::new(), "", &k(&[("rsi_diverged", 1.0)]), "").len(),
            1
        );
    }

    #[test]
    fn biz_1_ghi_va_doc_lai_tep_kpi() {
        let cur = k(&[("rsi_saved_keys", 685.0), ("assist_fp_hard", 0.0)]);
        let (eval, back) = parse_file(&render("0.2.97", "abc123", &cur));
        assert_eq!(eval, "abc123");
        assert_eq!(back, cur);
        assert!(ver_key("0.2.10") > ver_key("0.2.9"));
        assert_eq!(
            num("{\"a\":1,\"saved_keys\":685}", "saved_keys"),
            Some(685.0)
        );
        assert_ne!(
            fnv64(&[b"a", b"b"]),
            fnv64(&[b"ab"]),
            "ranh giới tệp tính vào băm"
        );
    }

    /// Review BIZ-1 (2026-11-28): bản so sánh phụ thuộc --write.
    /// - Đo lường thường (không --write): so với bản GẦN NHẤT ≤ version hiện tại
    ///   (gồm chính nó) — sau phát hành 0.2.97, commit dev kế tiếp (vẫn 0.2.97) phải
    ///   so với 0.2.97 vừa phát hành, không được lùi so với 0.2.96 rồi "đạt".
    /// - Khi `--write`: chỉ so bản TRƯỚC (đang ghi đè chính nó).
    #[test]
    fn biz_1_chon_ban_so_sanh_theo_write() {
        let dir = std::env::temp_dir().join(format!("textvn-quality-prev-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for v in ["0.2.96", "0.2.97", "0.2.98"] {
            std::fs::write(dir.join(format!("{v}.json")), "{}").unwrap();
        }
        // Đang ở 0.2.97: đo thường so với CHÍNH 0.2.97; --write so với 0.2.96.
        assert_eq!(
            previous_file(&dir, "0.2.97", true).map(|(v, _)| v),
            Some("0.2.97".to_string())
        );
        assert_eq!(
            previous_file(&dir, "0.2.97", false).map(|(v, _)| v),
            Some("0.2.96".to_string())
        );
        // Chưa có bản của version hiện tại: đo thường rơi về bản gần nhất ≤ version.
        assert_eq!(
            previous_file(&dir, "0.2.99", true).map(|(v, _)| v),
            Some("0.2.98".to_string())
        );
        assert_eq!(
            previous_file(&dir, "0.2.99", false).map(|(v, _)| v),
            Some("0.2.98".to_string())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pred1_ghost_precision_gate_qa_pnb() {
        let prev = Kpis::new();
        // Biên đúng 35.0% (35/100) -> đạt.
        let at_edge = k(&[("rsi_ghosts_shown", 100.0), ("rsi_ghosts_good", 35.0)]);
        assert!(regressions(&prev, "h", &at_edge, "h").is_empty());

        // Dương 40.0% (40/100) -> đạt.
        let above = k(&[("rsi_ghosts_shown", 100.0), ("rsi_ghosts_good", 40.0)]);
        assert!(regressions(&prev, "h", &above, "h").is_empty());

        // Âm 34.9% (349/1000) -> trượt gate.
        let below = k(&[("rsi_ghosts_shown", 1000.0), ("rsi_ghosts_good", 349.0)]);
        let errs = regressions(&prev, "h", &below, "h");
        assert_eq!(errs.len(), 1);
        assert!(errs[0].contains("rsi_ghost_precision"));

        // Biên 0/0 (không hiện chữ mờ nào) -> không chia 0, không trượt gate.
        let zero = k(&[("rsi_ghosts_shown", 0.0), ("rsi_ghosts_good", 0.0)]);
        assert!(regressions(&prev, "h", &zero, "h").is_empty());
    }

    #[test]
    fn pred2_ksr_gate_qa_pnb() {
        let prev = Kpis::new();
        // Biên đúng 10.0% (100/1000) -> đạt.
        let at_edge = k(&[("rsi_baseline_keys", 1000.0), ("rsi_saved_keys", 100.0)]);
        assert!(regressions(&prev, "h", &at_edge, "h").is_empty());

        // Dương 12.5% (125/1000) -> đạt.
        let above = k(&[("rsi_baseline_keys", 1000.0), ("rsi_saved_keys", 125.0)]);
        assert!(regressions(&prev, "h", &above, "h").is_empty());

        // Âm 9.9% (99/1000) -> trượt gate.
        let below = k(&[("rsi_baseline_keys", 1000.0), ("rsi_saved_keys", 99.0)]);
        let errs = regressions(&prev, "h", &below, "h");
        assert_eq!(errs.len(), 1);
        assert!(errs[0].contains("rsi_ksr_pct"));

        // Biên 0/0 -> không chia 0, không trượt gate.
        let zero = k(&[("rsi_baseline_keys", 0.0), ("rsi_saved_keys", 0.0)]);
        assert!(regressions(&prev, "h", &zero, "h").is_empty());
    }
}
