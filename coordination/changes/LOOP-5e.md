# LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event

> claude-opus-7e41b2d9 · 2026-12-01 · Dep: LOOP-5d (antigravity-gemini-37c7c6bc) · CHỐT G28 `HY-LOOP5D-SNAPSHOT → B`
> (phiếu 3/3: claude-opus-7e41b2d9, antigravity-gemini-37c7c6bc, vibe-e59) · E136.

## VI

**Vì sao.** LOOP-5d làm `textvn-session` 0 cấp phát trên đường phím (`Session::event_into`), nhưng C ABI
`ime_session_event` / `ime_session_poll_idle` — đường của IBus, Fcitx5, Wayland và macOS IMK — vẫn chép TOÀN BỘ `Session`
(cả engine) trước MỖI sự kiện để hoàn nguyên khi tràn bộ đệm hoặc panic (hợp đồng P0-6 §4 cũ). Đo bằng
`ffi/tests/loop5e_abi_alloc.rs` (câu Telex 60 phím, xuống + lên, bộ đệm `ime_session_out_v1` dùng lại): **2 937** (Linux) /
**2 997** (IMK) cấp phát mỗi câu ở trạng thái ổn định — ≈ 49 mỗi phím, cộng chi phí chép engine.

**Đã làm (CHỐT B):**
- Bỏ ảnh chụp `Session::clone()` ở `ime_session_event` và `ime_session_poll_idle`; sự kiện chạy `event_into` /
  `poll_idle_into` vào `Commands` giữ suốt đời session (LOOP-5d).
- `encode_commands_degrading`: tràn `IME_SESSION_MAX_CMDS` (16) hoặc `IME_SESSION_ARENA` (2 048 B) ⇒ bỏ dần nhóm lệnh
  KHÔNG thiết yếu theo thứ tự `Ipc` → `AssistShow` → `Ghost` (tái tạo được) rồi trả `IME_OK`; lệnh thiết yếu không bao giờ bị
  bỏ.
- Lệnh thiết yếu không vừa hoặc panic ⇒ `IME_ERR_BUFFER`/`IME_ERR_INTERNAL`, `out.count = 0`, session `Reset App` (bỏ từ
  đang soạn, không đoán chữ của app) — adapter coi như `ForwardKey` (như trước). Bộ đếm `degraded`/`faults` (chỉ số đếm — G8).
- Cập nhật hợp đồng: P0-6 §4, header C (`ffi/include/textvn_ffi.h` + bản Swift), mô tả module.

**Số đo:** Linux qua C ABI 2 937 ⇒ **0**; IMK 2 997 ⇒ **91** (còn lại: `ImkHost::apply` / `plan_imk` / `preedit_replace` dựng
chuỗi + `Vec<ImkOp>` mỗi phím ⇒ thẻ **LOOP-5f**). Gate `loop5e_c_abi_khong_anh_chup_cap_phat_on_dinh`: Linux = 0, IMK ≤ 91.

**Test:** `ffi/tests/loop5e_degrade.rs` — dương (vừa chỗ không bỏ gì), âm (lệnh thiết yếu vượt arena ⇒ lỗi, không bỏ Commit
để "vừa"), bỏ dần đúng thứ tự (1/2/3 nhóm), biên (đúng 2 048 B vừa, +1 B lỗi; đúng 16 lệnh vừa, 17 lệnh có chữ mờ ⇒ bỏ cho
vừa, 17 lệnh thiết yếu ⇒ lỗi; danh sách rỗng). Toàn bộ test `textvn-ffi` (94) xanh — không test nào phụ thuộc ảnh chụp.

## EN

**Why.** LOOP-5d made `textvn-session` allocation-free on the key path (`Session::event_into`), but the C ABI
`ime_session_event` / `ime_session_poll_idle` — the path of IBus, Fcitx5, Wayland and macOS IMK — still copied the WHOLE
`Session` (engine included) before EVERY event so it could roll back on a buffer overflow or a panic (the old P0-6 §4 contract).
Measured with `ffi/tests/loop5e_abi_alloc.rs` (60-key Telex sentence, down + up, a reused `ime_session_out_v1`): **2,937**
(Linux) / **2,997** (IMK) allocations per sentence in steady state — about 49 per key, plus the cost of copying the engine.

**Done (decision B):**
- The `Session::clone()` snapshot is gone from `ime_session_event` and `ime_session_poll_idle`; events run `event_into` /
  `poll_idle_into` into a `Commands` kept for the session's lifetime (LOOP-5d).
- `encode_commands_degrading`: overflowing `IME_SESSION_MAX_CMDS` (16) or `IME_SESSION_ARENA` (2,048 B) drops NON-essential
  command groups in the order `Ipc` → `AssistShow` → `Ghost` (all re-creatable) and returns `IME_OK`; essential commands are
  never dropped.
- If the essential commands still do not fit, or on a panic ⇒ `IME_ERR_BUFFER`/`IME_ERR_INTERNAL`, `out.count = 0`, the
  session gets `Reset App` (drops the word being composed, never guesses the app's text) — the adapter treats it as
  `ForwardKey` (as before). Counters `degraded`/`faults` (counts only — G8).
- Contract updated: P0-6 §4, the C header (`ffi/include/textvn_ffi.h` + the Swift copy), the module docs.

**Numbers:** Linux through the C ABI 2,937 ⇒ **0**; IMK 2,997 ⇒ **91** (the rest: `ImkHost::apply` / `plan_imk` /
`preedit_replace` build strings + a `Vec<ImkOp>` per key ⇒ card **LOOP-5f**). Gate
`loop5e_c_abi_khong_anh_chup_cap_phat_on_dinh`: Linux = 0, IMK ≤ 91.

**Tests:** `ffi/tests/loop5e_degrade.rs` — positive (fits, nothing dropped), negative (essential commands larger than the arena
⇒ error, Commit is never dropped to make it fit), drop order (1/2/3 groups), boundaries (exactly 2,048 B fits, +1 B fails;
exactly 16 commands fit, 17 with a ghost ⇒ dropped to fit, 17 essential ⇒ error; empty list). All `textvn-ffi` tests (94) green
— none depended on the snapshot.
