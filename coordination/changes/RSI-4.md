# RSI-4 — ngưỡng tin cậy cho chữ mờ (P0-8 §6 M3) · Confidence threshold for ghost text

> Task `RSI-4` (M, Dep: RSI-3 ✓) · agent `claude-opus-7e41b2d9` · Song ngữ VI / EN 1:1.

## VI

### Phân tích (tập DEV `corpus/dev/`, đối chiếu tập EVAL `corpus/eval/`)
Bộ ghi đặc trưng tạm (không commit) trong người dùng oracle của `textvn-bench` chia mọi chữ mờ xét được theo
(ngôn ngữ, số ký tự đã gõ của từ, độ dài chữ mờ, từ đơn / cụm). Nhóm nổi bật:

| Nhóm | DEV hiện / đúng | EVAL hiện / đúng |
|---|---|---|
| Cụm nối tiếp ngay sau dấu cách (đã gõ 0 ký tự của từ mới) — VI | 154 / 0 | 441 / 0 |
| Cụm nối tiếp ngay sau dấu cách — EN | 76 / 0 | 196 / 0 |
| Cụm dài (≥ 9 ký tự) giữa từ | ~140 / 0 | ~390 / 1 |

Cụm nối tiếp bảng tĩnh ngay sau dấu cách người dùng tự gõ đúng **0 / ~850 lần** (≈ 1/4 mọi chữ mờ sai) — kỳ vọng
`P(đúng)·ký tự tiết kiệm − (1−P)·chi phí nhiễu` âm ở mọi chi phí > 0.

### Quyết định của chủ repo (2026-11-29, AskUserQuestion)
1. **Phương án B**: ẩn chữ mờ cụm bảng tĩnh sau dấu cách người dùng TỰ gõ; GIỮ "nhận gợi ý → Space → cụm kế" (R2-173).
2. **Tab vẫn chèn**: Tab là phím bấm tường minh — sau dấu cách không có chữ mờ, Tab vẫn dự đoán như R2-120
   ("Thank you " + Tab → "very much"). Bất biến R2-173 giữ dạng: chữ mờ **đang hiện** thì Tab chèn đúng nó.

### Thay đổi (`core/src/lib.rs`, `core/src/post/predict.rs`)
- `enum PhraseAsk { Peek, Tab, CtrlSpace }`: `resolve_next_phrase_matches` biết ai hỏi. Ngưỡng chỉ áp khi con trỏ ngay sau
  ký tự trắng VÀ không phải "vừa nhận + một dấu cách" (`space_right_after_accept`, field `last_accepted` ghi ở
  `note_accepted`, so không phân biệt hoa thường) VÀ không phải Ctrl+Space.
  - `Peek`: chỉ cụm CÁ NHÂN (`predict_next_phrase_matches_personal_only` — bảng tĩnh không chiếm hết 5 chỗ rồi bị lọc mất);
    không có ⇒ không chữ mờ.
  - `Tab`: chữ mờ cá nhân đang hiện ⇒ chèn ĐÚNG nó; không có ⇒ danh sách đầy đủ (R2-120).
  - `CtrlSpace`: không đổi.
- `PhraseMatch.personal` (cờ nguồn cá nhân); `next_phrase_matches_impl(.., include_static)`.

### Số đo (`textvn-bench dream-rsi`, máy dev, cùng bản dựng)
| KPI | Trước | Sau |
|---|---|---|
| Chữ mờ hiện / đúng | 3 185 / 480 | **2 721** / 480 |
| Nhiễu (chữ mờ sai / 100 phím) | 30,8 | **25,5 (−17%)** — VI 31,2 → 25,1 · EN 30,2 → 26,3 |
| precision@ghost (xét được) | 15,1% (18,7%) | **17,6% (22,8%)** |
| KSR-oracle tổng / VI / EN / bench | 687 / 524 / 145 / 18 | **không đổi** |
| accepts · bất biến · lệch | 395 · 0 · 0 | **không đổi** |
| Học cá nhân VI (lượt 1 / phiên / khởi động lại) | 620 / 631 / 746 | 624 / 635 / **754** |
| Học cá nhân EN | 223 / 236 / 438 | 223 / **237** / 438 |

Phương án C (ẩn cả sau khi nhận) đo được nhiễu 23,3 nhưng bỏ luồng R2-173 chủ repo yêu cầu — không chọn.

### Lỗi bắt được trong lúc làm (đã sửa trước commit)
Bản đầu "Tab vẫn chèn" cho Tab dùng danh sách đầy đủ khi chữ mờ CÁ NHÂN đang hiện ⇒ cụm tĩnh khoá dài hơn thắng ⇒ **Tab ≠
chữ mờ** (R2-173). Gate KSR không thấy vì lượt đo học cá nhân bỏ qua `invariant_breaks` (lượt chính 0 vì không có hồ sơ).
Sửa bằng `PhraseAsk::Tab` ưu tiên đúng tập chữ mờ; ca 4 của test mới khoá lại. Lỗ gate (lượt học không kiểm bất biến)
ghi riêng mã lỗi + gate trong `textvn-bench`.

### Kiểm thử
- `core/tests/r2_173_prediction_chain.rs::rsi4_cum_tinh_sau_dau_cach_tu_go_khong_goi_y_nhung_giu_chuoi_va_ca_nhan`
  (4 ca: tự gõ + dấu cách ⇒ không chữ mờ, Tab vẫn chèn; vừa nhận + dấu cách ⇒ chữ mờ cụm kế; cụm cá nhân ⇒ chữ mờ + Tab
  chèn đúng; cá nhân khoá ngắn hơn tĩnh ⇒ Tab chèn đúng chữ mờ cá nhân). Đột biến (D3) 5/5 đỏ: bỏ ngưỡng; chặn cả sau khi
  nhận; personal-only lẫn bảng tĩnh; Tab bỏ qua chữ mờ cá nhân; chặn cả Tab.
