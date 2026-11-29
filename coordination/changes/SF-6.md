<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# SF-6 (Phần 1): Luật nhận diện ô nhập Linux/macOS & Client IPC dùng chung

> Ghi chú cho người gộp phát hành (`G21`): đây là **Phần 1** của `SF-6` (mảng crate Rust dùng chung `field-detect/` + `ipc/`). **Phần 2** (nối `ffi/include/textvn_ffi.h`, `adapters/linux-common/`, `adapters/macos-imk/`, `adapters/windows-tsf/` vào lõi mới và xoá luật trùng lặp phía C/Swift) đang chờ `SF-3` giải phóng giữ chỗ `ffi/`.

## Tiếng Việt

### Tóm tắt thay đổi
1. **`textvn-field-detect` (`field-detect/src/{rules_linux.rs,rules_mac.rs,lib.rs}`)**
   - `rules_linux.rs`: chuyển 1:1 từ `adapters/linux-common/src/field_detect.c` gồm danh sách 20 ứng dụng terminal (`TERMINAL_APPS`), so khớp ranh giới từ không phân biệt hoa/thường (`has_word_icase`, `is_terminal_app`), cấu trúc `AtspiSnapshot` và hàm thuần `classify(Option<&AtspiSnapshot>) -> LinuxProbeResult` theo đúng thứ tự ưu tiên R1 → R6 → R2 → R3 → Chat (Bug B2) → R4 → R5 → R8 → R7 → R9 → Fallback (`strategy_hint = -1`), hỗ trợ chuẩn hoá Unicode cho nhãn tiếng Việt (`"Địa chỉ"`, `"Tìm kiếm"`, `"Soạn tin"`).
   - `rules_mac.rs`: chuyển 1:1 từ `adapters/macos-imk/Sources/IMKLib/FieldDetect.swift` và `TextVNInputController.isTerminalApp` gồm 10 bundle ID terminal macOS (`TERMINAL_BUNDLES`), `is_terminal_app`, `normalize_mac_app_id`, cấu trúc `AxSnapshot` và `classify(Option<&AxSnapshot>) -> MacProbeResult` cho R1–R10.
   - `lib.rs`: xuất `rules_linux` và `rules_mac`, thêm `FieldContext::apply_linux_atspi` và `FieldContext::apply_macos_ax` bảo đảm generation-guard và S3 security gate.
2. **`textvn-ipc` (`ipc/src/{client.rs,lib.rs}`)**
   - `client.rs`: gom logic client IPC dùng chung gồm `GLOBAL_APP_ID` (`"*"`), `ASSIST_APP_ID` (`"assist"`), bộ lọc sandbox `allowed_in_sandbox` & `encode_outgoing` (E80/E81/R2-26: chặn `StyleUpdate`, `AssistReport`, `AssistNotification`, `Shutdown`…), bộ đệm frame `FrameBuffer` cho socket/pipe non-blocking, máy trạng thái `IpcClientState` (`Snapshot` / `StateUpdate` / `ConfigReload` / đổi `app_id`), `ReconnectBackoff` luỹ tiến có trần (100 ms → 5 000 ms), `parse_state_json` (Phần 1.5: phân tích `state.json` dùng chung), và resolver đường dẫn socket `resolve_linux_socket_path` (giữ guard đường dẫn tuyệt đối C9) + `resolve_macos_socket_path`.
3. **Phần 1.5 — Nối Windows TSF (`adapters/windows-tsf/src/ipc_client.rs`) vào `textvn_ipc::client`**
   - Dùng trực tiếp `GLOBAL_APP_ID`, `ASSIST_APP_ID`, `allowed_in_sandbox` (trên `notify_assist_async` và `send_command_async`, vẫn giữ nguyên `send_style_update_async` dùng `style_drain_rsi_only` để không mất bộ đếm Dream RSI G19 qua sandbox), `parse_state_json` (xoá bản sao cục bộ), và `ReconnectBackoff::new(2s, 10s)` trong `run_client_loop`.
