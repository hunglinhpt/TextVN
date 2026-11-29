# SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate

> claude-opus-c4c5a567 · 2026-11-29 · Dep: SF-5 (fdffd364), SF-6 (04b0382e) · P0-5 §3.2/§5.2, G22

## VI
### Đã làm
- **`cargo xtask hygiene-session`** (`xtask/src/hygiene_session.rs`): gate "bánh cóc" (ratchet).
  - Mẫu ĐỊNH NGHĨA nghiệp vụ từng bị viết lại 3 lần (P0-5 §3.2) ở `data/hygiene/session_business.tsv`
    (24 mẫu): kế hoạch compose, máy Ctrl+Shift/Ctrl tap, luật trợ lý (hoàn tác, cổng app, idle), chữ mờ,
    nhận diện ô, hằng thời gian nghiệp vụ (`const *_MS:`, `#define LC_*_MS/_US`, `static let *Seconds`).
    Mẫu là chuỗi con, tối đa một `*` trên cùng dòng; nhắm định nghĩa, không phải lời gọi luật dùng chung.
  - Quét mã nguồn `adapters/` (`.rs .c .cpp .h .swift`), bỏ `tests/`, `Tests/` và tệp sinh mã.
  - Nợ cũ còn lại ghi ở `data/hygiene/session_business_baseline.tsv` (34 mục, 96 tệp) — chờ SF-10 xoá.
  - (mẫu, tệp) có số đếm TĂNG ⇒ **đỏ** với thông báo "đưa vào textvn-session"; số đếm GIẢM ⇒ xanh và nhắc
    `--write-baseline` — nợ chỉ được giảm.
  - Ngoại lệ tường minh: dòng có `hygiene-session: os` (năng lực riêng OS như hoạt ảnh, timeout API OS)
    không tính — reviewer soát dấu này.
- **Preflight** thêm bước `hygiene-session`; **CI** `repo-hygiene.yml` bước 3c.
- **Test** (4): khớp định nghĩa + `*` không vượt dòng + dấu OS; bánh cóc (tăng đỏ, giảm ghi chú, tệp mới
  thêm nghiệp vụ đỏ, baseline ghi/đọc khớp); chỉ quét mã adapter; tệp mẫu thật đọc được, mẫu nào cũng có
  lý do. Đột biến: thêm `fn plan_key(` vào `adapters/windows-tsf/src/compose.rs` ⇒ gate đỏ `0 → 1`.

### Còn lại
- Dòng quy tắc trong `docs/00-WORKFLOW.md` ("nghiệp vụ giao diện mới chỉ viết trong `textvn-session`; adapter
  chỉ áp lệnh + vẽ — gate `cargo xtask hygiene-session`"): tệp đang được `claude-opus-7e41b2d9` giữ cho G25,
  đã nhờ qua board.

## EN
### Done
- **`cargo xtask hygiene-session`** (`xtask/src/hygiene_session.rs`): a ratchet gate.
  - DEFINITION patterns of business logic that used to be written three times (P0-5 §3.2) live in
    `data/hygiene/session_business.tsv` (24 patterns): compose planning, the Ctrl+Shift/Ctrl-tap machine,
    assistant rules (undo, per-app gate, idle), ghost text, field detection, business timing constants
    (`const *_MS:`, `#define LC_*_MS/_US`, `static let *Seconds`). A pattern is a substring with at most one
    same-line `*`; it targets definitions, not calls to shared rules.
  - Scans `adapters/` sources (`.rs .c .cpp .h .swift`), skipping `tests/`, `Tests/` and generated files.
  - Remaining old debt is recorded in `data/hygiene/session_business_baseline.tsv` (34 entries, 96 files) —
    to be removed by SF-10.
  - A (pattern, file) count that GROWS ⇒ **red** with "move it into textvn-session"; a count that SHRINKS ⇒
    green plus a reminder to run `--write-baseline` — debt can only go down.
  - Explicit exception: lines carrying `hygiene-session: os` (OS-only capability such as animations or OS API
    timeouts) are not counted — reviewers check that marker.
- **Preflight** gets a `hygiene-session` step; **CI** `repo-hygiene.yml` step 3c.
- **Tests** (4): definition matching + `*` not crossing lines + the OS marker; the ratchet (growth red,
  shrink noted, a new file adding business logic red, baseline write/read round-trip); only adapter sources
  are scanned; the real pattern file parses and every pattern has a reason. Mutation: adding `fn plan_key(` to
  `adapters/windows-tsf/src/compose.rs` ⇒ gate red `0 → 1`.

### Remaining
- The rule line in `docs/00-WORKFLOW.md` ("new UI business logic is written only in `textvn-session`; adapters
  only apply commands + draw — gate `cargo xtask hygiene-session`"): the file is held by
  `claude-opus-7e41b2d9` for G25; asked via the board.
