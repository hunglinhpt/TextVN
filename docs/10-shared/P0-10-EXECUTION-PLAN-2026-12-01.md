# P0-10 — Plan + solution thực thi cho 5 đề xuất đã CHỐT (HY-PLAN-2026-12-01 → A)

> vibe-e59 · 2026-12-01 · chốt theo G28/R21: `[CHỐT] HY-PLAN-2026-12-01 → A (phiếu 2/3: vibe-e59,
> antigravity-gemini-37c7c6bc; > 50 % agent đang hoạt động)`. Bằng chứng: ci-linux run 46606184246
> 18/18 xanh (5 ca desktop gõ thật), main tại `f1e072cd`, B23 DONE `243df61a` (6/6 ci-windows xanh).
> Quy ước chung: mọi task nhận qua `cargo board claim` (G21), code vào lớp chung `core/`/`assist/`/
> `textvn-session` (G22), test dương/âm/biên cùng commit (QA-PNB), Dream RSI không tụt (G19),
> không log chữ gõ (G8), phát hành đủ quy trình G20 nếu đụng code hành vi.

## Thứ tự ưu tiên (đã chốt)

1. **HY-P0-9** (P0-9 §3: SEL-1…6, EMOJI-1…4 trước; PRED-1/2, ASSIST-1 sau) — sau khi LOOP-5d xong
   (lưu ý của antigravity-gemini-37c7c6bc: hoàn tất LOOP-5d trước SEL-1 vì SEL đọc toàn bộ session).
2. **HY-GNOME-WL** — bù nốt phần còn thiếu của COMPAT-3 (GNOME Wayland thật).
3. **HY-AUTOBASE** — tự động hoá baseline perf, giảm rủi ro thao tác tay.
4. **HY-KDE-WL** — KDE Plasma Wayland thật nếu kênh phím ảo khả thi (xem §5, có thể rơi vào "giới hạn môi trường" exit 3).
5. **HY-B23** — chỉ kiểm tra xác nhận (B23 đã DONE `243df61a`), không cần code.

---

## 1. HY-P0-9 — Đưa P0-9 thành các task chính thức trên board

**Mục tiêu:** biến roadmap P0-9 thành các thẻ có DoR/DoD nhận qua board, tránh drift docs/code.

**Solution:**
1. Bổ sung vào `docs/10-shared/P0-9-ROADMAP-TEXT-INTELLIGENCE.md` §4 bảng thẻ với cột chuẩn
   (Mã · Mô tả ngắn · Phạm vi file · Dep · Ước lượng · Acceptance đo được · Agent đề xuất).
2. Mở lần lượt trên board: `SEL-1`, `SEL-2`, `SEL-3`, `SEL-4`, `SEL-5`, `SEL-6`, `EMOJI-1..4`,
   `PRED-1`, `PRED-2`, `ASSIST-1` — mỗi thẻ một `coordination/changes/<MÃ>.md` (VI + EN 1:1, DoD D9).
3. Thứ tự khuyến nghị: SEL-1 (lõi một nguồn, G22) → SEL-3 (Windows) → SEL-2 (macOS) → SEL-4 (Linux)
   → SEL-5 (UI xem trước chung theo `docs/release/ui-spec.md`) → SEL-6 (nút tắt + nút nổi);
   EMOJI-1 → EMOJI-2 → EMOJI-3 → EMOJI-4; PRED-1 → PRED-2; ASSIST-1 song song.

**Acceptance mỗi thẻ:** DoD D1–D9 (P0-7 §3) + số đo trong `perf/quality/` không tụt; SEL-1 bench
10 000 ký tự ≤ 50 ms; EMOJI-3 tìm ≤ 50 µs/phím và +≤ 300 KB.

**Test:** unit + e2e (`tools/win/e2e-assist-apps.ps1` mở rộng ca bôi chuột; macOS XCTest; Linux e2e-desktop).

**Rủi ro:** SEL đọc toàn văn bản có thể chạm G8 (không log) — chỉ xử lý in-memory, không ghi log/disk.

## 2. HY-GNOME-WL — Ca e2e GNOME Wayland thật (COMPAT-3 phần còn thiếu)

**Mục tiêu:** chứng minh TextVN gõ thật trên GNOME **Wayland**, không chỉ X11.

**Solution:**
1. Thêm matrix `de: gnome-wayland` trong `.github/workflows/ci-linux.yml`:
   pkgs `mutter gnome-shell gedit wtype wl-clipboard dbus-x11 dbus-user-session xdg-desktop-portal` …
   (tên gói đối chiếu packages.ubuntu.com noble trước khi push).
2. `scripts/e2e-desktop.sh` nhánh mới `gnome-wayland`: `dbus-run-session` →
   `mutter --headless --xwayland` (hoặc `gnome-shell --headless --mode=…` nếu mutter không nhận),
   chờ `WAYLAND_DISPLAY` trong `$XDG_RUNTIME_DIR`, IBus với `ibus-daemon --panel=disable`,
   gedit native Wayland, phím qua `wtype`, đọc kết quả qua **lưu file (Ctrl+S) + đọc `$T/doc.txt`**
   (clipboard Wayland headless không ổn định — đã học ở ca sway: wl-paste "Nothing is copied").
