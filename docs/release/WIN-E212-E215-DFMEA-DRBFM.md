<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E212–E218 — bảng Trợ lý không hiện hoặc tắt sớm ở đường gõ thường (2026-12-23)

Chủ repo báo: máy bị lỗi không gõ bằng hook, nên E209 không phải nguyên nhân; bảng có thể không hiện hoặc hiện rồi mất
nhanh. Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

**Nghiệp vụ.** Câu từ 3 từ, có lỗi, dừng gõ 0,5–1 giây thì bảng hiện, dù đã gõ dấu cách cuối hay chưa. Bảng ở lại tới khi
người dùng gõ tiếp, chọn, đóng, click chỗ khác, rời ứng dụng, hoặc 8 giây trôi qua. Phím và chuột sửa như nhau.

**5 Why (E212).** (1) Dừng gõ mà không có bảng. (2) Lần kiểm câu bị bỏ qua. (3) Từ cuối còn đang soạn vì chưa có dấu cách.
(4) Khi chuyển sang `textvn-session`, điều kiện "đã chốt từ" được thêm để bản sửa không cắt đôi từ, trong khi đường cũ chốt
từ trước rồi mới sửa. (5) Mọi ca kiểm đều gõ dấu cách cuối nên khác biệt không lộ.
**1 How.** Ca gõ thật AS-TSF không gõ dấu cách cuối, chạy ở mỗi lần đẩy mã.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Chọn gợi ý khi từ còn đang soạn | cắt đôi từ, mất chữ | 8 | 2 | 1 | 16 | chốt từ trong một lượt, sửa ở lượt sau khi đo lại chữ trước con trỏ |
| Dừng giữa một từ dở (`ngh`) | báo lỗi sai | 4 | 2 | 2 | 16 | test biên với từ dở |
| Con trỏ đã sang chỗ khác trước khi sửa | xoá nhầm | 9 | 1 | 1 | 9 | so chữ trước con trỏ, lệch thì không sửa |
| Rời ứng dụng mà bảng còn | bảng nổi trên ứng dụng khác | 3 | 3 | 2 | 18 | tối đa 0,4 giây |
| Bảng kéo vào màn hình che ô nhập | che một phần chữ | 3 | 1 | 3 | 9 | chỉ khi ứng dụng trả vùng con trỏ sai |

**E213, E216 cùng một gốc.** Khi gỡ đường gõ cũ, chuột, `Alt+1…3` qua phím giữ chỗ, `Ctrl+Shift+G` và phím trên bảng bôi đen
không được nối sang session. Nay mọi thao tác trên bảng của session đi qua `request_assist_action`.

E217, E218 cũng cùng gốc: đường dự phòng cho ứng dụng cổ điển và phím hoàn tác không được nối lại. Bản sửa ở ứng dụng cổ điển
được đối chiếu chữ hai lần (lúc chọn và lúc giao); lệch thì không sửa gì.

**DRBFM.** Luật E212 và phím không đổi chữ nằm ở `session/`, nên macOS và Linux cũng đổi theo. Bảng emoji `:` đang mở thì
Trợ lý không hiện chồng lên. Hook giữ câu bằng đường riêng và vốn không có điều kiện "đã chốt từ".

**Giới hạn.** E212 tái hiện bằng test; chưa có nhật ký từ đúng máy bị lỗi. Nhật ký chẩn đoán (`TEXTVN_TSF_TRACE`) nay ghi lý
do bảng không hiện hoặc bị tắt, không ghi chữ người dùng gõ.
