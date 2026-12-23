<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0.2.118 — Chọn đúng gói Linux, cài nhầm gói: nghiệp vụ IN-01..IN-03, 5 Why + 1 How, DFMEA, DRBFM (2026-12-12)

> Yêu cầu chủ repo (2026-12-12): "Linux rất phân mảnh nên cần hướng dẫn chi tiết gói nào cho
> loại nào, tên gói cũng phản ánh thế; người dùng cài nhầm thì phải báo đúng gói cài đặt."
> Kèm luật đứng (2026-12-12): mọi sửa lỗi thành nghiệp vụ bắt buộc, test positive / negative /
> boundary và end-to-end, có DFMEA, DRBFM, 5 Why + 1 How, review và audit cuốn chiếu tới khi hết lỗi.
>
> Phạm vi: E193 (cài nhầm loại gói ngoài sai CPU), E194 (tài liệu chỉ kênh cài chưa phát hành).
> E185 (sai CPU) đã có trong 0.2.118, ở đây được mở rộng chung một nghiệp vụ.
> Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

## 1. Bản đồ phân mảnh Linux và gói tương ứng

Mỗi bản phát hành có **hai** tarball, mỗi gói dùng cho mọi bản phân phối. Phần dựng sẵn ghép binary
EL8 (glibc 2.28, GTK3, IBus) với binary compat (glibc 2.35, GTK4, Fcitx5) và chọn lúc chạy, nên
khác biệt giữa các distro (dnf/apt/zypper/pacman, IBus/Fcitx5, GTK3/GTK4, X11/Wayland, SELinux)
do `install.sh` xử lý, không cần gói riêng.

| Trục phân mảnh | Giá trị | Gói / hành vi | Kiểm ở đâu |
|---|---|---|---|
| CPU (`uname -m`) | `x86_64` / `amd64` | `TextVN-<ver>-linux-x86_64.tar.gz` | E185 `tv_check_pkg_arch` |
| | `aarch64` / `arm64` | `TextVN-<ver>-linux-aarch64.tar.gz` | E185 |
| | `riscv64` | `TextVN-<ver>-linux-riscv64.tar.gz` (từ 0.2.124, glibc ≥ 2.35) | `ci-riscv64` |
| | ppc64le, s390x, loongarch64 | Không có gói, dựng từ mã nguồn | E185 |
| Userland 32/64-bit | 64-bit | như trên | IN-02 |
| | 32-bit trên nhân 64-bit (Raspberry Pi OS 32-bit trên Pi 4/5) | Không có gói: cài OS 64-bit | IN-02 `E_OS_32BIT` |
| | 32-bit thuần (i686, armv7l) | Không có gói | E185 + IN-02 |
| Thư viện C | glibc ≥ 2.28 | như trên | IN-03 |
| | glibc < 2.28 (CentOS/RHEL 7, Ubuntu 18.04) | Không có gói: nâng OS / dựng từ nguồn | IN-03 `E_GLIBC_TOO_OLD` |
| | musl (Alpine, Void musl) | Không có gói | IN-03 `E_LIBC_MUSL` |
| Hệ điều hành | Linux | như trên | IN-01 |
| | macOS, Windows (Git Bash/MSYS/Cygwin) | Bộ cài của OS đó | IN-01 `E_WRONG_OS` |
| | WSL | Cài được, chỉ gõ trong app Linux: cảnh báo, chỉ bộ cài Windows | IN-01 `W_WSL` |
| Kênh phân phối | AUR, PPA, `.deb` | Chưa phát hành: tài liệu không được chỉ tới | E194 gate |

**Quyết định đặt tên:** giữ `TextVN-<ver>-linux-<kiến trúc>.tar.gz`, `<kiến trúc>` đúng bằng chữ
`uname -m` in ra. Thêm tên distro vào tên gói sẽ sai sự thật (một gói chạy mọi distro) và làm người
dùng đi tìm "gói Ubuntu" không tồn tại; thêm `glibc2.28` buộc người dùng biết khái niệm glibc. Phần
còn lại (32-bit, musl, glibc cũ, sai OS) không có gói nên không có tên nào để chọn — chúng được bắt
ở `install.sh` với mã lỗi riêng. Đổi tên tài sản còn làm gãy liên kết, cask, gate `release.yml`.

