# AGENT HANDBOOK — Quy ước làm việc cho mọi agent/contributor

> Áp dụng cho **mọi** phần (0/1/2/3) và mọi người/agent tham gia.
> Tài liệu này là hợp đồng: đọc xong bạn phải biết *đặt file ở đâu, viết commit thế nào,
> thế nào là xong, thế nào là bị reject*.

---

## 1. Nguyên tắc bất di bất dịch (vi phạm = reject PR)

| # | Quy tắc | Lý do |
|---|---|---|
| **S1** | `textvn-core` **không có** network, file I/O, thread spawn, logging nội dung text | Engine chạy trong-process của app người dùng; auditable |
| **S2** | **Không bao giờ** ghi nội dung phím/từ ra log/telemetry/crash dump | IME reputation = an toàn (bài học EVKey) |
| **S3** | **Không bao giờ** xử lý chuỗi khi `context.secure == 1` (ô mật khẩu) | Tránh đọc mật khẩu |
| **S4** | Core **fail-open**: mọi lỗi/panic → trả `PASS` (phím đi thẳng), không bao giờ chặn phím | Crash IME = mất bàn phím người dùng |
| **S5** | Không thêm dependency network (http/ws/mqtt) vào crate trong `core/`, `strategy/`, `adapters/*` | Gate CI `cargo-deny` |
| **S6** | Mọi file có SPDX header (REUSE) — mẫu ở khối code dưới bảng | Tuân thủ license |
| **S7** | Không copy code từ EVKey/WinVNKey (đóng/ambiguous). Ý tưởng → ghi spec clean-room vào `docs/specs/` → viết mới | Tránh scandal license |
| **S8** | FFI: **không malloc chéo ranh giới**; struct POD, caller-allocated | Tránh double-free giữa Rust/C++/Swift |
| **S9** | Không đăng ký hotkey/hook global trừ khi adapter có justification trong ADR | Xung đột phím tắt hệ thống (bug B6) |
| **S10** | **Dream RSI (P10/G19) & Gợi ý tiến hóa liên tục**: Mọi agent code bộ gõ buộc phải review và implement Dream RSI. Gợi ý phải luôn đo lường được hiệu quả công thái học, không làm giảm savings-rate trên corpus; tuyệt đối không log phím gõ (G8) — chỉ duy trì các bộ đếm số lượng tổng hợp (`keys_typed`, `accepts`, `chars_saved`). | Bảo toàn & liên tục cải thiện năng lực trợ lý gõ, chống thoái lui hiệu năng, bảo mật offline |

Mẫu SPDX header (Rust/C), phải nằm ở dòng đầu tiên của file:

```rust
// SPDX-License-Identifier: GPL-3.0-or-later
```

File không phải mã (`.md`, `.json`, `.yml`…) được phủ bởi `REUSE.toml` — không cần header.
Lưu ý: **không** viết nguyên văn khoá SPDX trong prose hoặc trong `$comment` của JSON
(các chỗ không có cú pháp comment chuẩn) — `reuse lint` sẽ đọc nhầm thành header thật rồi báo
"Invalid SPDX License Expressions".

---

## 2. Cấu trúc thư mục & nơi đặt tài liệu

```
textvn/
├── PLAN.md                     # plan tổng (ngoài repo docs/)
├── docs/
│   ├── 00-INDEX.md             # chỉ mục + giao thức review
│   ├── 01-AGENT-HANDBOOK.md    # file này
│   ├── 10-shared/              # Phần 0 — hợp đồng chung
│   ├── 20-windows/             # Phần 1
│   ├── 30-macos/               # Phần 2
│   ├── 40-linux/               # Phần 3
│   ├── adr/                    # ADR-001, 002, ... (mỗi quyết định 1 file)
│   ├── specs/                  # spec clean-room (behavior lấy từ dự án khác, viết mới)
│   └── compat.md               # app compatibility matrix (public)
├── core/                       # Rust: textvn-core, textvn-ffi, textvn-strategy, ...
├── adapters/
│   ├── windows-tsf/            # textvn-win-tsf (cdylib)
│   ├── windows-hook/           # textvn-win-hook
│   ├── macos-imk/              # (Phần 2)
│   └── linux-ibus/, linux-fcitx5/  # (Phần 3)
├── tray/                       # textvn-tray (egui) — Win đầu, sau tái dùng ý tưởng cho mac/linux
├── cli/                        # textvn.exe (doctor / replay / verify)
├── data/                       # appdb.default.json, tables/*.toml, spelling/, emoji.tsv
├── schemas/                    # config.v1.schema.json, appdb.v1.schema.json, ffi.v1.md, ipc.v1.md
├── corpus/                     # golden test: *.keys → *.expect
├── tests/                      # integration + conformance
├── fuzz/                       # cargo-fuzz targets
└── .github/workflows/          # ci-windows.yml, ci-macos.yml, ci-linux.yml, release.yml
```

