// SPDX-License-Identifier: GPL-3.0-or-later
// ConfigModel.swift — TextVN configuration model for macOS (P0-3 §1, schemas/config.v1)

import CTextVNFFI
import Foundation

public struct MacroEntry: Codable, Identifiable, Equatable {
    public var id: String { trigger }
    public var trigger: String
    public var expand: String
    /// `always` | `vi_on` (P0-3 §1.1) — `nil` = không ghi (engine hiểu `always`).
    /// Thiếu trường này thì mỗi lần lưu từ bảng cài đặt macOS biến gõ tắt
    /// `vi_on` (chỉ chạy khi bật tiếng Việt) thành `always`.
    public var when: String?

    public init(trigger: String, expand: String, when: String? = nil) {
        self.trigger = trigger
        self.expand = expand
        self.when = when
    }
}

/// R2-50 + U-7: luật kiểm một mục gõ tắt KHÔNG chép ở Swift — lõi Rust (`config/src/macro_text.rs`, `validate_entry`) là
/// nguồn duy nhất, app gọi qua C ABI `ime_macro_validate` / `ime_macro_error_message` (Windows/Linux kiểm khi bấm Lưu bằng
/// CÙNG hàm). Trước đây Swift tự giữ giới hạn 32/64 ký tự, quy tắc khoảng trắng và câu báo lỗi. Độ dài đếm theo Unicode
/// scalar (= `char` của Rust).
public enum MacroRules {
    public enum Problem: Equatable {
        case emptyTrigger
        case triggerHasSpace
        case triggerTooLong
        case emptyExpansion
        case expansionTooLong
        case triggerInvalidChar

        /// Mã ổn định của lõi (`MacroLineErrorKind::code`).
        init?(code: Int32) {
            switch code {
            case 2: self = .emptyTrigger
            case 3: self = .triggerHasSpace
            case 4: self = .triggerTooLong
            case 5: self = .emptyExpansion
            case 6: self = .expansionTooLong
            case 8: self = .triggerInvalidChar
            default: return nil
            }
        }

        var code: Int32 {
            switch self {
            case .emptyTrigger: return 2
            case .triggerHasSpace: return 3
            case .triggerTooLong: return 4
            case .emptyExpansion: return 5
            case .expansionTooLong: return 6
            case .triggerInvalidChar: return 8
            }
        }

        /// Câu báo lỗi dạng nhập từng mục — lấy từ lõi (`MacroLineErrorKind::entry_message_vi`).
        public var message: String {
            var buffer = [CChar](repeating: 0, count: 256)
            guard ime_macro_error_message(code, &buffer, buffer.count) >= 0 else { return "" }
            return String(cString: buffer)
        }
    }

    /// Kiểm một mục (đã trim). `nil` = hợp lệ.
    public static func validate(trigger: String, expand: String) -> Problem? {
        let t = Array(trigger.utf8)
        let e = Array(expand.utf8)
        let rc: Int32 = t.withUnsafeBufferPointer { tp in
            e.withUnsafeBufferPointer { ep in
                ime_macro_validate(tp.baseAddress, tp.count, ep.baseAddress, ep.count)
            }
        }
        if rc == 0 { return nil }
        // rc < 0 không xảy ra với `String` hợp lệ; nếu có thì chặn (không cho lưu mục chưa kiểm được).
        return Problem(code: rc) ?? .emptyTrigger
    }

    /// Thêm/thay mục: trigger trùng KHÔNG phân biệt hoa/thường (engine khớp như vậy)
    /// thay chỗ mục cũ và giữ `when` của nó (như `macro_text::parse`).
    public static func upsert(_ entry: MacroEntry, into macros: [MacroEntry]) -> [MacroEntry] {
        let key = entry.trigger.lowercased()
        var out = macros
        var added = entry
        if let old = out.first(where: { $0.trigger.lowercased() == key }), added.when == nil {
            added.when = old.when
        }
        out.removeAll { $0.trigger.lowercased() == key }
        out.append(added)
        return out
    }
}

/// `config.emoji[]` (P0-3 §1.1) — giữ nguyên khi lưu (UI macOS chưa sửa emoji).
public struct EmojiEntry: Codable, Equatable {
    public var trigger: String
    public var glyph: String

    public init(trigger: String, glyph: String) {
        self.trigger = trigger
        self.glyph = glyph
    }
}

/// `assist.display` — điểm HIỂN THỊ tách khỏi điểm KIỂM TRA (P4-0 §7, D11).
/// Khớp 1-1 với crate `config` (`config::AssistDisplay`) và
/// `schemas/config.v1.schema.json`: cùng tên trường, cùng mặc định — JSON là
/// hợp đồng chung 3 nền tảng, không đổi một bên mà không đối chiếu bên kia.
public struct AssistDisplay: Codable, Equatable {
    /// Vòng 28: khi Tự sửa lỗi đang chạy — ẩn panel gợi ý còn lại sau auto-fix.
    public var hide_on_auto_fix: Bool
    /// Hiện gợi ý khi gặp dấu kết thúc câu (`.` `!` `?`) — mặc định `true`.
    public var show_on_sentence_end: Bool
    /// Ngừng gõ bao lâu (ms) thì hiện gợi ý — mặc định `1000`.
    public var idle_ms: Int
    /// Hiện gợi ý ngay khi gõ dấu phẩy — mặc định `false` (tránh spam UI).
    public var show_on_comma: Bool

