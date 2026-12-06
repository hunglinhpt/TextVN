// SPDX-License-Identifier: GPL-3.0-or-later
// == GENERATED FILE — KHÔNG SỬA TAY ==
// Nguồn: data/ui/strings.toml + data/ui/settings_model.toml (digest FNV-1a 64 = 0x87057ee62268153c) · sinh bằng `cargo xtask gen-ui` (SF-9, P0-6 §5b).
// Đổi chữ/cài đặt: sửa nguồn TOML rồi chạy lại `cargo xtask gen-ui`; `cargo xtask check-ui` (CI) fail nếu lệch.
//! Chữ UI & mô hình cài đặt dùng chung Windows/Linux/macOS (G22) — chỉ NỘI DUNG; vẽ UI vẫn native.
#![allow(dead_code)]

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
