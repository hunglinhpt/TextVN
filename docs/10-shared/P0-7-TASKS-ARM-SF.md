# P0-7 — TASKS: `textvn-session` + ARM (WBS cho nhiều agent)

> Đọc theo thứ tự: `P0-5-ARM-PLATFORMS-PLAN.md` (vì sao) → `P0-6-SESSION-FRAMEWORK-SPEC.md` (thiết kế)
> → tệp này (việc). Giao nhận việc **bắt buộc** qua `cargo xtask board` (G21, luật R1–R14 ở
> `coordination/README.md`). Trạng thái ĐỘNG (ai giữ, đang làm, xong) nằm trong
> `coordination/board.jsonl`; tệp này chỉ giữ định nghĩa task + ghi chú handoff.
>
> Ước lượng: S ≤ 0,5 ngày · M = 1–2 ngày · L = 3–5 ngày. `Dep` = task phải `done` trên board trước.

## 1. Vai trò

| Vai trò | Ai | Việc |
|---|---|---|
| **Agent task** | bất kỳ agent nhận task qua `board claim` | làm đúng phạm vi task, viết test, mảnh ghi chú `coordination/changes/<TASK>.md`, tự audit, gửi review |
| **Agent review** | agent KHÁC agent task (bắt buộc khác người viết) | chạy audit §4 độc lập, ghi kết quả `board review-done --task <TASK> --msg "PASS/FAIL: …"` |
| **Release manager** | agent giữ `board rm-lock` | gộp mảnh ghi chú, bump version, CHANGELOG/README/report, tag, B7–B9 (G16/G20); một người tại một thời điểm |
| **Chủ repo** | Bui Hung Linh | chốt quyết định mở (P0-6 §11), duyệt ADR |

## 2. Definition of Ready (DoR) — chỉ `claim` khi ĐỦ

> G29: cộng thêm mục tương ứng ở `QUALITY-GATES.md` (R1–R7 · D15–D19 · checklist chuyên gia §3 · audit §7).

- [ ] Mọi `Dep` của task có trạng thái `done` trên board (`cargo xtask board status`), commit `done` đã ở `main`.
- [ ] Đã đọc P0-5, P0-6 (mục liên quan) và thẻ task; hiểu mục **Acceptance**.
- [ ] Các tệp trong **Phạm vi** không bị agent khác giữ chỗ (`board guard <tệp…>` OK) và có thể `reserve`.
- [ ] Biết lệnh kiểm chứng của task chạy được trên máy mình (hoặc ghi rõ "chỉ chạy trên CI", ví dụ runner ARM).
- [ ] Không có quyết định mở chặn task (P0-6 §11) — nếu có: `board notify --to '*'` và chờ chủ repo.
- [ ] Môi trường: `rustc` theo `rust-toolchain.toml`, `cargo xtask preflight` xanh trên `main` hiện tại.
- [ ] Đã `board inbox` + `ack`; không còn thư chưa xử lý liên quan task.

## 3. Definition of Done (DoD) — task chỉ `release --status done` khi ĐỦ

> G29: cộng thêm mục tương ứng ở `QUALITY-GATES.md` (R1–R7 · D15–D19 · checklist chuyên gia §3 · audit §7).

Gồm **DoD 8 mục** của `../01-AGENT-HANDBOOK.md §4`, cộng:

- [ ] D1 Acceptance của thẻ task tick đủ, kèm bằng chứng (lệnh + kết quả rút gọn) trong mục *Ghi chú*.
- [ ] D2 `cargo xtask preflight` 27/27 (homebrew được SKIP local; gồm `regression-index` REG-1 + `eval-leak` RSI-2) trên commit của task.
- [ ] D3 Test hồi quy MỚI cho hành vi mới/đổi (không chỉ sửa test cũ); test đỏ khi đột biến luật chính
      (ghi đột biến đã thử trong *Ghi chú*).
- [ ] D4 Khối `textvn-session`: vết vàng khớp (SF-G1) và một vết cho 3 OS (SF-G2) hoặc khác biệt đã
      ghi trong `corpus/traces/ALLOWED_DIFF.md`.
- [ ] D5 ARM: job CI ARM liên quan xanh (Linux `ubuntu-24.04-arm`/`22.04-arm`, Windows `windows-11-arm`).
- [ ] D6 Hiệu năng: không vượt ngân sách P0-6 §9 trên mọi target có số đo.
- [ ] D7 Dream RSI (G19): savings-rate corpus ≥ baseline, đường nhận mới (nếu có) có hook `accepts`/`chars_saved`.
- [ ] D8 Bảo mật/riêng tư: không log chữ người dùng (G8), ô secure passthrough (S3), không API cấm
      (`cargo xtask hygiene-apis`), `cargo deny check` sạch, `reuse lint` sạch.
- [ ] D9 Tài liệu: spec/ADR liên quan cập nhật; mảnh `coordination/changes/<TASK>.md` (VI + EN 1:1, G18).
- [ ] D10 Mã lỗi mới đã cấp qua `board note "alloc E.."` và ghi vào `docs/specs/project-common-errors.md`.
- [ ] D11 Review bởi agent khác: `review-done … PASS` trên board.
- [ ] D12 CI `main` xanh sau khi push (G13/G17) — đỏ thì task chưa xong.
- [ ] D14 **Tương thích + chống tái diễn** (P0-5 §9b): ma trận Windows/Linux distro/desktop hiện có KHÔNG bị
      thu hẹp; mọi target (x86_64 + ARM) chạy đủ bộ test; mã lỗi đã sửa có test trong `regression-index`.
- [ ] D13 **G22 — không duplicate**: không thêm nghiệp vụ/chữ UI trùng ở `adapters/`, `tray/`, Swift/C; logic chung
      nằm trong `core/`/`textvn-session`/dữ liệu sinh mã; nếu task chạm vào bản sao cũ thì ghi task hợp nhất.

## 4. Audit checklist (agent review chạy ĐỘC LẬP; agent task tự chạy trước)

> G29: cộng thêm mục tương ứng ở `QUALITY-GATES.md` (R1–R7 · D15–D19 · checklist chuyên gia §3 · audit §7).

### 4.1 Đúng (correctness)
- [ ] Mọi luật/ID trong bảng P0-6 §5 của khối liên quan có test và test xanh (liệt kê tên test).
- [ ] Bất biến đầu ra P0-6 §3 (≤ 1 xoá + ≤ 1 commit, commit trước ẩn preedit, đúng một `ForwardKey`/`EatKey`)
      được kiểm bằng test thuộc tính/fuzz ≥ 60 s.
- [ ] Ca biên: chuỗi rỗng, Unicode ngoài BMP, tổ hợp phím chồng (rollover), mất focus giữa từ, reset toolkit,
      caret bị app dời, ô secure, terminal, Mode EN, Math đang mở.
- [ ] Không panic qua FFI (`catch_unwind`), tràn bộ đệm C ABI trả `IME_ERR_BUFFER` và không đổi trạng thái.

### 4.2 Nhất quán 3 OS (parity)
- [ ] Cùng corpus ⇒ cùng chuỗi lệnh trên TSF/IMK/IBus/Fcitx5 (`cargo xtask trace-diff`).
- [ ] Không còn nghiệp vụ trùng ở adapter cho khối đã chuyển (grep từ khoá P0-5 §3.2 trong `adapters/`).
- [ ] UI/settings 3 OS giống nhau (`docs/release/ui-spec.md`) nếu task chạm UI — lấy từ nguồn sinh mã (SF-9),
      không gõ lại chữ/luật ở từng OS (G22).

### 4.3 Bảo mật & riêng tư
- [ ] G8: grep log mới (`log::`, `eprintln!`, `g_debug`, `NSLog`, `print`) không in phím/chữ.
- [ ] IPC: client sandbox không gửi nội dung (E80/E81), pipe sandbox chỉ quyền dữ liệu, xác thực server giữ nguyên.
- [ ] Không crate mới ngoài danh sách `deny.toml`; crate mới = review giấy phép + lý do.
- [ ] Tệp ARM64X forwarder không có mã; `check-pe-imports` đúng machine type từng tệp.

### 4.4 Hiệu năng & Dream RSI
- [ ] `ime_key`/`ime_session_event` p50/p99 trên x86_64 + aarch64 so baseline theo target.
- [ ] 0 cấp phát ở đường nóng KeyDown (bench đếm cấp phát).
- [ ] `dream_rsi_snapshot` corpus: savings-rate, accepts không giảm.

