// SPDX-License-Identifier: GPL-3.0-or-later
//! `cargo xtask` — công cụ build **duy nhất** được sinh code (P0-1 §3).
//!
//! Lệnh:
//! - `gen-tables`   — đọc `data/tables/*.toml` → sinh `core/src/transform/vowel_table_generated.rs`
//!   và `core/src/method/keys_generated.rs`.
//! - `check-tables` — như trên nhưng **không ghi file**: lệch thì exit 1 (gate CI).
//! - `help`         — in usage.
//!
//! Quy tắc bất di bất dịc: **không sửa tay** file có header `GENERATED`.
//! Đổi bảng → sửa `data/tables/*.toml` rồi chạy `gen-tables`.
//!
//! `cbindgen` (sinh lại `ffi/include/textvn_ffi.h`) **chưa có** trong xtask: cần
//! crate `cbindgen` + nightly. Header hiện do người viết giữ tay và CI kiểm bằng
//! `textvn sizes` + `ffi/tests/abi_invariants.rs` (ghi rõ ở `docs/00-INDEX §5`).

mod art_icons;
mod assist_tools;
mod check_ci_paths;
mod check_mac_targets;
mod check_version_sync;
mod en_office;
mod eval_leak;
mod gen_en_office_data;
mod gen_en_phrases;
mod gen_mac_corpus;
mod gen_predict_confidence;
mod gen_ui;
mod gen_vn_phrases;
mod gen_vocab;
mod gen_win_corpus;
mod hygiene;
mod hygiene_session;
mod linux_tools;
mod mac_corpus_cases;
mod png;
mod preflight;
mod quality_score;
mod quality_trend;
mod regression_index;
mod store_notes;
mod toml;
mod trace_diff;
mod ui_literals;
mod win_corpus_cases;
mod win_tools;

use std::fs;
use std::path::Path;
use std::process::ExitCode;

/// Nguồn: bảng âm Việt (12 âm × 6 dạng).
const VOWELS_TOML: &str = "data/tables/vowels.toml";
/// Nguồn: bảng phím của 4 kiểu gõ.
const METHODS_TOML: [&str; 4] = [
    "data/tables/telex.toml",
    "data/tables/simple_telex.toml",
    "data/tables/vni.toml",
    "data/tables/viqr.toml",
];

const VOWELS_OUT: &str = "core/src/transform/vowel_table_generated.rs";
const KEYS_OUT: &str = "core/src/method/keys_generated.rs";
/// Nguồn: keycode macOS → VK canonical — bảng duy nhất `data/tables/keymap_mac.toml`
/// (P0-2 §1: Win VK là canonical; KeyTranslator Swift đọc bản sinh song song).
const KEYMAP_MAC_TOML: &str = "data/tables/keymap_mac.toml";
const KEYMAP_MAC_OUT_RUST: &str = "core/src/keymap_mac_generated.rs";
const KEYMAP_MAC_OUT_SWIFT: &str = "adapters/macos-imk/Sources/CoreBridge/KeyMapMacGenerated.swift";

/// License đóng dấu vào header file sinh ra. Khoá định danh được tạo động vì scanner
/// của REUSE quét chuỗi định danh nằm trong chú thích thành header bản quyền thật
/// (xem `docs/01-AGENT-HANDBOOK.md` S6).
const SPDX_KEY: &str = "SPDX-License-Identifier";
const LICENSE: &str = "GPL-3.0-or-later";

