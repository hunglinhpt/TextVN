// SPDX-License-Identifier: GPL-3.0-or-later
//! DocumentCheckService — SEL-2 (P0-9 §3 / G22): macOS Services menu & xem trước
//! chỉnh sửa toàn vùng bôi đen qua SEL-1 C ABI (`ime_document_check_v1`).
//!
//! Nguyên tắc:
//! - Một nguồn logic kiểm tra & áp sửa nằm ở `assist::document` / `ffi` (G22).
//! - Provider chính tả OS (`NSSpellChecker`) truyền trực tiếp qua `ime_os_spell_v1`
//!   với `inst = nil` (thread-safe theo hợp đồng `textvn_ffi.h`).
//! - Fail-open khi thiếu từ điển `"vi"` hoặc lỗi C ABI.
//! - Zero logging nội dung văn bản người dùng (G8).

import AppKit
import CTextVNFFI
import Foundation
import SwiftUI

private func appSpellContainsCallback(
    ctx: UnsafeMutableRawPointer?,
    wordUtf8: UnsafePointer<CChar>?,
    wordLen: UInt32
) -> Int32 {
    guard let ctx = ctx, let wordUtf8 = wordUtf8, wordLen > 0 else {
        return 1
    }
    let provider = Unmanaged<AppSpellProvider>.fromOpaque(ctx).takeUnretainedValue()
    return provider.cContains(wordUtf8: wordUtf8, wordLen: wordLen)
}

private func appSpellSuggestCallback(
    ctx: UnsafeMutableRawPointer?,
    wordUtf8: UnsafePointer<CChar>?,
    wordLen: UInt32,
    outBuf: UnsafeMutablePointer<CChar>?,
    outCap: UInt32,
    limit: UInt32
) -> UInt32 {
    guard let ctx = ctx,
          let wordUtf8 = wordUtf8,
          wordLen > 0,
          let outBuf = outBuf,
          outCap > 0,
          limit > 0 else {
        return 0
    }
    let provider = Unmanaged<AppSpellProvider>.fromOpaque(ctx).takeUnretainedValue()
    return provider.cSuggest(
        wordUtf8: wordUtf8,
        wordLen: wordLen,
        outBuf: outBuf,
        outCap: outCap,
        limit: limit
    )
}

/// Provider chính tả macOS qua `NSSpellChecker` cho `ime_document_check_v1`.
public final class AppSpellProvider {
    public static let shared = AppSpellProvider()

    public let language: String
    public let isAvailable: Bool

    private let checker: NSSpellChecker
    private let tag: Int

    public init(
        language: String = "vi",
        checker: NSSpellChecker = .shared,
        isAvailableOverride: Bool? = nil
    ) {
        self.language = language
        self.checker = checker
        self.tag = NSSpellChecker.uniqueSpellDocumentTag()

        if let overrideVal = isAvailableOverride {
            self.isAvailable = overrideVal
        } else {
            let prefix = language.lowercased()
            self.isAvailable = checker.availableLanguages.contains { code in
                let lower = code.lowercased()
                return lower == prefix
                    || lower.hasPrefix(prefix + "-")
                    || lower.hasPrefix(prefix + "_")
                    || lower.hasPrefix(prefix)
            }
        }
    }

    deinit {
        checker.closeSpellDocument(withTag: tag)
    }

    public func contains(_ word: String) -> Bool {
        guard isAvailable, !word.isEmpty else { return true }
        let r = checker.checkSpelling(
            of: word,
            startingAt: 0,
            language: language,
            wrap: false,
            inSpellDocumentWithTag: tag,
            wordCount: nil
        )
        return r.length == 0
    }

    public func suggest(_ word: String, limit: Int = 3) -> [String] {
        guard isAvailable, !word.isEmpty, limit > 0 else { return [] }
        let ns = word as NSString
        let all = NSRange(location: 0, length: ns.length)
        var guesses = checker.guesses(
            forWordRange: all,
            in: word,
            language: language,
            inSpellDocumentWithTag: tag
        ) ?? []

        if guesses.isEmpty,
           let corr = checker.correction(
               forWordRange: all,
               in: word,
               language: language,
               inSpellDocumentWithTag: tag
           ),
           !corr.isEmpty {
            guesses = [corr]
        }

        if guesses.count > limit {
            guesses = Array(guesses.prefix(limit))
        }
        return guesses
    }

