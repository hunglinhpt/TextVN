// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn-config` — load/validate `config.v1` (P0-3 §1).
//!
//! Slice 1: subset trường **engine** dùng; các trường UI (hotkeys, macros, updates, …)
//! chấp nhận khi parse (serde bỏ unknown) nhưng chưa hành xử — schema JSON đầy đủ
//! và migration để slice config riêng (P0-3 §1.3).
//!
//! Lỗi trả về **không chứa nội dung file config** (S2 — không ghi text người dùng ra log).

use serde::{Deserialize, Serialize};

use std::collections::BTreeMap;

pub mod crash;
pub mod diag;
pub mod doc;
pub mod macro_text;
pub mod policy;
pub mod sandbox;

pub use doc::{DocError, DocKind, SettingsDoc};
pub use textvn_math::{MathConfig, MathOutputMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    #[default]
    Telex,
    Vni,
    Viqr,
    SimpleTelex,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Telex => "telex",
            Method::Vni => "vni",
            Method::Viqr => "viqr",
            Method::SimpleTelex => "simple_telex",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DiacriticStyle {
    /// `hoà` (mới — dấu ở âm cuối của cụm âm)
    #[default]
    New,
    /// `hòa` (cũ — dấu ở âm đầu của cụm âm)
    Old,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MacroTrigger {
    #[default]
    Tab,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OutputCharset {
    #[default]
    UnicodePrecomposed,
    UnicodeDecomposed,
    Tcvn3,
    VniWindows,
}

/// `config.macros[].when` (P0-3 §1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MacroWhen {
    #[default]
    Always,
    ViOn,
}

/// `config.macros[]` — gõ tắt (P0-3 §1.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroEntry {
    pub trigger: String,
    pub expand: String,
    #[serde(default)]
    pub when: MacroWhen,
}

/// `config.emoji[]` — gõ tắt emoji (P0-3 §1.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmojiEntry {
    pub trigger: String,
    pub glyph: String,
}

/// Subset `config.v1.json` mà engine quan tâm (P0-3 §1.1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub config_version: u32,
    pub enabled: bool,
    pub method: Method,
    pub diacritic_style: DiacriticStyle,
    pub free_marking: bool,
    pub auto_restore_english: bool,
    pub auto_capitalize: bool,
    pub macro_trigger: MacroTrigger,
    pub allow_macro_when_vi_off: bool,
    pub output_charset: OutputCharset,
    pub macros: Vec<MacroEntry>,
    pub emoji: Vec<EmojiEntry>,
    /// `english_words[]` — từ tiếng Anh giữ nguyên khi Telex biến thành chuỗi trông
    /// như tiếng Việt (`text` → `tết`). **Mặc định rỗng, không bật sẵn** — `test` → `tết`
    /// là ca mơ hồ (xem `core/src/post/restore_en.rs`; mẫu: `data/stop_en.txt`).
    #[serde(default)]
    pub english_words: Vec<String>,
    /// Bật hội thoại này khi khởi động (UniKey 4.6 RC2 parity). Mặc định true.
    #[serde(default = "default_true")]
    pub show_dialog_on_startup: bool,
    /// Quick Telex (OpenKey): phụ âm đầu gõ đôi → cụm phụ âm
    /// (`cc→ch gg→gi kk→kh nn→ng qq→qu pp→ph tt→th`). Chỉ Telex/Simple Telex; mặc định tắt.
    #[serde(default)]
    pub quick_telex: bool,
    /// Gợi ý hoàn tất từ tiếng Việt bằng Tab (`post/suggest_vn.rs`). Cấu trúc
    /// theo P0-3 §1.1 `"suggest": { "enabled": bool, … }` — chỉ `enabled` được
    /// engine dùng; thiếu khoá = tắt (Tab giữ hành vi cũ).
    #[serde(default)]
    pub suggest: SuggestSettings,
    /// Trợ lý ngữ pháp (Phần 4 — `P4-0-MASTER-PLAN.md` §7). Mặc định **Chỉ
    /// gợi ý** (`mode: highlight`) từ 0.2.38 — người dùng từng tắt tường minh
    /// (`mode: "off"`) giữ nguyên (serde default chỉ áp cho khoá thiếu).
    #[serde(default)]
    pub assist: AssistSettings,
    /// User Style Profile (P7 — vòng 54): dữ liệu học cá nhân (từ hay dùng +
    /// cặp sai→đúng đã chấp nhận). OPT-IN tắt mặc định (G8); cap chặt
    /// (200 từ / 50 cặp / ≤16KB — `sanitize` chạy sau parse).
    #[serde(default)]
    pub style_profile: StyleProfileSettings,
    /// P11 — Math Engine (`config.math`). Mặc định TẮT (hành vi gõ cũ giữ
    /// nguyên 100%); reuse [`textvn_math::MathConfig`] — serde default đủ cho
    /// config cũ không có section `math` (tương thích ngược P0-3).
    #[serde(default)]
    pub math: textvn_math::MathConfig,
}

/// Phần `"suggest"` của `config.v1.json` (P0-3 §1.1). Các trường khác trong
/// spec (`provider`, `ollama`…) là tương lai — serde bỏ qua khoá lạ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SuggestSettings {
    /// Bật Tab hoàn tất từ tiếng Việt. Mặc định `false`.
    pub enabled: bool,
    /// Phím kích hoạt hoàn tất (vòng 24): `tab` (mặc định — hành vi cũ) hoặc
    /// `tab_and_space` — Space CŨNG hoàn tất từ (kèm space) khi từ đang gõ
    /// CHƯA phải từ đúng hoàn chỉnh (không bao giờ viết lại từ đã đúng).
    pub trigger: SuggestTrigger,
    /// EMOJI-6a (P0-11): hiện bảng gợi ý emoji inline khi gõ `:` trong ô thường.
    /// Mặc định `true` (bật sau cài); ô secure/terminal/passthrough/math không bao giờ hiện.
    #[serde(default = "default_true")]
    pub emoji_inline: bool,
}

impl Default for SuggestSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            trigger: SuggestTrigger::default(),
            emoji_inline: true,
        }
    }
}

/// Phím kích hoạt hoàn tất từ (`suggest.trigger`, vòng 24).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SuggestTrigger {
    /// Chỉ Tab (mặc định — giữ hành vi cũ).
    #[default]
    Tab,
    /// Tab và Space.
    TabAndSpace,
}

/// `assist.mode` (P4-0 §7): mức can thiệp của Trợ lý ngữ pháp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AssistMode {
    /// Không kiểm tra, không hiện gì (kill-switch của người dùng — lưu ý:
    /// mặc định SAU CÀI là Highlight, xem [`AssistSettings::default`]).
    #[default]
    Off,
    /// Chỉ gợi ý lỗi (Mode 1 — P4-0 §4.2).
    Highlight,
    /// Tự sửa lỗi objective + gợi ý lỗi mơ hồ (Mode 2 — P4-0 §4.3).
    Autocorrect,
}

impl AssistMode {
    /// Chuỗi trên wire/JSON (khớp schema).
    pub fn as_str(self) -> &'static str {
        match self {
            AssistMode::Off => "off",
            AssistMode::Highlight => "highlight",
            AssistMode::Autocorrect => "autocorrect",
        }
    }
}

/// `assist.auto_fix` (P4-0 §7): chỉ luật **objective** mới được tự sửa (D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AssistAutoFix {
    /// Không bao giờ tự sửa (mặc định).
    #[default]
    Off,
    /// Chỉ tự sửa luật objective ("safe").
    Safe,
}

impl AssistAutoFix {
    pub fn as_str(self) -> &'static str {
        match self {
            AssistAutoFix::Off => "off",
            AssistAutoFix::Safe => "safe",
        }
    }
}

/// `assist.language` (P4-0 §7). v1 **chỉ** hỗ trợ `vi` (D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AssistLanguage {
    /// Tiếng Việt (mặc định).
    #[default]
    Vi,
    /// Tiếng Anh — chưa hỗ trợ ở v1 (giữ giá trị để không phá config tương lai).
    En,
    /// Tự nhận diện — chưa hỗ trợ ở v1.
    Auto,
}

impl AssistLanguage {
    pub fn as_str(self) -> &'static str {
        match self {
            AssistLanguage::Vi => "vi",
            AssistLanguage::En => "en",
            AssistLanguage::Auto => "auto",
        }
    }
}

