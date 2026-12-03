# Hướng dẫn sử dụng TextVN

TextVN là bộ gõ tiếng Việt mã nguồn mở cho **Windows** (Text Services Framework),
**macOS** (Input Method Kit) và **Linux** (IBus, Fcitx5). Ba nền tảng dùng chung một engine,
một bảng điều khiển với cùng tuỳ chọn và cùng file cấu hình — học một lần, dùng ở đâu cũng
giống nhau.

---

## Cài đặt im lặng (cho quản trị / Microsoft Store)

Bộ cài hỗ trợ cài không tương tác:

```
TextVN-setup-<bản>-windows-x64.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
```

- `TextVN-setup-<bản>-windows-x64.exe` mặc định cài **cho tài khoản hiện tại**
  (`%LOCALAPPDATA%\Programs\TextVN`, không cần admin). Cài cho mọi người dùng: dùng
  `TextVN-setup-<bản>-windows-x64-machine.exe` (Program Files, ARP ở HKLM, cần quyền
  admin) hoặc thêm `/ALLUSERS` khi chạy bản thường bằng quyền admin.
- Chế độ im lặng **chỉ chép file** và **luôn trả exit code 0** khi đã chép đủ; không tự
  mở app. Bộ gõ được đăng ký khi người dùng mở TextVN lần đầu (mỗi tài khoản Windows tự
  được đăng ký ở lần đầu TextVN chạy cho tài khoản đó); lỗi đăng ký ghi ở
  `%LOCALAPPDATA%\TextVN\logs\register.log`. Chỉ khi cài **có giao diện** mà đăng ký
  thất bại, bộ cài mới trả exit code 10.
- Microsoft Store: TextVN **đã có trên Store** (gói **MSIX**, Microsoft ký khi phát hành) —
  https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB (Store ID
  `9NV2R7JNNFGK`); cài bằng dòng lệnh: `winget install --id 9NV2R7JNNFGK -s msstore`. File
  `.msix` trên GitHub Release là gói nộp Store (chưa ký) nên **không cài trực tiếp được**.
  Quy trình cập nhật gói: `docs/release/msix-submission.md`. Chính sách riêng tư:
  `PRIVACY_POLICY.txt` (ở gốc repo).

## 1. Cài đặt

Mỗi bản phát hành có hai cách dùng — chọn một.

### Windows

| Cách | Làm gì | Khi nào nên dùng |
|---|---|---|
| **Cài đặt** | Chạy `TextVN-setup-<phiên bản>-windows-x64.exe` → Tiếp → Cài. Bộ cài mặc định cài **cho tài khoản của bạn** (`%LOCALAPPDATA%\Programs\TextVN`, không cần admin). Muốn cài cho mọi tài khoản trên máy: dùng `TextVN-setup-<phiên bản>-windows-x64-machine.exe` (Program Files, UAC một lần). | Máy của bạn, dùng lâu dài: tự khởi động cùng Windows, có trong Settings → Apps để gỡ. |
| **Giải nén dùng ngay** | Giải nén `TextVN-portable-<phiên bản>-windows-x64-*.zip` → nhấn đúp `TextVN.exe`. | Máy mượn, USB, dùng thử. Không ghi gì vào Program Files. |
| **Microsoft Store** | Mở [TextVN trên Microsoft Store](https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB) → *Tải* (hoặc `winget install --id 9NV2R7JNNFGK -s msstore`), rồi mở TextVN **một lần** để app đăng ký bộ gõ cho tài khoản của bạn (bản Store hỏi trước khi đổi phím Ctrl + Shift). Gỡ: Settings → Apps → TextVN → Uninstall — lần đăng nhập kế tiếp TextVN tự gỡ đăng ký bộ gõ và xoá tệp đã chép. | Muốn Store tự cập nhật, gói do Microsoft ký. |

Lần đầu TextVN chạy cho một tài khoản Windows, app tự đăng ký bộ gõ cho tài khoản đó (kể cả
khi đã cài cho mọi người dùng). Nếu vẫn chưa gõ được: chọn *Thoát* trong Bảng điều khiển rồi mở TextVN lại (app tự đăng ký lại khi khởi động),
rồi chọn *TextVN* trong danh sách bộ gõ (**Win + Space**). Nâng cấp lên bản mới **giữ nguyên**
kiểu gõ, tuỳ chọn và thiết lập theo từng ứng dụng của bạn.

**Windows 11 24H2+ (lỗi B7):** một số máy từ chối kích hoạt bộ gõ chỉ đăng ký cho tài khoản
(`register.log` ghi `Đăng ký qua API TSF → 0x80004005` trong khi `COM server HKCU → OK`).
Vì an toàn, TextVN **chỉ** đăng ký cho cả máy khi chính nó nằm trong Program Files (bộ cài
`-machine.exe`); bản cài cho tài khoản, bản portable và bản Store không bao giờ xin UAC mà
báo một lần và hướng dẫn cài `TextVN-setup-<phiên bản>-windows-x64-machine.exe`. Không chạy
`textvn-cli.exe` portable bằng quyền admin (CLI cũng từ chối đăng ký phạm vi máy cho DLL
ngoài Program Files).

Gỡ: *Settings → Apps → TextVN → Uninstall* (bản cài, bản Store) hoặc chuột phải
`uninstall.ps1` → *Run with PowerShell* (bản portable — script chỉ xoá đúng các file của
TextVN, thư mục chỉ bị xoá khi đã trống). Menu khay **Gỡ cài đặt** làm đúng việc tương ứng cho
từng loại.

### macOS (13 Ventura trở lên — Apple Silicon và Intel)

**Yêu cầu**: macOS 13+. Không cần cài thêm gì — engine Rust universal đã nhúng sẵn trong app.
Bản phát hành gồm hai thành phần: `TextVN-IM.app` (bộ gõ) và `TextVN.app` (menu bar + Cài đặt).

**Cách khuyến nghị — Homebrew (tự cập nhật, tự đặt đúng chỗ):**

```bash
brew install --cask hunglinhpt/tap/textvn
```

Homebrew đặt `TextVN-IM.app` vào `~/Library/Input Methods/` (per-user, không cần admin)
và `TextVN.app` vào `/Applications/`. Cập nhật cùng `brew upgrade` (cask của tap tự theo
release mới — hash lấy từ `SHA256SUMS.txt` đã verify chữ ký GPG). Gỡ:
`brew uninstall --cask textvn` (giữ cấu hình) hoặc thêm `--zap` (xoá sạch). Cài xong làm
thêm bước **Bật bộ gõ** bên dưới.

**Cách khác — bộ cài `.pkg`:** tải `TextVN-mac-v<phiên bản>.pkg` rồi mở để cài, hoặc
cài riêng cho bạn, không cần sudo:

```bash
installer -pkg TextVN-mac-v<phiên bản>.pkg -target CurrentUserHomeDirectory
```

Gói cài `TextVN-IM.app` vào `~/Library/Input Methods/` và `TextVN.app` vào `~/Applications/`.

**Bật bộ gõ (1 lần, mọi cách cài):**

1. Mở `TextVN.app` một lần — app tự đăng ký bộ gõ.
2. Vào System Settings → Keyboard → Input Sources → Edit… → (+) → Vietnamese → **TextVN**.

**Bản nén:** `TextVN-macos-universal-v<phiên bản>.zip` (hoặc `.tar.gz`) chứa cả hai app:

```bash
cp -R TextVN-IM.app ~/Library/Input\ Methods/
cp -R TextVN.app ~/Applications/        # hoặc /Applications
xattr -dr com.apple.quarantine ~/Library/Input\ Methods/TextVN-IM.app ~/Applications/TextVN.app
```

