# Văn phong tài liệu cho người dùng

> Chủ repo 2026-12-05: README, CHANGELOG và hướng dẫn sử dụng đọc như máy viết, không bám hệ thống
> hiện tại. File này là chuẩn viết cho mọi agent khi sửa các tài liệu người dùng đọc:
> `README.md`, `CHANGELOG.md`, `docs/user-guide.md`, `docs/TROUBLESHOOTING.md`,
> `docs/EMOJI_GUIDE.md` (phần lời), `docs/MATH_SCIENCE_GUIDE.md`. Tài liệu kỹ thuật cho agent
> (`docs/10-shared/`, `specs/`, ADR) không bắt buộc theo file này.

## 1. Viết cho ai

Người đọc là người dùng bộ gõ: nhân viên văn phòng, sinh viên, lập trình viên, quản trị máy. Họ
muốn biết **bấm gì, thấy gì, sửa thế nào**. Họ không cần biết tên crate, tên hàm, mã task hay mã lỗi
nội bộ.

README là trang người mới đọc đầu tiên (chủ repo 2026-12-25: "hướng tới user, người đọc chứ không phải máy đọc"): tải
bản nào, bấm gì, gõ gì ra gì. Bảng KPI và số liệu từ điển để ở `docs/quality.md`; kiến trúc, cách dựng để ở
`docs/developer-guide.md`. Phím hay tính năng chưa chạy thật thì không viết như đang chạy.

Đầu README phải trả lời ngay **"vì sao nên đổi sang TextVN?"** (chủ repo 2026-12-27): nêu chuyện người dùng hay gặp, rồi TextVN
giải quyết ra sao kèm ví dụ gõ thật. Không mở đầu bằng danh sách tính năng. Tính năng mặc định tắt phải ghi rõ.

## 2. Nên

- Câu ngắn, chủ ngữ rõ, gọi người đọc là "bạn". Một ý một câu.
- **Không dùng đại từ `nó`** (chủ repo 2026-12-05): gọi đúng tên đối tượng — "bộ gõ", "TextVN", "trợ lý",
  "tính năng này", "bảng này", "tệp này". Rõ nghĩa và lịch sự với người đọc. Ngoại lệ duy nhất: câu ví dụ
  đặt trong mã (dữ liệu kiểm thử như `Nó đi đi học`). Gate `core/tests/doc_style_vi.rs`.
