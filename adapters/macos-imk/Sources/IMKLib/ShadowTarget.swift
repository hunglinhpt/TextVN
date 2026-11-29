// SPDX-License-Identifier: GPL-3.0-or-later
//! ShadowTarget — SF-10 (P0-6 §6 bước 4): bọc `TextTarget` của client khi shadow engine đang ở
//! giữa một phím, ghi lại những gì mã cũ GỬI LÊN APP (ký tự xoá, chữ chốt) cho `EngineShadow`.
//! Chuẩn hoá giống vết vàng SF-1e (`TraceRecordingTarget`): `insert` = chốt chữ (thay marked nếu
//! có), `unmark` = chốt chữ marked, `deleteBackward`/`deleteSurroundingText` = xoá. Mọi thao tác vẫn
//! tới client thật nguyên vẹn — wrapper chỉ quan sát. G8: không log chữ.

import CoreBridge
import Foundation

final class ShadowTarget: TextTarget {
    private let inner: TextTarget
    private let shadow: EngineShadow
    /// Chữ marked mã cũ đang giữ (để `unmark` biết chốt chữ gì).
    private let markedText: () -> String

    init(_ inner: TextTarget, shadow: EngineShadow, markedText: @escaping () -> String) {
        self.inner = inner
        self.shadow = shadow
        self.markedText = markedText
    }

    func insert(_ text: String, replacementRange: NSRange) {
        shadow.legacySent(delete: 0, text: text)
        inner.insert(text, replacementRange: replacementRange)
    }

    func setMarked(_ text: String, selectionRange: NSRange) {
        inner.setMarked(text, selectionRange: selectionRange)
    }

    func unmark() {
        shadow.legacySent(delete: 0, text: markedText())
        inner.unmark()
    }

    func markedRange() -> NSRange { inner.markedRange() }

    func selectionRange() -> NSRange { inner.selectionRange() }

    func deleteBackward(count: Int) -> Bool {
        let ok = inner.deleteBackward(count: count)
        if ok { shadow.legacySent(delete: count, text: "") }
        return ok
    }

    func deleteSurroundingText(before: Int, after: Int) -> Bool {
        let ok = inner.deleteSurroundingText(before: before, after: after)
        if ok { shadow.legacySent(delete: before, text: "") }
        return ok
    }

    func textBeforeCaret() -> String? { inner.textBeforeCaret() }

    func selectedText() -> String? { inner.selectedText() }

    func text(in range: NSRange) -> String? { inner.text(in: range) }

    func moveLeft(count: Int) { inner.moveLeft(count: count) }
}