**Chuyển bộ gõ**: `Control + Space` (macOS default) hoặc menu Input Source trên menu bar.

**Gỡ cài đặt:** menu bar TextVN → **Gỡ cài đặt TextVN...** (chạy
`TextVN.app/Contents/Resources/uninstall_macos.sh`; bản cài cho mọi người dùng sẽ hỏi quyền
quản trị). Cấu hình ở `~/Library/Application Support/TextVN` được giữ lại. Sau đó bỏ TextVN
khỏi System Settings → Keyboard → Input Sources nếu còn. Bản cài qua Homebrew:
`brew uninstall --cask textvn` (giữ cấu hình; `--zap` xoá cả cấu hình).

> **Chữ ký:** mỗi file phát hành có chữ ký GPG (`.asc`) và Sigstore (`.cosign.sig`/`.cosign.cert`),
> kèm `SHA256SUMS.txt` ký clearsign (`docs/release/signing.md`). Gói **chưa** được ký Apple
> Developer ID/notarize (`docs/release/signing-status-mac.md`), nên Gatekeeper chặn lần đầu mở
> `.pkg`/`TextVN.app`: vào System Settings → Privacy & Security → **Open Anyway** (macOS 15
> không còn cách click phải → Open).

### Linux (Toàn bộ distro doanh nghiệp & phổ thông: RHEL 8.10/9 · SLES 15 · Ubuntu 22.04/24.04 · Debian 12 · Fedora 40–42 · Arch)

Từ bản **0.2.88**, một gói nén duy nhất `TextVN-<phiên bản>-linux-x86_64.tar.gz` chạy trực tiếp
trên toàn bộ **8 dòng distro Linux x86_64** doanh nghiệp và phổ thông:

| Dòng distro | Đại diện đã kiểm E2E trong CI | Framework & Giao diện tự chọn |
|---|---|---|
| **EL8** (glibc 2.28) | RHEL 8.10 · Rocky 8 · AlmaLinux 8 · Oracle Linux 8 | IBus 1.5.19+ · **GTK 3** (đầy đủ 100% tính năng) |
| **EL9** (glibc 2.34) | RHEL 9 · Rocky 9 · AlmaLinux 9 · Oracle Linux 9 | IBus 1.5.25+ · **GTK 3** (tự fallback, SELinux `restorecon`) |
| **SUSE Enterprise** | SLES 15 SP6 · openSUSE Leap 15.6 | IBus / Fcitx5 · **GTK 3** (`zypper`, `/usr/lib64`, `~/.xprofile`) |
| **Ubuntu 22.04 LTS** | Ubuntu 22.04 · Linux Mint 21 · Pop!_OS 22.04 | IBus 1.5.26+ & **Fcitx5 5.0+** · **GTK 4** native (`~/.xprofile` X11/LightDM) |
| **Debian 12** | Debian 12 Bookworm (GNOME / KDE / Xfce / MATE) | IBus 1.5.27+ & **Fcitx5 5.0+** · **GTK 4** native |
| **Ubuntu 24.04 LTS** | Ubuntu 24.04 Noble | IBus 1.5.29+ & **Fcitx5 5.1+** · **GTK 4** native |
| **Fedora / RHEL 10** | Fedora 40–42 Workstation (GNOME) & KDE Spin | IBus 1.5.31+ & **Fcitx5 5.1+** · **GTK 4** native (`/usr/lib64`, SELinux) |
| **Arch Linux** | Arch Linux · Manjaro · EndeavourOS (`paru -S textvn`) | IBus & Fcitx5 · **GTK 4** native (build từ mã nguồn) |

Trình khởi chạy `bin/textvn-settings` tự động chọn **GTK 4** trên distro hỗ trợ `glibc ≥ 2.35` + `libgtk-4`
hoặc **GTK 3** trên RHEL 8/9, SLES 15 / openSUSE Leap 15.6. Máy chỉ dùng **KDE / Fcitx5** (không cài
`libibus`) cài đặt và chạy portable trực tiếp mà không yêu cầu cài IBus.

Tải `TextVN-<phiên bản>-linux-x86_64.tar.gz`, giải nén (luôn chạy trực tiếp script — **không** dùng `source` hay `.`):

```bash
tar xzf TextVN-*-linux-x86_64.tar.gz
cd TextVN-*-linux-x86_64
```

| Cách | Lệnh | Ghi chú |
|---|---|---|
| **Cài cho tài khoản** | `./install.sh` | Cài vào `~/.local`, không cần root; **tự kiểm tra phụ thuộc (`ibus`/`fcitx5`/`gtk3`/`gtk4`) và hỏi `[Y/n]` cài tự động qua `apt`/`dnf`/`zypper`/`pacman` nếu thiếu** (thêm `--install-deps` để tự cài không hỏi, `--no-install-deps` để chỉ kiểm tra); **tự phát hiện xung đột bộ gõ cũ** (`ibus-daemon`+`fcitx5`, `fcitx` v4, `xvnkb`, `ibus-unikey`/`bamboo`, `fcitx5-unikey`, lệch `GTK_IM_MODULE`) kèm lệnh thoát cụ thể; ghi đường dẫn tuyệt đối trong `textvn-settings.desktop`, tạo `~/.xprofile` cho X11/LightDM, bảo vệ `WAYLAND_SOCKET` KWin trên KDE Plasma Wayland và tạo XDG autostart trên RHEL 8.10. |
| **Cài cho cả máy** *(khuyên dùng trên RHEL 8/9, SLES 15, Enterprise)* | `sudo ./install.sh --system` | Cài vào `/usr` (tự chọn `/usr/lib64` trên RHEL/Fedora/SUSE và `/usr/lib` trên Debian/Ubuntu/Arch), tự kiểm tra và hỏi `[Y/n]` cài gói phụ thuộc còn thiếu (thêm `--install-deps` để tự cài không hỏi), cập nhật `/var/cache/ibus/bus/registry` (`ibus write-cache --system`) và chuẩn hoá nhãn SELinux (`restorecon` cả `lib*` lẫn `share/`). Mọi tài khoản dùng ngay TextVN qua daemon gốc. |
| **Chạy ngay (portable)** | `./textvn-portable.sh` | Không cài gì vào hệ thống; tự kiểm tra phụ thuộc & xung đột IME đang chạy (báo rõ lệnh thoát bộ gõ cũ nếu xung đột cứng, thêm `--force` nếu muốn ép chạy); tự chọn IBus hoặc Fcitx5 theo ABI khả dụng; trên GNOME Wayland (RHEL 8/9 / Ubuntu 22.04) tự bật **live-register** không khởi động lại `ibus-daemon` (không làm đóng terminal). *(Lưu ý KDE Plasma Wayland: KWin quản lý `fcitx5` qua `WAYLAND_SOCKET`, hãy dùng `./install.sh` thay vì portable).* Tắt sạch bằng `./textvn-portable.sh stop`. |

Gỡ bản cài: `~/.local/share/textvn/uninstall.sh` (hoặc `sudo /usr/share/textvn/uninstall.sh`) — tự dọn
sạch khối `# BEGIN TextVN` trong `~/.xprofile`, XDG autostart và cache IBus/desktop. Thêm `--purge`
nếu muốn xoá cả cấu hình.

