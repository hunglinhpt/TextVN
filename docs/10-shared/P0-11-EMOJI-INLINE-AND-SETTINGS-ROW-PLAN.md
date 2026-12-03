# P0-11 — Kế hoạch chi tiết: bảng gợi ý emoji khi gõ `:`, Bảng Emoji đầy đủ từ khay, gộp "Gõ tắt & Từ điển"

> Yêu cầu chủ repo 2026-12-03 (nguyên văn):
> 1. "khi chuột phải vào tray TextVN, click vào EMOJ trên tray thì nên show đầy đủ bộ EMOJ để user biết cách sử dụng"
> 2. "hoặc khi user gõ `:` riêng cũng cần hiện bảng EMOJ suggestion, select được bằng các phím điều hướng"
> 3. "nghiên cứu merge từ điển và gõ tắt để hàng nút đỡ rối"
> 4. "làm plan và solution chi tiết rồi báo mistral implement detail rồi bạn review"
>
> Người lập kế hoạch + review: `claude-opus-7e41b2d9`. Người làm: `vibe-e59` (Mistral). Mọi thẻ theo G20–G28: claim/report 30', P/N/B
> (QA-PNB), G8 (không log chữ gõ / ô tìm / emoji chọn), G19 (Dream RSI), G22 (một nguồn — nghiệp vụ ở `textvn-session`/`core`,
> adapter chỉ vẽ + ánh xạ phím OS), chữ UI từ `data/ui/strings.toml` (`cargo xtask gen-ui`), làm trong **worktree riêng**
> (`D:/AppAI/TextVN-<thẻ>`, không checkout/reset/stash ở checkout chung — E141), `review-request` + CHỜ DUYỆT rồi mới merge (E140).

## 0. Hiện trạng (đã kiểm trên main `ea86a166`)

| Thành phần | Có sẵn | Thiếu |
|---|---|---|
| Lõi `:` picker | `Engine::emoji_picker_query` / `picker_query_range` / `emoji_picker_suggestions` / `emoji_picker_accept` (EMOJI-1/2/2b); rào secure/terminal/passthrough/math/`a:b`/`12:30`/`::`/`http:`/khoảng trắng (CHAN-4) | Chưa ai VẼ; chưa có trạng thái "mục đang chọn" + phím điều hướng |
| Session | `SessionEvent::EmojiAccept { idx }` + `EngineHost::emoji_accept_cmd` (huỷ preedit, chỉ xoá phần đã commit, Commit glyph) — `IME_SEV_EMOJI_ACCEPT = 12` | Không có lệnh `SessionCommand` để adapter vẽ bảng inline |
| Bộ chọn dùng chung | `textvn_session::emoji::EmojiPicker` + `PickerLayout` + `PickerKey` (SF-7) — Ctrl+Alt+E 3 OS | Bố cục nhỏ (8×5); không hiện shortcode / từ khoá / cách dùng |
| Khay Windows | Menu "Bảng Emoji (Ctrl+Alt+E)" → `tray/src/emoji_popup.rs` (332×304) | Không phải "đầy đủ để biết cách dùng" |
| macOS menu bar / Linux IBus-Fcitx5 menu | — | Không có mục Bảng Emoji |
| Tài liệu | `docs/EMOJI_GUIDE.md` sinh từ danh mục (UI-HELP-2, test vàng) + nút [Emoji] trong Hướng dẫn | — |
| Hàng nút Cài đặt | Windows 7 nút: Hướng dẫn · Thông tin · **Gõ tắt...** · **Từ điển EN...** · Mặc định · Ẩn vào khay · Thoát; Linux/macOS tương tự | Rối — chủ repo muốn gộp |

## 1. EMOJI-6a — Máy trạng thái "gợi ý emoji khi gõ `:`" trong `textvn-session` (MỘT nguồn, 3 OS)

**Vị trí**: `session/src/emoji.rs` (khối mới `InlineEmoji`) + `session/src/pipeline.rs` (gọi sau mỗi phím) + `session/src/lib.rs` (lệnh mới).

### 1.1 Khi nào HIỆN / CẬP NHẬT / ẨN

