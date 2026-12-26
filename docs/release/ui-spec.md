# Bảng điều khiển TextVN — đặc tả UI thống nhất (Windows + Linux + macOS)

> Một bảng điều khiển, cùng tuỳ chọn, cùng nhãn, cùng thứ tự trên CẢ 3 nền tảng
> (0.2.14 — yêu cầu chủ repo "buộc phải giống nhau").
> Code: Windows `tray/src/settings_dialog.rs` (Win32 thuần) · Linux
> `adapters/linux-settings/src/settings_window.c` (GTK4) + `settings_model.c` (logic, không GTK)
> · macOS `adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift` (SwiftUI).
> **Nguồn chữ (G22):** mọi nhãn, gợi ý, bài hướng dẫn, thông báo dùng chung nằm ở `data/ui/strings.toml`
> (`cargo xtask gen-ui` sinh mã cho 3 hệ điều hành); mã giao diện chỉ gọi hằng sinh ra. Quy ước id: `DOC-STYLE.md` §5.
> Test `labels_match_linux_settings_panel` (tray) đối chiếu nhãn từng chữ giữa
> Windows ↔ Linux ↔ macOS trong CI.

## 1. Bố cục

```
┌ TextVN - Bảng điều khiển ─────────────────────────────────────────────┐
│ ┌ Điều khiển ───────────────────────────────────────────────────────┐ │
│ │ Bảng mã: [Unicode dựng sẵn ▾]          Kiểu gõ: [Telex ▾]          │ │
│ │ Phím chuyển:  Ctrl + Shift   (hoặc Ctrl + Shift + Space)          │ │
│ └───────────────────────────────────────────────────────────────────┘ │
│ ┌ Tùy chọn gõ ──────────────────────────────────────────────────────┐ │
│ │ [x] Bật gõ tiếng Việt                 (•) Dấu mới (hoà, thuỷ)      │ │
│ │ [x] Khôi phục từ tiếng Anh khi gõ sai ( ) Dấu cũ (hòa, thủy)       │ │
│ │ [x] Đặt dấu tự do                     [x] Tự viết hoa chữ đầu câu  │ │
│ │ [ ] Quick Telex (cc→ch, nn→ng…)       [ ] Gõ tắt cả khi tắt tiếng Việt │
│ └───────────────────────────────────────────────────────────────────┘ │
│ ┌ Hệ thống (chỉ Windows) ───────────────────────────────────────────┐ │
│ │ [ ] Khởi động cùng Windows            [x] Bật hội thoại này khi khởi động │
│ │ [x] Dành Ctrl + Shift cho TextVN (tắt phím đổi bàn phím của Windows)  │ │
│ └───────────────────────────────────────────────────────────────────┘ │
│ [?Hướng dẫn] [ℹThông tin] [⌨Gõ tắt & Từ điển...] [↺Mặc định] [⬇Ẩn vào khay]¹ [⏻Thoát]¹ │
└───────────────────────────────────────────────────────────────────────┘
```

¹ Chỉ Windows (0.2.72): **"Ẩn vào khay"** đưa cửa sổ về khay nhưng bộ gõ VẪN CHẠY (nút X và Esc làm
như vậy); **"Thoát"** tắt hẳn ứng dụng — tên cũ "Đóng"/"Kết thúc" khiến người dùng tưởng Đóng là tắt
ứng dụng. Nút đăng ký bộ gõ (Windows **Cài & bật TSF**; Linux **Bật trong IBus/Fcitx5**; macOS **Bật trong Nguồn nhập** — tên đổi theo thành phần của từng hệ điều hành) không nằm trên hàng nút chính mà đặt trong cửa sổ **Hướng dẫn** (E65) để giữ hàng chính gọn 7 nút mà người dùng bản portable / Windows 11 Enterprise 23H2+ vẫn chủ động đăng ký lại và xem chẩn đoán `register.log` được. **Mọi nút có biểu tượng
và gợi ý (tooltip)** trên cả 3 nền tảng; Linux/macOS chỉ có "Đóng" (đóng cửa sổ, không có gì để
thoát; macOS có "Thoát TextVN" ở menu bar). Linux không có nhóm "Hệ thống": IBus/Fcitx5 tự chạy cùng phiên đăng nhập,
không có tiến trình khay riêng; bảng mở từ menu IBus/Fcitx5 ("Cài đặt TextVN…") hoặc
launcher ứng dụng. ² macOS dùng bố cục SwiftUI riêng nhưng **cùng nhãn + cùng thứ tự
tuỳ chọn**; các hàng riêng của macOS (`Khởi động cùng OS`, `Gõ không gạch chân
(Non-preedit)`, `Chạy ngầm trong menu bar`) nằm ở nhóm "Hệ thống" và không phá parity.

