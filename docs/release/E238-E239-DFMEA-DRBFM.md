<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E238: Firefox trên Linux đang chậm làm mất chữ đầu của từ kế (2026-12-25)

Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

**Nghiệp vụ.** Chữ người dùng đã gõ không bao giờ mất vì ứng dụng xử lý chậm. Khi ứng dụng báo reset mà nó chưa xử lý
xong dấu cách, chữ vừa chốt hoặc Enter gửi trước đó thì từ đang soạn được giữ. Khi ứng dụng đã theo kịp (người dùng bấm
chuột sang chỗ khác) thì reset vẫn làm bộ gõ quên từ như trước.

**5 Why.** (1) `Đi học` ra `Đi ọc`. (2) Bộ gõ quên `h` khi nhận reset. (3) Firefox gửi reset vì con trỏ vừa đổi chỗ do
dấu cách hoặc Enter, nhưng gửi muộn, sau phím `h`. (4) Bộ gõ coi mọi reset là nói về lúc này, trong khi IBus chuyển tin
bất đồng bộ. (5) Bài gõ thật không điều khiển được lúc nào ứng dụng chậm, nên lỗi chỉ lộ ngẫu nhiên.
**1 How.** Bài gõ thật tạm dừng tiến trình trang của Firefox rồi tạm dừng bộ gõ, dựng đúng thứ tự đó ở mỗi lần đẩy mã.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Reset muộn bị coi là reset thật | mất chữ | 8 | 3 | 1 | 24 | `reset_is_late`, ca E238 trong Firefox thật |
| Reset thật (bấm chuột) bị coi là muộn | từ cũ theo con trỏ sang chỗ mới | 7 | 2 | 2 | 28 | chỉ giữ khi ứng dụng chưa xác nhận phần vừa gửi, tối đa 1 giây; ca âm trong `e2e_ibus` |
| Ứng dụng báo chữ quanh con trỏ sai hoặc cũ | giữ hoặc quên nhầm | 5 | 3 | 2 | 30 | chỉ chữ khớp hẳn mới tính là đã theo kịp |
| Ứng dụng không báo chữ quanh con trỏ | không biết nhanh hay chậm | 5 | 3 | 2 | 30 | giữ cách cũ, không đoán |
| Wayland: compositor đã chốt chữ mà bộ gõ còn giữ | lặp chữ | 7 | 1 | 1 | 7 | Wayland không dùng luật này (`lc_toolkit_reset_kind`) |
| Bộ gõ đứng trên 60 ms đúng lúc bấm Enter | chữ đầu tin sau nhập vào tin trước | 5 | 1 | 5 | 25 | chưa chặn: thứ tự phím do GTK quyết; không mất chữ |

**DRBFM.** Thêm một kiểu reset vào ABI (`IME_SRESET_TOOLKIT_UNSEEN = 4`), không đổi cấu trúc và không đổi kiểu cũ; Windows
và macOS không gửi kiểu này nên không đổi. Bộ nhớ đối chiếu tối đa 128 byte, cấp phát một lần, không ghi ra nhật ký (G8).
Engine IBus nay đưa năng lực của ứng dụng vào session ngay khi nhận; trước đây phải chờ lần nhận con trỏ kế tiếp nên lần
đầu chuyển sang TextVN thì các việc cần đọc chữ quanh con trỏ chưa chạy.

**Đo.** Firefox 153.9 ESR, IBus 1.5.29, máy đo riêng. Dừng ngẫu nhiên, 60 lượt: trước khi sửa mất chữ 6 lượt, sau khi sửa
0 lượt. Dựng đúng thứ tự lỗi: bản 0.2.125 hỏng 4/4, bản sửa đạt 4/4. Fcitx5 tự chốt khi reset nên không gặp lỗi này.