**Đặt tài liệu:** mọi doc mới nằm trong đúng thư mục phần; đặt tên file theo mẫu `P{n}-{mã}-{chủ-đề}.md`
(ví dụ: `P0-2-engine-ffi-contract.md`, `P1-1-tsf.md`). Các file đánh số `P{n}-0-...` là tài liệu tổng
của phần đó.
Mọi quyết định kiến trúc → **ADR** (template trong §7), không viết trôi nổi trong README.

---

## 3. Git & commit

- Branch: `feat/WIN-014-tsf-composition`, `fix/F1-003-preedit-underline`, `docs/P0-ffi`.
- Commit message (Conventional Commits): `feat(windows-tsf): end composition on focus loss (#WIN-014)`.
- **PR tối thiểu 1 file test hoặc 1 file corpus** (trừ PR docs thuần).
- DCO: `Signed-off-by:` bắt buộc. PR chạm `core/`, `schemas/`, `adapters/` cần **2 approve**.
- Không force-push nhánh đã có PR; không commit binary (release do CI tạo).

## 4. Definition of Done (DoD) cho một TASK

> **G29 (2026-12-04):** DoD/DoR/checklist review đầy đủ, có ưu tiên cao hơn mục này:
> `docs/10-shared/QUALITY-GATES.md` (thêm D15–D19: bản ghi review có bằng chứng, ảnh UI ≥ 2 DPI,
> số đo hiệu năng, review độc lập, audit 5 góc nhìn).

Một task (WIN-xxx / MAC-xxx / LNX-xxx / P0-xxx) được đóng khi **đủ 8 mục**:

1. Code + unit test xanh trên máy bạn (`cargo test --workspace`).
2. Golden corpus thêm/truyền case tương ứng (nếu đổi hành vi gõ) → `textvn replay corpus/` pass.
3. `cargo clippy --all-targets -- -D warnings` và `cargo fmt --check` pass.
4. `cargo deny check` + REUSE lint pass.
5. Doc liên quan cập nhật đầy đủ (spec/ADR/compat.md, và `README.md` nếu đổi tính năng/hành vi/UX/API) — **BẮT BUỘC theo G18**: không được miễn trừ ("không cần") đối với các thay đổi tính năng hay hành vi người dùng; `README.md` và release notes phải đảm bảo song ngữ Anh - Việt đồng nhất 100%, chuẩn template khoa học mạch lạc, nêu bật tính năng vượt trội.
6. Acceptance criteria của task trong `P{n}-TASKS.md` được tick (kèm bằng chứng: output CLI, screenshot, log).
7. CI 3 OS xanh (hoặc OS liên quan xanh + 2 OS còn lại không đổi).
8. **Đo lường và bảo toàn chỉ số Dream RSI (P10 & G19)**: Mọi thay đổi liên quan đến engine gõ, bộ từ điển, dự đoán từ/cụm (Tab, Space, candidate cycling, next-phrase), hoặc pipeline học cá nhân (P7) PHẢI tích hợp và kiểm tra `DreamRsi`. Không được làm giảm tỷ lệ tiết kiệm phím (`savings_rate_pct`) so với baseline trên benchmark corpus (`dream_rsi_snapshot()`); mọi đường accept mới đều phải gắn hook tăng `accepts` và `chars_saved` chuẩn xác; chỉ số phải đo đếm được bằng số liệu định lượng khách quan.

## 5. Checklist Review (dùng cho cả 2 lượt — chi tiết hóa theo lượt)

> Checklist dưới đây là cho **tài liệu kế hoạch**. Review MÃ/TÍNH NĂNG dùng checklist chuyên gia 9
> nhóm ở `docs/10-shared/QUALITY-GATES.md §3` (G29).

