// SPDX-License-Identifier: GPL-3.0-or-later
// == GENERATED FILE — KHÔNG SỬA TAY ==
// Nguồn: data/ui/strings.toml + data/ui/settings_model.toml (digest FNV-1a 64 = 0x95ca1133e6e1d5ef) · sinh bằng `cargo xtask gen-ui` (SF-9, P0-6 §5b).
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

#define TV_UI_TIP_CLEAR_LEARNED "Xóa từ, cặp sửa và số liệu Dream RSI đã học trên máy này"

#define TV_UI_LBL_MACRO_END_KEY "Bung gõ tắt bằng phím:"

#define TV_UI_NAME_MATH_SCIENCE "Math & Science"

#define TV_UI_HELP_TOGGLE_WIN "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc bấm biểu tượng V/E ở khay hệ thống."

#define TV_UI_HELP_TOGGLE_LINUX "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc bấm biểu tượng V/E trên thanh IBus/Fcitx5."

#define TV_UI_HELP_TOGGLE_MAC "Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (không kèm phím khác), hoặc Ctrl + Shift + Space, hoặc dùng menu TextVN ở thanh menu."

#define TV_UI_HELP_TELEX "Telex: aa=â  aw=ă  ee=ê  oo=ô  ow=ơ  uw=ư  dd=đ;  s f r x j = sắc huyền hỏi ngã nặng;  z = xoá dấu."

#define TV_UI_HELP_VNI "VNI: 1-5 = sắc huyền hỏi ngã nặng;  6 = mũ (â ê ô);  7 = móc (ơ ư);  8 = trăng (ă);  9 = đ;  0 = xoá dấu."

#define TV_UI_HELP_QUICK_TELEX "Quick Telex: cc=ch  gg=gi  kk=kh  nn=ng  qq=qu  pp=ph  tt=th."

#define TV_UI_HELP_MACRO "Gõ tắt: bấm [Gõ tắt & Từ điển...], mỗi dòng ghi  gõ tắt = nội dung; khi gõ, nhập chữ tắt rồi nhấn Tab (hoặc Space) để bung ra."

#define TV_UI_HELP_TRAY_WIN "Ẩn vào khay: đóng cửa sổ này nhưng TextVN vẫn chạy nền (bộ gõ vẫn hoạt động); mở lại từ biểu tượng ở khay. Thoát: tắt hẳn TextVN."

#define TV_UI_HELP_MATH_INTRO_WIN "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ hoặc chuột phải biểu tượng khay, mục Math & Science."

#define TV_UI_HELP_MATH_INTRO_LINUX "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ trong cửa sổ này."

#define TV_UI_HELP_MATH_INTRO_MAC "Math & Science (mặc định TẮT): bật/tắt ở Tùy chọn gõ trong Cài đặt, hoặc menu bar."

#define TV_UI_HELP_MATH_BODY "Khi TẮT: gõ Việt/Anh thường 100% không đổi. Khi BẬT: bấm phím dấu huyền (cạnh phím số 1) rồi a ra α, bấm rồi / ra phân số, hoặc gõ ‘\\can’ ‘\\ps’ ‘\\tp’; trong ‘$...$’ hoặc ‘\\text{...}’ bộ gõ tạm dừng bỏ dấu tiếng Việt. Phím tắt (Windows, macOS, Linux): Ctrl+Shift+M (bật/tắt Math & Science), Ctrl+Alt+M (đổi kiểu xuất), Ctrl+Alt+Space (bảng ký hiệu nhanh), Ctrl+Alt+V (dán công thức theo ứng dụng). Chi tiết: nút [Math & Science]."

#define TV_UI_HELP_EMOJI_WIN "Emoji: Ctrl + Alt + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji]."

#define TV_UI_HELP_EMOJI_LINUX "Emoji: Ctrl + Alt + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji]."

#define TV_UI_HELP_EMOJI_MAC "Emoji: Control + Option + E mở bảng chọn emoji (tìm bằng tiếng Việt có/không dấu hoặc tiếng Anh); gõ :smile: thành 😄. Danh sách đầy đủ mọi emoji và shortcode: nút [Emoji]."

#define TV_UI_HELP_SETUP_WIN "Nếu chưa gõ được tiếng Việt (nhất là bản portable hoặc trên Windows 11 Enterprise 23H2/24H2+): bấm nút [Cài & bật TSF] ngay bên dưới để đăng ký lại, kích hoạt bộ gõ và xem nguyên nhân chi tiết từ register.log; sau đó chọn TextVN trong danh sách bộ gõ (Win + Space)."

#define TV_UI_HELP_SETUP_LINUX "Nếu chưa gõ được tiếng Việt: bấm nút [Bật trong IBus/Fcitx5] ngay bên dưới (hoặc tự mở ibus-setup / fcitx5-configtool) để thêm TextVN vào danh sách bộ gõ, rồi đăng xuất và đăng nhập lại."

#define TV_UI_HELP_SETUP_MAC "Nếu chưa gõ được tiếng Việt: bấm nút [Bật trong Nguồn nhập] ngay bên dưới (hoặc tự mở Cài đặt hệ thống > Bàn phím > Nguồn nhập) để thêm TextVN, rồi đăng xuất và đăng nhập lại."

#define TV_UI_HELP_DIAG "Gặp lỗi (không gõ được dấu, lặp chữ, xung đột bộ gõ cũ...): bấm nút [Chẩn đoán & xuất log] ngay bên dưới — TextVN tự kiểm tra máy và lưu sẵn tệp chẩn đoán an toàn (không chứa chữ bạn gõ) để gửi báo lỗi."

