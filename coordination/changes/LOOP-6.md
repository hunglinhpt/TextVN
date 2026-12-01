# LOOP-6 — Đủ baseline mọi target (thêm baseline-aarch64-pc-windows-msvc từ CI thật)

## Tiếng Việt

LOOP-6 yêu cầu baseline theo target + so trước/sau mỗi PR trên CI ARM/x86. Đã có sẵn:
job `perf` của `ci-shared.yml` (A/B trên cùng runner với merge-base, fail khi p50 hồi quy >10%)
và các baseline `perf/baseline-{win, x86_64-linux, aarch64-linux}.json`. Còn thiếu đúng một
baseline cho runner `windows-11-arm`.

Bổ sung `perf/baseline-aarch64-pc-windows-msvc.json` — số thật đo trên runner CI
(run 46569840619, job "Windows ARM64 native", artifact `baseline-aarch64-windows`,
provenance `run` + `triple` bắt buộc theo R2-176). Preflight bước 17 chọn đúng baseline này
trên máy ARM Windows; `bench check` từ chối đúng khi host không khớp arch (đã kiểm chứng:
trên host x64 từ chối với thông báo đúng).

Số chính (ARM64 Windows): `ime_key` p50 637 ns / p99 650 ns; `session_event` p50 5,6 µs;
KSR-oracle 7% (687/9469 phím), invariant_breaks=0, diverged=0.

## English

LOOP-6 requires per-target baselines + before/after comparison on CI ARM/x86. Already present:
the `perf` job in `ci-shared.yml` (A/B on the same runner against the merge-base, failing when
p50 regresses >10%) and the baselines `perf/baseline-{win, x86_64-linux, aarch64-linux}.json`.
Exactly one baseline was missing: the `windows-11-arm` runner.

Added `perf/baseline-aarch64-pc-windows-msvc.json` — real numbers measured on the CI runner
(run 46569840619, job "Windows ARM64 native", artifact `baseline-aarch64-windows`, with mandatory
`run` + `triple` provenance per R2-176). Preflight step 17 now picks this baseline on ARM Windows
hosts; `bench check` correctly refuses cross-arch comparison (verified: on an x64 host it rejects
with the right message).

Key numbers (ARM64 Windows): `ime_key` p50 637 ns / p99 650 ns; `session_event` p50 5.6 µs;
KSR-oracle 7% (687/9469 keys), invariant_breaks=0, diverged=0.
