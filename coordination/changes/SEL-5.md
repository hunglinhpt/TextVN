# SEL-5 — Xem trước + áp dụng an toàn D12 + chuỗi UI dùng chung 3 OS + Dream RSI `sel_fixes`

## Tiếng Việt

### Tóm tắt
- **Một nguồn máy trạng thái xem trước & kiểm tra D12 (`session/`, `ffi/`):**
  - Thêm `DocumentPreview`, `ApplyPreviewError` (`StaleSelection`, `TooLong`, `NothingSelected`), `ApplyPreviewResult { text, fixes_applied }`, và `apply_checked_with_mask` trong [`session/src/document.rs`](../../session/src/document.rs) (re-export tại [`session/src/lib.rs`](../../session/src/lib.rs)): mặc định chỉ chọn các mục `auto_fixable`, cho phép tick/bỏ tick từng mục (từ chối chọn mục không có `replacement` hoặc ngoài biên), "Áp dụng tất cả an toàn", và luôn đối chiếu D12 (`current_selection == original`).
  - Thêm `IME_ERR_STALE_SELECTION = -6` và C ABI `ime_document_report_apply_checked` trong [`ffi/src/document_abi.rs`](../../ffi/src/document_abi.rs), [`ffi/src/lib.rs`](../../ffi/src/lib.rs), và [`ffi/include/textvn_ffi.h`](../../ffi/include/textvn_ffi.h) — trả `IME_ERR_STALE_SELECTION` khi vùng chọn thay đổi lúc đang xem trước, và ghi số lỗi thực sửa vào `*out_fixes_applied` cho Dream RSI.
- **Chuỗi UI xem trước một nguồn (`data/ui/strings.toml`, `cargo xtask gen-ui`):**
  - Khai báo 7 chuỗi SEL-5 (`sel_preview_title`, `sel_preview_prompt`, `sel_apply_safe`, `sel_apply_selected`, `sel_ignore`, `sel_stale_cancel`, `sel_no_issues`) trong [`data/ui/strings.toml`](../../data/ui/strings.toml), sinh mã đồng bộ sang Win32 Rust, Linux C header, macOS App & IMK Swift, và chuyển [`DocumentCheckService.swift`](../../adapters/macos-app/Sources/TextVNAppLib/DocumentCheckService.swift) sang `UiStrings.*` (pass `check-ui` 0 bản chép tay).
- **Dream RSI bộ đếm `sel_fixes` đồng bộ 3 OS (`config/`, `schemas/`, `tray/`, `macos-app/`, `linux-settings/`):**
  - Thêm `sel_fixes: u64` (chỉ bộ đếm, không lưu nội dung — G8/G19) vào `RsiTotals`, `schemas/config.v1.schema.json`, sandbox clamp `SANDBOX_RSI_DELTA_CAP`, và hiển thị đồng nhất `" · SEL: N lỗi đã sửa"` trên Windows tray, macOS `ConfigModel.statsText`, Linux GTK4/GTK3 settings.

---

## English

### Summary
- **Single-source preview & D12 stale-selection guard (`session/`, `ffi/`):**
  - Added `DocumentPreview`, `ApplyPreviewError` (`StaleSelection`, `TooLong`, `NothingSelected`), `ApplyPreviewResult { text, fixes_applied }`, and `apply_checked_with_mask` in [`session/src/document.rs`](../../session/src/document.rs) (re-exported in [`session/src/lib.rs`](../../session/src/lib.rs)): defaults to `auto_fixable` items, supports per-item toggle (rejecting non-replaceable or OOB indices), "Apply all safe", and enforces D12 (`current_selection == original`).
  - Added `IME_ERR_STALE_SELECTION = -6` and C ABI `ime_document_report_apply_checked` in [`ffi/src/document_abi.rs`](../../ffi/src/document_abi.rs), [`ffi/src/lib.rs`](../../ffi/src/lib.rs), and [`ffi/include/textvn_ffi.h`](../../ffi/include/textvn_ffi.h) — returning `IME_ERR_STALE_SELECTION` if selection text drifted during preview and outputting `*out_fixes_applied` for Dream RSI.
- **One-source preview UI strings (`data/ui/strings.toml`, `cargo xtask gen-ui`):**
  - Added 7 SEL-5 preview strings (`sel_preview_title`, `sel_preview_prompt`, `sel_apply_safe`, `sel_apply_selected`, `sel_ignore`, `sel_stale_cancel`, `sel_no_issues`) to [`data/ui/strings.toml`](../../data/ui/strings.toml), regenerated Win32 Rust, Linux C header, and macOS App/IMK Swift constants, and wired [`DocumentCheckService.swift`](../../adapters/macos-app/Sources/TextVNAppLib/DocumentCheckService.swift) to `UiStrings.*` (`check-ui` 0 handwritten copies).
- **Cross-OS Dream RSI `sel_fixes` counter (`config/`, `schemas/`, `tray/`, `macos-app/`, `linux-settings/`):**
  - Added counter-only `sel_fixes` (G8/G19) to `RsiTotals`, `schemas/config.v1.schema.json`, sandbox clamping (`SANDBOX_RSI_DELTA_CAP`), and unified `" · SEL: N lỗi đã sửa"` display formatting across Windows tray, macOS `ConfigModel.statsText`, and Linux GTK4/GTK3 settings.