- Sau MỖI sự kiện làm đổi văn bản (phím chữ, Backspace, Delete, commit, EmojiAccept, Paste/Context mới…): `q = engine.emoji_picker_query()`.
  - `q = Some(query)` và không bị `dismissed` ⇒ **hiện/cập nhật**: `items = engine.emoji_picker_suggestions(INLINE_MAX)` (`INLINE_MAX = 9`),
    giữ `selected` nếu mục cũ còn trong danh sách mới (so `glyph`), nếu không về 0.
    - `query = ""` (vừa gõ `:`) ⇒ VẪN HIỆN (yêu cầu 2): danh sách = MRU + phổ biến (`search_emojis("", ALL, mru, 9)` — đúng nguồn `emoji_picker_suggestions`).
    - `items` rỗng (query không khớp gì, vd `:xyzq`) ⇒ **ẩn** (không vẽ bảng trống).
  - `q = None` ⇒ **ẩn** (đóng bằng khoảng trắng/xuống dòng/xoá `:`/rào secure…).
- **Esc** khi bảng hiện ⇒ ẩn + `dismissed = Some(vị trí ':' mở)`; còn ở cùng `:` đó thì không hiện lại; gõ `:` MỚI (vị trí khác) ⇒ hết dismissed.
- Đổi ô / mất focus / `Reset` / tắt-bật tiếng Việt khi đang `vi_on` đổi ⇒ ẩn + xoá trạng thái.
- Ô **secure**, terminal, passthrough, math span: `emoji_picker_query` đã trả `None` ⇒ không bao giờ hiện (test âm bắt buộc).
- Chạy ở CẢ chế độ VI và EN (giống `:shortcode:`), trừ khi `config.emoji.inline_suggest = false` (khoá cấu hình mới, mặc định **true**,
  đồng bộ: serde `Config::default` + schema + P0-3 + `settings_model` 3 OS + checkbox "Gợi ý emoji khi gõ `:`" trong nhóm Tùy chọn gõ).

### 1.2 Phím khi bảng ĐANG HIỆN (session nuốt — adapter không tự quyết)

| Phím | Hành vi | Ghi chú |
|---|---|---|
| ↑ / ↓ | `selected` ∓1 (xoay vòng), `navigated = true`, `EatKey` | Danh sách dọc 1 cột trên mọi OS (đơn giản, khớp danh sách ứng viên native Linux) |
| ← / → | **KHÔNG** nuốt (di chuyển caret bình thường ⇒ query đổi/đóng theo 1.1) | tránh chiếm phím soạn thảo |
| Enter | **SỬA 2026-12-03 (review EMOJI-6a)**: chỉ chấp nhận khi người dùng ĐÃ bấm ↑/↓ (`navigated`); chưa điều hướng ⇒ **không** nuốt, ẩn bảng, Enter đi tiếp | chat: `hay quá :D` + Enter, `ok :v` + Enter phải GỬI tin, không bị thay bằng emoji |
| Tab | Chấp nhận khi `query` ≠ "" **hoặc** `navigated`; ngược lại không nuốt | Tab hiếm dùng để gửi tin |
| Esc | Ẩn + dismissed (1.1), `EatKey` | |
| Chuột click mục *i* (adapter) | Adapter gửi `SessionEvent::EmojiAccept { idx: i }` | đã có |
| Phím chữ/số/Backspace | Đi bình thường vào engine ⇒ query đổi ⇒ cập nhật (1.1) | không có chọn nhanh 1..9 (xung đột gõ số `:1`) |

### 1.3 Lệnh ra adapter

- `SessionCommand::EmojiInlineShow { items: Vec<(glyph, shortcode)>, selected: u8 }` — phát khi trạng thái đổi (không phát lại nếu
  y hệt lần trước — tránh vẽ lại mỗi phím).
- `SessionCommand::EmojiInlineHide` — phát MỘT lần khi chuyển từ hiện sang ẩn.
- C ABI: `IME_SCMD_EMOJI_INLINE_SHOW = 17` (`arg0` = `selected`, `text` = `glyph U+001F shortcode` các mục cách nhau `U+001E`, ĐÚNG định dạng
  `ime_session_emoji_picker_suggestions` của EMOJI-2b — một bộ mã hoá), `IME_SCMD_EMOJI_INLINE_HIDE = 18`. Header 3 bản + `cli verify`.
  Tràn arena (LOOP-5e): `EMOJI_INLINE_SHOW` bỏ được như `ASSIST_SHOW` (thứ tự bỏ: IPC → ASSIST_SHOW → EMOJI_INLINE_SHOW → GHOST).
- Dọn kèm: dòng `#define IME_SEV_EMOJI_ACCEPT 12u` trong header còn dính chú thích cũ `/* SF-SO 2d (IMK) … */` của `IME_SEV_OUTPUT_STRATEGY` — xoá.

### 1.4 Dream RSI (G19) + hiệu năng