### 4.5 ARM
- [ ] Hash đầu ra replay/Dream RSI giống hệt x86_64.
- [ ] Linux: build C test với `-fsigned-char` và `-funsigned-char` đều xanh.
- [ ] Windows: e2e gõ thật ở tiến trình ARM64, x64 giả lập, x86, AppContainer (ô tìm kiếm Start mô phỏng bằng `sandbox_e2e`).

### 4.6 Phát hành (release manager)
- [ ] Checklist A + B1–B9 (`docs/release/release-process.md`), asset ARM có `.asc` + `.cosign.*`, `SHA256SUMS` ký.
- [ ] `coordination/changes/*.md` đã gộp và xoá; board `rm-unlock` + notify `*`.

## 5. Thẻ task

> Định dạng: **ID · tên (cỡ, Dep)** — Mục tiêu · Phạm vi (tệp giữ chỗ) · Bước · Acceptance · Audit riêng ·
> Ghi chú (agent điền khi handoff/done).

### Luồng A — Linux aarch64

**ARM-L1 · CI Linux trên runner ARM (M, Dep: —)**
- Mục tiêu: `cargo test --workspace`, build adapter IBus/Fcitx5/settings, e2e IBus/Fcitx5, replay 4 adapter,
  `verify` chạy native trên `ubuntu-24.04-arm` và `ubuntu-22.04-arm`.
- Phạm vi: `.github/workflows/ci-linux.yml`.
- Bước: thêm ma trận `runs-on` cho job test/adapter/e2e; cache theo `runner.arch`; timeout riêng ARM.
- Acceptance: run CI trên PR/commit có 3 cột (x86_64, 24.04-arm, 22.04-arm) xanh; log `uname -m` = `aarch64`.
- Audit riêng: không đổi job x86_64 hiện có; không cross-compile.

**ARM-L2 · Gate `char` không dấu (S, Dep: —)**
- Mục tiêu: bắt lỗi `char` có/không dấu trên x86 trước khi lên ARM.
- Phạm vi: `adapters/linux-common/CMakeLists.txt` (hoặc tệp CMake test), `.github/workflows/ci-linux.yml`.
- Bước: target test thứ hai biên dịch với `-funsigned-char -Wsign-compare -Werror`; giữ target mặc định.
- Acceptance: `ctest` xanh với cả hai cờ; đột biến: đổi `(unsigned char)c < 0x20` trong
  `assist_result.c` thành `c < 0x20` ⇒ một trong hai lượt đỏ.

**ARM-L3 · Asset `linux-aarch64` trong release (M, Dep: ARM-L1)**
- Phạm vi: `.github/workflows/release.yml` (job `linux-arm64` mới), `scripts/build-linux.sh` (chỉ nếu cần), `scripts/test-linux-package.sh`.
- Acceptance: release-candidate có `TextVN-<v>-linux-aarch64.tar.gz` + `.asc` + `.cosign.*`, có trong
  `SHA256SUMS.txt`; `test-linux-package.sh` xanh trên runner ARM; `publish` đếm đủ số asset mới.
- Audit riêng: release manager cập nhật con số "34 asset" ở `release-process.md` + README.

**ARM-L4 · E2E 6 distro trên ARM (M, Dep: ARM-L3)**
- Phạm vi: `release.yml`/`ci-linux.yml` (ma trận container), ảnh arm64 của Ubuntu 22.04/24.04, Debian 12,
  Fedora, AlmaLinux 8/9, openSUSE Leap.
- Acceptance: 6/6 container arm64 xanh; ghi distro nào không có ảnh arm64 (nếu có) trong *Ghi chú*.

**ARM-L5 · deb arm64 + AUR aarch64 (S, Dep: ARM-L3)**
- Phạm vi: `.github/workflows/ci-deb.yml`, `packaging/arch/PKGBUILD`, `.SRCINFO`, `.github/workflows/ci-aur.yml`.
- Acceptance: `ci-deb` build `arm64` xanh; `PKGBUILD arch=('x86_64' 'aarch64')` và `.SRCINFO` đồng bộ (R2-120c);
  `makepkg` trong container `archlinuxarm` (nếu chạy được trên runner) hoặc ghi giới hạn.

### Luồng SF — `textvn-session`

**SF-1a · Khung crate `session/` (M, Dep: —)**
- Mục tiêu: crate `textvn-session` (workspace member, `publish = false`, không I/O) với `Session`,
  `SessionEvent`, `SessionCommand`, `Caps` theo P0-6 §3; chưa có logic (trả `ForwardKey`).
- Phạm vi: `session/` (mới), `Cargo.toml` (members), `Cargo.lock`.
- Acceptance: `cargo test -p textvn-session` (test bất biến đầu ra trên session rỗng); `cargo deny check` sạch.

**SF-1b · C ABI `ime_session_*` (M, Dep: SF-1a)**
- Phạm vi: `ffi/src/lib.rs`, `ffi/include/textvn_ffi.h`, `adapters/macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h`, `cli/src/verify.rs`.
- Acceptance: `textvn-cli verify` kiểm sizeof/offset 4 struct mới; test tràn `IME_SESSION_MAX_CMDS`/`ARENA`;
  CI `ci-macos` gate header khớp. **R12**: notify `*` trước khi push (đổi hợp đồng).

**SF-1c · Ghi vết TSF (S, Dep: SF-1a)**
- Phạm vi: `cli/src/replay.rs` (cờ `--trace <dir>`), `corpus/traces/tsf/` (mới).
- Acceptance: `cargo run -p textvn-cli -- replay corpus/shared corpus/win --adapter tsf --trace corpus/traces/tsf` sinh JSONL tất định (chạy 2 lần giống hệt).

**SF-1d · Ghi vết Linux (M, Dep: SF-1a)**
- Phạm vi: `adapters/linux-common/tests/trace_compose.c` (mới), CMake test, `corpus/traces/linux/`.
- Acceptance: `ctest -R trace` sinh vết cho corpus shared; tất định.

**SF-1e · Ghi vết macOS (M, Dep: SF-1a)**
- Phạm vi: `adapters/macos-imk/Tests/…/TraceTests.swift` (mới), `corpus/traces/mac/`; CI `ci-macos.yml`.
- Acceptance: `swift test --filter TraceTests` sinh vết trên runner macOS (arm64).

**SF-1f · `xtask trace-diff` + `ALLOWED_DIFF.md` (S, Dep: SF-1c, SF-1d, SF-1e)**
- Phạm vi: `xtask/src/trace_diff.rs` (mới), `xtask/src/main.rs`, `corpus/traces/ALLOWED_DIFF.md`.
- Acceptance: báo khác biệt 3 adapter theo ca/bước; exit ≠ 0 khi có khác biệt chưa ghi phép; bước mới trong preflight.

**SF-2 · toggle + batch vào session (L, Dep: SF-1b, SF-1f)**
- Phạm vi: `session/src/{toggle,batch}.rs`; adapter: `adapters/windows-tsf/src/compose.rs` (`ModifierToggle`),
  `adapters/linux-common/src/{compose.c,edit_batch.c}`, `adapters/linux-ibus/src/engine.c`,
  `adapters/linux-fcitx5/src/engine.cpp`, `adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift`.
- Bước: viết khối trong session + test luật P0-6 §5 (toggle, batch) → shadow mode trong 3 adapter
  (`TEXTVN_SESSION_SHADOW=1`) → CI 0 lệch → bật mặc định ở bản kế tiếp → xoá mã cũ ở bản sau.
- Acceptance: SF-G1/G2 cho corpus toggle; e2e IBus/Fcitx5/TSF/IMK xanh; shadow 0 lệch.

**SF-3 · compose (L, Dep: SF-2)** — `plan_key`/`lc_plan_key`/`ApplyReplace`/`Marked` → `session/src/compose.rs`; luật P0-6 §5 hàng *compose* + *reset* (R2-171/E78). Acceptance như SF-2 cho toàn corpus.

**SF-4 · ghost (M, Dep: SF-3)** — `update_ghost`/`update_preview`/`updatePredictionPreview` → `session/src/ghost.rs`; giữ R2-134/R2-173/E79. Acceptance: test `r2_173_*` chạy qua session; invariant "chữ mờ = Tab chèn".

