// SPDX-License-Identifier: GPL-3.0-or-later
//! Các gate hygiene của repo — bản Rust thay thế `.github/scripts/*.py` (E59:
//! policy "chỉ Rust + C/C++/Swift" cấm script Python trong repo; 5 script
//! hygiene dưới đây chuyển vào xtask, `.py` bị xoá và gate `no-python` chặn
//! tái diễn).
//!
//! Mỗi hàm = 1 lệnh `cargo xtask <cmd>`, dùng chung bởi:
//!   - `.github/workflows/repo-hygiene.yml` (CI), và
//!   - `xtask/src/preflight.rs` (gate local trước commit, luật E13).
//!
//! Port 1:1 ngữ nghĩa của script Python cũ — KHÔNG thêm rule mới trong bản
//! chuyển: hành vi từng gate giữ nguyên để lịch sử CI sóng đôi được.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Gốc repo (xtask nằm ở `<root>/xtask`).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("CARGO_MANIFEST_DIR luôn nằm trong repo")
        .to_path_buf()
}

/// `git ls-files -z --cached --others --exclude-standard [-- patterns...]` —
/// quét CẢ file mới chưa track (không bị .gitignore), port nguyên tắc R2-112.
/// Dùng `-z` để vô hiệu hoá `core.quotepath` (tránh bọc ngoặc/octal với tên
/// file tiếng Việt / có khoảng trắng) và khử trùng lặp qua `BTreeSet`.
fn git_list(patterns: &[&str]) -> Result<Vec<String>, String> {
    let mut cmd = Command::new("git");
    cmd.arg("ls-files")
        .arg("-z")
        .arg("--cached")
        .arg("--others")
        .arg("--exclude-standard");
    if !patterns.is_empty() {
        cmd.arg("--");
        for p in patterns {
            cmd.arg(p);
        }
    }
    let out = cmd
        .current_dir(repo_root())
        .output()
        .map_err(|e| format!("chạy `git ls-files`: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`git ls-files` exit {}: {}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let unique: BTreeSet<String> = String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    Ok(unique.into_iter().collect())
}

// ---------------------------------------------------------------------------
// hygiene-docs — port check_doc_links.py
// ---------------------------------------------------------------------------

/// Link markdown nội bộ dạng `](target)` — thay regex `\]\(([^)\s]+)\)`:
/// sau `](` lấy tối đa các ký tự không phải `)` và không phải khoảng trắng,
/// và BẮT BUỘC kết thúc ngay bằng `)` (khớp 1:1 regex Python).
fn doc_link_targets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b']' && bytes[i + 1] == b'(' {
            let start = i + 2;
            let mut end = start;
            for (rel, ch) in text[start..].char_indices() {
                if ch == ')' || ch.is_whitespace() || ch == '\x0B' {
                    end = start + rel;
                    break;
                }
                end = start + rel + ch.len_utf8();
            }
            if end > start && bytes.get(end) == Some(&b')') {
                out.push(text[start..end].to_string());
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Gom mọi file `docs/**/*.md` (đệ quy, có cả `docs/a.md` như `**` của
/// pathlib) — không đi theo symlink thư mục (tránh vòng lặp vô hạn).
fn collect_md(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            let p = entry.path();
            if ft.is_dir() {
                walk(&p, out);
            } else if ft.is_file() && p.extension().is_some_and(|e| e == "md") {
                out.push(p);
            }
        }
    }
    let mut files = vec![root.join("PLAN.md"), root.join("README.md")];
    let mut docs = Vec::new();
    walk(&root.join("docs"), &mut docs);
    docs.sort();
    files.extend(docs);
    files
}

/// Gate: link markdown tương đối không hỏng (00-WORKFLOW §12).
pub fn docs_links() -> Result<(), String> {
    let root = repo_root();
    let mut checked = 0usize;
    let mut scanned = 0usize;
    let mut broken = Vec::new();
    for md in collect_md(&root) {
        if !md.is_file() {
            continue;
        }
        scanned += 1;
        let bytes = fs::read(&md).map_err(|e| format!("không đọc được `{}`: {e}", md.display()))?;
        let text = String::from_utf8_lossy(&bytes);
        for target in doc_link_targets(&text) {
            if target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with('#')
                || target.starts_with("mailto:")
                || target.starts_with("tel:")
            {
                continue;
            }
            let path = target.split('#').next().unwrap_or("");
            if path.is_empty() {
                continue;
            }
            checked += 1;
            if !md.parent().map(|p| p.join(path).exists()).unwrap_or(false) {
                let rel = md
                    .strip_prefix(&root)
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|_| md.to_string_lossy().to_string());
                broken.push(format!("{rel}: {target}"));
            }
        }
    }
    println!("check_doc_links: {checked} relative link trong {scanned} file md");
    if broken.is_empty() {
        println!("check_doc_links: OK");
        Ok(())
    } else {
        let mut msg = String::from("BROKEN relative links:");
        for line in &broken {
            msg.push_str(&format!("\n  {line}"));
        }
        Err(msg)
    }
}

// ---------------------------------------------------------------------------
// hygiene-secrets — port check_no_secrets.py
// ---------------------------------------------------------------------------

const SECRET_EXTS: &[&str] = &[
    ".key",
    ".pem",
    ".p12",
    ".pfx",
    ".pkcs12",
    ".keystore",
    ".sec",
    ".credentials",
    ".secret",
];

const SECRET_NAME_PREFIXES: &[&str] = &[".env", "id_rsa", "id_ed25519", "textvn_signing_ed25519"];

/// Đầu ra `-----BEGIN <chữ in hoa/số/giữa cách>PRIVATE KEY[ BLOCK]-----`.
/// Với regex Python, `[A-Z0-9 ]*` greedy chạy qua chính cụm "PRIVATE KEY"
/// (các ký tự đó cũng thuộc class) rồi backtracking — ở đây tìm trong toàn
/// dải class một vị trí "PRIVATE KEY" (+ tuỳ chọn " BLOCK") theo sau là
/// `-----`: tồn tại bất kỳ đâu trong dải là hit (đủ cho gate exist/not-exist).
fn find_private_key_headers(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    const BEGIN: &[u8] = b"-----BEGIN ";
    let mut i = 0;
    while let Some(pos) = text[i..].find("-----BEGIN ").map(|p| i + p) {
        let mut j = pos + BEGIN.len();
        let run_start = j;
        while j < bytes.len()
            && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == b' ')
        {
            j += 1;
        }
        let mut matched_end = None;
        let mut search_pos = run_start;
        while search_pos < j {
            let Some(off) = text[search_pos..j]
                .find("PRIVATE KEY")
                .map(|p| search_pos + p)
            else {
                break;
            };
            let mut end = off + "PRIVATE KEY".len();
            if text[end..].starts_with(" BLOCK") {
                end += " BLOCK".len();
            }
            if text[end..].starts_with("-----") {
                out.push(text[pos..end + 5].to_string());
                matched_end = Some(end + 5);
                break;
            }
            search_pos = off + 1;
        }
        i = matched_end.unwrap_or(pos + BEGIN.len());
    }
    out
}

/// Token GitHub: `(ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{30,}` hoặc
/// `github_pat_[A-Za-z0-9_]{30,}`.
fn find_github_tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    for prefix in ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
        let mut i = 0;
        while let Some(pos) = text[i..].find(prefix).map(|p| i + p) {
            let start = pos + prefix.len();
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
                end += 1;
            }
            if end - start >= 30 {
                out.push(text[pos..end].to_string());
                i = end;
            } else {
                i = pos + 1;
            }
        }
    }
    let mut i = 0;
    while let Some(pos) = text[i..].find("github_pat_").map(|p| i + p) {
        let start = pos + "github_pat_".len();
        let mut end = start;
        while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
            end += 1;
        }
        if end - start >= 30 {
            out.push(text[pos..end].to_string());
            i = end;
        } else {
            i = pos + 1;
        }
    }
    out
}

/// AWS Access Key: `\bAKIA[0-9A-Z]{16}\b` — ranh giới từ hai bên.
fn find_aws_keys(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    const W: fn(u8) -> bool = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut i = 0;
    while let Some(pos) = text[i..].find("AKIA").map(|p| i + p) {
        let before_ok = pos == 0 || !W(bytes[pos - 1]);
        let start = pos + 4;
        let end = start + 16;
        let run_ok = end <= bytes.len()
            && bytes[start..end]
                .iter()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
        let after_ok = end >= bytes.len() || !W(bytes[end]);
        if before_ok && run_ok && after_ok {
            out.push(text[pos..end].to_string());
            i = end;
        } else {
            i = pos + 1;
        }
    }
    out
}

/// Đọc tối đa 1KB đầu để lọc file nhị phân (chứa byte NUL) mà không nạp cả file
/// lớn vào RAM; chỉ đọc phần còn lại nếu là file văn bản.
fn read_text_file_if_non_binary(full: &Path) -> Result<Option<Vec<u8>>, String> {
    let mut f = File::open(full).map_err(|e| format!("không mở được `{}`: {e}", full.display()))?;
    let mut head = [0u8; 1024];
    let n = f
        .read(&mut head)
        .map_err(|e| format!("không đọc được `{}`: {e}", full.display()))?;
    if head[..n].contains(&0) {
        return Ok(None);
    }
    let mut bytes = Vec::with_capacity(n);
    bytes.extend_from_slice(&head[..n]);
    f.read_to_end(&mut bytes)
        .map_err(|e| format!("không đọc được `{}`: {e}", full.display()))?;
    Ok(Some(bytes))
}

