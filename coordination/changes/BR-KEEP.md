# BR-KEEP — Khai báo giữ nhánh trên board / Declaring kept branches on the board

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-02 · Luật / Rule: G27 mở rộng (chủ repo) · coordination R22 · Bối cảnh / Context: E139

## VI

**Yêu cầu chủ repo (2026-12-02)**: mọi nhánh ngoài `main` và `approved` khi đã xong / không còn hoạt động phải dọn; nhánh
nào muốn tồn tại thêm thì — như worktree / tệp giữ chỗ — phải khai báo **lý do**, **còn giữ bao lâu**, và **lúc nào kiểm
lại** để xoá / chốt xong. Bối cảnh: 26 nhánh mồ côi `perf/baseline-auto-*` do workflow AUTOBASE để lại (E139), cộng
`rsi6-part1`, `vibe/kde-wayland` đã vào main mà còn nằm đó.

**Thêm vào `board` (crate chỉ `std`, một nguồn — G22)**:
- `board branch-keep <nhánh> --msg "<lý do>" --until <30m|6h|2d> --recheck <…> [--task T]` — lý do ≥ 8 ký tự; giữ tối đa
  7 ngày mỗi lần (`BRANCH_KEEP_MAX_SECS`); mốc kiểm lại ≤ hạn giữ; `main`/`approved` bị từ chối (không cần khai báo);
  khai báo của agent khác còn hạn không ghi đè được; chính mình khai báo lại = gia hạn (để lại dấu vết).
- `board branch-drop <nhánh>` — bỏ khai báo (chỉ người khai báo khi còn hạn; quá hạn thì ai cũng dọn được).
- `board branches [--local] [--no-fetch]` — soát mọi nhánh: CHƯA KHAI BÁO · QUÁ HẠN · TỚI HẠN KIỂM LẠI · ĐÃ VÀO MAIN ·
  đang checkout ở worktree (nhánh mới 0 commit không bị gợi ý xoá) · khai báo mồ côi. Chỉ ĐỌC + gợi ý — không tự xoá.
- `board status` thêm mục *Nhánh khai báo giữ lại* với cờ `[TỚI HẠN KIỂM LẠI]` / `[QUÁ HẠN]`.
- Hàm thuần `parse_span`, `branch_verdict` + test dương/âm/biên (`g27_parse_span_pnb`, `g27_branch_keep_validate_pnb`,
  `g27_branch_verdict_and_drop_pnb`).

**Tài liệu**: `coordination/README.md` R22, `AGENTS.md` G27 mục (5), `docs/00-WORKFLOW.md` G27 + v2.15.

## EN

**Owner request (2026-12-02)**: every branch other than `main` and `approved` must be cleaned up once it is finished or
inactive; a branch that needs to stay longer must, like worktrees and file reservations, declare a **reason**, **how long
it stays**, and **when it will be rechecked** for deletion or completion. Context: 26 orphan `perf/baseline-auto-*`
branches left by the AUTOBASE workflow (E139), plus `rsi6-part1` and `vibe/kde-wayland`, already merged but still there.

**Added to `board` (std-only crate, one source — G22)**:
- `board branch-keep <branch> --msg "<reason>" --until <30m|6h|2d> --recheck <…> [--task T]` — reason ≥ 8 characters;
  at most 7 days per declaration (`BRANCH_KEEP_MAX_SECS`); recheck ≤ until; `main`/`approved` are refused (no
  declaration needed); another agent's live declaration cannot be overwritten; declaring again yourself = renewal (leaves
  a trail).
- `board branch-drop <branch>` — ends a declaration (only its owner while it is live; anyone once it has expired).
- `board branches [--local] [--no-fetch]` — audits every branch: UNDECLARED · EXPIRED · RECHECK DUE · MERGED INTO MAIN ·
  checked out in a worktree (a brand-new branch with 0 commits is not suggested for deletion) · orphan declarations.
  Read-only with suggestions — it never deletes anything itself.
- `board status` gains a *Kept branches* section with `[RECHECK DUE]` / `[EXPIRED]` flags.
- Pure functions `parse_span`, `branch_verdict` with positive/negative/boundary tests (`g27_parse_span_pnb`,
  `g27_branch_keep_validate_pnb`, `g27_branch_verdict_and_drop_pnb`).

**Docs**: `coordination/README.md` R22, `AGENTS.md` G27 item (5), `docs/00-WORKFLOW.md` G27 + v2.15.
