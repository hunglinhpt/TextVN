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
  Chờ `core/src/post/predict.rs` được nhả (đang giữ cho LOOP-4).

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
  Waiting for `core/src/post/predict.rs` to be released (reserved for LOOP-4).

### Part 1 testing
- `cargo test -p textvn-bench` 15 passed, including `rsi3_hoc_ca_nhan_qua_duong_luu_that_va_gate_bat_tut` (profile has
  entries; EN after restart > pass 1; the gate passes against itself, a higher learning baseline fails on the right item, an
  old baseline does not fail spuriously). Mutation (D3): dropping `merge_deltas` ⇒ test red. `dream_rsi_sim_deterministic`
  also compares the learning block. Tests share one measured run (`base_run`) — 37 s in debug. clippy Windows + Linux
  `-D warnings`, rustfmt clean.
