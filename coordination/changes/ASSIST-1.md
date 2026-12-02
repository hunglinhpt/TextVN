# ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0)

## Tiếng Việt

### Tóm tắt
- **Mục tiêu (`ASSIST-1`):** Nâng recall trợ lý tiếng Việt từ `83,7 %` (`41/49`) lên `≥ 90 %` trong khi giữ `FP = 0` trên corpus sạch, bao phủ 5 nhóm nhầm lẫn phụ âm/thanh điệu tiếng Việt (`s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n`) và nhóm nhầm thanh theo ngữ cảnh câu (`ngữ cảnh thanh`).
- **Triển khai (`assist/`):**
  - Thêm [`assist/src/rules/vn_confusions.rs`](../../assist/src/rules/vn_confusions.rs) với `ConfusionClass`, `ConfusionRule`, ngưỡng `MIN_SCORE_MARGIN = 80`, và bảng `RULES` (>130 luật n-gram bigram/trigram) sắp xếp tăng dần theo UTF-8 `Ord` để tra cứu nhị phân `O(log N)` với `0` cấp phát trên các từ không khớp.
  - Mọi ứng viên sửa chỉ được phát khi vừa khớp ngữ cảnh liền kề (`prev`/`next`/`next2` đúng 1 dấu cách đơn, không bị che URL/email, không trùng span đã bắt) vừa được xác nhận qua `ctx.dict.contains(rule.right)` (fail-open khi từ điển từ chối).
  - Chia sẻ `preserve_case` tại [`assist/src/rules/mod.rs`](../../assist/src/rules/mod.rs) và nối `rules::vn_confusions::check` vào pipeline chính tại [`assist/src/lib.rs`](../../assist/src/lib.rs) ngay sau `collocation_typo`.
- **Kiểm thử & Đo lường:**
  - Thêm bộ test QA-PNB Dương/Âm/Biên cho đủ 6 nhóm + quét sạch 3 corpus (`vi_real_clean.ass`, `vi_tatoeba_clean.ass`, `en_real_clean.ass`) trong [`assist/tests/assist_1_confusions.rs`](../../assist/tests/assist_1_confusions.rs).
  - `cargo xtask assist-score --mode both` (`corpus/assist/vi_real_errors.ass` + `981` câu sạch): recall **`98,0 %` (`48/49`)**, `flagged_clean_hard = 0`, `flagged_clean_soft = 0` (`FPR = 0,0 %`).
  - `cargo xtask quality-score`: `trợ lý recall 98.0% FP 0` (tăng từ `41/49` = `83,7 %` trên `0.2.103`), Dream RSI giữ nguyên (`KSR 7.3%`, `invariant_breaks = 0`), `loop5e_abi_alloc` PASS (`0` cấp phát ổn định).

---

## English

### Summary
- **Goal (`ASSIST-1`):** Lift Vietnamese assist recall from `83.7%` (`41/49`) to `≥ 90%` while preserving `FP = 0` on clean corpora across all 5 Vietnamese confusion classes (`s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n`) plus unambiguous context-dependent tone confusions (`ngữ cảnh thanh`).
- **Implementation (`assist/`):**
  - Added [`assist/src/rules/vn_confusions.rs`](../../assist/src/rules/vn_confusions.rs) defining `ConfusionClass`, `ConfusionRule`, `MIN_SCORE_MARGIN = 80`, and `RULES` (>130 context-disambiguated bigram/trigram rules) strictly sorted in UTF-8 `Ord` order for `O(log N)` binary search with zero allocations on non-matching words.
  - Each candidate replacement fires only when single-space-adjacent context (`prev`/`next`/`next2`) matches, spans are unmasked and non-overlapping, and `ctx.dict.contains(rule.right)` confirms validity (fail-open otherwise).
  - Shared `preserve_case` in [`assist/src/rules/mod.rs`](../../assist/src/rules/mod.rs) and wired `rules::vn_confusions::check` into the main pipeline in [`assist/src/lib.rs`](../../assist/src/lib.rs) right after `collocation_typo`.
- **Verification & Metrics:**
  - Added full Positive/Negative/Boundary QA-PNB tests for all 6 classes plus zero-FP scans across all 3 clean corpora (`vi_real_clean.ass`, `vi_tatoeba_clean.ass`, `en_real_clean.ass`) in [`assist/tests/assist_1_confusions.rs`](../../assist/tests/assist_1_confusions.rs).
  - `cargo xtask assist-score --mode both` (`corpus/assist/vi_real_errors.ass` + `981` clean sentences): recall **`98.0%` (`48/49`)**, `flagged_clean_hard = 0`, `flagged_clean_soft = 0` (`FPR = 0.0%`).
  - `cargo xtask quality-score`: `trợ lý recall 98.0% FP 0` (up from `41/49` = `83.7%` in `0.2.103`), Dream RSI unchanged (`KSR 7.3%`, `invariant_breaks = 0`), `loop5e_abi_alloc` PASS (`0` steady allocations).
