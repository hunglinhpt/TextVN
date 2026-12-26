// SPDX-License-Identifier: GPL-3.0-or-later
//! `config.json` / `state.json` dạng tài liệu JSON **giữ nguyên** — cho bảng cài đặt.
//!
//! Vì sao không ghi thẳng struct [`Config`]: serde bỏ các khoá chưa định nghĩa
//! (`hotkeys`, `ignore_apps`, … — P0-3 §1.1), nên mỗi lần bấm một checkbox sẽ âm thầm xoá
//! phần người dùng tự thêm. Ở đây mọi thay đổi là **vá một khoá** trên JSON đã đọc:
//! khoá lạ, `macros[]`, `emoji[]`, `english_words[]` đi qua nguyên vẹn.
//!
//! Mọi lần ghi đều nguyên tử (file tạm cùng thư mục → fsync → rename): IME đọc lại file
//! theo mtime ở mỗi phím, đọc trúng file đang ghi dở sẽ mất cấu hình.
//!
//! File hỏng (không phải JSON object / sai schema) không bị ghi đè mất: lần lưu đầu tiên
//! đổi tên nó thành `<tên>.bak` trước.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::macro_text::{self, MacroLineError};
use crate::{parse_config, Config, MacroEntry};

/// Giới hạn kích thước file đọc vào (config thật chỉ vài KB).
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocKind {
    /// `config.json` — khoá thiếu lấy mặc định của schema; mỗi lần sửa phải còn hợp lệ.
    Config,
    /// `state.json` — trạng thái bật/tắt (`global_enabled`, `apps{}`), không có schema.
    State,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocError {
    /// Không đọc/ghi được file.
    Io,
    /// Khoá không thuộc schema / sai kiểu so với mặc định.
    UnknownKey,
    /// Giá trị làm config không còn hợp lệ (enum sai, …).
    BadValue,
}

#[derive(Debug, Clone)]
pub struct SettingsDoc {
    kind: DocKind,
    map: Map<String, Value>,
    /// File có tồn tại nhưng nội dung không thành tài liệu hợp lệ.
    corrupt: bool,
    /// E230: file có tồn tại nhưng OS chưa cho đọc (phần mềm khác đang giữ) ⇒ không biết nội dung, cấm ghi đè.
    unreadable: bool,
}

fn defaults() -> Map<String, Value> {
    match serde_json::to_value(Config::default()) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

/// Kiểu leaf của schema: bool↔bool, chuỗi↔chuỗi, số↔số, mảng↔mảng. Giá trị khác
/// kiểu mặc định (vd `set_bool` cho leaf số) phải bị từ chối — cùng ràng buộc bản cũ.
fn same_kind(default: &Value, value: &Value) -> bool {
    matches!(
        (default, value),
        (Value::Bool(_), Value::Bool(_))
            | (Value::String(_), Value::String(_))
            | (Value::Number(_), Value::Number(_))
            | (Value::Array(_), Value::Array(_))
    )
}

/// Trị mặc định của schema tại đường lồng dấu chấm (`assist.display.idle_ms`).
/// `Some` chỉ khi **mọi** thành phần xuất hiện trong cây `Config::default()` —
/// khoá lạ ở bất kỳ cấp nào → `None` (giữ phía an toàn, không nới lỏng).
fn default_at(segs: &[&str]) -> Option<Value> {
    let mut cur = Value::Object(defaults());
    for seg in segs {
        cur = cur.get(seg)?.clone();
    }
    Some(cur)
}

/// Đi xuống `current` theo `segs` với `default` là nhánh mặc định tương ứng cùng cấp:
/// chỗ file đã có → dùng giá trị file (kể cả leaf); chỗ file thiếu → **toàn bộ phần
/// còn lại** của đường lấy từ cây mặc định của schema. `default` luôn là nhánh đúng
/// cấp (được chọn qua `default_at`), nhưng vẫn trả an toàn nếu trái ngẫu nhiên.
fn lookup_nested(current: &Value, default: &Value, segs: &[&str]) -> Option<Value> {
    let (&first, rest) = segs.split_first()?;
    let sub = default.get(first)?;
    match current.get(first) {
        Some(v) if rest.is_empty() => Some(v.clone()),
        Some(v) => lookup_nested(v, sub, rest),
        None if rest.is_empty() => Some(sub.clone()),
        // Trong file không có đoạn này → phần còn lại lấy trọn từ nhánh mặc định.
        None => {
            let mut cur = sub;
            for seg in rest {
                cur = cur.get(seg)?;
            }
            Some(cur.clone())
        }
    }
}

/// Ghi `value` vào đúng vị trí `segs` của `map`; object trung gian thiếu thì tạo mới,
/// có nhưng sai loại (file hỏng) thì thay — cả thay đổi được `parse_config` kiểm lại
/// trước khi công bố nên file hợp lệ chỉ ghi hợp lệ. Khoá khác **không** bị đụng tới.
fn insert_nested(map: &mut Map<String, Value>, segs: &[&str], value: Value) {
    let (first, rest) = segs
        .split_first()
        .expect("split('/') tạo ít nhất một thành phần");
    if rest.is_empty() {
        map.insert(first.to_string(), value);
    } else {
        let entry = map
            .entry(first.to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        insert_nested(
            entry.as_object_mut().expect("đã kiểm là object"),
            rest,
            value,
        );
    }
}

/// Xoá khoá tại `segs` (không có thì thôi) — AUDIT-110 `apply_changes`.
fn remove_nested(map: &mut Map<String, Value>, segs: &[&str]) {
    match segs {
        [] => {}
        [last] => {
            map.remove(*last);
        }
        [first, rest @ ..] => {
            if let Some(Value::Object(m)) = map.get_mut(*first) {
                remove_nested(m, rest);
            }
        }
    }
}

impl SettingsDoc {
    /// Tài liệu rỗng (mọi khoá lấy mặc định).
    /// Tài liệu cấu hình (`config.json`) — không phải trạng thái (`state.json`).
    pub fn is_config(&self) -> bool {
        matches!(self.kind, DocKind::Config)
    }

    pub fn new(kind: DocKind) -> Self {
        SettingsDoc {
            kind,
            map: Map::new(),
            corrupt: false,
            unreadable: false,
        }
    }

    /// Parse text. Không hợp lệ → tài liệu rỗng đánh dấu `corrupt`.
    pub fn from_json(text: &str, kind: DocKind) -> Self {
        let parsed = match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(map)) => Some(map),
            _ => None,
        };
        let valid = match (&parsed, kind) {
            (Some(_), DocKind::Config) => parse_config(text).is_ok(),
            (Some(_), DocKind::State) => true,
            (None, _) => false,
        };
        match parsed {
            Some(map) if valid => SettingsDoc {
                kind,
                map,
                corrupt: false,
                unreadable: false,
            },
            _ => SettingsDoc {
                kind,
                map: Map::new(),
                corrupt: true,
                unreadable: false,
            },
        }
    }

    /// Đọc file. File chưa có → tài liệu rỗng, không lỗi (lần đầu chạy). OS chưa cho đọc dù đã thử lại → tài liệu
    /// rỗng [`Self::is_unreadable`], [`Self::save`] sẽ từ chối (E230).
    pub fn load(path: &Path, kind: DocKind) -> Self {
        let blocked = || {
            let mut doc = Self::new(kind);
            doc.unreadable = true;
            doc
        };
        let meta = match retry_busy(|| std::fs::metadata(path)) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::new(kind),
            Err(_) => return blocked(),
        };
        if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
            let mut doc = Self::new(kind);
            doc.corrupt = meta.is_file();
            return doc;
        }
        match read_text(path) {
            Ok(text) => Self::from_json(&text, kind),
            // Không phải UTF-8: nội dung hỏng thật.
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                let mut doc = Self::new(kind);
                doc.corrupt = true;
                doc
            }
            Err(_) => blocked(),
        }
    }

    /// E230: file đang có nhưng OS chưa cho đọc; các giá trị trong tài liệu này chỉ là mặc định.
    pub fn is_unreadable(&self) -> bool {
        self.unreadable
    }

    pub fn kind(&self) -> DocKind {
        self.kind
    }

    /// File gốc hỏng (sẽ được sao lưu thành `.bak` ở lần lưu đầu).
    pub fn was_corrupt(&self) -> bool {
        self.corrupt
    }

    /// Giá trị JSON đầy đủ tại `key` — đường phẳng và cả **lồng** (`assist.display.idle_ms`).
    /// Config: mọi thành phần của đường phải thuộc schema (khoá lạ → `None`); chỗ thiếu
    /// trong file lấy mặc định của `Config::default()`. Trả nguyên khối object với khoá
    /// không phải leaf (`get_value("assist")`) — còn `get_bool/get_str/get_u32` là dạng
    /// typed nên với object ở giữa sẽ trả `None` (giữ hành vi cũ).
    pub fn get_value(&self, key: &str) -> Option<Value> {
        self.value(key)
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.value(key).and_then(|v| v.as_bool())
    }

    pub fn get_str(&self, key: &str) -> Option<String> {
        self.value(key).and_then(|v| v.as_str().map(str::to_string))
    }

    /// Số nguyên 32 bit không dấu (`assist.display.idle_ms`, `assist.max_sentence_chars`).
    pub fn get_u32(&self, key: &str) -> Option<u32> {
        self.value(key)
            .and_then(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()))
    }

    /// Khoá **ảo** chỉ đọc cho UI (không có trong file): số mục đã học, tự học đang bật thật
    /// (tính cả `decided`), tỷ lệ Dream RSI. Giúp Linux đọc qua C-API sẵn có (không thêm hàm ABI).
    fn virtual_value_with_policy(
        &self,
        key: &str,
        policy: Option<&crate::policy::Policy>,
    ) -> Option<Value> {
        let profile = || -> Option<crate::StyleProfileSettings> {
            let cfg = match policy {
                Some(p) if !p.is_empty() => {
                    crate::policy::parse_config_with_policy(&self.to_json(), p).ok()?
                }
                _ => parse_config(&self.to_json()).ok()?,
            };
            Some(cfg.style_profile)
        };
        match key {
            "style_profile.words_count" => Some(Value::from(profile()?.words.len() as u64)),
            "style_profile.corrections_count" => {
                Some(Value::from(profile()?.corrections.len() as u64))
            }
            "style_profile.effective_enabled" => Some(Value::Bool(profile()?.effective_enabled())),
            "style_profile.rsi_rate_pct" => Some(Value::from(profile()?.rsi.savings_rate_pct())),
            _ => None,
        }
    }

    fn value(&self, key: &str) -> Option<Value> {
        self.value_with_policy(key, None)
    }

    /// ENT-POLICY-1 (E171): đọc giá trị tại `key` theo đúng thứ tự
    /// `schema_defaults <- policy.defaults <- user <- policy.locked` cho UI/FFI.
    pub fn value_with_policy(
        &self,
        key: &str,
        policy: Option<&crate::policy::Policy>,
    ) -> Option<Value> {
        match self.kind {
            DocKind::State => self.map.get(key).cloned(),
            DocKind::Config => {
                if let Some(v) = self.virtual_value_with_policy(key, policy) {
                    return Some(v);
                }
                let segs: Vec<&str> = key.split('.').collect();
                let mut fallback = defaults();
                if let Some(p) = policy {
                    if let Some(v) = p.locked_value(key) {
                        if default_at(&segs).is_some() {
                            return Some(v.clone());
                        }
                    }
                    if !p.defaults.is_empty() {
                        crate::policy::deep_merge(&mut fallback, &p.defaults);
                    }
                }
                lookup_nested(
                    &Value::Object(self.map.clone()),
                    &Value::Object(fallback),
                    &segs,
                )
            }
        }
    }

    /// Đặt `key = value` — `key` là đường phẳng hoặc **lồng** (`"assist.mode"`) theo cây
    /// `Config::default()`. Config: khoá phải có trong schema với cùng kiểu leaf và kết
    /// quả phải parse được — nếu không, tài liệu giữ nguyên. `state.json` là JSON tự do
    /// (không schema), giữ nguyên hành vi cũ: chép thẳng khoá, không kiểm gì.
    fn set_value(&mut self, key: &str, value: Value) -> Result<(), DocError> {
        if self.kind == DocKind::State {
            self.map.insert(key.to_string(), value);
            return Ok(());
        }
        // Khoá hành động (ghi-một-lần, không lưu): xoá dữ liệu đã học.
        if key == "style_profile.clear_learned" {
            return match value {
                Value::Bool(true) => {
                    self.clear_learned();
                    Ok(())
                }
                Value::Bool(false) => Ok(()),
                _ => Err(DocError::UnknownKey),
            };
        }
        // Người dùng tự bật/tắt tự học bằng nút → đánh dấu `decided` để lựa chọn được tôn trọng
        // (mặc định bật, kể cả file cũ ghi `enabled:false` do tự lưu mặc định — 0.2.74).
        if key == "style_profile.enabled" {
            if !matches!(value, Value::Bool(_)) {
                return Err(DocError::UnknownKey);
            }
            let mut trial = self.map.clone();
            insert_nested(&mut trial, &["style_profile", "enabled"], value);
            insert_nested(&mut trial, &["style_profile", "decided"], Value::Bool(true));
            let probe = SettingsDoc {
                kind: self.kind,
                map: trial,
                corrupt: self.corrupt,
                unreadable: self.unreadable,
            };
            if parse_config(&probe.to_json()).is_err() {
                return Err(DocError::BadValue);
            }
            self.map = probe.map;
            return Ok(());
        }
        let segs: Vec<&str> = key.split('.').collect();
        let leaf = default_at(&segs).ok_or(DocError::UnknownKey)?;
        if !same_kind(&leaf, &value) {
            return Err(DocError::UnknownKey);
        }
        // Chọn thử trên bản sao: toàn bộ thay đổi công bố chỉ khi kết quả vẫn parse được.
        let mut trial = self.map.clone();
        insert_nested(&mut trial, &segs, value);
        let probe = SettingsDoc {
            kind: self.kind,
            map: trial,
            corrupt: self.corrupt,
            unreadable: self.unreadable,
        };
        if self.kind == DocKind::Config && parse_config(&probe.to_json()).is_err() {
            return Err(DocError::BadValue);
        }
        self.map = probe.map;
        Ok(())
    }

    pub fn set_bool(&mut self, key: &str, v: bool) -> Result<(), DocError> {
        self.set_value(key, Value::Bool(v))
    }

    pub fn set_str(&mut self, key: &str, v: &str) -> Result<(), DocError> {
        self.set_value(key, Value::String(v.to_string()))
    }

    /// Đặt leaf số nguyên không dấu (phẳng hoặc lồng) — `assist.display.idle_ms`,
    /// `assist.max_sentence_chars`. Ràng buộc giữa `parse_config`
    /// (`max_sentence_chars >= 1`, `config_version == 1`) vẫn giữ nguyên.
    pub fn set_u32(&mut self, key: &str, v: u32) -> Result<(), DocError> {
        self.set_value(key, Value::Number(serde_json::Number::from(v)))
    }

    /// `macros[]` hiện tại (mục hỏng đã bị loại ở bước parse file).
    pub fn macros(&self) -> Vec<MacroEntry> {
        self.map
            .get("macros")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default()
    }

    /// Bảng gõ tắt dạng text (xem [`macro_text`]).
    pub fn macros_text(&self) -> String {
        macro_text::format(&self.macros())
    }

    /// Thay `macros[]` bằng nội dung ô soạn thảo. Lỗi → không đổi gì, trả dòng lỗi đầu tiên.
    pub fn set_macros_text(&mut self, text: &str) -> Result<(), MacroLineError> {
        let parsed = macro_text::parse(text, &self.macros())?;
        let value = serde_json::to_value(parsed).unwrap_or(Value::Array(Vec::new()));
        // Mục đã qua kiểm tra của `macro_text` luôn hợp lệ với schema.
        let _ = self.set_value("macros", value);
        Ok(())
    }

    /// `english_words[]` — từ điển EN của người dùng (0.2.13).
    pub fn english_words(&self) -> Vec<String> {
        self.map
            .get("english_words")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default()
    }

    /// Danh sách từ EN dạng text (mỗi dòng một từ) cho ô soạn thảo GTK/Swift.
    pub fn english_words_text(&self) -> String {
        let mut out = self.english_words().join("\n");
        if !out.is_empty() {
            out.push('\n');
        }
        out
    }

    /// Chuẩn hoá + thay `english_words[]`: trim, lowercase, chỉ chữ cái ASCII,
    /// bỏ dòng trống/`#`, khử trùng lặp giữ thứ tự — CÙNG quy tắc với
    /// `tray::settings_dialog::normalize_word_list` (Windows) để ba nền tảng
    /// lưu file y hệt nhau.
    pub fn set_english_words_text(&mut self, text: &str) -> Result<(), crate::DocError> {
        let words = normalize_english_words(text);
        let value = serde_json::to_value(&words).map_err(|_| crate::DocError::BadValue)?;
        self.set_value("english_words", value)
    }

    /// Nút "Mặc định" (U-10, E165): **xoá** mọi khoá tuỳ chọn khỏi tệp người dùng thay vì ghi lại giá trị mặc định
    /// của sản phẩm. Khoá vắng mặt ⇒ "mặc định của công ty" (`policy.defaults`) áp trước, rồi mới tới mặc định sản
    /// phẩm; ghi giá trị mặc định vào tệp thì khoá đó thành "người dùng đã đặt" và che mất mặc định công ty
    /// (cùng lớp lỗi E163).
    ///
    /// **Giữ** (dữ liệu người dùng, không phải tuỳ chọn): `config_version`, gõ tắt, emoji, từ tiếng Anh, dữ liệu tự học
    /// (từ, cặp sửa, Dream RSI) và mọi khoá lạ do người dùng tự thêm (UniKey cũng không xoá bảng gõ tắt khi bấm Mặc
    /// định). Riêng công tắc tự học (`style_profile.enabled`/`decided`) bị xoá ⇒ trở lại mặc định (bật, chưa quyết
    /// định). `state.json` ⇒ xoá sạch như trước.
    pub fn reset_keys(&mut self) {
        if self.kind != DocKind::Config {
            self.map.clear();
            return;
        }
        for key in defaults().keys() {
            if matches!(
                key.as_str(),
                "config_version" | "macros" | "emoji" | "english_words" | "style_profile"
            ) {
                continue;
            }
            self.map.remove(key);
        }
        if let Some(Value::Object(sp)) = self.map.get_mut("style_profile") {
            sp.remove("enabled");
            sp.remove("decided");
        }
    }

    /// Xoá dữ liệu đã học (từ, cặp sửa, tổng Dream RSI); giữ công tắt tự học và mọi khoá khác.
    pub fn clear_learned(&mut self) {
        if self.kind != DocKind::Config {
            return;
        }
        if let Some(Value::Object(sp)) = self.map.get_mut("style_profile") {
            sp.insert("words".into(), Value::Array(Vec::new()));
            sp.insert("corrections".into(), Value::Array(Vec::new()));
            sp.remove("rsi");
            sp.remove("rejections");
        }
    }

    /// Ghi đè các trường engine biết bằng `cfg`, giữ nguyên khoá lạ.
    pub fn merge_config(&mut self, cfg: &Config) {
        if let Ok(Value::Object(m)) = serde_json::to_value(cfg) {
            for (k, v) in m {
                self.map.insert(k, v);
            }
        }
    }

    /// JSON đẹp để ghi file. Config luôn có `config_version` (trường bắt buộc — P0-3 §1).
    pub fn to_json(&self) -> String {
        let mut map = self.map.clone();
        if self.kind == DocKind::Config && !map.contains_key("config_version") {
            map.insert("config_version".into(), Value::from(1));
        }
        let mut s = serde_json::to_string_pretty(&Value::Object(map)).unwrap_or_default();
        s.push('\n');
        s
    }

    /// Ghi nguyên tử vào `path` (tạo thư mục cha nếu chưa có).
    /// AUDIT-110: ghi CHỈ những khoá có giá trị khác giữa `old` và `new` (so tới lá, ở mức JSON nên giữ được
    /// khoá riêng của từng OS). Trước đây khay Windows và app macOS ghi lại TOÀN BỘ cấu hình ở mỗi lần lưu ⇒
    /// tệp người dùng có đủ mọi khoá ⇒ "mặc định của công ty" (`policy.defaults`, chỉ áp khi người dùng chưa
    /// đặt) không bao giờ có tác dụng. Khoá có trong `old` mà MẤT ở `new` (UI bỏ trường — vd Swift không mã hoá số
    /// đếm bằng 0 sau "Xóa dữ liệu đã học") ⇒ xoá khỏi tệp.
    pub fn apply_changes(&mut self, old: &Value, new: &Value) {
        fn walk(map: &mut Map<String, Value>, prefix: &mut Vec<String>, old: &Value, new: &Value) {
            match (old, new) {
                (Value::Object(o), Value::Object(n)) => {
                    for (k, nv) in n {
                        let ov = o.get(k).unwrap_or(&Value::Null);
                        prefix.push(k.clone());
                        walk(map, prefix, ov, nv);
                        prefix.pop();
                    }
                    for k in o.keys().filter(|k| !n.contains_key(*k)) {
                        prefix.push(k.clone());
                        let segs: Vec<&str> = prefix.iter().map(String::as_str).collect();
                        remove_nested(map, &segs);
                        prefix.pop();
                    }
                }
                _ if old == new => {}
                _ => {
                    if prefix.is_empty() {
                        return;
                    }
                    let segs: Vec<&str> = prefix.iter().map(String::as_str).collect();
                    insert_nested(map, &segs, new.clone());
                }
            }
        }
        let mut prefix = Vec::new();
        walk(&mut self.map, &mut prefix, old, new);
    }

    pub fn save(&mut self, path: &Path) -> Result<(), DocError> {
        let json = self.to_json();
        if self.kind == DocKind::Config && parse_config(&json).is_err() {
            return Err(DocError::BadValue);
        }
        if self.unreadable {
            return Err(DocError::Io);
        }
        if self.corrupt && path.is_file() {
            let mut bak = path.as_os_str().to_owned();
            bak.push(".bak");
            std::fs::rename(path, PathBuf::from(bak)).map_err(|_| DocError::Io)?;
        }
        atomic_write(path, json.as_bytes()).map_err(|_| DocError::Io)?;
        self.corrupt = false;
        Ok(())
    }
}

