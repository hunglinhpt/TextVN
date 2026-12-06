// SPDX-License-Identifier: GPL-3.0-or-later
// == GENERATED FILE — KHÔNG SỬA TAY ==
// Nguồn: data/ui/strings.toml + data/ui/settings_model.toml (digest FNV-1a 64 = 0xf4dca54af1a799f0) · sinh bằng `cargo xtask gen-ui` (SF-9, P0-6 §5b).
// Đổi chữ/cài đặt: sửa nguồn TOML rồi chạy lại `cargo xtask gen-ui`; `cargo xtask check-ui` (CI) fail nếu lệch.

/// Chữ UI & mô hình cài đặt dùng chung Windows/Linux/macOS (G22) — chỉ NỘI DUNG; vẽ UI vẫn native.
enum UiStrings {
    /// Thay chỗ giữ `{ten}` trong chữ có tham số: `UiStrings.fmt(chu, ["ten": "An"])`.
    static func fmt(_ template: String, _ args: [String: String]) -> String {
        var out = template
        for (k, v) in args { out = out.replacingOccurrences(of: "{\(k)}", with: v) }
        return out
    }

    static let aboutTagline = "Bộ gõ tiếng Việt thông minh, đa nền tảng (Windows, macOS, Linux)"

    static let aboutDetails: [String] = [
        "Phát triển bởi: (C) 2026 Bui Hung Linh - LinhBH.CoM",
        "Giấy phép: GPL-3.0-or-later",
        "https://github.com/hunglinhpt/TextVN",
    ]

    static let urlDiscussions = "https://github.com/hunglinhpt/TextVN/discussions"

    static let urlIssues = "https://github.com/hunglinhpt/TextVN/issues"

    static let urlMathGuide = "https://github.com/hunglinhpt/TextVN/blob/main/docs/MATH_SCIENCE_GUIDE.md"

    static let urlEmojiGuide = "https://github.com/hunglinhpt/TextVN/blob/main/docs/EMOJI_GUIDE.md"

    static let emojiBrowserUsage = "Gõ :smile: trong ô nhập · gõ : để gợi ý ngay khi gõ · Ctrl+Alt+E mở nhanh bảng này"

    static let methodLabels: [String] = [
        "Telex",
        "VNI",
        "VIQR",
        "Telex đơn giản",
    ]

    static let charsetLabels: [String] = [
        "Unicode dựng sẵn",
        "Unicode tổ hợp",
        "TCVN3 (ABC)",
        "VNI Windows",
    ]

    static let assistModeLabels: [String] = [
        "Tắt",
        "Chỉ gợi ý",
        "Tự sửa lỗi an toàn",
    ]

    static let assistModeHints: [String] = [
        "Không kiểm tra ngữ pháp và chính tả.",
        "Dừng gõ 1 giây: hiện lỗi và gợi ý, bạn tự chọn sửa.",
        "Tự sửa lỗi chắc chắn khi hết câu; Ctrl+Z hoàn tác.",
    ]

    static let emojiCategoryIcons: [String] = [
        "🕒",
        "😀",
        "👋",
        "❤️",
        "🐶",
        "🍜",
        "💻",
        "🎉",
    ]

    static let emojiCategoryLabels: [String] = [
        "Gần đây",
        "Cảm xúc",
        "Cử chỉ",
        "Biểu tượng",
        "Thiên nhiên",
        "Đồ ăn",
        "Công việc",
        "Hoạt động",
    ]

    static let selPreviewTitle = "TextVN — Kiểm tra & sửa văn bản bôi đen"

    static let selPreviewPrompt = "Chọn các thay đổi muốn áp dụng cho vùng bôi đen:"

    static let selApplySafe = "Áp dụng tất cả an toàn"

    static let selApplySelected = "Áp dụng mục đã chọn"

    static let selIgnore = "Bỏ qua thay đổi"

    static let selStaleCancel = "Vùng chọn đã thay đổi — đã huỷ để an toàn"

    static let selNoIssues = "Không phát hiện lỗi chính tả hay ngữ pháp"

    static let chkEmojiInline = "Gợi ý emoji khi gõ :"

