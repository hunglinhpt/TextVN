# BRAND-1 — Biểu tượng TextVN mờ ở đầu bảng nổi / Faint TextVN icon on the floating panels

Agent: claude-cexkyq · Ngày / Date: 2026-12-27 · Yêu cầu chủ repo / Owner request: "panel pop cân nhắc cần có icon của textvn ở đầu
(nhưng mờ thôi) để user dễ nhận biết"

## VI

**Người dùng thấy gì**: bảng Trợ lý, danh sách emoji khi gõ `:` và Bảng Emoji trên Windows có biểu tượng TextVN mờ ở đầu, nên biết
ngay bảng này của TextVN. Trên Linux, bảng gợi ý có chữ TextVN màu xám ở trên. Trên macOS, bảng chọn emoji có biểu tượng mờ.

**Giới hạn**: bảng gợi ý trên macOS do hệ thống vẽ, bảng của IBus/Fcitx5 chỉ nhận chữ, nên không đặt được biểu tượng ở đó.

**Rủi ro đã chặn (DFMEA rút gọn)**: bấm nhầm hàng vì danh sách dời xuống 20 DIP (test mép hàng đầu); biểu tượng che chữ (bề rộng bảng
tính cả biểu tượng và nút "Sửa tất cả"); nạp thư viện ảnh trên luồng gõ (ảnh nhúng sẵn dạng điểm ảnh, không giải mã); nhoè ở tỉ lệ
lẻ (khung riêng cho 100–300 %, không co giãn).

## EN

**What users notice**: on Windows the assistant panel, the `:` emoji list and the Emoji panel show a faint TextVN icon at the top, so
it is clear the panel belongs to TextVN. On Linux the suggestion list has a grey TextVN label above it. On macOS the emoji picker has
the faint icon.

**Limits**: macOS draws the suggestion list itself, and IBus/Fcitx5 lists accept text only, so no icon can be placed there.
