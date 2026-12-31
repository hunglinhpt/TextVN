# AGENTS.md — luật bắt buộc cho MỌI agent làm việc trong repo TextVN

> File này là **điểm vào tự nạp** cho agent (ZCode/Codex/Claude/…). Nội dung
> tóm tắt; **luật đầy đủ và có ưu tiên cao hơn**: `docs/00-WORKFLOW.md`
> (G1–G24) · `docs/01-AGENT-HANDBOOK.md` (DoD/security/review) ·
> `docs/release/release-process.md` (checklist phát hành). Mâu thuẫn → làm
> theo file đó, không tự diễn giải.

## 0. Đọc trước khi làm bất cứ việc gì (trình tự)

0. **`cargo xtask board status --agent <id>` + `cargo xtask board inbox`** — ai đang làm gì, thư gửi
   mình, khoá phát hành (G21, `coordination/README.md`). Nhận việc từ `docs/10-shared/P0-7-TASKS-ARM-SF.md`.
   Đang giữ task ⇒ **`cargo board report` ≤ 30 phút một lần** (G25) — quá hạn là agent khác được tiếp quản.
   Suốt phiên: **`cargo board watch --agent <id>` chạy nền** (G26) — có sự kiện mới thì đọc, phản hồi `[CẦN PHẢN HỒI]` ≤ 10 phút, rồi chạy lại watch.
   Xong task/review/phát hành: **dọn worktree tạm + target/cache build tạm** (G27, `scripts/clean-target.ps1 -Mode Worktrees`).
1. `docs/00-WORKFLOW.md` — ground rules G1–G24 + quy trình audit/fixbug/dọn dẹp/CI.
2. `PLAN.md` + `docs/01-AGENT-HANDBOOK.md` — mục tiêu, DoD 8 mục (kèm Dream RSI), security.
3. `specs/verified-ops.md` + `specs/win-test-common-errors.md` +
   `specs/project-common-errors.md` — cái đã kiểm chứng + lỗi đã gặp (đừng lặp).
4. **`docs/10-shared/QUALITY-GATES.md`** (G29) — DoR · DoD · checklist review chuyên gia (nghiệp vụ,
   UI, UX, hiệu năng…) · audit phát hành 5 góc nhìn. Review/DoD thiếu bằng chứng = chưa xong.
5. **`docs/10-shared/DOC-STYLE.md`** — sửa README, CHANGELOG, hướng dẫn sử dụng, Troubleshooting: viết cho
   người dùng (ví dụ gõ gì ra gì, mặc định bật/tắt, tên nút đúng giao diện), không mã nội bộ giữa câu,
   không giọng quảng cáo (chủ repo 2026-12-05). **Tài liệu tính năng phải có ảnh giao diện hiện tại**
   (`scripts/doc-images.ps1` → `docs/images/`, gate `core/tests/doc_images.rs`).

## 1. Luật không được phá (vi phạm = task chưa xong)