    private enum CodingKeys: String, CodingKey {
        case hide_on_auto_fix
        case show_on_sentence_end
        case idle_ms
        case show_on_comma
    }

    public init(
        hide_on_auto_fix: Bool = false,
        show_on_sentence_end: Bool = true,
        idle_ms: Int = 1000,
        show_on_comma: Bool = false
    ) {
        self.hide_on_auto_fix = hide_on_auto_fix
        self.show_on_sentence_end = show_on_sentence_end
        self.idle_ms = idle_ms
        self.show_on_comma = show_on_comma
    }

    /// Decode khoan dung: thiếu trường lấy mặc định (cùng quy ước `TextVNConfig` —
    /// config bản cũ/mới hơn ghi thiếu vẫn đọc được); sai KIỂU vẫn throw.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let d = AssistDisplay()
        hide_on_auto_fix =
            try c.decodeIfPresent(Bool.self, forKey: .hide_on_auto_fix) ?? d.hide_on_auto_fix
        show_on_sentence_end =
            try c.decodeIfPresent(Bool.self, forKey: .show_on_sentence_end) ?? d.show_on_sentence_end
        idle_ms = try c.decodeIfPresent(Int.self, forKey: .idle_ms) ?? d.idle_ms
        show_on_comma =
            try c.decodeIfPresent(Bool.self, forKey: .show_on_comma) ?? d.show_on_comma
    }
}

/// `suggest` — Tab hoàn tất từ tiếng Việt (`post/suggest_vn.rs`, 0.2.33). Khớp 1-1
/// với crate `config` (`config::SuggestSettings`): chỉ `enabled` được engine dùng;
/// các khoá khác trong spec (`provider`, `ollama` — P0-3 §1.1) là tương lai, Rust
/// bỏ qua (serde bỏ unknown) ⇒ Swift cũng bỏ qua. Mặc định `false`: Tab giữ hành
/// vi cũ. THIẾU struct này từng khiến mỗi lần lưu từ bảng cài đặt macOS XOÁ khoá
/// `suggest` của người dùng (cùng mẫu mất dữ liệu với `english_words`/`emoji`/`assist`).
public struct SuggestSettings: Codable, Equatable {
    /// Bật Tab hoàn tất từ tiếng Việt. Mặc định `false`.
    public var enabled: Bool
    /// Phím kích hoạt (vòng 24): "tab" (mặc định) | "tab_and_space".
    public var trigger: String
    /// EMOJI-6a (P0-11): hiện bảng gợi ý emoji inline khi gõ `:`. Mặc định `true`.
    public var emojiInline: Bool

    public init(enabled: Bool = false, trigger: String = "tab", emojiInline: Bool = true) {
        self.enabled = enabled
        self.trigger = trigger
        self.emojiInline = emojiInline
    }

    /// Decode khoan dung: thiếu trường lấy mặc định (cùng quy ước `TextVNConfig`).
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        enabled = try c.decodeIfPresent(Bool.self, forKey: .enabled) ?? false
        // Giá trị lạ → "tab" (mặc định) — không giữ giá trị không hợp lệ.
        let t = try c.decodeIfPresent(String.self, forKey: .trigger) ?? "tab"
        trigger = (t == "tab_and_space") ? "tab_and_space" : "tab"
        emojiInline = try c.decodeIfPresent(Bool.self, forKey: .emojiInline) ?? true
    }

    private enum CodingKeys: String, CodingKey {
        case enabled
        case trigger
        case emojiInline = "emoji_inline"
    }
}

/// Tổng Dream RSI cộng dồn (P10) — chỉ bộ đếm (G8: không phím, không chữ). Khớp
/// `config::RsiTotals`.
public struct RsiTotals: Codable, Equatable {
    public var keys_typed: UInt64
    public var accepts: UInt64
    public var chars_saved: UInt64
    public var sel_fixes: UInt64

    public init(
        keys_typed: UInt64 = 0,
        accepts: UInt64 = 0,
        chars_saved: UInt64 = 0,
        sel_fixes: UInt64 = 0
    ) {
        self.keys_typed = keys_typed
        self.accepts = accepts
        self.chars_saved = chars_saved
        self.sel_fixes = sel_fixes
    }

    private enum CodingKeys: String, CodingKey { case keys_typed, accepts, chars_saved, sel_fixes }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        keys_typed = try c.decodeIfPresent(UInt64.self, forKey: .keys_typed) ?? 0
        accepts = try c.decodeIfPresent(UInt64.self, forKey: .accepts) ?? 0
        chars_saved = try c.decodeIfPresent(UInt64.self, forKey: .chars_saved) ?? 0
        sel_fixes = try c.decodeIfPresent(UInt64.self, forKey: .sel_fixes) ?? 0
    }

    /// `chars_saved / (chars_saved + keys_typed)` (%), 0 khi chưa có số liệu — như Rust.
    public var savingsRatePct: Int {
        let total = Double(chars_saved) + Double(keys_typed)
        return total == 0 ? 0 : Int(Double(chars_saved) * 100.0 / total)
    }

    public var isZero: Bool {
        keys_typed == 0 && accepts == 0 && chars_saved == 0 && sel_fixes == 0
    }
}

