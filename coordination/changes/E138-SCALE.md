# E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-02 · Mã lỗi / Error code: **E138** · Hội ý / Consult: HY-E138-A1000 ([CHỐT] A, 2/3)

## VI

**Vấn đề**: `assist/tests/abnormal_1000.rs` (`a1000_tat_ca_case_qua_4_rao_chan`) có trần cả suite 60 s (debug). Trên máy dev
dùng chung (nhiều agent cùng build, `-j 2`, RAM thấp) suite vượt 60 s dù không hồi quy ⇒ `cargo xtask preflight` đỏ giả;
CI luôn xanh.

**Sửa (phương án A đã chốt)**: CI giữ trần gốc. Trần suite nhân hệ số `TEXTVN_TEST_TIME_SCALE` (chỉ nhận 1..=10; thiếu /
sai / ngoài khoảng ⇒ 1). `cargo xtask preflight` tự đặt `TEXTVN_TEST_TIME_SCALE=2` cho các bước khi KHÔNG có biến `CI`
(CI=0/false coi như không phải CI) và người dùng chưa tự đặt.

**Kiểm (P/N/B)**: `e138_time_scale_duong_am_bien` (2 ⇒ 2; thiếu/rác/0/âm/thập phân ⇒ 1; 1 và 10 nhận, 11 ⇒ 1),
`e138_preflight_noi_tran_thoi_gian_chi_khi_khong_ci`. **Tài liệu**: E138 trong `project-common-errors.md` +
`regression-index.md` (mã đã cấp trên board nhưng trước đây chưa ghi vào sổ — G3).

## EN

**Problem**: `assist/tests/abnormal_1000.rs` (`a1000_tat_ca_case_qua_4_rao_chan`) caps the whole suite at 60 s in debug
builds. On the shared dev machine (several agents building at once, `-j 2`, low RAM) the suite goes over 60 s without any
regression, so `cargo xtask preflight` fails falsely. CI is always green.

**Fix (option A, as decided)**:
- CI keeps the original cap.
- The suite cap is multiplied by `TEXTVN_TEST_TIME_SCALE`. Only 1..=10 is accepted; a missing, malformed or out-of-range
  value gives 1.
- `cargo xtask preflight` sets `TEXTVN_TEST_TIME_SCALE=2` for its steps when there is NO `CI` variable (CI=0/false counts as
  not CI) and the user has not set it.

**Testing (P/N/B)**:
- `e138_time_scale_duong_am_bien`:
  - 2 gives 2;
  - missing, garbage, 0, negative or decimal values give 1;
  - 1 and 10 are accepted, 11 gives 1.
- `e138_preflight_noi_tran_thoi_gian_chi_khi_khong_ci`.

**Docs**: E138 in `project-common-errors.md` + `regression-index.md`. The code had been allocated on the board but was never
recorded in the error log (G3).
