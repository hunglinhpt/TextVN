// SPDX-License-Identifier: GPL-3.0-or-later
//! Đăng ký và hủy đăng ký TSF TIP (WIN-003 / WIN-010 / P1-1 §8).
//!
//! Quy trình (mỗi bước độc lập — một bước lỗi không chặn bước sau):
//!   1. COM server `...\Software\Classes\CLSID\{CLSID}\InprocServer32` (HKCU, hoặc HKLM
//!      với `--scope machine`) + ACL cho AppContainer đọc DLL.
//!   2. Profile + category qua `ITfInputProcessorProfileMgr::RegisterProfile` /
//!      `ITfCategoryMgr::RegisterCategory` (ghi HKLM). Không có quyền admin → fallback
//!      layout CTF per-user dưới `HKCU\Software\Microsoft\CTF\TIP\{CLSID}` (P1-1 §8).
//!   3. `InstallLayoutOrTip` (input.dll, HKCU) — thêm vào danh sách bàn phím của user.
//!   4. `ActivateProfile(..., TF_IPPMF_FORSESSION)` — dùng được ngay.
//!
//! Tham khảo: `spikes/tsf-min/src/register.rs` + `docs/specs/tsf-registration-spike.md`.

use std::path::{Path, PathBuf};

// ─── CLSID / Profile strings (text-only; dùng được trên cả non-Windows cho tests) ──────────────

/// CLSID của TextVN TIP — khớp với `adapters/windows-tsf/src/guids.rs`.
#[cfg_attr(not(windows), allow(dead_code))] // non-Windows: chỉ test dùng (bin không gọi)
pub const CLSID_STR: &str = "{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}";
/// CLSID không ngoặc nhọn — dựng value name cho modern language list.
#[cfg_attr(not(windows), allow(dead_code))]
const CLSID_INNER: &str = "6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8";
/// Profile GUID của TextVN TIP.
#[cfg_attr(not(windows), allow(dead_code))]
pub const PROFILE_STR: &str = "{C4A91F52-77B3-4E19-8A6D-2F8C0B6E5A13}";
/// Profile GUID không ngoặc nhọn — dựng value name cho modern language list.
#[cfg_attr(not(windows), allow(dead_code))]
const PROFILE_INNER: &str = "C4A91F52-77B3-4E19-8A6D-2F8C0B6E5A13";

#[cfg_attr(not(windows), allow(dead_code))]
pub const LANGID_VI: u16 = 0x042A; // vi-VN
#[cfg_attr(not(windows), allow(dead_code))]
pub const LANGID_EN: u16 = 0x0409; // en-US

/// Ngôn ngữ đăng ký TextVN. Cả en-US: Windows tiếng Anh (phần lớn máy) dùng được TextVN
/// ngay sau khi cài; chỉ vi-VN thì app mới mở vẫn chạy bàn phím US (test gõ thật trên
/// Windows). Nằm cạnh bàn phím US nghĩa là phím tắt đổi bố cục Ctrl + Shift của Windows
/// nhảy qua lại giữa hai bàn phím — "Dành Ctrl + Shift cho TextVN" (`tray/src/hotkey.rs`).
#[cfg_attr(not(windows), allow(dead_code))]
pub const REGISTER_LANGS: [(&str, u16); 2] = [("VI", LANGID_VI), ("EN", LANGID_EN)];

/// E262 (#533): HKL bàn phím Mỹ (US QWERTY) truyền làm `hklsubstitute` khi đăng ký hồ sơ
/// `vi-VN` (`0x042A`). Nếu để `HKL::default()` (`0`), Windows gắn bố cục tiếng Việt cũ
/// `0x042A042A` (`KBDVNTC.DLL`), khiến hàng phím số `0-9` ra `ăâêồđ` và `=` ra `₫`.
#[cfg_attr(not(windows), allow(dead_code))]
pub const HKL_SUBSTITUTE_US: u32 = 0x0409_0409;
/// E262 (#533): HKL tổ hợp ngôn ngữ Việt (`0x042A`) + bố cục vật lý Mỹ (`0x0409`).
#[cfg_attr(not(windows), allow(dead_code))]
pub const HKL_US_ON_VI: u32 = 0x0409_042A;
/// Tên giá trị registry lưu bố cục thay thế trong `LanguageProfile\0x0000042a\{PROFILE}`.
#[cfg_attr(not(windows), allow(dead_code))]
pub const CTF_SUBSTITUTE_LAYOUT_VALUE: &str = "SubstituteLayout";
/// Giá trị `SubstituteLayout` (KLID US) cho đường fallback per-user HKCU.
#[cfg_attr(not(windows), allow(dead_code))]
pub const CTF_SUBSTITUTE_LAYOUT_US: &str = "0x00000409";

/// E262 (#533): kiểm tra `KeyboardLayout` dưới `HKCU\Software\Microsoft\CTF\Assemblies\0x0000042a\{34745C63-...}`
/// có đang kẹt bố cục `0x042A` (`KBDVNTC.DLL`) trên hồ sơ TextVN (hoặc chưa gắn TIP khác) không.
/// Tuyệt đối không đụng tới assembly thuộc TIP của bên thứ ba.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub fn assembly_kbd_needs_us_sync(default_clsid: Option<&str>, kbd_layout: Option<u32>) -> bool {
    let owned_or_empty = match default_clsid.map(str::trim) {
        None | Some("") => true,
        Some(v) => v.to_ascii_uppercase().contains(CLSID_INNER),
    };
    let is_vn_layout = kbd_layout.is_some_and(|v| ((v >> 16) & 0xFFFF) == u32::from(LANGID_VI));
    owned_or_empty && is_vn_layout
}

/// E262 (#533): `hklsubstitute` theo ngôn ngữ profile (`vi-VN` → US `0x04090409`, `en-US` → `0`).
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub const fn substitute_hkl_raw_for_lang(lang: u16) -> u32 {
    if lang == LANGID_VI {
        HKL_SUBSTITUTE_US
    } else {
        0
    }
}

/// E262 (#533): kiểm tra `HKL` trả về từ `GetSubstituteKeyboardLayout` có trỏ về US (`0x0409`) không.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub const fn substitute_hkl_is_us(hkl_raw: usize) -> bool {
    (hkl_raw & 0xFFFF) == LANGID_EN as usize
}

/// E262 (#533): kiểm tra chuỗi/giá trị hex `SubstituteLayout` (`0x00000409`, `00000409`, `0x04090409`)
/// có trỏ về bố cục US (`0x0409`) không.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub fn substitute_layout_str_is_us(raw: &str) -> bool {
    let hex = raw.trim().trim_start_matches("0x").trim_start_matches("0X");
    !hex.is_empty()
        && u32::from_str_radix(hex, 16).is_ok_and(|v| (v & 0xFFFF) == u32::from(LANGID_EN))
}

/// E262 (#533): KLID bàn phím tiếng Việt cổ của Windows (`KBDVNTC.DLL`, hàng số ra `ăâêồđ`).
#[cfg_attr(not(windows), allow(dead_code))]
pub const KLID_VN: &str = "0000042a";
/// E262 (#533): value bàn phím tiếng Việt cổ trong `User Profile\<tag>`.
#[cfg_attr(not(windows), allow(dead_code))]
pub const VN_KEYBOARD_PROFILE_VALUE: &str = "042A:0000042A";
/// E262 (#533): `HKL` của bàn phím tiếng Việt cổ đang nạp trong phiên.
#[cfg_attr(not(windows), allow(dead_code))]
pub const HKL_VN: usize = 0x042A_042A;

/// E262 (#533): mục `Preload` (KLID) trỏ tới bàn phím tiếng Việt cổ sau khi áp `Substitutes`.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub fn preload_resolves_to_vn(klid: &str, substitutes: &[(String, String)]) -> bool {
    let klid = klid.trim();
    substitutes
        .iter()
        .find(|(from, _)| from.trim().eq_ignore_ascii_case(klid))
        .map_or(klid, |(_, to)| to.trim())
        .eq_ignore_ascii_case(KLID_VN)
}

/// E262 (#533): tách `Preload` thành (mục giữ lại, mục sót cần bỏ). Mục sót là KLID ảo
/// `dNNN042a` mà `Substitutes` trỏ về `0000042a`: Windows tạo ra khi tự gắn bàn phím tiếng Việt
/// lúc bàn phím cuối của `vi` bị gỡ. KLID thật `0000042a` không đụng tới. Không bao giờ để
/// `Preload` rỗng: nếu bỏ hết thì giữ nguyên.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub fn split_stale_vn_preload(
    preload: &[String],
    substitutes: &[(String, String)],
) -> (Vec<String>, Vec<String>) {
    let (stale, kept): (Vec<String>, Vec<String>) = preload.iter().cloned().partition(|klid| {
        let k = klid.trim().to_ascii_lowercase();
        k.len() == 8
            && k.starts_with('d')
            && k.ends_with("042a")
            && preload_resolves_to_vn(&k, substitutes)
    });
    if kept.is_empty() {
        (preload.to_vec(), Vec::new())
    } else {
        (kept, stale)
    }
}

/// E262 (#533): bàn phím tiếng Việt cổ là lựa chọn của người dùng khi `vi` đã có trong danh sách
/// ngôn ngữ TRƯỚC lần đăng ký này và danh sách ngôn ngữ đang liệt kê bàn phím đó.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub const fn vn_keyboard_is_user_choice(vi_listed_before: bool, keyboard_listed_now: bool) -> bool {
    vi_listed_before && keyboard_listed_now
}

/// E262 (#533): danh sách `Languages` có tiếng Việt (`vi`, `vi-VN`) không.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub fn languages_have_vietnamese(languages: &[String]) -> bool {
    languages.iter().any(|l| {
        let l = l.trim().to_ascii_lowercase();
        l == "vi" || l.starts_with("vi-")
    })
}

// ─── Helpers (cross-platform phần text) ──────────────────────────────────────────────────────────

/// `HKCU\Software\Classes\CLSID\{CLSID}` — registry key đăng ký COM per-user.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn clsid_registry_key() -> String {
    format!(r"HKCU\Software\Classes\CLSID\{CLSID_STR}")
}

/// Format spec `InstallLayoutOrTip`: `"0x{lang:04X}:{CLSID}{Profile}"`.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn layout_spec(lang: u16) -> String {
    format!("0x{lang:04X}:{CLSID_STR}{PROFILE_STR}")
}

/// Machine ID `IMAGE_FILE_MACHINE_ARM64` trả về từ `IsWow64Process2` trên Windows ARM64.
#[cfg_attr(not(windows), allow(dead_code))]
pub const IMAGE_FILE_MACHINE_ARM64: u16 = 0xAA64;

/// Kiểm tra mã máy gốc (`native_machine` từ `IsWow64Process2`) có phải ARM64 không.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub const fn is_arm64_native_machine(native_machine: u16) -> bool {
    native_machine == IMAGE_FILE_MACHINE_ARM64
}

/// Kiểm tra máy chủ hiện tại có phải Windows ARM64 không.
///
/// Trên Windows gọi `IsWow64Process2` qua `LoadLibraryExW`/`GetProcAddress` (nạp động E65
/// để giữ tương thích Windows 10 1507/1607); trên nền tảng khác trả về `false`.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub fn host_is_arm64() -> bool {
    #[cfg(windows)]
    {
        win_impl::is_arm64_host()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Chọn đường dẫn `InprocServer32` DLL trong `dir` theo kiến trúc máy chủ.
///
/// Trên Windows ARM64 (`is_arm64_host = true`), ưu tiên forwarder ARM64X `textvn-tsf.dll`
/// (P0-5 §6.2) rồi mới fallback sang `textvn-tsf-arm64.dll` và `textvn_win_tsf.dll`.
/// Trên x64/x86 giữ nguyên ưu tiên `textvn-tsf.dll` rồi `textvn_win_tsf.dll`.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn select_inproc_dll_in_dir(dir: &Path, is_arm64_host: bool) -> Result<PathBuf, String> {
    let candidates: &[&str] = if is_arm64_host {
        &[
            "textvn-tsf.dll",
            "textvn-tsf-arm64.dll",
            "textvn_win_tsf.dll",
        ]
    } else {
        &["textvn-tsf.dll", "textvn_win_tsf.dll"]
    };

    for name in candidates {
        let candidate = dir.join(name);
        if candidate.exists() {
            return Ok(candidate);
        }
    }

    Err(format!(
        "Không tìm thấy textvn-tsf.dll (hoặc textvn_win_tsf.dll) trong {}\n\
         Dùng --dll <path> để chỉ định thủ công hoặc chạy `cargo build` trước.",
        dir.display()
    ))
}

/// Danh sách các DLL cần cấp quyền AppContainer read / kiểm tra thư mục machine scope.
///
/// Luôn bao gồm `inproc_dll` và bổ sung các companion DLL cùng thư mục (trên ARM64 gồm
/// đủ tối đa 4 DLL: `textvn-tsf.dll`, `textvn-tsf-arm64.dll`, `textvn-tsf-x64.dll`,
/// `textvn-tsf-x86.dll`; trên x64 chỉ thêm `textvn-tsf-x86.dll`), không trùng lặp.
#[cfg_attr(not(windows), allow(dead_code))]
#[must_use]
pub fn companion_dlls_for_acl(inproc_dll: &Path, is_arm64_host: bool) -> Vec<PathBuf> {
    let mut out = vec![inproc_dll.to_path_buf()];
    let Some(dir) = inproc_dll.parent() else {
        return out;
    };
    let inproc_name = inproc_dll.file_name();
    let names: &[&str] = if is_arm64_host {
        &[
            "textvn-tsf.dll",
            "textvn-tsf-arm64.dll",
            "textvn-tsf-x64.dll",
            "textvn-tsf-x86.dll",
        ]
    } else {
        &["textvn-tsf-x86.dll"]
    };
    for name in names {
        let candidate = dir.join(name);
        if candidate.is_file()
            && candidate != inproc_dll
            && inproc_name != Some(std::ffi::OsStr::new(name))
        {
            out.push(candidate);
        }
    }
    out
}

/// Tìm đường dẫn DLL `textvn-tsf.dll` (hoặc `textvn_win_tsf.dll`).
///
/// Ưu tiên:
/// 1. `custom` nếu được cung cấp và file tồn tại.
/// 2. Cùng thư mục với `textvn.exe` (cạnh CLI binary; ARM64 ưu tiên forwarder `textvn-tsf.dll`).
/// 3. Lỗi nếu không tìm thấy.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn resolve_dll_path(custom: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(p) = custom {
        if p.exists() {
            return Ok(p.to_path_buf());
        }
        return Err(format!("DLL không tồn tại: {}", p.display()));
    }

    // Thư mục chứa binary hiện tại
    let mut dir =
        std::env::current_exe().map_err(|e| format!("Không xác định được current_exe: {e}"))?;
    dir.pop();

    select_inproc_dll_in_dir(&dir, host_is_arm64())
}

// ─── Ghi log ra console + file ───────────────────────────────────────────────────────────────────

#[cfg_attr(not(windows), allow(dead_code))]
fn say(msg: &str) {
    println!("{msg}");
    // Ghi log vào %LOCALAPPDATA%\TextVN\logs\register.log (output khi elevated bị ẩn console)
    if let Some(base) = std::env::var_os("LOCALAPPDATA") {
        if let Some(file) = prepare_log_file(Path::new(&base)) {
            append_log_line(&file, &format!("[pid={}] {msg}", std::process::id()));
        }
    }
}

/// Giới hạn `register.log`: vượt ngưỡng thì xoay sang `register.log.1` (R2-21 —
/// trước đây log append vô hạn qua mọi lần chạy).
#[cfg_attr(not(windows), allow(dead_code))]
const LOG_ROTATE_BYTES: u64 = 1024 * 1024;

/// Chuẩn bị `<base>\TextVN\logs\register.log` cho CLI có thể đang chạy ELEVATED
/// (đăng ký phạm vi máy, bộ cài) trong thư mục người dùng ghi được (CWE-59).
///
/// R2-21: kiểm tra reparse point TRƯỚC khi tạo bất cứ thứ gì — bản cũ gọi
/// `create_dir_all` trước nên junction ở `%LOCALAPPDATA%\TextVN` khiến tiến trình
/// elevated tạo `logs` ở vị trí bị điều hướng rồi mới từ chối. Mỗi cấp được tạo
/// bằng `create_dir` (không đi theo link khi đã tồn tại) và kiểm tra lại ngay sau.
/// `None` = bỏ ghi log file (stdout vẫn có).
#[cfg_attr(not(windows), allow(dead_code))]
fn prepare_log_file(base: &Path) -> Option<PathBuf> {
    let app = base.join("TextVN");
    let dir = app.join("logs");
    for level in [&app, &dir] {
        if is_reparse_link(level) {
            return None;
        }
        match std::fs::create_dir(level) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return None,
        }
        if is_reparse_link(level) || !level.is_dir() {
            return None;
        }
    }
    let file = dir.join("register.log");
    if is_reparse_link(&file) {
        return None;
    }
    rotate_log_if_larger(&file, LOG_ROTATE_BYTES);
    Some(file)
}

/// Xoay `file` → `file.1` khi lớn hơn `max_bytes` (best-effort; lỗi thì giữ nguyên).
#[cfg_attr(not(windows), allow(dead_code))]
fn rotate_log_if_larger(file: &Path, max_bytes: u64) {
    let Ok(meta) = std::fs::symlink_metadata(file) else {
        return;
    };
    if !meta.is_file() || meta.len() <= max_bytes {
        return;
    }
    let mut rotated = file.as_os_str().to_owned();
    rotated.push(".1");
    let _ = std::fs::rename(file, PathBuf::from(rotated));
}

/// Append một dòng; trên Windows mở bằng `FILE_FLAG_OPEN_REPARSE_POINT` và từ chối
/// ghi nếu handle là reparse point (link được cài vào giữa kiểm tra và mở).
#[cfg_attr(not(windows), allow(dead_code))]
fn append_log_line(file: &Path, line: &str) {
    use std::io::Write;
    let mut opts = std::fs::OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        opts.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let Ok(mut f) = opts.open(file) else {
        return;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        match f.metadata() {
            Ok(m) if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 => {}
            _ => return,
        }
    }
    let _ = writeln!(f, "{line}");
}

/// Symlink hoặc junction (Windows: reparse point "name surrogate") — không đi theo link.
fn is_reparse_link(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
}

// ─── Kiểm tra vị trí DLL / quyền sở hữu đăng ký (thuần — test được mọi OS) ─────────────────────────

/// Chuẩn hoá đường dẫn Windows để so tiền tố: bỏ ngoặc kép, `/` → `\`, bỏ tiền tố
/// `\\?\`, bỏ `\` cuối, chữ thường.
#[cfg_attr(not(windows), allow(dead_code))]
fn normalize_win_path(p: &str) -> String {
    let p = p.trim().trim_matches('"').replace('/', "\\");
    let p = p.strip_prefix(r"\\?\").unwrap_or(&p);
    p.trim_end_matches('\\').to_lowercase()
}

/// `path` nằm **dưới** `root` theo ranh giới thư mục (không phải "chứa chuỗi").
#[cfg_attr(not(windows), allow(dead_code))]
pub fn path_is_under(path: &str, root: &str) -> bool {
    let p = normalize_win_path(path);
    let r = normalize_win_path(root);
    !r.is_empty() && p.len() > r.len() && p.starts_with(&r) && p.as_bytes()[r.len()] == b'\\'
}

/// R2-03/R2-15: đăng ký **phạm vi máy** (HKLM — mọi tài khoản, cả tiến trình
/// elevated, nạp DLL này) chỉ được phép khi DLL đã canonicalize nằm dưới Program
/// Files (known folder, chỉ admin ghi được) và KHÔNG dưới `WindowsApps` (đường dẫn
/// package đổi theo version, bị xoá sau mỗi lần Store cập nhật).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn machine_scope_dll_allowed(canonical_dll: &str, program_files_roots: &[String]) -> bool {
    !normalize_win_path(canonical_dll).contains(r"\windowsapps\")
        && program_files_roots
            .iter()
            .any(|root| path_is_under(canonical_dll, root))
}

/// Bỏ tiền tố verbatim `\\?\` của `canonicalize` (ghi registry dạng `C:\...` như
/// mọi đường dẫn InprocServer32 khác). `\\?\UNC\srv\share` → `\\srv\share`.
#[cfg_attr(not(windows), allow(dead_code))]
fn strip_verbatim_prefix(p: &str) -> String {
    if let Some(rest) = p.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else {
        p.strip_prefix(r"\\?\").unwrap_or(p).to_string()
    }
}

/// R2-30: `unregister --if-owned-by <dir>` chỉ gỡ khi đăng ký TIP hiện tại thuộc
/// về `<dir>`: không có đăng ký, hoặc DLL đăng ký không còn tồn tại (mồ côi), hoặc
/// DLL nằm dưới `<dir>`. Đăng ký đang trỏ một bản TextVN KHÁC (bản cài, Store) thì
/// giữ nguyên — gỡ thư mục portable cũ không được tắt bộ gõ của bản đang dùng.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn registration_owned_by_dir(
    server: Option<&str>,
    server_exists: bool,
    dirs: &[String],
) -> bool {
    match server {
        None => true,
        Some(_) if !server_exists => true,
        Some(path) => dirs.iter().any(|d| path_is_under(path, d)),
    }
}

// ─── E184: bản chép phạm vi máy của portable (Program Files) ───────────────────────

/// Tên thư mục dưới Program Files chứa bản chép DLL TSF của bản portable/cài riêng tài
/// khoản (E184). Windows chỉ nạp TIP đăng ký phạm vi máy (HKLM), còn HKLM không được trỏ
/// vào thư mục người dùng ghi được (SEC-02, R2-03) — nên khi người dùng ĐỒNG Ý UAC, CLI
/// elevated chép DLL vào đây (thư mục kế thừa ACL Program Files: chỉ admin ghi được) rồi
/// đăng ký phạm vi máy trỏ vào bản chép.
pub const PORTABLE_TSF_COPY_DIR: &str = "TextVN-PortableTSF";

/// `<Program Files>\TextVN-PortableTSF`.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn portable_copy_root(program_files: &str) -> PathBuf {
    Path::new(program_files.trim_end_matches('\\')).join(PORTABLE_TSF_COPY_DIR)
}

/// `<Program Files>\TextVN-PortableTSF\<version>` — mỗi phiên bản một thư mục để bản
/// đang bị app nạp (khoá file) không chặn việc chép bản mới.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn portable_copy_dir(program_files: &str, version: &str) -> PathBuf {
    portable_copy_root(program_files).join(version)
}

