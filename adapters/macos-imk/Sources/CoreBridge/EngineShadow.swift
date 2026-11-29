// SPDX-License-Identifier: GPL-3.0-or-later
//! EngineShadow — SF-10 (P0-6 §6 bước 4): session CÓ engine (chính sách IMK) chạy song song mã cũ
//! của controller khi `TEXTVN_SESSION_SHADOW=1` (CI/dev). Bộ so là MỘT nguồn cho 3 OS —
//! `textvn_session::shadow` qua C ABI `ime_shadow_*` (G22); file này chỉ đưa dữ liệu và ghi log.
//!
//! Mỗi phím: `begin` → mã cũ chạy (thao tác lên app đi qua `legacySent`, nhánh riêng gọi `note`) →
//! `key`. Lệch ⇒ ghi TÊN trường + số đếm vào `TEXTVN_SESSION_SHADOW_LOG` (G8: không bao giờ chữ).
//! Mã cũ vẫn là thứ DUY NHẤT được áp. Lỗi ABI ⇒ shadow tự tắt.

import CTextVNFFI
import Foundation

public final class EngineShadow {
    /// Đường đi của phím hiện tại (chỉ nâng mức) — `IME_SHADOW_ROUTE_*`.
    public enum Route: UInt32 {
        /// Phím tới session ⇒ đưa vào + so.
        case feed = 0
        /// Đã tới session nhưng mã cũ rẽ nhánh session chưa có ⇒ đưa vào, resync, không so.
        case feedResync = 1
        /// Nhánh riêng adapter tiêu thụ, engine/document không đổi ⇒ bỏ qua.
        case skip = 2
        /// Nhánh riêng adapter tiêu thụ và đổi engine/document ⇒ resync.
        case resync = 3
    }

    private var shadow: OpaquePointer?
    private let logURL: URL?
    /// Đang giữa `begin` và `key`.
    public private(set) var inKey = false

    /// Bật nếu env `TEXTVN_SESSION_SHADOW=1`; `config` = JSON config engine cũ đang dùng.
    public static func fromEnvironment(config: Data?) -> EngineShadow? {
        let env = ProcessInfo.processInfo.environment
        guard env["TEXTVN_SESSION_SHADOW"] == "1" else { return nil }
        let log = env["TEXTVN_SESSION_SHADOW_LOG"].flatMap { $0.isEmpty ? nil : URL(fileURLWithPath: $0) }
        let s = EngineShadow(config: config, logURL: log)
        s?.log("SF-SO shadow on (session engine, IMK)")
        return s
    }

    /// Bật bất kể env (test). nil nếu không tạo được bóng.
    public init?(config: Data?, logURL: URL? = nil) {
        self.logURL = logURL
        var ptr: OpaquePointer?
        let rc: Int32 = (config ?? Data()).withUnsafeBytes { raw in
            ime_shadow_new(UInt32(IME_SHADOW_POLICY_IMK),
                           raw.bindMemory(to: UInt8.self).baseAddress, raw.count, &ptr)
        }
        guard rc == IME_OK, let ptr else { return nil }
        shadow = ptr
    }

    deinit {
        if let shadow {
            log(summaryLine())
            ime_shadow_free(shadow)
        }
    }

    public var isActive: Bool { shadow != nil }

    /// Số phím đã so / lệch / resync.
    public var stats: (keys: UInt32, mismatches: UInt32, resyncs: UInt32) {
        var k: UInt32 = 0
        var m: UInt32 = 0
        var r: UInt32 = 0
        if let shadow { _ = ime_shadow_stats(shadow, &k, &m, &r) }
        return (k, m, r)
    }

    public func summaryLine() -> String {
        let s = stats
        return "SF-SO shadow summary keys=\(s.keys) mismatches=\(s.mismatches) resyncs=\(s.resyncs)"
    }

    func log(_ line: String) {
        Diagnostics.log(line)
        guard let logURL else { return }
        let data = Data("textvn: \(line)\n".utf8)
        if let h = try? FileHandle(forWritingTo: logURL) {
            h.seekToEndOfFile()
            h.write(data)
            try? h.close()
        } else {
            try? data.write(to: logURL)
        }
    }

    private func check(_ rc: Int32) {
        guard rc < 0, rc != IME_SHADOW_NOT_COMPARED, let s = shadow else { return }
        log("SF-SO shadow off (session ABI error)")
        shadow = nil
        ime_shadow_free(s)
    }

    /// Config engine cũ vừa nạp lại.
    public func reloadConfig(_ json: Data) {
        guard let shadow else { return }
        let rc = json.withUnsafeBytes { raw in
            ime_shadow_reload_config(shadow, raw.bindMemory(to: UInt8.self).baseAddress, raw.count)
        }
        check(rc)
    }

    /// Đầu phím: chế độ Việt/Anh của mã cũ TRƯỚC phím.
    public func begin(viOn: Bool, nowMs: UInt64) {
        guard let shadow else { return }
        inKey = true
        check(ime_shadow_begin(shadow, viOn ? 1 : 0, nowMs))
    }

    /// Ngữ cảnh ô mã cũ vừa đẩy cho engine (`engineHint`) và chiến lược xuất (`strategyHint`,
    /// `nonPreedit`).
    public func setContext(secure: Bool, role: UInt32, caps: UInt32, engineHint: Int64,
                           appID: String, strategyHint: Int64, nonPreedit: Bool) {
        guard let shadow else { return }
        let rc = appID.withCString {
            ime_shadow_set_context(shadow, secure ? 1 : 0, role, caps, engineHint, $0,
                                   strategyHint, nonPreedit ? 1 : 0)
        }
        check(rc)
    }