/// Gate: secret / token / private key không được commit (R2-112: quét cả file
/// chưa track; bỏ qua `graphify-out/` là cache graph đã kiểm soát).
pub fn no_secrets() -> Result<(), String> {
    let root = repo_root();
    let tracked: Vec<String> = git_list(&[])?
        .into_iter()
        .filter(|f| !f.starts_with("graphify-out/"))
        .collect();
    if tracked.is_empty() {
        return Err("check_no_secrets: Khong lay duoc danh sach git tracked files".to_string());
    }

    let mut errors = Vec::new();
    let mut scanned = 0usize;
    for rel in &tracked {
        let p = PathBuf::from(rel);
        let filename = p
            .file_name()
            .map(|f| f.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let ext = p
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))
            .unwrap_or_default();
        if SECRET_EXTS.contains(&ext.as_str()) {
            errors.push(format!("File duoi cam bi track vao git: {rel}"));
            continue;
        }
        if SECRET_NAME_PREFIXES
            .iter()
            .any(|pref| filename.starts_with(pref))
        {
            errors.push(format!("File mang ten nhay cam bi track vao git: {rel}"));
            continue;
        }
        let full = root.join(&p);
        if !full.is_file() {
            continue;
        }
        let Some(bytes) = read_text_file_if_non_binary(&full)? else {
            continue;
        };
        scanned += 1;
        // Port đọc nội dung lossy, giống `errors="replace"` của bản Python.
        let content = String::from_utf8_lossy(&bytes);
        // Chỉ miễn trừ chính file định nghĩa detector & unit-test mẫu.
        if rel == "xtask/src/hygiene.rs" {
            continue;
        }
        for (rule, hits) in [
            ("Private Key Header", find_private_key_headers(&content)),
            ("GitHub Token", find_github_tokens(&content)),
            ("AWS Access Key", find_aws_keys(&content)),
        ] {
            for text in hits {
                let head15: String = text.chars().take(15).collect();
                errors.push(format!("{rel}: Phat hien {rule} (doan khop: {head15}...)"));
            }
        }
    }
    println!("check_no_secrets: Da quet {scanned} files text trong repo");
    if errors.is_empty() {
        println!("check_no_secrets: OK (khong co private key hoac token nao bi ro ri)");
        Ok(())
    } else {
        let mut msg = String::from("Phat hien nguy co ro ri security/private key:");
        for e in &errors {
            msg.push_str(&format!("\n  [CANH BAO] {e}"));
        }
        Err(msg)
    }
}

// ---------------------------------------------------------------------------
// hygiene-apis — port check_no_injection_apis.py (Farch-3)
// ---------------------------------------------------------------------------

const BANNED_APIS: &[&str] = &[
    // thread/process injection
    "CreateRemoteThread",
    "RtlCreateUserThread",
    "QueueUserAPC",
    "SetThreadContext",
    "Wow64SetContextThread",
    "NtSetContextThread",
    // đọc/ghi bộ nhớ process khác
    "WriteProcessMemory",
    "VirtualAllocEx",
    "NtWriteVirtualMemory",
    "process_vm_writev",
    "PTRACE_ATTACH",
];

const INJECTION_CODE_SUFFIXES: &[&str] = &[
    ".rs", ".c", ".h", ".cpp", ".hpp", ".cc", ".py", ".ps1", ".sh", ".iss",
];

/// Tìm `word` với ranh giới từ (port `\bWORD\b`): ký tự hai bên không thuộc
/// `[A-Za-z0-9_]` (hoặc đầu/cuối chuỗi).
fn contains_word(line: &str, word: &str) -> bool {
    let bytes = line.as_bytes();
    const W: fn(u8) -> bool = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut i = 0;
    while let Some(pos) = line[i..].find(word).map(|p| i + p) {
        let start_ok = pos == 0 || !W(bytes[pos - 1]);
        let end = pos + word.len();
        let end_ok = end >= bytes.len() || !W(bytes[end]);
        if start_ok && end_ok {
            return true;
        }
        i = pos + 1;
    }
    false
}

/// `\bSetWindowsHookEx\w*\s*\(` — nhận cả `SetWindowsHookExW(`.
fn contains_set_hook_call(line: &str) -> bool {
    let bytes = line.as_bytes();
    const W: fn(u8) -> bool = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    const WORD: &[u8] = b"SetWindowsHookEx";
    let mut i = 0;
    while let Some(pos) = line[i..].find("SetWindowsHookEx").map(|p| i + p) {
        let start_ok = pos == 0 || !W(bytes[pos - 1]);
        let mut j = pos + WORD.len();
        while j < bytes.len() && W(bytes[j]) {
            j += 1;
        }
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if start_ok && j < bytes.len() && bytes[j] == b'(' {
            return true;
        }
        i = pos + 1;
    }
    false
}

fn scan_injection_line(rel: &str, lineno: usize, line: &str, violations: &mut Vec<String>) {
    for name in BANNED_APIS {
        if line.contains(name) {
            violations.push(format!("{rel}:{lineno}: {name}"));
        }
    }
    let non_ll_hook = contains_word(line, "WH_KEYBOARD") || contains_word(line, "WH_MOUSE");
    let ll_ok = contains_word(line, "WH_KEYBOARD_LL") || contains_word(line, "WH_MOUSE_LL");
    if non_ll_hook {
        violations.push(format!(
            "{rel}:{lineno}: hook non-LL (chi WH_KEYBOARD_LL/WH_MOUSE_LL duoc phep)"
        ));
    } else if contains_set_hook_call(line) && !ll_ok {
        violations.push(format!(
            "{rel}:{lineno}: SetWindowsHookEx khong ghi ro LL hook tren cung dong"
        ));
    }
}

/// Gate: API inject/giống malware bị cấm (antivirus-false-positive.md §8).
/// `spikes/` = probe không phát hành (`spikes/README.md`, workflow `spikes.yml`) — guard áp cho
/// code phát hành, copy vào `adapters/` vẫn bị chặn tại đó.
pub fn no_injection_apis() -> Result<(), String> {
    let root = repo_root();
    let files = git_list(&[])?;

    let mut violations = Vec::new();
    let mut scanned = 0usize;
    for rel in &files {
        if rel == "xtask/src/hygiene.rs" || rel.starts_with("spikes/") {
            continue;
        }
        let ext = Path::new(rel)
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))
            .unwrap_or_default();
        if !INJECTION_CODE_SUFFIXES.contains(&ext.as_str()) {
            continue;
        }
        let path = root.join(rel);
        if !path.is_file() {
            continue;
        }
        scanned += 1;
        // Đọc byte thô + lossy UTF-8 (khớp `errors="replace"` của Python) — không bỏ qua file non-UTF-8.
        let bytes = fs::read(&path).map_err(|e| format!("không đọc được `{rel}`: {e}"))?;
        let text = String::from_utf8_lossy(&bytes);
        for (lineno, line) in text.lines().enumerate() {
            scan_injection_line(rel, lineno + 1, line, &mut violations);
        }
    }
    if violations.is_empty() {
        println!("check_no_injection_apis: OK ({scanned} file code, khong co API bi cam)");
        Ok(())
    } else {
        let mut msg =
            String::from("API inject/giong malware bi cam (antivirus-false-positive.md §8):");
        for v in &violations {
            msg.push_str(&format!("\n  {v}"));
        }
        Err(msg)
    }
}

// ---------------------------------------------------------------------------
// iss-tabs — port check_iss_tabs.py (B12/B13)
// ---------------------------------------------------------------------------

fn find_tab_lines(bytes: &[u8]) -> Vec<usize> {
    bytes
        .split(|&b| b == b'\n')
        .enumerate()
        .filter_map(|(idx, line)| line.contains(&b'\t').then_some(idx + 1))
        .collect()
}

/// Gate: `.iss` không chứa TAB — escape `\t` từng bị ghi thành TAB thật phá
/// pattern/đường dẫn `{app}\textvn-tsf.dll` trong [UninstallDelete]; ISCC
/// compile vẫn XANH nên gate này là lớp duy nhất bắt được.
pub fn iss_tabs() -> Result<(), String> {
    let root = repo_root();
    let files = git_list(&["*.iss"])?;
    let mut bad = Vec::new();
    let mut scanned = 0usize;
    for path in &files {
        let full = root.join(path);
        if !full.is_file() {
            continue;
        }
        scanned += 1;
        let bytes = fs::read(&full).map_err(|e| format!("không đọc được `{path}`: {e}"))?;
        for lineno in find_tab_lines(&bytes) {
            bad.push(format!("{path}:{lineno}"));
        }
    }
    if bad.is_empty() {
        println!("check_iss_tabs: OK ({scanned} file .iss khong co TAB)");
        Ok(())
    } else {
        let mut msg = String::from(".iss chua ky tu TAB (escape \\t bi ghi sai):");
        for loc in &bad {
            msg.push_str(&format!("\n  {loc}"));
        }
        Err(msg)
    }
}

// ---------------------------------------------------------------------------
// ascii-ps1 — port check_ps1_ascii.py (G7/A5)
// ---------------------------------------------------------------------------

/// Gate: `.ps1` ASCII-only — PowerShell 5.1 đọc script không BOM theo ANSI
/// codepage của máy, ký tự ngoài ASCII bị mojibake và có thể phá cú pháp
/// (sự cố 2026-10-03: comment tiếng Việt trong test-portable.ps1).
pub fn ascii_ps1() -> Result<(), String> {
    let root = repo_root();
    let files = git_list(&["*.ps1"])?;
    let mut bad = Vec::new();
    let mut scanned = 0usize;
    for path in &files {
        let full = root.join(path);
        if !full.is_file() {
            continue;
        }
        scanned += 1;
        let data = fs::read(&full).map_err(|e| format!("không đọc được `{path}`: {e}"))?;
        if data.iter().any(|b| *b > 0x7F) {
            bad.push(path.clone());
        }
    }
    if bad.is_empty() {
        println!("check_ps1_ascii: OK ({scanned} file .ps1 ASCII-only)");
        Ok(())
    } else {
        let mut msg = String::from(".ps1 phải ASCII-only (G7/A5):");
        for p in &bad {
            msg.push_str(&format!("\n  {p}"));
        }
        Err(msg)
    }
}

// ---------------------------------------------------------------------------
// c-literals — E33 (tái diễn 2026-11-29): chuỗi/ký tự C/C++ bị cắt ngang dòng, byte NUL
// ---------------------------------------------------------------------------

