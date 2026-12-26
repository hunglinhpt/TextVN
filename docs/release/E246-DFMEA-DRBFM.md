<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E246: ứng dụng GTK trên Linux đang chậm, chữ gõ ngay sau Enter dính vào tin trước (2026-12-26, issue #494)

Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

**Nghiệp vụ.** Chữ gõ sau Enter luôn thuộc tin sau, dấu cách luôn đứng đúng chỗ, dù ứng dụng xử lý chậm tới đâu. Luật này đã
có trên Windows (E219, E232, E241), nay áp cho Linux với cả IBus và Fcitx5.

**5 Why.** (1) Tin đầu đi thành `chào bạnĐi học`. (2) Trang nhận Enter khi chữ `Đ` của tin sau đang soạn nên bỏ qua Enter.
(3) Module GTK nhận mọi phím, hỏi bộ gõ, rồi đặt phím không dùng tới vào cuối hàng đợi của ứng dụng; chữ của bộ gõ thì tới
thẳng. (4) Khi ứng dụng đứng một nhịp, phím kế đã nằm sẵn trong hàng đợi nên vượt lên trước Enter; bộ gõ coi như Enter đã được
xử lý ngay khi trả lời. (5) Luật giữ phím sau Enter chỉ viết cho Windows, và bài gõ Linux không có ca ứng dụng đứng, nên lỗi
chỉ lộ khi máy CI tình cờ chậm.
**1 How.** Bài gõ thật tạm dừng trình duyệt đúng lúc bấm Enter, chạy ở mỗi lần đẩy mã cho Chrome, Edge, Firefox với cả IBus và
Fcitx5.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Chữ tin sau vượt trước Enter | gửi sai nội dung | 8 | 2 | 1 | 16 | giữ phím mở từ sau Enter; ca `letter` |
| Chữ sau vượt trước dấu cách | mất dấu cách | 6 | 2 | 1 | 12 | giữ phím mở từ sau mọi phím vừa trả; ca `line` |
| Giao phím khi ô chat đã bỏ con trỏ | mất chữ | 8 | 2 | 1 | 16 | chờ con trỏ trở lại, tối đa 300 ms; ca `ô chat trả con trỏ khi đang giữ phím` |
| Hàng đợi đầy (128 phím) | mất chữ | 8 | 1 | 1 | 8 | đầy thì giao hết ngay; test biên |
| Phím sau đi vòng qua phím đang giữ | đảo chữ | 8 | 1 | 1 | 8 | còn phím đang giữ thì mọi phím sau xếp hàng |
| Giữ phím quá lâu | chữ hiện chậm | 3 | 2 | 1 | 6 | chỉ giữ phím tới trong 40 ms sau Enter, 15 ms sau phím khác |
| Phím gõ dở rơi vào ô mật khẩu | lộ chữ | 9 | 1 | 2 | 18 | con trỏ đã sang ô mật khẩu thì bỏ phím đang giữ |

**DRBFM.** Lõi gõ, Windows, macOS không đổi. Nhịp gõ thường không bị giữ vì phím tới sau Enter hơn 40 ms. Chế độ tiếng Anh, ô
mật khẩu, phím tắt có Ctrl, Alt, Super và lúc bảng Trợ lý hay Emoji đang mở đi đường cũ. Phím bộ gõ không dùng khi giao lại
được gửi cho ứng dụng đủ nhấn và nhả với mã phím thật. Không ghi nội dung phím (G8).

**Đo trên Ubuntu 24.04, X11, trình duyệt bị tạm dừng lúc bấm Enter (`scripts/e2e-desktop.sh`, 24 ca mỗi khung bộ gõ).**

| Bản | IBus | Fcitx5 |
|---|---|---|
| 0.2.127 | hỏng 20/24 | hỏng 16/24 |
| có E246 | đạt 24/24 | đạt 24/24 |

**Giới hạn.** Nếu ô nhập mất con trỏ quá 300 ms trong lúc bộ gõ đang giữ phím thì các phím đó bị bỏ, vì không còn ô nào nhận.
Microsoft Edge đo trên CI (đạt 24/24). Chưa đo trên phiên Wayland thật với ứng dụng đứng; ở đó bộ gõ vẫn giữ phím như trên.