- `greeting_and_office_contexts_chain`, `space_after_accept_keeps_suggesting` cập nhật theo quyết định; 6 test R2-120
  "dấu cách + Tab" **giữ nguyên** và xanh; `loop4_pure_peek_matches_real_tab_100_percent` thêm đúng MỘT ngoại lệ (peek
  None sau ký tự trắng nhưng Tab chèn). `r2_173_ghost_equals_real_tab_fuzz` + `loop3_fuzz_audit` xanh.
- `cargo test -p textvn-core` toàn bộ xanh; clippy Windows + Linux `-D warnings`; rustfmt.

## EN

### Analysis (DEV set `corpus/dev/`, checked against the EVAL set `corpus/eval/`)
A temporary feature recorder (never committed) in the `textvn-bench` oracle user bucketed every judgeable ghost by
(language, characters typed of the current word, ghost length, single word / phrase). Stand-out buckets:

| Bucket | DEV shown / correct | EVAL shown / correct |
|---|---|---|
| Next phrase right after a space (0 chars of the new word typed) — VI | 154 / 0 | 441 / 0 |
| Next phrase right after a space — EN | 76 / 0 | 196 / 0 |
| Long phrase (≥ 9 chars) mid-word | ~140 / 0 | ~390 / 1 |

Static-table next phrases right after a space the user typed were correct **0 / ~850 times** (≈ 1/4 of all wrong ghosts) —
the expected value `P(correct)·chars saved − (1−P)·noise cost` is negative for any cost > 0.

### Owner's decisions (2026-11-29, AskUserQuestion)
1. **Option B**: hide the static-table phrase ghost after a space the user typed themselves; KEEP "accept a suggestion →
   Space → next phrase" (R2-173).
2. **Tab still inserts**: Tab is a deliberate key press — after a space with no ghost, Tab still predicts as in R2-120
   ("Thank you " + Tab → "very much"). The R2-173 invariant now reads: when a ghost **is shown**, Tab inserts exactly it.

### Changes (`core/src/lib.rs`, `core/src/post/predict.rs`)
- `enum PhraseAsk { Peek, Tab, CtrlSpace }`: `resolve_next_phrase_matches` knows who asks. The threshold applies only when
  the cursor is right after a whitespace char AND it is not "just accepted + one space" (`space_right_after_accept`, field
  `last_accepted` set in `note_accepted`, case-insensitive) AND it is not Ctrl+Space.
  - `Peek`: PERSONAL phrases only (`predict_next_phrase_matches_personal_only` — static rows cannot take all 5 slots and
    then be filtered away); none ⇒ no ghost.
  - `Tab`: a personal ghost is shown ⇒ insert exactly it; none ⇒ the full list (R2-120).
  - `CtrlSpace`: unchanged.
- `PhraseMatch.personal` (personal-source flag); `next_phrase_matches_impl(.., include_static)`.

### Numbers (`textvn-bench dream-rsi`, dev machine, same build)
| KPI | Before | After |
|---|---|---|
| Ghosts shown / correct | 3,185 / 480 | **2,721** / 480 |
| Noise (wrong ghosts / 100 keys) | 30.8 | **25.5 (−17%)** — VI 31.2 → 25.1 · EN 30.2 → 26.3 |
| precision@ghost (judgeable) | 15.1% (18.7%) | **17.6% (22.8%)** |
| KSR-oracle total / VI / EN / bench | 687 / 524 / 145 / 18 | **unchanged** |
| accepts · invariant · diverged | 395 · 0 · 0 | **unchanged** |
| Personal learning VI (pass 1 / session / restart) | 620 / 631 / 746 | 624 / 635 / **754** |
| Personal learning EN | 223 / 236 / 438 | 223 / **237** / 438 |

Option C (also hide right after an accept) measured noise 23.3 but drops the R2-173 flow the owner asked for — not chosen.

### Bug caught while working (fixed before the commit)
The first "Tab still inserts" draft let Tab use the full list while a PERSONAL ghost was shown ⇒ a static phrase with a
longer key won ⇒ **Tab ≠ ghost** (R2-173). The KSR gate did not see it because the personal-learning passes ignore
`invariant_breaks` (the main pass has 0 because it has no profile). Fixed by `PhraseAsk::Tab` preferring exactly the ghost
set; case 4 of the new test locks it. The gate hole (learning passes not checking the invariant) gets its own error code +
gate in `textvn-bench`.

### Testing
- `core/tests/r2_173_prediction_chain.rs::rsi4_cum_tinh_sau_dau_cach_tu_go_khong_goi_y_nhung_giu_chuoi_va_ca_nhan`
  (4 cases: typed + space ⇒ no ghost, Tab still inserts; just accepted + space ⇒ next-phrase ghost; personal phrase ⇒ ghost +
  Tab inserts it; personal key shorter than static ⇒ Tab inserts exactly the personal ghost). Mutations (D3) 5/5 red: no
  threshold; also blocking after an accept; personal-only mixing in static rows; Tab ignoring the personal ghost; also
  blocking Tab.
- `greeting_and_office_contexts_chain`, `space_after_accept_keeps_suggesting` updated to the decision; the 6 R2-120
  "space + Tab" tests are **unchanged** and green; `loop4_pure_peek_matches_real_tab_100_percent` gains exactly ONE
  exception (peek None after a whitespace char while Tab inserts). `r2_173_ghost_equals_real_tab_fuzz` + `loop3_fuzz_audit`
  green.
- Full `cargo test -p textvn-core` green; clippy Windows + Linux `-D warnings`; rustfmt.
