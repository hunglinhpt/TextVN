# UI-STRINGS — kế hoạch hợp nhất chữ giao diện về một nguồn (G22)

> Chủ repo 2026-12-06: lần rà soát trước thấy rất nhiều chữ giao diện còn chép tay trên cả 3 nền tảng, không chỉ vài
> chục. Yêu cầu: rà soát hết mọi nơi, lập kế hoạch chi tiết, rồi mới xử lý, để nhiều agent cùng tham gia.
> Tài liệu này là kế hoạch đó. Thẻ việc nằm ở `P0-7-TASKS-ARM-SF.md` mục **Luồng U**; bản kiểm kê từng dòng nằm ở
> [`ui-strings-inventory.tsv`](ui-strings-inventory.tsv).

## 1. Nguyên tắc

1. **Một nguồn**: mọi chữ người dùng nhìn thấy nằm ở `data/ui/strings.toml`; `cargo xtask gen-ui` sinh hằng cho
   Rust (`tray/src/ui_strings_generated.rs`), C (`adapters/linux-common/include/ui_strings_generated.h`) và Swift
   (`UiStringsGenerated.swift` của `macos-app` và `macos-imk`). Không sửa tay tệp sinh ra.
2. **Mã của từng hệ điều hành** chỉ tham chiếu hằng (`crate::ui_strings_generated::ID`, `TV_UI_ID`,
   `UiStrings.id`), không chép lại chữ.
3. **Chữ khác nhau theo thói quen của hệ điều hành** (phím tắt `Ctrl+Alt+E` hay `Control+Option+E`, "khay hệ thống"
   hay "menu bar") vẫn nằm trong cùng danh mục, hậu tố `_win`, `_mac`, `_linux`. Phần chung của câu tách riêng
   để không phải sửa ba nơi.
4. **Chữ có tham số** dùng chỗ giữ `{ten}` trong danh mục; mỗi hệ điều hành thay bằng một hàm nhỏ dùng chung
   (thẻ U-1). Không nối chuỗi tay.
5. **Nhật ký, mã lỗi, khoá IPC** không phải chữ giao diện, được miễn, nhưng phải liệt kê trong
   `data/hygiene/ui_literals_exempt.tsv` (thẻ U-1) để gate không đếm nhầm.
6. Mỗi chữ chuyển sang danh mục phải có **test dương, âm, biên** (G29): test parity đọc tên hằng ở mã của cả 3 hệ
   điều hành, không đọc chữ.

## 2. Hiện trạng đo được (2026-12-06, sau thẻ U-0)

| Chỉ số | Số |
|---|---|
| Chuỗi có dấu tiếng Việt còn viết cứng trong mã giao diện (baseline gate `ui-literals`) | 530 |
| Trong đó là chữ giao diện (còn lại 49 là nhật ký/lỗi kỹ thuật) | 481 |
| Chuỗi giống hệt nhau ở từ 2 hệ điều hành trở lên | 43, đã chuyển ở U-0 (156 chỗ dùng) |
| Cụm chuỗi cùng nghĩa nhưng khác chữ giữa các hệ điều hành | 14 cụm, xem mục 3 |
| Cửa sổ Cài đặt Linux có hai bản gần như giống nhau (GTK4 và GTK3) | 336 dòng khác nhau trên khoảng 900 |

Phân bố theo hệ điều hành (chuỗi có dấu): Windows 291 (khay 229, TSF 62), macOS 127, Linux 112. Chi tiết từng
tệp: `ui-strings-inventory.tsv` (cột: hệ điều hành, tệp, dòng, loại `ui`/`log`, chữ).

Vì sao lần quét đầu chỉ ra vài chục: gate cũ chỉ bắt chuỗi **giống hệt** nhau và **có dấu**. Gate cũ bỏ sót chữ khác nhẹ
(thêm biểu tượng, dấu `…`, dấu `:`), chữ diễn đạt lại giữa 2 hệ điều hành, và chữ không dấu như `Math & Science`.

## 3. Các cụm chép tay cần hợp nhất (kết quả rà soát)

