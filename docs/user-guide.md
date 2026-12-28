# Hướng dẫn sử dụng TextVN

Tài liệu này hướng dẫn cài TextVN, bật bộ gõ và dùng từng tính năng trên Windows, macOS và Linux. Cách
gõ và tuỳ chọn giống nhau trên cả ba hệ điều hành. Chỗ nào khác nhau đều được ghi rõ.

Mới dùng lần đầu? Bạn chỉ cần đọc mục 1 (phần của hệ điều hành bạn dùng), mục 2 và mục 3.

Gặp lỗi khó? Xem thêm [Khắc phục sự cố](TROUBLESHOOTING.md).

**Mục lục**

1. [Cài đặt](#1-cài-đặt)
   - [Cập nhật lên bản mới](#cập-nhật-lên-bản-mới)
2. [Bật và tắt tiếng Việt](#2-bật-và-tắt-tiếng-việt)
3. [Kiểu gõ](#3-kiểu-gõ)
4. [Gõ lẫn tiếng Anh](#4-gõ-lẫn-tiếng-anh)
5. [Bảng điều khiển](#5-bảng-điều-khiển)
6. [Gợi ý từ và cụm từ](#6-gợi-ý-từ-và-cụm-từ)
7. [Trợ lý chính tả và ngữ pháp](#7-trợ-lý-chính-tả-và-ngữ-pháp)
8. [Biểu tượng cảm xúc (emoji)](#8-biểu-tượng-cảm-xúc-emoji)
9. [Gõ tắt và Từ điển EN](#9-gõ-tắt-và-từ-điển-en)
10. [Tiện ích văn phòng](#10-tiện-ích-văn-phòng)
11. [Công thức toán, lý, hoá](#11-công-thức-toán-lý-hoá)
12. [Tệp cấu hình](#12-tệp-cấu-hình)
13. [Sự cố thường gặp](#13-sự-cố-thường-gặp)
14. [Kiểm tra tệp tải về](#14-kiểm-tra-tệp-tải-về)

---

## 1. Cài đặt

Tải bản mới nhất ở trang [Releases](https://github.com/hunglinhpt/TextVN/releases).

### Windows

| Cách | Làm thế nào | Hợp với |
|---|---|---|
| **Bộ cài cho tài khoản** | Chạy `TextVN-setup-<phiên bản>-windows-x64.exe` → Tiếp → Cài. Cài vào `%LOCALAPPDATA%\Programs\TextVN`, không hỏi quyền admin (Windows không nhận TSF thì xem dưới). | Máy cá nhân, dùng lâu dài. Tự khởi động cùng Windows, gỡ được trong Settings → Apps. |
| **Bộ cài cho cả máy** | Chạy `TextVN-setup-<phiên bản>-windows-x64-machine.exe`. Cài vào Program Files, hỏi quyền admin một lần. | Máy nhiều tài khoản, Windows 11 Enterprise, máy công ty. |
| **Bản giải nén** | Giải nén `TextVN-portable-<phiên bản>-windows-x64-*.zip` rồi nhấn đúp `TextVN.exe`. | Máy mượn, USB, dùng thử. Chỉ ghi vào Program Files khi bạn đồng ý UAC. Máy không có quyền admin vẫn gõ được bằng chế độ tương thích (xem dưới). |
| **Microsoft Store** | Mở [TextVN trên Microsoft Store](https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB) → *Tải*, hoặc gõ `winget install --id 9NV2R7JNNFGK -s msstore`. Sau đó mở TextVN **một lần** để app đăng ký bộ gõ cho bạn. | Muốn Store tự cập nhật; gói do Microsoft ký. |

Máy Windows 11 ARM64 (Snapdragon, NVIDIA, Copilot+ PC) dùng tệp có chữ `windows-arm64` trong tên.

**Lần đầu chạy.** TextVN tự đăng ký bộ gõ cho tài khoản Windows đang dùng. Nhấn `Win + Space` và chọn
**TextVN**. Nếu không thấy: mở Bảng điều khiển, bấm *Thoát*, mở TextVN lại, rồi thử `Win + Space` lần
nữa. Nâng cấp lên bản mới vẫn giữ nguyên kiểu gõ, tuỳ chọn và thiết lập riêng cho từng ứng dụng.

**Đã đăng ký mà vẫn chưa gõ được bằng TSF (Windows 11 24H2 trở lên, máy công ty).** Windows chỉ nạp bộ
gõ TSF được đăng ký cho cả máy, việc này cần quyền admin. Bản cài cho tài khoản và bản giải nén tự xử lý
khi mở:

1. Tài khoản có quyền admin: TextVN hỏi UAC **một lần**, chép bộ gõ vào
   `C:\Program Files\TextVN-PortableTSF` rồi dùng TSF. Bấm *Cancel* thì TextVN gõ bằng chế độ tương thích.
2. Tài khoản không có quyền admin (máy công ty, `register.log` ghi dòng `(E184)`): TextVN tự chuyển sang
   **chế độ tương thích** (hook bàn phím `textvn-hook.exe`, giống UniKey) và gõ được ngay, không cần nhờ IT.
   Bản Windows ARM64 không có chế độ này; khi đó cần IT cài bản cho cả máy.
   Ở chế độ tương thích: click chuột hay khoá máy giữa chừng thì chữ gõ tiếp là từ mới; thanh địa chỉ
   Chrome/Edge và ô Excel có gợi ý bôi đen vẫn gõ `dd` ra `đ`; game và phím tắt một chữ nhận đúng phím;
   bàn phím US-International vẫn gõ `'` `e` ra `é`; ô mật khẩu không bị thêm dấu. App chạy quyền quản
   trị nhận phím nguyên văn (không dấu, không mất chữ) vì Windows không cho app thường gửi phím vào đó.
   Từ 0.2.122, chế độ này cũng hiện bảng gợi ý của Trợ lý khi bạn dừng gõ: bấm `Alt+1…3` hoặc chuột để sửa,
   `Esc` để đóng. Trợ lý chỉ chạy khi đang bật tiếng Việt, và chưa có `Ctrl+Space` hay tự sửa.
3. Muốn mọi tài khoản trên máy đều dùng TSF: IT cài bản `-machine.exe` một lần.

Bản Store không xin quyền admin và không có chế độ tương thích: dùng bản `-machine.exe` nếu Windows từ chối.
Đừng tự chạy `textvn-cli.exe` của bản giải nén bằng quyền admin; để TextVN tự hỏi UAC.

**Gỡ cài đặt.** Bản cài và bản Store: Settings → Apps → TextVN → Uninstall. Bản giải nén: chuột phải
`uninstall.ps1` → *Run with PowerShell* (script chỉ xoá đúng tệp của TextVN; nếu bộ gõ đã được chép vào
Program Files, script hỏi quyền admin một lần để gỡ bản chép). Mục **Gỡ cài đặt** trên
menu khay làm đúng việc tương ứng cho từng loại. Cấu hình của bạn được giữ lại.

**Cài hàng loạt (quản trị viên).** Bộ cài hỗ trợ cài im lặng:

```
TextVN-setup-<phiên bản>-windows-x64.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
```

- Cài cho mọi người dùng: dùng bản `-machine.exe`, hoặc thêm `/ALLUSERS` khi chạy bản thường bằng
  quyền admin.
- Chế độ im lặng trả mã thoát 0 khi chép đủ tệp và không tự mở app. Từ 0.2.125, cài cho mọi người dùng
  đăng ký luôn bộ gõ với Windows; mỗi người dùng chỉ cần mở TextVN lần đầu (hoặc đăng nhập lại) để có
  TextVN trong danh sách bàn phím. Lỗi đăng ký ghi ở `%LOCALAPPDATA%\TextVN\logs\register.log`.
- Chỉ khi cài có giao diện mà đăng ký thất bại, bộ cài mới trả mã thoát 10.
- Tệp `.msix` trên GitHub là gói nộp Store, chưa ký, nên không cài trực tiếp được.

### macOS (13 Ventura trở lên, Apple Silicon và Intel)

TextVN trên macOS gồm hai phần: `TextVN-IM.app` (bộ gõ) và `TextVN.app` (biểu tượng trên thanh menu và
cửa sổ Cài đặt). Không cần cài thêm gì khác.

**Cách nên dùng — Homebrew** (tự đặt đúng chỗ, cập nhật bằng `brew upgrade`):

```bash
brew install --cask hunglinhpt/tap/textvn
```

**Hoặc bộ cài `.pkg`.** Tải `TextVN-mac-v<phiên bản>.pkg` rồi mở, hoặc cài riêng cho bạn mà không cần sudo:

```bash
installer -pkg TextVN-mac-v<phiên bản>.pkg -target CurrentUserHomeDirectory
```

**Hoặc bản nén** `TextVN-macos-universal-v<phiên bản>.zip`:

```bash
cp -R TextVN-IM.app ~/Library/Input\ Methods/
cp -R TextVN.app ~/Applications/
xattr -dr com.apple.quarantine ~/Library/Input\ Methods/TextVN-IM.app ~/Applications/TextVN.app
```

**Bật bộ gõ** (làm một lần, cách cài nào cũng vậy):

1. Mở `TextVN.app` một lần để app đăng ký bộ gõ.
2. System Settings → Keyboard → Input Sources → Edit… → **+** → Vietnamese → **TextVN**.

Chuyển giữa các bộ gõ bằng `Control + Space` hoặc menu Input Source trên thanh menu.

Bản macOS chưa được Apple xác nhận (notarize), nên lần đầu mở Gatekeeper sẽ chặn. Vào System Settings → Privacy &
Security → **Open Anyway** (macOS 15 không còn cách chuột phải → Open).

**Gỡ cài đặt.** Thanh menu TextVN → **Gỡ cài đặt TextVN...**, rồi bỏ TextVN khỏi Input Sources nếu còn.
Với Homebrew: `brew uninstall --cask textvn` (thêm `--zap` để xoá cả cấu hình). Cấu hình nằm ở
`~/Library/Application Support/TextVN`.

### Linux

Có hai cách cài. **Cách 1 (nên dùng): cài từ kho gói của bản phân phối.** Máy tự cập nhật TextVN cùng
các gói khác (`apt upgrade`, `dnf upgrade`, `zypper update`), gỡ bằng trình quản lý gói như mọi ứng dụng.
**Cách 2: gói tarball** tải từ trang Releases, dùng cho bản phân phối chưa có kho (Arch, Alpine…), máy
không được thêm kho ngoài, hoặc khi muốn chạy thử không cài.

#### Cách 1: cài từ kho gói

Mỗi bản phát hành được tự động đẩy lên ba kho: **Launchpad PPA** (Ubuntu), **Fedora COPR** (Fedora và dòng
RHEL) và **openSUSE Build Service — OBS** (openSUSE, SLES, Debian). Gói trên PPA và trong tệp phát hành
ký bằng khoá GPG phát hành của TextVN (`3921595A…C7F4A822`); COPR và OBS ký bằng khoá của chính dịch vụ.
Chọn dòng đúng với máy của bạn (xem tên và phiên bản bằng `cat /etc/os-release`):

| Bản phân phối | Kho | CPU | Bộ gõ trong gói |
|---|---|---|---|
| Ubuntu 22.04 LTS, 24.04 LTS, 26.04 LTS và bản Ubuntu mới nhất; Linux Mint 21/22, Pop!_OS, Zorin OS, elementary OS (dựa trên các bản Ubuntu đó) | PPA `ppa:hunglinhpt/textvn` | x86_64, aarch64 | IBus + Fcitx5 |
| Fedora (3 bản mới nhất) | COPR `hunglinhpt/textvn` | x86_64, aarch64 | IBus + Fcitx5 |
| RHEL, AlmaLinux, Rocky Linux, Oracle Linux 8, 9, 10 | COPR `hunglinhpt/textvn` (nhánh EPEL) | x86_64, aarch64 | Chỉ IBus (EPEL không có Fcitx5). Bản 8 dùng giao diện cài đặt GTK3 |
| openSUSE Tumbleweed, openSUSE Leap 16.0 | OBS `home:hunglinhpt:textvn` | x86_64 | IBus + Fcitx5 |
| SLES 15 SP7 | OBS `home:hunglinhpt:textvn` | x86_64 | IBus + Fcitx5 (Fcitx5 cần bật SUSE Package Hub) |
| Debian 12, Debian 13 | OBS `home:hunglinhpt:textvn` | x86_64 | IBus + Fcitx5 |

*Máy **RISC-V 64-bit** (`riscv64`) trên Ubuntu, Debian, openSUSE…:* ba kho PPA/COPR/OBS hiện dựng gói cho
`x86_64` và `aarch64`; trên RISC-V bạn dùng gói tarball `TextVN-<phiên bản>-linux-riscv64.tar.gz` ở mục
[Cài từ gói nén (tarball)](#cài-từ-gói-nén-tarball) bên dưới.

**Ubuntu, Linux Mint, Pop!_OS** (máy báo không có lệnh `add-apt-repository` thì chạy trước
`sudo apt install -y software-properties-common`):

```bash
sudo add-apt-repository -y ppa:hunglinhpt/textvn
sudo apt update
sudo apt install -y textvn
```

**Fedora**, **RHEL / AlmaLinux / Rocky Linux / Oracle Linux 8, 9, 10:**

```bash
sudo dnf install -y 'dnf-command(copr)'
sudo dnf copr enable -y hunglinhpt/textvn
sudo dnf install -y textvn
```

Trên RHEL không cần bật EPEL: gói chỉ cần IBus và GTK có sẵn trong kho của Red Hat. Oracle Linux báo
không nhận ra bản phân phối thì ghi rõ nhánh: `sudo dnf copr enable -y hunglinhpt/textvn epel-9-$(uname -m)`
(đổi `9` theo bản của máy).

**openSUSE Tumbleweed** (Leap 16.0 thay `openSUSE_Tumbleweed` bằng `openSUSE_Leap_16.0`, SLES 15 SP7
thay bằng `SLE_15_SP7`). Lần đầu `zypper refresh` hỏi tin khoá của kho: gõ `a` (luôn tin):

```bash
sudo zypper addrepo --refresh https://download.opensuse.org/repositories/home:/hunglinhpt:/textvn/openSUSE_Tumbleweed/home:hunglinhpt:textvn.repo
sudo zypper refresh
sudo zypper install textvn
```

**Debian 13** (Debian 12 thay cả hai chỗ `Debian_13` bằng `Debian_12`):

```bash
sudo apt install -y curl gpg
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://download.opensuse.org/repositories/home:/hunglinhpt:/textvn/Debian_13/Release.key | sudo gpg --dearmor --yes -o /etc/apt/keyrings/textvn.gpg
echo 'deb [signed-by=/etc/apt/keyrings/textvn.gpg] https://download.opensuse.org/repositories/home:/hunglinhpt:/textvn/Debian_13/ /' | sudo tee /etc/apt/sources.list.d/textvn.list
sudo apt update
sudo apt install -y textvn
```

Cài xong, đăng xuất rồi đăng nhập lại một lần, sau đó chọn **Vietnamese (TextVN)** bằng `Super + Space`
hoặc trong *Cài đặt → Bàn phím* (GNOME), `fcitx5-configtool` (KDE).
Gói cài vào `/usr` cho mọi tài khoản trên máy. **Gỡ:** `sudo apt remove textvn`, `sudo dnf remove textvn`
hoặc `sudo zypper remove textvn` (cấu hình của từng tài khoản ở `~/.config/TextVN` được giữ lại).
Bản tarball đã cài cho cả máy được gói mới tự gỡ. Bản tarball cài riêng cho tài khoản thì gỡ bằng
`~/.local/share/textvn/uninstall.sh`, xem [Cập nhật lên bản mới](#cập-nhật-lên-bản-mới).

#### Cách 2: gói tarball

**Chọn đúng gói.** TextVN phát hành **ba** gói tarball Linux, mỗi gói dùng chung cho mọi bản phân phối
(Ubuntu, Debian, Fedora, RHEL, SUSE, Arch…). Tên gói là `TextVN-<phiên bản>-linux-<kiến trúc>.tar.gz`,
trong đó `<kiến trúc>` đúng bằng chữ mà lệnh `uname -m` in ra.

| Máy của bạn | `uname -m` | Tải gói |
|---|---|---|
| PC, laptop Intel/AMD; máy chủ và máy ảo đám mây thông thường (EC2 t3, m5, c5…; Azure, Google Cloud loại x86) | `x86_64` | `TextVN-<phiên bản>-linux-x86_64.tar.gz` |
| Máy ARM 64-bit: NVIDIA Jetson / DGX Spark, AWS Graviton (EC2 t4g, m7g, c7g…), Ampere, Raspberry Pi 4/5 chạy hệ điều hành 64-bit, laptop Snapdragon chạy Linux, máy ảo Linux trên Mac Apple Silicon | `aarch64` | `TextVN-<phiên bản>-linux-aarch64.tar.gz` |
| Máy RISC-V 64-bit chạy Ubuntu 22.04 trở lên, Debian 13 hoặc openSUSE Tumbleweed (mới kiểm thử trên máy giả lập, chưa thử trên bo mạch thật) | `riscv64` | `TextVN-<phiên bản>-linux-riscv64.tar.gz` |

Một số trường hợp **không có gói dựng sẵn**. `./install.sh` nhận ra và dừng với mã lỗi, ghi rõ cần làm gì:

| Trường hợp | Cách nhận ra | Mã lỗi | Nên làm |
|---|---|---|---|
| Hệ điều hành 32-bit trên máy 64-bit (vd. Raspberry Pi OS 32-bit trên Pi 4/5) | `getconf LONG_BIT` in `32` | `E_OS_32BIT` | Cài bản 64-bit của hệ điều hành rồi dùng gói theo `uname -m` |
| Máy 32-bit thuần (`i686`, `armv7l`) | `uname -m` | `E_ARCH_MISMATCH` | TextVN chỉ có gói 64-bit |
| Bản phân phối dùng musl (Alpine, Void musl) | `ldd --version` có chữ `musl` | `E_LIBC_MUSL` | Dùng bản phân phối glibc |
| glibc cũ hơn 2.28 (CentOS/RHEL 7, Ubuntu 18.04); riêng máy RISC-V: cũ hơn 2.35 | `getconf GNU_LIBC_VERSION` | `E_GLIBC_TOO_OLD` | Nâng cấp hệ điều hành, hoặc dựng từ mã nguồn |
| Tải gói Linux về máy Mac hoặc Windows | — | `E_WRONG_OS` | Dùng bộ cài macOS hoặc Windows mà script ghi ra |
| Cài trong WSL trên Windows | — | `W_WSL` (cảnh báo) | Cài được, nhưng chỉ gõ trong ứng dụng Linux. Muốn gõ trong ứng dụng Windows thì cài bản Windows |
| Tải nhầm gói `x86_64`/`aarch64`/`riscv64` | `uname -m` | `E_ARCH_MISMATCH` | Tải gói có tên script ghi ra |

Gói cho Arch (AUR) chưa phát hành; trên Arch, Manjaro, EndeavourOS dùng tarball.

Gói chạy trên các dòng sau:

| Dòng | Đã kiểm thử trên | Giao diện cài đặt |
|---|---|---|
| RHEL 8 | RHEL 8.10, Rocky 8, AlmaLinux 8, Oracle Linux 8 | GTK 3 |
| RHEL 9 | RHEL 9, Rocky 9, AlmaLinux 9, Oracle Linux 9 | GTK 3 |
| SUSE | SLES 15 SP6, openSUSE Leap 15.6 | GTK 3 |
| Ubuntu 22.04 | Ubuntu 22.04, Linux Mint 21, Pop!_OS 22.04 | GTK 4 |
| Debian 12 | Debian 12 (GNOME, KDE, Xfce, MATE) | GTK 4 |
| Ubuntu 24.04 | Ubuntu 24.04 | GTK 4 |
| Fedora | Fedora Workstation và KDE Spin | GTK 4 |
| Arch | Arch, Manjaro, EndeavourOS | GTK 4 |

Dùng được với IBus hoặc Fcitx5, trên X11 lẫn Wayland. Máy chỉ có KDE/Fcitx5 không cần cài IBus.

Giải nén, rồi **chạy trực tiếp** script (không dùng `source` hay `.`):

```bash
tar xzf TextVN-*-linux-x86_64.tar.gz
cd TextVN-*-linux-x86_64
```

| Cách | Lệnh | Ghi chú |
|---|---|---|
| **Cài cho tài khoản** | `./install.sh` | Cài vào `~/.local`, không cần root. Script kiểm tra gói còn thiếu (`ibus`, `fcitx5`, `gtk3`, `gtk4`) và hỏi trước khi cài bằng `apt`/`dnf`/`zypper`/`pacman`. Thêm `--install-deps` để cài không hỏi, `--no-install-deps` để chỉ kiểm tra. Script cũng báo nếu bộ gõ cũ đang chạy song song (`ibus-unikey`, `bamboo`, `fcitx5-unikey`, `fcitx` v4…) và chỉ lệnh để tắt. |
| **Cài cho cả máy** | `sudo ./install.sh --system` | Nên dùng trên RHEL 8/9 và SLES 15. Cài vào `/usr`, cập nhật bộ nhớ đệm của IBus và nhãn SELinux. Mọi tài khoản dùng được ngay. |
| **Chạy không cài** | `./textvn-portable.sh` | Không ghi gì vào hệ thống. Trên GNOME Wayland, TextVN nạp vào IBus mà không khởi động lại `ibus-daemon`, nên terminal đang mở không bị đóng. Tắt bằng `./textvn-portable.sh stop`. Trên KDE Plasma Wayland nên dùng `./install.sh`. |

Cài xong, đăng xuất rồi đăng nhập lại một lần, sau đó chọn **Vietnamese (TextVN)** bằng `Super + Space`
hoặc trong *Cài đặt → Bàn phím* (GNOME), `fcitx5-configtool` (KDE).

**Gỡ cài đặt:** `~/.local/share/textvn/uninstall.sh` (hoặc `sudo /usr/share/textvn/uninstall.sh` nếu cài
cho cả máy). Thêm `--purge` để xoá cả cấu hình.

**Gói tối thiểu cần có** (script cài tự đề nghị cài nếu thiếu):

- RHEL, Rocky, Alma, Oracle 8–9: `sudo dnf install -y ibus ibus-libs gtk3`
- SLES 15, openSUSE Leap 15.6: `sudo zypper install -y ibus libgtk-3-0` (hoặc `fcitx5`)
- Ubuntu 22.04–24.04, Mint, Pop!_OS, Debian 12: `sudo apt install -y ibus libibus-1.0-5` (hoặc `fcitx5`)
- Fedora: `sudo dnf install -y ibus gtk4` (Workstation) hoặc `sudo dnf install -y fcitx5 gtk4` (KDE Spin)

**Dựng từ mã nguồn** (kiến trúc khác hoặc muốn tự biên dịch):

```bash
# Ubuntu / Debian
sudo apt install cargo cmake pkg-config g++ libibus-1.0-dev libgtk-4-dev ibus dbus libdbus-1-dev
./scripts/install_linux.sh

# RHEL 8/9, Rocky, AlmaLinux (RHEL 8 bật codeready-builder; Alma/Rocky 8: powertools; EL9: crb)
sudo dnf --enablerepo=powertools install -y gcc make cmake pkgconf-pkg-config ibus-devel gtk3-devel ibus dbus-daemon
./scripts/install_linux.sh

# SLES 15 / openSUSE Leap 15.6
sudo zypper install -y gcc-c++ cmake pkg-config ibus-devel gtk3-devel ibus
./scripts/install_linux.sh
```

Máy đã có `ibus-unikey` thì cứ giữ IBus. Chọn **Vietnamese (TextVN)** và nên bỏ *Unikey* khỏi danh sách
nguồn nhập để khỏi nhầm hai bộ gõ. Lệnh `textvn doctor` kiểm tra nhanh môi trường (OS, glibc, phiên
desktop, SELinux/AppArmor, IBus/Fcitx5, GTK).

### Cập nhật lên bản mới

TextVN không tự kết nối mạng để kiểm tra bản mới, đúng với cam kết không gửi hay nhận gì qua mạng. Cách
cập nhật tuỳ theo cách bạn đã cài:

| Bạn cài bằng | Cập nhật |
|---|---|
| Microsoft Store | Store tự cập nhật. Hoặc gõ `winget upgrade --id 9NV2R7JNNFGK` |
| Bộ cài `.exe` từ GitHub | Tải bộ cài mới ở trang [Releases](https://github.com/hunglinhpt/TextVN/releases) và chạy. Kiểu gõ, tuỳ chọn, gõ tắt và dữ liệu đã học được giữ nguyên. Theo dõi bản mới: bấm **Watch → Custom → Releases** trên trang GitHub |
| Bản giải nén | Thoát TextVN, giải nén bản mới đè lên thư mục cũ, mở lại `TextVN.exe`. Hoặc chuyển hẳn sang bộ cài `.exe` |
| Homebrew (macOS) | `brew upgrade --cask textvn` |
| Bộ cài `.pkg` (macOS) | Tải `.pkg` mới và cài, không cần gỡ bản cũ |
| Kho gói Linux (PPA, COPR, OBS) | Cập nhật cùng hệ thống: `sudo apt update && sudo apt upgrade`, `sudo dnf upgrade` hoặc `sudo zypper update` (trình cập nhật phần mềm của máy cũng tự báo) |
| Tarball Linux | Giải nén bản mới rồi chạy lại `./install.sh` (hoặc `sudo ./install.sh --system`) |

**Không cần tự gỡ bản cũ.** Từ bản 0.2.127, bộ cài tìm bản TextVN cũ trên máy, gỡ bản đó rồi cài bản mới, kể
cả khi bản cũ được cài theo cách khác. Kiểu gõ, tuỳ chọn, gõ tắt, macro và dữ liệu đã học được giữ nguyên.

| Bạn cài bản mới bằng | Bản cũ được tự gỡ |
|---|---|
| Bộ cài Windows cho cả máy (`-machine.exe`) | Bản cài cho tài khoản của bạn, bản Microsoft Store |
| Bộ cài Windows cho tài khoản | Bản Microsoft Store. Nếu máy có bản cài cho cả máy, bộ cài hỏi trước rồi xin quyền quản trị để gỡ |
| Microsoft Store (lần mở đầu tiên) | Bản cài cho tài khoản của bạn |
| `.pkg` trên macOS | Bản cài ở chỗ còn lại (cho cả máy hoặc riêng tài khoản). macOS có thể hỏi mật khẩu quản trị một lần |
| `./install.sh` trên Linux | Gói `textvn` của hệ thống và bản tarball cài cho cả máy, nếu bạn có quyền quản trị |
| `sudo ./install.sh --system` | Gói `textvn` của hệ thống và bản tarball trong tài khoản của bạn |
| Kho gói Linux | Bản tarball cài cho cả máy |

Vài trường hợp cần biết:

- **Bản giải nén trên Windows** đang dùng làm bộ gõ thì bộ cài tắt bản đó và bỏ mục tự khởi động. Thư mục
  giải nén được giữ lại, vì có thể chứa tệp của bạn; xoá lúc nào cũng được. Ngược lại, mở bản giải nén
  không gỡ bản đã cài.
- **Bản Store không gỡ được bản cài cho cả máy**, vì Store không xin quyền quản trị. Gỡ bản đó trong
  Settings → Apps trước.
- **Gói từ kho Linux không tự xoá tệp trong thư mục riêng của bạn.** Khi thấy bản tarball ở đó, gói in ra
  lệnh gỡ: `~/.local/share/textvn/uninstall.sh`.
- Trên Linux, muốn giữ cả bản cũ thì thêm `--keep-old`. Cài vào thư mục riêng bằng `--prefix` cũng không đụng
  tới bản cũ.

Sau khi cập nhật, các ứng dụng đang mở vẫn dùng bản cũ cho tới khi bạn mở lại chúng.

---

## 2. Bật và tắt tiếng Việt

- Nhấn rồi nhả **Ctrl + Shift** (không kèm phím nào khác), giống UniKey. Hoặc nhấn **Ctrl + Shift + Space**.
- Hoặc bấm một lần vào biểu tượng TextVN trên khay hệ thống (Windows), hoặc chọn mục bật/tắt trong menu
  TextVN trên thanh menu (macOS) hay vùng trạng thái (Linux).
- Biểu tượng hiện **V** khi đang gõ tiếng Việt, **E** khi đang gõ tiếng Anh. Trạng thái được nhớ qua các
  lần khởi động.

**Riêng Windows:** Windows mặc định cũng dùng Ctrl + Shift để đổi bàn phím. Nếu để vậy, một lần bấm vừa
đổi V/E vừa đổi bàn phím hệ thống. Ô **Dành Ctrl + Shift cho TextVN** trong Bảng điều khiển (bộ cài
chọn sẵn; bản Store hỏi trước) tắt phím đó của Windows. Bỏ chọn thì Windows được trả lại đúng thiết lập
cũ. Gỡ TextVN cũng trả lại như vậy.

**Riêng macOS:** chỉ báo **V**/**E** hiện trên thanh menu.

**Chữ đang gõ có gạch chân không?** Trên Windows, macOS và phần lớn ứng dụng Linux, chữ hiện bình thường,
không gạch chân. Chrome, Edge, các ứng dụng Electron và Qt trên Linux tự vẽ gạch chân cho chữ đang soạn
của mọi bộ gõ; đó là cách ứng dụng hiển thị, bộ gõ không tắt được.

---

## 3. Kiểu gõ

**Telex** (mặc định)

| Gõ | Ra | Gõ | Ra |
|---|---|---|---|
| `aa` `ee` `oo` | â ê ô | `aw` `ow` `uw` | ă ơ ư |
| `dd` | đ | `uow` | ươ (`nguowif` → người) |
| `w` đứng riêng | ư (`nhw` → như; `ww` → w) | | |
| `s` `f` `r` `x` `j` | sắc, huyền, hỏi, ngã, nặng | `z` | xoá dấu thanh |

- Bỏ dấu ở cuối từ hay ngay sau nguyên âm đều được: `tieengs` = `tieesng` = `tiếng`.
- Gõ lại đúng phím dấu để bỏ dấu đó: `ass` → `as`.
- Bật Caps Lock vẫn gõ dấu được (`VIEETJ` → `VIỆT`). Chữ viết tắt gõ bằng Shift như `USA`, `JSON` giữ nguyên.
- `DD` → `Đ`.
- Vần `uo` theo thói quen UniKey: `luong`, `uong` giữ nguyên; thêm `w` hoặc dấu mới thành `ươ`
  (`truowngf` → `trường`, `duongf` → `dường`).

**VNI:** `1`–`5` là sắc, huyền, hỏi, ngã, nặng · `6` mũ (â ê ô) · `7` móc (ơ ư) · `8` trăng (ă) · `9` đ ·
`0` xoá dấu thanh.

**VIQR** và **Telex đơn giản** (`w` chỉ là dấu móc sau nguyên âm: `aw`, `ow`, `uw`) cũng có sẵn.

**Quick Telex** (tuỳ chọn, chỉ với Telex): `cc` → ch · `gg` → gi · `kk` → kh · `nn` → ng · `qq` → qu ·
`pp` → ph · `tt` → th.

**Kiểu dấu:** *Dấu cũ* (`hòa`, `thủy`, `khỏe` — mặc định) hoặc *Dấu mới* (`hoà`, `thuỷ`, `khoẻ`). Hai kiểu
chỉ khác ở các vần `oa`, `oe`, `uy`. Gợi ý từ cũng theo kiểu dấu bạn chọn.

**Bảng mã:** Unicode dựng sẵn (mặc định), Unicode tổ hợp, TCVN3 (ABC), VNI Windows. Chỉ đổi khi bạn phải
làm việc với tài liệu hoặc font cũ.

---

## 4. Gõ lẫn tiếng Anh

Bạn không cần tắt tiếng Việt mỗi lần gõ một từ tiếng Anh.

- Khi bạn gõ dấu cách hoặc dấu câu, TextVN xem lại từ vừa gõ. Nếu đó không phải âm tiết tiếng Việt hợp
  lệ, hoặc là từ tiếng Anh thông dụng, chữ được trả về đúng các phím bạn gõ. `text`, `customer`,
  `email`, `report` giữ nguyên.
- Từ chữ thứ tư, từ tiếng Anh thông dụng mà tiếng Việt không thể có thì hiện nguyên văn ngay lúc đang gõ
  (`microsoft` không hiện `micồt` giữa chừng). Xoá lùi rồi gõ tiếp vẫn đúng. Từ như `soon` thì hiện `sôn` tới
  khi hết từ, vì có thể bạn đang gõ `sống`.
- **Esc** khi đang gõ dở: trả lại ngay các phím đã gõ của từ đó.
- **Ctrl** nhấn rồi nhả một mình: chốt âm tiết đang gõ (`tunx` + Ctrl → `tũn`), hoặc đưa từ bị biến dấu
  về tiếng Anh (`sỏt` + Ctrl → `sort`).
- Từ tiếng Anh trùng cách gõ với tiếng Việt (`cow` dễ thành `cơ`) thì thêm vào **Từ điển EN** (mục 9).
  Từ trong danh sách này luôn được giữ nguyên, bất kể TextVN đoán thế nào.
- Mã nguồn và Markdown không bị phá: `arr[0]`, `- [ ] việc cần làm`, `--force`, `useState`,
  `getElementById` giữ nguyên.
- Không muốn tự trả về tiếng Anh: bỏ chọn *Khôi phục từ tiếng Anh khi gõ sai*.

---

## 5. Bảng điều khiển

Mở Bảng điều khiển:

- **Windows:** nhấn đúp biểu tượng TextVN trên khay hệ thống, hoặc chuột phải → *Cài đặt...*. Nhấn một lần
  là bật/tắt tiếng Việt.
- **macOS:** thanh menu TextVN → **Cài đặt...** (⌘,).
- **Linux:** chạy `textvn-settings`, mở *TextVN* trong menu ứng dụng, hoặc chọn **Cài đặt TextVN…** trong
  menu IBus/Fcitx5.

Mọi thay đổi có hiệu lực ngay, không cần khởi động lại.

<p><img src="images/bang-dieu-khien.png" width="602" alt="Bảng điều khiển TextVN trên Windows"></p>

| Nhóm | Tuỳ chọn | Mặc định |
|---|---|---|
| Điều khiển | Bảng mã · Kiểu gõ · Bật gõ tiếng Việt · Dấu mới / Dấu cũ | Unicode dựng sẵn · Telex · bật · Dấu cũ |
| Tùy chọn gõ | Khôi phục từ tiếng Anh khi gõ sai | bật |
| | Đặt dấu tự do (bỏ dấu ở đâu trong từ cũng được) | bật |
| | Tự viết hoa chữ đầu câu (sau `.` `!` `?` và Enter) | bật |
| | Quick Telex (cc→ch, nn→ng…) | tắt |
| | Gõ tắt cả khi tắt tiếng Việt | tắt |
| | Gợi ý hoàn tất từ (Tab / Ctrl+Space) | **tắt** |
| | Gợi ý emoji khi gõ : | bật |
| | Math & Science | tắt |
| Trợ lý ngữ pháp | Chế độ: Tắt / Chỉ gợi ý / Tự sửa lỗi an toàn | Chỉ gợi ý |
| | Tự học từ và cách sửa bạn hay dùng (chỉ trên máy này) · nút *Xóa dữ liệu đã học* | bật |
| Hệ thống (Windows) | Khởi động cùng Windows · Bật hội thoại này khi khởi động · Dành Ctrl + Shift cho TextVN | bật · bật · bật (theo bộ cài) |

macOS có thêm *Khởi động cùng OS*, *Gõ không gạch chân* và *Chạy ngầm trong menu bar*.

Hàng nút dưới cùng:

- **Gõ tắt & Từ điển...** — mở cửa sổ hai tab Gõ tắt và Từ điển EN (mục 9).
- **Hướng dẫn** — tóm tắt cách gõ, phím tắt, và các nút **Chẩn đoán & xuất log**, **Cài & bật TSF**
  (Windows; trên Linux là **Bật trong IBus/Fcitx5**, trên macOS là **Bật trong Nguồn nhập**), **Math & Science**, **Emoji**, **Thảo luận**, **Báo lỗi**.
- **Thông tin** — phiên bản và giấy phép.
- **Mặc định** — đưa mọi tuỳ chọn về ban đầu; gõ tắt và dữ liệu đã học được giữ nguyên.
- **Ẩn vào khay** — đóng cửa sổ, TextVN vẫn chạy và bạn vẫn gõ được.
- **Thoát** — tắt hẳn TextVN.

**Menu khay (Windows, chuột phải biểu tượng):** bật/tắt tiếng Việt, chọn kiểu gõ, kiểu bỏ dấu, bật/tắt
Trợ lý ngữ pháp và Math & Science, *Bảng Emoji (Ctrl+Alt+E)*, *Cài đặt...*, *Chẩn đoán & xuất log...*,
*Sức khỏe / Trạng thái*, *Gỡ cài đặt*, *Thoát*. Khi bạn đang ở một ứng dụng đã tắt tiếng Việt riêng, menu
có thêm mục bật lại cho ứng dụng đó.

---

## 6. Gợi ý từ và cụm từ

Tính năng này **mặc định tắt**, để phím Tab giữ nguyên chức năng vốn có trong ứng dụng của bạn. Bật ở
Bảng điều khiển → Tùy chọn gõ → **Gợi ý hoàn tất từ (Tab / Ctrl+Space)**.

<p><img src="images/goi-y-chu-mo.png" width="733" alt="Gõ phát, chữ mờ triển hiện sau con trỏ; nhấn Tab để nhận"></p>

Khi đã bật, phần TextVN định gợi ý hiện thành **chữ mờ** ngay sau con trỏ. Nhấn **Tab** để nhận. Gõ tiếp
thì chữ mờ biến mất. Chữ mờ chỉ là hình vẽ, không bao giờ lọt vào văn bản nếu bạn không nhấn Tab.

| Bạn gõ | Nhấn | Kết quả |
|---|---|---|
| `phát` | Tab | `phát triển` + chữ mờ ` phần mềm`; Tab lần nữa để nhận luôn |
| `phát triển` | Tab | `phát triển phần mềm` — ngữ cảnh nhiều từ được ưu tiên |
| `Kính gửi` | Tab | `Kính gửi quý khách hàng`; Tab tiếp: `… tiềm năng` |
| `Kính gửi` | Ctrl+Space | đổi sang ứng viên khác: `ban giám đốc`, `quý công ty`… |
| `Cộng hòa` · `CỘNG HÒA` | Tab | `Cộng hòa xã hội chủ nghĩa Việt Nam` · `CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM` |
| `Độc lập` | Tab | `Độc lập - Tự do - Hạnh phúc` |
| `Thank you` · `looking forward to` | Tab | `Thank you very much` · `looking forward to hearing from you` |

Vài điều nên biết:

- TextVN chỉ hiện chữ mờ khi đủ tự tin. Gợi ý từng bị bạn bỏ qua sẽ ít xuất hiện lại.
- Đang gõ dở một âm tiết tiếng Việt thì gợi ý tiếng Anh tạm ẩn (`gu` không nhảy thành `guys`). Câu trộn
  như `gửi report` vẫn được gợi ý tiếng Anh bình thường.
- Viết hoa đầu từ thì gợi ý viết hoa theo. Cụm nối tiếp không tự viết hoa (`Xin` + Tab → `Xin chào`).
  Tên riêng giữ đúng chính tả (`Việt Nam`).
- Xuống dòng là ngữ cảnh mới: Tab ở đầu dòng không nối tiếp cụm của dòng trên.
- Không có gợi ý phù hợp thì Tab làm việc như thường (thụt lề, sang ô kế). **Shift + Tab** không bao giờ
  bị TextVN dùng.
- Trong terminal, Tab luôn dành cho shell.
- Excel dùng Tab để sang ô nên không chuyển phím đó cho bộ gõ. Trong ô Excel, dùng **Ctrl + Space**.
- **macOS:** `Ctrl + Space` là phím đổi nguồn nhập của hệ thống, nên TextVN dùng **Option + Space**. Muốn
  dùng cả Ctrl + Space, tắt phím tắt đó ở System Settings → Keyboard → Keyboard Shortcuts → Input Sources.
- Chữ mờ hiện thế nào: Windows vẽ chữ xám sau con trỏ; macOS hiện ô `⇥ phần mềm` trong bảng ứng viên;
  Linux hiện dòng `⇥ phần mềm` trong bảng của IBus/Fcitx5. Chữ mờ không hiện khi con trỏ đang ở giữa
  dòng hoặc ứng dụng không cho biết vị trí con trỏ.

**Tự học.** Mặc định bật. TextVN nhớ từ, cụm 2–4 từ và cách sửa bạn hay dùng để gợi ý sát hơn. Dữ liệu
chỉ nằm trên máy bạn. Không học trong ô mật khẩu và terminal, không lưu phím hay câu văn. Khung *Trợ lý
ngữ pháp* trong Bảng điều khiển hiện dòng *Đã học: N từ · M cặp sửa | Dream RSI: tiết kiệm X% số phím*.
Dream RSI là phần trăm số phím bạn không phải gõ nhờ gợi ý, cộng dồn qua các phiên (cần bật gợi ý mới
có số). Nút **Xóa dữ liệu đã học** xoá hết, không hoàn tác được; gõ tắt và Từ điển EN không bị xoá.

---

## 7. Trợ lý chính tả và ngữ pháp

Trợ lý kiểm tra cả câu tiếng Việt lẫn tiếng Anh, kể cả câu trộn kiểu *"vui lòng check lại file report
nhé"*. Mọi thứ chạy trên máy bạn: không gửi chữ đi đâu, không ghi nội dung vào log.

<p><img src="images/tro-ly-ngu-phap.png" width="720" alt="Bảng Trợ lý báo 2 lỗi: chềt thành chết, lặp từ họp họp"></p>

**Chế độ** (Bảng điều khiển → Trợ lý ngữ pháp → Chế độ; Windows còn có công tắc nhanh trên menu khay):

| Chế độ | Trợ lý làm gì |
|---|---|
| Tắt | Không kiểm tra ngữ pháp và chính tả |
| **Chỉ gợi ý** (mặc định) | Dừng gõ khoảng một giây: hiện lỗi và gợi ý, bạn tự chọn sửa |
| Tự sửa lỗi an toàn | Tự sửa lỗi chắc chắn khi hết câu; Ctrl+Z trong 5 giây để hoàn tác |

**Bảng gợi ý.** Khi bạn dừng tay (không cần gõ dấu cách cuối câu), bảng hiện ngay cạnh con trỏ với từ sai được gạch đỏ, tổng số lỗi và nút
**Sửa tất cả**. Gõ tiếp thì bảng ẩn. Bảng không chiếm phím: Enter vẫn xuống dòng, Tab và phím mũi tên vẫn
đi tới ứng dụng. Trên Windows, bấm vào từ gạch đỏ để chọn gợi ý, bấm lần nữa để áp; bấm ra ngoài để
đóng. Trên macOS, gợi ý nằm trong bảng ứng viên của hệ thống (bấm chuột để chọn). Trên Linux, gợi ý nằm
trong bảng của IBus/Fcitx5, phía trên có chữ TextVN.

**Nhận ra bảng của TextVN.** Trên Windows, bảng Trợ lý có biểu tượng TextVN mờ ở đầu, Bảng Emoji có ở dưới cùng. Trên Linux,
bảng gợi ý của Trợ lý có chữ TextVN phía trên. Trên macOS, bảng này do hệ thống vẽ nên không có biểu tượng.

**Phím tắt của Trợ lý**

| Phím | Tác dụng |
|---|---|
| **Ctrl + Space** (macOS: **Option + Space**) | Câu có lỗi: sửa hết. Câu đã đúng: gợi ý tiếp như Tab, bấm nữa để xem ứng viên khác. Không có gì để làm: phím đi tới ứng dụng (IDE vẫn nhận Ctrl+Space để gợi ý code) |
| **Alt + 1…3** | Áp gợi ý thứ 1–3 (chạy cả trong Teams, Electron, Notepad++) |
| **Ctrl + Shift + G** (Windows) | Mở bảng ở chế độ chọn: ↑/↓ hoặc Tab để chuyển lỗi, Enter để sửa |
| **Esc** | Đóng bảng |
| **Ctrl + Z** (macOS: **⌘ + Z**) trong 5 giây | Hoàn tác lần sửa vừa rồi |

**Những lỗi Trợ lý bắt được**

- Sai dấu thanh (`chềt` → `chết`, `bẵt` → `bắt`) — dùng từ điển âm tiết có sẵn, không cần từ điển của
  hệ điều hành. Từ mượn, tên riêng và chữ tiếng Anh không bị báo.
- Đặt dấu sai vị trí (`nghiã` → `nghĩa`).
- Các cặp hay nhầm theo ngữ cảnh: `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n`. Trợ lý chỉ gợi ý khi từ
  điển xác nhận chữ đúng.
- Lặp từ, lặp cụm 2–4 từ.
- Thiếu hoặc thừa khoảng trắng quanh dấu câu; khoảng trắng trước `%` (`100 %` → `100%`).
- Chữ thường đầu câu; đại từ `i` trong tiếng Anh.
- Tên riêng viết thường: địa danh, hãng và sản phẩm quen thuộc (`hà nội` → `Hà Nội`, `microsoft` →
  `Microsoft`), tên người có họ rõ ràng (`nguyễn văn an` → `Nguyễn Văn An`).
- Phủ định kép; dấu phẩy sau liên từ.
- `a`/`an` và các cặp từ dễ nhầm trong tiếng Anh.
- Cụm từ hành chính hay viết sai: `bổ xung` → `bổ sung`, `xử dụng` → `sử dụng`, `kiểm xoát` → `kiểm soát`,
  `chính sác` → `chính xác`, `sát nhập` → `sáp nhập`, `giành thời gian` → `dành thời gian`.
- Ngày vô lý (`31/02`, `32/13`) và số tiền viết lẫn dấu phân cách (`1.250.00đ`).

**Sửa tất cả** chỉ áp những lỗi có đúng một cách sửa. Từ có nhiều cách sửa (`hõc` có thể là `học` hay
`hóc`) được hiện để bạn tự chọn. Lỗi cần viết lại câu (như phủ định kép) chỉ được báo, không tự sửa.

**Tự sửa lỗi an toàn** chỉ sửa khi con trỏ ở cuối câu và không có vùng bôi đen. Nếu không đọc lại được
chữ trước con trỏ để xác minh, Trợ lý không sửa gì. Khi vừa tự sửa, Windows hiện thông báo nhỏ ở khay
kèm nhắc Ctrl+Z, tối đa một lần mỗi phút.

**Kiểm tra cả văn bản bôi đen**

- **Windows, macOS, Linux (IBus, Fcitx5, Wayland):** bôi đen (tới 200.000 ký tự) rồi nhấn
  **Ctrl + Shift + F7**. Chỉ các sửa chắc chắn được áp ngay; nhấn Ctrl+Z (⌘Z trên macOS) để hoàn tác.
  Văn bản đã đúng thì không có gì thay đổi. Trong ô mật khẩu, hoặc khi Trợ lý đang tắt, phím này không làm gì.
- **macOS, thêm cách bằng chuột:** bôi đen, chuột phải → **Services** → **TextVN — Sửa chính tả & ngữ
  pháp**. Một cửa sổ xem trước hiện ra để bạn tick từng thay đổi, rồi chọn *Áp dụng tất cả an toàn*,
  *Áp dụng mục đã chọn* hoặc *Bỏ qua thay đổi*.
- **Linux, kiểm cả tệp bằng chuột phải:** trong trình quản lý tệp, chuột phải một tệp văn bản (`.txt`,
  `.md`…). Trên KDE (Dolphin) chọn **TextVN: Kiểm tra & sửa chính tả**; trên GNOME (Tệp/Nautilus), Xfce, Cinnamon
  chọn **Mở bằng ứng dụng khác** → **TextVN: Kiểm tra & sửa chính tả**. Bản đã sửa được lưu cạnh tệp gốc, ví dụ
  `bai-viet.txt` → `bai-viet.textvn.txt`; tệp gốc không bị đổi. Một thông báo cho biết số lỗi đã sửa và số gợi ý
  cần bạn xem. Từ terminal: `textvn check-file bai-viet.txt` (in luôn danh sách gợi ý).
- **Linux, vùng bôi đen trong ứng dụng:** GTK/Qt không cho thêm mục vào menu chuột phải của vùng bôi đen, nên
  dùng phím tắt Ctrl + Shift + F7 ở trên.

Chỉ các sửa chắc chắn được áp. Nếu vùng bôi đen bị thay đổi trong lúc kiểm tra, TextVN huỷ và báo
"Vùng chọn đã thay đổi — đã huỷ để an toàn", để không ghi đè nhầm.

**Kiểm chính tả lấy từ đâu.** Trước hết là bộ kiểm của hệ điều hành; nếu không có, TextVN đọc từ điển
Hunspell sẵn có trên máy (của hệ thống, Firefox, LibreOffice, `~/Library/Spelling` trên macOS,
`%APPDATA%\TextVN\dicts` trên Windows); cuối cùng là bộ từ điển tích hợp. Chữ có dấu tiếng Việt không bao
giờ bị kiểm bằng từ điển tiếng Anh.

**Ứng dụng cũ trên Windows.** Notepad++, các ô nhập kiểu WinForms hay Delphi (phần mềm kế toán, hành
chính) cũng sửa được: TextVN đọc lại chữ trước con trỏ để xác minh trước khi sửa. Ứng dụng không cho đọc
thì Trợ lý không sửa gì.

**Thấy sửa sai?** Chọn Chế độ = *Tắt* hoặc tắt Trợ lý riêng cho ứng dụng đó, rồi báo lỗi kèm tên ứng dụng.
Xin đừng dán nội dung câu riêng tư vào báo lỗi.

> Alt + Space không phải phím của TextVN. Tổ hợp này thuộc menu cửa sổ của Windows và các trình khởi chạy
> (PowerToys Run, Copilot…), nên TextVN không bao giờ giữ tổ hợp phím này.

---

## 8. Biểu tượng cảm xúc (emoji)

Biểu tượng cảm xúc là các hình nhỏ như 😄 ❤️ 🎉, giúp tin nhắn sinh động hơn, giống như trên điện thoại. Trên giao diện,
TextVN gọi các hình này là *emoji*.

**Gõ `:` để có gợi ý.** Gõ dấu hai chấm rồi vài chữ của từ khoá (`:cuoi`, `:tim`, `:fire`, `:camon`).
Danh sách tối đa 8 emoji hiện ngay dưới con trỏ, kèm dòng cuối **🔍 Mở bảng emoji đầy đủ…** để chọn trong cả
bảng emoji khi 8 gợi ý chưa vừa ý.

<p><img src="images/emoji-khi-go.png" width="733" alt="Gõ :pa hiện danh sách emoji"> <img src="images/bang-emoji.png" width="410" alt="Bảng Emoji mở bằng Ctrl+Alt+E"></p>

- ↑/↓ để chọn, **Enter** hoặc **Tab** để chèn, **Esc** để đóng. Bấm chuột cũng được.
- Chọn dòng **🔍 Mở bảng emoji đầy đủ…** (↑ từ mục đầu nhảy thẳng xuống dòng này, hoặc bấm chuột): phần `:từ-khoá`
  đã gõ được xoá và Bảng Emoji đầy đủ mở ra — Windows: bảng nổi cạnh con trỏ chuột, bấm emoji là
  chèn ngay, hoặc dùng mũi tên rồi **Enter**; macOS và Linux: cửa sổ *Bảng Emoji đầy đủ*, bấm emoji để chép rồi dán vào chỗ đang gõ.
- Gõ đủ tên giữa hai dấu hai chấm, như `:smile:`, thì tự thành 😄.
- Danh sách không bật lên khi bạn gõ giờ (`12:30`), `a:b`, đường dẫn web (`http:`), trong ô mật khẩu,
  terminal hay khi đang gõ công thức toán.
- Tắt tính năng này: bỏ chọn **Gợi ý emoji khi gõ :** trong Tùy chọn gõ.

**Bảng Emoji đầy đủ.** Nhấn **Ctrl + Alt + E** (macOS: **Control + Option + E**), hoặc chọn *Bảng Emoji* trên menu khay / thanh menu.

- 1.477 emoji chia 8 nhóm: Gần đây, Cảm xúc, Cử chỉ, Biểu tượng, Thiên nhiên, Đồ ăn, Công việc, Hoạt động.
- Ô tìm kiếm nhận tiếng Việt có dấu, không dấu và tiếng Anh: `cười`, `cuoi`, `fire`, `tim` đều được.
- Rê chuột lên một emoji để xem tên gõ nhanh và từ khoá ở dòng dưới lưới. Bấm để chèn vào chỗ đang gõ.
- Không cần chuột (Windows): mũi tên để chọn, **Tab** / **Shift + Tab** để đổi nhóm, **Enter** để chèn, **Esc** để
  đóng. Ở bảng mở từ menu khay, từ dòng 🔍 hoặc trong chế độ tương thích, Enter chỉ chèn khi bạn đã bấm mũi tên hoặc
  Tab; bạn gõ chữ hay bấm chuột ra ngoài thì bàn phím trở lại ứng dụng, bảng vẫn mở để dùng chuột.
- Nhóm *Gần đây* nhớ các emoji bạn dùng nhiều, dùng chung với gợi ý khi gõ `:`.

Danh sách đầy đủ mọi emoji và tên gõ nhanh: [EMOJI_GUIDE.md](EMOJI_GUIDE.md).

---

## 9. Gõ tắt và Từ điển EN

Bảng điều khiển → **Gõ tắt & Từ điển...** mở một cửa sổ có hai tab. Bấm **Lưu** một lần là lưu cả hai.

<p><img src="images/go-tat.png" width="602" alt="Thẻ Gõ tắt"> <img src="images/tu-dien-en.png" width="602" alt="Thẻ Từ điển EN"></p>

**Tab Gõ tắt** — mỗi dòng một mục:

```
vn = Việt Nam
cty = Công ty TNHH
hd = hợp đồng
dc = Địa chỉ:\n123 Lê Lợi
# dòng bắt đầu bằng # là ghi chú
```

- Gõ chữ tắt rồi nhấn **Tab** hoặc **Space** (chọn *Kết thúc bằng Tab* / *Kết thúc bằng Space* trong cửa
  sổ) để bung.
- Bung theo kiểu chữ bạn gõ: `hd` → `hợp đồng`, `Hd` → `Hợp đồng`, `HD` → `HỢP ĐỒNG`. Nội dung đã có chữ
  hoa chủ đích (như `Công ty TNHH`) thì giữ nguyên.
- Chữ tắt không phân biệt hoa thường và chỉ bung khi đứng đầu một từ (`xvn` không bung). Nội dung tối đa
  64 ký tự; `\n` là xuống dòng.
- Dòng viết sai được báo và bôi đen khi bạn bấm Lưu.
- Muốn gõ tắt hoạt động cả khi đang tắt tiếng Việt: chọn *Gõ tắt cả khi tắt tiếng Việt*.

**Tab Từ điển EN** — mỗi dòng một từ tiếng Anh luôn được giữ nguyên khi gõ, ví dụ `text`, `cow`, `API`.
Từ ở đây thắng mọi phỏng đoán của TextVN, kể cả khi từ đó trùng cách gõ một từ tiếng Việt thông dụng.

---

## 10. Tiện ích văn phòng

| Tính năng | Bạn gõ | Kết quả |
|---|---|---|
| Số tiền | `=15450000d` + Tab · `=15450000vnd` + Tab · `=15000000bc` + Tab | `15.450.000 đồng` · `15.450.000 VNĐ` · `Mười lăm triệu đồng chẵn` |
| Công thức bảng tính | `=sum(a1:a10)`, `=if(...)`, `=vlookup(...)` ở đầu ô | Giữ nguyên công thức; trong ngoặc kép của công thức vẫn gõ tiếng Việt được |
| Ngoặc thay ơ/ư (Telex) | `ch]a` · `m[f` · `h[n` · `th][ng` | `chưa` · `mờ` · `hơn` · `thương`. Ở đầu từ và trong mã, `[` `]` vẫn là ngoặc: `arr[0]`, `[a, b]`, `- [ ] việc`, `[tôi]` giữ nguyên |
| Gạch nối dài | `a--b` · `Hà Nội -- TP.HCM` | `a—b` · `Hà Nội — TP.HCM`. `--force`, `i--;`, `<!-- -->`, `.btn--primary` giữ nguyên; gõ thêm `-` thứ ba ra `---` |
| Thuật ngữ, tên biến | `useState`, `onPress`, `KPI`, `EBITDA` | Không bị bỏ dấu giữa từ; `ebit` + Tab → `EBITDA` (khi bật gợi ý) |
| Dấu thanh kiểu bàn phím quốc tế (Windows) | `Ctrl + '` rồi `e` | `é` |
| **Chuyển mã, sửa chữ gõ nhầm** | bôi đen rồi nhấn **Ctrl + Shift + F9** | Xem dưới |

**Ctrl + Shift + F9** trên vùng bôi đen (cả ba hệ điều hành) tự nhận ra và sửa:

- Chữ lỗi font khi mở tệp sai bảng mã: `Tiáº¿ng Viá»‡t` → `Tiếng Việt`. <!-- E145-FIXTURE -->
- Văn bản bảng mã cũ TCVN3/ABC (.VnTime), VNI-Windows hoặc Unicode tổ hợp → bảng mã bạn đang dùng.
- Chữ gõ nhầm khi quên bật tiếng Việt: `tooi ddi hocj` → `tôi đi học` (theo kiểu gõ đang chọn; từ đã có
  dấu giữ nguyên).

Văn bản đã đúng Unicode, hoặc không đủ dấu hiệu để nhận diện, thì không bị đụng tới. Hoàn tác bằng
Ctrl+Z của ứng dụng. Chạy được cả trong Notepad++ và các ô nhập WinForms/Delphi.

**Terminal** (Windows Terminal, PowerShell, iTerm2, GNOME Terminal, Konsole…): Tab luôn dành cho shell,
TextVN không học chữ gõ ở đây (kể cả mật khẩu `sudo`). Ở chế độ E, phím đi thẳng tới ứng dụng như vim
hay less.

---

## 11. Công thức toán, lý, hoá

Mặc định tắt. Bật bằng ô **Math & Science** trong Tùy chọn gõ, hoặc mục *Math & Science* trên menu khay.
Khi tắt, cách gõ tiếng Việt và tiếng Anh không đổi gì.

Khi bật:

| Bạn gõ | Kết quả |
|---|---|
| `` `a `` · `` `p `` · `` `= `` · `` `< `` | `α` · `π` · `≠` · `≤` |
| ``x`^2`` · ``H`_2O`` | `x²` · `H₂O` |
| `\h2so4` · `\SO4-2` · `\can` rồi dấu cách | `H₂SO₄` · `SO₄²⁻` · `√x` |
| `=0.1+0.2=` | `0.3` |

- Phím `` ` `` (góc trên bên trái bàn phím) mở đầu một ký hiệu. Muốn gõ đúng dấu này thì nhấn hai lần.
- Gõ `x^2` hay `H2SO4` bình thường thì chữ giữ nguyên. Cần có dấu `` ` `` hoặc `\` để TextVN biết bạn muốn
  viết công thức.
- Trong `$...$`, `\(...\)` hay môi trường toán của LaTeX, tiếng Việt tự tạm dừng; trong `\text{...}`,
  `\section{...}` vẫn gõ tiếng Việt.
- Phím tắt trên Windows, macOS và Linux: **Ctrl + Shift + M** bật/tắt nhanh Math & Science, **Ctrl + Alt + M**
  đổi kiểu xuất (tự chọn theo ứng dụng, ký tự thường, LaTeX, UnicodeMath, Typst), **Ctrl + Alt + Space** mở bảng
  ký hiệu nhanh, **Ctrl + Alt + V** dán công thức từ bộ nhớ tạm theo ứng dụng đang mở.

Đầy đủ: [MATH_SCIENCE_GUIDE.md](MATH_SCIENCE_GUIDE.md).

---

## 12. Tệp cấu hình

| | Windows | macOS | Linux |
|---|---|---|---|
| Tuỳ chọn | `%APPDATA%\TextVN\config.json` | `~/Library/Application Support/TextVN/config.json` | `~/.config/TextVN/config.json` |
| Trạng thái V/E | `%APPDATA%\TextVN\state.json` | khoá `enabled` trong `config.json` | `~/.config/TextVN/state.json` |

Ba hệ điều hành dùng cùng định dạng ([schema](../schemas/config.v1.schema.json)), nên bạn chép tệp giữa
các máy được. Bảng điều khiển chỉ sửa đúng mục bạn đổi. Nếu tệp bị hỏng, TextVN giữ lại bản cũ thành
`config.json.bak`. Gỡ cài đặt không xoá cấu hình.

**Máy công ty.** Nếu một mục trong Bảng điều khiển hiện mờ và tiêu đề cửa sổ ghi *(do quản trị viên
thiết lập)*, bộ phận IT đã khoá mục đó bằng tệp chính sách. Bạn vẫn đổi được các mục khác. Muốn biết mục
nào bị khoá: chạy `doctor` (dòng `config`). Hướng dẫn cho quản trị viên:
[enterprise-deployment.md](enterprise-deployment.md).

<p><img src="images/chinh-sach-khoa.png" width="602" alt="Bảng điều khiển khi công ty khoá một số mục"></p>

---

## 13. Sự cố thường gặp

| Hiện tượng | Cách xử lý |
|---|---|
| Windows: không thấy TextVN khi nhấn `Win + Space` | Bảng điều khiển → **Hướng dẫn** → **Cài & bật TSF** để đăng ký lại và xem lý do. Bản giải nén vừa tải về: chuột phải tệp `.zip` → Properties → **Unblock** trước khi giải nén. Windows 11 Enterprise vẫn từ chối: cài bản `-machine.exe`. |
| Windows: chọn TextVN rồi mà vẫn ra chữ tiếng Anh | Cài bản `-machine.exe`, rồi đăng xuất và đăng nhập lại. Kiểm tra trong PowerShell: `Get-WinUserLanguageList` phải có dòng chứa `{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}`. |
| Windows: Ctrl + Shift lúc được lúc không, hoặc bị đổi sang bàn phím khác | Chọn **Dành Ctrl + Shift cho TextVN** trong Bảng điều khiển. **Ctrl + Shift + Space** luôn dùng được. `textvn-cli doctor` cho biết Windows còn giữ phím này không. |
| Windows, macOS: khoá màn hình rồi mở lại, bộ gõ thành "ENG US" / ABC và không gõ được tiếng Việt | Từ bản 0.2.113, TextVN tự chọn lại đúng bộ gõ đã dùng trước khi khoá (TextVN VI hoặc TextVN EN) sau khi bạn mở khoá, trong vài giây đầu. Nếu trước khi khoá bạn đang dùng bàn phím khác, TextVN không chuyển. Chưa được thì nhấn `Win + Space` (macOS: phím chuyển nguồn nhập) và chọn lại TextVN. Linux: do GNOME/KDE giữ nguồn nhập; nếu bị đổi sau khi mở khoá, chọn lại ở thanh trạng thái. |
| Windows: trong trình duyệt hoặc ứng dụng chat (Zalo, Teams…), gõ xong từ rồi bấm Enter phải bấm hai lần mới gửi tin | Cập nhật lên bản 0.2.123 trở lên: bấm Enter một lần là gửi. Ở bản cũ hơn, gõ thêm một dấu cách trước khi bấm Enter. Nếu bản mới vẫn phải bấm hai lần, báo cho chúng tôi tên ứng dụng cùng bản TextVN đang dùng. |
| Gõ trong ô mật khẩu không ra dấu | Đúng thiết kế: TextVN không gõ tiếng Việt trong ô mật khẩu. |
| Windows: diệt virus hoặc SmartScreen cảnh báo | Bản tải từ GitHub chưa có chữ ký Authenticode nên Windows có thể cảnh báo. Bình thường TextVN không theo dõi bàn phím toàn hệ thống; chỉ chế độ tương thích (`textvn-hook.exe`, dùng khi máy không có quyền admin) làm việc này như UniKey, nên phần mềm diệt virus có thể để ý tệp đó. Kiểm tra tính toàn vẹn bằng chữ ký GPG/Sigstore (mục 14). Nếu Kaspersky cách ly tệp của bản Store, khôi phục và thêm ngoại lệ. Chi tiết: [antivirus-false-positive.md](specs/antivirus-false-positive.md). |
| Tab không gợi ý gì, không thấy chữ mờ | Gợi ý mặc định tắt: bật *Gợi ý hoàn tất từ (Tab / Ctrl+Space)*. Trên macOS dùng Option + Space. Chữ mờ không hiện khi con trỏ đang ở giữa dòng. |
| Excel: Tab không hoàn tất từ trong ô | Excel tự dùng Tab để sang ô. Dùng **Ctrl + Space**. |
| Word tự đổi chữ có dấu thành không dấu ("hàng" → "hang") | Đó là AutoCorrect của Word khi ngôn ngữ kiểm tra là tiếng Anh. Đặt tiếng Việt ở Review → Language → Set Proofing Language, hoặc tắt *Automatically use suggestions from the spelling checker* trong AutoCorrect Options. |
| Vừa cập nhật mà một ứng dụng (Zalo, VS Code, Word…) chưa có tính năng mới | Bộ gõ được nạp lúc ứng dụng mở. Đóng và mở lại ứng dụng đó, hoặc khởi động lại máy. |
| Không thấy bảng Trợ lý ngữ pháp | Kiểm tra Chế độ không phải *Tắt*. Ở chế độ *Tự sửa lỗi an toàn*, câu được sửa im lặng; muốn thấy bảng gợi ý, chọn *Chỉ gợi ý*. Máy có hai bản TextVN (cho tài khoản và cho cả máy): gỡ bớt một bản trong Settings → Apps. Máy không có quyền admin dùng bản 0.2.118–0.2.121: cập nhật lên 0.2.122 trở lên. Bản 0.2.100–0.2.122 trên Windows chỉ hiện bảng sau khi bạn gõ dấu cách ở cuối câu: cập nhật lên 0.2.123, hoặc gõ thêm một dấu cách rồi dừng tay. |
| Chữ đang gõ có gạch chân tới hết từ | Bình thường ở một số ứng dụng: TextVN giữ từ đang gõ trong vùng soạn và chốt khi bạn gõ dấu cách. Cách này không bao giờ xoá nhầm chữ của bạn. |
| Linux: vừa cài mà chưa thấy TextVN | Đăng xuất rồi đăng nhập lại, hoặc thêm TextVN trong Cài đặt → Bàn phím (GNOME) / `fcitx5-configtool` (KDE). |
| Linux: script cài báo lỗi hoặc đóng terminal | Chạy trực tiếp `./install.sh`, không dùng `source`. RHEL/SLES: dùng `sudo ./install.sh --system`. KDE Plasma Wayland: dùng `./install.sh` thay vì bản chạy không cài. Chạy `textvn doctor` để xem môi trường. |
| Linux: VS Code, Chrome, Discord không gõ được | Trên Wayland, chạy ứng dụng với `--enable-wayland-ime` (Chrome/Electron 120 trở lên) hoặc chạy trên X11 (`--ozone-platform=x11`). Kiểm tra `GTK_IM_MODULE=ibus` (hoặc `fcitx`). |
| Linux: Steam hoặc game 32-bit không gõ được với Fcitx5 | Giới hạn của Fcitx5 với ứng dụng 32-bit: chạy Steam với `GTK_IM_MODULE=xim`. |

**Gửi báo lỗi.** Bảng điều khiển → **Hướng dẫn** → **Chẩn đoán & xuất log**. TextVN kiểm tra máy, tìm bộ
gõ khác đang chạy song song (UniKey, EVKey, OpenKey, GoTiengViet, VietKey, Microsoft Vietnamese
Telex/VNI, bộ gõ Vietnamese của Apple, `ibus-unikey`, `bamboo`, `fcitx5-unikey`…), rồi lưu tệp
`textvn-diag-*.zip` (macOS: `textvn-diag-*.md`) ra Desktop. Sau đó:

1. Bấm **Mở thư mục tệp ZIP** để thấy tệp (macOS tự mở Finder).
2. Bấm **Copy tóm tắt lỗi** rồi **Mở trang báo lỗi**.
3. Dán tóm tắt vào ô mô tả và kéo tệp ZIP vào.

Tệp chẩn đoán đã ẩn tên người dùng và không chứa chữ bạn gõ hay từ bạn đã dạy TextVN. Mục *Chẩn đoán &
xuất log...* cũng có ngay trên menu khay (Windows) và thanh menu (macOS). Windows còn tự kiểm tra xung đột
bộ gõ mỗi lần khởi động và báo khi phát hiện xung đột mới.

**Từ dòng lệnh** (Windows: `textvn-cli` nằm cạnh `TextVN.exe`; Linux: `textvn`):

- `doctor` (hoặc `--check-env`) — trạng thái hệ thống, gói phụ thuộc và bộ gõ xung đột, kèm cách xử lý.
- `doctor --report` (hoặc `--diagnose`) — báo cáo sẵn để dán lên GitHub Issues.
- `doctor --export auto` (hoặc `--export-log`) — đóng gói log và thông tin hệ thống vào một tệp ZIP.

**Linux: bảng Trợ lý không hiện.** Chạy engine với biến `TEXTVN_ASSIST_DEBUG=1` để xem điều kiện nào đang
chặn. Log chỉ ghi cờ và số đếm, không ghi nội dung câu:

```bash
pkill -f -u "$(id -u)" 'textvn-ibus-engine' 2>/dev/null || true
TEXTVN_ASSIST_DEBUG=1 "${HOME}/.local/lib/textvn/textvn-ibus-engine" --ibus &
journalctl --user -f | grep "assist"
```

`mode=0` nghĩa là Trợ lý đang tắt (chọn *Chỉ gợi ý* trong `textvn-settings`); `state=0` là bộ gõ đang tắt;
`count=0` là câu không có lỗi; `câu < 3 từ` là câu quá ngắn để kiểm. Trên GNOME Wayland, đừng dùng
`killall` hay `ibus-daemon --replace`.

Bảng mã lỗi đầy đủ và cách xử lý chi tiết: [TROUBLESHOOTING.md](TROUBLESHOOTING.md).

---

## 14. Kiểm tra tệp tải về

Mọi tệp phát hành của cả ba hệ điều hành đều có chữ ký GPG (`.asc`) và Sigstore (`.cosign.sig`,
`.cosign.cert`). Kiểm tra nhanh (dấu vân tay khoá `3921 595A BC96 1199 F153  03B6 C45B 84D0 C7F4 A822`):

```bash
gpg --import gpg-release-key.asc
gpg --verify SHA256SUMS.txt
gpg --decrypt SHA256SUMS.txt 2>/dev/null | sha256sum -c --ignore-missing
```

Cách kiểm bằng cosign: [signing.md](release/signing.md). Kết quả kiểm thử của từng bản:
[build-release-report.md](release/build-release-report.md).

Tình trạng chữ ký hiện tại: bản Windows trên GitHub chưa có Authenticode (đang chờ SignPath Foundation;
bản Store do Microsoft ký); bản macOS chưa notarize ([chi tiết](release/signing-status-mac.md)).
