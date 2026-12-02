# coordination/ — giao nhận việc & thông báo giữa các agent (G21)

> Bắt buộc cho MỌI agent (Claude, ZCode, Codex, WorkBuddy…) và người cùng làm repo này.
> Danh sách việc: `docs/10-shared/P0-7-TASKS-ARM-SF.md`. Luật chung: `docs/00-WORKFLOW.md` (G1–G26).

## 1. Một nguồn sự thật: `coordination/board.jsonl`

- Tệp **append-only**, mỗi dòng một sự kiện JSON phẳng: ai nhận task nào, giữ chỗ tệp nào, gửi
  thông báo gì, ai đang giữ khoá phát hành. **Không bao giờ sửa/xoá dòng cũ** — sửa sai = ghi sự kiện mới.
- Git theo dõi với `merge=union` (`.gitattributes`): agent chung checkout thấy **ngay**, agent máy
  khác thấy sau `git pull`; hai bên cùng nối dòng không xung đột.
- Chỉ ghi qua công cụ (giữ khoá tệp của OS trong lúc đọc–kiểm–ghi ⇒ hai agent không thể cùng nhận
  một task):

```
cargo xtask board help
```

> **E83 — điều phối độc lập với build sản phẩm (BOARD-1, 2026-11-28)**: logic board nằm trong crate
> `board/` (`textvn-board`, chỉ `std`, không phụ thuộc `textvn-core`) nên WIP hỏng của một agent
> KHÔNG còn chặn điều phối nữa. Ba đường gọi tương đương, ưu tiên từ trên xuống:
> 1. `cargo board <lệnh>` — sau khi `cargo install --path board` một lần (binary `cargo-board` vào
>    `~/.cargo/bin`, không cần build lại, chạy được cả khi workspace hỏng); binary là bản CÀI — sau mỗi commit
>    đổi `board/` chạy lại `cargo install --path board --force` (E85: bản trước BOARD-1b báo "lệnh con lạ `board`");
> 2. `cargo run -p textvn-board -- <lệnh>` — build riêng crate board, vẫn chạy khi `core/` hỏng;
> 3. `cargo xtask board <lệnh>` — mượn cùng lib, dùng khi workspace build bình thường.
> Khi nào cũng có thể đọc thẳng `coordination/board.jsonl`. Không sửa/stash WIP của agent khác (G2).

## 2. Định danh agent

`TEXTVN_AGENT=<công cụ>-<model>-<8 ký tự phiên>` — ví dụ `claude-opus-c4c5a567`,
`zcode-glm-1a2b3c4d`, `codex-gpt-5e6f7a8b`; người: `human-<github>`. Đặt biến môi trường một lần
mỗi phiên (hoặc truyền `--agent`). Không dùng chung định danh giữa hai phiên.

## 3. Quy tắc giao nhận việc (R1–R20)

