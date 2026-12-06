# Nhật ký kỹ thuật các bản 0.2.97 – 0.2.106

> Bản gốc, giữ nguyên văn, của các mục CHANGELOG từ 0.2.97 tới 0.2.106: tên hàm, hằng C ABI, test, gate CI,
> mã task và mã sự cố. Từ ngày 2026-12-05, [CHANGELOG.md](../../CHANGELOG.md) viết theo hành vi người dùng
> thấy ([chuẩn văn phong](../10-shared/DOC-STYLE.md)); chi tiết kỹ thuật của các bản mới nằm ở
> [build-release-report.md](build-release-report.md).
>
> *Original, verbatim technical text of the CHANGELOG entries 0.2.97–0.2.106. Since 2026-12-05 the
> CHANGELOG describes user-visible behaviour; technical detail for new releases lives in the build report.*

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
  (`\frac{}{}`… caret nằm cuối thay vì trong ngoặc) trên Linux/macOS — nay có lệnh `CaretLeft` (`IME_SCMD_CARET_LEFT`) cho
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
  (`\frac{}{}`… caret left at the end instead of inside the braces) on Linux/macOS — now a `CaretLeft` command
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
