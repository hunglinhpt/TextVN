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