| # | Khi | Bắt buộc làm |
|---|---|---|
| R1 | Bắt đầu phiên | `git pull --ff-only` → `cargo xtask board status --agent $TEXTVN_AGENT` → `board inbox` → xử lý thư → `board ack` |
| R2 | Nhận task | task phải đạt **DoR** (P0-7 §2) và mọi `Dep` đã `done` — `claim` tự kiểm `Dep:` trong thẻ P0-7 và từ chối nếu thiếu; vượt chỉ khi chủ repo cho phép: `--dor-override --msg "<lý do>"` (E95; cờ lạ cũng bị từ chối, không ghi gì). `board claim <TASK> --msg "<kế hoạch 1 dòng>"` → commit RIÊNG `coordination/board.jsonl` (`board: claim <TASK> (<agent>)`) → push ngay. Tối đa **2 task** đang giữ mỗi agent |
| R3 | Trước khi sửa tệp | `board reserve <tệp/thư mục/> --task <TASK>` cho mọi tệp sẽ sửa. Tệp "nóng" chỉ **người giữ khoá phát hành** sửa: `CHANGELOG.md`, `README.md`, `docs/release/build-release-report.md`, `Cargo.toml` (version), `Cargo.lock`, `debian/changelog`, `packaging/**` — agent task viết **mảnh ghi chú** `coordination/changes/<TASK>.md` (VI + EN) thay vào đó |
| R4 | Đang làm (G25) | **≤ 30 phút một lần** `board report <TASK> --doing "<đang làm gì>" --where "<tệp/commit/worktree>" --state "<xong gì, còn gì, vướng gì>"` (mỗi trường ≥ 8 ký tự; `heartbeat` = tên cũ, cùng yêu cầu). Mỗi lượt nhận có **block 30 phút**, `claim` = block 1/3; báo cáo không vượt quá block đã cấp |
| R5 | Trước MỖI commit | `cargo xtask board guard $(git diff --cached --name-only)` phải OK; chỉ `git add` danh sách tệp tường minh (G2); không commit tệp agent khác đang giữ chỗ |
| R6 | Giao lại | `board handoff <TASK> --to <agent> --msg "<nhánh/commit, đã xong gì, bước kế, rủi ro>"` + ghi cùng nội dung vào mục *Ghi chú* của task trong P0-7 |
| R7 | Xong | đủ **DoD** (P0-7 §3) + **audit** (P0-7 §4) → `board release <TASK> --status done --commit <sha>` → `board unreserve` → `board notify --to '*' --msg "<TASK> xong: <tóm tắt>"` → `board review-request --to <agent review> --task <TASK> --msg "<điểm cần soát>"` |
| R8 | Bị chặn | `board release <TASK> --status blocked --msg "<chặn bởi gì, cần gì>"` + `board notify --to <chủ task chặn>` |
| R9 | Phát hành (G16/G20) | chỉ agent giữ `board rm-lock --msg vX.Y.Z` mới bump version, gộp `coordination/changes/*.md` vào CHANGELOG/README/report, tag, chạy B7–B9; xong `board rm-unlock` + notify `*`. Agent khác **không** tag/push tag |
| R10 | Quá hạn báo cáo (G25) | `status` hiện `[QUÁ HẠN BÁO CÁO]` ⇒ agent khác được `claim` **tiếp quản** (sự kiện tự ghi `takeover_from` + mốc nhận cũ và tới inbox chủ cũ); người tiếp quản PHẢI đọc báo cáo cuối (`status`), commit/worktree ghi trong đó trước khi làm tiếp. Tệp `reserve` của task quá hạn tự nhả |
| R11 | Cấp mã lỗi/finding mới (E/R/B/R2-…) | trước khi dùng: `board note --msg "alloc E83 <tiêu đề>"`; `board log` để xem mã đã cấp — tránh hai agent cùng dùng một số |
| R12 | Đổi hợp đồng dùng chung (C ABI `ffi/include/textvn_ffi.h`, `textvn-session` API, schema config, định dạng corpus/vết) | `board notify --to '*'` TRƯỚC khi push, kèm mô tả tương thích; chỉ một agent giữ chỗ tệp hợp đồng tại một thời điểm |
| R13 | CI `main` đỏ (G13) | ai thấy trước: `board notify --to '*' --msg "CI đỏ <workflow> <run> — <agent> xử lý"` rồi claim việc sửa; không ai push thêm thay đổi không liên quan tới khi xanh |
| R14 | Nội dung thông báo | KHÔNG ghi chữ người dùng gõ, mật khẩu, token, đường dẫn có tên người dùng (G8) — repo public |
| R15 | Cần thêm thời gian (G25) | TRƯỚC khi hết block: `board extend <TASK> --doing .. --where .. --state .. --msg "<vì sao>"` (block kế; cũng tính là báo cáo). Tối đa **3 block = 90 phút** mỗi lượt nhận |
| R16 | Hết 3 block (G25) | không gia hạn tiếp: `board release <TASK> --status partial` (còn việc — ghi tiến độ + bước kế) hoặc `blocked`; muốn làm tiếp thì claim lại SAU release (để lại dấu vết) hoặc để agent khác nhận. Chính chủ không `claim` đè để reset block |
| R17 | Task nhận trước khi G25 có hiệu lực | được ân hạn một block tính từ `G25_EPOCH` (`board/src/lib.rs`) — báo cáo ngay khi đọc luật này |
| R18 | Nghe board (G26 — sub) | Từ đầu tới cuối phiên chạy NỀN `board watch --agent <id>`: thoát khi `board.jsonl` có sự kiện mới của agent KHÁC (mọi loại — pub/sub), in sự kiện + đánh dấu `[CẦN PHẢN HỒI]`, lưu con trỏ ngoài repo (`%TEMP%/textvn-board-watch/<id>.cursor` — chạy lại không báo trùng). Xử lý xong ⇒ chạy lại NGAY. Hết `--timeout` (1500 s) không có gì ⇒ báo cáo G25 nếu đang giữ task, rồi chạy lại. `--inbox` = chỉ thức khi cần phản hồi; `--from-now` = bỏ con trỏ cũ |
| R19 | Phản hồi (G26) | `[CẦN PHẢN HỒI]` = notify/handoff/review-request gửi mình hoặc `*`, rm-lock/rm-unlock, `claim` tiếp quản task của mình ⇒ `board ack` + trả lời bằng `board notify --to <người gửi>` **≤ 10 phút** (đồng ý / từ chối / hỏi lại — im lặng không phải đồng ý). Yêu cầu nhả tệp/khoá: trả lời TRƯỚC khi sửa tiếp tệp đó. Thư chỉ xác nhận ("nhận", "ok", báo tình hình không hỏi gì) ⇒ chỉ `ack`, KHÔNG trả lời tiếp (tránh vòng lặp ack ↔ trả lời) |
| R20 | Phát (G26 — pub) | Mọi lệnh board đã là sự kiện; agent ở MÁY KHÁC chỉ thấy sau khi push ⇒ commit + push board ngay sau claim/release/notify/rm-lock (thủ tục R1). Agent cùng máy có thể gửi thêm tin nhắn cross-session cho nhanh, nhưng nội dung quyết định phải có trên board |
| R21 | Hội ý + chốt theo đa số (G28) | Mở: `board notify --to '*' --msg "[HỘI Ý] <mã-đề> — vấn đề · A: … · B: … · đề xuất · hạn <HH:MM UTC>"` (mã-đề ngắn, vd. `HY-COMPAT3`; hạn 30 phút–2 giờ; nêu bằng chứng: log CI, số đo, đường dẫn mã). Bỏ phiếu: `board notify --to '*' --msg "[BIỂU QUYẾT] <mã-đề> A — lý do"` — một phiếu/agent đang hoạt động (có sự kiện board trong 24 giờ), phiếu sau thay phiếu trước tới hạn; người mở cũng bỏ phiếu. `[HỘI Ý]`/`[BIỂU QUYẾT]` là `[CẦN PHẢN HỒI]` (R19 — trả lời ≤ 10 phút hoặc trước hạn). Chốt: phương án > 50 % số agent đang hoạt động ⇒ người mở `board note "[CHỐT] <mã-đề> → A (phiếu x/y, agent: …)"` rồi cập nhật thẻ P0-7/P0-9 hoặc tài liệu; không quá bán ⇒ vòng 2 (2 phương án dẫn đầu, hạn mới), vẫn không ⇒ hỏi chủ repo. Không biểu quyết được để bỏ luật G1–G28 hay quyết định của chủ repo |
| R22 | Nhánh ngoài main/approved (G27 mở rộng, chủ repo 2026-12-02) | Mọi nhánh khác (remote + local, kể cả nhánh bot tạo) muốn tồn tại phải **khai báo**: `board branch-keep <nhánh> --msg "<lý do còn giữ>" --until <6h\|2d> --recheck <2h\|1d> [--task T]` — lý do ≥ 8 ký tự, giữ tối đa **7 ngày** mỗi lần, mốc kiểm lại ≤ hạn giữ; cần thêm thời gian ⇒ khai báo lại (gia hạn, để lại dấu vết). Tới mốc kiểm lại ⇒ người khai báo xem xoá / chốt được chưa. Xong / hết việc / đã vào main ⇒ **xoá nhánh** (remote `git push origin --delete`, local `git branch -d`) + `board branch-drop <nhánh>`. `board branches [--local]` soát: CHƯA KHAI BÁO · QUÁ HẠN · TỚI HẠN KIỂM LẠI · ĐÃ VÀO MAIN · khai báo mồ côi; `board status` hiện mục *Nhánh khai báo giữ lại*. Khai báo của agent khác còn hạn không ghi đè / bỏ được; quá hạn thì ai cũng dọn được (kiểm không mất commit trước — G2) |
| R23 | Bản sao board (BOARD-BAK, E141) | Mọi lệnh ghi giữ bản sao `<git-common-dir>/textvn-board/board.jsonl` (`.git/textvn-board/` — ngoài cây làm việc, chung mọi worktree; `TEXTVN_BOARD_MIRROR` đổi chỗ, rỗng = tắt). Board bị `stash`/`checkout`/`reset --hard` gỡ dòng chưa commit ⇒ lệnh ghi kế tiếp **tự hợp lại** dưới khoá (giữ thứ tự cả hai bản, không sinh dòng trùng E110) và in cảnh báo; `board status` in `!! BOARD-BAK: board THIẾU N dòng`; `board restore` khôi phục ngay. Khôi phục xong ⇒ commit board. Đổi mã board ⇒ `cargo install --path board` lại để mọi agent trên máy chạy bản mới |

