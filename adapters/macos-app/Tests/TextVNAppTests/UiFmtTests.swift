// SPDX-License-Identifier: GPL-3.0-or-later
// UiFmtTests.swift — U-1: hàm thay chỗ giữ `{ten}` sinh từ data/ui/strings.toml (một nguồn cho 3 hệ điều hành).

import XCTest
@testable import TextVNAppLib

final class UiFmtTests: XCTestCase {
    /// Dương: thay mọi lần xuất hiện; âm: chỗ giữ lạ để nguyên; biên: không tham số, tham số thừa.
    func testU1FmtPositiveNegativeBoundary() {
        XCTAssertEqual(UiStrings.fmt("Chào {ten}, {ten}!", ["ten": "An"]), "Chào An, An!")
        XCTAssertEqual(UiStrings.fmt("Chào {la}", ["ten": "An"]), "Chào {la}")
        XCTAssertEqual(UiStrings.fmt("không có tham số", [:]), "không có tham số")
        XCTAssertEqual(UiStrings.fmt("x", ["thua": "y"]), "x")
    }
}
