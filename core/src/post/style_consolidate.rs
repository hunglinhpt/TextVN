// SPDX-License-Identifier: GPL-3.0-or-later
//! RSI-6 (P0-8 §6 M5) — "giấc mơ" hợp nhất hồ sơ từ cá nhân: MỘT luật (G22) cho cả
//! `textvn_config::StyleProfileSettings::sanitize` (lúc lưu config) và engine trong phiên
//! (lúc host drain — đường chậm, không phải đường nóng).
//!
//! Vì sao engine cần: hồ sơ TRONG phiên (`EngineOptions::style_words`, trần 500) bị xáo liên tục —
//! mỗi từ mới thay một mục cũ, cứ 64 lần thay thì mọi count chia đôi (R2-146) — nên sau một phiên dài
//! mọi mục về count 1, mất hẳn tần suất. Bộ đếm chờ ghi giữ count thật; hợp nhất `base ⊕ drain` bằng
//! luật dưới đây cho đúng hồ sơ mà lần khởi động sau mới có (bench: VI 634 → 754, EN 238 → 438 phím).

use std::collections::BTreeMap;

/// Số từ cá nhân tối đa sau hợp nhất.
pub const STYLE_WORD_CAP: usize = 200;
/// Dream consolidation (F-P10-3 — vòng 59): hồ sơ **vượt** số từ này mới prune mục count-1 — hồ sơ
/// mới/giữ nguyên không cắt để người dùng mới học được.
pub const STYLE_ONEOFF_TRIGGER: usize = 120;
/// Số mục count-1 giữ tối đa khi hồ sơ vượt trigger (sort count desc → phần giữ là đầu danh sách,
/// thứ tự ổn định qua các lần hợp nhất — idempotent).
pub const STYLE_ONEOFF_KEEP: usize = 60;
/// Ngưỡng count giảm nửa toàn hồ sơ (EMA xấp xỉ — thói quen mới không bị count tích luỹ cũ đè).
pub const STYLE_DECAY_AT: u32 = 256;

/// Một mục hồ sơ: `(từ đã chuẩn hoá, count, idle)` — `idle` là bộ đếm bán rã RSI-3b của config
/// (engine không dùng, truyền 0).
pub type StyleEntry = (String, u32, u32);

/// Hợp nhất: gộp trùng khoá (cộng count — mỗi mục tối thiểu 1; `idle` lấy lần dùng GẦN nhất = nhỏ
/// nhất), sắp count giảm dần (hoà thì theo từ), cắt [`STYLE_WORD_CAP`], tỉa đuôi count-1 khi hồ sơ
/// vượt [`STYLE_ONEOFF_TRIGGER`], rồi chia đôi toàn hồ sơ nếu có mục ≥ [`STYLE_DECAY_AT`].
///
/// Caller chịu phần chuẩn hoá + kiểm hợp lệ khoá (mỗi lớp có validator riêng của mình). Tất định:
/// cùng tập đầu vào (bất kể thứ tự) ⇒ cùng kết quả.
#[must_use]
pub fn consolidate(entries: impl IntoIterator<Item = StyleEntry>) -> Vec<StyleEntry> {
    let mut merged: BTreeMap<String, (u32, u32)> = BTreeMap::new();
    for (word, count, idle) in entries {
        let e = merged.entry(word).or_insert((0, u32::MAX));
        e.0 = e.0.saturating_add(count.max(1));
        e.1 = e.1.min(idle);
    }
    let mut ws: Vec<StyleEntry> = merged
        .into_iter()
        .map(|(word, (count, idle))| (word, count, idle))
        .collect();
    ws.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ws.truncate(STYLE_WORD_CAP);
    if ws.len() > STYLE_ONEOFF_TRIGGER {
        // sort count desc → mục count-1 nằm liền ĐUÔI danh sách — đếm từ cuối.
        let oneoff = ws.iter().rev().take_while(|w| w.1 <= 1).count();
        if oneoff > STYLE_ONEOFF_KEEP {
            ws.truncate(ws.len() - (oneoff - STYLE_ONEOFF_KEEP));
        }
    }
    if ws.iter().any(|w| w.1 >= STYLE_DECAY_AT) {
        for w in &mut ws {
            w.1 = (w.1 / 2).max(1);
        }
    }
    ws
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(w: &str, c: u32) -> StyleEntry {
        (w.to_string(), c, 0)
    }

    #[test]
    fn gop_trung_cong_count_idle_lay_min_sap_giam_dan() {
        let out = consolidate(vec![
            ("b".to_string(), 1, 9),
            ("a".to_string(), 2, 5),
            ("b".to_string(), 3, 4),
        ]);
        assert_eq!(out, vec![("b".to_string(), 4, 4), ("a".to_string(), 2, 5)]);
    }

    #[test]
    fn tat_dinh_khong_phu_thuoc_thu_tu_dau_vao() {
        let a = vec![e("x", 3), e("y", 1), e("z", 3), e("x", 1)];
        let mut b = a.clone();
        b.reverse();
        assert_eq!(consolidate(a), consolidate(b));
    }

    #[test]
    fn cat_tran_va_tia_duoi_count_mot() {
        let mut v: Vec<StyleEntry> = (0..100).map(|i| e(&format!("hai{i:03}"), 2)).collect();
        v.extend((0..150).map(|i| e(&format!("mot{i:03}"), 1)));
        let out = consolidate(v);
        assert_eq!(
            out.iter().filter(|w| w.1 >= 2).count(),
            100,
            "count ≥ 2 luôn giữ"
        );
        assert_eq!(out.iter().filter(|w| w.1 == 1).count(), STYLE_ONEOFF_KEEP);
        let small = consolidate((0..50).map(|i| e(&format!("m{i}"), 1)));
        assert_eq!(small.len(), 50, "hồ sơ ≤ trigger không tỉa");
    }

    #[test]
    fn chia_doi_khi_co_muc_dat_nguong_va_idempotent() {
        let out = consolidate(vec![e("a", STYLE_DECAY_AT), e("b", 3), e("c", 1)]);
        assert_eq!(out, vec![e("a", 128), e("b", 1), e("c", 1)]);
        assert_eq!(consolidate(out.clone()), out, "hợp nhất lại ⇒ không đổi");
    }
}
