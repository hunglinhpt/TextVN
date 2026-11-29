# RSI-5 — phạt từ chối có decay theo `(ngữ cảnh, ứng viên)` (P0-8 §6 M4) · Decaying `(context, candidate)` rejection penalty

> Task `RSI-5` (M, Dep: RSI-3 ✓) · agent `antigravity-gemini-37c7c6bc` · **Phần 1 (core)** — Phần 2 (lưu cấu hình qua `config/` + `session/` + bench restart) xếp hàng sau khi `SF-5` nhả giữ chỗ. · Song ngữ VI / EN 1:1.

## VI

### Phạm vi Phần 1 (`textvn-core`)
- Tạo mô-đun thuần logic `core/src/post/rejection.rs`: `RejectionTable`, `RejectionEntry`, `RejectionStats` (`REJECTION_CAP = 64`, 0 cấp phát heap khi bảng rỗng, lọc G8 `valid_key` chỉ nhận từ/cụm alphabetic `1..=32` ký tự).
- Tích hợp vào `core/src/lib.rs`: API `set_rejections`, `with_rejections`, `rejection_snapshot`, `rejection_stats` (giữ nguyên chữ ký `EngineOptions` trong Phần 1 để không xung đột với giữ chỗ `session/` của `SF-5`).

### Thiết kế & hiệu chuẩn
1. **Hai tín hiệu âm cục bộ (G8, 0 log nội dung)**:
   - **Từ chối tường minh** (`EXPLICIT_REJECT_WEIGHT = 5`): Backspace hoặc Esc ngay sau Tab nhận (`settle_predict(false)`) ⇒ đạt ngay `SUPPRESS_THRESHOLD = 5`, ẩn tức thì cặp `(ngữ cảnh, ứng viên)` ở mọi độ dài tiền tố. **Không** ghi từ bị từ chối vào `style_peek_json()` (giữ trọn bất biến `R2-147`).
   - **Bỏ qua lặp lại** (`IGNORE_WEIGHT = 1`, ngưỡng `K = 5`): chữ mờ hiện ra qua `peek_completion` nhưng người dùng gõ phím chữ cái (`is_alphabetic`) **chệch** đầu chữ mờ (`matches_ghost_head` hỗ trợ khớp không phân biệt hoa/thường và nguyên âm nền Telex tiếng Việt `'a'`↔`'á'/'ă'/'â'`, `'d'`↔`'đ'`, v.v.) và không nhấn Tab `K = 5` lần ⇒ ẩn để giảm nhiễu.
   - **Tín hiệu không bị phạt nhầm**: phím không phải chữ cái (`Space`/Enter/dấu câu kết thúc từ ngắn hơn), phím đi theo ký tự đầu chữ mờ (`GhostSource::Shiftable` lẫn `Unshiftable`), và phím bấm ngoài chế độ học (`is_password`, `is_terminal`, `Strategy::Passthrough`, `!style_learning_enabled`). Ngữ cảnh từ đơn `< 3` ký tự (`resolve_vn_complete` / `resolve_english_complete`) và cụm tiếp theo 1 từ `< 4` ký tự (`format_pm(1)`) chỉ dùng cho từ chối tường minh — không auto-ignore để tránh ức chế nhầm cụm hàm phổ biến (`"to"`, `"in"`, `"the"`, `"tr"`), trong khi ngữ cảnh cụm 2 từ trong `format_next_phrase` dùng đủ `<từ trước> <từ cuối>`.
2. **Bán rã tất định & tha thứ**:
   - Đếm nhịp `tick()` tại `FLAG_WORD_END` (`DECAY_INTERVAL_TICKS = 120`), chia đôi bằng dịch bit nguyên `penalty >> halvings` (`MAX_PENALTY = 20`) — không đọc đồng hồ hệ thống, khớp 100% giữa x86_64 và aarch64 trên 3 OS; mục về `0` tự dọn (`decayed_evictions`).
   - Chủ động Tab hoặc Space nhận lại ứng viên trong cùng ngữ cảnh (`record_accept`) ⇒ tha thứ và xoá phạt ngay (`forgives`).
