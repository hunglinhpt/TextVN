// SPDX-License-Identifier: GPL-3.0-or-later
//! Khoá cắt chuyển C ABI cho `ipc` (SF-6 Phần 2a):
//! - `ipc_client.c` và `IpcClient.swift` gọi resolver đường dẫn socket dùng chung từ `textvn-ffi`
//!   thay vì hardcode lặp ở C/Swift; hằng wire `globalAppID`, `assistAppID`, `maxFrameLength` giữ khớp.

use textvn_ipc::client::{
    resolve_linux_socket_path, resolve_macos_socket_path, ASSIST_APP_ID, GLOBAL_APP_ID,
};
use textvn_ipc::MAX_FRAME_BYTES;

const C_IPC: &str = include_str!("../../adapters/linux-common/src/ipc_client.c");
const SWIFT_IPC: &str = include_str!("../../adapters/macos-imk/Sources/IMKLib/IpcClient.swift");

#[test]
fn ipc_keys_frame_limit_and_socket_paths_cut_over_to_ffi() {
    assert_eq!(GLOBAL_APP_ID, "*");
    assert_eq!(ASSIST_APP_ID, "assist");
    assert_eq!(MAX_FRAME_BYTES, 65_536);

    assert!(SWIFT_IPC.contains("globalAppID = \"*\""));
    assert!(SWIFT_IPC.contains("assistAppID = \"assist\""));
    assert!(SWIFT_IPC.contains("maxFrameLength = 65_536"));
    assert!(SWIFT_IPC.contains("FieldDetectCore.resolveMacOSSocketPath"));
    assert_eq!(
        resolve_macos_socket_path(None, Some("/Users/u")).as_deref(),
        Some("/Users/u/Library/Application Support/TextVN/ipc.sock")
    );

    assert!(C_IPC.contains("ime_ipc_resolve_linux_socket_path"));
    assert!(!C_IPC.contains("%s/TextVN/ipc.sock"));
    assert!(!C_IPC.contains("/tmp/textvn-%u/ipc.sock"));

    assert_eq!(
        resolve_linux_socket_path(None, None, Some("relative/cfg"), None, 1000),
        "/tmp/textvn-1000/ipc.sock"
    );
    assert_eq!(
        resolve_linux_socket_path(None, Some("/run/user/1000"), Some("/cfg"), None, 1000),
        "/run/user/1000/TextVN/ipc.sock"
    );
}
