// SPDX-License-Identifier: GPL-3.0-or-later
//! Tên riêng viết thường ("hà nội", "microsoft store", "nguyễn văn an") phải viết hoa.
//!
//! Hai nguồn, đều đóng để không bêu chữ thường hợp lệ:
//! - danh sách tên trong `data/assist/proper_nouns.txt`, khớp dài nhất trước, từ trái sang phải;
//! - họ tên người: họ Việt + tên đệm "văn"/"thị" + một âm tiết. Riêng "nguyễn", "huỳnh" chỉ là họ nên luôn viết hoa.
//!
//! Tên đã đúng vẫn được "tiêu thụ" khi quét: trong "Việt Nam định đi" không có "Nam Định".

use std::collections::HashMap;
use std::sync::OnceLock;

use super::{issue, Ctx};
use crate::tokenize::{Token, TokenKind};
use crate::{Fix, Issue, IssueKind, Span};

const DATA: &str = include_str!("../../../data/assist/proper_nouns.txt");

/// Họ Việt. Phần lớn cũng là từ thường ("phạm luật", "lê bước") nên chỉ tính khi có tên đệm theo sau.
const SURNAMES: &[&str] = &[
    "nguyễn", "trần", "lê", "phạm", "hoàng", "huỳnh", "phan", "vũ", "võ", "đặng", "bùi", "đỗ",
    "hồ", "ngô", "dương", "lý", "đinh", "đoàn", "trịnh", "trương", "mai", "đào", "lương", "tạ",
];
/// Họ không bao giờ là từ thường.
const SURNAMES_ALWAYS: &[&str] = &["nguyễn", "huỳnh"];
const MIDDLE_NAMES: &[&str] = &["văn", "thị"];

struct Name {
    words: Vec<&'static str>,
    not_after: Option<&'static str>,
}

/// Tên theo âm tiết đầu (chữ thường), tên dài đứng trước.
fn names() -> &'static HashMap<String, Vec<Name>> {
    static CACHE: OnceLock<HashMap<String, Vec<Name>>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut map: HashMap<String, Vec<Name>> = HashMap::new();
        for line in DATA
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let (name, not_after) = match line.split_once('\t') {
                Some((name, rest)) => (name, rest.trim().strip_prefix('!')),
                None => (line, None),
            };
            let words: Vec<&'static str> = name.split_whitespace().collect();
            if let Some(first) = words.first() {
                map.entry(first.to_lowercase())
                    .or_default()
                    .push(Name { words, not_after });
            }
        }
        for list in map.values_mut() {
            list.sort_by_key(|n| std::cmp::Reverse(n.words.len()));
        }
        map
    })
}

/// Chữ hoa đầu, phần còn lại giữ nguyên.
fn title(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// Các âm tiết liền nhau từ `at`, cách nhau đúng một dấu cách.
fn run<'t>(ctx: &'t Ctx, at: usize, max: usize) -> Vec<&'t Token> {
    let mut out: Vec<&Token> = Vec::with_capacity(max);
    for token in &ctx.tokens[at..] {
        match token.kind {
            TokenKind::Word if out.last().is_none_or(|p| p.end + 1 == token.start) => {
                out.push(token);
                if out.len() == max {
                    break;
                }
            }
            TokenKind::Space if token.end - token.start == 1 && ctx.chars[token.start] == ' ' => {}
            _ => break,
        }
    }
    out
}

/// Tên bắt đầu ở `at`: số âm tiết và cách viết đúng.
fn name_at(words: &[String], prev: Option<&str>) -> Option<(usize, String)> {
    let first = words.first()?;
    if let Some(name) = names().get(first).and_then(|list| {
        list.iter().find(|n| {
            n.words.len() <= words.len()
                && n.words
                    .iter()
                    .zip(words)
                    .all(|(want, got)| want.to_lowercase() == *got)
                && n.not_after.is_none_or(|w| prev != Some(w))
        })
    }) {
        return Some((name.words.len(), name.words.join(" ")));
    }
    if !SURNAMES.contains(&first.as_str()) {
        return None;
    }
    if words.len() >= 3 && MIDDLE_NAMES.contains(&words[1].as_str()) {
        let full: Vec<String> = words[..3].iter().map(|w| title(w)).collect();
        return Some((3, full.join(" ")));
    }
    SURNAMES_ALWAYS
        .contains(&first.as_str())
        .then(|| (1, title(first)))
}

/// Chữ liền kề cho thấy đây là tên miền, tài khoản, tên tệp hay mã chứ không phải tên trong câu.
fn glued(ctx: &Ctx, start: usize, end: usize) -> bool {
    const JOINERS: &[char] = &['@', '#', '_', '/', '\\', '-', '.', ':', '&', '=', '$', '~'];
    let before = start.checked_sub(1).and_then(|i| ctx.chars.get(i));
    if before.is_some_and(|c| JOINERS.contains(c) || c.is_alphanumeric()) {
        return true;
    }
    match (ctx.chars.get(end), ctx.chars.get(end + 1)) {
        (Some(c), _) if c.is_alphanumeric() || matches!(c, '@' | '_' | '/' | '\\') => true,
        (Some(c), Some(next)) => JOINERS.contains(c) && next.is_alphanumeric(),
        _ => false,
    }
}

