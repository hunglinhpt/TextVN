# LOOP-3 — Cache chữ mờ liên tục (`Engine::peek_completion`)

> Task: `LOOP-3` (P0-8 §7 & §10, cỡ S, Dep: `SF-4`) · Ngôn ngữ: **Tiếng Việt** & **English (1:1)** · Agent: `antigravity-gemini-37c7c6bc`

---

## Tiếng Việt

### 1. Tóm tắt thay đổi
- Bổ sung **cache chữ mờ liên tục** trong `core::Engine::peek_completion()` (`core/src/lib.rs`) thay cho việc chạy lại `self.clone()` + `probe.key(&Tab)` ở mọi phím.
- Hai đường tăng tốc bảo toàn **tính tương đương 100%** với đường chưa cache (`peek_completion_uncached()`):
  1. **Memo hóa theo trạng thái** (`GhostCacheCell`): lặp lại `peek_completion()` khi chưa đổi trạng thái văn bản/tuỳ chọn (hoặc sau các phím không đổi ngữ cảnh như `key-up`, phím bổ trợ `Shift`/`Ctrl` đơn lẻ không kích hoạt `ctrl_tap_armed`) trả thẳng kết quả từ cache.
  2. **Dịch 1 ký tự liên tục O(1)** (`prepare_ghost_shift` + `can_shift_ghost`): khi phím gõ tiếp theo là chữ cái khớp ký tự đầu của `ghost` và vẫn còn phần dư không rỗng sau khi bóc ký tự đó, hệ thống chỉ cắt ký tự đầu khỏi `ghost` tại chỗ (`O(1)`) nếu **toàn bộ** bất biến xếp hạng đều được chứng minh giữ nguyên:
     - cùng trạng thái `word.active` (chỉ nối thuần 1 ký tự vào cuối từ, không đổi `owned`/`display` trước đó, không chạm `FLAG_WORD_END`, không vượt `RECENT_MAX`);
     - không có ngữ cảnh cụm 2 từ (`may_end_two_word_phrase`) hay cụm cá nhân `>= 3` từ (`has_personal_3word_phrases`) có thể chen ngang ở `try_predict_next_phrase(..., min_key_words = 2)`;
     - theo từng nguồn thắng (`GhostSource`: `EnModeTier0`, `EnModeStatic`, `ViModeEnTier0`, `ViModeEnStatic`, `ViModeVnPersonal`, `ViModeVnStatic`): không chạm mốc từ đầu cụm mở rộng (`is_en_compound_first_word` / `is_vn_ext_first_word`), không đổi cổng ngôn ngữ RSI-7 (`vn_prefix_possible` / `is_valid_word` / `vn_common_contains`), không dính ranh giới định danh (`word_after_id_boundary`), và không bị Telex fold thành âm tiết có thể khôi phục (`!restorable()`).
- Bất kỳ sai lệch ký tự, ranh giới từ (`Space`/`Enter`/dấu câu), `Backspace`, `Escape`, `Tab`, `Ctrl+Space`, mũi tên, `reset()`, `reset_with_tail()`, `set_options()`, `set_context()`, `style_note_word()`, `style_note_correction()` đều **huỷ cache ngay** (`invalidate_ghost_cache`).
- Xuất siêu dữ liệu `pub(crate)` tại nguồn chuẩn duy nhất (G22):
  - `core/src/post/predict.rs`: `PrefixWinnerMeta`, `predict_prefix_candidates_with_meta`, `may_end_two_word_phrase`, `is_vn_ext_first_word`.
  - `core/src/post/restore_en.rs`: `EnWinnerMeta`, `complete_word_candidates_with_meta`, `is_en_compound_first_word`.
- Thêm `Engine::ghost_cache_stats()` (G8 — chỉ counter `hits`/`misses`/`shifts`/`invalidations`, tuyệt đối không log ký tự).

### 2. Số đo hiệu năng & Dream RSI trước/sau (`--release`, máy dev)
- **Trước (đo tại gốc phiên trên `prediction_perf.rs`)**:
  - `peek_completion` hồ sơ đầy (`500` `style_words`): **`51.737 µs/phím`** (lượt uncached ngay lúc benchmark LOOP-3: **`35.291 µs/phím`**).
- **Sau (`LOOP-3`, sau chỉnh sửa cuối)**:
  - `LOOP-3 continuous key+peek/phím` (trọn gói `Engine::key` + `peek_completion` qua 8 phím dịch liên tiếp trên hồ sơ 500 từ): **`349 ns/phím`** (~**101×** nhanh hơn uncached `35.291 µs`, đạt mục tiêu `≤ 3 µs` P0-8 §7).
  - `LOOP-3 peek cache-hit đơn lẻ`: **`42 ns`**; `peek_completion` memo hóa hồ sơ đầy: **`3 ns`**.
