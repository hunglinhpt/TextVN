# SF-23b — Gỡ mã cũ TSF sau công tắc / Remove the legacy TSF path behind the switch

> claude-opus-7e41b2d9 · 2026-12-01 · Dep: SF-17c + v0.2.101 đã phát hành (session điều khiển TSF mặc định đã ship 0.2.100–0.2.101)

## VI

### SF-23b-1 — Windows TSF (adapter) + E129 + E130 + E131
- **Vì sao:** từ 0.2.100 `textvn-session` điều khiển TSF mặc định; đường gõ cũ (`KeyEditSession` + kế hoạch `compose` trong
  adapter, Trợ lý / chữ mờ / Ctrl tap / phím chuyển viết lại trong adapter) chỉ còn sau `TEXTVN_SESSION_LEGACY=1`, cộng hai lớp
  bóng (SF-2 session-shadow, SF-SO `engine_shadow`) so mã cũ với session trên CI. Đã ship đủ hai bản ⇒ bỏ (G22).
- **Gỡ:** `engine_shadow.rs` (429 dòng) + mọi móc `with_engine_shadow`/`shadow_session`/`shadow_mismatches`;
  `KeyEditSession`, `GhostRefreshSession`/`update_ghost`, `CtrlTapSession`/`apply_ctrl_tap_in_context`, `hotkey_fix_sentence`,
  `handle_overlay_key` (bảng Trợ lý mã cũ), nhánh key-up mã cũ, nhánh "Backspace/Esc khi không soạn" của engine luồng;
  `drive.rs` bỏ `enabled_from`/`from_env`/`note_drive_on`. `TsfShared::drive` thành `RefCell<Drive>` (luôn có, không `Option`).
  `edit_session.rs` 4213 ⇒ 3371 dòng, `key_event.rs` 1477 ⇒ 1172; tổng −1800 / +156 dòng.
- **E129 — hai gốc đồng hồ:** phím xuống (`DriveKeySession`), timer và hành động Trợ lý đưa session giờ hệ thống (UNIX ms), còn
  phím nhả + modifier đưa `Instant` tính từ lúc dựng TIP ⇒ session so mốc chéo hai gốc (debounce phím chuyển `try_fire_toggle`,
  hạn hoàn tác). Sửa: MỘT đồng hồ đơn điệu `TsfShared::now_ms()` cho mọi sự kiện (Reset giữ `0` như trước).
- **E130 (G19) — Windows học mà không lưu từ 0.2.100:** drain hồ sơ học (từ hay gõ, cặp sửa, bộ đếm RSI) chỉ có ở mã cũ và đọc
  engine RIÊNG của luồng; khi session điều khiển (mặc định 0.2.100), engine đó không thấy phím ⇒ không gì được gửi lên khay, còn
  engine trong session học nhưng không bao giờ lưu. Linux/macOS không bị (lưu qua `ime_session_style_persist`). Sửa:
  `Drive::style_drain_json` drain engine TRONG session; `DriveKeySession` gửi lên khay (`StyleUpdate`) mỗi 20 phím chữ/Backspace
  (nhịp R2-120h, `counts_for_style_drain`); kết nối sandbox vẫn chỉ gửi bộ đếm RSI (G8).
- **E131 — session không nghe key trace sink (tái diễn R17):** ở app TSF-aware (Word, WordPad) phím tắt đổi bố cục Ctrl+Shift
  của Windows nuốt Shift trước key sink, chỉ `ITfKeyTraceEventSink` thấy; mã cũ cập nhật `ModifierToggle` ở đó, còn session chỉ
  nhận modifier từ key sink ⇒ Ctrl+Shift không chuyển V/E (khi người dùng chưa "Dành Ctrl+Shift cho TextVN"). Sửa: session là máy
  trạng thái Ctrl+Shift / Ctrl tap duy nhất — `observe_key_down` (key sink + key trace) đưa modifier tới session; preserved
  Ctrl+Shift+Space báo session hợp âm; bỏ `TsfShared::modifier_toggle`.
