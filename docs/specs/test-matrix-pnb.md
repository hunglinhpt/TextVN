# QA-PNB — bảng theo dõi test dương / âm / biên (P0-7 thẻ QA-PNB)

> Yêu cầu chủ repo 2026-12-01: mọi nghiệp vụ + mọi mã lỗi đã sửa có test **dương** (làm đúng), **âm** (không làm khi không
> được phép: ô mật khẩu, tắt tính năng, chord, dữ liệu hỏng, fail-open) và **biên** (đúng ngưỡng ±1). Test mới đỏ = lỗi thật ⇒
> mã lỗi mới (G3), không nới test. Mã chỉ-quy-trình (`process:` — môi trường dev, API `windows` 0.61, công cụ phát hành) được
> chặn bởi preflight/CI, không áp P/N/B đơn vị.

| Lô | Mã / nghiệp vụ | Dương | Âm | Biên | Test | Trạng thái |
|---|---|---|---|---|---|---|
| 0 | E129 đồng hồ sự kiện session TSF | ✓ | ✓ | ✓ nhảy / tăng thật | `adapters/windows-tsf/tests/sf23b_session_only.rs` | xong (v0.2.102) |
| 0 | E130 drain hồ sơ học TSF | ✓ | ✓ tắt học, ô mật khẩu | ✓ nhịp 20 phím, drain lặp | `adapters/windows-tsf/src/drive.rs` | xong (v0.2.102) |
| 0 | E131 Ctrl+Shift / Ctrl tap TSF | ✓ | ✓ chord, Alt, preserved key | ✓ 249/250 ms, 400/401 ms | `adapters/windows-tsf/src/drive.rs` | xong (v0.2.102) |
| 0 | Tiện ích Linux (config/state/selection) | ✓ | ✓ hỏng / sai kiểu | ✓ 256 KiB ±1, trần selection, emoji | `adapters/linux-common/tests/test_compose.c` | xong (v0.2.102) |
| 0 | Lập kế hoạch sửa câu (E26, Q-2, Q-5, L3, R2-131) | ✓ | ✓ chỉ-gợi-ý, gợi ý rỗng / điều khiển | ✓ câu rỗng, lỗi cuối, span vượt | `session/tests/plan_fix_pnb.rs` | xong (SF-23b-2) |
| 1 | E11 + **E133** debounce phím chuyển (session + khay + TSF) | ✓ | ✓ trong cửa sổ | ✓ W−1 / W ms, u64, đồng hồ lùi, 8 luồng | `session/tests/toggle_debounce_pnb.rs` | xong |
| 1 | E28 VIQR khoá dấu sau undo | ✓ | ✓ marker khác | ✓ lặp 1..4 lần | `core/src/method/viqr.rs::freeze_marker_lap` | đủ sẵn |
| 1 | E29 khoảng trắng kép / sau dấu câu | ✓ | ✓ raw hỏng bị bỏ êm (kind lạ, span vượt, start>end, auto_fixable=false, end=len+1); biên end==len hợp lệ | ✓ span phủ cả dãy | `ffi/src/lib.rs` (`e29_am_plan_issues_bo_raw_hong_khong_panic`, `e29_am_double_space_auto_fixable_moi_vao_plan`, `e29_am_end_bang_len_hop_le_con_end_len1_bi_bo`) | đủ (âm ✓ + dương ✓) |
| 1 | E30 sửa tiếp sau re-check | ✓ | ✓ buffer lệch | — | `adapters/windows-tsf/src/edit_session.rs` | đủ sẵn |
| 1 | E24/E25 Fcitx5 xoá/khớp surrounding | ✓ | ✓ | ✓ | `adapters/linux-fcitx5/tests/*.cpp` | đủ sẵn (CI Linux) |
| 1 | E1–E10, E12–E22, E27 | — | — | — | `process:` / `gate:` (preflight, CI, công cụ phát hành) | không áp P/N/B đơn vị |
