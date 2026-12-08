// EmojiBrowserView.swift — EMOJI-6e (P0-11 §3): "Bảng Emoji đầy đủ" cho macOS menu bar app.
//
// Dùng đúng C ABI dùng chung (`CTextVNFFI`): `ime_emoji_picker_new(IME_EPK_LAYOUT_BROWSER)` +
// `ime_emoji_picker_view` (lưới 10×7 toàn nhóm) + `ime_emoji_entry_detail` cho khung chi tiết
// (shortcode + từ khoá VI/EN — một nguồn với tài liệu). App menu bar KHÔNG có ô gõ ⇒ click glyph
// CHÉP vào clipboard và hiện thông báo "Đã chép, dán bằng ⌘V" (không cướp focus, không SendInput).

import SwiftUI
import AppKit
import CTextVNFFI

/// Model điều khiển bảng Emoji đầy đủ qua C ABI (một nguồn với Windows/Linux).
final class EmojiBrowserModel: ObservableObject {
    @Published var open: Bool = false
    @Published var category: UInt32 = 0
    @Published var query: String = ""
    @Published var total: UInt32 = 0
    @Published var selected: UInt32 = 0
    @Published var items: [EmojiBrowserModel.Item] = []
    @Published var detail: (shortcode: String, vi: String, en: String)? = nil
    @Published var status: String = ""

    struct Item: Identifiable {
        let id: Int
        let glyph: String
        let shortcode: String
    }

    private var picker: OpaquePointer? = nil
    private var inst: OpaquePointer? = nil

    init() {
        // instance tạm chỉ để thoả tham số `inst` của ABI (tìm/MRU qua engine dùng chung).
        var i: OpaquePointer? = nil
        _ = ime_instance_new(nil, 0, &i)
        inst = i
        var p: OpaquePointer? = nil
        _ = ime_emoji_picker_new(IME_EPK_LAYOUT_BROWSER, &p)
        picker = p
        if let p, let inst {
            _ = ime_emoji_picker_open(p, inst)
        }
        refresh()
    }

    deinit {
        if let p = picker { ime_emoji_picker_free(p) }
        if let i = inst { ime_instance_free(i) }
    }

    /// Đọc chuỗi C (NUL-terminated) từ một vùng byte C array (Swift nhập thành tuple ⇒ dùng withUnsafeBytes).
    private func cstrBytes(_ raw: UnsafeRawBufferPointer) -> String {
        let buf = raw.bindMemory(to: UInt8.self)
        let n = buf.firstIndex(of: 0) ?? buf.count
        return String(decoding: buf[..<n], as: UTF8.self)
    }
    private func cstrQuery(_ v: inout ime_emoji_view_v1) -> String {
        withUnsafeBytes(of: v.query) { cstrBytes($0) }
    }
    private func cstrItemGlyph(_ v: inout ime_emoji_view_v1, _ k: Int) -> String {
        withUnsafeBytes(of: v.items) { raw in
            let items = raw.bindMemory(to: ime_emoji_item_v1.self)
            let g = items[k].glyph
            return withUnsafeBytes(of: g) { cstrBytes($0) }
        }
    }
    private func cstrItemShort(_ v: inout ime_emoji_view_v1, _ k: Int) -> String {
        withUnsafeBytes(of: v.items) { raw in
            let items = raw.bindMemory(to: ime_emoji_item_v1.self)
            let s = items[k].shortcode
            return withUnsafeBytes(of: s) { cstrBytes($0) }
        }
    }
    private func cstrDetail(_ d: inout ime_emoji_detail_v1) -> (String, String, String) {
        let sc = withUnsafeBytes(of: d.shortcode) { cstrBytes($0) }
        let vi = withUnsafeBytes(of: d.vi) { cstrBytes($0) }
        let en = withUnsafeBytes(of: d.en) { cstrBytes($0) }
        return (sc, vi, en)
    }

    func refresh() {
        guard let p = picker else { return }
        var v = ime_emoji_view_v1()
        v.abi_version = IME_EMOJI_PICKER_ABI_VERSION
        guard ime_emoji_picker_view(p, &v) == IME_OK else { return }
        open = v.open != 0
        category = v.category
        total = v.total
        selected = v.selected
        query = cstrQuery(&v)
        var arr: [Item] = []
        for k in 0..<Int(v.count) {
            arr.append(Item(
                id: Int(v.first_visible) + k,
                glyph: cstrItemGlyph(&v, k),
                shortcode: cstrItemShort(&v, k)
            ))
        }
        items = arr
        // Khung chi tiết cho mục đang chọn.
        if let e = selectedItem() {
            var d = ime_emoji_detail_v1()
            d.abi_version = IME_EMOJI_PICKER_ABI_VERSION
            let g = e.glyph
            let bytes = Array(g.utf8)
            let rc = bytes.withUnsafeBufferPointer { buf in
                ime_emoji_entry_detail(buf.baseAddress, bytes.count, &d)
            }
            if rc == IME_OK {
                detail = cstrDetail(&d)
            }
        } else {
            detail = nil
        }
    }