/// Vị trí (dòng 1-based) mà một chuỗi `"…"` hoặc ký tự `'…'` C/C++/ObjC chạy tới hết dòng mà
/// không có `\` nối dòng, cùng mọi dòng chứa byte NUL. Đây đúng là dấu vết của E33: script vá
/// chạy qua shell biến `\n`/`\0` trong literal thành xuống dòng/NUL thật — trình biên dịch Linux
/// mới thấy, máy dev Windows (không build được IBus/Fcitx5) không thấy.
///
/// Lexer tối thiểu: chú thích `//` và `/* */`, chuỗi, ký tự, raw string C++ `R"d(…)d"` (chỉ khi
/// `cpp`). Không cần hiểu tiền xử lý: `#include <…>` không mở chuỗi.
fn find_broken_c_literals(bytes: &[u8], cpp: bool) -> Vec<usize> {
    #[derive(PartialEq)]
    enum St {
        Code,
        Line,
        Block,
        Str,
        Chr,
        Raw,
    }
    let mut bad = Vec::new();
    let mut st = St::Code;
    let mut line = 1usize;
    let mut raw_end: Vec<u8> = Vec::new();
    let mut i = 0usize;
    let n = bytes.len();
    while i < n {
        let b = bytes[i];
        if b == 0 {
            if bad.last() != Some(&line) {
                bad.push(line);
            }
            i += 1;
            continue;
        }
        match st {
            St::Code => {
                if b == b'/' && i + 1 < n && bytes[i + 1] == b'/' {
                    st = St::Line;
                    i += 2;
                    continue;
                }
                if b == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
                    st = St::Block;
                    i += 2;
                    continue;
                }
                let prev_ident =
                    i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
                if cpp && b == b'R' && i + 1 < n && bytes[i + 1] == b'"' && !prev_ident {
                    // R"delim( … )delim"
                    let start = i + 2;
                    if let Some(p) = bytes[start..].iter().position(|&c| c == b'\n') {
                        raw_end = Vec::with_capacity(p + 2);
                        raw_end.push(b')');
                        raw_end.extend_from_slice(&bytes[start..start + p]);
                        raw_end.push(b'"');
                        st = St::Raw;
                        i = start + p + 1;
                        continue;
                    }
                }
                if b == b'"' {
                    st = St::Str;
                } else if b == b'\'' {
                    st = St::Chr;
                } else if b == b'\n' {
                    line += 1;
                }
                i += 1;
            }
            St::Line => {
                if b == b'\n' {
                    // `//` nối dòng bằng `\` vẫn là chú thích — hiếm, coi như hết chú thích.
                    st = St::Code;
                    line += 1;
                }
                i += 1;
            }
            St::Block => {
                if b == b'*' && i + 1 < n && bytes[i + 1] == b'/' {
                    st = St::Code;
                    i += 2;
                    continue;
                }
                if b == b'\n' {
                    line += 1;
                }
                i += 1;
            }
            St::Raw => {
                if bytes[i..].starts_with(&raw_end) {
                    i += raw_end.len();
                    st = St::Code;
                    continue;
                }
                if b == b'\n' {
                    line += 1;
                }
                i += 1;
            }
            St::Str | St::Chr => {
                let close = if st == St::Str { b'"' } else { b'\'' };
                if b == b'\\' {
                    // escape: nuốt ký tự kế (kể cả xuống dòng = nối dòng hợp lệ; CRLF cũng vậy).
                    if i + 1 < n && bytes[i + 1] == b'\n' {
                        line += 1;
                    } else if i + 2 < n && bytes[i + 1] == b'\r' && bytes[i + 2] == b'\n' {
                        line += 1;
                        i += 1;
                    }
                    i += 2;
                    continue;
                }
                if b == close {
                    st = St::Code;
                } else if b == b'\n' {
                    // Literal hỏng vẫn "chạy tiếp" sang dòng sau (dấu đóng ở đó) — báo một lần,
                    // giữ trạng thái để dấu đóng không mở nhầm literal mới.
                    bad.push(line);
                    line += 1;
                }
                i += 1;
            }
        }
    }
    bad
}

/// E266: các đường dẫn nhị phân / fuzz corpus hợp pháp được phép chứa byte `0x00`.
/// Mọi tệp mã nguồn, cấu hình, script, tài liệu còn lại trong repo đều là văn bản
/// UTF-8/ASCII thuần và CẤM chứa byte `0x00` trần (làm `git diff`/review coi là nhị phân).
fn is_allowed_binary_nul_path(rel_path: &str) -> bool {
    let norm = rel_path.replace('\\', "/");
    if norm.starts_with("fuzz/corpus/") {
        return true;
    }
    let lower = norm.to_ascii_lowercase();
    const BIN_EXTS: &[&str] = &[
        ".png", ".ico", ".icns", ".rgba", ".jpg", ".jpeg", ".gif", ".webp", ".bmp", ".woff",
        ".woff2", ".ttf", ".otf", ".zip", ".gz", ".xz", ".zst", ".bz2", ".pdf", ".msix", ".appx",
        ".msi", ".exe", ".dll", ".so", ".dylib", ".a", ".lib", ".pdb",
    ];
    BIN_EXTS.iter().any(|ext| lower.ends_with(ext))
}

/// E266: trả về danh sách số dòng (1-based, khử trùng trên cùng một dòng) có chứa byte `0x00`.
fn find_nul_lines(bytes: &[u8]) -> Vec<usize> {
    let mut bad = Vec::new();
    let mut line = 1usize;
    let mut reported_line = 0usize;
    for &b in bytes {
        if b == 0 {
            if reported_line != line {
                bad.push(line);
                reported_line = line;
            }
        } else if b == b'\n' {
            line += 1;
        }
    }
    bad
}

/// E266: quét toàn bộ tệp được git theo dõi (trừ tệp nhị phân/fuzz corpus hợp lệ) tìm byte `0x00` trần.
fn scan_repo_text_nul_bytes(root: &Path) -> Result<(usize, Vec<String>), String> {
    let all_files = git_list(&[])?;
    let mut scanned_text = 0usize;
    let mut bad = Vec::new();
    for path in &all_files {
        if is_allowed_binary_nul_path(path) {
            continue;
        }
        let full = root.join(path);
        if !full.is_file() {
            continue;
        }
        scanned_text += 1;
        let bytes = fs::read(&full).map_err(|e| format!("không đọc được `{path}`: {e}"))?;
        for lineno in find_nul_lines(&bytes) {
            bad.push(format!("{path}:{lineno}"));
        }
    }
    Ok((scanned_text, bad))
}

/// Gate E33 + E266: mã C/C++/ObjC không có literal bị cắt ngang dòng và MỌI tệp văn bản/mã nguồn không có byte NUL.
pub fn c_literals() -> Result<(), String> {
    let root = repo_root();
    let files = git_list(&["*.c", "*.h", "*.cpp", "*.hpp", "*.cc", "*.m", "*.mm"])?;
    let mut bad = Vec::new();
    let mut scanned = 0usize;
    for path in &files {
        let full = root.join(path);
        if !full.is_file() {
            continue;
        }
        scanned += 1;
        let bytes = fs::read(&full).map_err(|e| format!("không đọc được `{path}`: {e}"))?;
        let cpp = [".cpp", ".hpp", ".cc", ".mm"]
            .iter()
            .any(|e| path.ends_with(e));
        for lineno in find_broken_c_literals(&bytes, cpp) {
            bad.push(format!("{path}:{lineno}"));
        }
    }
    let (scanned_text, nul_bad) = scan_repo_text_nul_bytes(&root)?;
    for loc in nul_bad {
        if !bad.contains(&loc) {
            bad.push(loc);
        }
    }
    if bad.is_empty() {
        println!(
            "check_c_literals: OK ({scanned} file C/C++/ObjC, {scanned_text} file van ban khong co literal cat dong / NUL)"
        );
        Ok(())
    } else {
        let mut msg = String::from(
            "literal C/C++ bi cat ngang dong hoac tep van ban co byte NUL (E33/E266: escape \\n/\\0 bi bien thanh byte 0x00 that):",
        );
        for loc in &bad {
            msg.push_str(&format!("\n  {loc}"));
        }
        Err(msg)
    }
}

/// Gate E145: phát hiện chuỗi UTF-8 bị double-encode (mojibake) trong mã nguồn —
/// pattern 2+ cặp liên tiếp `(0xC2|0xC3)(0x80..0xBF)` (vd `【` = E3 80 90 bị encode lần 2
/// thành C3 A3 C2 80 C2 90). Ký tự Latin-1 đơn lẻ (C3 A9 = é) không khớp vì chỉ có 1 cặp.
fn find_mojibake_lines(bytes: &[u8]) -> Vec<usize> {
    // Trả về (line, có phải fixture không) cho mỗi cụm nghi mojibake.
    let mut bad = Vec::new();
    let mut line = 1usize;
    let mut i = 0usize;
    let n = bytes.len();
    let mut line_start = 0usize;
    while i < n {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            line_start = i + 1;
            i += 1;
            continue;
        }
        let is_lead = b == 0xC2 || b == 0xC3;
        let next_ok = i + 1 < n && (0x80..=0xBF).contains(&bytes[i + 1]);
        if is_lead && next_ok {
            // cụm các cặp (C2|C3)(80..BF) liên tiếp; decode mỗi cặp ra giá trị Latin-1
            let mut j = i;
            let mut pairs = 0usize;
            let mut all_latin1_sup = true;
            let mut has_continuation_range = false;
            while j + 1 < n
                && (bytes[j] == 0xC2 || bytes[j] == 0xC3)
                && (0x80..=0xBF).contains(&bytes[j + 1])
            {
                let val = if bytes[j] == 0xC2 {
                    bytes[j + 1]
                } else {
                    bytes[j + 1] + 0x40
                };
                if !(0x80..=0xFF).contains(&val) {
                    all_latin1_sup = false;
                }
                if (0x80..=0xBF).contains(&val) {
                    has_continuation_range = true;
                }
                pairs += 1;
                j += 2;
            }
            // Double-encode của chuỗi UTF-8 hợp lệ: mọi byte gốc (80..FF) biến thành cặp
            // C2/C3 + continuation, decode ra TOÀN ký tự U+0080..U+00FF, trong đó luôn có
            // ít nhất một continuation (U+0080..U+00BF). Chuỗi UTF-8 hợp lệ không bao giờ
            // decode ra cụm >= 2 ký tự toàn Latin-1Supplement (lead byte >= C2 => >= U+00C2
            // vẫn thuộc, nhưng phải kèm continuation U+0080..U+00BF — tiếng Việt thuần
            // như "ôô" decode ra U+00F4 U+00F4 không có continuation nên pass).
            if pairs >= 2 && all_latin1_sup && has_continuation_range && bad.last() != Some(&line) {
                // whitelist fixture test: dòng chứa marker E145-FIXTURE
                let eol = bytes[line_start..]
                    .iter()
                    .position(|&c| c == b'\n')
                    .map(|p| line_start + p)
                    .unwrap_or(n);
                let line_bytes = &bytes[line_start..eol];
                let is_fixture = line_bytes.windows(12).any(|w| w == b"E145-FIXTURE");
                if !is_fixture {
                    bad.push(line);
                }
            }
            i = if pairs >= 2 { j } else { i + 2 };
            continue;
        }
        i += 1;
    }
    bad
}