- **e2e/CI:** `test-typing.ps1` bỏ chế độ bóng + dấu "SF-17 session drives TSF" (không còn đường khác để nhầm); `ci-windows.yml`
  bỏ "Kịch bản 2b — portable, mã cũ + bóng". Test nguồn `non_text_focus_gate.rs` (E45/E49/R2-159) neo vào `DriveKeySession::new(`;
  `panel_idle_1000.rs` P0-10 neo vào lịch timer của session; bỏ `moi_phim_go_deu_di_qua_idle_arms` (kiểm call-site mã cũ, không
  thuộc REG-1). Test mới `tests/sf23b_session_only.rs` (E129 ×2, E130, E131, không còn công tắc) + `drive.rs` `e130_*` ×2.
- **Biến môi trường bỏ trên Windows:** `TEXTVN_SESSION_LEGACY`, `TEXTVN_SESSION_SHADOW`, `TEXTVN_SESSION_SHADOW_LOG`,
  `TEXTVN_SESSION_DRIVE` (không còn tác dụng).
- **Chưa trong bước này — SF-23b-2:** phần thuần của mã cũ vẫn còn vì test REG-1 neo vào: lịch idle `panel_idle`
  (`schedule`/`idle_arms`/`on_timer` + `PanelIdleSession`; test `idle_popup_routing.rs`, `panel_idle_1000.rs` — E38, E106,
  R2-154), pipeline câu Trợ lý mã cũ trong `assist.rs` (`after_trigger`, `check_sentence_on_demand`, `plan_sentence_auto_fix` +
  `apply_sentence_auto_fix`/`ApplySentenceFixSession`, bảng `ActiveAssist` — E26, E29, R2-122/129/131), test `compose.rs` qua
  re-export của session (R2-55, E62, R2-121, R2-128). `ThreadState::engine` (engine riêng của luồng) còn phục vụ Emoji, chuyển mã
  vùng bôi đen, cờ Math — G22 tách sau.
- **Kiểm:** `cargo clippy -p textvn-win-tsf --all-targets -D warnings`; `cargo test -p textvn-win-tsf` 136 unit + 25 tích hợp xanh;
  preflight; CI ci-windows (2022/2025, portable + cài đặt, ARM64, x86 — gõ thật ở đường session).

### SF-23b-2 — phần thuần mã cũ TSF (claude-opus-7e41b2d9, 2026-12-01)
- **Gỡ:** lịch dừng gõ của mã cũ `panel_idle.rs` (timer `TIMER_PANEL_IDLE`, `PanelIdleSession`, `register_timer_hwnd`) —
  session tự hẹn `TIMER_IDLE`, TSF nhảy qua `DriveTimerSession`; pipeline câu Trợ lý mã cũ trong `assist.rs`
  (`plan_sentence_auto_fix`, `check_sentence_on_demand`/`_idle`/`_kind`, `after_trigger`, `word_count`,
  `notification_payload`, `remove_auto_capitalize_conflicts`), `edit_session::apply_sentence_auto_fix`; máy trạng thái
  `ModifierToggle` trong `compose.rs` (Ctrl+Shift / Ctrl tap chỉ còn trong session — E131). Bỏ `tests/panel_idle_1000.rs`
  (kiểm một MÔ HÌNH trong tệp test, không phải mã chạy) và các test chỉ phủ mã đã gỡ.
