# WL-2 — IM Wayland theo khay (state.json + IPC) / Wayland IM follows the tray (state.json + IPC)

Agent: claude-opus-c4c5a567 · Mã lỗi / Error code: **E126** · Ngày / Date: 2026-11-30

## VI

**Vấn đề (E126)**: `textvn-wayland-im` (WL-1, Sway/labwc/Hyprland) không đọc khay — tắt tiếng Việt hay tắt Trợ lý ở khay /
bảng cài đặt không có tác dụng; đổi chế độ bằng phím tắt không lưu `state.json` và khay không biết; báo cáo Trợ lý
(`AssistReport`) bị bỏ; `config.json` chỉ đọc một lần lúc khởi động.

**Sửa (một nguồn, G22)**:
- `src/tray.rs` (thuần, test mọi OS): `TraySync` = `textvn_ipc::client::IpcClientState` (CÙNG máy trạng thái của TSF /
  C ABI / IMK) + `state.json` qua `textvn_config::SettingsDoc` (CÙNG nguồn `ime_settings_*`); chỉ phần ĐỔI được đưa vào
  session bằng `SessionEvent::Ipc(ToggleViEn "*" / "assist")` — session là nơi duy nhất quyết định chế độ & Trợ lý.
- `src/wl.rs` (Linux): socket khay theo `resolve_linux_socket_path` (khớp `lc_ipc_resolve_socket_path`), bắt tay
  Hello/Subscribe/GetSnapshot, đọc không chặn trong CÙNG `poll` với fd Wayland, nối lại lũy tiến (`ReconnectBackoff`);
  mỗi giây một `stat` `state.json`/`config.json` + đọc ngay khi có session mới (focus); `ConfigReload` hoặc `config.json`
  đổi ⇒ `Session::configure` (E124).
- `src/apply.rs`: `SessionCommand::ModeIndicator` ⇒ `ImRequest::Mode` (ghi `state.json` `global_enabled` + hấp thụ lần
  ghi + `ToggleViEn "*"` lên khay — như IBus), `SessionCommand::Ipc` ⇒ `ImRequest::Ipc` (gửi khay).
- Kiểm: test `tray.rs` (lần đầu/đổi, IPC StateUpdate/Snapshot/ConfigReload, phím tắt không đẩy ngược, ghi + hấp thụ
  `state.json`, bắt tay 3 frame), `tests/apply.rs::wl2_*`; `cargo check`/clippy `--features wayland --target
  x86_64-unknown-linux-gnu` sạch; e2e ci-wayland: `state.json` tắt Trợ lý ⇒ `tôi tôi đi học.`, tắt tiếng Việt ⇒ phím thô.
- Chưa có e2e khay thật qua socket trên ci-wayland (không có khay GTK trong job) — đường IPC được test thuần
  (`IpcClientState`, bắt tay) + kiểu ở Linux.

## EN

**Problem (E126)**: `textvn-wayland-im` (WL-1, Sway/labwc/Hyprland) did not read the tray — turning Vietnamese or the
assistant off in the tray / settings had no effect; a mode change by hotkey did not save `state.json` and the tray never
learned of it; assistant reports (`AssistReport`) were dropped; `config.json` was read once at startup.

**Fix (one source, G22)**:
- `src/tray.rs` (pure, tested on every OS): `TraySync` = `textvn_ipc::client::IpcClientState` (the SAME state machine as
  TSF / the C ABI / IMK) + `state.json` through `textvn_config::SettingsDoc` (the SAME source as `ime_settings_*`); only
  CHANGES are fed to the session as `SessionEvent::Ipc(ToggleViEn "*" / "assist")` — the session alone decides mode and
  assistant.
- `src/wl.rs` (Linux): tray socket from `resolve_linux_socket_path` (matches `lc_ipc_resolve_socket_path`), Hello/
  Subscribe/GetSnapshot handshake, non-blocking reads in the SAME `poll` as the Wayland fd, exponential reconnect
  (`ReconnectBackoff`); one `stat` of `state.json`/`config.json` per second + an immediate read on every new session
  (focus); `ConfigReload` or a changed `config.json` ⇒ `Session::configure` (E124).
- `src/apply.rs`: `SessionCommand::ModeIndicator` ⇒ `ImRequest::Mode` (write `state.json` `global_enabled` + absorb our own
  write + `ToggleViEn "*"` to the tray — like IBus), `SessionCommand::Ipc` ⇒ `ImRequest::Ipc` (sent to the tray).
- Checks: `tray.rs` tests (first/changed, IPC StateUpdate/Snapshot/ConfigReload, hotkey not pushed back, write + absorb
  `state.json`, 3-frame handshake), `tests/apply.rs::wl2_*`; `cargo check`/clippy `--features wayland --target
  x86_64-unknown-linux-gnu` clean; ci-wayland e2e: `state.json` assistant off ⇒ `tôi tôi đi học.`, Vietnamese off ⇒ raw keys.
- No e2e against a real tray over the socket on ci-wayland yet (no GTK tray in the job) — the IPC path is covered by pure
  tests (`IpcClientState`, handshake) + type-checked on Linux.
