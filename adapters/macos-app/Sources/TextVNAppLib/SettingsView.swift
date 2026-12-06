// SPDX-License-Identifier: GPL-3.0-or-later
// SettingsView.swift — TextVN SwiftUI Settings Panel for macOS (P2-4 §3, PLAN §4.1)

import AppKit
import SwiftUI

public struct SettingsView: View {
    @ObservedObject public var store: ConfigStore
    @State private var isExpanded: Bool = false
    @State private var activeAlert: ActiveAlert?
    @State private var showWordsSheet: Bool = false // UI-MERGE: 1 sheet 2 tab
    /// Khi lỗi autostart, ta set `store.config.autostart` về giá trị cũ — cờ này
    /// chặn `onChange` chạy lại vòng 2 (F4-03).
    @State private var suppressAutostartChange = false

    /// Một nguồn alert duy nhất — SwiftUI không đảm bảo nhiều `.alert` cùng view.
    private enum ActiveAlert: Identifiable {
        case about
        case autostartFailed(String)
        case clearLearned

        var id: String {
            switch self {
            case .about: return "about"
            case .clearLearned: return "clearLearned"
            case let .autostartFailed(message): return "autostart:" + message
            }
        }

        func alert(store: ConfigStore) -> Alert {
            switch self {
            case .clearLearned:
                return Alert(
                    title: Text(UiStrings.confirmClearTitle),
                    message: Text(
                        "Xóa toàn bộ từ, cặp sửa và số liệu Dream RSI đã học trên máy này? "
                            + "Việc này không hoàn tác được. Gõ tắt và từ điển EN của bạn được giữ nguyên."
                    ),
                    primaryButton: .destructive(Text(UiStrings.btnDelete)) {
                        store.clearLearnedData()
                        IpcServer.shared.broadcastConfigReload(
                            version: UInt64(Date().timeIntervalSince1970))
                    },
                    secondaryButton: .cancel(Text(UiStrings.btnNo))
                )
            case .about:
                return Alert(
                    title: Text(AppInfo.aboutTitle),
                    message: Text(AppInfo.aboutMessage),
                    dismissButton: .default(Text("Đồng ý"))
                )
            case let .autostartFailed(message):
                return Alert(
                    title: Text("Không đổi được 'Khởi động cùng OS'"),
                    message: Text(message),
                    dismissButton: .default(Text(UiStrings.btnClose))
                )
            }
        }
    }

    public var onClose: (() -> Void)?
    /// Báo host đổi cỡ cửa sổ khi Mở rộng/Thu nhỏ: `NSHostingView` KHÔNG tự
    /// resize `NSWindow` — trước đây nửa dưới (nhóm "Hệ thống") bị cắt (review R3 F3-2).
    public var onExpandedChange: ((Bool) -> Void)?

    /// Cỡ nội dung theo trạng thái — nguồn duy nhất cho view và cửa sổ host.
    public static func contentSize(expanded: Bool) -> CGSize {
        CGSize(width: 505, height: expanded ? 650 : 245)
    }

    public init(
        store: ConfigStore = .shared,
        onClose: (() -> Void)? = nil,
        onExpandedChange: ((Bool) -> Void)? = nil
    ) {
        self.store = store
        self.onClose = onClose
        self.onExpandedChange = onExpandedChange
    }

