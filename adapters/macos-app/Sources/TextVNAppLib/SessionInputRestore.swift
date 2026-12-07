// SPDX-License-Identifier: GPL-3.0-or-later
// SessionInputRestore.swift — E169: khoá màn hình rồi mở lại, macOS có thể để lại "ABC" thay vì TextVN.
//
// Màn hình đăng nhập/khoá (loginwindow) dùng bàn phím ASCII của hệ thống; sau khi mở khoá, nguồn nhập đang chọn có
// thể không còn là TextVN (người dùng không gõ được tiếng Việt, phải tự chọn lại ở thanh menu). TextVN.app lắng nghe
// thông báo khoá/mở khoá của hệ thống và CHỈ chọn lại TextVN khi trước lúc khoá TextVN đang là nguồn được chọn —
// không ép khi người dùng đang dùng bàn phím khác. Luật quyết định (`LockInputMemory`) thuần, có test; phần OS
// (TIS + thông báo) ở `SessionInputRestorer`. Cùng luật với khay Windows (`tray/src/session_lock.rs`).

import Carbon
import Cocoa

/// Việc cần làm sau một thông báo khoá/mở khoá.
public enum LockInputAction: Equatable {
    case none
    /// Chọn lại nguồn nhập có ID này.
    case restore(String)
}

/// Nhớ nguồn nhập TextVN đang chọn lúc khoá màn hình.
public struct LockInputMemory {
    /// Tiền tố ID nguồn nhập của TextVN (bundle IMK `vn.textvn.im` + mode).
    public static let textvnIDPrefix = "vn.textvn."

    private var remembered: String?
    private var locked = false

    public init() {}

    /// Lúc khoá. `currentID` = ID nguồn nhập đang chọn. Khoá lặp (không có mở khoá giữa chừng) không ghi đè: sau khi
    /// màn hình khoá hiện ra, nguồn nhập hệ thống không còn là TextVN và câu trả lời đúng là câu trả lời đầu tiên.
    public mutating func didLock(currentID: String?) {
        if locked { return }
        locked = true
        if let id = currentID, id.hasPrefix(Self.textvnIDPrefix) {
            remembered = id
        } else {
            remembered = nil
        }
    }

    /// Lúc mở khoá. `currentID` = ID nguồn nhập đang chọn sau khi mở khoá.
    public mutating func didUnlock(currentID: String?) -> LockInputAction {
        defer {
            locked = false
            remembered = nil
        }
        guard locked, let want = remembered else { return .none }
        // Đã đúng nguồn TextVN (cùng ID) thì không làm gì — tránh nhấp nháy chuyển nguồn.
        return currentID == want ? .none : .restore(want)
    }
}

/// Lắng nghe khoá/mở khoá và chọn lại nguồn nhập TextVN bằng TIS. Chỉ chạy trên main thread.
public final class SessionInputRestorer {
    public static let shared = SessionInputRestorer()

    /// Các lần thử sau khi mở khoá: macOS đổi nguồn nhập trễ khi cửa sổ lấy lại tiêu điểm.
    public static let retryDelays: [TimeInterval] = [0.7, 2.5, 6.0]

    private var memory = LockInputMemory()
    private var started = false

    public func start() {
        if started { return }
        started = true
        let center = DistributedNotificationCenter.default()
        center.addObserver(
            self, selector: #selector(screenLocked),
            name: Notification.Name("com.apple.screenIsLocked"), object: nil)
        center.addObserver(
            self, selector: #selector(screenUnlocked),
            name: Notification.Name("com.apple.screenIsUnlocked"), object: nil)
    }

    @objc private func screenLocked(_ note: Notification) {
        memory.didLock(currentID: Self.currentInputSourceID())
    }

    @objc private func screenUnlocked(_ note: Notification) {
        guard case let .restore(id) = memory.didUnlock(currentID: Self.currentInputSourceID()) else {
            return
        }
        for delay in Self.retryDelays {
            DispatchQueue.main.asyncAfter(deadline: .now() + delay) {
                // Lần sau thấy TextVN đã được chọn thì không làm gì.
                if Self.currentInputSourceID() != id { Self.select(id) }
            }
        }
    }

    static func currentInputSourceID() -> String? {
        guard let source = TISCopyCurrentKeyboardInputSource()?.takeRetainedValue(),
              let raw = TISGetInputSourceProperty(source, kTISPropertyInputSourceID)
        else { return nil }
        return Unmanaged<CFString>.fromOpaque(raw).takeUnretainedValue() as String
    }

    static func select(_ id: String) {
        let filter = [kTISPropertyInputSourceID as String: id] as CFDictionary
        guard let list = TISCreateInputSourceList(filter, false)?.takeRetainedValue()
                as? [TISInputSource],
              let source = list.first
        else { return }
        _ = TISSelectInputSource(source)
    }
}
