# AUTOBASE — Tự động đồng bộ perf baseline từ CI (VI)

Vấn đề: LOOP-6 phải tự tay tải artifact run 46569840619 về `perf/baseline-aarch64-pc-windows-msvc.json`.
Giải pháp: workflow `perf-baseline-sync.yml` (main `1f308534`) chạy sau ci-linux/ci-windows xanh
hoặc mỗi 6 h: tải artifact `baseline-*` của run xanh gần nhất, so sánh với `perf/baseline-*.json`,
khác thì cập nhật `provenance.run` + commit nhánh `perf/baseline-auto-*` + mở PR tự động.
Kiểm chứng: dispatch run 46652917451 xanh (baseline đã mới nhất → không làm gì, đúng thiết kế).
Bài học: workflow mới debug bằng actionlint — lỗi block scalar của `git commit -m` nhiều dòng
khiến GitHub báo "workflow file issue" không rõ nguyên nhân.

# AUTOBASE — Automatic perf baseline sync from CI (EN)

Problem: LOOP-6 had to manually download artifact of run 46569840619 into
`perf/baseline-aarch64-pc-windows-msvc.json`.
Solution: workflow `perf-baseline-sync.yml` (main `1f308534`) runs after green ci-linux/ci-windows
or every 6 h: downloads the latest green run's `baseline-*` artifacts, compares with
`perf/baseline-*.json`, and if different updates `provenance.run` + commits to branch
`perf/baseline-auto-*` + opens an automatic PR.
Verified: dispatch run 46652917451 green (baseline already up to date → no-op, as designed).
Lesson: debug new workflows with actionlint — a multi-line `git commit -m` block-scalar mistake
makes GitHub report a vague "workflow file issue".