## 2. Nghiệp vụ bắt buộc

| ID | Nghiệp vụ | Mã | Test P / N / B | E2E |
|---|---|---|---|---|
| IN-01 | Tarball Linux chỉ cài trên Linux; macOS/Windows bị chặn và được chỉ tên bộ cài của OS đó (có phiên bản); OS lạ bị chặn không bịa tên gói; WSL chỉ cảnh báo | E_WRONG_OS, W_WSL | P: Darwin, MINGW/MSYS/CYGWIN chỉ đúng gói. N: Linux qua, WSL rc 0. B: FreeBSD; thiếu VERSION in `<phiên bản>`, không in tên rỗng | runner macOS `/bin/bash` 3.2, runner Windows Git Bash |
| IN-02 | Gói phải khớp kiến trúc **userland** (ELF của bash đang chạy), không chỉ của nhân; nhân 64 + userland 32 báo `E_OS_32BIT` kèm tên gói 64-bit đúng | E_OS_32BIT | P: x86_64+i386, aarch64+arm. N: userland = nhân qua; không bị báo thành E_ARCH_MISMATCH. B: i686 thuần; userland thật của runner = `uname -m` | container `i386/debian:12` |
| IN-03 | Máy phải dùng glibc ≥ `TV_MIN_GLIBC` (= `--max-glibc` EL8 của build); musl bị chặn; libc không nhận ra thì để bước chạy thử binary quyết định | E_LIBC_MUSL, E_GLIBC_TOO_OLD | P: musl, 2.17. N: unknown không chặn, glibc runner qua. B: 2.27 fail, 2.28 qua, 2.100 qua (so số), 2.08 fail (không bát phân), 3.0 qua; hằng số khớp build-linux.sh; musl báo trước E_GLIBC_INCOMPAT | container `bash:5.2` (Alpine), `centos:7`, đối chứng `debian:12` |
| E194 | Tài liệu chỉ chỉ tới kênh đang phát hành; tên gói trong hướng dẫn khớp tài sản `release.yml` kiểm | — | grep README/user-guide/enterprise-deployment | — |

Thứ tự trong `install.sh`/`textvn-portable.sh`: IN-01 ngay sau khi nạp `textvn-common.sh` → kiểm
gói hợp lệ → E185 + IN-02 → IN-03 → chạy thử binary (`E_GLIBC_INCOMPAT` chỉ còn cho trường hợp
không lường trước) → phụ thuộc IBus/Fcitx5/GTK.

## 3. 5 Why + 1 How

**E193 — cài nhầm loại gói không được chỉ đúng gói**

1. Vì sao người dùng Raspberry Pi OS 32-bit, Alpine, CentOS 7 nhận lỗi khó hiểu? `install.sh` gộp mọi lỗi chạy thử binary vào `E_GLIBC_INCOMPAT` kèm thông báo loader.
2. Vì sao gộp? Trước binary chỉ có một kiểm tra là so CPU (E185), không kiểm userland, libc hay OS.
3. Vì sao E185 không bắt Pi OS 32-bit? Nó so với `uname -m` — kiến trúc của NHÂN, mà Pi 4/5 chạy nhân 64-bit dưới userland 32-bit.
4. Vì sao thiếu các trục còn lại? Thiết kế gói nhắm "một tarball cho mọi distro" và ma trận kiểm thử chỉ gồm máy hợp gói (13 distro glibc ≥ 2.28 64-bit); không có ca máy KHÔNG hợp gói.
5. Vì sao không có ca đó? Chưa có nghiệp vụ "máy không hợp gói phải được nói rõ", nên không ai viết test âm cho nó.

**1 How:** biến thành nghiệp vụ IN-01..IN-03 có mã riêng, mỗi mã in việc cần làm và tên gói; test
P/N/B; E2E chạy `install.sh` của tarball thật trên chính các môi trường không hợp gói (container
musl/glibc 2.17/i386, runner macOS/Windows) trong ci-linux, release.yml (chặn tag, G23), ci-macos,
ci-windows.

**E194 — tài liệu chỉ kênh chưa phát hành**

