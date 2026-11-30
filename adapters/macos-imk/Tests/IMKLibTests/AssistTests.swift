// SPDX-License-Identifier: GPL-3.0-or-later
//! AssistTests — kiểm thử toàn diện Trợ lý ngữ pháp macOS (AS-060 / P4-6).
//!
//! Kiểm tra:
//! 1. AssistSettings & AssistDisplay model, parsing từ config.json
//! 2. planSentenceAutoFix cho các luật objective: lặp từ, thừa khoảng trắng trước dấu,
//!    chữ thường đầu câu, khoảng trắng kép, và bỏ qua lỗi spelling không auto-fix được
//! 3. AssistUndoState: thời gian hiệu lực 5s và hết hạn
//! 4. FFI CoreBridge: trigger kind, sentenceTail, glyphLen, assistCheck
//! 5. TextVNInputController:
//!    - Mode 1 (Highlight): hiển thị gợi ý tại kết thúc câu
//!    - Mode 2 (Safe auto-fix): tự động sửa bằng Backspace+Type qua deleteSurroundingText + insertText
//!    - Hỗ trợ Undo 1 bước khi bấm Cmd+Z ngay sau khi auto-fix
//!    - Override per_app

import AppKit
import Carbon.HIToolbox
@testable import CoreBridge
@testable import IMKLib
import XCTest

final class AssistMockTarget: TextTarget {
    var documentText: String = ""
    var inserted: [(text: String, replacement: NSRange)] = []
    var deletedCount: Int = 0
    var allowDelete: Bool = true
    /// Text trước caret mà app trả về (nil = dùng toàn bộ document).
    var textBeforeCaretValue: String?
    /// true = app KHÔNG cho đọc text trước caret → `textBeforeCaret()` trả nil (fail-safe R-2).
    var textBeforeCaretUnavailable: Bool = false

    init(initialText: String = "") {
        self.documentText = initialText
    }

    func insert(_ text: String, replacementRange: NSRange) {
        inserted.append((text, replacementRange))
        documentText.append(text)
    }

    func setMarked(_ text: String, selectionRange: NSRange) {}
    func unmark() {}
    func markedRange() -> NSRange { NSRange(location: NSNotFound, length: 0) }
    func selectionRange() -> NSRange { NSRange(location: NSNotFound, length: 0) }

    func deleteBackward(count: Int) -> Bool {
        guard allowDelete else { return false }
        deletedCount += count
        if count <= documentText.count {
            documentText = String(documentText.dropLast(count))
        } else {
            documentText = ""
        }
        return true
    }

    func deleteSurroundingText(before: Int, after: Int) -> Bool {
        deleteBackward(count: before)
    }

    /// Mặc định: text trước caret = toàn bộ document (mô phỏng app đơn giản).
    func textBeforeCaret() -> String? {
        if textBeforeCaretUnavailable { return nil }
        return textBeforeCaretValue ?? documentText
    }
}

final class AssistTests: XCTestCase {
    // SF-16c: session điều khiển mặc định — lớp này kiểm nhánh MÃ CŨ (giữ một bản sau TEXTVN_SESSION_LEGACY=1).
    override func setUp() {
        super.setUp()
        TextVNInputController.sessionDriveDefault = false
    }

    override func tearDown() {
        TextVNInputController.sessionDriveDefault = true
        super.tearDown()
    }


    // ------------------------------------------------------------- 1. Config & Model

    func testAssistDisplayDefaultsAndDecoding() throws {
        let display = AssistDisplay()
        XCTAssertTrue(display.show_on_sentence_end)
        XCTAssertEqual(display.idle_ms, 1000)
        // E106: mặc định IMK khớp nguồn chung (data/ui → UiStringsGenerated).
        XCTAssertEqual(Int(TextVNInputController.assistIdleSeconds * 1000), UiSettingsModel.assistIdleMsDefault)
        XCTAssertFalse(display.show_on_comma)

        let json = #"{"show_on_sentence_end": false, "idle_ms": 300, "show_on_comma": true}"#
        let decoded = try JSONDecoder().decode(AssistDisplay.self, from: Data(json.utf8))
        XCTAssertFalse(decoded.show_on_sentence_end)
        XCTAssertEqual(decoded.idle_ms, 300)
        XCTAssertTrue(decoded.show_on_comma)
    }