> Quy tắc cứng cho nhãn dài (sự cố "gõ sa" 2026-10-03): **nhãn checkbox/radio luôn
> chiếm trọn bề rộng cột** — không bao giờ thu hẹp để nhét thêm nút cùng hàng, vì ở
> màn hình DPI nhỏ chữ sẽ bị cắt. (UI-MERGE 0.2.105: hai nút "Gõ tắt..." + "Từ điển EN..." đã gộp thành MỘT nút "Gõ tắt & Từ điển..." mở cửa sổ 2 tab — hàng nút chính còn 6 nút.)
>
> **Quy tắc cứng bố cục (QA-106, sau lỗi 0.2.105 — gate `qa106_layout_tests`):**
> 1. Mọi control nằm TRỌN trong một khung nhóm (dưới tiêu đề khung) hoặc ở hàng nút cuối; không
>    control nào chồng control khác hay tràn vùng client. Thêm tuỳ chọn ⇒ nới khung + chiều cao
>    cửa sổ, KHÔNG nhét vào khoảng trống sát mép (lỗi "Gợi ý emoji khi gõ :" bị che, E148).
> 2. Hàng nút: Windows ĐO chữ thật bằng font của nút rồi chia hàng từ mép trái tới mép phải,
>    khoảng cách bằng nhau, phần dư chia đều (`button_row_layout`) — không nút nào cắt chữ, không
>    lỗ hổng; cả 6 nút có biểu tượng đầu nhãn.
> 3. Windows: `&` trong nhãn BUTTON/STATIC/nút TaskDialog là dấu phím tắt ⇒ luôn qua
>    `win_label` (nhân đôi `&`) — nhãn chung giữ `&` tự nhiên cho GTK/AppKit (E148).
> 4. Control con Win32 chỉ tạo qua `create_control_ex` (`WS_CHILD | WS_VISIBLE`) + font GUI theo
>    DPI; cửa sổ phụ dùng CÙNG lưới thiết kế + `COMPACT_SCALE` với Bảng điều khiển (E149).

## 2. Tuỳ chọn ↔ khoá cấu hình

| Nhãn | Khoá | Mặc định |
|---|---|---|
| Bảng mã: Unicode dựng sẵn / Unicode tổ hợp / TCVN3 (ABC) / VNI Windows | `config.output_charset` = `unicode_precomposed` / `unicode_decomposed` / `tcvn3` / `vni_windows` | Unicode dựng sẵn |
| Kiểu gõ: Telex / VNI / VIQR / Telex đơn giản | `config.method` = `telex` / `vni` / `viqr` / `simple_telex` | Telex |
| Bật gõ tiếng Việt | `state.json` `global_enabled` (Windows/Linux); macOS: trạng thái toàn cục trong AppDelegate (menu bar + SettingsView cùng một nguồn) | bật |
| Dấu mới / Dấu cũ | `config.diacritic_style` = `new` / `old` | Dấu mới |
| Khôi phục từ tiếng Anh khi gõ sai | `config.auto_restore_english` | bật |
| Đặt dấu tự do | `config.free_marking` | bật |
| Tự viết hoa chữ đầu câu | `config.auto_capitalize` | bật |
| Quick Telex | `config.quick_telex` | tắt |
| Gõ tắt cả khi tắt tiếng Việt | `config.allow_macro_when_vi_off` | tắt |
| Math & Science (P11) | `config.math.enabled` — checkbox trong "Tùy chọn gõ" + mục menu khay/menu bar (ngay dưới "Trợ lý ngữ pháp" ở Windows) + nút trong Hướng dẫn | **tắt** |
| Khởi động cùng Windows | `HKCU\…\Run\TextVN` | tắt |
| Bật hội thoại này khi khởi động | `config.show_dialog_on_startup` | bật |
| Dành Ctrl + Shift cho TextVN | `HKCU\Keyboard Layout\Toggle` (`Layout Hotkey`/`Language Hotkey` ≠ Ctrl + Shift) — cài đặt của Windows, không nằm trong config | bộ cài chọn sẵn |
| Gõ tắt & Từ điển... (UI-MERGE: 1 nút mở cửa sổ 2 tab) | tab 1 `config.macros[]`, `config.macro_trigger` (`tab`/`space`); tab 2 `config.english_words[]` (chuẩn hoá trim/lowercase/a–z/dedupe — CÙNG quy tắc 3 nền tảng) | trống, Tab |