**Review 1 — Đúng & Đủ**
- [ ] Mọi API/COM interface/đường dẫn file nhắc tới có **thật** và đúng phiên bản?
- [ ] Có đoạn nào mô tả thứ không tồn tại trong repo chưa (crate/namespace/chỉ mục sai)?
- [ ] Task nào thiếu acceptance criteria? Thiếu dependency/deadline?
- [ ] Có vi phạm S1–S9 không?
- [ ] Failure mode đã nêu? (crash, permission denied, OS update đổi API)

**Review 2 — Nhất quán & Sẵn sàng**
- [ ] `grep` toàn bộ tên struct (`ime_result_v1`…), crate (`textvn-*`), GUID, pipe, path → khớp 100% giữa các file?
- [ ] Không mâu thuẫn giữa PLAN.md ↔ P0 ↔ P1?
- [ ] Thứ tự bước thực hiện có tự chặn (agent làm theo từng bước không bị chờ task chưa có)?
- [ ] Corpus/test command chạy được ngay (không thiếu flag)?
- [ ] Trạng thái index (`00-INDEX.md`) đúng sau review.

## 6. Security rules khi dev & test

- Không chạy test với app thật đang nhập mật khẩu; test secure-field dùng placeholder.
- Log level `debug` **không** được in tham số key/char. Validator CI: grep `log::.*key|log::.*char` trong `core/`.
- Preset/appdb update: chỉ nhận file có chữ ký Ed25519 khớp key trong `data/preset.pub` (xem P0-3).
- Fuzz tối thiểu 60s trên PR chạm parser (config/appdb/FFI), 10 phút nightly.
- Báo lỗ hổng: `SECURITY.md` (90 ngày responsible disclosure), không public issue.

## 7. Template ADR

```markdown
# ADR-0XX: Tiêu đề
- Status: Proposed | Accepted | Deprecated | Superseded by ADR-0YY
- Date: YYYY-MM-DD
- Context: (vấn đề, ràng buộc, nguồn tham chiếu)
- Decision: (quyết định cụ thể, có thể test được)
- Alternatives considered: (a) ... tại sao loại
- Consequences: (điều gì thay đổi, rủi ro, việc phải làm tiếp)
- Revisit trigger: (khi nào mở lại quyết định này — ví dụ "macOS spike xong")
```

**Danh sách ADR bắt buộc có** (viết trong phần tương ứng): 001 core Rust+C-ABI · 002 strategy engine ·
003 license GPL-3.0-or-later + clean-room · 004 UI egui · 005 Windows TSF-primary + hook-fallback ·
006 macOS IMK-primary · 007 Linux IBus+Fcitx5 · 008 updater & signing · 009 config schema v1 ·
010 test pyramid + app-compat automation.

## 8. Thuật ngữ (giữ đúng, không dịch lung tung)

| Term | Nghĩa |
|---|---|
| **Engine/ core** | `textvn-core` — biến đổi phím → chữ, không biết OS |
| **Adapter** | phần OS-specific nhận sự kiện phím & đẩy chữ ra app |
| **Strategy** | cách đẩy chữ ra app: `Preedit`, `BackspaceType`, `SelectionReplace`, `ForwardAsCommit`, `Passthrough` |
| **Preset / appdb** | dữ liệu cấu hình theo từng ứng dụng (chứa strategy) |
| **Composition** | chuỗi đang gõ dở (TSF `ITfComposition`) |
| **Preedit** | text hiển thị gạch chân trước khi commit |
| **Commit** | đẩy preedit vào document vĩnh viễn |
| **Pass-through** | để phím đi thẳng cho app (không biến đổi) |
| **Fail-open** | khi lỗi → phím đi thẳng, không chặn |

## 9. Quy trình khi phát hiện bug kinh niên (B1–B13)

1. Ghi issue mẫu: OS + app + version + **chuỗi phím gõ lại được** (user tự dán) + ảnh/video.
2. Xác định nó thuộc `B{n}` trong `PLAN.md §1.3` hay mới → nếu mới ghi `B14+`.
3. Viết **reproduction thành corpus** (`corpus/win/bug_B1_xxx.keys`) TRƯỚC khi fix.
4. Fix → corpus pass trên 3 CI OS (core) + app-compat test nếu liên quan app cụ thể.
