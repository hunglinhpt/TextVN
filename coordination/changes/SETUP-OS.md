# SETUP-OS — nút "Cài & bật" trong **Hướng dẫn** đổi theo hệ điều hành

Yêu cầu chủ repo 2026-12-06: `[Cài & bật TSF]` chỉ đúng trên Windows; Linux và macOS phải tự đổi thành thành phần hệ điều hành của mình.

| Hệ điều hành | Nút | Việc làm | Chữ (id trong `strings.toml`) |
|---|---|---|---|
| Windows | **Cài & bật TSF** | đăng ký TSF + kích hoạt (như cũ; nhãn/gợi ý nay lấy từ danh mục) | `btn_setup_win`, `tip_setup_win` |
| Linux | **Bật trong IBus/Fcitx5** | mở `ibus-setup` hoặc `fcitx5-configtool` (chọn theo `$XMODIFIERS`/`$GTK_IM_MODULE`, mặc định IBus trước); không có công cụ nào ⇒ hộp báo cách cài | `btn_setup_linux`, `tip_setup_linux`, `err_setup_tool_*_linux` |
| macOS | **Bật trong Nguồn nhập** | mở Cài đặt hệ thống › Bàn phím (`x-apple.systempreferences:com.apple.preference.keyboard`) | `btn_setup_mac`, `tip_setup_mac` |

Bài hướng dẫn từng hệ điều hành (`help_setup_win/linux/mac`) gọi đúng tên nút của hệ đó.

- **Mã:** `tv_pick_input_method_tool` (lõi C dùng chung Linux, hàm thuần, kiểm được); `on_setup_input_method` ở cả bản GTK4 và GTK3; `SettingsView.showHelp` (macOS, rawValue 1006); `settings_dialog.rs` (Windows) lấy nhãn từ danh mục.
- **Test:** `config/tests/setup_button_per_os.rs` (3: dương nhãn/gợi ý/hướng dẫn đúng tên; âm không lẫn TSF ↔ IBus/Nguồn nhập; biên ba nhãn khác nhau, chữ lỗi chỉ ở Linux) — đột biến đổi nhãn Linux thành TSF ⇒ cả 3 đỏ;
  `test_settings_model.c::test_pick_input_method_tool` (dương tìm đúng + ưu tiên theo gợi ý; âm không có/không chạy được; biên PATH rỗng/`::`); Swift `HelpWindowTests.testSetupButtonIsMacSpecific`.
- **Chưa kiểm bằng ảnh:** nút mới trên Linux/macOS (không dựng được GTK/AppKit trên máy Windows) — kiểm bằng CI (build GTK4 + GTK3 + test C + test Swift); cần chụp ảnh thật khi có máy Linux/macOS.
