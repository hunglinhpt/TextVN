// SPDX-License-Identifier: GPL-3.0-or-later
//! RSI-5 (P0-8 §6 M4) — Phạt từ chối có decay theo `(ngữ cảnh, ứng viên)`.
//!
//! Hai tín hiệu âm cục bộ, hoàn toàn offline (G8 — chỉ giữ từ/cụm alphabetic ≤ 32 ký tự + điểm phạt):
//! 1. **Từ chối tường minh**: Backspace/Esc ngay sau Tab nhận (`settle_predict(false)`) → cộng
//!    `EXPLICIT_REJECT_WEIGHT` (`3`) ⇒ ẩn ngay gợi ý sai đó trong cùng ngữ cảnh.
//! 2. **Bỏ qua lặp lại**: chữ mờ hiện ra nhưng người dùng gõ chệch không theo và không nhấn Tab
//!    liên tiếp `K = 5` lần (`IGNORE_WEIGHT = 1`, đạt `SUPPRESS_THRESHOLD = 5`) ⇒ ẩn để giảm nhiễu.
//!
//! Phạt suy giảm theo nhịp từ hoàn thành (`DECAY_INTERVAL_TICKS = 120`, chia đôi bằng dịch bit
//! nguyên `penalty >> halvings` — hoàn toàn tất định, không đọc đồng hồ hệ thống, khớp 100% giữa
//! x86_64 và aarch64 trên 3 OS) và được **tha thứ** ngay nếu người dùng chủ động Tab/Space nhận lại
//! ứng viên đó.

/// Giới hạn số mục phạt sống đồng thời trong bộ nhớ (O(N) với N ≤ 64, 0 chi phí khi rỗng).
pub const REJECTION_CAP: usize = 64;
/// Trọng số phạt khi Backspace/Esc huỷ ngay sau Tab nhận (ẩn tức thì ở ngữ cảnh đó).
pub const EXPLICIT_REJECT_WEIGHT: u16 = 5;
/// Trọng số phạt mỗi lần người dùng bỏ qua chữ mờ gợi ý.
pub const IGNORE_WEIGHT: u16 = 1;
/// Ngưỡng phạt hiệu dụng để ẩn cặp `(ngữ cảnh, ứng viên)` (1 từ chối tường minh hoặc K=5 lần bỏ qua).
pub const SUPPRESS_THRESHOLD: u16 = 5;
/// Trần phạt tích luỹ để decay tự nhiên vẫn có thể giải phóng trong vài chu kỳ.
pub const MAX_PENALTY: u16 = 20;
/// Chu kỳ bán rã theo số ranh giới từ (`tick`) — thuần số nguyên, tất định đa kiến trúc.
pub const DECAY_INTERVAL_TICKS: u32 = 120;

/// Bộ đếm quan sát cho bảng phạt từ chối (G8 — chỉ counter, không nội dung phím/từ).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RejectionStats {
    pub active_entries: usize,
    pub explicit_rejects: u64,
    pub ignores: u64,
    pub suppressions: u64,
    pub forgives: u64,
    pub decayed_evictions: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectionEntry {
    pub context: String,
    pub candidate: String,
    pub penalty: u16,
    pub last_tick: u32,
}

/// Bảng phạt `(ngữ cảnh, ứng viên)` có bán rã tất định — không cấp phát heap khi rỗng.
#[derive(Debug, Default, Clone)]
pub struct RejectionTable {
    entries: Vec<RejectionEntry>,
    tick: u32,
    stats: RejectionStats,
    /// RSI-5 Part 2: đếm thay đổi đáng lưu (cặp mới bị ẩn, tha thứ, bán rã/dọn mục) và mốc đã lưu.
    /// Dùng số thứ tự (không phải cờ) để thay đổi xảy ra GIỮA lúc xuất ảnh và lúc caller báo đã
    /// lưu (`style_peek_json` → `style_clear_pending`) không bị xoá nhầm.
    change_seq: u64,
    saved_seq: u64,
}

