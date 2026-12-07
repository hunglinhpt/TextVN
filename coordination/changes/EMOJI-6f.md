# EMOJI-6f — dòng "Mở bảng emoji đầy đủ…" ở bảng gợi ý khi gõ `:`

Yêu cầu của chủ repo (2026-12-07): khi nút/popup emoji hiện sau `:` thì thêm một lựa chọn mở FULL bảng emoji để người dùng có nhiều lựa chọn hơn.

**Một nguồn ở session (G22).** Bảng `:` luôn kết thúc bằng dòng cuối "🔍 Mở bảng emoji đầy đủ…" (shortcode RỖNG ⇒ `emoji::is_more_row`);
tối đa 9 dòng = 8 emoji thật (`INLINE_EMOJI_MAX`) + dòng mở. Chọn dòng đó (Enter/Tab sau ↑, hoặc bấm chuột ⇒ `EmojiAccept`):
xoá phần `:từ-khoá` đã gõ (`DeleteBefore`), KHÔNG chèn emoji, KHÔNG ghi MRU/học/Dream RSI (G19: không phải lần nhận gợi ý), phát lệnh mới
`SessionCommand::EmojiOpenBrowser` ⇒ ABI `IME_SCMD_EMOJI_OPEN_BROWSER` = 19 (3 bản header + `cli verify`). Core thêm `Engine::emoji_picker_dismiss`.
Chữ nhãn: danh mục `emoji_inline_more` (`data/ui/strings.toml`, `cargo xtask gen-ui`).

**Mỗi OS chỉ làm phần của OS:**
- Windows: TSF vẽ nhãn chung ở `InlineEmojiView::label`, xử lý lệnh bằng IPC `OpenEmojiPicker` lên khay (đã mở Bảng Emoji đầy đủ; sandbox bị chặn như cũ).
- Linux: `lc_drive_ops.emoji_open_browser`; IBus + Fcitx5 chạy `textvn-settings --emoji` (cùng lệnh mục menu hiện có), nhãn dòng cuối từ `TV_UI_EMOJI_INLINE_MORE`.
- macOS: IMK phát thông báo liên tiến trình `vn.textvn.openEmojiBrowser`; TextVN.app lắng nghe và gọi `openEmojiBrowser()` (cửa sổ có sẵn).

**Test:** `session/tests/emoji_open_full_pnb.rs` (9: dương/âm/biên 3 OS) · `ffi/tests/e11_emoji_inline_abi.rs` (kind 19) ·
`adapters/linux-common/tests/test_drive.c::test_emoji_open_browser_e6f` · `adapters/macos-imk/Tests/.../EmojiPickerSharedTests.swift::testInlineLabelsMoreRowUsesCatalogLabel` ·
gate `config/tests/emoji_6f_open_full.rs` (4: số 19 khớp 4 nơi, mỗi OS có đường mở, nhãn chỉ từ danh mục, luật nhận diện một nguồn).
Test cũ `emoji_inline_click_qa106.rs` cập nhật theo bố cục mới (emoji thật + dòng mở).

**Ảnh giao diện (G29):** `docs/images/emoji-khi-go.png` chụp lại từ phiên thật (Windows, 100 % DPI) — dòng cuối 🔍 hiện đủ nhãn. Chưa chụp được Linux/macOS từ máy
Windows này (C/Swift chưa biên dịch ở đây — CI là bằng chứng; người review mở bảng `:` trên Linux/macOS để xem dòng cuối).

**Cần sửa ở tệp phát hành (agent giữ `rm-lock`):**
- `README.md` mục Emoji, nửa VI và nửa EN (1:1): "danh sách tối đa 9 emoji" ⇒ "tối đa 8 emoji kèm dòng *🔍 Mở bảng emoji đầy đủ…* để mở cả bảng emoji" / "up to 8 emoji plus a *🔍 Mở bảng emoji đầy đủ…* (Open full emoji panel) row that opens the full panel" (README.md ~dòng 244 và ~705).
- `CHANGELOG.md` bản kế tiếp, mục **Mới** VI+EN: "Bảng gợi ý khi gõ `:` có thêm dòng cuối *Mở bảng emoji đầy đủ…*: chọn nó (↑ rồi Enter, hoặc bấm chuột) sẽ xoá phần đã gõ và mở cả Bảng Emoji."
