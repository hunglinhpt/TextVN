# Phân phối Linux — kênh, store và auto-update

> Trạng thái 2026-10-18; PPA/OBS/COPR tự động từ 2026-12-20 (§4c). Bổ sung từ yêu cầu "public lên repo/store của các
> distro Linux" với góc nhìn audit + QA: mỗi kênh được đánh giá **theo loại
> ứng dụng** (IME hệ thống) chứ không theo độ nổi tiếng của store.

## 1. Ràng buộc quyết định kênh: TextVN là IME hệ thống

Trên Linux, TextVN **không phải một app tự chứa** — nó là:

- một **IBus engine** (tiến trình riêng, được `ibus-daemon` của HOST spawn qua
  component XML ở `/usr/share/ibus/component/`), và
- một **Fcitx5 addon** (thư viện `.so` được `fcitx5` của HOST nạp từ
  `FCITX_ADDON_DIRS`/libdir hệ thống), và
- một app settings GTK4 (phần duy nhất "bình thường").

Framework IME (ibus-daemon/fcitx5) chạy **trên host**, ngoài sandbox. Kênh
phân phối phải đặt file vào đúng vị trí hệ thống mà host daemon quét.

## 2. Đánh giá từng kênh (audit)

| Kênh | Phán quyết | Lý do (bằng chứng) |
|---|---|---|
| **AUR** (Arch/Manjaro/CachyOS/EndeavourOS…) | ✅ **ĐÃ CHUẨN BỊ** (`packaging/arch/PKGBUILD` + `.SRCINFO`) | Build từ nguồn của tag (chuẩn Arch), cài đúng layout `/usr/{bin,lib,share}` mà install.sh/daemon quét; người dùng Arch cài bằng helper AUR và được cập nhật cùng hệ thống. QA: `ci-aur.yml` chạy **makepkg thật** trong container `archlinux:base-devel` — build, đối chiếu `.SRCINFO`, kiểm đủ file then chốt, khớp version Cargo.toml |
| **Tarball GitHub Release** (mọi distro) | ✅ Hiện hành | `TextVN-<ver>-linux-<arch>.tar.gz` + `install.sh` (per-user/`--system`) + `textvn-portable.sh`; CI Linux cài thử thật với ibus-daemon/fcitx5 thật trước khi phát hành |
| **Debian/Ubuntu official repo** | 🟡 **CHUẨN BỊ XONG — chờ sponsor DD** | `debian/` hoàn chỉnh (control/rules multiarch/changelog/copyright/quilt) + QA `ci-deb.yml` build .deb thật trong container `debian:trixie`; audit deps: cây Linux chỉ cần serde + serde_json (đã có `librust-*-dev`). Lộ trình RFP/ITP → mentors → sponsor + email mẫu cho Debian Input Method Team: [`docs/distros/debian-submission.md`](../distros/debian-submission.md) |
| **PPA (Launchpad)** | ✅ **TỰ ĐỘNG** (`distro-publish.yml`, DIST-PUB-1) — chờ chủ repo đăng ký khoá + tạo PPA (§4c) | Source package vendored cho MỌI series Ubuntu đang hỗ trợ ≥ 24.04 (Launchpad API), ký bằng khoá phát hành `RELEASE_GPG_PRIVATE_KEY` có sẵn trong Actions, dput; 24.04 dùng gói `rustc-1.85` của Ubuntu (rustc mặc định 1.75 quá cũ). Gate: build .deb thật trong `ubuntu:<series>` từ đúng source package trước khi upload |
| **OBS** (build.opensuse.org: openSUSE Tumbleweed/Leap 16, Fedora, Debian 13, Ubuntu 26.04) | ✅ **TỰ ĐỘNG** (`distro-publish.yml`) — chờ secret tài khoản openSUSE (§4c) | Cùng tarball vendored: `.dsc` cho repo Debian/Ubuntu, `packaging/rpm/textvn.spec` cho repo RPM; script tạo project/repo qua REST API, chờ build, đỏ kèm log khi lỗi. OBS ký kho bằng khoá của project (người dùng thêm repo theo trang "Download" của OBS) |
| **Fedora COPR** | ✅ **TỰ ĐỘNG** (`distro-publish.yml`) — chờ secret token COPR (§4c) | SRPM từ `packaging/rpm/textvn.spec` + tarball vendored, 3 bản Fedora mới nhất x86_64 + aarch64; job chờ COPR build xong. COPR ký RPM bằng khoá của project. Token COPR hết hạn sau 180 ngày (job báo lỗi rõ) |
| **Flathub (Flatpak)** | ❌ **KHÔNG PHÙ HỢP** | Flatpak sandbox: một IBus engine trong Flatpak không thể được `ibus-daemon` của host spawn (component ở trong sandbox, host không thấy); Fcitx5 addon `.so` trong Flatpak không thể được `fcitx5` host nạp. Flatpak IME chỉ hoạt động cho app Flatpak khác qua portal — **mọi app host (Chrome, VS Code, GTK thường) sẽ KHÔNG gõ được tiếng Việt**. Các bộ gõ trên Flathub (ví dụ ibus-bogo cũ) hoạt động ở dạng "app ngoài", không phải engine hệ thống |
| **Snap Store** | ❌ KHÔNG PHÙ HỢP (đánh giá lại 2026-12-20, DIST-PUB-1) | Snap strict: engine trong sandbox không được `ibus-daemon`/`fcitx5` của host nạp (cùng lý do Flatpak). Snap `classic` phải qua duyệt tay của Snap Store; [hướng dẫn duyệt classic](https://snapcraft.io/docs/reference/administration/reviewing-classic-confinement-snaps/) không có loại "bộ gõ", còn liệt kê "phụ thuộc chỉ có trên host" và "truy cập đường dẫn cố định" là loại KHÔNG được chấp nhận (cần kiến trúc sư Canonical ngoại lệ). Kỹ thuật: addon Fcitx5 là `.so` nạp vào tiến trình `fcitx5` của host ⇒ build trên base core24 lệch ABI Fcitx5 của distro khác; component IBus phải ghi vào `/usr/share/ibus/component` của host (snap không được ghi). Người dùng Ubuntu đã có PPA |
| **AppImage** | ❌ Không có giá trị thêm | Tarball hiện tại ĐÃ là "chạy ngay" (`textvn-portable.sh`) với cơ chế runtime/env sạch hơn (XDG_RUNTIME_DIR + khôi phục state, xem `textvn-portable.sh`) — AppImage chỉ thêm format không giải được bài toán tích hợp daemon |

**Kết luận**: đầu tư vào **AUR + tarball + PPA + OBS + COPR (và lộ trình Debian)**;
Flathub/Snap/AppImage bị loại có căn cứ (loại ứng dụng), không phải vì bỏ lỡ.

## 3. AUR — nội dung đã chuẩn bị

| File | Vai trò |
|---|---|
| `packaging/arch/PKGBUILD` | Build từ source archive của tag: `cargo build --frozen` (ffi + cli) + cmake 3 adapter; cài layout `/usr` hệ thống; `check()` chạy test `textvn-core` |
| `packaging/arch/.SRCINFO` | Metadata AUR — CI bắt phải khớp `makepkg --printsrcinfo` |
| `.github/workflows/ci-aur.yml` | QA gate: container `archlinux:base-devel`, makepkg thật (user thường, không root), diff `.SRCINFO`, kiểm đủ 10 file then chốt, khớp version Cargo.toml, upload `.pkg` artifact |
| `tools/release/publish-aur.sh` | Đẩy PKGBUILD + .SRCINFO lên `ssh://aur@aur.archlinux.org/textvn.git` (cục bộ: ssh-agent sẵn; CI: secret `AUR_SSH_KEY`) |

### Bước của chủ repo để publish lần đầu (một lần, ~10 phút)

1. Tạo account `aur.archlinux.org` → Profile → **SSH Keys** → add public key.
2. Kích hoạt CI: `gh workflow run ci-aur` (hoặc push đụng `packaging/arch/**`)
   — phải xanh trước khi publish.
3. `./tools/release/publish-aur.sh` — push tự tạo gói `textvn` trên AUR.
4. Kiểm: trang `aur.archlinux.org/packages/textvn` + `paru -Si textvn`.

### Bump PKGBUILD khi phát hành bản mới (B7e)

1. `pkgver` + `sha256sums` (hash **mới** của source archive v<ver> — GitHub
   sinh archive per-tag) trong `PKGBUILD`, regenerate `.SRCINFO`.
2. CI `ci-aur` xanh (makepkg thật đã chạy được).
3. `./tools/release/publish-aur.sh` (từ chối chạy nếu `.SRCINFO`/PKGBUILD lệch
   version Cargo.toml).

## 4. Ma trận auto-update sau release (mục tiêu "release xong store tự có bản mới")

| Nền tảng / kênh | Tự động? | Cơ chế |
|---|---|---|
| Windows — Microsoft Store | ✅ | `store-publish` workflow nộp MSIX (repo variable `STORE_AUTO_PUBLISH` = `draft`/`submit`), Store tự cập nhật user |
| Windows — setup exe / portable | ⚙️ | Người dùng tải lại; bản máy/portable không tự update (thiết kế riêng tư — không mạng) |
| macOS — Homebrew tap | ✅ | `sync-cask.yml` trong tap tự bump cask (verify GPG) mỗi 6 giờ; user `brew upgrade` |
| macOS — `.pkg` | ⚙️ | Tải lại từ release |
| Linux — **AUR** | ✅* | Sau khi owner publish lần đầu: bump PKGBUILD bằng `tools/release/publish-aur.sh` (từ chối lệch version); user update qua `paru`/`yay -Syu` cùng hệ thống. Hoàn toàn tự động khi chủ repo đặt secret `AUR_SSH_KEY` + chạy script ở bước B7e (có thể đưa vào release workflow sau) |
| Linux — **PPA Ubuntu** | ✅ | `distro-publish.yml` tự chạy khi `release-candidate` của tag xanh (§4c); user `sudo add-apt-repository ppa:hunglinhpt/textvn && sudo apt install textvn`, cập nhật cùng `apt upgrade` |
| Linux — **OBS** (openSUSE, Fedora, Debian, Ubuntu) | ✅ | Cùng workflow; user thêm repo theo trang Download của project OBS, cập nhật cùng `zypper up`/`dnf upgrade`/`apt upgrade` |
| Linux — **Fedora COPR** | ✅ | Cùng workflow; user `sudo dnf copr enable hunglinhpt/textvn && sudo dnf install textvn`, cập nhật cùng `dnf upgrade` |
| Linux — Debian/Ubuntu chính thức | ✅** | Sau khi có sponsor DD: bump `debian/changelog` + upload mentors mỗi bản (B7f); Ubuntu tự sync từ Debian theo chu kỳ 6 tháng |
| Linux — tarball | ⚙️ | Cài lại `install.sh` (nâng cấp giữ nguyên cấu hình + manifest dọn residue bản cũ) |

*"Tự động" của AUR/PPA = một lệnh script sau release (CI đã build-verify trước
đó); đẩy thẳng tay qua SSH/AUR hay web không khuyến nghị — mất gate QA.
**Debian chính thức = quy trình sponsor, không phải button.

## 4a. PPA Launchpad — các bước của chủ repo (một lần) + mỗi bản

Nguyên tắc Launchpad: **chỉ nhận source package** — Canonical build hộ trên
máy build **không có Internet** ⇒ crate phải vendored trong source
(`tools/release/prepare-ppa.sh` làm tự động; `.cargo/config.toml` offline chỉ
nằm trong source package, KHÔNG commit vào repo — R2-119).

### a) Một lần (~15 phút, owner thực hiện trên trình duyệt + Ubuntu/WSL)

1. Account `launchpad.net` (dùng chung Ubuntu One SSO).
2. Tạo khóa GPG **trên máy Linux/WSL** (email = email đăng ký Launchpad):
   ```bash
   gpg --full-generate-key          # RSA 4096
   gpg --list-secret-keys --keyid-format LONG
   gpg --keyserver keyserver.ubuntu.com --send-keys <FINGERPRINT>
   ```
   Vào Launchpad → trang cá nhân → **OpenPGP keys** → dán fingerprint → xác
   nhận qua email được ký.
3. Launchpad → **Create a new PPA** → tên `textvn` → địa chỉ
   `ppa:hunglinhpt/textvn`.

### b) Mỗi bản phát hành (B7f)

Tự động bằng `distro-publish.yml` (§4c). Đường tay dự phòng trên Ubuntu/WSL:

```bash
export DEBSIGN_KEYID=<FINGERPRINT>
./tools/release/prepare-ppa.sh --upload noble resolute
```
Script dùng chung `make-source-tarball.sh` + `build-deb-source.sh` với
workflow → ký (`DEBSIGN_KEYID`) → `dput ppa:hunglinhpt/textvn`. CI `ci-deb` phải
xanh trước đó (build .deb thật trong `debian:trixie` qua đúng đường vendor
→ offline → dpkg-buildpackage → kiểm multiarch + lintian).

## 4c. Tự động đẩy lên PPA, OBS, COPR từ GitHub Actions (DIST-PUB-1)

Workflow `.github/workflows/distro-publish.yml` — không cần máy Linux của chủ repo.

**Khi nào chạy**: tự động khi workflow `release-candidate` của một tag `vX.Y.Z`
xong và XANH; chạy tay ở Actions → `distro-publish` → *Run workflow* (ô `tag`
trống = release mới nhất, `dry_run` = chỉ build + kiểm, `ppa_revision` = 2, 3…
khi cần upload lại PPA cùng version); PR đụng công cụ đóng gói = dry-run.

**Luồng**:

1. `plan` — tag, kênh; hỏi Launchpad API danh sách series Ubuntu đang hỗ trợ
   ≥ 24.04 và rustc mặc định của từng series (`tools/release/ubuntu-series.sh`);
   gửi public key phát hành lên `keyserver.ubuntu.com` (khoá công khai, đã đính
   kèm mọi release).
2. `source` — MỘT tarball vendored tái lập byte-identical
   (`make-source-tarball.sh`: tar sort + mtime commit + `gzip -n`; bỏ
   `graphify-out/`) → source package Ubuntu mỗi series (`build-deb-source.sh`,
   version `X.Y.Z-0ppa1~<series>1`), source package Debian cho OBS
   (`X.Y.Z-1`), spec + SRPM (`build-srpm.sh`, `packaging/rpm/textvn.spec`).
3. Gate build THẬT từ đúng file sẽ upload: `ubuntu:<series>` (mọi series),
   `debian:trixie`, `fedora:latest`, `opensuse/tumbleweed` (gồm `%check` test
   engine). Đỏ ⇒ không upload.
4. `ppa` — `debsign` bằng khoá phát hành (secret `RELEASE_GPG_PRIVATE_KEY`,
   3921595A…C7F4A822 — cùng khoá ký asset release) → `dput` → chờ Launchpad
   nhận gói (≤ 45 phút; bị từ chối ⇒ đỏ, lý do trong email Launchpad).
5. `obs` — `tools/release/publish-obs.sh`: tạo/cập nhật project + repo qua REST
   API (repo có project gốc không tồn tại thì bỏ qua), upload 4 file một
   revision, chờ build, đỏ kèm log khi lỗi.
6. `copr` — tạo project nếu chưa có, bật 3 bản Fedora mới nhất x86_64 +
   aarch64, `copr-cli build` và chờ kết quả.

Kênh thiếu secret ⇒ job báo NOTICE và bỏ qua (không đỏ).

### Secret và biến (Settings → Secrets and variables → Actions)

| Tên | Loại | Kênh | Nội dung |
|---|---|---|---|
| `RELEASE_GPG_PRIVATE_KEY` | secret | PPA | ĐÃ CÓ (khoá ký release) |
| `OBS_USERNAME`, `OBS_PASSWORD` | secret | OBS | Tài khoản openSUSE |
| `COPR_CONFIG` | secret | COPR | Toàn bộ khối cấu hình ở https://copr.fedorainfracloud.org/api (hết hạn sau 180 ngày — lấy lại ở đó) |
| `LAUNCHPAD_PPA` | variable | PPA | Mặc định `hunglinhpt/textvn`; đặt khi tên Launchpad khác |
| `LAUNCHPAD_CHANGED_BY` | variable | PPA | `Tên <email-đăng-ký-Launchpad>` để nhận email kết quả build (tuỳ chọn) |
| `OBS_PROJECT`, `OBS_REPOSITORIES` | variable | OBS | Mặc định `home:<user>:textvn` và danh sách repo trong `publish-obs.sh` (tuỳ chọn) |
| `COPR_PROJECT` | variable | COPR | Mặc định `<user>/textvn` (tuỳ chọn) |

### Việc của chủ repo (một lần)

**Launchpad (PPA)**:
1. Đăng nhập https://launchpad.net bằng tài khoản Ubuntu One.
2. Trang cá nhân → **OpenPGP keys** → dán fingerprint
   `3921595ABC961199F15303B6C45B84D0C7F4A822` → *Import Key*. Khoá phát hành
   là khoá chỉ-ký (ed25519, không có khoá con mã hoá) nên Launchpad gửi email
   chứa một đoạn văn bản: ký đoạn đó bằng `gpg --clearsign` trên máy đang có
   khoá phát hành rồi dán vào link trong email. (Public key đã được job `plan`
   gửi lên keyserver.ubuntu.com; nếu Launchpad báo chưa thấy, chờ ~10 phút.)
3. **Create a new PPA** (https://launchpad.net/~/+activate-ppa) tên `textvn`;
   mục *Processors* tick **amd64** và **arm64**.
4. Actions → `distro-publish` → *Run workflow* (tag trống) để đẩy bản hiện tại.

**OBS**: tạo tài khoản openSUSE (https://build.opensuse.org → *Sign Up*), đặt
secret `OBS_USERNAME` + `OBS_PASSWORD`. Workflow tự tạo project.

**COPR**: đăng nhập https://copr.fedorainfracloud.org bằng tài khoản Fedora
(https://accounts.fedoraproject.org), mở https://copr.fedorainfracloud.org/api,
chép khối `[copr-cli] …` vào secret `COPR_CONFIG`. Workflow tự tạo project.

**Người dùng cài**:

```bash
# Ubuntu 24.04+ (PPA)
sudo add-apt-repository ppa:hunglinhpt/textvn && sudo apt install textvn
# Fedora (COPR)
sudo dnf copr enable hunglinhpt/textvn && sudo dnf install textvn
# openSUSE / Debian 13 / Ubuntu 26.04 (OBS): theo trang "Download package" của
# https://build.opensuse.org/package/show/home:<user>:textvn/textvn
```

## 4b. Debian/Ubuntu chính thức — lộ trình sponsor

Xem [`docs/distros/debian-submission.md`](../distros/debian-submission.md):
ITP/RFP email mẫu, mentors upload, email cho Debian Input Method Team
(`debian-input-method@lists.debian.org`, CC `debian-rust@lists.debian.org`);
điểm thuận lợi cho maintainer đã audit: cây Linux chỉ phụ thuộc ngoài
serde + serde_json (đã có `librust-*-dev`), `windows-*` là target dep
`cfg(windows)` không ảnh hưởng build Linux.

## 5. QA đã chạy (bằng chứng)

- `bash -n` PKGBUILD + publish script — PASS.
- `ci-aur.yml`: makepkg thật trong `archlinux:base-devel` (môi trường người
  dùng AUR thật) — build, check() test engine, `.SRCINFO` diff, 10 file bắt
  buộc, version khớp Cargo.toml, artifact `.pkg` upload.
- `ci-deb.yml`: dpkg-buildpackage thật trong `debian:trixie` qua đúng đường
  PPA (vendor → build `--offline` → .deb) — kiểm 9 file bắt buộc + addon đúng
  thư mục multiarch của builder + XML không còn placeholder + lintian.
- Chạy thật: link run được ghi vào `build-release-report.md` khi có.