**Yêu cầu runtime tối thiểu:**
- **RHEL / Rocky / Alma / Oracle 8–9**: `sudo dnf install -y ibus ibus-libs gtk3`
- **SLES 15 / openSUSE Leap 15.6**: `sudo zypper install -y ibus libgtk-3-0` (hoặc `fcitx5`)
- **Ubuntu 22.04–24.04 / Mint 21 / Pop!_OS / Debian 12**: `sudo apt install -y ibus libibus-1.0-5` (hoặc `fcitx5`)
- **Fedora 40–42**: `sudo dnf install -y ibus gtk4` (Workstation) hoặc `sudo dnf install -y fcitx5 gtk4` (KDE Spin)

**Dựng từ mã nguồn** (nếu muốn tự biên dịch trên kiến trúc khác hoặc tuỳ chỉnh):

```bash
# Ubuntu / Debian (chỉ cài gói IBus nếu máy đang dùng IBus / ibus-unikey — không cài đè fcitx5):
sudo apt install cargo cmake pkg-config g++ libibus-1.0-dev libgtk-4-dev ibus dbus libdbus-1-dev
./scripts/install_linux.sh

# RHEL 8.10 / Rocky 8 / AlmaLinux 8 / RHEL 9 (CMake tự fallback sang GTK 3 khi máy không có GTK 4):
# (RHEL 8: --enablerepo=codeready-builder-for-rhel-8-x86_64-rpms; Alma/Rocky 8: powertools; EL9: crb)
sudo dnf --enablerepo=powertools install -y gcc make cmake pkgconf-pkg-config ibus-devel gtk3-devel ibus dbus-daemon
./scripts/install_linux.sh

# SLES 15 / openSUSE Leap 15.6 (CMake tự chọn C++17 cho Fcitx5 < 5.1.12 và GTK 3):
sudo zypper install -y gcc-c++ cmake pkg-config ibus-devel gtk3-devel ibus
./scripts/install_linux.sh
```

Nếu máy đã cài sẵn `ibus-unikey`: giữ nguyên IBus, đăng xuất và đăng nhập lại 1 lần (nếu chưa thấy trong
menu), sau đó chọn **Vietnamese (TextVN)** bằng `Super + Space` (hoặc bỏ *Unikey* trong *Cài đặt → Bàn
phím → Nguồn nhập* để tránh nhầm hai bộ gõ). Kiểm tra môi trường Linux (OS, glibc, session/desktop,
SELinux/AppArmor, IBus/Fcitx5, GTK4/GTK3) nhanh bằng lệnh `textvn doctor` (hỗ trợ `--json` và xuất gói
chẩn đoán an toàn không chứa chữ đã gõ: `textvn doctor --export diag.zip`).



---

## 2. Bật/tắt tiếng Việt

- Nhấn rồi nhả **Ctrl + Shift** (không kèm phím khác) — như UniKey trên cả 3 nền tảng:
  - **Windows**: TextVN giải phóng `Ctrl + Shift` khỏi phím tắt chuyển ngôn ngữ mặc định của Windows (bộ cài chọn sẵn; bản Store hỏi trước khi đổi); tray có bộ dò tap **chỉ quan sát** (không ăn phím, không gõ thay) nên tổ hợp được nhận ở **mọi ứng dụng** — kể cả khi bạn đang đứng ở bàn phím khác trong Win+Space — đổi mode tức thì và đồng bộ icon khay hệ thống **[V]** (Tím) ↔ **[E]** (Xanh). Hai lần bấm trong 0,25 giây tính là một (chống lật đôi khi cả tray lẫn engine cùng nhận một lần bấm).
  - **macOS**: TextVN nhận diện tổ hợp `Ctrl + Shift` tap trong `flagsChanged`, đồng bộ với menu bar app `TextVN.app` để chuyển đổi chế độ và hiển thị rõ chỉ báo **[V]** / **[E]** trên thanh menu bar.
  - **Linux**: IBus và Fcitx5 tự động cập nhật icon `textvn_v` ↔ `textvn_e` và nhãn `V` ↔ `E` trên thanh trạng thái / khay hệ thống.
- Hoặc nhấn tổ hợp **Ctrl + Shift + Space**.
- **Gõ nhầm sang tiếng Anh**: nếu kết quả biến đổi KHÔNG phải âm tiết Việt
  hợp lệ hoặc là từ tiếng Anh thông dụng (mà không đụng cách gõ Telex của từ
  Việt thông dụng), TextVN tự trả lại đúng chuỗi phím bạn gõ khi kết thúc từ
  (dấu cách/dấu câu). Nghiêm trọng hơn: **Escape** khôi phục nguyên chuỗi phím
  ngay giữa chừng; **Tab** hoàn tất từ tiếng Anh đang gõ dở thành từ đầy đủ
  theo từ điển dựng sẵn (3000 từ tần suất cao nhất).

  **Gợi ý hoàn tất từ tiếng Việt** (0.2.33, tắt mặc định): bật
  `"suggest": { "enabled": true }` trong `config.v1.json` thì gõ dở một âm tiết
  rồi nhấn **Tab** sẽ hoàn tất thành âm tiết tần suất cao nhất khớp tiền tố —
  `ngư` + Tab → `ngưng`, giữ hoa đầu từ (`Ngư` + Tab → `Ngưng`). Tab không khớp
  ứng viên nào thì đi qua cho ứng dụng (thụt lề, chuyển ô) như cũ. Tắt toàn bộ bằng bỏ chọn "Khôi phục từ tiếng Anh khi
  gõ sai"; **Từ điển EN...** để thêm từ riêng — từ bạn thêm thắng mọi phỏng
  đoán của engine (kể cả khi kết quả trùng từ Việt thông dụng như
  `cow`/`cơ`). Vị trí từng nền tảng: **Windows** Bảng điều khiển → "Từ điển
  EN..."; **macOS** Settings → "Từ điển EN..."; **Linux** cửa sổ cài đặt →
  nút "Từ điển EN..." cạnh "Gõ tắt...". Quy tắc ưu tiên đầy đủ:
  [language-detection.md](specs/language-detection.md).
- Hoặc click chuột trái trực tiếp vào biểu tượng trên khay hệ thống (Windows) / menu bar (macOS) / status area (Linux) để chuyển đổi nhanh giữa tiếng Việt và tiếng Anh.
- Khi đang soạn thảo, chữ hiển thị tự nhiên, không bị gạch chân trên Word, Notepad, Safari
  và các ứng dụng GTK trên Linux (Windows TSF dùng `TF_LS_NONE`, macOS gõ kiểu non-preedit
  sau cài, Fcitx5/IBus không kềm gạch nào). Riêng **Chrome/Edge/Electron/Qt trên Linux** tự
  vẽ gạch chân cho mọi chữ đang soạn của bộ gõ nào — đây là hành vi của chính ứng dụng đó,
  TextVN không tắt được từ phía bộ gõ (chỉ có thể gõ kiểu non-preedit).

Trạng thái V/E được ghi nhớ xuyên suốt các lần khởi động.

## 3. Kiểu gõ

**Telex** (mặc định)

| Gõ | Ra | Gõ | Ra |
|---|---|---|---|
| `aa` `ee` `oo` | â ê ô | `aw` `ow` `uw` | ă ơ ư |
| `dd` | đ | `uow` / `uwow` | ươ (`nguowif` → người) |
| `w` (đứng riêng) | ư (`nhw` → như, `ww` → w) | | |
| `s` `f` `r` `x` `j` | sắc huyền hỏi ngã nặng | `z` | xoá dấu thanh |

Gõ dấu ở cuối từ hay ngay sau nguyên âm đều được (`tieengs` = `tieesng` = tiếng). Bấm lại
đúng phím dấu để gõ chữ đó (`ass` → as). Bật **Caps Lock** vẫn gõ dấu được (`VIEETJ` →
VIỆT); chữ viết tắt gõ bằng Shift như `USA`, `JSON` giữ nguyên.

