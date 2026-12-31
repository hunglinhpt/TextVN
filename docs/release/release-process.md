# Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor

> **Trạng thái:** v2 (2026-11-26) — cập nhật luật **G20**: **MỌI phiên có thay đổi mã nguồn/UI/packaging/script sản phẩm đều BẮT BUỘC tự động chạy trọn quy trình phát hành trong file này (Checklist A + Checklist B1–B9 + `graphify update .`), KHÔNG hỏi lại người dùng và KHÔNG bỏ qua bất kỳ bước nào** (chỉ ngoại lệ khi người dùng yêu cầu tường minh không phát hành hoặc chỉ sửa tài liệu thuần). Quy tắc **G16** trong `docs/00-WORKFLOW.md` trỏ tới file này: **không ai được phép tag version mới nếu chưa đi hết Checklist A (máy local) và Checklist B (repo/CI) bên dưới.**
>
> Bản phát hành ở repo này là **release candidate đã ký integrity/provenance**:
> mọi asset có chữ ký GPG `.asc` (FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`) +
> Sigstore keyless, `SHA256SUMS.txt` được clearsign — trong CI là bắt buộc, thiếu khoá
> hay cosign thì publish dừng (`signing.md`). Production còn cần **Authenticode**
> (Windows — chờ SignPath Foundation duyệt) và **Developer ID + notarization** (macOS —
> bản phát hành đang ký ad-hoc, `signing-status-mac.md`) — luôn ghi rõ điều đó trong
> CHANGELOG và release notes, không bao giờ tự nâng một candidate thành production.

## 0. Nguyên tắc (đã xác minh qua 3 lần phát hành)

| # | Nguyên tắc | Vì sao |
|---|---|---|
| 1 | **Tag là nguồn sự thật.** Version nằm ở `[workspace.package]` Cargo.toml + 15 chỗ ghi tay; `git tag vN.N.N` kích hoạt workflow `release-candidate` build 3 nền tảng và publish. Không publish binary build tay từ máy local lên release. | `source_tree_clean=true` + `git_commit` = tag được validate máy trước khi publish; binary phải tái lập được từ commit |
| 2 | **Publish là draft-first** (release.yml): validate payload → tạo draft → upload hết asset → mới `--draft=false`. Upload fail giữa chừng = rerun được, không bao giờ public release thiếu asset. | v0.2.2 audit M2: `gh release create` upload nửa chừng từng khoá luôn khả năng chạy lại |
| 3 | **Không bỏ gate local dù CI sẽ chạy lại.** CI đỏ tốn 20–90 phút; gate local tốn 3–5 phút và bắt lỗi trước khi push. | `tránh tối đa build fail` — bắt ở vòng rẻ nhất |
| 4 | **Mọi phiên bản phát hành đều phải có đủ bộ docs** (§ Checklist B.4) — thiếu một mục trong số đó = chưa Done. | release note/changelog/version/readme thiếu là lỗi lặp lại nhiều nhất của agent |
| 5 | **CI đỏ thì xử lý trong phiên** (G13) — nhưng phân biệt nhiễu runner đã ghi sổ (B5) với hồi quy thật: cùng commit rerun xanh + release run cùng bộ test xanh = nhiễu; đỏ ≥2 lần liên tiếp trên cùng commit = điều tra thật. | job typing smoke "Windows package" đỏ chớp trên runner dùng chung đã được ghi nhận là nhiễu có bằng chứng |

### 0b. Một lần là xong (G23 — chủ repo 2026-11-27: "sửa 1 lần, giải quyết lỗi cho tất cả, không re-work")

- **Gộp**: mọi thay đổi đang chờ (`coordination/changes/*.md`) vào MỘT bản phát hành mỗi phiên/đợt — không cắt nhiều bản nhỏ liên tiếp.
- **Chạy thử trước khi tag**: bước **B4b** bắt buộc; tag chỉ để phát hành, không để thử.
- **Sửa theo lớp**: lỗi CI/release nào cũng phải tìm MỌI chỗ cùng nguyên nhân (3 OS, mọi target, mọi test chung trạng thái tĩnh)
  và thêm gate chặn tái diễn TRƯỚC khi chạy lại; cấm vá đúng một chỗ rồi chạy lại xem sao.
- **Tag lại** chỉ khi publish chưa từng chạy (không có release object) — ghi mã sự cố; release đã công khai thì phát hành bản mới.

## Checklist A — máy local (TRƯỚC khi commit/tag)

### A0. `cargo xtask preflight` — BẮT BUỘC exit 0 (thay cho chạy tay từng lệnh)

Một lệnh chạy đủ 27 bước (mảng `STEPS` trong `xtask/src/preflight.rs`) theo đúng thứ tự CI, fail-fast, exit code thật
(không bao giờ pipe `| tail` che exit code — sự cố 2 lần 2026-10-02: clippy
`unused-mut` đẩy code rồi mới phát hiện). Preflight xanh = CI thấy đúng cây
đang test ⇒ khả năng đỏ chỉ còn nhiễu runner (perf, typing smoke — rerun).
Chi tiết từng bước + điều nó chặn: `xtask/src/preflight.rs` (mảng STEPS).

| Bước preflight | Validate cái gì | Sự cố thật đã chặn/lẽ ra chặn |
|---|---|---|
| fmt | rustfmt job | — |
| clippy `-D warnings` | mọi lint trong workspace, gồm target test | `unused mut` × 2 (be2489f); thiếu import ở target non-Windows (E11) |
| check-linux + clippy-linux | cross-compile + clippy target Linux không phá Linux/macOS | E11: nhánh non-Windows sai chữ ký sau khi Windows xanh; dead_code chỉ lộ ở non-Windows (3050cd6) |
| test --workspace | 349+ unit/integration | break behavior corpus (dedupe layout, EN-detect) |
| verify-abi + sizes | ABI header C + struct 20/532 | lệch FFI khi đổi struct |
| replay × 4 adapter (win, tsf, mac, linux) | hành vi gõ thật mọi nền tảng | regression 5269ae1/fecf245: raw typing sau đổi layout |
| check-tables/en-office/win-corpus/mac-corpus | dữ liệu sinh khớp generator | corpus / bảng câu EN văn phòng quên regenerate |
| version-sync | 15 chỗ version | bump sót chỗ |
| perf | hồi quy so baseline | baseline chết theo runner → phải re-record từ CI (7f069f0) |
| eval-leak | RSI-2: tập đánh giá `corpus/eval/` không trùng ≥ 6 token liên tiếp với `data/*phrases*.tsv` (KSR không bị thổi phồng) | P0-8 §2 |
| regression-index | REG-1: mã lỗi đã sửa ↔ test/gate còn tồn tại (`docs/specs/regression-index.md`); xoá test chặn lỗi cũ / thêm mã không bằng chứng / tăng `todo:REG-2` = đỏ | P0-5 §9b |
| hygiene-apis / hygiene-docs / hygiene-secrets | API giống-malware, link hỏng, rò rỉ secret | — |
| no-python | cấm file `.py` / Python shebang trong repo (E59) | kéo runtime Python ngược lại vào repo |
| store-validate | 3 bước manual package validation của Microsoft trên `dist/TextVN-setup-*.exe` (SKIP nếu máy dev đang cài TextVN) | B13 (Store đỏ 3 mục) |
| iss-tabs / ascii-ps1 | `.iss` không chứa TAB; `.ps1` ASCII-only | B12/B13; G7/A5 |
| homebrew | `ruby -c` cask (chỉ cú pháp — **không** kiểm sha256 khớp release, xem B7b) | formula sai hash 0.2.5–0.2.7 và 0.2.23–0.2.26 |

Chạy từ gốc repo, tất cả phải xanh. Lệnh đúng như dưới đây (đã là lệnh của
build-release.ps1 và CI — cùng một gate, không thêm không bớt):

```powershell
# A1. Format + lint (0 warning). Lưu ý: ci-shared chạy clippy --workspace
# (KHÔNG exclude win-hook) trên Linux VÀ cross-check target x86_64-pc-windows-msvc
# (gồm hook) — CI nghiêm ngặt hơn dòng dưới đây; nếu sửa gì trong
# adapters/windows-hook thì chạy cả `cargo clippy --workspace --all-targets`.
cargo fmt --all -- --check
cargo clippy --workspace --exclude textvn-win-hook --all-targets -- -D warnings

# A2. Test toàn workspace (kỳ vọng ≥343 pass — số test tăng thì ghi con số MỚI vào report)
cargo test --workspace

# A3. Version đồng bộ 15 chỗ = version đang phát hành
cargo run -q -p xtask -- check-version-sync

# A4. ABI + corpus (số pass ghi vào build-release-report)
cargo run -q -p textvn-cli -- verify
cargo run -q -p xtask -- check-tables
cargo run -q -p textvn-cli -- replay corpus/shared corpus/mac --adapter mac
cargo run -q -p textvn-cli -- replay corpus/shared corpus/win --adapter win
cargo run -q -p textvn-cli -- replay corpus/shared corpus/win --adapter tsf

# A5. (nếu đụng packaging/CI) syntax + schema
bash -n scripts/*.sh packaging/linux/*.sh        # shell
# E59: cấm Python trong repo — kiểm YAML qua ruby (cùng họ công cụ đã dùng cho
# `ruby -c` cask; máy thiếu ruby thì bỏ qua, CI vẫn chặn thật).
ruby -ryaml -e 'Dir[".github/workflows/*.yml"].each { |f| YAML.load_file(f) }'

# A6. (nếu đụng docs) link + inject check như repo-hygiene — bản Rust trong xtask (E59)
cargo run -q -p xtask -- hygiene-docs
cargo run -q -p xtask -- hygiene-apis

# A7. Cross-check Linux trên host Windows (E9): bắt lỗi cfg(windows) mà clippy
# Windows không nhìn thấy — BẮT BUỘC khi đụng cfg-gate/import liên platform.
cargo check --workspace --exclude textvn-win-hook --all-targets   --target x86_64-unknown-linux-gnu
```

**Kịch bản build release trên Windows (tuỳ chọn nhưng khuyến nghị cho bản có
thay đổi packaging):** `powershell -NoProfile -ExecutionPolicy Bypass -File
.\build-release.ps1 -BuildInstaller` — nó chạy lại A1–A4 + runtime smoke + đóng
gói ZIP/installer. Exit 2 với `-Channel production` là chủ đích (production
blockers chưa được chứng minh).

**Sạch trước khi commit (G14):** không process test còn chạy, không file
`dbg_*`/`*.tmp`, `git status` chỉ chứa đúng file mình sửa (`git diff
--cached --name-only` đối chiếu trước khi commit), probe registry/spike registry
đã xoá sạch.

## Checklist B — repo/CI (SAU khi local xanh)

| Bước | Việc | Bằng chứng |
|---|---|---|
| B1 | Commit theo `loai(scope): nd` (G5) — **tách commit code và commit docs-bằng-phát** để tag chỉ vào commit code đã xanh. `git push` ngay. | link commit |
| B2 | `graphify update .` → commit `graphify-out/` → push (G5 bước 7). | link commit graphify |
| B3 | Chờ CI xanh trên commit **cuối cùng** trước khi tag: `ci-shared` (engine, test/replay 3 OS — perf `continue-on-error` là trừ, đỏ ≠ chặn), `ci-windows` (clippy target Windows + gói Windows gõ TSF thật), `ci-linux` (linux-common ASan/UBSan + IBus/Fcitx5 e2e + gói), `repo-hygiene`, `ci-macos` (nếu đụng macOS). Hai workflow `ci-windows`/`ci-linux` tách khỏi `ci-shared` từ 0.2.32 (README có badge từng nền tảng). Red trên typing smoke → áp B5-checklist (rerun) rồi mới kết luận. | link run xanh |
| B4 | **Bộ docs bắt buộc của bản phát hành (G16 & G18)** — kiểm từng mục: **Văn phong: [DOC-STYLE.md](../10-shared/DOC-STYLE.md) — viết theo hành vi người dùng thấy, không mã nội bộ giữa câu, không giọng quảng cáo (chủ repo 2026-12-05)**; **ảnh: giao diện đổi ⇒ chạy `scripts/doc-images.ps1` và xem lại từng ảnh trong `docs/images/` (README/hướng dẫn phải có ảnh đúng giao diện bản này — chủ repo 2026-12-05, E159)**; ① `CHANGELOG.md` có entry `[N.N.N]` **song ngữ VI + EN** (tóm tắt 1–3 câu + Mới/Thay đổi/Sửa lỗi + "Dành cho người phát triển" ngắn; chi tiết kỹ thuật vào build-release-report) (khối `**English** —` ngay trong entry; từ 0.2.36 mọi entry mới bắt buộc) + link compare `[N.N.N]: .../compare/v(N-1)...vN` ở cuối file (thiếu link = render chết); ② `README.md` (viết cho người dùng, DOC-STYLE): thêm 1 dòng bản mới vào "Các bản gần đây" / "Recent releases", giữ 5 bản mới nhất, VI và EN 1:1; sửa phần mô tả nếu hành vi đổi. **Chưa đổi số bản mới nhất và link tải ở bước này**: tệp chỉ có sau khi publish, đổi ở B7b; ③ `packaging/linux/appstream/*.metainfo.xml` có `<release version="N.N.N">` đứng đầu; ④ `docs/release/build-release-report.md` có mục bản mới với bảng gate A1–A4; ⑤ **LUẬT CỨNG (chủ repo yêu cầu 2026-10-03): MỌI lỗi/sự cố mới gặp trong phiên PHẢI được ghi thành mã (`B{n}` trong `win-test-common-errors.md`, `E{n}` trong `project-common-errors.md`, `R{n}` trong file này) kèm nguyên nhân + cách chặn-tái-diễn — không có mã = KHÔNG được tag**; lỗi UI/ảnh chụp người dùng gửi cũng phải thành mã (B9 là ví dụ). | từng mục |
| B4b | **Chạy thử TRỌN pipeline phát hành TRƯỚC khi tag (G23 — không re-work)**: trên ĐÚNG commit sẽ tag (B3 đã xanh): `gh workflow run release.yml --ref main` (workflow_dispatch = chỉ build + test + ký thử, KHÔNG phát hành) → mọi job (`windows`, `linux`, 6 `Linux E2E`, `macos`) xanh ⇒ mới tag (B5). Job đỏ ⇒ sửa theo LỚP lỗi (mọi OS/target/test cùng nguyên nhân) + gate chống tái diễn, commit, chạy lại B3 + B4b; KHÔNG tag để "thử". Lý do: 0.2.93 tag xong mới thấy E76 (treo) + E82 (test chập chờn chỉ ở job release) ⇒ chạy lại + sửa + xoá/tạo lại tag. | link run dispatch xanh trên commit tag |
| B4c | **Ghi bảng KPI chất lượng của bản (BIZ-1, G19/G23)**: `cargo run -q -p xtask -- quality-score --write` → ghi `perf/quality/<N.N.N>.json` + nối `perf/quality/history.jsonl`; commit cả hai tệp cùng bộ docs B4. Lệnh tự so với bản trước: KPI tụt ⇒ đỏ, KHÔNG được tag. Bỏ bước này = gate so-bản-trước của `quality-score` vô hiệu vĩnh viễn (review BIZ-1 2026-11-28). | link commit chứa `perf/quality/<N.N.N>.json` |
| B4d | **Hiện bảng xu hướng KPI cho `docs/quality.md`/CHANGELOG (BIZ-3, G18)**: `cargo run -q -p xtask -- quality-trend` — chỉ đọc `perf/quality/*.json` (không ghi file nào), **chỉ hiện các bản có khác biệt vượt trội** (BIZ-4, chủ repo 2026-12-03: luôn giữ bản đầu + bản mới nhất + bản đổi corpus đánh giá; ẩn bản mà hàng % chênh < 1 điểm, hàng đếm < 10%, FP/nợ/rò rỉ không đổi — dòng ghi chú liệt kê bản bị ẩn; `--all` in đủ), in 2 bảng markdown `## VI` + `## EN` 1:1 (11 KPI: KSR tổng/VI/EN, precision, nhiễu, accepts, recall/FP trợ lý, mã lỗi, nợ, rò rỉ; mũi tên `↑`/`↓`/`→` so cột liền trước, `⚠` = KPI tụt gate của bản mới nhất). Dán output vào `docs/quality.md` (mục "Số liệu theo từng bản" / "Numbers for each release", và cập nhật câu tóm tắt số liệu ở đầu mỗi nửa) + một dòng "Chất lượng: …" trong CHANGELOG entry của bản mới — **chỉ agent giữ rm-lock được sửa 2 tệp này (R3)**; agent task chỉ chạy lệnh và đưa output. Lệnh tự gate: bản mới nhất tụt KPI ⇒ exit ≠ 0 — xử lý trước (G19/G23), KHÔNG dán bảng của bản tụt. | link commit quality.md/CHANGELOG có 2 bảng xu hướng |
| B5 | Tag **có chữ ký**: `git tag -s vN.N.N -m "..." && git push origin vN.N.N` (repo-local cần `gpg.format=ssh`, `user.signingkey`, `commit.gpgsign`, `tag.gpgsign` — xem R6). **Tag phải trỏ vào commit đã có CI xanh (B3) VÀ commit đó phải Verified** (commit ký local, hoặc merge PR trên web = chữ ký web-flow). Publish job chặn release nếu commit/tag chưa Verified. | link tag + `gh api repos/hunglinhpt/TextVN/commits/<sha> --jq .commit.verification` |
| B6 | Theo dõi workflow `release-candidate` (4 job: windows/linux/macos/publish). Publish job tự validate: số asset, `RELEASE_REPORT.json` (`version` = tag, `source_tree_clean=true`, `feature_profile=tsf-only`), không có legacy hook; rồi ký GPG + cosign mọi asset (bắt buộc — thiếu secret/cosign thì dừng) và tự verify chữ ký. Job windows còn cài thử thật gói MSIX (sideload) trước khi phát hành. | link run |
| B7 | **Verify release sau khi publish:** `gh release view vN.N.N --json assets` đủ **34 asset**: 8 artifact (portable ZIP, setup exe, setup `-machine.exe` (từ 0.2.23), `TextVN-<ver>-windows-x64.msix` (bắt buộc từ 0.2.17 — gói nộp Store, đường chính; job windows build bằng `tools/win/build-msix.ps1`), Linux tar.gz, mac pkg, macos universal zip + tar.gz) + `SHA256SUMS.txt` (clearsign) + `gpg-release-key.asc` + với MỖI artifact 3 file `.asc`/`.cosign.sig`/`.cosign.cert`. Kiểm chữ ký: `gpg --verify SHA256SUMS.txt` + `cosign verify-blob` một asset (lệnh trong `signing.md`); tải `SHA256SUMS.txt` ghim hash vào build-release-report; mở trang release kiểm notes. `.msix` chỉ nộp được khi build với `MSIX_IDENTITY_NAME` — repo variable, hoặc ô `msix_identity_name` khi chạy tay workflow trên tag đã phát hành (chỉ build, không đụng release; `msix-submission.md` §3). | hash pin trong report |
| B7b | **Cập nhật `packaging/homebrew/textvn.rb`: `sha256` = hash của `TextVN-macos-universal-v<ver>.zip`** (lấy từ `SHA256SUMS.txt`, cùng lần tải ở B7 — đối chiếu: `gpg --decrypt SHA256SUMS.txt \| grep macos-universal-v<ver>.zip`). Bước này từng bị bỏ sót **3 lần**: 0.2.5→0.2.7, 0.2.23→0.2.26 (cask giữ hash cũ — `brew install --cask` lỗi checksum; sửa ở `de3e1a7`) và **0.2.33 — R2-116: `check-version-sync` chỉ khớp `version` không khớp `sha256`**, lần này cũng lọt; sửa trong commit docs-sync `b2b72c5`. Chặn tái diễn R2-116: trước khi push, `gh release download v<ver> -p "SHA256SUMS.txt"` → `gpg --decrypt SHA256SUMS.txt \| grep "macos-universal-v<ver>.zip"` rồi so với dòng `sha256` trong cask. Gate preflight/repo-hygiene `homebrew` chỉ kiểm cú pháp; publish job in `::warning` kèm đúng dòng `sha256` cần commit khi cask lệch (R2-76). **Cùng commit: `README.md`** đổi số bản ở "Bản mới nhất" / "Latest release" và mọi link `releases/download/v…` (cả VI và EN) sang bản vừa phát hành; tên tệp thật (bản portable có dấu thời gian) lấy bằng `gh api repos/hunglinhpt/TextVN/releases/tags/v<ver> --jq '.assets[].name'`. Gate `core/tests/readme_download_links.rs` đỏ khi link lẫn hai bản, hoặc README chậm hơn CHANGELOG từ hai bản. | diff formula + hash khớp SHA256SUMS + README trỏ bản mới |
| B7c | **Store gate (Checklist S — `store-submission.md` §0):** ① `tools/win/validate-store-package.ps1` PASS là điều kiện cứng của release.yml (S2, tự chạy); ② đưa `vX.Y.Z/` lên branch `approved` (setup + `-machine.exe` + portable + msix, kèm `.asc`/`.cosign.*` của từng file, `SHA256SUMS.txt`, `gpg-release-key.asc`) và `curl -sI` xác nhận raw URL 200 (S3); ③ kiểm listing assets còn nguyên: `store/art/` + `store/screenshots/` (S4); ④ **sản phẩm MSIX đã phát hành trên Store (2026-10-11, ID `9NV2R7JNNFGK`)** — nộp asset `TextVN-X.Y.Z-windows-x64.msix` của release (Version `(X+1).Y.Z.0`, phải lớn hơn bản đang trên Store) làm submission cập nhật: workflow **`store-publish`** (tự chạy sau release khi repo variable `STORE_AUTO_PUBLISH` = `draft`/`submit`, hoặc Actions › store-publish › Run workflow với tag; kiểm GPG/SHA256SUMS/Sigstore/identity rồi `msstore publish` — `msix-submission.md` §7), hoặc nộp tay trên Partner Center (§3–§4); ⑤ **chữ trên trang Store phải đúng bản đang nộp (G30)**: "Có gì mới" VI + EN tự lấy từ CHANGELOG; tính năng trong mô tả đổi ⇒ đã sửa `store/listing/description.{vi,en}.txt` trước khi tag; nộp tay thì tự dán cả hai. | link run + raw URL 200 + link run store-publish |
| B7d | **Homebrew tap** (`hunglinhpt/homebrew-tap` — cách cài macOS khuyên dùng, README/user-guide trỏ về đây): workflow `sync-cask.yml` **trong tap** tự kéo release mới nhất mỗi 6 giờ (verify GPG `SHA256SUMS.txt` rồi ghi `version` + `sha256` mac zip vào `Casks/textvn.rb`) — **không cần PAT, không cần bước nào trong release.yml của repo chính** (dùng action bump-cask kiểu macauley cần PAT riêng và không đáng tin hơn). Việc cần làm tay sau publish: ① `gh workflow run sync-cask.yml -R hunglinhpt/homebrew-tap` (hoặc chờ cron) rồi kiểm run xanh + log có "cask đã khớp"; ② `curl -s https://raw.githubusercontent.com/hunglinhpt/homebrew-tap/main/Casks/textvn.rb` — `version` = bản vừa phát hành, `sha256` = hash mac zip trong `SHA256SUMS.txt`; ③ CI lint của tap xanh (`ruby -c` + stanza bắt buộc). Gate tap-side: chạy tay khi cần. | link run sync + raw cask version/hash khớp |
| B7e | **Linux distro (AUR)** — `packaging/arch/PKGBUILD` + `.SRCINFO` build từ source tag (chi tiết: `docs/release/linux-distribution.md`; Snap/AppImage đã loại có căn cứ; Flathub làm được nhưng chưa đưa lên, agent không tự nộp — §2a): ① CI `ci-aur` XANH (makepkg thật trong `archlinux:base-devel`, `.SRCINFO` khớp, đủ file, version khớp Cargo.toml); ② bump `pkgver` + `sha256sums` (hash **mới** của source archive v<ver>) + regenerate `.SRCINFO`; ③ `./tools/release/publish-aur.sh` (từ chối lệch version; cần SSH key AUR — cục bộ agent sẵn, CI secret `AUR_SSH_KEY`); ④ kiểm `aur.archlinux.org/packages/textvn` hiển thị version mới. Lần đầu: tạo account AUR + add SSH key (B7e trong `linux-distribution.md` §3). | link run ci-aur + trang AUR version mới |
| B7f | **Linux distro (PPA Ubuntu + Debian chính thức)** — `debian/` hoàn chỉnh (`debian/changelog` là site 15 trong check-version-sync) + QA `ci-deb.yml` (dpkg-buildpackage thật trong `debian:trixie` qua đúng đường PPA: vendor → build `--offline` → kiểm multiarch + lintian): ① CI `ci-deb` XANH; ② PPA: owner làm MỘT LẦN account Ubuntu SSO + GPG key lên keyserver.ubuntu.com + "Create a new PPA" tên `textvn` (§4a `linux-distribution.md` — steps của owner, KHÔNG tự động hoá phần tài khoản); mỗi bản: TỰ ĐỘNG — `distro-publish.yml` chạy khi `release-candidate` của tag xanh, đẩy PPA (mọi series Ubuntu ≥ 22.04 LTS) + OBS (openSUSE, SLES 15 SP7, Debian 12/13) + COPR (Fedora + EPEL 8/9/10) và chờ build (§4c `linux-distribution.md`; secret thiếu ⇒ kênh đó bỏ qua) — kiểm run xanh, rồi `distro-install-check` (cài thật từ từng kho bằng lệnh của hướng dẫn) xanh; đường tay dự phòng `DEBSIGN_KEYID=<fpr> ./tools/release/prepare-ppa.sh --upload <series…>`; ③ Debian chính thức: ITP + mentors upload + email Debian Input Method Team — mẫu trong `docs/distros/debian-submission.md` (cần sponsor DD — quy trình cộng đồng, không phải button); ④ sau Launchpad build xong kiểm `launchpad.net/~hunglinhpt/+archive/ubuntu/textvn` có .deb amd64 + arm64. | link run ci-deb + trang PPA version mới |
| B8 | Bổ sung số liệu CI + link run vào `build-release-report.md` (mục bản mới), commit docs + graphify, push. Kiểm `ci-shared`/`ci-windows`/`ci-linux`/`repo-hygiene` xanh trên commit cuối. | link run + commit |
| B9 | Dọn dẹp (G14, G24): `scripts/clean-target.ps1 -Mode Workspace` xoá tệp dựng của bản cũ (kể cả khi bản này dựng trên CI), không process còn lại, `git status` sạch, memory dự án cập nhật nếu có bài học mới. | — |

## Bộ docs của một bản phát hành — chú thích từng file

| File | Nội dung bắt buộc |
|---|---|
| `CHANGELOG.md` | Entry `## [N.N.N] — date` theo [DOC-STYLE.md](../10-shared/DOC-STYLE.md) §4: tóm tắt cho người dùng, Mới / Thay đổi / Sửa lỗi (VI) rồi New / Changed / Fixed (EN), mã tra cứu trong ngoặc cuối dòng. **Không xóa entry cũ.** |
| Link compare cuối `CHANGELOG.md` | `[N.N.N]: https://github.com/hunglinhpt/TextVN/compare/v(N-1)...vN` — quên là link render chết (đã xảy ra). |
| `README.md` | Trước tag: 1 dòng bản mới ở "Các bản gần đây" / "Recent releases" (giữ 5 bản). Sau publish (B7b): số ở "Bản mới nhất" / "Latest release" và mọi link tải. Viết cho người dùng theo DOC-STYLE; bảng KPI và số liệu từ điển ở `docs/quality.md`, chi tiết kỹ thuật ở `docs/developer-guide.md`. README là MỘT file hai tiếng, VI và EN 1:1, không tách README.en.md (quyết định chủ repo 2026-10-24). |
| `packaging/linux/appstream/*.metainfo.xml` | `<release version="N.N.N" date="...">` đứng đầu `<releases>` (check-version-sync gate). |
| `docs/release/build-release-report.md` | Mục "Bản N.N.N": mục tiêu, bảng gate local (A1–A4 + số test + replay), bảng perf nếu đụng hot path, mục "Phát hành" (link release run, checksums pin, trạng thái CI), Trạng thái (còn thiếu gì để production). |
| Homebrew tap `hunglinhpt/homebrew-tap` | `Casks/textvn.rb` tự sync từ release (B7d — chạy tay `gh workflow run sync-cask.yml -R hunglinhpt/homebrew-tap` hoặc chờ cron 6 giờ); kiểm raw cask có đúng `version`/`sha256` bản mới. README + user-guide trỏ `brew install --cask hunglinhpt/tap/textvn` (không đổi mỗi bản — chỉ cask đổi). |
| AUR `packaging/arch/PKGBUILD` + `.SRCINFO` | Bump `pkgver` + `sha256sums` (hash source archive v<ver>) + `.SRCINFO` (sites 16–17 — `check-version-sync` chặn, E270), CI `ci-aur` xanh rồi `tools/release/publish-aur.sh` (B7e). README hàng Linux nhắc AUR khi đã publish. |
| `debian/` (PPA + Debian chính thức) | Bump `debian/changelog` (site 15 — check-version-sync chặn), CI `ci-deb` xanh, `tools/release/prepare-ppa.sh --upload` cho PPA (B7f); Debian chính thức theo `docs/distros/debian-submission.md`. |
| Common errors (`docs/specs/*`) | Lỗi mới gặp khi phát hành (build fail, CI flake mới, lỗi docs) → entry mới, không xoá entry cũ (G3). |

## Sự cố đã gặp khi phát hành — tra trước khi xử lý

| Mã | Triệu chứng | Nguyên nhân | Cách xử lý |
|---|---|---|---|
| R1 | clippy đỏ trên CI nhưng local "đã chạy" | chạy `cargo clippy … \| tail` trong chuỗi `&&` — pipe che exit code, chuỗi vẫn tiếp tục | KHÔNG pipe các lệnh gate; dùng `cargo xtask preflight` (Command::status, exit thật) hoặc `set -o pipefail` |
| R2 | job perf đỏ trên mọi commit | baseline-win.json đo bằng runner image cũ — runner mới chậm hơn trên micro-bench | re-record baseline TỪ SỐ ĐO CI (không dùng số máy local — hardware khác); bisect worktree commit cũ để chứng minh không phải code mới |
| R3 | `cargo xtask` báo "no such command" | chưa có alias | alias đã thêm ở `.cargo/config.toml`; nếu clone mới mà thiếu, dùng `cargo run -q -p xtask -- <cmd>` |
| R4 | Publish job fail ngay lập tức, log không có message | tag được push mà **quên bump version** — `test tag = Cargo.toml` trả 1 im lặng; artifact 0.2.10 trong run v0.2.11 | Publish job giờ in `FATAL: tag != version…` (2026-10-03); QUY TẮC: bump version (15 chỗ, `cargo xtask preflight` có version-sync) **trước khi** tag |
| R2-120c | `ci-aur` đỏ bước "Đối chiếu version" ("PKGBUILD version 0.2.62 ≠ Cargo.toml 0.2.63") và lần sau bước ".SRCINFO lệch" | `packaging/arch/PKGBUILD` + `.SRCINFO` là site 16-17 NẰM NGOÀI `check-version-sync` (15 site) — bump version quên pkgver/.SRCINFO-source | khi bump version: sửa CẢ `packaging/arch/PKGBUILD` (pkgver) + `.SRCINFO` (pkgver VÀ dòng `source`, hash giữ — ci-aur tự thay hash local); thêm 2 file này vào lệnh bump. **Tái diễn v0.2.85 (2026-11-22): BƯỚC PIN HASH post-publish cũng vậy** — `sha256sums` nằm ở CẢ PKGBUILD lẫn `.SRCINFO`; sửa mỗi PKGBUILD → ci-aur đỏ ".SRCINFO lệch" ngay tại dòng `sha256sums` (run đỏ 45003397364, fix `97b8c5a5`). Khi pin hash: thay hash TRONG CẢ HAI file rồi mới push |
| R2-120b | `ci-aur` đỏ ở bước `makepkg` check() — test `prediction_perf` fail "prefix con: 62µs" trên runner Arch, máy dev chỉ 42µs | cap 50µs đo trên máy-dev, runner CI chậm hơn ~1.5× (CPU khác) — cap sát máy-dev không dựng được trên runner | cap perf-test phải chặn HỒI QUY CẤU TRÚC (O(n²) = hàng chục ms), không phải đo chính xác — nới 500µs + in số thật qua `println` để đối chiếu (core/tests/prediction_perf.rs) |
| R5 | **`release-candidate` `conclusion=startup_failure`, 0 job, log trống** — workflow hoàn toàn hợp lệ (YAML parse OK, không tab/control char) | **Secret chứa DỮ LIỆU NHỊ PHÂN có byte NUL** (2026-10-07: `gpg --export-secret-keys` **thiếu `--armor`** → 298 byte thô, 6 NUL). Runner không materialize được env value chứa NUL → GitHub fail ngay bước tạo run (trước cả khi job tồn tại) nên KHÔNG có log để đọc. Bisect đúng cách: dispatch thủ công + thay `${{ secrets.X }}` bằng secret khác/rỗng — run chỉ fail khi tham chiếu secret hỏng | QUY TẮC: mọi secret là văn bản phải **armored/text** — kiểm trước khi set: `LC_ALL=C grep -qPa '\x00' "$f" && echo "HAS NUL"`; với GPG luôn `--armor` ở cả `--export` lẫn `--export-secret-keys`; tái tạo secret (`gh secret delete` + `gh secret set`) là fix. Chẩn đoán nhanh khi startup_failure: thêm tạm `workflow_dispatch` + `gh api -X POST .../dispatches` (chạy được trên nhánh main, không cần tag) |
| R6 | **Release sau v0.2.29 (v0.2.30, v0.2.31…) mất huy hiệu "Verified" trên commit/tag** (2026-10-11) | v0.2.29 trỏ vào merge commit PR #7 do GitHub (web-flow) ký → Verified. v0.2.30/0.2.31 trỏ vào commit **tạo ở máy local và push thẳng lên main** (chưa cấu hình ký: `%G?=N`, API `reason: unsigned`), và **tag annotated cũng không ký** (`git tag -a`). Chữ ký GPG/cosign của *asset* (`.asc`, `.cosign.*`, `SHA256SUMS.txt`) vẫn đủ ở mọi bản — chỉ badge git-signature mất | Đăng ký SSH key dạng **Signing Key** (GitHub → Settings → SSH and GPG keys; hoặc `gh auth refresh -s admin:ssh_signing_key` + `gh ssh-key add <pub> --type signing`), cấu hình: `git config gpg.format ssh`, `user.signingkey <pub>`, `commit.gpgsign true`, `tag.gpgsign true`; email commit phải là email đã xác minh của tài khoản. **Không thể sửa ngược** tag cũ nếu không viết lại lịch sử → bản kế tiếp (0.2.32) tag bằng `git tag -s`. Gate: publish job (`release.yml`) đọc `commit.verification` + `git/tags/*.verification` và dừng nếu không `verified` (ngoại lệ có chủ đích: repo variable `ALLOW_UNVERIFIED_GIT_SIGNATURE=true`) |
| R7 | **Job macOS (`ci-shared` test macos-latest, `ci-macos` staticlib/replay/swift x86_64) `cancelled` đúng ~15 phút sau khi bắt đầu** dù `timeout-minutes` 30–60 (2026-10-26, commit `17991285` và commit release `79715754` — commit chỉ đổi version/docs) | Hạ tầng runner macOS của GitHub (không phải timeout của job, không có commit mới đè lên); các job macOS khác cùng run vẫn xanh | `gh run rerun <run-id> --failed` cho TỪNG workflow có job bị huỷ, chờ xanh rồi mới tag (B3 — không tag khi còn đỏ); ghi run id lần chạy lại vào build-release-report. **Từ 2026-12-25** `ci-rerun.yml` tự chạy lại cho `ci-macos` và `ci-shared` (chỉ khi mọi job chưa xanh đều do hạ tầng: không được cấp máy, hoặc máy đứng ở bước chuẩn bị tới hết giờ như run 51718728319; job hỏng thật để nguyên), nên không còn phụ thuộc máy của người làm: đêm 24-25/12 máy đó ngủ từ 4:13 đến 7:51, main đỏ suốt thời gian ấy. Việc không cần arm64 đã chuyển sang máy Mac Intel. `release.yml` vẫn chạy lại bằng tay |
| R8 | **`release-candidate` job `publish` đỏ `HTTP 500 (https://api.github.com/repos/hunglinhpt/TextVN/releases)`** ngay bước `gh release create --draft`, mọi job build/E2E xanh (2026-11-25, v0.2.89 run 45645420067); `gh run rerun <id> --failed` cũng trả `HTTP 500 (…/rerun-failed-jobs)` | Sự cố hạ tầng GitHub (githubstatus: *Partial/Major System Outage* — Actions, API, Issues) — không phải lỗi workflow. Lệnh rerun trả 500 nhưng **vẫn được nhận**: run lên `attempt` 2 rồi 3 dù terminal báo lỗi | Kiểm `curl -s https://www.githubstatus.com/api/v2/summary.json` trước; sau mỗi lần rerun báo lỗi luôn xem `gh run view <id> --json attempt,status,conclusion` TRƯỚC khi rerun tiếp (tránh chạy chồng publish). Draft-first + `--clobber` khiến rerun an toàn; lần 3 xanh 10/10, 34 asset |
| R9 | **Mục `0.2.96` trong `debian/changelog` không có dòng chữ ký ` -- Tên <email>  ngày`** (phát hiện khi soạn v0.2.97, 2026-11-29) | Bump tay chép đoạn mô tả của mục trước nhưng bỏ sót dòng trailer; `check-version-sync` chỉ đọc version trong ngoặc của mục đầu, `ci-deb` build từ mục đầu nên vẫn xanh — dpkg-parsechangelog gộp mục 0.2.96 với mục 0.2.95 | `check-version-sync` giờ kiểm MỌI mục có trailer (`debian_entries_without_trailer`, test `r9_debian_changelog_moi_muc_co_dong_chu_ky`); v0.2.97 bổ sung trailer cho mục 0.2.96 |

| Triệu chứng | Nguyên nhân | Xử lý |
|---|---|---|
| `startup_failure` không log | (xem R5 — secret nhị phân/NUL; hoặc workflow file lỗi chuẩn GitHub dù PyYAML qua) | Bisect bằng `workflow_dispatch` trên main: khôi phục file known-good rồi thêm lại từng khối; loại secret khỏi env để cô lập |
| `ci-shared` job "Windows package" đỏ: notepad nhận `[]` hoặc wordpad thiếu/dư ký tự | Nhiễu runner GHA dùng chung (B5, `win-test-common-errors.md`) | `gh run rerun <id> --failed`; đỏ ≥2 lần liên tiếp trên cùng commit mới điều tra thật |
| Job `perf regression` đỏ | `continue-on-error: true` theo thiết kế — nhiễu runner 2 vCPU; gate cứng chạy self-hosted (RW5) | Không chặn release; đo local nếu muốn số sạch |
| Run CI của commit code bị `cancelled` | Push docs/graphify sau commit code (concurrency) | Kể từ 2026-10-01: ci-shared không còn cancel-in-progress trên main + bỏ qua push chỉ-docs; nếu vẫn dính, push commit rỗng `git commit --allow-empty -m "chore: retrigger CI"` là cách cuối |
| Publish fail lúc upload asset | Mạng/quota runner | Rerun workflow — release ở trạng thái draft được phép upload tiếp (`--clobber`); chỉ release đã public mới bị chặn ghi đè |
| `check-version-sync` fail | Bump thiếu chỗ (17 chỗ ghi tay + `Cargo.lock` + hash AUR/Homebrew, E270) | Sửa đúng file báo lỗi; nguyên tắc: Cargo.toml trước + `cargo update --workspace`, xtask báo tên từng file |
| `source_tree_clean=false` bị publish job chặn | Đã tag khi tree dirty | Tag lại: xóa tag (`git push origin :vN.N.N` + `git tag -d`), commit sạch, tag lại |
| Release run fail ở job macos: `library 'textvn_ffi' not found` | `swift test` chạy trước `scripts/build-macos.sh` — test của macos-app link `libtextvn_ffi` từ `adapters/macos-imk/lib` do build-macos.sh dựng | Thứ tự bắt buộc job macos của release.yml: **build-macos.sh → swift test → package-macos-pkg.sh** (test vẫn trước package) |

## Bằng chứng quy trình chạy thành công

| Bản | Tag → run | Kết quả |
|---|---|---|
| v0.2.0 | `4f01cc1` → release run 2026-09-30 | publish đủ asset Windows, pre-release |
| v0.2.1 | `8216070` → [release-candidate #36719431897](https://github.com/hunglinhpt/TextVN/actions/runs/36719431897) | 7 asset, CI 3 nền tảng xanh, checksums khớp |
| v0.2.2 | `96083d5` → [release-candidate #36745978568](https://github.com/hunglinhpt/TextVN/actions/runs/36745978568) | 4/4 job xanh, 7 asset, validate `RELEASE_REPORT.json` pass, checksums pin trong build-release-report |

v0.2.3 trở đi phát hành theo đúng checklist này (G16).