    private func selectedItem() -> Item? {
        guard let p = picker else { return nil }
        var v = ime_emoji_view_v1()
        v.abi_version = IME_EMOJI_PICKER_ABI_VERSION
        guard ime_emoji_picker_view(p, &v) == IME_OK else { return nil }
        let idx = Int(v.selected)
        // items hiện là trang đầu; lấy glyph theo chỉ số toàn cục qua một view tạm.
        // Đơn giản: tìm trong danh sách đang hiển thị theo chênh lệch first_visible.
        let local = idx - Int(v.first_visible)
        if local >= 0 && local < items.count { return items[local] }
        return items.first
    }

    func switchCategory(_ cat: UInt32) {
        guard let p = picker, let inst else { return }
        _ = ime_emoji_picker_switch_category(p, inst, cat)
        refresh()
    }

    func scrollBy(_ rows: Int32) {
        guard let p = picker else { return }
        _ = ime_emoji_picker_scroll(p, rows)
        refresh()
    }

    func setQuery(_ q: String) {
        guard let p = picker, let inst else { return }
        // E174: tính tiền tố chung theo Unicode scalar — xoá đúng phần đuôi khác rồi gõ lại
        // (không cắt bớt từ đầu khi query dài thêm từ giữa/đầu chuỗi).
        let oldScalars = Array(query.unicodeScalars)
        let newScalars = Array(q.unicodeScalars)
        var common = 0
        while common < oldScalars.count && common < newScalars.count && oldScalars[common] == newScalars[common] {
            common += 1
        }
        for _ in common..<oldScalars.count {
            _ = ime_emoji_picker_key(p, inst, UInt32(IME_EPK_KEY_BACKSPACE), 0, nil, 0, nil)
        }
        for ch in newScalars[common...] {
            _ = ime_emoji_picker_key(p, inst, UInt32(IME_EPK_KEY_CHAR), UInt32(ch.value), nil, 0, nil)
        }
        query = q
        refresh()
    }

    /// Click một mục: chép glyph vào clipboard + thông báo (app menu bar không có ô gõ).
    func pick(_ item: Item) {
        guard let p = picker, let inst else { return }
        let savedCategory = category
        let savedQuery = query
        var savedScrollRows: Int32 = 0
        var before = ime_emoji_view_v1()
        before.abi_version = IME_EMOJI_PICKER_ABI_VERSION
        if ime_emoji_picker_view(p, &before) == IME_OK && before.open != 0 {
            savedScrollRows = Int32(before.first_visible) / 10
        }

        var buf = [UInt8](repeating: 0, count: Int(IME_EPK_TEXT_MAX))
        var n: Int = 0
        let rc = ime_emoji_picker_pick(p, inst, UInt32(item.id), &buf, buf.count, &n)
        guard rc == IME_EPK_COMMIT else { return }
        let glyph = String(decoding: buf[..<max(0, n)], as: UTF8.self)
        let pb = NSPasteboard.general
        pb.clearContents()
        pb.setString(glyph, forType: .string)
        status = UiStrings.fmt(UiStrings.emojiCopied, ["glyph": glyph, "paste": "⌘V"])

        // E174: pick đóng picker ⇒ mở lại và khôi phục tìm kiếm/nhóm/cuộn để chọn tiếp nhiều lần.
        _ = ime_emoji_picker_open(p, inst)
        if !savedQuery.isEmpty {
            for ch in savedQuery.unicodeScalars {
                _ = ime_emoji_picker_key(p, inst, UInt32(IME_EPK_KEY_CHAR), UInt32(ch.value), nil, 0, nil)
            }
        } else if savedCategory != 0 {
            _ = ime_emoji_picker_switch_category(p, inst, savedCategory)
        }
        if savedScrollRows > 0 {
            _ = ime_emoji_picker_scroll(p, savedScrollRows)
        }
        refresh()
    }

    func moveSelection(_ delta: Int) {
        guard let p = picker, let inst else { return }
        var buf = [UInt8](repeating: 0, count: Int(IME_EPK_TEXT_MAX))
        var n: Int = 0
        let key = delta > 0 ? IME_EPK_KEY_DOWN : IME_EPK_KEY_UP
        _ = ime_emoji_picker_key(p, inst, UInt32(key), 0, &buf, buf.count, &n)
        refresh()
    }
}

/// Cửa sổ "Bảng Emoji đầy đủ" — lưới 10×7 + 8 tab nhóm + ô tìm + dòng chú thích dưới lưới + footer.
public struct EmojiBrowserView: View {
    @StateObject private var model = EmojiBrowserModel()
    @Environment(\.dismiss) private var dismiss