4. **Phần 1.6 — Hợp nhất `SandboxPolicy` giữa `textvn-ipc` và `tray/src/ipc_server.rs`**
   - Chuyển enum đầy đủ `SandboxPolicy` (`Allow` / `RsiOnly` / `Deny`) và hàm match vét cạn `sandbox_policy(&Message)` từ `tray/src/ipc_server.rs` vào `ipc/src/client.rs` làm MỘT nguồn duy nhất; `allowed_in_sandbox` gọi trực tiếp `matches!(sandbox_policy(msg), SandboxPolicy::Allow)`.
   - Khắc phục sai lệch trước đây giữa client và server: `ToggleViEn` chỉ cho phép trên sandbox khi `app_id == "*"` (chặn `ToggleViEn` theo từng app, `ToggleAssist`, `CrashReport`), cho phép `Pong`, và xếp `StyleUpdate` là `RsiOnly`.
   - Nối `tray/src/ipc_server.rs` dùng `textvn_ipc::PIPE_NAME`, `textvn_ipc::client::{sandbox_policy, SandboxPolicy}` (`#[cfg(any(windows, test))]`), và `GLOBAL_APP_ID` / `ASSIST_APP_ID` trong `Visibility::sees`.
5. **Phần 1.7 — Khoá parity C/Swift tạm thời (`a778953c`)**
   - Thêm `field-detect/tests/parity_c_swift.rs` (`include_str!` khoá 20 terminal Linux khớp 1:1 `field_detect.c`, 10 terminal bundle macOS khớp `TextVNInputController.isTerminalApp`, và `FieldRole` + hằng AX khớp `FieldDetect.swift`) và `ipc/tests/parity_c_swift.rs` (khoá `*`, `assist`, `65_536`, đường dẫn socket Linux kèm guard C9 và macOS khớp `ipc_client.c` / `IpcClient.swift`) cho tới khi Phần 2 xoá bản C/Swift.
6. **Phần 2a — C ABI `ime_field_*` / `ime_ipc_resolve_*` & cắt chuyển Linux C / macOS Swift**
   - `ffi/Cargo.toml`: thêm phụ thuộc `textvn-field-detect`.
   - `ffi/src/{field_detect_abi.rs,ipc_abi.rs,lib.rs}`, `ffi/include/textvn_ffi.h`, `adapters/macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h`, `cli/src/verify.rs`: bổ sung 7 hàm thuần C ABI (48 → 55 export, không thêm struct/define mới) gồm `ime_field_is_terminal_linux`, `ime_field_classify_linux`, `ime_field_is_terminal_mac`, `ime_field_classify_mac`, `ime_field_normalize_app_id_mac`, `ime_ipc_resolve_linux_socket_path`, `ime_ipc_resolve_macos_socket_path`.
   - Linux C (`adapters/linux-common/src/{field_detect.c,ipc_client.c}`): `lc_is_terminal_app`, `lc_classify_field`, và `lc_ipc_resolve_socket_path` gọi thẳng FFI; xoá `str_contains_icase`, `has_word_icase`, `names[]`, toàn bộ luật R1–R9 và logic chọn socket lặp lại ở C.
   - macOS Swift (`CoreBridge/FieldDetectCore.swift`, `IMKLib/{FieldDetect.swift,IpcClient.swift}`): `FieldRules.map`, `FieldDetect.normalizeAppID`, và `IpcClient.defaultSocketPath` gọi `FieldDetectCore`; xoá toàn bộ R1–R10, `isTerminalHint`, `firstHint` và chuỗi path viết tay ở Swift.
   - Cập nhật `field-detect/tests/parity_c_swift.rs` và `ipc/tests/parity_c_swift.rs` để khoá trạng thái đã cắt chuyển sang FFI (không còn bản trùng lặp).
7. **Phần 2b — Cắt chuyển `TextVNInputController.swift::isTerminalApp`**
   - Thay danh sách 10 bundle terminal viết lặp trong `adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift` bằng `FieldDetectCore.isTerminalApp(bundleID)` và khoá test `macos_input_controller_delegates_is_terminal_app_to_core_bridge` trong `field-detect/tests/parity_c_swift.rs` (0 bản trùng lặp còn lại trên cả 3 OS).

