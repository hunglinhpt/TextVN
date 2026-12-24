// SPDX-License-Identifier: GPL-3.0-or-later
//! E227: chữ thật trước con trỏ có còn khớp câu engine đang nhớ (`Engine::recent`) không.
//!
//! Bấm chuột dời con trỏ trong cùng một ô không sinh phím nào, nên engine vẫn tin câu cũ nằm ngay trước con trỏ: viết
//! hoa sai chỗ, gợi ý nối tiếp câu khác, Tab nhận gợi ý xoá nhầm chữ. Adapter đọc được văn bản thì hỏi hàm này trước
//! phím đầu tiên sau khi dừng tay.
//!
//! So lỏng có chủ đích, vì quên nhầm câu đang gõ cũng là lỗi: không kể hoa/thường, dấu tiếng Việt, dấu cách cứng, ký tự vô hình của
//! trình soạn thảo web, dấu nháy cong và dấu ba chấm mà ứng dụng tự đổi.

/// Số ký tự cuối (đã chuẩn hoá) đem so.
const WINDOW: usize = 12;
/// Văn bản đọc được ngắn hơn câu đang nhớ (dòng bị ngắt hiển thị) chỉ coi là khớp khi trùng ít nhất chừng này ký tự.
const MIN_PARTIAL: usize = 4;

struct Tail {
    /// Ký tự cuối đứng trước, tối đa [`WINDOW`], dừng ở đầu dòng.
    chars: Vec<char>,
    /// Đã gặp dấu xuống dòng ngay trước phần `chars`.
    line_start: bool,
}

fn is_newline(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{2028}' | '\u{2029}'
    )
}

fn tail(rev: impl Iterator<Item = char>) -> Tail {
    let mut out = Tail {
        chars: Vec::with_capacity(WINDOW),
        line_start: false,
    };
    for c in rev {
        if is_newline(c) {
            out.line_start = true;
            break;
        }
        let c = match c {
            '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{FEFF}' => continue,
            // Ứng dụng có thể tách hoặc gộp dấu (NFD/NFC) khi lưu: chỉ so chữ gốc.
            '\u{300}'..='\u{36F}' => continue,
            '\u{A0}' | '\u{202F}' => ' ',
            '\u{2026}' => '.',
            '\u{201C}' | '\u{201D}' => '"',
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{2013}' | '\u{2014}' => '-',
            c => {
                let base = crate::transform::charset::strip_diacritics(&[c]);
                let c = base.first().copied().unwrap_or(c);
                c.to_lowercase().next().unwrap_or(c)
            }
        };
        // "..." và "…" là một; "--" và "—" là một.
        if matches!(c, '.' | '-') && out.chars.last() == Some(&c) {
            continue;
        }
        out.chars.push(c);
        if out.chars.len() == WINDOW {
            break;
        }
    }
    out
}

/// `before` = chữ thật trước con trỏ; `text_after` = sau con trỏ còn chữ. Trả `false` khi chắc con trỏ không còn đứng
/// sau câu đang nhớ `recent`.
#[must_use]
pub fn context_matches(recent: &[char], before: &str, text_after: bool) -> bool {
    if recent.is_empty() {
        return true;
    }
    let known = tail(recent.iter().rev().copied());
    let doc = tail(before.chars().rev());
    if known.chars.is_empty() {
        // Vừa Enter: đầu dòng, hoặc sau dấu đầu dòng/thụt lề ứng dụng tự chèn. Có chữ cái = con trỏ ở giữa câu khác.
        return !doc.chars.iter().any(|c| c.is_alphabetic());
    }
    let n = known.chars.len().min(doc.chars.len());
    let same = known.chars[..n] == doc.chars[..n];
    if doc.chars.len() >= known.chars.len() {
        return same;
    }
    if same && n >= MIN_PARTIAL {
        return true;
    }
    // Ứng dụng chỉ đưa ra vài ký tự và sau con trỏ cũng không có gì: không đủ căn cứ để quên câu.
    !text_after
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(recent: &str, before: &str, after: bool) -> bool {
        context_matches(&recent.chars().collect::<Vec<_>>(), before, after)
    }

    #[test]
    fn e227_khop_khi_con_tro_dung_yen() {
        assert!(m("", "bất kỳ", true));
        assert!(m("xin chào. ", "Hôm qua. Xin chào. ", false));
        assert!(m("xin chào. ", "Xin chào.\u{A0}", true));
        assert!(m(
            "anh nói \"đi\"... ",
            "Anh nói \u{201C}đi\u{201D}\u{2026} ",
            false
        ));
        assert!(m("chào ", "\u{FEFF}ch\u{200B}ào ", false));
        // Ứng dụng tách dấu, hoặc bộ gõ xuất Unicode tổ hợp mà ứng dụng gộp lại.
        assert!(m(
            "được rồi. ",
            "d\u{1B0}\u{1A1}\u{323}c rồi. ".replace('d', "đ").as_str(),
            true
        ));
        assert!(m("vie\u{302}\u{323}t nam. ", "Việt Nam. ", true));
        // Bảng mã VNI: câu nhớ và chữ trong ứng dụng cùng là glyph VNI.
        assert!(m("toâi ñi hoïc. ", "Toâi ñi hoïc. ", true));
        // Câu nhớ dài hơn dòng đọc được (dòng ngắt hiển thị).
        assert!(m("hôm nay trời đẹp ", "đẹp ", true));
        // Sau Enter: ô trống, đầu dòng, thụt lề, dấu đầu dòng tự chèn.
        for before in ["", "dòng trên\n", "dòng trên\r\n    ", "a\r- "] {
            assert!(m("dòng trên\n", before, true), "{before:?}");
        }
    }

    #[test]
    fn e227_khong_khop_khi_con_tro_da_doi() {
        assert!(!m("xong. ", "", true));
        assert!(!m("xong. ", "một câu khác hẳn", false));
        assert!(!m("xong. ", " ", true));
        assert!(!m("xong. ", "dòng trên\n", true));
        // Enter xong mà trước con trỏ vẫn là chữ: ô tìm kiếm, hoặc đã bấm chuột vào giữa câu cũ.
        assert!(!m("tìm\n", "tìm", false));
    }

    #[test]
    fn e227_bien_ung_dung_khong_dua_du_chu() {
        // Ứng dụng trả rỗng hoặc vài ký tự, sau con trỏ cũng rỗng ⇒ không kết luận.
        assert!(m("xong. ", "", false));
        assert!(m("const abc ", "c ", false));
        assert!(!m("const abc ", "c ", true));
    }
}
