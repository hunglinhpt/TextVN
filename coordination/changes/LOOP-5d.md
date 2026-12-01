# LOOP-5d — 0 cấp phát lớp `textvn-session` trên đường phím / Zero keystroke allocations in `textvn-session`

> antigravity-gemini-37c7c6bc (tiếp quản G25 từ `claude-opus-7e41b2d9`) · 2026-12-01 · Dep: LOOP-5c · P0-8 §7. Hành vi KHÔNG đổi: `event_into` và `plan_key_into` khớp 100% đường cũ trên mọi `ComposePolicy`, biên `max_len`, `can_delete`, và emoji ngoài BMP.

## VI

**Vì sao.** Sau LOOP-5/5b/5c, engine (`core/`) đã đạt 0 cấp phát heap ở trạng thái ổn định, nhưng lớp `textvn-session` vẫn còn **266 (Linux) / 277 (TSF)** cấp phát cho mỗi 60 phím (nhấn + nhả) ở trạng thái ổn định:
1. `Session::event` tạo `Commands::new()` (`Vec<SessionCommand>` mới mỗi sự kiện — ~82 cấp phát).
2. `Composer::key` dựng `String` mới cho mọi `SetPreedit` / `Commit` (~60 cấp phát).
3. `plan_key_with` và `text_after` cấp phát `Vec<char>` mới cho từng phím (~67 + 49 cấp phát).
4. `ghost_now()` gọi `peek_completion()` cấp phát `Option<String>`, `EngineHost::set_surrounding` luôn `to_owned()`, và `SessionEvent::Surrounding` trong `DocModel` cấp phát chuỗi nền không cần thiết.

**Đã sửa:**
- [`session/src/lib.rs`](../../session/src/lib.rs): thêm `Commands::string_pool` (tối đa `POOL_MAX_STRINGS = 8` chuỗi, `capacity <= POOL_MAX_CAP = 1024`), `Commands::clear()`, các helper `push_commit_chars` / `push_commit_str` / `push_preedit_chars` (1 vòng vừa push vừa đếm UTF-16) / `push_preedit_hide` / `push_preedit_str` / `push_ghost_str` (mọi lệnh vẫn đi qua `Commands::push` nên giữ đủ bất biến `debug_assert` R2-165/R2-167/P0-6 §3). Thêm `Session::event_into(&mut self, event, &mut Commands)` và `Session::poll_idle_into(...)`; `Session::event` / `poll_idle` uỷ quyền cho phiên bản `_into` (G22 một nguồn). Bỏ `(*before).to_owned()` trong nhánh `DocModel`.
- [`session/src/compose.rs`](../../session/src/compose.rs): thêm `PlanMeta` (`Copy`) + `plan_key_into(..., &mut Vec<char>)` + `Composer::scratch` + `Composer::key_meta` (dùng `std::mem::swap(&mut self.current, &mut self.scratch)` và đẩy thẳng vào pool chuỗi của `Commands`). `plan_key_with` và `Composer::key` uỷ quyền (G22); `Composer::end` tái dùng `push_commit_chars` / `push_preedit_hide`.
- [`session/src/ghost.rs`](../../session/src/ghost.rs): thêm `ghost_str(peek, gates) -> Option<&str>` (0 cấp phát); `ghost_text` uỷ quyền.
- [`session/src/pipeline.rs`](../../session/src/pipeline.rs) & [`session/src/imk_host.rs`](../../session/src/imk_host.rs): `EngineHost::key_down` / `compose_key_up` chuyển sang `composer.key_meta`; `push_ghost` mượn thẳng slice từ `engine.peek_completion_with` đưa vào `out.push_ghost_str`; `set_surrounding` tái dùng buffer `String` có sẵn; `imk_key_down` / `imk_key_up` gọi `engine.recycle` đầy đủ và `ImkHost` dùng helper của `Commands`.
- Nối adapter & C ABI:
  - [`ffi/src/session_abi.rs`](../../ffi/src/session_abi.rs): `ime_session` giữ `cmds_buf: Commands`, gọi `session.event_into` / `poll_idle_into` rồi `cmds_buf.clear()`.
  - [`adapters/windows-tsf/src/{drive.rs,edit_session.rs,key_event.rs}`](../../adapters/windows-tsf/src/drive.rs): `Drive` giữ `cmds: Commands` tái dùng qua `event_into` trên đường phím nóng, `observe_key_down`, `session_note_toggle_chord`, `drive_feed_surrounding`, và `reset_engine`.
- Gate kiểm thử [`session/tests/loop5d_alloc.rs`](../../session/tests/loop5d_alloc.rs): `loop5d_linux_and_tsf_steady_zero_allocs`, `loop5d_event_into_parity_and_pool_bounds`, `loop5d_plan_key_into_parity`.

**Số đo (60 phím Telex câu mẫu, nhấn + nhả, trạng thái ổn định):**
- Trước (`event()` gốc): Linux **266**, TSF **277**.
- Sau (`event()` giữ tương thích): Linux **150**, TSF **139** (giảm cấp phát trung gian nội bộ).
- Sau (`event_into()` tái dùng `Commands` + pool): Linux **0**, TSF **0** (và VNI + `DocModel` + chữ mờ ổn định = **0**).