/// Gate E145: không có chuỗi UTF-8 double-encoded (mojibake) trong .rs/.c/.cpp/.h/.hpp/.swift/.toml/.md/.yml/.yaml/.json/.xml. Dòng chứa marker `E145-FIXTURE` được bỏ qua (fixture test).
pub fn mojibake() -> Result<(), String> {
    let root = repo_root();
    let files = git_list(&[
        "*.rs", "*.c", "*.h", "*.cpp", "*.hpp", "*.swift", "*.toml", "*.md", "*.yml", "*.yaml",
        "*.json", "*.xml",
    ])?;
    let mut bad = Vec::new();
    let mut scanned = 0usize;
    for path in &files {
        let full = root.join(path);
        if !full.is_file() {
            continue;
        }
        scanned += 1;
        let bytes = fs::read(&full).map_err(|e| format!("không đọc được `{path}`: {e}"))?;
        // Bỏ qua file nhị phân (PNG/lock v.v. không vào list, nhưng guard thêm).
        if bytes.contains(&0) {
            continue;
        }
        for lineno in find_mojibake_lines(&bytes) {
            bad.push(format!("{path}:{lineno}"));
        }
    }
    if bad.is_empty() {
        println!("check_mojibake: OK ({scanned} file, khong co chuoi UTF-8 double-encoded)");
        Ok(())
    } else {
        let mut msg = String::from(
            "E145: phat hien chuoi UTF-8 bi double-encode (mojibake, vd C3 A3 C2 80 C2 90 thay vi E3 80 90) — dung escape ASCII backslash-x-H-H trong C hoac sua lai UTF-8 thuan:",
        );
        for loc in &bad {
            msg.push_str(&format!("\n  {loc}"));
        }
        Err(msg)
    }
}

#[cfg(test)]
mod mojibake_tests {
    use super::find_mojibake_lines;

    #[test]
    fn e145_double_encoded_catch() {
        // 【 = E3 80 90; double-encode -> C3 A3 C2 80 C2 90
        let bad = b"const char *s = \"\xC3\x83\xC2\x80\xC2\x90\";"; // E145-FIXTURE
        assert_eq!(find_mojibake_lines(bad), vec![1]);
    }

    #[test]
    fn e145_clean_utf8_and_latin1_pass() {
        // UTF-8 hợp lệ: 【 (E3 80 90), đất (C4 91 ...)
        assert!(find_mojibake_lines("「【」đất」".as_bytes()).is_empty());
        // Latin-1 đơn: é = C3 A9 (chỉ 1 cặp, không liên tiếp)
        assert!(find_mojibake_lines(b"caf\xC3\xA9").is_empty());
        // emoji hợp lệ 4 byte
        assert!(find_mojibake_lines("\u{1F600}".as_bytes()).is_empty());
        // cụm Latin-1Supplement toàn dải C0..FF (vd "ôô", "á»") không phải mojibake // E145-FIXTURE
        assert!(find_mojibake_lines("ôô êê aă".as_bytes()).is_empty());
        // chuỗi C1 control double-encode của 1 byte đơn (vd U+0090 -> C2 90) chỉ 1 cặp: pass
        assert!(find_mojibake_lines(b"\xC2\x90").is_empty());
    }
}

#[cfg(test)]
mod c_literals_tests {
    use super::find_broken_c_literals;

    #[test]
    fn e33_c_literal_cut_by_real_newline_is_caught() {
        // Đúng sự cố a9730f3c: `\n` trong fprintf thành xuống dòng thật.
        let broken = b"void f(void) {\n    fprintf(stderr, \"textvn: x\n\");\n}\n";
        assert_eq!(find_broken_c_literals(broken, false), vec![2]);
        let ok = b"void f(void) {\n    fprintf(stderr, \"textvn: x\\n\");\n}\n";
        assert!(find_broken_c_literals(ok, false).is_empty());
        // '\0' thành byte NUL thật (E33 gốc).
        let nul = b"char c = '\0';\n";
        assert_eq!(find_broken_c_literals(nul, false), vec![1]);
        let nul_ok = b"char c = '\\0';\n";
        assert!(find_broken_c_literals(nul_ok, false).is_empty());
    }

    #[test]
    fn e33_c_literal_lexer_ignores_comments_continuations_and_raw() {
        let src = b"// it's \"open\n/* don't \" */\n#define X \"a\\\nb\"\nint a = 'x'; const char *s = \"q'\";\n";
        assert!(find_broken_c_literals(src, false).is_empty());
        let crlf = b"const char *s = \"a\\\r\nb\";\r\nint x;\r\n";
        assert!(find_broken_c_literals(crlf, false).is_empty());
        let raw = b"auto s = R\"(line1\n\"quoted\"\nline2)\";\nint y;\n";
        assert!(find_broken_c_literals(raw, true).is_empty());
        // Không phải raw khi R là đuôi định danh: QR"… là chuỗi thường.
        let not_raw = b"QR\"(x\n)\";\n";
        assert_eq!(find_broken_c_literals(not_raw, true), vec![1]);
    }
}

const PYTHON_EXTS: &[&str] = &["py", "pyw", "pyi", "ipynb"];

fn is_python_path(rel: &str) -> bool {
    Path::new(rel)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .is_some_and(|e| PYTHON_EXTS.contains(&e.as_str()))
}

fn is_python_interpreter(token: &str) -> bool {
    let base = token
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let base = base.strip_suffix(".exe").unwrap_or(&base);
    if matches!(base, "python" | "pypy") {
        return true;
    }
    for prefix in ["python", "pypy"] {
        if let Some(rest) = base.strip_prefix(prefix) {
            if rest.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    false
}

fn has_python_shebang(head: &[u8]) -> bool {
    if head.contains(&0) || !head.starts_with(b"#!") || head.starts_with(b"#![") {
        return false;
    }
    let first_line = head.split(|&b| b == b'\n').next().unwrap_or(&[]);
    let line = String::from_utf8_lossy(first_line);
    let body = line.trim_start_matches("#!").trim();
    let mut parts = body.split_ascii_whitespace();
    let Some(first) = parts.next() else {
        return false;
    };
    if is_python_interpreter(first) {
        return true;
    }
    let first_base = first.rsplit(['/', '\\']).next().unwrap_or("");
    if first_base.eq_ignore_ascii_case("env") {
        for tok in parts {
            if tok.starts_with('-') || tok.contains('=') {
                continue;
            }
            return is_python_interpreter(tok);
        }
    }
    false
}

/// E59: repo KHÔNG được chứa file Python (policy ngôn ngữ AGENTS.md — chỉ Rust +
/// C/C++/Swift native). Quét cả file track lẫn file mới chưa track (không bị
/// gitignore), không phân biệt hoa/thường (.py/.pyw/.pyi/.ipynb) và kiểm
/// shebang `#!/...python` trên MỌI file văn bản (kể cả `.sh` / không đuôi).
pub fn no_python() -> Result<(), String> {
    let root = repo_root();
    let mut hits = Vec::new();
    for rel in git_list(&[])? {
        if is_python_path(&rel) {
            hits.push(rel);
            continue;
        }
        if rel.starts_with("graphify-out/") {
            continue;
        }
        let full = root.join(&rel);
        if !full.is_file() {
            continue;
        }
        let mut f = match File::open(&full) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("no-python: không mở được {rel}: {e}")),
        };
        let mut head = [0u8; 256];
        let n = f
            .read(&mut head)
            .map_err(|e| format!("no-python: không đọc được {rel}: {e}"))?;
        if has_python_shebang(&head[..n]) {
            hits.push(format!("{rel} (shebang python)"));
        }
    }
    if hits.is_empty() {
        println!("check_no_python: OK (không file Python nào trong repo)");
        Ok(())
    } else {
        let mut msg = String::from(
            "E59: repo không được chứa file Python (AGENTS.md language policy). \
             Port sang cargo xtask (xem ledger E59 - docs/specs/project-common-errors.md):",
        );
        for p in &hits {
            msg.push_str(&format!("\n  {p}"));
        }
        Err(msg)
    }
}

// ---------------------------------------------------------------------------
// apt-retry — E137: mirror Ubuntu rớt kết nối làm đỏ CI Linux hàng loạt
// ---------------------------------------------------------------------------

/// E137-TO: trần timeout mỗi lần kết nối apt (giây) — đủ cho mirror chậm, đủ ngắn để
/// (Retries + 1) lần thử không vượt `timeout-minutes` của job.
const APT_MAX_TIMEOUT_S: u32 = 60;

