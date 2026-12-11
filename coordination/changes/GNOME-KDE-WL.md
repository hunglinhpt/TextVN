<!-- TASK: GNOME-WL + KDE-WL · agent: claude-thread-1d7p23 · 2026-12-11 · PR #380 -->
# GNOME-WL / KDE-WL — Gõ thật trên GNOME Wayland và KDE Plasma Wayland trong CI

## VI

**Trước đây.** Hai ca `gnome-wayland` và `kde-plasma-wayland` của job `E2E desktop gõ thật` luôn dừng ở
"giới hạn môi trường" (exit 3): chưa phím nào tới app, kể cả trước khi bật TextVN.

**Nguyên nhân đo được.**
- GNOME: mutter **không cài** giao thức bàn phím ảo `virtual-keyboard-v1` mà `wtype` dùng.
- KDE: `kwin_wayland` 5.27 (Ubuntu noble) không có `--headless` (backend không màn hình là `--virtual`) nên
  không tạo socket; khi đã lên bằng `--virtual`, `wtype` kết nối được nhưng không chữ nào tới app.

**Cách làm.** Phím đi qua kênh riêng của từng compositor — đúng kênh công cụ điều khiển từ xa dùng — bằng
hai helper C cùng một giao thức dòng lệnh (script dùng chung hàm `rd` + `type_and_read`, G22):
- `tools/e2e/mutter-rd-keys.c` — `org.gnome.Mutter.RemoteDesktop` (một phiên sống suốt ca chạy);
  mutter chạy `--headless --no-x11 --virtual-monitor 1280x800`.
- `tools/e2e/kwin-fake-keys.c` — `org_kde_kwin_fake_input` (`keyboard_key`, bản 4); KWin chỉ quảng bá giao
  thức này cho client được phép ⇒ phiên CI đặt `KWIN_WAYLAND_NO_PERMISSION_CHECKS=1`.
Bước kiểm môi trường `abc` chạy **trước** khi chọn engine textvn (đúng nghĩa "chưa có IM").

**Kết quả CI (PR #380).**
| Ca | Kiểm môi trường | Bộ case chung `tools/e2e/typing-cases.txt` |
|---|---|---|
| `gnome-wayland` (mutter 46.2 + IBus + gedit Wayland) | `abc` → `abc` | 6/6 PASS + drive_check |
| `kde-plasma-wayland` (kwin 5.27.11 `--virtual` + Fcitx5 + Mousepad Wayland) | `abc` → `abc` | 6/6 PASS + drive_check |

Hai ca từ nay là **gate thật** (đỏ nếu TextVN gõ sai). Exit 3 vẫn giữ cho trường hợp compositor/kênh phím
không lên — đo trước khi bật TextVN, có cảnh báo, không pass ngầm.

**Sự cố gặp trong lúc làm:** E182 — nguồn apt `packages.microsoft.com` của runner trả 403 làm `apt-get
update` đỏ (issue #383); sửa toàn lớp ở `ci-linux.yml`, `ci-wayland.yml`, `release.yml` + gate `apt-retry`.

**Giới hạn còn lại.** Phím chuyển Ctrl+Shift, giữ Ctrl và Trợ lý chưa chạy trên hai ca Wayland (đang chạy
trên các ca X11). Kênh phím là kênh điều khiển từ xa của compositor, không phải bàn phím vật lý (libinput).

## EN

**Before.** The `gnome-wayland` and `kde-plasma-wayland` cases of the `E2E desktop gõ thật` job always stopped at
"environment limit" (exit 3): no key ever reached the app, even before TextVN was enabled.

**Measured causes.**
- GNOME: mutter does **not implement** the `virtual-keyboard-v1` protocol that `wtype` uses.
- KDE: `kwin_wayland` 5.27 (Ubuntu noble) has no `--headless` (the display-less backend is `--virtual`), so no
  socket appeared; once up with `--virtual`, `wtype` connects but no text reaches the app.

**How.** Keys go through each compositor's own channel — the one remote-control tools use — via two C helpers
sharing one line protocol (the script shares the `rd` + `type_and_read` functions, G22):
- `tools/e2e/mutter-rd-keys.c` — `org.gnome.Mutter.RemoteDesktop` (one session alive for the whole run);
  mutter runs `--headless --no-x11 --virtual-monitor 1280x800`.
- `tools/e2e/kwin-fake-keys.c` — `org_kde_kwin_fake_input` (`keyboard_key`, version 4); KWin only advertises it to
  allowed clients ⇒ the CI session sets `KWIN_WAYLAND_NO_PERMISSION_CHECKS=1`.
The `abc` environment check runs **before** the textvn engine is selected (truly "no IM yet").

**CI results (PR #380).**
| Case | Environment check | Shared cases `tools/e2e/typing-cases.txt` |
|---|---|---|
| `gnome-wayland` (mutter 46.2 + IBus + gedit Wayland) | `abc` → `abc` | 6/6 PASS + drive_check |
| `kde-plasma-wayland` (kwin 5.27.11 `--virtual` + Fcitx5 + Mousepad Wayland) | `abc` → `abc` | 6/6 PASS + drive_check |

Both cases are now **real gates** (red if TextVN types wrong). Exit 3 stays for a compositor/key channel that does
not come up — measured before TextVN is enabled, with a warning, never a silent pass.

**Incident along the way:** E182 — the runner's `packages.microsoft.com` apt source returned 403, failing `apt-get
update` (issue #383); fixed for the whole class in `ci-linux.yml`, `ci-wayland.yml`, `release.yml` + `apt-retry` gate.

**Remaining limits.** Ctrl+Shift toggle, Ctrl hold and the Assistant are not run on the two Wayland cases yet (they
run on the X11 cases). The key channel is the compositor's remote-control channel, not a physical keyboard (libinput).
