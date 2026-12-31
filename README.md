# TextVN — bộ gõ tiếng Việt cho Windows, macOS và Linux

**Tiếng Việt** · [English](#english)

<p>
<a href="https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB"><img src="docs/images/nut-tai-windows.png" height="60" alt="Tải TextVN cho Windows từ Microsoft Store"></a>
<a href="https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-mac-v0.2.133.pkg"><img src="docs/images/nut-tai-macos.png" height="60" alt="Tải TextVN cho macOS"></a>
<a href="#cai-tren-linux"><img src="docs/images/nut-tai-linux.png" height="60" alt="Tải TextVN cho Linux"></a>
</p>

**Bộ gõ quen thuộc giúp bạn gõ ra dấu. TextVN còn giúp bạn viết đúng và viết nhanh hơn.**

TextVN miễn phí, mã nguồn mở, chạy trên cả Windows, macOS và Linux. Bạn vẫn gõ Telex hoặc VNI như với UniKey, không phải
học lại.

## Vì sao nên đổi sang TextVN?

| Chuyện hay gặp | Với TextVN |
|---|---|
| Gửi email rồi mới thấy sai chính tả | Bạn vừa ngừng gõ, TextVN đã nhắc `bổ xung` → `bổ sung`. Nhấn **Ctrl + Space** (macOS: **Option + Space**) là sửa ngay những lỗi chắc chắn trong câu. |
| Gõ xong cả câu mới biết quên bật tiếng Việt | Bôi đen `tooi ddi hocj`, nhấn **Ctrl + Shift + F9**, được `tôi đi học`. Không phải gõ lại. |
| Mở tài liệu cũ thấy toàn chữ giun dế | Bôi đen `Tiáº¿ng Viá»‡t`, nhấn **Ctrl + Shift + F9**, được `Tiếng Việt`. TextVN tự nhận ra bảng mã, bạn không phải chọn. | <!-- E145-FIXTURE -->
| Ngày nào cũng gõ lại những câu giống nhau | Có sẵn hơn 10.000 câu và cụm từ tiếng Việt, tiếng Anh. Gõ `Kính gửi`, nhấn **Tab**, được `Kính gửi quý khách hàng`. TextVN còn học dần câu bạn hay viết. Tính năng này bật trong Bảng điều khiển. |
| Phải viết số tiền bằng chữ | Gõ `=15000000bc`, nhấn **Tab**, được `Mười lăm triệu đồng chẵn`. |
| Gõ nhanh trong Chrome, Excel thì mất chữ, lặp chữ | TextVN là bộ gõ chuẩn của hệ điều hành, không xoá chữ cũ bằng phím giả rồi gõ lại. |
| Muốn thêm biểu tượng cảm xúc (emoji) như trên điện thoại | Có 1.477 biểu tượng. Gõ `:tim` để chọn ❤️, `:cuoi` để chọn 😄, ngay chỗ đang viết. |
| Viết công thức toán, lý, hoá phải tìm từng ký hiệu | Gõ `\h2so4` ra `H₂SO₄`, `\tichphan` ra `∫`, `\vocuc` ra `∞` (nhấn dấu cách sau tên), ngay trong ứng dụng đang dùng. Tính năng này bật trong Bảng điều khiển. |
| Đổi máy giữa Windows, Mac, Linux hoặc dùng chip mới (ARM, RISC-V) | Chạy gốc trên Windows (Intel, AMD, ARM64 như Snapdragon, NVIDIA), macOS (Apple Silicon, Intel) và Linux (x86_64, ARM64, RISC-V 64-bit) với cùng một bộ tuỳ chọn. |

Mọi thứ chạy ngay trên máy bạn. TextVN không kết nối mạng và không gửi chữ bạn gõ đi đâu.

<p><img src="docs/images/tro-ly-ngu-phap.png" width="720" alt="Bảng Trợ lý báo 2 lỗi: chềt thành chết, lặp từ họp họp"></p>

Bản mới nhất: **[0.2.133](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.133)** · [Có gì mới](#các-bản-gần-đây) ·
[Hướng dẫn sử dụng](docs/user-guide.md) · [Khắc phục sự cố](docs/TROUBLESHOOTING.md) ·
[Hỏi đáp](https://github.com/hunglinhpt/TextVN/discussions)

---

## Cài đặt

Chọn hệ điều hành của bạn: [Windows](#cai-tren-windows) · [macOS](#cai-tren-macos) · [Linux](#cai-tren-linux)

<a id="cai-tren-windows"></a>

### Cài trên Windows

Dùng được trên Windows 10 và Windows 11.

| Máy của bạn | Nên tải |
|---|---|
| Máy cá nhân | **[Microsoft Store](https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB)** (tự cập nhật), hoặc [bộ cài .exe](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-setup-0.2.133-windows-x64.exe) |
| Máy công ty, bạn không có quyền quản trị | [Bộ cài .exe](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-setup-0.2.133-windows-x64.exe) |
| Máy nhiều người dùng, hoặc IT cài cho cả công ty | [Bộ cài cho cả máy](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-setup-0.2.133-windows-x64-machine.exe) (cần quyền quản trị) |
| Muốn dùng thử, không cài | [Bản giải nén .zip](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-portable-0.2.133-windows-x64-20261231103800.zip): giải nén cả thư mục rồi mở `TextVN.exe` |
| Máy chip ARM (Snapdragon, NVIDIA, Copilot+ PC) | [Bộ cài ARM64](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-setup-0.2.133-windows-arm64.exe) hoặc [bản giải nén ARM64](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-portable-0.2.133-windows-arm64-20261231104010.zip) |

Cài xong, mở TextVN một lần, nhấn `Win + Space` rồi chọn **TextVN**.

> [!NOTE]
> Tệp tải từ GitHub chưa có chữ ký số của Microsoft, nên Windows SmartScreen có thể hiện cảnh báo. Bấm
> **More info** → **Run anyway** để tiếp tục. Bản trên Microsoft Store không gặp cảnh báo này.

<a id="cai-tren-macos"></a>

### Cài trên macOS

Dùng được từ macOS 13 (Ventura), cả máy chip Apple lẫn Intel. Chọn một trong hai cách:

- **Bộ cài:** tải [TextVN-mac-v0.2.133.pkg](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-mac-v0.2.133.pkg) rồi mở.
- **Homebrew** (dễ cập nhật về sau): `brew install --cask hunglinhpt/tap/textvn`

Sau đó bật bộ gõ, chỉ cần làm một lần:

1. Mở ứng dụng **TextVN**.
2. Vào **System Settings → Keyboard → Input Sources → Edit… → + → Vietnamese → TextVN**.

> [!NOTE]
> Bản macOS chưa được Apple xác nhận (notarize), nên lần mở đầu tiên macOS sẽ chặn. Vào **System Settings →
> Privacy & Security**, kéo xuống dưới và bấm **Open Anyway**.

<a id="cai-tren-linux"></a>

### Cài trên Linux

Mở Terminal và chạy lệnh ứng với bản Linux của bạn. TextVN sẽ được cập nhật cùng hệ thống.

**Ubuntu 22.04 trở lên, Linux Mint, Pop!_OS, Zorin OS**

```bash
sudo add-apt-repository -y ppa:hunglinhpt/textvn
sudo apt update
sudo apt install -y textvn
```

**Fedora, RHEL, AlmaLinux, Rocky Linux, Oracle Linux 8–10**

```bash
sudo dnf install -y 'dnf-command(copr)'
sudo dnf copr enable -y hunglinhpt/textvn
sudo dnf install -y textvn
```

**Debian 12/13, openSUSE, SLES 15 SP7:** xem [lệnh cho từng bản](docs/user-guide.md#linux).

**Máy RISC-V 64-bit** (Ubuntu, Debian, openSUSE…): kho PPA, COPR và OBS hiện dựng gói cho `x86_64` và `aarch64`; trên máy RISC-V, bạn tải gói `linux-riscv64.tar.gz` ở bảng dưới rồi chạy `./install.sh`.

**Arch, Manjaro và các bản khác:** tải gói nén, giải nén rồi chạy `./install.sh`. Lệnh `uname -m` cho biết máy
bạn thuộc loại nào:

| `uname -m` in ra | Tải gói |
|---|---|
| `x86_64` (máy Intel, AMD) | [linux-x86_64.tar.gz](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-0.2.133-linux-x86_64.tar.gz) |
| `aarch64` (NVIDIA Jetson/DGX Spark, Raspberry Pi 4/5, máy chủ ARM) | [linux-aarch64.tar.gz](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-0.2.133-linux-aarch64.tar.gz) |
| `riscv64` (máy và bo mạch RISC-V 64-bit) | [linux-riscv64.tar.gz](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-0.2.133-linux-riscv64.tar.gz) (mới thử trên máy giả lập) |

Cài xong, đăng xuất rồi đăng nhập lại. Nhấn `Super + Space` và chọn **Vietnamese (TextVN)**. Trên KDE, thêm TextVN
trong `fcitx5-configtool`.

Cần cách gỡ, cách cập nhật hoặc cách cài khác? Xem [Hướng dẫn sử dụng](docs/user-guide.md#1-cài-đặt).

---

## Bắt đầu gõ

1. **Gõ thử** `Tieengs Vieetj` → `Tiếng Việt`. Kiểu gõ mặc định là Telex.
2. **Bật hoặc tắt tiếng Việt:** nhấn rồi nhả **Ctrl + Shift**, giống UniKey. Biểu tượng hiện **V** là đang gõ
   tiếng Việt, **E** là đang gõ tiếng Anh.
3. **Đổi kiểu gõ và tuỳ chọn** trong Bảng điều khiển:
   - Windows: nhấn đúp biểu tượng TextVN ở góc phải thanh tác vụ (nhấn một lần là bật/tắt tiếng Việt).
   - macOS: bấm biểu tượng TextVN trên thanh menu → **Cài đặt...**
   - Linux: mở **TextVN** trong danh sách ứng dụng, hoặc chạy `textvn-settings`.

<p><img src="docs/images/bang-dieu-khien.png" width="602" alt="Bảng điều khiển TextVN trên Windows"></p>

---

## TextVN làm được gì

### Gõ tiếng Việt theo cách bạn quen

Có Telex, VNI, VIQR và Telex đơn giản. Bạn bỏ dấu ngay sau nguyên âm hay ở cuối từ đều được: `tieesng` và
`tieengs` cùng ra `tiếng`. Gõ lại phím dấu để bỏ dấu: `coss` → `cos`. Chọn được kiểu đặt dấu `hòa` (mặc định) hoặc
`hoà`.

Cần làm việc với tài liệu cũ? TextVN gõ được cả bảng mã TCVN3 (ABC) và VNI Windows.

### Viết lẫn tiếng Anh

Gõ `report`, `email`, `customer` rồi dấu cách, chữ vẫn giữ nguyên. Bạn không phải tắt tiếng Việt.

Một số từ tiếng Anh trùng cách gõ với tiếng Việt, như `list` (thành `lít`) hay `cow` (thành `cơ`). Thêm những từ
này vào **Từ điển EN** là TextVN luôn giữ nguyên. Đang gõ dở mà muốn lấy lại đúng các phím đã bấm thì nhấn **Esc**.

### Nhắc lỗi chính tả và ngữ pháp

Bạn dừng tay khoảng một giây, TextVN kiểm tra câu vừa viết và hiện gợi ý sửa ngay cạnh con trỏ: `chềt` → `chết`,
`bổ xung` → `bổ sung`, từ bị lặp, quên viết hoa đầu câu, ngày không có thật như `31/02`. Trợ lý hiểu cả tiếng Việt
lẫn tiếng Anh.

- Nhấn **Ctrl + Space** (macOS: **Option + Space**) để sửa hết lỗi trong câu.
- Bôi đen một đoạn dài rồi nhấn **Ctrl + Shift + F7** để soát cả đoạn.
- Mặc định Trợ lý chỉ gợi ý, không tự sửa. Bạn đổi hoặc tắt ở mục **Trợ lý ngữ pháp** trong Bảng điều khiển.

### Gợi ý cụm từ bằng phím Tab

Gõ `Kính gửi`, nhấn **Tab**, được `Kính gửi quý khách hàng`. Phần gợi ý hiện mờ sau con trỏ nên bạn biết trước Tab
sẽ chèn gì. TextVN học dần những cụm bạn hay viết, và chỉ lưu trên máy bạn.

<p><img src="docs/images/goi-y-chu-mo.png" width="733" alt="Gõ phát, chữ mờ triển hiện sau con trỏ; nhấn Tab để nhận"></p>

**Lời văn cho từng công việc.** TextVN có sẵn hơn 10.000 câu và cụm từ, gồm lời văn của nhiều nghề:

| Công việc | Bạn gõ rồi nhấn Tab | Kết quả |
|---|---|---|
| Kế toán | `Hóa đơn` | `Hóa đơn điện tử` |
| Nhân sự | `Nghỉ phép` | `Nghỉ phép từ ngày` |
| Bán hàng | `Đơn hàng` | `Đơn hàng sẽ được giao` |
| Chăm sóc khách hàng | `Quý khách vui lòng` | `Quý khách vui lòng chờ trong ít phút` |
| Giáo viên | `Bài tập` | `Bài tập về nhà` |
| Email tiếng Anh | `looking forward to` | `looking forward to hearing from you` |

Tính năng này mặc định tắt để phím Tab hoạt động như cũ. Bật ở Bảng điều khiển → **Gợi ý hoàn tất từ (Tab /
Ctrl+Space)**.

### Biểu tượng cảm xúc (emoji)

Bạn muốn thêm 😄 ❤️ 🎉 vào tin nhắn như trên điện thoại? Có hai cách:

- **Gõ dấu hai chấm rồi gõ tên:** gõ `:cuoi` để tìm mặt cười, `:tim` để tìm trái tim. Danh sách hiện ngay dưới con trỏ để
  bạn chọn.
- **Mở bảng biểu tượng:** nhấn **Ctrl + Alt + E** (macOS: **Control + Option + E**), rồi chọn trong 1.477 biểu tượng.

Bạn tìm được bằng tiếng Việt có dấu, không dấu hoặc tiếng Anh.

<p><img src="docs/images/emoji-khi-go.png" width="733" alt="Gõ :pa hiện danh sách emoji, 🎉 :party: đứng đầu"> <img src="docs/images/bang-emoji.png" width="410" alt="Bảng Emoji mở bằng Ctrl+Alt+E"></p>

### Gõ tắt và tiện ích văn phòng

Đặt `hd = hợp đồng` trong **Gõ tắt & Từ điển...**, sau đó gõ `hd` rồi nhấn **Tab**. Gõ `Hd` ra `Hợp đồng`, gõ `HD` ra
`HỢP ĐỒNG`.

<p><img src="docs/images/go-tat.png" width="602" alt="Cửa sổ Gõ tắt & Từ điển, thẻ Gõ tắt"></p>

| Bạn làm | Kết quả |
|---|---|
| Gõ `=15450000d` rồi Tab | `15.450.000 đồng` |
| Gõ `=15000000bc` rồi Tab | `Mười lăm triệu đồng chẵn` |
| Bôi đen `tooi ddi hocj`, nhấn **Ctrl + Shift + F9** | `tôi đi học` |
| Bôi đen chữ lỗi font `Tiáº¿ng Viá»‡t`, nhấn **Ctrl + Shift + F9** | `Tiếng Việt` | <!-- E145-FIXTURE -->

### Ký hiệu toán, lý, hoá

Bật **Math & Science** trong Bảng điều khiển (mặc định tắt). Sau đó gõ `` `a `` ra `α`, `\h2so4` rồi dấu cách ra
`H₂SO₄`, `=0.1+0.2=` ra `0.3`. Xem [hướng dẫn Math & Science](docs/MATH_SCIENCE_GUIDE.md).

---

## Phím tắt hay dùng

| Phím | Tác dụng |
|---|---|
| **Ctrl + Shift** (nhấn rồi nhả) | Bật/tắt tiếng Việt |
| **Esc** khi đang gõ dở một từ | Lấy lại đúng các phím đã gõ |
| **Tab** | Nhận gợi ý, bung gõ tắt |
| **Ctrl + Space** (macOS: **Option + Space**) | Sửa hết lỗi trong câu; câu đã đúng thì gợi ý từ tiếp theo (khi đã bật gợi ý) |
| **Ctrl + Z** (macOS: **⌘ + Z**) trong 5 giây | Hoàn tác lần Trợ lý vừa sửa |
| **Ctrl + Shift + F7** | Soát chính tả vùng bôi đen |
| **Ctrl + Shift + F9** | Sửa chữ lỗi font hoặc chữ gõ nhầm chế độ trong vùng bôi đen |
| **Ctrl + Alt + E** (macOS: **Control + Option + E**) | Mở bảng biểu tượng cảm xúc (Bảng Emoji) |

Danh sách đầy đủ có trong [Hướng dẫn sử dụng](docs/user-guide.md).

---

## Khác gì UniKey, EVKey, OpenKey?

Nếu bạn chỉ cần gõ ra dấu, các bộ gõ trên vẫn đủ dùng. TextVN dành cho người muốn viết đúng và nhanh hơn. Cách gõ Telex,
VNI và gõ tắt đều quen thuộc. Khác biệt chính:

| | TextVN | UniKey, EVKey, OpenKey trên Windows |
|---|---|---|
| Soát lỗi | Xem cả câu, tiếng Việt lẫn tiếng Anh, và đưa ra cách sửa | UniKey kiểm tra từng từ có đúng vần không; OpenKey có mục bật kiểm tra chính tả, ngữ pháp |
| Sửa chữ giun dế, chuyển bảng mã | Bôi đen rồi nhấn một phím tắt, tự nhận ra bảng mã, sửa ngay tại chỗ | UniKey, OpenKey có công cụ chuyển mã riêng; với UniKey bạn chọn bảng mã nguồn và đích |
| Cứu câu gõ khi quên bật tiếng Việt | Có, cùng phím tắt trên | Không thấy giới thiệu |
| Gõ tắt | Có | Có |
| Gợi ý câu, cụm từ có sẵn | Hơn 10.000 câu và cụm từ Việt, Anh | Không thấy giới thiệu |
| Biểu tượng cảm xúc (emoji) | 1.477 biểu tượng, tìm bằng tiếng Việt | Không thấy giới thiệu |
| Công thức toán, lý, hoá | Có | Không thấy giới thiệu |
| Cách nhận phím | Là bộ gõ chuẩn của hệ điều hành, chọn bằng `Win + Space` | Theo dõi bàn phím toàn hệ thống, xoá chữ cũ bằng phím Backspace giả rồi gõ lại |
| Khi gõ nhanh trong Chrome, Excel | Không có phím Backspace giả chen vào văn bản | Đôi khi mất chữ hoặc lặp chữ |
| Hệ điều hành và chip | Chạy gốc trên Windows (x64, ARM64), macOS (Apple Silicon, Intel) và Linux (x86_64, ARM64, RISC-V 64-bit), cùng một bộ tuỳ chọn | Chủ yếu Windows; EVKey và OpenKey có bản macOS |

Cột bên phải dựa trên tài liệu giới thiệu công khai của từng bộ gõ, xem ngày 27/12/2026. Riêng EVKey, tác giả đã
[báo ngừng phát triển](https://phongvu.vn/cong-nghe/bo-go-tieng-viet-evkey-ngung-phat-trien/) từ tháng 3/2025.

Có một ngoại lệ. Trên máy Windows mà bạn không có quyền quản trị, Windows không cho dùng bộ gõ chuẩn. Khi đó bản
x64 tải từ GitHub tự chuyển sang **chế độ tương thích**, nhận phím theo cách giống UniKey để bạn vẫn gõ được.

---

## Câu hỏi thường gặp

**TextVN có thu thập những gì tôi gõ không?** Không. TextVN không kết nối mạng, không ghi lại phím bạn bấm và bỏ qua ô mật
khẩu. Để gợi ý hợp với bạn hơn, TextVN nhớ những từ bạn hay dùng, chỉ trên máy bạn. Bạn tắt được tính năng này hoặc bấm
**Xóa dữ liệu đã học**. Đọc thêm
[chính sách riêng tư](PRIVACY_POLICY.txt).

**Cài xong mà không gõ được dấu?** Xem biểu tượng TextVN có đang là **V** không, và bạn đã chọn TextVN bằng
`Win + Space` (Windows) hay trong Input Sources (macOS) chưa. Thoát UniKey hoặc bộ gõ khác nếu đang chạy. Vẫn chưa
được thì mở Bảng điều khiển → **Hướng dẫn** → **Chẩn đoán & xuất log**, hoặc xem
[Khắc phục sự cố](docs/TROUBLESHOOTING.md).

**Làm sao cập nhật?** Bản Microsoft Store và bản cài từ kho gói Linux cập nhật cùng hệ thống. Homebrew:
`brew upgrade --cask textvn`. Các bản khác: tải bản mới và cài đè, tuỳ chọn của bạn được giữ nguyên.

**Dùng được cho cả công ty không?** Được. IT có thể cài hàng loạt và khoá một số tuỳ chọn bằng một tệp chính sách.
Xem [Triển khai cho doanh nghiệp](docs/enterprise-deployment.md).

<p><img src="docs/images/chinh-sach-khoa.png" width="602" alt="Bảng điều khiển khi công ty khoá Kiểu gõ, Gợi ý emoji, Trợ lý và Tự học"></p>

**Báo lỗi ở đâu?** Tại [trang báo lỗi](https://github.com/hunglinhpt/TextVN/issues). Xin ghi phím đã gõ, chữ hiện ra,
chữ bạn mong muốn, tên ứng dụng và hệ điều hành.

---

## Hệ điều hành hỗ trợ

| Hệ điều hành | Phiên bản | Cần biết |
|---|---|---|
| **Windows** x64 | Windows 10, Windows 11 | Tệp trên GitHub chưa có chữ ký của Microsoft |
| **Windows** ARM64 | Windows 11 (Snapdragon, NVIDIA, Copilot+ PC) | Không có chế độ tương thích; máy không có quyền quản trị cần IT cài |
| **macOS** | 13 trở lên, chip Apple và Intel | Chưa được Apple xác nhận, lần mở đầu cần bấm **Open Anyway** |
| **Linux** x86_64, aarch64 | Ubuntu 22.04+, Debian 12+, Fedora, RHEL 8+, SLES 15, openSUSE, Arch | Dùng IBus hoặc Fcitx5, trên X11 và Wayland. Kho gói cho RHEL chỉ có IBus |
| **Linux** RISC-V 64-bit | Ubuntu 22.04+, Debian 13, openSUSE Tumbleweed | Cài bằng gói nén `linux-riscv64.tar.gz`; chưa thử trên bo mạch thật |

TextVN đang ở giai đoạn phát hành thử (0.x). Mọi tệp tải về đều có chữ ký GPG để bạn
[tự kiểm tra](docs/user-guide.md#14-kiểm-tra-tệp-tải-về). Kết quả đo chất lượng từng bản: [Chất lượng](docs/quality.md).

---

## Các bản gần đây

| Phiên bản | Có gì mới |
|---|---|
| [0.2.133](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.133) | Đợt tổng rà soát và gia cố độ ổn định trên Windows, Linux và macOS: tăng bảo vệ chống sập ứng dụng ở toàn bộ điểm tiếp nhận phím/cửa sổ nổi trên Windows, sửa lỗi bộ gõ Linux Wayland không tự chuyển sang gõ nguyên văn ở ô mật khẩu hoặc mã PIN, và siết chặt các cổng kiểm tra chất lượng phát hành. |
| [0.2.132](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.132) | Windows và Linux (IBus): sửa triệt để lỗi gõ tiếp ngay sau khi nhấn `Enter` ở ô chat tự bỏ rồi trả con trỏ lúc trình duyệt đang chậm — chữ đầu tin sau được giữ nguyên dấu tiếng Việt (ví dụ gõ `Đi học` không còn ra `ddi Học` trên Windows hay `Ddi học` trên Firefox Linux IBus). macOS không đổi so với 0.2.131. |
| [0.2.131](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.131) | Linux: khi Firefox đang chậm đúng lúc nhấn `Enter` trong ô chat tự bỏ rồi trả con trỏ, chữ đầu tin sau không còn bị chốt sớm (ví dụ gõ `Đi học` không còn ra `Ddi học`). Áp dụng cho cả IBus và Fcitx5. Windows và macOS không đổi so với 0.2.130. |
| [0.2.130](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.130) | Hoàn thiện Toán & Khoa học trên cả 3 hệ điều hành (Bảng ký hiệu nhanh `Ctrl + Alt + Space`, Dán công thức thông minh `Ctrl + Alt + V`, phím tắt `Ctrl + Shift + M` / `Ctrl + Alt + M`). Windows: sửa hàng phím số dưới `vi-VN`, `=15000000bc` + `Tab`, `Ctrl + Shift + F9` sửa chữ lỗi font trên Notepad/Edge/Chrome, không vô tình đổi Việt/Anh khi nhấn `Ctrl + Shift + <phím>` ngoài ô nhập, và giữ đúng thứ tự chữ sau `Enter` lúc trình duyệt chậm. Linux Fcitx5 giữ chữ vừa gõ khi đổi bộ gõ sau `Enter`. |
| [0.2.129](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.129) | Gõ tiếng Anh lẫn tiếng Việt đỡ sai hơn: `microsoft store` hiện đúng ngay lúc đang gõ, xoá lùi rồi gõ lại vẫn đúng. Chữ mờ gợi ý trên Windows không còn chớp liên tục. Tính năng tự học không còn làm sai dấu từ đang gõ dở. Trợ lý nhận ra tên riêng viết thường và viết hoa. Áp dụng cho Windows, macOS và Linux. |
| [Các bản cũ hơn](CHANGELOG.md) | Xem toàn bộ thay đổi |

---

## Đóng góp và giấy phép

- Muốn góp mã nguồn hoặc tự dựng TextVN: [Hướng dẫn phát triển](docs/developer-guide.md) ·
  [Cách đóng góp](CONTRIBUTING.md) · [Báo lỗ hổng bảo mật](SECURITY.md).
- **Giấy phép**: [GPL-3.0-or-later](LICENSE), (C) 2026 **Bui Hung Linh - LinhBH.CoM**. Sản phẩm dùng mã TextVN, toàn bộ
  hay một phần, phải giữ dòng ghi công **"Based on TextVN by Bui Hung Linh — https://github.com/hunglinhpt/TextVN"**
  trong phần giới thiệu và tài liệu ([NOTICE](NOTICE)), ghi rõ là bản đã sửa đổi, và không dùng tên hay logo TextVN làm
  thương hiệu riêng (điều khoản bổ sung theo Mục 7 của GPL v3, xem [LICENSE](LICENSE)). Thành phần bên thứ ba giữ giấy
  phép riêng (`LICENSES/`).

[![CI Windows](https://img.shields.io/github/actions/workflow/status/hunglinhpt/TextVN/ci-windows.yml?branch=main&label=Windows)](https://github.com/hunglinhpt/TextVN/actions/workflows/ci-windows.yml?query=branch%3Amain)
[![CI macOS](https://img.shields.io/github/actions/workflow/status/hunglinhpt/TextVN/ci-macos.yml?branch=main&label=macOS)](https://github.com/hunglinhpt/TextVN/actions/workflows/ci-macos.yml?query=branch%3Amain)
[![CI Linux](https://img.shields.io/github/actions/workflow/status/hunglinhpt/TextVN/ci-linux.yml?branch=main&label=Linux)](https://github.com/hunglinhpt/TextVN/actions/workflows/ci-linux.yml?query=branch%3Amain)
[![Giấy phép: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)

---

# English

<p>
<a href="https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB"><img src="docs/images/nut-tai-windows.png" height="60" alt="Download TextVN for Windows from the Microsoft Store"></a>
<a href="https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-mac-v0.2.133.pkg"><img src="docs/images/nut-tai-macos.png" height="60" alt="Download TextVN for macOS"></a>
<a href="#install-on-linux"><img src="docs/images/nut-tai-linux.png" height="60" alt="Download TextVN for Linux"></a>
</p>

**Other input methods give you the accents. TextVN also helps you write correctly and faster.**

TextVN is free and open source, and runs on Windows, macOS and Linux. You keep typing Telex or VNI as you do in UniKey, with
nothing to relearn.

## Why switch to TextVN?

| Sounds familiar? | With TextVN |
|---|---|
| You spot the typo after sending the email | As soon as you pause, TextVN points out `bổ xung` → `bổ sung`. Press **Ctrl + Space** (macOS: **Option + Space**) to fix the clear-cut mistakes in the sentence at once. |
| You typed a whole sentence with Vietnamese turned off | Select `tooi ddi hocj`, press **Ctrl + Shift + F9** and get `tôi đi học`. No retyping. |
| An old document opens as gibberish | Select `Tiáº¿ng Viá»‡t`, press **Ctrl + Shift + F9** and get `Tiếng Việt`. TextVN works out the encoding for you. | <!-- E145-FIXTURE -->
| You type the same sentences every day | TextVN comes with more than 10,000 sentences and phrases in Vietnamese and English. Type `Kính gửi`, press **Tab** and get `Kính gửi quý khách hàng`. It also gradually learns the sentences you use. Turn this feature on in the Control Panel. |
| You have to write an amount in words | Type `=15000000bc`, press **Tab** and get `Mười lăm triệu đồng chẵn`. |
| Letters get lost or doubled when you type fast in Chrome or Excel | TextVN is a standard input method of the operating system. It does not erase letters with fake keys and type them again. |
| You want emoji, as on your phone | There are 1,477 of them. Type `:tim` to pick ❤️ or `:cuoi` to pick 😄, right where you are writing. |
| You have to hunt for every symbol in a math, physics or chemistry formula | Type `\h2so4` for `H₂SO₄`, `\tichphan` (integral) for `∫` or `\vocuc` (infinity) for `∞`, then press Space, right in the app you are using. Turn this feature on in the Control Panel. |
| You switch between Windows, Mac and Linux, or use a newer chip (ARM, RISC-V) | Runs natively on Windows (Intel, AMD, ARM64 such as Snapdragon and NVIDIA), macOS (Apple Silicon, Intel) and Linux (x86_64, ARM64 and 64-bit RISC-V) with the same options. |

Everything runs on your own computer. TextVN does not connect to the network and never sends what you type anywhere.

<p><img src="docs/images/tro-ly-ngu-phap.png" width="720" alt="The assistant panel flags 2 issues: chềt to chết and the repeated word họp họp"></p>

Latest release: **[0.2.133](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.133)** · [What's new](#recent-releases) ·
[User guide](docs/user-guide.md) (Vietnamese) · [Troubleshooting](docs/TROUBLESHOOTING.md#english) ·
[Questions and answers](https://github.com/hunglinhpt/TextVN/discussions)

---

## Install

Pick your operating system: [Windows](#install-on-windows) · [macOS](#install-on-macos) · [Linux](#install-on-linux)

### Install on Windows

Works on Windows 10 and Windows 11.

| Your PC | What to download |
|---|---|
| Your own PC | **[Microsoft Store](https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB)** (updates itself), or the [.exe installer](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-setup-0.2.133-windows-x64.exe) |
| A company PC where you have no administrator rights | [.exe installer](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-setup-0.2.133-windows-x64.exe) |
| A PC with several users, or IT installing for the company | [Installer for the whole PC](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-setup-0.2.133-windows-x64-machine.exe) (needs administrator rights) |
| Just trying it, no installation | [Portable .zip](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-portable-0.2.133-windows-x64-20261231103800.zip): unzip the whole folder and open `TextVN.exe` |
| A PC with an ARM chip (Snapdragon, NVIDIA, Copilot+ PC) | [ARM64 installer](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-setup-0.2.133-windows-arm64.exe) or [ARM64 portable .zip](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-portable-0.2.133-windows-arm64-20261231104010.zip) |

After installing, open TextVN once, press `Win + Space` and pick **TextVN**.

> [!NOTE]
> Files downloaded from GitHub do not carry a Microsoft-recognised signature yet, so Windows SmartScreen may show a
> warning. Click **More info** → **Run anyway** to continue. The Microsoft Store version does not show this warning.

### Install on macOS

Works on macOS 13 (Ventura) or later, on both Apple and Intel chips. Choose one of two ways:

- **Installer:** download [TextVN-mac-v0.2.133.pkg](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-mac-v0.2.133.pkg) and open it.
- **Homebrew** (easier to update later): `brew install --cask hunglinhpt/tap/textvn`

Then enable the input method. You only do this once:

1. Open the **TextVN** app.
2. Go to **System Settings → Keyboard → Input Sources → Edit… → + → Vietnamese → TextVN**.

> [!NOTE]
> The macOS build is not notarized by Apple yet, so macOS blocks it the first time. Go to **System Settings →
> Privacy & Security**, scroll down and click **Open Anyway**.

### Install on Linux

Open a terminal and run the commands for your distribution. TextVN then updates together with your system.

**Ubuntu 22.04 or later, Linux Mint, Pop!_OS, Zorin OS**

```bash
sudo add-apt-repository -y ppa:hunglinhpt/textvn
sudo apt update
sudo apt install -y textvn
```

**Fedora, RHEL, AlmaLinux, Rocky Linux, Oracle Linux 8–10**

```bash
sudo dnf install -y 'dnf-command(copr)'
sudo dnf copr enable -y hunglinhpt/textvn
sudo dnf install -y textvn
```

**Debian 12/13, openSUSE, SLES 15 SP7:** see the [commands for each one](docs/user-guide.md#linux).

**64-bit RISC-V machines** (Ubuntu, Debian, openSUSE…): the PPA, COPR and OBS repositories currently build `x86_64` and `aarch64`; on RISC-V, download `linux-riscv64.tar.gz` from the table below and run `./install.sh`.

**Arch, Manjaro and others:** download the archive, unpack it and run `./install.sh`. The command `uname -m` tells you
which one your computer needs:

| `uname -m` prints | Download |
|---|---|
| `x86_64` (Intel, AMD) | [linux-x86_64.tar.gz](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-0.2.133-linux-x86_64.tar.gz) |
| `aarch64` (NVIDIA Jetson/DGX Spark, Raspberry Pi 4/5, ARM servers) | [linux-aarch64.tar.gz](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-0.2.133-linux-aarch64.tar.gz) |
| `riscv64` (64-bit RISC-V boards and machines) | [linux-riscv64.tar.gz](https://github.com/hunglinhpt/TextVN/releases/download/v0.2.133/TextVN-0.2.133-linux-riscv64.tar.gz) (only tested on an emulated machine) |

After installing, log out and back in. Press `Super + Space` and pick **Vietnamese (TextVN)**. On KDE, add TextVN in
`fcitx5-configtool`.

Need to uninstall, update or install another way? See the [user guide](docs/user-guide.md#1-cài-đặt).

---

## Start typing

1. **Try it:** `Tieengs Vieetj` → `Tiếng Việt`. Telex is the default typing method.
2. **Turn Vietnamese on or off:** press and release **Ctrl + Shift**, as in UniKey. The icon shows **V** when you are
   typing Vietnamese and **E** when you are typing English.
3. **Change the typing method and options** in the Control Panel:
   - Windows: double-click the TextVN icon at the right end of the taskbar (a single click turns Vietnamese on or off).
   - macOS: click the TextVN icon in the menu bar → **Cài đặt...** (Settings)
   - Linux: open **TextVN** from your app list, or run `textvn-settings`.

The interface is in Vietnamese; this page gives the English meaning in parentheses.

<p><img src="docs/images/bang-dieu-khien.png" width="602" alt="TextVN Control Panel on Windows"></p>

---

## What TextVN can do

### Type Vietnamese the way you are used to

Telex, VNI, VIQR and Simple Telex are included. Add the tone mark right after the vowel or at the end of the word:
`tieesng` and `tieengs` both give `tiếng`. Repeat the mark key to remove it: `coss` → `cos`. You can choose `hòa`
(default) or `hoà` tone placement.

Working with older documents? TextVN can also type in the TCVN3 (ABC) and VNI Windows encodings.

### Mix in English

Type `report`, `email` or `customer` and a space, and the word stays as it is. There is no need to turn Vietnamese off.

A few English words are typed the same way as Vietnamese ones, such as `list` (becomes `lít`) or `cow` (becomes `cơ`).
Add them to **Từ điển EN** (English dictionary) and TextVN always leaves them alone. In the middle of a word, press
**Esc** to get back exactly the keys you typed.

### Spelling and grammar hints

Pause for about a second and TextVN checks the sentence you just wrote, then shows fixes right next to the cursor:
`chềt` → `chết`, `bổ xung` → `bổ sung`, repeated words, a missing capital letter, impossible dates such as `31/02`. The
assistant understands both Vietnamese and English.

- Press **Ctrl + Space** (macOS: **Option + Space**) to fix every mistake in the sentence.
- Select a longer passage and press **Ctrl + Shift + F7** to check all of it.
- By default the assistant only suggests and never changes text by itself. Change this or turn it off under **Trợ lý
  ngữ pháp** (Grammar assistant) in the Control Panel.

### Phrase suggestions with Tab

Type `Kính gửi`, press **Tab**, and get `Kính gửi quý khách hàng`. The suggestion is shown faintly after the cursor, so
you know what Tab will insert. TextVN gradually learns the phrases you write often, and keeps them on your computer only.

<p><img src="docs/images/goi-y-chu-mo.png" width="733" alt="Typing phát shows a faded triển after the cursor; Tab accepts it"></p>

**Wording for your job.** TextVN comes with more than 10,000 sentences and phrases, including the wording of many jobs:

| Job | Type, then press Tab | Result |
|---|---|---|
| Accounting | `Hóa đơn` (invoice) | `Hóa đơn điện tử` |
| Human resources | `Nghỉ phép` (leave) | `Nghỉ phép từ ngày` |
| Sales | `Đơn hàng` (order) | `Đơn hàng sẽ được giao` |
| Customer support | `Quý khách vui lòng` (please) | `Quý khách vui lòng chờ trong ít phút` |
| Teaching | `Bài tập` (exercise) | `Bài tập về nhà` |
| English email | `looking forward to` | `looking forward to hearing from you` |

This is off by default so that Tab keeps working as before. Turn it on in the Control Panel → **Gợi ý hoàn tất từ (Tab /
Ctrl+Space)** (Word suggestions).

### Emoji

Want to add 😄 ❤️ 🎉 to your messages, as you do on your phone? There are two ways:

- **Type a colon and a name:** type `:cuoi` (smile) to find smiling faces or `:tim` (heart) to find hearts. The list appears
  right under the cursor for you to pick from.
- **Open the emoji panel:** press **Ctrl + Alt + E** (macOS: **Control + Option + E**), then pick from 1,477 emoji.

You can search in Vietnamese, with or without accents, or in English.

<p><img src="docs/images/emoji-khi-go.png" width="733" alt="Typing :pa opens the emoji list with 🎉 :party: first"> <img src="docs/images/bang-emoji.png" width="410" alt="The Emoji panel opened with Ctrl+Alt+E"></p>

### Text shortcuts and office helpers

Add `hd = hợp đồng` in **Gõ tắt & Từ điển...** (Shortcuts & Dictionary), then type `hd` and press **Tab**. Typing `Hd`
gives `Hợp đồng`, and `HD` gives `HỢP ĐỒNG`.

<p><img src="docs/images/go-tat.png" width="602" alt="The Gõ tắt & Từ điển (Shortcuts & Dictionary) window, Shortcuts tab"></p>

| What you do | Result |
|---|---|
| Type `=15450000d`, then Tab | `15.450.000 đồng` |
| Type `=15000000bc`, then Tab | `Mười lăm triệu đồng chẵn` (the amount in words) |
| Select `tooi ddi hocj`, press **Ctrl + Shift + F9** | `tôi đi học` |
| Select garbled text `Tiáº¿ng Viá»‡t`, press **Ctrl + Shift + F9** | `Tiếng Việt` | <!-- E145-FIXTURE -->

### Math, physics and chemistry symbols

Turn on **Math & Science** in the Control Panel (off by default). Then `` `a `` gives `α`, `\h2so4` and a space gives
`H₂SO₄`, and `=0.1+0.2=` gives `0.3`. See the [Math & Science guide](docs/MATH_SCIENCE_GUIDE.md#english).

---

## Everyday shortcuts

| Keys | What they do |
|---|---|
| **Ctrl + Shift** (press and release) | Turn Vietnamese on or off |
| **Esc** in the middle of a word | Get back exactly the keys you typed |
| **Tab** | Accept a suggestion, expand a text shortcut |
| **Ctrl + Space** (macOS: **Option + Space**) | Fix every mistake in the sentence; if it is correct, suggest the next words (when suggestions are on) |
| **Ctrl + Z** (macOS: **⌘ + Z**) within 5 seconds | Undo the assistant's last fix |
| **Ctrl + Shift + F7** | Check the spelling of the selected text |
| **Ctrl + Shift + F9** | Repair selected text that is garbled or was typed in the wrong mode |
| **Ctrl + Alt + E** (macOS: **Control + Option + E**) | Open the Emoji panel |

The full list is in the [user guide](docs/user-guide.md).

---

## How is it different from UniKey, EVKey and OpenKey?

If all you need is accents, those input methods still do the job. TextVN is for people who want to write correctly and faster.
Telex and VNI typing and text shortcuts all work in familiar ways. The main differences:

| | TextVN | UniKey, EVKey, OpenKey on Windows |
|---|---|---|
| Checking | Looks at the whole sentence, in Vietnamese and English, and offers corrections | UniKey checks whether each word is a valid syllable; OpenKey has a switch for spelling and grammar checks |
| Fixing gibberish, converting encodings | Select and press one shortcut; the encoding is detected and the text is fixed in place | UniKey and OpenKey have a separate conversion tool; in UniKey you choose the source and target encodings |
| Rescuing text typed with Vietnamese off | Yes, with the same shortcut | Not mentioned |
| Text shortcuts | Yes | Yes |
| Built-in sentence and phrase suggestions | More than 10,000 in Vietnamese and English | Not mentioned |
| Emoji | 1,477, searchable in Vietnamese | Not mentioned |
| Math, physics and chemistry formulas | Yes | Not mentioned |
| How keys are received | A standard input method of the operating system, picked with `Win + Space` | Watches the keyboard system-wide, erases old letters with fake Backspace keys and types again |
| Typing fast in Chrome or Excel | No fake Backspace keys get into your text | Letters are sometimes lost or doubled |
| Operating systems and chips | Native builds for Windows (x64, ARM64), macOS (Apple Silicon, Intel) and Linux (x86_64, ARM64, 64-bit RISC-V), with the same options | Mostly Windows; EVKey and OpenKey have macOS versions |

The right-hand column is based on the public documentation of each input method, read on 27 December 2026. EVKey's author
[announced the end of its development](https://phongvu.vn/cong-nghe/bo-go-tieng-viet-evkey-ngung-phat-trien/) in March 2025.

There is one exception. On a Windows PC where you have no administrator rights, Windows does not allow a standard input
method. The x64 version from GitHub then switches to **compatibility mode**, which receives keys much like UniKey does,
so you can still type.

---

## Frequently asked questions

**Does TextVN collect what I type?** No. TextVN does not connect to the network, does not log keys and skips password
fields. To make better suggestions, it remembers words you use often, on your computer only. You can turn this off or click
**Xóa dữ liệu đã học** (Erase learned data). Read the [privacy policy](PRIVACY_POLICY.txt).

**I installed it but get no accents?** Check that the TextVN icon shows **V**, and that you picked TextVN with
`Win + Space` (Windows) or in Input Sources (macOS). Quit UniKey or any other Vietnamese input method that is running. If it
still does not work, open the Control Panel → **Hướng dẫn** (Help) → **Chẩn đoán & xuất log** (Diagnose & export log), or see
[Troubleshooting](docs/TROUBLESHOOTING.md#english).

**How do I update?** The Microsoft Store version and Linux repository packages update with your system. Homebrew:
`brew upgrade --cask textvn`. For the others, download the new version and install it over the old one; your options are
kept.

**Can a whole company use it?** Yes. IT can install it on many machines and lock some options with a single policy file.
See [Enterprise deployment](docs/enterprise-deployment.md#english).

<p><img src="docs/images/chinh-sach-khoa.png" width="602" alt="Control Panel when the company locks typing method, emoji suggestions, assistant and self-learning"></p>

**Where do I report a bug?** On the [issues page](https://github.com/hunglinhpt/TextVN/issues). Please include the keys you
typed, what appeared, what you expected, the app name and your operating system.

---

## Supported systems

| Operating system | Versions | Good to know |
|---|---|---|
| **Windows** x64 | Windows 10, Windows 11 | Files on GitHub have no Microsoft-recognised signature yet |
| **Windows** ARM64 | Windows 11 (Snapdragon, NVIDIA, Copilot+ PC) | No compatibility mode; without administrator rights, IT has to install it |
| **macOS** | 13 or later, Apple and Intel chips | Not notarized by Apple yet; click **Open Anyway** the first time |
| **Linux** x86_64, aarch64 | Ubuntu 22.04+, Debian 12+, Fedora, RHEL 8+, SLES 15, openSUSE, Arch | Uses IBus or Fcitx5, on X11 and Wayland. The RHEL repository package has IBus only |
| **Linux** RISC-V 64-bit | Ubuntu 22.04+, Debian 13, openSUSE Tumbleweed | Install from `linux-riscv64.tar.gz`; not tried on a real board yet |

TextVN is still in its trial phase (0.x). Every download has a GPG signature you can
[check yourself](docs/user-guide.md#14-kiểm-tra-tệp-tải-về). Measured results for each release:
[Quality](docs/quality.md#english).

---

## Recent releases

| Version | What's new |
|---|---|
| [0.2.133](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.133) | Project-wide stability and hardening release across Windows, Linux, and macOS: strengthens crash isolation across all Windows keyboard and popup callbacks, fixes Linux Wayland input method failing to switch to pass-through mode in password and PIN fields, and tightens automated release verification. |
| [0.2.132](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.132) | Windows and Linux (IBus): thoroughly fixes typing right after `Enter` in chat boxes that briefly drop and restore focus while a browser is slow — the first word of the next message keeps its Vietnamese accents (`Đi học` no longer turns into `ddi Học` on Windows or `Ddi học` on Firefox Linux IBus). macOS is unchanged from 0.2.131. |
| [0.2.131](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.131) | Linux: when Firefox stalls right on `Enter` in a chat box that blurs and refocuses, the first letter of the next message is no longer committed early (`Đi học` no longer turns into `Ddi học`). Applies to both IBus and Fcitx5. Windows and macOS are unchanged from 0.2.130. |
| [0.2.130](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.130) | Full Math & Science toolkit across all three OSes (Quick Math Symbol Palette `Ctrl + Alt + Space`, Smart Formula Paste `Ctrl + Alt + V`, unified `Ctrl + Shift + M` / `Ctrl + Alt + M`). Windows: fixes number keys under `vi-VN`, `=15000000bc` + `Tab`, `Ctrl + Shift + F9` selection transcoding on Notepad/Edge/Chrome, `Ctrl + Shift + <key>` outside text fields no longer toggling VI/EN, and fast typing after `Enter` in slow browsers. Linux Fcitx5 preserves pending letters when switching input methods after `Enter`. |
| [0.2.129](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.129) | Mixing English into Vietnamese goes wrong less often: `microsoft store` reads correctly while you type it, and still does after Backspace. The grey suggestion text on Windows no longer flickers. Learning new words no longer breaks the word being typed. The Assistant recognises proper names in lower case and capitalises them. Applies to Windows, macOS and Linux. |
| [Older releases](CHANGELOG.md) | See every change |

---

## Contributing and license

- To contribute code or build TextVN yourself: [Developer guide](docs/developer-guide.md) ·
  [How to contribute](CONTRIBUTING.md) · [Report a security issue](SECURITY.md).
- **License**: [GPL-3.0-or-later](LICENSE), (C) 2026 **Bui Hung Linh - LinhBH.CoM**. Products that use TextVN code, in whole
  or in part, must keep the credit line **"Based on TextVN by Bui Hung Linh — https://github.com/hunglinhpt/TextVN"** in
  their about screen and documentation ([NOTICE](NOTICE)), state clearly that they are modified versions, and not use the
  TextVN name or logo as their own brand (additional terms under Section 7 of the GPL v3, see [LICENSE](LICENSE)).
  Third-party components keep their own licenses (`LICENSES/`).