**VNI**: `1`–`5` sắc huyền hỏi ngã nặng · `6` mũ (â ê ô) · `7` móc (ơ ư) · `8` trăng (ă) ·
`9` đ · `0` xoá dấu thanh. **VIQR** và **Telex đơn giản** (`w` chỉ là dấu sừng sau nguyên âm:
`aw ow uw`) cũng có sẵn.

**Quick Telex** (tuỳ chọn): `cc`→ch `gg`→gi `kk`→kh `nn`→ng `qq`→qu `pp`→ph `tt`→th.

## 4. Bảng điều khiển

Windows: nhấn biểu tượng khay. macOS: menu bar TextVN → **Cài đặt...** (⌘,). Linux: chạy
`textvn-settings`, mở *TextVN* trong menu ứng dụng, hoặc chọn **Cài đặt TextVN…** trong menu
IBus/Fcitx5.

Bố cục chi tiết: [ui-spec.md](release/ui-spec.md).

| Mục | Ý nghĩa |
|---|---|
| Bảng mã | Unicode dựng sẵn (mặc định) · Unicode tổ hợp · TCVN3 (ABC) · VNI Windows — cho tài liệu/font cũ |
| Kiểu gõ | Telex · VNI · VIQR · Telex đơn giản |
| Bật gõ tiếng Việt | như Ctrl + Shift |
| Dấu mới / Dấu cũ | `hoà, thuỷ, khoẻ` hoặc `hòa, thủy, khỏe` (chỉ khác ở vần oa/oe/uy) |
| Khôi phục từ tiếng Anh khi gõ sai | `asdf ` không thành "àd" |
| Đặt dấu tự do | gõ phím dấu ở bất kỳ đâu trong từ |
| Tự viết hoa chữ đầu câu | sau `.` `!` `?` và Enter |
| Quick Telex | như trên |
| Gõ tắt cả khi tắt tiếng Việt | gõ tắt vẫn bung khi đang ở chế độ E |
| Khởi động cùng Windows (macOS: Khởi động cùng OS) / Bật hội thoại này khi khởi động | Windows và macOS |
| Gõ không gạch chân (Non-preedit) · Chạy ngầm trong menu bar | chỉ macOS |
| Dành Ctrl + Shift cho TextVN | chỉ Windows: tắt phím tắt Ctrl + Shift đổi bàn phím của Windows để Ctrl + Shift luôn chuyển V/E; bỏ chọn thì trả lại cho Windows (đúng giá trị trước đó, gồm cả phím đổi ngôn ngữ) và TextVN không còn tự kéo bạn về TextVN khi Windows đổi bàn phím. Gỡ cài đặt cũng trả lại như vậy |
| Trợ lý ngữ pháp → Chế độ | xem mục *Trợ lý ngữ pháp* ngay dưới bảng này (mặc định **Chỉ gợi ý** từ 0.2.38) |

Mọi thay đổi lưu ngay, không cần khởi động lại. **Mặc định** đưa mọi tuỳ chọn về ban đầu
nhưng giữ nguyên bảng gõ tắt.
### Trợ lý ngữ pháp (thử nghiệm)

Kiểm tra **cả câu** tiếng Việt lẫn tiếng Anh (kể cả câu mix văn phòng như
"vui lòng check lại file report nhé"), hoàn toàn trên máy bạn: không gửi chữ gõ
đi đâu và không ghi nội dung gõ vào log. **Mặc định bật ở chế độ Chỉ gợi ý**
từ 0.2.38. **Windows**: panel tại caret hiện câu vừa gõ với **gạch chân đỏ
đúng từ sai** + tổng số lỗi + nút **Sửa tất cả** (bấm chuột được: click từ
gạch chân chọn gợi ý, click lần nữa áp sửa); click ngoài panel đóng panel.
Từ bản sau 0.2.45 panel **sống theo câu**: câu đang sai thì panel hiện ngay ở
dấu cách/dấu phẩy kế tiếp, sửa xong (kể cả bằng Backspace) thì ẩn ngay; panel
**không chiếm phím gõ** — gõ tiếp bình thường, Enter vẫn là xuống dòng, Tab/mũi
tên đi tới ứng dụng. Chữ trong panel to hơn để dễ đọc.

**Phím tắt trợ lý (bản sau 0.2.46)** — một phím làm cả hai việc *sửa* và *dự đoán*:

| Hệ điều hành | Phím | Khi câu có lỗi | Khi câu đã đúng | Khi không có gì để làm |
|---|---|---|---|---|
| Windows | **Ctrl + Space** | sửa **hết** lỗi của câu (kể cả lỗi chính tả có gợi ý) | dự đoán chữ như Tab (bấm tiếp = ứng viên kế) | phím tới ứng dụng như thường (Ctrl + Space vẫn gọi gợi ý code của IDE) |
| macOS | **Option + Space** (hoặc Ctrl + Space nếu đã tắt phím tắt đổi nguồn nhập của hệ thống) | như trên | như trên | phím tới ứng dụng (Option + Space vẫn gõ dấu cách cứng) |
| Linux | **Ctrl + Space** | như trên | như trên | phím tới ứng dụng |

- Sửa xong bấm phím tắt lần nữa là dự đoán tiếp theo câu đã sửa; **Ctrl + Z** (macOS **⌘ + Z**) trong 5 giây hoàn tác lần sửa.
- Nút **Sửa tất cả** trên panel (Windows) cũng sửa cả lỗi chính tả có gợi ý **khi chỉ có một cách sửa** (vd. `chềt` → `chết`). Từ có nhiều cách sửa (vd. `hõc` → `học` hay `hóc`) được hiển thị để bạn tự chọn, không bị sửa hàng loạt. Lỗi cần viết lại câu (phủ định kép…) chỉ hiển thị, không tự sửa.
- **Báo sai dấu thanh** (từ 0.2.73): trợ lý có sẵn từ điển âm tiết trong máy (không cần từ điển của hệ điều hành) nên bắt được từ như `chềt`, `bẵt`. Từ mượn, tên riêng và chữ tiếng Anh không bị báo.
- **Tự học & Dream RSI** (từ 0.2.74, bật mặc định): trong khung *Trợ lý ngữ pháp* của Cài đặt có ô *Tự học từ và cách sửa bạn hay dùng (chỉ trên máy này)*, dòng số liệu *Đã học: N từ · M cặp sửa | Dream RSI: tiết kiệm X% số phím* và nút *Xóa dữ liệu đã học*. Chỉ học trên máy bạn (không gửi đi đâu), không học trong ô mật khẩu và terminal, không lưu phím hay câu văn. Dream RSI đo % phím bạn không phải gõ nhờ gợi ý (cần bật *Gợi ý hoàn tất từ*); số liệu cộng dồn qua các phiên. Bấm *Mặc định* giữ nguyên dữ liệu đã học.
- Chọn từng lỗi bằng phím (Windows): **Ctrl + Shift + G** mở panel ở chế độ chọn — ↑/↓ hoặc Tab chuyển lỗi, Enter sửa. **Alt + 1…3** áp gợi ý thứ n (mọi ứng dụng, kể cả Teams/Electron/Notepad++); **Esc** đóng.
- Notepad++ và các ứng dụng Win32 cũ (IMM32) cũng sửa được, kể cả ô nhập kiểu WinForms/Delphi (phần mềm kế toán, hành chính — bản sau 0.2.48): TextVN đọc lại chữ trước con trỏ để xác minh trước khi sửa; ứng dụng không cho đọc thì không sửa gì.
- **Alt + Space không phải phím của TextVN** (bản sau 0.2.47): tổ hợp này thuộc menu cửa sổ của Windows và các trình khởi chạy (PowerToys Run, Copilot, ChatGPT…), nên TextVN không bao giờ giữ nó. Ctrl + Alt + Space cũng hay là phím toàn cục của ứng dụng khác (ví dụ Claude desktop).

