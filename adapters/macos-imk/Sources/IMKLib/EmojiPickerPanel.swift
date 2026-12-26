// SPDX-License-Identifier: GPL-3.0-or-later
//! Bảng chọn Emoji nhẹ phong cách macOS / iOS / MS Teams cho TextVN IMK (P12).
//!
//! - `NSPanel` nổi với `.nonactivatingPanel` + `NSVisualEffectView` (vật liệu popover chuẩn macOS)
//!   + Apple Color Emoji gốc — siêu nhẹ, KHÔNG cướp focus của ứng dụng đang gõ.
//! - SF-7 (G22): máy trạng thái (ô tìm VI/EN không dấu, 8 nhóm, mũi tên / Tab / Enter / Esc, chọn
//!   nhanh 1..9, cuộn) và MRU + Dream RSI là bản DÙNG CHUNG 3 OS (`EmojiPickerCore` ⇒ C ABI
//!   `ime_emoji_picker_*`); file này chỉ ánh xạ keyCode macOS và vẽ.
//! - G8: không ghi log từ khóa tìm kiếm hay emoji người dùng chọn.

import AppKit
import CoreBridge
import Foundation

public struct EmojiCategoryTab: Equatable {
    public let id: UInt8
    public let icon: String
    public let label: String
}

public enum EmojiPickerAction: Equatable {
    case redraw
    /// Chèn glyph; MRU + Dream RSI đã ghi ở engine — controller KHÔNG gọi `emojiRecordUse`.
    case commit(String)
    case close
}

/// Model mỏng trên bộ chọn dùng chung (test được bằng `swift test` không cần WindowServer).
public final class EmojiPickerModel {
    public static let cols = 8
    public static let visibleRows = 5
    /// Biểu tượng + tên nhóm sinh từ `data/ui/strings.toml` (SF-9) — giống hệt tray/Linux (G22).
    public static let tabs: [EmojiCategoryTab] = zip(UiStrings.emojiCategoryIcons, UiStrings.emojiCategoryLabels)
        .enumerated()
        .map { EmojiCategoryTab(id: UInt8($0.offset), icon: $0.element.0, label: $0.element.1) }

    private let core = EmojiPickerCore(grid: true)
    private var snap = EmojiPickerSnapshot()

    public var visible: Bool { snap.open }
    public var query: String { snap.query }
    public var category: UInt8 { snap.category }
    /// Chỉ số mục đang chọn trong toàn bộ kết quả.
    public var selected: Int { snap.selected }
    /// Chỉ số (toàn bộ) của `visibleItems[0]`.
    public var firstVisible: Int { snap.firstVisible }
    public var total: Int { snap.total }
    /// Phần đang hiện (≤ `cols × visibleRows`).
    public var visibleItems: [EmojiItem] { snap.visibleItems }

    public init() {}

    public func open(_ engine: ImeEngine) {
        core?.open(engine)
        refresh()
    }

    public func close() {
        core?.close()
        refresh()
    }

    public func switchCategory(_ engine: ImeEngine, _ cat: UInt8) {
        core?.switchCategory(engine, cat)
        refresh()
    }

    public func scrollBy(_ deltaRows: Int) {
        core?.scroll(rows: deltaRows)
        refresh()
    }

    /// Mục đang chọn nếu nó đang hiện.
    public func selectedItem() -> EmojiItem? {
        let k = selected - firstVisible
        guard k >= 0 && k < visibleItems.count else { return nil }
        return visibleItems[k]
    }

    /// Click ô thứ `k` trong phần đang hiện ⇒ glyph (MRU + Dream RSI đã ghi), panel đóng.
    public func pick(_ engine: ImeEngine, visibleIndex k: Int) -> String? {
        guard let core = core, k >= 0, k < visibleItems.count else { return nil }
        let result = core.pick(engine, index: firstVisible + k)
        refresh()
        if case let .commit(glyph) = result { return glyph }
        return nil
    }

    /// Xử lý phím theo macOS hardware keyCode (Esc=53, Return=36, Keypad Enter=76, Tab=48,
    /// Backspace=51, Left=123, Right=124, Down=125, Up=126) và ký tự in được.
    public func handleKey(_ engine: ImeEngine, keyCode: UInt16, chars: String?, shift: Bool) -> EmojiPickerAction {
        guard let core = core else { return .close }
        let key: EmojiPickerKey
        var ch: UInt32 = 0
        switch keyCode {
        case 53: key = .escape
        case 36, 76: key = .enter
        case 48: key = shift ? .shiftTab : .tab
        case 51: key = .backspace
        case 123: key = .left
        case 124: key = .right
        case 126: key = .up
        case 125: key = .down
        default:
            guard let s = chars, let scalar = s.unicodeScalars.first, scalar.value >= 0x20,
                  scalar.value != 0x7F else {
                return .redraw
            }
            key = .char
            ch = scalar.value
        }
        let result = core.key(engine, key, ch: ch)
        refresh()
        switch result {
        case let .commit(glyph): return .commit(glyph)
        case .closed, .notOpen: return .close
        case .redraw: return .redraw
        }
    }

