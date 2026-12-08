# AUDIT-114 Batch 3 — `E175` & `E176` (`#362`, `#363`)

## Tóm tắt thay đổi (VI)

- **E175 (#362) — Khắc phục lỗi bấm Enter 2 lần / phải bấm Send thủ công trên Electron/Chromium (Antigravity, Claude Desktop) + AltGr + D2D STA:**
  - Phân tách `ChromiumEnterMode::{None, Immediate, Delayed}`: giữ `Immediate` (`HOPS = 3`, 0 ms) cho `Shift+Enter` / `Ctrl+Enter`; dùng `Delayed` (`TIMER_CHROMIUM_ENTER` = 60 ms + gửi đủ cặp `WM_KEYDOWN`/`WM_KEYUP`) cho Enter thường để vượt qua IPC Browser→Renderer và cửa sổ `scheduleComposeEnd(20)` của ProseMirror/TipTap.
  - Thêm xả FIFO `replay::flush_delayed_enter()` khi có phím gõ mới không phải modifier/auto-repeat Enter để không bao giờ đảo thứ tự phím.
  - Mở rộng `focus_is_chromium` kiểm tra cả focus, `GA_ROOT` và tối đa 8 cửa sổ cha qua `GetParent` (MSIX/WebView2).
  - Truyền `ch` đã dịch sẵn (gồm `translate_key_base` cho AltGr) vào `DriveKeySession::new`; chuyển `InlineD2d` sang `thread_local!` `OnceCell` (STA COM) và bọc `catch_unwind` + `try_borrow*` cho `inline_wnd_proc`.
- **E176 (#363) — Tối ưu hiệu năng đường nóng Windows TSF:**
  - Gating `drive_feed_surrounding` bằng `should_feed_surrounding_on_key` (chỉ đọc `GetText(256)` với `Ctrl+Z`, `Ctrl+Space`, ranh giới AutoCorrect) và dùng buffer stack `[0u16; 256]` trong `drive_text_before`.
  - Cache `field_cache` theo `(ctx_ptr, focus_hwnd)` chỉ khi `comp.is_some()` (idle/phím đầu của từ luôn đo COM tươi để bảo toàn phát hiện ô mật khẩu); cache `font_px_cache` theo `(focus_hwnd, caret_h)`.
  - Thêm `visible: Cell<bool>` vào `GhostText` để `hide()` trở thành no-op 0 syscall khi đang ẩn.

## Summary of Changes (EN)

- **E175 (#362) — Electron/Chromium Desktop Enter (Antigravity, Claude Desktop), AltGr `ch`, and InlineD2D STA Safety:**
  - Split `ChromiumEnterMode::{None, Immediate, Delayed}`: keep `Immediate` (`HOPS = 3`) for `Shift+Enter` / `Ctrl+Enter`, and use `Delayed` (60 ms timer + paired `WM_KEYDOWN`/`WM_KEYUP` delivery + FIFO `flush_delayed_enter()` on any subsequent non-modifier key) for plain Enter to clear Chromium Browser→Renderer IPC and ProseMirror `scheduleComposeEnd(20)`.
  - Walk up to 8 `GetParent` ancestors in `focus_is_chromium` for nested MSIX/WebView2 windows.
  - Pass pre-translated `ch` (preserving AltGr `translate_key_base`) into `DriveKeySession::new`, move `InlineD2d` to `thread_local!` `OnceCell`, and wrap `inline_wnd_proc` with `catch_unwind` + `try_borrow*`.
- **E176 (#363) — Windows TSF Hot-Path Performance:**
  - Gate `drive_feed_surrounding` via `should_feed_surrounding_on_key` and use a stack `[0u16; 256]` buffer in `drive_text_before`.
  - Cache `field_cache` during active compositions (`comp.is_some()`, always probing fresh when idle to keep password detection instantaneous) and cache `font_px_cache` by `(focus_hwnd, caret_h)`.
  - Track `visible: Cell<bool>` in `GhostText` so `hide()` skips Win32 calls when already hidden.
