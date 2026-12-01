// SPDX-License-Identifier: GPL-3.0-or-later
//! SEL-1 (P0-9 §3): kiểm tra & lập kế hoạch sửa chính tả / ngữ pháp TOÀN BỘ văn bản
//! bôi đen hoặc tài liệu dài (không giới hạn 256 ký tự).
//!
//! Bất biến:
//! - Thuần bộ nhớ, 0 I/O, không thread, không log nội dung văn bản (G8).
//! - Offset đồng bộ cả **UTF-8 byte**, **ký tự Unicode (char)** và **UTF-16 code unit**
//!   (TSF/Cocoa IMK cần UTF-16, Linux/GTK/Qt cần char hoặc byte).
//! - Bỏ qua khối code Markdown (```` ``` ```` / `~~~`), code nội dòng (`` `...` ``),
//!   URL/email/tên file (`mask::masked_ranges`), dòng trống; xử lý trích dẫn (`> `) và mục
//!   danh sách (`- `, `* `, `1. `).
//! - Trần cứng [`DOCUMENT_MAX_CHARS`] = 200 000 ký tự để tránh treo UI.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use crate::{dict, mask, Fix, Issue, IssueKind};

/// Trần cứng số ký tự Unicode mỗi lần kiểm toàn văn bản (P0-9 SEL-1).
pub const DOCUMENT_MAX_CHARS: usize = 200_000;

/// Ngưỡng mềm chia đoạn câu khi một dòng văn xuôi rất dài (> 512 ký tự) để giữ độ phức tạp
/// tuyến tính O(N) khi kiểm tài liệu 10 000–200 000 ký tự.
const CHUNK_SOFT_MAX_CHARS: usize = 512;

/// Ngưỡng tin cậy tối thiểu để biến lỗi chỉ-gợi-ý (chính tả từ điển) thành gợi ý thay
/// thế chủ động — đồng nhất với `session::assist::EXPLICIT_MIN_CONFIDENCE`.
const EXPLICIT_MIN_CONFIDENCE: u8 = 60;

/// Trạng thái kết quả kiểm tra văn bản.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentStatus {
    /// Kiểm xong trong ngân sách.
    Ok,
    /// Văn bản vượt quá `max_chars` (mặc định [`DOCUMENT_MAX_CHARS`]) — từ chối an toàn.
    TooLong,
}

/// Tuỳ chọn kiểm toàn văn bản.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentOptions {
    /// IME/app đã bật tự viết hoa đầu câu ⇒ bỏ luật `LowercaseSentenceStart` (D16).
    pub auto_capitalize: bool,
    /// Vùng bôi đen bắt đầu giữa câu ⇒ bỏ `LowercaseSentenceStart` tại vị trí 0 của tài liệu.
    pub fragment_start: bool,
    /// Giữ cả lỗi chỉ-gợi-ý (không tự sửa / chưa có gợi ý thay thế).
    pub include_suggestions: bool,
    /// Trần ký tự kiểm tra (`1..=DOCUMENT_MAX_CHARS`).
    pub max_chars: usize,
}

impl Default for DocumentOptions {
    fn default() -> Self {
        Self {
            auto_capitalize: false,
            fragment_start: false,
            include_suggestions: true,
            max_chars: DOCUMENT_MAX_CHARS,
        }
    }
}