    private func refresh() {
        snap = core?.snapshot() ?? EmojiPickerSnapshot()
    }
}

/// Cửa sổ nổi không cướp focus hiển thị lưới Apple Color Emoji.
public final class EmojiPickerPanel {
    private static let panelWidth: CGFloat = 332
    private static let panelHeight: CGFloat = 316

    public let model = EmojiPickerModel()
    /// Glyph người dùng click chọn (MRU + Dream RSI đã ghi) — controller chỉ chèn.
    public var onSelectGlyph: ((String) -> Void)?
    /// Engine của controller (nguồn tìm kiếm/MRU của bộ chọn dùng chung).
    public var engineProvider: (() -> ImeEngine?)?

    private var panel: NSPanel?
    private var canvas: EmojiCanvasView?

    public init() {}

    public var isVisible: Bool { model.visible }

    public func show(at anchor: NSPoint?) {
        guard let engine = engineProvider?() else { return }
        model.open(engine)
        ensurePanel()
        guard let panel = panel, let canvas = canvas else { return }
        canvas.needsDisplay = true
        let origin = clampedOrigin(near: anchor ?? NSEvent.mouseLocation)
        panel.setFrameOrigin(origin)
        panel.orderFrontRegardless()
    }

    public func hide() {
        model.close()
        panel?.orderOut(nil)
    }

    public func handleKey(keyCode: UInt16, chars: String?, shift: Bool) -> EmojiPickerAction {
        guard let engine = engineProvider?() else {
            hide()
            return .close
        }
        let action = model.handleKey(engine, keyCode: keyCode, chars: chars, shift: shift)
        switch action {
        case .close, .commit:
            panel?.orderOut(nil)
        case .redraw:
            canvas?.needsDisplay = true
        }
        return action
    }

    private func ensurePanel() {
        if panel != nil { return }
        let frame = NSRect(x: 0, y: 0, width: Self.panelWidth, height: Self.panelHeight)
        let p = NSPanel(
            contentRect: frame,
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        p.level = .popUpMenu
        p.isOpaque = false
        p.backgroundColor = .clear
        p.hasShadow = true
        p.hidesOnDeactivate = false
        p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]

        let fx = NSVisualEffectView(frame: frame)
        fx.material = .popover
        fx.blendingMode = .behindWindow
        fx.state = .active
        fx.wantsLayer = true
        fx.layer?.cornerRadius = 10
        fx.layer?.masksToBounds = true

        let view = EmojiCanvasView(frame: frame, model: model)
        view.onPickCell = { [weak self] k in
            guard let self = self, let engine = self.engineProvider?() else { return }
            guard let glyph = self.model.pick(engine, visibleIndex: k) else { return }
            self.panel?.orderOut(nil)
            self.onSelectGlyph?(glyph)
        }
        view.onPickTab = { [weak self] cat in
            guard let self = self, let engine = self.engineProvider?() else { return }
            self.model.switchCategory(engine, cat)
            self.canvas?.needsDisplay = true
        }
        fx.addSubview(view)
        p.contentView = fx
        self.panel = p
        self.canvas = view
    }

    private func clampedOrigin(near pt: NSPoint) -> NSPoint {
        let screen = NSScreen.screens.first { NSMouseInRect(pt, $0.frame, false) } ?? NSScreen.main
        let vis = screen?.visibleFrame ?? NSRect(x: 0, y: 0, width: 1440, height: 900)
        var x = pt.x
        if x + Self.panelWidth > vis.maxX { x = vis.maxX - Self.panelWidth - 8 }
        if x < vis.minX { x = vis.minX + 8 }
        var y = pt.y - Self.panelHeight - 8
        if y < vis.minY { y = min(pt.y + 24, vis.maxY - Self.panelHeight - 8) }
        return NSPoint(x: x, y: y)
    }
}

private final class EmojiCanvasView: NSView {
    private let model: EmojiPickerModel
    /// Chỉ số ô trong phần ĐANG HIỆN (0 ..< cols × visibleRows).
    var onPickCell: ((Int) -> Void)?
    var onPickTab: ((UInt8) -> Void)?

    private let padX: CGFloat = 10
    private let headerH: CGFloat = 38
    private let tabsH: CGFloat = 34
    private let footerH: CGFloat = 26
    private let cellW: CGFloat = 39
    private let cellH: CGFloat = 42

    override var isFlipped: Bool { true }

