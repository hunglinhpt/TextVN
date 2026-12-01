# SEL-4a — Linux `linux-common` + IBus + Fcitx5 kiểm tra toàn vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`)

## VI

- **Lớp C dùng chung (`adapters/linux-common`)**:
  - `lc_is_selection_check_hotkey(keysym, ctrl, alt, shift, super)` bắt phím tắt `Ctrl+Shift+F7` (`XK_F7 = 0xffc4`, loại `Alt`/`Super`, bất biến theo CapsLock).
  - `lc_document_fix_selection(inst, text, len, auto_capitalize, out_utf8, out_len)` gọi C ABI `ime_document_check_v1` + `ime_document_report_summary` + `ime_document_report_apply` hai bước (`IME_ERR_BUFFER` ⇒ `malloc(need + 1)` ⇒ `IME_OK`), ưu tiên `safe_only = 1` rồi fallback `safe_only = 0` khi không có sửa tự động an toàn, và luôn giải phóng `ime_document_report_free` trước khi trả về.
- **IBus & Fcitx5 (`adapters/linux-ibus/src/engine.c`, `adapters/linux-fcitx5/src/engine.cpp`)**:
  - Đọc vùng chọn qua `ibus_engine_get_surrounding_text` / `st->ic->surroundingText()` và cắt an toàn bằng `lc_selection_slice(..., IME_DOCUMENT_MAX_CHARS, &info)` (hỗ trợ tối đa `200 000` ký tự Unicode).
  - Chặn đầy đủ cổng an toàn S3/E64 (không chạy trong ô mật khẩu hoặc terminal, chỉ chạy khi Trợ lý bật); Fcitx5 kiểm tra lại TOCTOU (D12 / R-2) trước khi xoá và commit bản đã sửa, sau đó `ime_reset`.

## EN

- **Shared Linux C layer (`adapters/linux-common`)**:
  - `lc_is_selection_check_hotkey(keysym, ctrl, alt, shift, super)` recognizes `Ctrl+Shift+F7` (`XK_F7 = 0xffc4`, rejecting `Alt`/`Super`, CapsLock-independent).
  - `lc_document_fix_selection(inst, text, len, auto_capitalize, out_utf8, out_len)` drives the SEL-1 C ABI (`ime_document_check_v1` + `ime_document_report_summary` + two-step `ime_document_report_apply`), trying `safe_only = 1` first then falling back to `safe_only = 0`, and freeing the report on every path.
- **IBus & Fcitx5 (`adapters/linux-ibus/src/engine.c`, `adapters/linux-fcitx5/src/engine.cpp`)**:
  - Reads surrounding selections and slices cleanly via `lc_selection_slice(..., IME_DOCUMENT_MAX_CHARS, &info)` up to `200,000` Unicode chars.
  - Enforces S3/E64 gates (disabled in password fields, terminals, or when Assist is off); Fcitx5 performs a TOCTOU recheck (D12 / R-2) before `deleteSelectionRange` + `commitString` + `ime_reset`.

## Kiểm thử / Testing

- `adapters/linux-common/tests/test_compose.c`: thêm `test_selection_check_hotkey` và `test_document_fix_selection_pnb` (dương > 300B, âm sạch/URL/fence/NULL, biên `fragment_start` + `auto_capitalize`) — chạy dưới ASan + UBSan + `-funsigned-char` trên `ci-linux`.
- `cargo xtask preflight`: PASS.
