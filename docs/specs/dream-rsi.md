<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19)

> **Trạng thái:** Implemented 0.2.67 · **G19** (docs/00-WORKFLOW.md): mọi agent
> code bộ gõ buộc review & implement Dream RSI. User rule 2026-11-07: "gợi ý
> phải luôn tiến hóa… áp dụng dream rsi… áp rule cho mọi agent code hệ thống
> này buộc phải review implement áp dụng dream rsi cho bộ gõ này."

## 1. Dream RSI là gì

RSI (Repetitive Strain Injury) = chấn thương do gõ phím lặp lại. Sứ mệnh của
bộ gõ thông minh là **giảm số phím user phải gõ**. Dream RSI là bộ metrics
biến sứ mệnh đó thành **số đo kiểm chứng được**:

| Metric | Ý nghĩa | Nguồn đếm |
|---|---|---|
| `keys_typed` | Số phím gõ chữ **thật** của user | `Engine::key()` — key-down, không injected, không modifier, không chord, `printable().is_some() && !is_ctrl_space()` |
| `accepts` | Số lần user **nhận** prediction | Mỗi accept-point (bảng §2) |
| `chars_saved` | Tổng ký tự user **không phải gõ** | Công thức theo từng đường accept (bảng §2) |
| `savings_rate_pct()` | `chars_saved / (chars_saved + keys_typed) × 100` | Tính suy ra, saturating (không panic, không chia 0) |
| `sel_fixes` (SEL-5b) | Số lỗi user **đã sửa** qua kiểm tra vùng chọn (SEL-1/SEL-5) | `Engine::note_sel_fixes(n)` — adapter gọi `ime_session_note_sel_fixes` / `ime_note_sel_fixes` SAU khi chèn văn bản đã sửa thành công, `n` = `fixes_applied` của `ime_document_report_apply_checked` (mục có `replacement ≠ original` thực áp). Bộ đếm **riêng**: không vào `accepts`/`chars_saved`/savings-rate (sửa lỗi ≠ tiết kiệm phím). Xuất qua drain `rsi_delta.sel_fixes`; lưu ở `style_profile.rsi.sel_fixes` |

**"Dream"** = mục tiêu tiến hóa: bộ gõ tự học (P7) ngày càng đoán đúng ⇒
savings-rate trên corpus **tăng dần qua các version**. Một tính năng mới
làm rate giảm = hồi quy chất lượng gợi ý = **không merge** (G19c).

**G8:** counters tổng hợp — không phím, không text, không từ trong metrics.

## 2. Các accept-point + công thức `chars_saved`

| # | Đường accept | Trigger | `chars_saved +=` | Vị trí |
|---|---|---|---|---|
| 1 | VN completion | Tab/Ctrl+Space sau Telex-transform (word active) | `completion.chars − typed.chars` (typed = `word.display`) | `try_vn_complete` |
| 2 | EN/style-word completion | Tab (word chưa active — ASCII thuần) | `completion.chars − typed.chars` | `try_english_complete` |
| 3 | Space-accept | Space với `suggest_space_complete` | như #2 (space user đã gõ không đếm là saved) | #2 với `append` |
| 4 | Cycle candidate (không cộng `accepts` — cả vòng là một lượt nhận) | Tab/Ctrl+Space khi `last_predict` mở | `cand_mới.chars − max(glyphs_cand_cũ, glyphs_dài_nhất_đã_chèn)` (saturating — duyệt dài → ngắn → dài không tính hai lần) | `try_cycle_predict` |
| 5 | Next-phrase | Ctrl+Space/Space sau ngữ cảnh nhiều từ | nguyên số glyph cụm engine chèn (`phrase_glyphs`) | `try_predict_next_phrase` |
| 6 | **Chuỗi gợi ý (R2-173)** — Tab ngay sau khi nhận, còn cụm nối tiếp khoá ≥ 2 từ | Tab khi `last_predict` mở | ứng viên cũ chốt `accepted`; cụm mới cộng như #5 (`+1 accepts`, `+phrase_glyphs`) — Backspace ngay sau chỉ gỡ cụm mới | `try_chain_after_accept` → `try_predict_next_phrase` |
| 8 | **Picker `:` inline accept (EMOJI-6a)** — Enter/Tab chọn mục đang chọn của bảng inline (chỉ khi đã có query hoặc đã điều hướng ↑↓); click chuột qua `EmojiAccept{idx}` — cùng đường `emoji_picker_accept`/`emoji_accept_suggestion` | Enter/Tab (bảng inline đang hiện, đã có query hoặc đã điều hướng) hoặc click | `(':' + query).chars − glyph.chars` (saturating, KHÔNG max(1)) | `emoji_picker_accept(idx)` / `emoji_accept_suggestion(idx)` |
| 7 | **Emoticon accept (EMOJI-2)** — adapter tự chặn Tab/số khi bảng gợi ý đang hiện (`emoticon_suggestions()` trả Some) rồi gọi `emoji_accept_suggestion(idx)`; Enter và số không bao giờ bị chiếm khi bảng ẩn | Tab / 1..=9 (bảng emoticon đang hiện, do adapter chặn) | `emoticon.chars − glyph.chars` (saturating, KHÔNG max(1)) | `emoji_accept_suggestion(idx)` |