    /// Cửa sổ "Hướng dẫn": nội dung + [Chẩn đoán & xuất log] [Math & Science] [Thảo luận] [Báo lỗi] [Đóng] —
    /// cùng bộ hành động với Windows (Command Links) và Linux (GTK). SwiftUI `Alert` chỉ hỗ trợ 2 nút nên dùng NSAlert.
    private func showHelp() {
        let alert = NSAlert()
        alert.messageText = AppInfo.helpTitle
        alert.alertStyle = .informational
        // UI-HELP-2 (chủ repo 2026-12-03): cửa sổ Hướng dẫn RỘNG thay vì cao. `informativeText` của NSAlert bị ép
        // ~300 pt ⇒ ~2 000 ký tự thành cột cao và các nút xếp dọc. Đặt nội dung vào accessoryView rộng (cuộn được)
        // ⇒ alert rộng theo accessory, các nút nằm một hàng ngang.
        alert.accessoryView = Self.helpAccessory(AppInfo.helpText)
        alert.addButton(withTitle: UiStrings.btnClose)
        alert.addButton(withTitle: UiStrings.btnDiscuss)
        // P11: nút Math & Science — NSAlert hiển thị theo thứ tự ngược mã nguồn nên
        // add SAU "Thảo luận" để nút nằm ngay bên TRÁI Thảo luận.
        alert.addButton(withTitle: UiStrings.nameMathScience)
        alert.addButton(withTitle: UiStrings.btnReportBug)
        // E69/E72: nút Chẩn đoán & xuất log (rawValue 1004) — kiểm tra xung đột & xuất file chẩn đoán ẩn PII (G8).
        alert.addButton(withTitle: UiStrings.btnDiag)
        // UI-HELP-2: tài liệu toàn bộ emoji + shortcode (rawValue 1005).
        alert.addButton(withTitle: "Emoji")
        let response = alert.runModal()
        // Thảo luận mở Discussions; Math & Science mở tài liệu guide; Báo lỗi mở issues URL.
        let target: String
        switch response {
        case .alertSecondButtonReturn: target = AppInfo.discussionsUrl
        case .alertThirdButtonReturn: target = AppInfo.mathGuideUrl
        // Nút thứ 4 không có hằng Swift sẵn — dùng rawValue 1003.
        case NSApplication.ModalResponse(rawValue: 1003): target = AppInfo.reportIssueUrl
        case NSApplication.ModalResponse(rawValue: 1004):
            Self.exportDiagnosticsReport()
            return
        case NSApplication.ModalResponse(rawValue: 1005): target = AppInfo.emojiGuideUrl
        default: return
        }
        if let url = URL(string: target) {
            NSWorkspace.shared.open(url)
        }
    }

    /// UI-HELP-2: bề rộng nội dung cửa sổ Hướng dẫn (pt) — đủ cho 6 nút một hàng và ~2 000 ký tự không thành cột cao.
    static let helpContentWidth: CGFloat = 700

    /// UI-HELP-2: khung cuộn chỉ-đọc chứa nội dung Hướng dẫn, rộng `helpContentWidth`.
    static func helpAccessory(_ text: String) -> NSView {
        let height: CGFloat = 300
        let scroll = NSScrollView(frame: NSRect(x: 0, y: 0, width: helpContentWidth, height: height))
        scroll.hasVerticalScroller = true
        scroll.borderType = .noBorder
        scroll.drawsBackground = false
        let textView = NSTextView(frame: NSRect(x: 0, y: 0, width: helpContentWidth, height: height))
        textView.isEditable = false
        textView.isSelectable = true
        textView.drawsBackground = false
        textView.font = NSFont.systemFont(ofSize: NSFont.smallSystemFontSize)
        textView.string = text
        textView.textContainer?.widthTracksTextView = true
        scroll.documentView = textView
        return scroll
    }

