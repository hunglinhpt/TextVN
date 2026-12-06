# ERR-ISSUES — Mỗi lỗi mới có một GitHub Issue / Every new bug gets a GitHub Issue

Agent: claude-opus-c4c5a567 · Yêu cầu của chủ repo 2026-12-06 · Ngày / Date: 2026-12-06

## VI

**Yêu cầu (nguyên văn, rút gọn):** mỗi bug phát hiện được cần ghi thành issue trên GitHub để quản lý trạng thái và tiến độ, và
lưu ánh xạ xuống sổ lỗi chung; chỉ làm cho **lỗi mới**, lỗi cũ không cần.

**Cách làm từ giờ**

1. Phát hiện lỗi ⇒ xin mã (`board note "alloc E…"`) ⇒ mở issue ngay:
   `gh issue create --label bug --title "[E165] <hiện tượng>" --body-file …` (thân bài: Hiện tượng · Nguyên nhân · Cách sửa ·
   Tiến độ dạng checklist).
2. Thêm dòng `mã<TAB>số-issue` vào `docs/specs/error-issues.tsv`.
3. PR sửa lỗi ghi `Fixes #N` ⇒ gộp PR là issue tự đóng; còn dở thì issue mở, checklist cho biết đang ở đâu.
4. Gate `cargo xtask regression-index` (trong `preflight`) báo đỏ nếu một mã **mới** chưa có dòng ánh xạ. Mã có trước quy tắc
   (312 mã, đóng băng ở `data/hygiene/error_codes_before_issues.txt`) được miễn, không truy bổ.

**Đã làm:** gate + 3 test (dương: mã mới có issue, mã cũ miễn, dòng của mã chưa gộp được chấp nhận; âm: thiếu dòng, dòng sai
định dạng, trùng mã; biên: rỗng, `#323`, dòng thừa cho mã cũ) và đột biến thật (bỏ `E164` khỏi danh sách miễn ⇒ đỏ, báo đúng lệnh
`gh issue create`); luật ghi vào `AGENTS.md` (G3/G4), `docs/00-WORKFLOW.md` (G3), mục 0 của `project-common-errors.md` và
đầu `win-test-common-errors.md`; mã đầu tiên theo quy tắc: **E165 → issue #323** (mở, PR #321 `Fixes #323`).

Ghi chú: issue #324 (E164, đóng, nhãn `lịch sử lỗi`) được tạo ngay trước khi chủ repo nói lỗi cũ không cần; để nguyên, không ánh xạ.

## EN

Per the repo owner (2026-12-06): every newly found bug gets a GitHub issue (status and progress live there) and the mapping
is stored in the common error registry; old bugs are not back-filled. New bugs: allocate a code, open the issue
(`gh issue create --label bug --title "[E165] …"`), add `code<TAB>issue` to `docs/specs/error-issues.tsv`, and let the fix PR say
`Fixes #N`. The `regression-index` gate (part of `preflight`) fails when a **new** code has no mapping; the 312 codes that
existed before the rule are frozen in `data/hygiene/error_codes_before_issues.txt` and exempt. First code under the rule:
E165 → issue #323.
