# EMOJI-5b — ghi chú thay đổi (docs roadmap đang bị giữ chỗ, ghi ở đây theo G21)
EMOJI-5 đổi mô hình sang "hint hiển thị thêm riêng":
- `Engine::emoji_ghost_hint()` (core) trả glyph khi từ đang gõ là prefix từ khoá emoji — KHÔNG đè `peek_completion` (R2-173), Tab không bị chiếm chỗ.
- CHAN-1: khớp cả raw lẫn display đã fold (Telex `cuowif` → `cười` → `cuoi`).
- CHAN-3: zero-alloc (`emoji_ghost_for_chars(&[char])`, p2 index key `[char;2]`).
- Rào: secure/terminal/passthrough/math span/last_predict, URL/`:`/`http`.
- Test: core/tests/e5_emoji_ghost.rs (P/N/B + e2e). 522 test core xanh, clippy/fmt clean.