    /// E69/E72: Chẩn đoán xung đột & xuất báo cáo chẩn đoán ẩn danh tính (G8/S2 — không chứa nội dung gõ hay từ vựng cá nhân)
    /// ra Desktop, mở sẵn Finder chọn tệp và cho phép [Copy tóm tắt lỗi] / [Mở trang báo lỗi] trong 1 chạm.
    public static func exportDiagnosticsReport() {
        let fm = FileManager.default
        let home = fm.homeDirectoryForCurrentUser
        let desktop = home.appendingPathComponent("Desktop", isDirectory: true)
        let destDir = fm.fileExists(atPath: desktop.path) ? desktop : home
        let ts = Int(Date().timeIntervalSince1970)
        let outUrl = destDir.appendingPathComponent("textvn-diag-\(ts).md")

        let user = NSUserName()
        let homePath = home.path
        func redact(_ s: String) -> String {
            var out = s
            if homePath.count >= 3 {
                out = out.replacingOccurrences(of: homePath, with: "~", options: .caseInsensitive)
            }
            if user.count >= 2 {
                out = out.replacingOccurrences(of: user, with: "<REDACTED_USER>", options: .caseInsensitive)
            }
            return out
        }

        var conflicts: [String] = []
        for (name, bundle) in [("OpenKey", "OpenKey.app"), ("EVKey", "EVKey.app"), ("GoTiengViet", "GoTiengViet.app")] {
            let sysPath = "/Applications/\(bundle)"
            let usrPath = home.appendingPathComponent("Applications/\(bundle)").path
            if fm.fileExists(atPath: sysPath) || fm.fileExists(atPath: usrPath) {
                conflicts.append("\(name) (đã cài)")
            }
        }
        // E70 (W_CONFLICT_APPLE_VI_IM): bộ gõ Vietnamese có sẵn của Apple đang bật song song.
        for mode in ConflictScan.appleVietnameseModes(ConflictScan.enabledInputSourceIDs()) {
            conflicts.append("\(mode) (đang bật — System Settings › Keyboard › Text Input › Edit… › nút −)")
        }

        let logDir = home.appendingPathComponent("Library/Logs/TextVN", isDirectory: true)
        var logUrl: URL? = nil
        let primaryLog = logDir.appendingPathComponent("textvn.log")
        if fm.fileExists(atPath: primaryLog.path) {
            logUrl = primaryLog
        } else if let items = try? fm.contentsOfDirectory(
            at: logDir,
            includingPropertiesForKeys: [.contentModificationDateKey],
            options: [.skipsHiddenFiles]
        ) {
            // Diagnostics.swift của IMK ghi ra im-<pid>.log — chọn tệp mới nhất.
            logUrl = items
                .filter { $0.lastPathComponent.hasPrefix("im-") && $0.pathExtension == "log" }
                .sorted { a, b in
                    let da = (try? a.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate) ?? .distantPast
                    let db = (try? b.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate) ?? .distantPast
                    return da > db
                }
                .first
        }
        let logTail: String
        if let found = logUrl, let rawLog = try? String(contentsOf: found, encoding: .utf8) {
            let lines = rawLog.split(separator: "\n", omittingEmptySubsequences: false)
            logTail = redact(lines.suffix(200).joined(separator: "\n"))
        } else {
            logTail = "# Chưa có log (bật TEXTVN_LOG=1 nếu cần ghi log chi tiết)."
        }

        var md = "# Báo cáo chẩn đoán TextVN (macOS)\n\n"
        md += "- **Phiên bản**: `TextVN \(AppInfo.displayVersion)`\n"
        md += "- **macOS**: `\(ProcessInfo.processInfo.operatingSystemVersionString)`\n"
        md += "- **Xung đột bộ gõ phát hiện**: \(conflicts.isEmpty ? UiStrings.btnNo : conflicts.joined(separator: ", "))\n"
        if !conflicts.isEmpty {
            md += "  - *Gợi ý*: Hãy thoát bộ gõ cũ ở thanh menu bar (và tắt Accessibility/Input Monitoring của bộ gõ cũ) khi dùng TextVN.\n"
        }
        // DIAG-110: cấu hình, chính sách quản trị, panic — cùng nguồn với `textvn-cli doctor` (lõi Rust).
        md += "\n## Cấu hình, chính sách quản trị, panic\n\n```json\n\(redact(DiagSummary.json()))\n```\n"
        md += "\n## Log gần nhất (đã ẩn tên người dùng — G8/S2)\n\n```\n\(logTail)\n```\n"
        md += "\n## Thông tin người dùng bổ sung khi báo lỗi\n\n"
        md += "- **Ứng dụng đang gõ**: \n- **Chuỗi phím đã gõ**: \n- **Kết quả thực tế**: \n- **Kết quả mong đợi**: \n"

        var summary = "TextVN \(AppInfo.displayVersion) (macOS) — tóm tắt chẩn đoán (đã ẩn tên người dùng, không chứa nội dung gõ)\n"
        summary += "- Tệp đính kèm: \(outUrl.lastPathComponent)\n"
        summary += "- macOS: \(ProcessInfo.processInfo.operatingSystemVersionString)\n"
        summary += "- Xung đột: \(conflicts.isEmpty ? UiStrings.btnNo : conflicts.joined(separator: "; "))\n"

        do {
            try md.write(to: outUrl, atomically: true, encoding: .utf8)
            NSWorkspace.shared.activateFileViewerSelecting([outUrl])
            while true {
                let resAlert = NSAlert()
                resAlert.messageText = UiStrings.titleDiagResult
                resAlert.informativeText =
                    "Đã lưu tệp chẩn đoán tại:\n\(outUrl.path)\n\n"
                    + "Finder đã mở sẵn và chọn tệp này. Tệp đã ẩn tên người dùng và KHÔNG chứa nội dung bạn gõ (G8/S2).\n"
                    + "Hãy đính kèm tệp khi báo lỗi tại \(AppInfo.reportIssueUrl)."
                    + (conflicts.isEmpty ? "" : "\n\nCảnh báo xung đột: \(conflicts.joined(separator: ", ")) — hãy thoát bộ gõ cũ trước khi dùng TextVN.")
                resAlert.addButton(withTitle: UiStrings.btnClose)
                resAlert.addButton(withTitle: UiStrings.btnCopySummary)
                resAlert.addButton(withTitle: UiStrings.btnOpenReportPage)
                let choice = resAlert.runModal()
                if choice == .alertSecondButtonReturn {
                    let pb = NSPasteboard.general
                    pb.clearContents()
                    pb.setString(summary, forType: .string)
                    let copied = NSAlert()
                    copied.messageText = UiStrings.msgSummaryCopied
                    copied.informativeText = "Đã chép tóm tắt (đã ẩn tên người dùng) vào clipboard — dán vào ô mô tả khi mở báo lỗi rồi kéo thả tệp vừa mở trong Finder."
                    copied.addButton(withTitle: UiStrings.btnClose)
                    copied.runModal()
                    continue
                }
                if choice == .alertThirdButtonReturn, let url = URL(string: AppInfo.reportIssueUrl) {
                    NSWorkspace.shared.open(url)
                }
                break
            }
        } catch {
            let errAlert = NSAlert()
            errAlert.alertStyle = .warning
            errAlert.messageText = UiStrings.titleDiagFailed
            errAlert.informativeText = "Không ghi được tệp \(outUrl.path): \(error.localizedDescription)"
            errAlert.addButton(withTitle: UiStrings.btnClose)
            errAlert.runModal()
        }
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            // MARK: - 1. Compact Section
            HStack(alignment: .top, spacing: 18) {
                // Left Column: Basic Pickers
                VStack(alignment: .leading, spacing: 12) {
                    // Bảng mã
                    HStack {
                        Text(UiStrings.lblCharset)
                            .frame(width: 80, alignment: .leading)
                            .font(.system(size: 13, weight: .medium))
                        // R2-106: CÙNG nhãn + thứ tự với Windows/Linux (ui-spec.md §1,
                        // test `labels_match_linux_settings_panel`).
                        Picker("", selection: $store.config.output_charset) {
                            Text(UiStrings.charsetLabels[0]).tag("unicode_precomposed")
                            Text(UiStrings.charsetLabels[1]).tag("unicode_decomposed")
                            Text(UiStrings.charsetLabels[2]).tag("tcvn3")
                            Text(UiStrings.charsetLabels[3]).tag("vni_windows")
                        }
                        .labelsHidden()
                        .policyLocked("output_charset")
                        .frame(maxWidth: .infinity)
                        .onChange(of: store.config.output_charset) { _ in persistAndNotify() }
                    }

                    // Kiểu gõ
                    HStack {
                        Text(UiStrings.lblMethod)
                            .frame(width: 80, alignment: .leading)
                            .font(.system(size: 13, weight: .medium))
                        Picker("", selection: $store.config.method) {
                            Text(UiStrings.methodLabels[0]).tag("telex")
                            Text(UiStrings.methodLabels[1]).tag("vni")
                            Text(UiStrings.methodLabels[2]).tag("viqr")
                            Text(UiStrings.methodLabels[3]).tag("simple_telex")
                        }
                        .labelsHidden()
                        .policyLocked("method")
                        .frame(maxWidth: .infinity)
                        .onChange(of: store.config.method) { _ in persistAndNotify() }
                    }

                    // Phím chuyển — CỐ ĐỊNH như Windows/Linux (ui-spec.md §1, parity
                    // checklist). R2-106: bỏ 3 lựa chọn riêng của macOS (Alt + Z / Caps
                    // Lock) — hai nền tảng kia không có, và Caps Lock trên IMK không chặn
                    // được trạng thái chữ hoa của hệ thống (đổi V/E kéo theo gõ HOA).
                    HStack(alignment: .center) {
                        Text(UiStrings.lblSwitchKey)
                            .frame(width: 80, alignment: .leading)
                            .font(.system(size: 13, weight: .medium))
                        Text(UiStrings.valSwitchKey)
                            .font(.system(size: 13))
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
                .frame(maxWidth: .infinity)

                // Right Column: Action Buttons
                VStack(spacing: 8) {
                    Button(action: {
                        persistAndNotify()
                        onClose?()
                    }) {
                        Label(UiStrings.btnClose, systemImage: "xmark.circle")
                            .frame(width: 100)
                    }
                    .keyboardShortcut(.defaultAction)
                    .help("Đóng cửa sổ cài đặt — TextVN VẪN CHẠY ở menu bar. Chọn Thoát TextVN trong menu bar để tắt hẳn.")

                    Button(action: {
                        withAnimation(.easeInOut(duration: 0.2)) {
                            isExpanded.toggle()
                        }
                    }) {
                        Label(isExpanded ? "<< Thu nhỏ" : "Mở rộng >>",
                              systemImage: isExpanded ? "chevron.up" : "chevron.down")
                            .frame(width: 100)
                    }
                    .help("Thu nhỏ/mở rộng bảng tuỳ chọn")

                    Button(action: {
                        store.resetToDefaults()
                        try? AutostartManager.shared.setAutostart(enabled: store.config.autostart)
                        persistAndNotify()
                    }) {
                        Label(UiStrings.btnDefaults, systemImage: "arrow.uturn.backward")
                            .frame(width: 100)
                    }
                    .help(UiStrings.tipDefaults)

                    Button(action: {
                        activeAlert = .about
                    }) {
                        Label(UiStrings.btnAbout, systemImage: "info.circle")
                            .frame(width: 100)
                    }
                    .help(UiStrings.tipAbout)


                    Button(action: {
                        showHelp()
                    }) {
                        Label(UiStrings.btnHelp, systemImage: "questionmark.circle")
                            .frame(width: 100)
                    }
                    .help("Cách gõ Telex/VNI, gõ tắt, phím tắt; mở Thảo luận / Báo lỗi trên GitHub")
                }
            }

            // MARK: - 2. Expanded Section
            if isExpanded {
                Divider()

                VStack(spacing: 12) {
                    // Group: Tùy chọn gõ
                    GroupBox(label: Text(UiStrings.grpTyping).font(.system(size: 12, weight: .semibold))) {
                        // Thứ tự + nhãn khớp ui-spec §1/§2 và Windows/Linux từng chữ
                        // (test `labels_match_all_platforms` trong tray đối chiếu cả
                        // SettingsView.swift lẫn settings_window.c).
                        VStack(alignment: .leading, spacing: 6) {
                            // Cùng nhãn + vị trí (đầu nhóm) như Windows/Linux; giá trị
                            // đọc/ghi trạng thái toàn cục trong AppDelegate (menu bar app).
                            Toggle(
                                UiStrings.chkVietnamese,
                                isOn: Binding(
                                    get: { (NSApp.delegate as? AppDelegate)?.vietnameseModeEnabled ?? true },
                                    set: { (NSApp.delegate as? AppDelegate)?.setVietnameseMode($0) }
                                )
                            )
                            Toggle(UiStrings.chkAutoRestoreEnglish, isOn: $store.config.auto_restore_english)
                                .policyLocked("auto_restore_english")
                                .onChange(of: store.config.auto_restore_english) { _ in persistAndNotify() }
                            Toggle(UiStrings.chkFreeMarking, isOn: $store.config.free_marking)
                                .policyLocked("free_marking")
                                .onChange(of: store.config.free_marking) { _ in persistAndNotify() }
                            Toggle(UiStrings.chkAutoCapitalize, isOn: $store.config.auto_capitalize)
                                .policyLocked("auto_capitalize")
                                .onChange(of: store.config.auto_capitalize) { _ in persistAndNotify() }
                            Toggle(UiStrings.chkQuickTelex, isOn: $store.config.quick_telex)
                                .policyLocked("quick_telex")
                                .onChange(of: store.config.quick_telex) { _ in persistAndNotify() }
                            // P6 (parity Windows/Linux): dự đoán văn bản opt-in —
                            // trước 0.2.50 thiếu toggle này làm dự đoán KHÔNG THỂ bật.
                            Toggle(UiStrings.chkSuggest, isOn: $store.config.suggest.enabled)
                                .policyLocked("suggest.enabled")
                            Toggle(UiStrings.chkEmojiInline, isOn: $store.config.suggest.emojiInline)
                                .policyLocked("suggest.emoji_inline")
                                .onChange(of: store.config.suggest.enabled) { _ in persistAndNotify() }
                            // P11: Math & Science (mặc định TẮT — math.enabled). Cùng nguồn với
                            // menu bar (configStore.config.math.enabled) nên 2 UI luôn khớp.
                            Toggle(UiStrings.nameMathScience, isOn: $store.config.math.enabled)
                                .policyLocked("math.enabled")
                                .onChange(of: store.config.math.enabled) { _ in persistAndNotify() }
                                .help("Gõ ký hiệu & công thức khoa học (leader `, lệnh \\can \\ps, Smart Paste). Mặc định TẮT, gõ thường không đổi.")
                            HStack {
                                Toggle(UiStrings.chkMacroViOff, isOn: $store.config.allow_macro_when_vi_off)
                                    .policyLocked("allow_macro_when_vi_off")
                                    .onChange(of: store.config.allow_macro_when_vi_off) { _ in persistAndNotify() }
                                Spacer()
                                // UI-MERGE (P0-11 §4 phương án A): MỘT nút mở MỘT sheet 2 tab.
                                Button {
                                    showWordsSheet = true
                                } label: {
                                    Label(UiStrings.btnWords, systemImage: "keyboard")
                                }
                                .font(.system(size: 11))
                                .help(UiStrings.btnWordsHint)
                            }
                            // Nhãn khớp ui-spec §2 + Linux/Windows (F3-8; thay toggle
                            // "Bỏ dấu kiểu mới" cũ gây nghĩa ngược).
                            HStack(spacing: 12) {
                                RadioButton(
                                    title: UiStrings.radioDiacriticNew,
                                    isSelected: store.config.diacritic_style == "new"
                                ) {
                                    store.config.diacritic_style = "new"
                                    persistAndNotify()
                                }
                                RadioButton(
                                    title: UiStrings.radioDiacriticOld,
                                    isSelected: store.config.diacritic_style == "old"
                                ) {
                                    store.config.diacritic_style = "old"
                                    persistAndNotify()
                                }
                            }
                            .policyLocked("diacritic_style")
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.vertical, 4)
                    }

                    // Group: Trợ lý ngữ pháp (AS-060 / parity-checklist §58)
                    GroupBox(label: Text(UiStrings.grpAssist).font(.system(size: 12, weight: .semibold))) {
                        VStack(alignment: .leading, spacing: 6) {
                            HStack {
                                Text(UiStrings.lblMode)
                                    .frame(width: 80, alignment: .leading)
                                    .font(.system(size: 12))
                                Picker("", selection: $store.config.assist.mode) {
                                    Text(UiStrings.assistModeLabels[0]).tag("off")
                                    Text(UiStrings.assistModeLabels[1]).tag("highlight")
                                    Text(UiStrings.assistModeLabels[2]).tag("autocorrect")
                                }
                                .labelsHidden()
                                .policyLocked("assist.mode")
                                .frame(maxWidth: .infinity)
                                .onChange(of: store.config.assist.mode) { newMode in
                                    // Một lựa chọn duy nhất (0.2.75): "Tự sửa lỗi an toàn" luôn sửa ở mức an toàn;
                                    // giữ `auto_fix` khớp chế độ cho bản cũ đọc cùng file.
                                    store.config.assist.auto_fix = newMode == "autocorrect" ? "safe" : "off"
                                    persistAndNotify()
                                }
                            }
                            Text(assistModeHint(store.config.assist.mode))
                                .font(.system(size: 11))
                                .foregroundColor(.secondary)
                                .lineLimit(1)
                            // Tự học (P7) + Dream RSI (P10) — cùng nhãn/thứ tự với Windows & Linux.
                            HStack {
                                Toggle(UiStrings.chkStyleProfile, isOn: Binding(
                                    get: { store.config.style_profile.effectiveEnabled },
                                    set: { newValue in
                                        store.config.style_profile.enabled = newValue
                                        store.config.style_profile.decided = true
                                        persistAndNotify()
                                    }
                                ))
                                    .policyLocked("style_profile.enabled")
                                Spacer()
                                Button {
                                    activeAlert = .clearLearned
                                } label: {
                                    Label(UiStrings.btnStyleClear, systemImage: "trash")
                                }
                                .help(UiStrings.confirmClearBody)
                                .disabled(!store.config.style_profile.hasLearnedData)
                            }
                            Text(store.config.style_profile.statsText)
                                .font(.system(size: 11))
                                .foregroundColor(.secondary)
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.vertical, 4)
                    }

                    // Group: Hệ thống
                    GroupBox(label: Text(UiStrings.grpSystem).font(.system(size: 12, weight: .semibold))) {
                        VStack(alignment: .leading, spacing: 6) {
                            Toggle(UiStrings.chkShowOnStart, isOn: $store.config.show_dialog_on_startup)
                                .policyLocked("show_dialog_on_startup")
                                .onChange(of: store.config.show_dialog_on_startup) { _ in persistAndNotify() }
                            Toggle("Khởi động cùng OS", isOn: $store.config.autostart)
                                .onChange(of: store.config.autostart) { newValue in
                                    guard !suppressAutostartChange else { return }
                                    do {
                                        try AutostartManager.shared.setAutostart(enabled: newValue)
                                        persistAndNotify()
                                    } catch {
                                        // Không ghi được SM/LaunchAgent → trả công tắc
                                        // về trạng thái THẬT thay vì "bật ảo"
                                        // (review F4-03).
                                        suppressAutostartChange = true
                                        store.config.autostart = !newValue
                                        suppressAutostartChange = false
                                        store.persist()
                                        activeAlert = .autostartFailed(error.localizedDescription)
                                    }
                                }
                            Toggle("Gõ không gạch chân (Non-preedit)", isOn: $store.config.non_preedit)
                                .onChange(of: store.config.non_preedit) { _ in persistAndNotify() }
                            Toggle("Chạy ngầm trong menu bar", isOn: $store.config.run_in_tray)
                                .onChange(of: store.config.run_in_tray) { _ in persistAndNotify() }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.vertical, 4)
                    }
                }
            }
        }
        .padding(14)
        .frame(
            width: Self.contentSize(expanded: isExpanded).width,
            height: Self.contentSize(expanded: isExpanded).height,
            alignment: .topLeading
        )
        .onChange(of: isExpanded) { expanded in onExpandedChange?(expanded) }
        .alert(item: $activeAlert) { $0.alert(store: store) }
        .sheet(isPresented: $showWordsSheet) {
            WordsTabsSheet(store: store)
        }
    }

    /// Mô tả một dòng cho từng chế độ trợ lý — CÙNG chữ với Windows/Linux (SF-9: sinh từ `data/ui/strings.toml`).
    private func assistModeHint(_ mode: String) -> String {
        switch mode {
        case "autocorrect":
            return UiStrings.assistModeHints[2]
        case "highlight":
            return UiStrings.assistModeHints[1]
        default:
            return UiStrings.assistModeHints[0]
        }
    }

    private func persistAndNotify() {
        store.persist()
        let ver = UInt64(Date().timeIntervalSince1970)
        IpcServer.shared.broadcastConfigReload(version: ver)
    }
}

// MARK: - Subviews & Controls

public struct RadioButton: View {
    public let title: String
    public let isSelected: Bool
    public let action: () -> Void

