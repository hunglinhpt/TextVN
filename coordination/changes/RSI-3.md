# RSI-3 — chấm điểm nội suy base + cá nhân (P0-8 §6 M2) · Interpolated base + personal scoring

> Task `RSI-3` (L, Dep: RSI-2 ✓, SF-4 ✓) · agent `claude-opus-7e41b2d9` · Song ngữ VI / EN 1:1.

## VI

### Phần 1 — KPI "Học cá nhân" trong `textvn-bench` (P0-8 §4)
- `dream_rsi_oracle_run` đo thêm khối `learn` (gate G19c dùng chung): trên held-out VI và EN, "người dùng" oracle gõ
  **lượt 1** trên engine mới (tự học BẬT như mặc định từ 0.2.74), rồi gõ lại đúng các câu đó ở **lượt 2 cùng phiên** và
  **lượt 2 sau khởi động lại**. "Khởi động lại" đi đúng đường lưu thật của tray/adapter: `style_drain_json` (lặp tới `{}`
  vì mỗi lượt drain có trần) → `textvn_config::parse_style_drain` → `StyleProfileSettings::merge_deltas` (trần 200 +
  sanitize) → `textvn_session::engine_opts::options_from_config` (một nguồn ánh xạ, G22) → engine mới.
- JSON baseline thêm `learn_vi_first|session|restart`, `learn_en_first|session|restart`, `learn_*_profile_words`;
  `check` đỏ khi bất kỳ số "cùng phiên"/"sau khởi động lại" nào tụt so baseline — **chỉ khi baseline đã có khoá** (baseline
  cũ không đỏ giả; baseline mới phải re-record từ CI như R2-176).
- Báo cáo `dream-rsi` thêm dòng "học cá nhân".

### Số đo gốc (máy dev Windows x86_64, `--release`, held-out VI 6 598 / EN 2 556 phím)
| | lượt 1 | lượt 2 cùng phiên | lượt 2 sau khởi động lại | mục hồ sơ |
|---|---|---|---|---|
| VI | 608 (9,2%) | **596 (9,0%) — TỤT** | 711 (10,8%) | 200 (chạm trần) |
| EN | 222 (8,7%) | 236 (9,2%) | 437 (17,1%) | 125 |

KPI chung không đổi (KSR-oracle tổng 7,3%, accepts 395, bất biến 0).

### Phân tích (đầu vào Phần 2)
- Hồ sơ VI sau khởi động lại chỉ còn mục `count ≥ 2` (sanitize giữ top-200 theo count). Trong phiên, mỗi từ/cụm vừa gõ
  MỘT lần được thêm `count = 1` và — vì ứng viên cá nhân luôn xếp TOP (`weight = 100 + min(count,30) + recency`) — đẩy
  ứng viên tĩnh tốt hơn xuống (chủ yếu cụm 2 từ gõ 1 lần như "khách hàng", "em đã"). Đó là lý do học cùng phiên làm VI tụt.
- Thí nghiệm (chỉ ở worktree riêng, `core/src/post/predict.rs`):

| Biến thể | VI 1 / phiên / khởi động lại | EN | KPI chung |
|---|---|---|---|
| gốc | 608 / 596 / 711 | 222 / 236 / 437 | không đổi |
| tắt recency | 611 / 599 / 714 | = | = |
| **cá nhân chỉ TOP khi count ≥ 2** | **620 / 622 / 746** | 223 / 236 / 438 | = |
| count ≥ 3 | 609 / 615 / 740 | = | = |
| bỏ count = 1 CHỈ khi từ có trong lexicon | 533 / 514 / 673 | = | = |

- Kết luận: bằng chứng 1 lần là yếu — không được thắng mô hình nền; nhưng xoá hẳn thì mất "học từ mới ngay" (tên riêng).
  **Phần 2 (thiết kế W)**: mục cá nhân `count < 2` vào tầng YẾU — không che ứng viên tĩnh, xếp SAU tĩnh + nhánh không dấu,
  chỉ thắng khi tĩnh rỗng; meta (`personal`, `personal_hits_len`) báo đúng tầng thắng để đường dịch O(1) của LOOP-3 vẫn
  đúng (gate fuzz `core/tests/loop3_fuzz_audit.rs` thêm biến thể học trong phiên). Đồng bộ `predict_impl_reference`.

### Phần 2 — tầng cá nhân YẾU (thiết kế W, `core/src/post/predict.rs`)
- `PERSONAL_STRONG_MIN_COUNT = 2`: mục `count ≥ 2` = tầng MẠNH, xếp TOP như trước. Mục `count < 2` = tầng YẾU: không vào
  `has_ext`, không che ứng viên tĩnh (`is_shadowed_by_personal`), chèn SAU mọi nguồn tĩnh + nhánh không dấu, chỉ thắng
  khi tất cả rỗng. Khi tầng yếu thắng, meta báo `personal = true`, `personal_hits_len = số mục yếu`, `has_ext` gộp
  thêm cờ ext của mục yếu (thận trọng cho đường dịch O(1) LOOP-3); `from_unacc` tính trước khi chèn mục yếu.
  `predict_impl_reference` (test parity LOOP-2) theo cùng ngữ nghĩa.
