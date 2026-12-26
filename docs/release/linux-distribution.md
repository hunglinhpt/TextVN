# Phân phối Linux — kênh, store và auto-update

> Trạng thái 2026-10-18; PPA/OBS/COPR tự động từ 2026-12-20 (§4c), thêm bản LTS và doanh nghiệp 2026-12-21 (DIST-PUB-2); Flathub và Snap đánh giá lại 2026-12-25 (§2a). Bổ sung từ yêu cầu "public lên repo/store của các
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
| **PPA (Launchpad)** | ✅ **ĐANG CHẠY** (`distro-publish.yml`, DIST-PUB-1/2; `ppa:hunglinhpt/textvn`) | Source package vendored cho MỌI series Ubuntu đang hỗ trợ ≥ 22.04 LTS (Launchpad API), amd64 + arm64, ký bằng khoá phát hành `RELEASE_GPG_PRIVATE_KEY` có sẵn trong Actions, dput; 22.04 và 24.04 dùng gói `rustc-1.85` của Ubuntu (rustc mặc định 1.75 quá cũ). Job chờ Launchpad build xong mọi series × kiến trúc. Gate: build .deb thật trong `ubuntu:<series>` từ đúng source package trước khi upload |
| **OBS** (build.opensuse.org: openSUSE Tumbleweed/Leap 16, SLES 15 SP7, Fedora, Debian 12/13, Ubuntu 26.04) | ✅ **ĐANG CHẠY** (`distro-publish.yml`; `home:hunglinhpt:textvn`) | Cùng tarball vendored: `.dsc` cho repo Debian/Ubuntu (Build-Depends `rustc-web | rustc` — Debian 12 chỉ có Rust ≥ 1.85 qua `rustc-web`), `packaging/rpm/textvn.spec` cho repo RPM; SLES 15 SP7 build trên `SUSE:SLE-15-SP7:Update` + `openSUSE:Backports:SLE-15-SP7` (Package Hub, có Fcitx5); script tạo project/repo qua REST API, chờ build, đỏ kèm log khi lỗi. OBS ký kho bằng khoá của project (người dùng thêm repo theo trang "Download" của OBS) |
| **Fedora COPR** | ✅ **ĐANG CHẠY** (`distro-publish.yml`; `hunglinhpt/textvn`) | SRPM từ `packaging/rpm/textvn.spec` + tarball vendored, 3 bản Fedora mới nhất + EPEL 8/9/10 (RHEL, AlmaLinux, Rocky, Oracle Linux), x86_64 + aarch64. EPEL không có `fcitx5-devel` (packages.fedoraproject.org) ⇒ gói dòng RHEL chỉ có IBus; EL8 không có GTK4 ⇒ ứng dụng cài đặt GTK3; job chờ COPR build xong. COPR ký RPM bằng khoá của project. Token COPR hết hạn sau 180 ngày (job báo lỗi rõ) |
| **Flathub (Flatpak)** | 🟡 **LÀM ĐƯỢC, CHƯA ĐƯA LÊN** (đánh giá lại 2026-12-25, §2a) | Kết luận cũ "không thể" là sai: Fcitx5 có bản Flatpak và cho gắn thêm bộ gõ dạng addon. Đã thử thật: addon TextVN chạy trong đó, ứng dụng ngoài sandbox gõ được tiếng Việt. Còn vướng: cài đặt của TextVN không tới được addon nếu người dùng chưa cấp quyền, và Flathub yêu cầu người thật tự viết manifest và tự nộp |
| **Snap Store** | ❌ **KHÔNG PHÙ HỢP** (đánh giá lại 2026-12-25, §2a) | Snap không có chỗ gắn bộ gõ cho cả máy: IBus/Fcitx5 của máy không nạp được bộ gõ nằm trong snap, và Snap Store không có bản Fcitx5 nào để gắn addon vào. Snap `classic` không có nhóm "bộ gõ" và loại phần mềm phụ thuộc thứ chỉ có trên máy chủ. Ubuntu đã có PPA |
| **AppImage** | ❌ Không có giá trị thêm | Tarball hiện tại ĐÃ là "chạy ngay" (`textvn-portable.sh`) với cơ chế runtime/env sạch hơn (XDG_RUNTIME_DIR + khôi phục state, xem `textvn-portable.sh`) — AppImage chỉ thêm format không giải được bài toán tích hợp daemon |

**Kết luận**: đầu tư vào **AUR + tarball + PPA + OBS + COPR (và lộ trình Debian)**;
Snap và AppImage bị loại có căn cứ. Flathub là kênh bổ sung khả thi, làm khi chủ repo quyết định tự nộp (§2a).

## 2a. Đánh giá lại Flathub và Snap Store (2026-12-25)

### Flathub: làm được, dưới dạng addon của Fcitx5