    static let btnWords = "Gõ tắt & Từ điển..."

    static let btnWordsHint = "Gõ tắt (hd = hợp đồng) và từ tiếng Anh luôn giữ nguyên (text, cow) — 2 tab"

    static let tabMacros = "Gõ tắt"

    static let tabEnglishWords = "Từ điển EN"

    static let wordsWindowTitle = "TextVN - Gõ tắt & Từ điển"

    static let policyLockedNote = "Một số tuỳ chọn do quản trị viên của tổ chức thiết lập và không đổi được."

    static let policyLockedTooltip = "Do quản trị viên thiết lập"

    static let titleSettings = "TextVN - Bảng điều khiển"

    static let lblCharset = "Bảng mã:"

    static let lblMethod = "Kiểu gõ:"

    static let chkVietnamese = "Bật gõ tiếng Việt"

    static let radioDiacriticNew = "Dấu mới (hoà, thuỷ)"

    static let radioDiacriticOld = "Dấu cũ (hòa, thủy)"

    static let chkAutoRestoreEnglish = "Khôi phục từ tiếng Anh khi gõ sai"

    static let chkFreeMarking = "Đặt dấu tự do"

    static let chkAutoCapitalize = "Tự viết hoa chữ đầu câu"

    static let chkQuickTelex = "Quick Telex (cc→ch, nn→ng…)"

    static let chkSuggest = "Gợi ý hoàn tất từ (Tab / Ctrl+Space)"

    static let chkMacroViOff = "Gõ tắt cả khi tắt tiếng Việt"

    static let chkStyleProfile = "Tự học từ và cách sửa bạn hay dùng (chỉ trên máy này)"

    static let btnStyleClear = "Xóa dữ liệu đã học"

    static let grpTyping = "Tùy chọn gõ"

    static let grpAssist = "Trợ lý ngữ pháp"

    static let lblMode = "Chế độ:"

    static let tipAbout = "Phiên bản và thông tin TextVN"

    static let tipDefaults = "Đặt mọi tuỳ chọn về mặc định (không xoá gõ tắt)"

    static let titleAbout = "Thông tin TextVN"

    static let confirmClearTitle = "Xóa dữ liệu đã học?"

    static let btnCancel = "Hủy"

    static let titleHelp = "Hướng dẫn TextVN"

    static let titleDiagFailed = "Không xuất được log chẩn đoán"

    static let titleDiagResult = "Kết quả chẩn đoán & xuất log TextVN"

    static let btnOpenReportPage = "Mở trang báo lỗi"

    static let btnClose = "Đóng"

    static let menuTypingMode = "Chế độ gõ"

    static let menuSettings = "Cài đặt..."

    static let menuDiagDots = "Chẩn đoán & xuất log..."

    static let menuUninstall = "Gỡ cài đặt"

    static let grpControl = "Điều khiển"

    static let lblSwitchKey = "Phím chuyển:"

    static let valSwitchKey = "Ctrl + Shift   (hoặc Ctrl + Shift + Space)"

    static let grpSystem = "Hệ thống"

    static let chkShowOnStart = "Bật hội thoại này khi khởi động"

    static let tipHelp = "Cách gõ Telex/VNI, gõ tắt và các phím tắt"

    static let btnSave = "Lưu"

    static let diagExportedPrefix = "Đã xuất file chẩn đoán:"

    static let diagTagError = "[LỖI]"

    static let diagTagWarning = "[CẢNH BÁO]"

    static let diagTagHint = "→ Gợi ý:"

    static let btnOpenZipDir = "Mở thư mục tệp ZIP"

    static let btnCopySummary = "Copy tóm tắt lỗi"

    static let msgSummaryCopied = "Đã copy tóm tắt lỗi"

    static let titleEmojiBrowser = "TextVN - Bảng Emoji đầy đủ"

    static let btnFullDoc = "Tài liệu đầy đủ"

    static let btnDelete = "Xóa"

    static let btnNo = "Không"

    static let btnDiscuss = "Thảo luận"

    static let btnReportBug = "Báo lỗi"

    static let btnDiag = "Chẩn đoán & xuất log"

    static let btnDefaults = "Mặc định"