    func testAssistSettingsDefaultsAndDecoding() throws {
        let settings = AssistSettings()
        // Vòng 28: mặc định BẬT Chỉ gợi ý (khớp serde Config::default()).
        XCTAssertEqual(settings.mode, "highlight")
        XCTAssertEqual(settings.auto_fix, "off")
        XCTAssertEqual(settings.language, "vi")
        XCTAssertTrue(settings.isOn)
        XCTAssertTrue(settings.isHighlight)
        XCTAssertFalse(settings.isAutoFixSafe)

        let highlightJson = #"{"mode": "highlight", "auto_fix": "off"}"#
        let highlightSettings = try JSONDecoder().decode(AssistSettings.self, from: Data(highlightJson.utf8))
        XCTAssertTrue(highlightSettings.isOn)
        XCTAssertTrue(highlightSettings.isHighlight)
        XCTAssertFalse(highlightSettings.isAutoFixSafe)

        let autoFixJson = #"{"mode": "highlight", "auto_fix": "safe"}"#
        let autoFixSettings = try JSONDecoder().decode(AssistSettings.self, from: Data(autoFixJson.utf8))
        XCTAssertTrue(autoFixSettings.isOn)
        XCTAssertTrue(autoFixSettings.isAutoFixSafe)
        XCTAssertFalse(autoFixSettings.isMode2AutoFix, "highlight chỉ gợi ý dù auto_fix=safe")

        let mode2Json = #"{"mode": "autocorrect", "auto_fix": "safe"}"#
        let mode2Settings = try JSONDecoder().decode(AssistSettings.self, from: Data(mode2Json.utf8))
        XCTAssertTrue(mode2Settings.isOn)
        XCTAssertTrue(mode2Settings.isMode2AutoFix)
        XCTAssertTrue(mode2Settings.isDisplayEnabled)
    }

    func testAssistConfigParser() {
        XCTAssertEqual(AssistConfigParser.parse(from: nil), AssistSettings())
        XCTAssertEqual(AssistConfigParser.parse(from: Data("{}".utf8)), AssistSettings())

        let fullJson = """
        {
            "enabled": true,
            "assist": {
                "mode": "highlight",
                "auto_fix": "safe",
                "per_app": {
                    "com.apple.terminal": false
                }
            }
        }
        """
        let parsed = AssistConfigParser.parse(from: Data(fullJson.utf8))
        XCTAssertTrue(parsed.isOn)
        XCTAssertTrue(parsed.isHighlight)
        XCTAssertTrue(parsed.isAutoFixSafe)
        XCTAssertEqual(parsed.per_app["com.apple.terminal"], false)
    }

    // ------------------------------------------------------------- 2. Auto-fix planning

    func testPlanSentenceAutoFixDuplicateWord() {
        let sentence = "chào bạn bạn nhé."
        let issue = AssistIssue(
            kind: FFI.assistKindDuplicateWord,
            start: 9,
            end: 12,
            autoFixable: true,
            confidence: 95,
            message: "Lặp từ",
            suggest: "bạn"
        )

        let plan = planSentenceAutoFix(sentence: sentence, issues: [issue], glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }
        XCTAssertEqual(p.fixedCount, 1)
        XCTAssertEqual(p.deleteFrom, 8) // xóa từ space trước từ lặp
        XCTAssertEqual(p.originalTail, " bạn nhé.")
        XCTAssertEqual(p.replacement, " nhé.")
        XCTAssertEqual(p.deleteGlyphs, (" bạn nhé.").count)
    }

