# LOOP-1 phần 1 — hàng đợi đường chậm của session (P0-8 §7) · Part 1 — the session's slow-path queue

> Task `LOOP-1` (cỡ L, Dep: SF-3) · agent `claude-opus-7e41b2d9` · phần 2 (móc `Session::poll_idle` + C ABI
> `ime_session_poll_idle` + adapter gọi lúc rảnh) làm sau SF-10 mục 2b (đã thoả thuận với `claude-opus-c4c5a567`).

## VI

- **`session/src/idle.rs` (mới)** — `IdleQueue<J: IdleJob>`: "hai tốc độ" của P0-8 §7. Đường nhanh là
  `Session::event`; việc tốn kém (kiểm câu trợ lý, chấm lại ứng viên, hợp nhất hồ sơ) xếp vào hàng đợi và chỉ chạy
  khi adapter gọi poll với ngân sách µs.
- **Luật** (session không I/O, không thread, không đồng hồ):
  - mỗi đầu vào mới gọi `bump()` ⇒ `Generation` +1 và huỷ ngay mọi việc `Lifetime::UntilInput` (kết quả cũ
    không bao giờ áp lên văn bản đã đổi); hàng đợi rỗng ⇒ O(1), đường nhanh không chậm thêm;
  - ngân sách tính theo **chi phí khai báo** `IdleJob::cost_us()` (tất định — gate sẽ đo chi phí thật ≤ khai báo);
  - FIFO; trùng `key()` ⇒ thay việc cũ tại chỗ; trần `IDLE_QUEUE_CAP = 16` (đầy ⇒ từ chối, có đếm);
  - việc vượt ngân sách còn lại được HOÃN (không bỏ, không nhảy cóc); `poll` truyền thế hệ hiện tại cho việc.
- **Test** `session/tests/idle.rs` (6): huỷ theo thế hệ / giữ việc bền vững, ngân sách + hoãn giữ FIFO, gộp
  khoá, trần, thế hệ truyền vào việc + `clear`, tất định. Đột biến (bump không huỷ, bỏ kiểm ngân sách, không
  gộp khoá) ⇒ đỏ.
- Chưa đổi hành vi nào: module chưa được `Session` dùng (phần 2).

## EN

- **`session/src/idle.rs` (new)** — `IdleQueue<J: IdleJob>`: the "two speeds" of P0-8 §7. The fast path is
  `Session::event`; expensive work (assistant sentence check, candidate re-scoring, profile consolidation) is queued and
  runs only when the adapter polls with a µs budget.
- **Rules** (the session has no I/O, no threads, no clock):
  - every new input calls `bump()` ⇒ `Generation` +1 and every `Lifetime::UntilInput` job is cancelled at once (a stale
    result is never applied to changed text); an empty queue ⇒ O(1), the fast path does not get slower;
  - the budget counts **declared cost** `IdleJob::cost_us()` (deterministic — a gate will check real cost ≤ declared);
  - FIFO; the same `key()` ⇒ replaces the waiting job in place; cap `IDLE_QUEUE_CAP = 16` (full ⇒ rejected, counted);
  - a job over the remaining budget is DEFERRED (not dropped, no skipping ahead); `poll` passes the current generation.
- **Tests** `session/tests/idle.rs` (6): generation cancel / persistent jobs kept, budget + deferral keeps FIFO, key
  merge, cap, generation passed to the job + `clear`, determinism. Mutations (bump does not cancel, budget check
  removed, no key merge) ⇒ red.
- No behaviour change yet: `Session` does not use the module until part 2.