**RSI-4 (ngưỡng tin cậy, 2026-11-29):** chữ mờ của #5 từ BẢNG TĨNH không vẽ ngay sau dấu cách người dùng tự gõ (đúng 0/~850 lần trên corpus) — trừ ngay sau khi nhận + một dấu cách (#6) và cụm CÁ NHÂN. Đường accept không đổi: Tab / Ctrl+Space vẫn nhận cụm theo yêu cầu (R2-120) và cộng Dream RSI như #5; chữ mờ đang hiện thì Tab chèn đúng nó (R2-173). Xem `coordination/changes/RSI-4.md`.

Mọi hook đều `saturating_add` — không panic, không trôi lùi.

**Từ chối (R2-147):** Backspace/Esc ngay sau khi chèn gỡ phần vòng duyệt đó đã cộng
(`PredictCycle::rsi_accepts`/`rsi_saved`) — số đo chỉ gồm chữ người dùng giữ. Từ/cụm được học ở
phím kế tiếp (`settle_predict`), không phải lúc chèn; `reset()` vẫn học (đường fail-open khi áp
ứng viên lỗi được chấp nhận là rủi ro nhỏ: `reset()` coi như người dùng giữ ứng viên — đổi focus,
click sau khi nhận là đường phổ biến hơn nhiều so với áp lỗi). Duyệt vòng chỉ cộng `chars_saved`;
`accepts` đếm một lần cho cả vòng.

### Quy tắc khi THÊM đường accept mới (G19a)

1. Đếm `accepts += 1` ngay tại điểm Outcome được tạo (sau guard `MAX_TEXT`,
   trước khi mở cycle-state).
2. Đếm `chars_saved` theo đúng nghĩa "số ký tự user không phải gõ":
   - completion → candidate − phần user đã gõ;
   - cycle → chênh lệch glyph giữa candidate mới và cũ;
   - cụm mới chèn → nguyên glyph cụm (gồm space engine tự thêm).
3. KHÔNG đếm space user bấm làm `chars_saved` (nó nằm trong `keys_typed`).
4. Thêm case vào `core/tests/dream_rsi_100.rs` với số chính xác từng bước.

## 3. Luật `keys_typed` (G19b)

Đếm ĐÚNG khi: `key_down && !is_injected && !is_modifier && (!is_chord || is_ctrl_space) && printable().is_some() && !is_ctrl_space()`.
Không đếm: key-up, phím engine tự bơm (chống loop P0-3 §6), Shift/Ctrl/Alt/
Win/Caps đơn, chord hệ thống (Ctrl+V…), phím điều hướng (`printable == None`).
Lý do: rate phải phản ánh **gõ chữ thật** — đếm sai là metrics lying.

## 4. Drain + persist

`style_drain_json()` gắn kèm khối:

```json
"rsi":{"keys_typed":N,"accepts":N,"chars_saved":N,"savings_rate_pct":N}
```

- Adapter (TSF Windows) drain cùng words/corrections → IPC `Message::StyleUpdate`
  → tray. `config::parse_style_drain` **bỏ qua khối `rsi` an toàn** (serde default — không
  `deny_unknown_fields`): merge words/corrections không chết vì metrics. macOS/Linux không có
  đường tray: `ime_style_profile_persist` ghi thẳng vào `config.json` lúc mất focus (R2-152).
- Counters `DreamRsi` là **cumulative trong phiên** engine (không reset khi
  drain) — rate ổn định, phù hợp đối chiếu giữa các bản.