**Ghi chú nối tiếp (`LOOP-5e`):** Ở biên C ABI (`ffi/src/session_abi.rs`), `ime_session_event_impl` hiện vẫn thực hiện `let before = s.session.clone()` trước mỗi sự kiện để đảm bảo hoàn nguyên nguyên vẹn khi tràn bộ đệm (`IME_ERR_BUFFER`) hoặc panic theo P0-6 §4. Việc bỏ `Session::clone()` trên đường thường (chỉ giữ ảnh chụp tối giản hoặc kiểm sức chứa trước khi áp) để `ime_session_event` phía C/Linux/macOS cũng đạt 0 cấp phát được tách riêng sang lát `LOOP-5e`.

## EN

**Why.** After LOOP-5/5b/5c, `core/` reached 0 steady-state heap allocations, while `textvn-session` still incurred **266 (Linux) / 277 (TSF)** allocations per 60 keys (down + up) in steady state:
1. `Session::event` allocated a fresh `Commands::new()` (`Vec<SessionCommand>` per event — ~82 allocations).
2. `Composer::key` allocated fresh `String`s for every `SetPreedit` / `Commit` (~60 allocations).
3. `plan_key_with` and `text_after` allocated fresh `Vec<char>` buffers (~67 + 49 allocations).
4. `ghost_now()` called allocating `peek_completion()`, `EngineHost::set_surrounding` always called `to_owned()`, and `SessionEvent::Surrounding` owned a temporary string for `DocModel`.

**Fixed:**
- [`session/src/lib.rs`](../../session/src/lib.rs): added `Commands::string_pool` (capped at `POOL_MAX_STRINGS = 8`, `capacity <= POOL_MAX_CAP = 1024`), `Commands::clear()`, and pooled push helpers `push_commit_chars` / `push_commit_str` / `push_preedit_chars` (single pass UTF-8 push + UTF-16 cursor count) / `push_preedit_hide` / `push_preedit_str` / `push_ghost_str` (all routing through `Commands::push` to preserve P0-6 §3 `debug_assert` invariants). Added `Session::event_into(&mut self, event, &mut Commands)` and `Session::poll_idle_into(...)`; `Session::event` and `poll_idle` delegate cleanly (G22 single source). Eliminated `(*before).to_owned()` in the `DocModel` path.
- [`session/src/compose.rs`](../../session/src/compose.rs): added `PlanMeta` (`Copy`), `plan_key_into(..., &mut Vec<char>)`, `Composer::scratch`, and `Composer::key_meta` (swapping `self.current` with `self.scratch` and writing directly into `Commands`'s string pool). `plan_key_with` and `Composer::key` delegate cleanly (G22); `Composer::end` uses `push_commit_chars` / `push_preedit_hide`.
- [`session/src/ghost.rs`](../../session/src/ghost.rs): added zero-alloc `ghost_str(peek, gates) -> Option<&str>`; `ghost_text` delegates.
- [`session/src/pipeline.rs`](../../session/src/pipeline.rs) & [`session/src/imk_host.rs`](../../session/src/imk_host.rs): `EngineHost::key_down` / `compose_key_up` use `composer.key_meta`; `push_ghost` borrows directly from `engine.peek_completion_with` into `out.push_ghost_str`; `set_surrounding` reuses its existing `String` allocation; `imk_key_down` / `imk_key_up` recycle engine `Outcome`s and `ImkHost` uses `Commands` helpers.
- Adapter & C ABI wiring:
  - [`ffi/src/session_abi.rs`](../../ffi/src/session_abi.rs): `ime_session` holds reusable `cmds_buf: Commands`, calling `session.event_into` / `poll_idle_into` followed by `cmds_buf.clear()`.
  - [`adapters/windows-tsf/src/{drive.rs,edit_session.rs,key_event.rs}`](../../adapters/windows-tsf/src/drive.rs): `Drive` holds reusable `cmds: Commands` via `event_into` across hot keystrokes, `observe_key_down`, `session_note_toggle_chord`, `drive_feed_surrounding`, and `reset_engine`.
- Test gates in [`session/tests/loop5d_alloc.rs`](../../session/tests/loop5d_alloc.rs): `loop5d_linux_and_tsf_steady_zero_allocs`, `loop5d_event_into_parity_and_pool_bounds`, `loop5d_plan_key_into_parity`.

**Measurements (60-key Telex sentence, down + up, steady state):**
- Before (original `event()`): Linux **266**, TSF **277**.
- After (backwards-compatible `event()`): Linux **150**, TSF **139** (internal allocations eliminated).
- After (`event_into()` with reused `Commands` + string pool): Linux **0**, TSF **0** (including VNI + `DocModel` + ghost completion steady state = **0**).

**Follow-up note (`LOOP-5e`):** At the C ABI boundary (`ffi/src/session_abi.rs`), `ime_session_event_impl` still performs `let before = s.session.clone()` before every event to satisfy the P0-6 §4 rollback guarantee on `IME_ERR_BUFFER` or panic. Eliminating `Session::clone()` on normal events (so C/Linux/macOS also achieve 0 C-ABI heap allocations per keystroke) is deferred to follow-up task `LOOP-5e`.
