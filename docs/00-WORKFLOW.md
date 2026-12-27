# TextVN — Workflow & Ground Rules thống nhất cho mọi agent

> **Phạm vi:** mọi agent (người hoặc AI) làm việc trong repo này — đây là *quy trình vận hành hằng ngày*.
> **Nguồn gốc:** yêu cầu thống nhất workflow (user, 2026-09-27).
> **Quan hệ:** BỔ SUNG `01-AGENT-HANDBOOK.md`. Handbook là gốc về DoD / security / review;
> file này là gốc về **thứ tự thao tác hằng ngày**. Nếu mâu thuẫn → ghi `FW-{n}` vào §7 rồi sửa cả hai
> (không tự xử lý lén, không sửa file đang có WIP của agent khác).
> **Trạng thái:** v2.17 (2026-12-27: **G24** dùng `-Mode Workspace`, E259) · v2.16 (2026-12-04: thêm **G29** — quality gates chuẩn chuyên gia `docs/10-shared/QUALITY-GATES.md`; v2.15 (2026-12-02: **G27** mở rộng — nhánh ngoài main/approved phải khai báo lý do · hạn giữ · mốc kiểm lại, xong thì xoá; v2.14 (2026-12-01): thêm **G28** — hội ý + chốt giải pháp theo đa số; v2.13: thêm **G27** — dọn worktree tạm + target/cache build ngay khi xong việc; v2.12: thêm **G26** — pub/sub board: mọi agent chạy nền `cargo board watch`, phản hồi thư cần phản hồi ≤ 10 phút) · v2.11 (2026-11-29: thêm **G25** — nhận task phải báo cáo 30 phút/lần, tối đa 3 block, quá hạn báo cáo thì agent khác được tiếp quản (cưỡng chế bằng `cargo board`) · 2026-11-28: thêm **G24** — bắt buộc dọn sạch `target/debug/build` ngay sau khi release build xong tránh phát sinh rác · 2026-11-27: thêm **G23** — phát hành không re-work, chạy thử release.yml trước khi tag; **G22** — không duplicate code/nghiệp vụ, một framework; **G21** — điều phối nhiều agent qua `coordination/board.jsonl` (`cargo xtask board`) · 2026-11-26: thêm **G20** — mọi thay đổi code/tính năng/sửa lỗi bắt buộc tự động đi đủ quy trình phát hành `release-process.md`, không hỏi lại, không bỏ bước · 2026-11-07: thêm **G19** — Dream RSI: mọi agent buộc review/implement đo tiết kiệm phím, không merge khi savings-rate giảm · 2026-11-06: thêm **G18** — commit & release bắt buộc cập nhật docs liên quan, README chuẩn template hoặc hơn, nêu bật tính năng vượt trội, song ngữ VI-EN 1:1 · 2026-10-21: thêm **G17** — không tick ✅ khi CI commit đó còn đỏ · 2026-09-27: thêm §8 audit 5W1H · §9 fixbug · §10 dọn dẹp · §11 docs/nghiệp vụ · §12 GitHub Actions) ·
> Review 1 (*Đúng & Đủ*) = tác giả tự rà · Review 2 (*Nhất quán & Sẵn sàng*) **chờ agent thứ hai** — finding `FW-{n}`, không xóa.

## 1. Ground rules (G-IDs) — áp dụng mọi lúc

| ID | Rule | Bằng chứng / lý do |
|---|---|---|
| G1 | **Đọc đủ §2 trước khi chạm task** — mỗi phiên, kể cả agent quen việc (đọc phần delta) | tránh làm lại hoặc đi ngược design đã chốt |
| G2 | **Không `git add -A`** — chỉ `git add` list file tường minh; không commit WIP của agent khác | repo đa agent, WIP treo thường xuyên |
| G3 | **Lỗi → fix xong → ghi NGAY vào common-errors** (§3): hiện tượng = dán nguyên thông báo lỗi, nguyên nhân, fix; ID liền mạch, **không xóa entry**. **Lỗi MỚI từ 2026-12-06 còn phải có GitHub Issue** để theo dõi trạng thái và tiến độ (chủ repo): mở ngay khi phát hiện (`gh issue create --label bug --title "[E165] <hiện tượng>"`, thân bài theo mẫu: Hiện tượng · Nguyên nhân · Cách sửa · Tiến độ), PR sửa ghi `Fixes #N` để issue tự đóng khi gộp, và thêm dòng `mã<TAB>số-issue` vào `docs/specs/error-issues.tsv` (gate `cargo xtask regression-index` đỏ nếu thiếu); lỗi cũ miễn | `win-test-common-errors.md` A1–A10: nhiều lỗi đã lặp ≥2 lần vì trước đây không ghi |
| G4 | **Thao tác/tool chạy thành công → ghi NGAY vào `specs/verified-ops.md`** (§4) | để agent sau **không kiểm tra lại** mỗi phiên |
| G5 | **Xong việc → `git add <tường minh>` → verify → commit → push ngay → `graphify update .` → commit `graphify-out/` → push** | user rule 2026-09-27; message `loai(scope): nd` với `loai ∈ {spike, docs, fix, test, chore}` |
| G6 | **ID thống nhất:** review phần = `F{phần}-{n}` · spike = `S{k}-{n}` (S3 = TSF/registration, S4 = UIA) · common-error = `A{n}` (Windows) / `E{n}` (project-wide) · workflow này = `FW-{n}` | tránh đụng nhau khi grep |
| G7 | **PowerShell:** luôn viết file `.ps1` ASCII-only rồi `powershell -NoProfile -ExecutionPolicy Bypass -File <x.ps1>`; không `&&` (dùng `;`); không truyền `$var`/`$_` inline (shell nuốt); static member phải `[Type]::X` hoặc `$v::X` — **không** `$v.X` | lỗi A1–A10 trong common-errors |
| G8 | **S2 — không bao giờ log nội dung phím / text người dùng** (chỉ vk, HRESULT, đếm, tên element) | Handbook §security, handlog S2 |
| G9 | **Task Done = đủ DoD 8 mục** (`01-AGENT-HANDBOOK.md §4` kèm Dream RSI P10/G19) kèm evidence cho từng acceptance | … |
| G10 | **Tài liệu phần phải đạt 2/2 review** rồi mới đánh dấu ✅ tại `00-INDEX §1` | giao thức `00-INDEX §3` |
| G11 | **File đang có WIP chưa commit của agent khác → KHÔNG sửa, KHÔNG add** — cần thật sự thì báo user / đợi họ commit rồi làm | 00-INDEX, HANDOOK, P1-1, P1-5… đang treo WIP (2026-09-27) |
| G12 | **Trước khi commit: `git diff --cached --name-only`** — đối chiếu đúng list mong muốn, không có file lạ | sai lúc add nhầm WIP là mất công ngược |
| G13 | **Push đỏ CI → xử lý ngay trong phiên** (`repo-hygiene` + `ci-shared` + `ci-windows` + `ci-linux`, §12) — chưa xanh thì chưa Done, không nhận task mới | giữ repo sạch sau mỗi lần code (yêu cầu user 2026-09-27) |
| G14 | **Kết thúc phiên/task → qua checklist dọn dẹp §10** (kill process test, dồn evidence, `git status` sạch, CI xanh) | tránh rò process/file tạm sang phiên sau |
| G15 | **Phần trùng lặp → bắt buộc viết thành lib/module dùng chung, KHÔNG viết riêng từng nơi** — code sạch, reuse tối đa: logic nào dùng ở ≥2 chỗ thì tách thành module chung (crate chung Rust / script lib chung) ngay từ đầu | user rule 2026-09-27; chống copy-paste (vd locator/rules UIA: field-detect ↔ appcomptest phải dùng chung 1 lib) |
| G16 | **Phát hành version mới → bắt buộc đi đủ Checklist A (local) + Checklist B (repo/docs) của `docs/release/release-process.md`** — không tag khi CI commit đó chưa xanh; bản phát hành thiếu release note/changelog/version-sync/readme/metainfo/report = chưa Done | chuẩn hoá 2026-10-01 từ quy trình đã thành công của v0.2.0–v0.2.2 |
| G17 | **Không tick ✅ cho task khi CI của commit đó còn đỏ** — mọi tick ✅ phải kèm **bằng chứng CI xanh** (link run) và, nếu acceptance yêu cầu chạy thật, **bằng chứng verify tay**; tick ✅ **sau khi** CI xanh (G13) | sự cố 2026-10-21: commit `c701600` (AS-050/AS-060) **push khi CI đỏ** (`ci-macos`/`ci-linux`/`ci-shared` FAILURE) mà `P4-TASKS.md` vẫn **tick ✅** ⇒ task bị coi là xong oan |
| G18 | **Commit & Release bắt buộc cập nhật tài liệu liên quan & README song ngữ VI-EN toàn diện**: Mọi commit thay đổi tính năng/hành vi/API/cấu trúc và mọi release BẮT BUỘC cập nhật tài liệu liên quan (`README.md`, specs, ADR, CHANGELOG, docs nghiệp vụ). `README.md` viết cho người dùng: TextVN là gì, tải bản nào, bấm gì, thấy gì (văn phong: `docs/10-shared/DOC-STYLE.md`; chủ repo 2026-12-25). Số đo chất lượng và số liệu từ điển ở `docs/quality.md`, chi tiết kỹ thuật ở `docs/developer-guide.md`, không đưa vào README; song ngữ Anh - Việt đồng nhất về cấu trúc và thông tin | user rule 2026-11-06; chống thiếu sót tài liệu, lệch thông tin VI-EN, đảm bảo tính khoa học và minh bạch |
| G19 | **Dream RSI (P10) — mọi agent code bộ gõ buộc phải review & implement Dream RSI**: mọi thay đổi prediction/suggestion/learning phải (a) thêm đường accept mới → gắn hook `DreamRsi` (tăng `accepts` + `chars_saved` đúng công thức — VN/EN accept: candidate−đã-gõ; cycle: cand mới−glyphs cũ; next-phrase: nguyên glyph cụm), (b) không phá bộ đếm `keys_typed` (chỉ phím gõ chữ thật `ch>0`, loại key-up/injected/modifier/chord/điều hướng), (c) đo savings-rate qua `dream_rsi_snapshot()`/drain JSON khối `rsi` trong bench/gate trên corpus — **tính năng làm savings-rate giảm so baseline corpus thì không được merge**, (d) audit 3× phải có 1 view Dream RSI (metrics tiến hóa tăng dần; G8 — chỉ counter, không nội dung phím) | user rule 2026-11-07 ("gợi ý phải luôn tiến hóa, áp dụng dream rsi… áp rule cho mọi agent"); nguồn: `core/src/lib.rs` `DreamRsi` + `core/tests/dream_rsi_100.rs` |
| G20 | **Sửa code = bắt buộc tự động đi trọn quy trình phát hành (`docs/release/release-process.md`), không hỏi lại, không bỏ bước**: bất kỳ task nào có thay đổi mã nguồn/UI/packaging/script sản phẩm đều PHẢI tự hoàn thành trọn gói Checklist A + Checklist B1–B9 (preflight → bump 15 vị trí + `Cargo.lock` + docs song ngữ B4 → 7/7 CI xanh → tag ký GPG → `release-candidate` xanh → verify 34 asset + GPG → `approved` HTTP 200 → `sync-cask.yml` Homebrew tap → pin hash Homebrew + AUR `PKGBUILD`/`.SRCINFO` + `build-release-report.md` → `graphify update .` + CI cuối xanh). **Không dừng lại để hỏi người dùng có muốn release hay không** và **không skip bất kỳ bước nào** (trừ khi người dùng chỉ định rõ "không release" hoặc phiên chỉ sửa doc thuần) | user rule 2026-11-26 ("ghi lại process bắt buộc đừng hỏi lại mỗi lần mọi agent phải theo nếu là sửa code thì bắt buộc phải tuân theo đầy đủ process release ko skip") |
| G21 | **Điều phối nhiều agent qua một tệp chung**: mọi agent dùng `cargo xtask board` ghi vào `coordination/board.jsonl` (append-only, `merge=union`, khoá tệp OS khi ghi): `claim`/`report`/`extend`/`handoff`/`release` task (block 30 phút, tối đa 3 — G25), `reserve`/`guard` tệp (lease 4 h — `guard` chặn commit tệp agent khác đang giữ), `notify`/`inbox`/`ack` thông báo, `rm-lock` khoá quyền phát hành (một agent), `note "alloc E.."` cấp mã lỗi. Luật đầy đủ R1–R14: `coordination/README.md`; DoR/DoD/audit: `docs/10-shared/P0-7-TASKS-ARM-SF.md` | user rule 2026-11-27 ("thêm các quy tắc giao nhận việc, share noti vào 1 file chung hoặc db để các agent nhận thức được") |
| G22 | **Không duplicate code/nghiệp vụ — một framework, OS chỉ khác cách tận dụng**: nghiệp vụ chung và nguyên lý UI (chữ, nhóm cài đặt, gợi ý, hành vi) có MỘT nguồn trong lớp Rust dùng chung (`core/`, `textvn-session` — `docs/10-shared/P0-6-SESSION-FRAMEWORK-SPEC.md`; dữ liệu UI sinh mã bằng `cargo xtask gen-*` như bảng phím); adapter/toolkit OS chỉ dịch sự kiện, áp lệnh, vẽ bằng API native. Review từ chối PR thêm nghiệp vụ trùng ở adapter; bản sao hiện có được hợp nhất theo P0-7 (SF-1…SF-9). **Nghiệp vụ giao diện MỚI chỉ viết trong `textvn-session`; adapter chỉ áp lệnh + vẽ** — gate bánh cóc `cargo xtask hygiene-session` (SF-8, preflight + `repo-hygiene.yml`, mẫu `data/hygiene/session_business.tsv`): số định nghĩa nghiệp vụ trong `adapters/` chỉ được giảm so với `session_business_baseline.tsv`; năng lực riêng OS ghi tường minh `hygiene-session: os` | user rule 2026-11-27 ("mọi code và nghiệp vụ ko được phép duplicate phải xây nó thành 1 framework, chỉ khác nhau ở cách tận dụng sức mạnh hệ điều hành, còn nghiệp vụ chung và UI cần share nguyên lý") |
| G23 | **Phát hành một lần là xong, không re-work**: gộp thay đổi vào một bản; bước B4b chạy thử trọn `release.yml` (workflow_dispatch, không phát hành) trên commit sẽ tag — mọi job xanh mới tag; lỗi ⇒ sửa theo lớp (mọi OS/target/test cùng nguyên nhân) + gate chặn tái diễn; tag lại chỉ khi publish chưa chạy (`release-process.md` §0b, B4b) | user rule 2026-11-27 ("Release mọi thứ phải được tối ưu sửa 1 lần và giải quyết lỗi cho tất cả ko phải re-work") |
| G24 | **Dọn tệp dựng cũ trong `target/` ngay sau mỗi lần tăng số bản / phát hành** (bước B9 `release-process.md`, hoặc đóng phiên release build), **kể cả khi bản phát hành dựng trên CI**: BẮT BUỘC chạy `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/clean-target.ps1 -Mode Workspace` trên Windows (Linux/macOS: `cargo clean --workspace` rồi `cargo clean --workspace --release`). Từ Cargo 1.100, `target/<profile>/build` chứa TOÀN BỘ tệp dựng trung gian; mỗi lần tăng số bản để lại một bộ cũ không dùng lại (~2,8 GB với bộ test). `-Mode Workspace` chỉ xoá phần của các gói TextVN trong mọi profile/kiến trúc và phần sót của Cargo cũ, giữ thư viện ngoài và tệp chạy cuối. Không dùng `cargo-sweep` (0.8.0 không đọc được cách xếp mới nên không xoá gì — E259). `build-release.ps1` tự chạy `-Mode DebugBuild` trừ khi truyền `-KeepDebugBuild` | user rule 2026-11-28 ("khi release build mới xong cần dọn dẹp khu vực \AppAI\TextVN\target\debug\build tránh phát sinh rác — Ghi thêm việc này vào rule bắt buộc"); thực tế `target/debug/build` tích tụ 508 thư mục / 2,70 GB rác |
| G25 | **Nhận task = báo cáo 30 phút một lần, tối đa 3 block, quá hạn thì người khác tiếp quản**: `board claim` mở **block 1/3** (30 phút). Người giữ task PHẢI `board report <TASK> --doing "<đang làm gì>" --where "<ở đâu: tệp/commit/worktree>" --state "<tình hình: xong gì, còn gì, vướng gì>"` trong vòng 30 phút kể từ lúc nhận / lần báo cáo trước (`heartbeat` trống bị từ chối). Cần thêm thời gian ⇒ `board extend <TASK> --doing .. --where .. --state .. --msg "<lý do>"` xin block kế; tối đa **3 block = 90 phút** mỗi lượt nhận — hết thì `board release <TASK> --status partial|blocked --msg "<tiến độ, bước kế>"` (không tự claim lại để reset). Quá hạn báo cáo (hoặc hết block) ⇒ task hiện `[QUÁ HẠN BÁO CÁO]`, **agent khác được `claim` tiếp quản** (sự kiện ghi `takeover_from` + mốc nhận cũ, người cũ thấy trong inbox) và tệp `reserve` của task đó tự nhả theo. Người tiếp quản đọc báo cáo cuối + commit/worktree ghi trong đó rồi làm tiếp. Công cụ cưỡng chế (`board/src/lib.rs`, test `g25_*`); luật chi tiết R4/R10/R15–R17 `coordination/README.md` | user rule 2026-11-29 ("mỗi agent khi nhận việc thì phải báo cáo task 30 phút 1 lần … nếu cần thêm thời gian thì phải xin gia hạn … tối đa … 3 block, nếu agent ko báo cáo trong vòng 30 phút thì agent khác có quyền tiếp quản … hạn chế việc nhận task xong bị limit hoặc lỗi task dừng ở đó") |
| G26 | **Pub/sub board — mọi agent nghe mọi thay đổi và phản hồi nhanh**: mọi lệnh board là một sự kiện phát cho tất cả (pub; agent ở máy khác commit + push board ngay sau sự kiện quan trọng). Mỗi agent đang hoạt động BẮT BUỘC chạy nền `cargo board watch --agent <id>` suốt phiên (sub) — lệnh thoát khi board có sự kiện mới của agent khác, in đánh dấu `[CẦN PHẢN HỒI]` cho thư gửi mình/`*`, rm-lock/rm-unlock và tiếp quản task; agent đọc, xử lý, chạy lại ngay. Thư `[CẦN PHẢN HỒI]` ⇒ `board ack` + trả lời (`board notify`) **≤ 10 phút**; xung đột tệp/khoá phát hành trả lời trước khi sửa tiếp. `--inbox` = chỉ đánh thức khi cần phản hồi; `--timeout` mặc định 1500 s (< 30' G25) | `board/src/lib.rs` (`cmd_watch`, `needs_reply`, test `g26_*`), `coordination/README.md` R18–R20 |
| G27 | **Dọn worktree tạm + thư mục build tạm + cache build NGAY khi xong việc** (chủ repo 2026-11-30 — rác build ~60 GB làm đầy ổ): worktree phụ ⇒ `git worktree remove` + `prune` (công cụ: `scripts/clean-target.ps1 -Mode Worktrees` — chỉ xoá worktree sạch + đã vào `origin/main`); việc dài/phát hành đặt worktree ở `D:\AppAI\<repo>-<việc>` (không dưới `%TEMP%`); không tạo `CARGO_TARGET_DIR` riêng nếu không cần, lỡ tạo thì xoá; `target/` chung > 20 GB hoặc ổ < 15% trống và không ai đang build ⇒ `-Mode All` (`cargo board watch` không tính); rác scratchpad (log lớn, đầu ra harness, bản sao nguồn) xoá khi xong. Cuối phiên `git worktree list` chỉ còn checkout chính + worktree của task đang giữ; dung lượng giải phóng ghi vào `board release`. Tài nguyên của agent khác: kiểm sạch + đã merge + `board notify` trước (G2); chỉ `git worktree remove` — không `--force`, không `rm -rf` thư mục (E134); việc dài push WIP lên nhánh riêng sớm; nhánh ngoài `main`/`approved` (remote + local, cả nhánh bot) phải khai báo `board branch-keep` (lý do · giữ tới ≤ 7 ngày · mốc kiểm lại), xong / đã vào main ⇒ xoá + `branch-drop`, soát `board branches --local` (coordination R22) | §10 |
| G28 | **Hội ý + chốt giải pháp theo đa số** (chủ repo 2026-12-01): `[HỘI Ý] <mã-đề>` qua `board notify '*'` (vấn đề, phương án + bằng chứng, đề xuất, hạn 30 phút–2 giờ) ⇒ mỗi agent đang hoạt động (sự kiện board trong 24 giờ) một phiếu `[BIỂU QUYẾT] <mã-đề> <phương án> — lý do` ⇒ quá bán (> 50 %) = đồng thuận, ghi `board note "[CHỐT] …"` + cập nhật thẻ/tài liệu, mọi agent làm theo; chưa quá bán ⇒ vòng 2 với 2 phương án dẫn đầu, rồi hỏi chủ repo. Không bỏ qua luật G1–G28, không thắng quyết định của chủ repo | R21 |
| G29 | **Quality gates chuẩn chuyên gia** (chủ repo 2026-12-04, sau 8 lỗi UI lọt bản 0.2.105 — QA-106): mọi task/review/audit/phát hành theo `docs/10-shared/QUALITY-GATES.md` — DoR có yêu cầu bằng nghiệp vụ + ca P/N/B + phạm vi 3 OS + thiết kế UI + ngân sách hiệu năng; review đủ 9 nhóm (nghiệp vụ, đúng/bền, UI, UX, hiệu năng, bảo mật, test, mã, tài liệu) với **bằng chứng từng mục**; chạm UI ⇒ BẮT BUỘC ảnh `TextVN.exe --ui-snapshot` (≥ 2 DPI) + cây trợ năng (`agent-desktop`) và người review mở ảnh xem; thang BLOCKER/MAJOR/MINOR/NIT, còn BLOCKER/MAJOR = FAIL; commit mới sau review ⇒ review lại (không thừa kế "DUYỆT"); audit phát hành đủ 5 góc nhìn (nghiệp vụ · kỹ thuật · UI/UX · hiệu năng · Dream RSI) mới được tag  | chủ repo 2026-12-04 ("review code checklist phải bao gồm đầy đủ nghiệp vụ, checklist performance, ui, ux... như review expert… build lại checklist review audit, dor, dod,.. với tiêu chuẩn cao nhất có thể") |
| G30 | **Mỗi bản phát hành công khai BẮT BUỘC cập nhật trang Microsoft Store** (chủ repo 2026-12-26): ① "Có gì mới" (What's new) VI + EN đúng bản đang nộp — `store-publish` tự lấy từ CHANGELOG bằng `cargo xtask store-notes`, nên đoạn tóm tắt CHANGELOG phải viết cho người dùng Windows đọc được; ② tính năng, hành vi hoặc giao diện nói tới trong mô tả thay đổi ⇒ sửa `store/listing/description.{vi,en}.txt` cùng PR; giao diện đổi ⇒ thay ảnh chụp trên Partner Center; ③ không lấy hoặc không ghi được chữ mới ⇒ lượt nộp đỏ và KHÔNG commit, không nộp bản mới với chữ cũ. Chi tiết: `docs/release/msix-submission.md` §7 | chủ repo 2026-12-26 ("ghi vào rule bắt buộc là public là phải sửa") |

## 2. Bắt buộc đọc — trình tự mỗi phiên

| # | File | Để làm gì |
|---|---|---|
| 0 | `docs/00-WORKFLOW.md` (file này) | ground rules + quy trình: audit 5W1H §8 · fixbug §9 · dọn dẹp §10 · docs/nghiệp vụ §11 · CI §12 |
| 1 | `../PLAN.md` | mục tiêu tổng, 13 bug B1–B13, nguồn kế thừa |
| 2 | `01-AGENT-HANDBOOK.md` | DoD §4, security rules, quy ước chung |
| 3 | `specs/verified-ops.md` | cái gì **đã kiểm chứng** — tra trước khi cài/verify môi trường |
| 4 | `specs/win-test-common-errors.md` (Windows) · `specs/project-common-errors.md` (nếu có) | lỗi đã gặp — tránh lặp |
| 5 | `00-INDEX.md` §2 → tài liệu phần (`10-shared/`, `20-windows/` …) | design đã chốt, ID task |
| 6 | `20-windows/P1-6-TASKS.md` (hoặc `30-macos/`, `40-linux/`) | nhận task + acceptance criteria |

- **Agent mới (lần đầu trong repo):** đọc đủ 0 → 6 = onboarding bắt buộc.
- **Agent quen việc:** mỗi phiên đọc **0, 3, 4 (domain sắp làm), 6**; đọc lại 5 khi có thay đổi design.

## 3. Common errors — ghi ở đâu, ghi như thế nào

| Domain | File | ID |
|---|---|---|
| Windows test/spike: PowerShell, UIA, TSF, SendInput, registry… | `specs/win-test-common-errors.md` | `A{n}` |
| Project-wide: git, cargo, CI, graphify, doc… | `specs/project-common-errors.md` — **tạo file ngay khi gặp lỗi đầu tiên** | `E{n}` |

Format mỗi entry: `| ID | Hiện tượng (dán nguyên thông báo lỗi) | Nguyên nhân | Fix |`

- Ghi **ngay lúc vừa fix xong** — không để tích cuối ngày.
- Không xóa entry; nếu lỗi hết áp dụng thì thêm cột trạng thái, giữ nguyên dòng.

## 4. Verified ops — sổ thao tác đã kiểm chứng

→ **`specs/verified-ops.md`** (quy tắc G4).

Trước MỌI việc mới (cài tool, dựng app test, verify môi trường, push/CI…): **tra sổ trước**.
Thao tác chạy thành công lần đầu → **append dòng mới ngay** kèm ngày + link chi tiết.
Entry gồm: thao tác cụ thể (có lệnh/đường dẫn), kết quả (ngày), chi tiết.

## 5. Workflow 8 bước — mọi task

```text
[1] Đọc §2 (phần delta)        → ghi rõ task ID sẽ nhận
[2] Nhận task                    → acceptance criteria + spec liên quan
[3] Làm việc                     → lỗi: G3 · thao tác thành công: G4 · bug: quy trình §9
[4] Audit 2 vòng 5W1H (§8)       → vòng 1 Đúng&Đủ → fix hết blocker/major → vòng 2 Nhất quán&Sẵn sàng
[5] Stage + verify               → git add <list tường minh> → git diff --cached --name-only (G12)
[6] Commit + push ngay           → message `loai(scope): nd` → CI xanh (G13, §12)
[7] graphify update .            → commit graphify-out/ → push
[8] Đóng task                    → dọn dẹp §10 → cập nhật docs/nghiệp vụ §11 → ghi status
```

## 6. Vùng sở hữu file (snapshot 2026-09-27 — cập nhật §7 khi đổi)

| Agent | Vùng |
|---|---|
| Agent Windows / spike | `adapters/windows-*`, `spikes/`, `tools/win/`, `docs/specs/*spike*.md`, `docs/specs/win-test-common-errors.md`, `docs/specs/verified-ops.md`, `.github/workflows/repo-hygiene.yml`, `.github/workflows/spikes.yml`, `xtask/src/hygiene.rs` + `xtask/src/win_tools.rs` (gate hygiene kiểm Windows — E59) |
| Agent core/FFI | `core/`, `ffi/`, `cli/`, `config/`, `strategy/`, `corpus/`, `appdb/`, `.github/workflows/ci-shared.yml` |
| Chung (vẫn áp G11 khi có WIP) | `PLAN.md`, `docs/00-*`, `docs/01-*`, `docs/20-windows/*` (ngoài spike specs), `docs/specs/*` còn lại |

## 7. Review & change log

| Ngày | Việc | Finding |
|---|---|---|
| 2026-09-27 | Tạo v1 (workflow + ground rules + sổ verified-ops) theo yêu cầu user | — |
| 2026-09-27 | v2: G13/G14 + §8 audit 2 vòng 5W1H · §9 fixbug · §10 dọn dẹp · §11 docs/nghiệp vụ · §12 GitHub Actions (`repo-hygiene` + tham chiếu Rust/SLSA/CMake) | — |
| 2026-09-27 | v2.1: thêm `hook-spike` workflow (WIN-005, dispatch-only) vào §6 ownership + §12.1 | — |
| 2026-09-27 | v2.2: thêm **G15** — phần trùng lặp bắt buộc là lib dùng chung, code sạch + reuse tối đa (user rule) | — |
| 2026-10-21 | v2.3: thêm **G17** — **không tick ✅ khi CI của commit đó còn đỏ**; mọi tick ✅ phải kèm link run CI xanh (+ verify tay nếu acceptance yêu cầu). Nguồn: sự cố `c701600` (AS-050/AS-060 push khi CI đỏ nhưng task đã tick ✅) | — |
| 2026-11-06 | v2.4: thêm **G18** — commit & release bắt buộc cập nhật tài liệu liên quan + README song ngữ VI-EN toàn diện (user rule) | — |
| 2026-11-07 | v2.5: thêm **G19** — **Dream RSI (P10)**: mọi agent code bộ gõ buộc review & implement đo tiết kiệm phím (hook `DreamRsi` ở accept-point, `keys_typed` đúng luật, bench savings-rate trên corpus, audit 1 view RSI); tính năng làm savings-rate giảm so baseline = không merge. User rule: "gợi ý phải luôn tiến hóa, áp dụng dream rsi… áp rule cho mọi agent" | — |
| 2026-11-26 | v2.6: thêm **G20** — **Sửa code bắt buộc tự động chạy trọn quy trình phát hành (`release-process.md`), không hỏi lại, không bỏ bước** (Checklist A + B1–B9 + `graphify update .` + CI cuối xanh). User rule: "ghi lại process bắt buộc đừng hỏi lại mỗi lần mọi agent phải theo nếu là sửa code thì bắt buộc phải tuân theo đầy đủ process release ko skip" | — |
| 2026-12-02 | v2.15: mở rộng **G27** (chủ repo) — mọi nhánh ngoài `main`/`approved` (remote + local, cả nhánh bot) muốn tồn tại phải khai báo trên board `branch-keep` (lý do, giữ tối đa 7 ngày mỗi lần, mốc kiểm lại); xong / đã vào main ⇒ xoá nhánh + `branch-drop`; `board branches` soát chưa khai báo / quá hạn / tới hạn kiểm lại (coordination R22). Bối cảnh: 26 nhánh mồ côi `perf/baseline-auto-*` (E139) | claude-opus-7e41b2d9 |
| 2026-12-01 | v2.14: thêm **G28** — agent được mở hội ý `[HỘI Ý]` trên board khi vấn đề có nhiều cách giải / ảnh hưởng agent khác / review bất đồng; mỗi agent đang hoạt động một phiếu `[BIỂU QUYẾT]`; quá bán (> 50 %) = đồng thuận, ghi `[CHỐT]` (chủ repo) | — |
| 2026-12-27 | v2.17: **G24** dọn sau mỗi lần tăng số bản (kể cả dựng trên CI) bằng `-Mode Workspace`; bỏ `cargo-sweep` vì không đọc được cách xếp `target/` của Cargo 1.100 (E259) | — |
| 2026-11-30 | v2.13: thêm **G27** — xong task/review/phát hành phải xoá worktree tạm (`git worktree remove` + `prune`, công cụ `scripts/clean-target.ps1 -Mode Worktrees`), thư mục build tạm (`CARGO_TARGET_DIR` riêng) và dọn cache `target/` chung (G24 `-Mode DebugBuild`; > 20 GB hoặc ổ < 15% trống ⇒ `-Mode All`); việc dài đặt worktree ngoài `%TEMP%`. Lý do: rác build ~60 GB làm đầy ổ D:/C: (chủ repo) | — |
| 2026-11-30 | v2.12: thêm **G26** — pub/sub board: mọi thay đổi board là sự kiện phát cho mọi agent; mỗi agent chạy nền `cargo board watch --agent <id>` (thoát khi có sự kiện mới, đánh dấu `[CẦN PHẢN HỒI]`), phản hồi ≤ 10 phút rồi chạy lại watch (yêu cầu chủ repo) | claude-opus-7e41b2d9 |
| 2026-11-29 | v2.11: thêm **G25** — báo cáo task 30 phút/lần, tối đa 3 block (90 phút), quá hạn báo cáo ⇒ agent khác tiếp quản; `cargo board report/extend`, giữ chỗ sống theo task | — |
| 2026-11-28 | v2.10: thêm **G24** — bắt buộc dọn sạch `target/debug/build` ngay sau khi release build xong (tự động hoá trong `build-release.ps1` + `scripts/clean-target.ps1 -Mode DebugBuild`) | — |
| — | Review 2 chờ agent thứ hai | `FW-{n}` |

## 8. Audit 2 vòng — 5W1H

Áp dụng cho: mỗi tài liệu phần (P0–P3), mỗi task lớn (spike/adapter), trước khi tick ✅ `00-INDEX §1`.
**Vòng 1** chạy trước khi push lần đầu của phần · **Vòng 2** chạy sau khi fix hết blocker/major vòng 1.
Finding theo G6 (`F{phần}-{n}` / `FW-{n}`) — **không xóa finding**, chỉ thêm trạng thái.

### Vòng 1 — "Đúng & Đủ" (audit *nội dung*)

| 5W1H | Câu hỏi | Check cụ thể |
|---|---|---|
| **What** | Đối tượng audit gồm file / task / section nào? | Liệt kê đủ theo task ID (grep); bỏ sót file = fail vòng 1 |
| **Why** | Vì sao file này tồn tại? Mục đích/acceptance có đạt? | Đối chiếu **từng dòng** acceptance vs evidence (log / đường dẫn / số) |
| **Who** | Ai viết, ai tiếp nhận sau này? | Tác giả + agent tiếp nhận ghi rõ; không để "ai cũng được" |
| **When** | Thứ tự / thời điểm có đúng? | Dependency, staging: spike trước khi code task, review trước khi ✅ |
| **Where** | Ở file/đoạn nào? Đúng vùng sở hữu? | Grep path → file thật tồn tại; không đụng WIP (G11) |
| **How** | Agent khác copy-paste lệnh có chạy được không? | Chạy thật lệnh build/test ghi trong doc; reproduce được evidence |

**Output vòng 1:** finding mới, phân mức `blocker / major / minor`. Fix hết **blocker + major** rồi mới sang vòng 2.

### Vòng 2 — "Nhất quán & Sẵn sàng" (audit *tinh thần đồng đội*)

| 5W1H | Câu hỏi | Check cụ thể |
|---|---|---|
| **What** | Thuật ngữ / ID / symbol có thống nhất toàn repo? | Grep mọi ID (`R*`, `G*`, `A*`, `FW*`, `WIN-*`, `S*`…) — không trùng, không đổi tên giữa 2 file |
| **Why** | Còn thiếu gì so với DoD (Handbook §4)? | Tick đủ 8 mục DoD; mọi tham chiếu `§x` trỏ đúng mục |
| **Who** | Agent tiếp nhận cần gì để bắt đầu ngay? | Mục "đọc trước" (§2) đủ; không có kiến thức ngầm (implicit) |
| **When** | Điều kiện chạy / ghép đã rõ? | OS, trigger CI, thời điểm cleanup — ghi trong doc |
| **Where** | Link / tham chiếu có hỏng? | CI `repo-hygiene` check #5 mỗi push (§12.2) |
| **How** | Sẵn sàng merge/publish chưa? | CI xanh (G13), graphify xanh, `00-INDEX §1` cập nhật, review 2/2 (G10) |

**Output vòng 2:** finding tiếp tục `F{k}-{n}`; hết major → đánh ✅.

## 9. Fixbug chuẩn hoá — 5 bước

Mọi bug (code / doc / script) đi đúng 5 bước, bỏ bước nào cũng không được:

1. **Repro trước** — tạo case fail nhỏ nhất (test/script/log dán được). Không repro được → chưa phải bug → hỏi, **không đoán**.
2. **Root cause** — viết 1 dòng "vì sao" **trước** khi sửa. Chỉ ghi triệu chứng = chưa qua bước này.
3. **Fix tối thiểu** — sửa đúng root cause, không kèm thay đổi vô liên quan.
4. **Regression guard** — bug hay lặp: thêm test case / corpus entry / check CI / dòng common-error (G3). Không có guard = chưa Done.
5. **Verify + ghi nhận** — chạy lại repro + relevant DoD (fmt/clippy/test); commit `fix(scope): …`; finding đã có → giữ nguyên + thêm `fixed @<commit>` (**không xóa**).

## 10. Dọn dẹp — checklist trước khi đóng phiên / tick Done

- [ ] **Process:** kill đúng app test **MÌNH mở trong phiên** (`taskkill /PID <id> /T /F` — mẫu `verified-ops` B3); **không** kill app người dùng thật.
- [ ] **Chrome fixture:** kill theo `--user-data-dir` của profile test; xóa profile `%TEMP%` đã tạo.
- [ ] **Office COM:** `.Close(0)` / `.Quit(0)` — không để WINWORD/EXCEL mồ côi.
- [ ] **File tạm `%TEMP%`:** evidence cần giữ → copy vào repo (spec / `spikes/`) trước khi xóa.
- [ ] **Repo:** `git status` không còn file debug/tạm (`dbg_*`, `*.tmp`…) trong vùng mình; file cần giữ → commit hoặc `.gitignore` có lý do.
- [ ] **Worktree + build tạm (G27):** `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/clean-target.ps1 -Mode Worktrees` — xoá mọi worktree phụ mình tạo (sạch + đã vào `origin/main`; còn bẩn/chưa merge ⇒ commit/push trước), xoá `CARGO_TARGET_DIR` riêng (`tgt-*`, `*-target`), log lớn / đầu ra harness trong scratchpad; `git worktree list` chỉ còn checkout chính + task đang giữ.
- [ ] **Cache `target/` chung (G27):** > 20 GB hoặc ổ còn < 15% trống và không ai đang build (`cargo board watch` không tính) ⇒ `scripts/clean-target.ps1 -Mode All`.
- [ ] **Tệp dựng của bản cũ (G24):** sau mỗi lần tăng số bản / phát hành (kể cả dựng trên CI), chạy `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/clean-target.ps1 -Mode Workspace` (Linux/macOS: `cargo clean --workspace` rồi `cargo clean --workspace --release`).
- [ ] **CI:** push cuối phiên → `repo-hygiene` + `ci-shared` + `ci-windows` + `ci-linux` xanh (G13); đỏ → xử lý ngay.
- [ ] **Đăng ký hệ thống:** spike còn TIP "TextVN" registered (đang là default input) → **hỏi user trước khi unregister**.

## 11. Cập nhật docs & nghiệp vụ — checklist khi "xong"

- [ ] **Đồng bộ tài liệu liên quan & README (G18):**
  - Mọi commit đổi tính năng, đổi hành vi gõ/UX/API, hoặc phát hành version mới phải cập nhật `README.md` và tài liệu spec/ADR liên quan; không được bỏ qua.
  - `README.md` viết cho người dùng, không phải cho máy hay lập trình viên (chủ repo 2026-12-25): TextVN là gì, nút tải cho Windows/macOS/Linux, chọn bản nào, bắt đầu gõ, tính năng kèm ví dụ thật, phím tắt, câu hỏi thường gặp. Văn phong theo `docs/10-shared/DOC-STYLE.md`.
  - Bảng KPI, số liệu từ điển: `docs/quality.md`. Kiến trúc, cách dựng: `docs/developer-guide.md`. Không đưa trở lại README.
  - Phần `# English` ở cuối `README.md` và ghi chú phát hành có cùng cấu trúc, cùng thông tin với phần tiếng Việt.
- [ ] **Evidence vào đúng nơi:** số liệu / log / đường dẫn ghi vào spec-task file (không để sót trong hội thoại).
- [ ] **Lỗi mới → G3** common-errors (§3) · **thao tác thành công mới → G4** verified-ops (§4).
- [ ] **Nghiệp vụ lặp lại** (làm đi làm lại vẫn đúng) → nâng cấp: entry verified-ops **hoặc** script hoá trong `tools/` — chạy đúng 1 lần = không kiểm tra lại.
- [ ] **Task status** tại task list của phần mình; `00-INDEX §1` chỉ khi đủ 2/2 review (G10).
- [ ] **Tick ✅ chỉ khi CI của commit đó đã xanh** (G17) — kèm link run CI xanh + bằng chứng verify tay nếu acceptance yêu cầu; chưa đủ thì để **⏳** kèm ghi chú, **không** tick ✅ sớm.
- [ ] **graphify** update + commit `graphify-out/` (G5).
- [ ] **Finding:** đủ ID + trạng thái (`fixed @commit` / còn mở), không xóa (G6).

## 12. GitHub Actions — giữ repo sạch sau mỗi lần code

### 12.1 Workflow hiện có

| Workflow | File | Chủ | Chạy khi | Việc làm |
|---|---|---|---|---|
| `repo-hygiene` | `.github/workflows/repo-hygiene.yml` | Agent Windows/spike | push `main` + PR + dispatch | 11 check "sạch" (§12.2, E59 +`no-python`) — cần toolchain build xtask |
| `spikes` | `.github/workflows/spikes.yml` (thay `hook-spike.yml` từ 2026-11-27) | Agent Windows/spike | **chỉ dispatch** | `spikes/README.md`: SPK-RUNNER (probe WH_KEYBOARD_LL + SendInput + UIA của WIN-005 trên `windows-2022`/`windows-2025`/`windows-11-arm`), SPK-ARM64X (forwarder TIP ARM64X trên `windows-11-arm`), SPK-RSI (KSR-oracle 5 kiến trúc/OS + so tất định) — không gate PR |
| `ci-shared` | `.github/workflows/ci-shared.yml` | Agent core/FFI | push `main` + PR + dispatch | Rust CI: fmt · clippy · abi-sizes · check-tables · verify header · perf · cargo-deny · reuse · **test 3 OS** · replay 3 OS · fuzz |
| `ci-windows` | `.github/workflows/ci-windows.yml` | Agent Windows | push `main` + PR + dispatch | clippy target Windows (gồm hook) · gói Windows chạy thật: portable + Inno (per-user, machine, nâng cấp khi tray chạy) gõ TSF thật, Store validation, MSIX build + verify + sideload (tách khỏi `ci-shared` 2026-10-11) |
| `ci-linux` | `.github/workflows/ci-linux.yml` | Agent Linux | push `main` + PR + dispatch | linux-common ASan/UBSan · IBus/Fcitx5 build + e2e thật · tarball cài/chạy ngay (tách khỏi `ci-shared` 2026-10-11) |
| `ci-macos` | `.github/workflows/ci-macos.yml` | Agent macOS | push `main` (path filter) + PR + dispatch | swift build + test 2 arch (arm64 trên máy Apple Silicon, x86_64 trên máy Intel) · staticlib universal · corpus mac · gói candidate |
| `ci-rerun` | `.github/workflows/ci-rerun.yml` | Agent macOS | `ci-macos`/`ci-shared` xong mà chưa xanh + lịch dự phòng (GitHub hay chạy trễ) + dispatch | chạy lại job hỏng vì hạ tầng: không được cấp máy, máy đứng lúc chuẩn bị (R7); job hỏng thật để nguyên |

**G13:** push đỏ → xử lý trong phiên, chưa xanh thì chưa Done, không nhận task mới.

### 12.4 Workflow phát hành (`release-candidate`)

Push tag `vN.N.N` → workflow `release.yml` build Windows/Linux/macOS + publish
pre-release draft-first. **Quy trình đầy đủ (checklist local trước — repo sau,
bộ docs bắt buộc, xử lý sự cố) = `docs/release/release-process.md` (G16, G18) —
bắt buộc đọc trước khi tag bất kỳ version nào.**

### 12.2 11 check của `repo-hygiene`

| # | Check | Chi tiết |
|---|---|---|
| 1 | Conflict marker còn sót | `^<<<<<<< ` / `^>>>>>>> ` (loại `graphify-out/`) |
| 2 | File tạm/debug không được commit | `*.log *.bak *.tmp *.swp *.orig *.rej`, `.DS_Store`, `Thumbs.db`, `desktop.ini`, prefix `dbg_/debug_/tmp_/temp_` |
| 3 | `.ps1` ASCII-only | `cargo xtask ascii-ps1` (G7 / common-errors A5) |
| 3b | **Không file Python trong repo** (E59) | `cargo xtask no-python` — quét cached + untracked `.py`/`.pyw`/`.pyi`/`.ipynb` (không phân biệt hoa/thường) và shebang python; tất cả tooling đã port `cargo xtask` (AGENTS.md language policy) |
| 4 | Secret / token / private key | `ghp_…`/`gho_…`, `github_pat_…`, `AKIA…`, `-----BEGIN … PRIVATE KEY-----` |
| 5 | Markdown link tương đối không hỏng | `docs/**/*.md` + `PLAN.md` + `README.md` → `cargo xtask hygiene-docs` (bản Rust trong `xtask/src/hygiene.rs` — E59 thay `.github/scripts/check_doc_links.py`) |
| 6 | File quy trình bắt buộc tồn tại | `00-WORKFLOW`, `00-INDEX`, `01-AGENT-HANDBOOK`, `verified-ops`, `win-test-common-errors`, `PLAN.md` |
| 7 | File > 1.5MB không được commit | loại `graphify-out/` (graph auto) |
| 8 | API inject / hook non-LL bị cấm | `cargo xtask hygiene-apis` (bản Rust trong `xtask/src/hygiene.rs` — E59 thay `.github/scripts/check_no_injection_apis.py`) — chính sách `docs/specs/antivirus-false-positive.md` §8 (**Farch-3**) |
| 9a | `.iss` không chứa TAB | `cargo xtask iss-tabs` (chặn escape `\t` bị ghi sai — B12/B13) |
| 9 | Homebrew cask syntax + sha256 | `ruby -c packaging/homebrew/textvn.rb` + kiểm định dạng `sha256` 64 ký tự hex (B7b) |

> **Không** kiểm tra tham chiếu dạng `` `code` `` (ví dụ `` `docs/specs/uia-spike.md` ``): hiện đa số là file "kế hoạch chưa tạo" → false positive. Audit dạng này để lại bước sau (check tùy chọn qua `workflow_dispatch`).

### 12.3 Tham chiếu Marketplace (yêu cầu user 2026-09-27)

| Action / mẫu Marketplace | Nhà phát hành | Quyết định áp dụng |
|---|---|---|
| **Rust** — "Build and test a Rust project with Cargo" | GitHub Actions | ✅ **Đã có** qua `ci-shared.yml` (`dtolnay/rust-toolchain@stable` + cargo fmt/clippy/test matrix 3 OS/deny/reuse/fuzz) — **không** tạo thêm workflow trùng |
| **SLSA Generic generator** — "Generate SLSA3 provenance for your existing release workflows" | OpenSSF | 📅 **Kế hoạch** cho release workflow (P1-4 packaging): job `provenance` gọi `slsa-framework/slsa-github-generator/.github/workflows/generator_generic_slsa3.yml@v2.1.0` với input `base64-subjects` + `upload-assets: true`, permissions `actions: read` / `id-token: write` / `contents: write` → đính kèm `provenance.intoto.jsonl` cho `slsa-verifier` verify `textvn-setup.exe`. **Bắt buộc tag `@vX.Y.Z`** (SHA pin sẽ fail) |
| **CMake based, multi-platform projects** | GitHub Actions | ❌ **Không áp dụng** — repo là Cargo workspace, không dùng CMake. Ghi rõ ở đây để khỏi cân nhắc lại |
