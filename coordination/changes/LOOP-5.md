# LOOP-5 — 0 cấp phát heap khi gõ tiếng Việt (đường nóng `KeyDown`) / Zero heap allocations while typing Vietnamese

> claude-opus-7e41b2d9 · 2026-11-30 · P0-8 §7 (LOOP-5 "0 alloc/KeyDown") · tiếp phần LOOP-4/5 của LOOP-4 (chỉ đo EN + VI chưa biến đổi)
> Hành vi engine KHÔNG đổi (G19): chỉ bỏ cấp phát; gate tương đương `loop5_recycle_khong_doi_ket_qua`.

## VI

**Vì sao.** LOOP-4 khoá 0 cấp phát cho tiếng Anh và chữ Việt chưa biến đổi. Gõ tiếng Việt thật (Telex, `EngineOptions` mặc định — chưa bật học hồ sơ kiểu gõ, phần đó ở LOOP-5c) vẫn cấp phát:
câu 73 phím = **332** lần (Space ≈ 20 mỗi từ, phím biến đổi 2, VNI thêm 1 mỗi phím dấu). Đo bằng `CountingAlloc` + backtrace từng chỗ cấp phát.

**Đã sửa (theo nguồn, lớn → nhỏ):**
- `validate.rs` — `is_valid_word` (chạy ở mỗi ranh giới từ, auto-restore) hạ chữ âm đầu / vần / âm cuối vào `String` tới 12 lần mỗi
  từ ⇒ khoá tra bảng `Lower` trên stack (48 byte; tràn ⇒ chuỗi không thuộc bảng nào — cùng kết quả như so chuỗi đầy đủ).
- `restore_en.rs` — `listed` hạ chữ TỪNG mục `english_words` mỗi ranh giới ⇒ mục ASCII so `eq_ignore_ascii_case`;
  `should_restore` + `is_tech_business_term` hạ chữ trên stack (`lower_into_buf`, dùng chung với `can_shift_ghost` — G22).
  Gate `loop5_bang_thuat_ngu_ascii` giữ điều kiện bảng thuật ngữ toàn ASCII.
- `method/mod.rs` `fold_effective_caps` (hoàn tác UniKey cho auto-restore, 2 lần mỗi ranh giới) — `UndoTracker` + bộ đệm fold
  (`out`/`before`) + ba danh sách vị trí lấy từ bộ đệm thread-local (`FoldScratch`; `FoldEffective` trả lại khi drop). Hàm
  `*_steps` của Telex/VNI/VIQR nhận bộ đệm của người gọi.
- `Engine::restore_source_ref` → `Cow` (đa số từ không phải bỏ phím ⇒ mượn `raw`).
- `transform/undo.rs` `mark_cluster` (phím mũ/móc VNI/VIQR) — bản thử trên stack.
- Bộ đệm đầu ra: `Engine::recycle(Outcome)` trả `insert`/`preedit` về pool (≤ 4, chỉ giữ bộ đệm ≥ `MAX_TEXT*2`);
  `charset::encode_into`. Người gọi đường nóng đã nối: C ABI `ime_key` (kèm `fill_result` chép thẳng vào mảng cố định, bỏ
  `Vec<u32>` trung gian) và `textvn-session` (`compose_key_down`). Không gọi `recycle` ⇒ như cũ.
- `sentence` dự trữ `SENTENCE_MAX + MAX_TEXT` (`record` đẩy trước khi cắt ⇒ không nới lại khi câu đầy).

**Số đo (CountingAlloc, trạng thái ổn định, `EngineOptions` mặc định):**

| Kịch bản | Trước | Sau |
|---|---|---|
| Telex câu 73 phím (`tooi ddi hojc …`) | 332 | **0** |
| Telex/Simple Telex/VNI — 3 câu gate | Space ≈ 20/từ, biến đổi 2/phím | **0** |
| VNI câu 58 phím | 11 | **0** |
| Ranh giới từ khôi phục tiếng Anh (`usser,`) | 252 | 18 |
| Backspace trong từ đang biến đổi | ≈ 23 | ≈ 23 (LOOP-5b) |
| Tiếng Anh (Mode EN) | 0 | 0 |

**Gate** (`core/tests/loop4_no_clone_zero_alloc.rs`): `loop5_zero_alloc_go_cau_tieng_viet_mac_dinh` (Telex + Simple Telex +
VNI, câu thật, assert 0), `loop5_recycle_khong_doi_ket_qua` (4 kiểu gõ × 4 bảng mã, gồm Backspace/khôi phục EN/Enter — engine
có `recycle` và không cho cùng kết quả từng phím), `loop5_bang_thuat_ngu_ascii`. Đột biến: pool không nhận lại ⇒ 118 cấp
phát (đỏ); `lower_str` cấp phát lại ⇒ 45 (đỏ).