#define TV_UI_TIP_CLOSE_WIN "Đóng cửa sổ này, TextVN VẪN CHẠY nền ở khay hệ thống và bộ gõ vẫn hoạt động. (Nút X và phím Esc cũng làm vậy.)"

#define TV_UI_TIP_CLOSE_LINUX "Đóng cửa sổ cài đặt — bộ gõ VẪN CHẠY (IBus/Fcitx5 chạy cùng phiên đăng nhập, không có gì để thoát)"

#define TV_UI_TIP_CLOSE_MAC "Đóng cửa sổ cài đặt — TextVN VẪN CHẠY ở menu bar. Chọn Thoát TextVN trong menu bar để tắt hẳn."

#define TV_UI_TIP_EXIT_WIN "Tắt hẳn TextVN, kể cả biểu tượng ở khay. Muốn giữ bộ gõ chạy nền thì bấm Ẩn vào khay."

#define TV_UI_TIP_DIAG "Kiểm tra lỗi, xung đột bộ gõ và lưu sẵn tệp ZIP chẩn đoán an toàn (không chứa chữ bạn gõ)"

#define TV_UI_TIP_MATH_GUIDE "Xem hướng dẫn gõ ký hiệu và công thức"

#define TV_UI_TIP_EMOJI_GUIDE "Xem toàn bộ emoji và shortcode (bảng chọn Ctrl+Alt+E, gõ :smile:)"

#define TV_UI_TIP_DISCUSS "Mở diễn đàn hỏi đáp trên GitHub"

#define TV_UI_TIP_REPORT "Mở trang gửi báo cáo sự cố trên GitHub"

#define TV_UI_CONFIRM_CLEAR_BODY "Xóa toàn bộ từ, cặp sửa và số liệu Dream RSI đã học trên máy này? Việc này không hoàn tác được. Gõ tắt và từ điển EN của bạn được giữ nguyên."

#define TV_UI_RSI_LINE "Đã học: {words} từ · {corrections} cặp sửa  |  Dream RSI: tiết kiệm {pct}% số phím ({chars} ký tự)"

#define TV_UI_RSI_SEL_SUFFIX " · SEL: {fixes} lỗi đã sửa"

#define TV_UI_ERR_SAVE_CONFIG_TITLE "Không thể lưu cấu hình TextVN"

#define TV_UI_ERR_SAVE_CONFIG_WIN "Thay đổi chưa được áp dụng. Kiểm tra dung lượng đĩa và quyền thư mục AppData rồi thử lại."

#define TV_UI_ERR_SAVE_CONFIG_LINUX "Không ghi được cấu hình vào:\n{path}\n\nKiểm tra quyền ghi thư mục ~/.config/TextVN."

#define TV_UI_HINT_MACROS "Mỗi dòng một mục: gõ tắt = nội dung (ví dụ: hd = hợp đồng). Nhấn Tab hoặc Space để bung.\nDòng bắt đầu bằng # là ghi chú. \\n trong nội dung = xuống dòng. Tối đa 64 ký tự."

#define TV_UI_HINT_ENGLISH_WORDS "Mỗi dòng một từ tiếng Anh bạn muốn TextVN GIỮ NGUYÊN (ví dụ: text, list, cowork).\nDòng bắt đầu bằng # là ghi chú. Chỉ chữ cái a–z."

#define TV_UI_HINT_ENGLISH_WORDS_MAC "Mỗi mục là một từ bạn muốn TextVN giữ nguyên (ví dụ: text, list, cowork)."

#define TV_UI_MENU_STATE_ON "{name} (Đang bật)"

#define TV_UI_MENU_STATE_OFF "{name} (Đang tắt)"

#define TV_UI_MENU_TOGGLE_VI "Bật gõ tiếng Việt"

#define TV_UI_MENU_DIACRITIC "Kiểu bỏ dấu"

#define TV_UI_MENU_VI_FOR_APP "Bật tiếng Việt cho {app}"

#define TV_UI_MENU_VI_FOR_APP_GLOBAL_OFF "Bật tiếng Việt cho {app} (đang tắt toàn cục)"

#define TV_UI_MENU_CHARSET "Bảng mã"

#define TV_UI_LANG_VI "Tiếng Việt"

#define TV_UI_LANG_EN "Tiếng Anh"

#define TV_UI_MENU_TOGGLE_TIP_LINUX "Bật/tắt tiếng Việt (Ctrl+Shift hoặc Ctrl+Shift+Space)"

#define TV_UI_MENU_SETTINGS_LINUX "Cài đặt TextVN…"

#define TV_UI_TIP_SETTINGS_LINUX "Mở bảng điều khiển TextVN"

#define TV_UI_TIP_EMOJI_BROWSER_LINUX "Mở toàn bộ emoji theo nhóm (10×7) + khung chi tiết"

#define TV_UI_TIP_MODE_VI_LINUX "Tiếng Việt (bấm để tắt)"

#define TV_UI_TIP_MODE_EN_LINUX "Tiếng Anh (bấm để bật)"

#define TV_UI_MENU_QUIT "Thoát TextVN"

#define TV_UI_MENU_HEALTH_WIN "Sức khỏe / Trạng thái"

#define TV_UI_MENU_HEALTH_MAC "Sức khỏe hệ thống..."

#define TV_UI_MENU_CLIENTS "Clients kết nối: {n}"

#define TV_UI_MENU_VERSION "Phiên bản: {version}"

