// SPDX-License-Identifier: GPL-3.0-or-later
// SF-23a-3 — sau khi xoá mã gõ cũ, `SessionDriver` (session CÓ engine, chính sách IMK) + `SessionExecutor`
// là đường DUY NHẤT của adapter macOS: XCTest lái `handle(NSEvent)` THẬT của `TextVNInputController`
// (dịch phím UCKeyTranslate thật) trên tài liệu giả hành xử như NSTextInputClient, kiểm văn bản gõ ra
// đúng kỳ vọng corpus Telex + các kịch bản Ctrl tap / Trợ lý Mode 2 / Ctrl+Space / Math caret.
// G8: chỉ chữ corpus cố định.

import AppKit
import Carbon.HIToolbox
@testable import CoreBridge
import CTextVNFFI
@testable import IMKLib
import XCTest

/// Tài liệu giả: chữ đã chốt + marked ở cuối, caret ở cuối (như NSTextView khi gõ liên tục).
final class ShadowDoc: TextTarget {
    private(set) var committed = ""
    private(set) var markedNow = ""

    var text: String { committed + markedNow }

    func insert(_ text: String, replacementRange: NSRange) {
        // NSTextInput: insertText thay marked range nếu có, không thì chèn tại caret.
        markedNow = ""
        committed += text
    }

    func setMarked(_ text: String, selectionRange: NSRange) {
        markedNow = text
    }

    func unmark() {
        committed += markedNow
        markedNow = ""
    }

    func markedRange() -> NSRange {
        markedNow.isEmpty
            ? NSRange(location: NSNotFound, length: 0)
            : NSRange(location: (committed as NSString).length, length: (markedNow as NSString).length)
    }

    func selectionRange() -> NSRange {
        NSRange(location: (text as NSString).length, length: 0)
    }

    func deleteBackward(count: Int) -> Bool {
        for _ in 0 ..< count where !committed.isEmpty {
            committed.removeLast()
        }
        return true
    }

    func textBeforeCaret() -> String? { committed }

    /// E227: chữ quanh con trỏ mà bài thử giả làm sau một cú bấm chuột (`nil` = không cho đọc).
    var around: (before: String, textAfter: Bool)?

    func contextAroundCaret() -> (before: String, textAfter: Bool)? { around }

    func text(in range: NSRange) -> String? {
        let ns = text as NSString
        guard range.location != NSNotFound, NSMaxRange(range) <= ns.length else { return nil }
        return ns.substring(with: range)
    }

    /// E122: tổng số bước caret lùi trái (Math template).
    private(set) var leftMoves = 0

    func moveLeft(count: Int) {
        leftMoves += count
    }