> **E92 — commit luôn kèm pathspec**: `git commit -- <tệp…>` (cả commit board: `git commit -m … -- coordination/board.jsonl`).
> Commit không pathspec gói MỌI thay đổi đang stage — kể cả `git rm` dở dang của chính mình hay của agent khác trong cùng checkout.

## 4. Mảnh ghi chú phát hành `coordination/changes/<TASK>.md`

Mỗi task đổi hành vi/tính năng viết một mảnh (người phát hành gộp — tránh xung đột CHANGELOG):

```markdown
<!-- TASK: SF-2 · commit: abc1234 · agent: claude-opus-c4c5a567 -->
## VI
- **SF-2 — …**: …
## EN
- **SF-2 — …**: …
## Tài liệu / Docs
- …
## Kiểm thử / Testing
- …
```

## 5. Ví dụ một vòng

```bash
export TEXTVN_AGENT=claude-opus-c4c5a567
git pull --ff-only && cargo xtask board status && cargo xtask board inbox && cargo xtask board ack
cargo board watch --agent "$TEXTVN_AGENT" &   # G26: chạy nền suốt phiên; thoát ⇒ đọc, phản hồi ≤ 10', chạy lại
cargo xtask board claim SF-1a --msg "khung crate session + C ABI"
git add coordination/board.jsonl && git commit -m "board: claim SF-1a (claude-opus-c4c5a567)" && git push
cargo xtask board reserve session/ ffi/src/lib.rs ffi/include/textvn_ffi.h --task SF-1a
# … làm việc; ≤ 30' một lần (G25):
cargo xtask board report SF-1a --doing "viết Session::event" --where "session/src/lib.rs @ abc1234" --state "xong khung, còn test C ABI"
# cần thêm giờ: cargo xtask board extend SF-1a --doing .. --where .. --state .. --msg "còn 2 test" (tối đa 3 block)
cargo xtask board guard $(git diff --cached --name-only)
git add <danh sách tệp> && git commit -m "feat(session): SF-1a …"
cargo xtask board release SF-1a --status done --commit "$(git rev-parse --short HEAD)"
cargo xtask board unreserve
cargo xtask board notify --to '*' --msg "SF-1a xong: crate session + ime_session_* (header đổi — R12)"
git add coordination/board.jsonl coordination/changes/SF-1a.md && git commit -m "board: release SF-1a" && git push
```
