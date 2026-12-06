// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn-bench` — micro-bench engine (P1-5 §5).
//!
//! ```bash
//! cargo run -p textvn-bench --release -- write  perf/baseline-win.json   # ghi baseline
//! cargo run -p textvn-bench --release -- check  perf/baseline-win.json   # CI: >10% chậm hơn → exit 1
//! cargo run -p textvn-bench --release                                    # in p50/p99
//! ```
//!
//! Ngân sách (P0-3 §3.3 / PLAN §3.3): `ime_key` p99 < 0.5 ms, `resolve` p99 < 2 ms.
//! PERF-3 (P0-9): `session_event` (phím OS ⇒ commands — phần TextVN đầu-cuối) p99 ≤ 1 ms tuyệt đối.
//! Số đo bằng `std::time::Instant`, lấy **p50/p99** (không trung bình — tail mới quan trọng).
//! Không dùng criterion để giữ 0 dependency (`cargo deny` + CI 3 OS).

use std::fmt::Write as _;
use std::hint::black_box;
use std::time::Instant;

use textvn_core::keymap::{vk, KeyEvent};
use textvn_core::{Engine, EngineOptions, Method};
use textvn_ffi::*;
use textvn_field_detect::{FieldContext, ProbeCache, ProbeSnapshot, SecurityState};

/// Ngưỡng hồi quy (P1-5 §5): chậm hơn baseline trên 10% là fail.
const REGRESSION_PCT: f64 = 10.0;
/// Dưới mức này (ns/lời gọi) thì phép so % là đo nhiễu timer, không phải hồi quy thật.
const NOISE_FLOOR_NS: f64 = 100.0;

/// PERF-3 (P0-9): ngân sách TUYỆT ĐỐI đầu-cuối phần TextVN — sự kiện phím OS ⇒ commands của
/// session: p99 ≤ 1 ms (1_000_000 ns), gate theo mọi target (không phụ thuộc máy).
const SESSION_EVENT_P99_ABS_NS: u128 = 1_000_000;

/// Một phép đo: tên, số mẫu, p50/p99 (micro-giây).
struct Measurement {
    name: &'static str,
    samples: usize,
    p50_ns: u128,
    p99_ns: u128,
    mean_ns: u128,
}

impl Measurement {
    /// p99 có đạt ngân sách không (0 = không đặt ngân sách).
    fn budget_ns(&self) -> u128 {
        match self.name {
            "ime_key" => 500_000,                        // 0.5 ms (P0-3 §3.3)
            "ime_strategy_resolve" => 2_000_000,         // 2 ms (P0-3 §3.3)
            "field_switch_resolve" => 2_000_000,         // WIN-031: 200 app/hwnd cache
            "session_event" => SESSION_EVENT_P99_ABS_NS, // PERF-3: đầu-cuối phần TextVN p99 ≤ 1 ms
            _ => 0,
        }
    }
    fn to_json(&self) -> String {
        format!(
            "{{\"name\":\"{}\",\"samples\":{},\"p50_ns\":{},\"p99_ns\":{},\"mean_ns\":{},\"budget_ns\":{}}}",
            self.name,
            self.samples,
            self.p50_ns,
            self.p99_ns,
            self.mean_ns,
            self.budget_ns()
        )
    }
}

/// Đo `f` chạy `iters` lần, trả p50/p99/mean (ns).
///
/// **Đo theo lô** (mỗi lần bấm giờ = `batch` lời gọi rồi chia đều) vì `Instant` trên
/// Windows chỉ ngày ~100 ns — đo từng lời gọi cho số nhiễu toát, p50/p99 vô nghĩa.
fn measure<F: FnMut(usize)>(
    name: &'static str,
    iters: usize,
    batch: usize,
    mut f: F,
) -> Measurement {
    let batch = batch.max(1);
    // warm-up: dữ liệu nóng, không tính vào số đo
    for i in 0..(iters / 10).max(1) {
        for b in 0..batch {
            f(i * batch + b);
        }
    }
    let mut samples: Vec<u128> = Vec::with_capacity(iters);
    for i in 0..iters {
        let t0 = Instant::now();
        for b in 0..batch {
            f(i * batch + b);
        }
        samples.push(t0.elapsed().as_nanos() / batch as u128);
    }
    samples.sort_unstable();
    let p = |q: f64| -> u128 {
        let idx = ((samples.len() as f64 - 1.0) * q).round() as usize;
        samples[idx.min(samples.len() - 1)]
    };
    let mean = samples.iter().sum::<u128>() / samples.len() as u128;
    Measurement {
        name,
        samples: samples.len(),
        p50_ns: p(0.50),
        p99_ns: p(0.99),
        mean_ns: mean,
    }
}

/// Một chuỗi gõ đại diện: dài + ngắn + có dấu (không chỉ đo trường hợp dễ).
const TYPE_SAMPLES: [&str; 4] = ["duocj", "toi", "nguyen", "vn"];

/// `ime_key` trên chuỗi gõ thật (P0-3 §3.3: p99 < 0.5 ms).
fn bench_ime_key(iters: usize) -> Measurement {
    let mut inst: *mut ime_instance = std::ptr::null_mut();
    let rc = ime_instance_new(std::ptr::null(), 0, &mut inst);
    assert_eq!(rc, IME_OK, "instance phải tạo được (không lỗi config)");
    let ctx = ime_context_v1 {
        abi_version: IME_ABI_VERSION,
        enabled: 1,
        secure: 0,
        field_role: IME_FIELD_BODY,
        caps: IME_CAP_PREEDIT | IME_CAP_INJECT_VK,
        app_id: std::ptr::null(),
        element_name: std::ptr::null(),
        hint: -1,
    };
    ime_set_context(inst, &ctx);
    let mut out = zero_result();
    let m = measure("ime_key", iters, 8, |i| {
        let s = TYPE_SAMPLES[i % TYPE_SAMPLES.len()];
        for ch in s.chars() {
            let key = ime_key_v1 {
                abi_version: IME_ABI_VERSION,
                vk: ch as u32,
                ch: ch as u32,
                mods: 0,
                key_down: 1,
                is_repeat: 0,
                is_injected: 0,
                _reserved: 0,
            };
            ime_key(inst, &key, &mut out);
        }
        // giữa các vòng: reset để không dồn buffer (đo đúng chi phí 1 từ)
        ime_reset(inst);
    });
    ime_instance_free(inst);
    m
}

/// P0-6 §9: `ime_session_event` (KeyDown chữ thường) của session CÓ engine (SF-SO) trên ĐÚNG chuỗi
/// gõ và cách đo của [`bench_ime_key`] — ngân sách tương đối `p99 ≤ ime_key p99 + 10 µs`
/// ([`SESSION_EVENT_EXTRA_P99_NS`]) kiểm ngay trong cùng lượt đo (không phụ thuộc máy).
/// Đo cả phần ABI: chụp ảnh session để hoàn nguyên khi tràn bộ đệm (clone engine mỗi phím).
fn bench_session_event(iters: usize) -> Measurement {
    let cfg = ime_session_config_v1 {
        abi_version: IME_SESSION_ABI_VERSION,
        caps: IME_SCAP_PREEDIT | IME_SCAP_KEY_UP_EVENTS | IME_SCAP_ENGINE,
        config_json: std::ptr::null(),
        config_len: 0,
    };
    let mut s: *mut ime_session = std::ptr::null_mut();
    let rc = ime_session_new(&cfg, &mut s);
    assert_eq!(rc, IME_OK, "session có engine phải tạo được");
    // Cùng ngữ cảnh ô với bench_ime_key (body, preedit).
    let focus = ime_session_event_v1 {
        abi_version: IME_SESSION_ABI_VERSION,
        kind: IME_SEV_FOCUS_IN,
        vk: 0,
        ch: IME_CAP_PREEDIT | IME_CAP_INJECT_VK,
        mods: 0,
        now_ms: 0,
        text: std::ptr::null(),
        text_len: 0,
        arg: IME_FIELD_BODY,
    };
    // SAFETY: out là struct POD, mọi trường số 0 hợp lệ.
    let mut out: ime_session_out_v1 = unsafe { std::mem::zeroed() };
    out.abi_version = IME_SESSION_ABI_VERSION;
    assert_eq!(ime_session_event(s, &focus, &mut out), IME_OK);
    let mut now = 1u64;
    let m = measure("session_event", iters, 8, |i| {
        let w = TYPE_SAMPLES[i % TYPE_SAMPLES.len()];
        for ch in w.chars() {
            now += 30;
            let ev = ime_session_event_v1 {
                abi_version: IME_SESSION_ABI_VERSION,
                kind: IME_SEV_KEYDOWN,
                vk: ch.to_ascii_uppercase() as u32,
                ch: ch as u32,
                mods: 0,
                now_ms: now,
                text: std::ptr::null(),
                text_len: 0,
                arg: 0,
            };
            out.abi_version = IME_SESSION_ABI_VERSION;
            ime_session_event(s, &ev, &mut out);
        }
        // giữa các vòng: reset như bench_ime_key (đo đúng chi phí 1 từ)
        let reset = ime_session_event_v1 {
            abi_version: IME_SESSION_ABI_VERSION,
            kind: IME_SEV_RESET,
            vk: 0,
            ch: 0,
            mods: 0,
            now_ms: now,
            text: std::ptr::null(),
            text_len: 0,
            arg: IME_SRESET_FOCUS,
        };
        out.abi_version = IME_SESSION_ABI_VERSION;
        ime_session_event(s, &reset, &mut out);
    });
    ime_session_free(s);
    m
}

/// P0-6 §9: `session_event` p99 được phép hơn `ime_key` p99 tối đa 10 µs.
const SESSION_EVENT_EXTRA_P99_NS: u128 = 10_000;

/// Ngân sách TƯƠNG ĐỐI của session (P0-6 §9) — so trong cùng lượt đo nên không cần baseline.
fn check_session_budget(fresh: &[Measurement], lines: &mut Vec<String>, fails: &mut Vec<String>) {
    let key = fresh.iter().find(|m| m.name == "ime_key");
    let sess = fresh.iter().find(|m| m.name == "session_event");
    let (Some(key), Some(sess)) = (key, sess) else {
        return;
    };
    let limit = key.p99_ns + SESSION_EVENT_EXTRA_P99_NS;
    let abs = SESSION_EVENT_P99_ABS_NS;
    lines.push(format!(
        "  {:<22} p50 {:>8} ns · p99 {:>9} ns / ngân sách P0-6 §9: ≤ ime_key p99 + 10 µs = {limit} ns · PERF-3: ≤ 1 ms = {abs} ns",
        sess.name, sess.p50_ns, sess.p99_ns
    ));
    if sess.p99_ns > limit {
        fails.push(format!(
            "session_event: p99 {} ns VƯỢT ngân sách P0-6 §9 ({limit} ns = ime_key p99 {} + 10 µs)",
            sess.p99_ns, key.p99_ns
        ));
    }
    // PERF-3: gate tuyệt đối đầu-cuối phần TextVN (mọi OS/target).
    if sess.p99_ns > abs {
        fails.push(format!(
            "session_event: p99 {} ns VƯỢT ngân sách TUYỆT ĐỐI PERF-3 {abs} ns (1 ms)",
            sess.p99_ns
        ));
    }
}

fn zero_result() -> ime_result_v1 {
    ime_result_v1 {
        abi_version: 0,
        action: 0,
        delete_count: 0,
        insert_len: 0,
        preedit_len: 0,
        cursor_left: 0,
        flags: 0,
        insert: [0; IME_MAX_TEXT],
        preedit: [0; IME_MAX_TEXT],
    }
}

/// `parse_config` — parser chạy khi user bấm "Áp dụng" trong Settings (WIN-053).
fn bench_parse_config(iters: usize) -> Measurement {
    const CFG: &str = r#"{"config_version":1,"method":"telex","diacritic_style":"new",
        "auto_restore_english":true,"auto_capitalize":true,"macro_trigger":"tab",
        "macros":[{"trigger":"cty","expand":"Công ty TNHH","when":"always"}]}"#;
    measure("parse_config", iters, 16, |_| {
        // Cùng đường FFI dùng: `ime_reload_config` parse rồi đổi options.
        let mut inst: *mut ime_instance = std::ptr::null_mut();
        ime_instance_new(std::ptr::null(), 0, &mut inst);
        ime_reload_config(inst, CFG.as_ptr(), CFG.len());
        ime_instance_free(inst);
    })
}

/// `ime_strategy_resolve` — ngân sách p99 < 2 ms (P0-3 §3.3).
fn bench_resolve(iters: usize) -> Measurement {
    let ctx = ime_context_v1 {
        abi_version: IME_ABI_VERSION,
        enabled: 1,
        secure: 0,
        field_role: IME_FIELD_ADDRESS_BAR,
        caps: IME_CAP_SELECTION | IME_CAP_FIELD_DETECT,
        app_id: std::ptr::null(),
        element_name: std::ptr::null(),
        hint: -1,
    };
    let mut strategy: i64 = 0;
    measure("ime_strategy_resolve", iters, 128, |_| {
        ime_strategy_resolve(&ctx, std::ptr::null(), 0, &mut strategy);
    })
}

/// WIN-031: mô phỏng 200 cửa sổ/app đã có snapshot UIA trong cache. Đường này
/// chỉ lấy cache + dựng FieldContext + resolve strategy; tuyệt đối không gọi
/// UIA đồng bộ, vì hook callback không được block trên COM/UIA.
fn bench_field_switch_resolve(iters: usize) -> Measurement {
    const APPS: u64 = 200;
    let mut cache = ProbeCache::new(std::time::Duration::from_secs(2));
    for hwnd in 0..APPS {
        cache.insert(
            hwnd,
            ProbeSnapshot {
                field_role: IME_FIELD_BODY,
                security: SecurityState::NonSecure,
            },
            std::time::Duration::ZERO,
        );
    }
    measure("field_switch_resolve", iters, 64, |i| {
        let hwnd = (i as u64) % APPS;
        let snapshot = cache
            .get(&hwnd, std::time::Duration::from_millis(1))
            .expect("seed cache must be alive during benchmark");
        let mut ctx = FieldContext::pending(
            format!("app-{hwnd}.exe"),
            IME_CAP_PREEDIT | IME_CAP_FIELD_DETECT,
            1,
        );
        assert!(ctx.apply_probe(1, snapshot.field_role, snapshot.security));
        black_box(ctx.resolve_strategy(true, None));
    })
}

fn platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "win"
    } else if cfg!(target_os = "macos") {
        "mac"
    } else {
        "linux"
    }
}

/// Ánh xạ `(std::env::consts::ARCH, std::env::consts::OS)` sang Rust target triple chuẩn.
fn target_triple_for(arch: &str, os: &str) -> &'static str {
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

