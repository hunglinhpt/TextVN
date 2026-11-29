// SPDX-License-Identifier: GPL-3.0-or-later
//! Khoá cắt chuyển C ABI cho `field-detect` (SF-6 Phần 2a):
//! - `field_detect.c` và `FieldDetect.swift` phải gọi 1 nguồn trong Rust (`textvn-ffi`), không còn
//!   luật trùng lặp (`str_contains_icase`, `names[]`, `isTerminalHint`, `firstHint`).
//! - `TextVNInputController.swift::isTerminalApp` (đang giữ bởi SF-7) vẫn được khoá khớp 10/10
//!   với `TERMINAL_BUNDLES` cho tới Phần 2b.

use textvn_field_detect::rules_mac::TERMINAL_BUNDLES;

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
fn linux_field_detect_c_delegates_to_ffi_without_duplicates() {
    assert!(C_SRC.contains("ime_field_is_terminal_linux"));
    assert!(C_SRC.contains("ime_field_classify_linux"));
    assert!(!C_SRC.contains("str_contains_icase"));
    assert!(!C_SRC.contains("has_word_icase"));
    assert!(!C_SRC.contains("names[]"));
}

#[test]
fn macos_field_detect_swift_delegates_to_core_bridge_without_duplicates() {
    assert!(SWIFT_FD.contains("FieldDetectCore.classify"));
    assert!(SWIFT_FD.contains("FieldDetectCore.normalizeAppID"));
    assert!(!SWIFT_FD.contains("isTerminalHint"));
    assert!(!SWIFT_FD.contains("firstHint"));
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
