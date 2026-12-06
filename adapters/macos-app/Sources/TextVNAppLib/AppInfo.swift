// SPDX-License-Identifier: GPL-3.0-or-later
//! AppInfo — nguồn version hiển thị **duy nhất** của TextVN.app (R2 finding 2:
//! trước đây "0.1.0" hardcode rải rác ở About/Settings/Health → lệch sau bump).

import Foundation

enum AppInfo {
    /// CFBundleShortVersionString của bundle đang chạy; fallback hằng khi
    /// chạy trong swift test (Bundle.main không có Info.plist app).
    static let displayVersion: String =
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String
        ?? "0.2.110"

    /// Popup "Thông tin" — CÙNG nội dung trên Windows/Linux/macOS (SF-9: sinh từ
    /// `data/ui/strings.toml` → `UiStrings`). Hai popup macOS (Settings + menu bar) cùng đọc ở đây.
    static let aboutTagline = UiStrings.aboutTagline
    static let aboutDetails = UiStrings.aboutDetails.joined(separator: "\n")
    static var aboutTitle: String { "TextVN \(displayVersion)" }
    static var aboutMessage: String { "\(aboutTagline)\n\n\(aboutDetails)" }

    /// Trang Thảo luận / Báo lỗi / Math & Science — CÙNG URL trên Windows/Linux/macOS (sinh từ `data/ui/strings.toml`).
    static let discussionsUrl = UiStrings.urlDiscussions

    /// Nút **Báo lỗi** mở đúng issue tracker (khác Thảo luận): cùng URL trên cả 3 OS —
    /// khớp `<url type="bugtracker">` của AppStream metainfo.
    static let reportIssueUrl = UiStrings.urlIssues

    /// P11 — nút **Math & Science** trong cửa sổ "Hướng dẫn" mở đúng tài liệu guide.
    static let mathGuideUrl = UiStrings.urlMathGuide

    /// UI-HELP-2 — nút **Emoji** trong cửa sổ "Hướng dẫn" mở tài liệu toàn bộ emoji + shortcode (sinh từ danh mục).
    static let emojiGuideUrl = UiStrings.urlEmojiGuide
    /// SETUP-OS: mở Cài đặt hệ thống › Bàn phím (từ đó vào "Nguồn nhập" để thêm TextVN). Mã cũ `com.apple.preference.keyboard`
    /// vẫn được macOS 13+ chuyển hướng sang trang Bàn phím mới, nên một URL chạy cho mọi bản.
    static let inputSourcesSettingsUrl = "x-apple.systempreferences:com.apple.preference.keyboard"

    static let helpTitle = UiStrings.titleHelp
    /// Ghép đoạn từ data/ui/strings.toml (cùng nguồn Windows/Linux; đoạn riêng macOS có hậu tố Mac).
    static let helpText = [
        UiStrings.helpToggleMac,
        [UiStrings.helpTelex, UiStrings.helpVni, UiStrings.helpQuickTelex].joined(separator: "\n"),
        UiStrings.helpMacro,
        UiStrings.helpMathIntroMac + " " + UiStrings.helpMathBody,
        UiStrings.helpEmojiMac,
        UiStrings.helpSetupMac,
        UiStrings.helpDiag,
    ].joined(separator: "\n\n")
}
