// SPDX-License-Identifier: GPL-3.0-or-later
// DiagSummaryTests.swift — DIAG-110: báo cáo chẩn đoán macOS lấy tóm tắt dùng chung từ lõi Rust
// (`ime_diag_summary_json`) thay vì tự kiểm bằng Swift (G22).

import Foundation
import XCTest
@testable import TextVNAppLib

final class DiagSummaryTests: XCTestCase {
    /// Dương: JSON hợp lệ, đủ 3 nhóm config / policy / panic.
    func testDiag110SummaryHasConfigPolicyPanic() throws {
        let text = DiagSummary.json()
        let data = try XCTUnwrap(text.data(using: .utf8))
        let obj = try XCTUnwrap(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        for key in ["config", "policy", "panic"] {
            XCTAssertNotNil(obj[key], "thiếu \(key)")
        }
        let policy = try XCTUnwrap(obj["policy"] as? [String: Any])
        XCTAssertNotNil(policy["status"] as? String)
    }

    /// Âm (G8): tóm tắt không chứa tên người dùng hệ thống trong đường dẫn cấu hình (thư mục nhà thay bằng `~`).
    func testDiag110SummaryHidesHomeDirectory() {
        let home = FileManager.default.homeDirectoryForCurrentUser.path
        XCTAssertFalse(DiagSummary.json().contains(home))
    }
}