/// AUDIT-110 (một nguồn cho khay Windows + app macOS qua C ABI `ime_config_write_changes`): nạp `path`, ghi
/// CHỈ các khoá đổi từ `old_json` sang `new_json` (JSON đầy đủ do UI tạo), kiểm hợp lệ rồi ghi nguyên tử.
pub fn write_config_changes(path: &Path, old_json: &str, new_json: &str) -> Result<(), DocError> {
    let old: Value = serde_json::from_str(old_json).map_err(|_| DocError::BadValue)?;
    let new: Value = serde_json::from_str(new_json).map_err(|_| DocError::BadValue)?;
    let mut doc = SettingsDoc::load(path, DocKind::Config);
    doc.apply_changes(&old, &new);
    doc.save(path)
}

/// U-10 (một nguồn cho khay Windows + app macOS qua C ABI `ime_config_reset_keys`): nạp `path`, [`SettingsDoc::reset_keys`]
/// rồi ghi nguyên tử. Trả về tài liệu đã ghi để caller nạp lại cấu hình trong bộ nhớ.
pub fn reset_config_file(path: &Path) -> Result<SettingsDoc, DocError> {
    let mut doc = SettingsDoc::load(path, DocKind::Config);
    doc.reset_keys();
    doc.save(path)?;
    Ok(doc)
}