    func testPlanSentenceAutoFixSpaceBeforePunct() {
        let sentence = "Chào bạn ."
        // Span THẬT của engine cho L3 = KHOẢNG TRẮNG thừa (8..9); `suggest` =
        // dấu câu (chỉ để hiển thị) — xem `assist/src/rules/space_before_punct.rs`.
        let issue = AssistIssue(
            kind: FFI.assistKindSpaceBeforePunct,
            start: 8,
            end: 9,
            autoFixable: true,
            confidence: 90,
            message: "Thừa khoảng trắng trước dấu câu",
            suggest: "."
        )

        let plan = planSentenceAutoFix(sentence: sentence, issues: [issue], glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }
        XCTAssertEqual(p.fixedCount, 1)
        XCTAssertEqual(p.deleteFrom, 8)
        XCTAssertEqual(p.originalTail, " .")
        XCTAssertEqual(p.replacement, ".")
        XCTAssertEqual(p.deleteGlyphs, 2)
    }

    /// L3 (P4-0 §5.1): engine sửa bằng `Fix::Delete` — **xoá** khoảng trắng thừa;
    /// `suggest` chỉ là đầu câu để hiển thị. Nếu adapter chèn `suggest` vào
    /// span ⇒ dấu câu bị NHÂN ĐÔI ("xin chào,, bạn").
    func testPlanSentenceAutoFixSpaceBeforePunctKhongNhanDoiDauCau() {
        let sentence = "xin chào , bạn"
        let issue = AssistIssue(
            kind: FFI.assistKindSpaceBeforePunct,
            start: 8,
            end: 9,
            autoFixable: true,
            confidence: 100,
            message: "Thừa khoảng trắng trước dấu câu",
            suggest: ","
        )

        let plan = planSentenceAutoFix(sentence: sentence, issues: [issue], glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }
        XCTAssertEqual(p.deleteFrom, 8)
        XCTAssertEqual(p.originalTail, " , bạn")
        XCTAssertEqual(p.replacement, ", bạn")
        // Document sau khi sửa = phần đầu giữ nguyên + phần gõ lại.
        let prefix = String(sentence.prefix(p.deleteFrom))
        XCTAssertEqual(prefix + p.replacement, "xin chào, bạn")
    }

    func testPlanSentenceAutoFixLowercaseSentence() {
        let sentence = "hôm nay trời đẹp."
        let issue = AssistIssue(
            kind: FFI.assistKindLowercaseSentence,
            start: 0,
            end: 3,
            autoFixable: true,
            confidence: 90,
            message: "Chữ thường đầu câu",
            suggest: "Hôm"
        )

        let plan = planSentenceAutoFix(sentence: sentence, issues: [issue], glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }
        XCTAssertEqual(p.fixedCount, 1)
        XCTAssertEqual(p.deleteFrom, 0)
        XCTAssertEqual(p.originalTail, sentence)
        XCTAssertEqual(p.replacement, "Hôm nay trời đẹp.")
    }

    /// Q-2 (BLOCKER): lỗi L6 ("chữ thường đầu câu") nằm ở vị trí **> 0** ⇒ adapter
    /// **XOÁ nhầm** 1 ký tự nếu quyết định "xoá span" bằng so sánh **text**
    /// (`spanText.lowercased() == suggestion.lowercased()` ⇒ `"b" == "B"`).
    ///
    /// Hồi quy (case có sẵn trong `corpus/assist/vi_basic.ass`): "Xin chào. bạn
    /// khỏe không" (span `@10-11`) ⇒ kết quả phải là **"Xin chào. Bạn khỏe
    /// không"**, KHÔNG phải "Xin chào. ạn khỏe không" (mất 1 ký tự).
    func testPlanSentenceAutoFixLowercaseSentenceStartAfterPositionZero() {
        let sentence = "Xin chào. bạn khỏe không"
        // Engine **thật** (FFI) — span L6 = 10..11, gợi ý "B".
        let issues = ImeEngine.assistCheck(text: sentence)
        let l6 = issues.first { $0.kind == FFI.assistKindLowercaseSentence }
        XCTAssertNotNil(l6, "engine phải bắt được lỗi L6")
        XCTAssertEqual(l6?.start, UInt32(10))
        XCTAssertEqual(l6?.end, UInt32(11))
        XCTAssertEqual(l6?.suggest, "B")

        let plan = planSentenceAutoFix(sentence: sentence, issues: issues, glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }
        XCTAssertEqual(p.deleteFrom, 10)
        let prefix = String(sentence.prefix(p.deleteFrom))
        XCTAssertEqual(
            prefix + p.replacement,
            "Xin chào. Bạn khỏe không",
            "L6 ở vị trí > 0 phải THAY ký tự, không được XOÁ (Q-2)"
        )
    }

