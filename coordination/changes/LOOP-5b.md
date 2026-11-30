# LOOP-5b — 0 cấp phát cho Backspace trong từ và ranh giới khôi phục tiếng Anh / Zero allocations for in-word Backspace and English-restore boundaries

> claude-opus-7e41b2d9 · 2026-11-30 · Dep: LOOP-5 · P0-8 §7. Hành vi engine KHÔNG đổi (G19); gate tương đương
> `loop5_recycle_khong_doi_ket_qua` (có sẵn từ LOOP-5) phủ cả Backspace và khôi phục tiếng Anh.

## VI

**Vì sao.** Sau LOOP-5 hai đường còn cấp phát với `EngineOptions` mặc định: Backspace trong từ đang biến đổi (≈ 23 lần cho hai phím —
`method::keys_for` dựng lại chuỗi phím bằng nhiều `Vec` nhỏ) và ranh giới từ khôi phục tiếng Anh (`usser,` → `user,`: 18 lần —
tìm ứng viên hoàn tác UniKey).

**Đã sửa:**
- `method::keys_for_into` (bản ghi vào bộ đệm; `keys_for` công khai uỷ quyền — G22): bộ đệm trung gian (`got`/`want`/`bare`)
  lấy từ `FoldScratch` thread-local; `base_keys` trả `SmallKeys` (≤ 3 phím trên stack) thay `Vec`.
- `Engine::fold_keys_into` — MỘT bản fold theo tuỳ chọn engine (`fold_keys` và `fold_current_into` uỷ quyền).
- `on_backspace` dựng lại trên chính bộ đệm `word.display` / `word.raw` (giữ dung lượng); `insert` từ pool.
- `choose_restore_source`: cờ bỏ phím là `u64` (từ ≤ `MAX_WORD_KEYS` phím), chuỗi ứng viên trên stack; ứng viên thắng lấy bộ đệm
  pool và được `restorable` / `restore_raw` trả lại (`recycle_buf`).
- `is_english_lexicon_word`, `is_real_english_word_for_undo`: hạ chữ trên stack (`StackChars` + `lower_into_buf`).
- `UndoTracker`: bỏ `mem::take(tone_history)` (làm mất bộ đệm mỗi lần hoàn tác dấu) — đọc tại chỗ rồi xoá; danh sách vị trí của
  `FoldEffective` trả về một pool nhỏ (≤ 4 bộ — nhiều `FoldEffective` có thể sống cùng lúc); dự trữ đủ một từ dài nhất.

**Số đo (CountingAlloc, trạng thái ổn định, `EngineOptions` mặc định):** câu `Gox file test vaf usser, hello world. Tieengs⌫⌫s vieejt, xoas⌫⌫s ddi.`
— trước 55 (Backspace ≈ 23, `usser,` 18, rải rác 14) ⇒ **0**. Gate `loop5b_zero_alloc_backspace_va_khoi_phuc_tieng_anh`; đột biến
`keys_for_into` không trả bộ đệm ⇒ 28 cấp phát (đỏ).

**Còn lại ⇒ LOOP-5c (học hồ sơ kiểu gõ, phía engine của session) + LOOP-5d (mô hình lệnh session, chữ mờ khi bật `suggest.enabled`).

## EN

**Why.** After LOOP-5 two paths still allocated with default `EngineOptions`: Backspace inside a transformed word (≈ 23 for two presses —
`method::keys_for` rebuilt the key sequence with many small `Vec`s) and word boundaries that restore English (`usser,` → `user,`:
18 — searching UniKey-undo candidates).

**Fixed:**
- `method::keys_for_into` (writes into a buffer; the public `keys_for` delegates — G22): intermediate buffers (`got`/`want`/`bare`)
  come from the thread-local `FoldScratch`; `base_keys` returns `SmallKeys` (≤ 3 keys on the stack) instead of a `Vec`.
- `Engine::fold_keys_into` — ONE fold with the engine's options (`fold_keys` and `fold_current_into` delegate).
- `on_backspace` rebuilds in the word's own `word.display` / `word.raw` buffers (capacity kept); `insert` comes from the pool.
- `choose_restore_source`: the dropped-key flags are a `u64` (a word has ≤ `MAX_WORD_KEYS` keys), candidate strings live on the
  stack; the winning candidate takes a pool buffer that `restorable` / `restore_raw` hand back (`recycle_buf`).
- `is_english_lexicon_word`, `is_real_english_word_for_undo`: lowercase on the stack (`StackChars` + `lower_into_buf`).
- `UndoTracker`: dropped `mem::take(tone_history)` (it discarded the buffer on every tone undo) — read in place then clear; the
  `FoldEffective` index lists go back to a small pool (≤ 4 sets — several `FoldEffective` can be alive at once); reserve one
  longest word up front.

**Measurements (CountingAlloc, steady state, default `EngineOptions`):** sentence `Gox file test vaf usser, hello world. Tieengs⌫⌫s vieejt, xoas⌫⌫s ddi.`
— before 55 (Backspace ≈ 23, `usser,` 18, scattered 14) ⇒ **0**. Gate `loop5b_zero_alloc_backspace_va_khoi_phuc_tieng_anh`; mutation
`keys_for_into` not handing buffers back ⇒ 28 allocations (red).

**Left ⇒ LOOP-5c (style learning, engine side of the session) + LOOP-5d (session command model, ghost text with `suggest.enabled`).
