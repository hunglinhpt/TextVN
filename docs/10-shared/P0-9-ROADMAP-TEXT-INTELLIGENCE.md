# P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới

> claude-opus-7e41b2d9 · 2026-12-01 · yêu cầu chủ repo: "review lại các tính năng hiện tại, lên plan và solution chi tiết
> cải thiện hoặc thêm tính năng mới … hoàn thiện plan cũ xong thì làm thêm: bôi đen văn bản → menu chuột phải của hệ thống
> → gọi kiểm tra chính tả + ngữ pháp, sửa được TOÀN BỘ văn bản, tận dụng tối đa sức mạnh OS + framework nền tảng".
> Trạng thái: **kế hoạch** — thẻ thực thi ở §4 (nhận qua `cargo board`, G21). Mọi số liệu "hiện tại" lấy từ
> `perf/quality/0.2.102.json` và mã nguồn tại `d5935dba`.

## 0. Thứ tự (luật của tài liệu này)

1. **Xong plan cũ trước** (§1): phát hành v0.2.102 → SF-23b-2 → LOOP-5d → QA-PNB (theo lô, song song) → COMPAT-3 (vibe-e59,
   review chặt).
2. Sau đó mới tính năng mới theo §3, **SEL (văn bản bôi đen + menu chuột phải) là ưu tiên số 1** (chủ repo nêu đích danh).
3. **Đã chốt** (HY-PLAN-2026-12-01 → A, G28, phiếu 2/3): plan thực thi chi tiết cho 5 đề xuất
   (HY-P0-9, HY-GNOME-WL, HY-AUTOBASE, HY-KDE-WL, HY-B23) ở `docs/10-shared/P0-10-EXECUTION-PLAN-2026-12-01.md`.
3. Mọi thẻ: G22 (nghiệp vụ chỉ trong `core/`/`assist/`/`textvn-session`, adapter chỉ khai thác OS), G19 (Dream RSI không
   tụt), G8 (không log chữ gõ), QA-PNB (test dương/âm/biên trong cùng commit), G20 (phát hành đủ quy trình).

## 1. Review tính năng hiện tại — đo được gì, yếu ở đâu

| Mảng | Hiện có (0.2.102) | Số đo / bằng chứng | Điểm yếu cần xử lý |
|---|---|---|---|
| Gõ tiếng Việt (Telex/VNI/VIQR/Simple Telex, 3 bảng mã) | Một engine Rust, một đường `textvn-session` trên TSF/IMK/IBus/Fcitx5/Wayland; 0 cấp phát ở engine | 14,29 triệu dòng so khác biệt byte-identical (0.2.101); `ime_key` p50 ~0,6 µs (ARM64 Windows) | Lớp session còn cấp phát (LOOP-5d: 570 ⇒ 250 / 60 phím) |
| Dự đoán chữ mờ (P7) | trie + frecency + sub-word, học hồ sơ | **precision 17,6 %** (2241 gợi ý sai), KSR 7,3 % (VI 7,9 % · EN 5,7 %), 395 chấp nhận | 82 % chữ mờ hiện ra là SAI ⇒ nhiễu thị giác; KSR thấp so với tiềm năng |
| Trợ lý ngữ pháp/chính tả | Mode 1 (gợi ý), Mode 2 (tự sửa câu an toàn), Ctrl+Space, hoàn tác 5 s, OS spell (Windows `ISpellChecker`, macOS `NSSpellChecker`) | **recall 83,7 %**, FP 0 trên câu sạch | Chỉ theo CÂU đang gõ (≤ 256 ký tự); không sửa được đoạn/toàn văn bản đã có sẵn; Linux không có OS spell provider |
| Văn bản bôi đen | Windows: bôi đen bằng phím (Shift+mũi tên) 3..256 ký tự ⇒ popup "Sửa tất cả" (`selection_check.rs`); Ctrl+Shift+F9 chuyển mã vùng chọn (3 OS) | e2e `tools/win/e2e-assist-apps.ps1` | Không có trên macOS/Linux; không bôi bằng chuột; trần 256 ký tự; **không có mục menu chuột phải của hệ thống** |
| Đa nền tảng | Windows x64/ARM64/x86 (TSF), macOS universal (IMK), Linux IBus/Fcitx5/Wayland, 8 họ distro | CI gõ thật Windows/Linux; macOS XCTest | Windows ARM64 chưa gõ thật trên CI (E89); GNOME Shell/KDE chưa có e2e thật (COMPAT-3); chưa Authenticode/notarization (việc của chủ repo) |
| Chất lượng | 279 mã lỗi có bằng chứng (REG-1), preflight 33 bước | 2741 test workspace | Nhiều mã chỉ có test "đường đúng" ⇒ QA-PNB |

