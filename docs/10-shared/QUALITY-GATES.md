# QUALITY GATES — DoR · DoD · Review chuyên gia · Audit phát hành (G29)

> **Nguồn sự thật duy nhất** cho tiêu chuẩn chất lượng của MỌI task, review, audit và bản phát hành
> TextVN (chủ repo yêu cầu 2026-12-04, sau bản 0.2.105: *"chất lượng review tương đối tệ, cần build
> lại checklist review audit, dor, dod,.. với tiêu chuẩn cao nhất có thể — đầy đủ nghiệp vụ,
> performance, ui, ux… như review expert"*). Các mục DoR/DoD/audit cũ (`P0-7 §2–§4`,
> `01-AGENT-HANDBOOK §4–§5`, `00-WORKFLOW §8`) vẫn áp dụng; tệp này **bổ sung và có ưu tiên cao
> hơn** khi hai bên khác nhau.

## 0. Vì sao có tệp này — bài học 0.2.105 (QA-106, E147–E150)

Bản 0.2.105 qua đủ CI 8/8, review "DUYỆT" nhiều vòng, vẫn lọt **8 lỗi người dùng thấy ngay khi mở
app**: nút "Gõ tắt & Từ điển" mất chữ `&`; hàng nút lệch, có lỗ hổng; cửa sổ "Gõ tắt & Từ điển"
trống (không tab, không nội dung); ô "Gợi ý emoji khi gõ :" bị che; menu khay có 2 mục emoji; Bảng
Emoji chậm; khung chi tiết cắt chữ; bảng gợi ý `:` không theo kịp chữ gõ nhanh và treo sau khi chọn.

| Nguyên nhân gốc của review | Luật mới chặn |
|---|---|
| Review đọc diff + nhìn CI xanh, **không ai mở app nhìn** | R-UI-1: thay đổi UI ⇒ bằng chứng ảnh chụp + cây trợ năng bắt buộc (§3.3, §5) |
| Không đối chiếu từng yêu cầu của chủ repo với hành vi thật | R-BIZ-1: ma trận truy vết yêu cầu → mã → test → bằng chứng (§3.1) |
| Test chỉ kiểm hàm thuần, không kiểm bố cục/hiển thị/vòng đời cửa sổ | R-TEST-3: cổng hình học + cổng nguồn cho lớp lỗi UI (§3.7) |
| Không ngân sách hiệu năng cho UI (chỉ có cho đường phím) | R-PERF-2: ngân sách khung hình/mở cửa sổ (§3.5) |
| "Show" không đi cặp với "Hide" ở mọi đường (chuột) | R-COR-2: bảng chuyển trạng thái đủ mọi nguồn sự kiện (§3.2) |
| Review đạt vì "nội dung chính giống bản đã duyệt" | R-PROC-2: mọi commit mới review lại toàn bộ phần đổi, không thừa kế "DUYỆT" (§5) |

## 1. Thang mức độ & phán quyết

| Mức | Định nghĩa | Ví dụ | Hệ quả |
|---|---|---|---|
| **BLOCKER** | Sai nghiệp vụ, mất dữ liệu, crash/treo, rò chữ người dùng (G8), hồi quy lỗi đã sửa, UI hỏng thấy ngay (mất chữ, control không hiện, che nhau) | cửa sổ trống; bảng treo sau khi chọn | **FAIL** — không merge, không tag |
| **MAJOR** | Lệch yêu cầu/ui-spec, thiếu parity 3 OS, vượt ngân sách hiệu năng, thiếu test P/N/B cho luật mới, UX gây nhầm (2 mục cùng việc) | 2 mục emoji trong menu; rê chuột giật | **FAIL** — sửa trước merge |
| **MINOR** | Không sai nhưng kém: khoảng cách lệch vài px, tên biến/ghi chú sai, tài liệu thiếu một ý | căn lề lệch 2 px | Sửa trong cùng PR, hoặc thẻ mới có hạn ≤ 1 bản |
| **NIT** | Gu, đề xuất | đổi tên hàm | Tuỳ người viết |

**PASS** chỉ khi: 0 BLOCKER, 0 MAJOR, mỗi MINOR có hướng xử lý, VÀ **mọi mục checklist có bằng
chứng** (lệnh + kết quả rút gọn, đường dẫn ảnh, tên test). Mục "không áp dụng" phải ghi lý do một
dòng. Ô tick không bằng chứng = chưa kiểm.

