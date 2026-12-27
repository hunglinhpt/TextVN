// SPDX-License-Identifier: GPL-3.0-or-later
//! SessionDriver — SF-16 (P0-6 §6 bước 5, cutover macOS): session CÓ engine, chính sách IMK, là nơi DUY NHẤT
//! quyết định gõ/chốt/xoá/ăn phím (G22); adapter chỉ đưa sự kiện vào và thực thi lệnh trả về
//! (`SessionExecutor` ở IMKLib). Bọc C ABI `ime_session_*` (`IME_SCAP_ENGINE | IME_SCAP_POLICY_IMK`).
//!
//! Lỗi ABI ⇒ driver tự tắt (`isActive == false`) và controller quay về mã cũ (fail-open). G8: không log chữ.

import CTextVNFFI
import Foundation

/// Một lệnh session đã giải mã (`IME_SCMD_*`).
public struct SessionCmd: Equatable {
    public let kind: UInt32
    public let arg0: UInt32
    public let arg1: UInt32
    public let text: String

    public init(kind: UInt32, arg0: UInt32 = 0, arg1: UInt32 = 0, text: String = "") {
        self.kind = kind
        self.arg0 = arg0
        self.arg1 = arg1
        self.text = text
    }
}

public final class SessionDriver {
    private var session: OpaquePointer?

    /// Năng lực khai báo cho session: engine trong session + chính sách IMK — đúng cấu hình của bóng IMK
    /// (`Caps::none()` + `with_engine_imk`) đã chứng minh 0 lệch với mã cũ (SF-10). IMK không có key-up.
    public static let caps: UInt32 = UInt32(IME_SCAP_ENGINE) | UInt32(IME_SCAP_POLICY_IMK)

    /// `config` = JSON config engine (cùng dữ liệu mã cũ đưa `CoreBridge`). nil nếu không tạo được session.
    public init?(config: Data?) {
        var ptr: OpaquePointer?
        let rc: Int32 = (config ?? Data()).withUnsafeBytes { raw in
            var cfg = ime_session_config_v1()
            cfg.abi_version = UInt32(IME_SESSION_ABI_VERSION)
            cfg.caps = Self.caps
            cfg.config_json = raw.bindMemory(to: UInt8.self).baseAddress
            cfg.config_len = raw.count
            return ime_session_new(&cfg, &ptr)
        }
        // IME_ERR_CONFIG: session vẫn được tạo với cấu hình mặc định (non-fatal, như ime_instance_new).
        guard rc == IME_OK || rc == IME_ERR_CONFIG, let ptr else { return nil }
        session = ptr
    }

    deinit {
        if let session { ime_session_free(session) }
    }

    public var isActive: Bool { session != nil }

    // MARK: - sự kiện

