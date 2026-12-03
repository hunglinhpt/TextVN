# PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms)

Thêm gate TUYỆT ĐỐI vào `tools/bench` (`check_session_budget`): `session_event` (sự kiện phím OS ⇒
commands của session — phần TextVN đầu-cuối, đã gồm cả chi phí ABI) phải có **p99 ≤ 1 ms**
(`SESSION_EVENT_P99_ABS_NS = 1_000_000 ns`), gate chạy trên mọi target/CI kể cả khi baseline tĩnh
không có mẫu (không phụ thuộc máy). Giữ nguyên gate tương đối P0-6 §9 (≤ ime_key p99 + 10 µs).

Đo local (Windows, bản này): `ime_key` p50 362 ns / p99 487 ns; `session_event` p50 975 ns / **p99 1325 ns**
— cách ngân sách 1 ms hơn 750×. Trace chỉ ghi mốc thời gian (Instant), không nội dung gõ (G8).

## EN

PERF-3: absolute end-to-end budget for the TextVN portion (OS key event ⇒ session commands) added to
`tools/bench`: `session_event` p99 ≤ 1 ms (`SESSION_EVENT_P99_ABS_NS`), enforced on every target/CI
run, independent of machine-specific baselines. The relative P0-6 §9 gate (≤ ime_key p99 + 10 µs) is
kept. Local measurement: session_event p50 975 ns / p99 1325 ns. Timings only — no keystroke content
is ever recorded (G8).

## Review round 2 (CHAN-1 + CHAN-2)

- CHAN-1 (QA-PNB/E94): thêm test `session_event_ngan_sach_tuyet_doi_perf3` — budget_ns của
  `session_event` = 1 ms; đúng mép 1_000_000 ns ⇒ xanh, vượt 1 ns ⇒ đúng 1 lỗi chứa "PERF-3";
  thiếu measurement session_event ⇒ không kiểm (âm). `budget_ns()` map thêm `session_event`.
- CHAN-2: thêm subcommand `textvn-bench abs --iters 2000` (chỉ kiểm ngân sách TUYỆT ĐỐI, exit code)
  và job CHẶN `perf-3-abs` (không continue-on-error) vào cả `ci-linux.yml`, `ci-macos.yml`,
  `ci-windows.yml` — gate chạy thật trên cả 3 OS, không chỉ cảnh báo Windows như job perf cũ.
  Local: `abs --iters 500` exit 0, session_event p99 1012 ns.