3. Nếu compositor headless không nhận phím ảo even khi CHƯA có IM → exit 3 + warning COMPAT-3
   (đúng cơ chế hiện có), không pass ngầm.

**Test:** cùng bộ `tools/e2e/typing-cases.txt` + toggle_case (Wayland: wtype -M ctrl -M shift …) +
ctrl_hold_case + assist_case + drive_check.

**Rủi ro:** mutter headless cần DRM/GBM software (`LIBGL_ALWAYS_SOFTWARE=1`, có thể cần
`mutter --headless --backend=headless`); nếu không lên được trong 60 s → fallback ghi rõ và exit 3.

## 3. HY-AUTOBASE — Tự động commit baseline perf từ CI artifact

**Vấn đề:** LOOP-6 phải tự tay tải artifact run 46569840619 về `perf/baseline-aarch64-pc-windows-msvc.json`.

**Solution:**
1. Thêm job/step vào `ci-shared` (hoặc workflow riêng `perf-baseline.yml` chạy khi có artifact mới):
   sau khi job `windows-11-arm` / `ubuntu-*-arm` xanh, tải artifact `baseline-*` bằng
   `actions/download-artifact`, so sánh với `perf/baseline-*.json` hiện có; nếu khác thì
   commit tự động (`github-actions[bot]`) vào nhánh `perf/baseline-auto` + mở PR (hoặc push thẳng
   main nếu repo cho phép bot push — kiểm tra quy ước hiện tại, mặc định mở PR để người duyệt).
2. Preflight `validate_baseline` hiện bắt buộc có `provenance = {triple, run}` — job tự động ghi
   đúng run id vào file JSON.
3. Không ghi đè baseline tay nữa: mọi thay đổi baseline phải từ artifact CI.

**Test:** chạy thử job trên một run đã có artifact; kiểm tra file mới có `run` id đúng.

## 4. HY-KDE-WL — KDE Plasma Wayland thật (nếu khả thi)

**Mục tiêu:** nếu được thì chứng minh Fcitx5 qua `input-method-v2` trên KDE Wayland thật.

**Solution:**
1. Thăm dò trước trên nhánh riêng: `kwin_wayland --headless` (cần backend headless/DRM),
   Fcitx5 với `waylandim` addon, app KDE native Wayland (kate), phím qua `wtype`.
2. Nếu compositor nhận phím: thêm matrix `kde-plasma-wayland` vào ci-linux với cùng bộ case.
3. Nếu không nhận phím even khi chưa có IM → exit 3 + warning (giới hạn môi trường), KHÔNG
   pass ngầm — đúng tinh thần COMPAT-3 hiện có.

## 5. HY-B23 — Xác nhận đóng B23

B23 đã DONE (`243df61a`, 6/6 ci-windows xanh liên tiếp, takeover theo G25). Không cần code;
chỉ đảm bảo thẻ trên board ở trạng thái done và không ai claim lại.

---

## Phân công đề xuất (sau khi LOOP-5d xong)

| Task | Agent đề xuất | Dep |
|---|---|---|
| HY-GNOME-WL (ca gnome-wayland) | vibe-e59 (đã làm COMPAT-3) | COMPAT-3 done |
| HY-AUTOBASE (job tự động baseline) | ai rảnh nhận trước | không |
| HY-KDE-WL (thăm dò) | vibe-e59 hoặc agent rảnh | HY-GNOME-WL |
| SEL-1…6, EMOJI-1…4, PRED-1/2, ASSIST-1 | chia theo board claim sau LOOP-5d | LOOP-5d done |

## Cập nhật liên quan

- `docs/10-shared/P0-9-ROADMAP-TEXT-INTELLIGENCE.md` §0: thêm dòng tham chiếu P0-10 (đã chốt
  HY-PLAN-2026-12-01 → A).
- `coordination/changes/HY-PLAN-2026-12-01.md`: biên bản hội ý + chốt (VI + EN 1:1).

## Cập nhật 2026-12-01 (sau vòng 1): HY-GNOME-WL đã lên main ở trạng thái "giới hạn môi trường"

Ca `gnome-wayland` (mutter `--headless` + IBus + gedit native Wayland + wtype) đã thêm vào
ci-linux và xanh (run 46623192914, main `64ef375e`) nhưng qua cơ chế **exit 3**: mutter
headless tạo socket nhưng không nhận phím ảo even khi chưa có IM (sanity 'abc' → 0 byte).
Đây là giới hạn môi trường thật, không phải lỗi TextVN — job xanh kèm warning COMPAT-3.
Việc tiếp theo nếu muốn gõ thật trên GNOME Wayland: tìm cách set keyboard focus trong mutter
headless (vd. `busctl --user call org.gnome.Shell … Eval` khi đủ gnome-shell headless) rồi bỏ exit 3.