/// `path` nằm dưới `<một Program Files>\TextVN-PortableTSF\`.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn is_portable_copy_path(path: &str, program_files_roots: &[String]) -> bool {
    program_files_roots
        .iter()
        .any(|root| path_is_under(path, &portable_copy_root(root).to_string_lossy()))
}

/// `dir` CHÍNH LÀ `<một Program Files>\TextVN-PortableTSF` (gốc bản chép — dùng cho
/// `unregister --scope machine --if-owned-by <gốc>` của `uninstall.ps1` portable).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn is_portable_copy_root(dir: &str, program_files_roots: &[String]) -> bool {
    let d = normalize_win_path(dir);
    !d.is_empty()
        && program_files_roots
            .iter()
            .any(|root| normalize_win_path(&portable_copy_root(root).to_string_lossy()) == d)
}

// ─── R2-100: ngôn ngữ do chính TextVN thêm vào danh sách của user ─────────────────

/// Tag trong `HKCU\Control Panel\International\User Profile` ứng với hai LANGID TextVN
/// đăng ký (0x042A, 0x0409).
#[cfg_attr(not(windows), allow(dead_code))]
pub const PROFILE_LANGUAGE_TAGS: [&str; 2] = ["vi", "en-US"];

/// Marker `%APPDATA%\TextVN\languages_added`: mỗi dòng một tag ngôn ngữ mà `register`
/// đã THÊM vào danh sách ngôn ngữ của user (trước đó không có). `InstallLayoutOrTip`
/// tự thêm ngôn ngữ khi gắn bàn phím cho ngôn ngữ chưa có, còn gỡ TIP chỉ bỏ bàn phím —
/// máy chỉ có tiếng Anh cài rồi gỡ TextVN từng còn sót "Tiếng Việt" (Windows tự gắn
/// bàn phím mặc định vào) trong Settings › Language.
#[cfg_attr(not(windows), allow(dead_code))]
pub const LANGUAGES_ADDED_MARKER: &str = "languages_added";

/// Tag trong `tags` mà danh sách ngôn ngữ `before` (value `Languages`) chưa có.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn languages_missing(before: &[String], tags: &[&str]) -> Vec<String> {
    tags.iter()
        .filter(|t| !before.iter().any(|b| b.trim().eq_ignore_ascii_case(t)))
        .map(|t| t.to_string())
        .collect()
}

/// Value trong `User Profile\<tag>` là một bàn phím/TIP (`042A:{…}{…}`, `0409:00000409`),
/// không phải `CachedLanguageName` hay value khác.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn is_input_method_value(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() > 5 && b[4] == b':' && b[..4].iter().all(u8::is_ascii_hexdigit)
}

/// Ngôn ngữ TextVN đã thêm được gỡ hẳn khi, NGAY TRƯỚC lúc gỡ TIP, nó không có bàn phím
/// nào khác ngoài TextVN (`textvn_value`). Bàn phím Windows tự gắn vào trong lúc gỡ
/// (bỏ bàn phím cuối của một ngôn ngữ) không phải lựa chọn của người dùng.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn added_language_removable(values_before_unregister: &[String], textvn_value: &str) -> bool {
    !values_before_unregister
        .iter()
        .any(|v| is_input_method_value(v) && !v.eq_ignore_ascii_case(textvn_value))
}

/// Danh sách `Languages` bỏ `tag` (giữ thứ tự). Không bao giờ trả danh sách rỗng —
/// bỏ ngôn ngữ cuối cùng thì giữ nguyên.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn languages_without(list: &[String], tag: &str) -> Vec<String> {
    let out: Vec<String> = list
        .iter()
        .filter(|l| !l.trim().eq_ignore_ascii_case(tag))
        .cloned()
        .collect();
    if out.is_empty() {
        list.to_vec()
    } else {
        out
    }
}

/// Đọc marker: chỉ nhận tag TextVN quản lý (file người dùng sửa được), bỏ trùng.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_languages_marker(content: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in content.lines().map(str::trim) {
        if let Some(tag) = PROFILE_LANGUAGE_TAGS
            .iter()
            .find(|t| t.eq_ignore_ascii_case(line))
        {
            if !out.iter().any(|o| o == tag) {
                out.push(tag.to_string());
            }
        }
    }
    out
}

// ─── Layout registry TSF (text-only — test được mọi OS) ───────────────────────────────────────────

/// `GUID_TFCAT_TIP_KEYBOARD` — TIP bàn phím.
#[cfg_attr(not(windows), allow(dead_code))]
pub const CAT_TIP_KEYBOARD: &str = "{34745C63-B2F0-4784-8B67-5E12C8701A31}";
/// `GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT` — cho phép TIP nạp trong app immersive/AppContainer
/// (ô tìm kiếm Start, Settings, app Store). Thiếu category này = không gõ được ở đó.
#[cfg_attr(not(windows), allow(dead_code))]
pub const CAT_IMMERSIVE: &str = "{13A016DF-560B-46CD-947A-4C3AF1E0E35D}";
/// `GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT` — hiện trong input indicator của taskbar (Win8+).
#[cfg_attr(not(windows), allow(dead_code))]
pub const CAT_SYSTRAY: &str = "{25504FB4-7BAB-4BC1-9C69-CF81890F0EF5}";
/// `GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER` — cho phép TIP cung cấp thuộc tính hiển thị (tắt gạch chân).
/// Phải khớp `windows::Win32::UI::TextServices::GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER`
/// (đã từng ghi sai `{2464BEB0-…}` — fallback per-user đăng ký category rác,
/// provider không bao giờ được TSF nhận diện).
#[cfg_attr(not(windows), allow(dead_code))]
pub const CAT_DISPLAY_ATTRIBUTE_PROVIDER: &str = "{046B8C80-1647-40F7-9B21-B93B81AABC1B}";

/// Khóa TIP của CTF, tương đối với HKLM\SOFTWARE hoặc HKCU\Software.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn ctf_tip_key() -> String {
    format!(r"Software\Microsoft\CTF\TIP\{CLSID_STR}")
}

/// `...\LanguageProfile\0x0000042a\{PROFILE}` — nơi chứa Description/IconFile/Enable.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn ctf_profile_key(lang: u16) -> String {
    format!(
        r"{}\LanguageProfile\0x{:08x}\{PROFILE_STR}",
        ctf_tip_key(),
        u32::from(lang)
    )
}

/// Cặp khóa category CTF (`Category\Category\{cat}\{clsid}` + `Category\Item\{clsid}\{cat}`).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn ctf_category_keys(cat: &str) -> [String; 2] {
    let tip = ctf_tip_key();
    [
        format!(r"{tip}\Category\Category\{cat}\{CLSID_STR}"),
        format!(r"{tip}\Category\Item\{CLSID_STR}\{cat}"),
    ]
}

/// R2-104: key TIP của TextVN trong hive một user ĐANG NẠP, đường dẫn TƯƠNG ĐỐI
/// `HKEY_USERS`. Không bao giờ có `\` đầu — Registry API trả ERROR_BAD_PATHNAME
/// (161) cho subkey bắt đầu bằng `\` (bản A13 đầu tiên dựng `\<sid>\…` nên chưa
/// từng xoá được gì). `Software\Classes` của hive đang nạp là liên kết tới
/// `<sid>_Classes` (UsrClass.dat) — nơi thật của COM per-user.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn user_hive_tip_keys(sid: &str) -> [String; 4] {
    [
        format!(r"{sid}\Software\Classes\CLSID\{CLSID_STR}"),
        format!(r"{sid}\Software\Classes\WOW6432Node\CLSID\{CLSID_STR}"),
        format!(r"{sid}\{}", ctf_tip_key()),
        format!(r"{sid}\Software\WOW6432Node\Microsoft\CTF\TIP\{CLSID_STR}"),
    ]
}

/// R2-104: `Control Panel\International\User Profile` của hive user (tương đối HKU).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn user_hive_profile_key(sid: &str) -> String {
    format!(r"{sid}\Control Panel\International\User Profile")
}

/// Lệnh RunOnce xoá một file/thư mục còn bị khoá khi gỡ (fallback của `schedule-delete`
/// lúc không có quyền ghi PendingFileRenameOperations). R2-115: Windows khuyến nghị lệnh
/// RunOnce ≤ 260 ký tự (R2-94, `uninstall.ps1` cùng luật) — dài hơn → `None`, caller báo
/// "không hẹn được" thay vì "đã hẹn xoá". `rmdir` không `/s`: chỉ xoá thư mục rỗng.
/// E179: từ chối đường dẫn rỗng hoặc chứa ký tự đặc biệt `cmd.exe` (`"`, `%`, `&`, `|`, `<`, `>`, `^`, `\r`, `\n`, `\0`).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn runonce_cleanup_command(path: &str, is_dir: bool) -> Option<String> {
    if path.is_empty()
        || path.chars().any(|c| {
            matches!(
                c,
                '"' | '%' | '&' | '|' | '<' | '>' | '^' | '\r' | '\n' | '\0'
            )
        })
    {
        return None;
    }
    let cmd = if is_dir {
        format!("cmd.exe /c rmdir \"{path}\"")
    } else {
        format!("cmd.exe /c del /f /q \"{path}\"")
    };
    (cmd.encode_utf16().count() <= 260).then_some(cmd)
}

/// E177: có cần gọi `ActivateProfile` không — bỏ qua chỉ khi TextVN đang active VÀ khớp `--lang` yêu cầu (nếu có).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn active_profile_satisfies(active_lang: Option<u16>, preferred: Option<u16>) -> bool {
    match (active_lang, preferred) {
        (Some(cur), Some(want)) => cur == want,
        (Some(_), None) => true,
        (None, _) => false,
    }
}

/// E177: thứ tự ngôn ngữ dự phòng cho `ActivateLanguageProfile` — ưu tiên `--lang` nếu truyền.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn fallback_lang_order(preferred: Option<u16>) -> [u16; 2] {
    if preferred == Some(LANGID_EN) {
        [LANGID_EN, LANGID_VI]
    } else {
        [LANGID_VI, LANGID_EN]
    }
}

/// E65: trên Windows 11 Enterprise 23H2 không có gói ngôn ngữ `vi-VN` hoặc
/// bị policy giới hạn `ILOT_DEFPROFILE`, chỉ cần một trong hai layout VI hoặc EN
/// được `InstallLayoutOrTip` chấp nhận là đã đủ để tiếp tục hoàn tất đăng ký.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn layout_install_accepted(vi_ok: bool, en_ok: bool) -> bool {
    vi_ok || en_ok
}

/// E66: bản portable / per-user (`!is_machine_scope`) khi không dùng chung bản
/// cài máy (`!activate_machine_for_user`) và API TSF không ghi được HKLM thì
/// LUÔN phải ghi fallback `HKCU\Software\Microsoft\CTF\TIP` — không bỏ qua chỉ
/// vì HKLM còn metadata từ một bản cài khác/cũ trên máy Win10/11 Enterprise.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn should_write_hkcu_ctf_fallback(
    is_machine_scope: bool,
    activate_machine_for_user: bool,
    api_profiles_ok: bool,
) -> bool {
    !is_machine_scope && !activate_machine_for_user && !api_profiles_ok
}

/// E184: dòng log giải thích khi bản đăng ký cho tài khoản không có quyền quản trị (khay đọc dòng này
/// trong `register.log` để chọn lời khuyên).
#[cfg_attr(not(windows), allow(dead_code))]
pub const NEEDS_MACHINE_REGISTRATION_MSG: &str = "  TSF CHƯA DÙNG ĐƯỢC CHO TÀI KHOẢN NÀY (E184): Windows chỉ nhận bộ gõ TSF đăng ký cho cả máy (HKLM), việc này cần quyền quản trị. TextVN tự xử lý: tài khoản có quyền quản trị được hỏi UAC một lần để chép bộ gõ vào Program Files; tài khoản thường gõ bằng chế độ tương thích (hook bàn phím, textvn-hook.exe).";

/// E184: Windows chỉ nạp TIP có profile ở `HKLM\SOFTWARE\Microsoft\CTF\TIP` — ba bước đăng ký
/// TSF (COM, profile, category) đều ghi HKLM nên cần quyền quản trị MỘT lần. Cây
/// `HKCU\Software\Microsoft\CTF\TIP` chỉ là cài đặt riêng của người dùng (bật/tắt profile), không
/// thay được đăng ký máy: bản portable chạy bằng tài khoản thường có `InstallLayoutOrTip` OK nhưng
/// mọi `ActivateProfile` trả `0x80004005` (tái hiện trên Windows của CI với tài khoản thường, log khớp
/// báo cáo người dùng 2026-12-12). Đúng khi đăng ký phạm vi tài khoản, API không ghi được HKLM và HKLM
/// chưa có profile TextVN (từ bộ cài máy hay lần đăng ký có quyền trước đó).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn tsf_needs_machine_registration(
    is_machine_scope: bool,
    api_profiles_ok: bool,
    hklm_profile_present: bool,
) -> bool {
    !is_machine_scope && !api_profiles_ok && !hklm_profile_present
}

/// Hive của LocalSystem/LocalService/NetworkService — không có người dùng gõ phím.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn is_service_profile_sid(sid: &str) -> bool {
    matches!(sid, "S-1-5-18" | "S-1-5-19" | "S-1-5-20")
}

// ─── Windows-only COM/TSF impl ────────────────────────────────────────────────────────────────────

#[cfg(windows)]
mod win_impl {
    use super::*;