File: Windows `%APPDATA%\TextVN\`, macOS `~/Library/Application Support/TextVN/`, Linux `$XDG_CONFIG_HOME/TextVN/` (mặc định `~/.config/TextVN/`).

## 3. Hành vi chung

- **Lưu ngay** khi đổi (không có nút Áp dụng). IME đọc lại file ở phím kế tiếp (Linux: theo
  mtime; Windows: tray phát `ConfigReload`/`StateUpdate` qua IPC).
- **Vá từng khoá** trên file mới nhất (`textvn_config::SettingsDoc`, C API
  `ffi/include/textvn_settings.h`): giữ nguyên gõ tắt, emoji, `english_words` và khoá người
  dùng tự thêm; ghi nguyên tử (tmp → fsync → rename); file hỏng được giữ thành `.bak`.
- **Theo trạng thái ngoài**: bấm Ctrl+Shift khi bảng đang mở → ô "Bật gõ tiếng Việt" cập nhật
  (Windows: `WM_UPDATE_TRAY_STATE`; Linux: `GFileMonitor` trên thư mục cấu hình).
- **Mặc định**: mọi tuỳ chọn gõ về mặc định; **không** xoá bảng gõ tắt (như UniKey).
- **Bàn phím**: Tab/Shift+Tab di chuyển, Esc đóng cửa sổ.
- **Popup "Thông tin"** — CÙNG nội dung trên 3 nền tảng (0.2.32, test
  `about_text_matches_every_platform` của tray đối chiếu từng chữ):

  ```
  TextVN <phiên bản>
  Bộ gõ tiếng Việt thông minh, đa nền tảng (Windows, macOS, Linux)

  Phát triển bởi: (C) 2026 Bui Hung Linh - LinhBH.CoM
  Giấy phép: GPL-3.0-or-later
  https://github.com/hunglinhpt/TextVN
  ```

  Windows `tray/src/settings_dialog.rs` (`ABOUT_TAGLINE`/`ABOUT_DETAILS`) · Linux
  `adapters/linux-settings/src/settings_model.c` (`tv_about_text`) · macOS
  `adapters/macos-app/Sources/TextVNAppLib/AppInfo.swift` (popup trong Settings và mục
  About của menu bar cùng đọc `AppInfo.aboutMessage`).
- **Cửa sổ "Hướng dẫn"** — tích hợp nút **[Chẩn đoán & xuất log]** nổi bật đầu tiên (Windows dùng `TaskDialogIndirect` dạng Command Links + `TDF_SIZE_TO_CONTENT` không bao giờ cắt nút ở mọi mức DPI; Linux GTK4/GTK3 tách hàng 1 `suggested-action`; macOS `NSAlert`), nút **[Cài & bật TSF]** (riêng Windows), **[Math & Science]**, **[Emoji]** (UI-HELP-2: mở `docs/EMOJI_GUIDE.md` — toàn bộ emoji + shortcode + emoticon, SINH từ danh mục, test `emoji_guide_doc` giữ đồng bộ), **[Thảo luận]** (`https://github.com/hunglinhpt/TextVN/discussions`) và **[Báo lỗi]** (`https://github.com/hunglinhpt/TextVN/issues`) trên cả 3 nền tảng (test `help_window_links_match_every_platform` đối chiếu đồng bộ). **Bố cục rộng thay vì cao** (UI-HELP-2, chủ repo 2026-12-03): Windows đặt `cxWidth` = `HELP_DIALOG_WIDTH_DLU` (420 DLU ≈ 630 px), macOS đưa nội dung vào `accessoryView` cuộn rộng 700 pt (các nút một hàng ngang), Linux GTK4/GTK3 cho nhãn tới `TV_HELP_MAX_WIDTH_CHARS` = 110 ký tự/dòng (hộp thông báo thường giữ 70). Sau khi chẩn đoán, hộp thoại kết quả hiển thị ngay phát hiện chính kèm **[Mở thư mục tệp ZIP]** (Windows/Linux; macOS tự mở Finder chọn sẵn tệp), **[Copy tóm tắt lỗi]** (Windows/macOS) và **[Mở trang báo lỗi]**.