    public func makeCStruct() -> ime_os_spell_v1 {
        ime_os_spell_v1(
            abi_version: UInt32(IME_ABI_VERSION),
            contains: appSpellContainsCallback,
            suggest: appSpellSuggestCallback,
            ctx: Unmanaged.passUnretained(self).toOpaque()
        )
    }

    fileprivate func cContains(wordUtf8: UnsafePointer<CChar>, wordLen: UInt32) -> Int32 {
        guard isAvailable else { return 1 }
        let data = Data(bytes: wordUtf8, count: Int(wordLen))
        guard let word = String(data: data, encoding: .utf8) else { return 1 }
        return contains(word) ? 1 : 0
    }

    fileprivate func cSuggest(
        wordUtf8: UnsafePointer<CChar>,
        wordLen: UInt32,
        outBuf: UnsafeMutablePointer<CChar>,
        outCap: UInt32,
        limit: UInt32
    ) -> UInt32 {
        guard isAvailable else { return 0 }
        let data = Data(bytes: wordUtf8, count: Int(wordLen))
        guard let word = String(data: data, encoding: .utf8) else { return 0 }
        let suggestions = suggest(word, limit: Int(limit))
        guard !suggestions.isEmpty else { return 0 }

        var writtenCount: UInt32 = 0
        var offset = 0
        let maxCap = Int(outCap)

        for item in suggestions {
            let cleanItem = item.replacingOccurrences(of: "\0", with: "")
            let utf8Count = cleanItem.utf8.count
            if offset + utf8Count + 1 > maxCap {
                break
            }
            _ = cleanItem.withCString { cstr in
                memcpy(outBuf.advanced(by: offset), cstr, utf8Count + 1)
            }
            offset += utf8Count + 1
            writtenCount += 1
        }
        return writtenCount
    }
}

/// Một mục gợi ý / sửa lỗi từ `ime_document_edit_v1`.
public struct DocumentEditItem: Identifiable, Equatable {
    public let id: Int
    public let kind: UInt32
    public let confidence: UInt32
    public let autoFixable: Bool
    public let hasReplacement: Bool
    public let utf16Start: UInt32
    public let utf16End: UInt32
    public let original: String
    public let replacement: String
    public let message: String

    public init(
        id: Int,
        kind: UInt32,
        confidence: UInt32,
        autoFixable: Bool,
        hasReplacement: Bool,
        utf16Start: UInt32,
        utf16End: UInt32,
        original: String,
        replacement: String,
        message: String
    ) {
        self.id = id
        self.kind = kind
        self.confidence = confidence
        self.autoFixable = autoFixable
        self.hasReplacement = hasReplacement
        self.utf16Start = utf16Start
        self.utf16End = utf16End
        self.original = original
        self.replacement = replacement
        self.message = message
    }
}

/// Kết quả kiểm tra tài liệu từ C ABI SEL-1.
public enum DocumentCheckOutcome: Equatable {
    case clean
    case tooLong(totalChars: UInt32, limit: UInt32)
    case hasEdits(edits: [DocumentEditItem], safeFixed: String?, allFixed: String?)
    case failed(code: Int32)
}

/// Wrapper an toàn quanh `ime_document_*` trong `CTextVNFFI`.
public enum DocumentCheckEngine {
    public static func check(
        _ text: String,
        autoCapitalize: Bool = false,
        fragmentStart: Bool = false,
        includeSuggestions: Bool = true,
        maxChars: UInt32 = UInt32(IME_DOCUMENT_MAX_CHARS),
        spellProvider: AppSpellProvider? = nil
    ) -> DocumentCheckOutcome {
        let utf8 = Array(text.utf8)
        if utf8.isEmpty {
            return .clean
        }

        var flags: UInt32 = 0
        if autoCapitalize { flags |= UInt32(IME_DOC_FLAG_AUTO_CAPITALIZE) }
        if fragmentStart { flags |= UInt32(IME_DOC_FLAG_FRAGMENT_START) }
        if includeSuggestions { flags |= UInt32(IME_DOC_FLAG_INCLUDE_SUGGESTIONS) }

        var policy = ime_document_policy_v1(
            abi_version: UInt32(IME_DOCUMENT_ABI_VERSION),
            flags: flags,
            max_chars: maxChars
        )

        var report: OpaquePointer?
        let rc = withOptionalSpellStruct(spellProvider) { spellPtr in
            utf8.withUnsafeBufferPointer { buf in
                ime_document_check_v1(buf.baseAddress, utf8.count, &policy, spellPtr, nil, &report)
            }
        }
        guard rc == IME_OK, let report else {
            ime_document_report_free(report)
            return .failed(code: rc)
        }
        defer { ime_document_report_free(report) }

        var status: UInt32 = UInt32(IME_DOC_STATUS_TOO_LONG)
        var totalChars: UInt32 = 0
        var editCount: UInt32 = 0
        let sumRc = ime_document_report_summary(report, &status, &totalChars, &editCount)
        guard sumRc == IME_OK else {
            return .failed(code: sumRc)
        }

        if status == UInt32(IME_DOC_STATUS_TOO_LONG) {
            return .tooLong(totalChars: totalChars, limit: maxChars)
        }
        if editCount == 0 {
            return .clean
        }

        var edits: [DocumentEditItem] = []
        edits.reserveCapacity(Int(editCount))
        for i in 0..<Int(editCount) {
            if let item = readEdit(report: report, index: i) {
                edits.append(item)
            }
        }
        if edits.isEmpty {
            return .clean
        }

        let safeFixed = applyReport(report: report, selectedFlags: nil, safeOnly: true)
        let allFixed = applyReport(report: report, selectedFlags: nil, safeOnly: false)
        return .hasEdits(edits: edits, safeFixed: safeFixed, allFixed: allFixed)
    }