**SF-5 · assist (L, Dep: SF-3)** — `assist.rs`/`panel_idle.rs`/`assist_*.c`/`AssistModel.swift` → `session/src/assist.rs`; giữ AS-022/030/050, R2-131/143/154/155, R-3, R-5. Acceptance: corpus `corpus/assist` + e2e trợ lý 3 OS.

**SF-6 · field + ipc (M, Dep: SF-2)** — Linux/mac dùng crate `field-detect` qua FFI; IPC client một bản (`ipc_client.c`, `IpcClient.swift` bị xoá); giữ A7b/R2-110/R2-26/E80/E81. Acceptance: `sandbox_e2e`, e2e IPC 3 OS.

**SF-7 · emoji logic (S, Dep: SF-2)** — chỉ tìm/xếp hạng/MRU; panel vẽ ở adapter.

**SF-9 · UI dùng chung nguyên lý (M, Dep: SF-1a)** — `data/ui/strings.toml`, `data/ui/settings_model.toml`,
`xtask` `gen-ui`/`check-ui`, thay `ABOUT_*` (`tray/src/settings_dialog.rs`), `tv_about_text`
(`settings_model.c`), `AppInfo.swift`, dòng gợi ý Mode trợ lý bằng bản sinh mã (P0-6 §5b). Acceptance:
`check-ui` trong preflight; test `about_text_matches_every_platform` thành test của generator; 0 chuỗi UI gõ tay
trùng nhau giữa 3 OS (grep).

**SF-8 · Gate "nghiệp vụ chỉ trong session" (S, Dep: SF-5, SF-6)** — `xtask hygiene-session` (mới) cảnh báo
khi `adapters/` thêm từ khoá nghiệp vụ (P0-5 §3.2); thêm vào preflight + quy tắc trong `00-WORKFLOW`.

**SF-10 · Session sở hữu engine — chuyển hẳn (cutover) 3 OS (L, Dep: SF-5)** — chủ repo chọn "Session owns
engine" (2026-11-28). Đã có (xem `coordination/changes/SF-5.md` pha 2a–2d.1): `Session::with_engine` (TSF/
LINUX) + `with_engine_imk` (macOS, `RetractPreedit`); C ABI `IME_SCAP_ENGINE`/`POLICY_LINUX`/`POLICY_IMK`/
`IME_SEV_OUTPUT_STRATEGY`; bộ so shadow MỘT nguồn `textvn_session::shadow` + C ABI `ime_shadow_*` (TSF,
IBus/Fcitx5 và macOS dùng chung); session tái tạo từng byte vết vàng TSF 136 · Linux 58 · macOS 58 (`trace-diff`);
shadow engine thật `TEXTVN_SESSION_SHADOW=1` trong IBus/Fcitx5 (`lc_engine_shadow`) và TSF
(`engine_shadow.rs`), gate e2e CHẶT 0 lệch (Xfce/IBus, Notepad/WordPad windows-2022/2025); ngân sách P0-6 §9
`session_event` gate trong `textvn-bench`; shadow IMK kiểm chứng trên CI bằng XCTest `ShadowTests` lái
`handle(NSEvent)` thật (0 lệch, preedit + non_preedit). **Còn lại**: (1) gõ IMK qua IMKServer/TIS thật — runner
`macos-latest` không liệt kê IM bên thứ ba ⇒ cần máy Mac thật/runner tự host (chủ repo: để sau); (2) Ghost (SF-4) + trợ lý
(SF-5: R2-131 Ctrl+Space sửa-rồi-dự-đoán, kiểm câu/tự sửa, timer `TimerStart`/`Timer`) phát lệnh từ
`Session::event` thay vì adapter tự gọi engine cũ; (3) bật mặc định theo P0-6 §6 bước 5 — **chỉ khi shadow 0 lệch
trên toàn bộ e2e + corpus ≥ 1 bản phát hành**, xoá mã cũ ở bản kế tiếp; (4) Fcitx5 chưa có e2e gõ thật (Sway
headless dừng ở giới hạn `wtype`); (5) **XONG (E108)** — `assist.per_app` (chỉ có trong config, không có UI) lệch 3 OS — Windows
so khoá lowercase (`AssistSettings::is_app_disabled`), macOS so nguyên chữ hoa/thường bundle id, Linux bỏ qua hẳn
(IBus không có app id tin được, Fcitx5 có `program()`) ⇒ gom về `is_app_disabled` khi session giữ cài đặt trợ lý.
Acceptance: adapter 3 OS chỉ áp `SessionCommand`, mã compose/cổng cũ bị xoá,
e2e + `trace-diff` xanh.

**SF-11 · Trợ lý trong session — shadow + bật mặc định (L, Dep: SF-10)** — phần còn lại của SF-10 sau mục
2b-1…2b-4 (kiểm câu một nguồn c29f8952, timer + hiện/ẩn de4b5b6e, Mode EN 46db5b7d, tự sửa Mode 2 6d06cca4,
hoàn tác + Ctrl+Space 26bf478b — chi tiết `coordination/changes/SF-10.md`). Phạm vi: (1) **2b-5 shadow Trợ lý** —
bóng session nhận cài đặt Trợ lý + CÙNG bộ kiểm chính tả của OS (`ime_shadow_set_spell_provider`), mã cũ báo
danh sách lỗi (loại, span) lúc timer dừng gõ của nó nhảy, bộ so chung so với lần kiểm của session ⇒ trường lệch
`assist`; rồi bỏ các `note(.feedResync)` của Trợ lý ở macOS khi đã so được; (2) Ctrl+Space khi từ cuối còn đang
soạn (gộp chốt từ + sửa trong một sự kiện, R2-165); (3) **bật mặc định** (P0-6 §6 bước 5, chủ repo 2026-11-29: bằng
chứng IMK = XCTest lái `handle(NSEvent)` trên CI, quyết theo luật 0 lệch trên CI); (4) Fcitx5 e2e gõ thật.
Acceptance: e2e Xfce/IBus + Notepad/WordPad + `ShadowTests` 0 lệch kể cả trường `assist`; preflight + CI 7/7.

**SF-12 · Ánh xạ phím Linux một nguồn (S, Dep: WL-1)** — G22: keysym → `(vk, ch)` đang có 4 bản (IBus
`textvn_ibus_map_key`, Fcitx5 `mapFcitxKey`, `lc_keysym_to_vk_ch` của phím sống Trợ lý — Enter/Tab mang `ch`, thiếu
KP_Tab/ISO_Left_Tab/KP_Space — và `session::xkb` của Wayland). Phạm vi: C ABI `ime_keysym_to_vk_ch(keysym,
toolkit_ch, &vk, &ch)` trên `session::xkb` (luật phím đặc biệt + VK một nguồn; adapter chỉ đưa bảng Unicode của
toolkit — `ibus_keyval_to_unicode`/`Key::keySymToUnicode`, sức mạnh OS); 3 bản C thành lời gọi mỏng/xoá.
Acceptance: test bảng Rust + `test_ibus_keymap`/`test_fcitx5_keymap` giữ nguyên kỳ vọng; e2e IBus/Fcitx5 xanh.

**SF-13 · E115 — Trợ lý Mode 2 tự sửa câu trên Fcitx5/X11 (S, Dep: SF-10)** — e2e `xfce-x11-fcitx5` (Mousepad,
module GTK fcitx): ca Trợ lý chỉ là `::warning E115`. Phạm vi: đọc log cờ `assist autofix: cap_surrounding/valid/
issues` + `D12 mismatch` (CI), sửa gốc ở adapter Fcitx5 (điều kiện surrounding text / thứ tự đo), gỡ ngoại lệ
cảnh báo trong `scripts/e2e-desktop.sh`, đóng E115. Acceptance: ca Trợ lý xfce-x11-fcitx5 PASS chặt; ci-linux xanh.

**SF-14 · Ngữ cảnh câu của Trợ lý trong session IMK (M, Dep: SF-10)** — session IMK reset engine ở mỗi cuối từ
(`imk.commit_marked` ⇒ `engine.reset`) nên câu engine giữ chỉ còn từ đang soạn: Mode 2 ở `.` không có gì để sửa,
Ctrl+Space khi đang soạn bị chặn (sẽ viết hoa sai). Phạm vi: giữ đuôi câu qua cuối từ cho IMK (như TSF/Linux, hoặc
`reset_with_tail`), bỏ chặn IMK trong `ctrl_space_fix_while_composing`, test Mode 2 + Ctrl+Space cho IMK,
`ShadowTests` 0 lệch. Điều kiện trước khi bật mặc định session trên macOS.

