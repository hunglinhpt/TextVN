<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E248 đến E251 và viết hoa tên riêng (2026-12-27, issue #499, #501, #502, #503)

Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

**Nghiệp vụ.** Chữ hiện ra chỉ phụ thuộc phím người dùng gõ, không phụ thuộc ứng dụng vừa mở hay TextVN đang làm việc khác. Từ
tiếng Anh thông dụng đọc được ngay lúc đang gõ, và gõ sai rồi xoá lùi vẫn ra đúng.

**5 Why, E248 (Notepad++).** (1) `dduocj` ra `ddược`. (2) Hai phím đầu đi nguyên. (3) Bộ gõ chưa biết ô có phải ô mật khẩu hay
không nên không biến đổi. (4) Lớp `Scintilla` phải chờ UI Automation, ứng dụng vừa mở trả lời chậm. (5) E235 chỉ liệt kê ô
`Edit` của Windows. **1 How:** lớp cửa sổ không thể là ô mật khẩu thì trả lời ngay, có test giữ danh sách.

**5 Why, E249 (nạp lại giữa từ).** (1) `tieengs` ra chữ sai dấu. (2) Bộ gõ quên phím của từ đang dở. (3) Đổi cấu hình xoá từ
đang gõ. (4) Tự học ghi `config.json` đúng lúc đang gõ, adapter nạp lại ngay. (5) Luật chờ hết từ do từng adapter tự nhớ, hai
adapter thiếu. **1 How:** luật nằm trong lõi gõ, bài thử chèn lượt nạp lại vào mọi vị trí phím.

**5 Why, E250 (`microsoft`).** (1) Đang gõ thấy `micồt`. (2) Người gõ tưởng sai nên xoá lùi gõ lại, và lần này dấu cách không
trả về tiếng Anh nữa. (3) Xoá lùi thay phím thật bằng chuỗi dựng lại và cấm khôi phục. (4) Khôi phục chỉ chạy khi hết từ.
(5) Bài quét 3000 từ tiếng Anh chỉ so chữ sau dấu cách. **1 How:** bài thử so chữ hiện ra sau từng phím và sau mỗi lần xoá lùi.

**5 Why, E251 (chữ mờ chớp).** (1) Người gõ thấy chỗ con trỏ nhảy liên tục mà không ra gì. (2) Chữ mờ hiện rồi mất trong hơn
một phần mười giây. (3) Mỗi phím ẩn chữ mờ, xử lý xong lại vẽ ngay. (4) Không có luật "tay đã ngừng gõ chưa". (5) Bài kiểm chỉ
hỏi chữ mờ có hiện, không hỏi sống bao lâu. **1 How:** đo trên máy thật (50 lần hiện, trung vị 126 ms), rồi bài thử gõ liên
tục đòi không hiện lần nào.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Hiện nguyên văn nhầm một từ tiếng Việt đang gõ | thiếu dấu giữa từ | 8 | 2 | 1 | 16 | chỉ áp khi bản có dấu không gõ tiếp thành âm tiết thật được; test gõ mọi âm tiết trong từ điển, dấu gõ sớm và gõ cuối, so từng phím |
| Từ tiếng Việt bị trả về tiếng Anh | sai từ | 8 | 2 | 1 | 16 | âm tiết có trong từ điển tiếng Việt thì luôn giữ tiếng Việt |
| Cấu hình mới không bao giờ được áp | đổi kiểu gõ không ăn | 5 | 1 | 1 | 5 | áp ở phím đầu của từ kế và khi con trỏ đổi chỗ |
| Ô mật khẩu bị coi là ô thường | lộ chữ | 9 | 1 | 1 | 9 | chỉ thêm `Scintilla`, vốn không có chế độ che chữ |
| Chữ mờ hiện khi con trỏ đã đi chỗ khác | nhầm vị trí | 4 | 1 | 1 | 4 | bấm chuột, phím mới hay rời ứng dụng đều huỷ lượt chờ |
| Trợ lý viết hoa nhầm chữ thường | sửa sai câu | 5 | 2 | 1 | 10 | bỏ mọi tên trùng chữ thường; bộ câu sạch 0 báo nhầm |

**DRBFM.** Windows (TSF) và macOS vốn đã chờ hết từ trước khi nạp lại, nay đi cùng một luật. Kiểu gõ, bảng mã, gõ tắt, Từ điển
EN giữ nguyên thứ tự ưu tiên. Lúc chữ đang hiện nguyên văn thay cho bản có dấu thì không vẽ chữ mờ, như trước; Tab vẫn hoàn
tất được. Tab và Ctrl+Space sau một từ tiếng Anh đã đúng nay hoàn tất từ (`sort` + Tab → `sorted`). ABI
không đổi. Không ghi nội dung phím (G8).

**Đo.** 10.000 từ tiếng Anh thông dụng: số từ bị đổi chữ sau dấu cách giảm từ 239 còn 170; phần còn lại trùng âm tiết tiếng
Việt thật (`cow`, `max`), theo luật giữ tiếng Việt. 13.338 cách gõ âm tiết tiếng Việt: chữ hiện ra ở từng phím y như cũ, trừ
`buyst` (qua `buys` rồi ra `buýt`).

**Giới hạn.** Ba chữ đầu của một từ tiếng Anh vẫn có thể hiện dấu (`mỉc`) rồi tự trả lại ở chữ thứ tư. Tên người chỉ được nhận
khi có họ `Nguyễn`, `Huỳnh` hoặc có `văn`, `thị` sau họ; tên trùng chữ thường (`an`, `hoa`) đứng riêng không được sửa.