- Số đo (`textvn-bench dream-rsi`, cùng máy): **VI học 608/596/711 → 620/631/746** (lượt 1 / cùng phiên / sau khởi động
  lại — hết tụt trong phiên, +4,9% sau khởi động lại); EN 222/236/437 → 223/236/438; KSR-oracle tổng 687, VI 524, EN
  145, bench 18, chữ mờ hiện 3 185 / đúng 480, accepts 395, bất biến 0, lệch 0 — **không đổi** (G19c).
- Kiểm thử: `rsi3_tang_ca_nhan_yeu_khong_vuot_tinh_nhung_van_hoc_tu_moi` (mục count=1 không vượt top-1 tĩnh; count=2
  TOP; từ mới "khanhpham" gõ một lần vẫn được gợi ý khi tĩnh rỗng; meta đúng tầng; tham chiếu cùng kết quả) và
  `rsi3_tang_yeu_thang_khi_tinh_rong_va_dich_khop_uncached` (học "khanhpham"/"zalopay" một lần, gõ lại tiền tố, đi theo
  chữ mờ — cache luôn khớp `peek_completion_uncached`, đường dịch chạy). Fuzz LOOP-3 thêm biến thể tự học trong phiên
  + hạt giống từ mới. Đột biến (D3): ngưỡng về 1 (luôn TOP như cũ) / bỏ tầng yếu / không đặt meta tầng thắng ⇒ đều đỏ.
- Còn lại của M2 (task sau, cần quyết định schema): decay theo thời gian (`last_used` theo ngày, half-life ~30 ngày —
  đổi `config.v1` 3 OS) và λ nội suy theo lượng dữ liệu (đề xuất task RSI-3b, cần chủ repo chốt schema).
- **Đường EN (`restore_en.rs`) GIỮ nguyên** — đã đo: áp tầng yếu cho EN (count=1 xuống tier 4 sau mọi nguồn tĩnh) làm EN
  **tụt** 223/236/438 → 196/186/431 (từ EN gõ một lần thường lặp lại ngay — bằng chứng 1 lần có ích ở EN, có hại ở VI
  nơi mục 1 lần chủ yếu là cụm 2 âm tiết). Ngưỡng tầng vì thế theo ngôn ngữ: VI = 2, EN = 1.

### Kiểm thử Phần 1
- `cargo test -p textvn-bench` 15 passed, gồm `rsi3_hoc_ca_nhan_qua_duong_luu_that_va_gate_bat_tut` (hồ sơ có mục; EN sau
  khởi động lại > lượt 1; gate tự so pass, baseline học cao hơn ⇒ đỏ đúng mục; baseline cũ không đỏ giả). Đột biến (D3): bỏ
  `merge_deltas` ⇒ test đỏ. `dream_rsi_sim_deterministic` so thêm khối học. Test dùng chung một lượt đo (`base_run`) — debug
  37 s. clippy Windows + Linux `-D warnings`, rustfmt sạch.

## EN

### Part 1 — the "personal learning" KPI in `textvn-bench` (P0-8 §4)
- `dream_rsi_oracle_run` also measures a `learn` block (shared G19c gate): on the VI and EN held-out sets the oracle "user"
  types **pass 1** on a fresh engine (learning ON, the default since 0.2.74), then retypes the same sentences in **pass 2 in
  the same session** and **pass 2 after a restart**. "Restart" follows the real tray/adapter persistence path:
  `style_drain_json` (repeated until `{}` because each drain is capped) → `textvn_config::parse_style_drain` →
  `StyleProfileSettings::merge_deltas` (cap 200 + sanitize) → `textvn_session::engine_opts::options_from_config` (single
  mapping source, G22) → a fresh engine.
- The baseline JSON gains `learn_vi_first|session|restart`, `learn_en_first|session|restart`, `learn_*_profile_words`;
  `check` fails when any "same session"/"after restart" number drops below the baseline — **only when the baseline already
  has the key** (old baselines never fail spuriously; the new baseline must be re-recorded from CI as per R2-176).
- The `dream-rsi` report gains a "personal learning" line.

### Baseline numbers (Windows x86_64 dev machine, `--release`, held-out VI 6,598 / EN 2,556 keys)
| | pass 1 | pass 2 same session | pass 2 after restart | profile entries |
|---|---|---|---|---|
| VI | 608 (9.2%) | **596 (9.0%) — DROPS** | 711 (10.8%) | 200 (cap hit) |
| EN | 222 (8.7%) | 236 (9.2%) | 437 (17.1%) | 125 |

Shared KPIs unchanged (total KSR-oracle 7.3%, accepts 395, invariant 0).

