# SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi)

## Tiếng Việt

Sau SF-23a-2 (Linux), SF-23a-3 (macOS) và SF-23b (Windows TSF), không còn adapter nào chạy
bóng so sánh `TEXTVN_SESSION_SHADOW=1` — xoá toàn bộ:

- `ffi/src/shadow_abi.rs` (401 dòng) — C ABI `ime_shadow_*`; xoá `pub mod shadow_abi` +
  `pub use` + toàn bộ khối `#[no_mangle] pub extern "C" fn ime_shadow_*` trong `ffi/src/lib.rs`;
- `session/src/shadow.rs` (444 dòng) + `session/tests/shadow.rs` + `pub mod shadow;` trong
  `session/src/lib.rs` (không còn `shadow::` nào được gọi trong crate);
- khối `ime_shadow_*`/`IME_SHADOW_*` trong cả 2 bản header `ffi/include/textvn_ffi.h` và
  `adapters/macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h` (2 bản y hệt nhau);
- danh sách hằng/symbol shadow trong `cli/src/verify.rs` (gate `cli verify` còn lại vẫn
  kiểm đủ các ABI khác).

Acceptance: `rg "ime_shadow|IME_SHADOW|shadow_abi"` trong code = 0; `rg "TEXTVN_SESSION_(LEGACY|SHADOW)"`
trong adapter = 0 (test `sf23b_session_only.rs` của SF-23b đã khẳng định Windows).

Kiểm chứng: `cargo check --workspace` OK; `cargo test -p textvn-ffi -p textvn-session -p textvn-cli`
xanh 100%; `cargo clippy --all-targets` không warning; `cargo fmt --check` sạch.

## English

After SF-23a-2 (Linux), SF-23a-3 (macOS) and SF-23b (Windows TSF), no adapter runs the
`TEXTVN_SESSION_SHADOW=1` comparison shadow anymore — removed entirely:

- `ffi/src/shadow_abi.rs` (401 lines) — the `ime_shadow_*` C ABI; removed `pub mod shadow_abi` +
  `pub use` + the whole `#[no_mangle] pub extern "C" fn ime_shadow_*` block in `ffi/src/lib.rs`;
- `session/src/shadow.rs` (444 lines) + `session/tests/shadow.rs` + `pub mod shadow;` in
  `session/src/lib.rs` (no `shadow::` call left in the crate);
- the `ime_shadow_*`/`IME_SHADOW_*` block in both header copies `ffi/include/textvn_ffi.h` and
  `adapters/macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h` (byte-identical);
- the shadow constant/symbol lists in `cli/src/verify.rs` (the remaining `cli verify` gates
  still cover every other ABI).

Acceptance: `rg "ime_shadow|IME_SHADOW|shadow_abi"` over code = 0; `rg "TEXTVN_SESSION_(LEGACY|SHADOW)"`
over adapters = 0 (test `sf23b_session_only.rs` from SF-23b already asserts Windows).

Verification: `cargo check --workspace` OK; `cargo test -p textvn-ffi -p textvn-session -p textvn-cli`
100% green; `cargo clippy --all-targets` zero warnings; `cargo fmt --check` clean.