- Accept qua bảng inline = đường `emoji_picker_accept` sẵn có ⇒ thêm hàng **#8** vào `docs/specs/dream-rsi.md`: "Picker `:` accept —
  `+1 accepts`, `chars_saved += (':' + query).chars − glyph.chars` (saturating, KHÔNG max(1))"; test G19 (`:fire` + Enter ⇒ +1 accepts, +4 chars_saved
  với 🔥 = 1 ký tự).
- Không cấp phát trên đường phím khi bảng ẨN (gate `loop5e_abi_alloc` phải giữ 0 — câu thử không có `:`); khi hiện được cấp phát
  (danh sách mục) nhưng PERF-3 `session_event` p99 ≤ 1 ms phải xanh (thêm ca bench có `:fi`).

### 1.5 Test P/N/B (`session/tests/emoji_inline_pnb.rs`, chạy với `ComposePolicy::TSF`, `LINUX` và IMK)

- **Dương**: `vui :` ⇒ Show (≤ 9 mục, selected 0); `vui :fi` ⇒ Show có 🔥, ↓ ⇒ selected 1, Enter ⇒ `DeleteBefore`/`Commit` đúng (dùng lại khẳng định
  của `emoji_accept.rs`: chỉ xoá phần đã commit) + Hide; Tab tương đương Enter; click (EmojiAccept idx) tương đương.
- **Âm (bổ sung 2026-12-03)**: `hay quá :D` + Enter và `ok :v` + Enter ⇒ Enter KHÔNG bị nuốt, không có `Commit` emoji; danh sách hiện và mục được chèn luôn là MỘT nguồn (emoticon khớp ⇒ bảng hiện glyph emoticon và chấp nhận đúng glyph đó; còn lại ⇒ danh sách picker và chấp nhận đúng mục picker).
- **Âm**: ô secure / terminal / math / `a:b` / `12:30` / `http:` / `std::` ⇒ không bao giờ Show; `:xyzq` ⇒ Hide; `:fi ` (space) ⇒ Hide và
  space đi tiếp; Esc ⇒ Hide, gõ tiếp `r` ở cùng `:` vẫn ẩn, `:` mới ⇒ hiện lại; `:` + Enter (chưa điều hướng) ⇒ Enter KHÔNG bị nuốt;
  ← / → không bị nuốt; `inline_suggest = false` ⇒ không Show.
- **Biên**: ↑ ở mục 0 ⇒ về mục cuối, ↓ ở cuối ⇒ về 0; đúng 9 mục; query đổi mà mục đang chọn còn ⇒ giữ; Backspace xoá `:` ⇒ Hide;
  Show không phát lại khi không đổi; tràn arena C ABI bỏ `EMOJI_INLINE_SHOW` trước GHOST.
- C ABI `ffi/tests/e11_emoji_inline_abi.rs`: `:fi` qua `ime_session_event` ⇒ có lệnh kind 17 với payload đúng định dạng; Esc ⇒ kind 18.

## 2. EMOJI-6b/c/d — Adapter VẼ bảng inline (chỉ vẽ + chuột; không quyết nghiệp vụ)

Chung: bảng nhỏ không cướp focus, đặt **ngay dưới caret** (dùng đúng hàm lấy toạ độ caret đang dùng cho bảng Trợ lý), mỗi dòng
`glyph  :shortcode:`, dòng đang chọn tô nền; dòng chân nhỏ "↑↓ chọn · Enter/Tab chèn · Esc đóng" (chuỗi `emoji_inline_hint` trong
`strings.toml`). Nhận `EmojiInlineShow/Hide` từ session; click ⇒ `EmojiAccept{idx}`.

- **6b Windows TSF** (`adapters/windows-tsf/src/emoji_picker.rs` + nơi xử lý lệnh session): popup D2D `WS_EX_NOACTIVATE|TOOLWINDOW|TOPMOST`
  tái dùng bút vẽ của bảng Ctrl+Alt+E; vị trí từ `ITfContextView::GetTextExt` như overlay Trợ lý; CUAS/app không có TSF ⇒ bỏ qua (không vẽ).
- **6c Linux IBus + Fcitx5** (`adapters/linux-common` + 2 adapter): IBus `IBusLookupTable` (vertical, cursor = selected, label = shortcode),
  Fcitx5 `CommonCandidateList`; dùng chung một hàm C dựng danh sách từ payload (`lc_emoji_inline_items`) — test ASan/UBSan trong `test_compose.c`.
- **6d macOS IMK** (`adapters/macos-imk`): `IMKCandidates` (kiểu dọc) hoặc `EmojiPickerPanel` ở chế độ danh sách tại
  `firstRectForCharacterRange`; XCTest cho ánh xạ payload ⇒ mục.

