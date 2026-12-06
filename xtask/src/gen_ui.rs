// SPDX-License-Identifier: GPL-3.0-or-later
//! SF-9 (P0-6 §5b, G22) — `cargo xtask gen-ui` / `check-ui`: MỘT nguồn chữ UI
//! (`data/ui/strings.toml`) sinh mã cho 3 lớp UI native:
//!
//! - `tray/src/ui_strings_generated.rs`            (Windows — Win32)
//! - `adapters/linux-common/include/ui_strings_generated.h` (Linux — GTK settings + IBus/Fcitx5, macro để
//!   ghép chuỗi lúc biên dịch)
//! - `adapters/macos-app/Sources/TextVNAppLib/UiStringsGenerated.swift` (macOS — SwiftUI/AppKit) và
//!   `adapters/macos-imk/Sources/IMKLib/UiStringsGenerated.swift` (IMK — package riêng, cùng nội dung)
//!
//! `check-ui` (preflight + ci-shared) không ghi file: bản sinh lệch nguồn ⇒ exit 1. Thêm gate
//! **không chép tay**: mã viết tay của 3 lớp UI không được chứa lại literal `"<chữ>"` của bất kỳ
//! mục nào — chữ chung chỉ sống ở nguồn TOML (thay test parity `include_str!` cũ).

use std::path::Path;

use crate::check_mac_targets::{self, Json};
use crate::toml::{self, Value};

const SRC: &str = "data/ui/strings.toml";
const MODEL_SRC: &str = "data/ui/settings_model.toml";
const SCHEMA_SRC: &str = "schemas/config.v1.schema.json";
const OUT_RUST: &str = "tray/src/ui_strings_generated.rs";
/// U-1: crate `windows-tsf` (popup ghost/overlay/emoji) dùng cùng danh mục — cùng nội dung với `OUT_RUST`.
const OUT_RUST_TSF: &str = "adapters/windows-tsf/src/ui_strings_generated.rs";
/// MỘT header C cho cả `linux-settings` (GTK) lẫn `linux-common` (IBus/Fcitx5) — `linux-settings`
/// đã có `linux-common/include` trong include path (SF-7: nhãn nhóm Emoji dùng ở IBus/Fcitx5).
const OUT_C: &str = "adapters/linux-common/include/ui_strings_generated.h";
const OUT_SWIFT: &str = "adapters/macos-app/Sources/TextVNAppLib/UiStringsGenerated.swift";
/// macOS IMK là package Swift riêng (`adapters/macos-imk`) ⇒ cùng nội dung, đích thứ hai.
const OUT_SWIFT_IMK: &str = "adapters/macos-imk/Sources/IMKLib/UiStringsGenerated.swift";

/// Thư mục mã UI viết tay (quét gate "không chép tay") + đuôi tệp.
const HAND_WRITTEN: [(&str, &[&str]); 6] = [
    ("tray/src", &["rs"]),
    ("adapters/windows-tsf/src", &["rs"]),
    ("adapters/linux-settings/src", &["c", "h"]),
    ("adapters/macos-app/Sources", &["swift"]),
    ("adapters/linux-common/src", &["c", "h"]),
    ("adapters/macos-imk/Sources", &["swift"]),
];

/// Mô tả trợ lý phải vừa MỘT dòng (yêu cầu chủ repo 0.2.76).
const ONE_LINE_IDS: [&str; 1] = ["assist_mode_hints"];
const ONE_LINE_MAX: usize = 55;

