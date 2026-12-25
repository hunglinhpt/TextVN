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
| Wayland: compositor đã chốt chữ mà bộ gõ còn giữ | lặp chữ | 7 | 1 | 1 | 7 | Wayland không dùng luật này (`lc_toolkit_reset_kind`); `e2e_ibus` kiểm cả hai loại phiên |
| Bộ gõ đứng trên 60 ms đúng lúc bấm Enter | chữ đầu tin sau nhập vào tin trước | 5 | 1 | 5 | 25 | chưa chặn: thứ tự phím do GTK quyết; không mất chữ |

**DRBFM.** Thêm một kiểu reset vào ABI (`IME_SRESET_TOOLKIT_UNSEEN = 4`), không đổi cấu trúc và không đổi kiểu cũ; Windows
và macOS không gửi kiểu này nên không đổi. Bộ nhớ đối chiếu tối đa 128 byte, cấp phát một lần, không ghi ra nhật ký (G8).
Engine IBus nay đưa năng lực của ứng dụng vào session ngay khi nhận; trước đây phải chờ lần nhận con trỏ kế tiếp nên lần
đầu chuyển sang TextVN thì các việc cần đọc chữ quanh con trỏ chưa chạy.

**Đo.** Firefox 153.9 ESR, IBus 1.5.29, máy đo riêng. Dừng ngẫu nhiên, 60 lượt: trước khi sửa mất chữ 6 lượt, sau khi sửa
0 lượt. Dựng đúng thứ tự lỗi: bản 0.2.125 hỏng 4/4, bản sửa đạt 4/4. Fcitx5 tự chốt khi reset nên không gặp lỗi này.

# E239: bài gõ thật trên Windows đỏ khi chính ứng dụng đứng hình (2026-12-25)

**Kết luận.** Phần Firefox không phải lỗi bộ gõ. Firefox vừa mở trên máy CI có lúc đứng luồng giao diện nhiều giây: luồng đó
chờ một khoá mà một luồng khác của Firefox đang giữ trong lúc ghi ổ đĩa, đúng khi Windows Update và Defender chạy nền. Phím vẫn
nằm trong hàng đợi, bài kiểm hết hạn trước khi Firefox xử lý.

**Đo trên Windows Server 2025.**

| Lượt chạy | Có TextVN | Kết quả |
|---|---|---|
| 51841184980, 12 máy | có | 8 máy đỏ; Firefox đứng tới 20,2 giây; 79 ngăn xếp lúc đứng, không ngăn xếp nào có mã TextVN |
| 51843139756, 4 máy, 180 lần mở | không | 20 lần đứng từ 3,7 đến 13,0 giây; 4/4 ngăn xếp đầy đủ cho thấy một luồng Firefox đang ghi đĩa |

**Phần Notepad của issue #483 chưa rõ nguyên nhân.** Luồng giao diện của Notepad đứng khoảng 5,1 giây ngay sau cú bấm chuột,
nên bảng Trợ lý đóng muộn chừng đó. Đây không phải E229 (bảng bỏ lỡ cú bấm): bảng đóng đúng khi luồng chạy lại. Gõ lặp hơn
1.000 ca trên 17 máy, có máy bị ép ghi đĩa liên tục, không gặp lại. Nhật ký cũ chỉ đo việc xử lý phím, nên chưa loại được
hẳn bộ gõ; nay đo thêm hẹn giờ, bảng nổi và bấm chuột, lần sau gặp sẽ biết ngay do ai.

**5 Why.** (1) Tin không đi trong 10 giây. (2) Firefox chưa xử lý phím nào. (3) Luồng giao diện của Firefox đứng. (4) Firefox chờ
ổ đĩa của máy CI. (5) Bài kiểm tính hạn theo đồng hồ, coi "ứng dụng đứng" như "bộ gõ nuốt phím".
**1 How.** Hạn chỉ tính lúc ứng dụng còn trả lời, và bài kiểm luôn xét riêng thời gian của bộ gõ.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Ứng dụng đứng, bài kiểm kết luận sớm | đỏ oan, tốn công điều tra | 3 | 5 | 1 | 15 | `Wait-App` không tính lúc đứng, tối đa 60 giây |
| Bộ gõ làm ứng dụng đứng mà bài kiểm bỏ qua | lọt lỗi thật | 8 | 2 | 2 | 32 | việc của bộ gõ từ 500 ms (dòng `slow`) vẫn đỏ ở Notepad, Edge, Chrome; đo cả hẹn giờ, bảng nổi, bấm chuột |
| Bộ gõ nuốt phím | lọt lỗi thật | 8 | 1 | 1 | 8 | không đổi: ứng dụng trả lời mà quá hạn thì đỏ, không gõ lại |
| Bộ gõ khoá chết luồng giao diện | treo ứng dụng | 9 | 1 | 1 | 9 | đứng quá 60 giây thì đỏ |

**DRBFM.** Sản phẩm chỉ thêm phép đo vào nhật ký chẩn đoán, mặc định tắt, chỉ ghi tên việc và số mili giây (G8). Luật gõ và
giao diện không đổi.

# E240: bài gõ trong Chrome đỏ vì có hai cửa sổ cùng lúc (2026-12-26, issue #485)

**Kết luận.** Lỗi của bài kiểm, không phải của bộ gõ. Chrome mở lâu hơn 30 giây nên bài kiểm mở thêm một Chrome khác, cửa sổ cũ
hiện ra sau đó và giành bàn phím.

**Đo trên Windows Server 2025 (run 51852522561).** Rút ngắn hạn mở để buộc phải mở lại.

| Bài kiểm | Máy | Số lần mở lại | Kết quả |
|---|---|---|---|
| cũ | 3 | 6 + 7 + 7 | 3/3 máy đỏ, đúng dấu hiệu `sent=0 [] box=[]` |
| sửa | 3 | 10 + 4 + 8 | 3/3 máy đạt |
| sửa, hạn mở bình thường | 3 | 0 | 3/3 máy đạt |

**5 Why.** (1) Tin không đi, ô chat trống. (2) Phím không tới ô chat nào. (3) Hai cửa sổ Chrome giành bàn phím. (4) Bài kiểm mở lại
mà không đóng Chrome cũ. (5) Bài kiểm coi "quá 30 giây chưa thấy trang" là "Chrome đã thoát".
**1 How.** Mỗi lúc chỉ có một trình duyệt của bài kiểm: xem tiến trình còn chạy không, và đóng hẳn trước khi mở lại.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Trình duyệt mở chậm | đỏ oan | 3 | 4 | 1 | 12 | chờ tới 60 giây khi tiến trình còn chạy |
| Đóng nhầm trình duyệt khác | hỏng ca khác | 4 | 1 | 2 | 8 | chỉ đóng tiến trình có đường dẫn hồ sơ tạm của chính bài kiểm |
| Bộ gõ nuốt mọi phím | lọt lỗi thật | 8 | 1 | 1 | 8 | mở lại đúng một lần, lần hai vẫn vậy thì đỏ; có phím tới trang mà ô trống thì đỏ ngay |

**DRBFM.** Chỉ đổi bài kiểm và trang thử, sản phẩm không đổi. Bài e2e Linux dùng chung trang, chữ `ready` mất khi có phím đầu tiên
nên các phép so tiêu đề không đổi.
