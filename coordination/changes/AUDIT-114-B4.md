# AUDIT-114 Batch 4 — `E177`, `E178` & `E179` (`#365`, `#366`, `#367`)

## Tóm tắt thay đổi (VI)

- **E177 (#365) — Khắc phục race E169 macOS & CLI `activate`/`unregister` Windows:**
  - `SessionInputRestore.swift`: thêm `didUnlockForDeferredRestore()` để luôn lên lịch các `DispatchWorkItem` kiểm tra trễ trên main thread (không bỏ sót khi macOS trễ 0.5–2s mới tự đổi sang ABC), huỷ timer cũ qua `cancelPending()` mỗi lần khoá/mở khoá.
  - `cli/src/register.rs`: thêm `active_profile_satisfies` + `fallback_lang_order` để `activate --lang` không bỏ qua khi hồ sơ TextVN khác đang active; chuyển `unregister_cleanup_all_users()` về đúng nhánh `Scope::Machine`.
- **E178 (#366) — An toàn FFI, UTF-8 boundary, lưu Dream RSI & reset `CaretMoved`:**
  - `ffi/src/session_abi.rs`: chỉ ghi `out.count = written` ở cuối `encode_filtered` nên tràn giữa chừng luôn giữ `out.count == 0`.
  - `ffi/src/lib.rs`: đọc tới 512 byte để kiểm UTF-8 hợp lệ trước khi cắt tại `is_char_boundary` ≤ 128 byte trong `ime_emoji_search`; bảo toàn `keys_typed`/`accepts`/`chars_saved` và `rsi5` trong `persist_style_profile`; bọc `guarded` cho `ime_macro_error_message` và validation JSON trong `ime_config_write_changes`.
  - `session/src/lib.rs`: xử lý `SessionEvent::CaretMoved` kết thúc preedit (`host.reset`), quên `DocModel` (`d.forget()`), và phát `EngineReset { line_start: false }`.
- **E179 (#367) — Installer quoting, RunOnce safety & GTK compat UBSan:**
  - `installer/windows/portable/install.ps1`: bọc ngoặc kép `'"' + $dll + '"'` khi truyền cho `textvn-cli.exe register --dll`.
  - `cli/src/register.rs` & `uninstall.ps1`: từ chối ký tự đặc biệt `cmd.exe` (`"`, `%`, `&`, `|`, `<`, `>`, `^`, xuống dòng) trước khi ghi lệnh RunOnce.
  - `adapters/linux-settings/src/gtk_compat.h`: sửa chữ ký `tvg_destroy_swapped(GtkWidget *win, gpointer unused)` khớp 2 tham số của `g_signal_connect_swapped`.

## Summary of Changes (EN)

- **E177 (#365):** Fixed macOS `SessionInputRestore` t=0 check skipping deferred retries and added cancellable `DispatchWorkItem` tracking on the main thread; honored `--lang` in Windows CLI `activate_tip`/`activate_for_session` and scoped `unregister_cleanup_all_users()` to `Scope::Machine`.
- **E178 (#366):** Kept `out.count == 0` on `encode_filtered` buffer overflow; validated UTF-8 before truncating to char boundary <= 128B in `ime_emoji_search`; prevented `persist_style_profile` from dropping Dream RSI / `rsi5` updates; added `guarded` panic barriers; handled `SessionEvent::CaretMoved` by resetting host, forgetting `DocModel`, and emitting `EngineReset`.
- **E179 (#367):** Quoted `$dll` in portable `install.ps1`, rejected `cmd.exe` metacharacters/newlines in RunOnce cleanup generation, and fixed `tvg_destroy_swapped` to accept `(GtkWidget*, gpointer)`.
