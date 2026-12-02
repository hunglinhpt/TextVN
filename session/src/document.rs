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

/// Kết quả từ chối khi áp sửa từ bảng xem trước SEL-5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyPreviewError {
    /// D12: nội dung vùng bôi đen đã thay đổi so với lúc kiểm ⇒ huỷ để an toàn.
    StaleSelection,
    /// Văn bản vượt trần ký tự nên báo cáo không có danh sách sửa.
    TooLong,
    /// Không có mục sửa hợp lệ nào được chọn (hoặc không làm thay đổi văn bản).
    NothingSelected,
}

/// Kết quả áp sửa từ bảng xem trước SEL-5 (kèm bộ đếm Dream RSI `fixes_applied`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyPreviewResult {
    /// Văn bản đã áp các mục sửa được chọn.
    pub text: String,
    /// Số mục sửa thực sự được áp (bộ đếm cho Dream RSI `sel_fixes`, G8/G19).
    pub fixes_applied: u64,
}

/// Áp danh sách cờ `selected` với kiểm tra D12 (`current_selection == original`) từ một nguồn duy nhất.
pub fn apply_checked_with_mask(
    original: &str,
    report: &DocumentReport,
    current_selection: &str,
    selected: &[bool],
) -> Result<ApplyPreviewResult, ApplyPreviewError> {
    if report.status == DocumentStatus::TooLong {
        return Err(ApplyPreviewError::TooLong);
    }
    if current_selection != original {
        return Err(ApplyPreviewError::StaleSelection);
    }
    let fixes_applied = report
        .edits
        .iter()
        .enumerate()
        .filter(|(i, e)| {
            selected.get(*i).copied().unwrap_or(false)
                && e.replacement.as_deref().is_some_and(|r| r != e.original)
        })
        .count() as u64;
    if fixes_applied == 0 {
        return Err(ApplyPreviewError::NothingSelected);
    }
    let text = report.apply_selected(original, selected);
    if text == original {
        return Err(ApplyPreviewError::NothingSelected);
    }
    Ok(ApplyPreviewResult {
        text,
        fixes_applied,
    })
}

/// Máy trạng thái xem trước dùng chung 3 OS (SEL-5 / G22): giữ bản gốc làm khoá D12,
/// cờ chọn từng mục (mặc định chỉ chọn các mục `auto_fixable`), và áp sửa an toàn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentPreview {
    original: String,
    report: DocumentReport,
    selected: Vec<bool>,
}

impl DocumentPreview {
    /// Tạo trạng thái xem trước từ văn bản gốc và báo cáo kiểm tra SEL-1.
    #[must_use]
    pub fn new(original: String, report: DocumentReport) -> Self {
        let selected = report
            .edits
            .iter()
            .map(|e| e.auto_fixable && e.replacement.is_some())
            .collect();
        Self {
            original,
            report,
            selected,
        }
    }

    /// Văn bản gốc lúc kiểm tra (khoá đối chiếu D12).
    #[must_use]
    pub fn original(&self) -> &str {
        &self.original
    }

    /// Báo cáo SEL-1 đầy đủ.
    #[must_use]
    pub fn report(&self) -> &DocumentReport {
        &self.report
    }

    /// Danh sách mục lỗi/sửa trong xem trước.
    #[must_use]
    pub fn items(&self) -> &[DocumentEdit] {
        &self.report.edits
    }

