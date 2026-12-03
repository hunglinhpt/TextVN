# UI-MERGE — macOS + Linux (gộp nút "Gõ tắt..." & "Từ điển EN..." thành 1 nút 2 tab)

Đồng nhất với bản Windows (PR #25): một nút duy nhất mở một cửa sổ 2 tab, Lưu ghi cả hai danh sách một lần.

## macOS (`SettingsView.swift`)
- 2 nút "Gõ tắt..." / "Từ điển EN..." gộp thành 1 nút "Gõ tắt & Từ điển...".
- Mở `WordsTabsSheet` mới: SwiftUI `TabView` 2 tab tái dùng `MacroEditorSheet` và `EnglishWordsSheet` (không đổi logic lưu từng sheet; đóng bằng nút X của sheet).
- State mới `showWordsSheet`.

## Linux (`settings_window.c` GTK4 + `settings_window_gtk3.c` GTK3)
- Struct `TvWin`: thay `words_window/macro_window/words_destroy_id/macro_destroy_id` bằng `tabs_window/tabs/tabs_destroy_id` (giữ `macro_view`, `rad_tab`, `words_view`).
- `on_words_tabs()` mở 1 `GtkWindow` 640x480 chứa `GtkNotebook` 2 trang ("Gõ tắt", "Từ điển EN") + hàng nút Hủy/Lưu chung bên dưới.
- `tabs_save_all()`: lưu gõ tắt trước (lỗi → highlight dòng sai, chuyển tab 0), rồi từ điển EN (lỗi → chuyển tab 1); cả hai OK mới đóng cửa sổ — đúng hành vi bản Windows (một lần Lưu ghi cả hai).
- `tv_win_free` dọn đúng `tabs_window` (ngắt handler trước khi destroy — giữ nguyên pattern C7 chống UAF).
- GTK3 dùng API pack_start/container_add/radio_button/show_all; GTK4 dùng box_append/set_child/check_button.

## Kiểm tra
- Không còn tham chiếu `on_macros`/`on_words`/`macro_window`/`words_window` nào trong linux-settings.
- Biên dịch C thật kiểm bằng CI (ci-linux job build GTK3+GTK4); local Windows không có GTK toolchain.
