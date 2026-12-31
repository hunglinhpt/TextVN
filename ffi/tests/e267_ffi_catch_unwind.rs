// SPDX-License-Identifier: GPL-3.0-or-later
//! E267 (#541) — Gate chống hồi quy S4 / COR-5: mọi hàm `pub extern "C" fn` xuất qua C-ABI
//! trong `ffi/src/` (trừ hàm hằng số thuần `ime_abi_version`) bắt buộc bọc `catch_unwind`
//! hoặc `guarded(...)` (trực tiếp hoặc trong hàm `*_abi::*_impl` được ủy quyền 1-1).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Cắt phần mã sản xuất (bỏ khối `#[cfg(test)]` ở cuối tệp).
fn prod_source(text: &str) -> &str {
    text.split("#[cfg(test)]")
        .next()
        .unwrap_or(text)
        .split("#[cfg(all(test")
        .next()
        .unwrap_or(text)
}

/// Trích thân hàm bắt đầu từ dòng `start_line` (đếm ngoặc nhọn `{` / `}`).
fn extract_fn_body(lines: &[&str], start_line: usize) -> String {
    let mut depth = 0i32;
    let mut started = false;
    let mut out = Vec::new();
    for &line in &lines[start_line..] {
        out.push(line);
        for ch in line.chars() {
            if ch == '{' {
                depth += 1;
                started = true;
            } else if ch == '}' {
                depth -= 1;
            }
        }
        if started && depth <= 0 {
            break;
        }
    }
    out.join("\n")
}

fn body_has_unwind_guard(body: &str) -> bool {
    body.contains("catch_unwind") || body.contains("guarded(")
}

/// Thu thập bản đồ `(module_stem, fn_name) -> has_guard` cho các hàm `pub(crate) fn ime_*_impl`.
fn collect_abi_impl_guards(dir: &Path) -> BTreeMap<(String, String), bool> {
    let mut map = BTreeMap::new();
    for entry in std::fs::read_dir(dir).expect("read ffi/src") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let text = std::fs::read_to_string(&path).expect("read rs");
        let prod = prod_source(&text);
        let lines: Vec<&str> = prod.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed
                .strip_prefix("pub(crate) fn ")
                .or_else(|| trimmed.strip_prefix("pub fn "))
            {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if name.starts_with("ime_") {
                    let body = extract_fn_body(&lines, i);
                    map.insert((stem.clone(), name), body_has_unwind_guard(&body));
                }
            }
        }
    }
    map
}

/// Tìm lời gọi ủy quyền dạng `<mod_abi>::<ime_foo_impl>(` hoặc `ime_assist_plan_sentence_fix_ex(`.
fn delegated_target(body: &str) -> Option<(String, String)> {
    for token in body.split_whitespace() {
        if let Some((mod_name, rest)) = token.split_once("::") {
            let mod_clean =
                mod_name.trim_start_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            let fn_name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if mod_clean.ends_with("_abi") && fn_name.starts_with("ime_") {
                return Some((mod_clean.to_string(), fn_name));
            }
        }
    }
    if body.contains("ime_assist_plan_sentence_fix_ex(")
        && !body.contains("fn ime_assist_plan_sentence_fix_ex")
    {
        return Some((
            "lib".to_string(),
            "ime_assist_plan_sentence_fix_ex".to_string(),
        ));
    }
    None
}

#[test]
fn e267_all_ffi_extern_c_functions_guarded_by_catch_unwind_pnb() {
    let dir = src_dir();
    let impl_guards = collect_abi_impl_guards(&dir);
    let mut checked = 0usize;
    let mut missing = Vec::new();

    // Lưu trạng thái guard trực tiếp của các hàm extern "C" trong lib.rs (cho trường hợp wrapper gọi hàm cùng tệp).
    let mut same_file_extern_guards: BTreeMap<(String, String), bool> = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).expect("read ffi/src") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let text = std::fs::read_to_string(&path).expect("read rs");
        let prod = prod_source(&text);
        let lines: Vec<&str> = prod.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim();
            if let Some(after) = t
                .strip_prefix("pub extern \"C\" fn ")
                .or_else(|| t.strip_prefix("pub unsafe extern \"C\" fn "))
            {
                let name: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                let body = extract_fn_body(&lines, i);
                same_file_extern_guards.insert((stem.clone(), name), body_has_unwind_guard(&body));
            }
        }
    }

    for entry in std::fs::read_dir(&dir).expect("read ffi/src") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let text = std::fs::read_to_string(&path).expect("read rs");
        let prod = prod_source(&text);
        let lines: Vec<&str> = prod.lines().collect();

        for (i, line) in lines.iter().enumerate() {
            let t = line.trim();
            let Some(after) = t
                .strip_prefix("pub extern \"C\" fn ")
                .or_else(|| t.strip_prefix("pub unsafe extern \"C\" fn "))
            else {
                continue;
            };
            let fn_name: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            // B: duy nhất hằng số phiên bản 1 dòng `IME_ABI_VERSION` không gọi bất kỳ biểu thức nào có thể panic.
            if fn_name == "ime_abi_version" {
                continue;
            }
            checked += 1;
            let body = extract_fn_body(&lines, i);
            let guarded = if body_has_unwind_guard(&body) {
                true
            } else if let Some((target_mod, target_fn)) = delegated_target(&body) {
                // Nếu wrapper thao tác `unsafe` (vd `CStr::from_ptr`, `slice::from_raw_parts`) trước khi gọi impl
                // thì chính wrapper hoặc impl vẫn phải không panic; đặc biệt impl bắt buộc có catch_unwind.
                let target_ok = impl_guards
                    .get(&(target_mod.clone(), target_fn.clone()))
                    .copied()
                    .or_else(|| {
                        same_file_extern_guards
                            .get(&(target_mod, target_fn))
                            .copied()
                    })
                    .unwrap_or(false);
                target_ok && !body.contains("CStr::from_ptr")
            } else {
                false
            };

            if !guarded {
                missing.push(format!("{fname}:{} `{fn_name}`", i + 1));
            }
        }
    }

    assert!(
        checked >= 80,
        "E267: phải quét đủ toàn bộ bề mặt C-ABI (thực tế chỉ thấy {checked} hàm)"
    );
    assert!(
        missing.is_empty(),
        "E267 (S4/COR-5): các hàm C-ABI sau thiếu `catch_unwind`/`guarded`: {missing:#?}"
    );
}