/// RSI-5 (M4): điểm phạt từ chối/bỏ qua theo cặp `(ngữ cảnh, ứng viên)` lưu cục bộ (G8).
public struct StyleRejection: Codable, Equatable {
    public var context: String
    public var candidate: String
    public var penalty: Int

    public init(context: String, candidate: String, penalty: Int) {
        self.context = context
        self.candidate = candidate
        self.penalty = penalty
    }
}

/// `style_profile` — User Style Profile (P7): dữ liệu học CÁ NHÂN (từ hay dùng + cặp
/// sai→đúng đã chấp nhận) + tổng Dream RSI. Từ 0.2.74 BẬT mặc định (chỉ trên máy này; không
/// học ở ô mật khẩu/terminal); cap chặt (200 từ / 50 cặp / ≤16KB). Khớp 1-1 với crate
/// `config` (`config::StyleProfileSettings`) — model PHẢI biết mọi khoá, nếu không mỗi lần
/// lưu từ app macOS xoá dữ liệu học của người dùng.
public struct StyleProfileSettings: Codable, Equatable {
    /// Công tắt tự học (đọc qua `effectiveEnabled`).
    public var enabled: Bool
    /// Người dùng đã tự chọn (nút Cài đặt) → tôn trọng `enabled`; chưa chọn → coi như BẬT
    /// (kể cả file cũ ghi `enabled:false` khi chưa có nút trong UI).
    public var decided: Bool
    /// Tổng Dream RSI cộng dồn.
    public var rsi: RsiTotals
    /// Từ user hay gõ (VI+EN), count giảm dần.
    public var words: [StyleWord]
    /// Cặp sai→đúng user đã CHẤP NHẬN sửa, count giảm dần.
    public var corrections: [StyleCorrection]
    /// RSI-5: các cặp `(ngữ cảnh, ứng viên)` đang bị phạt vì từ chối/bỏ qua.
    public var rejections: [StyleRejection]
    /// Trần tổng bytes (code cấm vượt 16384).
    public var max_total_bytes: Int

    public init(
        enabled: Bool = true,
        decided: Bool = false,
        rsi: RsiTotals = RsiTotals(),
        words: [StyleWord] = [],
        corrections: [StyleCorrection] = [],
        rejections: [StyleRejection] = [],
        max_total_bytes: Int = 16384
    ) {
        self.enabled = enabled
        self.decided = decided
        self.rsi = rsi
        self.words = words
        self.corrections = corrections
        self.rejections = rejections
        self.max_total_bytes = max_total_bytes
    }

    private enum CodingKeys: String, CodingKey {
        case enabled, decided, rsi, words, corrections, rejections, max_total_bytes
    }

    /// File cũ thiếu khoá (`decided`, `rsi`, `rejections`) vẫn đọc được — thiếu khoá = mặc định.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        enabled = try c.decodeIfPresent(Bool.self, forKey: .enabled) ?? true
        decided = try c.decodeIfPresent(Bool.self, forKey: .decided) ?? false
        rsi = try c.decodeIfPresent(RsiTotals.self, forKey: .rsi) ?? RsiTotals()
        words = try c.decodeIfPresent([StyleWord].self, forKey: .words) ?? []
        corrections = try c.decodeIfPresent([StyleCorrection].self, forKey: .corrections) ?? []
        rejections = try c.decodeIfPresent([StyleRejection].self, forKey: .rejections) ?? []
        max_total_bytes = try c.decodeIfPresent(Int.self, forKey: .max_total_bytes) ?? 16384
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(enabled, forKey: .enabled)
        try c.encode(decided, forKey: .decided)
        try c.encode(rsi, forKey: .rsi)
        try c.encode(words, forKey: .words)
        try c.encode(corrections, forKey: .corrections)
        if !rejections.isEmpty {
            try c.encode(rejections, forKey: .rejections)
        }
        try c.encode(max_total_bytes, forKey: .max_total_bytes)
    }

    /// Có học không: đã chọn → theo lựa chọn; chưa chọn → BẬT.
    public var effectiveEnabled: Bool { !decided || enabled }

    /// Dòng số liệu dưới công tắt — CÙNG định dạng Windows (`style_stats_text`) và Linux.
    public var statsText: String {
        let base = UiStrings.fmt(UiStrings.rsiLine, [
            "words": String(words.count),
            "corrections": String(corrections.count),
            "pct": String(rsi.savingsRatePct),
            "chars": String(rsi.chars_saved),
        ])
        return rsi.sel_fixes > 0
            ? base + UiStrings.fmt(UiStrings.rsiSelSuffix, ["fixes": String(rsi.sel_fixes)])
            : base
    }

    public var hasLearnedData: Bool { !words.isEmpty || !corrections.isEmpty || !rsi.isZero }
}

/// Một từ cá nhân.
public struct StyleWord: Codable, Equatable {
    public var word: String
    public var count: Int
    /// RSI-3b: số lần-từ đã học kể từ lần dùng gần nhất (không phải ngày giờ). Giữ nguyên khi lưu
    /// Cài đặt — mất trường này là bán rã của Rust (`config::StyleProfileSettings`) chạy lại từ 0.
    public var idle: Int

    public init(word: String, count: Int, idle: Int = 0) {
        self.word = word
        self.count = count
        self.idle = idle
    }