fn banner() -> String {
    format!(
        "// {SPDX_KEY}: {LICENSE}\n{}",
        concat!(
            "// == GENERATED FILE — KHÔNG SỬA TAY ==\n",
            "// Nguồn: data/tables/*.toml · sinh bằng `cargo xtask gen-tables` (P0-1 §3).\n",
            "// Đổi bảng: sửa file `.toml` rồi chạy lại `cargo xtask gen-tables`.\n",
            "// `cargo xtask check-tables` (CI) sẽ fail nếu file này lệch với nguồn.\n",
        )
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let result = match cmd {
        "gen-tables" => gen_tables(true),
        "check-tables" => gen_tables(false),
        // SF-9 (P0-6 §5b, G22): data/ui/strings.toml -> 3 OS (Rust/C/Swift).
        "gen-ui" => gen_ui::run(true),
        "check-ui" => gen_ui::run(false),
        // E59: gen en_office_phrases.tsv thay scripts/gen_en_office_phrases.py.
        "gen-en-office" => en_office::run(true),
        "check-en-office" => en_office::run(false),
        // E59: port 3 script sinh icon/art (Pillow -> PNG thuần std).
        "gen-app-icons" => art_icons::gen_app_icons_cli(&args[1..]),
        "gen-store-art" => art_icons::gen_store_art_cli(&args[1..]),
        "gen-tray-icons" => art_icons::gen_tray_icons_cli(&args[1..]),
        "gen-en-phrases" => gen_en_phrases::run(),
        "gen-vn-phrases" => gen_vn_phrases::run(),
        "gen-vocab" => gen_vocab::run(),
        "gen-win-corpus" => gen_win_corpus::run(true),
        "check-win-corpus" => gen_win_corpus::run(false),
        "gen-mac-corpus" => gen_mac_corpus::run(true),
        "check-mac-corpus" => gen_mac_corpus::run(false),
        "gen-predict-confidence" => {
            gen_predict_confidence::run(true, args.iter().any(|a| a == "--report"))
        }
        "check-predict-confidence" => gen_predict_confidence::run(false, false),
        "check-mac-targets" => check_mac_targets::run(),
        "check-version-sync" => check_version_sync::run(),
        // Gate hygiene — bản Rust thay .github/scripts/*.py (E59).
        "hygiene-docs" => hygiene::docs_links(),
        "hygiene-secrets" => hygiene::no_secrets(),
        "hygiene-apis" => hygiene::no_injection_apis(),
        "iss-tabs" => hygiene::iss_tabs(),
        "ascii-ps1" => hygiene::ascii_ps1(),
        "c-literals" => hygiene::c_literals(),
        "mojibake" => hygiene::mojibake(),
        "hygiene-session" => hygiene_session::run(args.iter().any(|a| a == "--write-baseline")),
        "ui-literals" => ui_literals::run(args.iter().any(|a| a == "--write-baseline")),
        "no-python" => hygiene::no_python(),
        "apt-retry" => hygiene::apt_retry(),
        "bot-branches" => hygiene::bot_branches(),
        "check-ci-paths" => check_ci_paths::run(),
        // Công cụ kiểm Windows release — thay tools/win/*.py (E59).
        "check-pe-imports" => win_tools::check_pe_imports_cli(&args[1..]),
        "pe-imports-dev" => win_tools::pe_imports_dev(),
        "build-arm64x" => win_tools::build_arm64x_cli(&args[1..]),
        "verify-msix" => win_tools::verify_msix_cli(&args[1..]),
        "store-notes" => store_notes::run(&args[1..]),
        "check-ibus-component" => linux_tools::check_ibus_component(&args[1..]),
        "check-elf-abi" => linux_tools::check_elf_abi(&args[1..]),
        // Port tools/assist/*.py (E59) — đo recall/FPR + sinh corpus assist.
        "assist-kappa"
        | "assist-score"
        | "assist-tone-inject"
        | "assist-build-candidates"
        | "assist-gen-vi-tatoeba"
        | "assist-gen-en-tatoeba" => assist_tools::cli(&args),
        "preflight" => preflight::run(),
        // G21: bảng điều phối nhiều agent (coordination/board.jsonl) — BOARD-1/E83: logic
        // nằm ở crate `textvn-board` độc lập với build sản phẩm, `cargo xtask board` chỉ mượn lib.
        "board" => textvn_board::cli(&args[1..]),
        "regression-index" => regression_index::cli(&args[1..]),
        "quality-score" => quality_score::cli(&args[1..]),
        // BIZ-3: bảng xu hướng KPI theo bản (VI+EN 1:1) — chỉ đọc perf/quality, in stdout.
        "quality-trend" => quality_trend::cli(&args[1..]),
        // SF-1f: đối chiếu vết 3 adapter (tsf/linux/mac) theo ALLOWED_DIFF.md + gate drift TSF.
        "trace-diff" => trace_diff::run(&args[1..]),
        "eval-leak" => eval_leak::cli(),
        "help" | "--help" | "-h" => {
            print!("{}", usage());
            Ok(())
        }
        other => Err(format!("lệnh lạ `{other}`\n\n{}", usage())),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> &'static str {
    "xtask — công cụ build của TextVN (P0-1 §3)\n\n\
     Usage:\n  \
     cargo xtask gen-tables         # data/tables/*.toml → core (ghi file)\n  \
     cargo xtask check-tables       # kiểm tra file đã sinh có khớp nguồn (exit 1 nếu lệch)\n  \
     cargo xtask gen-ui             # SF-9: data/ui/strings.toml → 3 OS (Rust/C/Swift)\n  \
     cargo xtask check-ui           # SF-9: kiểm bản sinh UI khớp nguồn + 0 chép tay\n  \
     cargo xtask gen-en-office      # sinh data/en_office_phrases.tsv (E59)\n  \
     cargo xtask check-en-office    # kiểm tra data/en_office_phrases.tsv khớp nguồn (E59)\n  \
     cargo xtask gen-app-icons      # sinh PNG icon ứng dụng & macOS (E59)\n  \
     cargo xtask gen-store-art      # sinh PNG box/poster Microsoft Store (E59)\n  \
     cargo xtask gen-tray-icons     # sinh ICO khay hệ thống & installer Windows (E59)\n  \
     cargo xtask gen-win-corpus     # sinh corpus/win/*.keys (WIN-006)\n  \
     cargo xtask check-win-corpus   # kiểm tra corpus/win/*.keys có khớp chuẩn\n  \
     cargo xtask gen-mac-corpus     # sinh corpus/mac/*.keys (MAC-006)\n  \
     cargo xtask check-mac-corpus   # kiểm tra corpus/mac/*.keys có khớp chuẩn\n  \
     cargo xtask gen-predict-confidence [--report] # PRED-1: tối ưu ngưỡng chữ mờ trên corpus/dev\n  \
     cargo xtask check-predict-confidence # PRED-1: kiểm tra bản sinh ngưỡng chữ mờ khớp nguồn\n  \
     cargo xtask check-mac-targets  # kiểm tra tools/mac/targets/*.json (MAC-061)\n  \
     cargo xtask trace-diff         # SF-1f: so 3 vết (tsf/linux/mac) + gate drift TSF\n  \
     cargo xtask check-version-sync # mọi chỗ ghi version tay khớp Cargo.toml\n  \
     cargo xtask board <lệnh>       # G21: nhận/giao task, giữ chỗ tệp, thông báo (board help)\n  \
     cargo xtask regression-index   # REG-1: mã lỗi đã sửa ↔ test/gate (--bootstrap [--merge])\n  \
     cargo xtask eval-leak          # RSI-2: corpus/eval không trùng ≥6 token với data/*phrases*\n  \
     cargo xtask check-ibus-component <xml> <base> # kiểm tra component IBus (E59)\n  \
     cargo xtask hygiene-docs       # link markdown nội bộ không hỏng\n  \
     cargo xtask hygiene-secrets    # secret/token/private key không được commit\n  \
     cargo xtask hygiene-apis       # API inject/giống malware bị cấm (Farch-3)\n  \
     cargo xtask iss-tabs           # .iss không chứa TAB (B12/B13)\n  \
     cargo xtask ascii-ps1          # .ps1 ASCII-only (G7/A5)\n  \
     cargo xtask c-literals         # C/C++ khong co literal cat dong / NUL (E33)\n  \
     cargo xtask hygiene-session [--write-baseline] # SF-8: nghiep vu moi chi trong session\n  \
     cargo xtask no-python          # E59: không được thêm file Python vào repo\n  \
     cargo xtask apt-retry          # E137: apt-get update/install trong CI phải có Acquire::Retries\n  \
     cargo xtask bot-branches       # E139: workflow/script không tạo nhánh, mở PR, đẩy ngoài main/approved/tag\n  \
     cargo xtask check-ci-paths     # E121/R2-163: paths: của workflow có lọc phủ mọi crate nó build\n  \
     cargo xtask check-pe-imports [--machine x64|x86|arm64|arm64x] <file...> # PE không phụ thuộc VC++ runtime (R2-18)\n  \
     cargo xtask build-arm64x [--out <dll>] [--def-dir <dir>] # ARM-W2: build ARM64X pure forwarder\n  \
     cargo xtask verify-msix <file.msix> [flags] # luật Partner Center + payload (R2-09)\n  \
     cargo xtask store-notes <A.B.C> <dir> # chữ What's new/mô tả cho trang Store\n  \
     cargo xtask assist-kappa <a.tsv> <b.tsv>     # Cohen's kappa 2 người gán nhãn (E59)\n  \
     cargo xtask assist-score [--verify] [--json] # recall/FPR corpus assist (E59)\n  \
     cargo xtask quality-score [--write]        # BIZ-1: bảng KPI chung, so bản trước gate G19/G23\n  \
     cargo xtask quality-trend                  # BIZ-3: bảng xu hướng KPI theo bản (VI+EN) — chỉ đọc\n  \
     cargo xtask assist-tone-inject               # lỗi tổng hợp đo luật dấu thanh (E59)\n  \
     cargo xtask assist-build-candidates          # sinh ứng viên corpus assist (E59)\n  \
     cargo xtask assist-gen-vi-tatoeba            # sinh corpus VI từ Tatoeba (E59)\n  \
     cargo xtask assist-gen-en-tatoeba            # sinh corpus EN từ Tatoeba (E59)\n  \
     cargo xtask preflight          # chạy đủ gate CI cục bộ — bắt buộc xanh trước commit/tag\n  \
     cargo xtask help\n"
}

fn read(rel: &str) -> Result<String, String> {
    // chuẩn hoá line ending TRƯỚC khi parse/digest (FNV-1a trên bytes thô):
    // local Windows hay checkout CRLF, CI Linux LF — digest/embedded hash phải giống nhau.
    fs::read_to_string(rel)
        .map(|s| s.replace("\r\n", "\n"))
        .map_err(|e| format!("không đọc được `{rel}`: {e}"))
}

/// `write = true` → ghi file; `false` → so với file đang có, lệch thì `Err`.
fn emit(rel: &str, content: &str, write: bool) -> Result<(), String> {
    if write {
        if let Some(parent) = Path::new(rel).parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir `{}`: {e}", parent.display()))?;
        }
        fs::write(rel, content).map_err(|e| format!("ghi `{rel}`: {e}"))?;
        println!("  gen  {rel} ({} bytes)", content.len());
        Ok(())
    } else {
        let cur = fs::read_to_string(rel).map_err(|e| {
            format!("không đọc được `{rel}` để so sánh: {e} (chạy `cargo xtask gen-tables`)")
        })?;
        if normalize(&cur) == normalize(content) {
            println!("  ok   {rel}");
            Ok(())
        } else {
            Err(format!(
                "`{rel}` LỆCH với data/tables — chạy `cargo xtask gen-tables`"
            ))
        }
    }
}

/// So sánh bỏ khác biệt `\r\n` vs `\n` (Windows checkout) — không báo lệch giả.
fn normalize(s: &str) -> String {
    s.replace("\r\n", "\n")
}

/// Đưa code sinh ra qua `rustfmt` để `cargo fmt --check` (gate CI) không đánh đỏ
/// file GENERATED. Không có `rustfmt` → **báo lỗi** (không im lặng ghi file lệch chuẩn).
fn format_rust(src: &str) -> Result<String, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new("rustfmt")
        .args(["--edition", "2021", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            format!(
                "không chạy được `rustfmt`: {e} (cài component: `rustup component add rustfmt`)"
            )
        })?;
    child
        .stdin
        .take()
        .ok_or("rustfmt: không mở được stdin")?
        .write_all(src.as_bytes())
        .map_err(|e| format!("rustfmt: ghi stdin lỗi: {e}"))?;
    let out = child
        .wait_with_output()
        .map_err(|e| format!("rustfmt: chờ kết quả lỗi: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "rustfmt thất bại: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("rustfmt trả UTF-8 lỗi: {e}"))
}

/// Sinh cả 2 file Rust từ data. `write=false` → chỉ kiểm tra (gate CI).
fn gen_tables(write: bool) -> Result<(), String> {
    println!(
        "{} `data/tables/*.toml` → `core/`",
        if write {
            "Đang sinh"
        } else {
            "Đang kiểm tra"
        }
    );
    let vowels_src = read(VOWELS_TOML)?;
    let (vowels, digest_v) = parse_vowels(&vowels_src)?;
    emit(
        VOWELS_OUT,
        &format_rust(&render_vowels(&vowels, digest_v))?,
        write,
    )?;

    let mut methods = Vec::with_capacity(METHODS_TOML.len());
    let mut methods_src = String::new();
    for rel in METHODS_TOML {
        let src = read(rel)?;
        methods_src.push_str(&src);
        methods.push(parse_method(&vowels, &src, rel)?);
    }
    let keys = render_keys(
        &vowels,
        &methods,
        digest_v,
        toml::digest(methods_src.as_bytes()),
    );
    emit(KEYS_OUT, &format_rust(&keys)?, write)?;

    let mac_src = read(KEYMAP_MAC_TOML)?;
    let (mac, digest_m) = parse_keymap_mac(&mac_src)?;
    emit(
        KEYMAP_MAC_OUT_RUST,
        &format_rust(&render_keymap_mac_rust(&mac, digest_m))?,
        write,
    )?;
    // Swift không qua rustfmt — emit trực tiếp (định dạng do generator giữ).
    emit(
        KEYMAP_MAC_OUT_SWIFT,
        &render_keymap_mac_swift(&mac, digest_m),
        write,
    )?;
    println!("  xong.");
    Ok(())
}

/// Một dòng keymap mac đã kiểm tra: (tên kVK, keycode mac, VK canonical).
pub struct MacKey {
    name: String,
    kvk: u32,
    vk: u32,
}

fn parse_keymap_mac(src: &str) -> Result<(Vec<MacKey>, u64), String> {
    let doc = toml::parse(src)?;
    let rows = doc.array("key")?;
    let mut out = Vec::with_capacity(rows.len());
    let mut seen = std::collections::HashSet::new();
    for row in rows {
        let name = row.str("name")?;
        let kvk = row.get("kvk")?;
        let vk = row.get("vk")?;
        let (toml::Value::Int(kvk), toml::Value::Int(vk)) = (kvk, vk) else {
            return Err(format!("[[key]] {name}: kvk/vk phải là số nguyên"));
        };
        if !(0..=0x7F).contains(kvk) {
            return Err(format!("[[key]] {name}: kvk={kvk:#x} ngoài 0x00..0x7F"));
        }
        if !(1..=0xFFFF).contains(vk) {
            return Err(format!("[[key]] {name}: vk={vk:#x} ngoài 0x01..0xFFFF"));
        }
        if !seen.insert(*kvk as u32) {
            return Err(format!(
                "[[key]] {name}: keycode trùng kvk={kvk:#x} — tra sẽ sai"
            ));
        }
        out.push(MacKey {
            name,
            kvk: *kvk as u32,
            vk: *vk as u32,
        });
    }
    // Bắt buộc có đủ nhóm phím engine special-case — thiếu là adapter mac gõ sai âm thầm.
    // ForwardDelete + 4 arrow: engine clear preedit/recent trên các phím này
    // (buffer.rs note_pass) — corpus imk_preedit_telex_nav_cancel phụ thuộc.
    let required = [
        "Return",
        "Tab",
        "Space",
        "Delete",
        "ForwardDelete",
        "Escape",
        "Shift",
        "Control",
        "Option",
        "LeftArrow",
        "RightArrow",
        "UpArrow",
        "DownArrow",
    ];
    for req in required {
        if !out.iter().any(|k| k.name == req) {
            return Err(format!("bảng thiếu phím bắt buộc `{req}`"));
        }
    }
    Ok((out, toml::digest(src.as_bytes())))
}

fn render_keymap_mac_rust(mac: &[MacKey], digest: u64) -> String {
    let mut s = banner();
    s.push_str(&format!(
        "//! Nguồn: `{KEYMAP_MAC_TOML}` (digest FNV-1a 64 = `0x{digest:016x}`).\n\
         //!\n\
         //! Keycode macOS (`kVK_*` Carbon) → VK canonical Windows (`keymap::vk`).\n\
         //! Adapter macOS phải chuẩn hóa về đây trước khi gọi engine (P0-2 §1).\n\
         //! Phím không có trong bảng → `None` → adapter PASS (không đoán).\n\n"
    ));
    s.push_str("/// Số keycode đã map trong bảng.\n");
    s.push_str(&format!(
        "pub const MAC_KEY_COUNT: usize = {};\n\n",
        mac.len()
    ));
    s.push_str("/// `kVK_*` → VK canonical; `None` = không map (engine coi như phím lạ → PASS).\n");
    s.push_str("pub fn mac_to_canonical(kvk: u32) -> Option<u32> {\n");
    s.push_str("    match kvk {\n");
    for k in mac {
        s.push_str(&format!(
            "        {:#04x} => Some({:#04x}), // {}\n",
            k.kvk, k.vk, k.name
        ));
    }
    s.push_str("        _ => None,\n");
    s.push_str("    }\n");
    s.push_str("}\n");
    s
}

fn render_keymap_mac_swift(mac: &[MacKey], digest: u64) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "// {SPDX_KEY}: {LICENSE}\n{}\n",
        concat!(
            "// == GENERATED FILE — KHÔNG SỬA TAY ==\n",
            "// Nguồn: data/tables/keymap_mac.toml · sinh bằng `cargo xtask gen-tables` (P0-1 §3).\n",
            "// Đổi bảng: sửa file `.toml` rồi chạy lại `cargo xtask gen-tables`.\n",
            "// `cargo xtask check-tables` (CI) sẽ fail nếu file này lệch với nguồn.\n",
        )
    ));
    s.push_str(&format!(
        "/// Nguồn: `data/tables/keymap_mac.toml` (digest FNV-1a 64 = 0x{digest:016x}).\n\
         /// Keycode macOS (Carbon `kVK_*`) → VK canonical Windows (P0-2 §1).\n\
         /// Phím không có trong bảng → nil → adapter PASS (không đoán).\n\
         /// `public`: dùng từ module IMKLib, khác module CoreBridge (MAC-032).\n\
         public enum KeyMapMacGenerated {{\n\
         \x20   public static let keyCount = {count}\n\n\
         \x20   public static func canonicalVK(_ kvk: UInt32) -> UInt32? {{\n\
         \x20       switch kvk {{\n",
        count = mac.len()
    ));
    for k in mac {
        s.push_str(&format!(
            "        case {:#04x}: return {:#04x} // {}\n",
            k.kvk, k.vk, k.name
        ));
    }
    s.push_str("        default: return nil\n        }\n    }\n}\n");
    s
}

