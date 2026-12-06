# U-REWORD — chữ giao diện đổi lời khi gom về `data/ui/strings.toml` (PR #320)

Ghi theo `docs/10-shared/UI-STRINGS-PLAN.md` mục 5 (F3 của review G29 PR #320). Nguồn đối chiếu: so các chuỗi tiếng Việt bị xoá khỏi mã
(`main` trước #320) với `data/ui/strings.toml` sau #320. Hơn 290 chuỗi giữ nguyên văn; bảng dưới là những chỗ **đổi lời thật**.
Phần còn lại trong danh sách tự động (74 dòng) chỉ đổi cách chèn giá trị (`%s`/`\(x)`/`{}` → `{ten}`), tách một chuỗi nhiều dòng
thành nhiều id, hoặc là câu thông báo của test (không hiển thị cho người dùng) — không ghi lại.

## Đổi lời có chủ ý (theo `DOC-STYLE.md`: nói với người dùng, bỏ mã nội bộ)

| id | Chữ cũ | Chữ mới | Lý do |
|---|---|---|---|
| `diag_privacy_note` | "…KHÔNG chứa nội dung bạn gõ (G8/S2)." (Linux/Windows), "Finder đã mở sẵn và chọn tệp này. …(G8/S2)" (macOS) | "Tệp đã tự động ẩn tên người dùng và KHÔNG chứa nội dung bạn gõ." | Bỏ mã nội bộ G8/S2; một câu cho 3 hệ điều hành |
| `hint_english_words` | "…luôn GIỮ NGUYÊN khi gõ (ví dụ: text, cow, API)." | "…bạn muốn TextVN GIỮ NGUYÊN (ví dụ: text, list, cowork). …" | Ví dụ rõ nghĩa hơn; bỏ `API` vì lõi hạ chữ thường (`API` → `api`). Mệnh đề "tối đa 15 ký tự" sai luật — sửa ở E168 |
| `hint_macros` | Windows "…Gõ chữ tắt rồi nhấn phím kết thúc (Tab hoặc Space)." · Linux "Mỗi dòng một mục: gõ tắt = nội dung (ví dụ: vn = Việt Nam)" | Một câu chung: ví dụ `hd = hợp đồng`, ghi chú `#`, `\n`, tối đa 64 ký tự (+ cách bung Tab/Space từ E168) | Ba bản khác nhau về luật → một bản đúng luật lõi (`EXPAND_MAX` = 64) |
| `btn_words_hint` | "Thêm/sửa gõ tắt (ví dụ hd = hợp đồng) và từ tiếng Anh giữ nguyên (ví dụ text, cow)" | "Gõ tắt (hd = hợp đồng) và từ tiếng Anh luôn giữ nguyên (text, cow) — 2 tab" | Nói rõ nút mở cửa sổ có hai tab |
| `tip_diag` | "Kiểm tra xung đột, lỗi bộ gõ & tự động lưu tệp ZIP chẩn đoán…" (Linux) / "Chẩn đoán & xuất log\n…" (Windows) | "Kiểm tra lỗi, xung đột bộ gõ và lưu sẵn tệp ZIP chẩn đoán an toàn (không chứa chữ bạn gõ)" | Một lời cho 3 OS; bỏ "&" |
| `tip_report`, `tip_discuss`, `tip_emoji_guide`, `tip_math_guide` | "Báo lỗi — Mở trang gửi…", "Thảo luận — Mở diễn đàn…", "Emoji — Xem toàn bộ…", "Math & Science — Xem hướng dẫn gõ ký hiệu & công thức" | Chỉ câu mô tả ("Mở trang gửi báo cáo sự cố trên GitHub", "Mở diễn đàn hỏi đáp…", …) | Tên nút đã hiện cạnh gợi ý, không lặp; bỏ "&" |
| `diag_attach_report` | "Hãy đính kèm tệp ZIP này khi bấm [Mở trang báo lỗi] tại:\n%s" · "Hãy đính kèm tệp khi báo lỗi tại \(url)." | "Hãy đính kèm tệp này khi mở báo lỗi tại:\n{url}" | Một câu cho 3 OS |
| `diag_summary_copied_body` (macOS) | "…rồi kéo thả tệp vừa mở trong Finder." | "…, rồi kéo thả tệp ZIP vào." | Một câu cho Windows + macOS |
| `radio_diacritic_new` / `radio_diacritic_old` | "Chuẩn mới (hoà, thuỷ)" / "Cổ điển (hòa, thủy)" | "Dấu mới (hoà, thuỷ)" / "Dấu cũ (hòa, thủy)" | Tên bằng cách người dùng gọi; khớp màn Cài đặt |
| `charset_labels` | "1. Unicode dựng sẵn", "4. Unicode tổ hợp" | "Unicode dựng sẵn", "Unicode tổ hợp" | Bỏ số thứ tự gắn cứng (thứ tự do danh sách quyết định) |
| `menu_state_on` / `menu_state_off` | "Bật gõ tiếng Việt (Đang bật)", "Trợ lý ngữ pháp (Đang tắt)", "Math & Science (Đang bật)" … | `{name} (Đang bật/Đang tắt)` ghép từ `chk_vietnamese`, `grp_assist`, `name_math_science` | Cùng chữ như trước; chỉ tách phần tên để dịch/đổi một chỗ |
| `menu_toggle_tip_linux` | "Bật/tắt tiếng Việt: Ctrl+Shift hoặc Ctrl+Shift+Space" | "Bật/tắt tiếng Việt (Ctrl+Shift hoặc Ctrl+Shift+Space)" | Dấu ngoặc cho nhất quán với Windows/macOS |
| `tip_emoji_guide` | "Emoji — Xem toàn bộ emoji & shortcode (…)" | "Xem toàn bộ emoji và shortcode (…)" | Bỏ "&", bỏ tên lặp |

## Không còn là chữ giao diện (đã chuyển sang test theo id)

`{os} thiếu nút Thảo luận`, `{os} thiếu nút Báo lỗi`, `thiếu \`{label}\``, `Linux/macOS thiếu \`{part}\``, `addButton(withTitle: …)`,
`gtk_button_new_with_label(…)` là câu báo lỗi / mã của test parity, nay kiểm theo id trong `strings.toml` nên không còn nằm trong mã.

## Cách kiểm lại

`cargo xtask gen-ui --check` (catalog khớp bản sinh) · gate `ui-literals` (không chữ cứng mới) · `--ui-snapshot` (ảnh Windows hai tab Gõ tắt/Từ điển, Bảng điều khiển, Bảng Emoji).