### Kiểm chứng
- `cargo fmt -p textvn-field-detect -p textvn-ipc -- --check`: PASS
- `cargo clippy -p textvn-field-detect -p textvn-ipc --all-targets -- -D warnings`: PASS (0 warnings)
- `cargo clippy --target x86_64-unknown-linux-gnu -p textvn-field-detect -p textvn-ipc -- -D warnings`: PASS (0 warnings)
- `cargo test -p textvn-field-detect`: 28/28 PASS (25 unit + 3 C/Swift cutover)
- `cargo test -p textvn-ipc`: 22/22 PASS (21 unit + 1 C/Swift cutover)
- Phần 1.5 (`textvn-ipc` + `textvn-win-tsf`): `cargo fmt -p textvn-ipc -p textvn-win-tsf -- --check`, `cargo clippy` Windows + `--target x86_64-unknown-linux-gnu` (`-D warnings`), `cargo test -p textvn-ipc` (21/21 PASS), `cargo test -p textvn-win-tsf ipc_client` (7/7 PASS)
- Phần 1.6 (`textvn-ipc` + `textvn-tray`): `cargo fmt -p textvn-ipc -p textvn-tray -- --check`, `cargo clippy -p textvn-ipc -p textvn-tray --all-targets -- -D warnings` (Windows) và `--target x86_64-unknown-linux-gnu` (`-D warnings`), `cargo test -p textvn-ipc` (21/21 PASS), `cargo test -p textvn-tray ipc_server` (10/10 PASS), `cargo test -p textvn-win-tsf ipc_client` (7/7 PASS)
- Phần 2a (`textvn-ffi` + `textvn-cli` + `textvn-field-detect` + `textvn-ipc`): kiểm bởi `cargo fmt --check`, `cargo clippy` Windows `--all-targets` + `--target x86_64-unknown-linux-gnu` (`-D warnings`), `cargo test -p textvn-ffi`, `cargo test -p textvn-cli verify`, `cargo run -q -p textvn-cli -- verify`, so sánh SHA256 hai header `textvn_ffi.h`.
- Phần 2b: `cargo fmt -p textvn-field-detect -- --check`, `cargo clippy` Windows + `--target x86_64-unknown-linux-gnu` (`-D warnings`), `cargo test -p textvn-field-detect` (28/28 PASS), `cargo test -p textvn-ipc` (22/22 PASS).
- `cargo run -q -p xtask -- regression-index --todo-max 0`, `hygiene-docs`, `hygiene-secrets`, `hygiene-apis`: PASS

### Trạng thái `SF-6`
- Đã hoàn tất 100% phạm vi mã nguồn `SF-6` trên cả 3 hệ điều hành (chờ `ci-macos` xanh + review cuối để release `done`).

---

# English

> Note for release coordinator (`G21`): this is **Part 1** of `SF-6` (shared Rust crates `field-detect/` + `ipc/`). **Part 2** (wiring `ffi/include/textvn_ffi.h`, `adapters/linux-common/`, `adapters/macos-imk/`, `adapters/windows-tsf/` to the shared crates and removing C/Swift duplicates) waits for `SF-3` to release its `ffi/` reservation.

## Summary of Changes
1. **`textvn-field-detect` (`field-detect/src/{rules_linux.rs,rules_mac.rs,lib.rs}`)**
   - `rules_linux.rs`: 1:1 port of `adapters/linux-common/src/field_detect.c` including the 20-entry Linux terminal list (`TERMINAL_APPS`), ASCII word-boundary case-insensitive matching (`has_word_icase`, `is_terminal_app`), `AtspiSnapshot`, and pure `classify(Option<&AtspiSnapshot>) -> LinuxProbeResult` preserving exact priority R1 → R6 → R2 → R3 → Chat (Bug B2) → R4 → R5 → R8 → R7 → R9 → Fallback (`strategy_hint = -1`), with full Unicode lowercase handling for Vietnamese labels (`"Địa chỉ"`, `"Tìm kiếm"`, `"Soạn tin"`).
   - `rules_mac.rs`: 1:1 port of `adapters/macos-imk/Sources/IMKLib/FieldDetect.swift` and `TextVNInputController.isTerminalApp` including the 10 macOS terminal bundle IDs (`TERMINAL_BUNDLES`), `is_terminal_app`, `normalize_mac_app_id`, `AxSnapshot`, and `classify(Option<&AxSnapshot>) -> MacProbeResult` for R1–R10.
   - `lib.rs`: exports `rules_linux` and `rules_mac`, adds `FieldContext::apply_linux_atspi` and `FieldContext::apply_macos_ax` preserving generation-guard and S3 security gate semantics.
