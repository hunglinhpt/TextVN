// SPDX-License-Identifier: GPL-3.0-or-later
//! ASSIST-1 — Bo xep hang va phat hien nham lan chinh ta / ngu canh tieng Viet
//! theo 6 nhom: `s/x`, `ch/tr`, `d/gi/r`, `hoi/nga`, `l/n`, va `ngu canh thanh`.
//!
//! Nguyen tac chong bao dong gia (FP = 0):
//! - Moi luat la mot n-gram (bigram hoac trigram) da duoc ra soat nghia song,
//!   noi tu sai (`wrong`) dung le trong tu dien am tiet nhung **vo nghia / sai**
//!   trong ngu canh `prev .. wrong .. next [next2]`.
//! - Chi bao khi:
//!   1. `score_margin >= MIN_SCORE_MARGIN`,
//!   2. Tu thay the (`right`) duoc `ctx.dict.contains(rule.right)` xac nhan
//!      (fail-open neu dict tu choi),
//!   3. Vung n-gram khong bi che (`ctx.is_masked`) va khong chong span da co.
//! - Bang [`RULES`] duoc sap xep tang dan theo `wrong` (UTF-8 `Ord`) de tra
//!   cuu nhi phan `O(log N)` va 0 cap phat tren cac token khong khop.

use super::{issue, preserve_case, Ctx};
use crate::rules::language::Lang;
use crate::tokenize::TokenKind;
use crate::{Fix, Issue, IssueKind, Span};

/// Nguong chenh lech diem toi thieu de bao loi (chong FP = 0).
pub const MIN_SCORE_MARGIN: u8 = 80;

/// Phan nhom nham lan chinh ta tieng Viet trong [`RULES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConfusionClass {
    /// Nham am dau `s` / `x`.
    SX,
    /// Nham am dau `ch` / `tr`.
    ChTr,
    /// Nham am dau `d` / `gi` / `r`.
    DGiR,
    /// Nham thanh `hỏi` / `ngã`.
    HoiNga,
    /// Nham am dau `l` / `n`.
    LN,
    /// Nham thanh dieu / phu am chi phan biet duoc theo ngu canh cau.
    ContextTone,
}

impl ConfusionClass {
    /// Nhan hien thi ngan cho thong diep loi.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SX => "s/x",
            Self::ChTr => "ch/tr",
            Self::DGiR => "d/gi/r",
            Self::HoiNga => "hỏi/ngã",
            Self::LN => "l/n",
            Self::ContextTone => "ngữ cảnh thanh",
        }
    }
}

/// Mot luat xep hang n-gram cho tu `wrong` trong ngu canh lien ke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfusionRule {
    /// Nhom loi nham lan.
    pub class: ConfusionClass,
    /// Tu dung ngay truoc `wrong` (chu thuong), neu can.
    pub prev: Option<&'static str>,
    /// Am tiet sai dang xet (chu thuong).
    pub wrong: &'static str,
    /// Tu dung ngay sau `wrong` (chu thuong), neu can.
    pub next: Option<&'static str>,
    /// Tu thu hai sau `wrong` (chu thuong), neu can cho trigram.
    pub next2: Option<&'static str>,
    /// Am tiet thay the dung (chu thuong).
    pub right: &'static str,
    /// Chenh lech diem ngu canh giua `right` va `wrong` (`>= MIN_SCORE_MARGIN`).
    pub score_margin: u8,
}

impl ConfusionRule {
    const fn specificity(&self) -> u8 {
        (self.prev.is_some() as u8) + (self.next.is_some() as u8) + (self.next2.is_some() as u8)
    }
}

const fn r_prev(
    class: ConfusionClass,
    prev: &'static str,
    wrong: &'static str,
    right: &'static str,
    score_margin: u8,
) -> ConfusionRule {
    ConfusionRule {
        class,
        prev: Some(prev),
        wrong,
        next: None,
        next2: None,
        right,
        score_margin,
    }
}

const fn r_next(
    class: ConfusionClass,
    wrong: &'static str,
    next: &'static str,
    right: &'static str,
    score_margin: u8,
) -> ConfusionRule {
    ConfusionRule {
        class,
        prev: None,
        wrong,
        next: Some(next),
        next2: None,
        right,
        score_margin,
    }
}