#define TV_UI_MENU_EMOJI_PICKER_WIN "Bảng Emoji (Ctrl+Alt+E)"

#define TV_UI_MENU_EMOJI_BROWSER "Bảng Emoji đầy đủ..."

#define TV_UI_TIP_TRAY_VI_WIN "TextVN - Tiếng Việt [V] (Tím)"

#define TV_UI_TIP_TRAY_EN_WIN "TextVN - English [E] (Xanh)"

#define TV_UI_DIAG_PRIVACY_NOTE "Tệp đã tự động ẩn tên người dùng và KHÔNG chứa nội dung bạn gõ."

#define TV_UI_DIAG_ATTACH_REPORT "Hãy đính kèm tệp này khi mở báo lỗi tại:\n{url}"

#define TV_UI_DIAG_HIGHLIGHTS_TITLE "Phát hiện nhanh trên máy:"

#define TV_UI_DIAG_SUMMARY_TITLE "TextVN {version} ({os}) — tóm tắt chẩn đoán (đã ẩn tên người dùng, không chứa nội dung gõ)"

#define TV_UI_DIAG_SUMMARY_ATTACHMENT "Tệp đính kèm: {file}"

#define TV_UI_DIAG_SUMMARY_NONE "Phát hiện: không có cảnh báo/lỗi."

#define TV_UI_DIAG_SUMMARY_FINDINGS "Phát hiện:"

#define TV_UI_DIAG_SUMMARY_COPIED_BODY "Đã chép tóm tắt (đã ẩn tên người dùng) vào clipboard — dán vào ô mô tả khi mở báo lỗi, rồi kéo thả tệp chẩn đoán vào."

#define TV_UI_EMOJI_SEARCH_HINT "🔍 Gõ tìm emoji (cười, tim, fire, ok...)"

#define TV_UI_EMOJI_FOOTER_ITEM ":{code}:  ·  Enter chèn · Tab đổi nhóm · Esc đóng"

#define TV_UI_EMOJI_FOOTER_DEFAULT "Enter chèn · 1-9 chọn nhanh · Tab đổi nhóm · Esc đóng"

#define TV_UI_EMOJI_NONE "Không tìm thấy emoji  ·  Esc đóng"

#define TV_UI_EMOJI_FOOTER_CLICK_ITEM ":{code}:  ·  Click chèn · Chuột phải đóng"

#define TV_UI_EMOJI_FOOTER_CLICK_DEFAULT "Bảng Emoji TextVN  ·  Click chèn · Chuột phải đóng"

#define TV_UI_EMOJI_INLINE_MORE "Mở bảng emoji đầy đủ…"

#define TV_UI_EMOJI_COPIED "Đã chép {glyph} — dán bằng {paste}"

#define TV_UI_EMOJI_SEARCH_IDLE_WIN "Emoji (Esc đóng)"

#define TV_UI_MACRO_END_SPACE "Kết thúc bằng Space"

#define TV_UI_MACRO_END_TAB "Kết thúc bằng Tab"

#define TV_UI_CHK_AUTOSTART_WIN "Khởi động cùng Windows"

#define TV_UI_CHK_AUTOSTART_MAC "Khởi động cùng OS"

#define TV_UI_ERR_AUTOSTART_MAC "Không đổi được 'Khởi động cùng OS'"

#define TV_UI_OVERLAY_REPEAT_WORD "Lặp từ"

#define TV_UI_OVERLAY_FIX_ALL "Sửa tất cả"

#define TV_UI_ASSIST_TITLE_GRAMMAR "Lỗi ngữ pháp"

#define TV_UI_ASSIST_TITLE_SPELL_GRAMMAR "Lỗi chính tả / ngữ pháp"

#define TV_UI_ASSIST_POPUP_TITLE "TextVN — Trợ lý ngữ pháp"

#define TV_UI_ASSIST_KEYS_HINT "↑/↓ chọn lỗi · Enter sửa · Alt+1…3 gợi ý · Esc đóng"

#define TV_UI_ASSIST_KEYS_HINT_ALL "Ctrl+Space sửa hết · Alt+1…3 áp gợi ý · Ctrl+Shift+G chọn · Esc đóng"

#define TV_UI_MACRO_INVALID_TITLE "Gõ tắt không hợp lệ"

#define TV_UI_MENU_SIMPLE_TELEX "Simple Telex"

#define TV_UI_MENU_UNINSTALL_WIN "Gỡ TextVN"

#define TV_UI_ERR_SAVE_CONFIG_MENU "Không lưu được cấu hình — giữ nguyên trạng thái cũ"

#define TV_UI_TOAST_MATH_ON "Đã bật Math & Science"

#define TV_UI_TOAST_MATH_OFF "Đã tắt Math & Science"

#define TV_UI_TOAST_ASSIST_ON "Đã bật Trợ lý ngữ pháp"

#define TV_UI_TOAST_ASSIST_OFF "Đã tắt Trợ lý ngữ pháp"

#define TV_UI_MENU_HOOK_ON_WIN "Bật chế độ tương thích (Hook; phiên này)"

#define TV_UI_MENU_HOOK_NEEDS_PKG_WIN "Chế độ tương thích (cần gói Compatibility)"

#define TV_UI_ERR_CLIPBOARD_BUSY_WIN "Clipboard đang bị ứng dụng khác giữ — thử lại sau."

#define TV_UI_ERR_COPY_FAILED_WIN "Không copy được"

#define TV_UI_ERR_REGISTER_TSF_TITLE_WIN "Không thể đăng ký TextVN TSF"

