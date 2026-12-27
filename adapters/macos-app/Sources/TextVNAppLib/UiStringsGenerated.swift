// SPDX-License-Identifier: GPL-3.0-or-later
// == GENERATED FILE — KHÔNG SỬA TAY ==
// Nguồn: data/ui/strings.toml + data/ui/settings_model.toml (digest FNV-1a 64 = 0x95ca1133e6e1d5ef) · sinh bằng `cargo xtask gen-ui` (SF-9, P0-6 §5b).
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

    static let tipClearLearned = "Xóa từ, cặp sửa và số liệu Dream RSI đã học trên máy này"

    static let lblMacroEndKey = "Bung gõ tắt bằng phím:"

    static let nameMathScience = "Math & Science"

    static let helpToggleWin = "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc bấm biểu tượng V/E ở khay hệ thống."

    static let helpToggleLinux = "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc bấm biểu tượng V/E trên thanh IBus/Fcitx5."

    static let helpToggleMac = "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc dùng menu TextVN ở thanh menu."

    static let helpTelex = "Telex: aa=â  aw=ă  ee=ê  oo=ô  ow=ơ  uw=ư  dd=đ;  s f r x j = sắc huyền hỏi ngã nặng;  z = xoá dấu."

    static let helpVni = "VNI: 1-5 = sắc huyền hỏi ngã nặng;  6 = mũ (â ê ô);  7 = móc (ơ ư);  8 = trăng (ă);  9 = đ;  0 = xoá dấu."

    static let helpQuickTelex = "Quick Telex: cc=ch  gg=gi  kk=kh  nn=ng  qq=qu  pp=ph  tt=th."

    static let helpMacro = "Gõ tắt: bấm [Gõ tắt & Từ điển...], mỗi dòng ghi  gõ tắt = nội dung; khi gõ, nhập chữ tắt rồi nhấn Tab (hoặc Space) để bung ra."

    static let helpTrayWin = "Ẩn vào khay: đóng cửa sổ này nhưng TextVN vẫn chạy nền (bộ gõ vẫn hoạt động); mở lại từ biểu tượng ở khay. Thoát: tắt hẳn TextVN."

    static let helpMathIntroWin = "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ hoặc chuột phải biểu tượng khay, mục Math & Science."

    static let helpMathIntroLinux = "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ trong cửa sổ này."

    static let helpMathIntroMac = "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ trong Cài đặt, hoặc menu bar."

    static let helpMathBody = "Khi TẮT: gõ Việt/Anh thường 100% không đổi. Khi BẬT: bấm phím dấu huyền (cạnh phím số 1) rồi a ra α, bấm rồi / ra phân số, hoặc gõ ‘\\can’ ‘\\ps’ ‘\\tp’; trong ‘$...$’ hoặc ‘\\text{...}’ bộ gõ tạm dừng bỏ dấu tiếng Việt. Phím tắt (Windows, macOS, Linux): Ctrl+Shift+M (bật/tắt Math & Science), Ctrl+Alt+M (đổi kiểu xuất), Ctrl+Alt+Space (bảng ký hiệu nhanh), Ctrl+Alt+V (dán công thức theo ứng dụng). Chi tiết: nút [Math & Science]."

    static let helpEmojiWin = "Emoji: Ctrl + Alt + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji]."

    static let helpEmojiLinux = "Emoji: Ctrl + Alt + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji]."

    static let helpEmojiMac = "Emoji: Control + Option + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji]."

    static let helpSetupWin = "Nếu chưa gõ được tiếng Việt (nhất là bản portable hoặc trên Windows 11 Enterprise 23H2/24H2+): bấm nút [Cài & bật TSF] ngay bên dưới để đăng ký lại, kích hoạt bộ gõ và xem nguyên nhân chi tiết từ register.log; sau đó chọn TextVN trong danh sách bộ gõ (Win + Space)."

    static let helpSetupLinux = "Nếu chưa gõ được tiếng Việt: bấm nút [Bật trong IBus/Fcitx5] ngay bên dưới (hoặc tự mở ibus-setup / fcitx5-configtool) để thêm TextVN vào danh sách bộ gõ, rồi đăng xuất và đăng nhập lại."

    static let helpSetupMac = "Nếu chưa gõ được tiếng Việt: bấm nút [Bật trong Nguồn nhập] ngay bên dưới (hoặc tự mở Cài đặt hệ thống > Bàn phím > Nguồn nhập) để thêm TextVN, rồi đăng xuất và đăng nhập lại."

    static let helpDiag = "Gặp lỗi (không gõ được dấu, lặp chữ, xung đột bộ gõ cũ...): bấm nút [Chẩn đoán & xuất log] ngay bên dưới — TextVN tự kiểm tra máy và lưu sẵn tệp chẩn đoán an toàn (không chứa chữ bạn gõ) để gửi báo lỗi."

    static let tipCloseWin = "Đóng cửa sổ này, TextVN VẪN CHẠY nền ở khay hệ thống và bộ gõ vẫn hoạt động. (Nút X và phím Esc cũng làm vậy.)"

    static let tipCloseLinux = "Đóng cửa sổ cài đặt — bộ gõ VẪN CHẠY (IBus/Fcitx5 chạy cùng phiên đăng nhập, không có gì để thoát)"

    static let tipCloseMac = "Đóng cửa sổ cài đặt — TextVN VẪN CHẠY ở menu bar. Chọn Thoát TextVN trong menu bar để tắt hẳn."

    static let tipExitWin = "Tắt hẳn TextVN, kể cả biểu tượng ở khay. Muốn giữ bộ gõ chạy nền thì bấm Ẩn vào khay."

    static let tipDiag = "Kiểm tra lỗi, xung đột bộ gõ và lưu sẵn tệp ZIP chẩn đoán an toàn (không chứa chữ bạn gõ)"

    static let tipMathGuide = "Xem hướng dẫn gõ ký hiệu và công thức"

    static let tipEmojiGuide = "Xem toàn bộ emoji và shortcode (bảng chọn Ctrl+Alt+E, gõ :smile:)"

    static let tipDiscuss = "Mở diễn đàn hỏi đáp trên GitHub"

    static let tipReport = "Mở trang gửi báo cáo sự cố trên GitHub"

    static let confirmClearBody = "Xóa toàn bộ từ, cặp sửa và số liệu Dream RSI đã học trên máy này? Việc này không hoàn tác được. Gõ tắt và từ điển EN của bạn được giữ nguyên."

    static let rsiLine = "Đã học: {words} từ · {corrections} cặp sửa  |  Dream RSI: tiết kiệm {pct}% số phím ({chars} ký tự)"

    static let rsiSelSuffix = " · SEL: {fixes} lỗi đã sửa"

    static let errSaveConfigTitle = "Không thể lưu cấu hình TextVN"

    static let errSaveConfigWin = "Thay đổi chưa được áp dụng. Kiểm tra dung lượng đĩa và quyền thư mục AppData rồi thử lại."

    static let errSaveConfigLinux = "Không ghi được cấu hình vào:\n{path}\n\nKiểm tra quyền ghi thư mục ~/.config/TextVN."

    static let hintMacros = "Mỗi dòng một mục: gõ tắt = nội dung (ví dụ: hd = hợp đồng). Nhấn Tab hoặc Space để bung.\nDòng bắt đầu bằng # là ghi chú. \\n trong nội dung = xuống dòng. Tối đa 64 ký tự."

    static let hintEnglishWords = "Mỗi dòng một từ tiếng Anh bạn muốn TextVN GIỮ NGUYÊN (ví dụ: text, list, cowork).\nDòng bắt đầu bằng # là ghi chú. Chỉ chữ cái a–z."

    static let hintEnglishWordsMac = "Mỗi mục là một từ bạn muốn TextVN giữ nguyên (ví dụ: text, list, cowork)."

    static let menuStateOn = "{name} (Đang bật)"

    static let menuStateOff = "{name} (Đang tắt)"

    static let menuToggleVi = "Bật gõ tiếng Việt"

    static let menuDiacritic = "Kiểu bỏ dấu"

    static let menuViForApp = "Bật tiếng Việt cho {app}"

    static let menuViForAppGlobalOff = "Bật tiếng Việt cho {app} (đang tắt toàn cục)"

    static let menuCharset = "Bảng mã"

    static let langVi = "Tiếng Việt"

    static let langEn = "Tiếng Anh"

    static let menuToggleTipLinux = "Bật/tắt tiếng Việt (Ctrl+Shift hoặc Ctrl+Shift+Space)"

    static let menuSettingsLinux = "Cài đặt TextVN…"

    static let tipSettingsLinux = "Mở bảng điều khiển TextVN"

    static let tipEmojiBrowserLinux = "Mở toàn bộ emoji theo nhóm (10×7) + khung chi tiết"

    static let tipModeViLinux = "Tiếng Việt (bấm để tắt)"

    static let tipModeEnLinux = "Tiếng Anh (bấm để bật)"

    static let menuQuit = "Thoát TextVN"

    static let menuHealthWin = "Sức khỏe / Trạng thái"

    static let menuHealthMac = "Sức khỏe hệ thống..."

    static let menuClients = "Clients kết nối: {n}"

    static let menuVersion = "Phiên bản: {version}"

    static let menuEmojiPickerWin = "Bảng Emoji (Ctrl+Alt+E)"

    static let menuEmojiBrowser = "Bảng Emoji đầy đủ..."

    static let tipTrayViWin = "TextVN - Tiếng Việt [V] (Tím)"

    static let tipTrayEnWin = "TextVN - English [E] (Xanh)"

    static let diagPrivacyNote = "Tệp đã tự động ẩn tên người dùng và KHÔNG chứa nội dung bạn gõ."

    static let diagAttachReport = "Hãy đính kèm tệp này khi mở báo lỗi tại:\n{url}"

    static let diagHighlightsTitle = "Phát hiện nhanh trên máy:"

    static let diagSummaryTitle = "TextVN {version} ({os}) — tóm tắt chẩn đoán (đã ẩn tên người dùng, không chứa nội dung gõ)"

    static let diagSummaryAttachment = "Tệp đính kèm: {file}"

    static let diagSummaryNone = "Phát hiện: không có cảnh báo/lỗi."

    static let diagSummaryFindings = "Phát hiện:"

    static let diagSummaryCopiedBody = "Đã chép tóm tắt (đã ẩn tên người dùng) vào clipboard — dán vào ô mô tả khi mở báo lỗi, rồi kéo thả tệp chẩn đoán vào."

    static let emojiSearchHint = "🔍 Gõ tìm emoji (cười, tim, fire, ok...)"

    static let emojiFooterItem = ":{code}:  ·  Enter chèn · Tab đổi nhóm · Esc đóng"

    static let emojiFooterDefault = "Enter chèn · 1-9 chọn nhanh · Tab đổi nhóm · Esc đóng"

    static let emojiNone = "Không tìm thấy emoji  ·  Esc đóng"

    static let emojiFooterClickItem = ":{code}:  ·  Click chèn · Chuột phải đóng"

    static let emojiFooterClickDefault = "Bảng Emoji TextVN  ·  Click chèn · Chuột phải đóng"

    static let emojiInlineMore = "Mở bảng emoji đầy đủ…"

    static let emojiCopied = "Đã chép {glyph} — dán bằng {paste}"

    static let emojiSearchIdleWin = "Emoji (Esc đóng)"

    static let macroEndSpace = "Kết thúc bằng Space"

    static let macroEndTab = "Kết thúc bằng Tab"

    static let chkAutostartWin = "Khởi động cùng Windows"

    static let chkAutostartMac = "Khởi động cùng OS"

    static let errAutostartMac = "Không đổi được 'Khởi động cùng OS'"

    static let overlayRepeatWord = "Lặp từ"

    static let overlayFixAll = "Sửa tất cả"

    static let assistTitleGrammar = "Lỗi ngữ pháp"

    static let assistTitleSpellGrammar = "Lỗi chính tả / ngữ pháp"

    static let assistPopupTitle = "TextVN — Trợ lý ngữ pháp"

    static let assistKeysHint = "↑/↓ chọn lỗi · Enter sửa · Alt+1…3 gợi ý · Esc đóng"

    static let assistKeysHintAll = "Ctrl+Space sửa hết · Alt+1…3 áp gợi ý · Ctrl+Shift+G chọn · Esc đóng"

    static let macroInvalidTitle = "Gõ tắt không hợp lệ"

    static let menuSimpleTelex = "Simple Telex"

    static let menuUninstallWin = "Gỡ TextVN"

    static let errSaveConfigMenu = "Không lưu được cấu hình — giữ nguyên trạng thái cũ"

    static let toastMathOn = "Đã bật Math & Science"

    static let toastMathOff = "Đã tắt Math & Science"

    static let toastAssistOn = "Đã bật Trợ lý ngữ pháp"

    static let toastAssistOff = "Đã tắt Trợ lý ngữ pháp"

    static let menuHookOnWin = "Bật chế độ tương thích (Hook; phiên này)"

    static let menuHookNeedsPkgWin = "Chế độ tương thích (cần gói Compatibility)"

    static let errClipboardBusyWin = "Clipboard đang bị ứng dụng khác giữ — thử lại sau."

    static let errCopyFailedWin = "Không copy được"

    static let errRegisterTsfTitleWin = "Không thể đăng ký TextVN TSF"

    static let errThreadWin = "Không khởi tạo được luồng nền. Vui lòng chạy thủ công: textvn-cli doctor --export auto"

    static let msgExportingDiagWin = "Đang xuất log chẩn đoán"

    static let msgInstallingTsfWin = "Đang cài & bật TSF"

    static let msgDiagBusyWin = "TextVN đang tạo tệp chẩn đoán ở nền. Vui lòng đợi vài giây."

    static let msgTsfBusyWin = "TextVN đang thực hiện đăng ký TSF ở nền. Vui lòng đợi vài giây để xem kết quả."

    static let errSpawnCliWin = "Không tạo được tiến trình nền để chạy textvn-cli. Thử lại sau."

    static let errTsfDllMissingWin = "Không tìm thấy textvn-tsf.dll"

    static let errExeDirWin = "Không xác định được thư mục chứa TextVN.exe."

    static let tsfProfileAddFailedWin = "không thêm được TextVN vào danh sách bàn phím"

    static let tsfPostCheckFailedWin = "hậu kiểm đăng ký TSF không đạt"

    static let tsfManualRegisterWin = "đăng ký TSF thủ công"

    static let tblMacrosMac = "Bảng gõ tắt"

    static let chkRunInMenubarMac = "Chạy ngầm trong menu bar"

    static let healthNotGrantedMac = "Chưa cấp"

    static let healthGrantedMac = "Đã cấp"

    static let healthNotActivatedMac = "Chưa kích hoạt"

    static let healthRunningMac = "Đang chạy (Online)"

    static let healthEnabledMac = "Đã bật"

    static let healthNoProcessMac = "không thấy tiến trình"

    static let btnAgreeMac = "Đồng ý"

    static let menuUninstallDotsMac = "Gỡ cài đặt TextVN..."

    static let chkNonPreeditMac = "Gõ không gạch chân (Non-preedit)"

    static let titleUninstallCancelledMac = "Chưa gỡ TextVN"

    static let titleUninstallIncompleteMac = "Gỡ TextVN chưa trọn vẹn"

    static let titleUninstalledMac = "Đã gỡ TextVN"

    static let titleUninstallFailedMac = "Không gỡ được TextVN"

    static let btnExpandMac = "Mở rộng >>"

    static let btnCollapseMac = "<< Thu nhỏ"

    static let tipTogglePanelMac = "Thu nhỏ/mở rộng bảng tuỳ chọn"

    static let lblAccessibilityMac = "Quyền Accessibility"

    static let titleHealthMac = "Sức khỏe hệ thống TextVN"

    static let btnAdd = "Thêm"

    static let btnAddEnglishWordMac = "Thêm từ tiếng Anh"

    static let lblEnglishDictMac = "Từ điển tiếng Anh"

    static let lblMacroTriggerMac = "Từ gõ tắt"

    static let lblMacroExpandMac = "Cụm từ thay thế"

    static let emojiSearchPlaceholderMac = "Tìm emoji (VI/EN)..."

    static let tsfOkTitleWin = "Đã cài & bật TextVN TSF"

    static let tsfOkBodyWin = "TextVN TSF đã đăng ký và kích hoạt thành công (chế độ tiếng Việt [V]).\n\nNếu ứng dụng đang mở sẵn chưa nhận bộ gõ, hãy nhấn Win + Space chọn TextVN hoặc mở lại ứng dụng đó."

    static let tsfManualTitleWin = "TextVN TSF đã đăng ký HKCU nhưng chưa kích hoạt được"

    static let tsfStoreRefusedWin = "Bản cài qua Microsoft Store không đăng ký TSF trực tiếp từ container gói.\nHãy dùng Win + Space chọn TextVN, hoặc cài bằng TextVN-setup-*-windows-x64-machine.exe."

    static let tsfExeUnknownWin = "Không xác định được thư mục cài đặt (current_exe lỗi). Hãy mở TextVN từ đúng thư mục đã cài/giải nén."

    static let tsfCliMissingWin = "Thiếu textvn-cli.exe cạnh TextVN.exe ({path}).\n\nGói cài/portable bị thiếu tệp — hãy tải lại gói đầy đủ rồi bấm [Cài & bật TSF] lại."

    static let tsfDllMissingWin = "Thiếu textvn-tsf.dll cạnh TextVN.exe ({dir}).\n\nGói cài/portable bị thiếu tệp — hãy giải nén đầy đủ cả thư mục zip (không chỉ kéo riêng TextVN.exe) rồi thử lại."

    static let tsfCliRunFailedWin = "Không chạy được textvn-cli.exe: {err}\n\nTrên Windows 11 Enterprise / SmartScreen: nếu bạn vừa tải gói .zip từ Internet, hãy bấm chuột phải vào tệp .zip → Properties → tích Unblock rồi giải nén lại (hoặc chạy PowerShell: Unblock-File -Path .\\* trong thư mục portable)."

    static let tsfRegisterFailedWin = "textvn-cli register thất bại (exit code {code}).\n"

    static let tsfActivateFailedWin = "TextVN đã ghi cấu hình cho tài khoản hiện tại, nhưng Windows chưa kích hoạt bộ gõ TSF. Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, việc này cần quyền quản trị (Administrator).\n\nTextVN tự xử lý khi bạn mở lại ứng dụng:\n- Tài khoản có quyền quản trị: TextVN hỏi UAC một lần, chép bộ gõ vào Program Files rồi bật TSF.\n- Tài khoản thường (máy công ty): TextVN tự gõ bằng chế độ tương thích (hook bàn phím, giống UniKey), không cần làm gì thêm.\n\nNếu giải nén từ tệp .zip tải trên mạng: bấm chuột phải tệp .zip → Properties → tích Unblock rồi giải nén lại."

    static let tsfNeedsAdminWin = "Windows chưa nhận bộ gõ TSF của TextVN trên tài khoản này: Windows chỉ cho dùng bộ gõ TSF đã cài cho cả máy, việc đó cần quyền quản trị (Administrator).\n\nBạn vẫn gõ tiếng Việt được: TextVN tự chuyển sang chế độ tương thích (hook bàn phím, giống UniKey) — không cần làm gì thêm. Tài khoản có quyền quản trị muốn dùng TSF: mở lại TextVN và đồng ý hộp thoại UAC một lần, TextVN sẽ chép bộ gõ vào Program Files."

    static let tsfLogDetailWin = "\n\nChi tiết từ register.log:\n"

    static let tsfLogUnreadableWin = "\n\nKhông đọc được register.log (file trống/thiếu quyền)."

    static let tsfLogFullWin = "\n\nLog đầy đủ: {path}"

    static let tsfLogNoAppdataWin = "\n\nKhông xác định được %LOCALAPPDATA% để đọc register.log."

    static let tsfAdviceAdminWin = "Windows yêu cầu quyền Administrator để đăng ký profile TSF ở phạm vi máy. Hãy dùng bộ cài TextVN-setup-*-windows-x64-machine.exe (cài vào Program Files); không nâng quyền trực tiếp cho file trong thư mục portable."

    static let tsfAdviceHklmWin = "Windows từ chối thêm bộ gõ chỉ đăng ký cho tài khoản này vào danh sách bàn phím (Windows chỉ nhận bộ gõ đăng ký cho cả máy).\nTextVN tự xử lý: tài khoản có quyền quản trị được hỏi UAC một lần để chép bộ gõ vào Program Files; tài khoản thường gõ bằng chế độ tương thích (hook bàn phím)."

    static let tsfAdviceNotRecognizedWin = "Đã ghi được HKCU nhưng Windows chưa nhận profile TSF; đây không phải lỗi quyền ghi HKCU — Windows chỉ nhận bộ gõ đăng ký cho cả máy (cần quyền quản trị). TextVN tự xử lý: có quyền quản trị thì hỏi UAC một lần và chép bộ gõ vào Program Files, không có thì gõ bằng chế độ tương thích (hook bàn phím)."

    static let tsfAdviceDeniedWin = "Windows từ chối ghi HKCU\\Software\\Classes\\CLSID cho tài khoản hiện tại.\nKiểm tra quyền tài khoản và chính sách bảo mật doanh nghiệp, sau đó mở Hướng dẫn › [Cài & bật TSF] thử lại."

    static let tsfAdviceDllWin = "Thiếu textvn-tsf.dll cạnh textvn-cli.exe.\nHãy cài lại bằng installer hoặc giải nén lại đầy đủ cả gói portable rồi thử lại."

    static let tsfAdviceDefaultWin = "Xem register.log (đường dẫn ở trên) để biết bước thất bại, và gửi kèm file log này khi báo lỗi. Bản portable hoặc bản cài riêng cho tài khoản: mở lại TextVN — có quyền quản trị thì đồng ý UAC một lần, không có thì TextVN gõ bằng chế độ tương thích (hook bàn phím)."

    static let uacBlockedNoticeWin = "Windows chưa kích hoạt bộ gõ TextVN cho tài khoản này: Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, việc này cần quyền quản trị (Administrator). Bản này không có chế độ tương thích (hook bàn phím) — bản Windows ARM64 chỉ dùng TSF.\n\nCách xử lý:\n1. Có quyền quản trị: cài TextVN cho mọi người dùng bằng bộ cài trên trang phát hành (cài vào Program Files, hỏi quyền quản trị một lần).\n2. Máy công ty không có quyền quản trị: nhờ bộ phận IT cài bộ cài trên. Sau đó mọi tài khoản trên máy chọn TextVN bằng Win + Space là gõ được.\n3. Xem chi tiết nguyên nhân: Bảng điều khiển › Hướng dẫn › [Cài & bật TSF] (register.log)."

    static let storeActivationNoticeWin = "Windows từ chối kích hoạt bộ gõ TextVN chỉ đăng ký cho tài khoản này. Bản TextVN từ Microsoft Store không đăng ký cho cả máy và không xin quyền Administrator.\n\nCách gõ được: chọn TextVN bằng Win+Space nếu Windows cho phép, hoặc cài TextVN cho mọi người dùng bằng bộ cài TextVN-setup-*-machine.exe (cài vào Program Files) từ trang phát hành của TextVN."

    static let machineRegisterAskWin = "Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, nên TextVN chưa gõ được bằng TSF trên tài khoản này.\n\nBấm OK để đăng ký bộ gõ cho cả máy (hiện hộp thoại quyền quản trị UAC MỘT lần; bản portable được chép vào Program Files trước). Đây là cách gõ tốt nhất, ổn định với mọi ứng dụng.\n\nBấm Cancel để gõ bằng chế độ tương thích (hook bàn phím, giống UniKey), không cần quyền quản trị."

    static let hookFallbackNoticeWin = "Windows chưa nhận bộ gõ TSF trên tài khoản này (cần quyền quản trị). TextVN đang gõ bằng chế độ tương thích (hook bàn phím): gõ tiếng Việt bình thường, không cần làm gì thêm."

    static let machineRegisterTimeoutWin = "hết thời gian chờ"

    static let machineRegisterIncompleteWin = "Đăng ký TextVN cho cả máy chưa hoàn tất ({code}).\n\nChi tiết: %LOCALAPPDATA%\\TextVN\\logs\\register.log. Trong lúc đó TextVN gõ bằng chế độ tương thích (hook bàn phím) nếu bản này có hook; lần mở sau TextVN sẽ hỏi lại."

    static let conflictBalloonTitleWin = "TextVN — phát hiện xung đột bộ gõ"

    static let tsfNotEnabledTitleWin = "TextVN — Chưa bật được bộ gõ TSF"

    static let tsfNotEnabledBodyWin = "Mở Bảng điều khiển › Hướng dẫn › [Cài & bật TSF] để thử lại và xem nguyên nhân chi tiết."

    static let ctrlShiftAskWin = "TextVN dùng Ctrl + Shift để chuyển gõ tiếng Việt / tiếng Anh (V/E).\n\nWindows đang dùng Ctrl + Shift để đổi bàn phím. Dành Ctrl + Shift cho TextVN? Windows vẫn đổi bàn phím bằng Win + Space.\n\nCó thể đổi lại bất cứ lúc nào trong Bảng điều khiển › 'Dành Ctrl + Shift cho TextVN'."

    static let alreadyRunningBodyWin = "Một bản TextVN khác đang chạy ở khay hệ thống (có thể ở thư mục khác hoặc chạy bằng quyền Administrator).\n\nHãy bấm chuột phải biểu tượng TextVN ở khay hệ thống › [Thoát] bản cũ trước khi mở bản portable mới này."

    static let alreadyRunningTitleWin = "TextVN đang chạy"

    static let pkgIdentityUnreadableWin = "Không đọc được thông tin gói (package identity)."

    static let pkgNameInvalidWin = "Tên gói không đúng dạng: {name}"

    static let pkgPfnInvalidWin = "Package family name không đúng dạng: {pfn}"

    static let pkgExeUnknownWin = "Không xác định được vị trí TextVN.exe."

    static let pkgDirUnknownWin = "Không xác định được thư mục gói."

    static let pkgNoUserprofileWin = "Thiếu biến môi trường USERPROFILE."

    static let pkgCopyToFailedWin = "Không chép được tệp TextVN ra {dir}: {err}"

    static let pkgStepFailedWin = "Không khởi chạy được bước cài đặt: {err}"

    static let pkgMissingFileWin = "Thiếu {path}"

    static let pkgStillPackagedWin = "Bước cài đặt vẫn chạy trong môi trường của gói MSIX: mọi đăng ký bộ gõ sẽ bị Windows ảo hoá và không có tác dụng, nên TextVN dừng lại."

    static let pkgInstallerPresentWin = "{dir} chứa trình gỡ của bộ cài TextVN — không cài đè."

    static let pkgCopyIntoFailedWin = "Không chép được TextVN vào {dir}: {err}"

    static let pkgStageWriteFailedWin = "Không ghi được stage.json: {err}"

    static let pkgLaunchFailedWin = "Không khởi chạy được TextVN: {err}"

    static let storeReportErrorWin = "TextVN (Microsoft Store) chưa khởi chạy được.\n\n{detail}\n\nHãy mở lại TextVN từ Start. Nếu vẫn lỗi, dùng bộ cài TextVN-setup-*.exe từ trang phát hành của TextVN."

    static let btnSetupWin = "Cài & bật TSF"

    static let tipSetupWin = "Đăng ký lại và kích hoạt bộ gõ tiếng Việt trên Windows (dùng khi chưa gõ được)"

    static let btnSetupLinux = "Bật trong IBus/Fcitx5"

    static let tipSetupLinux = "Mở công cụ cài đặt IBus hoặc Fcitx5 để thêm TextVN vào danh sách bộ gõ (dùng khi chưa gõ được)"

    static let errSetupToolTitleLinux = "Chưa tìm thấy công cụ cài đặt bộ gõ"

    static let errSetupToolBodyLinux = "Không thấy ibus-setup hay fcitx5-configtool. Hãy cài IBus hoặc Fcitx5, rồi thêm TextVN vào danh sách bộ gõ."

    static let btnSetupMac = "Bật trong Nguồn nhập"

    static let tipSetupMac = "Mở Cài đặt hệ thống › Bàn phím › Nguồn nhập để thêm TextVN (dùng khi chưa gõ được)"

    static let assistAutofixedWin = "Đã tự sửa {n} lỗi."

    static let assistMoreIssuesWin = "(+{n} lỗi khác)"

    static let assistAutofixedSentenceWin = "Đã tự sửa {n} lỗi trong câu (Ctrl+Z để hoàn tác trong 5 giây)"

    static let overlaySummaryMoreWin = "{total} lỗi trong câu vừa gõ (+{hidden} đoạn khác)"

    static let overlaySummaryNWin = "{total} lỗi trong câu vừa gõ"

    static let overlaySummaryOneWin = "1 lỗi trong câu vừa gõ"

    static let conflictMoreWin = "(+{n} xung đột khác)"

    static let conflictTailWin = " — có thể gây lặp chữ/mất dấu. Thoát bộ gõ cũ; chi tiết: chuột phải TextVN › Chẩn đoán & xuất log."

    static let diagReportTailWin = "\nMô tả lỗi: \nỨng dụng đang gõ: \nKết quả mong đợi: \n"

    static let toastMathTitleWin = "TextVN Math"

    static let toastMathOnHintWin = "Math & Science: Đã bật (phím dấu nháy ngược rồi a, \\can, =2+3=)"

    static let toastMathOffWin = "Math & Science: Đã tắt"

    static let mathModeAutoWin = "Tự động theo ứng dụng"

    static let mathModeNormalWin = "Unicode trực tiếp (α, √)"

    static let mathModeLatexWin = "LaTeX (\\alpha, \\frac{}{})"

    static let mathModeUnicodemathWin = "Word Equation (UnicodeMath)"

    static let mathModeToastWin = "Chế độ công thức: {label}"

    static let upgradeTitleWin = "TextVN đã cập nhật lên {current}"

    static let upgradeBodyWin = "Mở lại các ứng dụng đang mở (Zalo, VS Code, Word…) để dùng bản mới — ứng dụng mở trước khi cập nhật vẫn chạy bộ gõ bản {previous}."

    static let uninstallStoreAskWin = "Đây là bản TextVN từ Microsoft Store.\n\nGỡ đăng ký bộ gõ TextVN khỏi Windows, dọn các tệp TextVN đã chép ra ngoài gói và thoát? Sau đó Cài đặt › Ứng dụng sẽ mở để bạn gỡ TextVN. Cấu hình trong %APPDATA%\\TextVN được giữ lại."

    static let uninstallPortableAskWin = "Đây là bản TextVN chạy ngay (portable).\n\nGỡ đăng ký bộ gõ TextVN khỏi Windows và thoát? Sau đó bạn có thể xoá thư mục; cấu hình trong %APPDATA%\\TextVN được giữ lại."

    static let errOpenDirTitleLinux = "Không mở được thư mục"

    static let errOpenBrowserTitleLinux = "Không mở được trình duyệt"

    static let diagCliMissingTitleLinux = "Không tìm thấy CLI textvn"

    static let diagCliMissingBodyLinux = "Không tìm thấy lệnh ‘textvn’ để xuất log chẩn đoán.\nHãy chạy trong terminal: textvn doctor --export ~/textvn-diag.zip"

    static let diagExecErrorLinux = "Lỗi thực thi textvn doctor: {err}"

    static let diagUnknownLinux = "không rõ"

    static let diagExportFailedLinux = "textvn doctor --export trả lỗi:\n{err}"

    static let diagNoDetailLinux = "(không có chi tiết)"

    static let titlePanelLockedLinux = "TextVN - Bảng điều khiển ({lock})"

    static let macroInvalidTitleLinux = "Bảng gõ tắt chưa hợp lệ"

    static let macroInvalidBodyLinux = "Dòng {line}: {msg}."

    static let macroInvalidFallbackLinux = "không hợp lệ"

    static let wordsSaveFailedTitleLinux = "Lưu từ điển thất bại"

    static let wordsSaveFailedBodyLinux = "Không thể lưu từ điển. Kiểm tra quyền thư mục cấu hình rồi thử lại."

    static let configCorruptBodyLinux = "File cấu hình bị hỏng nên đang hiển thị giá trị mặc định. Lần lưu đầu tiên sẽ giữ bản cũ thành config.json.bak."

    static let emojiAuxQueryLinux = "🔍 {query}  (Enter chèn · Esc đóng)"

    static let emojiAuxBrowseLinux = "{icon} {name}  |  Gõ tìm · Tab nhóm · 1-9/Enter chèn"

    static let frontAppDefaultMac = "app hiện tại"

    static let trayTipMac = "TextVN - Bộ gõ tiếng Việt ({mode})"

    static let trayModeViMac = "Tiếng Việt [V]"

    static let trayModeEnMac = "Tiếng Anh [E]"

    static let menuAxGrantedMac = "✓ Quyền Accessibility (Đã cấp)"

    static let menuAxRequestMac = "⚠️ Yêu cầu quyền Accessibility..."

    static let axGrantedBodyMac = "TextVN đã được cấp đủ quyền Accessibility để tự động nhận diện ô nhập liệu an toàn."

    static let healthOffMac = "Tắt"

    static let heartbeatNoneMac = "chưa có (IMK chưa chạy hoặc bản cũ)"

    static let heartbeatLineMac = "pid {pid}, cập nhật {age}s trước{warn}"

    static let uninstallAskTitleMac = "Gỡ cài đặt TextVN?"

    static let uninstallAskBodyMac = "Thao tác này sẽ gỡ bỏ TextVN khỏi hệ thống.\n\nTheo quy tắc S9, cấu hình người dùng sẽ được bảo toàn nguyên vẹn trừ khi bạn chỉ định xóa."

    static let uninstallScriptMissingMac = "Không tìm thấy uninstall_macos.sh trong TextVN.app. Gỡ thủ công: xoá TextVN.app và TextVN-IM.app (~/Library/Input Methods hoặc /Library/Input Methods)."

    static let uninstallDoneMac = "TextVN đã được gỡ khỏi máy. Nếu TextVN vẫn còn trong danh sách nguồn nhập, hãy bỏ nó ở System Settings → Keyboard → Input Sources.\n\nCấu hình của bạn được giữ ở ~/Library/Application Support/TextVN (Rule S9)."

    static let uninstallCancelledMac = "Bạn đã huỷ yêu cầu quyền quản trị. TextVN được cài cho mọi người dùng nên cần quyền này để gỡ — chưa có gì bị xoá."

    static let uninstallIncompleteMac = "Một số thành phần chưa gỡ được:\n\n{log}"

    static let conflictInstalledMac = "{name} (đã cài)"

    static let conflictAppleViMac = "{mode} (đang bật — System Settings › Keyboard › Text Input › Edit… › nút −)"

    static let tipPrefsHelpMac = "Cách gõ Telex/VNI, gõ tắt, phím tắt; mở Thảo luận / Báo lỗi trên GitHub"

    static let tipMathMac = "Gõ ký hiệu & công thức khoa học (phím dấu huyền cạnh phím số 1, lệnh \\can \\ps \\tp, phím Ctrl+Shift+M / Ctrl+Alt+M / Ctrl+Alt+Space / Ctrl+Alt+V). Mặc định TẮT, gõ thường không đổi."

    static let macroProblemMac = "Chưa thêm được: {msg}."

    static let docpreviewTitleMac = "TextVN — Xem trước sửa chính tả & ngữ pháp"

    static let docTooLongMac = "Văn bản vượt quá giới hạn {limit} ký tự của TextVN."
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