const fn r_next2(
    class: ConfusionClass,
    wrong: &'static str,
    next: &'static str,
    next2: &'static str,
    right: &'static str,
    score_margin: u8,
) -> ConfusionRule {
    ConfusionRule {
        class,
        prev: None,
        wrong,
        next: Some(next),
        next2: Some(next2),
        right,
        score_margin,
    }
}

/// Bang luat n-gram sap xep **chat che** theo `wrong` tang dan (UTF-8 `Ord`).
pub const RULES: &[ConfusionRule] = &[
    // ---- b ----
    r_next(ConfusionClass::HoiNga, "biễu", "diễn", "biểu", 95),
    r_next(ConfusionClass::HoiNga, "biễu", "mẫu", "biểu", 95),
    r_next(ConfusionClass::HoiNga, "biễu", "tượng", "biểu", 95),
    r_prev(ConfusionClass::HoiNga, "cơn", "bảo", "bão", 90),
    r_prev(ConfusionClass::HoiNga, "học", "bỏng", "bổng", 90),
    // ---- c ----
    r_next(ConfusionClass::ChTr, "chao", "đổi", "trao", 90),
    r_next(ConfusionClass::ChTr, "chiển", "khai", "triển", 95),
    r_next(ConfusionClass::ChTr, "chung", "bình", "trung", 90),
    r_next(ConfusionClass::ChTr, "chung", "thành", "trung", 92),
    r_next(ConfusionClass::ChTr, "chung", "thực", "trung", 92),
    r_next(ConfusionClass::ChTr, "chung", "tâm", "trung", 92),
    r_prev(ConfusionClass::ChTr, "tập", "chung", "trung", 95),
    r_next(ConfusionClass::HoiNga, "chuẫn", "mực", "chuẩn", 95),
    r_prev(ConfusionClass::HoiNga, "tiêu", "chuẫn", "chuẩn", 95),
    r_next(ConfusionClass::ChTr, "chách", "nhiệm", "trách", 95),
    r_next(ConfusionClass::ChTr, "chân", "trọng", "trân", 92),
    r_next(ConfusionClass::ChTr, "chình", "bày", "trình", 95),
    r_prev(ConfusionClass::ChTr, "chỉ", "chích", "trích", 95),
    r_next(ConfusionClass::ChTr, "chải", "nghiệm", "trải", 95),
    r_prev(ConfusionClass::HoiNga, "vững", "chải", "chãi", 95),
    r_prev(ConfusionClass::HoiNga, "sửa", "chửa", "chữa", 92),
    r_next(ConfusionClass::ChTr, "chực", "tiếp", "trực", 95),
    r_next(ConfusionClass::HoiNga, "cãi", "cách", "cải", 92),
    r_next(ConfusionClass::HoiNga, "cãi", "thiện", "cải", 92),
    r_next(ConfusionClass::HoiNga, "cãi", "tiến", "cải", 92),
    r_prev(ConfusionClass::HoiNga, "bàn", "cải", "cãi", 92),
    r_prev(ConfusionClass::HoiNga, "tranh", "cải", "cãi", 92),
    r_prev(ConfusionClass::HoiNga, "linh", "cửu", "cữu", 95),
    // ---- d ----
    r_next(ConfusionClass::DGiR, "da", "đình", "gia", 95),
    r_prev(ConfusionClass::DGiR, "diễn", "da", "ra", 92),
    r_next(ConfusionClass::HoiNga, "diển", "biến", "diễn", 95),
    r_next(ConfusionClass::HoiNga, "diển", "xuất", "diễn", 95),
    r_next(ConfusionClass::HoiNga, "diển", "đàn", "diễn", 95),
    r_prev(ConfusionClass::DGiR, "rủi", "do", "ro", 92),
    r_prev(ConfusionClass::DGiR, "rõ", "dàng", "ràng", 95),
    r_next(ConfusionClass::DGiR, "dám", "sát", "giám", 92),
    r_next(ConfusionClass::DGiR, "dám", "đốc", "giám", 95),
    r_next(ConfusionClass::DGiR, "dáo", "dục", "giáo", 95),
    r_prev(ConfusionClass::DGiR, "rộng", "dãi", "rãi", 95),
    r_next(ConfusionClass::DGiR, "dút", "gọn", "rút", 92),
    r_prev(ConfusionClass::HoiNga, "bảo", "dưởng", "dưỡng", 95),
    r_prev(ConfusionClass::HoiNga, "dinh", "dưởng", "dưỡng", 95),
    r_next(ConfusionClass::DGiR, "dả", "sử", "giả", 92),
    r_next(ConfusionClass::DGiR, "dải", "quyết", "giải", 95),
    r_next(ConfusionClass::DGiR, "dải", "thích", "giải", 95),
    r_next(ConfusionClass::DGiR, "dới", "thiệu", "giới", 95),
    // ---- g ----
    r_next(ConfusionClass::DGiR, "giữ", "liệu", "dữ", 95),
    // ---- h ----
    r_prev(ConfusionClass::ContextTone, "ảnh", "hường", "hưởng", 95),
    r_next(ConfusionClass::HoiNga, "hổ", "trợ", "hỗ", 95),
    // ---- k ----
    r_next(ConfusionClass::HoiNga, "khản", "cấp", "khẩn", 95),
    r_next(ConfusionClass::HoiNga, "kỷ", "năng", "kỹ", 95),
    r_next(ConfusionClass::HoiNga, "kỷ", "sư", "kỹ", 95),
    r_next(ConfusionClass::HoiNga, "kỷ", "thuật", "kỹ", 95),
    r_next(ConfusionClass::HoiNga, "kỹ", "luật", "kỷ", 95),
    r_next(ConfusionClass::HoiNga, "kỹ", "niệm", "kỷ", 95),
    // ---- l ----
    r_next(ConfusionClass::LN, "lâng", "cao", "nâng", 95),
    r_next(ConfusionClass::LN, "lâng", "cấp", "nâng", 95),
    r_next(ConfusionClass::LN, "lói", "chuyện", "nói", 92),
    r_next(ConfusionClass::LN, "lóng", "nảy", "nóng", 92),
    r_next(ConfusionClass::LN, "lông", "nghiệp", "nông", 95),
    r_next(ConfusionClass::LN, "lăng", "lượng", "năng", 95),
    r_next(ConfusionClass::LN, "lăng", "lực", "năng", 95),
    r_next(ConfusionClass::LN, "lăng", "suất", "năng", 95),
    r_next(ConfusionClass::LN, "lước", "ngoài", "nước", 95),
    r_next(ConfusionClass::HoiNga, "lảng", "mạn", "lãng", 95),
    r_next(ConfusionClass::HoiNga, "lảng", "phí", "lãng", 95),
    r_next(ConfusionClass::HoiNga, "lảnh", "thổ", "lãnh", 95),
    r_next(ConfusionClass::HoiNga, "lảnh", "đạo", "lãnh", 95),
    r_next(ConfusionClass::LN, "lấu", "ăn", "nấu", 92),
    r_next(ConfusionClass::LN, "lắm", "bắt", "nắm", 95),
    r_next(ConfusionClass::LN, "lền", "tảng", "nền", 95),
    r_next(ConfusionClass::HoiNga, "lể", "hội", "lễ", 95),
    r_next(ConfusionClass::HoiNga, "lể", "phép", "lễ", 95),
    r_next(ConfusionClass::LN, "lổi", "bật", "nổi", 95),
    r_next(ConfusionClass::LN, "lổi", "tiếng", "nổi", 95),
    r_next(ConfusionClass::LN, "lỗ", "lực", "nỗ", 95),
    r_next(ConfusionClass::LN, "lội", "bộ", "nội", 95),
    r_next(ConfusionClass::LN, "lội", "dung", "nội", 95),
    // ---- m ----
    r_prev(ConfusionClass::HoiNga, "khuyến", "mải", "mãi", 95),
    r_prev(ConfusionClass::HoiNga, "mỹ", "mản", "mãn", 95),
    r_next(ConfusionClass::HoiNga, "mẩu", "giáo", "mẫu", 95),
    r_next(ConfusionClass::ContextTone, "mặc", "nước", "mặt", 92),
    // ---- n ----
    r_next(ConfusionClass::HoiNga, "ngẩu", "nhiên", "ngẫu", 95),
    r_prev(ConfusionClass::HoiNga, "kiên", "nhẩn", "nhẫn", 95),
    r_next(ConfusionClass::HoiNga, "nhẩn", "nại", "nhẫn", 95),
    r_next(ConfusionClass::LN, "niên", "hệ", "liên", 95),
    r_next(ConfusionClass::LN, "niên", "quan", "liên", 95),
    r_next(ConfusionClass::LN, "niên", "tục", "liên", 95),
    r_prev(ConfusionClass::LN, "dữ", "niệu", "liệu", 95),
    r_prev(ConfusionClass::LN, "nguyên", "niệu", "liệu", 95),
    r_prev(ConfusionClass::LN, "tài", "niệu", "liệu", 95),
    r_next(ConfusionClass::LN, "nàm", "việc", "làm", 95),
    r_next(ConfusionClass::LN, "nãng", "phí", "lãng", 95),
    r_next(ConfusionClass::LN, "nãnh", "đạo", "lãnh", 95),
    r_next(ConfusionClass::LN, "nĩnh", "vực", "lĩnh", 95),
    r_next(ConfusionClass::LN, "nưu", "ý", "lưu", 95),
    r_next(ConfusionClass::LN, "nạc", "quan", "lạc", 95),
    r_next(ConfusionClass::LN, "nịch", "sử", "lịch", 95),
    r_next(ConfusionClass::LN, "nịch", "sự", "lịch", 95),
    r_next(ConfusionClass::LN, "nỗi", "lầm", "lỗi", 92),
    r_next(ConfusionClass::LN, "nộn", "xộn", "lộn", 95),
    r_next(ConfusionClass::LN, "nợi", "ích", "lợi", 95),
    r_next(ConfusionClass::LN, "nựa", "chọn", "lựa", 95),
    // ---- r ----
    r_prev(ConfusionClass::DGiR, "dễ", "ràng", "dàng", 95),
    r_prev(ConfusionClass::DGiR, "giản", "rị", "dị", 95),
    // ---- s ----
    r_prev(ConfusionClass::SX, "sản", "suất", "xuất", 95),
    r_prev(ConfusionClass::SX, "xem", "sét", "xét", 92),
    r_next(ConfusionClass::SX, "sảy", "ra", "xảy", 92),
    r_next(ConfusionClass::HoiNga, "sẳn", "có", "sẵn", 92),
    r_next(ConfusionClass::SX, "sử", "lí", "xử", 95),
    r_next(ConfusionClass::SX, "sử", "lý", "xử", 95),
    r_next(ConfusionClass::SX, "sử", "phạt", "xử", 95),
    r_prev(ConfusionClass::HoiNga, "lịch", "sữ", "sử", 95),
    // ---- t ----
    r_prev(ConfusionClass::HoiNga, "mâu", "thuẩn", "thuẫn", 95),
    r_prev(ConfusionClass::HoiNga, "dự", "thão", "thảo", 95),
    r_prev(ConfusionClass::HoiNga, "phát", "triễn", "triển", 95),
    r_next(ConfusionClass::ContextTone, "tròng", "khi", "trong", 92),
    r_next(ConfusionClass::ContextTone, "tròng", "lúc", "trong", 92),
    r_next(ConfusionClass::ContextTone, "tròng", "nhà", "trong", 92),
    r_next(ConfusionClass::ContextTone, "tròng", "này", "trong", 92),
    r_next(ConfusionClass::ContextTone, "tròng", "nước", "trong", 92),
    r_next(ConfusionClass::ContextTone, "tròng", "phòng", "trong", 92),
    r_next2(
        ConfusionClass::ContextTone,
        "tròng",
        "từ",
        "điển",
        "trong",
        96,
    ),
    r_next(ConfusionClass::ContextTone, "tròng", "đó", "trong", 92),
    r_next(ConfusionClass::ChTr, "trú", "trọng", "chú", 95),
    r_next(ConfusionClass::ChTr, "trương", "trình", "chương", 95),
    r_next(ConfusionClass::ChTr, "trứng", "minh", "chứng", 95),
    r_next(ConfusionClass::HoiNga, "tĩnh", "táo", "tỉnh", 92),
    r_prev(ConfusionClass::HoiNga, "bình", "tỉnh", "tĩnh", 92),
    r_prev(ConfusionClass::HoiNga, "yên", "tỉnh", "tĩnh", 92),
    // ---- x ----
    r_prev(ConfusionClass::SX, "công", "xuất", "suất", 95),
    r_prev(ConfusionClass::SX, "hiệu", "xuất", "suất", 95),
    r_prev(ConfusionClass::SX, "lãi", "xuất", "suất", 95),
    r_prev(ConfusionClass::SX, "năng", "xuất", "suất", 95),
    r_prev(ConfusionClass::SX, "thuế", "xuất", "suất", 95),
    r_prev(ConfusionClass::SX, "tần", "xuất", "suất", 95),
    r_prev(ConfusionClass::SX, "xác", "xuất", "suất", 95),
    r_prev(ConfusionClass::SX, "sáng", "xuốt", "suốt", 95),
    r_next(ConfusionClass::SX, "xúc", "tích", "súc", 92),
    r_prev(ConfusionClass::SX, "sắc", "xảo", "sảo", 95),
    r_next(ConfusionClass::SX, "xẵn", "sàng", "sẵn", 95),
    r_prev(ConfusionClass::SX, "suôn", "xẻ", "sẻ", 95),
    // ---- á / đ / ả ----
    r_prev(ConfusionClass::ContextTone, "anh", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "bà", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "chị", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "chuyện", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "cô", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "em", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "hôm", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "khi", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "lúc", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "lần", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "ngày", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "người", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "việc", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "ông", "áy", "ấy", 92),
    r_prev(ConfusionClass::ContextTone, "điều", "áy", "ấy", 92),
    r_next(ConfusionClass::ContextTone, "đả", "biết", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "bị", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "có", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "hết", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "luôn", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "làm", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "lâu", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "nói", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "quá", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "rất", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "thấy", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "từng", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "xong", "đã", 92),
    r_next(ConfusionClass::ContextTone, "đả", "được", "đã", 92),
    r_prev(ConfusionClass::ContextTone, "chiếc", "ảo", "áo", 92),
    r_prev(ConfusionClass::ContextTone, "cái", "ảo", "áo", 92),
    r_prev(ConfusionClass::ContextTone, "mặc", "ảo", "áo", 92),
];

