<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# ADR-016 — Cửa sổ Cài đặt Linux: một nguồn cho GTK4 và GTK3

- **Trạng thái / Status**: ✅ Accepted (2026-12-07)
- **Ngữ cảnh / Context**: `UI-STRINGS-PLAN.md` (U-8), G22 (không duplicate nghiệp vụ/UI), `docs/release/ui-spec.md`.

---

## Tiếng Việt

### Bối cảnh
Bảng điều khiển Linux có hai tệp gần như giống hệt: `settings_window.c` (GTK4, Debian 12 / Ubuntu 22.04 trở lên) và
`settings_window_gtk3.c` (GTK3, RHEL/Rocky/AlmaLinux 8). Mỗi thay đổi (thêm nút, đổi bố cục, sửa lỗi) phải làm hai lần và đã
từng lệch nhau (E-lớp "GTK3 thiếu so với GTK4"). Khác biệt thật sự chỉ là **tên hàm GTK** (≈ 20 cặp): `gtk_box_append` ↔
`gtk_box_pack_start`, `GtkDropDown` ↔ `GtkComboBoxText`, `GtkCheckButton` ↔ `GtkRadioButton`, bắt phím Esc, `show_all`…

### Quyết định
1. **Một tệp nguồn `settings_window.c`** biên dịch cho cả hai bản GTK; không còn `settings_window_gtk3.c`. CMake chọn GTK4 hay GTK3
   (`TEXTVN_GTK_MAJOR`) nhưng cùng một nguồn.
2. **Lớp tương thích mỏng `gtk_compat.h`**: hàm `static inline tvg_*` bọc đúng chỗ hai bản khác API (cửa sổ, hộp, khung cuộn, ô đánh
   dấu/radio, ô thả xuống, Esc đóng). Chọn bản theo `GTK_MAJOR_VERSION`; **`settings_window.c` không có `#if` theo phiên bản GTK**.
3. **Quy tắc thêm tính năng**: sửa MỘT tệp. Cần một lời gọi GTK mà hai bản khác nhau ⇒ thêm `tvg_*` vào `gtk_compat.h` (cả hai nhánh),
   không rẽ nhánh trong `settings_window.c`. Gate `config/tests/u8_linux_settings_single_source.rs` khoá: tên API riêng của một bản không
   được xuất hiện ngoài `gtk_compat.h`; mọi `tvg_*` đang dùng phải được định nghĩa.

### Hệ quả
- Một bản sửa cho hai bản GTK; không còn "parity 1:1" bằng tay giữa hai tệp.
- Hành vi GTK4 giữ nguyên (cùng lời gọi, qua hàm bọc). GTK3: thêm `vexpand` cho khung cuộn (không tác dụng), đặt lại `tabs_destroy_id`
  sau khi cửa sổ con bị huỷ (an toàn hơn).
- Rủi ro: máy phát triển Windows không biên dịch được C/GTK ⇒ kiểm chứng bằng CI Linux (GTK4 trên Debian/Ubuntu + GTK3 trong
  container RHEL-họ, `-Wall -Wextra -Werror`).
- **Revisit trigger**: khi bỏ hỗ trợ GTK3 (RHEL 8 hết hạn) ⇒ xoá nhánh `!TVG_GTK4` trong `gtk_compat.h`.

---

## English

### Context
The Linux control panel had two near-identical files: `settings_window.c` (GTK4, Debian 12 / Ubuntu 22.04+) and
`settings_window_gtk3.c` (GTK3, RHEL/Rocky/AlmaLinux 8). Every change had to be made twice and the two drifted apart. The real
difference is only **GTK function names** (~20 pairs): `gtk_box_append` ↔ `gtk_box_pack_start`, `GtkDropDown` ↔ `GtkComboBoxText`,
`GtkCheckButton` ↔ `GtkRadioButton`, Esc handling, `show_all`.

### Decision
1. **One source file `settings_window.c`** builds for both GTK versions; `settings_window_gtk3.c` is removed. CMake still picks GTK4 or
   GTK3 (`TEXTVN_GTK_MAJOR`) but from the same source.
2. **A thin compatibility layer `gtk_compat.h`**: `static inline tvg_*` helpers wrap exactly the places where the two APIs differ
   (windows, boxes, scrolled windows, check/radio buttons, drop-downs, Esc-to-close). The variant is selected by `GTK_MAJOR_VERSION`;
   **`settings_window.c` contains no GTK-version `#if`**.
3. **Rule for new features**: edit ONE file. If a GTK call differs between versions, add a `tvg_*` helper (both branches) to
   `gtk_compat.h` instead of branching in `settings_window.c`. The gate `config/tests/u8_linux_settings_single_source.rs` enforces it:
   version-specific API names may not appear outside `gtk_compat.h`, and every `tvg_*` in use must be defined.

### Consequences
- One fix serves both GTK versions; no manual 1:1 parity between two files.
- GTK4 behaviour is unchanged (same calls via the wrappers). GTK3 gains a harmless `vexpand` on scrolled windows and resets
  `tabs_destroy_id` after the child window is destroyed (safer).
- Risk: the Windows dev machine cannot compile C/GTK, so verification relies on Linux CI (GTK4 on Debian/Ubuntu + GTK3 in the RHEL-family
  container, `-Wall -Wextra -Werror`).
- **Revisit trigger**: when GTK3 support ends (RHEL 8 EOL) ⇒ delete the `!TVG_GTK4` branches in `gtk_compat.h`.
