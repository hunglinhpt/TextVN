# QA-PNB lô sau — E29 phần ÂM (khoảng trắng kép / sau dấu câu qua FFI)

Test âm mới trong `ffi/src/lib.rs`:
- `e29_am_plan_issues_bo_raw_hong_khong_panic`: kind lạ (999), span vượt câu, start>end,
  auto_fixable=false ở mode tự động, câu rỗng — tất cả bị bỏ êm, không panic, không issue rác.
- `e29_am_double_space_auto_fixable_moi_vao_plan`: DOUBLE_SPACE auto_fixable=false không vào plan
  tự động; auto_fixable=true + suggest rỗng vẫn vào plan đúng (kind quyết định Fix::Delete).

Kết quả: `cargo test -p textvn-ffi --lib e29` 2/2 xanh; clippy 0 warning; fmt clean.