/// E106: mặc định `assist.display.idle_ms` — "dừng gõ ~1 s thì hiện gợi ý" (chủ repo, R2-154/155 / P9).
/// MỘT nguồn: TSF (`PANEL_IDLE_MS`), IBus/Fcitx5 (`LC_ASSIST_IDLE_MS`), macOS, các bảng cài đặt và
/// schema phải khớp số này (test chốt). Trước E106 schema/UI ghi 700 nhưng 3 bộ gõ cứng 1000 và
/// KHÔNG đọc cài đặt.
pub const ASSIST_IDLE_MS_DEFAULT: u32 = 1_000;

/// `assist.display` — **điểm hiển thị** tách khỏi điểm kiểm tra (D11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssistDisplay {
    /// Hiện gợi ý khi gặp dấu kết thúc câu (`.` `!` `?`).
    pub show_on_sentence_end: bool,
    /// Ngừng gõ bao lâu (ms) thì hiện gợi ý.
    pub idle_ms: u32,
    /// Hiện gợi ý ngay khi gõ dấu phẩy (mặc định tắt — tránh spam UI).
    pub show_on_comma: bool,
    /// Vòng 28: khi **Tự sửa lỗi** đang chạy, KHÔNG hiện panel gợi ý còn lại
    /// sau khi auto-fix xong (text đã được sửa lặng lẽ — panel là noise với
    /// người dùng chọn ẩn). Mặc định `false` — vẫn hiện lỗi còn lại.
    pub hide_on_auto_fix: bool,
}

impl Default for AssistDisplay {
    fn default() -> Self {
        AssistDisplay {
            show_on_sentence_end: true,
            idle_ms: ASSIST_IDLE_MS_DEFAULT,
            show_on_comma: false,
            hide_on_auto_fix: false,
        }
    }
}

/// `assist.trigger_keys` hợp lệ (P4-0 §4.1) — cùng danh sách với schema.
pub const ASSIST_TRIGGER_KEYS: [&str; 7] = ["space", ",", ".", "!", "?", ";", ":"];

/// `assist.trigger_keys` mặc định (P4-0 §7).
pub fn default_assist_trigger_keys() -> Vec<String> {
    vec!["space".to_string(), ",".to_string(), ".".to_string()]
}

/// `assist` — Trợ lý ngữ pháp (P4-0 §7). Mặc định sau cài (vòng 26/0.2.38):
/// `mode: highlight` (Chỉ gợi ý), `auto_fix: off` — thiếu khoá nhận mặc định
/// đó; người dùng từng tắt tường minh giữ nguyên lựa chọn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AssistSettings {
    /// Mức can thiệp (mặc định `highlight` — xem [`AssistSettings::default`]).
    pub mode: AssistMode,
    /// **Không còn quyết định gì từ 0.2.75**: Mode 2 chỉ phụ thuộc `mode == autocorrect` (luôn mức an toàn).
    /// Giữ trong config cho tương thích; UI tự đặt `safe` khi chọn "Tự sửa lỗi an toàn", `off` khi không.
    pub auto_fix: AssistAutoFix,
    /// Ngôn ngữ kiểm tra (v1 chỉ `vi`).
    pub language: AssistLanguage,
    /// Phím kiểm tra im lặng (mặc định space, `,`, `.`).
    pub trigger_keys: Vec<String>,
    /// Điểm hiển thị (D11).
    pub display: AssistDisplay,
    /// Độ dài tối đa của một câu được kiểm tra (ký tự Unicode).
    pub max_sentence_chars: u32,
    /// Bật/tắt riêng theo app (`app_id` → bool, so khớp không phân biệt hoa/thường — E108). Thiếu =
    /// dùng chung.
    pub per_app: BTreeMap<String, bool>,
}

impl Default for AssistSettings {
    fn default() -> Self {
        AssistSettings {
            // Vòng 26 (0.2.38): mặc định BẬT ở chế độ Chỉ gợi ý (Mode 1) —
            // không bao giờ tự sửa chữ (Tự sửa lỗi vẫn tắt). Kill-switch
            // (menu khay) vẫn tắt được ngay lập tức.
            mode: AssistMode::Highlight,
            auto_fix: AssistAutoFix::Off,
            language: AssistLanguage::Vi,
            trigger_keys: default_assist_trigger_keys(),
            display: AssistDisplay::default(),
            max_sentence_chars: 500,
            per_app: BTreeMap::new(),
        }
    }
}

impl AssistSettings {
    /// Trợ lý có đang bật ở mức nào đó không (kill-switch đọc cái này).
    pub fn is_on(&self) -> bool {
        self.mode != AssistMode::Off
    }

    /// App này có bị tắt Trợ lý ngữ pháp riêng không (`per_app`) — MỘT luật cho 3 OS (SF-10 mục 5,
    /// E108): so khớp KHÔNG phân biệt hoa/thường ở CẢ khoá config lẫn `app_id` (Windows tên exe,
    /// macOS bundle id, Fcitx5 `program()`), bỏ khoảng trắng đầu/cuối. Trước E108 chỉ hạ chữ
    /// `app_id` ⇒ khoá `"Code.exe"` không bao giờ khớp; macOS so nguyên chữ; Linux bỏ qua.
    /// Nhiều khoá cùng khớp (`"A"`/`"a"`) ⇒ có một khoá `false` là tắt (người dùng đã chủ động tắt).
    pub fn is_app_disabled(&self, app_id: &str) -> bool {
        let id = app_id.trim();
        if id.is_empty() || self.per_app.is_empty() {
            return false;
        }
        let id = id.to_lowercase();
        self.per_app
            .iter()
            .any(|(app, enabled)| !enabled && app.trim().to_lowercase() == id)
    }

    /// Đọc LỎNG `assist.per_app` từ một tài liệu JSON dạng config (đủ hoặc chỉ `{"assist":
    /// {"per_app":{..}}}`) — cho C ABI `ime_assist_app_disabled` (Linux/macOS). Bỏ qua giá trị
    /// không phải bool; thiếu khối ⇒ rỗng. JSON hỏng ⇒ `ConfigError::Schema`.
    pub fn per_app_from_json(json: &[u8]) -> Result<Self, ConfigError> {
        let v: serde_json::Value = serde_json::from_slice(json).map_err(|_| ConfigError::Schema)?;
        let mut s = AssistSettings::default();
        if let Some(map) = v
            .get("assist")
            .and_then(|a| a.get("per_app"))
            .and_then(|p| p.as_object())
        {
            for (app, on) in map {
                if let Some(on) = on.as_bool() {
                    s.per_app.insert(app.clone(), on);
                }
            }
        }
        Ok(s)
    }
}

fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// User Style Profile (USP — P7, vòng 54): dữ liệu học CÁ NHÂN (từ hay dùng +
// cặp sai→đúng user đã chấp nhận). OPT-IN tắt mặc định (G8); cap chặt theo
// yêu cầu chủ repo "style lưu không được phép quá lớn".
// ---------------------------------------------------------------------------

/// Số từ cá nhân tối đa — RSI-6: hằng số của luật hợp nhất chung (`textvn_core::post::style_consolidate`).
pub use textvn_core::post::style_consolidate::STYLE_WORD_CAP;
/// Số cặp sai→đúng tối đa.
pub const STYLE_CORRECTION_CAP: usize = 50;
/// RSI-5: số mục phạt từ chối tối đa theo cặp `(ngữ cảnh, ứng viên)`.
pub const STYLE_REJECTION_CAP: usize = 64;
/// RSI-5: trần điểm phạt lưu cấu hình (khớp `MAX_PENALTY` của `textvn-core`).
pub const STYLE_REJECTION_MAX_PENALTY: u16 = 20;
/// Độ dài 1 từ/cặp tối đa (ký tự Unicode).
pub const STYLE_ENTRY_MAX_CHARS: usize = 32;
/// Trần tổng bytes của khối style khi serialize (code cấm vượt 16384 dù user chỉnh).
pub const STYLE_MAX_TOTAL_BYTES: usize = 16 * 1024;
/// Dream consolidation (F-P10-3 / RSI-6): ngưỡng tỉa mục count-1, số mục count-1 giữ lại, ngưỡng
/// chia đôi — MỘT nguồn với engine (`textvn_core::post::style_consolidate`, G22).
pub use textvn_core::post::style_consolidate::{
    STYLE_DECAY_AT, STYLE_ONEOFF_KEEP, STYLE_ONEOFF_TRIGGER,
};
/// RSI-3b (P0-8 §6 M2 — chủ repo 2026-11-29: bán rã theo CHU KỲ HỌC, không lưu ngày giờ): một từ cá
/// nhân không được dùng lại trong `STYLE_IDLE_HALF_LIFE` lần-từ học được (tổng count các drain sau
/// đó) thì count chia đôi. Đo bằng LƯỢNG GÕ, không bằng đồng hồ: nghỉ gõ không làm hồ sơ phai;
/// ~30 000 lần-từ ≈ một–hai tuần gõ văn phòng liên tục.
pub const STYLE_IDLE_HALF_LIFE: u32 = 30_000;

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

