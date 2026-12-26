<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E242, E243, E244: bản mới tự gỡ bản cũ rồi cài (2026-12-26, issue #487, #488, #489)

Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

**Nghiệp vụ (chủ repo 2026-12-26).** Máy đã có bản TextVN cũ thì cài bản mới sẽ gỡ bản cũ và cài bản mới, trên cả ba hệ điều
hành, kể cả khi bản cũ được cài theo cách khác. Cấu hình, gõ tắt, macro và dữ liệu đã học được giữ nguyên.

| Luật | Nơi thực thi | Nội dung |
|---|---|---|
| UPG-01 | `packaging/linux/install.sh`, `textvn-common.sh` | tarball gỡ gói hoặc tarball ở phạm vi còn lại |
| UPG-02 | `debian/preinst`, `%pre` của `textvn.spec` | gói gỡ tarball đã chép vào `/usr` |
| UPG-03 | `packaging/macos/pkg-scripts/preinstall`, `scripts/install_macos.sh` | gỡ bản ở phạm vi còn lại |
| UPG-04 | `installer/windows/TextVN-setup.iss`, `tray/src/store_win.rs` | Setup gỡ bản Store, bản per-user, thay bản giải nén; Store gỡ bản per-user |

**5 Why.** (1) Cài bản mới xong vẫn gõ bằng bản cũ. (2) Bản cũ còn trên máy, vẫn đăng ký và tự khởi động. (3) Bộ cài chỉ dọn bản
nằm đúng chỗ của nó. (4) Mỗi kênh cài được làm và thử riêng. (5) Không có luật chung nào nói rằng máy chỉ được có một bản.
**1 How.** Bốn luật UPG ở trên, mỗi luật có bài thử cài bản cũ thật rồi cài bản mới, chạy trên CI của từng hệ điều hành.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Mất cấu hình khi gỡ bản cũ | mất gõ tắt, macro | 9 | 1 | 1 | 9 | không gọi `--purge`; mọi bài thử kiểm tệp cấu hình còn nguyên |
| Gỡ bản cũ xong mà bản mới cài lỗi | không còn bộ gõ | 9 | 2 | 3 | 54 | Linux chép bản mới xong mới gỡ (trừ gói cùng `/usr`, phải gỡ trước); macOS và Windows gỡ ngay trước bước chép, sau khi bộ cài đã qua các bước kiểm; lỗi thì chạy lại bộ cài, cấu hình còn nguyên |
| Root xoá theo đường dẫn người dùng đặt được | leo thang đặc quyền | 9 | 1 | 2 | 18 | việc trong HOME chạy bằng quyền chủ HOME; Setup chạy bằng token người dùng gốc |
| Chạy lệnh lạ ghi trong HKCU | chạy mã lạ | 8 | 1 | 1 | 8 | chỉ nhận `uninsNNN.exe`, không đối số, quyền của chính người dùng; test `upg04_uninstall_string_chi_nhan_bo_go_setup` |
| Tắt nhầm bản khác người dùng cố ý giữ | mất bản đang dùng | 5 | 2 | 1 | 10 | chỉ thay bản đang đăng ký; `--keep-old`, `--prefix`; test R2-105 |
| Xoá tệp riêng trong thư mục giải nén | mất dữ liệu | 9 | 1 | 1 | 9 | không xoá thư mục giải nén |
| Không có quyền quản trị | cài không được | 7 | 3 | 1 | 21 | cảnh báo kèm lệnh gỡ, vẫn cài xong |
| Gỡ gói kéo theo gói khác | hỏng máy người dùng | 8 | 1 | 1 | 8 | `dpkg -r`, `rpm -e`, `pacman -R`; không dùng autoremove |

**DRBFM.** Cài đè cùng chỗ đi đường cũ. Bộ cài Windows cho tài khoản không thấy dấu hiệu bản cũ thì không mở PowerShell, nên bài kiểm
của Microsoft Store không đổi. Cài ở chế độ im lặng không hỏi gì thêm. Gói deb/rpm không đụng HOME của người dùng, chỉ in lệnh gỡ.

**Giới hạn.** Bản Store không gỡ được bản cài cho cả máy vì không xin quyền quản trị. Bản cài cho cả máy trên Windows chỉ gỡ bản
của tài khoản đang cài, không gỡ bản của tài khoản khác trên cùng máy. Trường hợp IT nhập mật khẩu tài khoản quản trị khác được
thử bằng bộ gỡ mô phỏng, chưa thử với hai tài khoản thật. Bản chép ở `%ProgramFiles%\TextVN-PortableTSF` được để lại vì tài khoản
khác trên máy có thể còn dùng.

## E245: bài mô phỏng Store bỏ qua bước gỡ (issue #492)

**5 Why.** (1) Bài thử gói Store đỏ vì máy còn bản TextVN khác. (2) Bước mô phỏng Store cài xong không gỡ. (3) Điều kiện gỡ luôn sai
vì thiếu `UninstallString`. (4) Bước bị bỏ qua không in gì. (5) Không có luật nào bắt bước kiểm phải đỏ khi thiếu dữ liệu.
**1 How.** Thiếu dữ liệu để gỡ thì bài kiểm đỏ. Rủi ro: S 3, O 1, D 1, RPN 3. **DRBFM.** Chỉ đổi bài kiểm, gói phát hành không đổi.
