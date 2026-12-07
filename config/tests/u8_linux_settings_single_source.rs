// SPDX-License-Identifier: GPL-3.0-or-later
//! U-8 (ADR-016) — cửa sổ Cài đặt Linux có MỘT nguồn cho GTK4 và GTK3: `settings_window.c` + lớp tương thích `gtk_compat.h`.
//! Dương: chỉ còn một tệp `settings_window*.c`, CMake dùng nó cho cả hai bản GTK. Âm: tên API riêng của một bản GTK không lọt vào
//! tệp chính, không `#if` theo phiên bản GTK. Biên: mọi `tvg_*` đang dùng đều được định nghĩa, và mỗi hàm bọc có đủ hai nhánh.

use std::collections::BTreeSet;
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../adapters/linux-settings")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(dir().join(rel)).unwrap_or_else(|e| panic!("đọc {rel}: {e}"))
}

/// Mọi định danh `tvg_xxx` trong `src`.
fn tvg_idents(src: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let b = src.as_bytes();
    let mut i = 0;
    while i + 4 <= b.len() {
        if &b[i..i + 4] == b"tvg_"
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let mut j = i;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            if j > i + 4 {
                out.insert(src[i..j].to_owned());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// Dương: chỉ MỘT tệp `settings_window*.c`; CMake chọn nó cho cả GTK4 lẫn GTK3.
#[test]
fn u8_chi_con_mot_tep_cua_so_va_cmake_dung_chung() {
    let mut files: Vec<String> = std::fs::read_dir(dir().join("src"))
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("settings_window") && n.ends_with(".c"))
        .collect();
    files.sort();
    assert_eq!(
        files,
        ["settings_window.c"],
        "phải còn đúng một nguồn: {files:?}"
    );
    let cm = read("CMakeLists.txt");
    assert!(
        !cm.contains("settings_window_gtk3"),
        "CMake còn trỏ tệp GTK3 riêng"
    );
    assert_eq!(
        cm.matches("set(TEXTVN_GTK_SRC src/settings_window.c)")
            .count(),
        2,
        "cả nhánh GTK4 và GTK3 phải dùng src/settings_window.c"
    );
    assert!(dir().join("src/gtk_compat.h").exists());
}

/// Âm: tệp chính không chứa API riêng của một bản GTK và không rẽ nhánh theo phiên bản.
#[test]
fn u8_tep_chinh_khong_co_api_rieng_cua_mot_ban_gtk() {
    let src = read("src/settings_window.c");
    for api in [
        // chỉ có ở GTK4
        "gtk_box_append",
        "gtk_window_set_child",
        "gtk_window_set_default_widget",
        "gtk_check_button_",
        "gtk_drop_down_",
        "GtkDropDown",
        "GtkCheckButton",
        "gtk_widget_add_css_class",
        "gtk_shortcut",
        "gtk_frame_set_child",
        "gtk_scrolled_window_set_child",
        "gtk_label_set_wrap",
        "gtk_window_destroy",
        // chỉ có ở GTK3
        "gtk_box_pack_start",
        "gtk_container_add",
        "gtk_combo_box",
        "gtk_toggle_button_",
        "gtk_radio_button_",
        "gtk_widget_show_all",
        "gtk_widget_destroy",
        "gtk_label_set_line_wrap",
        "gtk_style_context_",
        "GDK_KEY_",
    ] {
        assert!(
            !src.contains(api),
            "settings_window.c còn dùng API riêng một bản GTK: {api}"
        );
    }
    assert!(
        !src.contains("GTK_MAJOR_VERSION")
            && !src.contains("TVG_GTK4")
            && !src
                .lines()
                .any(|l| l.starts_with("#if ") || l.starts_with("#elif")),
        "settings_window.c không được rẽ nhánh theo phiên bản GTK (đưa vào gtk_compat.h)"
    );
}

/// Biên: mọi `tvg_*` được dùng ở tệp chính đều được định nghĩa trong `gtk_compat.h`; mỗi hàm bọc có đủ nhánh GTK4 và GTK3.
#[test]
fn u8_moi_ham_boc_duoc_dinh_nghia_va_co_du_hai_nhanh() {
    let src = read("src/settings_window.c");
    let hdr = read("src/gtk_compat.h");
    let used = tvg_idents(&src);
    assert!(used.len() >= 15, "ít hàm tvg_* bất thường: {used:?}");
    let defined = tvg_idents(&hdr);
    for name in &used {
        let def = format!("{name}(");
        assert!(
            defined.contains(name) && hdr.contains(&def),
            "{name} dùng ở settings_window.c nhưng chưa định nghĩa trong gtk_compat.h"
        );
    }
    // Cả hai nhánh cùng tồn tại: API đặc trưng GTK4 và GTK3 đều có mặt trong lớp tương thích.
    for api in [
        "gtk_box_append",
        "gtk_box_pack_start",
        "gtk_drop_down_new_from_strings",
        "gtk_combo_box_text_new",
    ] {
        assert!(hdr.contains(api), "gtk_compat.h thiếu nhánh dùng {api}");
    }
    // Mỗi `#if TVG_GTK4` phải có `#else` tương ứng ở các hàm hai nhánh (trừ khối chỉ-GTK3 đã chú thích `!TVG_GTK4`).
    let ifs = hdr.matches("#if TVG_GTK4").count();
    let elses = hdr.matches("#else").count();
    assert!(elses >= ifs - 1, "#if TVG_GTK4={ifs} nhưng #else={elses}");
}