### Analysis (input to Part 2)
- After a restart the VI profile holds only `count ≥ 2` entries (sanitize keeps the top 200 by count). In-session, every
  word/phrase typed ONCE is added with `count = 1` and — because personal candidates always rank TOP
  (`weight = 100 + min(count,30) + recency`) — pushes better static candidates down (mostly 2-word phrases typed once such as
  "khách hàng", "em đã"). That is why in-session learning makes VI worse.
- Experiments (isolated worktree only, `core/src/post/predict.rs`):

| Variant | VI 1 / session / restart | EN | shared KPIs |
|---|---|---|---|
| baseline | 608 / 596 / 711 | 222 / 236 / 437 | unchanged |
| recency off | 611 / 599 / 714 | = | = |
| **personal TOP only when count ≥ 2** | **620 / 622 / 746** | 223 / 236 / 438 | = |
| count ≥ 3 | 609 / 615 / 740 | = | = |
| drop count = 1 ONLY when the word is in the lexicon | 533 / 514 / 673 | = | = |

- Conclusion: one sighting is weak evidence — it must not beat the base model; deleting it outright would lose "learn a new
  word immediately" (proper names). **Part 2 (design W)**: personal entries with `count < 2` go to a WEAK tier — they do not
  shadow static candidates, rank AFTER static + the unaccented branch, and win only when static is empty; the meta
  (`personal`, `personal_hits_len`) reports the tier that actually won so the LOOP-3 O(1) shift path stays correct (the
  `core/tests/loop3_fuzz_audit.rs` fuzz gate gains an in-session learning variant). `predict_impl_reference` kept in sync.

### Part 2 — the WEAK personal tier (design W, `core/src/post/predict.rs`)
- `PERSONAL_STRONG_MIN_COUNT = 2`: entries with `count ≥ 2` = STRONG tier, ranked TOP as before. Entries with `count < 2` =
  WEAK tier: excluded from `has_ext`, never shadow static candidates (`is_shadowed_by_personal`), appended AFTER every
  static source + the unaccented branch, and win only when all of those are empty. When the weak tier wins, the meta
  reports `personal = true`, `personal_hits_len = number of weak entries`, and `has_ext` also folds in the weak entries'
  ext flag (conservative for the LOOP-3 O(1) shift path); `from_unacc` is computed before the weak entries are appended.
  `predict_impl_reference` (LOOP-2 parity test) follows the same semantics.
- Numbers (`textvn-bench dream-rsi`, same machine): **VI learning 608/596/711 → 620/631/746** (pass 1 / same session /
  after restart — no more in-session drop, +4.9% after restart); EN 222/236/437 → 223/236/438; total KSR-oracle 687, VI
  524, EN 145, bench 18, ghosts shown 3,185 / good 480, accepts 395, invariant 0, diverged 0 — **unchanged** (G19c).
- Tests: `rsi3_tang_ca_nhan_yeu_khong_vuot_tinh_nhung_van_hoc_tu_moi` (a count=1 entry does not beat the static top-1;
  count=2 is TOP; a new word "khanhpham" typed once is still suggested when static is empty; meta reports the winning
  tier; the reference returns the same) and `rsi3_tang_yeu_thang_khi_tinh_rong_va_dich_khop_uncached` (learn
  "khanhpham"/"zalopay" once, retype the prefix, follow the ghost — the cache always matches `peek_completion_uncached`,
  the shift path runs). The LOOP-3 fuzz gains an in-session learning variant + new-word seeds. Mutations (D3): threshold
  back to 1 (always TOP as before) / weak tier dropped / winning-tier meta not set ⇒ all red.
- Rest of M2 (follow-up task, needs a schema decision): time decay (`last_used` per day, half-life ~30 days — a
  `config.v1` change on 3 OSes) and λ interpolation by amount of user data (proposed task RSI-3b, needs the owner to settle
  the schema).
- **The EN path (`restore_en.rs`) is KEPT as is** — measured: applying the weak tier to EN (count=1 moved to tier 4 after
  every static source) makes EN **drop** 223/236/438 → 196/186/431 (an EN word typed once is usually repeated soon — one
  sighting helps in EN and hurts in VI, where one-off entries are mostly 2-syllable phrases). The tier threshold is
  therefore per language: VI = 2, EN = 1.

### Part 1 testing
- `cargo test -p textvn-bench` 15 passed, including `rsi3_hoc_ca_nhan_qua_duong_luu_that_va_gate_bat_tut` (profile has
  entries; EN after restart > pass 1; the gate passes against itself, a higher learning baseline fails on the right item, an
  old baseline does not fail spuriously). Mutation (D3): dropping `merge_deltas` ⇒ test red. `dream_rsi_sim_deterministic`
  also compares the learning block. Tests share one measured run (`base_run`) — 37 s in debug. clippy Windows + Linux
  `-D warnings`, rustfmt clean.