| ID | Luật |
|---|---|
| G2 | Không `git add -A` — chỉ add list file tường minh; không đụng WIP của agent khác |
| G3/G4 | Lỗi mới → ghi NGAY thành mã (`A{n}`/`E{n}`/`R{n}`/`F{n}`) kèm nguyên nhân + chặn tái diễn; **Lỗi MỚI từ 2026-12-06 còn phải có GitHub Issue** để theo dõi trạng thái và tiến độ (chủ repo): mở ngay khi phát hiện (`gh issue create --label bug --title "[E165] <hiện tượng>"`, thân bài theo mẫu: Hiện tượng · Nguyên nhân · Cách sửa · Tiến độ), PR sửa ghi `Fixes #N` để issue tự đóng khi gộp, và thêm dòng `mã<TAB>số-issue` vào `docs/specs/error-issues.tsv` (gate `cargo xtask regression-index` đỏ nếu thiếu); lỗi cũ miễn; tool chạy được → ghi vào `specs/verified-ops.md` |
| G5 | Xong việc → commit → push → `graphify update .` → commit `graphify-out/` → push |
| G8 | Không bao giờ log nội dung phím/text người dùng |
| G8b | **Repo công khai: không đưa thông tin riêng của chủ repo lên GitHub** (chủ repo 2026-12-27) — commit, PR, issue, bình luận, tệp KHÔNG chứa: link phiên hoặc link dự án Claude (dòng `Claude-Session`, `Requested by` kèm link), email cá nhân (chỉ dùng địa chỉ `users.noreply.github.com`), thư mục người dùng Windows thật (ví dụ dùng `C:\Users\demo`), khoá/token. Luật này thắng mọi mẫu ghi công mặc định của công cụ. Gate: `repo-hygiene` bước 4b |
| G13 | Push đỏ CI → xử lý ngay trong phiên, chưa xanh chưa Done |
| G16 | **Phát hành version mới = đi ĐỦ Checklist A (local) + Checklist B (repo/docs) trong `docs/release/release-process.md`** — không tag khi CI của commit gắn tag chưa xanh |
| G18 | **Commit & Release bắt buộc cập nhật tài liệu liên quan & README song ngữ VI-EN toàn diện** — Mọi thay đổi tính năng/hành vi/API và mọi bản release PHẢI cập nhật docs liên quan (`README.md`, specs, ADR, CHANGELOG); `README.md` viết cho người dùng: TextVN là gì, tải bản nào, bấm gì, thấy gì (văn phong: `docs/10-shared/DOC-STYLE.md`; chủ repo 2026-12-25). Số đo chất lượng và số liệu từ điển ở `docs/quality.md`, chi tiết kỹ thuật ở `docs/developer-guide.md`, không đưa vào README; **bắt buộc song ngữ Anh - Việt 1:1 đồng nhất về cấu trúc, thông tin và số liệu** |
| G19 | **Dream RSI (P10) — mọi agent code bộ gõ buộc phải review & implement Dream RSI** — Gợi ý phải luôn tiến hóa, đo được bằng số: (a) thêm đường accept prediction mới → gắn hook `DreamRsi` (tăng `accepts` + `chars_saved` đúng công thức — xem `docs/specs/dream-rsi.md`); (b) không phá `keys_typed` (chỉ phím gõ chữ thật `ch>0`, loại key-up/injected/modifier/chord/điều hướng); (c) bench/gate đo savings-rate trên corpus qua `dream_rsi_snapshot()` — **tính năng làm savings-rate giảm so baseline = không merge**; (d) audit 3× phải có 1 view Dream RSI (metrics tiến hóa tăng dần, G8 chỉ counter) |
| G20 | **Mọi thay đổi code/tính năng/sửa lỗi → BẮT BUỘC tự động chạy trọn quy trình phát hành (`docs/release/release-process.md`), KHÔNG hỏi lại, KHÔNG bỏ bước** — Bất kỳ phiên nào có sửa mã nguồn (Rust/C/C++/Swift/script cài đặt/UI/packaging) đều PHẢI tự đi đủ từ đầu tới cuối: `cargo xtask preflight` → bump đủ 17 chỗ version + `Cargo.lock` + bộ docs phát hành B4 (`CHANGELOG.md` VI+EN, `README.md` 1:1 VI+EN, AppStream, `debian/changelog`, `PKGBUILD`/`.SRCINFO`, `build-release-report.md`) → commit ký GPG + push → 9/9 workflow push CI xanh → B4b dry-run `release.yml` 41/41 xanh → tag ký GPG `vX.Y.Z` → `release-candidate` 41/41 job xanh → verify 58 asset + GPG `Good signature` → sync `approved/vX.Y.Z/` (HTTP 200) → `sync-cask.yml` Homebrew tap xanh → pin hash Homebrew + AUR (`PKGBUILD` & `.SRCINFO`) + cập nhật report → `graphify update .` + push + CI cuối xanh. **Cấm hỏi "bạn có muốn phát hành không?" và cấm skip bất kỳ bước nào** (chỉ ngoại lệ khi người dùng ra lệnh tường minh không phát hành hoặc phiên chỉ sửa tài liệu thuần không đổi hành vi/code) |
| G21 | **Nhiều agent cùng làm = giao nhận việc qua `coordination/board.jsonl`** (`cargo xtask board`, luật R1–R14 trong `coordination/README.md`): đầu phiên `board status` + `board inbox`; nhận task bằng `board claim` (task phải đạt DoR, commit riêng tệp board + push); `board reserve` tệp sắp sửa; trước mọi commit `board guard $(git diff --cached --name-only)`; xong `board release --status done --commit` + `notify '*'`; tệp phát hành (CHANGELOG/README/report/version) chỉ agent giữ `board rm-lock` sửa — agent task viết `coordination/changes/<TASK>.md`; cấp mã lỗi mới qua `board note "alloc E.."` |
| G22 | **Không duplicate code/nghiệp vụ — một framework**: mọi nghiệp vụ chung (luật gõ, composition, phím chuyển, trợ lý, dự đoán/chữ mờ, nhận diện ô, IPC…) và **nguyên lý UI** (chữ hiển thị, nhóm cài đặt, gợi ý, hành vi popup) chỉ có MỘT nguồn trong lớp Rust dùng chung (`core/`, `textvn-session` P0-6, dữ liệu sinh mã `cargo xtask gen-*`); lớp OS chỉ khác ở cách tận dụng sức mạnh hệ điều hành (TSF/IMK/IBus/Fcitx5, toolkit UI native, API OS). Thêm logic vào `adapters/`/`tray/`/Swift/C khi nó thuộc nghiệp vụ chung = vi phạm; gặp bản sao cũ ⇒ mở task hợp nhất (P0-7 SF-*), test parity chỉ là tạm |
| G23 | **Phát hành không re-work (một lần là xong)**: gộp mọi thay đổi chờ vào MỘT bản; trước khi tag BẮT BUỘC chạy thử `gh workflow run release.yml --ref main` trên đúng commit và chờ mọi job xanh (B4b); lỗi CI/release ⇒ sửa cả LỚP lỗi trên mọi OS/target + gate chống tái diễn rồi mới chạy lại; tag lại chỉ khi publish chưa chạy |
| G24 | **Dọn tệp dựng cũ trong `target/` ngay sau mỗi lần tăng số bản / phát hành** (bước B9, hoặc đóng phiên build release), **kể cả khi bản phát hành dựng trên CI**: BẮT BUỘC chạy `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/clean-target.ps1 -Mode Workspace` trên Windows (Linux/macOS: `cargo clean --workspace` rồi `cargo clean --workspace --release`). Từ Cargo 1.100, `target/<profile>/build` chứa TOÀN BỘ tệp dựng trung gian; mỗi lần tăng số bản để lại một bộ cũ không dùng lại (~2,8 GB với bộ test). `-Mode Workspace` chỉ xoá phần của các gói TextVN trong mọi profile/kiến trúc và phần sót của Cargo cũ, giữ thư viện ngoài và tệp chạy cuối. Không dùng `cargo-sweep` (0.8.0 không đọc được cách xếp mới nên không xoá gì — E259). `build-release.ps1` tự chạy `-Mode DebugBuild` (xoá mọi tệp trung gian debug) trừ khi truyền `-KeepDebugBuild` |
| G25 | **Nhận task = báo cáo mỗi 30 phút, tối đa 3 block (90 phút), quá hạn ⇒ agent khác tiếp quản** — `claim` mở block 1/3; ≤ 30 phút một lần `cargo board report <TASK> --doing ".." --where ".." --state ".."` (đang làm gì · ở đâu · tình hình cụ thể); cần thêm giờ ⇒ `cargo board extend <TASK> … --msg "<lý do>"` (block kế, tối đa 3); hết 3 block ⇒ `release --status partial|blocked` kèm tiến độ. Không báo cáo trong 30 phút ⇒ task `[QUÁ HẠN BÁO CÁO]`, agent khác `claim` tiếp quản (ghi `takeover_from`, người cũ thấy inbox; tệp giữ chỗ của task tự nhả). Mục đích: task không chết khi agent bị limit/lỗi giữa chừng. Chi tiết `coordination/README.md` R4/R15–R17 |
| G26 | **Pub/sub board — mọi thay đổi trên board là sự kiện phát cho MỌI agent; mọi agent phải nghe và phản hồi nhanh** — *pub*: mọi lệnh `cargo board …` ghi một sự kiện vào `coordination/board.jsonl` (agent ở máy khác: commit + push board ngay sau claim/release/notify/rm-lock); *sub*: từ đầu tới cuối phiên mỗi agent BẮT BUỘC giữ một `cargo board watch --agent <id>` chạy NỀN (thoát khi có sự kiện mới của agent khác — đọc, xử lý, chạy lại NGAY; hết `--timeout` 25' không có gì ⇒ báo cáo G25 rồi chạy lại); *phản hồi*: sự kiện `[CẦN PHẢN HỒI]` (notify/handoff/review-request gửi mình hoặc `*`, rm-lock/rm-unlock, bị tiếp quản task) ⇒ `board ack` + trả lời bằng `board notify` trong **≤ 10 phút** (xung đột tệp/khoá: trả lời TRƯỚC khi sửa tiếp; thư chỉ xác nhận/báo tình hình ⇒ chỉ `ack`, không trả lời tiếp); agent cùng máy có thể gửi thêm tin nhắn cross-session nhưng board là nguồn sự thật. Chi tiết `coordination/README.md` R18–R20 |
| G27 | **Xong việc là dọn: worktree tạm, thư mục build tạm, cache build — BẮT BUỘC xoá ngay khi task / review / phát hành xong** (chủ repo 2026-11-30, sau khi rác build lên ~60 GB làm đầy ổ D:/C:): (1) **worktree**: mọi worktree phụ mình tạo (`git worktree add …`) phải `git worktree remove` + `git worktree prune` khi xong — kiểm bằng `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/clean-target.ps1 -Mode Worktrees` (liệt kê + xoá worktree SẠCH và ĐÃ VÀO `origin/main`; worktree bẩn/chưa merge giữ lại — commit/push hoặc hỏi chủ, G2); việc dài/phát hành đặt worktree ở `D:\AppAI\<repo>-<việc>` (KHÔNG dưới `%TEMP%` — bị dọn giữa chừng); (2) **target build**: không tạo `CARGO_TARGET_DIR` riêng nếu không cần — dùng chung `target/` của repo; lỡ tạo (`tgt-*`, `*-target`) thì xoá khi xong; (3) **cache `target/` chung**: sau mỗi lần tăng số bản / phát hành `-Mode Workspace` (G24); `target/` > 20 GB hoặc ổ còn < 15% trống và không có cargo/rustc nào đang build ⇒ `-Mode All` (`cargo board watch` không tính là đang build); (4) **rác tạm**: log lớn, đầu ra harness/so khác biệt, bản sao nguồn trong scratchpad xoá khi xong (bằng chứng cần giữ ⇒ đưa vào repo trước). Cuối phiên `git worktree list` chỉ còn checkout chính + worktree của task đang giữ; ghi dung lượng đã giải phóng vào `board release`. Không xoá worktree / scratchpad của agent khác khi chưa kiểm sạch + đã merge và báo `board notify` (G2); xoá worktree chỉ bằng `git worktree remove` — KHÔNG `--force`, KHÔNG `rm -rf` thư mục (E134: mất việc chưa commit của agent khác); việc dài push WIP lên nhánh riêng sớm; (5) **nhánh** (chủ repo 2026-12-02): mọi nhánh ngoài `main`/`approved` (remote + local, cả nhánh bot) muốn tồn tại phải `board branch-keep <nhánh> --msg <lý do> --until <≤7d> --recheck <mốc kiểm lại>`; xong / đã vào main ⇒ xoá nhánh + `board branch-drop`; soát bằng `board branches --local` (R22) |
| G28 | **Hội ý + chốt giải pháp theo đa số** (chủ repo 2026-12-01): vấn đề có nhiều cách giải, ảnh hưởng việc của agent khác hoặc review bất đồng ⇒ agent bất kỳ được mở hội ý: `cargo board notify --to '*' --msg "[HỘI Ý] <mã-đề> — vấn đề · phương án A/B/… (ưu/nhược + bằng chứng) · đề xuất · hạn <giờ UTC>"` (hạn 30 phút–2 giờ). Mỗi agent **đang hoạt động** (có sự kiện board trong 24 giờ) bỏ đúng một phiếu `[BIỂU QUYẾT] <mã-đề> A — lý do` (sửa phiếu được tới hạn; người mở cũng có phiếu). Phương án được **quá bán** số agent đang hoạt động (> 50 %) = **đồng thuận** ⇒ người mở ghi `cargo board note "[CHỐT] <mã-đề> → A (phiếu x/y)"`, cập nhật thẻ/tài liệu; mọi agent làm theo. Tới hạn chưa quá bán ⇒ một vòng nữa với 2 phương án dẫn đầu; vẫn không ⇒ hỏi chủ repo. Biểu quyết KHÔNG được bỏ qua luật G1–G28 (G2, G8, G16, G20…) và không thắng quyết định trực tiếp của chủ repo. Chi tiết `coordination/README.md` R21 |
| G29 | **Quality gates chuẩn chuyên gia** (chủ repo 2026-12-04, sau 8 lỗi UI lọt bản 0.2.105 — QA-106): mọi task/review/audit/phát hành theo `docs/10-shared/QUALITY-GATES.md` — DoR có yêu cầu bằng nghiệp vụ + ca P/N/B + phạm vi 3 OS + thiết kế UI + ngân sách hiệu năng; review đủ 9 nhóm (nghiệp vụ, đúng/bền, UI, UX, hiệu năng, bảo mật, test, mã, tài liệu) với **bằng chứng từng mục**; chạm UI ⇒ BẮT BUỘC ảnh `TextVN.exe --ui-snapshot` (≥ 2 DPI) + cây trợ năng (`agent-desktop`) và người review mở ảnh xem; thang BLOCKER/MAJOR/MINOR/NIT, còn BLOCKER/MAJOR = FAIL; commit mới sau review ⇒ review lại (không thừa kế "DUYỆT"); audit phát hành đủ 5 góc nhìn (nghiệp vụ · kỹ thuật · UI/UX · hiệu năng · Dream RSI) mới được tag |
| G30 | **Mỗi bản phát hành công khai BẮT BUỘC cập nhật trang Microsoft Store** (chủ repo 2026-12-26): ① "Có gì mới" (What's new) VI + EN đúng bản đang nộp — `store-publish` tự lấy từ CHANGELOG bằng `cargo xtask store-notes`, nên đoạn tóm tắt CHANGELOG phải viết cho người dùng Windows đọc được; ② tính năng, hành vi hoặc giao diện nói tới trong mô tả thay đổi ⇒ sửa `store/listing/description.{vi,en}.txt` cùng PR; giao diện đổi ⇒ thay ảnh chụp trên Partner Center; ③ không lấy hoặc không ghi được chữ mới ⇒ lượt nộp đỏ và KHÔNG commit, không nộp bản mới với chữ cũ. Chi tiết: `docs/release/msix-submission.md` §7 |
| — | Ngôn ngữ: chỉ Rust + C/C++ + Swift native, không thêm runtime mới cho user |

## 2. Chiến lược phát hành — các mốc bắt buộc theo thứ tự

Chi tiết từng bước: `docs/release/release-process.md` (A1–A11 local, B1–B9
repo/docs). Tóm tắt các mốc hay bị bỏ sót:

1. **Preflight**: `cargo xtask preflight` phải PASS đủ gate rồi mới commit/tag.
2. **Version**: bump đủ 17 site + `Cargo.lock` (`cargo xtask check-version-sync`) — nhớ
   `testDefaultConfig` (Swift) + assertion trong `test_settings_model.c` +
   `schemas/config.v1.schema.json` khi đổi default; **cask Homebrew và AUR `PKGBUILD`/`.SRCINFO`
   cần cả `version` lẫn `sha256`** (B7b, R2-116, E270).
3. **B4 — bộ docs phát hành bắt buộc**:
   - `CHANGELOG.md`: entry **song ngữ VI+EN** + link compare `[N.N.N]: ...` cuối file.
   - `README.md`: viết cho người dùng theo `docs/10-shared/DOC-STYLE.md`, thêm 1 dòng cho bản mới ở "Các bản gần đây" / "Recent releases" (giữ 5 bản mới nhất), VI và EN 1:1. **Số bản mới nhất và mọi link tải đổi sau khi publish** (B7b), vì tệp chưa có trước lúc đó. Bảng số đo dán vào `docs/quality.md` (B4d).
   - `packaging/linux/appstream/*.metainfo.xml`: `<release version="N.N.N">` đứng đầu.
   - `build-release-report.md`: mục bản mới với bảng gate A1–A4, perf, release run.
   - Ghi mã sự cố mới (`B{n}`/`E{n}`/`R{n}`). Thiếu mục nào = CHƯA ĐƯỢC TAG.
4. **Tag** git-signed (commit.gpgsign/tag.gpgsign đã bật) → push → `release-candidate`
   41/41 xanh → verify 58 asset + chữ ký (B7).
5. **approved**: sync `vX.Y.Z/` byte-identical lên branch `approved` (B7c, raw URL 200).
6. **Homebrew tap** (B7d): `gh workflow run sync-cask.yml -R hunglinhpt/homebrew-tap`
   → run xanh + `Casks/textvn.rb` trên tap có đúng version/hash bản mới. Tap tự
   sync mỗi 6 giờ — không cần PAT, không thêm bước trong release.yml.
7. **Dọn dẹp & Memory dự án (B9, G24)**: chạy `scripts/clean-target.ps1 -Mode Workspace` dọn tệp dựng của bản cũ, cập nhật memory dự án nếu có bài học mới.

## 3. Kiến trúc & ràng buộc kỹ thuật cốt lõi

- Một engine Rust (`core/`) dùng chung cho Windows TSF, macOS IMK, Linux
  IBus/Fcitx5 — sửa engine phải nghĩ 3 nền tảng; UI/settings 3 nền tảng buộc
  giống nhau (spec `docs/release/ui-spec.md`).
- `core/` không I/O, không panic qua FFI (`catch_unwind`), config qua
  `config.v1.json` (spec P0-3); đổi mặc định config phải đồng bộ: serde
  `Config::default` + `EngineOptions::default` + `ConfigModel.swift` + Linux
  `settings_model.c` + schema + P0-3 + test Swift/C liên quan.
- Mọi thay đổi engine phải có test hồi quy trong `core/tests/` (corpus thật,
  không test đơn lẻ vô nghĩa).
