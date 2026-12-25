<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E241: ứng dụng Qt đang chậm, chữ gõ ngay sau Enter dính vào tin trước (2026-12-26, issue #486)

Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

**Nghiệp vụ.** Chữ gõ sau Enter luôn thuộc tin sau, dù ứng dụng xử lý chậm tới đâu. Luật này đã có cho Chrome, Edge, Zalo
(E219, E232), nay áp cho cả ứng dụng Qt.

**5 Why.** (1) Tin đầu đi thành `chào bạnĐi học`. (2) Ứng dụng nhận chữ `Đi học` trước Enter. (3) Qt cất phím bấm vào hàng đợi
riêng, còn chữ của bộ gõ thì nhận ngay. (4) Bộ gõ chỉ bảo đảm Enter đứng trước trong hàng đợi của Windows, không biết Qt còn
một hàng đợi nữa. (5) Bài gõ Qt không có ca gõ dồn, nên lỗi chỉ lộ khi máy CI tình cờ đứng 1 giây.
**1 How.** Ca gõ dồn hai tin và ba tin trong ứng dụng Qt thật chạy ở mỗi lần đẩy mã.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Chữ tin sau vượt trước Enter | gửi sai nội dung | 8 | 2 | 1 | 16 | giữ phím sau Enter; ca `nextburst`, `next3` |
| Phím bị nuốt vì hết khoảng giữ giữa hai pha | mất chữ | 8 | 1 | 2 | 16 | `claim_for_queue` nhớ phím đã nhận ở pha test |
| Giữ phím quá lâu | chữ hiện chậm | 3 | 2 | 1 | 6 | chỉ giữ phím tới trong 40 ms sau Enter, trả sau 80 ms, tối đa 300 ms |
| Nhầm cửa sổ khác là Qt | giữ phím không cần | 2 | 1 | 1 | 2 | khớp `Qt<số>QWindow…`, test P/N/B |
| Nhiều Enter dồn liên tiếp | tin thứ ba dính tin thứ hai | 8 | 1 | 1 | 8 | mỗi lượt chỉ giao tới một Enter (`batch_len`) |

**DRBFM.** Chrome, Edge, Firefox, Notepad và ứng dụng khác đi đường cũ: `batch_len` giao hết một lượt khi không phải Qt. Phím
tắt có Ctrl vẫn trả ngay. Nhịp gõ thường không bị giữ vì phím tới sau Enter hơn 40 ms. Không ghi nội dung phím (G8).

**Đo trên Windows Server 2025, PySide6 (run 51856854893).**

| Bản | Hai tin gõ dồn | Ba tin gõ dồn | Các ca Qt khác |
|---|---|---|---|
| 0.2.125 cộng E238, E239 | hỏng 16/16 | hỏng 16/16 | đạt |
| có E241 | đạt 16/16 | đạt 16/16 | đạt |

**Giới hạn.** Đo bằng ứng dụng Qt 6 tối giản, chưa đo trong chính Telegram Desktop.