/// Một mục lỗi / đề xuất sửa trên văn bản gốc (offset đồng nhất byte / char / UTF-16).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentEdit {
    /// Offset byte UTF-8 bắt đầu trong văn bản gốc (inclusive).
    pub byte_start: usize,
    /// Offset byte UTF-8 kết thúc (exclusive).
    pub byte_end: usize,
    /// Offset ký tự Unicode bắt đầu (inclusive).
    pub char_start: usize,
    /// Offset ký tự Unicode kết thúc (exclusive).
    pub char_end: usize,
    /// Offset UTF-16 code unit bắt đầu (inclusive).
    pub utf16_start: usize,
    /// Offset UTF-16 code unit kết thúc (exclusive).
    pub utf16_end: usize,
    /// Đoạn chữ gốc `[byte_start..byte_end]` để xác minh D12 trước khi áp.
    pub original: String,
    /// Chuỗi thay thế (`Some("")` = xoá, `None` = chỉ cảnh báo không có thay thế tự động).
    pub replacement: Option<String>,
    /// Thông điệp giải thích lỗi bằng tiếng Việt.
    pub message: String,
    /// Loại lỗi có kiểu (G22).
    pub kind: IssueKind,
    /// Điểm tin cậy 0–100.
    pub confidence: u8,
    /// `true` = lỗi objective sửa an toàn tự động (P4-0 D7).
    pub auto_fixable: bool,
}

/// Báo cáo kết quả kiểm toàn văn bản.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentReport {
    /// Trạng thái (`Ok` hoặc `TooLong`).
    pub status: DocumentStatus,
    /// Tổng số ký tự Unicode của đầu vào.
    pub total_chars: usize,
    /// Tổng số UTF-16 code unit của đầu vào.
    pub total_utf16: usize,
    /// Danh sách mục không chồng lấn, sắp xếp tăng dần theo vị trí.
    pub edits: Vec<DocumentEdit>,
}

impl DocumentReport {
    /// Số mục sửa an toàn (`auto_fixable` và có `replacement`).
    #[must_use]
    pub fn safe_fix_count(&self) -> usize {
        self.edits
            .iter()
            .filter(|e| e.auto_fixable && e.replacement.is_some())
            .count()
    }

    /// Áp các mục được người dùng tick (`selected[i] == true`) lên `original`.
    /// Kiểm tra D12: chỉ áp mục còn khớp đúng `e.original` tại `[e.byte_start..e.byte_end]`.
    #[must_use]
    pub fn apply_selected(&self, original: &str, selected: &[bool]) -> String {
        let mut out = String::with_capacity(original.len());
        let mut cursor = 0usize;
        for (idx, edit) in self.edits.iter().enumerate() {
            if !selected.get(idx).copied().unwrap_or(false) {
                continue;
            }
            let Some(rep) = edit.replacement.as_deref() else {
                continue;
            };
            if edit.byte_start < cursor
                || edit.byte_end > original.len()
                || edit.byte_start > edit.byte_end
                || !original.is_char_boundary(edit.byte_start)
                || !original.is_char_boundary(edit.byte_end)
            {
                continue;
            }
            if edit.original != original[edit.byte_start..edit.byte_end] {
                continue;
            }
            out.push_str(&original[cursor..edit.byte_start]);
            out.push_str(rep);
            cursor = edit.byte_end;
        }
        out.push_str(&original[cursor..]);
        out
    }

    /// Áp tất cả mục sửa an toàn (`auto_fixable == true`).
    #[must_use]
    pub fn apply_safe(&self, original: &str) -> String {
        let flags: Vec<bool> = self
            .edits
            .iter()
            .map(|e| e.auto_fixable && e.replacement.is_some())
            .collect();
        self.apply_selected(original, &flags)
    }

    /// Áp mọi mục có đề xuất thay thế (`replacement.is_some()` — gồm cả chính tả một phương án /
    /// dấu phẩy cuối câu khi người dùng bấm "Sửa tất cả").
    #[must_use]
    pub fn apply_all_fixable(&self, original: &str) -> String {
        let flags: Vec<bool> = self.edits.iter().map(|e| e.replacement.is_some()).collect();
        self.apply_selected(original, &flags)
    }
}

