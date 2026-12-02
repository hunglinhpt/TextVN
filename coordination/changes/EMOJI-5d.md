# EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-02 · Từ review EMOJI-5c (CHẶN còn lại / remaining blocker)

## VI

**Vấn đề**: EMOJI-5c (4b276126, PR #18 — merge với 0 review) chỉ mở `ime_emoji_ghost_hint(const ime_instance*, …)`.
Từ SF-23 mọi adapter (TSF, IMK, IBus, Fcitx5) chỉ giữ `ime_session` ⇒ không adapter nào gọi được ⇒ hint emoji của
EMOJI-5b không có đường ra màn hình (CHẶN trong review EMOJI-5c).

**Sửa**:
- `ime_session_emoji_ghost_hint(const ime_session*, char *out, size_t cap)` → `EngineHost::emoji_ghost_hint` (rào
  secure/terminal/math/URL/đang duyệt vòng nằm ở core). Session không có engine ⇒ 0; NULL / `cap == 0` ⇒
  `IME_ERR_INVALID_ARG`. Chỉ đọc, không đổi trạng thái, không log (G8).
- G22: phần ghi glyph + NUL (không cắt giữa ký tự UTF-8) tách thành MỘT thân `write_emoji_hint`, dùng chung cho bản
  `ime_instance` và bản session.
- Header 3 bản (ffi + 2 adapter macOS) + `cli verify` (79 export, đúng thứ tự).
- Chưa làm (thẻ sau): adapter vẽ glyph cạnh chữ mờ (TSF/IMK/IBus/Fcitx5) — Tab vẫn chỉ nối chữ mờ (R2-173).

**Kiểm (P/N/B)** `ffi/tests/emoji5d_session_ghost_abi.rs`: dương — gõ `cuoi` qua session ⇒ 🥰, trùng bản `ime_instance`;
âm — ô secure, từ không khớp, session không có engine ⇒ 0; biên — `cap` thiếu 1 byte cho NUL ⇒ 0, vừa khít ⇒ 4 byte,
`s`/`out` NULL và `cap == 0` ⇒ `IME_ERR_INVALID_ARG`.

## EN

**Problem**: EMOJI-5c (4b276126, PR #18, merged with 0 reviews) only exposed `ime_emoji_ghost_hint(const ime_instance*, …)`.
Since SF-23 every adapter (TSF, IMK, IBus, Fcitx5) holds only an `ime_session`, so no adapter can call it and the EMOJI-5b
emoji hint has no path to the screen. This was the blocker in the EMOJI-5c review.

**Fix**:
- `ime_session_emoji_ghost_hint(const ime_session*, char *out, size_t cap)` calls `EngineHost::emoji_ghost_hint`. The
  secure/terminal/math/URL/cycling guards stay in core.
  - A session without an engine returns 0.
  - NULL or `cap == 0` returns `IME_ERR_INVALID_ARG`.
  - It is read-only, changes no state and logs nothing (G8).
- G22: writing the glyph + NUL (never splitting a UTF-8 character) is now ONE body, `write_emoji_hint`, shared by the
  `ime_instance` and session versions.
- All 3 header copies (ffi + 2 macOS adapters) and `cli verify` (79 exports, in order) are updated.
- Not done yet (next card): adapters drawing the glyph next to the ghost text (TSF/IMK/IBus/Fcitx5). Tab still only
  inserts the ghost text (R2-173).

**Testing (P/N/B)**, in `ffi/tests/emoji5d_session_ghost_abi.rs`:
- Positive: typing `cuoi` through a session gives 🥰, the same as the `ime_instance` version.
- Negative: a secure field, a non-matching word and a session without an engine all give 0.
- Boundary:
  - a `cap` one byte short of the NUL gives 0;
  - an exact fit gives 4 bytes;
  - a NULL `s`/`out` or `cap == 0` gives `IME_ERR_INVALID_ARG`.