/// E181 (2026-12-11): `zypper`/`dnf` trong container E2E không có trần thời gian — job `Linux E2E
/// (SLES 15 / openSUSE Leap 15.6)` của lần chạy thử `release.yml` 0.2.117 treo im lặng 30 phút tới hết
/// giờ (đầu ra bị `>/dev/null`). Mọi lệnh `zypper`/`dnf` chạy thật trong workflow/script phải đi qua
/// `timeout <N>` (hoặc hàm bọc `tv_pkg` có timeout + thử lại) để treo thành đỏ nhanh/thử lại.
/// Trả về số dòng (1-based) vi phạm; bỏ qua chú thích, phần sau `echo`/`grep`, và định nghĩa hàm bọc.
/// E195: `docker run` tự kéo image chỉ thử MỘT lần (Docker Hub 502 ⇒ exit 125, đỏ cả job E2E).
/// Mỗi `docker run` ở vị trí lệnh phải có `docker-pull-retry.sh` trong 3 dòng ngay trước.
fn find_docker_run_without_pull(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t.starts_with('#') || !t.starts_with("docker run") {
            continue;
        }
        let from = i.saturating_sub(3);
        if !lines[from..i]
            .iter()
            .any(|l| l.contains("docker-pull-retry.sh"))
        {
            out.push(i + 1);
        }
    }
    out
}

fn find_pkg_without_timeout(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            continue;
        }
        let toks: Vec<&str> = trimmed.split_whitespace().collect();
        for (k, t) in toks.iter().enumerate() {
            if matches!(*t, "echo" | "grep" | "printf") {
                break;
            }
            let t = t.trim_start_matches(['(', '"']);
            if t != "zypper" && t != "dnf" && !t.ends_with("/zypper") && !t.ends_with("/dnf") {
                continue;
            }
            // Chỉ tính khi `zypper`/`dnf` đứng ở vị trí LỆNH (đầu dòng / sau `sudo`, `&&`, `;`…);
            // `timeout 600 dnf`, `tv_pkg zypper` hay `f dnf el8` (tham số) không phải vị trí lệnh.
            let cmd_pos = k == 0
                || matches!(
                    toks[k - 1],
                    "sudo" | "&&" | "||" | ";" | "|" | "then" | "do" | "else" | "exec" | "env"
                );
            if cmd_pos {
                out.push(i + 1);
                break;
            }
        }
    }
    out
}

/// E146 lần 5 (2026-12-11, PR #382 run 48823133448): `fail()` gọi `textvn_log_tail` để in nhật ký bộ gõ
/// khi E2E đỏ, nhưng chỉ `fail` được `export -f` ⇒ trong hàm kịch bản chạy bằng `bash -c` (đã
/// `export -f`) lời gọi ra `textvn_log_tail: command not found` và bằng chứng E146 mất đúng lúc cần.
/// Trả về tên hàm cùng tệp mà thân `fail()` gọi nhưng không được `export -f` khi `fail` được export.
fn find_unexported_fail_helpers(text: &str) -> Vec<String> {
    let exported: Vec<&str> = text
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("export -f "))
        .flat_map(|rest| rest.split_whitespace())
        .collect();
    if !exported.contains(&"fail") {
        return Vec::new();
    }
    let defined: Vec<&str> = text
        .lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let name = t.split("()").next()?;
            (t.contains("()")
                && !name.is_empty()
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
            .then_some(name)
        })
        .collect();
    let Some(body) = text
        .lines()
        .find_map(|l| l.trim_start().strip_prefix("fail()"))
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for tok in body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if tok != "fail" && defined.contains(&tok) && !exported.contains(&tok) {
            out.push(tok.to_string());
        }
    }
    out
}

/// Số dòng (1-based) gọi `apt-get update|install` mà KHÔNG có `-o Acquire::Retries=N` (N ≥ 1)
/// trước lệnh con. E137 (2026-12-01): 4 run ci-linux liên tiếp đỏ vì `E: Failed to fetch …
/// Connection failed` / `no installation candidate` — apt mặc định không thử lại, một gói rớt
/// mạng là cả job đỏ. Bỏ qua dòng chú thích `#` và phần sau `echo` (chỉ là gợi ý in cho người
/// dùng). Chỉ xét trong cùng một lệnh: dừng ở `&&`, `||`, `;`, `|`.
///
/// E137-TO (2026-12-01): thêm bắt buộc `-o Acquire::http::Timeout=N` và `-o Acquire::https::Timeout=N`
/// với `1 ≤ N ≤ APT_MAX_TIMEOUT_S` — timeout mặc định 120 s × (Retries + 1) làm job gnome-x11 treo
/// 19,5 phút tới hết giờ khi mirror TREO (không từ chối) thay vì đỏ nhanh.
fn find_apt_without_retries(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            continue;
        }
        let toks: Vec<&str> = trimmed.split_whitespace().collect();
        let mut bad = false;
        let mut k = 0;
        while k < toks.len() {
            if toks[k] == "echo" {
                break; // phần sau là chữ in ra, không phải lệnh
            }
            if toks[k] != "apt-get" && !toks[k].ends_with("/apt-get") {
                k += 1;
                continue;
            }
            let num = |v: &str| {
                v.trim_matches(|c| c == '"' || c == '\'')
                    .parse::<u32>()
                    .ok()
            };
            let (mut retries, mut http_to, mut https_to) = (false, false, false);
            let mut j = k + 1;
            while j < toks.len() && !matches!(toks[j], "&&" | "||" | ";" | "|") {
                let t = toks[j].trim_end_matches(';');
                if let Some(n) = t.strip_prefix("Acquire::Retries=") {
                    retries = num(n).is_some_and(|n| n >= 1);
                } else if let Some(n) = t.strip_prefix("Acquire::http::Timeout=") {
                    http_to = num(n).is_some_and(|n| (1..=APT_MAX_TIMEOUT_S).contains(&n));
                } else if let Some(n) = t.strip_prefix("Acquire::https::Timeout=") {
                    https_to = num(n).is_some_and(|n| (1..=APT_MAX_TIMEOUT_S).contains(&n));
                }
                if t == "update" || t == "install" {
                    if !(retries && http_to && https_to) {
                        bad = true;
                    }
                    break;
                }
                j += 1;
            }
            k = j + 1;
        }
        if bad {
            out.push(i + 1);
        }
    }
    out
}

/// E182 (2026-12-11): ảnh runner `ubuntu-24.04` cài sẵn nguồn apt `packages.microsoft.com`
/// (microsoft-prod); nguồn đó trả `403 Forbidden … no longer signed` làm `apt-get update` thoát 100
/// (lỗi của BẤT KỲ nguồn nào cũng đỏ, `Acquire::Retries` không cứu 403) dù TextVN không cài gói nào
/// từ đó. Mọi `sudo apt-get … update` trên runner (workflow) phải có dòng gỡ `microsoft-prod` trong
/// ≤ 3 dòng ngay trước. Lệnh không `sudo` (trong container, chạy root) không bị xét. Trả số dòng 1-based.
fn find_host_update_without_ms_drop(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t.starts_with('#') || !t.starts_with("sudo apt-get") {
            continue;
        }
        let is_update = t
            .split_whitespace()
            .take_while(|w| !matches!(*w, "&&" | "||" | ";" | "|"))
            .any(|w| w == "update");
        if !is_update {
            continue;
        }
        let from = i.saturating_sub(3);
        let dropped = lines[from..i].iter().any(|l| {
            let l = l.trim_start();
            !l.starts_with('#') && l.contains("rm ") && l.contains("microsoft-prod")
        });
        if !dropped {
            out.push(i + 1);
        }
    }
    out
}

/// E153: số lần thử lại tối thiểu cho cargo tải crate trên CI (mặc định cargo chỉ 3 lần trong vài giây —
/// run PR #32 2026-12-04 đỏ job macOS vì `Could not resolve host: static.crates.io`).
const CARGO_MIN_NET_RETRY: u32 = 5;

/// E153: workflow có chạy `cargo ` thì `env:` cấp workflow (cột 0) phải đặt `CARGO_NET_RETRY` ≥
/// [`CARGO_MIN_NET_RETRY`] — áp cho MỌI job/bước (kể cả container) thay vì vá từng job. Trả `true` khi thiếu.
fn cargo_net_retry_missing(text: &str) -> bool {
    if !text
        .lines()
        .any(|l| !l.trim_start().starts_with('#') && l.contains("cargo "))
    {
        return false;
    }
    let mut in_env = false;
    for l in text.lines() {
        if !l.starts_with(' ') && !l.starts_with('#') && !l.trim().is_empty() {
            in_env = l.trim_end() == "env:";
            continue;
        }
        if in_env {
            if let Some(v) = l.trim().strip_prefix("CARGO_NET_RETRY:") {
                let n: u32 = v.trim().trim_matches(['"', '\'']).parse().unwrap_or(0);
                return n < CARGO_MIN_NET_RETRY;
            }
        }
    }
    true
}

