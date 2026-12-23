<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# E209, E210 — Trợ lý ở chế độ tương thích và tốc độ Bảng Emoji (2026-12-23)

Chủ repo báo: trên một số máy Windows, bản mới không hiện bảng gợi ý sửa lỗi sau khi dừng gõ khoảng 1 giây; Bảng Emoji
đầy đủ quá chậm. Thang S/O/D như `HOOK-0.2.118-DFMEA-DRBFM.md`.

## 1. E209 — bảng gợi ý không hiện (nghiệp vụ HK-11)

**Nghiệp vụ bắt buộc.** Trợ lý chạy ở mọi đường gõ của Windows. Ở chế độ tương thích (`textvn-hook.exe`), dừng gõ 0,5–1
giây ở câu có lỗi thì bảng hiện cạnh con trỏ; `Alt+1…3` hoặc chuột để sửa, `Esc` để đóng, gõ tiếp thì bảng ẩn. Không bao giờ
hiện ở ô mật khẩu, terminal, ứng dụng đã tắt riêng, hoặc sau khi con trỏ đã nhảy.

**5 Why.** (1) Dừng gõ mà không có bảng. (2) Máy đang gõ bằng `textvn-hook.exe`, không phải TSF. (3) Tiến trình đó chỉ có
phần gõ chữ, không có hẹn giờ, kiểm câu hay bảng. (4) Hook ra đời cho cửa sổ console, nơi không cần Trợ lý. (5) Từ 0.2.118
(E184) hook thành đường gõ chính của tài khoản không có quyền quản trị, nhưng danh sách tính năng của hai đường gõ không được
đối chiếu.
**1 How.** Ca gõ thật HK-11 trong `test-typing.ps1 -Hook` chạy ở mỗi lần đẩy mã; luật ở `session/src/hook_assist.rs`.

Kết luận dựa trên đọc mã và lịch sử (bản có hook là 0.2.118 trở đi); máy của chủ repo dùng TSF nên không tái hiện được ở đó.

**Thiết kế.** Callback bàn phím chỉ gửi câu qua kênh. Luồng `textvn-hook-assist` hẹn giờ, kiểm câu, đo con trỏ (con trỏ hệ
thống → MSAA → góc ô) và vẽ bằng `CandidateOverlay` của TSF. Luồng hook áp bản sửa, chỉ khi cửa sổ, số lần click và câu engine
giữ đều chưa đổi.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Sửa khi con trỏ đã ở chỗ khác | xoá nhầm chữ | 9 | 1 | 2 | 18 | so cửa sổ + `CARET_SEQ` + câu; E2E click chỗ khác |
| Xoá thiếu vì trần 64 của phép thay một từ | câu hỏng | 8 | 1 | 1 | 8 | `plan_fix_injection` không cắt, quá trần thì không sửa; test biên |
| Alt còn giữ khi gửi Backspace | app hiểu là Alt+Backspace (hoàn tác) | 7 | 1 | 2 | 14 | đợi nhả Alt; có phím Ctrl/Alt/Win đang giữ thì không sửa |
| Windows chưa ghi nhận Alt đã nhả khi tin "đã nhả" tới | bấm Alt+1 bảng đóng mà không sửa (CI bắt được trước khi phát hành) | 6 | 5 | 1 | 30 | chờ trạng thái phím thật, mỗi nhịp ~15 ms, trần ~0,5 giây; E2E `HK-11 Alt+1` |
| Nhả Alt mở thanh menu của app | mất focus ô gõ | 5 | 1 | 3 | 15 | gửi phím không gán 0xE8 giữa Alt xuống và lên |
| Phím gõ bị chậm vì kiểm câu | Windows gỡ hook | 7 | 1 | 3 | 21 | kiểm + vẽ ở luồng khác; ngân sách 2 ms giữ nguyên |
| Bảng hiện ở ô mật khẩu | lộ chữ | 9 | 1 | 1 | 9 | câu chỉ lấy từ phím đã qua cổng UIA không mật khẩu; E2E |
| App không báo con trỏ | bảng ở góc ô thay vì cạnh chữ | 3 | 4 | 3 | 36 | chấp nhận, như TSF |

**DRBFM.** `Esc` chỉ bị nuốt khi cửa sổ bảng thật sự đang hiện. Tắt tiếng Việt: hook không xử lý phím nên Trợ lý cũng nghỉ
(khác TSF, có ghi trong hướng dẫn). Ctrl+Space và chế độ *Tự sửa lỗi an toàn* chưa có ở hook: chế độ này vẫn hiện bảng gợi ý
để chọn, không tự sửa.

## 2. E210 — Bảng Emoji chậm (nghiệp vụ EMO-01, EMO-02)

**Nghiệp vụ bắt buộc.** EMO-01: lần vẽ không bao giờ dựng hình emoji; ô chưa có để khung mờ, dựng ngoài lần vẽ, ô đang thấy
trước, rồi trang đầu của mọi nhóm để click tab là đủ hình. EMO-02: cuộn theo độ lăn thật (một nấc = 2 hàng), không theo số tin nhận được.

**5 Why.** (1) Đổi nhóm hoặc cuộn thì bảng đứng hình. (2) Lần vẽ mất 150–900 ms. (3) Mỗi emoji màu tốn 5–13 ms khi dựng lần
đầu và cả trang được dựng trong một lần vẽ. (4) Bản QA-106 chỉ đo rê chuột (đã có ảnh lưới) nên không thấy lần dựng đầu.
(5) Không có phép đo mở/đổi nhóm/cuộn cho Bảng Emoji.
**1 How.** Phép đo `do_bang_emoji_khay` / `do_bang_emoji_tsf` và cổng `e210_lan_ve_khong_dung_emoji`.

