// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn` — CLI (P0-1 §2).
//!
//! Slice 1: `replay` (golden corpus, P0-4). Slice này thêm: `sizes` (verify ABI — P0-2 §6),
//! `config init|validate|default` (P0-1 §2, P0-3 §1), `doctor`. `register` (TIP) thuộc
//! WIN-003/WIN-010+ (cần Windows API) và `doctor --export` thuộc WIN-058 — chưa có.

mod assist;
mod check_file;
mod doctor;
mod mac_trace;
mod register;
mod replay;
mod verify;

use std::path::PathBuf;
use std::process::exit;

const USAGE: &str = r#"textvn-cli — TextVN CLI

Usage:
  textvn-cli replay <dir-or-file...> [--adapter headless|win|tsf|mac|linux] [--json] [--filter <substring>] [--trace <dir>] [--emit-keys <dir>]
  textvn-cli verify [--header <path>] [--json]  # header C khớp code Rust? (P0-2 §6) + sizeof/offset
  textvn-cli sizes [--json]                  # verify struct ABI (P0-2 §6): ime_key_v1=20 · ime_result_v1=532
  textvn-cli config default                  # in config mặc định ra stdout
  textvn-cli config init                     # tạo config tối thiểu (mọi mục mặc định) ở đường dẫn per-OS (không ghi đè)
  textvn-cli config validate <file.json>     # validate config.v1 (P0-3 §1)
  textvn-cli doctor [--json] [--report] [--pause] [--export [auto|<path.zip>]] # chẩn đoán môi trường / xuất báo cáo lỗi (WIN-058 / E69)
  textvn-cli --diagnose [--json]             # = doctor --report (báo cáo Markdown dán GitHub Issues; --json = JSON)
  textvn-cli --export-log [<path.zip>]       # = doctor --export (gói ZIP chẩn đoán đã ẩn PII, mặc định Desktop/HOME)
  textvn-cli --check-env [--json]            # = doctor (kiểm tra môi trường/phụ thuộc/xung đột; exit 1 nếu có lỗi)
  textvn-cli register [--scope user|machine] [--dll <path>] [--no-taskbar] # đăng ký Text Services Framework TIP (WIN-003)
  textvn-cli unregister [--scope user|machine] [--if-owned-by <dir>] # hủy đăng ký TSF TIP (--if-owned-by: chỉ khi TIP thuộc <dir>)
  textvn-cli activate                                      # kích hoạt profile TextVN cho phiên hiện tại (tray gọi sau Ctrl+Shift)
  textvn-cli schedule-delete <path...>                     # xoá ngay hoặc hẹn xoá trước lần khởi động kế tiếp (uninstaller dùng cho DLL bị khoá)
  textvn-cli assist check "<câu>" [--json] [--fix] [--sentence]  # kiểm tra câu tiếng Việt offline (P4-1); --fix = áp lỗi objective, --sentence = coi chuỗi là câu trọn vẹn
  textvn-cli assist check --file <path> [--json] [--fix]  # kiểm tra nội dung file
  textvn-cli check-file [--notify] <tệp...>  # kiểm tra & sửa chính tả cả tệp văn bản UTF-8; bản sửa lưu cạnh tệp gốc (a.textvn.txt), không ghi đè (menu chuột phải Linux)
  textvn-cli check-dlopen <path.so>          # kiểm tra khả năng nạp thư viện .so (Linux ABI/soname)
  textvn-cli --help

Exit codes:
  replay     : 0 pass hết · 1 có case fail · 2 lỗi dùng/parse (P0-4 §4)
  verify     : 0 header khớp · 1 lệch · 2 lỗi dùng/đọc file
  sizes      : 0 khớp · 1 lệch (đổi struct = bump IME_ABI_VERSION — P0-2 §6)
  config     : 0 hợp lệ · 1 không hợp lệ/tồn tại · 2 lỗi dùng/đọc-ghi file
  doctor     : 0 mọi check pass · 1 có check fail · 2 lỗi xuất file
  register   : 0 thành công · 1 lỗi đăng ký/không thấy file · 2 lỗi dùng · 3 cần quyền Administrator / DLL ngoài Program Files (--scope machine)
  unregister : 0 thành công (kể cả bỏ qua vì TIP thuộc bản khác với --if-owned-by) · 1 lỗi hủy · 2 lỗi dùng
  assist     : 0 câu sạch · 1 có lỗi · 2 lỗi dùng/tham số/thiếu đối số
  check-file : 0 sạch/đã sửa hết · 1 còn gợi ý cần xem · 2 lỗi dùng/đọc-ghi/không phải UTF-8
