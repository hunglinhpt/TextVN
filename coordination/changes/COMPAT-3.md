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

---

## Vòng 2 (sau review RM v0.2.102, 2026-12-01): các ca phải GÕ THẬT, không chỉ xanh ma trận

Review phát hiện: `gnome-x11` bản đầu chỉ là Xvfb+openbox+gedit (không có GNOME Shell) và
`kde-plasma-wayland` xanh nhưng chưa gõ được phím nào (exit 3 giới hạn). Sửa:

- `gnome-x11`: chạy **GNOME Shell thật** trên Xvfb (`LIBGL_ALWAYS_SOFTWARE=1 gnome-shell --x11`),
  nếu shell headless không lên trong 60s thì fallback openbox và ghi rõ ở log; IBus + gedit.
- `kde-plasma-wayland` → **`kde-plasma-x11`**: Xvfb + `kwin_x11` + Fcitx5 (module fcitx cho
  GTK/Qt) + Kate, phím THẬT qua xdotool (X11 nhận phím ảo ổn định hơn Wayland headless) — cùng
  đủ bộ case gõ/chuyển/Ctrl/Trợ lý/drive_check như các ca X11 khác.

Ma trận pkgs cập nhật (`gnome-shell`, `kwin-x11`, `kate`, `fcitx5-frontend-qt6` — tên gói
đã đối chiếu packages.ubuntu.com noble).

## Round 2 (after the RM v0.2.102 review, 2026-12-01): cases must TYPE FOR REAL, not just be green

Review found: the first `gnome-x11` was only Xvfb+openbox+gedit (no GNOME Shell) and
`kde-plasma-wayland` was green but never received a single keystroke (exit 3 limit). Fixed:

- `gnome-x11`: runs **real GNOME Shell** on Xvfb (`LIBGL_ALWAYS_SOFTWARE=1 gnome-shell --x11`),
  falling back to openbox (logged) if the headless shell does not come up in 60 s; IBus + gedit.
- `kde-plasma-wayland` → **`kde-plasma-x11`**: Xvfb + `kwin_x11` + Fcitx5 (fcitx IM module for
  GTK/Qt) + Kate, REAL keys via xdotool (X11 accepts virtual keys reliably, unlike headless
  Wayland) — same full case suite (typing/toggle/Ctrl/assist/drive_check) as the other X11 cases.

Package list updated (`gnome-shell`, `kwin-x11`, `kate`, `fcitx5-frontend-qt6` — names verified
against packages.ubuntu.com noble).

## Round 3-7 (2026-12-01, CI runs 46590801589 -> 46602796769): tat ca 5 ca desktop deu PASS that

- **gnome-x11**: 6/6 case + toggle Ctrl+Shift + drive_check PASS tren GNOME Shell that (Xvfb,
  `gnome-shell --x11`). Root cause toggle lan dau bi hong: compositor headless co the nuot keyup
  modifier cua lan tap dau -> `toggle_case` khong gia dinh nua ma DOC trang thai that tu
  `state.json` (`global_enabled`) roi tap cho toi khi flip (toi da 4 lan, cach > debounce 250 ms).
- **kde-plasma-x11**: PASS trong session kwin_x11 + Fcitx5. Kate/Qt6 headless tren Xvfb khong
  nap duoc platforminputcontext `fcitx5` lan XIM (plugin co du trong
  `/usr/lib/x86_64-linux-gnu/qt6/plugins/platforminputcontexts/` nhung `/proc/<pid>/maps` khong
  co) — day la gioi han cua Qt/Kate headless, KHONG phai loi TextVN. Script thu lan luot
  `QT_IM_MODULE=fcitx5` roi `xim` (kiem bang maps/context that), neu khong duoc thi fallback
  **mousepad (GTK3, GTK_IM_MODULE=fcitx5)** trong cung session Plasma X11. Ket qua: IM hien
  hanh=textvn, 6/6 case + toggle + Ctrl-tap + tro ly deu PASS (job 142494156381).
- Profile Fcitx5 test: `Items[0]=textvn` (context XIM moi tao nhan ngay textvn, khong phu thuoc
  `fcitx5-remote -s`).
- `type_and_read` X11: click chuot that vao vung soan truoc khi go (kwin_x11 tren Xvfb chi set
  X-focus that sau click).

## HY-GNOME-WL (2026-12-01, nhánh vibe/gnome-wayland → main 64ef375e, run 46623192914)

Thêm ca `gnome-wayland` (mutter headless + IBus + gedit native Wayland + wtype + đọc file sau
Ctrl+S). Kết quả: mutter headless tạo socket wayland-0 OK, engine textvn lên OK, nhưng **wtype
không đưa phím tới gedit even khi CHƯA có IM** (sanity 'abc' → doc 0 byte) ⇒ đúng cơ chế exit 3
+ warning "giới hạn môi trường" (job 142565308031 xanh nhờ exit 3, KHÔNG phải pass gõ thật).
Ghi chú trung thực: GNOME Wayland headless hiện CHƯA gõ thật được phím ảo (mutter headless
không set keyboard focus cho app duy nhất qua wtype). Đề xuất tiếp: thử focus qua
`busctl org.gnome.Shell Eval` nếu chạy đủ gnome-shell headless, hoặc chờ GNOME hỗ trợ headless
tốt hơn; lúc đó xoá exit 3 ở ca này.

## HY-KDE-WL (2026-12-01, nhánh vibe/kde-wayland → main 40c8571b, run 46669989305)

Thêm ca `kde-plasma-wayland` (kwin_wayland headless + Fcitx5 waylandim + mousepad native Wayland +
wtype + đọc file sau Ctrl+S). Kết quả: **exit 3 — giới hạn môi trường thật**: kwin_wayland
(Plasma 5.27 trên noble) không tạo được socket Wayland headless ở cả 3 cú pháp
(`--headless`, `--backend=headless`, `--wayland --backend=headless`) — job 142762186827 xanh
nhờ cơ chế exit 3 + warning, KHÔNG phải pass gõ thật. Ghi chú: cần Plasma 6+ (kwin headless
backend) hoặc chạy trong VM có DRM thật mới kiểm được KDE Wayland; hiện tại KDE Plasma đã
được kiểm gõ thật qua X11 (kde-plasma-x11 PASS thật).
