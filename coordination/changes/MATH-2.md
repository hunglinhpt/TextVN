# MATH-2 — Phím tắt Math & AltGr đồng nhất 3 OS qua `textvn-session`

## Thay đổi chính
- **Một nguồn xử lý phím tắt Math trong `session/src/pipeline.rs` (G22)**:
  - Thêm `parse_hotkey_combo`, `match_math_hotkey`, `cycle_math_output_mode` (thứ tự `AutoByApp → Normal → Latex → UnicodeMath → Typst → AutoByApp` khớp `tray/src/svc.rs`), `EngineHost::math_hotkey_action`, `EngineHost::try_math_hotkey`, và `Session::math_hotkey_action`.
  - `Ctrl+Shift+M` (`toggle_sticky`/`toggle_math`) và `Ctrl+Alt+M` (`cycle_mode`) + tổ hợp tuỳ chỉnh trong `config.math.hotkeys[]` chạy thống nhất trên Windows TSF, macOS IMK, Linux IBus/Fcitx5/Wayland: chốt từ đang soạn trước khi đổi, cập nhật tuỳ chọn tại chỗ tức thì (hiệu lực ngay cả trên Linux không có tray) và phát `SessionCommand::Ipc(ToggleMath | CycleMathMode)` để tray/menu bar lưu `config.v1.json` và đồng bộ.
  - Từ chối trên ô mật khẩu (`secure`, G8) và phím bơm (`MOD_INJECTED`); bỏ qua `MOD_CAPS`.
- **AltGr Math đầy đủ trên cả 3 OS + hỗ trợ Shift (`±`, `≤`, `≥`) và CapsLock**:
  - `core/src/lib.rs`: cho phép `MOD_CTRL | MOD_ALT | MOD_SHIFT` trong `is_altgr` (trước đây bỏ sót `MOD_SHIFT` khiến `AltGr++`/`<`/`>` không hoạt động) và chuẩn hoá chữ thường `to_ascii_lowercase()` cho CapsLock ON.
  - `session/src/pipeline.rs`: đổi `tsf_math_altgr` → `math_altgr_allowed` và miễn trừ ở cả nhánh Linux và non-Linux của `gated()`; `linux_key_to_engine` dùng `KeyKind::classify_with_mods` để AltGr không khớp trả `ForwardKey` (fail-open).
- **Windows TSF (`adapters/windows-tsf/src/key_event.rs`)**:
  - Tra cứu phím tắt Math qua `Session::math_hotkey_action` thay vì hardcode `0x4D` (hỗ trợ remap `config.math.hotkeys[]`, fallback mặc định chỉ khi borrow bận).
- **macOS IMK & App (`adapters/macos-imk`, `adapters/macos-app`)**:
  - `IpcClient.swift` & `IpcServer.swift` & `AppDelegate.swift`: bổ sung `ToggleMath` / `CycleMathMode` IPC + `AppDelegate.nextMathOutputMode` đồng bộ `config.v1.json` và broadcast `ConfigReload`.
  - `KeyTranslator.swift`: thêm `baseCharacter(for:mods:)` (bỏ Control/Option, giữ Shift) cho AltGr.
  - `TextVNInputController.swift`: thêm `isMathSessionChord` chừa `Ctrl+Shift+M` và `Ctrl+Alt[+Shift]` đi qua `sessionDriver` (fail-open khi không ăn).

## Kiểm chứng
- `session/tests/math_hotkeys_pnb.rs` (8 ca P/N/B trên Linux, TSF, macOS IMK).
- `SessionCutoverTests.swift` (`testMathHotkeysIpcAndSessionRouting`) & `TextVNAppTests.swift` (`testMathOutputModeCycleOrderMatchesSessionAndTray`).
