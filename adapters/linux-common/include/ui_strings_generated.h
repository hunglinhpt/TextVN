// SPDX-License-Identifier: GPL-3.0-or-later
// == GENERATED FILE — KHÔNG SỬA TAY ==
// Nguồn: data/ui/strings.toml + data/ui/settings_model.toml (digest FNV-1a 64 = 0xf4dca54af1a799f0) · sinh bằng `cargo xtask gen-ui` (SF-9, P0-6 §5b).
// Đổi chữ/cài đặt: sửa nguồn TOML rồi chạy lại `cargo xtask gen-ui`; `cargo xtask check-ui` (CI) fail nếu lệch.
/* Chữ UI & mô hình cài đặt dùng chung Windows/Linux/macOS (G22). Macro chuỗi/giá trị
 * (vd `TV_UI_ABOUT_TAGLINE "\n\n" TV_UI_ABOUT_DETAILS_0`) — không thêm tệp .c vào build. */
#ifndef TEXTVN_UI_STRINGS_GENERATED_H
#define TEXTVN_UI_STRINGS_GENERATED_H

#include <stdarg.h>
#include <stddef.h>
#include <string.h>

/* Thay chỗ giữ `{ten}` trong chữ có tham số: tv_ui_fmt(out, cap, TV_UI_X, "ten", giatri, ..., NULL).
 * Chỗ giữ lạ để nguyên, tham số thừa bỏ qua, luôn kết thúc NUL; trả độ dài đã ghi. */
static inline size_t tv_ui_fmt(char *out, size_t cap, const char *tpl, ...) {
    size_t n = 0;
    if (cap == 0) return 0;
    while (*tpl && n + 1 < cap) {
        if (*tpl == '{') {
            const char *end = strchr(tpl, '}');
            if (end) {
                size_t klen = (size_t)(end - tpl - 1);
                const char *val = NULL;
                va_list ap;
                va_start(ap, tpl);
                for (const char *k = va_arg(ap, const char *); k; k = va_arg(ap, const char *)) {
                    const char *v = va_arg(ap, const char *);
                    if (strlen(k) == klen && strncmp(k, tpl + 1, klen) == 0) { val = v; break; }
                }
                va_end(ap);
                if (val) {
                    for (; *val && n + 1 < cap; ++val) out[n++] = *val;
                    tpl = end + 1;
                    continue;
                }
            }
        }
        out[n++] = *tpl++;
    }
    out[n] = '\0';
    return n;
}

#define TV_UI_ABOUT_TAGLINE "Bộ gõ tiếng Việt thông minh, đa nền tảng (Windows, macOS, Linux)"

#define TV_UI_ABOUT_DETAILS_COUNT 3
#define TV_UI_ABOUT_DETAILS_0 "Phát triển bởi: (C) 2026 Bui Hung Linh - LinhBH.CoM"
#define TV_UI_ABOUT_DETAILS_1 "Giấy phép: GPL-3.0-or-later"
#define TV_UI_ABOUT_DETAILS_2 "https://github.com/hunglinhpt/TextVN"

#define TV_UI_URL_DISCUSSIONS "https://github.com/hunglinhpt/TextVN/discussions"

#define TV_UI_URL_ISSUES "https://github.com/hunglinhpt/TextVN/issues"

#define TV_UI_URL_MATH_GUIDE "https://github.com/hunglinhpt/TextVN/blob/main/docs/MATH_SCIENCE_GUIDE.md"

#define TV_UI_URL_EMOJI_GUIDE "https://github.com/hunglinhpt/TextVN/blob/main/docs/EMOJI_GUIDE.md"

#define TV_UI_EMOJI_BROWSER_USAGE "Gõ :smile: trong ô nhập · gõ : để gợi ý ngay khi gõ · Ctrl+Alt+E mở nhanh bảng này"