**macOS**: danh sách gợi ý trong bảng candidate của IMK (bấm chuột để chọn).
**Linux** (IBus/Fcitx5): danh sách gợi ý trong bảng candidate + dòng phụ "Trợ
lý TextVN"; chọn gợi ý bằng **Alt + 1…3** (phím số trần là gõ số), **Esc** đóng.
Cả hai cũng **sống theo câu** như Windows: hiện khi câu đang sai, ẩn khi đã đúng,
không chiếm phím gõ.
Không muốn thấy gợi ý, chọn Chế độ = *Tắt* (Windows thêm công tắc nhanh ở
khay hệ thống).

| Mục | Giá trị | Ý nghĩa |
|---|---|---|
| Chế độ | Tắt | không làm gì |
| | Chỉ gợi ý | khi kết thúc câu (. ! ?) hiện danh sách gợi ý sửa, bạn tự chọn hoặc bỏ qua |
| | Tự sửa lỗi an toàn | tự sửa các lỗi chắc chắn (lặp từ, thừa khoảng trắng trước/triếu sau dấu câu, viết hoa đầu câu, **sai vị trí dấu** như "nghiã"→"nghĩa") |

Từ 0.2.75 chỉ còn **một** lựa chọn *Chế độ* (bỏ ô *Tự động sửa* trước đây bắt chọn hai lần): *Tự sửa lỗi an toàn* luôn chỉ sửa lỗi chắc chắn. Dòng mô tả dưới ô Chế độ đổi theo lựa chọn.

- Chỉ sửa khi con trỏ đang ở cuối câu và không bôi đen; không xác minh được văn bản trước con trỏ thì **không sửa gì** (an toàn hơn sửa nhầm).
- Hoàn tác đúng một bước: bấm **Ctrl + Z** (macOS: **⌘ + Z**) trong vòng 5 giây sau khi tự sửa; sang phím khác hoặc quá 5 giây thì không hoàn tác bằng cách này.
- Windows có thêm công tắc bật/tắt nhanh ở khay hệ thống; kích hoạt ngay, không cần mở bảng điều khiển.
- **Không hiện toast khay khi gõ thường** (tránh noise): toast chỉ xuất hiện khi chế độ *Tự sửa lỗi* vừa tự sửa câu (kèm nhắc Ctrl+Z), tối đa 1 lần/60 giây.
- Chuẩn chất lượng "không bao giờ bêu chữ đúng": **0/981 câu tiếng Việt đúng** bị báo nhầm trên tập kiểm độc lập (bản 0.2.36); thà im lặng còn hơn sửa sai.
- Đang thử nghiệm: đã qua kiểm thử tự động nhưng chưa kiểm trên mọi ứng dụng. Nếu thấy sửa sai, đặt Chế độ về *Tắt* và báo lỗi kèm tên ứng dụng (đừng dán nội dung câu riêng tư).

Thiết kế và giới hạn: [P4-0-MASTER-PLAN.md](50-assist/P4-0-MASTER-PLAN.md).

### Năng suất văn phòng (từ 0.2.45)

Bộ tiện ích cho công việc hằng ngày — chạy **trên máy bạn**, không gửi gì đi đâu:

| Tính năng | Cách dùng | Kết quả |
|---|---|---|
| Gõ tắt theo kiểu chữ | gõ `hd` / `Hd` / `HD` + Tab | `hợp đồng` / `Hợp đồng` / `HỢP ĐỒNG` (gõ tắt đã có chữ hoa chủ đích như `cty` = `Công ty TNHH` thì giữ nguyên) |
| Công thức bảng tính | gõ `=sum(a1:a10)`, `=if(...)`, `=vlookup(...)` ở đầu ô | giữ nguyên công thức, không bị bỏ dấu tiếng Việt; trong ngoặc kép của công thức vẫn gõ tiếng Việt bình thường |
| Số tiền nhanh | `=15450000d` + Tab · `=15450000vnd` + Tab · `=15000000bc` + Tab | `15.450.000 đồng` · `15.450.000 VNĐ` · `Mười lăm triệu đồng chẵn` |
| Cụm từ hành chính | gõ sai các cụm quen thuộc | tự sửa: "bổ xung"→"bổ sung", "xử dụng"→"sử dụng", "kiểm xoát"→"kiểm soát", "chính sác"→"chính xác", "sát nhập"→"sáp nhập", "giành thời gian"→"dành thời gian"… |
| Khoảng trắng trước % | `đạt 100 %` | tự sửa thành `100%` |
| Identifier cho coder | `useState`, `onPress`, `getElementById`… | không bị bỏ dấu giữa từ; thuật ngữ tech/business (KPI, EBITDA, margin, cargo…) tự khôi phục khi gặp dấu cách; Tab hoàn tất theo tiền tố (`ebit`+Tab → `EBITDA`) |
| Bảng trợ lý khi dừng gõ (Windows, macOS, Linux) | gõ rồi dừng **1 giây** — giữa từ, sau `.` `,` hay dấu cách đều được | tự kiểm tra từ và câu, hiện bảng gợi ý (chế độ gợi ý) hoặc phần lỗi chưa sửa được (sửa lỗi an toàn); gõ tiếp bảng ẩn ngay, không che chữ đang gõ. Bấm "Sửa tất cả" hoặc Alt+1…3 để áp |
| Ngoặc thay `ơ`/`ư` (Telex) | `ch]a` · `m[f` · `h[n` · `th][ng` | `chưa` · `mờ` · `hơn` · `thương`. Đầu từ, trong ngoặc mở và trong code `[` `]` vẫn là ngoặc: `arr[0]`, `[a, b]`, `- [ ] việc`, `m[n-1]`, `[tôi]` giữ nguyên (0.2.69). Vần bắt đầu bằng ơ/ư gõ `ow`/`uw` |
| Gạch nối dài | `a--b` · `Hà Nội -- TP.HCM` | `a—b` · `Hà Nội — TP.HCM`; `--force`, `i--;`, `<!-- -->`, `.btn--primary`, `x = 1 -- comment` giữ nguyên; gõ thêm `-` thứ ba ra `---` |
| Terminal | Windows Terminal, PowerShell, iTerm2, GNOME Terminal, Konsole… | Tab luôn thuộc shell (không dự đoán), không học chữ gõ ở đây (kể cả mật khẩu `sudo`); Mode E đưa phím thẳng tới app (vim, less) |
| **Chuyển đổi văn bản bôi đen** | bôi đen đoạn văn bản → **Ctrl + Shift + F9** (cả Windows, macOS và Linux) | tự nhận ra và sửa: **chữ lạ** khi mở file sai bảng mã (`Tiáº¿ng Viá»‡t` → `Tiếng Việt`), **bảng mã cũ** TCVN3/ABC (.VnTime) · VNI-Windows · Unicode tổ hợp → **bảng mã TextVN đang dùng**, và **chữ gõ nhầm chế độ E** (`tooi ddi hocj` → `tôi đi học`, theo kiểu gõ đang dùng — từ đã có dấu giữ nguyên). Chạy cả ở Notepad++ và ô nhập WinForms/Delphi; undo bằng Ctrl+Z của ứng dụng | <!-- E145-FIXTURE -->