fn host_target_triple() -> &'static str {
    target_triple_for(std::env::consts::ARCH, std::env::consts::OS)
}

/// Chọn `perf/baseline-<triple>.json` nếu tồn tại; chỉ fallback về `perf/baseline-win.json`
/// khi host CHÍNH LÀ x86_64-windows (baseline-win là số thật của triple đó). Host khác mà
/// không có baseline của arch mình ⇒ `None` — caller phải SKIP với cảnh báo (R2-176: cấm
/// so số ARM/linux với số x86_windows, đó là gate vô nghĩa/fail-open).
fn resolve_baseline_path(dir: &std::path::Path, triple: &str) -> Option<std::path::PathBuf> {
    let specific = dir.join(format!("baseline-{triple}.json"));
    if specific.is_file() {
        return Some(specific);
    }
    (triple == "x86_64-pc-windows-msvc").then(|| dir.join("baseline-win.json"))
}

/// Provenance bắt buộc trong baseline (R2-176 — số liệu giả bị chặn khi đọc): `run` phải
/// có (CI run id hoặc "local-<nguồn>"), và `triple` (nếu ghi) phải khớp host; baseline cũ
/// không ghi `triple` chỉ được nhận khi host là x86_64-windows (kỷ nguyên baseline-win).
pub fn validate_baseline(old: &str, triple: &str) -> Result<(), String> {
    let run = num_str(old, "\"run\"");
    if run.is_empty() {
        return Err("baseline thiếu provenance `run` — re-record bằng `textvn-bench write --auto` từ CI (R2-176)".into());
    }
    // PERF-1 review 2026-11-28: trên CI không được chấp nhận số máy dev — số
    // "local-dev" được ghi trên máy ai đó rồi commit lên thì gate mất nghĩa.
    if std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true") && run.starts_with("local-dev") {
        return Err(format!(
            "baseline ghi `run: {run}` nhưng đang chạy trên CI — commit số thật re-record từ runner (R2-176)"
        ));
    }
    if let Some(t) = json_str(old, "\"triple\"") {
        if t != triple {
            return Err(format!(
                "baseline của `{t}` nhưng host là `{triple}` — không so chéo arch (R2-176)"
            ));
        }
    } else if triple != "x86_64-pc-windows-msvc" {
        return Err(format!(
            "baseline không ghi `triple` chỉ hợp lệ trên x86_64-windows, host là `{triple}` (R2-176)"
        ));
    }
    Ok(())
}

/// Giá trị chuỗi của khoá `"key":"..."` (JSON phẳng của bench tự viết).
fn json_str(text: &str, key: &str) -> Option<String> {
    let pat = format!("{key}:");
    let p = text.find(&pat)? + pat.len();
    let rest = text[p..].trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest.chars().take_while(|c| *c != '"').collect())
}

/// Giá trị của khoá `"key":` — chuỗi hoặc số (dạng chữ), dùng chung cho provenance.
fn num_str(text: &str, key: &str) -> String {
    let pat = format!("{key}:");
    let Some(p) = text.find(&pat) else {
        return String::new();
    };
    let rest = text[p + pat.len()..].trim_start();
    match rest.strip_prefix('"') {
        Some(q) => q.chars().take_while(|c| *c != '"').collect(),
        None => rest.chars().take_while(char::is_ascii_digit).collect(),
    }
}

fn render(all: &[Measurement], with_platform: bool, dream: &DreamRsiStat) -> String {
    let mut s = String::from("{\n  \"schema\": \"textvn-bench.v1\",\n");
    if with_platform {
        let _ = writeln!(s, "  \"platform\": \"{}\",", platform());
        let _ = writeln!(s, "  \"target\": \"{}\",", host_target_triple());
    }
    // Provenance R2-176: ai ghi số này (CI run id, hoặc nguồn máy dev) — validate_baseline
    // từ chối mọi baseline thiếu `run` để số liệu giả không thể qua gate.
    let run = std::env::var("GITHUB_RUN_ID").unwrap_or_else(|_| "local-dev".into());
    let _ = writeln!(s, "  \"triple\": \"{}\",", host_target_triple());
    let _ = writeln!(s, "  \"run\": \"{run}\",");
    let _ = writeln!(
        s,
        "  \"regression_pct\": {REGRESSION_PCT},\n  \"measurements\": ["
    );
    for (i, m) in all.iter().enumerate() {
        let comma = if i + 1 == all.len() { "" } else { "," };
        let _ = writeln!(s, "    {}{}", m.to_json(), comma);
    }
    let _ = writeln!(s, "  ],\n  \"dream_rsi\": {}", dream.to_json());
    s.push_str("}\n");
    s
}

/// So baseline cũ với số đo mới. `Ok` = trong ngân sách; `Err` = danh sách hồi quy.
///
/// **Hồi quy so `p50`, không so `p99`**: ở thang nano-giây, p99 bị chi phối bởi nhiễu
/// timer/scheduler (đo lại liên tiếp ra ±80%), nên ngưỡng 10% trên p99 là ngưỡng trên
/// tiếng ồn. `p99` vẫn được kiểm — theo **ngân sách tuyệt đối** (0.5 ms / 2 ms, P0-3 §3.3),
/// đó mới là con số có ý nghĩa cho người dùng.
/// E164: bỏ mọi khoảng trắng NGOÀI chuỗi JSON (giữ nguyên trong chuỗi, kể cả `\"`) — baseline nhiều dòng và một
/// dòng đọc như nhau. 0 dependency (gate `cargo deny`, Cargo.toml).
fn compact_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let (mut in_str, mut esc) = (false, false);
    for c in s.chars() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
            out.push(c);
        } else if !c.is_whitespace() {
            out.push(c);
        }
    }
    out
}

fn compare(
    baseline_json: &str,
    fresh: &[Measurement],
    dream: &DreamRsiStat,
) -> Result<String, Vec<String>> {
    let mut fails = Vec::new();
    let mut lines = vec![format!(
        "platform={} — hồi quy theo p50 (ngưỡng {REGRESSION_PCT}%), p99 so ngân sách tuyệt đối",
        platform()
    )];
    for m in fresh {
        if m.name == "session_event" {
            continue; // P0-6 §9 — ngân sách tương đối ở check_session_budget
        }
        let key = format!("\"name\":\"{}\"", m.name);
        let Some(pos) = baseline_json.find(&key) else {
            fails.push(format!("{}: không có trong baseline", m.name));
            continue;
        };
        let tail = &baseline_json[pos..];
        let Some(p50_at) = tail.find("\"p50_ns\":") else {
            fails.push(format!("{}: baseline thiếu p50", m.name));
            continue;
        };
        let num: String = tail[p50_at + 9..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        let Ok(old_p50) = num.parse::<f64>() else {
            fails.push(format!("{}: baseline p50 không đọc được", m.name));
            continue;
        };
        let pct = if old_p50 > 0.0 {
            (m.p50_ns as f64 - old_p50) / old_p50 * 100.0
        } else {
            0.0
        };
        // Ngân sách tuyệt đối (P0-3 §3.3) kiểm trước — không đợi hồi quy mới biết.
        let budget = m.budget_ns();
        if budget > 0 && m.p99_ns > budget {
            fails.push(format!(
                "{}: p99 {} ns VƯỢT ngân sách {budget} ns",
                m.name, m.p99_ns
            ));
        }
        // Dưới ngưỡng nhiễu (timer ~100 ns) thì % là vô nghĩa → chỉ so ngân sách, ghi rõ.
        let noisy = old_p50 < NOISE_FLOOR_NS;
        if !noisy && pct > REGRESSION_PCT {
            fails.push(format!(
                "{}: p50 {old_p50:.0} → {} ns ({pct:+.1}%)",
                m.name, m.p50_ns
            ));
        }
        lines.push(format!(
            "  {:<22} p50 {:>8} ns · p99 {:>9} ns / ngân sách {budget} · {}",
            m.name,
            m.p50_ns,
            m.p99_ns,
            if noisy {
                format!("bỏ qua % (p50 < {NOISE_FLOOR_NS:.0} ns — dưới nhiễu timer)")
            } else {
                format!("baseline p50 {old_p50:>8.0} ns · {pct:+6.1}%")
            }
        ));
    }
    check_session_budget(fresh, &mut lines, &mut fails);
    // P10 Dream RSI (G19c): KSR-oracle giảm / nhiễu tăng so baseline = fail.
    check_dream_rsi(baseline_json, dream, &mut lines, &mut fails);
    if fails.is_empty() {
        Ok(lines.join("\n"))
    } else {
        Err(fails)
    }
}

/// Số vòng đo và **giữ vòng nhanh nhất** (best-of-N).
///
/// Lý do: tiến trình khác trên máy làm một vòng chậm đi, không phải code chậm đi. Chuẩn của
/// micro-bench là lấy **nhỏ nhất** trong N vòng — nó loại nhiễu lên từ hệ điều hành mà vẫn
/// giữ được xu hướng hồi quy thật của code. (Đo liên tiếp 3 vòng: chênh nhau tới 13% nếu
/// chỉ lấy 1 vòng ngẫu nhiên.)
const ROUNDS: u32 = 3;

// --- P10 Dream RSI (G19c): KSR-oracle trên corpus văn phòng — khối DETERMINISTIC ---
//
// RSI-1 (P0-7 Luồng R): hấp thụ spike SPK-RSI (`spikes/rsi-oracle` — đã xoá sau
// hấp thụ). Số cũ 21%/22% đến từ chính sách bench "gõ nửa từ → Tab khi có BẤT
// KỲ chữ mờ": nhận cả chữ mờ SAI nên phóng đại tiết kiệm (spike đo: bench
// 22,9% nhưng KSR-oracle 5,7%; VI 10,1%). Từ 0.2.96 người dùng mô phỏng chỉ
// nhận chữ mờ là **tiền tố đúng của phần còn lại** và hết ở ranh giới từ
// (Trnka & McCoy 2008) ⇒ `saved_keys` = KSR-oracle trung thực; kèm
// precision@ghost, nhiễu/100 phím, độ sâu chuỗi Tab nối tiếp (R2-173).

/// Corpus mô phỏng gõ văn phòng: VN Telex (transform thật) + EN từ điển phổ thông.
/// KHÔNG phụ thuộc máy (không timing) — cùng số trên 3 OS ⇒ so baseline được tuyệt đối.
const RSI_WORDS: [&str; 16] = [
    // VN gõ Telex (transform thật → engine học + ghost)
    "duocj", "tooi", "lamf", "vaof", "khoong", "ddeer", "vangf", "moocj",
    // EN (completion qua en_words10k / freq3000)
    "release", "report", "team", "project", "client", "contract", "review", "meeting",
];

/// RSI-2 (tách tập): câu văn phòng viết MỚI cho spike SPK-RSI, KHÔNG trùng
/// `data/*phrases*` (trigram overlap = 0 — kiểm chứng ở spike; RSI-2 sẽ chuyển
/// sang `corpus/eval/` + REUSE.toml). `xtask gen-*` KHÔNG được nạp corpus này
/// vào dữ liệu dự đoán — tệp đó đã sai thì gate KSR tự trắng.
const HELDOUT_VI: &str = include_str!("../../../corpus/eval/vi_office.txt");
const HELDOUT_EN: &str = include_str!("../../../corpus/eval/en_office.txt");

// Bộ mô phỏng văn bản: MỘT nguồn `textvn_core::sim::apply` (SIM-1, G22 — trước là bản sao thứ 13).
fn sim_press(e: &mut Engine, buf: &mut Vec<char>, k: &KeyEvent) {
    let out = e.key(k);
    textvn_core::sim::apply(buf, &out.action, k);
}

fn special_key(code: u32, ch: char) -> KeyEvent {
    KeyEvent {
        vk: code,
        ch: ch as u32,
        key_down: true,
        ..Default::default()
    }
}
fn tab_key() -> KeyEvent {
    special_key(vk::TAB, '\t')
}
fn space_key() -> KeyEvent {
    special_key(vk::SPACE, ' ')
}
fn enter_key() -> KeyEvent {
    special_key(vk::RETURN, '\n')
}

/// Telex: chữ Việt có dấu → chuỗi phím (kiểu gõ dấu cuối từ, như người dùng UniKey phổ biến).
const SIM_VOWELS: [(&str, &str); 12] = [
    ("aàáảãạ", "a"),
    ("ăằắẳẵặ", "aw"),
    ("âầấẩẫậ", "aa"),
    ("eèéẻẽẹ", "e"),
    ("êềếểễệ", "ee"),
    ("iìíỉĩị", "i"),
    ("oòóỏõọ", "o"),
    ("ôồốổỗộ", "oo"),
    ("ơờớởỡợ", "ow"),
    ("uùúủũụ", "u"),
    ("ưừứửữự", "uw"),
    ("yỳýỷỹỵ", "y"),
];
const SIM_TONE_KEYS: [char; 6] = ['\0', 'f', 's', 'r', 'x', 'j'];

fn telex_keys(word: &str) -> String {
    let mut out = String::new();
    let mut tone = '\0';
    for c in word.chars() {
        if c == 'đ' {
            out.push_str("dd");
            continue;
        }
        let mut hit = false;
        for (set, base) in SIM_VOWELS {
            if let Some(pos) = set.chars().position(|v| v == c) {
                out.push_str(base);
                if pos > 0 {
                    tone = SIM_TONE_KEYS[pos];
                }
                hit = true;
                break;
            }
        }
        if !hit {
            out.push(c);
        }
    }
    if tone != '\0' {
        out.push(tone);
    }
    out
}

// ---------------------------------------------------------------------------------------
// Corpus → câu (chuỗi phím từng từ) + văn bản đích (gõ với dự đoán TẮT).
// ---------------------------------------------------------------------------------------

struct Sentence {
    /// Phím từng từ (không gồm dấu cách/Enter).
    words: Vec<Vec<KeyEvent>>,
    /// Văn bản đích của cả câu (kết thúc bằng '\n').
    target: Vec<char>,
    /// Vị trí trong `target` ngay sau dấu phân cách của từ i (dấu cách hoặc '\n').
    sep_end: Vec<usize>,
}

fn sim_opts() -> EngineOptions {
    EngineOptions {
        method: Method::Telex,
        enabled: true,
        suggest_vn_complete: true,
        suggest_space_complete: true,
        auto_restore_english: true,
        // Corpus toàn chữ thường — tắt capitalize để không nhiễu đo (spike SPK-RSI).
        auto_capitalize: false,
        ..Default::default()
    }
}

fn sim_keys(s: &str) -> Vec<KeyEvent> {
    s.chars().map(KeyEvent::char_down).collect()
}

/// Dựng câu từ danh sách chuỗi phím; đích = gõ CÙNG phím với dự đoán TẮT trên
/// engine RIÊNG của câu (engine tự làm oracle chính tả) ⇒ mọi khác biệt chỉ
/// đến từ dự đoán.
fn build_sentence(word_keys: &[Vec<KeyEvent>]) -> Sentence {
    let mut e = Engine::new(EngineOptions {
        suggest_vn_complete: false,
        suggest_space_complete: false,
        ..sim_opts()
    });
    let mut d = Vec::new();
    let mut sep_end = Vec::new();
    let n = word_keys.len();
    for (i, w) in word_keys.iter().enumerate() {
        for k in w {
            sim_press(&mut e, &mut d, k);
        }
        sim_press(
            &mut e,
            &mut d,
            &if i + 1 == n { enter_key() } else { space_key() },
        );
        sep_end.push(d.len());
    }
    Sentence {
        words: word_keys.to_vec(),
        target: d,
        sep_end,
    }
}

/// Corpus held-out → câu. VI encode Telex, EN gõ nguyên. Bỏ (và đếm) câu mà
/// gõ Telex dự đoán-tắt không ra đúng chữ — corpus commit phải rejected = 0
/// (assert ở `dream_rsi_oracle_run`); lệch là lỗi dữ liệu, không phải phím người dùng.
fn build_heldout(text: &str, is_vi: bool) -> (Vec<Sentence>, usize, usize) {
    let mut out = Vec::new();
    let mut lines = 0usize;
    let mut rejected = 0usize;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        lines += 1;
        let words: Vec<&str> = t.split_whitespace().collect();
        let keys: Vec<Vec<KeyEvent>> = words
            .iter()
            .map(|w| {
                sim_keys(&if is_vi {
                    telex_keys(w)
                } else {
                    (*w).to_string()
                })
            })
            .collect();
        let s = build_sentence(&keys);
        let want: String = format!("{}\n", words.join(" "));
        let got: String = s.target.iter().collect();
        if got != want {
            rejected += 1;
            eprintln!(
                "held-out {} bỏ dòng (Telex không tái lập): muốn {want:?} được {got:?}",
                if is_vi { "VI" } else { "EN" }
            );
            continue;
        }
        out.push(s);
    }
    (out, lines, rejected)
}

