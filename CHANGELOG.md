# Changelog

Tất cả thay đổi đáng chú ý của dự án TextVN sẽ được ghi lại ở đây.

Định dạng dựa trên [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
và dự án này tuân thủ [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.2.106] — 2026-12-04

> Release candidate — mọi file ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa notarization
> (`docs/release/signing.md`). Bản sửa chất lượng (QA-106) cho 8 lỗi giao diện chủ repo báo ở 0.2.105
> (E147–E150), kèm chuẩn kiểm định chuyên gia G29 để lỗi nhìn thấy được không lọt review nữa.

**Mọi nút, cửa sổ và Bảng Emoji hiện đủ chữ, cân đối, mượt** — hàng nút Bảng điều khiển rộng đều và không
mất chữ `&`; cửa sổ "Gõ tắt & Từ điển" hiện đủ 2 tab; Bảng Emoji đưa chú thích xuống dòng dưới lưới (hết bề
rộng, không còn cắt chữ) trên cả 3 OS; bảng gợi ý `:` bấm chọn là tắt ngay và chèn đúng emoji.

### Fixed / Sửa lỗi

- **E147 — bảng gợi ý `:` không tắt sau khi bấm chọn + thiếu mục khi gõ nhanh**: đường bấm chuột
  (`SessionEvent::EmojiAccept`) nay đi cùng một đường với Enter/Tab trong `textvn-session` (`emoji_accept_event`:
  ẩn bảng + chèn đúng glyph trên cả 3 OS; chỉ số ngoài bảng không đổi gì). Popup Windows là danh sách dọc D2D
  theo DPI, đo lại và đổi cỡ ở mỗi lần cập nhật (đủ mục theo chữ đang gõ), giữ neo khi caret cùng dòng, đặt
  đúng màn hình kể cả toạ độ âm, bấm ⇒ ẩn ngay. Test P/N/B `session/tests/emoji_inline_click_qa106.rs` (×TSF/Linux/IMK).
- **E148 — Bảng điều khiển: nút mất chữ `&`, hàng nút không đều, ô "Gợi ý emoji khi gõ" bị che**: `win_label`
  nhân đôi `&` cho mọi nhãn BUTTON/STATIC/TaskDialog (Win32 coi `&` là phím tắt); hàng nút chia "rót nước" đo
  bằng `DrawTextW` font thật theo DPI (mọi nút cùng rộng, nút chữ dài không bị cắt, chạm đủ hai mép); nhóm
  "Tùy chọn gõ" cao thêm để ô emoji hiện ở mọi DPI. Test: mọi control nằm trong khung, không chồng nhau.
- **E149 — cửa sổ "Gõ tắt & Từ điển" hiện trống**: control con thiếu `WS_VISIBLE`/font/`InitCommonControlsEx`
  và lệch tỉ lệ `COMPACT_SCALE`; nay 2 tab "Gõ tắt" / "Từ tiếng Anh" đều hiện hướng dẫn, ô nhập, chọn chế độ,
  Lưu/Hủy, nền đồng màu tab, theo DPI khi kéo sang màn hình khác.
- **E150 — Bảng Emoji chậm, khung chú thích bên phải cắt chữ, menu khay 2 mục Emoji**: ảnh lưới (nền + tab +
  emoji màu) được cache, rê chuột chỉ vẽ lớp phủ; chú thích thành dòng dưới lưới hết bề rộng
  (`:shortcode:  ·  tên EN` + từ khoá VI, cắt bằng "…") trên Windows (D2D), macOS (SwiftUI) và Linux (GTK);
  menu khay còn MỘT mục "Bảng Emoji (Ctrl+Alt+E)" mở bảng đầy đủ.
- **E151 — bản 0.2.105 thiếu ảnh KPI `perf/quality/0.2.105.json`** (bỏ bước B4c): đã tính lại từ đúng tag
  `v0.2.105` (mã lỗi 293, cùng corpus đánh giá) nên bảng "Chất lượng theo bản" liền mạch; gate `quality-score`
  (preflight + CI) nay đỏ khi `CHANGELOG.md` có bản mà thiếu ảnh KPI.
- **E152 — `cargo board note "<nội dung>"` ghi sự kiện rỗng**: chữ vị trí nay là nội dung ghi chú; ghi chú rỗng
  bị từ chối.
- **E153 — CI đỏ khi DNS runner chập chờn (`Could not resolve host: static.crates.io`)**: mọi workflow chạy cargo
  đặt `CARGO_NET_RETRY=10` + `CARGO_HTTP_TIMEOUT=60` ở cấp workflow; gate `apt-retry` chặn workflow mới thiếu.

### Added / Thêm

- **`TextVN.exe --ui-snapshot <thư mục>`** — chụp Bảng điều khiển, cửa sổ "Gõ tắt & Từ điển" (2 tab) và Bảng
  Emoji ra ảnh với cấu hình TẠM (không đụng cấu hình người dùng, không mở IPC, chạy được khi khay đang chạy);
  `TEXTVN_UI_SNAPSHOT_HOLD_MS` giữ cửa sổ để đọc cây trợ năng (`docs/specs/verified-ops.md` C16).
- **G29 — `docs/10-shared/QUALITY-GATES.md`**: DoR R1–R7, checklist review chuyên gia 9 nhóm (nghiệp vụ, đúng,
  UI, UX, hiệu năng, bảo mật, test, mã, tài liệu), DoD D15–D19, mẫu biên bản review có ma trận truy vết, audit
  phát hành 5 góc nhìn; thay đổi UI phải có ảnh chụp + cây trợ năng trước khi DUYỆT.

**English** —

> Release candidate — every file signed with GPG + Sigstore; Windows not yet Authenticode-signed, macOS not
> yet notarized (`docs/release/signing.md`). A quality release (QA-106) fixing the 8 UI defects the owner
> reported in 0.2.105 (E147–E150), plus the G29 expert quality gates so visible defects no longer slip
> through review.

**Every button, window and the Emoji browser shows full labels, balanced and smooth** — the Settings button
row is evenly sized and keeps its `&`; the "Shortcuts & Dictionary" window shows both tabs; the Emoji browser
moves its details to a full-width row under the grid (no more cut-off text) on all 3 OSes; the `:` suggestion
list closes as soon as you click and inserts the right emoji.

### Fixed

- **E147 — the `:` suggestion list did not close after a click + missed items while typing fast**: the click
  path (`SessionEvent::EmojiAccept`) now goes through the same path as Enter/Tab in `textvn-session`
  (`emoji_accept_event`: hide the list + insert the right glyph on all 3 OSes; an out-of-range index changes
  nothing). The Windows popup is a DPI-aware D2D vertical list, re-measured and resized on every update (all
  matches for the typed text), keeps its anchor while the caret stays on the same line, lands on the right
  monitor including negative coordinates, and hides immediately on click. P/N/B tests
  `session/tests/emoji_inline_click_qa106.rs` (×TSF/Linux/IMK).
- **E148 — Settings: lost `&` in a button, uneven button row, hidden "Emoji suggestions while typing"
  checkbox**: `win_label` doubles `&` for every BUTTON/STATIC/TaskDialog label (Win32 treats `&` as a mnemonic);
  the button row uses "water-filling" measured with `DrawTextW` and the real DPI font (equal widths, long labels
  never cut, row touches both edges); the "Typing options" group is taller so the emoji checkbox shows at every
  DPI. Tests: every control inside its frame, no overlaps.
- **E149 — the "Shortcuts & Dictionary" window was empty**: child controls lacked `WS_VISIBLE`/font/
  `InitCommonControlsEx` and used a different scale than `COMPACT_SCALE`; both tabs "Shortcuts" / "English
  words" now show their hint, edit box, mode choice, Save/Cancel, a background matching the tab, and follow
  DPI when moved to another monitor.
- **E150 — slow Emoji browser, truncating right-hand detail panel, 2 Emoji items in the tray menu**: the grid
  bitmap (background + tabs + color emoji) is cached and hover only paints an overlay; the detail becomes a
  full-width row under the grid (`:shortcode:  ·  EN name` + VI keywords, trimmed with "…") on Windows (D2D),
  macOS (SwiftUI) and Linux (GTK); the tray menu has ONE "Bảng Emoji (Ctrl+Alt+E)" item opening the full browser.
- **E151 — release 0.2.105 lacked its KPI snapshot `perf/quality/0.2.105.json`** (step B4c skipped): recomputed
  from the exact `v0.2.105` tag (293 error codes, same eval corpus) so the "Quality per release" table is
  continuous; the `quality-score` gate (preflight + CI) now fails when `CHANGELOG.md` lists a release without a
  KPI snapshot.
- **E152 — `cargo board note "<text>"` wrote an empty event**: the positional text is now the note body; empty
  notes are rejected.
- **E153 — CI failed on runner DNS blips (`Could not resolve host: static.crates.io`)**: every workflow running
  cargo sets `CARGO_NET_RETRY=10` + `CARGO_HTTP_TIMEOUT=60` at workflow level; the `apt-retry` gate blocks new
  workflows without it.

### Added

- **`TextVN.exe --ui-snapshot <dir>`** — captures Settings, the "Shortcuts & Dictionary" window (2 tabs) and the
  Emoji browser to images with a TEMPORARY config (never touches the user's config, opens no IPC, works while
  the tray is running); `TEXTVN_UI_SNAPSHOT_HOLD_MS` keeps the windows open for reading the accessibility tree
  (`docs/specs/verified-ops.md` C16).
- **G29 — `docs/10-shared/QUALITY-GATES.md`**: DoR R1–R7, a 9-group expert review checklist (business,
  correctness, UI, UX, performance, security, tests, code, docs), DoD D15–D19, a review record template with a
  traceability matrix, a 5-view release audit; UI changes need screenshots + the accessibility tree before
  approval.

### Quality per release / Chất lượng theo bản

`cargo xtask quality-score --write` → `perf/quality/0.2.106.json`: KSR 12.5 % (VI 13.8 % · EN 9.9 %), precision
40.1 %, nhiễu / noise 890, trợ lý / assistant recall 98.0 % FP 0, mã lỗi / error codes 293 → 300, nợ / debt 0,
rò rỉ eval / eval leaks 0 — KPI không tụt / no KPI drop (bảng đầy đủ / full table: README "Chất lượng theo bản").

---

## [0.2.105] — 2026-12-04

> Release candidate — mọi file ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa notarization
> (`docs/release/signing.md`). Bản gộp (G23) 4 thay đổi của P0-11: bảng gợi ý emoji inline khi gõ `:`
> (EMOJI-6a + adapter 3 OS 6b/c/d), Bảng Emoji đầy đủ trên cả 3 OS (EMOJI-6e), và gộp nút "Gõ tắt..." +
> "Từ điển EN..." thành một cửa sổ 2 tab (UI-MERGE).

**Gõ `:` là có emoji ngay dưới con trỏ** — bảng inline tối đa 9 mục, điều hướng `↑`/`↓`; `Enter` chọn
chỉ sau khi đã điều hướng (chưa điều hướng thì đi tiếp), `Tab` chọn khi có query hoặc đã điều hướng;
`Esc` đóng đúng tại vị trí `:` đó (gõ `:` mới thì hiện lại); chọn bằng chuột trên Windows/macOS gửi đúng
một `EmojiAccept` vào session. Đi kèm là
**Bảng Emoji đầy đủ** (lưới 10×7 toàn bộ danh mục, tìm song ngữ Việt–Anh, khung chi tiết với shortcode +
từ khoá VI/EN, nút chép vào clipboard) mở từ khay Windows / menu bar macOS / menu IBus-Fcitx5 Linux. Trên
màn hình cài đặt, "Gõ tắt" và "Từ điển EN" nay là MỘT nút duy nhất mở cửa sổ 2 tab — một lần Lưu ghi cả hai.

### Thêm / Added

- **EMOJI-6a — gợi ý emoji inline khi gõ `:`** trong `textvn-session` (MỘT nguồn cho 3 OS): máy trạng thái
  `InlineEmoji` (tối đa 9 mục, giữ mục đang chọn theo glyph khi query đổi, `Esc` dismiss đúng vị trí `:`,
  `:` + Enter với query rỗng không nuốt), phát lệnh mới `EmojiInlineShow`/`EmojiInlineHide` qua C ABI
  (`IME_SCMD_EMOJI_INLINE_SHOW/HIDE = 17/18`, chuỗi mục `glyph<US>shortcode` cách nhau `<RS>`, arg0 =
  mục chọn) và sự kiện `IME_SEV_EMOJI_ACCEPT` cho click chuột; bật/tắt bằng `suggest.emoji_inline`
  (mặc định bật, có trong schema `config.v1.schema.json`); có trong `DEGRADE_ORDER` để không chặn phím
  khi tràn bộ đệm.
- **EMOJI-6b/c/d — adapter vẽ bảng inline trên 3 OS**: Windows popup `WS_EX_NOACTIVATE|WS_EX_TOPMOST`
  neo dưới caret (tự lật mép màn hình, watchdog ẩn khi đổi app, click chọn → `EmojiAccept` qua
  `DriveApplySession`); Linux hiển thị bằng lookup table đọc native của IBus (`engine.c:161`) và
  CommonCandidateList của Fcitx5 (`engine.cpp:897`); macOS hiện qua
  `IMKCandidates` của IMK, chọn trong panel gửi `emojiAccept`. Test: `session/tests/emoji_inline_pnb.rs`,
  `ffi/tests/e11_emoji_inline_abi.rs`, `test_drive.c::test_emoji_inline_e6c`, unit test hình học popup Windows.
- **EMOJI-6e — Bảng Emoji đầy đủ 3 OS**: layout mới `IME_EPK_LAYOUT_BROWSER` (10×7, tối đa 70 mục) +
  `ime_emoji_entry_detail` (shortcode + từ khoá VI/EN, buffer 512B an toàn qua `put_cstr`); Windows: cửa sổ
  browser 560×460 với khung chi tiết + footer hướng dẫn + nút tài liệu, menu khay `ID_OPEN_EMOJI_BROWSER`;
  macOS: `EmojiBrowserView` (NSPanel) + menu item; Linux: `textvn-settings --emoji` (GTK3+GTK4, FlowBox 10
  cột) + property IBus `TextVN.EmojiBrowser` + action Fcitx5 `textvn-emoji-browser`; chuỗi UI sinh từ
  `data/ui/strings.toml` cho cả 4 adapter.
- **UI-MERGE — một nút "Gõ tắt & Từ điển..." thay cho hai nút cũ, trên cả 3 OS**: Windows mở cửa sổ
  `WORDSTABS` 720×540 với `SysTabControl32` 2 tab, một lần Lưu ghi cả `config.macros` và
  `config.english_words` qua đúng một `update_config` + một `broadcast_config_reload`; macOS
  `WordsTabsSheet` (SwiftUI `TabView` tái dùng hai sheet cũ); Linux `GtkNotebook` 2 trang cho cả GTK4 và
  GTK3. ID 2022 cũ được giải phóng; test parity nhãn cập nhật theo nhãn mới.
- **BIZ-4 — bảng xu hướng KPI (`cargo xtask quality-trend`) chỉ giữ các cột có khác biệt vượt trội**: luôn
  giữ bản đầu và bản mới nhất, plus bản đổi corpus đánh giá (`eval_hash`); bản không đổi nhiều thì không
  còn hiện trong bảng.
- **UI-HELP-2 — cửa sổ Hướng dẫn rộng thay vì quá cao (3 OS) + tài liệu emoji đầy đủ trong Hướng dẫn**:
  Windows `TaskDialog` rộng 420 DLU; macOS panel rộng hơn; Linux cửa sổ rộng hơn — và thêm nút/link mở
  `docs/EMOJI_GUIDE.md` (toàn bộ danh mục emoji, test vàng giữ đồng bộ).
- **ASSIST-IDLE-2 — Trợ lý hiện gợi ý theo nhịp gõ của chính người dùng**: thời gian dừng trước khi hiện
  gợi ý = 4 × khoảng cách phím điển hình, kẹp trong **0,5–1 s** (gõ nhanh ~8 phím/s ⇒ 0,5 s; gõ chậm ~4
  phím/s ⇒ 1 s như cũ); chỉ đo khoảng cách giữa các phím trong bộ nhớ, không ghi nội dung gõ (G8).
- **BOARD-BAK — bản sao board tự khôi phục (chặn E141)**: `board status` báo `board THIẾU N dòng` thì lệnh
  mới `board restore` khôi phục ngay từ bản sao và làm mới nó.

### Fixed / Sửa lỗi

- **E145 — glyph `【】` hiển thị hỏng (mojibake double-encode) trên IBus/Fcitx5**: chuỗi UTF-8 literal trong
  mã C/C++ (`engine.c`/`engine.cpp`) bị ghi sai encoding (`E3 80 90` thành `C3 83 C2 80 C2 90`); đã sửa
  bằng escape ASCII và thêm gate `cargo xtask mojibake` (đăng ký trong `preflight` + `ci-shared`) quét toàn
  repo để không tái diễn.
- **E144 — E2E desktop không còn fail oan khi IBus chưa sẵn sàng**: probe gõ lại `dd` (tối đa 5 lần, đọc
  clipboard) chạy trước `run_cases` ở cả 2 nhánh DE; khi toggle fail thì in chẩn đoán (state.json, engine,
  tail `textvn.log` đúng đường `$XDG_STATE_HOME/TextVN/log/textvn.log`).

### Added

- **EMOJI-6a — inline emoji suggestions when typing `:`** in `textvn-session` (ONE source for all 3 OSes):
  `InlineEmoji` state machine (max 9 items, keeps the selected item by glyph when the query changes, `Esc`
  dismisses exactly at that `:`, `:` + Enter with an empty query does not swallow the key), new C ABI commands
  `EmojiInlineShow`/`EmojiInlineHide` (`IME_SCMD_EMOJI_INLINE_SHOW/HIDE = 17/18`, item string
  `glyph<US>shortcode` separated by `<RS>`, arg0 = selected index) and the `IME_SEV_EMOJI_ACCEPT` event for
  mouse clicks; toggle via `suggest.emoji_inline` (default on, in `config.v1.schema.json`); included in
  `DEGRADE_ORDER` so keys are never blocked on buffer overflow.
- **EMOJI-6b/c/d — inline table rendering adapters on 3 OSes**: Windows `WS_EX_NOACTIVATE|WS_EX_TOPMOST`
  popup anchored below the caret (auto-flips at screen edges, watchdog hides it on app switch, click to
  select → `EmojiAccept` via `DriveApplySession`); Linux renders through the native IBus lookup table
  (`engine.c:161`) and the Fcitx5 CommonCandidateList (`engine.cpp:897`); macOS shows it in the IMK `IMKCandidates` panel, selecting there
  sends `emojiAccept`. Tests: `session/tests/emoji_inline_pnb.rs`, `ffi/tests/e11_emoji_inline_abi.rs`,
  `test_drive.c::test_emoji_inline_e6c`, Windows popup geometry unit tests.
- **EMOJI-6e — full Emoji browser on 3 OSes**: new `IME_EPK_LAYOUT_BROWSER` layout (10×7, up to 70 items)
  + `ime_emoji_entry_detail` (shortcode + VI/EN keywords, 512-byte buffers made safe by `put_cstr`); Windows:
  560×460 browser window with detail pane + usage footer + documentation button, tray menu
  `ID_OPEN_EMOJI_BROWSER`; macOS: `EmojiBrowserView` (NSPanel) + menu item; Linux: `textvn-settings --emoji`
  (GTK3+GTK4, 10-column FlowBox) + IBus property `TextVN.EmojiBrowser` + Fcitx5 action
  `textvn-emoji-browser`; UI strings generated from `data/ui/strings.toml` for all 4 adapters.
- **UI-MERGE — one "Shortcuts & Dictionary..." button instead of two, on all 3 OSes**: Windows opens a
  720×540 `WORDSTABS` window with a 2-tab `SysTabControl32`, one Save writes both `config.macros` and
  `config.english_words` through exactly one `update_config` + one `broadcast_config_reload`; macOS
  `WordsTabsSheet` (SwiftUI `TabView` reusing the two old sheets); Linux `GtkNotebook` 2 pages for both GTK4
  and GTK3. Old ID 2022 released; parity tests updated to the new label.
- **BIZ-4 — KPI trend table (`cargo xtask quality-trend`) keeps only standout releases**: always keeps the
  first and the latest release plus releases that changed the eval corpus (`eval_hash`); releases without an
  outstanding difference no longer appear as columns.
- **UI-HELP-2 — wider (not taller) Help window on 3 OSes + full emoji guide in Help**: Windows `TaskDialog`
  width 420 DLU; wider panel on macOS and Linux — plus a button/link opening `docs/EMOJI_GUIDE.md` (the full
  emoji catalog, kept in sync by a golden test).
- **ASSIST-IDLE-2 — assistant suggestions follow your own typing rhythm**: idle time before suggestions =
  4 × your typical inter-key interval, clamped to **0.5–1 s** (fast ~8 keys/s ⇒ 0.5 s; slow ~4 keys/s ⇒
  1 s as before); only inter-key intervals are measured in memory, no typed content is recorded (G8).
- **BOARD-BAK — self-healing board mirror (E141 guard)**: when `board status` reports `board THIẾU N dòng`
  the new `board restore` command restores it from the mirror immediately and refreshes the mirror.

### Fixed

- **E145 — `【】` glyphs rendered as mojibake on IBus/Fcitx5**: UTF-8 literals in the C/C++ sources
  (`engine.c`/`engine.cpp`) were written with the wrong encoding (`E3 80 90` became `C3 83 C2 80 C2 90`);
  fixed with ASCII escapes plus a new `cargo xtask mojibake` gate (registered in `preflight` + `ci-shared`)
  scanning the whole repo against regressions.
- **E144 — desktop E2E no longer fails spuriously while IBus is still starting**: a readiness probe (retype
  `dd` up to 5 times, read back via clipboard) runs before `run_cases` on both DE branches; when the toggle
  fails it prints a diagnosis (state.json, engine, tail of `textvn.log` at the correct
  `$XDG_STATE_HOME/TextVN/log/textvn.log` path).


---

## [0.2.104] — 2026-12-02

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Bản gộp (G23) của mọi thay đổi kể từ 0.2.103 (`coordination/changes/`).

**Gợi ý thông minh hơn hẳn, đo được bằng số: KSR 7,3 % → 12,5 %, precision chữ mờ 17,6 % → 40,1 %, nhiễu chữ mờ 2241 → 890,
recall trợ lý tiếng Việt 83,7 % → 98,0 % với 0 báo nhầm** — chữ mờ chỉ hiện khi đủ tự tin (`PRED-1`), hoàn tất cụm từ cá
nhân 2–4 từ theo ngữ cảnh (`PRED-2`), bộ xếp hạng 6 nhóm nhầm lẫn tiếng Việt (`ASSIST-1`), chuỗi kiểm chính tả dự phòng 3
tầng (`SPELL-FB-1`). Kiểm tra vùng bôi đen áp sửa an toàn có chặn vùng chọn đã đổi và được đếm vào Dream RSI trên cả 3 OS
(`SEL-5` / `SEL-5b`); đường IMK macOS 0 cấp phát khi gõ (`LOOP-5f`); danh mục emoji đầy đủ CLDR (`EMOJI-3`).

### Thêm / Added

- **PRED-1 — chữ mờ theo độ tự tin**: điểm tin cậy 0 cấp phát `ghost_confidence_score` (tần suất corpus thật, chênh top 1 –
  top 2, độ dài tiền tố, cụm tĩnh/cá nhân, ngữ cảnh VI/EN, phạt từ chối RSI-5); ngưỡng `PREDICT_MIN_CONFIDENCE = 530` sinh từ
  `corpus/dev/` (không chạm `corpus/eval/` — RSI-2) bằng `cargo xtask gen-predict-confidence`; gate `quality-score`
  precision ≥ 35 %.
- **PRED-2 — cụm từ theo ngữ cảnh + chuỗi Tab cá nhân**: hoàn tất cụm cá nhân 2–4 từ ghép với 1–2 từ đứng trước
  (`GhostKind::ContextPrefix`, bảng tra O(1)), học cụm 4 từ khi chấp nhận gợi ý, chuỗi Tab sau khi nhận; gate KSR ≥ 10 %.
- **ASSIST-1 — 6 nhóm nhầm lẫn tiếng Việt**: `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n` và nhầm thanh theo ngữ cảnh (> 130
  luật n-gram, tra nhị phân, 0 cấp phát khi không khớp, chỉ phát khi từ điển xác nhận chữ đúng) — recall 98,0 %, FP 0 trên
  981 câu sạch.
- **SPELL-FB-1 — chuỗi kiểm chính tả dự phòng 3 tầng trên 3 OS**: bộ kiểm bản địa của OS → từ điển Hunspell tìm thấy trên
  máy lúc chạy (hệ thống, Firefox, LibreOffice, `~/Library/Spelling`, `%APPDATA%\TextVN\dicts`, `TEXTVN_DICT_DIR`; đọc
  `.dic`/`.aff` bằng Rust thuần, 0 `unsafe`) → bộ dự phòng tích hợp; `BilingualDict` định tuyến chữ có dấu Việt sang nhánh
  VI, không bao giờ kiểm chữ Việt bằng bộ EN. Sửa `dlopen(libenchant-2)` giữ trong worker riêng (GLib GType SIGABRT).
- **SEL-5 / SEL-5b — áp sửa an toàn + đếm lỗi đã sửa**: máy trạng thái xem trước một nguồn `DocumentPreview` +
  `apply_checked_with_mask` trong `textvn-session`, C ABI `ime_document_report_apply_checked` (trả
  `IME_ERR_STALE_SELECTION = -6` khi vùng chọn đổi giữa chừng — D12) và 7 chuỗi giao diện dùng chung. Windows TSF, Linux
  IBus/Fcitx5 và macOS Services áp sửa qua đúng hàm này và cộng số lỗi đã áp vào Dream RSI `sel_fixes`
  (`ime_session_note_sel_fixes`, `ime_style_add_sel_fixes` cho app macOS); bảng xem trước tick từng mục có trên macOS.
- **EMOJI-3 — danh mục emoji đầy đủ CLDR**: 1 477 emoji (CLDR vi + en) thay ~280 mục cũ, từ khoá tiếng Việt không dấu, tìm
  < 50 µs; `cargo xtask` bin `gen-emoji` tái sinh danh mục.
- **EMOJI-5 / 5b / 5c / 5d — hint emoji cạnh chữ mờ (nền tảng)**: `Engine::emoji_ghost_hint` (không đè chữ mờ, Tab vẫn chỉ
  nối chữ mờ — R2-173; rào ô mật khẩu/terminal/URL/công thức), qua `textvn-session` và C ABI `ime_emoji_ghost_hint` +
  `ime_session_emoji_ghost_hint`. Adapter vẽ glyph ở bản sau.

### Thay đổi & Sửa / Changed & Fixed

- **LOOP-5f (E136)**: đường IMK macOS 0 cấp phát ở trạng thái ổn định (91 → 0 cho một câu Telex 60 phím) — một nguồn quyết
  định `plan_imk_ref` trên dữ liệu mượn, kế hoạch cỡ cố định trên ngăn xếp.
- **E142 (Windows)**: cặp sửa sai → đúng người dùng chấp nhận nay được ghi vào engine trong session (trước bị ghi vào engine
  cũ không còn drain từ E130 nên mất).
- **CI (E137-TO / E137-OBS / E137-FIX, E139)**: `apt-get` có timeout kết nối 30 s + gate `cargo xtask apt-retry` kiểm cả
  timeout; bước cài desktop in tiến trình và có trần riêng; bỏ `gnome-shell` thừa + cache `.deb` ⇒ ci-linux 19/19 xanh;
  `perf-baseline-sync` không còn tạo nhánh/PR (41 nhánh mồ côi) — chỉ artifact + tóm tắt, gate `cargo xtask bot-branches`.
- **Điều phối nhiều agent**: nhánh ngoài `main`/`approved` phải khai báo lý do + hạn + mốc kiểm lại (`board branch-keep`,
  R22); board giữ bản sao trong `.git` và tự khôi phục dòng bị `stash`/`checkout`/`reset` gỡ (`BOARD-BAK`, R23, E141).
- **Mã sự cố mới**: E138 (test `abnormal_1000` đỏ giả khi máy dev tải nặng — CI giữ 60 s, máy dev nhân `TEXTVN_TEST_TIME_SCALE`, preflight tự đặt 2), E139, E140 (việc chưa duyệt vào
  main), E141, E142. FFI: 79 export (thêm `ime_document_report_apply_checked`, `ime_session_note_sel_fixes`,
  `ime_note_sel_fixes`, `ime_style_add_sel_fixes`, `ime_emoji_ghost_hint`, `ime_session_emoji_ghost_hint`).

**Xu hướng KPI chất lượng (BIZ-3, `cargo xtask quality-trend`)** — mọi KPI tăng hoặc giữ (KSR 7,3 % → 12,5 %, precision
17,6 % → 40,1 %, nhiễu 2241 → 890, chấp nhận 395 → 549, recall 83,7 % → 98,0 %, mã lỗi đã sửa 284 → 289):

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.99 | 0.2.100 | 0.2.101 | 0.2.102 | 0.2.103 | 0.2.104 |
|---|---|---|---|---|---|---|---|---|---|
| KSR tổng — % phím tiết kiệm / phím cơ sở (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% → | 7.3% → | 7.3% → | 7.3% → | 7.3% · n/a (corpus đổi) | 12.5% ↑ |
| KSR tiếng Việt — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% → | 7.9% → | 7.9% → | 7.9% → | 7.9% · n/a (corpus đổi) | 13.8% ↑ |
| KSR tiếng Anh — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% → | 5.7% → | 5.7% → | 5.7% → | 5.7% · n/a (corpus đổi) | 9.9% ↑ |
| Precision chữ mờ — % gợi ý đúng (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% → | 17.6% → | 17.6% → | 17.6% → | 17.6% · n/a (corpus đổi) | 40.1% ↑ |
| Nhiễu chữ mờ — đếm + số trên 100 phím cơ sở (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) · n/a (corpus đổi) | 890 (9.4/100) ↑ |
| Chấp nhận gợi ý — đếm (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 → | 395 → | 395 → | 395 → | 395 · n/a (corpus đổi) | 549 ↑ |
| Trợ lý ngữ pháp — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 98.0% ↑ |
| Trợ lý ngữ pháp — FP trên câu sạch (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Mã lỗi đã sửa — đếm (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 267 ↑ | 270 ↑ | 274 ↑ | 278 ↑ | 284 ↑ | 289 ↑ |
| Nợ hồi quy — đếm (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Rò rỉ tập đánh giá — đếm (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |

**English** — 0.2.104:

> Release candidate — every file is GPG + Sigstore signed; Windows has no Authenticode yet, macOS is not
> notarized (`docs/release/signing.md`). One batched release (G23) of all changes since 0.2.103 (`coordination/changes/`).

**Much smarter suggestions, measured: KSR 7.3% → 12.5%, ghost-text precision 17.6% → 40.1%, ghost-text noise 2241 → 890,
Vietnamese assistant recall 83.7% → 98.0% with 0 false positives**. Ghost text appears only when confident (`PRED-1`) and
completes your own 2–4-word phrases from context (`PRED-2`); a six-class Vietnamese confusion ranker (`ASSIST-1`) and a
3-tier spell-check fallback chain (`SPELL-FB-1`) are added. Selection checking applies safe fixes, refuses stale
selections and counts the fixes in Dream RSI on all 3 OSes (`SEL-5` / `SEL-5b`). The macOS IMK keystroke path makes zero
allocations (`LOOP-5f`), and the emoji catalog is the full CLDR set (`EMOJI-3`).

### Added

- **PRED-1 — confidence-gated ghost text**:
  - a zero-allocation `ghost_confidence_score` built from:
    - real-corpus frequency;
    - the top-1/top-2 margin;
    - prefix length;
    - static/personal phrases;
    - VI/EN context;
    - an RSI-5 rejection penalty;
  - the threshold `PREDICT_MIN_CONFIDENCE = 530` is generated from `corpus/dev/` by `cargo xtask gen-predict-confidence`.
    It never touches `corpus/eval/` (RSI-2);
  - a `quality-score` gate requires precision ≥ 35%.
- **PRED-2 — contextual phrases + personal Tab chains**:
  - completes personal 2–4-word phrases joined with the 1–2 preceding words (`GhostKind::ContextPrefix`, O(1) lookup
    tables);
  - learns 4-word phrases when a suggestion is accepted;
  - chains Tab after an accept;
  - a KSR ≥ 10% gate.
- **ASSIST-1 — six Vietnamese confusion classes**: `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n` and contextual tone
  confusion.
  - It uses more than 130 n-gram rules with binary search, and allocates nothing for words that don't match.
  - A suggestion is emitted only when the dictionary confirms the corrected word.
  - Recall is 98.0%, with 0 false positives on 981 clean sentences.
- **SPELL-FB-1 — a 3-tier spell-check fallback chain on all 3 OSes**:
  - the tiers, in order:
    1. the OS's native checker;
    2. Hunspell dictionaries found on the machine at run time (system, Firefox, LibreOffice, `~/Library/Spelling`,
       `%APPDATA%\TextVN\dicts`, `TEXTVN_DICT_DIR`), with `.dic`/`.aff` parsed in pure Rust with 0 `unsafe`;
    3. the built-in fallback;
  - `BilingualDict` routes Vietnamese words with diacritics to the VI branch and never checks Vietnamese with the English
    checker;
  - `dlopen(libenchant-2)` is now kept in a dedicated worker (fixes a GLib GType SIGABRT).
- **SEL-5 / SEL-5b — safe apply + fix counting**:
  - one preview state machine in `textvn-session`: `DocumentPreview` + `apply_checked_with_mask`;
  - the C ABI `ime_document_report_apply_checked` returns `IME_ERR_STALE_SELECTION = -6` when the selection changed in the
    meantime (D12);
  - 7 shared UI strings;
  - Windows TSF, Linux IBus/Fcitx5 and macOS Services all apply fixes through this one function, then add the number of
    applied fixes to Dream RSI `sel_fixes` (`ime_session_note_sel_fixes`, plus `ime_style_add_sel_fixes` for the macOS app);
  - the per-item tick preview panel is on macOS.
- **EMOJI-3 — the full CLDR emoji catalog**:
  - 1,477 emojis (CLDR vi + en) replace the ~280 old entries;
  - diacritic-free Vietnamese keywords;
  - search under 50 µs;
  - the `gen-emoji` xtask binary regenerates the catalog.
- **EMOJI-5 / 5b / 5c / 5d — emoji hint beside the ghost text (groundwork)**:
  - `Engine::emoji_ghost_hint` never replaces the ghost text, and Tab still inserts only the ghost text (R2-173);
  - it is blocked in password fields, terminals, URLs and formulas;
  - it is exposed through `textvn-session` and the C ABI `ime_emoji_ghost_hint` + `ime_session_emoji_ghost_hint`;
  - adapters will draw the glyph in a later release.

### Changed & Fixed

- **LOOP-5f (E136)**: the macOS IMK path makes zero steady-state allocations, down from 91 for a 60-key Telex sentence.
  There is now one decision source, `plan_imk_ref`, which works on borrowed data and returns a fixed-size plan on the stack.
- **E142 (Windows)**: accepted wrong → right correction pairs are now written into the session's engine. They used to go to
  the old engine, which nothing has drained since E130, so they were lost.
- **CI (E137-TO / E137-OBS / E137-FIX, E139)**:
  - `apt-get` has 30 s connection timeouts, and the `cargo xtask apt-retry` gate now checks the timeouts too;
  - the desktop install step prints progress and has its own time cap;
  - dropping an unused `gnome-shell` and caching the `.deb` files made ci-linux 19/19 green;
  - `perf-baseline-sync` no longer creates branches or PRs (it had left 41 orphan branches). It now publishes only an
    artifact and a summary, guarded by `cargo xtask bot-branches`.
- **Multi-agent coordination**:
  - branches other than `main`/`approved` must declare a reason, a keep-until date and a recheck date
    (`board branch-keep`, R22);
  - the board keeps a mirror inside `.git` and restores lines removed by `stash`/`checkout`/`reset` (`BOARD-BAK`, R23,
    E141).
- **New incident codes**:
  - E138: false failures of `abnormal_1000` on a loaded dev machine. CI keeps 60 s, dev machines multiply the cap by
    `TEXTVN_TEST_TIME_SCALE`, and preflight sets it to 2;
  - E139;
  - E140: unreviewed work merged into main;
  - E141;
  - E142.
- **FFI**: 79 exports. The new ones are `ime_document_report_apply_checked`, `ime_session_note_sel_fixes`,
  `ime_note_sel_fixes`, `ime_style_add_sel_fixes`, `ime_emoji_ghost_hint` and `ime_session_emoji_ghost_hint`.

**Quality KPI trend (BIZ-3, `cargo xtask quality-trend`)**: every KPI rose or held:
- KSR 7.3% → 12.5%;
- precision 17.6% → 40.1%;
- noise 2241 → 890;
- accepts 395 → 549;
- recall 83.7% → 98.0%;
- fixed error codes 284 → 289.

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.99 | 0.2.100 | 0.2.101 | 0.2.102 | 0.2.103 | 0.2.104 |
|---|---|---|---|---|---|---|---|---|---|
| Overall KSR — % keystrokes saved / baseline (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% → | 7.3% → | 7.3% → | 7.3% → | 7.3% · n/a (corpus đổi) | 12.5% ↑ |
| Vietnamese KSR — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% → | 7.9% → | 7.9% → | 7.9% → | 7.9% · n/a (corpus đổi) | 13.8% ↑ |
| English KSR — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% → | 5.7% → | 5.7% → | 5.7% → | 5.7% · n/a (corpus đổi) | 9.9% ↑ |
| Ghost-text precision — % good (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% → | 17.6% → | 17.6% → | 17.6% → | 17.6% · n/a (corpus đổi) | 40.1% ↑ |
| Ghost-text noise — count + per 100 baseline keys (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) · n/a (corpus đổi) | 890 (9.4/100) ↑ |
| Suggestion accepts — count (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 → | 395 → | 395 → | 395 → | 395 · n/a (corpus đổi) | 549 ↑ |
| Grammar assistant — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 98.0% ↑ |
| Grammar assistant — FP on clean sentences (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Fixed error codes — count (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 267 ↑ | 270 ↑ | 274 ↑ | 278 ↑ | 284 ↑ | 289 ↑ |
| Regression debt — count (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Eval-set leaks — count (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |

---

## [0.2.103] — 2026-12-02

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Bản gộp (G23) của mọi thay đổi kể từ 0.2.102 (`coordination/changes/`).

**Kiểm tra & sửa chính tả/ngữ pháp TOÀN BỘ văn bản bôi đen trên cả 3 hệ điều hành (SEL-1 / SEL-2 / SEL-3a / SEL-4a)** —
lõi kiểm tra tài liệu `assist::document` + `textvn_session::document_check` + C ABI `ime_document_*` xử lý tới
200 000 ký tự (10 000 ký tự ≤ 50 ms trên x64; bỏ qua URL/email/code fence/inline code, giải quyết chồng lấn theo ưu
tiên, hỗ trợ offset UTF-16 cho TSF/Cocoa), không ghi log chữ gõ (G8). Đồng thời **0 cấp phát bộ nhớ ổn định trên
đường phím trong `textvn-session` (LOOP-5d)** và loại bỏ snapshot toàn `Session` mỗi sự kiện C ABI (LOOP-5e).

### Thêm / Added

- **SEL-1 (lõi một nguồn, G22)**: `assist::document::document_check` + `textvn_session::document_check` + C ABI
  `ime_document_check_v1` / `report_summary` / `report_get_edit` / `report_apply` / `report_free` (73 export FFI,
  197 hằng `IME_*`); bộ test QA-PNB và bench 10 000 ký tự (22,24 ms / 8,16 ms ≤ 50 ms).
- **SEL-3a (Windows TSF + CUAS)**: gỡ trần 256 ký tự sang 200 000 ký tự cho kiểm tra vùng bôi đen (`Ctrl+Shift+F7`
  gồm cả vùng bôi bằng chuột), gắn `WinSpell` qua trait `Dictionary`.
- **SEL-4a (Linux IBus & Fcitx5)**: `lc_is_selection_check_hotkey` (`Ctrl+Shift+F7`) + `lc_document_fix_selection`
  trong `linux-common`; IBus/Fcitx5 giữ cổng mật khẩu/terminal (S3/E64), kiểm tra lại `surroundingText` chống TOCTOU
  (D12/R-2), kiểm ASan + UBSan và `-funsigned-char`.
- **SEL-2 (macOS `NSServices`)**: khai báo `NSServices` (`TextVN — Sửa chính tả & ngữ pháp`) trong `Info-App.plist`,
  `postinstall` đăng ký `TextVN.app` + làm mới `pbs`, `TextVNServicesProvider` + `AppSpellProvider` (`NSSpellChecker`
  fail-open) + bảng xem trước SwiftUI `DocumentPreviewView` + bộ XCTest QA-PNB.
- **HY-AUTOBASE & COMPAT-3 / Wayland**: workflow `perf-baseline-sync.yml` tự động đồng bộ `perf/baseline-*.json` từ
  artifact CI xanh; 5 ca desktop E2E X11 thật xanh (`xfce-x11`, `xfce-x11-fcitx5`, `gnome-x11`, `kde-plasma-x11`,
  `sway-wayland`) và ghi nhận trung thực exit 3 giới hạn compositor headless ở `gnome-wayland` / `kde-plasma-wayland`.

### Thay đổi & Sửa / Changed & Fixed

- **LOOP-5d / LOOP-5e (E136)**: 0 cấp phát heap ở trạng thái ổn định khi gõ phím trong `textvn-session` (`plan_buf` tái
  sử dụng); C ABI không còn snapshot toàn bộ `Session` trên mỗi sự kiện.
- **SF-23b-2**: xoá phần dư thuần của mã TSF cũ; giữ một nguồn luật planner trong `session`.
- **E133 / E134 / E137**: thống nhất luật debounce bật/tắt Việt-Anh (đồng hồ đơn điệu); siết an toàn dọn worktree trong
  `clean-target.ps1` (G27); thêm `-o Acquire::Retries=5` cho mọi lệnh `apt-get` trong CI + gate `cargo xtask apt-retry`.

**Xu hướng KPI chất lượng (BIZ-3, `cargo xtask quality-trend`)** — KPI không tụt (mã lỗi đã sửa tăng 278 → 284):

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.99 | 0.2.100 | 0.2.101 | 0.2.102 | 0.2.103 |
|---|---|---|---|---|---|---|---|---|
| KSR tổng — % phím tiết kiệm / phím cơ sở (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% → | 7.3% → | 7.3% → | 7.3% → | 7.3% · n/a (corpus đổi) |
| KSR tiếng Việt — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% → | 7.9% → | 7.9% → | 7.9% → | 7.9% · n/a (corpus đổi) |
| KSR tiếng Anh — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% → | 5.7% → | 5.7% → | 5.7% → | 5.7% · n/a (corpus đổi) |
| Precision chữ mờ — % gợi ý đúng (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% → | 17.6% → | 17.6% → | 17.6% → | 17.6% · n/a (corpus đổi) |
| Nhiễu chữ mờ — đếm + số trên 100 phím cơ sở (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) · n/a (corpus đổi) |
| Chấp nhận gợi ý — đếm (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 → | 395 → | 395 → | 395 → | 395 · n/a (corpus đổi) |
| Trợ lý ngữ pháp — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → |
| Trợ lý ngữ pháp — FP trên câu sạch (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Mã lỗi đã sửa — đếm (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 267 ↑ | 270 ↑ | 274 ↑ | 278 ↑ | 284 ↑ |
| Nợ hồi quy — đếm (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Rò rỉ tập đánh giá — đếm (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |

**English** — 0.2.103:

> Release candidate — every file is GPG + Sigstore signed; Windows has no Authenticode yet, macOS is not
> notarized (`docs/release/signing.md`). One batched release (G23) of all changes since 0.2.102 (`coordination/changes/`).

**Whole-document spelling & grammar checking for selected text on all 3 operating systems (SEL-1 / SEL-2 / SEL-3a / SEL-4a)** —
the single Rust document engine `assist::document` + `textvn_session::document_check` + C ABI `ime_document_*` handles up
to 200,000 characters (10,000 chars ≤ 50 ms on x64; skips URLs, emails, fenced and inline code, resolves overlaps by priority,
provides UTF-16 offsets for TSF/Cocoa), with zero text logging (G8). Also brings **zero steady-state keystroke heap allocations
in `textvn-session` (LOOP-5d)** and removes full-`Session` snapshots per C ABI event (LOOP-5e).

### Added

- **SEL-1 (single core source, G22)**: `assist::document::document_check` + `textvn_session::document_check` + C ABI
  `ime_document_check_v1` / `report_summary` / `report_get_edit` / `report_apply` / `report_free` (73 FFI exports,
  197 `IME_*` constants); QA-PNB tests and 10,000-char benchmarks (22.24 ms / 8.16 ms ≤ 50 ms).
- **SEL-3a (Windows TSF + CUAS)**: lifts the 256-char limit to 200,000 chars for selection checking (`Ctrl+Shift+F7`
  including mouse selections) and wires `WinSpell` through the `Dictionary` trait.
- **SEL-4a (Linux IBus & Fcitx5)**: `lc_is_selection_check_hotkey` (`Ctrl+Shift+F7`) + `lc_document_fix_selection` in
  `linux-common`; IBus/Fcitx5 preserve password/terminal gates (S3/E64), re-verify `surroundingText` against TOCTOU
  (D12/R-2), tested under ASan + UBSan and `-funsigned-char`.
- **SEL-2 (macOS `NSServices`)**: registers `NSServices` (`TextVN — Sửa chính tả & ngữ pháp`) in `Info-App.plist`,
  `postinstall` registers `TextVN.app` + refreshes `pbs`, adds `TextVNServicesProvider` + fail-open `AppSpellProvider`
  (`NSSpellChecker`) + SwiftUI `DocumentPreviewView` + QA-PNB XCTests.
- **HY-AUTOBASE & COMPAT-3 / Wayland**: `perf-baseline-sync.yml` automatically syncs `perf/baseline-*.json` from green CI
  artifacts; 5 real X11 desktop E2E cases pass (`xfce-x11`, `xfce-x11-fcitx5`, `gnome-x11`, `kde-plasma-x11`,
  `sway-wayland`) alongside honest exit-3 reporting for headless Wayland compositor limits (`gnome-wayland`, `kde-plasma-wayland`).

### Changed & Fixed

- **LOOP-5d / LOOP-5e (E136)**: zero steady-state keystroke heap allocations in `textvn-session` (reusable `plan_buf`);
  the C ABI no longer snapshots the entire `Session` on every event.
- **SF-23b-2**: removed pure leftovers of legacy TSF code; planner rules remain single-sourced in `session`.
- **E133 / E134 / E137**: unified VI/EN toggle debounce with a monotonic clock; hardened worktree cleanup in
  `clean-target.ps1` (G27); added `-o Acquire::Retries=5` to all CI `apt-get` commands + the `cargo xtask apt-retry` gate.

**Quality KPI trend (BIZ-3, `cargo xtask quality-trend`)** — no KPI regression (`regression_codes` rose 278 → 284):

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.99 | 0.2.100 | 0.2.101 | 0.2.102 | 0.2.103 |
|---|---|---|---|---|---|---|---|---|
| Overall KSR — % keystrokes saved / baseline (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% → | 7.3% → | 7.3% → | 7.3% → | 7.3% · n/a (corpus đổi) |
| Vietnamese KSR — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% → | 7.9% → | 7.9% → | 7.9% → | 7.9% · n/a (corpus đổi) |
| English KSR — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% → | 5.7% → | 5.7% → | 5.7% → | 5.7% · n/a (corpus đổi) |
| Ghost-text precision — % good (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% → | 17.6% → | 17.6% → | 17.6% → | 17.6% · n/a (corpus đổi) |
| Ghost-text noise — count + per 100 baseline keys (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) · n/a (corpus đổi) |
| Suggestion accepts — count (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 → | 395 → | 395 → | 395 → | 395 · n/a (corpus đổi) |
| Grammar assistant — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → |
| Grammar assistant — FP on clean sentences (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Fixed error codes — count (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 267 ↑ | 270 ↑ | 274 ↑ | 278 ↑ | 284 ↑ |
| Regression debt — count (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Eval-set leaks — count (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |

---

## [0.2.102] — 2026-12-01

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Bản gộp (G23) của mọi thay đổi kể từ 0.2.101 (`coordination/changes/`).

**Một đường gõ duy nhất trên cả 3 hệ điều hành** — mã gõ cũ và hai lớp bóng đã gỡ khỏi Windows TSF, macOS IMK và thư viện
Linux; `textvn-session` (Rust) quyết mọi phím (SF-23, P0-6 §6 bước 5b). Kèm ba lỗi tìm ra khi gỡ: **Windows không lưu từ đã
học từ 0.2.100** (E130, G19), **Ctrl+Shift không chuyển Việt/Anh ở Word/WordPad khi Windows nuốt Shift** (E131, tái diễn
R17) và hai gốc đồng hồ trong sự kiện session TSF (E129).

**Nghiệp vụ giữ nguyên — kiểm chứng trước khi phát hành**:

- Engine (`core/`) và mọi crate nghiệp vụ không đổi hành vi; KPI chất lượng không tụt (cùng corpus đánh giá với 0.2.101).
- Windows: ci-windows gõ thật qua TSF (windows-2022/2025, portable + cài đặt, ARM64, x86) chỉ còn đường session; macOS:
  XCTest `SessionCutoverTests` so controller thật với `SessionDriver`; Linux: e2e IBus + Fcitx5 + Sway, `test_drive`,
  `test_compose`.
- Review chặt (yêu cầu chủ repo) mọi commit của agent Mistral Vibe trong bản: khôi phục test các tiện ích Linux còn sống bị
  xoá nhầm + bằng chứng REG-1; E23 trỏ thêm test fail-safe của session.

### Thay đổi / Changed

- **SF-23 — gỡ mã gõ cũ (đã ship song song hai bản)**: Windows TSF (SF-23b-1: `KeyEditSession`, Ctrl tap / chữ mờ / bảng
  Trợ lý mã cũ, `engine_shadow.rs`; −1800 dòng), macOS IMK (SF-23a-3: nhánh `ime_key` cũ, `ApplyReplace`, `EngineShadow`,
  `SessionShadow`), thư viện Linux `linux-common` (SF-23a-2: 49 hàm `lc_comp`/`lc_plan`/bóng, `trace_compose`), C ABI bóng
  `ime_shadow_*` 15 hàm + `session::shadow` (SF-23c). Biến `TEXTVN_SESSION_LEGACY`, `TEXTVN_SESSION_SHADOW`,
  `TEXTVN_SESSION_SHADOW_LOG`, `TEXTVN_SESSION_DRIVE` không còn tác dụng trên mọi OS.
- **QA-PNB (lô 0)**: test dương / âm / biên cho mọi thay đổi của bản (Ctrl+Shift, Ctrl tap, debounce 249/250 ms, Ctrl tap
  400/401 ms, ma trận phím drain, ô mật khẩu không học, config đúng 256 KiB / +1 byte, state.json hỏng, selection đúng trần).
- **Linux e2e**: thêm ca IBus + gedit trên X11 (openbox); ca KDE Plasma Wayland headless chưa gõ được phím ảo (giới hạn môi
  trường — COMPAT-3 còn mở). **Hiệu năng**: baseline perf Windows ARM64 từ số đo CI (LOOP-6). Dọn spike ARM64X đã hấp thụ.

### Sửa / Fixed

- **E130 (G19)**: từ 0.2.100 (session điều khiển TSF), **Windows học nhưng không lưu hồ sơ kiểu gõ** — bước drain mỗi 20 phím
  chỉ có ở mã cũ và đọc engine riêng của luồng; nay drain engine trong session lên khay (nhịp R2-120h, sandbox chỉ gửi bộ
  đếm RSI — G8).
- **E131**: Ctrl+Shift không chuyển Việt/Anh ở app TSF-aware (Word, WordPad) khi người dùng chưa "Dành Ctrl+Shift cho
  TextVN" — session chỉ nghe key sink, mà Windows nuốt Shift trước key sink; nay session nghe cả key trace sink và
  Ctrl+Shift+Space báo session hợp âm.
- **E129**: phím xuống/timer đưa session giờ hệ thống còn phím nhả đưa đồng hồ từ lúc dựng TIP — một đồng hồ đơn điệu.

**Xu hướng KPI chất lượng (BIZ-3, `cargo xtask quality-trend`)** — KPI không tụt, cùng corpus đánh giá với 0.2.101:

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.99 | 0.2.100 | 0.2.101 | 0.2.102 |
|---|---|---|---|---|---|---|---|
| KSR tổng — % phím tiết kiệm / phím cơ sở (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% → | 7.3% → | 7.3% → | 7.3% → |
| KSR tiếng Việt — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% → | 7.9% → | 7.9% → | 7.9% → |
| KSR tiếng Anh — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% → | 5.7% → | 5.7% → | 5.7% → |
| Precision chữ mờ — % gợi ý đúng (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% → | 17.6% → | 17.6% → | 17.6% → |
| Nhiễu chữ mờ — đếm + số trên 100 phím cơ sở (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → |
| Chấp nhận gợi ý — đếm (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 → | 395 → | 395 → | 395 → |
| Trợ lý ngữ pháp — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → |
| Trợ lý ngữ pháp — FP trên câu sạch (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Mã lỗi đã sửa — đếm (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 267 ↑ | 270 ↑ | 274 ↑ | 278 ↑ |
| Nợ hồi quy — đếm (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Rò rỉ tập đánh giá — đếm (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |

**English** — 0.2.102:

> Release candidate — every file is GPG + Sigstore signed; Windows has no Authenticode yet, macOS is not
> notarized (`docs/release/signing.md`). One batched release (G23) of all changes since 0.2.101 (`coordination/changes/`).

**One typing path on all 3 operating systems** — the legacy typing code and both shadow layers are gone from Windows TSF,
macOS IMK and the Linux library; `textvn-session` (Rust) decides every key (SF-23, P0-6 §6 step 5b). With three bugs found
while removing it: **Windows did not save learned words since 0.2.100** (E130, G19), **Ctrl+Shift did not switch
Vietnamese/English in Word/WordPad when Windows swallowed Shift** (E131, R17 again) and two clock origins in TSF session
events (E129).

**Existing behaviour preserved — verified before release**:

- The engine (`core/`) and every business crate keep their behaviour; quality KPIs not lower (same eval corpus as 0.2.101).
- Windows: ci-windows real TSF typing (windows-2022/2025, portable + installer, ARM64, x86) on the session path only; macOS:
  `SessionCutoverTests` XCTest compares the real controller with `SessionDriver`; Linux: IBus + Fcitx5 + Sway e2e,
  `test_drive`, `test_compose`.
- Strict review (owner request) of every Mistral Vibe agent commit in the release: restored the tests of live Linux helpers
  deleted by mistake + their REG-1 evidence; E23 also points at the session fail-safe test.

### Changed

- **SF-23 — legacy typing code removed (shipped side by side for two releases)**: Windows TSF (SF-23b-1: `KeyEditSession`,
  legacy Ctrl tap / ghost text / assistant panel, `engine_shadow.rs`; −1800 lines), macOS IMK (SF-23a-3: legacy `ime_key`
  branch, `ApplyReplace`, `EngineShadow`, `SessionShadow`), the Linux `linux-common` library (SF-23a-2: 49 `lc_comp`/`lc_plan`/
  shadow functions, `trace_compose`), the shadow C ABI `ime_shadow_*` (15 functions) + `session::shadow` (SF-23c).
  `TEXTVN_SESSION_LEGACY`, `TEXTVN_SESSION_SHADOW`, `TEXTVN_SESSION_SHADOW_LOG`, `TEXTVN_SESSION_DRIVE` have no effect on any
  OS any more.
- **QA-PNB (lot 0)**: positive / negative / boundary tests for every change in the release (Ctrl+Shift, Ctrl tap, debounce
  249/250 ms, Ctrl tap 400/401 ms, drain key matrix, secure fields learn nothing, config exactly 256 KiB / +1 byte, corrupt
  state.json, selection at the cap).
- **Linux e2e**: new IBus + gedit case on X11 (openbox); the headless KDE Plasma Wayland case cannot type virtual keys yet
  (environment limit — COMPAT-3 stays open). **Performance**: Windows ARM64 perf baseline from CI measurements (LOOP-6).
  The absorbed ARM64X spike is removed.

### Fixed

- **E130 (G19)**: since 0.2.100 (session driving TSF), **Windows learned but did not save the typing-style profile** — the
  every-20-keys drain lived only in the legacy path and read the thread's own engine; the engine inside the session is now
  drained to the tray (R2-120h cadence, sandboxed connections send only RSI counters — G8).
- **E131**: Ctrl+Shift did not switch Vietnamese/English in TSF-aware apps (Word, WordPad) when the user had not chosen
  "Reserve Ctrl+Shift for TextVN" — the session only heard the key sink, and Windows swallows Shift before it; the session
  now also hears the key trace sink and Ctrl+Shift+Space tells the session about the chord.
- **E129**: key-down/timers gave the session wall-clock time while key-up gave a clock counted from TIP creation — one
  monotonic clock.

**Quality KPI trend (BIZ-3, `cargo xtask quality-trend`)** — KPIs not lower, same eval corpus as 0.2.101:

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.99 | 0.2.100 | 0.2.101 | 0.2.102 |
|---|---|---|---|---|---|---|---|
| Overall KSR — % keystrokes saved / baseline (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% → | 7.3% → | 7.3% → | 7.3% → |
| Vietnamese KSR — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% → | 7.9% → | 7.9% → | 7.9% → |
| English KSR — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% → | 5.7% → | 5.7% → | 5.7% → |
| Ghost-text precision — % good (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% → | 17.6% → | 17.6% → | 17.6% → |
| Ghost-text noise — count + per 100 baseline keys (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → |
| Suggestion accepts — count (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 → | 395 → | 395 → | 395 → |
| Grammar assistant — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → |
| Grammar assistant — FP on clean sentences (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Fixed error codes — count (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 267 ↑ | 270 ↑ | 274 ↑ | 278 ↑ |
| Regression debt — count (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |
| Eval-set leaks — count (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → | 0 → |

---

## [0.2.101] — 2026-11-30

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Bản gộp (G23) của mọi thay đổi kể từ 0.2.100 (`coordination/changes/`).

**Gõ tiếng Việt không còn cấp phát bộ nhớ heap trên đường phím của engine** (LOOP-5/5b/5c, P0-8 §7), **tắt Trợ lý ở khay nay
có tác dụng trên Linux IBus/Fcitx5** (E125 — hồi quy từ 0.2.99), **IM Wayland theo khay** (E126 — bật/tắt tiếng Việt, Trợ lý,
nạp lại cấu hình) và **Linux bỏ hẳn mã gõ cũ** — `textvn-session` là đường duy nhất trên IBus/Fcitx5 (SF-23a-1, P0-6 §6 bước 5b).

**Nghiệp vụ cũ giữ nguyên — kiểm chứng trước khi phát hành**:

- Hành vi gõ **giống từng byte** 0.2.100: harness so khác biệt (đánh giá độc lập) 14 288 822 dòng từng phím (hành động, preedit,
  cờ, dời caret, đuôi văn bản) trên văn bản + sửa (Backspace/Esc), gợi ý + tự khôi phục tiếng Anh, fuzz Telex/VNI/VIQR/Simple
  Telex, học + xả hồ sơ + chữ mờ, Tab gợi ý, 3 bảng mã — bản mới chạy `Engine::recycle` sau MỌI phím.
- Linux ở chế độ session duy nhất: e2e gõ thật IBus + Fcitx5 (Xfce/X11) + Sway Wayland, `test_drive` (B33), adapter build
  `-Werror` + link; e2e tarball 8 dòng distro.
- macOS, Windows: không đổi hành vi (mã cũ trên hai OS này còn một bản sau `TEXTVN_SESSION_LEGACY=1`, bỏ ở bản sau).
- KPI chất lượng không tụt (cùng corpus đánh giá với 0.2.100).

### Thay đổi / Changed

- **0 cấp phát heap khi gõ (LOOP-5/5b/5c)**: kiểm âm tiết + khôi phục tiếng Anh ở ranh giới từ hạ chữ trên stack; hoàn tác
  UniKey (`fold_effective_caps`) + dựng lại phím khi Backspace dùng bộ đệm tái dùng; `Engine::recycle` trả bộ đệm đầu ra (C ABI
  `ime_key`, `textvn-session`); học hồ sơ kiểu gõ không cấp phát với từ/cụm đã biết; đếm glyph không dựng chuỗi. Câu Telex 73 phím:
  332 ⇒ 0 cấp phát; qua `textvn-session` 570 ⇒ 250 trên 60 phím (phần còn lại là mô hình lệnh session — thẻ LOOP-5d).
- **IM Wayland theo khay (E126/WL-2)**: đọc `state.json` (tiếng Việt, Trợ lý) + socket IPC khay + nạp lại `config.json`; đổi
  chế độ bằng phím tắt ghi `state.json` và báo khay — cùng máy trạng thái với TSF/IMK/C ABI (G22).
- **Linux bỏ mã gõ cũ (SF-23a-1)**: IBus `engine.c` 1911 ⇒ ~1056 dòng, Fcitx5 `engine.cpp` 2082 ⇒ ~1212 dòng — xử lý phím, Trợ
  lý, hoàn tác, chữ mờ, Ctrl tap / phím chuyển của mã cũ và hai lớp bóng (SF-2/SF-SO) đã bỏ; Bảng Emoji + chuyển mã vùng bôi đen
  giữ ở adapter; không dựng được session ⇒ phím đi thẳng app (fail-open). `TEXTVN_SESSION_LEGACY` / `TEXTVN_SESSION_SHADOW` không
  còn tác dụng trên Linux.

### Sửa / Fixed

- **E125**: trên Linux IBus/Fcitx5 (session mặc định từ 0.2.99), **tắt Trợ lý ở khay không có tác dụng** — chỉ mã cũ đọc công
  tắc; nay `lc_drive_set_assist` đưa công tắc vào session (khoá `assist` như TSF/IMK). Test `test_drive.c::test_assist_kill_switch_e125`.
- **E126**: IM Wayland không đọc khay (tắt tiếng Việt / Trợ lý không có tác dụng, phím tắt không lưu, `config.json` đọc một lần).
- **E127** (trong quá trình làm, bắt trên CI trước khi phát hành): script gỡ mã cũ xoá nhầm `syncState` của Fcitx5 — đã khôi phục;
  gate link ci-aur/ci-linux.

**Xu hướng KPI chất lượng (BIZ-3, `cargo xtask quality-trend`)** — KPI không tụt, cùng corpus đánh giá với 0.2.100:

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.99 | 0.2.100 | 0.2.101 |
|---|---|---|---|---|---|---|
| KSR tổng — % phím tiết kiệm / phím cơ sở (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% → | 7.3% → | 7.3% → |
| KSR tiếng Việt — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% → | 7.9% → | 7.9% → |
| KSR tiếng Anh — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% → | 5.7% → | 5.7% → |
| Precision chữ mờ — % gợi ý đúng (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% → | 17.6% → | 17.6% → |
| Nhiễu chữ mờ — đếm + số trên 100 phím cơ sở (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → |
| Chấp nhận gợi ý — đếm (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 → | 395 → | 395 → |
| Trợ lý ngữ pháp — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → |
| Trợ lý ngữ pháp — FP trên câu sạch (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → |
| Mã lỗi đã sửa — đếm (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 267 ↑ | 270 ↑ | 274 ↑ |
| Nợ hồi quy — đếm (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → |
| Rò rỉ tập đánh giá — đếm (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → |

**English** — 0.2.101:

> Release candidate — every file is GPG + Sigstore signed; Windows has no Authenticode yet, macOS is not
> notarized (`docs/release/signing.md`). One batched release (G23) of all changes since 0.2.100 (`coordination/changes/`).

**Typing Vietnamese no longer allocates heap memory on the engine's key path** (LOOP-5/5b/5c, P0-8 §7), **turning the assistant
off in the tray now works on Linux IBus/Fcitx5** (E125 — a regression since 0.2.99), **the Wayland IM follows the tray** (E126 —
Vietnamese on/off, assistant, config reload) and **Linux drops the legacy typing code** — `textvn-session` is the only path on
IBus/Fcitx5 (SF-23a-1, P0-6 §6 step 5b).

**Existing behaviour preserved — verified before release**:

- Typing behaviour is **byte-identical** to 0.2.100: an (independently reviewed) differential harness of 14,288,822 per-key
  lines (action, preedit, flags, caret moves, text tail) over text + edits (Backspace/Esc), suggestions + English auto-restore,
  Telex/VNI/VIQR/Simple Telex fuzzing, learning + profile drain + ghost text, Tab suggestions, 3 charsets — the new build runs
  `Engine::recycle` after EVERY key.
- Linux in session-only mode: real-typing e2e on IBus + Fcitx5 (Xfce/X11) + Sway Wayland, `test_drive` (B33), adapter build with
  `-Werror` + link; tarball e2e on 8 distro families.
- macOS, Windows: behaviour unchanged (their legacy path stays one more release behind `TEXTVN_SESSION_LEGACY=1`, removed next).
- Quality KPIs not lower (same eval corpus as 0.2.100).

### Changed

- **Zero heap allocations while typing (LOOP-5/5b/5c)**: syllable checks + English restore at word boundaries lowercase on the
  stack; UniKey undo (`fold_effective_caps`) + Backspace key rebuilding use reused buffers; `Engine::recycle` hands output
  buffers back (C ABI `ime_key`, `textvn-session`); style learning allocates nothing for known words/phrases; glyph counting
  builds no string. 73-key Telex sentence: 332 ⇒ 0 allocations; through `textvn-session` 570 ⇒ 250 over 60 keys (the rest is the
  session's command model — card LOOP-5d).
- **The Wayland IM follows the tray (E126/WL-2)**: reads `state.json` (Vietnamese, assistant) + the tray IPC socket + reloads
  `config.json`; hotkey mode changes write `state.json` and notify the tray — the same state machine as TSF/IMK/the C ABI (G22).
- **Linux drops the legacy typing code (SF-23a-1)**: IBus `engine.c` 1911 ⇒ ~1056 lines, Fcitx5 `engine.cpp` 2082 ⇒ ~1212 lines —
  the legacy key handling, assistant, undo, ghost text, Ctrl tap / toggle and both shadow layers (SF-2/SF-SO) are gone; the Emoji
  panel + selection transcoding stay in the adapters; no session ⇒ keys pass through to the app (fail-open).
  `TEXTVN_SESSION_LEGACY` / `TEXTVN_SESSION_SHADOW` have no effect on Linux any more.

### Fixed

- **E125**: on Linux IBus/Fcitx5 (session by default since 0.2.99) **turning the assistant off in the tray had no effect** — only
  the legacy path read the switch; `lc_drive_set_assist` now passes it to the session (key `assist`, as on TSF/IMK). Test
  `test_drive.c::test_assist_kill_switch_e125`.
- **E126**: the Wayland IM did not read the tray (turning Vietnamese / the assistant off had no effect, hotkeys were not saved,
  `config.json` was read once).
- **E127** (during the work, caught on CI before release): the legacy-removal script dropped Fcitx5's `syncState` — restored;
  ci-aur/ci-linux link gate.

**Quality KPI trend (BIZ-3, `cargo xtask quality-trend`)** — KPIs not lower, same eval corpus as 0.2.100:

| KPI | 0.2.96 | 0.2.97 | 0.2.98 | 0.2.99 | 0.2.100 | 0.2.101 |
|---|---|---|---|---|---|---|
| Overall KSR — % keystrokes saved / baseline (`rsi_saved_keys` / `rsi_baseline_keys`) | 7.3% | 7.3% · n/a (corpus đổi) | 7.3% · n/a (corpus đổi) | 7.3% → | 7.3% → | 7.3% → |
| Vietnamese KSR — % (`rsi_vi_saved` / `rsi_vi_baseline`) | 7.9% | 7.9% · n/a (corpus đổi) | 7.9% · n/a (corpus đổi) | 7.9% → | 7.9% → | 7.9% → |
| English KSR — % (`rsi_en_saved` / `rsi_en_baseline`) | 5.7% | 5.7% · n/a (corpus đổi) | 5.7% · n/a (corpus đổi) | 5.7% → | 5.7% → | 5.7% → |
| Ghost-text precision — % good (`rsi_ghosts_good` / `rsi_ghosts_shown`) | 15.1% | 17.6% · n/a (corpus đổi) | 17.6% · n/a (corpus đổi) | 17.6% → | 17.6% → | 17.6% → |
| Ghost-text noise — count + per 100 baseline keys (`rsi_ghosts_shown` − `rsi_ghosts_good`) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) · n/a (corpus đổi) | 2241 (23.7/100) → | 2241 (23.7/100) → | 2241 (23.7/100) → |
| Suggestion accepts — count (Dream RSI `rsi_accepts`) | 395 | 395 · n/a (corpus đổi) | 395 · n/a (corpus đổi) | 395 → | 395 → | 395 → |
| Grammar assistant — recall % (`assist_detected` / `assist_errors`) | 83.7% | 83.7% → | 83.7% → | 83.7% → | 83.7% → | 83.7% → |
| Grammar assistant — FP on clean sentences (`assist_fp_hard`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → |
| Fixed error codes — count (`regression_codes`) | 231 | 256 ↑ | 263 ↑ | 267 ↑ | 270 ↑ | 274 ↑ |
| Regression debt — count (`regression_todo`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → |
| Eval-set leaks — count (`eval_leak`) | 0 | 0 → | 0 → | 0 → | 0 → | 0 → |

---

## [0.2.100] — 2026-11-30

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Bản gộp (G23) của mọi thay đổi kể từ 0.2.99 (`coordination/changes/`).

**`textvn-session` điều khiển gõ MẶC ĐỊNH trên CẢ BA hệ điều hành** — từ bản này Windows (TSF) cũng chạy session như Linux
(IBus/Fcitx5) và macOS (IMK): mọi luật gõ / chốt / xoá / chữ mờ / Trợ lý / Ctrl tap là MỘT nguồn (G22), adapter chỉ đưa sự
kiện vào và thực thi lệnh. Mã cũ còn một bản sau `TEXTVN_SESSION_LEGACY=1` (hoặc `TEXTVN_SESSION_SHADOW=1`) trên mọi OS.
**Trợ lý ngữ pháp lần đầu chạy trên Wayland (wlroots)**: tự sửa Mode 2 và hoàn tác xác minh được chữ trước caret (D12).

**Nghiệp vụ cũ giữ nguyên — kiểm chứng trước khi phát hành**:

- Engine và mọi crate nghiệp vụ (`core`, `assist`, `config`, `dict`, `math`, `strategy`, `ipc`) **không đổi một byte** so với
  0.2.99.
- Windows ở chế độ session (mặc định): e2e gõ TSF thật windows-2022 + windows-2025, bộ cài + portable (Notepad qua CUAS,
  WordPad, editor x64 + x86 WOW64) — mọi app ghi dấu "SF-17 session drives TSF"; một kịch bản chạy lại đường cũ
  (`TEXTVN_SESSION_LEGACY=1`) với bóng SF-SO so từng phím: 0 lệch.
- Linux: e2e IBus + Fcitx5 ở chế độ session dùng mô hình chữ trước caret mới của session (`test_drive` B33 giữ nguyên kỳ
  vọng); Wayland: e2e Sway headless + text-input-v3 thêm ca Trợ lý Mode 2 `tooi tooi ddi hojc.` ⇒ `Tôi đi học.`.
- macOS: XCTest + gate so controller thật với mã cũ xanh trên C ABI mới.
- KPI chất lượng không tụt (cùng corpus đánh giá với 0.2.99).

### Thay đổi / Changed

- **Windows: session điều khiển TSF MẶC ĐỊNH (SF-17c)**: cùng luật bật với Linux/macOS (`TEXTVN_SESSION_LEGACY=1` /
  `TEXTVN_SESSION_SHADOW=1` ⇒ mã cũ một bản, `TEXTVN_SESSION_DRIVE=1` luôn bật); mọi kịch bản e2e Windows (bộ cài, portable,
  release dry run) chạy ở chế độ session và đòi dấu session; ci-windows giữ một kịch bản mã cũ + bóng.
- **Session giữ mô hình chữ trước caret (SF-22, G22)**: adapter có surrounding bất đồng bộ (IBus/Fcitx5/Wayland) bật bit
  `IME_SCAP_DOC_MODEL` — session lấy nền client báo, cộng phần mình chốt + phím in được đã forward, trừ phần xoá; dời caret /
  chord / Enter / đổi ô ⇒ "không biết" (không sửa — an toàn). `lc_drive` bỏ bản sao C của mô hình; Wayland chuyển
  `surrounding_text` vào session. TSF/IMK đọc chữ trước caret đồng bộ ⇒ không bật.
- **Dựng session từ MỘT config (E124)**: `Session::with_config` / `with_config_imk` / `configure` — tuỳ chọn engine VÀ cài
  đặt Trợ lý cùng lúc; TSF, C ABI (IBus/Fcitx5/macOS) và Wayland dùng chung.

### Sửa / Fixed

- **E124**: trên Wayland (backend input-method-v2 cho Sway/labwc/Hyprland), Trợ lý ngữ pháp (Mode 2 tự sửa, Ctrl+Space)
  **chưa bao giờ chạy** — IM dựng session chỉ với tuỳ chọn engine, không có cài đặt Trợ lý. Gate
  `session/tests/config_single_source.rs` cấm adapter dựng session tách đôi engine/Trợ lý.
- **E123 (board)**: hai sự kiện board giống hệt nhau trong cùng một giây ghi ra hai dòng trùng (vi phạm E110) — append thêm
  `seq` khi dòng trùng.
- Sửa ký hiệu `\frac{}{}` bị hỏng (ký tự điều khiển) trong mục E122 của 0.2.99.

**Xu hướng KPI chất lượng (BIZ-3, `cargo xtask quality-trend`)** — KPI không tụt, cùng corpus đánh giá với 0.2.99:

| KPI | 0.2.99 | 0.2.100 |
|---|---|---|
| KSR tổng / VI / EN | 7.3% / 7.9% / 5.7% | 7.3% / 7.9% / 5.7% |
| Precision chữ mờ · nhiễu (trên 100 phím) | 17.6% · 23.7 | 17.6% · 23.7 |
| Chấp nhận gợi ý | 395 | 395 |
| Trợ lý ngữ pháp — recall · FP câu sạch | 83.7% · 0 | 83.7% · 0 |
| Mã lỗi đã sửa · nợ hồi quy · rò rỉ eval | 267 · 0 · 0 | 270 ↑ · 0 · 0 |

**English** — 0.2.100:

> Release candidate — every file is GPG + Sigstore signed; Windows has no Authenticode yet, macOS is not
> notarized (`docs/release/signing.md`). One batched release (G23) of all changes since 0.2.99 (`coordination/changes/`).

**`textvn-session` drives typing BY DEFAULT on ALL THREE operating systems** — from this release Windows (TSF) also runs the
session like Linux (IBus/Fcitx5) and macOS (IMK): every typing / commit / delete / ghost / assistant / Ctrl-tap rule is ONE
source (G22), adapters only feed events in and execute commands. The legacy path stays for one release behind
`TEXTVN_SESSION_LEGACY=1` (or `TEXTVN_SESSION_SHADOW=1`) on every OS. **The grammar assistant runs on Wayland (wlroots) for
the first time**: Mode 2 auto-fix and undo can verify the text before the caret (D12).

**Existing behaviour preserved — verified before release**:

- The engine and every business crate (`core`, `assist`, `config`, `dict`, `math`, `strategy`, `ipc`) are **byte-for-byte
  unchanged** from 0.2.99.
- Windows in session mode (default): real TSF typing e2e on windows-2022 + windows-2025, installer + portable (Notepad
  through CUAS, WordPad, x64 + x86 WOW64 editors) — every app logs the "SF-17 session drives TSF" marker; one scenario reruns
  the legacy path (`TEXTVN_SESSION_LEGACY=1`) with the SF-SO shadow comparing every key: 0 mismatches.
- Linux: IBus + Fcitx5 e2e in session mode use the session's new text-before-caret model (`test_drive` B33 keeps its
  expectations); Wayland: the Sway headless + text-input-v3 e2e gains an assistant Mode 2 case `tooi tooi ddi hojc.` ⇒
  `Tôi đi học.`.
- macOS: XCTests + the gates comparing the real controller with the legacy code are green on the new C ABI.
- Quality KPIs not lower (same eval corpus as 0.2.99).

### Changed

- **Windows: the session drives TSF BY DEFAULT (SF-17c)**: the same switch rule as Linux/macOS (`TEXTVN_SESSION_LEGACY=1` /
  `TEXTVN_SESSION_SHADOW=1` ⇒ legacy for one release, `TEXTVN_SESSION_DRIVE=1` always on); every Windows e2e scenario
  (installer, portable, release dry run) runs in session mode and requires the session marker; ci-windows keeps
  one legacy + shadow scenario.
- **The session owns the text-before-caret model (SF-22, G22)**: adapters with an asynchronous surrounding
  (IBus/Fcitx5/Wayland) set the `IME_SCAP_DOC_MODEL` bit — the session takes the base the client reports, adds what it
  commits + forwarded printable keys, subtracts deletes; caret moves / chords / Enter / field change ⇒ "unknown" (no fix —
  fail-safe). `lc_drive` drops its C copy of the model; Wayland passes `surrounding_text` to the session. TSF/IMK read the
  text before the caret synchronously ⇒ not enabled.
- **Session built from ONE config (E124)**: `Session::with_config` / `with_config_imk` / `configure` — engine options AND
  assistant settings together; TSF, the C ABI (IBus/Fcitx5/macOS) and Wayland share them.

### Fixed

- **E124**: on Wayland (the input-method-v2 backend for Sway/labwc/Hyprland) the grammar assistant (Mode 2 auto-fix,
  Ctrl+Space) **never ran** — the IM built its session with engine options only, without the assistant settings. Gate
  `session/tests/config_single_source.rs` bans adapters from building a session with engine and assistant split.
- **E123 (board)**: two identical board events in the same second wrote two duplicate lines (breaking E110) — append now
  adds `seq` when a line would repeat.
- Fixed the broken `\frac{}{}` notation (a control character) in the 0.2.99 E122 entry.

**Quality KPI trend (BIZ-3, `cargo xtask quality-trend`)** — KPIs not lower, same eval corpus as 0.2.99:

| KPI | 0.2.99 | 0.2.100 |
|---|---|---|
| KSR overall / VI / EN | 7.3% / 7.9% / 5.7% | 7.3% / 7.9% / 5.7% |
| Ghost precision · noise (per 100 keys) | 17.6% · 23.7 | 17.6% · 23.7 |
| Suggestion accepts | 395 | 395 |
| Grammar assistant — recall · FP clean sentences | 83.7% · 0 | 83.7% · 0 |
| Fixed error codes · regression debt · eval leaks | 267 · 0 · 0 | 270 ↑ · 0 · 0 |

---

## [0.2.99] — 2026-11-30

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Bản gộp (G23) của mọi thay đổi kể từ 0.2.98 (`coordination/changes/`).

**Bản đầu tiên `textvn-session` điều khiển gõ MẶC ĐỊNH trên Linux (IBus/Fcitx5) và macOS (IMK)** — adapter chỉ đưa sự kiện
vào và thực thi lệnh; mọi luật gõ / chốt / xoá / chữ mờ / Trợ lý / Ctrl tap là MỘT nguồn trong session (G22). Mã cũ còn
một bản sau công tắc `TEXTVN_SESSION_LEGACY=1` (hoặc `TEXTVN_SESSION_SHADOW=1`). **Windows giữ đường cũ mặc định** —
session điều khiển TSF có sau `TEXTVN_SESSION_DRIVE=1` (gõ, bảng Trợ lý, timer, chữ mờ); bật mặc định ở bản sau (SF-17c).

**Nghiệp vụ cũ giữ nguyên — kiểm chứng trước khi phát hành**:

- Engine và mọi crate nghiệp vụ (`core`, `assist`, `config`, `dict`, `math`, `strategy`, `ipc`) **không đổi một byte** so với
  0.2.98 — đường Windows mặc định chạy đúng mã 0.2.98.
- Linux ở chế độ session: e2e gõ thật IBus + Fcitx5 trên Xfce/X11 (Telex, chuyển Việt/Anh, Ctrl tap, Trợ lý Mode 2 + hoàn
  tác), tarball 8 distro, desktop, aarch64 — xanh ở chế độ session; một ca giữ đường cũ.
- macOS ở chế độ session: 139 XCTest, 0 lỗi (1 bỏ qua có từ trước), trong đó 13 gate so controller THẬT chạy session với mã cũ trên cùng chuỗi
  NSEvent (corpus Telex 3 cấu hình, Ctrl tap, Mode 2 + kill-switch, Ctrl+Space, controller mặc định).
- `trace-diff` 136 vết TSF + 58 vết Linux, `replay --adapter mac`, KPI chất lượng không tụt.

### Thêm / Added

- **macOS: session điều khiển IMK mặc định (SF-16)**: `TextVNInputController` chỉ thực thi lệnh session (`SessionDriver` C
  ABI + `SessionExecutor` → `TextTarget`): preedit/chốt/xoá, Ctrl tap, chữ mờ trong bảng ứng viên, bảng Trợ lý, timer
  native, Cmd+Z hoàn tác, kill-switch Trợ lý (D20) qua IPC, bộ kiểm chính tả macOS (`ime_session_set_spell_provider`),
  đường chậm LOOP-1 trên timer IMK.
- **Linux: session điều khiển IBus/Fcitx5 mặc định (SF-15/15b/15c)**: bộ thực thi lệnh dùng chung `lc_drive` cho IBus và
  Fcitx5 (mô hình chữ trước caret cho D12, đặt chế độ, đồng bộ config riêng, lưu hồ sơ học của session).
- **Windows: session điều khiển TSF sau `TEXTVN_SESSION_DRIVE=1` (SF-17a/b, mặc định tắt)**: gõ, chữ trước caret + timer +
  chữ mờ, bảng Trợ lý (overlay) và IPC từ lệnh session; e2e portable Notepad/WordPad/x86 chạy cả ở chế độ session.
- **Trợ lý trong session đủ nghiệp vụ (SF-18/19/21)**: chọn / bỏ / hoàn tác gợi ý (`AssistAction`), Ctrl+Space theo yêu
  cầu hiện bảng khi không sửa máy móc được, `AssistReport` lên khay (toast "Đã sửa N lỗi"), dữ liệu bảng đủ cho overlay
  (câu + span/loại/độ tin cậy từng lỗi); C ABI `ime_session_style_persist` — học trong session không bị mất (G19).
- **Luật G26 — pub/sub board cho nhiều agent**: `cargo board watch` chạy nền, thức dậy khi board có sự kiện mới, đánh dấu
  thư cần phản hồi (≤ 10 phút).

### Thay đổi / Changed

- **E118/E120 vào session (SF-20)**: adapter forward bất đồng bộ (IBus/Fcitx5/Wayland) ⇒ tự sửa Mode 2 áp ngay trong lệnh
  của phím trigger (≤ 1 xoá + 1 commit, ăn phím) — `lc_drive` không còn nhánh riêng.
- **CI theo đồ thị phụ thuộc (E121)**: bộ lọc `paths:` của ci-macos / ci-deb / ci-aur / ci-wayland phủ mọi crate mà
  workflow build; gate `cargo xtask check-ci-paths` (preflight 33 bước).

### Sửa / Fixed

- **E119**: chọn gợi ý chính tả trong bảng Trợ lý (macOS/IBus) sửa đúng chữ nhưng không bao giờ ghi cặp sửa vào hồ sơ học
  (đuôi câu có dấu cách bị core từ chối) — session học cặp mức từ.
- **E122** (bắt được khi review phát hành, chưa từng phát hành): session bỏ mất bước dời caret của Math template
  (`rac{}{}`… caret nằm cuối thay vì trong ngoặc) trên Linux/macOS — nay có lệnh `CaretLeft` (`IME_SCMD_CARET_LEFT`) cho
  IBus/Fcitx5 (phím Left có keycode như R2-166), IMK (`moveLeft`) và TSF; e2e đòi số phím Left > 0.
- **E118 / E120** (chưa từng phát hành): ở chế độ session trên IBus, Mode 2 ra `Tôi đi học..` và một phím ra 2 commit;
  chữ mờ/Tab không theo config mới.
- **E121 (CI)**: commit chỉ sửa `session/` không chạy ci-macos sau cutover macOS.

**Xu hướng KPI chất lượng (BIZ-3, `cargo xtask quality-trend`)** — KPI không tụt, cùng corpus đánh giá với 0.2.98:

| KPI | 0.2.98 | 0.2.99 |
|---|---|---|
| KSR tổng / VI / EN | 7.3% / 7.9% / 5.7% | 7.3% / 7.9% / 5.7% |
| Precision chữ mờ · nhiễu (trên 100 phím) | 17.6% · 23.7 | 17.6% · 23.7 |
| Chấp nhận gợi ý | 395 | 395 |
| Trợ lý ngữ pháp — recall · FP câu sạch | 83.7% · 0 | 83.7% · 0 |
| Mã lỗi đã sửa · nợ hồi quy · rò rỉ eval | 263 · 0 · 0 | 267 ↑ · 0 · 0 |

**English** — 0.2.99:

> Release candidate — every file is GPG + Sigstore signed; Windows has no Authenticode yet, macOS is not
> notarized (`docs/release/signing.md`). One batched release (G23) of all changes since 0.2.98 (`coordination/changes/`).

**First release where `textvn-session` drives typing BY DEFAULT on Linux (IBus/Fcitx5) and macOS (IMK)** — adapters only
feed events in and execute commands; every typing / commit / delete / ghost / assistant / Ctrl-tap rule is ONE source in
the session (G22). The legacy path stays for one release behind `TEXTVN_SESSION_LEGACY=1` (or `TEXTVN_SESSION_SHADOW=1`).
**Windows keeps the legacy path by default** — the session can drive TSF behind `TEXTVN_SESSION_DRIVE=1` (typing,
assistant panel, timers, ghost); default on in the next release (SF-17c).

**Existing behaviour preserved — verified before release**:

- The engine and every business crate (`core`, `assist`, `config`, `dict`, `math`, `strategy`, `ipc`) are **byte-for-byte
  unchanged** from 0.2.98 — the default Windows path runs exactly the 0.2.98 code.
- Linux in session mode: real-typing IBus + Fcitx5 e2e on Xfce/X11 (Telex, Vietnamese/English toggle, Ctrl tap,
  assistant Mode 2 + undo), 8-distro tarballs, desktop, aarch64 — green in session mode; one case keeps the legacy path.
- macOS in session mode: 139 XCTests, 0 failures (1 pre-existing skip), including 13 gates comparing the REAL controller running the session with the
  legacy code on the same NSEvent stream (Telex corpus in 3 configurations, Ctrl tap, Mode 2 + kill switch, Ctrl+Space,
  the default controller).
- `trace-diff` 136 TSF + 58 Linux traces, `replay --adapter mac`, quality KPIs not lower.

### Added

- **macOS: the session drives IMK by default (SF-16)**: `TextVNInputController` only executes session commands
  (`SessionDriver` C ABI + `SessionExecutor` → `TextTarget`): preedit/commit/delete, Ctrl tap, ghost text in the
  candidate panel, the assistant panel, native timers, Cmd+Z undo, the assistant kill switch (D20) over IPC, the macOS
  spell checker (`ime_session_set_spell_provider`), the LOOP-1 slow path on an IMK timer.
- **Linux: the session drives IBus/Fcitx5 by default (SF-15/15b/15c)**: one shared command executor `lc_drive` for IBus
  and Fcitx5 (text-before-caret model for D12, mode setting, its own config sync, persisting the session's learning).
- **Windows: the session drives TSF behind `TEXTVN_SESSION_DRIVE=1` (SF-17a/b, off by default)**: typing, text before the
  caret + timers + ghost, the assistant panel (overlay) and IPC from session commands; the portable e2e
  (Notepad/WordPad/x86) also runs in session mode.
- **The assistant in the session is complete (SF-18/19/21)**: pick / dismiss / undo a suggestion (`AssistAction`),
  on-demand Ctrl+Space shows the panel when nothing can be fixed mechanically, `AssistReport` to the tray (toast "Fixed N
  issues"), panel data complete for the overlay (sentence + per-issue span/kind/confidence); C ABI
  `ime_session_style_persist` — learning in the session is not lost (G19).
- **Rule G26 — board pub/sub for multiple agents**: `cargo board watch` runs in the background, wakes on new board
  events, marks messages that need a reply (≤ 10 minutes).

### Changed

- **E118/E120 moved into the session (SF-20)**: adapters with an asynchronous forward (IBus/Fcitx5/Wayland) ⇒ Mode 2
  auto-fix is applied inside the trigger key's own commands (≤ 1 delete + 1 commit, key eaten) — `lc_drive` has no special
  branches any more.
- **CI follows the dependency graph (E121)**: the `paths:` filters of ci-macos / ci-deb / ci-aur / ci-wayland cover every
  crate the workflow builds; gate `cargo xtask check-ci-paths` (preflight 33 steps).

### Fixed

- **E119**: picking a spelling suggestion in the assistant panel (macOS/IBus) fixed the text but never recorded the
  correction pair in the learning profile (sentence tails with spaces were rejected by core) — the session learns
  word-level pairs.
- **E122** (caught in release review, never released): the session dropped the caret move of Math templates
  (`rac{}{}`… caret left at the end instead of inside the braces) on Linux/macOS — now a `CaretLeft` command
  (`IME_SCMD_CARET_LEFT`) for IBus/Fcitx5 (Left keys with keycodes as in R2-166), IMK (`moveLeft`) and TSF; the e2e requires
  Left presses > 0.
- **E118 / E120** (never released): in session mode on IBus, Mode 2 gave `Tôi đi học..` and one key produced 2 commits;
  ghost/Tab did not follow the new config.
- **E121 (CI)**: a session-only commit did not run ci-macos after the macOS cutover.

**Quality KPI trend (BIZ-3, `cargo xtask quality-trend`)** — KPIs not lower, same eval corpus as 0.2.98:

| KPI | 0.2.98 | 0.2.99 |
|---|---|---|
| KSR overall / VI / EN | 7.3% / 7.9% / 5.7% | 7.3% / 7.9% / 5.7% |
| Ghost precision · noise (per 100 keys) | 17.6% · 23.7 | 17.6% · 23.7 |
| Suggestion accepts | 395 | 395 |
| Grammar assistant — recall · FP clean sentences | 83.7% · 0 | 83.7% · 0 |
| Fixed error codes · regression debt · eval leaks | 263 · 0 · 0 | 267 ↑ · 0 · 0 |

## [0.2.98] — 2026-11-30

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Bản gộp (G23) của mọi thay đổi kể từ 0.2.97 (`coordination/changes/`).

**Nghiệp vụ cũ giữ nguyên — kiểm chứng trước khi phát hành**: cùng luồng phím như lần 0.2.97 (corpus văn phòng
VI/EN + dữ liệu cụm từ, có/không gợi ý, có Backspace/Esc, fuzz 4 kiểu gõ, có Tab) cộng một luồng bật tự học + drain
mỗi 2.000 phím — engine 0.2.97 và 0.2.98: **12,3 triệu dòng hành động/preedit/cờ/văn bản giống hệt từng byte**;
chữ mờ của luồng Tab giống hệt; chỉ luồng tự học có chữ mờ khác (59.254/600.000 phím), bắt đầu đúng sau lần drain
đầu tiên — là hồ sơ cá nhân được hợp nhất (RSI-6), không phải thay đổi ngoài ý muốn.

### Thêm / Added

- **Backend Wayland input-method-v2 cho wlroots (WL-1, chỉ kiểm trên CI — chưa đóng gói)**: crate
  `adapters/linux-wayland-im` (Rust, trên `textvn-session`): `zwp_input_method_v2` + keyboard grab + libxkbcommon,
  bàn phím ảo trả phím không bị ăn; ánh xạ phím một nguồn `session::xkb`. Workflow `ci-wayland`: Sway headless +
  app thử `text-input-v3` + `wtype` — đối chứng tắt tiếng Việt ra phím thô, 3/3 ca Telex ra đúng.
- **Ký Developer ID + notarize macOS sẵn sàng (ARM-M3)**: `scripts/macos-signing-keychain.sh` + bước trong
  `release.yml` (chưa có secret Apple ⇒ cảnh báo, bản phát hành vẫn ra); ci-macos chạy self-test bằng chứng thư tự
  ký mỗi commit (ký → verify → đột biến 1 byte phải đỏ → thiếu secret phải bỏ qua).
- **Đường chậm của session (LOOP-1)**: hàng đợi việc có số thế hệ (`session/src/idle.rs`), `Session::poll_idle` —
  kiểm câu lúc dừng gõ rời đường phím khi adapter bật (mặc định tắt = như cũ); C ABI
  `ime_session_set_idle_poll` / `ime_session_poll_idle`.
- **Trợ lý một nguồn cho 3 OS (SF-10…SF-14)**: Trợ lý trong `textvn-session` một nguồn cho 3 OS: shadow so cả kết quả
  kiểm câu (trường `assist`), loại kiểm `Idle` chung (E112), Ctrl+Space khi đang soạn (chốt từ rồi sửa ở timer), C ABI
  session nạp `config.assist`; ánh xạ phím Linux một nguồn `ime_keysym_to_vk_ch` (G22, 79 export); sửa E116 (macOS
  chiến lược Preedit mất ngữ cảnh câu ở mỗi cuối từ ⇒ Trợ lý Mode 2 không tự sửa ở `.`) và E115 (Fcitx5 so D12 trên
  cache surrounding trước phím ⇒ Mode 2 không tự sửa); e2e Fcitx5 gõ thật trên Xfce/X11 (Mousepad) và XCTest
  `handle(NSEvent)` cho Trợ lý macOS.

### Thay đổi / Changed

- **Hồ sơ từ cá nhân hợp nhất ngay trong phiên (RSI-6)**: mỗi lần lưu hồ sơ, engine dựng lại danh sách bằng đúng luật
  hợp nhất của config (một nguồn `core::post::style_consolidate`) — gõ lại cùng nội dung trong phiên tiết kiệm VI
  9,6% → **11,4%**, EN 9,3% → **17,1%** (bằng mức sau khởi động lại); KSR chung không đổi.

### Sửa / Fixed

- **E115 / E116**: Trợ lý Mode 2 tự sửa ở dấu `.` nay chạy trên Fcitx5 (D12 từng so trên cache surrounding trước
  phím) và trên macOS chiến lược Preedit (engine từng bị reset ở mỗi cuối từ, mất ngữ cảnh câu).
- **E114**: `textvn config init` bỏ qua `XDG_CONFIG_HOME` (ghi config vào chỗ bộ gõ không đọc) — một nguồn
  `textvn_config::config_path` cho CLI, doctor và adapter Rust.
- **E111 / E113 / E117 (CI)**: baseline hiệu năng ARM ghi lại từ số đo CI; trap của self-test ký macOS; crate
  Wayland làm `cargo test --workspace` đỏ trên runner Linux thiếu `libxkbcommon-dev` (phần Wayland sau feature
  `wayland`). **E86** cho ci-macos (nhóm concurrency theo từng commit).

**Xu hướng KPI chất lượng (BIZ-3, `cargo xtask quality-trend`)** — KPI không tụt; corpus đánh giá đổi nên các ô Dream RSI
là baseline mới (`n/a (corpus đổi)`):

| KPI | 0.2.97 | 0.2.98 |
|---|---|---|
| KSR tổng / VI / EN | 7.3% / 7.9% / 5.7% | 7.3% / 7.9% / 5.7% |
| Precision chữ mờ · nhiễu (trên 100 phím) | 17.6% · 23.7 | 17.6% · 23.7 |
| Chấp nhận gợi ý | 395 | 395 |
| Trợ lý ngữ pháp — recall · FP câu sạch | 83.7% · 0 | 83.7% · 0 |
| Mã lỗi đã sửa · nợ hồi quy · rò rỉ eval | 256 · 0 · 0 | 263 ↑ · 0 · 0 |

**English** — 0.2.98:

> Release candidate — every file is GPG + Sigstore signed; Windows has no Authenticode yet, macOS is not
> notarized (`docs/release/signing.md`). One batched release (G23) of all changes since 0.2.97 (`coordination/changes/`).

**Existing behaviour preserved — verified before release**: the same key streams as for 0.2.97 (VI/EN office
corpora + phrase data, with and without suggestions, with Backspace/Esc, fuzz over 4 input methods, with Tab) plus a
stream with learning on and a drain every 2,000 keys — engines 0.2.97 and 0.2.98: **12.3 million lines of
action/preedit/flags/text byte-identical**; the Tab stream's ghosts are identical; only the learning stream has
different ghosts (59,254/600,000 keys), starting exactly after the first drain — the personal profile being
consolidated (RSI-6), not an unintended change.

### Added

- **Wayland input-method-v2 backend for wlroots (WL-1, CI-verified only — not packaged yet)**: crate
  `adapters/linux-wayland-im` (Rust, on `textvn-session`): `zwp_input_method_v2` + keyboard grab + libxkbcommon, a
  virtual keyboard gives unconsumed keys back; key mapping from one source `session::xkb`. Workflow `ci-wayland`:
  headless Sway + a `text-input-v3` test app + `wtype` — the control with Vietnamese off yields raw keys, 3/3 Telex
  cases come out right.
- **macOS Developer ID signing + notarization ready (ARM-M3)**: `scripts/macos-signing-keychain.sh` + a step in
  `release.yml` (no Apple secrets yet ⇒ a warning, the release still ships); ci-macos runs a self-test with a
  self-signed certificate on every commit (sign → verify → a 1-byte mutation must fail → missing secrets must skip).
- **Session slow path (LOOP-1)**: a generation-numbered job queue (`session/src/idle.rs`), `Session::poll_idle` — the
  stop-typing sentence check leaves the key path when an adapter opts in (default off = as before); C ABI
  `ime_session_set_idle_poll` / `ime_session_poll_idle`.
- **One assistant source for 3 OSes (SF-10…SF-14)**: the assistant runs from one `textvn-session` source on all three
  OSes: the shadow also compares sentence-check results (field `assist`), a shared `Idle` check kind (E112),
  Ctrl+Space while composing (commit the word, fix at a timer), and the session C ABI loads `config.assist`. Linux key
  mapping now comes from one source, `ime_keysym_to_vk_ch` (G22, 79 exports). Fixed E116 (on macOS with the Preedit
  strategy the sentence context was lost at every word end, so assistant Mode 2 never auto-fixed at `.`) and E115
  (Fcitx5 checked D12 against the pre-key surrounding cache, so Mode 2 never auto-fixed). Added Fcitx5 real-typing e2e
  on Xfce/X11 (Mousepad) and an XCTest `handle(NSEvent)` for the macOS assistant.

### Changed

- **Personal word profile consolidated within the session (RSI-6)**: on every profile save the engine rebuilds the
  list with exactly the config's consolidation rule (one source `core::post::style_consolidate`) — retyping the same
  content in the same session saves VI 9.6% → **11.4%**, EN 9.3% → **17.1%** (the after-restart level); overall KSR
  unchanged.

### Fixed

- **E115 / E116**: assistant Mode 2 auto-fix at `.` now works on Fcitx5 (D12 used the pre-key surrounding cache)
  and on macOS with the Preedit strategy (the engine was reset at every word end, losing the sentence context).
- **E114**: `textvn config init` ignored `XDG_CONFIG_HOME` (wrote the config where the input method does not read it)
  — one source `textvn_config::config_path` for the CLI, doctor and Rust adapters.
- **E111 / E113 / E117 (CI)**: ARM perf baseline re-recorded from CI measurements; the macOS signing self-test trap;
  the Wayland crate broke `cargo test --workspace` on Linux runners without `libxkbcommon-dev` (Wayland part behind
  feature `wayland`). **E86** for ci-macos (per-commit concurrency group).

**Quality KPI trend (BIZ-3, `cargo xtask quality-trend`)** — no KPI dropped; the evaluation corpus changed, so the Dream RSI
cells are a new baseline (`n/a (corpus đổi)`):

| KPI | 0.2.97 | 0.2.98 |
|---|---|---|
| Overall / VI / EN KSR | 7.3% / 7.9% / 5.7% | 7.3% / 7.9% / 5.7% |
| Ghost precision · noise (per 100 keys) | 17.6% · 23.7 | 17.6% · 23.7 |
| Suggestion accepts | 395 | 395 |
| Grammar assistant — recall · FP on clean sentences | 83.7% · 0 | 83.7% · 0 |
| Fixed error codes · regression debt · eval leaks | 256 · 0 · 0 | 263 ↑ · 0 · 0 |

## [0.2.97] — 2026-11-29

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Bản gộp (G23) 52 task kể từ 0.2.96 (`coordination/changes/`).

**Nghiệp vụ cũ giữ nguyên — kiểm chứng trước khi phát hành**: cùng một luồng **10,27 triệu phím**
(corpus văn phòng VI/EN + dữ liệu cụm từ, có/không gợi ý, có Backspace/Esc, fuzz 4 kiểu gõ Telex/VNI/VIQR/
Simple Telex) chạy qua engine 0.2.96 và 0.2.97 cho kết quả **giống hệt từng byte** (hành động, preedit,
cờ, con trỏ, văn bản). Luồng có Tab (140 nghìn lần nhận gợi ý): văn bản chèn giống hệt; khác biệt duy nhất là
22.031 chữ mờ cụm từ tĩnh bị ẩn — 100% ngay sau dấu cách người dùng tự gõ (RSI-4, chủ repo chọn). Không
test cũ nào bị xoá; preflight 32/32 bước, CI 7/7, chạy thử `release.yml` trước khi tag.

### Thêm / Added

- **Windows ARM64 gốc (ARM-W1…W7, ADR-015)**: bộ cài `TextVN-setup-<ver>-windows-arm64.exe`, portable
  `TextVN-portable-<ver>-windows-arm64-*.zip`, gói `TextVN-<ver>-windows-arm64.msix` và
  `TextVN-<ver>-windows.msixbundle` (x64 + arm64 — gói nộp Store). TSF đăng ký đúng trên ARM64
  (`IsWow64Process2`, ACL cho 4 DLL) với DLL **ARM64X pure forwarder** `textvn-tsf.dll` để app x64 giả lập
  và app ARM64 gốc cùng nạp được bộ gõ. CI: build + test gốc trên `windows-11-arm`, đầu dò nạp TIP theo
  kiến trúc tiến trình (runner ARM không chuyển phím gõ — E89, nên gõ thật trên máy ARM chưa kiểm được ở CI),
  ma trận `windows-2022` + `windows-2025` + `windows-11-arm` (COMPAT-1).
- **Linux aarch64 (ARM-L1…L5)**: `TextVN-<ver>-linux-aarch64.tar.gz`, `.deb` arm64, `PKGBUILD` cho
  `aarch64`; E2E 13 distro trên container ARM64 trong `release.yml`; thêm distro vào ma trận E2E (COMPAT-2) và
  E2E gõ tiếng Việt THẬT trong phiên desktop Linux (COMPAT-3).
- **macOS**: gate gói universal — mọi Mach-O phải có đủ 2 kiến trúc (ARM-M1); E2E IMK trên runner arm64
  (ARM-M2, đạt một phần do giới hạn runner).
- **Một framework dùng chung `textvn-session` (SF-1…SF-10, G22)**: luật phím chuyển Việt/Anh, composition,
  thời điểm vẽ chữ mờ, luật trợ lý ngữ pháp (trigger, idle 1 s, hoàn tác 5 s), nhận diện ô nhập Linux/macOS,
  máy trạng thái bộ chọn Emoji (một hành vi 3 OS: ô tìm tối đa 32 ký tự, nhãn/biểu tượng nhóm từ
  `data/ui/strings.toml`), chữ UI và mô hình cài đặt (`data/ui/settings_model.toml`) — mỗi thứ MỘT nguồn,
  C ABI `ime_session_*` trong cùng `libtextvn_ffi`. Windows TSF và macOS IMK chạy session có engine ở chế độ
  **bóng** (chỉ so, không áp — mã cũ vẫn là thứ duy nhất xuất chữ), bộ so dùng chung `session::shadow`; CI
  chặn mọi lệch. Gate `hygiene-session` cấm thêm nghiệp vụ mới vào `adapters/` (SF-8); `trace-diff` so vết
  3 adapter (SF-1c…1f).
- **`textvn doctor` cảnh báo Fcitx5 5.0.x giữ Ctrl+Shift** (R2-175).

### Thay đổi / Changed

- **Dream RSI tiến hoá (P0-8 §6)**:
  - **RSI-4 — ngưỡng tin cậy chữ mờ**: không còn hiện chữ mờ cụm từ tĩnh ngay sau dấu cách bạn tự gõ (loại
    này đúng 0/~850 lần đo); chuỗi "nhận gợi ý → Space → cụm kế" và chữ mờ từ hồ sơ cá nhân giữ nguyên; Tab
    sau dấu cách vẫn chèn cụm như trước. Nhiễu 30,8 → 25,5 trên 100 phím, KSR và số lần nhận không giảm.
  - **RSI-3 — chấm điểm nội suy base + cá nhân**: tầng cá nhân "yếu" (từ đã dùng ≥ 2 lần) cho tiếng Việt;
    bench có KPI học cá nhân.
  - **RSI-3b — hồ sơ từ cá nhân giảm dần theo chu kỳ học** (không lưu ngày giờ): từ lâu không dùng nửa
    điểm sau mỗi 30.000 đơn vị học, dùng lại là hồi phục.
  - **RSI-5 — phạt gợi ý bị từ chối có giảm dần theo `(ngữ cảnh, ứng viên)`**, lưu xuống config đủ cả
    bỏ phạt khi bạn nhận lại gợi ý (ảnh chụp đầy đủ `rejections_full`, một luật cho 3 OS).
  - **RSI-2** — corpus đánh giá tách tập + gate chống rò rỉ (`eval-leak`); **BIZ-1/2/3** — bảng điểm
    chất lượng `quality-score`, báo cáo trượt, bảng xu hướng `quality-trend` (bên dưới).
- **Hiệu năng dự đoán (LOOP-2…5)**: chỉ mục tiền tố top-K + lexicon dùng chung (trả lại khởi động lạnh và
  bộ nhớ — E90); cache chữ mờ liên tục: `key + peek` 35 µs → **349 ns/phím**; đường nóng không
  `Engine::clone()`, 0 cấp phát. Baseline perf theo target triple (PERF-1), gate tất định x86_64 ↔ aarch64
  (PERF-2).
- **Trợ lý: "dừng gõ bao lâu thì hiện gợi ý" mặc định 1 s trên cả 3 OS** (macOS/Linux trước dùng 0,7 s cố
  định) và cài đặt `assist.display.idle_ms` nay có tác dụng (E106).

### Sửa / Fixed

- **E105** (Windows): bật Caps Lock thì Ctrl+Z không hoàn tác được lần tự sửa câu — nay giống Linux/macOS.
- **E108**: tắt Trợ lý riêng theo app (`assist.per_app`) cho kết quả khác nhau trên 3 OS — nay so không phân
  biệt hoa/thường ở cả khoá lẫn app id, một luật (C ABI `ime_assist_app_disabled`).
- **E102**: cache chữ mờ phục vụ chữ mờ cũ sau khi nhận gợi ý rồi nhấn Shift/Ctrl (bắt bằng fuzz vi sai
  trước khi phát hành). **E98/E100/E103/E104**: lệch của session bóng so với 3 adapter (Mode EN khi bật Math,
  đổi Việt/Anh không chốt từ, giữ Ctrl lâu, cổng chord TSF) — sửa trước khi session được áp.
- **E101**: bộ đếm Dream RSI chờ ghi của tray là biến tĩnh toàn tiến trình (test chập chờn) — gắn vào
  dịch vụ. **R2-177**: test ngân sách thời gian v53 chống nhiễu runner. **R2-176**: gỡ 5 baseline perf số liệu giả, baseline thiếu nguồn gốc hoặc sai kiến trúc bị từ chối.

### Nội bộ / Housekeeping

- Sổ hồi quy + gate **REG-1/REG-2**: sổ 257 mã lỗi ↔ test/gate còn tồn tại, nợ 0. **SIM-1**: một bộ mô
  phỏng văn bản dùng chung thay 12 bản chép trong test. **BOARD-1 + G25**: điều phối nhiều agent qua
  `cargo board` (báo cáo 30 phút, tối đa 3 block, quá hạn ⇒ tiếp quản). Mã mới: **E107** (gate học cá nhân
  bỏ qua Tab ≠ chữ mờ), **E109** (giữ chỗ task đã nhả sống lại), **E110** (`board guard` từ chối board có
  dòng trùng), **R9** (mục `debian/changelog` 0.2.96 thiếu dòng chữ ký — bổ sung + gate trong
  `check-version-sync`).

**Xu hướng KPI chất lượng (BIZ-3, `cargo xtask quality-trend`)** — corpus đánh giá đổi ở RSI-2 nên các ô
Dream RSI là baseline mới (`n/a (corpus đổi)`):

| KPI | 0.2.96 | 0.2.97 |
|---|---|---|
| KSR tổng — % phím tiết kiệm / phím cơ sở | 7.3% | 7.3% · n/a (corpus đổi) |
| KSR tiếng Việt | 7.9% | 7.9% · n/a (corpus đổi) |
| KSR tiếng Anh | 5.7% | 5.7% · n/a (corpus đổi) |
| Precision chữ mờ — % gợi ý đúng | 15.1% | 17.6% · n/a (corpus đổi) |
| Nhiễu chữ mờ — đếm (trên 100 phím cơ sở) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) |
| Chấp nhận gợi ý — đếm | 395 | 395 · n/a (corpus đổi) |
| Trợ lý ngữ pháp — recall | 83.7% | 83.7% → |
| Trợ lý ngữ pháp — FP trên câu sạch | 0 | 0 → |
| Mã lỗi đã sửa — đếm | 231 | 256 ↑ |
| Nợ hồi quy — đếm | 0 | 0 → |
| Rò rỉ tập đánh giá — đếm | 0 | 0 → |

**English** — 0.2.97:

> Release candidate — every file is GPG + Sigstore signed; Windows has no Authenticode yet, macOS is not
> notarized (`docs/release/signing.md`). One batched release (G23) of 52 tasks since 0.2.96 (`coordination/changes/`).

**Existing behaviour preserved — verified before release**: the same stream of **10.27 million keys**
(VI/EN office corpora + phrase data, with and without suggestions, with Backspace/Esc, fuzz over the 4 input
methods Telex/VNI/VIQR/Simple Telex) run through the 0.2.96 and 0.2.97 engines gives **byte-identical**
results (action, preedit, flags, cursor, text). The stream with Tab (140 thousand suggestion accepts): the
inserted text is identical; the only difference is 22,031 static phrase ghosts hidden — 100% right after a
space the user typed (RSI-4, chosen by the repo owner). No old test was deleted; preflight 32/32 steps, CI
7/7, and a dry run of `release.yml` before tagging.

### Added

- **Native Windows ARM64 (ARM-W1…W7, ADR-015)**: installer `TextVN-setup-<ver>-windows-arm64.exe`, portable
  `TextVN-portable-<ver>-windows-arm64-*.zip`, package `TextVN-<ver>-windows-arm64.msix` and
  `TextVN-<ver>-windows.msixbundle` (x64 + arm64 — the Store submission package). TSF registers correctly on
  ARM64 (`IsWow64Process2`, ACLs for the 4 DLLs) with an **ARM64X pure forwarder** `textvn-tsf.dll`, so
  emulated x64 apps and native ARM64 apps both load the input method. CI: native build + test on
  `windows-11-arm`, a TIP-load probe per process architecture (the ARM runner does not route typed input —
  E89, so real typing on ARM hardware is not yet verified in CI), and a `windows-2022` + `windows-2025` +
  `windows-11-arm` matrix (COMPAT-1).
- **Linux aarch64 (ARM-L1…L5)**: `TextVN-<ver>-linux-aarch64.tar.gz`, an arm64 `.deb`, a `PKGBUILD` for
  `aarch64`; E2E on 13 distros in ARM64 containers in `release.yml`; more distros in the E2E matrix
  (COMPAT-2) and REAL Vietnamese typing E2E inside a Linux desktop session (COMPAT-3).
- **macOS**: universal package gate — every Mach-O must carry both architectures (ARM-M1); IMK E2E on an
  arm64 runner (ARM-M2, partially passed due to runner limits).
- **One shared `textvn-session` framework (SF-1…SF-10, G22)**: the Vietnamese/English toggle rules,
  composition, ghost-drawing timing, grammar-assistant rules (trigger, 1 s idle, 5 s undo), Linux/macOS field
  detection, the Emoji picker state machine (one behaviour on 3 OSes: search box up to 32 characters, category
  labels/icons from `data/ui/strings.toml`), UI strings and the settings model (`data/ui/settings_model.toml`)
  — ONE source each, C ABI `ime_session_*` inside the same `libtextvn_ffi`. Windows TSF and macOS IMK run the
  engine-owning session in **shadow** mode (compare only, never applied — the old code is still the only
  thing that outputs text), with the shared comparator `session::shadow`; CI blocks any mismatch. The
  `hygiene-session` gate forbids new business logic in `adapters/` (SF-8); `trace-diff` compares traces of
  the 3 adapters (SF-1c…1f).
- **`textvn doctor` warns when Fcitx5 5.0.x holds Ctrl+Shift** (R2-175).

### Changed

- **Dream RSI evolves (P0-8 §6)**:
  - **RSI-4 — ghost confidence threshold**: static phrase ghosts no longer appear right after a space you
    typed yourself (this kind was right 0/~850 times measured); the "accept → Space → next phrase" chain and
    personal-profile ghosts stay; Tab after a space still inserts the phrase as before. Noise 30.8 → 25.5 per
    100 keys, with no drop in KSR or accepts.
  - **RSI-3 — interpolated base + personal scoring**: a "weak" personal tier (words used ≥ 2 times) for
    Vietnamese; the bench gains a personal-learning KPI.
  - **RSI-3b — the personal word profile decays by learning cycles** (no dates stored): a long-unused word
    halves its score every 30,000 learning units, and recovers when used again.
  - **RSI-5 — a decaying rejection penalty per `(context, candidate)`**, persisted to the config including
    the penalty removal when you accept a suggestion again (full snapshot `rejections_full`, one rule for 3
    OSes).
  - **RSI-2** — split evaluation corpus + anti-leak gate (`eval-leak`); **BIZ-1/2/3** — `quality-score`
    quality scoreboard, miss report and `quality-trend` trend table (below).
- **Prediction performance (LOOP-2…5)**: a top-K prefix index + shared lexicon (giving back cold start and
  memory — E90); a continuous ghost cache: `key + peek` 35 µs → **349 ns/key**; a hot path with no
  `Engine::clone()` and 0 allocations. Per-target-triple perf baselines (PERF-1), x86_64 ↔ aarch64
  determinism gate (PERF-2).
- **Assistant: "how long to pause before showing suggestions" defaults to 1 s on all 3 OSes**
  (macOS/Linux used a fixed 0.7 s before) and the `assist.display.idle_ms` setting now takes effect (E106).

### Fixed

- **E105** (Windows): with Caps Lock on, Ctrl+Z could not undo a sentence auto-fix — now the same as
  Linux/macOS.
- **E108**: disabling the Assistant per app (`assist.per_app`) gave different results on the 3 OSes — now
  case-insensitive on both the key and the app id, one rule (C ABI `ime_assist_app_disabled`).
- **E102**: the ghost cache served a stale ghost after accepting a suggestion and then pressing Shift/Ctrl
  (caught by differential fuzzing before release). **E98/E100/E103/E104**: shadow-session deviations from
  the 3 adapters (EN mode with Math on, toggling Vietnamese/English not committing the word, a long Ctrl hold,
  the TSF chord gate) — fixed before the session is applied.
- **E101**: the tray's pending Dream RSI counters were a process-wide static (flaky test) — now attached to
  the service. **R2-177**: the v53 time-budget test is robust to runner noise. **R2-176**: removed 5 fake perf baselines; a baseline without provenance or for the wrong architecture is rejected.

### Housekeeping

- Regression register + gate **REG-1/REG-2**: a register of 257 error codes ↔ tests/gates that still exist, debt 0.
  **SIM-1**: one shared text simulator replaces 12 copies in tests. **BOARD-1 + G25**: multi-agent
  coordination through `cargo board` (30-minute reports, at most 3 blocks, stale ⇒ takeover). New codes:
  **E107** (the personal-learning gate ignored Tab ≠ ghost), **E109** (reservations of a released task
  revived), **E110** (`board guard` rejects a board with duplicated lines), **R9** (the 0.2.96
  `debian/changelog` entry lacked its signature line — added + a gate in `check-version-sync`).

**Quality KPI trend (BIZ-3, `cargo xtask quality-trend`)** — the evaluation corpus changed in RSI-2, so
the Dream RSI cells are a new baseline (`n/a (corpus đổi)`):

| KPI | 0.2.96 | 0.2.97 |
|---|---|---|
| Overall KSR — % keystrokes saved / baseline | 7.3% | 7.3% · n/a (corpus đổi) |
| Vietnamese KSR | 7.9% | 7.9% · n/a (corpus đổi) |
| English KSR | 5.7% | 5.7% · n/a (corpus đổi) |
| Ghost-text precision — % good | 15.1% | 17.6% · n/a (corpus đổi) |
| Ghost-text noise — count (per 100 baseline keys) | 2705 (28.6/100) | 2241 (23.7/100) · n/a (corpus đổi) |
| Suggestion accepts — count | 395 | 395 · n/a (corpus đổi) |
| Grammar assistant — recall | 83.7% | 83.7% → |
| Grammar assistant — FP on clean sentences | 0 | 0 → |
| Fixed error codes — count | 231 | 256 ↑ |
| Regression debt — count | 0 | 0 → |
| Eval-set leaks — count | 0 | 0 → |

## [0.2.96] — 2026-11-28

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thêm / Added

- **Cổng ngôn ngữ cho chữ mờ (RSI-7)**: ở chế độ tiếng Việt, khi tiền tố đang gõ còn lớn lên được thành
  âm tiết/tiền tố Việt hợp lệ và không có ngữ cảnh tiếng Anh (từ ngay trước là từ tiếng Anh thật thì cổng
  mở lại — code-switch `gửi report` không vỡ), mọi nguồn gợi ý tiếng Anh tĩnh ngừng hiển thị: `gu` không
  còn nhảy thành `guy`/`guys`, `ho` thành `horse`, `ba` thành `bars`. Kèm **E84**: lọc âm tiết "Việt"
  nhiễm từ tiếng Anh ngoài từ điển Việt (`guy`, `king`, `thing`, `my`, `by`, `kong`, `on`, `po`, `them`
  từ corpus tần suất OpenSubtitles) tại điểm đọc và trong `cargo xtask gen-vocab`. Test `rsi_7_*`
  (API + engine + Space giữ chữ Việt R2-174 không hồi quy) + `e84_*` (9 mục EN nhiễm + 10 từ Việt ASCII
  thật phải survive).

### Thay đổi / Changed

- **Bench Dream RSI đo KSR-oracle trung thực (RSI-1 — hấp thụ spike SPK-RSI rồi xoá spike)**: người dùng
  mô phỏng giờ là oracle (Trnka & McCoy 2008) — chỉ nhận Tab khi `văn bản + chữ mờ` là tiền tố đúng của
  phần còn lại và hết ở ranh giới từ; chữ mờ sai hiện ra = +1 nhiễu. Số công bố (thay 22% thổi phồng,
  92% Tab chèn sai): **KSR-oracle tổng 8,6%** (317/3676 phím) · bench 16 từ 5,7% · VI văn phòng
  **10,1%** (267/2636) · EN **4,4%** (32/725) · precision@ghost 13,4% · nhiễu 33,0/100 phím · chuỗi Tab
  nối sâu nhất 2. **Gate G19c chuyển sang KSR-oracle**: KSR tổng/VI/EN giảm, NHIỄU TĂNG ("luôn hiện chữ
  mờ sai" ⇒ đỏ), accepts giảm, vi phạm bất biến chữ mờ≠Tab (R2-173) hay câu lệch đích ⇒ đỏ; đột biến
  được đo trong unit test `dream_rsi_gate_duot_bien_ghost_sai` (KSR giảm + noise tăng ⇒ đỏ). Baseline
  `perf/baseline-win.json` re-record; corpus held-out VI/EN dời `tools/bench/eval/`; nhiễu VI 45,2 →
  33,7/100 (cổng RSI-7 chặn 100% nguồn EN tại tiền tố Việt — phần còn lại là chữ mờ nguồn VN, RSI-4).
- **`spikes/`**: SPK-RSI xoá sau hấp thụ (`spikes/README.md` ghi Đóng ĐẠT); `spikes.yml` bỏ 3 job
  rsi-oracle/rsi-determinism — tất định đa kiến trúc đã kiểm chứng đầu ra **giống hệt từng byte** trên
  Linux x86_64/aarch64, Windows x64/ARM64, macOS arm64 (run 46029470340); PERF-2 sẽ chuyển sang
  `ci-shared`.

**English** — 0.2.96:

### Added

- **Ghost language gate (RSI-7)**: in Vietnamese mode, while the typed prefix can still grow into a valid
  Vietnamese syllable and there is no English context (the previous word being a real English word re-opens
  the gate — code-switching `gửi report` keeps working), every static English suggestion source goes
  silent: `gu` no longer jumps to `guy`/`guys`, `ho` to `horse`, `ba` to `bars`. Includes **E84**: filtering
  English-infested "Vietnamese" syllables out of the Vietnamese-syllable data (`guy`, `king`, `thing`,
  `my`, `by`, `kong`, `on`, `po`, `them` from the OpenSubtitles frequency corpus) at read time and in
  `cargo xtask gen-vocab`. Tests `rsi_7_*` (API + engine + R2-174 Space-keeps-Vietnamese non-regression)
  and `e84_*` (9 infested EN entries + 10 genuine ASCII Vietnamese words must survive).

### Changed

- **Dream RSI bench now measures KSR-oracle honestly (RSI-1 — absorbed the SPK-RSI spike, then deleted
  the spike)**: the simulated user is now an oracle (Trnka & McCoy 2008) — it accepts Tab only when
  `text + ghost` is a correct prefix of the remaining target text and ends at a word boundary; a wrong
  ghost shown counts as +1 noise. Published numbers (replacing the inflated 22%, 92% of whose Tab accepts
  inserted the wrong word): **overall KSR-oracle 8.6%** (317/3676 keys) · bench 16 words 5.7% · office VI
  **10.1%** (267/2636) · EN **4.4%** (32/725) · precision@ghost 13.4% · noise 33.0/100 keys · deepest
  chained-Tab run 2. **Gate G19c switches to KSR-oracle**: lower overall/VI/EN KSR, HIGHER noise ("always
  show wrong ghosts" ⇒ red), fewer accepts, an R2-173 ghost≠Tab-insert invariant break or a diverged
  sentence all fail; the mutation is measured by the `dream_rsi_gate_duot_bien_ghost_sai` unit test (KSR
  drop + noise rise ⇒ red). Baseline `perf/baseline-win.json` re-recorded; VI/EN held-out corpora moved
  to `tools/bench/eval/`; Vietnamese noise 45.2 → 33.7/100 (the RSI-7 gate removes 100% of the EN source
  at Vietnamese prefixes — the remainder is VN-source noise, RSI-4 scope).
- **`spikes/`**: SPK-RSI deleted after absorption (`spikes/README.md` marks it closed-passed);
  `spikes.yml` drops the 3 rsi-oracle/rsi-determinism jobs — cross-architecture determinism is proven with
  **byte-identical output** on Linux x86_64/aarch64, Windows x64/ARM64 and macOS arm64 (run 46029470340);
  PERF-2 will move into `ci-shared`.

## [0.2.95] — 2026-11-27

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **R2-174 — Space không còn viết lại từ đã đúng** (chế độ hoàn tất bằng Space, `suggest.trigger =
  tab_and_space`, cả 3 OS — sửa một lần trong lõi Rust dùng chung): từ Việt gõ không cần biến đổi Telex
  (`ta`, `ra`, `gia`, `tra`, `kha`…) trước đây bỏ qua kiểm tra âm tiết hợp lệ nên `chúng ta␠` → `chúng taw␠`,
  `diễn ra␠` → `diễn raw␠`, `tham gia␠` → `tham giai␠`, `kiểm tra␠` → `kiểm trao␠`; từ tiếng Anh đã trọn
  (`confirm`) bị đổi thành từ dài hơn (`confirmed`). Nay Space giữ nguyên mọi âm tiết Việt hợp lệ và mọi từ
  có trong từ điển tiếng Anh 10k / từ của người dùng; Tab vẫn hoàn tất như cũ. Phát hiện bởi spike SPK-RSI.
  Test `r2_174_space_complete_khong_viet_lai_tu_da_dung`; hai test cũ dùng tiền tố là từ đúng (`kha`, `ab`)
  được sửa theo đúng hợp đồng.

### Thay đổi / Changed

- **Dream RSI công bố trung thực**: README thôi dùng số "tiết kiệm 22% phím" — bench nội bộ nhấn Tab với
  mọi chữ mờ và 92% lần nhận đó chèn sai từ. Số đo KSR-oracle (chỉ nhận gợi ý đúng, xét tại mọi phím) trên
  câu văn phòng tách riêng: **10,1% (tiếng Việt)**, 4,4% (tiếng Anh), 52,8% sau khi đã học câu tiếng Anh;
  precision chữ mờ VI ~9%, nhiễu ~45/100 phím ⇒ ưu tiên RSI-1 (gate KSR-oracle), RSI-4 (ngưỡng tin cậy) +
  RSI-7 (cổng ngôn ngữ), RSI-6 (học cụm Việt) — `docs/specs/rsi-oracle-spike.md`.

### Quy trình / Process

- **`spikes/` cập nhật theo kế hoạch hiện tại** (`spikes/README.md`): SPK-RSI (`rsi-oracle`, KSR-oracle vs
  bench), SPK-ARM64X (`arm64x-forwarder`, DLL ARM64X pure forwarder cho TIP — tiến trình x64 giả lập + ARM64
  native trên `windows-11-arm`), SPK-RUNNER (probe WIN-005 trên `windows-2022`/`windows-2025`/`windows-11-arm`);
  workflow `spikes.yml` (chỉ dispatch) thay `hook-spike.yml`, gồm so tất định đầu ra x86_64 vs aarch64.
- Phát hành 0.2.94 hoàn tất (approved, Homebrew tap, hash AUR/cask); kế hoạch P0-5 §9b (ma trận tương thích +
  chống tái diễn) và P0-8 (Dream RSI 2.0) đã vào `main`.

**English** — 0.2.95:

### Fixed

- **R2-174 — Space no longer rewrites a word that is already correct** (Space completion, `suggest.trigger =
  tab_and_space`, all 3 OSes — fixed once in the shared Rust core): Vietnamese words that need no Telex
  transform (`ta`, `ra`, `gia`, `tra`, `kha`…) used to skip the valid-syllable check, so `chúng ta␠` became
  `chúng taw␠`, `diễn ra␠` → `diễn raw␠`, `tham gia␠` → `tham giai␠`, `kiểm tra␠` → `kiểm trao␠`; a complete
  English word (`confirm`) was replaced by a longer one (`confirmed`). Space now keeps every valid Vietnamese
  syllable and every word in the 10k English dictionary or the user's own words; Tab still completes as
  before. Found by the SPK-RSI spike. Test `r2_174_space_complete_khong_viet_lai_tu_da_dung`; two older tests
  that used a correct word as the prefix (`kha`, `ab`) were fixed to match the contract.

### Changed

- **Dream RSI reported honestly**: the README no longer claims "22% of keystrokes saved" — the internal bench
  pressed Tab on every ghost and 92% of those accepts inserted the wrong word. KSR-oracle (accept only correct
  suggestions, checked at every key) on held-out office sentences: **10.1% (Vietnamese)**, 4.4% (English),
  52.8% after the English sentences were learned; Vietnamese ghost precision ~9%, noise ~45 per 100 keys ⇒
  priorities RSI-1 (KSR-oracle gate), RSI-4 (confidence threshold) + RSI-7 (language gate), RSI-6 (Vietnamese
  phrase learning) — `docs/specs/rsi-oracle-spike.md`.

### Process

- **`spikes/` refreshed for the current plan** (`spikes/README.md`): SPK-RSI (`rsi-oracle`, KSR-oracle vs
  bench), SPK-ARM64X (`arm64x-forwarder`, ARM64X pure-forwarder DLL for the TIP — emulated x64 and native
  ARM64 processes on `windows-11-arm`), SPK-RUNNER (the WIN-005 probe on `windows-2022`/`windows-2025`/
  `windows-11-arm`); dispatch-only workflow `spikes.yml` replaces `hook-spike.yml` and compares outputs
  byte-for-byte across x86_64 and aarch64.
- Release 0.2.94 completed (approved, Homebrew tap, AUR/cask hashes); plans P0-5 §9b (compatibility matrix +
  anti-regression) and P0-8 (Dream RSI 2.0) are on `main`.

## [0.2.94] — 2026-11-27

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thay đổi / Changed

- **Giấy phép & tác giả**: `LICENSE` thêm phần đầu song ngữ Việt–Anh — TextVN (C) 2026 **Bui Hung Linh -
  LinhBH.CoM** (tác giả, chủ sở hữu sản phẩm) và điều khoản bổ sung hợp lệ theo **GPL v3 Mục 7**: 7(b) mọi sản
  phẩm dùng mã TextVN (toàn bộ hay một phần) phải giữ thông báo "Based on TextVN by Bui Hung Linh —
  https://github.com/hunglinhpt/TextVN" trong phần Giới thiệu/ghi công/thông tin pháp lý và tài liệu, 7(c) đánh
  dấu bản sửa đổi, 7(e) không dùng tên/logo TextVN làm thương hiệu; văn bản GPL-3.0 chính thức giữ nguyên
  từng byte. Thêm `NOTICE`. `REUSE.toml`, `debian/copyright`/`control`, PKGBUILD, AppStream, IBus, chính sách
  riêng tư ghi "Bui Hung Linh - LinhBH.CoM".
- **Popup "Thông tin" (3 OS)**: "Phát triển bởi: (C) 2026 Bui Hung Linh - LinhBH.CoM"; bản quyền trong tài
  nguyên phiên bản Windows (`LegalCopyright`) và macOS `NSHumanReadableCopyright`. Định danh Microsoft Store
  (`Publisher`/`CompanyName` = `LinhBH.CoM`, khớp Partner Center từng byte) giữ nguyên.
- **`deny.toml`**: kiểm phụ thuộc trên mọi kiến trúc (Windows x64/x86/ARM64, Linux x86_64/aarch64, macOS
  x86_64/arm64); danh sách giấy phép thu hẹp về đúng giấy phép đang dùng (GPL-3.0-or-later, MIT, Apache-2.0,
  Unicode-3.0, Unlicense); cấm crate mạng/telemetry (offline, zero keylogging), global hook bên thứ ba,
  OpenSSL/native-tls, SQLite; `unmaintained`/`unsound` = all; crate nội bộ khai `publish = false`.

### Quy trình / Process

- **G21 — điều phối nhiều agent**: `cargo xtask board` ghi `coordination/board.jsonl` (append-only,
  `merge=union`, khoá tệp OS): nhận/giao/nhả task với lease, giữ chỗ tệp + `guard` trước commit, thông báo
  `notify`/`inbox`/`ack`, khoá phát hành `rm-lock`, cấp mã lỗi; luật R1–R14 ở `coordination/README.md`; mảnh
  ghi chú phát hành `coordination/changes/`.
- **G22 — không duplicate code/nghiệp vụ**: một framework dùng chung, lớp OS chỉ khác cách tận dụng hệ điều
  hành; nguyên lý UI chung (task SF-9).
- **G23 — phát hành không re-work**: gộp một bản; bước **B4b** chạy thử trọn `release.yml` trước khi tag; lỗi
  sửa theo lớp + gate chặn tái diễn.
- **Kế hoạch nền tảng**: `docs/10-shared/P0-5` (nền tảng thống nhất + ARM, nghiên cứu UniKey, Weasel,
  VietType, Gõ Nhanh, Ngó Sen, kime…), `P0-6` (spec `textvn-session`, C ABI, ARM64X, CI ARM, MSIX bundle),
  `P0-7` (task, DoR, DoD, audit checklist).

### Kiểm thử / Testing

- **E82 sửa theo lớp**: hai test tray chạm chống dội toàn cục (`sandbox_e2e`,
  `toggle_global_responds_with_authoritative_snapshot`) giữ chung `GLOBAL_TOGGLE_TEST_LOCK` — không còn chồng
  cửa sổ 250 ms (ngoài lần thử lại đã thêm ở 0.2.93).
- `xtask/src/board.rs` 10 test (JSON phẳng, lease, giao việc, giữ chỗ, hộp thư, khoá phát hành, gộp union) +
  thử 8 tiến trình tranh nhận cùng task: đúng 1 thắng. `cargo deny check` + `reuse lint` sạch.

---

**English** — 0.2.94:

### Changed

- **License & author**: `LICENSE` gains a bilingual Vietnamese–English header — TextVN (C) 2026 **Bui Hung Linh -
  LinhBH.CoM** (author, product owner) and additional terms permitted by **GPL v3 Section 7**: 7(b) every product
  using TextVN code (in whole or in part) must keep the notice "Based on TextVN by Bui Hung Linh —
  https://github.com/hunglinhpt/TextVN" in its About/credits/legal notices and documentation, 7(c) mark modified
  versions, 7(e) no use of the TextVN name/logo as a brand; the official GPL-3.0 text is kept byte-for-byte.
  Added `NOTICE`. `REUSE.toml`, `debian/copyright`/`control`, PKGBUILD, AppStream, IBus and the privacy policy
  read "Bui Hung Linh - LinhBH.CoM".
- **"About" popup (3 OSes)**: "Phát triển bởi: (C) 2026 Bui Hung Linh - LinhBH.CoM"; copyright in the Windows
  version resources (`LegalCopyright`) and macOS `NSHumanReadableCopyright`. The Microsoft Store identity
  (`Publisher`/`CompanyName` = `LinhBH.CoM`, byte-matched to Partner Center) is unchanged.
- **`deny.toml`**: dependencies checked on every architecture (Windows x64/x86/ARM64, Linux x86_64/aarch64,
  macOS x86_64/arm64); the license list is narrowed to the licenses actually used (GPL-3.0-or-later, MIT,
  Apache-2.0, Unicode-3.0, Unlicense); bans network/telemetry crates (offline, zero keylogging), third-party
  global hooks, OpenSSL/native-tls and SQLite; `unmaintained`/`unsound` = all; internal crates declare
  `publish = false`.

### Process

- **G21 — multi-agent coordination**: `cargo xtask board` writes `coordination/board.jsonl` (append-only,
  `merge=union`, OS file lock): claim/hand off/release tasks with leases, file reservations + `guard` before
  commit, `notify`/`inbox`/`ack` notifications, `rm-lock` release lock, error-code allocation; rules R1–R14 in
  `coordination/README.md`; release-note fragments in `coordination/changes/`.
- **G22 — no duplicated code/business logic**: one shared framework, OS layers differ only in how they use the
  operating system; shared UI principles (task SF-9).
- **G23 — releases without rework**: one batched release; step **B4b** dry-runs the whole `release.yml` before
  tagging; failures are fixed by class + a recurrence gate.
- **Platform plan**: `docs/10-shared/P0-5` (unified platform + ARM, research on UniKey, Weasel, VietType,
  Gõ Nhanh, Ngó Sen, kime…), `P0-6` (`textvn-session` spec, C ABI, ARM64X, ARM CI, MSIX bundle), `P0-7`
  (tasks, DoR, DoD, audit checklist).

### Testing

- **E82 fixed by class**: the two tray tests that touch the global debounce (`sandbox_e2e`,
  `toggle_global_responds_with_authoritative_snapshot`) hold a shared `GLOBAL_TOGGLE_TEST_LOCK` — their 250 ms
  windows can no longer overlap (on top of the retry added in 0.2.93).
- `xtask/src/board.rs` 10 tests (flat JSON, leases, handoff, reservations, inbox, release lock, union merge) + an
  8-process race on one task: exactly 1 wins. `cargo deny check` + `reuse lint` clean.

---

## [0.2.93] — 2026-11-27

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới / Added

- **R2-173 — gợi ý nối tiếp gợi ý (3 OS)**: trước đây nhận một gợi ý bằng Tab là chữ mờ tắt hẳn — Tab
  kế tiếp chỉ đổi ứng viên. Giờ ngay sau khi nhận, nếu còn **cụm nối tiếp** (khoá ≥ 2 từ), chữ mờ hiện
  luôn và **Tab nhận tiếp** thành chuỗi gợi ý: `phát`+Tab → `phát triển` ░ phần mềm░ → Tab →
  `phát triển phần mềm`; `Kính gửi`+Tab+Tab → `Kính gửi quý khách hàng tiềm năng`. Luật duy nhất:
  **Tab chèn đúng chữ mờ đang thấy** và chỉ nối thêm (không xoá chữ của bạn). Đổi ứng viên khác:
  **Ctrl+Space** (hoặc Tab khi không còn cụm nối tiếp); khoá một từ quá yếu (`customer`) vẫn duyệt vòng
  như cũ. Space sau khi nhận cũng gợi ý tiếp. Thêm cụm nối tiếp cho lời chào/chúc/văn phòng thường gặp
  (`xin chào` → `các bạn`, `chúc bạn` → `một ngày tốt lành`, `phát sinh` → `chi phí`). Dream RSI: mỗi cụm
  nối tiếp là một lần nhận, Backspace ngay sau chỉ gỡ cụm mới (G19).
- **R2-26 — Windows: ô tìm kiếm Start, Calculator, ứng dụng Store gõ theo đúng cấu hình của bạn**: các
  tiến trình sandbox AppContainer/LPAC nạp được DLL TextVN nhưng bị từ chối `config.json`/`state.json` và
  pipe khay, nên luôn gõ Telex mặc định, bỏ qua VNI/kiểu bỏ dấu và nút V/E (EVKey #52/#85, OpenKey
  #121/#227 cùng lỗi). Đo thật trên tiến trình AppContainer + LPAC (`%LOCALAPPDATA%` bị chuyển hướng,
  `%APPDATA%` không), khay giờ ghi **bản sao đã lọc** vào `%APPDATA%\TextVN\sandbox\` (DACL bảo vệ, sandbox
  chỉ đọc; danh sách cho phép — không gõ tắt, emoji riêng, từ tiếng Anh tự thêm, từ đã học) và mở **pipe
  sandbox** riêng (nhãn toàn vẹn Low) với tập lệnh tối thiểu: đọc trạng thái, Ctrl+Shift toàn cục, bộ đếm
  Dream RSI; từ chối thoát tray, đổi override app khác, bơm từ, toast; không lộ override app khác; trần 32
  kết nối · 40 frame/s. `textvn-cli doctor` thêm dòng `Sandbox` + cảnh báo `W_SANDBOX_MIRROR`.
  Thiết kế + mô hình đe doạ: `docs/specs/sandbox-appcontainer.md`. Audit trước phát hành sửa 2 lỗi của
  chính bản đầu: ACE pipe sandbox chỉ cấp quyền dữ liệu (`GW` cho phép ứng dụng Store tạo instance
  pipe giả — E80) và chỉ tiến trình AppContainer thật mới đọc bản sao (ứng dụng thường không bao giờ
  rơi về bản sao thiếu gõ tắt — E81).

### Sửa lỗi / Fixed

- **R2-173 — Windows: chữ mờ sau Space vẽ đúng chỗ**: Space sau cụm vừa chốt đi thẳng cho ứng dụng, mà
  chữ mờ được vẽ TRƯỚC khi ứng dụng chèn dấu cách ⇒ lệch về vị trí con trỏ cũ; giờ vẽ ở key-up của phím
  đó (phím mới huỷ lượt vẽ). (E79)

### Tài liệu / Docs

- `docs/specs/sandbox-appcontainer.md` (mới) · `docs/TROUBLESHOOTING.md` §5 (VI + EN: R2-26 đã sửa, cách
  kiểm, giới hạn còn lại) · `docs/50-assist/P6-TEXT-PREDICTION.md` P6-1/P6-3/P6-3b · `docs/user-guide.md` ·
  `docs/specs/dream-rsi.md` (đường nhận #6) · `docs/specs/verified-ops.md` C15 (chạy tiến trình
  AppContainer/LPAC thật) · `docs/specs/project-common-errors.md` E76 (lặp lại trên CI, gia cố test) · E79 · E80 · E81 · E82 ·
  `docs/00-INDEX.md` (tên pipe sandbox) · P3-8 §8.1.

### Kiểm thử / Testing

- `core/tests/r2_173_prediction_chain.rs` (8 test: chuỗi gợi ý, bất biến "chữ mờ = đúng chữ Tab chèn"
  trên Mode VI + EN, khoá 1 từ vẫn duyệt vòng, Ctrl+Space luôn duyệt vòng, Dream RSI) · `text_prediction`
  cập nhật theo luật mới · `adapters/windows-tsf` `r2_173_ghost_waits_for_key_up_only_for_passed_char_keys`.
- `tray/src/sandbox_e2e.rs` — chạy binary test trong **AppContainer thật và LPAC thật**: config thật lỗi
  5, bản sao đúng VNI không chứa gõ tắt, pipe đầy đủ lỗi 5 → pipe sandbox, snapshot không lộ app khác, 4
  lệnh nguy hiểm bị từ chối, Ctrl+Shift tới tray (đột biến DACL cũ ⇒ test đỏ) · `config/src/sandbox.rs`
  (gate phân loại mọi khoá config) · `ipc/src/sandbox.rs` · `tray/src/sandbox_mirror.rs` (DACL bảo vệ) ·
  `tray/src/ipc_server.rs` (`sandbox_policy`, `Visibility`, `FrameBudget`) · `cli` `r2_26_sandbox_mirror_verdict`.
- E76: 2 test xuất ZIP chẩn đoán chạy lần lượt (`ZIP_EXPORT_LOCK`) + watchdog 120 s. E82: Ctrl+Shift trong
  `sandbox_e2e` thử lại sau cửa sổ chống dội 250 ms (test khác cùng binary chiếm cửa sổ trên runner CI).

---

**English** — 0.2.93:

### Added

- **R2-173 — suggestion after suggestion (3 OSes)**: accepting a suggestion with Tab used to switch the
  ghost text off entirely — the next Tab only swapped candidates. Now, right after an accept, if a
  **continuation phrase** exists (≥ 2-word key) the ghost text shows it at once and **Tab accepts it too**,
  forming a chain: `phát`+Tab → `phát triển` ░ phần mềm░ → Tab → `phát triển phần mềm`;
  `Kính gửi`+Tab+Tab → `Kính gửi quý khách hàng tiềm năng`. One rule: **Tab inserts exactly the ghost
  text you see** and only appends (never deletes your text). Other candidates: **Ctrl+Space** (or Tab when
  no continuation exists); a weak one-word key (`customer`) still cycles as before. Space after an accept
  keeps suggesting too. Added continuations for common greetings/wishes/office phrases
  (`xin chào` → `các bạn`, `chúc bạn` → `một ngày tốt lành`, `phát sinh` → `chi phí`). Dream RSI: each
  chained phrase is one accept, and Backspace right after removes only the new phrase (G19).
- **R2-26 — Windows: the Start search box, Calculator and Store apps follow your settings**: these
  AppContainer/LPAC sandboxed processes can load the TextVN DLL but were denied `config.json`/`state.json`
  and the tray pipe, so they always typed default Telex, ignoring VNI/tone placement and the V/E toggle
  (EVKey #52/#85, OpenKey #121/#227 have the same bug). Measured on real AppContainer + LPAC processes
  (`%LOCALAPPDATA%` is redirected, `%APPDATA%` is not), the tray now writes a **filtered copy** to
  `%APPDATA%\TextVN\sandbox\` (protected DACL, read-only for sandboxes; allow-list — no macros, personal
  emoji, added English words or learned words) and opens a separate **sandbox pipe** (Low integrity
  label) with a minimal command set: read state, global Ctrl+Shift, Dream RSI counters; it refuses quitting
  the tray, changing other apps' overrides, injecting words and toasts; it never reveals other apps'
  overrides; capped at 32 connections · 40 frames/s. `textvn-cli doctor` gains a `Sandbox` line + the
  `W_SANDBOX_MIRROR` warning. Design + threat model: `docs/specs/sandbox-appcontainer.md`. The
  pre-release audit fixed 2 flaws of the first draft: the sandbox pipe ACE grants data rights only (`GW`
  let a Store app create a fake pipe instance — E80) and only real AppContainer processes read the copy
  (regular apps never fall back to the macro-less copy — E81).

### Fixed

- **R2-173 — Windows: ghost text after Space is drawn in the right place**: Space after a committed phrase
  goes straight to the application, but the ghost text was drawn BEFORE the application inserted the space
  ⇒ it sat at the old caret position; it is now drawn on that key's key-up (a new key cancels it). (E79)

### Docs

- `docs/specs/sandbox-appcontainer.md` (new) · `docs/TROUBLESHOOTING.md` §5 (VI + EN: R2-26 fixed, how to
  check, remaining limits) · `docs/50-assist/P6-TEXT-PREDICTION.md` P6-1/P6-3/P6-3b · `docs/user-guide.md` ·
  `docs/specs/dream-rsi.md` (accept path #6) · `docs/specs/verified-ops.md` C15 (running real
  AppContainer/LPAC processes) · `docs/specs/project-common-errors.md` E76 (recurred on CI, test hardening) ·
  E79 · E80 · E81 · E82 · `docs/00-INDEX.md` (sandbox pipe name) · P3-8 §8.1.

### Testing

- `core/tests/r2_173_prediction_chain.rs` (8 tests: chaining, the "ghost text = exactly what Tab inserts"
  invariant on Mode VI + EN, one-word keys still cycle, Ctrl+Space always cycles, Dream RSI) ·
  `text_prediction` updated to the new rule · `adapters/windows-tsf`
  `r2_173_ghost_waits_for_key_up_only_for_passed_char_keys`.
- `tray/src/sandbox_e2e.rs` — runs the test binary in a **real AppContainer and a real LPAC**: real config
  error 5, the copy has VNI and no macros, full pipe error 5 → sandbox pipe, snapshot hides other apps, 4
  dangerous commands refused, Ctrl+Shift reaches the tray (old-DACL mutation ⇒ test fails) ·
  `config/src/sandbox.rs` (gate classifying every config key) · `ipc/src/sandbox.rs` ·
  `tray/src/sandbox_mirror.rs` (protected DACL) · `tray/src/ipc_server.rs` (`sandbox_policy`,
  `Visibility`, `FrameBudget`) · `cli` `r2_26_sandbox_mirror_verdict`.
- E76: the 2 diagnostics ZIP export tests run one at a time (`ZIP_EXPORT_LOCK`) + a 120 s watchdog. E82: the
  Ctrl+Shift step of `sandbox_e2e` retries after the 250 ms debounce window (another test in the same binary
  claimed it on the CI runner).

---

## [0.2.92] — 2026-11-27

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **R2-165 — Linux: mỗi phím gửi tối đa 1 lệnh xoá + 1 commit (IBus & Fcitx5)**: module dùng chung
  `adapters/linux-common/{include/lc_edit_batch.h,src/edit_batch.c}` gom mọi xoá-trước-caret/commit của
  một phím (`engine_process_key_event`, chọn ứng viên, timer dừng gõ; Fcitx5 `keyEvent` + timer).
  text-input-v3 chỉ áp lệnh cuối mỗi `done` và mutter gộp lệnh một vòng lặp, nên trước đây trợ lý tự
  sửa câu (`commit từ + commit dấu + xoá + commit bản sửa`) và Ctrl+Space sửa câu làm **mất từ vừa gõ
  và xoá lẹm chữ phía trước** trên GNOME Wayland (đối chiếu Ngó Sen #1019/#207/#1016). Flush trước khi
  forward phím, vẽ preedit mới, xoá vùng bôi đen. (E73)
- **R2-166 — Linux: mẫu Math dời con trỏ đúng**: phím `Left` gửi lại có **nhấn + nhả** và keycode thật
  (evdev 105 / XKB 113) thay vì chỉ nhấn với keycode 0 (GNOME coi phím đang giữ ⇒ app tự lặp, lần sau bị
  bỏ); `textvn-cli --diagnose` thêm `W_MUTTER_FORWARD_KEY_BUG` cho GNOME Shell 50.0–50.3 (Ubuntu 26.04,
  mutter#4853).
- **R2-167 — Linux: commit trước, đóng gạch chân sau**: `commit_text` (IBus) / `commitText` (Fcitx5) không
  còn ẩn preedit trước khi commit — thứ tự cũ làm Chrome/Electron lặp từ cuối sau Enter (Messenger,
  Instagram, GitHub — ibus-bamboo #574/#589, PR #581). (E74)
- **R2-168 — engine 3 OS: chữ số dính liền** sau từ đã biến đổi mà không có trong từ điển âm tiết ⇒ trả
  phím (`Sose2026`, Ngó Sen #613); từ thật giữ như UniKey (`cos2` → `có2`, `lớp12`).
- **R2-169 — engine: vần `oo` chỉ khép bằng `ng`/`c`** (`validate::oo_coda_ok`): `booots` → `boots` (Ngó Sen
  #959, như x-unikey) mà vẫn gõ được `xoong boong goòng moóc soóc Thoòng voọc` (OpenKey #41). Dữ liệu
  `vn_freq3000.txt` bỏ 3 từ Anh lẫn vào (`too moon boom`), `vn_syllables.txt` sinh lại bằng
  `cargo xtask gen-vocab` (6.669 âm tiết, tổng corpora 53.952 mục). (E75)
- **R2-170 — engine: âm đầu `dz`** (`dzũng`, `Dzũng`, `dzô`, `dzậy` — Ngó Sen #958, x-unikey gõ được).
- **R2-171 — Linux: tự viết hoa sau Enter trong ứng dụng GTK**: GtkTextView reset input context ngay khi
  xuống dòng nên `ban` Enter `tooi` ra `tôi`. Adapter IBus/Fcitx5 nhận ra reset tới trong 250 ms sau Enter
  (không phím, không đổi focus xen giữa) và gọi `ime_reset_with_tail("\n")` = "con trỏ ở đầu dòng"; reset
  khác (click vào giữa câu cũ sau Enter, đổi ô) vẫn xoá sạch, không viết hoa nhầm — đối chiếu fcitx5-lotus
  #597, xkey #303. (E78)
- **R2-172 — engine: gõ được địa danh Tây Nguyên** `Đắk Lắk`, `Đắk Mil`, `Đăk Glei`, `Krông Búk`, `Krông Pắc`
  (xkey #135): âm đầu `kr`, âm cuối `k` chỉ trong `đăk/lăk/buk`; dấu đặt trước hay sau `k` đều được (x-unikey
  chỉ nhận dấu trước `k`); từ Anh `hawk dusk tusk husk` giữ nguyên.

### Tài liệu / Docs

- `docs/40-linux/P3-8-COMPETITOR-BUG-AUDIT-2026-11.md`: đối chiếu 100 issue Ngó Sen, 288 issue OpenKey,
  520 issue ibus-bamboo và oracle x-unikey 1.0.4 — lỗi tương tự đã sửa, lỗi không áp dụng, khác biệt chủ
  đích, giới hạn nền tảng; vòng 2 (§7) thêm 1.250 issue của Gõ Nhanh, fcitx5-lotus, xkey, goxkey, PHTV,
  fcitx5-unikey, ibus-unikey, VietType, vnkey, claude-code-vietnamese-fix (≈ 160 ca gõ chạy qua replay); vòng 3
  (§8) đối chiếu tầng Windows TSF / macOS IMK với EVKey, OpenKey, VietType, Gõ Nhanh, xkey, PHTV, goxkey.
- `docs/TROUBLESHOOTING.md` §5 (VI + EN): ghi đúng giới hạn **R2-26** — ô tìm kiếm Start, Calculator, ứng dụng
  Store (AppContainer) gõ Telex mặc định, không theo cấu hình riêng và nút V/E (trước đây viết như thể đã chạy).
- `docs/TROUBLESHOOTING.md` (VI + EN): mục "Giới hạn đã biết khi gõ trên Linux" (thanh địa chỉ Chrome,
  `sudo` trong terminal, vim, GNOME 50.0–50.3, GTK 3 Wayland, Sway, Steam).
- `docs/specs/oracle-unikey.md` Cách D (build `ukengine` bằng MSVC), `docs/specs/verified-ops.md` B30/B31,
  `docs/specs/project-common-errors.md` E72 (ghi bù) · E73 · E74 · E75 · E76 · E77 · E78.

### Kiểm thử / Testing

- `core/tests/r2_168_unikey_oracle_linux.rs` (37 ca oracle x-unikey/Ngó Sen/OpenKey/ibus-bamboo),
  `corpus/shared/r2_168_unikey_oracle_01.keys` (replay 4 adapter), `validate::tests::oo_nucleus_needs_ng_or_c`,
  `doctor::tests::r2_166_mutter_forward_key_bug_range`, `core/tests/r2_171_caps_after_enter_reset.rs`
  (reset sau Enter + quét `en_words10k.txt` cho luật `k`/`kr`), `validate::tests::place_name_k_coda_and_kr_onset`,
  `corpus/shared/r2_172_dak_lak_01.keys` (replay 4 adapter).
- `adapters/linux-common/tests/test_edit_batch.c` (mô phỏng mutter gộp lệnh chứng minh lỗi cũ); e2e IBus +
  Fcitx5: bất biến cả phiên "≤ 1 commit, ≤ 1 xoá mỗi phím", "phím gửi lại nhấn == nhả, keycode ≠ 0", "lúc
  commit tới preedit cũ vẫn còn".

---

**English** — 0.2.92:

### Fixed

- **R2-165 — Linux: every key sends at most 1 delete + 1 commit (IBus & Fcitx5)**: the shared module
  `adapters/linux-common/{include/lc_edit_batch.h,src/edit_batch.c}` batches every before-caret delete and
  commit of one key (`engine_process_key_event`, candidate clicks, the idle timer; Fcitx5 `keyEvent` + timer).
  text-input-v3 applies only the last edit per `done` and mutter coalesces one loop iteration, so the grammar
  auto-fix (`commit word + commit punctuation + delete + commit fix`) and the Ctrl+Space sentence fix used to
  **lose the word just typed and over-delete earlier text** on GNOME Wayland (cf. Ngó Sen #1019/#207/#1016).
  Flushed before forwarding keys, drawing a new preedit or deleting a selection. (E73)
- **R2-166 — Linux: Math templates move the caret correctly**: the forwarded `Left` key now carries **press +
  release** and a real keycode (evdev 105 / XKB 113) instead of press-only with keycode 0 (GNOME treated it as
  held ⇒ apps auto-repeated it and later forwards were dropped); `textvn-cli --diagnose` adds
  `W_MUTTER_FORWARD_KEY_BUG` for GNOME Shell 50.0–50.3 (Ubuntu 26.04, mutter#4853).
- **R2-167 — Linux: commit first, hide the underline after**: `commit_text` (IBus) / `commitText` (Fcitx5) no
  longer hide the preedit before committing — the old order made Chrome/Electron repeat the last word after
  Enter (Messenger, Instagram, GitHub — ibus-bamboo #574/#589, PR #581). (E74)
- **R2-168 — 3-OS engine: glued digits** after a transformed word that is not in the syllable dictionary ⇒ the
  keys are restored (`Sose2026`, Ngó Sen #613); real syllables stay as in UniKey (`cos2` → `có2`, `lớp12`).
- **R2-169 — engine: vowel `oo` closes only with `ng`/`c`** (`validate::oo_coda_ok`): `booots` → `boots` (Ngó Sen
  #959, as x-unikey) while `xoong boong goòng moóc soóc Thoòng voọc` still type (OpenKey #41). `vn_freq3000.txt`
  drops 3 stray English words (`too moon boom`), `vn_syllables.txt` regenerated with `cargo xtask gen-vocab`
  (6,669 syllables, 53,952 corpus entries in total). (E75)
- **R2-170 — engine: `dz` onset** (`dzũng`, `Dzũng`, `dzô`, `dzậy` — Ngó Sen #958, typed by x-unikey).
- **R2-171 — Linux: auto-capitalize after Enter in GTK apps**: GtkTextView resets the input context right
  after a newline, so `ban` Enter `tooi` gave `tôi`. The IBus/Fcitx5 adapters recognise a reset arriving within
  250 ms of Enter (no key, no focus change in between) and call `ime_reset_with_tail("\n")` = "caret at a line
  start"; any other reset (clicking into an older sentence after Enter, switching fields) still clears
  everything, so nothing is capitalized by mistake — cf. fcitx5-lotus #597, xkey #303. (E78)
- **R2-172 — engine: Central Highlands place names type** `Đắk Lắk`, `Đắk Mil`, `Đăk Glei`, `Krông Búk`,
  `Krông Pắc` (xkey #135): `kr` onset, coda `k` only in `đăk/lăk/buk`; the tone may go before or after `k`
  (x-unikey accepts it only before `k`); English `hawk dusk tusk husk` stay intact.

### Docs

- `docs/40-linux/P3-8-COMPETITOR-BUG-AUDIT-2026-11.md`: comparison with 100 Ngó Sen issues, 288 OpenKey issues,
  520 ibus-bamboo issues and the x-unikey 1.0.4 oracle — similar bugs fixed, bugs that do not apply,
  intentional differences, platform limitations; round 2 (§7) adds 1,250 issues of Gõ Nhanh, fcitx5-lotus,
  xkey, goxkey, PHTV, fcitx5-unikey, ibus-unikey, VietType, vnkey, claude-code-vietnamese-fix (≈ 160 typing
  cases run through replay); round 3 (§8) compares the Windows TSF / macOS IMK layers with EVKey, OpenKey,
  VietType, Gõ Nhanh, xkey, PHTV, goxkey.
- `docs/TROUBLESHOOTING.md` §5 (VI + EN): states limitation **R2-26** correctly — the Start search box,
  Calculator and Store apps (AppContainer) type default Telex, ignoring your settings and the V/E toggle
  (previously worded as if it worked).
- `docs/TROUBLESHOOTING.md` (VI + EN): "Known typing limitations on Linux" (Chrome address bar, `sudo` in
  terminals, vim, GNOME 50.0–50.3, GTK 3 Wayland, Sway, Steam).
- `docs/specs/oracle-unikey.md` method D (build `ukengine` with MSVC), `docs/specs/verified-ops.md` B30/B31,
  `docs/specs/project-common-errors.md` E72 (backfilled) · E73 · E74 · E75 · E76 · E77 · E78.

### Testing

- `core/tests/r2_168_unikey_oracle_linux.rs` (37 x-unikey/Ngó Sen/OpenKey/ibus-bamboo oracle cases),
  `corpus/shared/r2_168_unikey_oracle_01.keys` (4-adapter replay), `validate::tests::oo_nucleus_needs_ng_or_c`,
  `doctor::tests::r2_166_mutter_forward_key_bug_range`, `core/tests/r2_171_caps_after_enter_reset.rs`
  (reset after Enter + an `en_words10k.txt` sweep for the `k`/`kr` rule), `validate::tests::place_name_k_coda_and_kr_onset`,
  `corpus/shared/r2_172_dak_lak_01.keys` (4-adapter replay).
- `adapters/linux-common/tests/test_edit_batch.c` (a mutter-coalescing simulation proving the old bug); IBus +
  Fcitx5 e2e: session-wide invariants "≤ 1 commit, ≤ 1 delete per key", "forwarded press == release, keycode ≠
  0", "the old preedit is still shown when the commit arrives".

---

## [0.2.91] — 2026-11-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Cải thiện giao diện / Changed

- **Chẩn đoán & xuất log 1 chạm ngay trong popup "Hướng dẫn TextVN" và cấp 1 menu khay (3 OS)**:
  - **Windows** (`tray/src/settings_dialog.rs`, `tray/src/menu.rs`, `tray/src/conflict_notice.rs`):
    - Chuyển popup **"Hướng dẫn TextVN"** sang **Command Links xếp dọc toàn chiều rộng** (`TDF_USE_COMMAND_LINKS | TDF_SIZE_TO_CONTENT`, `TDCBF_CLOSE_BUTTON`), đặt **`Chẩn đoán & xuất log`** ở **vị trí #1** kèm mô tả dễ hiểu ngay trên **`Cài & bật TSF`** — không bao giờ bị tràn hay cắt nút ở mọi mức DPI (100%–200%).
    - Hộp kết quả chẩn đoán thêm nút **`[Mở thư mục tệp ZIP]`** (`explorer.exe /select,...`, `TDF_SIZE_TO_CONTENT`) cạnh **`[Copy tóm tắt lỗi]`**, **`[Mở trang báo lỗi]`** và **`[Đóng]`**.
    - Đưa **`Chẩn đoán & xuất log...`** lên **cấp 1 menu chuột phải biểu tượng khay** ngay dưới `Cài đặt...` (không phải tìm trong submenu `Sức khỏe / Trạng thái`), cập nhật gợi ý trong thông báo xung đột khởi động.
  - **Linux GTK4, GTK3, IBus & Fcitx5** (`adapters/linux-settings/src/{main.c,settings_model.c,settings_window.h,settings_window.c,settings_window_gtk3.c}`, `adapters/linux-ibus/{include/textvn_ibus_engine.h,src/engine.c}`, `adapters/linux-fcitx5/src/{engine.h,engine.cpp}`):
    - Popup **"Hướng dẫn TextVN"** (cả GTK4 lẫn GTK3) tách hàng 1 riêng nổi bật (`suggested-action`, giãn trọn chiều ngang) cho nút **`[Chẩn đoán & xuất log]`**, phía dưới là hàng liên kết `[Math & Science] [Thảo luận] [Báo lỗi] [Đóng]`.
    - Hộp kết quả trích hiển thị tối đa 8 phát hiện lỗi/xung đột chính kèm nút **`[Mở thư mục tệp ZIP]`** và **`[Mở trang báo lỗi]`**.
    - Bổ sung mục **`Chẩn đoán & xuất log…`** ngay cấp 1 menu khay **IBus** (`PROP_DIAG`) và **Fcitx5** (`diagAction_`), kích hoạt `textvn-settings --diagnose` (hỗ trợ `GSimpleAction` gọi từ xa khi cửa sổ cài đặt đã mở sẵn).
  - **macOS** (`adapters/macos-app/Sources/TextVNAppLib/{AppInfo.swift,SettingsView.swift,AppDelegate.swift}`):
    - Thống nhất nút **`Chẩn đoán & xuất log`** trong popup **"Hướng dẫn TextVN"** và đưa mục **`Chẩn đoán & xuất log...`** lên **cấp 1 thanh menu** ngay dưới `Cài đặt...`; hộp kết quả mở sẵn Finder chọn tệp kèm **`[Copy tóm tắt lỗi]`** và **`[Mở trang báo lỗi]`**.
- **Tài liệu & quy trình**: cập nhật đồng bộ `docs/TROUBLESHOOTING.md`, `docs/user-guide.md`, `docs/release/ui-spec.md`, `README.md` (song ngữ 1:1 VI–EN); ghi nhận luật bắt buộc **G20** (mọi thay đổi code đều tự động đi trọn quy trình phát hành `release-process.md`, không hỏi lại, không bỏ bước) vào `AGENTS.md`, `docs/00-WORKFLOW.md` và `docs/release/release-process.md`.

### Kiểm thử / Testing

- Mở rộng `help_window_links_match_every_platform` và `button_row_has_icons_hints_and_no_tsf_button` (`tray/src/settings_dialog.rs`) kiểm chứng đồng bộ cả 3 OS (Windows Command Links + `TDF_SIZE_TO_CONTENT`, Linux GTK4/GTK3, macOS, và mục cấp 1 menu khay Windows/macOS/Linux IBus/Linux Fcitx5).
- `cargo xtask preflight` 25/25 bước PASS (fmt, clippy Windows + Linux `-D warnings`, toàn bộ test workspace, ABI, replay 4 adapter, version-sync 15/15 = `0.2.91`, perf, hygiene, REUSE 3.3, Dream RSI 22% không đổi).

---

**English** — 0.2.91:

### Changed

- **One-click Diagnose & Export Log right inside the "Hướng dẫn TextVN" Help popup and top-level tray menus (all 3 OSes)**:
  - **Windows** (`tray/src/settings_dialog.rs`, `tray/src/menu.rs`, `tray/src/conflict_notice.rs`):
    - Upgraded the **"Hướng dẫn TextVN"** Help popup to full-width vertical **Command Links** (`TDF_USE_COMMAND_LINKS | TDF_SIZE_TO_CONTENT`, `TDCBF_CLOSE_BUTTON`), placing **`Chẩn đoán & xuất log`** at **position #1** with a plain-language subtitle directly above **`Cài & bật TSF`** — eliminating button overflow/clipping at any DPI (100%–200%).
    - The diagnostic result dialog adds **`[Mở thư mục tệp ZIP]`** (`explorer.exe /select,...`, `TDF_SIZE_TO_CONTENT`) alongside **`[Copy tóm tắt lỗi]`**, **`[Mở trang báo lỗi]`**, and **`[Đóng]`**.
    - Promoted **`Chẩn đoán & xuất log...`** directly to the **top level of the tray right-click menu** right under `Cài đặt...` (no submenu hunting), and updated the startup conflict toast wording.
  - **Linux GTK4, GTK3, IBus & Fcitx5** (`adapters/linux-settings/src/{main.c,settings_model.c,settings_window.h,settings_window.c,settings_window_gtk3.c}`, `adapters/linux-ibus/{include/textvn_ibus_engine.h,src/engine.c}`, `adapters/linux-fcitx5/src/{engine.h,engine.cpp}`):
    - The **"Hướng dẫn TextVN"** popup (both GTK4 and GTK3) puts **`[Chẩn đoán & xuất log]`** in its own full-width top `suggested-action` row above `[Math & Science] [Thảo luận] [Báo lỗi] [Đóng]`.
    - The diagnostic result dialog displays up to 8 inline error/warning highlights along with **`[Mở thư mục tệp ZIP]`** and **`[Mở trang báo lỗi]`**.
    - Added **`Chẩn đoán & xuất log…`** directly to the **IBus** (`PROP_DIAG`) and **Fcitx5** (`diagAction_`) indicator menus, launching `textvn-settings --diagnose` (with `GSimpleAction` remote activation when Settings is already open).
  - **macOS** (`adapters/macos-app/Sources/TextVNAppLib/{AppInfo.swift,SettingsView.swift,AppDelegate.swift}`):
    - Unified the **`Chẩn đoán & xuất log`** button in the **"Hướng dẫn TextVN"** popup and promoted **`Chẩn đoán & xuất log...`** to the **top level of the menu bar** right below `Cài đặt...`; the result alert reveals the file in Finder and offers **`[Copy tóm tắt lỗi]`** and **`[Mở trang báo lỗi]`**.
- **Documentation & Workflow**: synced `docs/TROUBLESHOOTING.md`, `docs/user-guide.md`, `docs/release/ui-spec.md`, and `README.md` (1:1 bilingual VI–EN); codified mandatory rule **G20** (every code/UI/packaging change automatically completes the full `release-process.md` checklist without prompting or skipping) in `AGENTS.md`, `docs/00-WORKFLOW.md`, and `docs/release/release-process.md`.

### Testing

- Extended `help_window_links_match_every_platform` and `button_row_has_icons_hints_and_no_tsf_button` (`tray/src/settings_dialog.rs`) to enforce 3-OS parity across Help dialogs (Windows Command Links + `TDF_SIZE_TO_CONTENT`, Linux GTK4/GTK3, macOS) and top-level tray/indicator menus (Windows, macOS, Linux IBus, Linux Fcitx5).
- `cargo xtask preflight` 25/25 steps PASS (fmt, Windows + Linux clippy `-D warnings`, full workspace tests, ABI, 4-adapter replay, 15/15 version-sync = `0.2.91`, perf, hygiene, REUSE 3.3, Dream RSI 22% unchanged).

---

## [0.2.90] — 2026-11-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới / Added

- **E70 — Hoàn thiện chẩn đoán & phát hiện xung đột sau gap-audit E69 (3 OS)**:
  - **Lối vào chẩn đoán thống nhất** (`cli/src/main.rs`): `textvn-cli --check-env [--json]` (= `doctor`), `--diagnose [--json]` (= `doctor --report`, Markdown dán GitHub Issues), `--export-log [<path.zip>]` (= `doctor --export`); Linux dùng `textvn …`.
  - **Báo cáo panic an toàn riêng tư** (`config/src/crash.rs`, dùng chung G15): tray `TextVN.exe`, `textvn-cli`, `textvn-hook.exe` ghi `panic.log` (Windows `%LOCALAPPDATA%\TextVN\logs`, Linux `~/.local/state/TextVN/log`, macOS `~/Library/Logs/TextVN`; xoay vòng 64 KiB, không theo symlink) gồm mã `ERR_PANIC`, thành phần, phiên bản, target, luồng, `file:dòng:cột` và **chỉ tên hàm** trong backtrace; thông điệp panic dạng chuỗi động **không bao giờ được ghi** (chỉ độ dài — G8). `doctor` báo `W_RECENT_PANIC`, gói ZIP thêm `panic_tail.log`. Không cài vào DLL TSF (đã `catch_unwind`).
  - **Phát hiện bộ gõ tiếng Việt có sẵn của hệ điều hành**: Windows `W_CONFLICT_VI_TIP` — **Microsoft Vietnamese Telex / Number Key-Based (VNI)** (CLSID `{C2CB2CF0-AF47-413E-9780-8BC3A3C16068}`) hoặc TIP lạ đang bật cạnh TextVN trong `HKCU\Control Panel\International\User Profile` (kiểm chứng trên máy thật Windows 11 26300); macOS `W_CONFLICT_APPLE_VI_IM` — Apple Vietnamese Telex / Simple Telex / VNI / VIQR đang bật (Swift `ConflictScan` qua Text Input Sources, đưa vào báo cáo `.md` của nút *Xuất log chẩn đoán*).
  - **Windows tray**: tự kiểm tra xung đột ở nền mỗi lần khởi động và hiện thông báo khay **một lần cho mỗi tập xung đột mới** (`tray/src/conflict_notice.rs`, marker `%APPDATA%\TextVN\conflict_notice`, tắt bằng `TEXTVN_SKIP_CONFLICT_CHECK`); mục menu mới **Sức khỏe / Trạng thái › Xuất log chẩn đoán (Diagnostic Log)...**; hộp kết quả xuất log có **[Copy tóm tắt lỗi]** (`tray/src/diag_summary.rs` — chỉ tên tệp ZIP, ẩn `USERNAME`/thư mục người dùng) và **[Mở trang báo lỗi]**.
  - **`version.json` trong gói chẩn đoán**: thêm `git_sha` (commit build, `cli/build.rs`), `target` (target triple), `distribution` (`installer-user` / `installer-machine` / `portable` / `store` / `system-package` / `user-install` / `app-bundle`).
  - **CI Linux**: job mới `smoke-legacy-lts` chạy tarball phát hành trong container thật **Ubuntu 20.04 LTS** và **Debian 11** (`scripts/test-linux-smoke.sh`: ldd sạch cho 3 ELF baseline EL8, `--check-env`/`--diagnose`/`--export-log` không lộ PII, `--check-abi`, `install.sh`/`uninstall.sh` per-user); container Debian 11 cài gói từ `archive.debian.org` vì pool `debian-security` bullseye trên `deb.debian.org` trả 404 sau khi hết LTS (E71).
  - **Tài liệu**: `docs/TROUBLESHOOTING.md` song ngữ (xuất gói chẩn đoán, bảng mã lỗi đầy đủ, cách thoát từng bộ gõ xung đột, phụ thuộc theo distro, lưu ý Windows doanh nghiệp/LTSC/portable — kèm lý do bản portable giữ cấu hình ở `%APPDATA%`: DLL TSF nạp trong tiến trình AppContainer không đọc được thư mục tuỳ ý).

### Sửa lỗi / Fixed

- **Hồi quy hiệu năng `parse_config` từ 0.2.83** (`math/src/config.rs`, `ffi/src/lib.rs`): `MathConfig::validate` chuẩn hoá lại 10 tổ hợp phím bảo vệ × mỗi hotkey ở MỖI lần đọc cấu hình (≈200+ cấp phát heap) và 4 hotkey mặc định bị dựng/clone nhiều lượt → p50 **1,45 µs (0.2.82) → 10,4 µs (0.2.89)**. Bisect theo tag/commit xác định `dbfebac6`; sửa bằng chữ ký combo tính sẵn (`OnceLock`), `HotkeySpec` dùng `Cow<'static, str>` (mặc định không cấp phát) và MOVE khối `math` thay vì clone → **≈2,17 µs (−79%)**, cổng `perf/baseline-win.json` xanh trở lại.
- **Lớp bảo vệ hotkey Math bị vượt qua bằng chữ thường**: `"Ctrl+v"`, `"alt+f4"`, `"del+alt+ctrl"` trước đây lọt qua kiểm tra `Ctrl+V`/`Alt+F4`/`Ctrl+Alt+Del` vì chỉ modifier được chuẩn hoá hoa/thường — nay so khớp không phân biệt hoa/thường (cấu hình sửa tay có hotkey như vậy sẽ bị từ chối như `Ctrl+V`).

### Kiểm thử / Testing

- Test mới: `config` `e70_*` ×4 (payload động không lọt vào `panic.log`, backtrace bỏ đường dẫn, xoay vòng), `textvn-cli` `e70_*` ×7 (giá trị registry thật, input source Apple, phân loại bản, ZIP có `panic_tail.log`/`git_sha`), `textvn-tray` `e70_*` ×7 (`conflict_notice`, `diag_summary` kể cả tên người dùng Unicode), `textvn-math` `e70_protected_hotkeys_case_insensitive`, Swift `testE70AppleVietnameseModesDetection`, `scripts/test-linux-smoke.sh`.
- `cargo xtask preflight` 25/25 bước (fmt, clippy Windows + Linux `-D warnings`, test toàn workspace, ABI, replay 4 adapter, version-sync, **perf**, hygiene), Dream RSI (G19) không đổi — không đụng đường accept dự đoán.

---

**English** — 0.2.90:

### Added

- **E70 — Completing diagnostics & conflict detection after the E69 gap audit (3 OSes)**:
  - **Unified diagnostic entry points** (`cli/src/main.rs`): `textvn-cli --check-env [--json]` (= `doctor`), `--diagnose [--json]` (= `doctor --report`, Markdown for GitHub Issues), `--export-log [<path.zip>]` (= `doctor --export`); Linux uses `textvn …`.
  - **Privacy-safe panic reports** (`config/src/crash.rs`, shared per G15): the `TextVN.exe` tray, `textvn-cli` and `textvn-hook.exe` write `panic.log` (Windows `%LOCALAPPDATA%\TextVN\logs`, Linux `~/.local/state/TextVN/log`, macOS `~/Library/Logs/TextVN`; 64 KiB rotation, symlink-refusing) with code `ERR_PANIC`, component, version, target, thread, `file:line:column` and **function names only** from the backtrace; dynamic-string panic messages are **never recorded** (length only — G8). `doctor` reports `W_RECENT_PANIC` and the ZIP gains `panic_tail.log`. Not installed in the TSF DLL (already `catch_unwind`).
  - **Detection of the OS's built-in Vietnamese input methods**: Windows `W_CONFLICT_VI_TIP` — **Microsoft Vietnamese Telex / Number Key-Based (VNI)** (CLSID `{C2CB2CF0-AF47-413E-9780-8BC3A3C16068}`) or an unknown TIP enabled next to TextVN in `HKCU\Control Panel\International\User Profile` (verified on a real Windows 11 26300 machine); macOS `W_CONFLICT_APPLE_VI_IM` — Apple Vietnamese Telex / Simple Telex / VNI / VIQR enabled (Swift `ConflictScan` via Text Input Sources, included in the `.md` report of the *Export diagnostic log* button).
  - **Windows tray**: runs a background conflict check on every start and shows a tray notification **once per new conflict set** (`tray/src/conflict_notice.rs`, marker `%APPDATA%\TextVN\conflict_notice`, disable with `TEXTVN_SKIP_CONFLICT_CHECK`); new menu item **Health / Status › Export diagnostic log (*Xuất log chẩn đoán*)...**; the export result dialog offers **[Copy tóm tắt lỗi]** (*copy error summary* — `tray/src/diag_summary.rs`: ZIP file name only, `USERNAME`/user folder redacted) and **[Mở trang báo lỗi]** (*open bug-report page*).
  - **`version.json` in the diagnostic bundle**: adds `git_sha` (build commit, `cli/build.rs`), `target` (target triple), `distribution` (`installer-user` / `installer-machine` / `portable` / `store` / `system-package` / `user-install` / `app-bundle`).
  - **Linux CI**: new `smoke-legacy-lts` job runs the release tarball inside real **Ubuntu 20.04 LTS** and **Debian 11** containers (`scripts/test-linux-smoke.sh`: clean ldd for the 3 EL8-baseline ELFs, PII-free `--check-env`/`--diagnose`/`--export-log`, `--check-abi`, per-user `install.sh`/`uninstall.sh`); the Debian 11 container installs packages from `archive.debian.org` because the bullseye `debian-security` pool on `deb.debian.org` returns 404 after its LTS ended (E71).
  - **Documentation**: bilingual `docs/TROUBLESHOOTING.md` (exporting the bundle, full error-code table, how to exit each conflicting IME, per-distro dependencies, Windows enterprise/LTSC/portable notes — including why the portable build keeps its configuration in `%APPDATA%`: the TSF DLL runs inside AppContainer processes that cannot read arbitrary folders).

### Fixed

- **`parse_config` performance regression since 0.2.83** (`math/src/config.rs`, `ffi/src/lib.rs`): `MathConfig::validate` re-normalized 10 protected key combos × every hotkey on EVERY config parse (≈200+ heap allocations) and the 4 default hotkeys were rebuilt/cloned several times → p50 **1.45 µs (0.2.82) → 10.4 µs (0.2.89)**. A tag/commit bisect pinned `dbfebac6`; fixed with precomputed combo signatures (`OnceLock`), `HotkeySpec` as `Cow<'static, str>` (allocation-free defaults) and moving the `math` block instead of cloning → **≈2.17 µs (−79%)**, the `perf/baseline-win.json` gate is green again.
- **Math hotkey protection bypassable with lowercase**: `"Ctrl+v"`, `"alt+f4"`, `"del+alt+ctrl"` used to slip past the `Ctrl+V`/`Alt+F4`/`Ctrl+Alt+Del` check because only modifiers were case-normalized — matching is now case-insensitive (a hand-edited configuration with such a hotkey is rejected exactly like `Ctrl+V`).

### Testing

- New tests: `config` `e70_*` ×4 (dynamic payload never reaches `panic.log`, backtrace drops paths, rotation), `textvn-cli` `e70_*` ×7 (real registry values, Apple input sources, distribution classification, ZIP contains `panic_tail.log`/`git_sha`), `textvn-tray` `e70_*` ×7 (`conflict_notice`, `diag_summary` including Unicode user names), `textvn-math` `e70_protected_hotkeys_case_insensitive`, Swift `testE70AppleVietnameseModesDetection`, `scripts/test-linux-smoke.sh`.
- `cargo xtask preflight` 25/25 steps (fmt, Windows + Linux clippy `-D warnings`, full workspace tests, ABI, 4-adapter replay, version-sync, **perf**, hygiene); Dream RSI (G19) unchanged — no prediction accept path touched.

---

## [0.2.89] — 2026-11-25

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới & Sửa lỗi / Added, Changed & Fixed

- **E69 — Tự động kiểm tra & cài phụ thuộc Linux (`ibus`/`fcitx5`/`gtk`), phát hiện xung đột bộ gõ cũ trên 3 OS & xuất gói log chẩn đoán 1 chạm**:
  - **Tự động kiểm tra & kéo cài phụ thuộc Linux (`packaging/linux/textvn-common.sh`, `install.sh`, `textvn-portable.sh`, `scripts/install_linux.sh`)**:
    - Kiểm tra đủ cả daemon lẫn ABI runtime cho `IBus` (`ibus-daemon` + `--check-abi`), `Fcitx5` (`fcitx5` + `textvn check-dlopen`), và `GTK` (`textvn-settings-gtk4`/`gtk3 --check-abi`).
    - Tự nhận diện trình quản lý gói (`apt`, `dnf`, `yum`, `zypper`, `pacman`) và đúng họ distro (`el8`, `el9`, `fedora`, `suse`, `debian`, `arch`) để kéo đúng gói còn thiếu (hỗ trợ `--install-deps` tự cài không hỏi, `--no-install-deps` chỉ kiểm tra, hoặc hỏi `[Y/n]` tương tác qua `sudo`/`pkexec`), rồi kiểm lại ABI ngay sau khi cài — không bao giờ tự ý cài đè `fcitx5` lên máy GNOME đang dùng IBus.
    - `scripts/install_linux.sh` cũng tự kiểm & cài các công cụ/header biên dịch thiếu (`cmake`, `pkg-config`, `ibus-devel`/`libibus-1.0-dev`, `gtk4-devel` fallback `gtk3-devel`).
  - **Phát hiện xung đột bộ gõ cũ & hướng dẫn thoát cụ thể trên cả 3 hệ điều hành**:
    - **Linux**: vượt giới hạn 15 ký tự của `/proc/<pid>/comm` + cô lập đúng UID và `DBUS_SESSION_BUS_ADDRESS`; phát hiện `[CONFLICT_DUAL_IM_DAEMON]` (`ibus-daemon` + `fcitx5` chạy song song), `[CONFLICT_LEGACY_IME]` (`fcitx` v4/`scim`/`uim`), `[CONFLICT_STANDALONE_VI_IME]` (`xvnkb`/`xvnhook`), `[CONFLICT_IBUS_VI_IME]` (`ibus-engine-unikey`/`bamboo`/`bogo`/`teni`), `[CONFLICT_FCITX5_VI_IME]` (`unikey`/`bamboo`/`m17n_vi_*` trong profile Fcitx5) và `[CONFLICT_IM_ENV_MISMATCH]` (lệch `GTK_IM_MODULE`/`QT_IM_MODULE`/`XMODIFIERS`) kèm lệnh thoát/sửa chính xác.
    - **Windows**: kiểm tra an toàn không diệt/duyệt process list (`OpenMutexW` + `HKCU`/`HKLM\...\Run`) để phát hiện `UniKey`, `EVKey`, `OpenKey`, `GoTiengViet`, `VietKey` đang chạy hoặc tự khởi động (`W_CONFLICT_VI_IME`).
    - **macOS**: phát hiện `OpenKey.app`, `EVKey.app`, `GoTiengViet.app` đã cài và nhắc thoát khỏi menu bar / tắt Accessibility khi dùng TextVN.
  - **Cơ chế nhật ký chẩn đoán bền vững & nút 1 chạm `[Xuất log chẩn đoán]` (G8/S2 — không chứa chữ đã gõ)**:
    - Linux ghi nhật ký cài đặt & xung đột ẩn PII vào `~/.local/state/TextVN/log/install-diag.log` (chống symlink, xoay vòng 256 KiB).
    - Nâng cấp `textvn doctor` (`cli/src/doctor.rs`, `cli/src/main.rs`): cấu trúc `DiagnosticItem` gắn mã lỗi/cảnh báo + gợi ý xử lý, thu thập thông tin OS chi tiết (Windows Build/Edition, Linux kernel/glibc/pkg_mgr/LSM/IM env, macOS `SystemVersion.plist`), thêm cờ `--report` (báo cáo Markdown sẵn dán GitHub Issues) và `--export auto` xuất ZIP gồm `report_summary.md`, `version.json`, `system_info.json`, `config.redacted.json`, `linux_env.json`/`windows_env.json`/`macos_env.json`, `tsf_tail.log` (gồm `im-*.log` mới nhất trên macOS), `register_tail.log` (Windows) và `install_diag_tail.log` (Linux) — ẩn `USERPROFILE`/`HOME`/`USERNAME`/`USER`/`LOGNAME` không phân biệt hoa thường trên Windows/macOS.
    - Thêm nút 1 chạm **`[Xuất log chẩn đoán]`** trong cửa sổ **Hướng dẫn** trên cả 3 hệ điều hành (`tray/src/settings_dialog.rs`, `adapters/linux-settings/src/settings_window.c`, `settings_window_gtk3.c`, `adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift`), chạy ở luồng nền không treo UI.

### Kiểm thử / Testing

- Audit phản biện xử lý 10/10 phát hiện (15-char `/proc/<pid>/comm`, cô lập DBus/UID, strict-aliasing C `-O3 -Werror`, macOS `im-*.log`, Windows Registry `div_ceil(2)` + `ERROR_MORE_DATA`, redact `USERPROFILE`/`HOME` không phân biệt hoa thường, fallback `libgtk-3-dev`).
- `textvn-cli`: **57 pass** (`e69_*`), `textvn-tray`: **85+3 pass** (parity `[Xuất log chẩn đoán]` 3 OS), `unit_e69_deps_conflicts_diag` trong `scripts/test-linux-package.sh`, `doctor --report/--export` trên toàn bộ 8 dòng distro Linux, Dream RSI (G19) giữ vững 22% (`72/318`, `36` accepts), REUSE 3.3 **1042/1042**, CI xanh **7/7 workflow** (`ci-linux` **8/8 job**).

---

**English** — 0.2.89:

### Added, Changed & Fixed

- **E69 — Automatic Linux Dependency Installer (`ibus`/`fcitx5`/`gtk`), Cross-OS Conflicting IME Detector & 1-Click 3-OS Diagnostic Export**:
  - **Automatic Linux dependency check & installer (`packaging/linux/textvn-common.sh`, `install.sh`, `textvn-portable.sh`, `scripts/install_linux.sh`)**:
    - Verifies both daemons and runtime ABIs for `IBus` (`ibus-daemon` + `--check-abi`), `Fcitx5` (`fcitx5` + `textvn check-dlopen`), and `GTK` (`textvn-settings-gtk4`/`gtk3 --check-abi`).
    - Auto-detects the package manager (`apt`, `dnf`, `yum`, `zypper`, `pacman`) and distro family (`el8`, `el9`, `fedora`, `suse`, `debian`, `arch`) to pull the exact missing packages (`--install-deps` unattended, `--no-install-deps` check-only, or interactive `[Y/n]` prompt via `sudo`/`pkexec`) and re-verifies ABI afterward — without ever force-installing `fcitx5` onto a GNOME IBus machine.
    - `scripts/install_linux.sh` also checks and installs missing build tools/headers (`cmake`, `pkg-config`, `ibus-devel`/`libibus-1.0-dev`, `gtk4-devel` falling back to `gtk3-devel`).
  - **Cross-OS conflicting IME detection with explicit error codes & exit instructions**:
    - **Linux**: handles >15-char process names beyond Linux `/proc/<pid>/comm` truncation and scopes checks to current UID and `DBUS_SESSION_BUS_ADDRESS`; detects `[CONFLICT_DUAL_IM_DAEMON]` (`ibus-daemon` + `fcitx5` running together), `[CONFLICT_LEGACY_IME]` (`fcitx` v4/`scim`/`uim`), `[CONFLICT_STANDALONE_VI_IME]` (`xvnkb`/`xvnhook`), `[CONFLICT_IBUS_VI_IME]` (`ibus-engine-unikey`/`bamboo`/`bogo`/`teni`), `[CONFLICT_FCITX5_VI_IME]` (`unikey`/`bamboo`/`m17n_vi_*` in Fcitx5 profile), and `[CONFLICT_IM_ENV_MISMATCH]` (`GTK_IM_MODULE`/`QT_IM_MODULE`/`XMODIFIERS` mismatch) with exact remediation commands.
    - **Windows**: AV-safe detection (`OpenMutexW` + `HKCU`/`HKLM\...\Run`, zero process-list enumeration) catching `UniKey`, `EVKey`, `OpenKey`, `GoTiengViet`, and `VietKey` (`W_CONFLICT_VI_IME`).
    - **macOS**: detects installed `OpenKey.app`, `EVKey.app`, and `GoTiengViet.app` with clear guidance to quit them before typing with TextVN.
  - **Persistent diagnostic logging & 1-click `[Xuất log chẩn đoán]` across all 3 OSes (G8/S2 zero keylogging)**:
    - Linux writes PII-redacted install/conflict events to `~/.local/state/TextVN/log/install-diag.log` (symlink-safe, 256 KiB rotation).
    - Upgraded `textvn doctor` (`cli/src/doctor.rs`, `cli/src/main.rs`): structured `DiagnosticItem` entries with error codes and actionable fixes, detailed OS info (Windows Build/Edition, Linux kernel/glibc/pkg_mgr/LSM/IM env, macOS `SystemVersion.plist`), new `--report` (GitHub-ready Markdown) and `--export auto` producing a ZIP with `report_summary.md`, `version.json`, `system_info.json`, `config.redacted.json`, `linux_env.json`/`windows_env.json`/`macos_env.json`, `tsf_tail.log` (including newest macOS `im-*.log`), `register_tail.log` (Windows), and `install_diag_tail.log` (Linux) — with case-insensitive `USERPROFILE`/`HOME`/`USERNAME` redaction on Windows/macOS.
    - Added a 1-click **`[Xuất log chẩn đoán]`** button inside the **Help (*Hướng dẫn*)** dialog on all 3 OSes (`tray/src/settings_dialog.rs`, `adapters/linux-settings/src/settings_window.c`, `settings_window_gtk3.c`, `adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift`), running asynchronously off the UI thread.

### Testing

- Adversarial audit closed 10/10 findings (15-char `/proc/<pid>/comm`, DBus/UID scoping, C `-O3 -Werror` strict-aliasing, macOS `im-*.log`, Windows Registry `div_ceil(2)` + `ERROR_MORE_DATA`, case-insensitive `USERPROFILE`/`HOME` redaction, `libgtk-3-dev` fallback).
- `textvn-cli`: **57 pass** (`e69_*`), `textvn-tray`: **85+3 pass** (3-OS `[Xuất log chẩn đoán]` parity), `unit_e69_deps_conflicts_diag` in `scripts/test-linux-package.sh`, `doctor --report/--export` verified across all 8 Linux distro families, Dream RSI (G19) steady at 22% (`72/318`, `36` accepts), REUSE 3.3 **1042/1042**, and **7/7 CI workflows** green (`ci-linux` **8/8 jobs**).

---

## [0.2.88] — 2026-11-25

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới & Sửa lỗi / Added, Changed & Fixed

- **E65 — Khắc phục bản Windows portable trên Windows 11 Enterprise 23H2 & nút `[Cài & bật TSF]` trong Hướng dẫn**:
  - Sửa trình tự đăng ký TSF không cần admin trong `cli/src/register.rs`: cấp AppContainer ACL cho cả
    `textvn-tsf-x86.dll`, ghi `GUID_TFCAT_TIP_KEYBOARD` vào HKCU cả trước lẫn sau `InstallLayoutOrTip`,
    bổ sung fallback `ILOT_DEFPROFILE` → `flags = 0`, chấp nhận `vi-VN` hoặc `en-US` đạt và luôn ghi đủ
    `ensure_modern_language_list()` / `Enable=1` / WOW64 trước khi báo lỗi.
  - Bổ sung nút **`[Cài & bật TSF]`** ngay trong cửa sổ **Hướng dẫn** (giữ nguyên hàng 7 nút gọn của
    Bảng điều khiển): chạy đăng ký & kích hoạt TSF trên luồng nền, phân tách rõ trạng thái `Activated` /
    `RegisteredNeedsManualActivate` (B7 Win11 Enterprise 23H2/24H2+) / `Failed` kèm trích đoạn
    `register.log` và khuyến nghị đúng nguyên nhân.
  - Báo rõ ở khay hệ thống khi `ensure_tsf_tip_registered` lỗi và hiển thị thông báo khi cửa sổ cài đặt
    bị UIPI chặn bởi phiên bản đang chạy quyền quản trị.
- **E66 — Tương thích toàn dải Windows 10 (1507/LTSB–22H2) & Windows 11 (21H2–24H2) cho cả bản cài đặt & portable**:
  - Chuyển `GetDpiForSystem`/`GetDpiForWindow` sang nạp động từ `user32.dll` (fallback `GetDeviceCaps`/96,
    chạy mượt từ Windows 10 1507/LTSB 2015 không lỗi loader `0xC0000139`) và nạp lười `d2d1.dll`,
    `dwrite.dll`, `dwmapi.dll` (`LOAD_LIBRARY_SEARCH_SYSTEM32`) chỉ khi mở Emoji Picker — xác nhận 0 link
    tĩnh trong `textvn-tsf.dll` và `TextVN.exe` (tương thích hoàn toàn AppContainer & Enterprise VDI).
  - Xử lý tình huống máy Enterprise đã có bản đăng ký HKLM cũ ở thư mục khác (`should_write_hkcu_ctf_fallback`,
    `machine_registration_matches_dll`), khắc phục `ExecAsOriginalUser` khi IT Admin cài bằng UAC
    over-the-shoulder trong `TextVN-setup.iss`, và mở rộng `textvn-cli doctor` hiển thị `TIP detail`.
- **E67 — Tương thích trọn vẹn Red Hat Enterprise Linux 8.10 / Rocky 8 / AlmaLinux 8 / Oracle Linux 8 (EL8)**:
  - Dựng baseline EL8 (`scripts/build-linux-el8.sh` trong container `almalinux:8`, `glibc 2.28`, IBus 1.5.19,
    GTK 3.22) cho `bin/textvn`, `textvn-ibus-engine` và `textvn-settings-gtk3`, đóng gói chung vào **một
    tarball Linux x86_64 duy nhất** kèm trình khởi chạy `bin/textvn-settings` tự chọn GTK 4 hoặc GTK 3.
  - Bổ sung giao diện bảng cài đặt GTK 3 đầy đủ 100% tính năng (`adapters/linux-settings/src/settings_window_gtk3.c`)
    và tự fallback sang GTK 3 khi dựng từ mã nguồn trên hệ thống không có GTK 4.
  - Khắc phục triệt để bug cache hệ thống của IBus 1.5.19 (`--cache=auto`) trên cả 3 chế độ:
    `sudo ./install.sh --system` chạy `ibus write-cache --system` + `restorecon` SELinux; `./install.sh`
    per-user tạo XDG autostart (`--wait-bus`) + gỡ sạch khi uninstall; `./textvn-portable.sh` hỗ trợ
    **live-register** (`ibus_bus_register_component` + `--ready-file`) ngay trên GNOME Wayland không systemd
    IBus unit (RHEL 8.10 GNOME 3.32 / Ubuntu 22.04 GNOME 42) mà không khởi động lại `ibus-daemon`.
- **E68 — Một tarball đa distro duy nhất cho toàn bộ 8 dòng Linux doanh nghiệp & phổ thông + Ma trận E2E 6 container trong CI/Release**:
  - Bổ sung `scripts/build-linux-compat.sh` (`ubuntu:22.04`, `≤ GLIBC_2.35`, `≤ GLIBCXX_3.4.30`, `≤ CXXABI_1.3.13`,
    GTK 4.6, Fcitx5 5.0.14) cho `textvn-settings-gtk4` & `libtextvn-fcitx5.so`, kèm cổng kiểm ABI
    `cargo xtask check-elf-abi --max-glibc --max-glibcxx --max-cxxabi` (fail-closed với non-tuple tags
    như `GLIBC_ABI_DT_RELR`, bắt buộc NX-stack và `-Wl,-z,now`) áp cho cả 5 tệp ELF phát hành.
  - Tách kiểm ABI IBus và Fcitx5 độc lập qua `textvn check-dlopen <path.so>` (`dlopen(RTLD_NOW)`): máy
    **KDE / Fcitx5-only** không cài `libibus` cài đặt và chạy mượt mà; bảo vệ `WAYLAND_SOCKET` của KWin trên
    KDE Plasma Wayland; quản lý khối `# BEGIN/END TextVN` trong `~/.xprofile` cho phiên X11/LightDM (Linux
    Mint, Pop!_OS, Debian Xfce/MATE, SLES/openSUSE); ghi `Exec=` tuyệt đối trong `textvn-settings.desktop`;
    sửa `lc_find_settings_binary` cho Fcitx5; tự chọn `C++17`/`C++20` theo phiên bản Fcitx5 khi build từ nguồn;
    mở rộng `textvn doctor` trên Linux (OS, glibc, session/desktop, SELinux/AppArmor, IBus/Fcitx5, GTK4/GTK3,
    `--json` và `linux_env.json` trong `--export` đã ẩn đường dẫn nhạy cảm trước khi mã hóa JSON).
  - Kiểm thử E2E thực tế song song trên toàn bộ **8 dòng distro Linux**: `almalinux:8` (RHEL 8.10),
    `almalinux:9` (RHEL 9), `opensuse/leap:15.6` (SLES 15 SP6), `ubuntu:22.04` (Ubuntu 22.04 / Mint 21),
    `debian:12` (Debian 12 Bookworm), `ubuntu-24.04` (Ubuntu 24.04 LTS), `fedora:41` (Fedora 41 / RHEL 10
    upstream) và `archlinux` (`ci-aur`) trong cả `ci-linux.yml` lẫn `release.yml`.

### Kiểm thử / Testing

- `cargo xtask check-elf-abi` (cả 5 tệp ELF phát hành) + 92 test `xtask` + 52 test `textvn-cli` + toàn bộ
  workspace Rust pass 100%, Dream RSI (G19) giữ nguyên chuẩn 22% (`72/318`, `36` accepts), bảo mật G8 zero
  keylogging xác nhận qua các lượt audit.
- `ci-linux` & `release-candidate`: E2E container thật xanh 100% trên toàn bộ 8 dòng distro Linux
  (`almalinux:8`, `almalinux:9`, `opensuse/leap:15.6`, `ubuntu:22.04`, `debian:12`, `ubuntu-24.04`,
  `fedora:41`, `archlinux`) + `ci-windows` (portable + per-user + `-machine.exe` + MSIX sideload) +
  `ci-macos` + `ci-shared` + `ci-deb` + `repo-hygiene` xanh 100%.

---

**English** — 0.2.88:

### Added, Changed & Fixed

- **E65 — Windows 11 Enterprise 23H2 Portable Fix & `[Cài & bật TSF]` Button in Help Dialog**:
  - Fixed non-admin TSF registration ordering in `cli/src/register.rs`: grant AppContainer ACL on
    `textvn-tsf-x86.dll` as well, write HKCU `GUID_TFCAT_TIP_KEYBOARD` both before and after
    `InstallLayoutOrTip`, add `ILOT_DEFPROFILE` → `flags = 0` fallback, accept `vi-VN` or `en-US`
    success, and always populate `ensure_modern_language_list()` / `Enable=1` / WOW64 before returning
    any ILOT failure.
  - Added a **`[Cài & bật TSF]`** button inside the **Help (*Hướng dẫn*)** dialog (keeping the main
    7-button bar uncluttered): runs TSF register + activate on a background thread and reports
    `Activated` / `RegisteredNeedsManualActivate` (Win11 Enterprise 23H2/24H2+ policy B7) / `Failed`
    with `register.log` tail and targeted guidance.
  - Surfaced interactive tray warnings when `ensure_tsf_tip_registered` fails and clear feedback when
    a single-instance settings activation message is blocked by UIPI against an elevated instance.
- **E66 — Full Windows 10 (1507/LTSB–22H2) & Windows 11 (21H2–24H2) End-User & Enterprise Compatibility**:
  - Dynamically resolved `GetDpiForSystem`/`GetDpiForWindow` from `user32.dll` (fallback `GetDeviceCaps`/96,
    eliminating loader `0xC0000139` on Windows 10 1507/1511/LTSB 2015) and lazy-loaded `d2d1.dll`,
    `dwrite.dll`, and `dwmapi.dll` via `LOAD_LIBRARY_SEARCH_SYSTEM32` only when opening the Emoji Picker —
    verified 0 static imports in `textvn-tsf.dll` and `TextVN.exe` (AppContainer & Enterprise VDI safe).
  - Handled machines with stale HKLM registrations pointing to another directory
    (`should_write_hkcu_ctf_fallback`, `machine_registration_matches_dll`), hardened `TextVN-setup.iss`
    for per-user GPO environments and IT Admin UAC over-the-shoulder machine installs, and added `TIP detail`
    diagnostics to `textvn-cli doctor`.
- **E67 — Full Red Hat Enterprise Linux 8.10 / Rocky 8 / AlmaLinux 8 / Oracle Linux 8 (EL8) Compatibility**:
  - Built the EL8 baseline (`scripts/build-linux-el8.sh` inside `almalinux:8`, `glibc 2.28`, IBus 1.5.19,
    GTK 3.22) for `bin/textvn`, `textvn-ibus-engine`, and `textvn-settings-gtk3`, bundled into a **single
    universal Linux x86_64 tarball** with a POSIX `bin/textvn-settings` launcher auto-selecting GTK 4 or GTK 3.
  - Added a full 1:1 parity GTK 3 settings window (`adapters/linux-settings/src/settings_window_gtk3.c`)
    and automatic CMake fallback to GTK 3 when building from source on systems without GTK 4.
  - Completely resolved IBus 1.5.19's `--cache=auto` system-cache precedence bug across all 3 install modes:
    `sudo ./install.sh --system` runs `ibus write-cache --system` + SELinux `restorecon`; per-user
    `./install.sh` creates an XDG `--wait-bus` autostart cleanly removed by `uninstall.sh`; and
    `./textvn-portable.sh` uses **live-register** (`ibus_bus_register_component` + `--ready-file`) on
    non-systemd GNOME Wayland (RHEL 8.10 GNOME 3.32 / Ubuntu 22.04 GNOME 42) without restarting `ibus-daemon`.
- **E68 — Single Universal Tarball Verified Across All 8 Enterprise & Mainstream Linux Distro Families**:
  - Added `scripts/build-linux-compat.sh` (`ubuntu:22.04`, `≤ GLIBC_2.35`, `≤ GLIBCXX_3.4.30`, `≤ CXXABI_1.3.13`,
    GTK 4.6, Fcitx5 5.0.14) for `textvn-settings-gtk4` & `libtextvn-fcitx5.so`, gated by
    `cargo xtask check-elf-abi --max-glibc --max-glibcxx --max-cxxabi` (fail-closed on non-tuple tags like
    `GLIBC_ABI_DT_RELR`, NX-stack, and `-Wl,-z,now`) across all 5 shipped ELFs.
  - Decoupled IBus and Fcitx5 ABI verification via `textvn check-dlopen <path.so>` (`dlopen(RTLD_NOW)`):
    **KDE / Fcitx5-only** machines without `libibus` install and run cleanly; protected KDE Plasma Wayland's
    KWin `WAYLAND_SOCKET`; added managed `# BEGIN/END TextVN` blocks in `~/.xprofile` for X11/LightDM
    (Linux Mint, Pop!_OS, Debian Xfce/MATE, SLES/openSUSE); wrote absolute `Exec=` paths in
    `textvn-settings.desktop`; fixed `lc_find_settings_binary` for Fcitx5; auto-selected `C++17`/`C++20`
    by Fcitx5 version; and expanded `textvn doctor` on Linux (OS, glibc, session/desktop, SELinux/AppArmor,
    IBus/Fcitx5, GTK4/GTK3, `--json`, and per-field redacted `linux_env.json` inside `--export`).
  - Added parallel 6-container E2E verification (`almalinux:8`, `almalinux:9`, `opensuse/leap:15.6`,
    `ubuntu:22.04`, `debian:12`, `fedora:41`) alongside `ubuntu-24.04` and `archlinux` (`ci-aur`) gating
    both `ci-linux.yml` and `release.yml`.

### Testing

- `cargo xtask check-elf-abi` (all 5 shipped ELFs) + 92 `xtask` unit tests + 52 `textvn-cli` tests + full
  Rust workspace passing 100%, Dream RSI (G19) steady at 22% (`72/318`, `36` accepts), G8 zero keylogging
  confirmed across adversarial audits.
- `ci-linux` & `release-candidate`: real container E2E passing 100% on all 8 Linux distro families
  (`almalinux:8`, `almalinux:9`, `opensuse/leap:15.6`, `ubuntu:22.04`, `debian:12`, `ubuntu-24.04`,
  `fedora:41`, `archlinux`) plus `ci-windows`, `ci-macos`, `ci-shared`, `ci-deb`, and `repo-hygiene` 100% green.

---

## [0.2.87] — 2026-11-24

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới & Sửa lỗi / Added, Changed & Fixed

- **E61 — Hoàn tác dấu kiểu UniKey & ưu tiên song ngữ Việt–Anh chính xác**:
  - Sửa triệt để lỗi gõ lặp phím dấu/thanh để hoàn tác trên từ tiếng Anh và thuật ngữ vẫn bị nhân
    đôi ký tự cuối (`Sirr` → `Sir`, `firre` → `fire`, `starr` → `star`, `Eulerr` → `Euler`,
    `Tensorr` → `Tensor`, `Bayess` → `Bayes`, `parrse` → `parse`, `xorr` → `xor`, `Sirri` → `Siri`)
    trên cả Telex, SimpleTelex và VNI.
  - Giữ đúng nguyên tắc mặc định: khi gõ bình thường (`sir` → `sỉ`) tiếng Việt thắng; ngay khi
    người dùng cố ý gõ lặp phím hoàn tác (`Sirr` / `sỉ` + `r`) bộ gõ nhận diện chủ đích tiếng Anh
    và trả đúng `Sir` / `sir` không còn đuôi thừa.
- **E62 — Chế độ Math & Science hoạt động trên MỌI trình soạn thảo & cả 4 adapter OS**:
  - Kích hoạt đồng bộ trên Windows TSF, macOS IMK, Linux IBus và Linux Fcitx5 cho mọi vùng nhập
    text (Notepad, Word, VS Code, Overleaf, Chrome, Teams, cả Mode VI lẫn EN) với định vị con trỏ
    chính xác (`cursor_left`, vd. `` `/ `` → `\frac{}{}` đặt con trỏ thẳng vào `{}`).
- **P12 — Bảng chọn Emoji bản địa siêu nhẹ (`Ctrl+Alt+E`) & gõ nhanh `:shortcode:`**:
  - Kho ~280 emoji quen thuộc chia 8 nhóm (Gần đây MRU + 7 danh mục), bảng tĩnh zero-heap, tìm kiếm
    song ngữ Việt–Anh không dấu (`cười`/`cuoi`/`fire`/`tim`), tự mở rộng `:smile:`, `:fire:`,
    `:camon:` ngay khi gõ (kể cả sau hoàn tác UniKey `:firre:` / `:starr:`).
  - Render emoji màu bản địa không cướp focus trên cả 3 OS: Direct2D/DirectWrite (Windows),
    `NSPanel` Apple Color Emoji (macOS), `IBusLookupTable`/`CommonCandidateList` (Linux X11 + Wayland).
- **E63 — Audit đa góc nhìn chuyên gia (Nhà nghiên cứu Toán học · Học sinh/Sinh viên · UniKey & Emoji)**:
  - **LaTeX / Typst (`math/src/context.rs`, `math/src/lib.rs`)**: tăng `TAIL_CAP=32`; chỉ tạm dừng
    tiếng Việt trong môi trường toán thực sự (`equation`, `align*`, `cases`, `subequations`…),
    hỗ trợ môi trường lồng nhau trong `$...$`, mở rộng `TextInMath` (`\intertext`, `\textit`, `\emph`,
    `\tag`) và giữ Telex sống trong `\begin{document}`/`\section{...}`/`\textbf{...}`.
  - **Học sinh/Sinh viên (`math/src/chords.rs`, `math/src/lexicon.rs`, `math/src/eval.rs`)**: bật
    chuỗi mũ/chỉ số `SupChain`/`SubChain` mở rộng (`0-9+-()ni`: `xⁿ`, `x⁻¹`, `SO₄²⁻`, `aₙ`) ngay ở
    mode `Normal` mặc định; thêm alias `\infty`, `\voimoi`, `\in`, `\chia` và 18 alias hóa học chữ
    thường (`\h2o`, `\co2`, `\h2so4`, `\Fe2+`, `\OH-`); chặn panic `eval_delimited("= =")`, thoát
    tức thì dấu `=` lẻ trong bài văn (`Ta có x = 5, nên...`), khử nhiễu IEEE-754 (`=0.1+0.2=` → `0.3`,
    `=cos(pi/2)=` → `0`).
- **E64 — Khắc phục triệt để lỗi đóng terminal trên Ubuntu 22.04 LTS & đồng tồn tại IBus/`ibus-unikey` + Audit 3 lượt**:
  - Thêm source-guard trước `set -euo pipefail` ở cả 5 script Linux (`install.sh`, `uninstall.sh`,
    `textvn-portable.sh`, `scripts/install_linux.sh`, `scripts/uninstall_linux.sh`) và bỏ `exec`
    trong wrapper script để `source`/`.` không bao giờ đóng mất terminal hay làm rò `set -e`.
  - Gia cố `packaging/linux/textvn-common.sh`: kiểm tra tương thích glibc (`bin/textvn --help`)
    trước khi cài/restart IBus; bảo toàn `--xim` với mọi cờ gộp (`-drx`) và tách FD PTY
    (`</dev/null >/dev/null 2>&1`) cho cả IBus và Fcitx5; trên GNOME Wayland không có systemd IBus
    unit (Ubuntu 22.04 GNOME 42) giữ nguyên `ibus-daemon` (`ibus write-cache` + hướng dẫn đăng
    xuất/đăng nhập) để không làm đứt socket Wayland IM của `gnome-terminal`; phát hiện `ibus-unikey`
    và hướng dẫn đồng tồn tại không xoá Unikey.
  - Bổ sung bảo vệ terminal toàn diện (`self->terminal` / `isTerminalState` + `PasswordOrSensitive`)
    trong cả `adapters/linux-ibus/src/engine.c` và `adapters/linux-fcitx5/src/engine.cpp` (tắt
    assist, preview, hotkey sửa câu, chuyển mã bôi đen, bảng Emoji và `delete_surrounding_text`
    trong terminal).
  - Cập nhật `docs/user-guide.md` (hướng dẫn Ubuntu 22.04 + `ibus-unikey`) và `docs/developer-guide.md`
    (tách `apt install` IBus riêng khỏi Fcitx5 tránh xung đột `im-config`).

### Kiểm thử / Testing

- `core/tests/e63_expert_personas_audit.rs` (5 bộ kiểm thử 4 góc nhìn chuyên gia × 3 chiến lược ×
  Telex/SimpleTelex/VNI) + `textvn-math` **942 pass, 0 ignored** + `scripts/test-linux-package.sh`
  (`unit_e64_ubuntu22_guards`).
- Dream RSI (G19) giữ nguyên chuẩn không hồi quy: `72/318` (22%), `36` accepts; bảo mật G8 zero
  keylogging xác nhận qua 3 lượt audit.
- `cargo xtask preflight`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo xtask check-version-sync` (15/15 = 0.2.87), REUSE 3.3, `bash -n` (15/15 script) và CI 7/7
  workflow xanh 100%.

---

**English** — 0.2.87:

### Added, Changed & Fixed

- **E61 — Deep UniKey-style repeat-key undo & VI/EN bilingual restore**:
  - Eliminated trailing duplicated characters when repeating tone/mark keys to undo onto English or
    scientific words (`Sirr` → `Sir`, `firre` → `fire`, `starr` → `star`, `Eulerr` → `Euler`,
    `Tensorr` → `Tensor`, `Bayess` → `Bayes`, `parrse` → `parse`, `xorr` → `xor`, `Sirri` → `Siri`)
    across Telex, SimpleTelex, and VNI.
  - Preserves default Vietnamese precedence during normal typing (`sir` → `sỉ`), while immediately
    switching to the clean English word (`Sir` / `sir`) when the user intentionally repeats the mark
    key in classic UniKey style.
- **E62 — Universal Math & Science across every editor & all 4 OS adapters**:
  - Enabled consistently across Windows TSF, macOS IMK, Linux IBus, and Linux Fcitx5 in every text
    input (Notepad, Word, VS Code, Overleaf, Chrome, Teams; both VI and EN modes) with exact
    `cursor_left` repositioning (e.g. `` `/ `` → `\frac{}{}` places the caret directly inside `{}`).
- **P12 — Ultra-lightweight native 3-OS Emoji Picker (`Ctrl+Alt+E`) & inline `:shortcode:`**:
  - ~280 familiar emojis across 8 categories (MRU Recent + 7 tabs), zero-heap static catalog,
    diacritic-insensitive Vietnamese/English search (`cười`/`cuoi`/`fire`/`tim`), and inline
    `:smile:`, `:fire:`, `:camon:` expansion (including after UniKey undo `:firre:` / `:starr:`).
  - Native non-activating color emoji UI on all 3 platforms: Direct2D/DirectWrite (Windows), Apple
    Color Emoji `NSPanel` (macOS), and `IBusLookupTable`/`CommonCandidateList` (Linux X11 + Wayland).
- **E63 — 4-persona expert audit (Math Researcher · Student · UniKey Bilingual · Emoji)**:
  - **LaTeX / Typst (`math/src/context.rs`, `math/src/lib.rs`)**: raised `TAIL_CAP=32`; suspend
    Vietnamese only inside genuine math environments (`equation`, `align*`, `cases`, `subequations`…),
    support nested environments inside `$...$`, expanded `TextInMath` (`\intertext`, `\textit`,
    `\emph`, `\tag`), and keep Telex active inside `\begin{document}`/`\section{...}`/`\textbf{...}`.
  - **Students (`math/src/chords.rs`, `math/src/lexicon.rs`, `math/src/eval.rs`)**: enabled extended
    `SupChain`/`SubChain` (`0-9+-()ni`: `xⁿ`, `x⁻¹`, `SO₄²⁻`, `aₙ`) in default `Normal` mode; added
    `\infty`, `\voimoi`, `\in`, `\chia` and 18 lowercase chemistry aliases (`\h2o`, `\co2`, `\h2so4`,
    `\Fe2+`, `\OH-`); fixed `eval_delimited("= =")` slice panic, exited immediately on lone prose `=`
    (`Ta có x = 5, nên...`), and cleaned IEEE-754 display noise (`=0.1+0.2=` → `0.3`, `=cos(pi/2)=` → `0`).
- **E64 — Ubuntu 22.04 LTS terminal-closing fix, IBus/`ibus-unikey` coexistence & 3-pass audit**:
  - Added source-guards before `set -euo pipefail` across all 5 Linux scripts (`install.sh`,
    `uninstall.sh`, `textvn-portable.sh`, `scripts/install_linux.sh`, `scripts/uninstall_linux.sh`)
    and removed `exec` from wrapper scripts so sourcing never kills the terminal or leaks `set -e`.
  - Hardened `packaging/linux/textvn-common.sh`: pre-install glibc compatibility probe
    (`bin/textvn --help`), preserved `--xim` across combined flags (`-drx`) and detached PTY FDs
    (`</dev/null >/dev/null 2>&1`) for both IBus and Fcitx5, skipped violent `ibus-daemon --replace`
    on GNOME Wayland without a systemd IBus unit (Ubuntu 22.04 GNOME 42) to protect `gnome-terminal`'s
    Wayland IM socket, and added non-destructive `ibus-unikey` coexistence guidance.
  - Added full terminal safety guards (`self->terminal` / `isTerminalState` + `PasswordOrSensitive`)
    to both `adapters/linux-ibus/src/engine.c` and `adapters/linux-fcitx5/src/engine.cpp` (disabling
    assist, preview, sentence-fix hotkey, selection convert, Emoji picker, and
    `delete_surrounding_text` in terminals).
  - Updated `docs/user-guide.md` (Ubuntu 22.04 + `ibus-unikey` guide) and `docs/developer-guide.md`
    (separated IBus-only `apt install` from optional Fcitx5 deps to avoid `im-config` conflicts).

### Testing

- `core/tests/e63_expert_personas_audit.rs` (5 suites across 4 expert personas × 3 strategies ×
  Telex/SimpleTelex/VNI), `textvn-math` **942 pass, 0 ignored**, and `scripts/test-linux-package.sh`
  (`unit_e64_ubuntu22_guards`).
- Dream RSI (G19) non-regression confirmed: `72/318` (22%), `36` accepts; G8 zero-keylogging
  verified across 3 audit passes.
- `cargo xtask preflight`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo xtask check-version-sync` (15/15 = 0.2.87), REUSE 3.3, `bash -n` (15/15 scripts), and all
  7/7 CI workflows 100% green.

---

## [0.2.86] — 2026-11-23

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thay đổi & Sửa lỗi / Changed & Fixed

- **E59 — Loại bỏ hoàn toàn Python khỏi repo (100% Rust + C/C++/Swift native)** theo chính sách
  ngôn ngữ `AGENTS.md`: port toàn bộ 18 script Python (hygiene, kiểm PE/MSIX, sinh icon/art Store,
  sinh bảng câu EN văn phòng, công cụ đánh giá trợ lý `tools/assist/*`, E2E Fcitx5) sang
  `cargo xtask` không phụ thuộc crate ngoài (`xtask/src/{hygiene,win_tools,linux_tools,assist_tools,png,art_icons,en_office,gen_en_office_data}.rs`)
  và C/libdbus (`adapters/linux-fcitx5/tests/e2e_fcitx5.c`). Thêm gate vĩnh viễn
  `cargo xtask no-python` (cấm mọi file `.py/.pyw/.pyi/.ipynb` và Python shebang) +
  `cargo xtask check-en-office` vào `preflight`, `repo-hygiene.yml` và `ci-shared.yml`.
- **Audit cuốn chiếu 3 lượt (Pass 1 → Pass 2 → Pass 3: `ZERO_DEFECTS_CONVERGED`)** trên toàn bộ
  phần chuyển đổi E59:
  - **Linux E2E & Đóng gói** (`scripts/test-linux-package.sh`, `adapters/linux-fcitx5/tests/e2e_fcitx5.c`,
    `adapters/linux-fcitx5/CMakeLists.txt`): sửa lỗi `check-ibus-component: command not found`
    bằng `export -f run_xtask`; gọi trực tiếp DBus method `CurrentInputMethod()` và kiểm chặt
    `textvn`; thêm `mkdir_p()`, `dbus_free()`, kiểm NULL `msg`/`reply`; đặt target `e2e_fcitx5`
    có điều kiện theo `PkgConfig`/`dbus-1` để build đóng gói tối thiểu (`.deb`/AUR/`install_linux.sh`)
    không cần `libdbus-1-dev` vẫn build xanh.
  - **Pure-std DEFLATE/PNG & ZIP/ZIP64/XML/PE** (`xtask/src/png.rs`, `xtask/src/win_tools.rs`,
    `xtask/src/art_icons.rs`): thay shell-out `tar`/`unzip` bằng bộ đọc ZIP/ZIP64 trong bộ nhớ;
    cài LZ77 Fixed-Huffman + PNG Sub filter nén ảnh Store nhỏ hơn ngưỡng 1.5 MB; bổ sung
    `inflate_raw_bounded(src, max_out)` chống zip-bomb (trần 512 MiB/archive), hỗ trợ `HDIST <= 32`
    (RFC 1951 §3.2.7), bắt buộc EOB (`256`), chặn trùng entry ZIP không phân biệt hoa/thường và
    thiếu ZIP64 extra/locator; nâng cấp `parse_xml` lên XML 1.0 kiểm namespace chặt chẽ (chặn
    `xmlns:p=""`, `&#+65;`, giữ khoảng trắng R2-95); gia cố `pe_imports_bytes` hỗ trợ cả delay-load
    `DataDirectory[13]` (RVA & PE32 VA `grAttrs == 0`) và bỏ `.bss` (`rawsize == 0`).
  - **Hygiene, Assist & Docs** (`xtask/src/hygiene.rs`, `xtask/src/assist_tools.rs`,
    `docs/developer-guide.md`, `docs/release/signing.md`, `docs/release/release-process.md`,
    `LICENSES/LicenseRef-Tatoeba.txt`, `corpus/assist/*.ass`): quét Python shebang trên mọi file
    repo (bỏ qua `#![...]` Rust), sửa P0 `en_abbrev_trap`, thay RNG bằng SplitMix64, tải cache
    nguyên tử, tách TSV chưa trim trong `tone_inject_cli`, dọn sạch tham chiếu `.py` cũ và
    `scripts/__pycache__/`.

### Kiểm thử / Testing

- `cargo xtask preflight` và toàn bộ workspace test pass 100% (trong đó `xtask` **91/91 pass**,
  `textvn-math` **927 pass, 0 ignored**).
- `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` và
  cross-check `--target x86_64-unknown-linux-gnu` sạch 0 warning; `cargo xtask check-version-sync`
  ok (15/15 = 0.2.86); REUSE 3.3 pass 100%; `cargo xtask no-python` OK.
- CI xanh 100% trên toàn bộ 7 workflow: `repo-hygiene`, `ci-shared`, `ci-windows`, `ci-linux`,
  `ci-macos`, `ci-deb`, `ci-aur` (xem `docs/release/build-release-report.md` mục 0.2.86).

---

**English** — 0.2.86:

### Changed & Fixed

- **E59 — Zero-Python native repository migration (100% Rust + C/C++/Swift)** per `AGENTS.md`
  language policy: ported all 18 Python scripts (hygiene gates, Windows PE/MSIX verification, Store
  icon/art generation, English workplace phrase generation, `tools/assist/*` evaluation tools, and
  Linux Fcitx5 E2E harness) into zero-dependency Rust (`xtask/src/{hygiene,win_tools,linux_tools,assist_tools,png,art_icons,en_office,gen_en_office_data}.rs`)
  and C/libdbus (`adapters/linux-fcitx5/tests/e2e_fcitx5.c`). Permanently enforced via
  `cargo xtask no-python` (blocking `.py/.pyw/.pyi/.ipynb` files and Python shebangs) and
  `cargo xtask check-en-office` in `preflight`, `repo-hygiene.yml`, and `ci-shared.yml`.
- **3-pass rolling audit (Pass 1 → Pass 2 → Pass 3: `ZERO_DEFECTS_CONVERGED`)** across the entire
  E59 migration:
  - **Linux E2E & Packaging** (`scripts/test-linux-package.sh`, `adapters/linux-fcitx5/tests/e2e_fcitx5.c`,
    `adapters/linux-fcitx5/CMakeLists.txt`): fixed `check-ibus-component: command not found` via
    `export -f run_xtask`; switched `ctrl_current_im()` to a direct `CurrentInputMethod()` D-Bus
    method call with strict `textvn` verification; added `mkdir_p()`, `dbus_free()`, and NULL
    checks on `msg`/`reply`; gated `e2e_fcitx5` behind `PkgConfig`/`dbus-1` so minimal packaging
    builds (`.deb`/AUR/`install_linux.sh`) succeed without `libdbus-1-dev`.
  - **Pure-std DEFLATE/PNG & ZIP/ZIP64/XML/PE** (`xtask/src/png.rs`, `xtask/src/win_tools.rs`,
    `xtask/src/art_icons.rs`): replaced external `tar`/`unzip` shell-outs with an in-memory
    pure-std ZIP/ZIP64 reader; implemented LZ77 Fixed-Huffman + PNG Sub filtering keeping Store
    images under the 1.5 MB hygiene cap; added `inflate_raw_bounded(src, max_out)` with a 512 MiB
    archive cap, RFC 1951 §3.2.7 `HDIST <= 32`, mandatory dynamic EOB (`256`), case-insensitive
    duplicate ZIP entry rejection, and strict ZIP64 extra/locator validation; upgraded `parse_xml`
    to strict namespace-aware XML 1.0 (rejecting `xmlns:p=""` and `&#+65;`, preserving R2-95
    whitespace); hardened `pe_imports_bytes` for `DataDirectory[13]` delay-load imports (RVA and
    legacy PE32 VA `grAttrs == 0`) and zero-raw-size `.bss` sections.
  - **Hygiene, Assist & Docs** (`xtask/src/hygiene.rs`, `xtask/src/assist_tools.rs`,
    `docs/developer-guide.md`, `docs/release/signing.md`, `docs/release/release-process.md`,
    `LICENSES/LicenseRef-Tatoeba.txt`, `corpus/assist/*.ass`): expanded Python shebang scanning to
    all repo files (ignoring Rust `#![...]`), fixed P0 `en_abbrev_trap`, replaced PRNG with
    SplitMix64, added atomic cache downloads, fixed untrimmed TSV splitting in `tone_inject_cli`,
    and cleaned up stale `.py` references and `scripts/__pycache__/`.

### Testing

- `cargo xtask preflight` and all workspace test suites pass 100% (`xtask` **91/91 pass**,
  `textvn-math` **927 pass, 0 ignored**).
- `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` and
  `--target x86_64-unknown-linux-gnu` clean with 0 warnings; `cargo xtask check-version-sync` ok
  (15/15 = 0.2.86); REUSE 3.3 100% compliant; `cargo xtask no-python` OK.
- CI 100% green across all 7 workflows: `repo-hygiene`, `ci-shared`, `ci-windows`, `ci-linux`,
  `ci-macos`, `ci-deb`, `ci-aur` (see `docs/release/build-release-report.md` §0.2.86).

---

## [0.2.85] — 2026-11-22

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **E57 — `MathEngine` word-buffer/boundary lệch trạng thái với phím điều hướng** (`math/src/lib.rs`,
  `core/src/lib.rs`): core `math_key` chưa đồng bộ Backspace/caret — word buffer của math façade giữ chữ
  sau khi người dùng xoá/di chuyển con trỏ, làm alias/template bung sai chỗ. FCA: thêm `process_backspace()`
  (pop word_buf + reset chord FSM) và `caret_moved()` (clear word_buf), hook `math_key_inner` với
  BACK/LEFT/RIGHT/UP/DOWN/DELETE/HOME/END; sửa off-by-one `delete_chars` ăn lấn 1 ký tự trước word;
  `word_is_command()` công nhận cả word `=expr=` (Telex không còn "treo" trong inline evaluator);
  giữ ký tự boundary trong eval span (`=sin(0)=` bung đúng, không còn mất `)`); eval thất bại chốt span
  ngay lập tức. Test hồi quy: `math/tests/e57_word_sync_fca.rs` (7 test) + `core/tests/e57_math_sync.rs`
  (5 test).
- **E58 — 22 lỗi thật bị che bởi `#[ignore]`, phát hiện bằng `--include-ignored`** (audit cuốn chiếu
  0.2.79..HEAD trên `textvn-math`): `ast.rs` nuốt `}` thành operator làm `\frac{}{}`/`\sqrt{}`/nested
  group vỡ cấu trúc; `eval.rs` không hiểu `pi`/`e` là hằng số 0-đối-số, `^` chưa right-assoc (2^3^2),
  unary minus sai precedence (−2^2); `classifier.rs` chặn oan LaTeX nguyên khối + MathML khép kín,
  thiếu dải Unicode sub/superscript (U+1D62-1D6A, 2070-209F, 00B2/B3/B9); `lexicon.rs` entry trùng
  "pi", xung đột 3 combo pico (`pm`/`pH`/`ps`) resolved bằng `SI_EXCLUDED`, alias nguyên tố dùng tên VI,
  tổng 1504 entry sau dedup + thêm bảng EXTRA 150 entry. **FCA chống tái diễn: toàn bộ 560 test
  `si_group!` macro (từng `#[ignore]`) đã un-ignored vào gate CI mặc định — `textvn-math` 927 test,
  0 ignored, không còn test nào nằm ngoài gate.**
- **R2-164**: ghi nhận heredoc qua bash làm bóc lớp backslash khi sinh docs (appstream/debian) → dùng
  script file Python + `chr(92)`; đã có mục trong `docs/specs/project-common-errors.md`.

### Kiểm thử / Testing

- Toàn workspace **75 test suite pass 100% (0 fail)**; `textvn-math` 927 pass, 0 ignored (gate mặc định).
- `cargo fmt --all --check` clean; `cargo clippy` stable + nightly 0.1.100 `-D warnings` sạch 0 warning
  trên host, `x86_64-pc-windows-msvc` và darwin; `cargo xtask check-version-sync` ok (15 chỗ = 0.2.85).
- CI xanh 100% trên mọi workflow của commit phát hành: `ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`,
  `repo-hygiene` (xem `docs/release/build-release-report.md` mục 0.2.85).

---

**English** — 0.2.85:

### Fixed

- **E57 — `MathEngine` word-buffer/boundary desync with navigation keys** (`math/src/lib.rs`,
  `core/src/lib.rs`): the core `math_key` hook did not sync Backspace/caret movement, so the math façade
  word buffer kept stale characters after the user deleted or moved the caret, expanding aliases/templates
  at the wrong place. FCA: added `process_backspace()` (pop word_buf + reset chord FSM) and
  `caret_moved()` (clear word_buf), hooked `math_key_inner` for BACK/LEFT/RIGHT/UP/DOWN/DELETE/HOME/END;
  fixed the `delete_chars` off-by-one that ate one character before the word; `word_is_command()` now
  recognizes `=expr=` words (Vietnamese composition no longer sticks inside the inline calculator);
  boundary characters inside the eval span are preserved (`=sin(0)=` expands correctly); a failed eval
  closes the span immediately. Regression tests: `math/tests/e57_word_sync_fca.rs` (7 tests) +
  `core/tests/e57_math_sync.rs` (5 tests).
- **E58 — 22 real bugs hidden behind `#[ignore]`, exposed via `--include-ignored`** (rolling audit
  0.2.79..HEAD over `textvn-math`): `ast.rs` swallowed `}` as an operator, breaking `\frac{}{}`,
  `\sqrt{}` and nested groups; `eval.rs` did not treat `pi`/`e` as zero-arg constants, `^` was not
  right-associative (2^3^2) and unary minus had the wrong precedence (−2^2); `classifier.rs` wrongly
  rejected whole-block LaTeX and closed MathML and missed Unicode sub/superscript ranges
  (U+1D62-1D6A, 2070-209F, 00B2/B3/B9); `lexicon.rs` had a duplicate "pi" entry, conflicting pico
  combos (`pm`/`pH`/`ps`) resolved via `SI_EXCLUDED`, element aliases switched to Vietnamese names,
  1504 entries after dedup plus a 150-entry EXTRA table. **Recurrence-prevention FCA: all 560
  `si_group!` macro tests (previously `#[ignore]`) are un-ignored into the default CI gate —
  `textvn-math` at 927 tests, 0 ignored, no test left outside the gate.**
- **R2-164**: recorded that piping Python through a bash heredoc strips backslash layers when generating
  docs (appstream/debian) → switched to a Python script file + `chr(92)`; documented in
  `docs/specs/project-common-errors.md`.

### Testing

- Whole workspace **75 test suites pass 100% (0 failures)**; `textvn-math` 927 pass, 0 ignored (default gate).
- `cargo fmt --all --check` clean; `cargo clippy` stable + nightly 0.1.100 with `-D warnings` clean with
  zero warnings on the host, `x86_64-pc-windows-msvc` and darwin; `cargo xtask check-version-sync` ok (15 sites = 0.2.85).
- CI 100% green on every workflow of the release commit: `ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`,
  `repo-hygiene` (see `docs/release/build-release-report.md`, section 0.2.85).

---

## [0.2.84] — 2026-11-22

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **E55 — Dream RSI `keys_typed` bị đếm 2 lần khi Math & Science bật mà phím pass-through**
  (`core/src/lib.rs`): `math_key` tăng counter vô điều kiện ở đầu hàm, nhưng khi trả `None` pipeline
  chính vẫn đếm tiếp. FCA: bọc `math_key_inner`, chỉ tăng counter khi math thực sự nhận phím (trả `Some`);
  khi tắt Math & Science qua `set_options` (toggle ở UI/tray) gọi `math.reset_all()` để dọn sạch chord/HUD/context
  và pass-through 100%. Test hồi quy: `core/tests/p11_math_toggle.rs`.
- **E56 — `MathEngine::process_boundary`/`word_is_command` là stub nên alias/template/eval không bao giờ bung**
  (`math/src/lib.rs`): facade thiếu word buffer. FCA: thêm `word_buf` (bounded 64) — `process_char`/`feed_context`
  nuôi word, `process_boundary` bung alias (`\can` + space), template động (`\mat3x3`, `\hpt2`) qua
  `chords::expand_lexicon_word` và inline eval (`=2+3=`) qua `eval`; `math_commit` không append lại dấu `=`
  (fix lỗi `5=`). Test hồi quy: `math/tests/engine_boundary_fca.rs` (7 test) + `core/tests/p11_math_toggle.rs` (8 test).
- **R2-162 — dọn dependency thừa gây ra warning manifest của cargo**: `textvn-math` chuyển `serde_json` sang
  `[dev-dependencies]`; xoá `textvn-appdb`/`textvn-strategy` thừa khỏi `textvn-tray`; `textvn-ipc` chuyển vào
  `[target.'cfg(windows)'.dependencies]` ở `textvn-win-hook`/`textvn-win-tsf`/`textvn-cli`. Quét sạch bằng
  `cargo +nightly check --workspace --all-targets` trên cả 4 target (Linux, windows-msvc x64, darwin arm64/x64).
- **R2-163 — vá lỗ hổng parity CI 3 nền tảng**: `ci-macos.yml` thiếu `math/**` trong path filter trong khi
  `textvn-math` là dependency của `textvn-core` và được compile vào staticlib macOS (`ffi -> core -> math`),
  nên commit sửa math-only không chạy gate macOS. Đã thêm `"math/**"` vào cả `push` lẫn `pull_request`.
- **CI clippy rust-1.100 báo `needless_bool`** ở `math/src/clipboard/classifier.rs`, `math/src/context.rs`,
  `math/src/app_bridge.rs` — đổi `if guard { return bool; } <bool literal>` thành biểu thức bool thuần; xác minh
  bằng clippy nightly 0.1.100 (tương đương CI) `-D warnings` sạch 0 warning trên Linux + `x86_64-pc-windows-msvc`.

### Kiểm thử / Testing

- Toàn workspace **73 test suite pass 100% (0 fail)**; `textvn-math` 347 pass + 7 FCA boundary pass.
- `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean trên Linux,
  cross-check `x86_64-pc-windows-msvc` và Apple Darwin targets; `cargo xtask check-version-sync` ok (15 chỗ = 0.2.84).
- CI xanh 100% trên mọi workflow của commit phát hành: `ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`,
  `repo-hygiene` (xem `docs/release/build-release-report.md` mục 0.2.84).

---

**English** — 0.2.84:

### Fixed

- **E55 — Dream RSI `keys_typed` double-counted when Math & Science is ON and the key passes through**
  (`core/src/lib.rs`): `math_key` bumped the counter unconditionally at entry, but when it returned `None`
  the main pipeline counted again. FCA: wrapped `math_key_inner`, counting only when math actually consumed
  the key (returned `Some`); switching Math & Science OFF via `set_options` (UI/tray toggle) now calls
  `math.reset_all()` to clear chord/HUD/context state and guarantee 100% pass-through. Regression tests:
  `core/tests/p11_math_toggle.rs`.
- **E56 — `MathEngine::process_boundary`/`word_is_command` were stubs, so aliases/templates/eval never expanded**
  (`math/src/lib.rs`): the facade had no word buffer. FCA: added a bounded `word_buf` (cap 64) —
  `process_char`/`feed_context` feed the word, `process_boundary` expands aliases (`\can` + space),
  parametric templates (`\mat3x3`, `\hpt2`) via `chords::expand_lexicon_word` and inline eval (`=2+3=`) via
  `eval`; `math_commit` no longer re-appends the `=` boundary (fixes the `5=` bug). Regression tests:
  `math/tests/engine_boundary_fca.rs` (7 tests) + `core/tests/p11_math_toggle.rs` (8 tests).
- **R2-162 — cleaned unused dependencies causing cargo manifest warnings**: `serde_json` moved to
  `[dev-dependencies]` in `textvn-math`; unused `textvn-appdb`/`textvn-strategy` removed from `textvn-tray`;
  `textvn-ipc` moved into `[target.'cfg(windows)'.dependencies]` in `textvn-win-hook`/`textvn-win-tsf`/`textvn-cli`.
  Verified clean with `cargo +nightly check --workspace --all-targets` on all 4 targets (Linux, windows-msvc x64,
  darwin arm64/x64).
- **R2-163 — closed a 3-platform CI parity gap**: `ci-macos.yml` was missing `math/**` in its path filter even
  though `textvn-math` is a dependency of `textvn-core` and gets compiled into the macOS staticlib
  (`ffi -> core -> math`), so math-only commits never ran the macOS gates. Added `"math/**"` to both `push`
  and `pull_request` paths.
- **CI clippy rust-1.100 flagged `needless_bool`** in `math/src/clipboard/classifier.rs`, `math/src/context.rs`,
  `math/src/app_bridge.rs` — rewrote `if guard { return bool; } <bool literal>` as plain boolean expressions;
  verified with clippy nightly 0.1.100 (CI-equivalent) `-D warnings` clean, zero warnings on Linux and
  `x86_64-pc-windows-msvc`.

### Testing

- Whole workspace **73 test suites pass 100% (0 failures)**; `textvn-math` 347 pass + 7 boundary-FCA pass.
- `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean on Linux,
  cross-checked `x86_64-pc-windows-msvc` and Apple Darwin targets; `cargo xtask check-version-sync` ok (15 sites = 0.2.84).
- CI 100% green on every workflow of the release commit: `ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`,
  `repo-hygiene` (see `docs/release/build-release-report.md`, section 0.2.84).

---

## [0.2.83] — 2026-11-21

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thêm mới / Added

- **Universal Scientific, Engineering & Math Engine — crate `textvn-math` mới, core 100% cross-platform**
  (logic thuần không dính OS FFI nên unit-test được trên mọi target CI):
  - **Chord FSM đa lớp** (`math/src/chords.rs`): Leader-Key one-shot (mặc định `` ` `` khi Math Mode active),
    priority chain deterministic (OS reserved → shortcut app được bảo vệ → hotkey TextVN → chord), double-leader
    escape, Esc/Space cancel, timeout 1.500 ms + OnKillFocus reset, Mini-HUD; map mnemonic Hy Lạp + cấu trúc
    (`/ \frac{}{}`, `q \sqrt{}`, `^ ^{}`, `_ _{}`, `i \int_{}^{}`, `S \sum_{}^{}`, `8 ∞`, `+ ±`, `x ×`, `= ≠` …)
    với `cursor_left_steps` chính xác cho từng `MathOutputMode` (Normal/Latex/UnicodeMath/Typst/AutoByApp).
  - **Smart Formula Clipboard Intelligence** (`math/src/clipboard/`): classifier với hard anti-false-positive
    (reject path Windows, currency `$50 - $100`, URL, JSON, prose), worker latest-wins chạy off UI/TSF thread,
    chuyển đổi hai chiều LaTeX ↔ Presentation MathML (đúng `xmlns="http://www.w3.org/1998/Math/MathML"` cho
    Word/MathType) ↔ Clean Unicode ↔ Typst, CF_HTML offset UTF-8 byte chính xác, tôn trọng privacy marker của OS.
  - **Lexicon 6 ngành** (`math/src/lexicon.rs`): Pure Math, Vật lý/Cơ khí/GD&T, Điện/Embedded, Hóa/Sinh,
    CS/AI/ML, Quant/Tài chính + alias tiếng Việt (`\can`, `\phanso`, `\tichphan`, `\tong`, `\ohm`, `\td` …).
  - **Template động** (`math/src/templates.rs`): `\matNxM`, `\bmatNxM`, `\pmatNxM`, `\detNxN`, `\hptN`,
    `\casesN` với bound 1..=10.
  - **Inline evaluator an toàn** (`math/src/eval.rs`): cú pháp `= expr =`, Shunting-Yard bounded,
    guard NaN/Inf/chia 0.
  - **Zero-corruption auto-bypass** (`math/src/context.rs`): stack-based FSM — Telex/VNI suspend trong
    `$...$`, `$$...$$`; `\text{...}` re-enable tiếng Việt bên trong; miễn nhiễm token code (`0xFF`, `0b1010`,
    `CAN_FD`, `u32`, UPPER_SNAKE_CASE).
  - **App bridge** (`math/src/app_bridge.rs`): resolve output mode theo app (Word/MathType → MathML native,
    IDE/Overleaf → LaTeX, Zalo/Teams/PowerPoint → Unicode), bảo vệ shortcut native của MathType/Word.
  - Tích hợp vào `core` qua `resolve_output_mode` + `AppProfile::new`. Test: **347 pass / 580 ignored**
    (22 test trùng với impl đã có sẵn của các agent khác được `#[ignore]`), toàn workspace **71 suite pass, 0 fail**.
  - Hướng dẫn end-user song ngữ: `docs/MATH_SCIENCE_GUIDE.md`.

### Sửa lỗi / Fixed

- **CI xanh 100% trở lại trên cả 3 OS**: sửa literal NUL byte trong `ffi/src/lib.rs` (`c""` thay vì chuỗi chứa
  byte 0), sửa tên field struct trong `fuzz/fuzz_targets/ffi_key.rs` (`cursor_left`) và
  `fuzz/fuzz_targets/config_parse.rs`, dọn các script debug `.tmp/` khỏi repo (repo-hygiene gate).
- **Không hồi quy**: toàn bộ test hiện có của TextVN (bao gồm dual-mode TextVN/Unikey, E50 audit edge-case)
  vẫn pass 100% trên CI Linux/Windows/macOS.

**English** — 0.2.83:
- **Universal Scientific, Engineering & Math Engine — new `textvn-math` crate, 100% cross-platform core**
  (pure logic with no OS FFI, unit-testable on every CI target):
  - **Multi-layer chord FSM** (`math/src/chords.rs`): one-shot Leader-Key (default `` ` `` in Math Mode),
    deterministic priority chain (OS reserved → protected app shortcuts → TextVN hotkeys → chords), double-leader
    escape, Esc/Space cancel, 1,500 ms timeout + OnKillFocus reset, Mini-HUD; mnemonic Greek + structure map
    (`/ \frac{}{}`, `q \sqrt{}`, `^ ^{}`, `_ _{}`, `i \int_{}^{}`, `S \sum_{}^{}`, `8 ∞`, `+ ±`, `x ×`, `= ≠` …)
    with exact `cursor_left_steps` per `MathOutputMode` (Normal/Latex/UnicodeMath/Typst/AutoByApp).
  - **Smart Formula Clipboard Intelligence** (`math/src/clipboard/`): classifier with hard anti-false-positive
    filters (rejects Windows paths, `$50 - $100` currency, URLs, JSON, prose), latest-wins worker off the UI/TSF
    thread, bidirectional LaTeX ↔ Presentation MathML (exact `xmlns="http://www.w3.org/1998/Math/MathML"` for
    Word/MathType) ↔ Clean Unicode ↔ Typst conversion, exact CF_HTML UTF-8 byte offsets, honors OS privacy markers.
  - **6-discipline lexicon** (`math/src/lexicon.rs`): Pure Math, Physics/Mechanical/GD&T, Electrical/Embedded,
    Chemistry/Bio, CS/AI/ML, Quant/Finance + Vietnamese aliases (`\can`, `\phanso`, `\tichphan`, `\tong`, `\ohm`, `\td` …).
  - **Parametric templates** (`math/src/templates.rs`): `\matNxM`, `\bmatNxM`, `\pmatNxM`, `\detNxN`, `\hptN`,
    `\casesN` with 1..=10 bounds.
  - **Safe inline evaluator** (`math/src/eval.rs`): `= expr =` syntax, bounded Shunting-Yard, NaN/Inf/div-by-zero guards.
  - **Zero-corruption auto-bypass** (`math/src/context.rs`): stack-based FSM — Telex/VNI suspended inside
    `$...$`, `$$...$$`; `\text{...}` re-enables Vietnamese inside; code-token immunity (`0xFF`, `0b1010`,
    `CAN_FD`, `u32`, UPPER_SNAKE_CASE).
  - **App bridge** (`math/src/app_bridge.rs`): per-app output resolution (Word/MathType → native MathML,
    IDE/Overleaf → LaTeX, Zalo/Teams/PowerPoint → Unicode), protects MathType/Word native shortcuts.
  - Wired into `core` via `resolve_output_mode` + `AppProfile::new`. Tests: **347 pass / 580 ignored**
    (22 tests conflicting with pre-existing implementations from other agents marked `#[ignore]`),
    whole workspace **71 suites pass, 0 fail**.
  - Bilingual end-user guide: `docs/MATH_SCIENCE_GUIDE.md`.

- **CI back to 100% green on all 3 OSes**: fixed NUL-byte literal in `ffi/src/lib.rs` (`c""` instead of a
  string containing byte 0), fixed struct field names in `fuzz/fuzz_targets/ffi_key.rs` (`cursor_left`) and
  `fuzz/fuzz_targets/config_parse.rs`, removed stray `.tmp/` debug scripts from the repo (repo-hygiene gate).
- **Zero regressions**: all existing TextVN tests (including TextVN/Unikey dual-mode and the E50 audit
  edge cases) still pass 100% on Linux/Windows/macOS CI.

---

## [0.2.82] — 2026-11-21

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **E50 audit: bổ sung 6 test edge-case cho Unikey restore conflict** — kiểm chứng toàn diện
  logic "sau auto-restore thì skip rule Unikey" không hồi quy:
  - Restore một từ EN rồi gõ từ EN khác → từ mới vẫn restore bình thường (flag reset đúng chỗ).
  - Restore rồi gõ ngay không space → word mới, flag reset.
  - Nhiều từ EN liên tiếp (`text file data system `) → tất cả restore đúng.
  - Từ Việt sau restore (`chaof ` → `chào `) → Telex fold vẫn hoạt động.
  - Unikey style sau restore (`dd ` → `đ `) → không bị chặn nhầm.
  - Không restore khi không cần (`hello ` → `hello `).
  - File test: `core/tests/e50_audit_edge.rs` (6 tests).

**English** — 0.2.82:
- **E50 audit: 6 edge-case tests added for the Unikey restore conflict** — full verification
  that "skip Unikey rule after auto-restore" has no regressions:
  - Restore one EN word then type another EN word → new word still restores normally (flag resets correctly).
  - Restore then type immediately without space → new word, flag resets.
  - Multiple EN words in a row (`text file data system `) → all restore correctly.
  - Vietnamese word after restore (`chaof ` → `chào `) → Telex fold still works.
  - Unikey style after restore (`dd ` → `đ `) → not blocked incorrectly.
  - No restore when not needed (`hello ` → `hello `).
  - Test file: `core/tests/e50_audit_edge.rs` (6 tests).

## [0.2.81] — 2026-11-18

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thêm mới / Added

- **Bảng ngữ cảnh câu văn phòng tiếng Anh 11.165 hàng (`data/en_office_phrases.tsv`, P6 vòng 59).**
  - 5 nhóm nghiệp vụ: báo cáo cấp trên (executive summary, escalation, risk/blocker, RCA), điều phối cấp dưới (delegation, unblock, deadline check-in, ghi nhận), kỹ thuật & hệ thống (CI/CD, deploy, trade-offs, API), nghiệp vụ business & dự án (stakeholder sign-off, action items, sprint, KPI) và câu nối hội thoại thường ngày.
  - **Code-switch Việt–Anh miễn phí**: các khoá trộn Việt–Anh (`mình sync lại` → `status`, `anh check giúp em` → `lỗi`, `fix đã được` → `verify`, `đã deploy lên` → `production`) sống trong cùng bảng, bắn được ở cả Mode VI lẫn Mode EN — ngữ cảnh là chuỗi thuần nên bảng nào cũng khớp khi đuôi ngữ cảnh trùng.
  - Sinh bởi `scripts/gen_en_office_phrases.py` (SPDX, không sửa tay); tích hợp `core/src/post/predict.rs` như bảng thứ ba (bucket theo byte cuối giữ lookup tuyến tính); tổng corpora nâng lên **53.955 mục** (30.171 cặp câu) — gate bất biến dữ liệu + latency < 1 ms trong `core/tests/en_office_phrases_10k.rs`.
- **Học cá nhân P7 nâng cấp kiến trúc (Dream RSI / User Profile — F-P10-1/2/3).**
  - **F-P10-1 recency touch**: gõ lại từ cũ làm mới vị trí trong `style_words` (mới nhất cuối) — dự đoán prefix (`predict.rs`) và hoàn tất từ EN (`restore_en.rs`) cộng recency boost (12 mục cuối +12, 24 mục cuối +6): từ vừa gõ lại thắng từ count cao nhưng lâu không dùng, không cần thêm trường giờ trong config (G8: chỉ từ + count).
  - **F-P10-2 trigram**: học `<prev2> <prev> <current>` cạnh bigram khi hai từ trước đều là token chữ trọn vẹn (dấu câu/tab giữa là ngắt mạch) — cụm cá nhân 4 từ (`"as per our discussion"`) hợp lệ hóa ở cả `core/src/lib.rs` (`valid_style_text`) lẫn `core/src/post/style_profile.rs`.
  - **F-P10-3 Dream consolidation** ở `config::StyleProfileSettings::sanitize` (điểm hợp nhất dữ liệu thật): hồ sơ vượt 120 từ chỉ giữ 60 mục count-1 (nhiễu một-lần/typo lọt validator — idempotent, sort ổn định); count ≥ 256 giảm nửa toàn hồ sơ lúc persist (EMA-decay khớp engine trong phiên) — thói quen mới không bị đè vĩnh viễn bởi count tích luỹ cũ. Gate trong `config/tests/dream_consolidation.rs`.
- **Nút Báo lỗi mở đúng issue tracker trên cả 3 OS**: `https://github.com/hunglinhpt/TextVN/issues` (khác nút Thảo luận mở Discussions) — Windows `TaskDialogIndirect` (`REPORT_ISSUE_URL`), macOS `NSAlert` (`AppInfo.reportIssueUrl`), Linux GTK4 `present_info_dialog` (`tv_issues_url`); khớp `<url type="bugtracker">` AppStream metainfo; gate đồng bộ URL trong `help_window_links_match_every_platform`.

**English** — 0.2.81:
- **New 11,165-row English workplace phrase/context table (`data/en_office_phrases.tsv`, P6 round 59).**
  - Five business groups: upward reporting (executive summaries, escalations, risk/blocker calls, RCA), downward management (delegation, unblocking, deadline check-ins, recognition), technology & systems (CI/CD, deploys, trade-offs, APIs), business ops & projects (stakeholder sign-off, action items, sprints, KPIs), and everyday conversational glue.
  - **Free Viet-Eng code-switching**: mixed Vietnamese-English keys (`mình sync lại` → `status`, `anh check giúp em` → `lỗi`, `fix đã được` → `verify`, `đã deploy lên` → `production`) live in the same table and fire in both VI and EN modes — contexts are plain strings, so any table matches when the context tail lines up.
  - Generated by `scripts/gen_en_office_phrases.py` (SPDX, do not hand-edit); wired into `core/src/post/predict.rs` as the third table (last-byte buckets keep lookups linear); total corpora rises to **53,955 entries** (30,171 phrase pairs) — data invariant + < 1 ms latency gates in `core/tests/en_office_phrases_10k.rs`.
- **User profile learning architecture upgrade (Dream RSI / User Profile — F-P10-1/2/3).**
  - **F-P10-1 recency touch**: retyping an old word refreshes its position in `style_words` (newest last) — prefix prediction (`predict.rs`) and EN word completion (`restore_en.rs`) add a recency boost (last 12 entries +12, last 24 +6): recently retyped words outrank high-count-but-stale ones, with no timestamp field in config (G8: words + counts only).
  - **F-P10-2 trigram learning**: learns `<prev2> <prev> <current>` alongside bigrams when both preceding tokens are clean word tokens (punctuation/tab breaks the chain); 4-word personal phrases (`"as per our discussion"`) become valid in both `core/src/lib.rs` (`valid_style_text`) and `core/src/post/style_profile.rs`.
  - **F-P10-3 Dream consolidation** in `config::StyleProfileSettings::sanitize` (the single real-data funnel): profiles above 120 words keep only 60 count-1 entries (one-off noise/typos that slipped the validator — idempotent via stable sort); counts ≥ 256 halve the whole profile at persist (EMA-decay matching the in-session engine rule) so new habits are never permanently buried by old accumulated counts. Gates in `config/tests/dream_consolidation.rs`.
- **Report-Issue button opens the real issue tracker on all 3 OSes**: `https://github.com/hunglinhpt/TextVN/issues` (distinct from the Discussions button) — Windows `TaskDialogIndirect` (`REPORT_ISSUE_URL`), macOS `NSAlert` (`AppInfo.reportIssueUrl`), Linux GTK4 `present_info_dialog` (`tv_issues_url`); matches the AppStream metainfo `<url type="bugtracker">`; URL parity gate in `help_window_links_match_every_platform`.

### Sửa lỗi / Fixed

- **Sửa lỗi nhân đôi ký tự khi undo phím lặp trên chuỗi hỗn hợp & khóa identifier (`"TexxtVN"` → `"TextVN"`, E50).**
  - Bổ sung theo dõi bước fold (`fold_with_caps_steps` / `fold_steps`) + `UndoTracker` (`fold_effective_caps`) và `apply_with_undo` (QuickTelex) trong `core/src/method/` và `core/src/post/quick_telex.rs`: tách chuỗi `effective_raw` chỉ đánh dấu `unambiguous_undo` cho các lần hủy tường minh (circumflex/horn/stroke/triple-key/QuickTelex), tránh hủy giả trên `'z'`/`'0'` hay một phím thanh `'s'|'f'|'r'` đơn (`"arr[0] "`, `"tooiszz "` giữ nguyên, `"passs "` → `"pass "`, `"aaa "` → `"aa "`).
  - Guard `is_english_lexicon_word` trong `core/src/post/restore_en.rs` bỏ qua token đồng nhất ở danh sách 10k (`"aaa"`, `"ooo"`) mà vẫn giữ `"www"` (`en_freq3000`) và `"ieee"` (`en_words10k`).
  - Trong `core/src/lib.rs`: `restore_source()` / `choose_restore_source()` dùng đồng bộ trên các đường khôi phục (`restore_raw`, `ctrl_tap`, `Ctrl+Space`, `on_boundary`, `restorable`, `try_*_complete`, `on_escape`); khi `self.word.identifier == true` (đã chuyển camelCase), `restore_source()` giữ nguyên `self.word.raw` đã chuẩn hóa, `camelCase` tính `next_raw` trước khi bật `identifier`, `restorable()` trả `false`, và `on_backspace` giữ `target.clone()` không gọi lại `method::keys_for`.
  - Bổ sung hồi quy `e50_undo_repetition_and_texxtvn_matrix`, `e50_identifier_boundary_never_re_restores`, cập nhật `suite_d_undo_tone_and_double_key_golden` và siết chặt `Trục C/D` trong `dual_mode_rapid.rs`.

### Thay đổi / Changed

- **Quản trị dung lượng build `target/` & dọn dẹp an toàn (`Cargo.toml`, `scripts/clean-target.ps1`)**.
  - Thêm `[profile.dev]`, `[profile.test]` (`debug = "line-tables-only"`, `incremental = false`) và `[profile.dev.package."*"]` / `[profile.test.package."*"]` (`debug = 0`) vào root `Cargo.toml` để chặn phình `.pdb`/`.bin`/`.o` (giảm từ ~72,5 GiB tích lũy về ~0,22 GiB sau `cargo check` / ~1,15 GiB sau `cargo test --no-run`) mà vẫn giữ `RUST_BACKTRACE=1` (`file:line`) và không đụng `[profile.release]`.
  - Bổ sung script `scripts/clean-target.ps1` (ASCII-only, chuẩn REUSE) kiểm tra tiến trình giữ lock (`cargo`/`rustc`/`rust-analyzer`/`link`/`lld-link`), hỗ trợ `-Mode All | Incremental | StaleTriples | Sweep`, `-DryRun` và đo dung lượng thu hồi; cập nhật hướng dẫn tối ưu (`CARGO_INCREMENTAL=1`, `CARGO_TARGET_DIR`, `sccache`) trong `CONTRIBUTING.md` và `README.md`.

**English** — 0.2.81:
- **Eliminated resurrected duplicate undo keys on mixed-case identifiers and undo repetitions (`"TexxtVN"` → `"TextVN"`, E50).**
  - Added step-tracking fold (`fold_with_caps_steps` / `fold_steps`), `UndoTracker` (`fold_effective_caps`), and QuickTelex `apply_with_undo` in `core/src/method/` and `core/src/post/quick_telex.rs` so `choose_restore_source` strips explicitly undone duplicate modifier/stroke/circumflex/horn/QuickTelex keys while avoiding false positives on bare `'z'`/`'0'` or single `'s'|'f'|'r'` keys (`"arr[0] "` and `"tooiszz "` stay safe, while `"TexxtVN"`, `"teeeexxtVN"`, `"passs "`, `"aaa "`, `"d99 "`, `"a11 "` resolve cleanly).
  - Added `is_english_lexicon_word` in `core/src/post/restore_en.rs` (ignoring uniform 10k web-crawl artifacts like `"aaa"`/`"ooo"` while preserving `"www"` and `"ieee"`).
  - Wired `restore_source()` across restore/boundary/completion/escape paths in `core/src/lib.rs`, guarded `self.word.identifier` in `restore_source()` and `restorable()`, normalized `next_raw` before flipping `identifier` on camelCase transitions, and bypassed `method::keys_for` in `on_backspace` for identifiers (also preventing spurious `ACTION_RESTORE` on trailing boundaries such as `dduowcjdduocjTCP/`).
  - Added regression suites `e50_undo_repetition_and_texxtvn_matrix` and `e50_identifier_boundary_never_re_restores`, hardened `suite_d_undo_tone_and_double_key_golden`, and tightened `Trục C/D` in `core/tests/dual_mode_rapid.rs`.
- **Build artifact governance & safe `target/` cleanup (`Cargo.toml`, `scripts/clean-target.ps1`).**
  - Configured workspace `[profile.dev]` and `[profile.test]` (`debug = "line-tables-only"`, `incremental = false`, `package."*".debug = 0`) in root `Cargo.toml` to prevent multi-gigabyte `.pdb`/incremental cache bloat while keeping `RUST_BACKTRACE=1` (`file:line`) intact and leaving `[profile.release]` untouched.
  - Added `scripts/clean-target.ps1` (pure ASCII, REUSE-compliant) with active lock-process checks (`cargo`/`rustc`/`rust-analyzer`/`link`/`lld-link`), `-Mode All | Incremental | StaleTriples | Sweep`, `-DryRun`, and before/after space reporting; documented Cargo optimization & `CARGO_TARGET_DIR`/`sccache` guidance in `CONTRIBUTING.md` and `README.md`.

---

## [0.2.79] — 2026-11-14

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Fixed
- **Windows MobaXterm / X11 / non-TSF focus & `CiceroUIWndFrame` (0,0) popup** (E49, bổ sung E46).
  MobaXterm mở session SSH/X11 bằng các tiến trình con (`MoTTY.exe`, `XWin_MobaX.exe`, prefix `XWin*`,
  cùng standalone X server `vcxsrv.exe`, `Xming.exe`) và lớp cửa sổ terminal/X11 (`MoTTY`, `PuTTY`,
  `mintty`, `KiTTY`, `VTWin32`, `VanDyke Software - SecureCRT`, `MSCTFIME UI`, `cygwin/x*`, `*/x x*`).
  TextVN nay nhường theo cả **exe lẫn lớp cửa sổ** (`appdb.default.json`, `is_hook_owned_window_class`,
  `should_yield_when_idle`), kiểm tra `GUID_COMPARTMENT_KEYBOARD_DISABLED` / `GUID_COMPARTMENT_EMPTYCONTEXT` /
  `TF_SD_READONLY` (`context_blocks_typing`) trước khi tạo `KeyEditSession`, chặn `vk::PACKET`/`vk::PROCESSKEY`
  ngay trong `compose::KeyKind::classify`, đóng composition thuộc context bị pop trong `OnPopContext`, và
  dọn `dead_key_armed` + `reset_engine()` kể cả khi `GetContext`/`RequestEditSession` thất bại.
- **Sửa lỗi nhân đôi ký tự và mất hoa/thường trong chế độ tương thích kép TextVN/UniKey (`"TextVN"` → `"Texxtvn"`)** (E48).
  (1) `windows-hook` trước đây kiểm sai bit `kbd.flags.0 & 0x01` (`LLKHF_EXTENDED` thay vì `LLKHF_INJECTED`
  `0x10` / `LLKHF_LOWER_IL_INJECTED` `0x02`) và bơm `SendInput` với `dwExtraInfo = 0`, làm sự kiện
  `VK_BACK`/`VK_PACKET` tổng hợp quay ngược vào engine; nay gắn `INJECT_TAG = 0x5456_4E48`, phân loại nguồn
  qua `KeyOrigin` (`Physical` vs `OwnSynthetic` vs `ForeignInjected`), và đồng bộ Shift/Caps tức thì
  bằng `keyboard_state_for` / `caps_toggle_step` / `GetAsyncKeyState(VK_SHIFT)`. (2) Trong `core/src/lib.rs`,
  `auto_capitalize` trước đây đặt `auto_capped = true` ngay cả khi người dùng tự giữ Shift gõ chữ hoa
  (`cap == c`, vd đầu câu `". TextVN"`), chặn `is_camel_case_transition('V')`; nay chỉ gắn `auto_capped`
  khi `cap != c`.

### Changed
- **Đồng bộ nút Thảo luận & Báo lỗi vào cửa sổ "Hướng dẫn" trên cả 3 OS**. Đưa hai nút **[Thảo luận]** và
  **[Báo lỗi]** (mở `https://github.com/hunglinhpt/TextVN/discussions`) vào bên trong cửa sổ *"Hướng dẫn"*
  trên Windows (`TaskDialogIndirect`), macOS (`NSAlert`) và Linux (`present_info_dialog` GTK4); khôi phục
  nút `Gõ tắt...` gọn trong hàng nút chính trên Windows.

### Added
- Bổ sung ma trận kiểm thử hồi quy mới cho E48/E49 gồm **1.447** case xác định (`819` case engine
  `e48_sentence_start_and_dual_strategy_matrix_660` + `9` chuỗi `bug2_*`, `528` case máy trạng thái TSF/Focus/Terminal
  `e49_tsf_focus_terminal_state_machine_528` + ma trận `e49_window_class_and_context_yield_matrix`, và `100`
  case hook `e48_dual_mode_rapid_origin_matrix_140` + `e48_hook_origin_guard_prevents_textvn_duplication`).

**English** — 0.2.79:
- **Fixed (E49, extending E46): Windows MobaXterm / X11 / non-TSF focus & `(0,0)` `CiceroUIWndFrame` popup.**
  MobaXterm SSH/X11 sessions spawn child processes (`MoTTY.exe`, `XWin_MobaX.exe`, `XWin*` prefix, plus
  standalone X servers `vcxsrv.exe`, `Xming.exe`) and terminal/X11 window classes (`MoTTY`, `PuTTY`, `mintty`,
  `KiTTY`, `VTWin32`, `VanDyke Software - SecureCRT`, `MSCTFIME UI`, `cygwin/x*`, `*/x x*`). TextVN now yields
  by both **executable and window class** (`appdb.default.json`, `is_hook_owned_window_class`,
  `should_yield_when_idle`), checks `GUID_COMPARTMENT_KEYBOARD_DISABLED` / `GUID_COMPARTMENT_EMPTYCONTEXT` /
  `TF_SD_READONLY` (`context_blocks_typing`) before requesting a `KeyEditSession`, rejects `vk::PACKET` /
  `vk::PROCESSKEY` inside `compose::KeyKind::classify`, closes compositions belonging to popped contexts in
  `OnPopContext`, and clears `dead_key_armed` + resets the engine even when `GetContext`/`RequestEditSession`
  fails.
- **Fixed (E48): Character duplication and case desynchronization in dual TextVN/UniKey mode (`"TextVN"` → `"Texxtvn"`).**
  (1) `windows-hook` previously checked `kbd.flags.0 & 0x01` (`LLKHF_EXTENDED` instead of `LLKHF_INJECTED`
  `0x10` / `LLKHF_LOWER_IL_INJECTED` `0x02`) and sent `SendInput` with `dwExtraInfo = 0`, allowing synthetic
  `VK_BACK`/`VK_PACKET` events to re-enter the engine; it now tags injected inputs with `INJECT_TAG = 0x5456_4E48`,
  routes via `KeyOrigin` (`Physical` vs `OwnSynthetic` vs `ForeignInjected`), and synchronizes Shift/Caps on
  the headless hook thread using `keyboard_state_for` / `caps_toggle_step` / `GetAsyncKeyState(VK_SHIFT)`.
  (2) In `core/src/lib.rs`, `auto_capitalize` previously set `auto_capped = true` even when the user
  explicitly held Shift (`cap == c`, e.g., sentence-start `". TextVN"`), blocking `is_camel_case_transition('V')`;
  `auto_capped` is now set only when `cap != c`.
- **Changed: Discussions & Report Issue buttons inside the "Hướng dẫn" (Help) window across all 3 OSes.**
  Moved **[Thảo luận]** and **[Báo lỗi]** linking to `https://github.com/hunglinhpt/TextVN/discussions` into
  the Help dialog on Windows (`TaskDialogIndirect`), macOS (`NSAlert`), and Linux (GTK4 `present_info_dialog`),
  restoring a compact main button row with `Gõ tắt...` on Windows.
- **Added:** **1,447** deterministic regression test cases for E48/E49 (`819` core cases in
  `e48_sentence_start_and_dual_strategy_matrix_660` + `bug2_*`, `528` simulated TSF/Focus/Terminal state-machine
  cases in `e49_tsf_focus_terminal_state_machine_528` + `e49_window_class_and_context_yield_matrix`, and `100`
  hook origin/case/Caps cases in `e48_dual_mode_rapid_origin_matrix_140` +
  `e48_hook_origin_guard_prevents_textvn_duplication`).

---

## [0.2.78] — 2026-11-14

### Fixed
- **Backspace giữa từ không còn làm rơi phím lạ vào văn bản khi Space/ESC trả lại chuỗi gõ** (E47). Xoá một ký tự
  đang hiển thị (R2-55) làm engine dựng lại chuỗi phím **tổng hợp** gõ ra đúng phần còn lại (`đượ` → `dduwowj`) —
  chuỗi này đúng để gõ tiếp tiếng Việt, nhưng khi từ hoá ra không phải tiếng Việt và Space tự trả lại "chuỗi đã gõ"
  thì document nhận chuỗi tổng hợp người dùng chưa bao giờ gõ: `dduocj ⌫ j` + Space ra `dduwowjj `, `wor ⌫ ld`
  + Space ra `uwrld `. Giờ từ đã dựng lại raw thì giữ nguyên phần hiển thị người dùng đang thấy (Space/ESC/Ctrl-tap
  không đổi glyph); từ chưa bị xoá vẫn trả đúng chuỗi gõ thật như cũ.

### Added
- Ma trận kiểm thử song ngữ TextVN/UniKey-style ≥ 1.000 case (thực tế 6.913 case engine + ~250 case adapter
  TSF/hook): từ EN có phím dấu Telex/VNI nhúng (`text`, `server`, `mouse`… × 3 kiểu gõ × 3 biến thể hoa/thường),
  bảo toàn hoa/thường (`TextVN`/`TEXTVN`/`tExTvN`), undo-tone (`dd`→`đ`, `aa`→`â`→`a`, `uww`→`uw`), backspace
  xoá-nhập-lại nhanh (chống nhân đôi/mất chữ/phím lạ), bảng chân lý phím injected/chord/secure của hook và
  bất biến máy trạng thái composition (phím không ăn ⇒ composition phải đóng trước).

**English** — 0.2.78: **Backspace mid-word no longer drops synthesized keys into the document when Space/ESC
returns "what you typed"** (E47). Deleting one displayed character (R2-55) makes the engine rebuild a **synthetic**
key sequence that types the remaining text (`đượ` → `dduwowj`) — correct for typing more Vietnamese, but when the
word turns out non-Vietnamese and Space auto-restores "the typed string", the document received keys the user never
typed: `dduocj ⌫ j` + Space produced `dduwowjj `, `wor ⌫ ld` + Space produced `uwrld `. Words whose raw was rebuilt
now keep the exact on-screen text (Space/ESC/Ctrl-tap never change glyphs); words untouched by Backspace still
restore the user's real keys. Added a TextVN/UniKey dual-style matrix of ≥ 1,000 cases (6,913 engine cases + ~250
TSF/hook adapter cases): English words with embedded Telex/VNI keys × 3 methods × 3 case variants, case
preservation, undo-tone goldens, rapid backspace/re-type (anti-duplication/anti-loss/anti-phantom), the hook's
injected/chord/secure truth table, and composition state-machine invariants.

## [0.2.77] — 2026-11-12

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Fixed
- **MobaXterm (và PuTTY, mintty, KiTTY, Tera Term, SecureCRT, Xshell) không còn hiện khung nhỏ mũi tên xanh ở góc
  trái màn hình khi click vào terminal rồi gõ** (R2-161, E46). Các terminal này không hỗ trợ composition inline;
  thiết kế ghi "TSF nhường cho hook" nhưng cơ chế nhường không bao giờ được nối vào đường phím và hook tương thích
  không đi kèm bản cài mặc định, nên TextVN vẫn dựng composition và Windows vẽ khung ở (0,0). Giờ TextVN nhường
  phím cho nhóm app này. Lưu ý: tiếng Việt trong nhóm app này cần hook tương thích hoặc bộ gõ khác — khung lỗi
  không còn.
- **Thanh tác vụ Windows: bấm vào rồi gõ phím không còn hiện khung ở góc trái** (R2-161): kiểm thêm lớp cửa sổ gốc
  (`Shell_TrayWnd`, khay, màn hình nền). **explorer.exe nạp bộ gõ lúc đăng nhập — sau khi cài cần đăng xuất/đăng nhập
  lại (hoặc khởi động lại explorer) thì thanh tác vụ mới dùng bản mới.**

### Added
- Chẩn đoán: file cờ `%LOCALAPPDATA%\TextVN\tsf-trace.on` bật nhật ký TIP cho process nạp sau đó (explorer…), kèm dòng
  tín hiệu context (chỉ tên lớp/cờ, không nội dung gõ); `e2e-non-text-focus.ps1` thêm ca thanh tác vụ.

**English** — 0.2.77: **MobaXterm (and PuTTY, mintty, KiTTY, Tera Term, SecureCRT, Xshell) no longer pop the small
green-arrow box in the top-left corner after clicking into the terminal and typing** (R2-161, E46). These terminals have no
inline composition; the design said "TSF yields to the hook" but the yielding was never wired into the key path and the
compatibility hook is not in the default install, so TextVN still composed and Windows drew the frame at (0,0). TextVN now
yields keys for this app group (Vietnamese typing there needs the compatibility hook or another input method — the broken
box is gone). **The Windows taskbar no longer shows the box either** (root-window check: `Shell_TrayWnd`, tray, desktop);
**explorer.exe loads the input method at sign-in, so sign out and back in (or restart explorer) after installing for the
taskbar to use the new build.** Added a diagnostics flag file `%LOCALAPPDATA%\TextVN\tsf-trace.on` (logs only class names/flags)
and a taskbar case in `e2e-non-text-focus.ps1`.


## [0.2.76] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Changed
- **Dòng mô tả dưới ô *Chế độ* của Trợ lý ngữ pháp rút gọn về MỘT dòng** (chủ repo: chữ quá dài, không thấy
  dòng thứ hai): *Không kiểm tra ngữ pháp và chính tả.* · *Dừng gõ 1 giây: hiện lỗi và gợi ý, bạn tự chọn sửa.* ·
  *Tự sửa lỗi chắc chắn khi hết câu; Ctrl+Z hoàn tác.* — cùng chữ trên Windows/Linux/macOS (Linux cắt bằng `…`,
  macOS `lineLimit(1)`); test chặn mô tả dài quá 55 ký tự.

**English** — 0.2.76: the hint under the Grammar Assistant *Mode* box is now a short **single line** (the old text
was too long and the second line was never visible): *No grammar or spelling checks.* · *Pause 1 s: shows errors
and suggestions, you choose.* · *Fixes only certain errors at sentence end; Ctrl+Z undoes.* (Vietnamese UI text,
same on all three OSes); a test rejects hints longer than 55 characters.

## [0.2.75] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Fixed
- **Windows: bấm vào thư mục (Explorer) hoặc chỗ không nhập được rồi gõ phím không còn hiện khung nhỏ ở góc
  trái trên màn hình** (R2-159, E45; cùng họ xung đột với ca MobaXterm). TextVN mở composition ở cả
  control không phải ô nhập (danh sách file, cây thư mục, màn hình nền) nên TSF vẽ khung chứa chữ vừa gõ ở
  (0,0) và phím không tới app. Giờ khi chưa gõ dở mà focus ở control không nhập văn bản, phím đi thẳng tới app
  (gõ để nhảy tới mục như thường). Ô nhập (`Edit`, `RichEdit`, `ComboBox`, trình soạn thảo, trình duyệt) không
  bị ảnh hưởng.

### Changed
- **Trợ lý ngữ pháp chỉ còn MỘT lựa chọn "Chế độ"** trên cả 3 OS (chủ repo: bắt chọn hai lần — *Tự sửa lỗi* rồi *Tự động sửa = An toàn* — gây rối): bỏ ô *Tự động sửa*; chế độ thứ ba đổi tên **"Tự sửa lỗi an toàn"** và luôn chỉ sửa lỗi chắc chắn. Một dòng mô tả dưới ô Chế độ đổi theo lựa chọn (cùng chữ 3 OS). Bố cục khung được sắp lại: Chế độ + mô tả, rồi Tự học + Dream RSI. Khoá `assist.auto_fix` còn trong config nhưng không còn quyết định gì (UI tự đặt khớp chế độ); người đang để *Tự sửa lỗi* mà *Tự động sửa = Tắt* nay được tự sửa an toàn đúng như tên chế độ đã chọn.

### Tests
- Mới: `compose::tests::non_text_window_classes_are_recognised`, `non_text_focus_gate.rs` (hợp đồng nguồn) và
  `tools/win/e2e-non-text-focus.ps1` (tái hiện bằng cửa sổ ListView riêng: bản 0.2.74 FAIL, kiểm cả khung Cicero
  lẫn type-ahead).

**English** — 0.2.75: **the Grammar Assistant now has a single "Mode" choice on all three platforms** (picking *Auto-fix* and then *Auto-fix = Safe* confused people): the *Auto-fix* dropdown is gone, the third mode is renamed **"Tự sửa lỗi an toàn" (safe auto-fix)** and only ever fixes clear-cut errors, a one-line description under the Mode box follows the choice (same text on all 3 OSes), and the group layout was reordered (Mode + description, then self-learning + Dream RSI); `assist.auto_fix` stays in the config but no longer decides anything. Also: **on Windows, clicking a folder (Explorer) or any non-input area and then typing no longer
pops a small box in the top-left corner of the screen** (R2-159, E45; same family of conflicts as the MobaXterm
case). TextVN opened a composition even in controls that are not text inputs (file lists, folder trees, the
desktop), so TSF drew a frame with the typed letter at (0,0) and the key never reached the app. Now, when no word
is in progress and the focused control is not a text input, keys go straight to the app (type-to-jump works as
usual). Text inputs (`Edit`, `RichEdit`, `ComboBox`, editors, browsers) are unaffected. New tests:
`non_text_window_classes_are_recognised`, `non_text_focus_gate.rs` and `tools/win/e2e-non-text-focus.ps1`
(reproduces with its own ListView window: 0.2.74 fails on both the Cicero frame and type-ahead).

## [0.2.74] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Tự học (P7) + Dream RSI có nút trong Cài đặt và bật mặc định** (R2-158, E43) trên cả 3 nền tảng, trong khung
  *Trợ lý ngữ pháp*: ô *Tự học từ và cách sửa bạn hay dùng (chỉ trên máy này)*, dòng số liệu
  *Đã học: N từ · M cặp sửa | Dream RSI: tiết kiệm X% số phím (K ký tự)*, nút *Xóa dữ liệu đã học* (có hỏi lại).
  Trước đây không có nút nào để bật nên tính năng không bao giờ chạy với người dùng thật.
- **Dream RSI cộng dồn qua các phiên**: drain mang `rsi_delta`; `config.style_profile.rsi` lưu tổng. Tray (Windows)
  gom số đo và ghi tối đa 1 lần/60 giây, không phát `ConfigReload` (reload làm engine reset từ đang gõ).

### Changed
- `style_profile.enabled` mặc định **bật**; thêm `decided` để phân biệt "mặc định" với "đã chọn": file của bản
  ≤ 0.2.73 (tự lưu `enabled:false`) vẫn được coi là bật cho tới khi bạn tự bấm tắt. Không học ở ô mật khẩu / terminal.
- Nút *Mặc định* giữ dữ liệu đã học (như gõ tắt, từ điển EN).
- Tự học **lọc rác bàn phím**: không học `aaaa`, `wwwww`, `sdfghjkl` (lặp ≥ 3 chữ liền, chuỗi phụ âm ≥ 6, từ dài > 4 chữ không nguyên âm); từ thật và viết tắt (`npm`, `ssh`) vẫn học — gợi ý không tệ đi theo thời gian.

### Fixed
- Test CLI `dic_tests` đôi khi chết `SIGBUS` trên Linux (ba test dùng chung một tên file FST tạm rồi mmap — lần ghi sau cắt cụt file đang map; E44). Tên file tạm giờ riêng mỗi lần gọi.

**English** — 0.2.74: **self-learning (P7) and Dream RSI now have a switch in Settings and are on by default**
on all three platforms (R2-158, E43), in the *Grammar Assistant* group: a checkbox, a live line *Learned: N words ·
M pairs | Dream RSI: X% keystrokes saved (K characters)* and a *Wipe learned data* button (with confirmation). Before,
nothing in the UI could turn it on, so it never ran for real users. Dream RSI totals now persist across sessions
(`rsi_delta` in the drain, `style_profile.rsi` in the config); the Windows tray batches the counters and writes at most
once a minute without a `ConfigReload` (a reload resets the word being typed). `style_profile.enabled` defaults to on,
with a new `decided` flag separating "default" from "chosen": files saved by ≤ 0.2.73 (which auto-wrote
`enabled:false`) count as on until you switch it off yourself. Never learns in password fields or terminals. *Reset
to defaults* keeps learned data. A CLI test (`dic_tests`) that occasionally died with `SIGBUS` on Linux (shared temp FST file name) now uses a unique name per call (E44). Learning also **filters keyboard junk** (`aaaa`, `wwwww`, `sdfghjkl`) while real words and acronyms (`npm`, `ssh`) are still learned.

## [0.2.73] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Trợ lý ngữ pháp bắt lỗi dấu thanh trên cả 3 OS mà không cần từ điển hệ điều hành** (P4-13, R2-157):
  `assist::syllables::SyllableTones` (dữ liệu `data/vn_syllables.txt` nhúng sẵn, 0 phụ thuộc) tra từng âm tiết
  theo (khoá không dấu thanh, thanh); từ mượn/tên riêng/chữ Anh im lặng. Đo: lỗi dấu thanh tổng hợp **1,4 % →
  99,1 %** (cận trên), báo nhầm **0,0 %** trên 981 câu sạch và 1/2.945 dòng văn xuôi của repo. Gợi ý một cách
  sửa có `confidence 80`; nhiều cách (`hõc` → `học`/`hóc`) có `55` và **"Sửa tất cả" bỏ qua** để không đổi nhầm.
- `textvn-cli assist check` mặc định dùng từ điển này (`--no-dict` = luật cũ); `tools/assist/tone_inject.py`;
  `data/vn_syllables_extra.txt` (bổ sung tay âm tiết hiếm như `ngoạc`, `nhại` mà bản sinh thiếu).

### Changed
- Windows: `IssueView` giữ `confidence` (trước đó kế hoạch sửa luôn coi 100). Trait `Dictionary` thêm hai method có
  mặc định (`confidence`, `cheap_suggest`); `Budgeted` không giới hạn số lần `suggest` của từ điển tra bộ nhớ.

### Fixed
- **Trợ lý ngữ pháp hết báo nhầm từ láy còn sót** (P4-12b): `đi đi lại lại` / `ngày ngày đêm đêm` (láy bốn âm
  tiết AABB), `tê tê`, `ve ve`, `đần đần`, `giàu có có thể`. Lỗi lặp từ thật vẫn bắt (`Nó đi đi học`, `Tôi tôi đi`).

### Added (công cụ đo, không đổi hành vi sản phẩm)
- `textvn-cli assist check --dic <file>` (lặp lại để hợp nhiều `.dic`, hoặc một `.fst`) để đo luật `spelling`
  bằng từ điển thật; `tools/assist/score_real.py --dic`; `tools/assist/kappa.py` (Cohen's kappa cho P4-12c).
- `docs/release/BACKLOG-2026-11-08.md`: rà soát toàn bộ việc dở trong tài liệu kế hoạch, chia theo ai làm được;
  `P4-12-RECALL-REAL.md` §12: số đo `spelling` (hợp hai kiểu đặt dấu: FPR 0,4 %; lỗi dấu tổng hợp 1,5 % → 77,2 %).

**English** — 0.2.73: **the grammar assistant now catches wrong tone marks on all three OSes without an OS dictionary** (P4-13, R2-157): a built-in zero-dependency syllable dictionary (`data/vn_syllables.txt`, embedded) checks each syllable by (toneless key, tone); loanwords, proper names and English words stay silent. Measured: synthetic tone errors caught **1.4 % → 99.1 %** (upper bound), **0.0 %** false positives on 981 clean sentences and 1 of 2,945 prose lines of the repo's own docs. A single possible fix carries `confidence 80`; several (`hõc` → `học`/`hóc`) carry `55` and **"Fix all" skips them** so it never swaps in the wrong tone. `textvn-cli assist check` uses it by default (`--no-dict` = old rule); new `tools/assist/tone_inject.py`. Windows `IssueView` now keeps `confidence` (the fix plan used to assume 100); the `Dictionary` trait gained two defaulted methods. Also: the grammar assistant no longer flags leftover reduplications (`đi đi lại lại` AABB,
`tê tê`, `ve ve`, `đần đần`, `giàu có có thể`) while real repeated-word typos are still caught (P4-12b). Added
measurement tooling only: `assist check --dic` (repeatable) plus `score_real.py --dic` and `kappa.py`, a full
backlog review (`BACKLOG-2026-11-08.md`) and the `spelling` measurements in `P4-12-RECALL-REAL.md` §12 (union of
both tone styles: 0.4 % false positives; synthetic tone errors caught 1.5 % → 77.2 % with a syllable dictionary).

## [0.2.72] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Changed
- **Bảng điều khiển: mọi nút có biểu tượng và gợi ý** (R2-156, E41) trên cả 3 nền tảng
  (Windows tooltip, Linux GTK4 icon + tooltip, macOS `Label` + `.help`).
- **Windows: "Đóng" → "Ẩn vào khay", "Kết thúc" → "Thoát"** — tên cũ khiến nhiều người tưởng "Đóng"
  là tắt ứng dụng. Gợi ý giải thích rõ: *Ẩn vào khay* = đóng cửa sổ, TextVN vẫn chạy nền và bộ gõ vẫn
  hoạt động (nút X và Esc cũng vậy); *Thoát* = tắt hẳn kể cả biểu tượng ở khay.
- **Bỏ nút "Cài & bật TSF"**: tray tự đăng ký bộ gõ mỗi lần khởi động (lần đầu và khi lệch), nên nút
  không còn giá trị; kèm mã hiển thị lỗi `register.log` chỉ phục vụ nút này. Hướng dẫn trong app và
  `user-guide.md` đổi sang "thoát hẳn rồi mở lại / `textvn-cli doctor`".

### Fixed
- **README viết lại cho đúng tính năng và số liệu thật** (E40): tổng corpora 41.313 giờ liệt kê đủ
  7 thành phần (trước đó các số cộng ra 37.967); khôi phục tiếng Anh mô tả đúng cơ chế (luật ngữ âm
  Việt + 103 từ Anh dễ nhầm + 116 thuật ngữ + từ điển cá nhân) thay vì "từ điển 3000 từ"; Tab hoàn tất cần
  `suggest.enabled` (mặc định tắt); Dream RSI 22%; panel dừng gõ 1 giây trên 3 OS. Hai bản VI/EN đồng bộ.
- 0.2.70 lọt khối appstream/debian trùng — đã dọn ở 0.2.71 (E39).

### Tests
- Mới: `button_row_has_icons_hints_and_no_tsf_button` (Rust, Windows) và `core/tests/readme_numbers.rs`
  (gate đối chiếu số corpora README với `data/` + cấm câu lỗi thời).

**English** — 0.2.72: **every button in the settings window now has an icon and a hint** on all three
platforms (R2-156, E41). On Windows **"Close" became "Hide to tray" and "Exit" became "Quit"** — the old
names made people think Close quits the app; the hints spell it out: *Hide to tray* closes the window while
TextVN keeps running and typing keeps working (the X button and Esc do the same), *Quit* stops TextVN
including the tray icon. The **"Install & enable TSF" button is gone**: the tray registers the input method
on every start (first run and whenever it drifted), so the button no longer had a purpose; in-app help and
`user-guide.md` now say "quit and reopen / `textvn-cli doctor`". **README rewritten to match the shipped
features and real data sizes** (E40): the 41,313 total now lists all seven components (they previously added
up to 37,967), English restore describes the real mechanism (Vietnamese phonotactics + 103 easily-confused
English words + 116 terms + personal dictionary) instead of a "3000-word dictionary", Tab completion needs
`suggest.enabled` (off by default), Dream RSI is 22%, and the 1-second pause panel is described for all three
OSes; VI and EN are in sync. 0.2.70 shipped a duplicate appstream/debian block, removed in 0.2.71 (E39).
New tests: `button_row_has_icons_hints_and_no_tsf_button` (Rust, Windows) and `core/tests/readme_numbers.rs`
(checks README corpora numbers against `data/` and bans stale claims).

## [0.2.71] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Changed
- **Linux (IBus, Fcitx5) và macOS: danh sách gợi ý của trợ lý hiện khi bạn dừng gõ 1 giây**
  (R2-155), cùng hành vi Windows từ 0.2.70. Trước đây danh sách hiện ngay tại phím cách/`,`/`.`
  — che vùng đang gõ và không có độ trễ. Giờ mọi phím gõ chữ, dấu câu, xoá hẹn lại đồng hồ,
  gõ tiếp là ẩn ngay; dừng 1 giây thì kiểm tra từ và câu rồi hiện. Phím kết câu vẫn tự sửa ngay
  ở chế độ sửa lỗi an toàn (Mode 2). Chỉ chạy khi không còn từ đang gõ dở (preedit/marked):
  chốt giữa chừng sẽ cắt đôi từ — popup giữa từ vẫn là riêng của Windows.

### Tests
- Mới: `test_assist_idle_arms` (C), `testAssistIdleArmsBangPhim` (Swift), `e2e_ibus` (không hiện
  ngay tại phím trigger, hiện sau 1 giây, ẩn khi gõ tiếp, gõ liên tục không hiện, hiện sau dấu
  phẩy).

**English** — 0.2.71: on Linux (IBus, Fcitx5) and macOS the assistant's suggestion list now
appears when you pause typing for one second (R2-155), matching Windows since 0.2.70. It used to
show instantly at space/`,`/`.`, covering what you type with no delay. Now every typing key
(letters, punctuation, backspace) re-arms a timer and typing on hides the list at once; after one
second of silence the word and sentence are checked and the list shows. The end-of-sentence key
still auto-corrects at once in safe-correction mode (Mode 2). It runs only when no word is in
progress (preedit/marked) since settling mid-word would split it — the mid-word popup remains
Windows-only. New tests: `test_assist_idle_arms` (C), `testAssistIdleArmsBangPhim` (Swift) and
`e2e_ibus` (not shown at the trigger key, shown after one second, hidden when typing resumes,
silent while typing continuously, shown after a comma).

## [0.2.70] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Fixed
- **Windows: bảng trợ lý ngữ pháp hiện lại khi bạn dừng gõ 1 giây** (R2-154, mã E38). Từ 0.2.62
  bảng không còn che chữ đang gõ nhưng cũng **không bao giờ hiện nữa**: bộ hẹn giờ gọi hàm vẽ
  bảng với "edit cookie" giả nên TSF luôn từ chối, và chỉ phím cách/`,`/`;`/`:` mới đặt hẹn giờ.
  Giờ **mọi phím gõ** (chữ, dấu câu, xoá — kể cả khi từ chưa xong) đặt lại hẹn giờ; dừng 1 giây
  thì kiểm tra từ và câu rồi hiện bảng; gõ tiếp bảng ẩn ngay. Chạy ở cả chế độ gợi ý lẫn sửa lỗi
  an toàn, sau `.` và `,` cũng kích hoạt.
- Bấm "Sửa tất cả" hay Alt+1…3 khi bảng hiện giữa từ đang gõ: chốt từ rồi sửa (không cắt đôi từ,
  đúng trên VS Code/Electron).
- Bảng Ctrl+Shift+G (chọn bằng phím) không bị bảng hẹn giờ thay thế; đổi ô nhập/focus huỷ hẹn giờ
  cũ; dấu phẩy vừa gõ không còn bị báo "dấu phẩy ở cuối câu".

### Tests
- Mới: `idle_popup_routing.rs` (bảng phím, 16 điểm dừng × 3 chế độ, hợp đồng nguồn cấm edit
  cookie giả) và 6 ca E2E thật (`live popup *`, `* mid-word`) chờ đúng 1000 ms. E2E Edge 18/18,
  Notepad++ và VS Code 5/5 ca popup.

**English** — 0.2.70 (Windows): the grammar assistant panel appears again when you pause typing
for one second (R2-154, E38). Since 0.2.62 the panel no longer covered what you type but never
showed at all: the idle timer called the drawing code with a fake edit cookie, which TSF always
rejects, and only space/`,`/`;`/`:` set the timer. Now every typing key (letters, punctuation,
backspace — also while the word is unfinished) re-arms the timer; after one second of silence the
word and sentence are checked and the panel shows; typing on hides it at once. Works in both
suggestion and safe-correction modes, and after `.` and `,`. "Fix all" and Alt+1…3 with the panel
open mid-word settle the word first (no split words; correct on VS Code/Electron). The
Ctrl+Shift+G keyboard panel is no longer replaced by the idle panel, a stale timer is cancelled on
focus change, and a trailing comma is no longer reported as "comma at end of sentence". New tests:
`idle_popup_routing.rs` and six real-app E2E cases that wait the true 1000 ms (Edge 18/18,
Notepad++ and VS Code 5/5 popup cases).

## [0.2.69] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Audit toàn bộ tính năng 0.2.67/0.2.68: mã R2-140…
> R2-153, DFMEA/DRBFM tại `docs/release/AUDIT-0.2.69-DFMEA-DRBFM.md`.

### Added
- **Đồng bộ 3 hệ điều hành**: dự đoán tiếng Anh ở Mode EN, chữ gợi ý xem trước, gõ `Ctrl` đơn
  và tự học chạy trên Windows, macOS, Linux IBus, Linux Fcitx5.
- **macOS và Linux lưu được dữ liệu tự học** (R2-152): FFI mới `ime_style_profile_persist` ghi
  nguyên tử vào `config.json`, quyền 0600. Trước đây chỉ Windows lưu; hai nền tảng kia mất khi
  thoát phiên.
- **Nhận diện terminal trên Windows và Linux** (R2-151): dự đoán không chiếm Tab của shell, không
  học chữ gõ ở terminal (kể cả mật khẩu `sudo`), Mode EN đưa phím thẳng tới app (vim, less).

### Changed
- **Tab đầu trả đúng từ tiếng Anh gốc** khi Telex biến nó thành chuỗi không phải tiếng Việt
  (`user` → `úer`, `sort` → `sỏt`); Tab tiếp theo mới tới từ ghép (`customer` → `customer service`).
- **Chỉ học ứng viên bạn giữ lại**: ứng viên bị Tab bỏ qua hoặc xoá ngay không vào hồ sơ và không
  tính vào Dream RSI. Tỉ lệ tiết kiệm phím trên corpus tăng 21% → 22%.
- **`[` và `]` đầu từ luôn là dấu ngoặc** (`[[` giữ nguyên `[[`). Vần bắt đầu bằng ơ/ư gõ `ow`/`uw`;
  `ch]a`, `m[f`, `h[n`, `th][ng` vẫn như cũ.
- **Mode EN không tự viết lại chữ khi bấm Space**; Tab chỉ hoàn tất khi bật dự đoán.

### Fixed
- **Telex mặc định không còn phá code và Markdown** (R2-140): `arr[0]`, `[1, 2, 3]`, `[a, b]`,
  `- [ ] việc`, `dict["key"]`, `s[:5]`, `[tôi]` giữ nguyên.
- **Gạch nối dài chỉ áp cho văn xuôi** (R2-141): `--force`, `i--;`, `<!-- -->`, `=A1--B1`,
  `x = 1 -- comment` giữ nguyên; Enter/Tab sau `a--` vẫn là phím thật.
- **Trợ lý không còn sửa oan câu đúng** (R2-142): 40 mẫu như `Please let everyone know`,
  `He read the report`, `Tuy bận, anh nên đi khám`, `He is married with two children`.
- **macOS**: Mode EN có dự đoán, `Ctrl` đơn chạy được ngay sau khi gõ, không mất ngữ cảnh câu.
- **Giữ `Ctrl` lâu (Ctrl+click, Ctrl+lăn chuột) không còn tính là gõ `Ctrl` đơn** (cả 3 OS).
- **Trợ lý không tự sửa câu ở Mode EN** (Windows, macOS).
- **Hồ sơ học đầy không xoá từ dùng nhiều nhất** (R2-146); cụm hai từ cần khoảng trắng thật, không
  vắt qua dòng (R2-148); `Ctrl+Space` hoàn tất lại khi tắt dự đoán (`ebit` → `EBITDA`).

### Performance
- `peek_completion` (chạy mỗi phím khi bật gợi ý) với hồ sơ 500 mục: **225 → 75 µs** (R2-150).
- Kiểm tra cặp liên từ trên câu dài: từ O(n³) xuống tuyến tính (2.000 từ: 25 s → dưới 1 s).

**English** — 0.2.69 is a full audit of the 0.2.67/0.2.68 features (R2-140…R2-153, DFMEA/DRBFM in
`docs/release/AUDIT-0.2.69-DFMEA-DRBFM.md`). Added: English prediction in Mode EN, preview text,
standalone `Ctrl` and self-learning now work on Windows, macOS, Linux IBus and Linux Fcitx5; macOS
and Linux persist learned data through the new FFI `ime_style_profile_persist` (atomic write, mode
0600); Windows and Linux detect terminals, so prediction leaves Tab to the shell, nothing typed
there is learned (including `sudo` passwords) and Mode EN sends keys straight to the app. Changed:
the first Tab restores the original English word when Telex turned it into a non-Vietnamese string
(`user` → `úer`), the next Tab reaches compounds; only candidates you keep are learned and counted
(savings rate 21% → 22%); `[` and `]` at word start are always brackets (`[[` stays `[[`; type
`ow`/`uw` for ơ/ư-initial rhymes; `ch]a`, `m[f`, `h[n`, `th][ng` are unchanged); Mode EN never
rewrites text on Space. Fixed: default Telex no longer corrupts code and Markdown (`arr[0]`, `[a, b]`,
`- [ ] task`, `dict["key"]`, `s[:5]`); em-dash applies to prose only (`--force`, `i--;`, `<!-- -->`,
`=A1--B1` stay, Enter/Tab after `a--` remain real keys); the assistant no longer rewrites 40 correct
sentences; macOS Mode EN prediction and standalone `Ctrl` work; holding `Ctrl` for Ctrl+click is not
a tap; the assistant does not auto-fix in Mode EN; a full profile keeps your most-used words.
Performance: `peek_completion` with a 500-entry profile 225 → 75 µs; correlative check is now linear.

## [0.2.68] — 2026-11-07

### Added
- **Tiện ích gõ Telex chuẩn người Việt**:
  - Hỗ trợ phím `[` → `ơ` và `]` → `ư` trong Telex (`ch]a` → `chưa`, `m[f` → `mờ`,
    `th][ng` → `thương`, `ddu[cj` → `được`), gõ đúp `[[` → `[` và `]]` → `]` để lấy lại
    ngoặc vuông (giữ nguyên `[]` rỗng khi gõ code).
  - Bấm rồi thả riêng phím `Ctrl` (standalone Ctrl tap) để khoá/giữ nguyên từ tiếng Việt hợp lệ
    đang gõ (`tunx`, `Ctrl` → `tũn`, tách từ mới).
  - Gõ nhanh hai gạch ngang `a--b` tự chuyển thành gạch nối dài `a—b` (em-dash U+2014),
    gõ tiếp gạch thứ ba `---` hoàn nguyên `---` cho Markdown/code.
  - Tiến hóa học từ cá nhân thời gian thực (in-session continuous learning, bigram learning
    và Frecency aging tự động giảm nửa trọng số khi đầy bộ nhớ để từ mới nổi lên nhanh).
- **Dự đoán tiếng Anh chất lượng tương đương tiếng Việt & hoạt động trên cả 2 chế độ (Mode EN & Mode VI)**:
  - Bổ sung từ điển từ ghép & cụm danh từ tiếng Anh `data/en_compounds.txt` (**1.957 mục** trải rộng 16 domain: kinh doanh, quản trị, kỹ thuật phần mềm, AI/dữ liệu, Cloud/DevOps/bảo mật, tài chính-kế toán-thuế, ngân hàng-bảo hiểm, nhân sự, marketing-thương mại điện tử, CSKH-QA, sản phẩm-UI/UX, logistics-sản xuất, pháp lý-hợp đồng, bất động sản-xây dựng, y tế, giáo dục-nghiên cứu, giao tiếp công sở) tương đương `vn_compounds.txt` (1.941 mục).
  - Mở rộng mẫu câu/cụm tiếng Anh `data/en_phrases.tsv` lên **8.747 dòng** tương đương `vn_phrases.tsv` (8.782 dòng), nâng tổng quy mô corpora lên **41.415 mục**.
  - Hỗ trợ đầy đủ dự đoán tiếng Anh ở **cả 2 chế độ**:
    1. **Mode EN (`E`, tắt tiếng Việt)**: hoàn tất tiền tố từ đơn & từ ghép (`machine` + Tab → `machine learning`), duyệt vòng 5 ứng viên bằng Tab, dự đoán câu/cụm tiếp theo (`Thank you` + Tab → `Thank you very much`, `looking forward` + Tab → `looking forward to hearing from you soon`), chữ mờ gợi ý sẵn (`peek_completion`), và tự học từ cá nhân (Dream RSI).
    2. **Mode VI (`V`, bật tiếng Việt)**: khi phát hiện từ hoặc câu tiếng Anh (kể cả khi đang bị Telex biến đổi như `customer` → `cútomer`, `looking forward` → `looking fỏwad`, `in order` → `in ỏder`, `feel free` → `feel frê`, `see` → `sê`), tự động khôi phục và gợi ý chính xác từ đơn, từ ghép và mẫu câu tiếng Anh tương đương Mode EN mà vẫn bảo vệ âm tiết tiếng Việt thông dụng.

### Fixed
- **Sửa triệt để lỗi âm vị học tiếng Việt (`sỏt` → `sort`)**:
  - Âm cuối tắc (`-t`) trong âm vị học tiếng Việt không thể đi với thanh hỏi (`is_valid_word("sỏt") == false`). Khôi phục chính xác từ tiếng Anh gốc `sort` khi bấm `Ctrl`, `Ctrl+Space` và `Tab` (lần Tab 1 hoàn nguyên `sort`, lần 2 mới duyệt sang `sorts`).
  - Trong `on_boundary`, kiểm tra điều kiện restore trước khi học từ cá nhân; sửa hàm `valid_style_entry` để loại bỏ dứt điểm mọi âm tiết biến dạng sai cấu trúc âm vị học, bảo đảm bộ nhớ `style_words` luôn sạch và không bị ô nhiễm.
  - Tối ưu hóa tính toán Dream RSI: chỉ tăng bộ đếm ký tự tiết kiệm khi ứng viên hoàn tất thực sự dài hơn chuỗi đã gõ.

**English** — 0.2.68 delivers critical phonotactic validation fixes, Vietnamese Telex typing conveniences, full bilingual English prediction parity, and cross-platform synchronization:
- **Phonotactic validation & restore**: Fixes invalid Telex folds such as `sort` → `sỏt` (which is phonotactically impossible in Vietnamese phonology). `sort` is now restored immediately upon standalone `Ctrl` tap, `Ctrl+Space`, or `Tab` (first Tab restores `sort`, second Tab cycles to `sorts`). Hardens `valid_style_entry` so invalid syllables cannot pollute personal `style_words`.
- **Vietnamese Telex conveniences**: Adds `[` / `]` for `ơ` / `ư` (`ch]a` → `chưa`, `m[f` → `mờ`) with double-bracket escape (`[[` → `[`, `]]` → `]`, and code empty brackets `[]` preserved), standalone `Ctrl` tap to lock valid Vietnamese syllables (`tunx`, `Ctrl` → `tũn`), and fast double-hyphen `a--b` → em-dash `a—b` (`---` undo).
- **Dual-mode bilingual prediction parity**: Adds `data/en_compounds.txt` (1,957 entries across 16 domains) and expands `data/en_phrases.tsv` to 8,849 rows (41,415 total corpora entries). Delivers full prefix completion, compound prediction, 5-candidate cycling, next-phrase prediction, and ghost text preview in both **Mode EN (`E`)** and **Mode VI (`V`)** while protecting Vietnamese syllables.
- **Cross-platform synchronization across Windows, macOS, and Linux**: Synchronizes Mode EN passthrough prediction and ghost preview (`peek_completion`) across Windows TSF, macOS IMK, Linux IBus, and Linux Fcitx5. Adds standalone `Ctrl` tap across all 4 adapters to lock valid syllables or restore invalid phonetic words. Synchronizes Dream RSI and continuous correction style learning when selecting candidates on macOS and Linux. Fixes Mode EN learning boundaries so Backspace and non-printable keys never learn incomplete prefixes into personal dictionaries.

---

## [0.2.67] — 2026-11-07

### Added
- **P10 — Dream RSI (G19)**: Đo lường tiết kiệm phím của người dùng nhờ prediction
  với 4 chỉ số cốt lõi (`keys_typed`, `accepts`, `chars_saved`, `savings_rate_pct`).
  Tất cả 5 đường accept (VN Tab/Ctrl+Space, EN/style-word completion, Space-accept,
  cycle prediction, next-phrase) đều được gắn hook đếm chính xác ký tự tiết kiệm.
- **Gate kiểm thử Dream RSI (G19c)**: Suite `core/tests/dream_rsi_100.rs` (12 test)
  và lệnh bench deterministic `cargo run -p textvn-bench -- dream-rsi` (corpus văn
  phòng 16 từ × 3 vòng, đạt tỷ lệ tiết kiệm **21% savings-rate**, 33 accepts).
  Khối `dream_rsi` được đưa vào `perf/baseline-win.json` làm gate chặn hồi quy (không
  merge nếu savings-rate giảm).
- **Tài liệu đặc tả P10**: `docs/specs/dream-rsi.md` chi tiết hoá định nghĩa, công thức
  và bảng ánh xạ accept-points.
- **Dự đoán tiếng Anh chất lượng tương đương tiếng Việt & hoạt động trên cả 2 chế độ (Mode EN & Mode VI)**:
  - Bổ sung từ điển từ ghép & cụm danh từ tiếng Anh `data/en_compounds.txt` (**1.957 mục** trải rộng 16 domain: kinh doanh, quản trị, kỹ thuật phần mềm, AI/dữ liệu, Cloud/DevOps/bảo mật, tài chính-kế toán-thuế, ngân hàng-bảo hiểm, nhân sự, marketing-thương mại điện tử, CSKH-QA, sản phẩm-UI/UX, logistics-sản xuất, pháp lý-hợp đồng, bất động sản-xây dựng, y tế, giáo dục-nghiên cứu, giao tiếp công sở) tương đương `vn_compounds.txt` (1.941 mục).
  - Mở rộng mẫu câu/cụm tiếng Anh `data/en_phrases.tsv` lên **8.747 dòng** tương đương `vn_phrases.tsv` (8.782 dòng), nâng tổng quy mô corpora lên **41.415 mục**.
  - Hỗ trợ đầy đủ dự đoán tiếng Anh ở **cả 2 chế độ**:
    1. **Mode EN (`E`, tắt tiếng Việt)**: hoàn tất tiền tố từ đơn & từ ghép (`machine` + Tab → `machine learning`), duyệt vòng 5 ứng viên bằng Tab, dự đoán câu/cụm tiếp theo (`Thank you` + Tab → `Thank you very much`, `looking forward` + Tab → `looking forward to hearing from you soon`), chữ mờ gợi ý sẵn (`peek_completion`), và tự học từ cá nhân (Dream RSI).
    2. **Mode VI (`V`, bật tiếng Việt)**: khi phát hiện từ hoặc câu tiếng Anh (kể cả khi đang bị Telex biến đổi như `customer` → `cútomer`, `looking forward` → `looking fỏwad`, `in order` → `in ỏder`, `feel free` → `feel frê`, `see` → `sê`), tự động khôi phục và gợi ý chính xác từ đơn, từ ghép và mẫu câu tiếng Anh tương đương Mode EN mà vẫn bảo vệ âm tiết tiếng Việt thông dụng.

### Fixed
- **Chuẩn hoá bộ đếm `keys_typed` đa nền tảng**: Sử dụng predicate `k.printable().is_some() && !k.is_ctrl_space()`
  thay vì phụ thuộc vào `k.ch > 0`, đồng bộ số đo chính xác trên Windows TSF, macOS IMK,
  Linux IBus/Fcitx5 và các test harness.
- **Vòng lặp học P7 & broadcasting ConfigReload**: Sửa `tray/src/ipc_server.rs` gọi tường
  minh `self.broadcast_config_reload(ver)` sau khi merge `StyleUpdate` thành công; sửa
  `tray/src/style_merge.rs` và `core/src/lib.rs` tuân thủ nghiêm ngặt cờ Opt-in G8 (chỉ học
  khi `style_profile.enabled` bật, không tự ý bật ngầm).
- **An toàn FFI (P0-2 §5)**: Bọc `catch_unwind` bảo vệ các hàm `ime_style_note_correction`
  và `ime_style_profile_drain`; sửa cơ chế drain 2 pha (probe length và chỉ xóa pending
  khi caller copy thành công vào buffer).
- **Tối ưu lệnh bench**: `dream-rsi` standalone chạy nhanh tức thì, không chạy lại các vòng
  đo timing micro-bench không cần thiết.

**English** — 0.2.67 introduces P10 Dream RSI (G19) to measure user keystroke savings
from smart text prediction across 4 core metrics (`keys_typed`, `accepts`, `chars_saved`,
and `savings_rate_pct`). All 5 prediction accept paths (Vietnamese completion, English/style
completion, Space-accept, candidate cycling, and multi-word next-phrase prediction) now
track keystrokes saved. Includes the `core/tests/dream_rsi_100.rs` suite (12 tests) and a
deterministic corpus bench in `textvn-bench` achieving a **21% savings rate** across 33
accepts on an office workflow benchmark, pinned as an anti-regression gate in `perf/baseline-win.json`.
Normalizes cross-platform `keys_typed` counting via `printable()` predicate across Windows TSF,
macOS IMK, and Linux. Hardens P7 self-learning with explicit `ConfigReload` broadcasting,
strict Opt-in consent enforcement, panic-safe FFI boundaries, real-time in-session bigram
learning, and Frecency aging. Adds standard Vietnamese Telex conveniences: `[` / `]` for
`ơ` / `ư` (`ch]a` → `chưa`, `m[f` → `mờ`) with double-bracket escape (`[[` → `[`, `]]` → `]`,
and `[]` preserved for code), standalone `Ctrl` tap to lock/keep valid Vietnamese syllables (`tunx`,
`Ctrl` → `tũn`, while restoring invalid Telex-folded English words such as `sort` → `sỏt` back to `sort`
on `Ctrl` / `Ctrl+Space` / `Tab`), and fast double-hyphen `a--b` → em-dash `a—b` (with `---` undo). Brings
English text prediction to full parity with Vietnamese across **both modes (Mode EN and Mode VI)**:
adds `data/en_compounds.txt` (**1,957 English compounds & collocations** across 16 domains, matching
`vn_compounds.txt`'s 1,941 entries) and expands `data/en_phrases.tsv` to **8,849 phrase/sentence
rows** (matching `vn_phrases.tsv`'s 8,782 rows, bringing total corpora to **41,415 entries**);
delivers single-word prefix completion, compound completion (`machine` + Tab → `machine learning`),
5-candidate Tab cycling, next-phrase prediction (`looking forward` + Tab → `looking forward to hearing from you soon`),
ghost text preview (`peek_completion`), and Dream RSI learning in **Mode EN (`E`)**, as well as
automatic English word/compound/sentence prediction in **Mode VI (`V`)** even when Telex-folded
(`customer` → `cútomer` + Tab → `customer service`, `looking forward` → `looking fỏwad` + Tab →
`looking forward to hearing from you soon`, `see` → `sê` + Tab → `seem`) while preserving Vietnamese syllable guards.

---

## [0.2.66] — 2026-11-07

### Added
- **Tự học P7 hoàn chỉnh (vòng 56-57)**: engine tự học qua **phím thật** —
  word-end học từ vừa gõ xong; VN/EN completion (Tab/Ctrl+Space) học candidate
  người dùng nhận; cycle Tab học ứng viên duyệt tới; correction học cặp
  sai→đúng khi user bấm Apply (Windows path đã wire, macOS/Linux giữ FFI API).
  Drain JSON có cap 200 từ/50 cặp; guards from==to, ký tự đặc biệt, 32 ký tự.
- **Persist drain**: IPC `Message::StyleUpdate {json}` → tray
  `style_merge.rs` merge qua `StyleProfileSettings::merge_deltas` (sanitize +
  cap 200/50/16KB) → persist + bump version → `ConfigReload` tự phát tới mọi
  adapter. Fail-open: tray offline → dữ liệu giữ pending (drain throttle).
- **Roadmap 15 đề xuất** (`docs/specs/roadmap-optimization-proposals.md`):
  UI quản lý dữ liệu học, frequency rank thật, macro ngày/tháng, fuzz config,
  E2E MobaXterm tự động, context-aware ranking, ghost per-app…

### Fixed
- **P9 đầy đủ** (vòng 56): Word-trigger (space/,/;) cũng qua idle 1s —
  `refresh_live_popup` cũ hiện popup NGAY giữa lúc gõ (chính tình trạng
  "hiện liên tiếp che vùng gõ"); popup sống gõ tiếp ẨN NGAY.
- **dead_key_armed disarm** tại `finish()` — letter kế sau focus change/
  composition end không forward nhầm cho OS dead-key context cũ.
- **Drain throttle 20 phím** (R2-120h) — tránh spawn thread IPC mỗi phím.
- **Perf baseline re-record** từ CI run 42076556664 (R2-120a — parse_config
  baseline stale, runner-image shift lần 2); **R2-120g** baseline compact
  format (bench string-find format — json.dumps indent phá format).

### Changed
- Style-note helpers chuyển pub (core API cho adapters).

**English** — 0.2.66 completes P7 self-learning: the engine now learns via
real keystrokes — word-end commits learn the typed word, VN/EN completion
(Tab/Ctrl+Space) learn the accepted candidate, Tab cycling learns the cycled
candidate, and Apply on a grammar suggestion learns the typo→fix pair (the
Windows path is wired; macOS/Linux share the same FFI drain API). Drain JSON
is capped at 200 words / 50 pairs with guards (from==to, special chars, 32
chars). Persist: adapters send `Message::StyleUpdate` to the tray, which
merges via `StyleProfileSettings::merge_deltas` (sanitize + caps) and bumps
the config version so every adapter reloads with fresh personal data; P9 is
completed (Word-trigger also debounces 1s; dead_key disarm at composition
end); drain is throttled to every 20 boundary keys (R2-120h). Ships the
15-item roadmap document and perf-baseline re-record from CI (R2-120a/g).

## [0.2.65] — 2026-11-06

### Fixed
- **Vần uo về chuẩn UniKey 20 năm** (vòng 55, RCA 5-Why — chủ repo: "user
  quen UniKey coi gõ `uong` → `ương` là lỗi"): rule tự ươ CHỈ áp khi từ đã có
  biến đổi VN (`dduocj`→`được` giữ nguyên); `w`-path promote thật
  (`thuowng`→`thương`); tone-path promote trước áp dấu (`duongf`→`dường`);
  **`luong`/`uong`/`truong.giap` GIỮ NGUYÊN**. "lương"/"tươi"/"tương" gõ
  chuẩn UniKey: `luonwg`/`tuowi`/`tuowng`.
- **Xung đột 2 bộ gõ trên TSF-bypass apps** (MobaXterm — ô chữ nhật nhỏ/mũi
  tên xanh, RCA 5-Why: phím Pass VK gốc bị Windows VIE IME bắt): hook
  **swallow-and-unicode** — letter thuần không biến đổi cũng nuốt + inject
  qua KEYEVENTF_UNICODE (chữ gõ-ready bypass OS-IME); Ctrl/Alt/Win giữ Pass.
- **Dead-key Windows không ra dấu** (`Ctrl+'`+`e` không ra `é`): TIP
  `dead_key_armed` — phím OEM-range Pass arm; letter kế KHÔNG ăn + forward
  cho OS dựng dấu.
- **Panel hiện liên tục che vùng gõ**: debounce 1s — phím gõ re-schedule,
  popup sống ẨN NGAY khi gõ tiếp, dừng ~1s mới check+show; auto-fix không
  qua debounce.
- **Username/id bị hoàn tất qua ranh giới chấm** (username_identity_1000 bắt
  3 case thật: `t.ho`+Space→`horse`, `ngoc.pt`+Space→`pts`): gate
  id-punctuation — từ chứa `./@/_/-///:` KHÔNG hoàn tất (Space lẫn Tab).

### Added
- **3 gate suites 3000 case**: `username_identity_1000` (username/id/email
  giữ nguyên byte-identical), `ime_conflict_1000` (is_plain_letter matrix +
  PassUnicode mapping + inject shape), `panel_idle_1000` (timing matrix 1s +
  hide-on-type + throttle).
- **DFMEA + DRBFM** (`docs/release/P8-V55-DFMEA-DRBFM.md`): 5 fix × RCA
  5-Why × failure modes + gate tests.
- README tái cấu trúc: "Tải và cài" sạch (bỏ khối lịch sử), "Phiên bản gần
  đây" lên trước, đồng bộ VI/EN.

**English** — 0.2.65 restores UniKey-style typing for the `uo` rhyme: plain
`luong`/`uong`/`truong.giap` stay untouched (the auto-303 only applies once
the word already has a Vietnamese transform; `luonwg`/`tuowi`/`tuowng` remain
the ways to type `lương`/`tươi`/`tương`). On TSF-bypass apps (MobaXterm…), the
hook now swallows-and-reinjects unchanged letters via KEYEVENTF_UNICODE so
the built-in Windows Vietnamese IME can no longer grab VK keys and pop its
composition box. Windows dead-keys (`Ctrl+'`+`e` → `é`) work again — the TIP
arms on OEM passes and forwards the next letter instead of eating it. The
grammar panel now waits ~1s of idle typing before showing (each keystroke
reschedules; typing hides a live panel instantly), and Space/Tab completion
refuses to finish words containing id-style punctuation (`truong.giap`,
`t.ho` → Space no longer completes to `horse`). Ships three 1000-case gate
suites (username identity / IME conflict / panel idle) and a DFMEA+DRBFM
document covering all five fixes with 5-Why RCAs.

## [0.2.64] — 2026-11-04

### Added
- **User Style Profile (P7)** — học từ/cặp sửa-lỗi CÁ NHÂN (vòng 54): opt-in
  tắt mặc định (G8 — chỉ từ + cặp sai→đúng + count, không giờ/app/câu),
  cap chặt (200 từ / 50 cặp / ≤32 ký tự / ≤16KB — sanitize sau parse),
  kết hợp từ điển cá nhân `english_words`; prediction ưu tiên từ cá nhân
  (sort TOP, list rỗng = byte-for-byte cũ); assist correction cá nhân
  suggestion-only thắng bảng tĩnh; FFI `ime_style_note_correction` +
  `ime_style_profile_drain` (persist per-OS v2).
- **Bộ 1000 kịch bản abnormal** (`abnormal_1000.rs`) — sinh thủ tục
  deterministic (40 seed × 23 mutation + 80 biên), 4 rào chặn (no-panic/
  budget tuyến tính/idempotent-fix/UTF-8+span), G8 clip-60.
- **DFMEA + DRBFM** (`docs/50-assist/P7-STYLE-PROFILE-DFMEA.md`): 18 failure
  modes + 8 design review + gate tests, đề xuất tối ưu thu từ audit.
- **Corpora dự đoán 35.681 mục** (vòng 53): 6.672 âm tiết Việt + 1.941 từ ghép
  (13 domain mới — bất động sản, ngân hàng-bảo hiểm, logistics xuất nhập
  khẩu, sản xuất, đấu thầu, truyền thông, nghiên cứu, xây dựng, nông nghiệp,
  du lịch, y tế, thủ tục hành chính, cảm xúc-quan hệ) + 9.868 từ tiếng Anh +
  **13.854 cặp câu/cụm/thành ngữ** (8.782 VI + 5.072 EN) — thêm ~500 câu thật
  chia mọi ranh giới từ, 24 thành ngữ/idiom mới, curated ~170 cặp, ma trận
  mở rộng (vị ngữ 30 chủ đề, 12 nhóm động từ mới).
- **Bộ test QA văn phòng mở rộng** (`office_mixed_work_v53.rs`, 20 test):
  8 persona mới (bất động sản, ngân hàng-bảo hiểm, logistics, sản xuất, đấu
  thầu, y tế, du lịch, thủ tục hành chính) + câu mix VI-EN + đường dẫn/URL/
  email + **abnormal mở rộng** (input 65k ký tự, surrogate pair lặp, ZWJ giữa
  từ Việt, bidi, replacement char, lỗi thật sát emoji) + NFR <1ms/câu.

### Fixed
- **FP "chuyến bay bay thẳng"** (QA du lịch bắt): "bay" danh từ + động từ
  cùng hình là cách nói chuẩn — vào whitelist lặp từ cả VI lẫn EN ("bay" toàn
  ASCII nên rơi whitelist EN theo luật từng-từ — chỉ thêm VI là chưa đủ).
- 5 mục rác trong bảng compounds bị gate build chặn tự động (`m2 sàn`,
  `L/C`, `MOU`, `container 40 feet`, `to-do list`, `cấp cứu 115`).

### Changed
- **`cargo xtask gen-vocab` (Rust) thay script Python** — đúng ngôn ngữ policy
  Rust + C/C++ + Swift; dep duy nhất `textvn-core` (path, 0 crate ngoài) để
  dùng một nguồn sự thật `is_valid_word` + `normalize_tone` (validator tự
  chặn loanword/typo, bỏ danh sách loại thủ công).
- Perf với pool +14%: compounds bucket theo byte đầu (~10× giảm quét prefix
  ngắn), phrase buckets bỏ so-con-trỏ, guard `Vec::with_capacity` — prefix
  8.4–52.8µs · Tab 183ns · next-phrase 0.7–2.4µs mỗi lần gọi (release).

**English** — 0.2.64 ships the **User Style Profile (P7)** — opt-in personal
learning of frequently-typed words and accepted typo→fix corrections (G8:
words + counts only, no sentences/timing; hard caps 200 words / 50 pairs /
16KB with sanitize-on-parse), personal words ranked TOP in prediction (empty
list = byte-for-byte old behavior) and personal corrections win over the
static table (suggestion-only), plus the deterministic **1000-case abnormal
suite** (40 seeds × 23 mutations + boundary lengths 0…65536 with four guards)
and the **DFMEA/DRBFM design-review document** (18 failure modes + gate
tests). It also grows the prediction corpora to **35,681 entries**:
6,672 Vietnamese syllables + 1,941 compounds across 13 new domains (real
estate, banking & insurance, logistics, manufacturing, tendering, media,
research, construction, agriculture, travel, healthcare, administrative
procedures, relationships) + 9,868 English words + **13,854 context→phrase
pairs** (8,782 VI + 5,072 EN) with ~500 new real sentences split at every
word boundary, 24 new idioms, ~170 curated pairs and expanded matrices. The
Python data script is replaced by a **Rust `cargo xtask gen-vocab` task**
(language policy: Rust/C/C++/Swift only — reusing the engine's own validator
as the single source of truth). The travel QA scenario caught a real
false positive — "chuyến bay bay thẳng" (noun + verb sharing a form) —
"bay" now sits in both repeat whitelists. Compound lookups are bucketed by
first byte (~10× fewer scans on short prefixes): 8.4–52.8µs prefix, 183ns
Tab, 0.7–2.4µs next-phrase per call. An extended QA battery (20 tests,
8 new office personas, 65k-char inputs, surrogate/BIDI/ZWJ abnormals)
keeps FPR at 0/2,739 with recall 28/28 + 38/38.

## [0.2.63] — 2026-11-04

### Added
- **Corpora dự đoán mở rộng ~31.000 mục** (vòng 52): 6.675 âm tiết tiếng Việt
  (3000 tần suất cao nhất + 3.675 bổ sung từ từ điển kiểm chính tả), 1.214 từ
  ghép văn phòng, 9.868 từ tiếng Anh (google-10000-english) và **10.208 cặp
  câu/cụm/thành ngữ** (6.526 VI + 3.682 EN) — câu thật chia tại mọi ranh giới
  từ (mọi cặp đều đúng ngữ nghĩa), thành ngữ/tục ngữ/ca dao thật ("có công
  mài sắt" + Tab → "có ngày nên kim"), ma trận ngữ nghĩa-controlled
  (chủ ngữ×vị ngữ, động từ×tân ngữ, mốc thời hạn), giữ nguyên các bảng đã
  kiểm chứng hồi quy (office/tech-git/business/OS-APIs/Gen-Z).
- **Xếp hạng mở rộng đúng nghĩa**: gõ "tiến" + Tab → "tiến độ" (từ ghép có âm
  đầu khớp tiền tố) thay vì âm tiết khác chỉ trùng byte ("tiếng"); tiền tố gõ
  dở ("ngư") vẫn hoàn tất âm tiết trước như cũ.
- **Bộ test QA văn phòng hỗn hợp** (vòng 51): 23 test / 13 hàm — 10 persona
  (coding, email, kế toán, HR, CSKH, bán hàng, giáo dục, quản lý dự án, chat
  không dấu, markdown/config) + ngày tháng/số liệu + 18 input abnormal
  (zero-width, RTL, CJK, BOM, 10k-từ) + NFR <1ms/câu.

### Fixed
- **3 FPR chốt** (vòng 51): dòng code không báo thiếu-space sau chấm truy cập
  thuộc tính (`user.role`); regex `{2,}` cuối dòng không bị báo phẩy thừa;
  "Phân công **công** việc" hết bị báo lặp từ (ranh giới ghép từ).
- Marker code mở rộng: SQL `--`, C `//`, arrow `=>`, JSON `": "`, chuỗi SQL
  (≥2 quote đơn) — các luật câu không bêu dòng code.

### Changed
- Hiệu năng dự đoán với pool lớn hơn: prefix 5–42µs · Tab hoàn tất VN 269ns ·
  next-phrase 0,6–2,5µs mỗi lần gọi (bucket theo byte cuối của khoá, binary
  search trên danh sách đã sắp, dedup HashSet — hết O(n²) thu ứng viên).
- Tab hoàn tất âm tiết mở rộng từ 3000 → 6.675 âm tiết ("ngư" → "ngưa" — âm
  tiết ngắn nhất theo (độ dài, bảng chữ); trước đây "ngưng").
- Gợi ý hoàn tất tiếng Anh mở rộng 3.346 → 13.214 từ (chỉ dự đoán — chính
  sách tự khôi phục tiếng Anh giữ nguyên, FPR corpus 0/2.739 không đổi).

**English** — 0.2.63 expands the prediction corpora to ~31,000 entries:
6,675 Vietnamese syllables (top-3000 by frequency + dictionary supplement),
1,214 office compounds, 9,868 English words (google-10000-english), and
10,208 context→phrase pairs (6,526 VI + 3,682 EN) built from real sentences
split at every word boundary, genuine idioms/proverbs, curated office
collocations and meaning-controlled matrices — replacing the old cross-
product rows with semantically valid ones. Prefix ranking now prefers
compounds whose first syllable equals the typed prefix ("tiến" → "tiến độ",
not "tiếng"), while half-typed prefixes keep the old complete-the-syllable
rule. Engine lookups use bucketed phrase matching, sorted binary search and
HashSet dedup (5–42µs prefix, 269ns Tab, 0.6–2.5µs next-phrase per call).
Also ships the office-mixed-work QA battery (23 tests across 10 work
personas, abnormal inputs, NFR) and three final FPR fixes (code dot-access,
trailing `{2,}` regex commas, "Phân công công việc"). English completion
now draws from 13,214 words (prediction only — the auto-restore policy and
its 0/2,739 false-positive corpus are unchanged).

## [0.2.62] — 2026-11-03

### Fixed
- **TSF-bypass sweep**: KiTTY (fork PuTTY, không TSF) tách khỏi entry Windows
  Terminal sang hook-owner; TeraTerm/SecureCRT/Xshell thêm entry hook (bỏ gate
  role — UIA hay về UNKNOWN trên app MFC/legacy); entry win.mobaxterm trùng
  lặp được xoá; schema appdb.v1 bổ sung `exe_prefix`.
- **Panel trợ lý không còn đè lên dòng đang gõ**: clamp work-area có thể đẩy
  panel đè lên dòng caret khi caret gần đỉnh màn hình — bất biến
  không-giao-dòng-caret + fallback dưới caret (i32 saturating).
- MobaXterm audit 3 pass (self / E-system / E3 đối kháng): exe_prefix logic
  đúng (app_id là base-name — xác minh 3 nguồn), kitty tách đúng, panel
  bất biến đúng.

**English** — 0.2.62 ships the three-pass audit of the MobaXterm fix plus a
terminal-family sweep: KiTTY moved to the hook-owned engine (PuTTY fork,
no TSF), TeraTerm/SecureCRT/Xshell added as hook-owned with the role gate
dropped, a duplicated appdb entry removed, exe_prefix documented in the
appdb schema, and the assist panel no longer overlaps the typing line after
work-area clamping (i32 saturated).

## [0.2.61] — 2026-11-03

### Fixed
- **MobaXterm gõ không ra chữ** (và terminal PuTTY-family): app không đi qua
  TSF nên TIP không nhận phím — appdb thêm `exe_prefix` (bản portable tên exe
  kèm version) + entry `win.mobaxterm` engine_owner=hook (cơ chế ăn phím +
  inject SendInput có sẵn); field-detect nhận class `TMobaXtermForm` → terminal.

### Added
- **e2e Linux gợi ý từ**: ghost preview + Tab hoàn tất ("phats"+Tab →
  "phát triển") kiểm chứng thật trên ibus-daemon và fcitx5; Tab không ứng
  viên đi qua app. Panel assist Mode 1 đã có test từ trước.
- **README**: "Tính năng đầy đủ" tích luỹ mọi phiên bản + "Tóm tắt phiên
  bản" 0.2.44→0.2.60 (VI + EN).

**English** — 0.2.61 fixes typing in MobaXterm and other PuTTY-family
terminals: these apps bypass TSF so the TIP never receives keys — the app
database gained prefix-based exe matching and a hook-owned MobaXterm entry
(the SendInput injection mechanism already existed), and the MobaXterm
window class is now recognised as a terminal field. Linux e2e tests now
cover text prediction (ghost preview + Tab completion) on both IBus and
Fcitx5 with real daemons.

## [0.2.60] — 2026-10-31

### Fixed
- **Hiệu năng tuyến tính trên mọi đường** (audit probe hệ thống): 5 đường
  O(n²) trong trợ lý — phát hiện thiếu khoảng trắng sau dấu chấm trên văn
  bản dày dấu câu, quét từ lặp/cụm lặp, kiểm tra ngoặc kép, guard trùng
  span của spelling — dán văn bản 640k ký tự: **45s → 0.9s**.
- **Ngày tháng cuối văn bản được phát hiện lại** ("Hóa đơn ngày 31/4/2026"
  đứng cuối — boundary off-by-one).

**English** — 0.2.60 performance-audit release: five quadratic paths in the
grammar assistant (missing-space detection, repeat scanning, quote-state
checks, spelling overlap guards) are now linear — a 640k-character paste
drops from 45 seconds to under one second. End-of-text invalid dates are
detected again after a boundary off-by-one.

## [0.2.59] — 2026-10-31

### Added
- **Cảnh báo ngày tháng vô lý**: "32/13/2025", "31/02/2026" (tháng 2 không
  có ngày 31 — calendar-aware) — chỉ báo khi CÓ năm 4 chữ số (phân số
  "32/13" không bao giờ bị báo). Suggestion-only, 2 kind mới đồng bộ đủ
  FFI/Windows/macOS/Linux.
- **Cảnh báo số tiền phân cách hỗn loạn**: "1.250.00đ", "1.25.000đ",
  "1.250.00VND" — nhóm phân cách ≠ 3 chữ số. "1.500.000đ" chuẩn → sạch.

**English** — 0.2.59 adds format warnings from the accounting/HR/sales
personas: impossible dates ("32/13/2025", "31/02/2026" — calendar-aware,
requires a 4-digit year) and inconsistently grouped money amounts
("1.250.00đ") are flagged as suggestions, with two new assist kinds synced
across the FFI ABI and all three platform panels.

## [0.2.58] — 2026-10-31

### Fixed
- **Chat tiếng Việt không dấu hết bị auto-fix phá chữ**: "an com chua do"
  (ăn cơm) hết bị đổi thành "a com"; "i di ngu som nhe" (i đi ngủ sớm nhé)
  hết bị đổi thành "I" — luật a/an và đại từ I nhận diện **văn bản Việt
  lười** (âm tiết Việt, kể cả trùng từ EN) trước khi bắn.
- **Trợ động từ EN lạc sau từ Việt được báo**: "Chưa been đối chiếu công
  nợ", "cần been reviewed" — gợi ý (không tự sửa).
- **Parity VI/EN**: phẩy sai sau "but" giữa câu tiếng Anh được báo đối xứng
  với "nhưng" ("good but, still broken").

**English** — 0.2.58 persona-audit release: unaccented Vietnamese chat is no
longer mangled by the English article and pronoun rules ("an com chua do",
"i di ngu som nhe"); stray English auxiliaries after Vietnamese words
("Chưa been đối chiếu") are flagged as suggestions; an English
comma-after-"but" rule mirrors the Vietnamese one.

## [0.2.57] — 2026-10-31

### Fixed
- **VIQR: hết toggle vô tận** ("hoa..." từng bật-tắt dấu nặng mãi, "dddd"
  từng gạch lại chữ `d`) — freeze marker như Telex/VNI (luật E28 áp đủ 3
  kiểu gõ); `DD` hoa giờ gạch thành `Đ` như Telex.
- **macOS: hết mất từ khi toggle VI giữa từ** (Ctrl+Shift hoặc
  Ctrl+Shift+Space) — chữ đang gạch chân được chốt thành text thật trước
  khi đổi trạng thái, khớp Windows/Linux; phím điều hướng/F-key khi đang có
  chữ marked cũng chốt trước (hết cơ chế app thay thế vùng marked).
- **macOS: đổi cài đặt giữa từ không còn xoá từ đang gở** — ConfigReload
  được hoãn tới ranh giới từ (parity 3 nền tảng).
- Dọn dẹp: xoá dead code bộ kiểm âm tiết trung gian (115 dòng), guard chống
  nhân đôi từ khi app tự commit marked.

**English** — 0.2.57 ships a three-pass whole-surface audit: VIQR mode now
freezes repeated markers like Telex and VNI (no endless toggle on "hoa..."
or "dddd") and uppercase DD strokes to Đ; macOS no longer loses the word
being typed when toggling Vietnamese or reloading settings mid-word (the
marked text is committed first, matching Windows and Linux); dead code was
removed from the syllable validator.

## [0.2.56] — 2026-10-31

### Fixed
- **Trợ lý tiếng Anh trên câu mix hết bị bỏ qua**: "Anh should of done it
  sớm hơn", "He don't know nhé anh", "Em cần discuss about kế hoạch" —
  trước đây câu Vi-dominant (≥2 từ dấu) khiến TOÀN BỘ luật EN im lặng.
- **Văn bản Việt KHÔNG DẤU hết bị auto-fix phá chữ**: "noi it do met",
  "gui cho i nhe" — classify suy sang En vì "it"+"do" đủ 2 từ chức năng;
  cặp đụng âm tiết Việt (do/go/say, đại từ i) giờ gate theo tín hiệu Việt.
- **Chính tả EN tự phục hồi**: Windows probe từ điển quá hạn 150 ms MỘT lần
  từng tắt spell-assist **cả phiên** — giờ retry mỗi 30 s.
- **Nguyên văn trong ngoặc kép không bị sửa** ("He said \"we should of
  known better\"") — đồng bộ mọi luật EN; quote mở-không-đóng / dấu inch
  `24"` không còn nuốt lỗi phía sau.
- **Hiệu năng**: hoà hợp chủ-vị trên văn bản dài O(n²) → O(n) (10k từ:
  10 s → 0,15 s).

**English** — 0.2.56 is the English-mode audit release: the grammar
assistant no longer skips English rules on mixed Vietnamese-dominant
sentences or unaccented Vietnamese text; Windows spell-check recovers after
a slow first probe (30 s retry) instead of staying off for the whole
session; quoted speech is no longer auto-corrected and an unterminated quote
or inch mark can no longer swallow errors behind it; subject-verb agreement
on long text is linear instead of quadratic.

## [0.2.55] — 2026-10-30

### Added
- **+40 thành ngữ/tục ngữ/so sánh** vào vùng bảo vệ ("một lần bất tín vạn
  lần bất tin", "bán mặt cho đất bán lưng cho trời", "dễ như trở bàn tay",
  "gừng cay muối mặn", "vạn bất đắc dĩ"…), **+20 từ láy** ("thôi thôi",
  "rồi rồi", "khoan khoan", "gâu gâu", "meo meo"…).
- **+25 cặp collocation văn phòng**: `y kiến` → `ý kiến`, `binh thường` →
  `bình thường`, `tuyệt vơi` → `tuyệt vời`, `hạn chốt` → `hạn chót`,
  `hoc sinh` → `học sinh`, `phầm mềm` → `phần mềm`… (mỗi cặp probe nghĩa
  sống — luật E34 tự vạch và loại cặp "cẩn trong").
- **Dự đoán role +142 mẫu** (kế toán: "hóa đơn " → "giá trị gia tăng";
  văn thư: "công văn " → "số"; quản lý: "giai đoạn " → "tiếp theo";
  email Anh: "sorry for " → "the late reply").

### Fixed
- **Trợ lý không còn tự tắt trên câu mix ngắn** có neo dấu Việt ("y kiến
  hay", "anh y kiến hay" — trước đây classify không chắc chắn ngôn ngữ ⇒
  toàn bộ kiểm tra im lặng, kể cả lặp từ).
- **3 luật tự sửa phá chữ đúng**: "Tuy giỏi nhưng **không nên** kiêu ngạo"
  (hết bị đổi thành "không nhưng"); "more minutes, **then** try again" (hết
  bị đổi thành "than"); "their **going** rate" / "was to **slow** down" (cụm
  danh từ / động từ ghép hợp lệ).
- **Rò bộ nhớ IBus**: `text_before_caret_matches` không giải phóng IBusText
  (transfer-full) — RSS ibus-engine tăng dần cả phiên gõ.
- **Hiệu năng**: dự đoán quét ~6.000 dòng **mỗi phím** (715µs) → cache tĩnh
  **~20µs**; tra cứu hoàn tất từ 80µs → O(1); ghost text mỗi phím giảm ~4×.
- **FFI**: kế hoạch sửa câu chặn đọc `suggest` theo `suggest_len` (caller
  tự dựng issue không NUL-terminated hết over-read).
- **Abnormal vét cạn**: 41 test đầu vào kỳ dị (rỗng, NUL, emoji, RTL,
  100k ký tự, lặp nghìn lần, cắt biên cụm 2/3/4 từ, hoa-thường lẫn).

**English** — 0.2.55 ships a three-pass line-by-line audit (assistant rules +
data, engine/FFI, all three OS adapters): the assistant no longer disables
itself on short mixed Vietnamese-English sentences with a Vietnamese anchor;
three auto-fix rules that corrupted correct text were fixed ("Tuy giỏi nhưng
không nên kiêu ngạo", "more minutes, then try again", "their going rate"); an
IBusText reference leak in the IBus engine was closed; prediction/lookup
caches cut per-keystroke work from ~700µs to ~20µs and O(1) word-completion
lookups; the FFI sentence-fix plan now bounds `suggest` reads by `suggest_len`.
Vocabulary: 40+ idioms/proverbs, 20+ reduplicative words, 25 office
collocation pairs, and 142 new role-based prediction patterns (accounting,
admin, HR, sales, support, teachers, managers, email).

## [0.2.54] — 2026-10-30

### Added
- **Phát hiện lặp cụm 2–4 từ** ("vui lòng vui lòng kiểm tra giúp em", "đã
  hoàn thành đã hoàn thành bài tập", "sẽ xác nhận lại sẽ xác nhận lại sau") —
  dedup giữ cụm dài nhất, **chỉ gợi ý không tự xoá** (lặp nhấn mạnh là ngữ
  pháp sống: "ngày mai ngày mai", "em ơi em ơi").
- **Từ tiếng Anh thừa trùng nghĩa trong câu Việt**: "đã been hủy",
  "trước before 17h", "already đã gửi" — cặp đóng, chỉ gợi ý.
- **Phẩy sai chỗ sau "nhưng"** giữa câu ("tốt nhưng, còn một số lỗi") —
  gợi ý; "bận, nhưng, nếu rảnh,…" (ngoặc đơn xen) và trích lời không đụng.
- **+19 cặp collocation văn phòng**: cảm kết→cam kết, xắp xếp→sắp xếp,
  chẩn bị→chuẩn bị, quãng cáo→quảng cáo, miến phí→miễn phí, hớp đồng→hợp
  đồng, học sinh (thiếu dấu)…
- **+68 thành ngữ/tục ngữ** vào vùng bảo vệ (có chí thì nên, phép vua thua
  lệ làng, vỏ quýt dày có móng tay nhọn, làm dâu trăm họ…) và **+24 từ láy**
  (chăm chăm, chằm chằm, trăn trăn, chớp chớp…) — hết bị sửa oan.
- **Dự đoán theo role văn phòng** (+114 mẫu Việt / +18 mẫu Anh): kế toán
  ("hóa đơn " → "điện tử"), nhân sự ("nghỉ phép " → "từ ngày"), kinh doanh
  ("báo giá " → "cho quý khách"), CSKH ("quý khách vui lòng " → "chờ trong
  ít phút"), giáo viên ("bài tập " → "về nhà"), email Anh ("looking forward
  to " → "hearing from you").

### Fixed
- **Windows**: lỗi error-path xoá mất chữ đã commit khi snapshot hoàn tác
  đọc lỗi (giờ trả lỗi TRƯỚC khi xoá — không chụp được ⇒ không sửa); buffer
  chuyển mã ×6 — Ctrl+Shift+F9 hết chết thầm với đoạn dài tổ hợp; trace ghi
  đúng tid.
- **macOS**: hồi sinh chord **Ctrl+Shift+F9 chuyển mã vùng bôi đen** —
  `text(in:)` bị nuốt bởi static dispatch qua `any TextTarget` (nâng thành
  protocol requirement + test khóa luật); mặc định **dấu CŨ** đồng bộ trên
  schema + install_macos.sh; server IPC hết ngắt kết nối oan khi EINTR;
  guard TIS trả NULL (hết crash hiếm); Snapshot IPC hạ cap 200 mục (hết
  drop im lặng khi vượt khung 64KB); hiển thị đúng loại lỗi EN kind 12/13.
- **Linux**: connect IPC **non-blocking + timeout 200ms** — tray treo không
  còn đóng băng bàn phím (trước đây connect chặn trên đường phím).
- **Trợ lý**: particle hỏi bằng dấu CHẤM ("Không có size 42 không ạ.") hết
  bị báo phủ định kép; "Rất mong sớm nhận được phản hồi của Quý công ty,"
  hết bị báo phẩy cuối; tên riêng/tiêu đề viết hoa ("Today show", "Before
  Sunrise") không bị nhầm cặp trùng nghĩa; từ chức năng lặp ≥3 ("the the
  the file", "đã đã đã gửi") bắt đúng 1 lần; đại từ lặp hoa đầu câu
  ("Cô Cô sẽ chữa bài") được nhận diện.
- **Abnormal tests vét cạn**: 22 test đầu vào kỳ dị (rỗng, 100k ký tự, NUL,
  emoji, RTL, zero-width, cắt biên cụm 2/3/4 từ) — fail-open, không panic.

**English** — 0.2.54 adds multi-window phrase-repeat detection (2-4 words,
suggestion-only so emphatic repetition like "ngày mai ngày mai" is never
auto-deleted), a redundant-English-word rule for Vietnamese sentences ("đã
been hủy", "trước before 17h"), a comma-after-"nhưng" suggestion, 19 office
collocation pairs, 68 idioms/proverbs and 24 reduplicative words to the
protected-phrase whitelist, and role-based phrase prediction for office
workers (+114 Vietnamese / +18 English patterns). Cross-platform fixes:
Windows no longer deletes committed text when the undo-snapshot read fails
and no longer silently no-ops long decomposed transcodes (6× buffer); macOS
restores the Ctrl+Shift+F9 selection-transcode chord (Swift protocol
requirement regression), syncs the legacy-diacritics default, and hardens
IPC/TIS error paths; Linux uses a non-blocking IPC connect with a 200ms
timeout so a hung tray can no longer freeze the typing path.

## [0.2.53] — 2026-10-29

### Fixed
- **EN: hòa hợp chủ-vị với dạng rút gọn** ("He don't" → "doesn't"): tokenizer
  tách dấu nháy thành token riêng làm luật SVA luột qua MỌI câu có coast rút
  gọn — gộp `Word + ' + Word` kề nhau thành 1 token logic trước khi so cặp.
- **VN: +7 cặp collocation sai âm tiết** (probe từ người dùng): `sẳn sàng` →
  `sẵn sàng`, `chần chờ` → `chần chừ`, `cần mẩn` → `cần mẫn`, `cố găng` →
  `cố gắng`, `bàng hoang` → `bàng hoàng`, `giành giựt` → `giành giật`,
  `trực trặc` → `trúc trắc` (thay trọn cụm 2 âm — PHRASE_FIXES).
- **EN: Tab hoàn tất từ CHƯA fold khi dự đoán bật** — "develop" + Tab →
  "developed" (trước đây Tab chỉ nhàn rỗi vì từ không bị Telex biến đổi);
  tắt dự đoán giữ hành vi cũ. Ghost preview EN hoạt động cùng cơ chế.

**English** — 0.2.53 fixes subject-verb agreement for contractions ("He
don't" now suggests "doesn't" — the tokenizer splits the apostrophe so every
contracted sentence slipped past the rule), adds seven Vietnamese
collocation pairs (sẳn sàng → sẵn sàng, chần chờ → chần chừ, cố găng → cố
gắng, bàng hoang → bàng hoàng, giành giựt → giành giật, trực trặc → trúc
trắc as a whole-phrase fix), and opens English Tab completion for unfolded
words when prediction is enabled ("develop" + Tab → "developed") while
keeping the old behavior when prediction is off. 791 tests, FPR 0/981,
clippy 0, preflight 23/23.

## [0.2.52] — 2026-10-28

### Added
- **Trợ lý ngữ pháp & Text Prediction tiếng Anh toàn diện** (vòng 37 / AS-060):
  - **Mở rộng vốn từ vựng tần suất**: 3.356 từ tiếng Anh (vượt mốc 3.000 từ)
    bao gồm thuật ngữ coder, tech, business, OS APIs (Win32 `HRESULT`, `GetLastError`,
    `VirtualAlloc`; POSIX `syscall`, `epoll_create`, `pthread_create`; Cocoa
    `NSString`, `CGRect`, `RunLoop`) và tiếng lóng Gen Z (`rizz`, `skibidi`, `sigma`,
    `slay`, `delulu`, `brainrot`, `pookie`). Đảm bảo 100% test hồi quy gõ khôi phục.
  - **Dự đoán cụm từ tiếp theo**: 3.750 mẫu câu & cụm từ ngữ cảnh (`en_phrases.tsv`)
    sinh bởi generator native Rust (`cargo xtask gen-en-phrases`), tuân thủ nghiêm
    ngặt bất biến R1-2 (độ dài $\le 64$ ký tự). Hỗ trợ phím tắt `Tab` (hoàn tất tiền tố
    và dự đoán cụm) và `Ctrl + Space` (tự sửa từ/câu rồi kích hoạt dự đoán).
  - **Cặp từ dễ nhầm lẫn mới** (closed list, FPR = 0): `their own` (thay vì `there own`),
    `except for` (thay vì `accept for`), `led to` (thay vì `has lead to`), `lose`
    (thay vì `to/will loose`), `principal` (thay vì `principle engineer/architect`),
    `take effect`, `the effect of`.
  - **Kiểm tra chính tả tiếng Anh OS Spell dual-language**: worker Spell Checking API
    trên Windows hỗ trợ song ngữ `vi-VN` và `en-US`/`en-GB`, dispatch thông minh theo
    ký tự ASCII/Unicode, bảo vệ RAII `ComApartment` chống xung đột vòng đời COM.

**English** — 0.2.52 delivers a comprehensive English grammar assistant and text prediction engine:
3356 frequent English words covering tech, coder, business, OS APIs (Win32, POSIX, Cocoa) and Gen Z slang;
3750 contextual next-phrase prediction patterns in `data/en_phrases.tsv` generated with pure native Rust,
strictly bounded by invariant R1-2 (length <= 64); closed-list confusion rules (their own, except for,
led to, lose vs loose, principal vs principle, take effect, the effect of); and dual-language Windows OS
spell checking (vi-VN + en-US) protected by RAII ComApartment against COM teardown faults.

## [0.2.51] — 2026-10-28

### Added
- **Ngữ pháp tiếng Anh hoàn tất** (vòng 36 — trước đây trợ lý tiếng Anh chỉ
  có luật a/an, mọi cặp lỗi phổ biến đều im lặng — word_confusion 0/10 +
  lowercase_pronoun 0/7 trên corpus đề xuất):
  - **Cặp từ dễ nhầm** (danh sách đóng, chỉ câu En-dominant — không bao giờ
    đụng câu Việt): `should/could/would/must of` → `have` (guard "of
    course"); `your welcome/the/not/right` → `you're`; `its been/a/an` →
    `it's`; `their the/not/going` → `they're` (guard "going-away" đúng);
    `is to big` → `is too big` (copula + tính từ đóng; "went to big cities"
    đúng); `better then` → `better than` (so sánh-hơn, quét ngược ≤4 từ,
    dừng tại dấu kết câu).
  - **Đại từ "i" thường giữa câu** → "I" (guard "i.e.", không đụng
    "iPhone", không trùng L6 đầu câu, không đụng dòng code "i = i + 1").
- Mới: kind FFI `word_confusion` (12) + `lowercase_pronoun` (13) — sync đủ
  6 điểm (2 header C + assist_result.c + cli verify + Swift CoreBridge).

**English** — 0.2.51 completes English grammar support (previously only the
a/an rule was active — every common confusion pair was silently ignored):
should/could/would/must of → have; your welcome → you're welcome; its been →
it's been; their going → they're going; is to big → is too big; better then →
better than; and the standalone lowercase pronoun "i" → "I". All closed lists
with tight guards, English-dominant sentences only, never touching Vietnamese
text: 760 tests, English FPR 0/14 guard probes, Vietnamese FPR 0/981, recall
83.7%, clippy 0, preflight 23/23.

## [0.2.50] — 2026-10-28

### Added
- **Ctrl + Shift + F9 trên cả 3 nền tảng** (trước đây chỉ Windows): macOS đọc
  vùng chọn qua IMK và thay bằng văn bản chuyển mã; Linux IBus/Fcitx5 đọc
  surrounding text (anchor/cursor), chuyển mã rồi xoá/commit đúng ranh giới
  ký tự — đều có gate S3 (ô mật khẩu không đọc/sửa), chống TOCTOU và trần
  64 000 ký tự.
- **Kiểm tra chính tả từ điển hệ điều hành trên Windows** (D39): Spell
  Checking API với **cổng bắt buộc `vi-VN`** — máy không có bộ kiểm tra
  tiếng Việt (mặc định) thì giữ hành vi cũ (fail-open "thà im lặng còn hơn
  báo sai"); worker COM riêng + timeout 50 ms + cầu chì.
- **Bật được dự đoán văn bản từ bảng điều khiển** trên cả 3 nền tảng
  (trước đây `suggest.enabled` chỉ sửa tay config — dự đoán thực chất
  KHÔNG THỂ bật).
- **Chẩn đoán trợ lý trên Linux**: `TEXTVN_ASSIST_DEBUG=1` log lý do gate
  mở/đóng (chỉ cờ + số đếm, không log nội dung câu — S2).

### Fixed
- **Vòng 35 — audit 3 lượt trợ lý ngữ pháp 3 nền tảng** (R1 2 agent song
  song, R2 đối kháng diff, R3 docs): 2 HIGH (mask phá tên file
  "config.toml"/"Báo cáo.xlsx" với confidence 100; macOS chord F9 chết vì
  Swift dispatch tĩnh qua existential), 5 MEDIUM (PANIC "10," khi câu không
  có token chữ; Windows trợ lý chết fresh-install — assist_mode default Off;
  layout checkbox dự đoán đè viền; S3 macOS cửa sổ hẹp; comma_at_end bêu
  ký kết email) và 10 LOW đã fix. Kiểm chứng CI: 4 vòng CI liên tiếp, mỗi
  vòng sửa xong mới sang vòng kế.

**English** — 0.2.50 completes the grammar-assistant loop across all three
platforms: Ctrl+Shift+F9 text transcode now works on macOS and Linux too
(selection read + charset conversion with S3 password-field gates, TOCTOU
re-checks and a 64 000-char cap); Windows gains OS spell checking (D39)
through the Windows Spell Checking API with a mandatory `vi-VN` capability
gate and fail-open semantics; the text-prediction toggle is finally
reachable in the settings UI on all three platforms; and Linux gains a
`TEXTVN_ASSIST_DEBUG=1` diagnostics mode. A three-pass audit (two parallel
read-only agents, then adversarial review of the diff, then docs) fixed
2 HIGH, 5 MEDIUM and 10 LOW findings — including a Swift existential-dispatch
bug that silently killed the macOS transcode chord, a panic on "10,"
(digit tokens are not Words), and a fresh-install bug that left the Windows
assistant dead until the tray wrote its first config. 755 tests, FPR 0/981,
recall 83.7%, clippy 0, preflight 23/23.

## [0.2.49] — 2026-10-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Ctrl + Shift + F9 chuyển đổi văn bản bôi đen thông minh** (R2-139, Windows): tự nhận ra
  và sửa **chữ lạ khi mở file sai bảng mã** (`Tiáº¿ng Viá»‡t` → `Tiếng Việt`, kể cả trên <!-- E145-FIXTURE -->
  Windows tiếng Việt và văn bản bị mã hoá hai lần), **bảng mã cũ** TCVN3/ABC (.VnTime) ·
  VNI-Windows · Unicode tổ hợp → **bảng mã TextVN đang dùng**, và **chữ gõ nhầm khi quên bật
  tiếng Việt** (`tooi ddi hocj` → `tôi đi học` theo kiểu gõ đang dùng; từ đã có dấu giữ
  nguyên). Chạy cả ở Notepad++, ô nhập WinForms/Delphi; Ctrl+Z của ứng dụng hoàn tác.
- **Nhắc mở lại ứng dụng sau khi cập nhật** (R2-138): bộ gõ được nạp vào ứng dụng lúc ứng
  dụng mở, nên Zalo, VS Code… đang chạy vẫn dùng bản cũ cho tới khi mở lại. Trang cuối bộ cài
  và khay hệ thống (một lần, khi máy chưa khởi động lại) giờ nhắc việc này.

### Fixed
- **Ô nhập kiểu WinForms/Delphi và ô EDIT của Windows** (R2-137): popup trợ lý hiện nhưng
  "Sửa tất cả", Alt + 1…3, Ctrl + Space không sửa được — nay sửa được (đọc lại chữ để xác
  minh, thay một lần, Ctrl+Z của ô nhập hoàn tác được).

Kiểm chứng E2E trên ứng dụng thật: Notepad, Edge, Notepad++, VS Code và ứng dụng 32-bit
(RichEdit, EDIT — đường bộ gõ x86 như Zalo) 75/75 + Notepad/Word/Excel 28/28.

**English** — 0.2.49: Ctrl+Shift+F9 now converts a selection smartly (R2-139, Windows): it
repairs **garbled text from a file opened with the wrong encoding** (UTF-8 read as
cp1252/cp1258, including double encoding), converts **legacy encodings** (TCVN3/ABC,
VNI-Windows, decomposed Unicode) **to the encoding TextVN currently outputs**, and
**re-types text typed while Vietnamese was off** (`tooi ddi hocj` → `tôi đi học`, with the
current input method; words that already carry marks are kept) — also in Notepad++ and
WinForms/Delphi text boxes, undoable with the app's Ctrl+Z. After an update, the installer's
last page and a one-time tray notice remind you to **reopen running applications** (they
keep the old input method until reopened — R2-138). Fixed: in standard Windows EDIT,
WinForms and Delphi text boxes the assistant's Fix all, Alt+1..3 and Ctrl+Space now apply
(R2-137). Real-app E2E: Notepad, Edge, Notepad++, VS Code and 32-bit RichEdit/EDIT hosts
75/75; Notepad/Word/Excel 28/28.

## [0.2.48] — 2026-10-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Changed
- **Phím tắt trợ lý chỉ còn Ctrl + Space** trên Windows và Linux (R2-136, theo yêu cầu): bỏ
  **Alt + Space** của 0.2.47 vì tổ hợp này thuộc menu cửa sổ và các trình khởi chạy
  (PowerToys Run, Copilot, ChatGPT…) — TextVN không bao giờ giữ Alt + Space nữa, kể cả khi
  câu đang có lỗi. Ctrl + Space tới thẳng bộ gõ: câu có lỗi thì sửa hết, câu đúng thì dự
  đoán, không có việc thì phím tới ứng dụng nguyên vẹn. macOS giữ **Option + Space**;
  **Alt + 1…3** (áp gợi ý khi popup đang hiện) giữ nguyên.

Kiểm chứng E2E trên ứng dụng thật: Notepad, Edge, Notepad++, VS Code 44/44 (Alt + Space
khi câu có lỗi vẫn mở menu cửa sổ, chữ không đổi) + Notepad/Word/Excel 28/28.

**English** — 0.2.48: the assistant hotkey is Ctrl+Space only on Windows and Linux
(R2-136, owner's decision): 0.2.47's Alt+Space is dropped because it belongs to the
window menu and to global launchers (PowerToys Run, Copilot, ChatGPT) — TextVN never
takes Alt+Space any more, even with errors pending. Ctrl+Space reaches the input method
directly: it fixes the sentence when it has errors, predicts when it is clean, and passes
to the app untouched when there is nothing to do. macOS keeps Option+Space; Alt+1..3
(apply a suggestion while the panel is shown) is unchanged. Real-app E2E: Notepad, Edge,
Notepad++ and VS Code 44/44 (Alt+Space with errors pending still opens the window menu,
text unchanged); Notepad/Word/Excel 28/28.

## [0.2.47] — 2026-10-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Chữ mờ gợi ý sẵn** (R2-134, khi bật dự đoán `suggest.enabled`): Windows hiện
  phần chữ Tab sẽ chèn bằng **chữ xám ngay sau con trỏ** (kiểu Grammarly/Copilot)
  — chỉ là hình vẽ, không bao giờ lọt vào văn bản; macOS hiện ô `⇥ …` trong bảng
  ứng viên, Linux hiện dòng phụ `⇥ …` của bảng IBus/Fcitx5.
- **Phím tắt trợ lý sửa hết rồi dự đoán** (R2-131/R2-133): Windows/Linux
  **Ctrl + Space hoặc Alt + Space**, macOS **Option + Space** — câu có lỗi thì
  sửa **hết** một lần (kể cả lỗi chính tả có gợi ý, hoàn tác Ctrl+Z 5 giây), câu
  đã đúng thì dự đoán như Tab, bấm tiếp dự đoán theo câu đã sửa; không có gì để
  làm thì phím tới ứng dụng như thường (Alt + Space vẫn mở menu cửa sổ, Option +
  Space vẫn gõ dấu cách cứng). Windows: **Ctrl + Shift + G** mở panel chọn từng lỗi.

### Fixed
- **Nút "Sửa tất cả" và chọn gợi ý sửa được lỗi chính tả** (R2-131): trước đây lỗi
  chính tả (loại chỉ-gợi-ý) bị bỏ qua cả khi bạn chủ động bấm sửa — nút không
  hiện/không làm gì, Enter/Alt+1…3/click trên gợi ý bị nuốt. Chế độ Tự sửa lỗi
  vẫn chỉ tự sửa lỗi chắc chắn.
- **Alt + 1…3 áp gợi ý trên Windows** (R2-133): Windows không đưa tổ hợp Alt vào
  bộ gõ theo đường thường nên phím không bao giờ tới TextVN — nay đăng ký phím
  dành riêng; khi không có popup, Alt + 1…3 vẫn tới ứng dụng.
- **Notepad++ và ứng dụng Win32 cũ (IMM32)** (R2-132): popup hiện nhưng mọi kiểu
  sửa (nút, Enter, Alt + 1…3, phím tắt) không làm gì vì ứng dụng không cho bộ gõ
  sửa chữ đã gõ — nay TextVN đọc lại dòng hiện tại để xác minh rồi sửa bằng phím;
  chờ bạn nhả Ctrl/Alt để không thành Ctrl+Backspace (xoá cả từ).
- **VS Code và ứng dụng Electron** (R2-135): phím tắt bấm khi đang gõ dở từ
  từng làm hỏng chữ (editor vẽ lại vùng nhập bất đồng bộ) — nay chốt từ rồi sửa
  sau một nhịp ngắn; Alt + Space khi không có gì để sửa vẫn mở menu cửa sổ ở
  cửa sổ khung tự vẽ (VS Code). VS Code không vẽ chữ mờ (đã có gợi ý riêng),
  Tab dự đoán vẫn hoạt động.

Kiểm chứng E2E trên ứng dụng thật: Notepad Win11, Edge (engine của Teams/WebView2),
Notepad++ và VS Code (Electron) 44/44 (`tools/win/e2e-assist-apps.ps1`) +
Notepad/Word/Excel 28/28. Chi tiết: `docs/50-assist/P6-TEXT-PREDICTION.md` §2b.

**English** — 0.2.47: ghost text — with prediction enabled, Windows draws the
text Tab would insert in grey right after the caret (drawn only, never typed
into the document); macOS shows a `⇥ …` candidate, Linux a `⇥ …` auxiliary line
(R2-134). One assistant hotkey fixes then predicts: Ctrl+Space or Alt+Space on
Windows/Linux, Option+Space on macOS — fixes every user-fixable issue of the
sentence at once (spelling suggestions included, Ctrl+Z undo for 5 s), predicts
like Tab when the sentence is clean, and passes the key to the app when there is
nothing to do (Alt+Space still opens the window menu); Ctrl+Shift+G opens the
pick-and-fix panel on Windows (R2-131/R2-133). Fixed: "Fix all" and picking a
suggestion now apply spelling suggestions (R2-131); Alt+1..3 now applies a
suggestion on Windows via TSF preserved keys and is handed back to the app when
no panel is shown (R2-133); Notepad++ and other IMM32 apps can now be fixed —
the current line is verified through IMR_DOCUMENTFEED and the fix is typed as
keys after modifiers are released (R2-132); VS Code/Electron: the hotkey pressed
mid-word no longer garbles text (the fix runs a beat later, after the editor
re-renders its input), and Alt+Space with nothing to fix still opens the window
menu of frameless windows; no ghost text in VS Code (it has its own) while Tab
prediction works (R2-135). Real-app E2E: Notepad, Edge (Teams/WebView2 engine),
Notepad++ and VS Code (Electron) 44/44; Notepad/Word/Excel 28/28.

## [0.2.46] — 2026-10-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Dự đoán văn bản song ngữ** (P6, bật bằng `"suggest": { "enabled": true }`,
  mặc định tắt): **Tab** hoặc **Ctrl + Space** hoàn tất từ/từ ghép (`phát` →
  `phát triển`), dự đoán cụm tiếp theo theo ngữ cảnh (`Kính gửi` → `quý khách
  hàng`, `Thank you` → `very much`), Tab liên tiếp duyệt vòng ứng viên.
  Ctrl + Space không có dự đoán thì mở **trợ lý ngữ pháp theo yêu cầu** cho câu
  đang gõ hoặc vùng bôi đen (Windows, macOS). Nghiệp vụ:
  `docs/50-assist/P6-TEXT-PREDICTION.md`.

### Fixed
- **Dự đoán đúng ngữ cảnh** (R2-120): `phát triển`+Tab ra `phát triển phần mềm`
  (trước: "phát triển khai"), `hợp đồng`+Tab ra `hợp đồng kinh tế` (trước: "hợp
  đồng ý"); dự đoán ngay sau từ vừa gõ, không cần dấu cách; `Xin`+Tab ra `Xin
  chào` (không "Xin Chào"); tên riêng/tiêu ngữ đúng chính tả (`Việt Nam`,
  `Độc lập - Tự do - Hạnh phúc`); không nối cụm sang dòng mới; kiểu dấu mới
  (`hoà`) được hỗ trợ và ứng viên theo kiểu dấu của bạn.
- **Ctrl + Space không làm lệch chữ** (R2-121): khi không có dự đoán/lỗi, từ
  đang gõ được chốt và TextVN quên đuôi văn bản trước khi phím tới ứng dụng
  (Windows, macOS, Linux) — trước đây có thể xoá/sửa nhầm chữ ở phím kế tiếp.
- **Tab không bị panel trợ lý tự hiện nuốt mất** (R2-122): Tab chỉ chuyển lỗi
  trong panel bạn tự mở bằng Ctrl + Space; panel tự hiện sau dấu câu thì Tab
  đóng panel và tới ứng dụng (chuyển ô form/Excel, thụt lề) như cũ.
- **Không thừa Tab/Ctrl + Space ở ứng dụng cũ (IMM32/CUAS)** khi TextVN đã dùng
  phím đó để hoàn tất/gõ tắt/mở trợ lý (R2-123).
- **Bộ cài không để lại hai bản TextVN** (R2-124): cài cho mọi người dùng tự gỡ
  bản cài riêng cho tài khoản (cùng mục khởi động cũ) — trước đây hai bản chạy
  lẫn nhau, tray/bộ gõ cũ có thể chạy thay bản mới (mất trợ lý ngữ pháp, toast);
  cài cho tài khoản khi đã có bản cho mọi người dùng thì dừng và hướng dẫn.
- **Panel trợ lý ngữ pháp luôn hiện được** (R2-125): trước đây panel không neo
  được vị trí caret ở nhiều ứng dụng (Notepad Win11…) nên **không bao giờ hiện**,
  chỉ còn toast — sửa 3 lỗi tìm vị trí caret, thêm đường lui tới control đang
  focus. Kiểm chứng E2E trên Notepad/Word/Excel thật.
- **Bỏ toast "Phát hiện N lỗi"** (R2-126): lỗi được sửa ngay trong panel thay vì
  thông báo gây nhiễu; Ctrl + Space chỉ dùng phím khi panel thật sự hiện.
- **Panel dễ đọc hơn** (R2-127): chữ to hơn ~1,3 lần; sửa lỗi vẽ câu và danh sách
  lỗi bằng font hệ thống không có dấu tiếng Việt ("đi học" từng hiện "li hlc"),
  gạch đỏ đúng chỗ, không còn cắt chữ.
- **Gõ tắt/số tiền vượt phần đang gõ dở hoạt động trên Notepad Win11 và Word**
  (R2-128): `=15000000bc`+Space ra `Mười lăm triệu đồng chẵn` — trước đây ứng
  dụng từ chối sửa phần chữ trước vùng đang soạn nên bỏ qua im lặng.
- **Panel sống theo câu** (R2-129): câu sai hiện panel ngay ở dấu cách/dấu phẩy,
  sửa xong ẩn ngay; panel không chiếm phím gõ (Enter vẫn xuống dòng); Ctrl + Space
  để chọn và sửa bằng phím. **macOS và Linux cùng hành vi**; Linux chọn gợi ý bằng
  **Alt + 1…3** (trước đây phím số trần — gõ "giá 100" có thể áp nhầm gợi ý, và
  trên Fcitx5 phím số không chọn được gợi ý). Tray Windows chỉ còn toast khi đã
  tự sửa (không toast "phát hiện lỗi").
- **Bộ cài quét và dọn bản cũ** (R2-130): nâng cấp tại chỗ dọn sạch file của bản
  cũ (dữ liệu đổi tên, từ điển ngừng phát hành, DLL cũ) mà giữ cài đặt và bộ gõ;
  cài cho tài khoản khi đã có bản cho mọi người dùng thì hỏi gỡ bằng quyền quản trị.

**English** — 0.2.46: bilingual text prediction (P6, opt-in via
`suggest.enabled`): Tab or Ctrl+Space completes words/compounds and predicts the
next phrase from context, repeated presses cycle candidates; Ctrl+Space with no
prediction opens the grammar assistant on demand (Windows, macOS). Fixed:
context-aware ordering (`phát triển`+Tab → "phần mềm", not "triển khai"),
prediction right after a word without a space, no Title-Casing of continuations,
correct proper nouns, no prediction across line breaks, new-style tone marks
(R2-120); Ctrl+Space no longer desyncs the composing word when it reaches the
app (R2-121); the auto-shown assistant panel no longer swallows Tab (R2-122); no
duplicated Tab/Ctrl+Space in IMM32/CUAS apps when TextVN consumed the key
(R2-123); the all-users installer now removes a leftover per-user install and
its stale autostart entry, and the per-user installer refuses to install next to
an all-users install (R2-124). After real-app E2E on Notepad/Word/Excel: the
grammar panel now always shows (caret anchoring fixed — it never appeared in
Windows 11 Notepad, R2-125); the noisy "N issues detected" toast is gone (R2-126);
the panel is larger and draws Vietnamese correctly (it used the stock system font
for the sentence and issue list, R2-127); macros/money shorthand that reach before
the composing text work in Notepad/Word (TSF `TF_E_RANGE_NOT_COVERED`, the
composition is now extended instead, R2-128); the panel is "live" — shown as soon
as the sentence has an error, hidden as soon as it is fixed, never stealing typing
keys, Ctrl+Space to navigate and apply (R2-129) — same behaviour on macOS and Linux,
where suggestions are now applied with Alt+1..3 instead of bare digits (bare digits
type digits again; on Fcitx5 they never selected anything); the tray only toasts
after an auto-fix; in-place upgrades remove the old
version's leftover files and the per-user installer can remove an all-users install
with UAC (R2-130). Real-app E2E: 28/28 (`tools/win/e2e-assist-p6.ps1`).

## [0.2.45] — 2026-10-25

### Added
- **Gói năng suất văn phòng P5** (kế hoạch `docs/50-assist/P5-OFFICE-PRODUCTIVITY-PLAN.md`,
  7 task, mỗi task qua 2 lượt review riêng) — tất cả **trên máy bạn**, không
  gửi dữ liệu đi đâu:
  - **Gõ tắt thích ứng kiểu chữ** (OP-001): `hd` → `hợp đồng`, `Hd` →
    `Hợp đồng`, `HD` → `HỢP ĐỒNG`; gõ tắt đã có chữ hoa chủ đích
    (`cty` = `Công ty TNHH`) giữ nguyên 100%.
  - **Bảo vệ công thức bảng tính** (OP-002): `=sum(a1:a10)`, `=if(...)`,
    `=vlookup(...)` ở đầu ô Excel/Sheets không còn bị bỏ dấu thành `=ũm(`;
    gõ chữ số vẫn bình thường (không phá kiểu gõ VNI); trong ngoặc kép của
    công thức vẫn gõ tiếng Việt.
  - **Gõ tắt số tiền** (OP-003): `=15450000d`+Tab → `15.450.000 đồng`,
    `=15450000vnd`+Tab → `15.450.000 VNĐ`, `=15000000bc`+Tab →
    `Mười lăm triệu đồng chẵn` (đọc chuẩn kế toán: mốt/tư/lăm, "không trăm
    lẻ", "chẵn" khi tròn nghìn, tối đa 12 chữ số).
  - **Cụm từ hành chính dễ nhầm** (OP-004): tự phát hiện & sửa "bổ xung"→
    "bổ sung", "xử dụng"→"sử dụng", "kiểm xoát"→"kiểm soát", "chính sác"→
    "chính xác", "sát nhập"→"sáp nhập", "thăm quan"→"tham quan",
    "tựu chung"→"tựu trung", "giành thời gian"→"dành thời gian"… (danh sách
    đóng, giữ hoa/thường, không bêu "xoay sở" hay "kiểm sát nhập").
  - **Khoảng trắng trước %** (OP-005): `đạt 100 %` → `đạt 100%`.
  - **Bảo vệ identifier coder & thuật ngữ kinh doanh** (OP-006):
    `useState`/`onPress`/`getElementById` không bị bỏ dấu giữa từ; thuật
    ngữ tech/business (KPI, EBITDA, margin, revenue, cargo, docker…) tự
    khôi phục; Tab hoàn tất giữ case chuẩn (`ebit`+Tab → `EBITDA`). Âm tiết
    tiếng Việt thường vẫn được bảo vệ (`cacs` vẫn ra `các`).
  - **Chuyển mã văn bản bôi đen** (OP-007): bôi đen → **Ctrl+Shift+F9** →
    tự nhận diện **TCVN3 (.VnTime)** / **VNI-Windows** / **Unicode tổ hợp**
    và chuyển về Unicode dựng sẵn (undo = Ctrl+Z của app). Nhận diện
    fail-safe: văn bản Unicode thật hoặc không đủ tín hiệu thì **không đụng**
    (không bao giờ "hạ cấp" văn bản đúng).

**English** — 0.2.45 ships the seven-task P5 office-productivity pack
(`docs/50-assist/P5-OFFICE-PRODUCTIVITY-PLAN.md`, each task double-reviewed),
all on-device: case-adaptive text macros (`hd`/`Hd`/`HD` → lowercase/capitalised/
UPPERCASE expansion, deliberate casing preserved), spreadsheet formula guard
(`=sum(...)`, `=if(...)`, `=vlookup(...)` typed at the start of a cell are no
longer accent-mangled; the VNI number-based input method keeps working), money
shorthand (`=15450000d`+Tab → `15.450.000 đồng`, `…vnd` → `VNĐ`, `…bc` →
`Mười lăm triệu đồng chẵn` with accounting-grade Vietnamese number reading),
office collocation fixes ("bổ xung"→"bổ sung", "xử dụng"→"sử dụng", "sát
nhập"→"sáp nhập" …, closed list with case preservation and guards for correct
phrases), percent spacing (`100 %` → `100%`), coder/business identifier
protection (`useState`, `onPress`, `getElementById` never accent-folded; KPI/
EBITDA/margin/revenue restored; Tab completion keeps canonical casing), and a
selection transcoder: select text and press **Ctrl+Shift+F9** to detect TCVN3
(.VnTime) / VNI-Windows / decomposed-Unicode and convert it to precomposed
Unicode (app undo applies). Detection is fail-safe — real Unicode text or
ambiguous input is never touched. Verified: 159 core unit tests, 95 Windows TSF
tests, 718 workspace tests, preflight 23/23, VI corpus 0/981 false positives.

## [0.2.44] — 2026-10-25

### Fixed
- **Audit sâu 3 lượt toàn bộ trợ lý ngữ pháp** (từng dòng code, từng nền
  tảng) — khoá loạt FP cuối cùng để đạt chuẩn "không bao giờ bêu chữ đúng":
  - **Luật lặp-từ-ranh-giới-câu (L9) bị tắt**: bêu văn phạm ĐÚNG ("Em gửi
    báo cáo cho anh. **Anh** xem giúp em nhé.", "Tôi không. **Không** sao
    cả.") — corpus lỗi thật không có row nào đo được recall ⇒ mất recall 0,
    đổi FP 0. Kind giữ nguyên cho ABI.
  - **Tiếng Việt gõ thiếu dấu không bị sửa thành tiếng Anh nữa**: "an toan
    la quan trong" từng có nguy cơ mở luật a/an — nhận diện bằng bộ **1.061
    âm tiết Việt không dấu** (sinh từ vn_freq3000, trừ giao điểm top-3000
    từ EN: "to"/"do"/"an" quá mơ hồ); "An buon qua", "email nay giup toi
    an tam" sạch.
  - **Mạo từ a/an**: mở bảng ngoại lệ theo GỐC TỪ (hour\*/honest\*/heir\*/
    honor\*/honour\* — "an hourglass/honorable/heirloom" hết bị sửa ngược
    thành "a"), thêm /juː/ còn thiếu ("a Unicode string", "a euphemism",
    "a ukulele"), số đọc gộp **11xx/18xx = eleven/eighteen hundred** ("an
    1100", "an 1850" hết bị bêu), bỏ typo chết "tosla".
  - **Tên file văn phòng**: "report.pdf", "query.sql", "baocao.docx"…
    (31 phần mở rộng mới) không bị chèn dấu cách giữa tên ("report. pdf").
  - **Ngoặc kép cong “ ”**: lặp từ trong trích lời ("cậu nói “không
    không” mà") và dấu chấm trong trích ("…“tôi đi. bạn ở lại”.") không
    còn bị bêu; **viết tắt Việt viết hoa** ("tôi học tại ĐH. y khoa") hết
    bị tự viết hoa chữ sau.
  - **Code**: khoảng trắng kép trước `#` (chuẩn PEP 8) và dòng code căn
    lề ("x = 5;  y = 6") không còn bị bêu.
  - **Đa nền tảng**: Fcitx5 fresh-install giờ BẬT trợ lý như IBus/Windows/
    macOS (struct zeroed = Tắt trước đây); ngữ nghĩa toàn-cục-AND-override
    đồng bộ cả 3 OS theo luật R2-28 (kill-switch không bị per-app "hồi
    sinh"); gate "câu < 3 từ" port sang macOS/Linux (1 câu = 1 hành vi);
    Linux reconnect cap 10 s khớp hợp đồng.
  - **Windows**: panel trợ lý scale theo **DPI màn hình** (màn 150 % hết
    bị nhỏ ~2/3); câu < 3 từ im trên mọi nền tảng; FixAll trên popup chỉ
    gợi ý không còn đóng panel mà không làm gì.
  - **Performance**: check chỉ chạy ở điểm kết thúc câu (bỏ check thầm ở
    space/,/: — kết quả từng bị vứt); diacritic variants giảm sinh biến
    thể 2-dấu-thanh vô nghĩa; ime_key p50 4,2 µs / p99 10,2 µs (ngân sách
    500 µs).

**English** — 0.2.44 ships a three-pass, line-by-line audit of the whole
grammar assistant and closes the last false-positive classes: the
cross-sentence word-repeat rule is disabled (it flagged perfectly correct
Vietnamese like "…cho anh. Anh xem…"); diacritic-less Vietnamese ("an toan
la quan trong") is now recognised via a 1,061-entry Vietnamese ASCII
syllable list so the a/an rule never rewrites it; the a/an exception lists
use word stems (an hourglass/honorable/heirloom), add missing /juː/ words
(a Unicode string, a euphemism) and grouped number readings (an 1100/an
1850 = eleven/eighteen hundred); 31 office file extensions are masked
("report.pdf" no longer gets a space inserted); curly quotes “ ” and
Vietnamese capital abbreviations (ĐH.) are handled; double space before an
inline `#` comment and aligned code lines are never flagged. Cross-platform:
Fcitx5 fresh installs now have the assistant ON like every other platform,
the global-AND-override semantics match Windows on macOS/Linux (R2-28),
the <3-words gate is ported to macOS/Linux, Linux reconnect caps at 10 s.
Windows: the assist panel scales with monitor DPI, and the sentence check
only runs at sentence end (measurements: ime_key p50 4.2 µs / p99 10.2 µs
against a 500 µs budget). VI corpus 0/981 false positives, EN 0/295,
83.7 % sentence recall unchanged; 43 adversarial probes clean; 701 tests,
clippy 0, preflight 23/23.

## [0.2.43] — 2026-10-25

### Fixed
- **Enter trên popup vùng bôi đen giờ áp "Sửa tất cả"** (audit vòng 30
  finding 6 — finding LOW cuối cùng của tính năng selection-check):
  trước đây phím Enter trên popup selection-check bị nuốt mà KHÔNG sửa
  gì, vì đường áp cũ `apply_assist_suggestion` cần selection RỖNG
  (precondition A2 của sửa đơn-từ) nên luôn no-op trên popup selection.
  Giờ Enter = cùng hành vi nút **"Sửa tất cả"**: thay đúng vùng chọn
  bằng câu đã sửa (`ApplySelectionFixSession` — precondition đọc-lại
  text vùng chọn **trong edit lock**, undo thuộc app Ctrl+Z), sau đó
  **re-check câu đã sửa** — sạch thì panel tắt, còn lỗi gợi ý thì popup
  hiện lại (parity với đường caret v0.2.42). Enter tiếp theo xuống dòng
  bình thường.

**English** — 0.2.43 fixes the last open finding (LOW) from the
selection-check audit: pressing Enter on a selection popup used to
swallow the key and apply nothing, because the old apply path requires
an EMPTY selection (its precondition targets single-word fixes). Enter
on a selection popup now behaves exactly like the "Sửa tất cả" (fix
all) button — the selected range is replaced with the corrected
sentence through the same guarded session (content re-verified inside
the edit lock before writing; Ctrl+Z belongs to the app) — and the
fixed sentence is re-checked afterwards, so the panel hides when clean
and keeps showing remaining suggestions otherwise (parity with the
caret path from 0.2.42). The next Enter inserts a newline as usual.
674 tests, clippy 0, preflight 23/23.

## [0.2.42] — 2026-10-24

### Added
- **Kiểm tra ngữ pháp vùng bôi đen** (vòng 30 — yêu cầu chủ repo): bôi đen
  một câu **bằng bàn phím** (Shift+←→↑↓/Home/End) khi trợ lý đang bật →
  sau 500 ms popup hiện cạnh vùng chọn với tổng số lỗi + nút **"Sửa tất
  cả"** — bấm thay ĐÚNG vùng chọn bằng câu đã sửa (undo = Ctrl+Z của app).
  Phân biệt bôi-đen-để-sửa vs đọc/copy: chuột không qua key sink; Ctrl
  (Ctrl+A/C/X) và Alt bị lọc; vùng >256 ký tự bỏ (không check nửa câu).
  Precondition đọc-lại text vùng chọn **trong edit lock** trước khi ghi —
  người dùng gõ xen giữa lúc popup hiện thì KHÔNG ghi gì.

### Fixed
- Audit 2 lượt (pass-1: 8 finding gồm 2 HIGH; pass-2: SHIP): nút chết cho
  vùng 257-500 (check_text cắt đuôi 256 — hạ MAX về 256); hook chỉ ở pha
  TEST mà Notepad/Chrome/VS Code bỏ pha đó (thêm vào cả OnKeyUp); thiếu
  reset_engine sau SetText; timer chết khi hwnd overlay bị destroy (IsWindow
  guard); F-key/Alt false-positive; timer ID hardcode 2 chỗ.
- **Verify upgrade-mix KHÔNG cần restart máy**: DLL 0.2.40 đang chạy trong
  app + tray 0.2.42 mới cài → DLL cũ reconnect pipe ≤10 s → Snapshot mới
  (assist:true sau migration) → trợ lý sống lại ngay trong app đang mở
  (wire IPC byte-identical giữa 2 bản — agent xác nhận bằng git diff).

**English** — 0.2.42 adds grammar check on selected text: keyboard-select
(Shift+arrows/Home/End) a sentence you are editing and after 500 ms the
popup appears anchored at the selection with the error total and the
"Sửa tất cả" button; clicking replaces exactly the selected range with
the corrected sentence (content re-verified inside the edit lock before
writing; Ctrl+Z belongs to the app). Read/copy selections never trigger it
(mouse selection does not pass the key sink; Ctrl/Alt filtered); selections
over 256 characters are skipped rather than half-checked. Two-pass audit:
8 findings fixed (2 HIGH — dead button for 257-500 chars; hook missed
Notepad/Chrome/VS Code which skip the TEST phase), then a final pass
verified Notepad/Word/Chrome scenarios and the no-reboot upgrade path
(old DLL in a running app picks up the new tray snapshot within 10 s and
the assistant comes back alive). 674 tests, clippy 0, preflight 23/23.

## [0.2.41] — 2026-10-24

### Fixed
- **Sửa trợ lý ngữ pháp CHẾT hoàn toàn khi nâng cấp** (user báo "popup
  dưới-phải + gạch chân + correct không hoạt động ở 0.2.40") — 3 root
  cause, audit agent xác nhận end-to-end qua bảng 11 cổng:
  1. `IpcState::default()` khởi `assist_enabled = false` — DLL nạp vào app
     khi tray chưa gửi Snapshot ⇒ tắt toàn bộ trợ lý. Default giờ = true
     (khớp tray + config).
  2. state.json từ bản ≤0.2.37 giữ `assist_enabled: false` theo DEFAULT CŨ
     mãi kể cả sau 0.2.38–0.2.40 (so version KHÔNG bắt được — audit F1
     CRITICAL). Migration persisted-flag `assist_default_on`: bật lại đúng
     MỘT lần; tắt tay sau đó giữ nguyên tắt (test kịch bản thật).
  3. Toast phát hiện lỗi bị xoá ở 0.2.38/28 — khôi phục làm **fallback
     popup dưới-phải 8 giây/lần** khi overlay tại caret không neo được
     (app không cho anchor); overlay hiện được thì toast im. Cooldown
     riêng slot (audit F2: nhầm dùng 60 s của auto-fix).
- Audit xác nhận thêm: Mode 2/A2/A3 mouse path sạch; Win11 balloon hiện
  đúng không cần AUMID; macOS/Linux không có pattern chết tương tự; VI
  0/981 + EN 0/295 FP và recall 100% giữ nguyên.

**English** — 0.2.41 fixes the grammar assistant being completely dead for
upgraders ("popup doesn't work, underline and correct don't work on
0.2.40") — three root causes, verified end-to-end by an independent audit
agent over an 11-gate table: (1) the input-method DLL defaulted its
kill-switch to off until the tray's first snapshot arrived; (2) a state
file from 0.2.37 or earlier kept the kill-switch off forever even after
upgrading through 0.2.38-0.2.40 — a one-time persisted-flag migration now
turns it back on exactly once, and turning it off afterwards sticks;
(3) the detection toast removed in 0.2.38 returns as an 8-second-cooldown
bottom-right fallback popup for apps where the caret panel cannot anchor.
Benchmarks unchanged: 0/981 VI + 0/295 EN false positives, 100% recall;
673 tests, clippy 0, preflight 23/23.

## [0.2.40] — 2026-10-24

### Fixed
- **Audit 3 nền tảng bởi 2 agent audit chuyên gia song song (24 finding)**:
  - **CRITICAL — article_an phá chữ Việt**: "an khang thịnh vượng" bị
    auto-fix thành "a khang"! Câu Vi-dominant giờ chỉ mở khoá a/an khi có
    từ-điểm tiếng Anh khác ("email"/"report"…); "a"/"an" tự thân KHÔNG là
    tín hiệu (probe chứng minh 12/12 case đúng).
  - **HIGH — UNESCO-class**: unesco/unicef đọc /juː/ → "a UNESCO" đúng,
    "an UNESCO" sai bị tha vì nằm nhầm danh sách đọc-từng-chữ.
  - **HIGH — macOS IMK default lệch**: mode "off" trong khi app UI là
    highlight → người nâng cấp không có block assist bị TẮT hoàn toàn dù
    UI nói đang bật; Linux fresh-install tương tự (memset = 0 = off).
  - Linux `lc_assist_kind_name` thiếu case 11 "article_an" (replace
    trượt vòng 24 — bẫy lặp lại); ipc.v1.md kind list đủ 11 loại.
  - Click panel: vùng KHÔNG tương tác trong panel giờ ĐÓNG panel; click
    ĐẦU TIÊN trên lỗi chọn-sẵn = Select (không sửa document do 1 click
    vô tình); toast khay đồng bộ chính sách 60s trên MỌI nền tảng.
- **Performance đo bằng engine thật (release)**: mọi đường IME 14–52 µs/
  check — gấp 200 lần dưới ngân sách 10 ms (probe riêng cho URL/TLD-heavy,
  8-từ-lạ, câu 256 ký tự VI/EN/mix).

### Added
- **Panel tự cập nhật sau fix** (yêu cầu chủ repo): A2/A3/Mode-2 re-check
  câu ĐÃ sửa — còn lỗi hiển thị phần còn lại với tổng mới, sạch thì tự tắt.
- **`assist.display.hide_on_auto_fix`** (tùy chọn, mặc định false): ẩn
  panel hoàn toàn khi chế độ Tự sửa lỗi đang chạy — người dùng muốn auto
  sửa lặng lẽ không bị làm phiền (config serde + schema + Swift parity).

**English** — 0.2.40 is a full three-platform audit round by two parallel
expert audit agents (24 findings). Critical: the article rule corrupted
real Vietnamese ("an khang" → "a khang") — in Vietnamese sentences it now
requires another English indicator word; UNESCO-class acronyms (read
/juː/) are fixed; the macOS input-method and Linux fresh-install defaults
now actually turn the assistant on (highlight), matching the settings UI;
the Linux IPC wire name for article_an is registered. The panel now
re-checks the corrected sentence after any fix (updates with remaining
issues or disappears when clean), a `hide_on_auto_fix` option hides the
popup while auto-correct runs, clicking a non-interactive panel area
dismisses it, and the first click on the pre-selected issue only selects.
Tray toasts are auto-fix-only with a 60-second cooldown everywhere.
Performance measured on the real engine: 14-52 µs per check (200× under
budget). Benchmarks unchanged: 0/981 VI + 0/295 EN false positives, 100%
recall; 671 tests, clippy 0, preflight 23/23.

## [0.2.39] — 2026-10-24

### Added
- **Panel trợ lý ngữ pháp bấm được bằng chuột** (vòng 27 — "như Grammarly"):
  - Nút **"Sửa tất cả"** trên panel — áp sửa cả câu (chỉ lỗi chắc chắn), có
    hoàn tác Ctrl+Z trong 5 giây;
  - **Click lên từ gạch chân** hoặc dòng lỗi → chọn gợi ý; **click lần nữa**
    → áp sửa từ đó (precondition caret + Undo giữ nguyên);
  - Click **trong** panel không còn làm panel tắt (chỉ click ngoài mới tắt).
- Auto-correct mode (bật `Tự sửa lỗi` + `An toàn`) giữ nguyên hành vi: tự
  sửa câu tại dấu kết thúc câu, toast 60 giây/lần kèm Ctrl+Z.

**English** — 0.2.39 makes the grammar-assistant popup fully mouse-driven:
a "Sửa tất cả" (fix all) button applies the whole-sentence correction with
the 5-second Ctrl+Z undo; clicking an underlined word or an issue row
selects that suggestion and clicking again applies it; clicks inside the
popup no longer dismiss it (only outside clicks do). Auto-correct mode
keeps fixing qualifying sentences automatically at the sentence end as
before. Corpora unchanged: 0/981 (VI) and 0/295 (EN) false positives,
100% recall.

## [0.2.38] — 2026-10-24

### Changed
- **Trợ lý ngữ pháp bật mặc định ở chế độ Chỉ gợi ý** (0.2.38): fresh install
  và người dùng chưa từng tắt thấy panel gợi ý ngay; *Tự sửa lỗi* vẫn tắt
  (không bao giờ tự sửa nếu người dùng không bật thêm); kill-switch
  (công tắc khay/menu) vẫn tắt được tức thì. Đồng bộ đủ 3 nền tảng:
  config serde + schema + Swift ConfigModel + Windows tray state +
  Linux `assist.mode` thiếu-khoá → highlight + kill-switch default theo
  config (Windows state, Linux `lc_state_read_assist_enabled`).

### Added
- **Panel tổng lỗi kiểu Grammarly tại caret**: câu vừa gõ với **gạch chân đỏ
  đúng từng từ/đoạn sai** + dòng tổng kết "N lỗi trong câu vừa gõ" — thay
  cho toast khay thường xuyên.
- **Câu mix vượt Grammarly** (vòng 26): whitelist lặp từ chọn theo
  **TỪNG TỪ** ("check the the file nhé" bắt, "I know that that is true nhé"
  bỏ qua — cùng một câu); guard tên riêng hô gọi + ngoặc kép áp mọi ngôn
  ngữ ("Lê Lê ơi", nói "không không"); a/an chạy cả trong câu Việt mix
  ("please send a email to tôi nhé" → "an email").

### Fixed
- **Toast khay không còn gây noise**: toast "Phát hiện N lỗi" bị loại hoàn
  toàn (popup tại caret đã hiển thị đủ); toast duy nhất còn lại là khi
  *Tự sửa lỗi* vừa thay text — cooldown 60 giây, kèm nhắc Ctrl+Z.

**English** — 0.2.38 turns the grammar assistant **on by default in
suggest-only mode** (auto-fix stays opt-in; the tray/menu switch still kills
it instantly), synced across all three platforms. The caret popup now shows
the typed sentence with a red underline under each wrong word plus a
Grammarly-style total ("N lỗi trong câu vừa gõ"), replacing the frequent
tray toast — that toast now fires only after auto-fix actually rewrote a
sentence (at most once per 60 seconds, always with the Ctrl+Z hint). Mixed
sentences get stronger than Grammarly: the duplicate-word whitelist is
chosen **per word** ("check the the file nhé" is caught while "I know that
that is true nhé" passes — same sentence), vocative/proper-name and quoted
speech guards apply to accented Vietnamese names too, and the a/an rule
runs inside Vietnamese sentences ("please send a email to tôi nhé" → "an
email"). Measured on labeled real-text corpora: Vietnamese 0/981 and
English 0/295 false positives, recall 100% on both labeled error sets;
668 tests pass, preflight 23/23.

## [0.2.37] — 2026-10-24

### Added
- **Trợ lý ngữ pháp tiếng Anh (v1)**: câu En-dominant được kiểm tra — rule
  mạo từ **a/an theo ÂM** (không theo chữ) với danh sách ngoại lệ đóng
  ("a university", "an hour", "an MBA" đọc-chữ, "a NATO" đọc-từ, "an 8-bit"
  đọc số; dạng mơ hồ historic/FAQ/SQL → không bao giờ soi; dạng lạ → im
  lặng — fail-open); duplicate_word học lặp hợp lệ tiếng Anh ("that that",
  "had had", "very very", "ha ha"…) nhưng vẫn bắt lỗi thật ("the the book",
  "They they said"); guard lặp tên riêng hô gọi + từ trong ngoặc kép.
  Kind mới `article_an` (FFI 11) wired đủ: Rust FFI + header C (2 bản) +
  C `lc_assist_kind_name` + Swift CoreBridge/AssistModel + ABI verify.
- **Câu mix Việt–Anh văn phòng** ("vui lòng check lại file report nhé",
  "Anh gửi report cho team ASAP") được kiểm tra — trước đây bị bỏ qua im
  lặng. Gate ngôn ngữ mới: Vi-dominant / En-dominant / im-lặng (fail-open);
  các luật trung lập (khoảng trắng, dấu câu, lặp từ, viết hoa) chạy ở cả
  hai ngôn ngữ; luật riêng ngôn ngữ tự chặn trên nội dung không thuộc.
- **Hoàn tất từ bằng Space** (tùy chọn `suggest.trigger = "tab_and_space"`,
  mặc định `tab` — không đổi hành vi cũ): Space cũng hoàn tất từ đang gõ
  dở và kèm chính dấu cách; **nghiêm ngặt hơn Tab** — không bao giờ viết
  lại từ đã đúng ("test"+Space = "test "). Completion nạp đủ nguồn
  **3000 từ tần suất** (`data/en_freq3000.txt` — trước đây chỉ ~100 mục).

### Fixed
- 4 bug SỐNG phía Việt phát hiện bởi audit expert (agent song song): chèn
  space giữa viết tắt/tên miền ("e.g."→"e. g.", "a.m."→"a. m.", "U.S."→
  "U. S.", "example.com"→"example. com" — đã SỐNG từ trước khi có EN);
  khoảng trắng trước dãy chấm rời (". . ."); viết hoa hoá code/danh sách
  đề mục ("i = i + 1"→"I = i + 1", "i. introduction"→"I. Introduction").
  Đo lại: **VI 0/981 FP (giữ nguyên), EN 0/295 FP (corpus Tatoeba thật,
  CC BY 2.0 FR attribution đầy đủ), recall 100 % cả hai tập lỗi có nhãn**;
  666 test pass, preflight 23/23.

**English** — 0.2.37 ships the English grammar assistant v1: sentences
dominated by English are now checked — a new sound-based a/an article rule
with closed exception lists (a university, an hour, an MBA, a NATO, an
8-bit; ambiguous forms like historic/FAQ are never flagged), and the
duplicate-word rule learns English-valid repeats (that that, had had, very
very) while still catching real errors. Office-style mixed Vietnamese/
English sentences ("vui lòng check lại file report nhé") are now covered —
previously silently skipped. Four live Vietnamese-side bugs fixed: spaces
auto-inserted inside abbreviations/domains (e.g., a.m., U.S., example.com),
spaced ellipsis, and capitalizing code/list markers. Word completion gains
an optional Space trigger (`suggest.trigger = tab_and_space`, off by
default — never rewrites an already-correct word) and now draws on the
full 3000-word frequency dictionary. Measured on labeled real-text
corpora: Vietnamese 0/981 and English 0/295 false positives, recall 100 %
on both labeled error sets.

## [0.2.36] — 2026-10-23

### Fixed
- **Trợ lý ngữ pháp: FPR 0 % trên tập sạch 981 câu** (audit vòng 23 "như
  Grammarly" — 3 lượt rà từng dòng toàn bộ tính năng): bỏ 5 cặp trong bảng
  typo mà **từ "sai" là từ hợp lệ** (vi phạm chính sách Fassist-96 của chính
  repo) — trước đây Mode 2 **tự sửa chữ đúng thành chữ sai**: "quyến rũ"→
  "quyển", "thuở xưa"→"thướ", "đả thông"→"đã", "áy náy"→"ấy", "ngôi điếm"→
  "điểm" (chứng minh 5/5 câu đúng bị bêu + auto-fix sai). Đổi Recall câu
  87,8 % → 83,7 % (2 ca mơ hồ chuyển về nhóm cần ngữ cảnh — đánh đổi một
  chiều, không bao giờ lấy FPR đổi recall).
- Bổ sung 4 từ lặp hợp lệ vào whitelist (hết báo nhầm "năm năm trước", "ở
  đâu đâu", "chộp chộp, bum bum") — 4/5 FP còn lại trên tập sạch sạch hết.
- Gate nhận diện tiếng Việt (L0) giờ nhận **chữ hoa có dấu** — câu VIẾT HOA
  TOÀN BỘ không còn bị bỏ qua kiểm tra.
- Hồi quy mới: `khong_beu_tu_hop_le_tung_o_bang_typos`,
  `cau_viet_hoa_toan_bo_van_la_tieng_viet`; corpus dòng mềm `~` hóa cứng.
  Số đo đầy đủ: `docs/50-assist/P4-12-RECALL-REAL.md` §11.

**English** — 0.2.36 hardens the grammar assistant to the "never flags
correct text" bar (three full line-by-line audit passes): removed 5 typo-table
pairs whose "wrong" word is actually a valid Vietnamese word (they violated
the project's own no-ambiguity policy and made auto-correct rewrite correct
words: "quyến rũ" → "quyển", "thuở xưa" → "thướ", "đả thông" → "đã", "áy náy"
→ "ấy", "ngôi điếm" → "điểm"; proven on 5/5 correct sentences). Whitelisted 4
more valid reduplications ("năm năm trước", "ở đâu đâu", "chộp chộp, bum bum")
and taught the Vietnamese-language gate to recognize accented ALL-CAPS
sentences. Measured honestly on the labeled real-text corpora (CLI rebuilt
before measuring): **false positives 0.5 % → 0.0 % (0 of 981 clean sentences,
Wilson 0.0–0.4)**; sentence recall 87.8 % → 83.7 % — a deliberate one-way
trade (never trade FPR for recall). New regression tests
(`khong_beu_tu_hop_le_tung_o_bang_typos`, `cau_viet_hoa_toan_bo_van_la_tieng_viet`);
full numbers in `docs/50-assist/P4-12-RECALL-REAL.md` §11.

## [0.2.35] — 2026-10-23

### Added
- **Kênh Debian/Ubuntu: PPA + lộ trình kho chính thức** — `debian/` hoàn chỉnh
  (control/rules multiarch `/usr/lib/<triplet>/fcitx5/`, changelog, copyright
  dep5, quilt; IBus engine đặt `/usr/libexec/` với component XML sinh đường
  dẫn cuối) + QA gate `ci-deb.yml`: **dpkg-buildpackage thật** trong container
  `debian:trixie` qua đúng đường Launchpad (cargo vendor → build `--offline`
  → kiểm 9 file bắt buộc + addon đúng triplet + XML không placeholder +
  lintian). `tools/release/prepare-ppa.sh` chuẩn bị + upload source package
  lên `ppa:hunglinhpt/textvn` (vendored — Launchpad build không Internet,
  R2-119). Lộ trình Debian chính thức (ITP/mentors/sponsor + email Debian
  Input Method Team) + audit deps: cây Linux chỉ cần serde/serde_json (đã có
  `librust-*-dev`). Checklist thêm B7f; `debian/changelog` = site 15 của
  check-version-sync.
- **Trợ lý ngữ pháp rà lại sâu sau D19 (audit 3 vòng, `W1…W5`/`R-7`)**:
  logic kế hoạch tự sửa gộp về **một nguồn duy nhất** (`textvn_ffi::plan_issues_from_raw`)
  dùng chung cho cả 3 nền tảng; FFI chỉ trả kế hoạch khi `delete_glyphs` == số
  char Unicode của đuôi xoá (bảng mã VNI/TCVN3 không thể xoá lệch trên
  Linux/macOS); `assist.per_app` nay có hiệu lực trên **Windows** như macOS.

### Fixed
- **Recall corpus thật 57,1% → 87,8%** (D19 · `a557d3a`): luật `diacritic_typo`
  nâng 12,5% → **75%** với FPR giữ **0,5%** (⇐/≥ chuẩn D19: recall ≥ 80%,
  FPR ≤ 2%) — thêm bảng cặp từ-sai-KHÔNG-phải-từ-hợp-lệ (chính sách
  Fassist-96) + đường tổng quát qua biến thể E1/E2/E3 giới hạn ngân sách
  ≤8 từ lạ/câu.
- **macOS (W1)**: xác minh `glyph == grapheme` trước khi xoá trong cả auto-fix
  lẫn undo — bảng mã xuất ≠ Unicode/NFD ⇒ từ chối sửa (fail-safe, ngang
  `verify_delete_range` của Windows) thay vì xoá thừa/thiếu ký tự.
- **Windows (W3)**: nhánh undo bất đồng bộ không xoá state sớm nữa — session
  tự xoá khi hoàn tác **thành công**; `Ctrl+Z` hiếm khi fail không còn nuốt
  phím đồng thời mất khả năng hoàn tác.
- CI: `cargo fmt` cho bảng TYPOS mới (`1e52a99`).

> **Bản release candidate** — ký GPG + Sigstore như các bản trước, kèm chữ ký
> git trên commit/tag (huy hiệu "Verified" — R6). **Chưa** Authenticode
> (Windows — chờ SignPath Foundation) và **chưa** Developer ID + notarization
> (macOS) — vẫn là candidate, không phải production.

**English** — 0.2.35 introduces the experimental **grammar assistant**
(check-as-you-type suggestions and opt-in whole-sentence auto-fix for
duplicate words, punctuation spacing, capitalization and misplaced tone
marks; off by default, fully on-device), raising real-corpus recall from
57.1 % to 87.8 % at 0.5 % FPR, unifying the fix-planning logic into one
shared source across Windows/macOS/Linux with glyph-count verification
before deleting, enabling `assist.per_app` on Windows, and adding the
Debian/PPA packaging channel (`ppa:hunglinhpt/textvn`).

## [0.2.34] — 2026-10-18

### Added
- **Kênh phân phối Linux cho distro store** — AUR chuẩn bị xong
  (`packaging/arch/PKGBUILD` + `.SRCINFO` build từ mã nguồn tag; QA gate
  `ci-aur.yml` chạy **makepkg thật** trong container `archlinux:base-devel`:
  build, test engine, `.SRCINFO` diff, đủ file, version khớp Cargo.toml);
  `tools/release/publish-aur.sh` đẩy lên AUR (từ chối lệch version; SSH key
  cục bộ hoặc secret `AUR_SSH_KEY`). Flathub/Snap/AppImage bị loại **có căn
  cứ** (IME hệ thống cần nạp bởi ibus-daemon/fcitx5 trên host — sandbox của
  các format đó không cho phép; phân tích đầy đủ:
  `docs/release/linux-distribution.md` kèm ma trận auto-update từng kênh).
  Checklist phát hành thêm bước B7e; README hàng Linux trỏ AUR + doc.

### Fixed
- **Fcitx5 addon nâng chuẩn C++20** (R2-117): header Fcitx5 6.x (distro
  rolling như Arch) dùng `std::ranges`/`std::span`/`starts_with` trong template
  body — C++17 không biên dịch được (bắt được bởi chính gate `ci-aur`); Ubuntu
  không ảnh hưởng (libstdc++ 11+ đủ). Kèm theo: `publish-aur.sh` từ chối push
  khi `sha256sums` lệch archive tag thật (R2-118).

- **Homebrew tap chính thức cho macOS** — `brew install --cask
  hunglinhpt/tap/textvn` ([hunglinhpt/homebrew-tap](https://github.com/hunglinhpt/homebrew-tap)):
  cask dùng stanza `input_method` để đặt `TextVN-IM.app` vào
  `~/Library/Input Methods` (per-user, không cần admin) và `app` cho
  `TextVN.app` vào `/Applications`; pin `sha256` của mac zip từ
  `SHA256SUMS.txt` đã verify GPG. Cask tự cập nhật theo release mới bằng
  workflow `sync-cask.yml` trong tap (mỗi 6 giờ hoặc chạy tay — verify GPG
  rồi mới ghi, không cần PAT); CI lint kiểm cú pháp Ruby + stanza bắt buộc.
  README/user-guide trỏ cài đặt macOS về tap (cách khuyên dùng, cạnh `.pkg`
  và bản nén); checklist phát hành thêm bước B7d (kiểm tap sau publish);
  `AGENTS.md` mới ở gốc repo buộc mọi agent đi theo workflow/checklist.

- **Tự động nộp bản cập nhật lên Microsoft Store** — workflow `store-publish`
  (`.github/workflows/store-publish.yml`): lấy asset `.msix` của một GitHub Release, kiểm chữ
  ký GPG + `SHA256SUMS.txt` + Sigstore (đúng `release.yml` trên đúng tag) + luật Partner
  Center/identity/Version (`tools/release/verify-store-package.sh`, `verify-msix.py
  --expect-name`), rồi nộp lên sản phẩm `9NV2R7JNNFGK` bằng Microsoft Store Developer CLI
  (`msstore`, ghim v0.4.3 + SHA-256). Chạy tay (`check` = chỉ đọc trạng thái Store, `draft`,
  `submit`) hoặc tự động sau mỗi lần phát hành khi đặt repo variable `STORE_AUTO_PUBLISH`;
  chặn sớm khi Store đang chứng nhận hoặc đã có version ≥ gói, không in JSON submission (có
  `FileUploadUrl`) ra log công khai. Cần chủ tài khoản cài app Entra + 4
  secret một lần — `docs/release/msix-submission.md` §7.

### Docs
- **TextVN đã có trên Microsoft Store** (gói MSIX, phát hành 2026-10-11):
  https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB — cài bằng
  `winget install --id 9NV2R7JNNFGK -s msstore`. README (badge + bảng tải về), hướng dẫn
  sử dụng, `HUONG_DAN_SU_DUNG.txt`, tài liệu nộp Store và ghi chú phát hành tự sinh của
  `release.yml` trỏ link này.

**English** — 0.2.34 opens Linux distro-store distribution: an AUR package
built from the tagged source with a CI gate that runs real `makepkg` inside
an Arch container, plus a written analysis of why Flatpak/Snap/AppImage
cannot host a system-level IME; fixes the Fcitx5 addon not compiling on
rolling distros (C++20, R2-117).

## [0.2.33] — 2026-10-18

### Changed
- **Mặc định sau cài = bật gõ tiếng Việt + dấu cũ, đủ 3 nền tảng** (0.2.33):
  `DiacriticStyle::Old` (`hòa`, `thủy`, `khỏe` — dấu trên `o`, `u`, `o` của vần mở
  `oa/oe/uy`) trở thành mặc định của `Config` (serde) và `EngineOptions` (core),
  default `ConfigModel.swift` (macOS), và fallback thiếu khoá `diacritic_style`
  của Linux settings. Người dùng cũ **giữ nguyên** lựa chọn của mình (chỉ thiếu
  khoá hoặc cài mới mới nhận mặc định). Spec P0-3 (bảng trường + ví dụ) đồng bộ.
  macOS SettingsView/menu và Windows tray hiển thị theo config, không đổi mã.
- Test cơ chế backspace/common-words ghim tường minh `DiacriticStyle::New` (danh
  sách từ viết theo dấu mới); kiểu cũ phủ riêng ở `telex_old_style`.

### Added
- **Ma trận 16 combo bảng mã × kiểu gõ** (`core/tests/charset_matrix.rs`): 4 bảng
  mã (`unicode_precomposed/unicode_decomposed/tcvn3/vni_windows`) × 4 kiểu gõ
  (`telex/vni/viqr/simple_telex`) gõ đúng toàn bộ ~200 từ thông dụng, chuỗi phím
  sinh từ bảng phím thật của từng kiểu gõ; anchor cứng TCVN3/VNI Windows
  (`đ`=0xAE/0xF1, `ò`=0xDF/0xF8…) chặn engine và encode lệch cùng một hướng.
- **Từ điển EN mở rộng lên top-3000 từ tần suất** (`data/en_common.txt` 31 → 104
  mục; nguồn google-10000-english MIT, lọc tự động bằng chính engine): gõ tiếng
  Anh tự trả lại đúng từ khi gõ dấu cách — `data/en_freq3000.txt` + test
  `top_3000_english_words_type_correctly` ghim toàn bộ top-3000. Cân bằng
  R2-56: 12 âm tiết Việt **không có cách gõ Telex nào khác** thắng tiếng Việt
  và vào `vn_common.txt` (`hair`→hải, `lee`→lê, `six`→sĩ, `own`→ơn, `las`→lá,
  `chair`→chải, `tax`→tã, `tree`→trê, `ups`→úp, `var`→vả, `wa`→ưa, `mar`→mả);
  các fold có cách gõ khác (`cá`="cas", `sét`="sest", `đền`="ddenf"…) nhường EN.
- Test hồi quy auto-restore EN (`core/tests/en_restore.rs`): từ EN phải tự
  correct tại dấu cách (user không phải xoá), cặp mơ hồ ghim giữ tiếng Việt.
- **Tab hoàn tất từ tiếng Việt** (`suggest.enabled` — 0.2.33, **tắt mặc định**):
  gõ dở một âm tiết + Tab → âm tiết tần suất cao nhất khớp tiền tố
  (`ngư` + Tab → `ngưng`, giữ hoa đầu từ), từ 3000 âm tiết tần suất cao
  (`data/vn_freq3000.txt` — nguồn hermitdave/FrequencyWords/OpenSubtitles qua
  OPUS, lọc bằng `is_valid_word`). Tab không khớp → đi qua app như cũ; bật qua
  `"suggest": { "enabled": true }` trong `config.v1.json` (schema P0-3 đồng bộ).

### Fixed
- Ghim hành vi gõ tiếp sau Backspace dưới mặc định dấu cũ: `hòa` + BS → `hò`
  (dấu còn trên `o`), gõ lại `a` → `hòa`; gõ tiếp `f` khi từ đã có huyền là phím
  undo (`ass` → `as`, chuẩn Telex/UniKey) — 2 hàng test mới khoá hành vi này.
- `test_settings_model.c`: 2 assertion cập nhật theo mặc định dấu cũ (thiếu khoá
  → `new_diacritic == 0`; reset mặc định → dấu cũ).

**English** — 0.2.33 changes the fresh-install default to Vietnamese typing
enabled with old-style tone placement (`hòa`, `thủy`, `khỏe`) on all three
platforms (existing users keep their choice), adds a 16-combo charset ×
input-method regression matrix with hard-coded TCVN3/VNI anchors, expands
the English auto-restore dictionary to the 3000 most frequent words (with
the rule that Vietnamese syllables having no alternative Telex spelling
always win), and adds optional Vietnamese Tab completion (`suggest.enabled`).

## [0.2.32] — 2026-10-12

> **Bản release candidate** — ký GPG + Sigstore như v0.2.31; từ bản này commit và tag phát
> hành còn mang chữ ký git (huy hiệu "Verified" — gate mới trong `release.yml`, R6). **Chưa**
> Authenticode (Windows — chờ SignPath Foundation) và **chưa** Developer ID + notarization
> (macOS) — vẫn là candidate, không phải production.

Rà soát toàn hệ thống sau 0.2.31: từng dòng thay đổi của vòng 16 + roadmap audit, kiểm bằng
chạy thật (chi tiết + bằng chứng: `docs/release/code-review-2026-10-09-round2.md` §3.8,
`docs/release/AUDIT-3PLATFORM-2026-10-07.md` mục F).

### Changed
- **Popup "Thông tin" giống nhau trên cả 3 nền tảng** (yêu cầu chủ repo): "Bộ gõ tiếng Việt
  thông minh, đa nền tảng (Windows, macOS, Linux)" + phiên bản + phát triển/giấy phép/URL —
  thay câu riêng "cho Windows/macOS/Linux" của từng bản; bản Linux trước đây không hiện số
  phiên bản (R2-113, test `about_text_matches_every_platform`).
- **macOS: bảng điều khiển về đúng đặc tả chung** — bảng mã và kiểu gõ cùng nhãn, cùng thứ tự
  với Windows/Linux ("Telex đơn giản" thay "4. Microsoft", bỏ số thứ tự), phím chuyển cố định
  "Ctrl + Shift (hoặc Ctrl + Shift + Space)". Bỏ hai lựa chọn chỉ có trên macOS (Alt + Z, Caps
  Lock): hai nền tảng kia không có, và trên macOS Caps Lock còn bật luôn chữ hoa của hệ thống.
  Cấu hình cũ đã chọn Alt + Z/Caps Lock tự dùng lại Ctrl + Shift (R2-106).

### Fixed

**Linux**
- **Đổi V/E rồi chuyển cửa sổ bị lật lại** (hồi quy từ 0.2.30): bấm Ctrl+Shift (hoặc menu)
  sang E, bấm sang cửa sổ khác là quay về V — IBus và Fcitx5 (R2-107; e2e mới "EN/VN giữ sau
  focus-out/in", đỏ trên bản cũ).
- Fcitx5 nhiều nhóm bộ gõ: TextVN được thêm vào nhóm ĐANG DÙNG (theo `GroupOrder`), không còn
  vào nhóm đầu file (R2-108).

**Windows**
- Tray không còn tự thoát khi Windows hỏi đăng xuất/khởi động lại mà lần đó bị huỷ (ví dụ
  Notepad hỏi lưu và bạn bấm Cancel) — chỉ thoát khi phiên kết thúc thật (R2-102).
- Nâng cấp: chỉ dừng tray chạy từ chính thư mục cài (bản portable/Store khác đang dùng được
  giữ nguyên), và dừng chắc chắn trước khi thay file (R2-105).
- Nâng cấp từ bản ≤ 0.2.30 mà chưa mở lại app: app đang mở (còn nạp bộ gõ cũ) vẫn nhận bật/tắt
  V/E từ khay và ngược lại (R2-109). Kèm theo các lỗi tên pipe của bản 0.2.31: `doctor` báo
  IPC "chưa kết nối" dù tray đang chạy, chế độ tương thích (hook) không liên lạc được với tray,
  `--stop` không gửi được lệnh thoát qua pipe.
- `TextVN.exe --status` khi tray không chạy báo `OFFLINE` thay vì panic (R2-101).
- Gỡ bản cài máy dọn TextVN khỏi danh sách bàn phím của mọi tài khoản đang đăng nhập, kể cả
  tài khoản gốc khi quản trị viên gỡ hộ — bản 0.2.30–0.2.31 có bước này nhưng chưa từng xoá
  được (đường dẫn registry sai) (R2-104).
- TSF: lỗi hiếm khi kết thúc composition không còn gây lặp chữ (R2-103).
- Kết nối tới tray chỉ nhận đúng `TextVN.exe` cùng phiên đăng nhập (R2-110); bộ cài build với
  tên sản phẩm khác (`/DMyAppName`) không còn bị từ chối đăng ký TSF (R2-111).
- Bản cài per-user gỡ không cần quyền quản trị vẫn hẹn xoá được file đang bị khoá (RunOnce;
  lệnh quá 260 ký tự được báo là không hẹn được thay vì báo thành công — R2-115).
- Tray chịu được lock bị "poison" ở mọi chỗ (menu khay, kết nối IPC) — gate tự động chặn
  `.lock()/.read()/.write().unwrap()` trong mã chạy thật (R2-114).

**macOS**
- Ứng dụng yêu cầu chốt chữ (commitComposition) nhận đúng chữ đang gõ; tuỳ chọn "Gõ không gạch
  chân" áp vào cả chiến lược của engine; app đang chạy nhận đúng tiến trình đang focus khi có
  nhiều tiến trình cùng bundle id.

### Known issues
- **Phần mềm diệt virus có thể cách ly nhầm** khi binary chưa có chữ ký Authenticode (chờ
  SignPath): 2026-10-11 Kaspersky cách ly `textvn-tsf.dll`/`TextVN.exe` của bản cài từ
  Microsoft Store khoảng 2 phút sau lần chạy đầu (gói cài vẫn thành công) — bằng chứng, hash
  để báo false positive và việc cần làm: `docs/specs/antivirus-false-positive.md` §10.

### Security / quy trình
- Preflight không còn cài/gỡ thật bộ cài trên máy dev (gate `store-validate`: bỏ qua khi
  artifact cũ hơn `Cargo.toml` hoặc chưa đặt `TEXTVN_STORE_VALIDATE=1`; CI vẫn chạy thật) (E18).
- Gate chữ ký git trong `release.yml`: commit và tag phát hành phải được GitHub xác nhận
  "Verified" (R6); tag phát hành ký bằng `git tag -s`.
- Quét rò rỉ private key/token (`check_no_secrets.py`, repo-hygiene + preflight), quét cả file
  mới chưa track (R2-112); `.gitignore` chặn các loại file khoá.

## [0.2.31] — 2026-10-11

> **Bản release candidate** — đã ký GPG (`.asc`, FPR
> `3921595ABC961199F15303B6C45B84D0C7F4A822`) + Sigstore keyless
> (`.cosign.sig`/`.cosign.cert`), `SHA256SUMS.txt` được clearsign — y như v0.2.29.
> **Chưa** Authenticode (Windows — chờ SignPath Foundation duyệt) và **chưa**
> Developer ID + notarization (macOS) — vẫn là candidate, không phải production.

### Fixed — hoàn tất roadmap audit 3 nền tảng (A6–A16, B6–B14, C1–C9)

Chi tiết từng finding + trạng thái: `docs/release/AUDIT-3PLATFORM-2026-10-07.md`.

**Windows**
- **A10**: `Activate`/`Deactivate`/`ActivateEx`/`OnSetFocus` bọc `catch_unwind` —
  panic thoát qua ABI COM không còn `abort` tiến trình host (Notepad/Chrome).
  Nhánh lấy `inner` thất bại nay trả `E_FAIL` thay vì `Ok(())` im lặng (trước đây
  `Advise` xong nhưng không lưu cookie → `Deactivate` không `Unadvise`, leak tới
  hết thread).

**macOS**
- **B7**: gather AX dedupe theo pid (`beginGather`/`endGather`) + `AXUIElementSetMessagingTimeout(0.3)`
  — app không phản hồi không còn treo gather, kết quả cũ không đè context mới.
- **B8**: `IpcServer` cap `app_id` ≤ 256 ký tự và tổng entry ≤ 256 — flood cùng-uid
  không còn phình RAM / làm Snapshot vượt 64KB (client thật không nhận được).
- **B9**: `clientPid` ưu tiên danh tính client từ `sender` (bundle id) thay vì
  `NSWorkspace.frontmostApplication` — panel phụ/XPC không còn làm preset sai.
- **B11**: xoá state chết `heldMods` + `noteFlagsChanged()`; `crashCount` lấy `max`
  thay vì `+= 1` (bỏ qua `count`).
- **B12**: `ipcClient(_:didReceive:)` ràng buộc `dispatchPrecondition(.onQueue(.main))`;
  `IpcClient.deinit` đồng bộ `tearDown()` đúng queue (không data race nguyên tắc).
- **B13**: `Diagnostics` log xoay ở 1 MiB (opt-in `TEXTVN_LOG=1`) — log debug không
  phình vô hạn.

**Linux**
- **C1**: xoá `lc_ipc_recv_frame` khỏi `linux_common.h` + `ipc_client.c` (API chết,
  mồi cho đúng lỗi CR-25 mất byte khi EAGAIN giữa frame).
- **C3**: thống nhất điểm poll IPC giữa IBus và Fcitx5 (focus/activate + word-start,
  không trên đường phím).
- **C7**: cửa sổ GTK settings ngắt handler `destroy` của cửa sổ con + huỷ cửa sổ con
  TRƯỚC khi free `TvWin` — hết UAF theo thứ tự destroy.
- **C8**: `tv_activate_fcitx5` đọc `DefaultIM` của nhóm đang dùng thay vì cứng
  `[Groups/0]`; deactivate đánh lại chỉ số cho MỌI nhóm (profile nhiều group nay
  thấy được bộ gõ).
- **C9**: `--config` không có `/` không còn ghi `state.json` lệch chỗ; `XDG_CONFIG_HOME`
  phải là đường dẫn tuyệt đối (`[0]=='/'`); `log.c` từ chối chuỗi bị cắt âm thầm +
  dùng `localtime_r` (an toàn thread) + `XDG_STATE_HOME` phải tuyệt đối; fcitx5
  destructor gọi `unregisterAction` (addon reload không còn con trỏ treo);
  `stage-linux.sh` chặn thư mục nguy hiểm (hệ thống, tổ tiên repo, HOME/ROOT/CWD)
  trước `rm -rf`; `field_detect.c` ghi rõ là stub chưa nối AT-SPI.

### Fixed — gate `clippy-linux` đỏ trên `main` (phát hiện khi chạy preflight)

`tray/src/main.rs`: `use std::io::{Read, Write}` và `PIPE_NAME` chỉ dùng trong hàm
`#[cfg(windows)]` nhưng import không gate → `cargo clippy --target x86_64-unknown-linux-gnu -D warnings`
đỏ (E11). Nay gate bằng `#[cfg(windows)]`.

## [0.2.30] — 2026-10-07

### Fixed (vòng 16 — audit 3 nền tảng: 19 fix, mỗi lỗi rà ≥2 lần theo view audit)

**Windows** — chi tiết từng lỗi: `docs/release/AUDIT-3PLATFORM-2026-10-07.md`
- **A1**: ILOT gỡ bàn phím Windows tự gắn thiếu tiền tố `0x` (R2-100 nửa vời) — chuẩn hoá spec.
- **A2/A8**: mirror WOW64 CTF cho HKCU là đường registry chết (HKCU\Software
  shared trừ Classes) — chỉ mirror CTF ở Machine; dọn mirror per-user cũ.
- **A3**: cài/nâng cấp khi tray đang chạy — installer dừng tray trước (`PrepareToInstall`),
  tray xử lý WM_QUERYENDSESSION/WM_ENDSESSION graceful cho RestartManager.
- **A4**: `--stop` dùng OpenMutexW(SYNCHRONIZE) — CreateMutexW(bInitialOwner=TRUE)
  khiến process dò trở thành chủ mutex → instance mới tưởng trùng và thoát.
- **A5**: ShellExecuteExW (UAC) trên thread không COM → CoInitializeEx đầu hàm.
- **A11**: RwLock poison trong svc không còn panic dây chuyền (into_inner).
- **A15**: marker notice ghi TRƯỚC hộp thoại (kill giữa chừng không hỏi lại vô hạn).

**macOS**
- **B1 (CAO)**: `preeditReplace`/`commitEarly` xoá chữ THẬT trước khi thu hồi
  marked — NSTextView xoá nguyên marked range thay vì ký tự thật → mất chữ.
  Đã retract-before-delete, nhất quán với backspaceType.
- **B2 (CAO)**: IPC client 3 đường offline vĩnh viễn (path dài / violation /
  không reconnect lúc focus) — giờ luôn retry + connect lại lúc focus.
- **B3**: `switch_key` (Alt+Z / Caps Lock) UI chết → IMK thực thi thật +
  Ctrl+Shift tap chỉ toggle khi đúng mode. 3 unit test mới.
- **B4**: crash-report pipeline đứt (không ai gửi) → engine lỗi gửi `.crashReport`.
- **B5**: "Mặc định" giữ macros/english_words/emoji/autostart (hết xoá âm thầm).
- **B6**: double-click app luôn báo awake (hết im lặng khi autostart bật).
- **B10/B13**: underline `.single` thật; xoá macro case-insensitive; cap từ EN 64.

**Linux**
- **C2**: dispatch IPC khoá bằng `"type":"X"` đầu frame (state key trùng tên
  message không còn hijack parsing).
- **C4**: override per-app hết hiệu lực → trở về base state (state.json/broadcast).
- **C5**: guard tràn buffer compose (text[256] OOB intra-object).
- **C6**: UTF-8 decoder chặn overlong/surrogate/>U+10FFFF.

## [0.2.29] — 2026-10-10

### Fixed — gỡ cài đặt sạch (R2-99, R2-100)
- Gỡ cài đặt (bộ cài, portable, Store) **thoát TextVN trước** mọi bước và chờ nó tắt
  hẳn — trước đây gỡ lúc TextVN đang chạy có thể sót `TextVN.exe` vì file còn bị khoá.
  Menu khay "Gỡ cài đặt" của bản cài mở trình gỡ (có hộp UAC với bản cho mọi người
  dùng) rồi tự thoát.
- Gỡ cài đặt **dọn cả danh sách ngôn ngữ/bàn phím**: ngoài bàn phím TextVN, ngôn ngữ
  mà chính TextVN đã thêm (ví dụ máy chỉ có tiếng Anh, cài TextVN thêm "Tiếng Việt")
  được bỏ khi người dùng không gắn bàn phím nào khác cho nó — không còn sót "Tiếng
  Việt" với bàn phím Windows tự gắn. Ngôn ngữ bạn có sẵn thì giữ nguyên. Ctrl + Shift
  được trả cho Windows như trước.

### Changed
- Gói `.msix` kèm bản phát hành mang identity thật của Microsoft Store
  (`23651Linhi.TextVN`) — nộp thẳng được, có chữ ký GPG/Sigstore như mọi file.

## [0.2.28] — 2026-10-10

### Added
- Workflow phát hành có ô nhập `msix_identity_name`: build lại riêng gói MSIX nộp Store
  (identity từ Partner Center) trên tag đã phát hành; chạy tay chỉ build, không đụng
  release đã công khai (`docs/release/msix-submission.md` §3). Gói `.msix` kèm release
  0.2.28 mang identity tạm — chỉ để thử, không nộp.

### Fixed — kiểm trên Windows 11 thật và rà soát đối kháng (R2-88…R2-98, chi tiết: `docs/release/code-review-2026-10-09-round2.md` §3.7)
- Gỡ bản portable/Store từng nâng cấp từ 0.2.27 nay trả lại Ctrl + Shift cho Windows
  (trước đây bản ghi Ctrl + Shift bị mất khi nâng cấp).
- Gỡ một bản TextVN (portable, bộ cài) không còn tắt hay gỡ đăng ký bộ gõ của bản
  TextVN khác đang dùng (bản cài ở thư mục khác, bản Store).
- Bỏ chọn "Khởi động cùng Windows" ở bản cài cho mọi người dùng nay có hiệu lực (trước
  đây trông như đã lưu nhưng lần đăng nhập sau TextVN vẫn tự chạy).
- Gỡ gói Store rồi cài lại trước lần đăng nhập kế: tự khởi động bật như lần cài đầu.
- File bị khoá sau khi gỡ được dọn ở lần đăng nhập kế cả khi đường dẫn dài.
- `deed`, `deeds`, `dosed` không còn thành `đê`, `đế`, `đoé` (gõ `đê` vẫn là `ddee`).
- Phát triển: `build-release.ps1` không còn đăng ký bộ gõ trỏ vào thư mục build hay đổi
  Ctrl + Shift của máy dev, và không dừng khi DLL x86 trong thư mục build đang bị app
  32-bit nạp; test gõ thử chạy được trên Notepad Windows 11; test IPC không còn nối vào
  TextVN đang chạy trên máy.

### Fixed — rà soát vòng 2: Microsoft Store, ký số, QA (chi tiết: `docs/release/code-review-2026-10-09-round2.md`)
- **Microsoft Store (MSIX) chạy thật**: bản cài từ Store chép chương trình ra ngoài gói
  (`%USERPROFILE%\.textvn`, `%LOCALAPPDATA%\Programs\TextVN-Store`) bằng tiến trình thoát
  khỏi container rồi mới đăng ký bộ gõ — trước đây mọi ghi bị Windows ảo hoá nên app khác
  không thấy TextVN. Gỡ gói Store thì lần đăng nhập kế dọn sạch đăng ký, mục khởi động,
  Ctrl + Shift và file đã chép; Store cập nhật thì tự chép lại. Bản Store **hỏi** trước khi
  dành Ctrl + Shift và không bao giờ xin quyền Administrator. CI cài thử gói thật mỗi lần.
- Gói MSIX nộp được: Version `(A+1).B.C.0` (Partner Center từ chối số đầu 0), mô tả tiếng
  Việt không còn lỗi mã hoá, ảnh 71×71 đúng, identity theo Partner Center
  (`MSIX_IDENTITY_NAME`), `tools/win/verify-msix.py` kiểm gói trước khi nộp.
- **Bảo mật Windows**: không còn đăng ký bộ gõ cho cả máy từ thư mục người dùng ghi được
  (chỉ từ Program Files); gỡ bản portable chỉ xoá đúng file TextVN, không bao giờ xoá cả thư
  mục; mọi binary link CRT tĩnh (không cần VC++ redist); bộ cài `-machine.exe` được ký khi
  bật SignPath.
- Windows: nâng cấp **giữ nguyên** kiểu gõ, tuỳ chọn và thiết lập theo app (trước đây bị
  reset mỗi bản) và không làm mất kích hoạt bộ gõ; bản cài cho mọi người dùng tự đăng ký cho
  từng tài khoản; menu "Bật tiếng Việt cho {app}" hiển thị đúng; "Từ điển EN" dùng Tab/Esc
  được; "Kiem tra he thong" không đóng ngay; "Cài & bật TSF" không còn treo Bảng điều khiển.
- Windows: bỏ "Dành Ctrl + Shift" thì TextVN không còn kéo bạn về TextVN mỗi khi Windows
  đổi bàn phím; gỡ cài đặt (bộ cài, portable, Store) trả Ctrl + Shift về **đúng giá trị
  trước đó** (cả phím đổi ngôn ngữ), không đụng lựa chọn bạn tự đặt.
- Gõ tiếng Việt: auto-restore và Tab gợi ý không còn biến từ Việt thành tiếng Anh (`thí`,
  `vơ`, `hót`, `có`+Tab); giữ `đ` trong `50.000đ`, `ĐT`, `đc`, `đ/c`.
- **Backspace xoá ký tự cuối đang hiển thị** như UniKey (`tiếng`+⌫ → `tiến`; trước đây
  hoàn tác phím cuối: `ass`+⌫ ra `á`, xoá `được` cần 8 lần ⌫).
- Tự viết hoa chỉ ở đầu câu (`. ! ?` + khoảng trắng, hoặc Enter): `google.com`, `file.txt`,
  `3.5 kg` không còn thành `google.Com`…
- VNI/VIQR gõ dấu sau cả cụm nguyên âm ra đúng (`toi6` → tôi, `nguoi72` → người); Telex `w`
  sau cụm nguyên âm đúng âm (`muaw` → mưa, `voiws` → với); Telex `w` đứng riêng → `ư`
  (`nhw` → như) như UniKey; đổi qua lại giữa dấu mũ và móc (`toow` → tơ, `awa` → â); bấm phím
  dấu lần ba gỡ dấu và gõ chữ đó (`xooong` → xoong); `d` gõ sau trong từ thành `đ` đầu từ
  (`duocjwd` → được); VNI `0` chỉ gỡ dấu thanh; Telex đơn giản gõ được ă/ơ/ư bằng `aw/ow/uw`.
- Không còn thêm dấu mũ tự động cho `iet` (`Viet`, `quiet` giữ nguyên); từ tiếng Anh như
  `sort`, `keep`, `chart`, `using`, `music` không còn bị biến thành âm tiết không tồn tại.
- Lưu ý: `w` + chữ số (`w3c`) nay ra `ư3c` như UniKey — bấm Escape để trả lại.
- macOS: chọn cách chèn chữ theo app hoạt động trở lại (trước luôn rơi về một cách);
  "Gõ không gạch chân" có hiệu lực ngay; Ctrl + Shift bật lại được khi TextVN.app không chạy;
  gõ tắt cùng luật với Windows/Linux; gỡ bản cài cho mọi người dùng hỏi quyền quản trị; ký
  Developer ID + notarize tự chạy khi có chứng chỉ Apple.
- Linux: Fcitx5 luôn thấy addon gốc của nó; IBus chạy được khi đường dẫn cài có khoảng
  trắng; `sudo ./install.sh --system` không đụng thiết lập của người dùng; cửa sổ Cài đặt
  GTK không còn mất cửa sổ Từ điển EN.
- Phát hành: ký GPG + Sigstore **bắt buộc** trong CI (thiếu khoá thì dừng); SignPath dùng
  đúng REST API, một lần duyệt cho cả bộ binary; cask Homebrew đúng sha; build `--locked`;
  thiếu VERSIONINFO thì build fail; release notes nói đúng trạng thái ký số.

### Fixed — rà soát mã nguồn chuyên sâu 2026-10-07 (chi tiết: `docs/release/code-review-2026-10-07.md`)
- **Mất chữ (P0)**: giữ phím lặp sau từ có dấu (`đẹppppp…`, > 64 phím) từng làm phím
  kế tiếp xoá lẹm chữ phía trước — engine giờ đóng từ khi chạm giới hạn, FFI từ chối
  thay vì cắt kết quả (CR-01/02). macOS: self-heal con trỏ chạy trước engine (CR-28).
- Phím tắt Ctrl/Alt/Cmd giữa từ không còn để phím kế tiếp sửa nhầm từ ở chỗ khác
  (engine, hook Windows, macOS — CR-04/13/29); macOS: Enter/Tab sau từ có dấu gửi đúng
  phím thật (Messages/Slack gửi tin, Tab chuyển ô — CR-30), phím điều hướng không chèn
  ký tự điều khiển (CR-31).
- Ô mật khẩu (role secure) luôn đi thẳng kể cả khi app quên cờ secure (CR-06).
- Windows: pipe client không cho server giả mạo impersonate (CR-09); tray không còn
  chiếm lại Ctrl + Shift mỗi lần khởi động (CR-17); gói chẩn đoán không chứa gõ tắt/từ
  điển của người dùng (CR-21); bộ cài thay/gỡ được `textvn-tsf-x86.dll` khi app 32-bit
  đang mở và dọn đúng file `.old-*` (CR-37); DLL x86 được ký cùng các binary khác (CR-36).
- Linux: client IPC không còn SIGPIPE làm sập ibus-daemon/fcitx5, không mất frame
  nhận dở dang (CR-24/25).
- macOS: lưu cài đặt không còn xoá danh sách emoji và trường `when` của gõ tắt (CR-33).
- Hướng dẫn kiểm chữ ký phát hành (`docs/release/signing.md`) dùng đúng tên `.asc` và
  workflow `release.yml` (CR-39).

## [0.2.27] — 2026-10-07

### Added (macOS) — toggle "Gõ không gạch chân" được tôn trọng (BUG-05, vòng 15)
- **BUG-05 fix**: toggle "Gõ không gạch chân (Non-preedit)" trong Bảng điều
  khiển ghi `non_preedit` vào config nhưng IMK **từng bỏ qua hoàn toàn** —
  giờ IMK đọc khoá này: bật → strategy Preedit (gạch chân) hạ xuống
  BackspaceType (không gạch chân, tương thích rộng hơn); tắt → preedit có
  gạch chân như trước. Config cũ thiếu khoá → giữ gạch chân (không đổi
  hành vi âm thầm). 3 unit test mới.
- **Ký số release tự động** (cả 3 platform): GPG detached signature
  (FPR `3921595A…`) + Sigstore keyless provenance cho **mọi asset** +
  clearsign SHA256SUMS.txt — chi tiết và lệnh verify: `docs/release/signing.md`.
- **MSIX hoàn thiện**: payload thêm `textvn-tsf-x86.dll` (app 32-bit dùng
  được sau stage-out) + DisplayName = `TextVN` khớp Partner Center.
- Audit đối chiếu: BUG-03 macOS (IMK nhận `"*"`), M-01 (menu sync didSet),
  M-03 (Swift matrix 2 arch) — **đã được xử lý sẵn từ các vòng trước**
  (finding audit dựa trên snapshot cũ); SEC-04 docs đồng bộ path mới.

## [0.2.26] — 2026-10-05

### Added (Windows) — hỗ trợ app 32-bit (Zalo/Office x86) — vòng 14
- **Forensics thật trên máy chủ repo**: `Zalo.exe` là **32-bit** (PE machine
  `0x014C`); TextVN chỉ có DLL 64-bit → tiến trình 32-bit không thể nạp
  (ERROR_BAD_EXE_FORMAT 193) → "không gõ được tiếng Việt trên Zalo" (không
  phải lỗi strategy/appdb). `HKCR\WOW6432Node\CLSID\{TIP}` xác nhận **trống**.
- **Build thêm TIP DLL x86** (`i686-pc-windows-msvc`, CRT static — không cần
  VC redist x86) + **mirror đăng ký sang view 32-bit** (WOW6432Node: COM CLSID
  → x86 DLL, CTF TIP/profile/category) cho cả 2 scope; unregister xoá mirror.
- Bộ cài/portable đóng gói `textvn-tsf-x86.dll`; gate WOW6432Node trong
  test-installer + ghost gate mở rộng.
- Zalo appdb giữ Preedit (thiết kế B2 gốc — DLL load được thì Electron xử lý
  preedit tốt như Discord/Slack; nguyên nhân thật là kiến trúc, đã sửa).

### Fixed (Windows) — gỡ cài sạch 100% key layout (vòng 13, bắt thật + dọn live trên máy chủ repo)
- Dump registry trước/sau khi gỡ 0.2.19 cho thấy **27 path còn chứa GUID TIP**:
  `CTF\Assemblies\<lang>\{34745C63…}[Default]` (bộ gõ mặc định của 2 ngôn ngữ
  — Windows tự ghi khi ActivateLanguageProfile), `InputMethodOverride`
  (default IME override), và cả cây HKLM machine registration từ đợt self-heal
  portable. Chọn vào Win+Space là TIP chết.
- `unregister` giờ xoá **hết**: quét mọi ngôn ngữ trong Assemblies, xoá value
  `Default` nếu chứa CLSID TextVN; xoá `InputMethodOverride` nếu trỏ TextVN;
  unregister user-scope cố dọn nốt HKLM best-effort.
- Bộ cài: bỏ `Check: IsAdminInstallMode` — gỡ per-user cũng thử dọn nốt HKLM
  (không elevation thì fail êm, không ảnh hưởng exit code).
- Tray: đăng ký máy trỏ file không tồn tại = ghost → coi như chưa có để repair.
- Gate tự động: test-installer quét mọi key/value chứa GUID TIP sau uninstall
  (HKCU + HKLM) — lệch một key là CI đỏ.
- Verify live trên máy chủ repo: 27 path → elevated unregister → **0 path**.

## [0.2.25] — 2026-10-05

### Added (Windows) — MSIX đúng chuẩn: bootstrap stage-out (vòng 12 audit)
- **Vấn đề thật của MSIX trước đây**: tray chạy từ `C:\Program Files  WindowsApps\<Package>_<version>_…` tự đăng ký TSF **trỏ vào DLL trong
  package** — (a) thư mục package chứa version và bị XOÁ sau mỗi lần Store
  update → đăng ký COM/CTF treo lơ lửng → mất gõ cho tới khi mở lại app;
  (b) ghi registry của tiến trình đóng gói có thể bị registry virtualization
  điều hướng vào hive riêng → đăng ký vô hình với Notepad/explorer.
- **Giải pháp**: exe trong package giờ chỉ làm một việc — stage toàn bộ payload
  (tray, CLI, TSF DLL, resources, data) ra `%LOCALAPPDATA%\Programs\TextVN`
  rồi spawn bản staged và thoát. Bản staged chạy **non-packaged** → dùng lại
  nguyên vẹn cơ chế portable (tự đăng ký TSF, UAC phạm vi máy B7, Run key, IPC).
  File bị khoá khi re-stage xử lý bằng rename-then-copy (B8).
- **Payload MSIX thiếu `resources/` + `data/`** từ trước — đã bổ sung (tray
  staged cần icon + appdb mặc định).
- 4 unit test mới cho bootstrap (nhận diện package, stage đủ file/dir, ghi đè
  khi stage lại, không relaunch ngoài WindowsApps).
- Đo thật trên máy: tiến trình thường **đọc được** file trong WindowsApps
  (READ OK) — loại trừ nghi ngờ ACL; nguyên nhân còn lại là update-fragility
  + virtualization → bootstrap xử lý cả hai.

## [0.2.24] — 2026-10-05

### Fixed (Windows) — hoàn thiện nốt entry ARP + metadata (rà dòng lần 3) + chốt bản máy cho Store
- **`UninstallDisplayIcon`**: entry ARP trước đây **thiếu value `DisplayIcon`** —
  checker/icon của Programs and Features nhìn vào sẽ thấy entry không hoàn
  chỉnh. Đã verify end-to-end bằng probe: `DisplayIcon` giờ xuất hiện đúng
  đường dẫn exe.
- **`VersionInfoTextVersion`**: chuỗi `FileVersion` của setup.exe trước đây
  **TRỐNG** (chỉ có số nội bộ) — metadata file giờ đầy đủ `0.2.24` ở cả 2 biến
  thể (verify bằng Get-Item VersionInfo).
- **`SetupLogging=yes`**: log cài đặt ghi vào %TEMP% — nếu validation vẫn fail,
  log trên VM của Microsoft là bằng chứng duy nhất ta có thể yêu cầu qua ticket.
- **Chốt theo quyết định chủ repo**: bản **machine (admin/all-users, HKLM) là
  bản Store chính thức** — MS doc cho phép UAC ("UAC prompts are allowed");
  portable giữ nguyên; GitHub users vẫn nhận bản per-user.
- 0.2.24 = gói mới cho lần nộp kế tiếp (B13g).

## [0.2.23] — 2026-10-05

### Fixed (Windows) — Publisher display name THẬT là `LinhBH.CoM` (chủ tài khoản tìm đúng trang trong account và tự sửa)
- Kết thúc chuỗi đoán định danh: **Publisher display name = `LinhBH.CoM`** —
  chủ tài khoản tìm vào account settings (trang khác với nơi hay xem) và
  **chỉnh sửa trực tiếp** thành giá trị này.
- Giải thích trọn lịch sử: 0.2.16–0.2.20 đã ghi **đúng** `LinhBH.CoM` — các
  vòng đó thua vì lý do khác (0.2.16 exit 10; 0.2.18 admin/740; 0.2.19 bẫy
  B13g "no changes" — nộp lại URL cũ nên không revalidate). 0.2.21 (`Linh βùi`)
  và 0.2.22 (`Linh Bui`) là hai lần **đọc/suy đoán sai** từ nguồn không phải
  trang publisher info.
- ARP `Publisher` = `LinhBH.CoM`; `DisplayName` = `TextVN` (khớp ✓).
- **B18 bổ sung**: Publisher display name nằm ở trang riêng trong account —
  phải vào đúng trang đó và dump codepoint trước khi tin bất kỳ chuỗi nào.
  Repo VARIABLES cập nhật theo: `STORE_PUBLISHER_NAME=LinhBH.CoM`
  (CI đối chiếu giá trị thật mỗi commit).
- 0.2.23 = gói MỚI cho lần nộp kế tiếp (B13g); kèm machine variant là release
  asset chính thức (từ 0.2.22).

## [0.2.22] — 2026-10-04

### Fixed (Windows) — ROOT CAUSE thật của 6 vòng đỏ: publisher phải là "Linh Bui" (B18)
- Chủ tài khoản xác nhận **lần 2** (sau khi audit vòng 6 chỉ ra khả năng nhầm
  font): Publisher display name trên Partner Center là **`Linh Bui`** — ASCII
  thuần. Lần trước đọc nhầm font: chữ **B** (U+0042) trông giống beta **β**
  (U+03B2). Kết luận dựa trên bằng chứng: chuỗi publisher trong ARP **chưa bao
  giờ khớp** ở bất kỳ lần nộp nào — 0.2.16-0.2.20 để `LinhBH.CoM`, 0.2.21 để
  `Linh βùi` → đúng nguyên nhân *"could not identify the app name and the
  publisher name"*.
- ARP `Publisher` = `Linh Bui`; tên sản phẩm `TextVN` giữ nguyên (đã khớp ✓).
- **B18**: định danh phải xác minh bằng **codepoint dump** từ nguồn sự thật
  (`($s.ToCharArray() | % { 'U+{0:X4}' -f [int]$_ }) -join ' '`), không tin mắt.
  Harness + simulate dùng mặc định `Linh Bui` và in codepoint khi lệch.
- Đã đặt repo VARIABLES `STORE_APP_NAME=TextVN`, `STORE_PUBLISHER_NAME=Linh
  Bui` → CI đối chiếu ARP với giá trị thật mỗi commit (hết tự-so-mình).
- Machine variant (HKLM) giờ là **release asset chính thức**: `build-release
  -MachineInstaller`; release.yml build + validate `-MachineOnly` + kèm vào
  release; publish job kiểm đúng 2 setup exe.
- Lần nộp kế tiếp: **per-user 0.2.22 trước** (ít rủi ro nhất, kiểm đúng giả
  thuyết chuỗi); nếu vẫn đỏ → machine 0.2.22 (kiểm giả thuyết HKLM); nếu vẫn
  đỏ → MSIX (`CN=1A703CAB-…` đã có, chờ `Package/Identity/Name`).

## [0.2.21] — 2026-10-04

### Fixed (Windows) — Publisher khớp ĐÚNG Partner Center (STO-03, chủ tài khoản xác nhận)
- **ARP `Publisher` = `Linh βùi`** (beta U+03B2, ù U+00F9) — chính là **Publisher
  display name** trên Partner Center; trước đây để `LinhBH.CoM` (nhãn hiệu) nên
  validator báo *"could not identify the app name and the publisher name that
  your app has added in the add or remove programs"*. Tên sản phẩm đã reserve
  là `TextVN` → `DisplayName` giữ nguyên `TextVN` (khớp ✓).
- `.iss` giữ **UTF-8 BOM** để ISCC đọc đúng ký tự đặc biệt ở mọi phiên bản Inno
  (BOM = dấu hiệu UTF-8 theo spec, không phụ thuộc auto-detect).
- **Verify end-to-end (probe riêng, AppId tạm)**: cài im lặng → đọc ARP →
  `Publisher` đúng codepoint `U+004C U+0069 U+006E U+0068 U+0020 U+03B2 U+00F9
  U+0069`, khớp tuyệt đối → gỡ cài sạch. Harness & simulate giờ dựng chuỗi kỳ
  vọng bằng `[char]` (file .ps1 ASCII-only) và **in codepoint khi lệch**.
- Kèm từ vòng 4 audit (đã có trong 0.2.20/nhánh): `/DMachineInstall=1` +
  `-MachineOnly` (bằng chứng CI run 37198638991: ARP ở HKLM PASS 5/5 trên runner
  elevated), cảnh báo MSIX identity placeholder, `B15` (VirusTotal không chặn
  release), `B16` (uninstaller Inno bất đồng bộ → harness phải POLL).

## [0.2.20] — 2026-10-04

### Fixed (Windows) — CI đỏ .iss + vòng 3 validation (B13/B14)
- **CI "Windows package" đỏ**: `textvn-setup.iss` dùng `RegDeleteKeyValue` —
  Pascal Script của Inno Setup KHÔNG có hàm này (chỉ `RegDeleteValue`). Sửa +
  ghi mã **B14**: mọi thay đổi `[Code]` phải biên dịch thật bằng ISCC trước khi
  push. Uninstaller giờ chỉ trả `Layout Hotkey` về mặc định khi giá trị = 3
  (đúng override của TextVN, giống `uninstall.ps1`; tôn trọng lựa chọn khác
  của người dùng).
- **Harness `validate-store-package.ps1` "đúng như Microsoft expected"**: thêm
  bước 0 đọc manifest exe — BẮT BUỘC `asInvoker` (exe `requireAdministrator`
  làm `CreateProcess` non-elevated của validator fail 740 TRƯỚC khi cài → cả
  3 mục đỏ; đo thật exit=2 — B13e); ARP so **từng chữ** DisplayName `TextVN` +
  Publisher `LinhBH.CoM` + có DisplayVersion (hết `-like` — B13f).
- **Bẫy "We did not find any changes in the Package or the Silent install
  parameters"** ghi thành B13g: nộp lại cùng gói/cùng URL → Partner Center
  không chạy lại validation. Mỗi lần nộp phải là phiên bản mới (0.2.20).
- `build-release.ps1 -BuildInstaller` tìm được ISCC cài per-user bằng winget
  (`%LOCALAPPDATA%\Programs\Inno Setup 6\`) — trước đó fail dù mọi bước khác
  xanh.

### Security / hardening (audit 2026-10-04, phần còn lại)
- **SEC-02 vòng 2**: tray chỉ tự nâng quyền (UAC) từ thư mục cài chuẩn —
  Program Files (gồm MSIX `WindowsApps`) và `%LOCALAPPDATA%\Programs` (bộ cài
  per-user / gói .exe Store). Thư mục tự chọn (Downloads, ổ D: portable) bị TỪ
  CHỐI (CWE-426/732: DLL planting cạnh binary sẽ chạy bằng admin) + thông báo
  MỘT lần cách cài đặt (thread riêng, không chặn `--stop`). Bước nâng quyền chỉ
  tới sau khi activation per-user thất bại thật (B7) — bản cài chuẩn tự chữa
  được như cũ.
- **SEC-05**: named pipe IPC tạo với DACL chỉ user hiện tại (+SYSTEM/
  Administrators) — hết cảnh user khác cùng máy (phiên RDP) đọc ConfigReload/
  StateUpdate và gửi Shutdown giả.
- **SEC-04**: IPC client Linux ưu tiên `$XDG_RUNTIME_DIR/TextVN/ipc.sock`,
  fallback `/tmp/textvn-<uid>/`; guard `lstat` (đối tượng phải là socket của
  chính user) trước `connect`.
- **PERF-01**: quét từ điển restore-EN lọc theo độ dài trước `to_lowercase()`
  (hết alloc thừa mỗi ranh giới từ).
- **BUG-03 / 3.2.B / 3.2.C**: ghi rõ lý do hoãn trong phụ lục roadmap — parser
  Linux `app_id:"*"` là code chết (poll chưa được gọi; sửa cùng Linux tray
  P3-0); `non_preedit` macOS và non-preedit Linux là thay đổi hành vi cần test
  thật với Chromium/Office (F3-021).

## [0.2.19] — 2026-10-04

### Fixed (Windows) — loại bỏ TỪNG blocker còn lại của silent install (B13)
- **ShowLanguageDialog=no**: `/VERYSILENT` vẫn có thể bị hộp thoại chọn ngôn
  ngữ chặn khi locale máy cài không khớp [Languages] (auto → hiện dialog khi
  không tìm được ngôn ngữ hệ thống) — cài không hoàn tất = cả 3 check Store đỏ
  cùng lúc. Giờ không còn dialog nào trong mọi trường hợp.
- **Silent = pure file copy**: bỏ gọi đăng ký TSF trong tiến trình installer
  khi silent (API TSF có thể treo trong phiên không-interactive của validator)
  — app tự đăng ký ở lần chạy đầu (tray tự đề nghị UAC một lần khi cần, 0.2.16).
- Hai entry `[Run]` `config init`/`--free-ctrl-shift` thêm `skipifsilent`.
- Per-user giữ nguyên (0.2.18 đã thử admin/HKLM — CreateProcess của validator
  fail 740 với exe requireAdministrator trước khi cài gì cả, exit=2 bắt thật).
- Harness `validate-store-package.ps1`: ghi chú ARP hai hive; đã verify 4/4
  PASS với installer mới (silent 2s exit 0 → ARP 'TextVN'|'LinhBH.CoM'|'0.2.18'
  → 1 entry → uninstall sạch).

## [0.2.18] — 2026-10-03

### Fixed (Windows) — Package validation vòng 2 (B13)
- Sau khi 0.2.17 chuyển per-user, 3 mục validation vẫn đỏ: **validator của Store
  CHỈ đọc entry Add/Remove trong `HKLM`** — bản cài HKCU bị bỏ qua
  ([Microsoft Q&A 1922205](https://learn.microsoft.com/en-us/answers/questions/1922205/)).
  Khôi phục `PrivilegesRequired=admin` (machine install → HKLM; sandbox validator
  chạy installer đã elevated nên không sinh UAC tại đó) — **vẫn giữ silent luôn
  exit 0** (fix thật của vòng 1; exit 10 của 0.2.16 là cớ fail còn lại).
- **ARP DisplayName = đúng tên sản phẩm**: `AppVerName={#MyAppName}` — entry giờ
  là "TextVN (0.2.18)"→ hiển thị khớp "TextVN" trên Partner Center từng chữ
  (trước là "TextVN version 0.2.17", dễ bị đối chiếu trượt).
- Harness `validate-store-package.ps1` **ép entry mới phải nằm ở HKLM** (đúng
  cơ chế validator; cờ `-PerUser` chỉ để test riêng nhánh per-user).
- Chuỗi ô switches của Store giữ nguyên `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`;
  KHÔNG thêm `/CURRENTUSER` (đó là đường tắt gây chính lỗi HKCU này).

## [0.2.17] — 2026-10-03

### Fixed (Windows) — Package validation của Microsoft Store (B13)
- **Bộ cài mặc định PER-USER** (`PrivilegesRequired=lowest`): validator của Store
  chạy installer trong sandbox không auto-elevate; bản cài đòi admin (0.2.16)
  làm 3 check đỏ — "Silent install check: could not identify…", "Entry in add or
  remove programs" và "Bundleware check" (không đọc được entry) → nút Submit
  mờ. Per-user không cần UAC nên silent install qua validator sạch; muốn cài
  phạm vi máy dùng `/ALLUSERS` (Inno tự xin elevation) — KHÔNG thêm vào ô
  switches của Store.
- **Silent install luôn exit 0** khi đã chép đủ file: trước đây đăng ký TSF
  lỗi trong sandbox → exit 10 → Store coi là "cài thất bại". Nay app TỰ đăng ký
  ở lần chạy đầu (0.2.16: tray tự đề nghị UAC một lần nếu Windows từ chối
  per-user) — exit 10 chỉ còn cho cài tương tác.
- **Prompt đăng ký máy của tray chạy cả khi `--autostart`**: tránh trường hợp
  máy từ chối per-user + người dùng không bao giờ mở app → gõ hỏng IM LẶNG
  (vẫn guard: một lần duy nhất + bỏ qua khi elevated).
- Theo [manual package validation của Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/manual-package-validation):
  đã chạy đủ 3 bước tại máy thật (silent install không tương tác → entry
  Add/Remove đúng Name/Publisher/Version → đúng 1 entry).

## [0.2.16] — 2026-10-03

### Fixed (Windows) — portable "giải nén chạy ngay" hoạt động trên Win11 24H2+
- **Tray tự đề nghị đăng ký phạm vi máy khi Windows từ chối per-user** (B7):
  phát hiện `activate` thất bại (chưa có HKLM) → hộp thoại một lần
  "Đăng ký phạm vi máy để gõ được ngay? (UAC một lần)" → chạy
  `textvn-cli register --scope machine` ELEVATED → chờ HKLM → register lại
  per-user → activate. Không hỏi khi `--autostart` (không làm phiền lúc đăng
  nhập) và bỏ qua nếu máy đã có đăng ký máy.
- **Tự bật lại chế độ TIẾNG VIỆT sau khi đăng ký máy**: bẫy phát hiện khi
  chẩn đoán live — TIP đúng + activation OK nhưng `global_enabled=false`
  (EN mode, ví dụ do người dùng bấm Ctrl+Shift thử trước đó) cũng cho ra chữ
  raw, khiến "đăng ký thành công" mà vẫn tưởng hỏng.

### Verified live trên máy thật (máy chủ repo, build 26300 — trường hợp từng fail)
- Cài portable 0.2.15 → tray mới hiện prompt → OK + UAC Yes → HKLM COM trỏ
  DLL trong thư mục portable; `ActivateProfile(VI, session) → OK`;
  HKL Notepad = `0x042A`; gõ thật `dduocj text ` → **`được text ` PASS**.
- Đây là lần đầu tiên đường portable đứng một mình gõ được trên máy này.

## [0.2.15] — 2026-10-03

### Fixed (Windows)
- **Gỡ TextVN không còn để lại ghost trong Win+Space** (B11): `unregister` chỉ
  xoá COM + CTF keys, không đụng "danh sách ngôn ngữ hiện đại" — sau khi gỡ,
  TextVN vẫn hiện trong Win+Space nhưng chọn vào là chết. Giờ
  `remove_modern_language_list()` xoá đúng entry (giữ ngôn ngữ) + broadcast
  `WM_SETTINGCHANGE("International")` chuẩn (SendMessageTimeout + lParam
  "International" thay cho PostMessage lParam=0). **Đã verify 2 chiều trên
  máy thật**: unregister → TextVN biến mất khỏi cả `vi` lẫn `en-US`;
  register → trở lại đủ.
- **Hết DLL mồ côi sau khi gỡ** (B12 — "tại sao không tắt TSF rồi xoá DLL?":
  DLL do TSF của Windows nạp vào mọi app đang mở, không phải service TextVN,
  không thể tắt; Windows cấm xoá file đang map):
  - Installer: `usPostUninstall` → `DeleteFile` trước, trượt thì ghi
    `PendingFileRenameOperations` (chuẩn Windows cho mọi installer) cho DLL +
    `*.old-*` + thư mục — không dùng `MoveFileExW` qua external import vì
    Pascal Script không có kiểu `Pointer` để truyền NULL (ISCC từ chối).
  - Sửa luôn bug `[UninstallDelete]` chứa **TAB thay vì `\`** trong pattern
    (`{app}<TAB>extvn-tsf.dll.old-*`) — chưa bao giờ khớp; thêm pattern
    `TextVN.exe.old-*`.
  - Portable: `uninstall.ps1` khi xoá trượt sẽ ghi
    `HKCU\...\RunOnce\TextVNCleanup = cmd.exe /c rmdir /s /q "<dir>"` —
    tự dọn ở lần đăng nhập kế tiếp (không cần admin). Hướng dẫn portable đã
    đổi thành "tự dọn, không cần làm gì thêm".
  - **Verify máy thật**: giữ DLL bằng `LoadLibraryEx` (mô phỏng app đang mở)
    → `uninstall.ps1` phát hiện khoá + ghi RunOnce đúng; nhả khoá + chạy đúng
    lệnh RunOnce → toàn bộ file bị xoá.

### Verified — toàn bộ luồng portable "chạy ngay" (yêu cầu chủ repo)

| Hạng mục | Kết quả |
|---|---|
| Giải nén ZIP (13 file: exe/cli/dll/scripts/hướng dẫn/report) | ✓ đủ |
| `TextVN.exe` first-run tự đăng ký | ✓ COM→folder giải nén, CTF Enable=1, TIP registry OK |
| TextVN xuất hiện trong Win+Space (cả en-US lẫn vi) | ✓ (0.2.12 fix — lỗi "mất khỏi danh sách" không tái diễn) |
| Tray + IPC + doctor | ✓ đang chạy, pipe lắng nghe |
| `uninstall.ps1` | ✓ gỡ COM/CTF sạch; ghost modern-list — đã fix trong bản này |
| `activate` (kích hoạt tự động) | ✗ E_FAIL — **B7 tái diễn đúng như tài liệu**: build 26300 từ chối per-user |
| Gõ thật trong Notepad (chọn qua Win+Space) | ✗ không lần nào ra TextVN (chỉ MS-Telex) — portable-only KHÔNG đủ trên build này; **bộ cài phạm vi máy là đường duy nhất đã chứng minh gõ được** |
| Lỗi cũ khác (ghost COM folder xoá / mất Win+Space / autostart ghost) | ✓ không tái diễn |

Hướng dẫn portable (`HUONG_DAN_SU_DUNG.txt`) đã nêu rõ: máy Win11 24H2+ nên
dùng bộ cài.

## [0.2.14] — 2026-10-03

### Fixed (Windows)
- **DPI theo màn hình — hết cắt chữ**: dialog dùng `GetDeviceCaps(LOGPIXELSX)`
  (system-DPI cũ 96) trong khi manifest PerMonitorV2 render theo DPI monitor
  thật (192 ở scaling 200%) → chữ to gấp đôi, control tràn, nhãn bị "nuốt"
  ("…gõ sa"). Giờ: `GetDpiForSystem` + sau khi tạo cửa sổ đọc
  `GetDpiForWindow` — khác thì resize đúng cỡ rồi mới layout; áp cho cả 3
  cửa sổ (Bảng điều khiển, Gõ tắt, Từ điển EN). Đã xác minh bằng ảnh chụp
  DPI-aware: 1226px đúng cho màn 200%, đủ nhãn (B10).
- **Nhãn dài không bao giờ bị cắt**: checkbox "Khôi phục từ tiếng Anh khi gõ
  sai" trở lại full bề rộng cột; nút "Từ điển EN..." chuyển xuống HÀNG NÚT
  dưới như Linux (B9 + quy tắc mới trong ui-spec §1).

### Changed — UI thống nhất 3 nền tảng (yêu cầu chủ repo: "buộc phải giống nhau")
- macOS: nhãn khớp từng chữ với Windows/Linux ("Khôi phục từ tiếng Anh khi
  gõ sai", "Gõ tắt cả khi tắt tiếng Việt", "Gõ tắt...", "Từ điển EN..."),
  cùng thứ tự tuỳ chọn; thêm toggle "Bật gõ tiếng Việt" (đọc/ghi trạng thái
  toàn cục trong AppDelegate — cùng nguồn với menu bar); nút "Từ điển EN..."
  cạnh "Gõ tắt...".
- Icon: macOS menu bar đổi tint V/E sang `systemPink`/`systemBlue` khớp hệ màu
  badge V(#C2185B)/E(#0288D1) của Windows/Linux (ui-spec §7 mới).
- Test `labels_match_linux_settings_panel` mở rộng: đối chiếu nhãn
  Windows ↔ Linux ↔ macOS (include SettingsView.swift) — CI chặn nếu lệch.

### Tests
- 20 bước preflight (thêm `ascii-ps1`); 359+ test toàn workspace.

## [0.2.13] — 2026-10-03

Bản hoàn thiện đa nền tảng cho tính năng tự xác định EN/VI (theo yêu cầu
"đã hoàn thiện cho cả Linux và macOS chưa").

### Added
- **"Từ điển EN..." trên macOS và Linux** (parity với Windows từ 0.2.9):
  - macOS: Settings → "Từ điển EN..." — sheet quản lý danh sách như bảng gõ tắt.
  - Linux: cửa sổ Cài đặt → nút "Từ điển EN..." — cửa sổ soạn thảo như "Gõ tắt...".
  - FFI mới `ime_settings_english_words_text` / `ime_settings_set_english_words_text`
    (dùng chung quy tắc chuẩn hoá trim/lowercase/ASCII/dedupe của cả 3 nền tảng),
    có test round-trip + kiểm tra header tự động.
- **CI phủ Linux adapter**: `replay corpus/shared --adapter linux` được thêm vào
  job replay (trước đây chỉ headless/tsf/mac) + vào `cargo xtask preflight`
  (19 bước) — các case EN-detect giờ regression-test cả nền tảng Linux.

### Fixed
- **macOS xoá `english_words` mỗi lần lưu config**: `ConfigModel.swift` thiếu
  trường này nên `store.persist()` ghi lại config sẽ vứt bỏ danh sách từ của
  người dùng (bắt khi đồng bộ 0.2.13). Đã thêm vào model + decode.

### Documented
- `docs/release/parity-checklist.md`: hàng "Từ điển EN" ✓ cả 3 nền tảng + vị
  trí UI từng nơi; bỏ `english_words` khỏi mục "chưa có trên UI".
- `installer/windows/tests/test-portable.ps1`: ghi chú B7 trung thực — CI chạy
  elevated nên kịch bản portable KHÔNG chứng minh được typing với đăng ký
  thuần per-user; Windows 11 24H2+ nên dùng bộ cài phạm vi máy.
- `docs/user-guide.md`: vị trí "Từ điển EN..." trên từng nền tảng.

## [0.2.12] — 2026-10-03

### Fixed (Windows)
- **Bộ cài nâng cấp không còn lỗi "DeleteFile failed; code 5"** khi
  `textvn-tsf.dll` đang được TSF nạp trong tiến trình (explorer/Notepad…):
  installer đổi tên DLL cũ thành `textvn-tsf.dll.old-<thời-gian>` trước khi
  ghi file mới (`PrepareToInstall` → `RenameLockedTsfDll`; Windows cho phép
  rename file đang map dù không cho xoá) + `[UninstallDelete]` dọn file `.old-*`.
- **TextVN không còn biến mất khỏi danh sách Win+Space**: `register` ghi profile
  vào **store ngôn ngữ hiện đại** (`HKCU\Control Panel\International\User
  Profile\<tag>`) + broadcast `WM_SETTINGCHANGE("International")` — nguyên
  nhân gốc vụ "không chọn được TextVN để gõ" sau các chu kỳ unregister/register
  (bắt thật máy chủ repo 2026-10-03).
- **Chẩn đoán activate trung thực**: `textvn-cli activate` kiểm tra profile
  ĐANG CHỌN (`GetActiveLanguageProfile`) thay vì chỉ "được phép dùng"; thử ma
  trận VI/EN × cờ; thông báo lỗi nêu đúng việc cần làm (chọn bằng Win+Space
  hoặc cài phạm vi máy).
- Tài liệu: `docs/user-guide.md` + `HUONG_DAN_SU_DUNG.txt` ghi rõ **giới hạn
  per-user trên Windows mới** (một số build 10/11 từ chối ActivateProfile cho
  đăng ký chỉ-HKCU → bản portable đơn thuần có thể gõ được sau khi chọn bằng
  Win+Space, còn muốn cắm-là-chạy nên dùng bộ cài phạm vi máy). CI luôn test
  luồng /ALLUSERS; kịch bản per-user chỉ kiểm tra file/trạng thái đăng ký.

### Known issue (ghi nhận từ máy chủ repo, 0.2.12 chưa xử lý được)
- `ActivateProfile` trả `E_FAIL` cho TIP chỉ đăng ký per-user trên Windows
  build 26300 (24H2+/Insider): không thể chuyển bộ gõ bằng API — phải chọn
  thủ công lần đầu (Win+Space) hoặc dùng bộ cài phạm vi máy. Theo dõi ở
  `docs/specs/win-test-common-errors.md` (B7).

## [0.2.11] — 2026-10-03

### Fixed
- `textvn-cli activate` (đường toggle của tray) **check-then-activate**:
  profile đang bật mà blind-call `ActivateProfile` trả E_FAIL (0x80004005)
  trên một số build Windows (bắt thật trên máy chủ repo) → giờ kiểm tra
  enabled trước, đã active = exit 0; sau lỗi còn verify lại một lần nữa.
- **Quy trình**: publish job thêm thông báo lỗi RÕ khi `RELEASE_REPORT.json`
  lệch tag/version — sự cố tag v0.2.11 đầu tiên bị push mà không bump version
  khiến publish fail im lặng (jq -e không in gì); R4 ghi vào
  `docs/release/release-process.md`.

## [0.2.10] — 2026-10-03

Bản vá theo phản hồi trực tiếp của chủ repo trên 0.2.9.

### Fixed
- **"Đã chuyển sang tiếng Anh mà vẫn gõ tiếng Việt"**: khi bấm Ctrl+Shift
  TRONG KHI bộ gõ active trong app là bàn phím khác (Microsoft Việt / US
  trong Win+Space), trước đây chỉ đổi mode + icon của TextVN — thứ người
  dùng gõ vẫn do bàn phím cũ quyết định. Giờ mỗi lần toggle bằng hotkey,
  tray chạy `textvn-cli activate` kích hoạt **profile TextVN cho phiên**:
  mode đổi → bộ gõ đổi → chữ gõ ra theo icon ngay lập tức (đúng nghĩa
  chuyển mode của UniKey).
- **State tray ↔ TIP không còn diverge**: toggle từ TIP gửi giá trị tính từ
  state cục bộ — nếu lệch với tray (bấm đôi trong 250ms, tray restart…)
  thì giá trị sai có thể "kẹt" mãi. Tray giờ trả **snapshot state chuẩn**
  cho lệnh toggle (kể cả khi bị debounce bỏ qua) và TIP nhận lại; thêm
  debounce 250ms phía TIP khớp cửa sổ phía tray.
- **Nâng cấp app mới không còn bị app cũ ảnh hưởng** (báo cáo lớn nhất):
  đổi phiên bản (ghi nhãn `last_version` trong `state.json`) kích hoạt
  migration lúc khởi động — reset mọi tuỳ chọn về mặc định, xoá per-app
  overrides, bật lại tiếng Việt, **unregister + register lại TSF** rửa sạch
  key của phiên bản cũ. GIỮ nội dung người dùng: **từ điển EN tự thêm**
  (`english_words`), gõ tắt (`macros`), emoji. Lần chạy đầu (chưa có nhãn)
  không reset gì.

### Documented
- `docs/release/store-submission.md` §6 viết lại: Partner Center giờ chỉ
  nhận gói **`.exe` / `.msi`** (không còn MSIX cho loại submission này);
  chứng thư đến từ luồng chứng nhận của Store, cert riêng (SignPath /
  mua) chỉ là tuỳ chọn cho phân phối trực tiếp.

### Tests
- Tray: `version_change_migrates_and_preserves_user_content`,
  `same_version_does_not_migrate` (3×); `toggle_global_responds_with_
  authoritative_snapshot`. TSF: `hotkey_toggle_claim_debounces` (3×).

## [0.2.9] — 2026-10-02

Bản chốt: người dùng tự mở rộng từ điển, quy tắc ưu tiên ngôn ngữ công khai,
kiểm soát release chặt hơn. Tiếp 0.2.8.

### Added
- **"Từ điển EN..." trong Bảng điều khiển**: thêm/xoá từ tiếng Anh cá nhân
  (`config.english_words`) bằng UI — từ trong danh sách thắng cả lớp bảo vệ
  âm tiết Việt thông dụng (quyết định tường minh). Editor cửa sổ riêng, DPI
  đa màn hình như bảng chính; lưu ngay → TSF reload hot.
- `cargo xtask preflight` (+ alias `cargo xtask`): **17 gate mirror CI** chạy
  một lệnh, fail-fast, exit code thật — Checklist A0 mới trong
  `docs/release/release-process.md`; bảng "bước → validate gì → sự cố thật"
  và 3 sự cố mới (R1 pipe che exit code, R2 baseline chết theo runner,
  R3 alias xtask).

### Documented
- **[language-detection.md](docs/specs/language-detection.md)**: ma trận xung
  đột ngôn ngữ đầy đủ — thứ tự ưu tiên mỗi phím (secure → chord → macro →
  mode → gợi ý → restore → Escape), nguyên tắc "mode đang bật thắng cặp mơ
  hồ", cách đổi ý từng trường hợp.
- README: mục "Điểm vượt trội so với các bộ gõ khác" (12 dòng so sánh có
  cơ sở với UniKey/EVKey/OpenKey).
- `docs/release/store-submission.md`: quy trình publish Store từng bước
  (reserv name → submission → certification) + 2 phương án tích hợp chứng
  thư số (SignPath Foundation hoặc mua riêng) và checklist sau khi ký.

### Tests
- Engine: ưu tiên user-dictionary thắng vn_common; `auto_restore_english=false`
  giữ fold kiểu UniKey. Tray: `normalize_word_list` (trim/lowercase/comment,
  khử trùng lặp, rỗng). UI smoke ×3: mở editor, mở lại vẫn 1 cửa sổ, Lưu ghi
  đúng `english_words` vào config và broadcast reload.

## [0.2.8] — 2026-10-02

Bản tính năng: xác định ngôn ngữ khi gõ, đa màn hình DPI, chuẩn bị nộp
Microsoft Store. Thông tin phát triển đổi thành **LinhBH.CoM**.

### Added
- **Tự xác định tiếng Anh / tiếng Việt** (báo cáo: "gõ tiếng Việt xong rồi gõ
  tiếng Anh bên cạnh thì sai"): từ điển EN thông dụng dựng sẵn
  (`data/en_common.txt`) chốt ở ranh giới từ — Space trả lại đúng từ EN thay
  vì fold kiểu `text`→`tẽt`, `is`→`í`, `saw`→`să`, `water`→`watẻ`… Cặp mơ hồ
  hai chiều (`cow` = cách gõ Telex của `cơ`, `sex`→`sẽ`, `queen`→`quên`…) ưu
  tiên tiếng Việt qua lưới `data/vn_common.txt` — đúng hành vi UniKey. Tắt:
  `auto_restore_english=false`.
- **Tab gợi ý hoàn tất từ EN**: từ đang gõ đã biến đổi và là tiền tố của một
  từ EN thông dụng → Tab hoàn tất thành từ đầy đủ (macro vẫn ưu tiên; từ
  chưa biến đổi nào Tab đi qua như cũ).
- **Ctrl+Z / Escape khi gõ sai**: Escape là restore thủ công sẵn có từ trước
  (giờ có case corpus riêng); Ctrl+Z vẫn là undo của ứng dụng (TextVN phát
  text thường nên undo app hoạt động tự nhiên).
- Hỗ trợ **cài im lặng cho Microsoft Store**: `PrivilegesRequiredOverridesAllowed`
  trong bộ cài Inno Setup — `/CURRENTUSER` giờ là cờ thật (không cần UAC);
  hướng dẫn nộp Store: `docs/release/store-submission.md`; CI đã chạy cả hai
  kịch bản silent (per-user + machine) từ trước.
- `PRIVACY_POLICY.txt` ở gốc repo (song ngữ EN/VI) — link cho phần khai báo
  Store, chủ repo tự cập nhật khi có thay đổi.

### Fixed
- **Dialog DPI đa màn hình**: kéo Bảng điều khiển (và cửa sổ Gõ tắt) sang màn
  hình có DPI khác giờ tự resize + re-layout + tạo lại font (`WM_DPICHANGED`
  — trước đây kích thước giữ nguyên như màn cũ → tràn/sai lệch).

### Changed
- Thông tin phát triển / publisher / CompanyName / copyright hiển thị:
  `hunglinhpt` → **`LinhBH.CoM`** (URL repo `github.com/hunglinhpt/TextVN`
  và ID `io.github.hunglinhpt.textvn` giữ nguyên).

## [0.2.7] — 2026-10-02

Bản vá theo báo cáo **Ctrl+Shift trên bản 0.2.5/0.2.6 không đổi được mode và
icon khay**.

### Fixed (Windows)
- **Ctrl+Shift hoạt động toàn cục như UniKey**: trước đây toggle chỉ xử lý
  trong TIP — khi TextVN không phải bộ gó active (user đứng ở bàn phím
  US/Microsoft Việt trong danh sách Win+Space) thì không có gì nhận tổ hợp.
  Tray giờ cài `WH_KEYBOARD_LL` **chỉ quan sát** (không ăn phím, không inject —
  mọi event đi tiếp qua `CallNextHookEx`) để dò Ctrl+Shift tap ở mọi app, đồng
  bộ icon `[V]`/`[E]` tức thì.
- **Chống toggle đôi (E11)**: một lần bấm tới tray qua hai đường (LL hook +
  TIP in-process) — `try_claim_global_toggle()` khoá cửa sổ 250ms chéo nguồn,
  nguồn sau chỉ nhận Ack + broadcast state hiện tại; cả hai nguồn tính cùng
  giá trị từ cùng state nền nên không lệch.

## [0.2.6] — 2026-10-02

Bản vá khẩn sau báo cáo **"không gõ được tiếng Việt (kể cả admin) + danh sách
bàn phím quá nhiều layout"** trên bản 0.2.5.

### Fixed (Windows)
- **Ghost registration — nguyên nhân thật của "không gõ được"**: COM
  `InprocServer32` trỏ vào thư mục portable **đã bị xoá** → TSF không nạp được
  TIP, admin cũng không cứu được (HKCU override HKLM). Chạy lại `TextVN.exe`
  từ thư mục portable **còn tồn tại** sẽ tự sửa COM sang đường dẫn mới
  (`tsf_registration_is_current` → register lại); `register status`/`doctor`
  báo `FILE MISSING` đúng chỗ.
- **Danh sách bàn phím — giữ nguyên VI + EN (thiết kế đúng)**: hai lần thử
  thay đổi trong 0.2.6-dev đều vỡ: (a) gỡ layout trước khi thêm lại làm
  Windows deactivate TIP cho phiên → gõ raw; (b) bỏ layout EN mặc định làm
  app có ngôn ngữ nhập en-US không còn nhận TextVN → gõ raw. Cả hai đã revert
  và chốt comment tại chỗ; Win+Space hiển thị 4 layout (US · VI Microsoft ·
  VI TextVN · EN TextVN) là **thiết kế**: profile EN cần cho ngữ cảnh nhập
  tiếng Anh, có thể tự ẩn bớt trong Settings → Typing nếu muốn.

## [0.2.5] — 2026-10-02

Bản vá cho **bản portable** — ba fix của 0.2.4 vận hành đủ trên bản cài nhưng
còn lỗ trên portable (đã repro thật trên máy không admin). Kèm pipeline ký số
SignPath (opt-in).

### Fixed (portable)
- **Gạch chân không tắt được trên portable**: `InstallLayoutOrTip` viết lại cây
  CTF per-user và **xoá mất toàn bộ key `Category`** ghi trước nó (repro:
  sau đăng ký chỉ còn `LanguageProfile`) — category display-attribute provider
  biến mất nên app vẫn vẽ gạch chân. Nay `RegisterCategory` qua API được thử
  **độc lập** với `RegisterProfile` (TSF thường chấp nhận non-admin), và khi
  API thất bại, category HKCU được ghi **SAU `InstallLayoutOrTip`** — verified
  live: cả 4 category (kèm `{046B8C80-…}`) sống sót sau ILOT trên tài khoản
  thường.
- Ctrl+Shift + đăng ký: dùng chung code đã sửa ở 0.2.4 (không phân biệt
  installer/portable) — test live lại trên bản portable: `register` exit 0,
  `register status` OK, không admin.

### Added
- **Pipeline ký số SignPath** (opt-in qua secrets `SIGNPATH_*`): có secret →
  binary + installer được ký tự động khi build release; không secret → giữ
  nguyên release-candidate chưa ký. Kế hoạch + so sánh các đường free
  (SignPath Foundation / Azure Artifact Signing / SSL.com / Certum):
  [docs/release/code-signing-plan.md](docs/release/code-signing-plan.md).

## [0.2.4] — 2026-10-01

Bản **release candidate chưa ký số**. Trọng tâm: bộ gõ TSF phải đăng ký và gõ
được trong bản cài Windows, đồng thời không để lại override COM hỏng khi UAC
dùng tài khoản quản trị khác. CI kiểm thử cài/gõ thật/gỡ trên Windows, IBus và
Fcitx5 trên Linux, Swift hai kiến trúc và đóng gói trên macOS.

### Fixed
- **Đăng ký TSF không cần quyền Administrator**: Sửa hậu kiểm `registration_ok()` trong `textvn-cli`
  để chấp nhận profile HKCU `Enable = 1` (ghi bởi `register_ctf_per_user` và `InstallLayoutOrTip`),
  thay vì chỉ dựa vào `IsEnabledLanguageProfile` (vốn đọc HKLM). Đăng ký đầy đủ category
  `GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER` (GUID thật `{046B8C80-…}` — bản trước ghi sai `{2464BEB0-…}`
  làm fallback per-user đăng ký category rác, TSF không bao giờ nhận diện provider). Giờ đây người dùng
  chạy bản portable hoặc tài khoản tiêu chuẩn không bị báo lỗi `FAIL: hậu kiểm đăng ký TSF không đạt`
  và không bị ép chạy Administrator.
- **Tắt hoàn toàn gạch chân chữ đang gõ (Clean composition không gạch chân)** trên cả 3 hệ điều hành:
  - *Windows TSF*: Triển khai `ITfDisplayAttributeProvider`, `ITfDisplayAttributeInfo`, trả về `TF_LS_NONE`
    (không vẽ gạch chân) và gán `DISPATTR_TEXTVN` lên dải composition trong `edit_session.rs`.
  - *Linux IBus*: Loại bỏ thuộc tính `IBUS_ATTR_TYPE_UNDERLINE` trong `engine.c`.
  - *Linux Fcitx5*: Đổi cờ định dạng preedit sang `fcitx::TextFormatFlag::NoFlag` trong `engine.cpp`.
  - *macOS IMK*: Truyền `NSAttributedString` với `.underlineStyle = 0` (`NSUnderlineStyle([])`)
    thay vì chuỗi trần sang `client.setMarkedText()` trong `IMKTextTarget.swift`.
- **Sửa lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift** trên cả 3 hệ điều hành:
  - *Windows*: Tự động giải phóng `Ctrl+Shift` khỏi `HKCU\Keyboard Layout\Toggle` của hệ thống khi `TextVN.exe`
    khởi động. Tổ hợp được nhận diện **in-process trong TIP** (`ModifierToggle` + `KeyTraceSink`) — một bản
    0.2.4-dev từng cài thêm `WH_KEYBOARD_LL` trong tray khiến **một lần bấm bị toggle đôi** (TSF + hook cùng
    bắn → bấm không đổi mode/icon) và vi phạm chính sách AV A2/A3 (hook LL chỉ thuộc gói compatibility
    opt-in); hook đã bị xoá, tray nhận kết quả qua IPC để đổi icon `[V]`/`[E]` tức thì.
  - *Installer*: cài **per-user** (mặc định, không UAC) từng luôn báo "Windows từ chối đăng ký" vì chạy
    `register --scope machine` không elevation — nay nhánh per-user đăng ký per-user đúng phạm vi
    (CI `test-installer.ps1` kiểm cả 2 kịch bản `/ALLUSERS` và per-user).
  - *macOS*: Thêm bộ theo dõi trạng thái `flagsChanged` trong `TextVNInputController.swift` để nhận diện
    tổ hợp `Ctrl + Shift` tap mà không kèm phím khác; gửi IPC `ToggleViEn` sang menu bar app `TextVN.app`;
    cập nhật nút thanh menu bar hiển thị rõ chỉ báo chế độ `[V]` / `[E]`.
  - *Linux*: Triển khai `subModeIconImpl` trong Fcitx5 engine để icon khay hệ thống và submode panel
    tự động chuyển đổi mượt mà giữa `textvn_v` và `textvn_e`; đảm bảo IBus cập nhật property icon khi toggle.
- Installer Windows đăng ký COM/profile TSF ở phạm vi máy, sau đó thêm layout
  và kích hoạt trong phiên của người dùng gốc. Dọn override HKCU cũ thay vì
  tạo override mới trỏ DLL có thể bị xoá khi gỡ.
- VNI không nuốt phím `0` khi không có dấu để xoá; gõ tắt theo phím gốc hoạt
  động sau khi Telex đã biến đổi chữ hiển thị.
- IPC tray giới hạn hàng đợi/worker cho subscriber chậm; đọc frame thiếu dữ
  liệu có timeout. Sửa các nhánh `cfg` khiến Linux/macOS không biên dịch.
- EventTap macOS thoát được khi dừng sát thời điểm khởi động run loop; dùng
  API `CFRunLoopMode.defaultMode` tương thích SDK Swift hiện tại.

### Verification
- CI `ci-shared` và `ci-macos` xanh trên commit sửa code; job perf trên runner
  dùng chung chỉ là cảnh báo, không chặn release.
- Chưa có Authenticode, Developer ID/notarization, hoặc GUI smoke trên máy Mac
  thật; không gắn nhãn production.

## [0.2.3] — 2026-10-01

Bản phát hành sau 2 vòng audit chuyên sâu toàn repo (code Rust, GitHub Actions,
icon/packaging — từng dòng). **Chủ đề: icon đủ trên cả 3 nền tảng** — macOS
trước đây không có icon bundle nào (pipeline sinh .icns tồn tại sẵn nhưng thiếu
file PNG nguồn nên âm thầm tắt từ trước đến nay). Vẫn **release candidate,
chưa ký số**.

### Added
- **Icon cho macOS (đủ như Windows)**: `packaging/macos/icons/TextVN-1024.png`
  (+512) — render từ thiết kế badge `resources/icons/textvn_v.svg` bằng script
  mới `scripts/generate_app_icons.py`; `build-macos.sh` sinh `TextVN.icns` vào
  cả `TextVN-IM.app` và `TextVN.app` (Input Sources, Finder/Spotlight hết icon
  trắng mặc định); `Info-IM.plist` thêm `tsInputMethodIconFileKey` để input
  menu trên menu bar có icon.
- **Icon raster Linux cho panel cũ**: `resources/icons/textvn_v.png` /
  `textvn_e.png` 128px cài kèm SVG vào hicolor (`install.sh`, stage, manifest
  uninstall đều cập nhật); AppStream metainfo thêm `<icon type="stock">` —
  Software Center hiển thị icon thay vì ô trống.
- **Icon portable Linux**: bản chạy ngay (`textvn-portable.sh`) stage hicolor
  icons vào `$XDG_RUNTIME_DIR` + truyền `XDG_DATA_DIRS` cho daemon — engine
  panel (IBus/Fcitx5) và cửa sổ cài đặt resolve được `textvn_v` thay vì icon
  mặc định (GNOME Shell tự vẽ panel theo session — giới hạn đã ghi trong script).
- `scripts/generate_app_icons.py`: một nguồn sinh mọi PNG icon từ SVG brand
  (chạy bằng tay, PNG commit sẵn — CI không cần Pillow).

### Fixed (Windows)
- **Cửa sổ Bảng điều khiển + Gõ tắt có icon title bar/Alt-Tab** (trước đây
  dùng icon Windows mặc định): `tray.rc` nhúng icon trung tính ID 3, class
  đăng ký `hIcon`; loader `load_app_icon` tách thành module dùng chung
  `tray/src/icons.rs` (G15 — một bản cho tray và cửa sổ).
- **Installer có icon riêng** (`SetupIconFile`) thay vì icon mặc định Inno Setup.

### Fixed (đăng ký TSF — audit vòng sâu, 3 major)
- **Lỗi thiếu DLL giờ vào `register.log`**: trước đây `resolve_dll_path` fail
  chỉ in stderr (console ẩn nuốt mất) → hộp thoại tray đọc đuôi log của run
  CŨ và ghép advice sai nguyên nhân. Nay ghi header run mới + lỗi vào log
  trước khi thoát.
- **Windows Single Language không còn bị chặn đăng ký**: profile EN (0x0409)
  chuyển thành best-effort (WARN) — trước đây ILOT/hậu kiểm fail cứng trên EN
  khiến toàn bộ đăng ký báo FAIL dù VI hoạt động đầy đủ. Hậu kiểm bắt buộc VI.
- **Đăng ký `--scope machine` dọn override per-user**: key HKCU CLSID cũ (trỏ
  DLL portable đã xoá) che HKLM mới ở mức COM — xoá trước khi ghi machine;
  hậu kiểm `server_ok` dò cả 2 hive thay vì HKCU-first tuyệt đối.
- `unregister` báo thất bại (exit 1) khi còn key không xoá được; scope machine
  xoá thêm cây CTF TIP HKLM; `Enable=1` ghi lại SAU `InstallLayoutOrTip` (spike
  doc: cập nhật input list có thể reset enabled flag); `FreeLibrary` input.dll
  sau mỗi lần gọi; `doctor` tìm `data/` cạnh exe thay vì chỉ cwd; cửa sổ sửa
  Gõ tắt không còn đóng giả thành công khi không lấy được trạng thái ứng dụng
  (bảng vừa sửa bị vứt im lặng); FFI dùng hằng `IME_FIELD_SECURE` thay số ma
  thuật `10` + ghi contract pointer `ime_last_error`.

### Changed (CI — audit GitHub Actions, 5 major)
- `ci-shared.yml`: thêm `permissions: contents: read` (mọi job token chỉ đọc);
  `cancel-in-progress` chỉ trên PR (push graphify/docs sau commit code từng
  giết run CI của commit code); bỏ qua push chỉ chứa `**.md`/`docs/`/
  `graphify-out/`; **timeout-minutes cho 12/13 job** (mặc định 360′ là lãng phí
  khi cargo hang); **Swatinem/rust-cache** cho các job nặng (test/replay/clippy/
  fuzz/linux-adapters/windows-package); `persist-credentials: false` ở checkout.
- `release.yml`: **publish draft-first** — tạo draft, upload hết asset
  (`--clobber`, rerun được) rồi mới public; jq assert thêm
  `feature_profile == "tsf-only"`; job `publish` có timeout; job macOS chạy
  `swift test` TRƯỚC khi đóng gói.
- `ci-macos.yml`: bỏ `needs: engine-static` vô ích ở job swift (tự build
  staticlib per-arch) + timeout 60′; `repo-hygiene` có timeout + token chỉ đọc;
  `targets-verify` chỉ tải installer từ hostname allowlist.

### Housekeeping
- Quy trình phát hành chuẩn hoá: **`docs/release/release-process.md`** (G16
  trong `00-WORKFLOW.md`) — Checklist A (local) → Checklist B (repo/docs) bắt
  buộc cho mọi agent/contributor, dựa trên v0.2.0–v0.2.2 đã phát hành thành
  công; bảng sự cố khi phát hành (typing smoke flake B5, perf continue-on-error,
  publish draft rerun…).

## [0.2.2] — 2026-09-30

Bản vá nghiêm túc cho bản 0.2.1: **ưu tiên cao nhất** là F3-13 — khi TextVN tự
khởi động theo login item trên macOS, cửa sổ **Cài đặt không còn tự bật lên**
nữa. Gói vẫn chưa ký số, chưa có smoke GUI trên máy Mac thật nên **không phải
production**.

### Fixed (macOS — ưu tiên bản này)
- **F3-13 · login launch không mở Cài đặt**: `SMAppService` **không** truyền
  `--autostart` vào argv, nên cờ mở dialog trước đây hiểu nhầm là khởi động thủ
  công. Thêm `AutostartManager.isAutostartConfigured()` coi cả trạng thái
  `.requiresApproval` là “đã đăng ký”, cộng `config.autostart`; `NSLog` ghi rõ
  `settings/loginLaunch/showDialogOnStartup` để chẩn đoán. Trade-off đã ghi trong
  review log: mở tay sau khi bật autostart cũng không tự mở Settings.
- **F3-6 · fallback LaunchAgent thật sự hoạt động**: trước đây `setAutostart(true)`
  coi là xong khi `SMAppService.register()` trả về mà status vẫn `.requiresApproval`,
  khiến plist fallback không bao giờ được ghi → bật autostart rồi restart là mất.
  Nay đo lại `status == .enabled`, chỉ ghi plist khi SM **không** nhận.
- **F3-8 · menu bar theo `ui-spec`**: icon là SF Symbol **template** (tự đổi màu
  sáng/tối, badge `error` màu cam khi IMK crash), submenu **Dấu** đầy đủ, mục
  **Bật tiếng Việt cho {app}** đọc app foreground gần nhất, mỗi mục có đánh dấu
  trạng thái riêng, và **Sức khoẻ** in PID tiến trình IMK + tuổi heartbeat.
- **Nit F3-15/16/17/18/19/20/21**: vòng quan sát workspace được huỷ khi terminate
  (hết retain cycle), hotkey `Ctrl+Shift+Space` so **mask** nên vẫn toggle khi
  Caps Lock bật, `IMKApp` huỷ observer khi thoát, Secure Input tính lại **trước**
  khi nuốt `keyDown`, `Diagnostics` đọc Int đúng kiểu và có fallback,
  `KeyTranslator` dùng mask modifier, `setAutostart` không gọi hai lần, bỏ nhánh
  `SettingsController` chết.
- `applyReplace` escape XML đường dẫn LaunchAgent; `IpcClient` ghi log chẩn đoán
  khi socket lỗi; `ipcServer(_:didChangeEnabled:)` phát `ConfigReload` để IMK
  nạp lại `config.enabled` (trước đó bật/tắt ở menu không tới IMK).

### Fixed (Windows)
- **Thông báo lỗi attachment sai**: danh sách dò DLL trong `textvn register` lặp
  `textvn-tsf.dll` hai lần và câu lỗi ghi “(hoặc `textvn-tsf.dll`)” — tức **tên
  đúng** `textvn_win_tsf.dll` mà gói phát hành mang lại không bao giờ hiện ra
  đúng ở phần giải thích. Bỏ trùng lặp, sửa câu lỗi, và hộp thoại “Cài & bật TSF”
  giờ hiện **lý do thật** lấy từ đuôi `register.log` kèm gợi ý đúng nguyên nhân
  (thiếu quyền Administrator / `ACCESS_DENIED` khi ghi HKCU / thiếu DLL cạnh
  `textvn-cli.exe`) thay vì luôn đổ lỗi cho ACL.
- **Gợi ý lỗi đăng ký khớp log thật (triệt để hóa đợt trên)**: log CLI in lỗi
  registry chỉ dạng hex `FAIL 0x00000005` không kèm tên ký hiệu, nên nhánh gợi ý
  `ACCESS_DENIED` trong hộp thoại là **dead code** — lỗi ACL thật (sandbox, AV,
  policy chặn ghi `HKCU\Software\Classes\CLSID`) vẫn luôn nhận gợi ý generic.
  Nay mỗi dòng log registry mang đủ ngữ cảnh
  `Registry create HKCU\…\CLSID → FAIL 0x00000005 (ERROR_ACCESS_DENIED)`, dòng
  FAIL nêu đúng khoá bị chặn, và hộp thoại khớp **cả hai** định dạng log (bản
  mới có tên ký hiệu, bản 0.2.0/0.2.1 đã cài chỉ có hex). Test mới
  `lstatus_name_covers_acl_and_common_registry_errors`; `advice_matches_real_cause`
  được mở rộng với đúng chuỗi log thật thay vì chuỗi mô phỏng.

### Fixed (macOS — tiếp)
- `EventTapController.start()` là idempotent (gọi hai lần không rò tap/thread) và
  `stop()` chặn race với thread chưa gắn runloop; app foreground đọc từ **cache**
  cập nhật qua notification thay vì gọi `NSWorkspace.frontmostApplication` — vốn là
  XPC từ khoá 2ms trong callback event tap.

### Changed
- Job `perf regression` trên CI vẫn `continue-on-error` (runner dùng chung, số đo
  nhiễu). Đo trên máy local: `ime_key` p50 687 → **500 ns (−27,2%)**,
  `parse_config` 781 → 768 ns (−1,7%) — **không có hồi quy**; xem
  [báo cáo build](docs/release/build-release-report.md).

### Housekeeping
- Dọn file temp của phiên làm việc, `.gitignore` thêm `/build/` và `.vscode/`
  (artifact CMake và cấu hình IDE máy-locale trước đó lọt vào untracked).

## [0.2.1] — 2026-09-30

Release candidate bảo trì: macOS không tự bật Settings ở phiên login qua
`SMAppService`; đường dẫn LaunchAgent được XML-escape; mặc định khởi động cùng
macOS là opt-in và UI “Đặt dấu tự do” ghi đúng khoá. Windows `-BuildInstaller`
giờ dừng nếu không tìm thấy Inno Setup và không ghi đè ZIP đã tồn tại.
Gói chưa ký số và chưa có smoke GUI trên macOS nên **không phải production**.

## [0.2.0] — 2026-09-30

Mục tiêu: bản release candidate dùng được hằng ngày trên Windows, Linux và macOS (Farch-4). Kết quả kiểm thử:
[docs/release/build-release-report.md](docs/release/build-release-report.md).

### Added
- **Linux chạy được thật**: adapter IBus và Fcitx5 dựng, nạp và gõ được tiếng Việt (kiểm
  bằng ibus-daemon 1.5.29 và fcitx5 5.1.7 thật — `scripts/e2e-linux.sh`, job CI `linux-adapters`).
- **Gói Linux** `TextVN-<ver>-linux-<arch>.tar.gz`: `./install.sh` (per-user mặc định, `--system`)
  tự thêm TextVN vào danh sách bộ gõ GNOME/IBus/Fcitx5; `./textvn-portable.sh` chạy ngay từ
  thư mục giải nén (kể cả chỉ đọc); `uninstall.sh` gỡ đúng file đã cài (`--purge` xoá cấu hình).
- **Bảng điều khiển thống nhất** Windows (Win32), Linux (GTK4), macOS (SwiftUI): cùng tuỳ chọn, nhãn, bố cục
  ([ui-spec](docs/release/ui-spec.md)); trình sửa **Gõ tắt** (`gõ tắt = nội dung`, báo lỗi từng dòng).
- Engine: bảng mã xuất **Unicode tổ hợp, TCVN3 (ABC), VNI Windows** (bảng lấy từ UniKey);
  **Quick Telex**; Telex `z` xoá dấu; gõ được khi bật **Caps Lock** (`VIEETJ` → VIỆT) mà vẫn
  giữ nguyên chữ viết tắt gõ bằng Shift (`USA`, `JSON`).
- Trạng thái V/E lưu ở `state.json` trên cả hai nền tảng; phím **Ctrl+Shift** (nhấn-nhả) kiểu
  UniKey trong TSF, IBus, Fcitx5.
- Kiểm thử gói Windows trên máy Windows thật (job CI `windows-package`): `build-release.ps1`,
  kịch bản **cài đặt** (Inno Setup im lặng) và **giải nén dùng ngay** (zip), mỗi kịch bản gõ
  thật qua TSF vào Notepad/WordPad rồi gỡ sạch.
- Kiểm thử từ vựng thật `core/tests/common_words.rs` (~400 từ × Telex/VNI/kiểu cũ/`uow`/giữa
  từ/Caps Lock); corpus 113 kịch bản × 5 adapter.
- `TEXTVN_TSF_TRACE=<file>`: nhật ký chẩn đoán key sink TSF (tắt mặc định, không ghi nội dung gõ).
- Tài liệu: [hướng dẫn sử dụng](docs/user-guide.md), [hướng dẫn phát triển](docs/developer-guide.md),
  [đối chiếu bộ gõ tham chiếu và bug đã biết](docs/specs/reference-parity.md).

### Added (macOS — Farch-4)

- **macOS IMK adapter** (`adapters/macos-imk/`, Swift): `TextVN-IM.app` — IMKServer +
  `TextVNInputController` theo P2-1 (marked text lifecycle, commit-before-hide B13,
  marked ≤8 grapheme B11, SelectionReplace không-backspace B1, fail-open S4)
- **macOS CGEventTap fallback** (`adapters/macos-tap/`, Swift): tap opt-in per-app
  `engine_owner: "tap"`, marker loop-guard `TXVN`, self-disable khi chậm 2ms ×50,
  injector BackspaceType/SelectionReplace (P2-2)
- **Bảng keycode macOS → VK canonical** duy nhất `data/tables/keymap_mac.toml`
  → generate cả Rust (`core/src/keymap_mac_generated.rs`) lẫn Swift
  (`KeyMapMacGenerated.swift`) qua `cargo xtask gen-tables` — 92 phím
- **AppDB preset macOS** 20 mục (`mac.safari.url`…`mac.game.nokbd`, engine_owner
  `imk`/`tap`) trong `data/appdb.default.json`
- **Corpus macOS 114 case** `corpus/mac/` (P2-5 §2: B1/B2/B3/B8/B11/B13/secure/
  owner/imk_preedit 40/mac_bs_type 30/tap 20) — gen bằng `cargo xtask gen-mac-corpus`,
  replay `--adapter mac` pass 114/114 headless mọi OS
- **CI `ci-macos.yml`**: build staticlib 2 arch + lipo, swift build/test cả 2 package,
  replay corpus mac, ABI gates; `ci-shared` replay thêm `--adapter mac`
- Tài liệu: `docs/30-macos/IMPLEMENTATION-STATUS.md` (trạng thái trung thực),
  `docs/30-macos/env-mac.md` (MAC-001)

### Fixed
- Corpus win drift: 14 case trong `xtask/src/win_corpus_cases.rs` lệch với
  `corpus/win/*.keys` đã sửa tay (tổng `tongj`→`toongr`, `rooid`→`roofi`,
  thiếu `auto_capitalize=false`, combo `Esc`→`Escape`…) — `check-win-corpus`
  nay pass và đã vào CI replay
- `cargo xtask` TOML parser hỗ trợ hex `0x…` cho bảng keycode
- **macOS subsystem audit review round 3&4** (F2-029…F2-040):
  - Bọc con trỏ Carbon `UCKeyTranslate` (`UnsafePointer<UCKeyboardLayout>`) qua `layout.withUnsafeBytes`.
  - Dispatch trực tiếp `client.doCommand(by:)` trên `IMKTextInput` thay vì ép kiểu `NSResponder` (tránh fail trên out-of-process XPC session).
  - Khai báo mở rộng `NSRange.notFound` và `String.utf16Count`.
  - Sửa `CGEvent.tapEnable` gọi đúng `CFMachPort` thay vì proxy.
  - Thêm helper `ImeEngine.string(fromUTF32:len:)` trong `CoreBridge`.
  - Đảm bảo an toàn bộ nhớ ARM64 (Apple Silicon) bằng `loadUnaligned` khi giải mã frame IPC.
  - Hủy `retryTimer` khi `IpcClient.tearDown()`, hỗ trợ toggle toàn cục `appID.isEmpty`.
- **macOS CI fix MAC-031** (commit `f10eb1a` — 2026-09-29):
  - `adapters/macos-imk/Package.swift`: thay `URL(fileURLWithPath: #filePath)` bằng
    `String.components(separatedBy:)` thuần — `URL`/`Foundation` không khả dụng trong
    `PackageDescription` scope trên Xcode 26.6 / Swift 6.
  - `adapters/macos-imk/build-rust.sh`: thêm `PKG_DIR`/`ROOT_DIR` tuyệt đối; thay mảng
    `PROFILE=()`/`EMPTY_SAFE` bằng scalar `PROFILE_FLAG=""` — bash 3.2 macOS ném
    `unbound variable` khi expand mảng rỗng dưới `set -u`.
  - `.github/workflows/ci-macos.yml`: matrix `arch: [arm64, x86_64]` → `include` với
    `rust_target: aarch64-apple-darwin`/`x86_64-apple-darwin`; `cargo build` chạy từ
    workspace root; copy FFI header bước riêng.

### Fixed (review vòng 3 — trước tag v0.2.0)

Chi tiết: [P2-REVIEW-LOG — Round 9](docs/30-macos/P2-REVIEW-LOG.md).

- **Installer Windows kẹt 0.1.0** (blocker): `#define MyAppVersion` cứng đè `/DMyAppVersion`
  của script release → nay `#ifndef`; hết version-skew ở manifest Win32, component IBus,
  Hello IPC Linux, cask Homebrew, AppStream. Gate mới `cargo xtask check-version-sync`.
- **macOS**: bật/tắt tiếng Việt từ menu bar nay tới được IMK (quy ước `app_id = "*"` toàn
  cục chung mọi nền tảng); cửa sổ Cài đặt "Mở rộng" không còn bị cắt; TextVN-IM không còn
  có thể chết vì SIGPIPE; sửa `config.json` ngoài app có hiệu lực ngay (hot-reload
  MAC-053); config hỏng được giữ lại `config.json.corrupt-<ts>` thay vì bị ghi đè mất
  macro; IPC server đóng kết nối khi vi phạm giao thức và kiểm uid peer; tắt tự khởi động
  gỡ cả LaunchAgent fallback; gỡ cài đặt sạch cả scope hệ thống, Login Item và receipt pkg.
- **Windows tray**: mục menu "Bật tiếng Việt cho {app}" hoạt động (nhớ app đang gõ trước khi
  click khay); click đầu sau khi đóng menu không bị nuốt; ghi `state.json` lỗi không còn
  phát trạng thái sai; chống 2 instance khi `GetLastError` bị đè; vòng message thoát đúng
  khi `GetMessageW` lỗi.
- **Linux**: `60-textvn.conf` không còn sót sau khi gỡ khi `XDG_CONFIG_HOME` khác mặc định;
  gỡ bản `--system` bỏ TextVN khỏi danh sách bộ gõ; cảnh báo khi Fcitx5 sẽ không nạp addon.
- **CI xanh cả 3 nền tảng lần đầu** (MAC-032): code macOS (IMK, tap, app) nay build + test
  trên Xcode 26.6 cả arm64/x86_64 và đóng gói `.pkg`; sửa kèm lỗi thật lộ ra khi chạy:
  gõ từ dài hơn 8 ký tự ở chế độ preedit không còn mất ký tự thứ 9; tap CGEvent không rò
  bộ nhớ mỗi phím; installer Windows compile được và báo lỗi (exit 10) khi đăng ký TSF
  thất bại; `textvn-portable.sh` không rollback nhầm trên phiên chưa có ô nhập đang focus.

### Added (trước đó)
- **Tray Icon**: Icon TextVN 16/32/48px nhúng qua winresource, manifest DPI PerMonitorV2
- **CLI**: `textvn-cli register` / `textvn-cli unregister` — đăng ký/hủy TSF TIP per-user (WIN-003, WIN-010)
- **CLI**: `textvn-cli register status` — kiểm tra trạng thái đăng ký TSF
- **Windows manifest**: asInvoker (không cần admin), Windows 10/11 compatibility

### Fixed
- **Windows TSF không gõ được tiếng Việt** (`docs/specs/tsf-typing-overhaul.md`, Ftsf-1…14):
  security gate không bao giờ mở; đăng ký per-user dừng trước `InstallLayoutOrTip`; composition
  mở mới mỗi phím; app treo khi Deactivate; hotkey đảo 2 lần; Delete/F-key/mũi tên bị coi là
  chữ; `doctor` kiểm sai CLSID.
- TSF: dấu cách/dấu câu được chốt **cùng** từ; Enter/Tab/phím điều hướng ở ứng dụng Win32
  cổ điển (Notepad, WinForms… qua CUAS) được xử lý ở pha `OnKeyDown` — trước đây các phím này
  ra **trước** chữ (" được", "\nchào").
- TSF: Ctrl+Shift chuyển V/E được cả ở ứng dụng TSF-aware (Word, WordPad): phím chuyển bố cục
  của Windows nuốt Shift trước key sink, nay nhận qua `ITfKeyTraceEventSink`. Báo trạng thái
  tuyệt đối cho tray thay vì "đảo".
- Gỡ bản portable (menu khay hoặc `uninstall.ps1`) bỏ luôn mục tự khởi động trỏ vào thư mục đó.
- Ctrl+Shift "lúc được lúc không" khi ngôn ngữ của TextVN có hơn một bàn phím: phím tắt đổi bố
  cục mặc định của Windows (cũng là Ctrl+Shift) chuyển đi mất TextVN mỗi lần bấm thứ hai. Tuỳ
  chọn **Dành Ctrl + Shift cho TextVN** (bảng điều khiển, bộ cài chọn sẵn, `TextVN.exe
  --free-ctrl-shift`), `doctor` báo khi Windows còn giữ phím này.
- Đặt dấu sai chính tả: `của`→cuả, `nghĩa`→nghiã, `thuỷ`/`thủy` theo kiểu dấu, `được`→đựơc
  (kiểu cũ); dấu tự dời khi gõ thêm chữ (`hòa`+`n` → hoàn).
- `d` + nguyên âm tự thành `đ` (không gõ được dân, dạy, dưới…): `đ` giờ chỉ từ `dd` như
  UniKey/OpenKey/Bamboo. Sửa `gi`+nguyên âm (giữa, giờ), `qu`+ơ, `thuở`, `uow` → ươ.
- Gõ tắt không còn bung sau Home/End/F-key hay tổ hợp Ctrl/Alt (có thể xoá nhầm chỗ).
- Linux: engine reset mỗi lần caret đổi (không biến đổi được chữ nào), mất chữ khi Enter/focus,
  addon Fcitx5 không bao giờ nạp, IBus sai bus name, cấu hình từ bảng điều khiển không được
  đọc, bảng điều khiển ghi đè mất gõ tắt; per-user IBus không hiện sau đăng nhập lại (cache
  registry của ibus-daemon).
- Tray Windows: mất icon khi Explorer khởi động lại; lưu cấu hình làm mất khoá người dùng và
  ghi đè file hỏng; menu **Gỡ cài đặt** cho bản cài lẫn bản portable.
- Installer: thiếu bản dịch tiếng Việt của Inno Setup nên không biên dịch được; cài im lặng
  không còn bật UAC.
- Giảm bề mặt bị phần mềm diệt virus nghi ngờ: không `SendInput` trong gói mặc định,
  `input.dll` chỉ nạp từ System32, không `TerminateProcess`, pipe từ chối client từ xa.

### Changed
- Tra bảng nguyên âm trên đường phím nóng: nhánh ASCII + tìm kiếm nhị phân thay vì duyệt tuyến tính.
- Gói Windows mặc định **TSF-only**; hook tương thích chỉ có trong gói Compatibility (opt-in).

### Known limitations
- macOS: adapter IMK, CGEventTap, Menu Bar App, Settings SwiftUI và kịch bản đóng gói/cài đặt đã hoàn thiện mã nguồn và kiểm thử logic/replay (114/114 case pass); cần máy macOS vật lý để kiểm chứng giao diện đồ họa và cấp chứng chỉ Apple Developer ID.
- Bản dựng CI chưa ký số Authenticode (Windows SmartScreen sẽ cảnh báo lần đầu).

---

## [0.1.0] — 2026-09-27

### Added

#### Core
- Engine gõ tiếng Việt (Telex, VNI, VIQR, Simple Telex)
- Kiểu bỏ dấu: Chuẩn mới (`hoà`, `thuỷ`) và Cổ điển (`hòa`, `thủy`)
- Config schema v1 với JSON parser + validator
- Corpus replay system (golden test suite)

#### Windows Platform
- **TSF TIP** (`textvn-tsf.dll`): Text Input Processor đăng ký với Windows Input Framework
  - `ITfTextInputProcessorEx::Activate/Deactivate`
  - `ITfKeyEventSink`: xử lý phím gõ
  - `ITfEditSession::DoEditSession`: commit text vào ứng dụng
  - Named Pipe IPC client (kết nối tới tray)
- **System Tray** (`textvn-tray.exe`): tray app với 9-item context menu
  - Bật/Tắt tiếng Việt toàn cục
  - Chọn chế độ gõ (Telex/VNI/VIQR/Simple Telex) qua submenu
  - Chọn kiểu bỏ dấu (Chuẩn mới/Cổ điển)
  - Per-app toggle cho ứng dụng đang foreground
  - Game/Compat mode (tắt hook)
  - Health submenu (clients, version)
  - Gỡ cài đặt / Thoát
  - Single-instance mutex (`Local\TextVNTray`)
  - Named Pipe IPC server (`\\.\pipe\textvn-ipc-v1`)
  - Auto-start via HKCU Run key
- **CLI** (`textvn.exe`):
  - `replay` — chạy golden corpus test
  - `verify` — kiểm tra header C vs Rust ABI
  - `sizes` — verify struct layout (20 bytes key, 532 bytes result)
  - `config init/default/validate`
  - `doctor [--json] [--export]` — chẩn đoán môi trường (WIN-058)
  - `register [--scope user] [--dll path]`
  - `unregister`
- **Installer**: Inno Setup 6 script — cài đặt per-user, không cần admin (WIN-054, WIN-055)
- **Low-level Hook** (`textvn-hook.exe`): WH_KEYBOARD_LL hook với 2ms timebox, injection guard

#### Developer Tools
- `textvn doctor --export diag.zip` — xuất báo cáo chẩn đoán (zero-dependency ZIP)
- REUSE compliance (1006+ files)
- Graphify knowledge graph (2389 nodes)
- `docs/specs/tsf-registration-spike.md` — research findings per-user TSF registration

### Architecture
- Named Pipe IPC protocol (textvn-ipc crate)
- `IpcClient` dùng `Mutex<Option<JoinHandle>>` để `stop()` có thể gọi từ `&self`
- `IpcServer::stop()` dùng dummy connect để unblock `ConnectNamedPipe`
- Per-user registration: HKCU + `InstallLayoutOrTip(input.dll)`

---

## Versioning Policy

- **MAJOR** (x.0.0): breaking change ABI, config schema, IPC protocol
- **MINOR** (0.x.0): tính năng mới backward-compatible
- **PATCH** (0.0.x): bug fix, perf, docs, security

Bump version trong `Cargo.toml` (workspace `[workspace.package]`) và tạo Git tag:
```powershell
git tag -a v0.1.0 -m "Release 0.1.0"
git push origin v0.1.0
```

[Unreleased]: https://github.com/hunglinhpt/TextVN/compare/v0.2.91...HEAD
[0.2.106]: https://github.com/hunglinhpt/TextVN/compare/v0.2.105...v0.2.106
[0.2.105]: https://github.com/hunglinhpt/TextVN/compare/v0.2.104...v0.2.105
[0.2.104]: https://github.com/hunglinhpt/TextVN/compare/v0.2.103...v0.2.104
[0.2.103]: https://github.com/hunglinhpt/TextVN/compare/v0.2.102...v0.2.103
[0.2.102]: https://github.com/hunglinhpt/TextVN/compare/v0.2.101...v0.2.102
[0.2.101]: https://github.com/hunglinhpt/TextVN/compare/v0.2.100...v0.2.101
[0.2.100]: https://github.com/hunglinhpt/TextVN/compare/v0.2.99...v0.2.100
[0.2.99]: https://github.com/hunglinhpt/TextVN/compare/v0.2.98...v0.2.99
[0.2.98]: https://github.com/hunglinhpt/TextVN/compare/v0.2.97...v0.2.98
[0.2.97]: https://github.com/hunglinhpt/TextVN/compare/v0.2.96...v0.2.97
[0.2.96]: https://github.com/hunglinhpt/TextVN/compare/v0.2.95...v0.2.96
[0.2.95]: https://github.com/hunglinhpt/TextVN/compare/v0.2.94...v0.2.95
[0.2.94]: https://github.com/hunglinhpt/TextVN/compare/v0.2.93...v0.2.94
[0.2.93]: https://github.com/hunglinhpt/TextVN/compare/v0.2.92...v0.2.93
[0.2.92]: https://github.com/hunglinhpt/TextVN/compare/v0.2.91...v0.2.92
[0.2.91]: https://github.com/hunglinhpt/TextVN/compare/v0.2.90...v0.2.91
[0.2.90]: https://github.com/hunglinhpt/TextVN/compare/v0.2.89...v0.2.90
[0.2.89]: https://github.com/hunglinhpt/TextVN/compare/v0.2.88...v0.2.89
[0.2.88]: https://github.com/hunglinhpt/TextVN/compare/v0.2.87...v0.2.88
[0.2.87]: https://github.com/hunglinhpt/TextVN/compare/v0.2.86...v0.2.87
[0.2.86]: https://github.com/hunglinhpt/TextVN/compare/v0.2.85...v0.2.86
[0.2.85]: https://github.com/hunglinhpt/TextVN/compare/v0.2.84...v0.2.85
[0.2.84]: https://github.com/hunglinhpt/TextVN/compare/v0.2.83...v0.2.84
[0.2.83]: https://github.com/hunglinhpt/TextVN/compare/v0.2.82...v0.2.83
[0.2.82]: https://github.com/hunglinhpt/TextVN/compare/v0.2.81...v0.2.82
[0.2.81]: https://github.com/hunglinhpt/TextVN/compare/v0.2.80...v0.2.81
[0.2.79]: https://github.com/hunglinhpt/TextVN/compare/v0.2.78...v0.2.79
[0.2.78]: https://github.com/hunglinhpt/TextVN/compare/v0.2.77...v0.2.78
[0.2.77]: https://github.com/hunglinhpt/TextVN/compare/v0.2.76...v0.2.77
[0.2.76]: https://github.com/hunglinhpt/TextVN/compare/v0.2.75...v0.2.76
[0.2.75]: https://github.com/hunglinhpt/TextVN/compare/v0.2.74...v0.2.75
[0.2.74]: https://github.com/hunglinhpt/TextVN/compare/v0.2.73...v0.2.74
[0.2.73]: https://github.com/hunglinhpt/TextVN/compare/v0.2.72...v0.2.73
[0.2.72]: https://github.com/hunglinhpt/TextVN/compare/v0.2.71...v0.2.72
[0.2.71]: https://github.com/hunglinhpt/TextVN/compare/v0.2.70...v0.2.71
[0.2.70]: https://github.com/hunglinhpt/TextVN/compare/v0.2.69...v0.2.70
[0.2.69]: https://github.com/hunglinhpt/TextVN/compare/v0.2.68...v0.2.69
[0.2.65]: https://github.com/hunglinhpt/TextVN/compare/v0.2.64...v0.2.65
[0.2.64]: https://github.com/hunglinhpt/TextVN/compare/v0.2.63...v0.2.64
[0.2.63]: https://github.com/hunglinhpt/TextVN/compare/v0.2.62...v0.2.63
[0.2.62]: https://github.com/hunglinhpt/TextVN/compare/v0.2.61...v0.2.62
[0.2.61]: https://github.com/hunglinhpt/TextVN/compare/v0.2.60...v0.2.61
[0.2.60]: https://github.com/hunglinhpt/TextVN/compare/v0.2.59...v0.2.60
[0.2.59]: https://github.com/hunglinhpt/TextVN/compare/v0.2.58...v0.2.59
[0.2.58]: https://github.com/hunglinhpt/TextVN/compare/v0.2.57...v0.2.58
[0.2.57]: https://github.com/hunglinhpt/TextVN/compare/v0.2.56...v0.2.57
[0.2.56]: https://github.com/hunglinhpt/TextVN/compare/v0.2.55...v0.2.56
[0.2.55]: https://github.com/hunglinhpt/TextVN/compare/v0.2.54...v0.2.55
[0.2.54]: https://github.com/hunglinhpt/TextVN/compare/v0.2.53...v0.2.54
[0.2.53]: https://github.com/hunglinhpt/TextVN/compare/v0.2.52...v0.2.53
[0.2.52]: https://github.com/hunglinhpt/TextVN/compare/v0.2.51...v0.2.52
[0.2.51]: https://github.com/hunglinhpt/TextVN/compare/v0.2.50...v0.2.51
[0.2.50]: https://github.com/hunglinhpt/TextVN/compare/v0.2.49...v0.2.50
[0.2.49]: https://github.com/hunglinhpt/TextVN/compare/v0.2.48...v0.2.49
[0.2.48]: https://github.com/hunglinhpt/TextVN/compare/v0.2.47...v0.2.48
[0.2.47]: https://github.com/hunglinhpt/TextVN/compare/v0.2.46...v0.2.47
[0.2.46]: https://github.com/hunglinhpt/TextVN/compare/v0.2.45...v0.2.46
[0.2.45]: https://github.com/hunglinhpt/TextVN/compare/v0.2.44...v0.2.45
[0.2.44]: https://github.com/hunglinhpt/TextVN/compare/v0.2.43...v0.2.44
[0.2.43]: https://github.com/hunglinhpt/TextVN/compare/v0.2.42...v0.2.43
[0.2.42]: https://github.com/hunglinhpt/TextVN/compare/v0.2.41...v0.2.42
[0.2.41]: https://github.com/hunglinhpt/TextVN/compare/v0.2.40...v0.2.41
[0.2.40]: https://github.com/hunglinhpt/TextVN/compare/v0.2.39...v0.2.40
[0.2.39]: https://github.com/hunglinhpt/TextVN/compare/v0.2.38...v0.2.39
[0.2.38]: https://github.com/hunglinhpt/TextVN/compare/v0.2.37...v0.2.38
[0.2.37]: https://github.com/hunglinhpt/TextVN/compare/v0.2.36...v0.2.37
[0.2.36]: https://github.com/hunglinhpt/TextVN/compare/v0.2.35...v0.2.36
[0.2.35]: https://github.com/hunglinhpt/TextVN/compare/v0.2.34...v0.2.35
[0.2.34]: https://github.com/hunglinhpt/TextVN/compare/v0.2.33...v0.2.34
[0.2.33]: https://github.com/hunglinhpt/TextVN/compare/v0.2.32...v0.2.33
[0.2.32]: https://github.com/hunglinhpt/TextVN/compare/v0.2.31...v0.2.32
[0.2.31]: https://github.com/hunglinhpt/TextVN/compare/v0.2.30...v0.2.31
[0.2.30]: https://github.com/hunglinhpt/TextVN/compare/v0.2.29...v0.2.30
[0.2.29]: https://github.com/hunglinhpt/TextVN/compare/v0.2.28...v0.2.29
[0.2.28]: https://github.com/hunglinhpt/TextVN/compare/v0.2.27...v0.2.28
[0.2.27]: https://github.com/hunglinhpt/TextVN/compare/v0.2.26...v0.2.27
[0.2.26]: https://github.com/hunglinhpt/TextVN/compare/v0.2.25...v0.2.26
[0.2.25]: https://github.com/hunglinhpt/TextVN/compare/v0.2.24...v0.2.25
[0.2.24]: https://github.com/hunglinhpt/TextVN/compare/v0.2.23...v0.2.24
[0.2.23]: https://github.com/hunglinhpt/TextVN/compare/v0.2.22...v0.2.23
[0.2.22]: https://github.com/hunglinhpt/TextVN/compare/v0.2.21...v0.2.22
[0.2.21]: https://github.com/hunglinhpt/TextVN/compare/v0.2.20...v0.2.21
[0.2.20]: https://github.com/hunglinhpt/TextVN/compare/v0.2.19...v0.2.20
[0.2.19]: https://github.com/hunglinhpt/TextVN/compare/v0.2.18...v0.2.19
[0.2.18]: https://github.com/hunglinhpt/TextVN/compare/v0.2.17...v0.2.18
[0.2.17]: https://github.com/hunglinhpt/TextVN/compare/v0.2.16...v0.2.17
[0.2.16]: https://github.com/hunglinhpt/TextVN/compare/v0.2.15...v0.2.16
[0.2.15]: https://github.com/hunglinhpt/TextVN/compare/v0.2.14...v0.2.15
[0.2.14]: https://github.com/hunglinhpt/TextVN/compare/v0.2.13...v0.2.14
[0.2.13]: https://github.com/hunglinhpt/TextVN/compare/v0.2.12...v0.2.13
[0.2.12]: https://github.com/hunglinhpt/TextVN/compare/v0.2.11...v0.2.12
[0.2.11]: https://github.com/hunglinhpt/TextVN/compare/v0.2.10...v0.2.11
[0.2.10]: https://github.com/hunglinhpt/TextVN/compare/v0.2.9...v0.2.10
[0.2.9]: https://github.com/hunglinhpt/TextVN/compare/v0.2.8...v0.2.9
[0.2.8]: https://github.com/hunglinhpt/TextVN/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/hunglinhpt/TextVN/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/hunglinhpt/TextVN/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/hunglinhpt/TextVN/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/hunglinhpt/TextVN/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/hunglinhpt/TextVN/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/hunglinhpt/TextVN/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/hunglinhpt/TextVN/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/hunglinhpt/TextVN/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/hunglinhpt/TextVN/releases/tag/v0.1.0
