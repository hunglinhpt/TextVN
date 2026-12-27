# Đóng góp cho TextVN

Cảm ơn bạn đã quan tâm đến TextVN! Bạn không cần biết lập trình để góp sức: một báo lỗi rõ ràng hay
một ý kiến về tài liệu cũng rất có ích.

- Gặp lỗi khi gõ: xem [Cách báo lỗi](#cách-báo-lỗi).
- Muốn có thêm tính năng: xem [Đề xuất tính năng](#đề-xuất-tính-năng).
- Muốn sửa mã nguồn: xem [Quy trình phát triển](#quy-trình-phát-triển).

---

## Quy tắc ứng xử

Dự án này tuân thủ [Contributor Covenant Code of Conduct](https://www.contributor-covenant.org/vi/version/2/1/code_of_conduct/). Khi tham gia, bạn đồng ý tuân thủ các quy tắc này.

---

## Cách báo lỗi

1. Tìm trong [danh sách báo lỗi](https://github.com/hunglinhpt/TextVN/issues) xem lỗi đã có người báo chưa.
2. Mở Bảng điều khiển → **Hướng dẫn** → **Chẩn đoán & xuất log**. TextVN lưu một tệp chẩn đoán ra Desktop. Tệp này không
   chứa chữ bạn gõ.
3. [Mở báo lỗi mới](https://github.com/hunglinhpt/TextVN/issues/new), kéo tệp chẩn đoán vào và ghi:
   - Bạn gõ phím gì, chữ nào hiện ra, bạn mong đợi chữ gì.
   - Ứng dụng đang dùng và hệ điều hành (Linux: ghi thêm bản phân phối và IBus hay Fcitx5).
   - Phiên bản TextVN (Bảng điều khiển → **Thông tin**).
4. Xin **đừng dán nội dung riêng tư** vào báo lỗi. Một từ hay câu ví dụ là đủ.

Lỗ hổng bảo mật thì báo theo [SECURITY.md](SECURITY.md), không ghi chi tiết ở trang công khai.

---

## Đề xuất tính năng

Mở báo lỗi mới và kể tình huống bạn gặp: bạn đang làm gì, đang vướng ở đâu, bạn mong TextVN làm gì. Nếu bộ gõ khác đã
giải quyết được, cho biết họ làm thế nào.

---

## Quy trình phát triển

### 1. Fork & Clone

```bash
git clone https://github.com/YOUR_USERNAME/TextVN.git
cd TextVN
```

### 2. Tạo branch

```bash
git checkout -b feat/ten-tinh-nang
# hoặc
git checkout -b fix/ten-bug
```

Quy ước đặt tên:
- `feat/`: tính năng mới
- `fix/`: sửa lỗi
- `docs/`: tài liệu
- `chore/`: bảo trì (CI, toolchain, dependencies)
- `test/`: tests

### 3. Phát triển

```powershell
# Build
cargo build --workspace

# Test TRƯỚC KHI commit
cargo test --workspace
cargo clippy --workspace -- -D warnings

# REUSE compliance
reuse lint

# Kiểm tra nhanh & dọn target/ an toàn (khi nhiều branch/lần build)
cargo check --workspace
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\clean-target.ps1 -DryRun
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\clean-target.ps1
```

#### Quản trị dung lượng `target/` & tối ưu Cargo

- **Profile `dev`/`test` gọn mặc định (`Cargo.toml`)**: `[profile.dev]` và `[profile.test]` đặt `debug = "line-tables-only"`, `incremental = false`, và `[profile.*.package."*"] debug = 0`. Cấu hình này giữ nguyên `file:line` khi panic (`RUST_BACKTRACE=1`) nhưng tránh phình `.pdb` và cache `incremental/` hàng chục GB qua nhiều commit (`[profile.release]` giữ nguyên không đổi). Khi cần debug GUI/step-through cục bộ với biên dịch tăng dần, bật tạm `CARGO_INCREMENTAL=1`.
- **Vì sao không bật `split-debuginfo = "unpacked"` toàn cục**: `x86_64-pc-windows-msvc` chỉ hỗ trợ `packed`, còn macOS đã mặc định `unpacked`. Trên Linux, lập trình viên có thể bật riêng qua `CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=unpacked`.
- **Dọn định kỳ bằng `scripts/clean-target.ps1`**: tự kiểm tra không có tiến trình `cargo` / `rustc` / `rust-analyzer` / `link` / `lld-link` đang giữ lock trước khi dọn; hỗ trợ `-Mode All` (mặc định `cargo clean`), `-Mode Incremental`, `-Mode StaleTriples`, `-Mode Workspace`, `-DryRun` và `-Force`.
- **Chọn cách dọn nào**: sau mỗi lần tăng số bản / phát hành dùng `-Mode Workspace` (G24): xoá tệp trung gian của các gói TextVN, giữ thư viện ngoài và tệp chạy cuối. Đo trên Linux: hai bản liên tiếp chiếm ~5,6 GB, dọn xong còn ~0,1 GB, dựng lại bộ test ~20 giây. `cargo clean --workspace` tương đương nhưng chỉ dọn một profile và một kiến trúc mỗi lần, và xoá cả tệp chạy cuối. `-Mode All` khi `target/` > 20 GB hoặc ổ gần đầy (G27). **Không dùng `cargo-sweep`**: bản 0.8.0 không đọc được cách xếp `target/` từ Cargo 1.100, chạy xong không xoá gì (E259).
- **`CARGO_TARGET_DIR` & `sccache`**: giữ mặc định `target/` riêng từng repo để `rust-analyzer` cách ly sạch và không tranh chấp lock khi chuyển branch (~0.22 GiB sau `cargo check`, ~1.15 GiB sau `cargo test --no-run`). Nếu làm nhiều Git worktree trên SSD riêng, có thể đặt biến môi trường user `RUSTC_WRAPPER=sccache` hoặc `CARGO_TARGET_DIR` dùng chung (tránh đặt cùng lúc để không xung đột lock trong IDE).

### 4. Commit message

Tuân thủ **Conventional Commits**:

```
<type>(<scope>): <mô tả ngắn> (<ticket>)

[body tùy chọn]

[footer: BREAKING CHANGE, Refs, Fixes]
```

Ví dụ:
```
feat(windows-tray): add per-app disable via context menu (WIN-052)
fix(windows-tsf): prevent heap corruption in AddLanguageProfile (WIN-016)
docs(readme): add build instructions for Windows
```

**Không commit:**
- Mã nguồn chứa thông tin nhạy cảm (key, password, PII)
- Nhật ký gõ phím của người dùng (rule S2)
- File binary lớn (> 5MB) — dùng Git LFS hoặc Releases

### 5. Pull Request

- Tạo PR vào branch `main`
- Mô tả ngắn gọn những gì đã thay đổi và lý do
- Đảm bảo tất cả CI checks xanh
- Reviewer sẽ response trong vòng 7 ngày làm việc

### 6. Phát hành version mới

Bắt buộc theo [docs/release/release-process.md](docs/release/release-process.md)
(quy tắc G16 trong `docs/00-WORKFLOW.md`): Checklist **A** — gates local (fmt,
clippy, test, version-sync, replay, verify) trước khi commit; Checklist **B** —
CI xanh rồi mới tag, và bản phát hành phải đủ CHANGELOG + link compare, README,
metainfo, build-release-report, common-errors (nếu có lỗi mới).

---

## Tiêu chuẩn code

### Rust

- Tuân thủ `rustfmt` (chạy `cargo fmt`)
- Không có `clippy` warnings (`cargo clippy -- -D warnings`)
- `unsafe` code phải có comment `// SAFETY:` giải thích invariant
- Log/debug **không được chứa text người dùng** (rule S2)

### Windows API

- Ưu tiên per-user registry (HKCU) — không đòi admin khi không cần (rule S5)
- Xử lý lỗi COM qua `Result<T, Error>`, không `panic!`
- Named Pipe và Win32 resource phải có cleanup khi drop

### Tests

- Mỗi module có `#[cfg(test)] mod tests { ... }`
- Unit test cho logic core (engine, strategy, config parsing)
- Integration test cho CLI commands
- Không test chức năng cần UI hoặc registry thật trong CI

---

## Cấu trúc dự án & ownership

| Crate / thư mục | Mô tả | Windows | macOS | Linux |
|---|---|---|---|---|
| `core/` (`textvn-core`) | Engine Telex/VNI/VIQR, đặt dấu, bảng mã, gõ tắt | ✅ | ✅ | ✅ |
| `ffi/` (`textvn-ffi`) | C ABI cho adapter (`ffi/include/textvn_ffi.h`) | ✅ | ✅ | ✅ |
| `strategy/` · `appdb/` · `field-detect/` | Chọn cách chèn chữ theo app/ô nhập | ✅ | ✅ | ✅ |
| `config/` (`textvn-config`) | Schema + parser cấu hình `config.v1` | ✅ | ✅ | ✅ |
| `cli/` (`textvn-cli`) | register/doctor/replay/verify | ✅ | replay/verify | doctor/check-file/replay/verify (cài thành `textvn`) |
| `ipc/` (`textvn-ipc`) | Codec IPC (named pipe); macOS/Linux hiện thực cùng giao thức `schemas/ipc.v1.md` bằng Swift/C | ✅ | — | — |
| `tray/` (`textvn-tray` → `TextVN.exe`) | Khay + bảng điều khiển Win32 | ✅ | — | — |
| `adapters/windows-tsf`, `windows-hook` | TSF TIP · hook (chế độ tương thích, có trong gói x64) | ✅ | — | — |
| `adapters/macos-imk`, `macos-app` | Bộ gõ IMK + app menu bar/Cài đặt (Swift) | — | ✅ | — |
| `adapters/macos-tap` | CGEventTap opt-in — có test, **chưa** có trong bản phát hành | — | 🔄 | — |
| `adapters/linux-ibus`, `linux-fcitx5`, `linux-common`, `linux-settings` | IBus/Fcitx5 + bảng điều khiển GTK 3/GTK 4 (C/C++, CMake) | — | — | ✅ |

---

## License

Khi đóng góp, bạn đồng ý rằng code của bạn được cấp phép theo [GPL-3.0-or-later](LICENSE).

Mọi file mới phải có SPDX header:
```rust
// SPDX-License-Identifier: GPL-3.0-or-later
```

---

## Hỏi & Hỗ trợ

- **Báo lỗi, đề xuất tính năng**: [Issues](https://github.com/hunglinhpt/TextVN/issues)
- **Hỏi đáp, thảo luận**: [Discussions](https://github.com/hunglinhpt/TextVN/discussions)
- **Bảo mật**: Xem [SECURITY.md](SECURITY.md) để báo cáo lỗ hổng bảo mật