fn build_bench_corpus() -> Vec<Sentence> {
    (0..3)
        .map(|_| build_sentence(&RSI_WORDS.iter().map(|w| sim_keys(w)).collect::<Vec<_>>()))
        .collect()
}

// ---------------------------------------------------------------------------------------
// Số đo + người dùng oracle
// ---------------------------------------------------------------------------------------

#[derive(Default, Clone, Copy)]
struct OracleStat {
    baseline_keys: u64,
    actual_keys: u64,
    accepts: u64,
    /// Số vị trí phím có chữ mờ (nhìn được, đúng thứ adapter vẽ).
    ghosts_shown: u64,
    /// Chữ mờ đúng (dẫn tới văn bản đích).
    ghosts_good: u64,
    /// Chữ mờ hiện khi văn bản hiện tại CÒN là tiền tố của đích (loại trạng thái
    /// Telex trung gian như `vơ` trước phím dấu — ở đó không ghost nối-thêm nào đúng).
    ghosts_judgeable: u64,
    /// Chữ mờ đúng nhưng dừng giữa từ (người dùng mô phỏng không nhận).
    good_midword: u64,
    /// "chữ mờ == Tab chèn" bị vi phạm (R2-173 invariant).
    invariant_breaks: u64,
    /// câu có văn bản cuối ≠ đích sau khi nhận gợi ý.
    diverged: u64,
    max_chain: u64,
    chained_accepts: u64,
}

impl OracleStat {
    fn ksr_pct(&self) -> f64 {
        if self.baseline_keys == 0 {
            return 0.0;
        }
        100.0 * (self.baseline_keys.saturating_sub(self.actual_keys)) as f64
            / self.baseline_keys as f64
    }
    fn add(&mut self, o: &OracleStat) {
        self.baseline_keys += o.baseline_keys;
        self.actual_keys += o.actual_keys;
        self.accepts += o.accepts;
        self.ghosts_shown += o.ghosts_shown;
        self.ghosts_good += o.ghosts_good;
        self.ghosts_judgeable += o.ghosts_judgeable;
        self.good_midword += o.good_midword;
        self.invariant_breaks += o.invariant_breaks;
        self.diverged += o.diverged;
        self.max_chain = self.max_chain.max(o.max_chain);
        self.chained_accepts += o.chained_accepts;
    }
}

fn sim_baseline_keys(s: &Sentence) -> u64 {
    s.words.iter().map(|w| w.len() as u64 + 1).sum()
}

/// Người dùng oracle (Trnka & McCoy 2008): nhìn chữ mờ tại MỌI phím, chỉ nhận
/// Tab khi `văn bản + chữ mờ` là tiền tố của văn bản đích và hết ở ranh giới từ;
/// chữ mờ hiện mà không khớp = +1 nhiễu. Gồm chuỗi R2-173 (Tab nối tiếp).
///
/// `wrong_ghost` = ĐỘT BIẾN harness (test gate RSI-1): giả lập engine
/// "luôn hiện chữ mờ sai" — mọi vị trí xét được đều +1 nhiễu, không Tab nào được nhận
/// ⇒ KSR rơi về 0 và noise tăng vọt, gate G19c phải ĐỎ.
fn sim_run_oracle(
    e: &mut Engine,
    s: &Sentence,
    wrong_ghost: bool,
    mut log: Option<&mut WordLog>,
) -> OracleStat {
    let mut st = OracleStat {
        baseline_keys: sim_baseline_keys(s),
        ..Default::default()
    };
    let mut d: Vec<char> = Vec::new();
    let n = s.words.len();
    if let Some(l) = log.as_deref_mut() {
        l.words = vec![WordObs::default(); n];
        l.wrong_ghosts.clear();
    }
    let (mut i, mut j) = (0usize, 0usize);
    let mut chain = 0u64;
    while i < n {
        if let Some(g) = e.peek_completion() {
            st.ghosts_shown += 1;
            let judgeable = s.target.starts_with(&d);
            if judgeable {
                st.ghosts_judgeable += 1;
            }
            let mut cand = d.clone();
            cand.extend(g.chars());
            let good = !wrong_ghost && cand.len() > d.len() && s.target.starts_with(&cand);
            if let Some(l) = log.as_deref_mut() {
                l.words[i].ghosts += 1;
                if judgeable && !good {
                    l.words[i].wrong += 1;
                    let start = word_start(s, i).min(d.len());
                    l.wrong_ghosts
                        .push((d[start..].iter().collect(), g.to_string()));
                }
            }
            if good {
                st.ghosts_good += 1;
                let l = cand.len();
                // Hết đúng ở cuối từ k (trước dấu phân cách) hoặc ngay sau dấu phân cách.
                let resume = (i..n).find_map(|k| {
                    if s.sep_end[k] - 1 == l {
                        Some((k, s.words[k].len()))
                    } else if s.sep_end[k] == l && k + 1 < n {
                        Some((k + 1, 0))
                    } else {
                        None
                    }
                });
                if let Some((ni, nj)) = resume {
                    if let Some(l) = log.as_deref_mut() {
                        // Tab phủ phần còn lại của từ i và mọi từ tới ni (ni chỉ khi dừng cuối từ ni).
                        let last = if nj == 0 { ni.saturating_sub(1) } else { ni };
                        for w in &mut l.words[i..=last.min(n - 1)] {
                            w.covered = true;
                        }
                    }
                    sim_press(e, &mut d, &tab_key());
                    st.actual_keys += 1;
                    st.accepts += 1;
                    if chain > 0 {
                        st.chained_accepts += 1;
                    }
                    chain += 1;
                    st.max_chain = st.max_chain.max(chain);
                    if d != cand {
                        st.invariant_breaks += 1;
                        st.diverged += 1;
                        return st; // văn bản đã lệch — dừng câu (phần còn lại không tiết kiệm)
                    }
                    i = ni;
                    j = nj;
                    continue;
                }
                st.good_midword += 1;
                if let Some(l) = log.as_deref_mut() {
                    l.words[i].midword += 1;
                }
            }
        }
        chain = 0;
        let w = &s.words[i];
        if j < w.len() {
            sim_press(e, &mut d, &w[j]);
            j += 1;
        } else {
            sim_press(
                e,
                &mut d,
                &if i + 1 == n { enter_key() } else { space_key() },
            );
            i += 1;
            j = 0;
        }
        st.actual_keys += 1;
    }
    if d != s.target {
        st.diverged += 1;
        // Chẩn đoán (chỉ chữ của corpus eval — không phải phím người dùng, G8).
        if std::env::var_os("TEXTVN_BENCH_DEBUG").is_some() {
            let want: String = s.target.iter().collect();
            let got: String = d.iter().collect();
            eprintln!("dream-rsi lệch đích: muốn {want:?} được {got:?}");
        }
    }
    st
}

// ---------------------------------------------------------------------------------------
// BIZ-2 — miss report (P0-8 §5 "vòng nghiệp vụ"): từ nào người dùng oracle phải gõ tay hết
// và VÌ SAO (không có chữ mờ / chỉ có chữ mờ sai / chữ mờ đúng nhưng dừng giữa từ), cùng
// các chữ mờ sai hay gặp. Tách tập (RSI-2): tập held-out `corpus/eval/` CHỈ ra số tổng hợp
// theo nhóm — không liệt kê từ, để không ai đem từ của tập đánh giá làm dữ liệu (cụm < 6
// token lọt gate eval-leak ⇒ KSR thổi phồng). Bảng chi tiết chỉ lấy từ tập DEV (bench +
// `corpus/dev/`), tập được phép làm đầu vào dữ liệu bản sau.
// ---------------------------------------------------------------------------------------

/// Tập dev tiếng Việt/Anh (BIZ-2) — được soi chi tiết; cấm trùng ≥ 6 token với `corpus/eval/`.
const DEV_VI: &str = include_str!("../../../corpus/dev/vi_office_dev.txt");
const DEV_EN: &str = include_str!("../../../corpus/dev/en_office_dev.txt");

/// Số dòng tối đa mỗi bảng chi tiết của miss report.
const MISS_TOP_N: usize = 50;

/// Quan sát của một từ trong câu, do `sim_run_oracle` ghi khi được truyền `WordLog`.
#[derive(Default, Clone, Copy)]
struct WordObs {
    /// Có lần nhận Tab nào phủ (một phần) từ này.
    covered: bool,
    /// Số vị trí phím trong từ có chữ mờ hiện.
    ghosts: u32,
    /// Chữ mờ hiện khi văn bản còn đúng nhưng chữ mờ dẫn sai.
    wrong: u32,
    /// Chữ mờ đúng nhưng dừng giữa từ (oracle không nhận).
    midword: u32,
}

/// Nhật ký một câu cho miss report.
#[derive(Default)]
struct WordLog {
    words: Vec<WordObs>,
    /// (phần từ đã gõ, chữ mờ sai) theo thứ tự xuất hiện.
    wrong_ghosts: Vec<(String, String)>,
}

/// Vị trí bắt đầu từ `i` trong văn bản đích.
fn word_start(s: &Sentence, i: usize) -> usize {
    if i == 0 {
        0
    } else {
        s.sep_end[i - 1]
    }
}

/// Chữ của từ `i` trong văn bản đích (không gồm dấu phân cách).
fn word_text(s: &Sentence, i: usize) -> String {
    s.target[word_start(s, i)..s.sep_end[i] - 1]
        .iter()
        .collect()
}

/// Lý do bỏ lỡ của một từ gõ tay hết.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum MissReason {
    /// Không có chữ mờ đúng nào và không có chữ mờ sai: chưa có dữ liệu.
    NoGhost,
    /// Chỉ có chữ mờ sai (xếp hạng/cổng ngôn ngữ chọn nhầm).
    WrongGhost,
    /// Có chữ mờ đúng nhưng dừng giữa từ (oracle không nhận) — ngưỡng/độ dài gợi ý.
    MidWord,
}

impl MissReason {
    fn of(o: &WordObs) -> Self {
        if o.midword > 0 {
            MissReason::MidWord
        } else if o.wrong > 0 {
            MissReason::WrongGhost
        } else {
            MissReason::NoGhost
        }
    }
    fn key(self) -> &'static str {
        match self {
            MissReason::NoGhost => "no_ghost",
            MissReason::WrongGhost => "wrong_ghost",
            MissReason::MidWord => "midword",
        }
    }
}

/// Nhóm độ dài từ (ký tự) — 4 nhóm cố định.
const MISS_LEN_BUCKETS: [&str; 4] = ["1-2", "3-4", "5-7", "8+"];

fn len_bucket(chars: usize) -> usize {
    match chars {
        0..=2 => 0,
        3..=4 => 1,
        5..=7 => 2,
        _ => 3,
    }
}

/// Số tổng hợp của một corpus (an toàn cho tập held-out: KHÔNG chứa chữ nào của corpus).
#[derive(Default, Clone, PartialEq, Eq, Debug)]
struct MissAgg {
    words: u64,
    covered: u64,
    missed: u64,
    no_ghost: u64,
    wrong_ghost: u64,
    midword: u64,
    wrong_ghost_events: u64,
    len_words: [u64; 4],
    len_missed: [u64; 4],
}

impl MissAgg {
    fn add_sentence(&mut self, s: &Sentence, log: &WordLog) {
        for (i, o) in log.words.iter().enumerate() {
            let b = len_bucket(word_text(s, i).chars().count());
            self.words += 1;
            self.len_words[b] += 1;
            if o.covered {
                self.covered += 1;
                continue;
            }
            self.missed += 1;
            self.len_missed[b] += 1;
            match MissReason::of(o) {
                MissReason::NoGhost => self.no_ghost += 1,
                MissReason::WrongGhost => self.wrong_ghost += 1,
                MissReason::MidWord => self.midword += 1,
            }
        }
        self.wrong_ghost_events += log.wrong_ghosts.len() as u64;
    }

