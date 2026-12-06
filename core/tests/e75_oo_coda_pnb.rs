// SPDX-License-Identifier: GPL-3.0-or-later
//! QA-PNB lô 3 — E75 (R2-169, OpenKey#41): vần `oo` (sau khi hoàn tác `ooo`) chỉ khép bằng `ng`/`c`, quyết bằng LUẬT GHÉP
//! VẦN chứ không bằng từ điển (từ `thoòng`, `voọc`, `noóc`… không có trong `vn_syllables.txt`). `validate.rs` đã có test
//! hàm thuần và `r2_168_unikey_oracle_linux.rs` có vài ca oracle; file này đi qua ENGINE THẬT và phủ ma trận:
//! **dương** (`ng` × 5 dấu, `c` × sắc/nặng), **âm** (phụ âm cuối khác, `c` + dấu không hợp âm vị ⇒ trả phím gốc),
//! **biên** (không dấu, 4 chữ `o`, không âm đầu, tắt tự phục hồi = kiểu UniKey cổ điển). Chuỗi cố định, không chữ người dùng.

use textvn_core::{keymap, Action, Engine, EngineOptions, KeyEvent, FLAG_CONSUMED};

fn type_stream(e: &mut Engine, keys: &str) -> String {
    let mut buf: Vec<char> = Vec::new();
    for c in keys.chars() {
        let k = if c == ' ' {
            KeyEvent {
                vk: keymap::vk::SPACE,
                ch: ' ' as u32,
                key_down: true,
                ..Default::default()
            }
        } else {
            KeyEvent::char_down(c)
        };
        let out = e.key(&k);
        match out.action {
            Action::Pass => {
                if out.flags & FLAG_CONSUMED == 0 {
                    buf.push(c);
                }
            }
            Action::Replace {
                delete_count,
                insert,
            }
            | Action::Restore {
                delete_count,
                insert,
            } => {
                buf.truncate(buf.len().saturating_sub(delete_count as usize));
                buf.extend(insert);
            }
            Action::Commit { insert } => buf.extend(insert),
        }
    }
    buf.into_iter().collect()
}

fn run(keys: &str, auto_restore: bool) -> String {
    let mut e = Engine::new(EngineOptions {
        auto_capitalize: false,
        auto_restore_english: auto_restore,
        ..Default::default()
    });
    type_stream(&mut e, keys)
}

/// Dương: `oo` + `ng` nhận đủ 5 dấu, `oo` + `c` nhận sắc/nặng; cả hai kiểu (tự phục hồi bật/tắt) cho cùng kết quả.
#[test]
fn e75_duong_oo_voi_ng_va_c() {
    let ng = [
        ("s", "soóng"),
        ("f", "soòng"),
        ("r", "soỏng"),
        ("x", "soõng"),
        ("j", "soọng"),
    ];
    for (tone, want) in ng {
        for restore in [true, false] {
            assert_eq!(
                run(&format!("sooong{tone} "), restore),
                format!("{want} "),
                "ng+{tone} restore={restore}"
            );
        }
    }
    for (tone, want) in [("s", "soóc"), ("j", "soọc")] {
        for restore in [true, false] {
            assert_eq!(
                run(&format!("soooc{tone} "), restore),
                format!("{want} "),
                "c+{tone} restore={restore}"
            );
        }
    }
    // Từ có thật mà từ điển không có (OpenKey#41).
    assert_eq!(run("Thooongf ", true), "Thoòng ");
    assert_eq!(run("vooocj ", true), "voọc ");
    assert_eq!(run("cooongs ", true), "coóng ");
}

/// Âm: `c` đi với `f/r/x` không hợp âm vị ⇒ trả phím gốc, không tạo âm tiết sai; `z` khi chưa có dấu để xoá cũng là phím gốc.
#[test]
fn e75_am_c_khong_di_voi_huyen_hoi_nga_va_z_khong_co_dau() {
    for tone in ["f", "r", "x"] {
        assert_eq!(
            run(&format!("soooc{tone} "), true),
            format!("sooc{tone} "),
            "c+{tone}"
        );
    }
    assert_eq!(run("sooongz ", true), "soongz ");
    assert_eq!(run("sooocz ", true), "soocz ");
}

/// Âm: vần `oo` + phụ âm cuối KHÁC `ng`/`c` (khi bật tự phục hồi) ⇒ trả phím gốc — không ra `boót`, `moóm`, `toọn`.
#[test]
fn e75_am_phu_am_cuoi_khac_tra_phim_goc() {
    let cases = [
        ("booots ", "boots "),
        ("boootj ", "bootj "),
        ("moooms ", "mooms "),
        ("noooms ", "nooms "),
        ("tooonj ", "toonj "),
        ("booonf ", "boonf "),
        ("soooncs ", "sooncs "),
    ];
    for (keys, want) in cases {
        assert_eq!(run(keys, true), want, "{keys:?}");
    }
}

/// Biên: không phím dấu ⇒ chỉ hoàn tác `ooo` (không dấu nào để áp); 4 chữ `o`; không âm đầu.
#[test]
fn e75_bien_khong_dau_bon_chu_o_khong_am_dau() {
    assert_eq!(run("booot ", true), "boot ");
    assert_eq!(run("sooont ", true), "soont ");
    assert_eq!(run("toooong ", true), "tooong ");
    assert_eq!(run("oooc ", true), "ooc ");
    assert_eq!(run("ooong ", true), "oong ");
}

/// Biên: tắt tự phục hồi = kiểu UniKey cổ điển, KHÔNG kiểm vần ⇒ chấp nhận cả phụ âm cuối lạ (chính sách ghi ở
/// `r2_168_unikey_oracle_linux.rs`); mục đích: không ai nhầm đây là lỗi khi đọc ma trận trên.
#[test]
fn e75_bien_tat_tu_phuc_hoi_la_kieu_unikey_co_dien() {
    assert_eq!(run("booots ", false), "boót ");
    assert_eq!(run("moooms ", false), "moóm ");
    assert_eq!(run("tooonj ", false), "toọn ");
}