## 2. Cải tiến tính năng hiện có (sau plan cũ)

### PRED-1 · Chữ mờ chỉ hiện khi đủ tự tin (precision 17,6 % ⇒ ≥ 35 %, KSR không tụt) (DONE)
- **Vì sao:** chữ mờ sai là nhiễu (mắt phải bỏ qua 2241 lần trên corpus); IME tốt nhất hiện ÍT nhưng ĐÚNG.
- **Giải pháp đã cài (`core/src/post/predict.rs`, `restore_en.rs`, `xtask/src/gen_predict_confidence.rs`):** điểm tin cậy `[0..=1000]` trên 0 cấp phát heap (`ghost_confidence_score`: bậc tần suất OPUS/EN corpus + chênh lệch `winner_weight - second_weight` + độ dài tiền tố/phần nối + ngưỡng cụm từ + phạt từ chối RSI-5 `REJECTION_PENALTY_STEP=25`, chặn hậu tố 1 chữ ASCII vô nghĩa và cụm câu tĩnh dài) ⇒ ngưỡng sinh tự động `PREDICT_MIN_CONFIDENCE = 530` từ `cargo xtask gen-predict-confidence` trên `corpus/dev/*.txt` (không đụng `corpus/eval/`); `check-predict-confidence` trong preflight; giữ Tab chủ động R2-120/RSI-4.
- **Đo / gate (`dream-rsi`, `quality-score` G19c `MIN_GHOST_PRECISION_PCT = 35.0`):** `precision@ghost` **17,6 % ⇒ 36,7 %** (`452/1231`), nhiễu **2241 ⇒ 779 (-65 %)**, `saved_keys` **687 ⇒ 786** (VI **524 ⇒ 568**, EN **145 ⇒ 197**, bench **18 ⇒ 21**), `accepts` **395 ⇒ 403**, học cá nhân `learn_vi` **624→754 ⇒ 654→759**, `learn_en` **223→438 ⇒ 265→462**, `invariant_breaks = 0`, `diverged = 0`; QA-PNB trong `core/tests/pred_1_confidence.rs`.

### PRED-2 · Hoàn tất cụm từ + từ ghép theo hồ sơ (KSR 8,3 % ⇒ ≥ 10 %) (DONE)
- **Vì sao:** 71,8 % từ bỏ lỡ ở `miss-report` là âm tiết ngắn 3–4 ký tự chưa xét từ đứng trước, chữ mờ sau dấu cách bị chặn cứng hoặc học cụm cá nhân dừng ở 3 từ và không nối khi Tab accept.
- **Giải pháp đã cài (`core/src/post/predict.rs`, `core/src/lib.rs`, `xtask/src/gen_predict_confidence.rs`):**
  1. Tra O(1) `OnceLock` `context1_next_words()` / `context2_next_words()` + cụm cá nhân 2..=4 từ trong `complete_context_prefix_with_meta` kèm điểm tin cậy `GhostKind::ContextPrefix` (`0` cấp phát khi `can_shift_ghost` không chạm ngữ cảnh);
  2. Học 4-gram cá nhân `<= 32` ký tự (`style_note_bigram_with`) và học cụm nối từ trước với từ vừa nhận Tab/Space (`note_accepted`);
  3. Mở chuỗi Tab cá nhân `personal_count >= 1` sau khi nhận ứng viên (`Bước A` + `try_chain_after_accept`) và bỏ chặn cứng `PhraseAsk::Peek` tại ranh giới từ (`at_word_boundary` lọc qua `ghost_confidence_score`); tái sinh `PREDICT_MIN_CONFIDENCE = 530` (`LAMBDA=1/3`, `MIN_DEV_PRECISION_PCT = 41.5%`, dev `42.0%`).