1. Vì sao người dùng chạy `paru -S textvn` báo không có gói? AUR chưa có gói TextVN.
2. Vì sao README ghi có? Tài liệu viết cùng lúc dựng PKGBUILD/ci-aur (0.2.34) và PPA (0.2.35), trước bước đẩy lên kênh.
3. Vì sao chưa đẩy? Bước đẩy cần tài khoản AUR/khoá Launchpad của chủ repo, vẫn treo.
4. Vì sao không ai sửa tài liệu? Không có gate đối chiếu tài liệu với tài sản phát hành thật.
5. Vì sao không có gate? Quy trình B4 kiểm "có cập nhật tài liệu" chứ không kiểm "tài liệu chỉ tới thứ đang tồn tại".

**1 How:** gate E194 trong `unit_e193_pkg_fit`; khi kênh lên thật phải sửa tài liệu và gate cùng PR.

## 4. DFMEA

| Chức năng | Kiểu hỏng | Hậu quả | Nguyên nhân | Biện pháp | S | O | D | RPN |
|---|---|---|---|---|---|---|---|---|
| IN-01 | Máy Linux bị báo E_WRONG_OS | Không cài được | `uname -s` lạ | Chỉ khớp `Linux`; mọi distro thật trả `Linux`; test N | 8 | 1 | 2 | 16 |
| IN-01 | Bash 3.2 (macOS) lỗi cú pháp trước khi tới kiểm OS | Lỗi khó hiểu thay cho E_WRONG_OS | `textvn-common.sh` dùng cú pháp bash 4 ở mức nạp | E2E runner macOS chạy bằng `/bin/bash`, cấm `syntax error`/`command not found` | 4 | 2 | 2 | 16 |
| IN-01 | WSL bị chặn | Người dùng WSLg không cài được | Coi WSL như sai OS | W_WSL chỉ cảnh báo, test rc 0 | 5 | 1 | 2 | 10 |
| IN-02 | Máy 64-bit hợp lệ bị báo E_OS_32BIT | Không cài được | Đọc nhầm ELF (bash là script/wrapper) | `readlink -f` rồi đọc ELF; không đọc được ⇒ dùng `uname -m`; test userland thật = `uname -m` | 8 | 2 | 2 | 32 |
| IN-02 | Container multiarch (qemu-user) báo sai | Báo sai mã | bash chạy qua binfmt khác nhân | Userland đúng là kiến trúc của gói cần chạy; E185 so với userland | 4 | 2 | 3 | 24 |
| IN-03 | glibc hợp lệ bị báo cũ | Không cài được | So chuỗi thay vì số; số có `0` đầu | So số thập phân `10#`; test 2.100, 2.08, 3.0 | 8 | 1 | 1 | 8 |
| IN-03 | Đổi mức glibc khi build mà quên installer | Báo sai mức | Hai nơi giữ số | Test khoá `TV_MIN_GLIBC` với `--max-glibc` build-linux.sh | 6 | 2 | 1 | 12 |
| IN-03 | Musl có gcompat bị chặn dù chạy được | Không cài được | gcompat không đủ cho GTK/IBus của gói | Chặn có chủ đích, thông báo nói "chưa có gói cho musl" | 3 | 2 | 3 | 18 |
| Tài liệu | Hướng dẫn lệch tên tài sản | Người dùng tìm không thấy gói | Đổi tên ở release.yml | Gate E194 so tên với release.yml | 6 | 1 | 1 | 6 |

Không dòng nào RPN > 100 hay S ≥ 9 với O ≥ 3.

## 5. DRBFM (thay đổi so với 0.2.117)