    /// Q-2: lặp từ vẫn được **xoá** đúng (kind `duplicate_word`) — không đổi
    /// hành vi cũ sau khi bỏ heuristic text.
    ///
    /// Engine trả 2 lỗi cho câu này: `duplicate_word` (12..15) + `space_before_punct`
    /// (22..23) ⇒ xoá lần lặp **+ 1 space** trước, và xoá khoảng trắng thừa
    /// trước dấu câu (L3) ⇒ "Hôm nay tôi đi học.".
    func testPlanSentenceAutoFixDuplicateWordVanXoaDung() {
        let sentence = "Hôm nay tôi tôi đi học ."
        let issues = ImeEngine.assistCheck(text: sentence)
        XCTAssertTrue(issues.contains { $0.kind == FFI.assistKindDuplicateWord })
        let plan = planSentenceAutoFix(sentence: sentence, issues: issues, glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }
        XCTAssertEqual(p.deleteFrom, 11) // xoá từ space trước từ lặp
        let prefix = String(sentence.prefix(p.deleteFrom))
        XCTAssertEqual(prefix + p.replacement, "Hôm nay tôi đi học.")
    }

    func testPlanSentenceAutoFixDoubleSpace() {
        let sentence = "Tôi  đi học."
        let issue = AssistIssue(
            kind: FFI.assistKindDoubleSpace,
            start: 3,
            end: 5,
            autoFixable: true,
            confidence: 85,
            message: "Khoảng trắng kép",
            suggest: " "
        )

        let plan = planSentenceAutoFix(sentence: sentence, issues: [issue], glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }
        XCTAssertEqual(p.fixedCount, 1)
        XCTAssertEqual(p.deleteFrom, 3)
        XCTAssertEqual(p.originalTail, "  đi học.")
        XCTAssertEqual(p.replacement, " đi học.")
    }

    func testPlanSentenceAutoFixMultipleObjectiveIssues() {
        let sentence = "hôm nay tôi tôi đi  học ."
        let issues = [
            AssistIssue(kind: FFI.assistKindLowercaseSentence, start: 0, end: 3, autoFixable: true, confidence: 90, message: "Hoa", suggest: "Hôm"),
            AssistIssue(kind: FFI.assistKindDuplicateWord, start: 12, end: 15, autoFixable: true, confidence: 95, message: "Lặp", suggest: "tôi"),
            AssistIssue(kind: FFI.assistKindDoubleSpace, start: 18, end: 20, autoFixable: true, confidence: 85, message: "Kép", suggest: " "),
            AssistIssue(kind: FFI.assistKindSpaceBeforePunct, start: 23, end: 24, autoFixable: true, confidence: 90, message: "Dấu", suggest: ".")
        ]

        let plan = planSentenceAutoFix(sentence: sentence, issues: issues, glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }
        XCTAssertEqual(p.fixedCount, 4)
        XCTAssertEqual(p.deleteFrom, 0)
        XCTAssertEqual(p.originalTail, sentence)
        XCTAssertEqual(p.replacement, "Hôm nay tôi đi học.")
    }

