# U-9b — chữ chỉ có ở một hệ điều hành → `data/ui/strings.toml` (hậu tố `_win` / `_mac`)

Tiếp theo U-9a (62 chuỗi). Làm theo từng lô nhỏ theo tệp; mỗi lô hạ mốc `ui_literals_baseline.tsv`.

## Lô A — thông báo "Cài & bật TSF" (Windows, `tray/src/settings_dialog.rs`)

20 chuỗi mới `tsf_*_win` (hộp thông báo kết quả, thiếu tệp, chạy CLI thất bại, đuôi `register.log`, 6 gợi ý theo nguyên nhân).
`tray/src` 153 → 133.

- **Chữ giữ nguyên** từng ký tự; chỉ đổi cách xuống dòng: danh mục dùng `\n` (bộ sinh chỉ cho `\n` và `\\`), `MessageBox` hiểu LF nên người
  dùng thấy y như cũ. Chỗ giữ `{path}`, `{dir}`, `{err}`, `{code}` thay cho `format!`.
- **Không chuyển** (cố ý): chuỗi khớp với nội dung `register.log` của CLI (`"RegisterProfile qua API TSF →"`, `"Đăng ký qua API TSF → 0x80004005"`,
  `"InstallLayoutOrTip"`) — đó là khoá so khớp nhật ký, không phải chữ hiển thị.
- Test: `settings_dialog::tests::u9b_a_thong_bao_tsf_tu_danh_muc` (dương thay chỗ giữ; âm không còn `{`/CR; biên tham số rỗng, đường dẫn registry giữ một `\`);
  đột biến đổi `{path}` → `{pth}` trong bản sinh ⇒ test đỏ.

## Lô B — hộp thông báo khay, kênh Microsoft Store (Windows)

26 chuỗi mới: `tray/src/main.rs` (UAC chặn bản portable, kênh Store từ chối kích hoạt, hỏi đăng ký phạm vi máy, đăng ký chưa hoàn tất, bóng
báo xung đột/chưa bật TSF, hỏi dành Ctrl+Shift, đã có bản chạy), `tray/src/package_bootstrap.rs` (14 lỗi bước cài qua gói MSIX) và
`tray/src/store_win.rs` (khung báo lỗi). Mốc `tray/src` 133 → 107 (tổng 247).

- **Đổi nhỏ có chủ ý:** câu hỏi dành Ctrl+Shift nhắc tên ô trong Bảng điều khiển bằng nháy đơn `'Dành Ctrl + Shift cho TextVN'` thay cho nháy kép
  (bộ sinh không cho `\"`; cùng cách đã dùng ở bài Math & Science). Còn lại giữ nguyên từng ký tự; xuống dòng bằng `\n`.
- **Không chuyển:** `payload thiếu TextVN.exe` (lỗi `io::Error` nội bộ, không hiện cho người dùng), các dòng `store_log(...)`/nhật ký (đã bị bộ
  đếm tính nhưng không phải chữ giao diện — để dọn cuối cùng ở lô nhật ký).
- Test: `package_bootstrap::tests::u9b_b_thong_bao_tu_danh_muc` (dương thay chỗ giữ; âm không `{`/CR; biên tham số rỗng); đột biến `{path}` → `{pth}` ⇒ đỏ.

## Lô C — trợ lý, Math, nhắc cập nhật, hộp gỡ cài đặt (Windows)

21 chuỗi mới (`assist_*`, `overlay_summary_*`, `conflict_*`, `diag_report_tail_win`, `toast_math_*`, `math_mode_*`, `upgrade_*`,
`uninstall_{store,portable}_ask_win`): `tray/src/{assist,conflict_notice,diag_summary,ipc_server,lib,menu}.rs` và
`adapters/windows-tsf/src/{assist,overlay}.rs`. Chữ giữ nguyên từng ký tự; hộp gỡ cài đặt xuống dòng bằng `\n` (MessageBox hiểu LF).
Đuôi "(+N lỗi khác)" dùng chung một mục cho khay và lớp phủ TSF (G22) — khoảng trắng đứng trước do mã gọi thêm.

- Test: `assist::tests::u9b_c_toast_tu_danh_muc`, `conflict_notice::tests::u9b_c_balloon_tu_danh_muc`,
  `tests::u9b_c_nhac_nang_cap_tu_danh_muc` (dương thay chỗ giữ; âm không sót `{`; biên 1 xung đột không có đuôi, tham số rỗng).
  Đột biến `{n}` → `{x}` ⇒ test đỏ.
- **Đổi nhỏ có chủ ý:** toast bật Math & Science đổi "gõ `a, \can…" thành "phím dấu nháy ngược rồi a, \can…" — cổng `e160` cấm backtick trong chữ giao diện (Markdown thô); nghĩa không đổi, khớp bài Math & Science.

## Lô D — Linux (GTK4 + GTK3, bảng emoji) và macOS (menu bar, gỡ cài đặt, quyền, xem trước tài liệu)

17 chuỗi `_linux` + 22 chuỗi `_mac` (dòng "Phím chuyển" của Linux ghép `LBL_SWITCH_KEY` + `VAL_SWITCH_KEY` đã có — trước đây chép tay). **Hai tệp GTK `settings_window.c` / `settings_window_gtk3.c` dùng chung một mục** (trước đây mỗi tệp một bản
chép) — bớt đúng phần trùng mà U-8 sẽ phải hợp nhất. `printf` (`%s`, `%u`, `%@`, `%d`) đổi sang chỗ giữ `{ten}` + `tv_ui_fmt` / `UiStrings.fmt`.

- Chữ giữ nguyên từng ký tự, trừ hai chỗ đổi nhỏ có chủ ý vì cổng `e160` cấm backtick trong chữ giao diện: `lệnh `textvn`` → `lệnh ‘textvn’`;
  gợi ý Math ở macOS `leader `` → `phím dấu nháy ngược làm leader`.
- **Không chuyển (cố ý):** báo cáo chẩn đoán macOS dạng Markdown (có khối mã ```), lý do vi phạm giao thức IPC (`IpcServer.swift` — chuỗi nội bộ/nhật ký).
- Test: `config/tests/u9b_d_os_strings.rs` (5 test: chỗ giữ khớp mã gọi, không printf/backtick, hai tệp GTK/Swift không chép tay, không lẫn hệ khác);
  `test_emoji_picker.c` (aux đúng câu + bộ đệm nhỏ); `TextVNAppTests` heartbeat khớp từng ký tự. Đột biến `{lock}` → `{lck}` ⇒ đỏ.
- Chưa biên dịch được C/Swift trên máy Windows này — kiểm chứng trên CI Linux/macOS.