    /// Nhánh của phím hiện tại (chỉ nâng mức).
    public func note(_ route: Route) {
        guard let shadow else { return }
        check(ime_shadow_note(shadow, route.rawValue))
    }

    /// Mã cũ xoá `delete` ký tự / chốt `text` trong phím hiện tại.
    public func legacySent(delete: Int, text: String) {
        guard let shadow else { return }
        var t = text
        let rc = t.withUTF8 { buf in
            ime_shadow_legacy_sent(shadow, UInt32(clamping: max(0, delete)), buf.baseAddress, buf.count)
        }
        check(rc)
    }

    /// Mã cũ vừa vẽ lại chữ mờ (`updatePredictionPreview`): `peek` của engine cũ + cổng
    /// `GhostPolicy` đã đo (SF-10 mục 2 — bộ so áp luật chung, bỏ cổng Trợ lý).
    public func legacyGhost(peek: String?, gates: UInt32) {
        guard let shadow else { return }
        let rc: Int32
        if var p = peek {
            rc = p.withUTF8 { buf in
                ime_shadow_legacy_ghost(shadow, buf.baseAddress, buf.count, gates)
            }
        } else {
            rc = ime_shadow_legacy_ghost(shadow, nil, 0, gates)
        }
        check(rc)
    }

    /// SF-11 (2b-5): bộ kiểm chính tả OS của Trợ lý mã cũ (`nil` = từ điển dựng sẵn) — để bóng kiểm cùng
    /// từ điển. Provider phải sống suốt đời bóng (MacSpellProvider là singleton).
    public func setSpellProvider(_ provider: ime_os_spell_v1?) {
        guard let shadow else { return }
        if var p = provider {
            check(ime_shadow_set_spell_provider(shadow, &p))
        } else {
            check(ime_shadow_set_spell_provider(shadow, nil))
        }
    }

    /// SF-11 (2b-5): timer dừng gõ của mã cũ nhảy — `issues` = kết quả kiểm câu mã cũ (ON_DEMAND, E112).
    /// Lệch ⇒ ghi TÊN trường (G8).
    public func assistIdle(_ issues: [AssistIssue]) {
        guard let shadow else { return }
        let kinds = issues.map { $0.kind }
        let starts = issues.map { $0.start }
        let ends = issues.map { $0.end }
        let rc = kinds.withUnsafeBufferPointer { k in
            starts.withUnsafeBufferPointer { a in
                ends.withUnsafeBufferPointer { b in
                    ime_shadow_assist_idle(shadow, k.baseAddress, a.baseAddress, b.baseAddress, issues.count)
                }
            }
        }
        if rc == IME_SHADOW_NOT_COMPARED { return }
        check(rc)
        if rc > 0 {
            let s = stats
            log("SF-SO shadow mismatch idle fields=assist (keys " + String(s.keys)
                + ", total " + String(s.mismatches) + ")")
        }
    }

    /// Mã cũ đổi engine/document ngoài phím (commitComposition, mất focus, Ctrl tap…).
    public func resync(nowMs: UInt64, onlyIfIdle: Bool = false) {
        guard let shadow else { return }
        check(ime_shadow_resync(shadow, onlyIfIdle ? 1 : 0, nowMs))
    }

    public func focusOut() {
        guard let shadow else { return }
        check(ime_shadow_focus_out(shadow))
    }

    /// Cuối phím: đưa phím (`vk`/`ch`/`mods` canonical) vào session rồi so với kết quả mã cũ.
    /// Trả mặt nạ lệch (0 = khớp) hoặc nil khi không so.
    @discardableResult
    public func key(down: Bool, vk: UInt32, ch: UInt32, mods: UInt32, nowMs: UInt64,
                    legacyEaten: Bool, legacyPreedit: String, legacyViOn: Bool) -> UInt32? {
        inKey = false
        guard let shadow else { return nil }
        var pre = legacyPreedit
        let rc = pre.withUTF8 { buf in
            ime_shadow_key(shadow, down ? 1 : 0, vk, ch, mods, nowMs, legacyEaten ? 1 : 0,
                           buf.baseAddress, buf.count, legacyViOn ? 1 : 0)
        }
        if rc == IME_SHADOW_NOT_COMPARED { return nil }
        check(rc)
        guard rc >= 0 else { return nil }
        let mask = UInt32(rc)
        let s = stats
        if s.keys == 1 { log("SF-SO shadow comparing keys") }
        if mask != 0 {
            // G8: chỉ tên trường + số đếm.
            log("SF-SO shadow mismatch \(down ? "keydown" : "keyup") fields=\(Self.fieldNames(mask)) "
                + "(keys \(s.keys), total \(s.mismatches))")
        }
        return mask
    }

    /// Tên trường lệch (khớp `textvn_session::shadow::field_names`).
    public static func fieldNames(_ mask: UInt32) -> String {
        let names: [(UInt32, String)] = [
            (UInt32(IME_SHADOW_F_EATEN), "eaten"),
            (UInt32(IME_SHADOW_F_DELETE), "delete"),
            (UInt32(IME_SHADOW_F_COMMIT), "commit"),
            (UInt32(IME_SHADOW_F_PREEDIT), "preedit"),
            (UInt32(IME_SHADOW_F_MODE), "mode"),
            (UInt32(IME_SHADOW_F_GHOST), "ghost"),
            (UInt32(IME_SHADOW_F_ASSIST), "assist"),
        ]
        return names.filter { mask & $0.0 != 0 }.map { $0.1 }.joined(separator: ",")
    }
}
