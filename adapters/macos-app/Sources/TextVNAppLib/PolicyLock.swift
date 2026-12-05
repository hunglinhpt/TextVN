// SPDX-License-Identifier: GPL-3.0-or-later
//! ENT-POLICY-1 — chính sách quản trị doanh nghiệp trên macOS. Luật khoá và giá trị hiển thị MỘT nguồn trong
//! Rust (`textvn_config::policy`, G22) qua C ABI: `ime_policy_is_locked`, `ime_policy_display_json`.
//! Bộ gõ luôn áp chính sách khi nạp cấu hình; ở đây chỉ hiển thị đúng và làm mờ mục bị khoá.

import CTextVNFFI
import Foundation
import SwiftUI

enum PolicyLock {
    /// Khoá cấu hình (`assist.mode`) bị chính sách `/Library/Application Support/TextVN/policy.json` khoá.
    static func isLocked(_ key: String) -> Bool {
        key.withCString { ime_policy_is_locked($0) == 1 }
    }

    /// JSON cấu hình để HIỂN THỊ: dữ liệu người dùng + giá trị bị khoá (giữ khoá riêng của macOS).
    /// Lỗi bất kỳ ⇒ trả nguyên dữ liệu (bảng cài đặt vẫn mở được).
    static func displayData(_ data: Data) -> Data {
        guard !data.isEmpty else { return data }
        let cap = data.count + 65_536
        var out = [CChar](repeating: 0, count: cap)
        let written: Int32 = data.withUnsafeBytes { raw in
            guard let base = raw.bindMemory(to: UInt8.self).baseAddress else { return -1 }
            return out.withUnsafeMutableBufferPointer { buf in
                ime_policy_display_json(base, data.count, buf.baseAddress, cap)
            }
        }
        guard written > 0 else { return data }
        return out.withUnsafeBufferPointer { buf in
            Data(bytes: UnsafeRawPointer(buf.baseAddress!), count: Int(written))
        }
    }
}

/// DIAG-110: tóm tắt chẩn đoán dùng chung từ lõi Rust (`ime_diag_summary_json`): tình trạng `config.json`,
/// chính sách quản trị, số bản ghi panic. Báo cáo "Chẩn đoán & xuất log" của macOS dùng thay vì tự kiểm (G22).
enum DiagSummary {
    static func json() -> String {
        var out = [CChar](repeating: 0, count: 16_384)
        let written: Int32 = out.withUnsafeMutableBufferPointer { buf in
            ime_diag_summary_json(buf.baseAddress, buf.count)
        }
        guard written > 0 else { return "{}" }
        return out.withUnsafeBufferPointer { buf in
            String(decoding: UnsafeRawBufferPointer(start: buf.baseAddress, count: Int(written)), as: UTF8.self)
        }
    }
}

extension View {
    /// Mục bị chính sách quản trị khoá: làm mờ + chú thích "Do quản trị viên thiết lập".
    @ViewBuilder
    func policyLocked(_ key: String) -> some View {
        if PolicyLock.isLocked(key) {
            self.disabled(true).help(UiStrings.policyLockedTooltip)
        } else {
            self
        }
    }
}