/// Kiểm tra toàn bộ `text` theo từng đoạn/câu với từ điển `dict` và hồ sơ cá nhân `personal`.
#[must_use]
pub fn check_document(
    text: &str,
    dict: &dyn dict::Dictionary,
    personal: &[(String, String)],
    opts: DocumentOptions,
) -> DocumentReport {
    let cap = opts.max_chars.clamp(1, DOCUMENT_MAX_CHARS);
    let mut total_chars = 0usize;
    let mut total_utf16 = 0usize;
    for ch in text.chars() {
        total_chars += 1;
        total_utf16 += ch.len_utf16();
    }
    if total_chars > cap {
        return DocumentReport {
            status: DocumentStatus::TooLong,
            total_chars,
            total_utf16,
            edits: Vec::new(),
        };
    }
    if text.is_empty() {
        return DocumentReport {
            status: DocumentStatus::Ok,
            total_chars: 0,
            total_utf16: 0,
            edits: Vec::new(),
        };
    }

    let mut edits: Vec<DocumentEdit> = Vec::new();
    let mut line_byte_off = 0usize;
    let mut line_char_off = 0usize;
    let mut line_utf16_off = 0usize;
    let mut fence: Option<(char, usize)> = None;
    let mut prev_ended_sentence = true;
    let mut seen_prose = false;

    let bytes = text.as_bytes();
    while line_byte_off < bytes.len() {
        let rel_nl = bytes[line_byte_off..].iter().position(|&b| b == b'\n');
        let line_end_excl_nl = match rel_nl {
            Some(pos) => line_byte_off + pos,
            None => bytes.len(),
        };
        let next_line_byte_off = match rel_nl {
            Some(pos) => line_byte_off + pos + 1,
            None => bytes.len(),
        };
        let line_content_end =
            if line_end_excl_nl > line_byte_off && bytes[line_end_excl_nl - 1] == b'\r' {
                line_end_excl_nl - 1
            } else {
                line_end_excl_nl
            };

        let line = &text[line_byte_off..line_content_end];
        let trimmed_start = line.trim_start();
        if let Some((f_ch, f_len)) = update_fence(trimmed_start, fence) {
            fence = f_len.map(|n| (f_ch, n));
            prev_ended_sentence = true;
        } else if fence.is_some() || trimmed_start.is_empty() {
            prev_ended_sentence = true;
        } else if !is_pure_comment_or_shebang(trimmed_start) {
            let (prefix_bytes, has_list_or_quote) = strip_line_prefix(line);
            let prose = line[prefix_bytes..].trim_end();
            if !prose.is_empty() {
                let prefix_str = &line[..prefix_bytes];
                let prose_byte_off = line_byte_off + prefix_bytes;
                let prose_char_off = line_char_off + prefix_str.chars().count();
                let prose_utf16_off = line_utf16_off + utf16_len(prefix_str);
                let is_first_prose = !seen_prose;
                seen_prose = true;
                let suppress_first_cap =
                    opts.fragment_start && is_first_prose && !has_list_or_quote;
                let line_start_sentence =
                    (prev_ended_sentence || has_list_or_quote) && !suppress_first_cap;

                check_prose_slice(
                    prose,
                    prose_byte_off,
                    prose_char_off,
                    prose_utf16_off,
                    line_start_sentence,
                    suppress_first_cap,
                    dict,
                    personal,
                    opts,
                    &mut edits,
                );
                prev_ended_sentence = ends_sentence_like(prose);
            } else {
                prev_ended_sentence = true;
            }
        } else {
            prev_ended_sentence = true;
        }

        let raw_line = &text[line_byte_off..next_line_byte_off];
        line_byte_off = next_line_byte_off;
        line_char_off += raw_line.chars().count();
        line_utf16_off += utf16_len(raw_line);
    }

    resolve_overlaps(&mut edits);
    DocumentReport {
        status: DocumentStatus::Ok,
        total_chars,
        total_utf16,
        edits,
    }
}

fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// Cập nhật trạng thái hàng rào code Markdown (```` ``` ```` hoặc `~~~`).
/// Trả `Some((ký tự fence, Some(độ dài mới) | None = đóng fence))` nếu dòng là fence.
fn update_fence(
    trimmed_start: &str,
    current: Option<(char, usize)>,
) -> Option<(char, Option<usize>)> {
    let first = trimmed_start.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let count = trimmed_start.chars().take_while(|&c| c == first).count();
    if count < 3 {
        return None;
    }
    match current {
        Some((cur_ch, cur_len)) => {
            if cur_ch == first && count >= cur_len && trimmed_start[count..].trim().is_empty() {
                Some((cur_ch, None))
            } else {
                Some((cur_ch, Some(cur_len)))
            }
        }
        None => {
            // Inline backticks trên cùng 1 dòng (`code` sau 3 backtick) không phải fence nếu
            // còn ``` đóng phía sau — chỉ xử lý phổ biến khi info string không chứa '`'.
            if first == '`' && trimmed_start[count..].contains('`') {
                return None;
            }
            Some((first, Some(count)))
        }
    }
}

fn is_pure_comment_or_shebang(trimmed_start: &str) -> bool {
    trimmed_start.starts_with("//")
        || trimmed_start.starts_with("/*")
        || trimmed_start.starts_with("#!")
}

/// Bỏ thụt đầu dòng, dấu trích dẫn `> `, bullet (`- `, `* `, `+ `, `• `), tiêu đề `# `,
/// hoặc đánh số (`1. `, `12) `). Trả `(byte prefix, có tiền tố cấu trúc hay không)`.
fn strip_line_prefix(line: &str) -> (usize, bool) {
    let b = line.as_bytes();
    let mut i = 0usize;
    let mut structured = false;

    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    // Blockquote: `> ` lặp lại.
    while i < b.len() && b[i] == b'>' {
        structured = true;
        i += 1;
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
        }
    }
    // Markdown heading: `# ... ### ` có khoảng trắng theo sau.
    if i < b.len() && b[i] == b'#' {
        let mut h = i;
        while h < b.len() && b[h] == b'#' && h - i < 6 {
            h += 1;
        }
        if h < b.len() && (b[h] == b' ' || b[h] == b'\t') {
            structured = true;
            i = h + 1;
            while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
                i += 1;
            }
            return (i, structured);
        }
    }
    // Bullet ASCII `- ` `* ` `+ ` hoặc `• ` (UTF-8 3 byte E2 80 A2).
    if i + 1 < b.len()
        && matches!(b[i], b'-' | b'*' | b'+')
        && (b[i + 1] == b' ' || b[i + 1] == b'\t')
    {
        structured = true;
        i += 2;
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
        }
        return (i, structured);
    }
    if line[i..].starts_with("• ") || line[i..].starts_with("•\t") {
        structured = true;
        i += '•'.len_utf8() + 1;
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
        }
        return (i, structured);
    }
    // Đánh số `1. ` hoặc `12) `.
    let mut d = i;
    while d < b.len() && b[d].is_ascii_digit() && d - i < 5 {
        d += 1;
    }
    if d > i
        && d + 1 < b.len()
        && (b[d] == b'.' || b[d] == b')')
        && (b[d + 1] == b' ' || b[d + 1] == b'\t')
    {
        structured = true;
        i = d + 2;
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
        }
    }
    (i, structured)
}

fn ends_sentence_like(s: &str) -> bool {
    let trimmed = s.trim_end();
    let Some(last) = trimmed.chars().next_back() else {
        return true;
    };
    matches!(last, '.' | '!' | '?' | '…' | ':')
}

