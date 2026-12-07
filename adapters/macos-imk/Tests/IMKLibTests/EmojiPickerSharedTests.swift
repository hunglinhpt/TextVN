// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-7 phần 2b — bộ chọn Emoji macOS chạy trên bản DÙNG CHUNG (`ime_emoji_picker_*`) với
//! engine thật: tìm, chèn, MRU (chung `:shortcode:` + Dream RSI ở engine), nhóm, chọn nhanh, G8.

import XCTest
@testable import CoreBridge
@testable import IMKLib

final class EmojiPickerSharedTests: XCTestCase {
    private func type(_ m: EmojiPickerModel, _ engine: ImeEngine, _ text: String) {
        for c in text {
            _ = m.handleKey(engine, keyCode: 0xFFFF, chars: String(c), shift: false)
        }
    }

    func testSearchEnterCommitsAndMruComesFirst() throws {
        let engine = try ImeEngine(configJSON: nil)
        let m = EmojiPickerModel()
        m.open(engine)
        XCTAssertTrue(m.visible)
        XCTAssertEqual(m.category, 0)
        XCTAssertFalse(m.visibleItems.isEmpty)
        type(m, engine, "rocket")
        XCTAssertEqual(m.query, "rocket")
        XCTAssertEqual(m.visibleItems.first?.glyph, "🚀")
        XCTAssertEqual(m.visibleItems.first?.shortcode, "rocket")
        XCTAssertEqual(m.handleKey(engine, keyCode: 36, chars: "\r", shift: false), .commit("🚀"))
        XCTAssertFalse(m.visible)
        XCTAssertEqual(m.query, "", "G8: đóng là xoá ô tìm")
        m.open(engine)
        XCTAssertEqual(m.visibleItems.first?.glyph, "🚀", "MRU của engine lên đầu nhóm Gần đây")
    }

    func testTabEscapeAndQuickPickUseSharedRules() throws {
        let engine = try ImeEngine(configJSON: nil)
        let m = EmojiPickerModel()
        m.open(engine)
        XCTAssertEqual(m.handleKey(engine, keyCode: 48, chars: "\t", shift: false), .redraw)
        XCTAssertEqual(m.category, 1)
        XCTAssertEqual(m.handleKey(engine, keyCode: 48, chars: "\t", shift: true), .redraw)
        XCTAssertEqual(m.category, 0)
        // Ô tìm rỗng: phím số 1..9 chọn nhanh trên phần đang hiện (luật dùng chung 3 OS).
        let second = m.visibleItems[1].glyph
        XCTAssertEqual(m.handleKey(engine, keyCode: 0xFFFF, chars: "2", shift: false), .commit(second))
        m.open(engine)
        XCTAssertEqual(m.handleKey(engine, keyCode: 53, chars: nil, shift: false), .close)
        XCTAssertFalse(m.visible)
    }

    func testGridArrowsAndClickPick() throws {
        let engine = try ImeEngine(configJSON: nil)
        let m = EmojiPickerModel()
        m.open(engine)
        m.switchCategory(engine, 1)
        XCTAssertGreaterThan(m.total, EmojiPickerModel.cols)
        _ = m.handleKey(engine, keyCode: 125, chars: nil, shift: false)
        XCTAssertEqual(m.selected, EmojiPickerModel.cols, "Xuống = +1 hàng (8 cột)")
        _ = m.handleKey(engine, keyCode: 124, chars: nil, shift: false)
        XCTAssertEqual(m.selected, EmojiPickerModel.cols + 1)
        XCTAssertEqual(m.selectedItem()?.glyph, m.visibleItems[EmojiPickerModel.cols + 1].glyph)
        let third = m.visibleItems[2].glyph
        XCTAssertEqual(m.pick(engine, visibleIndex: 2), third)
        XCTAssertFalse(m.visible)
    }

    func testCategoryTabsComeFromSharedStrings() {
        // SF-9/SF-7: nhãn + biểu tượng nhóm sinh từ data/ui/strings.toml, id = chỉ số nhóm 0..7.
        XCTAssertEqual(EmojiPickerModel.tabs.map(\.id), Array(UInt8(0)..<8))
        XCTAssertEqual(EmojiPickerModel.tabs.map(\.icon), UiStrings.emojiCategoryIcons)
        XCTAssertEqual(EmojiPickerModel.tabs.map(\.label), UiStrings.emojiCategoryLabels)
        XCTAssertEqual(EmojiPickerModel.tabs.first?.label, "Gần đây")
    }

    func testCoreSnapshotFitsGridAndClosedIsEmpty() throws {
        let engine = try ImeEngine(configJSON: nil)
        guard let core = EmojiPickerCore(grid: true) else { return XCTFail("không tạo được bộ chọn") }
        XCTAssertFalse(core.snapshot().open)
        core.open(engine)
        let s = core.snapshot()
        XCTAssertTrue(s.open)
        XCTAssertLessThanOrEqual(s.visibleItems.count, EmojiPickerModel.cols * EmojiPickerModel.visibleRows)
        XCTAssertEqual(core.key(engine, .escape), .closed)
        XCTAssertEqual(core.key(engine, .enter), .notOpen)
        XCTAssertEqual(core.snapshot(), EmojiPickerSnapshot())
    }

    /// EMOJI-6f: bảng `:` có dòng cuối "Mở bảng emoji đầy đủ" (shortcode RỖNG ⇒ nhãn chung từ danh mục chữ); dòng
    /// emoji thật giữ dạng "glyph shortcode"; chuỗi rỗng ⇒ không có dòng nào.
    func testInlineLabelsMoreRowUsesCatalogLabel() {
        let sep = "\u{1F}"
        let rs = "\u{1E}"
        let labels = TextVNInputController.emojiInlineLabels("😄\(sep)smile\(rs)🙃\(sep)upside_down_face\(rs)🔍\(sep)")
        XCTAssertEqual(labels.count, 3)
        XCTAssertEqual(labels[0], "😄 smile")
        XCTAssertEqual(labels[2], "🔍  \(UiStrings.emojiInlineMore)")
        XCTAssertFalse(labels[2].contains("::"))
        XCTAssertEqual(Set(labels).count, 3, "nhãn phải duy nhất (chọn theo nhãn)")
        XCTAssertEqual(TextVNInputController.emojiInlineLabels(""), [])
    }
}
