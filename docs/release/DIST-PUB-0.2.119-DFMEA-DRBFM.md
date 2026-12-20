# DIST-PUB-1 + E203 — 5 Why + 1 How, DFMEA, DRBFM (0.2.119)

Phạm vi: workflow `distro-publish.yml` (Launchpad PPA, OBS, Fedora COPR), công cụ
`tools/release/{make-source-tarball,build-deb-source,build-srpm,ubuntu-series,publish-obs,prepare-ppa}.sh`,
`packaging/rpm/textvn.spec`, `debian/rules` (E203). Không đổi mã bộ gõ.

## 1. E203 — 5 Why + 1 How

| # | Câu hỏi | Trả lời (bằng chứng) |
|---|---|---|
| Why 1 | Vì sao .deb build từ gói nguồn đỏ? | `cargo build --offline` báo `failed to calculate checksum of: vendor/serde_json-1.0.157/Cargo.toml.orig` (PR #419, run 50653630552, job verify-debian) |
| Why 2 | Vì sao thiếu tệp đó? | `dpkg-buildpackage` chạy `debian/rules clean` ⇒ `dh_clean` xoá mọi `*.orig` trong cây nguồn (thử lại cục bộ: 46 → 0 tệp) |
| Why 3 | Vì sao cargo cần tệp `.orig`? | `cargo vendor` ghi checksum từng tệp của crate vào `.cargo-checksum.json`, kể cả `Cargo.toml.orig` |
| Why 4 | Vì sao `ci-deb` vẫn xanh? | `ci-deb` vendor bằng cargo 1.85 của Debian 13, bản này không chép `Cargo.toml.orig` vào `vendor/` (thử `cargo +1.85 vendor`: 0 tệp `.orig`); cargo mới (runner, máy chủ repo) có chép (46 tệp). Đường PPA (`prepare-ppa.sh`, cargo mới) chưa từng upload thật |
| Why 5 | Vì sao gate không bắt? | Không có gate nào build từ `.dsc` trong môi trường giống máy build Launchpad/OBS |
| How | Chặn tái diễn | `override_dh_clean: dh_clean -Xvendor/` trong `debian/rules`; `build-deb-source.sh` tự chèn cho tag cũ và từ chối override không giữ `vendor/`; job `verify-ubuntu`/`verify-debian` build .deb thật từ đúng `.dsc` sẽ upload, chạy trước mọi lần upload và ở PR đụng công cụ đóng gói |

## 2. DFMEA (thang 1–10; RPN = S×O×D, sau biện pháp)

| Chế độ hỏng | Ảnh hưởng | S | Nguyên nhân | O | Phát hiện | D | RPN |
|---|---|---|---|---|---|---|---|
| Gói nguồn không build trên Launchpad/OBS | Người dùng không có bản mới | 7 | dh_clean (E203), thiếu Build-Depends | 2 | verify build thật từ `.dsc` | 2 | 28 |
| orig.tar.gz khác nội dung khi chạy lại | Launchpad từ chối upload series sau | 6 | tarball không tái lập | 2 | tar sort + mtime commit + `gzip -n`; thử 2 lần cùng SHA-256 | 2 | 24 |
| Ubuntu 24.04 rustc 1.75 quá cũ | Build PPA noble đỏ | 7 | workspace cần ≥ 1.85 | 2 | `ubuntu-series.sh` đọc rustc nhị phân từng series ⇒ `rustc-1.85` | 2 | 28 |
| Series mới/EOL không được cập nhật | Thiếu bản cho Ubuntu mới | 4 | danh sách hard-code | 2 | đọc Launchpad API mỗi lần chạy | 2 | 16 |
| PPA chưa tạo / khoá chưa đăng ký | Job đỏ mỗi bản | 3 | chủ repo chưa làm bước §4c | 5 | kiểm PPA qua API ⇒ NOTICE + bỏ qua; khoá chưa đăng ký ⇒ đỏ sau 45 phút với lý do | 2 | 30 |
| Token COPR hết hạn (180 ngày) | COPR không có bản mới | 4 | chính sách COPR | 6 | `copr-cli whoami` đỏ kèm link lấy token | 2 | 48 |
| Lộ mật khẩu OBS/khoá ký | Mất kiểm soát kho/khoá | 9 | log in secret | 1 | secret GitHub (tự che), không `set -x`, curl `-u` không in | 2 | 18 |
| Upload bản chưa xanh | Bản lỗi lên kho | 8 | workflow_run kích cả khi đỏ | 1 | `plan` chỉ chạy khi `conclusion == success` và sự kiện push tag | 1 | 8 |

## 3. DRBFM (thay đổi → lo ngại → thiết kế/kiểm chứng)

| Thay đổi | Lo ngại | Biện pháp / bằng chứng |
|---|---|---|
| `debian/rules` thêm `override_dh_clean` | Cây nguồn không được dọn sạch | `dh_clean` vẫn chạy, chỉ giữ `vendor/` (thử cục bộ: `foo.orig` ngoài vendor vẫn bị xoá) |
| Tarball bỏ `graphify-out/` | Thiếu tệp khi build | `graphify-out/` là cache cho agent, không crate/CMake nào đọc; build thật 6 distro xanh |
| `prepare-ppa.sh` viết lại dùng script chung | Đổi tên version PPA (`~noble1`) | Đúng quy ước PPA nhiều series; Launchpad sắp xếp `0ppa1~noble1` < bản Ubuntu chính thức |
| Spec RPM mới | Lệch bố cục với .deb | Cùng bố cục `debian/rules` (libexec, addon trong libdir), gate đếm 4 tệp then chốt ở Fedora + Tumbleweed |
| Workflow mới chạy sau mỗi tag | Làm đỏ release | Workflow riêng, không thuộc `release-candidate`; kênh thiếu tài khoản bỏ qua |

## 4. Kiểm chứng

- PR #419: `distro-publish` dry-run xanh — Ubuntu noble (rustc-1.85), resolute, stonking, Debian 13, Fedora (gồm `%check` test engine), openSUSE Tumbleweed.
- Tarball tái lập: hai lần chạy cùng ref cho cùng SHA-256 `38c2a27f…2387`.
- Snap Store: đánh giá lại theo [chính sách duyệt classic](https://snapcraft.io/docs/reference/administration/reviewing-classic-confinement-snaps/) — không có loại bộ gõ; vẫn loại (`linux-distribution.md` §2).
