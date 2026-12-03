# BIZ-4 — Bảng xu hướng KPI chỉ hiện bản khác biệt vượt trội / KPI trend shows only releases with an outstanding difference

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-03 · Yêu cầu chủ repo / Owner request (2026-12-03)

## VI

**Yêu cầu**: "Quality KPI trend không liệt kê hết mọi version — chỉ show các version có mức độ khác biệt vượt trội; version
không thay đổi nhiều thì không cần show."

**Sửa (`xtask/src/quality_trend.rs`)**: `cargo xtask quality-trend` mặc định chọn cột:
- luôn giữ bản đầu và bản mới nhất;
- giữ bản đổi corpus đánh giá (`eval_hash` — baseline Dream RSI mới; thiếu nó bản sau chỉ còn ô `n/a`);
- giữ bản khác cột hiện liền trước: hàng % chênh ≥ 1 điểm (`SIG_PCT_POINTS`), hàng đếm (nhiễu, accepts) ≥ 10%
  (`SIG_COUNT_REL`), hàng bất biến (FP, nợ hồi quy, rò rỉ eval) đổi bất kỳ, KPI xuất hiện/mất;
- hàng "mã lỗi đã sửa" không tính (tăng đều mỗi bản).

Mũi tên so với cột HIỆN liền trước; dòng ghi chú VI/EN liệt kê bản bị ẩn; `--all` in đủ như BIZ-3. **Gate không đổi**:
`⚠` và exit ≠ 0 vẫn so bản mới nhất với bản liền trước THẬT (kể cả khi bản đó bị ẩn). Số liệu thật: 9 bản → 5 cột
(0.2.96, 0.2.97, 0.2.98, 0.2.103, 0.2.104), ẩn 0.2.99–0.2.102.

**Kiểm (P/N/B)**: `biz_4_duong_ban_khac_biet_vuot_troi_duoc_hien` (+1 điểm, đổi corpus, FP 0→1),
`biz_4_am_ban_khong_doi_dang_ke_bi_an_va_gate_khong_doi` (chỉ mã lỗi tăng ⇒ ẩn; `--all` đủ; gate vẫn đỏ khi bản liền trước
bị ẩn), `biz_4_bien_dung_nguong` (+0,9/+1,0 điểm; +9,75 %/+10 %; ≤ 2 bản). 13 test BIZ-3 cũ giữ nguyên.
**Tài liệu**: `release-process.md` B4d. README/CHANGELOG dùng bảng mới ở bản phát hành kế tiếp (R3 — người giữ rm-lock).

## EN

**Request**: "The quality KPI trend should not list every version — show only versions with an outstanding difference;
versions without much change need not be shown."

**Fix (`xtask/src/quality_trend.rs`)**: by default `cargo xtask quality-trend` picks columns as follows.
- It always keeps the first and the newest release.
- It keeps every release that changed the eval corpus (`eval_hash`). That release is a new Dream RSI baseline; without it,
  the next release would show only `n/a` cells.
- It keeps every release that differs from the previous shown column in any of these ways:
  - a percent row moved by ≥ 1 point (`SIG_PCT_POINTS`);
  - a count row (noise, accepts) moved by ≥ 10% (`SIG_COUNT_REL`);
  - an invariant row (FP, regression debt, eval leaks) changed at all;
  - a KPI appeared or disappeared.
- The "fixed error codes" row does not count, because it grows every release.

Arrows compare with the previous SHOWN column, and a VI/EN note lists the hidden releases. `--all` prints every release, as
in BIZ-3.

**The gate is unchanged**: `⚠` and the non-zero exit still compare the newest release with the REAL previous one, even when
that one is hidden. On real data, 9 releases become 5 columns (0.2.96, 0.2.97, 0.2.98, 0.2.103, 0.2.104); 0.2.99–0.2.102
are hidden.

**Testing (P/N/B)**:
- `biz_4_duong_ban_khac_biet_vuot_troi_duoc_hien`: +1 point, a corpus change, FP 0→1.
- `biz_4_am_ban_khong_doi_dang_ke_bi_an_va_gate_khong_doi`:
  - only the code count grows ⇒ hidden;
  - `--all` shows everything;
  - the gate still fails when the previous release is hidden.
- `biz_4_bien_dung_nguong`: +0.9/+1.0 points; +9.75%/+10%; ≤ 2 releases.

The 13 existing BIZ-3 tests are unchanged.

**Docs**: `release-process.md` B4d. README/CHANGELOG get the new table in the next release (R3 — rm-lock holder).