    fn to_json(&self) -> String {
        let buckets = |v: &[u64; 4]| {
            MISS_LEN_BUCKETS
                .iter()
                .zip(v)
                .map(|(k, n)| format!("\"{k}\":{n}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        format!(
            "{{\"words\":{},\"covered\":{},\"missed\":{},\"by_reason\":{{\"no_ghost\":{},\"wrong_ghost\":{},\"midword\":{}}},\"wrong_ghost_events\":{},\"len_words\":{{{}}},\"len_missed\":{{{}}}}}",
            self.words,
            self.covered,
            self.missed,
            self.no_ghost,
            self.wrong_ghost,
            self.midword,
            self.wrong_ghost_events,
            buckets(&self.len_words),
            buckets(&self.len_missed)
        )
    }
}

/// Chi tiết tập dev: đếm theo từ bỏ lỡ (kèm lý do trội) và theo cặp chữ mờ sai.
#[derive(Default)]
struct MissDetail {
    missed: std::collections::BTreeMap<String, [u64; 3]>,
    wrong: std::collections::BTreeMap<(String, String), u64>,
}

impl MissDetail {
    fn add_sentence(&mut self, s: &Sentence, log: &WordLog) {
        for (i, o) in log.words.iter().enumerate() {
            if !o.covered {
                let r = MissReason::of(o) as usize;
                self.missed.entry(word_text(s, i)).or_default()[r] += 1;
            }
        }
        for (prefix, ghost) in &log.wrong_ghosts {
            *self
                .wrong
                .entry((prefix.clone(), ghost.clone()))
                .or_default() += 1;
        }
    }

    /// Top từ bỏ lỡ: (từ, số lần, lý do trội) — sắp số lần giảm dần, rồi từ tăng dần (tất định).
    fn top_missed(&self) -> Vec<(String, u64, MissReason)> {
        let reasons = [
            MissReason::NoGhost,
            MissReason::WrongGhost,
            MissReason::MidWord,
        ];
        let mut v: Vec<(String, u64, MissReason)> = self
            .missed
            .iter()
            .map(|(w, c)| {
                let (ri, _) = c
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0)))
                    .expect("3 lý do");
                (w.clone(), c.iter().sum(), reasons[ri])
            })
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v.truncate(MISS_TOP_N);
        v
    }

    fn top_wrong(&self) -> Vec<(String, String, u64)> {
        let mut v: Vec<(String, String, u64)> = self
            .wrong
            .iter()
            .map(|((p, g), c)| (p.clone(), g.clone(), *c))
            .collect();
        v.sort_by(|a, b| {
            b.2.cmp(&a.2)
                .then_with(|| a.0.cmp(&b.0))
                .then_with(|| a.1.cmp(&b.1))
        });
        v.truncate(MISS_TOP_N);
        v
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

/// Kết quả miss report: số tổng hợp mọi corpus + chi tiết riêng tập dev.
struct MissReport {
    eval_vi: MissAgg,
    eval_en: MissAgg,
    bench: MissAgg,
    dev_vi: MissAgg,
    dev_en: MissAgg,
    dev_rejected: usize,
    detail: MissDetail,
}

/// Chạy miss report. Held-out đi ĐÚNG thứ tự của `dream_rsi_oracle_run` (bench → VI → EN
/// trên một engine) ⇒ số tổng hợp khớp phép đo gate. Tập dev chạy trên engine RIÊNG (bench
/// trước để ấm như người dùng) — không làm lệch số held-out.
fn miss_report_run(wrong_ghost: bool) -> MissReport {
    let bench_corpus = build_bench_corpus();
    let (vi, _, _) = build_heldout(HELDOUT_VI, true);
    let (en, _, _) = build_heldout(HELDOUT_EN, false);
    let (dvi, _, rej_dvi) = build_heldout(DEV_VI, true);
    let (den, _, rej_den) = build_heldout(DEV_EN, false);

    let mut log = WordLog::default();
    let mut bench = MissAgg::default();
    let mut eval_vi = MissAgg::default();
    let mut eval_en = MissAgg::default();
    let mut detail = MissDetail::default();

    let mut e = Engine::new(sim_opts());
    for s in &bench_corpus {
        sim_run_oracle(&mut e, s, wrong_ghost, Some(&mut log));
        bench.add_sentence(s, &log);
        detail.add_sentence(s, &log);
    }
    for s in &vi {
        sim_run_oracle(&mut e, s, wrong_ghost, Some(&mut log));
        eval_vi.add_sentence(s, &log);
    }
    for s in &en {
        sim_run_oracle(&mut e, s, wrong_ghost, Some(&mut log));
        eval_en.add_sentence(s, &log);
    }

    let mut dev_vi = MissAgg::default();
    let mut dev_en = MissAgg::default();
    let mut e = Engine::new(sim_opts());
    for s in &bench_corpus {
        sim_run_oracle(&mut e, s, wrong_ghost, None);
    }
    for s in &dvi {
        sim_run_oracle(&mut e, s, wrong_ghost, Some(&mut log));
        dev_vi.add_sentence(s, &log);
        detail.add_sentence(s, &log);
    }
    for s in &den {
        sim_run_oracle(&mut e, s, wrong_ghost, Some(&mut log));
        dev_en.add_sentence(s, &log);
        detail.add_sentence(s, &log);
    }
    MissReport {
        eval_vi,
        eval_en,
        bench,
        dev_vi,
        dev_en,
        dev_rejected: rej_dvi + rej_den,
        detail,
    }
}

impl MissReport {
    /// JSON máy đọc (`schema: textvn-miss.v1`). Khối `heldout` chỉ có số — không chữ của corpus.
    fn to_json(&self) -> String {
        let missed = self
            .detail
            .top_missed()
            .iter()
            .map(|(w, c, r)| {
                format!(
                    "{{\"word\":\"{}\",\"count\":{c},\"reason\":\"{}\"}}",
                    json_escape(w),
                    r.key()
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let wrong = self
            .detail
            .top_wrong()
            .iter()
            .map(|(p, g, c)| {
                format!(
                    "{{\"typed\":\"{}\",\"ghost\":\"{}\",\"count\":{c}}}",
                    json_escape(p),
                    json_escape(g)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"schema\":\"textvn-miss.v1\",\"heldout\":{{\"vi\":{},\"en\":{}}},\"dev\":{{\"bench\":{},\"vi\":{},\"en\":{},\"rejected\":{},\"top_missed\":[{missed}],\"top_wrong_ghosts\":[{wrong}]}}}}",
            self.eval_vi.to_json(),
            self.eval_en.to_json(),
            self.bench.to_json(),
            self.dev_vi.to_json(),
            self.dev_en.to_json(),
            self.dev_rejected,
        )
    }

    /// Bảng Markdown cho người đọc (stdout).
    fn to_markdown(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "# Miss report Dream RSI (BIZ-2)\n");
        let _ = writeln!(
            s,
            "Từ người dùng oracle phải gõ tay hết, theo lý do. Tập held-out (`corpus/eval/`) chỉ có số tổng hợp — không liệt kê từ (RSI-2: chống rò rỉ tập đánh giá).\n"
        );
        let _ = writeln!(
            s,
            "| Corpus | Từ | Được gợi ý | Bỏ lỡ | không chữ mờ | chữ mờ sai | dừng giữa từ | lượt chữ mờ sai |"
        );
        let _ = writeln!(s, "|---|---:|---:|---:|---:|---:|---:|---:|");
        for (name, a) in [
            ("held-out VI", &self.eval_vi),
            ("held-out EN", &self.eval_en),
            ("dev bench", &self.bench),
            ("dev VI", &self.dev_vi),
            ("dev EN", &self.dev_en),
        ] {
            let _ = writeln!(
                s,
                "| {name} | {} | {} | {} ({:.1}%) | {} | {} | {} | {} |",
                a.words,
                a.covered,
                a.missed,
                pct(a.missed, a.words),
                a.no_ghost,
                a.wrong_ghost,
                a.midword,
                a.wrong_ghost_events
            );
        }
        let _ = writeln!(s, "\n## Bỏ lỡ theo độ dài từ (held-out VI+EN)\n");
        let _ = writeln!(s, "| Độ dài | Từ | Bỏ lỡ |");
        let _ = writeln!(s, "|---|---:|---:|");
        for (b, name) in MISS_LEN_BUCKETS.iter().enumerate() {
            let w = self.eval_vi.len_words[b] + self.eval_en.len_words[b];
            let m = self.eval_vi.len_missed[b] + self.eval_en.len_missed[b];
            let _ = writeln!(s, "| {name} | {w} | {m} ({:.1}%) |", pct(m, w));
        }
        let _ = writeln!(s, "\n## Top {MISS_TOP_N} từ bỏ lỡ (chỉ tập dev)\n");
        let _ = writeln!(s, "| # | Từ | Lần | Lý do trội |");
        let _ = writeln!(s, "|---:|---|---:|---|");
        for (k, (w, c, r)) in self.detail.top_missed().iter().enumerate() {
            let _ = writeln!(s, "| {} | {w} | {c} | {} |", k + 1, r.key());
        }
        let _ = writeln!(s, "\n## Top {MISS_TOP_N} chữ mờ sai (chỉ tập dev)\n");
        let _ = writeln!(s, "| # | Đã gõ | Chữ mờ | Lần |");
        let _ = writeln!(s, "|---:|---|---|---:|");
        for (k, (p, g, c)) in self.detail.top_wrong().iter().enumerate() {
            let _ = writeln!(s, "| {} | `{p}` | `{g}` | {c} |", k + 1);
        }
        s
    }
}

/// Một phép đo Dream RSI (oracle) trên toàn corpus.
#[derive(Clone)]
struct DreamRsiStat {
    /// Tổng 3 corpus: phím MÃ không prediction / phím thật (oracle) / tiết kiệm.
    baseline_keys: u64,
    actual_keys: u64,
    saved_keys: u64,
    /// KSR-oracle tổng = saved_keys × 100 / baseline_keys (làm tròn nguyên cho JSON).
    savings_rate_pct: u64,
    /// KSR-oracle theo corpus: bench 16 từ · VI held-out · EN held-out (số nguyên phím).
    bench_baseline: u64,
    bench_saved: u64,
    vi_baseline: u64,
    vi_saved: u64,
    en_baseline: u64,
    en_saved: u64,
    /// Đo chất lượng chữ mờ (oracle): hiện / đúng / xét được / đúng-giữa-từ.
    ghosts_shown: u64,
    ghosts_good: u64,
    ghosts_judgeable: u64,
    good_midword: u64,
    /// Chất lượng chữ mờ theo corpus (RSI-7: nhiễu VI phải giảm rõ so spike 45.2/100).
    vi_ghosts_shown: u64,
    vi_ghosts_good: u64,
    vi_actual: u64,
    en_ghosts_shown: u64,
    en_ghosts_good: u64,
    en_actual: u64,
    /// Chuỗi Tab nối tiếp (R2-173).
    max_chain: u64,
    chained_accepts: u64,
    /// Corpus held-out: câu đo được / câu bỏ (Telex không tái lập được chữ —
    /// từ EN mâu thuẫn Việt có chủ ý như "this/of/if/last", R2-56). Thông tin,
    /// không gate: corpus co/giãn ⇒ số KSR đổi ⇒ re-record baseline có ý thức.
    vi_sentences: usize,
    vi_rejected: usize,
    en_sentences: usize,
    en_rejected: usize,
    /// Bất biến/đích: phải luôn = 0, > 0 là lỗi engine (gate đỏ).
    invariant_breaks: u64,
    diverged: u64,
    /// Counters từ engine (đối chiếu chéo — saved_keys đo phím gõ thô,
    /// engine_chars_saved đo ký tự/glyph theo hook DreamRsi).
    engine_accepts: u64,
    engine_chars_saved: u64,
    /// RSI-3 (P0-8 §4 KPI "Học cá nhân"): KSR-oracle tiết kiệm (phím) trên held-out khi "người
    /// dùng" gõ lại đúng các câu đó — lượt 1 (engine mới, chưa học) · lượt 2 cùng phiên (học
    /// trong phiên) · lượt 2 sau KHỞI ĐỘNG LẠI (học đã lưu qua drain → `merge_deltas` → config →
    /// `options_from_config`, đúng đường tray/adapter).
    learn: LearnStat,
}

/// Số đo học cá nhân theo ngôn ngữ (phím tiết kiệm; mẫu số = `vi_baseline`/`en_baseline`).
#[derive(Default, Clone, Copy)]
struct LearnStat {
    vi_first: u64,
    vi_session: u64,
    vi_restart: u64,
    en_first: u64,
    en_session: u64,
    en_restart: u64,
    /// Số từ/cụm đã vào hồ sơ sau lượt 1 (đối chiếu: đường lưu thật sự chạy).
    vi_profile_words: u64,
    en_profile_words: u64,
    /// E107: vi phạm "chữ mờ == Tab chèn" + câu lệch đích trong 3 lượt học (phải = 0).
    invariant_breaks: u64,
}

impl DreamRsiStat {
    fn ksr_pct(&self) -> f64 {
        pct(self.saved_keys, self.baseline_keys)
    }
    fn precision_pct(&self) -> f64 {
        pct(self.ghosts_good, self.ghosts_shown)
    }
    fn noise_per_100(&self) -> f64 {
        if self.actual_keys == 0 {
            0.0
        } else {
            100.0 * self.noise_stat() as f64 / self.actual_keys as f64
        }
    }
    fn noise_stat(&self) -> u64 {
        self.ghosts_shown.saturating_sub(self.ghosts_good)
    }
    fn to_json(&self) -> String {
        format!(
            "{{\"baseline_keys\":{},\"actual_keys\":{},\"saved_keys\":{},\"savings_rate_pct\":{},\"bench_baseline\":{},\"bench_saved\":{},\"vi_baseline\":{},\"vi_saved\":{},\"en_baseline\":{},\"en_saved\":{},\"ghosts_shown\":{},\"ghosts_good\":{},\"ghosts_judgeable\":{},\"good_midword\":{},\"vi_ghosts_shown\":{},\"vi_ghosts_good\":{},\"vi_actual\":{},\"en_ghosts_shown\":{},\"en_ghosts_good\":{},\"en_actual\":{},\"max_chain\":{},\"chained_accepts\":{},\"invariant_breaks\":{},\"diverged\":{},\"vi_sentences\":{},\"vi_rejected\":{},\"en_sentences\":{},\"en_rejected\":{},\"accepts\":{},\"engine_chars_saved\":{},\"learn_vi_first\":{},\"learn_vi_session\":{},\"learn_vi_restart\":{},\"learn_en_first\":{},\"learn_en_session\":{},\"learn_en_restart\":{},\"learn_vi_profile_words\":{},\"learn_en_profile_words\":{}}}",
            self.baseline_keys,
            self.actual_keys,
            self.saved_keys,
            self.savings_rate_pct,
            self.bench_baseline,
            self.bench_saved,
            self.vi_baseline,
            self.vi_saved,
            self.en_baseline,
            self.en_saved,
            self.ghosts_shown,
            self.ghosts_good,
            self.ghosts_judgeable,
            self.good_midword,
            self.vi_ghosts_shown,
            self.vi_ghosts_good,
            self.vi_actual,
            self.en_ghosts_shown,
            self.en_ghosts_good,
            self.en_actual,
            self.max_chain,
            self.chained_accepts,
            self.invariant_breaks,
            self.diverged,
            self.vi_sentences,
            self.vi_rejected,
            self.en_sentences,
            self.en_rejected,
            self.engine_accepts,
            self.engine_chars_saved,
            self.learn.vi_first,
            self.learn.vi_session,
            self.learn.vi_restart,
            self.learn.en_first,
            self.learn.en_session,
            self.learn.en_restart,
            self.learn.vi_profile_words,
            self.learn.en_profile_words
        )
    }
}

fn pct(a: u64, b: u64) -> f64 {
    if b == 0 {
        0.0
    } else {
        100.0 * a as f64 / b as f64
    }
}

/// Chạy toàn bộ corpus (bench ×3 + VI held-out + EN held-out) qua MỘT engine
/// (state cộng dồn, thứ tự cố định ⇒ tất định). `wrong_ghost` = đột biến test gate.
fn dream_rsi_oracle_run(wrong_ghost: bool) -> DreamRsiStat {
    let bench_corpus = build_bench_corpus();
    let (vi, _vi_lines, rej_vi) = build_heldout(HELDOUT_VI, true);
    let (en, _en_lines, rej_en) = build_heldout(HELDOUT_EN, false);

    let mut e = Engine::new(sim_opts());
    let before = e.dream_rsi_snapshot();
    let mut bench = OracleStat::default();
    let mut vi_stat = OracleStat::default();
    let mut en_stat = OracleStat::default();
    for s in &bench_corpus {
        bench.add(&sim_run_oracle(&mut e, s, wrong_ghost, None));
    }
    for s in &vi {
        vi_stat.add(&sim_run_oracle(&mut e, s, wrong_ghost, None));
    }
    for s in &en {
        en_stat.add(&sim_run_oracle(&mut e, s, wrong_ghost, None));
    }
    let after = e.dream_rsi_snapshot();
    let (vi_first, vi_session, vi_restart, vi_profile_words, vi_breaks) =
        learn_run(&vi, wrong_ghost);
    let (en_first, en_session, en_restart, en_profile_words, en_breaks) =
        learn_run(&en, wrong_ghost);
    let learn = LearnStat {
        vi_first,
        vi_session,
        vi_restart,
        en_first,
        en_session,
        en_restart,
        vi_profile_words,
        en_profile_words,
        invariant_breaks: vi_breaks + en_breaks,
    };
    let mut tot = OracleStat::default();
    tot.add(&bench);
    tot.add(&vi_stat);
    tot.add(&en_stat);
    DreamRsiStat {
        baseline_keys: tot.baseline_keys,
        actual_keys: tot.actual_keys,
        saved_keys: tot.baseline_keys.saturating_sub(tot.actual_keys),
        savings_rate_pct: (tot.ksr_pct()).round() as u64,
        bench_baseline: bench.baseline_keys,
        bench_saved: bench.baseline_keys.saturating_sub(bench.actual_keys),
        vi_baseline: vi_stat.baseline_keys,
        vi_saved: vi_stat.baseline_keys.saturating_sub(vi_stat.actual_keys),
        en_baseline: en_stat.baseline_keys,
        en_saved: en_stat.baseline_keys.saturating_sub(en_stat.actual_keys),
        ghosts_shown: tot.ghosts_shown,
        ghosts_good: tot.ghosts_good,
        ghosts_judgeable: tot.ghosts_judgeable,
        good_midword: tot.good_midword,
        vi_ghosts_shown: vi_stat.ghosts_shown,
        vi_ghosts_good: vi_stat.ghosts_good,
        vi_actual: vi_stat.actual_keys,
        en_ghosts_shown: en_stat.ghosts_shown,
        en_ghosts_good: en_stat.ghosts_good,
        en_actual: en_stat.actual_keys,
        max_chain: tot.max_chain,
        chained_accepts: tot.chained_accepts,
        invariant_breaks: tot.invariant_breaks,
        diverged: tot.diverged,
        vi_sentences: vi.len(),
        vi_rejected: rej_vi,
        en_sentences: en.len(),
        en_rejected: rej_en,
        engine_accepts: after.accepts - before.accepts,
        engine_chars_saved: after.chars_saved - before.chars_saved,
        learn,
    }
}

/// RSI-3: engine cho đo học — như `sim_opts` nhưng BẬT tự học (adapter bật mặc định từ 0.2.74).
fn learn_opts() -> EngineOptions {
    EngineOptions {
        style_learning_enabled: true,
        ..sim_opts()
    }
}

/// `(phím tiết kiệm, vi phạm bất biến + câu lệch)` — E107: lượt học cũng phải giữ "chữ mờ == Tab chèn".
fn saved_on(e: &mut Engine, sents: &[Sentence], wrong_ghost: bool) -> (u64, u64) {
    let mut st = OracleStat::default();
    for s in sents {
        st.add(&sim_run_oracle(e, s, wrong_ghost, None));
    }
    (
        st.baseline_keys.saturating_sub(st.actual_keys),
        st.invariant_breaks + st.diverged,
    )
}

/// RSI-3 (P0-8 §4 "Học cá nhân"): `(lượt 1, lượt 2 cùng phiên, lượt 2 sau khởi động lại, số mục
/// hồ sơ)`. Lượt 1 trên engine mới; phần học được drain như tray (lặp tới `{}` — mỗi lượt drain
/// có trần) và gộp vào `Config.style_profile` bằng `merge_deltas` (trần + decay thật); engine
/// "sau khởi động" nhận `style_words` qua `textvn_session::engine_opts::options_from_config`.
fn learn_run(sents: &[Sentence], wrong_ghost: bool) -> (u64, u64, u64, u64, u64) {
    let mut e = Engine::new(learn_opts());
    let (first, b1) = saved_on(&mut e, sents, wrong_ghost);
    let mut cfg = textvn_config::Config::default();
    for _ in 0..64 {
        let json = e.style_drain_json();
        if json == "{}" {
            break;
        }
        if let Some((words, corrections)) = textvn_config::parse_style_drain(&json) {
            cfg.style_profile.merge_deltas(&words, &corrections);
        }
        // RSI-5 Part 2: bảng phạt lưu theo đúng luật của tray/macOS/Linux (G22).
        textvn_config::StyleRejectionsDrain::parse(&json).apply(&mut cfg.style_profile);
    }
    let (session, b2) = saved_on(&mut e, sents, wrong_ghost);
    let opts = textvn_session::engine_opts::options_from_config(cfg);
    let profile_words = opts.style_words.len() as u64;
    let mut restarted = Engine::new(EngineOptions {
        style_words: opts.style_words,
        style_rejections: opts.style_rejections,
        ..learn_opts()
    });
    let (restart, b3) = saved_on(&mut restarted, sents, wrong_ghost);
    (first, session, restart, profile_words, b1 + b2 + b3)
}

/// Báo cáo người đọc (stdout `dream-rsi`): KSR per corpus + chất lượng chữ mờ.
fn dream_rsi_report(fresh: &DreamRsiStat) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "KSR-oracle tổng {:.1}% (tiết kiệm {}/{} phím) · bench {:.1}% · VI {:.1}% · EN {:.1}%",
        fresh.ksr_pct(),
        fresh.saved_keys,
        fresh.baseline_keys,
        pct(fresh.bench_saved, fresh.bench_baseline),
        pct(fresh.vi_saved, fresh.vi_baseline),
        pct(fresh.en_saved, fresh.en_baseline),
    );
    let _ = writeln!(
        s,
        "precision@ghost {:.1}% (xét được {:.1}%) · nhiễu {:.1}/100 phím · đúng-giữa-từ {} · chuỗi nối sâu nhất {} ({} nhận nối tiếp) · accepts {} · engine_chars_saved {}",
        fresh.precision_pct(),
        pct(fresh.ghosts_good, fresh.ghosts_judgeable),
        fresh.noise_per_100(),
        fresh.good_midword,
        fresh.max_chain,
        fresh.chained_accepts,
        fresh.engine_accepts,
        fresh.engine_chars_saved,
    );
    let _ = writeln!(
        s,
        "học cá nhân (gõ lại held-out): VI {:.1}% → cùng phiên {:.1}% · sau khởi động lại {:.1}% ({} mục hồ sơ) · EN {:.1}% → {:.1}% · {:.1}% ({} mục)",
        pct(fresh.learn.vi_first, fresh.vi_baseline),
        pct(fresh.learn.vi_session, fresh.vi_baseline),
        pct(fresh.learn.vi_restart, fresh.vi_baseline),
        fresh.learn.vi_profile_words,
        pct(fresh.learn.en_first, fresh.en_baseline),
        pct(fresh.learn.en_session, fresh.en_baseline),
        pct(fresh.learn.en_restart, fresh.en_baseline),
        fresh.learn.en_profile_words,
    );
    if fresh.invariant_breaks > 0 {
        let _ = writeln!(
            s,
            "VI PHẠM bất biến chữ mờ≠Tab chèn: {}",
            fresh.invariant_breaks
        );
    }
    if fresh.diverged > 0 {
        let _ = writeln!(s, "câu lệch đích: {}", fresh.diverged);
    }
    let vi_noise = fresh.vi_ghosts_shown.saturating_sub(fresh.vi_ghosts_good);
    let en_noise = fresh.en_ghosts_shown.saturating_sub(fresh.en_ghosts_good);
    let _ = writeln!(
        s,
        "nhiễu theo corpus: VI {:.1}/100 phím ({vi_noise} sai/{} hiện) · EN {:.1}/100 ({en_noise}/{} hiện)",
        pct(vi_noise, fresh.vi_actual),
        fresh.vi_ghosts_shown,
        pct(en_noise, fresh.en_actual),
        fresh.en_ghosts_shown,
    );
    let _ = writeln!(
        s,
        "corpus held-out: VI {} câu (bỏ {}) · EN {} câu (bỏ {}) — từ EN mâu thuẫn Việt (\"this/of/if/last\", R2-56) không tái lập được là loại dự kiến",
        fresh.vi_sentences,
        fresh.vi_rejected,
        fresh.en_sentences,
        fresh.en_rejected
    );
    s
}

/// G19c — Dream RSI hồi quy theo **KSR-oracle** (RSI-1): tiết kiệm phím giả lập
/// người dùng chỉ nhận chữ mờ ĐÚNG giảm so baseline = fail; NHIỄU (chữ mờ sai
/// hiện ra) TĂNG so baseline = fail — đột biến "luôn hiện chữ mờ sai" ⇒ KSR
/// không tăng và noise tăng ⇒ gate đỏ. VI/EN riêng lẻ không được giảm (RSI-7).
/// Bất biến chữ mờ≠Tab (R2-173) và lệch đích phải = 0. Khối `dream_rsi` là
/// deterministic (không timing) nên so tuyệt đối được; baseline cũ thiếu khối
/// → bỏ qua (chỉ ghi chú).
fn check_dream_rsi(
    baseline_json: &str,
    fresh: &DreamRsiStat,
    lines: &mut Vec<String>,
    fails: &mut Vec<String>,
) {
    let Some(pos) = baseline_json.find("\"dream_rsi\"") else {
        lines.push(
            "  dream-rsi: baseline chưa có khối — re-record baseline để bật gate G19c".into(),
        );
        return;
    };
    let tail = &baseline_json[pos..];
    let parse = |key: &str| -> Option<u64> {
        let p = tail.find(key)?;
        let num: String = tail[p + key.len()..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        num.parse().ok()
    };
    let old_saved = parse("\"saved_keys\":");
    let old_vi = parse("\"vi_saved\":");
    let old_en = parse("\"en_saved\":");
    let old_accepts = parse("\"accepts\":");
    let old_noise = parse("\"ghosts_shown\":").zip(parse("\"ghosts_good\":"));
    let old_invariant = parse("\"invariant_breaks\":");
    // RSI-3: KPI "Học cá nhân" — chỉ so khi baseline đã có (baseline cũ ⇒ bỏ qua, không đỏ giả).
    let old_learn: [(&str, Option<u64>, u64); 4] = [
        (
            "VI cùng phiên",
            parse("\"learn_vi_session\":"),
            fresh.learn.vi_session,
        ),
        (
            "VI sau khởi động lại",
            parse("\"learn_vi_restart\":"),
            fresh.learn.vi_restart,
        ),
        (
            "EN cùng phiên",
            parse("\"learn_en_session\":"),
            fresh.learn.en_session,
        ),
        (
            "EN sau khởi động lại",
            parse("\"learn_en_restart\":"),
            fresh.learn.en_restart,
        ),
    ];
    lines.push(format!(
        "  {:<22} KSR-oracle {}/{} phím ({:.1}%) · VI {}/{} · EN {}/{} · nhiễu {:.1}/100 · chuỗi nối {} · accepts {} (G19c)",
        "dream-rsi",
        fresh.saved_keys,
        fresh.baseline_keys,
        fresh.ksr_pct(),
        fresh.vi_saved,
        fresh.vi_baseline,
        fresh.en_saved,
        fresh.en_baseline,
        fresh.noise_per_100(),
        fresh.max_chain,
        fresh.engine_accepts
    ));
    if let Some(old) = old_saved {
        if fresh.saved_keys < old {
            fails.push(format!(
                "dream-rsi: KSR-oracle {old} → {} phím tiết kiệm — G19c: tính năng làm gợi ý kém hơn, không được merge",
                fresh.saved_keys
            ));
        }
    }
    if let Some(old) = old_vi {
        if fresh.vi_saved < old {
            fails.push(format!(
                "dream-rsi: KSR-oracle VI {old} → {} phím — cổng/tính năng làm VI kém hơn (RSI-7), không được merge",
                fresh.vi_saved
            ));
        }
    }
    if let Some(old) = old_en {
        if fresh.en_saved < old {
            fails.push(format!(
                "dream-rsi: KSR-oracle EN {old} → {} phím — cổng/tính năng làm EN kém hơn (RSI-7), không được merge",
                fresh.en_saved
            ));
        }
    }
    if let Some((old_shown, old_good)) = old_noise {
        let old = old_shown.saturating_sub(old_good);
        if fresh.noise_stat() > old {
            fails.push(format!(
                "dream-rsi: nhiễu {old} → {} chữ mờ sai/100 vị trí — chữ mờ sai nhiều hơn baseline (đột biến \"luôn hiện chữ mờ sai\"), không được merge",
                fresh.noise_stat()
            ));
        }
    }
    if let Some(old) = old_accepts {
        if fresh.engine_accepts < old {
            fails.push(format!(
                "dream-rsi: accepts {old} → {} — ít accept hơn baseline = gợi ý tệ hơn",
                fresh.engine_accepts
            ));
        }
    }
    if let Some(old) = old_invariant {
        if fresh.invariant_breaks > old {
            fails.push(format!(
                "dream-rsi: bất biến chữ mờ≠Tab chèn vi phạm {} lần (R2-173) — lỗi engine, không được merge",
                fresh.invariant_breaks
            ));
        }
    }
    lines.push(format!(
        "  {:<22} học cá nhân (phím tiết kiệm lượt 1 / lượt 2 cùng phiên / sau khởi động lại): VI {}/{}/{} · EN {}/{}/{} (RSI-3)",
        "dream-rsi-learn",
        fresh.learn.vi_first,
        fresh.learn.vi_session,
        fresh.learn.vi_restart,
        fresh.learn.en_first,
        fresh.learn.en_session,
        fresh.learn.en_restart
    ));
    for (what, old, now) in old_learn {
        if let Some(old) = old {
            if now < old {
                fails.push(format!(
                    "dream-rsi: học cá nhân {what} {old} → {now} phím tiết kiệm — Dream không còn tiến hoá bằng bản trước (RSI-3/G19), không được merge"
                ));
            }
        }
    }
    if fresh.learn.invariant_breaks > 0 {
        fails.push(format!(
            "dream-rsi: lượt học cá nhân vi phạm bất biến chữ mờ≠Tab chèn / lệch đích {} lần (E107, R2-173) — lỗi engine, không được merge",
            fresh.learn.invariant_breaks
        ));
    }
    if fresh.diverged > 0 {
        fails.push(format!(
            "dream-rsi: {} câu lệch đích — mô phỏng không tái lập được văn bản (oracle chỉ nhận chữ đúng ⇒ không được lệch), không được merge",
            fresh.diverged
        ));
    }
}

/// SF-5 (ngân sách P0-6 §9): đo N vòng, lấy NHỎ NHẤT của TỪNG phân vị (p50, p99, mean) — có thể từ
/// các vòng khác nhau. Nhiễu máy (tiến trình khác, bộ lập lịch) chỉ làm số TĂNG, nên min từng phân
/// vị là ước lượng đúng cho ngân sách p99 (luật E97: không kết luận từ một lượt đo bị nhiễu). Lượt
/// preflight 2026-11-29 dưới tải: p99 `session_event` của vòng có p50 tốt nhất chạm 10,6/10,7 µs
/// trong khi các vòng khác 3,6–6,1 µs.
fn best_of_per_quantile<F: FnMut() -> Measurement>(mut run: F) -> Measurement {
    let mut best: Option<Measurement> = None;
    for _ in 0..ROUNDS {
        let m = run();
        best = Some(match best {
            None => m,
            Some(b) => Measurement {
                name: b.name,
                samples: b.samples,
                p50_ns: b.p50_ns.min(m.p50_ns),
                p99_ns: b.p99_ns.min(m.p99_ns),
                mean_ns: b.mean_ns.min(m.mean_ns),
            },
        });
    }
    best.expect("ROUNDS >= 1")
}

/// E97 (tái diễn trên CI, 2026-11-29): số lượt đo lại TÁCH RỜI để xác nhận một hồi quy p50 trước
/// khi báo đỏ. Runner dùng chung (ubuntu-22.04-arm) có những quãng chậm kéo dài hơn cả `ROUNDS`
/// vòng liền nhau: `parse_config` +11,7% ở cbf15988 trong khi commit đó không đổi một dòng
/// config/core nào và job ubuntu-24.04-arm cùng commit xanh.
const CONFIRM_PASSES: u32 = 2;

/// Gộp hai lượt đo: NHỎ NHẤT của từng phân vị theo tên (nhiễu chỉ làm số tăng — xem
/// [`best_of_per_quantile`]). Mục chỉ có ở một bên được giữ nguyên.
fn merge_min(best: &mut [Measurement], fresh: &[Measurement]) {
    for b in best.iter_mut() {
        if let Some(f) = fresh.iter().find(|f| f.name == b.name) {
            b.p50_ns = b.p50_ns.min(f.p50_ns);
            b.p99_ns = b.p99_ns.min(f.p99_ns);
            b.mean_ns = b.mean_ns.min(f.mean_ns);
        }
    }
}

/// `check`: so baseline; nếu đỏ thì đo lại tối đa `CONFIRM_PASSES` lượt tách rời (gộp min từng mục)
/// và chỉ báo đỏ khi hồi quy VẪN còn. Hồi quy thật tồn tại qua mọi lượt; quãng chậm của runner thì
/// không (E97). Ngân sách tuyệt đối và Dream RSI cũng được so lại trên số đã gộp.
fn compare_confirmed<F: FnMut(u32) -> Vec<Measurement>>(
    baseline_json: &str,
    mut all: Vec<Measurement>,
    dream: &DreamRsiStat,
    mut remeasure: F,
) -> Result<String, Vec<String>> {
    let mut result = compare(baseline_json, &all, dream);
    let mut pass = 0;
    while result.is_err() && pass < CONFIRM_PASSES {
        pass += 1;
        eprintln!("perf: nghi hồi quy — đo lại lượt xác nhận {pass}/{CONFIRM_PASSES} (E97)");
        merge_min(&mut all, &remeasure(pass));
        result = compare(baseline_json, &all, dream);
    }
    result
}

/// Đo N vòng, giữ vòng có `p50` nhỏ nhất.
fn best_of<F: FnMut() -> Measurement>(mut run: F) -> Measurement {
    let mut best: Option<Measurement> = None;
    for _ in 0..ROUNDS {
        let m = run();
        best = Some(match best {
            Some(b) if b.p50_ns <= m.p50_ns => b,
            _ => m,
        });
    }
    best.expect("ROUNDS >= 1")
}

fn main() -> std::process::ExitCode {
    use std::process::ExitCode;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("run");
    let path = args.get(1).cloned();
    // `--iters N` (mặc định 20 000 — đủ chính xác, chạy ~1 giây)
    let iters: usize = args
        .iter()
        .position(|a| a == "--iters")
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);

    if cmd == "miss-report" {
        // BIZ-2: `miss-report [--json <tệp>]` — Markdown ra stdout; JSON máy đọc ra tệp nếu có.
        let report = miss_report_run(false);
        if report.dev_rejected > 0 {
            eprintln!(
                "miss-report: {} câu dev không tái lập được bằng Telex — sửa corpus/dev/",
                report.dev_rejected
            );
            return ExitCode::FAILURE;
        }
        print!("{}", report.to_markdown());
        if let Some(out) = args
            .iter()
            .position(|a| a == "--json")
            .and_then(|i| args.get(i + 1))
        {
            if let Err(e) = std::fs::write(out, format!("{}\n", report.to_json())) {
                eprintln!("miss-report: không ghi được `{out}`: {e}");
                return ExitCode::FAILURE;
            }
            eprintln!("miss-report: đã ghi {out}");
        }
        return ExitCode::SUCCESS;
    }

    if cmd == "dream-rsi" {
        // Standalone: in số Dream RSI KSR-oracle (G19c, RSI-1) không cần đo timing.
        let dream = dream_rsi_oracle_run(false);
        println!("{}", dream.to_json());
        print!("{}", dream_rsi_report(&dream));
        return ExitCode::SUCCESS;
    }

    if cmd == "document-check" {
        // SEL-1 (P0-9 §4): 10 000 ký tự thực tế ≤ 50 ms trên release.
        let sample = concat!(
            "Hôm nay trời đẹp lắm, tôi tôi đi học ở trường Đại học Bách Khoa.\n",
            "Báo cáo xem tại https://example.com/a.b và kiểm tra kỹ trước khi gửi .\n",
            "Chúng tôi cũng rất vui khi được gặp lại bạn trong buổi họp sáng nay.\n"
        );
        let mut doc = String::with_capacity(11_000);
        while doc.chars().count() < 10_000 {
            doc.push_str(sample);
        }
        let policy = textvn_session::DocumentPolicy::default();
        // Làm nóng OnceLock từ điển trước khi đo.
        let _ = textvn_session::document_check("Hôm nay trời đẹp.", &policy);
        let mut samples_ms = [0.0f64; 5];
        let mut edit_count = 0usize;
        for slot in &mut samples_ms {
            let t0 = std::time::Instant::now();
            let rpt = textvn_session::document_check(&doc, &policy);
            *slot = t0.elapsed().as_secs_f64() * 1_000.0;
            edit_count = rpt.edits.len();
        }
        samples_ms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median_ms = samples_ms[2];
        println!(
            "SEL-1 document-check ({} chars, {edit_count} edits): median={median_ms:.2} ms (budget <= 50.00 ms)",
            doc.chars().count()
        );
        if median_ms > 50.0 {
            eprintln!("SEL-1 document-check vuot ngan sach 50 ms: {median_ms:.2} ms");
            return ExitCode::FAILURE;
        }
        return ExitCode::SUCCESS;
    }

    if cmd == "abs" {
        // PERF-3: chỉ kiểm ngân sách TUYỆT ĐỐI (p99 ≤ budget từng phép đo), chạy nhanh với
        // iters nhỏ — job CHẶN riêng trên cả 3 OS trong CI (không continue-on-error).
        let iters = args
            .iter()
            .position(|a| a == "--iters")
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(2_000);
        let all = vec![
            best_of_per_quantile(|| bench_ime_key(iters)),
            best_of_per_quantile(|| bench_session_event(iters)),
            best_of(|| bench_parse_config(iters.clamp(100, 5_000))),
            best_of(|| bench_resolve(iters)),
        ];
        let mut fails = Vec::new();
        for m in &all {
            let b = m.budget_ns();
            if b > 0 && m.p99_ns > b {
                fails.push(format!(
                    "{}: p99 {} ns VƯỢT ngân sách tuyệt đối {b} ns",
                    m.name, m.p99_ns
                ));
            }
        }
        for m in &all {
            println!("{}", m.to_json());
        }
        if fails.is_empty() {
            return ExitCode::SUCCESS;
        }
        for f in &fails {
            eprintln!("{f}");
        }
        return ExitCode::FAILURE;
    }

    let measure = |cmd: &str| -> Vec<Measurement> {
        if cmd == "field-switch" {
            vec![best_of(|| bench_field_switch_resolve(iters))]
        } else {
            vec![
                // Hai số của ngân sách tương đối P0-6 §9 dùng CÙNG cách ước lượng (min từng phân
                // vị); p50 của `ime_key` không đổi so với `best_of` (đã là min).
                best_of_per_quantile(|| bench_ime_key(iters)),
                best_of_per_quantile(|| bench_session_event(iters)),
                best_of(|| bench_parse_config(iters.clamp(100, 5_000))),
                best_of(|| bench_resolve(iters)),
            ]
        }
    };
    let all = measure(cmd);
    let dream = dream_rsi_oracle_run(false);

    match cmd {
        "run" | "field-switch" => {
            let output = render(&all, true, &dream);
            if all
                .iter()
                .any(|m| m.budget_ns() > 0 && m.p99_ns > m.budget_ns())
            {
                eprintln!("field/strategy resolver vượt ngân sách p99");
                return ExitCode::FAILURE;
            }
            println!("{}", output.trim_end());
        }
        "write" => {
            let p = match path.as_deref() {
                None | Some("--auto") => {
                    // R2-176: x86_64-windows chỉ có MỘT baseline canonical là
                    // baseline-win.json (tránh 2 file trùng nội dung — G22).
                    let triple = host_target_triple();
                    if triple == "x86_64-pc-windows-msvc" {
                        "perf/baseline-win.json".to_string()
                    } else {
                        format!("perf/baseline-{triple}.json")
                    }
                }
                Some(explicit) => explicit.to_string(),
            };
            if let Some(dir) = std::path::Path::new(&p).parent() {
                if !dir.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(dir);
                }
            }
            if let Err(e) = std::fs::write(&p, render(&all, true, &dream)) {
                eprintln!("không ghi được `{p}`: {e}");
                return ExitCode::FAILURE;
            }
            println!("đã ghi baseline: {p}");
        }
        "check" => {
            let triple = host_target_triple();
            let resolved = match path.as_deref() {
                None | Some("--auto") => {
                    resolve_baseline_path(std::path::Path::new("perf"), triple)
                }
                Some(explicit) => Some(std::path::PathBuf::from(explicit)),
            };
            let Some(resolved) = resolved else {
                // R2-176: host không có baseline của arch mình → SKIP có cảnh báo, cấm
                // so chéo arch (gate vô nghĩa). CI ghi số thật bằng `write --auto` + artifact;
                // khi số thật được commit với provenance thì gate tự bật lại.
                eprintln!(
                    "SKIP perf gate: chưa có baseline re-record từ CI cho `{triple}` (R2-176) — chạy `write --auto` trên runner để ghi số thật"
                );
                return ExitCode::SUCCESS;
            };
            let p = resolved.to_string_lossy().into_owned();
            let Ok(old) = std::fs::read_to_string(&resolved) else {
                eprintln!("không đọc được baseline `{p}` — chạy `write` trước");
                return ExitCode::FAILURE;
            };
            // E164: baseline có thể là JSON nhiều dòng (`perf-baseline-sync`, sửa tay) — các bộ đọc bên dưới tìm
            // chuỗi gọn `"name":"…"` ⇒ chuẩn hoá trước, nếu không mọi phép đo thành "không có trong baseline".
            let old = compact_json(&old);
            if let Err(e) = validate_baseline(&old, triple) {
                eprintln!("baseline `{p}` từ chối: {e}");
                return ExitCode::FAILURE;
            }
            println!("baseline: {p}");
            let remeasure = |_pass: u32| {
                // Tách rời lượt trước: nhường CPU một quãng để quãng chậm của runner qua đi.
                std::thread::sleep(std::time::Duration::from_secs(2));
                measure(cmd)
            };
            match compare_confirmed(&old, all, &dream, remeasure) {
                Ok(text) => println!("{text}"),
                Err(fails) => {
                    eprintln!("REGRESSION >{REGRESSION_PCT}%:");
                    for f in &fails {
                        eprintln!("  {f}");
                    }
                    return ExitCode::FAILURE;
                }
            }
        }
        other => {
            eprintln!("lệnh lạ `{other}` — dùng: run | write [<file>|--auto] | check [<file>|--auto] | dream-rsi [--iters N]");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E164 (P/N/B): baseline nhiều dòng (định dạng của `perf-baseline-sync`) đọc như baseline một dòng; khoảng
    /// trắng trong chuỗi giữ nguyên; JSON đã gọn không đổi.
    #[test]
    fn e164_baseline_nhieu_dong_doc_duoc() {
        let pretty = "{
  \"measurements\": [
    {
      \"name\": \"ime_key\",
      \"p50_ns\": 1000
    }
  ],
  \"run\": \"a b\"
}
";
        let c = compact_json(pretty);
        assert_eq!(
            c,
            r#"{"measurements":[{"name":"ime_key","p50_ns":1000}],"run":"a b"}"#
        );
        assert_eq!(compact_json(&c), c, "biên: đã gọn thì không đổi");
        assert_eq!(compact_json(r#"{"s":"x \" y"}"#), r#"{"s":"x \" y"}"#);
    }

    /// Lượt đo KHÔNG đột biến dùng chung giữa các test (tất định — `dream_rsi_sim_deterministic`
    /// vẫn chạy một lượt mới để so); mỗi lượt gồm cả 3 lượt học RSI-3 nên đắt trong debug.
    fn base_run() -> &'static DreamRsiStat {
        static BASE: std::sync::OnceLock<DreamRsiStat> = std::sync::OnceLock::new();
        BASE.get_or_init(|| dream_rsi_oracle_run(false))
    }

    /// p99 = 2 × p50 (quan hệ đúng thực tế) — `compare` so `p50` nên truyền p50.
    fn m(name: &'static str, p50: u128) -> Measurement {
        Measurement {
            name,
            samples: 10,
            p50_ns: p50,
            p99_ns: p50 * 2,
            mean_ns: p50,
        }
    }

    /// R2-176: baseline không provenance hoặc sai arch phải bị từ chối khi check —
    /// số liệu giả/khác arch không được qua gate hiệu năng.
    #[test]
    fn r2_176_baseline_khong_provenance_hoac_sai_arch_bi_tu_choi() {
        // Đủ provenance, khớp arch → nhận.
        let ok = r#"{"triple":"aarch64-unknown-linux-gnu","run":"46106174366","measurements":[]}"#;
        assert!(validate_baseline(ok, "aarch64-unknown-linux-gnu").is_ok());
        // Thiếu `run` (số liệu giả kiểu PERF-1) → từ chối.
        let no_run = r#"{"triple":"aarch64-unknown-linux-gnu","measurements":[]}"#;
        assert!(validate_baseline(no_run, "aarch64-unknown-linux-gnu")
            .err()
            .unwrap()
            .contains("provenance"));
        // `triple` khác host (so chéo arch) → từ chối.
        let wrong_arch = r#"{"triple":"x86_64-pc-windows-msvc","run":"42","measurements":[]}"#;
        assert!(validate_baseline(wrong_arch, "aarch64-unknown-linux-gnu")
            .err()
            .unwrap()
            .contains("không so chéo"));
        // Baseline kỷ nguyên cũ không ghi `triple`: chỉ hợp lệ trên x86_64-windows.
        let legacy = r#"{"platform":"win","run":"42","measurements":[]}"#;
        assert!(validate_baseline(legacy, "x86_64-pc-windows-msvc").is_ok());
        assert!(validate_baseline(legacy, "aarch64-pc-windows-msvc")
            .err()
            .unwrap()
            .contains("không ghi"));
    }

    /// E97 (CI 2026-11-29): hồi quy chỉ ở lượt đầu (runner chậm một quãng) ⇒ lượt xác nhận gộp min
    /// ⇒ xanh; hồi quy thật (mọi lượt đều chậm) ⇒ vẫn đỏ sau đúng `CONFIRM_PASSES` lượt đo lại.
    #[test]
    fn e97_compare_confirmed_retries_noise_but_keeps_real_regression() {
        let dream = &dream(21, 33);
        let baseline = r#"{"name":"parse_config","p50_ns":1695,"p99_ns":1866,"mean_ns":1702}"#;
        let fresh = |p50| vec![m("parse_config", p50)];
        // Nhiễu: lượt đầu +11,7%, lượt xác nhận bình thường.
        let mut calls = 0;
        let r = compare_confirmed(baseline, fresh(1893), dream, |_| {
            calls += 1;
            fresh(1700)
        });
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(calls, 1, "xanh ngay sau lượt xác nhận đầu");
        // Hồi quy thật: mọi lượt đều chậm.
        let mut calls = 0;
        let r = compare_confirmed(baseline, fresh(1893), dream, |_| {
            calls += 1;
            fresh(1900)
        });
        assert!(r.is_err());
        assert_eq!(calls, CONFIRM_PASSES);
        // Không hồi quy ⇒ không đo lại.
        let r = compare_confirmed(baseline, fresh(1690), dream, |_| unreachable!());
        assert!(r.is_ok());
    }

    #[test]
    fn compare_bat_hoi_quy_qua_nguong() {
        let base = r#"{"name":"ime_key","p50_ns":1000,"p99_ns":2000,"mean_ns":1100}"#;
        // +5% → pass
        assert!(compare(base, &[m("ime_key", 1050)], &dream(21, 33)).is_ok());
        // +30% → fail
        let err = compare(base, &[m("ime_key", 1300)], &dream(21, 33)).unwrap_err();
        assert!(err.iter().any(|e| e.contains("1300")), "{err:?}");
        // nhanh hơn 30% → vẫn pass (hồi quy là một chiều)
        assert!(compare(base, &[m("ime_key", 700)], &dream(21, 33)).is_ok());
    }

    #[test]
    fn compare_bat_vuot_ngan_sach() {
        // baseline rất nhanh (không lệch %) nhưng p99 vẫn vượt ngân sách 0.5 ms
        let base = r#"{"name":"ime_key","p50_ns":10,"p99_ns":12,"mean_ns":11}"#;
        let err = compare(base, &[m("ime_key", 600_000)], &dream(21, 33)).unwrap_err();
        assert!(err.iter().any(|e| e.contains("VƯỢT ngân sách")), "{err:?}");
    }

    #[test]
    fn best_of_per_quantile_lay_min_tung_phan_vi() {
        let rounds = [(900u128, 3_000u128), (500, 9_000), (700, 2_000)];
        let mut i = 0;
        let m = best_of_per_quantile(|| {
            let (p50, p99) = rounds[i % rounds.len()];
            i += 1;
            Measurement {
                name: "x",
                samples: 1,
                p50_ns: p50,
                p99_ns: p99,
                mean_ns: p50,
            }
        });
        assert_eq!(
            (m.p50_ns, m.p99_ns),
            (500, 2_000),
            "min p50 và min p99 từ hai vòng khác nhau"
        );
    }

    #[test]
    fn session_event_ngan_sach_tuong_doi_p0_6_s9() {
        let m = |name: &'static str, p99: u128| Measurement {
            name,
            samples: 1,
            p50_ns: p99,
            p99_ns: p99,
            mean_ns: p99,
        };
        let mut lines = Vec::new();
        let mut fails = Vec::new();
        // Đúng mép: ime_key p99 1 000 + 10 µs = 11 000 ⇒ đạt.
        check_session_budget(
            &[m("ime_key", 1_000), m("session_event", 11_000)],
            &mut lines,
            &mut fails,
        );
        assert!(fails.is_empty(), "{fails:?}");
        // Vượt 1 ns ⇒ đỏ.
        check_session_budget(
            &[m("ime_key", 1_000), m("session_event", 11_001)],
            &mut lines,
            &mut fails,
        );
        assert_eq!(fails.len(), 1, "{fails:?}");
        assert!(fails[0].contains("P0-6 §9"));
        // Baseline chưa có `session_event` không làm compare đỏ (ngân sách tương đối thay thế).
        let baseline = r#"{"measurements":[{"name":"ime_key","p50_ns":1000}]}"#;
        let dream = dream_rsi_oracle_run(false);
        let _ = compare(
            baseline,
            &[m("ime_key", 1_000), m("session_event", 5_000)],
            &dream,
        )
        .map_err(|e| assert!(!e.iter().any(|x| x.contains("session_event")), "{e:?}"));
    }

    #[test]
    fn session_event_ngan_sach_tuyet_doi_perf3() {
        let m = |name: &'static str, p99: u128| Measurement {
            name,
            samples: 1,
            p50_ns: p99,
            p99_ns: p99,
            mean_ns: p99,
        };
        // budget tuyệt đối của session_event = 1 ms (PERF-3)
        assert_eq!(m("session_event", 0).budget_ns(), 1_000_000);
        let mut lines = Vec::new();
        let mut fails = Vec::new();
        // ime_key p99 CỐ Ý lớn (2 ms) để chỉ gate TUYỆT ĐỐI có tác dụng; session đúng mép 1_000_000 ⇒ xanh
        check_session_budget(
            &[m("ime_key", 2_000_000), m("session_event", 1_000_000)],
            &mut lines,
            &mut fails,
        );
        assert!(fails.is_empty(), "đúng mép phải xanh: {fails:?}");
        // Vượt 1 ns ⇒ đúng 1 lỗi chứa PERF-3
        check_session_budget(
            &[m("ime_key", 2_000_000), m("session_event", 1_000_001)],
            &mut lines,
            &mut fails,
        );
        assert_eq!(fails.len(), 1, "{fails:?}");
        assert!(fails[0].contains("PERF-3"), "{fails:?}");
        // Thiếu measurement session_event ⇒ không kiểm (âm, không panic)
        let mut fails2 = Vec::new();
        check_session_budget(&[m("ime_key", 1_000)], &mut Vec::new(), &mut fails2);
        assert!(fails2.is_empty());
    }

    #[test]
    fn best_of_giu_vong_nhanh_nhat() {
        let mut call = 0;
        let p50s = [900u128, 500, 700];
        let m = best_of(|| {
            let p = p50s[call % p50s.len()];
            call += 1;
            Measurement {
                name: "x",
                samples: 1,
                p50_ns: p,
                p99_ns: p,
                mean_ns: p,
            }
        });
        assert_eq!(call, 3, "phải đo đúng ROUNDS vòng");
        assert_eq!(m.p50_ns, 500, "phải giữ vòng nhanh nhất");
    }

    #[test]
    fn compare_bao_thieu_baseline() {
        let err = compare("{}", &[m("ime_key", 10)], &dream(21, 33)).unwrap_err();
        assert!(
            err.iter().any(|e| e.contains("không có trong baseline")),
            "{err:?}"
        );
    }

    fn dream(rate: u64, accepts: u64) -> DreamRsiStat {
        DreamRsiStat {
            baseline_keys: 318,
            actual_keys: 318 - rate * 318 / 100,
            saved_keys: rate * 318 / 100,
            savings_rate_pct: rate,
            bench_baseline: 100,
            bench_saved: rate,
            vi_baseline: 100,
            vi_saved: rate,
            en_baseline: 100,
            en_saved: rate,
            ghosts_shown: 100,
            ghosts_good: rate * 4,
            ghosts_judgeable: 90,
            good_midword: 2,
            vi_ghosts_shown: 40,
            vi_ghosts_good: rate * 2,
            vi_actual: 79,
            en_ghosts_shown: 60,
            en_ghosts_good: rate * 2,
            en_actual: 79,
            max_chain: 3,
            chained_accepts: 4,
            invariant_breaks: 0,
            diverged: 0,
            vi_sentences: 40,
            vi_rejected: 0,
            en_sentences: 15,
            en_rejected: 5,
            engine_accepts: accepts,
            engine_chars_saved: rate * 318 / 100,
            learn: LearnStat::default(),
        }
    }

    /// G19c (KSR-oracle, RSI-1): tiết kiệm giảm → fail; nhiễu tăng → fail;
    /// VI/EN giảm → fail; tăng/giữ nguyên → pass; baseline thiếu khối → bỏ qua.
    #[test]
    fn dream_rsi_check_hoi_quy() {
        let base = r#"{"dream_rsi":{"baseline_keys":318,"actual_keys":252,"saved_keys":66,"savings_rate_pct":21,"bench_baseline":100,"bench_saved":21,"vi_baseline":100,"vi_saved":21,"en_baseline":100,"en_saved":21,"ghosts_shown":100,"ghosts_good":84,"ghosts_judgeable":90,"good_midword":2,"max_chain":3,"chained_accepts":4,"invariant_breaks":0,"diverged":0,"accepts":33,"engine_chars_saved":57}}"#;

        // Giữ nguyên mọi chỉ số → pass.
        let mut lines = Vec::new();
        let mut fails = Vec::new();
        check_dream_rsi(base, &dream(21, 33), &mut lines, &mut fails);
        assert!(fails.is_empty(), "{fails:?}");

        // Tiết kiệm 69 → 50 phím → fail G19c (KSR-oracle giảm).
        let mut d = dream(21, 33);
        d.saved_keys = 50;
        let mut fails = Vec::new();
        check_dream_rsi(base, &d, &mut lines, &mut fails);
        assert!(
            fails
                .iter()
                .any(|f| f.contains("KSR-oracle") && f.contains("không được merge")),
            "{fails:?}"
        );

        // VI giảm 21 → 10 → fail (RSI-7).
        let mut d = dream(21, 33);
        d.vi_saved = 10;
        let mut fails = Vec::new();
        check_dream_rsi(base, &d, &mut lines, &mut fails);
        assert!(fails.iter().any(|f| f.contains("VI")), "{fails:?}");

        // EN giảm 21 → 10 → fail (RSI-7).
        let mut d = dream(21, 33);
        d.en_saved = 10;
        let mut fails = Vec::new();
        check_dream_rsi(base, &d, &mut lines, &mut fails);
        assert!(fails.iter().any(|f| f.contains("EN")), "{fails:?}");

        // Nhiễu tăng: ghosts_shown 100→120 (good giữ) → fail ("luôn hiện chữ mờ sai").
        let mut d = dream(21, 33);
        d.ghosts_shown = 120;
        let mut fails = Vec::new();
        check_dream_rsi(base, &d, &mut lines, &mut fails);
        assert!(
            fails
                .iter()
                .any(|f| f.contains("nhiễu") && f.contains("chữ mờ sai")),
            "{fails:?}"
        );

        // Accepts giảm 33 → 20 → fail.
        let mut fails = Vec::new();
        check_dream_rsi(base, &dream(21, 20), &mut lines, &mut fails);
        assert!(fails.iter().any(|f| f.contains("accepts")), "{fails:?}");

        // Bất biến chữ mờ≠Tab vi phạm → fail (R2-173).
        let mut d = dream(21, 33);
        d.invariant_breaks = 2;
        let mut fails = Vec::new();
        check_dream_rsi(base, &d, &mut lines, &mut fails);
        assert!(fails.iter().any(|f| f.contains("R2-173")), "{fails:?}");

        // Lệch đích → fail.
        let mut d = dream(21, 33);
        d.diverged = 1;
        let mut fails = Vec::new();
        check_dream_rsi(base, &d, &mut lines, &mut fails);
        assert!(fails.iter().any(|f| f.contains("lệch đích")), "{fails:?}");

        // Tiến hóa: tiết kiệm tăng + nhiễu giảm → pass.
        let mut d = dream(25, 40);
        d.ghosts_shown = 90;
        let mut fails = Vec::new();
        check_dream_rsi(base, &d, &mut lines, &mut fails);
        assert!(fails.is_empty(), "{fails:?}");

        // Baseline cũ không có khối dream_rsi → bỏ qua, không fail.
        let mut fails = Vec::new();
        let mut lines2 = Vec::new();
        check_dream_rsi("{}", &dream(1, 1), &mut lines2, &mut fails);
        assert!(fails.is_empty());
        assert!(lines2.iter().any(|l| l.contains("re-record")));
    }

    /// ĐỘT BIẾN RSI-1: "luôn hiện chữ mờ sai" — KSR không tăng (rơi ~0) và noise
    /// tăng vọt ⇒ gate G19c PHẢI ĐỎ ở cả 2 tiêu chí. Chạy mô phỏng thật trên
    /// corpus thật (không fake số) — harness phải bắt được đột biến này.
    /// RSI-3: KPI học cá nhân đi đúng đường lưu thật (drain → `merge_deltas` → config →
    /// `options_from_config`) và gate bắt tụt. Đột biến (D3): bỏ bước gộp hồ sơ ⇒ hồ sơ rỗng và EN
    /// sau khởi động lại không hơn lượt 1 ⇒ test đỏ.
    #[test]
    fn rsi3_hoc_ca_nhan_qua_duong_luu_that_va_gate_bat_tut() {
        let base = base_run();
        let l = base.learn;
        assert!(
            l.vi_profile_words > 0 && l.en_profile_words > 0,
            "hồ sơ sau lượt 1 phải có mục: VI {} EN {}",
            l.vi_profile_words,
            l.en_profile_words
        );
        assert!(
            l.en_restart > l.en_first,
            "EN đã học + khởi động lại phải tiết kiệm hơn lượt 1 ({} > {})",
            l.en_restart,
            l.en_first
        );
        assert!(
            l.vi_first <= base.vi_baseline && l.en_first <= base.en_baseline,
            "tiết kiệm không vượt số phím gốc"
        );
        // Gate: baseline tự so với chính nó pass; baseline có số học CAO hơn ⇒ đỏ đúng mục.
        let block = format!("{{\"dream_rsi\":{}}}", base.to_json());
        let (mut lines, mut fails) = (Vec::new(), Vec::new());
        check_dream_rsi(&block, base, &mut lines, &mut fails);
        assert!(fails.is_empty(), "tự so phải pass: {fails:?}");
        let higher = block.replace(
            &format!("\"learn_vi_restart\":{}", l.vi_restart),
            &format!("\"learn_vi_restart\":{}", l.vi_restart + 1),
        );
        assert_ne!(higher, block, "khoá learn_vi_restart phải có trong JSON");
        let (mut lines, mut fails) = (Vec::new(), Vec::new());
        check_dream_rsi(&higher, base, &mut lines, &mut fails);
        assert!(
            fails.iter().any(|f| f.contains("VI sau khởi động lại")),
            "học cá nhân tụt phải đỏ: {fails:?}"
        );
        // Baseline CŨ (chưa có khối learn) ⇒ không đỏ giả.
        let old = block
            .split(",\"learn_vi_first\"")
            .next()
            .unwrap()
            .to_string()
            + "}}";
        let (mut lines, mut fails) = (Vec::new(), Vec::new());
        check_dream_rsi(&old, base, &mut lines, &mut fails);
        assert!(fails.is_empty(), "baseline cũ không được đỏ giả: {fails:?}");
    }

    /// E107: lượt học cá nhân từng bỏ qua `invariant_breaks` (RSI-4 bản nháp: Tab ≠ chữ mờ cá nhân mà
    /// gate vẫn xanh). Gate giờ đỏ tuyệt đối khi lượt học có vi phạm; số đo thật phải = 0.
    #[test]
    fn e107_luot_hoc_vi_pham_bat_bien_lam_gate_do() {
        let base = base_run();
        assert_eq!(
            base.learn.invariant_breaks, 0,
            "lượt học thật không được vi phạm"
        );
        let block = format!("{{\"dream_rsi\":{}}}", base.to_json());
        let mut broken = base.clone();
        broken.learn.invariant_breaks = 2;
        let (mut lines, mut fails) = (Vec::new(), Vec::new());
        check_dream_rsi(&block, &broken, &mut lines, &mut fails);
        assert!(
            fails.iter().any(|f| f.contains("E107")),
            "vi phạm ở lượt học phải đỏ: {fails:?}"
        );
    }

    #[test]
    fn dream_rsi_gate_duot_bien_ghost_sai() {
        // to_json() chỉ là KHỐI trong — bọc `"dream_rsi"` như khối baseline thật.
        let base_block = format!("{{\"dream_rsi\":{}}}", base_run().to_json());
        let base = base_run();
        let mut lines = Vec::new();
        let mut fails = Vec::new();
        check_dream_rsi(&base_block, base, &mut lines, &mut fails);
        assert!(
            fails.is_empty(),
            "baseline tự so với chính nó phải pass: {fails:?}"
        );

        let mutd = dream_rsi_oracle_run(true);
        assert!(
            mutd.saved_keys < base.saved_keys,
            "đột biến ghost sai phải làm tiết kiệm giảm ({} < {})",
            mutd.saved_keys,
            base.saved_keys
        );
        assert!(
            mutd.noise_stat() > base.noise_stat(),
            "đột biến ghost sai phải làm nhiễu tăng ({} > {})",
            mutd.noise_stat(),
            base.noise_stat()
        );
        let mut fails = Vec::new();
        check_dream_rsi(&base_block, &mutd, &mut lines, &mut fails);
        assert!(
            fails
                .iter()
                .any(|f| f.contains("KSR-oracle") && f.contains("không được merge")),
            "gate phải bắt KSR giảm: {fails:?}"
        );
        assert!(
            fails
                .iter()
                .any(|f| f.contains("nhiễu") && f.contains("chữ mờ sai")),
            "gate phải bắt noise tăng: {fails:?}"
        );
    }

    /// Người dùng oracle chỉ nhận chữ mờ đúng ⇒ mô phỏng không được lệch đích và
    /// không được vi phạm bất biến "chữ mờ == Tab chèn" (R2-173) trên corpus thật.
    #[test]
    fn dream_rsi_sim_khong_lech_dich_va_giu_bat_bien() {
        let a = base_run();
        assert_eq!(
            a.diverged, 0,
            "oracle chỉ nhận chữ đúng — không được lệch đích"
        );
        assert_eq!(
            a.invariant_breaks, 0,
            "Tab phải chèn đúng văn bản chữ mờ đang hiển thị (R2-173)"
        );
        assert!(a.engine_accepts > 0, "corpus phải sinh được accepts");
        assert!(a.saved_keys > 0, "corpus phải tiết kiệm được phím");
        assert!(
            a.ghosts_shown > 0,
            "corpus phải có chữ mờ hiện ra để đo precision"
        );
        assert!(
            a.ghosts_good > 0,
            "phải có chữ mờ đúng trên corpus văn phòng"
        );
        assert!(
            a.vi_baseline > 0 && a.en_baseline > 0,
            "cả VI lẫn EN phải được đo"
        );
    }

    /// Corpus bench_dream_rsi phải DETERMINISTIC (không timing): 2 lần chạy
    /// liên tiếp ra cùng số — điều kiện để gate G19c so tuyệt đối.
    #[test]
    fn dream_rsi_sim_deterministic() {
        let a = base_run();
        let b = dream_rsi_oracle_run(false);
        assert_eq!(a.baseline_keys, b.baseline_keys);
        assert_eq!(a.actual_keys, b.actual_keys);
        assert_eq!(a.saved_keys, b.saved_keys);
        assert_eq!(a.vi_saved, b.vi_saved);
        assert_eq!(a.en_saved, b.en_saved);
        assert_eq!(a.ghosts_shown, b.ghosts_shown);
        assert_eq!(a.engine_accepts, b.engine_accepts);
        assert_eq!(a.max_chain, b.max_chain);
        assert_eq!(a.savings_rate_pct, b.savings_rate_pct);
        assert_eq!(
            (
                a.learn.vi_session,
                a.learn.vi_restart,
                a.learn.en_session,
                a.learn.en_restart
            ),
            (
                b.learn.vi_session,
                b.learn.vi_restart,
                b.learn.en_session,
                b.learn.en_restart
            )
        );
    }

    /// JSON của dream_rsi parse được như khối baseline thật (bench string-find):
    /// mọi key gate tra cứu phải xuất hiện đúng dạng `"key":`.
    #[test]
    fn dream_rsi_json_co_dinh_dang() {
        let s = dream(21, 33).to_json();
        assert!(s.starts_with("{\"baseline_keys\":"));
        assert!(s.contains("\"savings_rate_pct\":21"));
        assert!(s.contains("\"accepts\":33"));
        assert!(s.contains("\"vi_saved\":"));
        assert!(s.contains("\"en_saved\":"));
        assert!(s.contains("\"ghosts_shown\":100"));
        assert!(s.contains("\"invariant_breaks\":0"));
        assert!(s.ends_with('}'));
    }

    #[test]
    fn perf1_target_triple_map_du_6_target_va_chon_baseline() {
        assert_eq!(
            target_triple_for("x86_64", "windows"),
            "x86_64-pc-windows-msvc"
        );
        assert_eq!(
            target_triple_for("aarch64", "windows"),
            "aarch64-pc-windows-msvc"
        );
        assert_eq!(
            target_triple_for("x86_64", "linux"),
            "x86_64-unknown-linux-gnu"
        );
        assert_eq!(
            target_triple_for("aarch64", "linux"),
            "aarch64-unknown-linux-gnu"
        );
        assert_eq!(
            target_triple_for("aarch64", "macos"),
            "aarch64-apple-darwin"
        );
        assert_eq!(target_triple_for("x86_64", "macos"), "x86_64-apple-darwin");

        let dir = std::env::temp_dir().join(format!("textvn-perf1-bench-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let arm_file = dir.join("baseline-aarch64-unknown-linux-gnu.json");
        std::fs::write(&arm_file, "{}").unwrap();
        assert_eq!(
            resolve_baseline_path(&dir, "aarch64-unknown-linux-gnu"),
            Some(arm_file)
        );
        // R2-176: fallback baseline-win CHỈ cho x86_64-windows; arch lạ ⇒ None (skip).
        assert_eq!(
            resolve_baseline_path(&dir, "x86_64-pc-windows-msvc"),
            Some(dir.join("baseline-win.json"))
        );
        assert_eq!(
            resolve_baseline_path(&dir, "riscv64gc-unknown-linux-gnu"),
            None
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// BIZ-2: mọi câu dev phải tái lập được bằng Telex (không câu nào bị bỏ). Luật "dev không
    /// chung ≥ LEAK_N token với eval" có MỘT nguồn là gate `cargo xtask eval-leak`
    /// (`leak_sources` quét cả `corpus/dev/`, test `biz2_eval_leak_quet_ca_corpus_dev`) — G22.
    #[test]
    fn biz2_tap_dev_tai_lap_duoc() {
        let (vi, _, rej_vi) = build_heldout(DEV_VI, true);
        let (en, _, rej_en) = build_heldout(DEV_EN, false);
        assert_eq!(
            (rej_vi, rej_en),
            (0, 0),
            "câu dev không tái lập được bằng Telex"
        );
        assert!(vi.len() >= 25 && en.len() >= 15, "tập dev quá nhỏ");
    }

    /// BIZ-2: miss report tất định; khối `heldout` chỉ có SỐ — không một từ nào của
    /// `corpus/eval/` (tách tập RSI-2); số từ khớp đúng corpus và `covered + missed = words`.
    #[test]
    fn biz2_miss_report_tat_dinh_va_heldout_chi_co_so() {
        let a = miss_report_run(false);
        let b = miss_report_run(false);
        let json = a.to_json();
        assert_eq!(json, b.to_json(), "miss report không tất định");

        let start = json.find("\"heldout\"").expect("khối heldout");
        let end = json.find("\"dev\"").expect("khối dev");
        let heldout = &json[start..end];
        assert!(
            heldout
                .chars()
                .all(|c| c.is_ascii_digit() || "{}\":,_-+".contains(c) || c.is_ascii_lowercase()),
            "khối heldout chỉ được có khoá + số: {heldout}"
        );
        for word in HELDOUT_VI
            .lines()
            .chain(HELDOUT_EN.lines())
            .filter(|l| !l.trim_start().starts_with('#'))
            .flat_map(str::split_whitespace)
            .filter(|w| w.chars().count() >= 5)
        {
            assert!(
                !heldout.contains(word),
                "khối heldout lộ từ của corpus/eval: {word}"
            );
        }

        let (vi, _, _) = build_heldout(HELDOUT_VI, true);
        let words_vi: u64 = vi.iter().map(|s| s.words.len() as u64).sum();
        assert_eq!(a.eval_vi.words, words_vi);
        for agg in [&a.eval_vi, &a.eval_en, &a.bench, &a.dev_vi, &a.dev_en] {
            assert_eq!(agg.covered + agg.missed, agg.words);
            assert_eq!(agg.no_ghost + agg.wrong_ghost + agg.midword, agg.missed);
            assert_eq!(agg.len_words.iter().sum::<u64>(), agg.words);
            assert_eq!(agg.len_missed.iter().sum::<u64>(), agg.missed);
        }
        assert!(
            a.eval_vi.covered > 0 && a.eval_en.covered > 0,
            "oracle phải nhận được gợi ý"
        );
        assert!(a.detail.top_missed().len() <= MISS_TOP_N);

        // Bảng chi tiết CHỈ được nuôi từ bench + dev: mọi từ bỏ lỡ phải là từ của tập dev/bench,
        // mọi tiền tố "đã gõ" phải là tiền tố một từ dev/bench (chặn câu held-out lọt vào chi tiết).
        let mut dev_words: std::collections::HashSet<String> = std::collections::HashSet::new();
        let (dvi, _, _) = build_heldout(DEV_VI, true);
        let (den, _, _) = build_heldout(DEV_EN, false);
        for s in build_bench_corpus().iter().chain(&dvi).chain(&den) {
            for i in 0..s.words.len() {
                dev_words.insert(word_text(s, i));
            }
        }
        for (w, _, _) in a.detail.top_missed() {
            assert!(dev_words.contains(&w), "từ bỏ lỡ ngoài tập dev: {w}");
        }
        for (typed, _, _) in a.detail.top_wrong() {
            assert!(
                dev_words.iter().any(|w| w.starts_with(&typed)),
                "tiền tố chữ mờ sai ngoài tập dev: {typed}"
            );
        }
    }

    /// BIZ-2 đột biến: engine "luôn hiện chữ mờ sai" ⇒ không từ nào được gợi ý, mọi từ bỏ lỡ
    /// thuộc lý do chữ mờ sai/không chữ mờ — miss report phải phản ánh đúng, không giấu.
    #[test]
    fn biz2_dot_bien_ghost_sai_moi_tu_bo_lo() {
        let r = miss_report_run(true);
        for agg in [&r.eval_vi, &r.eval_en, &r.bench, &r.dev_vi, &r.dev_en] {
            assert_eq!(agg.covered, 0);
            assert_eq!(agg.missed, agg.words);
            assert_eq!(agg.midword, 0);
        }
        assert!(r.eval_vi.wrong_ghost > 0);
    }
}