/// Gate `cargo xtask apt-retry` (E137): mọi `apt-get update|install` trong workflow CI và script
/// `scripts/*.sh` phải có `-o Acquire::Retries=N` để mirror chập chờn không làm đỏ CI.
pub fn apt_retry() -> Result<(), String> {
    let root = repo_root();
    let files = git_list(&[
        ".github/workflows/*.yml",
        ".github/workflows/*.yaml",
        "scripts/*.sh",
    ])?;
    let mut bad = Vec::new();
    let mut calls = 0usize;
    for path in &files {
        let full = root.join(path);
        if !full.is_file() {
            continue;
        }
        let text = fs::read_to_string(&full)
            .map_err(|e| format!("apt-retry: không đọc được `{path}`: {e}"))?;
        calls += text.matches("Acquire::Retries=").count();
        for n in find_apt_without_retries(&text) {
            bad.push(format!("{path}:{n}"));
        }
        for n in find_pkg_without_timeout(&text) {
            bad.push(format!(
                "{path}:{n}: E181 — `zypper`/`dnf` không có `timeout <N>` / `tv_pkg` (mirror treo làm job chạy tới hết giờ)"
            ));
        }
        for n in find_docker_run_without_pull(&text) {
            bad.push(format!(
                "{path}:{n}: E195 — `docker run` thiếu `bash scripts/docker-pull-retry.sh <image>` ngay trước (registry 502 làm đỏ cả job)"
            ));
        }
        if path.starts_with("scripts/") {
            for f in find_unexported_fail_helpers(&text) {
                bad.push(format!(
                    "{path}: E146 — `fail()` gọi `{f}` nhưng thiếu `export -f {f}` (hàm kịch bản chạy qua `bash -c` sẽ ra `command not found`, mất nhật ký khi đỏ)"
                ));
            }
        }
        if path.starts_with(".github/workflows/") {
            for n in find_host_update_without_ms_drop(&text) {
                bad.push(format!(
                    "{path}:{n}: E182 — `sudo apt-get update` trên runner thiếu dòng gỡ nguồn `microsoft-prod` ngay trước (nguồn MS 403 làm apt đỏ)"
                ));
            }
        }
        if path.starts_with(".github/workflows/") && cargo_net_retry_missing(&text) {
            bad.push(format!(
                "{path}: E153 — có `cargo` nhưng `env:` cấp workflow thiếu `CARGO_NET_RETRY: \"10\"` (≥ {CARGO_MIN_NET_RETRY}) + `CARGO_HTTP_TIMEOUT: \"60\"`"
            ));
        }
    }
    if bad.is_empty() {
        println!(
            "apt-retry: OK ({} tệp, {calls} lệnh apt-get có Acquire::Retries + timeout http/https ≤ {APT_MAX_TIMEOUT_S}s)",
            files.len()
        );
        Ok(())
    } else {
        let mut msg = format!(
            "apt-retry (E137/E137-TO): `apt-get update|install` thiếu `-o Acquire::Retries=5 -o Acquire::http::Timeout=30 \
             -o Acquire::https::Timeout=30` (timeout 1..={APT_MAX_TIMEOUT_S}s) — mirror rớt mạng làm đỏ CI, mirror treo làm job chạy tới hết giờ:"
        );
        for b in &bad {
            msg.push_str(&format!("\n  {b}"));
        }
        Err(msg)
    }
}

// ---------------------------------------------------------------------------
// bot-branches — E139: workflow tạo nhánh + PR ⇒ nhánh mồ côi (repo cấm Actions tạo PR)
// ---------------------------------------------------------------------------

/// Số dòng (1-based) mà workflow/script TẠO nhánh (`git checkout -b`, `git switch -c`), mở PR
/// (`gh pr create`) hoặc `git push` tới đích không phải `main` / `approved` / tag. E139 (2026-12-02):
/// `perf-baseline-sync` đẩy `perf/baseline-auto-<thời gian>` mỗi run CI xanh rồi `gh pr create` thất bại
/// (repo không cho GitHub Actions tạo PR) ⇒ 41 nhánh mồ côi. Luật R22/G27: mọi nhánh ngoài
/// `main`/`approved` phải được NGƯỜI khai báo — bot không khai báo được nên không được tạo nhánh.
/// Bỏ qua dòng chú thích `#` và phần sau `echo` (chữ in ra, vd. lệnh hướng dẫn trong job summary).
fn find_bot_branch_ops(text: &str) -> Vec<usize> {
    const ALLOWED_PUSH: [&str; 5] = ["main", "approved", "HEAD:main", "HEAD:approved", "--tags"];
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            continue;
        }
        let code = trimmed.split(" echo ").next().unwrap_or(trimmed);
        if code.starts_with("echo ") {
            continue;
        }
        let toks: Vec<&str> = code
            .split_whitespace()
            .map(|t| t.trim_matches(|c| c == '"' || c == '\''))
            .collect();
        let has = |a: &str, b: &str| toks.windows(2).any(|w| w[0] == a && w[1] == b);
        let creates = has("checkout", "-b")
            || has("checkout", "-B")
            || has("switch", "-c")
            || has("switch", "-C")
            || has("pr", "create");
        let bad_push = toks.windows(2).any(|w| w[0] == "git" && w[1] == "push")
            && !toks
                .iter()
                .any(|t| ALLOWED_PUSH.contains(t) || t.starts_with("refs/tags/"));
        if creates || bad_push {
            out.push(i + 1);
        }
    }
    out
}

/// Gate `cargo xtask bot-branches` (E139): workflow CI và `scripts/*.sh` không được tạo nhánh, mở PR
/// hay đẩy lên nhánh ngoài `main`/`approved`/tag — kết quả cho người duyệt đi qua artifact + job summary.
pub fn bot_branches() -> Result<(), String> {
    let root = repo_root();
    let files = git_list(&[
        ".github/workflows/*.yml",
        ".github/workflows/*.yaml",
        "scripts/*.sh",
    ])?;
    let mut bad = Vec::new();
    for path in &files {
        let full = root.join(path);
        if !full.is_file() {
            continue;
        }
        let text = fs::read_to_string(&full)
            .map_err(|e| format!("bot-branches: không đọc được `{path}`: {e}"))?;
        for n in find_bot_branch_ops(&text) {
            bad.push(format!("{path}:{n}"));
        }
    }
    if bad.is_empty() {
        println!(
            "bot-branches: OK ({} tệp — không workflow/script nào tạo nhánh, mở PR hay đẩy ngoài main/approved/tag)",
            files.len()
        );
        Ok(())
    } else {
        let mut msg = String::from(
            "bot-branches (E139/R22): workflow/script tạo nhánh, mở PR hoặc `git push` ngoài main/approved/tag — \
             repo không cho Actions tạo PR nên nhánh thành mồ côi; đưa kết quả qua artifact + job summary:",
        );
        for b in &bad {
            msg.push_str(&format!("\n  {b}"));
        }
        Err(msg)
    }
}

