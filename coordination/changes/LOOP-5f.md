# LOOP-5f — 0 cấp phát trên đường IMK (macOS) / Zero allocations on the IMK (macOS) path

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-02 · Phụ thuộc / Depends on: LOOP-5e · Mã lỗi / Error code: E136 (phần IMK)

## VI

**Vấn đề**: sau LOOP-5e, đường Linux qua C ABI đã 0 cấp phát/câu, nhưng đường macOS IMK còn **91** cấp phát cho một câu
Telex 60 phím ở trạng thái ổn định. Nguồn (đo bằng `loop5e_noi_cap_phat_imk`): `ImkHost::apply` dựng `String` từ
`Vec<char>` của engine mỗi phím (`insert`, `preedit`) và chép `marked` vào `ImkState`; `plan_imk` trả `Vec<ImkOp>` mới; mỗi
thao tác chép chữ (`to_string`, `clone`, `format!` cho marked + ranh giới); `commit_marked` dùng `mem::take` làm mất dung
lượng bộ đệm `marked`.

**Sửa (một nguồn quyết định, G22)**:
- `session/src/imk.rs`: `plan_imk_ref` là nguồn quyết định DUY NHẤT, chạy trên dữ liệu mượn (`ImkOutcomeRef`,
  `ImkStateRef`) và trả `ImkPlan` cỡ cố định trên ngăn xếp (tối đa `IMK_PLAN_MAX_OPS = 4` thao tác: Retract + Delete +
  Insert + Reset ở B11). `Insert` mang `head` + `tail` (COMMIT khi app còn marked = marked + ranh giới) thay cho `format!`.
  `plan_imk` (bản sở hữu cho C ABI `ime_imk_plan` và test) giờ dựng trên `plan_imk_ref` — không còn logic thứ hai.
- `session/src/imk_host.rs`: bộ đệm `scratch_insert`/`scratch_preedit` dùng lại; mượn tách trường; thay đổi `marked` dồn
  tới cuối kế hoạch (không thao tác nào đọc `marked` giữa chừng — thứ tự lệnh giữ nguyên); `commit_marked` giữ dung lượng.
- `session/src/lib.rs`: `Commands::push_commit_parts(head, tail)` — MỘT `Commit` từ pool (giữ R2-165: tối đa 1 Commit/sự kiện).

**Số đo**: IMK qua C ABI 91 ⇒ **0** cấp phát/câu 60 phím (Linux vẫn 0). Gate `ffi/tests/loop5e_abi_alloc.rs` nay đòi
**= 0** cho cả hai đường.

**Kiểm**: `session/src/imk.rs` thêm 3 test — dương: bản mượn ≡ bản sở hữu trên toàn ma trận 5 chiến lược × 8 outcome × 32
trạng thái (1 280 ca); biên: kế hoạch không vượt 4 thao tác và B11 có marked chạm đúng trần; âm: COMMIT khi app đã tự
commit marked (F9) không chèn lại marked, COMMIT có marked là MỘT lần chèn. `trace-diff` macOS qua session IMK: 58/58 vết
`corpus/traces/mac` khớp byte. `cargo test -p textvn-session -p textvn-ffi` xanh, clippy `-D warnings` sạch.
Dream RSI (G19): không đổi đường chấp nhận gợi ý, không đụng `keys_typed`.

## EN

**Problem**: after LOOP-5e the Linux path through the C ABI made 0 allocations per sentence, but the macOS IMK path still
made **91** allocations for a 60-key Telex sentence at steady state. Sources (measured with `loop5e_noi_cap_phat_imk`):
`ImkHost::apply` built a `String` from the engine's `Vec<char>` on every key (`insert`, `preedit`) and copied `marked`
into `ImkState`; `plan_imk` returned a fresh `Vec<ImkOp>`; every op copied its text (`to_string`, `clone`, `format!` for
marked + boundary); `commit_marked` used `mem::take`, which threw away the `marked` buffer's capacity.

**Fix (one decision source, G22)**:
- `session/src/imk.rs`: `plan_imk_ref` is the ONLY decision source. It works on borrowed data (`ImkOutcomeRef`,
  `ImkStateRef`) and returns a fixed-size, stack-only `ImkPlan` (at most `IMK_PLAN_MAX_OPS = 4` ops: Retract + Delete +
  Insert + Reset for B11). `Insert` carries `head` + `tail` (a COMMIT while the app still has marked text = marked +
  boundary) instead of `format!`. `plan_imk` (the owned version for the `ime_imk_plan` C ABI and tests) is now built on
  `plan_imk_ref`, so there is no second copy of the logic.
- `session/src/imk_host.rs`: reused `scratch_insert`/`scratch_preedit` buffers; split field borrows; the change to
  `marked` is applied after the plan (no op reads `marked` mid-plan, so command order is unchanged); `commit_marked` keeps
  the buffer's capacity.
- `session/src/lib.rs`: `Commands::push_commit_parts(head, tail)` — ONE `Commit` from the pool (keeps R2-165: at most
  one Commit per event).

**Numbers**: IMK through the C ABI 91 ⇒ **0** allocations per 60-key sentence (Linux stays at 0). The
`ffi/tests/loop5e_abi_alloc.rs` gate now requires **= 0** on both paths.

**Testing**: 3 new tests in `session/src/imk.rs`. Positive: the borrowed plan equals the owned plan across the full
matrix of 5 strategies × 8 outcomes × 32 states (1,280 cases). Boundary: a plan never exceeds 4 ops, and B11 with marked
text hits exactly that cap. Negative: a COMMIT after the app already committed the marked text (F9) does not insert the
marked text again, and a COMMIT with marked text is ONE insert. `trace-diff` for macOS through the IMK session: all 58
`corpus/traces/mac` traces match byte for byte. `cargo test -p textvn-session -p textvn-ffi` is green and clippy
`-D warnings` is clean. Dream RSI (G19): no change to the suggestion-accept path, `keys_typed` untouched.