/// MATH-2 (G22): lưu trạng thái `math.enabled` / `math.output_mode` nguyên tử vào `config.json`
/// khi phím tắt `Ctrl+Shift+M` / `Ctrl+Alt+M` được bấm trên Linux không chạy tiến trình khay
/// (IBus/Fcitx5 qua `ime_session_ipc_persist` và Wayland qua `wl.rs`). Giữ nguyên mọi khoá khác,
/// tôn trọng khoá chính sách máy (`machine_policy`), ghi nguyên tử qua [`SettingsDoc::save`].
pub fn persist_math_state(
    path: &Path,
    enabled: Option<bool>,
    output_mode: Option<textvn_math::MathOutputMode>,
) -> Result<bool, DocError> {
    let policy = crate::policy::machine_policy();
    let mut doc = SettingsDoc::load(path, DocKind::Config);
    let mut changed = false;
    if let Some(v) = enabled {
        if !policy.is_locked("math.enabled") {
            doc.set_bool("math.enabled", v)?;
            changed = true;
        }
    }
    if let Some(mode) = output_mode {
        if !policy.is_locked("math.output_mode") {
            let val = serde_json::to_value(mode).map_err(|_| DocError::BadValue)?;
            doc.set_value("math.output_mode", val)?;
            changed = true;
        }
    }
    if changed {
        doc.save(path)?;
    }
    Ok(changed)
}

/// Ô soạn từ điển EN → `english_words[]`: trim, lowercase, chỉ chữ cái ASCII, bỏ dòng
/// trống/`#`, khử trùng lặp giữ thứ tự. Nguồn DUY NHẤT cho Windows (tray), Linux (GTK qua
/// C API) và macOS — ba nền tảng phải lưu file y hệt nhau.
pub fn normalize_english_words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for line in text.replace("\r\n", "\n").lines() {
        let w = line.trim().to_lowercase();
        if w.is_empty() || w.starts_with('#') || !w.chars().all(|c| c.is_ascii_alphabetic()) {
            continue;
        }
        if !words.contains(&w) {
            words.push(w);
        }
    }
    words
}

/// E230: các quãng chờ (ms) trước khi thử lại với tệp đang bị phần mềm khác giữ; tổng 150 ms, chỉ tốn khi có lỗi.
const BUSY_RETRY_MS: [u64; 4] = [10, 20, 40, 80];

/// Thử lại khi OS từ chối đọc hoặc thay tệp nhất thời (bị giữ, đang được thay). "Chưa có tệp" và "không phải UTF-8" trả ngay.
fn retry_busy<T>(mut read: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    use std::io::ErrorKind::{InvalidData, NotFound};
    for wait in BUSY_RETRY_MS {
        match read() {
            Err(e) if !matches!(e.kind(), NotFound | InvalidData) => {
                std::thread::sleep(std::time::Duration::from_millis(wait));
            }
            done => return done,
        }
    }
    read()
}

/// E230: đọc tệp cấu hình hoặc trạng thái; phần mềm khác (diệt virus, sao lưu) giữ tệp chốc lát thì thử lại. KHÔNG gọi
/// trên đường phím (có thể chờ tới 150 ms).
pub fn read_text(path: &Path) -> std::io::Result<String> {
    retry_busy(|| std::fs::read_to_string(path))
}

fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir_all(dir)
    }
}

/// E196: số lần đọc-gộp-ghi lại tối đa khi tệp bị tiến trình khác ghi chen giữa.
pub const CAS_ATTEMPTS: usize = 3;

/// E206: số lượt tối đa để TRẢ LẠI bản ghi chen đã lỡ bị hoán chỗ ra (xem [`update_file_cas`]). Lớn hơn
/// [`CAS_ATTEMPTS`] vì bỏ cuộc giữa chừng ở bước này là để bản cũ của mình đè bản người khác.
pub const CAS_REPAIR_ATTEMPTS: usize = 8;

/// E196/E198/E206 — luật nghiệp vụ **CF-01**: đọc → biến đổi → ghi nguyên tử, KHÔNG BAO GIỜ làm mất bản ghi
/// chen của tiến trình khác (bảng cài đặt, người dùng sửa tay).
///
/// IME gộp hồ sơ học vào `config.json` khi rời ô (đọc tệp, gộp, ghi lại). Nếu bảng cài đặt lưu `config.json`
/// trong lúc IME đang gộp, bản IME ghi sau đè mất thay đổi đó (mất cập nhật). Ba lớp chặn:
/// 1. E196 — so NỘI DUNG (không so kích thước/mtime/inode: Windows không có inode, hai lần ghi cùng kích thước
///    liền nhau trùng mtime) với bản đã gộp từ đó; khác ⇒ gộp lại trên bản mới (tối đa [`CAS_ATTEMPTS`] lượt).
/// 2. E198 — bước so nằm SAU fsync file tạm, ngay trước bước thay tệp.
/// 3. E206 — "so rồi mới thay" vẫn là HAI thao tác: bản ghi chen lọt vào giữa chúng thì vẫn bị đè (khe chỉ
///    vài µs nhưng đã trúng thật: release-candidate 50713410492 ARM64). Nên bước thay tệp là **hoán đổi nguyên tử** file tạm với
///    tệp đích (`renameat2(RENAME_EXCHANGE)` Linux, `renamex_np(RENAME_SWAP)` macOS): sau hoán đổi, file tạm
///    giữ ĐÚNG bản vừa bị thay ra. Bản đó khác bản mong đợi ⇒ có người ghi chen ⇒ gộp lại trên bản của họ và
///    hoán đổi tiếp cho tới khi bản bị thay ra đúng là bản của chính mình. Không gì bị mất; người đọc chỉ có
///    thể thấy bản cũ trong một khoảnh khắc. Hệ tệp/OS không hỗ trợ hoán đổi ⇒ quay về `rename` (lớp 1+2).
///
/// `f` trả `None` = không có gì để ghi ⇒ `Ok(false)`. Tệp chưa có ⇒ lỗi `NotFound` (caller quyết).
/// Hết lượt mà tệp vẫn đổi liên tục ⇒ lỗi `WouldBlock`, bản của người khác còn nguyên (thà để lần sau còn hơn đè).
pub fn update_file_cas<F>(path: &Path, f: F) -> std::io::Result<bool>
where
    F: FnMut(&str) -> Option<String>,
{
    update_file_cas_hooked(path, f, CasHooks::default())
}

