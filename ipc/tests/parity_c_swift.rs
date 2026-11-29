// SPDX-License-Identifier: GPL-3.0-or-later
//! Khoá parity tạm thời giữa `textvn-ipc` và 2 bản C/Swift (`ipc_client.c`, `IpcClient.swift`)
//! (SF-6 Phần 1.7, khuyến nghị từ review `a778953c`, được G22 cho phép cho tới Phần 2).

use textvn_ipc::client::{
    resolve_linux_socket_path, resolve_macos_socket_path, ASSIST_APP_ID, GLOBAL_APP_ID,
};
use textvn_ipc::MAX_FRAME_BYTES;

const C_IPC: &str = include_str!("../../adapters/linux-common/src/ipc_client.c");
const SWIFT_IPC: &str = include_str!("../../adapters/macos-imk/Sources/IMKLib/IpcClient.swift");

#[test]
fn ipc_keys_frame_limit_and_socket_paths_match_c_and_swift() {
    // Shared constants match Swift IpcClient.swift
    assert_eq!(GLOBAL_APP_ID, "*");
    assert_eq!(ASSIST_APP_ID, "assist");
    assert_eq!(MAX_FRAME_BYTES, 65_536);

    assert!(SWIFT_IPC.contains("globalAppID = \"*\""));
    assert!(SWIFT_IPC.contains("assistAppID = \"assist\""));
    assert!(SWIFT_IPC.contains("maxFrameLength = 65_536"));
    assert!(SWIFT_IPC.contains("Library/Application Support/TextVN"));
    assert!(SWIFT_IPC.contains("ipc.sock"));
    assert_eq!(
        resolve_macos_socket_path(None, Some("/Users/u")).as_deref(),
        Some("/Users/u/Library/Application Support/TextVN/ipc.sock")
    );

    // Shared keys & C9 path resolution rules match Linux ipc_client.c
    assert!(C_IPC.contains("\"\\\"app_id\\\":\\\"*\\\"\""));
    assert!(C_IPC.contains("\"\\\"app_id\\\":\\\"assist\\\"\""));
    assert!(C_IPC.contains("xdg_runtime[0] == '/'"));
    assert!(C_IPC.contains("xdg_config[0] == '/'"));
    assert!(C_IPC.contains("%s/TextVN/ipc.sock"));
    assert!(C_IPC.contains("/tmp/textvn-%u/ipc.sock"));

    assert_eq!(
        resolve_linux_socket_path(None, None, Some("relative/cfg"), None, 1000),
        "/tmp/textvn-1000/ipc.sock"
    );
    assert_eq!(
        resolve_linux_socket_path(None, Some("/run/user/1000"), Some("/cfg"), None, 1000),
        "/run/user/1000/TextVN/ipc.sock"
    );
}
