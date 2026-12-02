# SEL-5b — Đếm lỗi đã sửa qua kiểm tra vùng chọn (Dream RSI `sel_fixes`) trên 3 OS / Counting selection-check fixes on 3 OSes

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-02 · Từ review SEL-5 (đồng thuận với antigravity-gemini-37c7c6bc) ·
Mã lỗi / Error code: **E142** (phát hiện kèm / found along the way)

## VI

**Vấn đề (review SEL-5)**: cả 3 OS hiển thị "· SEL: N lỗi đã sửa" nhưng không nơi nào tăng `sel_fixes` — N luôn 0 (G19a).
SEL-5 thêm `apply_checked_with_mask` / `ime_document_report_apply_checked` (D12 + `fixes_applied`) nhưng chưa OS nào dùng.

**Sửa (một nguồn, G22)**:
- **Core**: `DreamRsi.sel_fixes` (bộ đếm riêng, KHÔNG vào savings-rate) + `Engine::note_sel_fixes(n)`; drain xuất
  `rsi_delta.sel_fixes` (theo cơ chế `rsi_reported` — không mất số giữa peek và clear); nơi lưu sẵn có (tray Windows,
  `merge_style_drain` macOS/Linux) cộng vào `style_profile.rsi.sel_fixes`.
- **C ABI**: `ime_session_note_sel_fixes(ime_session*, n)` + `ime_note_sel_fixes(ime_instance*, n)`; `ime_style_add_sel_fixes(path,
  len, n)` cho nơi KHÔNG có engine (app macOS, Services) — đọc `config.json` trên đĩa, gộp bằng đúng `merge_style_drain`,
  ghi nguyên tử. `persist_style_profile` ghi cả khi drain chỉ có `sel_fixes` (sự kiện hiếm).
- **Windows TSF**: hai đường SEL (`apply_document_selection_single` / `_fix_all`) áp qua `apply_checked_with_mask` và trả
  `(văn bản, số lỗi)`; `ApplySelectionFixSession` đếm vào engine của SESSION (`Drive::note_sel_fixes`) CHỈ SAU `SetText`
  thành công (D12 kiểm lại trong edit lock như cũ). Đường cũ: sửa một mục = 1, sửa cả câu = 0 (không thổi phồng, G19c).
  CUAS (ghi qua job bất đồng bộ) chưa đếm — chưa biết chắc đã ghi.
- **E142 (Windows)**: cặp sai→đúng người dùng chấp nhận được ghi vào engine cũ không còn drain từ E130 ⇒ mất; nay
  `Drive::style_note_correction` ghi vào engine trong session.
- **Linux IBus/Fcitx5**: `lc_document_fix_selection_counted` (áp qua `apply_checked`, trả số lỗi); adapter gọi
  `ime_session_note_sel_fixes(drive.session, n)` sau khi commit (Fcitx5 vẫn recheck D12 trước khi ghi).
- **macOS app (Services)**: `applyReport` qua `apply_checked` trả `(text, fixes)`; `.hasEdits` mang `safeFixes`;
  `applySelectedCounted`; provider đếm bằng `ime_style_add_sel_fixes` vào `statsURL` (AppDelegate truyền
  `TextVNConfig.defaultConfigURL()`, test để `nil`).

**Kiểm**: core `sel5b_rsi` (P/N/B) + `dream_rsi_100`; ffi `sel5b_note_sel_fixes_toi_config_pnb`,
`sel5b_apply_checked_tra_so_loi_cho_linux`; Windows `sel5b_e142_sel_fixes_va_cap_sua_toi_drain_session` + `sel3a_*` đếm đúng;
C `test_compose.c` (bản `_counted`, CI Linux); XCTest `testServiceCountsSelFixesIntoConfigPNB` (CI macOS).
`cli verify` 77 export khớp thứ tự. **Tài liệu**: P0-3 (`style_profile.rsi`), `dream-rsi.md` (`sel_fixes`), E142.

## EN

**Problem (SEL-5 review)**: all 3 OSes show "· SEL: N lỗi đã sửa" but nothing ever increments `sel_fixes`, so N is always 0
(G19a). SEL-5 added `apply_checked_with_mask` / `ime_document_report_apply_checked` (D12 + `fixes_applied`) but no OS used
them.

**Fix (one source, G22)**:
- **Core**: `DreamRsi.sel_fixes` (separate counter, NOT part of the savings rate) + `Engine::note_sel_fixes(n)`; the drain
  emits `rsi_delta.sel_fixes` (same `rsi_reported` mechanism, so nothing is lost between peek and clear); the existing
  stores (Windows tray, `merge_style_drain` on macOS/Linux) add it to `style_profile.rsi.sel_fixes`.
- **C ABI**: `ime_session_note_sel_fixes(ime_session*, n)` + `ime_note_sel_fixes(ime_instance*, n)`;
  `ime_style_add_sel_fixes(path, len, n)` for callers WITHOUT an engine (macOS app, Services) — reads `config.json` from
  disk, merges with the same `merge_style_drain`, writes atomically. `persist_style_profile` also writes when the drain
  only carries `sel_fixes` (a rare event).
- **Windows TSF**: both SEL paths (`apply_document_selection_single` / `_fix_all`) apply through `apply_checked_with_mask`
  and return `(text, fixes)`; `ApplySelectionFixSession` counts into the SESSION engine (`Drive::note_sel_fixes`) ONLY after
  `SetText` succeeds (D12 is still rechecked inside the edit lock). Legacy paths: one fix = 1, whole sentence = 0 (no
  inflation, G19c). CUAS (writes through an async job) is not counted yet — success is not known there.
- **E142 (Windows)**: accepted wrong→right pairs were written to the old engine, which nothing drains since E130, so they
  were lost; `Drive::style_note_correction` now writes into the session engine.
- **Linux IBus/Fcitx5**: `lc_document_fix_selection_counted` (applies through `apply_checked`, returns the count); the
  adapters call `ime_session_note_sel_fixes(drive.session, n)` after committing (Fcitx5 still rechecks D12 first).
- **macOS app (Services)**: `applyReport` goes through `apply_checked` and returns `(text, fixes)`; `.hasEdits` carries
  `safeFixes`; `applySelectedCounted`; the provider counts via `ime_style_add_sel_fixes` into `statsURL` (AppDelegate passes
  `TextVNConfig.defaultConfigURL()`, tests leave it `nil`).

**Testing**: core `sel5b_rsi` (P/N/B) + `dream_rsi_100`; ffi `sel5b_note_sel_fixes_toi_config_pnb`,
`sel5b_apply_checked_tra_so_loi_cho_linux`; Windows `sel5b_e142_sel_fixes_va_cap_sua_toi_drain_session` + `sel3a_*` counts;
C `test_compose.c` (`_counted`, Linux CI); XCTest `testServiceCountsSelFixesIntoConfigPNB` (macOS CI). `cli verify`: 77
exports in order. **Docs**: P0-3 (`style_profile.rsi`), `dream-rsi.md` (`sel_fixes`), E142.