const SPDX_KEY: &str = "SPDX-License-Identifier";
const LICENSE: &str = "GPL-3.0-or-later";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiValue {
    One(String),
    List(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiString {
    pub id: String,
    pub value: UiValue,
}

impl UiString {
    fn texts(&self) -> Vec<&str> {
        match &self.value {
            UiValue::One(s) => vec![s.as_str()],
            UiValue::List(v) => v.iter().map(String::as_str).collect(),
        }
    }
}

fn check_text(id: &str, s: &str) -> Result<(), String> {
    if s.is_empty() {
        return Err(format!("`{id}`: chữ rỗng"));
    }
    // Chỉ cho phép 2 escape GIỐNG HỆT nhau ở Rust/C/Swift: `\n` (xuống dòng) và `\\` (một dấu gạch chéo ngược).
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        let bad = match c {
            '"' => true,
            '\\' => !matches!(it.next(), Some('n' | '\\')),
            c => c.is_control(),
        };
        if bad {
            return Err(format!(
                "`{id}`: ký tự {c:?} không được phép (escape khác nhau giữa Rust/C/Swift; chỉ cho `\\n` và `\\\\`)"
            ));
        }
    }
    Ok(())
}

/// Đọc + kiểm nguồn: id snake_case, mục đơn không trùng, danh sách liền 0..n-1, chữ hợp lệ.
pub fn parse(input: &str) -> Result<Vec<UiString>, String> {
    let doc = toml::parse(input)?;
    let mut out: Vec<UiString> = Vec::new();
    let mut lists: Vec<(String, Vec<(i64, String)>)> = Vec::new();
    for t in doc.array("string")? {
        for k in t.values.keys() {
            if !matches!(k.as_str(), "id" | "index" | "vi") {
                return Err(format!("[[string]] khoá lạ `{k}`"));
            }
        }
        let id = t.str("id")?;
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            || id.starts_with(|c: char| c.is_ascii_digit())
        {
            return Err(format!("id `{id}` phải là snake_case ASCII"));
        }
        let vi = t.str("vi")?;
        check_text(&id, &vi)?;
        match t.values.get("index") {
            None => {
                if out.iter().any(|u| u.id == id) || lists.iter().any(|(l, _)| *l == id) {
                    return Err(format!("id `{id}` trùng"));
                }
                out.push(UiString {
                    id,
                    value: UiValue::One(vi),
                });
            }
            Some(Value::Int(i)) => {
                if out
                    .iter()
                    .any(|u| u.id == id && matches!(u.value, UiValue::One(_)))
                {
                    return Err(format!("id `{id}` vừa là mục đơn vừa là danh sách"));
                }
                match lists.iter_mut().find(|(l, _)| *l == id) {
                    Some((_, items)) => items.push((*i, vi)),
                    None => {
                        // Giữ chỗ theo thứ tự xuất hiện; điền thật sau khi gom đủ phần tử.
                        out.push(UiString {
                            id: id.clone(),
                            value: UiValue::List(Vec::new()),
                        });
                        lists.push((id, vec![(*i, vi)]));
                    }
                }
            }
            Some(other) => return Err(format!("`{id}`: index phải là số nguyên, thấy {other:?}")),
        }
    }
    for (id, mut items) in lists {
        items.sort_by_key(|(i, _)| *i);
        for (want, (got, _)) in items.iter().enumerate() {
            if *got != want as i64 {
                return Err(format!(
                    "danh sách `{id}`: index phải liền 0..{} (thiếu/trùng ở {want})",
                    items.len() - 1
                ));
            }
        }
        let v: Vec<String> = items.into_iter().map(|(_, s)| s).collect();
        let slot = out.iter_mut().find(|u| u.id == id).expect("giữ chỗ ở trên");
        slot.value = UiValue::List(v);
    }
    for id in ONE_LINE_IDS {
        if let Some(u) = out.iter().find(|u| u.id == id) {
            for s in u.texts() {
                if s.chars().count() > ONE_LINE_MAX {
                    return Err(format!(
                        "`{id}`: `{s}` dài {} > {ONE_LINE_MAX} ký tự — phải vừa MỘT dòng",
                        s.chars().count()
                    ));
                }
            }
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingKind {
    Bool,
    Enum,
    U32,
}

impl SettingKind {
    fn as_str(&self) -> &'static str {
        match self {
            SettingKind::Bool => "bool",
            SettingKind::Enum => "enum",
            SettingKind::U32 => "u32",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingDefault {
    Bool(bool),
    Str(String),
    U32(u32),
}

impl SettingDefault {
    fn as_literal(&self) -> String {
        match self {
            SettingDefault::Bool(b) => b.to_string(),
            SettingDefault::Str(s) => s.clone(),
            SettingDefault::U32(n) => n.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingGroup {
    pub id: String,
    pub label_vi: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingSpec {
    pub id: String,
    pub group: String,
    pub config_key: String,
    pub kind: SettingKind,
    pub values: Vec<String>,
    pub default: SettingDefault,
    pub depends_on: Option<String>,
    /// Id danh sách trong `strings.toml` hiển thị theo từng giá trị (nhãn, dòng gợi ý…) — độ dài
    /// phải bằng `values` (kiểm ở [`verify_labels`]); chỉ cho `enum`.
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsModel {
    pub groups: Vec<SettingGroup>,
    pub settings: Vec<SettingSpec>,
}

fn check_snake_id(id: &str, what: &str) -> Result<(), String> {
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        || id.starts_with(|c: char| c.is_ascii_digit())
    {
        return Err(format!("{what} `{id}` phải là snake_case ASCII"));
    }
    Ok(())
}

pub fn parse_settings_model(input: &str) -> Result<SettingsModel, String> {
    let doc = toml::parse(input)?;
    let mut groups: Vec<SettingGroup> = Vec::new();
    for g in doc.array("group")? {
        for k in g.values.keys() {
            if !matches!(k.as_str(), "id" | "label_vi") {
                return Err(format!("[[group]] khoá lạ `{k}`"));
            }
        }
        let id = g.str("id")?;
        check_snake_id(&id, "group id")?;
        if groups.iter().any(|x| x.id == id) {
            return Err(format!("group id `{id}` trùng"));
        }
        let label_vi = g.str("label_vi")?;
        check_text(&id, &label_vi)?;
        groups.push(SettingGroup { id, label_vi });
    }

    let mut settings: Vec<SettingSpec> = Vec::new();
    for s in doc.array("setting")? {
        for k in s.values.keys() {
            if !matches!(
                k.as_str(),
                "id" | "group"
                    | "config_key"
                    | "kind"
                    | "values"
                    | "default"
                    | "depends_on"
                    | "labels"
            ) {
                return Err(format!("[[setting]] khoá lạ `{k}`"));
            }
        }
        let id = s.str("id")?;
        check_snake_id(&id, "setting id")?;
        if settings.iter().any(|x| x.id == id) {
            return Err(format!("setting id `{id}` trùng"));
        }
        let group = s.str("group")?;
        if !groups.iter().any(|g| g.id == group) {
            return Err(format!(
                "`{id}`: group `{group}` chưa khai báo trong [[group]]"
            ));
        }
        let config_key = s.str("config_key")?;
        if config_key.is_empty()
            || config_key
                .split('.')
                .any(|seg| seg.is_empty() || seg.contains('"'))
        {
            return Err(format!("`{id}`: config_key `{config_key}` không hợp lệ"));
        }
        let kind_str = s.str("kind")?;
        let kind = match kind_str.as_str() {
            "bool" => SettingKind::Bool,
            "enum" => SettingKind::Enum,
            "u32" => SettingKind::U32,
            _ => return Err(format!("`{id}`: kind `{kind_str}` lạ (chỉ bool/enum/u32)")),
        };
        let values = match s.values.get("values") {
            Some(_) => s.str_list("values")?,
            None => Vec::new(),
        };
        for v in &values {
            check_text(&id, v)?;
        }
        let def_val = s.get("default")?;
        let default = match (&kind, def_val) {
            (SettingKind::Bool, Value::Bool(b)) => {
                if !values.is_empty() {
                    return Err(format!("`{id}`: bool không dùng `values`"));
                }
                SettingDefault::Bool(*b)
            }
            (SettingKind::Enum, Value::Str(sv)) => {
                if values.is_empty() {
                    return Err(format!("`{id}`: enum thiếu `values`"));
                }
                if !values.iter().any(|v| v == sv) {
                    return Err(format!(
                        "`{id}`: default `{sv}` không nằm trong `values` {values:?}"
                    ));
                }
                check_text(&id, sv)?;
                SettingDefault::Str(sv.clone())
            }
            (SettingKind::U32, Value::Int(iv)) => {
                if !values.is_empty() {
                    return Err(format!("`{id}`: u32 không dùng `values`"));
                }
                if *iv < 0 || *iv > u32::MAX as i64 {
                    return Err(format!("`{id}`: u32 default `{iv}` ngoài miền"));
                }
                SettingDefault::U32(*iv as u32)
            }
            (k, other) => {
                return Err(format!(
                    "`{id}`: default {other:?} không khớp kind `{}`",
                    k.as_str()
                ))
            }
        };
        let depends_on = match s.values.get("depends_on") {
            Some(v) => {
                let d = v.as_str()?.to_string();
                check_text(&id, &d)?;
                Some(d)
            }
            None => None,
        };
        let labels = match s.values.get("labels") {
            Some(_) if kind != SettingKind::Enum => {
                return Err(format!("`{id}`: `labels` chỉ dùng cho kind `enum`"));
            }
            Some(_) => s.str_list("labels")?,
            None => Vec::new(),
        };
        settings.push(SettingSpec {
            id,
            group,
            config_key,
            kind,
            values,
            default,
            depends_on,
            labels,
        });
    }

    Ok(SettingsModel { groups, settings })
}

fn schema_prop<'a>(root: &'a Json, dot_key: &str) -> Result<&'a Json, String> {
    let mut node = root;
    for seg in dot_key.split('.') {
        node = node
            .get("properties")
            .and_then(|p| p.get(seg))
            .ok_or_else(|| format!("schema thiếu `properties.{seg}` cho khoá `{dot_key}`"))?;
    }
    Ok(node)
}

/// Mỗi danh sách `labels` khai báo cho một cài đặt enum phải tồn tại trong `strings.toml`, là
/// danh sách, và có ĐÚNG số phần tử bằng `values` — thiếu một nhãn = combo Windows lệch giá trị,
/// SwiftUI `UiStrings.x[i]` crash lúc chạy (audit SF-9, claude-opus-7e41b2d9).
pub fn verify_labels(model: &SettingsModel, items: &[UiString]) -> Result<(), String> {
    for spec in &model.settings {
        for lid in &spec.labels {
            let item = items.iter().find(|u| u.id == *lid).ok_or_else(|| {
                format!("`{}`: labels `{lid}` không có trong strings.toml", spec.id)
            })?;
            match &item.value {
                UiValue::List(v) if v.len() == spec.values.len() => {}
                UiValue::List(v) => {
                    return Err(format!(
                        "`{}`: labels `{lid}` có {} mục != {} values {:?}",
                        spec.id,
                        v.len(),
                        spec.values.len(),
                        spec.values
                    ))
                }
                UiValue::One(_) => {
                    return Err(format!("`{}`: labels `{lid}` phải là danh sách", spec.id))
                }
            }
        }
    }
    Ok(())
}

pub fn verify_against_schema(model: &SettingsModel, schema_text: &str) -> Result<(), String> {
    let schema = check_mac_targets::parse_json(schema_text)
        .map_err(|e| format!("parse {SCHEMA_SRC}: {e}"))?;
    for spec in &model.settings {
        let prop = schema_prop(&schema, &spec.config_key)?;
        match spec.kind {
            SettingKind::Bool => {
                let ty = prop.get("type").and_then(Json::as_str);
                if ty != Some("boolean") {
                    return Err(format!(
                        "`{}`: schema type={ty:?} != `boolean`",
                        spec.config_key
                    ));
                }
                let sd = prop.get("default").and_then(Json::as_bool).ok_or_else(|| {
                    format!("`{}`: schema thiếu `default` boolean", spec.config_key)
                })?;
                if SettingDefault::Bool(sd) != spec.default {
                    return Err(format!(
                        "`{}`: default model `{}` != schema `{sd}`",
                        spec.config_key,
                        spec.default.as_literal()
                    ));
                }
            }
            SettingKind::Enum => {
                let enum_arr = prop
                    .get("enum")
                    .and_then(Json::as_arr)
                    .ok_or_else(|| format!("`{}`: schema thiếu `enum`", spec.config_key))?;
                let schema_vals: Vec<String> = enum_arr
                    .iter()
                    .map(|j| {
                        j.as_str().map(str::to_string).ok_or_else(|| {
                            format!("`{}`: phần tử enum không phải chuỗi", spec.config_key)
                        })
                    })
                    .collect::<Result<_, _>>()?;
                if schema_vals != spec.values {
                    return Err(format!(
                        "`{}`: values model {:?} != schema {:?}",
                        spec.config_key, spec.values, schema_vals
                    ));
                }
                let sd = prop.get("default").and_then(Json::as_str).ok_or_else(|| {
                    format!("`{}`: schema thiếu `default` string", spec.config_key)
                })?;
                if spec.default != SettingDefault::Str(sd.to_string()) {
                    return Err(format!(
                        "`{}`: default model `{}` != schema `{sd}`",
                        spec.config_key,
                        spec.default.as_literal()
                    ));
                }
            }
            SettingKind::U32 => {
                let ty = prop.get("type").and_then(Json::as_str);
                if ty != Some("integer") {
                    return Err(format!(
                        "`{}`: schema type={ty:?} != `integer`",
                        spec.config_key
                    ));
                }
                let sd = prop.get("default").and_then(Json::as_num).ok_or_else(|| {
                    format!("`{}`: schema thiếu `default` integer", spec.config_key)
                })?;
                if sd < 0.0 || sd.fract() != 0.0 || sd > u32::MAX as f64 {
                    return Err(format!(
                        "`{}`: schema default `{sd}` không phải u32",
                        spec.config_key
                    ));
                }
                if spec.default != SettingDefault::U32(sd as u32) {
                    return Err(format!(
                        "`{}`: default model `{}` != schema `{}`",
                        spec.config_key,
                        spec.default.as_literal(),
                        sd as u32
                    ));
                }
            }
        }
    }
    Ok(())
}

fn upper(id: &str) -> String {
    id.to_ascii_uppercase()
}

fn camel(id: &str) -> String {
    let mut out = String::new();
    for (i, part) in id.split('_').enumerate() {
        if i == 0 {
            out.push_str(part);
        } else {
            let mut cs = part.chars();
            if let Some(f) = cs.next() {
                out.push(f.to_ascii_uppercase());
                out.push_str(cs.as_str());
            }
        }
    }
    out
}

/// U-1: hàm thay chỗ giữ `{ten}` trong chữ có tham số — sinh cùng danh mục để 3 hệ điều hành không tự viết lại.
/// Chỗ giữ lạ để nguyên; tham số thừa bỏ qua.
const RUST_FMT_HELPER: &str = r#"
/// Thay chỗ giữ `{ten}` trong chữ có tham số: `ui_fmt(CHU, &[("ten", "An")])`.
pub fn ui_fmt(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = template.to_string();
    for (k, v) in args {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}
"#;

const SWIFT_FMT_HELPER: &str = r#"    /// Thay chỗ giữ `{ten}` trong chữ có tham số: `UiStrings.fmt(chu, ["ten": "An"])`.
    static func fmt(_ template: String, _ args: [String: String]) -> String {
        var out = template
        for (k, v) in args { out = out.replacingOccurrences(of: "{\(k)}", with: v) }
        return out
    }

"#;

const C_FMT_HELPER: &str = r#"
#include <stdarg.h>
#include <stddef.h>
#include <string.h>

/* Thay chỗ giữ `{ten}` trong chữ có tham số: tv_ui_fmt(out, cap, TV_UI_X, "ten", giatri, ..., NULL).
 * Chỗ giữ lạ để nguyên, tham số thừa bỏ qua, luôn kết thúc NUL; trả độ dài đã ghi. */
static inline size_t tv_ui_fmt(char *out, size_t cap, const char *tpl, ...) {
    size_t n = 0;
    if (cap == 0) return 0;
    while (*tpl && n + 1 < cap) {
        if (*tpl == '{') {
            const char *end = strchr(tpl, '}');
            if (end) {
                size_t klen = (size_t)(end - tpl - 1);
                const char *val = NULL;
                va_list ap;
                va_start(ap, tpl);
                for (const char *k = va_arg(ap, const char *); k; k = va_arg(ap, const char *)) {
                    const char *v = va_arg(ap, const char *);
                    if (strlen(k) == klen && strncmp(k, tpl + 1, klen) == 0) { val = v; break; }
                }
                va_end(ap);
                if (val) {
                    for (; *val && n + 1 < cap; ++val) out[n++] = *val;
                    tpl = end + 1;
                    continue;
                }
            }
        }
        out[n++] = *tpl++;
    }
    out[n] = '\0';
    return n;
}
"#;

fn header(line_comment: &str, digest: u64) -> String {
    format!(
        "{c} {SPDX_KEY}: {LICENSE}\n\
         {c} == GENERATED FILE — KHÔNG SỬA TAY ==\n\
         {c} Nguồn: {SRC} + {MODEL_SRC} (digest FNV-1a 64 = 0x{digest:016x}) · sinh bằng `cargo xtask gen-ui` (SF-9, P0-6 §5b).\n\
         {c} Đổi chữ/cài đặt: sửa nguồn TOML rồi chạy lại `cargo xtask gen-ui`; `cargo xtask check-ui` (CI) fail nếu lệch.\n",
        c = line_comment
    )
}

fn push_rust_str_array(s: &mut String, name: &str, v: &[String]) {
    let inline = v
        .iter()
        .map(|x| format!("\"{x}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let single = format!("pub const {name}: [&str; {}] = [{inline}];", v.len());
    if single.chars().count() <= 100 {
        s.push_str(&single);
        s.push('\n');
    } else {
        s.push_str(&format!("pub const {name}: [&str; {}] = [\n", v.len()));
        for x in v {
            s.push_str(&format!("    \"{x}\",\n"));
        }
        s.push_str("];\n");
    }
}

pub fn render_rust(items: &[UiString], model: &SettingsModel, digest: u64) -> String {
    let mut s = header("//", digest);
    s.push_str(
        "//! Chữ UI & mô hình cài đặt dùng chung Windows/Linux/macOS (G22) — chỉ NỘI DUNG; vẽ UI vẫn native.\n",
    );
    s.push_str("#![allow(dead_code)]\n");
    s.push_str(RUST_FMT_HELPER);
    for u in items {
        s.push('\n');
        match &u.value {
            UiValue::One(v) => {
                let single = format!("pub const {}: &str = \"{v}\";", upper(&u.id));
                if single.chars().count() > 100 {
                    s.push_str(&format!(
                        "pub const {}: &str =\n    \"{v}\";\n",
                        upper(&u.id)
                    ));
                } else {
                    s.push_str(&single);
                    s.push('\n');
                }
            }
            UiValue::List(v) => push_rust_str_array(&mut s, &upper(&u.id), v),
        }
    }
    for spec in &model.settings {
        if spec.kind == SettingKind::Enum {
            s.push('\n');
            let name = format!("{}_VALUES", upper(&spec.id));
            push_rust_str_array(&mut s, &name, &spec.values);
        } else if spec.id == "assist_idle_ms" {
            if let SettingDefault::U32(n) = spec.default {
                s.push_str(&format!("\npub const ASSIST_IDLE_MS_DEFAULT: u32 = {n};\n"));
            }
        }
    }
    s.push_str(
        "\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct UiSettingSpec {\n    pub id: &'static str,\n    pub group: &'static str,\n    pub config_key: &'static str,\n    pub kind: &'static str,\n    pub default_val: &'static str,\n    pub depends_on: &'static str,\n}\n",
    );
    s.push_str(&format!(
        "\npub const SETTINGS_MODEL: [UiSettingSpec; {}] = [\n",
        model.settings.len()
    ));
    for spec in &model.settings {
        let dep = spec.depends_on.as_deref().unwrap_or("");
        s.push_str(&format!(
            "    UiSettingSpec {{\n        id: \"{}\",\n        group: \"{}\",\n        config_key: \"{}\",\n        kind: \"{}\",\n        default_val: \"{}\",\n        depends_on: \"{dep}\",\n    }},\n",
            spec.id,
            spec.group,
            spec.config_key,
            spec.kind.as_str(),
            spec.default.as_literal(),
        ));
    }
    s.push_str("];\n");
    s
}

pub fn render_c(items: &[UiString], model: &SettingsModel, digest: u64) -> String {
    let mut s = header("//", digest);
    s.push_str(
        "/* Chữ UI & mô hình cài đặt dùng chung Windows/Linux/macOS (G22). Macro chuỗi/giá trị\n \
         * (vd `TV_UI_ABOUT_TAGLINE \"\\n\\n\" TV_UI_ABOUT_DETAILS_0`) — không thêm tệp .c vào build. */\n",
    );
    s.push_str("#ifndef TEXTVN_UI_STRINGS_GENERATED_H\n#define TEXTVN_UI_STRINGS_GENERATED_H\n");
    s.push_str(C_FMT_HELPER);
    for u in items {
        s.push('\n');
        let name = format!("TV_UI_{}", upper(&u.id));
        match &u.value {
            UiValue::One(v) => s.push_str(&format!("#define {name} \"{v}\"\n")),
            UiValue::List(v) => {
                s.push_str(&format!("#define {name}_COUNT {}\n", v.len()));
                for (i, x) in v.iter().enumerate() {
                    s.push_str(&format!("#define {name}_{i} \"{x}\"\n"));
                }
            }
        }
    }
    for spec in &model.settings {
        if spec.kind == SettingKind::Enum {
            let name = format!("TV_UI_{}_VALUES", upper(&spec.id));
            s.push_str(&format!("\n#define {name}_COUNT {}\n", spec.values.len()));
            for (i, x) in spec.values.iter().enumerate() {
                s.push_str(&format!("#define {name}_{i} \"{x}\"\n"));
            }
        } else if spec.id == "assist_idle_ms" {
            if let SettingDefault::U32(n) = spec.default {
                s.push_str(&format!("\n#define TV_UI_ASSIST_IDLE_MS_DEFAULT {n}\n"));
            }
        }
    }
    s.push_str(&format!(
        "\n#define TV_UI_SETTINGS_MODEL_COUNT {}\n",
        model.settings.len()
    ));
    s.push_str("\n#endif /* TEXTVN_UI_STRINGS_GENERATED_H */\n");
    s
}

pub fn render_swift(items: &[UiString], model: &SettingsModel, digest: u64) -> String {
    let mut s = header("//", digest);
    s.push_str(
        "\n/// Chữ UI & mô hình cài đặt dùng chung Windows/Linux/macOS (G22) — chỉ NỘI DUNG; vẽ UI vẫn native.\n",
    );
    s.push_str("enum UiStrings {\n");
    s.push_str(SWIFT_FMT_HELPER);
    for (n, u) in items.iter().enumerate() {
        if n > 0 {
            s.push('\n');
        }
        match &u.value {
            UiValue::One(v) => s.push_str(&format!("    static let {} = \"{v}\"\n", camel(&u.id))),
            UiValue::List(v) => {
                s.push_str(&format!("    static let {}: [String] = [\n", camel(&u.id)));
                for x in v {
                    s.push_str(&format!("        \"{x}\",\n"));
                }
                s.push_str("    ]\n");
            }
        }
    }
    s.push_str("}\n\n");
    s.push_str("struct UiSettingSpec: Equatable {\n");
    s.push_str("    let id: String\n    let group: String\n    let configKey: String\n    let kind: String\n    let defaultVal: String\n    let dependsOn: String\n}\n\n");
    s.push_str("enum UiSettingsModel {\n");
    for spec in &model.settings {
        if spec.kind == SettingKind::Enum {
            let list = spec
                .values
                .iter()
                .map(|v| format!("\"{v}\""))
                .collect::<Vec<_>>()
                .join(", ");
            s.push_str(&format!(
                "    static let {}Values: [String] = [{list}]\n",
                camel(&spec.id)
            ));
        } else if spec.id == "assist_idle_ms" {
            if let SettingDefault::U32(n) = spec.default {
                s.push_str(&format!("    static let assistIdleMsDefault: Int = {n}\n"));
            }
        }
    }
    s.push_str("    static let settingsModel: [UiSettingSpec] = [\n");
    for spec in &model.settings {
        let dep = spec.depends_on.as_deref().unwrap_or("");
        s.push_str(&format!(
            "        UiSettingSpec(id: \"{}\", group: \"{}\", configKey: \"{}\", kind: \"{}\", defaultVal: \"{}\", dependsOn: \"{dep}\"),\n",
            spec.id,
            spec.group,
            spec.config_key,
            spec.kind.as_str(),
            spec.default.as_literal(),
        ));
    }
    s.push_str("    ]\n}\n");
    s
}

fn is_generated(rel: &str) -> bool {
    rel == OUT_RUST
        || rel == OUT_RUST_TSF
        || rel == OUT_C
        || rel == OUT_SWIFT
        || rel == OUT_SWIFT_IMK
}

fn strip_comments(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let mut chunk_start = 0;
    while i < b.len() {
        // Chuỗi thường `"..."` (giữ escape `\"` và `\\`).
        if b[i] == b'"' {
            i += 1;
            while i < b.len() {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 2;
                } else if b[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        // Chuỗi thô Rust `r#"..."#` (chỉ khi đứng riêng, không nằm cuối identifier).
        if b[i] == b'r' && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) {
            let mut k = 0;
            while i + 1 + k < b.len() && b[i + 1 + k] == b'#' {
                k += 1;
            }
            if i + 1 + k < b.len() && b[i + 1 + k] == b'"' {
                i += 2 + k;
                while i < b.len() {
                    if b[i] == b'"'
                        && i + k < b.len()
                        && b[i + 1..=i + k].iter().all(|c| *c == b'#')
                    {
                        i += 1 + k;
                        break;
                    }
                    i += 1;
                }
                continue;
            }
        }
        // Chú thích dòng `// ...`.
        if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            out.push_str(&src[chunk_start..i]);
            i += 2;
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            chunk_start = i;
            continue;
        }
        // Chú thích khối `/* ... */`.
        if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
            out.push_str(&src[chunk_start..i]);
            out.push(' ');
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(b.len());
            chunk_start = i;
            continue;
        }
        i += 1;
    }
    out.push_str(&src[chunk_start..]);
    out
}

/// Gate "không chép tay": trả `tệp: "chữ"` cho mỗi literal trùng nguồn trong mã UI viết tay
/// (bỏ qua chú thích `//`/`/* */` và nhãn đơn rất ngắn < 4 ký tự không khoảng trắng như "VNI"/"Tắt").
pub fn hand_copies(root: &Path, items: &[UiString]) -> Result<Vec<String>, String> {
    let mut bad = Vec::new();
    for (dir, exts) in HAND_WRITTEN {
        let mut stack = vec![root.join(dir)];
        while let Some(d) = stack.pop() {
            let rd = std::fs::read_dir(&d).map_err(|e| format!("đọc {}: {e}", d.display()))?;
            for e in rd {
                let p = e.map_err(|e| e.to_string())?.path();
                if p.is_dir() {
                    stack.push(p);
                    continue;
                }
                let Some(ext) = p.extension().and_then(|x| x.to_str()) else {
                    continue;
                };
                if !exts.contains(&ext) {
                    continue;
                }
                let rel = p
                    .strip_prefix(root)
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .replace('\\', "/");
                if is_generated(&rel) {
                    continue;
                }
                let raw = std::fs::read_to_string(&p).map_err(|e| format!("đọc {rel}: {e}"))?;
                let text = strip_comments(&raw);
                for u in items {
                    for t in u.texts() {
                        // Một TỪ ngắn (`VNI`, `Tắt`…) dễ trùng nghĩa khác ⇒ bỏ qua; glyph ngắn KHÔNG có chữ
                        // cái (biểu tượng nhóm Emoji `🕒`…) thì đặc trưng ⇒ vẫn bắt (SF-7, E99).
                        if !t.contains(' ')
                            && t.chars().count() < 4
                            && t.chars().any(char::is_alphabetic)
                        {
                            continue;
                        }
                        if text.contains(&format!("\"{t}\"")) {
                            bad.push(format!("{rel}: \"{t}\" (id `{}`)", u.id));
                        }
                    }
                }
            }
        }
    }
    bad.sort();
    Ok(bad)
}

pub fn run(write: bool) -> Result<(), String> {
    let root = crate::assist_tools::repo_root();
    let src = std::fs::read_to_string(root.join(SRC))
        .map_err(|e| format!("đọc {SRC}: {e}"))?
        .replace("\r\n", "\n");
    let model_src = std::fs::read_to_string(root.join(MODEL_SRC))
        .map_err(|e| format!("đọc {MODEL_SRC}: {e}"))?
        .replace("\r\n", "\n");
    let schema_src = std::fs::read_to_string(root.join(SCHEMA_SRC))
        .map_err(|e| format!("đọc {SCHEMA_SRC}: {e}"))?;
    let items = parse(&src)?;
    let model = parse_settings_model(&model_src)?;
    verify_against_schema(&model, &schema_src)?;
    verify_labels(&model, &items)?;
    let combined = format!("{src}\n---\n{model_src}");
    let digest = toml::digest(combined.as_bytes());
    let outs = [
        (OUT_RUST, render_rust(&items, &model, digest)),
        (OUT_RUST_TSF, render_rust(&items, &model, digest)),
        (OUT_C, render_c(&items, &model, digest)),
        (OUT_SWIFT, render_swift(&items, &model, digest)),
        (OUT_SWIFT_IMK, render_swift(&items, &model, digest)),
    ];
    let mut stale = Vec::new();
    for (rel, want) in &outs {
        let path = root.join(rel);
        let have = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        if have == *want {
            println!("  ok   {rel}");
        } else if write {
            std::fs::write(&path, want).map_err(|e| format!("ghi {rel}: {e}"))?;
            println!("  gen  {rel}");
        } else {
            stale.push(*rel);
        }
    }
    if !stale.is_empty() {
        return Err(format!(
            "check-ui: {} tệp lệch nguồn UI — chạy `cargo xtask gen-ui` rồi commit: {}",
            stale.len(),
            stale.join(", ")
        ));
    }
    let bad = hand_copies(&root, &items)?;
    if !bad.is_empty() {
        return Err(format!(
            "SF-9/G22: chữ UI dùng chung bị chép tay ({} chỗ) — dùng hằng sinh mã \
             (Rust `ui_strings_generated::*`, C `TV_UI_*`, Swift `UiStrings.*`):\n  {}",
            bad.len(),
            bad.join("\n  ")
        ));
    }
    let n: usize = items.iter().map(|u| u.texts().len()).sum();
    println!(
        "{}: {} mục / {n} chuỗi + {} nhóm / {} cài đặt khớp schema, {} bản sinh khớp nguồn, 0 bản chép tay",
        if write { "gen-ui" } else { "check-ui" },
        items.len(),
        model.groups.len(),
        model.settings.len(),
        outs.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[[string]]
id = "about_tagline"
vi = "Bộ gõ, đa nền tảng"

[[string]]
id = "assist_mode_hints"
index = 1
vi = "Hai"

[[string]]
id = "assist_mode_hints"
index = 0
vi = "Một"
"#;

    #[test]
    fn sf9_parse_gom_danh_sach_theo_index_va_giu_thu_tu() {
        let items = parse(SAMPLE).unwrap();
        assert_eq!(items[0].value, UiValue::One("Bộ gõ, đa nền tảng".into()));
        assert_eq!(items[1].id, "assist_mode_hints");
        assert_eq!(
            items[1].value,
            UiValue::List(vec!["Một".into(), "Hai".into()])
        );
    }

    #[test]
    fn sf9_parse_tu_choi_nguon_sai() {
        let dup = "[[string]]\nid = \"a\"\nvi = \"x\"\n[[string]]\nid = \"a\"\nvi = \"y\"\n";
        assert!(parse(dup).unwrap_err().contains("trùng"));
        let gap = "[[string]]\nid = \"l\"\nindex = 0\nvi = \"x\"\n[[string]]\nid = \"l\"\nindex = 2\nvi = \"y\"\n";
        assert!(parse(gap).unwrap_err().contains("liền"));
        let camel_id = "[[string]]\nid = \"aB\"\nvi = \"x\"\n";
        assert!(parse(camel_id).unwrap_err().contains("snake_case"));
        let quote = "[[string]]\nid = \"q\"\nvi = \"a\\b\"\n";
        assert!(parse(quote).unwrap_err().contains("không được phép"));
        let long = format!(
            "[[string]]\nid = \"assist_mode_hints\"\nindex = 0\nvi = \"{}\"\n",
            "x".repeat(ONE_LINE_MAX + 1)
        );
        assert!(parse(&long).unwrap_err().contains("MỘT dòng"));
        let odd_key = "[[string]]\nid = \"a\"\nen = \"x\"\nvi = \"y\"\n";
        assert!(parse(odd_key).unwrap_err().contains("khoá lạ"));
    }

    #[test]
    fn sf9_ba_ban_sinh_cung_noi_dung() {
        let items = parse(SAMPLE).unwrap();
        let model = parse_settings_model(
            r#"
[[group]]
id = "typing"
label_vi = "Điều khiển"

[[setting]]
id = "method"
group = "typing"
config_key = "method"
kind = "enum"
values = ["telex", "vni"]
default = "telex"
"#,
        )
        .unwrap();
        let rs = render_rust(&items, &model, 1);
        let c = render_c(&items, &model, 1);
        let sw = render_swift(&items, &model, 1);
        assert!(rs.contains("pub const ABOUT_TAGLINE: &str = \"Bộ gõ, đa nền tảng\";"));
        assert!(rs.contains("pub const ASSIST_MODE_HINTS: [&str; 2] = [\"Một\", \"Hai\"];"));
        assert!(rs.contains("pub const METHOD_VALUES: [&str; 2] = [\"telex\", \"vni\"];"));
        assert!(c.contains("#define TV_UI_ABOUT_TAGLINE \"Bộ gõ, đa nền tảng\""));
        assert!(c.contains(
            "#define TV_UI_ASSIST_MODE_HINTS_COUNT 2\n#define TV_UI_ASSIST_MODE_HINTS_0 \"Một\""
        ));
        assert!(c.contains("#define TV_UI_METHOD_VALUES_0 \"telex\""));
        assert!(sw.contains("    static let aboutTagline = \"Bộ gõ, đa nền tảng\""));
        assert!(sw.contains("    static let assistModeHints: [String] = [\n        \"Một\",\n        \"Hai\",\n    ]"));
        assert!(sw.contains("    static let methodValues: [String] = [\"telex\", \"vni\"]"));
    }

    #[test]
    fn sf9_labels_phai_khop_so_values() {
        let items = parse(
            "[[string]]\nid = \"m_labels\"\nindex = 0\nvi = \"A\"\n\
             [[string]]\nid = \"m_labels\"\nindex = 1\nvi = \"B\"\n\
             [[string]]\nid = \"one\"\nvi = \"X\"\n",
        )
        .unwrap();
        let model = |vals: &str, labels: &str| {
            parse_settings_model(&format!(
                "[[group]]\nid = \"g\"\nlabel_vi = \"G\"\n[[setting]]\nid = \"m\"\ngroup = \"g\"\n\
                 config_key = \"m\"\nkind = \"enum\"\nvalues = {vals}\ndefault = \"a\"\nlabels = {labels}\n"
            ))
            .unwrap()
        };
        assert!(verify_labels(&model("[\"a\", \"b\"]", "\"m_labels\""), &items).is_ok());
        let e = verify_labels(&model("[\"a\", \"b\", \"c\"]", "\"m_labels\""), &items).unwrap_err();
        assert!(e.contains("2 mục != 3 values"), "{e}");
        let e = verify_labels(&model("[\"a\", \"b\"]", "\"khong_co\""), &items).unwrap_err();
        assert!(e.contains("không có trong strings.toml"), "{e}");
        let e = verify_labels(&model("[\"a\", \"b\"]", "\"one\""), &items).unwrap_err();
        assert!(e.contains("phải là danh sách"), "{e}");
        let bool_labels =
            "[[group]]\nid = \"g\"\nlabel_vi = \"G\"\n[[setting]]\nid = \"b\"\ngroup = \"g\"\n\
             config_key = \"b\"\nkind = \"bool\"\ndefault = true\nlabels = \"m_labels\"\n";
        assert!(parse_settings_model(bool_labels)
            .unwrap_err()
            .contains("chỉ dùng cho kind `enum`"));
    }

    #[test]
    fn sf9_part2_settings_model_va_schema_cross_check() {
        let root = crate::assist_tools::repo_root();
        let m = std::fs::read_to_string(root.join(MODEL_SRC)).unwrap();
        let s = std::fs::read_to_string(root.join(SCHEMA_SRC)).unwrap();
        let model = parse_settings_model(&m).unwrap();
        assert_eq!(model.groups.len(), 5);
        assert_eq!(model.settings.len(), 18);
        verify_against_schema(&model, &s).unwrap();
    }

    #[test]
    fn sf9_part2_tu_choi_lech_schema_va_model_loi() {
        let schema = r#"{
          "properties": {
            "free_marking": { "type": "boolean", "default": true },
            "method": { "enum": ["telex", "vni"], "default": "telex" }
          }
        }"#;
        let bad_default = parse_settings_model(
            r#"
[[group]]
id = "options"
label_vi = "Tuỳ chọn"
[[setting]]
id = "free_marking"
group = "options"
config_key = "free_marking"
kind = "bool"
default = false
"#,
        )
        .unwrap();
        assert!(verify_against_schema(&bad_default, schema)
            .unwrap_err()
            .contains("default model"));

        let bad_enum = parse_settings_model(
            r#"
[[group]]
id = "typing"
label_vi = "Gõ"
[[setting]]
id = "method"
group = "typing"
config_key = "method"
kind = "enum"
values = ["vni", "telex"]
default = "telex"
"#,
        )
        .unwrap();
        assert!(verify_against_schema(&bad_enum, schema)
            .unwrap_err()
            .contains("!= schema"));

        let bad_group = r#"
[[group]]
id = "typing"
label_vi = "Gõ"
[[setting]]
id = "x"
group = "unknown"
config_key = "free_marking"
kind = "bool"
default = true
"#;
        assert!(parse_settings_model(bad_group)
            .unwrap_err()
            .contains("chưa khai báo"));
    }

    /// Thay test `about_text_matches_every_platform` / `assist_mode_hints_match_every_platform`
    /// cũ: nguồn thật sinh đúng 3 bản ĐANG commit + 0 bản chép tay trong mã UI 3 OS.
    #[test]
    fn sf9_repo_ban_sinh_khop_nguon_va_khong_chep_tay() {
        run(false).unwrap();
    }

    #[test]
    fn sf9_gate_bat_ban_chep_tay() {
        let dir = std::env::temp_dir().join(format!("textvn-sf9-{}", std::process::id()));
        let tray = dir.join("tray/src");
        std::fs::create_dir_all(&tray).unwrap();
        std::fs::create_dir_all(dir.join("adapters/linux-settings/src")).unwrap();
        std::fs::create_dir_all(dir.join("adapters/macos-app/Sources")).unwrap();
        std::fs::create_dir_all(dir.join("adapters/linux-common/src")).unwrap();
        std::fs::create_dir_all(dir.join("adapters/macos-imk/Sources")).unwrap();
        std::fs::create_dir_all(dir.join("adapters/windows-tsf/src")).unwrap();
        std::fs::write(
            tray.join("x.rs"),
            "const T: &str = \"Bộ gõ, đa nền tảng\";\n",
        )
        .unwrap();
        // Bản sinh được phép chứa chữ.
        std::fs::write(tray.join("ui_strings_generated.rs"), "\"Một\"").unwrap();
        let items = parse(SAMPLE).unwrap();
        let bad = hand_copies(&dir, &items).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(
            bad,
            vec!["tray/src/x.rs: \"Bộ gõ, đa nền tảng\" (id `about_tagline`)".to_string()]
        );
    }

    #[test]
    fn sf9_hand_copies_bo_qua_chu_thich() {
        let dir = std::env::temp_dir().join(format!("textvn-sf9-cmt-{}", std::process::id()));
        let tray = dir.join("tray/src");
        std::fs::create_dir_all(&tray).unwrap();
        for (d, _) in HAND_WRITTEN {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::fs::write(
            tray.join("comments_only.rs"),
            "// \"Bộ gõ, đa nền tảng\"\n/* \"Bộ gõ, đa nền tảng\" */\nconst URL: &str = \"https://x//y\";\n",
        )
        .unwrap();
        let items = parse(SAMPLE).unwrap();
        let bad = hand_copies(&dir, &items).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert!(
            bad.is_empty(),
            "chú thích không được tính là chép tay: {bad:?}"
        );
    }

    /// E99 (SF-7): biểu tượng nhóm Emoji là chuỗi 1–2 ký tự — luật cũ bỏ qua MỌI chuỗi ngắn một
    /// từ nên bản chép tay bộ biểu tượng lọt gate. Giờ: từ ngắn CÓ chữ cái (`Tắt`, `VNI`) vẫn bỏ qua
    /// (dễ trùng nghĩa khác), glyph ngắn KHÔNG chữ cái (`🕒`, `❤️`) thì bắt; quét cả
    /// `adapters/linux-common/src` lẫn `adapters/macos-imk/Sources`.
    #[test]
    fn e99_gate_bat_bieu_tuong_ngan_o_linux_common_va_imk() {
        let dir = std::env::temp_dir().join(format!("textvn-e99-{}", std::process::id()));
        for (d, _) in HAND_WRITTEN {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let src = r#"
[[string]]
id = "assist_mode_labels"
index = 0
vi = "Tắt"

[[string]]
id = "emoji_category_icons"
index = 0
vi = "🕒"

[[string]]
id = "emoji_category_icons"
index = 1
vi = "❤️"
"#;
        std::fs::write(
            dir.join("adapters/linux-common/src/p.c"),
            "static const char *I[] = {\"🕒\"};\nconst char *s = \"Tắt\";\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("adapters/macos-imk/Sources/p.swift"),
            "let tabs = [\"❤️\"]\n",
        )
        .unwrap();
        let items = parse(src).unwrap();
        let bad = hand_copies(&dir, &items).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(
            bad,
            vec![
                "adapters/linux-common/src/p.c: \"🕒\" (id `emoji_category_icons`)".to_string(),
                "adapters/macos-imk/Sources/p.swift: \"❤️\" (id `emoji_category_icons`)"
                    .to_string(),
            ]
        );
    }
}