#define TV_UI_ERR_THREAD_WIN "Không khởi tạo được luồng nền. Vui lòng chạy thủ công: textvn-cli doctor --export auto"

#define TV_UI_MSG_EXPORTING_DIAG_WIN "Đang xuất log chẩn đoán"

#define TV_UI_MSG_INSTALLING_TSF_WIN "Đang cài & bật TSF"

#define TV_UI_MSG_DIAG_BUSY_WIN "TextVN đang tạo tệp chẩn đoán ở nền. Vui lòng đợi vài giây."

#define TV_UI_MSG_TSF_BUSY_WIN "TextVN đang thực hiện đăng ký TSF ở nền. Vui lòng đợi vài giây để xem kết quả."

#define TV_UI_ERR_SPAWN_CLI_WIN "Không tạo được tiến trình nền để chạy textvn-cli. Thử lại sau."

#define TV_UI_ERR_TSF_DLL_MISSING_WIN "Không tìm thấy textvn-tsf.dll"

#define TV_UI_ERR_EXE_DIR_WIN "Không xác định được thư mục chứa TextVN.exe."

#define TV_UI_TSF_PROFILE_ADD_FAILED_WIN "không thêm được TextVN vào danh sách bàn phím"

#define TV_UI_TSF_POST_CHECK_FAILED_WIN "hậu kiểm đăng ký TSF không đạt"

#define TV_UI_TSF_MANUAL_REGISTER_WIN "đăng ký TSF thủ công"

#define TV_UI_TBL_MACROS_MAC "Bảng gõ tắt"

#define TV_UI_CHK_RUN_IN_MENUBAR_MAC "Chạy ngầm trong menu bar"

#define TV_UI_HEALTH_NOT_GRANTED_MAC "Chưa cấp"

#define TV_UI_HEALTH_GRANTED_MAC "Đã cấp"

#define TV_UI_HEALTH_NOT_ACTIVATED_MAC "Chưa kích hoạt"

#define TV_UI_HEALTH_RUNNING_MAC "Đang chạy (Online)"

#define TV_UI_HEALTH_ENABLED_MAC "Đã bật"

#define TV_UI_HEALTH_NO_PROCESS_MAC "không thấy tiến trình"

#define TV_UI_BTN_AGREE_MAC "Đồng ý"

#define TV_UI_MENU_UNINSTALL_DOTS_MAC "Gỡ cài đặt TextVN..."

#define TV_UI_CHK_NON_PREEDIT_MAC "Gõ không gạch chân (Non-preedit)"

#define TV_UI_TITLE_UNINSTALL_CANCELLED_MAC "Chưa gỡ TextVN"

#define TV_UI_TITLE_UNINSTALL_INCOMPLETE_MAC "Gỡ TextVN chưa trọn vẹn"

#define TV_UI_TITLE_UNINSTALLED_MAC "Đã gỡ TextVN"

#define TV_UI_TITLE_UNINSTALL_FAILED_MAC "Không gỡ được TextVN"

#define TV_UI_BTN_EXPAND_MAC "Mở rộng >>"

#define TV_UI_BTN_COLLAPSE_MAC "<< Thu nhỏ"

#define TV_UI_TIP_TOGGLE_PANEL_MAC "Thu nhỏ/mở rộng bảng tuỳ chọn"

#define TV_UI_LBL_ACCESSIBILITY_MAC "Quyền Accessibility"

#define TV_UI_TITLE_HEALTH_MAC "Sức khỏe hệ thống TextVN"

#define TV_UI_BTN_ADD "Thêm"

#define TV_UI_BTN_ADD_ENGLISH_WORD_MAC "Thêm từ tiếng Anh"

#define TV_UI_LBL_ENGLISH_DICT_MAC "Từ điển tiếng Anh"

#define TV_UI_LBL_MACRO_TRIGGER_MAC "Từ gõ tắt"

#define TV_UI_LBL_MACRO_EXPAND_MAC "Cụm từ thay thế"

#define TV_UI_EMOJI_SEARCH_PLACEHOLDER_MAC "Tìm emoji (VI/EN)..."

#define TV_UI_TSF_OK_TITLE_WIN "Đã cài & bật TextVN TSF"

#define TV_UI_TSF_OK_BODY_WIN "TextVN TSF đã đăng ký và kích hoạt thành công (chế độ tiếng Việt [V]).\n\nNếu ứng dụng đang mở sẵn chưa nhận bộ gõ, hãy nhấn Win + Space chọn TextVN hoặc mở lại ứng dụng đó."

#define TV_UI_TSF_MANUAL_TITLE_WIN "TextVN TSF đã đăng ký HKCU nhưng chưa kích hoạt được"

#define TV_UI_TSF_STORE_REFUSED_WIN "Bản cài qua Microsoft Store không đăng ký TSF trực tiếp từ container gói.\nHãy dùng Win + Space chọn TextVN, hoặc cài bằng TextVN-setup-*-windows-x64-machine.exe."

#define TV_UI_TSF_EXE_UNKNOWN_WIN "Không xác định được thư mục cài đặt (current_exe lỗi). Hãy mở TextVN từ đúng thư mục đã cài/giải nén."

#define TV_UI_TSF_CLI_MISSING_WIN "Thiếu textvn-cli.exe cạnh TextVN.exe ({path}).\n\nGói cài/portable bị thiếu tệp — hãy tải lại gói đầy đủ rồi bấm [Cài & bật TSF] lại."