    public static func applySelected(
        _ text: String,
        selectedFlags: [Bool],
        autoCapitalize: Bool = false,
        fragmentStart: Bool = false,
        includeSuggestions: Bool = true,
        maxChars: UInt32 = UInt32(IME_DOCUMENT_MAX_CHARS),
        spellProvider: AppSpellProvider? = nil
    ) -> String? {
        let utf8 = Array(text.utf8)
        if utf8.isEmpty || selectedFlags.isEmpty || selectedFlags.allSatisfy({ !$0 }) {
            return text
        }

        var flags: UInt32 = 0
        if autoCapitalize { flags |= UInt32(IME_DOC_FLAG_AUTO_CAPITALIZE) }
        if fragmentStart { flags |= UInt32(IME_DOC_FLAG_FRAGMENT_START) }
        if includeSuggestions { flags |= UInt32(IME_DOC_FLAG_INCLUDE_SUGGESTIONS) }

        var policy = ime_document_policy_v1(
            abi_version: UInt32(IME_DOCUMENT_ABI_VERSION),
            flags: flags,
            max_chars: maxChars
        )

        var report: OpaquePointer?
        let rc = withOptionalSpellStruct(spellProvider) { spellPtr in
            utf8.withUnsafeBufferPointer { buf in
                ime_document_check_v1(buf.baseAddress, utf8.count, &policy, spellPtr, nil, &report)
            }
        }
        guard rc == IME_OK, let report else {
            ime_document_report_free(report)
            return nil
        }
        defer { ime_document_report_free(report) }

        let bytes = selectedFlags.map { UInt8($0 ? 1 : 0) }
        return applyReport(report: report, selectedFlags: bytes, safeOnly: false)
    }

    private static func withOptionalSpellStruct<R>(
        _ provider: AppSpellProvider?,
        _ body: (UnsafePointer<ime_os_spell_v1>?) -> R
    ) -> R {
        guard let provider else {
            return body(nil)
        }
        var cStruct = provider.makeCStruct()
        return withUnsafePointer(to: &cStruct) { ptr in
            body(ptr)
        }
    }

    private static func readEdit(report: OpaquePointer, index: Int) -> DocumentEditItem? {
        var meta = ime_document_edit_v1()
        meta.abi_version = UInt32(IME_DOCUMENT_ABI_VERSION)
        let probeRc = ime_document_report_get_edit(report, index, &meta, nil, 0, nil, 0, nil, 0)
        guard probeRc == IME_OK else { return nil }

        var origBuf = [CChar](repeating: 0, count: max(1, Int(meta.orig_len) + 1))
        var replBuf = [CChar](repeating: 0, count: max(1, Int(meta.repl_len) + 1))
        var msgBuf = [CChar](repeating: 0, count: max(1, Int(meta.msg_len) + 1))
        meta.abi_version = UInt32(IME_DOCUMENT_ABI_VERSION)

        let readRc = origBuf.withUnsafeMutableBufferPointer { origPtr in
            replBuf.withUnsafeMutableBufferPointer { replPtr in
                msgBuf.withUnsafeMutableBufferPointer { msgPtr in
                    ime_document_report_get_edit(
                        report,
                        index,
                        &meta,
                        origPtr.baseAddress, origPtr.count,
                        replPtr.baseAddress, replPtr.count,
                        msgPtr.baseAddress, msgPtr.count
                    )
                }
            }
        }
        guard readRc == IME_OK else { return nil }

        return DocumentEditItem(
            id: index,
            kind: meta.kind,
            confidence: meta.confidence,
            autoFixable: meta.auto_fixable != 0,
            hasReplacement: meta.has_replacement != 0,
            utf16Start: meta.utf16_start,
            utf16End: meta.utf16_end,
            original: String(cString: origBuf),
            replacement: String(cString: replBuf),
            message: String(cString: msgBuf)
        )
    }