/// Báo tên riêng chưa viết hoa đúng. Chạy sau các luật khác: nhường mọi lỗi đã báo cùng chỗ, trừ "chữ thường đầu câu"
/// (bản sửa ở đây đã gồm nó).
pub fn check(ctx: &Ctx, out: &mut Vec<Issue>) {
    const LONGEST: usize = 4;
    if super::capitalize_sentence::looks_like_code_or_list(ctx) {
        return;
    }
    let mut prev: Option<String> = None;
    let mut at = 0;
    while at < ctx.tokens.len() {
        if ctx.tokens[at].kind != TokenKind::Word {
            at += 1;
            continue;
        }
        let tokens = run(ctx, at, LONGEST);
        let words: Vec<String> = tokens
            .iter()
            .map(|t| ctx.token_text(t).to_lowercase())
            .collect();
        let Some((len, right)) = name_at(&words, prev.as_deref()) else {
            prev = words.into_iter().next();
            at += 1;
            continue;
        };
        let (start, end) = (tokens[0].start, tokens[len - 1].end);
        prev = words.into_iter().nth(len - 1);
        while at < ctx.tokens.len() && ctx.tokens[at].start < end {
            at += 1;
        }
        let typed: String = ctx.chars[start..end].iter().collect();
        // Âm tiết viết thường trong tên ("châu Âu") giữ như người dùng gõ.
        let right: String = right
            .split(' ')
            .zip(typed.split(' '))
            .map(|(want, got)| {
                if want.chars().any(char::is_uppercase) {
                    want
                } else {
                    got
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        // Viết hoa toàn bộ là chủ ý (tiêu đề).
        let shouting = typed
            .split(' ')
            .any(|w| w.chars().count() > 1 && w.chars().all(char::is_uppercase));
        if typed == right || shouting || ctx.is_masked(start, end) || glued(ctx, start, end) {
            continue;
        }
        let overlaps = |i: &Issue| i.span.start < end && start < i.span.end;
        if out
            .iter()
            .any(|i| overlaps(i) && i.kind != IssueKind::LowercaseSentenceStart)
        {
            continue;
        }
        out.retain(|i| !overlaps(i));
        out.push(issue(
            IssueKind::LowercasePronoun,
            Span { start, end },
            format!("Tên riêng viết hoa: \"{right}\""),
            vec![right.clone()],
            Fix::Replace {
                start,
                end,
                text: right,
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed(text: &str) -> String {
        let issues: Vec<Issue> = crate::check(text)
            .into_iter()
            .filter(|i| i.kind == IssueKind::LowercasePronoun)
            .collect();
        let mut chars: Vec<char> = text.chars().collect();
        for i in issues.iter().rev() {
            assert!(i.auto_fixable);
            chars.splice(i.span.start..i.span.end, i.suggestions[0].chars());
        }
        chars.into_iter().collect()
    }

    #[test]
    fn ten_rieng_viet_thuong_duoc_viet_hoa() {
        for (typed, want) in [
            ("tôi sống ở hà nội", "tôi sống ở Hà Nội"),
            ("Tôi sống ở Hà nội.", "Tôi sống ở Hà Nội."),
            (
                "tải trên microsoft store nhé",
                "tải trên Microsoft Store nhé",
            ),
            ("mua iphone hay Ipad", "mua iPhone hay iPad"),
            ("xem youtube và Youtube", "xem YouTube và YouTube"),
            ("anh nguyễn văn an đã đến", "anh Nguyễn Văn An đã đến"),
            ("chị lê thị hoa đã đến", "chị Lê Thị Hoa đã đến"),
            ("gửi anh nguyễn hợp đồng", "gửi anh Nguyễn hợp đồng"),
            ("quê ở nghệ an và nam định", "quê ở Nghệ An và Nam Định"),
            ("bay sang châu âu", "bay sang châu Âu"),
            ("see you on monday in london", "see you on Monday in London"),
        ] {
            assert_eq!(fixed(typed), want);
        }
    }

    #[test]
    fn khong_dung_vao_tu_thuong() {
        for text in [
            "công nghệ an toàn cho mọi nhà",
            "Việt Nam định tổ chức giải đấu",
            "cây này cao bằng nhau hết",
            "họ vi phạm luật giao thông",
            "quả lê này rất ngọt",
            "Châu Âu và châu Âu đều đúng",
            "hội an ninh mạng đã họp",
            "Tôi sống ở Hà Nội.",
            "THÔNG BÁO HÀ NỘI NGHỈ LỄ",
            "xem google.com và mail an@gmail.com nhé",
            "mở thư mục d/google_drive nhé",
            "nhắn #vietnam hoặc @facebook nhé",
        ] {
            assert_eq!(fixed(text), text);
        }
    }

    /// Biên: tên ở đầu câu chỉ một lỗi, không chồng lỗi chữ thường đầu câu; cách hai dấu cách thì không ghép thành tên.
    #[test]
    fn bien_dau_cau_va_dau_cach() {
        let issues = crate::check_sentence("hà nội hôm nay mưa to");
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].suggestions, ["Hà Nội"]);
        assert_eq!(fixed("tôi ở hà  nội hôm nay"), "tôi ở hà  nội hôm nay");
        assert_eq!(fixed("tôi ở hà"), "tôi ở hà");
    }

    #[test]
    fn du_lieu_khong_trung_va_co_chu_hoa() {
        let mut seen = std::collections::HashSet::new();
        for name in names().values().flatten() {
            let text = name.words.join(" ");
            assert!(text.chars().any(char::is_uppercase), "{text}");
            assert!(name.words.len() <= 4, "{text}");
            assert!(seen.insert(text.to_lowercase()), "trùng: {text}");
        }
        assert!(seen.len() > 150);
    }
}
