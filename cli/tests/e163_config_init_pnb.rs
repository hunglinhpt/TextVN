// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB-6 — E163: `textvn-cli config init` chỉ ghi `config_version` (mọi mục khác lấy mặc định lúc đọc), nên "mặc định của
//! công ty" (`policy.defaults`) áp được; lệnh không bao giờ ghi đè tệp người dùng đã có.
//! Chạy bản CLI thật với thư mục cấu hình trỏ vào thư mục tạm của test (Windows `APPDATA`, macOS `HOME`, Linux `XDG_CONFIG_HOME`).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Thư mục tạm riêng cho từng test (không dùng chung — chạy song song vẫn an toàn).
fn sandbox(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("textvn-e163-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Đường dẫn `config.json` mà CLI sẽ dùng khi thư mục cấu hình gốc là `root`.
fn config_file(root: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        root.join("TextVN").join("config.json")
    } else if cfg!(target_os = "macos") {
        root.join("Library/Application Support/TextVN/config.json")
    } else {
        root.join("TextVN").join("config.json")
    }
}

fn run(root: &Path, args: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_textvn-cli"));
    c.args(args);
    if cfg!(target_os = "windows") {
        c.env("APPDATA", root);
    } else if cfg!(target_os = "macos") {
        c.env("HOME", root);
    } else {
        c.env("HOME", root).env("XDG_CONFIG_HOME", root);
    }
    c.output().expect("chạy textvn-cli")
}

/// Dương: máy chưa có tệp ⇒ tạo đúng bản tối thiểu (E163), thư mục cha chưa có cũng được tạo; tệp parse được; và vì chỉ có
/// `config_version` nên mặc định công ty áp lên mọi mục chưa đặt.
#[test]
fn e163_duong_init_tao_tep_toi_thieu_va_mac_dinh_cong_ty_ap_duoc() {
    let root = sandbox("duong");
    let out = run(&root, &["config", "init"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let f = config_file(&root);
    let text = std::fs::read_to_string(&f).expect("tệp được tạo (cả thư mục cha)");
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        v,
        serde_json::json!({"config_version": 1}),
        "chỉ config_version — ghi đủ mọi khoá là lỗi E163"
    );
    let policy = textvn_config::policy::Policy::parse(
        r#"{"policy_version":1,"defaults":{"method":"vni","assist":{"mode":"off"}}}"#,
    )
    .unwrap();
    let cfg = textvn_config::policy::parse_config_with_policy(&text, &policy).unwrap();
    assert_eq!(
        cfg.method,
        textvn_config::Method::Vni,
        "mặc định công ty áp được"
    );
    assert_eq!(cfg.assist.mode, textvn_config::AssistMode::Off);
    let _ = std::fs::remove_dir_all(&root);
}

/// Âm: tệp người dùng đã có ⇒ không ghi đè (mã thoát 1), nội dung giữ nguyên từng byte; `validate` vẫn đọc được tệp đó.
#[test]
fn e163_am_init_khong_ghi_de_tep_nguoi_dung() {
    let root = sandbox("am");
    let f = config_file(&root);
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    let mine = "{\"config_version\":1,\"method\":\"vni\",\"macros\":[{\"trigger\":\"hd\",\"expand\":\"hợp đồng\"}]}";
    std::fs::write(&f, mine).unwrap();
    let out = run(&root, &["config", "init"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        std::fs::read_to_string(&f).unwrap(),
        mine,
        "tệp người dùng nguyên vẹn"
    );
    let ok = run(&root, &["config", "validate", f.to_str().unwrap()]);
    assert_eq!(ok.status.code(), Some(0), "{ok:?}");
    let _ = std::fs::remove_dir_all(&root);
}

/// Biên: tệp có nhưng RỖNG vẫn là "đã tồn tại" (không ghi đè, mã thoát 1); chạy `init` hai lần liên tiếp: lần đầu 0, lần sau 1,
/// nội dung không đổi (idempotent).
#[test]
fn e163_bien_tep_rong_van_la_da_ton_tai_va_init_lap_khong_doi() {
    let root = sandbox("bien");
    let f = config_file(&root);
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::fs::write(&f, "").unwrap();
    assert_eq!(run(&root, &["config", "init"]).status.code(), Some(1));
    assert_eq!(
        std::fs::read_to_string(&f).unwrap(),
        "",
        "tệp rỗng không bị ghi"
    );
    std::fs::remove_file(&f).unwrap();
    assert_eq!(run(&root, &["config", "init"]).status.code(), Some(0));
    let first = std::fs::read_to_string(&f).unwrap();
    assert_eq!(run(&root, &["config", "init"]).status.code(), Some(1));
    assert_eq!(
        std::fs::read_to_string(&f).unwrap(),
        first,
        "lần hai không đổi"
    );
    let _ = std::fs::remove_dir_all(&root);
}