fn valid_key(s: &str) -> bool {
    let trimmed = s.trim();
    let len = trimmed.chars().count();
    if !(1..=32).contains(&len) || trimmed.contains("  ") {
        return false;
    }
    trimmed
        .chars()
        .all(|c| c.is_alphabetic() || c == ' ' || c == '-' || c == '\'')
}

fn normalize(s: &str) -> String {
    s.trim().to_lowercase()
}

fn fold_decay(penalty: u16, delta_ticks: u32) -> u16 {
    let halvings = delta_ticks / DECAY_INTERVAL_TICKS;
    if halvings >= 16 {
        0
    } else {
        penalty >> halvings
    }
}

impl RejectionTable {
    /// Tạo bảng rỗng (0 cấp phát heap).
    pub fn new() -> Self {
        Self::default()
    }

    /// Khôi phục từ dữ liệu đã lưu — 0 cấp phát khi rỗng, lọc chặt G8.
    pub fn from_persisted(items: &[(String, String, u16)]) -> Self {
        let mut t = Self::new();
        if items.is_empty() {
            return t;
        }
        for (ctx, cand, pen) in items {
            if *pen == 0 || !valid_key(ctx) || !valid_key(cand) {
                continue;
            }
            let norm_ctx = normalize(ctx);
            let norm_cand = normalize(cand);
            if norm_ctx == norm_cand {
                continue;
            }
            let capped = (*pen).min(MAX_PENALTY);
            if let Some(existing) = t
                .entries
                .iter_mut()
                .find(|e| e.context == norm_ctx && e.candidate == norm_cand)
            {
                existing.penalty = existing.penalty.saturating_add(capped).min(MAX_PENALTY);
            } else {
                t.entries.push(RejectionEntry {
                    context: norm_ctx,
                    candidate: norm_cand,
                    penalty: capped,
                    last_tick: 0,
                });
            }
        }
        t.enforce_cap();
        t
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Xoá hết mục phạt (giữ nhịp tick); reset `active_entries = 0`.
    pub fn clear(&mut self) {
        if !self.entries.is_empty() {
            self.mark_changed();
        }
        self.entries.clear();
        self.stats.active_entries = 0;
    }

    /// Tiến 1 nhịp ranh giới từ và dọn định kỳ các mục đã bán rã về 0.
    pub fn tick(&mut self) {
        self.tick = self.tick.saturating_add(1);
        // R2-120h: ci-deb (Debian trixie) dùng rustc 1.85, chưa có `u32::is_multiple_of`.
        #[allow(clippy::manual_is_multiple_of)]
        if self.tick % DECAY_INTERVAL_TICKS == 0 && !self.entries.is_empty() {
            self.compact_decayed();
            // Bán rã thật sự đổi điểm phạt ⇒ lưu lại (1 lần mỗi DECAY_INTERVAL_TICKS từ).
            self.mark_changed();
        }
    }

    fn effective_penalty(&self, e: &RejectionEntry) -> u16 {
        let elapsed = self.tick.saturating_sub(e.last_tick);
        fold_decay(e.penalty, elapsed)
    }

    fn compact_decayed(&mut self) {
        let tick = self.tick;
        let before = self.entries.len();
        self.entries
            .retain(|e| fold_decay(e.penalty, tick.saturating_sub(e.last_tick)) > 0);
        let removed = before.saturating_sub(self.entries.len()) as u64;
        self.stats.decayed_evictions = self.stats.decayed_evictions.saturating_add(removed);
        if removed > 0 {
            self.mark_changed();
        }
    }

    fn enforce_cap(&mut self) {
        if self.entries.len() <= REJECTION_CAP {
            return;
        }
        self.compact_decayed();
        while self.entries.len() > REJECTION_CAP {
            let tick = self.tick;
            if let Some((drop_idx, _)) = self.entries.iter().enumerate().min_by_key(|(_, e)| {
                let eff = fold_decay(e.penalty, tick.saturating_sub(e.last_tick));
                (eff, e.last_tick, std::cmp::Reverse(&e.context))
            }) {
                self.entries.swap_remove(drop_idx);
            } else {
                break;
            }
        }
    }

    /// Kiểm tra cặp `(context_lower, candidate_lower)` đã vượt ngưỡng ẩn chưa.
    /// Caller nên chuẩn hoá lowercase trước khi gọi.
    pub fn is_suppressed(&self, context_lower: &str, candidate_lower: &str) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        self.entries.iter().any(|e| {
            e.context == context_lower
                && e.candidate == candidate_lower
                && self.effective_penalty(e) >= SUPPRESS_THRESHOLD
        })
    }

