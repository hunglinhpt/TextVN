// SPDX-License-Identifier: GPL-3.0-or-later
//! ENT-POLICY-1 — chính sách quản trị cho doanh nghiệp, MỘT nguồn cho cả 3 OS (G22).
//!
//! Quản trị viên đặt một tệp `policy.json` ở vị trí toàn máy (chỉ admin ghi được):
//!
//! | OS | Đường dẫn |
//! |---|---|
//! | Windows | `%ProgramData%\TextVN\policy.json` |
//! | macOS | `/Library/Application Support/TextVN/policy.json` |
//! | Linux/BSD | `/etc/textvn/policy.json` |
//!
//! ```json
//! {
//!   "policy_version": 1,
//!   "locked":   { "style_profile": { "enabled": false }, "method": "telex" },
//!   "defaults": { "suggest": { "enabled": true } }
//! }
//! ```
//!
//! - `locked`: giá trị BẮT BUỘC — thắng cấu hình của người dùng; Bảng điều khiển hiện mục bị khoá.
//! - `defaults`: giá trị BAN ĐẦU — chỉ dùng khi người dùng chưa tự đặt khoá đó.
//! - Cùng cấu trúc `config.v1` (khoá lồng nhau), nên mọi tuỳ chọn trong schema đều quản lý được.
//!
//! Thứ tự hợp nhất: `defaults` ← cấu hình người dùng ← `locked`. Chính sách hỏng hoặc làm cấu hình
//! không hợp lệ ⇒ BỎ QUA chính sách (fail-open: bộ gõ vẫn gõ được) và `doctor` báo lỗi
//! (`check_machine_policy`). Không có biến môi trường nào đổi được đường dẫn chính sách ở bản phát
//! hành — nếu có, người dùng sẽ tự trỏ sang tệp rỗng để vượt khoá.
//!
//! Chính sách đọc MỘT lần mỗi tiến trình (đổi chính sách có hiệu lực khi ứng dụng/khay mở lại — giống
//! Group Policy "áp dụng ở lần đăng nhập kế").

use serde_json::{Map, Value};
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::{parse_config, Config, ConfigError};

/// Phiên bản định dạng tệp chính sách được hỗ trợ.
pub const POLICY_VERSION: u64 = 1;
/// Trần kích thước tệp chính sách (byte) — chặn tệp bất thường làm chậm khởi động.
pub const POLICY_MAX_BYTES: usize = 64 * 1024;

/// Chính sách quản trị đã phân tích.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Policy {
    /// Khoá bắt buộc (cấu trúc lồng như `config.v1`).
    pub locked: Map<String, Value>,
    /// Giá trị ban đầu (cấu trúc lồng như `config.v1`).
    pub defaults: Map<String, Value>,
}

/// Lỗi đọc/phân tích chính sách — chỉ để `doctor` báo; runtime luôn fail-open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyError {
    /// Không đọc được tệp (quyền, I/O).
    Unreadable,
    /// Tệp quá lớn (> [`POLICY_MAX_BYTES`]).
    TooLarge,
    /// Không phải JSON hợp lệ hoặc sai cấu trúc (`locked`/`defaults` phải là object).
    Invalid,
    /// `policy_version` khác [`POLICY_VERSION`].
    Version,
    /// Áp lên cấu hình mặc định thì cấu hình không hợp lệ (giá trị sai kiểu/ngoài enum).
    BreaksConfig,
}