2. **`textvn-ipc` (`ipc/src/{client.rs,lib.rs}`)**
   - `client.rs`: shared IPC client building blocks including `GLOBAL_APP_ID` (`"*"`), `ASSIST_APP_ID` (`"assist"`), sandbox filter `allowed_in_sandbox` & `encode_outgoing` (E80/E81/R2-26 blocking `StyleUpdate`, `AssistReport`, `AssistNotification`, `Shutdown`, etc.), non-blocking `FrameBuffer` accumulator, `IpcClientState` state machine (`Snapshot` / `StateUpdate` / `ConfigReload` / app-switch recalculation), capped exponential `ReconnectBackoff` (100 ms → 5,000 ms), `parse_state_json` (Part 1.5 shared `state.json` parser), and socket path resolvers `resolve_linux_socket_path` (with C9 absolute-path guards) + `resolve_macos_socket_path`.
3. **Part 1.5 — Windows TSF wiring (`adapters/windows-tsf/src/ipc_client.rs`) to `textvn_ipc::client`**
   - Wired directly to `GLOBAL_APP_ID`, `ASSIST_APP_ID`, `allowed_in_sandbox` (on `notify_assist_async` and `send_command_async`, while keeping `send_style_update_async` intact with `style_drain_rsi_only` so G19 Dream RSI counters still reach tray over sandbox pipes), `parse_state_json` (removed local duplicate), and `ReconnectBackoff::new(2s, 10s)` in `run_client_loop`.
4. **Part 1.6 — Unify `SandboxPolicy` between `textvn-ipc` and `tray/src/ipc_server.rs`**
   - Moved the exhaustive `SandboxPolicy` enum (`Allow` / `RsiOnly` / `Deny`) and `sandbox_policy(&Message)` classifier from `tray/src/ipc_server.rs` into `ipc/src/client.rs` as ONE source of truth; `allowed_in_sandbox` now delegates to `matches!(sandbox_policy(msg), SandboxPolicy::Allow)`.
   - Eliminated prior client/server policy drift: `ToggleViEn` is only allowed on sandbox connections when `app_id == "*"` (denying per-app `ToggleViEn`, `ToggleAssist`, `CrashReport`), `Pong` is allowed, and `StyleUpdate` is classified as `RsiOnly`.
   - Wired `tray/src/ipc_server.rs` to `textvn_ipc::PIPE_NAME`, `textvn_ipc::client::{sandbox_policy, SandboxPolicy}` (`#[cfg(any(windows, test))]`), and `GLOBAL_APP_ID` / `ASSIST_APP_ID` in `Visibility::sees`.
5. **Part 1.7 — Temporary C/Swift parity lock (`a778953c`)**
   - Added `field-detect/tests/parity_c_swift.rs` (`include_str!` locking the 20 Linux terminal names 1:1 against `field_detect.c`, 10 macOS terminal bundles against `TextVNInputController.isTerminalApp`, and `FieldRole` + AX literals against `FieldDetect.swift`) and `ipc/tests/parity_c_swift.rs` (locking `*`, `assist`, `65_536`, Linux C9 socket path rules, and macOS socket path against `ipc_client.c` / `IpcClient.swift`) until Part 2 deletes the C/Swift duplicates.