Test adapter: phân tích payload P/N/B (rỗng, 1 mục, 9 mục, glyph ZWJ nhiều code point, shortcode có `+`/`-`), và e2e có thể
trên CI (Windows TSF gõ thật `:fi` + ↓ + Enter ⇒ có 🔥 ở Notepad — thêm ca vào `test-typing.ps1` nếu ổn định; Linux e2e IBus tương tự).

## 3. EMOJI-6e — "Bảng Emoji đầy đủ" mở từ khay / menu bar / menu IBus-Fcitx5 (yêu cầu 1)

**Mục tiêu**: người dùng mở từ menu thấy TOÀN BỘ emoji theo nhóm và HỌC cách dùng.

- **Bố cục dùng chung** `PickerLayout::BROWSER` trong `session/src/emoji.rs`: lưới 10 cột × 7 hàng, `max_items` = toàn nhóm (không cắt 36),
  ô tìm, 7 nhóm + "Gần đây". **Khung chi tiết** cho mục đang hover/chọn: glyph lớn, `:shortcode:`, từ khoá VI (nửa có dấu — dùng lại
  hàm tách của `core/tests/emoji_guide_doc.rs`, chuyển thành `pub fn vi_display_keywords` trong `emoji_catalog` để một nguồn),
  từ khoá EN. **Dòng cách dùng**: "Gõ `:smile:` · gõ `:` để gợi ý · Ctrl+Alt+E mở nhanh" (chuỗi `emoji_browser_usage` trong `strings.toml`)
  + nút **[Tài liệu đầy đủ]** mở `url_emoji_guide`. Click glyph = chèn vào ô đang gõ như hiện nay (Windows `SendInput`, không cướp focus)
  **và** chép vào clipboard khi không có ô gõ (ghi rõ trong dòng trạng thái).
- **Windows**: `tray/src/emoji_popup.rs` — mở từ menu khay ⇒ chế độ BROWSER (≈ 560×460 @96 DPI, theo DPI); Ctrl+Alt+E giữ bảng nhỏ như cũ.
- **macOS**: mục menu bar "Bảng Emoji" trong `macos-app` ⇒ cửa sổ SwiftUI `EmojiBrowserView` (dữ liệu qua C ABI bộ chọn sẵn có `ime_emoji_picker_*`
  + hàm mới `ime_emoji_entry_detail(glyph)` trả shortcode/vi/en) — chèn = chép clipboard + thông báo "Đã chép, dán bằng ⌘V" (app không có ô gõ).
- **Linux**: mục "Bảng Emoji" trong menu IBus property / Fcitx5 action ⇒ chạy `textvn-settings --emoji` mở cửa sổ GTK4/GTK3 cùng bố cục;
  chèn = clipboard như macOS.
- Test: `PickerLayout::BROWSER` P/N/B trong session (toàn nhóm, cuộn trang, tìm rỗng/không khớp, phím), `vi_display_keywords` P/N/B (chuyển từ
  test tài liệu), tray Windows layout không tràn ở 100/150/200 % DPI, XCTest + test C cho bố cục.

## 4. UI-MERGE — Gộp "Gõ tắt..." + "Từ điển EN..." (yêu cầu 3)

**Nghiên cứu** (3 phương án):

| PA | Mô tả | Ưu | Nhược |
|---|---|---|---|
| **A (chọn — chủ repo xác nhận 2026-12-03)** | MỘT nút **"Gõ tắt & Từ điển..."** mở MỘT cửa sổ 2 tab: **Gõ tắt** (trình sửa hiện có) · **Từ điển EN** (trình sửa hiện có) | Hàng 7 → 6 nút; hai danh sách "từ của tôi" ở một chỗ; tái dùng nguyên 2 trình sửa, dữ liệu giữ nguyên `config.macros` / `config.english_words` | Phải dựng khung tab 3 OS |
| B | Nút menu thả xuống "Từ của tôi ▾" → 2 mục mở 2 cửa sổ cũ | Ít mã nhất | Ẩn chức năng sau menu, khó thấy; Windows cần BS_SPLITBUTTON |
| C | Một bảng duy nhất cột "Loại" (gõ tắt / giữ nguyên EN) | Một khái niệm | Hai nghiệp vụ khác hẳn (có/không nội dung bung) ⇒ dễ nhầm, kiểm hợp lệ rối |