- **Dream RSI G19c (`cargo run --release -p textvn-bench -- dream-rsi`)**:
  - `KSR-oracle tổng 7.3% (687/9469 phím)` · `VI 7.9%` · `EN 5.7%` · `precision@ghost 15.1%` · `accepts 395` · `engine_chars_saved 944` · `invariant_breaks: 0` · `diverged: 0` (giữ nguyên 100%, không hồi quy).

### 3. Kiểm thử & kiểm định đột biến
- `core/tests/loop3_ghost_cache.rs` (5/5 test PASS):
  - `loop3_engine_is_send`: giữ nguyên `Engine: Send`.
  - `loop3_continuous_shift_fires_en_and_vi_personal_and_vn_accented`: xác nhận đường shift thực sự chạy trên Mode EN tĩnh, Mode VI từ cá nhân và Mode VI từ có dấu (`misses` đứng yên, `shifts` tăng đúng số phím).
  - `loop3_keyup_and_modifiers_do_not_invalidate_cache`: `key-up` và modifier không xoá cache.
  - `loop3_invalidation_paths_never_serve_stale_ghost`: kiểm mọi đường huỷ cache (gõ lệch, `Space`, `Backspace`, mũi tên, `Tab`, `Ctrl+Space`, `Escape`, `Ctrl`-tap, `reset`, `reset_with_tail`, `set_context`, `set_options`, `style_note_word`, `style_note_correction`).
  - `loop3_differential_parity_corpus_and_follow_ghost_chains`: kiểm vi sai từng phím (down & up) trên hàng chục chuỗi VI Telex/VNI, dấu cũ/mới, EN, ngữ cảnh câu văn phòng, hồ sơ 500 từ, macro, `VniWindows`, đi theo chữ mờ và chuỗi `Tab` R2-173 (`0` sai khác với `peek_completion_uncached`, `> 50` shifts & `> 50` hits).
- **Kiểm định đột biến (logic)**: vô hiệu hoá nhanh đường dịch `can_shift_ghost` làm sập ngay `loop3_continuous_shift_fires_en_and_vi_personal_and_vn_accented` (`misses` tăng / `shifts == 0`) và `loop3_peek_completion_continuous_typing_perf` (`assert_eq!(e.ghost_cache_stats().shifts, 8)`).
- Toàn bộ suite kiểm tra đã chạy sau lần sửa cuối:
  - `cargo fmt -p textvn-core -- --check` — PASS.
  - `cargo test -p textvn-core` (202 unit test + toàn bộ integration test gồm `loop3_ghost_cache`, `dream_rsi_100`, `r2_173_prediction_chain`, `text_prediction`, `prediction_perf`) — PASS.
  - `cargo test -p textvn-core --release --test prediction_perf -- --nocapture` — PASS.
  - `cargo clippy -p textvn-core --all-targets -- -D warnings` và `cargo clippy -p textvn-core --target x86_64-unknown-linux-gnu -- -D warnings` — PASS (0 warning).
  - `cargo run --release -p textvn-bench -- dream-rsi` — PASS.

---

## English

### 1. Summary of Changes
- Added a **continuous ghost-text cache** inside `core::Engine::peek_completion()` (`core/src/lib.rs`) to avoid repeating `self.clone()` + `probe.key(&Tab)` on every keystroke.
- Implemented two fast paths while guaranteeing **100% behavioral parity** with uncached computation (`peek_completion_uncached()`):
  1. **State memoization** (`GhostCacheCell`): repeated `peek_completion()` calls without intervening text/option mutations (including `key-up` events and standalone `Shift`/`Ctrl` modifier presses that do not trigger `ctrl_tap_armed`) return directly from the cache.
  2. **O(1) continuous 1-character shift** (`prepare_ghost_shift` + `can_shift_ghost`): when the next typed alphabetic character matches the leading character of `ghost` and leaves a non-whitespace remainder, the leading character is drained from `ghost` in place (`O(1)`) only when **all** ranking invariants are provably preserved:
     - `word.active` stays unchanged (pure single-char append at word tail with identical prior display/owned glyphs, no `FLAG_WORD_END`, within `RECENT_MAX`);
     - no 2-word static phrase (`may_end_two_word_phrase`) or `>= 3`-word personal phrase (`has_personal_3word_phrases`) can preempt prefix completion via `try_predict_next_phrase(..., min_key_words = 2)`;
     - per-winner guards (`GhostSource`: `EnModeTier0`, `EnModeStatic`, `ViModeEnTier0`, `ViModeEnStatic`, `ViModeVnPersonal`, `ViModeVnStatic`): no compound first-word boundary (`is_en_compound_first_word` / `is_vn_ext_first_word`), invariant RSI-7 language gate (`vn_prefix_possible` / `is_valid_word` / `vn_common_contains`), no identity boundary (`word_after_id_boundary`), and not Telex-restorable (`!restorable()`).