/// Từ cá nhân: từ + số lần dùng.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleWord {
    pub word: String,
    pub count: u32,
    /// RSI-3b: số lần-từ đã học kể từ lần dùng từ này gần nhất (không phải ngày giờ — G8). Vắng
    /// mặt = 0 (tệp cũ, và không ghi khi 0 để tệp gọn).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub idle: u32,
}

/// Cặp sai→đúng user đã chấp nhận (số lần).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleCorrection {
    pub from: String,
    pub to: String,
    pub count: u32,
}

/// RSI-5 (M4): điểm phạt từ chối/bỏ qua theo cặp `(ngữ cảnh, ứng viên)` lưu cục bộ (G8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleRejection {
    pub context: String,
    pub candidate: String,
    pub penalty: u16,
}

/// Tổng Dream RSI cộng dồn qua mọi phiên (P10) — chỉ **bộ đếm** (G8: không phím, không chữ).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RsiTotals {
    /// Phím chữ thật người dùng đã gõ (cùng định nghĩa `DreamRsi::keys_typed`).
    pub keys_typed: u64,
    /// Số lần nhận gợi ý.
    pub accepts: u64,
    /// Ký tự không phải gõ nhờ gợi ý.
    pub chars_saved: u64,
    /// SEL-5 (Dream RSI): số lỗi đã sửa qua đường kiểm tra vùng chọn.
    pub sel_fixes: u64,
}

impl RsiTotals {
    /// Tỷ lệ tiết kiệm `chars_saved / (chars_saved + keys_typed)` (%), 0 khi chưa có số liệu.
    pub fn savings_rate_pct(&self) -> u32 {
        // u128: không tràn kể cả khi hai bộ đếm sát u64::MAX.
        let total = self.chars_saved as u128 + self.keys_typed as u128;
        (self.chars_saved as u128 * 100)
            .checked_div(total)
            .unwrap_or(0) as u32
    }

    /// Cộng dồn một lượt delta (saturating — không bao giờ tràn/panic).
    pub fn add(&mut self, delta: &RsiTotals) {
        self.keys_typed = self.keys_typed.saturating_add(delta.keys_typed);
        self.accepts = self.accepts.saturating_add(delta.accepts);
        self.chars_saved = self.chars_saved.saturating_add(delta.chars_saved);
        self.sel_fixes = self.sel_fixes.saturating_add(delta.sel_fixes);
    }

    /// Có số liệu nào chưa.
    pub fn is_zero(&self) -> bool {
        self.keys_typed == 0 && self.accepts == 0 && self.chars_saved == 0 && self.sel_fixes == 0
    }
}

/// Khối `style_profile` của `config.v1.json`. Thiếu khoá = default (BẬT, rỗng).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleProfileSettings {
    /// Công tắc tự học. Từ 0.2.74 **bật mặc định** (chỉ học trên máy này, offline, không bao
    /// giờ học ở ô mật khẩu/terminal — `prediction_blocked`); tắt bằng nút trong Cài đặt.
    /// Đọc qua [`Self::effective_enabled`], không đọc trực tiếp.
    pub enabled: bool,
    /// `true` khi người dùng đã tự chọn (nút Cài đặt, hoặc sửa file) → tôn trọng `enabled`.
    /// `false` = chưa quyết định → coi như BẬT, kể cả file cũ ghi `enabled:false` do bản ≤ 0.2.73
    /// tự lưu giá trị mặc định (lúc đó chưa có nút trong UI để chọn).
    pub decided: bool,
    /// Tổng Dream RSI cộng dồn (P10) — hiển thị ở Cài đặt, không chứa nội dung gõ.
    pub rsi: RsiTotals,
    /// Từ user hay gõ (VI+EN), sắp count giảm dần.
    pub words: Vec<StyleWord>,
    /// Cặp sai→đúng user đã CHẤP NHẬN sửa (click Apply/Fix-all), count giảm dần.
    pub corrections: Vec<StyleCorrection>,
    /// RSI-5 (M4): cặp `(ngữ cảnh, ứng viên)` đang bị phạt vì từ chối/bỏ qua.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rejections: Vec<StyleRejection>,
    /// Trần tổng bytes user chọn (4096..65536; code cấm vượt 16384).
    pub max_total_bytes: u32,
}

impl Default for StyleProfileSettings {
    fn default() -> Self {
        StyleProfileSettings {
            enabled: true,
            decided: false,
            rsi: RsiTotals::default(),
            words: Vec::new(),
            corrections: Vec::new(),
            rejections: Vec::new(),
            max_total_bytes: STYLE_MAX_TOTAL_BYTES as u32,
        }
    }
}

impl StyleProfileSettings {
    /// Có học không: người dùng đã chọn → theo lựa chọn; chưa chọn → BẬT (mặc định từ 0.2.74).
    pub fn effective_enabled(&self) -> bool {
        !self.decided || self.enabled
    }

    /// Từ/cặp có hợp lệ để lưu? — chặn G8 (đoạn văn), số, dấu câu, điều
    /// khiển, emoji; cho phép chữ cái Unicode + dấu cách (tối đa 4 từ — vòng
    /// 59 đồng bộ `valid_style_text` của core: cụm cá nhân 4 từ học được) + `-`.
    pub fn valid_entry(s: &str) -> bool {
        let n = s.chars().count();
        if !(2..=STYLE_ENTRY_MAX_CHARS).contains(&n) {
            return false;
        }
        if s != s.trim() || s.contains("  ") || s.split_whitespace().count() > 4 {
            return false;
        }
        s.chars()
            .all(|c| c.is_alphabetic() || c == ' ' || c == '-' || c == '\'')
    }

    /// RSI-5: kiểm tra khoá `(ngữ cảnh, ứng viên)` của bảng phạt từ chối (cho phép tiền tố 1..=32).
    pub fn valid_rejection_key(s: &str) -> bool {
        let n = s.chars().count();
        if !(1..=STYLE_ENTRY_MAX_CHARS).contains(&n) {
            return false;
        }
        if s != s.trim() || s.contains("  ") || s.split_whitespace().count() > 4 {
            return false;
        }
        s.chars()
            .all(|c| c.is_alphabetic() || c == ' ' || c == '-' || c == '\'')
    }

