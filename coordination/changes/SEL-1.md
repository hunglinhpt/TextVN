# SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`)

## VI

- **Lớp nghiệp vụ dùng chung (`textvn-assist`, `assist/src/document.rs`)**:
  - Thêm `DOCUMENT_MAX_CHARS = 200_000`, `DocumentStatus`, `DocumentOptions`, `DocumentEdit` (kèm đồng bộ vị trí `byte_start/end`, `char_start/end`, `utf16_start/end` cho TSF/IMK/IBus/Fcitx5), `DocumentReport` (`apply_selected`, `apply_safe`, `apply_all_fixable`, `safe_fix_count`) và `check_document`.
  - Tách theo dòng bảo toàn `\n`/`\r\n`, bỏ qua fenced code block Markdown (` ``` ` / `~~~`), comment/shebang thuần, URL/email/code inline, tách prefix quote (`> `) và danh sách (`- `, `* `, `+ `, `1. `), chia đoạn tuyến tính `<= 512` ký tự trên ranh giới câu/khoảng trắng để giữ thời gian tuyến tính trên văn bản dài, áp bộ lọc D16 (`auto_capitalize`) + `fragment_start`, khử chồng lấp về tập sửa không giao nhau.
  - D12 fail-safe trong `apply_selected`: nếu slice `original[byte_start..byte_end]` lệch hoặc không nằm trên biên UTF-8 hợp lệ ⇒ bỏ qua mục đó thay vì sửa nhầm văn bản đã đổi.
- **Một điểm vào session (`textvn-session`, `session/src/document.rs`)**:
  - Xuất `DocumentPolicy`, `document_check`, `document_check_with` và re-export các kiểu `assist::document` phục vụ TSF/Windows và làm lõi chung cho C ABI (G22).
- **C ABI dùng chung (`textvn-ffi`, `ffi/src/document_abi.rs` + `ffi/include/textvn_ffi.h` + `adapters/macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h`)**:
  - Xuất 5 hàm `ime_document_check_v1`, `ime_document_report_free`, `ime_document_report_summary`, `ime_document_report_get_edit`, `ime_document_report_apply`, các hằng `IME_DOCUMENT_ABI_VERSION`, `IME_DOCUMENT_MAX_CHARS`, `IME_DOC_STATUS_*`, `IME_DOC_FLAG_*` và struct `ime_document_policy_v1`, `ime_document_edit_v1`, `ime_document_report` (kèm hợp đồng giải phóng/3 chế độ `apply`/luồng `inst` và không sao chép buffer khi `TooLong`).
  - Áp mẫu hai bước `IME_ERR_BUFFER` + `out_len` cho văn bản sau sửa để các adapter macOS IMK / Linux IBus / Fcitx5 lấy kích thước chính xác không giới hạn bộ đệm cố định (trả `IME_ERR_INVALID_ARG` khi `TooLong`).
- **Kiểm chứng & hiệu năng (`textvn-cli`, `textvn-bench`, QA-PNB)**:
  - `cargo run -q -p textvn-cli -- verify` cập nhật đủ các hằng, struct và 5 export mới (tổng 197 hằng `IME_*`, 73 hàm export).
  - `cargo run --release -p textvn-bench -- document-check`: văn bản 10.045 ký tự (98 lỗi) đạt trung vị **`8.16 ms`** (ngân sách `<= 50.00 ms`).
  - `assist/tests/sel1_document.rs` (6 test QA-PNB/boundary/perf) và 2 test C ABI trong `ffi/src/document_abi.rs` PASS hoàn toàn; `dream-rsi` không hồi quy (`invariant_breaks: 0`, `diverged: 0`).

## EN

- **Shared core logic (`textvn-assist`, `assist/src/document.rs`)**:
  - Added `DOCUMENT_MAX_CHARS = 200_000`, `DocumentStatus`, `DocumentOptions`, `DocumentEdit` (tracking aligned `byte_start/end`, `char_start/end`, and `utf16_start/end` offsets for TSF/IMK/IBus/Fcitx5), `DocumentReport` (`apply_selected`, `apply_safe`, `apply_all_fixable`, `safe_fix_count`), and `check_document`.
  - Scans line-by-line preserving `\n`/`\r\n`, skips Markdown fenced code blocks (` ``` ` / `~~~`), pure comment/shebang lines, URLs/emails/inline code, strips quote (`> `) and list (`- `, `* `, `+ `, `1. `) prefixes, chunks long prose linearly at `<= 512` chars on sentence/whitespace boundaries, applies D16 (`auto_capitalize`) + `fragment_start` filters, and resolves edits into non-overlapping spans.
  - D12 fail-safe in `apply_selected`: if `original[byte_start..byte_end]` no longer matches or lands off a UTF-8 char boundary, that edit is skipped safely instead of corrupting changed text.
- **Single session entry point (`textvn-session`, `session/src/document.rs`)**:
  - Exposed `DocumentPolicy`, `document_check`, `document_check_with` plus re-exports of `assist::document` types for TSF/Windows and C ABI sharing (G22).
- **Shared C ABI (`textvn-ffi`, `ffi/src/document_abi.rs` + `ffi/include/textvn_ffi.h` + `adapters/macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h`)**:
  - Exported `ime_document_check_v1`, `ime_document_report_free`, `ime_document_report_summary`, `ime_document_report_get_edit`, `ime_document_report_apply`, constants `IME_DOCUMENT_ABI_VERSION`, `IME_DOCUMENT_MAX_CHARS`, `IME_DOC_STATUS_*`, `IME_DOC_FLAG_*`, and structs `ime_document_policy_v1`, `ime_document_edit_v1`, `ime_document_report` (with ownership/3-mode `apply`/`inst` thread-safety docs and zero-copy input on `TooLong`).
  - Uses the two-step `IME_ERR_BUFFER` + `out_len` pattern when applying edits so macOS IMK and Linux IBus/Fcitx5 adapters can allocate exact output buffers without fixed size caps (returning `IME_ERR_INVALID_ARG` on `TooLong`).
- **Verification & performance (`textvn-cli`, `textvn-bench`, QA-PNB)**:
  - `cargo run -q -p textvn-cli -- verify` validates all new constants, structs, and 5 exports (197 `IME_*` constants, 73 exported functions total).
  - `cargo run --release -p textvn-bench -- document-check`: 10,045-char document (98 edits) completes in **`8.16 ms` median** (budget `<= 50.00 ms`).
  - `assist/tests/sel1_document.rs` (6 QA-PNB/boundary/perf tests) and 2 C ABI tests in `ffi/src/document_abi.rs` PASS completely; `dream-rsi` shows zero regression (`invariant_breaks: 0`, `diverged: 0`).

## Kiểm thử / Testing

- `cargo fmt --check` & `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings).
- `cargo test -p textvn-assist`: PASS (incl. 6/6 `sel1_document`).
- `cargo test -p textvn-session`, `cargo test -p textvn-ffi`, `cargo test -p textvn-cli`: PASS.
- `cargo run -q -p textvn-cli -- verify`: PASS (197 `IME_*`, 73 exports).
- `cargo run --release -p textvn-bench -- document-check`: `median=8.16 ms` (`<= 50.00 ms`).
- `cargo test --release -p textvn-assist --test sel1_document`: 6/6 PASS.
- `cargo run --release -p textvn-bench -- dream-rsi`: `invariant_breaks: 0`, `diverged: 0`, `KSR-oracle 7.3%`.