3. **Bất biến `R2-173` & `LOOP-3` O(1)**:
   - Trong `resolve_vn_complete` và `resolve_english_complete`, nếu có ứng viên bị lọc hoặc `has_active_for_candidate(winner)` đúng ⇒ hạ `GhostSource::Unshiftable` để đường dịch O(1) không lệch với `peek_completion_uncached()` / Tab thật.

### Hiệu chuẩn `K` & kết quả `dream-rsi` (Windows x86_64 `--release`, không hồi quy G19c)
| Phép đo | Mốc chuẩn trước `RSI-5` | Khớp đầu chữ + `K=3` (có `alpha/pm` lọc) | **`RSI-5` khóa (`K=5`, lọc `is_alphabetic` + ngữ cảnh 2 từ)** |
|---|---:|---:|---:|
| `KSR-oracle` (`saved/baseline`) | `687 / 9469` (`7.3%`) | `687 / 9469` (`7.3%`) | **`687 / 9469` (`7.3%`)** |
| `learn_vi` (lượt 1 / phiên / khởi động lại) | `620 / 631 / 746` | `616 / 623 / 749` (tụt VI) | **`620 / 631 / 746` (= chuẩn)** |
| `learn_en` (lượt 1 / phiên / khởi động lại) | `223 / 236 / 438` | `223 / 236 / 438` | **`223 / 236 / 438` (= chuẩn)** |
| `invariant_breaks` / `diverged` | `0 / 0` | `0 / 0` | **`0 / 0`** |

- Lỗi mới / bài học ghi nhận (`E105` đề xuất): theo dõi ignore trên mọi phím in được (gồm `Space`) và ghép ngữ cảnh cụm 2 từ vào mỗi từ cuối làm `learn_en_first` tụt `223 → 213`; giới hạn `k.printable().is_some_and(char::is_alphabetic)`, hỗ trợ đầu chữ mờ không phân biệt hoa/dấu nền Telex, giữ ngữ cảnh 2 từ cho `format_next_phrase` và hiệu chuẩn `K = 5` phục hồi toàn bộ KPI về 0 hồi quy.

### Kiểm thử Phần 1
- `cargo test -p textvn-core` (gồm 5 unit test trong `rejection.rs` + 7 test tích hợp trong `core/tests/rsi5_rejection_penalty.rs` dùng `textvn_core::sim` + toàn bộ `audit_r2_140`, `loop3_fuzz_audit`, `r2_173_ghost_equals_real_tab_fuzz`, `loop4_no_clone_zero_alloc`, `dream_rsi_100`).
- `cargo test -p textvn-core --release --test prediction_perf`, `cargo fmt -p textvn-core -- --check`, `cargo clippy -p textvn-core --all-targets -- -D warnings`, `cargo run --release -p textvn-bench -- dream-rsi`.

---

# English

> Task `RSI-5` (M, Dep: RSI-3 ✓) · agent `antigravity-gemini-37c7c6bc` · **Part 1 (core)** — Part 2 (config persistence via `config/` + `session/` + restart bench) queued once `SF-5` releases its reservations. · 1:1 VI / EN bilingual parity.

### Scope of Part 1 (`textvn-core`)
- Added pure-logic module `core/src/post/rejection.rs`: `RejectionTable`, `RejectionEntry`, `RejectionStats` (`REJECTION_CAP = 64`, 0 heap allocations when empty, G8 `valid_key` filter allowing only alphabetic words/phrases of `1..=32` chars).
- Wired into `core/src/lib.rs`: public APIs `set_rejections`, `with_rejections`, `rejection_snapshot`, `rejection_stats` (kept `EngineOptions` unchanged in Part 1 so `session/` stays untouched while reserved by `SF-5`).

