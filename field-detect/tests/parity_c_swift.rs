// SPDX-License-Identifier: GPL-3.0-or-later
//! Khoá cắt chuyển C ABI cho `field-detect` (SF-6 Phần 2a + 2b):
//! - `field_detect.c`, `FieldDetect.swift`, và `TextVNInputController.swift::isTerminalApp` đều
//!   gọi 1 nguồn trong Rust (`textvn-ffi` / `FieldDetectCore`), không còn luật hay danh sách
//!   terminal trùng lặp across C/Swift (G22).

const C_SRC: &str = include_str!("../../adapters/linux-common/src/field_detect.c");
const SWIFT_CTRL: &str =
    include_str!("../../adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift");
const SWIFT_FD: &str = include_str!("../../adapters/macos-imk/Sources/IMKLib/FieldDetect.swift");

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
fn macos_input_controller_delegates_is_terminal_app_to_core_bridge() {
    assert!(SWIFT_CTRL.contains("FieldDetectCore.isTerminalApp"));
    assert!(!SWIFT_CTRL.contains("\"com.googlecode.iterm2\""));
    assert!(!SWIFT_CTRL.contains("\"com.mitchellh.ghostty\""));
}