#[allow(clippy::too_many_arguments)]
fn check_prose_slice(
    prose: &str,
    base_byte: usize,
    base_char: usize,
    base_utf16: usize,
    mut start_of_sentence: bool,
    suppress_first_cap: bool,
    dict: &dyn dict::Dictionary,
    personal: &[(String, String)],
    opts: DocumentOptions,
    edits: &mut Vec<DocumentEdit>,
) {
    let chars: Vec<char> = prose.chars().collect();
    if chars.is_empty() {
        return;
    }
    let mut rel_bytes = Vec::with_capacity(chars.len() + 1);
    let mut rel_utf16 = Vec::with_capacity(chars.len() + 1);
    let mut b_acc = 0usize;
    let mut u16_acc = 0usize;
    for &c in &chars {
        rel_bytes.push(b_acc);
        rel_utf16.push(u16_acc);
        b_acc += c.len_utf8();
        u16_acc += c.len_utf16();
    }
    rel_bytes.push(b_acc);
    rel_utf16.push(u16_acc);

    let code_spans = inline_code_spans(&chars);
    let chunks = split_chunks(&chars, CHUNK_SOFT_MAX_CHARS);

    for (c_start, c_end) in chunks {
        let sub_chars = &chars[c_start..c_end];
        let byte_from = rel_bytes[c_start];
        let byte_to = rel_bytes[c_end];
        let sub_str = &prose[byte_from..byte_to];

        let issues = crate::check_with_style(sub_str, start_of_sentence, dict, personal);
        for issue in issues {
            if !keep_doc_issue(&issue, c_start, &code_spans, suppress_first_cap, opts) {
                continue;
            }
            if let Some(edit) = build_edit(
                &issue,
                sub_str,
                c_start,
                base_byte,
                base_char,
                base_utf16,
                &rel_bytes,
                &rel_utf16,
                sub_chars.len(),
                opts.include_suggestions,
            ) {
                edits.push(edit);
            }
        }
        start_of_sentence = ends_sentence_like(sub_str);
    }
}

fn inline_code_spans(chars: &[char]) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut open: Option<usize> = None;
    for (i, &c) in chars.iter().enumerate() {
        if c == '`' {
            match open {
                Some(s) => {
                    spans.push((s, i + 1));
                    open = None;
                }
                None => open = Some(i),
            }
        }
    }
    spans
}

fn overlaps_any(start: usize, end: usize, spans: &[(usize, usize)]) -> bool {
    spans.iter().any(|&(s, e)| start < e && end > s)
}

fn keep_doc_issue(
    issue: &Issue,
    chunk_char_start: usize,
    code_spans: &[(usize, usize)],
    suppress_first_cap: bool,
    opts: DocumentOptions,
) -> bool {
    if issue.kind == IssueKind::LowercaseSentenceStart
        && (opts.auto_capitalize
            || (suppress_first_cap && chunk_char_start == 0 && issue.span.start == 0))
    {
        return false;
    }
    let local_start = chunk_char_start + issue.span.start;
    let local_end = chunk_char_start + issue.span.end;
    !overlaps_any(local_start, local_end, code_spans)
}

#[allow(clippy::too_many_arguments)]
fn build_edit(
    issue: &Issue,
    chunk_str: &str,
    chunk_char_start: usize,
    base_byte: usize,
    base_char: usize,
    base_utf16: usize,
    rel_bytes: &[usize],
    rel_utf16: &[usize],
    chunk_char_len: usize,
    include_suggestions: bool,
) -> Option<DocumentEdit> {
    let (local_s, local_e, replacement) = match issue.fix.as_ref() {
        Some(Fix::Delete { start, end }) => (*start, *end, Some(String::new())),
        Some(Fix::Replace { start, end, text }) => (*start, *end, Some(text.clone())),
        Some(Fix::Insert { at, text }) => (*at, *at, Some(text.clone())),
        None => {
            let explicit = explicit_suggestion_fix(issue);
            (issue.span.start, issue.span.end, explicit)
        }
    };

    if local_s > local_e || local_e > chunk_char_len {
        return None;
    }
    if !include_suggestions && replacement.is_none() {
        return None;
    }

    let c_s = chunk_char_start + local_s;
    let c_e = chunk_char_start + local_e;
    let chunk_base_byte = rel_bytes[chunk_char_start];
    let sub_b_s = rel_bytes[c_s] - chunk_base_byte;
    let sub_b_e = rel_bytes[c_e] - chunk_base_byte;
    let orig = chunk_str.get(sub_b_s..sub_b_e)?.to_string();

    if replacement.as_deref() == Some(orig.as_str()) {
        return None;
    }

    Some(DocumentEdit {
        byte_start: base_byte + rel_bytes[c_s],
        byte_end: base_byte + rel_bytes[c_e],
        char_start: base_char + c_s,
        char_end: base_char + c_e,
        utf16_start: base_utf16 + rel_utf16[c_s],
        utf16_end: base_utf16 + rel_utf16[c_e],
        original: orig,
        replacement,
        message: issue.message.clone(),
        kind: issue.kind,
        confidence: issue.confidence,
        auto_fixable: issue.auto_fixable,
    })
}