## 4. Cửa sổ "Gõ tắt & Từ điển" (UI-MERGE: 2 tab — tab 0 "Gõ tắt", tab 1 "Từ điển EN"; nhãn nút/tab từ `data/ui/strings.toml` qua `cargo xtask gen-ui` cho cả 3 OS)

### 4.1 Tab Gõ tắt

- Ô văn bản, mỗi dòng `gõ tắt = nội dung`; dòng trống / bắt đầu bằng `#` bỏ qua;
  `\n` = xuống dòng, `\\` = dấu `\`. Định dạng dùng chung: `config/src/macro_text.rs`.
- Kiểm tra khi bấm **Lưu**: thiếu `=`, chữ tắt rỗng/có khoảng trắng/dài quá 32 ký tự,
  nội dung rỗng/dài quá 64 ký tự (giới hạn `ime_result_v1`), trùng chữ tắt (không phân biệt
  hoa thường). Lỗi → báo "Dòng N: …", bôi đen dòng sai, không lưu gì.
- "Bung gõ tắt bằng phím: (•) Tab ( ) Space" → `macro_trigger`.
- Gõ tắt khớp **đầu từ** (không bung giữa chữ `xcty`), và bị huỷ sau Home/End/phím điều
  hướng/Ctrl+V… để không bao giờ xoá nhầm chữ.
- "Gõ tắt cả khi tắt tiếng Việt": khi tắt VN, chữ đang gõ được giữ trong vùng soạn (gạch
  chân) tới hết từ để có thể bung gõ tắt — không xoá lùi chữ đã nằm trong ứng dụng.

### 4.2 Tab Từ điển EN (cả 3 nền tảng, 0.2.13+)

- Mỗi dòng một từ tiếng Anh; chỉ chữ a–z; `#` = ghi chú; chuẩn hoá lowercase + khử
  trùng lặp khi lưu (cùng quy tắc ở `tray::normalize_word_list`,
  `config::SettingsDoc::set_english_words_text` — một hành vi cho cả 3 UI).
- Từ trong danh sách thắng mọi phỏng đoán engine (kể cả `cow`→`cơ`) — xem
  `docs/specs/language-detection.md` §2 cấp 6c.
- Lưu CẢ HAI tab một lần (một lần ghi `config.json`), đổi một tab không mất tab kia; hủy/lỗi không đổi gì (test P/N/B: `uimerge_save_both_tables_pnb` Rust + `test_english_words_pnb` C). Windows: nút hàng chính → hộp thoại 2 tab; Linux: nút hàng chính → cửa sổ GTK notebook; macOS: nút hàng chính → sheet TabView. Mở đúng tab đã chọn trước đó. Lưu → broadcast reload ngay.

## 5. Emoji — bảng đầy đủ + bảng gợi ý `:` (QA-106)

