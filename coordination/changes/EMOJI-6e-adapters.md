# EMOJI-6e (adapters 3 OS) — mở "Bảng Emoji đầy đủ" từ menu hệ thống

## VI
- **Windows** (`tray`): menu khay "Bảng Emoji đầy đủ..." (`ID_OPEN_EMOJI_BROWSER`) → popup BROWSER 560×460 theo DPI (lưới 10×7 toàn nhóm, khung chi tiết bên phải, footer usage + nút tài liệu mở `url_emoji_guide` qua ShellExecuteW chỉ-https). D2D + GDI fallback; click chèn bằng SendInput có tag (không cướp focus).
- **macOS** (`macos-app`): menu bar "Bảng Emoji đầy đủ..." → `EmojiBrowserView` (SwiftUI, 600×480) dùng C ABI `ime_emoji_picker_*` layout BROWSER + `ime_emoji_entry_detail`; chèn = chép clipboard + thông báo "dán bằng ⌘V".
- **Linux**: `textvn-settings --emoji` mở `emoji_browser_window.c` (GTK3+GTK4, FlowBox 10 cột, chi tiết, footer); menu IBus property `TextVN.EmojiBrowser` và Fcitx5 action `textvn-emoji-browser` đều gọi `--emoji`. Chèn = clipboard + dòng trạng thái.
- Test: `e6e_browser_mode_geometry_va_hit_test` (tray, chạy mọi OS); FFI test `e6e_browser_layout_va_entry_detail`; session test BROWSER. Swift/C chỉ kiểm bằng CI (không có toolchain local).

## EN
All three OS get a "full Emoji table" entry point wired to the same `EmojiPicker` BROWSER layout + `ime_emoji_entry_detail`: Windows tray popup, macOS menu-bar SwiftUI window, Linux `textvn-settings --emoji` (also bound to IBus property and Fcitx5 action). Insert = clipboard on macOS/Linux, tagged SendInput on Windows.
