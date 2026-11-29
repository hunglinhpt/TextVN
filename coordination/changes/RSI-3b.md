# RSI-3b — bán rã hồ sơ từ cá nhân theo chu kỳ học (P0-8 §6 M2) · Learning-cycle decay of the personal word profile

> Task `RSI-3b` (phần còn lại của RSI-3) · agent `claude-opus-7e41b2d9` · chủ repo chọn 2026-11-29 (AskUserQuestion):
> **bán rã theo chu kỳ học, KHÔNG lưu ngày giờ** · Song ngữ VI / EN 1:1.

## VI
- **Vấn đề**: hồ sơ từ (`style_profile.words`) chỉ có `count`; từ dùng nhiều một thời rồi bỏ hẳn (đổi dự án, đổi chủ đề)
  giữ hạng cao mãi — chỉ có "giảm nửa toàn hồ sơ khi một từ ≥ 256", giữ nguyên thứ tự tương đối.
- **Thiết kế (theo lựa chọn của chủ repo)**: mỗi từ mang `idle` = số lần-từ đã học (tổng count của các drain) kể từ lần dùng
  từ đó gần nhất. `merge_deltas` cộng lượng học của lượt vào `idle` mọi từ, đặt `idle = 0` cho từ có trong lượt, rồi mỗi
  `STYLE_IDLE_HALF_LIFE = 30 000` lần-từ không dùng ⇒ `count` chia đôi (tối thiểu 1; trần/one-off của `sanitize` dọn mục nhỏ).
  Không đồng hồ: nghỉ gõ không làm hồ sơ phai; không ghi ngày giờ dùng từ (G8 — không thêm dữ liệu nhạy cảm).
- **Lưu**: `StyleWord.idle` (serde `default`, không ghi khi 0 — tệp cũ đọc được, tệp mới gọn); schema `config.v1` thêm
  `words[].idle` (tuỳ chọn, ≥ 0); macOS `ConfigModel.swift` `StyleWord.idle` (decodeIfPresent, chỉ ghi khi > 0 — lưu Cài đặt
  không làm mất). Linux settings chỉ đọc số tổng ⇒ không đổi. `sanitize` gộp trùng khoá lấy `idle` nhỏ nhất (lần dùng gần nhất).
- **Đo**: KPI học cá nhân của bench (một lượt gõ lại ≈ vài nghìn lần-từ) không đổi — đúng kỳ vọng (bán rã tác động sau ~30 000
  lần-từ); hành vi đo bằng test đổi chủ đề.
- **Kiểm thử**: `config/tests/rsi3b_decay.rs` (dùng lại reset idle · đủ một chu kỳ chia đôi đúng một lần · nhiều chu kỳ ·
  tối thiểu 1 · đổi chủ đề từ mới vượt từ đã bỏ · tệp cũ không có idle · serde không ghi idle=0 · sanitize gộp lấy idle nhỏ
  nhất); Swift `testStyleWordIdleRoundTrip`. Đột biến 4/4 đỏ: không cộng idle; không reset khi dùng; không chia đôi; gộp lấy max.

## EN
- **Problem**: the word profile (`style_profile.words`) only had `count`; a word used heavily for a while then dropped (new
  project, new topic) kept its high rank forever — the only decay was "halve the whole profile when a word reaches 256",
  which preserves relative order.
- **Design (owner's choice)**: each word carries `idle` = learned word-occurrences (sum of drain counts) since that word was
  last used. `merge_deltas` adds the batch's learned volume to every word's `idle`, sets `idle = 0` for words in the batch,
  then every `STYLE_IDLE_HALF_LIFE = 30,000` unused occurrences ⇒ `count` is halved (minimum 1; the cap/one-off pruning of
  `sanitize` removes small entries). No clock: not typing does not fade the profile; no per-word usage dates are stored
  (G8 — no new sensitive data).
- **Storage**: `StyleWord.idle` (serde `default`, not written when 0 — old files load, new files stay compact); the
  `config.v1` schema adds optional `words[].idle` (≥ 0); macOS `ConfigModel.swift` `StyleWord.idle` (decodeIfPresent, written
  only when > 0 — saving Settings does not lose it). Linux settings only read totals ⇒ unchanged. `sanitize` merges duplicate
  keys taking the smallest `idle` (most recent use).
- **Measurement**: the bench personal-learning KPI (one retyping pass ≈ a few thousand occurrences) is unchanged — as
  expected (decay acts after ~30,000 occurrences); the behaviour is measured by the topic-shift test.
- **Testing**: `config/tests/rsi3b_decay.rs` (reuse resets idle · one full cycle halves exactly once · several cycles ·
  minimum 1 · topic shift: the new word overtakes the dropped one · old file without idle · serde omits idle=0 · sanitize
  merge keeps the smallest idle); Swift `testStyleWordIdleRoundTrip`. Mutations 4/4 red: no idle increment; no reset on use;
  no halving; merge taking max.