- **Bền vững qua phiên (0.2.74):** drain còn mang khối `rsi_delta` = phần tăng **kể từ lần drain
  trước** (engine giữ `rsi_reported`, chốt khi `style_clear_pending`; peek không tiêu thụ). Host cộng
  dồn `rsi_delta` (KHÔNG cộng khối `rsi`) vào `config.style_profile.rsi` → Cài đặt hiển thị "Dream RSI:
  tiết kiệm X% số phím (N ký tự)" cùng định dạng 3 OS. Windows: tray gom drain chỉ-có-số-đo và ghi tối
  đa 1 lần/60 s, **không** phát `ConfigReload` (reload reset từ đang gõ); drain có từ/cặp thật ghi ngay
  kèm số đo đang gom. Giới hạn đã biết: Backspace hoàn tác một accept đã được báo (R2-147) làm
  số hiện tại thấp hơn số đã giao → delta kế tiếp bị thiếu 1 accept (sai lệch nhỏ, không âm).
- **Bảng phạt từ chối (RSI-5 Part 2b):** bảng đổi ⇒ drain mang `rejections` + `rejections_full:true` (ảnh đầy đủ); nơi lưu THAY danh sách bằng `textvn_config::StyleRejectionsDrain` (một luật cho tray / macOS / Linux / bench) — tha thứ và bán rã xuống được đĩa; drain cũ không cờ gộp max.
- **Bán rã hồ sơ từ (RSI-3b, chủ repo 2026-11-29: theo CHU KỲ HỌC, không lưu ngày giờ):** mỗi `style_profile.words[]` mang `idle` = số lần-từ đã học (tổng count các drain) kể từ lần dùng từ đó gần nhất; dùng lại ⇒ 0; mỗi `STYLE_IDLE_HALF_LIFE` (30 000) lần-từ không dùng ⇒ `count` chia đôi (tối thiểu 1). Đo bằng LƯỢNG GÕ — nghỉ gõ không làm hồ sơ phai; `idle = 0` không ghi ra tệp.
- **"Giấc mơ" hợp nhất trong phiên (RSI-6 phần 1, M5 — đường chậm):** mỗi lần host xoá pending sau drain/persist (`style_clear_pending` — tray gom ≤ 1 lần/60 s; FFI `ime_style_profile_persist`), engine dựng lại `style_words` = `consolidate(base ⊕ phần vừa drain)` với `base` = hồ sơ đã hợp nhất lần trước (lúc nạp/`set_options` hoặc drain trước) — MỘT luật `textvn_core::post::style_consolidate::consolidate` mà `StyleProfileSettings::sanitize` cũng gọi (G22: gộp trùng, count desc, trần 200, tỉa count-1 còn 60 khi > 120, chia đôi khi chạm 256). Lý do: danh sách sống trong phiên (trần 500) bị xáo + chia đôi mỗi 64 lần thay (R2-146) nên mọi mục về count 1; bench gõ lại held-out cùng phiên VI 9,6% → **11,4%**, EN 9,3% → **17,1%** (= mức sau khởi động lại). Test `core/tests/rsi6_consolidate.rs` + parity `config/tests/rsi6_parity.rs` (hồ sơ engine sau drain == hồ sơ config lưu).

## 5. Gate + bench (G19c — KSR-oracle từ 0.2.96)

- **Gate unit:** `core/tests/dream_rsi_100.rs` — 12 test / 100 case sweep:
  - `d100_sweep_tab_accept_tich_luy` — 100 case accepts/keys/saved tích lũy
    không trôi + drain JSON khối `rsi` khớp snapshot;
  - 4 accept-path exact-formula tests (VN transform + cycle "ddk"→"đk",
    style-word Tab, Space-accept, EN "rele"→"release", next-phrase
    "cộng hòa "→"xã hội chủ nghĩa Việt Nam");
  - luật `keys_typed` (loại key-up/injected/modifier/chord/điều hướng);
  - saturating biên u64; engine mới = 0; G8 (Debug không lộ từ);
  - 100 phím tay không accept → rate 0 (metrics trung thực).