- **Đo / gate (`dream-rsi`, `quality-score` G19c `MIN_KSR_PCT = 10.0` + `MIN_GHOST_PRECISION_PCT = 35.0`, `eval-leak = 0`):** KSR **8,3 % ⇒ 12,5 %** (`saved_keys` **786 ⇒ 1183**, VI **568 ⇒ 908**, EN **197 ⇒ 254**), `precision@ghost` **36,7 % ⇒ 40,1 %** (`596/1486`, xét được `44,1 %`), `accepts` **403 ⇒ 549**, học cá nhân `learn_vi` **759 ⇒ 1004**, `learn_en` **462 ⇒ 496**, `invariant_breaks = 0`, `diverged = 0`; QA-PNB trong `core/tests/pred_2_phrase_chain.rs`.

### ASSIST-1 · Trợ lý recall 83,7 % ⇒ 98,0 % (mục tiêu ≥ 90 %), FP vẫn 0 (DONE)
- Nhóm lỗi tiếng Việt phổ biến còn sót: s/x, ch/tr, d/gi/r, dấu hỏi/ngã, l/n, ngữ cảnh thanh — `assist/src/rules/vn_confusions.rs` xếp hạng n-gram theo ngưỡng `MIN_SCORE_MARGIN = 80` + xác minh `ctx.dict.contains` (fail-open). Recall `41/49 (83,7 %) -> 48/49 (98,0 %)`, `flagged_clean_hard = 0`, `flagged_clean_soft = 0` (`981` câu sạch).
- Linux & fallback 3 tầng (**SPELL-FB-1**, chỉ đạo chủ repo 2026-12-02): (1) provider OS gốc / runtime `dlopen("libenchant-2.so.2")`
  trên Linux không cần build-dep; (2) đọc sẵn từ điển `.bdic` của trình duyệt Chromium (Chrome/Edge/Brave/Chromium/Vivaldi/VS Code)
  và Hunspell `.dic`/`.aff` (Firefox/LibreOffice/`/usr/share/hunspell`/`~/Library/Spelling`) trên máy người dùng (0 đóng gói tài sản ngoài);
  (3) `SyllableTones::builtin()` + `BuiltInEnDict` (0% FP) — đồng thời sửa `WinSpell` khi thiếu `vi-VN` (`has_vi=false`) tự fallback sang tầng dưới thay vì im lặng.
- Gate: corpus lỗi có nhãn + corpus câu sạch (FP), mỗi lớp lỗi một bộ test dương/âm/biên.

### PERF-3 · Ngân sách độ trễ đầu-cuối mỗi OS
- Đo p50/p99 từ sự kiện phím OS ⇒ chữ hiện (TSF edit session, IMK `setMarkedText`, IBus `commit_text`) bằng trace có mốc
  thời gian (không nội dung — G8); ngân sách p99 ≤ 1 ms phần TextVN; gate trong bench theo target (PERF-1 đã có baseline).
- LOOP-5d (0 cấp phát session) là bước đầu.

## 3. Tính năng mới

### SEL · Kiểm tra + sửa chính tả/ngữ pháp TOÀN BỘ văn bản bôi đen — menu chuột phải của hệ thống (ưu tiên số 1)

**Mục tiêu người dùng:** bôi đen bất kỳ đoạn/toàn văn bản (chuột hoặc phím, không giới hạn 256 ký tự) trong bất kỳ ứng
dụng ⇒ chuột phải ⇒ "TextVN: Kiểm tra & sửa chính tả, ngữ pháp" (hoặc phím tắt) ⇒ xem danh sách thay đổi (giữ/bỏ từng mục)
⇒ "Áp dụng" thay đúng vùng chọn, **hoàn tác một bước** bằng Ctrl+Z/⌘Z của ứng dụng. Offline, không gửi chữ đi đâu (G8).

**SEL-1 · Lõi kiểm tra cả văn bản (Rust, một nguồn — G22) (L)**
- `assist::document`: tách đoạn/câu (dấu câu tiếng Việt, xuống dòng, danh sách, trích dẫn, URL/email/mã nguồn/số liệu được
  bỏ qua), chạy pipeline trợ lý hiện có cho từng câu (cùng luật Mode 1/2, OS spell provider), gộp thành danh sách `Edit {span
  byte+UTF-16, cũ, mới, loại, độ tin cậy, tự sửa an toàn?}` không chồng lấn, ổn định khi áp từng phần.
- API: `textvn_session::document_check(text, policy) -> DocumentReport` + C ABI `ime_document_check_v1` (Swift/C) — kết quả
  UTF-8 + bảng offset UTF-16 (IMK/TSF cần UTF-16).
- Ngân sách: 10 000 ký tự ≤ 50 ms trên x64 (bench + gate PERF), trần cứng 200 000 ký tự (quá ⇒ báo, không treo); chạy ngoài
  luồng UI.
