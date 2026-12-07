// SPDX-License-Identifier: GPL-3.0-or-later
//! U-9b lô D — chữ của cửa sổ Cài đặt Linux (GTK4 + GTK3) và bảng emoji IBus/Fcitx5 nằm trong `data/ui/strings.toml` (hậu tố `_linux`),
//! hai tệp GTK dùng CHUNG một mục (G22, tiền đề U-8). Mã C điền chỗ giữ bằng `tv_ui_fmt`; test này khoá tên chỗ giữ khớp mã gọi.

fn catalog() -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/ui/strings.toml");
    std::fs::read_to_string(p).expect("đọc data/ui/strings.toml")
}

fn vi_of(toml: &str, id: &str) -> Option<String> {
    let want = format!("id = \"{id}\"");
    let mut lines = toml.lines();
    while let Some(l) = lines.next() {
        if l.trim() == want {
            for v in lines.by_ref() {
                if let Some(rest) = v.strip_prefix("vi = \"") {
                    return Some(rest.trim_end_matches('"').to_owned());
                }
            }
        }
    }
    None
}

/// (id, các chỗ giữ mà mã C truyền cho `tv_ui_fmt`, theo thứ tự xuất hiện).
const CASES: [(&str, &[&str]); 17] = [
    ("err_open_dir_title_linux", &[]),
    ("err_open_browser_title_linux", &[]),
    ("diag_cli_missing_title_linux", &[]),
    ("diag_cli_missing_body_linux", &[]),
    ("diag_exec_error_linux", &["err"]),
    ("diag_unknown_linux", &[]),
    ("diag_export_failed_linux", &["err"]),
    ("diag_no_detail_linux", &[]),
    ("title_panel_locked_linux", &["lock"]),
    ("macro_invalid_title_linux", &[]),
    ("macro_invalid_body_linux", &["line", "msg"]),
    ("macro_invalid_fallback_linux", &[]),
    ("words_save_failed_title_linux", &[]),
    ("words_save_failed_body_linux", &[]),
    ("config_corrupt_body_linux", &[]),
    ("emoji_aux_query_linux", &["query"]),
    ("emoji_aux_browse_linux", &["icon", "name"]),
];

fn placeholders(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find('{') {
        let Some(j) = rest[i..].find('}') else { break };
        out.push(rest[i + 1..i + j].to_owned());
        rest = &rest[i + j + 1..];
    }
    out
}

/// Dương: mọi mục có mặt, chỗ giữ đúng tên mã C truyền vào (không thiếu, không thừa).
#[test]
fn u9b_d_linux_moi_muc_co_mat_va_cho_giu_khop_ma_goi() {
    let t = catalog();
    for (id, want) in CASES {
        let v = vi_of(&t, id).unwrap_or_else(|| panic!("thiếu {id}"));
        assert_eq!(placeholders(&v), want, "{id}: {v}");
    }
}

/// Âm: không còn định dạng printf `%s`/`%u` (đã chuyển sang `{ten}`), không dấu backtick (cổng e160), không mục `_win`/`_mac` lẫn vào.
#[test]
fn u9b_d_linux_khong_con_printf_hay_backtick() {
    let t = catalog();
    for (id, _) in CASES {
        let v = vi_of(&t, id).unwrap();
        assert!(
            !v.contains("%s") && !v.contains("%u") && !v.contains('`'),
            "{id}: {v}"
        );
    }
    for suffix in ["win", "mac"] {
        assert!(
            vi_of(&t, &format!("diag_cli_missing_body_{suffix}")).is_none(),
            "mục chỉ Linux không được có bản {suffix}"
        );
    }
}