| Thay đổi | Điểm lo ngại | Ảnh hưởng tới | Xử lý / bằng chứng |
|---|---|---|---|
| `tv_check_host_os` chạy đầu `install.sh`, `textvn-portable.sh` | Thêm một bước trước mọi luồng cũ | Mọi người dùng Linux | Trên Linux chỉ đọc `uname -s` + `/proc/sys/kernel/osrelease`; 13 distro E2E (distro matrix) vẫn chạy qua bước này |
| `tv_check_pkg_arch` dùng userland thay `uname -m` | Đổi nguồn sự thật của E185 | Test E185, distro matrix arm64 | `TV_HOST_ARCH_OVERRIDE` vẫn điều khiển cả hai; `unit_e185_arch_mismatch` xanh không đổi |
| `tv_check_host_libc` trước bước chạy thử binary | Có thể chặn máy trước đây cài được | Distro glibc ≥ 2.28 | Mức 2.28 = mức tối thiểu binary EL8 thật sự cần (`check-elf-abi --max-glibc 2.28`); dưới mức này binary vốn không chạy |
| Bỏ AUR/PPA/`.deb` khỏi tài liệu | Người đã quen lệnh đó | Không ai (kênh chưa có) | Ghi rõ "chưa phát hành" |
| Thêm bước CI (ci-linux, release.yml, ci-macos, ci-windows) | Thời gian CI, phụ thuộc Docker Hub | CI | 4 container nhỏ, ~1 phút; image chính thức |

## 6. Review và audit cuốn chiếu

| Vòng | Phát hiện | Xử lý |
|---|---|---|
| 1 (thiết kế) | README/hướng dẫn chỉ AUR, PPA, `.deb` arm64 chưa tồn tại | E194, sửa tài liệu + gate |
| 1 | `enterprise-deployment.md` cũng chỉ PPA, ví dụ chỉ có gói x86_64 | Sửa, dùng `$(uname -m)` cho đội máy lẫn Graviton |
| 2 (E2E thật) | Alpine không có bash, môi trường không có mạng tới kho apk | Dùng image chính thức `bash:5.2` (Alpine, musl) — không cần mạng |
| 2 | Container `i386/debian` có thể báo `uname -m` = i686 (personality linux32) | Script E2E chấp nhận cả hai nhánh, nhánh x86_64 bắt buộc E_OS_32BIT |
| 3 | Gợi ý tên Debian cho máy aarch64 in "aarch64" thay vì "arm64" | Ánh xạ amd64/arm64, test kiểm chữ `arm64`/`amd64` |
| 4 (chạy thử `release.yml` 48954028427) | Một job E2E đỏ vì Docker Hub trả 502 khi kéo `ubuntu:22.04` — cùng lớp với container mới của E193 | E195 (dưới đây) |

## 7. E195 — kéo image Docker không thử lại

**5 Why.** (1) Vì sao job đỏ? `docker run` thoát 125 do registry trả 502. (2) Vì sao một lỗi mạng
làm đỏ cả job? `docker run` tự kéo image và chỉ thử một lần. (3) Vì sao không thử lại? Không bước nào
kéo image riêng; lớp lỗi mạng CI chỉ được xử lý cho apt/dnf/zypper/cargo (E137, E181, E153).
(4) Vì sao lớp đó sót Docker? Gate `apt-retry` chỉ quét trình quản lý gói. (5) Vì sao không ai thấy
sớm? Docker Hub hiếm khi lỗi, và PR này thêm 4 container mới làm tăng xác suất gặp.

**1 How.** `scripts/docker-pull-retry.sh` (5 lần, nghỉ 5/10/20/40 s, timeout 600 s mỗi lần) ngay
trước mọi `docker run`; gate `apt-retry` → `find_docker_run_without_pull` (test P: `docker run` trần
có/không thụt lề; N: có pull trong 3 dòng trước, comment, chuỗi trong `echo`; B: cách 3 dòng qua,
4 dòng đỏ).

| DFMEA | S | O | D | RPN |
|---|---|---|---|---|
| Registry lỗi kéo dài > ~75 s (5 lần) vẫn đỏ | 4 | 2 | 1 | 8 |
| `docker run` mới thêm sau này thiếu pull-retry | 4 | 3 | 1 | 12 (gate bắt) |

**DRBFM.** Thêm một lệnh `docker pull` trước mỗi `docker run`: image đã có trên runner vẫn kéo lại
để lấy đúng bản mới nhất của tag (giống hành vi trước khi có cache), tốn vài giây; không đổi nội
dung container.

## 8. E196 — lưu cài đặt đúng lúc rời ô bị bộ gõ đè mất

Lộ ra ở chạy thử `release.yml` 48960587819 (`e2e_ibus` Ubuntu 26.04, lượt `--system`): cấu hình
`assist.mode=highlight` test vừa ghi không bao giờ được nạp; nhật ký cho thấy tệp bị thay bằng bản
autocorrect cũ cộng `style_profile`.