**SF-15 · Cutover Linux IBus/Fcitx5 — session điều khiển (L, Dep: SF-13)** — P0-6 §6 bước 5 (v0.2.98 = bản đầu có
shadow đủ trường, 0 lệch e2e + corpus). Adapter C gọi `ime_session_event` và CHỈ thực thi `SessionCommand`
(commit/preedit/xoá/forward/eat/chữ mờ/timer/trợ lý) như `adapters/linux-wayland-im`; mã cũ giữ sau công tắc
`TEXTVN_SESSION_LEGACY=1` một bản rồi xoá (bước 5b); idle poll LOOP-1 (`ime_session_set_idle_poll` + nguồn idle).
Acceptance: e2e xfce-x11 (IBus) + xfce-x11-fcitx5 + tarball 8 distro xanh ở chế độ session; ASan/UBSan xanh.

**SF-15b · Fcitx5 chạy bằng session (M, Dep: SF-13)** — nối `adapters/linux-fcitx5` vào `lc_drive` sau
`TEXTVN_SESSION_DRIVE=1` như IBus (SF-15 1c, ca62bb56): phím/focus/reset/timer/Trợ lý/chế độ; cache surrounding của
Fcitx5 đổi (so text+cursor với lần trước) ⇒ `lc_drive_client_surrounding`; e2e `xfce-x11-fcitx5-drive`.
Acceptance: e2e Fcitx5 X11 ở chế độ session xanh đủ ca (gõ, chuyển, Ctrl tap, Trợ lý + hoàn tác).

**SF-15c · Linux bật session mặc định (M, Dep: SF-15b)** — đảo công tắc: session điều khiển IBus + Fcitx5 mặc định,
mã cũ sau `TEXTVN_SESSION_LEGACY=1` một bản (P0-6 §6 bước 5); ngữ cảnh ô qua `ime_session_set_context`; idle poll
LOOP-1 (`ime_session_set_idle_poll` + timer idle). Acceptance: e2e IBus/Fcitx5 + tarball 8 distro + ASan xanh ở mặc định.

**SF-16 · Cutover macOS IMK — session điều khiển (L, Dep: SF-14)** — `TextVNInputController.handle` thực thi lệnh
session (chiến lược Preedit/BackspaceType/…, `RetractPreedit`, trợ lý, Ctrl tap); mã cũ sau công tắc một bản;
idle poll LOOP-1 trên timer IMK. Acceptance: `ShadowTests`/`TraceTests` chuyển sang khẳng định chữ ra từ session,
`trace-diff` 58/58, ci-macos xanh.

**SF-17 · Cutover Windows TSF — session điều khiển (XL, Dep: SF-15c, SF-19)** — `KeyEditSession`/`edit_session.rs` thực
thi lệnh session trong edit session (đồng bộ/không đồng bộ, CUAS, x86), trợ lý/`PanelIdleSession` + idle poll
LOOP-1; mã cũ sau công tắc một bản. Acceptance: e2e Notepad/WordPad/x86 + assist apps + ARM64 probe xanh.

**SF-17b · TSF: chữ mờ + Trợ lý + timer + IPC từ lệnh session (L, Dep: SF-15c)** — tiếp SF-17a (74179fd3, TSF gõ qua
session sau `TEXTVN_SESSION_DRIVE=1`): Ghost ⇒ overlay chữ mờ; AssistShow/Hide ⇒ overlay bảng (phím overlay ⇒
`AssistAction`); TimerStart/Cancel ⇒ `SetTimer` cửa sổ overlay (idle + LOOP-1 poll); Ipc ⇒ khay (StyleUpdate,
AssistReport); hoàn tác Ctrl+Z + Ctrl+Space theo yêu cầu do session; Math `cursor_left`; TSF có forward bất đồng bộ ⇒
bật `ComposePolicy::TSF.inline_auto_fix` (SF-20), không vá adapter. Acceptance: e2e assist apps (Notepad/WordPad,
`e2e-assist-*.ps1`) xanh ở chế độ session.

**SF-17c · Windows bật session mặc định (M, Dep: SF-17b)** — đảo công tắc như Linux (SF-15c)/macOS: mặc định session,
mã cũ sau `TEXTVN_SESSION_LEGACY=1` một bản; matrix e2e Windows (2022/2025/ARM64, x86, CUAS, Store MSIX) ở chế độ
session. Acceptance: ci-windows + release dry run xanh ở mặc định.

**SF-18 · Session: chọn / bỏ / hoàn tác gợi ý Trợ lý + lưu hồ sơ học của engine trong session (M, Dep: SF-13)** —
phát hiện ở SF-16c: `SessionEvent::AssistAction` đang bị bỏ qua (`_ => {}`) nên chọn gợi ý qua session (IBus
Alt+1..3/bấm chuột của SF-15, bảng ứng viên IMK của SF-16) không làm gì; và engine trong session không có đường lưu
hồ sơ học (`ime_style_profile_persist` chỉ nhận `ime_instance`) ⇒ bật mặc định session sẽ mất dữ liệu học (G19).
Phạm vi: `Select{index}` áp đúng mục đã hiện (xoá span + chèn thay thế, cổng D12 trên `Surrounding` như
`apply_fix`), ghi cặp sửa vào hồ sơ học (`style_note_correction`), nạp lại câu; `Dismiss` ⇒ `AssistHide`; `Undo` ⇒
như hoàn tác bằng Backspace; C ABI `ime_session_style_persist(s, path)` dùng CHUNG thân với
`ime_style_profile_persist` (G22). Acceptance: test session Select/Dismiss/Undo + persist (đột biến bị bắt), Dream
RSI không tụt, IBus/IMK gọi được. **Chặn bật mặc định SF-15/SF-16.**

**SF-19 · Session: Ctrl+Space theo yêu cầu hiện bảng + báo `AssistReport` lên khay (M, Dep: SF-18)** — phát hiện ở
SF-16c khi so mã cũ macOS: (1) Ctrl+Space / Option+Space khi câu có lỗi nhưng không sửa máy móc được và engine
không dự đoán ⇒ mã cũ macOS (`processAssist` on-demand) và TSF (`check_sentence_on_demand` → overlay) HIỆN bảng gợi
ý và ăn phím; session hiện để phím đi thẳng. (2) Mode 2 tự sửa (toast "Đã sửa N lỗi") và bảng theo yêu cầu gửi
`AssistReport { issues ≤ 3, auto_fixed }` lên khay (P4-0 §4.3, chỉ mã lỗi/span/thông điệp engine — D8/S2); session
chưa phát `SessionCommand::Ipc(AssistReport)`. Phạm vi: `pipeline.rs` (on-demand ⇒ `AssistShow` + `EatKey`, nhớ
mục cho `Select`), báo cáo một nguồn (`assist::report_issues`), ô secure không báo (S3); macOS chuyển `IME_SCMD_IPC`
tới `IpcClient`. Acceptance: test session (corpus) on-demand + report, Swift gate so mã cũ. **Chặn bật mặc định
SF-16, cần cho SF-17.**

**SF-20 · Luật E118/E120 vào session (S, Dep: SF-15c)** — G22: hai trường hợp riêng đang nằm trong `lc_drive` (chốt
phím trigger thay vì forward khi hẹn `TIMER_AUTOFIX` — E118; áp tự sửa Mode 2 0 ms ngay trong lô lệnh của cùng phím
— E120) là nghiệp vụ chung. Phạm vi: session tự chốt phím trigger + áp bản sửa 0 ms trong lệnh của chính phím đó khi
adapter khai báo caps "forward bất đồng bộ"; `lc_drive` bỏ hai nhánh riêng; IMK giữ đường timer (forward đồng bộ).
Acceptance: `test_drive` + e2e `xfce-x11*-drive` xanh, test session corpus cho cả hai caps.

