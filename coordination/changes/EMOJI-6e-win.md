# EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay

## VI
- `tray/src/menu.rs`: mục mới **"Bảng Emoji đầy đủ..."** (`ID_OPEN_EMOJI_BROWSER = 1048`) ngay dưới "Bảng Emoji (Ctrl+Alt+E)".
- `tray/src/emoji_popup.rs`: `TrayEmojiState.browser` + `open_browser()` (dùng `PickerLayout::BROWSER` 10×7 toàn nhóm); `toggle_tray_emoji_popup_browser()`; cửa sổ 560×460 theo DPI; khung chi tiết bên phải (glyph lớn + `:shortcode:` + từ khoá VI qua `vi_display_keywords` + EN — một nguồn với tài liệu); footer dòng cách dùng `emoji_browser_usage` + nút **[Tài liệu đầy đủ]** mở `url_emoji_guide` (chỉ https, ShellExecuteW); hit-test theo mode; vẽ cả D2D và GDI fallback; click glyph vẫn chèn bằng SendInput có tag (không cướp focus).
- Test: `e6e_browser_mode_geometry_va_hit_test` (geometry 10×7, toàn nhóm không cắt 36, hit-test cell/tab/doc-button, const assert khung chi tiết không đè lưới).

## EN
Windows tray: new "Bảng Emoji đầy đủ..." menu item opens the BROWSER-mode popup (560×460 @96 DPI, 10×7 full-group grid + detail pane + usage footer + doc button). Same `EmojiPicker`/catalog single source; DPI-scaled, D2D + GDI fallback, no focus steal.
