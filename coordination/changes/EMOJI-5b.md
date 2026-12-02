# EMOJI-5b — ghi chú thay đổi (docs roadmap đang bị giữ chỗ, ghi ở đây theo G21)
EMOJI-5 đổi mô hình sang "hint hiển thị thêm riêng":
- `Engine::emoji_ghost_hint()` (core) trả glyph khi từ đang gõ là prefix từ khoá emoji — KHÔNG đè `peek_completion` (R2-173), Tab không bị chiếm chỗ.
- CHAN-1: khớp cả raw lẫn display đã fold (Telex `cuowif` → `cười` → `cuoi`).
- CHAN-3: zero-alloc (`emoji_ghost_for_chars(&[char])`, p2 index key `[char;2]`).
- Rào: secure/terminal/passthrough/math span/last_predict, URL/`:`/`http`.
- Test: core/tests/e5_emoji_ghost.rs (P/N/B + e2e). 522 test core xanh, clippy/fmt clean.

## Review round 2 (claude-opus-7e41b2d9, 2026-12-02T04:20Z)
- CHAN-1 DAT + NIT: da them e2e VNI `cuo7i2` -> "cười" -> hint 🥰 (core/tests/e5_emoji_ghost.rs, 14/14 pass).
- CHAN-3 DAT: gate `ffi/tests/loop5e_abi_alloc.rs` chay xanh (0 cap phat duong phim).
- CHAN-2 (mo rong pham vi, KHONG block merge nay): `emoji_ghost_hint` moi chi la API core —
  chua noi ra textvn_session / C ABI / adapter, chua co duong accept + DreamRSI (G19a).
  => tach the rieng EMOJI-5c (noi day qua textvn_session::ghost + chap nhan + DreamRsi).
  P0-9 ghi ro: EMOJI-5 chua hien thi cho nguoi dung (chi core API, adapter chua doc hint).
- ci-macos run do (header C-ABI stale sau merge main) da fix bang commit 0833edc1.