#define TV_UI_METHOD_LABELS_COUNT 4
#define TV_UI_METHOD_LABELS_0 "Telex"
#define TV_UI_METHOD_LABELS_1 "VNI"
#define TV_UI_METHOD_LABELS_2 "VIQR"
#define TV_UI_METHOD_LABELS_3 "Telex đơn giản"

#define TV_UI_CHARSET_LABELS_COUNT 4
#define TV_UI_CHARSET_LABELS_0 "Unicode dựng sẵn"
#define TV_UI_CHARSET_LABELS_1 "Unicode tổ hợp"
#define TV_UI_CHARSET_LABELS_2 "TCVN3 (ABC)"
#define TV_UI_CHARSET_LABELS_3 "VNI Windows"

#define TV_UI_ASSIST_MODE_LABELS_COUNT 3
#define TV_UI_ASSIST_MODE_LABELS_0 "Tắt"
#define TV_UI_ASSIST_MODE_LABELS_1 "Chỉ gợi ý"
#define TV_UI_ASSIST_MODE_LABELS_2 "Tự sửa lỗi an toàn"

#define TV_UI_ASSIST_MODE_HINTS_COUNT 3
#define TV_UI_ASSIST_MODE_HINTS_0 "Không kiểm tra ngữ pháp và chính tả."
#define TV_UI_ASSIST_MODE_HINTS_1 "Dừng gõ 1 giây: hiện lỗi và gợi ý, bạn tự chọn sửa."
#define TV_UI_ASSIST_MODE_HINTS_2 "Tự sửa lỗi chắc chắn khi hết câu; Ctrl+Z hoàn tác."

#define TV_UI_EMOJI_CATEGORY_ICONS_COUNT 8
#define TV_UI_EMOJI_CATEGORY_ICONS_0 "🕒"
#define TV_UI_EMOJI_CATEGORY_ICONS_1 "😀"
#define TV_UI_EMOJI_CATEGORY_ICONS_2 "👋"
#define TV_UI_EMOJI_CATEGORY_ICONS_3 "❤️"
#define TV_UI_EMOJI_CATEGORY_ICONS_4 "🐶"
#define TV_UI_EMOJI_CATEGORY_ICONS_5 "🍜"
#define TV_UI_EMOJI_CATEGORY_ICONS_6 "💻"
#define TV_UI_EMOJI_CATEGORY_ICONS_7 "🎉"

#define TV_UI_EMOJI_CATEGORY_LABELS_COUNT 8
#define TV_UI_EMOJI_CATEGORY_LABELS_0 "Gần đây"
#define TV_UI_EMOJI_CATEGORY_LABELS_1 "Cảm xúc"
#define TV_UI_EMOJI_CATEGORY_LABELS_2 "Cử chỉ"
#define TV_UI_EMOJI_CATEGORY_LABELS_3 "Biểu tượng"
#define TV_UI_EMOJI_CATEGORY_LABELS_4 "Thiên nhiên"
#define TV_UI_EMOJI_CATEGORY_LABELS_5 "Đồ ăn"
#define TV_UI_EMOJI_CATEGORY_LABELS_6 "Công việc"
#define TV_UI_EMOJI_CATEGORY_LABELS_7 "Hoạt động"

#define TV_UI_SEL_PREVIEW_TITLE "TextVN — Kiểm tra & sửa văn bản bôi đen"

#define TV_UI_SEL_PREVIEW_PROMPT "Chọn các thay đổi muốn áp dụng cho vùng bôi đen:"

#define TV_UI_SEL_APPLY_SAFE "Áp dụng tất cả an toàn"

#define TV_UI_SEL_APPLY_SELECTED "Áp dụng mục đã chọn"

#define TV_UI_SEL_IGNORE "Bỏ qua thay đổi"

#define TV_UI_SEL_STALE_CANCEL "Vùng chọn đã thay đổi — đã huỷ để an toàn"

#define TV_UI_SEL_NO_ISSUES "Không phát hiện lỗi chính tả hay ngữ pháp"

#define TV_UI_CHK_EMOJI_INLINE "Gợi ý emoji khi gõ :"