"#;

fn main() {
    // E70: panic → panic.log trong thư mục log TextVN (không payload động — G8).
    textvn_config::crash::install_panic_hook("cli", env!("CARGO_PKG_VERSION"));
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        // E70: lối tắt chẩn đoán cấp cao (khớp tài liệu hỗ trợ / installer).
        Some("--diagnose") => exit(cmd_doctor(&diagnose_alias_args(&args[2..]))),
        Some("--export-log") => exit(cmd_doctor(&export_log_alias_args(&args[2..]))),
        Some("--check-env") => exit(cmd_doctor(&args[2..])),
        Some("replay") => exit(cmd_replay(&args[2..])),
        Some("verify") => exit(cmd_verify(&args[2..])),
        Some("sizes") => exit(cmd_sizes(&args[2..])),
        Some("config") => exit(cmd_config(&args[2..])),
        Some("doctor") => exit(cmd_doctor(&args[2..])),
        Some("register") => exit(cmd_register(&args[2..])),
        Some("unregister") => exit(cmd_unregister(&args[2..])),
        Some("activate") => exit(register::activate_tip(&args[2..])),
        Some("schedule-delete") => exit(register::schedule_delete(
            &args[2..].iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        )),
        Some("assist") => exit(assist::cmd_assist(&args[2..])),
        Some("check-file") => exit(check_file::cmd_check_file(&args[2..])),
        Some("check-dlopen") => exit(cmd_check_dlopen(&args[2..])),
        Some("--help") | Some("-h") => print!("{USAGE}"),
        Some(other) => {
            eprintln!("error: lệnh lạ `{other}`");
            eprint!("{USAGE}");
            exit(2);
        }
        None => {
            eprint!("{USAGE}");
            exit(2);
        }
    }
}

/// `replay` — golden corpus (P0-4) + ghi vết SF-1c (`--trace`, `--emit-keys`). Exit: 0/1/2.
fn cmd_replay(rest: &[String]) -> i32 {
    let mut paths: Vec<String> = Vec::new();
    let mut adapter = "headless".to_string();
    let mut json = false;
    let mut filter: Option<String> = None;
    let mut trace: Option<String> = None;
    let mut emit_keys: Option<String> = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--adapter" => {
                i += 1;
                adapter = rest.get(i).cloned().unwrap_or_default();
            }
            "--json" => json = true,
            "--filter" => {
                i += 1;
                filter = rest.get(i).cloned();
                if filter.is_none() {
                    eprintln!("error: --filter cần giá trị");
                    return 2;
                }
            }
            "--trace" => {
                i += 1;
                trace = rest.get(i).cloned();
                if trace.is_none() {
                    eprintln!("error: --trace cần đường dẫn thư mục");
                    return 2;
                }
            }
            "--emit-keys" => {
                i += 1;
                emit_keys = rest.get(i).cloned();
                if emit_keys.is_none() {
                    eprintln!("error: --emit-keys cần đường dẫn thư mục");
                    return 2;
                }
            }
            other if other.starts_with("--") => {
                eprintln!("error: flag lạ `{other}`");
                return 2;
            }
            other => paths.push(other.to_string()),
        }
        i += 1;
    }
    if paths.is_empty() {
        eprintln!("error: replay cần ít nhất 1 dir/file corpus");
        eprint!("{USAGE}");
        return 2;
    }
    // Giá trị lạ → exit 2 (P0-4 §4)
    if !matches!(
        adapter.as_str(),
        "headless" | "win" | "tsf" | "mac" | "linux"
    ) {
        eprintln!("error: --adapter phải là headless|win|tsf|mac|linux (nhận `{adapter}`)");
        return 2;
    }
    // SF-3: vết sinh bằng `textvn_session::compose::Composer` (TSF + Linux IBus/Fcitx5).
    if trace.is_some() && !matches!(adapter.as_str(), "tsf" | "linux" | "mac") {
        eprintln!("error: --trace chỉ hỗ trợ --adapter tsf|linux|mac (nhận `{adapter}`)");
        return 2;
    }
    replay::run(
        &paths,
        &adapter,
        json,
        filter.as_deref(),
        trace.as_deref(),
        emit_keys.as_deref(),
    )
}

