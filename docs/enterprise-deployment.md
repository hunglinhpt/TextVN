# Triển khai TextVN cho doanh nghiệp

Tài liệu cho quản trị viên IT: cài TextVN hàng loạt và đặt chính sách chung cho cả tổ chức trên
Windows, macOS và Linux.

TextVN không kết nối mạng, không có máy chủ quản lý riêng. Bạn triển khai bằng công cụ sẵn có (Intune,
SCCM, Group Policy, Jamf, Ansible…) và điều khiển hành vi bằng **một tệp chính sách** đặt trên từng máy.

---

## 1. Cài đặt hàng loạt

### Windows

Dùng bộ cài **cho cả máy** `TextVN-setup-<phiên bản>-windows-x64-machine.exe` (Program Files, mọi tài
khoản dùng được). Máy ARM64 dùng bản `windows-arm64`.

| Việc | Lệnh |
|---|---|
| Cài im lặng | `TextVN-setup-<phiên bản>-windows-x64-machine.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` |
| Gỡ im lặng | `"%ProgramFiles%\TextVN\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` |
| Kiểm tra đã cài | tệp `%ProgramFiles%\TextVN\TextVN.exe` tồn tại (phiên bản tệp = phiên bản TextVN) |

- Bộ cài trả mã thoát 0 khi đã chép đủ tệp. Từ 0.2.125, bộ cài đăng ký luôn bộ gõ cho cả máy; TextVN tự
  thêm vào danh sách bàn phím của từng người dùng ở lần đầu họ đăng nhập. Người dùng không cần quyền quản
  trị. Nếu người dùng mở TextVN mà không gõ được, xem `%LOCALAPPDATA%\TextVN\logs\register.log`.
- **Microsoft Intune**: đóng gói bộ cài thành *Win32 app* (`IntuneWinAppUtil.exe`), dùng lệnh cài/gỡ ở
  trên, quy tắc phát hiện là tệp `TextVN.exe` ở trên.
- **Configuration Manager (SCCM/MECM)**: tạo *Application* kiểu *Script Installer* với cùng lệnh và quy tắc.
- **Group Policy**: TextVN không có gói MSI. Dùng *Computer Startup Script* chạy lệnh cài im lặng, hoặc
  phân phối qua Intune/SCCM.
- **Microsoft Store**: `winget install --id 9NV2R7JNNFGK -s msstore`. Store tự cập nhật.

### macOS

Bộ cài `TextVN-mac-v<phiên bản>.pkg` cài được cho toàn máy:

```bash
sudo installer -pkg TextVN-mac-v<phiên bản>.pkg -target /
```

Với Jamf Pro, Kandji, Intune for Mac: tải `.pkg` lên làm gói cài. Kịch bản sau cài tự đăng ký bộ gõ cho
người dùng đang đăng nhập. Người dùng vẫn cần thêm TextVN một lần trong System Settings → Keyboard → Input
Sources (macOS không cho phần mềm tự thêm nguồn nhập).

### Linux

