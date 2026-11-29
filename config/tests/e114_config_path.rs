// SPDX-License-Identifier: GPL-3.0-or-later
//! E114 — đường dẫn tệp TextVN MỘT nguồn: luật Linux khớp `lc_textvn_file_path` của adapter C (IBus/Fcitx5).
//! Trước đây `textvn config init` (cli/src/main.rs) có bản chép riêng bỏ qua `XDG_CONFIG_HOME` ⇒ ghi config vào
//! `~/.config` trong khi bộ gõ + doctor đọc `$XDG_CONFIG_HOME/TextVN`.

use std::ffi::OsStr;
use std::path::Path;
use textvn_config::linux_file_path;

#[test]
fn e114_xdg_tuyet_doi_thang_home() {
    assert_eq!(
        linux_file_path(
            Some(OsStr::new("/xdg")),
            Some(OsStr::new("/home/u")),
            "config.json"
        ),
        Some(Path::new("/xdg").join("TextVN").join("config.json"))
    );
}

#[test]
fn e114_xdg_tuong_doi_hoac_rong_bi_bo_qua_nhu_ban_c() {
    let want = Some(
        Path::new("/home/u")
            .join(".config/TextVN")
            .join("state.json"),
    );
    assert_eq!(
        linux_file_path(
            Some(OsStr::new("rel/dir")),
            Some(OsStr::new("/home/u")),
            "state.json"
        ),
        want
    );
    assert_eq!(
        linux_file_path(
            Some(OsStr::new("")),
            Some(OsStr::new("/home/u")),
            "state.json"
        ),
        want
    );
    assert_eq!(
        linux_file_path(None, Some(OsStr::new("/home/u")), "state.json"),
        want
    );
}

#[test]
fn e114_thieu_home_va_xdg_thi_khong_co_duong_dan() {
    assert_eq!(linux_file_path(None, None, "config.json"), None);
    assert_eq!(
        linux_file_path(None, Some(OsStr::new("")), "config.json"),
        None
    );
}

/// Bản C còn là nguồn thứ hai tới khi gọi về Rust — luật "XDG bắt đầu bằng '/'" phải còn trong mã C.
#[test]
fn e114_ban_c_cung_luat() {
    let c = include_str!("../../adapters/linux-common/src/compose.c");
    let i = c.find("int lc_textvn_file_path(").expect("còn hàm C");
    let body: String = c[i..].chars().take(600).collect();
    assert!(body.contains("getenv(\"XDG_CONFIG_HOME\")"));
    assert!(body.contains("xdg && xdg[0] == '/'"));
    assert!(body.contains("\"%s/.config/TextVN/%s\""));
}

/// CLI không được có bản chép riêng nữa (G22): cả `config init` lẫn doctor gọi `textvn_config::config_path()`.
#[test]
fn e114_cli_dung_mot_nguon() {
    for (name, src) in [
        ("cli/src/main.rs", include_str!("../../cli/src/main.rs")),
        ("cli/src/doctor.rs", include_str!("../../cli/src/doctor.rs")),
    ] {
        let i = src
            .find("fn config_path() -> Option<PathBuf> {")
            .expect("còn hàm bọc");
        let body: String = src[i..].chars().take(300).collect();
        assert!(
            body.contains("textvn_config::config_path()"),
            "{name} phải gọi nguồn chung"
        );
        assert!(
            !body.contains("var_os(\"HOME\")"),
            "{name} còn tự dựng đường dẫn"
        );
    }
}
