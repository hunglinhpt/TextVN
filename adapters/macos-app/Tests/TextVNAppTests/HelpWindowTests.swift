// SPDX-License-Identifier: GPL-3.0-or-later
// HelpWindowTests.swift — UI-HELP-2: cửa sổ "Hướng dẫn" rộng thay vì cao + nút Emoji (tài liệu toàn bộ emoji).

import AppKit
import XCTest
@testable import TextVNAppLib

final class HelpWindowTests: XCTestCase {
    // Dương: nội dung nằm trong khung rộng ≥ 700 pt (không bị ép ~300 pt thành cột cao).
    func testHelpAccessoryIsWideAndHoldsText() {
        let view = SettingsView.helpAccessory(AppInfo.helpText)
        XCTAssertGreaterThanOrEqual(view.frame.width, 700)
        XCTAssertLessThan(view.frame.height, view.frame.width, "rộng hơn cao")
        let text = (view as? NSScrollView)?.documentView as? NSTextView
        XCTAssertEqual(text?.string, AppInfo.helpText)
        XCTAssertEqual(text?.isEditable, false)
    }

    // Dương + biên: URL tài liệu emoji sinh từ data/ui/strings.toml (cùng 3 OS) và nội dung Hướng dẫn nhắc nút [Emoji].
    func testEmojiGuideLinkAndHelpLine() {
        XCTAssertTrue(AppInfo.emojiGuideUrl.hasSuffix("/docs/EMOJI_GUIDE.md"))
        XCTAssertTrue(AppInfo.helpText.contains("[Emoji]"))
        XCTAssertTrue(AppInfo.helpText.contains("Control + Option + E"))
    }

    // SETUP-OS dương: nút [Bật trong Nguồn nhập] là bản macOS của [Cài & bật TSF] — bài hướng dẫn gọi đúng tên nút, URL là trang
    // Cài đặt hệ thống. Âm: không còn chữ Windows (TSF) trong nhãn/hướng dẫn macOS. Biên: nhãn và gợi ý khác rỗng.
    func testSetupButtonIsMacSpecific() {
        XCTAssertTrue(AppInfo.helpText.contains("[" + UiStrings.btnSetupMac + "]"))
        XCTAssertTrue(AppInfo.inputSourcesSettingsUrl.hasPrefix("x-apple.systempreferences:"))
        XCTAssertFalse(UiStrings.btnSetupMac.contains("TSF"))
        XCTAssertFalse(UiStrings.helpSetupMac.contains("TSF"))
        XCTAssertFalse(UiStrings.btnSetupMac.isEmpty || UiStrings.tipSetupMac.isEmpty)
    }

    // Âm: chuỗi rỗng không làm hỏng khung (không crash, vẫn rộng).
    func testHelpAccessoryEmptyText() {
        let view = SettingsView.helpAccessory("")
        XCTAssertGreaterThanOrEqual(view.frame.width, 700)
    }
}
