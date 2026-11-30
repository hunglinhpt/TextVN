// SPDX-License-Identifier: GPL-3.0-or-later
// SF-16 lát 16a (cutover macOS) — `SessionDriver` (session CÓ engine, chính sách IMK) + `SessionExecutor` (lệnh →
// `TextTarget`) gõ ra ĐÚNG văn bản như controller mã cũ trên cùng chuỗi NSEvent (dịch qua `KeyTranslator` thật).
// Đây là gate trước khi `handle(NSEvent)` chuyển sang session (lát 16b). G8: chỉ chữ corpus cố định.

import AppKit
import Carbon.HIToolbox
@testable import CoreBridge
import CTextVNFFI
@testable import IMKLib
import XCTest

final class SessionCutoverTests: XCTestCase {
    private static let keyCodes: [UInt32: UInt16] = {
        var m: [UInt32: UInt16] = [:]
        for kvk in UInt32(0) ..< 0x80 {
            if let vk = KeyMapMacGenerated.canonicalVK(kvk), m[vk] == nil {
                m[vk] = UInt16(kvk)
            }
        }
        return m
    }()

    private static func vk(of ch: Character) -> UInt32? {
        switch ch {
        case "a" ... "z": return UInt32(ch.uppercased().unicodeScalars.first!.value)
        case "A" ... "Z": return UInt32(ch.unicodeScalars.first!.value)
        case "0" ... "9": return UInt32(ch.unicodeScalars.first!.value)
        case " ": return 0x20
        case ".": return 0xBE
        case ",": return 0xBC
        case "\u{8}": return 0x08
        case "`": return 0xC0
        case "/": return 0xBF
        case "\n": return 0x0D
        default: return nil
        }
    }

    private func event(_ ch: Character, type: NSEvent.EventType = .keyDown) throws -> NSEvent {
        let vk = try XCTUnwrap(Self.vk(of: ch), "ký tự ngoài bảng test")
        let code = try XCTUnwrap(Self.keyCodes[vk], "VK \(vk) không có keyCode")
        let chars = ch == "\u{8}" ? "\u{7F}" : String(ch)
        return try XCTUnwrap(NSEvent.keyEvent(
            with: type, location: .zero, modifierFlags: ch.isUppercase ? [.shift] : [],
            timestamp: 0, windowNumber: 0, context: nil, characters: chars,
            charactersIgnoringModifiers: chars.lowercased(), isARepeat: false, keyCode: code
        ))
    }

    private func requireLayout() throws {
        let probe = KeyTranslator().translate(try event("a"))
        try XCTSkipIf(probe?.ch != 0x61, "phiên CI không có layout bàn phím (UCKeyTranslate)")
    }

    private static let corpus: [(String, String?)] = [
        ("vieejt nam ", "việt nam "),
        ("tieesng vieejt ", "tiếng việt "),
        ("xin chaof cacs banj.", "xin chào các bạn."),
        (" dduwowcj khoong ", " được không "),
        ("nguwowif ", "người "),
        ("Hoaf Bifnh ", nil),
        ("vieet\u{8}\u{8}jt ", nil),
        ("tooi ddi hojc\n", "tôi đi học\n"),
    ]

