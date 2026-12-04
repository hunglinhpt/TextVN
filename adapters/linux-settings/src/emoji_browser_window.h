/* emoji_browser_window.h — EMOJI-6e (P0-11 §3): "Bảng Emoji đầy đủ" cho Linux.
 * Mở bằng `textvn-settings --emoji` hoặc từ menu IBus/Fcitx5 (chạy cùng lệnh).
 * Dùng C ABI dùng chung: ime_emoji_picker_* (layout BROWSER 10×7) + ime_emoji_entry_detail
 * cho khung chi tiết. Chèn = chép vào clipboard + dòng trạng thái (cửa sổ này không có ô gõ). */
#ifndef TEXTVN_EMOJI_BROWSER_WINDOW_H
#define TEXTVN_EMOJI_BROWSER_WINDOW_H

#include <gtk/gtk.h>

/* Mở cửa sổ bảng Emoji đầy đủ (không chặn: trả về ngay sau khi show). */
void textvn_settings_show_emoji_browser(GtkApplication *app);

#endif
