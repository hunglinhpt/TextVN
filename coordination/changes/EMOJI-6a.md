# EMOJI-6a — Bảng gợi ý emoji inline khi gõ `:` (P0-11 §1)

## VI

**Vấn đề:** EMOJI-2/2b mới có bảng picker nổi do adapter tự vẽ; với kiểu gõ `:shortcode` của người dùng quen Slack/Discord/Zalo thì cần một bảng inline chữ mờ ngay tại vị trí con trỏ, điều hướng bằng ↑/↓, chọn bằng Enter/Tab, đóng bằng Esc — không được nuốt phím khi chưa có query.

**FCA:**
- `session/src/emoji.rs`: máy trạng thái `InlineEmoji` (enabled/visible/items/selected/navigated/query/colon_pos/dismissed), `INLINE_MAX = 9`, `on_key(vk)` trả `Pass | Eat | Accept` (↑/↓ đổi selected có xoay vòng, Esc dismiss đúng vị trí `:`, Enter/Tab với query rỗng và chưa điều hướng thì Pass để xuống dòng, ←/→/Backspace không bao giờ nuốt).
- `session/src/pipeline.rs`: `refresh_inline()` đọc picker của engine (`picker_query_range` + `emoji_picker_suggestions`) sau MỌI sự kiện, phát `EmojiInlineShow/Hide` khi chữ ký đổi (dedupe theo `(số mục, selected, glyph đầu)`); trong `key_down` nếu bảng đang hiện thì nuốt phím điều hướng/chọn/đóng (Eat/Accept), Accept đi qua `emoji_accept_cmd` (đường EmojiAccept của EMOJI-2b — chỉ xoá phần đã commit), Esc và accept đều phát thêm `EmojiInlineHide`; Enter với query rỗng bị ẩn bảng nhưng vẫn Pass.
- `session/src/lib.rs`: `SessionCommand::EmojiInlineShow { items, selected }` / `EmojiInlineHide`; `configure()` áp `config.suggest.emoji_inline`; **FCA:** `with_config`/`with_config_imk` cũng phải `set_inline_enabled` (trước đây chỉ `configure()` set — session tạo từ ABI với config off vẫn bật inline).
- `config`: `SuggestSettings.emoji_inline: bool` (serde default = true, backward-compatible), schema `schemas/config.v1.schema.json` + doc P0-3.
- C ABI (`ffi`): `IME_SCMD_EMOJI_INLINE_SHOW = 17` (arg0 = selected, text = các mục `glyph U+001F shortcode` cách nhau U+001E), `IME_SCMD_EMOJI_INLINE_HIDE = 18`; `DEGRADE_ORDER` thêm nhóm Show trước Ghost (4 cấp: IPC → ASSIST_SHOW → INLINE_SHOW → GHOST); 3 header C; `cli verify` 74/74.
- Guard: ô secure/terminal/math và `a:b`, `12:30`, `http:` không bao giờ Show (rule của engine picker).

**Test:** `session/tests/emoji_inline_pnb.rs` (5 test × 3 OS TSF/Linux/IMK: Show sau `:`, điều hướng ↓, Enter accept = Commit glyph + Hide + Eat, Esc = Hide + Eat + dismissed, `:`+Enter không nuốt, secure/rao không Show, `emoji_inline=false` không Show, xoay vòng ↑/↓, Backspace xoá `:` ⇒ Hide); `ffi/tests/e11_emoji_inline_abi.rs` (4 test: payload đúng định dạng U+001F/U+001E, Esc/Enter qua ABI, `a:b` + secure không Show, config off không Show); cập nhật `e10` và `loop5e_degrade` cho DEGRADE_ORDER 4 cấp.

## EN

**Problem:** EMOJI-2/2b only had a floating picker drawn by the adapter; users used to `:shortcode` typing (Slack/Discord/Zalo style) need an inline ghost-text table at the caret: navigate ↑/↓, accept Enter/Tab, dismiss Esc — without swallowing keys when the query is empty.

**FCA:** same modules as above — `InlineEmoji` FSM in `emoji.rs`, `refresh_inline()` in `pipeline.rs` emitting `EmojiInlineShow/Hide` after every event, key interception in `key_down`, config `suggest.emoji_inline` (default true) applied in `configure()` **and** `with_config*` (fix), C ABI kinds 17/18, DEGRADE_ORDER gains the inline-show group (4 levels). Tests: 5 session tests × 3 OS + 4 FFI tests; e10/loop5e updated.