fn explicit_suggestion_fix(issue: &Issue) -> Option<String> {
    if issue.confidence < EXPLICIT_MIN_CONFIDENCE {
        return None;
    }
    let first = issue.suggestions.first().map(String::as_str).unwrap_or("");
    match issue.kind {
        IssueKind::Spelling if !first.is_empty() && !first.chars().any(char::is_control) => {
            Some(first.to_string())
        }
        IssueKind::CommaAtEnd => Some(".".to_string()),
        _ => None,
    }
}

/// Chia slice ký tự dài thành các đoạn ≤ `soft_max` tại ranh giới câu an toàn (hoặc khoảng
/// trắng nếu không có dấu kết câu) mà không cắt giữa URL/email/số thập phân/từ viết tắt.
fn split_chunks(chars: &[char], soft_max: usize) -> Vec<(usize, usize)> {
    if chars.len() <= soft_max {
        return vec![(0, chars.len())];
    }
    let masked = mask::masked_ranges_chars(chars);
    let mut out = Vec::new();
    let mut start = 0usize;

    while start < chars.len() {
        if chars.len() - start <= soft_max {
            out.push((start, chars.len()));
            break;
        }
        let hard_end = (start + soft_max).min(chars.len());
        let mut split_at: Option<usize> = None;

        // Ưu tiên ranh giới kết câu (`.`/`!`/`?` + khoảng trắng) trong vùng [start+80..=hard_end].
        let min_pos = (start + 40).min(hard_end);
        let mut i = hard_end;
        while i > min_pos {
            i -= 1;
            if !matches!(chars[i], '.' | '!' | '?') {
                continue;
            }
            if in_sorted_ranges(i, &masked) {
                continue;
            }
            if chars[i] == '.' && is_safe_split_abbrev(chars, i) {
                continue;
            }
            if i + 1 < chars.len() && chars[i + 1].is_whitespace() {
                let mut next = i + 1;
                while next < chars.len() && chars[next].is_whitespace() {
                    next += 1;
                }
                if next < chars.len() {
                    split_at = Some(next);
                    break;
                }
            }
        }
        // Fallback: cắt tại khoảng trắng gần `hard_end` để giữ tuyến tính ngay cả văn bản không dấu câu.
        if split_at.is_none() {
            let mut j = hard_end;
            while j > start {
                j -= 1;
                if chars[j].is_whitespace() && !in_sorted_ranges(j, &masked) && j + 1 < chars.len()
                {
                    split_at = Some(j + 1);
                    break;
                }
            }
        }
        let end = split_at.unwrap_or(hard_end).max(start + 1);
        out.push((start, end));
        start = end;
    }
    out
}

/// Kiểm tra vị trí ký tự có nằm trong danh sách khoảng che đã sắp theo `start` không (O(log U)).
fn in_sorted_ranges(pos: usize, ranges: &[(usize, usize)]) -> bool {
    let idx = ranges.partition_point(|&(ms, _)| ms <= pos);
    idx > 0 && pos < ranges[idx - 1].1
}