- **Một mục menu** trên khay Windows / menu bar macOS / menu IBus–Fcitx5 mở **Bảng Emoji đầy
  đủ** (Windows: "Bảng Emoji (Ctrl+Alt+E)"; Ctrl+Alt+E từ hook terminal cũng mở bảng này). Không
  có mục thứ hai "bảng nhẹ" (bản 0.2.105 có 2 mục trên Windows — gây rối).
- **Bảng đầy đủ:** 8 tab nhóm · lưới 10×7 hết bề rộng · **dòng chú thích dưới lưới, hết bề rộng**
  (glyph lớn + `:shortcode:` / từ khoá VI · EN, quá dài thì "…") · footer cách dùng (tự xuống
  dòng) + "Tài liệu đầy đủ". Không có khung chi tiết bên phải (cũ 130 px: cắt chữ, tốn chỗ — E150).
  Hiệu năng (Windows): lưới đã vẽ được giữ thành ảnh, rê chuột chỉ vẽ lớp phủ ô trỏ + dòng chú
  thích; đổi nhóm/cuộn mới vẽ lại lưới.
- **Bảng gợi ý `:`** (session là nguồn trạng thái): danh sách DỌC dưới caret (↑/↓ khớp hướng),
  mỗi hàng "glyph  `:shortcode:`"; MỖI lần cập nhật đo lại chữ và đổi kích thước theo danh sách
  mới (gõ nhanh `:smile` luôn thấy đúng kết quả cho chữ vừa gõ); bảng đứng yên khi caret chạy
  cùng dòng; click chọn ⇒ chèn đúng mục đang hiện VÀ đóng bảng ngay (E147).

## 6. Nhận diện EN/VI (không có UI riêng — hành vi engine)

- Bật/tắt bằng checkbox "Khôi phục từ tiếng Anh khi gõ sai" (`auto_restore_english`).
- Tab gợi ý từ EN + Escape khôi phục: hành vi engine, không cần cấu hình.
- Quy tắc đầy đủ: `docs/specs/language-detection.md`.

## 7. Icon — một thiết kế cho 3 nền tảng

