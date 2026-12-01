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

impl DocumentPolicy {
    /// Chính sách chuẩn cho kiểm tra vùng bôi đen (có thể bắt đầu giữa câu, giữ mọi gợi ý).
    #[must_use]
    pub fn for_selection(auto_capitalize: bool) -> Self {
        Self {
            auto_capitalize,
            fragment_start: true,
            include_suggestions: true,
            max_chars: DOCUMENT_MAX_CHARS,
            personal_corrections: Vec::new(),
        }
    }
}

/// Một nguồn (G22 / P4-0 D7): áp sửa tự động **chỉ** các mục an toàn (`auto_fixable`)
/// cho đường kiểm tra toàn vùng chọn không qua bảng xem trước; gợi ý mơ hồ chỉ áp khi
/// người dùng chọn trong xem trước (`None` nếu tài liệu sạch hoặc không có sửa an toàn).
#[must_use]
pub fn document_apply_safe(original: &str, report: &DocumentReport) -> Option<String> {
    if report.status != DocumentStatus::Ok || report.edits.is_empty() {
        return None;
    }
    let fixed = report.apply_safe(original);
    (fixed != original).then_some(fixed)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sel_document_apply_safe_d7_pnb() {
        let pol = DocumentPolicy::for_selection(false);

        // Dương: sửa an toàn được áp một nguồn.
        let safe_doc = "Tôi tôi đi học .";
        let r_safe = document_check(safe_doc, &pol);
        assert_eq!(
            document_apply_safe(safe_doc, &r_safe).as_deref(),
            Some("Tôi đi học.")
        );

        // Âm (D7): gợi ý mơ hồ (dấu phẩy cuối câu) KHÔNG tự áp ở đường không xem trước.
        let ambig = "Tôi đi học,";
        let r_ambig = document_check(ambig, &pol);
        assert!(
            !r_ambig.edits.is_empty(),
            "phải phát hiện gợi ý mơ hồ để hiện xem trước"
        );
        assert!(document_apply_safe(ambig, &r_ambig).is_none());

        // Biên: vùng chọn bắt đầu giữa câu sau khoảng trắng bỏ qua L6.
        let frag = "  đi học vui.";
        let r_frag = document_check(frag, &pol);
        assert!(r_frag.edits.is_empty());
        assert!(document_apply_safe(frag, &r_frag).is_none());
    }
}
