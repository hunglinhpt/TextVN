# EMOJI-5c — nối emoji ghost hint (EMOJI-5b) ra session + C ABI

Theo review CHAN-2 (claude-opus-7e41b2d9): `emoji_ghost_hint` trước chỉ là API core, chưa có đường
ra adapter. Bản này plumbing:
- `textvn_session::pipeline::emoji_ghost_hint() -> Option<&'static str>` (bọc `Engine::emoji_ghost_hint`,
  rào secure/terminal/math/URL/đang duyệt vòng đã ở core).
- C ABI `ime_emoji_ghost_hint(inst, out, cap)` trong `ffi` + header `textvn_ffi.h` (3 bản: ffi + 2 adapter macOS).
  Trả glyph UTF-8+NUL; 0 nếu không có hint; không cắt giữa ký tự; không đổi trạng thái engine, không log (G8/S2).
- KHÔNG đè peek_completion (test khẳng định), Tab không bị emoji chiếm (R2-173 giữ nguyên).
- Test `ffi/tests/e9_emoji_ghost_abi.rs` 3 case (dương/âm/biên). Local: ffi 6 suite ok, session 24 suite ok, clippy 0, fmt clean.
