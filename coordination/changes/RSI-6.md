# RSI-6 phần 1 — "giấc mơ" hợp nhất hồ sơ trong phiên (P0-8 §6 M5) · Part 1 — in-session dream consolidation

> Task `RSI-6` (cỡ L, Dep: RSI-3, LOOP-1) · agent `claude-opus-7e41b2d9` · phần 1 chạy ở đường chậm sẵn có (drain của host);
> phần dùng `Session::poll_idle` chờ LOOP-1.

## VI

- **Vấn đề đo được** (bench `dream-rsi`, lượt học cá nhân gõ lại held-out): cùng một phiên chỉ tiết kiệm **VI 9,6% / EN 9,3%**,
  trong khi sau khởi động lại (hồ sơ nạp từ config) là **11,4% / 17,1%**. Thí nghiệm tách nguyên nhân: không do bảng phạt hay
  trạng thái engine (đổi qua lại cho kết quả y hệt) mà do **nội dung hồ sơ** — danh sách trong phiên (trần 500) bị xáo liên tục,
  cứ 64 lần thay từ thì mọi count chia đôi (R2-146) ⇒ cả 500 mục về count 1, mất tần suất; config hợp nhất từ count thật.
- **Sửa (G22 — một luật)**: `textvn_core::post::style_consolidate::consolidate` (gộp trùng cộng count, `idle` lấy min, sắp count
  giảm dần, trần 200, tỉa count-1 còn 60 khi hồ sơ > 120, chia đôi khi có mục ≥ 256) — `StyleProfileSettings::sanitize` của
  config gọi đúng hàm này (hằng số `STYLE_WORD_CAP`/`STYLE_ONEOFF_*`/`STYLE_DECAY_AT` re-export, API giữ nguyên). Engine giữ
  `style_base` (hồ sơ đã hợp nhất gần nhất) và trong `style_clear_pending` — điểm chung của drain TSF và persist FFI, ngoài đường
  phím — dựng lại `style_words = consolidate(base ⊕ phần vừa drain)`, tức đúng hồ sơ lần khởi động sau mới có.
- **Số đo (G19)**: học trong phiên VI 9,6% → **11,4%**, EN 9,3% → **17,1%**; KSR-oracle tổng 7,3% (687/9469), precision 17,6%,
  nhiễu 25,5/100, accepts 395 **không đổi**; 0 vi phạm bất biến chữ mờ = Tab.
- **Test**: `core/tests/rsi6_consolidate.rs` (hồ sơ xáo mất tần suất trước drain; sau drain count thật 100/59/30, ≤ trần, ≤ 60
  mục count-1, idempotent; drain lần sau cộng trên gốc không đếm đôi; tắt tự học thì không đụng hồ sơ) + parity
  `config/tests/rsi6_parity.rs` (hồ sơ engine sau 2 đợt drain == hồ sơ config lưu từ cùng các drain JSON) + 4 test đơn vị luật.
  Đột biến: bỏ lời gọi hợp nhất / đếm đôi phần drain / không cập nhật gốc / config cộng lệch count ⇒ đều đỏ.
- **Hiệu năng**: chạy ở drain (≤ 1 lần/60 s ở tray), không ở đường phím; `Engine::new` chỉ thêm một bản sao danh sách hồ sơ
  (rỗng ⇒ 0 cấp phát).

## EN

- **Measured problem** (bench `dream-rsi`, personal-learning pass retyping held-out text): the same session saves only
  **VI 9.6% / EN 9.3%**, while after a restart (profile loaded from config) it is **11.4% / 17.1%**. A split experiment shows the
  cause is neither the rejection table nor engine state (swapping them gives identical results) but **the profile content** — the
  in-session list (cap 500) churns constantly and every 64 replacements halve all counts (R2-146), so all 500 entries end at
  count 1 and lose frequency; config consolidates from the true counts.
- **Fix (G22 — one rule)**: `textvn_core::post::style_consolidate::consolidate` (merge duplicates summing counts, `idle` takes the
  min, sort by count descending, cap 200, trim count-1 entries to 60 once the profile exceeds 120, halve when an entry reaches 256)
  — config's `StyleProfileSettings::sanitize` calls exactly this function (constants `STYLE_WORD_CAP`/`STYLE_ONEOFF_*`/
  `STYLE_DECAY_AT` re-exported, API unchanged). The engine keeps `style_base` (the latest consolidated profile) and in
  `style_clear_pending` — the common point of the TSF drain and the FFI persist, off the key path — rebuilds
  `style_words = consolidate(base ⊕ just-drained part)`, i.e. exactly the profile the next start would load.
- **Numbers (G19)**: in-session learning VI 9.6% → **11.4%**, EN 9.3% → **17.1%**; overall KSR-oracle 7.3% (687/9469), precision
  17.6%, noise 25.5/100, accepts 395 **unchanged**; 0 ghost = Tab invariant breaks.
- **Tests**: `core/tests/rsi6_consolidate.rs` (a churned profile loses frequency before the drain; after the drain true counts
  100/59/30, within the cap, ≤ 60 count-1 entries, idempotent; a later drain adds onto the base without double counting; learning
  off leaves the profile alone) + parity `config/tests/rsi6_parity.rs` (the engine profile after 2 drain rounds == the profile
  config saves from the same drain JSON) + 4 unit tests of the rule. Mutations: drop the consolidation call / double-count the
  drained part / do not update the base / config skews counts ⇒ all red.
- **Performance**: runs at drain time (≤ once per 60 s in the tray), never on the key path; `Engine::new` only adds one copy of the
  profile list (empty ⇒ 0 allocations).
