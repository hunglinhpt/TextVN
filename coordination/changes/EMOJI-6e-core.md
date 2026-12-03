# EMOJI-6e (phần core/session/ABI) — nền cho "Bảng Emoji đầy đủ" 3 OS (P0-11 §3)

## VI

**Phần này:** toàn bộ nền không phụ thuộc UI — adapter 3 OS sẽ nối vào ở phần sau (cùng thẻ).

- `core/src/post/emoji_catalog.rs`: `vi_display` ở test chuyển thành **`pub fn vi_display_keywords`** — một nguồn duy nhất cho khung chi tiết (tài liệu sinh tự động + UI 3 OS). Test `emoji_guide_doc` dùng lại hàm chung (xoá bản sao).
- `session/src/emoji.rs`: **`PickerLayout::BROWSER`** — lưới 10 cột × 7 hàng, `max_items = usize::MAX` (nạp toàn nhóm, không cắt 36 như LIST). Test P/N/B: toàn nhóm đúng bằng số mục CATALOG, view 70 mục, ↓ nhảy 10, LIST giữ nguyên 36.
- C ABI (`ffi`): `IME_EPK_LAYOUT_BROWSER = 2`; `IME_EPK_VIEW_MAX` 64 → **70**; const assert compile-time; **`ime_emoji_entry_detail(glyph)`** + struct `ime_emoji_detail_v1` (shortcode + từ khoá VI đã lọc dấu + EN, buffer 512B) — một nguồn với tài liệu; 3 header C; chuỗi **`emoji_browser_usage`** trong `data/ui/strings.toml` (gen-ui sinh 4 bản: Rust/C/Swift ×2). Test FFI: BROWSER nạp toàn nhóm, cuộn 10/hàng, sai layout/ABI/NULL lỗi đúng mã.

**Chưa trong commit này (phần adapter UI):** cửa sổ BROWSER ~560×460 ở tray Windows, `EmojiBrowserView` macOS, `textvn-settings --emoji` Linux — sẽ commit tiếp trên nhánh `vibe/emoji6e`.

## EN

**This part:** all UI-independent groundwork; the 3 OS adapters plug in next (same card).

- `vi_display_keywords` promoted to a single source in `emoji_catalog` (docs + 3 OS UIs share it).
- `PickerLayout::BROWSER` 10×7 full-group layout in session; C ABI `IME_EPK_LAYOUT_BROWSER=2`, `IME_EPK_VIEW_MAX` 70, new `ime_emoji_entry_detail()` + `ime_emoji_detail_v1`; `emoji_browser_usage` UI string generated to 4 targets. Tests: session P/N/B + FFI layout/detail/error codes.
