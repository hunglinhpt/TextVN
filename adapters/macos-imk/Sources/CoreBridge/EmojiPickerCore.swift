// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-7 phần 2b — bọc C ABI `ime_emoji_picker_*`: bộ chọn Emoji DÙNG CHUNG 3 OS
//! (`textvn_session::emoji::EmojiPicker`, P0-6 §5). Máy trạng thái (ô tìm, nhóm, chọn, cuộn,
//! chọn nhanh 1..9) và MRU + Dream RSI (G19, qua engine của `ImeEngine`) nằm ở Rust; macOS chỉ
//! ánh xạ phím và vẽ. G8: không log ô tìm hay glyph.

import CTextVNFFI
import Foundation

/// Phím đã chuẩn hoá (khớp `IME_EPK_KEY_*`).
public enum EmojiPickerKey: UInt32 {
    case escape = 1
    case enter = 2
    case tab = 3
    case shiftTab = 4
    case backspace = 5
    case left = 6
    case right = 7
    case up = 8
    case down = 9
    case char = 10
}

/// Kết quả một thao tác (khớp `IME_EPK_*`).
public enum EmojiPickerResult: Equatable {
    case notOpen
    case redraw
    /// Chèn glyph này; MRU + Dream RSI đã ghi ở engine (KHÔNG gọi `emojiRecordUse` lần nữa).
    case commit(String)
    case closed
}

/// Ảnh chụp để vẽ (`ime_emoji_view_v1`).
public struct EmojiPickerSnapshot: Equatable {
    public var open = false
    public var category: UInt8 = 0
    /// Chỉ số mục đang chọn trong toàn bộ kết quả.
    public var selected = 0
    /// Chỉ số (toàn bộ) của `visibleItems[0]`.
    public var firstVisible = 0
    public var total = 0
    public var query = ""
    public var visibleItems: [EmojiItem] = []

    public init() {}
}

/// Bộ chọn dùng chung. **Không thread-safe** — gọi trên thread của IMK như `ImeEngine`.
public final class EmojiPickerCore {
    private var handle: OpaquePointer?

    /// `grid == true`: lưới 8×5 / 120 mục (macOS); `false`: danh sách 9/trang.
    public init?(grid: Bool = true) {
        var p: OpaquePointer?
        let layout = grid ? UInt32(IME_EPK_LAYOUT_GRID) : UInt32(IME_EPK_LAYOUT_LIST)
        guard ime_emoji_picker_new(layout, &p) == IME_OK, p != nil else { return nil }
        handle = p
    }

    deinit {
        ime_emoji_picker_free(handle)
        handle = nil
    }

    public func open(_ engine: ImeEngine) {
        _ = ime_emoji_picker_open(handle, engine.instance)
    }

    public func close() {
        _ = ime_emoji_picker_close(handle)
    }

    public func switchCategory(_ engine: ImeEngine, _ category: UInt8) {
        _ = ime_emoji_picker_switch_category(handle, engine.instance, UInt32(category))
    }

    public func scroll(rows: Int) {
        _ = ime_emoji_picker_scroll(handle, Int32(clamping: rows))
    }

    public func key(_ engine: ImeEngine, _ key: EmojiPickerKey, ch: UInt32 = 0) -> EmojiPickerResult {
        var buf = [UInt8](repeating: 0, count: Int(IME_EPK_TEXT_MAX))
        var len = 0
        let h = handle
        let rc: Int32 = buf.withUnsafeMutableBufferPointer { b in
            ime_emoji_picker_key(h, engine.instance, key.rawValue, ch, b.baseAddress, b.count, &len)
        }
        return Self.result(rc, buf, len)
    }

    /// Chọn trực tiếp mục `index` (chỉ số toàn bộ — click chuột).
    public func pick(_ engine: ImeEngine, index: Int) -> EmojiPickerResult {
        guard index >= 0 else { return .redraw }
        var buf = [UInt8](repeating: 0, count: Int(IME_EPK_TEXT_MAX))
        var len = 0
        let h = handle
        let rc: Int32 = buf.withUnsafeMutableBufferPointer { b in
            ime_emoji_picker_pick(h, engine.instance, UInt32(index), b.baseAddress, b.count, &len)
        }
        return Self.result(rc, buf, len)
    }

    public func snapshot() -> EmojiPickerSnapshot {
        var v = ime_emoji_view_v1()
        v.abi_version = UInt32(IME_EMOJI_PICKER_ABI_VERSION)
        guard ime_emoji_picker_view(handle, &v) == IME_OK else { return EmojiPickerSnapshot() }
        var s = EmojiPickerSnapshot()
        s.open = v.open != 0
        s.category = UInt8(truncatingIfNeeded: v.category)
        s.selected = Int(v.selected)
        s.firstVisible = Int(v.first_visible)
        s.total = Int(v.total)
        let queryLen = Int(v.query_len)
        s.query = withUnsafeBytes(of: v.query) { raw in
            String(decoding: raw.prefix(queryLen), as: UTF8.self)
        }
        let count = min(Int(v.count), Int(IME_EPK_VIEW_MAX))
        let category = s.category
        let textMax = Int(IME_EPK_TEXT_MAX)
        let stride = MemoryLayout<ime_emoji_item_v1>.stride
        s.visibleItems = withUnsafeBytes(of: v.items) { raw -> [EmojiItem] in
            guard let base = raw.baseAddress else { return [] }
            var out: [EmojiItem] = []
            out.reserveCapacity(count)
            for k in 0..<count {
                let item = base.advanced(by: k * stride)
                let glyph = String(cString: item.assumingMemoryBound(to: CChar.self))
                let code = String(cString: item.advanced(by: textMax).assumingMemoryBound(to: CChar.self))
                out.append(EmojiItem(glyph: glyph, shortcode: code, category: category))
            }
            return out
        }
        return s
    }

    private static func result(_ rc: Int32, _ buf: [UInt8], _ len: Int) -> EmojiPickerResult {
        if rc == Int32(IME_EPK_COMMIT) {
            return .commit(String(decoding: buf.prefix(len), as: UTF8.self))
        }
        if rc == Int32(IME_EPK_CLOSED) { return .closed }
        if rc == Int32(IME_EPK_NOT_OPEN) { return .notOpen }
        return .redraw
    }
}