    public var body: some View {
        Button(action: action) {
            HStack(spacing: 4) {
                Image(systemName: isSelected ? "largecircle.fill.circle" : "circle")
                    .foregroundColor(isSelected ? .accentColor : .secondary)
                    .font(.system(size: 13))
                Text(title)
                    .font(.system(size: 12))
            }
        }
        .buttonStyle(.plain)
    }
}

/// UI-MERGE (P0-11 §4 phương án A): một sheet với `TabView` 2 tab — "Gõ tắt" và "Từ điển EN"
/// (tái nguyên 2 trình sửa hiện có, dữ liệu giữ nguyên `config.macros` / `config.english_words`).
public struct WordsTabsSheet: View {
    @ObservedObject public var store: ConfigStore
    @State private var tab: Int = 0

    public init(store: ConfigStore) {
        self.store = store
    }

    public var body: some View {
        TabView(selection: $tab) {
            MacroEditorSheet(store: store)
                .tabItem { Label(UiStrings.tabMacros, systemImage: "keyboard") }
                .tag(0)
            EnglishWordsSheet(store: store)
                .tabItem { Label(UiStrings.tabEnglishWords, systemImage: "character.book.closed") }
                .tag(1)
        }
        .frame(width: 560, height: 480)
    }
}

/// Từ điển EN của người dùng (0.2.13, parity với Windows "Từ điển EN..."):
/// từ trong danh sách được engine giữ nguyên khi gõ, kể cả khi fold trùng âm
/// tiết Việt thông dụng (cow→cơ chỉ giữ "cơ" nếu KHÔNG khai báo "cow").
/// Xem docs/specs/language-detection.md §2 (cấp 6c — quyết định tường minh).
public struct EnglishWordsSheet: View {
    @ObservedObject public var store: ConfigStore
    @Environment(\.dismiss) private var dismiss
    @State private var newWord: String = ""