**Nghiệp vụ CF-01 (bắt buộc):** mọi đường đọc-gộp-ghi `config.json` của bộ gõ không được làm mất bản ghi
chen của tiến trình khác (bảng cài đặt, CLI, người dùng sửa tay). Một nguồn: `textvn_config::doc::update_file_cas`.

**5 Why.** (1) Vì sao không có danh sách gợi ý? Bộ gõ chạy với cấu hình autocorrect cũ. (2) Vì sao cấu
hình cũ? Tệp highlight bị đè bằng bản cũ + hồ sơ học. (3) Vì sao bị đè? Rời ô ⇒ `persist_style_profile`
đọc tệp, gộp (có đọc policy), rồi ghi đè; test ghi trong khoảng đó. (4) Vì sao khoảng đó không được bảo
vệ? Đọc-gộp-ghi không so tệp có đổi giữa chừng không. (5) Vì sao chưa ai thấy? Khoảng hở chỉ vài ms,
chỉ lộ khi máy tải nặng; với người dùng thì biểu hiện là "đổi cài đặt xong thỉnh thoảng tự quay lại".

**1 How.** `update_file_cas` đọc lại nội dung tệp ngay trước khi ghi và so với bản đã gộp từ đó; khác ⇒
gộp lại trên bản mới (≤ 3 lần); vẫn đổi ⇒ bỏ lượt, phần học giữ trong bộ nhớ cho lần sau. Test P: không ghi chen ⇒
ghi một lần; ghi chen một lần ⇒ gộp trên bản mới. N: không có gì để ghi ⇒ không đụng tệp; tệp chưa có
⇒ không tạo. B: ghi chen mọi lượt ⇒ bỏ cuộc sau 3 lượt, giữ bản của người khác. E2E: `e2e_ibus` kiểm
`config.json` còn `highlight` ngay sau focus-out.

| DFMEA | S | O | D | RPN |
|---|---|---|---|---|
| Ghi chen rơi đúng khoảng giữa lần so cuối và rename (bản đầu tính "vài µs", thật ra gồm cả fsync file tạm ⇒ E198, mục 10) | 6 | 1 | 4 | 24 |
| Ghi chen liên tục ⇒ hồ sơ học không được lưu lượt này | 2 | 1 | 2 | 4 (giữ trong bộ nhớ, lưu lần sau) |

**DRBFM.** Thay đổi chỉ ở đường lưu hồ sơ học (macOS, Linux IBus/Fcitx5/Wayland). Windows gộp ở khay
(cùng tiến trình với bảng cài đặt) nên không đổi. Không đổi định dạng tệp; thêm tối đa 2 lần `stat`.

**Vòng audit (chạy thử `release.yml` 48967498359, job `windows`):** bản đầu so dấu vết kích thước/mtime/
inode. Test biên đỏ trên Windows: không có inode, hai lần ghi `USER1`/`USER2` cùng kích thước liền nhau
trùng mtime ⇒ không phát hiện ghi chen. Đổi sang so NỘI DUNG (đúng về nghĩa: ghi chen trùng nội dung thì
ghi đè không mất gì; không phụ thuộc hệ điều hành) + thêm ca dương "ghi chen cùng kích thước".

## 9. E197 — kho Tumbleweed lỗi metadata, zypper thử lại quá sát

**5 Why.** (1) Vì sao job đỏ? Ba lần `zypper install` đều "No provider" (exit 104). (2) Vì sao không có gói?
Kho OSS trả metadata lỗi, zypper bỏ qua kho. (3) Vì sao ba lần thử đều hỏng? Mỗi lần ~9 s, nghỉ 15 s —
cả ba rơi trong cùng sự cố vài phút. (4) Vì sao `tv_pkg` không lường? E181 chỉ thiết kế cho mirror TREO
(timeout), không cho kho trả lỗi nhanh. (5) Vì sao log không chỉ ra kho nào? Chỉ in 20 dòng cuối, lỗi
refresh nằm phía trên.

