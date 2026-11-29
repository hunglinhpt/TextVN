<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# SF-5 — assist (Trợ lý ngữ pháp) vào `textvn-session` (claude-opus-c4c5a567)

## VI

### Pha 1a — luật quyết định MỘT nguồn; TSF dùng lại — XONG trong commit này
- **`session/src/assist.rs`**: chuyển NGUYÊN VĂN các hàm thuần của TSF `assist.rs`/`panel_idle.rs`, vốn
  là bản có test đầy đủ nhất:
  - trigger D11/AS-022 (`assist_trigger`);
  - idle 1 s R2-154/155 (`idle_arms`);
  - ngữ nghĩa Mode R-5/R-6 (`mode2_auto_fix_enabled`, `mode1_display_enabled`,
    `should_auto_fix_sentence`, `should_show_overlay`);
  - phím trên bảng gợi ý R2-129/P9 (`overlay_action`, `overlay_action_for`, `is_typing_key`,
    `OverlayAction`, `PopupKind`).

  Hằng VK/MOD lấy từ `textvn_core`, `AssistMode` lấy từ `textvn-config` (phụ thuộc mới đã có trong
  P0-6 §2).
- **`live_action_vk_ch`**: biến thể theo `(vk, ch)` cho IBus/Fcitx5, nơi không có bảng VK OEM tin được.
  Test mã hoá ĐÚNG hành vi `lc_assist_live_key` hiện tại. `Ctrl+Shift+G` (gọi lại) chỉ TSF có UI;
  adapter khác sẽ coi như `Dismiss` (năng lực OS).
- **TSF** `pub use` lại cùng tên; 176 dòng trùng bị xoá. Bộ test TSF cũ (130) vẫn khoá hành vi.
- **Test**: `session/tests/assist.rs` có 5 nhóm (D11, R2-154, R-5/R-6, R2-129 live/on-demand/selection,
  biến thể vk/ch). Preflight 29/30 PASS (homebrew SKIP local).

### Pha 1b — Linux + macOS dùng cùng luật qua C ABI — XONG
- **C ABI** `ime_assist_live_key(vk, ch, mods)` (`IME_ALIVE_KEEP/DISMISS/CLOSE/RECALL/APPLY_1`) và
  `ime_assist_idle_arms(vk, ch, mods, vi_on)` (header, bản sao macOS, `verify` 48 export).
- **Linux**: `lc_assist_live_key(keysym, …)` giữ nguyên chữ ký, ruột gọi session qua
  `lc_keysym_to_vk_ch` (helper dùng chung linux-common). 14 assert keysym cũ trong `test_compose.c`
  vẫn pass, chứng minh hành vi không đổi. `RECALL` (Ctrl+Shift+G) chưa có UI trên Linux nên coi như
  đóng rồi đi tiếp. Idle: `lc_assist_idle_arms_key(vk, ch, mods, vi)` thay
  `lc_assist_idle_arms(is_char, is_backspace, vi)` ở IBus/Fcitx5.
- **macOS**: `CoreBridge/AssistPolicy.swift`; `assistIdleArms` gọi session. Ký tự C1 không còn tính là
  chữ, khớp TSF/Linux. Test macOS cũ giữ nguyên.
- **Kiểm**: 2 test ABI `sf5_*`; preflight bước 1–18 và 20–29 PASS. Bước perf local đỏ vì máy đang bị
  bóp: CPU ở 57% hiệu năng danh định, `ime_key` và `parse_config` cùng chậm ×3. Đó là môi trường, không
  phải mã (E97); job perf trên CI là thước đo.

### Pha 2a — session TỰ sở hữu engine (chủ repo chọn "Session owns engine") — XONG
- **`session/src/engine_opts.rs`**: `options_from_config` (config → `EngineOptions`) chuyển nguyên văn
  từ `ffi`, ffi dùng lại (G22).
- **`session/src/pipeline.rs`** (`EngineHost`): `Session::with_engine(caps, policy, opts)` chạy trọn
  đường phím trong session:
  - toggle;
  - cổng adapter: phím bơm (`MOD_INJECTED`), chord theo chính sách OS, ô secure, tiếng Việt tắt trừ
    gõ tắt;
  - engine (Linux: phím chuẩn hoá `lc_key_to_ime`);
  - `Composer` ⇒ lệnh;
  - key-up (Ctrl tap RESTORE, `WORD_END`);
  - `Reset`/`FocusOut` ⇒ commit + reset engine (R2-171 giữ mốc đầu dòng);
  - đổi Việt/Anh (toggle, IPC, `set_vi_on`) đồng bộ ngữ cảnh engine.

  `Session::new` (không engine) giữ hợp đồng khung cũ.
- **`cli replay --adapter tsf|linux` chạy CHÍNH `Session`** (KPI P0-6 §1). Mô phỏng chỉ áp lệnh vào tài
  liệu; cổng/biến đổi phím Linux đã chuyển vào session. Kết quả:
  - `trace-diff`: **58/58 vết Linux** (vết vàng của mã C cũ) và **135/136 vết TSF** khớp từng byte;
  - 136 + 58 ca replay pass.
- **Vết TSF duy nhất đổi**: `win/bug_B6_system_hotkeys_01` bước 0 (`Ctrl+Shift+Space`) đổi
  `forward_key` → `eat_key`. Session làm đúng TSF thật: preserved key `TF_MOD_CONTROL|TF_MOD_SHIFT` ăn
  phím và đảo Việt/Anh, phím không tới app (WIN-015). Mô phỏng cũ đơn giản hoá sai chỗ này; ca vẫn pass
  `:expect_action PASS`. Vết đã sinh lại.
- **Test** `session/tests/pipeline.rs` (7):
  - TSF commit cùng ranh giới; Linux commit rồi forward;
  - đúng 1 quyết định phím mỗi key-down (TSF + Linux);
  - chord/secure/phím bơm đóng composition và forward;
  - toggle ăn phím và tắt engine;
  - reset/mất focus commit trước khi ẩn;
  - session không engine giữ hợp đồng cũ.
