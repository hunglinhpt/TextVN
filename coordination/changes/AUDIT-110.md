# AUDIT-110 — rà soát cuốn chiếu trước bản cuối 0.2.110

Agent: claude-opus-7e41b2d9 · 2026-12-05 · nhánh `claude/audit110` · phát hành 0.2.110

## Yêu cầu (chủ repo, 2026-12-05)

1. "tiếp tục rà soát audit chi tiết sâu fix mọi bug, vấn đề còn sót lại cuốn chiếu cho tới khi xong thì phát hành bản
   release cuối".
2. "Đã có rất nhiều thay đổi nên cũng cần rà soát lại bộ diagnostic troubleshooting xem đã đủ sâu và valid để đảm bảo
   đầy đủ thông tin chưa".

## Phát hiện và xử lý

| Mã | Phát hiện | Xử lý | Bằng chứng |
|---|---|---|---|
| E163 | **Mặc định của công ty (`policy.defaults`, tính năng doanh nghiệp 0.2.109) không bao giờ áp trên Windows và macOS** — khay và app macOS ghi lại toàn bộ cấu hình ở mỗi lần lưu (và lần chạy đầu, `config init` của bộ cài) | Một nguồn `SettingsDoc::apply_changes` (chỉ ghi lá đổi); khay dùng trực tiếp, macOS qua C ABI `ime_config_write_changes`; `config init` chỉ ghi `config_version`; hướng dẫn doanh nghiệp ghi cách xử lý máy cũ | `audit110_mac_dinh_cong_ty_van_ap_sau_khi_luu` (qua đường lưu thật + gộp chính sách), `audit110_khay_chi_ghi_muc_doi`, ABI P/N, XCTest `ConfigWriteChangesTests` |
| E146 | Kiểm thử Linux đỏ chập chờn 4 lần / 4 distro. Sổ lỗi quy cho dịch vụ portal — **sai**: dòng portal có cả trong lần chạy xanh. Mọi ca đỏ là tính năng bật bằng cách ghi lại `config.json`/`state.json` | Dấu tệp so thêm inode + ctime (test biên ép trùng mtime + kích thước); một dòng log mỗi lần nạp cấu hình; script kiểm gói in `textvn.log` khi đỏ | `test_compose.c` (E146 biên/âm); lần lặp sau có bằng chứng trong log CI |
| DIAG-110 | Gói chẩn đoán thiếu chính sách doanh nghiệp, thiếu thông tin màn hình/DPI; báo cáo macOS chỉ có phiên bản + xung đột + đuôi log; `W_POLICY_INVALID` không có trong TROUBLESHOOTING | ZIP thêm `policy.json` (đã ẩn nội dung công ty) + màn hình; `doctor` in dòng màn hình ("KHÁC TỈ LỆ"); macOS lấy tóm tắt chung từ lõi (`ime_diag_summary_json`); gate mã chẩn đoán ↔ TROUBLESHOOTING VI/EN | `diag110_*` (cli, config, ffi), XCTest `DiagSummaryTests`; chạy thật: `2 · chính 200 % 2880×1800 · 100 % 1920×1080 · KHÁC TỈ LỆ` |
| G22 | 14 nhãn Bảng điều khiển chép tay ở 4 tệp (Win32/SwiftUI/GTK4/GTK3); 684 chữ giao diện tiếng Việt viết cứng còn lại | 14 nhãn chuyển vào `data/ui/strings.toml` (hằng sinh 3 OS, `check-ui` 0 bản chép); gate bánh cóc `ui-literals` (chỉ được giảm) | `check-ui`, `audit110_dem_chuoi_viet_cung`, `audit110_banh_coc_chi_duoc_giam` |
| PERF | Mốc hiệu năng Windows là số đo tay "local-dev" chưa từng lấy từ CI; mốc Linux từ thời 0.2.98 (Dream RSI 395 lượt nhận so với 549 hiện tại) ⇒ gate mất tác dụng; workflow đồng bộ mốc bỏ sót Windows x64 | Mốc 5 nền tảng lấy từ CI run 47523734208 / 47523734215; `perf-baseline-sync` thêm Windows x64 | `textvn-bench check` PASS với mốc mới |
| E164 | Gate hiệu năng đỏ trên mọi máy aarch64 ("không có trong baseline") sau khi áp baseline do `perf-baseline-sync` đề xuất — bộ đọc chỉ hiểu JSON một dòng; mốc ARM lấy từ một lần chạy máy nhanh ⇒ hồi quy giả +65 % | `compact_json` chuẩn hoá baseline khi đọc; mốc ARM = max(cũ, mới) | `e164_baseline_nhieu_dong_doc_duoc`; PR #40 56/56 |
| QA-107 #2 | Nhánh bảng emoji nhẹ 8×5 của khay không còn đường gọi | Bỏ tham số chết; `open()` chỉ còn cho test | 116/116 test khay |
| STORE | Ảnh listing Store trong repo là giao diện cũ nhiều bản | Ảnh mới 1920×1080 từ ảnh chụp hiện tại; `doc-images.ps1` dựng lại mỗi lần | S4 ≥ 1366×768 |