    private enum CodingKeys: String, CodingKey { case word, count, idle }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        word = try c.decode(String.self, forKey: .word)
        count = try c.decode(Int.self, forKey: .count)
        idle = try c.decodeIfPresent(Int.self, forKey: .idle) ?? 0
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(word, forKey: .word)
        try c.encode(count, forKey: .count)
        if idle > 0 {
            try c.encode(idle, forKey: .idle)
        }
    }
}

/// Một cặp sai→đúng cá nhân.
public struct StyleCorrection: Codable, Equatable {
    public var from: String
    public var to: String
    public var count: Int

    public init(from: String, to: String, count: Int) {
        self.from = from
        self.to = to
        self.count = count
    }

    private enum CodingKeys: String, CodingKey { case from, to, count }
}

/// `assist` — Trợ lý ngữ pháp (P4-0 §7). Mặc định BẬT ở chế độ Chỉ gợi ý (vòng 26;
/// không bao giờ tự sửa — `auto_fix` vẫn tắt); kill-switch (D20) vẫn tắt được ngay.
/// Khớp 1-1 với crate `config` (`config::AssistSettings`) và schema — THIẾU struct
/// này từng là mẫu mất dữ liệu: model chưa biết khoá thì mỗi lần lưu từ bảng cài
/// đặt macOS âm thầm xoá khoá đó của người dùng (đã gặp với `english_words`,
/// `emoji` — xem chú thích 0.2.13 các trường bên dưới).
public struct AssistSettings: Codable, Equatable {
    /// `off` | `highlight` | `autocorrect` — mức can thiệp, mặc định `highlight` (vòng 26).
    public var mode: String
    /// `off` | `safe` — chỉ luật objective mới được tự sửa (D7), mặc định `off`.
    public var auto_fix: String
    /// `vi` | `en` | `auto` — v1 chỉ hỗ trợ `vi` (D9), mặc định `vi`.
    public var language: String
    /// Phím kiểm tra im lặng, mặc định `["space", ",", "."]` (P4-0 §7).
    public var trigger_keys: [String]
    /// Điểm hiển thị (D11).
    public var display: AssistDisplay
    /// Độ dài tối đa của một câu được kiểm tra (ký tự Unicode), mặc định `500`.
    public var max_sentence_chars: Int
    /// Bật/tắt riêng theo app (`app_id` lowercase → bool). Thiếu = dùng chung.
    public var per_app: [String: Bool]

    public init(
        mode: String = "highlight",
        auto_fix: String = "off",
        language: String = "vi",
        trigger_keys: [String] = ["space", ",", "."],
        display: AssistDisplay = AssistDisplay(),
        max_sentence_chars: Int = 500,
        per_app: [String: Bool] = [:]
    ) {
        self.mode = mode
        self.auto_fix = auto_fix
        self.language = language
        self.trigger_keys = trigger_keys
        self.display = display
        self.max_sentence_chars = max_sentence_chars
        self.per_app = per_app
    }

    /// Decode khoan dung: thiếu trường lấy mặc định (cùng quy ước `TextVNConfig`).
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let d = AssistSettings()
        mode = try c.decodeIfPresent(String.self, forKey: .mode) ?? d.mode
        auto_fix = try c.decodeIfPresent(String.self, forKey: .auto_fix) ?? d.auto_fix
        language = try c.decodeIfPresent(String.self, forKey: .language) ?? d.language
        trigger_keys = try c.decodeIfPresent([String].self, forKey: .trigger_keys) ?? d.trigger_keys
        display = try c.decodeIfPresent(AssistDisplay.self, forKey: .display) ?? d.display
        max_sentence_chars =
            try c.decodeIfPresent(Int.self, forKey: .max_sentence_chars) ?? d.max_sentence_chars
        per_app = try c.decodeIfPresent([String: Bool].self, forKey: .per_app) ?? d.per_app
    }

    /// Danh sách phím kiểm tra hợp lệ — CÙNG danh sách với `config::ASSIST_TRIGGER_KEYS`
    /// và enum của schema (P4-0 §4.1).
    public static let validTriggerKeys: [String] = ["space", ",", ".", "!", "?", ";", ":"]

    /// Cùng nghĩa với `AssistSettings::is_on()` (Rust): `off` = kill-switch tắt hẳn.
    public var isOn: Bool { mode != "off" }
}

/// `math` — Math Engine (P11, Universal Scientific & Math Engine). Mặc định TẮT.
/// Model PHẢI biết khoá này (giống `english_words`/`emoji`/`assist`) nếu không
/// lần lưu nào từ app cũng XOÁ cài đặt math của người dùng.
/// Khớp 1-1 với `textvn_math::MathConfig` (crate math) và schema.
public struct MathSettings: Codable, Equatable {
    /// Master switch — mặc định `false` (hành vi gõ cũ giữ nguyên 100%).
    public var enabled: Bool
    /// Sticky Math Mode (Ctrl+Shift+M) — chords hoạt động ở mọi app.
    public var sticky_math_mode: Bool
    /// `Normal` | `Latex` | `UnicodeMath` | `Typst` | `AutoByApp`.
    public var output_mode: String
    /// Phím leader (1 ký tự ASCII, mặc định backtick).
    public var leader_key: String
    /// Layer AltGr một-phím (opt-in).
    public var altgr_enabled: Bool
    /// Ctrl+Alt+V Smart Formula Paste.
    public var clipboard_smart_paste: Bool
    /// Ctrl+Alt+Space Quick Math Palette.
    public var palette_enabled: Bool
    /// Binding tùy chỉnh `[trigger, output]`.
    public var custom_keybindings: [[String]]
    /// Timeout chord (ms).
    public var chord_timeout_ms: Int
    /// Ngưỡng pause hiện Mini-HUD (ms).
    public var hud_pause_ms: Int
    /// Hotkey toàn cục (4 mặc định).
    public var hotkeys: [MathHotkey]
    /// Số kết quả palette tối đa.
    public var palette_max_results: Int