impl Policy {
    /// Phân tích nội dung `policy.json`. Thiếu `locked`/`defaults` = rỗng.
    pub fn parse(json: &str) -> Result<Self, PolicyError> {
        if json.len() > POLICY_MAX_BYTES {
            return Err(PolicyError::TooLarge);
        }
        let v: Value = serde_json::from_str(json).map_err(|_| PolicyError::Invalid)?;
        let obj = v.as_object().ok_or(PolicyError::Invalid)?;
        match obj.get("policy_version").and_then(Value::as_u64) {
            Some(POLICY_VERSION) => {}
            _ => return Err(PolicyError::Version),
        }
        let section = |name: &str| -> Result<Map<String, Value>, PolicyError> {
            match obj.get(name) {
                None | Some(Value::Null) => Ok(Map::new()),
                Some(Value::Object(m)) => Ok(m.clone()),
                Some(_) => Err(PolicyError::Invalid),
            }
        };
        let mut p = Policy {
            locked: section("locked")?,
            defaults: section("defaults")?,
        };
        // `config_version` không thuộc quyền chính sách.
        p.locked.remove("config_version");
        p.defaults.remove("config_version");
        // Tự học bật khi người dùng CHƯA quyết (`!decided || enabled`, `StyleProfile::effective_enabled`) ⇒
        // chính sách đặt `style_profile.enabled` phải đặt luôn `decided = true`, nếu không khoá "tắt tự
        // học" không có tác dụng (bắt được qua ảnh chụp Bảng điều khiển ENT-POLICY-1).
        mark_style_decided(&mut p.locked);
        mark_style_decided(&mut p.defaults);
        // Chính sách phải tạo được cấu hình hợp lệ khi áp lên cấu hình rỗng của người dùng.
        if parse_config(&apply_policy(None, &p)).is_err() {
            return Err(PolicyError::BreaksConfig);
        }
        Ok(p)
    }

    /// Không khoá, không đặt sẵn gì.
    pub fn is_empty(&self) -> bool {
        self.locked.is_empty() && self.defaults.is_empty()
    }

    /// Danh sách khoá bị khoá dạng đường chấm (`style_profile.enabled`), sắp xếp — để Bảng điều khiển
    /// hiện mục bị khoá và `doctor` liệt kê.
    pub fn locked_keys(&self) -> Vec<String> {
        let mut out = Vec::new();
        collect_paths("", &self.locked, &mut out);
        out.sort();
        out
    }

    /// Giá trị tại `dotted` theo chính sách đã cho (`locked` hoặc `defaults`).
    fn lookup_dotted<'a>(node: &'a Map<String, Value>, dotted: &str) -> Option<&'a Value> {
        let mut cur = node;
        let mut parts = dotted.split('.').peekable();
        while let Some(part) = parts.next() {
            let v = cur.get(part)?;
            if parts.peek().is_none() {
                return Some(v);
            }
            cur = v.as_object()?;
        }
        None
    }

    /// Giá trị bị khoá tại `dotted` (lá), nếu có — Bảng điều khiển hiện đúng giá trị công ty đặt.
    pub fn locked_value(&self, dotted: &str) -> Option<&Value> {
        Self::lookup_dotted(&self.locked, dotted)
    }

    /// Giá trị mặc định công ty đặt tại `dotted` (lá), nếu có.
    pub fn default_value(&self, dotted: &str) -> Option<&Value> {
        Self::lookup_dotted(&self.defaults, dotted)
    }

    /// `dotted` (vd `assist.mode`) có bị khoá không — kể cả khi cả nhánh cha bị khoá (`assist`).
    pub fn is_locked(&self, dotted: &str) -> bool {
        let mut node = &self.locked;
        let mut parts = dotted.split('.').peekable();
        while let Some(part) = parts.next() {
            match node.get(part) {
                None => return false,
                Some(Value::Object(m)) if parts.peek().is_some() => node = m,
                Some(_) => return true,
            }
        }
        true
    }
}

fn mark_style_decided(section: &mut Map<String, Value>) {
    if let Some(Value::Object(sp)) = section.get_mut("style_profile") {
        if sp.contains_key("enabled") {
            sp.insert("decided".into(), Value::Bool(true));
        }
    }
}

fn collect_paths(prefix: &str, m: &Map<String, Value>, out: &mut Vec<String>) {
    for (k, v) in m {
        let path = if prefix.is_empty() {
            k.clone()
        } else {
            format!("{prefix}.{k}")
        };
        match v {
            Value::Object(child) if !child.is_empty() => collect_paths(&path, child, out),
            _ => out.push(path),
        }
    }
}

/// Hợp nhất `over` vào `base` theo khoá lồng: object gộp đệ quy, giá trị khác (kể cả mảng) thay thế.
pub(crate) fn deep_merge(base: &mut Map<String, Value>, over: &Map<String, Value>) {
    for (k, v) in over {
        match (base.get_mut(k), v) {
            (Some(Value::Object(b)), Value::Object(o)) => deep_merge(b, o),
            _ => {
                base.insert(k.clone(), v.clone());
            }
        }
    }
}

