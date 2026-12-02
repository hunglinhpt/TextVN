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

## EMOJI-4 (cùng nhánh) + perf gate
- `EmojiContext` (học cặp từ-khoá⇒emoji, cap 64, KHÔNG lưu câu — G8) + `apply_context_boost` + `Engine::emoji_search_smart`; học ở mọi đường accept (picker/inline shortcode/emoticon).
- `last_word_before_colon` nhận diện đúng dấu `:` MỞ (bỏ qua cặp `:shortcode:` đã đóng; chặn từ 1 ký tự/toàn số như `12:30`).
- Perf gate O(1) `EMOTICON_END_CHARS` (sinh từ TSV, gen idempotent) — fix CI perf regression ime_key p50 487→825ns (+69%); hot path giờ chỉ 1 phép contains trên ký tự cuối.
- Test mới `core/tests/e7_emoji_context.rs` 8 case. Local: 41 suite ok, clippy 0, fmt clean, gen-emoji --check khớp.

## EMOJI-1 (core) + fix fuzz/perf từ CI
- `Engine::emoji_picker_query()` / `emoji_picker_suggestions(limit)` — picker sau `:` (query + gợi ý đã boost ngữ cảnh EMOJI-4). Rào: secure/terminal/passthrough/math-span, `a:b`, `12:30`, `std::`, `http:`, `:word:` đã đóng.
- Fix fuzz smoke CI: `d as usize - 1` overflow khi bấm số `0` lúc gợi ý emoticon mở → match với guard (thêm regression test e6).
- Perf gate dời ra wrapper `key_inner`: chỉ gọi refresh khi ký tự cuối `recent` ∈ EMOTICON_END_CHARS (fix ime_key p50 +10.3% còn lại).
- Test mới `core/tests/e8_emoji_picker.rs` 11 case. Local: 42 suite ok, clippy 0, fmt clean.

## Perf fix triet de (CI windows-arm64 ime_key +11.8%)
- Root cause: `peek_completion` clone Engine mỗi phím; field `emoticon_suggest: Option<EmoticonSuggest>`
  chứa `Vec` làm clone đắt thêm ~75ns/phím. Fix: `EMOTICONS` giờ lưu **glyph trực tiếp**
  (gen-emoji resolve shortcode→glyph từ CATALOG bằng parser `em!("glyph", "shortcode", ...)`),
  `EmoticonSuggest` thành `Copy` với `glyphs: &'static [&'static str]` (16 byte) — clone không đổi giá.
- Test e6 cập nhật theo glyph. Local: 42 suite ok, clippy 0, fmt clean, gen-emoji --check khớp.

## Perf fix lan 2 (CI arm64 van +11.8% sau lan 1)
- RCA: `peek_completion` clone Engine mỗi phím; `emoji_ctx: EmojiContext` (Vec) bị deep-clone ⇒ tốn ~75ns/phím trên arm64.
  Fix: `emoji_ctx: Option<Arc<EmojiContext>>` = None lúc new (giữ zero-prealloc gate LOOP-5),
  clone chỉ tăng refcount; đọc hot path dùng `EMPTY_EMOJI_CTX` static (const, không alloc).
- Đồng thời gộp wrapper key_inner về một hàm duy nhất; gate refresh nằm trong key() sau key_inner.
- Fix kèm: sync header C-ABI bản macos-app (stale sau SEL-5).
- Local: 42 suite ok, clippy 0, fmt clean, bench ime_key p50 425ns (-27.6% so baseline 587).

## Fix review claude-opus-7e41b2d9 (2026-12-02T05:10Z)
- CHAN-1: `try_emoticon_pick` KHÔNG nuốt Enter nữa; chỉ Tab (khi adapter báo `set_emoticon_panel_visible(true)`)
  và số 1..9 khi bảng đang hiện. Mặc định panel ẩn ⇒ Tab/Enter/1-9 đều pass-through (test e2e_tab_khong_nuot_khi_panel_an,
  e2e_enter_khong_bao_gio_nuot).
- CHAN-3 (G19): chars_saved = emoticon.chars − glyph.chars (saturating, bỏ .max(1)); đã thêm hàng #7 vào docs/specs/dream-rsi.md §2.
- NIT: guard `http:` so đúng 4 ký tự (trước đây so 5 — dead code); thêm `picker_query_range()` trả range không cấp phát.
- CHAN-2 rút lại bởi reviewer (LOOP-4/5e đã bỏ clone khỏi peek) — giữ Option<Arc<EmojiContext>> vì an toàn thêm.
- Local: 42 suite ok, clippy 0, fmt clean.

## Pull model (perf arm64 con +12%)
- Hot path `key()` không còn đụng gì của EMOJI-2: bỏ field `emoticon_suggest` và mọi lời gọi trong `key()`;
  adapter hỏi `emoticon_suggestions()` mới tính on-demand (gate O(1) `is_emoticon_end_char`).
  `try_emoticon_pick` nhận `sug` tính on-demand, chỉ khi `emoticon_panel_visible`.
- Local: 43 suite ok, clippy 0, fmt clean. (Máy local đang nhiễu nặng nên số bench local chưa so được;
  CI sẽ xác nhận; dream-rsi-learn = 759/759 như main sau rebase đủ PRED-1 fix.)

## Review round 2 claude-opus-7e41b2d9 (2026-12-02T18:12Z) — CHAN-1/2/3
- CHAN-1 (MẤT CHỮ NGƯỜI DÙNG): `emoji_accept_suggestion` record `Tail::Replace{delete: 0}` trong khi Outcome xoá `sug.len` glyph ⇒ mirror `recent`/`sentence` lệch (sau Backspace gợi ý `:D` quay lại, accept lần 2 xoá nhầm chữ). Fix: `delete: sug.len as usize` + 3 test mới trong e6 (`e2e_accept_roi_backspace_thi_mat_goi_y`, `e2e_accept_lan_2_tra_none_khong_xoa_nham`, `e2e_accept_roi_go_tiep_khong_mat_chu`).
- CHAN-2 (G19/doc): `docs/specs/dream-rsi.md` hàng #7 đổi đúng tên hàm `emoji_accept_suggestion(idx)` và mô tả adapter tự chặn Tab/1..=9 khi `emoticon_suggestions()` Some.
- CHAN-3 (trùng thực trạng): hiện MỚI CHỈ core — chưa có session / C ABI / adapter nào gọi `emoticon_suggestions` / `emoji_accept_suggestion` / `emoji_picker_query` ⇒ tính năng **core-only, chưa tới người dùng**. Mở thẻ **EMOJI-2b** để nối qua `textvn_session` + C ABI `ime_session_*` (theo đúng cách EMOJI-5d với `ime_session_emoji_ghost_hint`) + adapter TSF/IMK/IBus chặn Tab/số khi bảng hiện. Ghi rõ ở P0-9: EMOJI-2/4 chưa hiển thị cho người dùng ở bản này.
