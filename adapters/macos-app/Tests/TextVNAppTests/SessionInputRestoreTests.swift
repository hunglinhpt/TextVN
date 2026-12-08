// SPDX-License-Identifier: GPL-3.0-or-later
// SessionInputRestoreTests.swift — E169: luật chọn lại TextVN sau khi mở khoá màn hình (dương/âm/biên).

import XCTest
@testable import TextVNAppLib

final class SessionInputRestoreTests: XCTestCase {
    private let vi = "vn.textvn.im.vi"
    private let en = "vn.textvn.im.en"
    private let abc = "com.apple.keylayout.ABC"

    /// Dương: đang dùng TextVN → khoá → mở khoá mà hệ thống để lại ABC ⇒ chọn lại ĐÚNG mode TextVN trước đó.
    func testRestoresExactTextVNSourceAfterUnlock() {
        for id in [vi, en] {
            var m = LockInputMemory()
            m.didLock(currentID: id)
            XCTAssertEqual(m.didUnlock(currentID: abc), .restore(id))
        }
    }

    /// Âm: trước khoá đang dùng bàn phím khác ⇒ KHÔNG ép TextVN. Chưa từng khoá ⇒ không làm gì.
    func testDoesNotForceTextVNWhenAnotherSourceWasActive() {
        var m = LockInputMemory()
        m.didLock(currentID: abc)
        XCTAssertEqual(m.didUnlock(currentID: abc), .none)
        var fresh = LockInputMemory()
        XCTAssertEqual(fresh.didUnlock(currentID: abc), .none)
        var nilID = LockInputMemory()
        nilID.didLock(currentID: nil)
        XCTAssertEqual(nilID.didUnlock(currentID: abc), .none)
    }

    /// Biên: mở khoá mà TextVN đã đúng là nguồn đang chọn ⇒ không chuyển (không nhấp nháy).
    func testNoSwitchWhenAlreadyOnSameSource() {
        var m = LockInputMemory()
        m.didLock(currentID: vi)
        XCTAssertEqual(m.didUnlock(currentID: vi), .none)
    }

    /// Biên: khoá lặp không ghi đè câu trả lời đầu (sau khi màn hình khoá hiện, nguồn hệ thống là ABC); mở khoá lặp
    /// chỉ chọn lại một lần; vòng khoá sau độc lập.
    func testRepeatedLockKeepsFirstAnswerAndRoundsAreIndependent() {
        var m = LockInputMemory()
        m.didLock(currentID: vi)
        m.didLock(currentID: abc)
        XCTAssertEqual(m.didUnlock(currentID: abc), .restore(vi))
        XCTAssertEqual(m.didUnlock(currentID: abc), .none)
        m.didLock(currentID: en)
        XCTAssertEqual(m.didUnlock(currentID: abc), .restore(en))
    }

    /// Chỉ nhận nguồn của TextVN (tiền tố), không nhận IME hãng khác.
    func testIgnoresOtherInputMethods() {
        var m = LockInputMemory()
        m.didLock(currentID: "com.apple.inputmethod.VietnameseIM.VietnameseTelex")
        XCTAssertEqual(m.didUnlock(currentID: abc), .none)
        XCTAssertTrue(SessionInputRestorer.retryDelays.count >= 2)
        XCTAssertTrue(SessionInputRestorer.retryDelays.allSatisfy { $0 > 0 && $0 <= 10 })
    }

    /// E177: mở khoá trả `.restore(id)` ngay cả khi nguồn tại t=0 tạm khớp (tránh bỏ qua timer trễ 0.7-6s).
    func testE177DeferredUnlockRestoresEvenWhenMatchingAtT0() {
        var m = LockInputMemory()
        m.didLock(currentID: vi)
        XCTAssertEqual(m.didUnlockForDeferredRestore(), .restore(vi))
        // Đã tiêu thụ một lần -> lần kế tiếp không lặp.
        XCTAssertEqual(m.didUnlockForDeferredRestore(), .none)
        // Âm: nguồn không phải TextVN -> `.none`.
        m.didLock(currentID: abc)
        XCTAssertEqual(m.didUnlockForDeferredRestore(), .none)
    }
}
