// SPDX-License-Identifier: GPL-3.0-or-later
// SF-10 (P0-6 §6 bước 4) — shadow engine macOS kiểm chứng trên CI: XCTest lái `handle(NSEvent)`
// THẬT của `TextVNInputController` (dịch phím UCKeyTranslate, cổng chord, strategy, ApplyReplace,
// MarkedState) trên một tài liệu giả hành xử như NSTextInputClient, với `EngineShadow` (bộ so chung
// `textvn_session::shadow`, chính sách IMK) chạy song song. Gate: 0 lệch trên corpus gõ Telex.
//
// Runner `macos-latest` không liệt kê bộ gõ bên thứ ba qua TIS nên không gõ IMK thật được (SF-10 mục
// 1) — test này phủ toàn bộ đường mã của adapter từ NSEvent tới thao tác lên client, chỉ thiếu lớp
// IMKServer của hệ điều hành. G8: chỉ chữ corpus cố định, không nội dung người dùng.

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

    func text(in range: NSRange) -> String? {
        let ns = text as NSString
        guard range.location != NSNotFound, NSMaxRange(range) <= ns.length else { return nil }
        return ns.substring(with: range)
    }

    /// E122: tổng số bước caret lùi trái (Math template) — gate so session với mã cũ.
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

final class ShadowTests: XCTestCase {
    // SF-16c: session điều khiển mặc định — lớp này kiểm nhánh MÃ CŨ (giữ một bản sau TEXTVN_SESSION_LEGACY=1).
    override func setUp() {
        super.setUp()
        TextVNInputController.sessionDriveDefault = false
    }

    override func tearDown() {
        TextVNInputController.sessionDriveDefault = true
        super.tearDown()
    }