/// `verify` — header C (`ffi/include/textvn_ffi.h`) khớp code Rust? (P0-2 §6).
/// Header đang giữ tay (chưa có `xtask cbindgen`) nên đây là gate thay thế:
/// thêm/bớt trường hoặc đổi hằng ở một bên mà quên bên kia → exit 1.
fn cmd_verify(rest: &[String]) -> i32 {
    let mut header = verify::default_header();
    let mut json = false;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--header" => {
                i += 1;
                match rest.get(i) {
                    Some(p) => header = p.clone(),
                    None => {
                        eprintln!("error: --header cần đường dẫn");
                        return 2;
                    }
                }
            }
            "--json" => json = true,
            other => {
                eprintln!("error: `verify` không nhận `{other}` (chỉ --header/--json)");
                return 2;
            }
        }
        i += 1;
    }
    match verify::run(&header, json) {
        Ok(text) => {
            println!("{text}");
            0
        }
        Err(list) => {
            if json {
                println!(
                    "{{\"ok\":false,\"mismatches\":[{}]}}",
                    list.iter()
                        .map(|l| format!("\"{}\"", l.replace('"', "'")))
                        .collect::<Vec<_>>()
                        .join(",")
                );
            } else {
                eprintln!("header C LỆCH với code Rust:");
                for l in &list {
                    eprintln!("{l}");
                }
            }
            1
        }
    }
}

/// Kích thước struct ABI (P0-2 §6) → (key, result, context, ok). `context` chứa con trỏ
/// nên chỉ theo platform — không nằm trong điều kiện `ok`.
fn abi_sizes() -> (usize, usize, usize, bool) {
    use std::mem::size_of;
    let key = size_of::<textvn_ffi::ime_key_v1>();
    let result = size_of::<textvn_ffi::ime_result_v1>();
    let context = size_of::<textvn_ffi::ime_context_v1>();
    (key, result, context, key == 20 && result == 532)
}

/// `sizes` — verify struct ABI (P0-2 §6): `ime_key_v1` = 20 · `ime_result_v1` = 532.
/// Lệch → exit 1 (struct đã đổi mà chưa bump `IME_ABI_VERSION`).
fn cmd_sizes(rest: &[String]) -> i32 {
    use std::mem::offset_of;

    let json_out = match rest {
        [] => false,
        [only] if only == "--json" => true,
        _ => {
            eprintln!("error: `sizes` chỉ nhận [--json]");
            return 2;
        }
    };

    let (key, result, context, ok) = abi_sizes();

    if json_out {
        println!(
            "{{\"abi\":{},\"key\":{key},\"result\":{result},\"context\":{context},\"ok\":{ok}}}",
            textvn_ffi::IME_ABI_VERSION
        );
        return i32::from(!ok);
    }

    println!("ABI v{} (IME_ABI_VERSION)", textvn_ffi::IME_ABI_VERSION);
    println!(
        "  ime_key_v1      {key:>4} bytes  {}",
        if key == 20 {
            "OK"
        } else {
            "LỆCH (kỳ vọng 20)"
        }
    );
    println!(
        "  ime_result_v1   {result:>4} bytes  {}",
        if result == 532 {
            "OK"
        } else {
            "LỆCH (kỳ vọng 532)"
        }
    );
    println!("  ime_context_v1  {context:>4} bytes  (theo platform — P0-2 §1 không assert)");
    println!(
        "  offsets: result.insert={} result.preedit={} key.ch={} key.mods={}",
        offset_of!(textvn_ffi::ime_result_v1, insert),
        offset_of!(textvn_ffi::ime_result_v1, preedit),
        offset_of!(textvn_ffi::ime_key_v1, ch),
        offset_of!(textvn_ffi::ime_key_v1, mods),
    );
    if !ok {
        eprintln!("error: struct ABI lệch — sửa struct = bump IME_ABI_VERSION (P0-2 §6)");
    }
    i32::from(!ok)
}