| Ngữ cảnh | Thiết kế | Nguồn |
|---|---|---|
| Icon ứng dụng | Badge bo góc chữ V (hồng #C2185B), gradient trắng→#FCE4EC | `resources/icons/textvn_v.svg` → PNG/ICO/ICNS |
| Trạng thái **V** (đang gõ tiếng Việt) | Badge chữ V, màu hồng–tím | Windows `textvn_v.ico`; Linux `textvn_v.svg/png`; macOS menu bar chữ "[V]" + tint `systemPink` |
| Trạng thái **E** (tiếng Anh) | Badge chữ E, màu xanh dương #0288D1 | Windows `textvn_e.ico`; Linux `textvn_e.svg/png`; macOS "[E]" + tint `systemBlue` |
| Lỗi | — | macOS tint `systemOrange` (riêng macOS) |

Sinh lại PNG/ICNS: `cargo xtask gen-app-icons` (E59 thay script Python; nguồn sự thật là 2 SVG, glyph chữ là vector dựng sẵn trong `xtask/src/art_icons.rs` — deterministic mọi máy)

### 7.1 Biểu tượng TextVN mờ ở đầu bảng nổi (BRAND-1, chủ repo 2026-12-27)

Bảng nổi hiện trong ứng dụng khác, không có thanh tiêu đề; biểu tượng mờ cho biết bảng này của TextVN. Cỡ 16 DIP, độ đậm 50 %,
không bấm được, không đổi vùng bấm của nội dung.

| Bảng | Windows | macOS | Linux |
|---|---|---|---|
| Trợ lý | trước dòng "N lỗi trong câu vừa gõ" | không (bảng ứng viên do macOS vẽ) | chữ `TextVN` xám phía trên danh sách |
| Danh sách emoji `:` | dòng đầu: biểu tượng + chữ `TextVN` xám | không (như trên) | như trên |
| Bảng emoji trong ứng dụng | cuối thanh tìm kiếm | cuối thanh tìm kiếm | không (đã có dòng "Emoji" của TextVN) |
| Bảng Emoji đầy đủ | trước dải tab | cửa sổ có thanh tiêu đề | cửa sổ có thanh tiêu đề |

Hình trên Windows là biểu tượng V ở khay (`adapters/windows-ui/src/brand.rs`, ảnh sinh bằng `cargo xtask gen-tray-icons`);
macOS là biểu tượng ứng dụng. IBus và Fcitx5 tự vẽ bảng gợi ý và chỉ nhận chữ (`LC_BRAND_NAME`); IBus nhận thêm màu xám, Fcitx5
dùng màu của giao diện người dùng đang chọn.

## 8. Trợ lý ngữ pháp — panel cạnh con trỏ (Assist)

> Đặc tả **UI hiển thị** của Trợ lý ngữ pháp (Phần 4). Nguồn: `docs/50-assist/P4-0-MASTER-PLAN.md`
> §4.1–§4.5 + §6 (D4 · D11 · D12 · D13 · D30 · D38) · định dạng render chuẩn:
> `textvn-cli assist show` (D38) · code Windows: `adapters/windows-tsf/src/assist.rs` (`OverlayView`).
>
> **Trạng thái parity (cập nhật 2026-10-22, CI 7/7 xanh):** Windows ⏳ (overlay TSF/Mode 1 + Mode 2/A3, chờ verify GUI app thật) · macOS ⏳ (`AssistModel.swift` + IMK candidate + `Cmd+Z` undo, chờ verify máy thật) · Linux ⏳ (Fcitx5 và IBus đều đã nối + precondition D12 + undo, chờ verify máy thật) · **Settings cả 3 OS ✓** (khung "Trợ lý ngữ pháp" Win32/SwiftUI/GTK4 nhãn khớp nhau). Mặc định tắt hoàn toàn (`mode:"off"`, `auto_fix:"off"`).
>
> **Tự học + Dream RSI (0.2.74):** khung "Trợ lý ngữ pháp" của Cài đặt có thêm một hàng chung 3 OS — ô *Tự học từ và cách sửa bạn hay dùng (chỉ trên máy này)* (bật mặc định), nút *Xóa dữ liệu đã học* (hộp thoại xác nhận, mặc định "Không") và dòng số liệu *Đã học: N từ · M cặp sửa  |  Dream RSI: tiết kiệm X% số phím (K ký tự)*. Nút xóa mờ khi chưa có dữ liệu. Không học ở ô mật khẩu/terminal; không gửi đi đâu.



### 8.1 Nội dung panel

| Thành phần | Nội dung | Ghi chú |
|---|---|---|
| Câu vừa gõ | Câu đang gõ (chỉ phần cuối, tối đa **96 ký tự Unicode**; có `…` nếu bị cắt) | Chỉ hiện ở **điểm hiển thị**: kết thúc câu `.` `!` `?` hoặc gọi lại bằng `Ctrl+Shift+G` (D11) |
| Lỗi gạch đỏ | Vạch `^` (render **màu đỏ**) đúng span lỗi trong câu | Tối đa **3 lỗi**; phần dư gộp `(+N lỗi khác)` |
| Gợi ý | **1–3 gợi ý** (mỗi lỗi 1 gợi ý) kèm **thông điệp tiếng Việt ngắn** (vd `Lặp từ: "của của"`) | Lỗi **chỉ gợi ý** (không auto-fix) vẫn hiện nhưng **không** tự sửa |
| Hàng phím | `↑/↓ chọn lỗi · Enter sửa · Alt+1…3 gợi ý · Esc đóng` | Chuỗi **tĩnh** — không chứa nội dung người dùng (S2) |

### 8.2 Phím

| Phím | Tác dụng |
|---|---|
| `↑` / `↓` | Chọn lỗi trước / kế (vòng tròn) |
| `Enter` | Áp dụng gợi ý của lỗi đang chọn (A2 — Backspace+Type + precondition D12) |
| `Alt+1`…`Alt+3` | Chọn **và** áp dụng gợi ý thứ `n` |
| `Esc` | Đóng panel, **không** sửa |
| `Ctrl+Shift+G` | Gọi lại (kiểm tra + hiện panel nếu còn lỗi) |
| Phím khác | Đóng panel rồi để phím đi tiếp (gõ tiếp = tự tắt) |

### 8.3 Hành vi chung (3 nền tảng)

- **Không chiếm focus**: panel hiện **cạnh con trỏ**, không kéo focus về app (D4/D30).
- **Tự tắt**: click ra ngoài · **8 s** không tương tác · app đổi focus · gõ tiếp · `Esc`.
- **Mode 2 — "tự sửa cả câu" (A3)**: chỉ luật **objective** được tự sửa; có **precondition D12** (caret ở cuối câu + câu do chính ta gõ) → thiếu precondition thì **không sửa, chỉ gợi ý**; hộp thoại "Đã sửa N lỗi" + `Ctrl+Z` (giữ **5 s**).
- **A11y/riêng tư**: nhãn tiếng Việt · bàn phím đầy đủ · dark mode · **không** đưa nội dung câu vào accessibility tree; **không** log/ghi file nội dung câu (chỉ số lỗi) — S2.
- **Điểm kiểm tra ≠ điểm hiển thị** (D11): `space` `,` `;` `:` chỉ kiểm tra **im lặng**, không hiện panel.

### 8.4 Checklist kiểm thử giao diện thủ công (Manual UI Verification Checklist)

| STT | Bước kiểm thử | Thao tác | Kết quả mong muốn | Windows (TSF) | macOS (IMK) | Linux (Fcitx5/IBus) |
|---|---|---|---|:---:|:---:|:---:|
| 1 | Cài đặt mặc định | Mở bảng Cài đặt | Nhóm "Trợ lý ngữ pháp": Chế độ = "Chỉ gợi ý" (mặc định bật, vòng 26) kèm dòng mô tả bên dưới (đổi theo chế độ); **không còn ô "Tự động sửa"** (0.2.75) | □ | □ | □ |
| 2 | Bật Mode 1 (Chỉ gợi ý) | Chọn Chế độ = "Chỉ gợi ý", lưu | Icon nhận cấu hình qua IPC; gõ câu có lỗi (`tôi tôi đi học.`) | Hiện popup/candidate list cạnh con trỏ với 1-3 lỗi; không tự sửa text | □ | □ | □ |
| 3 | Chọn gợi ý Mode 1 | Bấm phím chọn lỗi (1/Enter/click) | Thay thế lỗi bằng từ gợi ý qua Backspace+Type; caret ở vị trí hợp lệ | □ | □ | □ |
| 4 | Bật Mode 2 (Tự sửa lỗi) | Chọn Chế độ = "Tự sửa lỗi an toàn", lưu (một lựa chọn) | Gõ câu có lỗi khách quan (`hôm nay tôi đi học .`) rồi bấm dấu chấm | Tự sửa thành `Hôm nay tôi đi học.`; hiện thông báo toast nhẹ | □ | □ | □ |
| 5 | Hoàn tác Undo Mode 2 | Bấm `Ctrl+Z` (Windows/Linux) hoặc `Cmd+Z` (macOS) trong 5 giây sau auto-fix | Khôi phục chính xác đuôi câu cũ trước khi sửa | □ | □ | □ |
| 6 | Hết hạn hoàn tác | Đợi quá 5 giây rồi bấm `Ctrl+Z` / `Cmd+Z` | Undo của ứng dụng hoạt động bình thường, không khôi phục text cũ | □ | □ | □ |
| 7 | Precondition D12 | Bôi đen hoặc di chuyển con trỏ trước khi gõ phím trigger | Không kích hoạt auto-fix; không làm xáo trộn text của ứng dụng | □ | □ | □ |
| 8 | Tắt hoàn toàn (Kill-switch) | Chọn Chế độ = "Tắt" trong Cài đặt hoặc menu tray | Mọi xử lý assist ngừng ngay lập tức, pass-through 100% | □ | □ | □ |