/// Áp chính sách lên JSON cấu hình của người dùng (`None` = máy/người dùng mới, chưa có tệp).
/// Thứ tự: `defaults` ← người dùng ← `locked`. JSON người dùng hỏng ⇒ coi như chưa có.
#[must_use]
pub fn apply_policy(user_json: Option<&str>, policy: &Policy) -> String {
    let user: Map<String, Value> = user_json
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .and_then(|v| match v {
            Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default();
    let mut merged = policy.defaults.clone();
    deep_merge(&mut merged, &user);
    deep_merge(&mut merged, &policy.locked);
    merged.entry("config_version").or_insert(Value::from(1u64));
    Value::Object(merged).to_string()
}

/// Cấu hình hiệu lực = cấu hình người dùng + `policy`. Fail-open: chính sách làm hỏng cấu hình ⇒ dùng
/// cấu hình người dùng; cấu hình người dùng hỏng ⇒ `Err` như `parse_config` (caller giữ cấu hình cũ).
pub fn parse_config_with_policy(user_json: &str, policy: &Policy) -> Result<Config, ConfigError> {
    if policy.is_empty() {
        return parse_config(user_json);
    }
    let user = parse_config(user_json)?;
    Ok(parse_config(&apply_policy(Some(user_json), policy)).unwrap_or(user))
}

/// Cấu hình khi người dùng CHƯA có tệp: mặc định + `defaults` + `locked`.
#[must_use]
pub fn default_config_with_policy(policy: &Policy) -> Config {
    if policy.is_empty() {
        return Config::default();
    }
    parse_config(&apply_policy(None, policy)).unwrap_or_default()
}

/// Giá trị HIỂN THỊ trên Bảng điều khiển: cấu hình người dùng đang giữ (`cfg`) + `locked` của chính
/// sách — mục bị khoá hiện đúng giá trị công ty đặt. (Ghi lại cấu hình vẫn ghi giá trị người dùng;
/// bộ gõ luôn áp chính sách khi nạp — `effective_config`.)
#[must_use]
pub fn effective_from_config(cfg: &Config, policy: &Policy) -> Config {
    if policy.locked.is_empty() {
        return cfg.clone();
    }
    let Ok(user) = serde_json::to_string(cfg) else {
        return cfg.clone();
    };
    let locked_only = Policy {
        locked: policy.locked.clone(),
        defaults: Map::new(),
    };
    parse_config(&apply_policy(Some(&user), &locked_only)).unwrap_or_else(|_| cfg.clone())
}

/// Các khoá bị khoá nối bằng `\n` (cho C ABI `ime_policy_locked_keys` — Swift/GTK làm mờ mục tương ứng).
#[must_use]
pub fn locked_keys_text(policy: &Policy) -> String {
    policy.locked_keys().join("\n")
}

/// JSON để Bảng điều khiển và bản sao sandbox HIỂN THỊ: `defaults <- người dùng <- locked`, gộp ở
/// mức JSON nên GIỮ NGUYÊN khoá riêng của từng OS (`autostart`, `non_preedit`…) và giá trị người
/// dùng đã chọn, đồng thời điền `policy.defaults` cho mục người dùng chưa đặt.
/// Chính sách rỗng ⇒ trả nguyên văn.
#[must_use]
pub fn display_json(user_json: &str, policy: &Policy) -> String {
    if policy.is_empty() {
        return user_json.to_string();
    }
    apply_policy(Some(user_json), policy)
}

#[cfg(windows)]
fn windows_program_data() -> Option<PathBuf> {
    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }
    // FOLDERID_ProgramData = {62AB5D82-FDC1-4DC3-A9DD-070D1D495D97}
    const FOLDERID_PROGRAM_DATA: Guid = Guid {
        data1: 0x62AB_5D82,
        data2: 0xFDC1,
        data3: 0x4DC3,
        data4: [0xA9, 0xDD, 0x07, 0x0D, 0x1D, 0x49, 0x5D, 0x97],
    };
    const KF_FLAG_DONT_VERIFY: u32 = 0x0000_4000;
    #[link(name = "shell32")]
    extern "system" {
        fn SHGetKnownFolderPath(
            rfid: *const Guid,
            dw_flags: u32,
            h_token: *mut core::ffi::c_void,
            ppsz_path: *mut *mut u16,
        ) -> i32;
    }
    #[link(name = "ole32")]
    extern "system" {
        fn CoTaskMemFree(pv: *mut core::ffi::c_void);
    }
    let mut ptr: *mut u16 = core::ptr::null_mut();
    // SAFETY: FOLDERID_PROGRAM_DATA và ptr hợp lệ; con trỏ trả về được giải phóng bằng CoTaskMemFree.
    let hr = unsafe {
        SHGetKnownFolderPath(
            &FOLDERID_PROGRAM_DATA,
            KF_FLAG_DONT_VERIFY,
            core::ptr::null_mut(),
            &mut ptr,
        )
    };
    if hr < 0 || ptr.is_null() {
        if !ptr.is_null() {
            // SAFETY: ptr do SHGetKnownFolderPath cấp phát.
            unsafe { CoTaskMemFree(ptr.cast()) };
        }
        return None;
    }
    // SAFETY: SHGetKnownFolderPath trả chuỗi UTF-16 kết thúc bằng NUL khi thành công.
    unsafe {
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = core::slice::from_raw_parts(ptr, len);
        let os: std::ffi::OsString = std::os::windows::ffi::OsStringExt::from_wide(slice);
        CoTaskMemFree(ptr.cast());
        if os.is_empty() {
            None
        } else {
            Some(PathBuf::from(os))
        }
    }
}

/// Đường dẫn tệp chính sách toàn máy của OS hiện tại.
pub fn machine_policy_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        // E171: TUYỆT ĐỐI không đọc %ProgramData% (người dùng thường ghi HKCU\Environment là vượt khoá).
        let base = windows_program_data().unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        Some(base.join("TextVN").join("policy.json"))
    }
    #[cfg(target_os = "macos")]
    {
        Some(PathBuf::from(
            "/Library/Application Support/TextVN/policy.json",
        ))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Some(PathBuf::from("/etc/textvn/policy.json"))
    }
    #[cfg(not(any(windows, unix)))]
    {
        None
    }
}