- **Không mất luật (QA-PNB):** luật lập kế hoạch sửa câu chuyển sang nguồn duy nhất — `session/tests/plan_fix_pnb.rs`
  (E26 nhiều lỗi một lần, chỉ sửa phần đuôi, lỗi chỉ-gợi-ý / người dùng chủ động R2-131 kèm gợi ý rỗng / ký tự điều khiển,
  Q-2 L6 giữa đoạn thay không xoá, Q-5 glyph 0, L3 xoá không chèn, biên câu rỗng / lỗi ở ký tự cuối / span vượt câu); E106
  thành test hành vi trong `drive.rs` (session hẹn timer đúng mặc định chung / giá trị cấu hình / không hẹn khi Trợ lý tắt);
  test TSF của mã còn chạy (bảng overlay, hoàn tác 5 s, D12, giữ > 3 lỗi cho "Sửa tất cả") chuyển sang
  `plan_sentence_user_fix` (đường người dùng chủ động còn chạy). REG-1: E26 → session; E38 + R2-154 → luật `idle_arms` một
  nguồn (`session/tests/assist.rs`, `ffi/src/assist_policy_abi.rs`); E106 → `drive.rs`.

## EN

### SF-23b-1 — Windows TSF (adapter) + E129 + E130 + E131
- **Why:** since 0.2.100 `textvn-session` drives TSF by default; the legacy typing path (`KeyEditSession` + in-adapter `compose`
  plans, the assistant / ghost text / Ctrl tap / toggle re-implemented in the adapter) only remained behind
  `TEXTVN_SESSION_LEGACY=1`, plus two shadow layers (SF-2 session-shadow, SF-SO `engine_shadow`) comparing it with the session on
  CI. It has shipped for two full releases ⇒ removed (G22).
- **Removed:** `engine_shadow.rs` (429 lines) + every `with_engine_shadow`/`shadow_session`/`shadow_mismatches` hook;
  `KeyEditSession`, `GhostRefreshSession`/`update_ghost`, `CtrlTapSession`/`apply_ctrl_tap_in_context`, `hotkey_fix_sentence`,
  `handle_overlay_key` (legacy assistant panel), the legacy key-up branch, the per-thread engine's "Backspace/Esc while not
  composing" branch; `drive.rs` drops `enabled_from`/`from_env`/`note_drive_on`. `TsfShared::drive` becomes `RefCell<Drive>`
  (always present, no `Option`). `edit_session.rs` 4213 ⇒ 3371 lines, `key_event.rs` 1477 ⇒ 1172; −1800 / +156 lines overall.
- **E129 — two clock origins:** key-down (`DriveKeySession`), timers and assistant actions gave the session wall-clock time (UNIX
  ms), while key-up + modifiers gave an `Instant` counted from TIP creation ⇒ the session compared timestamps across two origins
  (toggle debounce `try_fire_toggle`, undo window). Fix: ONE monotonic clock `TsfShared::now_ms()` for every event (Reset keeps
  `0` as before).
- **E130 (G19) — Windows learned without saving since 0.2.100:** draining the style profile (frequent words, correction pairs, RSI
  counters) existed only in the legacy path and read the thread's OWN engine; with the session driving (default in 0.2.100) that
  engine never saw keys ⇒ nothing reached the tray, while the engine inside the session learned but was never saved. Linux/macOS
  are not affected (they save through `ime_session_style_persist`). Fix: `Drive::style_drain_json` drains the engine INSIDE the
  session; `DriveKeySession` sends it to the tray (`StyleUpdate`) every 20 letter/Backspace keys (R2-120h cadence,
  `counts_for_style_drain`); sandboxed connections still send only the RSI counters (G8).
- **E131 — the session did not hear the key trace sink (R17 again):** in TSF-aware apps (Word, WordPad) Windows' Ctrl+Shift
  layout hotkey swallows Shift before the key sink and only `ITfKeyTraceEventSink` sees it; the legacy path updated its
  `ModifierToggle` there, while the session only got modifiers from the key sink ⇒ Ctrl+Shift did not switch V/E (when the user
  had not chosen "Reserve Ctrl+Shift for TextVN"). Fix: the session is the only Ctrl+Shift / Ctrl-tap state machine —
  `observe_key_down` (key sink + key trace) sends modifiers to the session; the preserved Ctrl+Shift+Space tells the session about
  the chord; `TsfShared::modifier_toggle` removed.