    use windows::core::*;
    use windows::Win32::Foundation::FreeLibrary;
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::Authorization::*;
    use windows::Win32::Security::{
        ACL, DACL_SECURITY_INFORMATION, NO_INHERITANCE, PSECURITY_DESCRIPTOR, PSID,
    };
    use windows::Win32::System::Com::*;
    use windows::Win32::System::LibraryLoader::{
        GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32,
    };
    use windows::Win32::System::Registry::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyboardLayoutList, UnloadKeyboardLayout, HKL,
    };
    use windows::Win32::UI::TextServices::*;

    // Freeze GUIDs — khớp adapters/windows-tsf/src/guids.rs
    pub const CLSID_TIP: GUID = GUID::from_u128(0x6F2B9C31_8E47_4D2A_9C84_1D5A3E70F9B8);
    pub const PROFILE_GUID: GUID = GUID::from_u128(0xC4A91F52_77B3_4E19_8A6D_2F8C0B6E5A13);

    /// `InstallLayoutOrTip` flag ILOT_UNINSTALL — hủy đăng ký khỏi danh sách bàn phím người dùng.
    const ILOT_UNINSTALL: u32 = 0x0000_0001;
    /// `InstallLayoutOrTip` flag ILOT_DEFPROFILE — đặt profile làm default.
    const ILOT_DEFPROFILE: u32 = 0x0000_0002;

    /// Phát hiện máy chủ Windows ARM64 qua `IsWow64Process2` nạp động (E65).
    ///
    /// Nếu không có `IsWow64Process2` (Windows 10 < 1709) hoặc gọi thất bại,
    /// fallback theo `cfg!(target_arch = "aarch64")`.
    pub fn is_arm64_host() -> bool {
        type PfnIsWow64Process2 = unsafe extern "system" fn(HANDLE, *mut u16, *mut u16) -> i32;

        // SAFETY: `kernel32.dll` luôn nằm trong System32; kiểm tra `GetProcAddress` trước
        // khi transmute chữ ký hàm và giải phóng HMODULE qua `FreeLibrary`.
        unsafe {
            let Ok(hmod) = LoadLibraryExW(w!("kernel32.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
            else {
                return cfg!(target_arch = "aarch64");
            };
            let detected = match GetProcAddress(hmod, s!("IsWow64Process2")) {
                Some(proc_ptr) => {
                    let func: PfnIsWow64Process2 = std::mem::transmute(proc_ptr);
                    let mut process_machine: u16 = 0;
                    let mut native_machine: u16 = 0;
                    // Pseudo-handle tiến trình hiện tại (-1isize) tránh kéo thêm Win32_System_Threading.
                    let current_proc = HANDLE(-1isize as *mut core::ffi::c_void);
                    if func(current_proc, &mut process_machine, &mut native_machine) != 0 {
                        is_arm64_native_machine(native_machine)
                    } else {
                        cfg!(target_arch = "aarch64")
                    }
                }
                None => cfg!(target_arch = "aarch64"),
            };
            let _ = FreeLibrary(hmod);
            detected
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum Scope {
        User,
        Machine,
    }

    impl Scope {
        fn root(self) -> HKEY {
            match self {
                Scope::User => HKEY_CURRENT_USER,
                Scope::Machine => HKEY_LOCAL_MACHINE,
            }
        }
        fn label(self) -> &'static str {
            match self {
                Scope::User => "HKCU",
                Scope::Machine => "HKLM",
            }
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn root_label(h: HKEY) -> &'static str {
        if h == HKEY_CURRENT_USER {
            "HKCU"
        } else if h == HKEY_LOCAL_MACHINE {
            "HKLM"
        } else if h == HKEY_USERS {
            "HKU"
        } else {
            "REG"
        }
    }

    /// Tên ký hiệu của mã lỗi Win32 registry thường gặp. Log chỉ in `0x00000005`
    /// thì hộp thoại tray không ghép được gợi ý theo nguyên nhân (nhánh advice
    /// `ACCESS_DENIED` thành dead code) — dòng log phải mang cả tên ký hiệu.
    pub fn lstatus_name(code: u32) -> Option<&'static str> {
        Some(match code {
            2 => "ERROR_FILE_NOT_FOUND",
            3 => "ERROR_PATH_NOT_FOUND",
            5 => "ERROR_ACCESS_DENIED",
            6 => "ERROR_INVALID_HANDLE",
            32 => "ERROR_SHARING_VIOLATION",
            87 => "ERROR_INVALID_PARAMETER",
            183 => "ERROR_ALREADY_EXISTS",
            _ => return None,
        })
    }

    /// `0x00000005 (ERROR_ACCESS_DENIED)` — hex cho máy đọc, tên cho người/người máy đọc.
    fn lstatus_text(code: u32) -> String {
        match lstatus_name(code) {
            Some(name) => format!("{code:#010x} ({name})"),
            None => format!("{code:#010x}"),
        }
    }

    /// `Software\Classes\CLSID\{CLSID}` — tương đối với HKCU hoặc HKLM tùy scope.
    fn clsid_key() -> String {
        clsid_registry_key()
            .trim_start_matches(r"HKCU\")
            .to_string()
    }

    /// Ghi registry qua Win32 API, không spawn `reg.exe` (AV soi child process
    /// sửa registry; lỗi ACL cũng phân biệt được).
    fn set_reg_value(root: HKEY, path: &str, name: Option<&str>, value: RegValue<'_>) -> bool {
        let subkey = wide(path);
        let mut key = HKEY::default();
        // SAFETY: con trỏ tới buffer UTF-16 có nul; key được đóng ngay bên dưới.
        let create = unsafe {
            RegCreateKeyExW(
                root,
                PCWSTR(subkey.as_ptr()),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut key,
                None,
            )
        };
        if create != ERROR_SUCCESS {
            say(&format!(
                "  Registry create {}\\{} → FAIL {}",
                root_label(root),
                path,
                lstatus_text(create.0)
            ));
            return false;
        }
        let status = match value {
            RegValue::None => ERROR_SUCCESS,
            RegValue::Sz(text) => {
                let data = wide(text);
                // SAFETY: đọc đúng kích thước của `data` dưới dạng byte.
                let bytes = unsafe {
                    std::slice::from_raw_parts(
                        data.as_ptr() as *const u8,
                        std::mem::size_of_val(data.as_slice()),
                    )
                };
                let name_w = name.map(wide);
                let name_ptr = name_w
                    .as_ref()
                    .map_or(PCWSTR::null(), |w| PCWSTR(w.as_ptr()));
                // SAFETY: key mở ở trên; buffer hợp lệ.
                unsafe { RegSetValueExW(key, name_ptr, None, REG_SZ, Some(bytes)) }
            }
            RegValue::Dword(v) => {
                let bytes = v.to_le_bytes();
                let name_w = name.map(wide);
                let name_ptr = name_w
                    .as_ref()
                    .map_or(PCWSTR::null(), |w| PCWSTR(w.as_ptr()));
                // SAFETY: key mở ở trên; 4 byte DWORD.
                unsafe { RegSetValueExW(key, name_ptr, None, REG_DWORD, Some(&bytes)) }
            }
            RegValue::MultiSz(items) => {
                // REG_MULTI_SZ: mỗi chuỗi kết thúc nul, cả khối kết thúc thêm một nul.
                let mut data: Vec<u16> = Vec::new();
                for item in items {
                    data.extend(item.encode_utf16());
                    data.push(0);
                }
                data.push(0);
                // SAFETY: đọc đúng kích thước của `data` dưới dạng byte.
                let bytes = unsafe {
                    std::slice::from_raw_parts(
                        data.as_ptr() as *const u8,
                        std::mem::size_of_val(data.as_slice()),
                    )
                };
                let name_w = name.map(wide);
                let name_ptr = name_w
                    .as_ref()
                    .map_or(PCWSTR::null(), |w| PCWSTR(w.as_ptr()));
                // SAFETY: key mở ở trên; buffer hợp lệ.
                unsafe { RegSetValueExW(key, name_ptr, None, REG_MULTI_SZ, Some(bytes)) }
            }
        };
        // SAFETY: key hợp lệ.
        let _ = unsafe { RegCloseKey(key) };
        if status != ERROR_SUCCESS {
            say(&format!(
                "  Registry write {}\\{} → FAIL {}",
                root_label(root),
                path,
                lstatus_text(status.0)
            ));
            return false;
        }
        true
    }

    enum RegValue<'a> {
        None,
        Sz(&'a str),
        Dword(u32),
        MultiSz(&'a [String]),
    }

    /// Xoá MỘT value (giữ key) — dùng cho dọn entry danh sách ngôn ngữ hiện đại.
    fn delete_reg_value(root: HKEY, path: &str, name: &str) -> bool {
        let subkey = wide(path);
        let mut key = HKEY::default();
        // SOURCE: RegOpenKeyExW + RegDeleteValueW (Win32 registry API).
        let open = unsafe {
            RegOpenKeyExW(
                root,
                PCWSTR(subkey.as_ptr()),
                Some(0),
                KEY_SET_VALUE,
                &mut key,
            )
        };
        if open != ERROR_SUCCESS {
            return false;
        }
        let name_w = wide(name);
        // SAFETY: key hợp lệ; name nul-terminated.
        let status = unsafe { RegDeleteValueW(key, PCWSTR(name_w.as_ptr())) };
        let _ = unsafe { RegCloseKey(key) };
        status == ERROR_SUCCESS
    }

    pub fn reg_key_exists(root: HKEY, path: &str) -> bool {
        let subkey = wide(path);
        let mut key = HKEY::default();
        // SAFETY: buffer nul-terminated; key đóng ngay nếu mở được.
        let status =
            unsafe { RegOpenKeyExW(root, PCWSTR(subkey.as_ptr()), None, KEY_READ, &mut key) };
        if status == ERROR_SUCCESS {
            let _ = unsafe { RegCloseKey(key) };
            true
        } else {
            false
        }
    }

    pub fn reg_read_string(root: HKEY, path: &str) -> Option<String> {
        let subkey = wide(path);
        let mut buf = [0u16; 1024];
        let mut size = std::mem::size_of_val(&buf) as u32;
        // SAFETY: buffer và kích thước khớp nhau; RRF_RT_REG_SZ đảm bảo kết thúc nul.
        let status = unsafe {
            RegGetValueW(
                root,
                PCWSTR(subkey.as_ptr()),
                PCWSTR::null(),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut size),
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }

    /// Đọc giá trị REG_SZ có tên `name` trong `path` (`None` = không có).
    pub fn reg_read_named(root: HKEY, path: &str, name: &str) -> Option<String> {
        let subkey = wide(path);
        let value = wide(name);
        let mut buf = [0u16; 256];
        let mut size = std::mem::size_of_val(&buf) as u32;
        // SAFETY: buffer và kích thước khớp nhau; RRF_RT_REG_SZ đảm bảo kết thúc nul.
        let status = unsafe {
            RegGetValueW(
                root,
                PCWSTR(subkey.as_ptr()),
                PCWSTR(value.as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut size),
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]).trim().to_string())
    }

    /// Đọc DWORD có tên trong registry. `Enable=1` của fallback HKCU là một
    /// postcondition bắt buộc: chỉ có key CTF gốc không có nghĩa Windows đã có
    /// profile TIP dùng được.
    fn reg_read_dword(root: HKEY, path: &str, name: &str) -> Option<u32> {
        let subkey = wide(path);
        let value = wide(name);
        let mut out = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        // SAFETY: buffer `out` có đúng bốn byte, tên/key UTF-16 kết thúc nul.
        let status = unsafe {
            RegGetValueW(
                root,
                PCWSTR(subkey.as_ptr()),
                PCWSTR(value.as_ptr()),
                RRF_RT_REG_DWORD,
                None,
                Some((&mut out as *mut u32).cast()),
                Some(&mut size),
            )
        };
        (status == ERROR_SUCCESS && size == std::mem::size_of::<u32>() as u32).then_some(out)
    }

    /// Đọc REG_MULTI_SZ có tên (`None` = không có / không đọc được).
    fn reg_read_multi_sz(root: HKEY, path: &str, name: &str) -> Option<Vec<String>> {
        let subkey = wide(path);
        let value = wide(name);
        let mut size = 0u32;
        // SAFETY: hỏi kích thước trước (buffer NULL), rồi đọc vào buffer đúng cỡ.
        let probe = unsafe {
            RegGetValueW(
                root,
                PCWSTR(subkey.as_ptr()),
                PCWSTR(value.as_ptr()),
                RRF_RT_REG_MULTI_SZ,
                None,
                None,
                Some(&mut size),
            )
        };
        if probe != ERROR_SUCCESS || size == 0 {
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2) + 1];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: buffer và kích thước khớp nhau.
        let status = unsafe {
            RegGetValueW(
                root,
                PCWSTR(subkey.as_ptr()),
                PCWSTR(value.as_ptr()),
                RRF_RT_REG_MULTI_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut size),
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }
        let used = (size as usize / 2).min(buf.len());
        Some(
            buf[..used]
                .split(|&c| c == 0)
                .filter(|s| !s.is_empty())
                .map(String::from_utf16_lossy)
                .collect(),
        )
    }

    /// Tên mọi value trong `path` (key không có → rỗng).
    fn reg_value_names(root: HKEY, path: &str) -> Vec<String> {
        let subkey = wide(path);
        let mut key = HKEY::default();
        // SAFETY: key được đóng ở cuối hàm.
        let open = unsafe {
            RegOpenKeyExW(
                root,
                PCWSTR(subkey.as_ptr()),
                Some(0),
                KEY_QUERY_VALUE,
                &mut key,
            )
        };
        if open != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut names = Vec::new();
        for index in 0u32.. {
            let mut buf = [0u16; 512];
            let mut len = buf.len() as u32;
            // SAFETY: buffer tên + độ dài khớp nhau; không đọc data.
            let status = unsafe {
                RegEnumValueW(
                    key,
                    index,
                    Some(PWSTR(buf.as_mut_ptr())),
                    &mut len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if status == ERROR_MORE_DATA {
                // Vòng 16 (audit A14): tên value dài hơn buffer (tối đa 16K) —
                // trước đây break âm thầm làm `remove_added_languages` bỏ sót
                // value (ghost bàn phím). Cấp phát lại lớn hơn, thử lại CÙNG index.
                let mut bigger = vec![0u16; 16_384];
                let mut blen = bigger.len() as u32;
                let retry = unsafe {
                    RegEnumValueW(
                        key,
                        index,
                        Some(PWSTR(bigger.as_mut_ptr())),
                        &mut blen,
                        None,
                        None,
                        None,
                        None,
                    )
                };
                if retry == ERROR_SUCCESS {
                    names.push(String::from_utf16_lossy(&bigger[..blen as usize]));
                }
                continue;
            }
            if status != ERROR_SUCCESS {
                break;
            }
            names.push(String::from_utf16_lossy(&buf[..len as usize]));
        }
        // SAFETY: key hợp lệ.
        let _ = unsafe { RegCloseKey(key) };
        names
    }

    /// Xoá key + trả true khi xoá được hoặc key không tồn tại. Caller dùng giá
    /// trị này để không báo unregister thành công khi còn key sót.
    fn delete_tree(root: HKEY, path: &str) -> bool {
        let subkey = wide(path);
        // SAFETY: buffer nul-terminated.
        let status = unsafe { RegDeleteTreeW(root, PCWSTR(subkey.as_ptr())) };
        let gone = status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND;
        if gone {
            say(&format!(
                "  Registry delete {}\\{} → OK",
                root_label(root),
                path
            ));
        } else {
            say(&format!(
                "  Registry delete {}\\{} → FAIL {}",
                root_label(root),
                path,
                lstatus_text(status.0)
            ));
        }
        gone
    }

    /// `textvn-cli schedule-delete <path...>` — xoá ngay nếu được, trượt thì hẹn
    /// Windows xoá trước phiên khởi động kế tiếp (`MoveFileExW(path, NULL, 4)`).
    /// Dùng cho uninstaller của bộ cài (chạy elevated — PFO cần admin): DLL bị
    /// TSF nạp trong app đang mở không thể `DeleteFile` (B12). Thứ tự tham số
    /// được giữ nguyên trong PFO nên caller truyền file trước, thư mục sau.
    pub fn schedule_delete(paths: &[String]) -> i32 {
        use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_DELAY_UNTIL_REBOOT};
        let mut all_ok = true;
        for path in paths {
            let p = Path::new(path);
            if !p.exists() {
                say(&format!("  {path} → không tồn tại (bỏ qua)"));
                continue;
            }
            // Thử xoá trực tiếp trước (thư mục phải rỗng — gọi sau các file trong nó).
            let direct = if p.is_dir() {
                std::fs::remove_dir(p).is_ok()
            } else {
                std::fs::remove_file(p).is_ok()
            };
            if direct {
                say(&format!("  {path} → đã xoá"));
                continue;
            }
            let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
            // SAFETY: chuỗi nul-terminated; lpNewFileName = NULL = xoá khi reboot.
            let r = unsafe {
                MoveFileExW(
                    windows::core::PCWSTR(wide.as_ptr()),
                    windows::core::PCWSTR::null(),
                    MOVEFILE_DELAY_UNTIL_REBOOT,
                )
            };
            match r {
                Ok(()) => say(&format!("  {path} → sẽ xoá ở lần khởi động kế tiếp")),
                Err(e) => {
                    // Fallback cho môi trường non-elevated (per-user uninstaller):
                    // MoveFileExW cần quyền admin để ghi vào HKLM PendingFileRenameOperations.
                    // Nếu lỗi (vd 0x80070005 ACCESS_DENIED), ghi vào RunOnce của HKCU
                    // để Windows tự chạy lệnh xoá khi người dùng đăng nhập lại (như uninstall.ps1).
                    let mut h: u32 = 0x811c9dc5;
                    for b in path.as_bytes() {
                        h ^= *b as u32;
                        h = h.wrapping_mul(0x01000193);
                    }
                    let val_name = format!("TextVNCleanup_{h:08x}");
                    // R2-115: lệnh > 260 ký tự (R2-94) không được báo là đã hẹn xoá.
                    let scheduled = match runonce_cleanup_command(path, p.is_dir()) {
                        Some(cmd) => set_reg_value(
                            HKEY_CURRENT_USER,
                            r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
                            Some(&val_name),
                            RegValue::Sz(&cmd),
                        ),
                        None => {
                            say(&format!("  {path} → lệnh RunOnce dài quá 260 ký tự"));
                            false
                        }
                    };
                    if scheduled {
                        say(&format!("  {path} → đã hẹn xoá qua HKCU RunOnce"));
                    } else {
                        say(&format!("  {path} → FAIL {:#010x}", e.code().0));
                        all_ok = false;
                    }
                }
            }
        }
        if all_ok {
            0
        } else {
            1
        }
    }

    pub fn com_init() -> bool {
        // SAFETY: khởi tạo COM STA cho thread chính của CLI.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        // S_FALSE (đã init rồi) hoặc RPC_E_CHANGED_MODE → vẫn dùng được
        hr.0 >= 0 || hr.0 == (0x8001_0106u32 as i32)
    }

    /// `InstallLayoutOrTip` (input.dll) — thêm/gỡ TIP khỏi danh sách bàn phím của
    /// user (HKCU, không cần admin). Không có import lib nên resolve động, nhưng
    /// CHỈ từ System32 (LOAD_LIBRARY_SEARCH_SYSTEM32) để không nạp nhầm DLL giả mạo.
    fn call_layout_or_tip(lang: u16, flags: u32, label: &str) -> bool {
        call_layout_or_tip_spec(&layout_spec(lang), flags, label)
    }

    /// E65: thử `ILOT_DEFPROFILE` trước; nếu Windows 11 Enterprise 23H2 từ chối
    /// ép đặt mặc định cho TIP per-user thì rơi về `flags = 0` (chỉ thêm vào
    /// danh sách bàn phím mà không ép đổi mặc định).
    fn install_layout_with_fallback(lang: u16) -> bool {
        call_layout_or_tip(lang, ILOT_DEFPROFILE, "DEFPROFILE")
            || call_layout_or_tip(lang, 0, "INSTALL")
    }

    /// Như [`call_layout_or_tip`] với chuỗi profile bất kỳ (`042A:{…}{…}`,
    /// `042A:0000042A`) — gỡ bàn phím Windows tự gắn khi bỏ ngôn ngữ TextVN đã thêm.
    fn call_layout_or_tip_spec(spec: &str, flags: u32, label: &str) -> bool {
        // SAFETY: input.dll là DLL hệ thống; chữ ký hàm theo tài liệu Microsoft
        // `BOOL InstallLayoutOrTip(LPCWSTR psz, DWORD dwFlags)`.
        unsafe {
            let hmod = match LoadLibraryExW(w!("input.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) {
                Ok(h) => h,
                Err(e) => {
                    say(&format!(
                        "  InstallLayoutOrTip: nạp input.dll FAIL {:#010x}",
                        e.code().0
                    ));
                    return false;
                }
            };
            let Some(fp) = GetProcAddress(hmod, s!("InstallLayoutOrTip")) else {
                say("  InstallLayoutOrTip: không có trong input.dll");
                let _ = FreeLibrary(hmod);
                return false;
            };
            type Pfn = unsafe extern "system" fn(*const u16, u32) -> i32;
            let pfn: Pfn = std::mem::transmute(fp);
            let spec_w = wide(spec);
            let ok = pfn(spec_w.as_ptr(), flags) != 0;
            // Trả refcount input.dll ngay (CLI gọi 2–4 lần/process; không trả
            // thì mỗi lần gọi leak một refcount).
            let _ = FreeLibrary(hmod);
            say(&format!(
                "  InstallLayoutOrTip({spec}, {label}) → {}",
                if ok { "OK" } else { "FAIL" }
            ));
            ok
        }
    }

    /// Icon cho Win+Space / input indicator: TextVN.exe cạnh DLL nếu có.
    fn icon_path(dll_path: &Path) -> String {
        dll_path
            .parent()
            .map(|d| d.join("TextVN.exe"))
            .filter(|p| p.is_file())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Cho phép process AppContainer (app Store, Start search, Settings) đọc+nạp DLL.
    /// Cài per-user nằm trong %LOCALAPPDATA% — mặc định AppContainer không đọc được,
    /// nên TIP không nạp và người dùng không gõ được tiếng Việt ở các ô đó.
    fn grant_appcontainer_read(dll_path: &Path) {
        let path_w = wide(&dll_path.to_string_lossy());
        for sid_str in ["S-1-15-2-1", "S-1-15-2-2"] {
            // SAFETY: mọi con trỏ do API cấp được LocalFree đúng một lần; không
            // giữ tham chiếu sau khi giải phóng.
            unsafe {
                let mut sid = PSID::default();
                if ConvertStringSidToSidW(&HSTRING::from(sid_str), &mut sid).is_err() {
                    continue;
                }
                let mut old_dacl: *mut ACL = std::ptr::null_mut();
                let mut sd = PSECURITY_DESCRIPTOR::default();
                let got = GetNamedSecurityInfoW(
                    PCWSTR(path_w.as_ptr()),
                    SE_FILE_OBJECT,
                    DACL_SECURITY_INFORMATION,
                    None,
                    None,
                    Some(&mut old_dacl),
                    None,
                    &mut sd,
                );
                if got == ERROR_SUCCESS {
                    let access = EXPLICIT_ACCESS_W {
                        grfAccessPermissions: (GENERIC_READ.0 | GENERIC_EXECUTE.0),
                        grfAccessMode: GRANT_ACCESS,
                        grfInheritance: NO_INHERITANCE,
                        Trustee: TRUSTEE_W {
                            TrusteeForm: TRUSTEE_IS_SID,
                            TrusteeType: TRUSTEE_IS_WELL_KNOWN_GROUP,
                            ptstrName: PWSTR(sid.0 as *mut u16),
                            ..Default::default()
                        },
                    };
                    let mut new_dacl: *mut ACL = std::ptr::null_mut();
                    if SetEntriesInAclW(Some(&[access]), Some(old_dacl), &mut new_dacl)
                        == ERROR_SUCCESS
                    {
                        let set = SetNamedSecurityInfoW(
                            PCWSTR(path_w.as_ptr()),
                            SE_FILE_OBJECT,
                            DACL_SECURITY_INFORMATION,
                            None,
                            None,
                            Some(new_dacl),
                            None,
                        );
                        say(&format!(
                            "  ACL {sid_str} đọc DLL → {}",
                            if set == ERROR_SUCCESS { "OK" } else { "FAIL" }
                        ));
                        let _ = LocalFree(Some(HLOCAL(new_dacl as *mut _)));
                    }
                    let _ = LocalFree(Some(HLOCAL(sd.0)));
                }
                let _ = LocalFree(Some(HLOCAL(sid.0)));
            }
        }
    }

    /// E262 (#533): đọc `HKL` bố cục thay thế từ `ITfInputProcessorProfileSubstituteLayout`.
    fn read_substitute_layout_hkl(lang: u16) -> Option<usize> {
        unsafe {
            let sub: ITfInputProcessorProfileSubstituteLayout =
                CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)
                    .ok()?;
            let hkl = sub
                .GetSubstituteKeyboardLayout(&CLSID_TIP, lang, &PROFILE_GUID)
                .ok()?;
            Some(hkl.0 as usize)
        }
    }

    /// E262 (#533): đọc giá trị có tên (`SubstituteLayout`, cả `REG_SZ` lẫn `REG_DWORD`) từ registry.
    fn reg_read_named_layout(root: HKEY, path: &str, name: &str) -> Option<String> {
        let subkey = wide(path);
        let val_name = wide(name);
        let mut reg_type = REG_VALUE_TYPE(0);
        let mut buf = [0u8; 256];
        let mut size = buf.len() as u32;
        // SAFETY: buffer và kích thước khớp nhau; chỉ đọc giá trị `SubstituteLayout`.
        let status = unsafe {
            RegGetValueW(
                root,
                PCWSTR(subkey.as_ptr()),
                PCWSTR(val_name.as_ptr()),
                RRF_RT_REG_SZ | RRF_RT_REG_DWORD,
                Some(&mut reg_type),
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut size),
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }
        if reg_type == REG_DWORD && size >= 4 {
            let v = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
            return Some(format!("0x{v:08x}"));
        }
        if reg_type == REG_SZ && size >= 2 {
            let units = (size as usize) / 2;
            let w: Vec<u16> = buf[..units * 2]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&c| u16::from_le_bytes(c))
                .take_while(|&u| u != 0)
                .collect();
            return Some(String::from_utf16_lossy(&w));
        }
        None
    }

    /// E262 (#533): hồ sơ `vi-VN` dưới HKLM đã gắn bố cục thay thế US (`0x0409`) chưa.
    /// Dùng riêng để cảnh báo/nâng cấp — KHÔNG gộp vào `machine_profile_metadata_ok()` để tránh
    /// làm hỏng cài đặt (exit 3) hoặc ghi đè HKCU nếu Windows không đọc được thuộc tính này.
    fn vi_substitute_layout_ok() -> bool {
        if read_substitute_layout_hkl(LANGID_VI).is_some_and(substitute_hkl_is_us) {
            return true;
        }
        reg_read_named_layout(
            HKEY_LOCAL_MACHINE,
            &ctf_profile_key(LANGID_VI),
            CTF_SUBSTITUTE_LAYOUT_VALUE,
        )
        .is_some_and(|s| substitute_layout_str_is_us(&s))
    }

    /// E262 (#533): trong phiên user (đặc biệt nhánh `activate_machine_for_user` trên Windows 10 /
    /// Server 2022 sau khi `InstallLayoutOrTip` chạy và trước `ActivateProfile`), gọi
    /// `SubstituteKeyboardLayout` (best-effort) và đồng bộ `CTF\Assemblies\0x0000042a\...\KeyboardLayout`
    /// nếu assembly thuộc TextVN vẫn đang kẹt bố cục `0x042A` (`KBDVNTC.DLL`).
    fn sync_vi_substitute_layout_for_user() {
        const ASM_VI_KEY: &str =
            r"Software\Microsoft\CTF\Assemblies\0x0000042a\{34745C63-B2F0-4784-8B67-5E12C8701A31}";
        let before = read_substitute_layout_hkl(LANGID_VI).unwrap_or(0);
        let hklm_reg = reg_read_named_layout(
            HKEY_LOCAL_MACHINE,
            &ctf_profile_key(LANGID_VI),
            CTF_SUBSTITUTE_LAYOUT_VALUE,
        );
        let hkl_sub = HKL(HKL_SUBSTITUTE_US as usize as *mut _);
        // SAFETY: COM đã init trong `do_register`.
        let sub_res = unsafe {
            CoCreateInstance::<_, ITfInputProcessorProfiles>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            )
            .and_then(|prof| {
                prof.SubstituteKeyboardLayout(&CLSID_TIP, LANGID_VI, &PROFILE_GUID, hkl_sub)
            })
        };
        let after = read_substitute_layout_hkl(LANGID_VI).unwrap_or(0);
        match sub_res {
            Ok(()) => say(&format!(
                "  E262 SubstituteKeyboardLayout(VI, 0x{HKL_SUBSTITUTE_US:08X}) → OK (HKL 0x{before:08X} -> 0x{after:08X}, HKLM={hklm_reg:?})"
            )),
            Err(e) => say(&format!(
                "  E262 SubstituteKeyboardLayout(VI) → {:#010x} (HKL 0x{before:08X} -> 0x{after:08X}, HKLM={hklm_reg:?})",
                e.code().0
            )),
        }
        let asm_def = reg_read_named(HKEY_CURRENT_USER, ASM_VI_KEY, "Default");
        let asm_kbd = reg_read_dword(HKEY_CURRENT_USER, ASM_VI_KEY, "KeyboardLayout");
        say(&format!(
            "  E262 Assemblies 042a: Default={asm_def:?} KeyboardLayout={}",
            asm_kbd.map_or_else(|| "None".to_string(), |v| format!("0x{v:08X}"))
        ));
        if assembly_kbd_needs_us_sync(asm_def.as_deref(), asm_kbd)
            && set_reg_value(
                HKEY_CURRENT_USER,
                ASM_VI_KEY,
                Some("KeyboardLayout"),
                RegValue::Dword(HKL_US_ON_VI),
            )
        {
            say(&format!(
                "  E262 Assemblies 042a KeyboardLayout synced -> 0x{HKL_US_ON_VI:08X}"
            ));
            broadcast_international();
        }
    }

    /// Value REG_SZ của một key HKCU, theo thứ tự liệt kê của registry.
    fn user_string_values(path: &str) -> Vec<(String, String)> {
        reg_value_names(HKEY_CURRENT_USER, path)
            .into_iter()
            .filter_map(|name| {
                let data = reg_read_named(HKEY_CURRENT_USER, path, &name)?;
                Some((name, data))
            })
            .collect()
    }

    /// `HKL` đang nạp trong phiên.
    fn session_keyboard_layouts() -> Vec<HKL> {
        // SAFETY: gọi lần đầu chỉ hỏi số phần tử, lần hai buffer đúng kích thước đó.
        unsafe {
            let count = GetKeyboardLayoutList(None).max(0) as usize;
            let mut list = vec![HKL::default(); count];
            let got = GetKeyboardLayoutList(Some(&mut list)).max(0) as usize;
            list.truncate(got);
            list
        }
    }

    /// E262 (#533): dọn bàn phím tiếng Việt cổ (`042A:0000042A`) mà Windows tự gắn khi `vi` mất bàn
    /// phím cuối và để sót lại (`Preload` có `dNNN042a`). Còn sót thì Windows ghép TextVN `vi-VN`
    /// với `HKL 0x042A042A` dù profile đã có bố cục thay thế US, hàng số ra `ăâêồđ₫`.
    /// Bàn phím người dùng tự chọn được giữ nguyên. Best-effort: không làm hỏng đăng ký/gỡ.
    ///
    /// `use_input_dll`: gọi `InstallLayoutOrTip(UNINSTALL)`; chỉ dùng khi đăng ký, vì lúc gỡ
    /// `vi` có thể vừa bị bỏ khỏi danh sách và API có thể gắn lại.
    fn remove_stale_vn_keyboard(vi_listed_before: bool, use_input_dll: bool) {
        const PRELOAD_KEY: &str = r"Keyboard Layout\Preload";
        const SUBSTITUTES_KEY: &str = r"Keyboard Layout\Substitutes";

        // Không đọc được danh sách ngôn ngữ thì không biết người dùng chọn gì: không đụng.
        let Some(languages) = user_languages() else {
            return;
        };
        let profile_keys: Vec<String> = languages
            .iter()
            .filter(|tag| languages_have_vietnamese(std::slice::from_ref(*tag)))
            .map(|tag| format!("{USER_PROFILE_KEY}\\{}", tag.trim()))
            .collect();
        let listed_in: Vec<&String> = profile_keys
            .iter()
            .filter(|key| {
                reg_value_names(HKEY_CURRENT_USER, key)
                    .iter()
                    .any(|n| n.eq_ignore_ascii_case(VN_KEYBOARD_PROFILE_VALUE))
            })
            .collect();
        if vn_keyboard_is_user_choice(vi_listed_before, !listed_in.is_empty()) {
            say("  WARN: E262 bàn phím tiếng Việt của Windows (042A:0000042A) nằm trong danh sách của người dùng → giữ; hàng phím số có thể ra ăâêồđ, bỏ bàn phím đó trong Settings › Language nếu gặp");
            return;
        }

        let read_preload = || {
            let mut entries: Vec<(u32, String)> = user_string_values(PRELOAD_KEY)
                .into_iter()
                .filter_map(|(name, klid)| Some((name.trim().parse().ok()?, klid)))
                .collect();
            entries.sort_by_key(|(index, _)| *index);
            entries
        };
        let klids = |entries: &[(u32, String)]| -> Vec<String> {
            entries.iter().map(|(_, klid)| klid.clone()).collect()
        };
        let (_, stale) = split_stale_vn_preload(
            &klids(&read_preload()),
            &user_string_values(SUBSTITUTES_KEY),
        );
        let mut changed = false;
        if use_input_dll && (!stale.is_empty() || !listed_in.is_empty()) {
            changed |= call_layout_or_tip_spec(
                "0x042A:0x0000042A",
                ILOT_UNINSTALL,
                "UNINSTALL (E262 bàn phím sót)",
            );
        }
        for key in listed_in {
            changed |= delete_reg_value(HKEY_CURRENT_USER, key, VN_KEYBOARD_PROFILE_VALUE);
        }

        // Đọc lại: API ở trên có thể đã tự sửa Preload/Substitutes.
        let entries = read_preload();
        let substitutes = user_string_values(SUBSTITUTES_KEY);
        let (kept, stale) = split_stale_vn_preload(&klids(&entries), &substitutes);
        if !stale.is_empty() {
            // Ghi danh sách mới 1..n trước, xoá số thừa sau: dừng giữa chừng không mất bàn phím nào.
            let written = kept.iter().zip(1u32..).all(|(klid, index)| {
                set_reg_value(
                    HKEY_CURRENT_USER,
                    PRELOAD_KEY,
                    Some(&index.to_string()),
                    RegValue::Sz(klid),
                )
            });
            if written {
                for (index, _) in entries.iter().filter(|(i, _)| *i as usize > kept.len()) {
                    let _ = delete_reg_value(HKEY_CURRENT_USER, PRELOAD_KEY, &index.to_string());
                }
                for klid in &stale {
                    let _ = delete_reg_value(HKEY_CURRENT_USER, SUBSTITUTES_KEY, klid);
                }
                changed = true;
            }
            say(&format!(
                "  E262 Preload: bỏ {stale:?}, giữ {kept:?} → {}",
                if written { "OK" } else { "FAIL" }
            ));
        }

        // HKL đã nạp vẫn sống tới khi đăng xuất; chỉ gỡ khi Preload không còn mục nào dùng nó.
        let still_used = klids(&read_preload())
            .iter()
            .any(|klid| preload_resolves_to_vn(klid, &substitutes));
        if !still_used {
            for hkl in session_keyboard_layouts() {
                if hkl.0 as usize == HKL_VN {
                    // SAFETY: HKL do GetKeyboardLayoutList trả về.
                    let res = unsafe { UnloadKeyboardLayout(hkl) };
                    let gone = !session_keyboard_layouts()
                        .iter()
                        .any(|h| h.0 as usize == HKL_VN);
                    say(&format!(
                        "  E262 UnloadKeyboardLayout(0x{HKL_VN:08X}) → {res:?}, đã rời phiên: {gone}"
                    ));
                    changed = true;
                }
            }
        }
        if changed {
            broadcast_international();
        }
    }

    /// Đăng ký profile + category qua API TSF. Profile ghi HKLM (cần admin);
    /// RegisterCategory TSF tự quyết định nơi lưu và **thường thành công cả khi
    /// không admin** — vì vậy category được thử ĐỘC LẬP với profile: dừng sớm ở
    /// RegisterProfile từng làm portable non-admin mất category
    /// display-attribute provider → gạch chân không bao giờ tắt được.
    /// Trả `(profiles_ok, categories_ok)`.
    fn register_with_tsf_api(desc: &str, icon: &str) -> (bool, bool) {
        let desc_w = wide(desc);
        let icon_w = wide(icon);
        // Slice đúng độ dài nhưng allocation có nul đệm sau (S3-2: TSF đọc wcslen()).
        let desc_s = &desc_w[..desc_w.len() - 1];
        let icon_s = &icon_w[..icon_w.len() - 1];
        // SAFETY: COM đã init; mọi interface do CoCreateInstance trả về.
        let profiles = (|| -> Result<()> {
            unsafe {
                let mgr: ITfInputProcessorProfileMgr =
                    CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
                for (tag, lang) in REGISTER_LANGS {
                    let hkl_sub = HKL(substitute_hkl_raw_for_lang(lang) as usize as *mut _);
                    mgr.RegisterProfile(
                        &CLSID_TIP,
                        lang,
                        &PROFILE_GUID,
                        desc_s,
                        icon_s,
                        0,
                        hkl_sub,
                        0,
                        true,
                        0,
                    )?;
                    // E262 (#533): bản cũ nâng cấp có thể đã có key vi-VN không có SubstituteLayout;
                    // nếu RegisterProfile không ghi đè, thử SubstituteKeyboardLayout rồi Unregister+Register.
                    if lang == LANGID_VI {
                        let mut sub = read_substitute_layout_hkl(LANGID_VI).unwrap_or(0);
                        if !substitute_hkl_is_us(sub) {
                            if let Ok(prof) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
                                &CLSID_TF_InputProcessorProfiles,
                                None,
                                CLSCTX_INPROC_SERVER,
                            ) {
                                let _ = prof.SubstituteKeyboardLayout(
                                    &CLSID_TIP,
                                    LANGID_VI,
                                    &PROFILE_GUID,
                                    hkl_sub,
                                );
                            }
                            sub = read_substitute_layout_hkl(LANGID_VI).unwrap_or(0);
                        }
                        if !substitute_hkl_is_us(sub) {
                            let _ = mgr.UnregisterProfile(&CLSID_TIP, LANGID_VI, &PROFILE_GUID, 0);
                            mgr.RegisterProfile(
                                &CLSID_TIP,
                                LANGID_VI,
                                &PROFILE_GUID,
                                desc_s,
                                icon_s,
                                0,
                                hkl_sub,
                                0,
                                true,
                                0,
                            )?;
                            sub = read_substitute_layout_hkl(LANGID_VI).unwrap_or(0);
                        }
                        let reg_raw = reg_read_named_layout(
                            HKEY_LOCAL_MACHINE,
                            &ctf_profile_key(LANGID_VI),
                            CTF_SUBSTITUTE_LAYOUT_VALUE,
                        );
                        say(&format!(
                            "  RegisterProfile({tag}) → OK (SubstituteLayout HKL=0x{sub:08X}, reg={reg_raw:?})"
                        ));
                        if !vi_substitute_layout_ok() {
                            say("  WARN: hồ sơ vi-VN chưa xác nhận được SubstituteLayout US (0x0409) — giữ nguyên cài đặt, không chặn");
                        }
                    } else {
                        say(&format!("  RegisterProfile({tag}) → OK"));
                    }
                }
                Ok(())
            }
        })();
        let profiles_ok = match profiles {
            Ok(()) => true,
            Err(e) => {
                say(&format!(
                    "  RegisterProfile qua API TSF → {:#010x} (fallback per-user sẽ ghi)",
                    e.code().0
                ));
                false
            }
        };
        let categories = (|| -> Result<()> {
            unsafe {
                let cat: ITfCategoryMgr =
                    CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
                for (name, guid) in [
                    ("TIP_KEYBOARD", GUID_TFCAT_TIP_KEYBOARD),
                    ("IMMERSIVESUPPORT", GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT),
                    ("SYSTRAYSUPPORT", GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT),
                    (
                        "DISPLAYATTRIBUTEPROVIDER",
                        GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
                    ),
                ] {
                    cat.RegisterCategory(&CLSID_TIP, &guid, &CLSID_TIP)?;
                    say(&format!("  RegisterCategory({name}) → OK"));
                }
                Ok(())
            }
        })();
        let categories_ok = match categories {
            Ok(()) => true,
            Err(e) => {
                say(&format!(
                    "  RegisterCategory qua API TSF → {:#010x} (fallback ghi HKCU sau ILOT)",
                    e.code().0
                ));
                false
            }
        };
        (profiles_ok, categories_ok)
    }

    /// Fallback per-user (P1-1 §8): ghi đúng layout TIP của CTF dưới HKCU khi API
    /// không ghi được HKLM. Không đụng key của TIP khác. Category KHÔNG ghi ở đây:
    /// `InstallLayoutOrTip` chạy sau sẽ viết lại cây CTF và xoá mất — gọi
    /// [`register_ctf_categories_per_user`] SAU ILOT.
    fn register_ctf_per_user(desc: &str, icon: &str) -> bool {
        let mut ok = set_reg_value(HKEY_CURRENT_USER, &ctf_tip_key(), None, RegValue::None);
        for (_, lang) in REGISTER_LANGS {
            let key = ctf_profile_key(lang);
            ok &= set_reg_value(
                HKEY_CURRENT_USER,
                &key,
                Some("Description"),
                RegValue::Sz(desc),
            );
            ok &= set_reg_value(
                HKEY_CURRENT_USER,
                &key,
                Some("IconFile"),
                RegValue::Sz(icon),
            );
            ok &= set_reg_value(
                HKEY_CURRENT_USER,
                &key,
                Some("IconIndex"),
                RegValue::Dword(0),
            );
            ok &= set_reg_value(HKEY_CURRENT_USER, &key, Some("Enable"), RegValue::Dword(1));
            if lang == LANGID_VI {
                ok &= set_reg_value(
                    HKEY_CURRENT_USER,
                    &key,
                    Some(CTF_SUBSTITUTE_LAYOUT_VALUE),
                    RegValue::Sz(CTF_SUBSTITUTE_LAYOUT_US),
                );
            }
        }
        say(&format!(
            "  CTF TIP per-user (HKCU) → {}",
            if ok { "OK" } else { "FAIL" }
        ));
        ok
    }

    /// Category CTF per-user (keyboard/immersive/systray/display-attr provider).
    /// PHẢI gọi SAU `InstallLayoutOrTip`: ILOT viết lại cây CTF TIP và xoá mất
    /// key category ghi trước đó (repro 2026-10-02 — category display-attribute
    /// biến mất làm portable không tắt được gạch chân).
    fn register_ctf_categories_per_user() -> bool {
        let mut ok = true;
        for cat in [
            CAT_TIP_KEYBOARD,
            CAT_IMMERSIVE,
            CAT_SYSTRAY,
            CAT_DISPLAY_ATTRIBUTE_PROVIDER,
        ] {
            for key in ctf_category_keys(cat) {
                ok &= set_reg_value(HKEY_CURRENT_USER, &key, None, RegValue::None);
            }
        }
        say(&format!(
            "  CTF category per-user (HKCU, sau ILOT) → {}",
            if ok { "OK" } else { "FAIL" }
        ));
        ok
    }

    /// `textvn-cli activate` — kích hoạt profile TextVN (VI) cho phiên hiện
    /// tại. Tray gọi sau mỗi lần Ctrl+Shift toggle để bộ gõ active TRONG app
    /// cũng chuyển sang TextVN (trường hợp người dùng đang đứng ở bàn phím
    /// khác trong Win+Space — MS Việt / US): mode đổi → typing đổi ngay,
    /// không còn "icon E mà vẫn gõ tiếng Việt".
    ///
    /// E169: `--check` chỉ HỎI (exit 0 + in `lang=0xHHHH` nếu TextVN đang được chọn, exit 1 nếu bàn phím khác);
    /// `--lang 0xHHHH` chọn lại đúng hồ sơ đó (VI hoặc EN) thay vì luôn ưu tiên VI — khay gọi sau khi mở khoá màn
    /// hình để người dùng quay lại đúng "TextVN VI" / "TextVN EN" thay vì "ENG US".
    pub fn activate_tip(args: &[String]) -> i32 {
        if !com_init() {
            eprintln!("error: CoInitializeEx fail");
            return 1;
        }
        if args.iter().any(|a| a == "--check") {
            return match active_profile_lang() {
                Some(lang) => {
                    println!("lang=0x{lang:04X}");
                    0
                }
                None => 1,
            };
        }
        let preferred = parse_lang_arg(args);
        // Check-then-activate: TextVN ĐANG là bộ gõ được chọn → không cần làm gì
        // (blind-call ActivateProfile trên profile đang chọn trả E_FAIL — bắt
        // thật máy chủ repo 2026-10-03). Phân biệt `active` vs `enabled`: user
        // có thể đang chọn bàn phím khác trong Win+Space — khi đó PHẢI activate.
        if super::active_profile_satisfies(active_profile_lang(), preferred) {
            say("=== TextVN đã là bộ gõ active cho phiên này. ===");
            return 0;
        }
        let activated = activate_for_session(preferred) || active_profile_is_textvn();
        if activated {
            say("=== TextVN profile đã kích hoạt cho phiên này. ===");
            0
        } else {
            eprintln!(
                "error: ActivateProfile thất bại — chọn TextVN bằng Win+Space hoặc cài bản setup (phạm vi máy) nếu Windows 11 từ chối đăng ký per-user."
            );
            1
        }
    }

    /// Kích hoạt profile cho cả session (không chỉ thread của CLI), trả kết quả
    /// để caller không báo cài đặt thành công khi Windows từ chối profile.
    fn activate_for_session(preferred: Option<u16>) -> bool {
        // SAFETY: COM đã init.
        unsafe {
            let Ok(mgr) = CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            ) else {
                say("  ActivateProfile(VI): không tạo được profile manager");
                return false;
            };
            // Ma trận thử: một số build Windows từ chối tổ hợp này nhưng nhận
            // tổ hợp khác (bắt thật máy chủ repo 2026-10-03: VI+DONTCARE →
            // E_FAIL nhưng EN+DONTCARE → OK tuỳ phiên). Thứ tự ưu tiên: đúng
            // ngôn ngữ trước, rồi mới tới biến thể.
            let mut combos: [(u16, &str, u32); 4] = [
                (
                    LANGID_VI,
                    "VI+DONTCARECURRENT",
                    TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
                ),
                (LANGID_VI, "VI", TF_IPPMF_FORSESSION),
                (
                    LANGID_EN,
                    "EN+DONTCARECURRENT",
                    TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE,
                ),
                (LANGID_EN, "EN", TF_IPPMF_FORSESSION),
            ];
            // E169: hồ sơ được yêu cầu (`--lang`) thử trước; ổn định giữ thứ tự còn lại.
            if let Some(want) = preferred {
                combos.sort_by_key(|(lang, _, _)| *lang != want);
            }
            for (lang, label, flags) in combos {
                match mgr.ActivateProfile(
                    TF_PROFILETYPE_INPUTPROCESSOR,
                    lang,
                    &CLSID_TIP,
                    &PROFILE_GUID,
                    HKL::default(),
                    flags,
                ) {
                    Ok(()) => {
                        say(&format!("  ActivateProfile({label}, session) → OK"));
                        return true;
                    }
                    Err(e) => {
                        say(&format!(
                            "  ActivateProfile({label}) → {:#010x}",
                            e.code().0
                        ));
                    }
                }
            }
            let Ok(prof) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            ) else {
                return false;
            };
            for lang in super::fallback_lang_order(preferred) {
                match prof.ActivateLanguageProfile(&CLSID_TIP, lang, &PROFILE_GUID) {
                    Ok(()) => {
                        say(&format!("  ActivateLanguageProfile(0x{lang:04X}) → OK"));
                        return true;
                    }
                    Err(e2) => {
                        say(&format!(
                            "  ActivateLanguageProfile(0x{lang:04X}) → {:#010x}",
                            e2.code().0
                        ));
                    }
                }
            }
            false
        }
    }

    /// Ghi profile TextVN vào **danh sách ngôn ngữ hiện đại** của Windows
    /// (`HKCU\Control Panel\International\User Profile\<tag>`) rồi broadcast
    /// `WM_SETTINGCHANGE("International")`.
    ///
    /// Vì sao bắt buộc: `InstallLayoutOrTip` chỉ ghi danh sách nhập CTF; trên
    /// Win10/11 danh sách hiện đại (nguồn Win+Space / Settings) là store khác
    /// — sau chu kỳ unregister→register (migration nâng cấp 0.2.11), TextVN
    /// biến mất khỏi store hiện đại dù CTF keys đủ → `ActivateProfile` trả
    /// E_FAIL và người dùng không thể chọn lại TextVN (báo cáo 0.2.11: "bật
    /// tray lên cũng không gõ được tiếng Việt"). Store hiện đại không có API
    /// WinRT ghi được — ghi registry + broadcast là cách Windows tự dùng.
    fn ensure_modern_language_list() {
        for (tag, langid) in [("vi", LANGID_VI), ("en-US", LANGID_EN)] {
            let key = format!("Control Panel\\International\\User Profile\\{tag}");
            let value = format!("{langid:04X}:{{{}}}{{{}}}", CLSID_INNER, PROFILE_INNER);
            // Tạo key ngôn ngữ nếu thiếu (thêm ngôn ngữ vào danh sách) rồi set tip.
            let _ = set_reg_value(HKEY_CURRENT_USER, &key, None, RegValue::None);
            let _ = set_reg_value(HKEY_CURRENT_USER, &key, Some(&value), RegValue::Dword(1));
        }
        // Broadcast chuẩn WM_SETTINGCHANGE với lParam = "International" (tên khu
        // vực) — shell/Win+Space mới chắc chắn refresh; lParam(0) trước đây dựa
        // vào app tự đoán khu vực.
        broadcast_international();
    }

    /// `SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, "International")`
    /// — cùng cơ chế đã kiểm chứng thủ công trên máy thật 2026-10-03.
    fn broadcast_international() {
        use windows::Win32::UI::WindowsAndMessaging::{
            SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
        };
        let area: Vec<u16> = "International".encode_utf16().chain(Some(0)).collect();
        // SAFETY: HWND_BROADCAST + chuỗi nul-terminated sống trong suốt lời gọi.
        unsafe {
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(area.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                5000,
                None,
            );
        }
    }

    /// Gỡ profile TextVN khỏi **danh sách ngôn ngữ hiện đại** — không làm thì
    /// unregister để lại GHOST trong Win+Space (TextVN vẫn hiện nhưng CLSID đã
    /// bị xoá → chọn vào là chết; bắt trên máy chủ repo 2026-10-03 khi verify
    /// luồng portable: uninstall.ps1 xong TextVN vẫn nằm trong cả `vi` lẫn
    /// `en-US`). Chỉ xoá VALUE của TIP, giữ nguyên ngôn ngữ.
    fn remove_modern_language_list() {
        for (tag, langid) in [("vi", LANGID_VI), ("en-US", LANGID_EN)] {
            let key = format!("Control Panel\\International\\User Profile\\{tag}");
            let value = format!("{langid:04X}:{{{}}}{{{}}}", CLSID_INNER, PROFILE_INNER);
            let _ = delete_reg_value(HKEY_CURRENT_USER, &key, &value);
        }
        broadcast_international();
    }

    const USER_PROFILE_KEY: &str = r"Control Panel\International\User Profile";

    /// Value bàn phím TextVN trong `User Profile\<tag>`.
    fn textvn_profile_value(tag: &str) -> String {
        let langid = if tag.eq_ignore_ascii_case("vi") {
            LANGID_VI
        } else {
            LANGID_EN
        };
        format!("{langid:04X}:{{{}}}{{{}}}", CLSID_INNER, PROFILE_INNER)
    }

    fn languages_added_marker_path() -> Option<PathBuf> {
        std::env::var_os("APPDATA")
            .filter(|v| !v.is_empty())
            .map(|d| PathBuf::from(d).join("TextVN").join(LANGUAGES_ADDED_MARKER))
    }

    fn read_languages_added() -> Vec<String> {
        languages_added_marker_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|c| parse_languages_marker(&c))
            .unwrap_or_default()
    }

    /// Danh sách ngôn ngữ của user (`User Profile\Languages`).
    fn user_languages() -> Option<Vec<String>> {
        reg_read_multi_sz(HKEY_CURRENT_USER, USER_PROFILE_KEY, "Languages")
    }

    /// R2-100: ghi nhận ngôn ngữ mà lần `register` này thêm vào danh sách của user
    /// (`before` = danh sách chụp TRƯỚC `InstallLayoutOrTip`). Gộp với marker cũ.
    fn record_languages_added(before: &[String]) {
        let missing = languages_missing(before, &PROFILE_LANGUAGE_TAGS);
        if missing.is_empty() {
            return;
        }
        let mut added = read_languages_added();
        for tag in missing {
            if !added.contains(&tag) {
                say(&format!(
                    "  Ngôn ngữ {tag} chưa có trong danh sách của user — TextVN thêm (gỡ cài đặt sẽ bỏ lại)"
                ));
                added.push(tag);
            }
        }
        if let Some(path) = languages_added_marker_path() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&path, added.join("\n") + "\n");
        }
    }

    /// R2-100: value của từng ngôn ngữ TextVN đã thêm, chụp TRƯỚC khi gỡ TIP.
    fn snapshot_added_languages() -> Vec<(String, Vec<String>)> {
        read_languages_added()
            .into_iter()
            .map(|tag| {
                let names =
                    reg_value_names(HKEY_CURRENT_USER, &format!("{USER_PROFILE_KEY}\\{tag}"));
                (tag, names)
            })
            .collect()
    }

    /// R2-100: bỏ hẳn ngôn ngữ do TextVN thêm khi người dùng không gắn bàn phím nào khác
    /// cho nó — kể cả bàn phím Windows tự gắn lúc TIP (bàn phím cuối) bị gỡ. Ngôn ngữ có
    /// bàn phím khác của người dùng thì giữ. Xong thì bỏ marker.
    fn remove_added_languages(snapshot: &[(String, Vec<String>)]) {
        if snapshot.is_empty() {
            return;
        }
        for (tag, before) in snapshot {
            let key = format!("{USER_PROFILE_KEY}\\{tag}");
            if !added_language_removable(before, &textvn_profile_value(tag)) {
                say(&format!(
                    "  Ngôn ngữ {tag}: người dùng có bàn phím khác → giữ"
                ));
                continue;
            }
            let list = user_languages().unwrap_or_default();
            let listed = list.iter().any(|l| l.trim().eq_ignore_ascii_case(tag));
            let next = languages_without(&list, tag);
            if listed && next.len() == list.len() {
                say(&format!(
                    "  Ngôn ngữ {tag} là ngôn ngữ duy nhất của user → giữ"
                ));
                continue;
            }
            for name in reg_value_names(HKEY_CURRENT_USER, &key) {
                let auto_added = is_input_method_value(&name)
                    && !before.iter().any(|b| b.eq_ignore_ascii_case(&name));
                if auto_added {
                    // Vòng 16 (audit A1): value name dạng `042A:{…}{…}` KHÔNG có
                    // tiền tố `0x` — ILOT spec chuẩn là `0x{lang:04X}:…` (xem
                    // `layout_spec`). Chuẩn hoá trước khi gọi, nếu không ILOT
                    // có thể FALSE âm thầm và bàn phím tự gắn không được gỡ.
                    let spec = if name
                        .get(..2)
                        .map(|p| p.eq_ignore_ascii_case("0x"))
                        .unwrap_or(false)
                    {
                        name.clone()
                    } else {
                        format!("0x{name}")
                    };
                    call_layout_or_tip_spec(&spec, ILOT_UNINSTALL, "UNINSTALL (Windows tự gắn)");
                }
            }
            if listed {
                let _ = set_reg_value(
                    HKEY_CURRENT_USER,
                    USER_PROFILE_KEY,
                    Some("Languages"),
                    RegValue::MultiSz(&next),
                );
            }
            let _ = delete_tree(HKEY_CURRENT_USER, &key);
            say(&format!(
                "  Ngôn ngữ {tag} do TextVN thêm → đã bỏ khỏi danh sách ngôn ngữ"
            ));
        }
        if let Some(path) = languages_added_marker_path() {
            let _ = std::fs::remove_file(path);
        }
        broadcast_international();
    }

    /// Vòng 14 (Zalo 32-bit): đường dẫn registry cho **view 32-bit (WOW64)**.
    /// App x86 (Zalo, Office/Notepad++ 32-bit) đọc COM/CTF ở view này —
    /// nền tảng không redirect tự động cho path ta tự ghi. Dùng prefix
    /// `WOW6432Node` tường minh để tái dùng nguyên bộ helper set/delete.
    fn wow_clsid_key() -> String {
        format!("Software\\Classes\\WOW6432Node\\CLSID\\{CLSID_STR}")
    }
    fn wow_ctf_tip_key() -> String {
        format!("Software\\WOW6432Node\\Microsoft\\CTF\\TIP\\{CLSID_STR}")
    }
    fn wow_ctf_profile_key(lang: u16) -> String {
        format!(
            "{}\\LanguageProfile\\0x{:08x}\\{}",
            wow_ctf_tip_key(),
            lang,
            PROFILE_STR
        )
    }
    fn wow_ctf_category_keys(cat: &str) -> [String; 2] {
        let tip = wow_ctf_tip_key();
        [
            format!(r"{tip}\Category\Category\{cat}\{CLSID_STR}"),
            format!(r"{tip}\Category\Item\{CLSID_STR}\{cat}"),
        ]
    }

    /// Vòng 14: mirror đăng ký sang view 32-bit — DLL x86 (`textvn-tsf-x86.dll`
    /// nằm cạnh DLL 64-bit) + CTF TIP/profile/category. Best-effort: gói cũ
    /// không có DLL x86 → bỏ qua không fail.
    fn register_wow64_mirror(dll_path: &Path, scope: Scope) -> i32 {
        let Some(dir) = dll_path.parent() else {
            return 0;
        };
        let x86 = dir.join("textvn-tsf-x86.dll");
        if !x86.is_file() {
            say("  WOW64 mirror: thiếu textvn-tsf-x86.dll — bỏ qua (gói cũ, app x86 không dùng được TIP)");
            return 0;
        }
        let x86_s = x86.to_string_lossy().to_string();
        let root = scope.root();
        let clsid = wow_clsid_key();
        let inproc = format!(r"{clsid}\InprocServer32");
        let icon = icon_path(dll_path);
        let mut ok = set_reg_value(root, &clsid, None, RegValue::Sz("TextVN TSF"));
        ok &= set_reg_value(root, &inproc, None, RegValue::Sz(&x86_s));
        ok &= set_reg_value(
            root,
            &inproc,
            Some("ThreadingModel"),
            RegValue::Sz("Apartment"),
        );
        // Vòng 16 (audit A2): CTF KHÔNG mirror cho Scope::User — HKCU\Software
        // (trừ Classes) là registry SHARED giữa 2 view, cây `HKCU\Software\WOW
        // 6432Node\Microsoft\CTF\TIP` là đường không bao giờ được đọc. Scope
        // Machine thì HKLM\Software bị redirect thật → mirror là cần thiết.
        if scope == Scope::Machine {
            for (_, lang) in REGISTER_LANGS {
                let key = wow_ctf_profile_key(lang);
                ok &= set_reg_value(root, &key, Some("Description"), RegValue::Sz("TextVN"));
                ok &= set_reg_value(root, &key, Some("IconFile"), RegValue::Sz(&icon));
                ok &= set_reg_value(root, &key, Some("IconIndex"), RegValue::Dword(0));
                ok &= set_reg_value(root, &key, Some("Enable"), RegValue::Dword(1));
            }
            for cat in [
                CAT_TIP_KEYBOARD,
                CAT_IMMERSIVE,
                CAT_SYSTRAY,
                CAT_DISPLAY_ATTRIBUTE_PROVIDER,
            ] {
                for key in wow_ctf_category_keys(cat) {
                    ok &= set_reg_value(root, &key, None, RegValue::None);
                }
            }
        }
        say(&format!(
            "  WOW64 mirror (app x86: Zalo/Office 32-bit) → {}",
            if ok { "OK" } else { "FAIL" }
        ));
        if ok {
            0
        } else {
            1
        }
    }

    /// Vòng 14: xoá mirror 32-bitView khi gỡ (cả 2 scope — HKCU do unregister
    /// user, HKLM do unregister machine/elevated).
    /// Vòng 16 (audit A2): CTF chỉ mirror ở Machine — unregister User chỉ xoá
    /// COM WOW64; unregister Machine xoá cả hai.
    fn unregister_wow64_mirror(scope: Scope) {
        let root = scope.root();
        let _ = delete_tree(root, &wow_clsid_key());
        if scope == Scope::Machine {
            let _ = delete_tree(root, &wow_ctf_tip_key());
        }
    }

    /// R2-30: chỉ xoá mirror WOW64 của `scope` khi DLL x86 đăng ký nằm dưới một
    /// trong `dirs` (hoặc đã mồ côi) — dùng khi đăng ký 64-bit thuộc bản khác.
    pub fn unregister_wow64_mirror_if_owned(scope: Scope, dirs: &[String]) {
        let inproc = format!(r"{}\InprocServer32", wow_clsid_key());
        let server = reg_read_string(scope.root(), &inproc);
        let exists = server
            .as_deref()
            .is_some_and(|p| Path::new(p.trim().trim_matches('"')).is_file());
        if server.is_some() && registration_owned_by_dir(server.as_deref(), exists, dirs) {
            unregister_wow64_mirror(scope);
            say("  WOW64 mirror thuộc thư mục đang gỡ → đã xoá");
        }
    }

    /// R2-30: đăng ký TIP 64-bit của `scope` có thuộc `dirs` không. User: đăng ký hiện
    /// hành (HKCU che HKLM) — profile per-user bật cho cả bản cài máy, chỉ gỡ khi nó
    /// thuộc thư mục đang gỡ. Machine: chỉ HKLM (R2-93) — override HKCU trỏ bản khác
    /// không được làm bộ gỡ bản máy bỏ sót HKLM trỏ vào thư mục sắp xoá.
    pub fn registration_owned_by(scope: Scope, dirs: &[String]) -> bool {
        let inproc = format!(r"{}\InprocServer32", clsid_key());
        let server = match scope {
            Scope::Machine => reg_read_string(HKEY_LOCAL_MACHINE, &inproc),
            Scope::User => reg_read_string(HKEY_CURRENT_USER, &inproc)
                .or_else(|| reg_read_string(HKEY_LOCAL_MACHINE, &inproc)),
        };
        let exists = server
            .as_deref()
            .is_some_and(|p| Path::new(p.trim().trim_matches('"')).is_file());
        registration_owned_by_dir(server.as_deref(), exists, dirs)
    }

    /// Program Files / Program Files (x86) theo **known folder** (registry HKLM do
    /// hệ thống quản lý) — KHÔNG đọc biến môi trường: `%ProgramFiles%` người dùng
    /// tự đặt được qua `HKCU\Environment` (R2-03/R2-15).
    pub fn program_files_roots() -> Vec<String> {
        use windows::Win32::UI::Shell::{
            FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86, SHGetKnownFolderPath, KF_FLAG_DEFAULT,
        };
        let mut roots = Vec::new();
        for id in [FOLDERID_ProgramFiles, FOLDERID_ProgramFilesX86] {
            // SAFETY: GUID hằng hợp lệ; chuỗi trả về được giải phóng bằng CoTaskMemFree.
            let Ok(raw) = (unsafe { SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) }) else {
                continue;
            };
            // SAFETY: `raw` là chuỗi NUL-terminated do shell cấp, còn sống tới CoTaskMemFree.
            let text = unsafe { raw.to_string() }.ok();
            // SAFETY: con trỏ do SHGetKnownFolderPath cấp phát bằng CoTaskMemAlloc.
            unsafe { CoTaskMemFree(Some(raw.0 as *const core::ffi::c_void)) };
            if let Some(text) = text.filter(|t| !t.is_empty()) {
                let canonical = std::fs::canonicalize(&text)
                    .map(|c| c.to_string_lossy().into_owned())
                    .unwrap_or(text);
                roots.push(canonical);
            }
        }
        roots
    }

    /// Liệt kê tên subkey của `path` (một mức). Lỗi mở/liệt kê → rỗng.
    fn enum_subkeys(root: HKEY, path: &str) -> Vec<String> {
        let subkey = wide(path);
        let mut key = HKEY::default();
        // SAFETY: key mở chỉ để liệt kê; đóng ngay trước khi trả về.
        if unsafe { RegOpenKeyExW(root, PCWSTR(subkey.as_ptr()), Some(0), KEY_READ, &mut key) }
            != ERROR_SUCCESS
        {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut idx = 0u32;
        loop {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            // SAFETY: buffer `name`/`len` khớp; API ghi tối đa len-1 ký tự + nul.
            let status = unsafe {
                RegEnumKeyExW(
                    key,
                    idx,
                    Some(PWSTR(name.as_mut_ptr())),
                    &mut len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if status != ERROR_SUCCESS {
                break;
            }
            out.push(String::from_utf16_lossy(&name[..len as usize]));
            idx += 1;
        }
        let _ = unsafe { RegCloseKey(key) };
        out
    }

    /// Vòng 13: xoá value `Default` của các assembly CTF còn trỏ vào TIP
    /// TextVN (Windows ghi khi TextVN trở thành bộ gõ mặc định của một ngôn
    /// ngữ — ActivateLanguageProfile). Trả số value đã xoá.
    fn remove_ctf_assembly_defaults(root: HKEY, assemblies_path: &str) -> usize {
        // {34745C63-B2F0-4784-8B67-5E12C8701A31} = assembly "bàn phím mặc định"
        // của Windows; value `Default` dưới nó cho biết TIP nào là mặc định.
        const DEFAULT_ASSEMBLY: &str = "{34745C63-B2F0-4784-8B67-5E12C8701A31}";
        let mut removed = 0usize;
        for lang in enum_subkeys(root, assemblies_path) {
            let asm_key = format!("{assemblies_path}\\{lang}\\{DEFAULT_ASSEMBLY}");
            if let Some(v) = reg_read_named(root, &asm_key, "Default") {
                if v.contains(CLSID_INNER) && delete_reg_value(root, &asm_key, "Default") {
                    removed += 1;
                    say(&format!("  Đã xoá ghost Assemblies Default: {asm_key}"));
                }
            }
        }
        removed
    }

    /// Vòng 13: xoá `InputMethodOverride` khi còn trỏ TIP TextVN (Windows ghi
    /// khi TextVN là IME override mặc định). `false` = không có/không khớp.
    fn remove_input_method_override() -> bool {
        let path = r"Control Panel\International\User Profile";
        match reg_read_named(HKEY_CURRENT_USER, path, "InputMethodOverride") {
            Some(v) if v.contains(CLSID_INNER) => {
                delete_reg_value(HKEY_CURRENT_USER, path, "InputMethodOverride")
            }
            _ => false,
        }
    }

    /// Windows đã nhận profile để dùng cho một ngôn ngữ chưa. Đây là kiểm tra
    /// sau `InstallLayoutOrTip`, không chỉ là kiểm tra key registry có tồn tại.
    fn profile_is_enabled(lang: u16) -> bool {
        if !com_init() {
            return false;
        }
        // SAFETY: COM được khởi tạo ở trên; interface do hệ thống cấp.
        unsafe {
            CoCreateInstance::<_, ITfInputProcessorProfiles>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            )
            .and_then(|profiles| profiles.IsEnabledLanguageProfile(&CLSID_TIP, lang, &PROFILE_GUID))
            .map(|enabled| enabled.as_bool())
            .unwrap_or(false)
        }
    }

    /// TextVN có đang là profile ĐANG ĐƯỢC CHỌN (active) không?
    /// KHÁC `profile_is_enabled` (chỉ nghĩa "được phép dùng"): người dùng có thể
    /// đang chọn bàn phím khác (MS Việt / US) — khi đó toggle mode TextVN cần
    /// ActivateProfile thật để chuyển bộ gõ active, không phải no-op.
    /// Dùng `GetActiveLanguageProfile` (trả GUID profile đang hoạt động của TIP).
    fn active_profile_is_textvn() -> bool {
        active_profile_lang().is_some()
    }

    /// Mã ngôn ngữ của hồ sơ TextVN đang được chọn, hoặc `None` nếu bộ gõ đang chọn là của hãng khác.
    fn active_profile_lang() -> Option<u16> {
        if !com_init() {
            return None;
        }
        // SAFETY: COM được khởi tạo ở trên; interface do hệ thống cấp.
        unsafe {
            CoCreateInstance::<_, ITfInputProcessorProfiles>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            )
            .and_then(|prof| {
                let mut langid: u16 = 0;
                let mut guid = GUID::from_u128(0);
                prof.GetActiveLanguageProfile(&CLSID_TIP, &mut langid, &mut guid)
                    .map(|_| (langid, guid))
            })
            .ok()
            .filter(|(_, guid)| *guid == PROFILE_GUID)
            .map(|(langid, _)| langid)
        }
    }

    fn profile_metadata_ok(lang: u16) -> bool {
        let key = ctf_profile_key(lang);
        // Profile do API machine-wide tạo không luôn có `Enable` dưới HKLM;
        // fallback per-user của TextVN thì phải có nó và đặt thành 1.
        let user_ok = reg_key_exists(HKEY_CURRENT_USER, &key)
            && reg_read_dword(HKEY_CURRENT_USER, &key, "Enable").is_some_and(|v| v != 0);
        user_ok || reg_key_exists(HKEY_LOCAL_MACHINE, &key)
    }

    fn registration_metadata_ok() -> bool {
        REGISTER_LANGS
            .iter()
            .all(|(_, lang)| profile_metadata_ok(*lang))
    }

    fn machine_profile_metadata_ok() -> bool {
        REGISTER_LANGS
            .iter()
            .all(|(_, lang)| reg_key_exists(HKEY_LOCAL_MACHINE, &ctf_profile_key(*lang)))
    }

    pub fn do_register(dll_path: &Path, no_taskbar: bool, scope: Scope) -> i32 {
        say(&format!("=== TextVN register ({}) ===", scope.label()));
        let dll_s = dll_path.to_string_lossy().to_string();
        say(&format!("DLL: {dll_s}"));

        // Bước 1: COM server (bắt buộc — thiếu thì TSF không tạo được TIP).
        let root = scope.root();
        let k = clsid_key();
        let inproc = format!(r"{k}\InprocServer32");
        // Setup đã đăng ký COM/profile ở HKLM rồi gọi `register` trong token
        // người dùng gốc để thêm layout. Không ghi lại COM dưới HKCU ở bước
        // này: nếu UAC dùng một admin khác, uninstaller elevated không thể
        // xóa HKCU của người dùng gốc và sẽ để DLL override trỏ file đã xóa.
        // Portable ở đường dẫn khác vẫn được đăng ký per-user như trước.
        let activate_machine_for_user = scope == Scope::User
            && machine_profile_metadata_ok()
            && reg_read_string(HKEY_LOCAL_MACHINE, &inproc)
                .is_some_and(|p| p.eq_ignore_ascii_case(&dll_s) && Path::new(&p).is_file());
        if activate_machine_for_user {
            say("  Dùng COM/profile HKLM; dọn override TextVN HKCU cũ trước khi bật cho user");
            if !vi_substitute_layout_ok() {
                say("  WARN: hồ sơ máy vi-VN từ bản cũ chưa có SubstituteLayout US (E262) — chạy lại bộ cài hoặc `textvn-cli register --scope machine` để cập nhật");
            }
            if !(delete_tree(HKEY_CURRENT_USER, &k)
                & delete_tree(HKEY_CURRENT_USER, &ctf_tip_key()))
            {
                say("FAIL: không dọn được override TSF per-user cũ");
                return 1;
            }
            // Vòng 16 (audit A8): mirror WOW64 per-user của bản cũ (nếu có) cũng
            // phải dọn — không thì còn rác trỏ DLL đã xoá (đường chết nhưng gây
            // nhiễu chẩn đoán).
            unregister_wow64_mirror(Scope::User);
        }
        // COM per-user (HKCU\Software\Classes\CLSID) override HKLM cho user
        // hiện tại: đăng ký machine trên máy từng đăng ký per-user (portable
        // cũ, DLL đã xoá) sẽ bị key cũ che — TSF vẫn nạp DLL không tồn tại.
        // Xoá override HKCU trước khi ghi HKLM.
        if scope == Scope::Machine && reg_key_exists(HKEY_CURRENT_USER, &k) {
            say("  Xoá override per-user HKCU\\Software\\Classes\\CLSID trước khi đăng ký machine");
            if !delete_tree(HKEY_CURRENT_USER, &k) {
                // Per-user COM override HKLM: key cũ còn thì TSF vẫn nạp DLL
                // chết dù HKLM ghi đúng — không được coi là đăng ký thành công.
                say("FAIL: không xoá được override per-user — xoá tay HKCU\\Software\\Classes\\CLSID\\{CLSID} rồi chạy lại");
                return 3;
            }
        }
        let ok = activate_machine_for_user
            || (set_reg_value(root, &k, None, RegValue::Sz("TextVN TSF"))
                && set_reg_value(root, &inproc, None, RegValue::Sz(&dll_s))
                && set_reg_value(
                    root,
                    &inproc,
                    Some("ThreadingModel"),
                    RegValue::Sz("Apartment"),
                ));
        if !ok {
            if scope == Scope::Machine {
                say(&format!(
                    "FAIL: RegCreateKeyExW không ghi được {}\\{k} — chạy lại với quyền Administrator",
                    scope.label()
                ));
                return 3;
            }
            say(&format!(
                "FAIL: RegCreateKeyExW không ghi được {} — \
                 nguyên nhân thật ở dòng \"Registry create\" phía trên",
                clsid_registry_key()
            ));
            return 1;
        }
        say(&format!(
            "  COM server {} → OK",
            if activate_machine_for_user {
                "HKLM"
            } else {
                scope.label()
            }
        ));

        if !com_init() {
            say("!! CoInitializeEx fail");
            return 1;
        }

        if !activate_machine_for_user {
            for dll in companion_dlls_for_acl(dll_path, is_arm64_host()) {
                grant_appcontainer_read(&dll);
            }
        }

        // Bước 2: profile + category. Mỗi bước độc lập — bản trước dừng ở
        // `Register()?` (HKLM) nên cài per-user KHÔNG bao giờ tới InstallLayoutOrTip.
        let icon = icon_path(dll_path);
        let (api_profiles_ok, api_categories_ok) = if activate_machine_for_user {
            (true, true)
        } else {
            register_with_tsf_api("TextVN", &icon)
        };
        // Machine install khong duoc thanh cong nho metadata HKCU fallback
        // tu ban portable cu. Profile va category phai duoc TSF API ghi HKLM.
        if scope == Scope::Machine && (!api_profiles_ok || !machine_profile_metadata_ok()) {
            say("FAIL: đăng ký profile/category TSF phạm vi máy chưa hoàn tất");
            return 3;
        }
        let (profiles_ok, used_ctf_fallback) = if should_write_hkcu_ctf_fallback(
            scope == Scope::Machine,
            activate_machine_for_user,
            api_profiles_ok,
        ) {
            (register_ctf_per_user("TextVN", &icon), true)
        } else {
            (true, false)
        };
        let categories_need_hkcu_fallback = !api_categories_ok;
        if !profiles_ok || !registration_metadata_ok() {
            say("FAIL: profile TSF chưa được đăng ký đầy đủ");
            return if scope == Scope::Machine { 3 } else { 1 };
        }

        // HKLM thuộc máy; layout list và ActivateProfile thuộc *user session*.
        // Khi UAC yêu cầu thông tin của một admin khác, làm hai bước sau trong
        // token admin sẽ kích hoạt sai tài khoản và có thể fail trước khi setup
        // kịp gọi ExecAsOriginalUser cho người dùng gốc.
        if scope == Scope::Machine {
            // R2-35: mirror WOW64 (COM 32-bit + CTF) cũng phải ghi ở HKLM — trước
            // đây nhánh máy return trước bước này nên app x86 (Zalo, Office 32-bit)
            // của các tài khoản khác không bao giờ thấy TIP. Best-effort như scope
            // user: thiếu DLL x86 (gói cũ) không làm hỏng đăng ký máy.
            if register_wow64_mirror(dll_path, Scope::Machine) != 0 {
                say("  WARN: mirror WOW64 (HKLM) chưa hoàn tất — app x86 có thể chưa thấy TIP");
            }
            say("=== Đăng ký TSF phạm vi máy hoàn tất; kích hoạt user ở bước riêng. ===");
            return 0;
        }

        // E65: khi RegisterCategory API không ghi được HKLM (bản portable/per-user
        // trên Windows 11 Enterprise 23H2), PHẢI ghi sẵn category HKCU (nhất là
        // GUID_TFCAT_TIP_KEYBOARD) TRƯỚC khi gọi InstallLayoutOrTip — nếu không,
        // `input.dll` nhìn vào CLSID chưa có category bàn phím và trả FALSE ngay.
        // Sau ILOT vẫn ghi lại lần 2 (bên dưới) phòng ILOT ghi đè cây CTF.
        if categories_need_hkcu_fallback {
            register_ctf_categories_per_user();
        }

        // Bước 3: danh sách bàn phím của user (HKCU, không cần admin).
        // VI và EN ĐỀU DEFPROFILE — layout EN KHÔNG phải dup: app có ngôn ngữ
        // nhập en-US (Notepad/runner/máy tiếng Anh) chỉ nhận TextVN qua profile
        // EN; bỏ nó = gõ raw trong mọi app EN (repro CI fecf245 2026-10-02:
        // "got dduocj" thay vì "được "). KHÔNG uninstall trước khi thêm: ILOT
        // UNINSTALL deactivate TIP cho phiên và ActivateProfile phục hồi không
        // phải lúc nào cũng OK (0x80004005 đã biết) — cùng lỗi ở 5269ae1.
        // R2-100: danh sách ngôn ngữ TRƯỚC khi InstallLayoutOrTip tự thêm ngôn ngữ thiếu.
        let languages_before = if no_taskbar { None } else { user_languages() };
        let layouts_ok = if no_taskbar {
            call_layout_or_tip(LANGID_VI, ILOT_UNINSTALL, "UNINSTALL")
                && call_layout_or_tip(LANGID_EN, ILOT_UNINSTALL, "UNINSTALL")
        } else {
            let vi_ok = install_layout_with_fallback(LANGID_VI);
            let en_ok = install_layout_with_fallback(LANGID_EN);
            if vi_ok && !en_ok {
                say("  WARN: không thêm được profile cho ngôn ngữ EN (best-effort) — VI vẫn dùng được");
            } else if !vi_ok && en_ok {
                say("  WARN: không thêm được profile cho ngôn ngữ VI — vẫn dùng được qua profile EN (Win+Space)");
            }
            layout_install_accepted(vi_ok, en_ok)
        };
        // Danh sách ngôn ngữ hiện đại (nguồn Win+Space trên Win10/11) — bắt
        // buộc, xem doc `ensure_modern_language_list`. Idempotent; ghi cả khi
        // ILOT thất bại trên Enterprise 23H2 để người dùng vẫn có thể chọn tay
        // hoặc thấy trạng thái nhất quán sau khi cài lại.
        if !no_taskbar {
            ensure_modern_language_list();
            if layouts_ok {
                if let Some(before) = &languages_before {
                    record_languages_added(before);
                }
            }
        }

        if used_ctf_fallback {
            // Spike doc (tsf-registration-spike.md): cập nhật input list có thể
            // reset enabled flag → ghi lại Enable=1 SAU InstallLayoutOrTip,
            // trước hậu kiểm `profile_metadata_ok`.
            for (_, lang) in REGISTER_LANGS {
                set_reg_value(
                    HKEY_CURRENT_USER,
                    &ctf_profile_key(lang),
                    Some("Enable"),
                    RegValue::Dword(1),
                );
            }
        }
        if categories_need_hkcu_fallback {
            // API RegisterCategory thất bại (không admin): ghi lại category per-user
            // SAU ILOT — ILOT có thể xoá key category ghi trước đó (repro 2026-10-02),
            // mất category display-attribute provider = gạch chân không tắt được.
            register_ctf_categories_per_user();
        }
        if !layouts_ok {
            let _ = register_wow64_mirror(dll_path, scope);
            say("FAIL: Windows không thêm được TextVN vào danh sách bàn phím (InstallLayoutOrTip)");
            return 1;
        }
        if !no_taskbar {
            sync_vi_substitute_layout_for_user();
            // Không chụp được danh sách trước khi đăng ký → coi như người dùng đã có tiếng Việt.
            let vi_before = languages_before
                .as_deref()
                .is_none_or(languages_have_vietnamese);
            remove_stale_vn_keyboard(vi_before, true);
        }

        // Bước 4: kích hoạt ngay cho session. Tiến trình không có ngữ cảnh nhập
        // tương tác (CLI ẩn console do setup im lặng chạy) nhận E_FAIL dù đăng ký
        // đã đủ — CI windows-package: `ActivateProfile(VI) → 0x80004005` chỉ khi
        // chạy từ setup. Bản thường: TextVN đã nằm trong danh sách bàn phím
        // (DEFPROFILE), tray/Win+Space kích hoạt sau → chỉ cảnh báo. Bản tray-only
        // (`--no-taskbar`) không có mục trong danh sách → kích hoạt là bắt buộc.
        // E184: không có profile HKLM thì Windows không bao giờ nạp TextVN, dù HKCU đủ — nói thẳng
        // nguyên nhân và cách duy nhất (cài phạm vi máy một lần), thay vì "Dùng Win+Space".
        let needs_machine = tsf_needs_machine_registration(
            scope == Scope::Machine,
            api_profiles_ok,
            machine_profile_metadata_ok(),
        );
        let activated = activate_for_session(None);
        if !activated {
            if no_taskbar {
                say("FAIL: Windows không kích hoạt được profile TextVN cho phiên hiện tại");
                return 1;
            }
            if needs_machine {
                say(NEEDS_MACHINE_REGISTRATION_MSG);
            } else {
                say("  WARN: chưa kích hoạt được cho phiên này — chọn TextVN bằng Win+Space hoặc mở TextVN");
            }
        }

        // `--no-taskbar` chủ động gỡ layout khỏi danh sách; không đòi hỏi
        // IsEnabledLanguageProfile trong trường hợp dành riêng cho tray.
        // Hậu kiểm bắt buộc VI; EN chỉ là thông tin (máy không có en-US vẫn
        // gõ được tiếng Việt — fail cứng EN là sai, đã từng chặn đăng ký).
        if !no_taskbar {
            if !registration_ok() {
                say("FAIL: hậu kiểm đăng ký TSF không đạt");
                return 1;
            }
            if !profile_is_enabled(LANGID_EN) {
                say("  WARN: profile EN chưa bật (máy có thể không có ngôn ngữ en-US) — VI vẫn dùng được");
            }
        }

        // Vòng 14 (Zalo 32-bit): mirror đăng ký sang view 32-bit (WOW6432Node)
        // — Zalo PC, Office/Notepad++ x86 là tiến trình 32-bit, không thể nạp
        // DLL 64-bit (ERROR_BAD_EXE_FORMAT 193) và COM 32-bit đọc view
        // WOW6432Node (đo thật: view đó trống hoàn toàn). Best-effort: thiếu
        // textvn-tsf-x86.dll (gói cũ) → bỏ qua, không fail đăng ký.
        let mirror = register_wow64_mirror(dll_path, scope);
        if mirror != 0 {
            say("  WARN: mirror WOW64 chưa hoàn tất — app x86 có thể chưa thấy TIP");
        }

        if no_taskbar {
            say("=== Đăng ký hoàn tất (tray-only, profile đã được kích hoạt). ===");
        } else if needs_machine && !activated {
            // Exit 0 giữ nguyên luồng khay (B7): khay chạy `activate`, rồi đề nghị UAC (bản cài ở
            // Program Files) hoặc báo cách xử lý (portable) — chỉ dòng kết không còn nói "hoàn tất".
            say("=== Đã ghi cho tài khoản này, nhưng Windows chưa nhận bộ gõ TSF: TextVN dùng chế độ tương thích (hook) hoặc hỏi UAC một lần. ===");
        } else {
            say("=== Đăng ký hoàn tất. Dùng Win+Space để chọn TextVN. ===");
        }
        0
    }

    /// Vòng 16 (audit A13) + R2-104: gỡ máy (machine unregister) dọn ghost TSF
    /// trong hive của mọi user ĐANG ĐĂNG NHẬP — fast user switching/RDP, và cả
    /// user gốc khi admin gỡ hộ (A6: `[UninstallRun]` chạy bằng token admin nên
    /// HKCU của nó là của admin). Còn sót thì user đó giữ COM override trỏ DLL đã
    /// xoá: TextVN "chết" trong danh sách bàn phím của họ.
    ///
    /// R2-104: bản A13 đầu tiên KHÔNG dọn được gì — subkey dựng dạng `\<sid>\…`
    /// (Registry API trả ERROR_BAD_PATHNAME 161 cho `\` đầu; probe 2026-10-11).
    /// Nhánh `RegLoadKey` NTUSER.DAT cho user chưa đăng nhập cũng chưa từng chạy
    /// (thiếu SeBackup/SeRestore đã bật, mount lồng `TextVNCleanup\<sid>`, COM
    /// per-user nằm ở UsrClass.dat không được nạp) và đã được BỎ: nạp hive của
    /// người khác trong bộ gỡ mà unload hỏng (handle còn mở) thì hive bị khoá tới
    /// khi khởi động lại — user đó đăng nhập vào profile TẠM. Rủi ro lớn hơn lợi
    /// ích (dọn một mục bàn phím chết). Hive chưa nạp: ghi log, giữ nguyên.
    fn unregister_cleanup_all_users() {
        const PROFILE_LIST: &str = r"Software\Microsoft\Windows NT\CurrentVersion\ProfileList";
        let sids = enum_subkeys(HKEY_LOCAL_MACHINE, PROFILE_LIST);
        let mut cleaned = 0usize;
        let mut offline = 0usize;
        for sid in sids.iter().filter(|s| !is_service_profile_sid(s)) {
            if !reg_key_exists(HKEY_USERS, sid) {
                offline += 1;
                continue;
            }
            unregister_cleanup_user_hive(sid);
            cleaned += 1;
        }
        say(&format!(
            "  Dọn ghost TSF trong {cleaned} hive user đang đăng nhập; {offline} hive chưa nạp được giữ nguyên"
        ));
    }

    /// Dọn các key/value TIP TextVN trong hive MỘT user đang nạp (`HKU\<sid>`).
    fn unregister_cleanup_user_hive(sid: &str) {
        for key in user_hive_tip_keys(sid) {
            let _ = delete_tree(HKEY_USERS, &key);
        }
        // Modern language list: value entries trỏ CLSID + InputMethodOverride.
        let up = user_hive_profile_key(sid);
        let names_tip = |name: &str| name.to_ascii_uppercase().contains(CLSID_INNER);
        for name in reg_value_names(HKEY_USERS, &up) {
            if names_tip(&name) {
                let _ = delete_reg_value(HKEY_USERS, &up, &name);
            }
        }
        let override_name = "InputMethodOverride";
        if let Some(v) = reg_read_named(HKEY_USERS, &up, override_name) {
            if names_tip(&v) {
                let _ = delete_reg_value(HKEY_USERS, &up, override_name);
            }
        }
        for tag in PROFILE_LANGUAGE_TAGS {
            let key = format!(r"{up}\{tag}");
            for name in reg_value_names(HKEY_USERS, &key) {
                if names_tip(&name) {
                    let _ = delete_reg_value(HKEY_USERS, &key, &name);
                }
            }
        }
    }

    pub fn do_unregister(scope: Scope) -> i32 {
        say(&format!("=== TextVN unregister ({}) ===", scope.label()));

        // R2-100: chụp bàn phím của các ngôn ngữ TextVN đã thêm TRƯỚC khi gỡ TIP —
        // Windows tự gắn bàn phím mặc định khi bỏ bàn phím cuối của một ngôn ngữ.
        let added_languages = snapshot_added_languages();

        // Bước 1: gỡ khỏi danh sách layout của user — tránh ghost keyboard.
        call_layout_or_tip(LANGID_VI, ILOT_UNINSTALL, "UNINSTALL");
        call_layout_or_tip(LANGID_EN, ILOT_UNINSTALL, "UNINSTALL");

        // Bước 2: profile/category qua API (HKLM; user thường sẽ FAIL — vô hại).
        if com_init() {
            // SAFETY: COM đã init; interface do CoCreateInstance cấp.
            unsafe {
                if let Ok(cat) = CoCreateInstance::<_, ITfCategoryMgr>(
                    &CLSID_TF_CategoryMgr,
                    None,
                    CLSCTX_INPROC_SERVER,
                ) {
                    for guid in [
                        GUID_TFCAT_TIP_KEYBOARD,
                        GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
                        GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
                        GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER,
                    ] {
                        let _ = cat.UnregisterCategory(&CLSID_TIP, &guid, &CLSID_TIP);
                    }
                }
                if let Ok(mgr) = CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
                    &CLSID_TF_InputProcessorProfiles,
                    None,
                    CLSCTX_INPROC_SERVER,
                ) {
                    for lang in [LANGID_VI, LANGID_EN] {
                        let _ = mgr.UnregisterProfile(&CLSID_TIP, lang, &PROFILE_GUID, 0);
                    }
                }
                if let Ok(prof) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
                    &CLSID_TF_InputProcessorProfiles,
                    None,
                    CLSCTX_INPROC_SERVER,
                ) {
                    match prof.Unregister(&CLSID_TIP) {
                        Ok(()) => say("  Profiles.Unregister → OK"),
                        Err(e) => say(&format!("  Profiles.Unregister → {:#010x}", e.code().0)),
                    }
                }
            }
        }

        // Bước 3: registry của chính TextVN. Xoá HKLM CTF TIP khi scope machine
        // (API UnregisterProfile fail im lặng nếu không admin — key machine sót
        // là ghost registration mà hậu kiểm vẫn thấy qua fallback HKLM).
        // `&` (không phải `&&`): delete fail vẫn thử xoá nốt các key còn lại —
        // short-circuit từng bỏ qua CTF TIP HKLM trên path lỗi (audit vòng 2).
        // Danh sách ngôn ngữ hiện đại (Win+Space): gỡ entry TIP — thiếu bước này
        // unregister để lại ghost (đã bắt thật, xem doc remove_modern_language_list).
        //
        // Vòng 13 (chủ repo bắt thật 2026-10-05: gỡ 0.2.19 còn sót 27 path
        // chứa GUID TIP): hai nhóm ghost mà các vòng trước bỏ lỡ —
        // (a) `CTF\Assemblies\<lang>\{34745C63…}` value `Default` = TIP
        //     (Windows ghi khi TextVN thành bộ gõ mặc định của ngôn ngữ);
        // (b) `Control Panel\International\User Profile` value
        //     `InputMethodOverride` = `042A:{TIP}{PROFILE}`.
        // Cả hai ở HKCU — gỡ được không cần elevation; để lại = Win+Space/
        // default IME trỏ TIP đã xoá (chọn vào là chết).
        unregister_wow64_mirror(scope);
        let mut ghost_removed =
            remove_ctf_assembly_defaults(HKEY_CURRENT_USER, r"Software\Microsoft\CTF\Assemblies");
        if remove_input_method_override() {
            ghost_removed += 1;
        }
        if ghost_removed > 0 {
            say(&format!(
                "  Đã xoá {ghost_removed} value ghost (Assemblies Default / InputMethodOverride)"
            ));
        }
        remove_modern_language_list();
        remove_added_languages(&added_languages);
        // E262: Windows vừa tự gắn bàn phím tiếng Việt cổ khi `vi` mất TextVN; sót lại thì lần cài
        // sau gõ số ra ăâêồđ. `vi` còn trong danh sách nghĩa là ngôn ngữ của người dùng.
        remove_stale_vn_keyboard(true, false);
        let mut deleted = delete_tree(HKEY_CURRENT_USER, &ctf_tip_key())
            & delete_tree(HKEY_CURRENT_USER, &clsid_key());
        if scope == Scope::Machine {
            deleted &= delete_tree(HKEY_LOCAL_MACHINE, &clsid_key())
                & delete_tree(HKEY_LOCAL_MACHINE, &ctf_tip_key());
            let _ = remove_ctf_assembly_defaults(
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\Microsoft\CTF\Assemblies",
            );
            // Vòng 16 (audit A13) / E177: chỉ dọn hive mọi user khi gỡ phạm vi máy.
            unregister_cleanup_all_users();
        } else {
            // Máy từng cài phạm vi máy (portable self-heal B7) còn cả cây HKLM:
            // cố dọn best-effort — không admin thì FAIL bình thường và KHÔNG
            // tính vào exit code của unregister user (ghost máy dọn khi gỡ
            // elevated hoặc bằng `unregister --scope machine`).
            let _ = delete_tree(HKEY_LOCAL_MACHINE, &clsid_key());
            let _ = delete_tree(HKEY_LOCAL_MACHINE, &ctf_tip_key());
        }
        if !deleted {
            say("WARN: còn key chưa xoá được (xem dòng Registry delete phía trên) — đăng ký cũ có thể vẫn hoạt động");
            return 1;
        }

        say("=== Hủy đăng ký hoàn tất. ===");
        0
    }

    /// HKCU\Software\Classes override HKLM cho CLSID. Neu override per-user
    /// tro DLL da xoa, KHONG duoc coi HKLM DLL con ton tai la thanh cong:
    /// TSF van se nap override che do va bo go khong hoat dong.
    ///
    /// Với phạm vi user (không có quyền admin), API TSF `profile_is_enabled`
    /// có thể trả về false vì nó chỉ đọc HKLM. Khi đó kiểm tra `Enable == 1`
    /// trong registry HKCU (đã được ghi bởi `register_ctf_per_user` và `InstallLayoutOrTip`).
    pub fn registration_ok() -> bool {
        let inproc = format!(r"{}\InprocServer32", clsid_key());
        let server = reg_read_string(HKEY_CURRENT_USER, &inproc)
            .or_else(|| reg_read_string(HKEY_LOCAL_MACHINE, &inproc));
        let server_ok = server.is_some_and(|p| Path::new(&p).is_file());
        let vi_enabled = profile_is_enabled(LANGID_VI)
            || reg_read_dword(HKEY_CURRENT_USER, &ctf_profile_key(LANGID_VI), "Enable")
                .is_some_and(|v| v != 0);
        server_ok && registration_metadata_ok() && vi_enabled
    }

    pub fn do_status() -> i32 {
        say("=== TextVN status ===");
        let arm64 = is_arm64_host();
        if arm64 {
            say("Host arch: ARM64 (IsWow64Process2)");
        }
        let inproc = format!(r"{}\InprocServer32", clsid_key());
        let server = reg_read_string(HKEY_CURRENT_USER, &inproc)
            .or_else(|| reg_read_string(HKEY_LOCAL_MACHINE, &inproc));
        match &server {
            Some(p) => {
                say(&format!(
                    "COM server: {p} ({})",
                    if Path::new(p).is_file() {
                        "OK"
                    } else {
                        "FILE MISSING"
                    }
                ));
                for companion in companion_dlls_for_acl(Path::new(p), arm64)
                    .into_iter()
                    .skip(1)
                {
                    say(&format!("Companion DLL: {}", companion.display()));
                }
            }
            None => say("COM server: missing"),
        }
        say(&format!(
            "TIP profile: HKLM={} HKCU={}",
            reg_key_exists(HKEY_LOCAL_MACHINE, &ctf_tip_key()),
            reg_key_exists(HKEY_CURRENT_USER, &ctf_profile_key(LANGID_VI))
        ));

        if com_init() {
            // SAFETY: COM đã init.
            unsafe {
                if let Ok(prof) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
                    &CLSID_TF_InputProcessorProfiles,
                    None,
                    CLSCTX_INPROC_SERVER,
                ) {
                    match prof.IsEnabledLanguageProfile(&CLSID_TIP, LANGID_VI, &PROFILE_GUID) {
                        Ok(b) => say(&format!("IsEnabledLanguageProfile(VI) = {}", b.as_bool())),
                        Err(e) => say(&format!(
                            "IsEnabledLanguageProfile FAIL {:#010x}",
                            e.code().0
                        )),
                    }
                }
            }
        }
        if registration_ok() {
            say("TIP registration: OK");
            0
        } else {
            say("TIP registration: INCOMPLETE");
            1
        }
    }
}