    private func config(_ extra: String) -> Data {
        Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"assist":{"mode":"off"}"#
            + extra + "}").utf8)
    }

    /// `\u{1}` trong input = Ctrl tap (cặp `flagsChanged` Ctrl xuống/lên như IMK phát).
    private func flags(_ f: NSEvent.ModifierFlags) -> NSEvent? {
        NSEvent.keyEvent(
            with: .flagsChanged, location: .zero, modifierFlags: f, timestamp: 0, windowNumber: 0,
            context: nil, characters: "", charactersIgnoringModifiers: "", isARepeat: false,
            keyCode: UInt16(kVK_Control)
        )
    }

    private func typeWithCtrlTaps(_ c: TextVNInputController, _ doc: ShadowDoc, _ input: String) throws {
        for ch in input {
            if ch == "\u{2}" {
                // Ctrl+Space (phím tắt Trợ lý).
                let code = try XCTUnwrap(Self.keyCodes[0x20])
                let ev = try XCTUnwrap(NSEvent.keyEvent(
                    with: .keyDown, location: .zero, modifierFlags: [.control], timestamp: 0, windowNumber: 0,
                    context: nil, characters: " ", charactersIgnoringModifiers: " ", isARepeat: false, keyCode: code
                ))
                if !c.handle(ev, client: nil) {
                    doc.appHandles(" ")
                }
                continue
            }
            if ch == "\u{1}" {
                let down = try XCTUnwrap(flags(.control), "không dựng được flagsChanged")
                let up = try XCTUnwrap(flags([]), "không dựng được flagsChanged")
                _ = c.handle(down, client: nil)
                _ = c.handle(up, client: nil)
                continue
            }
            if !c.handle(try event(ch), client: nil) {
                doc.appHandles(ch)
            }
        }
    }

    /// Mã cũ: controller thật, không shadow (SF-16c: session mặc định ⇒ tắt tường minh).
    private func legacyText(_ cfg: Data, input: String) throws -> String {
        try legacyDoc(cfg, input: input).text
    }

    private func legacyDoc(_ cfg: Data, input: String) throws -> ShadowDoc {
        TextVNInputController.sessionDriveDefault = false
        defer { TextVNInputController.sessionDriveDefault = true }
        let c = TextVNInputController(server: nil, delegate: nil, client: nil)
        XCTAssertFalse(c.sessionDrives, "mốc mã cũ phải chạy mã cũ")
        let doc = ShadowDoc()
        c.testTarget = doc
        c.testAppID = "com.apple.TextEdit"
        c.applyConfig(cfg)
        try typeWithCtrlTaps(c, doc, input)
        return doc
    }

    /// Session: cùng NSEvent → `KeyTranslator` → `SessionDriver` → `SessionExecutor` → tài liệu giả.
    private func sessionText(_ cfg: Data, nonPreedit: Bool, input: String) throws -> (String, Int) {
        let driver = try XCTUnwrap(SessionDriver(config: TextVNInputController.engineConfig(cfg)))
        let exec = SessionExecutor(marked: MarkedState())
        let doc = ShadowDoc()
        var t: UInt64 = 1
        _ = driver.focusIn(appID: "com.apple.TextEdit", role: 0, secure: false, terminal: false, engineCaps: 0, nowMs: t)
        _ = driver.outputStrategy(hint: -1, nonPreedit: nonPreedit, nowMs: t)
        var decided = 0
        let tr = KeyTranslator()
        for ch in input {
            t += 30
            let k = try XCTUnwrap(tr.translate(try event(ch)))
            let cmds = try XCTUnwrap(driver.key(down: true, vk: k.vk, ch: k.ch, mods: k.mods, nowMs: t))
            let r = exec.apply(cmds, to: doc)
            if r.eaten != nil { decided += 1 }
            if r.eaten != true { doc.appHandles(ch) }
            t += 10
            if let up = driver.key(down: false, vk: k.vk, ch: 0, mods: k.mods, nowMs: t) {
                _ = exec.apply(up, to: doc)
            }
        }
        XCTAssertTrue(driver.isActive, "session không được tự tắt (lỗi ABI)")
        return (doc.text, decided)
    }

    /// Gate 16a: đường session gõ ra GIỐNG HỆT mã cũ (và đúng chữ kỳ vọng) trên 3 cấu hình.
    func testSessionPathMatchesLegacyOnTelexCorpus() throws {
        try requireLayout()
        let input = Self.corpus.map(\.0).joined()
        for (extra, nonPreedit) in [("", false), (#","non_preedit":true"#, true), (#","suggest":{"enabled":true}"#, false)] {
            let cfg = config(extra)
            let legacy = try legacyText(cfg, input: input)
            let (session, decided) = try sessionText(cfg, nonPreedit: nonPreedit, input: input)
            XCTAssertEqual(decided, input.count, "\(extra): mọi key-down phải có đúng một quyết định")
            XCTAssertEqual(session, legacy, "\(extra): session phải gõ ra y như mã cũ")
            var rest = Substring(session)
            for (chunk, expected) in Self.corpus {
                guard let expected else { continue }
                XCTAssertTrue(rest.contains(expected), "\(extra): thiếu \(expected.debugDescription) (từ \(chunk.debugDescription))")
                if let r = rest.range(of: expected) { rest = rest[r.upperBound...] }
            }
        }
    }

    /// Lát 16b: controller THẬT chạy đường session (`sessionDriver` gắn vào) — `handle(NSEvent)` gõ ra y như
    /// controller mã cũ trên 3 cấu hình; driver không tự tắt (không lỗi ABI).
    private func sessionControllerText(_ cfg: Data, input: String, fireTimers: Bool = false) throws -> String {
        try sessionControllerDoc(cfg, input: input, fireTimers: fireTimers).text
    }

    private func sessionControllerDoc(_ cfg: Data, input: String, fireTimers: Bool = false) throws -> ShadowDoc {
        let c = TextVNInputController(server: nil, delegate: nil, client: nil)
        let doc = ShadowDoc()
        c.testTarget = doc
        c.testAppID = "com.apple.TextEdit"
        let drv = try XCTUnwrap(SessionDriver(config: TextVNInputController.engineConfig(cfg)))
        c.sessionDriver = drv
        c.applyConfig(cfg)
        try typeWithCtrlTaps(c, doc, input)
        if fireTimers {
            c.fireSessionTimersForTest()
        }
        XCTAssertTrue(drv.isActive, "đường session không được tự tắt (lỗi ABI)")
        return doc
    }

    func testControllerDrivenBySessionMatchesLegacy() throws {
        try requireLayout()
        let input = Self.corpus.map(\.0).joined()
        for extra in ["", #","non_preedit":true"#, #","suggest":{"enabled":true}"#] {
            let cfg = config(extra)
            XCTAssertEqual(try sessionControllerText(cfg, input: input), try legacyText(cfg, input: input),
                           "\(extra): handle(NSEvent) qua session phải gõ ra y như mã cũ")
        }
    }

    /// Lát 16b: Ctrl tap (E103) chốt từ đúng / khôi phục từ gõ sai — đường session y như mã cũ.
    func testControllerCtrlTapThroughSessionMatchesLegacy() throws {
        try requireLayout()
        try XCTSkipIf(flags(.control) == nil, "phiên không dựng được NSEvent flagsChanged")
        let input = "vieejt\u{1} nam dduwowcj\u{1} tooi hojcw\u{1} xong "
        for extra in ["", #","non_preedit":true"#] {
            let cfg = config(extra)
            XCTAssertEqual(try sessionControllerText(cfg, input: input), try legacyText(cfg, input: input),
                           "\(extra): Ctrl tap qua session phải y như mã cũ")
        }
    }

    /// Lát 16c: Trợ lý Mode 2 tự sửa ở `.` bằng lệnh session (TIMER_AUTOFIX + D12 trên chữ trước caret) — y như
    /// mã cũ (E116); kill-switch D20 (khay tắt Trợ lý) ⇒ cả hai đều KHÔNG sửa.
    func testSessionMode2AutoFixAndKillSwitchMatchLegacy() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"#
            + #""assist":{"mode":"autocorrect","auto_fix":"safe"}}"#).utf8)
        let input = "tooi tooi ddi hojc."
        let legacy = try legacyText(cfg, input: input)
        XCTAssertEqual(legacy, "Tôi đi học.", "mốc mã cũ (E116)")
        XCTAssertEqual(try sessionControllerText(cfg, input: input, fireTimers: true), legacy,
                       "Mode 2 qua session phải sửa như mã cũ")
        ViStateStore.shared.applyAssistState(false)
        defer { ViStateStore.shared.applyAssistState(true) }
        let legacyOff = try legacyText(cfg, input: input)
        XCTAssertEqual(legacyOff, "tôi tôi đi học.", "mốc mã cũ khi tắt Trợ lý")
        XCTAssertEqual(try sessionControllerText(cfg, input: input, fireTimers: true), legacyOff,
                       "tắt Trợ lý (D20) thì session không được sửa")
    }

    /// `IME_SCMD_ASSIST_SHOW`: "nhãn<TAB>thay thế" mỗi dòng ⇒ nhãn theo đúng thứ tự (chỉ số chọn).
    func testSessionAssistLabels() {
        XCTAssertEqual(TextVNInputController.sessionAssistLabels("học → hộc" + "\t" + "hộc" + "\n" + "x" + "\t" + "y"),
                       ["học → hộc", "x"])
        XCTAssertEqual(TextVNInputController.sessionAssistLabels(""), [])
    }

    /// SF-19: Ctrl+Space sửa cả câu (R2-131) qua session (chữ trước caret gửi trước phím — D12) y như mã cũ.
    func testCtrlSpaceFixThroughSessionMatchesLegacy() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"#
            + #""assist":{"mode":"highlight"}}"#).utf8)
        let input = "tooi tooi ddi hojc \u{2}"
        let legacy = try legacyText(cfg, input: input)
        XCTAssertFalse(legacy.contains("tôi tôi"), "mốc mã cũ: Ctrl+Space sửa lặp từ, được \(legacy.debugDescription)")
        XCTAssertEqual(try sessionControllerText(cfg, input: input, fireTimers: true), legacy)
    }

    /// SF-19: `AssistReport` do session phát qua `IME_SCMD_IPC` giải mã được ở adapter (transport lên khay).
    func testIpcDecodesSessionAssistReport() {
        let msg = IpcMessage.assistReport(issues: [
            AssistReportIssue(kind: "duplicate_word", spanStart: 4, spanEnd: 12, message: "Lặp từ",
                              suggestions: ["tôi"], autoFixable: true, confidence: 100),
        ], autoFixed: 1)
        XCTAssertEqual(IpcMessage.decode(msg.jsonData), msg)
        XCTAssertNil(IpcMessage.decode(Data(#"{"type":"AssistReport","issues":[{"kind":1}],"auto_fixed":0}"#.utf8)))
    }

    /// SF-16c: controller tạo mặc định (không gán driver) DO SESSION điều khiển và gõ ra y như mã cũ;
    /// `sessionDriveDefault = false` (test mã cũ) ⇒ mã cũ.
    func testDefaultControllerIsSessionDrivenAndMatchesLegacy() throws {
        try requireLayout()
        let env = ProcessInfo.processInfo.environment
        try XCTSkipIf(env["TEXTVN_SESSION_LEGACY"] == "1" || env["TEXTVN_SESSION_SHADOW"] == "1",
                      "phiên đặt công tắc mã cũ")
        let cfg = config("")
        let c = TextVNInputController(server: nil, delegate: nil, client: nil)
        XCTAssertTrue(c.sessionDrives, "SF-16c: session điều khiển mặc định")
        let doc = ShadowDoc()
        c.testTarget = doc
        c.testAppID = "com.apple.TextEdit"
        c.applyConfig(cfg)
        let input = Self.corpus.map(\.0).joined()
        try typeWithCtrlTaps(c, doc, input)
        XCTAssertEqual(doc.text, try legacyText(cfg, input: input))
        TextVNInputController.sessionDriveDefault = false
        defer { TextVNInputController.sessionDriveDefault = true }
        XCTAssertFalse(TextVNInputController(server: nil, delegate: nil, client: nil).sessionDrives)
    }

    /// E122: Math template (Latex, `` `/ ``) qua session đặt caret vào trong ngoặc y như mã cũ — cùng văn bản VÀ cùng số bước
    /// lùi caret (mã cũ: `ApplyReplace` ⇒ `moveLeft`; session: `IME_SCMD_CARET_LEFT`). Mốc mã cũ phải > 0 (gate có răng).
    func testMathCaretLeftThroughSessionMatchesLegacy() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"assist":{"mode":"off"},"#
            + #""math":{"enabled":true,"output_mode":"Latex"}}"#).utf8)
        let input = "`/"
        let legacy = try legacyDoc(cfg, input: input)
        XCTAssertGreaterThan(legacy.leftMoves, 0, "mốc mã cũ: template phải dời caret, được \(legacy.text.debugDescription)")
        let session = try sessionControllerDoc(cfg, input: input)
        XCTAssertEqual(session.text, legacy.text, "E122: văn bản template")
        XCTAssertEqual(session.leftMoves, legacy.leftMoves, "E122: caret phải vào trong ngoặc như mã cũ")
    }

    /// `SessionExecutor` thuần: thứ tự thao tác lên client theo bảng ở đầu tệp.
    func testExecutorMapsCommandsLikeApplyReplace() {
        let doc = ShadowDoc()
        let exec = SessionExecutor(marked: MarkedState())
        var r = exec.apply([SessionCmd(kind: UInt32(IME_SCMD_SET_PREEDIT), arg0: 3, text: "tiế"),
                            SessionCmd(kind: UInt32(IME_SCMD_EAT_KEY))], to: doc)
        XCTAssertEqual(r.eaten, true)
        XCTAssertEqual(doc.text, "tiế")
        r = exec.apply([SessionCmd(kind: UInt32(IME_SCMD_COMMIT), text: "tiếng"),
                        SessionCmd(kind: UInt32(IME_SCMD_SET_PREEDIT), text: ""),
                        SessionCmd(kind: UInt32(IME_SCMD_FORWARD_KEY))], to: doc)
        XCTAssertEqual(r.eaten, false)
        XCTAssertEqual(doc.text, "tiếng", "commit thay marked, không nhân đôi")
        XCTAssertTrue(exec.marked.isEmpty)
        r = exec.apply([SessionCmd(kind: UInt32(IME_SCMD_DELETE_BEFORE), arg0: 2),
                        SessionCmd(kind: UInt32(IME_SCMD_COMMIT), text: "ng."),
                        SessionCmd(kind: UInt32(IME_SCMD_GHOST), text: "x")], to: doc)
        XCTAssertNil(r.eaten)
        XCTAssertEqual(doc.text, "tiếng.")
        XCTAssertEqual(r.sideEffects.map(\.kind), [UInt32(IME_SCMD_GHOST)], "chữ mờ để controller vẽ")
        _ = exec.apply([SessionCmd(kind: UInt32(IME_SCMD_SET_PREEDIT), text: "a")], to: doc)
        _ = exec.apply([SessionCmd(kind: UInt32(IME_SCMD_RETRACT_PREEDIT))], to: doc)
        XCTAssertEqual(doc.text, "tiếng.", "thu hồi preedit KHÔNG chốt")
    }
}
