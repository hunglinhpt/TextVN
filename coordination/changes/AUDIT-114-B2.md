# AUDIT-114-B2 — Sửa bảng emoji inline / IMK / IBus / Wayland (`E173`) & Bảng Emoji đầy đủ macOS / Linux (`E174`) / Inline Emoji / IMK / IBus / Wayland (`E173`) & Full Emoji Browser macOS / Linux (`E174`)

> antigravity-gemini-37c7c6bc · 2026-12-08 · AUDIT-114 Batch 2 · Issues `#359`, `#360`

## VI
- **E173 (`#359`):**
  - `session/src/pipeline.rs` & `session/src/lib.rs`: thêm helper `hide_inline` (xoá `last_inline_sig = None` kèm `EmojiInlineHide`) cho MỌI đường ẩn bảng `:` (Esc, Enter, Tab, chấp nhận, reset), tránh lần gõ `:` tiếp theo bị chặn vì trùng chữ ký; thêm `Session::set_inline_emoji_supported(false)` để adapter chưa có lookup UI (Wayland wlroots) không làm kẹt phím mũi tên/Esc/Tab.
  - `session/src/imk_host.rs` & `session/src/pipeline.rs`: thêm `ImkHost::clear_marked()` và gọi trong `emoji_accept_inner` và `emoji_open_browser_cmd` để phím thường kế tiếp không rò `:query` đang preedit.
  - `adapters/linux-ibus/src/engine.c`: cắt đúng độ dài shortcode `g_strndup(items + us + 1, end - us - 1)` trước `g_strconcat` thay vì đọc quá ranh giới `0x1E`.
  - `adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift`: đồng bộ `sessionEmojiSelected` với `IMKCandidates` khi nhận `IME_SCMD_EMOJI_INLINE_SHOW`, không để `hideSessionAssist`/`hidePredictionPreview` xoá nhầm bảng emoji inline đang mở.
  - `adapters/linux-wayland-im/src/{apply.rs,wl.rs}`: tắt `inline_emoji_supported`, ánh xạ và thực thi `SessionCommand::CaretLeft` (chèn `Commit` trước `CaretLeft`, phát `KEY_LEFT`) và `SessionCommand::EmojiOpenBrowser` (`textvn-settings --emoji`).
- **E174 (`#360`):**
  - `adapters/macos-app/Sources/TextVNAppLib/EmojiBrowserView.swift`: sau khi `ime_emoji_picker_pick` chép emoji và đóng picker, tự mở lại và khôi phục `query`/`category`/`scroll` để người dùng chọn liên tiếp nhiều emoji; sửa `setQuery` tính tiền tố chung Unicode scalar trước khi phát Backspace/Char.
  - `adapters/linux-settings/src/emoji_browser_window.c` & `main.c`: mở lại và khôi phục `query`/`category`/`scroll` trong `eb_on_pick`; sửa GTK3 `gtk_application_add_window`, `gtk_widget_show_all(eb->flow)`, `GDK_SCROLL_UP`/`DOWN`/`SMOOTH`, xoá ô tìm theo `g_utf8_strlen`, giải phóng `eb->inst` khi lỗi tạo picker, và thêm action `"emoji"` trong `main.c` để `textvn-settings --emoji` hoạt động khi cửa sổ Cài đặt đang mở.

## EN
- **E173 (`#359`):**
  - `session/src/pipeline.rs` & `session/src/lib.rs`: added `hide_inline` (`last_inline_sig = None` + `EmojiInlineHide`) across all keyboard-dismiss paths (Esc, Enter, Tab, Accept, Reset) so subsequent `:` always emits `EmojiInlineShow`; added `Session::set_inline_emoji_supported(false)` for adapters without an inline lookup UI (Wayland wlroots).
  - `session/src/imk_host.rs` & `session/src/pipeline.rs`: added `ImkHost::clear_marked()` and called it in `emoji_accept_inner` and `emoji_open_browser_cmd` to prevent stale preedit leaks on macOS IMK.
  - `adapters/linux-ibus/src/engine.c`: sliced shortcode with `g_strndup(items + us + 1, end - us - 1)` before `g_strconcat` instead of reading past the non-NUL `0x1E` delimiter.
  - `adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift`: synced `sessionEmojiSelected` with `IMKCandidates` on `IME_SCMD_EMOJI_INLINE_SHOW` and prevented `hideSessionAssist`/`hidePredictionPreview` from dismissing active inline emoji lists.
  - `adapters/linux-wayland-im/src/{apply.rs,wl.rs}`: disabled unsupported inline emoji popup on wlroots and wired `SessionCommand::CaretLeft` (ordered after `Commit`, emitting `KEY_LEFT`) and `SessionCommand::EmojiOpenBrowser` (`textvn-settings --emoji`).
- **E174 (`#360`):**
  - `adapters/macos-app/Sources/TextVNAppLib/EmojiBrowserView.swift`: reopened and restored query/category/scroll state in `pick(_:)` after `ime_emoji_picker_pick` so users can pick multiple emojis consecutively; fixed `setQuery(_:)` using common Unicode scalar prefix diffing.
  - `adapters/linux-settings/src/emoji_browser_window.c` & `main.c`: reopened and restored query/category/scroll in `eb_on_pick`; fixed GTK3 `gtk_application_add_window`, `gtk_widget_show_all(eb->flow)`, `GDK_SCROLL_UP`/`DOWN`/`SMOOTH`, UTF-8 character-count clearing in `eb_search_changed`, `eb->inst` leak on error path, and single-instance `"emoji"` GSimpleAction in `main.c`.