#define TV_UI_TSF_DLL_MISSING_WIN "Thiếu textvn-tsf.dll cạnh TextVN.exe ({dir}).\n\nGói cài/portable bị thiếu tệp — hãy giải nén đầy đủ cả thư mục zip (không chỉ kéo riêng TextVN.exe) rồi thử lại."

#define TV_UI_TSF_CLI_RUN_FAILED_WIN "Không chạy được textvn-cli.exe: {err}\n\nTrên Windows 11 Enterprise / SmartScreen: nếu bạn vừa tải gói .zip từ Internet, hãy bấm chuột phải vào tệp .zip → Properties → tích Unblock rồi giải nén lại (hoặc chạy PowerShell: Unblock-File -Path .\\* trong thư mục portable)."

#define TV_UI_TSF_REGISTER_FAILED_WIN "textvn-cli register thất bại (exit code {code}).\n"

#define TV_UI_TSF_ACTIVATE_FAILED_WIN "TextVN đã ghi cấu hình cho tài khoản hiện tại, nhưng Windows chưa kích hoạt bộ gõ TSF. Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, việc này cần quyền quản trị (Administrator).\n\nTextVN tự xử lý khi bạn mở lại ứng dụng:\n- Tài khoản có quyền quản trị: TextVN hỏi UAC một lần, chép bộ gõ vào Program Files rồi bật TSF.\n- Tài khoản thường (máy công ty): TextVN tự gõ bằng chế độ tương thích (hook bàn phím, giống UniKey), không cần làm gì thêm.\n\nNếu giải nén từ tệp .zip tải trên mạng: bấm chuột phải tệp .zip → Properties → tích Unblock rồi giải nén lại."

#define TV_UI_TSF_NEEDS_ADMIN_WIN "Windows chưa nhận bộ gõ TSF của TextVN trên tài khoản này: Windows chỉ cho dùng bộ gõ TSF đã cài cho cả máy, việc đó cần quyền quản trị (Administrator).\n\nBạn vẫn gõ tiếng Việt được: TextVN tự chuyển sang chế độ tương thích (hook bàn phím, giống UniKey) — không cần làm gì thêm. Tài khoản có quyền quản trị muốn dùng TSF: mở lại TextVN và đồng ý hộp thoại UAC một lần, TextVN sẽ chép bộ gõ vào Program Files."

#define TV_UI_TSF_LOG_DETAIL_WIN "\n\nChi tiết từ register.log:\n"

#define TV_UI_TSF_LOG_UNREADABLE_WIN "\n\nKhông đọc được register.log (file trống/thiếu quyền)."

#define TV_UI_TSF_LOG_FULL_WIN "\n\nLog đầy đủ: {path}"

#define TV_UI_TSF_LOG_NO_APPDATA_WIN "\n\nKhông xác định được %LOCALAPPDATA% để đọc register.log."

#define TV_UI_TSF_ADVICE_ADMIN_WIN "Windows yêu cầu quyền Administrator để đăng ký profile TSF ở phạm vi máy. Hãy dùng bộ cài TextVN-setup-*-windows-x64-machine.exe (cài vào Program Files); không nâng quyền trực tiếp cho file trong thư mục portable."

#define TV_UI_TSF_ADVICE_HKLM_WIN "Windows từ chối thêm bộ gõ chỉ đăng ký cho tài khoản này vào danh sách bàn phím (Windows chỉ nhận bộ gõ đăng ký cho cả máy).\nTextVN tự xử lý: tài khoản có quyền quản trị được hỏi UAC một lần để chép bộ gõ vào Program Files; tài khoản thường gõ bằng chế độ tương thích (hook bàn phím)."

#define TV_UI_TSF_ADVICE_NOT_RECOGNIZED_WIN "Đã ghi được HKCU nhưng Windows chưa nhận profile TSF; đây không phải lỗi quyền ghi HKCU — Windows chỉ nhận bộ gõ đăng ký cho cả máy (cần quyền quản trị). TextVN tự xử lý: có quyền quản trị thì hỏi UAC một lần và chép bộ gõ vào Program Files, không có thì gõ bằng chế độ tương thích (hook bàn phím)."

#define TV_UI_TSF_ADVICE_DENIED_WIN "Windows từ chối ghi HKCU\\Software\\Classes\\CLSID cho tài khoản hiện tại.\nKiểm tra quyền tài khoản và chính sách bảo mật doanh nghiệp, sau đó mở Hướng dẫn › [Cài & bật TSF] thử lại."

#define TV_UI_TSF_ADVICE_DLL_WIN "Thiếu textvn-tsf.dll cạnh textvn-cli.exe.\nHãy cài lại bằng installer hoặc giải nén lại đầy đủ cả gói portable rồi thử lại."

#define TV_UI_TSF_ADVICE_DEFAULT_WIN "Xem register.log (đường dẫn ở trên) để biết bước thất bại, và gửi kèm file log này khi báo lỗi. Bản portable hoặc bản cài riêng cho tài khoản: mở lại TextVN — có quyền quản trị thì đồng ý UAC một lần, không có thì TextVN gõ bằng chế độ tương thích (hook bàn phím)."