// ─── Public API (cross-platform stubs cho non-Windows) ───────────────────────────────────────────

/// Đăng ký TSF TIP. `scope`: `"user"` (mặc định, không cần admin) | `"machine"` (HKLM, cần admin).
/// Exit code: 0 thành công, 1 lỗi đăng ký, 2 lỗi tham số, 3 cần quyền Administrator.
/// `textvn-cli schedule-delete <path...>` — xem `win_impl::schedule_delete`.
pub fn schedule_delete(paths: &[String]) -> i32 {
    #[cfg(windows)]
    return win_impl::schedule_delete(paths);

    #[cfg(not(windows))]
    {
        let _ = paths;
        eprintln!("error: `schedule-delete` chỉ hỗ trợ trên Windows");
        1
    }
}

/// Giá trị của `--lang 0xHHHH` / `--lang HHHH` (hex) — chỉ nhận hai hồ sơ TextVN (VI / EN), khác ⇒ bỏ qua.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_lang_arg(args: &[String]) -> Option<u16> {
    let pos = args.iter().position(|a| a == "--lang")?;
    let raw = args.get(pos + 1)?.trim();
    let hex = raw.trim_start_matches("0x").trim_start_matches("0X");
    let lang = u16::from_str_radix(hex, 16).ok()?;
    [LANGID_VI, LANGID_EN].contains(&lang).then_some(lang)
}