- **Bench (RSI-1, hấp thụ spike SPK-RSI):** `cargo run -p textvn-bench --release
  -- dream-rsi` — mô phỏng **người dùng oracle** (Trnka & McCoy 2008): tại MỌI
  phím đọc `peek_completion()`, chỉ nhận Tab khi `văn bản + chữ mờ` là tiền tố
  đúng của văn bản đích và hết ở ranh giới từ; chữ mờ hiện mà sai = +1 nhiễu.
  Corpus: bench 16 từ ×3 + tập đánh giá văn phòng tách riêng (RSI-2) `corpus/eval/
  vi_office.txt` 106 câu + `en_office.txt` 55 câu (giấy phép trong REUSE.toml +
  header SPDX; gate `cargo xtask eval-leak` bảo đảm không trùng ≥ 6 token với
  `data/*phrases*` — gen `vn_phrases`/`en_phrases` tự kiểm lại ngay khi sinh).
  **Deterministic** (không timing, JSON nguyên — 2 lần chạy cùng số,
  `dream_rsi_sim_deterministic`). Số sau RSI-2 (0.2.96 ghi 22% là thổi phồng —
  92% Tab chèn sai từ; corpus 0.2.96 40+15 câu nhỏ hơn nên KSR 8,6%):

  | Chỉ số | Giá trị (RSI-2) |
  |---|---|
  | KSR-oracle tổng | **7,3%** (687/9469 phím) |
  | KSR-oracle bench 16 từ ×3 | 5,7% (18/315) |
  | KSR-oracle VI văn phòng | **7,9%** (524/6598) |
  | KSR-oracle EN văn phòng | **5,7%** (145/2556) |
  | precision@ghost | 15,1% (xét được 18,7%) |
  | nhiễu (chữ mờ sai) | 30,8/100 phím (VI 31,2 · EN 30,2) |
  | chuỗi Tab nối tiếp (R2-173) | sâu nhất 2 (6 nhận nối tiếp) |
  | engine counters | accepts 395 · chars_saved 944 |

  Khối `"dream_rsi"` trong `perf/baseline-win.json` (re-record khi phát hành).
  Gate `check` (G19c) fail khi: KSR-oracle (tổng/VI/EN) **giảm**, **nhiễu tăng**
  ("luôn hiện chữ mờ sai" ⇒ đỏ), accepts giảm, bất biến chữ mờ≠Tab (R2-173)
  vi phạm, hay câu lệch đích. Đột biến được đo trong unit test
  `dream_rsi_gate_duot_bien_ghost_sai` — harness phải bắt cả hai tiêu chí.
  Baseline cũ thiếu khối → bỏ qua kèm ghi chú re-record.

### Bẫy đã ghi nhận (đừng lặp)

- **Câu eval không được chứa từ là tiền tố ĐÚNG của từ dài hơn trong dict**
  ("intern" → engine hiện ghost `al` hoàn tất "internal"; gõ dấu cách chèn
  "al" ⇒ câu lệch đích, gate G19c đỏ vĩnh viễn). RSI-2 đã đổi thành
  "accountant"; từ mới cho corpus phải thoả `diverged == 0`.
- **Path VN cần Telex-transform:** tiền tố ASCII thuần ("kha") không làm
  word active → `try_vn_complete` bỏ qua → Tab đi `try_english_complete`
  (không mở cycle). Muốn test cycle thật: dùng transform ("ddk" → "đk").
- **`peek_completion()` trả GHOST DELTA** (`insert[delete..]`) — không phải
  candidate đầy đủ; delta == chars_saved cho Tab-accept lowercase.
- **`restyle(Old)` dịch dấu về âm tiết cuối** nếu cluster cuối không có dấu
  ("hòaianh" → "hoaiành") — từ test đa âm tiết phải có dấu ở âm cuối hoặc
  đuôi ASCII thuần.
- **`ddd` → "dd"** (bấm lại `d` gỡ đ + literal) — không dùng làm prefix test.
- **Candidate dictionary thắng consider-shortest** ("kqu" → "kqueue" tech
  term) — sweep phải assert counters động theo ghost, không hardcode từ.

## 6. Audit view (G19d)

Mỗi vòng audit 3× phải có 1 view Dream RSI:
1. Mọi accept-point đều có hook? (grep `accepts` vs các `return Some(Outcome)` prediction)
2. `chars_saved` đúng nghĩa (không đếm space user, không âm)?
3. `keys_typed` không đếm phím engine inject?
4. Metrics không lộ nội dung (G8) — Debug/JSON chỉ counter?
5. KSR-oracle bench (G19c) không giảm + nhiễu không tăng so baseline?
