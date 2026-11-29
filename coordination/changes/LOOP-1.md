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
- **Phần 2a — `Session::poll_idle(budget_us, now_ms)`**: `Session` có hàng đợi `SlowJob` (việc đầu tiên:
  `AssistIdleCheck` = kiểm câu lúc dừng gõ, chi phí khai báo `ASSIST_CHECK_COST_US` = 10 ms theo perf spec trợ lý).
  Mọi đầu vào (KeyDown, FocusIn/Out, CaretMoved, Surrounding, Reset, AssistAction) gọi `bump()`. Adapter **opt-in**
  bằng `set_idle_poll(true)`: `Timer{TIMER_IDLE}` chỉ xếp việc, adapter gọi `poll_idle` lúc rảnh; mặc định `false` ⇒
  `Timer` chạy ngay như trước (TSF/IMK/IBus/Fcitx5 và shadow không đổi). Adapter Wayland (WL-1) là nơi dùng thật
  (`run_idle` sau mỗi vòng sự kiện). Test `session/tests/idle_poll.rs` (5): mặc định = cũ; bật ⇒ cùng kết quả nhưng chỉ ở
  `poll_idle`; gõ/caret/focus huỷ; ngân sách nhỏ ⇒ hoãn; tắt ⇒ xoá việc chờ. Đột biến (bỏ `bump`, bỏ nhánh xếp việc) ⇒
  đỏ.
- **Phần 2b — C ABI**: `ime_session_set_idle_poll(s, on)` + `ime_session_poll_idle(s, budget_us, now_ms, out, pending)`
  (cùng khuôn `ime_session_event`: lệnh vào `ime_session_out_v1`, hoàn nguyên khi tràn/panic, `catch_unwind`); header 2
  bản + `cli verify` (77 export). Test `loop1_abi_poll_idle_xep_huy_chay`. Adapter C/Swift gọi poll khi session thay mã cũ
  (SF-10 cutover) — hiện chúng chạy session ở chế độ bóng với mặc định tắt. Giới hạn: ABI session và adapter Wayland chưa
  nạp cài đặt Trợ lý (chưa có UI trên Wayland) ⇒ kiểm câu đường chậm hiện là no-op rẻ ở hai nơi đó.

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
- **Part 2a — `Session::poll_idle(budget_us, now_ms)`**: `Session` holds a `SlowJob` queue (first job:
  `AssistIdleCheck` = the stop-typing sentence check, declared cost `ASSIST_CHECK_COST_US` = 10 ms per the assistant perf
  spec). Every input (KeyDown, FocusIn/Out, CaretMoved, Surrounding, Reset, AssistAction) calls `bump()`. Adapters **opt
  in** with `set_idle_poll(true)`: `Timer{TIMER_IDLE}` only queues the job and the adapter calls `poll_idle` when idle; the
  default `false` ⇒ `Timer` runs it inline as before (TSF/IMK/IBus/Fcitx5 and the shadows are unchanged). The Wayland
  adapter (WL-1) uses it for real (`run_idle` after each event round). Tests `session/tests/idle_poll.rs` (5): default =
  old; on ⇒ the same result but only from `poll_idle`; typing/caret/focus cancel; small budget ⇒ deferred; off ⇒ waiting
  job cleared. Mutations (drop `bump`, drop the queueing branch) ⇒ red.
- **Part 2b — C ABI**: `ime_session_set_idle_poll(s, on)` + `ime_session_poll_idle(s, budget_us, now_ms, out, pending)`
  (same shape as `ime_session_event`: commands into `ime_session_out_v1`, rollback on overflow/panic, `catch_unwind`); both
  header copies + `cli verify` (77 exports). Test `loop1_abi_poll_idle_xep_huy_chay`. C/Swift adapters call poll once the
  session replaces the old code (SF-10 cutover) — today they run the session as a shadow with the default off. Limit: the
  session ABI and the Wayland adapter do not load the Assistant settings yet (no Wayland UI) ⇒ the slow-path check is a
  cheap no-op in those two places.