#define TV_UI_UAC_BLOCKED_NOTICE_WIN "Windows chưa kích hoạt bộ gõ TextVN cho tài khoản này: Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, việc này cần quyền quản trị (Administrator). Bản này không có chế độ tương thích (hook bàn phím) — bản Windows ARM64 chỉ dùng TSF.\n\nCách xử lý:\n1. Có quyền quản trị: cài TextVN cho mọi người dùng bằng bộ cài trên trang phát hành (cài vào Program Files, hỏi quyền quản trị một lần).\n2. Máy công ty không có quyền quản trị: nhờ bộ phận IT cài bộ cài trên. Sau đó mọi tài khoản trên máy chọn TextVN bằng Win + Space là gõ được.\n3. Xem chi tiết nguyên nhân: Bảng điều khiển › Hướng dẫn › [Cài & bật TSF] (register.log)."

#define TV_UI_STORE_ACTIVATION_NOTICE_WIN "Windows từ chối kích hoạt bộ gõ TextVN chỉ đăng ký cho tài khoản này. Bản TextVN từ Microsoft Store không đăng ký cho cả máy và không xin quyền Administrator.\n\nCách gõ được: chọn TextVN bằng Win+Space nếu Windows cho phép, hoặc cài TextVN cho mọi người dùng bằng bộ cài TextVN-setup-*-machine.exe (cài vào Program Files) từ trang phát hành của TextVN."

#define TV_UI_MACHINE_REGISTER_ASK_WIN "Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, nên TextVN chưa gõ được bằng TSF trên tài khoản này.\n\nBấm OK để đăng ký bộ gõ cho cả máy (hiện hộp thoại quyền quản trị UAC MỘT lần; bản portable được chép vào Program Files trước). Đây là cách gõ tốt nhất, ổn định với mọi ứng dụng.\n\nBấm Cancel để gõ bằng chế độ tương thích (hook bàn phím, giống UniKey), không cần quyền quản trị."

#define TV_UI_HOOK_FALLBACK_NOTICE_WIN "Windows chưa nhận bộ gõ TSF trên tài khoản này (cần quyền quản trị). TextVN đang gõ bằng chế độ tương thích (hook bàn phím): gõ tiếng Việt bình thường, không cần làm gì thêm."

#define TV_UI_MACHINE_REGISTER_TIMEOUT_WIN "hết thời gian chờ"

#define TV_UI_MACHINE_REGISTER_INCOMPLETE_WIN "Đăng ký TextVN cho cả máy chưa hoàn tất ({code}).\n\nChi tiết: %LOCALAPPDATA%\\TextVN\\logs\\register.log. Trong lúc đó TextVN gõ bằng chế độ tương thích (hook bàn phím) nếu bản này có hook; lần mở sau TextVN sẽ hỏi lại."

#define TV_UI_CONFLICT_BALLOON_TITLE_WIN "TextVN — phát hiện xung đột bộ gõ"

#define TV_UI_TSF_NOT_ENABLED_TITLE_WIN "TextVN — Chưa bật được bộ gõ TSF"

#define TV_UI_TSF_NOT_ENABLED_BODY_WIN "Mở Bảng điều khiển › Hướng dẫn › [Cài & bật TSF] để thử lại và xem nguyên nhân chi tiết."

#define TV_UI_CTRL_SHIFT_ASK_WIN "TextVN dùng Ctrl + Shift để chuyển gõ tiếng Việt / tiếng Anh (V/E).\n\nWindows đang dùng Ctrl + Shift để đổi bàn phím. Dành Ctrl + Shift cho TextVN? Windows vẫn đổi bàn phím bằng Win + Space.\n\nCó thể đổi lại bất cứ lúc nào trong Bảng điều khiển › 'Dành Ctrl + Shift cho TextVN'."

#define TV_UI_ALREADY_RUNNING_BODY_WIN "Một bản TextVN khác đang chạy ở khay hệ thống (có thể ở thư mục khác hoặc chạy bằng quyền Administrator).\n\nHãy bấm chuột phải biểu tượng TextVN ở khay hệ thống › [Thoát] bản cũ trước khi mở bản portable mới này."

#define TV_UI_ALREADY_RUNNING_TITLE_WIN "TextVN đang chạy"

#define TV_UI_PKG_IDENTITY_UNREADABLE_WIN "Không đọc được thông tin gói (package identity)."

#define TV_UI_PKG_NAME_INVALID_WIN "Tên gói không đúng dạng: {name}"

#define TV_UI_PKG_PFN_INVALID_WIN "Package family name không đúng dạng: {pfn}"

#define TV_UI_PKG_EXE_UNKNOWN_WIN "Không xác định được vị trí TextVN.exe."

#define TV_UI_PKG_DIR_UNKNOWN_WIN "Không xác định được thư mục gói."

#define TV_UI_PKG_NO_USERPROFILE_WIN "Thiếu biến môi trường USERPROFILE."

#define TV_UI_PKG_COPY_TO_FAILED_WIN "Không chép được tệp TextVN ra {dir}: {err}"

#define TV_UI_PKG_STEP_FAILED_WIN "Không khởi chạy được bước cài đặt: {err}"

#define TV_UI_PKG_MISSING_FILE_WIN "Thiếu {path}"

#define TV_UI_PKG_STILL_PACKAGED_WIN "Bước cài đặt vẫn chạy trong môi trường của gói MSIX: mọi đăng ký bộ gõ sẽ bị Windows ảo hoá và không có tác dụng, nên TextVN dừng lại."

#define TV_UI_PKG_INSTALLER_PRESENT_WIN "{dir} chứa trình gỡ của bộ cài TextVN — không cài đè."

#define TV_UI_PKG_COPY_INTO_FAILED_WIN "Không chép được TextVN vào {dir}: {err}"

#define TV_UI_PKG_STAGE_WRITE_FAILED_WIN "Không ghi được stage.json: {err}"

