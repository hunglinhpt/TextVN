// SPDX-License-Identifier: GPL-3.0-or-later
//! DIAG-110 — tóm tắt chẩn đoán DÙNG CHUNG cho mọi bảng "Chẩn đoán & xuất log" (G22). Trước đây macOS tự viết
//! báo cáo bằng Swift, chỉ có phiên bản + xung đột + đuôi log: thiếu tình trạng `config.json`, chính sách quản
//! trị của công ty, bản ghi panic. Nay lõi Rust trả một JSON (C ABI `ime_diag_summary_json`), Swift chỉ hiển thị.
//!
//! G8/S2: chỉ trạng thái + số đếm + tên khoá cấu hình; KHÔNG nội dung người dùng (gõ tắt, từ điển, chữ đã gõ),
//! KHÔNG thông điệp động của panic; đường dẫn thay thư mục nhà bằng `~`.

use std::path::Path;

/// Số bản ghi panic trong đuôi `panic.log` (mỗi bản ghi mở bằng dòng `=== TextVN panic`).
#[must_use]
pub fn count_panic_records(text: &str) -> usize {
    text.matches("=== TextVN panic").count()
}

/// Thay thư mục nhà bằng `~` (so khớp không phân biệt hoa/thường ASCII — đường dẫn Windows/macOS).
#[must_use]
pub fn redact_home(s: &str, home: Option<&str>) -> String {
    let Some(h) = home.filter(|h| h.len() >= 3) else {
        return s.to_string();
    };
    let lower = s.to_ascii_lowercase();
    let needle = h.to_ascii_lowercase();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while let Some(pos) = lower[i..].find(&needle) {
        out.push_str(&s[i..i + pos]);
        out.push('~');
        i += pos + needle.len();
    }
    out.push_str(&s[i..]);
    out
}

/// Trạng thái `config.json`: `missing` (chạy mặc định), `ok`, `invalid` (+ lỗi — thông điệp lỗi của
/// `parse_config` không chứa nội dung tệp, test `error_messages_contain_no_config_content`), `unreadable`.
fn config_status(path: Option<&Path>) -> (String, Option<String>) {
    let Some(p) = path else {
        return ("unknown".into(), None);
    };
    if !p.exists() {
        return ("missing".into(), None);
    }
    match std::fs::read_to_string(p) {
        Err(_) => ("unreadable".into(), None),
        Ok(raw) => match crate::parse_config(&raw) {
            Ok(_) => ("ok".into(), None),
            Err(e) => ("invalid".into(), Some(e.to_string())),
        },
    }
}

/// JSON tóm tắt: `config` (đường dẫn, trạng thái, lỗi), `policy` (trạng thái, mục bị khoá, có mặc định công ty),
/// `panic` (số bản ghi gần đây). `config_path` / `panic_dir` / `home` truyền vào để test được; bản thật dùng
/// [`summary_json_default`].
#[must_use]
pub fn summary_json(
    config_path: Option<&Path>,
    panic_dir: Option<&Path>,
    home: Option<&str>,
) -> String {
    let (cfg_status, cfg_error) = config_status(config_path);
    let (pol_status, locked, has_defaults) = match crate::policy::check_machine_policy() {
        Ok(None) => ("none".to_string(), Vec::new(), false),
        Ok(Some(p)) => ("ok".to_string(), p.locked_keys(), !p.defaults.is_empty()),
        Err(e) => (format!("invalid: {e:?}"), Vec::new(), false),
    };
    let panic_records = panic_dir
        .and_then(|d| crate::crash::read_panic_log_tail(d, 64 * 1024))
        .map_or(0, |t| count_panic_records(&t));
    let obj = serde_json::json!({
        "config": {
            "path": config_path.map(|p| redact_home(&p.display().to_string(), home)),
            "status": cfg_status,
            "error": cfg_error,
        },
        "policy": {
            "path": crate::policy::machine_policy_path().map(|p| p.display().to_string()),
            "status": pol_status,
            "locked_keys": locked,
            "has_defaults": has_defaults,
        },
        "panic": { "recent_records": panic_records },
    });
    serde_json::to_string_pretty(&obj).unwrap_or_else(|_| "{}".into())
}

/// [`summary_json`] với đường dẫn thật của máy (cấu hình per-OS, thư mục `panic.log`, `$HOME`).
#[must_use]
pub fn summary_json_default() -> String {
    let home = std::env::var("HOME")
        .ok()
        .or_else(|| std::env::var("USERPROFILE").ok());
    let cfg = crate::config_path();
    let panic_dir = crate::crash::default_log_dir();
    summary_json(cfg.as_deref(), panic_dir.as_deref(), home.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("textvn-diag-{tag}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        d
    }

    /// Dương: cấu hình hợp lệ ⇒ `ok`; đường dẫn đã thay thư mục nhà bằng `~`; panic đếm đúng.
    #[test]
    fn diag110_duong_tom_tat_cau_hinh_hop_le() {
        let d = tmpdir("ok");
        let cfg = d.join("config.json");
        std::fs::write(&cfg, r#"{"config_version":1}"#).unwrap();
        std::fs::write(
            d.join(crate::crash::PANIC_LOG_FILE),
            "=== TextVN panic a\n...\n=== TextVN panic b\n",
        )
        .unwrap();
        let home = d.parent().unwrap().display().to_string();
        let v: serde_json::Value =
            serde_json::from_str(&summary_json(Some(&cfg), Some(&d), Some(&home))).unwrap();
        assert_eq!(v["config"]["status"], "ok");
        assert!(v["config"]["path"].as_str().unwrap().starts_with('~'));
        assert_eq!(v["panic"]["recent_records"], 2);
        assert!(v["policy"]["status"].is_string());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Âm: cấu hình hỏng ⇒ `invalid` kèm lỗi nhưng KHÔNG lộ nội dung tệp (G8).
    #[test]
    fn diag110_am_cau_hinh_hong_khong_lo_noi_dung() {
        let d = tmpdir("bad");
        let cfg = d.join("config.json");
        std::fs::write(&cfg, r#"{"config_version":1,"macros":"BI MAT CONG TY"#).unwrap();
        let out = summary_json(Some(&cfg), None, None);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["config"]["status"], "invalid");
        assert!(!out.contains("BI MAT"), "{out}");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Biên: không có tệp ⇒ `missing`; không biết đường dẫn ⇒ `unknown`; không có panic.log ⇒ 0.
    #[test]
    fn diag110_bien_thieu_tep() {
        let d = tmpdir("none");
        let v: serde_json::Value = serde_json::from_str(&summary_json(
            Some(&d.join("khong-co.json")),
            Some(&d),
            None,
        ))
        .unwrap();
        assert_eq!(v["config"]["status"], "missing");
        assert_eq!(v["panic"]["recent_records"], 0);
        let v: serde_json::Value = serde_json::from_str(&summary_json(None, None, None)).unwrap();
        assert_eq!(v["config"]["status"], "unknown");
        assert_eq!(
            redact_home("C:\\Users\\An\\x", Some("c:\\users\\an")),
            "~\\x"
        );
        assert_eq!(
            redact_home("/x", Some("/")),
            "/x",
            "thư mục nhà quá ngắn ⇒ không thay"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