- Preflight 29/30 PASS (homebrew SKIP local), clippy Windows + target Linux.

### Pha 2b — C ABI tạo session có engine — XONG
- Bit cấu hình session mới:
  - `IME_SCAP_ENGINE` (0x40): session tự sở hữu engine, đọc `config_json`;
  - `IME_SCAP_POLICY_LINUX` (0x80): chính sách compose IBus/Fcitx5, không bật thì là TSF.
- `IME_SMOD_INJECTED` (bit `mods`): phím do phần mềm bơm vào.
- `IME_SEV_FOCUS_IN`: `ch` = caps ngữ cảnh engine; session có engine đặt ngữ cảnh ô (secure, vai trò ô,
  caps, app id).
- `ime_session_new`: config sai vẫn tạo session với mặc định và trả `IME_ERR_CONFIG` (non-fatal, như
  `ime_instance_new`).
- `ime_session_reload_config`: áp vào engine; config sai thì giữ cấu hình cũ, trả `IME_ERR_CONFIG`.
- Session khung (không bit ENGINE) giữ nguyên hành vi, nên shadow toggle SF-2 không đổi.
- Header, bản sao macOS, `verify` (55 export) đã cập nhật.
- **Test** ffi (3):
  - gõ "vieetj " qua ABI: TSF commit "việt " + `EAT_KEY`; Linux commit "việt" + `FORWARD_KEY`;
  - config sai non-fatal, reload VNI có hiệu lực, reload sai giữ cấu hình cũ;
  - `FOCUS_IN` secure ⇒ mọi phím đi thẳng.

  Preflight 29/30 PASS.

### Pha 2c.0 — hai lệch session/adapter tìm ra khi thiết kế shadow — XONG
Đọc đối chiếu đường phím của CẢ 3 adapter cũ (không chỉ mô phỏng) trước khi cho session chạy shadow:
- **E98**: tiếng Việt tắt, session chỉ cho phím qua engine khi còn gõ tắt. Cả 3 adapter còn cho qua
  khi bật Math hoặc dự đoán (ngoài terminal). Sửa `EngineHost::vi_off_passthrough`; thêm
  `reaches_engine` để shadow đối chiếu.
- **E100**: đổi Việt/Anh (phím chuyển, IPC), session chỉ đổi cờ. Cả 3 adapter chốt từ đang gõ và
  reset engine trước. Sửa `Session::change_vi`.
- Vết vàng không có các ca này nên `trace-diff` vẫn khớp từng byte (136 TSF + 58 Linux); test
  `e98_*`/`e100_*` đỏ khi đột biến luật.

### Pha 2c.1 — shadow ENGINE thật trong IBus + Fcitx5 — XONG
- **`lc_engine_shadow`** (`adapters/linux-common`, cùng env `TEXTVN_SESSION_SHADOW=1`): session CÓ engine
  (`IME_SCAP_ENGINE | IME_SCAP_POLICY_LINUX`) chạy song song mã cũ. Nó nhận đúng những phím adapter sẽ
  đưa session khi session thay mã cũ: mọi key-down/key-up, kể cả modifier và `Ctrl+Shift+Space`.
- **So từng phím**:
  - quyết định ăn/forward (key-down);
  - tổng ký tự đã xoá và chữ đã commit lên dây trong phím, móc ở chỗ gửi DUY NHẤT (`send_edits_now`,
    `sendEditsNow` và hai đường gửi ngoài bộ gom);
  - preedit sau phím;
  - chế độ Việt/Anh sau phím.
- **Nhánh riêng adapter** (trợ lý, emoji, chuyển mã, phím tắt sửa câu, chọn gợi ý bằng chuột):
  - không đổi engine ⇒ bỏ qua;
  - đổi engine/document ⇒ resync (commit + reset như `finish_word`).
- **Đường session chưa mô hình** (xoá không được, Math dời caret): đưa phím rồi resync, không so.
- **Lệch** ⇒ ghi tên trường (G8: không chữ), rồi resync để một lệch không kéo theo cả chuỗi.
- **e2e** `scripts/e2e-desktop.sh`: bắt buộc có `SF-SO shadow on` và `comparing keys`, đỏ khi có
  `SF-SO shadow mismatch`.
- **Test C** `test_engine_shadow_parity`: vòng lặp mã cũ thu nhỏ (cổng chord/Mode EN, `ime_key` +
  `lc_plan_key`, đổi Việt/Anh) chạy song song, 0 lệch. Khai sai từng trường (ăn phím, commit, chế độ)
  ⇒ đếm lệch; `SKIP`/`RESYNC` không so.
- **Bằng chứng gõ thật** (ci-linux `d77f6c9b`, Xvfb + xfwm4 + IBus + Mousepad): 6 ca gõ + ca tắt/bật
  `Ctrl+Shift` PASS; `SF-SO shadow engine: bật, đã so phím, 0 lệch`. 7/7 workflow xanh.
- **Hai lỗi trên đường đi**:
  - `a9730f3c` vỡ build C: heredoc biến `\n` trong `fprintf` thành xuống dòng thật. Lớp lỗi E33 tái
    diễn ⇒ thêm gate `cargo xtask c-literals` (`758dde35`).
  - Test C giữ đồng hồ đứng yên nên debounce 250 ms của phím chuyển nuốt lần đổi thứ hai. Shadow bắt
    đúng; test nay cho thời gian trôi (`d77f6c9b`).
- **Chưa phủ**: shadow Fcitx5 đã nối và e2e Sway/Fcitx5 đã bật nó (`3dcddfe6`), nhưng phiên Sway headless
  vẫn dừng ở giới hạn môi trường có sẵn (mã 3: `wtype` không đưa phím tới app ngay cả khi CHƯA có bộ
  gõ). Fcitx5 vì vậy chỉ được phủ bằng mã chung `lc_engine_shadow` + build, chưa có gõ thật.