**SF-21 · Session: dữ liệu bảng Trợ lý đủ cho overlay TSF (S, Dep: SF-19)** — SF-17b-2 cần vẽ `OverlayView` (câu +
span/loại/thông điệp/gợi ý từng lỗi, tô sáng, ↑/↓) từ lệnh session; `AssistShow` chỉ mang `{text, replace}` ⇒ dựng
lại span ở adapter = trùng nghiệp vụ (G22). Phạm vi: `AssistShow { items, sentence }`, `AssistItem` thêm
`start/end` (ký tự trong `sentence`) + `kind` (`IssueKind::as_str`), dựng MỘT chỗ (`assist::item_from_issue`) từ đúng
tập lỗi đã lọc (idle/on-demand ⇒ chỉ số `Select` khớp); mã hoá C ABI giữ `text	replace` (lc_drive/IMK không đổi).
Acceptance: test session span khớp câu, chỉ số chọn khớp, ô secure không mang câu (S3).

**SF-22 · Session giữ mô hình chữ trước caret cho adapter surrounding bất đồng bộ (M, Dep: SF-20)** — nợ G22 ghi ở
SF-15/SF-20: IBus/Fcitx5 nhận surrounding là cache client gửi TRƯỚC phím (E115) nên `lc_drive` (C) tự giữ mô hình chữ
trước caret (cache + commit + phím in được đã forward − xoá); Wayland (`adapters/linux-wayland-im`) KHÔNG gửi
`Surrounding` cho session ⇒ Trợ lý Mode 2 / hoàn tác / Ctrl+Space chưa từng xác minh được D12 trên Wayland. Phạm vi: bit
năng lực `IME_SCAP_DOC_MODEL` — session giữ mô hình (nền = `Surrounding` của client; cộng Commit, phím in được đã
forward; trừ DeleteBefore; `CaretLeft`/xoá quá phần đã biết ⇒ không biết) và tự dùng làm chữ trước caret trước mỗi
KeyDown/Timer/AssistAction; `lc_drive` bỏ mô hình riêng (chỉ chuyển cache client); Wayland chuyển `SurroundingText`.
TSF/IMK đọc đồng bộ ⇒ không bật. Acceptance: test session (corpus Mode 2 + hoàn tác + Ctrl+Space qua mô hình),
`test_drive` + e2e IBus/Fcitx5 drive xanh, ci-wayland có ca Mode 2 tự sửa.

**SF-23 · Gỡ mã cũ sau công tắc (P0-6 §6 bước 5b) (L, Dep: SF-15c, SF-16, SF-17c + bản phát hành)** — session điều khiển
mặc định đã ship ĐỦ một bản thì xoá đường cũ (G22: hết hai bản nghiệp vụ gõ trong adapter). Chia theo OS vì mốc ship khác:
- **SF-23a · Linux + macOS (Dep: v0.2.100 đã phát hành)** — mặc định từ 0.2.99. IBus/Fcitx5: bỏ nhánh `TEXTVN_SESSION_LEGACY`
  / `TEXTVN_SESSION_SHADOW` trong `adapters/linux-ibus/src/engine.c`, `linux-common/src/{compose,drive}.c` + test
  `test_compose.c`/`test_drive.c` (phần chỉ đường cũ dùng), `scripts/e2e-desktop.sh` (ca legacy); macOS: `TextVNInputController` đường `ime_key` cũ,
  `EngineShadow.swift`/`SessionShadow.swift`, `ShadowTests`/`SessionShadowTests` (chuyển ca còn giá trị sang
  `SessionCutoverTests`). Giữ `ime_*` C ABI cho CLI/replay nếu còn người gọi.
- **SF-23b · Windows TSF (Dep: v0.2.101 đã phát hành)** — mặc định từ 0.2.100: `adapters/windows-tsf/src/{edit_session,lib}.rs`
  đường cũ, `engine_shadow.rs`, nhánh legacy trong `drive.rs`, `test-typing.ps1` Kịch bản 2b, job legacy trong `ci-windows.yml`.
- Sau cả hai: `session/src/shadow.rs` (so bóng) xoá nếu không còn adapter nào dùng; CHANGELOG ghi biến môi trường bị bỏ.
- **Tiến độ + thẻ con (audit dọn mã cũ 2026-11-30, claude-opus-7e41b2d9):**
  - **SF-23a-1 · Linux adapter — XONG** (c282cf03 + E127 d8009cfb, v0.2.101): IBus `engine.c` 1911⇒1056, Fcitx5
    `engine.cpp` 2082⇒1212 dòng; e2e/CI bỏ chế độ bóng.
  - **SF-23a-2 · Thư viện mã cũ `linux-common` (M, Dep: SF-23a-1)** — sau SF-23a-1 không adapter nào gọi 49/63 hàm của
    `compose.c` (1062 dòng: `lc_comp`/`lc_plan`/`lc_key`, Trợ lý mã cũ, `lc_session_shadow`/`lc_engine_shadow`, phím
    chuyển/Ctrl tap) + `lc_compose.h` (484) + `test_compose.c` (1543) + `trace_compose.c` (1428, bước CI `ctest -R
    trace_compose`). Giữ: config/state.json, `lc_selection_slice`, hotkey chuyển mã, `lc_preview_label_gated`,
    `lc_assist_live_key`, `lc_find_settings_binary`. 10 test được REG-1 tham chiếu (R2-55/121/129/131/134/136/155, E62,
    E108 …) — mỗi mã còn ≥ 1 bằng chứng khác; bỏ tham chiếu tới test bị xoá. Vết vàng `corpus/traces/linux` giữ (trace-diff
    so session).
  - **SF-23a-3 · macOS IMK (L, Dep: v0.2.100)** — `TextVNInputController` nhánh mã cũ + `EngineShadow.swift` (239) +
    `SessionShadow.swift` (149) + `ShadowTarget.swift`; ~36 XCTest đặt `sessionDriveDefault = false` (AssistTests 27,
    AssistCapitalizeTests 6, ShadowTests 3) chuyển sang đường session; REG-1: E23, E116, R2-131 trỏ tới test Swift mã cũ ⇒
    trỏ sang test session tương đương trước khi xoá. Chỉ kiểm được trên CI macOS.
  - **SF-23b-1 · Windows TSF adapter — XONG** (claude-opus-7e41b2d9, 2026-12-01; `coordination/changes/SF-23b.md`):
    gỡ `engine_shadow.rs` + móc bóng, `KeyEditSession`/`CtrlTapSession`/`GhostRefreshSession`, bảng Trợ lý + key-up mã cũ;
    `TsfShared::drive` luôn có; `edit_session.rs` 4213⇒3371, `key_event.rs` 1477⇒1172 (−1800 dòng); e2e/CI bỏ Kịch bản 2b +
    chế độ bóng. Kèm **E129** (một đồng hồ `now_ms` cho mọi sự kiện session) + **E130** (G19: TSF học mà không lưu từ
    0.2.100 — drain engine trong session lên khay mỗi 20 phím) + **E131** (session nghe cả key trace sink — Ctrl+Shift ở app
    TSF-aware, tái diễn R17).
  - **SF-23b-2 · Phần thuần mã cũ TSF — XONG** (claude-opus-7e41b2d9, 2026-12-01; `coordination/changes/SF-23b.md`: luật lập kế hoạch sửa câu chuyển sang `session/tests/plan_fix_pnb.rs`, E106 thành test hành vi). Phạm vi ban đầu: `panel_idle`
    (`schedule`/`idle_arms`/`on_timer` + `PanelIdleSession`; `tests/idle_popup_routing.rs`, `tests/panel_idle_1000.rs` — E38,
    E106, R2-154), pipeline câu Trợ lý mã cũ trong `assist.rs` (`after_trigger`, `check_sentence_on_demand`,
    `plan_sentence_auto_fix` + `apply_sentence_auto_fix`/`ApplySentenceFixSession`, `ActiveAssist`/`shared.assist` — E26, E29,
    R2-122/129/131), test `compose.rs` qua re-export session (R2-55, E62, R2-121, R2-128 — chuyển sang `session/tests`).
    Trỏ mã REG-1 sang test session tương đương rồi xoá. Sau đó: `ThreadState::engine` (engine riêng của luồng — Emoji,
    chuyển mã vùng bôi đen, cờ Math) dời vào session (G22).
  - **SF-23c · ABI bóng dùng chung (M, Dep: SF-23a-3; Windows hết dùng từ SF-23b-1)** — `ffi/src/shadow_abi.rs` (401, C ABI `ime_shadow_*` + header
    2 bản + `verify`) và `session/src/shadow.rs` (444) khi không còn adapter nào gọi.
  - **SPK-CLEAN · Spike đã hấp thụ (S)** — `spikes/arm64x-forwarder` đã hấp thụ vào ARM-W2 (`installer/windows/arm64x`) ⇒ xoá
    theo luật spike 5 nếu `spikes.yml` không còn job dùng (113 KB — ưu tiên thấp).
