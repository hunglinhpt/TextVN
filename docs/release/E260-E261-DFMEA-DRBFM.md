<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E260, E261: chữ đảo thứ tự sau Enter trong Chrome, và bài gõ Windows tính nhầm lúc máy đứng (2026-12-27, issue #527, #528)

Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

## E260

**Nghiệp vụ.** Chữ gõ sau Enter thuộc tin sau, đúng thứ tự và có dấu, dù trình duyệt trả con trỏ chậm.

**5 Why.** (1) `đi học` gửi thành `di Dhocj`. (2) Chữ `di ` vào ô trước chữ `d` gõ đầu tiên. (3) Bộ gõ đang giữ chữ đầu, còn ba
phím sau trình duyệt nhận thẳng. (4) Ô đã có con trỏ trong trang nhưng Windows chưa được báo, nên không hỏi bộ gõ. (5) Luật giữ
phím chỉ tính phím đi qua bộ gõ, và bài kiểm chưa có trang nào trả con trỏ chậm.
**1 How.** Ứng dụng thử `e2e-editor chatbox` dựng lại đúng lúc hỏng ở mỗi lần đẩy mã: 130 ms sau Enter không ô nào giữ con trỏ nhưng
phím vẫn vào ô. Ca này chỉ đạt khi chữ thô đã vào ô rồi được gõ lại. Edge và Chrome thật chạy thêm trang bận 100 ms rồi mới trả con trỏ.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Phím đi thẳng vượt phím đang giữ | gửi sai nội dung | 8 | 2 | 1 | 16 | xếp vào hàng giữ, gỡ chữ thô rồi gõ lại; ca `refocusempty/next`, `refocusnull-noimc/next`, `refocusempty-noimc/next` |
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

**Đo trên CI (run 52078556444).** Sáu lần bộ gõ bị nghi giữ luồng 1.598 đến 2.454 ms trên `windows-2025`: phần của Windows và ứng dụng
chiếm hết, chỉ còn 2 ms là việc của bộ gõ ở mỗi lần. Ứng dụng thử E260 trên cả `windows-2022` và `windows-2025`: 12/12 lượt có 2 đến 3 chữ
thô vào ô trước, gỡ đúng và gửi ra `Đi học`.

**Giới hạn.** Chưa biết vì sao máy `windows-2025` đứng. Ứng dụng tự vẽ lại chậm sau khi nhận chữ được tính cho ứng dụng.

## E234, phần còn sót (Firefox gửi thêm tin rỗng)

**5 Why.** (1) CI đỏ một lần: `CH-TSF pm/next` gửi `chào bạn`, một tin rỗng, rồi `Đi học`. (2) Firefox thấy lần nhả Enter trước ký tự
xuống dòng. (3) Phím được nhả sau khi bộ gõ hỏi "đã nhả chưa" và trước khi chốt từ xong. (4) Luật E234 chỉ giữ Enter khi đã nhả tại
lúc hỏi. (5) Ca gõ thật chỉ trúng khoảng vài phần nghìn giây đó khi máy chậm.
**1 How.** Mọi Enter kết thúc từ đang soạn trong Firefox đi một đường duy nhất: giữ, chốt từ, trả lại thành phím mới. Không còn lúc hỏi
nên không còn khoảng hở.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Phím nhả trong lúc chốt từ | thêm dòng, thêm tin rỗng | 7 | 1 | 2 | 14 | luôn trả lại thành phím mới; `CH-TSF` chín ca Firefox |
| Enter bình thường nay đi đường mới | mất Enter | 8 | 1 | 1 | 8 | đường này đã chạy từ 0.2.125 cho Enter nhả sớm; test P/N/B, gõ thật |

**DRBFM.** Alt+Enter, Enter khi không soạn từ, và các trình duyệt khác không đổi. Shift+Enter và Ctrl+Enter giữ phím bổ trợ như trước.