    func testPlanSentenceAutoFixSkipsNonAutoFixableSpelling() {
        let sentence = "Hôm nay tôi thấy mọt con mèo."
        let spIssue = AssistIssue(
            kind: FFI.assistKindSpelling,
            start: 17,
            end: 20,
            autoFixable: false, // Lỗi spelling KHÔNG được tự sửa (D12 / A1)
            confidence: 60,
            message: "Không có trong từ điển",
            suggest: "một"
        )

        let plan = planSentenceAutoFix(sentence: sentence, issues: [spIssue], glyphLen: { $0.count })
        XCTAssertNil(plan, "Lỗi autoFixable == false phải bị bỏ qua")

        // R2-131: người dùng CHỦ ĐỘNG (chọn gợi ý / phím tắt) ⇒ sửa được lỗi chính tả.
        let explicitPlan = planSentenceAutoFix(
            sentence: sentence, issues: [spIssue], glyphLen: { $0.count }, explicit: true
        )
        XCTAssertNotNil(explicitPlan)
        XCTAssertEqual(explicitPlan?.replacement, "một con mèo.")
        XCTAssertEqual(explicitPlan?.originalTail, "mọt con mèo.")
    }

    func testPlanSentenceAutoFixEmptyOrCleanSentence() {
        XCTAssertNil(planSentenceAutoFix(sentence: "", issues: [], glyphLen: { $0.count }))
        XCTAssertNil(planSentenceAutoFix(sentence: "Chào bạn.", issues: [], glyphLen: { $0.count }))
    }

    // ------------------------------------------------------------- 3. Undo State

    func testAssistUndoStateValidityAndExpiration() {
        let now = Date()
        let state = AssistUndoState(
            timestamp: now, originalTail: " .", replacement: ".", replacementGlyphs: 1, fixedCount: 1
        )
        XCTAssertTrue(state.isValid(now: now))
        XCTAssertTrue(state.isValid(now: now.addingTimeInterval(4.9)))
        XCTAssertFalse(state.isValid(now: now.addingTimeInterval(5.1)))
    }

    // ------------------------------------------------------------- 4. FFI Bridge

    func testTriggerKindClassification() {
        XCTAssertEqual(ImeEngine.assistTriggerKind(ch: 0x2E), FFI.assistTriggerSentence) // '.'
        XCTAssertEqual(ImeEngine.assistTriggerKind(ch: 0x21), FFI.assistTriggerSentence) // '!'
        XCTAssertEqual(ImeEngine.assistTriggerKind(ch: 0x3F), FFI.assistTriggerSentence) // '?'
        XCTAssertEqual(ImeEngine.assistTriggerKind(ch: 0x20), FFI.assistTriggerWord)     // ' '
        XCTAssertEqual(ImeEngine.assistTriggerKind(ch: 0x2C), FFI.assistTriggerWord)     // ','
        XCTAssertEqual(ImeEngine.assistTriggerKind(ch: 0x61), FFI.assistTriggerNone)     // 'a'
    }

    func testEngineSentenceTailAndGlyphLen() throws {
        let engine = try ImeEngine(configJSON: nil)
        engine.setContext(
            enabled: true, secure: false, fieldRole: FieldRole.editbox,
            caps: FFI.capFieldDetect | FFI.capSelection, appId: "com.apple.notes",
            elementName: nil, hint: OutputStrategy.backspaceType.rawValue
        )

        let glyphs = engine.glyphLen("chào bạn")
        XCTAssertEqual(glyphs, 8)

        // Ban đầu câu rỗng
        XCTAssertEqual(engine.sentenceTail(maxChars: 100), "")
    }