## 2. Definition of Ready (DoR) — chỉ `board claim` khi ĐỦ

Gồm DoR `P0-7 §2`, cộng:

- [ ] **R1 Yêu cầu bằng ngôn ngữ nghiệp vụ**: mỗi ý của chủ repo viết lại thành *"Người dùng làm X ⇒
      thấy Y"* (không viết bằng tên trường cấu hình — xem memory "hỏi chủ repo bằng nghiệp vụ").
- [ ] **R2 Tiêu chí chấp nhận P/N/B**: liệt kê trước ca **dương** (đúng luồng), **âm** (không được
      xảy ra), **biên** (rỗng, tối đa, ký tự ngoài BMP, DPI 100/150/200 %, đa màn hình, gõ nhanh,
      mất focus giữa chừng, mở/đóng lặp lại).
- [ ] **R3 Phạm vi 3 OS**: bảng Windows / macOS / Linux (IBus + Fcitx5) — chỗ nào đổi, chỗ nào chỉ
      kiểm parity, chỗ nào KHÔNG áp dụng và vì sao (G22).
- [ ] **R4 Thiết kế UI có trước khi code** (task chạm UI): phác ASCII/ảnh bố cục, kích thước theo lưới
      thiết kế, nhãn lấy từ `data/ui/strings.toml`, cập nhật `docs/release/ui-spec.md` trong cùng PR.
- [ ] **R5 Ngân sách hiệu năng ghi rõ** (§3.5) cho đường bị chạm.
- [ ] **R6 Rủi ro + đường lùi**: liệt kê lớp lỗi đã gặp liên quan (`project-common-errors.md`,
      `win-test-common-errors.md`) và cách chặn; cờ tắt/khôi phục nếu là thay đổi lớn.
- [ ] **R7 Công cụ kiểm chứng sẵn**: lệnh test/bench/snapshot chạy được trên máy hoặc ghi "chỉ CI".

## 3. Checklist REVIEW CHUYÊN GIA (người viết tự chạy trước; người review chạy ĐỘC LẬP)

### 3.1 Nghiệp vụ (Business) — "làm đúng việc"

- [ ] **BIZ-1 Ma trận truy vết**: bảng `Yêu cầu (nguyên văn) | Hành vi người dùng | Mã (tệp:dòng) |
      Test | Bằng chứng` — mỗi ý của chủ repo một dòng; ý nào thiếu dòng = BLOCKER.
- [ ] **BIZ-2 Mọi luồng**: mở → dùng → huỷ → đóng → mở lại; thao tác bằng bàn phím VÀ chuột; trạng
      thái rỗng (không có mục), tối đa (danh sách dài nhất), lỗi (lưu hỏng, quyền thư mục).
- [ ] **BIZ-3 Một điểm vào cho một việc**: không hai mục menu/nút cùng làm một việc; tên mục nói đúng
      việc nó làm (E150: 2 mục emoji).
- [ ] **BIZ-4 Không hồi quy tính năng cũ**: liệt kê tính năng lân cận bị chạm và cách đã kiểm
      (Telex/VNI, gõ tắt, trợ lý, dự đoán, Math, emoji, chuyển mã).
- [ ] **BIZ-5 Cấu hình**: mặc định đồng bộ serde/`EngineOptions`/Swift/C/schema/P0-3; dữ liệu cũ của
      người dùng vẫn đọc được; ghi một lần (không ghi đôi).
- [ ] **BIZ-6 Parity 3 OS**: cùng nhãn, cùng thứ tự, cùng luật (nguồn sinh mã), khác biệt chỉ do năng
      lực OS và đã ghi ở ui-spec.
- [ ] **BIZ-7 Dream RSI (G19)**: đường accept mới có hook; savings-rate corpus ≥ baseline.

### 3.2 Đúng & bền (Correctness / Robustness)

- [ ] **COR-1 Bảng trạng thái** của mọi máy trạng thái bị chạm: mỗi trạng thái × mỗi sự kiện (phím,
      chuột, timer, mất focus, đổi app, đổi DPI, đóng cửa sổ) ⇒ trạng thái kế + lệnh phát ra.
- [ ] **COR-2 Show ⇔ Hide**: mọi đường làm hiện một UI đều có đường làm ẩn tương ứng, **ở cả session
      lẫn adapter**, kể cả đường chuột (E147). Session là nguồn trạng thái; adapter không giữ trạng
      thái nghiệp vụ riêng.