### Pha 2c.2 — đo hiệu năng `session_event` có engine (P0-6 §9) — XONG
> `tools/bench` được RSI-3 nhả cho SF-5 (`df7ee267`); patch áp sạch lên RSI-3 phần 1.

- `textvn-bench` thêm `session_event`: session có engine, cùng chuỗi gõ và cách đo `ime_key`
  (KeyDown chữ thường, reset mỗi từ).
- Ngân sách tương đối kiểm ngay trong cùng lượt đo (`check_session_budget`): `p99 ≤ ime_key p99 + 10 µs`.
  Không cần baseline nên không vướng luật "baseline phải ghi từ CI" (R2-176).
- Số đo máy dev Windows, mỗi từ (sau LOOP-4/5 làm `ime_key` nhanh hơn):

  | Phép đo | p50 | p99 |
  |---|---|---|
  | `ime_key` | 0,36 µs | 0,84 µs |
  | `session_event` | 3,2 µs | 3,7 µs |

  Đạt ngân sách (≤ 10,8 µs).
- Ước lượng chống nhiễu (`best_of_per_quantile`): cả `ime_key` lẫn `session_event` lấy MIN TỪNG phân vị
  qua 3 vòng. Một lượt preflight dưới tải cho p99 `session_event` 10,6/10,7 µs ở vòng có p50 tốt nhất
  (các vòng khác 3,6–6,1 µs) — gate suýt đỏ giả (luật E97: nhiễu chỉ làm số tăng). Chi phí chính là ảnh chụp session để hoàn nguyên
  khi tràn bộ đệm (clone engine mỗi sự kiện), nên đây là chỗ tối ưu đầu tiên nếu CI ARM sát ngưỡng.
- Test `session_event_ngan_sach_tuong_doi_p0_6_s9`: đúng mép đạt, vượt 1 ns đỏ, baseline thiếu
  `session_event` không làm `compare` đỏ.

### Pha 2c.3 — lệch session/TSF + shadow ENGINE trong TSF — XONG (shadow đang ở chế độ báo cáo)
- **E103** (`62febb55`): session đưa MỌI key-up của Ctrl cho engine ⇒ giữ Ctrl lâu (Ctrl+click,
  Ctrl+lăn chuột) vẫn khôi phục/khoá từ. Cả 3 adapter chỉ tính nhấn-thả ≤ 400 ms (R2-143). Kèm 2 test
  và ca e2e gõ thật `ctrl_hold_case` (Xfce/IBus, shadow bật).
- **E104** (`75b56c8a`): cổng chord TSF của session chặn Ctrl+Space và AltGr Math; TSF thật chừa cả
  hai và chặn `VK_PROCESSKEY`.
- **`adapters/windows-tsf/src/engine_shadow.rs`**: session có engine (chính sách TSF) chạy bóng TIP khi
  `TEXTVN_SESSION_SHADOW=1`.
  - Mỗi phím so: ăn/forward, ký tự xoá, chữ được chốt (`apply_plan`, `finish`, `take_composition`),
    chữ đang soạn sau phím, chế độ Việt/Anh.
  - Key-up trùng (pha test + pha thật) chỉ đưa một lần.
  - Nhánh riêng adapter (overlay/undo/sửa câu của trợ lý, Emoji, chuyển mã, phím tắt Math, ô do hook
    sở hữu, focus không phải ô nhập, dead key của layout) ⇒ bỏ qua / resync. Document đổi NGOÀI phím
    (timer trợ lý, chuột chọn Emoji/gợi ý) ⇒ `resync_if_idle`.
  - G8: log chỉ tên trường + số đếm vào `TEXTVN_SESSION_SHADOW_LOG`.
- **Test** `tsf_engine_shadow_matches_small_legacy_loop`: vòng lặp TSF cũ thu nhỏ (planner dùng chung
  + cổng chord/Mode EN + đổi Việt/Anh) 0 lệch; khai sai ⇒ đếm lệch; `Skip`/`Resync`; key-up trùng.
- **e2e** `installer/windows/tests/test-typing.ps1` (Notepad/WordPad/editor thêm, gõ TSF thật):
  - lượt chạy thật đầu tiên (`c8d25e4b`, chế độ báo cáo): windows-2022 và windows-2025, bản portable lẫn
    bản cài, 3–4 tiến trình editor mỗi kịch bản, tất cả `comparing`, **0 lệch**;
  - từ đó gate CHẶT: shadow không chạy hoặc có lệch ⇒ job đỏ.

### Pha 3a — luật hoàn tác tự sửa câu (R-3/AS-050) MỘT nguồn — XONG
- **`session/src/assist.rs`**: `undo_key(vk, mods, mac)` ⇒ `Undo`/`Clear`/`Keep`, `undo_valid`,
  `UNDO_WINDOW_MS` (5 s). Phím hoàn tác `Ctrl+Z` (macOS `Cmd+Z`), bỏ qua Caps Lock; modifier đứng riêng
  giữ trạng thái (Q-3); phím khác huỷ.
- **E105**: Windows so `mods == Ctrl` tuyệt đối nên bật Caps Lock thì `Ctrl+Z` không hoàn tác được;
  Fcitx5 chỉ khớp keysym `z` thường; IBus/Fcitx5 xét hoàn tác sau phím của danh sách gợi ý sống nên
  `Esc` không huỷ state. Ba bản luật viết tay giờ thành một.
- **TSF** dùng thẳng; **C ABI** `ime_assist_undo_key`/`ime_assist_undo_valid` +
  `IME_ASSIST_UNDO_WINDOW_MS` (`verify` 57 export) cho IBus/Fcitx5 (VK canonical, đặt trước phím danh
  sách sống) và macOS (`AssistPolicy.undoKey`, `isCmdZ`, `AssistUndoState.isValid`).
