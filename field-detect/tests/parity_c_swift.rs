// SPDX-License-Identifier: GPL-3.0-or-later
//! Khoá parity tạm thời giữa `textvn-field-detect` và 2 bản C/Swift (SF-6 Phần 1.7,
//! khuyến nghị từ review `a778953c`, được G22 cho phép cho tới khi SF-6 Phần 2 xoá mã cũ).

use textvn_field_detect::rules_linux::{self, AtspiSnapshot, TERMINAL_APPS};
use textvn_field_detect::rules_mac::{self, AxSnapshot, TERMINAL_BUNDLES};

const C_SRC: &str = include_str!("../../adapters/linux-common/src/field_detect.c");
const SWIFT_CTRL: &str =
    include_str!("../../adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift");
const SWIFT_FD: &str = include_str!("../../adapters/macos-imk/Sources/IMKLib/FieldDetect.swift");

fn extract_quoted_literals(block: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = block;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else {
            break;
        };
        out.push(&after[..end]);
        rest = &after[end + 1..];
    }
    out
}

#[test]
fn linux_terminal_list_and_flags_match_field_detect_c() {
    let fn_pos = C_SRC
        .find("lc_is_terminal_app")
        .expect("lc_is_terminal_app in field_detect.c");
    let after_fn = &C_SRC[fn_pos..];
    let open = after_fn.find('{').expect("fn open");
    let array_pos = after_fn[open..]
        .find("names[]")
        .expect("names[] in lc_is_terminal_app");
    let brace_open = after_fn[open + array_pos..]
        .find('{')
        .expect("names[] brace");
    let list_start = open + array_pos + brace_open + 1;
    let brace_close = after_fn[list_start..].find("};").expect("names[] end");
    let extracted = extract_quoted_literals(&after_fn[list_start..list_start + brace_close]);
    assert_eq!(extracted.as_slice(), TERMINAL_APPS);

    assert!(C_SRC.contains("state_flags & 0x1"));
    assert_eq!(rules_linux::ATSPI_FLAG_PASSWORD, 0x1);

    for kw in [
        "slack",
        "discord",
        "telegram",
        "zalo",
        "element",
        "signal",
        "mattermost",
        "teams",
        "địa chỉ",
        "tìm kiếm",
        "tin nhắn",
        "soạn tin",
    ] {
        assert!(
            C_SRC.contains(&format!("\"{kw}\"")),
            "missing C keyword {kw}"
        );
    }

    // Sanity-check one end-to-end sample matching C bitmask 0x1
    let pwd = AtspiSnapshot {
        state_flags: rules_linux::ATSPI_FLAG_PASSWORD,
        ..Default::default()
    };
    assert_eq!(rules_linux::classify(Some(&pwd)).field_role, 10);
}

#[test]
fn macos_terminal_bundles_match_input_controller_swift() {
    let fn_pos = SWIFT_CTRL
        .find("func isTerminalApp")
        .expect("func isTerminalApp in TextVNInputController.swift");
    let after_fn = &SWIFT_CTRL[fn_pos..];
    let set_open = after_fn.find('[').expect("terminals Set [");
    let set_close = after_fn[set_open + 1..].find(']').expect("terminals Set ]");
    let extracted = extract_quoted_literals(&after_fn[set_open + 1..set_open + 1 + set_close]);
    assert_eq!(extracted.as_slice(), TERMINAL_BUNDLES);
}

#[test]
fn macos_field_roles_and_ax_literals_match_field_detect_swift() {
    let role_defs = [
        ("unknown", 0u32),
        ("body", 1),
        ("editbox", 2),
        ("addressBar", 3),
        ("search", 4),
        ("combo", 5),
        ("candidate", 6),
        ("textarea", 7),
        ("web", 8),
        ("terminal", 9),
        ("secure", 10),
    ];
    for (name, val) in role_defs {
        assert!(
            SWIFT_FD.contains(&format!("{name}: UInt32 = {val}")),
            "missing FieldRole.{name} = {val} in FieldDetect.swift"
        );
    }

    let ax_samples: [(&str, AxSnapshot, u32); 7] = [
        (
            "AXSecureTextField",
            AxSnapshot {
                subrole: Some("AXSecureTextField".into()),
                ..Default::default()
            },
            10,
        ),
        (
            "AXSearchField",
            AxSnapshot {
                subrole: Some("AXSearchField".into()),
                ..Default::default()
            },
            4,
        ),
        (
            "AXComboBox",
            AxSnapshot {
                role: Some("AXComboBox".into()),
                ..Default::default()
            },
            5,
        ),
        (
            "AXPopUpButton",
            AxSnapshot {
                role: Some("AXPopUpButton".into()),
                ..Default::default()
            },
            5,
        ),
        (
            "AXTextArea",
            AxSnapshot {
                role: Some("AXTextArea".into()),
                ..Default::default()
            },
            7,
        ),
        (
            "AXWebArea",
            AxSnapshot {
                role: Some("AXWebArea".into()),
                ..Default::default()
            },
            8,
        ),
        (
            "AXTextField",
            AxSnapshot {
                role: Some("AXTextField".into()),
                ..Default::default()
            },
            2,
        ),
    ];
    for (literal, snap, expected_role) in ax_samples {
        assert!(
            SWIFT_FD.contains(&format!("\"{literal}\"")),
            "missing AX literal {literal} in FieldDetect.swift"
        );
        assert_eq!(rules_mac::classify(Some(&snap)).field_role, expected_role);
    }
}