Chuyển mã chỉ ghi khi chắc chắn: văn bản đã là Unicode, hoặc không đủ tín hiệu nhận diện,
thì **không đụng gì** (thà bỏ qua còn hơn phá văn bản).

### Dự đoán văn bản — Tab / Ctrl + Space (bản sau 0.2.45)

**Bật trong bảng điều khiển** (từ 0.2.50): đánh dấu *"Gợi ý hoàn tất từ (Tab /
Ctrl+Space)"* ở mục tuỳ chọn gõ — có trên cả Windows (khay hệ thống), macOS và
Linux. Hoặc sửa `config.v1.json`: `"suggest": { "enabled": true }`
(**mặc định tắt** — Tab giữ nguyên hành vi cũ của ứng dụng cho tới khi bạn bật).
⚠️ Trên Linux, bản **trước 0.2.50 không có nút bật** trong bảng cài đặt — nếu
bạn đang dùng bản cũ, cập nhật lên bản mới rồi bật trong bảng điều khiển. Khi bật:

| Bạn gõ | Nhấn | Kết quả |
|---|---|---|
| `phát` | Tab | `phát triển` + chữ mờ ` phần mềm` — Tab tiếp nhận luôn cụm đó (`phát triển phần mềm`, chuỗi gợi ý — 0.2.93); muốn ứng viên khác (`phát sinh` → `phát biểu` …): Ctrl+Space |
| `phát triển` (có hoặc chưa có dấu cách) | Tab | `phát triển phần mềm` — ngữ cảnh nhiều từ được ưu tiên hơn hoàn tất âm tiết cuối |
| `Kính gửi` | Tab | `Kính gửi quý khách hàng` — Tab tiếp: `… tiềm năng` (nối tiếp); Ctrl+Space: `ban giám đốc` → `quý công ty` … |
| `Cộng hòa` · `CỘNG HÒA` | Tab | `Cộng hòa xã hội chủ nghĩa Việt Nam` · `CỘNG HÒA XÃ HỘI CHỦ NGHĨA VIỆT NAM` |
| `Độc lập` | Tab | `Độc lập - Tự do - Hạnh phúc` |
| `Thank you` · `looking forward to` | Tab | `Thank you very much` · `looking forward to hearing from you` |

- **Chữ mờ gợi ý sẵn** (bản sau 0.2.46): Windows hiện **chữ xám ngay sau con trỏ** đúng phần
  Tab sẽ chèn — nhấn Tab để nhận, gõ tiếp thì chữ mờ biến mất (chữ mờ chỉ là hình vẽ, không
  bao giờ lọt vào văn bản). macOS hiện ô `⇥ phần mềm` trong bảng ứng viên (bấm để nhận);
  Linux hiện dòng phụ `⇥ phần mềm` của bảng IBus/Fcitx5.
- **Phím tắt trợ lý** (Windows/Linux: Ctrl + Space; macOS: Option + Space)
  sửa hết lỗi của câu trước, câu đã đúng thì dự đoán như Tab — xem bảng *Phím tắt trợ lý* ở
  mục Trợ lý ngữ pháp. Đang bôi đen thì Ctrl + Space kiểm tra vùng bôi đen. Không có lỗi lẫn
  dự đoán thì phím tới ứng dụng như bình thường.
- Chữ hoa/thường: viết hoa đầu từ đang gõ thì ứng viên viết hoa theo; cụm **nối tiếp** không
  tự viết hoa theo từ trước (`Xin` + Tab → `Xin chào`, không phải `Xin Chào`); tên riêng giữ
  đúng chính tả (`Việt Nam`). Kiểu dấu (`hòa`/`hoà`) theo lựa chọn *Kiểu đặt dấu* của bạn.
- Xuống dòng là ngữ cảnh mới: Tab ở đầu dòng mới không nối cụm của dòng trên.
- Không khớp gì thì Tab đi qua cho ứng dụng (thụt lề, chuyển ô Excel/form) như cũ;
  **Shift + Tab** không bao giờ bị TextVN dùng.
- **macOS**: dùng **Option + Space** (bản sau 0.2.46). `Ctrl + Space` mặc định là phím tắt
  *Chọn nguồn nhập trước* của hệ thống — muốn dùng cả Ctrl + Space, tắt phím tắt đó ở
  *System Settings → Keyboard → Keyboard Shortcuts → Input Sources* (Tab vẫn dùng được mà
  không cần đổi gì).

### Chẩn đoán trợ lý trên Linux (nếu gợi ý không hiện)

Chạy engine với biến môi trường `TEXTVN_ASSIST_DEBUG=1` rồi mở journal để xem
chính xác gate nào đang chặn (**chỉ log cờ và số đếm — không bao giờ log nội
dung câu bạn gõ**):

```bash
# IBus (Ubuntu/RHEL/GNOME mặc định): chạy trực tiếp engine với log debug trong terminal riêng
# (KHÔNG dùng `killall` hay `ibus-daemon --replace` trên GNOME Wayland; dùng `-f` vì /proc/comm giới hạn 15 ký tự)
pkill -f -u "$(id -u)" 'textvn-ibus-engine' 2>/dev/null || true
TEXTVN_ASSIST_DEBUG=1 "${HOME}/.local/lib/textvn/textvn-ibus-engine" --ibus &
journalctl --user -f | grep "assist"
```

Các dòng sẽ cho biết: `vi/state/mode` (bộ gõ đang bật? trợ lý bật? chế độ gì),
`count=0` (câu sạch — không có gì để gợi ý), hay `câu < 3 từ` (câu quá ngắn —
thiết kế D11). Nếu `mode=0` dù chưa từng tắt: bật **Chế độ = Chỉ gợi ý** trong
`textvn-settings`; nếu `state=0`: bật lại ở khay/menu.

## 5. Gõ tắt

Bảng điều khiển → **Gõ tắt...** → mỗi dòng một mục:

```
vn = Việt Nam
cty = Công ty TNHH
dc = Địa chỉ:\n123 Lê Lợi
# dòng bắt đầu bằng # là ghi chú
```

Gõ chữ tắt rồi nhấn **Tab** (hoặc **Space** — chọn ở cuối cửa sổ) để bung. Chữ tắt không
phân biệt hoa/thường, chỉ bung khi đứng đầu một từ (`xvn` không bung), nội dung tối đa 64 ký
tự; dòng sai được báo và bôi đen khi bấm Lưu.

## 6. Cấu hình

| | Windows | macOS | Linux |
|---|---|---|---|
| Tuỳ chọn | `%APPDATA%\TextVN\config.json` | `~/Library/Application Support/TextVN/config.json` | `~/.config/TextVN/config.json` |
| Trạng thái V/E | `%APPDATA%\TextVN\state.json` | khoá `enabled` trong `config.json` (không có `state.json`) | `~/.config/TextVN/state.json` |

Cùng định dạng (schema `schemas/config.v1.schema.json`) — chép file giữa các máy được.
Bảng điều khiển chỉ sửa đúng khoá bạn đổi và giữ nguyên phần còn lại; file hỏng được giữ lại
thành `config.json.bak`. Gỡ cài đặt không xoá cấu hình.

## 7. Xử lý sự cố