/// `config init` · `config validate <file>` · `config default` (P0-1 §2, P0-3 §1).
/// Không in nội dung config người dùng (S2) — chỉ in kết luận + trường không nhạy cảm.
fn cmd_config(rest: &[String]) -> i32 {
    match rest.first().map(String::as_str) {
        Some("default") => {
            println!("{}", textvn_config::default_json());
            0
        }
        Some("init") => {
            // Ghi config mặc định vào đường dẫn per-OS — không ghi đè file đang tồn tại
            // (tránh mất tuỳ chọn của user; xoá tay hoặc dùng `validate` để kiểm tra).
            let Some(path) = config_path() else {
                eprintln!("error: không xác định được thư mục cấu hình trên OS này");
                return 2;
            };
            if path.exists() {
                eprintln!(
                    "config đã tồn tại: {} — không ghi đè (kiểm tra bằng `textvn config validate {}`)",
                    path.display(),
                    path.display()
                );
                return 1;
            }
            let Some(parent) = path.parent() else {
                eprintln!("error: đường dẫn config không hợp lệ");
                return 2;
            };
            if let Err(e) = std::fs::create_dir_all(parent) {
                eprintln!("error: không tạo được {}: {e}", parent.display());
                return 2;
            }
            // E163: chỉ `config_version` (mọi mục khác lấy mặc định lúc đọc) — ghi đủ mọi khoá làm "mặc định của
            // công ty" (`policy.defaults`) không bao giờ áp. Bản mẫu đầy đủ để sửa tay: `config default`.
            if let Err(e) = std::fs::write(&path, "{\n  \"config_version\": 1\n}\n") {
                eprintln!("error: không ghi được {}: {e}", path.display());
                return 2;
            }
            println!("Đã tạo config mặc định: {}", path.display());
            0
        }
        Some("validate") => {
            let Some(path) = rest.get(1) else {
                eprintln!("error: `config validate` cần đường dẫn file");
                return 2;
            };
            let text = match std::fs::read_to_string(path) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: không đọc được `{path}`: {e}");
                    return 2;
                }
            };
            match textvn_config::parse_config(&text) {
                Ok(cfg) => {
                    println!(
                        "OK  {path}: config_version={} method={} diacritic_style={:?} macros={} emoji={}",
                        cfg.config_version,
                        cfg.method.as_str(),
                        cfg.diacritic_style,
                        cfg.macros.len(),
                        cfg.emoji.len()
                    );
                    0
                }
                Err(e) => {
                    eprintln!("LỖI {path}: {e}");
                    1
                }
            }
        }
        _ => {
            eprintln!("error: `config` cần `validate <file>` hoặc `default`");
            2
        }
    }
}

/// Đường dẫn `config.json` per-OS (P0-3 §1 — một nơi duy nhất cho mỗi OS).
fn config_path() -> Option<PathBuf> {
    // E114: MỘT nguồn (textvn-config) — bản chép cũ ở đây bỏ qua XDG_CONFIG_HOME (`config init` ghi sai chỗ).
    textvn_config::config_path()
}

/// `doctor` — chẩn đoán môi trường, phát hiện xung đột bộ gõ và xuất báo cáo (WIN-058 / E69).
/// `--diagnose [--json]` → `doctor --report` (hoặc `doctor --json`). Tham số khác giữ nguyên
/// để `cmd_doctor` báo lỗi dùng như bình thường.
fn diagnose_alias_args(rest: &[String]) -> Vec<String> {
    if rest.iter().any(|a| a == "--json") {
        rest.to_vec()
    } else {
        std::iter::once("--report".to_string())
            .chain(rest.iter().cloned())
            .collect()
    }
}

/// `--export-log [<path>]` → `doctor --export <path|auto>`.
fn export_log_alias_args(rest: &[String]) -> Vec<String> {
    let mut out = vec!["--export".to_string()];
    match rest.first() {
        Some(p) if !p.starts_with("--") => {
            out.push(p.clone());
            out.extend(rest[1..].iter().cloned());
        }
        _ => {
            out.push("auto".to_string());
            out.extend(rest.iter().cloned());
        }
    }
    out
}