    static let btnAbout = "Thông tin"

    static let btnHelp = "Hướng dẫn"

    static let confirmClearBody = "Xóa từ, cặp sửa và số liệu Dream RSI đã học trên máy này"

    static let lblMacroEndKey = "Bung gõ tắt bằng phím:"

    static let nameMathScience = "Math & Science"
}

struct UiSettingSpec: Equatable {
    let id: String
    let group: String
    let configKey: String
    let kind: String
    let defaultVal: String
    let dependsOn: String
}

enum UiSettingsModel {
    static let methodValues: [String] = ["telex", "vni", "viqr", "simple_telex"]
    static let outputCharsetValues: [String] = ["unicode_precomposed", "unicode_decomposed", "tcvn3", "vni_windows"]
    static let diacriticStyleValues: [String] = ["new", "old"]
    static let assistModeValues: [String] = ["off", "highlight", "autocorrect"]
    static let assistAutoFixValues: [String] = ["off", "safe"]
    static let assistIdleMsDefault: Int = 1000
    static let settingsModel: [UiSettingSpec] = [
        UiSettingSpec(id: "method", group: "typing", configKey: "method", kind: "enum", defaultVal: "telex", dependsOn: ""),
        UiSettingSpec(id: "output_charset", group: "typing", configKey: "output_charset", kind: "enum", defaultVal: "unicode_precomposed", dependsOn: ""),
        UiSettingSpec(id: "diacritic_style", group: "typing", configKey: "diacritic_style", kind: "enum", defaultVal: "old", dependsOn: ""),
        UiSettingSpec(id: "free_marking", group: "options", configKey: "free_marking", kind: "bool", defaultVal: "true", dependsOn: ""),
        UiSettingSpec(id: "auto_restore_english", group: "options", configKey: "auto_restore_english", kind: "bool", defaultVal: "true", dependsOn: ""),
        UiSettingSpec(id: "auto_capitalize", group: "options", configKey: "auto_capitalize", kind: "bool", defaultVal: "true", dependsOn: ""),
        UiSettingSpec(id: "quick_telex", group: "options", configKey: "quick_telex", kind: "bool", defaultVal: "false", dependsOn: "method=telex"),
        UiSettingSpec(id: "allow_macro_when_vi_off", group: "options", configKey: "allow_macro_when_vi_off", kind: "bool", defaultVal: "false", dependsOn: ""),
        UiSettingSpec(id: "show_dialog_on_startup", group: "system", configKey: "show_dialog_on_startup", kind: "bool", defaultVal: "true", dependsOn: ""),
        UiSettingSpec(id: "assist_mode", group: "assist", configKey: "assist.mode", kind: "enum", defaultVal: "highlight", dependsOn: ""),
        UiSettingSpec(id: "assist_auto_fix", group: "assist", configKey: "assist.auto_fix", kind: "enum", defaultVal: "off", dependsOn: "assist.mode=autocorrect"),
        UiSettingSpec(id: "assist_idle_ms", group: "assist", configKey: "assist.display.idle_ms", kind: "u32", defaultVal: "1000", dependsOn: ""),
        UiSettingSpec(id: "suggest_enabled", group: "assist", configKey: "suggest.enabled", kind: "bool", defaultVal: "false", dependsOn: ""),
        UiSettingSpec(id: "style_profile_enabled", group: "assist", configKey: "style_profile.enabled", kind: "bool", defaultVal: "true", dependsOn: ""),
        UiSettingSpec(id: "math_enabled", group: "math", configKey: "math.enabled", kind: "bool", defaultVal: "false", dependsOn: ""),
        UiSettingSpec(id: "math_sticky", group: "math", configKey: "math.sticky_math_mode", kind: "bool", defaultVal: "false", dependsOn: "math.enabled=true"),
        UiSettingSpec(id: "math_altgr", group: "math", configKey: "math.altgr_enabled", kind: "bool", defaultVal: "false", dependsOn: "math.enabled=true"),
        UiSettingSpec(id: "math_smart_paste", group: "math", configKey: "math.clipboard_smart_paste", kind: "bool", defaultVal: "true", dependsOn: "math.enabled=true"),
    ]
}
