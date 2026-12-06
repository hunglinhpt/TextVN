// SPDX-License-Identifier: GPL-3.0-or-later
//! SETUP-OS — nút "Cài & bật" của cửa sổ Hướng dẫn đổi theo hệ điều hành: Windows `[Cài & bật TSF]`, Linux `[Bật trong IBus/Fcitx5]`,
//! macOS `[Bật trong Nguồn nhập]`. Bài hướng dẫn của từng hệ điều hành phải gọi ĐÚNG tên nút của hệ đó (không lẫn TSF sang Linux/macOS).
//! Nguồn duy nhất của chữ: `data/ui/strings.toml` (G22).

fn catalog() -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/ui/strings.toml");
    std::fs::read_to_string(p).expect("đọc data/ui/strings.toml")
}

/// Giá trị `vi` của mục `[[string]]` có `id`; `None` nếu không có.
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

const OSES: [(&str, &str); 3] = [
    ("win", "TSF"),
    ("linux", "IBus/Fcitx5"),
    ("mac", "Nguồn nhập"),
];

/// Dương: mỗi hệ điều hành có nhãn nút + gợi ý, và bài hướng dẫn của hệ đó gọi đúng `[nhãn]`; nhãn nêu đúng thành phần của hệ đó.
#[test]
fn setup_nut_moi_he_dieu_hanh_co_nhan_goi_y_va_bai_huong_dan_goi_dung_ten() {
    let t = catalog();
    for (os, dep) in OSES {
        let btn =
            vi_of(&t, &format!("btn_setup_{os}")).unwrap_or_else(|| panic!("thiếu btn_setup_{os}"));
        let tip =
            vi_of(&t, &format!("tip_setup_{os}")).unwrap_or_else(|| panic!("thiếu tip_setup_{os}"));
        let help = vi_of(&t, &format!("help_setup_{os}"))
            .unwrap_or_else(|| panic!("thiếu help_setup_{os}"));
        assert!(btn.contains(dep), "{os}: nhãn `{btn}` phải nêu `{dep}`");
        assert!(!tip.is_empty(), "{os}: thiếu gợi ý");
        assert!(
            help.contains(&format!("[{btn}]")),
            "{os}: bài hướng dẫn phải gọi `[{btn}]`: {help}"
        );
    }
}

/// Âm: Linux và macOS không nhắc TSF/Windows ở nhãn, gợi ý, hướng dẫn; Windows không nhắc IBus/Fcitx5/Nguồn nhập.
#[test]
fn setup_khong_lan_thanh_phan_giua_cac_he_dieu_hanh() {
    let t = catalog();
    for os in ["linux", "mac"] {
        for kind in ["btn_setup", "tip_setup", "help_setup"] {
            let s = vi_of(&t, &format!("{kind}_{os}")).unwrap();
            assert!(
                !s.contains("TSF") && !s.contains("Windows"),
                "{kind}_{os} lẫn Windows: {s}"
            );
        }
    }
    for kind in ["btn_setup", "tip_setup", "help_setup"] {
        let s = vi_of(&t, &format!("{kind}_win")).unwrap();
        assert!(
            !s.contains("IBus") && !s.contains("Fcitx5") && !s.contains("Nguồn nhập"),
            "{kind}_win lẫn Linux/macOS: {s}"
        );
    }
}

/// Biên: ba nhãn khác nhau từng đôi một (không hệ nào dùng nhầm nhãn hệ khác) và chỉ Linux có chữ lỗi "không thấy công cụ".
#[test]
fn setup_nhan_khac_nhau_va_chu_loi_chi_o_linux() {
    let t = catalog();
    let labels: Vec<String> = OSES
        .iter()
        .map(|(os, _)| vi_of(&t, &format!("btn_setup_{os}")).unwrap())
        .collect();
    assert!(
        labels[0] != labels[1] && labels[1] != labels[2] && labels[0] != labels[2],
        "{labels:?}"
    );
    let body = vi_of(&t, "err_setup_tool_body_linux").unwrap();
    assert!(
        body.contains("ibus-setup") && body.contains("fcitx5-configtool"),
        "{body}"
    );
    assert!(
        vi_of(&t, "err_setup_tool_body_win").is_none()
            && vi_of(&t, "err_setup_tool_body_mac").is_none()
    );
}