- **Test**: `e105_undo_rule_shared_and_caps_lock_independent`, `sf5_abi_undo_rule`, TSF `q3_*` thêm ca
  Caps, macOS `testCmdZDetection` thêm ca Caps.

### Pha 2d — session tái tạo vết macOS (SF-G1 cho IMK) — XONG
- **Lệnh mới `RetractPreedit`** (`IME_SCMD_RETRACT_PREEDIT` = 15; P0-6 §3): IMK gỡ glyph đang soạn
  KHÔNG chốt (`setMarkedText("")`), khác `SetPreedit{""}` (ẩn sau khi chốt). Được đứng trước `Commit`:
  62 bước của vết vàng macOS có thứ tự "thu hồi rồi chèn", mâu thuẫn luật R2-167 nếu dùng chung một lệnh.
- **`session/src/imk_host.rs`** + `Session::with_engine_imk`: chế độ IMK của `EngineHost` chạy
  `plan_imk` theo đúng `ApplyReplace.execute`, giữ HAI trạng thái marked (của adapter — đầu vào planner;
  của app — quyết định lệnh nào chạm tài liệu), bỏ ký tự Enter/Tab khỏi COMMIT/RESTORE để app nhận phím
  thật, Ctrl tap ở key-up, giới hạn B11 đếm grapheme như Swift.
- **`cli replay --adapter mac --trace`** (`cli/src/mac_trace.rs`): chạy session IMK trên đúng JSON
  `--emit-keys` mà `TraceTests.swift` đọc (config `enabled = true`, hint `ime_strategy_resolve`,
  `effectiveStrategy` + `non_preedit`).
- **Gate** `cargo xtask trace-diff`: **58/58 vết macOS khớp từng byte** với vết vàng do Swift ghi, ngay lần
  chạy đầu. Đột biến: bỏ `RetractPreedit` ⇒ 47 tệp lệch; bỏ cắt ranh giới Enter/Tab ⇒ 1 tệp lệch.
- Như vậy P0-6 §6 bước 3 (session tái tạo vết của MỖI adapter) đạt cho cả TSF (136), Linux (58) và
  macOS (58).
- **Test** `imk_session_types_word_and_retract_may_precede_commit`.
- Còn lại cho macOS: shadow thật trong IMK (`SessionShadow.swift` dùng ABI session có engine + chế độ IMK)
  và cổng phím riêng của macOS (Cmd chord, ô secure…) — vết vàng không phủ phần này.

### Pha 2d.1 — ABI session IMK cho adapter macOS — XONG
- `IME_SCAP_POLICY_IMK` (0x100): `ime_session_new` tạo session có engine ở chế độ IMK.
- `IME_SEV_OUTPUT_STRATEGY` (11) / `SessionEvent::OutputStrategy { hint, non_preedit }`: adapter báo
  chiến lược ô (chỉ adapter phân giải được — appdb đi kèm app); session tự tính chiến lược hiệu lực.
- `imk_host::output_strategy` là MỘT nguồn của `effectiveStrategy` (cli `mac_trace` dùng lại).
- Test ABI `so_imk_session_through_abi_retracts_and_commits` (Preedit ⇒ có `RETRACT_PREEDIT`;
  `non_preedit` ⇒ không preedit), test `output_strategy_matches_swift_effective_strategy`.
- **Giới hạn kiểm chứng (không tự giải được)**: e2e gõ thật IMK trên runner `macos-latest` dừng ở
  `tis-select` — TIS liệt kê 318 nguồn nhưng KHÔNG BAO GIỜ liệt kê input method bên thứ ba (đã có từ
  ARM-M2). Shadow IMK thật vì vậy không chạy được trên CI; cần máy Mac thật của chủ repo hoặc runner tự
  host. Đến lúc đó, bằng chứng cho macOS là 58/58 vết khớp từng byte + IMKLibTests.

### Pha 3b — thời gian dừng gõ của trợ lý MỘT nguồn + bộ gõ đọc cài đặt (E106) — XONG
- `assist.display.idle_ms` hiện trên bảng cài đặt 3 OS nhưng KHÔNG bộ gõ nào đọc (cả 3 cứng 1 s); tài
  liệu ghi 700. Theo quyết định gần nhất của chủ repo (R2-154/155: "dừng ~1 s"), mặc định = 1000 ở
  MỌI nơi (`textvn_config::ASSIST_IDLE_MS_DEFAULT`, schema, `data/ui` ⇒ bản sinh mã, bảng cài đặt Linux/
  macOS) — người dùng mặc định không thấy gì đổi, cài đặt bắt đầu có tác dụng.
- TSF `ThreadState::assist_idle_ms`, Linux `lc_assist_idle_ms`, IMK `assistIdleInterval` đọc cài đặt.
- Test: TSF `e106_idle_default_matches_config_and_ui`; C `test_config_sync` (mặc định + đặt 300 ⇒ 300 +
  `LC_ASSIST_IDLE_MS == TV_UI_ASSIST_IDLE_MS_DEFAULT`); macOS `AssistTests` (mặc định khớp bản sinh mã);
  `check-ui` khớp schema.