    private static func applyReport(
        report: OpaquePointer,
        selectedFlags: [UInt8]?,
        safeOnly: Bool
    ) -> String? {
        let safeInt: Int32 = safeOnly ? 1 : 0
        var needed = 0

        let rc1: Int32 = {
            if let selectedFlags, !selectedFlags.isEmpty {
                return selectedFlags.withUnsafeBufferPointer { flagsPtr in
                    ime_document_report_apply(
                        report, flagsPtr.baseAddress, selectedFlags.count, safeInt, nil, 0, &needed
                    )
                }
            }
            return ime_document_report_apply(report, nil, 0, safeInt, nil, 0, &needed)
        }()

        guard rc1 == IME_ERR_BUFFER else { return nil }
        if needed == 0 {
            return ""
        }

        var outBuf = [UInt8](repeating: 0, count: needed)
        var written = 0
        let rc2: Int32 = outBuf.withUnsafeMutableBufferPointer { outPtr in
            if let selectedFlags, !selectedFlags.isEmpty {
                return selectedFlags.withUnsafeBufferPointer { flagsPtr in
                    ime_document_report_apply(
                        report,
                        flagsPtr.baseAddress, selectedFlags.count,
                        safeInt,
                        outPtr.baseAddress, outPtr.count,
                        &written
                    )
                }
            }
            return ime_document_report_apply(
                report, nil, 0, safeInt, outPtr.baseAddress, outPtr.count, &written
            )
        }
        guard rc2 == IME_OK, written <= outBuf.count else { return nil }
        return String(decoding: outBuf[..<written], as: UTF8.self)
    }
}

// MARK: - SwiftUI Preview Panel

private final class DocumentPreviewState: ObservableObject {
    let edits: [DocumentEditItem]
    @Published var selected: [Bool]
    private var finished = false
    private let onComplete: ([Bool]?) -> Void

    init(edits: [DocumentEditItem], onComplete: @escaping ([Bool]?) -> Void) {
        self.edits = edits
        let hasAuto = edits.contains { $0.autoFixable && $0.hasReplacement }
        self.selected = edits.map { item in
            guard item.hasReplacement else { return false }
            return hasAuto ? item.autoFixable : true
        }
        self.onComplete = onComplete
    }

    func finish(_ flags: [Bool]?) {
        guard !finished else { return }
        finished = true
        onComplete(flags)
    }
}

public struct DocumentPreviewView: View {
    @ObservedObject private var state: DocumentPreviewState

    fileprivate init(state: DocumentPreviewState) {
        self.state = state
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("TextVN — Kiểm tra chính tả & ngữ pháp")
                .font(.headline)

            Text("Chọn các thay đổi muốn áp dụng cho vùng bôi đen:")
                .font(.subheadline)
                .foregroundColor(.secondary)

            ScrollView {
                VStack(alignment: .leading, spacing: 8) {
                    ForEach(state.edits) { item in
                        HStack(alignment: .top, spacing: 8) {
                            Toggle("", isOn: Binding(
                                get: { item.hasReplacement && state.selected[item.id] },
                                set: { val in
                                    if item.hasReplacement {
                                        state.selected[item.id] = val
                                    }
                                }
                            ))
                            .labelsHidden()
                            .disabled(!item.hasReplacement)

                            VStack(alignment: .leading, spacing: 2) {
                                if item.hasReplacement {
                                    Text("\"\(item.original)\" → \"\(item.replacement)\"")
                                        .font(.system(.body, design: .default).weight(.medium))
                                } else {
                                    Text("\"\(item.original)\"")
                                        .font(.system(.body, design: .default).weight(.medium))
                                }
                                Text(item.message)
                                    .font(.caption)
                                    .foregroundColor(.secondary)
                            }
                            Spacer()
                        }
                        .padding(6)
                        .background(Color(NSColor.controlBackgroundColor))
                        .cornerRadius(6)
                    }
                }
            }
            .frame(minHeight: 160, maxHeight: 320)

            HStack {
                Button("Huỷ") {
                    state.finish(nil)
                }
                .keyboardShortcut(.cancelAction)

                Spacer()

                Button("Áp dụng tất cả an toàn") {
                    let safeFlags = state.edits.map { $0.autoFixable && $0.hasReplacement }
                    state.finish(safeFlags)
                }

                Button("Áp dụng mục đã chọn") {
                    state.finish(state.selected)
                }
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(16)
        .frame(width: 480)
    }
}

private final class PreviewPanelWindowDelegate: NSObject, NSWindowDelegate {
    let onClose: () -> Void
    init(onClose: @escaping () -> Void) {
        self.onClose = onClose
    }
    func windowWillClose(_ notification: Notification) {
        onClose()
    }
}

public enum DocumentPreviewSheet {
    public static func present(edits: [DocumentEditItem]) -> [Bool]? {
        guard !edits.isEmpty else { return nil }
        if !Thread.isMainThread {
            return DispatchQueue.main.sync { presentOnMain(edits: edits) }
        }
        return presentOnMain(edits: edits)
    }