### Design & Calibration
1. **Two local negative signals (G8, zero content logging)**:
   - **Explicit reject** (`EXPLICIT_REJECT_WEIGHT = 5`): Backspace or Esc immediately after Tab acceptance (`settle_predict(false)`) ⇒ hits `SUPPRESS_THRESHOLD = 5` immediately, hiding `(context, candidate)` across all prefix lengths. Rejected candidates are **never** written into `style_peek_json()` (preserves `R2-147` invariants).
   - **Repeated ignore** (`IGNORE_WEIGHT = 1`, threshold `K = 5`): ghost is shown via `peek_completion` and the user types an alphabetic key (`is_alphabetic`) that **diverges** from the ghost head (`matches_ghost_head` supports case-insensitive matching plus Vietnamese Telex base vowels `'a'`↔`'á'/'ă'/'â'`, `'d'`↔`'đ'`, etc.) without pressing Tab for `K = 5` consecutive times ⇒ suppressed to cut noise.
   - **Non-penalized signals**: non-alphabetic keys (`Space`/Enter/punctuation ending a shorter word), keys following the ghost head (both `Shiftable` and `Unshiftable`), and keystrokes outside learning mode (`is_password`, `is_terminal`, `Strategy::Passthrough`, `!style_learning_enabled`). Single-word contexts `< 3` chars (`resolve_vn_complete` / `resolve_english_complete`) and 1-word next-phrase contexts `< 4` chars (`format_pm(1)`) respond to explicit rejections only — never auto-ignored — preventing false suppression on high-fanout function words (`"to"`, `"in"`, `"the"`, `"tr"`), while 2-word next-phrase matches record full `<prev> <last>` contexts.
2. **Deterministic decay & forgiveness**:
   - Advances `tick()` on `FLAG_WORD_END` (`DECAY_INTERVAL_TICKS = 120`), halving via integer bit-shift `penalty >> halvings` (`MAX_PENALTY = 20`) — zero wall-clock reads, identical across x86_64 and aarch64 on all 3 OSes; zeroed entries are compacted (`decayed_evictions`).
   - Actively accepting the candidate in that context via Tab or Space (`record_accept`) forgives and clears the penalty (`forgives`).
3. **`R2-173` & `LOOP-3` O(1) Soundness**:
   - In `resolve_vn_complete` and `resolve_english_complete`, if any candidate was filtered or `has_active_for_candidate(winner)` is true, `ghost_source` is downgraded to `GhostSource::Unshiftable` so O(1) cache shift never diverges from `peek_completion_uncached()` / real `Tab`.

### `K` Calibration & `dream-rsi` Results (Windows x86_64 `--release`, zero G19c regressions)
| Metric | Pre-`RSI-5` Baseline | Ghost-head + `K=3` (`alpha/pm` scoped) | **`RSI-5` Locked (`K=5`, `is_alphabetic` + 2-word ctx)** |
|---|---:|---:|---:|
| `KSR-oracle` (`saved/baseline`) | `687 / 9469` (`7.3%`) | `687 / 9469` (`7.3%`) | **`687 / 9469` (`7.3%`)** |
| `learn_vi` (pass 1 / session / restart) | `620 / 631 / 746` | `616 / 623 / 749` (VI drop) | **`620 / 631 / 746` (= baseline)** |
| `learn_en` (pass 1 / session / restart) | `223 / 236 / 438` | `223 / 236 / 438` | **`223 / 236 / 438` (= baseline)** |
| `invariant_breaks` / `diverged` | `0 / 0` | `0 / 0` | **`0 / 0`** |

- Lesson / incident note: tracking ignores on non-alphabetic keys (`Space`) and collapsing 2-word next-phrase contexts to `last_word` caused `learn_en_first` to drop (`223 → 213`); scoping ignores to `k.printable().is_some_and(char::is_alphabetic)`, matching ghost heads across case and Vietnamese Telex base letters, preserving 2-word contexts in `format_next_phrase`, and calibrating `K = 5` restored zero regressions across every metric.

### Part 1 Verification
- `cargo test -p textvn-core` (5 unit tests in `rejection.rs` + 7 integration tests in `core/tests/rsi5_rejection_penalty.rs` via `textvn_core::sim` + full `audit_r2_140`, `loop3_fuzz_audit`, `r2_173_ghost_equals_real_tab_fuzz`, `loop4_no_clone_zero_alloc`, `dream_rsi_100`).
- `cargo test -p textvn-core --release --test prediction_perf`, `cargo fmt -p textvn-core -- --check`, `cargo clippy -p textvn-core --all-targets -- -D warnings`, `cargo run --release -p textvn-bench -- dream-rsi`.