### Kết luận SF-5 — acceptance và phần chuyển sang SF-10
- **Thẻ SF-5** ("`assist.rs`/`panel_idle.rs`/`assist_*.c`/`AssistModel.swift` ⇒ `session/src/assist.rs`;
  giữ AS-022/030/050, R2-131/143/154/155, R-3, R-5"):
  - luật QUYẾT ĐỊNH một nguồn trong `session/src/assist.rs`: trigger D11/AS-022, idle R2-154/155
    (`idle_arms` + thời gian `ASSIST_IDLE_MS_DEFAULT` đọc từ cài đặt — E106), Mode R-5/R-6, phím bảng
    gợi ý AS-030/R2-129 (TSF `overlay_action*`, IBus/Fcitx5/IMK `live_action_vk_ch`), hoàn tác AS-050/R-3
    (`undo_key`/`undo_valid` — E105); TSF dùng thẳng, Linux/macOS qua C ABI `ime_assist_*`;
  - R2-131 (Ctrl+Space sửa-rồi-dự-đoán) và R2-143 (Mode EN không sửa câu) GIỮ nguyên hành vi — luồng
    điều phối chúng cần sửa document bằng API OS nên còn ở adapter cho tới khi session phát lệnh trợ lý
    (SF-10);
  - **corpus** `corpus/assist` (`assist/tests/corpus.rs`, CI 3 OS);
  - **e2e gõ thật**: Linux Xfce/IBus `assist_case` (tự sửa câu Mode 2 + Ctrl+Z hoàn tác, shadow bật — PASS ci-linux `0e041368`);
    Windows: `tools/win/e2e-assist-apps.ps1` chạy trên máy dev (chưa trong CI); macOS: runner CI không gõ
    được qua IMK (TIS) — bằng chứng là IMKLibTests.
- **Phần chủ repo thêm ("Session owns engine")** — pha 2a–2d.1 ở trên đã xong và có gate; phần còn lại
  (shadow IMK thật, lệnh Ghost/trợ lý từ `Session::event`, bật mặc định sau ≥ 1 bản phát hành 0 lệch, e2e
  Fcitx5) chuyển sang thẻ **SF-10** trong `docs/10-shared/P0-7-TASKS-ARM-SF.md`.
- Lỗi mã hoá trong SF-5: E95, E97, E98, E100, E103, E104, E105, E106 (+ E33 tái diễn ⇒ gate `c-literals`).

## EN

### Phase 1a — ONE source of decision rules; TSF reuses it — DONE in this commit
- **`session/src/assist.rs`**: the pure functions of TSF `assist.rs`/`panel_idle.rs`, the most
  thoroughly tested copy, moved VERBATIM:
  - D11/AS-022 triggers (`assist_trigger`);
  - R2-154/155 1-second idle (`idle_arms`);
  - R-5/R-6 Mode semantics (`mode2_auto_fix_enabled`, `mode1_display_enabled`,
    `should_auto_fix_sentence`, `should_show_overlay`);
  - R2-129/P9 keys on the suggestion panel (`overlay_action`, `overlay_action_for`, `is_typing_key`,
    `OverlayAction`, `PopupKind`).

  VK/MOD constants come from `textvn_core`, `AssistMode` from `textvn-config` (a new dependency
  already listed in P0-6 §2).
- **`live_action_vk_ch`**: a `(vk, ch)` variant for IBus/Fcitx5, which have no reliable OEM VK table.
  Its test encodes EXACTLY the current `lc_assist_live_key` behaviour. `Ctrl+Shift+G` (recall) has UI
  only on TSF; other adapters will treat it as `Dismiss` (OS capability).
- **TSF** `pub use`s the same names; 176 duplicated lines removed. The existing TSF tests (130) still
  lock the behaviour.
- **Tests**: `session/tests/assist.rs` has 5 groups (D11, R2-154, R-5/R-6, R2-129 live/on-demand/
  selection, vk/ch variant). Preflight 29/30 PASS (homebrew SKIP local).

### Phase 1b — Linux + macOS use the same rules through the C ABI — DONE
- **C ABI** `ime_assist_live_key(vk, ch, mods)` (`IME_ALIVE_KEEP/DISMISS/CLOSE/RECALL/APPLY_1`) and
  `ime_assist_idle_arms(vk, ch, mods, vi_on)` (header, macOS copy, `verify` 48 exports).
- **Linux**: `lc_assist_live_key(keysym, …)` keeps its signature; its body calls the session through
  `lc_keysym_to_vk_ch` (a shared linux-common helper). The 14 existing keysym asserts in
  `test_compose.c` still pass, proving the behaviour is unchanged. `RECALL` (Ctrl+Shift+G) has no UI on
  Linux yet, so it closes and the key goes on. Idle: `lc_assist_idle_arms_key(vk, ch, mods, vi)`
  replaces `lc_assist_idle_arms(is_char, is_backspace, vi)` in IBus/Fcitx5.
- **macOS**: `CoreBridge/AssistPolicy.swift`; `assistIdleArms` calls the session. C1 characters no
  longer count as text, matching TSF/Linux. The existing macOS test is unchanged.
- **Checks**: 2 ABI tests `sf5_*`; preflight steps 1–18 and 20–29 PASS. The local perf step is red
  because the machine is throttled: the CPU runs at 57% of nominal, and `ime_key` and `parse_config`
  are both ×3 slower. That is the environment, not the code (E97); the CI perf job is the measure.

### Phase 2a — the session OWNS the engine (owner chose "Session owns engine") — DONE
- **`session/src/engine_opts.rs`**: `options_from_config` (config → `EngineOptions`) moved verbatim
  from `ffi`, which reuses it (G22).
- **`session/src/pipeline.rs`** (`EngineHost`): `Session::with_engine(caps, policy, opts)` runs the
  whole key path inside the session:
  - toggle;
  - adapter gate: injected keys (`MOD_INJECTED`), chords per OS policy, secure fields, Vietnamese off
    except macros;
  - engine (Linux: normalised `lc_key_to_ime` key);
  - `Composer` ⇒ commands;
  - key-up (Ctrl tap RESTORE, `WORD_END`);
  - `Reset`/`FocusOut` ⇒ commit + engine reset (R2-171 keeps the line-start mark);
  - Vietnamese/English changes (toggle, IPC, `set_vi_on`) sync the engine context.

  `Session::new` (no engine) keeps the old skeleton contract.
- **`cli replay --adapter tsf|linux` runs the `Session` ITSELF** (P0-6 §1 KPI). The simulator only
  applies commands to the document; the Linux gate/key transform moved into the session. Results:
  - `trace-diff`: **58/58 Linux traces** (golden traces of the old C code) and **135/136 TSF traces**
    match byte-for-byte;
  - 136 + 58 replay cases pass.
- **Only TSF trace changed**: `win/bug_B6_system_hotkeys_01` step 0 (`Ctrl+Shift+Space`) goes from
  `forward_key` to `eat_key`. The session behaves like real TSF: the `TF_MOD_CONTROL|TF_MOD_SHIFT`
  preserved key eats the key and toggles Vietnamese/English, so the key never reaches the app
  (WIN-015). The old simulator simplified this wrongly; the case still passes `:expect_action PASS`.
  The trace was regenerated.
- **Tests** `session/tests/pipeline.rs` (7):
  - TSF commits with the boundary; Linux commits then forwards;
  - exactly one key decision per key-down (TSF + Linux);
  - chord/secure/injected close the composition and forward;
  - the toggle eats the key and turns the engine off;
  - reset/focus loss commit before hiding;
  - a session without an engine keeps the old contract.
- Preflight 29/30 PASS (homebrew SKIP local), clippy Windows + Linux target.

### Phase 2b — C ABI to create a session with an engine — DONE
- New session config bits:
  - `IME_SCAP_ENGINE` (0x40): the session owns an engine and reads `config_json`;
  - `IME_SCAP_POLICY_LINUX` (0x80): the IBus/Fcitx5 compose policy; when off, TSF.
- `IME_SMOD_INJECTED` (`mods` bit): a key injected by software.
- `IME_SEV_FOCUS_IN`: `ch` = engine context caps; an engine session sets the field context (secure,
  field role, caps, app id).
- `ime_session_new`: a bad config still creates the session with defaults and returns
  `IME_ERR_CONFIG` (non-fatal, like `ime_instance_new`).
- `ime_session_reload_config`: applies to the engine; a bad config keeps the old one and returns
  `IME_ERR_CONFIG`.
- Skeleton sessions (no ENGINE bit) behave as before, so the SF-2 toggle shadow is unchanged.
- Header, macOS copy and `verify` (55 exports) updated.
- **Tests** ffi (3):
  - typing "vieetj " through the ABI: TSF commits "việt " + `EAT_KEY`; Linux commits "việt" +
    `FORWARD_KEY`;
  - a bad config is non-fatal, a VNI reload takes effect, a bad reload keeps the old config;
  - secure `FOCUS_IN` ⇒ every key passes through.

  Preflight 29/30 PASS.

### Phase 2c.0 — two session/adapter gaps found while designing the shadow — DONE
Read the key path of ALL 3 old adapters (not just the simulator) before running the session in shadow:
- **E98**: with Vietnamese off, the session let keys reach the engine only for macros. All 3 adapters
  also let them through when Math or prediction (outside terminals) is on. Fixed in
  `EngineHost::vi_off_passthrough`; added `reaches_engine` for the shadow to compare.
- **E100**: switching Vietnamese/English (hotkey, IPC) only flipped a flag in the session. All 3 adapters
  commit the word being typed and reset the engine first. Fixed in `Session::change_vi`.
- The golden traces have no such cases, so `trace-diff` still matches byte-for-byte (136 TSF + 58
  Linux); the `e98_*`/`e100_*` tests fail when the rule is mutated.

### Phase 2c.1 — real ENGINE shadow in IBus + Fcitx5 — DONE
- **`lc_engine_shadow`** (`adapters/linux-common`, same env `TEXTVN_SESSION_SHADOW=1`): a session WITH an
  engine (`IME_SCAP_ENGINE | IME_SCAP_POLICY_LINUX`) runs alongside the old code. It gets exactly the keys
  the adapter will give the session once the session replaces the old code: every key-down/key-up,
  including modifiers and `Ctrl+Shift+Space`.
- **Compared per key**:
  - the eat/forward decision (key-down);
  - the total characters deleted and text committed on the wire during the key, hooked at the ONLY
    send points (`send_edits_now`, `sendEditsNow` and the two paths outside the batch);
  - the preedit after the key;
  - the Vietnamese/English mode after the key.
- **Adapter-only branches** (assistant, emoji, transcode, sentence-fix hotkey, mouse-picked
  suggestions):
  - no engine change ⇒ skipped;
  - engine/document changed ⇒ resync (commit + reset like `finish_word`).
- **Paths the session does not model yet** (delete not possible, Math caret move): fed, then resynced,
  not compared.
- **A mismatch** ⇒ logs the field names (G8: no text), then resyncs so one mismatch does not drag a
  chain.
- **e2e** `scripts/e2e-desktop.sh`: requires `SF-SO shadow on` and `comparing keys`, red on any
  `SF-SO shadow mismatch`.
- **C test** `test_engine_shadow_parity`: a small old-code loop (chord/Mode EN gate, `ime_key` +
  `lc_plan_key`, Vietnamese/English switch) runs alongside with 0 mismatches. A wrong report per field
  (eaten, commit, mode) counts a mismatch; `SKIP`/`RESYNC` are not compared.
- **Real-typing evidence** (ci-linux `d77f6c9b`, Xvfb + xfwm4 + IBus + Mousepad): 6 typing cases + the
  `Ctrl+Shift` off/on case PASS; `SF-SO shadow engine: on, keys compared, 0 mismatches`. 7/7 workflows
  green.
- **Two errors on the way**:
  - `a9730f3c` broke the C build: a heredoc turned the `\n` in an `fprintf` into a real newline. Error
    class E33 recurred ⇒ new gate `cargo xtask c-literals` (`758dde35`).
  - The C test froze the clock, so the 250 ms toggle debounce swallowed the second switch. The shadow
    caught it correctly; the test now advances time (`d77f6c9b`).
- **Not covered yet**: the Fcitx5 shadow is wired and the Sway/Fcitx5 e2e turns it on (`3dcddfe6`),
  but the headless Sway session still stops at its existing environment limit (code 3: `wtype` does not
  deliver keys to the app even BEFORE any input method). Fcitx5 is therefore covered only by the shared
  `lc_engine_shadow` code + build, not by real typing yet.

### Phase 2c.2 — performance of `session_event` with an engine (P0-6 §9) — DONE
> RSI-3 released `tools/bench` to SF-5 (`df7ee267`); the patch applied cleanly on RSI-3 part 1.

- `textvn-bench` adds `session_event`: a session with an engine, same typing strings and method as
  `ime_key` (lowercase KeyDown, reset per word).
- The relative budget is checked within the same run (`check_session_budget`):
  `p99 ≤ ime_key p99 + 10 µs`. It needs no baseline, so it does not hit the "baselines must be recorded
  on CI" rule (R2-176).
- Windows dev machine numbers, per word (after LOOP-4/5 made `ime_key` faster):

  | Measurement | p50 | p99 |
  |---|---|---|
  | `ime_key` | 0.36 µs | 0.84 µs |
  | `session_event` | 3.2 µs | 3.7 µs |

  Within budget (≤ 10.8 µs).
- Noise-robust estimate (`best_of_per_quantile`): both `ime_key` and `session_event` take the MINIMUM OF
  EACH quantile over 3 rounds. One preflight under load gave `session_event` p99 10.6/10.7 µs in the
  round with the best p50 (other rounds 3.6–6.1 µs) — nearly a false red (E97 rule: noise only inflates). Most of the cost is the session snapshot used
  to roll back on buffer overflow (cloning the engine per event), so that is the first thing to optimise
  if the ARM CI gets close to the limit.
- Test `session_event_ngan_sach_tuong_doi_p0_6_s9`: exactly at the edge passes, 1 ns over fails, a
  baseline without `session_event` does not make `compare` fail.

### Phase 2c.3 — session/TSF gaps + ENGINE shadow in TSF — DONE (shadow in report mode)
- **E103** (`62febb55`): the session passed EVERY Ctrl key-up to the engine, so holding Ctrl (Ctrl+click,
  Ctrl+wheel) still restored/locked the word. All 3 adapters only count a press-release <= 400 ms
  (R2-143). With 2 tests and the real-typing e2e case `ctrl_hold_case` (Xfce/IBus, shadow on).
- **E104** (`75b56c8a`): the session's TSF chord gate blocked Ctrl+Space and Math AltGr; real TSF exempts
  both and gates `VK_PROCESSKEY`.
- **`adapters/windows-tsf/src/engine_shadow.rs`**: a session with an engine (TSF policy) shadows the TIP
  when `TEXTVN_SESSION_SHADOW=1`.
  - Compared per key: eat/forward, characters deleted, text committed (`apply_plan`, `finish`,
    `take_composition`), the composing text after the key, Vietnamese/English mode.
  - Duplicate key-ups (test phase + real phase) are fed once.
  - Adapter-only branches (assistant overlay/undo/sentence fix, Emoji, transcode, Math hotkeys,
    hook-owned fields, non-text focus, layout dead keys) ⇒ skip / resync. Document changes OUTSIDE a key
    (assistant timer, mouse-picked Emoji/suggestion) ⇒ `resync_if_idle`.
  - G8: the log has field names + counts only, in `TEXTVN_SESSION_SHADOW_LOG`.
- **Test** `tsf_engine_shadow_matches_small_legacy_loop`: a small old-TSF loop (shared planner + chord/
  Mode EN gate + Vietnamese/English switch) has 0 mismatches; wrong reports count; `Skip`/`Resync`;
  duplicate key-ups.
- **e2e** `installer/windows/tests/test-typing.ps1` (Notepad/WordPad/extra editors, real TSF typing):
  - first real run (`c8d25e4b`, report mode): windows-2022 and windows-2025, portable and installer,
    3–4 editor processes per scenario, all `comparing`, **0 mismatches**;
  - the gate is STRICT from then on: no shadow run or any mismatch ⇒ the job fails.

### Phase 3a — the auto-fix undo rule (R-3/AS-050) from ONE source — DONE
- **`session/src/assist.rs`**: `undo_key(vk, mods, mac)` ⇒ `Undo`/`Clear`/`Keep`, `undo_valid`,
  `UNDO_WINDOW_MS` (5 s). The undo key is `Ctrl+Z` (macOS `Cmd+Z`), Caps Lock ignored; a lone modifier
  keeps the state (Q-3); any other key clears it.
- **E105**: Windows compared `mods == Ctrl` exactly, so with Caps Lock on `Ctrl+Z` could not undo;
  Fcitx5 only matched the lowercase keysym `z`; IBus/Fcitx5 checked undo after the live suggestion-list
  keys, so `Esc` did not clear the state. Three hand-written rules are now one.
- **TSF** uses it directly; the **C ABI** `ime_assist_undo_key`/`ime_assist_undo_valid` +
  `IME_ASSIST_UNDO_WINDOW_MS` (`verify` 57 exports) serves IBus/Fcitx5 (canonical VK, placed before the
  live-list keys) and macOS (`AssistPolicy.undoKey`, `isCmdZ`, `AssistUndoState.isValid`).
- **Tests**: `e105_undo_rule_shared_and_caps_lock_independent`, `sf5_abi_undo_rule`, TSF `q3_*` with a
  Caps case, macOS `testCmdZDetection` with a Caps case.

### Phase 2d — the session reproduces the macOS traces (SF-G1 for IMK) — DONE
- **New command `RetractPreedit`** (`IME_SCMD_RETRACT_PREEDIT` = 15; P0-6 §3): IMK removes the composing
  glyphs WITHOUT committing them (`setMarkedText("")`), unlike `SetPreedit{""}` (hide after commit). It may
  come before `Commit`: 62 steps of the macOS golden traces "retract then insert", which would contradict
  the R2-167 rule if both shared one command.
- **`session/src/imk_host.rs`** + `Session::with_engine_imk`: the IMK mode of `EngineHost` runs
  `plan_imk` exactly like `ApplyReplace.execute`. It keeps TWO marked states (the adapter's, which feeds
  the planner, and the app's, which decides which commands touch the document), strips the Enter/Tab
  character from COMMIT/RESTORE so the app gets the real key, does the Ctrl tap on key-up, and counts the
  B11 limit in graphemes like Swift.
- **`cli replay --adapter mac --trace`** (`cli/src/mac_trace.rs`): runs the IMK session on the same
  `--emit-keys` JSON that `TraceTests.swift` reads (config `enabled = true`, hint from
  `ime_strategy_resolve`, `effectiveStrategy` + `non_preedit`).
- **Gate** `cargo xtask trace-diff`: **58/58 macOS traces match byte-for-byte** with the golden traces
  written by Swift, on the first run. Mutations: drop `RetractPreedit` ⇒ 47 files differ; drop the
  Enter/Tab boundary trim ⇒ 1 file differs.
- So P0-6 §6 step 3 (the session reproduces the traces of EACH adapter) now holds for TSF (136), Linux
  (58) and macOS (58).
- **Test** `imk_session_types_word_and_retract_may_precede_commit`.
- Still left for macOS: the real shadow in IMK (`SessionShadow.swift` using the engine session ABI + IMK
  mode) and macOS's own key gates (Cmd chords, secure fields…), which the golden traces do not cover.

### Phase 2d.1 — IMK session ABI for the macOS adapter — DONE
- `IME_SCAP_POLICY_IMK` (0x100): `ime_session_new` creates an engine session in IMK mode.
- `IME_SEV_OUTPUT_STRATEGY` (11) / `SessionEvent::OutputStrategy { hint, non_preedit }`: the adapter
  reports the field's strategy (only the adapter can resolve it — the appdb ships with the app); the
  session computes the effective strategy itself.
- `imk_host::output_strategy` is the ONE source of `effectiveStrategy` (cli `mac_trace` reuses it).
- ABI test `so_imk_session_through_abi_retracts_and_commits` (Preedit ⇒ `RETRACT_PREEDIT` present;
  `non_preedit` ⇒ no preedit), test `output_strategy_matches_swift_effective_strategy`.
- **Verification limit (cannot be solved here)**: the real IMK typing e2e on `macos-latest` runners
  stops at `tis-select` — TIS lists 318 sources but NEVER lists a third-party input method (known since
  ARM-M2). A real IMK shadow therefore cannot run on CI; it needs the owner's real Mac or a self-hosted
  runner. Until then, the macOS evidence is 58/58 byte-equal traces + IMKLibTests.

### Phase 3b — the assistant idle delay from ONE source + the IMEs read the setting (E106) — DONE
- `assist.display.idle_ms` is shown in the settings UI on 3 OS but NO IME read it (all 3 hard-coded
  1 s); the docs said 700. Following the owner's latest decision (R2-154/155: "stop for ~1 s"), the
  default is 1000 EVERYWHERE (`textvn_config::ASSIST_IDLE_MS_DEFAULT`, schema, `data/ui` ⇒ generated
  code, Linux/macOS settings) — default users see no change, and the setting starts to work.
- TSF `ThreadState::assist_idle_ms`, Linux `lc_assist_idle_ms`, IMK `assistIdleInterval` read the setting.
- Tests: TSF `e106_idle_default_matches_config_and_ui`; C `test_config_sync` (default + set 300 ⇒ 300 +
  `LC_ASSIST_IDLE_MS == TV_UI_ASSIST_IDLE_MS_DEFAULT`); macOS `AssistTests` (default matches the generated
  code); `check-ui` matches the schema.

### SF-5 conclusion — acceptance and what moves to SF-10
- **The SF-5 card** ("`assist.rs`/`panel_idle.rs`/`assist_*.c`/`AssistModel.swift` ⇒ `session/src/assist.rs`;
  keep AS-022/030/050, R2-131/143/154/155, R-3, R-5"):
  - DECISION rules from one source in `session/src/assist.rs`: D11/AS-022 triggers, R2-154/155 idle
    (`idle_arms` + the delay `ASSIST_IDLE_MS_DEFAULT` read from the setting — E106), R-5/R-6 modes,
    AS-030/R2-129 suggestion-list keys (TSF `overlay_action*`, IBus/Fcitx5/IMK `live_action_vk_ch`),
    AS-050/R-3 undo (`undo_key`/`undo_valid` — E105); TSF uses them directly, Linux/macOS via the C ABI
    `ime_assist_*`;
  - R2-131 (Ctrl+Space fix-then-predict) and R2-143 (Mode EN does not fix sentences) KEEP their behaviour —
    their orchestration edits the document through OS APIs, so it stays in the adapters until the session
    emits assistant commands (SF-10);
  - **corpus** `corpus/assist` (`assist/tests/corpus.rs`, CI on 3 OS);
  - **real-typing e2e**: Linux Xfce/IBus `assist_case` (Mode 2 sentence auto-fix + Ctrl+Z undo, shadow on — PASS ci-linux `0e041368`);
    Windows: `tools/win/e2e-assist-apps.ps1` runs on the dev machine (not in CI yet); macOS: CI runners
    cannot type through IMK (TIS) — the evidence is IMKLibTests.
- **The owner's addition ("Session owns engine")** — phases 2a–2d.1 above are done and gated; the rest
  (real IMK shadow, Ghost/assistant commands from `Session::event`, default-on after >= 1 release with 0
  mismatches, Fcitx5 e2e) moves to card **SF-10** in `docs/10-shared/P0-7-TASKS-ARM-SF.md`.
- Errors coded during SF-5: E95, E97, E98, E100, E103, E104, E105, E106 (+ E33 recurrence ⇒ `c-literals` gate).