- [ ] **COR-3 Cập nhật = đo lại**: popup/danh sách đổi nội dung ⇒ đo + đổi kích thước lại; không giữ
      kích thước lần đầu (E147).
- [ ] **COR-4 Vòng đời bộ nhớ/tài nguyên**: không con trỏ tạm (`PCWSTR` từ `Vec` trong khối `{}` —
      E149), GDI/D2D/COM tạo–huỷ cân bằng, tài nguyên D2D mất thiết bị (`RECREATE_TARGET`) được tạo lại.
- [ ] **COR-5 FFI**: không panic qua FFI, bộ đệm thiếu ⇒ `IME_ERR_BUFFER`, không đổi trạng thái.
- [ ] **COR-6 Chỉ số/biên**: idx ngoài dải không làm gì (không ẩn, không chèn); chuỗi rỗng; Unicode
      ngoài BMP (cặp surrogate); số âm toạ độ đa màn hình.
- [ ] **COR-7 Đa luồng/tái nhập**: `try_borrow_mut` thay vì panic; edit session đồng bộ/bất đồng bộ
      đều đúng thứ tự.

### 3.3 Giao diện (UI — nhìn thấy)

- [ ] **UI-1 Bằng chứng ảnh** (BẮT BUỘC khi chạm UI): Windows `TextVN.exe --ui-snapshot <thư mục>`
      (Bảng điều khiển, "Gõ tắt & Từ điển" 2 tab, Bảng Emoji) ở DPI máy + ít nhất một DPI khác
      (100 % / 150 % / 200 %); CI chụp sẵn mỗi commit (`ui-snapshots-windows` của ci-windows, `scripts/ui-snapshot-ci.ps1`); macOS/Linux: ảnh từ CI hoặc máy thật. Người review **mở ảnh và nhìn**.
- [ ] **UI-2 Cây trợ năng**: `agent-desktop snapshot --window-id <id> -i` / `find --role button`
      (dev tool, `npm i -g agent-desktop`) — tên control đúng chữ hiển thị (vd `"✎  Gõ tắt & Từ
      điển..."`), control `visible`, không control "mồ côi".
- [ ] **UI-3 Bố cục**: mọi control nằm trọn trong khung nhóm, không chồng, không tràn client; khoảng
      cách đều; hàng nút chạm đủ hai mép, nút đều nhất có thể (cổng `qa106_layout_tests`).
- [ ] **UI-4 Chữ không bị cắt** ở mọi DPI và với nhãn tiếng Việt dài nhất; quá dài thì xuống dòng
      hoặc "…" có chủ đích, không cắt cụt im lặng.
- [ ] **UI-5 Win32 riêng**: control con qua `create_control_ex` (`WS_VISIBLE`) + font GUI theo DPI;
      `&` qua `win_label`; lớp common control đã `InitCommonControlsEx`; nền control trên trang tab
      cùng màu trang (`WM_CTLCOLORSTATIC`).
- [ ] **UI-6 Nhất quán**: biểu tượng đầu nhãn cho cả hàng nút, cùng chiều cao control cùng loại, cùng
      phông, sáng/tối (bảng emoji tối, hộp thoại theo hệ thống) có chủ đích.
- [ ] **UI-7 Màn hình**: vừa vùng làm việc 1366×768 ở 100 %; đa màn hình khác DPI (WM_DPICHANGED đổi
      cả kích thước cửa sổ lẫn control + font); popup đặt theo vùng làm việc của monitor chứa caret.

### 3.4 Trải nghiệm (UX — dùng thấy)

- [ ] **UX-1 Không cướp focus** khi gõ (popup `WS_EX_NOACTIVATE`, `MA_NOACTIVATE`); click chọn ⇒ chữ
      vào đúng ô đang gõ.
- [ ] **UX-2 Phản hồi tức thì**: hành động người dùng có phản hồi ≤ 100 ms (đóng bảng ngay khi click,
      không chờ edit session bất đồng bộ).
- [ ] **UX-3 Bàn phím đầy đủ**: Tab order hợp lý, Enter = nút mặc định, Esc = huỷ/đóng, ↑/↓ khớp
      hướng hiển thị (danh sách DỌC cho ↑/↓).
- [ ] **UX-4 Ổn định thị giác**: popup không nhảy theo từng ký tự (neo theo lần hiện đầu trên cùng
      dòng), không nháy khi đổi kích thước (`WM_ERASEBKGND`).
