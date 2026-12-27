<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E260, E261: chữ đảo thứ tự sau Enter trong Chrome, và bài gõ Windows tính nhầm lúc máy đứng (2026-12-27, issue #527, #528)

Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

## E260

**Nghiệp vụ.** Chữ gõ sau Enter thuộc tin sau, đúng thứ tự và có dấu, dù trình duyệt trả con trỏ chậm.

**5 Why.** (1) `đi học` gửi thành `di Dhocj`. (2) Chữ `di ` vào ô trước chữ `d` gõ đầu tiên. (3) Bộ gõ đang giữ chữ đầu, còn ba
phím sau trình duyệt nhận thẳng. (4) Ô đã có con trỏ trong trang nhưng Windows chưa được báo, nên không hỏi bộ gõ. (5) Luật giữ
phím chỉ tính phím đi qua bộ gõ, và bài kiểm chưa có trang nào trả con trỏ chậm.
**1 How.** Ca `refocusbusy/next`: trang bận 100 ms rồi mới trả con trỏ, chạy trong Edge và Chrome thật ở mỗi lần đẩy mã.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Phím đi thẳng vượt phím đang giữ | gửi sai nội dung | 8 | 2 | 1 | 16 | xếp vào hàng giữ, gỡ chữ thô rồi gõ lại; ca `refocusbusy/next` |
| Gỡ nhầm chữ của người dùng | mất chữ | 9 | 1 | 1 | 9 | cả dòng phải đúng bằng chữ thô, sai một chữ thì không gỡ; test P/N/B |
| Gõ lại phím mà trang đã dùng làm phím tắt | chữ thừa | 5 | 1 | 2 | 10 | không thấy chữ thô trong ô thì bỏ phím đó, như trước nay |
| Chờ quá lâu | chữ hiện chậm | 3 | 2 | 1 | 6 | hạn giữ 300 ms không đổi |
| Thêm việc cho mọi phím | gõ chậm | 4 | 1 | 1 | 4 | chỉ chạy khi đang giữ phím sau Enter |

**DRBFM.** Ngoài khoảng giữ phím sau Enter, không đường nào đổi. Firefox và Qt không báo phím kiểu này trong ca đã đo, nên vẫn đi
đường cũ. Nhật ký chỉ ghi số chữ, không ghi nội dung (G8).

## E261

**5 Why.** (1) CI đỏ dù chữ đúng. (2) Bài kiểm nói bộ gõ giữ luồng 4,7 giây. (3) Khoảng đó nằm ngoài việc của bộ gõ: Windows chờ ứng
dụng cho sửa chữ hoặc nhận chữ. (4) Bài kiểm lấy tổng thời gian một lần gọi. (5) Nhật ký chưa tách phần của ứng dụng.
**1 How.** Nhật ký có dòng `app-time`; `Own-SlowMs` tự kiểm bằng sáu mẫu mỗi lần chạy.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Trừ nhầm, che lỗi chậm thật của bộ gõ | lọt lỗi | 7 | 1 | 2 | 14 | chỉ trừ lúc việc đang ở tay Windows và ứng dụng; mẫu tự kiểm có ca âm |
| Bảng Emoji mở chậm vì nạp thư viện (E223) | lọt lỗi | 5 | 1 | 2 | 10 | lấy số lớn hơn giữa thời gian còn lại và việc của bộ gõ |

**Giới hạn.** Chưa biết vì sao máy `windows-2025` đứng. Ứng dụng tự vẽ lại chậm sau khi nhận chữ được tính cho ứng dụng.
