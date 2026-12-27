# MATH-5 — Cập nhật chuỗi giao diện 3 OS (`gen-ui`), tài liệu hướng dẫn Math & cổng kiểm chứng

## Thay đổi chính
- **`data/ui/strings.toml` + 5 tệp sinh mã `cargo xtask gen-ui`**:
  - Cập nhật `help_math_body` và `tip_math_mac` phản ánh đủ 4 phím tắt Math đã chạy trên cả Windows, macOS và Linux (`Ctrl+Shift+M`, `Ctrl+Alt+M`, `Ctrl+Alt+Space`, `Ctrl+Alt+V`), không chứa backtick (E160) và không dùng cụm "sticky math".
- **`docs/MATH_SCIENCE_GUIDE.md` (song ngữ VI-EN 1:1, chuẩn `DOC-STYLE.md`)**:
  - Cập nhật mục 1 (`Ctrl+Shift+M` 3 OS), mục 5 (mẫu LaTeX tới 512 ký tự cho `\mat3x3`/`\mat4x4`/`\det3`/`\hpt3`/`\cases3`), mục 7 (`Ctrl+Alt+M` 3 OS), mục 8 (AltGr 3 OS gồm `<` ≤ và `>` ≥), và thay mục 9 "Chưa dùng được" bằng hướng dẫn đầy đủ cho **Bảng ký hiệu nhanh (`Ctrl+Alt+Space`)** và **Dán công thức theo ứng dụng (`Ctrl+Alt+V`)**.
- **`docs/user-guide.md`**:
  - Cập nhật mục 11 nêu đủ 4 phím tắt Math dùng chung Windows, macOS và Linux.
- **`core/tests/readme_download_links.rs`**:
  - Đổi cổng E237 sang kiểm chứng nhất quán cả 4 phím tắt đã nối trên `docs/user-guide.md`, `docs/MATH_SCIENCE_GUIDE.md` (VI+EN 1:1) và `data/ui/strings.toml`, đồng thời chặn hồi quy cụm "sticky math" và mục 9 lỗi thời.

## Kiểm chứng
- `cargo run -p xtask -- gen-ui` + `sf9_repo_ban_sinh_khop_nguon_va_khong_chep_tay`
- `cargo test -p textvn-core --test readme_download_links --test math_guide_examples --test emoji_detail_e160`
- `cargo run -p xtask -- hygiene-docs` & `regression-index`
