// SPDX-License-Identifier: GPL-3.0-or-later
// ConfigWriteChangesTests.swift — AUDIT-110: app macOS ghi config.json CHỈ với khoá đổi (một nguồn với khay
// Windows qua `ime_config_write_changes`) để "mặc định của công ty" (policy.defaults) còn áp được.

import Foundation
import XCTest
@testable import TextVNAppLib

final class ConfigWriteChangesTests: XCTestCase {
    private func tempFile() throws -> (URL, URL) {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("textvn_a110_\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return (dir, dir.appendingPathComponent("config.json"))
    }

    private func keys(_ url: URL) throws -> Set<String> {
        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any]
        return Set((obj ?? [:]).keys)
    }

    /// Dương + biên (R2-49): tệp chưa có, đổi một mục ⇒ chỉ mục đó + `non_preedit` (khác mặc định "thiếu khoá")
    /// + `config_version`; các mục khác KHÔNG bị ghi.
    func testAudit110FreshSaveWritesOnlyChangedKeys() throws {
        let (dir, url) = try tempFile()
        defer { try? FileManager.default.removeItem(at: dir) }
        var cfg = TextVNConfig()
        cfg.quick_telex = true
        try cfg.save(to: url)
        let k = try keys(url)
        XCTAssertTrue(k.contains("quick_telex"))
        XCTAssertTrue(k.contains("non_preedit"), "R2-49: IMK cần khoá này")
        XCTAssertFalse(k.contains("method"), "mục không đổi không được ghi: \(k)")
        XCTAssertFalse(k.contains("assist"), "mục không đổi không được ghi: \(k)")
        XCTAssertTrue(TextVNConfig.load(from: url).quick_telex)
    }

    /// Âm: lưu lại mà không đổi gì ⇒ không thêm khoá nào.
    func testAudit110ResaveUnchangedAddsNothing() throws {
        let (dir, url) = try tempFile()
        defer { try? FileManager.default.removeItem(at: dir) }
        var cfg = TextVNConfig()
        cfg.method = "vni"
        try cfg.save(to: url)
        let before = try keys(url)
        try TextVNConfig.load(from: url).save(to: url)
        XCTAssertEqual(try keys(url), before)
    }
}
