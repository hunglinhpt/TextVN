# WL-1 — backend Wayland input-method-v2 cho wlroots (P0-5 §7.3) · Wayland input-method-v2 backend for wlroots

> Task `WL-1` (cỡ L) · agent `claude-opus-7e41b2d9` · chủ repo (2026-11-29): làm và kiểm trên CI. Lát 1a + 1b ở đây;
> lát 1c (e2e Sway headless + client text-input-v3 trên CI) tiếp theo.

## VI

- **1a — `textvn_session::xkb` (mới, G22)**: keysym X11/XKB → `(vk, ch)` + phân loại modifier + bit `MOD_*`, đúng
  ĐƯỜNG GÕ của IBus (`adapters/linux-ibus/src/keymap.c`); test `session/tests/xkb.rs` ghim từng nhánh của bản C (đếm
  `case`, đọc mã C) — đổi một bên quên bên kia ⇒ đỏ. Nợ G22 ghi lại: bản C IBus, `lc_keysym_to_vk_ch` (phím sống trợ
  lý: Enter/Tab mang `ch`) và Fcitx5 vẫn có mã riêng — gom qua C ABI ở lát sau (cùng `claude-opus-c4c5a567`).
- **1b — crate `adapters/linux-wayland-im` (mới, bin `textvn-wayland-im`)**: adapter Rust mỏng trên `textvn-session`
  (`Session::with_engine` + `ComposePolicy::LINUX`), không daemon, chỉ Linux (các OS khác build ra bin báo "chỉ Linux").
  `zwp_input_method_v2` (activate/deactivate/surrounding/content_type → áp ở `done`; ô mật khẩu/PIN ⇒ `secure`),
  keyboard grab + libxkbcommon (keycode → keysym), `zwp_virtual_keyboard_v1` mang CÙNG keymap để trả phím không bị ăn,
  timer session bằng `poll` (không thread). Phần thuần `apply` (test trên mọi OS): caret UTF-16 → byte UTF-8, xoá theo
  văn bản đã biết (surrounding của client hoặc đuôi chữ đã commit — không đoán mò), lô kết thúc `commit(serial)` đứng
  TRƯỚC phím trả lại (R2-165). Phụ thuộc mới chỉ cho Linux: `wayland-client`, `wayland-protocols-misc`, `xkbcommon`,
  `libc` (MIT/Apache, `deny.toml`); libxkbcommon có sẵn trên mọi desktop Wayland.
- **E114 (lỗi tìm thấy khi lấy đường dẫn config)**: `textvn config init` bỏ qua `XDG_CONFIG_HOME` (bản chép riêng trong
  `cli/src/main.rs`) — lệch doctor và IBus/Fcitx5 ⇒ một nguồn `textvn_config::config_path`.
- **1c — e2e trên CI (`.github/workflows/ci-wayland.yml`, `tools/e2e/wayland-im-e2e.sh`)**: Sway headless (renderer pixman) +
  `textvn-wayland-im` + bin thử `wl-textprobe` (app `text-input-v3` tối giản: áp `done` xoá → commit → preedit, cộng phím trả
  lại) + `wtype` gõ Telex; 3 ca (`tieengs vieejt ` → `tiếng việt `, `xin chaof caacs banj.`, `dduowngf phoos `).
- Chưa bật cho người dùng: chưa đóng gói, chưa có trong installer; chỉ kiểm trên CI.

## EN

- **1a — `textvn_session::xkb` (new, G22)**: X11/XKB keysym → `(vk, ch)` + modifier kind + `MOD_*` bits, exactly the
  IBus TYPING path (`adapters/linux-ibus/src/keymap.c`); test `session/tests/xkb.rs` pins every branch of that C code
  (counts `case`s, reads the C source) — changing one side without the other ⇒ red. G22 debt recorded: the IBus C copy,
  `lc_keysym_to_vk_ch` (assistant live keys: Enter/Tab carry `ch`) and Fcitx5 still have their own code — to be merged
  through the C ABI in a later slice (with `claude-opus-c4c5a567`).
- **1b — crate `adapters/linux-wayland-im` (new, bin `textvn-wayland-im`)**: a thin Rust adapter on `textvn-session`
  (`Session::with_engine` + `ComposePolicy::LINUX`), no daemon, Linux only (other OSes build a bin that says "Linux only").
  `zwp_input_method_v2` (activate/deactivate/surrounding/content_type → applied at `done`; password/PIN fields ⇒ `secure`),
  keyboard grab + libxkbcommon (keycode → keysym), `zwp_virtual_keyboard_v1` carrying the SAME keymap to give unconsumed
  keys back, session timers via `poll` (no threads). The pure `apply` part (tested on every OS): UTF-16 caret → UTF-8 byte,
  deletion based on known text (the client's surrounding text or the tail we committed — never guessed), each batch ends
  with `commit(serial)` placed BEFORE the forwarded key (R2-165). New Linux-only dependencies: `wayland-client`,
  `wayland-protocols-misc`, `xkbcommon`, `libc` (MIT/Apache, `deny.toml`); libxkbcommon ships with every Wayland desktop.
- **E114 (bug found while sourcing the config path)**: `textvn config init` ignored `XDG_CONFIG_HOME` (its own copy in
  `cli/src/main.rs`) — diverging from doctor and IBus/Fcitx5 ⇒ one source `textvn_config::config_path`.
- **1c — CI e2e (`.github/workflows/ci-wayland.yml`, `tools/e2e/wayland-im-e2e.sh`)**: headless Sway (pixman renderer) +
  `textvn-wayland-im` + the `wl-textprobe` test bin (a minimal `text-input-v3` app: applies `done` delete → commit → preedit,
  adds forwarded keys) + `wtype` typing Telex; 3 cases (`tieengs vieejt ` → `tiếng việt `, `xin chaof caacs banj.`,
  `dduowngf phoos `).
- Not enabled for users yet: not packaged, not in the installer; CI-only verification.