**1 How.** `tv_pkg`: nghỉ 30/60 s; lần thử lại với zypper `clean --metadata` + `refresh --force` (90 s);
in dòng lỗi kho. Tumbleweed tắt non-oss/openh264. Trần thời gian cả hàm 3 × 420 + 90 + 2 × 90 s < 26 phút,
dưới timeout 30 phút của job. Gate `scripts/test-tv-pkg.sh` (P: lỗi 2 lần rồi được, nghỉ 30→60, refresh
trước lần 2/3; N: lỗi cả 3 ⇒ rc 1, không nghỉ sau lần cuối, dnf không gọi zypper refresh; B: được ngay ⇒
không refresh, không nghỉ).

| DFMEA | S | O | D | RPN |
|---|---|---|---|---|
| Sự cố kho kéo dài > ~2 phút vẫn đỏ | 4 | 2 | 1 | 8 |
| Thời gian thử lại vượt timeout job | 4 | 1 | 2 | 8 |

**DRBFM.** Chỉ đổi script kiểm thử CI; job xanh lần đầu không đổi hành vi (không refresh, không nghỉ).

## 10. E198 — bản sửa E196 còn hở khe fsync

Lộ ra ở chạy thử `release.yml` 48983954206 (`0d310f26`), job `Linux E2E (RHEL 9 / AlmaLinux 9)`:
`FAIL ghost preview` + `suggest Tab phát→phát triển got="phát"`. Trước đây dạng lỗi này bị xếp vào flake
E146 và chạy lại; lần này đọc khối `--- textvn.log` trước khi kết luận.

**Nghiệp vụ CF-01 (bổ sung):** bước so "tệp có bị ghi chen không" phải là việc CUỐI CÙNG trước `rename`;
mọi I/O chậm (ghi file tạm, fsync) phải xong trước đó.

**5 Why.** (1) Vì sao không có ghost/Tab? Bộ gõ không bật gợi ý từ. (2) Vì sao? Cấu hình suggest 71 byte
không bao giờ được nạp; tệp đi 416 → 496 (hồ sơ học gộp vào bản cũ, mất `"suggest"`). (3) Vì sao vẫn đè
khi đã có E196? `update_file_cas` so nội dung trước khi `atomic_write` ghi file tạm + fsync; test ghi trong
lúc fsync thì rename đè mất. (4) Vì sao khe đó lớn? fsync trên đĩa runner bận mất hàng chục ms. (5) Vì sao
audit E196 bỏ sót? DFMEA E196 mô tả khe là "vài µs giữa lần so cuối và rename", không đọc lại thân
`atomic_write` để thấy fsync nằm giữa; test E196 chỉ ghi chen trong closure gộp (trước bước so).

**1 How.** `atomic_write_guarded`: ghi + fsync file tạm, rồi mới gọi guard đọc lại và so nội dung, ngay
trước `rename`; khác ⇒ xoá file tạm, gộp lại trên bản mới (≤ 3 lượt). `atomic_write` gọi cùng hàm với guard
luôn đúng (không đổi hành vi). Test `e198_ghi_chen_trong_khe_fsync_khong_bi_de` dùng hook chạy sau fsync:
P: ghi chen trong khe fsync ⇒ kết quả là bản ghi chen + hồ sơ học; N: không ghi chen ⇒ một lượt; B: ghi chen
mọi lượt ⇒ WouldBlock, giữ bản người khác, không rác file tạm. E2E: `e2e_ibus` kiểm config.json còn
`suggest` sau pha suggest (cùng kiểu kiểm `highlight` của E196).

| DFMEA | S | O | D | RPN |
|---|---|---|---|---|
| Ghi chen rơi giữa lần so cuối và `rename` (một lời gọi hệ thống, không I/O đĩa) | 6 | 1 | 4 | 24 |
| Ghi chen liên tục ⇒ hồ sơ học bỏ lượt này | 2 | 1 | 2 | 4 (giữ trong bộ nhớ, lưu lần sau) |
| File tạm sót lại khi guard từ chối | 2 | 1 | 1 | 2 (xoá ở mọi nhánh không rename; test B kiểm) |

**DRBFM.** Chỉ đổi thứ tự trong `atomic_write` (so sau fsync thay vì trước khi ghi) cho đường đọc-gộp-ghi.
Mọi caller `atomic_write` khác giữ hành vi cũ. Không đổi định dạng tệp; thêm một lần đọc tệp mỗi lượt.