- QA-PNB: dương (đoạn nhiều lỗi), âm (văn bản sạch ⇒ 0 sửa, mã nguồn/URL/số không bị đụng, tiếng Anh xen kẽ), biên (0/1 ký
  tự, đúng trần, emoji 4 byte, CRLF/LF, câu không dấu chấm cuối).

**SEL-2 · macOS — Services menu (chuột phải ▸ Services) (M)**
- Cơ chế OS: **NSServices** khai trong `Info.plist` của app thanh menu (`packaging/macos/Info-App.plist`): `NSMessage`
  `fixSpellingAndGrammar`, `NSSendTypes`/`NSReturnTypes` = `public.utf8-plain-text`, `NSMenuItem` "TextVN — Sửa chính tả &
  ngữ pháp", `NSKeyEquivalent` tuỳ chọn. Mọi ô văn bản Cocoa/WebKit có vùng chọn tự hiện mục này trong menu chuột phải
  (Services) và menu Ứng dụng ▸ Services; dịch vụ trả chữ đã sửa ⇒ **ứng dụng tự thay vùng chọn** (undo của app).
- Kèm cửa sổ xem trước (SwiftUI) liệt kê thay đổi; NSSpellChecker làm provider như hiện tại. `NSUpdateDynamicServices()` khi
  cài; bật mặc định trong System Settings ▸ Keyboard ▸ Shortcuts ▸ Services (hướng dẫn trong app nếu macOS tắt sẵn).
- Kiểm: XCTest gọi handler service với `NSPasteboard` giả (dương/âm/biên); CI macOS.

**SEL-3 · Windows — đường vùng chọn trong TSF + mục menu chuột phải của Explorer cho tệp (L)**
- Thực tế nền tảng: Windows **không có** điểm mở rộng menu chuột phải cho VÙNG CHỌN văn bản của mọi ứng dụng. Vì vậy:
  1. **Trong ứng dụng gõ (TSF)**: mở rộng `selection_check.rs` — bỏ trần 256 ký tự (dùng SEL-1), nhận cả vùng bôi bằng chuột khi
     người dùng bấm phím tắt **Ctrl+Shift+F7** (mặc định đổi được) hoặc mục "Kiểm tra vùng chọn" trên **menu chuột phải của
     icon TextVN ở khay / thanh ngôn ngữ (Language Bar `ITfLangBarItemButton::InitMenu`)**; đọc/thay qua `ITfRange` (app
     TSF-aware: Word, Notepad mới, Edge/Chrome) và đường CUAS hiện có (`cuas.rs`) cho ô EDIT/WinForms/Delphi. Thay vùng chọn
     bằng MỘT `SetText` ⇒ một bước Ctrl+Z.
  2. **App không cung cấp vùng chọn qua TSF**: đọc vùng chọn bằng **UI Automation `TextPattern`/`TextPattern2`** (trình duyệt,
     WPF, UWP) — chỉ đọc + xem trước; áp dụng khi app cho `ValuePattern`/TSF, còn không ⇒ nút "Chép bản đã sửa" (clipboard),
     không bơm phím giả (chính sách không hook/inject, Farch-3).
  3. **Menu chuột phải của Explorer** (Windows 11 menu mới, qua `IExplorerCommand` + sparse package/MSIX đã có
     `.msixbundle`): "TextVN: Kiểm tra chính tả & ngữ pháp" cho tệp `.txt`/`.md`/`.docx` ⇒ báo cáo + bản đã sửa (không ghi đè
     tệp gốc nếu người dùng không chọn).
- Kiểm: unit SEL-1 + e2e `tools/win/e2e-assist-apps.ps1` thêm ca bôi chuột + phím tắt (Notepad, WordPad, ô EDIT, trình duyệt
  qua UIA chỉ đọc); test đăng ký `IExplorerCommand` trong `test-installer.ps1`.

**SEL-4 · Linux — IBus/Fcitx5 vùng chọn + hành động trên vùng chọn của desktop (M)**
- Trong ứng dụng gõ: IBus/Fcitx5 có **surrounding text kèm anchor** (đã dùng cho Ctrl+Shift+F9 — `lc_selection_slice`) ⇒ cùng
  phím tắt Ctrl+Shift+F7 ⇒ SEL-1 ⇒ bảng xem trước (cửa sổ cài đặt GTK/Qt hiện có) ⇒ `delete_surrounding_text` + `commit_text`.
  Wayland (input-method-v2) dùng `surrounding_text` tương tự.
