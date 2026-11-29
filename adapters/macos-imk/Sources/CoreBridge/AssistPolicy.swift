// SPDX-License-Identifier: GPL-3.0-or-later
//! AssistPolicy — SF-5 (P0-6 §5 assist): luật quyết định của Trợ lý do `textvn-session` quyết
//! (C ABI `ime_assist_*`, G22). Adapter IMK chỉ đưa phím (vk canonical, ch, mods).

import CTextVNFFI
import Foundation

public enum AssistPolicy {
    /// R-3 / AS-050 (E105): phím tới ảnh hưởng trạng thái hoàn tác tự sửa câu thế nào.
    public enum UndoKey: Equatable {
        /// Modifier đứng riêng — giữ trạng thái.
        case keep
        /// Phím khác — trạng thái hết hiệu lực.
        case clear
        /// `Cmd+Z` (bỏ qua Caps Lock) — thử hoàn tác.
        case undo
    }

    /// Cửa sổ hoàn tác (giây) — `IME_ASSIST_UNDO_WINDOW_MS` của session.
    public static let undoWindowSeconds: TimeInterval = Double(IME_ASSIST_UNDO_WINDOW_MS) / 1000.0

    /// Luật hoàn tác dùng chung (macOS: `Cmd+Z`).
    public static func undoKey(vk: UInt32, mods: UInt32) -> UndoKey {
        switch ime_assist_undo_key(vk, mods, 1) {
        case Int32(IME_AUNDO_UNDO): return .undo
        case Int32(IME_AUNDO_KEEP): return .keep
        default: return .clear
        }
    }

    /// SF-10 mục 5 (E108): app có bị tắt Trợ lý riêng theo `assist.per_app` không — luật chung 3 OS
    /// (`ime_assist_app_disabled`, không phân biệt hoa/thường cả khoá lẫn bundle id). Trước E108 Swift
    /// so nguyên chữ (`per_app[appID]`) còn Windows hạ chữ ⇒ cùng config, khác kết quả.
    public static func appDisabled(perApp: [String: Bool], appID: String) -> Bool {
        guard !perApp.isEmpty, !appID.isEmpty else { return false }
        let doc: [String: Any] = ["assist": ["per_app": perApp]]
        guard let data = try? JSONSerialization.data(withJSONObject: doc) else { return false }
        return data.withUnsafeBytes { (raw: UnsafeRawBufferPointer) -> Bool in
            let base = raw.bindMemory(to: UInt8.self).baseAddress
            return appID.withCString { ime_assist_app_disabled(base, raw.count, $0) == 1 }
        }
    }

    /// R2-154/155: phím này hẹn lại timer idle 1 s (chữ/dấu câu/xoá khi tiếng Việt bật)?
    public static func idleArms(vk: UInt32, ch: UInt32, mods: UInt32, viEnabled: Bool) -> Bool {
        ime_assist_idle_arms(vk, ch, mods, viEnabled ? 1 : 0) == 1
    }
}