## 11. E199 — đột biến ARM-W5b không khôi phục được DLL đang bị nạp (CI Windows ARM64)

Lộ ra ở PR #410 (run 48989163210, `Windows ARM64 native`), không liên quan diff của PR.

**Nghiệp vụ TS-01 (bắt buộc):** mọi bước kiểm thử tráo tệp trong thư mục cài phải khôi phục được bản gốc
cả khi bản tráo đang bị một tiến trình nạp; lỗi dọn dẹp không được im lặng.

**5 Why.** (1) Vì sao job đỏ? `Rename-Item` bản sao lưu về `textvn-tsf.dll` báo tệp đã tồn tại. (2) Vì sao
còn tệp? `Remove-Item` bản đột biến thất bại. (3) Vì sao? Bản đột biến (DLL ARM64 đặt ở đường dẫn
InprocServer32) bị một tiến trình ARM64 đang chạy nạp vì TSF đã bật sau khi cài máy. (4) Vì sao không thấy
ngay? `-ErrorAction SilentlyContinue` nuốt lỗi xoá. (5) Vì sao trước đây xanh? Phải có tiến trình ARM64 dùng
TSF lấy focus đúng lúc đột biến (vài trăm ms) — phụ thuộc thời điểm.

**1 How.** `Restore-SwappedDll`: xoá; không được thì đổi tên sang `.e199-<guid>.old` (NTFS cho đổi tên tệp
đang map, không ai nạp theo tên đó), khôi phục bản thật, kiểm tra tồn tại. Test `test-dll-swap.ps1`: P —
không bị nạp ⇒ xoá, không còn tệp thừa; B — DLL nạp thật bằng LoadLibrary ⇒ dời sang .old, bản thật về đúng
chỗ (test tự kiểm là xoá thật sự thất bại, tránh test vô giá trị); N — thiếu bản sao lưu ⇒ lỗi E199, không
đụng tệp hiện có.

| DFMEA | S | O | D | RPN |
|---|---|---|---|---|
| Tệp `.old` còn lại trong thư mục cài sau test (đang bị nạp) | 2 | 2 | 2 | 8 (gỡ cài đặt sau đó xoá cả thư mục; chỉ trên runner) |
| Đổi tên cũng bị chặn (tệp mở không có FILE_SHARE_DELETE) | 4 | 1 | 1 | 4 (báo lỗi rõ, không im lặng) |

**DRBFM.** Chỉ đổi script kiểm thử CI Windows; không đổi bộ cài hay sản phẩm.

## 12. E202 — e2e-desktop: phím đầu đi thô trước khi Fcitx5 nạp addon

**Nghiệp vụ TS-02 (bắt buộc):** kịch bản gõ thật chỉ bắt đầu ca khi đã CHỨNG MINH engine biến đổi phím
(thăm dò bằng một từ thật), không dựa vào tên IM hay thời gian chờ cố định.

**5 Why.** (1) `dduocj → dddược`? Vài phím đầu đi thô. (2) Vì sao? Engine chưa nhận context. (3) Vì sao?
Fcitx5 nạp addon textvn lười đúng lúc `-s textvn`, script chạy ca ngay. (4) Vì sao vòng chờ `-n` không đủ?
Tên IM đổi trước khi addon sẵn sàng. (5) Vì sao hiếm? Chỉ lộ khi runner chậm lúc nạp addon.

**1 How.** `fcitx5_select_textvn_ready`: chọn tới khi `-n` khớp + thăm dò `chaof → chào` (≤ 6 lần) trước ca
đầu, ở cả 4 nhánh Fcitx5. Không đạt vẫn chạy ca để lỗi thật lộ ra.

| DFMEA | S | O | D | RPN |
|---|---|---|---|---|
| Thăm dò che mất lỗi "từ đầu tiên" thật của sản phẩm | 5 | 1 | 3 | 15 (người dùng chọn IM xong mới gõ; E184-b vẫn kiểm từ đầu tiên ở Windows) |
| Engine không bao giờ sẵn sàng ⇒ thêm ~10 s | 2 | 1 | 1 | 2 |

**DRBFM.** Chỉ đổi script kiểm thử CI Linux; sản phẩm không đổi.