- [ ] **UX-5 Ngôn ngữ**: tiếng Việt rõ nghĩa cho người không rành kỹ thuật; nút nói hậu quả ("Ẩn vào
      khay" ≠ "Thoát"); gợi ý (tooltip) cho nút dễ nhầm.
- [ ] **UX-6 Khả năng khám phá**: tính năng mới tìm được từ chỗ người dùng nhìn (menu khay, Hướng dẫn,
      footer cách dùng); phím tắt hiện ngay trên nhãn.
- [ ] **UX-7 Trợ năng**: tên trợ năng có nghĩa, dùng được chỉ bằng bàn phím, tương phản chữ ≥ 4.5:1.

### 3.5 Hiệu năng (Performance) — đo bằng số, không cảm tính

| Đường | Ngân sách | Cách đo |
|---|---|---|
| `ime_key` / `ime_session_event` | theo `P0-6 §9` (p99, x86_64 + aarch64) | bench + `cargo xtask preflight` |
| Mở cửa sổ/bảng (lần ≥ 2) | ≤ 150 ms tới khi vẽ xong | `--ui-snapshot` log thời gian / ETW |
| Rê chuột / đổi mục chọn | ≤ 16 ms một khung (60 fps); **không vẽ lại phần tĩnh** | khoá cache (`grid_cache_key`) + test khoá không đổi khi hover |
| Cập nhật popup khi gõ | ≤ 4 ms / phím, đo lại chữ ≤ 9 mục | đếm lần tạo tài nguyên/phím |

- [ ] **PERF-1** Không tạo tài nguyên nặng (font, bitmap, render target, format DWrite) trong vòng vẽ
      lặp; brush nhẹ được phép.
- [ ] **PERF-2** Phần tĩnh vẽ một lần, giữ ảnh; khoá vô hiệu hoá ghi rõ (nhóm/cuộn/DPI/danh sách).
- [ ] **PERF-3** 0 cấp phát ở đường nóng KeyDown; không I/O trong `core/`.
- [ ] **PERF-4** Đo trước/sau ghi vào mô tả PR (số, máy, DPI).

### 3.6 Bảo mật & riêng tư

- [ ] **SEC-1 G8**: không log/ghi chữ, phím, query emoji của người dùng (grep `log::`, `eprintln!`,
      `g_debug`, `NSLog`, `print`), kể cả log gỡ lỗi tạm — xoá trước commit.
- [ ] **SEC-2** Ô secure/terminal passthrough; injected input mang `INJECT_TAG`.
- [ ] **SEC-3** Chỉ mở URL `https://` hằng (sinh từ strings.toml); không chuỗi tự do.
- [ ] **SEC-4** Không crate/runtime mới cho người dùng; công cụ dev (vd `agent-desktop`) chỉ ở máy dev.

### 3.7 Chất lượng test

- [ ] **TEST-1 P/N/B** cho mọi luật mới/sửa (tên test chứa `duong_`/`am_`/`bien_` hoặc ghi rõ).
- [ ] **TEST-2 Đột biến**: hoàn nguyên bản sửa ⇒ test đỏ (ghi đột biến đã thử). Test không kiểm
      chính literal của nó (cổng nguồn phải cắt phần test ra trước khi đếm).
- [ ] **TEST-3 Cổng lớp lỗi**: lỗi mới ⇒ cổng chặn CẢ LỚP (hình học, quét nguồn, parity 3 OS), không
      chỉ ca cụ thể; ghi vào `regression-index` (REG-1).
- [ ] **TEST-4 Đa nền**: test dùng mục `cfg(windows)` phải `cfg(windows)` (E11) — chạy clippy
      `--target x86_64-unknown-linux-gnu` trước push.
- [ ] **TEST-5 Không làm yếu test cũ** để qua (đổi assert phải nêu lý do nghiệp vụ).

### 3.8 Chất lượng mã

- [ ] **CODE-1 G22**: nghiệp vụ/chữ UI một nguồn (`core/`, `textvn-session`, strings.toml); adapter chỉ
      vẽ + gọi API OS.
- [ ] **CODE-2** Không mã chết/tham số thừa; `#[allow]` có lý do; ghi chú nói *vì sao*, gắn mã lỗi.
- [ ] **CODE-3** `cargo fmt`, `clippy -D warnings` (Windows + Linux target), `deny`, `reuse`, hygiene.

### 3.9 Tài liệu & phát hành

- [ ] **DOC-1** `ui-spec.md`/spec/ADR cập nhật cùng PR; CHANGELOG + README song ngữ 1:1 (G18).
- [ ] **DOC-2** Mã lỗi mới (`board note "alloc E.."`) ghi đủ nguyên nhân + chặn tái diễn.
- [ ] **DOC-3** Mô tả PR có: ma trận BIZ-1, ảnh UI-1, số đo PERF-4, danh sách test mới.

## 4. Definition of Done (DoD) — `board release --status done` khi ĐỦ

Gồm DoD 8 mục (`01-AGENT-HANDBOOK §4`) + D1–D14 (`P0-7 §3`), cộng:

- [ ] **D15** Checklist §3 chạy đủ, bản ghi review (§6) đính kèm PR với bằng chứng từng mục.
- [ ] **D16** Task chạm UI: ảnh `--ui-snapshot` (≥ 2 DPI) + cây trợ năng đã xem, ảnh lưu ngoài repo
      (scratchpad) và mô tả trong PR; macOS/Linux có ảnh CI hoặc ghi rõ "chưa có runner — kiểm tay
      ở bản kế".
- [ ] **D17** Số đo hiệu năng trước/sau cho đường bị chạm, trong ngân sách §3.5.
- [ ] **D18** Review độc lập PASS theo §5 (người viết ≠ người review; Mistral review nghiêm theo dòng).
- [ ] **D19** Phiên bản phát hành chỉ tag khi audit §7 PASS.

## 5. Quy trình review

1. Người viết tự chạy §3, điền bản ghi §6, gửi `board notify … review-request` kèm commit.
2. Người review đọc **toàn bộ diff theo dòng** (không chỉ tóm tắt), chạy lại lệnh then chốt, **mở
   ảnh UI**, tự thử ít nhất một ca âm + một ca biên.
3. Mỗi phát hiện: `mức · tệp:dòng · hiện tượng (người dùng thấy gì) · nguyên nhân · cách sửa đề xuất`.
4. Commit mới sau review ⇒ review lại phần đổi + mọi chỗ bị ảnh hưởng (không thừa kế "DUYỆT").
5. Phán quyết `board review-done --task <T> --msg "PASS|FAIL: <tóm tắt> (B x, M y, m z)"`.
6. Bất đồng ⇒ hội ý G28; không tự hạ mức BLOCKER/MAJOR để qua.

## 6. Mẫu bản ghi review (dán vào PR / `coordination/changes/<TASK>.md`)

```markdown
### Review <TASK> @ <commit> — <người review> — <ngày UTC>
Phán quyết: PASS | FAIL (BLOCKER n · MAJOR n · MINOR n · NIT n)

| Nhóm | Mục | Kết quả | Bằng chứng |
|---|---|---|---|
| BIZ-1 | Ma trận truy vết | ✅ | bảng dưới |
| UI-1 | Ảnh 150 % + 200 % | ✅ | snap/settings.png, snap/emoji-browser.png |
| PERF-2 | Phần tĩnh cache | ✅ | test qa106_khoa_anh_luoi_chi_doi_khi_noi_dung_doi |
| ... | ... | ... | ... |

Ma trận truy vết:
| Yêu cầu | Hành vi | Mã | Test | Bằng chứng |
|---|---|---|---|---|

Phát hiện:
1. [MAJOR] tệp:dòng — hiện tượng — nguyên nhân — đề xuất
```

## 7. Audit phát hành (trước tag — release manager + 1 agent khác)

Audit 3× của `00-WORKFLOW §8` giữ nguyên; mỗi lượt phải có ĐỦ 5 góc nhìn:

| Góc nhìn | Câu hỏi chốt | Bằng chứng tối thiểu |
|---|---|---|
| **Nghiệp vụ** | Mọi yêu cầu chủ repo trong bản này làm đúng như người dùng sẽ thấy? | ma trận BIZ-1 gộp của mọi task |
| **Kỹ thuật** | CI 8/8, preflight, dry-run release (G23), 0 hồi quy REG-1? | số run, log rút gọn |
| **UI/UX** | Mở từng màn hình đổi trong bản: có gì cắt chữ/che/trống/nhầm? | bộ ảnh `--ui-snapshot` của commit tag + ảnh CI macOS/Linux |
| **Hiệu năng** | Đường nóng + UI trong ngân sách §3.5? | bảng số đo |
| **Dream RSI** | savings-rate ≥ baseline (G19)? | `dream_rsi_snapshot` |

Thiếu một góc nhìn = audit chưa xong = **không tag**.