Đo trên cùng một máy Windows 11, bản release, một lần chạy mỗi bản:

| | Trước | Sau |
|---|---|---|
| Khay: lần vẽ đầu khi đổi nhóm | 485–904 ms | 5–26 ms |
| Khay: đủ hình cả trang khi chưa dựng sẵn | 485–904 ms | 98–278 ms |
| Khay: dựng sẵn mọi nhóm sau khi mở | không có | 1,2 giây ở luồng nền |
| Khay: click tab nhóm khi đã dựng sẵn, đủ hình | 485–904 ms | 3–6 ms |
| Trong ứng dụng: click tab nhóm khi đã dựng sẵn, đủ hình | không đo riêng | 2–8 ms |
| Khay: một lần cuộn, chậm nhất | 309 ms | 11 ms |
| Trong ứng dụng: lần vẽ đầu | 565 ms | 21 ms |
| Trong ứng dụng: dựng sẵn mọi nhóm sau khi mở | không có | 1,6 giây, chia 104 lát ≤ 29 ms |
| Trong ứng dụng: rê chuột (trung vị) | 33 ms | 2 ms |
| Trong ứng dụng: một lần cuộn, chậm nhất | 336 ms | 4 ms |

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Kho ô đầy ⇒ dựng đi dựng lại | tốn CPU liên tục | 5 | 1 | 1 | 5 | `plan` cắt phần dựng trước theo trần; test biên |
| Tốn RAM trong mỗi ứng dụng | máy yếu chậm | 4 | 1 | 2 | 8 | trần 9 MB cho ứng dụng đã mở bảng, 16 MB ở khay |
| Máy không có D2D/font màu | ô trống | 4 | 1 | 3 | 12 | ô "không dựng được" vẽ chữ thường; đường GDI giữ nguyên |
| Đổi màn hình khác tỉ lệ | emoji nhoè | 3 | 1 | 2 | 6 | đổi DPI bỏ hết ô cũ; test |
| Luồng nền sống mãi | giữ RAM khi đóng bảng | 2 | 1 | 2 | 4 | tự thoát sau 5 giây rảnh |

**DRBFM.** Trong ứng dụng của người khác không tạo luồng: dựng từng lát ≤ 12 ms bằng hẹn giờ. Hàm nạp D2D/DWrite/DPI chép ở
khay và TSF gộp về `adapters/windows-ui` (G22).

## 3. E211 — khay sập lúc thoát sau khi mở Bảng Emoji

**Nghiệp vụ bắt buộc.** Thoát TextVN luôn kết thúc bình thường (mã 0), kể cả sau khi mở mọi bảng.

**5 Why.** (1) Event Viewer ghi lỗi mỗi lần thoát. (2) Direct2D bị gọi khi thư viện đã dỡ. (3) Đối tượng vẽ nằm trong
`thread_local`, chỉ huỷ ở bước cuối của tiến trình. (4) Không có bước huỷ bảng khi thoát. (5) Không công cụ nào kiểm mã thoát
của `--ui-snapshot`. **1 How.** Test chạy tiến trình thật và kiểm mã thoát.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Bảng khác thêm đối tượng COM vào `thread_local` | sập lúc thoát | 4 | 2 | 2 | 16 | test chụp mọi cửa sổ rồi kiểm mã thoát |
| Phím tắt mở bảng đến giữa lúc dọn | mở lại bảng | 2 | 1 | 4 | 8 | dọn sau khi vòng lặp tin đã dừng |

## 4. EMO-03 — chọn emoji bằng bàn phím ở bảng của khay

**Nghiệp vụ bắt buộc.** Chọn emoji không cần chuột ở mọi bảng trên Windows. Bảng trong ứng dụng và danh sách khi gõ `:` đã có
sẵn; bảng của khay (mở từ menu, từ dòng 🔍, hoặc `Ctrl+Alt+E` ở chế độ tương thích) nay cũng nhận phím. Bảng không nhận focus
nên phím đi qua bộ dò toàn cục có sẵn của khay. Luật thuần: `session/src/emoji_keys.rs`.

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Enter gửi tin bị hiểu là chèn emoji | gửi nhầm | 7 | 1 | 1 | 7 | Enter chỉ chèn sau khi đã di chuyển lựa chọn; gõ chữ thì nhả bàn phím; test N + E2E |
| Giữ Enter: phím lặp lọt xuống ứng dụng | xuống dòng/gửi tin | 6 | 1 | 1 | 6 | giữ tới khi nhả phím; test |
| Bảng để mở, mũi tên trong ứng dụng bị giữ | con trỏ không chạy | 5 | 2 | 2 | 20 | gõ chữ, tổ hợp phím, click ngoài, đổi cửa sổ đều nhả; `Esc` đóng |
| Bộ dò phím không cài được | không dùng được phím | 3 | 1 | 3 | 9 | chuột vẫn chạy như cũ |

**DRBFM.** Bộ dò của khay trước đây chỉ quan sát; nay giữ tối đa 7 phím và chỉ khi bảng mở. Khi bảng đóng, mọi phím đi qua như cũ
(test biên). Không ghi phím ra log (G8).
