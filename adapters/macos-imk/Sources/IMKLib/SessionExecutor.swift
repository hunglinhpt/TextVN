// SPDX-License-Identifier: GPL-3.0-or-later
//! SessionExecutor — SF-16 (cutover macOS): thực thi lệnh của `textvn-session` (`SessionCmd`) lên client IMK
//! (`TextTarget`). KHÔNG quyết định nghiệp vụ (G22, SF-8) — chỉ đổi lệnh sang đúng thao tác mà mã cũ
//! (`ApplyReplace.execute`) dùng để app thấy y như trước:
//!
//! | Lệnh session | Thao tác client |
//! |---|---|
//! | `SET_PREEDIT(text)` | `setMarked(text, caret = utf16Count)`; text rỗng = gỡ marked còn hiện |
//! | `RETRACT_PREEDIT` | `setMarked("")` — gỡ glyph KHÔNG chốt (unmark sẽ chốt — review R1 F4) |
//! | `COMMIT(text)` | `insert(text, markedRange)` nếu đang có marked, không thì `insert(text, .notFound)` |
//! | `DELETE_BEFORE(n)` | `deleteBackward(n)` |
//! | `EAT_KEY` / `FORWARD_KEY` | quyết định phím (trả cho `handle`) |
//! | `CARET_LEFT(n)` | `moveLeft(n)` — Math template đặt caret vào trong ngoặc (E122, như `ApplyReplace` mã cũ) |
//!
//! Lệnh còn lại (chữ mờ, trợ lý, timer, IPC, chỉ báo chế độ) trả về `sideEffects` để controller xử lý bằng
//! UI/timer native. G8: không log chữ.

import CoreBridge
import CTextVNFFI
import Foundation

final class SessionExecutor {
    /// Kết quả áp một lô lệnh.
    struct Result {
        /// `true` = ăn phím, `false` = phím đi tiếp tới app, `nil` = lô không có quyết định phím.
        var eaten: Bool?
        /// Lệnh không phải thao tác văn bản — controller xử lý (chữ mờ, trợ lý, timer, IPC, chế độ).
        var sideEffects: [SessionCmd] = []
        /// Thao tác xoá bị app từ chối (fail-open: controller ghi log, không lặp).
        var deleteRejected = false
    }

    /// Marked text adapter đang hiển thị (giống `MarkedState` của mã cũ).
    let marked: MarkedState

    init(marked: MarkedState) {
        self.marked = marked
    }

    func apply(_ cmds: [SessionCmd], to target: TextTarget) -> Result {
        var r = Result()
        for cmd in cmds {
            switch cmd.kind {
            case UInt32(IME_SCMD_SET_PREEDIT):
                if cmd.text.isEmpty {
                    if !marked.isEmpty {
                        target.setMarked("", selectionRange: NSRange(location: 0, length: 0))
                    }
                    marked.clear()
                } else {
                    target.setMarked(cmd.text, selectionRange: NSRange(location: cmd.text.utf16Count, length: 0))
                    marked.set(cmd.text)
                }
            case UInt32(IME_SCMD_RETRACT_PREEDIT):
                target.setMarked("", selectionRange: NSRange(location: 0, length: 0))
                marked.clear()
            case UInt32(IME_SCMD_COMMIT):
                let range = marked.isEmpty ? NSRange.notFound : target.markedRange()
                target.insert(cmd.text, replacementRange: range)
                marked.clear()
            case UInt32(IME_SCMD_DELETE_BEFORE):
                let n = Int(cmd.arg0)
                if n > 0, !target.deleteBackward(count: n) {
                    r.deleteRejected = true
                    Diagnostics.log("SF-16 deleteBackward rejected (\(n)) — fail-open")
                }
            case UInt32(IME_SCMD_EAT_KEY):
                r.eaten = true
            case UInt32(IME_SCMD_FORWARD_KEY):
                r.eaten = false
            case UInt32(IME_SCMD_CARET_LEFT):
                // E122: Math template (`\frac{}{}`…) — caret vào trong ngoặc SAU khi chữ đã chốt (session phát sau Commit).
                if cmd.arg0 > 0 {
                    target.moveLeft(count: Int(cmd.arg0))
                }
            case UInt32(IME_SCMD_ENGINE_RESET):
                // Session sở hữu engine và đã tự reset (SF-3 R2-171/E78) — lệnh này chỉ cho adapter còn engine riêng.
                break
            default:
                r.sideEffects.append(cmd)
            }
        }
        return r
    }
}
