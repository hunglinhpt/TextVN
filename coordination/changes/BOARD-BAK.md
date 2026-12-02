# BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard)

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-02 · Mã lỗi / Error code: **E141** (lần 3 / 3rd occurrence)

## VI

**Vấn đề**: `coordination/board.jsonl` là tệp chỉ-ghi-thêm CHƯA commit trong checkout dùng chung `D:/AppAI/TextVN`. Ba lần
trong một ngày, `git stash` / `checkout` / `reset --hard` của một agent làm việc trên nhánh riêng trong checkout đó đã gỡ
các dòng sự kiện chưa commit (lần 3, 13:43Z: `checkout main` + `reset --hard origin/main` — mất mọi sự kiện 09:36–13:43Z,
không stash nào giữ). Luật "không stash/checkout/reset trong checkout dùng chung" không đủ.

**Sửa (`board/src/lib.rs`, chỉ `std`)**:
- Mọi lệnh ghi (`append`) giữ **bản sao** `<git-common-dir>/textvn-board/board.jsonl` — nằm trong `.git`, ngoài cây làm
  việc ⇒ stash/checkout/reset của BẤT KỲ worktree nào không đụng tới; mọi worktree dùng chung một bản.
  `TEXTVN_BOARD_MIRROR` đổi chỗ (rỗng = tắt); đặt `TEXTVN_BOARD` (board khác/test) ⇒ tắt.
- Dưới khoá ghi của board (rồi khoá bản sao — luôn cùng thứ tự), `merge_mirror` hợp lại dòng bản sao có mà board thiếu,
  **giữ thứ tự cả hai**: dòng mất đứng sau dòng gần nhất phía trước nó mà board còn giữ ⇒ so với bản đã commit vẫn chỉ là
  nối thêm; không sinh dòng trùng (E110). Không thiếu ⇒ không ghi lại tệp.
- `board status` in `!! BOARD-BAK: board THIẾU N dòng`; lệnh mới `board restore` khôi phục ngay + làm mới bản sao.
- Windows: board mở ghi thường (không `append(true)` — thiếu FILE_WRITE_DATA nên `set_len` bị từ chối), seek cuối rồi ghi.
- Bản sao hỏng / không mở được ⇒ chỉ cảnh báo, sự kiện vẫn ghi vào board như trước.

**Kiểm (P/N/B)**: `board_bak_duong_khoi_phuc_dong_bi_reset_go_dung_thu_tu`, `board_bak_am_khong_thieu_dong_thi_giu_nguyen_tung_byte`,
`board_bak_bien_tep_rong_dau_tep_trung_dong_va_crlf`, `board_bak_io_pnb_append_tu_khoi_phuc_va_ban_sao_la_tap_cha` (I/O thật:
ghi → gỡ dòng → ghi tiếp tự khôi phục; không bản sao; bản sao không mở được). Chạy thật trên checkout dùng chung: bản sao
khởi tạo trùng từng byte (1681+ dòng). **Tài liệu**: R23 (`coordination/README.md`), E141 (`project-common-errors.md`),
`regression-index.md`.

**Sau khi vào main**: `cargo install --path board` trên máy dùng chung để mọi agent chạy bản có bản sao.

## EN

**Problem**: `coordination/board.jsonl` is an append-only, UNCOMMITTED file in the shared checkout `D:/AppAI/TextVN`. Three
times in one day an agent working on its own branch in that checkout ran `git stash` / `checkout` / `reset --hard`, which
removed uncommitted event lines (3rd time, 13:43Z: `checkout main` + `reset --hard origin/main` lost every event from
09:36 to 13:43Z, with no stash holding them). The rule "no stash/checkout/reset in the shared checkout" was not enough.

**Fix (`board/src/lib.rs`, `std` only)**:
- Every write (`append`) keeps a **mirror** at `<git-common-dir>/textvn-board/board.jsonl`. It lives inside `.git`, outside
  the working tree, so stash/checkout/reset in ANY worktree never touch it, and all worktrees share one copy.
  `TEXTVN_BOARD_MIRROR` moves it (empty = off); setting `TEXTVN_BOARD` (another board / tests) turns it off.
- Under the board's write lock (then the mirror lock, always in that order), `merge_mirror` puts back the lines the mirror
  has and the board lost, **keeping both orders**: a lost line goes right after the nearest earlier line the board still
  has. Compared to the committed board the result is still append-only, and it never creates duplicate lines (E110). When
  nothing is missing, the file is not rewritten.
- `board status` prints `!! BOARD-BAK: board THIẾU N dòng` ("board is missing N lines"); the new `board restore` command
  restores right away and refreshes the mirror.
- Windows: the board is opened for normal writing, not `append(true)`, because append mode lacks FILE_WRITE_DATA and
  `set_len` is refused. Each write seeks to the end first.
- If the mirror is broken or cannot be opened, the board only prints a warning and still writes the event as before.

**Testing (P/N/B)**:
- Unit tests:
  - `board_bak_duong_khoi_phuc_dong_bi_reset_go_dung_thu_tu`
  - `board_bak_am_khong_thieu_dong_thi_giu_nguyen_tung_byte`
  - `board_bak_bien_tep_rong_dau_tep_trung_dong_va_crlf`
- I/O test `board_bak_io_pnb_append_tu_khoi_phuc_va_ban_sao_la_tap_cha`, with real files:
  - write, remove lines, write again, and check the lines come back;
  - no mirror;
  - a mirror that cannot be opened.
- Real run on the shared checkout: the mirror was seeded byte-identical (1681+ lines).

**Docs**: R23 (`coordination/README.md`), E141 (`project-common-errors.md`), `regression-index.md`.

**After merge**: run `cargo install --path board` on the shared machine so every agent runs the version that keeps the
mirror.