**Giải pháp A chi tiết**:
- Nút: `⌨ Gõ tắt & Từ điển...` (chuỗi `btn_words` + gợi ý "Gõ tắt (hd = hợp đồng) và từ tiếng Anh luôn giữ nguyên (text, cow)" trong `strings.toml`).
- Windows: cửa sổ mới `TextVN - Gõ tắt & Từ điển` với `SysTabControl32` 2 tab, mỗi tab chứa đúng control của `MACRO_LAYOUT` / trình sửa từ điển hiện tại
  (Lưu/Hủy chung, Lưu ghi CẢ hai danh sách một lần qua đường ghi cấu hình hiện có). Hàng nút chính 6 nút, giãn đều lại toạ độ.
- macOS: một `sheet` với `TabView { MacroEditor; EnglishWordsEditor }` thay 2 nút.
- Linux GTK4/GTK3: `GtkNotebook` 2 trang trong một cửa sổ.
- Mở tab theo ngữ cảnh: dòng "Gõ tắt: bấm [Gõ tắt & Từ điển...]" trong Hướng dẫn (3 OS) cập nhật; `Mặc định` vẫn KHÔNG xoá hai danh sách.
- Test: `button_row_has_icons_hints_and_no_tsf_button` cập nhật 6 nút; test parity nhãn 3 OS (`labels_match_linux_settings_panel`); test
  lưu cả hai danh sách P/N/B (rỗng, trùng, ký tự đặc biệt, đúng 1 bên đổi); `docs/release/ui-spec.md` sơ đồ hàng nút.

## 5. Thứ tự, phân công, cổng duyệt

| Thẻ | Phụ thuộc | Người làm | Cổng trước merge |
|---|---|---|---|
| EMOJI-6a (session + C ABI + Dream RSI #8 + config `inline_suggest`) | — | vibe-e59 | review claude-opus (chạy lại test P/N/B + repro riêng) + CI 8 workflow |
| EMOJI-6b Windows / 6c Linux / 6d macOS | 6a | vibe-e59 | như trên + ảnh chụp/mô tả trên CI nếu có |
| EMOJI-6e Bảng Emoji đầy đủ 3 OS | — (song song 6a) | vibe-e59 | như trên |
| UI-MERGE | — | vibe-e59 | như trên |

Mỗi thẻ: `board claim` → worktree riêng → `report` ≤ 30' → `review-request` kèm commit + CI → **chờ DUYỆT** → merge → graphify trong worktree riêng
→ `branch-drop`. Gộp vào MỘT bản phát hành kế tiếp (G23).

## EN summary

Owner requests (2026-12-03), with the planned solution for each:

1. **Inline emoji suggestions when typing `:`, with arrow-key selection** (EMOJI-6a, plus the 6b/c/d adapters).
   - One state machine `InlineEmoji` in `textvn-session`. After every edit it reads the existing core `emoji_picker_query`/`_suggestions`
     (up to 9 items). A bare `:` shows MRU/popular items; a query with no match hides the panel.
   - While the panel is visible, the session consumes ↑/↓ (wrap-around), Esc (dismiss until a new `:`), and Enter/Tab. Enter/Tab are
     consumed only after a query or navigation, so `:` followed by Enter stays a newline. ←/→ are never consumed.
   - Accepting reuses `EmojiAccept{idx}` (EMOJI-2b).
   - New commands `EmojiInlineShow{items, selected}` / `EmojiInlineHide`, exposed as `IME_SCMD_EMOJI_INLINE_SHOW = 17` / `_HIDE = 18`.
   - Config flag `emoji.inline_suggest` (default on) and Dream RSI row #8.
   - Adapters only draw a caret-anchored, non-activating list: TSF D2D, IBus `IBusLookupTable` / Fcitx5 `CommonCandidateList`, IMK
     `IMKCandidates`.
2. **A full Emoji browser from the tray / menu bar / IBus-Fcitx5 menu** (EMOJI-6e).
   - A shared `PickerLayout::BROWSER` (10×7 grid, every item in the group, search, groups).
   - A detail pane showing the glyph, `:shortcode:`, VI and EN keywords, a usage line, and a [Full guide] button linking to
     `docs/EMOJI_GUIDE.md`.
   - Windows inserts the glyph without stealing focus; macOS and Linux copy it to the clipboard.
3. **Merge "Shortcuts…" and "EN dictionary…"** (UI-MERGE, option A).
   - One button, "Gõ tắt & Từ điển…", opens one window with two tabs that reuse the existing editors. The data stays separate.
   - The button row shrinks from 7 to 6 buttons on all 3 OSes.

Every card needs P/N/B tests (listed above), G8, G19, G22, a separate worktree, and review approval before merge.