    /// Trả `true` nếu ứng viên `candidate_lower` đang bị chặn ở bất kỳ ngữ cảnh nào —
    /// giúp đường dịch O(1) LOOP-3 lùi về `Unshiftable` an toàn khi chuyển tiền tố.
    pub fn has_active_for_candidate(&self, candidate_lower: &str) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        self.entries.iter().any(|e| {
            e.candidate == candidate_lower && self.effective_penalty(e) >= SUPPRESS_THRESHOLD
        })
    }

    /// PRED-1: trả điểm phạt hiệu dụng hiện tại (`0..=MAX_PENALTY`, đã cộng dồn decay)
    /// cho cặp `(context_lower, candidate_lower)` mà không cấp phát bộ nhớ.
    pub fn penalty_for(&self, context_lower: &str, candidate_lower: &str) -> u16 {
        if self.entries.is_empty() {
            return 0;
        }
        self.entries
            .iter()
            .find(|e| e.context == context_lower && e.candidate == candidate_lower)
            .map(|e| self.effective_penalty(e))
            .unwrap_or(0)
    }

    /// PRED-1 + LOOP-3: trả `true` nếu `candidate_lower` còn bất kỳ điểm phạt hiệu dụng `> 0`
    /// ở ngữ cảnh nào — giúp `try_shift_ghost` không bỏ sót khấu trừ điểm tin cậy RSI-5.
    pub fn has_any_penalty_for_candidate(&self, candidate_lower: &str) -> bool {
        if self.entries.is_empty() {
            return false;
        }
        self.entries
            .iter()
            .any(|e| e.candidate == candidate_lower && self.effective_penalty(e) > 0)
    }

    fn record_penalty(&mut self, context: &str, candidate: &str, weight: u16) -> bool {
        if weight == 0 || !valid_key(context) || !valid_key(candidate) {
            return false;
        }
        let ctx = normalize(context);
        let cand = normalize(candidate);
        if ctx == cand {
            return false;
        }
        let tick = self.tick;
        let new_penalty = if let Some(e) = self
            .entries
            .iter_mut()
            .find(|e| e.context == ctx && e.candidate == cand)
        {
            let decayed = fold_decay(e.penalty, tick.saturating_sub(e.last_tick));
            e.penalty = decayed.saturating_add(weight).min(MAX_PENALTY);
            e.last_tick = tick;
            e.penalty
        } else {
            let capped = weight.min(MAX_PENALTY);
            self.entries.push(RejectionEntry {
                context: ctx,
                candidate: cand,
                penalty: capped,
                last_tick: tick,
            });
            self.enforce_cap();
            capped
        };
        if new_penalty >= SUPPRESS_THRESHOLD {
            self.stats.suppressions = self.stats.suppressions.saturating_add(1);
            // Chỉ cặp ĐÃ bị ẩn mới đáng ghi đĩa — vài lần bỏ qua lẻ tẻ không gây ghi file.
            self.mark_changed();
        }
        true
    }

    /// Ghi nhận 1 lần từ chối tường minh (Backspace/Esc ngay sau Tab).
    pub fn record_explicit_reject(&mut self, context: &str, candidate: &str) {
        if self.record_penalty(context, candidate, EXPLICIT_REJECT_WEIGHT) {
            self.stats.explicit_rejects = self.stats.explicit_rejects.saturating_add(1);
        }
    }

    /// Ghi nhận 1 lần bỏ qua chữ mờ gợi ý.
    pub fn record_ignore(&mut self, context: &str, candidate: &str) {
        if self.record_penalty(context, candidate, IGNORE_WEIGHT) {
            self.stats.ignores = self.stats.ignores.saturating_add(1);
        }
    }

    /// Người dùng chủ động nhận lại `(context, candidate)` ⇒ xoá phạt cũ (tha thứ).
    pub fn record_accept(&mut self, context: &str, candidate: &str) {
        if self.entries.is_empty() || !valid_key(context) || !valid_key(candidate) {
            return;
        }
        let ctx = normalize(context);
        let cand = normalize(candidate);
        let before = self.entries.len();
        self.entries
            .retain(|e| !(e.context == ctx && e.candidate == cand));
        if self.entries.len() < before {
            self.stats.forgives = self.stats.forgives.saturating_add(1);
            self.mark_changed();
        }
    }

    /// RSI-5 Part 2: lấy ảnh chụp đầy đủ để ghi cấu hình CỤC BỘ nếu có thay đổi đáng lưu kể từ lần
    /// trước (`None` = không có gì mới). Ảnh rỗng (`Some(vec![])`) = mọi mục đã được tha thứ/bán rã hết.
    pub fn take_dirty_snapshot(&mut self) -> Option<Vec<(String, String, u16)>> {
        if !self.is_dirty() {
            return None;
        }
        self.saved_seq = self.change_seq;
        Some(self.snapshot())
    }

    fn mark_changed(&mut self) {
        self.change_seq = self.change_seq.wrapping_add(1);
    }

    /// RSI-5 Part 2: có thay đổi chưa lưu.
    pub fn is_dirty(&self) -> bool {
        self.change_seq != self.saved_seq
    }

    /// Số thứ tự thay đổi hiện tại (xuất cùng ảnh chụp; báo lại qua [`Self::mark_saved`]).
    pub fn change_seq(&self) -> u64 {
        self.change_seq
    }

    /// Caller đã lưu ảnh chụp xuất ở `seq` — chỉ coi là sạch khi không có thay đổi mới sau đó.
    pub fn mark_saved(&mut self, seq: u64) {
        if seq == self.change_seq {
            self.saved_seq = seq;
        }
    }

    /// Hấp thụ mục đã lưu do tiến trình khác/nạp lại cấu hình: chỉ THÊM cặp chưa có trong bộ nhớ
    /// (không đè điểm cục bộ, không đánh dấu dirty — dữ liệu này đã nằm trên đĩa).
    pub fn absorb_persisted(&mut self, items: &[(String, String, u16)]) {
        for (ctx, cand, pen) in items {
            if *pen == 0 || !valid_key(ctx) || !valid_key(cand) {
                continue;
            }
            let c = normalize(ctx);
            let w = normalize(cand);
            if c == w
                || self
                    .entries
                    .iter()
                    .any(|e| e.context == c && e.candidate == w)
            {
                continue;
            }
            self.entries.push(RejectionEntry {
                context: c,
                candidate: w,
                penalty: (*pen).min(MAX_PENALTY),
                last_tick: self.tick,
            });
        }
        self.enforce_cap();
    }

    /// Ảnh chụp tất định các mục phạt đang còn hiệu lực (`effective_penalty > 0`).
    pub fn snapshot(&self) -> Vec<(String, String, u16)> {
        let mut out: Vec<(String, String, u16)> = self
            .entries
            .iter()
            .filter_map(|e| {
                let eff = self.effective_penalty(e);
                (eff > 0).then(|| (e.context.clone(), e.candidate.clone(), eff))
            })
            .collect();
        out.sort_by(|a, b| {
            b.2.cmp(&a.2)
                .then_with(|| a.0.cmp(&b.0))
                .then_with(|| a.1.cmp(&b.1))
        });
        out
    }

    /// Thống kê counter hiện tại với `active_entries` tính theo mục còn > 0.
    pub fn stats(&self) -> RejectionStats {
        let mut s = self.stats;
        s.active_entries = self
            .entries
            .iter()
            .filter(|e| self.effective_penalty(e) > 0)
            .count();
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_reject_suppresses_immediately_and_forgive_clears() {
        let mut t = RejectionTable::new();
        assert!(!t.is_suppressed("ph", "phát triển"));
        t.record_explicit_reject("Ph", "Phát triển");
        assert!(t.is_suppressed("ph", "phát triển"));
        assert!(t.has_active_for_candidate("phát triển"));
        assert!(!t.is_suppressed("phá", "phát triển"));

        t.record_accept("ph", "phát triển");
        assert!(!t.is_suppressed("ph", "phát triển"));
        assert_eq!(t.stats().forgives, 1);
    }

    #[test]
    fn repeated_ignore_suppresses_at_threshold() {
        let mut t = RejectionTable::new();
        for i in 1..SUPPRESS_THRESHOLD {
            t.record_ignore("co", "cộng hòa");
            assert!(
                !t.is_suppressed("co", "cộng hòa"),
                "chưa đủ ngưỡng K={SUPPRESS_THRESHOLD} ở lần {i}"
            );
        }
        t.record_ignore("co", "cộng hòa");
        assert!(t.is_suppressed("co", "cộng hòa"));
        assert_eq!(t.stats().ignores, u64::from(SUPPRESS_THRESHOLD));
    }

    #[test]
    fn integer_decay_halves_and_compacts_deterministically() {
        let mut t = RejectionTable::new();
        t.record_explicit_reject("re", "release");
        assert!(t.is_suppressed("re", "release"));

        // Sau 1 chu kỳ bán rã: 5 >> 1 == 2 < SUPPRESS_THRESHOLD(5) => hết ẩn.
        for _ in 0..DECAY_INTERVAL_TICKS {
            t.tick();
        }
        assert!(!t.is_suppressed("re", "release"));
        assert_eq!(t.snapshot(), vec![("re".into(), "release".into(), 2)]);

        // Sau thêm 2 chu kỳ (tổng 3 chu kỳ): 5 >> 3 == 0 => tự dọn.
        for _ in 0..(DECAY_INTERVAL_TICKS * 2) {
            t.tick();
        }
        assert!(t.snapshot().is_empty());
        assert_eq!(t.stats().decayed_evictions, 1);
    }

    #[test]
    fn cap_evicts_lowest_penalty_and_g8_sanitizes() {
        let mut t = RejectionTable::new();
        // G8: từ chối chuỗi chứa số, ký tự điều khiển, rỗng hoặc quá dài.
        t.record_explicit_reject("pass123", "secret1");
        t.record_explicit_reject("ab\ncd", "ef");
        t.record_explicit_reject("same", "same");
        assert!(t.is_empty());

        t.record_explicit_reject("keep", "priority");
        t.record_explicit_reject("keep", "priority"); // penalty = 6
        for i in 0..REJECTION_CAP + 5 {
            let ctx = format!("ctx{}", (b'a' + (i % 26) as u8) as char);
            let cand = format!(
                "cand{}{}",
                (b'a' + (i / 26) as u8) as char,
                (b'a' + (i % 26) as u8) as char
            );
            t.record_ignore(&ctx, &cand);
        }
        assert!(t.stats().active_entries <= REJECTION_CAP);
        assert!(t.is_suppressed("keep", "priority"));
    }

    #[test]
    fn dirty_snapshot_only_for_persistable_changes() {
        let mut t = RejectionTable::from_persisted(&[("re".into(), "release".into(), 6)]);
        assert_eq!(
            t.take_dirty_snapshot(),
            None,
            "nạp từ đĩa không phải thay đổi mới"
        );

        // Bỏ qua lẻ tẻ (dưới ngưỡng) không ghi đĩa.
        t.record_ignore("co", "cộng hòa");
        assert_eq!(t.take_dirty_snapshot(), None);

        // Chạm ngưỡng ẩn ⇒ ghi đúng 1 lần.
        t.record_explicit_reject("ph", "phát triển");
        let snap = t.take_dirty_snapshot().expect("cặp bị ẩn phải lưu");
        assert!(snap.iter().any(|(c, w, _)| c == "ph" && w == "phát triển"));
        assert_eq!(t.take_dirty_snapshot(), None);

        // Tha thứ ⇒ ghi ảnh mới (không còn cặp đó).
        t.record_accept("ph", "phát triển");
        let snap = t.take_dirty_snapshot().expect("tha thứ phải lưu");
        assert!(!snap.iter().any(|(c, _, _)| c == "ph"));
        assert_eq!(t.take_dirty_snapshot(), None);

        // Bán rã định kỳ ⇒ ghi lại điểm đã giảm.
        for _ in 0..DECAY_INTERVAL_TICKS {
            t.tick();
        }
        let snap = t.take_dirty_snapshot().expect("bán rã phải lưu");
        assert!(snap.iter().all(|(_, _, p)| *p < 6));
    }

    /// RSI-5 Part 2b: thay đổi xảy ra GIỮA lúc xuất ảnh (peek) và lúc caller báo đã lưu (clear) không
    /// được bị đánh dấu sạch nhầm — lượt drain sau phải xuất lại.
    #[test]
    fn mark_saved_only_clears_the_exported_change() {
        let mut t = RejectionTable::new();
        assert!(!t.is_dirty());
        t.record_explicit_reject("re", "release");
        assert!(t.is_dirty());
        let exported = t.change_seq();
        t.record_explicit_reject("ph", "phát triển");
        t.mark_saved(exported);
        assert!(t.is_dirty(), "đổi sau lúc xuất phải còn bẩn");
        t.mark_saved(t.change_seq());
        assert!(!t.is_dirty());
    }

    #[test]
    fn absorb_persisted_adds_missing_without_overwriting_or_dirty() {
        let mut t = RejectionTable::new();
        t.record_explicit_reject("re", "release");
        let _ = t.take_dirty_snapshot();
        t.absorb_persisted(&[
            ("re".into(), "release".into(), 1),
            ("ph".into(), "phát triển".into(), 7),
            ("bad1".into(), "x".into(), 7),
        ]);
        let snap = t.snapshot();
        assert!(snap
            .iter()
            .any(|(c, w, p)| c == "re" && w == "release" && *p == EXPLICIT_REJECT_WEIGHT));
        assert!(snap
            .iter()
            .any(|(c, w, p)| c == "ph" && w == "phát triển" && *p == 7));
        assert_eq!(snap.len(), 2);
        assert_eq!(t.take_dirty_snapshot(), None);
    }

    #[test]
    fn from_persisted_empty_or_roundtrip() {
        let empty = RejectionTable::from_persisted(&[]);
        assert!(empty.is_empty());

        let loaded = RejectionTable::from_persisted(&[
            ("Re".into(), "Release".into(), 6),
            ("bad1".into(), "pass".into(), 5),
        ]);
        assert!(loaded.is_suppressed("re", "release"));
        assert_eq!(loaded.snapshot(), vec![("re".into(), "release".into(), 6)]);
    }

    #[test]
    fn pred1_penalty_for_tracks_ignore_and_decay() {
        let mut t = RejectionTable::new();
        assert_eq!(t.penalty_for("re", "release"), 0);
        assert!(!t.has_any_penalty_for_candidate("release"));

        t.record_ignore("re", "release");
        t.record_ignore("re", "release");
        assert_eq!(t.penalty_for("re", "release"), 2);
        assert!(t.has_any_penalty_for_candidate("release"));
        assert_eq!(t.penalty_for("other", "release"), 0);

        for _ in 0..DECAY_INTERVAL_TICKS {
            t.tick();
        }
        assert_eq!(t.penalty_for("re", "release"), 1);
    }
}
