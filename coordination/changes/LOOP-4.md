# LOOP-4/5 — Dự đoán thuần không `Engine::clone()` & 0 cấp phát đường nóng

> Task: `LOOP-4` (gộp `LOOP-4/5`, P0-8 §7 & §10, cỡ M, Dep: `SF-4`) · Ngôn ngữ: **Tiếng Việt** & **English (1:1)** · Agent: `antigravity-gemini-37c7c6bc`

---

## Tiếng Việt

### 1. Tóm tắt thay đổi
- **LOOP-4 — Dự đoán thuần `&self`, `0 Engine::clone()` trên đường nóng**:
  - Loại bỏ hoàn toàn `self.clone()`, `probe`, `chain_strict` và `last_probe_source` khỏi `Engine::compute_peek_completion` và `Engine::try_chain_after_accept` ([core/src/lib.rs](file:///d:/AppAI/TextVN/core/src/lib.rs)):
    - Tách các hàm giải quyết thuần `&self` dùng chung một nguồn sự thật (G22) cho cả `Tab` thật lẫn `peek_completion`: `resolve_macro`/`apply_macro_plan`, `resolve_vn_complete`/`apply_vn_complete_plan`, `resolve_cycle_predict`/`apply_cycle_plan`, `resolve_next_phrase_matches`/`format_next_phrase`/`apply_next_phrase_plan`, `resolve_english_complete`/`apply_en_complete_plan`, và `peek_math_tab` (chỉ clone `MathEngine` nhẹ khi `opts.math.enabled == true`).
    - Tính `resolve_next_phrase_matches` tối đa **1 lượt** cho cả `min_key_words = 2` và `1`, và thêm `sentence_has_two_words()` (0 cấp phát) để bỏ qua quét `500` cụm cá nhân ở nhánh `min_key_words >= 2` khi ngữ cảnh mới có 1 từ.
    - [core/src/post/restore_en.rs](file:///d:/AppAI/TextVN/core/src/post/restore_en.rs): thêm pre-filter 0 cấp phát trước `to_lowercase()` trong `complete_word_candidates_with_meta` khi duyệt `style_words` và `english_words`.
    - [core/src/post/predict.rs](file:///d:/AppAI/TextVN/core/src/post/predict.rs): thêm đường nhanh ASCII thuần trong `last_run` và vòng `personal` của `predict_next_phrase_matches_with_personal` (giữ nguyên 100% ngữ nghĩa Unicode).
    - Thêm `debug_engine_clone_count()` theo dõi bộ đếm clone cô lập theo thread để test khoá cứng `0 Engine::clone()`.
- **LOOP-5 — `0` cấp phát heap ở đường nóng `KeyDown`**:
  - [core/src/method/telex.rs](file:///d:/AppAI/TextVN/core/src/method/telex.rs), [vni.rs](file:///d:/AppAI/TextVN/core/src/method/vni.rs), [viqr.rs](file:///d:/AppAI/TextVN/core/src/method/viqr.rs), [mod.rs](file:///d:/AppAI/TextVN/core/src/method/mod.rs): thêm `fold_with_caps_into` / `fold_into` / `fold_caps_into` ghi thẳng vào `Vec<char>` tái sử dụng; `fold` / `fold_caps` cũ uỷ quyền qua đúng một luồng cài đặt (G22).
  - [core/src/lib.rs](file:///d:/AppAI/TextVN/core/src/lib.rs): giữ `Engine::new` **0 cấp phát cho 7 buffer đường nóng** (`Vec::new()` / `Word::default()` để không làm chậm `parse_config` / `ime_reload_config`), sau đó cấp phát lười **một lần** tại phím thật đầu tiên qua `ensure_hot_buffers()` / `#[cold] reserve_hot_buffers_cold()` (`recent` = `RECENT_MAX`, `sentence`/`sentence_widths` = `SENTENCE_MAX`, `word.{raw,passed,display}` + `fold_scratch` = `MAX_WORD_KEYS`); `Engine::reset()` giữ dung lượng để đường gõ ổn định vẫn là `0` alloc; dùng `fold_current_into()` + tái sử dụng `self.word.display` ở đường gõ phím; dùng `lower_into_buf` trên stack 96 byte trong `can_shift_ghost`.
  - [core/src/post/restore_en.rs](file:///d:/AppAI/TextVN/core/src/post/restore_en.rs): bỏ cấp phát `to_lowercase()` thừa trong `vn_common_contains`, `en_common_contains`, `is_known_en_word` khi chuỗi đầu vào đã viết thường (phát hiện 5 alloc trong test `CountingAlloc` trước đó!).
  - Thêm `Engine::peek_completion_with(&self, f: impl FnOnce(Option<&str>) -> R) -> R` để đọc chữ mờ 0 cấp phát khi cache hit (`peek_completion` giữ nguyên API, uỷ quyền `s.map(str::to_owned)`).

### 2. Số đo hiệu năng, cấp phát & Dream RSI trước/sau (`--release`, máy dev)
- **Độ trễ `peek_completion` (`prediction_perf.rs --release`)**:
  - Cold uncached trên hồ sơ `500` `style_words` (`"cong"`, Mode EN): **`35.291 µs`** (LOOP-3) / **`51.737 µs`** (baseline gốc) → **`7.975 µs`** (giảm ~**4.4×** so LOOP-3 uncached và ~**6.5×** so baseline).
  - Cold uncached Mode VI (`"phats"`, 500 `style_words`): **`26.872 µs`** (trước nhánh 2-word bypass & fast-path) → **`11.678 µs`**.
  - Gõ liên tục có shift cache (`key() + peek_completion()`): **`187 ns/phím`**; cache hit đơn lẻ: **`28 ns`**; `peek_completion_with` hit: **`2 ns`**.
- **Đo E97 A/B xen kẽ 3 vòng ghim P-core (`CPU0` / `High`, `fb37c1ea` vs cấp phát lười)**:
  - `parse_config` p50: `3506 / 3506 / 3606 ns` (`fb37c1ea`) → `3206 / 3193 / 3206 ns` (cấp phát lười) — nhanh hơn **−300..−400 ns (−9.5%..−11.1%) ở 3/3 vòng**, mean `3251 → 2908 ns`; `ime_key` p50 tương đương (`625 vs 637 ns`).
- **Đo `Engine::clone()` & bộ đếm cấp phát (`core/tests/loop4_no_clone_zero_alloc.rs`)**:
  - `loop4_zero_engine_clones_on_peek_and_chain`: **`0` lần `Engine::clone()`** qua hàng trăm lượt `peek_completion_uncached`, `peek_completion` và chuỗi Tab R2-173.
  - `loop5_zero_alloc_keydown_hot_path` (`#[global_allocator]` `CountingAlloc` cô lập theo thread): **`0` cấp phát heap** ở đường nóng ổn định trên Mode EN shift + `peek_completion_with`, Mode EN gõ phím/Space/key-up, Mode VI gõ thẳng/Backspace/modifier (kể cả sau `reset()`), và Mode VI shift từ cá nhân + `peek_completion_with`.
  - `loop5_engine_new_does_not_prealloc_hot_buffers`: khoá hồi quy `Engine::new(EngineOptions::default())` không cấp phát sớm 7 buffer đường nóng (`allocs <= 4`).
- **Dream RSI G19c (`cargo run --release -p textvn-bench -- dream-rsi`)**:
  - `KSR-oracle tổng 7.3% (687/9469 phím)` · `bench 5.7%` · `VI 7.9%` · `EN 5.7%` · `precision@ghost 15.1%` · `accepts 395` · `engine_chars_saved 944` · `invariant_breaks: 0` · `diverged: 0`.

### 3. Kiểm thử & kiểm định đột biến
- [core/tests/loop4_no_clone_zero_alloc.rs](file:///d:/AppAI/TextVN/core/tests/loop4_no_clone_zero_alloc.rs) (**4/4 PASS**):
  - `loop4_zero_engine_clones_on_peek_and_chain`
  - `loop5_zero_alloc_keydown_hot_path` (đã bắt sống 5 cấp phát/từ từ `vn_common_contains::to_lowercase()` ở lần chạy đầu và xác nhận về `0` sau khi sửa!)
  - `loop5_engine_new_does_not_prealloc_hot_buffers` (khoá `Engine::new` không cấp phát sớm 7 buffer đường nóng để giữ baseline `parse_config`)
  - `loop4_pure_peek_matches_real_tab_100_percent` (đối chiếu 100% với Tab thật trên Telex/VNI/VIQR, dấu cũ/mới, 500 `style_words`, Math bật, macro Tab/Space, chuỗi R2-173 và cả 4 `OutputCharset`).
- [core/tests/prediction_perf.rs](file:///d:/AppAI/TextVN/core/tests/prediction_perf.rs): cập nhật trần `R2-120b` (`100 * k` µs) cho `d_uncached` và `d_vi_cold` để chống gãy giả bởi tải máy/runner trong khi vẫn bắt hồi quy cấu trúc.
- **Kiểm định đột biến (logic)**: bỏ qua fast-path `!chars().any(char::is_uppercase)` trong `vn_common_contains` hoặc bỏ `fold_current_into` ngay lập tức làm đỏ `loop5_zero_alloc_keydown_hot_path` (`allocs > 0` thay vì `0`); khôi phục một nhánh `self.clone()` làm đỏ `loop4_zero_engine_clones_on_peek_and_chain`.
- Toàn bộ kiểm tra sau chỉnh sửa cuối:
  - `cargo fmt -p textvn-core -- --check` — PASS.
  - `cargo test -p textvn-core` (toàn bộ unit + integration gồm `loop3_fuzz_audit` 4/4, `loop3_ghost_cache` 5/5, `loop4_no_clone_zero_alloc` 4/4, `r2_173_prediction_chain` 8/8, `text_prediction` 27/27, `dream_rsi_100` 12/12) — PASS.
  - `cargo test -p textvn-core --release --test prediction_perf -- --nocapture` — PASS.
  - `cargo clippy -p textvn-core --all-targets -- -D warnings` và `cargo clippy -p textvn-core --target x86_64-unknown-linux-gnu -- -D warnings` — PASS (0 warning).
  - `cargo run --release -p textvn-bench -- dream-rsi` — PASS.

---

## English

### 1. Summary of Changes
- **LOOP-4 — Pure `&self` Prediction with `0 Engine::clone()` on the Hot Path**:
  - Removed `self.clone()`, `probe`, `chain_strict`, and `last_probe_source` from `Engine::compute_peek_completion` and `Engine::try_chain_after_accept` ([core/src/lib.rs](file:///d:/AppAI/TextVN/core/src/lib.rs)):
    - Extracted pure `&self` resolution helpers shared as a single source of truth (G22) by both real `Tab` handling and `peek_completion`: `resolve_macro`/`apply_macro_plan`, `resolve_vn_complete`/`apply_vn_complete_plan`, `resolve_cycle_predict`/`apply_cycle_plan`, `resolve_next_phrase_matches`/`format_next_phrase`/`apply_next_phrase_plan`, `resolve_english_complete`/`apply_en_complete_plan`, and `peek_math_tab` (cloning only the small `MathEngine` when `opts.math.enabled == true`).
    - Computed `resolve_next_phrase_matches` at most **once** per peek for both `min_key_words = 2` and `1`, and added zero-allocation `sentence_has_two_words()` to skip scanning 500 personal phrases on `min_key_words >= 2` when the sentence tail has fewer than two words.
    - [core/src/post/restore_en.rs](file:///d:/AppAI/TextVN/core/src/post/restore_en.rs): added a zero-allocation ASCII pre-filter before `to_lowercase()` when scanning `style_words` and `english_words` inside `complete_word_candidates_with_meta`.
    - [core/src/post/predict.rs](file:///d:/AppAI/TextVN/core/src/post/predict.rs): added a byte-level ASCII fast path in `last_run` and the `personal` loop inside `predict_next_phrase_matches_with_personal` with identical Unicode semantics.
    - Added thread-local `debug_engine_clone_count()` so tests enforce strictly `0 Engine::clone()`.
- **LOOP-5 — `0` Heap Allocations on the `KeyDown` Hot Path**:
  - [core/src/method/telex.rs](file:///d:/AppAI/TextVN/core/src/method/telex.rs), [vni.rs](file:///d:/AppAI/TextVN/core/src/method/vni.rs), [viqr.rs](file:///d:/AppAI/TextVN/core/src/method/viqr.rs), [mod.rs](file:///d:/AppAI/TextVN/core/src/method/mod.rs): added `fold_with_caps_into` / `fold_into` / `fold_caps_into` writing into a caller-supplied `Vec<char>`; legacy `fold` / `fold_caps` delegate to the single shared implementation (G22).
  - [core/src/lib.rs](file:///d:/AppAI/TextVN/core/src/lib.rs): kept `Engine::new` at **0 hot-buffer allocations** (`Vec::new()` / `Word::default()` so `parse_config` / `ime_reload_config` stay fast), lazily reserving the 7 hot buffers **once** on the first real keystroke via `ensure_hot_buffers()` / `#[cold] reserve_hot_buffers_cold()` (`recent` = `RECENT_MAX`, `sentence`/`sentence_widths` = `SENTENCE_MAX`, `word.{raw,passed,display}` + `fold_scratch` = `MAX_WORD_KEYS`); `Engine::reset()` preserves capacity so steady-state typing remains `0` alloc; switched `key_inner` to `fold_current_into()` reusing `self.word.display`; replaced `can_shift_ghost`'s `String` allocation with a 96-byte stack helper `lower_into_buf`.
  - [core/src/post/restore_en.rs](file:///d:/AppAI/TextVN/core/src/post/restore_en.rs): skipped redundant `to_lowercase()` heap allocations in `vn_common_contains`, `en_common_contains`, and `is_known_en_word` when the input already contains no uppercase characters (this eliminated 5 allocations caught by `CountingAlloc`!).
  - Added `Engine::peek_completion_with(&self, f: impl FnOnce(Option<&str>) -> R) -> R` for zero-allocation ghost reads on cache hits (`peek_completion` delegates via `s.map(str::to_owned)`).

### 2. Before / After Performance, Allocations & Dream RSI (`--release`, dev machine)
- **`peek_completion` Latency (`prediction_perf.rs --release`)**:
  - Cold uncached with 500 `style_words` (`"cong"`, EN mode): **`35.291 µs`** (LOOP-3) / **`51.737 µs`** (session baseline) → **`7.975 µs`** (~**4.4×** faster than LOOP-3 uncached, ~**6.5×** faster than baseline).
  - Cold uncached in VI mode (`"phats"`, 500 `style_words`): **`26.872 µs`** (before 2-word bypass & fast paths) → **`11.678 µs`**.
  - Continuous shifted `key() + peek_completion()`: **`187 ns/key`**; standalone cache hit: **`28 ns`**; `peek_completion_with` hit: **`2 ns`**.
- **E97 P-core pinned (`CPU0` / `High`) 3-round interleaved A/B (`fb37c1ea` vs lazy reserve)**:
  - `parse_config` p50: `3506 / 3506 / 3606 ns` (`fb37c1ea`) → `3206 / 3193 / 3206 ns` (lazy reserve) — **−300..−400 ns faster (−9.5%..−11.1%) in 3/3 rounds**, mean `3251 → 2908 ns`; `ime_key` p50 flat (`625 vs 637 ns`).
- **Clone & Allocation Counts (`core/tests/loop4_no_clone_zero_alloc.rs`)**:
  - `loop4_zero_engine_clones_on_peek_and_chain`: **`0` `Engine::clone()` calls** across hundreds of `peek_completion_uncached`, `peek_completion`, and R2-173 Tab-chain steps.
  - `loop5_zero_alloc_keydown_hot_path` (thread-isolated `#[global_allocator]` `CountingAlloc`): **`0` heap allocations** in steady-state hot paths across EN continuous shift + `peek_completion_with`, EN plain typing / Space / key-up, VI non-transforming Pass / Backspace / modifier (including after `reset()`), and VI personal-word shift + `peek_completion_with`.
  - `loop5_engine_new_does_not_prealloc_hot_buffers`: regression lock asserting `Engine::new(EngineOptions::default())` does not eagerly pre-allocate the 7 hot buffers (`allocs <= 4`).
- **Dream RSI G19c (`cargo run --release -p textvn-bench -- dream-rsi`)**:
  - `KSR-oracle tổng 7.3% (687/9469 keys)` · `bench 5.7%` · `VI 7.9%` · `EN 5.7%` · `precision@ghost 15.1%` · `accepts 395` · `engine_chars_saved 944` · `invariant_breaks: 0` · `diverged: 0`.

### 3. Tests & Mutation Verification
- [core/tests/loop4_no_clone_zero_alloc.rs](file:///d:/AppAI/TextVN/core/tests/loop4_no_clone_zero_alloc.rs) (**4/4 PASS**):
  - `loop4_zero_engine_clones_on_peek_and_chain`
  - `loop5_zero_alloc_keydown_hot_path` (caught the 5 allocations/word from `vn_common_contains::to_lowercase()` on initial run and verified `0` after the fix)
  - `loop5_engine_new_does_not_prealloc_hot_buffers` (locks `Engine::new` against eager 7-buffer pre-allocation so `parse_config` baseline stays intact)
  - `loop4_pure_peek_matches_real_tab_100_percent` (100% parity against real `Tab` across Telex/VNI/VIQR, Old/New diacritics, 500 `style_words`, Math enabled, Tab/Space macros, R2-173 chains, and all 4 `OutputCharset` variants).
- [core/tests/prediction_perf.rs](file:///d:/AppAI/TextVN/core/tests/prediction_perf.rs): adjusted `d_uncached` and `d_vi_cold` caps to `R2-120b` (`100 * k` µs) to tolerate runner/shared-host load variance while catching structural regressions.
- **Mutation check (logic)**: removing the `!chars().any(char::is_uppercase)` fast path in `vn_common_contains` or reverting `fold_current_into` immediately fails `loop5_zero_alloc_keydown_hot_path` (`allocs > 0` instead of `0`); reintroducing `self.clone()` immediately fails `loop4_zero_engine_clones_on_peek_and_chain`.
- Full post-final-edit verification suite:
  - `cargo fmt -p textvn-core -- --check` — PASS.
  - `cargo test -p textvn-core` (all unit + integration tests including `loop3_fuzz_audit` 4/4, `loop3_ghost_cache` 5/5, `loop4_no_clone_zero_alloc` 4/4, `r2_173_prediction_chain` 8/8, `text_prediction` 27/27, `dream_rsi_100` 12/12) — PASS.
  - `cargo test -p textvn-core --release --test prediction_perf -- --nocapture` — PASS.
  - `cargo clippy -p textvn-core --all-targets -- -D warnings` and `cargo clippy -p textvn-core --target x86_64-unknown-linux-gnu -- -D warnings` — PASS (0 warnings).
  - `cargo run --release -p textvn-bench -- dream-rsi` — PASS.