    public struct MathHotkey: Codable, Equatable {
        public var combo: String
        public var action: String
        public init(combo: String, action: String) {
            self.combo = combo
            self.action = action
        }
    }

    public init(
        enabled: Bool = false,
        sticky_math_mode: Bool = false,
        output_mode: String = "Normal",
        leader_key: String = "`",
        altgr_enabled: Bool = false,
        clipboard_smart_paste: Bool = true,
        palette_enabled: Bool = false,
        custom_keybindings: [[String]] = [],
        chord_timeout_ms: Int = 1500,
        hud_pause_ms: Int = 200,
        hotkeys: [MathHotkey] = [
            .init(combo: "Ctrl+Alt+M", action: "cycle_mode"),
            .init(combo: "Ctrl+Shift+M", action: "toggle_sticky"),
            .init(combo: "Ctrl+Alt+V", action: "smart_paste"),
            .init(combo: "Ctrl+Alt+Space", action: "palette"),
        ],
        palette_max_results: Int = 20
    ) {
        self.enabled = enabled
        self.sticky_math_mode = sticky_math_mode
        self.output_mode = output_mode
        self.leader_key = leader_key
        self.altgr_enabled = altgr_enabled
        self.clipboard_smart_paste = clipboard_smart_paste
        self.palette_enabled = palette_enabled
        self.custom_keybindings = custom_keybindings
        self.chord_timeout_ms = chord_timeout_ms
        self.hud_pause_ms = hud_pause_ms
        self.hotkeys = hotkeys
        self.palette_max_results = palette_max_results
    }

    /// Decode khoan dung: thiếu trường lấy mặc định (cùng quy ước TextVNConfig).
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let d = MathSettings()
        enabled = try c.decodeIfPresent(Bool.self, forKey: .enabled) ?? d.enabled
        sticky_math_mode = try c.decodeIfPresent(Bool.self, forKey: .sticky_math_mode) ?? d.sticky_math_mode
        output_mode = try c.decodeIfPresent(String.self, forKey: .output_mode) ?? d.output_mode
        leader_key = try c.decodeIfPresent(String.self, forKey: .leader_key) ?? d.leader_key
        altgr_enabled = try c.decodeIfPresent(Bool.self, forKey: .altgr_enabled) ?? d.altgr_enabled
        clipboard_smart_paste = try c.decodeIfPresent(Bool.self, forKey: .clipboard_smart_paste) ?? d.clipboard_smart_paste
        palette_enabled = try c.decodeIfPresent(Bool.self, forKey: .palette_enabled) ?? d.palette_enabled
        custom_keybindings = try c.decodeIfPresent([[String]].self, forKey: .custom_keybindings) ?? d.custom_keybindings
        chord_timeout_ms = try c.decodeIfPresent(Int.self, forKey: .chord_timeout_ms) ?? d.chord_timeout_ms
        hud_pause_ms = try c.decodeIfPresent(Int.self, forKey: .hud_pause_ms) ?? d.hud_pause_ms
        hotkeys = try c.decodeIfPresent([MathHotkey].self, forKey: .hotkeys) ?? d.hotkeys
        palette_max_results = try c.decodeIfPresent(Int.self, forKey: .palette_max_results) ?? d.palette_max_results
    }
}

public struct TextVNConfig: Codable, Equatable {
    public var config_version: Int
    public var enabled: Bool
    public var method: String
    public var diacritic_style: String
    public var free_marking: Bool
    public var auto_restore_english: Bool
    public var auto_capitalize: Bool
    public var macro_trigger: String
    public var allow_macro_when_vi_off: Bool
    /// Quick Telex (cc→ch, nn→ng…) — cùng khoá `config.quick_telex` như Windows/Linux.
    public var quick_telex: Bool
    public var output_charset: String
    public var show_dialog_on_startup: Bool
    public var autostart: Bool
    /// Gõ không gạch chân. Bản cài mới/lưu từ Cài đặt luôn ghi khoá này (mặc định
    /// `true`); config THIẾU khoá (bản cũ, sửa tay) → `false` = gạch chân — cùng
    /// quy ước với IMK (`configNonPreedit`) và CHANGELOG 0.2.27 (R2-49).
    public var non_preedit: Bool
    public var run_in_tray: Bool
    /// R2-106: KHÔNG còn hiển thị/thực thi — phím chuyển cố định Ctrl+Shift như
    /// Windows/Linux. Giữ trường để config.json cũ đọc/ghi lại không mất khoá.
    public var switch_key: String
    public var macros: [MacroEntry]
    /// Từ điển EN của người dùng (một từ/dòng trong UI) — engine restore các từ
    /// này bất kể fold có trùng âm tiết Việt thông dụng (xem
    /// docs/specs/language-detection.md). THIẾU trường này từng khiến bản macOS
    /// XOÁ `english_words` mỗi lần lưu config (bắt khi đồng bộ 0.2.13).
    public var english_words: [String]
    /// Gõ tắt emoji — thiếu trường này thì mỗi lần lưu config XOÁ `emoji[]` của
    /// người dùng (tray Windows/Linux giữ nguyên khoá qua SettingsDoc).
    public var emoji: [EmojiEntry]
    /// Gợi ý hoàn tất từ tiếng Việt bằng Tab (`post/suggest_vn.rs`) — chỉ
    /// `enabled` được engine dùng. Thiếu khoá = tắt, Mặc định `false`: Tab giữ
    /// hành vi cũ đi qua app. Model PHẢI biết khoá này (giống
    /// `english_words`/`emoji`/`assist`) nếu không mỗi lần lưu từ app cũng
    /// xoá cài đặt `suggest` của người dùng.
    public var suggest: SuggestSettings
    /// Trợ lý ngữ pháp (P4-0 §7) — mặc định Chỉ gợi ý (`highlight`, vòng 26). Model PHẢI biết
    /// khoá này (giống `english_words`/`emoji`) nếu không lần lưu nào từ app cũng
    /// xoá cài đặt assist của người dùng.
    public var assist: AssistSettings
    /// User Style Profile (P7, vòng 54) — model PHẢI biết khoá này nếu không
    /// lần lưu nào từ app cũng XOÁ dữ liệu học của người dùng.
    public var style_profile: StyleProfileSettings
    /// Math Engine (P11) — model PHẢI biết khoá này nếu không lần lưu nào
    /// từ app cũng XOÁ cài đặt math của người dùng (mẫu english_words 0.2.13).
    public var math: MathSettings

