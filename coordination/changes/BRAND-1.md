# BRAND-1 — Biểu tượng TextVN mờ ở bảng Trợ lý và Bảng Emoji / Faint TextVN icon on the assistant and Emoji panels

Agent: claude-cexkyq · Ngày / Date: 2026-12-27 · Yêu cầu chủ repo / Owner request: "panel pop cân nhắc cần có icon của textvn ở đầu
(nhưng mờ thôi) để user dễ nhận biết"; "hiện icon chỗ kiểm tra chính tả thôi, chứ phần emoji thì hiện ở dưới cùng bảng full thôi"

## VI

**Người dùng thấy gì**: trên Windows, bảng Trợ lý có biểu tượng TextVN mờ ở đầu, Bảng Emoji đầy đủ có ở dưới cùng, nên biết ngay
bảng này của TextVN. Trên Linux, bảng gợi ý của Trợ lý có chữ TextVN phía trên. Bảng emoji nhanh giữ nguyên.

**Sửa kèm**: trong Bảng Emoji, bấm sát mép một nhóm luôn chọn đúng nhóm đó.

**Giới hạn**: bảng gợi ý trên macOS do hệ thống vẽ, bảng của IBus/Fcitx5 chỉ nhận chữ, nên không đặt được biểu tượng ở đó.

**Rủi ro đã chặn (DFMEA rút gọn)**: biểu tượng che chữ (bề rộng bảng Trợ lý tính cả biểu tượng và nút "Sửa tất cả"); nạp thư viện
ảnh trên luồng gõ (ảnh nhúng sẵn dạng điểm ảnh, không giải mã); nhoè ở tỉ lệ lẻ (khung riêng cho 100–300 %, không co giãn).

## EN

**What users notice**: on Windows the assistant panel shows a faint TextVN icon at the top and the full Emoji panel shows one at the
bottom, so it is clear the panel belongs to TextVN. On Linux the assistant list has a TextVN label above it. The quick emoji list is
unchanged.

**Also fixed**: in the Emoji panel, clicking near the edge of a group tab always selects that group.

**Limits**: macOS draws the suggestion list itself, and IBus/Fcitx5 lists accept text only, so no icon can be placed there.