#define TV_UI_BTN_WORDS "Gõ tắt & Từ điển..."

#define TV_UI_BTN_WORDS_HINT "Gõ tắt (hd = hợp đồng) và từ tiếng Anh luôn giữ nguyên (text, cow) — 2 tab"

#define TV_UI_TAB_MACROS "Gõ tắt"

#define TV_UI_TAB_ENGLISH_WORDS "Từ điển EN"

#define TV_UI_WORDS_WINDOW_TITLE "TextVN - Gõ tắt & Từ điển"

#define TV_UI_POLICY_LOCKED_NOTE "Một số tuỳ chọn do quản trị viên của tổ chức thiết lập và không đổi được."

#define TV_UI_POLICY_LOCKED_TOOLTIP "Do quản trị viên thiết lập"

#define TV_UI_TITLE_SETTINGS "TextVN - Bảng điều khiển"

#define TV_UI_LBL_CHARSET "Bảng mã:"

#define TV_UI_LBL_METHOD "Kiểu gõ:"

#define TV_UI_CHK_VIETNAMESE "Bật gõ tiếng Việt"

#define TV_UI_RADIO_DIACRITIC_NEW "Dấu mới (hoà, thuỷ)"

#define TV_UI_RADIO_DIACRITIC_OLD "Dấu cũ (hòa, thủy)"

#define TV_UI_CHK_AUTO_RESTORE_ENGLISH "Khôi phục từ tiếng Anh khi gõ sai"

#define TV_UI_CHK_FREE_MARKING "Đặt dấu tự do"

#define TV_UI_CHK_AUTO_CAPITALIZE "Tự viết hoa chữ đầu câu"

#define TV_UI_CHK_QUICK_TELEX "Quick Telex (cc→ch, nn→ng…)"

#define TV_UI_CHK_SUGGEST "Gợi ý hoàn tất từ (Tab / Ctrl+Space)"

#define TV_UI_CHK_MACRO_VI_OFF "Gõ tắt cả khi tắt tiếng Việt"

#define TV_UI_CHK_STYLE_PROFILE "Tự học từ và cách sửa bạn hay dùng (chỉ trên máy này)"

#define TV_UI_BTN_STYLE_CLEAR "Xóa dữ liệu đã học"

#define TV_UI_GRP_TYPING "Tùy chọn gõ"

#define TV_UI_GRP_ASSIST "Trợ lý ngữ pháp"

#define TV_UI_LBL_MODE "Chế độ:"

#define TV_UI_TIP_ABOUT "Phiên bản và thông tin TextVN"

#define TV_UI_TIP_DEFAULTS "Đặt mọi tuỳ chọn về mặc định (không xoá gõ tắt)"

#define TV_UI_TITLE_ABOUT "Thông tin TextVN"

#define TV_UI_CONFIRM_CLEAR_TITLE "Xóa dữ liệu đã học?"

#define TV_UI_BTN_CANCEL "Hủy"

#define TV_UI_TITLE_HELP "Hướng dẫn TextVN"

#define TV_UI_TITLE_DIAG_FAILED "Không xuất được log chẩn đoán"

#define TV_UI_TITLE_DIAG_RESULT "Kết quả chẩn đoán & xuất log TextVN"

#define TV_UI_BTN_OPEN_REPORT_PAGE "Mở trang báo lỗi"

#define TV_UI_BTN_CLOSE "Đóng"

#define TV_UI_MENU_TYPING_MODE "Chế độ gõ"

#define TV_UI_MENU_SETTINGS "Cài đặt..."

#define TV_UI_MENU_DIAG_DOTS "Chẩn đoán & xuất log..."

#define TV_UI_MENU_UNINSTALL "Gỡ cài đặt"

#define TV_UI_GRP_CONTROL "Điều khiển"

#define TV_UI_LBL_SWITCH_KEY "Phím chuyển:"