- **e2e/CI:** `test-typing.ps1` drops the shadow mode + the "SF-17 session drives TSF" marker (there is no other path to mix up
  any more); `ci-windows.yml` drops "Scenario 2b — portable, legacy + shadow". Source test `non_text_focus_gate.rs`
  (E45/E49/R2-159) now anchors on `DriveKeySession::new(`; `panel_idle_1000.rs` P0-10 anchors on the session timer schedule;
  `moi_phim_go_deu_di_qua_idle_arms` removed (it checked a legacy call site, not in REG-1). New tests `tests/sf23b_session_only.rs`
  (E129 ×2, E130, E131, no switches left) + `drive.rs` `e130_*` ×2.
- **Environment variables removed on Windows:** `TEXTVN_SESSION_LEGACY`, `TEXTVN_SESSION_SHADOW`, `TEXTVN_SESSION_SHADOW_LOG`,
  `TEXTVN_SESSION_DRIVE` (no effect any more).
- **Not in this step — SF-23b-2:** the pure parts of the legacy path stay because REG-1 tests anchor on them: the `panel_idle`
  idle schedule (`schedule`/`idle_arms`/`on_timer` + `PanelIdleSession`; tests `idle_popup_routing.rs`, `panel_idle_1000.rs` —
  E38, E106, R2-154), the legacy assistant sentence pipeline in `assist.rs` (`after_trigger`, `check_sentence_on_demand`,
  `plan_sentence_auto_fix` + `apply_sentence_auto_fix`/`ApplySentenceFixSession`, the `ActiveAssist` panel — E26, E29,
  R2-122/129/131), `compose.rs` tests through the session re-exports (R2-55, E62, R2-121, R2-128). `ThreadState::engine` (the
  thread's own engine) still serves the Emoji panel, selection transcoding and Math flags — G22 split later.
- **Checked:** `cargo clippy -p textvn-win-tsf --all-targets -D warnings`; `cargo test -p textvn-win-tsf` 136 unit + 25 integration
  green; preflight; ci-windows CI (2022/2025, portable + installer, ARM64, x86 — real typing on the session path).

### SF-23b-2 — pure leftovers of the legacy TSF path (claude-opus-7e41b2d9, 2026-12-01)
- **Removed:** the legacy idle schedule `panel_idle.rs` (timer `TIMER_PANEL_IDLE`, `PanelIdleSession`,
  `register_timer_hwnd`) — the session arms `TIMER_IDLE` itself and TSF fires it through `DriveTimerSession`; the legacy
  assistant sentence pipeline in `assist.rs` (`plan_sentence_auto_fix`, `check_sentence_on_demand`/`_idle`/`_kind`,
  `after_trigger`, `word_count`, `notification_payload`, `remove_auto_capitalize_conflicts`),
  `edit_session::apply_sentence_auto_fix`; the `ModifierToggle` state machine in `compose.rs` (Ctrl+Shift / Ctrl tap live only
  in the session now — E131). `tests/panel_idle_1000.rs` is gone (it tested a MODEL inside the test file, not running code),
  as are tests that only covered removed code.
- **No rule lost (QA-PNB):** the sentence-fix planning rules moved to the single source — `session/tests/plan_fix_pnb.rs`
  (E26 several errors at once, only the tail is retyped, suggestion-only errors / explicit user action R2-131 with empty /
  control-character suggestions, Q-2 a mid-text L6 is replaced not deleted, Q-5 zero glyphs, L3 deletes without inserting,
  boundaries: empty sentence / error on the last character / span past the sentence); E106 became a behaviour test in
  `drive.rs` (the session arms the timer with the shared default / the configured value / not at all when the assistant is
  off); TSF tests of live code (overlay text, 5 s undo, D12, keeping > 3 errors for "Fix all") now use `plan_sentence_user_fix`
  (the live explicit path). REG-1: E26 → session; E38 + R2-154 → the single-source `idle_arms` rule
  (`session/tests/assist.rs`, `ffi/src/assist_policy_abi.rs`); E106 → `drive.rs`.
