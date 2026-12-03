# UI-HELP-2 — Cửa sổ Hướng dẫn rộng thay vì cao + tài liệu toàn bộ emoji / Wider help window + full emoji guide

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-03 · Yêu cầu chủ repo / Owner request (2026-12-03)

## VI

**Yêu cầu**: "panel Hướng dẫn cần kéo width rộng hơn thay vì quá cao, không cân bằng; sau khi implement EMOJI phải có thêm
một link tài liệu hướng dẫn toàn bộ ký hiệu này ở Hướng dẫn."

**Sửa (3 OS, cùng nguyên lý — G22 / `ui-spec.md`)**:
- **Rộng thay vì cao**:
  - Windows: `TaskDialog` `cxWidth` = `HELP_DIALOG_WIDTH_DLU` (420 DLU ≈ 630 px). `TDF_SIZE_TO_CONTENT` giữ làm dự phòng;
    Windows bỏ qua cờ này khi `cxWidth ≠ 0`.
  - macOS: nội dung vào `accessoryView` cuộn rộng 700 pt thay vì `informativeText` bị ép ~300 pt (các nút một hàng ngang).
  - Linux GTK4/GTK3: nhãn tới `TV_HELP_MAX_WIDTH_CHARS` = 110 ký tự/dòng (hộp thông báo thường giữ 70).
- **Tài liệu emoji**: `docs/EMOJI_GUIDE.md` SINH từ `emoji_catalog::CATALOG` (1 477 emoji) + `EMOTICONS` (26) + nhãn nhóm
  trong `data/ui/strings.toml`. Gồm cách gõ (Ctrl+Alt+E / macOS Control+Option+E, `:shortcode:`, emoticon) và bảng
  emoji · `:shortcode:` · từ khoá tiếng Việt · từ khoá tiếng Anh theo 7 nhóm. Test vàng `core/tests/emoji_guide_doc.rs`
  so từng byte (đổi danh mục mà quên sinh lại ⇒ đỏ; sinh lại: `TEXTVN_REGEN_EMOJI_GUIDE=1 cargo test -p textvn-core
  --test emoji_guide_doc`).
- **Nút [Emoji]** trong cửa sổ Hướng dẫn cả 3 OS (ngay sau Math & Science; macOS nút thứ 6 rawValue 1005), URL một nguồn
  `url_emoji_guide` (`data/ui/strings.toml` → `cargo xtask gen-ui`) + một dòng "Emoji: …" trong nội dung Hướng dẫn.

**Kiểm**: `emoji_guide_doc_khop_danh_muc` + `emoji_guide_doc_pnb` (dương: đủ 1 477 shortcode; âm: không nhóm "Gần đây";
biên: tách nửa có dấu của từ khoá); tray `help_window_links_match_every_platform` (URL emoji 3 OS) + bề rộng Windows
≥ 400 DLU; XCTest `HelpWindowTests` (CI macOS); `check-ui`, `c-literals`, `hygiene-docs`, `hygiene-session` OK.
**Tài liệu**: `docs/release/ui-spec.md`.

## EN

**Request**: "the Help panel should be wider instead of too tall and unbalanced; once EMOJI is in, the Help window needs a
link to a document covering all these symbols."

**Fix (3 OSes, one principle — G22 / `ui-spec.md`)**:
- **Wide instead of tall**:
  - Windows: `TaskDialog` `cxWidth` = `HELP_DIALOG_WIDTH_DLU` (420 DLU ≈ 630 px). `TDF_SIZE_TO_CONTENT` is kept as a
    fallback; Windows ignores it when `cxWidth ≠ 0`.
  - macOS: the content goes into a 700 pt scrollable `accessoryView` instead of `informativeText`, which is squeezed to
    ~300 pt. The buttons then fit in one row.
  - Linux GTK4/GTK3: the label allows `TV_HELP_MAX_WIDTH_CHARS` = 110 characters per line; plain message boxes keep 70.
- **Emoji guide**: `docs/EMOJI_GUIDE.md` is GENERATED from `emoji_catalog::CATALOG` (1,477 emojis), `EMOTICONS` (26) and
  the group labels in `data/ui/strings.toml`.
  - It explains how to type: Ctrl+Alt+E (macOS Control+Option+E), `:shortcode:` and emoticons.
  - It lists emoji · `:shortcode:` · Vietnamese keywords · English keywords in 7 groups.
  - The golden test `core/tests/emoji_guide_doc.rs` compares it byte for byte, so changing the catalog without
    regenerating fails. To regenerate: `TEXTVN_REGEN_EMOJI_GUIDE=1 cargo test -p textvn-core --test emoji_guide_doc`.
- **[Emoji] button** in the Help window on all 3 OSes:
  - it sits right after Math & Science (on macOS it is the 6th button, rawValue 1005);
  - its URL comes from one source, `url_emoji_guide` (`data/ui/strings.toml` → `cargo xtask gen-ui`);
  - the Help text gains an "Emoji: …" line.

**Testing**:
- `emoji_guide_doc_khop_danh_muc` + `emoji_guide_doc_pnb`:
  - positive: all 1,477 shortcodes are present;
  - negative: no "Recent" group;
  - boundary: the diacritic half of the keywords is split correctly.
- tray `help_window_links_match_every_platform` (emoji URL on 3 OSes) + Windows width ≥ 400 DLU.
- XCTest `HelpWindowTests` (macOS CI).
- `check-ui`, `c-literals`, `hygiene-docs` and `hygiene-session` pass.

**Docs**: `docs/release/ui-spec.md`.