    public init(
        config_version: Int = 1,
        enabled: Bool = true,
        method: String = "telex",
        diacritic_style: String = "old",
        free_marking: Bool = true,
        auto_restore_english: Bool = true,
        auto_capitalize: Bool = true,
        macro_trigger: String = "tab",
        allow_macro_when_vi_off: Bool = false,
        quick_telex: Bool = false,
        output_charset: String = "unicode_precomposed",
        show_dialog_on_startup: Bool = true,
        autostart: Bool = false,
        non_preedit: Bool = true,
        run_in_tray: Bool = true,
        switch_key: String = "ctrl_shift",
        macros: [MacroEntry] = [],
        english_words: [String] = [],
        emoji: [EmojiEntry] = [],
        suggest: SuggestSettings = SuggestSettings(),
        assist: AssistSettings = AssistSettings(),
        style_profile: StyleProfileSettings = StyleProfileSettings(),
        math: MathSettings = MathSettings()
    ) {
        self.config_version = config_version
        self.enabled = enabled
        self.method = method
        self.diacritic_style = diacritic_style
        self.free_marking = free_marking
        self.auto_restore_english = auto_restore_english
        self.auto_capitalize = auto_capitalize
        self.macro_trigger = macro_trigger
        self.allow_macro_when_vi_off = allow_macro_when_vi_off
        self.quick_telex = quick_telex
        self.output_charset = output_charset
        self.show_dialog_on_startup = show_dialog_on_startup
        self.autostart = autostart
        self.non_preedit = non_preedit
        self.run_in_tray = run_in_tray
        self.switch_key = switch_key
        self.macros = macros
        self.english_words = english_words
        self.emoji = emoji
        self.suggest = suggest
        self.assist = assist
        self.style_profile = style_profile
        self.math = math
    }

