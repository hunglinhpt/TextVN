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

### Còn lại (pha 2c+)
- **Shadow thật**: IBus/Fcitx5/IMK tạo session `ENGINE` song song, so lệnh từng phím với mã cũ
  (`TEXTVN_SESSION_SHADOW`), e2e 0 lệch, rồi bật mặc định; TSF dùng `Session::with_engine` trực tiếp.
- **Hiệu năng**: `ime_session_event` chụp ảnh session để hoàn nguyên khi tràn bộ đệm. Có engine thì
  clone engine mỗi phím, phải đo theo ngân sách P0-6 §9 (`session_event` p99 ≤ `ime_key` p99 + 10 µs)
  trước khi bật mặc định.
- Sau đó: `Ghost` (SF-4) và trợ lý (SF-5) phát lệnh từ `Session::event`.
- Trạng thái trợ lý trong session: undo chỉ sống tới phím kế (R-3), Ctrl+Space sửa câu (R2-131), Mode EN
  không sửa câu (R2-143), timer idle qua `TimerStart`/`Timer`. Kèm corpus `corpus/assist` và e2e trợ lý
  3 OS.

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

### Remaining (phase 2c+)
- **Real shadow**: IBus/Fcitx5/IMK create an `ENGINE` session alongside, compare commands per key with
  the old code (`TEXTVN_SESSION_SHADOW`), reach 0 mismatches on e2e, then turn it on by default; TSF
  uses `Session::with_engine` directly.
- **Performance**: `ime_session_event` snapshots the session to roll back on buffer overflow. With an
  engine that clones the engine on every key, which must be measured against the P0-6 §9 budget
  (`session_event` p99 ≤ `ime_key` p99 + 10 µs) before turning it on by default.
- Then: `Ghost` (SF-4) and assistant (SF-5) commands from `Session::event`.
- Assistant state in the session: undo lives only until the next key (R-3), Ctrl+Space fixes the
  sentence (R2-131), Mode EN does not fix sentences (R2-143), idle timer via `TimerStart`/`Timer`.
  Plus the `corpus/assist` corpus and 3-OS assistant e2e.