    private static func presentOnMain(edits: [DocumentEditItem]) -> [Bool]? {
        var result: [Bool]?
        var panelRef: NSPanel?

        let state = DocumentPreviewState(edits: edits) { flags in
            result = flags
            NSApp.stopModal()
            panelRef?.orderOut(nil)
        }

        let panel = NSPanel(
            contentRect: NSRect(x: 0, y: 0, width: 480, height: 360),
            styleMask: [.titled, .closable, .resizable],
            backing: .buffered,
            defer: false
        )
        panel.title = "TextVN — Xem trước sửa chính tả & ngữ pháp"
        panel.contentViewController = NSHostingController(rootView: DocumentPreviewView(state: state))
        panel.center()
        panelRef = panel

        let winDelegate = PreviewPanelWindowDelegate {
            state.finish(nil)
        }
        panel.delegate = winDelegate

        NSApp.activate(ignoringOtherApps: true)
        panel.makeKeyAndOrderFront(nil)
        NSApp.runModal(for: panel)
        panel.delegate = nil
        return result
    }
}

// MARK: - NSServices Provider

/// Provider cho macOS Services (`NSServices` trong `Info.plist`).
public final class TextVNServicesProvider: NSObject {
    public typealias PreviewHandler = ([DocumentEditItem]) -> [Bool]?

    private let spellProvider: AppSpellProvider?
    private let maxChars: UInt32
    private let previewHandler: PreviewHandler?

    public init(
        spellProvider: AppSpellProvider? = nil,
        maxChars: UInt32 = UInt32(IME_DOCUMENT_MAX_CHARS),
        previewHandler: PreviewHandler? = nil
    ) {
        self.spellProvider = spellProvider
        self.maxChars = maxChars
        self.previewHandler = previewHandler
        super.init()
    }

    @objc(fixSpellingAndGrammar:userData:error:)
    public func fixSpellingAndGrammar(
        _ pboard: NSPasteboard,
        userData: String?,
        error: AutoreleasingUnsafeMutablePointer<NSString?>
    ) {
        let _ = userData
        guard let text = pboard.string(forType: .string), !text.isEmpty else {
            return
        }

        let outcome = DocumentCheckEngine.check(
            text,
            autoCapitalize: false,
            fragmentStart: false,
            includeSuggestions: true,
            maxChars: maxChars,
            spellProvider: spellProvider
        )

        switch outcome {
        case .clean, .failed:
            return
        case let .tooLong(_, limit):
            error.pointee = "Văn bản vượt quá giới hạn \(limit) ký tự của TextVN." as NSString
            return
        case let .hasEdits(edits, safeFixed, allFixed):
            let fixedText: String?
            if let handler = previewHandler {
                guard let flags = handler(edits) else {
                    return
                }
                fixedText = DocumentCheckEngine.applySelected(
                    text,
                    selectedFlags: flags,
                    autoCapitalize: false,
                    fragmentStart: false,
                    includeSuggestions: true,
                    maxChars: maxChars,
                    spellProvider: spellProvider
                )
            } else if let safe = safeFixed, safe != text {
                fixedText = safe
            } else {
                fixedText = allFixed
            }

            guard let updated = fixedText, updated != text else {
                return
            }
            pboard.clearContents()
            pboard.setString(updated, forType: .string)
        }
    }
}