**Còn lại ⇒ thẻ LOOP-5b + LOOP-5c + LOOP-5d (P0-8 §10):** Backspace trong từ (`method::keys_for` dựng lại chuỗi phím), đường khôi phục tiếng Anh
(`choose_restore_source`/`restore_raw`), chữ mờ khi bật `suggest.enabled` (tuỳ chọn, mặc định tắt), lớp `textvn-session`
(`step_from_outcome` sao chép `insert`, lệnh `Commit { String }`).

## EN

**Why.** LOOP-4 locked zero allocations for English and untransformed Vietnamese. Real Vietnamese typing (Telex, default `EngineOptions` — style learning off; that path is LOOP-5c)
still allocated: a 73-key sentence = **332** allocations (Space ≈ 20 per word, 2 per transforming key, VNI one more per mark key).
Measured with `CountingAlloc` plus a backtrace per allocation site.

**Fixed (by source, largest first):**
- `validate.rs` — `is_valid_word` (runs at every word boundary, auto-restore) lowercased onset / nucleus / coda into a `String`
  up to 12 times per word ⇒ a stack lookup key `Lower` (48 bytes; overflow ⇒ a string no table contains — same result as
  comparing the full string).
- `restore_en.rs` — `listed` lowercased EVERY `english_words` entry at each boundary ⇒ ASCII entries compare with
  `eq_ignore_ascii_case`; `should_restore` + `is_tech_business_term` lowercase on the stack (`lower_into_buf`, shared with
  `can_shift_ghost` — G22). Gate `loop5_bang_thuat_ngu_ascii` keeps the all-ASCII condition of the term table.
- `method/mod.rs` `fold_effective_caps` (UniKey undo for auto-restore, twice per boundary) — `UndoTracker` + fold buffers
  (`out`/`before`) + the three index lists come from a thread-local scratch (`FoldScratch`; `FoldEffective` hands them back on
  drop). The Telex/VNI/VIQR `*_steps` functions take the caller's buffers.
- `Engine::restore_source_ref` → `Cow` (most words drop no key ⇒ borrow `raw`).
- `transform/undo.rs` `mark_cluster` (VNI/VIQR circumflex/horn keys) — trial copy on the stack.
- Output buffers: `Engine::recycle(Outcome)` returns `insert`/`preedit` to a pool (≤ 4, keeps only buffers ≥ `MAX_TEXT*2`);
  `charset::encode_into`. Hot-path callers wired: C ABI `ime_key` (plus `fill_result` copying straight into the fixed arrays,
  no intermediate `Vec<u32>`) and `textvn-session` (`compose_key_down`). Not calling `recycle` ⇒ as before.
- `sentence` reserves `SENTENCE_MAX + MAX_TEXT` (`record` pushes before trimming ⇒ no regrowth once the sentence is full).

**Measurements (CountingAlloc, steady state, default `EngineOptions`):**

| Scenario | Before | After |
|---|---|---|
| Telex 73-key sentence (`tooi ddi hojc …`) | 332 | **0** |
| Telex/Simple Telex/VNI — 3 gate sentences | Space ≈ 20/word, 2/transforming key | **0** |
| VNI 58-key sentence | 11 | **0** |
| Word boundary restoring English (`usser,`) | 252 | 18 |
| Backspace inside a transformed word | ≈ 23 | ≈ 23 (LOOP-5b) |
| English (EN mode) | 0 | 0 |

**Gates** (`core/tests/loop4_no_clone_zero_alloc.rs`): `loop5_zero_alloc_go_cau_tieng_viet_mac_dinh` (Telex + Simple Telex +
VNI, real sentences, assert 0), `loop5_recycle_khong_doi_ket_qua` (4 methods × 4 charsets, incl. Backspace/English restore/Enter
— an engine that recycles and one that does not give the same result for every key), `loop5_bang_thuat_ngu_ascii`. Mutations:
pool never takes buffers back ⇒ 118 allocations (red); `lower_str` allocating again ⇒ 45 (red).

**Left ⇒ cards LOOP-5b + LOOP-5c + LOOP-5d (P0-8 §10):** Backspace inside a word (`method::keys_for` rebuilds the key sequence), the English-restore
path (`choose_restore_source`/`restore_raw`), ghost text with `suggest.enabled` (opt-in, off by default), the `textvn-session`
layer (`step_from_outcome` copies `insert`, `Commit { String }` commands).