#define TV_UI_PKG_LAUNCH_FAILED_WIN "Không khởi chạy được TextVN: {err}"

#define TV_UI_STORE_REPORT_ERROR_WIN "TextVN (Microsoft Store) chưa khởi chạy được.\n\n{detail}\n\nHãy mở lại TextVN từ Start. Nếu vẫn lỗi, dùng bộ cài TextVN-setup-*.exe từ trang phát hành của TextVN."

#define TV_UI_BTN_SETUP_WIN "Cài & bật TSF"

#define TV_UI_TIP_SETUP_WIN "Đăng ký lại và kích hoạt bộ gõ tiếng Việt trên Windows (dùng khi chưa gõ được)"

#define TV_UI_BTN_SETUP_LINUX "Bật trong IBus/Fcitx5"

#define TV_UI_TIP_SETUP_LINUX "Mở công cụ cài đặt IBus hoặc Fcitx5 để thêm TextVN vào danh sách bộ gõ (dùng khi chưa gõ được)"

#define TV_UI_ERR_SETUP_TOOL_TITLE_LINUX "Chưa tìm thấy công cụ cài đặt bộ gõ"

#define TV_UI_ERR_SETUP_TOOL_BODY_LINUX "Không thấy ibus-setup hay fcitx5-configtool. Hãy cài IBus hoặc Fcitx5, rồi thêm TextVN vào danh sách bộ gõ."

#define TV_UI_BTN_SETUP_MAC "Bật trong Nguồn nhập"

#define TV_UI_TIP_SETUP_MAC "Mở Cài đặt hệ thống › Bàn phím › Nguồn nhập để thêm TextVN (dùng khi chưa gõ được)"

#define TV_UI_ASSIST_AUTOFIXED_WIN "Đã tự sửa {n} lỗi."

#define TV_UI_ASSIST_MORE_ISSUES_WIN "(+{n} lỗi khác)"

#define TV_UI_ASSIST_AUTOFIXED_SENTENCE_WIN "Đã tự sửa {n} lỗi trong câu (Ctrl+Z để hoàn tác trong 5 giây)"

#define TV_UI_OVERLAY_SUMMARY_MORE_WIN "{total} lỗi trong câu vừa gõ (+{hidden} đoạn khác)"

#define TV_UI_OVERLAY_SUMMARY_N_WIN "{total} lỗi trong câu vừa gõ"

#define TV_UI_OVERLAY_SUMMARY_ONE_WIN "1 lỗi trong câu vừa gõ"

#define TV_UI_CONFLICT_MORE_WIN "(+{n} xung đột khác)"

#define TV_UI_CONFLICT_TAIL_WIN " — có thể gây lặp chữ/mất dấu. Thoát bộ gõ cũ; chi tiết: chuột phải TextVN › Chẩn đoán & xuất log."

#define TV_UI_DIAG_REPORT_TAIL_WIN "\nMô tả lỗi: \nỨng dụng đang gõ: \nKết quả mong đợi: \n"

#define TV_UI_TOAST_MATH_TITLE_WIN "TextVN Math"

#define TV_UI_TOAST_MATH_ON_HINT_WIN "Math & Science: Đã bật (phím dấu nháy ngược rồi a, \\can, =2+3=)"

#define TV_UI_TOAST_MATH_OFF_WIN "Math & Science: Đã tắt"

#define TV_UI_MATH_MODE_AUTO_WIN "Tự động theo ứng dụng"

#define TV_UI_MATH_MODE_NORMAL_WIN "Unicode trực tiếp (α, √)"

#define TV_UI_MATH_MODE_LATEX_WIN "LaTeX (\\alpha, \\frac{}{})"

#define TV_UI_MATH_MODE_UNICODEMATH_WIN "Word Equation (UnicodeMath)"

#define TV_UI_MATH_MODE_TOAST_WIN "Chế độ công thức: {label}"

#define TV_UI_UPGRADE_TITLE_WIN "TextVN đã cập nhật lên {current}"

#define TV_UI_UPGRADE_BODY_WIN "Mở lại các ứng dụng đang mở (Zalo, VS Code, Word…) để dùng bản mới — ứng dụng mở trước khi cập nhật vẫn chạy bộ gõ bản {previous}."

#define TV_UI_UNINSTALL_STORE_ASK_WIN "Đây là bản TextVN từ Microsoft Store.\n\nGỡ đăng ký bộ gõ TextVN khỏi Windows, dọn các tệp TextVN đã chép ra ngoài gói và thoát? Sau đó Cài đặt › Ứng dụng sẽ mở để bạn gỡ TextVN. Cấu hình trong %APPDATA%\\TextVN được giữ lại."

#define TV_UI_UNINSTALL_PORTABLE_ASK_WIN "Đây là bản TextVN chạy ngay (portable).\n\nGỡ đăng ký bộ gõ TextVN khỏi Windows và thoát? Sau đó bạn có thể xoá thư mục; cấu hình trong %APPDATA%\\TextVN được giữ lại."

#define TV_UI_ERR_OPEN_DIR_TITLE_LINUX "Không mở được thư mục"

#define TV_UI_ERR_OPEN_BROWSER_TITLE_LINUX "Không mở được trình duyệt"

#define TV_UI_DIAG_CLI_MISSING_TITLE_LINUX "Không tìm thấy CLI textvn"

#define TV_UI_DIAG_CLI_MISSING_BODY_LINUX "Không tìm thấy lệnh ‘textvn’ để xuất log chẩn đoán.\nHãy chạy trong terminal: textvn doctor --export ~/textvn-diag.zip"