- Any mismatching character, word boundary (`Space`/`Enter`/punctuation), `Backspace`, `Escape`, `Tab`, `Ctrl+Space`, navigation key, `reset()`, `reset_with_tail()`, `set_options()`, `set_context()`, `style_note_word()`, or `style_note_correction()` **immediately invalidates the cache** (`invalidate_ghost_cache`).
- Exposed internal `pub(crate)` metadata from the single source of truth (G22):
  - `core/src/post/predict.rs`: `PrefixWinnerMeta`, `predict_prefix_candidates_with_meta`, `may_end_two_word_phrase`, `is_vn_ext_first_word`.
  - `core/src/post/restore_en.rs`: `EnWinnerMeta`, `complete_word_candidates_with_meta`, `is_en_compound_first_word`.
- Added `Engine::ghost_cache_stats()` (G8 compliant — counters `hits`/`misses`/`shifts`/`invalidations` only, zero key content logging).

### 2. Before / After Performance & Dream RSI (`--release`, dev machine)
- **Before (measured at session baseline on `prediction_perf.rs`)**:
  - `peek_completion` with full profile (`500` `style_words`): **`51.737 µs/key`** (`peek_completion_uncached` in the same LOOP-3 release run: **`35.291 µs/key`**).
- **After (`LOOP-3`, post final edit)**:
  - `LOOP-3 continuous key+peek/phím` (end-to-end `Engine::key` + `peek_completion` across 8 continuously shifted keystrokes with a 500-word profile): **`349 ns/key`** (~**101×** faster than uncached `35.291 µs`, well within the P0-8 §7 target of `≤ 3 µs`).
  - `LOOP-3 peek cache-hit đơn lẻ`: **`42 ns`**; memoized full-profile `peek_completion`: **`3 ns`**.
- **Dream RSI G19c (`cargo run --release -p textvn-bench -- dream-rsi`)**:
  - `KSR-oracle tổng 7.3% (687/9469 keys)` · `VI 7.9%` · `EN 5.7%` · `precision@ghost 15.1%` · `accepts 395` · `engine_chars_saved 944` · `invariant_breaks: 0` · `diverged: 0` (100% preserved, zero regression).

### 3. Tests & Mutation Verification
- `core/tests/loop3_ghost_cache.rs` (5/5 tests PASS):
  - `loop3_engine_is_send`: verifies `Engine: Send`.
  - `loop3_continuous_shift_fires_en_and_vi_personal_and_vn_accented`: confirms continuous shift executes on static EN mode, VI personal-word mode, and VI accented active words (`misses` unchanged, `shifts` increments for every shifted character).
  - `loop3_keyup_and_modifiers_do_not_invalidate_cache`: `key-up` and modifier keys preserve the cached ghost.
  - `loop3_invalidation_paths_never_serve_stale_ghost`: exercises every invalidation trigger (mismatch, `Space`, `Backspace`, navigation arrow, `Tab`, `Ctrl+Space`, `Escape`, `Ctrl`-tap, `reset`, `reset_with_tail`, `set_context`, `set_options`, `style_note_word`, `style_note_correction`).
  - `loop3_differential_parity_corpus_and_follow_ghost_chains`: key-by-key (down & up) differential parity check across VI Telex/VNI, Old/New diacritics, EN, office multi-word contexts, 500-word `style_words`, macros, `VniWindows`, follow-ghost traces, and R2-173 `Tab` chains (`0` mismatches vs `peek_completion_uncached`, `> 50` shifts and `> 50` hits).
- **Mutation check (logic)**: bypassing `can_shift_ghost` immediately fails `loop3_continuous_shift_fires_en_and_vi_personal_and_vn_accented` (`misses` rises / `shifts == 0`) and `loop3_peek_completion_continuous_typing_perf` (`assert_eq!(e.ghost_cache_stats().shifts, 8)`).
- Full post-final-edit verification suite:
  - `cargo fmt -p textvn-core -- --check` — PASS.
  - `cargo test -p textvn-core` (202 unit tests + all integration suites including `loop3_ghost_cache`, `dream_rsi_100`, `r2_173_prediction_chain`, `text_prediction`, `prediction_perf`) — PASS.
  - `cargo test -p textvn-core --release --test prediction_perf -- --nocapture` — PASS.
  - `cargo clippy -p textvn-core --all-targets -- -D warnings` and `cargo clippy -p textvn-core --target x86_64-unknown-linux-gnu -- -D warnings` — PASS (0 warnings).
  - `cargo run --release -p textvn-bench -- dream-rsi` — PASS.
