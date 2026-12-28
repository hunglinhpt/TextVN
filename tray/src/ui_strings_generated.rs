// SPDX-License-Identifier: GPL-3.0-or-later
// == GENERATED FILE — KHÔNG SỬA TAY ==
// Nguồn: data/ui/strings.toml + data/ui/settings_model.toml (digest FNV-1a 64 = 0x95ca1133e6e1d5ef) · sinh bằng `cargo xtask gen-ui` (SF-9, P0-6 §5b).
// Đổi chữ/cài đặt: sửa nguồn TOML rồi chạy lại `cargo xtask gen-ui`; `cargo xtask check-ui` (CI) fail nếu lệch.
//! Chữ UI & mô hình cài đặt dùng chung Windows/Linux/macOS (G22) — chỉ NỘI DUNG; vẽ UI vẫn native.
#![allow(dead_code)]

/// Thay chỗ giữ `{ten}` trong chữ có tham số: `ui_fmt(CHU, &[("ten", "An")])`.
pub fn ui_fmt(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (k, v) in args {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

pub const ABOUT_TAGLINE: &str = "Bộ gõ tiếng Việt thông minh, đa nền tảng (Windows, macOS, Linux)";

pub const ABOUT_DETAILS: [&str; 3] = [
    "Phát triển bởi: (C) 2026 Bui Hung Linh - LinhBH.CoM",
    "Giấy phép: GPL-3.0-or-later",
    "https://github.com/hunglinhpt/TextVN",
];

pub const URL_DISCUSSIONS: &str = "https://github.com/hunglinhpt/TextVN/discussions";

pub const URL_ISSUES: &str = "https://github.com/hunglinhpt/TextVN/issues";

pub const URL_MATH_GUIDE: &str =
    "https://github.com/hunglinhpt/TextVN/blob/main/docs/MATH_SCIENCE_GUIDE.md";

pub const URL_EMOJI_GUIDE: &str =
    "https://github.com/hunglinhpt/TextVN/blob/main/docs/EMOJI_GUIDE.md";

pub const EMOJI_BROWSER_USAGE: &str =
    "Gõ :smile: trong ô nhập · gõ : để gợi ý ngay khi gõ · Ctrl+Alt+E mở nhanh bảng này";

pub const METHOD_LABELS: [&str; 4] = ["Telex", "VNI", "VIQR", "Telex đơn giản"];

pub const CHARSET_LABELS: [&str; 4] = [
    "Unicode dựng sẵn",
    "Unicode tổ hợp",
    "TCVN3 (ABC)",
    "VNI Windows",
];

pub const ASSIST_MODE_LABELS: [&str; 3] = ["Tắt", "Chỉ gợi ý", "Tự sửa lỗi an toàn"];

pub const ASSIST_MODE_HINTS: [&str; 3] = [
    "Không kiểm tra ngữ pháp và chính tả.",
    "Dừng gõ 1 giây: hiện lỗi và gợi ý, bạn tự chọn sửa.",
    "Tự sửa lỗi chắc chắn khi hết câu; Ctrl+Z hoàn tác.",
];

pub const EMOJI_CATEGORY_ICONS: [&str; 8] = ["🕒", "😀", "👋", "❤️", "🐶", "🍜", "💻", "🎉"];

pub const EMOJI_CATEGORY_LABELS: [&str; 8] = [
    "Gần đây",
    "Cảm xúc",
    "Cử chỉ",
    "Biểu tượng",
    "Thiên nhiên",
    "Đồ ăn",
    "Công việc",
    "Hoạt động",
];

pub const SEL_PREVIEW_TITLE: &str = "TextVN — Kiểm tra & sửa văn bản bôi đen";

pub const SEL_PREVIEW_PROMPT: &str = "Chọn các thay đổi muốn áp dụng cho vùng bôi đen:";

pub const SEL_APPLY_SAFE: &str = "Áp dụng tất cả an toàn";

pub const SEL_APPLY_SELECTED: &str = "Áp dụng mục đã chọn";

pub const SEL_IGNORE: &str = "Bỏ qua thay đổi";

pub const SEL_STALE_CANCEL: &str = "Vùng chọn đã thay đổi — đã huỷ để an toàn";

pub const SEL_NO_ISSUES: &str = "Không phát hiện lỗi chính tả hay ngữ pháp";

pub const CHK_EMOJI_INLINE: &str = "Gợi ý emoji khi gõ :";

pub const BTN_WORDS: &str = "Gõ tắt & Từ điển...";

pub const BTN_WORDS_HINT: &str =
    "Gõ tắt (hd = hợp đồng) và từ tiếng Anh luôn giữ nguyên (text, cow) — 2 tab";

pub const TAB_MACROS: &str = "Gõ tắt";

pub const TAB_ENGLISH_WORDS: &str = "Từ điển EN";

pub const WORDS_WINDOW_TITLE: &str = "TextVN - Gõ tắt & Từ điển";

pub const POLICY_LOCKED_NOTE: &str =
    "Một số tuỳ chọn do quản trị viên của tổ chức thiết lập và không đổi được.";

pub const POLICY_LOCKED_TOOLTIP: &str = "Do quản trị viên thiết lập";

pub const TITLE_SETTINGS: &str = "TextVN - Bảng điều khiển";

pub const LBL_CHARSET: &str = "Bảng mã:";

pub const LBL_METHOD: &str = "Kiểu gõ:";

pub const CHK_VIETNAMESE: &str = "Bật gõ tiếng Việt";

pub const RADIO_DIACRITIC_NEW: &str = "Dấu mới (hoà, thuỷ)";

pub const RADIO_DIACRITIC_OLD: &str = "Dấu cũ (hòa, thủy)";

pub const CHK_AUTO_RESTORE_ENGLISH: &str = "Khôi phục từ tiếng Anh khi gõ sai";

pub const CHK_FREE_MARKING: &str = "Đặt dấu tự do";

pub const CHK_AUTO_CAPITALIZE: &str = "Tự viết hoa chữ đầu câu";

pub const CHK_QUICK_TELEX: &str = "Quick Telex (cc→ch, nn→ng…)";

pub const CHK_SUGGEST: &str = "Gợi ý hoàn tất từ (Tab / Ctrl+Space)";

pub const CHK_MACRO_VI_OFF: &str = "Gõ tắt cả khi tắt tiếng Việt";

pub const CHK_STYLE_PROFILE: &str = "Tự học từ và cách sửa bạn hay dùng (chỉ trên máy này)";

pub const BTN_STYLE_CLEAR: &str = "Xóa dữ liệu đã học";

pub const GRP_TYPING: &str = "Tùy chọn gõ";

pub const GRP_ASSIST: &str = "Trợ lý ngữ pháp";

pub const LBL_MODE: &str = "Chế độ:";

pub const TIP_ABOUT: &str = "Phiên bản và thông tin TextVN";

pub const TIP_DEFAULTS: &str = "Đặt mọi tuỳ chọn về mặc định (không xoá gõ tắt)";

pub const TITLE_ABOUT: &str = "Thông tin TextVN";

pub const CONFIRM_CLEAR_TITLE: &str = "Xóa dữ liệu đã học?";

pub const BTN_CANCEL: &str = "Hủy";

pub const TITLE_HELP: &str = "Hướng dẫn TextVN";

pub const TITLE_DIAG_FAILED: &str = "Không xuất được log chẩn đoán";

pub const TITLE_DIAG_RESULT: &str = "Kết quả chẩn đoán & xuất log TextVN";

pub const BTN_OPEN_REPORT_PAGE: &str = "Mở trang báo lỗi";

pub const BTN_CLOSE: &str = "Đóng";

pub const MENU_TYPING_MODE: &str = "Chế độ gõ";

pub const MENU_SETTINGS: &str = "Cài đặt...";

pub const MENU_DIAG_DOTS: &str = "Chẩn đoán & xuất log...";

pub const MENU_UNINSTALL: &str = "Gỡ cài đặt";

pub const GRP_CONTROL: &str = "Điều khiển";

pub const LBL_SWITCH_KEY: &str = "Phím chuyển:";

pub const VAL_SWITCH_KEY: &str = "Ctrl + Shift   (hoặc Ctrl + Shift + Space)";

pub const GRP_SYSTEM: &str = "Hệ thống";

pub const CHK_SHOW_ON_START: &str = "Bật hội thoại này khi khởi động";

pub const TIP_HELP: &str = "Cách gõ Telex/VNI, gõ tắt và các phím tắt";

pub const BTN_SAVE: &str = "Lưu";

pub const DIAG_EXPORTED_PREFIX: &str = "Đã xuất file chẩn đoán:";

pub const DIAG_TAG_ERROR: &str = "[LỖI]";

pub const DIAG_TAG_WARNING: &str = "[CẢNH BÁO]";

pub const DIAG_TAG_HINT: &str = "→ Gợi ý:";

pub const BTN_OPEN_ZIP_DIR: &str = "Mở thư mục tệp ZIP";

pub const BTN_COPY_SUMMARY: &str = "Copy tóm tắt lỗi";

pub const MSG_SUMMARY_COPIED: &str = "Đã copy tóm tắt lỗi";

pub const TITLE_EMOJI_BROWSER: &str = "TextVN - Bảng Emoji đầy đủ";

pub const BTN_FULL_DOC: &str = "Tài liệu đầy đủ";

pub const BTN_DELETE: &str = "Xóa";

pub const BTN_NO: &str = "Không";

pub const BTN_DISCUSS: &str = "Thảo luận";

pub const BTN_REPORT_BUG: &str = "Báo lỗi";

pub const BTN_DIAG: &str = "Chẩn đoán & xuất log";

pub const BTN_DEFAULTS: &str = "Mặc định";

pub const BTN_ABOUT: &str = "Thông tin";

pub const BTN_HELP: &str = "Hướng dẫn";

pub const TIP_CLEAR_LEARNED: &str = "Xóa từ, cặp sửa và số liệu Dream RSI đã học trên máy này";

pub const LBL_MACRO_END_KEY: &str = "Bung gõ tắt bằng phím:";

pub const NAME_MATH_SCIENCE: &str = "Math & Science";

pub const HELP_TOGGLE_WIN: &str =
    "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc bấm biểu tượng V/E ở khay hệ thống.";

pub const HELP_TOGGLE_LINUX: &str =
    "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc bấm biểu tượng V/E trên thanh IBus/Fcitx5.";

pub const HELP_TOGGLE_MAC: &str =
    "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc dùng menu TextVN ở thanh menu.";

pub const HELP_TELEX: &str =
    "Telex: aa=â  aw=ă  ee=ê  oo=ô  ow=ơ  uw=ư  dd=đ;  s f r x j = sắc huyền hỏi ngã nặng;  z = xoá dấu.";

pub const HELP_VNI: &str =
    "VNI: 1-5 = sắc huyền hỏi ngã nặng;  6 = mũ (â ê ô);  7 = móc (ơ ư);  8 = trăng (ă);  9 = đ;  0 = xoá dấu.";

pub const HELP_QUICK_TELEX: &str = "Quick Telex: cc=ch  gg=gi  kk=kh  nn=ng  qq=qu  pp=ph  tt=th.";

pub const HELP_MACRO: &str =
    "Gõ tắt: bấm [Gõ tắt & Từ điển...], mỗi dòng ghi  gõ tắt = nội dung; khi gõ, nhập chữ tắt rồi nhấn Tab (hoặc Space) để bung ra.";

pub const HELP_TRAY_WIN: &str =
    "Ẩn vào khay: đóng cửa sổ này nhưng TextVN vẫn chạy nền (bộ gõ vẫn hoạt động); mở lại từ biểu tượng ở khay. Thoát: tắt hẳn TextVN.";

pub const HELP_MATH_INTRO_WIN: &str =
    "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ hoặc chuột phải biểu tượng khay, mục Math & Science.";

pub const HELP_MATH_INTRO_LINUX: &str =
    "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ trong cửa sổ này.";

pub const HELP_MATH_INTRO_MAC: &str =
    "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ trong Cài đặt, hoặc menu bar.";

pub const HELP_MATH_BODY: &str =
    "Khi TẮT: gõ Việt/Anh thường 100% không đổi. Khi BẬT: bấm phím dấu huyền (cạnh phím số 1) rồi a ra α, bấm rồi / ra phân số, hoặc gõ ‘\\can’ ‘\\ps’ ‘\\tp’; trong ‘$...$’ hoặc ‘\\text{...}’ bộ gõ tạm dừng bỏ dấu tiếng Việt. Phím tắt (Windows, macOS, Linux): Ctrl+Shift+M (bật/tắt Math & Science), Ctrl+Alt+M (đổi kiểu xuất), Ctrl+Alt+Space (bảng ký hiệu nhanh), Ctrl+Alt+V (dán công thức theo ứng dụng). Chi tiết: nút [Math & Science].";

pub const HELP_EMOJI_WIN: &str =
    "Emoji: Ctrl + Alt + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji].";

pub const HELP_EMOJI_LINUX: &str =
    "Emoji: Ctrl + Alt + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji].";

pub const HELP_EMOJI_MAC: &str =
    "Emoji: Control + Option + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji].";

pub const HELP_SETUP_WIN: &str =
    "Nếu chưa gõ được tiếng Việt (nhất là bản portable hoặc trên Windows 11 Enterprise 23H2/24H2+): bấm nút [Cài & bật TSF] ngay bên dưới để đăng ký lại, kích hoạt bộ gõ và xem nguyên nhân chi tiết từ register.log; sau đó chọn TextVN trong danh sách bộ gõ (Win + Space).";

pub const HELP_SETUP_LINUX: &str =
    "Nếu chưa gõ được tiếng Việt: bấm nút [Bật trong IBus/Fcitx5] ngay bên dưới (hoặc tự mở ibus-setup / fcitx5-configtool) để thêm TextVN vào danh sách bộ gõ, rồi đăng xuất và đăng nhập lại.";

pub const HELP_SETUP_MAC: &str =
    "Nếu chưa gõ được tiếng Việt: bấm nút [Bật trong Nguồn nhập] ngay bên dưới (hoặc tự mở Cài đặt hệ thống > Bàn phím > Nguồn nhập) để thêm TextVN, rồi đăng xuất và đăng nhập lại.";

pub const HELP_DIAG: &str =
    "Gặp lỗi (không gõ được dấu, lặp chữ, xung đột bộ gõ cũ...): bấm nút [Chẩn đoán & xuất log] ngay bên dưới — TextVN tự kiểm tra máy và lưu sẵn tệp chẩn đoán an toàn (không chứa chữ bạn gõ) để gửi báo lỗi.";

pub const TIP_CLOSE_WIN: &str =
    "Đóng cửa sổ này, TextVN VẪN CHẠY nền ở khay hệ thống và bộ gõ vẫn hoạt động. (Nút X và phím Esc cũng làm vậy.)";

pub const TIP_CLOSE_LINUX: &str =
    "Đóng cửa sổ cài đặt — bộ gõ VẪN CHẠY (IBus/Fcitx5 chạy cùng phiên đăng nhập, không có gì để thoát)";

pub const TIP_CLOSE_MAC: &str =
    "Đóng cửa sổ cài đặt — TextVN VẪN CHẠY ở menu bar. Chọn Thoát TextVN trong menu bar để tắt hẳn.";

pub const TIP_EXIT_WIN: &str =
    "Tắt hẳn TextVN, kể cả biểu tượng ở khay. Muốn giữ bộ gõ chạy nền thì bấm Ẩn vào khay.";

pub const TIP_DIAG: &str =
    "Kiểm tra lỗi, xung đột bộ gõ và lưu sẵn tệp ZIP chẩn đoán an toàn (không chứa chữ bạn gõ)";

pub const TIP_MATH_GUIDE: &str = "Xem hướng dẫn gõ ký hiệu và công thức";

pub const TIP_EMOJI_GUIDE: &str =
    "Xem toàn bộ emoji và shortcode (bảng chọn Ctrl+Alt+E, gõ :smile:)";

pub const TIP_DISCUSS: &str = "Mở diễn đàn hỏi đáp trên GitHub";

pub const TIP_REPORT: &str = "Mở trang gửi báo cáo sự cố trên GitHub";

pub const CONFIRM_CLEAR_BODY: &str =
    "Xóa toàn bộ từ, cặp sửa và số liệu Dream RSI đã học trên máy này? Việc này không hoàn tác được. Gõ tắt và từ điển EN của bạn được giữ nguyên.";

pub const RSI_LINE: &str =
    "Đã học: {words} từ · {corrections} cặp sửa  |  Dream RSI: tiết kiệm {pct}% số phím ({chars} ký tự)";

pub const RSI_SEL_SUFFIX: &str = " · SEL: {fixes} lỗi đã sửa";

pub const ERR_SAVE_CONFIG_TITLE: &str = "Không thể lưu cấu hình TextVN";

pub const ERR_SAVE_CONFIG_WIN: &str =
    "Thay đổi chưa được áp dụng. Kiểm tra dung lượng đĩa và quyền thư mục AppData rồi thử lại.";

pub const ERR_SAVE_CONFIG_LINUX: &str =
    "Không ghi được cấu hình vào:\n{path}\n\nKiểm tra quyền ghi thư mục ~/.config/TextVN.";

pub const HINT_MACROS: &str =
    "Mỗi dòng một mục: gõ tắt = nội dung (ví dụ: hd = hợp đồng). Nhấn Tab hoặc Space để bung.\nDòng bắt đầu bằng # là ghi chú. \\n trong nội dung = xuống dòng. Tối đa 64 ký tự.";

pub const HINT_ENGLISH_WORDS: &str =
    "Mỗi dòng một từ tiếng Anh bạn muốn TextVN GIỮ NGUYÊN (ví dụ: text, list, cowork).\nDòng bắt đầu bằng # là ghi chú. Chỉ chữ cái a–z.";

pub const HINT_ENGLISH_WORDS_MAC: &str =
    "Mỗi mục là một từ bạn muốn TextVN giữ nguyên (ví dụ: text, list, cowork).";

pub const MENU_STATE_ON: &str = "{name} (Đang bật)";

pub const MENU_STATE_OFF: &str = "{name} (Đang tắt)";

pub const MENU_TOGGLE_VI: &str = "Bật gõ tiếng Việt";

pub const MENU_DIACRITIC: &str = "Kiểu bỏ dấu";

pub const MENU_VI_FOR_APP: &str = "Bật tiếng Việt cho {app}";

pub const MENU_VI_FOR_APP_GLOBAL_OFF: &str = "Bật tiếng Việt cho {app} (đang tắt toàn cục)";

pub const MENU_CHARSET: &str = "Bảng mã";

pub const LANG_VI: &str = "Tiếng Việt";

pub const LANG_EN: &str = "Tiếng Anh";

pub const MENU_TOGGLE_TIP_LINUX: &str = "Bật/tắt tiếng Việt (Ctrl+Shift hoặc Ctrl+Shift+Space)";

pub const MENU_SETTINGS_LINUX: &str = "Cài đặt TextVN…";

pub const TIP_SETTINGS_LINUX: &str = "Mở bảng điều khiển TextVN";

pub const TIP_EMOJI_BROWSER_LINUX: &str = "Mở toàn bộ emoji theo nhóm (10×7) + khung chi tiết";

pub const TIP_MODE_VI_LINUX: &str = "Tiếng Việt (bấm để tắt)";

pub const TIP_MODE_EN_LINUX: &str = "Tiếng Anh (bấm để bật)";

pub const MENU_QUIT: &str = "Thoát TextVN";

pub const MENU_HEALTH_WIN: &str = "Sức khỏe / Trạng thái";

pub const MENU_HEALTH_MAC: &str = "Sức khỏe hệ thống...";

pub const MENU_CLIENTS: &str = "Clients kết nối: {n}";

pub const MENU_VERSION: &str = "Phiên bản: {version}";

pub const MENU_EMOJI_PICKER_WIN: &str = "Bảng Emoji (Ctrl+Alt+E)";

pub const MENU_EMOJI_BROWSER: &str = "Bảng Emoji đầy đủ...";

pub const TIP_TRAY_VI_WIN: &str = "TextVN - Tiếng Việt [V] (Tím)";

pub const TIP_TRAY_EN_WIN: &str = "TextVN - English [E] (Xanh)";

pub const DIAG_PRIVACY_NOTE: &str =
    "Tệp đã tự động ẩn tên người dùng và KHÔNG chứa nội dung bạn gõ.";

pub const DIAG_ATTACH_REPORT: &str = "Hãy đính kèm tệp này khi mở báo lỗi tại:\n{url}";

pub const DIAG_HIGHLIGHTS_TITLE: &str = "Phát hiện nhanh trên máy:";

pub const DIAG_SUMMARY_TITLE: &str =
    "TextVN {version} ({os}) — tóm tắt chẩn đoán (đã ẩn tên người dùng, không chứa nội dung gõ)";

pub const DIAG_SUMMARY_ATTACHMENT: &str = "Tệp đính kèm: {file}";

pub const DIAG_SUMMARY_NONE: &str = "Phát hiện: không có cảnh báo/lỗi.";

pub const DIAG_SUMMARY_FINDINGS: &str = "Phát hiện:";

pub const DIAG_SUMMARY_COPIED_BODY: &str =
    "Đã chép tóm tắt (đã ẩn tên người dùng) vào clipboard — dán vào ô mô tả khi mở báo lỗi, rồi kéo thả tệp chẩn đoán vào.";

pub const EMOJI_SEARCH_HINT: &str = "🔍 Gõ tìm emoji (cười, tim, fire, ok...)";

pub const EMOJI_FOOTER_ITEM: &str = ":{code}:  ·  Enter chèn · Tab đổi nhóm · Esc đóng";

pub const EMOJI_FOOTER_DEFAULT: &str = "Enter chèn · 1-9 chọn nhanh · Tab đổi nhóm · Esc đóng";

pub const EMOJI_NONE: &str = "Không tìm thấy emoji  ·  Esc đóng";

pub const EMOJI_FOOTER_CLICK_ITEM: &str = ":{code}:  ·  Click chèn · Chuột phải đóng";

pub const EMOJI_FOOTER_CLICK_DEFAULT: &str = "Bảng Emoji TextVN  ·  Click chèn · Chuột phải đóng";

pub const EMOJI_INLINE_MORE: &str = "Mở bảng emoji đầy đủ…";

pub const EMOJI_COPIED: &str = "Đã chép {glyph} — dán bằng {paste}";

pub const EMOJI_SEARCH_IDLE_WIN: &str = "Emoji (Esc đóng)";

pub const MACRO_END_SPACE: &str = "Kết thúc bằng Space";

pub const MACRO_END_TAB: &str = "Kết thúc bằng Tab";

pub const CHK_AUTOSTART_WIN: &str = "Khởi động cùng Windows";

pub const CHK_AUTOSTART_MAC: &str = "Khởi động cùng OS";

pub const ERR_AUTOSTART_MAC: &str = "Không đổi được 'Khởi động cùng OS'";

pub const OVERLAY_REPEAT_WORD: &str = "Lặp từ";

pub const OVERLAY_FIX_ALL: &str = "Sửa tất cả";

pub const ASSIST_TITLE_GRAMMAR: &str = "Lỗi ngữ pháp";

pub const ASSIST_TITLE_SPELL_GRAMMAR: &str = "Lỗi chính tả / ngữ pháp";

pub const ASSIST_POPUP_TITLE: &str = "TextVN — Trợ lý ngữ pháp";

pub const ASSIST_KEYS_HINT: &str = "↑/↓ chọn lỗi · Enter sửa · Alt+1…3 gợi ý · Esc đóng";

pub const ASSIST_KEYS_HINT_ALL: &str =
    "Ctrl+Space sửa hết · Alt+1…3 áp gợi ý · Ctrl+Shift+G chọn · Esc đóng";

pub const MACRO_INVALID_TITLE: &str = "Gõ tắt không hợp lệ";

pub const MENU_SIMPLE_TELEX: &str = "Simple Telex";

pub const MENU_UNINSTALL_WIN: &str = "Gỡ TextVN";

pub const ERR_SAVE_CONFIG_MENU: &str = "Không lưu được cấu hình — giữ nguyên trạng thái cũ";

pub const TOAST_MATH_ON: &str = "Đã bật Math & Science";

pub const TOAST_MATH_OFF: &str = "Đã tắt Math & Science";

pub const TOAST_ASSIST_ON: &str = "Đã bật Trợ lý ngữ pháp";

pub const TOAST_ASSIST_OFF: &str = "Đã tắt Trợ lý ngữ pháp";

pub const MENU_HOOK_ON_WIN: &str = "Bật chế độ tương thích (Hook; phiên này)";

pub const MENU_HOOK_NEEDS_PKG_WIN: &str = "Chế độ tương thích (cần gói Compatibility)";

pub const ERR_CLIPBOARD_BUSY_WIN: &str = "Clipboard đang bị ứng dụng khác giữ — thử lại sau.";

pub const ERR_COPY_FAILED_WIN: &str = "Không copy được";

pub const ERR_REGISTER_TSF_TITLE_WIN: &str = "Không thể đăng ký TextVN TSF";

pub const ERR_THREAD_WIN: &str =
    "Không khởi tạo được luồng nền. Vui lòng chạy thủ công: textvn-cli doctor --export auto";

pub const MSG_EXPORTING_DIAG_WIN: &str = "Đang xuất log chẩn đoán";

pub const MSG_INSTALLING_TSF_WIN: &str = "Đang cài & bật TSF";

pub const MSG_DIAG_BUSY_WIN: &str = "TextVN đang tạo tệp chẩn đoán ở nền. Vui lòng đợi vài giây.";

pub const MSG_TSF_BUSY_WIN: &str =
    "TextVN đang thực hiện đăng ký TSF ở nền. Vui lòng đợi vài giây để xem kết quả.";

pub const ERR_SPAWN_CLI_WIN: &str =
    "Không tạo được tiến trình nền để chạy textvn-cli. Thử lại sau.";

pub const ERR_TSF_DLL_MISSING_WIN: &str = "Không tìm thấy textvn-tsf.dll";

pub const ERR_EXE_DIR_WIN: &str = "Không xác định được thư mục chứa TextVN.exe.";

pub const TSF_PROFILE_ADD_FAILED_WIN: &str = "không thêm được TextVN vào danh sách bàn phím";

pub const TSF_POST_CHECK_FAILED_WIN: &str = "hậu kiểm đăng ký TSF không đạt";

pub const TSF_MANUAL_REGISTER_WIN: &str = "đăng ký TSF thủ công";

pub const TBL_MACROS_MAC: &str = "Bảng gõ tắt";

pub const CHK_RUN_IN_MENUBAR_MAC: &str = "Chạy ngầm trong menu bar";

pub const HEALTH_NOT_GRANTED_MAC: &str = "Chưa cấp";

pub const HEALTH_GRANTED_MAC: &str = "Đã cấp";

pub const HEALTH_NOT_ACTIVATED_MAC: &str = "Chưa kích hoạt";

pub const HEALTH_RUNNING_MAC: &str = "Đang chạy (Online)";

pub const HEALTH_ENABLED_MAC: &str = "Đã bật";

pub const HEALTH_NO_PROCESS_MAC: &str = "không thấy tiến trình";

pub const BTN_AGREE_MAC: &str = "Đồng ý";

pub const MENU_UNINSTALL_DOTS_MAC: &str = "Gỡ cài đặt TextVN...";

pub const CHK_NON_PREEDIT_MAC: &str = "Gõ không gạch chân (Non-preedit)";

pub const TITLE_UNINSTALL_CANCELLED_MAC: &str = "Chưa gỡ TextVN";

pub const TITLE_UNINSTALL_INCOMPLETE_MAC: &str = "Gỡ TextVN chưa trọn vẹn";

pub const TITLE_UNINSTALLED_MAC: &str = "Đã gỡ TextVN";

pub const TITLE_UNINSTALL_FAILED_MAC: &str = "Không gỡ được TextVN";

pub const BTN_EXPAND_MAC: &str = "Mở rộng >>";

pub const BTN_COLLAPSE_MAC: &str = "<< Thu nhỏ";

pub const TIP_TOGGLE_PANEL_MAC: &str = "Thu nhỏ/mở rộng bảng tuỳ chọn";

pub const LBL_ACCESSIBILITY_MAC: &str = "Quyền Accessibility";

pub const TITLE_HEALTH_MAC: &str = "Sức khỏe hệ thống TextVN";

pub const BTN_ADD: &str = "Thêm";

pub const BTN_ADD_ENGLISH_WORD_MAC: &str = "Thêm từ tiếng Anh";

pub const LBL_ENGLISH_DICT_MAC: &str = "Từ điển tiếng Anh";

pub const LBL_MACRO_TRIGGER_MAC: &str = "Từ gõ tắt";

pub const LBL_MACRO_EXPAND_MAC: &str = "Cụm từ thay thế";

pub const EMOJI_SEARCH_PLACEHOLDER_MAC: &str = "Tìm emoji (VI/EN)...";

pub const TSF_OK_TITLE_WIN: &str = "Đã cài & bật TextVN TSF";

pub const TSF_OK_BODY_WIN: &str =
    "TextVN TSF đã đăng ký và kích hoạt thành công (chế độ tiếng Việt [V]).\n\nNếu ứng dụng đang mở sẵn chưa nhận bộ gõ, hãy nhấn Win + Space chọn TextVN hoặc mở lại ứng dụng đó.";

pub const TSF_MANUAL_TITLE_WIN: &str = "TextVN TSF đã đăng ký HKCU nhưng chưa kích hoạt được";

pub const TSF_STORE_REFUSED_WIN: &str =
    "Bản cài qua Microsoft Store không đăng ký TSF trực tiếp từ container gói.\nHãy dùng Win + Space chọn TextVN, hoặc cài bằng TextVN-setup-*-windows-x64-machine.exe.";

pub const TSF_EXE_UNKNOWN_WIN: &str =
    "Không xác định được thư mục cài đặt (current_exe lỗi). Hãy mở TextVN từ đúng thư mục đã cài/giải nén.";

pub const TSF_CLI_MISSING_WIN: &str =
    "Thiếu textvn-cli.exe cạnh TextVN.exe ({path}).\n\nGói cài/portable bị thiếu tệp — hãy tải lại gói đầy đủ rồi bấm [Cài & bật TSF] lại.";

pub const TSF_DLL_MISSING_WIN: &str =
    "Thiếu textvn-tsf.dll cạnh TextVN.exe ({dir}).\n\nGói cài/portable bị thiếu tệp — hãy giải nén đầy đủ cả thư mục zip (không chỉ kéo riêng TextVN.exe) rồi thử lại.";

pub const TSF_CLI_RUN_FAILED_WIN: &str =
    "Không chạy được textvn-cli.exe: {err}\n\nTrên Windows 11 Enterprise / SmartScreen: nếu bạn vừa tải gói .zip từ Internet, hãy bấm chuột phải vào tệp .zip → Properties → tích Unblock rồi giải nén lại (hoặc chạy PowerShell: Unblock-File -Path .\\* trong thư mục portable).";

pub const TSF_REGISTER_FAILED_WIN: &str = "textvn-cli register thất bại (exit code {code}).\n";

pub const TSF_ACTIVATE_FAILED_WIN: &str =
    "TextVN đã ghi cấu hình cho tài khoản hiện tại, nhưng Windows chưa kích hoạt bộ gõ TSF. Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, việc này cần quyền quản trị (Administrator).\n\nTextVN tự xử lý khi bạn mở lại ứng dụng:\n- Tài khoản có quyền quản trị: TextVN hỏi UAC một lần, chép bộ gõ vào Program Files rồi bật TSF.\n- Tài khoản thường (máy công ty): TextVN tự gõ bằng chế độ tương thích (hook bàn phím, giống UniKey), không cần làm gì thêm.\n\nNếu giải nén từ tệp .zip tải trên mạng: bấm chuột phải tệp .zip → Properties → tích Unblock rồi giải nén lại.";

pub const TSF_NEEDS_ADMIN_WIN: &str =
    "Windows chưa nhận bộ gõ TSF của TextVN trên tài khoản này: Windows chỉ cho dùng bộ gõ TSF đã cài cho cả máy, việc đó cần quyền quản trị (Administrator).\n\nBạn vẫn gõ tiếng Việt được: TextVN tự chuyển sang chế độ tương thích (hook bàn phím, giống UniKey) — không cần làm gì thêm. Tài khoản có quyền quản trị muốn dùng TSF: mở lại TextVN và đồng ý hộp thoại UAC một lần, TextVN sẽ chép bộ gõ vào Program Files.";

pub const TSF_LOG_DETAIL_WIN: &str = "\n\nChi tiết từ register.log:\n";

pub const TSF_LOG_UNREADABLE_WIN: &str =
    "\n\nKhông đọc được register.log (file trống/thiếu quyền).";

pub const TSF_LOG_FULL_WIN: &str = "\n\nLog đầy đủ: {path}";

pub const TSF_LOG_NO_APPDATA_WIN: &str =
    "\n\nKhông xác định được %LOCALAPPDATA% để đọc register.log.";

pub const TSF_ADVICE_ADMIN_WIN: &str =
    "Windows yêu cầu quyền Administrator để đăng ký profile TSF ở phạm vi máy. Hãy dùng bộ cài TextVN-setup-*-windows-x64-machine.exe (cài vào Program Files); không nâng quyền trực tiếp cho file trong thư mục portable.";

pub const TSF_ADVICE_HKLM_WIN: &str =
    "Windows từ chối thêm bộ gõ chỉ đăng ký cho tài khoản này vào danh sách bàn phím (Windows chỉ nhận bộ gõ đăng ký cho cả máy).\nTextVN tự xử lý: tài khoản có quyền quản trị được hỏi UAC một lần để chép bộ gõ vào Program Files; tài khoản thường gõ bằng chế độ tương thích (hook bàn phím).";

pub const TSF_ADVICE_NOT_RECOGNIZED_WIN: &str =
    "Đã ghi được HKCU nhưng Windows chưa nhận profile TSF; đây không phải lỗi quyền ghi HKCU — Windows chỉ nhận bộ gõ đăng ký cho cả máy (cần quyền quản trị). TextVN tự xử lý: có quyền quản trị thì hỏi UAC một lần và chép bộ gõ vào Program Files, không có thì gõ bằng chế độ tương thích (hook bàn phím).";

pub const TSF_ADVICE_DENIED_WIN: &str =
    "Windows từ chối ghi HKCU\\Software\\Classes\\CLSID cho tài khoản hiện tại.\nKiểm tra quyền tài khoản và chính sách bảo mật doanh nghiệp, sau đó mở Hướng dẫn › [Cài & bật TSF] thử lại.";

pub const TSF_ADVICE_DLL_WIN: &str =
    "Thiếu textvn-tsf.dll cạnh textvn-cli.exe.\nHãy cài lại bằng installer hoặc giải nén lại đầy đủ cả gói portable rồi thử lại.";

pub const TSF_ADVICE_DEFAULT_WIN: &str =
    "Xem register.log (đường dẫn ở trên) để biết bước thất bại, và gửi kèm file log này khi báo lỗi. Bản portable hoặc bản cài riêng cho tài khoản: mở lại TextVN — có quyền quản trị thì đồng ý UAC một lần, không có thì TextVN gõ bằng chế độ tương thích (hook bàn phím).";

pub const UAC_BLOCKED_NOTICE_WIN: &str =
    "Windows chưa kích hoạt bộ gõ TextVN cho tài khoản này: Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, việc này cần quyền quản trị (Administrator). Bản này không có chế độ tương thích (hook bàn phím) — bản Windows ARM64 chỉ dùng TSF.\n\nCách xử lý:\n1. Có quyền quản trị: cài TextVN cho mọi người dùng bằng bộ cài trên trang phát hành (cài vào Program Files, hỏi quyền quản trị một lần).\n2. Máy công ty không có quyền quản trị: nhờ bộ phận IT cài bộ cài trên. Sau đó mọi tài khoản trên máy chọn TextVN bằng Win + Space là gõ được.\n3. Xem chi tiết nguyên nhân: Bảng điều khiển › Hướng dẫn › [Cài & bật TSF] (register.log).";

pub const STORE_ACTIVATION_NOTICE_WIN: &str =
    "Windows từ chối kích hoạt bộ gõ TextVN chỉ đăng ký cho tài khoản này. Bản TextVN từ Microsoft Store không đăng ký cho cả máy và không xin quyền Administrator.\n\nCách gõ được: chọn TextVN bằng Win+Space nếu Windows cho phép, hoặc cài TextVN cho mọi người dùng bằng bộ cài TextVN-setup-*-machine.exe (cài vào Program Files) từ trang phát hành của TextVN.";

pub const MACHINE_REGISTER_ASK_WIN: &str =
    "Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, nên TextVN chưa gõ được bằng TSF trên tài khoản này.\n\nBấm OK để đăng ký bộ gõ cho cả máy (hiện hộp thoại quyền quản trị UAC MỘT lần; bản portable được chép vào Program Files trước). Đây là cách gõ tốt nhất, ổn định với mọi ứng dụng.\n\nBấm Cancel để gõ bằng chế độ tương thích (hook bàn phím, giống UniKey), không cần quyền quản trị.";

pub const HOOK_FALLBACK_NOTICE_WIN: &str =
    "Windows chưa nhận bộ gõ TSF trên tài khoản này (cần quyền quản trị). TextVN đang gõ bằng chế độ tương thích (hook bàn phím): gõ tiếng Việt bình thường, không cần làm gì thêm.";

pub const MACHINE_REGISTER_TIMEOUT_WIN: &str = "hết thời gian chờ";

pub const MACHINE_REGISTER_INCOMPLETE_WIN: &str =
    "Đăng ký TextVN cho cả máy chưa hoàn tất ({code}).\n\nChi tiết: %LOCALAPPDATA%\\TextVN\\logs\\register.log. Trong lúc đó TextVN gõ bằng chế độ tương thích (hook bàn phím) nếu bản này có hook; lần mở sau TextVN sẽ hỏi lại.";

pub const CONFLICT_BALLOON_TITLE_WIN: &str = "TextVN — phát hiện xung đột bộ gõ";

pub const TSF_NOT_ENABLED_TITLE_WIN: &str = "TextVN — Chưa bật được bộ gõ TSF";

pub const TSF_NOT_ENABLED_BODY_WIN: &str =
    "Mở Bảng điều khiển › Hướng dẫn › [Cài & bật TSF] để thử lại và xem nguyên nhân chi tiết.";

pub const CTRL_SHIFT_ASK_WIN: &str =
    "TextVN dùng Ctrl + Shift để chuyển gõ tiếng Việt / tiếng Anh (V/E).\n\nWindows đang dùng Ctrl + Shift để đổi bàn phím. Dành Ctrl + Shift cho TextVN? Windows vẫn đổi bàn phím bằng Win + Space.\n\nCó thể đổi lại bất cứ lúc nào trong Bảng điều khiển › 'Dành Ctrl + Shift cho TextVN'.";

pub const ALREADY_RUNNING_BODY_WIN: &str =
    "Một bản TextVN khác đang chạy ở khay hệ thống (có thể ở thư mục khác hoặc chạy bằng quyền Administrator).\n\nHãy bấm chuột phải biểu tượng TextVN ở khay hệ thống › [Thoát] bản cũ trước khi mở bản portable mới này.";

pub const ALREADY_RUNNING_TITLE_WIN: &str = "TextVN đang chạy";

pub const PKG_IDENTITY_UNREADABLE_WIN: &str = "Không đọc được thông tin gói (package identity).";

pub const PKG_NAME_INVALID_WIN: &str = "Tên gói không đúng dạng: {name}";

pub const PKG_PFN_INVALID_WIN: &str = "Package family name không đúng dạng: {pfn}";

pub const PKG_EXE_UNKNOWN_WIN: &str = "Không xác định được vị trí TextVN.exe.";

pub const PKG_DIR_UNKNOWN_WIN: &str = "Không xác định được thư mục gói.";

pub const PKG_NO_USERPROFILE_WIN: &str = "Thiếu biến môi trường USERPROFILE.";

pub const PKG_COPY_TO_FAILED_WIN: &str = "Không chép được tệp TextVN ra {dir}: {err}";

pub const PKG_STEP_FAILED_WIN: &str = "Không khởi chạy được bước cài đặt: {err}";

pub const PKG_MISSING_FILE_WIN: &str = "Thiếu {path}";

pub const PKG_STILL_PACKAGED_WIN: &str =
    "Bước cài đặt vẫn chạy trong môi trường của gói MSIX: mọi đăng ký bộ gõ sẽ bị Windows ảo hoá và không có tác dụng, nên TextVN dừng lại.";

pub const PKG_INSTALLER_PRESENT_WIN: &str = "{dir} chứa trình gỡ của bộ cài TextVN — không cài đè.";

pub const PKG_COPY_INTO_FAILED_WIN: &str = "Không chép được TextVN vào {dir}: {err}";

pub const PKG_STAGE_WRITE_FAILED_WIN: &str = "Không ghi được stage.json: {err}";

pub const PKG_LAUNCH_FAILED_WIN: &str = "Không khởi chạy được TextVN: {err}";

pub const STORE_REPORT_ERROR_WIN: &str =
    "TextVN (Microsoft Store) chưa khởi chạy được.\n\n{detail}\n\nHãy mở lại TextVN từ Start. Nếu vẫn lỗi, dùng bộ cài TextVN-setup-*.exe từ trang phát hành của TextVN.";

pub const BTN_SETUP_WIN: &str = "Cài & bật TSF";

pub const TIP_SETUP_WIN: &str =
    "Đăng ký lại và kích hoạt bộ gõ tiếng Việt trên Windows (dùng khi chưa gõ được)";

pub const BTN_SETUP_LINUX: &str = "Bật trong IBus/Fcitx5";

pub const TIP_SETUP_LINUX: &str =
    "Mở công cụ cài đặt IBus hoặc Fcitx5 để thêm TextVN vào danh sách bộ gõ (dùng khi chưa gõ được)";

pub const ERR_SETUP_TOOL_TITLE_LINUX: &str = "Chưa tìm thấy công cụ cài đặt bộ gõ";

pub const ERR_SETUP_TOOL_BODY_LINUX: &str =
    "Không thấy ibus-setup hay fcitx5-configtool. Hãy cài IBus hoặc Fcitx5, rồi thêm TextVN vào danh sách bộ gõ.";

pub const BTN_SETUP_MAC: &str = "Bật trong Nguồn nhập";

pub const TIP_SETUP_MAC: &str =
    "Mở Cài đặt hệ thống › Bàn phím › Nguồn nhập để thêm TextVN (dùng khi chưa gõ được)";

pub const ASSIST_AUTOFIXED_WIN: &str = "Đã tự sửa {n} lỗi.";

pub const ASSIST_MORE_ISSUES_WIN: &str = "(+{n} lỗi khác)";

pub const ASSIST_AUTOFIXED_SENTENCE_WIN: &str =
    "Đã tự sửa {n} lỗi trong câu (Ctrl+Z để hoàn tác trong 5 giây)";

pub const OVERLAY_SUMMARY_MORE_WIN: &str = "{total} lỗi trong câu vừa gõ (+{hidden} đoạn khác)";

pub const OVERLAY_SUMMARY_N_WIN: &str = "{total} lỗi trong câu vừa gõ";

pub const OVERLAY_SUMMARY_ONE_WIN: &str = "1 lỗi trong câu vừa gõ";

pub const CONFLICT_MORE_WIN: &str = "(+{n} xung đột khác)";

pub const CONFLICT_TAIL_WIN: &str =
    " — có thể gây lặp chữ/mất dấu. Thoát bộ gõ cũ; chi tiết: chuột phải TextVN › Chẩn đoán & xuất log.";

pub const DIAG_REPORT_TAIL_WIN: &str = "\nMô tả lỗi: \nỨng dụng đang gõ: \nKết quả mong đợi: \n";

pub const TOAST_MATH_TITLE_WIN: &str = "TextVN Math";

pub const TOAST_MATH_ON_HINT_WIN: &str =
    "Math & Science: Đã bật (phím dấu nháy ngược rồi a, \\can, =2+3=)";

pub const TOAST_MATH_OFF_WIN: &str = "Math & Science: Đã tắt";

pub const MATH_MODE_AUTO_WIN: &str = "Tự động theo ứng dụng";

pub const MATH_MODE_NORMAL_WIN: &str = "Unicode trực tiếp (α, √)";

pub const MATH_MODE_LATEX_WIN: &str = "LaTeX (\\alpha, \\frac{}{})";

pub const MATH_MODE_UNICODEMATH_WIN: &str = "Word Equation (UnicodeMath)";

pub const MATH_MODE_TOAST_WIN: &str = "Chế độ công thức: {label}";

pub const UPGRADE_TITLE_WIN: &str = "TextVN đã cập nhật lên {current}";

pub const UPGRADE_BODY_WIN: &str =
    "Mở lại các ứng dụng đang mở (Zalo, VS Code, Word…) để dùng bản mới — ứng dụng mở trước khi cập nhật vẫn chạy bộ gõ bản {previous}.";

pub const UNINSTALL_STORE_ASK_WIN: &str =
    "Đây là bản TextVN từ Microsoft Store.\n\nGỡ đăng ký bộ gõ TextVN khỏi Windows, dọn các tệp TextVN đã chép ra ngoài gói và thoát? Sau đó Cài đặt › Ứng dụng sẽ mở để bạn gỡ TextVN. Cấu hình trong %APPDATA%\\TextVN được giữ lại.";

pub const UNINSTALL_PORTABLE_ASK_WIN: &str =
    "Đây là bản TextVN chạy ngay (portable).\n\nGỡ đăng ký bộ gõ TextVN khỏi Windows và thoát? Sau đó bạn có thể xoá thư mục; cấu hình trong %APPDATA%\\TextVN được giữ lại.";

pub const ERR_OPEN_DIR_TITLE_LINUX: &str = "Không mở được thư mục";

pub const ERR_OPEN_BROWSER_TITLE_LINUX: &str = "Không mở được trình duyệt";

pub const DIAG_CLI_MISSING_TITLE_LINUX: &str = "Không tìm thấy CLI textvn";

pub const DIAG_CLI_MISSING_BODY_LINUX: &str =
    "Không tìm thấy lệnh ‘textvn’ để xuất log chẩn đoán.\nHãy chạy trong terminal: textvn doctor --export ~/textvn-diag.zip";

pub const DIAG_EXEC_ERROR_LINUX: &str = "Lỗi thực thi textvn doctor: {err}";

pub const DIAG_UNKNOWN_LINUX: &str = "không rõ";

pub const DIAG_EXPORT_FAILED_LINUX: &str = "textvn doctor --export trả lỗi:\n{err}";

pub const DIAG_NO_DETAIL_LINUX: &str = "(không có chi tiết)";

pub const TITLE_PANEL_LOCKED_LINUX: &str = "TextVN - Bảng điều khiển ({lock})";

pub const MACRO_INVALID_TITLE_LINUX: &str = "Bảng gõ tắt chưa hợp lệ";

pub const MACRO_INVALID_BODY_LINUX: &str = "Dòng {line}: {msg}.";

pub const MACRO_INVALID_FALLBACK_LINUX: &str = "không hợp lệ";

pub const WORDS_SAVE_FAILED_TITLE_LINUX: &str = "Lưu từ điển thất bại";

pub const WORDS_SAVE_FAILED_BODY_LINUX: &str =
    "Không thể lưu từ điển. Kiểm tra quyền thư mục cấu hình rồi thử lại.";

pub const CONFIG_CORRUPT_BODY_LINUX: &str =
    "File cấu hình bị hỏng nên đang hiển thị giá trị mặc định. Lần lưu đầu tiên sẽ giữ bản cũ thành config.json.bak.";

pub const EMOJI_AUX_QUERY_LINUX: &str = "🔍 {query}  (Enter chèn · Esc đóng)";

pub const EMOJI_AUX_BROWSE_LINUX: &str = "{icon} {name}  |  Gõ tìm · Tab nhóm · 1-9/Enter chèn";

pub const FRONT_APP_DEFAULT_MAC: &str = "app hiện tại";

pub const TRAY_TIP_MAC: &str = "TextVN - Bộ gõ tiếng Việt ({mode})";

pub const TRAY_MODE_VI_MAC: &str = "Tiếng Việt [V]";

pub const TRAY_MODE_EN_MAC: &str = "Tiếng Anh [E]";

pub const MENU_AX_GRANTED_MAC: &str = "✓ Quyền Accessibility (Đã cấp)";

pub const MENU_AX_REQUEST_MAC: &str = "⚠️ Yêu cầu quyền Accessibility...";

pub const AX_GRANTED_BODY_MAC: &str =
    "TextVN đã được cấp đủ quyền Accessibility để tự động nhận diện ô nhập liệu an toàn.";

pub const HEALTH_OFF_MAC: &str = "Tắt";

pub const HEARTBEAT_NONE_MAC: &str = "chưa có (IMK chưa chạy hoặc bản cũ)";

pub const HEARTBEAT_LINE_MAC: &str = "pid {pid}, cập nhật {age}s trước{warn}";

pub const UNINSTALL_ASK_TITLE_MAC: &str = "Gỡ cài đặt TextVN?";

pub const UNINSTALL_ASK_BODY_MAC: &str =
    "Thao tác này sẽ gỡ bỏ TextVN khỏi hệ thống.\n\nTheo quy tắc S9, cấu hình người dùng sẽ được bảo toàn nguyên vẹn trừ khi bạn chỉ định xóa.";

pub const UNINSTALL_SCRIPT_MISSING_MAC: &str =
    "Không tìm thấy uninstall_macos.sh trong TextVN.app. Gỡ thủ công: xoá TextVN.app và TextVN-IM.app (~/Library/Input Methods hoặc /Library/Input Methods).";

pub const UNINSTALL_DONE_MAC: &str =
    "TextVN đã được gỡ khỏi máy. Nếu TextVN vẫn còn trong danh sách nguồn nhập, hãy bỏ nó ở System Settings → Keyboard → Input Sources.\n\nCấu hình của bạn được giữ ở ~/Library/Application Support/TextVN (Rule S9).";

pub const UNINSTALL_CANCELLED_MAC: &str =
    "Bạn đã huỷ yêu cầu quyền quản trị. TextVN được cài cho mọi người dùng nên cần quyền này để gỡ — chưa có gì bị xoá.";

pub const UNINSTALL_INCOMPLETE_MAC: &str = "Một số thành phần chưa gỡ được:\n\n{log}";

pub const CONFLICT_INSTALLED_MAC: &str = "{name} (đã cài)";

pub const CONFLICT_APPLE_VI_MAC: &str =
    "{mode} (đang bật — System Settings › Keyboard › Text Input › Edit… › nút −)";

pub const TIP_PREFS_HELP_MAC: &str =
    "Cách gõ Telex/VNI, gõ tắt, phím tắt; mở Thảo luận / Báo lỗi trên GitHub";

pub const TIP_MATH_MAC: &str =
    "Gõ ký hiệu & công thức khoa học (phím dấu huyền cạnh phím số 1, lệnh \\can \\ps \\tp, phím Ctrl+Shift+M / Ctrl+Alt+M / Ctrl+Alt+Space / Ctrl+Alt+V). Mặc định TẮT, gõ thường không đổi.";

pub const MACRO_PROBLEM_MAC: &str = "Chưa thêm được: {msg}.";

pub const DOCPREVIEW_TITLE_MAC: &str = "TextVN — Xem trước sửa chính tả & ngữ pháp";

pub const DOC_TOO_LONG_MAC: &str = "Văn bản vượt quá giới hạn {limit} ký tự của TextVN.";

pub const METHOD_VALUES: [&str; 4] = ["telex", "vni", "viqr", "simple_telex"];

pub const OUTPUT_CHARSET_VALUES: [&str; 4] = [
    "unicode_precomposed",
    "unicode_decomposed",
    "tcvn3",
    "vni_windows",
];

pub const DIACRITIC_STYLE_VALUES: [&str; 2] = ["new", "old"];

pub const ASSIST_MODE_VALUES: [&str; 3] = ["off", "highlight", "autocorrect"];

pub const ASSIST_AUTO_FIX_VALUES: [&str; 2] = ["off", "safe"];

pub const ASSIST_IDLE_MS_DEFAULT: u32 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiSettingSpec {
    pub id: &'static str,
    pub group: &'static str,
    pub config_key: &'static str,
    pub kind: &'static str,
    pub default_val: &'static str,
    pub depends_on: &'static str,
}

pub const SETTINGS_MODEL: [UiSettingSpec; 18] = [
    UiSettingSpec {
        id: "method",
        group: "typing",
        config_key: "method",
        kind: "enum",
        default_val: "telex",
        depends_on: "",
    },
    UiSettingSpec {
        id: "output_charset",
        group: "typing",
        config_key: "output_charset",
        kind: "enum",
        default_val: "unicode_precomposed",
        depends_on: "",
    },
    UiSettingSpec {
        id: "diacritic_style",
        group: "typing",
        config_key: "diacritic_style",
        kind: "enum",
        default_val: "old",
        depends_on: "",
    },
    UiSettingSpec {
        id: "free_marking",
        group: "options",
        config_key: "free_marking",
        kind: "bool",
        default_val: "true",
        depends_on: "",
    },
    UiSettingSpec {
        id: "auto_restore_english",
        group: "options",
        config_key: "auto_restore_english",
        kind: "bool",
        default_val: "true",
        depends_on: "",
    },
    UiSettingSpec {
        id: "auto_capitalize",
        group: "options",
        config_key: "auto_capitalize",
        kind: "bool",
        default_val: "true",
        depends_on: "",
    },
    UiSettingSpec {
        id: "quick_telex",
        group: "options",
        config_key: "quick_telex",
        kind: "bool",
        default_val: "false",
        depends_on: "method=telex",
    },
    UiSettingSpec {
        id: "allow_macro_when_vi_off",
        group: "options",
        config_key: "allow_macro_when_vi_off",
        kind: "bool",
        default_val: "false",
        depends_on: "",
    },
    UiSettingSpec {
        id: "show_dialog_on_startup",
        group: "system",
        config_key: "show_dialog_on_startup",
        kind: "bool",
        default_val: "true",
        depends_on: "",
    },
    UiSettingSpec {
        id: "assist_mode",
        group: "assist",
        config_key: "assist.mode",
        kind: "enum",
        default_val: "highlight",
        depends_on: "",
    },
    UiSettingSpec {
        id: "assist_auto_fix",
        group: "assist",
        config_key: "assist.auto_fix",
        kind: "enum",
        default_val: "off",
        depends_on: "assist.mode=autocorrect",
    },
    UiSettingSpec {
        id: "assist_idle_ms",
        group: "assist",
        config_key: "assist.display.idle_ms",
        kind: "u32",
        default_val: "1000",
        depends_on: "",
    },
    UiSettingSpec {
        id: "suggest_enabled",
        group: "assist",
        config_key: "suggest.enabled",
        kind: "bool",
        default_val: "false",
        depends_on: "",
    },
    UiSettingSpec {
        id: "style_profile_enabled",
        group: "assist",
        config_key: "style_profile.enabled",
        kind: "bool",
        default_val: "true",
        depends_on: "",
    },
    UiSettingSpec {
        id: "math_enabled",
        group: "math",
        config_key: "math.enabled",
        kind: "bool",
        default_val: "false",
        depends_on: "",
    },
    UiSettingSpec {
        id: "math_sticky",
        group: "math",
        config_key: "math.sticky_math_mode",
        kind: "bool",
        default_val: "false",
        depends_on: "math.enabled=true",
    },
    UiSettingSpec {
        id: "math_altgr",
        group: "math",
        config_key: "math.altgr_enabled",
        kind: "bool",
        default_val: "false",
        depends_on: "math.enabled=true",
    },
    UiSettingSpec {
        id: "math_smart_paste",
        group: "math",
        config_key: "math.clipboard_smart_paste",
        kind: "bool",
        default_val: "true",
        depends_on: "math.enabled=true",
    },
];
