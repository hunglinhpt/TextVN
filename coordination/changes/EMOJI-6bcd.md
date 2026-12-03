# EMOJI-6b/c/d — adapter vẽ bảng emoji inline (SCMD 17/18) cho 3 OS

Session (EMOJI-6a) là nguồn sự thật duy nhất; adapter chỉ vẽ/ẩn và nhận chọn chuột.

## Windows (EMOJI-6b) — `adapters/windows-tsf/src/emoji_inline.rs` (mới)
- `InlineEmojiView::from_cmd` + hình học thuần (`layout`, `hit_test`, `place`) — có unit test.
- `InlineEmojiPopup`: cửa sổ `WS_POPUP|WS_EX_TOPMOST|WS_EX_TOOLWINDOW|WS_EX_NOACTIVATE` (không cướp focus), vẽ 1 hàng tối đa 9 mục "glyph shortcode", mục chọn tô nền xanh, neo dưới caret (tràn mép thì lật), watchdog tự ẩn khi đổi app foreground.
- Click chọn mục → accept sink → `handle_emoji_inline_accept` đưa `SessionEvent::EmojiAccept` vào session qua `DriveApplySession` (chuột không có edit cookie).
- Wire: `TsfShared.emoji_inline`, `drive_side_effects` case `EmojiInlineShow/Hide` (neo bằng `caret_anchor`), `key_event` side-effect list, ẩn khi mất focus qua `hide_assist_overlay`.

## Linux (EMOJI-6c) — lc_drive + IBus + Fcitx5
- `lc_drive_ops` thêm `emoji_inline_show/hide`; `drive.c` case `IME_SCMD_EMOJI_INLINE_SHOW/HIDE` (17/18).
- IBus: hiện qua **auxiliary text** (`ibus_engine_update_auxiliary_text`), mục chọn bọc 【】 — không đụng lookup table nên không xung phím số; ẩn bằng `hide_auxiliary_text`; clear chéo với bảng Trợ lý.
- Fcitx5: hiện qua `inputPanel().setAuxDown(fcitx::Text(...))` cùng lý do; clear chéo với assist/preview.
- Test C mới `test_emoji_inline_e6c` trong `test_drive.c`: gõ `:` ⇒ SHOW với chuỗi đúng định dạng US/RS, gõ query refresh, Esc ⇒ HIDE đúng 1 lần.

## macOS (EMOJI-6d) — IMK
- `SessionDriver.emojiAccept(index:nowMs:)` → `IME_SEV_EMOJI_ACCEPT`.
- `TextVNInputController`: `sessionEmojiInline` + case 17/18 trong `runSession`; `candidates()` ưu tiên bảng emoji; `candidateSelected` khớp nhãn ⇒ `emojiAccept` + ẩn; parser `emojiInlineLabels` (RS/US); ẩn chéo với assist/ghost.

## Kiểm tra
- `cargo fmt`, `clippy -D warnings` (win-tsf/session/ffi), `cargo test` session+ffi+win-tsf: all pass (win-tsf 139 lib tests incl. 3 test mới của emoji_inline).
- C/Swift chỉ syntax-check được bằng clang local (không có GTK/IBus/Fcitx5/Swift toolchain trên máy Windows) — build/run thật kiểm bằng CI ci-linux/ci-macos.