fn cmd_doctor(rest: &[String]) -> i32 {
    let mut json_out = false;
    let mut report_out = false;
    let mut pause = false;
    let mut export_path: Option<PathBuf> = None;
    let mut i = 0;

    while i < rest.len() {
        match rest[i].as_str() {
            "--json" => json_out = true,
            "--report" => report_out = true,
            // R2-36: shortcut Start menu mở console riêng — đóng ngay khi in xong thì người
            // dùng không đọc được báo cáo. Cờ tường minh (không đoán qua số tiến trình
            // gắn console: con chạy ẩn CREATE_NO_WINDOW sẽ bị treo chờ Enter).
            "--pause" => pause = true,
            "--export" => {
                if let Some(next) = rest.get(i + 1) {
                    if !next.starts_with("--") {
                        if next == "auto" {
                            export_path = Some(doctor::default_export_path());
                        } else {
                            export_path = Some(PathBuf::from(next));
                        }
                        i += 1;
                    } else {
                        export_path = Some(doctor::default_export_path());
                    }
                } else {
                    export_path = Some(doctor::default_export_path());
                }
            }
            other => {
                eprintln!("error: `doctor` không nhận tham số `{other}`");
                eprintln!(
                    "Usage: textvn doctor [--json] [--report] [--pause] [--export [auto|<path.zip>]]"
                );
                return 2;
            }
        }
        i += 1;
    }

    let code = doctor::run_doctor_ext(json_out, report_out, export_path.as_deref());
    if pause {
        use std::io::{BufRead, IsTerminal, Write};
        if std::io::stdin().is_terminal() {
            print!("\nNhấn Enter để đóng…");
            let _ = std::io::stdout().flush();
            let _ = std::io::stdin().lock().read_line(&mut String::new());
        }
    }
    code
}

/// `register` — đăng ký Text Services Framework TIP vào hệ thống (WIN-003 / P1-1 §8).
fn cmd_register(rest: &[String]) -> i32 {
    let mut scope = "user".to_string();
    let mut dll_path: Option<PathBuf> = None;
    let mut no_taskbar = false;
    let mut copy_to_program_files = false;
    let mut i = 0;

    if rest.first().map(String::as_str) == Some("status") {
        return register::status_tip(&scope);
    }

    while i < rest.len() {
        match rest[i].as_str() {
            "--scope" => {
                i += 1;
                match rest.get(i) {
                    Some(s) if s == "user" || s == "machine" => scope = s.clone(),
                    Some(other) => {
                        eprintln!("error: --scope phải là `user` hoặc `machine` (nhận `{other}`)");
                        return 2;
                    }
                    None => {
                        eprintln!("error: --scope cần giá trị `user` hoặc `machine`");
                        return 2;
                    }
                }
            }
            "--dll" => {
                i += 1;
                match rest.get(i) {
                    Some(p) => dll_path = Some(PathBuf::from(p)),
                    None => {
                        eprintln!("error: --dll cần đường dẫn file");
                        return 2;
                    }
                }
            }
            "--no-taskbar" => {
                no_taskbar = true;
            }
            // E184: chép DLL vào %ProgramFiles%\TextVN-PortableTSF\<version> rồi đăng ký
            // phạm vi máy (tray gọi elevated sau khi người dùng đồng ý UAC).
            "--copy-to-program-files" => {
                copy_to_program_files = true;
            }
            "status" => {
                return register::status_tip(&scope);
            }
            other => {
                eprintln!("error: `register` không nhận tham số `{other}`");
                eprintln!(
                    "Usage: textvn register [--scope user|machine] [--dll <path>] [--no-taskbar] [--copy-to-program-files]"
                );
                return 2;
            }
        }
        i += 1;
    }

    if copy_to_program_files && scope != "machine" {
        eprintln!("error: --copy-to-program-files chỉ dùng cùng --scope machine");
        return 2;
    }
    register::register_tip(
        &scope,
        dll_path.as_deref(),
        no_taskbar,
        copy_to_program_files,
    )
}

/// `unregister` — hủy đăng ký Text Services Framework TIP khỏi hệ thống (WIN-010 / P1-1 §8).
fn cmd_unregister(rest: &[String]) -> i32 {
    let mut scope = "user".to_string();
    let mut owned_by: Option<PathBuf> = None;
    let mut i = 0;

    while i < rest.len() {
        match rest[i].as_str() {
            "--scope" => {
                i += 1;
                match rest.get(i) {
                    Some(s) if s == "user" || s == "machine" => scope = s.clone(),
                    Some(other) => {
                        eprintln!("error: --scope phải là `user` hoặc `machine` (nhận `{other}`)");
                        return 2;
                    }
                    None => {
                        eprintln!("error: --scope cần giá trị `user` hoặc `machine`");
                        return 2;
                    }
                }
            }
            // R2-30: gỡ một bản (portable/Store) không được tắt TIP của bản khác.
            "--if-owned-by" => {
                i += 1;
                match rest.get(i) {
                    Some(d) if !d.is_empty() => owned_by = Some(PathBuf::from(d)),
                    _ => {
                        eprintln!("error: --if-owned-by cần đường dẫn thư mục");
                        return 2;
                    }
                }
            }
            other => {
                eprintln!("error: `unregister` không nhận tham số `{other}`");
                eprintln!("Usage: textvn unregister [--scope user|machine] [--if-owned-by <dir>]");
                return 2;
            }
        }
        i += 1;
    }

    register::unregister_tip(&scope, owned_by.as_deref())
}