Acceptance: `rg "TEXTVN_SESSION_(LEGACY|SHADOW)"` = 0 ở phạm vi OS của thẻ con; e2e IBus/Fcitx5/Wayland/macOS XCTest
(23a) hoặc ci-windows 2022/2025/ARM64/x86 (23b) xanh; Dream RSI G19 không giảm; REG-1 không mất mã (test của mã cũ
chuyển sang đường session, không xoá).

**QA-PNB · Test dương / âm / biên cho MỌI nghiệp vụ + MỌI mã lỗi đã sửa (L, chủ repo 2026-12-01, chia lô)** — yêu cầu chủ
repo: viết lại test phủ **dương** (đúng việc), **âm** (không làm khi không được phép — ô mật khẩu, tắt tính năng, chord, dữ
liệu hỏng, fail-open) và **biên** (đúng ngưỡng / ±1: thời gian debounce 250 ms, Ctrl tap 400 ms, hoàn tác 5 s, idle 1 s,
nhịp drain 20 phím, trần config 256 KiB, trần selection, độ dài từ/câu, UTF-8/UTF-16 4 byte, tràn số) cho:
(1) nghiệp vụ lõi `core/` (Telex/VNI/VIQR/Simple Telex, dấu, khôi phục EN, gõ tắt, Math, dự đoán, học hồ sơ, Dream RSI),
(2) `textvn-session` (phím chuyển, Ctrl tap, Reset, preedit/commit theo chính sách TSF/IMK/Linux, Trợ lý Mode 1/2, hoàn tác,
D12, timer, doc model), (3) `assist/` (ngữ pháp, chính tả, FP), (4) `config/` + state.json (schema, mặc định, hỏng, per-app),
(5) adapter (TSF/IMK/IBus/Fcitx5/Wayland: cổng ô không nhập chữ, terminal, secure, sink phụ), (6) IPC/khay, (7) cài đặt +
đóng gói. **Mỗi mã trong `regression-index.md`** phải có ≥ 1 test tái hiện đúng kịch bản lỗi (âm) + ca đúng (dương) + biên nếu
lỗi phụ thuộc ngưỡng; mã chỉ có `gate:`/`process:` ⇒ xét bổ sung test đơn vị. Cách làm: theo lô 20–30 mã/lô (E1→E131,
R2-*, R*), mỗi lô một commit + CI xanh; bảng theo dõi `docs/specs/test-matrix-pnb.md` (mã/nghiệp vụ → test P/N/B → trạng
thái). Không đổi hành vi khi viết test — test đỏ = lỗi thật ⇒ mã lỗi mới (G3). Đo: đột biến (mutation) chọn lọc trên luật
then chốt — test phải đỏ khi đảo điều kiện.
  - **Lô 0 — XONG cùng v0.2.102** (claude-opus-7e41b2d9): E129 (đồng hồ: đơn điệu, tăng theo thời gian thật, không nhảy),
    E130 (ma trận phím đếm drain 8 dương / 14 âm, tắt Tự học ⇒ không lưu chữ — chỉ bộ đếm RSI, ô mật khẩu không học, drain
    lặp rỗng + học tiếp), E131 (Ctrl+Shift đúng 1 lần, key-down trùng từ 2 sink + auto-repeat 30 lần, chỉ key trace thấy
    Shift, chord Ctrl+Shift+phím / có Alt không chuyển, preserved Ctrl+Shift+Space không chuyển lần hai, biên debounce
    249/250 ms, biên Ctrl tap 400/401 ms), tiện ích Linux `test_compose.c` (trần selection đúng/±1, emoji 4 byte, config
    đúng 256 KiB / +1 byte / rỗng, state.json hỏng / sai kiểu ⇒ mặc định).

### Luồng W — Windows ARM64

**ARM-W1 · Build DLL/exe `aarch64-pc-windows-msvc` (M, Dep: —)**
- Phạm vi: `build-release.ps1`, `.github/workflows/ci-windows.yml` (job `windows-arm64`, `runs-on: windows-11-arm`).
- Acceptance: `cargo test --workspace` native ARM64 xanh; `textvn-tsf-arm64.dll` + tray/CLI ARM64 build được;
  `check-pe-imports` báo machine ARM64; `.ps1` ASCII-only (G7).

**ARM-W2 · Forwarder ARM64X (M, Dep: ARM-W1)** — gỡ rủi ro trước bằng **SPK-ARM64X** (`spikes/arm64x-forwarder`,
`docs/specs/arm64x-spike.md`): **ĐẠT 2026-11-27** — forwarder trong thư mục per-user nạp đúng DLL đích cho x64 giả lập và
ARM64 native trên `windows-11-arm`; build chéo được trên `windows-2022` (công thức: 2 obj rỗng + 2 import lib `link /lib`).
- Phạm vi: `installer/windows/arm64x/` (mới: `dummy.c`, `tsf_arm64.def`, `tsf_x64.def`), `xtask/src/win_tools.rs`
  (`build-arm64x`, kiểm machine ARM64X trong `check-pe-imports`).
- Acceptance: `cargo xtask build-arm64x` sinh `textvn-tsf.dll` machine ARM64X, chỉ export 4 hàm forwarder, không import CRT.
- Audit riêng: đột biến — đăng ký DLL ARM64 thay forwarder ⇒ e2e app x64 (W5) đỏ.

**ARM-W3 · `register` trên máy ARM64 (M, Dep: ARM-W2)**
- Phạm vi: `cli/src/register.rs`.
- Acceptance: phát hiện máy ARM64 (`IsWow64Process2`); ghi `InprocServer32` = forwarder; ACL AppContainer
  cho 4 DLL; gỡ xoá đủ; test đơn vị cho chọn đường dẫn + test e2e trên `windows-11-arm`.

**ARM-W4 · Bộ cài Inno + portable arm64 (M, Dep: ARM-W3)**
- Phạm vi: `installer/windows/TextVN-setup.iss`, `build-release.ps1`, `installer/windows/tests/*.ps1`.
- Acceptance: `ArchitecturesAllowed=x64compatible arm64`; cài/gỡ thật trên runner ARM (`test-installer.ps1`,
  `test-portable.ps1`); quyết định một bộ cài đa kiến trúc hay riêng (P0-6 §11) ghi ADR.

**ARM-W5 · E2E ma trận tiến trình (L, Dep: ARM-W3)**
- Phạm vi: `tools/win/*.ps1` e2e, `ci-windows.yml`.
- Acceptance: gõ TSF thật xanh ở Notepad (ARM64), một app x64 giả lập, một app x86, `sandbox_e2e` ARM64.

**ARM-W6 · `.msixbundle` x64 + arm64 (L, Dep: ARM-W4)**
- Phạm vi: `tools/win/build-msix.ps1`, `installer/windows/msix/`, `.github/workflows/{release,store-publish}.yml`,
  `tools/release/verify-store-package.sh`, `xtask verify-msix`.
- Acceptance: bundle cùng identity/version; verify từng gói; sideload thử trên runner ARM; Store check mode xanh.

**ARM-W7 · Asset phát hành `windows-arm64` (setup + portable) (M, Dep: ARM-W4)**
- Mục tiêu: release.yml build + publish `TextVN-setup-*-windows-arm64.exe` và
  `TextVN-portable-*-windows-arm64.zip` (ADR-015: mặc định tách gói x64/arm64 khi
  phát hành — review ARM-W4 2026-11-28 chỉ ra release.yml chưa có job này).
- Phạm vi: `.github/workflows/release.yml` (job `windows-arm64` trên `windows-11-arm`,
  mirrors `linux-arm64`), `tools/release/verify-release-assets.sh` (đếm asset mới),
  bảng asset trong `docs/release/release-process.md`.
- Acceptance: release-candidate có đủ setup+portable arm64 + `.asc` + `.cosign.*`,
  nằm trong `SHA256SUMS.txt`; publish đếm đủ số asset mới; audit riêng: cập nhật số
  asset ở release-process.md + README (release manager gộp khi B4).