/// Điểm móc cho test của [`update_file_cas`] (bản thật dùng `Default`: không móc gì, cho phép hoán đổi).
struct CasHooks<'a> {
    /// E198: chạy sau khi file tạm đã ghi + fsync xong, NGAY trước bước so nội dung.
    staged: Box<dyn FnMut() + 'a>,
    /// E206: chạy SAU bước so (đã thấy tệp chưa đổi), ngay trước bước thay tệp — khe E206.
    before_commit: Box<dyn FnMut() + 'a>,
    /// `false` = giả lập OS/hệ tệp không hoán đổi được (đường `rename` dự phòng).
    allow_swap: bool,
}

impl Default for CasHooks<'_> {
    fn default() -> Self {
        Self {
            staged: Box::new(|| {}),
            before_commit: Box::new(|| {}),
            allow_swap: true,
        }
    }
}

fn update_file_cas_hooked<F>(
    path: &Path,
    mut f: F,
    mut hooks: CasHooks<'_>,
) -> std::io::Result<bool>
where
    F: FnMut(&str) -> Option<String>,
{
    // `base`: bản đang gộp từ đó. `expect`: bản đang (phải) nằm ở `path`. Hai bản chỉ khác nhau khi mình vừa lỡ
    // hoán đổi đè lên bản ghi chen `base` — lúc đó `path` đang giữ bản cũ của mình và PHẢI được sửa lại.
    let mut base = std::fs::read_to_string(path)?;
    let mut expect = base.clone();
    let mut conflicts = 0usize;
    let mut repairs = 0usize;
    loop {
        let clobbered = base != expect;
        let (next, ours) = match f(&base) {
            Some(n) => (n, true),
            None if !clobbered => return Ok(false),
            // Bản của người khác không cần gộp gì nữa (vd. họ vừa tắt tự học) ⇒ chỉ trả nó về chỗ cũ.
            None => (base.clone(), false),
        };
        let mut seen: Option<String> = None;
        let placed = atomic_write_guarded(
            path,
            next.as_bytes(),
            || {
                (hooks.staged)();
                let now = std::fs::read_to_string(path)?;
                if now == expect {
                    (hooks.before_commit)();
                    Ok(true)
                } else {
                    seen = Some(now);
                    Ok(false)
                }
            },
            hooks.allow_swap,
        )?;
        match placed {
            Placed::Renamed => return Ok(ours),
            Placed::Swapped(displaced) if displaced == expect => return Ok(ours),
            Placed::Swapped(displaced) => {
                // E206: đã đè bản ghi chen `displaced` (nó lọt vào sau bước so) — gộp lại trên nó và đặt lại.
                base = displaced;
                expect = next;
                repairs += 1;
                if repairs >= CAS_REPAIR_ATTEMPTS {
                    // Cùng đường cuối: trả bản người khác về chỗ cũ (rename thường), phần của mình để lần sau.
                    atomic_write(path, base.as_bytes())?;
                    break;
                }
            }
            Placed::Skipped => {
                // Người khác ghi đè lên tệp (kể cả lên bản cũ của mình) ⇒ bản của họ là bản mới nhất.
                let now = seen.unwrap_or_default();
                base = now.clone();
                expect = now;
                conflicts += 1;
                if conflicts >= CAS_ATTEMPTS {
                    break;
                }
            }
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::WouldBlock,
        "tệp bị ghi chen liên tục",
    ))
}

/// Ghi nguyên tử: file tạm **riêng theo tiến trình** cùng thư mục (bảng cài đặt và IME
/// có thể cùng ghi `state.json`) → fsync → rename.
pub fn atomic_write(path: &Path, data: &[u8]) -> std::io::Result<()> {
    atomic_write_guarded(path, data, || Ok(true), false).map(|_| ())
}

/// Kết quả của [`atomic_write_guarded`].
enum Placed {
    /// `guard` từ chối: tệp đích không đổi, file tạm đã xoá.
    Skipped,
    /// Đã `rename` đè (không biết bản bị thay ra là gì).
    Renamed,
    /// E206: đã hoán đổi nguyên tử; kèm ĐÚNG nội dung vừa bị thay ra khỏi tệp đích.
    Swapped(String),
}

