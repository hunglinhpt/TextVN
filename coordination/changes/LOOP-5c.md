# LOOP-5c — 0 cấp phát khi học hồ sơ kiểu gõ + phía engine của session / Zero allocations for style learning + the engine side of the session

> claude-opus-7e41b2d9 · 2026-11-30 · Dep: LOOP-5b · P0-8 §7. Hành vi KHÔNG đổi (G19): cùng mục học, cùng thứ tự, cùng số đếm.

## VI

**Vì sao.** Gate LOOP-5/5b dùng `EngineOptions` mặc định (chưa bật học hồ sơ). Cấu hình mặc định THẬT (`config.v1`) bật
`style_learning_enabled` ⇒ mỗi ranh giới từ học từ + cụm 2–3 từ và vẫn cấp phát (hạ chữ `to_lowercase`, `format!` cụm, đuôi câu
`String`, `chars().collect()` trong kiểm hợp lệ, `entry(lower.clone())` ngay cả khi từ đã có). Đo qua `textvn-session` (Linux, câu
Telex 60 phím, xuống + lên): **570** cấp phát.

**Đã sửa:**
- `style_note_word`: hạ chữ trên stack; từ đã có ⇒ `get_mut` (0 cấp phát), chỉ THÊM mục mới mới tạo đúng chuỗi được lưu.
- `style_note_bigram`: đuôi câu + cụm 2/3 từ dựng trong bộ đệm `StyleScratch` của engine (lấy ra / trả lại quanh lời gọi
  `style_note_word`); `on_boundary` dựng `current` cũng trong bộ đệm đó.
- `valid_style_entry` / `plausible_ascii_word`: mảng `[char; 32]` trên stack (`valid_style_text` đã giới hạn mục ≤ 32 ký tự).
- `charset::encoded_len` + `Engine::glyph_count` thay 9 chỗ `emit(..).len()` (chỉ đếm, không dựng chuỗi); `glyphs_of` là MỘT
  nguồn cho `encode_into` và `encoded_len` (G22). `emit` cấp phát như cũ cho chỗ dùng xong bỏ; `emit_out` (pool) chỉ cho
  `insert`/`preedit` của `Outcome` — trước đây chữ mờ/đếm rút cạn pool.
- `textvn-session`: `EngineHost` tái dùng một `EngineStep` (`fill_step`, `step_from_outcome` uỷ quyền), `last_down_action` không
  sao chép `insert`; key-up cũng trả `Outcome` (`recycle`) — `preedit` của key-up lấy từ pool.

**Số đo:** engine bật học hồ sơ, câu Telex lặp ⇒ **0** (gate `loop5c_zero_alloc_hoc_ho_so_kieu_go`; đột biến `entry(lower.to_owned())`
⇒ 41, đỏ). Qua `textvn-session` (Linux / TSF): 570 / 581 ⇒ **250 / 261** cho 60 phím — phần engine = 0, phần còn lại là mô hình
lệnh của session.

**Còn lại ⇒ LOOP-5d:** `Commands` + `String` trong `SetPreedit`/`Commit` (cần `Session::event_into` tái dùng + pool chuỗi — đổi API
mọi adapter và C ABI), composer (`text_after`, `CompositionPlan.text`), chữ mờ khi bật `suggest.enabled`.

## EN

**Why.** The LOOP-5/5b gates use default `EngineOptions` (style learning off). The REAL default config (`config.v1`) turns
`style_learning_enabled` on ⇒ every word boundary learns the word + 2–3-word phrases and still allocated (`to_lowercase`,
`format!` phrases, a sentence-tail `String`, `chars().collect()` in validity checks, `entry(lower.clone())` even for known words).
Measured through `textvn-session` (Linux, 60-key Telex sentence, down + up): **570** allocations.

**Fixed:**
- `style_note_word`: lowercase on the stack; known entry ⇒ `get_mut` (0 allocations); only ADDING a new entry creates exactly
  the string that is stored.
- `style_note_bigram`: sentence tail + 2/3-word phrases are built in the engine's `StyleScratch` buffers (taken out / put back
  around the `style_note_word` call); `on_boundary` builds `current` in the same scratch.
- `valid_style_entry` / `plausible_ascii_word`: `[char; 32]` stack arrays (`valid_style_text` already caps entries at 32 chars).
- `charset::encoded_len` + `Engine::glyph_count` replace 9 `emit(..).len()` sites (count only, no string); `glyphs_of` is ONE
  source for `encode_into` and `encoded_len` (G22). `emit` allocates as before for throw-away uses; `emit_out` (pool) only for an
  `Outcome`'s `insert`/`preedit` — ghost/count paths used to drain the pool.
- `textvn-session`: `EngineHost` reuses one `EngineStep` (`fill_step`; `step_from_outcome` delegates), `last_down_action` no
  longer copies `insert`; key-up hands its `Outcome` back too (`recycle`) — key-up `preedit` comes from the pool.

**Measurements:** engine with style learning, repeated Telex sentence ⇒ **0** (gate `loop5c_zero_alloc_hoc_ho_so_kieu_go`; mutation
`entry(lower.to_owned())` ⇒ 41, red). Through `textvn-session` (Linux / TSF): 570 / 581 ⇒ **250 / 261** for 60 keys — the engine part
is 0, the rest is the session's command model.

**Left ⇒ LOOP-5d:** `Commands` + `String` in `SetPreedit`/`Commit` (needs a reusing `Session::event_into` + string pool — an API
change for every adapter and the C ABI), the composer (`text_after`, `CompositionPlan.text`), ghost text with `suggest.enabled`.