/// Một dòng bảng âm đã kiểm tra (tên + base + 6 dạng).
struct Vowel {
    name: String,
    base: char,
    forms: [char; 6],
}

fn one_char(s: &str) -> Result<char, String> {
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(c), None) => Ok(c),
        _ => Err(format!("`{s}` phải đúng 1 ký tự")),
    }
}

fn parse_vowels(src: &str) -> Result<(Vec<Vowel>, u64), String> {
    let doc = toml::parse(src)?;
    let order = doc.root_list("order")?;
    let rows = doc.array("vowel")?;
    if order.len() != rows.len() {
        return Err(format!(
            "`order` có {} mục nhưng có {} [[vowel]] — phải khớp",
            order.len(),
            rows.len()
        ));
    }
    let tones = doc.root_list("tones")?;
    if tones.len() != 6 {
        return Err(format!(
            "`tones` phải có đúng 6 phần tử, thấy {}",
            tones.len()
        ));
    }
    let mut out = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        let name = row.str("name")?;
        if name != order[i] {
            return Err(format!(
                "[[vowel]] thứ {i} tên `{name}` nhưng `order[{i}]` = `{}`",
                order[i]
            ));
        }
        let base =
            one_char(&row.str("base")?).map_err(|e| format!("[[vowel]] {name}: base — {e}"))?;
        let form_strs = row.str_list("forms")?;
        if form_strs.len() != 6 {
            return Err(format!(
                "[[vowel]] {name}: forms phải có 6 dạng, thấy {}",
                form_strs.len()
            ));
        }
        let mut forms = [' '; 6];
        for (j, f) in form_strs.iter().enumerate() {
            forms[j] = one_char(f).map_err(|e| format!("[[vowel]] {name}: forms[{j}] — {e}"))?;
        }
        if forms[0] != base {
            return Err(format!(
                "[[vowel]] {name}: forms[0] phải bằng base ({} ≠ {})",
                forms[0], base
            ));
        }
        out.push(Vowel { name, base, forms });
    }
    // 72 ký tự khác nhau — `locate()` quét tuyến tính bảng này, trùng là tra sai.
    let mut seen = std::collections::HashSet::new();
    for v in &out {
        for f in v.forms {
            if !seen.insert(f) {
                return Err(format!("ký tự `{f}` lặp trong bảng (entry {})", v.name));
            }
        }
    }
    if seen.len() != out.len() * 6 {
        return Err(format!("bảng phải có {} ký tự khác nhau", out.len() * 6));
    }
    Ok((out, toml::digest(src.as_bytes())))
}

