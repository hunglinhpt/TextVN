// SPDX-License-Identifier: GPL-3.0-or-later
//! SEL-1 (P0-9 §3 / G22): một điểm vào dùng chung ở `textvn-session` để kiểm tra và áp
//! sửa cho toàn bộ văn bản bôi đen (không giới hạn 256 ký tự).

pub use textvn_assist::document::{
    check_document, DocumentEdit, DocumentOptions, DocumentReport, DocumentStatus,
    DOCUMENT_MAX_CHARS,
};

/// Chính sách kiểm văn bản bôi đen ở lớp session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentPolicy {
    /// Tự viết hoa chữ cái đầu câu đang bật ở IME/app ⇒ bỏ L6 (D16).
    pub auto_capitalize: bool,
    /// Vùng chọn có thể bắt đầu giữa câu ⇒ bỏ L6 ở offset 0.
    pub fragment_start: bool,
    /// Giữ cả lỗi chỉ-gợi-ý trong báo cáo.
    pub include_suggestions: bool,
    /// Trần ký tự tối đa (cắt vào `1..=DOCUMENT_MAX_CHARS`).
    pub max_chars: usize,
    /// Cặp sửa cá nhân từ hồ sơ người dùng (`style_profile.corrections`).
    pub personal_corrections: Vec<(String, String)>,
}

impl Default for DocumentPolicy {
    fn default() -> Self {
        Self {
            auto_capitalize: false,
            fragment_start: false,
            include_suggestions: true,
            max_chars: DOCUMENT_MAX_CHARS,
            personal_corrections: Vec::new(),
        }
    }
}

/// Kiểm tra toàn bộ `text` với từ điển dấu thanh dựng sẵn của TextVN.
#[must_use]
pub fn document_check(text: &str, policy: &DocumentPolicy) -> DocumentReport {
    document_check_with(
        text,
        policy,
        textvn_assist::syllables::SyllableTones::builtin(),
    )
}

/// Kiểm tra toàn bộ `text` với bộ kiểm chính tả OS (nếu adapter truyền `CSpellProvider`)
/// hoặc từ điển dựng sẵn.
#[must_use]
pub fn document_check_with(
    text: &str,
    policy: &DocumentPolicy,
    dict: &dyn textvn_assist::dict::Dictionary,
) -> DocumentReport {
    check_document(
        text,
        dict,
        &policy.personal_corrections,
        DocumentOptions {
            auto_capitalize: policy.auto_capitalize,
            fragment_start: policy.fragment_start,
            include_suggestions: policy.include_suggestions,
            max_chars: policy.max_chars,
        },
    )
}