    private let cols = 10

    public init() {}

    public var body: some View {
        VStack(spacing: 8) {
            // Tab 8 nhóm (icon sinh từ strings.toml — giống hệt Windows/Linux).
            HStack(spacing: 4) {
                ForEach(Array(UiStrings.emojiCategoryIcons.enumerated()), id: \.offset) { idx, icon in
                    Button(action: { model.switchCategory(UInt32(idx)) }) {
                        Text(icon).font(.system(size: 18))
                            .frame(width: 34, height: 30)
                            .background(model.category == UInt32(idx) ? Color.accentColor.opacity(0.35) : Color.clear)
                            .cornerRadius(6)
                    }
                    .buttonStyle(.plain)
                    .help(UiStrings.emojiCategoryLabels[idx])
                }
            }
            // Ô tìm.
            TextField(UiStrings.emojiSearchPlaceholderMac, text: Binding(
                get: { model.query },
                set: { model.setQuery($0) }
            ))
            .textFieldStyle(.roundedBorder)
            .padding(.horizontal, 8)

            // Lưới 10 cột hết bề rộng, cuộn bằng bánh chuột.
            ScrollView {
                LazyVGrid(columns: Array(repeating: GridItem(.fixed(40), spacing: 4), count: cols), spacing: 4) {
                    ForEach(model.items) { item in
                        Button(action: { model.pick(item) }) {
                            Text(item.glyph).font(.system(size: 22))
                                .frame(width: 40, height: 40)
                                .background(model.selected == UInt32(item.id) ? Color.accentColor.opacity(0.3) : Color.clear)
                                .cornerRadius(6)
                        }
                        .buttonStyle(.plain)
                        .help(":\(item.shortcode):")
                    }
                }
                .padding(6)
            }
            .onScrollWheel { delta in model.scrollBy(delta > 0 ? 1 : -1) }

            // QA-106 (E150): dòng chú thích DƯỚI lưới, hết bề rộng (thay khung 130 pt bên phải —
            // cắt chữ, tốn chỗ): `:shortcode:` rồi VI · EN, quá dài thì "…".
            HStack(alignment: .center, spacing: 10) {
                if let d = model.detail {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(d.shortcode.isEmpty ? "" : ":\(d.shortcode):")
                            .font(.system(size: 14, weight: .semibold))
                            .lineLimit(1)
                            .truncationMode(.tail)
                        Text([d.vi, d.en].filter { !$0.isEmpty }.joined(separator: "  ·  "))
                            .font(.system(size: 12))
                            .foregroundColor(.secondary)
                            .lineLimit(1)
                            .truncationMode(.tail)
                    }
                }
                Spacer(minLength: 0)
            }
            .frame(maxWidth: .infinity, minHeight: 40, alignment: .leading)
            .padding(.horizontal, 8)
            .background(Color.secondary.opacity(0.08))
            .cornerRadius(6)

            // Footer: dòng cách dùng + nút tài liệu + trạng thái.
            HStack {
                Text(UiStrings.emojiBrowserUsage)
                    .font(.system(size: 11))
                    .foregroundColor(.secondary)
                    .lineLimit(2)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer()
                if !model.status.isEmpty {
                    Text(model.status).font(.system(size: 11)).foregroundColor(.green)
                }
                Button(UiStrings.btnFullDoc) {
                    if let url = URL(string: UiStrings.urlEmojiGuide) {
                        NSWorkspace.shared.open(url)
                    }
                }
                .font(.system(size: 11))
                Button(UiStrings.btnClose) { dismiss() }
            }
            .padding(.horizontal, 8)
        }
        .padding(8)
        .frame(width: 480, height: 520)
        .onAppear { model.refresh() }
    }
}

// MARK: - Bánh chuột cuộn lưới (NSScrollView event monitor cục bộ)
private struct ScrollWheelModifier: NSViewRepresentable {
    var onScroll: (CGFloat) -> Void
    func makeNSView(context: Context) -> NSView { WheelView(onScroll: onScroll) }
    func updateNSView(_ nsView: NSView, context: Context) {}
    final class WheelView: NSView {
        var onScroll: (CGFloat) -> Void
        init(onScroll: @escaping (CGFloat) -> Void) {
            self.onScroll = onScroll
            super.init(frame: .zero)
        }
        required init?(coder: NSCoder) { nil }
        override func scrollWheel(with event: NSEvent) { onScroll(event.scrollingDeltaY) }
    }
}

private extension View {
    func onScrollWheel(_ f: @escaping (CGFloat) -> Void) -> some View {
        background(ScrollWheelModifier(onScroll: f).frame(width: 0, height: 0))
    }
}