/// `check-dlopen <path.so>` (Linux) — thử nạp thực tế một `.so` (như `libtextvn-fcitx5.so`)
/// bằng `dlopen(RTLD_NOW | RTLD_LOCAL)` để phát hiện thiếu thư viện, sai SONAME hay
/// lệch GLIBC/GLIBCXX trước khi cài/khởi động Fcitx5 (E68).
#[cfg(target_os = "linux")]
pub(crate) fn probe_dlopen(path: &str) -> Result<(), String> {
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_int, c_void};

    #[link(name = "dl")]
    extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> c_int;
        fn dlerror() -> *const c_char;
    }

    let cpath = CString::new(path).map_err(|_| "đường dẫn chứa byte NUL".to_string())?;
    // RTLD_NOW = 2, RTLD_LOCAL = 0 trên Linux glibc.
    const RTLD_NOW: c_int = 2;
    unsafe {
        let _ = dlerror();
        let h = dlopen(cpath.as_ptr(), RTLD_NOW);
        if h.is_null() {
            let err = dlerror();
            let msg = if err.is_null() {
                "dlopen thất bại".to_string()
            } else {
                CStr::from_ptr(err).to_string_lossy().into_owned()
            };
            return Err(msg);
        }
        let _ = dlclose(h);
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn cmd_check_dlopen(rest: &[String]) -> i32 {
    let Some(path) = rest.first() else {
        eprintln!("error: check-dlopen cần đường dẫn file .so");
        return 2;
    };
    match probe_dlopen(path) {
        Ok(()) => 0,
        Err(msg) => {
            eprintln!("{msg}");
            1
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn cmd_check_dlopen(_rest: &[String]) -> i32 {
    eprintln!("error: check-dlopen chỉ hỗ trợ trên Linux");
    2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_register_invalid_scope_returns_2() {
        let args = vec!["--scope".to_string(), "invalid_scope".to_string()];
        assert_eq!(cmd_register(&args), 2);
    }

    #[test]
    fn cmd_register_unknown_flag_returns_2() {
        let args = vec!["--unknown".to_string()];
        assert_eq!(cmd_register(&args), 2);
    }

    #[test]
    fn cmd_unregister_if_owned_by_requires_dir() {
        let args = vec!["--if-owned-by".to_string()];
        assert_eq!(cmd_unregister(&args), 2);
    }

    #[test]
    fn cmd_unregister_invalid_scope_returns_2() {
        let args = vec!["--scope".to_string(), "invalid_scope".to_string()];
        assert_eq!(cmd_unregister(&args), 2);
    }

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn e70_diagnose_alias_maps_to_report_or_json() {
        assert_eq!(diagnose_alias_args(&[]), v(&["--report"]));
        assert_eq!(diagnose_alias_args(&v(&["--json"])), v(&["--json"]));
    }

    #[test]
    fn e70_export_log_alias_maps_path_or_auto() {
        assert_eq!(export_log_alias_args(&[]), v(&["--export", "auto"]));
        assert_eq!(
            export_log_alias_args(&v(&["D:/Tools/Gõ tiếng Việt/diag.zip"])),
            v(&["--export", "D:/Tools/Gõ tiếng Việt/diag.zip"])
        );
        assert_eq!(
            export_log_alias_args(&v(&["--json"])),
            v(&["--export", "auto", "--json"])
        );
    }

    #[test]
    fn e70_usage_documents_aliases() {
        for flag in ["--diagnose", "--export-log", "--check-env"] {
            assert!(USAGE.contains(flag), "USAGE thiếu {flag}");
        }
    }

    #[test]
    fn sf_1c_replay_flags_validate_trace_and_emit_keys() {
        assert_eq!(cmd_replay(&v(&["corpus/shared", "--trace"])), 2);
        assert_eq!(cmd_replay(&v(&["corpus/shared", "--emit-keys"])), 2);
        assert_eq!(
            cmd_replay(&v(&[
                "corpus/shared",
                "--adapter",
                "linux",
                "--trace",
                "/tmp/x"
            ])),
            2
        );
    }
}