/// Đọc + kiểm chính sách toàn máy. `Ok(None)` = không có tệp (máy không quản lý).
pub fn check_machine_policy() -> Result<Option<Policy>, PolicyError> {
    let Some(path) = machine_policy_path() else {
        return Ok(None);
    };
    match std::fs::metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(PolicyError::Unreadable),
        Ok(m) if m.len() as usize > POLICY_MAX_BYTES => return Err(PolicyError::TooLarge),
        Ok(_) => {}
    }
    let text = std::fs::read_to_string(&path).map_err(|_| PolicyError::Unreadable)?;
    Policy::parse(text.trim_start_matches('\u{feff}')).map(Some)
}

/// Chính sách toàn máy, đọc một lần mỗi tiến trình. Thiếu hoặc hỏng ⇒ rỗng (fail-open).
pub fn machine_policy() -> &'static Policy {
    static POLICY: OnceLock<Policy> = OnceLock::new();
    POLICY.get_or_init(|| check_machine_policy().ok().flatten().unwrap_or_default())
}

/// Điểm vào cho mọi đường nạp cấu hình lúc chạy (TSF, hook, Wayland, C ABI macOS/Linux, khay):
/// cấu hình người dùng (`None` = chưa có tệp) + chính sách toàn máy.
pub fn effective_config(user_json: Option<&str>) -> Result<Config, ConfigError> {
    let policy = machine_policy();
    match user_json {
        Some(s) => parse_config_with_policy(s, policy),
        None => Ok(default_config_with_policy(policy)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pol(json: &str) -> Policy {
        Policy::parse(json).expect("policy hợp lệ")
    }

    const USER: &str = r#"{"config_version":1,"method":"vni","suggest":{"enabled":true},"style_profile":{"enabled":true}}"#;

    /// Dương: khoá thắng cấu hình người dùng; khoá lồng chỉ đè đúng khoá con.
    #[test]
    fn ent_policy_duong_khoa_thang_nguoi_dung() {
        let p = pol(
            r#"{"policy_version":1,"locked":{"method":"telex","style_profile":{"enabled":false}}}"#,
        );
        let c = parse_config_with_policy(USER, &p).unwrap();
        assert_eq!(c.method, crate::Method::Telex);
        assert!(!c.style_profile.enabled);
        assert!(c.suggest.enabled, "khoá khác của người dùng giữ nguyên");
        assert!(p.is_locked("method") && p.is_locked("style_profile.enabled"));
        assert!(!p.is_locked("suggest.enabled"));
        assert_eq!(
            p.locked_keys(),
            vec!["method", "style_profile.decided", "style_profile.enabled"]
        );
        assert_eq!(p.locked_value("method"), Some(&Value::from("telex")));
        assert_eq!(
            p.locked_value("style_profile.enabled"),
            Some(&Value::from(false))
        );
        assert_eq!(p.locked_value("suggest.enabled"), None);
        assert_eq!(p.locked_value("method.x"), None);
    }

    /// Dương/âm: khoá "tắt tự học" thật sự tắt (`effective_enabled` mà bộ gõ dùng) dù người dùng chưa từng
    /// chọn; mặc định công ty "tắt" áp cho người chưa chọn, không đè người đã chọn bật.
    #[test]
    fn ent_policy_tat_tu_hoc_co_hieu_luc() {
        let fresh_user = r#"{"config_version":1}"#;
        let locked = pol(r#"{"policy_version":1,"locked":{"style_profile":{"enabled":false}}}"#);
        assert!(!parse_config_with_policy(fresh_user, &locked)
            .unwrap()
            .style_profile
            .effective_enabled());
        assert!(!default_config_with_policy(&locked)
            .style_profile
            .effective_enabled());
        assert!(
            !effective_from_config(&parse_config(fresh_user).unwrap(), &locked)
                .style_profile
                .effective_enabled()
        );
        assert!(locked
            .locked_keys()
            .iter()
            .any(|i| i == "style_profile.decided"));
        let def = pol(r#"{"policy_version":1,"defaults":{"style_profile":{"enabled":false}}}"#);
        assert!(!parse_config_with_policy(fresh_user, &def)
            .unwrap()
            .style_profile
            .effective_enabled());
        let chose_on = r#"{"config_version":1,"style_profile":{"enabled":true,"decided":true}}"#;
        assert!(parse_config_with_policy(chose_on, &def)
            .unwrap()
            .style_profile
            .effective_enabled());
    }

    /// Dương: `defaults` chỉ dùng khi người dùng chưa tự đặt; máy mới (chưa có tệp) nhận cả hai.
    #[test]
    fn ent_policy_duong_mac_dinh_chi_khi_nguoi_dung_chua_dat() {
        let p =
            pol(r#"{"policy_version":1,"defaults":{"method":"telex","assist":{"mode":"off"}}}"#);
        let c = parse_config_with_policy(USER, &p).unwrap();
        assert_eq!(c.method, crate::Method::Vni, "người dùng đã chọn VNI ⇒ giữ");
        assert_eq!(
            c.assist.mode,
            crate::AssistMode::Off,
            "người dùng chưa đặt ⇒ theo mặc định công ty"
        );
        let fresh = default_config_with_policy(&p);
        assert_eq!(fresh.method, crate::Method::Telex);
        assert_eq!(fresh.assist.mode, crate::AssistMode::Off);
    }

    /// Âm: chính sách hỏng/sai phiên bản/làm hỏng cấu hình bị từ chối; runtime fail-open.
    #[test]
    fn ent_policy_am_chinh_sach_hong_bi_bo_qua() {
        assert_eq!(Policy::parse("{"), Err(PolicyError::Invalid));
        assert_eq!(Policy::parse("[]"), Err(PolicyError::Invalid));
        assert_eq!(Policy::parse(r#"{"locked":{}}"#), Err(PolicyError::Version));
        assert_eq!(
            Policy::parse(r#"{"policy_version":2}"#),
            Err(PolicyError::Version)
        );
        assert_eq!(
            Policy::parse(r#"{"policy_version":1,"locked":"telex"}"#),
            Err(PolicyError::Invalid)
        );
        assert_eq!(
            Policy::parse(r#"{"policy_version":1,"locked":{"method":"khong-co"}}"#),
            Err(PolicyError::BreaksConfig)
        );
        // Cấu hình người dùng hỏng ⇒ Err như cũ (caller giữ cấu hình đang chạy).
        let p = pol(r#"{"policy_version":1,"locked":{"method":"telex"}}"#);
        assert!(parse_config_with_policy("{oops", &p).is_err());
    }

    /// Dương: Bảng điều khiển hiện giá trị bị khoá; mục không khoá giữ giá trị người dùng.
    #[test]
    fn ent_policy_duong_hien_thi_gia_tri_bi_khoa() {
        let p = pol(
            r#"{"policy_version":1,"locked":{"style_profile":{"enabled":false}},"defaults":{"method":"telex"}}"#,
        );
        let user = parse_config(USER).unwrap();
        let shown = effective_from_config(&user, &p);
        assert!(!shown.style_profile.enabled);
        assert_eq!(
            shown.method,
            crate::Method::Vni,
            "defaults không đè giá trị đang hiển thị"
        );
        assert_eq!(
            locked_keys_text(&p),
            "style_profile.decided\nstyle_profile.enabled"
        );
    }

    /// Dương: JSON hiển thị giữ khoá riêng của OS (không có trong `Config`) và thay giá trị bị khoá.
    #[test]
    fn ent_policy_display_json_giu_khoa_rieng_os() {
        let p = pol(r#"{"policy_version":1,"locked":{"method":"telex"}}"#);
        let user = r#"{"config_version":1,"method":"vni","non_preedit":true,"autostart":false}"#;
        let v: serde_json::Value = serde_json::from_str(&display_json(user, &p)).unwrap();
        assert_eq!(v["method"], "telex");
        assert_eq!(v["non_preedit"], true);
        assert_eq!(v["autostart"], false);
        let empty = pol(r#"{"policy_version":1}"#);
        assert_eq!(display_json(user, &empty), user);
    }

    /// Biên: chính sách rỗng = hành vi cũ; `config_version` không bị chính sách đổi; tệp quá lớn bị chặn;
    /// khoá cả nhánh cha coi mọi khoá con là bị khoá.
    #[test]
    fn ent_policy_bien() {
        let empty = pol(r#"{"policy_version":1}"#);
        assert!(empty.is_empty());
        assert_eq!(
            parse_config_with_policy(USER, &empty).unwrap(),
            parse_config(USER).unwrap()
        );
        assert_eq!(default_config_with_policy(&empty), Config::default());
        let p =
            pol(r#"{"policy_version":1,"locked":{"config_version":99,"assist":{"mode":"off"}}}"#);
        assert!(p.locked.get("config_version").is_none());
        assert!(parse_config_with_policy(USER, &p).is_ok());
        let big = format!(
            r#"{{"policy_version":1,"x":"{}"}}"#,
            "a".repeat(POLICY_MAX_BYTES)
        );
        assert_eq!(Policy::parse(&big), Err(PolicyError::TooLarge));
        let whole =
            pol(r#"{"policy_version":1,"locked":{"assist":{"mode":"off","auto_fix":"off"}}}"#);
        assert!(whole.is_locked("assist.mode") && whole.is_locked("assist.auto_fix"));
        assert!(!whole.is_locked("assist.language"));
    }

    /// E171: `display_json` phải điền `policy.defaults` cho khoá người dùng chưa đặt, giữ giá trị
    /// người dùng đã chọn, và áp `locked`. Windows tra `FOLDERID_ProgramData`, bỏ qua `%ProgramData%`.
    #[test]
    fn ent_policy_e171_display_defaults_and_known_folder() {
        let p = pol(
            r#"{"policy_version":1,"defaults":{"method":"telex","assist":{"mode":"off"}},"locked":{"math":{"enabled":false}}}"#,
        );
        let user = r#"{"config_version":1,"method":"vni","autostart":true}"#;
        let v: serde_json::Value = serde_json::from_str(&display_json(user, &p)).unwrap();
        assert_eq!(v["method"], "vni", "người dùng đã chọn VNI ⇒ giữ");
        assert_eq!(v["assist"]["mode"], "off", "chưa đặt ⇒ điền defaults");
        assert_eq!(v["math"]["enabled"], false, "locked thắng mọi nguồn");
        assert_eq!(v["autostart"], true);
        assert_eq!(p.default_value("assist.mode"), Some(&Value::from("off")));

        #[cfg(windows)]
        {
            let path = machine_policy_path().expect("Windows phải có đường dẫn policy");
            let kf = windows_program_data().expect("FOLDERID_ProgramData phải giải được");
            assert_eq!(path, kf.join("TextVN").join("policy.json"));
            assert!(!include_str!("policy.rs").contains(concat!("var_os(", "\"ProgramData\")")));
        }
    }
}