/// `textvn-cli activate [--check] [--lang 0xHHHH]` — xem `win_impl::activate_tip`.
pub fn activate_tip(#[cfg_attr(not(windows), allow(unused_variables))] args: &[String]) -> i32 {
    #[cfg(windows)]
    return win_impl::activate_tip(args);

    #[cfg(not(windows))]
    {
        eprintln!("error: `activate` chỉ hỗ trợ trên Windows");
        1
    }
}

pub fn register_tip(
    scope: &str,
    dll: Option<&Path>,
    no_taskbar: bool,
    copy_to_program_files: bool,
) -> i32 {
    #[cfg(windows)]
    {
        let scope_label = scope;
        let scope = match scope {
            "user" => win_impl::Scope::User,
            "machine" => win_impl::Scope::Machine,
            _ => return 2,
        };
        let dll_path = match resolve_dll_path(dll) {
            Ok(p) => p,
            Err(e) => {
                // Ghi register.log TRƯỚC khi thoát: hộp thoại tray ghép advice
                // từ đuôi log — lỗi resolve trước đây chỉ vào stderr (console
                // ẩn nuốt mất) nên dialog hiển thị đuôi log của run cũ và khớp
                // sai nguyên nhân. Header "===" đặt ranh giới run mới (nhãn
                // HKCU/HKLM khớp header của do_register).
                let label = if scope_label == "machine" {
                    "HKLM"
                } else {
                    "HKCU"
                };
                say(&format!("=== TextVN register ({label}) ==="));
                say(&format!("error: {e}"));
                eprintln!("error: {e}");
                return 1;
            }
        };
        // E184: bản portable được người dùng đồng ý UAC → chép DLL vào Program Files
        // rồi mới đăng ký phạm vi máy (HKLM không bao giờ trỏ vào thư mục người dùng).
        let dll_path = if copy_to_program_files {
            match copy_dlls_to_program_files(&dll_path) {
                Ok(p) => p,
                Err(e) => {
                    say("=== TextVN register (HKLM) ===");
                    say(&format!("FAIL: chép DLL vào Program Files: {e}"));
                    eprintln!("error: {e}");
                    return 1;
                }
            }
        } else if scope == win_impl::Scope::User {
            // Đã có bản chép phạm vi máy CÙNG nội dung → bật cho user bằng chính bản đó
            // (do_register dọn override HKCU) — không ghi HKCU trỏ DLL portable che HKLM.
            portable_copy_registered_for(&dll_path).unwrap_or(dll_path)
        } else {
            dll_path
        };
        let dll_path = if scope == win_impl::Scope::Machine {
            match machine_scope_dll(&dll_path) {
                Ok(p) => p,
                Err(e) => {
                    say("=== TextVN register (HKLM) ===");
                    say(&format!("FAIL: {e}"));
                    eprintln!("error: {e}");
                    return 3;
                }
            }
        } else {
            dll_path
        };
        win_impl::do_register(&dll_path, no_taskbar, scope)
    }

    #[cfg(not(windows))]
    {
        let _ = (scope, dll, no_taskbar, copy_to_program_files);
        eprintln!("error: `register` chỉ hỗ trợ trên Windows");
        1
    }
}