Quét thêm: không còn `TODO`/`FIXME`/`unimplemented!` trong mã chạy thật; mọi mã chẩn đoán có hướng dẫn; `--ui-snapshot`
trả mã thoát 2170 sau khi chụp đủ ảnh — mã của TextVN trả 0 (đã kiểm), chỉ xảy ra sau khi tiến trình dùng D2D trên máy có
phần mềm diệt virus can thiệp, không phải đường chạy của người dùng.

## Review G29 (tự review, 9 nhóm)

| Nhóm | Kết luận | Bằng chứng |
|---|---|---|
| Nghiệp vụ | Đạt | E163 kiểm qua đường lưu thật của UI + gộp chính sách; mặc định công ty áp cho mục người dùng chưa đổi |
| Đúng / bền | Đạt | Ghi chỉ khoá đổi giữ khoá riêng OS, tệp hỏng sao lưu `.bak` như cũ, giá trị sai ⇒ không ghi, tệp giữ nguyên |
| UI | Đạt | Nhãn đổi nguồn nhưng chữ y hệt (`check-ui` so từng chuỗi); không đổi bố cục. macOS/GTK kiểm bằng CI |
| UX | Đạt | Người dùng không thấy khác biệt; quản trị viên được mặc định công ty đúng như tài liệu |
| Hiệu năng | Đạt | Không trên đường phím; lưu cấu hình đọc tệp một lần như cũ |
| Bảo mật / G8 | Đạt | Gói chẩn đoán ẩn gõ tắt/từ điển/emoji của công ty; log nạp cấu hình chỉ có kích thước/inode/mtime |
| Test | Đạt | Mỗi lỗi có test P/N/B; preflight 39 bước |
| Mã | Đạt | Một nguồn Rust cho ghi cấu hình + tóm tắt chẩn đoán (G22); clippy `-D warnings` Windows + Linux |
| Tài liệu | Đạt | TROUBLESHOOTING VI/EN, hướng dẫn doanh nghiệp VI/EN, sổ lỗi E146/E163 |

Giới hạn còn lại (không chặn): nút **Mặc định** ghi lại giá trị mặc định của sản phẩm cho các mục người dùng từng đổi, nên
mặc định công ty không áp lại cho các mục đó sau khi bấm (muốn chắc chắn: dùng `locked`); 684 chữ giao diện viết cứng
còn chờ chuyển dần (gate chỉ cho giảm); ảnh Store mới cần chủ repo tải lên Partner Center.

## EN

Rolling audit before the final 0.2.110 release. Main finding E163: company defaults (0.2.109 enterprise policy) never
applied on Windows/macOS because both UIs rewrote the whole configuration on every save — fixed with one Rust writer
that stores only changed keys (tray directly, macOS via C ABI). Also: E146 Linux flake re-diagnosed (portal line is noise;
config reload hardened with inode/ctime + logging), diagnostic bundle extended (policy, monitors/DPI, macOS report from
the shared core, code↔doc gate), 14 Control Panel labels single-sourced plus a ratchet for the remaining hardcoded UI
strings, CI-measured performance baselines, dead code removed, Store screenshot refreshed.