- Menu chuột phải: KDE — **Dolphin service menu** (`.desktop` trong `kio/servicemenus`) cho tệp văn bản + hành động
  Klipper cho vùng chọn (X11 PRIMARY); GNOME — Nautilus script/extension cho tệp. Vùng chọn trong mọi app GTK/Qt không có
  điểm mở rộng chuẩn ⇒ phím tắt là đường chính (ghi rõ trong tài liệu, không hứa điều OS không hỗ trợ).
- Kiểm: `test_compose.c`/`test_drive.c` (cắt vùng chọn + áp), e2e IBus/Fcitx5 bôi đen + phím tắt.

**SEL-5 · Xem trước + áp dụng an toàn (dùng chung nguyên lý UI — `docs/release/ui-spec.md`) (M — DONE)**
- Đã cài `DocumentPreview` + `apply_checked_with_mask` (`session/src/document.rs`) & C ABI `ime_document_report_apply_checked` + `IME_ERR_STALE_SELECTION` (`ffi/`): danh sách thay đổi, mặc định tick `auto_fixable`, toggle từng mục, "Áp dụng tất cả an toàn", kiểm tra D12 (`current_selection == original`).
- Chuỗi UI một nguồn trong `data/ui/strings.toml` (`cargo xtask gen-ui`) nối sang 3 OS; Dream RSI thêm bộ đếm `sel_fixes` (`config` + `schema` + `tray` + `macos-app` + `linux-settings`).

**SEL-6 · Nút tắt (shortcut button) cho SEL trên 3 OS (S–M, chủ repo 2026-12-01)**
- **Phím tắt cấu hình được** trong Cài đặt dùng chung (`config.v1` khoá `assist.selection_hotkey`, mặc định Ctrl+Shift+F7 /
  macOS ⌃⌥⌘F7 gợi ý; kiểm trùng phím tắt hệ thống + các phím tắt TextVN khác bằng bảng xung đột một nguồn).
- **Nút bấm**: (1) menu khay/thanh menu: "Kiểm tra & sửa vùng chọn" (Windows tray + Language Bar, macOS menu bar app,
  Linux indicator/tray); (2) **nút nổi cạnh vùng chọn** ("✓ TextVN", chỉ hiện khi vùng chọn có chữ và Trợ lý bật, tự ẩn
  khi gõ/cuộn): Windows dùng overlay neo vùng chọn đã có (`overlay.rs` + `selection_check.rs`, nay nhận cả bôi chuột khi app
  báo selection qua TSF), macOS neo theo `firstRect` của IMK, Linux chỉ khi client có surrounding text (không đoán vị trí);
  (3) macOS: phím tắt của mục Services (`NSKeyEquivalent`).
- Nghiệm thu: tắt được nút nổi trong Cài đặt; test xung đột phím tắt (dương/âm/biên); e2e bấm nút trên Windows; không bao
  giờ hiện ở ô mật khẩu/terminal (S3).

### EMOJI · Emoji thông minh ngay khi gõ — không cần mở bảng (chủ repo 2026-12-01)

**Hiện có:** ~280 emoji (`core/src/post/emoji_catalog.rs`), `:shortcode:` chỉ bung khi gõ ĐỦ và khớp CHÍNH XÁC (có rào URL /
giờ `12:30:00` / `std::fmt`), bảng chọn Ctrl+Alt+E (máy trạng thái chung `textvn_session::emoji`). **Thiếu:** gợi ý dần khi
đang gõ sau `:`, biểu tượng ASCII (`:D`, `:)`, `<3`, `:P`, `^^`), danh mục đầy đủ Unicode, xếp hạng theo ngữ cảnh.

**EMOJI-1 · Gợi ý emoji tức thì sau `:` (L)**
- Gõ `:` + ≥ 1 chữ (`:cu`, `:cuoi`, `:smi`, `:tim`) ⇒ **danh sách ứng viên NATIVE của OS** hiện ngay, cập nhật theo từng phím:
  Windows — overlay ứng viên TSF đã có (cùng nguyên lý bảng Trợ lý), macOS — `IMKCandidates`, IBus — lookup table, Fcitx5 —
  candidate list, Wayland — popup surface của input-method-v2. Chọn bằng ↑/↓ + Enter/Tab, phím số 1..9, Esc huỷ (giữ nguyên
  chữ đã gõ). Tìm song ngữ không dấu, tiền tố + mờ (fuzzy) có xếp hạng MRU.
