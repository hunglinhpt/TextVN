// SPDX-License-Identifier: GPL-3.0-or-later
// DocumentCheckServiceTests.swift — SEL-2 QA-PNB XCTest cho NSServices + SEL-1 C ABI

import AppKit
import Foundation
import XCTest
@testable import TextVNAppLib

final class DocumentCheckServiceTests: XCTestCase {
    private func makeTestPasteboard(initial: String? = nil) -> NSPasteboard {
        let name = NSPasteboard.Name("vn.textvn.sel2.test.\(UUID().uuidString)")
        let pboard = NSPasteboard(name: name)
        pboard.clearContents()
        if let initial {
            pboard.setString(initial, forType: .string)
        }
        return pboard
    }

    // MARK: - Dương (Positive)

    func testServiceFixesLongMultiParagraphTextPreservingEmojiCrlfUrl() {
        let doc =
            "🚀 Tôi tôi đi học rất vui mỗi ngày .\r\n" +
            "xem báo cáo tại https://example.com/a.b nhé .\r\n" +
            "hôm nay trời đẹp lắm và chúng tôi cũng rất vui khi gặp nhau tại thư viện .\r\n" +
            "các bạn cần kiểm tra kỹ ngữ pháp  và chính tả trước khi gửi bản cuối cùng !\r\n" +
            "Cảm ơn mọi người rất nhiều."
        XCTAssertGreaterThan(doc.utf8.count, 300)

        let pboard = makeTestPasteboard(initial: doc)
        let provider = TextVNServicesProvider(
            spellProvider: AppSpellProvider(isAvailableOverride: false),
            previewHandler: nil
        )
        var err: NSString?
        provider.fixSpellingAndGrammar(pboard, userData: nil, error: &err)

        XCTAssertNil(err)
        let fixed = pboard.string(forType: .string)
        XCTAssertNotNil(fixed)
        XCTAssertNotEqual(fixed, doc)
        XCTAssertTrue(fixed?.contains("🚀 Tôi đi học") == true)
        XCTAssertTrue(fixed?.contains("https://example.com/a.b") == true)
        XCTAssertTrue(fixed?.contains("Hôm nay trời") == true)
        XCTAssertTrue(fixed?.contains("pháp và") == true)
    }

    func testServiceAppliesOnlyUserSelectedPreviewEdits() {
        let doc = "Tôi tôi đi học . hôm nay vui ."
        let pboard = makeTestPasteboard(initial: doc)
        var observedEdits: [DocumentEditItem] = []

        let provider = TextVNServicesProvider(
            spellProvider: AppSpellProvider(isAvailableOverride: false),
            previewHandler: { edits in
                observedEdits = edits
                var flags = Array(repeating: false, count: edits.count)
                if !flags.isEmpty {
                    flags[0] = true
                }
                return flags
            }
        )
        var err: NSString?
        provider.fixSpellingAndGrammar(pboard, userData: nil, error: &err)

        XCTAssertNil(err)
        XCTAssertGreaterThanOrEqual(observedEdits.count, 2)
        let fixed = pboard.string(forType: .string) ?? ""
        XCTAssertNotEqual(fixed, doc)
        XCTAssertFalse(fixed.contains("Tôi tôi"))
    }

    // MARK: - Âm (Negative)

    func testServiceLeavesCleanTextAndCodeUrlUntouched() {
        let clean = "Tôi đi học tại https://example.com/a.b.\n```\ntoi toi .\n```\n"
        let pboard = makeTestPasteboard(initial: clean)
        var previewCalled = false
        let provider = TextVNServicesProvider(
            spellProvider: AppSpellProvider(isAvailableOverride: false),
            previewHandler: { _ in
                previewCalled = true
                return nil
            }
        )
        var err: NSString?
        provider.fixSpellingAndGrammar(pboard, userData: nil, error: &err)

        XCTAssertNil(err)
        XCTAssertFalse(previewCalled)
        XCTAssertEqual(pboard.string(forType: .string), clean)
    }

    func testServiceEmptyPasteboardAndCancelPreviewDoNothing() {
        let emptyBoard = makeTestPasteboard(initial: nil)
        let provider = TextVNServicesProvider(
            spellProvider: AppSpellProvider(isAvailableOverride: false),
            previewHandler: nil
        )
        var err: NSString?
        provider.fixSpellingAndGrammar(emptyBoard, userData: nil, error: &err)
        XCTAssertNil(err)
        XCTAssertNil(emptyBoard.string(forType: .string))

        let dirty = "Tôi tôi đi học."
        let cancelBoard = makeTestPasteboard(initial: dirty)
        let cancelProvider = TextVNServicesProvider(
            spellProvider: AppSpellProvider(isAvailableOverride: false),
            previewHandler: { _ in nil }
        )
        cancelProvider.fixSpellingAndGrammar(cancelBoard, userData: nil, error: &err)
        XCTAssertNil(err)
        XCTAssertEqual(cancelBoard.string(forType: .string), dirty)

        // D7: gợi ý mơ hồ (dấu phẩy cuối câu) KHÔNG tự áp khi không có xem trước.
        let ambig = "Tôi đi học,"
        let ambigBoard = makeTestPasteboard(initial: ambig)
        provider.fixSpellingAndGrammar(ambigBoard, userData: nil, error: &err)
        XCTAssertNil(err)
        XCTAssertEqual(ambigBoard.string(forType: .string), ambig)

        // Parity: vùng chọn giữa câu có khoảng trắng dẫn đầu bỏ L6 qua NSServices.
        let frag = "  đi học vui."
        let fragBoard = makeTestPasteboard(initial: frag)
        provider.fixSpellingAndGrammar(fragBoard, userData: nil, error: &err)
        XCTAssertNil(err)
        XCTAssertEqual(fragBoard.string(forType: .string), frag)
    }

    // MARK: - Biên (Boundary) & Fail-Open

    func testDocumentCheckFragmentStartAndTooLongBoundary() {
        let spell = AppSpellProvider(isAvailableOverride: false)
        XCTAssertTrue(spell.contains("xyz_unknown_word"))
        XCTAssertTrue(spell.suggest("xyz_unknown_word").isEmpty)

        let fragOutcome = DocumentCheckEngine.check(
            "  đi học vui.",
            autoCapitalize: false,
            fragmentStart: true,
            spellProvider: spell
        )
        XCTAssertEqual(fragOutcome, .clean)

        let tooLongText = "Tôi đi học mỗi ngày."
        let pboard = makeTestPasteboard(initial: tooLongText)
        let limitProvider = TextVNServicesProvider(
            spellProvider: spell,
            maxChars: 5,
            previewHandler: nil
        )
        var err: NSString?
        limitProvider.fixSpellingAndGrammar(pboard, userData: nil, error: &err)
        XCTAssertNotNil(err)
        XCTAssertEqual(pboard.string(forType: .string), tooLongText)
    }
}