fn adjacent_prev_word(ctx: &Ctx, idx: usize) -> Option<(usize, String)> {
    if idx < 2 {
        return None;
    }
    let gap = ctx.tokens[idx - 1];
    let prev = ctx.tokens[idx - 2];
    if gap.kind == TokenKind::Space
        && gap.len() == 1
        && ctx.chars[gap.start] == ' '
        && prev.kind == TokenKind::Word
    {
        Some((prev.start, ctx.token_text(&prev).to_lowercase()))
    } else {
        None
    }
}

fn adjacent_next_word(ctx: &Ctx, idx: usize) -> Option<(usize, String)> {
    if idx + 2 >= ctx.tokens.len() {
        return None;
    }
    let gap = ctx.tokens[idx + 1];
    let next = ctx.tokens[idx + 2];
    if gap.kind == TokenKind::Space
        && gap.len() == 1
        && ctx.chars[gap.start] == ' '
        && next.kind == TokenKind::Word
    {
        Some((next.end, ctx.token_text(&next).to_lowercase()))
    } else {
        None
    }
}

/// Phat hien va xep hang loi nham lan am dau / thanh dieu tieng Viet theo ngu canh n-gram.
pub fn check(ctx: &Ctx, out: &mut Vec<Issue>) {
    if ctx.lang == Lang::En {
        return;
    }
    for (i, tok) in ctx.tokens.iter().enumerate() {
        if tok.kind != TokenKind::Word {
            continue;
        }
        let orig = ctx.token_text(tok);
        let w = orig.to_lowercase();
        let start_idx = RULES.partition_point(|r| r.wrong < w.as_str());
        if start_idx >= RULES.len() || RULES[start_idx].wrong != w {
            continue;
        }
        if out
            .iter()
            .any(|iss| iss.span.start < tok.end && tok.start < iss.span.end)
        {
            continue;
        }

        let prev = adjacent_prev_word(ctx, i);
        let next = adjacent_next_word(ctx, i);
        let next2 = next.as_ref().and_then(|_| adjacent_next_word(ctx, i + 2));

        let mut best: Option<&ConfusionRule> = None;
        for rule in &RULES[start_idx..] {
            if rule.wrong != w {
                break;
            }
            if rule.score_margin < MIN_SCORE_MARGIN {
                continue;
            }
            if let Some(req_prev) = rule.prev {
                if prev.as_ref().is_none_or(|(_, pw)| pw != req_prev) {
                    continue;
                }
            }
            if let Some(req_next) = rule.next {
                if next.as_ref().is_none_or(|(_, nw)| nw != req_next) {
                    continue;
                }
            }
            if let Some(req_next2) = rule.next2 {
                if next2.as_ref().is_none_or(|(_, n2w)| n2w != req_next2) {
                    continue;
                }
            }
            let span_start = if rule.prev.is_some() {
                prev.as_ref().map_or(tok.start, |(s, _)| *s)
            } else {
                tok.start
            };
            let span_end = if rule.next2.is_some() {
                next2.as_ref().map_or(tok.end, |(e, _)| *e)
            } else if rule.next.is_some() {
                next.as_ref().map_or(tok.end, |(e, _)| *e)
            } else {
                tok.end
            };
            if ctx.is_masked(span_start, span_end) {
                continue;
            }
            if !ctx.dict.contains(rule.right) {
                continue;
            }
            let replace_best = best.is_none_or(|cur| {
                (rule.specificity(), rule.score_margin) > (cur.specificity(), cur.score_margin)
            });
            if replace_best {
                best = Some(rule);
            }
        }

        if let Some(rule) = best {
            let fixed = preserve_case(&orig, rule.right);
            out.push(issue(
                IssueKind::DiacriticTypo,
                Span {
                    start: tok.start,
                    end: tok.end,
                },
                format!("Sai chính tả ({}): \"{orig}\"", rule.class.label()),
                vec![fixed.clone()],
                Fix::Replace {
                    start: tok.start,
                    end: tok.end,
                    text: fixed,
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dict::Dictionary;
    use crate::syllables::SyllableTones;
    use std::collections::BTreeSet;

    struct DenyAllDict;
    impl Dictionary for DenyAllDict {
        fn contains(&self, _word: &str) -> bool {
            false
        }
        fn suggest(&self, _word: &str, _limit: usize) -> Vec<String> {
            Vec::new()
        }
    }

    #[test]
    fn bang_luat_sap_xep_bat_bien_khong_trung_va_tu_dung_hop_le() {
        let tones = SyllableTones::builtin();
        let mut seen = BTreeSet::new();
        let mut class_counts = [0usize; 6];
        for pair in RULES.windows(2) {
            assert!(
                pair[0].wrong <= pair[1].wrong,
                "RULES phai sap xep tang dan theo `wrong`: `{}` > `{}`",
                pair[0].wrong,
                pair[1].wrong
            );
        }
        for rule in RULES {
            assert_ne!(
                rule.wrong, rule.right,
                "wrong va right khong duoc giong nhau: {}",
                rule.wrong
            );
            assert!(
                rule.score_margin >= MIN_SCORE_MARGIN,
                "score_margin thap hon nguong: {:?}",
                rule
            );
            assert!(
                rule.prev.is_some() || rule.next.is_some(),
                "luat nham lan bat buoc phai co ngu canh: {:?}",
                rule
            );
            assert!(
                rule.next2.is_none() || rule.next.is_some(),
                "trigram can next truoc next2: {:?}",
                rule
            );
            assert!(
                tones.contains(rule.right),
                "tu dung `{}` trong {:?} khong nam trong SyllableTones::builtin()",
                rule.right,
                rule
            );
            assert!(
                seen.insert((rule.prev, rule.wrong, rule.next, rule.next2)),
                "trung khoa n-gram: {:?}",
                rule
            );
            let idx = match rule.class {
                ConfusionClass::SX => 0,
                ConfusionClass::ChTr => 1,
                ConfusionClass::DGiR => 2,
                ConfusionClass::HoiNga => 3,
                ConfusionClass::LN => 4,
                ConfusionClass::ContextTone => 5,
            };
            class_counts[idx] += 1;
        }
        for (i, c) in class_counts.iter().enumerate() {
            assert!(*c >= 5, "nhom {i} phai co >= 5 luat, chi co {c}");
        }
    }

    #[test]
    fn tu_dien_tu_choi_thi_im_lang_fail_open() {
        let ctx = Ctx::new_with_dict("Tập chung làm việc và sảy ra sự cố.", false, &DenyAllDict);
        let mut out = Vec::new();
        check(&ctx, &mut out);
        assert!(out.is_empty(), "khong duoc bao khi dict tu choi: {out:?}");
    }
}