| Cụm | Windows | macOS | Linux | Thẻ |
|---|---|---|---|---|
| C1 Bài hướng dẫn (12 đoạn: phím chuyển, Telex, VNI, Quick Telex, gõ tắt, Math & Science, Emoji, cài bộ gõ, chẩn đoán) | `settings_dialog.rs:123` | `AppInfo.swift:36-45` | `settings_model.c` `tv_help_text` | U-2 |
| C2 Gợi ý (tooltip) hàng nút: Đóng, Thoát, Chẩn đoán, Math, Emoji, Thảo luận, Báo lỗi, Gõ tắt | `settings_dialog.rs:1052,1057,2207-2219` | `SettingsView.swift:332,343,370,418` | `settings_window.c:331-356,967,975` | U-3 |
| C3 Hộp xác nhận xoá dữ liệu đã học (nội dung dài) | `settings_dialog.rs:2043` | `SettingsView.swift:36` | `settings_window.c:532` | U-3 |
| C4 Dòng số liệu đã học và Dream RSI (có tham số) | `settings_dialog.rs:2052-2057` | `ConfigModel.swift:302-304` | `settings_window.c:454,459` | U-1, U-3 |
| C5 Lỗi lưu cấu hình (3 lần lặp trong Windows) | `settings_dialog.rs:1355,1507,1846` | `SettingsView.swift:54` | `settings_window.c:379` | U-3 |
| C6 Ghi chú khung gõ tắt và từ điển EN, lỗi gõ tắt | `settings_dialog.rs:1595-1597,1840` | `SettingsView.swift:639,742,760` | `settings_window.c:610-695` | U-3, U-7 |
| C7 Kết quả chẩn đoán: "Tệp ZIP đã ẩn tên người dùng…", "Phát hiện nhanh", lỗi không chạy được CLI | `settings_dialog.rs:2290-2406,2527` | `SettingsView.swift:203-259` | `settings_window.c:195-258` | U-5 |
| C8 Tóm tắt chẩn đoán dán vào GitHub | `diag_summary.rs:71-84` | `SettingsView.swift:219-222` | (CLI) | U-5 |
| C9 Menu khay, thanh menu, IBus, Fcitx5: bật tiếng Việt, Tiếng Việt/Tiếng Anh, Cài đặt, Chẩn đoán, Bảng Emoji, Trợ lý ngữ pháp, Math & Science, Thoát | `menu.rs:44-305` | `AppDelegate.swift:212-369` | `engine.c:457-482`, `engine.cpp:492-611` | U-4 |
| C10 Thông báo bật/tắt Trợ lý ngữ pháp và Math & Science | `menu.rs:374-398`, `ipc_server.rs:802-826`, `assist.rs:99-112` | (IPC) | (IPC) | U-4 |
| C11 Bảng Emoji: chân bảng, ô tìm, không tìm thấy | `emoji_popup.rs:986-1281`, TSF `emoji_picker.rs` | `EmojiPickerPanel.swift:292-356`, `EmojiBrowserView.swift` | `emoji_picker.c:178-182`, `emoji_browser_window.c` | U-6 |
| C12 Giới hạn gõ tắt (độ dài, khoảng trắng) và câu báo lỗi | lõi `message_vi()` | **`ConfigModel.swift:42-46` chép luật** | gọi lõi | U-7 |
| C13 Gỡ cài đặt, quyền, sức khỏe hệ thống | `menu.rs:466-493` | `AppDelegate.swift:302-800` | (gói hệ thống) | U-9 |
| C14 Nút Mặc định ghi đè mặc định của công ty | `svc.rs reset_config_defaults` | `ConfigModel.swift` | `settings_window.c` | U-10 |

Ngoài chuỗi còn **hai chỗ chép logic**: macOS `ConfigModel.swift:42-46` chép luật gõ tắt của lõi (U-7), và hai tệp
`settings_window.c` / `settings_window_gtk3.c` chép nhau (U-8).

## 4. Thẻ việc

Quy ước: mỗi thẻ một nhánh `claude/ui-<thẻ>` hoặc `<agent>/ui-<thẻ>` tách từ `main` sau khi U-0 và U-1 đã vào;
giữ chỗ tệp bằng `board reserve`; hoàn thành ⇒ chạy `cargo xtask preflight` rồi mở PR. **Không tag**; phát hành gộp
một bản (U-12) do người giữ khoá phát hành làm.