- Nghiệp vụ một nguồn trong `textvn-session` (trạng thái "đang gợi ý emoji", lệnh mới `EmojiCandidates`/`Commit`), adapter
  chỉ vẽ (G22). Rào giữ nguyên + mở rộng: URL, giờ, đường dẫn, mã nguồn (`::`), terminal, ô mật khẩu ⇒ KHÔNG hiện.
- QA-PNB: dương (`:cuoi` ⇒ 😂 😄 …), âm (`12:30`, `http://`, `std::`, `a:b` giữa từ, ô mật khẩu, tắt tính năng), biên (đúng 1
  ký tự sau `:`, 32 ký tự, Backspace về `:` ⇒ ẩn, chọn ở trang cuối).

**EMOJI-2 · Biểu tượng ASCII ⇒ gợi ý emoji (`:D` ⇒ 😄 😁 😆 …) (M)**
- Bảng biểu tượng một nguồn trong dữ liệu sinh (`data/emoji/emoticons.tsv` ⇒ `cargo xtask gen-emoji`): `:)` `:D` `:(` `;)`
  `:P` `:O` `<3` `</3` `:'(` `^^` `-_-` `xD` `B)` `:*`… mỗi mục ra 3–8 emoji xếp theo MRU.
- Mặc định **gợi ý, không tự thay** (không làm hỏng mặt cười ASCII người dùng muốn giữ, code, markdown): sau khi gõ xong biểu
  tượng ở ranh giới từ ⇒ danh sách ứng viên native; Space/gõ tiếp ⇒ giữ ASCII; Tab/Enter/số ⇒ thay. Tuỳ chọn "tự thay bằng
  emoji đầu tiên" trong Cài đặt.
- Rào: không kích hoạt trong URL/đường dẫn/mã nguồn/terminal/ô mật khẩu, không ở giữa từ (`a:Dz`), không khi Math bật cho
  ký hiệu đó.

**EMOJI-3 · Danh mục đầy đủ + từ khoá tiếng Việt (M)**
- Sinh từ dữ liệu Unicode CLDR (annotations `vi` + `en`) bằng `cargo xtask gen-emoji` ⇒ đủ emoji chuẩn (Unicode 15.x), màu da,
  từ khoá tiếng Việt không dấu; vẫn tĩnh, zero-dep, không I/O lúc chạy; ngân sách: tìm ≤ 50 µs/phím, kích thước nhị phân
  tăng ≤ 300 KB (gate `sizes`).
- Hiển thị theo năng lực font OS (emoji mới chưa có font ⇒ ẩn khỏi gợi ý, không hiện ô vuông).

**EMOJI-4 · Xếp hạng thông minh (M)**
- MRU + tần suất theo hồ sơ (đã có `EmojiMru`), cộng ngữ cảnh câu (từ trước `:` — "chúc mừng :" ⇒ 🎉 🥳), học không lưu nội
  dung câu (chỉ cặp từ-khoá ⇒ emoji trong hồ sơ, G8); Dream RSI đếm `accepts` + `chars_saved` cho emoji chọn từ gợi ý (G19).

**EMOJI-5 · Gợi ý emoji "hiển thị thêm" khi gõ cụm từ khớp từ khoá emoji (M, chủ repo 2026-12-01; EMOJI-5b fix review CHAN-1/3)**
- Khi từ đang gõ (độ dài ≥ 2, fold không dấu) là **prefix của một từ khoá emoji** (`CATALOG.hay`), engine cung cấp
  **hint riêng** qua `Engine::emoji_ghost_hint()` (vd `cuoi` ⇒ 🥰, `fire` ⇒ 🔥) — adapter hiển thị glyph này THÊM bên cạnh
  chữ mờ chính. `peek_completion` KHÔNG đổi (R2-173 an toàn), Tab không bị emoji chiếm chỗ; đường chọn bằng Tab sẽ
  đến từ EMOJI-1 (candidate native sau `:`), không đè ghost ở đây.
- CHAN-1: khớp CẢ chữ raw lẫn chữ hiển thị đã fold (gõ Telex `cuowif` → display `cười` → fold `cuoi` vẫn khớp).
- CHAN-3: zero heap allocation trên đường gõ (`emoji_ghost_for_chars(&[char])`, fold vào buffer stack, p2 index key `[char; 2]`).
- Rào: không ở math span, ô mật khẩu (secure), terminal, passthrough, đang duyệt vòng dự đoán (`last_predict`),
  khi từ là phần URL/đường dẫn/mã (có `:`, bắt đầu `http`).