### Luồng M — macOS Apple Silicon

**ARM-M1 · Gate universal cho mọi binary (S, Dep: —)** — `scripts/build-macos.sh`, `scripts/package-macos-pkg.sh`: mọi Mach-O trong `.app`/`.pkg` phải `arm64 x86_64` (lặp OpenKey #189 ⇒ đỏ).

**ARM-M2 · E2E IMK gõ thật trên runner arm64 (M, Dep: —)** — `ci-macos.yml`: kịch bản gõ vào TextEdit qua IMK (khi runner cho phép quyền accessibility; nếu không, ghi giới hạn + thay bằng test bridge).

**ARM-M3 · Notarization (S, Dep: secrets Apple)** — chờ chủ repo cấp secret.

### Luồng C — tương thích & chống tái diễn (P0-5 §9b)

**REG-1 · Sổ hồi quy + gate (M, Dep: —)** — `xtask/src/regression_index.rs`, `docs/specs/regression-index.md`,
preflight + `repo-hygiene`. Acceptance: mọi mã E/B/R/R2 "đã sửa" map ≥ 1 test/corpus/gate; xoá test của một mã ⇒ đỏ.

**REG-2 · Bù test cho mã cũ thiếu (L, Dep: REG-1)** — liệt kê mã chưa có test, viết corpus/test hồi quy (ưu tiên lỗi gõ 3 OS).

**COMPAT-1 · Windows `windows-2025` + ARM64 (M, Dep: ARM-W1)** — `ci-windows.yml`, `release.yml`: cùng e2e/validation trên
`windows-2022`, `windows-2025`, `windows-11-arm`.

**COMPAT-2 · Mở rộng distro (M, Dep: ARM-L4)** — Ubuntu 24.04/26.04, Debian 13, Fedora 42/43, openSUSE Tumbleweed,
AlmaLinux 10, Mint 22 (+ ảnh arm64) vào E2E container; giữ nguyên 6 distro + 2 smoke hiện có; README cập nhật số họ distro (G18).

**COMPAT-3 · Môi trường desktop (L, Dep: COMPAT-2)** — e2e GNOME Wayland/X11 (IBus), KDE Plasma Wayland (Fcitx5), Xfce X11,
Sway/labwc headless (chuẩn bị WL-1).
  - **Review 2026-12-01 (claude-opus-7e41b2d9, RM v0.2.102) — COMPAT-3 CHƯA đạt, giữ mở:** `d29e3a34` thêm `gnome-x11` nhưng gói là Xvfb + **openbox** + gedit + IBus (không có GNOME Shell/mutter ⇒ là ca IBus + gedit, không phải desktop GNOME); `kde-plasma-wayland` xanh nhưng CHƯA gõ được phím nào (compositor headless không nhận phím ảo ngay cả trước khi có IM ⇒ thoát "giới hạn môi trường" + warning). Còn thiếu: GNOME Shell thật (X11 + Wayland, `gnome-shell --headless`/`mutter --headless`), KDE gõ thật (hoặc kênh phím ảo khác cho KWin), GNOME Wayland. Ghi chú phát hành không được nhận "đã kiểm trên GNOME/KDE".

### Luồng R — Dream RSI 2.0 · vòng lặp · vòng nghiệp vụ (`P0-8-DREAM-RSI-LOOPS.md`)

**RSI-1 · Bench KSR-oracle (M, Dep: —) — ƯU TIÊN CAO** — **ĐẠT 2026-11-28** — hấp thụ spike SPK-RSI vào `tools/bench`
(`dream_rsi_oracle_run`: người dùng oracle Trnka & McCoy chỉ nhận chữ mờ đúng ở ranh giới từ) rồi xoá spike; corpus held-out
dời `tools/bench/eval/`; baseline `perf/baseline-win.json` re-record (KSR 8,6%; bench 5,7%; VI 10,1%; EN 4,4%; nhiễu 33,0/100;
precision@ghost 13,4%; chuỗi nối 2); gate G19c KSR-oracle: KSR tổng/VI/EN giảm, NHIỄU TĂNG, accepts giảm, vi phạm R2-173 hay lệch
đích ⇒ đỏ; đột biến "luôn hiện chữ mờ sai" được đo trong `dream_rsi_gate_duot_bien_ghost_sai` (KSR giảm + noise tăng ⇒ đỏ);
README/dream-rsi.md công bố số trung thực (số cũ 22% thổi phồng 92% Tab sai).

**RSI-7 · Cổng ngôn ngữ cho chữ mờ (M, Dep: RSI-1)** — **ĐẠT 2026-11-28 (một phần acceptance trung thực)** — không gợi ý từ
EN cho tiền tố là âm tiết/tiền tố Việt hợp lệ khi không có ngữ cảnh EN (`predict.rs`: `vn_prefix_possible` + `en_context` qua
`has_en_context`; `restore_en.rs`: chặn hoàn-tiện-prefix EN; hợp đồng 0.2.80 giữ: lời gọi trần permissive). Kết quả bench
RSI-1: KSR-oracle VI 267→267 phím (không giảm ✓), EN 32→32 ✓; nhiễu VI tổng 45,2→33,7/100 (−25% — **không đạt mục tiêu
≥50%**: giả thiết "phần lớn nhiễu là EN" của spike sai tỷ lệ, EN ~25%; cổng chặn 100% nguồn EN tại tiền tố Việt, phần còn lại
là chữ mờ nguồn VN = phạm vi RSI-4). E84 kèm theo: lọc âm tiết VN nhiễm từ EN ngoài từ điển (`gen-vocab` + runtime +
`e84_du_lieu_am_tiet_vn_khong_chua_tu_en_ngoai_tu_dien`).

**SIM-1 · Bộ mô phỏng văn bản dùng chung (S, Dep: —)** — một hàm áp `Action` vào buffer cho test/bench/spike (feature
`sim` của `textvn-core` hoặc crate test-kit), xoá 12 bản sao `apply` (G22). Acceptance: `rg "fn apply\(" core/tests` = 0.

**RSI-2 · Corpus đánh giá tách tập (M, Dep: RSI-1)** — `corpus/eval/` (giấy phép + `REUSE.toml`), `xtask gen-*-phrases` kiểm
chồng lấn = 0. **RSI-3…RSI-6, LOOP-1…LOOP-5, BIZ-1…BIZ-3**: định nghĩa + Dep ở P0-8 §10 (cùng DoR/DoD/audit §2–§4; audit
§4.4 bắt buộc số trước/sau).

### Luồng P — hiệu năng & chung

**PERF-1 · Baseline theo target (M, Dep: ARM-L1, ARM-W1)** — `perf/baseline-<triple>.json`, `xtask/src/preflight.rs` bước 17, `tools/bench`; Acceptance: preflight chọn đúng baseline theo máy; CI so baseline ARM.

**PERF-2 · Tất định đa kiến trúc (S, Dep: ARM-L1)** — `ci-shared.yml`: hash đầu ra replay + Dream RSI x86_64 vs aarch64 giống hệt.

**BOARD-1 · `board` độc lập với build sản phẩm (S, Dep: —)** — E83: `cargo xtask board` biên dịch lại cả workspace nên WIP
hỏng của một agent chặn điều phối của mọi agent. Tách `board` thành binary/crate chỉ phụ thuộc `std` + `serde_json` (không
`textvn-core`), alias `cargo board`. Acceptance: làm hỏng cố ý `core/src/lib.rs` ⇒ `cargo board status` vẫn chạy.

**WL-1 · Backend Wayland input-method-v2 (L, Dep: SF-3, SF-4, quyết định chủ repo)** — `adapters/linux-wayland-im/` (Rust, mới); chỉ wlroots (Sway, labwc, Hyprland); e2e headless Sway trên CI; không thay IBus/Fcitx5 (P0-5 §7.3).

### Luồng U — hợp nhất chữ giao diện về một nguồn (G22, chủ repo 2026-12-06)

Kế hoạch đầy đủ, số liệu, bảng cụm chép tay và quy tắc làm chung: [`UI-STRINGS-PLAN.md`](UI-STRINGS-PLAN.md). Kiểm kê từng
dòng: [`ui-strings-inventory.tsv`](ui-strings-inventory.tsv). Mỗi thẻ một PR; **không tag**, phát hành gộp ở U-12.

**U-0 · 43 chuỗi giống hệt ở nhiều hệ điều hành (S, xong: PR #320, phát hành 0.2.111)** — 156 chỗ dùng chuyển sang hằng sinh mã.

**U-1 · Khung gen-ui (M, Dep: U-0, xong: PR #320)** — escape `\n`/`\\` trong danh mục, chỗ giữ `{ten}` + hàm thay thế 3 ngôn ngữ, đầu ra Rust cho
`windows-tsf`, gate "cùng chữ ở ≥ 2 hệ điều hành" (bỏ dấu/biểu tượng/dấu câu) + đếm chữ không dấu, danh sách miễn nhật ký.

**U-2 · Bài hướng dẫn một nguồn (M, Dep: U-1a)** — `settings_dialog.rs HELP_TEXT`, `AppInfo.swift helpText`, `settings_model.c tv_help_text`.

**U-3 · Cài đặt dùng chung (L, Dep: U-1b)** — gợi ý nút, xác nhận xoá, dòng Dream RSI, lỗi lưu cấu hình, ghi chú gõ tắt/từ điển.

**U-4 · Menu và trạng thái (M, Dep: U-1b)** — khay Windows, thanh menu macOS, IBus, Fcitx5, thông báo bật/tắt Trợ lý và Math & Science.

**U-5 · Chữ chẩn đoán (M, Dep: U-1b)** — hộp kết quả, tóm tắt dán GitHub, báo cáo macOS.

**U-6 · Chữ Bảng Emoji (M, Dep: U-1b,c)** — chân bảng, ô tìm, "không tìm thấy" (Win khay + TSF, macOS IMK, Linux).

**U-7 · Luật gõ tắt không chép ở Swift (M, Dep: —)** — `ConfigModel.swift:42-46` gọi lõi qua C ABI; test P/N/B Rust + Swift.

**U-8 · Cửa sổ Cài đặt Linux một nguồn (L, Dep: U-3)** — hợp nhất `settings_window.c` và `settings_window_gtk3.c` (ADR).

**U-9 · Chữ chỉ có ở một hệ điều hành (L, Dep: U-1)** — cài đặt/đăng ký TSF/Store/gỡ cài đặt macOS/quyền; chia nhỏ theo tệp.

**U-10 · Nút Mặc định giữ mặc định công ty (M, Dep: —)** — xoá khoá thay vì ghi mặc định sản phẩm; `SettingsDoc::reset_keys`.

**U-11 · Tài liệu nghiệp vụ (S, Dep: mọi thẻ)** — `P0-6` §5b, `ui-spec.md`, bảng parity, `DOC-STYLE.md`, `regression-index.md`, mã lỗi.

**U-12 · Ảnh, preflight, phát hành 0.2.111 (M, Dep: mọi thẻ)** — ảnh ≥ 2 DPI, chụp lại ảnh tài liệu, release gộp theo G20/G23.

## 6. Thứ tự gợi ý cho nhiều agent song song

```
Tuần 1:  ARM-L1 ─┬─ ARM-L2           SF-1a ─┬─ SF-1b
                  └─ (PERF-2)                ├─ SF-1c ─┐
                                             ├─ SF-1d ─┼─ SF-1f
                                             └─ SF-1e ─┘
Tuần 2:  ARM-L3 → ARM-L4, ARM-L5     SF-2           ARM-W1 → ARM-W2
Tuần 3+: ARM-W3 → ARM-W4/W5 → ARM-W6 SF-3 → SF-4, SF-5, SF-6, SF-7 → SF-8      ARM-M1/M2
```

Tệp "nóng" dễ đụng nhau — giữ chỗ trước, làm ngắn, nhả sớm: `Cargo.toml`, `Cargo.lock`,
`ffi/include/textvn_ffi.h`, `.github/workflows/*.yml`, `build-release.ps1`, `cli/src/replay.rs`.

## 7. Ghi chú task (agent điền khi handoff / done)

| Task | Agent | Ngày | Ghi chú (nhánh/commit, bằng chứng acceptance, đột biến đã thử, việc còn lại) |
|---|---|---|---|
| LOOP-2 | antigravity-gemini-37c7c6bc | 2026-11-28 | 662f4450: `PrefixTable` top-K dựng lúc runtime (OnceLock, `heavy_top_k` 2–5 ký tự) trong `core/src/post/predict.rs`; prefix 'con' 94,0µs→0,55µs (~171×), 'phát' 12,2→1,5µs, 'the' 5,9→0,7µs; parity 100% + dream_rsi_100 12/12 giữ nguyên; chi tiết `coordination/changes/LOOP-2.md` |
| ARM-W2 | antigravity-gemini-37c7c6bc | 2026-11-28 | 62d5abc6 + fix G13 793c3b1c: `cd /d "\\?\…"` từ `fs::canonicalize` làm cmd chết "cannot find the path" ⇒ `strip_win_verbatim` + `pick_arm64_vcvars_arch` (Hostarm64 probe, fallback x64_arm64); đột biến: đăng ký DLL ARM64 thay forwarder ⇒ e2e x64 đỏ (W5 sẽ gate) |
| ARM-W3 | antigravity-gemini-37c7c6bc | 2026-11-28 | ea46fd46: IsWow64Process2 dynamic (E65), InprocServer32=forwarder, ACL AppContainer 4 DLL, 70/70 test cli + mutation kill; fix clippy Linux dead_code lần 2 |
| ARM-W4 | antigravity-gemini-37c7c6bc | 2026-11-28 | a18c102f: ADR-015 (bộ cài đa kiến trúc `/DTargetArch`), build-release.ps1 `-Arch arm64`, test-installer/test-portable trên windows-11-arm, 4 DLL (ARM64+x64+x86+ARM64X forwarder); fix sau review: G13 build-arm64x (793c3b1c verbatim `\\?\` + fallback vcvars) và E89 focus runner ARM64 (thang 4 mức + click-edit) |
| ARM-L3 | antigravity-gemini-37c7c6bc | 2026-11-28 | a69ecbb8: release.yml job `linux-arm64` (ubuntu-24.04-arm) — release-candidate workflow_dispatch 46105359318 4/4 xanh (job aarch64 + artifact release-linux-arm64); publish đếm đủ asset mới |
| ARM-L4 | antigravity-gemini-37c7c6bc | 2026-11-28 | 9cfb23d8: ma trận 6 container arm64 (AlmaLinux 8/9, openSUSE 15.6, Ubuntu 22.04, Debian 12, Fedora 41) trong release.yml + publish.needs; validate lần kế của release-candidate (B4b) |
| ARM-L5 | antigravity-gemini-37c7c6bc | 2026-11-28 | f890f364: ci-deb ma trận amd64+arm64 (debian:trixie), PKGBUILD/.SRCINFO `aarch64` (R2-120c); ci-aur ghi giới hạn makepkg arm64 trong container archlinuxarm (không có ảnh chính thức trên runner) |
| PERF-1 | antigravity-gemini-37c7c6bc | 2026-11-28 | 1ff8a113 + fix R2-176 sau review: xoá 5 baseline số liệu giả (chỉ còn baseline-win.json canonical), provenance `triple`+`run` bắt buộc khi check (`validate_baseline`), thiếu baseline đúng arch ⇒ SKIP có cảnh báo, CI `write --auto` + artifact 4 runner — số thật commit ở vòng kế |
| PERF-2 | antigravity-gemini-37c7c6bc | 2026-11-28 | cdd7102a: ci-shared job `determinism-measure` (x86_64/aarch64) + `determinism-compare` sha256 5 tệp replay + Dream RSI — hash giống hệt ⇒ gate |
| COMPAT-1 | antigravity-gemini-37c7c6bc | 2026-11-28 | 079188d9: ci-windows ma trận windows-2022 + windows-2025 (+windows-11-arm), release.yml thêm windows-2025-e2e; giữ nguyên job x86_64 hiện có |
| BIZ-1 | antigravity-gemini-37c7c6bc | 2026-11-28 | `xtask quality-score [--write]` + preflight bước `quality` (28) + `perf/quality/`; hấp thụ bản nháp mồ côi (notify trước); KSR 7,3% khớp RSI-2; đột biến gỡ `rsi_noise` khỏi direction ⇒ test đỏ; BIZ-2/3 kế tiếp; dòng B4b `--write` do rm-lock thêm vào release-process.md ở v0.2.97 |
