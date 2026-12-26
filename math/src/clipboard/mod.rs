// SPDX-License-Identifier: GPL-3.0-or-later
//! Smart Clipboard — bounded latest-wins worker, in-memory only, zero persistence

pub mod classifier;
pub mod serializer;

#[cfg(windows)]
pub mod windows;

use std::sync::Mutex;

/// Maximum clipboard payload size (64 KB)
pub const MAX_PAYLOAD: usize = 64 * 1024;

/// Cached formula store — in-memory only, never written to disk
pub struct CachedFormulaStore {
    /// Latest detected formula (latest-wins coalescing)
    pub latest: Mutex<Option<CachedFormula>>,
}

#[derive(Debug, Clone)]
pub struct CachedFormula {
    pub source_text: String,
    pub confidence: f32,
    pub mathml: String,
    pub latex: String,
    pub unicode: String,
}

impl Default for CachedFormulaStore {
    fn default() -> Self {
        Self::new()
    }
}

impl CachedFormulaStore {
    pub fn new() -> Self {
        Self {
            latest: Mutex::new(None),
        }
    }

    /// Store latest formula (latest-wins)
    pub fn store(&self, formula: CachedFormula) {
        if let Ok(mut guard) = self.latest.lock() {
            *guard = Some(formula);
        }
    }

    /// Get latest formula
    pub fn get(&self) -> Option<CachedFormula> {
        self.latest.lock().ok()?.clone()
    }

    /// Clear cache
    pub fn clear(&self) {
        if let Ok(mut guard) = self.latest.lock() {
            *guard = None;
        }
    }
}

/// Kết quả chuyển đổi công thức cho Smart Paste (`Ctrl+Alt+V`) — thuần Rust, dùng chung 3 OS (G22).
#[derive(Debug, Clone, PartialEq)]
pub struct SmartPastePayload {
    /// Văn bản thuần (Unicode / LaTeX / Typst tùy app đích) — dùng trực tiếp khi dán plain text.
    pub text: String,
    /// Presentation MathML (khi app đích là Word / MathType — `AppFormatKind::MathML`).
    pub mathml: Option<String>,
    /// Khối CF_HTML đã có byte-offset chính xác (đi kèm `mathml` cho Word/MathType/trình duyệt).
    pub html: Option<String>,
    /// Độ tin cậy từ bộ phân loại (`0.0..=1.0`).
    pub confidence: f32,
}

/// Ngưỡng độ tin cậy tự động nhận diện công thức từ clipboard.
pub const SMART_PASTE_THRESHOLD: f32 = 0.75;

/// Chuyển đổi nội dung clipboard sang định dạng phù hợp nhất với `profile`.
/// - `explicit = false`: chỉ chạy khi `classifier::classify(input) >= 0.75`.
/// - `explicit = true` (người dùng chủ động bấm `Ctrl+Alt+V`): vẫn chặn mọi `is_hard_reject`
///   (đường dẫn, URL, tiền tệ, JSON, mã nguồn, HTML thường), nhưng cho phép chuyển các biểu thức
///   ngắn như `x^2 + y^2 = z^2` nếu `parse_latex` phân tích được.
pub fn smart_convert(
    input: &str,
    profile: &crate::app_bridge::AppProfile,
    explicit: bool,
) -> Option<SmartPastePayload> {
    if classifier::is_hard_reject(input) || input.len() > MAX_PAYLOAD {
        return None;
    }
    let confidence = classifier::classify(input);
    if !explicit && confidence < SMART_PASTE_THRESHOLD {
        return None;
    }
    let trimmed = input.trim();
    if explicit && confidence < 0.10 {
        return None;
    }
    let ast = crate::ast::parse_latex(trimmed)?;
    let display_block = trimmed.starts_with("$$") || trimmed.starts_with("\\[");
    match profile.format {
        crate::app_bridge::AppFormatKind::MathML => {
            let clip = serializer::serialize(&ast, display_block);
            Some(SmartPastePayload {
                text: clip.unicode_text,
                mathml: Some(clip.mathml),
                html: Some(clip.html),
                confidence,
            })
        }
        crate::app_bridge::AppFormatKind::Latex => {
            // Nguồn đã là LaTeX → giữ nguyên văn (chỉ bỏ cặp dấu bọc `$...$`/`$$...$$`/`\[...\]`/`\(...\)`)
            // để không làm hỏng `\left\{...\right\}`, `\\`, `\sum_{i=1}^{n}`, `\begin{array}{cc}`…
            let inner = crate::ast::strip_math_delimiters(trimmed);
            let text = if inner.contains('\\') || inner.contains('^') || inner.contains('_') {
                inner.to_string()
            } else {
                crate::converter::to_latex(&ast)
            };
            Some(SmartPastePayload {
                text,
                mathml: None,
                html: None,
                confidence,
            })
        }
        crate::app_bridge::AppFormatKind::Typst => Some(SmartPastePayload {
            text: crate::converter::to_typst(&ast),
            mathml: None,
            html: None,
            confidence,
        }),
        crate::app_bridge::AppFormatKind::Unicode => Some(SmartPastePayload {
            text: crate::converter::to_unicode(&ast),
            mathml: None,
            html: None,
            confidence,
        }),
    }
}

/// Clipboard watcher trait (platform-specific impls)
pub trait ClipboardWatcher {
    /// Start watching clipboard changes
    fn start(&self);
    /// Stop watching
    fn stop(&self);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_and_get() {
        let store = CachedFormulaStore::new();
        assert!(store.get().is_none());

        store.store(CachedFormula {
            source_text: "x^2".into(),
            confidence: 0.95,
            mathml: "<math/>".into(),
            latex: "x^2".into(),
            unicode: "x²".into(),
        });

        let got = store.get().unwrap();
        assert_eq!(got.source_text, "x^2");
        assert_eq!(got.confidence, 0.95);
    }

    #[test]
    fn latest_wins() {
        let store = CachedFormulaStore::new();
        store.store(CachedFormula {
            source_text: "first".into(),
            confidence: 0.9,
            mathml: String::new(),
            latex: String::new(),
            unicode: String::new(),
        });
        store.store(CachedFormula {
            source_text: "second".into(),
            confidence: 0.95,
            mathml: String::new(),
            latex: String::new(),
            unicode: String::new(),
        });
        assert_eq!(store.get().unwrap().source_text, "second");
    }

    #[test]
    fn clear_works() {
        let store = CachedFormulaStore::new();
        store.store(CachedFormula {
            source_text: "x".into(),
            confidence: 1.0,
            mathml: String::new(),
            latex: String::new(),
            unicode: String::new(),
        });
        store.clear();
        assert!(store.get().is_none());
    }
}