- QA-PNB: dương (`cuoi`⇒🥰, `fire`⇒🔥, `ok`⇒👌, Telex `cuowif`⇒🥰), âm (1 ký tự, từ không khớp, secure, math, URL,
  terminal), biên (đúng 2 ký tự; exact word trước, shortcode prefix trước, rồi entry đầu CATALOG — deterministic);
  kiểm tra `peek_completion` không đổi khi có hint.

### Ý tưởng tiếp theo (cần chủ repo duyệt trước khi lập thẻ)
- **Gợi ý viết lại câu cục bộ** (văn phong trang trọng/thân mật) — chỉ khi chạy được offline trong ngân sách bộ nhớ.
- **Gõ tắt thông minh theo ngữ cảnh ứng dụng** (per-app macro sets).
- **Đồng bộ hồ sơ học giữa máy** qua tệp xuất/nhập mã hoá (không dịch vụ đám mây).

## 4. Thẻ thực thi (nhận qua `cargo board claim`, báo cáo G25)

| Thẻ | Cỡ | Phụ thuộc | Nghiệm thu |
|---|---|---|---|
| SF-23b-2 | M | v0.2.102 | phần thuần mã cũ TSF gỡ; mã REG-1 trỏ sang test session tương đương |
| LOOP-5d | M | — | 0 cấp phát `textvn-session` trên đường phím (gate đếm cấp phát) |
| QA-PNB lô 1..N | L | — | mỗi lô 20–30 mã có test dương/âm/biên; `docs/specs/test-matrix-pnb.md` |
| PRED-1 | M | RSI-7 | DONE: precision 36,7 % (`≥ 35 %`), KSR 8,3 % (`786` phím), gate trong `quality-score` |
| PRED-2 | M | PRED-1 | DONE: KSR 12,5 % (`1183` phím, `≥ 10 %`), precision 40,1 %, gate `MIN_KSR_PCT` trong `quality-score` |
| ASSIST-1 | L | — | DONE: recall 98,0 % (48/49), FP 0/981 (`vn_confusions.rs` + `assist_1_confusions.rs`) |
| SPELL-FB-1 | M | — | Fallback chính tả 3 tầng 3 OS (OS/dlopen-enchant → trình duyệt `.bdic`/Hunspell `.dic` → `SyllableTones` + `BuiltInEnDict` 0% FP); sửa `WinSpell(has_vi=false)` |
| PERF-3 | M | LOOP-5d | p99 ≤ 1 ms phần TextVN, gate theo target |
| SEL-1 | L | QA-PNB lô 0 | `document_check` + C ABI, bench 10 000 ký tự ≤ 50 ms |
| SEL-2 | M | SEL-1 | Services menu macOS, XCTest + CI |
| SEL-3 | L | SEL-1 | Windows phím tắt + Language Bar menu + UIA đọc + Explorer `IExplorerCommand`, e2e |
| SEL-4 | M | SEL-1 | Linux IBus/Fcitx5 phím tắt + KDE/GNOME menu tệp, e2e |
| SEL-5 | M | SEL-2/3/4 | DONE: `DocumentPreview` D12 + `ime_document_report_apply_checked` + 7 chuỗi `gen-ui` + Dream RSI `sel_fixes` 3 OS |
| SEL-6 | S–M | SEL-1 | phím tắt cấu hình được + mục khay/menu + nút nổi cạnh vùng chọn (tắt được), không hiện ở ô mật khẩu/terminal |
| EMOJI-1 | L | QA-PNB lô 0 | gợi ý tức thì sau `:` qua danh sách ứng viên native 3 OS; rào URL/giờ/mã/terminal/mật khẩu |
| EMOJI-2 | M | EMOJI-1 | `:D` `:)` `<3`… ⇒ danh sách gợi ý (mặc định không tự thay) |
| EMOJI-3 | M | — | danh mục Unicode đầy đủ + từ khoá VI sinh từ CLDR; tìm ≤ 50 µs/phím; +≤ 300 KB |
| EMOJI-4 | M | EMOJI-1 | xếp hạng MRU + ngữ cảnh câu; Dream RSI đếm chấp nhận emoji |
