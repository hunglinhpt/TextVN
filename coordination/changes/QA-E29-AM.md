# QA-PNB lô sau — E29 phần ÂM (khoảng trắng kép / sau dấu câu qua FFI)

Test âm mới trong `ffi/src/lib.rs`:
- `e29_am_plan_issues_bo_raw_hong_khong_panic`: kind lạ (999), span vượt câu, start>end,
  auto_fixable=false ở mode tự động, câu rỗng — tất cả bị bỏ êm, không panic, không issue rác.
- `e29_am_double_space_auto_fixable_moi_vao_plan`: DOUBLE_SPACE auto_fixable=false không vào plan
  tự động; auto_fixable=true + suggest rỗng vẫn vào plan đúng (kind quyết định Fix::Delete).

Kết quả: `cargo test -p textvn-ffi --lib e29` 3/3 xanh; clippy 0 warning; fmt clean.

## EN

Negative E29 tests added in `ffi/src/lib.rs`:
- `e29_am_plan_issues_bo_raw_hong_khong_panic`: invalid raw events (unknown kind 999, span past sentence, start>end, auto_fixable=false in auto mode, empty sentence) are dropped silently — no panic, no junk issues.
- `e29_am_double_space_auto_fixable_moi_vao_plan`: DOUBLE_SPACE with auto_fixable=false never enters the auto plan; two auto-fixable issues produce a 2-fix plan.
- `e29_am_end_bang_len_hop_le_con_end_len1_bi_bo`: boundary — end == char count of the sentence is valid (issue produced), end == len+1 is dropped.

Docs synced: `docs/specs/test-matrix-pnb.md` (E29 row marked negative ✓ covered) and `docs/specs/regression-index.md` (3 new test entries).