| Hiện tượng | Cách xử lý |
|---|---|
| Windows: không thấy TextVN khi nhấn Win + Space (hoặc bản portable chưa chạy trên Win11 Enterprise 23H2/24H2+) | Mở **Bảng điều khiển → [Hướng dẫn] → [Cài & bật TSF]** để đăng ký lại, kiểm tra kích hoạt thật và xem nguyên nhân chi tiết từ `%LOCALAPPDATA%\TextVN\logs\register.log` (hoặc chạy `textvn-cli doctor`). Nếu vừa tải tệp `.zip` portable từ Internet, chuột phải tệp `.zip` → *Properties → Unblock* trước khi giải nén. Nếu Windows 11 Enterprise 23H2/24H2+ vẫn từ chối kích hoạt đăng ký per-user (HKCU), cài **bộ cài cho mọi người dùng** `TextVN-setup-<phiên bản>-windows-x64-machine.exe` (Program Files, HKLM một lần). |
| Windows: gõ trong ô mật khẩu không ra dấu | Chủ ý — TextVN tắt trong ô mật khẩu. |
| Windows: Ctrl + Shift lúc được lúc không, hoặc đổi sang bàn phím khác | Windows mặc định cũng dùng Ctrl + Shift để đổi bố cục bàn phím — nếu Windows còn giữ phím này, một lần bấm vừa đổi mode TextVN vừa đổi bàn phím hệ thống. Bảng điều khiển → chọn **Dành Ctrl + Shift cho TextVN** (bộ cài chọn sẵn), hoặc tự tắt ở *Settings → Time & language → Typing → Advanced keyboard settings → Input language hot keys → Switch Keyboard Layout: (None)*. **Ctrl + Shift + Space** luôn dùng được. `textvn-cli doctor` cho biết Windows còn giữ phím này không. |

| Windows: chọn TextVN xong vẫn gõ ra tiếng Anh/không ra chữ, hoặc TextVN không có trong Win+Space | (1) Win11 24H2+ có thể từ chối kích hoạt bộ gõ chỉ đăng ký cho tài khoản (HKCU) — bản cài cho tài khoản, portable và Store không tự xin UAC; (2) TextVN từng bị mất khỏi danh sách Win+Space sau nâng cấp liên tục. Cách xử lý: chạy **bộ cài cho mọi người dùng** `TextVN-setup-<phiên bản>-windows-x64-machine.exe` (Program Files, UAC một lần) — luồng `/ALLUSERS` được CI kiểm chứng đầy đủ; sau cài, đăng xuất/đăng nhập nếu vẫn chưa thấy. Kiểm tra nhanh: PowerShell `Get-WinUserLanguageList` phải thấy dòng chứa `{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}`. |
| Windows: phần mềm diệt virus / SmartScreen cảnh báo | Gói mặc định không dùng hook bàn phím toàn cục hay tiêm mã; xem [antivirus-false-positive.md](specs/antivirus-false-positive.md). Bản phát hành chưa có chữ ký Authenticode (đang chờ SignPath Foundation) — kiểm `checks.authenticode` trong `RELEASE_REPORT.json` của gói; tính toàn vẹn kiểm bằng chữ ký GPG/Sigstore (`release/signing.md`). Bản Store: gói được Microsoft ký, nhưng ở lần mở đầu app chép chương trình (chưa ký Authenticode) ra `%LOCALAPPDATA%\Programs\TextVN-Store` để đăng ký bộ gõ — Kaspersky từng cách ly các tệp này (2026-10-11); khôi phục từ khu cách ly + thêm ngoại lệ, và gửi báo nhầm theo `antivirus-false-positive.md` §10. |
| Linux: vừa cài mà chưa thấy TextVN | Đăng xuất rồi đăng nhập lại (biến môi trường per-user có hiệu lực từ phiên mới), hoặc thêm *TextVN* trong Cài đặt → Bàn phím (GNOME) / `fcitx5-configtool`. |
| Linux (RHEL 8/9 · SLES 15 · Ubuntu 22.04/Mint · Debian 12 · Fedora 40–42): không chạy được hoặc đóng terminal | (1) Từ **0.2.88**, một tarball `TextVN-<ver>-linux-x86_64.tar.gz` duy nhất tương thích **glibc 2.28+** (EL8/EL9/SLES 15) với **GTK 3** tự động và **glibc 2.35+ / GLIBCXX 3.4.30** (Ubuntu 22.04+, Debian 12, Fedora 40–42) với **GTK 4 + Fcitx5 5.0+**; máy KDE Fcitx5-only không cần cài `libibus`. (2) Không dùng `source` / `.` với `install.sh` hay `scripts/install_linux.sh` (script tự chặn); luôn chạy trực tiếp `./install.sh` hoặc `sudo ./install.sh --system`. (3) Trên RHEL 8/9 & SLES 15 Enterprise, khuyến nghị `sudo ./install.sh --system` để cập nhật `/var/cache/ibus/bus/registry` và nhãn SELinux; trên KDE Plasma Wayland dùng `./install.sh` (để không đứt `WAYLAND_SOCKET` của KWin); trên GNOME Wayland không systemd unit, `./textvn-portable.sh` dùng chế độ **live-register** không restart `ibus-daemon`. (4) Chạy `textvn doctor` (hoặc `textvn doctor --json`) để kiểm tra OS, glibc, SELinux/AppArmor, IBus/Fcitx5 và biến môi trường. |
| Linux: ứng dụng Electron/Chromium (VS Code, Chrome, Discord…) không gõ được | Trên Wayland chạy với `--enable-wayland-ime` (Chrome/Electron ≥ 120) hoặc chạy trên X11 (`--ozone-platform=x11`); đảm bảo `GTK_IM_MODULE=ibus` (hoặc `fcitx`). |
| Linux: Steam / game 32-bit không gõ được với Fcitx5 | Giới hạn của Fcitx5 với ứng dụng 32-bit: chạy Steam với `GTK_IM_MODULE=xim`. |
| Windows: không thấy panel của Trợ lý ngữ pháp | (1) Bản ≤ 0.2.45 không neo được panel trong một số ứng dụng (Notepad Win11…) nên chỉ hiện toast "Phát hiện N lỗi" — bản sau 0.2.45 luôn hiện panel và **bỏ toast phát hiện** (R2-125/R2-126). (2) Chế độ *Tự sửa lỗi* sửa câu **im lặng** rồi hiện toast "Đã tự sửa…" (tối đa 1 lần/60 giây, do **TextVN.exe** ở khay hiển thị) — muốn thấy panel gợi ý, chọn *Chỉ gợi ý*. (3) Máy có **hai bản cài** (cho tài khoản `%LOCALAPPDATA%\Programs\TextVN` và cho mọi người dùng `Program Files\TextVN`) thì tray/bộ gõ của bản cũ có thể chạy thay bản mới: *Settings → Apps* gỡ bản cũ. Từ bản sau 0.2.45 bộ cài **tự quét bản cũ**: cài cho mọi người dùng tự gỡ bản cho tài khoản; cài cho tài khoản khi đã có bản cho mọi người dùng thì hỏi gỡ (cần quyền quản trị); nâng cấp tại chỗ dọn sạch file của bản cũ (giữ cài đặt và bộ gõ). |
| Word: chữ có dấu bị đổi thành không dấu ("hàng" → "hang") hoặc chữ đầu câu tự viết hoa | Đây là **AutoCorrect của Word** khi văn bản đặt ngôn ngữ kiểm tra chính tả là tiếng Anh (gõ tay cũng bị). Đặt ngôn ngữ văn bản là tiếng Việt (*Review → Language → Set Proofing Language*), hoặc tắt *File → Options → Proofing → AutoCorrect Options → Automatically use suggestions from the spelling checker*. |
| Excel: Tab không hoàn tất từ trong ô | Excel tự dùng Tab để chuyển ô (không chuyển phím cho bộ gõ) — dùng **Ctrl + Space** để dự đoán trong ô. |
| Tab / phím tắt không dự đoán gì, không thấy chữ mờ | Dự đoán **tắt mặc định**: bật `"suggest": { "enabled": true }` (mục *Dự đoán văn bản* ở trên). macOS: dùng Option + Space, hoặc tắt phím tắt hệ thống Ctrl + Space (xem trên). Chữ mờ không hiện khi con trỏ đang ở giữa dòng (còn chữ phía sau) hoặc ứng dụng không cho biết vị trí con trỏ. |
| Vừa cập nhật mà một ứng dụng (Zalo, VS Code, Word…) chưa có tính năng mới, hoặc trợ lý/dự đoán không chạy ở đó | Bộ gõ được nạp vào ứng dụng **lúc ứng dụng mở** — ứng dụng đang chạy trước khi cập nhật vẫn dùng bản cũ cho tới khi **mở lại** (hoặc khởi động lại máy). Từ bản sau 0.2.48 bộ cài và khay hệ thống nhắc việc này. |
| Bản 0.2.47: Alt + Space bị TextVN dùng để sửa câu thay vì mở menu cửa sổ | Bản sau 0.2.47 bỏ Alt + Space khỏi TextVN theo yêu cầu (đụng menu cửa sổ và các trình khởi chạy) — phím tắt trợ lý chỉ còn **Ctrl + Space** (macOS **Option + Space**). Cập nhật lên bản mới. |
| Chữ gõ ra bị gạch chân cho tới hết từ | Bình thường: TextVN giữ từ đang gõ trong vùng soạn và chốt khi gõ dấu cách/dấu câu — cách an toàn nhất, không bao giờ xoá nhầm chữ của bạn. |