#define TV_UI_DIAG_EXEC_ERROR_LINUX "Lỗi thực thi textvn doctor: {err}"

#define TV_UI_DIAG_UNKNOWN_LINUX "không rõ"

#define TV_UI_DIAG_EXPORT_FAILED_LINUX "textvn doctor --export trả lỗi:\n{err}"

#define TV_UI_DIAG_NO_DETAIL_LINUX "(không có chi tiết)"

#define TV_UI_TITLE_PANEL_LOCKED_LINUX "TextVN - Bảng điều khiển ({lock})"

#define TV_UI_MACRO_INVALID_TITLE_LINUX "Bảng gõ tắt chưa hợp lệ"

#define TV_UI_MACRO_INVALID_BODY_LINUX "Dòng {line}: {msg}."

#define TV_UI_MACRO_INVALID_FALLBACK_LINUX "không hợp lệ"

#define TV_UI_WORDS_SAVE_FAILED_TITLE_LINUX "Lưu từ điển thất bại"

#define TV_UI_WORDS_SAVE_FAILED_BODY_LINUX "Không thể lưu từ điển. Kiểm tra quyền thư mục cấu hình rồi thử lại."

#define TV_UI_CONFIG_CORRUPT_BODY_LINUX "File cấu hình bị hỏng nên đang hiển thị giá trị mặc định. Lần lưu đầu tiên sẽ giữ bản cũ thành config.json.bak."

#define TV_UI_EMOJI_AUX_QUERY_LINUX "🔍 {query}  (Enter chèn · Esc đóng)"

#define TV_UI_EMOJI_AUX_BROWSE_LINUX "{icon} {name}  |  Gõ tìm · Tab nhóm · 1-9/Enter chèn"

#define TV_UI_FRONT_APP_DEFAULT_MAC "app hiện tại"

#define TV_UI_TRAY_TIP_MAC "TextVN - Bộ gõ tiếng Việt ({mode})"

#define TV_UI_TRAY_MODE_VI_MAC "Tiếng Việt [V]"

#define TV_UI_TRAY_MODE_EN_MAC "Tiếng Anh [E]"

#define TV_UI_MENU_AX_GRANTED_MAC "✓ Quyền Accessibility (Đã cấp)"

#define TV_UI_MENU_AX_REQUEST_MAC "⚠️ Yêu cầu quyền Accessibility..."

#define TV_UI_AX_GRANTED_BODY_MAC "TextVN đã được cấp đủ quyền Accessibility để tự động nhận diện ô nhập liệu an toàn."

#define TV_UI_HEALTH_OFF_MAC "Tắt"

#define TV_UI_HEARTBEAT_NONE_MAC "chưa có (IMK chưa chạy hoặc bản cũ)"

#define TV_UI_HEARTBEAT_LINE_MAC "pid {pid}, cập nhật {age}s trước{warn}"

#define TV_UI_UNINSTALL_ASK_TITLE_MAC "Gỡ cài đặt TextVN?"

#define TV_UI_UNINSTALL_ASK_BODY_MAC "Thao tác này sẽ gỡ bỏ TextVN khỏi hệ thống.\n\nTheo quy tắc S9, cấu hình người dùng sẽ được bảo toàn nguyên vẹn trừ khi bạn chỉ định xóa."

#define TV_UI_UNINSTALL_SCRIPT_MISSING_MAC "Không tìm thấy uninstall_macos.sh trong TextVN.app. Gỡ thủ công: xoá TextVN.app và TextVN-IM.app (~/Library/Input Methods hoặc /Library/Input Methods)."

#define TV_UI_UNINSTALL_DONE_MAC "TextVN đã được gỡ khỏi máy. Nếu TextVN vẫn còn trong danh sách nguồn nhập, hãy bỏ nó ở System Settings → Keyboard → Input Sources.\n\nCấu hình của bạn được giữ ở ~/Library/Application Support/TextVN (Rule S9)."

#define TV_UI_UNINSTALL_CANCELLED_MAC "Bạn đã huỷ yêu cầu quyền quản trị. TextVN được cài cho mọi người dùng nên cần quyền này để gỡ — chưa có gì bị xoá."

#define TV_UI_UNINSTALL_INCOMPLETE_MAC "Một số thành phần chưa gỡ được:\n\n{log}"

#define TV_UI_CONFLICT_INSTALLED_MAC "{name} (đã cài)"

#define TV_UI_CONFLICT_APPLE_VI_MAC "{mode} (đang bật — System Settings › Keyboard › Text Input › Edit… › nút −)"

#define TV_UI_TIP_PREFS_HELP_MAC "Cách gõ Telex/VNI, gõ tắt, phím tắt; mở Thảo luận / Báo lỗi trên GitHub"

#define TV_UI_TIP_MATH_MAC "Gõ ký hiệu & công thức khoa học (phím dấu huyền cạnh phím số 1, lệnh \\can \\ps \\tp, phím Ctrl+Shift+M / Ctrl+Alt+M / Ctrl+Alt+Space / Ctrl+Alt+V). Mặc định TẮT, gõ thường không đổi."

#define TV_UI_MACRO_PROBLEM_MAC "Chưa thêm được: {msg}."

#define TV_UI_DOCPREVIEW_TITLE_MAC "TextVN — Xem trước sửa chính tả & ngữ pháp"

#define TV_UI_DOC_TOO_LONG_MAC "Văn bản vượt quá giới hạn {limit} ký tự của TextVN."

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