    /// Sanitize in-place: bỏ mục không hợp lệ, dedupe (cộng count), sort count
    /// giảm dần, prune cap + bytes cap. Idempotent, không bao giờ fail —
    /// dữ liệu do máy ghi, 1 mục hỏng không được chết cả config.
    pub fn sanitize(&mut self) {
        // Words — chuẩn hoá + lọc khoá ở đây; gộp trùng (cộng count, `idle` lấy lần dùng GẦN nhất),
        // sort count desc, cắt trần, tỉa đuôi count-1 (F-P10-3), chia đôi khi chạm 256 = luật hợp
        // nhất CHUNG với engine trong phiên (RSI-6, `textvn_core::post::style_consolidate`, G22).
        let entries = self.words.iter().filter_map(|w| {
            let key = w.word.trim().to_lowercase();
            Self::valid_entry(&key).then_some((key, w.count, w.idle))
        });
        self.words = textvn_core::post::style_consolidate::consolidate(entries)
            .into_iter()
            .map(|(word, count, idle)| StyleWord { word, count, idle })
            .collect();
        // Corrections — dedupe (from,to) cộng count, sort desc, prune.
        let mut cmap: BTreeMap<(String, String), u32> = BTreeMap::new();
        for c in &self.corrections {
            let (f, t) = (c.from.trim().to_lowercase(), c.to.trim().to_lowercase());
            if f == t || !Self::valid_entry(&f) || !Self::valid_entry(&t) {
                continue;
            }
            let entry = cmap.entry((f, t)).or_insert(0);
            *entry = entry.saturating_add(c.count.max(1));
        }
        let mut cs: Vec<StyleCorrection> = cmap
            .into_iter()
            .map(|((from, to), count)| StyleCorrection { from, to, count })
            .collect();
        cs.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.from.cmp(&b.from)));
        cs.truncate(STYLE_CORRECTION_CAP);
        self.corrections = cs;
        // RSI-5: Rejections — dedupe (context, candidate) lấy max penalty, sort desc, prune.
        if !self.rejections.is_empty() {
            let mut rmap: BTreeMap<(String, String), u16> = BTreeMap::new();
            for r in &self.rejections {
                if r.penalty == 0 {
                    continue;
                }
                let (ctx, cand) = (
                    r.context.trim().to_lowercase(),
                    r.candidate.trim().to_lowercase(),
                );
                if ctx == cand
                    || !Self::valid_rejection_key(&ctx)
                    || !Self::valid_rejection_key(&cand)
                {
                    continue;
                }
                let p = r.penalty.min(STYLE_REJECTION_MAX_PENALTY);
                let slot = rmap.entry((ctx, cand)).or_insert(0);
                *slot = (*slot).max(p);
            }
            let mut rs: Vec<StyleRejection> = rmap
                .into_iter()
                .map(|((context, candidate), penalty)| StyleRejection {
                    context,
                    candidate,
                    penalty,
                })
                .collect();
            rs.sort_by(|a, b| {
                b.penalty
                    .cmp(&a.penalty)
                    .then_with(|| a.context.cmp(&b.context))
                    .then_with(|| a.candidate.cmp(&b.candidate))
            });
            rs.truncate(STYLE_REJECTION_CAP);
            self.rejections = rs;
        }
        // Bytes cap — prune mục count thấp nhất tới khi vừa (trần cứng 16KB).
        let limit = (self.max_total_bytes as usize).min(STYLE_MAX_TOTAL_BYTES);
        while self.total_bytes() > limit {
            let drop_word = self
                .words
                .last()
                .is_some_and(|w| self.corrections.last().is_none_or(|c| c.count <= w.count));
            if drop_word && !self.words.is_empty() {
                self.words.pop();
            } else if !self.corrections.is_empty() {
                self.corrections.pop();
            } else if !self.rejections.is_empty() {
                self.rejections.pop();
            } else {
                break;
            }
        }
    }

    /// Tổng bytes ước lượng của khối (words + corrections + rejections + overhead field).
    pub fn total_bytes(&self) -> usize {
        let words: usize = self.words.iter().map(|w| w.word.len() + 14).sum();
        let corr: usize = self
            .corrections
            .iter()
            .map(|c| c.from.len() + c.to.len() + 26)
            .sum();
        let rejs: usize = self
            .rejections
            .iter()
            .map(|r| r.context.len() + r.candidate.len() + 36)
            .sum();
        words + corr + rejs
    }

    /// RSI-5: gộp các mục phạt từ chối vào hồ sơ cục bộ rồi sanitize/cắt trần.
    pub fn merge_rejections(&mut self, rejections: &[(String, String, u16)]) {
        for (ctx, cand, pen) in rejections {
            if *pen == 0 {
                continue;
            }
            let c = ctx.trim().to_lowercase();
            let w = cand.trim().to_lowercase();
            if c == w || !Self::valid_rejection_key(&c) || !Self::valid_rejection_key(&w) {
                continue;
            }
            let capped = (*pen).min(STYLE_REJECTION_MAX_PENALTY);
            if let Some(existing) = self
                .rejections
                .iter_mut()
                .find(|r| r.context == c && r.candidate == w)
            {
                existing.penalty = existing.penalty.max(capped);
            } else {
                self.rejections.push(StyleRejection {
                    context: c,
                    candidate: w,
                    penalty: capped,
                });
            }
        }
        self.sanitize();
    }

    /// Merge delta học từ engine (đã validate nguồn) + sanitize. Cặp trùng
    /// cộng count; từ mới có count = delta.
    pub fn merge_deltas(&mut self, words: &[(String, u32)], corrections: &[(String, String, u32)]) {
        // RSI-3b: lượng học của lượt này (lần-từ hợp lệ) — đồng hồ của bán rã.
        let learned: u32 = words
            .iter()
            .filter(|(w, n)| Self::valid_entry(w) && *n > 0)
            .fold(0u32, |a, (_, n)| a.saturating_add(*n));
        for e in &mut self.words {
            e.idle = e.idle.saturating_add(learned);
        }
        for (w, n) in words {
            if Self::valid_entry(w) && *n > 0 {
                if let Some(e) = self
                    .words
                    .iter_mut()
                    .find(|e| e.word.eq_ignore_ascii_case(w))
                {
                    e.count = e.count.saturating_add(*n);
                    e.idle = 0;
                } else {
                    self.words.push(StyleWord {
                        word: w.clone(),
                        count: *n,
                        idle: 0,
                    });
                }
            }
        }
        // RSI-3b: mỗi STYLE_IDLE_HALF_LIFE lần-từ không dùng ⇒ count chia đôi (tối thiểu 1 — mục
        // nhỏ rồi sẽ bị trần/lọc one-off của `sanitize` dọn, không xoá thẳng ở đây).
        for e in &mut self.words {
            while e.idle >= STYLE_IDLE_HALF_LIFE {
                e.count = (e.count / 2).max(1);
                e.idle -= STYLE_IDLE_HALF_LIFE;
            }
        }
        for (f, t, n) in corrections {
            if Self::valid_entry(f) && Self::valid_entry(t) && !f.eq_ignore_ascii_case(t) && *n > 0
            {
                if let Some(e) = self
                    .corrections
                    .iter_mut()
                    .find(|e| e.from.eq_ignore_ascii_case(f) && e.to.eq_ignore_ascii_case(t))
                {
                    e.count = e.count.saturating_add(*n);
                } else {
                    self.corrections.push(StyleCorrection {
                        from: f.clone(),
                        to: t.clone(),
                        count: *n,
                    });
                }
            }
        }
        self.sanitize();
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            config_version: 1,
            enabled: true,
            method: Method::Telex,
            diacritic_style: DiacriticStyle::Old,
            free_marking: true,
            auto_restore_english: true,
            auto_capitalize: true,
            macro_trigger: MacroTrigger::Tab,
            allow_macro_when_vi_off: false,
            output_charset: OutputCharset::UnicodePrecomposed,
            macros: Vec::new(),
            emoji: Vec::new(),
            english_words: Vec::new(),
            show_dialog_on_startup: true,
            quick_telex: false,
            suggest: SuggestSettings::default(),
            assist: AssistSettings::default(),
            style_profile: StyleProfileSettings::default(),
            math: textvn_math::MathConfig::default(),
        }
    }
}

/// Lỗi config — message dùng cho `ime_last_error()` chỉ chứa **kind**, không chứa nội dung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// JSON hỏng / sai kiểu trường / giá trị enum không hợp lệ
    Schema,
    /// `config_version` không phải 1 (migration ở slice config đầy đủ)
    Version,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Schema => write!(f, "config: invalid schema"),
            ConfigError::Version => write!(f, "config: unsupported config_version"),
        }
    }
}

/// Probe riêng: `config_version` là trường **bắt buộc** (P0-3 §1).
///
/// Vì sao không kiểm trong `Config` được: struct có `#[serde(default)]` nên serde lấp cả
/// `config_version` bằng `Default::default() = 1` — nghĩa là **mọi** JSON kể cả `{}` hay file
/// không phải config đều "hợp lệ", và `textvn config validate` báo OK nhầm.
#[derive(serde::Deserialize)]
struct VersionProbe {
    config_version: u32,
}

/// Dữ liệu học đã tách từ JSON drain của engine: `(words, corrections)`.
pub type StyleDeltas = (Vec<(String, u32)>, Vec<(String, String, u32)>);

/// Tách JSON `ime_style_profile_drain` (`{"words":[..],"corrections":[..],"rsi":{..}}`).
/// G8: chỉ đọc từ/cặp + count, khối `rsi` bỏ qua. `None` = JSON hỏng.
pub fn parse_style_drain(json: &str) -> Option<StyleDeltas> {
    #[derive(Deserialize)]
    struct Word {
        word: String,
        count: u32,
    }
    #[derive(Deserialize)]
    struct Correction {
        from: String,
        to: String,
        count: u32,
    }
    #[derive(Deserialize)]
    struct Shape {
        #[serde(default)]
        words: Vec<Word>,
        #[serde(default)]
        corrections: Vec<Correction>,
    }
    let shape: Shape = serde_json::from_str(json).ok()?;
    Some((
        shape.words.into_iter().map(|w| (w.word, w.count)).collect(),
        shape
            .corrections
            .into_iter()
            .map(|c| (c.from, c.to, c.count))
            .collect(),
    ))
}

/// Tách khối `rsi_delta` (số đếm Dream RSI **kể từ lần drain trước**) của JSON drain. Thiếu khối
/// hoặc JSON hỏng → số 0 (drain cũ/không có số đo không được làm hỏng việc gộp từ/cặp).
pub fn parse_style_rsi_delta(json: &str) -> RsiTotals {
    #[derive(Deserialize)]
    struct Shape {
        #[serde(default)]
        rsi_delta: RsiTotals,
    }
    serde_json::from_str::<Shape>(json)
        .map(|s| s.rsi_delta)
        .unwrap_or_default()
}