#define TV_UI_VAL_SWITCH_KEY "Ctrl + Shift   (hoặc Ctrl + Shift + Space)"

#define TV_UI_GRP_SYSTEM "Hệ thống"

#define TV_UI_CHK_SHOW_ON_START "Bật hội thoại này khi khởi động"

#define TV_UI_TIP_HELP "Cách gõ Telex/VNI, gõ tắt và các phím tắt"

#define TV_UI_BTN_SAVE "Lưu"

#define TV_UI_DIAG_EXPORTED_PREFIX "Đã xuất file chẩn đoán:"

#define TV_UI_DIAG_TAG_ERROR "[LỖI]"

#define TV_UI_DIAG_TAG_WARNING "[CẢNH BÁO]"

#define TV_UI_DIAG_TAG_HINT "→ Gợi ý:"

#define TV_UI_BTN_OPEN_ZIP_DIR "Mở thư mục tệp ZIP"

#define TV_UI_BTN_COPY_SUMMARY "Copy tóm tắt lỗi"

#define TV_UI_MSG_SUMMARY_COPIED "Đã copy tóm tắt lỗi"

#define TV_UI_TITLE_EMOJI_BROWSER "TextVN - Bảng Emoji đầy đủ"

#define TV_UI_BTN_FULL_DOC "Tài liệu đầy đủ"

#define TV_UI_BTN_DELETE "Xóa"

#define TV_UI_BTN_NO "Không"

#define TV_UI_BTN_DISCUSS "Thảo luận"

#define TV_UI_BTN_REPORT_BUG "Báo lỗi"

#define TV_UI_BTN_DIAG "Chẩn đoán & xuất log"

#define TV_UI_BTN_DEFAULTS "Mặc định"

#define TV_UI_BTN_ABOUT "Thông tin"

#define TV_UI_BTN_HELP "Hướng dẫn"

#define TV_UI_CONFIRM_CLEAR_BODY "Xóa từ, cặp sửa và số liệu Dream RSI đã học trên máy này"

#define TV_UI_LBL_MACRO_END_KEY "Bung gõ tắt bằng phím:"

#define TV_UI_NAME_MATH_SCIENCE "Math & Science"

#define TV_UI_METHOD_VALUES_COUNT 4
#define TV_UI_METHOD_VALUES_0 "telex"
#define TV_UI_METHOD_VALUES_1 "vni"
#define TV_UI_METHOD_VALUES_2 "viqr"
#define TV_UI_METHOD_VALUES_3 "simple_telex"

#define TV_UI_OUTPUT_CHARSET_VALUES_COUNT 4
#define TV_UI_OUTPUT_CHARSET_VALUES_0 "unicode_precomposed"
#define TV_UI_OUTPUT_CHARSET_VALUES_1 "unicode_decomposed"
#define TV_UI_OUTPUT_CHARSET_VALUES_2 "tcvn3"
#define TV_UI_OUTPUT_CHARSET_VALUES_3 "vni_windows"

#define TV_UI_DIACRITIC_STYLE_VALUES_COUNT 2
#define TV_UI_DIACRITIC_STYLE_VALUES_0 "new"
#define TV_UI_DIACRITIC_STYLE_VALUES_1 "old"

#define TV_UI_ASSIST_MODE_VALUES_COUNT 3
#define TV_UI_ASSIST_MODE_VALUES_0 "off"
#define TV_UI_ASSIST_MODE_VALUES_1 "highlight"
#define TV_UI_ASSIST_MODE_VALUES_2 "autocorrect"

#define TV_UI_ASSIST_AUTO_FIX_VALUES_COUNT 2
#define TV_UI_ASSIST_AUTO_FIX_VALUES_0 "off"
#define TV_UI_ASSIST_AUTO_FIX_VALUES_1 "safe"

#define TV_UI_ASSIST_IDLE_MS_DEFAULT 1000

#define TV_UI_SETTINGS_MODEL_COUNT 18

#endif /* TEXTVN_UI_STRINGS_GENERATED_H */