    /// App nhận phím mà IME KHÔNG nuốt (phím chữ/Backspace/Enter tới app như thật).
    func appHandles(_ ch: Character) {
        if !markedNow.isEmpty {
            // Phím tới app khi còn marked: app chốt marked trước (NSTextInputClient).
            committed += markedNow
            markedNow = ""
        }
        if ch == "\u{8}" {
            if !committed.isEmpty { committed.removeLast() }
        } else {
            committed.append(ch)
        }
    }
}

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

    /// Session thuần: cùng NSEvent → `KeyTranslator` → `SessionDriver` → `SessionExecutor` → tài liệu giả.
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
            if ch == "\u{1}" {
                // Ctrl tap: cặp key-down/up của VK_CONTROL (0x11) như flagsChanged phát sinh.
                if let down = driver.key(down: true, vk: 0x11, ch: 0, mods: 0, nowMs: t) {
                    _ = exec.apply(down, to: doc)
                }
                t += 10
                if let up = driver.key(down: false, vk: 0x11, ch: 0, mods: 0, nowMs: t) {
                    _ = exec.apply(up, to: doc)
                }
                continue
            }
            if ch == "\u{2}" {
                // Ctrl+Space (phím tắt Trợ lý).
                if let cmds = driver.key(down: true, vk: 0x20, ch: 0x20, mods: FFI.modCtrl, nowMs: t) {
                    let r = exec.apply(cmds, to: doc)
                    if r.eaten != true { doc.appHandles(" ") }
                }
                continue
            }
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

    /// Controller THẬT chạy đường session (`handle(NSEvent)` gõ thật qua `sessionDriver`).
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

    private func sessionControllerText(_ cfg: Data, input: String, fireTimers: Bool = false) throws -> String {
        try sessionControllerDoc(cfg, input: input, fireTimers: fireTimers).text
    }

    /// Gate: đường session gõ ra đúng các cụm kỳ vọng của corpus trên 3 cấu hình
    /// (preedit / non-preedit / suggest); mọi key-down có đúng một quyết định.
    func testSessionPathOnTelexCorpus() throws {
        try requireLayout()
        let input = Self.corpus.map(\.0).joined()
        for (extra, nonPreedit) in [("", false), (#","non_preedit":true"#, true), (#","suggest":{"enabled":true}"#, false)] {
            let cfg = config(extra)
            let (session, decided) = try sessionText(cfg, nonPreedit: nonPreedit, input: input)
            XCTAssertEqual(decided, input.count, "\(extra): mọi key-down phải có đúng một quyết định")
            var rest = Substring(session)
            for (chunk, expected) in Self.corpus {
                guard let expected else { continue }
                XCTAssertTrue(rest.contains(expected), "\(extra): thiếu \(expected.debugDescription) (từ \(chunk.debugDescription))")
                if let r = rest.range(of: expected) { rest = rest[r.upperBound...] }
            }
        }
    }

    /// Controller thật qua `handle(NSEvent)` phải gõ ra y hệt session thuần (driver + executor).
    func testControllerDrivenBySessionMatchesDriver() throws {
        try requireLayout()
        let input = Self.corpus.map(\.0).joined()
        for extra in ["", #","non_preedit":true"#, #","suggest":{"enabled":true}"#] {
            let cfg = config(extra)
            let (driverText, _) = try sessionText(cfg, nonPreedit: false, input: input)
            XCTAssertEqual(try sessionControllerText(cfg, input: input), driverText,
                           "\(extra): handle(NSEvent) qua session phải y như driver thuần")
        }
    }

    /// Ctrl tap (E103) chốt từ đúng / khôi phục từ gõ sai qua session — controller y như driver thuần.
    func testControllerCtrlTapThroughSession() throws {
        try requireLayout()
        try XCTSkipIf(flags(.control) == nil, "phiên không dựng được NSEvent flagsChanged")
        let input = "vieejt\u{1} nam dduwowcj\u{1} tooi hojcw\u{1} xong "
        for extra in ["", #","non_preedit":true"#] {
            let cfg = config(extra)
            let (driverText, _) = try sessionText(cfg, nonPreedit: false, input: input)
            XCTAssertEqual(try sessionControllerText(cfg, input: input), driverText,
                           "\(extra): Ctrl tap qua session phải y như driver thuần")
            XCTAssertTrue(driverText.contains("việt nam"), "Ctrl tap phải khôi phục 'vieejt' → 'việt': \(driverText)")
        }
    }

    /// Trợ lý Mode 2 tự sửa ở `.` bằng lệnh session (TIMER_AUTOFIX + D12 trên chữ trước caret) — E116;
    /// kill-switch D20 (khay tắt Trợ lý) ⇒ session KHÔNG sửa.
    func testSessionMode2AutoFixAndKillSwitch() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"#
            + #""assist":{"mode":"autocorrect","auto_fix":"safe"}}"#).utf8)
        let input = "tooi tooi ddi hojc."
        XCTAssertEqual(try sessionControllerText(cfg, input: input, fireTimers: true), "Tôi đi học.",
                       "Mode 2 qua session phải tự sửa lặp từ + viết hoa đầu câu (E116)")
        ViStateStore.shared.applyAssistState(false)
        defer { ViStateStore.shared.applyAssistState(true) }
        XCTAssertEqual(try sessionControllerText(cfg, input: input, fireTimers: true), "tôi tôi đi học.",
                       "tắt Trợ lý (D20) thì session không được sửa")
    }

    /// E227: gõ "xong. ", dừng tay, bấm chuột về đầu dòng rồi gõ ⇒ chữ mới không viết hoa theo câu cũ (N). Con trỏ
    /// đứng yên (P) hoặc ứng dụng không cho đọc (B) ⇒ vẫn là đầu câu mới.
    func testClickElsewhereForgetsOldSentence() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":true,"#
            + #""assist":{"mode":"off"},"suggest":{"enabled":false}}"#).utf8)
        let cases: [((before: String, textAfter: Bool)?, String)] = [
            (("", true), "an "), (("xong. ", false), "An "), (nil, "An "),
        ]
        for (around, want) in cases {
            let c = TextVNInputController(server: nil, delegate: nil, client: nil)
            let doc = ShadowDoc()
            c.testTarget = doc
            c.testAppID = "com.apple.TextEdit"
            let drv = try XCTUnwrap(SessionDriver(config: TextVNInputController.engineConfig(cfg)))
            c.sessionDriver = drv
            c.applyConfig(cfg)
            try typeWithCtrlTaps(c, doc, "xong. ")
            Thread.sleep(forTimeInterval: 0.5)
            doc.around = around
            try typeWithCtrlTaps(c, doc, "an ")
            XCTAssertEqual(doc.text, "xong. " + want, "chữ quanh con trỏ: \(String(describing: around))")
        }
    }

    /// E233: ô chat gửi tin xong bỏ rồi trả con trỏ ngay ⇒ chữ đầu tin sau vẫn viết hoa (P). Quay về muộn (N) hoặc có
    /// phím khác sau Enter (B) ⇒ không.
    func testFocusBackRightAfterEnterKeepsLineStart() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":true,"#
            + #""assist":{"mode":"off"},"suggest":{"enabled":false}}"#).utf8)
        let cases: [(String, TimeInterval, String)] = [("xong\n", 0.03, "An "), ("xong\n", 0.4, "an "), ("xong\nb ", 0.03, "an ")]
        for (first, wait, want) in cases {
            let c = TextVNInputController(server: nil, delegate: nil, client: nil)
            let doc = ShadowDoc()
            c.testTarget = doc
            c.testAppID = "com.apple.TextEdit"
            let drv = try XCTUnwrap(SessionDriver(config: TextVNInputController.engineConfig(cfg)))
            c.sessionDriver = drv
            c.applyConfig(cfg)
            try typeWithCtrlTaps(c, doc, first)
            c.resetEngine()
            Thread.sleep(forTimeInterval: wait)
            c.resetEngine(focusIn: true)
            let before = doc.text
            try typeWithCtrlTaps(c, doc, "an ")
            XCTAssertEqual(doc.text, before + want, "sau \(first.debugDescription), chờ \(wait) giây")
        }
    }

    /// `IME_SCMD_ASSIST_SHOW`: "nhãn<TAB>thay thế" mỗi dòng ⇒ nhãn theo đúng thứ tự (chỉ số chọn).
    func testSessionAssistLabels() {
        XCTAssertEqual(TextVNInputController.sessionAssistLabels("học → hộc" + "\t" + "hộc" + "\n" + "x" + "\t" + "y"),
                       ["học → hộc", "x"])
        XCTAssertEqual(TextVNInputController.sessionAssistLabels(""), [])
    }

    /// SF-19: Ctrl+Space sửa cả câu (R2-131) qua session (chữ trước caret gửi trước phím — D12).
    func testCtrlSpaceFixThroughSession() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"#
            + #""assist":{"mode":"highlight"}}"#).utf8)
        let input = "tooi tooi ddi hojc \u{2}"
        let text = try sessionControllerText(cfg, input: input, fireTimers: true)
        XCTAssertFalse(text.contains("tôi tôi"), "Ctrl+Space phải sửa lặp từ, được \(text.debugDescription)")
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

    /// MATH-2: `ToggleMath` / `CycleMathMode` round-trip qua IPC và chord Math vượt qua cổng `isChordSwift`.
    func testMathHotkeysIpcAndSessionRouting() throws {
        XCTAssertEqual(IpcMessage.decode(IpcMessage.toggleMath.jsonData), .toggleMath)
        XCTAssertEqual(IpcMessage.decode(IpcMessage.cycleMathMode.jsonData), .cycleMathMode)

        let ctrlShiftM = KeyEvent(vk: 0x4D, ch: 0, mods: FFI.modCtrl | FFI.modShift, keyDown: true)
        let ctrlAltM = KeyEvent(vk: 0x4D, ch: 0, mods: FFI.modCtrl | FFI.modAlt, keyDown: true)
        let ctrlAltA = KeyEvent(vk: 0x41, ch: 0x61, mods: FFI.modCtrl | FFI.modAlt, keyDown: true)
        let ctrlAltPlus = KeyEvent(vk: 0xBB, ch: 0x2B, mods: FFI.modCtrl | FFI.modAlt | FFI.modShift, keyDown: true)
        let cmdM = KeyEvent(vk: 0x4D, ch: 0, mods: FFI.modMeta, keyDown: true)
        let ctrlA = KeyEvent(vk: 0x41, ch: 0, mods: FFI.modCtrl, keyDown: true)
        XCTAssertTrue(TextVNInputController.isMathSessionChord(ctrlShiftM))
        XCTAssertTrue(TextVNInputController.isMathSessionChord(ctrlAltM))
        XCTAssertTrue(TextVNInputController.isMathSessionChord(ctrlAltA))
        XCTAssertTrue(TextVNInputController.isMathSessionChord(ctrlAltPlus))
        XCTAssertFalse(TextVNInputController.isMathSessionChord(cmdM))
        XCTAssertFalse(TextVNInputController.isMathSessionChord(ctrlA))

        let cfg = Data(#"{"config_version":1,"enabled":true,"math":{"enabled":false,"altgr_enabled":true,"output_mode":"Normal"}}"#.utf8)
        let drv = try XCTUnwrap(SessionDriver(config: cfg))
        XCTAssertTrue(drv.isActive)
        // Ctrl+Shift+M bật Math + phát IME_SCMD_IPC(ToggleMath)
        let toggleCmds = drv.key(down: true, vk: 0x4D, ch: 0, mods: FFI.modCtrl | FFI.modShift, nowMs: 100) ?? []
        XCTAssertTrue(toggleCmds.contains { $0.kind == UInt32(IME_SCMD_EAT_KEY) })
        XCTAssertTrue(toggleCmds.contains { $0.kind == UInt32(IME_SCMD_IPC) && IpcMessage.decode(Data($0.text.utf8)) == .toggleMath })
        // AltGr+a -> α và AltGr+Shift++ -> ± ngay lập tức
        let altA = drv.key(down: true, vk: 0x41, ch: UInt32(UnicodeScalar("a").value), mods: FFI.modCtrl | FFI.modAlt, nowMs: 120) ?? []
        XCTAssertTrue(altA.contains { $0.kind == UInt32(IME_SCMD_COMMIT) && $0.text == "α" })
        let altPlus = drv.key(down: true, vk: 0xBB, ch: UInt32(UnicodeScalar("+").value), mods: FFI.modCtrl | FFI.modAlt | FFI.modShift, nowMs: 140) ?? []
        XCTAssertTrue(altPlus.contains { $0.kind == UInt32(IME_SCMD_COMMIT) && $0.text == "±" })
        // Ctrl+Alt+M xoay mode + phát IME_SCMD_IPC(CycleMathMode)
        let cycleCmds = drv.key(down: true, vk: 0x4D, ch: 0, mods: FFI.modCtrl | FFI.modAlt, nowMs: 160) ?? []
        XCTAssertTrue(cycleCmds.contains { $0.kind == UInt32(IME_SCMD_EAT_KEY) })
        XCTAssertTrue(cycleCmds.contains { $0.kind == UInt32(IME_SCMD_IPC) && IpcMessage.decode(Data($0.text.utf8)) == .cycleMathMode })

        // MATH-3: Ctrl+Alt+Space mở Quick Math Palette -> hiện popup inline + preedit -> Enter chèn ký hiệu
        let openPal = drv.key(down: true, vk: 0x20, ch: 0x20, mods: FFI.modCtrl | FFI.modAlt, nowMs: 200) ?? []
        XCTAssertTrue(openPal.contains { $0.kind == UInt32(IME_SCMD_EAT_KEY) })
        XCTAssertTrue(openPal.contains { $0.kind == UInt32(IME_SCMD_EMOJI_INLINE_SHOW) })
        let pickPal = drv.key(down: true, vk: 0x0D, ch: 0, mods: 0, nowMs: 220) ?? []
        XCTAssertTrue(pickPal.contains { $0.kind == UInt32(IME_SCMD_COMMIT) && !$0.text.isEmpty })
        XCTAssertTrue(pickPal.contains { $0.kind == UInt32(IME_SCMD_EMOJI_INLINE_HIDE) })

        // MATH-4: cờ bảo mật pasteboard macOS (G8) + Ctrl+Alt+V phát IME_SCMD_MATH_SMART_PASTE + smartPaste ABI
        XCTAssertTrue(TextVNInputController.pasteboardContainsConcealedType(["public.utf8-plain-text", "org.nspasteboard.ConcealedType"]))
        XCTAssertTrue(TextVNInputController.pasteboardContainsConcealedType(["org.nspasteboard.TransientType"]))
        XCTAssertFalse(TextVNInputController.pasteboardContainsConcealedType(["public.utf8-plain-text"]))

        let spCfg = Data(#"{"config_version":1,"enabled":true,"math":{"enabled":true,"clipboard_smart_paste":true,"output_mode":"AutoByApp"}}"#.utf8)
        let spDrv = try XCTUnwrap(SessionDriver(config: spCfg))
        spDrv.setContext(viOn: true, secure: false, role: 0, caps: 0, engineHint: -1, appID: "com.microsoft.Word", strategyHint: -1, nonPreedit: false)
        let spCmds = spDrv.key(down: true, vk: 0x56, ch: 0x76, mods: FFI.modCtrl | FFI.modAlt, nowMs: 300) ?? []
        XCTAssertTrue(spCmds.contains { $0.kind == UInt32(IME_SCMD_EAT_KEY) })
        XCTAssertTrue(spCmds.contains { $0.kind == UInt32(IME_SCMD_MATH_SMART_PASTE) })
        let wordRes = try XCTUnwrap(spDrv.smartPaste("\\frac{a}{b}"))
        XCTAssertEqual(wordRes.text, "a/b")
        XCTAssertTrue(wordRes.mathml?.contains("<mfrac>") == true)
        XCTAssertNil(spDrv.smartPaste("https://example.com/a/b"))
    }

    /// Controller tạo mặc định DO SESSION điều khiển và gõ ra y hệt session thuần trên corpus.
    func testDefaultControllerIsSessionDriven() throws {
        try requireLayout()
        let cfg = config("")
        let c = TextVNInputController(server: nil, delegate: nil, client: nil)
        XCTAssertTrue(c.sessionDrives, "SF-23a-3: session là đường gõ duy nhất")
        let doc = ShadowDoc()
        c.testTarget = doc
        c.testAppID = "com.apple.TextEdit"
        c.applyConfig(cfg)
        let input = Self.corpus.map(\.0).joined()
        try typeWithCtrlTaps(c, doc, input)
        let (driverText, _) = try sessionText(cfg, nonPreedit: false, input: input)
        XCTAssertEqual(doc.text, driverText)
    }

    /// E122: Math template (Latex, `` `/ ``) qua session đặt caret vào trong ngoặc (IME_SCMD_CARET_LEFT).
    func testMathCaretLeftThroughSession() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"assist":{"mode":"off"},"#
            + #""math":{"enabled":true,"output_mode":"Latex"}}"#).utf8)
        let input = "`/"
        let session = try sessionControllerDoc(cfg, input: input)
        XCTAssertGreaterThan(session.leftMoves, 0, "template phải dời caret vào trong ngoặc")
        XCTAssertTrue(session.text.contains("frac"), "phải chèn template \\frac: \(session.text)")
        let (driverText, _) = try sessionText(cfg, nonPreedit: false, input: input)
        XCTAssertEqual(session.text, driverText, "E122: controller phải y như driver thuần")
    }

    /// `SessionExecutor` thuần: thứ tự thao tác lên client theo bảng ở đầu tệp.
    func testExecutorMapsCommands() {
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