    /// Mục thứ `index` có đang được tick để áp hay không.
    #[must_use]
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.get(index).copied().unwrap_or(false)
    }

    /// Đặt trạng thái tick cho mục thứ `index`. Từ chối (`false`) nếu ngoài biên
    /// hoặc mục chỉ là gợi ý (không có `replacement`).
    pub fn set_selected(&mut self, index: usize, selected: bool) -> bool {
        let Some(edit) = self.report.edits.get(index) else {
            return false;
        };
        if selected && edit.replacement.is_none() {
            return false;
        }
        if let Some(slot) = self.selected.get_mut(index) {
            *slot = selected;
            true
        } else {
            false
        }
    }

    /// Đảo trạng thái tick cho mục thứ `index`; trả về trạng thái mới.
    pub fn toggle(&mut self, index: usize) -> bool {
        let next = !self.is_selected(index);
        if self.set_selected(index, next) {
            next
        } else {
            self.is_selected(index)
        }
    }

    /// Đặt lại lựa chọn về chỉ các mục sửa tự động an toàn (`auto_fixable`).
    pub fn select_all_safe(&mut self) {
        for (slot, edit) in self.selected.iter_mut().zip(self.report.edits.iter()) {
            *slot = edit.auto_fixable && edit.replacement.is_some();
        }
    }

    /// Số mục đang được tick.
    #[must_use]
    pub fn selected_count(&self) -> usize {
        self.selected.iter().filter(|&&b| b).count()
    }

    /// Áp các mục đã tick, kiểm tra điều kiện D12 (`current_selection == original`).
    pub fn apply_selected_checked(
        &self,
        current_selection: &str,
    ) -> Result<ApplyPreviewResult, ApplyPreviewError> {
        apply_checked_with_mask(
            &self.original,
            &self.report,
            current_selection,
            &self.selected,
        )
    }

    /// Áp tất cả mục sửa tự động an toàn (`auto_fixable`), vẫn kiểm tra D12.
    pub fn apply_safe_checked(
        &self,
        current_selection: &str,
    ) -> Result<ApplyPreviewResult, ApplyPreviewError> {
        let safe_mask: Vec<bool> = self
            .report
            .edits
            .iter()
            .map(|e| e.auto_fixable && e.replacement.is_some())
            .collect();
        apply_checked_with_mask(&self.original, &self.report, current_selection, &safe_mask)
    }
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

    #[test]
    fn sel5_document_preview_d12_va_tick_pnb() {
        let pol = DocumentPolicy::for_selection(false);
        let doc = "😀 Tôi tôi đi học ,";
        let report = document_check(doc, &pol);
        let mut preview = DocumentPreview::new(doc.to_owned(), report);
        assert!(preview.items().len() >= 2);
        assert_eq!(preview.original(), doc);

        // Dương: mặc định chỉ auto_fixable được tick -> apply_safe_checked áp sửa an toàn.
        let safe_res = preview
            .apply_safe_checked(doc)
            .expect("dương: sửa an toàn khi vùng chọn chưa đổi");
        assert!(safe_res.fixes_applied >= 1);
        assert!(safe_res.text.starts_with("😀 Tôi đi học"));

        // Dương: tick thêm/bỏ từng mục và áp chọn lọc.
        let first_idx = 0usize;
        assert!(preview.set_selected(first_idx, false));
        let prev_cnt = preview.selected_count();
        let now = preview.toggle(first_idx);
        assert!(now);
        assert_eq!(preview.selected_count(), prev_cnt + 1);
        preview.select_all_safe();
        let sel_res = preview
            .apply_selected_checked(doc)
            .expect("áp các mục đã tick");
        assert_eq!(sel_res, safe_res);

        // Âm (D12): vùng chọn đổi trong lúc xem trước -> huỷ để an toàn.
        let stale = "😀 Tôi tôi đi học !";
        assert_eq!(
            preview.apply_selected_checked(stale),
            Err(ApplyPreviewError::StaleSelection)
        );
        assert_eq!(
            preview.apply_safe_checked(stale),
            Err(ApplyPreviewError::StaleSelection)
        );

        // Âm: bỏ tick tất cả -> NothingSelected; TooLong -> TooLong.
        for i in 0..preview.items().len() {
            let _ = preview.set_selected(i, false);
        }
        assert_eq!(preview.selected_count(), 0);
        assert_eq!(
            preview.apply_selected_checked(doc),
            Err(ApplyPreviewError::NothingSelected)
        );
        let too_long_pol = DocumentPolicy {
            max_chars: 1,
            ..pol
        };
        let r_long = document_check("ab", &too_long_pol);
        let prev_long = DocumentPreview::new("ab".to_owned(), r_long);
        assert_eq!(
            prev_long.apply_safe_checked("ab"),
            Err(ApplyPreviewError::TooLong)
        );

        // Biên: index ngoài biên hoặc mục chỉ gợi ý (replacement = None).
        assert!(!preview.set_selected(999, true));
        assert!(!preview.toggle(999));
        if let Some(non_repl) = preview.items().iter().position(|e| e.replacement.is_none()) {
            assert!(!preview.set_selected(non_repl, true));
            assert!(!preview.is_selected(non_repl));
        }
    }
}