- **Mỗi gạch đầu dòng là một câu: viết hoa chữ đầu, kết thúc bằng dấu chấm** (hoặc không dấu nếu chỉ là một cụm
  từ). Không viết thường đầu dòng, không kết thúc bằng `;` hay "hoặc" (chủ repo 2026-12-27, E247). Ngoại lệ: dòng
  mở đầu bằng mã trong dấu `` ` `` hay tên riêng viết thường. Gate `core/tests/doc_style_vi.rs`.
- **Ảnh đứng cạnh nhau phải cùng cỡ và cùng kiểu** (E247): ba nút tải trong README sinh từ một nguồn
  `scripts/nut-tai.html`, không trộn với huy hiệu lấy từ trang khác. Gate `core/tests/doc_images.rs`.
- **Từ kỹ thuật hoặc tiếng Anh phải được giải thích bằng lời thường ở lần đầu xuất hiện** (chủ repo 2026-12-27, E252): nói
  lợi ích cho người dùng trước, thuật ngữ đặt trong ngoặc sau. Ví dụ "biểu tượng cảm xúc (emoji) như 😄 ❤️ 🎉 để tin nhắn
  sinh động hơn, giống như trên điện thoại", không viết "Chèn emoji khi bạn gõ dấu `:`". Từ hay gặp khác: shortcode →
  "tên gõ nhanh", notarize → "Apple xác nhận". Gate `core/tests/doc_style_vi.rs`.
- Mỗi tính năng có **một ví dụ thật**: gõ gì → ra gì (`tieengs` → `tiếng`, `sort` + Ctrl → `sort`).
- Nói rõ **mặc định bật hay tắt** và **bật ở đâu** (tên nút đúng như trên giao diện).
- Số liệu chỉ dùng số đã đo, kèm đo trên cái gì ("tiết kiệm 12,5 % số phím trên bộ câu văn phòng
  dùng để kiểm thử"). Không làm tròn cho đẹp, không dùng số cũ.
- So sánh với bộ gõ khác phải đúng sự thật. Không chắc bộ gõ kia có tính năng hay không thì đừng
  viết "không có".
- Nói thẳng giới hạn: chưa ký Authenticode, macOS chưa notarize, Linux Chrome tự vẽ gạch chân…
- Chữ trên nút, menu, ô chọn phải **giống hệt** giao diện (nguồn: `data/ui/strings.toml`,
  `tray/src/settings_dialog.rs`, `tray/src/menu.rs`).
- Tiếng Anh viết như người bản ngữ viết tài liệu sản phẩm, không dịch từng chữ; cấu trúc và số
  liệu khớp 1:1 với phần tiếng Việt (G18).
- **Có ảnh giao diện thật** (chủ repo 2026-12-05): README, hướng dẫn sử dụng, hướng dẫn doanh nghiệp đặt ảnh
  ngay dưới đoạn mở đầu của tính năng. Ảnh nằm trong `docs/images/`, sinh bằng
  `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/doc-images.ps1` (cấu hình mặc định + câu mẫu,
  không có dữ liệu người dùng). Giao diện đổi ⇒ chạy lại trước khi phát hành; không để ảnh cũ. Viết
  `<img src="…" width="…" alt="…">` với `width` = nửa chiều rộng ảnh (ảnh chụp ở 200 %) và `alt` tả đúng
  nội dung. README VI và EN dùng cùng bộ ảnh (gate `core/tests/doc_images.rs`).

## 3. Tránh

| Tránh | Vì sao | Viết thay bằng |
|---|---|---|
| "tuyệt đối", "triệt tiêu hoàn toàn", "đột phá", "vượt trội cốt lõi", "siêu tốc", "hoàn hảo", "thế hệ mới" lặp lại | giọng quảng cáo, người đọc không tin | mô tả việc tính năng làm + ví dụ |
| Mã nội bộ trong câu văn: `E148`, `G8`, `SF-23`, `P7`, `RSI-4`, `QA-106` | người dùng không tra được | bỏ; CHANGELOG để mã trong ngoặc ở **cuối** dòng nếu cần tra |
| Tên tệp/biến/hàm khi người dùng không cần gõ hay mở chúng: `TF_LS_NONE`, `textvn-session`, `suggest.emoji_inline` | lộ ruột, khó đọc | tên tính năng trên giao diện |
| In đậm cả câu, in đậm dày đặc | không còn gì nổi bật | in đậm tối đa 1–2 cụm mỗi đoạn |
| Câu dài nối bằng nhiều dấu `·`, `—`, `;` | khó theo dõi | tách câu, hoặc gạch đầu dòng |
| "Mới ở 0.2.83", "bản sau 0.2.47" trong hướng dẫn sử dụng | hướng dẫn mô tả bản hiện tại | chỉ ghi mốc phiên bản khi người dùng bản cũ cần biết |
| Liệt kê số test, số bước preflight, tên workflow CI trong README | đó là việc của build-release-report | một dòng link tới báo cáo |

## 4. CHANGELOG

Mỗi bản gồm: một đoạn 1–3 câu "bản này có gì cho bạn", rồi các mục **Mới**, **Thay đổi**, **Sửa lỗi**
viết theo hành vi người dùng thấy (trước → sau). Chi tiết kỹ thuật (tên hàm, test, CI) để ở
`docs/release/build-release-report.md`. Mã lỗi/mã task đặt trong ngoặc cuối dòng để tra cứu, ví dụ
`(E147)`. Song ngữ: khối tiếng Việt trước, khối English sau, cùng số mục.

## 5. Chữ trong giao diện (không chỉ tài liệu)

Chữ người dùng nhìn thấy trong cửa sổ, menu, hộp thoại và thông báo cũng theo các mục trên, và chỉ có **một nguồn**:
`data/ui/strings.toml` (sau khi sửa chạy `cargo xtask gen-ui`, rồi commit cả các tệp sinh ra).

- Chữ giống nhau ở nhiều hệ điều hành ⇒ một id, không hậu tố. Chỉ thêm `_win`, `_mac` hoặc `_linux` khi chữ thật sự khác
  theo thói quen của hệ điều hành đó (ví dụ "Khởi động cùng Windows" so với "Khởi động cùng OS").
- Chữ có số liệu: dùng `{tên}` trong chuỗi, không nối chuỗi trong mã (`ui_fmt` / `tv_ui_fmt` / `UiStrings.fmt`).
- Chuỗi xuống dòng ghi `
`; chuỗi không được chứa dấu `"`, dấu backtick hay mã nội bộ giữa câu (gate E160 kiểm). Muốn
  nhấn mạnh tên lệnh thì đặt trong dấu nháy đơn ‘…’.
- Không viết cứng chữ tiếng Việt có dấu trong mã ở `tray/`, `adapters/`: `cargo xtask ui-literals` chỉ cho số chuỗi còn
  lại **giảm**, và báo lỗi nếu cùng một chữ (bỏ dấu, hoa/thường, dấu câu) xuất hiện ở hai hệ điều hành.
- Test đối chiếu giữa các hệ điều hành đọc **tên hằng** (`TV_UI_*`, `UiStrings.*`, `ui_strings_generated::*`), không đọc chữ.

## 6. Tự kiểm trước khi commit

1. Đọc to một đoạn bất kỳ — có giống người hướng dẫn đồng nghiệp không?
2. Tìm nhanh các từ ở bảng §3 (`tuyệt đối`, `triệt tiêu`, `đột phá`, mã `[A-Z]+-?\d+` giữa câu).
3. Mọi mặc định, phím tắt, tên nút đã đối chiếu với mã nguồn hiện tại.
4. `cargo test -p textvn-core --test readme_numbers` (số liệu từ điển trong `docs/quality.md`),
   `--test readme_download_links` (link tải trong README, phím chưa chạy) và
   `cargo xtask preflight` (link tài liệu) xanh.
