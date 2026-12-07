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
| 2 | E34 bigram bảng đóng sửa oan cụm hợp lệ | ✓ | ✓ nghĩa sống không báo | — (không có ngưỡng số) | `assist/tests/abnormal.rs::v41_*` | đủ sẵn |
| 2 | E38 hẹn timer dừng gõ (Trợ lý) | ✓ | ✓ Enter/Esc/mũi tên, tắt tiếng Việt, ô mật khẩu | ✓ `idle_ms` 1 / `u32::MAX` / thiếu ⇒ 1000 tới đúng `TimerStart` | `session/tests/assist.rs::r2_154_*` + `session/tests/e38_idle_ms_pnb.rs` | xong (lô 2). **Chủ repo chốt 2026-12-03**: dừng gõ **1 giây** là đúng (không làm phiền; ≥ 2 giây là quá xa); người dùng không có giao diện để đổi nên ca `idle_ms = 0` không xảy ra — giữ nguyên, không sửa |
| 2 | E42 recall dấu thanh không tự chứng minh | ✓ | ✓ FPR câu sạch | ✓ trần 0,5 % | `assist/tests/syllable_spelling.rs` | đủ sẵn |
| 2 | E43 tự học P7 chạy thật | ✓ | ✓ tắt học thì không ghi | ✓ rác bàn phím, peek không tiêu thụ | `core/tests/learning_curve.rs` | đủ sẵn |
| 2 | E45/E46/E49 TSF nhường ô không nhập / hook / X11 | ✓ | ✓ | ✓ ma trận 528 trạng thái | `adapters/windows-tsf/src/compose.rs`, `tests/non_text_focus_gate.rs` | đủ sẵn (Windows) |
| 2 | E47/E50/E60 Backspace / hoàn tác / khôi phục EN | ✓ | ✓ | ✓ ma trận | `core/tests/dual_mode_*.rs`, `core/tests/e50_unikey_restore.rs` | đủ sẵn |
| 2 | E48 hook nhân đôi phím | ✓ | ✓ | ✓ ma trận 140 | `adapters/windows-hook` | đủ sẵn (Windows) |
| 2 | E55 `keys_typed` khi bật Math (G19b) | ✓ | ✓ không nhân đôi; key-up / phím bơm / Ctrl+V / mũi tên / Shift không đếm | ✓ leader bị nuốt = 1 phím; auto-repeat | `core/tests/p11_math_toggle.rs` + `core/tests/e55_math_keys_typed_pnb.rs` | xong (lô 2) |
| 2 | E56/E57 Math boundary / đồng bộ word | ✓ | ✓ lệnh lạ, chia 0, eval hỏng không dính | ✓ | `math/tests/*`, `core/tests/e57_math_sync.rs` | đủ sẵn |
| 2 | E31–E33, E35–E37, E39–E41, E44, E51–E54, E58, E59 | — | — | — | `process:` / `gate:` (gitattributes, preflight, README/UI gate, `-Werror`, fuzz, test `#[ignore]`) | không áp P/N/B đơn vị |
| 3 | E61 Backspace/hoàn tác/`z`/`dd` xa/`-er` (rà soát E60) | ✓ | ✓ | ✓ ma trận vàng | `core/tests/dual_mode_matrix.rs`, `core/tests/e50_unikey_restore.rs` | đủ sẵn |
| 3 | E62/E63 Math nuốt phím + 3 góc nhìn chuyên gia | ✓ | ✓ AltGr/Enter thay, phím đi thẳng | ✓ | `adapters/windows-hook/tests/ime_conflict_1000.rs`, `core/tests/e63_expert_personas_audit.rs` | đủ sẵn |
| 3 | **E75** vần `oo` chỉ khép bằng `ng`/`c` (qua engine thật) | ✓ `ng`×5 dấu, `c`×sắc/nặng, OpenKey#41 | ✓ phụ âm cuối khác, `c`+huyền/hỏi/ngã, `z` không có dấu ⇒ trả phím gốc | ✓ không dấu, 4 chữ `o`, không âm đầu, tắt tự phục hồi = UniKey cổ điển | `core/tests/e75_oo_coda_pnb.rs` (5) | xong; đột biến `oo_coda_ok` luôn đúng ⇒ đỏ |
| 3 | E78 viết hoa sau Enter qua reset toolkit | ✓ | ✓ click chỗ khác, giữa câu, sau dấu câu | ✓ reset kép, đuôi có ký tự điều khiển | `core/tests/r2_171_caps_after_enter_reset.rs` | đủ sẵn |
| 3 | **E79** chữ mờ chờ key-up của đúng phím | ✓ | ✓ key-up phím khác không vẽ/không mất lượt hoãn; phím mới huỷ lượt cũ; đổi ô giữa down/up ⇒ không chữ có nội dung | ✓ hai lượt hoãn chồng nhau, key-up khi không có lượt hoãn | `session/tests/e79_ghost_keyup_pnb.rs` (6) | xong; đột biến điều kiện key-up ⇒ 5/6 đỏ |
| 3 | E80/E81/E82 sandbox AppContainer/LPAC + pipe | ✓ | ✓ | ✓ | `ipc/src/sandbox.rs`, `tray/src/sandbox_e2e.rs` | đủ sẵn (Windows) |
| 3 | E84/E90 dữ liệu âm tiết sạch EN; ngân sách khởi động lạnh | ✓ | ✓ từ EN không vào âm tiết Việt | ✓ ngân sách byte/ms | `core/tests/invariants.rs`, `core/src/post/predict.rs::loop2b_*` | đủ sẵn |
| 3 | E65/E66/E69/E70/E72/E76 CLI đăng ký, chẩn đoán, cửa sổ Trợ giúp | ✓ | ✓ | ✓ | `cli/src/register.rs`, `cli/src/doctor.rs`, `tray/src/settings_dialog.rs` | đủ sẵn |
| 3 | E64, E67, E68, E71, E73, E74, E77, E83, E85–E89 | — | — | — | `process:` / `gate:` / `file:` (CI Linux, `-Werror`, preflight, bit +x) | không áp P/N/B đơn vị |
| 4 | **E100** đổi Việt/Anh khi đang soạn phải chốt trước | ✓ (có sẵn: `pipeline.rs::e100_*`) | ✓ không có chữ soạn ⇒ không chốt; IPC đặt lại đúng chế độ ⇒ no-op, từ vẫn soạn; tắt tiếng Việt thì gõ không soạn gì | ✓ chữ 1 ký tự; đổi hai lần rồi gõ lại (engine sạch) | `session/tests/e100_toggle_pnb.rs` (5) | xong; đột biến bỏ bước chốt ⇒ đỏ, bỏ thoát sớm ⇒ đỏ |
| 4 | E112 kiểm câu lúc dừng gõ bỏ qua dấu phẩy treo | ✓ | ✓ một/hai từ không popup, dấu phẩy không báo | ✓ ngưỡng 3 từ | `session/tests/pipeline.rs::e112_*` | đủ sẵn (đã đọc) |
| 4 | E91, E92, E94, E111, E113, E117, E127, E128 | — | — | — | `process:` / `gate:` | không áp P/N/B đơn vị |
| 4 | E93, E95–E97, E99, E107, E109, E110, E121, E123 | — | — | — | `process:` / `gate:` (xtask hygiene, board, trace-diff, preflight, gen-ui, bench, check-ci-paths) | không áp P/N/B đơn vị |
| 5 | **E103** nhấn-thả riêng Ctrl ≤ 400 ms chốt từ (TSF, Linux; macOS cùng ngưỡng) | ✓ 50/100 ms (có sẵn `pipeline.rs::e103_*`) | ✓ nhấn-thả riêng Alt không chốt | ✓ 399/400 ms chốt, 401/4000 ms không; đồng hồ lùi và `u64::MAX` không panic, hiểu là tap ngắn | `session/tests/ctrl_tap_pnb.rs` (3) | xong |
| 5 | **E119** cặp sửa vào hồ sơ học chỉ khi cụm 2–32 ký tự đã trim | ✓ cặp hợp lệ vào hồ sơ | ✓ dấu cách đầu/cuối/đôi, rỗng, ký tự lạ, trùng (khác hoa/thường), tắt học | ✓ độ dài 1/2/32/33, 4/5 từ, lặp cùng cặp không nhân bản | `core/tests/e119_style_correction_pnb.rs` (4) + `session/tests/assist_action.rs::sf18_*` | xong |
| 5 | E98, E102, E105, E106, E108, E125 | ✓ | ✓ (E105: Ctrl+Shift+Z, Cmd trên Windows, Caps Lock; E125: tắt sau khi hẹn, khoá `*`; E108: hoa/thường, JSON lỏng) | ✓ (E105: cửa sổ 5 s tính cả mép, đồng hồ lùi; E102: fuzz vi sai > 80 000 phép kiểm / ca) | `session/tests/pipeline.rs`, `session/tests/assist.rs`, `session/tests/assist_kill_switch.rs`, `core/tests/loop3_fuzz_audit.rs`, `config/src/lib.rs` | đủ sẵn (đã đọc từng ca, 2026-12-07) |
| 5 | E101, E114–E116, E118, E120, E124, E126, E129–E131 | ✓ | ✓ (E114: XDG tương đối/rỗng ⇒ bỏ qua; E118/E120: D12 không khớp/không đo được ⇒ không sửa; E129–E131: chord Ctrl+Shift+phím khác không chuyển, auto-repeat không nhân đôi, tắt học không lưu, ô mật khẩu không học) | ✓ (E114 thiếu HOME+XDG; E131 debounce, Ctrl-tap; E129 đồng hồ đơn điệu) | `config/tests/e114_config_path.rs`, `session/tests/inline_autofix.rs`, `session/tests/config_single_source.rs`, `adapters/windows-tsf/src/drive.rs`, `adapters/windows-tsf/tests/sf23b_session_only.rs`, `tray/src/style_merge.rs` | đủ sẵn (đọc tên ca + số khẳng định 2026-12-07; E115/E126 chỉ có test C++/Wayland chạy ở CI Linux — chưa đọc từng ca) |
| 5 | **E122** Math template: `CaretLeft` sau phần chốt (TSF, Linux, IMK) | ✓ (có sẵn: `pipeline.rs::e122_*`) | ✓ tắt Math; `\pi`/`\alpha` không phải mẫu; backtick kép thoát | ✓ đúng 3 bước, đúng một lần, có chữ đứng trước, phím thừa sau mẫu, không bao giờ `n = 0` | `session/tests/e122_caret_left_pnb.rs` (4) | xong; đột biến phát `n = 0` ⇒ 4/4 đỏ, đường IMK không phát ⇒ đỏ |
| 5 | E104 cổng chord TSF giữ Ctrl+Space + AltGr Math, chặn PROCESSKEY/PACKET | ✓ | ✓ Ctrl+C, Ctrl+Alt+A khi Math tắt, PROCESSKEY, PACKET | — (không có ngưỡng số) | `session/tests/pipeline.rs::e104_*` | đủ sẵn (đã đọc) |
| 6 | **E163** `config init` chỉ ghi `config_version` để mặc định công ty (`policy.defaults`) áp được; không ghi đè tệp người dùng | ✓ máy chưa có tệp ⇒ tệp tối thiểu + thư mục cha được tạo; mặc định công ty áp lên khoá chưa đặt | ✓ tệp người dùng đã có ⇒ mã thoát 1, nội dung nguyên từng byte; `validate` vẫn đọc | ✓ tệp rỗng vẫn là "đã tồn tại"; `init` lặp: 0 rồi 1, không đổi | `cli/tests/e163_config_init_pnb.rs` (3) | xong; đột biến ghi đủ mặc định ⇒ dương đỏ, bỏ kiểm tra tồn tại ⇒ âm + biên đỏ |