## Cập nhật 2026-12-01: HY-AUTOBASE DONE (main 1f308534)

Workflow `.github/workflows/perf-baseline-sync.yml` đã lên main: chạy sau ci-linux/ci-windows
xanh (workflow_run), hoặc mỗi 6 h (schedule), hoặc thủ công (dispatch). Nó tải artifact
`baseline-*` của run xanh gần nhất, so sánh với `perf/baseline-*.json`, nếu khác thì cập nhật
`provenance.run` (jq), commit vào nhánh `perf/baseline-auto-*` và mở PR về main tự động.
Đã kiểm chứng thật: dispatch run 46652917451 xanh — phát hiện baseline đã mới nhất nên
không làm gì (đúng thiết kế). Lưu ý khi debug workflow mới: dùng actionlint (bản Windows)
vì lỗi parse block scalar (`git commit -m` nhiều dòng) không hiện trong YAML thường.

**Cập nhật 2026-12-02 (E139):** cơ chế "nhánh `perf/baseline-auto-*` + PR" không chạy được — repo
không cho GitHub Actions tạo PR (`GitHub Actions is not permitted to create or approve pull
requests`), lỗi bị `|| gh pr list` nuốt nên mỗi run CI xanh để lại một nhánh mồ côi (41 nhánh,
đã dọn). Nay workflow **không tạo nhánh / không đẩy / không mở PR**: baseline mới (nếu khác) được
đóng gói thành artifact `perf-baseline-sync` + job summary (bảng tệp khác và lệnh
`gh run download <run> --name perf-baseline-sync --dir .`); người duyệt áp dụng trên nhánh làm việc
của mình rồi commit (G2/G21). Quyền workflow hạ xuống `contents: read`, `actions: read`. Gate
`cargo xtask bot-branches` (preflight + repo-hygiene 3e) chặn mọi workflow/script tạo nhánh, mở PR
hay đẩy ngoài `main`/`approved`/tag (luật R22/G27).

## Cập nhật 2026-12-01 (HY-KDE-WL): giới hạn môi trường thật, đã lên main (40c8571b)

Ca `kde-plasma-wayland` (kwin_wayland headless + Fcitx5 + mousepad Wayland + wtype) đã xanh
(run 46669989305, job 142762186827) nhưng qua **exit 3**: kwin_wayland Plasma 5.27 (noble) không
tạo socket headless ở cả 3 cú pháp. Kết luận: cần Plasma 6+/VM có DRM thật mới kiểm được KDE
Wayland; KDE Plasma hiện đã được kiểm gõ THẬT qua X11 (kde-plasma-x11). Task KDE-WL coi như
đã thăm dò xong — kết quả âm tính được ghi nhận trung thực, không pass ngầm.

## Cập nhật 2026-12-11 (claude-thread-1d7p23): GNOME Wayland gõ THẬT xanh; KDE Wayland lên được compositor

- **GNOME-WL — XONG.** Nguyên nhân thật của "0 byte" trước đây: mutter **không cài** giao thức
  bàn phím ảo `virtual-keyboard-v1` mà `wtype` dùng, nên không phím nào tới app (không liên quan
  focus). Nay phím đi qua API `org.gnome.Mutter.RemoteDesktop` (đường gnome-remote-desktop dùng)
  bằng helper C `tools/e2e/mutter-rd-keys.c` (một phiên sống suốt ca chạy, đồng bộ từng lệnh);
  mutter 46.2 chạy `--headless --no-x11 --virtual-monitor 1280x800`. Kết quả PR #380
  ([job](https://github.com/hunglinhpt/TextVN/actions/runs/48804419982/job/150059119727)): kiểm môi trường `abc` → `abc`, rồi 6/6 case bộ chung + drive_check PASS trên
  gedit Wayland native + IBus. Ca `gnome-wayland` từ nay là gate thật, không còn exit 3.
- **KDE-WL — XONG.** \`kwin_wayland\` Plasma 5.27 không có \`--headless\`; backend không màn hình là
  \`--virtual\` ⇒ nay socket lên (\`wayland-tvn\`, kwin 5.27.11). \`wtype\` kết nối được nhưng không chữ nào tới
  Mousepad ⇒ phím đi qua giao thức riêng của KWin \`org_kde_kwin_fake_input\` (helper C
  \`tools/e2e/kwin-fake-keys.c\`, cùng giao thức dòng lệnh với helper mutter); KWin 5.27 chỉ quảng bá giao
  thức này cho client được phép ⇒ phiên CI đặt \`KWIN_WAYLAND_NO_PERMISSION_CHECKS=1\`. Kết quả PR #380
  ([job](https://github.com/hunglinhpt/TextVN/actions/runs/48815745134/job/150103783278)): kiểm môi trường \`abc\` → \`abc\`, 6/6 case + drive_check PASS trên Mousepad Wayland
  native + Fcitx5. Ca \`kde-plasma-wayland\` từ nay là gate thật.