/// Hai file cùng nội dung (so từng byte; file DLL chỉ vài MB).
#[cfg(windows)]
fn files_identical(a: &Path, b: &Path) -> bool {
    match (std::fs::read(a), std::fs::read(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// E184: chép DLL TSF (kèm DLL đồng hành cùng thư mục) vào
/// `%ProgramFiles%\TextVN-PortableTSF\<version>\`, trả về đường dẫn DLL inproc ĐÃ CHÉP.
/// Chỉ gọi trong tiến trình elevated mà người dùng vừa đồng ý UAC. File đích trùng nội
/// dung thì giữ (có thể đang bị app nạp); bản phiên bản cũ dọn kiểu best-effort.
#[cfg(windows)]
fn copy_dlls_to_program_files(dll: &Path) -> Result<PathBuf, String> {
    let roots = win_impl::program_files_roots();
    let Some(pf) = roots.first() else {
        return Err("không xác định được thư mục Program Files (known folder)".to_string());
    };
    let dest = portable_copy_dir(pf, env!("CARGO_PKG_VERSION"));
    std::fs::create_dir_all(&dest).map_err(|e| format!("tạo {}: {e}", dest.display()))?;
    let mut inproc = None;
    for src in companion_dlls_for_acl(dll, host_is_arm64()) {
        let Some(name) = src.file_name() else {
            continue;
        };
        if is_reparse_link(&src) {
            return Err(format!(
                "{} là liên kết (symlink/junction) — từ chối chép",
                src.display()
            ));
        }
        let dst = dest.join(name);
        if !(dst.is_file() && files_identical(&src, &dst)) {
            std::fs::copy(&src, &dst)
                .map_err(|e| format!("chép {} → {}: {e}", src.display(), dst.display()))?;
        }
        if !files_identical(&src, &dst) {
            return Err(format!("bản chép {} không khớp nguồn", dst.display()));
        }
        say(&format!("  Đã chép {} → {}", src.display(), dst.display()));
        if src == dll {
            inproc = Some(dst);
        }
    }
    // Dọn thư mục phiên bản cũ (DLL đang bị nạp thì để lại — lần sau dọn tiếp).
    if let Ok(entries) = std::fs::read_dir(portable_copy_root(pf)) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path != dest && !is_reparse_link(&path) {
                let _ = std::fs::remove_dir_all(&path);
            }
        }
    }
    inproc.ok_or_else(|| format!("không chép được {}", dll.display()))
}

/// Đăng ký HKLM hiện hành trỏ vào bản chép portable (dưới `TextVN-PortableTSF`) có CÙNG
/// nội dung với `dll` → trả về đường dẫn bản chép.
#[cfg(windows)]
fn portable_copy_registered_for(dll: &Path) -> Option<PathBuf> {
    use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    let key = format!(
        r"{}\InprocServer32",
        clsid_registry_key().trim_start_matches(r"HKCU\")
    );
    let server = win_impl::reg_read_string(HKEY_LOCAL_MACHINE, &key)?;
    let server = server.trim().trim_matches('"').to_string();
    let copy = PathBuf::from(&server);
    (is_portable_copy_path(&server, &win_impl::program_files_roots())
        && copy.is_file()
        && files_identical(&copy, dll))
    .then(|| {
        say(&format!("  Dùng bản chép phạm vi máy: {}", copy.display()));
        copy
    })
}

/// R2-03/R2-15 (chốt chặn có thẩm quyền — CLI là tiến trình duy nhất thật sự
/// elevated): `--scope machine` chỉ đăng ký DLL đã canonicalize nằm dưới Program
/// Files (known folder) và không dưới `WindowsApps`; áp cho cả `textvn-tsf-x86.dll`
/// cạnh nó. Trả về đường dẫn canonical (không tiền tố `\\?\`) để HKLM trỏ đúng file
/// đã kiểm tra — đường dẫn qua junction trong thư mục người dùng có thể bị trỏ lại
/// sau khi đăng ký. Bản portable/cài riêng tài khoản/Store cần phạm vi máy: dùng
/// bộ cài TextVN cho mọi người dùng (`TextVN-setup-*-machine.exe`).
#[cfg(windows)]
fn machine_scope_dll(dll_path: &Path) -> Result<PathBuf, String> {
    let roots = win_impl::program_files_roots();
    if roots.is_empty() {
        return Err("không xác định được thư mục Program Files (known folder)".to_string());
    }
    let canonical = |p: &Path| -> Result<PathBuf, String> {
        let c = std::fs::canonicalize(p)
            .map_err(|e| format!("không chuẩn hoá được {}: {e}", p.display()))?;
        let s = c.to_string_lossy().into_owned();
        if machine_scope_dll_allowed(&s, &roots) {
            Ok(PathBuf::from(strip_verbatim_prefix(&s)))
        } else {
            Err(format!(
                "từ chối đăng ký phạm vi máy: {} không nằm trong Program Files \
                 (thư mục người dùng ghi được hoặc WindowsApps). Dùng bộ cài TextVN \
                 cho mọi người dùng (TextVN-setup-*-machine.exe); bản portable/Store \
                 chỉ đăng ký cho tài khoản hiện tại.",
                strip_verbatim_prefix(&s)
            ))
        }
    };
    let dll = canonical(dll_path)?;
    for extra in companion_dlls_for_acl(&dll, host_is_arm64()) {
        if extra != dll {
            canonical(&extra)?;
        }
    }
    Ok(dll)
}

/// Hủy đăng ký TSF TIP. Trả về exit code: 0 thành công, 1 lỗi, 2 lỗi tham số.
///
/// `owned_by` (R2-30, `--if-owned-by <dir>`): chỉ gỡ khi đăng ký hiện hành thuộc
/// `<dir>` (hoặc mồ côi) — xem [`registration_owned_by_dir`].
pub fn unregister_tip(scope: &str, owned_by: Option<&Path>) -> i32 {
    #[cfg(windows)]
    {
        let scope = match scope {
            "user" => win_impl::Scope::User,
            "machine" => win_impl::Scope::Machine,
            _ => return 2,
        };
        if let Some(dir) = owned_by {
            let mut dirs = vec![dir.to_string_lossy().into_owned()];
            if let Ok(c) = std::fs::canonicalize(dir) {
                dirs.push(c.to_string_lossy().into_owned());
            }
            if !win_impl::registration_owned_by(scope, &dirs) {
                say("=== TextVN unregister (--if-owned-by) ===");
                say(&format!(
                    "  Bỏ qua: TIP đang đăng ký cho một bản TextVN khác (không thuộc {})",
                    dir.display()
                ));
                win_impl::unregister_wow64_mirror_if_owned(win_impl::Scope::User, &dirs);
                if scope == win_impl::Scope::Machine {
                    win_impl::unregister_wow64_mirror_if_owned(scope, &dirs);
                }
                return 0;
            }
        }
        let code = win_impl::do_unregister(scope);
        // E184: gỡ bản chép portable phạm vi máy → xoá luôn thư mục bản chép (file đang
        // bị app nạp thì hẹn xoá lúc khởi động lại). Chỉ khi `--if-owned-by` ĐÚNG là gốc
        // `<Program Files>\TextVN-PortableTSF` — không bao giờ xoá thư mục khác.
        if code == 0 && scope == win_impl::Scope::Machine {
            if let Some(dir) = owned_by.filter(|d| {
                is_portable_copy_root(&d.to_string_lossy(), &win_impl::program_files_roots())
            }) {
                if dir.is_dir() && !is_reparse_link(dir) {
                    return win_impl::schedule_delete(&portable_copy_tree(dir));
                }
            }
        }
        code
    }

    #[cfg(not(windows))]
    {
        let _ = (scope, owned_by);
        eprintln!("error: `unregister` chỉ hỗ trợ trên Windows");
        1
    }
}

/// File (trước) rồi thư mục (sau, sâu trước) của cây bản chép — thứ tự `schedule_delete`
/// cần (thư mục chỉ xoá được khi đã rỗng). Không đi theo symlink/junction.
#[cfg(windows)]
fn portable_copy_tree(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if is_reparse_link(&path) {
                continue;
            }
            if path.is_dir() {
                if let Ok(inner) = std::fs::read_dir(&path) {
                    for f in inner.flatten() {
                        let fp = f.path();
                        if fp.is_file() && !is_reparse_link(&fp) {
                            files.push(fp.to_string_lossy().into_owned());
                        }
                    }
                }
                dirs.push(path.to_string_lossy().into_owned());
            } else if path.is_file() {
                files.push(path.to_string_lossy().into_owned());
            }
        }
    }
    files.extend(dirs);
    files.push(root.to_string_lossy().into_owned());
    files
}