/// Biên: mã nguồn GTK4 và GTK3 không còn chép chữ (cùng một mục), và bản aux emoji giữ nguyên câu cũ.
#[test]
fn u9b_d_linux_hai_tep_gtk_khong_chep_chu_va_aux_emoji_giu_cau_cu() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for f in [
        "adapters/linux-settings/src/settings_window.c",
        "adapters/linux-settings/src/settings_window_gtk3.c",
    ] {
        let src = std::fs::read_to_string(root.join(f)).unwrap();
        for lit in [
            "Không mở được thư mục",
            "Không mở được trình duyệt",
            "Bảng gõ tắt chưa hợp lệ",
            "Lưu từ điển thất bại",
            "Phím chuyển:   Ctrl + Shift",
            "File cấu hình bị hỏng",
        ] {
            assert!(!src.contains(lit), "{f} còn chép tay `{lit}`");
        }
    }
    let t = catalog();
    assert_eq!(
        vi_of(&t, "emoji_aux_query_linux").unwrap(),
        "🔍 {query}  (Enter chèn · Esc đóng)"
    );
    assert_eq!(
        vi_of(&t, "emoji_aux_browse_linux").unwrap(),
        "{icon} {name}  |  Gõ tìm · Tab nhóm · 1-9/Enter chèn"
    );
}

/// macOS (cùng lô D): mục `_mac` có mặt, chỗ giữ khớp mã Swift gọi `UiStrings.fmt`, không lẫn printf/backtick.
const MAC: [(&str, &[&str]); 22] = [
    ("front_app_default_mac", &[]),
    ("tray_tip_mac", &["mode"]),
    ("tray_mode_vi_mac", &[]),
    ("tray_mode_en_mac", &[]),
    ("menu_ax_granted_mac", &[]),
    ("menu_ax_request_mac", &[]),
    ("ax_granted_body_mac", &[]),
    ("health_off_mac", &[]),
    ("heartbeat_none_mac", &[]),
    ("heartbeat_line_mac", &["pid", "age", "warn"]),
    ("uninstall_ask_title_mac", &[]),
    ("uninstall_ask_body_mac", &[]),
    ("uninstall_script_missing_mac", &[]),
    ("uninstall_done_mac", &[]),
    ("uninstall_cancelled_mac", &[]),
    ("uninstall_incomplete_mac", &["log"]),
    ("conflict_installed_mac", &["name"]),
    ("conflict_apple_vi_mac", &["mode"]),
    ("tip_prefs_help_mac", &[]),
    ("tip_math_mac", &[]),
    ("macro_problem_mac", &["msg"]),
    ("doc_too_long_mac", &["limit"]),
];

#[test]
fn u9b_d_mac_cho_giu_khop_ma_swift_va_khong_printf_backtick() {
    let t = catalog();
    for (id, want) in MAC {
        let v = vi_of(&t, id).unwrap_or_else(|| panic!("thiếu {id}"));
        assert_eq!(placeholders(&v), want, "{id}: {v}");
        assert!(
            !v.contains("%@") && !v.contains("%d") && !v.contains('`'),
            "{id}: {v}"
        );
    }
}

/// Biên: mã Swift không còn chép các câu đã chuyển; chữ gỡ cài đặt không lẫn sang Linux/Windows.
#[test]
fn u9b_d_mac_swift_khong_chep_chu_va_khong_lan_he_khac() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let dir = root.join("adapters/macos-app/Sources/TextVNAppLib");
    for (f, lits) in [
        (
            "AppDelegate.swift",
            vec![
                "Gỡ cài đặt TextVN?",
                "Yêu cầu quyền Accessibility...",
                "chưa có (IMK",
            ],
        ),
        ("SettingsView.swift", vec!["(đã cài)", "Chưa thêm được"]),
        ("DocumentCheckService.swift", vec!["Xem trước sửa chính tả"]),
    ] {
        let src = std::fs::read_to_string(dir.join(f)).unwrap();
        for lit in lits {
            assert!(!src.contains(lit), "{f} còn chép tay `{lit}`");
        }
    }
    let t = catalog();
    assert!(vi_of(&t, "uninstall_done_win").is_none());
    assert!(vi_of(&t, "uninstall_done_linux").is_none());
}