/// E198/E206: như [`atomic_write`] nhưng `guard` quyết định có thay tệp hay không, gọi SAU khi file tạm đã fsync.
/// `swap` = thay bằng hoán đổi nguyên tử khi OS/hệ tệp hỗ trợ (trả lại bản bị thay ra), không thì `rename`.
fn atomic_write_guarded<G>(
    path: &Path,
    data: &[u8],
    guard: G,
    swap: bool,
) -> std::io::Result<Placed>
where
    G: FnOnce() -> std::io::Result<bool>,
{
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    create_private_dir(dir)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "textvn".into());
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        if !guard()? {
            return Ok(Placed::Skipped);
        }
        if swap {
            match exchange_files(&tmp, path) {
                // Sau hoán đổi `tmp` giữ bản cũ của tệp đích (bất kể ai đã ghi nó). `tmp` được xoá ở dưới.
                Ok(()) => return std::fs::read_to_string(&tmp).map(Placed::Swapped),
                Err(e) if !swap_unsupported(&e) => return Err(e),
                Err(_) => {}
            }
        }
        // E230: tệp đích đang bị phần mềm khác giữ ⇒ thử lại. Không chờ ở đường hoán đổi: chờ sau `guard` là nới khe E198.
        let place = || std::fs::rename(&tmp, path);
        if swap { place() } else { retry_busy(place) }.map(|()| Placed::Renamed)
    })();
    if !matches!(result, Ok(Placed::Renamed)) {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// E206: hoán đổi nguyên tử hai đường dẫn (cả hai phải tồn tại). Không hỗ trợ ⇒ lỗi `Unsupported` hoặc errno
/// mà [`swap_unsupported`] nhận ra.
#[cfg(target_os = "linux")]
fn exchange_files(a: &Path, b: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let a = std::ffi::CString::new(a.as_os_str().as_bytes())?;
    let b = std::ffi::CString::new(b.as_os_str().as_bytes())?;
    // Gọi thẳng syscall: hàm `renameat2` của glibc chỉ có từ 2.28 (Ubuntu 18.04/RHEL 8 cũ hơn); kernel ≥ 3.15.
    let rc = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            libc::RENAME_EXCHANGE,
        )
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(target_os = "macos")]
fn exchange_files(a: &Path, b: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let a = std::ffi::CString::new(a.as_os_str().as_bytes())?;
    let b = std::ffi::CString::new(b.as_os_str().as_bytes())?;
    let rc = unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// Windows: khay là tiến trình duy nhất ghi `config.json` (cài đặt + gộp hồ sơ học cùng `SvcManager`) nên không
/// cần hoán đổi; BSD: chưa có API tương đương ⇒ dùng `rename` (lớp E196/E198).
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn exchange_files(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// Lỗi của [`exchange_files`] nghĩa là "OS/hệ tệp không hoán đổi được" (dùng `rename` thay) chứ không phải lỗi
/// thật: syscall không có (`ENOSYS`, seccomp), hệ tệp từ chối cờ (`EINVAL`/`ENOTSUP`, vd. NFS, FAT), tệp đích
/// vừa bị xoá (`ENOENT` — `rename` sẽ tạo lại).
fn swap_unsupported(e: &std::io::Error) -> bool {
    if matches!(
        e.kind(),
        std::io::ErrorKind::Unsupported | std::io::ErrorKind::NotFound
    ) {
        return true;
    }
    #[cfg(unix)]
    {
        // `ENOTSUP` == `EOPNOTSUPP` trên Linux, khác nhau trên macOS ⇒ so từng hằng (không gộp vào một mẫu).
        e.raw_os_error().is_some_and(|c| {
            c == libc::ENOSYS
                || c == libc::EINVAL
                || c == libc::ENOTSUP
                || c == libc::EOPNOTSUPP
                || c == libc::EPERM
        })
    }
    #[cfg(not(unix))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E196 (P/N/B): đọc-gộp-ghi không đè bản ghi chen của tiến trình khác.
    #[test]
    fn e196_update_file_cas_khong_mat_ban_ghi_chen() {
        let dir = std::env::temp_dir().join(format!("tvn-e196-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        // Dương: không ai ghi chen ⇒ ghi bản gộp một lần.
        std::fs::write(&path, "A").unwrap();
        assert!(update_file_cas(&path, |c| Some(format!("{c}+P"))).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "A+P");
        // Dương: bảng cài đặt ghi chen ĐÚNG lúc IME đang gộp ⇒ gộp lại trên bản mới, giữ thay đổi đó.
        std::fs::write(&path, "A").unwrap();
        let mut calls = 0;
        let ok = update_file_cas(&path, |c| {
            calls += 1;
            if calls == 1 {
                atomic_write(&path, b"HIGHLIGHT").unwrap();
            }
            Some(format!("{c}+P"))
        })
        .unwrap();
        assert!(ok);
        assert_eq!(calls, 2);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "HIGHLIGHT+P");
        // Dương (CI Windows): bản ghi chen CÙNG kích thước, liền nhau (mtime có thể trùng) vẫn bị phát hiện.
        std::fs::write(&path, "USER0").unwrap();
        let mut k = 0;
        assert!(update_file_cas(&path, |c| {
            k += 1;
            if k == 1 {
                atomic_write(&path, b"USER9").unwrap();
            }
            Some(format!("{c}+P"))
        })
        .unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "USER9+P");
        std::fs::write(&path, "HIGHLIGHT+P").unwrap();
        // Âm: không có gì để ghi ⇒ không đụng tệp.
        assert!(!update_file_cas(&path, |_| None).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "HIGHLIGHT+P");
        // Âm: tệp chưa có ⇒ NotFound, không tạo tệp.
        let missing = dir.join("missing.json");
        let e = update_file_cas(&missing, |c| Some(c.to_string())).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::NotFound);
        assert!(!missing.exists());
        // Biên: bị ghi chen ở MỌI lượt ⇒ bỏ cuộc sau CAS_ATTEMPTS lượt, giữ nguyên bản của người khác.
        let mut n = 0;
        let e = update_file_cas(&path, |c| {
            n += 1;
            atomic_write(&path, format!("USER{n}").as_bytes()).unwrap();
            Some(format!("{c}+P"))
        })
        .unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::WouldBlock);
        assert_eq!(n, CAS_ATTEMPTS);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            format!("USER{CAS_ATTEMPTS}")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn staged_hook<'a>(h: impl FnMut() + 'a) -> CasHooks<'a> {
        CasHooks {
            staged: Box::new(h),
            ..CasHooks::default()
        }
    }

    fn commit_hook<'a>(h: impl FnMut() + 'a, allow_swap: bool) -> CasHooks<'a> {
        CasHooks {
            before_commit: Box::new(h),
            allow_swap,
            ..CasHooks::default()
        }
    }

    /// Ghi như bảng cài đặt/`g_file_set_contents` (tệp tạm RIÊNG + rename) — tiến trình khác với IME.
    fn panel_write(path: &Path, text: &str) {
        let tmp = path.with_extension("panel.tmp");
        std::fs::write(&tmp, text).unwrap();
        std::fs::rename(&tmp, path).unwrap();
    }

    fn no_tmp_left(dir: &Path) -> bool {
        std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .all(|e| !e.file_name().to_string_lossy().ends_with(".tmp"))
    }

    /// Hệ tệp của thư mục test có hoán đổi nguyên tử không (tmpfs/ext4/btrfs/xfs/APFS: có).
    fn swap_supported(dir: &Path) -> bool {
        let (a, b) = (dir.join("swap-a"), dir.join("swap-b"));
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        let ok = exchange_files(&a, &b).is_ok();
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);
        ok
    }

    /// E206 (P/N/B) — luật CF-01 lớp 3: bảng cài đặt lưu config.json SAU bước so nội dung, ngay trước bước thay
    /// tệp của IME (release-candidate 50713410492 ARM64: `allow_macro_when_vi_off` 125 byte bị hồ sơ học gộp
    /// trên bản 94 byte cũ đè mất ⇒ "xin vieetj vn"). Hoán đổi nguyên tử trả lại đúng bản bị thay ra ⇒ gộp lại.
    #[test]
    fn e206_ghi_chen_sau_buoc_so_khong_bi_de() {
        let dir = std::env::temp_dir().join(format!("tvn-e206-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        if !swap_supported(&dir) {
            eprintln!("E206: hệ tệp không hoán đổi được — chỉ kiểm đường rename dự phòng");
        } else {
            // Dương: ghi chen đúng khe so→thay ⇒ bản cuối = bản ghi chen + phần học, không mất gì.
            std::fs::write(&path, "OLD94").unwrap();
            let mut hits = 0;
            let mut merges = Vec::new();
            assert!(update_file_cas_hooked(
                &path,
                |c| {
                    merges.push(c.to_string());
                    Some(format!("{c}+P"))
                },
                commit_hook(
                    || {
                        hits += 1;
                        if hits == 1 {
                            panel_write(&path, "MACRO125");
                        }
                    },
                    true
                )
            )
            .unwrap());
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "MACRO125+P");
            assert_eq!(
                merges,
                ["OLD94", "MACRO125"],
                "gộp lại đúng trên bản ghi chen"
            );
            assert!(no_tmp_left(&dir), "không để lại file tạm");
            // Âm: không ai ghi chen ⇒ đúng một lần gộp, một lần thay.
            std::fs::write(&path, "A").unwrap();
            let mut k = 0;
            assert!(update_file_cas_hooked(
                &path,
                |c| Some(format!("{c}+P")),
                commit_hook(|| k += 1, true)
            )
            .unwrap());
            assert_eq!(
                (k, std::fs::read_to_string(&path).unwrap().as_str()),
                (1, "A+P")
            );
            // Âm: ghi chen TRÙNG nội dung ⇒ không tính là xung đột (không ai mất gì).
            std::fs::write(&path, "SAME").unwrap();
            let mut s = 0;
            assert!(update_file_cas_hooked(
                &path,
                |c| Some(format!("{c}+P")),
                commit_hook(
                    || {
                        s += 1;
                        panel_write(&path, "SAME");
                    },
                    true
                )
            )
            .unwrap());
            assert_eq!(
                (s, std::fs::read_to_string(&path).unwrap().as_str()),
                (1, "SAME+P")
            );
            // Biên: bản ghi chen làm `f` không còn gì để gộp (vd. tắt tự học) ⇒ trả NGUYÊN bản đó về, Ok(false).
            std::fs::write(&path, "ON").unwrap();
            let mut t = 0;
            assert!(!update_file_cas_hooked(
                &path,
                |c| (c == "ON").then(|| format!("{c}+P")),
                commit_hook(
                    || {
                        t += 1;
                        if t == 1 {
                            panel_write(&path, "OFF");
                        }
                    },
                    true
                )
            )
            .unwrap());
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "OFF");
            // Biên: ghi chen ở MỌI lượt ⇒ bỏ cuộc (WouldBlock) nhưng bản cuối của người khác còn nguyên.
            std::fs::write(&path, "B0").unwrap();
            let mut n = 0;
            let e = update_file_cas_hooked(
                &path,
                |c| Some(format!("{c}+P")),
                commit_hook(
                    || {
                        n += 1;
                        panel_write(&path, &format!("USER{n}"));
                    },
                    true,
                ),
            )
            .unwrap_err();
            assert_eq!(e.kind(), std::io::ErrorKind::WouldBlock);
            assert_eq!(n, CAS_REPAIR_ATTEMPTS);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("USER{n}"));
            assert!(no_tmp_left(&dir));
        }
        // Biên: OS/hệ tệp không hoán đổi được ⇒ đường rename dự phòng vẫn ghi đúng khi không ai ghi chen.
        std::fs::write(&path, "R").unwrap();
        assert!(update_file_cas_hooked(
            &path,
            |c| Some(format!("{c}+P")),
            commit_hook(|| {}, false)
        )
        .unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "R+P");
        assert!(no_tmp_left(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E206 (xuyên suốt, tải thật): hai luồng đua thật — "bảng cài đặt" ghi bản mới đúng lúc "IME" đọc-gộp-ghi.
    /// Mỗi vòng, bản của bảng cài đặt PHẢI còn ở cuối (đứng trước hoặc sau phần học), không bao giờ là
    /// "bản cũ + phần học". Ca này là lưới an toàn tải thật (khe vài µs hiếm trúng trong test); ca tất định là
    /// `e206_ghi_chen_sau_buoc_so_khong_bi_de`.
    #[test]
    fn e206_dua_that_hai_luong_khong_mat_ban_ghi() {
        let dir = std::env::temp_dir().join(format!("tvn-e206-race-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        if !swap_supported(&dir) {
            let _ = std::fs::remove_dir_all(&dir);
            return;
        }
        for round in 0..300 {
            std::fs::write(&path, "OLD").unwrap();
            let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
            let (p2, b2) = (path.clone(), barrier.clone());
            let panel = std::thread::spawn(move || {
                b2.wait();
                panel_write(&p2, &format!("NEW{round}"));
            });
            barrier.wait();
            let r = update_file_cas(&path, |c| Some(format!("{c}+P")));
            panel.join().unwrap();
            let end = std::fs::read_to_string(&path).unwrap();
            assert!(
                end == format!("NEW{round}") || end == format!("NEW{round}+P"),
                "vòng {round}: {end:?} ({r:?}) — bản ghi của bảng cài đặt bị mất"
            );
        }
        assert!(no_tmp_left(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E198 (P/N/B): bảng cài đặt lưu config.json ĐÚNG trong khe fsync file tạm của IME (sau khi IME đã so
    /// nội dung lần đầu) — bản E196 đầu rename đè mất (release.yml 48983954206 RHEL 9: cấu hình suggest 71 byte
    /// bị thay bằng hồ sơ học gộp trên bản cũ 416→496 ⇒ không có ghost/Tab).
    #[test]
    fn e198_ghi_chen_trong_khe_fsync_khong_bi_de() {
        let dir = std::env::temp_dir().join(format!("tvn-e198-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        // Dương: ghi chen trong khe fsync ⇒ gộp lại trên bản mới, giữ bản ghi chen.
        std::fs::write(&path, "OLD").unwrap();
        let mut hits = 0;
        assert!(update_file_cas_hooked(
            &path,
            |c| Some(format!("{c}+P")),
            staged_hook(|| {
                hits += 1;
                if hits == 1 {
                    std::fs::write(&path, "SUGGEST").unwrap();
                }
            })
        )
        .unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "SUGGEST+P");
        assert_eq!(hits, 2);
        // Âm: không ai ghi chen ⇒ một lượt, không để lại file tạm.
        std::fs::write(&path, "A").unwrap();
        let mut once = 0;
        assert!(update_file_cas_hooked(
            &path,
            |c| Some(format!("{c}+P")),
            staged_hook(|| once += 1)
        )
        .unwrap());
        assert_eq!(once, 1);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "A+P");
        // Biên: ghi chen trong khe fsync ở MỌI lượt ⇒ WouldBlock, giữ bản người khác, không rác file tạm.
        let mut n = 0;
        let e = update_file_cas_hooked(
            &path,
            |c| Some(format!("{c}+P")),
            staged_hook(|| {
                n += 1;
                std::fs::write(&path, format!("USER{n}")).unwrap();
            }),
        )
        .unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::WouldBlock);
        assert_eq!(n, CAS_ATTEMPTS);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            format!("USER{CAS_ATTEMPTS}")
        );
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "không để lại file tạm");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// AUDIT-110 (P/N/B): chỉ khoá đổi được ghi; khoá riêng OS và khoá không đổi không bị thêm; lá lồng nhau ghi
    /// đúng chỗ; tệp chưa có ⇒ chỉ khoá đổi + `config_version`.
    #[test]
    fn audit110_chi_ghi_khoa_doi() {
        let dir = std::env::temp_dir().join(format!("textvn-doc-a110-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("config.json");
        let _ = std::fs::remove_file(&path);
        let old = serde_json::json!({"method":"telex","suggest":{"enabled":false,"emoji_inline":true},
                                     "non_preedit":false,"macros":[]});
        let new = serde_json::json!({"method":"telex","suggest":{"enabled":true,"emoji_inline":true},
                                     "non_preedit":true,"macros":[]});
        write_config_changes(&path, &old.to_string(), &new.to_string()).unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(v["suggest"]["enabled"], true, "lá đổi được ghi");
        assert_eq!(v["non_preedit"], true, "khoá riêng OS đổi được ghi (R2-49)");
        assert!(
            v.get("method").is_none(),
            "âm: khoá không đổi KHÔNG được ghi"
        );
        assert!(
            v["suggest"].get("emoji_inline").is_none(),
            "âm: lá không đổi trong object"
        );
        assert!(v.get("macros").is_none());
        assert_eq!(v["config_version"], 1);
        // Biên: lần lưu sau giữ khoá cũ của tệp, chỉ thêm khoá mới đổi.
        // UI luôn truyền bản ĐẦY ĐỦ (cùng bộ khoá) — chỉ `method` đổi.
        let newer = serde_json::json!({"method":"vni","suggest":{"enabled":true,"emoji_inline":true},
                                       "non_preedit":true,"macros":[]});
        write_config_changes(&path, &new.to_string(), &newer.to_string()).unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(v["method"], "vni");
        assert_eq!(v["non_preedit"], true);
        // Giá trị sai ⇒ không ghi, tệp giữ nguyên.
        let bad = serde_json::json!({"method":"khong-co"});
        assert!(write_config_changes(&path, &newer.to_string(), &bad.to_string()).is_err());
        let v2: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(v2["method"], "vni");
        assert!(write_config_changes(&path, "{oops", "{}").is_err());
        // Biên: trường có ở bản cũ mà mất ở bản mới (Swift bỏ số đếm = 0 sau "Xóa dữ liệu đã học") ⇒ xoá khỏi tệp.
        let with_rsi = serde_json::json!({"style_profile":{"rsi":{"chars_saved":99,"accepts":3}}});
        let cleared = serde_json::json!({"style_profile":{"rsi":{}}});
        write_config_changes(
            &path,
            &serde_json::json!({}).to_string(),
            &with_rsi.to_string(),
        )
        .unwrap();
        write_config_changes(&path, &with_rsi.to_string(), &cleared.to_string()).unwrap();
        let v3: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(
            v3["style_profile"]["rsi"].get("chars_saved").is_none(),
            "{v3}"
        );
        assert_eq!(v3["method"], "vni", "khoá khác giữ nguyên");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// AUDIT-110 (nghiệp vụ): người dùng chỉ đổi một mục ⇒ mặc định công ty (`policy.defaults`) vẫn áp cho các mục
    /// còn lại.
    #[test]
    fn audit110_mac_dinh_cong_ty_van_ap_sau_khi_luu() {
        let dir = std::env::temp_dir().join(format!("textvn-doc-a110b-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("config.json");
        let _ = std::fs::remove_file(&path);
        let def = serde_json::to_value(crate::Config::default()).unwrap();
        let mut changed = def.clone();
        changed["method"] = Value::from("vni");
        write_config_changes(&path, &def.to_string(), &changed.to_string()).unwrap();
        let user = std::fs::read_to_string(&path).unwrap();
        let pol = crate::policy::Policy::parse(
            r#"{"policy_version":1,"defaults":{"assist":{"mode":"off"},"suggest":{"enabled":true}}}"#,
        )
        .unwrap();
        let cfg = crate::policy::parse_config_with_policy(&user, &pol).unwrap();
        assert_eq!(cfg.method, crate::Method::Vni, "lựa chọn của người dùng");
        assert!(cfg.suggest.enabled, "mặc định công ty vẫn áp");
        assert_eq!(cfg.assist.mode, crate::AssistMode::Off);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn tmpdir(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static CNT: AtomicU64 = AtomicU64::new(0);
        let n = CNT.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("textvn-doc-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn missing_keys_read_schema_defaults() {
        let doc = SettingsDoc::new(DocKind::Config);
        let d = Config::default();
        assert_eq!(doc.get_bool("free_marking"), Some(d.free_marking));
        assert_eq!(doc.get_bool("quick_telex"), Some(false));
        assert_eq!(doc.get_str("method").as_deref(), Some("telex"));
        assert_eq!(doc.get_bool("nope"), None);
    }

    #[test]
    fn patching_one_key_keeps_unknown_keys_and_macros() {
        let src = r#"{"config_version":1,"hotkeys":{"toggle_vi_en":"Ctrl+Shift+Space"},
            "macros":[{"trigger":"cty","expand":"Công ty","when":"vi_on"}],
            "english_words":["text"]}"#;
        let mut doc = SettingsDoc::from_json(src, DocKind::Config);
        assert!(!doc.was_corrupt());
        doc.set_bool("quick_telex", true).unwrap();
        doc.set_str("output_charset", "vni_windows").unwrap();
        let out: Value = serde_json::from_str(&doc.to_json()).unwrap();
        assert_eq!(out["hotkeys"]["toggle_vi_en"], "Ctrl+Shift+Space");
        assert_eq!(out["macros"][0]["when"], "vi_on");
        assert_eq!(out["english_words"][0], "text");
        assert_eq!(out["quick_telex"], true);
        assert_eq!(out["output_charset"], "vni_windows");
        assert!(parse_config(&doc.to_json()).is_ok());
    }

    #[test]
    fn invalid_values_are_rejected_without_changing_the_doc() {
        let mut doc = SettingsDoc::new(DocKind::Config);
        assert_eq!(doc.set_str("method", "dvorak"), Err(DocError::BadValue));
        assert_eq!(doc.get_str("method").as_deref(), Some("telex"));
        assert_eq!(doc.set_bool("method", true), Err(DocError::UnknownKey));
        assert_eq!(doc.set_bool("no_such_key", true), Err(DocError::UnknownKey));
        assert_eq!(
            doc.set_str("free_marking", "yes"),
            Err(DocError::UnknownKey)
        );
        assert!(parse_config(&doc.to_json()).is_ok());
    }

    #[test]
    fn state_doc_accepts_any_key() {
        let mut doc =
            SettingsDoc::from_json(r#"{"global_enabled":true,"apps":{}}"#, DocKind::State);
        assert_eq!(doc.get_bool("global_enabled"), Some(true));
        doc.set_bool("global_enabled", false).unwrap();
        let out: Value = serde_json::from_str(&doc.to_json()).unwrap();
        assert_eq!(out["global_enabled"], false);
        assert!(out["apps"].is_object());
        assert!(out.get("config_version").is_none());
    }

    /// Đường lồng qua `SettingsDoc`: đọc giá trị mặc định khi file thiếu, ghi đúng vào
    /// object tương ứng (tạo mới nếu chưa có), không phá các khoá khác (P4-0 §7).
    #[test]
    fn nested_assist_paths_round_trip() {
        // File cũ KHÔNG có khối `assist` — đọc phải ra mặc định của schema.
        let mut doc = SettingsDoc::from_json(
            r#"{"config_version":1,"method":"vni","macros":[{"trigger":"a","expand":"b","when":"vi_on"}]}"#,
            DocKind::Config,
        );
        assert_eq!(doc.get_str("assist.mode").as_deref(), Some("highlight"));
        assert_eq!(
            doc.get_bool("assist.display.show_on_sentence_end"),
            Some(true)
        );
        assert_eq!(doc.get_u32("assist.display.idle_ms"), Some(1_000));

        // Ghi đúng vào từng khoá con dù object chưa tồn tại.
        doc.set_str("assist.mode", "highlight").unwrap();
        doc.set_u32("assist.display.idle_ms", 250).unwrap();
        assert_eq!(doc.get_str("assist.mode").as_deref(), Some("highlight"));
        assert_eq!(doc.get_u32("assist.display.idle_ms"), Some(250));

        let out: Value = serde_json::from_str(&doc.to_json()).unwrap();
        // Vào đúng object, đúng cấp: `assist.mode`, `assist.display.idle_ms`.
        assert_eq!(out["assist"]["mode"], "highlight");
        assert_eq!(out["assist"]["display"]["idle_ms"], 250);
        // Khoá khác không bị đụng tới.
        assert_eq!(out["method"], "vni");
        assert_eq!(out["macros"][0]["expand"], "b");
        assert!(parse_config(&doc.to_json()).is_ok());
    }

    /// Khoá lồng: sai kiểu, sai đường, khoá lạ → UnknownKey; leaf object qua
    /// getter typed vẫn `None` (giữ hành vi với `get_*("assist")`).
    #[test]
    fn nested_unknown_and_type_errors() {
        let mut doc = SettingsDoc::new(DocKind::Config);
        // Khoá lồng chưa có bất kỳ cấp nào phải từ chối bằng UnknownKey, không tạo rác.
        assert_eq!(doc.set_bool("bo_gu.sai", true), Err(DocError::UnknownKey));
        // Sai kiểu leaf so với schema.
        assert_eq!(doc.set_bool("assist.mode", true), Err(DocError::UnknownKey));
        assert_eq!(doc.set_u32("assist.auto_fix", 1), Err(DocError::UnknownKey));
        // Đi qua leaf đủ dài (`mode` là chuỗi, không chứa `nope`).
        assert_eq!(
            doc.set_str("assist.mode.nope", "x"),
            Err(DocError::UnknownKey)
        );
        assert_eq!(doc.get_str("assist.mode.nope"), None);
        assert_eq!(doc.get_bool("assist"), None);
        assert_eq!(doc.get_str("assist"), None);
        assert_eq!(doc.set_bool("assist", true), Err(DocError::UnknownKey));
        assert_eq!(doc.get_u32("assist.bogus"), None);
        // Cả thay đổi sai này đều phải bị từ chối — file thực chỉ còn mặc định.
        let out: Value = serde_json::from_str(&doc.to_json()).unwrap();
        assert!(
            out.get("assist").is_none(),
            "không được ghi khoá lạ vào file"
        );
        assert_eq!(
            out.as_object().unwrap().len(),
            1,
            "chỉ có config_version được thêm"
        );
    }

    /// Tương thích ngược: JSON có khối `assist` thiếu key con → lấy mặc định;
    /// ghi từng khoá không làm mất key người dùng tự thêm **trong** khối `assist`.
    #[test]
    fn nested_patch_preserves_partial_block_and_extras() {
        let mut doc = SettingsDoc::from_json(
            r#"{"config_version":1,"assist":{"per_app":{"code.exe":false},"custom":9}}"#,
            DocKind::Config,
        );
        assert_eq!(doc.get_str("assist.mode").as_deref(), Some("highlight"));
        assert_eq!(doc.get_u32("assist.display.idle_ms"), Some(1_000));
        doc.set_u32("assist.display.idle_ms", 900).unwrap();
        let out: Value = serde_json::from_str(&doc.to_json()).unwrap();
        assert_eq!(out["assist"]["display"]["idle_ms"], 900);
        // Trừ leaf vừa patch, key con thiếu KHÔNG được nặn vào file — đọc qua get lấy
        // mặc định từ `defaults()`; file ghi tối thiểu như bản cũ (chỉ patch đúng khoá).
        assert!(out["assist"]["display"]
            .get("show_on_sentence_end")
            .is_none());
        assert_eq!(
            out["assist"]["per_app"]["code.exe"], false,
            "per_app phải còn"
        );
        assert_eq!(out["assist"]["custom"], 9, "khoá lạ trong assist phải còn");
        assert!(
            out.get("display").is_none(),
            "không được lồng nhầm cấp trên"
        );
        assert!(parse_config(&doc.to_json()).is_ok());
    }

    /// Giá trị lồng vi phạm schema → BadValue (kèm rollback) qua `parse_config`
    /// chứ không phải kiểm tra kiểu leaf.
    #[test]
    fn nested_schema_violations_rejected() {
        let mut doc = SettingsDoc::new(DocKind::Config);
        assert_eq!(
            doc.set_u32("assist.max_sentence_chars", 0),
            Err(DocError::BadValue)
        );
        assert_eq!(doc.get_u32("assist.max_sentence_chars"), Some(500));
        assert_eq!(
            doc.set_str("assist.mode", "fix_everything"),
            Err(DocError::BadValue)
        );
        assert_eq!(doc.get_str("assist.mode").as_deref(), Some("highlight"));
    }

    #[test]
    fn macros_text_round_trip_through_doc() {
        let mut doc = SettingsDoc::new(DocKind::Config);
        doc.set_macros_text("vn = Việt Nam\ncty = Công ty").unwrap();
        assert_eq!(doc.macros().len(), 2);
        assert_eq!(doc.macros_text(), "vn = Việt Nam\ncty = Công ty\n");
        let err = doc.set_macros_text("oops").unwrap_err();
        assert_eq!(err.line, 1);
        assert_eq!(doc.macros().len(), 2, "lỗi không được xoá bảng cũ");
        let cfg = parse_config(&doc.to_json()).unwrap();
        assert_eq!(cfg.macros[0].expand, "Việt Nam");
    }

    /// UI-MERGE P/N/B: lưu CẢ HAI danh sách (macros + english_words) trong một lần lưu của
    /// cửa sổ 2 tab — đổi một bên không mất bên kia, hủy/lỗi không đổi gì, rỗng xoá sạch,
    /// trùng lặp và ký tự đặc biệt được chuẩn hoá đúng một nguồn (3 OS lưu y hệt nhau).
    #[test]
    fn uimerge_save_both_tables_pnb() {
        let mut doc = SettingsDoc::new(DocKind::Config);
        // P: lưu cả hai
        doc.set_macros_text("vn = Việt Nam\nhd = hợp đồng").unwrap();
        doc.set_english_words_text("Text\nCow\n").unwrap();
        assert_eq!(doc.macros().len(), 2);
        assert_eq!(
            doc.english_words(),
            vec!["text".to_string(), "cow".to_string()]
        );

        // P: đổi một bên, bên kia giữ nguyên
        doc.set_english_words_text("server\nmouse\n").unwrap();
        assert_eq!(doc.macros().len(), 2, "đổi từ EN không được mất gõ tắt");
        assert_eq!(
            doc.english_words(),
            vec!["server".to_string(), "mouse".to_string()]
        );
        doc.set_macros_text("cty = Công ty").unwrap();
        assert_eq!(
            doc.english_words().len(),
            2,
            "đổi gõ tắt không được mất từ EN"
        );

        // N: ô soạn lỗi (macro sai cú pháp) không đổi gì cả
        let before_m = doc.macros_text();
        let before_w = doc.english_words_text();
        assert!(doc.set_macros_text("khong co dau bang").is_err());
        assert_eq!(doc.macros_text(), before_m, "lỗi macro không được đè bảng");
        assert_eq!(doc.english_words_text(), before_w);

        // N/B: rỗng ⇒ xoá sạch danh sách tương ứng, bên kia giữ nguyên
        doc.set_macros_text("").unwrap();
        assert!(doc.macros().is_empty());
        assert_eq!(doc.english_words().len(), 2);
        doc.set_english_words_text("\n  \n# comment\n").unwrap();
        assert!(doc.english_words().is_empty());

        // B: trùng lặp + viết hoa + ký tự đặc biệt ở từ EN bị loại/khử, giữ thứ tự
        doc.set_english_words_text("House\nhouse\nHOUSE\nho use\nte xt\n123\nok\n")
            .unwrap();
        assert_eq!(
            doc.english_words(),
            vec!["house".to_string(), "ok".to_string()]
        );

        // B: macro có ký tự đặc biệt trong nội dung bung ra vẫn hợp lệ
        doc.set_macros_text("bd = Ban dirección — 100% (OK)\n")
            .unwrap();
        assert_eq!(doc.macros().len(), 1);
        assert_eq!(doc.macros()[0].expand, "Ban dirección — 100% (OK)");
    }

    /// U-10 dương: bảng người dùng + khoá lạ được giữ; tuỳ chọn về mặc định.
    #[test]
    fn reset_keys_keeps_user_tables() {
        let src = r#"{"config_version":1,"method":"vni","quick_telex":true,
            "macros":[{"trigger":"a","expand":"b"}],"emoji":[{"trigger":":x","glyph":"❌"}],
            "english_words":["text"],"custom":1}"#;
        let mut doc = SettingsDoc::from_json(src, DocKind::Config);
        doc.reset_keys();
        let cfg = parse_config(&doc.to_json()).unwrap();
        assert_eq!(cfg.method, crate::Method::Telex);
        assert!(!cfg.quick_telex);
        assert_eq!(cfg.macros.len(), 1);
        assert_eq!(cfg.emoji.len(), 1);
        assert_eq!(cfg.english_words, vec!["text".to_owned()]);
        let out: Value = serde_json::from_str(&doc.to_json()).unwrap();
        assert_eq!(out["custom"], 1);
        assert_eq!(out["config_version"], 1);
    }

    /// U-10 (E165) âm: tệp sau khi Mặc định KHÔNG chứa khoá tuỳ chọn nào (không ghi giá trị mặc định sản phẩm).
    #[test]
    fn reset_keys_writes_no_option_keys() {
        let src = r#"{"config_version":1,"method":"vni","quick_telex":true,"free_marking":false,
            "assist":{"mode":"off"},"hotkeys":{"toggle_vi_en":"Ctrl+Shift+Space"},
            "style_profile":{"enabled":false,"decided":true,"words":[{"word":"k","count":2}]}}"#;
        let mut doc = SettingsDoc::from_json(src, DocKind::Config);
        doc.reset_keys();
        let out: Value = serde_json::from_str(&doc.to_json()).unwrap();
        let obj = out.as_object().unwrap();
        for k in ["method", "quick_telex", "free_marking", "assist"] {
            assert!(
                !obj.contains_key(k),
                "khoá {k} phải bị xoá, không ghi mặc định"
            );
        }
        assert!(
            obj.contains_key("hotkeys"),
            "khoá lạ do người dùng tự thêm được giữ (hành vi cũ của nút Mặc định)"
        );
        let sp = obj["style_profile"].as_object().unwrap();
        assert!(!sp.contains_key("enabled") && !sp.contains_key("decided"));
        assert_eq!(sp["words"][0]["word"], "k", "dữ liệu học được giữ");
    }

    /// U-10 (E165) nghiệp vụ: sau Mặc định, mặc định công ty (`policy.defaults`) áp lại cho mọi mục.
    #[test]
    fn reset_keys_lets_company_defaults_apply() {
        let src = r#"{"config_version":1,"method":"vni","suggest":{"enabled":false}}"#;
        let mut doc = SettingsDoc::from_json(src, DocKind::Config);
        doc.reset_keys();
        let pol = crate::policy::Policy::parse(
            r#"{"policy_version":1,"defaults":{"method":"simple_telex","suggest":{"enabled":true}}}"#,
        )
        .unwrap();
        let cfg = crate::policy::parse_config_with_policy(&doc.to_json(), &pol).unwrap();
        assert_eq!(
            cfg.method,
            crate::Method::SimpleTelex,
            "mặc định công ty áp sau Mặc định"
        );
        assert!(cfg.suggest.enabled);
    }

    /// U-10 biên: tệp trống, tệp chưa có khoá nào, state.json, gọi lặp lại — không panic, kết quả như nhau.
    #[test]
    fn reset_keys_boundaries() {
        let mut empty = SettingsDoc::from_json("{}", DocKind::Config);
        empty.reset_keys();
        empty.reset_keys();
        let out: Value = serde_json::from_str(&empty.to_json()).unwrap();
        assert_eq!(out, serde_json::json!({"config_version": 1}));
        let mut st =
            SettingsDoc::from_json(r#"{"global_enabled":false,"apps":{}}"#, DocKind::State);
        st.reset_keys();
        assert_eq!(
            st.get_bool("global_enabled"),
            None,
            "state.json xoá sạch như trước"
        );
    }

    /// U-10: hàm ghi tệp dùng chung (macOS C ABI + Windows) — ghi nguyên tử, giữ dữ liệu, không ghi khoá tuỳ chọn.
    #[test]
    fn reset_config_file_roundtrip() {
        let dir = tmpdir("reset-file");
        let path = dir.join("config.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            &path,
            r#"{"config_version":1,"method":"vni","macros":[{"trigger":"a","expand":"b"}]}"#,
        )
        .unwrap();
        let doc = reset_config_file(&path).unwrap();
        let on_disk: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(on_disk.get("method").is_none());
        assert_eq!(on_disk["macros"][0]["trigger"], "a");
        assert_eq!(
            doc.get_str("method").as_deref(),
            Some("telex"),
            "đọc lại = mặc định"
        );
        // Tệp hỏng ⇒ sao lưu `.bak` rồi ghi tệp sạch (như mọi lần lưu khác).
        std::fs::write(&path, "{ hỏng").unwrap();
        assert!(reset_config_file(&path).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_is_atomic_creates_dirs_and_backs_up_corrupt_file() {
        let dir = tmpdir("save");
        let path = dir.join("sub").join("config.json");
        let mut doc = SettingsDoc::load(&path, DocKind::Config);
        assert!(!doc.was_corrupt(), "file chưa có không phải là hỏng");
        doc.set_bool("auto_capitalize", false).unwrap();
        doc.save(&path).unwrap();
        let back = SettingsDoc::load(&path, DocKind::Config);
        assert_eq!(back.get_bool("auto_capitalize"), Some(false));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }

        std::fs::write(&path, "{ hỏng").unwrap();
        let mut doc = SettingsDoc::load(&path, DocKind::Config);
        assert!(doc.was_corrupt());
        doc.set_str("method", "vni").unwrap();
        doc.save(&path).unwrap();
        let mut bak = path.as_os_str().to_owned();
        bak.push(".bak");
        assert_eq!(
            std::fs::read_to_string(PathBuf::from(bak)).unwrap(),
            "{ hỏng"
        );
        assert_eq!(
            SettingsDoc::load(&path, DocKind::Config)
                .get_str("method")
                .as_deref(),
            Some("vni")
        );
        // Không để lại file tạm. Trên Windows, `.tmp` sau rename có thể còn
        // hiện trong namespace một nhịp khi Defender/indexer giữ handle
        // (audit R2 finding 3 — flake 1/3 lần) → retry trước khi fail.
        let mut leftovers_empty = false;
        for _ in 0..3 {
            leftovers_empty = std::fs::read_dir(path.parent().unwrap())
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
                .count()
                == 0;
            if leftovers_empty {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(leftovers_empty, "atomic_write không được để lại .tmp");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn e230_doc_lai_khi_bi_giu_choc_lat_pnb() {
        use std::io::{Error, ErrorKind};
        let run = |kind: ErrorKind, fails: usize| {
            let mut calls = 0;
            let r = retry_busy(|| {
                calls += 1;
                if calls <= fails {
                    Err(Error::from(kind))
                } else {
                    Ok(7)
                }
            });
            (r.map_err(|e| e.kind()), calls)
        };
        let max = BUSY_RETRY_MS.len() + 1;
        assert_eq!(run(ErrorKind::PermissionDenied, 0), (Ok(7), 1));
        assert_eq!(run(ErrorKind::PermissionDenied, 2), (Ok(7), 3));
        // Biên: lượt cuối còn cứu được; giữ lâu hơn thì trả lỗi, không chờ mãi.
        assert_eq!(run(ErrorKind::PermissionDenied, max - 1), (Ok(7), max));
        assert_eq!(
            run(ErrorKind::PermissionDenied, max),
            (Err(ErrorKind::PermissionDenied), max)
        );
        // Chưa có tệp, sai mã chữ: trả ngay.
        for kind in [ErrorKind::NotFound, ErrorKind::InvalidData] {
            assert_eq!(run(kind, 1), (Err(kind), 1));
        }
    }

    /// E230: đang bị giữ mà nhả trong lúc chờ ⇒ lần lưu đó vẫn thành công.
    #[cfg(windows)]
    #[test]
    fn e230_luu_cho_phan_mem_khac_nha_tep() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("textvn_e230_w_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("state.json");
        std::fs::write(&path, "cũ").unwrap();
        // Cho đọc, không cho đổi tên hay xoá: kiểu phần mềm sao lưu.
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)
            .unwrap();
        assert!(atomic_write(&path, b"x").is_err(), "giữ mãi thì báo lỗi");
        let t = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(30));
            drop(lock);
        });
        atomic_write(&path, "mới".as_bytes()).unwrap();
        t.join().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "mới");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E230: phần mềm khác (diệt virus, sao lưu) đang giữ tệp ⇒ "chưa đọc được", KHÔNG phải "hỏng": lưu lúc đó phải
    /// báo lỗi và để nguyên tệp, không được thay bằng tài liệu gần trống.
    #[cfg(windows)]
    #[test]
    fn e230_tep_dang_bi_khoa_thi_khong_ghi_de() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("textvn_e230_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        let full = r#"{"config_version":1,"method":"vni","macros":[{"trigger":"vn","expand":"Việt Nam"}]}"#;
        std::fs::write(&path, full).unwrap();
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(4) // chỉ cho xoá/đổi tên: đọc bị từ chối, đổi tên vẫn được
            .open(&path)
            .unwrap();
        let old = serde_json::to_string(&crate::Config::default()).unwrap();
        let new = old.replace("\"auto_capitalize\":true", "\"auto_capitalize\":false");
        assert_ne!(old, new);
        assert!(write_config_changes(&path, &old, &new).is_err());
        assert!(reset_config_file(&path).is_err());
        let doc = SettingsDoc::load(&path, DocKind::Config);
        assert!(doc.is_unreadable() && !doc.was_corrupt());
        drop(lock);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), full);
        assert!(!dir.join("config.json.bak").exists());
        // Hết khoá ⇒ lưu bình thường, các mục khác còn nguyên.
        write_config_changes(&path, &old, &new).unwrap();
        let doc = SettingsDoc::load(&path, DocKind::Config);
        assert_eq!(doc.get_str("method").as_deref(), Some("vni"));
        assert_eq!(doc.get_bool("auto_capitalize"), Some(false));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn schema_invalid_config_counts_as_corrupt() {
        let doc =
            SettingsDoc::from_json(r#"{"config_version":1,"method":"dvorak"}"#, DocKind::Config);
        assert!(doc.was_corrupt());
        let doc = SettingsDoc::from_json("[1,2]", DocKind::State);
        assert!(doc.was_corrupt());
    }

    #[test]
    fn clear_learned_removes_words_corrections_rsi_and_rejections() {
        let src = r#"{"config_version":1,"style_profile":{"enabled":true,"words":[{"word":"a","count":2}],"corrections":[],"rejections":[{"context":"rele","candidate":"release","penalty":5}],"rsi":{"keys_typed":10,"accepts":1,"chars_saved":3}}}"#;
        let mut doc = SettingsDoc::from_json(src, DocKind::Config);
        doc.set_bool("style_profile.clear_learned", true).unwrap();
        let out: Value = serde_json::from_str(&doc.to_json()).unwrap();
        assert_eq!(out["style_profile"]["words"], serde_json::json!([]));
        assert_eq!(out["style_profile"]["corrections"], serde_json::json!([]));
        assert!(out["style_profile"].get("rsi").is_none());
        assert!(out["style_profile"].get("rejections").is_none());
    }

    /// ENT-POLICY-1 (E171): `value_with_policy` theo đúng thứ tự
    /// `schema_defaults <- policy.defaults <- user <- policy.locked`, kể cả khoá ảo `style_profile.effective_enabled`,
    /// và từ chối khoá lạ bằng `None`.
    #[test]
    fn ent_policy_e171_doc_value_with_policy_order() {
        let pol = crate::policy::Policy::parse(
            r#"{"policy_version":1,"defaults":{"method":"vni","assist":{"mode":"off","display":{"idle_ms":1500}},"style_profile":{"enabled":false}},"locked":{"math":{"enabled":false},"bogus_key":true}}"#,
        )
        .unwrap();
        let doc =
            SettingsDoc::from_json(r#"{"config_version":1,"method":"viqr"}"#, DocKind::Config);

        // User đã đặt method => giữ user override trên policy.defaults
        assert_eq!(
            doc.value_with_policy("method", Some(&pol))
                .and_then(|v| v.as_str().map(str::to_string))
                .as_deref(),
            Some("viqr")
        );
        // User chưa đặt => lấy policy.defaults (cả đường lồng 3 cấp)
        assert_eq!(
            doc.value_with_policy("assist.mode", Some(&pol))
                .and_then(|v| v.as_str().map(str::to_string))
                .as_deref(),
            Some("off")
        );
        assert_eq!(
            doc.value_with_policy("assist.display.idle_ms", Some(&pol))
                .and_then(|v| v.as_u64()),
            Some(1500)
        );
        // Virtual key style_profile.effective_enabled nhận policy.defaults ("enabled": false -> decided: true)
        assert_eq!(
            doc.value_with_policy("style_profile.effective_enabled", Some(&pol))
                .and_then(|v| v.as_bool()),
            Some(false)
        );
        // Khoá bị locked => policy.locked thắng cả user lẫn default
        let mut doc_math = SettingsDoc::from_json(
            r#"{"config_version":1,"math":{"enabled":true}}"#,
            DocKind::Config,
        );
        assert_eq!(
            doc_math
                .value_with_policy("math.enabled", Some(&pol))
                .and_then(|v| v.as_bool()),
            Some(false)
        );
        // Âm: khoá không thuộc schema kể cả nằm trong policy => None
        assert_eq!(doc_math.value_with_policy("bogus_key", Some(&pol)), None);
        doc_math.set_bool("quick_telex", true).unwrap();
        assert_eq!(
            doc_math
                .value_with_policy("quick_telex", Some(&pol))
                .and_then(|v| v.as_bool()),
            Some(true)
        );
    }
}