**Cách nên dùng: kho gói của bản phân phối.** Máy nhận bản mới qua kênh cập nhật thường lệ
(Red Hat Satellite/Foreman, SUSE Manager, Canonical Landscape, hoặc `unattended-upgrades`/`dnf-automatic`),
và IT có thể sao kho (mirror) vào mạng nội bộ. Kho và lệnh cài từng bản phân phối:
[hướng dẫn sử dụng — Cách 1](user-guide.md#linux).

| Đội máy | Kho | Ansible |
|---|---|---|
| Ubuntu 22.04/24.04/26.04 LTS | PPA `ppa:hunglinhpt/textvn` | `ansible.builtin.apt_repository: repo=ppa:hunglinhpt/textvn` rồi `ansible.builtin.apt: name=textvn` |
| RHEL, AlmaLinux, Rocky, Oracle Linux 8/9/10 (chỉ IBus); Fedora | COPR `hunglinhpt/textvn` | `community.general.copr: name=hunglinhpt/textvn` rồi `ansible.builtin.dnf: name=textvn` |
| SLES 15 SP7, openSUSE Leap 16.0/Tumbleweed, Debian 12/13 | OBS `home:hunglinhpt:textvn` | `community.general.zypper_repository` hoặc `ansible.builtin.deb822_repository` trỏ tới `https://download.opensuse.org/repositories/home:/hunglinhpt:/textvn/<repo>/` |

Gói từ kho cài vào `/usr` cho mọi tài khoản, đọc cùng tệp chính sách `/etc/textvn/policy.json` như bản
tarball. **Bản tarball** dùng cho đội máy không được thêm kho ngoài hoặc bản phân phối chưa có kho:

```bash
tar xzf TextVN-<phiên bản>-linux-$(uname -m).tar.gz
cd TextVN-<phiên bản>-linux-$(uname -m)
sudo ./install.sh --system --install-deps
```

`--system` cài vào `/usr` cho mọi tài khoản; `--install-deps` tự cài gói phụ thuộc không hỏi. Dùng được
trong Ansible, Puppet, Salt hoặc kịch bản cloud-init. Đội máy lẫn x86_64, ARM (Graviton, NVIDIA Jetson/DGX Spark) và RISC-V 64-bit dùng
`$(uname -m)` như trên để mỗi máy lấy đúng gói. Máy không hợp gói (hệ điều hành 32-bit, Alpine, CentOS 7)
làm `install.sh` thoát mã khác 0 kèm mã lỗi như `E_OS_32BIT`, `E_LIBC_MUSL`, `E_GLIBC_TOO_OLD`
([bảng mã lỗi](TROUBLESHOOTING.md)).

---

## 2. Chính sách quản trị

Chính sách là một tệp `policy.json` đặt ở vị trí toàn máy. Người dùng thường không sửa được tệp này.

| Hệ điều hành | Đường dẫn |
|---|---|
| Windows | `%ProgramData%\TextVN\policy.json` |
| macOS | `/Library/Application Support/TextVN/policy.json` |
| Linux | `/etc/textvn/policy.json` |

```json
{
  "policy_version": 1,
  "locked": {
    "style_profile": { "enabled": false },
    "method": "telex",
    "output_charset": "unicode_precomposed"
  },
  "defaults": {
    "suggest": { "enabled": true },
    "assist": { "mode": "highlight" }
  }
}
```

- **`locked`**: giá trị bắt buộc. Người dùng không đổi được; trên Bảng điều khiển các mục này hiện mờ và
  tiêu đề cửa sổ ghi "(do quản trị viên thiết lập)".
- **`defaults`**: giá trị ban đầu cho người dùng chưa tự chọn. Người dùng vẫn đổi được.
  Từ bản 0.2.110, TextVN chỉ ghi vào tệp của người dùng những mục người đó thật sự đổi, nên `defaults` áp cho
  mọi mục còn lại. Máy đã dùng TextVN **0.2.109 trở về trước** có thể đã lưu đủ mọi mục trong `config.json`; trên
  các máy đó `defaults` không thay được lựa chọn cũ. Muốn áp ngay: dùng `locked` cho mục đó, hoặc xoá
  `config.json` của người dùng (gõ tắt và từ điển riêng nằm trong tệp này — sao lưu trước).
- Khoá dùng đúng tên trong tệp cấu hình của TextVN
  ([schema](../schemas/config.v1.schema.json)), lồng nhau như ví dụ.
- Tệp hỏng, sai `policy_version` hoặc đặt giá trị không hợp lệ: TextVN **bỏ qua cả tệp** để người dùng vẫn
  gõ được, và `doctor` báo `W_POLICY_INVALID`.
- Chính sách có hiệu lực khi TextVN và các ứng dụng khởi động lại, thường là ở lần đăng nhập kế tiếp.

<p><img src="images/chinh-sach-khoa.png" width="602" alt="Bảng điều khiển khi chính sách khoá Kiểu gõ Telex, Gợi ý emoji, Trợ lý ngữ pháp Tắt và Tự học"></p>

### Ví dụ hay dùng

| Mục đích | Đặt trong `locked` |
|---|---|
| Không lưu dữ liệu tự học trên máy | `"style_profile": { "enabled": false }` |
| Cố định kiểu gõ Telex, bảng mã Unicode | `"method": "telex", "output_charset": "unicode_precomposed"` |
| Tắt Trợ lý ngữ pháp | `"assist": { "mode": "off" }` |
| Tắt gợi ý emoji khi gõ `:` | `"suggest": { "emoji_inline": false }` |
| Tắt gõ công thức Math & Science | `"math": { "enabled": false }` |
| Không mở Bảng điều khiển khi khởi động | `"show_dialog_on_startup": false` |

### Đặt tệp chính sách

**Windows (PowerShell, chạy bằng quyền SYSTEM hoặc admin — Intune *Platform script*, SCCM, Startup
Script):**

```powershell
$dir = Join-Path $env:ProgramData 'TextVN'
New-Item -ItemType Directory -Force -Path $dir | Out-Null
# Chỉ Administrators/SYSTEM được ghi; người dùng chỉ đọc. Bỏ kế thừa để người dùng không
# tự tạo hay thay tệp trong thư mục (ProgramData mặc định cho người dùng tạo tệp).
icacls $dir /inheritance:r /grant:r 'Administrators:(OI)(CI)F' 'SYSTEM:(OI)(CI)F' 'Users:(OI)(CI)RX' | Out-Null
Set-Content -Path (Join-Path $dir 'policy.json') -Encoding utf8 -Value @'
{ "policy_version": 1, "locked": { "style_profile": { "enabled": false } } }
'@
```

Với Group Policy Preferences, dùng *Files* để chép tệp và *Folder* + kịch bản `icacls` như trên.

**macOS (Jamf *Script* hoặc gói `.pkg` riêng):**

```bash
sudo mkdir -p "/Library/Application Support/TextVN"
sudo tee "/Library/Application Support/TextVN/policy.json" >/dev/null <<'EOF'
{ "policy_version": 1, "locked": { "style_profile": { "enabled": false } } }
EOF
sudo chown -R root:wheel "/Library/Application Support/TextVN"
sudo chmod 755 "/Library/Application Support/TextVN"
sudo chmod 644 "/Library/Application Support/TextVN/policy.json"
```

**Linux (Ansible):**

```yaml
- name: TextVN policy
  ansible.builtin.copy:
    dest: /etc/textvn/policy.json
    owner: root
    group: root
    mode: "0644"
    content: |
      { "policy_version": 1, "locked": { "style_profile": { "enabled": false } } }
```

### Kiểm tra

Chạy trên máy người dùng: `textvn-cli doctor` (Windows) hoặc `textvn doctor` (Linux). Dòng `config` cho
biết chính sách đang áp, ví dụ `hợp lệ · chính sách quản trị: 1 mục khoá (style_profile.enabled)`.

---

## 3. Riêng tư và bảo mật

- TextVN không gửi dữ liệu ra mạng và không ghi lại phím gõ. Không cần mở tường lửa.
- Dữ liệu tự học nằm trong hồ sơ người dùng (`%APPDATA%\TextVN`, `~/Library/Application Support/TextVN`,
  `~/.config/TextVN`). Khoá `style_profile.enabled = false` để không lưu gì.
- Kênh giao tiếp nội bộ giữa bộ gõ và khay chỉ mở cho đúng người dùng đó, không nhận kết nối từ máy khác.
- Trên Windows Server/Remote Desktop, mỗi phiên đăng nhập có kênh riêng; nhiều người dùng cùng lúc không
  ảnh hưởng nhau.
- Kiểm tra tính toàn vẹn tệp tải về: [signing.md](release/signing.md). Bản Windows tải từ GitHub chưa có
  chữ ký Authenticode; bản Microsoft Store do Microsoft ký.

---

# English

## Enterprise deployment

**Install silently.** Windows: `TextVN-setup-<version>-windows-x64-machine.exe /VERYSILENT
/SUPPRESSMSGBOXES /NORESTART` (uninstall: `"%ProgramFiles%\TextVN\unins000.exe" /VERYSILENT`, detection:
`%ProgramFiles%\TextVN\TextVN.exe`). Since 0.2.125 the silent install registers the input method for the
whole PC; TextVN adds itself to each user's keyboard list at their first sign-in, with no admin rights
needed. Package it as an Intune Win32 app or an SCCM Script Installer; there
is no MSI, so with Group Policy use a computer startup script. macOS: `sudo installer -pkg
TextVN-mac-v<version>.pkg -target /` (Jamf, Kandji, Intune for Mac). Linux: install from the distribution
repositories (recommended, updates with the system): PPA `ppa:hunglinhpt/textvn` for Ubuntu 22.04/24.04/26.04,
COPR `hunglinhpt/textvn` for Fedora and RHEL/AlmaLinux/Rocky/Oracle 8–10 (IBus only), OBS
`home:hunglinhpt:textvn` for SLES 15 SP7, openSUSE and Debian 12/13 — commands in the
[user guide](user-guide.md#linux). Without repositories: `sudo ./install.sh --system --install-deps`
from the tarball (Ansible, Puppet, Salt).

**Policy.** Put a `policy.json` at a machine-wide, admin-only location: `%ProgramData%\TextVN\policy.json`
(Windows), `/Library/Application Support/TextVN/policy.json` (macOS), `/etc/textvn/policy.json` (Linux).
`locked` values are enforced and shown greyed out in the Control Panel; `defaults` apply only to users who
have not chosen a value. Keys follow the TextVN [configuration schema](../schemas/config.v1.schema.json).
Since 0.2.110 TextVN writes only the options a user actually changed, so `defaults` cover everything else.
Machines that used TextVN **0.2.109 or earlier** may already have every option saved in `config.json`; there,
`defaults` cannot replace the earlier values. To apply right away, lock the option with `locked`, or delete the
user's `config.json` (it also holds personal shortcuts and dictionary — back it up first).
An invalid file is ignored as a whole (typing keeps working) and `doctor` reports `W_POLICY_INVALID`.
Changes take effect when TextVN and apps restart, usually at the next sign-in.

<p><img src="images/chinh-sach-khoa.png" width="602" alt="Control Panel with a policy locking typing method Telex, emoji suggestions, grammar assistant off and self-learning"></p>

**Protect the folder on Windows.** `ProgramData` lets ordinary users create files, so the deployment script
must reset the folder permissions (the `icacls` line in the PowerShell example above) to keep users from
replacing the policy.

**Verify** with `textvn-cli doctor` / `textvn doctor`: the `config` line lists the locked keys.

**Privacy and security.** No network traffic, no keystroke logging, per-user IPC that refuses remote
clients, one IPC channel per Remote Desktop session. Set `style_profile.enabled` to `false` to keep no
learning data on disk.