    func testEngineAssistCheckIntegration() throws {
        // Kiểm tra hàm standalone assistCheck
        let issues = ImeEngine.assistCheck(text: "hôm nay tôi tôi đi  học .")
        XCTAssertGreaterThanOrEqual(issues.count, 2)
        let hasDuplicate = issues.contains { $0.kind == FFI.assistKindDuplicateWord }
        let hasSpaceBeforePunct = issues.contains { $0.kind == FFI.assistKindSpaceBeforePunct }
        XCTAssertTrue(hasDuplicate || hasSpaceBeforePunct)
    }

    func testEnginePlanSentenceFixDirectFFI() throws {
        let issue = AssistIssue(
            kind: FFI.assistKindDuplicateWord,
            start: 9,
            end: 12,
            autoFixable: true,
            confidence: 95,
            message: "Lặp từ",
            suggest: "bạn"
        )
        let sentence = "chào bạn bạn nhé."

        // Static helper with [AssistIssue]
        let plan = ImeEngine.planSentenceFix(sentence: sentence, issues: [issue])
        XCTAssertNotNil(plan)
        XCTAssertEqual(plan?.fixedCount, 1)
        XCTAssertEqual(plan?.deleteFrom, 8)
        XCTAssertEqual(plan?.originalTail, " bạn nhé.")
        XCTAssertEqual(plan?.replacement, " nhé.")

        // Static helper with ime_assist_result_v1
        let result = ImeEngine.encodeAssistResult([issue])
        XCTAssertEqual(result.count, 1)
        let planFromRes = ImeEngine.planSentenceFix(sentence: sentence, result: result)
        XCTAssertEqual(plan, planFromRes)

        // Instance helper with ImeEngine
        let engine = try ImeEngine(configJSON: nil)
        let planInst = engine.planSentenceFix(sentence: sentence, result: result)
        XCTAssertNotNil(planInst)
        XCTAssertEqual(planInst?.deleteFrom, 8)
        XCTAssertEqual(planInst?.replacement, " nhé.")

        // Empty sentence or no issues returns nil (fail-open)
        XCTAssertNil(ImeEngine.planSentenceFix(sentence: "", result: result))
        XCTAssertNil(ImeEngine.planSentenceFix(sentence: "Chào bạn.", issues: []))
    }

    // ------------------------------------------------------------- 5. Controller flow

    func testControllerProcessAssistAutoFixMode() throws {
        let _ = try ImeEngine(configJSON: nil)
        let controller = TextVNInputController(server: nil, delegate: nil, client: nil)
        controller.currentAssistSettings = AssistSettings(
            mode: "highlight",
            auto_fix: "safe",
            language: "vi"
        )

        let target = AssistMockTarget(initialText: "Tôi đi học .")
        // Giả lập engine có lỗi space before punct (span = khoảng trắng thừa)
        let issue = AssistIssue(
            kind: FFI.assistKindSpaceBeforePunct,
            start: 10,
            end: 11,
            autoFixable: true,
            confidence: 90,
            message: "Thừa khoảng trắng",
            suggest: "."
        )

        let plan = planSentenceAutoFix(sentence: "Tôi đi học .", issues: [issue], glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }

        // R-2/R-7: áp sửa qua precondition (text trước caret phải khớp đuôi câu).
        let applied = controller.applyAssistFix(plan: p, target: target)
        XCTAssertTrue(applied)
        XCTAssertEqual(target.documentText, "Tôi đi học.")

        // Lưu undo
        controller.currentAssistUndo = AssistUndoState(
            timestamp: Date(),
            originalTail: p.originalTail,
            replacement: p.replacement,
            replacementGlyphs: p.replacement.count,
            fixedCount: p.fixedCount
        )

        // Kiểm tra Undo với Cmd+Z
        let reverted = controller.handleAssistUndo(target: target)
        XCTAssertTrue(reverted)
        XCTAssertEqual(target.documentText, "Tôi đi học .")
        XCTAssertNil(controller.currentAssistUndo)
    }

