# DIST-PUB-1 + E203 — 5 Why + 1 How, DFMEA, DRBFM (0.2.119)

Phạm vi: workflow `distro-publish.yml` (Launchpad PPA, OBS, Fedora COPR), công cụ
`tools/release/{make-source-tarball,build-deb-source,build-srpm,ubuntu-series,publish-obs,prepare-ppa}.sh`,
`packaging/rpm/textvn.spec`, `debian/rules` (E203). Không đổi mã bộ gõ.

## 1. E203 — 5 Why + 1 How

| # | Câu hỏi | Trả lời (bằng chứng) |
|---|---|---|
| Why 1 | Vì sao .deb build từ gói nguồn đỏ? | `cargo build --offline` báo `failed to calculate checksum of: vendor/serde_json-1.0.157/Cargo.toml.orig` (PR #419, run 50653630552, job verify-debian) |
| Why 2 | Vì sao thiếu tệp đó? | `dpkg-buildpackage` chạy `debian/rules clean` ⇒ `dh_clean` xoá mọi `*.orig` trong cây nguồn (thử lại cục bộ: 46 → 0 tệp) |
| Why 3 | Vì sao cargo cần tệp `.orig`? | `cargo vendor` ghi checksum từng tệp của crate vào `.cargo-checksum.json`, kể cả `Cargo.toml.orig` |
| Why 4 | Vì sao `ci-deb` vẫn xanh? | `ci-deb` vendor bằng cargo 1.85 của Debian 13, bản này không chép `Cargo.toml.orig` vào `vendor/` (thử `cargo +1.85 vendor`: 0 tệp `.orig`); cargo mới (runner, máy chủ repo) có chép (46 tệp). Đường PPA (`prepare-ppa.sh`, cargo mới) chưa từng upload thật |
| Why 5 | Vì sao gate không bắt? | Không có gate nào build từ `.dsc` trong môi trường giống máy build Launchpad/OBS |
| How | Chặn tái diễn | `override_dh_clean: dh_clean -Xvendor/` trong `debian/rules`; `build-deb-source.sh` tự chèn cho tag cũ và từ chối override không giữ `vendor/`; job `verify-ubuntu`/`verify-debian` build .deb thật từ đúng `.dsc` sẽ upload, chạy trước mọi lần upload và ở PR đụng công cụ đóng gói |

## 2. DFMEA (thang 1–10; RPN = S×O×D, sau biện pháp)

| Chế độ hỏng | Ảnh hưởng | S | Nguyên nhân | O | Phát hiện | D | RPN |
|---|---|---|---|---|---|---|---|
| Gói nguồn không build trên Launchpad/OBS | Người dùng không có bản mới | 7 | dh_clean (E203), thiếu Build-Depends | 2 | verify build thật từ `.dsc` | 2 | 28 |
| orig.tar.gz khác nội dung khi chạy lại | Launchpad từ chối upload series sau | 6 | tarball không tái lập | 2 | tar sort + mtime commit + `gzip -n`; thử 2 lần cùng SHA-256 | 2 | 24 |
| Ubuntu 24.04 rustc 1.75 quá cũ | Build PPA noble đỏ | 7 | workspace cần ≥ 1.85 | 2 | `ubuntu-series.sh` đọc rustc nhị phân từng series ⇒ `rustc-1.85` | 2 | 28 |
| Series mới/EOL không được cập nhật | Thiếu bản cho Ubuntu mới | 4 | danh sách hard-code | 2 | đọc Launchpad API mỗi lần chạy | 2 | 16 |
| PPA chưa tạo / khoá chưa đăng ký | Job đỏ mỗi bản | 3 | chủ repo chưa làm bước §4c | 5 | kiểm PPA qua API ⇒ NOTICE + bỏ qua; khoá chưa đăng ký ⇒ đỏ sau 45 phút với lý do | 2 | 30 |
| Token COPR hết hạn (180 ngày) | COPR không có bản mới | 4 | chính sách COPR | 6 | `copr-cli whoami` đỏ kèm link lấy token | 2 | 48 |
| Lộ mật khẩu OBS/khoá ký | Mất kiểm soát kho/khoá | 9 | log in secret | 1 | secret GitHub (tự che), không `set -x`, curl `-u` không in | 2 | 18 |
| Upload bản chưa xanh | Bản lỗi lên kho | 8 | workflow_run kích cả khi đỏ | 1 | `plan` chỉ chạy khi `conclusion == success` và sự kiện push tag | 1 | 8 |

## 3. DRBFM (thay đổi → lo ngại → thiết kế/kiểm chứng)

| Thay đổi | Lo ngại | Biện pháp / bằng chứng |
|---|---|---|
| `debian/rules` thêm `override_dh_clean` | Cây nguồn không được dọn sạch | `dh_clean` vẫn chạy, chỉ giữ `vendor/` (thử cục bộ: `foo.orig` ngoài vendor vẫn bị xoá) |
| Tarball bỏ `graphify-out/` | Thiếu tệp khi build | `graphify-out/` là cache cho agent, không crate/CMake nào đọc; build thật 6 distro xanh |
| `prepare-ppa.sh` viết lại dùng script chung | Đổi tên version PPA (`~noble1`) | Đúng quy ước PPA nhiều series; Launchpad sắp xếp `0ppa1~noble1` < bản Ubuntu chính thức |
| Spec RPM mới | Lệch bố cục với .deb | Cùng bố cục `debian/rules` (libexec, addon trong libdir), gate đếm 4 tệp then chốt ở Fedora + Tumbleweed |
| Workflow mới chạy sau mỗi tag | Làm đỏ release | Workflow riêng, không thuộc `release-candidate`; kênh thiếu tài khoản bỏ qua |

## 4. Kiểm chứng

- PR #419: `distro-publish` dry-run xanh — Ubuntu noble (rustc-1.85), resolute, stonking, Debian 13, Fedora (gồm `%check` test engine), openSUSE Tumbleweed.
- Tarball tái lập: hai lần chạy cùng ref cho cùng SHA-256 `38c2a27f…2387`.
- Snap Store: đánh giá lại theo [chính sách duyệt classic](https://snapcraft.io/docs/reference/administration/reviewing-classic-confinement-snaps/) — không có loại bộ gõ; vẫn loại (`linux-distribution.md` §2).

## 5. DIST-PUB-2 — thêm bản phổ biến và doanh nghiệp (2026-12-21)

### 5 Why + 1 How (vì sao 0.2.119 thiếu Ubuntu 22.04, RHEL, SLES, Debian 12)

1. Vì sao người dùng Ubuntu 22.04 LTS / Mint 21 không có PPA? `ubuntu-series.sh` đặt `MIN_SERIES=24.04`.
2. Vì sao đặt 24.04? Ghi chú cho rằng 22.04 "thiếu GTK4/Fcitx5 đủ mới" — chưa từng build thử.
3. Vì sao không ai phát hiện? Gate chỉ build các series đã chọn, không có gate "bản LTS/doanh nghiệp phổ biến phải có kênh".
4. Thực tế: 22.04 có `rustc-1.85` (jammy-updates), GTK 4.6, Fcitx5 5.0.14 = mức tối thiểu của `adapters/linux-fcitx5`; Debian 12 có `rustc-web` 1.85; EPEL có Rust mới nhưng không có `fcitx5-devel`; SLES 15 có Fcitx5 qua PackageHub (`openSUSE:Backports`).
5. Gốc: chọn distro theo phỏng đoán thay vì theo dữ kiện kho gói + build thật.

**1 How:** mỗi distro được chọn/loại theo dữ kiện kho (API Launchpad, COPR chroot, OBS project) và build THẬT trong container (`verify-*`) trước khi đẩy; distro bị loại phải ghi lý do có nguồn trong `linux-distribution.md`.

### DFMEA

| Hỏng hóc | Hậu quả | S | Nguyên nhân | O | Phát hiện / biện pháp | D | RPN |
|---|---|---|---|---|---|---|---|
| jammy build lỗi trên Launchpad | 22.04 không có gói | 6 | GTK 4.6 / Fcitx5 5.0.14 cũ | 3 | `verify ubuntu jammy` build thật trước dput; job chờ build Launchpad đỏ nếu lỗi | 2 | 36 |
| Gói RHEL thiếu Fcitx5 | Người dùng Fcitx5 trên RHEL không gõ được | 5 | EPEL không có `fcitx5-devel` | 10 | spec `with_fcitx5=0` cho `%rhel`, `Requires: ibus`; tài liệu ghi rõ RHEL dùng IBus | 1 | 50 |
| EL8 không có GTK4 | Ứng dụng cài đặt không build | 6 | RHEL 8 chỉ GTK3 | 10 | `-DTEXTVN_GTK_MAJOR=3` khi `%rhel < 9`; verify `el8` build + cài thật | 1 | 60 |
| Debian 12 chọn rustc 1.63 | Build lỗi | 6 | `rustc` mặc định cũ | 5 | dsc OBS: `rustc-web (>= 1.85) \| rustc (>= 1.85)`; verify `debian bookworm` | 2 | 60 |
| OBS "have choice for libjpeg-dev" | Debian 13 unresolvable (đã xảy ra 0.2.119) | 6 | hai gói cùng Provides | 10 | prjconf `Prefer: libjpeg62-turbo-dev`; job in lý do `<details>` khi unresolvable | 1 | 60 |
| Project SLE/Backports không còn trên OBS | Repo SLES biến mất | 4 | SUSE đổi tên project | 3 | `publish-obs.sh` bỏ repo có project gốc không tồn tại + cảnh báo | 3 | 36 |

### DRBFM

| Thay đổi | Lo ngại | Biện pháp / bằng chứng |
|---|---|---|
| `MIN_SERIES` 24.04 → 22.04 | Series cũ kéo đỏ cả PPA | `verify-ubuntu` matrix tự gồm jammy; `fail-fast: false` |
| Spec: `with_fcitx5`, `gtk_major` | Đổi gói Fedora/openSUSE | Nhánh `%else` giữ nguyên Fedora/SUSE (Fcitx5 + GTK4); verify fedora + tumbleweed vẫn đếm 4 tệp |
| dsc OBS dùng `-web \| ` | Debian 13/Ubuntu 26.04 đổi toolchain | Debian 13 nhận `rustc-web` 1.96 (≥ 1.85), Ubuntu không có `-web` ⇒ `rustc`; verify trixie + bookworm |
| COPR thêm epel-8/9/10 | Một chroot đỏ làm đỏ cả job | Đỏ là đúng (bản lỗi không được im lặng); verify el8/el9/el10 build + cài trước |
| OBS repo nhiều path | XML sai | Mỗi path kiểm `_meta` 200 trước khi thêm |

### E204 — 5 Why + 1 How (E2E gnome-x11 báo sai thiếu engine, PR #423)

1. Vì sao FAIL? `ibus list-engine` không có textvn ngay sau khi bật daemon.
2. Vì sao? Câu trả lời đến từ daemon CŨ do gnome-shell tự kích (`ibus-daemon --panel disable --xim`), daemon mới `--replace` chưa kịp nhận chỗ.
3. Vì sao script đọc daemon cũ? Vòng chờ dừng khi "có daemon trả lời", không phải khi "daemon có textvn".
4. Vì sao chập chờn? Phụ thuộc thời điểm gnome-shell kích IBus so với lệnh `--replace`.
5. Gốc: điều kiện chờ sai đối tượng (bất kỳ daemon) thay vì kết quả cần (engine textvn).

**1 How:** luật E2E-IB-01 `wait_ibus_engine` — chờ đúng điều kiện nghiệp vụ (textvn có trong danh sách) ≤ 15 s, hết giờ FAIL kèm log; dùng chung cho 3 kịch bản. DFMEA: S 4 (chặn merge giả), O 3, D 1 sau sửa (FAIL vẫn rõ ràng nếu engine thật sự thiếu) ⇒ RPN 12. DRBFM: chờ lâu hơn không che lỗi thật vì điều kiện không nới, chỉ đổi thời điểm đọc.

### DIST-02 — hướng dẫn cài từ kho phải chạy được nguyên văn

| Thay đổi | Lo ngại | Biện pháp / bằng chứng |
|---|---|---|
| Hướng dẫn cài từ PPA/COPR/OBS (user-guide §Linux Cách 1) | Lệnh sai hoặc lệch kho thật ⇒ người dùng không cài được | `distro-install-check.yml` cài thật từ từng kho trong container sạch (Ubuntu 22.04/24.04/26.04, Fedora, AlmaLinux 8/9/10, Debian 12/13, Tumbleweed, Leap 16) bằng `check-repo-install.sh`; gate DIST-02 so từng dòng `# doc` với hướng dẫn (kiểm âm: sửa một lệnh ⇒ FAIL; tên kho OBS không có trong `publish-obs.sh` ⇒ FAIL) |
| Kho vừa build xong chưa publish | Kiểm đỏ giả | `check-repo-install.sh` thử lại tới 60 phút, so đúng phiên bản của tag |
| Tag cũ (≤ 0.2.119) không có nhánh `%rhel` | Verify EL đỏ chặn OBS (run 50702624042) | verify-rpm/COPR nhận ra spec chưa hỗ trợ ⇒ NOTICE, không đẩy EPEL; install-check EPEL từ 0.2.120 |

### E207 / DIST-03 — kiểm cài từ kho không được phụ thuộc công cụ ngoài gói (issue #431)

**5 Why + 1 How**

1. Vì sao 2 job openSUSE của run 50722253604 đỏ? — `check-repo-install.sh` báo "thiếu addon Fcitx5".
2. Vì sao báo thiếu dù gói 0.2.120 đã cài OK? — Lệnh `find` không tồn tại nên kết quả rỗng.
3. Vì sao không có `find`? — Ảnh `opensuse/tumbleweed` và `opensuse/leap:16.0` tối giản, không có findutils (Ubuntu/Debian/Fedora/Alma có sẵn).
4. Vì sao script dùng `find`? — Viết theo thói quen trên máy dev; không có luật nào giới hạn lệnh được dùng trong ảnh sạch.
5. Vì sao không phát hiện trước khi phát hành? — install-check chỉ chạy sau khi kho có bản thật (lần đầu với 0.2.120); PR #425 không chạy được nhánh này.

**How:** luật DIST-03 — kiểm tệp qua danh sách tệp của chính gói (`rpm -ql textvn` / `dpkg-query -L textvn`), vừa bỏ phụ thuộc vừa chứng minh gói tự mang addon; gate cấm `find/xargs/which/file/locate` trong script (kiểm dương, âm, biên).

| Thay đổi | Lo ngại (DFMEA/DRBFM) | Biện pháp / bằng chứng |
|---|---|---|
| Kiểm addon Fcitx5 bằng `rpm -ql`/`dpkg-query -L` | Đường dẫn multiarch Debian (`/usr/lib/<triplet>/fcitx5`) khác RPM (`/usr/lib64/fcitx5`) | Regex `/fcitx5/libtextvn-fcitx5\.so$` khớp cả hai, rồi `-f` xác nhận tệp có trên đĩa |
| Gate DIST-03 | Bắt nhầm chữ `file`/`find` trong chuỗi hoặc đường dẫn | Chỉ bắt ở vị trí lệnh; kiểm biên với `rpm -ql` và đường dẫn chứa `fcitx5`; kiểm âm với dòng `find` cũ ⇒ FAIL |
| Chạy lại install-check v0.2.120 sau khi merge | Gói openSUSE thật có thể vẫn thiếu addon | Run mới phải xanh 12/12 mới đóng #431 |

### E208 / PPA-01 — upload PPA phải chịu được lỗi tạm của Launchpad (issue #436)

**5 Why + 1 How**

1. Vì sao job `ppa` của run 50941141239 (v0.2.121) đỏ hai lần? — `dput` báo `550 Requested action not taken: internal server error` khi gửi `.dsc`.
2. Vì sao một lỗi 550 làm đỏ cả job? — Workflow gọi `dput` đúng một lần cho mỗi series dưới `set -e`.
3. Vì sao có 550? — Hàng FTP `ppa.launchpad.net` lỗi tạm phía server (hai lần ở hai series khác nhau, bộ tệp giống hệt lần trước đó đã nhận).
4. Vì sao chưa có thử lại? — Thiết kế ban đầu (DIST-PUB-1) coi upload là thao tác ổn định; 0.2.119/0.2.120 chưa gặp.
5. Vì sao không thấy sớm hơn? — Upload chỉ chạy thật khi phát hành; dry-run trên PR không upload.

**How:** luật PPA-01 — `tools/release/ppa-upload.sh` thử lại tối đa 4 lần (chờ 30/90/180 s) bằng `dput -f`; upload dở bị Launchpad bỏ nên gửi lại an toàn; hết lượt vẫn đỏ để không che lỗi thật.

| Thay đổi | Lo ngại (DFMEA/DRBFM) | Biện pháp / bằng chứng |
|---|---|---|
| Thử lại `dput -f` | Gửi trùng một bản đã nhận ⇒ Launchpad từ chối | Chỉ thử lại khi dput báo lỗi; vòng ngoài vẫn bỏ qua version đã Published/Pending; Launchpad từ chối trùng bằng email, không phát hành sai |
| Lỗi thật (khoá sai, PPA không có) | Thử lại che lỗi | Hết 4 lượt vẫn đỏ (kiểm âm), tổng chờ ≤ 5 phút |
| Job `ppa` thêm checkout sparse `tools/release` | Chạy script của main với gói của tag cũ | Script chỉ upload tệp đã ký sẵn, không phụ thuộc phiên bản gói |
| Gate | Ai đó gọi lại `dput` trần | unit_ppa01_upload_retry: dương (lỗi 2 lần rồi được), âm (luôn lỗi ⇒ đỏ sau N lần), biên (1 lượt, được ngay, 0 lượt, thiếu tệp), workflow không còn `dput` trần |