Thảo luận / hỏi đáp hoặc báo lỗi trực tiếp từ app (cả 3 hệ điều hành): mở bảng điều khiển → **Hướng dẫn** → bấm
**[Chẩn đoán & xuất log]** (nút đầu tiên ngay trong popup Hướng dẫn — tự động kiểm tra xung đột/lỗi và lưu tệp `textvn-diag-*.zip` trên Windows/Linux hoặc `textvn-diag-*.md` trên macOS ra Desktop, chứa sẵn `report_summary.md`, thông tin hệ điều hành/glibc/build, danh sách xung đột bộ gõ, `config.redacted.json`, `register.log`/`install-diag.log`/`textvn.log`), rồi bấm **[Mở thư mục tệp ZIP]** (macOS tự mở Finder chọn sẵn tệp) / **[Copy tóm tắt lỗi]** và **[Mở trang báo lỗi]** (`https://github.com/hunglinhpt/TextVN/issues`).
Trên Windows và macOS còn có thể bấm trực tiếp ngay ở cấp 1 menu khay / thanh menu → **Chẩn đoán & xuất log...** (không cần vào menu con). Từ 0.2.90, tray Windows tự kiểm tra xung đột bộ gõ (UniKey/EVKey/OpenKey/GoTiengViet/VietKey, **Microsoft Vietnamese Telex/VNI** đang bật trong danh sách ngôn ngữ) mỗi lần khởi động và báo một lần cho mỗi tập xung đột mới.
Hoặc chạy nhanh từ dòng lệnh (Windows: `textvn-cli` cạnh `TextVN.exe`; Linux: `textvn`):
- `--check-env` (= `doctor`; Windows shortcut: `textvn-cli doctor --pause`) — hiển thị trạng thái hệ thống, phụ thuộc và **xung đột bộ gõ cũ** (`UniKey`, `EVKey`, `OpenKey`, `GoTiengViet`, Microsoft Vietnamese Telex/VNI, `ibus-unikey`/`bamboo`, `fcitx5-unikey`, chạy song song `ibus-daemon`+`fcitx5`, lệch `GTK_IM_MODULE`; macOS: bộ gõ Vietnamese có sẵn của Apple) kèm gợi ý xử lý cụ thể.
- `--diagnose` (= `doctor --report`) — in báo cáo Markdown sẵn sàng dán lên GitHub Issues.
- `--export-log [diag.zip]` (= `doctor --export auto`) — đóng gói đầy đủ log & thông tin hệ thống (kể cả `version.json` có commit build và loại bản cài/portable, `panic_tail.log`) vào một tệp `.zip`.
Bảng mã lỗi đầy đủ, cách thoát từng bộ gõ xung đột, phụ thuộc theo distro và lưu ý doanh nghiệp/portable: **[TROUBLESHOOTING.md](TROUBLESHOOTING.md)**.
Mọi tệp chẩn đoán đều tự động ẩn tên người dùng và **tuyệt đối không chứa nội dung bạn đã gõ hay từ vựng cá nhân (G8/S2)**.

## Trạng thái từng nền tảng

| Nền tảng | Trạng thái |
|---|---|
| Windows 10/11 x64 (Home / Pro / Enterprise / LTSC — TSF) | Bản thử nghiệm phát hành (release candidate): tương thích toàn dải Windows 10 (1507–22H2) & Windows 11 (21H2–24H2) cả End-user lẫn Enterprise/LTSC; gõ thật qua TSF được kiểm thử tự động trên Windows cho bộ cài (per-user + `-machine.exe`), bản portable (có nút **[Cài & bật TSF]** trong Hướng dẫn) và gói MSIX. Còn chờ chữ ký **Authenticode** qua SignPath Foundation — trước đó SmartScreen/AV có thể cảnh báo. **Đã phát hành trên [Microsoft Store](https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB)** từ 2026-10-11 (gói MSIX do Microsoft ký). |
| Linux IBus / Fcitx5 (8 dòng distro doanh nghiệp & phổ thông) | Bản thử nghiệm phát hành: một tarball đa distro duy nhất (dual-baseline EL8 `glibc ≥ 2.28` + Ubuntu 22.04 `glibc 2.35 / GLIBCXX 3.4.30`, tự chọn bảng cài đặt GTK 4 hoặc GTK 3, hỗ trợ KDE Fcitx5-only), hỗ trợ `install.sh` (per-user hoặc `sudo --system`) và `textvn-portable.sh` (kể cả live-register trên GNOME Wayland); kiểm thử E2E tự động trong CI trên toàn bộ **8 dòng distro thật**: **RHEL 8.10 / AlmaLinux 8**, **RHEL 9 / AlmaLinux 9**, **SLES 15 / openSUSE Leap 15.6**, **Ubuntu 22.04 LTS / Mint 21**, **Debian 12 Bookworm**, **Ubuntu 24.04 LTS**, **Fedora 41 / RHEL 10 upstream** và **Arch Linux**. |
| macOS 13+ (IMK) | Bản thử nghiệm phát hành: bộ gõ IMK, app menu bar, gói `.pkg`; CI build 2 kiến trúc và chạy test. **Chưa** ký Apple Developer ID/notarize — xem lưu ý Gatekeeper ở §1. |

Mọi file phát hành (cả 3 nền tảng) đều có chữ ký GPG `.asc` + Sigstore `.cosign.sig`/`.cosign.cert`.
Kiểm tra nhanh (fingerprint `3921 595A BC96 1199 F153  03B6 C45B 84D0 C7F4 A822`):

```bash
gpg --import gpg-release-key.asc
gpg --verify SHA256SUMS.txt
gpg --decrypt SHA256SUMS.txt 2>/dev/null | sha256sum -c --ignore-missing
```

Chi tiết (kể cả kiểm bằng cosign): [signing.md](release/signing.md). Kết quả kiểm thử của
phiên bản hiện tại: [build-release-report.md](release/build-release-report.md).