/// Từ viết tắt / số thập phân trước dấu `.` ở vị trí `dot` — tránh cắt giữa câu.
fn is_safe_split_abbrev(chars: &[char], dot: usize) -> bool {
    if dot == 0 {
        return true;
    }
    if chars[dot - 1].is_ascii_digit() && chars.get(dot + 1).is_some_and(|c| c.is_ascii_digit()) {
        return true;
    }
    let mut start = dot;
    while start > 0 && (chars[start - 1].is_alphabetic() || chars[start - 1] == '.') {
        start -= 1;
    }
    let word: String = chars[start..dot].iter().collect();
    matches!(
        word.as_str(),
        "TP" | "TS"
            | "ThS"
            | "PGS"
            | "GS"
            | "Mr"
            | "Mrs"
            | "Ms"
            | "Dr"
            | "Prof"
            | "e.g"
            | "i.e"
            | "vs"
            | "etc"
    )
}

/// Chọn tập sửa không chồng lấn: ưu tiên `auto_fixable` trước, sau đó độ tin cậy cao hơn,
/// rồi trả về theo thứ tự tăng dần trong tài liệu.
fn resolve_overlaps(edits: &mut Vec<DocumentEdit>) {
    if edits.len() <= 1 {
        return;
    }
    edits.sort_by_key(|e| {
        (
            !e.auto_fixable,
            Reverse(e.confidence),
            e.byte_start,
            e.byte_end,
            e.kind,
        )
    });
    let mut ranges: BTreeMap<usize, usize> = BTreeMap::new();
    let mut inserts: BTreeSet<usize> = BTreeSet::new();
    let mut kept: Vec<DocumentEdit> = Vec::with_capacity(edits.len());

    for e in edits.drain(..) {
        let s = e.byte_start;
        let end = e.byte_end;
        let overlaps = if s == end {
            inserts.contains(&s)
                || ranges
                    .range(..=s)
                    .next_back()
                    .is_some_and(|(&_, &pe)| pe > s)
        } else {
            ranges
                .range(..end)
                .next_back()
                .is_some_and(|(&_, &pe)| pe > s)
                || inserts.range(s..end).next().is_some()
        };
        if overlaps {
            continue;
        }
        if s == end {
            inserts.insert(s);
        } else {
            ranges.insert(s, end);
        }
        kept.push(e);
    }

    kept.sort_by_key(|e| (e.byte_start, e.byte_end));
    *edits = kept;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_edit(
        start: usize,
        end: usize,
        auto_fixable: bool,
        confidence: u8,
        kind: IssueKind,
    ) -> DocumentEdit {
        DocumentEdit {
            byte_start: start,
            byte_end: end,
            char_start: start,
            char_end: end,
            utf16_start: start,
            utf16_end: end,
            original: "x".repeat(end.saturating_sub(start)),
            replacement: Some("y".to_string()),
            message: String::new(),
            kind,
            confidence,
            auto_fixable,
        }
    }

    #[test]
    fn sel1_resolve_overlaps_prefers_auto_fixable_and_higher_confidence_over_earlier_start() {
        let mut edits = vec![
            dummy_edit(0, 8, false, 60, IssueKind::Spelling),
            dummy_edit(4, 10, true, 95, IssueKind::DuplicateWord),
            dummy_edit(12, 16, true, 80, IssueKind::DoubleSpace),
            dummy_edit(12, 16, false, 99, IssueKind::CommaAtEnd),
        ];
        resolve_overlaps(&mut edits);
        assert_eq!(edits.len(), 2);
        assert_eq!((edits[0].byte_start, edits[0].byte_end), (4, 10));
        assert_eq!(edits[0].kind, IssueKind::DuplicateWord);
        assert_eq!((edits[1].byte_start, edits[1].byte_end), (12, 16));
        assert_eq!(edits[1].kind, IssueKind::DoubleSpace);
    }
}