    /// R-2/R-7 (fail-safe): caret ở chỗ khác ⇒ vùng sắp xoá KHÔNG khớp đuôi câu
    /// engine biết ⇒ **không sửa** (không xoá text lạ của người dùng).
    func testAssistFixPreconditionMismatchSkips() {
        let controller = TextVNInputController(server: nil, delegate: nil, client: nil)
        let target = AssistMockTarget(initialText: "Tôi đi học .")
        // App đang chứa text KHÁC (user đã bấm chuột đặt caret chỗ khác).
        target.textBeforeCaretValue = "chỗ khác hoàn toàn"

        let issue = AssistIssue(
            kind: FFI.assistKindSpaceBeforePunct,
            start: 10,
            end: 11,
            autoFixable: true,
            confidence: 90,
            message: "Thừa khoảng trắng",
            suggest: "."
        )
        let plan = planSentenceAutoFix(sentence: "Tôi đi học .", issues: [issue], glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }

        XCTAssertFalse(controller.applyAssistFix(plan: p, target: target))
        XCTAssertEqual(target.documentText, "Tôi đi học .", "document không bị đụng")
        XCTAssertEqual(target.deletedCount, 0, "không được xoá gì")
    }

    /// R-2: không đọc được text trước caret ⇒ không sửa (fail-safe).
    func testAssistFixPreconditionUnavailableSkips() {
        let controller = TextVNInputController(server: nil, delegate: nil, client: nil)
        let target = AssistMockTarget(initialText: "Tôi đi học .")
        target.textBeforeCaretUnavailable = true

        let issue = AssistIssue(
            kind: FFI.assistKindSpaceBeforePunct,
            start: 10,
            end: 11,
            autoFixable: true,
            confidence: 90,
            message: "Thừa khoảng trắng",
            suggest: "."
        )
        let plan = planSentenceAutoFix(sentence: "Tôi đi học .", issues: [issue], glyphLen: { $0.count })
        XCTAssertNotNil(plan)
        guard let p = plan else { return }

        XCTAssertFalse(controller.applyAssistFix(plan: p, target: target))
        XCTAssertEqual(target.deletedCount, 0)
    }

    /// R-5 (0.2.75): Mode 2 chỉ phụ thuộc mode "autocorrect"; `auto_fix` không còn quyết định.
    func testMode2RequiresAutocorrectAndSafe() {
        let highlightSafe = AssistSettings(mode: "highlight", auto_fix: "safe")
        XCTAssertFalse(highlightSafe.isMode2AutoFix, "highlight chỉ gợi ý")
        let autocorrectOff = AssistSettings(mode: "autocorrect", auto_fix: "off")
        XCTAssertTrue(autocorrectOff.isMode2AutoFix, "autocorrect luôn tự sửa an toàn")
        let autocorrectSafe = AssistSettings(mode: "autocorrect", auto_fix: "safe")
        XCTAssertTrue(autocorrectSafe.isMode2AutoFix)
        // R-6: điểm hiển thị bật khi mode != off (kể cả ở Mode 2).
        XCTAssertTrue(autocorrectSafe.isDisplayEnabled)
        XCTAssertFalse(AssistSettings(mode: "off").isDisplayEnabled)
    }

    func testControllerProcessAssistHighlightMode() {
        let controller = TextVNInputController(server: nil, delegate: nil, client: nil)
        controller.currentAssistSettings = AssistSettings(
            mode: "highlight",
            auto_fix: "off",
            language: "vi"
        )

        XCTAssertTrue(controller.currentAssistSettings.isHighlight)
        XCTAssertFalse(controller.currentAssistSettings.isAutoFixSafe)
    }