Bộ gõ trên Flathub không phải ứng dụng riêng mà là phần mở rộng của gói
[`org.fcitx.Fcitx5`](https://github.com/flathub/org.fcitx.Fcitx5): gói này khai báo điểm gắn
`org.fcitx.Fcitx5.Addon`, và đã có 11 addon, trong đó có
[Unikey](https://github.com/flathub/org.fcitx.Fcitx5.Addon.Unikey) cho tiếng Việt. TextVN sẽ là
`org.fcitx.Fcitx5.Addon.TextVN`. IBus không có cách làm tương tự.

**Thử thật** ([run 51815953397](https://github.com/hunglinhpt/TextVN/actions/runs/51815953397),
Ubuntu 24.04, máy không cài Fcitx5; Fcitx5 5.1.25 từ Flathub, addon build từ mã của 0.2.125).
Bài gõ `adapters/linux-fcitx5/tests/e2e_fcitx5.c` chạy ngoài sandbox, nối tới Fcitx5 qua D-Bus:

| Ca | Kết quả |
|---|---|
| Cài đặt nằm trong thư mục riêng của gói Fcitx5 | 34/34 mục đạt |
| Cài đặt nằm ở `~/.config/TextVN` như bản cài thường | Gõ tiếng Việt đạt; 8/34 mục trượt, vì addon không thấy `config.json` và `state.json` (gõ tắt, gợi ý, gõ toán, bật/tắt từ bên ngoài) |
| Như trên, sau `flatpak override --user --filesystem=xdg-config/TextVN:create org.fcitx.Fcitx5` | 34/34 mục đạt |

Bài thử đi qua giao diện D-Bus của Fcitx5. Chưa thử trên màn hình GNOME/KDE thật, chưa thử cửa sổ
Cài đặt, biểu tượng khay và bảng Trợ lý khi Fcitx5 nằm trong sandbox.

**Lợi ích**: số lượt cài tính tới 2026-12-25 (API thống kê của Flathub): Fcitx5 201.464, addon Unikey
11.235, riêng tháng gần nhất 1.117. Đây là nhóm dùng Fcitx5 bản Flatpak; các distro phổ biến đã có
kho ở §2. Người dùng vẫn phải cài IM module của Fcitx5 trên máy cho ứng dụng cần nó
([hướng dẫn của Fcitx](https://fcitx-im.org/wiki/Install_Fcitx_5)).

**Vướng mắc**:

1. *Quyền đọc cài đặt.* Addon không tự xin quyền được; quyền thuộc gói `org.fcitx.Fcitx5`. Cần gói đó
   nhận thêm `xdg-config/TextVN`, hoặc người dùng tự chạy lệnh `flatpak override` ở trên.
2. *Cửa sổ Cài đặt.* Addon không kèm `textvn-settings`; cần đường cài riêng cho phần này.
3. *Quy định AI của Flathub* ([mục Generative AI policy](https://github.com/flathub-infra/documentation/blob/main/docs/02-for-app-authors/02-requirements.md),
   nới ngày 2026-10-08): manifest không được chứa nội dung do AI viết, agent không được mở PR nộp, viết
   mô tả hay trả lời người duyệt; phần mã do AI viết phải khai báo và người duyệt có quyền từ chối.
   175 trong 217 commit gần nhất của TextVN ghi đồng tác giả là AI nên phải khai báo.

**Quyết định**: chưa đưa lên. Agent KHÔNG viết manifest Flathub và KHÔNG mở PR nộp. Khi chủ repo quyết
định tự nộp thì agent chỉ làm phần trong repo này (mục 1 và 2), còn manifest và PR do chủ repo tự viết.

### Snap Store: giữ kết luận loại

- Snap thường (strict): đội snapd trả lời rằng snap
  [không thể cung cấp bộ gõ cho cả máy](https://forum.snapcraft.io/t/is-packaging-ibus-engines-possible/12807)
  (2019-09-10); muốn có phải thiết kế thêm. Lần soát này không thấy tài liệu nào nói đã có.
- Snap `classic`: [quy định duyệt](https://snapcraft.io/docs/reference/administration/reviewing-classic-confinement-snaps/)
  (trang cập nhật 2026-11-30) không có nhóm bộ gõ. Phần mềm phụ thuộc thứ chỉ có trên máy chủ, truy cập
  tệp ẩn trong `$HOME` và đường dẫn cố định đều thuộc nhóm không nhận, trừ khi kiến trúc sư của Canonical
  cho ngoại lệ.
- Tìm "fcitx", "ibus", "input method", "vietnamese", "unikey" trên Snap Store ngày 2026-12-25 không ra
  bộ gõ nào dùng khung IBus/Fcitx5
  ([run 51815553622](https://github.com/hunglinhpt/TextVN/actions/runs/51815553622)), nên cũng không có
  chỗ gắn addon như bên Flathub.

**Xem lại khi**: snapd có giao diện cho bộ gõ, hoặc Fcitx5 có bản snap chính thức nhận addon.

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
| Linux — **PPA Ubuntu** (22.04+) | ✅ | `distro-publish.yml` tự chạy khi `release-candidate` của tag xanh (§4c); lệnh cài cho người dùng: `docs/user-guide.md` §Linux Cách 1; cập nhật cùng `apt upgrade` |
| Linux — **OBS** (openSUSE, SLES 15, Debian 12/13) | ✅ | Cùng workflow; lệnh thêm kho trong `docs/user-guide.md` §Linux Cách 1; cập nhật cùng `zypper up`/`apt upgrade` |
| Linux — **Fedora COPR** (Fedora + RHEL/Alma/Rocky/Oracle 8–10) | ✅ | Cùng workflow; lệnh cài trong `docs/user-guide.md` §Linux Cách 1; cập nhật cùng `dnf upgrade` |
| Linux — Debian/Ubuntu chính thức | ✅** | Sau khi có sponsor DD: bump `debian/changelog` + upload mentors mỗi bản (B7f); Ubuntu tự sync từ Debian theo chu kỳ 6 tháng |
| Linux — tarball | ⚙️ | Cài lại `install.sh` (giữ nguyên cấu hình, dọn phần thừa của bản cũ theo manifest, gỡ bản ở phạm vi khác — UPG-01) |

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

## 4c. Tự động đẩy lên PPA, OBS, COPR từ GitHub Actions (DIST-PUB-1/2)

Workflow `.github/workflows/distro-publish.yml` — không cần máy Linux của chủ repo.

**Khi nào chạy**: tự động khi workflow `release-candidate` của một tag `vX.Y.Z`
xong và XANH; chạy tay ở Actions → `distro-publish` → *Run workflow* (ô `tag`
trống = release mới nhất, `dry_run` = chỉ build + kiểm, `ppa_revision` = 2, 3…
khi cần upload lại PPA cùng version); PR đụng công cụ đóng gói = dry-run.

**Luồng**:

1. `plan` — tag, kênh; hỏi Launchpad API danh sách series Ubuntu đang hỗ trợ
   ≥ 22.04 LTS và rustc mặc định của từng series (`tools/release/ubuntu-series.sh`);
   gửi public key phát hành lên `keyserver.ubuntu.com` (khoá công khai, đã đính
   kèm mọi release).
2. `source` — MỘT tarball vendored tái lập byte-identical
   (`make-source-tarball.sh`: tar sort + mtime commit + `gzip -n`; bỏ
   `graphify-out/`) → source package Ubuntu mỗi series (`build-deb-source.sh`,
   version `X.Y.Z-0ppa1~<series>1`), source package Debian cho OBS
   (`X.Y.Z-1`), spec + SRPM (`build-srpm.sh`, `packaging/rpm/textvn.spec`).
3. Gate build THẬT từ đúng file sẽ upload: `ubuntu:<series>` (mọi series),
   `debian:trixie` + `debian:bookworm`, `fedora:latest`, `opensuse/tumbleweed`,
   `almalinux:8/9/10` (gồm `%check` test engine; RPM còn được cài thử). Đỏ ⇒
   không upload. SLES 15 không có container công khai kèm kho ⇒ chính bản build
   OBS `SLE_15_SP7` là gate (job `obs` đỏ khi failed/unresolvable, in lý do).
4. `ppa` — `debsign` bằng khoá phát hành (secret `RELEASE_GPG_PRIVATE_KEY`,
   3921595A…C7F4A822 — cùng khoá ký asset release) → `dput` → chờ Launchpad
   nhận gói (≤ 45 phút; bị từ chối ⇒ đỏ, lý do trong email Launchpad), rồi chờ
   mọi bản build series × kiến trúc xong (lỗi build ⇒ đỏ). Bản đã có trên PPA
   thì bỏ qua dput (chạy lại để thêm series mới không bị Launchpad từ chối).
5. `obs` — `tools/release/publish-obs.sh`: tạo/cập nhật project + repo qua REST
   API (repo có project gốc không tồn tại thì bỏ qua; prjconf `Prefer:
   libjpeg62-turbo-dev` cho Debian), upload 4 file một revision, chờ build, đỏ
   kèm log (hoặc lý do unresolvable) khi lỗi.
6. `copr` — tạo project nếu chưa có, bật 3 bản Fedora mới nhất + epel-8/9/10,
   x86_64 + aarch64, `copr-cli build` và chờ kết quả.
7. Sau đó `distro-install-check.yml` cài THẬT từ PPA/COPR/OBS trong container
   sạch (Ubuntu 22.04/24.04/26.04, Fedora, AlmaLinux 8/9/10, Debian 12/13,
   Tumbleweed, Leap 16.0) bằng đúng lệnh của `docs/user-guide.md` §Linux
   (`tools/release/check-repo-install.sh`; gate DIST-02 trong
   `scripts/test-linux-package.sh` so từng dòng lệnh với hướng dẫn), kiểm
   phiên bản = tag và tệp then chốt.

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

**Người dùng cài**: lệnh đầy đủ cho từng bản phân phối ở `docs/user-guide.md`
§Linux "Cách 1" (nguồn duy nhất — `distro-install-check.yml` chạy đúng các lệnh
đó sau mỗi lần đẩy).

**Chưa có kho** (dùng tarball): Arch (AUR chờ tài khoản chủ repo), SLES 16
(chưa có project build công khai trên OBS), Leap 15.6 (hết hạn 2026-04),
Ubuntu 20.04 (hết hỗ trợ chuẩn, không có Fcitx5 5.x), Debian aarch64 và
openSUSE aarch64 (repo OBS hiện chỉ x86_64).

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