    init(frame: NSRect, model: EmojiPickerModel) {
        self.model = model
        super.init(frame: frame)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { fatalError() }

    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    override func scrollWheel(with event: NSEvent) {
        let dy = event.scrollingDeltaY
        if abs(dy) >= 1 {
            model.scrollBy(dy > 0 ? -1 : 1)
            needsDisplay = true
        }
    }

    override func mouseDown(with event: NSEvent) {
        let pt = convert(event.locationInWindow, from: nil)
        let tabY0 = headerH
        if pt.y >= tabY0 && pt.y < tabY0 + tabsH && pt.x >= padX && pt.x < bounds.width - padX {
            let tabW = (bounds.width - 2 * padX) / CGFloat(EmojiPickerModel.tabs.count)
            let idx = Int((pt.x - padX) / tabW)
            if idx >= 0 && idx < EmojiPickerModel.tabs.count {
                onPickTab?(EmojiPickerModel.tabs[idx].id)
            }
            return
        }
        let gridTop = headerH + tabsH + 4
        let gridBottom = gridTop + CGFloat(EmojiPickerModel.visibleRows) * cellH
        if pt.y >= gridTop && pt.y < gridBottom && pt.x >= padX && pt.x < padX + CGFloat(EmojiPickerModel.cols) * cellW {
            let col = Int((pt.x - padX) / cellW)
            let row = Int((pt.y - gridTop) / cellH)
            let k = row * EmojiPickerModel.cols + col
            if k >= 0 && k < model.visibleItems.count {
                onPickCell?(k)
            }
        }
    }

    override func draw(_ dirtyRect: NSRect) {
        // Thanh tìm kiếm.
        let searchRect = NSRect(x: padX, y: 8, width: bounds.width - 2 * padX, height: 26)
        let searchBg = NSBezierPath(roundedRect: searchRect, xRadius: 6, yRadius: 6)
        NSColor.controlBackgroundColor.withAlphaComponent(0.55).setFill()
        searchBg.fill()

        let searchText = model.query.isEmpty ? UiStrings.emojiSearchHint : "🔍 \(model.query)"
        let searchAttrs: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: 12.5),
            .foregroundColor: model.query.isEmpty ? NSColor.secondaryLabelColor : NSColor.labelColor,
        ]
        (searchText as NSString).draw(
            in: NSRect(x: searchRect.minX + 8, y: searchRect.minY + 4,
                       width: searchRect.width - 36, height: searchRect.height - 8),
            withAttributes: searchAttrs
        )
        // BRAND-1: biểu tượng TextVN mờ ở cuối thanh tìm kiếm (cùng chỗ với bảng trên Windows).
        NSImage(named: NSImage.applicationIconName)?.draw(
            in: NSRect(x: searchRect.maxX - 22, y: searchRect.midY - 8, width: 16, height: 16),
            from: .zero, operation: .sourceOver, fraction: 0.5, respectFlipped: true, hints: nil
        )

        // Dải 8 tab danh mục.
        let tabW = (bounds.width - 2 * padX) / CGFloat(EmojiPickerModel.tabs.count)
        let tabStyle = NSMutableParagraphStyle()
        tabStyle.alignment = .center
        let tabAttrs: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: 15),
            .paragraphStyle: tabStyle,
        ]
        for (i, tab) in EmojiPickerModel.tabs.enumerated() {
            let tr = NSRect(x: padX + CGFloat(i) * tabW, y: headerH, width: tabW, height: tabsH)
            if model.query.isEmpty && model.category == tab.id {
                NSColor.controlAccentColor.withAlphaComponent(0.22).setFill()
                NSBezierPath(roundedRect: tr.insetBy(dx: 2, dy: 3), xRadius: 6, yRadius: 6).fill()
            }
            (tab.icon as NSString).draw(in: tr.offsetBy(dx: 0, dy: 6), withAttributes: tabAttrs)
        }

        // Lưới 8×5 Apple Color Emoji — phần ĐANG HIỆN của bộ chọn dùng chung.
        let gridTop = headerH + tabsH + 4
        let emojiStyle = NSMutableParagraphStyle()
        emojiStyle.alignment = .center
        let emojiAttrs: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: 22),
            .paragraphStyle: emojiStyle,
        ]
        let items = model.visibleItems
        for (k, item) in items.enumerated() {
            let row = k / EmojiPickerModel.cols
            let col = k % EmojiPickerModel.cols
            guard row < EmojiPickerModel.visibleRows else { break }
            let cell = NSRect(
                x: padX + CGFloat(col) * cellW + 2,
                y: gridTop + CGFloat(row) * cellH + 2,
                width: cellW - 4,
                height: cellH - 4
            )
            if model.firstVisible + k == model.selected {
                NSColor.controlAccentColor.withAlphaComponent(0.28).setFill()
                NSBezierPath(roundedRect: cell, xRadius: 6, yRadius: 6).fill()
            }
            (item.glyph as NSString).draw(
                in: cell.offsetBy(dx: 0, dy: 5),
                withAttributes: emojiAttrs
            )
        }

        // Thanh chân: shortcode + phím tắt.
        let footerY = bounds.height - footerH
        let footerText: String
        if let item = model.selectedItem() {
            footerText = UiStrings.fmt(UiStrings.emojiFooterItem, ["code": item.shortcode])
        } else if model.total == 0 {
            footerText = UiStrings.emojiNone
        } else {
            footerText = UiStrings.emojiFooterDefault
        }
        let footerAttrs: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: 11),
            .foregroundColor: NSColor.secondaryLabelColor,
        ]
        (footerText as NSString).draw(
            in: NSRect(x: padX, y: footerY + 5, width: bounds.width - 2 * padX, height: footerH - 4),
            withAttributes: footerAttrs
        )
    }
}