    func testControllerAssistPerAppOverride() {
        let controller = TextVNInputController(server: nil, delegate: nil, client: nil)
        controller.currentAssistSettings = AssistSettings(
            mode: "highlight",
            auto_fix: "safe",
            per_app: [
                "com.apple.terminal": false,
                "com.apple.notes": true
            ]
        )

        XCTAssertFalse(controller.isAssistActive(for: "com.apple.terminal"))
        XCTAssertTrue(controller.isAssistActive(for: "com.apple.notes"))
        XCTAssertTrue(controller.isAssistActive(for: "com.google.chrome")) // mặc định theo mode
        // E108: cùng luật Windows/Linux — không phân biệt hoa/thường (trước đây so nguyên chữ).
        XCTAssertFalse(controller.isAssistActive(for: "com.apple.Terminal"))
        XCTAssertTrue(AssistPolicy.appDisabled(perApp: ["Com.Apple.Safari": false], appID: "com.apple.safari"))
        XCTAssertFalse(AssistPolicy.appDisabled(perApp: ["com.apple.safari": true], appID: "com.apple.safari"))
        XCTAssertFalse(AssistPolicy.appDisabled(perApp: [:], appID: "com.apple.safari"))
    }

    func testCmdZDetection() {
        // Cmd+Z: mods có modMeta, không có Ctrl/Alt/Shift, keyCode = 0x06
        XCTAssertTrue(TextVNInputController.isCmdZ(mods: FFI.modMeta, keyCode: 0x06))

        // Cmd+Shift+Z (Redo): không được nhận là Undo
        XCTAssertFalse(TextVNInputController.isCmdZ(mods: FFI.modMeta | FFI.modShift, keyCode: 0x06))

        // Ctrl+Z: không phải Cmd+Z
        XCTAssertFalse(TextVNInputController.isCmdZ(mods: FFI.modCtrl, keyCode: 0x06))

        // Cmd+C: không phải Z
        XCTAssertFalse(TextVNInputController.isCmdZ(mods: FFI.modMeta, keyCode: 0x08))

        // E105: Caps Lock không làm mất Cmd+Z (luật chung với Windows/Linux).
        XCTAssertTrue(TextVNInputController.isCmdZ(mods: FFI.modMeta | FFI.modCaps, keyCode: 0x06))
        XCTAssertEqual(AssistPolicy.undoWindowSeconds, 5.0)
    }

    func testControllerAssistUndoExpiresAfterTimeout() {
        let controller = TextVNInputController(server: nil, delegate: nil, client: nil)
        let target = AssistMockTarget(initialText: "Hôm nay tôi đi học.")

        controller.currentAssistUndo = AssistUndoState(
            timestamp: Date().addingTimeInterval(-6.0), // Quá 5 giây
            originalTail: "hôm nay tôi tôi đi  học .",
            replacement: "Hôm nay tôi đi học.",
            replacementGlyphs: 19,
            fixedCount: 3
        )

        let reverted = controller.handleAssistUndo(target: target)
        XCTAssertFalse(reverted, "Undo đã hết hạn 5 giây không được áp dụng")
        XCTAssertEqual(target.documentText, "Hôm nay tôi đi học.", "Document không bị đổi")
        XCTAssertNil(controller.currentAssistUndo)
    }

    /// R-3: hoàn tác chỉ khi vùng sắp xoá **đúng** là text đã gõ lại sau khi
    /// sửa (user gõ thêm ⇒ không xoá nhầm chữ của họ).
    func testAssistUndoRequiresMatchingReplacement() {
        let controller = TextVNInputController(server: nil, delegate: nil, client: nil)
        let target = AssistMockTarget(initialText: "Hôm nay tôi đi học.")
        target.textBeforeCaretValue = "Hôm nay tôi đi học. và thêm nữa"

        controller.currentAssistUndo = AssistUndoState(
            timestamp: Date(),
            originalTail: "hôm nay tôi tôi đi học .",
            replacement: "Hôm nay tôi đi học.",
            replacementGlyphs: 19,
            fixedCount: 1
        )

        let reverted = controller.handleAssistUndo(target: target)
        XCTAssertFalse(reverted, "text trước caret không khớp ⇒ không xoá")
        XCTAssertEqual(target.deletedCount, 0, "không được xoá gì")
    }
}