6. **Part 2a — C ABI `ime_field_*` / `ime_ipc_resolve_*` & Linux C / macOS Swift cutover**
   - `ffi/Cargo.toml`: added `textvn-field-detect` dependency.
   - `ffi/src/{field_detect_abi.rs,ipc_abi.rs,lib.rs}`, `ffi/include/textvn_ffi.h`, `adapters/macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h`, `cli/src/verify.rs`: added 7 pure C ABI exports (48 → 55 exports, no new structs/defines): `ime_field_is_terminal_linux`, `ime_field_classify_linux`, `ime_field_is_terminal_mac`, `ime_field_classify_mac`, `ime_field_normalize_app_id_mac`, `ime_ipc_resolve_linux_socket_path`, `ime_ipc_resolve_macos_socket_path`.
   - Linux C (`adapters/linux-common/src/{field_detect.c,ipc_client.c}`): `lc_is_terminal_app`, `lc_classify_field`, and `lc_ipc_resolve_socket_path` delegate directly to FFI; deleted `str_contains_icase`, `has_word_icase`, `names[]`, all R1–R9 C rules, and duplicated C socket path resolution.
   - macOS Swift (`CoreBridge/FieldDetectCore.swift`, `IMKLib/{FieldDetect.swift,IpcClient.swift}`): `FieldRules.map`, `FieldDetect.normalizeAppID`, and `IpcClient.defaultSocketPath` delegate to `FieldDetectCore`; deleted duplicated R1–R10, `isTerminalHint`, `firstHint`, and hardcoded path joining.
   - Updated `field-detect/tests/parity_c_swift.rs` and `ipc/tests/parity_c_swift.rs` to enforce the FFI cutover and absence of duplicates.
7. **Part 2b — Cut over `TextVNInputController.swift::isTerminalApp`**
   - Replaced the duplicated 10-bundle terminal list in `adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift` with `FieldDetectCore.isTerminalApp(bundleID)` and updated `field-detect/tests/parity_c_swift.rs` (`macos_input_controller_delegates_is_terminal_app_to_core_bridge`; zero duplicated lists/rules remaining across all 3 OSes).

## Verification
- `cargo fmt -p textvn-field-detect -p textvn-ipc -- --check`: PASS
- `cargo clippy -p textvn-field-detect -p textvn-ipc --all-targets -- -D warnings`: PASS (0 warnings)
- `cargo clippy --target x86_64-unknown-linux-gnu -p textvn-field-detect -p textvn-ipc -- -D warnings`: PASS (0 warnings)
- `cargo test -p textvn-field-detect`: 28/28 PASS (25 unit + 3 C/Swift cutover)
- `cargo test -p textvn-ipc`: 22/22 PASS (21 unit + 1 C/Swift cutover)
- Part 1.5 (`textvn-ipc` + `textvn-win-tsf`): `cargo fmt -p textvn-ipc -p textvn-win-tsf -- --check`, `cargo clippy` Windows + `--target x86_64-unknown-linux-gnu` (`-D warnings`), `cargo test -p textvn-ipc` (21/21 PASS), `cargo test -p textvn-win-tsf ipc_client` (7/7 PASS)
- Part 1.6 (`textvn-ipc` + `textvn-tray`): `cargo fmt -p textvn-ipc -p textvn-tray -- --check`, `cargo clippy -p textvn-ipc -p textvn-tray --all-targets -- -D warnings` (Windows) and `--target x86_64-unknown-linux-gnu` (`-D warnings`), `cargo test -p textvn-ipc` (21/21 PASS), `cargo test -p textvn-tray ipc_server` (10/10 PASS), `cargo test -p textvn-win-tsf ipc_client` (7/7 PASS)
- Part 2a (`textvn-ffi` + `textvn-cli` + `textvn-field-detect` + `textvn-ipc`): verified via `cargo fmt --check`, `cargo clippy` Windows `--all-targets` + `--target x86_64-unknown-linux-gnu` (`-D warnings`), `cargo test -p textvn-ffi`, `cargo test -p textvn-cli verify`, `cargo run -q -p textvn-cli -- verify`, and SHA256 header byte-equality check.
- Part 2b: `cargo fmt -p textvn-field-detect -- --check`, `cargo clippy` Windows + `--target x86_64-unknown-linux-gnu` (`-D warnings`), `cargo test -p textvn-field-detect` (28/28 PASS), `cargo test -p textvn-ipc` (22/22 PASS).
- `cargo run -q -p xtask -- regression-index --todo-max 0`, `hygiene-docs`, `hygiene-secrets`, `hygiene-apis`: PASS

## `SF-6` Status
- 100% of `SF-6` code scope complete across all 3 OSes (awaiting `ci-macos` green + final review to release `done`).