/// RSI-5 Part 2: phần bảng phạt của một drain — MỘT luật áp dụng cho mọi nơi lưu (tray Windows,
/// `merge_style_drain` macOS/Linux, bench) (G22). `full` (`"rejections_full":true`, engine xuất khi bảng
/// đổi) ⇒ THAY danh sách đã lưu — tha thứ/bán rã mới xuống được đĩa, kể cả ảnh rỗng (mọi cặp đã hết
/// phạt). Không có cờ (drain cũ) ⇒ gộp lấy max như trước.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StyleRejectionsDrain {
    pub items: Vec<(String, String, u16)>,
    pub full: bool,
}

impl StyleRejectionsDrain {
    pub fn parse(json: &str) -> Self {
        #[derive(Deserialize)]
        struct Flag {
            #[serde(default)]
            rejections_full: bool,
        }
        StyleRejectionsDrain {
            items: parse_style_rejections(json),
            full: serde_json::from_str::<Flag>(json)
                .map(|f| f.rejections_full)
                .unwrap_or(false),
        }
    }

    /// Có gì để lưu (ảnh đầy đủ rỗng vẫn là thay đổi: xoá hết phạt).
    pub fn has_change(&self) -> bool {
        self.full || !self.items.is_empty()
    }

    pub fn apply(&self, profile: &mut StyleProfileSettings) {
        if self.full {
            profile.rejections.clear();
        }
        if !self.items.is_empty() || self.full {
            profile.merge_rejections(&self.items);
        }
    }
}

/// RSI-5: tách mảng tuỳ chọn `"rejections"` từ JSON drain (`[{"context":..,"candidate":..,"penalty":N}]`).
/// Trả mảng rỗng nếu thiếu hoặc JSON hỏng.
pub fn parse_style_rejections(json: &str) -> Vec<(String, String, u16)> {
    #[derive(Deserialize)]
    struct Rej {
        context: String,
        candidate: String,
        penalty: u16,
    }
    #[derive(Deserialize)]
    struct Shape {
        #[serde(default)]
        rejections: Vec<Rej>,
    }
    serde_json::from_str::<Shape>(json)
        .map(|s| {
            s.rejections
                .into_iter()
                .map(|r| (r.context, r.candidate, r.penalty))
                .collect()
        })
        .unwrap_or_default()
}

/// Gộp drain vào tài liệu `config.json`, giữ nguyên mọi khoá khác — đường lưu của macOS/
/// Linux (không có tray; Windows gộp ở tray). `None` = không có gì để ghi: config hỏng,
/// người dùng đã tắt tự học, hoặc drain rỗng.
pub fn merge_style_drain(config_json: &str, drain_json: &str) -> Option<String> {
    let mut profile = crate::policy::effective_config(Some(config_json))
        .ok()?
        .style_profile;
    if !profile.effective_enabled() {
        return None;
    }
    let (words, corrections) = parse_style_drain(drain_json)?;
    let rejections = StyleRejectionsDrain::parse(drain_json);
    let rsi = parse_style_rsi_delta(drain_json);
    if words.is_empty() && corrections.is_empty() && !rejections.has_change() && rsi.is_zero() {
        return None;
    }
    profile.merge_deltas(&words, &corrections);
    rejections.apply(&mut profile);
    profile.rsi.add(&rsi);
    let mut doc: serde_json::Value = serde_json::from_str(config_json).ok()?;
    doc.as_object_mut()?
        .insert("style_profile".into(), serde_json::to_value(&profile).ok()?);
    serde_json::to_string_pretty(&doc).ok()
}

/// Parse + validate (P0-3 §1.1). Không OK → engine chạy default + `IME_ERR_CONFIG` (P0-2 §5).
///
/// Quy tắc: `config_version` **phải có** và phải bằng 1; các trường còn lại thì tuỳ chọn
/// (nhận giá trị mặc định) — khoá ngoài schema bị serde bỏ qua (P0-3 §1.1 ghi rõ).
/// E114 — đường dẫn tệp của TextVN per-OS (P0-3 §1): MỘT nguồn cho CLI (`config init`, doctor), adapter Rust
/// (Wayland WL-1) — khớp `lc_textvn_file_path` của adapter C Linux (IBus/Fcitx5).
/// Windows `%APPDATA%\TextVN\<name>` · macOS `~/Library/Application Support/TextVN/<name>` · Linux/BSD
/// `$XDG_CONFIG_HOME/TextVN/<name>` khi biến là đường dẫn TUYỆT ĐỐI, không thì `~/.config/TextVN/<name>`.
#[must_use]
pub fn textvn_file_path(name: &str) -> Option<std::path::PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|p| std::path::PathBuf::from(p).join("TextVN").join(name))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|h| {
            std::path::PathBuf::from(h)
                .join("Library/Application Support/TextVN")
                .join(name)
        })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        linux_file_path(
            std::env::var_os("XDG_CONFIG_HOME").as_deref(),
            std::env::var_os("HOME").as_deref(),
            name,
        )
    }
}

/// `config.json` per-OS — xem [`textvn_file_path`].
#[must_use]
pub fn config_path() -> Option<std::path::PathBuf> {
    textvn_file_path("config.json")
}

/// Luật Linux/BSD thuần (test được trên mọi OS): XDG tuyệt đối thắng, rỗng/tương đối bỏ qua; thiếu HOME ⇒ `None`.
#[must_use]
pub fn linux_file_path(
    xdg_config_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
    name: &str,
) -> Option<std::path::PathBuf> {
    if let Some(x) = xdg_config_home {
        let p = std::path::Path::new(x);
        // Như bản C: chỉ chấp nhận XDG bắt đầu bằng '/' (POSIX tuyệt đối) — không phụ thuộc OS đang chạy test.
        if x.to_string_lossy().starts_with('/') {
            return Some(p.join("TextVN").join(name));
        }
    }
    let h = home.filter(|h| !h.is_empty())?;
    Some(std::path::Path::new(h).join(".config/TextVN").join(name))
}

pub fn parse_config(json: &str) -> Result<Config, ConfigError> {
    let probe: VersionProbe = serde_json::from_str(json).map_err(|_| ConfigError::Schema)?;
    if probe.config_version != 1 {
        return Err(ConfigError::Version);
    }
    let mut cfg: Config = serde_json::from_str(json).map_err(|_| ConfigError::Schema)?;
    cfg.validate_assist()?;
    cfg.validate_math()?;
    // USP (P7): prune im lặng — dữ liệu do máy ghi, mục hỏng không được chết
    // cả config (fail-open về default mất macros/english_words đang chạy).
    // Skip khi rỗng (99% config) — parse_config nằm đường hot baseline.
    if !cfg.style_profile.words.is_empty()
        || !cfg.style_profile.corrections.is_empty()
        || !cfg.style_profile.rejections.is_empty()
    {
        cfg.style_profile.sanitize();
    }
    Ok(cfg)
}

impl Config {
    /// Ràng buộc của khối `assist` mà serde **không** diễn đạt được (P4-0 §7).
    ///
    /// Vì sao kiểm ở đây chứ không "kệ, adapter tự bỏ qua": schema JSON hứa
    /// `enum` cho `trigger_keys`, nếu parser tha giá trị lạ thì editor báo đỏ
    /// trong khi chạy vẫn nhận — hai nguồn sự thật lệch nhau.
    ///
    /// Lỗi trả về **chỉ là kind**, không chứa nội dung config (S2).
    pub fn validate_assist(&self) -> Result<(), ConfigError> {
        let a = &self.assist;
        // Câu rỗng không kiểm tra được gì; 0 là cấu hình sai rõ ràng.
        if a.max_sentence_chars == 0 {
            return Err(ConfigError::Schema);
        }
        // Danh sách rỗng = không có điểm kiểm tra nào → `mode` khác off là vô nghĩa.
        if a.trigger_keys.is_empty() {
            return Err(ConfigError::Schema);
        }
        if a.trigger_keys
            .iter()
            .any(|key| !ASSIST_TRIGGER_KEYS.contains(&key.as_str()))
        {
            return Err(ConfigError::Schema);
        }
        if a.per_app.keys().any(|app| app.trim().is_empty()) {
            return Err(ConfigError::Schema);
        }
        Ok(())
    }

    /// Ràng buộc khối `math` (P11): leader 1 ký tự ASCII in được, timeout
    /// trong dải, hotkey không đè phím bảo vệ, trigger tùy chỉnh hợp lệ.
    /// Lỗi trả về chỉ là kind (S2 — không nội dung config).
    pub fn validate_math(&self) -> Result<(), ConfigError> {
        if self.math.validate().is_err() {
            return Err(ConfigError::Schema);
        }
        Ok(())
    }
}