    /// Decode khoan dung: khoá THIẾU lấy mặc định (config do bản cũ/mới hơn ghi
    /// không bị coi là hỏng); khoá sai KIỂU vẫn throw → `.corrupt` (review R3 F3-14).
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let d = TextVNConfig()
        config_version = try c.decodeIfPresent(Int.self, forKey: .config_version) ?? d.config_version
        enabled = try c.decodeIfPresent(Bool.self, forKey: .enabled) ?? d.enabled
        method = try c.decodeIfPresent(String.self, forKey: .method) ?? d.method
        diacritic_style = try c.decodeIfPresent(String.self, forKey: .diacritic_style) ?? d.diacritic_style
        free_marking = try c.decodeIfPresent(Bool.self, forKey: .free_marking) ?? d.free_marking
        auto_restore_english = try c.decodeIfPresent(Bool.self, forKey: .auto_restore_english) ?? d.auto_restore_english
        auto_capitalize = try c.decodeIfPresent(Bool.self, forKey: .auto_capitalize) ?? d.auto_capitalize
        macro_trigger = try c.decodeIfPresent(String.self, forKey: .macro_trigger) ?? d.macro_trigger
        allow_macro_when_vi_off = try c.decodeIfPresent(Bool.self, forKey: .allow_macro_when_vi_off) ?? d.allow_macro_when_vi_off
        quick_telex = try c.decodeIfPresent(Bool.self, forKey: .quick_telex) ?? d.quick_telex
        output_charset = try c.decodeIfPresent(String.self, forKey: .output_charset) ?? d.output_charset
        show_dialog_on_startup = try c.decodeIfPresent(Bool.self, forKey: .show_dialog_on_startup) ?? d.show_dialog_on_startup
        autostart = try c.decodeIfPresent(Bool.self, forKey: .autostart) ?? d.autostart
        // KHÔNG lấy d.non_preedit (true): thiếu khoá = gạch chân, như IMK (R2-49).
        non_preedit = try c.decodeIfPresent(Bool.self, forKey: .non_preedit) ?? false
        run_in_tray = try c.decodeIfPresent(Bool.self, forKey: .run_in_tray) ?? d.run_in_tray
        switch_key = try c.decodeIfPresent(String.self, forKey: .switch_key) ?? d.switch_key
        macros = try c.decodeIfPresent([MacroEntry].self, forKey: .macros) ?? d.macros
        english_words = try c.decodeIfPresent([String].self, forKey: .english_words) ?? d.english_words
        emoji = try c.decodeIfPresent([EmojiEntry].self, forKey: .emoji) ?? d.emoji
        suggest = try c.decodeIfPresent(SuggestSettings.self, forKey: .suggest) ?? d.suggest
        assist = try c.decodeIfPresent(AssistSettings.self, forKey: .assist) ?? d.assist
        // P7 (vòng 54): thiếu khoá = giữ default — model biết khoá là để KHÔNG
        // xoá dữ liệu học khi lưu từ app (mẫu english_words 0.2.13).
        style_profile = try c.decodeIfPresent(StyleProfileSettings.self, forKey: .style_profile) ?? d.style_profile
        // P11 (math): thiếu khoá = default TẮT — không xoá cài đặt khi lưu.
        math = try c.decodeIfPresent(MathSettings.self, forKey: .math) ?? d.math
    }

    public static func `default`() -> TextVNConfig {
        TextVNConfig()
    }

    public enum LoadError: Error {
        /// File chưa tồn tại / không đọc được.
        case missing
        /// File có nhưng không phải config hợp lệ.
        case corrupt
    }

    public static func defaultConfigURL() -> URL {
        let appSupport = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first!
        let textvnDir = appSupport.appendingPathComponent("TextVN", isDirectory: true)
        return textvnDir.appendingPathComponent("config.json")
    }

    /// Đọc thuần — không đụng file. Dùng cho hot-reload (MAC-053): lỗi → caller giữ
    /// bản đang dùng.
    public static func read(from url: URL? = nil) -> Result<TextVNConfig, LoadError> {
        let fileURL = url ?? defaultConfigURL()
        guard let data = try? Data(contentsOf: fileURL) else { return .failure(.missing) }
        // ENT-POLICY-1: hiện giá trị bị chính sách quản trị khoá (một nguồn trong Rust).
        guard let cfg = try? JSONDecoder().decode(TextVNConfig.self, from: PolicyLock.displayData(data)) else {
            return .failure(.corrupt)
        }
        return .success(cfg)
    }

    /// Nạp lúc khởi động. File hỏng → dời sang `config.json.corrupt-<ts>` rồi dùng
    /// mặc định: trước đây bản lỗi nằm yên tới lần persist kế và bị ghi đè → mất
    /// macro của người dùng (review R3 F3-14). Giống `.bak` bên tray Windows.
    public static func load(from url: URL? = nil) -> TextVNConfig {
        let fileURL = url ?? defaultConfigURL()
        switch read(from: fileURL) {
        case let .success(cfg):
            return cfg
        case .failure(.missing):
            return .default()
        case .failure(.corrupt):
            let backup = quarantineCorrupt(fileURL)
            NSLog("[TextVN] config.json hỏng — đã giữ bản lỗi ở %@, dùng mặc định",
                  backup?.path ?? "(không dời được)")
            return .default()
        }
    }

    /// Dời file hỏng sang tên `<file>.corrupt-<unix-ts>`; trả đường dẫn mới.
    @discardableResult
    static func quarantineCorrupt(_ fileURL: URL) -> URL? {
        let ts = Int(Date().timeIntervalSince1970)
        let dst = fileURL.deletingLastPathComponent()
            .appendingPathComponent("\(fileURL.lastPathComponent).corrupt-\(ts)")
        do {
            try FileManager.default.moveItem(at: fileURL, to: dst)
            return dst
        } catch {
            return nil
        }
    }

    public func save(to url: URL? = nil, replaceLearned: Bool = false) throws {
        let fileURL = url ?? Self.defaultConfigURL()
        let dir = fileURL.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true, attributes: [
            .posixPermissions: 0o700
        ])
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        // Bộ gõ (tiến trình khác) ghi dữ liệu học thẳng vào file — bản trong bộ nhớ của app
        // có thể cũ, không được đè mất (R2-152).
        // `replaceLearned` (nút "Xóa dữ liệu đã học"): bản trong bộ nhớ MỚI ĐÚNG, không lấy lại từ đĩa.
        var snapshot = self
        let onDisk = (try? Data(contentsOf: fileURL)).flatMap {
            try? JSONDecoder().decode(TextVNConfig.self, from: $0)
        }
        if !replaceLearned, let onDisk {
            snapshot.style_profile.words = onDisk.style_profile.words
            snapshot.style_profile.corrections = onDisk.style_profile.corrections
            snapshot.style_profile.rejections = onDisk.style_profile.rejections
            snapshot.style_profile.rsi = onDisk.style_profile.rsi
        }
        // AUDIT-110: ghi CHỈ các khoá đổi so với tệp đang có (một nguồn với khay Windows qua C ABI
        // `ime_config_write_changes`). Ghi cả cấu hình làm "mặc định của công ty" không bao giờ áp được. Tệp chưa có
        // ⇒ so với cấu hình "thiếu khoá" (giải mã `{}`, vd `non_preedit = false`) ⇒ R2-49 vẫn ghi `non_preedit`.
        let base = try onDisk ?? JSONDecoder().decode(TextVNConfig.self, from: Data("{}".utf8))
        let oldData = try encoder.encode(base)
        let newData = try encoder.encode(snapshot)
        let pathBytes = Array(fileURL.path.utf8)
        let rc: Int32 = pathBytes.withUnsafeBufferPointer { p in
            oldData.withUnsafeBytes { o in
                newData.withUnsafeBytes { n in
                    ime_config_write_changes(
                        p.baseAddress, p.count,
                        o.bindMemory(to: UInt8.self).baseAddress, o.count,
                        n.bindMemory(to: UInt8.self).baseAddress, n.count
                    )
                }
            }
        }
        guard rc == 0 else { throw ConfigWriteError.rejected(code: rc) }
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: fileURL.path)
    }
}

