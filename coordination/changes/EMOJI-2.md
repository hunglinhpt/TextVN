# EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB)

## Thay đổi
- `data/emoji/emoticons.tsv`: 26 emoticon ASCII (`:)`, `:D`, `<3`, ...) → danh sách shortcode (validate tồn tại trong CATALOG).
- `xtask/src/bin/gen_emoji.rs`: `gen_emoticons()` sinh block `EMOTICONS` (sort độ dài giảm — khớp dài nhất trước), idempotent (`--check`).
- `core/src/post/emoji_catalog.rs`: `pub static EMOTICONS` + `emoticon_lookup()` so theo **char** (an toàn emoji nhiều byte — fix panic char-boundary tìm được qua test).
- `core/src/lib.rs`: `Engine.emoticon_suggest` + `refresh_emoticon_suggest()` (**zero-alloc hot path**: so khớp đuôi trực tiếp trên `Vec<char>`, không collect String — giữ nguyên LOOP-5 zero-alloc), `emoticon_suggestions()`, `emoticon_suggest_len()`, `try_emoticon_pick()` (Tab/Enter → glyph đầu, số 1..9 → glyph tương ứng, Replace delete đúng số glyph; phím khác huỷ giữ ASCII). Rào: secure/passthrough/terminal/math-span/đang duyệt vòng dự đoán/prev alphanumeric (`a:D`, `12:30`).
- `core/tests/e6_emoticon_pnb.rs`: 16 test (catalog hợp lệ, e2e dương/âm).

## Kết quả local
- `cargo test -p textvn-core`: 40 suite ok (EXIT=0), trong đó e6 16/16.
- `cargo clippy -p textvn-core --all-targets`: 0 warning. `cargo fmt --check`: clean.