/// TIP đã đăng ký đủ để Windows nạp được (dùng cho `doctor`). Non-Windows: `false`.
pub fn tip_registration_ok() -> bool {
    #[cfg(windows)]
    {
        win_impl::registration_ok()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// E66: tóm tắt scope COM (`HKCU`/`HKLM`), đường dẫn DLL và category `TIP_KEYBOARD`
/// để `textvn-cli doctor` chẩn đoán nhanh trên mọi bản Windows 10/11 End-user & Enterprise.
#[cfg(windows)]
pub fn tip_registration_summary() -> Option<String> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        let inproc = format!(r"Software\Classes\CLSID\{CLSID_STR}\InprocServer32");
        let (scope, path) = match win_impl::reg_read_string(HKEY_CURRENT_USER, &inproc) {
            Some(p) => ("HKCU", Some(p)),
            None => match win_impl::reg_read_string(HKEY_LOCAL_MACHINE, &inproc) {
                Some(p) => ("HKLM", Some(p)),
                None => ("NONE", None),
            },
        };
        let cat_key = ctf_category_keys(CAT_TIP_KEYBOARD)[0].clone();
        let cat_ok = win_impl::reg_key_exists(HKEY_CURRENT_USER, &cat_key)
            || win_impl::reg_key_exists(HKEY_LOCAL_MACHINE, &cat_key);
        let dll_info = match path {
            Some(p) => {
                let state = if Path::new(&p).is_file() {
                    "OK"
                } else {
                    "MISSING"
                };
                format!("{p} ({state})")
            }
            None => "chưa ghi InprocServer32".to_string(),
        };
        Some(format!(
            "scope={scope} · dll={dll_info} · cat_keyboard={}",
            if cat_ok { "OK" } else { "MISSING" }
        ))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Windows có đang giữ Ctrl + Shift cho việc đổi ngôn ngữ/bố cục bàn phím không
/// (`HKCU\Keyboard Layout\Toggle`; thiếu `Layout Hotkey` = mặc định = Ctrl + Shift).
/// Cùng quy tắc với `tray/src/hotkey.rs` (tray sửa được; doctor chỉ báo). `None` ngoài Windows.
pub fn ctrl_shift_taken_by_windows() -> Option<bool> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::HKEY_CURRENT_USER;
        const PATH: &str = r"Keyboard Layout\Toggle";
        let get = |name| win_impl::reg_read_named(HKEY_CURRENT_USER, PATH, name);
        let language = get("Language Hotkey").or_else(|| get("Hotkey"));
        let layout = get("Layout Hotkey");
        Some(language.as_deref() == Some("2") || layout.as_deref().is_none_or(|v| v == "2"))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Kiểm tra trạng thái đăng ký. Trả về exit code: 0 OK, 1 lỗi.
pub fn status_tip(_scope: &str) -> i32 {
    #[cfg(windows)]
    {
        win_impl::do_status()
    }

    #[cfg(not(windows))]
    {
        eprintln!("error: `register status` chỉ hỗ trợ trên Windows");
        1
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// E169 dương/âm/biên: `activate --lang` chỉ nhận hai hồ sơ TextVN (VI / EN), hex có/không `0x`.
    #[test]
    fn e169_lang_arg_chi_nhan_ho_so_textvn() {
        assert_eq!(
            parse_lang_arg(&argv(&["--lang", "0x042A"])),
            Some(LANGID_VI)
        );
        assert_eq!(parse_lang_arg(&argv(&["--lang", "0409"])), Some(LANGID_EN));
        assert_eq!(
            parse_lang_arg(&argv(&["--check", "--lang", "0X042a"])),
            Some(LANGID_VI)
        );
        // Âm: ngôn ngữ lạ, hex hỏng, thiếu giá trị, không có cờ.
        assert_eq!(parse_lang_arg(&argv(&["--lang", "0x0C0A"])), None);
        assert_eq!(parse_lang_arg(&argv(&["--lang", "zz"])), None);
        assert_eq!(parse_lang_arg(&argv(&["--lang"])), None);
        assert_eq!(parse_lang_arg(&argv(&[])), None);
        // Biên: vượt u16 / rỗng.
        assert_eq!(parse_lang_arg(&argv(&["--lang", "0x10409"])), None);
        assert_eq!(parse_lang_arg(&argv(&["--lang", "0x"])), None);
    }

    #[cfg(unix)]
    #[test]
    fn reparse_link_detection_does_not_follow_links() {
        let dir = std::env::temp_dir().join(format!("textvn-reparse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("target.txt");
        std::fs::write(&target, b"x").unwrap();
        let link = dir.join("register.log");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(is_reparse_link(&link));
        assert!(!is_reparse_link(&target));
        assert!(!is_reparse_link(&dir.join("missing")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R2-21: junction/symlink ở `%LOCALAPPDATA%\TextVN` → KHÔNG tạo `logs` ở vị
    /// trí bị điều hướng (bản cũ create_dir_all trước rồi mới kiểm tra).
    #[cfg(unix)]
    #[test]
    fn log_writer_checks_reparse_before_creating_dirs() {
        let base = std::env::temp_dir().join(format!("textvn-logprep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let elsewhere = base.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let local = base.join("local");
        std::fs::create_dir_all(&local).unwrap();
        std::os::unix::fs::symlink(&elsewhere, local.join("TextVN")).unwrap();
        assert!(prepare_log_file(&local).is_none());
        assert!(
            !elsewhere.join("logs").exists(),
            "không được tạo logs qua link"
        );

        // Đường bình thường: tạo đủ cấp, trả về file log.
        let clean = base.join("clean");
        std::fs::create_dir_all(&clean).unwrap();
        let file = prepare_log_file(&clean).expect("đường thường phải ghi được log");
        assert_eq!(file, clean.join("TextVN").join("logs").join("register.log"));
        append_log_line(&file, "dòng 1");
        assert!(std::fs::read_to_string(&file).unwrap().contains("dòng 1"));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// R2-21: log vượt ngưỡng xoay sang `.1`; nhỏ hơn thì giữ nguyên.
    #[test]
    fn log_rotates_when_larger_than_limit() {
        let dir = std::env::temp_dir().join(format!("textvn-logrot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("register.log");
        std::fs::write(&file, vec![b'x'; 64]).unwrap();
        rotate_log_if_larger(&file, 100);
        assert!(file.exists(), "chưa vượt ngưỡng: giữ nguyên");
        rotate_log_if_larger(&file, 10);
        assert!(!file.exists());
        assert!(dir.join("register.log.1").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R2-03/R2-15: phạm vi máy chỉ nhận DLL dưới Program Files (known folder),
    /// không nhận thư mục người dùng, thư mục tên giống, hay WindowsApps.
    #[test]
    fn machine_scope_rejects_user_writable_and_windowsapps_paths() {
        let roots = vec![
            r"C:\Program Files".to_string(),
            r"\\?\C:\Program Files (x86)".to_string(),
        ];
        for ok in [
            r"C:\Program Files\TextVN\textvn-tsf.dll",
            r"\\?\C:\Program Files\TextVN\textvn-tsf.dll",
            r"c:\program files (x86)\TextVN\textvn-tsf-x86.dll",
        ] {
            assert!(machine_scope_dll_allowed(ok, &roots), "{ok}");
        }
        for bad in [
            r"C:\Users\a\AppData\Local\Programs\TextVN\textvn-tsf.dll",
            r"C:\Users\a\Downloads\TextVN\textvn-tsf.dll",
            r"D:\x\Program Files\TextVN\textvn-tsf.dll",
            r"C:\Program FilesEvil\textvn-tsf.dll",
            r"C:\Program Files",
            r"C:\Program Files\WindowsApps\LinhBH.CoM.TextVN_1.2.27.0_x64__abc\textvn-tsf.dll",
            r"\\?\C:\Program Files\WindowsApps\X\textvn-tsf.dll",
        ] {
            assert!(!machine_scope_dll_allowed(bad, &roots), "{bad}");
        }
        assert!(!machine_scope_dll_allowed(
            r"C:\Program Files\TextVN\textvn-tsf.dll",
            &[]
        ));
        assert_eq!(
            strip_verbatim_prefix(r"\\?\C:\Program Files\TextVN\textvn-tsf.dll"),
            r"C:\Program Files\TextVN\textvn-tsf.dll"
        );
        assert_eq!(
            strip_verbatim_prefix(r"\\?\UNC\srv\share\x.dll"),
            r"\\srv\share\x.dll"
        );
        assert_eq!(strip_verbatim_prefix(r"C:\a.dll"), r"C:\a.dll");
    }

    /// R2-100: chỉ ghi nhận ngôn ngữ trước đó chưa có; gỡ cài đặt chỉ bỏ ngôn ngữ không
    /// có bàn phím nào khác của người dùng; không bao giờ bỏ ngôn ngữ cuối cùng.
    #[test]
    fn languages_added_by_textvn_are_tracked_and_removed_only_when_unused() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<String>>();
        assert_eq!(
            languages_missing(&s(&["en-US"]), &PROFILE_LANGUAGE_TAGS),
            s(&["vi"])
        );
        assert!(languages_missing(&s(&["EN-us", " vi "]), &PROFILE_LANGUAGE_TAGS).is_empty());
        assert_eq!(
            languages_missing(&s(&["vi"]), &PROFILE_LANGUAGE_TAGS),
            s(&["en-US"])
        );

        let ms_telex =
            "042A:{C2CB2CF0-AF47-413E-9780-8BC3A3C16068}{5FB02EC5-0A77-4684-B4FA-DEF8A2195628}";
        assert!(is_input_method_value(ms_telex));
        assert!(is_input_method_value("0409:00000409"));
        assert!(!is_input_method_value("CachedLanguageName"));
        assert!(!is_input_method_value("042A"));

        let tv = format!("042A:{{{CLSID_INNER}}}{{{PROFILE_INNER}}}");
        assert!(added_language_removable(
            &s(&["CachedLanguageName", tv.as_str()]),
            &tv
        ));
        assert!(added_language_removable(
            &s(&[tv.to_lowercase().as_str()]),
            &tv
        ));
        assert!(!added_language_removable(
            &s(&["CachedLanguageName", tv.as_str(), ms_telex]),
            &tv
        ));

        assert_eq!(languages_without(&s(&["en-US", "vi"]), "VI"), s(&["en-US"]));
        assert_eq!(
            languages_without(&s(&["vi"]), "vi"),
            s(&["vi"]),
            "không bỏ ngôn ngữ cuối"
        );
        assert_eq!(
            parse_languages_marker("vi\r\nfoo\nVI\nen-us\n"),
            s(&["vi", "en-US"])
        );
    }

    /// R2-30: gỡ bản portable chỉ gỡ đăng ký khi nó thuộc thư mục đó (hoặc mồ côi).
    #[test]
    fn unregister_if_owned_by_only_touches_own_or_orphaned_registration() {
        let dirs = vec![r"D:\Tools\TextVN".to_string()];
        assert!(registration_owned_by_dir(None, false, &dirs));
        assert!(registration_owned_by_dir(
            Some(r"C:\Program Files\TextVN\textvn-tsf.dll"),
            false,
            &dirs
        ));
        assert!(registration_owned_by_dir(
            Some(r"d:\tools\textvn\textvn-tsf.dll"),
            true,
            &dirs
        ));
        assert!(!registration_owned_by_dir(
            Some(r"C:\Program Files\TextVN\textvn-tsf.dll"),
            true,
            &dirs
        ));
        assert!(!registration_owned_by_dir(
            Some(r"D:\Tools\TextVN2\textvn-tsf.dll"),
            true,
            &dirs
        ));
        // Thư mục canonical dạng \\?\ vẫn khớp đường dẫn registry thường.
        assert!(registration_owned_by_dir(
            Some(r"D:\Tools\TextVN\textvn-tsf.dll"),
            true,
            &[r"\\?\D:\Tools\TextVN".to_string()]
        ));
    }

    #[test]
    fn layout_spec_formatting_vi() {
        let spec = layout_spec(LANGID_VI);
        assert!(
            spec.starts_with("0x042A:"),
            "phải bắt đầu bằng 0x042A: — got: {spec}"
        );
        assert!(spec.contains(CLSID_STR), "phải chứa CLSID — got: {spec}");
        assert!(
            spec.contains(PROFILE_STR),
            "phải chứa Profile GUID — got: {spec}"
        );
    }

    #[test]
    fn layout_spec_formatting_en() {
        let spec = layout_spec(LANGID_EN);
        assert!(spec.starts_with("0x0409:"), "got: {spec}");
    }

    #[test]
    fn registry_key_paths() {
        let key = clsid_registry_key();
        assert!(
            key.starts_with(r"HKCU\Software\Classes\CLSID\"),
            "phải bắt đầu bằng HKCU\\...CLSID\\ — got: {key}"
        );
        assert!(key.contains(CLSID_STR), "phải chứa CLSID — got: {key}");
    }

    #[test]
    fn resolve_dll_path_nonexistent_returns_err() {
        let p = std::path::Path::new(r"C:\does\not\exist\textvn-tsf.dll");
        let res = resolve_dll_path(Some(p));
        assert!(res.is_err(), "file không tồn tại phải trả Err");
    }

    #[test]
    fn resolve_dll_path_valid_file_succeeds() {
        // Tạo file tạm để test path resolution
        let tmp = std::env::temp_dir().join("textvn-tsf-test.dll");
        std::fs::write(&tmp, b"").unwrap();
        let res = resolve_dll_path(Some(&tmp));
        std::fs::remove_file(&tmp).ok();
        assert!(res.is_ok(), "file tồn tại phải trả Ok: {res:?}");
    }

    #[test]
    fn ctf_layout_matches_tsf_registry_schema() {
        assert_eq!(
            ctf_tip_key(),
            format!(r"Software\Microsoft\CTF\TIP\{CLSID_STR}")
        );
        let vi = ctf_profile_key(LANGID_VI);
        assert!(
            vi.ends_with(&format!(r"\LanguageProfile\0x0000042a\{PROFILE_STR}")),
            "{vi}"
        );
        let [by_cat, by_item] = ctf_category_keys(CAT_TIP_KEYBOARD);
        assert!(by_cat.contains(&format!(
            r"\Category\Category\{CAT_TIP_KEYBOARD}\{CLSID_STR}"
        )));
        assert!(by_item.contains(&format!(r"\Category\Item\{CLSID_STR}\{CAT_TIP_KEYBOARD}")));
    }

    /// GUID category display-attribute phải khớp `GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER`
    /// của Windows ({046B8C80-…}): ghi sai GUID (2464BEB0, đã từng xảy ra) là
    /// đăng ký category rác — TSF không bao giờ hỏi provider của TIP.
    #[test]
    fn display_attribute_provider_category_matches_tsf_constant() {
        assert_eq!(
            CAT_DISPLAY_ATTRIBUTE_PROVIDER,
            "{046B8C80-1647-40F7-9B21-B93B81AABC1B}"
        );
    }

    /// Dòng log registry phải mang tên ký hiệu của mã lỗi: hộp thoại tray ghép
    /// gợi ý theo nguyên nhân từ đuôi log — log chỉ in hex thì nhánh gợi ý ACL
    /// (`ACCESS_DENIED`) thành dead code, người dùng nhận gợi ý sai chỗ.
    #[cfg(windows)]
    #[test]
    fn lstatus_name_covers_acl_and_common_registry_errors() {
        assert_eq!(win_impl::lstatus_name(5), Some("ERROR_ACCESS_DENIED"));
        assert_eq!(win_impl::lstatus_name(2), Some("ERROR_FILE_NOT_FOUND"));
        assert_eq!(win_impl::lstatus_name(87), Some("ERROR_INVALID_PARAMETER"));
        assert_eq!(win_impl::lstatus_name(0x1234_5678), None);
    }

    /// R2-104: đường dẫn hive user là TƯƠNG ĐỐI `HKEY_USERS` — không bao giờ có
    /// `\` đầu (ERROR_BAD_PATHNAME 161: bản A13 đầu tiên không xoá được gì).
    #[test]
    fn user_hive_paths_are_relative_to_hkey_users() {
        let sid = "S-1-5-21-1-2-3-1001";
        let profile = user_hive_profile_key(sid);
        for p in user_hive_tip_keys(sid)
            .iter()
            .chain(std::iter::once(&profile))
        {
            assert!(!p.starts_with('\\'), "subkey có '\\' đầu: {p}");
            assert!(p.starts_with(&format!(r"{sid}\")), "{p}");
        }
        assert!(user_hive_tip_keys(sid)
            .iter()
            .all(|k| k.ends_with(CLSID_STR)));
        assert!(is_service_profile_sid("S-1-5-18"));
        assert!(is_service_profile_sid("S-1-5-20"));
        assert!(!is_service_profile_sid(sid));
        assert!(!is_service_profile_sid("S-1-5-180"));
    }

    /// E65: chỉ cần một trong hai profile VI hoặc EN được InstallLayoutOrTip nhận
    /// là đủ để hoàn tất đăng ký trên Windows 11 Enterprise 23H2 (máy chỉ có en-US).
    #[test]
    fn e65_layout_install_accepts_en_or_vi_only() {
        assert!(layout_install_accepted(true, true));
        assert!(layout_install_accepted(true, false));
        assert!(layout_install_accepted(false, true));
        assert!(!layout_install_accepted(false, false));
    }

    /// E66: bản portable / per-user chạy song song trên máy Win10/11 Enterprise có sẵn
    /// HKLM cũ vẫn phải ghi HKCU CTF fallback — chỉ bỏ qua khi dùng chung bản cài máy
    /// (`activate_machine_for_user`) hoặc API TSF đã ghi thành công.
    #[test]
    fn e66_portable_writes_hkcu_ctf_fallback_even_with_stale_hklm() {
        assert!(should_write_hkcu_ctf_fallback(false, false, false));
        assert!(!should_write_hkcu_ctf_fallback(false, true, false));
        assert!(!should_write_hkcu_ctf_fallback(false, false, true));
        assert!(!should_write_hkcu_ctf_fallback(true, false, false));
    }

    /// E184 P/N/B: tài khoản thường (API không ghi HKLM, HKLM chưa có profile) → cần cài phạm vi máy;
    /// đã có profile HKLM (bộ cài máy / bản cũ) hoặc API ghi được → không; phạm vi máy → không bao giờ.
    #[test]
    fn e184_non_admin_portable_needs_machine_registration() {
        assert!(tsf_needs_machine_registration(false, false, false));
        assert!(!tsf_needs_machine_registration(false, false, true));
        assert!(!tsf_needs_machine_registration(false, true, false));
        assert!(!tsf_needs_machine_registration(true, false, false));
        // Khay khớp lời khuyên theo mã trong log — giữ mã và tên bộ cài trong dòng log.
        assert!(NEEDS_MACHINE_REGISTRATION_MSG.contains("E184"));
        assert!(NEEDS_MACHINE_REGISTRATION_MSG.contains("hook bàn phím"));
        assert!(NEEDS_MACHINE_REGISTRATION_MSG.contains("Program Files"));
    }

    /// E262 (#533) P/N/B: hồ sơ `vi-VN` truyền `hklsubstitute = 0x04090409` (US QWERTY),
    /// `en-US` giữ `0`; kiểm nhận diện `HKL` và chuỗi `SubstituteLayout`.
    #[test]
    fn e262_vi_profile_substitute_layout_us_pnb() {
        // P: vi-VN luôn dùng US substitute, en-US không cần substitute riêng.
        assert_eq!(substitute_hkl_raw_for_lang(LANGID_VI), HKL_SUBSTITUTE_US);
        assert_eq!(substitute_hkl_raw_for_lang(LANGID_EN), 0);
        assert!(substitute_hkl_is_us(HKL_SUBSTITUTE_US as usize));
        assert!(substitute_hkl_is_us(0x0000_0409));
        assert!(substitute_layout_str_is_us(CTF_SUBSTITUTE_LAYOUT_US));
        assert!(substitute_layout_str_is_us("00000409"));
        assert!(substitute_layout_str_is_us("0x04090409"));
        // N: bố cục 042A (KBDVNTC.DLL) hoặc 0 / chuỗi rỗng / sai định dạng phải bị từ chối.
        assert!(!substitute_hkl_is_us(0));
        assert!(!substitute_hkl_is_us(0x042A_042A));
        assert!(!substitute_layout_str_is_us("0x0000042a"));
        assert!(!substitute_layout_str_is_us("0x042a042a"));
        assert!(!substitute_layout_str_is_us(""));
        assert!(!substitute_layout_str_is_us("not-hex"));
        // P/N/B: đồng bộ Assemblies\0x0000042a\KeyboardLayout chỉ khi thuộc TextVN/trống và kẹt 042A.
        assert!(assembly_kbd_needs_us_sync(
            Some(CLSID_STR),
            Some(0x042A_042A)
        ));
        assert!(assembly_kbd_needs_us_sync(None, Some(0x042A_042A)));
        assert!(!assembly_kbd_needs_us_sync(
            Some(CLSID_STR),
            Some(HKL_US_ON_VI)
        ));
        assert!(!assembly_kbd_needs_us_sync(Some(CLSID_STR), Some(0)));
        assert!(!assembly_kbd_needs_us_sync(
            Some("{C2CB2CF0-AF47-413E-9780-8BC3A3C16068}"),
            Some(0x042A_042A)
        ));
    }

    #[test]
    fn e262_stale_vn_keyboard_cleanup_pnb() {
        let v = |list: &[&str]| list.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let subs = |list: &[(&str, &str)]| {
            list.iter()
                .map(|(a, b)| ((*a).to_string(), (*b).to_string()))
                .collect::<Vec<_>>()
        };
        // P: đúng trạng thái đo được trên CI (Kịch bản 1, 4 lượt đỏ) → bỏ mục d001042a.
        let ci = subs(&[("0000042a", "00000409"), ("d001042a", "0000042a")]);
        assert_eq!(
            split_stale_vn_preload(&v(&["00000409", "0000042a", "d001042a"]), &ci),
            (v(&["00000409", "0000042a"]), v(&["d001042a"]))
        );
        assert!(preload_resolves_to_vn("d001042a", &ci));
        assert!(!preload_resolves_to_vn("0000042a", &ci));
        assert!(preload_resolves_to_vn("0000042A", &[]));
        // P: mục sót nằm giữa → thứ tự các mục còn lại giữ nguyên; chữ hoa vẫn nhận.
        assert_eq!(
            split_stale_vn_preload(
                &v(&["00000409", "D001042A", "00000411"]),
                &subs(&[("d001042a", "0000042A")])
            ),
            (v(&["00000409", "00000411"]), v(&["D001042A"]))
        );
        // N: trạng thái lành, bàn phím thật của người dùng, KLID ảo trỏ bố cục khác → không bỏ gì.
        for (preload, s) in [
            (
                v(&["00000409", "0000042a"]),
                subs(&[("0000042a", "00000409")]),
            ),
            (v(&["00000409", "0000042a"]), subs(&[])),
            (
                v(&["00000409", "d001042a"]),
                subs(&[("d001042a", "00000409")]),
            ),
            (
                v(&["00000409", "d0010409"]),
                subs(&[("d0010409", "0000042a")]),
            ),
            (v(&["00000409", "d001042a"]), subs(&[])),
        ] {
            assert_eq!(split_stale_vn_preload(&preload, &s), (preload, Vec::new()));
        }
        // B: không bao giờ để Preload rỗng; danh sách rỗng giữ rỗng.
        assert_eq!(
            split_stale_vn_preload(&v(&["d001042a"]), &ci),
            (v(&["d001042a"]), Vec::new())
        );
        assert_eq!(split_stale_vn_preload(&[], &ci), (Vec::new(), Vec::new()));
        // Chỉ giữ bàn phím khi người dùng đã có tiếng Việt trước đó VÀ đang liệt kê nó.
        assert!(vn_keyboard_is_user_choice(true, true));
        assert!(!vn_keyboard_is_user_choice(true, false));
        assert!(!vn_keyboard_is_user_choice(false, true));
        assert!(!vn_keyboard_is_user_choice(false, false));
        assert!(languages_have_vietnamese(&v(&["en-US", "vi"])));
        assert!(languages_have_vietnamese(&v(&["VI-VN"])));
        assert!(!languages_have_vietnamese(&v(&["en-US", "vii", "ve"])));
        assert!(!languages_have_vietnamese(&[]));
    }

    /// R2-115: lệnh RunOnce dọn file khoá ≤ 260 ký tự (R2-94); rmdir không `/s`.
    #[test]
    fn runonce_cleanup_command_respects_260_chars() {
        let file = r"C:\Users\a\AppData\Local\Programs\TextVN\textvn-tsf.dll.old-20261011";
        assert_eq!(
            runonce_cleanup_command(file, false).as_deref(),
            Some(format!("cmd.exe /c del /f /q \"{file}\"").as_str())
        );
        let dir = r"C:\Users\a\AppData\Local\Programs\TextVN";
        let rmdir = runonce_cleanup_command(dir, true).unwrap();
        assert!(rmdir.starts_with("cmd.exe /c rmdir \"") && !rmdir.contains("/s"));
        let long = format!(r"C:\{}\textvn-tsf.dll.old-1", "d".repeat(240));
        assert!(runonce_cleanup_command(&long, false).is_none());
    }

    /// R2-104: kiểm bằng API THẬT trên hive của chính user chạy test — subkey
    /// tương đối `HKEY_USERS` tới được hive đang nạp và xoá được; subkey có `\`
    /// đầu bị API từ chối (lớp lỗi khiến A13 không làm gì).
    #[cfg(windows)]
    #[test]
    fn hkey_users_relative_paths_reach_the_loaded_hive() {
        use windows::core::PCWSTR;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegCreateKeyW, RegDeleteTreeW, HKEY, HKEY_CURRENT_USER, HKEY_USERS,
        };
        let out = std::process::Command::new("whoami")
            .args(["/user", "/fo", "csv", "/nh"])
            .output()
            .expect("whoami");
        let line = String::from_utf8_lossy(&out.stdout);
        let sid = line
            .trim()
            .rsplit(',')
            .next()
            .unwrap_or("")
            .trim_matches('"')
            .to_string();
        assert!(sid.starts_with("S-1-"), "không đọc được SID: {line}");
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let leaf = format!(r"Software\TextVN-R2-104-{}", std::process::id());
        let mut key = HKEY::default();
        // SAFETY: chuỗi UTF-16 kết thúc nul sống qua lời gọi; key đóng ngay.
        unsafe {
            let child = wide(&format!(r"{leaf}\child"));
            assert!(RegCreateKeyW(HKEY_CURRENT_USER, PCWSTR(child.as_ptr()), &mut key).is_ok());
            let _ = RegCloseKey(key);
        }
        assert!(win_impl::reg_key_exists(
            HKEY_USERS,
            &format!(r"{sid}\{leaf}\child")
        ));
        assert!(
            !win_impl::reg_key_exists(HKEY_USERS, &format!(r"\{sid}\{leaf}")),
            "API phải từ chối subkey có '\\' đầu (ERROR_BAD_PATHNAME)"
        );
        let target = wide(&format!(r"{sid}\{leaf}"));
        // SAFETY: như trên.
        let rc = unsafe { RegDeleteTreeW(HKEY_USERS, PCWSTR(target.as_ptr())) };
        assert!(rc.is_ok(), "xoá qua HKU\\<sid>\\… phải được: {rc:?}");
        assert!(!win_impl::reg_key_exists(HKEY_CURRENT_USER, &leaf));
    }

    #[test]
    fn arm_w3_is_arm64_native_machine_chinh_xac() {
        assert!(is_arm64_native_machine(0xAA64));
        assert!(!is_arm64_native_machine(0x8664)); // AMD64
        assert!(!is_arm64_native_machine(0x014C)); // i386
        assert!(!is_arm64_native_machine(0));
    }

    fn fresh_test_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("textvn-arm-w3-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create test dir");
        dir
    }

    #[test]
    fn arm_w3_select_inproc_dll_uu_tien_forwarder_tren_arm64() {
        let dir = fresh_test_dir("select");
        let arm64 = dir.join("textvn-tsf-arm64.dll");
        std::fs::write(&arm64, b"arm64").unwrap();
        // Chưa có forwarder -> fallback sang textvn-tsf-arm64.dll trên ARM64, không thấy trên x64.
        assert_eq!(select_inproc_dll_in_dir(&dir, true).unwrap(), arm64);
        assert!(select_inproc_dll_in_dir(&dir, false).is_err());

        // Khi có đủ forwarder `textvn-tsf.dll`, ARM64 và x64 đều trỏ về forwarder `textvn-tsf.dll`.
        let forwarder = dir.join("textvn-tsf.dll");
        std::fs::write(&forwarder, b"fwd").unwrap();
        assert_eq!(select_inproc_dll_in_dir(&dir, true).unwrap(), forwarder);
        assert_eq!(select_inproc_dll_in_dir(&dir, false).unwrap(), forwarder);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn arm_w3_companion_dlls_for_acl_du_4_dll_tren_arm64() {
        let dir = fresh_test_dir("acl");
        for name in [
            "textvn-tsf.dll",
            "textvn-tsf-arm64.dll",
            "textvn-tsf-x64.dll",
            "textvn-tsf-x86.dll",
        ] {
            std::fs::write(dir.join(name), b"dll").unwrap();
        }
        let inproc = dir.join("textvn-tsf.dll");

        let arm64_list = companion_dlls_for_acl(&inproc, true);
        let arm64_names: Vec<String> = arm64_list
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            arm64_names,
            vec![
                "textvn-tsf.dll",
                "textvn-tsf-arm64.dll",
                "textvn-tsf-x64.dll",
                "textvn-tsf-x86.dll",
            ]
        );

        let x64_list = companion_dlls_for_acl(&inproc, false);
        let x64_names: Vec<String> = x64_list
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(x64_names, vec!["textvn-tsf.dll", "textvn-tsf-x86.dll"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E177 P/N/B: `activate --lang` không bỏ qua khi TextVN đang active sai ngôn ngữ; fallback theo `--lang`.
    #[test]
    fn e177_activate_lang_match_and_fallback_order() {
        assert!(active_profile_satisfies(Some(LANGID_VI), None));
        assert!(active_profile_satisfies(Some(LANGID_EN), Some(LANGID_EN)));
        assert!(!active_profile_satisfies(Some(LANGID_VI), Some(LANGID_EN)));
        assert!(!active_profile_satisfies(None, Some(LANGID_VI)));
        assert!(!active_profile_satisfies(None, None));
        assert_eq!(fallback_lang_order(None), [LANGID_VI, LANGID_EN]);
        assert_eq!(fallback_lang_order(Some(LANGID_VI)), [LANGID_VI, LANGID_EN]);
        assert_eq!(fallback_lang_order(Some(LANGID_EN)), [LANGID_EN, LANGID_VI]);
    }

    /// E179 P/N/B: `runonce_cleanup_command` từ chối ký tự đặc biệt `cmd.exe` (`"`, `%`, `&`, `|`, `<`, `>`, `^`, `\n`).
    #[test]
    fn e179_runonce_rejects_cmd_metacharacters_and_keeps_normal_paths() {
        assert_eq!(
            runonce_cleanup_command(r"C:\Program Files\TextVN\textvn-tsf.dll", false).as_deref(),
            Some("cmd.exe /c del /f /q \"C:\\Program Files\\TextVN\\textvn-tsf.dll\"")
        );
        assert_eq!(
            runonce_cleanup_command(r"C:\Temp\TextVN", true).as_deref(),
            Some("cmd.exe /c rmdir \"C:\\Temp\\TextVN\"")
        );
        for bad in [
            "",
            r#"C:\a"b\c.dll"#,
            r"C:\%TEMP%\a.dll",
            r"C:\a&calc.exe",
            r"C:\a|dir",
            r"C:\a>out",
            r"C:\a<in",
            r"C:\a^b",
            "C:\\a\nb",
        ] {
            assert!(runonce_cleanup_command(bad, false).is_none(), "bad={bad:?}");
        }
    }

    /// E184: nhận diện bản chép portable dưới Program Files — chỉ đúng thư mục
    /// `TextVN-PortableTSF`, không nhầm thư mục cùng tiền tố hay thư mục người dùng.
    #[test]
    fn e184_portable_copy_paths() {
        let roots = vec![
            r"C:\Program Files".to_string(),
            r"C:\Program Files (x86)".to_string(),
        ];
        let dir = portable_copy_dir(r"C:\Program Files", "0.2.118");
        assert_eq!(
            dir.to_string_lossy().replace('/', "\\"),
            r"C:\Program Files\TextVN-PortableTSF\0.2.118"
        );
        assert!(is_portable_copy_path(
            r"C:\Program Files\TextVN-PortableTSF\0.2.118\textvn-tsf.dll",
            &roots
        ));
        assert!(is_portable_copy_path(
            r"c:\program files\textvn-portabletsf\0.2.118\textvn-tsf.dll",
            &roots
        ));
        assert!(!is_portable_copy_path(
            r"C:\Program Files\TextVN-PortableTSFX\textvn-tsf.dll",
            &roots
        ));
        assert!(!is_portable_copy_path(
            r"D:\software\TextVN\textvn-tsf.dll",
            &roots
        ));
        assert!(!is_portable_copy_path(
            r"C:\Program Files\TextVN\textvn-tsf.dll",
            &roots
        ));
        assert!(is_portable_copy_root(
            r"C:\Program Files\TextVN-PortableTSF\",
            &roots
        ));
        assert!(!is_portable_copy_root(r"C:\Program Files", &roots));
        assert!(!is_portable_copy_root(
            r"C:\Program Files\TextVN-PortableTSF\0.2.118",
            &roots
        ));
        assert!(!is_portable_copy_root(r"D:\TextVN-PortableTSF", &roots));
        // Bản chép luôn được phép đăng ký phạm vi máy (nằm dưới Program Files).
        assert!(machine_scope_dll_allowed(
            r"C:\Program Files\TextVN-PortableTSF\0.2.118\textvn-tsf.dll",
            &roots
        ));
    }
}
