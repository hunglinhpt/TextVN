# TextVN — bộ gõ tiếng Việt cho Windows, macOS và Linux

Tiếng Việt · English (mục [English](#english) cuối trang)

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](LICENSE)
[![CI Windows](https://img.shields.io/github/actions/workflow/status/hunglinhpt/TextVN/ci-windows.yml?branch=main&label=CI%20Windows)](https://github.com/hunglinhpt/TextVN/actions/workflows/ci-windows.yml?query=branch%3Amain)
[![CI Linux](https://img.shields.io/github/actions/workflow/status/hunglinhpt/TextVN/ci-linux.yml?branch=main&label=CI%20Linux)](https://github.com/hunglinhpt/TextVN/actions/workflows/ci-linux.yml?query=branch%3Amain)
[![CI macOS](https://img.shields.io/github/actions/workflow/status/hunglinhpt/TextVN/ci-macos.yml?branch=main&label=CI%20macOS)](https://github.com/hunglinhpt/TextVN/actions/workflows/ci-macos.yml?query=branch%3Amain)
[![CI engine (3 OS)](https://img.shields.io/github/actions/workflow/status/hunglinhpt/TextVN/ci-shared.yml?branch=main&label=CI%20engine%20%283%20OS%29)](https://github.com/hunglinhpt/TextVN/actions/workflows/ci-shared.yml?query=branch%3Amain)

[![Tải TextVN trên Microsoft Store](https://get.microsoft.com/images/en-us%20dark.svg)](https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB)

TextVN là bộ gõ tiếng Việt mã nguồn mở, miễn phí, chạy trên Windows, macOS và Linux. Bạn gõ Telex
hay VNI như với UniKey. Ngoài ra TextVN còn tự nhận ra khi bạn gõ tiếng Anh, gợi ý cả cụm từ bằng
phím Tab, bắt lỗi chính tả và ngữ pháp ngay khi bạn ngừng tay, và chèn emoji khi bạn gõ dấu `:`.
Mọi thứ chạy trên máy bạn. Không gửi gì lên mạng, không ghi lại chữ bạn gõ.

Bản mới nhất: **[v0.2.125](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.125)** — Windows: lần đầu mở Bảng Emoji hoặc danh sách gợi ý khi gõ `:` trong ứng dụng 32-bit, bảng hiện ngay và ứng dụng không còn đứng hình 0,5 đến 1,7 giây; cài im lặng cho cả máy xong là gõ được TextVN; trong ô chat trên Edge, Chrome, gõ tiếp ngay sau Enter không mất chữ đầu. Cả ba hệ điều hành: bấm chuột sang chỗ khác rồi gõ thì không còn dùng câu cũ.

---

## TextVN khác gì các bộ gõ quen thuộc

**1. Không dùng hook bàn phím.** UniKey, EVKey hay OpenKey trên Windows bắt phím toàn hệ thống rồi
gửi phím Backspace giả để xoá và gõ lại chữ. Cách đó hay gây mất chữ, lặp chữ khi gõ nhanh trên
Chrome, Excel hoặc các ứng dụng Electron, và đôi khi bị phần mềm diệt virus nghi ngờ. TextVN là
bộ gõ đúng nghĩa của hệ điều hành: Text Services Framework trên Windows, Input Method Kit trên macOS,
IBus/Fcitx5 trên Linux. Từ đang gõ nằm trong vùng soạn thảo của ứng dụng cho tới khi bạn gõ dấu
cách, nên không có phím giả nào chen vào văn bản. Ngoại lệ duy nhất: trên Windows, tài khoản không
có quyền quản trị (máy công ty) không dùng được TSF, vì Windows chỉ nạp bộ gõ TSF đăng ký cho cả
máy. Khi đó bản Windows x64 tự chuyển sang chế độ tương thích (hook bàn phím) để bạn vẫn gõ được.
Tìm hiểu thêm: [vì sao TextVN không bị nhận nhầm là mã độc](docs/specs/antivirus-false-positive.md).

**2. Gõ lẫn tiếng Anh mà không phải tắt tiếng Việt.** Gõ `text` rồi dấu cách vẫn ra `text`, không
thành `tẽt`. TextVN dựa vào luật ghép vần tiếng Việt và từ điển tiếng Anh để biết từ nào không phải
tiếng Việt. Gõ xong mà vẫn bị biến dấu (`sort` thành `sỏt`) thì nhấn rồi nhả phím **Ctrl** là chữ
trở về `sort`. Từ nào bạn muốn luôn giữ nguyên thì thêm vào **Từ điển EN**.

**3. Gợi ý cả cụm từ, và học cách bạn viết.** Gõ `Kính gửi` rồi nhấn Tab ra
`Kính gửi quý khách hàng`. Nhấn Tab lần nữa ra `… tiềm năng`. Phần gợi ý hiện sẵn dưới dạng chữ mờ
sau con trỏ nên bạn biết trước Tab sẽ chèn gì. TextVN chỉ hiện chữ mờ khi đủ tự tin, và học những
cụm 2–4 từ bạn hay gõ ngay trên máy bạn. Trên bộ câu văn phòng dùng để kiểm thử, gợi ý giúp bớt
12,5 % số phím phải gõ, và 40 % chữ mờ hiện ra là đúng điều người viết định gõ.

**4. Trợ lý chính tả và ngữ pháp chạy offline.** Ngừng gõ khoảng một giây là TextVN kiểm tra câu
vừa viết. Từ sai được gạch đỏ kèm gợi ý sửa, ví dụ `chềt` → `chết`, `nghiã` → `nghĩa`, lặp từ,
thiếu viết hoa đầu câu, `a`/`an` trong tiếng Anh, ngày `31/02`. Trợ lý nhận biết cả các cặp hay
nhầm `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n`. Trên bộ lỗi kiểm thử, trợ lý phát hiện 98 % lỗi.
Trên 981 câu viết đúng, trợ lý không báo nhầm câu nào. Muốn soát cả một văn bản dài: bôi đen rồi nhấn
**Ctrl+Shift+F7**.

**5. Emoji ngay khi gõ.** Gõ `:cuoi` hoặc `:fire` là có danh sách emoji dưới con trỏ. Bấm
**Ctrl+Alt+E** để mở bảng đủ 1.477 emoji, tìm được bằng tiếng Việt có dấu, không dấu hoặc tiếng Anh.

**6. Công thức toán, lý, hoá trên mọi trình soạn thảo.** Bật Math & Science rồi gõ `` `a `` ra `α`,
`H2SO4` ra `H₂SO₄`, `=0.1+0.2=` ra `0.3`. Gõ được trong Word, VS Code, Overleaf, Chrome, Teams. Xem
[hướng dẫn Math & Science](docs/MATH_SCIENCE_GUIDE.md).

**7. Sửa văn bản lỗi font và chữ gõ nhầm chế độ.** Bôi đen `Tiáº¿ng Viá»‡t` hoặc `tooi ddi hocj` <!-- E145-FIXTURE -->
rồi nhấn **Ctrl+Shift+F9** sẽ được `Tiếng Việt` và `tôi đi học`. Văn bản TCVN3 (.VnTime) và VNI cũ
cũng chuyển sang Unicode bằng phím này.

**8. Một bộ gõ cho cả ba hệ điều hành.** Windows, macOS và Linux dùng chung một lõi xử lý viết bằng
Rust, cùng một bộ tuỳ chọn và cùng định dạng tệp cấu hình. Quen cách gõ ở máy này thì sang máy kia
vẫn y như vậy.

---

## So sánh nhanh

| | TextVN | UniKey / EVKey / OpenKey (Windows) |
|---|---|---|
| Cách nhận phím | Bộ gõ chuẩn của hệ điều hành (TSF, IMK, IBus/Fcitx5) | Hook bàn phím toàn hệ thống + gửi phím giả |
| Hệ điều hành | Windows (x64, ARM64), macOS, Linux (x86_64, aarch64) | Chủ yếu Windows; OpenKey/EVKey có bản macOS |
| Gõ lẫn tiếng Anh | Tự giữ nguyên từ tiếng Anh, từ điển tiếng Anh riêng, phím Ctrl trả về chữ gốc | Có tuỳ chọn khôi phục phím khi từ sai luật |
| Gợi ý từ và cụm từ bằng Tab | Có, kèm chữ mờ xem trước và học theo người dùng | Không có |
| Trợ lý chính tả, ngữ pháp | Có, offline, cho tiếng Việt và tiếng Anh | Không có |
| Emoji khi gõ | Có (`:` + từ khoá, bảng 1.477 emoji) | Không có |
| Gõ công thức toán, lý, hoá | Có | Không có |
| Gõ tắt | Có, bung theo kiểu chữ (`hd` / `Hd` / `HD`) | Có |
| Chuyển mã | Bôi đen + Ctrl+Shift+F9, tự nhận bảng mã nguồn | Có (qua công cụ chuyển mã clipboard) |
| Cài không cần quyền admin | Có (bản cài cho tài khoản, bản giải nén). Windows: tài khoản có quyền admin được hỏi một lần để dùng TSF; tài khoản không có quyền admin gõ bằng chế độ tương thích (hook bàn phím) | Tuỳ bộ gõ |
| Mã nguồn | Mở (GPL-3.0) | UniKey mở mã lõi; EVKey, OpenKey tuỳ phiên bản |

---

## Cài đặt

| Hệ điều hành | Cách cài | Dùng ngay không cần cài |
|---|---|---|
| **Windows 10/11 x64** | `TextVN-setup-<phiên bản>-windows-x64.exe` — cài cho tài khoản của bạn, không hỏi quyền admin.<br>`TextVN-setup-<phiên bản>-windows-x64-machine.exe` — cài cho mọi tài khoản trên máy (Program Files, hỏi quyền admin một lần). Nên dùng trên máy công ty: IT cài một lần thì mọi tài khoản đều gõ bằng TSF. Bản cho tài khoản và bản giải nén vẫn gõ được khi không có quyền admin (chế độ tương thích, hook bàn phím). | `TextVN-portable-<phiên bản>-windows-x64-*.zip` — giải nén rồi chạy `TextVN.exe` |
| **Windows 11 ARM64** (Snapdragon, Copilot+ PC) | `TextVN-setup-<phiên bản>-windows-arm64.exe` | `TextVN-portable-<phiên bản>-windows-arm64-*.zip` |
| **Microsoft Store** | **[TextVN trên Microsoft Store](https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB)** (miễn phí, tự cập nhật, gói do Microsoft ký). Hoặc gõ lệnh: `winget install --id 9NV2R7JNNFGK -s msstore` | — |
| **macOS 13 trở lên** (Apple Silicon, Intel) | Homebrew: `brew install --cask hunglinhpt/tap/textvn`<br>Hoặc bộ cài `TextVN-mac-v<phiên bản>.pkg` (cài cho tài khoản, không cần sudo) | `TextVN-macos-universal-v<phiên bản>.zip` |
| **Linux — kho gói** (nên dùng; tự cập nhật cùng hệ thống) | Ubuntu 22.04/24.04/26.04, Mint, Pop!_OS: `sudo add-apt-repository -y ppa:hunglinhpt/textvn` rồi `sudo apt install -y textvn`<br>Fedora, RHEL/AlmaLinux/Rocky/Oracle 8–10: `sudo dnf copr enable -y hunglinhpt/textvn` rồi `sudo dnf install -y textvn` (dòng RHEL chỉ có IBus)<br>openSUSE Tumbleweed/Leap 16, SLES 15 SP7, Debian 12/13: kho OBS `home:hunglinhpt:textvn`, lệnh đầy đủ trong [hướng dẫn](docs/user-guide.md#linux) | — |
| **Linux x86_64** (IBus hoặc Fcitx5) | `tar xzf TextVN-<phiên bản>-linux-x86_64.tar.gz` rồi `./install.sh` (cho tài khoản) hoặc `sudo ./install.sh --system` (cho cả máy).<br>Một gói dùng cho mọi bản phân phối (Ubuntu, Debian, Fedora, RHEL 8+, SUSE, Arch), kể cả bản chưa có kho gói. Gói AUR chưa phát hành. | `./textvn-portable.sh` trong thư mục vừa giải nén |
| **Linux aarch64** (AWS Graviton, Raspberry Pi 4/5 chạy hệ điều hành 64-bit) | `TextVN-<phiên bản>-linux-aarch64.tar.gz`, cài như trên | `./textvn-portable.sh` trong thư mục vừa giải nén |
| **Linux RISC-V 64-bit** (từ Ubuntu 22.04, Debian 13, openSUSE Tumbleweed) | `TextVN-<phiên bản>-linux-riscv64.tar.gz`, cài như trên. Mới kiểm thử trên máy giả lập, chưa thử trên bo mạch thật. | `./textvn-portable.sh` trong thư mục vừa giải nén |

Linux: chọn gói theo chữ lệnh `uname -m` in ra (`x86_64`, `aarch64` hoặc `riscv64`). Hệ điều hành 32-bit, Alpine
(musl), CentOS/RHEL 7 và WSL không dùng được gói dựng sẵn; `./install.sh` nhận ra, báo mã lỗi và chỉ
gói đúng. Bảng đầy đủ: [Chọn đúng gói Linux](docs/user-guide.md#linux).

Tải tất cả ở trang [Releases](https://github.com/hunglinhpt/TextVN/releases). Hướng dẫn từng bước,
cách gỡ và cách bật bộ gõ trên từng hệ điều hành: **[Hướng dẫn sử dụng](docs/user-guide.md)**.

Trên Linux, mỗi bản phát hành được tự động đẩy lên Launchpad PPA, Fedora COPR và openSUSE Build Service
(OBS), nên máy cài từ kho tự nhận bản mới khi cập nhật hệ thống. Gói tarball chạy trên RHEL 8/9, SLES 15,
Ubuntu 22.04/24.04, Debian 12, Fedora và Arch; script cài tự kiểm tra gói còn thiếu và bộ gõ cũ đang
chạy, rồi hỏi bạn trước khi cài thêm.

> [!NOTE]
> **Về chữ ký số.** Mọi tệp phát hành có chữ ký GPG (`.asc`) và Sigstore (`.cosign.sig`,
> `.cosign.cert`); danh sách `SHA256SUMS.txt` cũng được ký. Cách kiểm tra: [signing.md](docs/release/signing.md).
> Bản Windows tải từ GitHub **chưa** có chữ ký Authenticode (đang chờ SignPath Foundation duyệt), nên
> SmartScreen có thể cảnh báo; bản trên Microsoft Store thì Microsoft đã ký. Bản macOS **chưa** được
> Apple notarize ([chi tiết](docs/release/signing-status-mac.md)): lần đầu mở, vào System Settings →
> Privacy & Security → **Open Anyway**.

> [!TIP]
> **Windows 11 Enterprise hoặc 23H2/24H2 chưa gõ được?** Một số máy không cho kích hoạt bộ gõ chỉ
> đăng ký cho riêng tài khoản. Mở Bảng điều khiển → **Hướng dẫn** → **Cài & bật TSF** để đăng ký
> lại và xem lý do cụ thể, hoặc cài bản `-machine.exe`.

---

## Bắt đầu trong một phút

1. **Chọn TextVN làm bộ gõ.** Windows: nhấn `Win + Space` và chọn TextVN (bộ cài tự đăng ký sẵn).
   macOS: System Settings → Keyboard → Input Sources → thêm **TextVN** (mục Vietnamese). Linux: chọn
   **Vietnamese (TextVN)** bằng `Super + Space` hoặc trong cài đặt của IBus/Fcitx5.
2. **Bật/tắt tiếng Việt** bằng cách nhấn rồi nhả **Ctrl + Shift**, giống UniKey. Biểu tượng chuyển
   giữa **V** (tiếng Việt) và **E** (tiếng Anh).
3. **Gõ thử** `Tieengs Vieetj` → `Tiếng Việt`. Telex là kiểu gõ mặc định; VNI, VIQR và Telex đơn giản
   chọn được trong Bảng điều khiển.
4. **Bật gợi ý Tab nếu muốn**: Bảng điều khiển → Tùy chọn gõ → *Gợi ý hoàn tất từ (Tab / Ctrl+Space)*.
   Tính năng này mặc định tắt để Tab giữ nguyên chức năng cũ trong ứng dụng của bạn.

<p><img src="docs/images/bang-dieu-khien.png" width="602" alt="Bảng điều khiển TextVN trên Windows"></p>

Mở Bảng điều khiển: Windows bấm biểu tượng TextVN ở khay hệ thống; macOS chọn **Cài đặt...** trên
thanh menu; Linux chạy `textvn-settings` hoặc chọn *Cài đặt TextVN…* trong menu IBus/Fcitx5.

---

## Phím tắt

| Phím | Tác dụng |
|---|---|
| **Ctrl + Shift** (nhấn rồi nhả) hoặc **Ctrl + Shift + Space** | Bật/tắt tiếng Việt |
| **Esc** khi đang gõ dở một từ | Trả lại đúng các phím bạn đã gõ (`tieengs` → `tieengs`) |
| **Ctrl** (nhấn rồi nhả một mình) | Chốt từ đang gõ; nếu từ bị biến dấu sai thì trả về chữ gốc (`sỏt` → `sort`) |
| **Tab** | Nhận gợi ý chữ mờ (khi đã bật gợi ý); bung gõ tắt |
| **Ctrl + Space** (macOS: **Option + Space**) | Câu có lỗi: sửa hết. Câu đã đúng: gợi ý tiếp, bấm nữa để xem ứng viên khác |
| **Alt + 1…3** | Chọn gợi ý sửa thứ 1–3 trong bảng Trợ lý |
| **Ctrl + Shift + G** (Windows) | Chọn từng lỗi bằng bàn phím: ↑/↓ để chuyển, Enter để sửa |
| **Ctrl + Z** (macOS: **⌘ + Z**) trong 5 giây | Hoàn tác lần Trợ lý vừa tự sửa |
| **Ctrl + Shift + F7** | Kiểm tra và sửa chính tả cả vùng bôi đen (Windows, macOS, Linux). macOS còn có chuột phải → Services → *TextVN — Sửa chính tả & ngữ pháp* để xem trước |
| **Ctrl + Shift + F9** | Chuyển mã hoặc sửa chữ gõ nhầm chế độ trong vùng bôi đen |
| **Ctrl + Alt + E** | Mở Bảng Emoji |
| **`:`** + từ khoá | Hiện danh sách emoji; ↑/↓ để chọn, Enter hoặc Tab để chèn, Esc để đóng |
| **Ctrl + Alt + M** · **Ctrl + Shift + M** · **Ctrl + Alt + V** · **Ctrl + Alt + Space** | Math & Science (khi đã bật): đổi kiểu xuất, giữ chế độ toán, dán công thức thông minh, mở bảng ký hiệu |

---

## Tính năng

### Gõ tiếng Việt

- Kiểu gõ: **Telex** (mặc định), **VNI**, **VIQR**, **Telex đơn giản**. Có tuỳ chọn **Quick Telex**:
  `cc` → `ch`, `gg` → `gi`, `nn` → `ng`, `tt` → `th`…
- Bỏ dấu ở đâu trong từ cũng được: `tieengs`, `tieesng` đều ra `tiếng`. Gõ lại phím dấu để bỏ dấu:
  `ass` → `as`.
- Kiểu dấu **cổ điển** (`hòa`, `thủy` — mặc định) hoặc **chuẩn mới** (`hoà`, `thuỷ`). Gợi ý cũng
  theo kiểu dấu bạn chọn.
- Vần `uo` theo thói quen UniKey: `luong` giữ nguyên, gõ `w` mới thành `ươ` (`truowngf` → `trường`).
- Bảng mã xuất: Unicode dựng sẵn (mặc định), Unicode tổ hợp, TCVN3 (ABC), VNI Windows — cho tài liệu
  và font cũ.
- Tự viết hoa chữ đầu câu sau `.` `!` `?` và Enter (tắt được). Bật Caps Lock vẫn gõ dấu được
  (`VIEETJ` → `VIỆT`). `DD` → `Đ`.
- Không tự gõ tiếng Việt ở ô mật khẩu. Trong terminal, phím Tab luôn dành cho shell.
- Trên Windows, gõ được trong ô tìm kiếm Start, Calculator và các ứng dụng Store chạy trong sandbox.
  Gõ đúng trong MobaXterm, PuTTY và các cửa sổ X11 mà không hiện khung nhỏ ở góc màn hình.

### Gõ lẫn tiếng Anh

- Khi bạn gõ dấu cách, TextVN kiểm tra từ vừa gõ. Nếu đó không phải âm tiết tiếng Việt hợp lệ, hoặc
  là từ tiếng Anh thông dụng, chữ được trả về đúng các phím bạn đã gõ: `text`, `customer`, `email`
  giữ nguyên.
- Từ trùng cách gõ với tiếng Việt (`cow` / `cơ`) thì thêm vào **Từ điển EN** trong cửa sổ
  *Gõ tắt & Từ điển*. Từ trong danh sách này luôn được giữ nguyên.
- Phím **Ctrl** nhấn một mình: chốt âm tiết đang gõ (`tunx` + Ctrl → `tũn`) hoặc trả từ bị biến dấu
  về tiếng Anh (`sỏt` + Ctrl → `sort`).
- Không phá mã nguồn và Markdown: `arr[0]`, `- [ ] việc cần làm`, `--force`, `useState` được giữ nguyên.

### Gợi ý từ và cụm từ

Bật ở Bảng điều khiển → *Gợi ý hoàn tất từ (Tab / Ctrl+Space)*. Mặc định tắt.

<p><img src="docs/images/goi-y-chu-mo.png" width="733" alt="Gõ phát, chữ mờ triển hiện sau con trỏ; nhấn Tab để nhận"></p>

| Bạn gõ | Nhấn | Kết quả |
|---|---|---|
| `phát` | Tab | `phát triển`, kèm chữ mờ ` phần mềm` — Tab lần nữa để nhận tiếp |
| `Kính gửi` | Tab | `Kính gửi quý khách hàng`; Ctrl+Space để đổi sang `ban giám đốc`, `quý công ty`… |
| `Cộng hòa` | Tab | `Cộng hòa xã hội chủ nghĩa Việt Nam` |
| `Độc lập` | Tab | `Độc lập - Tự do - Hạnh phúc` |
| `looking forward` | Tab | `looking forward to hearing from you soon` |

- Chữ mờ chỉ là hình vẽ sau con trỏ, không bao giờ lọt vào văn bản nếu bạn không nhấn Tab. Gõ tiếp
  thì chữ mờ biến mất.
- Khi bạn đang gõ dở một âm tiết tiếng Việt, gợi ý tiếng Anh tạm ẩn, để `gu` không nhảy thành `guys`.
- Không có gợi ý phù hợp thì Tab làm việc như bình thường (thụt lề, sang ô kế tiếp). Shift + Tab
  không bao giờ bị TextVN dùng.
- Dữ liệu gợi ý có sẵn 53.962 mục: 6.669 âm tiết tiếng Việt, 1.941 từ ghép tiếng Việt, 3.346 từ
  tiếng Anh thông dụng nhất, 9.868 từ đơn tiếng Anh, 1.957 từ ghép tiếng Anh, và 30.181 cặp ngữ cảnh → cụm câu
  (8.792 tiếng Việt, 10.224 tiếng Anh, 11.165 câu văn phòng tiếng Anh).
- **Tự học** (mặc định bật): TextVN nhớ từ, cụm từ và cách sửa bạn hay dùng, chỉ trên máy bạn. Không
  học trong ô mật khẩu và terminal. Xem số liệu hoặc xoá dữ liệu đã học ở khung *Trợ lý ngữ pháp* của
  Bảng điều khiển. Dòng *Dream RSI* cho biết gợi ý đã giúp bạn bớt bao nhiêu phần trăm số phím.

### Trợ lý chính tả và ngữ pháp

Mặc định bật ở chế độ **Chỉ gợi ý**. Đổi ở Bảng điều khiển → *Trợ lý ngữ pháp → Chế độ*:

<p><img src="docs/images/tro-ly-ngu-phap.png" width="720" alt="Bảng Trợ lý báo 2 lỗi: chềt thành chết, lặp từ họp họp"></p>

| Chế độ | Trợ lý làm gì |
|---|---|
| Tắt | Không kiểm tra gì |
| Chỉ gợi ý | Dừng gõ khoảng một giây: hiện lỗi và gợi ý, bạn tự chọn sửa |
| Tự sửa lỗi an toàn | Tự sửa lỗi chắc chắn khi hết câu; Ctrl+Z trong 5 giây để hoàn tác |

- Các lỗi bắt được: sai dấu thanh (`chềt` → `chết`), đặt dấu sai vị trí (`nghiã` → `nghĩa`), lặp từ
  hoặc lặp cụm 2–4 từ, thiếu hoặc thừa khoảng trắng quanh dấu câu, chữ thường đầu câu, phủ định kép,
  `a`/`an` và các cặp từ dễ nhầm trong tiếng Anh, đại từ `i`, ngày vô lý (`31/02`), số tiền viết lẫn
  dấu phân cách (`1.250.00đ`), và các cặp nhầm `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n` theo ngữ cảnh.
- Bảng gợi ý hiện ngay cạnh con trỏ và ẩn khi bạn gõ tiếp. Bảng không chiếm phím: Enter vẫn xuống
  dòng, Tab vẫn đi tới ứng dụng.
- **Kiểm tra cả văn bản**: bôi đen (tới 200.000 ký tự) rồi nhấn **Ctrl + Shift + F7**. TextVN chỉ áp
  các sửa chắc chắn. Nếu vùng bôi đen bị thay đổi trong lúc kiểm tra, TextVN huỷ để không ghi đè nhầm.
  Trên macOS, muốn xem trước và tick từng thay đổi thì dùng chuột phải → Services. Trên Linux, chuột phải
  một tệp văn bản → **TextVN: Kiểm tra & sửa chính tả** để kiểm cả tệp; bản sửa lưu cạnh tệp gốc
  (`bai-viet.txt` → `bai-viet.textvn.txt`), tệp gốc giữ nguyên.
- Kiểm tra chính tả lần lượt dùng bộ kiểm của hệ điều hành, từ điển Hunspell có sẵn trên máy (của
  hệ thống, Firefox, LibreOffice) rồi bộ từ điển tích hợp. Chữ có dấu tiếng Việt không bao giờ bị
  kiểm bằng từ điển tiếng Anh.
- Tắt riêng cho từng ứng dụng được. Trợ lý luôn im ở ô mật khẩu.

### Emoji

- Gõ `:` kèm từ khoá (`:cuoi`, `:tim`, `:fire`): danh sách tối đa 8 emoji hiện dưới con trỏ, kèm dòng cuối *🔍 Mở bảng emoji đầy đủ…* để mở cả bảng. Dùng
  ↑/↓ để chọn, Enter hoặc Tab để chèn, Esc để đóng, hoặc bấm chuột. Gõ đủ `:smile:` thì tự thành 😄.
- Danh sách không bật lên khi bạn gõ giờ (`12:30`), `a:b`, đường dẫn web, trong ô mật khẩu, terminal
  hay công thức toán. Tắt hẳn bằng ô *Gợi ý emoji khi gõ :* trong Tùy chọn gõ.
- **Ctrl + Alt + E** hoặc mục *Bảng Emoji* trên menu khay mở bảng 1.477 emoji, chia 8 nhóm (Gần đây,
  Cảm xúc, Cử chỉ, Biểu tượng, Thiên nhiên, Đồ ăn, Công việc, Hoạt động). Tìm bằng tiếng Việt có dấu,
  không dấu hoặc tiếng Anh. Rê chuột lên emoji để xem shortcode và từ khoá.
- Danh sách đầy đủ shortcode: [EMOJI_GUIDE.md](docs/EMOJI_GUIDE.md).

<p><img src="docs/images/emoji-khi-go.png" width="733" alt="Gõ :pa hiện danh sách emoji, 🎉 :party: đứng đầu"> <img src="docs/images/bang-emoji.png" width="410" alt="Bảng Emoji mở bằng Ctrl+Alt+E"></p>

### Gõ tắt và từ điển riêng

Bảng điều khiển → **Gõ tắt & Từ điển...** mở một cửa sổ có hai tab:

<p><img src="docs/images/go-tat.png" width="602" alt="Cửa sổ Gõ tắt & Từ điển, thẻ Gõ tắt"></p>

- **Gõ tắt**: mỗi dòng `chữ tắt = nội dung`, ví dụ `hd = hợp đồng`. Gõ chữ tắt rồi nhấn Tab (hoặc Space,
  tuỳ bạn chọn) để bung. Chữ tắt bung theo kiểu chữ bạn gõ: `hd` → `hợp đồng`, `Hd` → `Hợp đồng`,
  `HD` → `HỢP ĐỒNG`. Có thể cho gõ tắt hoạt động cả khi đang tắt tiếng Việt.
- **Từ điển EN**: mỗi dòng một từ tiếng Anh luôn giữ nguyên khi gõ (`text`, `cow`, `API`).

### Tiện ích văn phòng

| Bạn gõ | Kết quả |
|---|---|
| `=15450000d` + Tab | `15.450.000 đồng` |
| `=15000000bc` + Tab | `Mười lăm triệu đồng chẵn` |
| `=sum(a1:a10)` ở đầu ô Excel | Giữ nguyên công thức, không bị bỏ dấu |
| `ch]a`, `h[n` (Telex) | `chưa`, `hơn` — nhưng `arr[0]`, `[tôi]` vẫn giữ ngoặc |
| `Hà Nội -- TP.HCM` | `Hà Nội — TP.HCM` (`--force` trong lệnh vẫn giữ nguyên) |
| `bổ xung`, `xử dụng`, `sát nhập` | Trợ lý gợi ý `bổ sung`, `sử dụng`, `sáp nhập` |

### Công thức toán, lý, hoá

Mặc định tắt. Bật ở Bảng điều khiển → *Math & Science* hoặc menu khay. Khi tắt, cách gõ thường không
đổi gì.

- Phím `` ` `` mở ký hiệu: `` `a `` → `α`, `` `/ `` → `\frac{}{}` với con trỏ đặt sẵn trong ngoặc.
- Chỉ số và số mũ: `x^2` → `x²`, `H2SO4` → `H₂SO₄`, `SO4^2-` → `SO₄²⁻`.
- Lệnh tắt có tên tiếng Việt: `\can`, `\phanso`, `\tichphan`, `\h2o`.
- Tính nhanh: `=0.1+0.2=` → `0.3`.
- Trong `$...$` hoặc môi trường toán của LaTeX, tiếng Việt tự tạm dừng; trong `\text{...}` thì gõ
  tiếng Việt bình thường.
- **Ctrl + Alt + V** dán công thức và tự chuyển giữa LaTeX, MathML (Word), Unicode và Typst.

Chi tiết: [MATH_SCIENCE_GUIDE.md](docs/MATH_SCIENCE_GUIDE.md).

### Khi có sự cố

- Bảng điều khiển → **Hướng dẫn** → **Chẩn đoán & xuất log**: TextVN tự kiểm tra máy, tìm bộ gõ khác
  đang chạy song song (UniKey, EVKey, OpenKey, Microsoft Vietnamese Telex, `ibus-unikey`, `bamboo`…)
  và lưu một tệp ZIP để bạn đính kèm khi báo lỗi. Tệp này đã ẩn tên người dùng và không chứa chữ bạn
  gõ.
- Mục *Chẩn đoán & xuất log...* cũng có ngay trên menu khay (Windows) và thanh menu (macOS).
- Từ dòng lệnh: `textvn-cli doctor` (Windows), `textvn doctor` (Linux).
- Bảng mã lỗi và cách xử lý từng trường hợp: [TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md).

---

## Riêng tư

- TextVN không kết nối mạng. Lõi xử lý được kiểm tra tự động để không có lệnh gọi mạng nào.
- Không ghi lại phím bạn gõ hay nội dung văn bản, kể cả trong log chẩn đoán.
- Dữ liệu tự học (từ và cặp sửa) chỉ nằm trong tệp cấu hình trên máy bạn. Bạn xoá được bất cứ lúc nào.
- Ô mật khẩu luôn được bỏ qua.
- Mã nguồn mở, ai cũng kiểm tra được. Chính sách riêng tư: [PRIVACY_POLICY.txt](PRIVACY_POLICY.txt).

---

## Dùng trong doanh nghiệp

- **Cài hàng loạt không cần hỏi người dùng**: bộ cài cho cả máy trên Windows (Intune, SCCM, Group Policy),
  gói `.pkg` trên macOS (Jamf, Kandji), lệnh cài toàn hệ thống trên Linux (Ansible, Puppet).
- **Một tệp chính sách cho cả công ty**: quản trị viên đặt `policy.json` trên từng máy để **khoá** một số
  tuỳ chọn (ví dụ luôn gõ Telex, tắt tự học) hoặc đặt **giá trị mặc định** mà nhân viên vẫn đổi được.
  Mục bị khoá hiện mờ trong Bảng điều khiển, ghi chú "Do quản trị viên thiết lập". Tệp hỏng thì TextVN
  bỏ qua và chạy như thường, không làm ai mất bộ gõ.
- **Không có máy chủ, không gửi dữ liệu đi đâu**: chính sách chỉ là tệp trên máy, đọc khi bộ gõ khởi động.
- Kiểm tra trên từng máy bằng `doctor`: báo tệp chính sách hợp lệ và những mục đang bị khoá.

<p><img src="docs/images/chinh-sach-khoa.png" width="602" alt="Bảng điều khiển khi công ty khoá Kiểu gõ, Gợi ý emoji, Trợ lý và Tự học"></p>

Hướng dẫn đầy đủ, kèm lệnh cho từng công cụ: [docs/enterprise-deployment.md](docs/enterprise-deployment.md).

---

## Chất lượng đo được

Mỗi bản phát hành được đo trên cùng một bộ câu kiểm thử. Bản nào làm tụt chỉ số thì không được phát
hành. Ở bản 0.2.125: gợi ý giúp bớt **12,5 %** số phím (13,8 % với tiếng Việt, 9,9 % với tiếng Anh);
**40,1 %** chữ mờ hiện ra là đúng; Trợ lý phát hiện **98,0 %** lỗi trong bộ lỗi mẫu và báo nhầm
**0** câu đúng.

<details>
<summary>Bảng số liệu theo từng bản (sinh tự động bằng <code>cargo xtask quality-trend</code>)</summary>

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.103 | 0.2.104 | 0.2.105 | 0.2.111 | 0.2.125 |
|---|---|---|---|---|---|---|---|---|
| KSR tổng — % phím tiết kiệm / phím cơ sở (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 12.5% ↑ | 12.5% · n/a (corpus đổi) | 12.5% · n/a (corpus đổi) | 12.5% → |
| KSR tiếng Việt — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 13.8% ↑ | 13.8% · n/a (corpus đổi) | 13.8% · n/a (corpus đổi) | 13.8% → |
| KSR tiếng Anh — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 9.9% ↑ | 9.9% · n/a (corpus đổi) | 9.9% · n/a (corpus đổi) | 9.9% → |
| Precision chữ mờ — % gợi ý đúng (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 40.1% ↑ | 40.1% · n/a (corpus đổi) | 40.1% · n/a (corpus đổi) | 40.1% → |
| Nhiễu chữ mờ — đếm + số trên 100 phím cơ sở (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 890 (9.4/100) ↑ | 890 (9.4/100) · n/a (corpus đổi) | 890 (9.4/100) · n/a (corpus đổi) | 890 (9.4/100) → |
| Chấp nhận gợi ý — đếm (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 549 ↑ | 549 · n/a (corpus đổi) | 549 · n/a (corpus đổi) | 549 → |
| Trợ lý ngữ pháp — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 98.0% ↑ | 98.0% → | 98.0% → | 98.0% → |
| Trợ lý ngữ pháp — FP trên câu sạch (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Mã lỗi đã sửa — đếm (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 284 ↑ | 289 ↑ | 293 ↑ | 315 ↑ | 380 ↑ |
| Nợ hồi quy — đếm (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Rò rỉ tập đánh giá — đếm (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |

Ghi chú: `↑` tốt hơn · `↓` xấu hơn · `→` ngang so với cột liền trước (hàng % chênh < 0,5% tương đối; hàng đếm bằng giá trị) · `⚠` KPI tụt gate của bản mới nhất · `—` KPI chưa có ở bản đó (schema tiến hoá) · ô `n/a (corpus đổi)` = `eval_hash` khác giữa hai bản liền nhau. % KSR = phím tiết kiệm / phím cơ sở; precision = gợi ý chữ mờ đúng / tổng gợi ý hiện; recall = lỗi phát hiện / tổng lỗi corpus.

Lưu ý corpus: `eval_hash` khác giữa các bản liền nhau — các ô `n/a (corpus đổi)` không so được (corpus đánh giá mới = baseline mới cho Dream RSI).

Ẩn 22 bản không khác biệt vượt trội (BIZ-4 — hàng % chênh < 1 điểm, hàng đếm chênh < 10%, FP/nợ/rò rỉ và corpus đánh giá không đổi; `cargo xtask quality-trend --all` để xem đủ): 0.2.99, 0.2.100, 0.2.101, 0.2.102, 0.2.106, 0.2.107, 0.2.108, 0.2.109, 0.2.110, 0.2.112, 0.2.113, 0.2.114, 0.2.115, 0.2.116, 0.2.117, 0.2.118, 0.2.119, 0.2.120, 0.2.121, 0.2.122, 0.2.123, 0.2.124. Mũi tên so với cột hiện liền trước.

</details>

---

## Hỗ trợ nền tảng

| Nền tảng | Tình trạng |
|---|---|
| Windows 10 (1507 trở lên), Windows 11 x64 | Bản phát hành thử (release candidate). Có trên Microsoft Store. Gõ thật qua TSF được kiểm thử tự động cho bộ cài, bản giải nén và gói MSIX. Chưa có chữ ký Authenticode. |
| Windows 11 ARM64 | Bản phát hành thử. Bộ gõ nạp được cả trong ứng dụng ARM64 gốc lẫn ứng dụng x64 chạy giả lập. Máy CI ARM chưa gõ phím thật được, nên phần gõ trên ARM mới được kiểm gián tiếp. |
| macOS 13 trở lên (Apple Silicon, Intel) | Bản phát hành thử. Bộ gõ, ứng dụng thanh menu và bộ cài `.pkg` được build và kiểm thử trên CI. Chưa notarize. |
| Linux x86_64 (IBus, Fcitx5; X11 và Wayland) | Bản phát hành thử. Kiểm thử cài và gõ thật trong CI trên RHEL 8/9, SLES 15, Ubuntu 22.04/24.04, Debian 12, Fedora và Arch. |
| Linux aarch64 | Bản phát hành thử. Kiểm thử cài trên 13 bản phân phối ARM64. |

Kết quả kiểm thử của từng bản: [build-release-report.md](docs/release/build-release-report.md).

---

## Các bản gần đây

| Phiên bản | Có gì mới |
|---|---|
| [0.2.125](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.125) | Windows: lần đầu mở Bảng Emoji hoặc danh sách gợi ý khi gõ `:` trong ứng dụng 32-bit, bảng hiện ngay và ứng dụng không còn đứng hình 0,5 đến 1,7 giây; cài im lặng cho cả máy xong là gõ được TextVN; trong ô chat trên Edge, Chrome, gõ tiếp ngay sau Enter không mất chữ đầu. Cả ba hệ điều hành: bấm chuột sang chỗ khác rồi gõ thì không còn dùng câu cũ. |
| [0.2.124](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.124) | Linux: có gói cho máy RISC-V 64-bit (Ubuntu 22.04 trở lên, Debian 13, openSUSE Tumbleweed), đủ IBus, Fcitx5 và cửa sổ cài đặt. Trợ lý: bảng gợi ý không còn lúc hiện lúc không khi đang gõ câu dài. Windows: Ctrl + Alt + E mở Bảng Emoji cả trong Notepad cũ và Notepad++. |
| [0.2.123](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.123) | Windows: bấm Enter một lần là gửi tin trong Teams, Zalo và trình duyệt; bảng gợi ý của Trợ lý hiện cả khi bạn dừng ngay sau chữ cuối, không còn tự tắt sớm; chọn gợi ý, Ctrl+Space và Ctrl+Z có tác dụng trong Notepad cũ và các ứng dụng cổ điển. |
| [0.2.122](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.122) | Windows: bảng gợi ý của Trợ lý hiện lại trên máy không có quyền quản trị; Bảng Emoji mở, cuộn, chuyển nhóm không còn đứng hình và chọn được bằng bàn phím. |
| [0.2.121](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.121) | macOS, Linux: cài đặt vừa đổi trong bảng điều khiển không còn tự quay lại như cũ khi bộ gõ lưu phần tự học cùng lúc (ví dụ bật **Gõ tắt cả khi tắt tiếng Việt** mà `vn` + Tab vẫn ra `vn`). |
| [0.2.120](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.120) | Linux: cài từ kho gói của bản phân phối và tự cập nhật cùng hệ thống — PPA cho Ubuntu 22.04 trở lên, COPR cho Fedora và RHEL/AlmaLinux/Rocky/Oracle 8–10, OBS cho openSUSE, SLES 15 SP7 và Debian 12/13. |
| [0.2.119](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.119) | Windows: bấm Ctrl+Shift rồi gõ ngay thì chữ đầu tiên đã theo chế độ mới, kể cả khi biểu tượng khay cập nhật chậm. |
| [0.2.118](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.118) | Windows không có quyền quản trị (máy công ty): bản giải nén và bản cài cho tài khoản gõ được bằng chế độ tương thích (hook bàn phím); tài khoản có quyền quản trị được hỏi UAC một lần để chép bộ gõ vào Program Files và dùng TSF. Chế độ tương thích sửa các lỗi quen thuộc của bộ gõ hook: click chuột giữa từ, gợi ý thanh địa chỉ Chrome/Excel ra `dđ`, mất hook khi máy chậm, phím chết, game và phím tắt một chữ. Linux: bảng chọn gói theo `uname -m`; tải nhầm gói (khác CPU, hệ điều hành 32-bit, musl, glibc cũ, máy Mac/Windows, WSL) được báo mã lỗi riêng kèm tên gói đúng. |
| [0.2.117](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.117) | Ctrl+Shift+F7 kiểm tra và sửa cả vùng bôi đen trên macOS và Linux Wayland, như Windows và Linux IBus/Fcitx5. Linux: chuột phải tệp văn bản để kiểm cả tệp, bản sửa lưu cạnh tệp gốc. Gói `.deb` đề xuất cài kèm `libenchant-2-2` và `hunspell-vi`, gói AUR thêm `enchant` để Trợ lý dùng từ điển hệ thống. |
| [0.2.116](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.116) | Ứng dụng Electron/Chromium (Antigravity, Claude Desktop…) gửi tin ngay lần bấm Enter đầu tiên và giữ đúng AltGr; giảm độ trễ gõ phím trên Windows. Bảng emoji `:` mở lại bình thường sau `Esc`/`Enter`/`Tab`; chọn liên tiếp nhiều emoji trên macOS và Linux GTK; khôi phục bộ gõ sau mở khoá macOS bền hơn và bảo vệ lớp giao tiếp FFI/bộ cài trên cả 3 hệ điều hành. |
| [0.2.115](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.115) | Mặc định và khoá của công ty hiện đúng trong Bảng điều khiển và áp cho cả ứng dụng trong hộp cát; trên Windows người dùng thường không thể tự vô hiệu chính sách. Kênh nội bộ giữa khay và bộ gõ bền hơn: ứng dụng treo không làm nghẽn việc báo tắt. |
| [0.2.114](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.114) | Trong trình duyệt và ứng dụng chat (Chrome, Edge, Zalo, Teams, Discord, Slack…), bấm Enter ngay sau khi gõ một từ gửi tin ngay, không phải bấm hai lần; Shift+Enter vẫn xuống dòng. |
| [0.2.113](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.113) | Khoá màn hình rồi mở lại không còn làm mất bộ gõ: TextVN tự chọn lại đúng TextVN VI hoặc TextVN EN (Windows, macOS), không ép khi trước đó bạn dùng bàn phím khác. |
| [0.2.112](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.112) | Danh sách emoji khi gõ `:` có thêm dòng *Mở bảng emoji đầy đủ…* (xoá phần đã gõ và mở cả Bảng Emoji; Windows, Linux, macOS). Khay Windows chờ ứng dụng gọi tới thay vì hỏi liên tục: 30 ứng dụng mở mà không ai gõ thì khay dùng 0 ms CPU. Cửa sổ Cài đặt Linux dùng chung một mã nguồn cho GTK4 và GTK3. |
| [0.2.111](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.111) | Nút Mặc định xoá tuỳ chọn khỏi tệp thay vì ghi mặc định của TextVN, nên mặc định của công ty áp lại sau khi bấm. Hơn 200 đoạn chữ giao diện (hướng dẫn, gợi ý nút, menu, chẩn đoán, bảng Emoji, thông báo) về một danh mục chung, giống hệt nhau trên 3 hệ điều hành. macOS kiểm mục gõ tắt bằng cùng quy tắc với Windows và Linux. |
| [0.2.110](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.110) | Mặc định của công ty áp dụng đúng trên Windows và macOS: TextVN chỉ lưu mục người dùng đổi. Gói chẩn đoán thêm chính sách của công ty và danh sách màn hình; báo cáo macOS đủ như Windows/Linux. Bộ gõ Linux nhận đúng mọi lần đổi cấu hình. Nhãn Bảng điều khiển dùng chung một nguồn cho 3 hệ điều hành. |
| [0.2.109](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.109) | Chính sách quản trị cho doanh nghiệp: một tệp `policy.json` khoá tuỳ chọn hoặc đặt mặc định cho mọi máy, mục bị khoá hiện mờ, `doctor` liệt kê mục bị khoá; hướng dẫn triển khai Intune, SCCM, Group Policy, Jamf, Ansible. Bảng Emoji, danh sách `:`, bảng Trợ lý đúng kích thước trên máy hai màn hình khác tỉ lệ. Chú thích emoji tiếng Anh dùng tên chuẩn. README và hướng dẫn có ảnh giao diện. |
| [0.2.108](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.108) | Tìm emoji bằng tiếng Việt chạy lại cho mọi emoji (0.2.107 có 83 emoji không tìm được, như `:diem` → 🛫). Chú thích Bảng Emoji hiện theo cụm, hết lặp chữ. Khay thức dậy ít hơn 2,5 lần khi rảnh; trên máy nhiều người dùng không còn thử lại liên tục. Gỡ khoảng 650 dòng mã thừa. |
| [0.2.107](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.107) | Danh sách emoji khi gõ `:` không còn hiện xa chỗ gõ trong Teams, Edge và ứng dụng Electron. 758 shortcode đánh số như `:animal101:` có tên thật (`:giraffe:`, `:water_buffalo:`); `:dog:` là 🐕; `:(` gợi ý mặt buồn. README, CHANGELOG, hướng dẫn sử dụng và tài liệu khắc phục sự cố được viết lại. |
| [0.2.106](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.106) | Sửa 8 lỗi giao diện của 0.2.105: nút trên Bảng điều khiển đều nhau và không còn mất chữ "&"; cửa sổ "Gõ tắt & Từ điển" hiện đủ hai tab; Bảng Emoji mở nhanh hơn, phần chú thích chuyển xuống dòng dưới để không bị cắt chữ; menu khay chỉ còn một mục Bảng Emoji; bấm chọn emoji trong danh sách `:` thì danh sách tắt ngay. |
| [0.2.105](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.105) | Gõ `:` là có danh sách emoji dưới con trỏ. Bảng Emoji đầy đủ trên cả ba hệ điều hành. Gõ tắt và Từ điển EN gộp vào một cửa sổ hai tab. Trợ lý hiện gợi ý theo nhịp gõ của bạn. |
| [0.2.104](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.104) | Gợi ý chính xác hơn nhiều: 40 % chữ mờ đúng (trước là 18 %), học cụm 2–4 từ bạn hay gõ, số phím tiết kiệm từ 7,3 % lên 12,5 %. Trợ lý nhận biết thêm các cặp nhầm `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n` và phát hiện 98 % lỗi mẫu. Dùng được từ điển Hunspell có sẵn trên máy. Danh mục emoji tăng lên 1.477. |
| [0.2.103](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.103) | Bôi đen cả văn bản rồi nhấn Ctrl+Shift+F7 để kiểm tra và sửa chính tả, ngữ pháp, trên cả ba hệ điều hành (macOS qua menu Services). |
| [0.2.102](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.102) | Cả ba hệ điều hành chạy cùng một bộ xử lý phím, mã gõ cũ đã gỡ hết. Windows lưu được dữ liệu tự học. Ctrl+Shift chuyển V/E chạy đúng trong Word và WordPad. |
| [0.2.101](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.101) | Lõi gõ không còn cấp phát bộ nhớ khi xử lý phím. Tắt Trợ lý ở khay có tác dụng trên Linux. Bộ gõ trên Wayland đọc đúng cài đặt. |
| [0.2.100](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.100) | Windows chuyển sang bộ xử lý phím dùng chung với Linux và macOS. Trợ lý ngữ pháp chạy được trên Linux Wayland. |
| [0.2.99](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.99) | Linux và macOS chuyển sang bộ xử lý phím dùng chung: chữ mờ, bảng Trợ lý, hoàn tác và kiểm chính tả hoạt động giống nhau trên hai nền tảng. |
| [0.2.98](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.98) | Trợ lý ngữ pháp dùng chung một nguồn cho ba hệ điều hành. Sửa lỗi tự sửa trên macOS và Fcitx5. Hỗ trợ gõ trên Wayland qua giao thức input-method. |
| [0.2.97](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.97) | Bản đầu tiên cho Windows ARM64 và Linux aarch64. Chữ mờ hiện nhanh hơn khoảng 100 lần. |
| [Các bản cũ hơn](CHANGELOG.md) | Xem CHANGELOG |

---

## Dựng từ mã nguồn

```powershell
# Windows: cần Rust stable, Visual Studio 2022 Build Tools (C++) và Inno Setup 6.5+
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-release.ps1 -BuildInstaller -MachineInstaller
```

```bash
# macOS 13+: cần Xcode Command Line Tools 15+ và rustup target aarch64-apple-darwin, x86_64-apple-darwin
cd adapters/macos-imk
./build-rust.sh                   # dựng engine, Swift và TextVN-IM.app
./build-rust.sh --lib-only        # chỉ dựng libtextvn_ffi.a (để chạy swift test)
./build-rust.sh --release         # bản tối ưu để phát hành

# Đóng gói (chạy từ thư mục gốc)
scripts/build-macos.sh            # tệp zip universal
scripts/package-macos-pkg.sh      # bộ cài .pkg cho tài khoản
```

```bash
# Linux (Ubuntu/Debian, Fedora, Arch)
scripts/install_linux.sh          # dựng và cài cho tài khoản hiện tại
scripts/build-linux.sh            # tạo tarball phát hành
```

Kiến trúc, cách chạy test, chuẩn viết mã và quy trình phát hành: [Hướng dẫn phát triển](docs/developer-guide.md).
Dọn thư mục `target/`: `scripts/clean-target.ps1` (xem [CONTRIBUTING.md](CONTRIBUTING.md)).

---

## Cấu trúc dự án

```
core/              Lõi xử lý gõ (Rust) — không I/O, không phụ thuộc hệ điều hành
session/           Lớp điều phối dùng chung: phím chuyển, chữ mờ, trợ lý, emoji
config/  ffi/      Cấu hình config.v1 · giao diện C cho các adapter
adapters/          windows-tsf · windows-hook (chế độ tương thích) · windows-ui (phần vẽ dùng chung)
                   macos-imk · macos-app (thanh menu SwiftUI) · macos-tap
                   linux-ibus · linux-fcitx5 · linux-common · linux-settings (GTK4/GTK3)
tray/  cli/        Khay hệ thống và Bảng điều khiển Windows · textvn-cli (đăng ký, chẩn đoán)
corpus/            Hơn 230 kịch bản gõ *.keys chạy trong CI
installer/  packaging/  scripts/    Inno Setup, MSIX, PKGBUILD, Homebrew Cask, Debian PPA
docs/              Tài liệu thiết kế, đặc tả, quy trình phát hành
```

---

## Đóng góp và giấy phép

- Muốn đóng góp: đọc [CONTRIBUTING.md](CONTRIBUTING.md) và [SECURITY.md](SECURITY.md).
- Khi báo lỗi gõ phím, xin ghi: các phím đã bấm, chữ ra thực tế, chữ mong muốn, tên ứng dụng và
  phiên bản hệ điều hành. Hỏi đáp: [Thảo luận](https://github.com/hunglinhpt/TextVN/discussions) ·
  báo lỗi: [Issues](https://github.com/hunglinhpt/TextVN/issues).
- **Giấy phép**: [GPL-3.0-or-later](LICENSE), (C) 2026 **Bui Hung Linh - LinhBH.CoM**. Theo điều khoản
  bổ sung ở Mục 7 của GPL v3 (song ngữ trong [LICENSE](LICENSE)), sản phẩm dùng mã TextVN, toàn bộ hay
  một phần, phải giữ dòng ghi công **"Based on TextVN by Bui Hung Linh — https://github.com/hunglinhpt/TextVN"**
  trong phần giới thiệu và tài liệu ([NOTICE](NOTICE)), ghi rõ là bản đã sửa đổi, và không dùng tên
  hay logo TextVN làm thương hiệu riêng. Giấy phép của thư viện phụ thuộc được kiểm bằng
  [`deny.toml`](deny.toml); thành phần bên thứ ba giữ giấy phép riêng (`REUSE.toml`, `LICENSES/`).

---

# English

TextVN is a free, open-source Vietnamese input method for Windows, macOS and Linux. You type Telex or
VNI just as you would with UniKey. On top of that, TextVN notices when you are typing English, completes
whole phrases with the Tab key, flags spelling and grammar mistakes the moment you stop typing, and
inserts emoji when you type a colon. Everything runs on your computer. Nothing is sent over the
network and nothing you type is recorded.

Latest release: **[v0.2.125](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.125)** — Windows: the first time you open the Emoji panel, or the list shown when you type `:`, in a 32-bit app, it appears at once and the app no longer freezes for 0.5 to 1.7 seconds; TextVN now works right after a silent machine-wide install; in chat boxes in Edge and Chrome, typing on right after Enter keeps your first letters. On all three systems, clicking elsewhere and typing no longer uses the old sentence.

---

## What makes TextVN different

**1. No keyboard hook.** On Windows, UniKey, EVKey and OpenKey intercept keys system-wide and send
fake Backspace keystrokes to erase and retype text. That is why fast typing in Chrome, Excel or
Electron apps sometimes drops or doubles letters, and why antivirus tools occasionally flag them. TextVN
is a real input method of the operating system: Text Services Framework on Windows, Input Method Kit on
macOS, IBus/Fcitx5 on Linux. The word you are typing stays inside the app's composition area until you
press Space, so no fake keystrokes ever land in your document. The one exception: on Windows, an
account without administrator rights (company PCs) cannot use TSF, because Windows only loads TSF input
methods registered for the whole machine. The Windows x64 build then switches to a compatibility mode
(keyboard hook) so you can still type. More background:
[why TextVN is not mistaken for malware](docs/specs/antivirus-false-positive.md).

**2. Type English without switching off Vietnamese.** Typing `text` and a space gives `text`, not
`tẽt`. TextVN uses Vietnamese syllable rules and an English dictionary to tell which words are not
Vietnamese. If a word still gets accented (`sort` becomes `sỏt`), press and release **Ctrl** and it
turns back into `sort`. Words you always want left alone go into the **English dictionary**.

**3. Phrase suggestions that learn how you write.** Type `Kính gửi`, press Tab, and get
`Kính gửi quý khách hàng`. Press Tab again for `… tiềm năng`. The suggestion is shown in advance as
grey ghost text after the cursor, so you know exactly what Tab will insert. TextVN only shows ghost text
when it is confident, and it learns the 2–4 word phrases you use often, on your machine. On the office
sentence set used for testing, suggestions save 12.5% of keystrokes, and 40% of the ghost text shown is
what the writer was about to type.

**4. An offline spelling and grammar assistant.** Pause for about a second and TextVN checks the
sentence you just wrote. Mistakes are underlined in red with a suggested fix, for example `chềt` →
`chết`, `nghiã` → `nghĩa`, repeated words, a lowercase sentence start, English `a`/`an`, or the date
`31/02`. It also recognises the classic Vietnamese mix-ups `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã` and
`l/n`. On the test error set it catches 98% of mistakes. On 981 correct sentences it raised no false
alarm. To check a long document, select it and press **Ctrl+Shift+F7**.

**5. Emoji as you type.** Type `:cuoi` or `:fire` and a list of emoji appears under the cursor. Press
**Ctrl+Alt+E** for the full panel of 1,477 emoji, searchable in Vietnamese (with or without accents) or
English.

**6. Math, physics and chemistry in any editor.** Turn on Math & Science, then `` `a `` gives `α`,
`H2SO4` gives `H₂SO₄`, and `=0.1+0.2=` gives `0.3`. Works in Word, VS Code, Overleaf, Chrome and Teams.
See the [Math & Science guide](docs/MATH_SCIENCE_GUIDE.md).

**7. Fix garbled text and text typed in the wrong mode.** Select `Tiáº¿ng Viá»‡t` or `tooi ddi hocj` <!-- E145-FIXTURE -->
and press **Ctrl+Shift+F9** to get `Tiếng Việt` and `tôi đi học`. Old TCVN3 (.VnTime) and VNI text is
converted to Unicode with the same key.

**8. One input method for all three systems.** Windows, macOS and Linux share one Rust core, the same
set of options and the same configuration file format. What you learn on one machine works the same
way on the others.

---

## At a glance

| | TextVN | UniKey / EVKey / OpenKey (Windows) |
|---|---|---|
| How keys are received | The OS input method framework (TSF, IMK, IBus/Fcitx5) | System-wide keyboard hook + fake keystrokes |
| Operating systems | Windows (x64, ARM64), macOS, Linux (x86_64, aarch64) | Mostly Windows; OpenKey/EVKey have macOS builds |
| Typing English in between | Keeps English words as typed, own English dictionary, Ctrl restores the original letters | Option to restore keys when a word breaks spelling rules |
| Word and phrase suggestions with Tab | Yes, with ghost-text preview and per-user learning | No |
| Spelling and grammar assistant | Yes, offline, for Vietnamese and English | No |
| Emoji while typing | Yes (`:` + keyword, panel of 1,477 emoji) | No |
| Math, physics and chemistry input | Yes | No |
| Text shortcuts (macros) | Yes, expanded in the case you type (`hd` / `Hd` / `HD`) | Yes |
| Encoding conversion | Select + Ctrl+Shift+F9, source encoding detected automatically | Yes (via a clipboard conversion tool) |
| Install without admin rights | Yes (per-user installer, portable zip). Windows: admin accounts get one prompt to use TSF; accounts without admin rights type in compatibility mode (keyboard hook) | Depends on the tool |
| Source code | Open (GPL-3.0) | UniKey's core is open; EVKey and OpenKey vary by version |

---

## Install

| Operating system | Install | Run without installing |
|---|---|---|
| **Windows 10/11 x64** | `TextVN-setup-<version>-windows-x64.exe` — installs for your account, no admin prompt.<br>`TextVN-setup-<version>-windows-x64-machine.exe` — installs for every account on the PC (Program Files, one admin prompt). Recommended on company PCs: once IT installs it, every account types through TSF. The per-user installer and the portable zip still type without admin rights (compatibility mode, keyboard hook). | `TextVN-portable-<version>-windows-x64-*.zip` — unzip and run `TextVN.exe` |
| **Windows 11 ARM64** (Snapdragon, Copilot+ PC) | `TextVN-setup-<version>-windows-arm64.exe` | `TextVN-portable-<version>-windows-arm64-*.zip` |
| **Microsoft Store** | **[TextVN on the Microsoft Store](https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB)** (free, auto-updates, package signed by Microsoft). Or from a terminal: `winget install --id 9NV2R7JNNFGK -s msstore` | — |
| **macOS 13 or later** (Apple Silicon, Intel) | Homebrew: `brew install --cask hunglinhpt/tap/textvn`<br>Or the installer `TextVN-mac-v<version>.pkg` (per-user, no sudo) | `TextVN-macos-universal-v<version>.zip` |
| **Linux — package repositories** (recommended; updates with the system) | Ubuntu 22.04/24.04/26.04, Mint, Pop!_OS: `sudo add-apt-repository -y ppa:hunglinhpt/textvn`, then `sudo apt install -y textvn`<br>Fedora, RHEL/AlmaLinux/Rocky/Oracle 8–10: `sudo dnf copr enable -y hunglinhpt/textvn`, then `sudo dnf install -y textvn` (the RHEL family gets IBus only)<br>openSUSE Tumbleweed/Leap 16, SLES 15 SP7, Debian 12/13: OBS repository `home:hunglinhpt:textvn`, full commands in the [user guide](docs/user-guide.md#linux) | — |
| **Linux x86_64** (IBus or Fcitx5) | `tar xzf TextVN-<version>-linux-x86_64.tar.gz`, then `./install.sh` (your account) or `sudo ./install.sh --system` (whole machine).<br>One package for every distribution (Ubuntu, Debian, Fedora, RHEL 8+, SUSE, Arch), including those without a repository. The AUR package is not released yet. | `./textvn-portable.sh` in the unpacked folder |
| **Linux aarch64** (AWS Graviton, Raspberry Pi 4/5 running a 64-bit OS) | `TextVN-<version>-linux-aarch64.tar.gz`, installed as above | `./textvn-portable.sh` in the unpacked folder |
| **Linux RISC-V 64-bit** (Ubuntu 22.04 or later, Debian 13, openSUSE Tumbleweed) | `TextVN-<version>-linux-riscv64.tar.gz`, installed as above. Tested on an emulated machine only, not yet on a real board. | `./textvn-portable.sh` in the unpacked folder |

Linux: pick the package by what `uname -m` prints (`x86_64`, `aarch64` or `riscv64`). 32-bit operating systems,
Alpine (musl), CentOS/RHEL 7 and WSL cannot use the prebuilt packages; `./install.sh` detects this,
reports an error code and names the right package. Full table: [Choosing the Linux package](docs/user-guide.md#linux).

Everything is on the [Releases](https://github.com/hunglinhpt/TextVN/releases) page. Step-by-step
instructions, uninstalling, and enabling the input method on each system: **[User guide](docs/user-guide.md)**.

On Linux, every release is pushed automatically to Launchpad PPA, Fedora COPR and the openSUSE Build
Service (OBS), so machines that install from a repository get the new version with their system updates.
The tarball runs on RHEL 8/9, SLES 15, Ubuntu 22.04/24.04, Debian 12, Fedora and Arch; its installer
checks for missing packages and other input methods that are running, and asks before installing anything.

> [!NOTE]
> **About signatures.** Every release file has a GPG signature (`.asc`) and a Sigstore signature
> (`.cosign.sig`, `.cosign.cert`); the `SHA256SUMS.txt` list is signed too. How to verify:
> [signing.md](docs/release/signing.md). Windows builds downloaded from GitHub are **not** yet
> Authenticode-signed (waiting for SignPath Foundation approval), so SmartScreen may warn you; the
> Microsoft Store package is signed by Microsoft. The macOS build is **not** yet notarized by Apple
> ([details](docs/release/signing-status-mac.md)): the first time you open it, go to System Settings →
> Privacy & Security → **Open Anyway**.

> [!TIP]
> **Windows 11 Enterprise or 23H2/24H2 and typing does not work?** Some PCs refuse to activate an input
> method registered for a single account only. Open the Control Panel → **Hướng dẫn** (Help) →
> **Cài & bật TSF** (Install & enable TSF) to register again and see the exact reason, or install the
> `-machine.exe` build.

---

## Get started in one minute

1. **Select TextVN as your input method.** Windows: press `Win + Space` and pick TextVN (the installer
   registers it for you). macOS: System Settings → Keyboard → Input Sources → add **TextVN** (under
   Vietnamese). Linux: pick **Vietnamese (TextVN)** with `Super + Space` or in the IBus/Fcitx5 settings.
2. **Toggle Vietnamese** by pressing and releasing **Ctrl + Shift**, as in UniKey. The icon switches
   between **V** (Vietnamese) and **E** (English).
3. **Try it**: `Tieengs Vieetj` → `Tiếng Việt`. Telex is the default; VNI, VIQR and Simple Telex can be
   chosen in the Control Panel.
4. **Turn on Tab suggestions if you want them**: Control Panel → Tùy chọn gõ (Typing options) →
   *Gợi ý hoàn tất từ (Tab / Ctrl+Space)*. This is off by default so Tab keeps doing what it already
   does in your apps.

<p><img src="docs/images/bang-dieu-khien.png" width="602" alt="TextVN Control Panel on Windows"></p>

Opening the Control Panel: on Windows click the TextVN icon in the system tray; on macOS choose
**Cài đặt...** (Settings) in the menu bar; on Linux run `textvn-settings` or choose *Cài đặt TextVN…* in
the IBus/Fcitx5 menu.

---

## Keyboard shortcuts

| Keys | What it does |
|---|---|
| **Ctrl + Shift** (press and release) or **Ctrl + Shift + Space** | Toggle Vietnamese on/off |
| **Esc** while in the middle of a word | Give back exactly the keys you typed (`tieengs` → `tieengs`) |
| **Ctrl** (press and release on its own) | Commit the current word; if it was accented by mistake, restore the original letters (`sỏt` → `sort`) |
| **Tab** | Accept the ghost-text suggestion (when suggestions are on); expand a text shortcut |
| **Ctrl + Space** (macOS: **Option + Space**) | Sentence has mistakes: fix them all. Sentence is correct: suggest the next words, press again for other candidates |
| **Alt + 1…3** | Apply fix 1–3 from the assistant panel |
| **Ctrl + Shift + G** (Windows) | Go through mistakes with the keyboard: ↑/↓ to move, Enter to fix |
| **Ctrl + Z** (macOS: **⌘ + Z**) within 5 seconds | Undo the assistant's automatic fix |
| **Ctrl + Shift + F7** | Check and fix the whole selection (Windows, macOS, Linux). macOS also has right-click → Services → *TextVN — Sửa chính tả & ngữ pháp* with a preview |
| **Ctrl + Shift + F9** | Convert the encoding of, or retype, the selected text |
| **Ctrl + Alt + E** | Open the Emoji panel |
| **`:`** + keyword | Show the emoji list; ↑/↓ to choose, Enter or Tab to insert, Esc to close |
| **Ctrl + Alt + M** · **Ctrl + Shift + M** · **Ctrl + Alt + V** · **Ctrl + Alt + Space** | Math & Science (when on): switch output style, keep math mode on, smart formula paste, open the symbol palette |

---

## Features

### Vietnamese typing

- Input methods: **Telex** (default), **VNI**, **VIQR**, **Simple Telex**. Optional **Quick Telex**:
  `cc` → `ch`, `gg` → `gi`, `nn` → `ng`, `tt` → `th`…
- Put the tone mark anywhere in the word: `tieengs` and `tieesng` both give `tiếng`. Repeat the mark
  key to cancel it: `ass` → `as`.
- **Classic** tone placement (`hòa`, `thủy` — default) or the **new** one (`hoà`, `thuỷ`). Suggestions
  follow the style you choose.
- The `uo` rhyme behaves like UniKey: `luong` stays as typed, `w` turns it into `ươ` (`truowngf` → `trường`).
- Output encodings: Unicode precomposed (default), Unicode decomposed, TCVN3 (ABC), VNI Windows — for
  older documents and fonts.
- Automatic capital letter after `.` `!` `?` and Enter (can be turned off). Accents still work with
  Caps Lock on (`VIEETJ` → `VIỆT`). `DD` → `Đ`.
- Vietnamese is never applied in password fields. In terminals, Tab always belongs to the shell.
- On Windows you can type in the Start search box, Calculator and sandboxed Store apps. MobaXterm,
  PuTTY and X11 windows work without the small box popping up in the corner of the screen.

### Mixing in English

- When you press Space, TextVN checks the word you just typed. If it is not a valid Vietnamese
  syllable, or it is a common English word, you get back exactly the keys you typed: `text`,
  `customer`, `email` stay as they are.
- Words that look like Vietnamese when typed (`cow` / `cơ`) can be added to the **English dictionary**
  in the *Gõ tắt & Từ điển* window. Words on that list are always left alone.
- **Ctrl** pressed on its own: commits the syllable being typed (`tunx` + Ctrl → `tũn`), or turns an
  accidentally accented word back into English (`sỏt` + Ctrl → `sort`).
- Code and Markdown stay intact: `arr[0]`, `- [ ] to-do item`, `--force` and `useState` are left as typed.

### Word and phrase suggestions

Turn on in the Control Panel → *Gợi ý hoàn tất từ (Tab / Ctrl+Space)*. Off by default.

<p><img src="docs/images/goi-y-chu-mo.png" width="733" alt="Typing phát shows a faded triển after the cursor; Tab accepts it"></p>

| You type | Press | Result |
|---|---|---|
| `phát` | Tab | `phát triển`, with ghost text ` phần mềm` — press Tab again to take it |
| `Kính gửi` | Tab | `Kính gửi quý khách hàng`; Ctrl+Space switches to `ban giám đốc`, `quý công ty`… |
| `Cộng hòa` | Tab | `Cộng hòa xã hội chủ nghĩa Việt Nam` |
| `Độc lập` | Tab | `Độc lập - Tự do - Hạnh phúc` |
| `looking forward` | Tab | `looking forward to hearing from you soon` |

- Ghost text is only drawn after the cursor; it never ends up in your document unless you press Tab.
  Keep typing and it disappears.
- While you are in the middle of a Vietnamese syllable, English suggestions are held back, so `gu` does
  not jump to `guys`.
- If nothing fits, Tab does its usual job (indent, next cell). Shift + Tab is never used by TextVN.
- The built-in suggestion data has a 53,962-entry base: 6,669 Vietnamese syllables, 1,941 Vietnamese
  compounds, the 3,346 most common English words, 9,868 English single words, 1,957 English compounds,
  and 30,181 context→phrase pairs (8,792 Vietnamese, 10,224 English, 11,165 English office sentences).
- **Self-learning** (on by default): TextVN remembers the words, phrases and fixes you use, on your
  machine only. It never learns in password fields or terminals. See the numbers or erase what it has
  learned in the *Trợ lý ngữ pháp* (Grammar assistant) box of the Control Panel. The *Dream RSI* line
  shows what share of keystrokes suggestions have saved you.

### Spelling and grammar assistant

On by default in **Chỉ gợi ý** (Suggest only) mode. Change it in the Control Panel → *Trợ lý ngữ pháp →
Chế độ* (Grammar assistant → Mode):

<p><img src="docs/images/tro-ly-ngu-phap.png" width="720" alt="The assistant panel flags 2 issues: chềt to chết and the repeated word họp họp"></p>

| Mode | What it does |
|---|---|
| Tắt (Off) | No checking |
| Chỉ gợi ý (Suggest only) | Pause for about a second: mistakes and fixes are shown, you choose what to fix |
| Tự sửa lỗi an toàn (Safe auto-fix) | Fixes clear-cut mistakes at the end of a sentence; Ctrl+Z within 5 seconds undoes it |

- What it catches: wrong tone marks (`chềt` → `chết`), misplaced tone marks (`nghiã` → `nghĩa`), repeated
  words or 2–4 word phrases, missing or extra spaces around punctuation, a lowercase sentence start,
  double negatives, English `a`/`an` and commonly confused English words, the pronoun `i`, impossible
  dates (`31/02`), amounts with mixed separators (`1.250.00đ`), and the context-dependent mix-ups `s/x`,
  `ch/tr`, `d/gi/r`, `hỏi/ngã` and `l/n`.
- The panel appears right next to the cursor and hides as soon as you keep typing. It does not take
  your keys: Enter still starts a new line, Tab still goes to the app.
- **Check a whole document**: select up to 200,000 characters and press **Ctrl + Shift + F7**. Only
  safe fixes are applied. If the selection changes while the check is running, TextVN cancels instead
  of overwriting the wrong text. On macOS, use right-click → Services if you want to preview and tick
  each change. On Linux, right-click a text file → **TextVN: Kiểm tra & sửa chính tả** to check the whole
  file; the corrected copy is saved next to it (`notes.txt` → `notes.textvn.txt`) and the original is kept.
- Spell checking tries, in order, the operating system's checker, Hunspell dictionaries already on your
  machine (system, Firefox, LibreOffice), then the built-in dictionary. Vietnamese words with accents are
  never checked against an English dictionary.
- Can be turned off per app. The assistant always stays quiet in password fields.

### Emoji

- Type `:` with a keyword (`:cuoi`, `:tim`, `:fire`): a list of up to 8 emoji appears under the cursor, ending with a *🔍 Mở bảng emoji đầy đủ…* (Open full emoji panel) row that opens the whole panel.
  Use ↑/↓ to choose, Enter or Tab to insert, Esc to close, or click with the mouse. A complete `:smile:`
  turns into 😄 on its own.
- The list does not pop up when you type a time (`12:30`), `a:b`, a web address, or in password fields,
  terminals and math formulas. Turn it off with *Gợi ý emoji khi gõ :* (Suggest emoji when typing :)
  under Typing options.
- **Ctrl + Alt + E** or *Bảng Emoji* in the tray menu opens the panel with 1,477 emoji in 8 groups
  (Recent, Smileys, Gestures, Symbols, Nature, Food, Work, Activities). Search in Vietnamese with or
  without accents, or in English. Hover an emoji to see its shortcode and keywords.
- The full shortcode list: [EMOJI_GUIDE.md](docs/EMOJI_GUIDE.md).

<p><img src="docs/images/emoji-khi-go.png" width="733" alt="Typing :pa opens the emoji list with 🎉 :party: first"> <img src="docs/images/bang-emoji.png" width="410" alt="The Emoji panel opened with Ctrl+Alt+E"></p>

### Shortcuts and your own dictionary

Control Panel → **Gõ tắt & Từ điển...** opens one window with two tabs:

<p><img src="docs/images/go-tat.png" width="602" alt="The Gõ tắt & Từ điển (Shortcuts & Dictionary) window, Shortcuts tab"></p>

- **Gõ tắt** (Text shortcuts): one `shortcut = text` per line, for example `hd = hợp đồng`. Type the
  shortcut and press Tab (or Space, your choice) to expand it. The expansion follows the case you type:
  `hd` → `hợp đồng`, `Hd` → `Hợp đồng`, `HD` → `HỢP ĐỒNG`. Shortcuts can also work while Vietnamese is off.
- **Từ điển EN** (English dictionary): one English word per line that is always kept as typed (`text`,
  `cow`, `API`).

### Office helpers

| You type | Result |
|---|---|
| `=15450000d` + Tab | `15.450.000 đồng` |
| `=15000000bc` + Tab | `Mười lăm triệu đồng chẵn` (amount in words) |
| `=sum(a1:a10)` at the start of an Excel cell | The formula is kept, no accents added |
| `ch]a`, `h[n` (Telex) | `chưa`, `hơn` — while `arr[0]` and `[tôi]` keep their brackets |
| `Hà Nội -- TP.HCM` | `Hà Nội — TP.HCM` (`--force` in a command stays as is) |
| `bổ xung`, `xử dụng`, `sát nhập` | The assistant suggests `bổ sung`, `sử dụng`, `sáp nhập` |

### Math, physics and chemistry

Off by default. Turn on in the Control Panel → *Math & Science*, or from the tray menu. While it is off,
normal typing does not change at all.

- The `` ` `` key opens symbols: `` `a `` → `α`, `` `/ `` → `\frac{}{}` with the cursor already inside.
- Subscripts and superscripts: `x^2` → `x²`, `H2SO4` → `H₂SO₄`, `SO4^2-` → `SO₄²⁻`.
- Commands with Vietnamese names: `\can`, `\phanso`, `\tichphan`, `\h2o`.
- Quick calculation: `=0.1+0.2=` → `0.3`.
- Inside `$...$` or a LaTeX math environment, Vietnamese pauses by itself; inside `\text{...}` you type
  Vietnamese as usual.
- **Ctrl + Alt + V** pastes a formula and converts between LaTeX, MathML (Word), Unicode and Typst.

Details: [MATH_SCIENCE_GUIDE.md](docs/MATH_SCIENCE_GUIDE.md).

### When something goes wrong

- Control Panel → **Hướng dẫn** (Help) → **Chẩn đoán & xuất log** (Diagnose & export log): TextVN
  checks your machine, looks for other input methods running at the same time (UniKey, EVKey, OpenKey,
  Microsoft Vietnamese Telex, `ibus-unikey`, `bamboo`…) and saves a ZIP file you can attach to a bug
  report. The file hides your user name and contains nothing you typed.
- *Chẩn đoán & xuất log...* is also right in the tray menu (Windows) and the menu bar (macOS).
- From the command line: `textvn-cli doctor` (Windows), `textvn doctor` (Linux).
- Error codes and what to do in each case: [TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md).

---

## Privacy

- TextVN does not connect to the network. The core is checked automatically to make sure it contains
  no network calls.
- It does not record your keystrokes or your text, not even in diagnostic logs.
- Self-learning data (words and fix pairs) lives only in the configuration file on your machine. You
  can erase it at any time.
- Password fields are always skipped.
- The source is open for anyone to inspect. Privacy policy: [PRIVACY_POLICY.txt](PRIVACY_POLICY.txt).

---

## For organisations

- **Silent mass install**: the all-users installer on Windows (Intune, SCCM, Group Policy), the `.pkg` on
  macOS (Jamf, Kandji), the system-wide install command on Linux (Ansible, Puppet).
- **One policy file for the whole company**: IT places `policy.json` on each machine to **lock** some
  options (for example always Telex, self-learning off) or to set **defaults** that staff can still change.
  Locked options are greyed out in the Control Panel with the note *Do quản trị viên thiết lập*
  (Set by your administrator). If the file is broken, TextVN ignores it and keeps working, so nobody
  loses their keyboard.
- **No server, nothing sent anywhere**: the policy is just a file on the machine, read when the input
  method starts.
- Check each machine with `doctor`: it reports whether the policy file is valid and which options are locked.

<p><img src="docs/images/chinh-sach-khoa.png" width="602" alt="Control Panel when the company locks typing method, emoji suggestions, assistant and self-learning"></p>

Full guide with commands for each tool: [docs/enterprise-deployment.md](docs/enterprise-deployment.md).

---

## Measured quality

Every release is measured on the same set of test sentences, and a release that makes a number worse is
not shipped. In 0.2.125: suggestions save **12.5%** of keystrokes (13.8% for Vietnamese, 9.9% for
English); **40.1%** of the ghost text shown is correct; the assistant catches **98.0%** of the sample
mistakes and flags **0** correct sentences.

<details>
<summary>Per-release numbers (generated by <code>cargo xtask quality-trend</code>)</summary>

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.103 | 0.2.104 | 0.2.105 | 0.2.111 | 0.2.125 |
|---|---|---|---|---|---|---|---|---|
| Overall KSR — % keystrokes saved / baseline (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 12.5% ↑ | 12.5% · n/a (corpus đổi) | 12.5% · n/a (corpus đổi) | 12.5% → |
| Vietnamese KSR — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 13.8% ↑ | 13.8% · n/a (corpus đổi) | 13.8% · n/a (corpus đổi) | 13.8% → |
| English KSR — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 9.9% ↑ | 9.9% · n/a (corpus đổi) | 9.9% · n/a (corpus đổi) | 9.9% → |
| Ghost-text precision — % good (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 40.1% ↑ | 40.1% · n/a (corpus đổi) | 40.1% · n/a (corpus đổi) | 40.1% → |
| Ghost-text noise — count + per 100 baseline keys (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 890 (9.4/100) ↑ | 890 (9.4/100) · n/a (corpus đổi) | 890 (9.4/100) · n/a (corpus đổi) | 890 (9.4/100) → |
| Suggestion accepts — count (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 549 ↑ | 549 · n/a (corpus đổi) | 549 · n/a (corpus đổi) | 549 → |
| Grammar assistant — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 98.0% ↑ | 98.0% → | 98.0% → | 98.0% → |
| Grammar assistant — FP on clean sentences (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Fixed error codes — count (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 284 ↑ | 289 ↑ | 293 ↑ | 315 ↑ | 380 ↑ |
| Regression debt — count (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Eval-set leaks — count (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |

Note: `↑` better · `↓` worse · `→` flat vs the previous column (percent rows: relative change < 0.5%; count rows: equal value) · `⚠` KPI failing the gate on the newest release · `—` KPI missing in that release (schema evolution) · a cell marked `n/a (corpus đổi)` means the adjacent releases have different `eval_hash` (cell markers are shared verbatim across both tables for strict 1:1). % KSR = keystrokes saved / baseline keystrokes; precision = good ghost suggestions / shown; recall = detected errors / total corpus errors.

Corpus note: `eval_hash` differs between adjacent releases — cells marked `n/a (corpus đổi)` are not comparable (a new eval corpus means a new Dream RSI baseline).

Hidden 22 releases without an outstanding difference (BIZ-4 — percent rows changed < 1 point, count rows < 10%, FP/debt/leaks and eval corpus unchanged; `cargo xtask quality-trend --all` shows every release): 0.2.99, 0.2.100, 0.2.101, 0.2.102, 0.2.106, 0.2.107, 0.2.108, 0.2.109, 0.2.110, 0.2.112, 0.2.113, 0.2.114, 0.2.115, 0.2.116, 0.2.117, 0.2.118, 0.2.119, 0.2.120, 0.2.121, 0.2.122, 0.2.123, 0.2.124. Arrows compare with the previous shown column.

</details>

---

## Platform support

| Platform | Status |
|---|---|
| Windows 10 (1507 or later), Windows 11 x64 | Release candidate. Available on the Microsoft Store. Real typing through TSF is tested automatically for the installer, the portable build and the MSIX package. Not yet Authenticode-signed. |
| Windows 11 ARM64 | Release candidate. The input method loads in native ARM64 apps and in emulated x64 apps. ARM CI machines cannot send real keystrokes, so typing on ARM is only tested indirectly. |
| macOS 13 or later (Apple Silicon, Intel) | Release candidate. The input method, menu bar app and `.pkg` installer are built and tested in CI. Not yet notarized. |
| Linux x86_64 (IBus, Fcitx5; X11 and Wayland) | Release candidate. Installation and real typing are tested in CI on RHEL 8/9, SLES 15, Ubuntu 22.04/24.04, Debian 12, Fedora and Arch. |
| Linux aarch64 | Release candidate. Installation is tested on 13 ARM64 distributions. |

Test results for each release: [build-release-report.md](docs/release/build-release-report.md).

---

## Recent releases

| Version | What's new |
|---|---|
| [0.2.125](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.125) | Windows: the first time you open the Emoji panel, or the list shown when you type `:`, in a 32-bit app, it appears at once and the app no longer freezes for 0.5 to 1.7 seconds; TextVN now works right after a silent machine-wide install; in chat boxes in Edge and Chrome, typing on right after Enter keeps your first letters. On all three systems, clicking elsewhere and typing no longer uses the old sentence. |
| [0.2.124](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.124) | Linux: a package for 64-bit RISC-V machines (Ubuntu 22.04 or later, Debian 13, openSUSE Tumbleweed) with IBus, Fcitx5 and the settings window. Assistant: the panel no longer goes missing now and then in longer sentences. Windows: Ctrl + Alt + E opens the Emoji panel in classic Notepad and Notepad++ too. |
| [0.2.123](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.123) | Windows: one press of Enter sends your message in Teams, Zalo and browsers; the Assistant panel appears even when you stop right after the last letter and no longer closes too early; picking a suggestion, Ctrl+Space and Ctrl+Z work in classic Notepad and other older apps. |
| [0.2.122](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.122) | Windows: the Assistant panel appears again on computers without administrator rights; the Emoji panel opens, scrolls and switches groups without freezing and works from the keyboard. |
| [0.2.121](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.121) | macOS, Linux: a setting you just changed in the Control Panel no longer reverts when the input method saves what it learned at the same moment (for example, turning on text shortcuts while Vietnamese is off, yet `vn` + Tab still gave `vn`). |
| [0.2.120](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.120) | Linux: install from the distribution package repositories and update with the system — a PPA for Ubuntu 22.04 and newer, COPR for Fedora and RHEL/AlmaLinux/Rocky/Oracle 8–10, OBS for openSUSE, SLES 15 SP7 and Debian 12/13. |
| [0.2.119](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.119) | Windows: typing right after Ctrl+Shift follows the new mode from the first letter, even while the tray icon is slow to update. |
| [0.2.118](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.118) | Windows without administrator rights (company PCs): the portable build and the per-user installer type in compatibility mode (keyboard hook); administrator accounts get one UAC prompt to copy the input method to Program Files and use TSF. Compatibility mode fixes the well-known hook input method bugs: clicking mid-word, Chrome/Excel suggestions giving `dđ`, losing the hook on a slow PC, dead keys, games and single-letter shortcuts. Linux: a table for picking the package by `uname -m`; a wrong package (other CPU, 32-bit OS, musl, old glibc, a Mac or Windows PC, WSL) is reported with its own error code and the right package name. |
| [0.2.117](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.117) | Ctrl+Shift+F7 checks and fixes the whole selection on macOS and Linux Wayland, like Windows and Linux IBus/Fcitx5. Linux: right-click a text file to check the whole file; the corrected copy is saved next to the original. The `.deb` package recommends `libenchant-2-2` and `hunspell-vi`, and the AUR package adds `enchant`, so the Assistant uses the system dictionary. |
| [0.2.116](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.116) | Electron and Chromium desktop apps (Antigravity, Claude Desktop…) send messages on the first Enter press and preserve AltGr; Windows typing hot-path latency is reduced. The inline `:` emoji popup reopens cleanly after `Esc`/`Enter`/`Tab`; multi-pick works on macOS and Linux GTK; macOS unlock input restoration, CLI profile switching, FFI boundary guards and installer path handling are hardened across all 3 operating systems. |
| [0.2.115](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.115) | Company defaults and locks show correctly in the Control Panel and apply to sandboxed apps too; on Windows an ordinary user can no longer switch the policy off. The internal channel between the tray and the input method is sturdier: a frozen app no longer holds up the shutdown notice. |
| [0.2.114](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.114) | In browsers and chat apps (Chrome, Edge, Zalo, Teams, Discord, Slack…), pressing Enter right after typing a word sends the message at once instead of needing two presses; Shift+Enter still starts a new line. |
| [0.2.113](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.113) | Locking the screen and unlocking no longer loses the input method: TextVN selects TextVN VI or TextVN EN again (Windows, macOS), and does not force it if you were on another keyboard. |
| [0.2.112](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.112) | The emoji list shown when typing `:` now ends with an *Open full emoji panel…* row (removes what you typed and opens the whole Emoji panel; Windows, Linux, macOS). The Windows tray waits for apps to call it instead of asking constantly: with 30 apps open and nobody typing, the tray uses 0 ms of CPU. The Linux Settings window uses one source for GTK4 and GTK3. |
| [0.2.111](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.111) | The Defaults button removes options from the file instead of writing TextVN's own defaults, so company defaults apply again after pressing it. More than 200 pieces of interface text (guide, button tooltips, menus, diagnostics, Emoji panel, notices) moved to one shared catalogue, identical on all three systems. macOS checks shortcut entries with the same rule as Windows and Linux. |
| [0.2.110](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.110) | Company defaults apply on Windows and macOS: TextVN saves only the options a user changes. The diagnostic bundle adds the company policy and the monitor list; the macOS report matches Windows/Linux. The Linux input method notices every configuration change. Control Panel labels come from one shared source on all three systems. |
| [0.2.109](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.109) | Admin policy for organisations: one `policy.json` locks options or sets defaults on every machine, locked options are greyed out, `doctor` lists them; deployment guide for Intune, SCCM, Group Policy, Jamf, Ansible. The Emoji panel, the `:` list and the assistant panel have the right size on PCs with two monitors at different scaling. Emoji English captions use the standard name. The README and user guide include screenshots. |
| [0.2.108](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.108) | Emoji search with Vietnamese keywords works again for every emoji (83 could not be found in 0.2.107, such as `:diem` → 🛫). Emoji panel captions show phrases and no longer repeat words. The tray wakes up 2.5 times less often while idle; on multi-user machines it no longer retries non-stop. About 650 lines of unused code removed. |
| [0.2.107](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.107) | The `:` emoji list no longer appears far from where you type in Teams, Edge and Electron apps. 758 numbered shortcodes such as `:animal101:` now have real names (`:giraffe:`, `:water_buffalo:`); `:dog:` is 🐕; `:(` suggests a sad face. The README, CHANGELOG, user guide and troubleshooting guide were rewritten. |
| [0.2.106](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.106) | Fixes eight UI problems in 0.2.105: Control Panel buttons are evenly sized and no longer lose the "&" character; the "Gõ tắt & Từ điển" window shows both tabs; the Emoji panel opens faster and its caption moved to a line below the grid so it is no longer cut off; the tray menu has a single Emoji panel entry; picking an emoji in the `:` list closes the list right away. |
| [0.2.105](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.105) | Typing `:` shows a list of emoji under the cursor. The full Emoji panel is available on all three systems. Text shortcuts and the English dictionary share one window with two tabs. The assistant shows suggestions at the pace you type. |
| [0.2.104](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.104) | Much more accurate suggestions: 40% of ghost text is correct (was 18%), the 2–4 word phrases you use are learned, keystroke savings rise from 7.3% to 12.5%. The assistant now recognises `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã` and `l/n` mix-ups and catches 98% of sample mistakes. Hunspell dictionaries already on your machine are used. The emoji catalogue grows to 1,477. |
| [0.2.103](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.103) | Select a whole document and press Ctrl+Shift+F7 to check and fix spelling and grammar, on all three systems (macOS through the Services menu). |
| [0.2.102](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.102) | All three systems run the same key-processing layer; the old typing code is gone. Windows saves what it learns. Ctrl+Shift switches V/E correctly in Word and WordPad. |
| [0.2.101](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.101) | The typing core no longer allocates memory while handling keys. Turning the assistant off in the tray works on Linux. The Wayland input method reads your settings correctly. |
| [0.2.100](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.100) | Windows moves to the key-processing layer shared with Linux and macOS. The grammar assistant works on Linux Wayland. |
| [0.2.99](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.99) | Linux and macOS move to the shared key-processing layer: ghost text, the assistant panel, undo and spell checking behave the same on both. |
| [0.2.98](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.98) | The grammar assistant uses one shared source for all three systems. Auto-fix fixed on macOS and Fcitx5. Typing on Wayland through the input-method protocol. |
| [0.2.97](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.97) | First release for Windows ARM64 and Linux aarch64. Ghost text appears about 100 times faster. |
| [Older releases](CHANGELOG.md) | See the CHANGELOG |

---

## Build from source

```powershell
# Windows: requires Rust stable, Visual Studio 2022 Build Tools (C++) and Inno Setup 6.5+
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-release.ps1 -BuildInstaller -MachineInstaller
```

```bash
# macOS 13+: requires Xcode Command Line Tools 15+ and rustup targets aarch64-apple-darwin, x86_64-apple-darwin
cd adapters/macos-imk
./build-rust.sh                   # build the engine, Swift code and TextVN-IM.app
./build-rust.sh --lib-only        # only build libtextvn_ffi.a (for swift test)
./build-rust.sh --release         # optimised release build

# Packaging (run from the repository root)
scripts/build-macos.sh            # universal zip
scripts/package-macos-pkg.sh      # per-user .pkg installer
```

```bash
# Linux (Ubuntu/Debian, Fedora, Arch)
scripts/install_linux.sh          # build and install for the current account
scripts/build-linux.sh            # create the release tarball
```

Architecture, running the tests, coding standards and the release process: [Developer guide](docs/developer-guide.md).
Cleaning the `target/` folder: `scripts/clean-target.ps1` (see [CONTRIBUTING.md](CONTRIBUTING.md)).

---

## Project layout

```
core/              Typing core (Rust) — no I/O, no OS dependencies
session/           Shared coordination layer: toggle key, ghost text, assistant, emoji
config/  ffi/      config.v1 configuration · C interface for the adapters
adapters/          windows-tsf · windows-hook (compatibility mode) · windows-ui (shared drawing code)
                   macos-imk · macos-app (SwiftUI menu bar) · macos-tap
                   linux-ibus · linux-fcitx5 · linux-common · linux-settings (GTK4/GTK3)
tray/  cli/        Windows system tray and Control Panel · textvn-cli (registration, diagnostics)
corpus/            230+ *.keys typing scripts run in CI
installer/  packaging/  scripts/    Inno Setup, MSIX, PKGBUILD, Homebrew Cask, Debian PPA
docs/              Design documents, specifications, release process
```

---

## Contributing and license

- Want to contribute? Read [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).
- When reporting a typing bug, please include: the keys you pressed, the text you got, the text you
  expected, the app name and the operating system version. Questions:
  [Discussions](https://github.com/hunglinhpt/TextVN/discussions) · bugs:
  [Issues](https://github.com/hunglinhpt/TextVN/issues).
- **License**: [GPL-3.0-or-later](LICENSE), (C) 2026 **Bui Hung Linh - LinhBH.CoM**. Under the additional
  terms in Section 7 of GPL v3 (bilingual text in [LICENSE](LICENSE)), any product that uses TextVN code,
  in whole or in part, must keep the attribution **"Based on TextVN by Bui Hung Linh — https://github.com/hunglinhpt/TextVN"**
  in its about screen and documentation ([NOTICE](NOTICE)), mark itself as a modified version, and not use
  the TextVN name or logo as its own brand. Dependency licences are checked with [`deny.toml`](deny.toml);
  third-party components keep their own licences (`REUSE.toml`, `LICENSES/`).