/// E93: trong `cmd`, `echo X=1>>file` là CHUYỂN HƯỚNG handle 1 (`1>>`) — file nhận `X=` rỗng
/// (bước ARM-W5b bị bỏ qua im lặng). Trả số dòng (1-based) có `echo` mà ngay trước `>`/`>>` là
/// một chữ số dính sau ký tự không phải khoảng trắng/chữ số. Viết đúng: `(echo X=1)>>file`.
#[cfg(test)]
fn find_cmd_digit_redirect(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if !line.to_ascii_lowercase().contains("echo ") {
            continue;
        }
        let b = line.as_bytes();
        let hit = (2..b.len()).any(|j| {
            b[j] == b'>'
                && b[j - 1].is_ascii_digit()
                && !b[j - 2].is_ascii_digit()
                && !b[j - 2].is_ascii_whitespace()
                && b[j - 2] != b'('
        });
        if hit {
            out.push(i + 1);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E139 dương: đẩy main/approved/tag, xoá nhánh trên dòng echo, chú thích ⇒ không bắt.
    #[test]
    fn e139_bot_branches_duong_hop_le() {
        let ok = "git push origin HEAD:main\n\
                  git push origin approved\n\
                  git push origin --tags\n\
                  git push origin refs/tags/v1.2.3\n\
                  # git checkout -b perf/x\n\
                  echo \"gh pr create ...\" >> \"$GITHUB_STEP_SUMMARY\"\n\
                  gh run download 1 --name perf-baseline-sync --dir .\n";
        assert!(find_bot_branch_ops(ok).is_empty());
    }

    /// E139 âm: đúng mẫu cũ của perf-baseline-sync bị bắt từng dòng.
    #[test]
    fn e139_bot_branches_am_mau_cu_bi_bat() {
        let old = "branch=\"perf/baseline-auto-$(date -u +%Y%m%dT%H%M%SZ)\"\n\
                   git checkout -b \"$branch\"\n\
                   git add perf/baseline-*.json\n\
                   git push -u origin \"$branch\"\n\
                   gh pr create --title t --base main --head \"$branch\" \\\n\
                   git switch -c feat\n";
        assert_eq!(find_bot_branch_ops(old), vec![2, 4, 5, 6]);
    }

    /// E139 biên: `-B` / `-C` (ép tạo) cũng là tạo nhánh; `git push` không đích là đỏ; chữ "main"
    /// chỉ hợp lệ khi là đích đẩy riêng (không phải một phần tên nhánh).
    #[test]
    fn e139_bot_branches_bien() {
        assert_eq!(find_bot_branch_ops("git checkout -B x\n"), vec![1]);
        assert_eq!(find_bot_branch_ops("git switch -C x\n"), vec![1]);
        assert_eq!(find_bot_branch_ops("git push\n"), vec![1]);
        assert_eq!(
            find_bot_branch_ops("git push origin main-backup\n"),
            vec![1]
        );
        assert!(find_bot_branch_ops("git checkout main\n").is_empty());
    }

    /// E153 P/N/B: workflow chạy cargo phải có CARGO_NET_RETRY ≥ 5 ở env cấp workflow.
    #[test]
    fn e153_cargo_net_retry_cap_workflow() {
        // Dương: env cột 0 có retry 10 (có/không nháy).
        let ok = "name: x
env:
  CARGO_TERM_COLOR: always
  CARGO_NET_RETRY: \"10\"
jobs:
  a:
    steps:
      - run: cargo test
";
        assert!(!cargo_net_retry_missing(ok));
        assert!(!cargo_net_retry_missing(&ok.replace("\"10\"", "5")));
        // Âm: thiếu hẳn; chỉ đặt ở env của JOB (thụt lề) không tính; giá trị quá thấp.
        assert!(cargo_net_retry_missing(
            "name: x
jobs:
  a:
    steps:
      - run: cargo build
"
        ));
        let job_only = "name: x
jobs:
  a:
    env:
      CARGO_NET_RETRY: \"10\"
    steps:
      - run: cargo build
";
        assert!(cargo_net_retry_missing(job_only));
        assert!(cargo_net_retry_missing(&ok.replace("\"10\"", "\"3\"")));
        // Biên: workflow không chạy cargo (chỉ nhắc trong chú thích) ⇒ không đòi; ngưỡng đúng 5 qua.
        assert!(!cargo_net_retry_missing(
            "name: x
# cargo build ở workflow khác
jobs:
  a:
    steps:
      - run: echo hi
"
        ));
        assert!(!cargo_net_retry_missing(&ok.replace("\"10\"", "\"5\"")));
    }

    /// E137/E137-TO: cờ đủ của một lệnh apt-get trong CI (retry + timeout http/https).
    const OK: &str =
        "-o Acquire::Retries=5 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30";

    /// E182: dòng gỡ nguồn MS dùng trong workflow.
    const MS_DROP: &str = "sudo rm -f /etc/apt/sources.list.d/microsoft-prod.list /etc/apt/sources.list.d/microsoft-prod.sources";

    #[test]
    fn e146_fail_helper_phai_export() {
        let bad = "textvn_log_tail() {\n  tail x\n}\nfail() { echo F >&2; textvn_log_tail; exit 1; }\nexport -f fail\n";
        assert_eq!(
            find_unexported_fail_helpers(bad),
            vec!["textvn_log_tail".to_string()]
        );
        let good = bad.replace("export -f fail", "export -f textvn_log_tail fail");
        assert!(find_unexported_fail_helpers(&good).is_empty());
        // `fail` không export ⇒ không cần export helper (gọi trong cùng shell).
        let local = bad.replace("export -f fail\n", "");
        assert!(find_unexported_fail_helpers(&local).is_empty());
        // Lệnh ngoài (echo/exit) không phải hàm cùng tệp ⇒ không báo.
        assert!(
            find_unexported_fail_helpers("fail() { echo x; exit 1; }\nexport -f fail\n").is_empty()
        );
    }

    #[test]
    fn e182_ms_repo_duong_co_go_nguon_qua() {
        let ok = format!(
            "      - run: |\n          {MS_DROP}\n          sudo apt-get {OK} update\n          sudo apt-get {OK} install -y x\n"
        );
        assert!(find_host_update_without_ms_drop(&ok).is_empty());
        // Cùng một dòng lệnh `update && install` vẫn tính là một lần update đã được bảo vệ.
        let chained =
            format!("{MS_DROP}\nsudo apt-get {OK} update && sudo apt-get {OK} install -y x\n");
        assert!(find_host_update_without_ms_drop(&chained).is_empty());
    }

    #[test]
    fn e182_ms_repo_am_thieu_go_nguon_bi_bat() {
        let text = format!(
            "          sudo apt-get {OK} update\n          echo x\n          {MS_DROP}\n          sudo apt-get {OK} install -y x\n          sudo apt-get {OK} update -q\n"
        );
        // Dòng 1: không có gỡ nguồn phía trước; dòng 5: có, cách 2 dòng => qua.
        assert_eq!(find_host_update_without_ms_drop(&text), vec![1]);
        // Chỉ nhắc tên trong chú thích thì không tính là đã gỡ.
        let comment = format!("# rm microsoft-prod\nsudo apt-get {OK} update\n");
        assert_eq!(find_host_update_without_ms_drop(&comment), vec![2]);
    }

    #[test]
    fn e182_ms_repo_bien() {
        // Gỡ nguồn cách đúng 3 dòng: qua; cách 4 dòng: bị bắt.
        let three = format!("{MS_DROP}\na\nb\nsudo apt-get {OK} update\n");
        assert!(find_host_update_without_ms_drop(&three).is_empty());
        let four = format!("{MS_DROP}\na\nb\nc\nsudo apt-get {OK} update\n");
        assert_eq!(find_host_update_without_ms_drop(&four), vec![5]);
        // Không `sudo` (container root), chỉ `install`, hay chú thích: không xét.
        assert!(find_host_update_without_ms_drop(&format!("apt-get {OK} update\n")).is_empty());
        assert!(find_host_update_without_ms_drop(&format!(
            "sudo apt-get {OK} install -y update-notifier\n"
        ))
        .is_empty());
        assert!(find_host_update_without_ms_drop("# sudo apt-get update\n").is_empty());
    }

    #[test]
    fn e137_apt_retry_duong_co_retries_qua() {
        let ok = format!(
            "sudo apt-get {OK} update -q\n\
             apt-get {OK} install -y -qq foo \\\n  bar\n\
             sudo apt-get {OK} update && sudo apt-get {OK} install -y x\n\
             /usr/bin/apt-get -o Acquire::Retries=1 -o Acquire::http::Timeout=1 -o Acquire::https::Timeout=60 install x\n"
        );
        assert!(find_apt_without_retries(&ok).is_empty());
    }

    #[test]
    fn e137_apt_retry_am_thieu_retries_bi_bat() {
        let text = format!(
            "sudo apt-get update\n\
             apt-get install -y -qq --no-install-recommends \\\n\
             sudo apt-get {OK} update && sudo apt-get install -y x\n\
             /usr/bin/apt-get install x\n\
             apt-get -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 update\n"
        );
        assert_eq!(find_apt_without_retries(&text), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn e137_apt_retry_bien() {
        let to = "-o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30";
        // Retries=0 hoặc không phải số = không thử lại.
        assert_eq!(
            find_apt_without_retries(&format!("apt-get -o Acquire::Retries=0 {to} update\n")),
            vec![1]
        );
        assert_eq!(
            find_apt_without_retries(&format!("apt-get -o Acquire::Retries=x {to} update\n")),
            vec![1]
        );
        // Có trích dẫn vẫn đọc được số.
        assert!(find_apt_without_retries(&format!(
            "apt-get -o Acquire::Retries=\"5\" {to} update\n"
        ))
        .is_empty());
        // Chú thích, chữ gợi ý in ra, và lệnh con khác không bị xét.
        assert!(find_apt_without_retries("  # sudo apt-get install foo\n").is_empty());
        assert!(
            find_apt_without_retries("echo \"sudo apt-get install -y cmake\" >&2\n").is_empty()
        );
        assert!(find_apt_without_retries("apt-get clean\napt-get-foo install\n").is_empty());
        // Cờ của lệnh trước không phủ sang lệnh sau `&&`.
        assert_eq!(
            find_apt_without_retries(&format!("apt-get {OK} clean && apt-get update\n")),
            vec![1]
        );
    }

    /// E137-TO âm/biên: thiếu một trong hai timeout, timeout 0 hoặc > 60 s (treo tới hết giờ job) ⇒ đỏ;
    /// 1 s và 60 s là biên hợp lệ.
    #[test]
    fn e137to_apt_timeout_am_bien() {
        let r = "-o Acquire::Retries=5";
        for bad in [
            format!("apt-get {r} -o Acquire::http::Timeout=30 update\n"),
            format!("apt-get {r} -o Acquire::https::Timeout=30 update\n"),
            format!("apt-get {r} -o Acquire::http::Timeout=0 -o Acquire::https::Timeout=30 update\n"),
            format!("apt-get {r} -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=61 update\n"),
            format!("apt-get {r} -o Acquire::http::Timeout=120 -o Acquire::https::Timeout=120 install x\n"),
        ] {
            assert_eq!(find_apt_without_retries(&bad), vec![1], "{bad}");
        }
        for good in [
            format!("apt-get {r} -o Acquire::http::Timeout=1 -o Acquire::https::Timeout=1 update\n"),
            format!("apt-get {r} -o Acquire::https::Timeout=60 -o Acquire::http::Timeout=60 install x\n"),
        ] {
            assert!(find_apt_without_retries(&good).is_empty(), "{good}");
        }
    }

    #[test]
    fn doc_links_bat_ca_dang_target() {
        let t = "xem [a](docs/x.md) và [b](docs/y.md#phan-muc) va [c](#gan-day) va [d]() va [e](https://vt.vn)";
        let links = doc_link_targets(t);
        assert_eq!(
            links,
            vec![
                "docs/x.md",
                "docs/y.md#phan-muc",
                "#gan-day",
                "https://vt.vn"
            ]
        );
        // `]()` (target rỗng) không tính — regex gốc yêu cầu ≥1 ký tự.
        assert!(!links.iter().any(|l| l.is_empty()));
    }

    #[test]
    fn doc_links_yeu_cau_dong_ngoac_va_bo_khoang_trang() {
        assert!(doc_link_targets("[note](see section 2)").is_empty());
        assert!(doc_link_targets("arr[0](x, y)").is_empty());
        assert!(doc_link_targets("[a](unclosed").is_empty());
        assert!(doc_link_targets("[a](foo\u{00A0}bar)").is_empty());
        assert_eq!(
            doc_link_targets("[a](foo [b](bar.md))"),
            vec!["bar.md".to_string()]
        );
    }

    #[test]
    fn private_key_bat_du_phien_ban() {
        for header in ["RSA", "OPENSSH", "EC", ""] {
            let text = format!("-----BEGIN {header} PRIVATE KEY-----\nabc");
            assert!(
                !find_private_key_headers(&text).is_empty(),
                "phải bắt '-----BEGIN {header} PRIVATE KEY-----'"
            );
        }
        assert!(
            !find_private_key_headers("-----BEGIN OPENSSH PRIVATE KEY BLOCK-----\nx").is_empty()
        );
        assert!(find_private_key_headers("-----BEGIN CERTIFICATE-----").is_empty());
        assert!(find_private_key_headers("khong co gi").is_empty());
        let two = "-----BEGIN RSA PRIVATE KEY-----\n-----BEGIN EC PRIVATE KEY-----";
        assert_eq!(find_private_key_headers(two).len(), 2);
    }

    #[test]
    fn github_token_do_dai_30() {
        let tok = format!("ghp_{}1", "a".repeat(30));
        assert_eq!(find_github_tokens(&format!("token = {tok}")).len(), 1);
        assert!(find_github_tokens("ghp_too_short").is_empty());
        let pat = format!("github_pat_{}x", "a".repeat(31));
        assert_eq!(find_github_tokens(&pat).len(), 1);
        assert!(find_github_tokens("github_pat_ngan").is_empty());
        assert_eq!(find_github_tokens(&format!("{tok} {pat}")).len(), 2);
    }

    #[test]
    fn aws_key_ranh_gioi_tu() {
        assert_eq!(find_aws_keys("AKIAABCDEFGHIJKL0123").len(), 1);
        // quá ngắn
        assert!(find_aws_keys("AKIAABCDEFGHIJKL012").is_empty());
        // dính ký tự từ → vi phạm \b
        assert!(find_aws_keys("xAKIAABCDEFGHIJKL0123").is_empty());
        assert!(find_aws_keys("AKIAABCDEFGHIJKL0123z").is_empty());
        // \b hai bên: dấu chấm là non-word
        assert_eq!(find_aws_keys("AKIAABCDEFGHIJKL0123.").len(), 1);
        assert_eq!(find_aws_keys(".AKIAABCDEFGHIJKL0123").len(), 1);
        assert_eq!(
            find_aws_keys("AKIAABCDEFGHIJKL0123 AKIA0123456789ABCDEF").len(),
            2
        );
    }

    #[test]
    fn hooked_word_boundaries() {
        assert!(contains_word(
            "SetWindowsHookEx(13, WH_KEYBOARD, f, h)",
            "WH_KEYBOARD"
        ));
        // WH_KEYBOARD_LL: sau D là '_' → không phải word-boundary "WH_KEYBOARD"
        assert!(!contains_word("WH_KEYBOARD_LL", "WH_KEYBOARD"));
        assert!(!contains_word("MYWH_KEYBOARD", "WH_KEYBOARD"));
        assert!(contains_word("(*ptr).WH_MOUSE)", "WH_MOUSE"));
    }

    #[test]
    fn set_hook_call() {
        assert!(contains_set_hook_call("h = SetWindowsHookEx(13, 1, 2, 3);"));
        assert!(contains_set_hook_call(
            "h = SetWindowsHookExW ( 13, 1, 2, 3);"
        ));
        assert!(!contains_set_hook_call("let s = \"SetWindowsHookExX\";"));
        // \w* ăn ký tự từ sau tên → phải có '(' sau đó
        assert!(!contains_set_hook_call("SetWindowsHookExA"));
        // không gọi hàm — chỉ định nghĩa chuỗi
        assert!(!contains_set_hook_call("// SetWindowsHookExKalice"));
    }

    #[test]
    fn injection_ll_boundary_va_non_utf8() {
        let mut v = Vec::new();
        scan_injection_line(
            "a.rs",
            1,
            "SetWindowsHookExW(id, cb, h, 0) // FAKE_WH_KEYBOARD_LL_2",
            &mut v,
        );
        assert_eq!(v.len(), 1, "FAKE_WH_KEYBOARD_LL_2 không được miễn trừ");
        v.clear();
        scan_injection_line(
            "a.rs",
            2,
            "SetWindowsHookExW(WH_KEYBOARD_LL, cb, h, 0)",
            &mut v,
        );
        assert!(v.is_empty());
        // Byte không hợp lệ UTF-8 kèm CreateRemoteThread vẫn phải bị bắt qua lossy decode.
        let raw = b"// \xff comment\nCreateRemoteThread(h);\n";
        let lossy = String::from_utf8_lossy(raw);
        for (i, ln) in lossy.lines().enumerate() {
            scan_injection_line("b.c", i + 1, ln, &mut v);
        }
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn iss_tabs_bat_ca_non_utf8() {
        let raw = b"; \xff ansi comment\nName: \"{app}\tfoo\"\n";
        assert_eq!(find_tab_lines(raw), vec![2]);
    }

    #[test]
    fn no_python_bat_hoa_thuong_va_shebang() {
        assert!(is_python_path("a.py"));
        assert!(is_python_path("A.PY"));
        assert!(is_python_path("tools/x.pyw"));
        assert!(is_python_path("stubs/a.pyi"));
        assert!(is_python_path("nb/demo.ipynb"));
        assert!(!is_python_path("a.rs"));
        assert!(has_python_shebang(b"#!/usr/bin/env python3\nprint(1)\n"));
        assert!(has_python_shebang(b"#!/usr/bin/env -S python3.12 -u\n"));
        assert!(has_python_shebang(b"#!/usr/bin/python\n"));
        assert!(has_python_shebang(b"#!/usr/bin/env pypy3\n"));
        assert!(!has_python_shebang(b"#![doc = \"no python\"]\n"));
        assert!(!has_python_shebang(b"#!/usr/bin/env bash # no python\n"));
        assert!(!has_python_shebang(b"#!/usr/bin/env bash\necho python\n"));
        assert!(!has_python_shebang(b"#!/usr/bin/env python3\x00bin"));
    }

    #[test]
    fn e93_cmd_digit_redirect_bat_dung_dang_loi() {
        // dạng gây lỗi E93 (ARM-W5b ci-windows, run 46130107118)
        assert_eq!(
            find_cmd_digit_redirect(
                "          echo TEXTVN_TIP_PROBE_MUTATION=1>>\"%GITHUB_ENV%\"\n"
            ),
            vec![1]
        );
        assert_eq!(
            find_cmd_digit_redirect("echo A=x\necho N=2>out.txt\n"),
            vec![2]
        );
        // dạng đúng / không phải echo
        assert!(find_cmd_digit_redirect("(echo X=1)>>\"%GITHUB_ENV%\"\n").is_empty());
        assert!(find_cmd_digit_redirect("echo X=1 >> f\n").is_empty());
        assert!(find_cmd_digit_redirect("echo x >nul 2>&1\n").is_empty());
        assert!(
            find_cmd_digit_redirect("echo TEXTVN_TIP_PROBES=%P%>>\"%GITHUB_ENV%\"\n").is_empty()
        );
        assert!(find_cmd_digit_redirect("cargo run 2>&1 | tee log\n").is_empty());
    }

    #[test]
    fn e93_workflow_khong_co_echo_chuyen_huong_handle_so() {
        // Gate repo: mọi workflow (bước shell: cmd lẫn bash) không được có dạng E93.
        let dir = repo_root().join(".github").join("workflows");
        let mut bad = Vec::new();
        for e in std::fs::read_dir(&dir).expect("đọc .github/workflows") {
            let p = e.expect("entry").path();
            if p.extension().and_then(|x| x.to_str()) != Some("yml") {
                continue;
            }
            let text = std::fs::read_to_string(&p).expect("đọc workflow");
            for n in find_cmd_digit_redirect(&text) {
                bad.push(format!("{}:{n}", p.display()));
            }
        }
        assert!(bad.is_empty(), "E93: echo X=N>>file trong cmd là chuyển hướng handle N — dùng (echo X=N)>>file: {bad:?}");
    }

    #[test]
    fn e195_docker_run_needs_pull_retry() {
        // Dương: docker run trần (có/không thụt lề) bị bắt.
        let bad = "docker run --rm img true\n  x=1\n  docker run --rm \\\n    img bash\n";
        assert_eq!(find_docker_run_without_pull(bad), vec![1, 3]);
        // Âm: có pull-retry trong 3 dòng trước; comment và chữ docker run giữa câu không tính.
        let good = "bash scripts/docker-pull-retry.sh img\ndocker run --rm img\n# docker run x\necho \"docker run\"\n";
        assert!(find_docker_run_without_pull(good).is_empty());
        // Biên: pull cách đúng 3 dòng vẫn được, cách 4 dòng thì không.
        let edge3 = "bash scripts/docker-pull-retry.sh i\na\nb\ndocker run i\n";
        assert!(find_docker_run_without_pull(edge3).is_empty());
        let edge4 = "bash scripts/docker-pull-retry.sh i\na\nb\nc\ndocker run i\n";
        assert_eq!(find_docker_run_without_pull(edge4), vec![5]);
    }

    #[test]
    fn e181_zypper_dnf_need_timeout() {
        let bad = "        zypper --non-interactive install ibus \\\n          dnf install -y ibus\n  sudo dnf install foo\n";
        assert_eq!(find_pkg_without_timeout(bad), vec![1, 2, 3]);
        let good = "  out=\"$(f dnf el8 1)\"\n  tv_pkg zypper --non-interactive install ibus\n  timeout 900 dnf --enablerepo=x install -y a\n  # zypper install x\n  echo \"sudo dnf install -y ibus\"\n  grep -q 'sudo dnf install -y ibus' f\n  zypper) pkgs=(gcc) ;;\n";
        assert!(
            find_pkg_without_timeout(good).is_empty(),
            "{:?}",
            find_pkg_without_timeout(good)
        );
    }

    #[test]
    fn e266_nul_scanner_pnb() {
        // P: phát hiện đúng dòng có byte 0x00 trần (khử trùng 2 byte trên cùng một dòng).
        let sample = b"fn ok() {}\nlet a = ['\0', '\0'];\nlet b = '\\0';\nlet c = '\0';\n";
        assert_eq!(find_nul_lines(sample), vec![2, 4]);
        // N: escape ASCII `\0` hợp lệ không có byte 0x00 thật.
        assert!(find_nul_lines(b"let buf = ['\\0'; 40];\n").is_empty());
        // B: phân loại đường dẫn nhị phân/fuzz corpus vs mã nguồn/văn bản.
        assert!(is_allowed_binary_nul_path("docs/images/bang-emoji.png"));
        assert!(is_allowed_binary_nul_path(
            "adapters/windows-ui/assets/textvn_brand.rgba"
        ));
        assert!(is_allowed_binary_nul_path("fuzz/corpus/ffi_key/key_duocj"));
        assert!(!is_allowed_binary_nul_path(
            "core/src/post/emoji_catalog.rs"
        ));
        assert!(!is_allowed_binary_nul_path("ffi/src/emoji_picker_abi.rs"));
        assert!(!is_allowed_binary_nul_path("scripts/clean-target.ps1"));
    }

    #[test]
    fn e266_repo_text_files_have_no_raw_nul_bytes() {
        let (scanned, bad) = scan_repo_text_nul_bytes(&repo_root()).expect("scan repo NUL bytes");
        assert!(
            scanned > 200,
            "phải quét toàn bộ tệp văn bản trong repo, thực tế: {scanned}"
        );
        assert!(
            bad.is_empty(),
            "E266: tệp mã nguồn/văn bản chứa byte 0x00 trần (dùng '\\0' thay cho NUL thật): {bad:?}"
        );
    }
}