    private func persistAndNotify() {
        store.persist()
        IpcServer.shared.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
    }

    public var body: some View {
        VStack(spacing: 12) {
            Text("Từ điển tiếng Anh")
                .font(.headline)
            Text("Mỗi mục là một từ bạn muốn TextVN giữ nguyên (ví dụ: text, list, cowork).")
                .font(.system(size: 11))
                .foregroundColor(.secondary)

            List {
                ForEach(store.config.english_words, id: \.self) { word in
                    HStack {
                        Text(word)
                            .font(.system(.body, design: .monospaced))
                        Spacer()
                        Button(action: {
                            store.config.english_words.removeAll { $0 == word }
                            persistAndNotify()
                        }) {
                            Image(systemName: "trash")
                                .foregroundColor(.red)
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
            .frame(height: 200)

            HStack(spacing: 8) {
                TextField("Thêm từ tiếng Anh", text: $newWord)
                Button("Thêm") {
                    let raw = newWord.trimmingCharacters(in: .whitespaces).lowercased()
                    let word = raw.filter { $0.isLetter && $0.isASCII }
                    // Vòng 16 (audit B13): cap 64 ký tự (IME_MAX_TEXT) — vượt
                    // giới hạn engine sẽ bị cắt im lặng khi restore.
                    if !word.isEmpty && word.count <= 64
                        && !store.config.english_words.contains(word) {
                        store.config.english_words.append(word)
                        newWord = ""
                        persistAndNotify()
                    }
                }
                .disabled(newWord.trimmingCharacters(in: .whitespaces).isEmpty)
            }

            HStack {
                Spacer()
                Button(UiStrings.btnClose) {
                    dismiss()
                }
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(16)
    }
}

public struct MacroEditorSheet: View {
    @ObservedObject public var store: ConfigStore
    @Environment(\.dismiss) private var dismiss
    @State private var newTrigger: String = ""
    @State private var newExpand: String = ""

    private var trimmedTrigger: String { newTrigger.trimmingCharacters(in: .whitespacesAndNewlines) }
    private var trimmedExpand: String { newExpand.trimmingCharacters(in: .whitespacesAndNewlines) }

    /// Lưu + phát `ConfigReload` để IMK nạp lại `config.macros`.
    /// `store.persist()` chỉ ghi file; nếu thiếu broadcast thì tiến trình IMK
    /// đang chạy giữ bảng gõ tắt cũ tới lần khởi động sau.
    private func persistAndNotify() {
        store.persist()
        IpcServer.shared.broadcastConfigReload(version: UInt64(Date().timeIntervalSince1970))
    }

    public var body: some View {
        VStack(spacing: 12) {
            Text("Bảng gõ tắt")
                .font(.headline)

            List {
                ForEach(store.config.macros) { macro in
                    HStack {
                        Text(macro.trigger)
                            .font(.system(.body, design: .monospaced))
                            .bold()
                            .frame(width: 80, alignment: .leading)
                        Text("➔")
                            .foregroundColor(.secondary)
                        Text(macro.expand)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        Button(action: {
                            store.config.macros.removeAll {
                                $0.trigger.caseInsensitiveCompare(macro.trigger) == .orderedSame
                            }
                            persistAndNotify()
                        }) {
                            Image(systemName: "trash")
                                .foregroundColor(.red)
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
            .frame(height: 180)

            HStack(spacing: 8) {
                TextField("Từ gõ tắt", text: $newTrigger)
                    .frame(width: 100)
                TextField("Cụm từ thay thế", text: $newExpand)
                Button("Thêm") {
                    // R2-50: cùng quy tắc Windows/Linux — không lưu mục engine sẽ cắt/bỏ.
                    guard MacroRules.validate(trigger: trimmedTrigger, expand: trimmedExpand) == nil
                    else { return }
                    store.config.macros = MacroRules.upsert(
                        MacroEntry(trigger: trimmedTrigger, expand: trimmedExpand),
                        into: store.config.macros
                    )
                    newTrigger = ""
                    newExpand = ""
                    persistAndNotify()
                }
                .disabled(MacroRules.validate(trigger: trimmedTrigger, expand: trimmedExpand) != nil)
            }
            // Chỉ báo lỗi khi đã gõ cả hai ô (ô trống chỉ cần làm mờ nút "Thêm").
            if !trimmedTrigger.isEmpty, !trimmedExpand.isEmpty,
               let problem = MacroRules.validate(trigger: trimmedTrigger, expand: trimmedExpand) {
                Text("Chưa thêm được: \(problem.message).")
                    .font(.caption)
                    .foregroundColor(.red)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }

            HStack {
                Text(UiStrings.lblMacroEndKey)
                Picker("", selection: $store.config.macro_trigger) {
                    Text("Tab").tag("tab")
                    Text("Space").tag("space")
                }
                .pickerStyle(.segmented)
                .frame(width: 140)
                .onChange(of: store.config.macro_trigger) { _ in persistAndNotify() }
                Spacer()
            }

            HStack {
                Spacer()
                Button(UiStrings.btnClose) {
                    dismiss()
                }
                .keyboardShortcut(.defaultAction)
            }
        }
        .padding(16)
        .frame(width: 420, height: 380)
    }
}