// ---------------------------------------------------------------- render vowels

/// `core/src/transform/vowel_table_generated.rs` — bảng 72 âm + hằng index.
fn render_vowels(vowels: &[Vowel], digest: u64) -> String {
    let mut s = banner();
    s.push_str(&format!(
        "//! Nguồn: `{VOWELS_TOML}` (digest FNV-1a 64 = `0x{digest:016x}`).\n\
         //!\n\
         //! Index âm trong bảng là **hợp đồng** với `transform::undo` (`mark_vowel`,\n\
         //! `mark_horn`) — đổi thứ tự trong `.toml` là đổi hành vi gõ.\n\n"
    ));
    s.push_str("use crate::transform::vowel_table::VowelEntry;\n\n");
    for (i, v) in vowels.iter().enumerate() {
        let comment = match v.name.as_str() {
            "A_BREVE" => " // ă",
            "A_CIRC" => " // â",
            "E_CIRC" => " // ê",
            "O_CIRC" => " // ô",
            "O_HOOK" => " // ơ",
            "U_HOOK" => " // ư",
            _ => "",
        };
        s.push_str(&format!("pub const {}: usize = {i};{comment}\n", v.name));
    }
    s.push_str(&format!(
        "\npub const VOWEL_ENTRY_COUNT: usize = {};\n",
        vowels.len()
    ));
    s.push_str(
        "/// Số dạng mỗi âm: 0 = không dấu, 1..=5 = sắc · huyền · hỏi · ngã · nặng.\n\
         pub const TONES_PER_VOWEL: usize = 6;\n\n",
    );
    s.push_str("pub const VOWELS: [VowelEntry; VOWEL_ENTRY_COUNT] = [\n");
    for v in vowels {
        s.push_str("    VowelEntry {\n");
        s.push_str(&format!("        base: '{}',\n", v.base));
        s.push_str(&format!(
            "        forms: [{},],\n",
            v.forms
                .iter()
                .map(|c| format!("'{c}'"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        s.push_str("    },\n");
    }
    s.push_str("];\n");
    s
}

// ----------------------------------------------------------------- helpers keys

/// Một cặp (key, âm gốc, âm đích) đã tra cứu được index âm.
struct Map {
    key: char,
    from: usize,
    from_name: String,
    to: usize,
    to_name: String,
}

/// Rust char literal an toàn cho mọi ký tự (VIQR có key `'` và `\`).
fn rust_char(c: char) -> String {
    match c {
        '\'' => "'\\''".to_string(),
        '\\' => "'\\\\'".to_string(),
        '\n' => "'\\n'".to_string(),
        '\r' => "'\\r'".to_string(),
        '\t' => "'\\t'".to_string(),
        c if (c as u32) < 0x20 || c as u32 == 0x7f => format!("'\\u{{{:x}}}'", c as u32),
        c => format!("'{c}'"),
    }
}

fn index_of(vowels: &[Vowel], name: &str) -> Result<usize, String> {
    vowels
        .iter()
        .position(|v| v.name == name)
        .ok_or_else(|| format!("tên âm `{name}` không có trong `{VOWELS_TOML}`"))
}

fn key_char(raw: &str, ctx: &str) -> Result<char, String> {
    one_char(raw).map_err(|e| format!("{ctx}: key — {e}"))
}

fn parse_maps(
    doc: &toml::Doc,
    array: &str,
    vowels: &[Vowel],
    ctx: &str,
) -> Result<Vec<Map>, String> {
    let mut out = Vec::new();
    for row in doc.array_opt(array) {
        let key = key_char(&row.str("key")?, ctx)?;
        let from = row.str_list("from")?;
        let to = row.str_list("to")?;
        if from.len() != to.len() || from.is_empty() {
            return Err(format!(
                "{ctx}: `from` ({}) và `to` ({}) phải cùng độ dài, khác rỗng",
                from.len(),
                to.len()
            ));
        }
        for (f, t) in from.iter().zip(to.iter()) {
            out.push(Map {
                key,
                from: index_of(vowels, f)?,
                from_name: f.clone(),
                to: index_of(vowels, t)?,
                to_name: t.clone(),
            });
        }
    }
    Ok(out)
}

fn render_list(maps: &[Map], vowels: &[Vowel], indent: &str) -> String {
    if maps.is_empty() {
        return format!("{indent}[]");
    }
    let mut s = format!("{indent}[\n");
    for m in maps {
        // Dùng TÊN hằng âm (A/A_CIRC…) thay vì số: đọc bảng là hiểu ngay, và import
        // trong file sinh ra luôn được dùng (không có import thừa).
        s.push_str(&format!(
            "{indent}    ({}, {}, {}), // {} → {}\n",
            rust_char(m.key),
            m.from_name,
            m.to_name,
            vowels[m.from].base,
            vowels[m.to].base
        ));
    }
    s.push_str(&format!("{indent}]"));
    s
}

// ----------------------------------------------------------------- render keys

/// Dữ liệu 1 kiểu gõ đã chuẩn hoá từ `.toml`.
struct Method {
    name: String,
    display: String,
    w_marker: bool,
    tone: Vec<char>,
    stroke_key: char,
    stroke_double: bool,
    remove_marks_key: Option<char>,
    tone_remove_key: Option<char>,
    circumflex: Vec<Map>,
    horn: Vec<Map>,
    breve: Vec<Map>,
}

fn parse_method(vowels: &[Vowel], src: &str, rel: &str) -> Result<Method, String> {
    let doc = toml::parse(src)?;
    let m = doc.table("method")?;
    let tone_strs = m.str_list("tone")?;
    if tone_strs.len() != 5 {
        return Err(format!(
            "{rel}: `tone` phải có 5 phím (tone 1..=5), thấy {}",
            tone_strs.len()
        ));
    }
    let mut tone = Vec::with_capacity(5);
    for t in &tone_strs {
        tone.push(key_char(t, &format!("{rel}: tone"))?);
    }
    let remove = m.str("remove_marks_key")?;
    let tone_remove = m.str("tone_remove_key")?;
    Ok(Method {
        name: m.str("name")?,
        display: m.str("display")?,
        w_marker: m.bool("w_marker")?,
        tone,
        stroke_key: key_char(&m.str("stroke_key")?, &format!("{rel}: stroke_key"))?,
        stroke_double: m.bool("stroke_double")?,
        remove_marks_key: if remove.is_empty() {
            None
        } else {
            Some(key_char(&remove, &format!("{rel}: remove_marks_key"))?)
        },
        tone_remove_key: if tone_remove.is_empty() {
            None
        } else {
            Some(key_char(&tone_remove, &format!("{rel}: tone_remove_key"))?)
        },
        circumflex: parse_maps(&doc, "circumflex", vowels, rel)?,
        horn: parse_maps(&doc, "horn", vowels, rel)?,
        breve: parse_maps(&doc, "breve", vowels, rel)?,
    })
}

/// `core/src/method/keys_generated.rs` — bảng phím của 4 kiểu gõ.
fn render_keys(vowels: &[Vowel], methods: &[Method], digest_v: u64, digest_all: u64) -> String {
    let mut s = banner();
    s.push_str(&format!(
        "//! Nguồn: `data/tables/{{telex,simple_telex,vni,viqr}}.toml`\n\
         //!   (digest FNV-1a 64 = `0x{digest_all:016x}`; bảng âm = `0x{digest_v:016x}`).\n\
         //!\n\
         //! Mỗi kiểu gõ là 1 `mod`. Hành vi **thuật toán** (undo marker, cụm `uo`…)\n\
         //! vẫn nằm trong `method/telex.rs`, `vni.rs`, `viqr.rs` — bảng ở đây chỉ mô tả phần bảng.\n\n"
    ));
    s.push('\n');

    for m in methods {
        s.push_str(&format!(
            "\n/// Kiểu gõ **{}** — xem `data/tables/{}.toml`.\npub mod {} {{\n",
            m.display, m.name, m.name
        ));
        // Chỉ import đúng những hằng âm mà bảng của kiểu gõ này dùng — file sinh ra
        // phải sạch warning, nếu không `clippy -D warnings` sẽ đỏ.
        let mut used: Vec<&str> = Vec::new();
        for map in m.circumflex.iter().chain(&m.horn).chain(&m.breve) {
            for n in [&map.from_name, &map.to_name] {
                if !used.contains(&n.as_str()) {
                    used.push(n.as_str());
                }
            }
        }
        used.sort_by_key(|n| {
            vowels
                .iter()
                .position(|v| v.name == *n)
                .unwrap_or(usize::MAX)
        });
        if !used.is_empty() {
            s.push_str("    use crate::transform::vowel_table_generated::{\n");
            for n in &used {
                s.push_str(&format!("        {n},\n"));
            }
            s.push_str("    };\n\n");
        }
        s.push_str("    /// Key dấu thanh: index 0 → tone 1 (sắc) … index 4 → tone 5 (nặng).\n");
        s.push_str(&format!(
            "    pub const TONE_KEYS: [char; 5] = [{}];\n",
            m.tone
                .iter()
                .map(|&c| rust_char(c))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        s.push_str("    /// Key dấu thanh → index tone (index 0..=4 → tone 1..=5).\n");
        s.push_str("    pub fn tone_of_key(c: char) -> Option<usize> {\n");
        s.push_str("        TONE_KEYS.iter().position(|&k| k == c).map(|i| i + 1)\n");
        s.push_str("    }\n");
        s.push_str("    /// (key, âm gốc, âm đích) — mũ.\n");
        s.push_str(&format!(
            "    pub const CIRCUMFLEX: [(char, usize, usize); {}] = {};\n",
            m.circumflex.len(),
            render_list(&m.circumflex, vowels, "    ")
        ));
        s.push_str("    /// (key, âm gốc, âm đích) — sừng qua marker.\n");
        s.push_str(&format!(
            "    pub const HORN: [(char, usize, usize); {}] = {};\n",
            m.horn.len(),
            render_list(&m.horn, vowels, "    ")
        ));
        s.push_str("    /// (key, âm gốc, âm đích) — breve qua marker.\n");
        s.push_str(&format!(
            "    pub const BREVE: [(char, usize, usize); {}] = {};\n",
            m.breve.len(),
            render_list(&m.breve, vowels, "    ")
        ));
        s.push_str(&format!(
            "    /// Key tạo `đ`. `STROKE_DOUBLE = true` → gõ **hai lần** key (Telex/VIQR `dd`).\n\
             \x20   pub const STROKE_KEY: char = {};\n\
             \x20   pub const STROKE_DOUBLE: bool = {};\n",
            rust_char(m.stroke_key),
            m.stroke_double
        ));
        match m.remove_marks_key {
            Some(k) => s.push_str(&format!(
                "    /// Key xoá toàn bộ dấu của từ (VNI `0`).\n    pub const REMOVE_MARKS_KEY: Option<char> = Some({});\n",
                rust_char(k)
            )),
            None => s.push_str("    /// Kiểu gõ này không có phím xoá toàn bộ dấu.\n    pub const REMOVE_MARKS_KEY: Option<char> = None;\n"),
        }
        match m.tone_remove_key {
            Some(k) => s.push_str(&format!(
                "    /// Key gỡ **dấu thanh** của từ (Telex `z`); từ chưa có dấu → chữ thường.\n    pub const TONE_REMOVE_KEY: Option<char> = Some({});\n",
                rust_char(k)
            )),
            None => s.push_str("    /// Kiểu gõ này không có phím gỡ riêng dấu thanh.\n    pub const TONE_REMOVE_KEY: Option<char> = None;\n"),
        }
        s.push_str(&format!(
            "    /// `true` = `w` là phím riêng của Telex: không có âm nhận sừng thì nuốt `w` lặp (`ww` → `w`).\n    /// `false` = Simple Telex (`w` chỉ là dấu sừng, như UniKey `vneHookAll`), VNI, VIQR.\n    pub const W_MARKER: bool = {};\n",
            m.w_marker
        ));
        s.push_str("    /// Key này có phải **marker** (một phần của từ, không phải ranh giới)?\n");
        s.push_str("    pub fn is_marker(c: char) -> bool {\n");
        s.push_str("        tone_of_key(c).is_some()\n");
        s.push_str("            || CIRCUMFLEX.iter().any(|&(k, _, _)| k == c)\n");
        s.push_str("            || HORN.iter().any(|&(k, _, _)| k == c)\n");
        s.push_str("            || BREVE.iter().any(|&(k, _, _)| k == c)\n");
        s.push_str("            || REMOVE_MARKS_KEY == Some(c)\n");
        s.push_str("            || TONE_REMOVE_KEY == Some(c)\n");
        s.push_str(
            "            // `stroke` 1 phím (VNI `9`) là marker; `dd` thì không (chữ cái vốn\n",
        );
        s.push_str("            // đã thuộc từ) — nên chỉ nhận khi STROKE_DOUBLE = false.\n");
        s.push_str("            || (!STROKE_DOUBLE && STROKE_KEY == c)\n");
        s.push_str("            || (W_MARKER && c == 'w')\n");
        s.push_str("    }\n");
        s.push_str("}\n");
    }
    s
}