extension TextVNConfig {
    /// U-10 (E165): nút "Mặc định" — lõi Rust XOÁ mọi khoá tuỳ chọn khỏi `config.json` (`ime_config_reset_keys`, một nguồn
    /// với khay Windows và cửa sổ Cài đặt Linux), KHÔNG ghi giá trị mặc định sản phẩm, để "mặc định của công ty"
    /// (`policy.defaults`) còn áp được. Giữ gõ tắt, emoji, từ tiếng Anh, dữ liệu tự học, `autostart` và khoá lạ.
    public static func resetKeys(at url: URL? = nil) throws {
        let fileURL = url ?? defaultConfigURL()
        try FileManager.default.createDirectory(
            at: fileURL.deletingLastPathComponent(), withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700])
        let pathBytes = Array(fileURL.path.utf8)
        let rc: Int32 = pathBytes.withUnsafeBufferPointer { p in
            ime_config_reset_keys(p.baseAddress, p.count)
        }
        guard rc == 0 else { throw ConfigWriteError.rejected(code: rc) }
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: fileURL.path)
    }
}

/// AUDIT-110: lõi Rust từ chối ghi `config.json` (giá trị sai schema / lỗi đĩa) — mã `IME_ERR_*` của C ABI.
public enum ConfigWriteError: Error {
    case rejected(code: Int32)
}


public final class ConfigStore: ObservableObject {
    public static let shared = ConfigStore()

    @Published public var config: TextVNConfig {
        didSet {
            onConfigChanged?(config)
        }
    }

    public var onConfigChanged: ((TextVNConfig) -> Void)?
    private let customURL: URL?

    public init(url: URL? = nil) {
        self.customURL = url
        self.config = TextVNConfig.load(from: url)
    }

    public func reload() {
        self.config = TextVNConfig.load(from: customURL)
    }

    /// Hot-reload (MAC-053, P2-4 §2): file hợp lệ và KHÁC bản đang dùng → áp dụng,
    /// trả `true`. File thiếu/sai schema → GIỮ bản đang dùng, không dời file (người
    /// dùng có thể đang sửa dở). Chính `persist()` ghi ra → bằng nhau → `false`.
    @discardableResult
    public func reloadFromDisk() -> Bool {
        guard case let .success(cfg) = TextVNConfig.read(from: customURL), cfg != config else {
            return false
        }
        config = cfg
        return true
    }

    public func persist() {
        do {
            try config.save(to: customURL)
        } catch {
            NSLog("[TextVN] Failed to save config: %@", error.localizedDescription)
        }
    }

    /// Lần chạy đầu (bản cài .pkg không tạo config.json): ghi mặc định ra đĩa để
    /// IMK đọc đúng giá trị Cài đặt đang hiển thị (vd `non_preedit: true`) thay vì
    /// mặc định "thiếu khoá" của nó (R2-49). File đã có → không đụng.
    @discardableResult
    public func persistIfMissing() -> Bool {
        let fileURL = customURL ?? TextVNConfig.defaultConfigURL()
        guard !FileManager.default.fileExists(atPath: fileURL.path) else { return false }
        persist()
        return FileManager.default.fileExists(atPath: fileURL.path)
    }

    /// Nút "Xóa dữ liệu đã học": xoá từ, cặp sửa, bảng phạt từ chối, số liệu Dream RSI; giữ công tắt tự học.
    public func clearLearnedData() {
        config.style_profile.words = []
        config.style_profile.corrections = []
        config.style_profile.rejections = []
        config.style_profile.rsi = RsiTotals()
        do {
            try config.save(to: customURL, replaceLearned: true)
        } catch {
            NSLog("[TextVN] Failed to save config: %@", error.localizedDescription)
        }
    }

    /// Nút "Mặc định" (U-10, E165): lõi xoá khoá tuỳ chọn khỏi tệp rồi nạp lại từ đĩa. Dữ liệu người dùng (gõ tắt,
    /// emoji, từ tiếng Anh, dữ liệu tự học, `autostart`) được lõi giữ (vòng 16 audit B5: từng bị xoá âm thầm — S9);
    /// công tắc tự học trở về mặc định (bật, chưa quyết định). Lỗi ghi ⇒ giữ nguyên cấu hình đang dùng.
    public func resetToDefaults() {
        do {
            try TextVNConfig.resetKeys(at: customURL)
        } catch {
            NSLog("[TextVN] Failed to reset config: %@", error.localizedDescription)
            return
        }
        reload()
    }
}