    /// Phím xuống/lên (`vk`/`ch`/`mods` canonical — `KeyTranslator`).
    public func key(down: Bool, vk: UInt32, ch: UInt32, mods: UInt32, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(down ? IME_SEV_KEYDOWN : IME_SEV_KEYUP), vk: vk, ch: down ? ch : 0, mods: mods,
              nowMs: nowMs)
    }

    /// Ô nhập mới: app id, vai trò ô (field-detect), ô mật khẩu, terminal, caps ngữ cảnh engine (`IME_CAP_*`).
    public func focusIn(appID: String, role: UInt32, secure: Bool, terminal: Bool, engineCaps: UInt32,
                        nowMs: UInt64) -> [SessionCmd]? {
        var flags: UInt32 = 0
        if secure { flags |= UInt32(IME_SFOCUS_SECURE) }
        if terminal { flags |= UInt32(IME_SFOCUS_TERMINAL) }
        return event(kind: UInt32(IME_SEV_FOCUS_IN), ch: engineCaps, mods: flags, nowMs: nowMs, text: appID,
                     arg: role)
    }

    public func focusOut(nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_FOCUS_OUT), nowMs: nowMs)
    }

    /// Chiến lược xuất của ô hiện tại (`ime_strategy_resolve`, −1 = không rõ) + `config.non_preedit`.
    public func outputStrategy(hint: Int64, nonPreedit: Bool, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_OUTPUT_STRATEGY), mods: nonPreedit ? 1 : 0, nowMs: nowMs,
              arg: UInt32(bitPattern: Int32(truncatingIfNeeded: hint)))
    }

    /// Ngữ cảnh ô của phím sắp tới (`ime_session_set_context`): đúng dữ liệu mã cũ đẩy cho engine
    /// (`engine.setContext`) + chiến lược xuất (`strategyHint` = `ime_strategy_resolve`, `nonPreedit`).
    public func setContext(viOn: Bool, secure: Bool, role: UInt32, caps: UInt32, engineHint: Int64,
                           appID: String, strategyHint: Int64, nonPreedit: Bool) {
        guard let session else { return }
        let bytes = Array(appID.utf8)
        let rc: Int32 = bytes.withUnsafeBufferPointer { buf in
            ime_session_set_context(session, viOn ? 1 : 0, secure ? 1 : 0, role, caps, engineHint,
                                    bytes.isEmpty ? nil : buf.baseAddress, bytes.count, strategyHint,
                                    nonPreedit ? 1 : 0)
        }
        if rc != IME_OK { shutDown() }
    }

    /// Reset do toolkit/focus/app (`IME_SRESET_*`).
    public func reset(kind: UInt32, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_RESET), nowMs: nowMs, arg: kind)
    }

    /// Nhánh riêng của adapter đã chốt/bỏ chữ đang soạn trên client ⇒ session quên từ đó; lệnh của lượt reset
    /// bị bỏ (chữ đã ở trên client — không chốt lặp).
    public func resetApp(nowMs: UInt64) {
        _ = reset(kind: UInt32(IME_SRESET_APP), nowMs: nowMs)
    }

    /// SEL-2b (G19a): cộng số lỗi vừa sửa bằng `Ctrl+Shift+F7` vào Dream RSI `sel_fixes` của engine trong
    /// session (engine được lưu qua drain — cùng đường Linux `ime_session_note_sel_fixes`). Chỉ đếm (G8).
    public func noteSelFixes(_ n: UInt64) {
        guard let session, n > 0 else { return }
        _ = ime_session_note_sel_fixes(session, n)
    }

    public func caretMoved(nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_CARET_MOVED), nowMs: nowMs)
    }

    /// Chữ trước caret do adapter đọc được (≤ 256 ký tự).
    public func surrounding(_ before: String, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_SURROUNDING), nowMs: nowMs, text: before)
    }

    /// E227: trước phím này có nên đọc chữ quanh con trỏ không (người dùng vừa dừng tay, có thể đã bấm chuột).
    public func wantsContextCheck(vk: UInt32, nowMs: UInt64) -> Bool {
        guard let session else { return false }
        return ime_session_wants_context_check(session, vk, nowMs) == 1
    }

    /// E227: đối chiếu câu đang nhớ với chữ thật trước con trỏ; lệch thì session quên câu cũ.
    public func contextCheck(before: String, textAfter: Bool, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_CONTEXT_CHECK), nowMs: nowMs, text: before,
              arg: textAfter ? 1 : 0)
    }

    /// Timer adapter cấp đã nhảy.
    public func timer(id: UInt32, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_TIMER), nowMs: nowMs, arg: id)
    }

    /// Người dùng chọn / bỏ / hoàn tác gợi ý Trợ lý (`IME_SASSIST_*`, `index` = mục đã chọn).
    public func assistAction(_ action: UInt32, index: UInt32, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_ASSIST_ACTION), ch: index, nowMs: nowMs, arg: action)
    }

    /// EMOJI-6d: chọn mục bảng emoji inline (chuột trong IMK candidate panel) ⇒ `IME_SEV_EMOJI_ACCEPT`.
    public func emojiAccept(index: UInt32, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_EMOJI_ACCEPT), ch: index, nowMs: nowMs, arg: index)
    }

    /// Một message IPC v1 (thân JSON, không prefix) cho session — vd. kill-switch Trợ lý `"assist"` (D20).
    public func ipc(_ json: Data, nowMs: UInt64) -> [SessionCmd]? {
        event(kind: UInt32(IME_SEV_IPC), nowMs: nowMs, text: String(decoding: json, as: UTF8.self))
    }

    /// SF-18 (G19): lưu hồ sơ học của engine trong session vào `config.json` (`ime_session_style_persist`, cùng
    /// thân với `ime_style_profile_persist`). `false` = lỗi đọc/ghi (phần chờ giữ cho lần sau).
    @discardableResult
    public func stylePersist(path: String) -> Bool {
        guard let session else { return false }
        let bytes = Array(path.utf8)
        let rc: Int32 = bytes.withUnsafeBufferPointer { buf in
            ime_session_style_persist(session, buf.baseAddress, buf.count)
        }
        return rc == IME_OK
    }

    /// P4-13: bộ kiểm chính tả của OS cho Trợ lý của engine trong session (`ime_session_set_spell_provider`;
    /// nil = từ điển dựng sẵn) — cùng chuyển đổi với bóng.
    public func setSpellProvider(_ provider: ime_os_spell_v1?) {
        guard let session else { return }
        let rc: Int32
        if var p = provider {
            rc = ime_session_set_spell_provider(session, &p)
        } else {
            rc = ime_session_set_spell_provider(session, nil)
        }
        if rc != IME_OK { Diagnostics.log("SF-16 session spell provider rc=\(rc)") }
    }

    public func reloadConfig(_ json: Data) {
        guard let session else { return }
        let rc = json.withUnsafeBytes { raw in
            ime_session_reload_config(session, raw.bindMemory(to: UInt8.self).baseAddress, raw.count)
        }
        if rc != IME_OK, rc != IME_ERR_CONFIG { shutDown() }
    }

    // MARK: - LOOP-1 đường chậm

    public func setIdlePoll(_ on: Bool) {
        guard let session else { return }
        if ime_session_set_idle_poll(session, on ? 1 : 0) != IME_OK { shutDown() }
    }

    /// Chạy việc đường chậm trong `budgetUs`; `pending` = còn việc chờ (hẹn lượt kế).
    public func pollIdle(budgetUs: UInt32, nowMs: UInt64) -> (cmds: [SessionCmd], pending: Bool)? {
        guard let session else { return nil }
        var out = ime_session_out_v1()
        out.abi_version = UInt32(IME_SESSION_ABI_VERSION)
        var pending: Int32 = 0
        guard ime_session_poll_idle(session, budgetUs, nowMs, &out, &pending) == IME_OK else {
            shutDown()
            return nil
        }
        return (Self.decode(&out), pending != 0)
    }

    // MARK: - MATH-4 Smart Formula Paste

    public struct SmartPasteResult: Equatable {
        public let text: String
        public let mathml: String?
        public let html: String?
    }

    /// MATH-4 (G22): chuyển đổi công thức clipboard theo app/mode hiện hành của session + Dream RSI.
    /// Trả `nil` nếu nội dung không phải công thức, bị từ chối cứng, hoặc tính năng/ô secure chặn.
    public func smartPaste(_ clipboardText: String) -> SmartPasteResult? {
        guard let session else { return nil }
        let input = Array(clipboardText.utf8)
        guard !input.isEmpty else { return nil }
        let cap = 65_536
        var textBuf = [UInt8](repeating: 0, count: cap)
        var mmlBuf = [UInt8](repeating: 0, count: cap)
        var htmlBuf = [UInt8](repeating: 0, count: cap)
        var textLen: Int = 0
        var mmlLen: Int = 0
        var htmlLen: Int = 0
        let rc: Int32 = input.withUnsafeBufferPointer { inPtr in
            textBuf.withUnsafeMutableBufferPointer { tPtr in
                mmlBuf.withUnsafeMutableBufferPointer { mPtr in
                    htmlBuf.withUnsafeMutableBufferPointer { hPtr in
                        ime_session_smart_paste(
                            session,
                            inPtr.baseAddress, inPtr.count,
                            tPtr.baseAddress, cap, &textLen,
                            mPtr.baseAddress, cap, &mmlLen,
                            hPtr.baseAddress, cap, &htmlLen
                        )
                    }
                }
            }
        }
        guard rc == IME_OK, textLen > 0 else { return nil }
        let text = String(decoding: textBuf[..<min(textLen, cap)], as: UTF8.self)
        let mathml = mmlLen > 0 ? String(decoding: mmlBuf[..<min(mmlLen, cap)], as: UTF8.self) : nil
        let html = htmlLen > 0 ? String(decoding: htmlBuf[..<min(htmlLen, cap)], as: UTF8.self) : nil
        return SmartPasteResult(text: text, mathml: mathml, html: html)
    }

    // MARK: - private

    private func shutDown() {
        Diagnostics.log("SF-16 session off (ABI error) — controller falls back to legacy")
        if let s = session { ime_session_free(s) }
        session = nil
    }

    private func event(kind: UInt32, vk: UInt32 = 0, ch: UInt32 = 0, mods: UInt32 = 0, nowMs: UInt64,
                       text: String = "", arg: UInt32 = 0) -> [SessionCmd]? {
        guard let session else { return nil }
        let bytes = Array(text.utf8)
        var out = ime_session_out_v1()
        out.abi_version = UInt32(IME_SESSION_ABI_VERSION)
        let rc: Int32 = bytes.withUnsafeBufferPointer { buf in
            var ev = ime_session_event_v1()
            ev.abi_version = UInt32(IME_SESSION_ABI_VERSION)
            ev.kind = kind
            ev.vk = vk
            ev.ch = ch
            ev.mods = mods
            ev.now_ms = nowMs
            ev.text = bytes.isEmpty ? nil : buf.baseAddress
            ev.text_len = bytes.count
            ev.arg = arg
            return ime_session_event(session, &ev, &out)
        }
        guard rc == IME_OK else {
            shutDown()
            return nil
        }
        return Self.decode(&out)
    }

    static func decode(_ out: inout ime_session_out_v1) -> [SessionCmd] {
        let count = min(Int(out.count), Int(IME_SESSION_MAX_CMDS))
        let arena: [UInt8] = withUnsafeBytes(of: &out.arena) { Array($0) }
        return withUnsafeBytes(of: &out.cmds) { raw -> [SessionCmd] in
            let cmds = raw.bindMemory(to: ime_session_cmd_v1.self)
            return cmds.prefix(count).map { c in
                let off = Int(c.text_off)
                let len = Int(c.text_len)
                let text: String
                if len > 0, off >= 0, off + len <= arena.count {
                    text = String(decoding: arena[off ..< off + len], as: UTF8.self)
                } else {
                    text = ""
                }
                return SessionCmd(kind: c.kind, arg0: c.arg0, arg1: c.arg1, text: text)
            }
        }
    }
}
