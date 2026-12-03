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

## Review round 3 claude-opus-7e41b2d9 (CHAN-1/2/3) — accept đi qua pipeline như sự kiện session

- CHAN-1: thêm `SessionEvent::EmojiAccept { idx, now_ms }` + `EngineHost::emoji_accept_cmd` — hủy preedit
  (`Composer::cancel` mới + `last_preedit.clear`), chỉ `DeleteBefore` phần ĐÃ COMMIT (overlap với
  `composer.current()` / `last_preedit` / `imk.marked()`, lấy max — `preedit_overlap`), rồi `Commit`
  glyph đúng thứ tự R2-167 (Commit trước SetPreedit rỗng). C ABI đổi chữ ký:
  `ime_session_emoji_accept_suggestion(s, idx, out: *mut ime_session_out_v1) -> i32` đi qua
  `IME_SEV_EMOJI_ACCEPT` (12) như `ime_session_event`, trả 1 nếu có Commit/DeleteBefore.
- CHAN-2: không còn out_text/cap ⇒ không thể "accept nhưng adapter không có chữ"; idx sai ⇒ 0, không đổi state.
- CHAN-3: `ime_session_picker_query_range` (offset trong buffer recent — sai ngữ nghĩa) thay bằng
  `ime_session_emoji_picker_committed_len` = số ký tự cụm `:query` đã commit trong document.
  Core thêm `emoticon_text()` + `emoji_picker_accept(idx)` (xoá CẢ dấu `:` — cụm `:query` được thay bằng glyph).
- Test: `session/tests/emoji_accept.rs` 3 P/N/B (Linux lẫn IMK: emoticon DeleteBefore đúng phần đã commit,
  picker committed theo OS, không gợi ý/idx sai ⇒ không đổi state, sau accept gõ tiếp không dính preedit cũ);
  `ffi/tests/e10_emoji_session_abi.rs` 3 P/N/B; `session/tests/invariants.rs` cover variant mới;
  verify header 2 chiều (IME_SEV_EMOJI_ACCEPT=12). Local: 79 suite ok, clippy 0, fmt clean.

## Review round 4 (CHAN-4 + NIT)

- CHAN-4: `picker_query_range` (core) — khoảng trắng/xuống dòng sau `:` ⇒ picker đóng ngay
  (`: fi`, `:fi `, `vui :D ` đều đóng; `:` cuối và `:fi` vẫn mở). Test P/N/B mới
  `core/tests/e8_emoji_picker.rs::chan4_khoang_trang_sau_colon_dong_picker`.
- NIT: `emoji_accept_cmd` set `surrounding = None` sau khi sửa tài liệu (D12 không dùng chữ trước caret cũ).