/// JSON của config mặc định — dùng cho khởi tạo engine / `config init` (sau).
pub fn default_json() -> String {
    serde_json::to_string(&Config::default()).unwrap_or_else(|_| "{}".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn math_section_defaults_backward_compatible() {
        // Config cũ KHÔNG có section math → parse được, math tắt (hành vi cũ).
        let cfg = parse_config(r#"{"config_version":1}"#).unwrap();
        assert!(!cfg.math.enabled);
        assert_eq!(cfg.math.leader_key, '`');
    }

    #[test]
    fn math_section_parses_and_validates() {
        let cfg = parse_config(
            r#"{"config_version":1,"math":{"enabled":true,"leader_key":"\\","output_mode":"Latex"}}"#,
        )
        .unwrap();
        assert!(cfg.math.enabled);
        assert_eq!(cfg.math.leader_key, '\\');
        assert_eq!(cfg.math.output_mode, textvn_math::MathOutputMode::Latex);
    }

    #[test]
    fn math_section_rejects_bad_leader() {
        // leader 2 byte (é) → Schema lỗi
        assert!(parse_config(r#"{"config_version":1,"math":{"leader_key":"é"}}"#).is_err());
        // timeout ngoài dải → Schema lỗi
        assert!(parse_config(r#"{"config_version":1,"math":{"chord_timeout_ms":10}}"#).is_err());
        // hotkey đè Ctrl+V bảo vệ → Schema lỗi
        assert!(parse_config(
            r#"{"config_version":1,"math":{"hotkeys":[{"combo":"Ctrl+V","action":"smart_paste"}]}}"#
        )
        .is_err());
    }

    /// Ví dụ đầy đủ P0-3 §1.2 — chứa hotkeys/macros/emoji/… (chưa định nghĩa vẫn phải parse được).
    const FULL_EXAMPLE: &str = r#"{
      "config_version": 1,
      "enabled": true,
      "method": "telex",
      "diacritic_style": "old",
      "free_marking": true,
      "auto_restore_english": true,
      "auto_capitalize": true,
      "macro_trigger": "tab",
      "allow_macro_when_vi_off": false,
      "output_charset": "unicode_precomposed",
      "hotkeys": { "toggle_vi_en": "Ctrl+Shift+Space", "toggle_method": "Ctrl+Shift+K",
                   "restore_last": "Escape", "open_settings": "Ctrl+Shift+O" },
      "macros": [ { "trigger": "cty", "expand": "Công ty TNHH", "when": "always" } ],
      "emoji":  [ { "trigger": ":smile", "glyph": "😊" } ],
      "ignore_apps": [ { "match": "exe", "value": "code.exe", "mode": "disable_vi" } ],
      "app_overrides": { "chrome.exe": { "method": "telex" } },
      "secure_fields": "always_pass",
      "diagnostics": { "log_level": "warn", "export_repro": false },
      "updates": { "channel": "stable", "auto": true },
      "suggest": { "enabled": false, "provider": "local_ngram", "ollama": null }
    }"#;

    #[test]
    fn full_example_parses() {
        let cfg = parse_config(FULL_EXAMPLE).expect("example P0-3 §1.2 phải parse được");
        assert_eq!(cfg.method, Method::Telex);
        assert_eq!(cfg.diacritic_style, DiacriticStyle::Old);
        assert_eq!(cfg.config_version, 1);
        // macros[] / emoji[] (P0-3 §1.1)
        assert_eq!(cfg.macros.len(), 1);
        assert_eq!(cfg.macros[0].trigger, "cty");
        assert_eq!(cfg.macros[0].expand, "Công ty TNHH");
        assert_eq!(cfg.macros[0].when, MacroWhen::Always);
        assert_eq!(cfg.emoji.len(), 1);
        assert_eq!(cfg.emoji[0].trigger, ":smile");
        assert_eq!(cfg.emoji[0].glyph, "😊");
    }

    /// E108 (SF-10 mục 5): `per_app` một luật cho 3 OS — không phân biệt hoa/thường ở CẢ khoá
    /// lẫn app id (Windows exe, macOS bundle id, Fcitx5 program), khoá `true`/thiếu ⇒ không tắt,
    /// trùng khoá khác chữ ⇒ có `false` là tắt; đọc lỏng từ JSON (đủ config hoặc chỉ khối assist).
    #[test]
    fn e108_per_app_case_insensitive_both_sides_and_lenient_json() {
        let cfg = parse_config(
            r#"{"config_version":1,"assist":{"per_app":{"Code.exe":false,"com.apple.Safari":false,"notepad.exe":true}}}"#,
        )
        .unwrap();
        let a = &cfg.assist;
        // Trước E108: khoá "Code.exe" không bao giờ khớp vì chỉ app_id bị hạ chữ.
        for id in ["code.exe", "Code.exe", "CODE.EXE", " code.exe "] {
            assert!(a.is_app_disabled(id), "{id}");
        }
        // macOS bundle id: trước E108 Swift so nguyên chữ.
        assert!(a.is_app_disabled("com.apple.safari"));
        assert!(a.is_app_disabled("com.apple.Safari"));
        assert!(!a.is_app_disabled("notepad.exe"), "true = không tắt");
        assert!(!a.is_app_disabled("winword.exe"), "thiếu = không tắt");
        assert!(!a.is_app_disabled(""), "app id rỗng (IBus) = không tắt");
        let mut dup = AssistSettings::default();
        dup.per_app.insert("App".into(), true);
        dup.per_app.insert("app".into(), false);
        assert!(dup.is_app_disabled("APP"), "có khoá false ⇒ tắt");

        let lenient =
            AssistSettings::per_app_from_json(br#"{"assist":{"per_app":{"Kitty":false,"x":1}}}"#)
                .unwrap();
        assert!(lenient.is_app_disabled("kitty"));
        assert!(
            !lenient.is_app_disabled("x"),
            "giá trị không phải bool bị bỏ qua"
        );
        assert!(
            AssistSettings::per_app_from_json(br#"{"config_version":1}"#)
                .unwrap()
                .per_app
                .is_empty()
        );
        assert!(AssistSettings::per_app_from_json(b"{not json").is_err());
    }

    /// `suggest.enabled` (0.2.33): thiếu khoá = tắt; `true` bật; khoá lạ trong
    /// `suggest` (`provider`, `ollama` — spec P0-3) bị bỏ qua, không lỗi schema.
    #[test]
    fn suggest_defaults_off_and_parses_enabled() {
        let cfg = parse_config(r#"{"config_version":1}"#).unwrap();
        assert!(!cfg.suggest.enabled, "thiếu khoá suggest = tắt");
        let cfg = parse_config(
            r#"{"config_version":1,"suggest":{"enabled":true,"provider":"local_ngram"}}"#,
        )
        .unwrap();
        assert!(cfg.suggest.enabled, "enabled=true phải bật, khoá lạ bỏ qua");
        assert!(!Config::default().suggest.enabled);
    }

    /// `assist` (P4-0 §7): mặc định sau cài = Chỉ gợi ý (highlight, vòng 26),
    /// auto_fix tắt — khớp schema + Swift + Linux memset.
    #[test]
    fn assist_defaults_match_p4_0_section_7() {
        let cfg = parse_config(r#"{"config_version":1}"#).unwrap();
        let a = &cfg.assist;
        assert_eq!(a, &Config::default().assist);
        // Vòng 26: mặc định BẬT ở chế độ Chỉ gợi ý (không tự sửa).
        assert_eq!(a.mode, AssistMode::Highlight);
        assert_eq!(a.auto_fix, AssistAutoFix::Off);
        assert_eq!(a.language, AssistLanguage::Vi);
        assert_eq!(a.trigger_keys, vec!["space", ",", "."]);
        assert!(a.display.show_on_sentence_end);
        assert_eq!(a.display.idle_ms, 1_000);
        assert!(!a.display.show_on_comma);
        assert_eq!(a.max_sentence_chars, 500);
        assert!(a.per_app.is_empty());
        // Vòng 26: mặc định BẬT ở chế độ Chỉ gợi ý (auto_fix vẫn tắt —
        // không bao giờ tự sửa nếu người dùng không bật thêm).
        assert!(a.is_on(), "mặc định là highlight (vòng 26)");
        assert_eq!(a.auto_fix, AssistAutoFix::Off, "tự sửa vẫn tắt mặc định");
        assert!(!a.is_app_disabled("notepad"), "thiếu khoá = dùng chung");
    }

    /// Khối `assist` đầy đủ đúng ví dụ P4-0 §7 phải parse được, kể cả `per_app`.
    #[test]
    fn assist_full_block_parses() {
        let cfg = parse_config(
            r#"{"config_version":1,"assist":{
                "mode":"highlight",
                "auto_fix":"safe",
                "language":"vi",
                "trigger_keys":["space",",",".","!","?",";",":"],
                "display":{"show_on_sentence_end":false,"idle_ms":1200,"show_on_comma":true},
                "max_sentence_chars":300,
                "per_app":{"notepad":true,"code.exe":false}
            }}"#,
        )
        .unwrap();
        let a = &cfg.assist;
        assert_eq!(a.mode, AssistMode::Highlight);
        assert!(a.is_on());
        assert_eq!(a.auto_fix, AssistAutoFix::Safe);
        assert_eq!(a.language, AssistLanguage::Vi);
        assert_eq!(a.trigger_keys.len(), 7);
        assert!(!a.display.show_on_sentence_end);
        assert_eq!(a.display.idle_ms, 1200);
        assert!(a.display.show_on_comma);
        assert_eq!(a.max_sentence_chars, 300);
        assert_eq!(a.per_app.get("code.exe"), Some(&false));
        // `per_app` so khớp không phân biệt hoa thường (app_id luôn lowercase).
        assert!(a.is_app_disabled("Code.EXE"));
        assert!(!a.is_app_disabled("notepad"));
        // `autocorrect` cũng là giá trị hợp lệ.
        let cfg = parse_config(r#"{"config_version":1,"assist":{"mode":"autocorrect"}}"#).unwrap();
        assert_eq!(cfg.assist.mode, AssistMode::Autocorrect);
    }

    /// Giá trị `assist.*` sai → `Schema` (không đoán, không âm thầm sửa).
    #[test]
    fn invalid_assist_values_are_schema_errors() {
        for bad in [
            r#"{"config_version":1,"assist":{"mode":"fix_everything"}}"#,
            r#"{"config_version":1,"assist":{"auto_fix":"aggressive"}}"#,
            r#"{"config_version":1,"assist":{"language":"fr"}}"#,
            r#"{"config_version":1,"assist":{"mode":"highlight","trigger_keys":["enter"]}}"#,
            r#"{"config_version":1,"assist":{"mode":"highlight","trigger_keys":[]}}"#,
            r#"{"config_version":1,"assist":{"max_sentence_chars":0}}"#,
            r#"{"config_version":1,"assist":{"per_app":{"":true}}}"#,
            r#"{"config_version":1,"assist":{"display":{"idle_ms":"soon"}}}"#,
        ] {
            assert_eq!(parse_config(bad), Err(ConfigError::Schema), "`{bad}`");
        }
    }

    /// `default_json()` đi vòng parse → `Config` giữ nguyên (config mẫu ghi ra đĩa
    /// phải đọc lại được, kể cả khối `assist` mới).
    #[test]
    fn default_json_round_trips_with_assist() {
        let cfg = parse_config(&default_json()).unwrap();
        assert_eq!(cfg, Config::default());
        let value: serde_json::Value = serde_json::from_str(&default_json()).unwrap();
        assert_eq!(value["assist"]["mode"], "highlight");
        assert_eq!(value["assist"]["display"]["idle_ms"], 1_000);
        assert_eq!(value["assist"]["trigger_keys"][0], "space");
    }

    #[test]
    fn macro_when_vi_on_and_default() {
        let cfg = parse_config(
            r#"{"config_version":1,"macros":[{"trigger":"vn","expand":"Việt Nam","when":"vi_on"},
                          {"trigger":"cty","expand":"Công ty"}]}"#,
        )
        .unwrap();
        assert_eq!(cfg.macros[0].when, MacroWhen::ViOn);
        assert_eq!(cfg.macros[1].when, MacroWhen::Always); // mặc định
    }

    #[test]
    fn invalid_macro_when_is_schema_error() {
        assert_eq!(
            parse_config(
                r#"{"config_version":1,"macros":[{"trigger":"x","expand":"y","when":"sometimes"}]}"#
            ),
            Err(ConfigError::Schema)
        );
        assert_eq!(
            parse_config(r#"{"config_version":1,"macros":[{"trigger":"x"}]}"#),
            Err(ConfigError::Schema)
        );
    }

    #[test]
    fn defaults_match_p0_3_table() {
        // Config rỗng vẫn phải khai báo `config_version` (bắt buộc theo P0-3 §1) —
        // mọi trường khác mới lấy mặc định.
        let cfg = parse_config(r#"{"config_version":1}"#).unwrap();
        assert_eq!(cfg, Config::default());
        assert!(cfg.enabled && cfg.free_marking && cfg.auto_restore_english && cfg.auto_capitalize);
        assert!(!cfg.allow_macro_when_vi_off);
    }

    #[test]
    fn thieu_config_version_la_loi_schema() {
        // Lỗ hổng thật đã gặp: `#[serde(default)]` lấp cả `config_version` → mọi JSON
        // (kể cả file không phải config) từng bị coi là hợp lệ.
        for bad in [
            "{}",
            r#"{"method":"telex"}"#,
            r#"{"schema":"textvn-bench.v1","measurements":[]}"#,
            r#"{"appdb_version":1,"entries":[]}"#,
            "[]",
            "null",
            "42",
        ] {
            assert_eq!(
                parse_config(bad),
                Err(ConfigError::Schema),
                "`{bad}` phải bị từ chối"
            );
        }
    }

    #[test]
    fn json_khong_phai_config_bi_bat() {
        // Bằng chứng thực tế: file baseline perf trong repo từng validate "OK" — giờ phải lỗi.
        let bench_like = r#"{"schema":"textvn-bench.v1","platform":"win","measurements":[]}"#;
        assert_eq!(parse_config(bench_like), Err(ConfigError::Schema));
    }

    #[test]
    fn invalid_method_is_schema_error() {
        assert_eq!(
            parse_config(r#"{"config_version":1,"method":"dvorak"}"#),
            Err(ConfigError::Schema)
        );
        assert_eq!(parse_config("{oops"), Err(ConfigError::Schema));
    }

    #[test]
    fn wrong_version_rejected() {
        assert_eq!(
            parse_config(r#"{"config_version":2}"#),
            Err(ConfigError::Version)
        );
        assert_eq!(
            parse_config(r#"{"config_version":0}"#),
            Err(ConfigError::Version)
        );
    }

    #[test]
    fn error_messages_contain_no_config_content() {
        assert_eq!(ConfigError::Schema.to_string(), "config: invalid schema");
        assert_eq!(
            ConfigError::Version.to_string(),
            "config: unsupported config_version"
        );
    }

    /// Schema `schemas/config.v1.schema.json` phải khớp **code** — nếu không, editor
    /// gạch đỏ chỗ user vẫn gõ được (parser thiếu) hoặc ngược lại.
    ///
    /// Không thêm crate `jsonschema` (nặng) chỉ để kiểm: các điểm dễ lệch nhất là
    /// (1) tên trường, (2) enum, (3) trường bắt buộc — 3 thứ này kiểm tay được chính xác.
    const SCHEMA: &str = include_str!("../../schemas/config.v1.schema.json");

    fn schema_props() -> serde_json::Value {
        let v: serde_json::Value =
            serde_json::from_str(SCHEMA).expect("schema phải là JSON hợp lệ");
        v["properties"].clone()
    }

    #[test]
    fn schema_va_code_co_cung_bo_truong() {
        // 1) Mọi trường serde biết đều có trong schema (thiếu → user không được gạch đỏ).
        let cfg_json: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&Config::default()).unwrap()).unwrap();
        let props = schema_props();
        for (key, _) in cfg_json.as_object().expect("config serialize ra object") {
            assert!(
                props.get(key).is_some(),
                "trường `{key}` có trong code nhưng THIẾU trong schemas/config.v1.schema.json"
            );
        }
        // 2) Mọi trường trong schema đều được parser biết (thừa → schema hứa hão).
        //    `config_version` là ngoại lệ duy nhất: nó là probe bắt buộc, không nằm trong
        //    `Config` (xem `VersionProbe`).
        let allowed_unknown = [
            // Trường UI chấp nhận khi parse (P0-3 §1.1: serde bỏ unknown) — schema ghi
            // để người dùng biết chúng tồn tại, engine chưa dùng.
            "config_version",
            "hotkeys",
            "ignore_apps",
            "app_overrides",
            "secure_fields",
            "diagnostics",
            "updates",
            "suggest",
        ];
        for (key, _) in props.as_object().expect("properties là object") {
            let known = cfg_json.get(key).is_some() || allowed_unknown.contains(&key.as_str());
            assert!(
                known,
                "trường `{key}` có trong schema nhưng parser không biết và cũng không thuộc nhóm 'chấp nhận khi parse'"
            );
        }
    }

    #[test]
    fn schema_enum_khop_ham_as_str() {
        let props = schema_props();
        let enum_of = |field: &str| -> Vec<String> {
            props[field]["enum"]
                .as_array()
                .unwrap_or_else(|| panic!("`{field}` phải có enum"))
                .iter()
                .map(|v| v.as_str().unwrap_or_default().to_string())
                .collect()
        };
        assert_eq!(
            enum_of("method"),
            vec!["telex", "vni", "viqr", "simple_telex"]
        );
        for m in [
            Method::Telex,
            Method::Vni,
            Method::Viqr,
            Method::SimpleTelex,
        ] {
            assert!(enum_of("method").contains(&m.as_str().to_string()));
        }
        assert_eq!(enum_of("diacritic_style"), vec!["new", "old"]);
        assert_eq!(enum_of("macro_trigger"), vec!["tab", "space"]);
        assert_eq!(
            enum_of("output_charset"),
            vec![
                "unicode_precomposed",
                "unicode_decomposed",
                "tcvn3",
                "vni_windows"
            ]
        );
    }

    /// Khối `assist` trong schema phải khớp **code**: đủ trường, đúng enum, đúng
    /// mặc định (P4-0 §7) — nếu lệch, editor báo đỏ chỗ user vẫn gõ được.
    #[test]
    fn schema_khop_khoi_assist() {
        let props = schema_props();
        let assist = &props["assist"];
        let aprops = assist["properties"]
            .as_object()
            .expect("assist.properties phải là object");
        let code =
            serde_json::to_value(AssistSettings::default()).expect("assist serialize ra object");
        for key in code.as_object().expect("object").keys() {
            assert!(
                aprops.contains_key(key),
                "trường `assist.{key}` có trong code nhưng thiếu trong schema"
            );
        }

        let enum_of = |value: &serde_json::Value| -> Vec<String> {
            value
                .as_array()
                .unwrap_or_else(|| panic!("phải là array: {value}"))
                .iter()
                .map(|v| v.as_str().unwrap_or_default().to_string())
                .collect()
        };
        assert_eq!(
            enum_of(&aprops["mode"]["enum"]),
            vec!["off", "highlight", "autocorrect"]
        );
        assert_eq!(enum_of(&aprops["auto_fix"]["enum"]), vec!["off", "safe"]);
        assert_eq!(
            enum_of(&aprops["language"]["enum"]),
            vec!["vi", "en", "auto"]
        );
        assert_eq!(
            enum_of(&aprops["trigger_keys"]["items"]["enum"]),
            ASSIST_TRIGGER_KEYS
                .iter()
                .map(|s| (*s).to_string())
                .collect::<Vec<_>>()
        );

        // Mặc định: code và schema phải trùng (kể cả mặc định lồng trong object).
        assert_eq!(aprops["mode"]["default"], "highlight");
        assert_eq!(aprops["auto_fix"]["default"], "off");
        assert_eq!(aprops["language"]["default"], "vi");
        assert_eq!(aprops["max_sentence_chars"]["default"], 500);
        assert_eq!(aprops["trigger_keys"]["default"][0], "space");
        assert_eq!(
            aprops["trigger_keys"]["default"].as_array().map(Vec::len),
            Some(3)
        );
        let d = &aprops["display"]["properties"];
        let dflt = &aprops["display"]["default"];
        assert_eq!(
            d["show_on_sentence_end"]["default"],
            dflt["show_on_sentence_end"]
        );
        assert_eq!(d["idle_ms"]["default"], dflt["idle_ms"]);
        assert_eq!(d["show_on_comma"]["default"], dflt["show_on_comma"]);
        assert_eq!(dflt["show_on_sentence_end"], true);
        assert_eq!(dflt["idle_ms"], 1_000);
        assert_eq!(dflt["show_on_comma"], false);
        assert_eq!(aprops["per_app"]["default"], serde_json::json!({}));
    }

    #[test]
    fn schema_yeu_cau_config_version_dung_nhu_parser() {
        let v: serde_json::Value = serde_json::from_str(SCHEMA).unwrap();
        let required: Vec<&str> = v["required"]
            .as_array()
            .expect("required phải là array")
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect();
        assert_eq!(required, vec!["config_version"]);
        // và parser thực sự từ chối khi thiếu
        assert_eq!(parse_config("{}"), Err(ConfigError::Schema));
    }

    #[test]
    fn schema_ghi_dung_mac_dinh_cua_code() {
        let props = schema_props();
        let cfg = Config::default();
        let j = serde_json::to_value(&cfg).unwrap();
        for (key, expected) in [
            ("enabled", cfg.enabled),
            ("free_marking", cfg.free_marking),
            ("auto_restore_english", cfg.auto_restore_english),
            ("auto_capitalize", cfg.auto_capitalize),
            ("allow_macro_when_vi_off", cfg.allow_macro_when_vi_off),
        ] {
            let from_schema = props[key]["default"]
                .as_bool()
                .expect("default phải là bool");
            assert_eq!(
                from_schema, expected,
                "mặc định `{key}` lệch giữa schema và code"
            );
            assert_eq!(j[key], serde_json::Value::Bool(expected));
        }
        for (key, code) in [
            ("method", cfg.method.as_str()),
            (
                "macro_trigger",
                match cfg.macro_trigger {
                    MacroTrigger::Tab => "tab",
                    MacroTrigger::Space => "space",
                },
            ),
        ] {
            let d = props[key]["default"]
                .as_str()
                .expect("default phải là chuỗi");
            let c = match code {
                "simple_telex" => "telex",
                other => other,
            };
            assert_eq!(d, c, "mặc định `{key}` lệch giữa schema và code");
        }
    }

    #[test]
    fn rsi5_style_rejections_sanitize_merge_drain_and_schema() {
        // 1) Schema có đủ style_profile.properties.rejections khớp hằng số config.
        let props = schema_props();
        let r_schema = &props["style_profile"]["properties"]["rejections"];
        assert_eq!(r_schema["type"], "array");
        assert_eq!(r_schema["maxItems"], STYLE_REJECTION_CAP as u64);
        assert_eq!(
            r_schema["items"]["properties"]["penalty"]["maximum"],
            STYLE_REJECTION_MAX_PENALTY as u64
        );

        // 2) Rỗng thì skip_serializing_if bỏ khoá rejections khỏi JSON.
        let empty = Config::default();
        let empty_json = serde_json::to_string(&empty.style_profile).unwrap();
        assert!(!empty_json.contains("rejections"));

        // 3) parse_config lọc mục vi phạm G8 (số, điều khiển, context==candidate, penalty=0) + clamp/dedupe/cap.
        let raw = r#"{
            "config_version": 1,
            "style_profile": {
                "enabled": true,
                "rejections": [
                    {"context": " Ph ", "candidate": "Phát triển", "penalty": 99},
                    {"context": "ph", "candidate": "phát triển", "penalty": 2},
                    {"context": "pass1", "candidate": "secret", "penalty": 5},
                    {"context": "ab\ncd", "candidate": "ef", "penalty": 5},
                    {"context": "same", "candidate": "same", "penalty": 5},
                    {"context": "re", "candidate": "release", "penalty": 0}
                ]
            }
        }"#;
        let cfg = parse_config(raw).unwrap();
        assert_eq!(
            cfg.style_profile.rejections,
            vec![StyleRejection {
                context: "ph".into(),
                candidate: "phát triển".into(),
                penalty: STYLE_REJECTION_MAX_PENALTY,
            }]
        );

        // 4) parse_style_rejections + merge_style_drain vòng khép kín + trần 64 mục.
        let drain = r#"{"words":[],"corrections":[],"rejections":[{"context":"rele","candidate":"release","penalty":5}]}"#;
        assert_eq!(
            parse_style_rejections(drain),
            vec![("rele".into(), "release".into(), 5)]
        );
        let merged = merge_style_drain(r#"{"config_version":1}"#, drain).unwrap();
        let parsed = parse_config(&merged).unwrap();
        assert_eq!(parsed.style_profile.rejections.len(), 1);
        assert_eq!(parsed.style_profile.rejections[0].context, "rele");

        let mut sp = StyleProfileSettings::default();
        let many: Vec<(String, String, u16)> = (0..(STYLE_REJECTION_CAP + 8))
            .map(|i| {
                let c1 = (b'a' + (i / 26) as u8) as char;
                let c2 = (b'a' + (i % 26) as u8) as char;
                (format!("ct{c1}{c2}"), format!("ca{c1}{c2}"), 5)
            })
            .collect();
        sp.merge_rejections(&many);
        assert_eq!(sp.rejections.len(), STYLE_REJECTION_CAP);
    }
}
