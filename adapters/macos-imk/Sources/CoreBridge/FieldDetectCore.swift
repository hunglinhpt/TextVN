// SPDX-License-Identifier: GPL-3.0-or-later
//! FieldDetectCore — SF-6 phần 2a: gọi C ABI `ime_field_*` và `ime_ipc_resolve_macos_socket_path`
//! (`textvn-field-detect`, `textvn-ipc`) để macOS IMK không tự viết lặp luật nhận diện ô nhập hay
//! logic chọn đường dẫn socket (G22).

import CTextVNFFI
import Foundation

public enum FieldDetectCore {
    @inline(__always)
    private static func withOptionalCString<R>(
        _ value: String?,
        _ body: (UnsafePointer<CChar>?) -> R
    ) -> R {
        guard let value else { return body(nil) }
        return value.withCString { body($0) }
    }

    /// Kiểm tra `bundleID` có thuộc danh sách terminal macOS chuẩn hay không (`textvn-field-detect`).
    public static func isTerminalApp(_ bundleID: String) -> Bool {
        bundleID.withCString { ime_field_is_terminal_mac($0) != 0 }
    }

    /// Phân loại snapshot macOS Accessibility qua C ABI `ime_field_classify_mac`.
    public static func classify(
        role: String?,
        subrole: String?,
        placeholder: String?,
        description: String?,
        title: String?,
        identifier: String?,
        secureInputMode: Bool
    ) -> (role: UInt32, secure: Bool) {
        var outRole: UInt32 = 0
        var outSecure: UInt32 = secureInputMode ? 1 : 0
        let rc: Int32 = withOptionalCString(role) { rPtr in
            withOptionalCString(subrole) { srPtr in
                withOptionalCString(placeholder) { phPtr in
                    withOptionalCString(description) { dPtr in
                        withOptionalCString(title) { tPtr in
                            withOptionalCString(identifier) { idPtr in
                                ime_field_classify_mac(
                                    rPtr,
                                    srPtr,
                                    phPtr,
                                    dPtr,
                                    tPtr,
                                    idPtr,
                                    secureInputMode ? 1 : 0,
                                    &outRole,
                                    &outSecure
                                )
                            }
                        }
                    }
                }
            }
        }
        guard rc == IME_OK else {
            return (0, secureInputMode)
        }
        return (outRole, outSecure != 0)
    }

    /// Chuẩn hoá `app_id` macOS qua C ABI `ime_field_normalize_app_id_mac`.
    public static func normalizeAppID(bundleID: String?, executableName: String?) -> String {
        var buf = [UInt8](repeating: 0, count: 512)
        let rc: Int32 = withOptionalCString(bundleID) { bPtr in
            withOptionalCString(executableName) { ePtr in
                ime_field_normalize_app_id_mac(bPtr, ePtr, &buf, buf.count)
            }
        }
        guard rc > 0 else { return "unknown" }
        return String(decoding: buf.prefix(Int(rc)), as: UTF8.self)
    }

    /// Giải đường dẫn socket Unix IPC macOS qua C ABI `ime_ipc_resolve_macos_socket_path`.
    public static func resolveMacOSSocketPath(custom: String? = nil, home: String?) -> String? {
        var buf = [UInt8](repeating: 0, count: 4096)
        let rc: Int32 = withOptionalCString(custom) { cPtr in
            withOptionalCString(home) { hPtr in
                ime_ipc_resolve_macos_socket_path(cPtr, hPtr, &buf, buf.count)
            }
        }
        guard rc > 0 else { return nil }
        return String(decoding: buf.prefix(Int(rc)), as: UTF8.self)
    }
}
