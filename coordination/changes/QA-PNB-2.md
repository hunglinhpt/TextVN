# QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-03 · Thẻ / Card: QA-PNB (lô 2 / batch 2)

## VI

**Rà soát**: 30 mã E31–E60 trong `regression-index.md`. Mã quy trình / gate (E31–E33, E35–E37, E39–E41, E44, E51–E54,
E58, E59 — gitattributes, preflight, README/UI gate, `-Werror`, fuzz, test `#[ignore]`) được chặn bởi preflight/CI, không
áp P/N/B đơn vị. Mã hành vi đã đủ sẵn: E34, E42, E43 (thêm bằng chứng âm `tat_tu_hoc_thi_khong_ghi_tu_nao` vào sổ hồi
quy), E45–E50, E56, E57, E60.

**Bổ sung (thiếu âm / biên)**:
- **E55** `core/tests/e55_math_keys_typed_pnb.rs` (G19b, `dream-rsi.md` §3): Math tắt/bật đều đếm `keys_typed` đúng 1 lần;
  key-up, phím bơm, Ctrl+V, mũi tên, Shift không đếm khi Math bật; biên: leader `` ` `` bị Math nuốt vẫn là 1 phím thật,
  auto-repeat đếm mỗi lần.
- **E38** `session/tests/e38_idle_ms_pnb.rs`: ở mức `Session`, phím chữ và Backspace hẹn `TimerStart { TIMER_IDLE, ms }`
  đúng `assist.display.idle_ms` (biên 1 ms, `u32::MAX`, thiếu ⇒ 1000); Enter / Esc / mũi tên và ô mật khẩu không hẹn.

**Câu hỏi mở (chủ repo)**: `assist.display.idle_ms = 0` (schema cho phép `minimum: 0`) ⇒ mỗi phím hẹn timer 0 ms ⇒ Trợ lý
kiểm + hiện ngay khi đang gõ (trái P9 "dừng gõ mới hiện"). Không phải mặc định và chưa có UI đặt 0; cần chốt 0 = tắt hay
kiểm ngay trước khi khoá bằng test.

**Sổ**: `docs/specs/test-matrix-pnb.md` (10 dòng lô 2), `docs/specs/regression-index.md` (E38, E43, E55).

## EN

**Audit**: the 30 codes E31–E60 in `regression-index.md`.
- **Process / gate codes**: E31–E33, E35–E37, E39–E41, E44, E51–E54, E58 and E59. They cover gitattributes, preflight,
  the README/UI gate, `-Werror`, fuzz and `#[ignore]` tests. Preflight and CI guard them, so unit P/N/B does not apply.
- **Behaviour codes already covered**: E34, E42, E43, E45–E50, E56, E57 and E60. For E43 the negative test
  `tat_tu_hoc_thi_khong_ghi_tu_nao` was added to the regression index.

**Added (missing negative / boundary cases)**:
- **E55** `core/tests/e55_math_keys_typed_pnb.rs` (G19b, `dream-rsi.md` §3):
  - with Math off or on, `keys_typed` counts each key exactly once;
  - with Math on, key-up, injected keys, Ctrl+V, arrows and Shift do not count;
  - boundary: a `` ` `` leader that Math consumes is still one real key, and auto-repeat counts each repeat.
- **E38** `session/tests/e38_idle_ms_pnb.rs`, at the `Session` level:
  - letter keys and Backspace start `TimerStart { TIMER_IDLE, ms }` with exactly `assist.display.idle_ms`;
  - boundaries: 1 ms, `u32::MAX`, and a missing value gives 1000;
  - Enter / Esc / arrows and password fields do not start it.

**Open question (repo owner)**: `assist.display.idle_ms = 0` is allowed by the schema (`minimum: 0`). With it, every key starts
a 0 ms timer, so the assistant checks and shows while the user is still typing, against P9 ("show only after a pause"). 0 is
not the default and no UI can set it, but the meaning (0 = disabled vs check immediately) should be decided before a test
pins it.

**Records**: `docs/specs/test-matrix-pnb.md` (10 batch-2 rows), `docs/specs/regression-index.md` (E38, E43, E55).
