// SPDX-License-Identifier: GPL-3.0-or-later
//! SelectionCheckTests — SEL-2b (P0-9 §3) trên macOS: chord `Ctrl+Shift+F7` kiểm tra & sửa chính tả/ngữ pháp
//! TOÀN vùng bôi đen qua SEL-1 C ABI (`ime_document_check_v1` + `ime_document_report_apply_checked`, FFI thật).
//!
//! Kiểm tra:
//! 1. `isSelectionCheckChord`: đúng Ctrl+Shift+F7 (bỏ bit Caps/Fn — ADR-011), không Alt/Cmd — parity
//!    `win-tsf assist::sel3a_selection_check_chord_pnb` và Linux `test_selection_check_hotkey`.
//! 2. `ImeEngine.fixSelection` — cùng ca dương/âm/biên với Linux `test_document_fix_selection_pnb`.

import AppKit
import Carbon.HIToolbox
@testable import CoreBridge
@testable import IMKLib
import XCTest

final class SelectionCheckTests: XCTestCase {

    func testSelectionCheckChordChiCtrlShiftF7() {
        let ctrlShift = FFI.modCtrl | FFI.modShift
        XCTAssertTrue(
            TextVNInputController.isSelectionCheckChord(mods: ctrlShift, keyCode: UInt16(kVK_F7)))
        XCTAssertTrue(
            TextVNInputController.isSelectionCheckChord(
                mods: ctrlShift | FFI.modCaps, keyCode: UInt16(kVK_F7)),
            "CapsLock bật không được làm chết hotkey (ADR-011)")
        XCTAssertFalse(
            TextVNInputController.isSelectionCheckChord(mods: FFI.modCtrl, keyCode: UInt16(kVK_F7)))
        XCTAssertFalse(
            TextVNInputController.isSelectionCheckChord(mods: FFI.modShift, keyCode: UInt16(kVK_F7)))
        XCTAssertFalse(TextVNInputController.isSelectionCheckChord(mods: 0, keyCode: UInt16(kVK_F7)))
        XCTAssertFalse(
            TextVNInputController.isSelectionCheckChord(
                mods: ctrlShift | FFI.modAlt, keyCode: UInt16(kVK_F7)), "có Alt → sai")
        XCTAssertFalse(
            TextVNInputController.isSelectionCheckChord(
                mods: ctrlShift | FFI.modMeta, keyCode: UInt16(kVK_F7)), "có Cmd → sai")
        XCTAssertFalse(
            TextVNInputController.isSelectionCheckChord(mods: ctrlShift, keyCode: UInt16(kVK_F9)),
            "F9 là chuyển mã — không dính")
        // Đối chứng: F7 không đụng chord chuyển mã.
        XCTAssertFalse(TextVNInputController.isTranscodeChord(mods: ctrlShift, keyCode: UInt16(kVK_F7)))
    }

    func testFixSelectionDuongAmBien() throws {
        let engine = try ImeEngine(configJSON: Data(#"{"config_version":1}"#.utf8))

        // Dương: lặp từ + dấu cách trước dấu chấm ⇒ 2 lỗi an toàn.
        let fixed = engine.fixSelection("tôi tôi đi học .", autoCapitalize: true)
        XCTAssertEqual(fixed?.text, "tôi đi học.")
        XCTAssertEqual(fixed?.fixes, 2)

        // Dương: vùng chọn dài hơn trần 256 ký tự cũ.
        let long = String(repeating: "Hôm nay trời đẹp. ", count: 20) + "tôi tôi đi học."
        let longFixed = engine.fixSelection(long, autoCapitalize: true)
        XCTAssertNotNil(longFixed)
        XCTAssertFalse(longFixed?.text.contains("tôi tôi") ?? true)

        // Âm: sạch / URL + code fence / rỗng ⇒ nil (adapter không ghi document).
        XCTAssertNil(engine.fixSelection("Hôm nay trời đẹp.", autoCapitalize: true))
        XCTAssertNil(engine.fixSelection(
            "Tôi đi học tại https://example.com/a.b.\n```\ntoi toi .\n```\n", autoCapitalize: false))
        XCTAssertNil(engine.fixSelection("", autoCapitalize: false))

        // Âm (D7): gợi ý mơ hồ (dấu phẩy cuối câu) không tự áp khi không có bảng xem trước.
        XCTAssertNil(engine.fixSelection("Tôi đi học,", autoCapitalize: false))

        // Biên: vùng chọn bắt đầu giữa câu ⇒ không viết hoa đầu đoạn.
        XCTAssertNil(engine.fixSelection("  đi học vui.", autoCapitalize: false))
    }
}
