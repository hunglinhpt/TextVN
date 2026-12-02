# EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20)

Đóng đúng gap reviewer nêu: trước đây `emoticon_suggestions` / `emoji_accept_suggestion` /
`emoji_picker_query` / `emoji_picker_suggestions` chỉ là API của `textvn-core`, chưa adapter nào
đến được. Nay đi qua một thân duy nhất (G22), đúng pattern EMOJI-5d (`ime_session_emoji_ghost_hint`):

- `session/src/pipeline.rs` (`EngineHost`): `emoticon_suggestions`, `emoticon_suggest_len`,
  `emoji_accept_suggestion(idx) -> Option<(delete_count, insert_text)>`, `emoji_picker_query`,
  `picker_query_range`, `emoji_picker_suggestions(limit)`.
- `session/src/lib.rs` (`Session`): wrapper qua `host()` / `host_mut()`.
- `ffi/src/session_abi.rs` + `ffi/src/lib.rs`: 6 hàm C ABI mới —
  `ime_session_emoticon_suggestions` (glyph cách nhau U+001F + NUL, trả số glyph),
  `ime_session_emoticon_suggest_len`,
  `ime_session_emoji_accept_suggestion` (trả 1 + out_delete + out_text),
  `ime_session_emoji_picker_query`, `ime_session_picker_query_range`,
  `ime_session_emoji_picker_suggestions` (mục `glyph U+001F shortcode` cách nhau U+001E, trả số mục).
  Mọi hàm đều `catch_unwind`, kiểm NULL/cap, không log (G8), không cắt giữa ký tự UTF-8.
- Header C-ABI đồng bộ 3 bản: `ffi/include/textvn_ffi.h`,
  `adapters/macos-app/.../textvn_ffi.h`, `adapters/macos-imk/.../textvn_ffi.h`;
  `cli/src/verify.rs` `abi_exports()` thêm 6 export (gate header check).
- Test P/N/B: `ffi/tests/e10_emoji_session_abi.rs` — dương (gõ `vui :D` ⇒ suggestions + len=2,
  accept(0) ⇒ 1 + delete=2 + glyph, sau accept hết gợi ý; `:fi` ⇒ query/range/suggestions),
  âm (secure ⇒ 0, idx=99 ⇒ 0, NULL ⇒ IME_ERR_INVALID_ARG, cap 0 ⇒ ERR / cap 1 ⇒ 0, `a:b` không mở picker).

## EN

Closes review blocker CHAN-3 of PR #20: EMOJI-2/4 APIs now reach adapters through a single body
(G22), following the EMOJI-5d pattern (`ime_session_emoji_ghost_hint`). Six new C ABI functions on
`ime_session` (emoticon suggestions/len/accept + picker query/range/suggestions), all
`catch_unwind`-guarded, NULL/cap checked, UTF-8 safe, no logging (G8). Headers synced in 3 places,
`abi_exports()` updated, P/N/B ABI tests in `ffi/tests/e10_emoji_session_abi.rs`.
