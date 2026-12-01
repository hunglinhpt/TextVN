# COMPAT-3 — Mở rộng ma trận e2e desktop: GNOME X11 + KDE Plasma Wayland

## Tiếng Việt

Bổ sung 2 môi trường desktop vào job `e2e-desktop` của `ci-linux.yml` (ma trận đã có
`xfce-x11`, `xfce-x11-fcitx5`, `sway-wayland`):

- **`gnome-x11`** — Xvfb + openbox (WM nhẹ) + `ibus-daemon` + **gedit** (app GNOME thật),
  cùng bộ case `tools/e2e/typing-cases.txt` + toggle Ctrl+Shift + Ctrl hold + Trợ lý + drive_check.
- **`kde-plasma-wayland`** — `startplasma-wayland` headless + Fcitx5 (input-method-v2) + **Kate**,
  giữ một bàn phím ảo sống suốt phiên (như ca Sway) và kiểm môi trường TRƯỚC khi có IM
  (wtype thô `abc` phải tới app). Runner không có DRM/GPU ⇒ nếu compositor headless không lên
  hoặc phím ảo không tới app thì `exit 3` = **GIỚI HẠN MÔI TRƯỜNG** (đo trước khi TextVN tham
  gia, đúng luật COMPAT-3), job vẫn xanh với warning; lỗi SAU khi có IM vẫn là đỏ thật.

`scripts/e2e-desktop.sh` thêm 2 case tương ứng (cú pháp `bash -n` sạch); step CI đã xử lý
mã 3 chung cho cả ma trận. Không đổi ca hiện có.

Kiểm chứng: `bash -n` OK; CI `ci-linux` job `E2E desktop gõ thật (gnome-x11)` /
`(kde-plasma-wayland)` là gate (xanh thật hoặc warning giới hạn đo được).

## English

Extended the `e2e-desktop` matrix in `ci-linux.yml` (which already has `xfce-x11`,
`xfce-x11-fcitx5`, `sway-wayland`) with 2 more desktop environments:

- **`gnome-x11`** — Xvfb + openbox (light WM) + `ibus-daemon` + **gedit** (real GNOME app),
  same `tools/e2e/typing-cases.txt` suite + Ctrl+Shift toggle + Ctrl hold + assist + drive_check.
- **`kde-plasma-wayland`** — headless `startplasma-wayland` + Fcitx5 (input-method-v2) + **Kate**,
  keeping one virtual keyboard alive for the whole session (like the Sway case) and probing the
  environment BEFORE any IM runs (raw `wtype abc` must reach the app). Runners have no DRM/GPU ⇒
  if the headless compositor does not come up or virtual keys never reach the app, `exit 3` =
  **ENVIRONMENT LIMIT** (measured before TextVN is involved, per COMPAT-3 rules), job stays
  green with a warning; failures AFTER the IM is active are still hard red.

`scripts/e2e-desktop.sh` gained the two cases (`bash -n` clean); the CI step already handles
exit code 3 uniformly across the matrix. Existing cases untouched.

Verification: `bash -n` OK; the `ci-linux` jobs `E2E desktop gõ thật (gnome-x11)` /
`(kde-plasma-wayland)` are the gate (truly green, or a measured environment-limit warning).