    /// Ký tự → keyCode Carbon (đảo bảng sinh mã `KeyMapMacGenerated` — G22, không bảng tay).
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
        case "\n": return 0x0D
        default: return nil
        }
    }

    private func event(_ ch: Character) throws -> NSEvent {
        let vk = try XCTUnwrap(Self.vk(of: ch), "ký tự ngoài bảng test")
        let code = try XCTUnwrap(Self.keyCodes[vk], "VK \(vk) không có keyCode")
        let shift = ch.isUppercase
        let chars = ch == "\u{8}" ? "\u{7F}" : String(ch)
        return try XCTUnwrap(NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: shift ? [.shift] : [],
            timestamp: 0, windowNumber: 0, context: nil, characters: chars,
            charactersIgnoringModifiers: chars.lowercased(), isARepeat: false, keyCode: code
        ))
    }

    /// Controller thật + tài liệu giả + shadow bật. Trợ lý TẮT (chưa vào session — mục 2) để mọi
    /// phím được so; tự viết hoa tắt để chữ kỳ vọng không phụ thuộc vị trí câu.
    private func makeController(extra: String) throws -> (TextVNInputController, ShadowDoc, EngineShadow) {
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"assist":{"mode":"off"}"#
            + extra + "}").utf8)
        let c = TextVNInputController(server: nil, delegate: nil, client: nil)
        let doc = ShadowDoc()
        c.testTarget = doc
        c.testAppID = "com.apple.TextEdit"
        let shadow = try XCTUnwrap(EngineShadow(config: TextVNInputController.engineConfig(cfg)))
        c.engineShadow = shadow
        c.applyConfig(cfg)
        return (c, doc, shadow)
    }

    private func type(_ s: String, into c: TextVNInputController, doc: ShadowDoc) throws {
        for ch in s {
            let eaten = c.handle(try event(ch), client: nil)
            if !eaten { doc.appHandles(ch) }
        }
    }

    /// UCKeyTranslate cần layout bàn phím của phiên — không có thì test vô nghĩa (báo rõ, không xanh giả).
    private func requireLayout() throws {
        let probe = KeyTranslator().translate(try event("a"))
        try XCTSkipIf(probe?.ch != 0x61, "phiên CI không có layout bàn phím (UCKeyTranslate)")
    }

    /// Gate SF-10: gõ Telex qua `handle(NSEvent)` thật — session bóng (IMK) khớp mã cũ từng phím.
    func testEngineShadowMatchesLegacyOnTelexCorpus() throws {
        try requireLayout()
        // (đầu vào Telex, chữ kỳ vọng — nil = chỉ so shadow).
        let corpus: [(String, String?)] = [
            ("vieejt nam ", "việt nam "),
            ("tieesng vieejt ", "tiếng việt "),
            ("xin chaof cacs banj.", "xin chào các bạn."),
            (" dduwowcj khoong ", " được không "),
            ("nguwowif ", "người "),
            ("Hoaf Bifnh ", nil),
            ("vieet\u{8}\u{8}jt ", nil),
            ("tooi ddi hojc\n", "tôi đi học\n"),
        ]
        // Gợi ý bật ⇒ có chữ mờ thật để so (SF-10 mục 2, trường `ghost`).
        for config in ["", #","non_preedit":true"#, #","suggest":{"enabled":true}"#] {
            let (c, doc, shadow) = try makeController(extra: config)
            for (input, expected) in corpus {
                try type(input, into: c, doc: doc)
                if let expected {
                    XCTAssertTrue(doc.text.hasSuffix(expected),
                                  "\(config): gõ \(input.debugDescription) phải ra \(expected.debugDescription), "
                                  + "được \(String(doc.text.suffix(expected.count + 6)).debugDescription)")
                }
            }
            let st = shadow.stats
            XCTAssertGreaterThan(st.keys, 60, "\(config): shadow phải so phần lớn phím — \(shadow.summaryLine())")
            XCTAssertEqual(st.mismatches, 0, "\(config): \(shadow.summaryLine())")
        }
    }

    /// E116 (SF-14): chiến lược Preedit — cuối từ (space/dấu câu khi marked còn mở) KHÔNG reset engine ⇒
    /// Trợ lý Mode 2 thấy cả câu và tự sửa ở `.` qua `handle(NSEvent)` thật (trước E116: mỗi cuối từ
    /// `ime_reset` ⇒ câu chỉ còn từ cuối, nhánh kiểm câu bị bỏ qua khi marked còn mở). Shadow vẫn 0 lệch.
    func testE116PreeditKeepsSentenceForAssistMode2() throws {
        try requireLayout()
        let cfg = Data((#"{"config_version":1,"enabled":true,"auto_capitalize":false,"#
            + #""assist":{"mode":"autocorrect","auto_fix":"safe"}}"#).utf8)
        let c = TextVNInputController(server: nil, delegate: nil, client: nil)
        let doc = ShadowDoc()
        c.testTarget = doc
        c.testAppID = "com.apple.TextEdit"
        let shadow = try XCTUnwrap(EngineShadow(config: TextVNInputController.engineConfig(cfg)))
        c.engineShadow = shadow
        c.applyConfig(cfg)
        try type("tooi tooi ddi hojc.", into: c, doc: doc)
        XCTAssertEqual(doc.text, "Tôi đi học.",
                       "Mode 2 phải tự sửa cả câu ở `.` (E116), được \(doc.text.debugDescription)")
        XCTAssertEqual(shadow.stats.mismatches, 0, shadow.summaryLine())
    }

    /// Gate có răng: mã cũ "báo" sai (chốt thêm chữ) ⇒ shadow phải lệch `commit`.
    func testEngineShadowDetectsLegacyDivergence() throws {
        let shadow = try XCTUnwrap(EngineShadow(config: Data(#"{"config_version":1}"#.utf8)))
        shadow.setContext(secure: false, role: FieldRole.unknown, caps: TextVNInputController.imkCaps,
                          engineHint: 0, appID: "com.apple.TextEdit", strategyHint: 0, nonPreedit: false)
        shadow.begin(viOn: true, nowMs: 10)
        shadow.legacySent(delete: 0, text: "x")
        let mask = shadow.key(down: true, vk: 0x41, ch: 0x61, mods: 0, nowMs: 10,
                              legacyEaten: false, legacyPreedit: "", legacyViOn: true)
        XCTAssertEqual(mask.map { $0 & UInt32(IME_SHADOW_F_COMMIT) }, UInt32(IME_SHADOW_F_COMMIT))
        XCTAssertEqual(shadow.stats.mismatches, 1)
        XCTAssertEqual(EngineShadow.fieldNames(UInt32(IME_SHADOW_F_COMMIT | IME_SHADOW_F_MODE)), "commit,mode")
    }
}