| Thẻ | Việc | Tệp chính (giữ chỗ) | Phụ thuộc | Cỡ |
|---|---|---|---|---|
| U-0 | **Xong, đã vào `main` qua PR #320 (phát hành 0.2.111)**: 43 chuỗi giống hệt ở 2-3 hệ điều hành chuyển vào danh mục (156 chỗ), test parity đọc tên hằng, baseline 684 → 530 | `data/ui/strings.toml`, `tray/src`, `adapters/*/settings*`, `macos-app` | — | xong |
| U-1 | Khung: (a) escape `\n` và `\\` trong danh mục (đã làm ở U-0), (b) chỗ giữ `{ten}` + hàm thay thế `ui_fmt` (Rust), `tv_ui_fmt` (C), `UiStrings.fmt` (Swift), (c) đầu ra Rust thứ hai cho crate `windows-tsf`, (d) gate `ui-literals` thêm kiểm "cùng chữ sau khi bỏ dấu, biểu tượng, dấu câu xuất hiện ở ≥ 2 hệ điều hành" và đếm cả chữ không dấu, (e) danh sách miễn `ui_literals_exempt.tsv` cho nhật ký | `xtask/src/gen_ui.rs`, `xtask/src/ui_literals.rs`, `data/hygiene/` | U-0 | xong |
| U-2 | Bài hướng dẫn (C1): tách thành đoạn chung (`help_telex`, `help_vni`, `help_quick_telex`, `help_macro`, `help_math_body`, `help_diag`) và đoạn theo hệ điều hành (`help_toggle_*`, `help_math_intro_*`, `help_emoji_*`, `help_setup_*`); mỗi hệ điều hành ghép đoạn bằng `\n\n` (Windows đổi sang `\r\n` lúc hiển thị) | `settings_dialog.rs`, `AppInfo.swift`, `settings_model.c` | U-1(a) | xong |
| U-3 | Cài đặt dùng chung (C2-C6): gợi ý nút, xác nhận xoá, dòng Dream RSI, lỗi lưu cấu hình, ghi chú khung gõ tắt/từ điển | `settings_dialog.rs`, `settings_window*.c`, `SettingsView.swift`, `ConfigModel.swift` | U-1(b) | xong |
| U-4 | Menu và trạng thái (C9, C10): khay Windows, thanh menu macOS, IBus, Fcitx5, thông báo bật/tắt | `menu.rs`, `ipc_server.rs`, `assist.rs`, `AppDelegate.swift`, `engine.c`, `engine.cpp` | U-1(b) | xong |
| U-5 | Chẩn đoán (C7, C8): nội dung hộp kết quả, tóm tắt dán GitHub, báo cáo macOS | `settings_dialog.rs`, `diag_summary.rs`, `settings_window*.c`, `SettingsView.swift` | U-1(b) | xong |
| U-6 | Bảng Emoji (C11): chân bảng, ô tìm; TSF dùng đầu ra Rust thứ hai | `emoji_popup.rs`, `adapters/windows-tsf/src/emoji_*.rs`, `EmojiPickerPanel.swift`, `emoji_picker.c` | U-1(b)(c) | xong |
| U-7 | Luật gõ tắt chép ở Swift (C12): `ConfigModel.swift` gọi lõi qua C ABI (`ime_macro_validate`) thay vì chép giới hạn và câu báo lỗi; thêm test dương/âm/biên chạy ở Rust và Swift | `ConfigModel.swift`, `ffi/src`, `core/src/macros*` | — | xong (PR #322) |
| U-8 | Cửa sổ Cài đặt Linux một nguồn: hợp nhất `settings_window.c` và `settings_window_gtk3.c` bằng tệp chung và lớp tương thích mỏng (ADR) | `adapters/linux-settings/src` | U-3 xong | xong (PR #342, ADR-016) |
| U-9 | Chữ chỉ có ở một hệ điều hành (cài đặt, đăng ký TSF, Store, gỡ cài đặt macOS, quyền, sandbox): vào danh mục hậu tố `_win`/`_mac`; nhật ký và khoá IPC vào danh sách miễn | `package_bootstrap.rs`, `main.rs`, `store_win.rs`, `autostart.rs`, `edit_session.rs`, `AppDelegate.swift` | U-1 | xong: U-9a (62 chuỗi) và U-9b A-D (PR #335-#338, #341) đã vào `main`; gate `ui-literals` còn 165 chuỗi viết cứng, chủ yếu nhật ký và test, 0 chữ trùng giữa các hệ điều hành |
| U-10 | Nút **Mặc định** xoá khoá thay vì ghi mặc định sản phẩm, để mặc định của công ty còn hiệu lực (theo dõi E163); thêm `SettingsDoc::reset_keys` ở lõi, 3 hệ điều hành gọi | `config/src/doc.rs`, `svc.rs`, `ConfigModel.swift`, `settings_window*.c`, `ffi` | — | xong (PR #321) |
| U-11 | Tài liệu nghiệp vụ: cập nhật `P0-6` mục 5b, `ui-spec.md`, bảng parity, `DOC-STYLE.md` (quy ước id), `regression-index.md`; ghi mã lỗi E165+ | `docs/` | mọi thẻ | xong |
| U-12 | Hoàn tất: ảnh chụp giao diện ≥ 2 DPI (G29) và chụp lại ảnh tài liệu (`scripts/doc-images.ps1`) vì chữ đổi; preflight đủ; phát hành gộp 0.2.111 theo `release-process.md` | `docs/images`, release | mọi thẻ | xong: phát hành gộp 0.2.111; 2026-12-12 chạy lại `scripts/doc-images.ps1` trên bản `main` (sau 0.2.117): đổi `go-tat.png`, `tu-dien-en.png` (chữ hướng dẫn mới của U-3); 6 ảnh còn lại khớp từng chữ với giao diện hiện tại |

Thứ tự gợi ý cho nhiều agent: U-1 và U-7 và U-10 đi ngay (không đụng nhau) ⇒ U-2, U-3, U-4, U-5, U-6, U-9 song
song theo tệp ⇒ U-8 ⇒ U-11, U-12.

## 5. Quy tắc làm việc chung

- `data/ui/strings.toml` chỉ **thêm** cuối tệp trong khối của thẻ mình (tiêu đề chú thích `# --- U-n ---`) để xung
  đột khi rebase chỉ là hai khối nằm cạnh nhau. Sau mỗi lần sửa: `cargo xtask gen-ui` rồi commit cả tệp sinh ra.
- Tệp "nóng" (`settings_dialog.rs`, `SettingsView.swift`, `settings_window.c`) có nhiều thẻ chạm vào: `board reserve`
  trước, commit nhỏ, nhả sớm.
- Id: `help_`, `tip_`, `menu_`, `msg_`, `diag_`, `emoji_`, `err_`, `lbl_`, `btn_`, `chk_`, `grp_`, `title_`;
  hậu tố `_win`, `_mac`, `_linux` chỉ khi chữ thật sự khác theo hệ điều hành.
- Chữ giao diện tiếng Việt theo `DOC-STYLE.md` (tên nút đúng giao diện, không mã nội bộ, không dùng từ "nó").
- Không đổi nghĩa khi hợp nhất: chọn bản diễn đạt tốt nhất, ghi vào `coordination/changes/<thẻ>.md` bản nào bị bỏ.
- Mỗi PR: preflight xanh, test parity, ảnh `--ui-snapshot` ở 100% và 200% nếu đụng giao diện Windows (G29).
- Chạy Cargo bằng `cargo ... -j 2`, mỗi worktree một `CARGO_TARGET_DIR` riêng (E157).

## 6. Tiêu chí hoàn thành toàn bộ

1. `cargo xtask ui-literals` báo **0 cụm trùng giữa các hệ điều hành** và baseline giảm xuống chỉ còn mục miễn.
2. Tìm `"<chữ giao diện>"` trong `tray/`, `adapters/`, `macos-app/` không thấy chữ nào đã có trong danh mục.
3. Mọi test parity xanh trên Windows, macOS, Linux (CI).
4. Ảnh tài liệu chụp lại khớp giao diện mới; README, hướng dẫn sử dụng VI/EN nhất quán.
5. Bản 0.2.111 phát hành đủ quy trình (G20) và đóng toàn bộ thẻ U.
