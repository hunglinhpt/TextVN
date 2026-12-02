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

    // MARK: - SEL-5b: Dream RSI `sel_fixes` (đếm lỗi đã sửa qua Services)

    private func selFixes(in url: URL) -> UInt64? {
        guard let data = try? Data(contentsOf: url),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let profile = obj["style_profile"] as? [String: Any],
              let rsi = profile["rsi"] as? [String: Any],
              let n = rsi["sel_fixes"] as? NSNumber
        else { return nil }
        return n.uint64Value
    }

    func testServiceCountsSelFixesIntoConfigPNB() throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("textvn-sel5b-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let cfgURL = dir.appendingPathComponent("config.json")
        let base = "{\"config_version\":1}"
        try base.write(to: cfgURL, atomically: true, encoding: .utf8)
        let spell = AppSpellProvider(isAvailableOverride: false)
        let provider = TextVNServicesProvider(spellProvider: spell, previewHandler: nil, statsURL: cfgURL)
        var err: NSString?

        // Dương: lặp từ + dấu cách trước dấu chấm ⇒ 2 lỗi an toàn được áp và đếm.
        let pboard = makeTestPasteboard(initial: "Tôi tôi đi học .")
        provider.fixSpellingAndGrammar(pboard, userData: nil, error: &err)
        XCTAssertEqual(pboard.string(forType: .string), "Tôi đi học.")
        XCTAssertEqual(selFixes(in: cfgURL), 2)

        // Âm: văn bản sạch ⇒ không áp, không đếm (giá trị giữ nguyên).
        let clean = makeTestPasteboard(initial: "Tôi đi học.")
        provider.fixSpellingAndGrammar(clean, userData: nil, error: &err)
        XCTAssertEqual(selFixes(in: cfgURL), 2)

        // Biên: không có statsURL ⇒ vẫn sửa nhưng không ghi tệp nào.
        let noStats = TextVNServicesProvider(spellProvider: spell, previewHandler: nil)
        let again = makeTestPasteboard(initial: "Tôi tôi đi học .")
        noStats.fixSpellingAndGrammar(again, userData: nil, error: &err)
        XCTAssertEqual(again.string(forType: .string), "Tôi đi học.")
        XCTAssertEqual(selFixes(in: cfgURL), 2)
    }
}
