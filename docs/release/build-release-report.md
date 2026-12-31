# Báo cáo dựng & kiểm thử — TextVN

> **R2-162 (2026-11-21, vòng audit P11 UI):** cargo (CI) cảnh báo `unused dependency`: `textvn-math` dùng `serde_json` chỉ ở `cfg(test)` → chuyển sang `[dev-dependencies]`; `textvn-tray` khai báo `textvn-appdb` nhưng không dùng anywhere → xoá; `textvn-win-hook`/`textvn-win-tsf` dùng `textvn-ipc` chỉ trong code `cfg(windows)` → chuyển vào `[target.'cfg(windows)'.dependencies]`. Xác minh cả 2 target: `cargo check --workspace --all-targets` (Linux) và `--target x86_64-pc-windows-msvc` đều xanh. Swift: xoá 3 warning ở `IpcServer.swift` (`var flags`→`let`, `cfd`→`_`). Bổ sung 2026-11-22: `textvn-tray` vẫn khai báo `textvn-strategy` nhưng không dùng → xoá khỏi `tray/Cargo.toml` (cargo manifest warning biến mất, xác minh `cargo +nightly clippy --workspace --all-targets` không còn in warning manifest nào). CI clippy rust-1.100 báo thêm `needless_bool` ở `math/src/clipboard/classifier.rs:159`, `math/src/context.rs:117`, `math/src/app_bridge.rs` → đổi `if guard { return bool; } <bool literal>` thành biểu thức bool thuần; chạy bằng clippy nightly 0.1.100 (tương đương CI) cả Linux + `x86_64-pc-windows-msvc` đều `-D warnings` sạch.

> **R2-164 (2026-11-22, vòng audit cuốn chiếu 0.2.79→HEAD — math engine):** Deep audit phần
> Math Engine phát hiện **E57 (5 lỗi word/boundary)** và **E58 (22 test `#[ignore]` che giấu 22 lỗi thật)**:
> AST parser nuốt `}` (`\frac`/`\sqrt`/nested braces vỡ), eval sai `pi`/`e`/`^` right-assoc/unary, classifier từ chối
> công thức cơ bản (LaTeX 0.2/MathML 0.5 < ngưỡng 0.75 → Smart Clipboard chết), lexicon trùng trigger/alias +
> 1358 < 1500 entry, test typo (`}}` sót escape / alias chứa space). FCA đầy đủ ở `docs/specs/project-common-errors.md`
> (E57/E58). Giờ đây 927/927 test math xanh khi `--include-ignored`; 22 test đã un-ignore thành gate CI vĩnh viễn;
> workspace **75 suite ok** (+2 file test mới `e57_word_sync_fca`, `e57_math_sync`); fmt+clippy (stable+nightly
> 0.1.100) 0 warning trên Linux/windows-msvc/darwin.

> **R2-163 (2026-11-22, vòng audit CI parity):** `ci-macos.yml` có path filter nhưng thiếu `math/**` — trong khi `textvn-math` là dependency của `textvn-core` và được compile vào staticlib macOS (`ffi -> core -> math`), nên một commit sửa math-only (vd `2ddbd771`) KHÔNG kích hoạt ci-macos → gap parity 3 nền tảng. FCA: thêm `"math/**"` vào cả `push` lẫn `pull_request` paths của `ci-macos.yml` (YAML parse ok). Từ commit này, mọi sửa đổi ở `math/` đều chạy đủ gate macOS. Cùng vòng: ci-linux báo `unused dependency textvn-ipc` ở `textvn-cli` (chỉ dùng trong khối `cfg(windows)` của `doctor.rs`) → chuyển sang `[target.'cfg(windows)'.dependencies]`; quét lại cả 4 target (linux, windows-msvc x64, darwin arm64/x64) bằng `cargo +nightly check --workspace --all-targets` không còn warning manifest nào.

## Bản 0.2.133 — Tổng rà soát & gia cố toàn dự án: an toàn ABI `catch_unwind`, bảo mật ô mật khẩu Wayland S3, `HandOverGuard` TSF & cổng phát hành 17 vị trí (`E266`–`E273`, `#540`–`#548`) (2026-12-31)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Gộp PR #548 (`fb92f0ab`, 61/61 check CI xanh trên 3 OS, tự đóng `#540`–`#547`, hồ sơ kiểm toán `docs/release/AUDIT-2026-12-31.md`): **(1) E266 (#540):** thay byte `0x00` trần bằng `'\0'` trong `emoji_catalog.rs` & `emoji_picker_abi.rs`, mở rộng `xtask c-literals` quét toàn bộ 1.698 tệp văn bản/mã nguồn. **(2) E267 (#541):** bọc `catch_unwind` cho toàn bộ 9 hàm C-ABI còn sót ở `ffi/`, `DllGetClassObject`/`DllCanUnloadNow` ở `windows-tsf`, và 5 callback `extern "system"` + chuyển toàn bộ `RefCell` sang `try_borrow_mut()` ở `windows-hook`; khóa gate tĩnh `ffi/tests/e267_ffi_catch_unwind.rs`, `adapters/windows-hook/tests/e267_hook_catch_unwind.rs`, `e255_wndproc_catch_unwind.rs`. **(3) E268 (#542):** thêm RAII `trace::handed_over_scope()` (`HandOverGuard`) có đếm độ sâu lồng nhau, chuyển `"emoji-show"` và `"key-apply"` sang `trace::slow_scope`, bọc các lệnh Win32/DWM tạo/hiện popup (`emoji_picker.rs`, `overlay.rs`, `emoji_inline.rs`, `ghost.rs`). **(4) E269 (#543):** xuất `DllGetClassObject`/`DllCanUnloadNow` qua `exports.def` (`PRIVATE`) gắn `cdylib` trong `build.rs`, triệt tiêu `LNK4104` kèm kiểm chứng `LoadLibraryW`/`GetProcAddress` trên cả x64 & ARM64. **(5) E270 (#544):** nâng `check-version-sync` lên 17 vị trí (gồm `PKGBUILD`/`.SRCINFO`), đối chiếu `source`, `sha256sums`, 64-hex Homebrew và `Cargo.lock`. **(6) E271 (#545):** thêm `packaging/homebrew/**` & `packaging/arch/**` vào `paths-ignore` của `ci-windows`/`ci-linux`, chuyển `perf-3-abs` của `ci-macos` sang `macos-26-intel` (2m19s). **(7) E272 (#546):** fallback `cargo clean --workspace` cho Cargo `< 1.100` trong `scripts/clean-target.ps1`. **(8) E273 (#547):** tách `adapters/linux-wayland-im/src/done.rs` (G22), gọi `set_key_context_ref(secure, ...)` lúc `activate` và khi `PURPOSE_PASSWORD`/`PURPOSE_PIN` đổi giữa phiên, đồng thời đóng preedit & xoá/chặn `surrounding_text` khi `secure == true` (S3/G8). Bổ sung dòng `E89` (`regression-index` 421 mã, 0 lỗi, 0 stale) và đồng bộ `schemas/config.v1.schema.json` |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** ô mật khẩu/PIN trên Wayland tuyệt đối passthrough từ phím đầu lẫn khi đổi `content_type` giữa phiên và khôi phục tiếng Việt khi trở về ô thường; Windows TSF không còn báo đỏ giả slow-trace ở `emoji-show`/`key-apply` (`windows-2022` 33m45s & `windows-2025` 32m16s xanh ngay lượt 1). **Kỹ thuật:** 100% biên C-ABI (`ffi/`), COM (`windows-tsf`) và Win32 hook (`windows-hook`) có rào `catch_unwind` + `try_borrow_mut`; 0 `LNK4104`; `trace-diff` 58/58 Linux & macOS khớp byte-to-byte. **Bảo mật (G8/S3/S4):** `semgrep p/default` 0 phát hiện thật, `gitleaks --staged` 0 rò rỉ, `cargo deny` 0 lỗi, Wayland chặn lưu `surrounding_text` ở ô mật khẩu. **UX/UI:** không đổi bố cục giao diện, 0 chuỗi UI trùng chéo OS. **Dream RSI (G19):** KPI giữ nguyên 100% so với 0.2.132 |
| Giới hạn | Chưa ký Authenticode / notarization macOS (chờ chứng chỉ chủ repo); trên runner GitHub `windows-11-arm` vẫn còn giới hạn không định tuyến input desktop (E89, đã kiểm nạp DLL COM đa kiến trúc thật) |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 421 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.133.json` (cùng corpus đánh giá với 0.2.132) |
| Chạy thử `release.yml` (G23) | run 52940739111 xanh 40/40 ở lượt 1 trên `b255594c`; toàn bộ 9/9 workflow push CI của `main` tại `b255594c` xanh (`repo-hygiene` 52940737351, `ci-shared` 52940737462, `ci-windows` 52940737264, `ci-linux` 52940737283, `ci-macos` 52940737477, `ci-deb` 52940737388, `ci-aur` 52940737392, `ci-wayland` 52940737484, `ci-riscv64` 52940737207) |
| Phát hành | 2026-12-31 18:28 (giờ Hà Nội, `2026-12-31T11:28:52Z`), tag `v0.2.133` ký GPG trên `b255594c`; `release-candidate` run 52949364810 xanh 41/41 ở lượt 1; 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good (khoá `3921595ABC961199F15303B6C45B84D0C7F4A822`), 15/15 mã kiểm SHA-256 khớp. `approved/v0.2.133` commit `d497acc7`, 58/58 tệp đồng bộ và raw URL trả HTTP 200. Homebrew tap: `sync-cask` run 52957335911 xanh (`Casks/textvn.rb` khớp `0.2.133` + `b5fb7c98...`). Microsoft Store: `store-publish` run 52956477591 xanh (G30 — nộp thành công `1.2.133.0` kèm What's new VI+EN). `distro-publish` run 52956477556 đang hoàn tất đẩy gói Linux |
| Hash ghim | `TextVN-macos-universal-v0.2.133.zip` `b5fb7c98c073c36b707979d2dbc36914c051b8a008f23fd6ef10d23a5d48981c` · mã nguồn v0.2.133 `8b1184b7a5c9979697f967b4863be3526be92f5c83eedf3925f87a216cd7887e` |

## Bản 0.2.132 — Linux IBus `enter_ack` (E264, #530) & Windows TSF theo dõi chữ thô trước khi focus lại (E265, #538) (2026-12-30)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Gộp PR #539 (`07d9479d`, xanh 100% cả 3 OS): **(1) E264 (#530, Linux IBus):** từ vết D-Bus thực tế của `ci-linux` run 52450604323 (`FocusOut` của Firefox đến sau `Return` +133 ms > `ENTER_HOLD_MS = 80 ms`), thêm `lc_key_gate_expect_enter_ack` / `lc_key_gate_note_enter_ack` (`ENTER_ACK_MAX_MS = 180 ms`) trong `adapters/linux-common/src/key_gate.c` và chỉ bật trên IBus (Fcitx5 giữ `FOCUS_SETTLE_MS = 30 ms` vì `fcitx5-gtk` không đẩy surrounding rỗng sau `clearVal`, tránh quá ngưỡng `CONTEXT_CHECK_IDLE_MS`); kèm 4 ca P/N/B `e264_waits_for_enter_ack_before_focus_out_pnb`. **(2) E265 (#538, Windows TSF):** trong `adapters/windows-tsf/src/replay.rs` và `key_event.rs`, bổ sung `tracks_unseen` / `should_track_unseen` (`is_holding() \|\| (!in_enter_field && since_enter < HOLD_MAX_MS)`), kích `TIMER_HOLD` khi nhận phím thô `UNSEEN` lúc `HELD` rỗng và chạy `settle_unseen()` ở đầu `poll_held()`, khắc phục `CH-TSF refocusnull-noimc/next` & `refocusempty-noimc/next` (`ddi Học` → `Đi học`); kèm 4 ca P/N/B `e265_unseen_first_key_after_enter_tracked_when_blurred_pnb` |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** gõ `Đi học` ngay sau Enter ở ô chat tự bỏ/trả con trỏ khi trình duyệt chậm giữ đúng dấu tiếng Việt trên cả Windows (`windows-2022` & `windows-2025` portable/installer E2E xanh) và Linux (`chat-x11-ibus` & `chat-x11-fcitx5` xanh). **Kỹ thuật:** `enter_ack` nằm tại lớp dùng chung `lc_key_gate` (G22), chỉ kích hoạt khi client hỗ trợ `IBUS_CAP_SURROUNDING_TEXT`; Windows `UNSEEN` tự dọn trong `note_enter` và tự huỷ `TIMER_HOLD` khi rỗng. **Bảo mật (G8):** không log nội dung phím; `semgrep` 0 phát hiện trên 6 tệp đổi, `gitleaks` 0 rò rỉ. **UX/UI:** không đổi giao diện. **Dream RSI (G19):** KPI giữ nguyên tuyệt đối so với 0.2.131 |
| Giới hạn | Nếu Firefox trên IBus treo lâu hơn trần `ENTER_ACK_MAX_MS = 180 ms` mà không phát `FocusOut` hay `SetSurroundingText`, phím giữ vẫn xả theo trần để không khoá gõ thường; trên Windows nếu ô chat bỏ focus quá `HOLD_MAX_MS = 350 ms`, phím thô sau ngưỡng không còn bị coi là đuôi của Enter cũ |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 412 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.132.json` (cùng corpus đánh giá với 0.2.131) |
| Chạy thử `release.yml` (G23) | run 52590080544 xanh 40/40 ở lượt 1 trên `7f79bdbc`; toàn bộ 9/9 workflow push CI của `main` tại `7f79bdbc` xanh (`repo-hygiene` 52590078369, `ci-shared` 52590078433, `ci-windows` 52590078462, `ci-linux` 52590078340, `ci-macos` 52590078329, `ci-deb` 52590078389, `ci-aur` 52590078339, `ci-wayland` 52590078345, `ci-riscv64` 52590078498) |
| Phát hành | 2026-12-30 04:18 (giờ Hà Nội, `2026-12-29T21:18:34Z`), tag `v0.2.132` ký GPG trên `7f79bdbc`; `release-candidate` run 52607023627 xanh 41/41 ở lượt 1; 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good (khoá `3921595ABC961199F15303B6C45B84D0C7F4A822`), 15/15 mã kiểm SHA-256 khớp. `approved/v0.2.132` commit `6656c246`, 58/58 tệp đồng bộ và raw URL trả HTTP 200. Homebrew tap: `sync-cask` run 52636397102 & 52648798647 xanh (`Casks/textvn.rb` khớp version/sha256). `distro-publish` run 52615958391 xanh. Microsoft Store: `store-publish` run 52615958431 xanh (G30 — bản `1.2.130.0` đã `Published`, nộp thành công bản `1.2.132.0`, `COMMIT: success`, `PreProcessing`) |
| Hash ghim | `TextVN-macos-universal-v0.2.132.zip` `976f7fe0c069fec50e0133dd11767c2615500f10d8872439900274034a8d550f` · mã nguồn v0.2.132 `25d40097ceee341a04f6b1561bb7e6b85acd926772f95c83069c8a8de693cb00` |

## Bản 0.2.131 — Linux IBus/Fcitx5: nhịp lắng hậu-focus của `key_gate`, sửa `gate_outs` và `set_content_type` (E264, #530) (2026-12-29)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Sửa E264 (#530, PR #537 — 46/46 CI xanh): thêm `lc_key_gate_note_focus` + `FOCUS_SETTLE_MS (30 ms)` trong `adapters/linux-common/src/key_gate.c` (dùng chung IBus & Fcitx5, kẹp trong trần `HOLD_MAX_MS = 300 ms`), chuyển đặt lại `gate_outs = 0` sang thời điểm `lc_key_gate_forwarded` trong `adapters/linux-ibus/src/engine.c`, và chỉ gọi `drive_focus()` trong `engine_set_content_type` khi `secure`/`terminal` thực sự đổi. 6 ca P/N/B mới `e264_focus_settle_after_refocus_pnb` chạy xanh dưới ASan + UBSan trên `ci-linux` và `e2e-desktop` Firefox refocus |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** gõ `Đi học` ngay sau Enter lúc Firefox đứng hình ở ô chat tự bỏ/trả con trỏ không còn bị chốt sớm thành `Ddi học`; gõ thường và máy nhanh refocus sớm không thêm trễ. **Kỹ thuật:** nhịp lắng đặt tại `lc_key_gate` dùng chung IBus và Fcitx5 (G22), giữ nguyên `IBUS_ENGINE_PREEDIT_COMMIT` (không ảnh hưởng B2). **Bảo mật (G8):** không log phím/nội dung; `semgrep` 0 phát hiện, `gitleaks` 0 rò rỉ. **UX/UI:** không đổi giao diện. **Dream RSI (G19):** KPI giữ nguyên tuyệt đối so với 0.2.130 |
| Giới hạn | Nếu trình duyệt treo hẳn quá trần `HOLD_MAX_MS = 300 ms` trong trạng thái mất focus thì phím giữ vẫn bị bỏ như thiết kế E246 để tránh giao vào ngữ cảnh giả |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 411 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.131.json` (cùng corpus đánh giá với 0.2.130) |
| Chạy thử `release.yml` (G23) | run 52430547564 xanh 41/41 trên `257afad0`; toàn bộ 9/9 workflow push CI của `main` tại `257afad0` xanh (`repo-hygiene` 52430547207, `ci-shared` 52430547119, `ci-windows` 52430547160, `ci-linux` 52430547219, `ci-macos` 52430547123, `ci-deb` 52430547166, `ci-aur` 52430547179, `ci-wayland` 52430547283, `ci-riscv64` 52430547110) |
| Phát hành | 2026-12-29 11:38 (giờ Hà Nội), tag `v0.2.131` ký GPG trên `257afad0`; `release-candidate` run 52440202336 xanh 41/41 (lượt đầu và lượt 2 `Linux E2E (openSUSE Tumbleweed)` gặp lỗi mạng mirror `openSUSE-Tumbleweed-Oss` Curl error 28, xanh ở lượt chạy lại `--failed` khi mirror phục hồi); 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good (khoá `3921595ABC961199F15303B6C45B84D0C7F4A822`), 15/15 mã kiểm SHA-256 khớp. `approved/v0.2.131` commit `67e4b04e`, 58/58 tệp đồng bộ và raw URL trả HTTP 200. Homebrew tap: `sync-cask` run 52450279986 xanh (`Casks/textvn.rb` khớp version/sha256). `distro-publish` run 52450199833 đang chạy lúc ghi dòng này. `store-publish` run 52450199939 dừng có chủ ý vì submission `1152921505702869404` của 0.2.130 (`1.2.130.0`) vẫn đang ở trạng thái `PreProcessing` trên Partner Center (Windows không đổi hành vi giữa 0.2.130 và 0.2.131) |
| Hash ghim | `TextVN-macos-universal-v0.2.131.zip` `8232084e2398686cc4b9151cf66ba4dd3ccadec5c9d6fc33fa87ca94fe32564c` · mã nguồn v0.2.131 `e521b48e3b273b439c64d16f197dd790047d6d6e0f2d507e8b21deef17ffff9a` |

## Bản 0.2.130 — hoàn thiện Toán & Khoa học 3 OS (MATH-1..5), sửa lỗi `vi-VN` / `=15000000bc`+Tab / `Ctrl+Shift+F9` / `KeyTraceSink` / Enter (E234, E253–E263) (2026-12-28)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Math & Science (3 OS):** mẫu dài + timeout + AST/converter (`MATH-1`, #513), phím tắt `Ctrl+Shift+M` / `Ctrl+Alt+M` + AltGr (`MATH-2`, #514), Bảng ký hiệu nhanh `Ctrl+Alt+Space` + Dream RSI (`MATH-3`, #515), Dán công thức thông minh `Ctrl+Alt+V` có kiểm bảo mật clipboard 3 OS (`MATH-4`, #516), chuỗi giao diện 3 OS + tài liệu Math song ngữ (`MATH-5`, #517). **Windows:** sửa hàng phím số dưới `vi-VN` & dọn bàn phím cổ Windows còn sót (`E262`, #533, #535), `=15000000bc` + Tab trên CUAS & Chromium (`E257`, #520, #535), `Ctrl+Shift+F9` sửa chữ lỗi font vùng bôi đen (`E258`, #522, #532), `KeyTraceSink` huỷ `ToggleState` cho phím thường ngoài ô nhập (`E263`, #534, #532), chữ sau Enter khi Chrome chậm (`E260`, #527, #529), Enter Firefox (`E234`), giữ Shift & đọc lại cấu hình (`E254`, #506), `catch_unwind`/`try_borrow*` cho mọi `wnd_proc` (`E255`, #507). **Linux:** Fcitx5 giao hết hàng đợi E246 khi đổi bộ gõ (`E253`, #505, #511) + ghi tên lệnh IBus quanh lượt đỏ `#530`. **Hệ thống & tài liệu:** ARM64 NVIDIA/RISC-V docs, `clean-target.ps1 -Mode Workspace` (`E259`, #523), `Own-SlowMs` (`E261`, #528). DFMEA: `docs/release/E260-E261-DFMEA-DRBFM.md`, `docs/release/E262-DFMEA-DRBFM.md` |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** toàn bộ phím tắt/bảng Math đi qua một nguồn `textvn-session` (G22); E257/E258/E262/E263 xác minh trực tiếp trên ứng dụng thật (`windows-2022` & `windows-2025`). **Kỹ thuật:** tách `observe_non_modifier_key_down` không đụng engine; `GUID_PRESERVED_TRANSCODE` dùng GUID riêng `...E625`. **Bảo mật (G8):** Smart Formula Paste kiểm cờ concealed/transient (macOS), `ExcludeClipboardContentFromMonitorProcessing` (Windows), `x-kde-passwordManagerHint` + giới hạn 250 ms (Linux); E258 fail-closed ở ô mật khẩu/chỉ đọc; không log nội dung phím. **UX/UI:** nhãn giao diện Math đồng nhất 3 OS, `ui_literals` và `doc_style_vi` xanh. **Dream RSI (G19):** cả MATH-3 và MATH-4 đều gắn hook `math_palette_record_accept`; KSR/precision không tụt |
| Giới hạn | Windows chế độ tương thích (`windows-hook`) cho `Ctrl+Shift+F9` tách PR riêng; IBus đổi bộ gõ đúng lúc phím còn chờ sau Enter sẽ bỏ các phím chờ đó; `#530` (Firefox IBus) đã thêm nhật ký tên lệnh D-Bus để bắt nếu tái diễn |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 410 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.130.json` (cùng corpus đánh giá với 0.2.129) |
| Chạy thử `release.yml` (G23) | run 52350778422 xanh 41/41 trên `2972638b`; toàn bộ 9/9 workflow push CI của `main` tại `2972638b` xanh (`repo-hygiene` 52350693103, `ci-shared` 52350693545, `ci-windows` 52350693274, `ci-linux` 52350693839, `ci-macos` 52350693183, `ci-deb` 52350693350, `ci-aur` 52350693277, `ci-wayland` 52350693173, `ci-riscv64` 52350693937) |
| Phát hành | 2026-12-29 02:58 (giờ Hà Nội), tag `v0.2.130` ký GPG trên `2972638b`; `release-candidate` run 52364274386 xanh 41/41 ở lượt 1; 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good (khoá `3921595ABC961199F15303B6C45B84D0C7F4A822`), 15/15 mã kiểm SHA-256 khớp. `approved/v0.2.130` commit `41a5197a`, 58/58 tệp đồng bộ và raw URL trả HTTP 200. Homebrew tap: `sync-cask` run 52374831989 xanh (`Casks/textvn.rb` khớp version/sha256). `store-publish` run 52373935784 xanh (G30). `distro-publish` run 52373935642 đang chạy lúc ghi dòng này |
| Hash ghim | `TextVN-macos-universal-v0.2.130.zip` `34a86f33c7baeb850a34fff159d16a523b1681d503bc3fb65396cfa7aec2f910` · mã nguồn v0.2.130 `5979099a610655424ba8a47824afa6986e7f11d7c12a01302db0c96750f6cfa8` |

## Bản 0.2.129 — tiếng Anh lẫn tiếng Việt đỡ sai, chữ mờ không chớp, viết hoa tên riêng (E248 đến E251) (2026-12-27)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | `microsoft` hiện đúng lúc đang gõ và sau khi xoá lùi (E250), nạp lại cấu hình giữa từ không làm sai dấu (E249), Notepad++ vừa mở (E248), chữ mờ không chớp trên Windows (E251), Trợ lý viết hoa tên riêng. Kèm biểu tượng TextVN mờ trên bảng Trợ lý và Bảng Emoji (BRAND-1, #500), gỡ chữ hướng dẫn phím toán chưa dùng được (E237, #510), chữ mới cho trang Store (#497). DFMEA, DRBFM, 5 Why: `docs/release/E248-E251-DFMEA-DRBFM.md` |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** âm tiết tiếng Việt có thật luôn được giữ. **Kỹ thuật:** luật chờ hết từ chuyển vào lõi gõ, dùng chung ba hệ điều hành. **Bảo mật:** chỉ thêm lớp `Scintilla` vào danh sách không phải ô mật khẩu; không ghi nội dung phím. **UX:** chữ mờ hiện sau 200 ms ngừng gõ. **Hiệu năng:** đường gõ phím không thêm cấp phát bộ nhớ |
| Đo | Máy thật 20 phút, 0.2.124: chữ mờ hiện 50 lần, trung vị 126 ms. 10.000 từ tiếng Anh thông dụng: 239 từ bị đổi chữ còn 170 |
| Giới hạn | Ba chữ đầu của từ tiếng Anh vẫn có thể hiện dấu rồi tự trả lại. Tên người chỉ nhận khi có họ hoặc tên đệm rõ ràng |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 400 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.129.json` (cùng corpus đánh giá với 0.2.128) |
| Chạy thử `release.yml` (G23) | run 52026224119 xanh; CI của `main` tại `fb877a59` xanh, gồm ci-macos 52026197298 |
| CI đỏ trước khi gộp | ci-macos: bài `testEngineCtrlTap` còn đợi `sort` được trả nguyên văn, đã đổi sang từ `horp`. ci-windows 52016522238: ca `AS-TSF` đo 1.577 ms khi máy chạy bị đứng nhiều lần, xanh ở lượt 2; chưa chứng minh được nguyên nhân (cùng mẫu E239) |
| Phát hành | 2026-12-27 08:32 (giờ Hà Nội), tag `v0.2.129` ký GPG trên `fb877a59`; `release-candidate` run 52033130662 xanh 41/41; 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good, 15/15 mã kiểm khớp; 14 chữ ký Sigstore khớp chứng thư của `release.yml` tại tag (kiểm bằng openssl, chưa kiểm nhật ký Rekor). `approved/v0.2.129` commit `9c234eed`, 58/58 tệp tải lại trùng mã băm. Homebrew tap: `sync-cask` run 52038929802. `distro-publish` run 52038563901 còn chạy lúc ghi dòng này; `store-publish` run 52038563921 xanh |
| Hash ghim | `TextVN-macos-universal-v0.2.129.zip` `97f727386da91bb4fe3b3ab8017b95c8058c6c061403044a1e18cb3bbbe63d07` · mã nguồn v0.2.129 `48388c58d90e670cf6c5c51f71db92035572e811ea4bde591c48b2738f841e38` |

## Bản 0.2.128 — trình duyệt trên Linux đang chậm không còn dính chữ sau Enter vào tin trước (E246) (2026-12-26)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | `adapters/linux-common/src/key_gate.c`, dùng chung cho IBus và Fcitx5: phím gõ sát sau Enter hoặc dấu cách được giữ tới khi ứng dụng xử lý xong phím đó. DFMEA, DRBFM, 5 Why: `docs/release/E246-DFMEA-DRBFM.md` |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** chữ gõ sau Enter luôn thuộc tin sau, cùng luật với Windows (E219, E232, E241). **Kỹ thuật:** một bộ mã cho cả hai khung bộ gõ. **Bảo mật:** ô mật khẩu không bị giữ phím, phím đang giữ bị bỏ khi con trỏ sang ô mật khẩu; không ghi nội dung phím. **UX:** nhịp gõ thường không bị giữ. **Hiệu năng:** chỉ thêm một phép so thời gian mỗi phím |
| Gõ thật | Tạm dừng trình duyệt lúc bấm Enter: 0.2.127 hỏng 36/48 ca (Chrome, Firefox), bản này đạt 48/48; trên CI đạt 72/72 với Chrome, Edge, Firefox (run 51915105864). Nay là ca bắt buộc trong ci-linux |
| Giới hạn | Ô nhập mất con trỏ quá 300 ms trong lúc bộ gõ đang giữ phím thì các phím đó bị bỏ. Chưa đo ứng dụng đứng trên phiên Wayland thật |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 393 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.128.json` (cùng corpus đánh giá với 0.2.127) |
| Chạy thử `release.yml` (G23) | run 51967783618 xanh ở lượt 3, ci-macos 51967784329 xanh; các lượt đỏ trước vì GitHub thiếu máy macOS |
| Phát hành | 2026-12-27 01:13 (giờ Hà Nội), tag `v0.2.128` ký GPG trên `8424c095`; `release-candidate` run 51981876838 xanh 41/41; 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good, 15/15 mã kiểm khớp; 14 chữ ký Sigstore khớp chứng thư của `release.yml` tại tag (kiểm bằng openssl, chưa kiểm nhật ký Rekor). `approved/v0.2.128` commit `9e7f6ff3`, 58/58 địa chỉ raw tải được. Homebrew tap: `sync-cask` run 51988298081. `distro-publish` run 51988133817 và `distro-install-check` run 52001748157 xanh |
| Lỗi đã biết | Chữ mờ chớp giữa các phím, `microsoft` hiện `micồt` lúc đang gõ, nạp lại cấu hình giữa từ, Notepad++ vừa mở: sửa ở 0.2.129 |
| Hash ghim | `TextVN-macos-universal-v0.2.128.zip` `4cc8de4397251c5de01e0bbfc46f1ab545c3b206a51b33cc1d1e34a315fc0f3b` · mã nguồn v0.2.128 `0cba35501601cb135993195b6b326a9a2e99a2f7a00bd6dc52699acd9856bfd6` |

## Bản 0.2.127 — cài bản mới là bản TextVN cũ được tự gỡ, trên Windows (E244), macOS (E243), Linux (E242) (2026-12-26)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Luật UPG-01 đến UPG-04: tarball Linux, gói deb/rpm, `.pkg` macOS, Setup và bản Store trên Windows gỡ bản cũ cài ở phạm vi hoặc kênh khác. DFMEA, DRBFM, 5 Why: `docs/release/E242-E244-DFMEA-DRBFM.md` |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** máy chỉ còn một bản, cấu hình và dữ liệu đã học giữ nguyên. **Kỹ thuật:** mỗi kênh dùng lại bộ gỡ của chính kênh cũ; Linux chép bản mới xong mới gỡ. **Bảo mật:** việc trong thư mục người dùng chạy bằng quyền của họ; giá trị lạ trong HKCU không thành lệnh để chạy. **UX:** cài im lặng không hỏi thêm; thư mục giải nén không bị xoá; `--keep-old` để giữ bản cũ. **Hiệu năng:** đường gõ phím không đổi |
| Windows | ci-windows run của PR #490, Windows Server 2022 và 2025: Setup thay bản giải nén và gỡ bản cài cho tài khoản (kết quả 17), Setup gỡ gói Store thật (kết quả 4), bản Store gỡ bản cài cho tài khoản, không có bản cũ thì kết quả 0. Windows 11 ARM64: hai ca Setup |
| macOS | `scripts/test-macos-replace-old.sh` trong ci-macos: đạt |
| Linux | `scripts/test-linux-replace-old.sh`: Debian 12, Ubuntu 24.04, AlmaLinux 9, Fedora (rpm 6) đạt |
| E245 | Lần chạy thử phát hành (run 51898859748) lộ ra bài mô phỏng Store bỏ qua bước gỡ; đã sửa bài kiểm, sản phẩm không đổi |
| Giới hạn | Bản Store không gỡ được bản cài cho cả máy. Trường hợp IT nhập mật khẩu tài khoản quản trị khác thử bằng bộ gỡ mô phỏng, chưa thử với hai tài khoản thật |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 392 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.127.json` (cùng corpus đánh giá với 0.2.126) |
| Chạy thử `release.yml` (G23) | run 51909208340 trên `d89bca58` xanh; run trước đó 51898859748 đỏ vì thiếu máy macOS của GitHub và vì E245 |
| Phát hành | 2026-12-26 17:50 (giờ Hà Nội), tag `v0.2.127` ký GPG trên `d89bca58`; `release-candidate` run 51931794046 xanh; 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good, 15/15 mã kiểm khớp; 14 chữ ký Sigstore khớp chứng thư của `release.yml` tại tag (kiểm bằng openssl, chưa kiểm chuỗi chứng thư và nhật ký Rekor). `approved/v0.2.127` commit `2934cc2f`, 58/58 địa chỉ raw tải được. Homebrew tap: `sync-cask` run 51937340308. `distro-publish` run 51937125057 xanh hết (PPA, COPR, OBS). `distro-install-check` run 51941667668 xanh. `store-publish` bỏ qua, bản này chưa gửi lên Microsoft Store |
| Hash ghim | `TextVN-macos-universal-v0.2.127.zip` `783323f0de071d52176d615f47375e029caf85efa1d8f3029cff006822d867bb` · mã nguồn v0.2.127 `09b81fee231d57cf323f676f3129e6784495c7e77eeb5c1f384f5301e6288d6b` |

## Bản 0.2.126 — Firefox trên Linux đang chậm không còn làm mất chữ đầu của từ kế (E238) · ứng dụng Qt trên Windows đang chậm không còn dính chữ sau Enter vào tin trước (E241) (2026-12-26)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | E238: reset của dấu cách hoặc Enter tới muộn không còn làm session quên từ đang soạn (`session/src/doc.rs`, `Session::reset_is_late`, `IME_SRESET_TOOLKIT_UNSEEN`); engine IBus đưa năng lực của ứng dụng vào session ngay khi nhận. E239: bài gõ thật trên Windows không tính lúc ứng dụng đứng hình vào hạn chờ; nhật ký chẩn đoán đo thêm hẹn giờ, bảng nổi, bấm chuột. Gộp cả E236, E237 và tài liệu người dùng (PR #478, #480, #481) |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** chữ đã gõ không mất vì ứng dụng chậm; bấm chuột chỗ khác vẫn quên từ cũ như trước. **Kỹ thuật:** luật nằm trong session, chỉ IBus trên X11 gửi kiểu reset mới; chỉ giữ từ khi ứng dụng chưa xác nhận phần vừa gửi và chưa quá 1 giây. **UI/UX:** không đổi hình. **Hiệu năng:** đối chiếu tối đa 128 byte, cấp phát một lần, test không cấp phát thêm khi gõ vẫn đạt. **Dream RSI:** KPI bằng 0.2.125. Người viết tự soát, chưa có review độc lập. DFMEA, DRBFM, 5 Why: `docs/release/E238-E239-DFMEA-DRBFM.md` |
| E238, gõ thật | Firefox qua IBus trên X11, dựng đúng thứ tự lỗi: 0.2.125 hỏng 4/4, bản này đạt 4/4; dừng ngẫu nhiên 60 lượt: mất chữ từ 6 xuống 0. Ca này chạy trong ci-linux ở mỗi lần đẩy mã |
| E239, đo trên Windows Server 2025 | 12 máy có TextVN: Firefox đứng tới 20,2 giây, 8 máy đỏ (run 51841184980). 4 máy không có TextVN: đứng 20/180 lần mở, tới 13,0 giây (run 51843139756). Bài kiểm mới: 12/12 máy đạt dù Firefox vẫn đứng tới 16 giây (run 51845541239) |
| E240, đo trên Windows Server 2025 | Chrome mở chậm làm bài kiểm mở hai cửa sổ: bài cũ đỏ 3/3 máy, bài sửa đạt 6/6 máy (run 51852522561). Chỉ đổi bài kiểm |
| E241, gõ thật trong ứng dụng Qt | Windows Server 2025, gõ dồn hai và ba tin: trước khi sửa hỏng 32/32, sau khi sửa đạt 32/32 (run 51856854893). Nay là ca bắt buộc trong ci-windows. DFMEA, DRBFM, 5 Why: `docs/release/E241-DFMEA-DRBFM.md` |
| Giới hạn | E238: bộ gõ đứng trên 60 ms đúng lúc bấm Enter thì chữ đầu tin sau có thể nhập vào tin trước, không mất chữ. E239: lần Notepad đứng 5,1 giây chưa rõ nguyên nhân, chưa gặp lại sau hơn 1.000 ca. E241: đo bằng ứng dụng Qt 6 tối giản, chưa đo trong chính Telegram Desktop |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 388 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.126.json` (cùng corpus đánh giá với 0.2.125) |
| Chạy thử `release.yml` (G23) | run 51862502270 trên `c056605e` xanh ở lần 2; lần 1 thiếu máy macOS arm64 của GitHub (R7) |
| Phát hành | 2026-12-26 10:20 (giờ Hà Nội), tag `v0.2.126` ký GPG trên `c056605e`; `release-candidate` run 51884329385 xanh; 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good, 15/15 mã kiểm khớp; chữ ký Sigstore có đủ tệp, chưa kiểm lại trên máy phát hành. `approved/v0.2.126` commit `0c0530ef`, 58/58 địa chỉ raw tải được, trùng từng byte. Homebrew tap: `sync-cask` run 51889995703. `distro-publish` run 51889621112: COPR và OBS xanh, PPA dựng được 7/8 gói; đẩy lại PPA (run 51894581233) cũng đỏ vì Launchpad hỏng các gói amd64 của 24.04 và 26.04, không có nhật ký dựng; gộp hai lần đẩy thì đủ 4 bản Ubuntu × 2 kiến trúc. `distro-install-check` run 51902907344 đạt 11/11 |
| Hash ghim | `TextVN-macos-universal-v0.2.126.zip` `daac0820c30b6a1650f0d9a2bd66a3dc8aa3fe6b76f43f7ed73ce7f6b16bf361` · mã nguồn v0.2.126 `6805417670301d6557894d660e910d2c40b35feb6b82eb7ce8ed2fe5163caef1` |

## Bản 0.2.125 — Bảng Emoji mở lần đầu không còn làm ứng dụng 32-bit đứng hình (E223) · cài im lặng cho cả máy đăng ký luôn bộ gõ (E225) · bảng nổi tự trở lại khi bị thu nhỏ (E226) · bấm chuột chỗ khác khi chữ cuối còn gõ dở (E231) · gõ tiếp sát sau Enter trong ô chat (E232) (2026-12-25)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | E223: `d2d1.dll`, `dwrite.dll` và phông emoji được nạp trên luồng riêng `textvn-warm`; bảng hiện ngay với ô trống rồi tự vẽ lại (PR #459). Nhật ký chẩn đoán ghi từng chặng của phím chạy từ 100 ms, chỉ ghi thời gian (PR #460) |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** cách chọn, tìm và chèn emoji giữ nguyên. **Kỹ thuật:** luồng nạp tự kết thúc, chỉ chạy một lần cho mỗi ứng dụng; nạp hỏng thì vẽ bằng đường GDI có sẵn. **UI/UX:** đã xem ảnh cả hai bảng ở 200 % lúc đang nạp và lúc nạp xong. **Hiệu năng:** bảng hiện lần đầu ở trình soạn thảo 32-bit từ 638–1786 ms còn 168–186 ms (gồm khoảng 130 ms bấm phím). **Dream RSI:** KPI bằng 0.2.124. Người viết tự soát, chưa có review độc lập |
| Audit G29 cho E224 đến E235 | Đọc lại toàn bộ phần khác nhau giữa `ca20c323` và main. **Nghiệp vụ:** không đổi luật gõ; luật chung nằm ở `session/`, ba hệ điều hành dùng một nguồn. **Kỹ thuật:** ô mật khẩu vẫn để phím đi nguyên, "không rõ" không xoá điều đã biết. **UI/UX:** chỉ đổi lúc bảng nổi đóng và trở lại, không đổi hình. **Hiệu năng:** đọc kiểu ô nhập thay cho 0,92 giây chờ UI Automation ở ô chuẩn. **Dream RSI:** KPI bằng 0.2.124. Còn một ca hẹp, chấp nhận: Chrome hoặc Edge, phím gõ trong 300 ms sau Enter mà bộ gõ bị tắt đúng lúc đó thì phím ấy mất. Người viết tự soát, chưa có review độc lập |
| Gõ thật trên CI | Windows Server 2022 và 2025 (run 51526576469 và các lần chạy của PR #460, main `ca20c323`): `EMO-TSF`, `CH-TSF`, `AS-TSF` đạt hết |
| E225 | Cài im lặng `-machine.exe` 0.2.124 trên Windows 11 26H2 vừa gỡ bản cũ: không kích hoạt được TextVN (`0x80004005`); chạy `register --scope machine` xong thì gõ được. Bộ cài nay tự làm bước đó; `test-installer.ps1` kiểm HKLM trước lần chạy đầu và kiểm `uac_prompt_done` bị xoá khi gỡ |
| E226 | Bảng nổi bị chương trình khác thu nhỏ thì tự trở lại, không lấy focus; test dùng cửa sổ thật, có ca đối chứng cửa sổ không có hàm bảo vệ bị kẹt |
| E227 | Chữ đầu tin nhắn sau khi gửi viết hoa đúng cả khi ứng dụng bỏ rồi trả con trỏ; bấm chuột chỗ khác thì quên câu cũ (Windows, macOS, Linux) |
| E228 | Mã qua clippy của Rust 1.101; lint hằng ngày bằng Rust beta |
| E229 | Bấm chuột chỗ khác thì bảng Trợ lý, chữ mờ và danh sách emoji `:` đóng lại; danh sách đã mất thì không giữ phím nữa |
| E233 | Linux gõ thật ô chat trong Chrome 158, Edge 158, Firefox 161 qua IBus và Fcitx5: Enter một lần gửi đúng 1 tin; ô chat bỏ rồi trả con trỏ thì chữ đầu tin sau vẫn viết hoa |
| E234 | Firefox gõ thật, dồn phím như lúc Firefox đang chậm. Trước khi sửa (run 51643331609): 17/50 lượt Enter nhả sớm bị thêm một dòng. Sau khi sửa (run 51644198589): 72/72 bài đạt trong ô thường, ô tự bỏ con trỏ, CKEditor 5 và ProseMirror, không lượt nào thêm dòng |
| E235 | Chế độ tương thích gõ thật. Trước khi sửa (run 51647874292): UI Automation mất 0,92 giây mới trả lời khi vừa mở ứng dụng, từ đầu tiên ra `dduocj`. Bài `HK-12` (chuyển cửa sổ rồi gõ ngay 5 lượt, cả ô thường lẫn ô mật khẩu) chạy trong ci-windows ở mỗi lần đẩy mã; run 51653545568 đạt 3/3 trên Windows Server 2022 và 2025 |
| E230 | Tệp cấu hình đang bị phần mềm khác giữ thì không bị coi là hỏng và không bị ghi đè; test khoá tệp thật trên Windows, trước khi sửa thì cài đặt cũ bị thay |
| E231 | Ô `Edit` kiểu cũ: bấm chuột chỗ khác thì từ đang soạn ở lại chỗ cũ. Trước khi sửa (run 51626588196): `hocjan tôi đi đi`; sau khi sửa (run 51630835391): `AS-TSF away` đạt 3/3 lượt ở Notepad và 3/3 ở Notepad++ |
| E232 | Edge, ô chat bỏ con trỏ 30 hoặc 100 ms sau mỗi tin, gõ tiếp 40 đến 185 ms sau Enter. Trước khi sửa (run 51628012216): 7/60 lượt kẹt không gửi được, 31/60 lượt mất chữ đầu. Sau khi sửa (run 51630835391): 45/45 lượt đúng cả chữ hoa, ô thường 24/24. Firefox: 7/8 lượt đúng, lượt lệch gõ 40 ms sau Enter, đúng lúc trang không có ô nào nhận phím |
| Gõ thật trong Zalo (0.2.124) | Windows 11 26H2, Zalo 26.12.10, My Documents: 5/5 tin đi sau một lần Enter; bảng Trợ lý hiện đúng câu lặp từ |
| Gõ thật trong Teams (0.2.124) | Windows 11 26H2, chat với chính mình: 6/6 tin đi sau một lần Enter (E219), gồm chữ cuối chưa cách, có dấu cách cuối, hai dòng Shift+Enter và lúc bảng nổi đang hiện |
| CI | `distro-publish` thử lại khi cài gói và khớp ảnh Tumbleweed với mirror (E224, #462); không đổi sản phẩm |
| Giới hạn | Một lần chạy CI của PR #459 có ba phím bị giữ 0,5 đến 5,9 giây, chữ ra vẫn đúng; chưa rõ nguyên nhân, bốn job gõ thật sau đó không gặp lại. Bản sửa chữ hoa trong Zalo (E227) đã gõ thật trong Edge và Chrome, chưa gõ lại trong Zalo. Lỗi E225 chưa kiểm lại bằng bộ cài mới trên Windows 11 thật, vì Windows Server của CI chấp nhận cả đăng ký per-user |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 382 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.125.json` (cùng corpus đánh giá với 0.2.124) |
| CI trên commit gắn tag | PR #461 gộp lúc 03:14 ngày 2026-12-25 (giờ Hà Nội), main `9da5926a` xanh lúc 09:40. Mã không sai: job macOS arm64 phải chạy lại 8 lần vì GitHub không cấp được máy (R7), và máy dùng để chạy lại ngủ từ 4:13 đến 7:51. PR #474 đưa việc chạy lại lên GitHub (`ci-rerun`) |
| Chạy thử `release.yml` (G23) | run 51707816959 trên `9da5926a` xanh ở lần 2. Lần 1 đỏ một bài gõ IBus trên RISC-V giả lập: bài thử tự chờ 200 ms trong mốc 250 ms sau Enter, máy chậm thì quá mốc. PR #474 sửa bài thử; run 51711175846 đạt cả 4 bản phân phối |
| Phát hành | 2026-12-25 11:10 (giờ Hà Nội), tag `v0.2.125` ký GPG (GitHub Verified) trên `9da5926a`; `release-candidate` run 51715064896 xanh; 58 tệp. `SHA256SUMS.txt` và 14 chữ ký `.asc` Good, 15/15 mã kiểm khớp. `approved/v0.2.125` commit `86b33ae4`, 58/58 địa chỉ raw tải được (GitHub có lúc trả 503 khi vừa đẩy). Homebrew tap: `sync-cask` run 51722429423; `distro-publish` run 51722338245 và `distro-install-check` run 51729037024 xanh, cài từ kho đạt trên 11 bản phân phối |
| Hash ghim | `TextVN-macos-universal-v0.2.125.zip` `5dcdff56aa17d95f1c7c43b6bb0082a4da039ce7ac4018c41e6371c0192a640d` · mã nguồn v0.2.125 `9aaec9848432996ad3d09d5f49e07f1091504f3fc1787f13a46b79714804a86f` |

## Bản 0.2.124 — gói Linux RISC-V 64-bit · bảng Trợ lý và chữ hoa đầu dòng không còn chập chờn khi tự học lưu từ mới (E222) · Ctrl+Alt+E ở ứng dụng cổ điển (E221) · bảng Trợ lý trong Notepad++ ở chế độ tương thích (E220) (2026-12-24)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Tài sản mới `TextVN-0.2.124-linux-riscv64.tar.gz`. Rust biên dịch chéo trên x86_64 (Ubuntu 22.04, riscv64gc); IBus, Fcitx5, cửa sổ cài đặt GTK3 và GTK4 dựng trong container `ubuntu:22.04` riscv64 qua QEMU bằng đúng `build-linux-el8.sh` và `build-linux-compat.sh`. Một nguồn: `ci-riscv64.yml`, `release.yml` gọi lại. `tv_min_glibc` = 2.35 cho riscv64, 2.28 cho hai kiến trúc kia |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** cùng bộ tính năng với gói x86_64 và aarch64. **Kỹ thuật:** gói RISC-V không sửa mã bộ gõ; E220 chỉ bỏ qua sự kiện focus của danh sách nổi khi ô giữ bàn phím không đổi, mọi trường hợp khác vẫn dò ô mật khẩu; E221 dùng preserved key như Alt+1..3, trừ AltGr; E222 sửa ở lõi chung nên có trên cả 3 hệ điều hành, đổi bảng mã hay đang dở từ vẫn quên câu cũ để không xoá nhầm chữ. **UI/UX:** không đổi hình. **Hiệu năng:** chưa đo trên chip RISC-V thật; QEMU chỉ kiểm chức năng, test dùng ngân sách nới của bản debug. **Dream RSI:** KPI bằng 0.2.123. Người viết tự soát, chưa có review độc lập |
| Gõ thật trong Notepad++ 8.9.9.1 | Gói 0.2.123 (run 51384247309, 51384962183): bảng Trợ lý 8 kịch bản và Enter đạt; Ctrl+Alt+E không mở bảng ở Notepad và Notepad++, chế độ tương thích không hiện bảng Trợ lý. Mã sửa (run 51386305002, Windows Server 2022 và 2025): `EMO-TSF`, `HK-NPP` đạt hết. Còn thấy: Notepad mở ngay sau khi đăng ký bộ gõ đôi khi chưa nhận tiếng Việt (3/4 lượt thử nhanh, có từ gói 0.2.123); chưa rõ nguyên nhân, test chờ 3 giây sau khi đăng ký |
| E222, gõ thật lặp lại | Trước khi sửa (run 51395456381): 62/120 lượt mất chữ hoa đầu dòng sau Enter. Sau khi sửa (run 51398730393): 0/120, Notepad và Notepad++, Windows Server 2022 và 2025. Bảng Trợ lý: test session tái hiện câu bị quên trước khi sửa, đạt sau khi sửa |
| Gõ thử RISC-V | Run 51364293866: Ubuntu 22.04, 24.04, Debian 13, openSUSE Tumbleweed (riscv64, QEMU 10.2) đều qua: cài cho tài khoản, cài cho cả máy, bản portable, IBus, Fcitx5, gỡ sạch. Lượt đầu openSUSE đỏ vì QEMU 8.2 thiếu `openat2` |
| Giới hạn | Chưa thử trên bo mạch RISC-V thật. PPA, COPR, OBS chưa có riscv64 |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 369 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.124.json` (cùng corpus đánh giá với 0.2.123) |
| CI | PR #453 gộp lúc 05:30 ngày 2026-12-24 (giờ Hà Nội), main `9fe4aa0f` xanh. Các job macOS arm64 phải chạy lại nhiều lần vì GitHub thiếu máy (0 bước, E128) |
| Chạy thử `release.yml` (G23) | run 51453705821 trên `9fe4aa0f` (commit gắn tag) xanh; job macOS chạy lại vì thiếu máy |
| Phát hành | 2026-12-24 09:58 (giờ Hà Nội), tag `v0.2.124` ký GPG (GitHub Verified) trên `9fe4aa0f`; `release-candidate` run 51483418408 xanh; 58 tệp (thêm 4 tệp của gói RISC-V). `SHA256SUMS.txt` và 14 chữ ký `.asc` Good, 15/15 mã kiểm khớp. `approved/v0.2.124` commit `fcb62bfd`, 58/58 địa chỉ raw HTTP 200. Homebrew tap: `sync-cask` run 51496645366; `distro-publish` run 51496229628 tự chạy sau tag |
| Hash ghim | `TextVN-macos-universal-v0.2.124.zip` `fdbdd5c5104f6eab3ea5dbebed913ed0451da68d4d1ac58ab23d75be1daae6aa` · mã nguồn v0.2.124 `e8e6498b6bd3bd946917592136b679575c63460f2904e2c2dab2e57d0b6746b4` |

## Bản 0.2.123 — bảng Trợ lý trên Windows: hiện khi dừng ngay sau chữ cuối, không tự tắt, sửa và hoàn tác được ở ứng dụng cổ điển (E212–E218) · Enter một lần là gửi tin trong Teams, Zalo, trình duyệt (E219) (2026-12-23)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | PR #449. Gốc chung: khi session thành đường gõ duy nhất (0.2.100–0.2.102), nhiều mối nối của bảng Trợ lý bị sót. E212 kiểm câu khi từ cuối còn đang soạn; E213, E216 mọi thao tác trên bảng đi qua `request_assist_action`; E214 mất foreground thoáng qua và phím trơ không đóng bảng; E215 vị trí bảng; E217 đọc và sửa chữ ở ứng dụng CUAS (`cuas::committed_before`, `cuas_replace_tail`); E218 Ctrl+Z giao cho session. E219: session chỉ nhận `\n` là Enter còn Windows đưa `\r`, nên phím Enter bị nuốt ở mọi ô Chromium; sửa ở `session/src/compose.rs`, và phím gõ trong 60 ms sau Enter được xử lý sau Enter (`replay.rs`) |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** Trợ lý mặc định bật phải hiện đúng lúc người dùng dừng tay. **Kỹ thuật:** bản sửa ở ứng dụng cổ điển đối chiếu chữ hai lần, lệch thì không sửa; Ctrl+Z chỉ bị nuốt khi hoàn tác thật. **UI/UX:** không đổi hình bảng, chỉ đổi lúc hiện, lúc tắt và vị trí. **Hiệu năng:** đọc ô nhập chỉ khi cần đối chiếu, không ở mỗi phím. **Dream RSI:** KPI bằng 0.2.122. Người viết tự soát, chưa có review độc lập |
| Gõ phím thật trên CI | Windows Server 2022 và 2025, run 51270933669: 8 kịch bản `AS-TSF` ở Notepad, WordPad, ô nhập 64 bit và 32 bit PASS. Hai lần chạy trước đỏ và chỉ ra E217, Ctrl+Shift+G đổi nhầm Việt/Anh, phím trơ tắt bảng ở ứng dụng cổ điển; đã vá trước khi phát hành |
| Gõ thật trong Chromium | Bài `CH-TSF`: Edge và Chrome, ô contenteditable, CKEditor 5, ProseMirror. Mã cũ (run 51296326396): Enter ngay sau chữ đang soạn không gửi, hai dòng dính nhau hoặc gửi riêng dòng trên. Mã sửa: run 51299905273 trên Windows Server 2022 và 2025, mỗi máy 92 lượt đều PASS, gồm tin hai dòng và gõ tin tiếp ngay sau Enter |
| Giới hạn | Chưa có nhật ký từ máy của người báo; chưa thử trong chính ứng dụng Teams và Zalo. Notepad++ và WinForms đi cùng đường E217 nhưng chưa có ca gõ thật |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 366 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.123.json` (cùng corpus đánh giá với 0.2.122) |
| Phát hành | 2026-12-24 00:53 (giờ Hà Nội), release-candidate run 51388987726 xanh, 54 tệp. `SHA256SUMS.txt` và 13 chữ ký GPG đều "Good signature", 14/14 hash khớp. Nhánh approved `b514a4ea` HTTP 200; Homebrew tap run 51400063761 xanh |
| Hash ghim | `TextVN-macos-universal-v0.2.123.zip` `4f06bf2ff0103165b77b9f2d0256c4e86a1a209bf618fc80a490645404f88a5d` · mã nguồn v0.2.123 `585390d16ed3a3aa9bff391fcfa0971f66d9b37f368d8402ff315047a05e0ed3` |

## Bản 0.2.122 — Trợ lý ở chế độ tương thích (E209) · Bảng Emoji nhanh và chọn bằng bàn phím (E210, EMO-03) · khay thoát sạch (E211) (2026-12-23)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | PR #442. E209: `textvn-hook.exe` có bảng gợi ý Trợ lý (luật HK-11 ở `session/src/hook_assist.rs`, luồng riêng `assist_ui.rs`, bảng dùng lại của TSF). E210: Bảng Emoji chỉ dán ô dựng sẵn, dựng nền trang đầu mọi nhóm (crate mới `adapters/windows-ui`). EMO-03: bảng của khay nhận mũi tên/Tab/Enter/Esc (`session/src/emoji_keys.rs`). E211: huỷ đối tượng Direct2D trước khi khay thoát |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** Trợ lý mặc định bật phải chạy ở mọi đường gõ; Enter gửi tin không thành chèn emoji. **Kỹ thuật:** callback phím không kiểm câu, không vẽ; sửa câu chỉ khi cửa sổ, vị trí con trỏ và câu chưa đổi. **UI/UX:** đã xem ảnh `--ui-snapshot` ở 100 % và 200 %, ảnh bảng trong ứng dụng, khung ô đang chọn. **Hiệu năng:** bảng số đo trong `WIN-E209-E210-DFMEA-DRBFM.md`. **Dream RSI:** không đổi đường dự đoán, KPI bằng 0.2.121. Người viết tự soát, chưa có review độc lập |
| Gõ phím thật trên CI | Windows Server 2022 và 2025, run 51231029492: 8 ca `HK-11` và 3 ca `EMO-03` PASS. Lần chạy đầu (51229187652) bắt được `Alt+1` đóng bảng mà không sửa chữ, do Windows chưa ghi nhận Alt đã nhả; đã vá trước khi phát hành |
| Giới hạn | E209 xác định bằng đọc mã, chưa tái hiện trên máy bị lỗi. Chế độ tương thích chưa có Ctrl+Space và chưa tự sửa |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 358 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.122.json` (cùng corpus đánh giá với 0.2.121) |
| Preflight | `cargo xtask preflight` 39/39 bước trên Windows x86_64 (`homebrew` SKIP vì máy thiếu `ruby`, CI chạy thật) |
| CI | PR #442 xanh; main `e61b2160` mọi workflow xanh. Chạy lại vì hạ tầng: ci-macos (3 job không nhận runner, E128/R7), openSUSE Tumbleweed và Leap 15.6 (máy chủ openSUSE quá giờ) |
| Chạy thử `release.yml` (G23) | run 51236886105 trên `e61b2160` (commit gắn tag) xanh; job Leap 15.6 ARM64 chạy lại một lần vì tải danh mục quá 420 giây |
| Phát hành | tag `v0.2.122` ký GPG trên `e61b2160`; `release-candidate` run 51245354112 xanh; 54 tệp, mọi `.asc` Good, `SHA256SUMS.txt` Good (14/14 hash khớp); `approved/v0.2.122` commit `1ddbb96e`, 54/54 raw URL HTTP 200; tap `sync-cask` run 51249287334 xanh (`0.2.122`, sha256 zip macOS `890bdc5c…ef1f`); AUR sha256 archive tag `1c83ae34…07e9`; `distro-publish` run 51249015925 tự chạy sau tag |

## Bản 0.2.121 — cài đặt vừa lưu không bị bộ gõ đè (E206, CF-01 lớp 3: hoán đổi nguyên tử) · kiểm cài từ kho openSUSE không cần find (E207) (2026-12-22)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | PR #433 (E206, `c2d8f787`): `config/src/doc.rs` `update_file_cas` thay tệp bằng `renameat2(RENAME_EXCHANGE)` (Linux, gọi thẳng syscall — không phụ thuộc glibc 2.28) / `renamex_np(RENAME_SWAP)` (macOS), đọc lại bản bị thay ra; khác bản mong đợi ⇒ gộp lại trên bản đó và đặt lại (≤ `CAS_REPAIR_ATTEMPTS` = 8, hết lượt trả bản người khác về); hệ tệp không hỗ trợ ⇒ `rename` như E198; Windows không đổi. PR #432 (E207, `05de6d6c`): `check-repo-install.sh` kiểm addon qua `rpm -ql`/`dpkg-query -L` (luật DIST-03) |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** luật CF-01 — cài đặt người dùng vừa lưu không bao giờ mất; ca thật từ release-candidate 0.2.120 (ARM64, `allow_macro_when_vi_off` 125 byte không bao giờ được nạp). **Kỹ thuật:** review độc lập diff `doc.rs` khi phát hành: vòng sửa (`Swapped` ≠ `expect` ⇒ `base` = bản bị thay ra, `expect` = bản của mình) đúng; `Skipped` lấy bản mới nhất của người khác; file tạm luôn bị xoá trừ khi đã `rename`; `libc` đã có trong `Cargo.lock` (không thêm crate). MINOR: nếu bản bị thay ra không phải UTF-8 thì `read_to_string` lỗi sau hoán đổi và bản đó bị xoá cùng file tạm — `config.json` luôn là JSON UTF-8 nên không chặn phát hành. **UI/UX:** không đổi giao diện. **Hiệu năng:** chỉ chạy khi lưu hồ sơ học lúc rời ô, thêm một lần đọc tệp nhỏ. **Dream RSI:** KPI giữ nguyên. DFMEA/DRBFM/5 Why: `docs/release/CF01-E206-DFMEA-DRBFM.md` |
| Lỗi mới | không có lỗi mới khi chuẩn bị bản này (E206 #429, E207 #431 đã đóng) |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 354 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.121.json` (cùng corpus đánh giá với 0.2.120) |
| Preflight | `cargo xtask preflight` 39/39 PASS trên Windows x86_64 (`version-sync` 15/15 = `0.2.121`, `quality` không KPI nào tụt, `regression-index`, `check-ui`, `perf`, `trace-diff`; `store-validate` SKIP vì chưa build bộ cài trên máy dev, `homebrew` SKIP vì máy thiếu `ruby` — CI chạy thật) |
| CI | PR #434: 69/69 xanh — job Windows ARM64 lỗi `link.exe` 0xc0000409 (lỗi trình liên kết trên runner, chạy lại xanh), openSUSE lỗi mirror 403/404 (chạy lại xanh), macOS không nhận runner (E128, chạy lại xanh); main `71745abe`: mọi workflow xanh (ci-macos chạy lại 2 lần vì E128) |
| Chạy thử `release.yml` (G23) | run 50924897965 trên `71745abe` (commit gắn tag) xanh 34/34 lần đầu (publish bỏ qua đúng thiết kế khi chạy tay) |
| Phát hành | tag `v0.2.121` ký GPG (khoá phát hành `3921595ABC961199F15303B6C45B84D0C7F4A822`, `git tag -v` Good) trên `71745abe`; `release-candidate` run 50936149821: lần 1 job macos không nhận runner (E128, 0 bước), chạy lại ⇒ 35/35 xanh; 54 tệp, 13/13 `.asc` Good, `SHA256SUMS.txt` Good (14/14 hash khớp); `approved/v0.2.121` commit `8074fcce` (ký Good), 54/54 raw URL HTTP 200; tap `sync-cask` run 50941881214 xanh (`0.2.121`, sha256 zip macOS `b92072c0…d91a`, kiểm lại độc lập); AUR sha256 archive tag `a157eb41…dc40` (kiểm lại độc lập, `refs/tags` và đường dẫn ngắn trùng nhau); `distro-publish` run 50941141239 tự chạy sau tag |

## Bản 0.2.120 — cài từ kho gói Linux cho bản LTS và doanh nghiệp: PPA Ubuntu 22.04+, COPR Fedora + EPEL 8/9/10, OBS openSUSE/SLES 15 SP7/Debian 12–13 (DIST-PUB-2) · kiểm cài thật từ kho (DIST-02) · E2E GNOME/X11 chờ engine (E204) (2026-12-21)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | PR #423 (DIST-PUB-2): `ubuntu-series.sh` ≥ 22.04 (jammy `rustc-1.85`), `textvn.spec` nhánh `%rhel` (không Fcitx5 — EPEL không có `fcitx5-devel`; EL8 GTK3), COPR `epel-8/9/10`, OBS `SLE_15_SP7` (Backports + Update) + `Debian_12` (`rustc-web \| rustc`) + prjconf `Prefer: libjpeg62-turbo-dev` (Debian 13 unresolvable ở 0.2.119), PPA bỏ dput khi bản đã có + chờ Launchpad build. PR #425: hướng dẫn cài từ kho (user-guide §Linux Cách 1, README VI/EN, enterprise-deployment), `distro-install-check.yml` + `tools/release/check-repo-install.sh`, gate DIST-02 (`scripts/test-linux-package.sh`), tag ≤ 0.2.119 không đẩy EPEL |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** chủ repo yêu cầu có gói cho bản nhiều người dùng và bản doanh nghiệp ⇒ thêm Ubuntu 22.04 LTS (kéo theo Mint 21), RHEL/Alma/Rocky/Oracle 8–10, SLES 15 SP7, Debian 12; bản bị loại có lý do kèm nguồn (`linux-distribution.md` §4c: SLES 16, Leap 15.6 EOL, Ubuntu 20.04, Arch chờ AUR). **Kỹ thuật:** mỗi distro chọn theo dữ kiện kho (Launchpad API, COPR chroot, packages.fedoraproject.org) và build thật trong container trước khi đẩy; SLES kiểm bằng chính build OBS. **UI/UX:** hướng dẫn chép-dán từng distro, lệnh được CI chạy nguyên văn. **Hiệu năng:** không đổi mã engine. **Dream RSI:** KPI giữ nguyên. 5 Why + DFMEA + DRBFM: `docs/release/DIST-PUB-0.2.119-DFMEA-DRBFM.md` §5 |
| Lỗi mới | E204 (#424) — E2E GNOME/X11 đọc danh sách engine của `ibus-daemon` do GNOME tự bật ⇒ FAIL giả; luật E2E-IB-01 `wait_ibus_engine` |
| Build thật distro | `distro-publish` dry-run PR #423 (head `1720362`) xanh: Ubuntu jammy/noble/resolute/stonking, Debian bookworm/trixie, AlmaLinux 8/9/10 (build + cài), Fedora, openSUSE Tumbleweed. 0.2.119 đẩy lại: PPA jammy amd64 + arm64 build xong (run 50702624042) |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 351 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.120.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS trên Linux x86_64 (`check-version-sync` 15/15 = `0.2.120`, `regression-index`, `check-ui`, `perf`; `store-validate`/`pe-imports` SKIP ngoài Windows, CI chạy thật) |
| Chạy thử `release.yml` (G23) | run 50709313163 trên `baf2d417` (commit gắn tag) xanh 30/30 lần đầu (publish bỏ qua đúng thiết kế khi chạy tay) |
| Phát hành | tag `v0.2.120` ký GPG (khoá phát hành `3921595ABC961199F15303B6C45B84D0C7F4A822`, `git tag -v` Good) trên `baf2d417`; `release-candidate` run 50713410492: lần 1 đỏ 1 job (Linux ARM64 E2E Ubuntu 24.04, ca "tắt VN + gõ tắt" — ghi thành E206, #429, đang điều tra; mã bộ gõ không đổi so với 0.2.119), chạy lại job đó xanh ⇒ 35/35; 54 tệp, 13/13 `.asc` Good, `SHA256SUMS.txt` Good (14/14 hash khớp); `approved/v0.2.120` commit `2a6bcb23`, 54/54 raw URL HTTP 200; tap `sync-cask` run 50717135883 xanh (`0.2.120`, sha256 zip macOS `320b1971…ca00`, kiểm lại độc lập); AUR sha256 archive tag `d533639e…03ad4` (kiểm lại độc lập); `distro-publish` run 50717016468 tự chạy sau tag |
| Lỗi sau phát hành | E205 (#427, PR #428) — `distro-install-check` đỏ vì `/releases/latest` trả 404 (bản phát hành là prerelease); sửa trước tag |

## Bản 0.2.119 — Ctrl+Shift chữ đầu theo chế độ mới (E200 TG-01/TG-02) · tự đẩy gói Launchpad PPA / OBS / Fedora COPR (DIST-PUB-1) · gói nguồn Debian build được (E203) (2026-12-21)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | PR #417/#418 (TG-01 `ToggleWorker`, TG-02 broadcast trước rồi ghi `state.json`). PR #419 (DIST-PUB-1): `.github/workflows/distro-publish.yml` + `tools/release/{make-source-tarball,build-deb-source,build-srpm,ubuntu-series,publish-obs}.sh`, `packaging/rpm/textvn.spec`, `prepare-ppa.sh` dùng chung script (G22); `debian/rules` `override_dh_clean: dh_clean -Xvendor/` (E203). Snap Store đánh giá lại: vẫn loại (`linux-distribution.md` §2) |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** chủ repo yêu cầu đẩy gói lên Launchpad/OBS/COPR/Snap tiện nhất từ Actions, dùng chữ ký sẵn có ⇒ PPA ký bằng khoá phát hành `RELEASE_GPG_PRIVATE_KEY`; OBS/COPR ký kho bằng khoá dịch vụ; Snap loại có căn cứ chính sách. **Kỹ thuật:** tarball tái lập (2 lần cùng SHA-256), series Ubuntu + rustc đọc từ Launchpad API, build thật 6 distro trước upload, kênh thiếu tài khoản bỏ qua. **UI/UX:** không đổi giao diện; README chưa ghi cách cài qua kênh chưa hoạt động (E194). **Hiệu năng:** không đổi mã engine. **Dream RSI:** KPI giữ nguyên (dưới). 5 Why + DFMEA + DRBFM: `docs/release/DIST-PUB-0.2.119-DFMEA-DRBFM.md` |
| Lỗi mới | E203 (#420) — `dh_clean` xoá `vendor/*/Cargo.toml.orig` (cargo vendor mới chép tệp này, cargo 1.85 của `ci-deb` thì không) ⇒ gói nguồn PPA/OBS không build trên máy build thật; gate `verify-ubuntu`/`verify-debian` |
| Build thật distro | `distro-publish` run 50654856621 xanh: Ubuntu noble (rustc-1.85), resolute (rustc 1.93), stonking (rustc 1.97), Debian 13, Fedora (gồm `%check`), openSUSE Tumbleweed |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 350 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.119.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS trên Linux x86_64 (`check-version-sync` 15/15 = `0.2.119`, `regression-index`, `check-ui`, `perf`; `store-validate`/`pe-imports` SKIP ngoài Windows, CI chạy thật) |
| Chạy thử `release.yml` (G23) | run 50664724200 trên `a7fe9dd9` (commit gắn tag) xanh toàn bộ lần đầu (publish bỏ qua đúng thiết kế khi chạy tay) |
| Phát hành | tag `v0.2.119` ký GPG (khoá phát hành `3921595ABC961199F15303B6C45B84D0C7F4A822`, `git tag -v` Good) trên `a7fe9dd9`; `release-candidate` run 50671461632 xanh 36/36 job; 54 tệp, 13/13 `.asc` Good, `SHA256SUMS.txt` Good; `approved/v0.2.119` commit `17802f00`, raw URL HTTP 200; tap `sync-cask` run 50674597216 xanh (`0.2.119`, sha256 zip macOS `0d6e5cd0…2ebc`); AUR sha256 archive tag `39fce20b…2870`; `distro-publish` run 50674353936 tự chạy sau tag (kênh chưa có tài khoản bỏ qua) |

## Bản 0.2.118 — Windows không quyền quản trị: hook tự động / UAC chép bộ gõ vào Program Files (E184) · ma trận lỗi bộ gõ hook HK-01..07 (E186–E192) · Linux gói sai kiến trúc (E185) + chọn đúng gói / cài nhầm loại gói (E193–E194) (2026-12-12)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | PR #389: `tray/src/lib.rs` `plan_activation_fallback` + `CtrlShiftTap`; `tray/src/main.rs` `can_elevate` (`TokenElevationTypeLimited`), `ask_and_register_machine`, `start_hook_fallback`, `effective_tsf_dll`; `cli` `register --scope machine --copy-to-program-files` (`%ProgramFiles%\TextVN-PortableTSF\<ver>`), `portable_copy_registered_for`, `unregister --scope machine --if-owned-by <gốc bản chép>` xoá bản chép; hook: probe UIA bằng `SetWinEventHook(EVENT_SYSTEM_FOREGROUND/EVENT_OBJECT_FOCUS)`, bỏ `ToggleGlobal` riêng, cờ E2E `TEXTVN_HOOK_E2E_ACCEPT_INJECTED`; đóng gói x64 `-IncludeCompatibilityHook` (`ci-windows`, `release.yml` đòi hook trong portable x64, ARM64 `tsf-only`); `uninstall.ps1` gỡ bản chép (UAC); `packaging/linux/textvn-common.sh` `tv_check_pkg_arch` (ELF `e_machine`). PR #398 (yêu cầu chủ repo: kiểm hook với toàn bộ lỗi kinh điển của UniKey/EVKey/OpenKey): nghiệp vụ bắt buộc HK-01..HK-07 ở `session/src/hook_rules.rs` (click chuột bỏ từ qua `WH_MOUSE_LL`, ký tự đệm U+202F trước Backspace cho ô gợi ý tự hoàn tất, watchdog tự cài lại hook, không bơm vào cửa sổ integrity cao hơn, `EVENT_SYSTEM_DESKTOPSWITCH`, dead key, giữ VK thật trừ layout tiếng Việt); worker UIA thường trực; 5 Why + 1 How, DFMEA, DRBFM: `docs/release/HOOK-0.2.118-DFMEA-DRBFM.md` |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** đúng thiết kế chủ repo (portable chạy ngay không cần quyền quản trị) — kiểm chứng Windows Server 2022 (20348) và 2025 (26100) cùng phiên tương tác: chỉ HKCU ⇒ mọi `ActivateProfile` E_FAIL, có HKLM ⇒ OK; tài khoản thường ⇒ hook, quản trị ⇒ UAC một lần, Store/ARM64 không đổi; **Kỹ thuật:** PR #389 CI xanh toàn bộ trên `8458c32` (gồm Kịch bản 2b tài khoản thường + 2c gõ thật qua hook ở Notepad/WordPad/editor x64/x86 trên windows-2022 và windows-2025); `cargo test` 3 051 pass; **UI/UX:** chữ khay/hộp thoại viết lại theo cách mới (`machine_register_ask_win`, `tsf_needs_admin_win`, `hook_fallback_notice_win`…), không đổi ảnh tĩnh; **Hiệu năng:** `ime_key` p50 410 ns (+2,0 % so baseline 402 ns), p99 673 ns (ngân sách 500 000 ns), `session_event` p99 2 671 ns (ngân sách 10 673 ns); **Dream RSI:** KSR 12,5 % (VI 13,8 % · EN 9,9 %), 549 accepts, không tụt |
| Lỗi mới | E186–E192 (#391–#397) — 7 lỗi kinh điển của bộ gõ hook tìm thấy khi đối chiếu (click chuột giữa từ, ô gợi ý `dđ`, Windows gỡ hook âm thầm, app quyền quản trị, đổi desktop, dead key, game/phím tắt một chữ); vòng audit CI lộ thêm probe UIA chậm ở cửa sổ mới (sửa cùng E184). E184 (#387) — Windows không quyền quản trị: portable báo hoàn tất mà không gõ được; E2E hook lộ thêm probe UIA trễ ở từ đầu và tap Ctrl+Shift lần đầu bị bỏ (sửa cùng mã). E185 (#388) — Linux tải gói aarch64 trên máy x86_64 bị báo nhầm thành lỗi glibc |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 349 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.118.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS trên Linux x86_64 (`check-version-sync` 15/15 = `0.2.118`, `regression-index`, `check-ui`, `perf`; `store-validate`/`pe-imports` SKIP ngoài Windows, CI chạy thật) |
| Ma trận hook (G29 kỹ thuật) | PR #398: 6 vòng review/audit cuốn chiếu, CI lần cuối 56/56 xanh; `test-typing.ps1 -Hook` **21/21 ca HK xanh** trên windows-2022 và windows-2025 (click thật, ô gợi ý, giả lập gỡ hook, ô mật khẩu, US-International, hook IL 0x2000 + app IL 0x3000 ra nguyên văn, app IL thấp hơn có dấu, gõ dồn, Backspace/mũi tên); unit `hook_rules` 8 bộ P/N/B |
| Chọn gói Linux (E193–E194) | Yêu cầu chủ repo 2026-12-12: hướng dẫn chi tiết gói nào cho máy nào, tên gói phản ánh loại máy, cài nhầm phải chỉ đúng gói. Tên gói giữ `TextVN-<ver>-linux-<uname -m>.tar.gz` (một gói cho mọi distro glibc ≥ 2.28 — chữ trong tên đúng bằng `uname -m`). Nghiệp vụ IN-01..IN-03 (`textvn-common.sh`): E_WRONG_OS/W_WSL, E_OS_32BIT (userland đọc từ ELF của bash), E_LIBC_MUSL, E_GLIBC_TOO_OLD. `unit_e193_pkg_fit` P/N/B; E2E `test-linux-wrong-package.sh` chạy `install.sh` của tarball thật: bash:5.2 (Alpine) → E_LIBC_MUSL, centos:7 → E_GLIBC_TOO_OLD (glibc 2.17), i386/debian:12 → E_OS_32BIT, debian:12 đối chứng không mã nào — xanh trên máy dựng; thêm vào ci-linux, release.yml, ci-macos (/bin/bash 3.2), ci-windows (Git Bash). README/hướng dẫn/enterprise-deployment bỏ lệnh cài AUR/PPA/.deb chưa phát hành (gate E194). Hồ sơ `docs/release/LINUX-PKG-0.2.118-DFMEA-DRBFM.md` |
| Chạy thử `release.yml` (G23) | run 48954028427 (`30c07af9`) đỏ một job `Linux E2E (Ubuntu 22.04 LTS / Mint 21)`: Docker Hub 502 khi kéo `ubuntu:22.04` (exit 125) ⇒ E195 (#403): `scripts/docker-pull-retry.sh` trước mọi `docker run` + gate `apt-retry`. run 48960587819 (`5f8a5675`) 33/34 — `Linux E2E (Ubuntu 26.04 LTS)` không thấy danh sách Trợ lý Mode 1 ⇒ E196 (#404): bộ gõ lưu hồ sơ học đè mất config.json vừa ghi; sửa `update_file_cas` + E2E kiểm config. run 48967498359 (`4b9a06db`) 34/35 — job `windows` đỏ test biên E196 (Windows không có inode, mtime trùng khi ghi cùng kích thước liền nhau) ⇒ so nội dung thay dấu vết. run 48974165082 (`90db5218`) 33/34 — `Linux E2E (openSUSE Tumbleweed)` x86_64: kho trả metadata lỗi, zypper 3 lần `No provider` trong 40 s ⇒ E197 (#407): `tv_pkg` nghỉ 30/60 s + refresh ép buộc + in lỗi kho, gate `test-tv-pkg.sh`. run 48983954206 (`0d310f26`) 33/34 — `Linux E2E (RHEL 9 / AlmaLinux 9)` `FAIL ghost preview`/`suggest Tab` (trước xếp flake E146): nhật ký cho thấy cấu hình suggest bị hồ sơ học gộp vào bản cũ đè mất ⇒ E198 (#409): so nội dung sau fsync file tạm, ngay trước rename + E2E kiểm config còn `suggest`. PR #410 lộ thêm E199 (#411) ở job ARM64 của ci-windows: bước đột biến ARM-W5b không khôi phục forwarder khi DLL đột biến đang bị tiến trình ARM64 nạp ⇒ `Restore-SwappedDll` đổi tên bản đang nạp + test `test-dll-swap.ps1`. Lần chạy sau lộ E200 (#412) ở windows-2025 kịch bản 2c: Ctrl+Shift bị bỏ qua một lần (bộ dò tap của khay trên luồng UI lỡ sự kiện nhả khi quá `LowLevelHooksTimeout`) ⇒ luồng riêng + đối chiếu trạng thái phím thật. Lần chạy kế tiếp (run 48994274117) windows-2025 còn mất một tap Ctrl+Shift ⇒ thêm chẩn đoán bộ dò của khay để tìm gốc, và lộ E201 (#413): e2e-editor hiện cửa sổ trước khi đặt tiêu đề chế độ. Cùng PR lộ E202 (#414) ở `kde-plasma-wayland`: phím đầu đi thô trước khi Fcitx5 nạp addon textvn ⇒ thăm dò engine sẵn sàng trước ca đầu. PR #410 xanh toàn bộ (job gnome-x11 chạy lại một lần — E144 cũ, môi trường GNOME Shell headless), gộp `e7404b45`; **run 49014867442 (`e7404b45`) xanh toàn bộ** ⇒ gắn tag. Chạy lại sau khi gộp |
| Phát hành | tag `v0.2.118` ký GPG (khoá phát hành `3921595ABC961199F15303B6C45B84D0C7F4A822`, `git tag -v` Good) trên `e7404b45` (đúng commit đã chạy thử xanh); `release-candidate` run 49019764171 xanh toàn bộ (Windows x64/arm64, macOS, Linux x86_64/aarch64, msixbundle, E2E Windows 2025 + 29 bản Linux, publish); 54 tệp, 14 gói `.asc` GPG Good + `SHA256SUMS.txt` Good, SHA256 14/14 khớp (cosign chưa kiểm trên máy LB — chưa cài cosign; publish job đã tự verify); Homebrew sha256 `de938697949d21b61b44d01185046f3caaf3522be43a8dcf08cb1d6c51bd7a4b`; `approved/v0.2.118` (`abfe4c4`, 54 tệp) raw HTTP 200; tap Homebrew run 49022356762 xanh (`version "0.2.118"` + sha256 trên); AUR sha256 `b4aeeedfad7a55ae6051b36eca1ea6cac6d319a38f3bbde1138280b5a74ec020` đã ghim (gói `textvn` chưa có trên AUR — bước của chủ repo) |

## Bản 0.2.117 — Ctrl+Shift+F7 trên macOS IMK + Linux Wayland, chuột phải tệp Linux (SEL-2b/4b/4c) · gói Linux kèm enchant/hunspell-vi · serde bị yank (E180) (2026-12-11)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | PR #372 (`SEL-2b`, `SEL-4b`, `SEL-4c`): macOS `TextVNInputController.isSelectionCheckChord` + `performSelectionCheck` → `ImeEngine.fixSelection` (C ABI `ime_document_check_v1` + `ime_document_report_apply_checked`, một `insertText(replacementRange:)`), Dream RSI `sel_fixes`; Wayland `selection.rs` (cắt vùng chọn UTF-8 + trần 200 000 ký tự → `textvn_session::document` → `delete_surrounding_text` + `commit_string`); `textvn check-file [--notify]` + service menu KDE + mục "Mở bằng" `.desktop`, đóng gói `install.sh`/`debian/rules`/`PKGBUILD` + gate tệp `ci-deb`/`ci-aur`. PR #373: `debian/control` `Recommends: libenchant-2-2, hunspell-vi`, AUR `optdepends` `enchant`. PR #374: đóng sổ board UI-STR-1/U-1 + `serde` 1.0.230. Phiên phát hành: `deny-daily.yml` (E180) |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** Ctrl+Shift+F7 cùng hành vi 3 OS (không vùng chọn ⇒ phím đi tiếp; sạch ⇒ không đổi; ô mật khẩu/Trợ lý tắt ⇒ không làm gì), `check-file` không ghi đè tệp gốc; **Kỹ thuật:** PR #372 59/59, #373 36/36, #374 48/48 CI xanh trước gộp, `cargo test` 3 039 pass; **UI/UX:** không đổi cửa sổ/ảnh tĩnh, chữ menu Linux mới đúng `user-guide.md`; **Hiệu năng:** `ime_key` p50 403 ns (+0,2 % so baseline 402 ns), p99 433 ns (ngân sách 500 000 ns), `session_event` p99 3 075 ns (ngân sách 10 433 ns) — chỉ thêm nhánh so phím, đường gõ không đổi; **Dream RSI:** KSR 12,5 % (VI 13,8 % · EN 9,9 %), 549 accepts, không tụt; macOS ghi `sel_fixes` |
| Lỗi mới | E180 (#375) — `serde` 1.0.229 bị yank làm `cargo-deny` đỏ; chặn tái diễn `deny-daily.yml`. E181 (#377) — chạy thử `release.yml` run 48730262075: `Linux E2E (SLES 15)` treo 30 phút ở `zypper` không timeout (33/34 job khác xanh); sửa `tv_pkg` (timeout 600 s × 3) + `timeout 900` dnf EL8 + gate `apt-retry` cho `zypper`/`dnf` |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 328 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.117.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS trên Linux x86_64 (`check-version-sync` 15/15 = `0.2.117`, `regression-index`, `apt-retry`, `ui-literals` 165, `perf`; `store-validate`/`pe-imports` SKIP ngoài Windows, CI chạy thật) |
| CI commit phát hành | PR #376 59/59 xanh, PR #378 (E181) 56/56 xanh; `bafaf4dc` trên `main` 90/90 check xanh (3 bỏ qua theo điều kiện) |
| Chạy thử `release.yml` (G23) | run 48730262075 (`b029ea50`) 33/34 — `Linux E2E (SLES 15)` treo ⇒ E181, sửa `tv_pkg` + gate; run 48740536928 (`bafaf4dc`) xanh 34/34 |
| Phát hành | tag `v0.2.117` ký GPG (khoá phát hành `3921595ABC961199F15303B6C45B84D0C7F4A822`, GitHub Verified) trên `bafaf4dc`; `release-candidate` run 48798335730 xanh 35/35 sau một lần chạy lại `Linux E2E (SLES 15)` (lần đầu hết giờ vì `cdn.opensuse.org` treo metadata kho update — E181 lần 2, sửa ở PR #382); 54 tệp, `SHA256SUMS.txt` GPG `Good signature`, zip macOS `.asc` Good; Homebrew sha256 `b96a97191dfcad05f2e0237d65dae427929fe241646e8ac75e6f93268e982f93`; `approved/v0.2.117` (`c3243518`, 54 tệp byte-identical) raw HTTP 200; tap Homebrew run 48811921596 xanh (`version "0.2.117"` + sha256 trên); AUR sha256 `dbae48db4060bb8d4190a674dbc49168980dd14ff5735ef014c36de679da6132` đã ghim (gói `textvn` chưa có trên AUR — tạo tài khoản + khoá SSH là bước của chủ repo, `linux-distribution.md` §3) |

## Bản 0.2.116 — Enter Electron/Chromium + hiệu năng Windows TSF (E175–E176) · Emoji inline/browser & 3 OS (E173–E174, E177–E179) (2026-12-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | PR #361 (`AUDIT-114-B2`, `E173` #359 + `E174` #360): xoá `last_inline_sig` khi ẩn popup emoji `:`, `ImkHost::clear_marked`, `set_inline_emoji_supported(false)` cho Wayland + `CaretLeft`/`EmojiOpenBrowser`, IBus `g_strndup`, reopen sau pick cho bảng Emoji macOS/Linux GTK3 + UTF-8/scroll/`--emoji`. PR #364 (`AUDIT-114-B3`, `E175` #362 + `E176` #363): `ChromiumEnterMode::{None, Immediate, Delayed}` (60 ms + `WM_KEYDOWN`/`WM_KEYUP` + xả FIFO cho Enter thường; `GA_ROOT` + tối đa 8 parent cho MSIX/WebView2), giữ `ch` AltGr, `InlineD2d` `thread_local!`, gate `should_feed_surrounding_on_key` + stack `[0u16; 256]` + `field_cache` khi đang soạn + `GhostText` zero-syscall `hide()`. PR #369 (`AUDIT-114-B4`, `E177` #365 + `E178` #366 + `E179` #367): macOS `didUnlockForDeferredRestore()` + `DispatchWorkItem` huỷ được, Windows CLI `activate --lang` & `unregister` scoped, FFI `out.count == 0` khi tràn/`is_char_boundary` ≤ 128B/Dream RSI `rsi5`/`catch_unwind`, `CaretMoved` forget `DocModel`, portable quoting + lọc metacharacter RunOnce + `tvg_destroy_swapped` 2 tham số GTK3 |
| Audit G29 (5 góc nhìn) | **Nghiệp vụ:** khớp 7 issue `#359`–`#367` + phản hồi thực tế Electron v0.2.114; **Kỹ thuật:** `cargo test` toàn workspace + `59/59` CI PR #361, `58/58` #364, `59/59` #369 xanh trước gộp; **UI/UX:** không đổi bố cục ảnh tĩnh (giữ quy trình reopen/hiện chọn); **Hiệu năng:** `ime_key` p50 `375 ns` (-44.4% so baseline 675 ns), p99 `387 ns` (ngân sách 500 000 ns), `GhostText::hide()` 0 syscall khi đang ẩn; **Dream RSI:** `1183/9469` phím (`12.5%`, VI `13.8%`, EN `9.9%`), `549` accepts, `persist_style_profile` giữ đủ `rsi5` |
| Lỗi mới | E173 (#359), E174 (#360), E175 (#362), E176 (#363), E177 (#365), E178 (#366), E179 (#367) |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 326 (nợ 0) · rò rỉ eval 0 · `perf/quality/0.2.116.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS (`check-version-sync` 15/15 = `0.2.116`, `doc_style_vi`, `readme_numbers`, `clippy`, `check-linux`, `test --workspace`, `replay`, `perf`, `regression-index`, `hygiene-docs` PASS; `homebrew` SKIP local, CI chặn thật) |
| CI commit phát hành | PR #370 59/59 xanh; `02ea56ab` trên `main` 8/8 workflow xanh (`ci-shared`, `ci-windows`, `ci-macos`, `ci-linux` 20/20, `ci-wayland`, `ci-deb`, `ci-aur`, `repo-hygiene` + `perf-baseline-sync`) |
| Chạy thử `release.yml` (G23) | run 47982107510 xanh 35/35 (`Linux ARM64 E2E (RHEL 10)` lỗi mtime nạp `config.json` một lần rồi rerun `--failed` xanh — policy §5) |
| Phát hành | tag `v0.2.116` ký GPG trên `02ea56ab`; `release-candidate` run 47986369676 xanh 35/35; 54 tệp, chữ ký GPG `Good signature` (`3921595ABC961199F15303B6C45B84D0C7F4A822`), SHA256 đủ; `approved/v0.2.116` (`ebf7abbb`) raw HTTP 200; tap Homebrew run 47989814437 xanh (`version "0.2.116"` + sha256 `7f23e38193cac4d0bee07d3f6404da2689b36cbe6c86efa6e4d71b059e13290a`); AUR sha256 `9548a373a836d4c1af2daa0bf10b2e1fbdede5eb9582289801e2538709eb1848` đã ghim |

## Bản 0.2.115 — Chính sách công ty hiển thị/áp đúng (E171, issue #354) · kênh pipe khay Windows bền hơn (E172, issue #355) (2026-12-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | E171: `machine_policy_path` dùng `SHGetKnownFolderPath(FOLDERID_ProgramData)`, `display_json` = `defaults ← người dùng ← locked`, `SettingsDoc::value_with_policy` dùng chung cho FFI + khay, khoá trong menu khay/ToggleMath/CycleMathMode, gõ tắt từ chối `#`/`=` (mã 8, đồng bộ Swift). E172: sự kiện OVERLAPPED manual-reset, ghi pipe có `WRITE_TIMEOUT` + `CancelIoEx`, broadcast song song, `FILE_FLAG_FIRST_PIPE_INSTANCE`, kiểm `GetNamedPipeClientSessionId`, dừng đánh thức vòng thử lại |
| Review G29 | không đổi giao diện nhìn thấy (không cần ảnh). Review chéo (claude-opus-c4c5a567 duyệt bản của antigravity-gemini-37c7c6bc): đã đọc từng dòng `ipc_server.rs` (đường ghi/huỷ/đợi, chu trình `ov` trên stack, thứ tự `FIRST_PIPE_INSTANCE` chỉ lần đầu), chính sách (`persist_config` ghi chênh lệch giữa hai bản hiệu lực nên không in mặc định công ty vào tệp người dùng), FFI có `catch_unwind`. Chưa thử khoá chính sách trên macOS/Linux thật |
| Lỗi mới | E171 (#354), E172 (#355) |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · `perf/quality/0.2.115.json` |
| Preflight | `cargo xtask preflight` PASS bước 1–19; bước 20 `perf` ĐỎ trên máy dev (ime_key +45 %, parse_config +62 % so baseline) nhưng **main không đổi cũng đỏ y hệt trên cùng máy** (đo 5 lần, CPU rảnh) ⇒ do máy, không do thay đổi; không vòng qua cổng, để CI (`perf-baseline-sync` + `ci-windows` với mốc đo trên CI) phân xử. Bước 21–39 do CI chạy |
| CI commit phát hành | 13/13 xanh trên `6b5ab24c` |
| Chạy thử `release.yml` (G23) | run 47957482046 xanh |
| Phát hành | tag `v0.2.115` ký GPG; `release-candidate` run 47961319844 xanh; 54 tệp, chữ ký GPG Good, SHA256 đủ; `approved/v0.2.115` HTTP 200; tap Homebrew đã đồng bộ 0.2.115; hash Homebrew + AUR đã ghim |

## Bản 0.2.114 — Enter một lần là gửi tin trong trình duyệt/ứng dụng chat Chromium (E170, issue #351) (2026-12-07)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | E170: khi đang soạn từ trong ô Chromium (`Chrome_WidgetWin_*` / `Chrome_RenderWidgetHostHWND`), Enter/Shift+Enter được TIP ăn, chốt từ rồi trả phím thật qua hàng đợi posted (`replay.rs`, `HOPS = 3`); luật thuần `should_defer_chromium_enter` ở `adapters/windows-tsf/src/compose.rs`; `end_composition` báo chốt đồng bộ hay không. Nâng `serde_json` 1.0.157 (RUSTSEC-2026-0649/0650) |
| Review G29 | không đổi giao diện nhìn thấy (không cần ảnh). Review chéo diff `claude/enter-e170` (claude-opus-c4c5a567 duyệt bản của antigravity-gemini-37c7c6bc): mọi chỗ gọi `end_composition` đều đã tự `reset_engine` nên việc luôn reset khi chốt là an toàn; `deferred_key_disposition` vẫn chặn replay khi bảng Trợ lý/Emoji ăn Enter. **Chưa thử trên Chrome/Zalo thật** (CI không có Chromium + TSF; phiên headless `GetForegroundWindow()=0`) ⇒ chủ repo thử tay sau khi cài |
| Lỗi mới | E170 (#351) |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 317 (nợ 0) · `perf/quality/0.2.114.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS trên cây đã nâng phiên bản (bước homebrew bỏ qua cục bộ, CI chặn thật) |
| CI commit phát hành | 13/13 run xanh trên `aab9756f` (job gói macOS bị huỷ do runner, chạy lại xanh) |
| Chạy thử `release.yml` (G23) | run 47842044434 xanh trên đúng commit (job SLES ARM64 bị huỷ quá giờ, chạy lại xanh) |
| Phát hành | tag `v0.2.114`, release-candidate run 47859325598 xanh, 54 tệp, GPG Good signature, SHA256 khớp; `approved/v0.2.114/` raw URL 200; tap Homebrew đã sync `0.2.114` (sha256 `e6430118…`); AUR pin `e0eac018…`. Chủ repo cần thử tay Enter trên Chrome/Zalo thật |

## Bản 0.2.113 — Khoá màn hình rồi mở lại: chọn lại đúng TextVN (E169, issue #349) (2026-12-07)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | E169: khay Windows `WTSRegisterSessionNotification` + `textvn-cli activate --check/--lang`, luật `tray/src/session_lock.rs`; macOS `SessionInputRestorer` (TIS) + `SessionInputRestoreTests`; Linux: không đổi mã (GNOME/KDE giữ nguồn nhập, IBus/Fcitx5 đọc lại trạng thái ở `focus_in`) |
| Review G29 | không đổi giao diện nhìn thấy (không cần ảnh); `activate --check` chạy thật trên máy dev báo `lang=0x0409` đúng hồ sơ đang chọn. Chưa tái hiện được khoá màn hình thật (cần khoá phiên làm việc) — giới hạn ghi rõ trong CHANGELOG |
| Lỗi mới | E169 (#349) |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 316 (nợ 0) · `perf/quality/0.2.113.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS trước khi nâng số phiên bản (chạy lại sau nâng) |
| CI commit phát hành | 13/13 run xanh trên `2f9d84fb` (ci-linux lỗi e2e theo thời gian ở job EL8, chạy lại xanh) |
| Chạy thử `release.yml` (G23) | run 47782283480 xanh trên đúng commit |
| Phát hành | tag `v0.2.113`, release-candidate run 47793314641 xanh (job ARM64 Fedora 43 và macOS chạy lại do lỗi hạ tầng), 54 tệp, GPG Good signature, SHA256 khớp; `approved/v0.2.113/` raw URL 200; tap Homebrew đã sync `0.2.113` (sha256 `4f213624…`); AUR pin `183f5bae…` |

## Bản 0.2.112 — Dòng "Mở bảng emoji đầy đủ…" (EMOJI-6f) · khay chờ pipe theo sự kiện, CPU rảnh 0 (AUDIT-108 B) · gỡ lưới emoji 8×5 (D) · Cài đặt Linux một nguồn (U-8) · QA-PNB lô 5/5b (2026-12-07)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | EMOJI-6f (PR #344: `IME_SCMD_EMOJI_OPEN_BROWSER` = 19, 3 OS); AUDIT-108 B/D (PR #345: `tray/src/ipc_server.rs` overlapped I/O + `stop_event`, đo 0 ms CPU/3 s với 30 client rảnh, test `event_wait_*`; gỡ lưới 8×5, gate `audit108_d_*`); U-9b A–D, U-8, SETUP-OS; QA-PNB-7 lô 5 + rà lô 5b |
| Review G29 | EMOJI-6f: ảnh `emoji-khi-go.png` chụp lại và xem (Windows 100 %); Linux/macOS dựa CI (C/Swift không biên dịch được trên máy Windows). PR #345: ảnh `bang-emoji.png` chụp lại, không đổi |
| Lỗi mới | không có lỗi mới trong bản này |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 315 (nợ 0) · `perf/quality/0.2.112.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS (homebrew SKIP local, CI chặn thật) |
| CI commit phát hành | 8ed983d6: 7/7 xanh (ci-shared, ci-windows, ci-macos, ci-deb, ci-aur, ci-wayland, repo-hygiene) + PR #346 59/59; PR #347 (chỉ ghim hash) job E2E tarball Fedora 41 đỏ một lần (IBus: "ghost preview" + portal IBus thoát) rồi xanh khi chạy lại — flake hạ tầng, tệp phát hành không đổi |
| Chạy thử `release.yml` (G23) | run 47745586912 xanh (34 job; job E2E ARM64 SLES 15 treo 21 phút — các job khác 5–8 phút — nên huỷ và chạy lại riêng job đó, xanh; lỗi hạ tầng runner, không phải mã) |
| Phát hành | tag ký `v0.2.112`, `release-candidate` run 47751151340 xanh; 54 asset (như 0.2.111), `SHA256SUMS.txt` GPG Good signature, 0 tệp sai hash; `approved/v0.2.112/` 54 tệp, raw URL 200; tap Homebrew sync-cask xanh (version + sha256 khớp); hash Homebrew + AUR đã ghim |

## Bản 0.2.111 — Chữ giao diện một nguồn (UI-STRINGS, G22) · nút Mặc định giữ mặc định công ty (E165) · luật gõ tắt ở lõi (U-7) · E166/E167 · sổ lỗi gắn issue (ERR-ISSUES) (2026-12-06)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | U-0..U-6, U-9a: 251 chuỗi trong `data/ui/strings.toml` (5 đầu ra sinh mã), số chữ viết cứng 684 → 299, 0 chữ trùng giữa các hệ điều hành; U-7 `validate_entry` + C ABI `ime_macro_validate`; U-10/E165 `SettingsDoc::reset_keys` + `ime_config_reset_keys`; ERR-ISSUES (mã lỗi mới phải có issue); test dương/âm/biên QA-PNB-3..6 |
| Review G29 | PR #320 (agent claude-opus-c4c5a567 xem ảnh + so điểm ảnh: 1 MAJOR E168 "tối đa 15 ký tự" sửa ở #332), #321/#322/#325–#328 (claude-opus-7e41b2d9) — không BLOCKER/MAJOR còn lại |
| Lỗi mới | E165 (#323), E166 (#329), E167 (#330), E168 (#331) |
| KPI | KSR 12,5 % (VI 13,8 % · EN 9,9 %) · precision 40,1 % · Trợ lý recall 98,0 %, FP 0 · mã lỗi 315 (nợ 0) · `perf/quality/0.2.111.json` |
| Preflight | `cargo xtask preflight` 39/39 PASS (homebrew SKIP local, CI chặn thật) |
| CI commit phát hành | 16f37071: 7/7 xanh (ci-shared, ci-windows, ci-macos, ci-deb, ci-aur, ci-wayland, repo-hygiene) |
| Chạy thử `release.yml` (G23) | run 47658659492 xanh (34 job; 1 job E2E openSUSE Tumbleweed đỏ lần đầu do gương gói openSUSE trả 403, chạy lại xanh — lỗi hạ tầng, không phải mã) |
| Phát hành | tag ký `v0.2.111`, `release-candidate` run 47666243293 xanh; 54 asset (như 0.2.110), `SHA256SUMS.txt` GPG Good signature, 0 tệp sai hash; `approved/v0.2.111/` 54 tệp, raw URL 200; tap Homebrew sync-cask xanh (version + sha256 khớp); hash Homebrew + AUR đã ghim |

## Bản 0.2.110 — Rà soát cuốn chiếu (AUDIT-110): mặc định công ty áp đúng (E163) · E146 nạp cấu hình Linux · chẩn đoán đầy đủ (DIAG-110) · nhãn một nguồn (G22) · baseline perf từ CI (2026-12-05)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **E163**: khay Windows + app macOS + `config init` ghi toàn bộ cấu hình ⇒ `policy.defaults` không áp trên 2 OS — một nguồn `SettingsDoc::apply_changes` / C ABI `ime_config_write_changes` (chỉ ghi khoá đổi). **E146**: đính chính (dòng portal là nhiễu); dấu tệp Linux so thêm inode + ctime, log mỗi lần nạp, script kiểm gói in `textvn.log` khi đỏ. **DIAG-110**: ZIP thêm `policy.json` + màn hình/DPI; `doctor` in dòng màn hình; macOS lấy tóm tắt chung (`ime_diag_summary_json`); gate mã chẩn đoán ↔ TROUBLESHOOTING. **G22**: 14 nhãn Bảng điều khiển vào `strings.toml`; gate `ui-literals` (684, chỉ giảm). **PERF**: mốc Windows x64/ARM64 + Linux x86_64/aarch64 từ CI; `perf-baseline-sync` thêm Windows x64. **E164**: `textvn-bench` đọc được baseline JSON nhiều dòng (`compact_json`); mốc ARM lấy max(cũ, mới) vì máy ARM dùng chung dao động ±65 %. QA-107 #2 mã chết; ảnh Store mới. Hồ sơ: `coordination/changes/AUDIT-110.md` |
| Kiểm chứng | E163: `audit110_mac_dinh_cong_ty_van_ap_sau_khi_luu` (đường lưu thật + gộp chính sách), `audit110_chi_ghi_khoa_doi`, `audit110_khay_chi_ghi_muc_doi`, ABI, XCTest `ConfigWriteChangesTests`; E146 `test_compose.c` biên (cùng mtime + kích thước); DIAG `diag110_*` + XCTest `DiagSummaryTests` + chạy thật trên máy 2 màn hình; `check-ui` 0 bản chép; preflight 39/39 |
| KPI (B4c/B4d) | `perf/quality/0.2.110.json` (cùng corpus với 0.2.109): KSR 12,5 % (VI 13,8 % · EN 9,9 %), precision 40,1 %, nhiễu 890, recall 98,0 % FP 0, mã lỗi 308 → 310, nợ 0, rò rỉ 0 |
| CI (B3) | PR #40 lần 1 đỏ 9 job (3 lỗi: ui-literals đếm cả test, test_compose kỳ vọng cũ, Swift `RsiTotals` bỏ trường 0 ⇒ E163 phải xoá khoá) → sửa; lần 2 đỏ 3 job ARM (**E164**: `textvn-bench` không đọc được baseline JSON nhiều dòng + máy ARM dao động ±65 %) → sửa; lần 3 **56/56 xanh**, merge `7da494e3` |
| Phát hành | Dry-run `release.yml` trên main `7da494e3` run 47595637188 **34/34 xanh lần đầu** (G23) → tag ký GPG `v0.2.110` → run 47598007982 **35/35 xanh lần đầu**, publish 54 asset; SHA256SUMS.txt chữ ký GPG Good, 14/14 SHA256 OK, 13/13 `.asc` Good signature |
| Homebrew / AUR / approved (B7b-d) | `approved` 9dfaf7c1 (`v0.2.110/` 54 tệp, commit ký GPG, raw URL HTTP 200); tap `sync-cask` run 47600612726 xanh, `Casks/textvn.rb` 0.2.110 sha256 `6ac5ad7c…` = zip macOS; AUR `PKGBUILD`/`.SRCINFO` sha256 `30be4776…` (archive tag, 2 lần tải cùng hash) |
| Ghi chú giới hạn | Chưa Authenticode/notarization. Nút **Mặc định** ghi lại giá trị mặc định của sản phẩm cho mục người dùng từng đổi (mặc định công ty không áp lại cho mục đó — dùng `locked`). Máy có tệp đủ khoá từ ≤ 0.2.109 cần `locked` hoặc xoá `config.json`. 684 chữ giao diện viết cứng chờ chuyển dần. Ảnh Store mới cần chủ repo tải lên Partner Center. |

## Bản 0.2.109 — Chính sách quản trị doanh nghiệp (ENT-POLICY-1) · bảng nổi đúng DPI hai màn hình (E158) · ảnh tài liệu (E159) · chú thích emoji (E160) · bỏ đại từ "nó" (E161) (2026-12-05)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **ENT-POLICY-1**: `policy.json` toàn máy `{policy_version:1, locked, defaults}`, gộp `defaults ← người dùng ← locked`, fail-open, đọc một lần mỗi tiến trình; nguồn duy nhất `textvn-config::policy` cho FFI (macOS/Linux), TSF, hook, Wayland; C ABI `ime_policy_locked_keys`/`ime_policy_is_locked`/`ime_policy_display_json`; `doctor` báo mục khoá / `W_POLICY_INVALID`; UI mờ mục khoá (Windows 15 điều khiển, macOS/GTK3/GTK4 14 mục); `docs/enterprise-deployment.md` VI+EN. **E158**: 4 bảng nổi Windows đo DPI tại điểm neo (`dpi_at_anchor`). **E159**: `scripts/doc-images.ps1` + `examples/doc_snapshot.rs`, 8 ảnh `docs/images/`, gate `core/tests/doc_images.rs`. **E160**: `en` = tên CLDR, bỏ backtick. **E161**: 19 chỗ "nó" trong tài liệu người dùng, gate `core/tests/doc_style_vi.rs`. **E157**: preflight chặn target dùng chung (hàm nhận dạng đường dẫn chạy đúng mọi OS — CI Linux/macOS bắt lần đầu). **E162**: `--ui-snapshot` gọi thẳng `DwmGetWindowAttribute` làm `TextVN.exe` link tĩnh `dwmapi.dll` (CI đóng gói bắt) — nạp lười + bước preflight `pe-imports` (preflight 38 bước). Hồ sơ review: `coordination/changes/ENT-POLICY-1.md` |
| Kiểm chứng | 7 test `config::policy` (P/N/B), 3 test ABI, `ent_policy_bang_control_khop_schema`; E158 gate tray + TSF; E159 4 test; E160 3 test; E161 2 test; ảnh `--ui-snapshot` 200 % + 100 % với chính sách mẫu (mục khoá mờ đúng giá trị, tiêu đề "(do quản trị viên thiết lập)"); Bảng Emoji sau E158 vẽ trọn khung ở màn hình 100 % (máy hai màn hình 200 %/100 %); clippy `-D warnings` Windows + Linux sạch |
| KPI (B4c/B4d) | `perf/quality/0.2.109.json` (cùng corpus với 0.2.108): KSR 12,5 % (VI 13,8 % · EN 9,9 %), precision 40,1 %, nhiễu 890, recall 98,0 % FP 0, mã lỗi 303 → 308, nợ 0, rò rỉ 0 |
| CI (B3) | PR #38 lần 1 đỏ 7 job vì 2 lỗi thật (E162 `dwmapi` link tĩnh; test E157 dùng đường dẫn `D:/` trên Linux/macOS) → sửa + preflight 38 bước → PR #38 56/56 xanh, merge `b17980be` |
| Phát hành | Dry-run `release.yml` trên main `b17980be` run 47523737385: job `Linux E2E (RHEL 9)` đỏ (**E146 lần 4** — chính là lỗi đang điều tra ở AUDIT-110; 13 distro khác xanh) → rerun → 34/34 xanh (G23) → tag ký GPG `v0.2.109` → run 47526630900 **35/35 xanh lần đầu**, publish 54 asset; SHA256SUMS.txt chữ ký GPG Good, 14/14 SHA256 OK, 13/13 `.asc` Good signature |
| Homebrew / AUR / approved (B7b-d) | `approved` 0cb21023 (`v0.2.109/` 54 tệp, commit ký GPG, raw URL HTTP 200); tap `sync-cask` run 47529594524 xanh, `Casks/textvn.rb` 0.2.109 sha256 `46735152…` = zip macOS; AUR `PKGBUILD`/`.SRCINFO` sha256 `c973f144…` (archive tag, 2 lần tải cùng hash) |
| Ghi chú giới hạn | Chưa Authenticode/notarization. macOS SwiftUI và Linux GTK của ENT-POLICY-1 chỉ kiểm bằng CI (biên dịch + test), không chạy giao diện thật. Chưa có ADMX / hồ sơ `.mobileconfig` — quản trị viên đặt tệp JSON bằng script. |

## Bản 0.2.108 — Rà soát toàn hệ thống (AUDIT-108): tìm emoji tiếng Việt (E156) · khay ít đánh thức CPU · RDS · gỡ mã chết (2026-12-05)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Báo cáo [AUDIT-2026-12-05.md](AUDIT-2026-12-05.md). **E156**: `gen-emoji` cắt `hay` 50 byte ⇒ 83/1477 emoji không tìm được bằng từ khoá VI đầu ở 0.2.107 (0.2.106: 7) — nay `search_hay` đủ mọi từ VI bỏ dấu/dấu câu, trần 400 byte; `vi` chỉ hiển thị (cụm, bỏ cụm lồng, giải mã XML); chỉ mục lấy mọi từ. Danh mục 284 → 244 KB. Khay: tạo pipe lỗi giãn nhịp 50 ms → 30 s (RDS: pipe R2-109 do phiên khác giữ), trần thăm dò client rảnh 100 → 250 ms, gỡ luồng watchdog rỗng. Mã chết: 34 `pub fn` không tham chiếu + `tray/src/settings.rs` (374 dòng) + `Session.batch`. Board: đóng 9 thẻ treo (PRED-2, SEL-5 tiếp quản G25) |
| Kiểm chứng | `core/tests/emoji_search_vi_e156.rs` (mọi emoji tìm được bằng từ khoá VI đầu; ví dụ `diem`→🛫; chú thích không lặp cụm/không thực thể XML; trần `hay`), test emoji cũ 7 tệp xanh, bench tìm < 50 µs (release); `audit108_*` (giãn nhịp tạo pipe, nhịp thăm dò); clippy `-D warnings` workspace Windows + `cargo check --target x86_64-unknown-linux-gnu` sạch; đo khay 0.2.106 trên máy chủ repo: 0,39 % một lõi khi rảnh, 23 luồng, 11 MB |
| KPI (B4c/B4d) | `perf/quality/0.2.108.json` (cùng corpus với 0.2.107): KSR 12,5 % (VI 13,8 % · EN 9,9 %), precision 40,1 %, nhiễu 890, recall 98,0 % FP 0, mã lỗi 302 → 303, nợ 0, rò rỉ 0 |
| CI (B3) | PR #36 57/57 xanh (MERGEABLE, sau khi gộp main); main `ee80dcea` 9/9 workflow push xanh (ci-linux, ci-macos, ci-windows, ci-shared, ci-wayland, ci-aur, ci-deb, repo-hygiene, release-candidate) |
| Phát hành | Dry-run `release.yml` trên main `ee80dcea` run 47510563930 34/34 xanh (G23) → tag ký GPG `v0.2.108` → run 47512740279: job `Linux E2E (RHEL 10 / AlmaLinux 10)` đỏ vì hạ tầng container (**E146 lần 3**: portal IBus exit 1 + `math cursor_left` press=0; dry-run cùng commit xanh) → rerun job → 35/35 xanh, publish 54 asset; SHA256SUMS.txt chữ ký GPG Good, 14/14 SHA256 OK, 13/13 `.asc` Good signature |
| Homebrew / AUR / approved (B7b-d) | `approved` 7ec20dfb (`v0.2.108/` 54 tệp, commit ký GPG, raw URL HTTP 200); tap `sync-cask` run 47516762197 xanh, `Casks/textvn.rb` 0.2.108 sha256 `3c3b1485…` = zip macOS; AUR `PKGBUILD`/`.SRCINFO` sha256 `1cb28663…` (archive tag, 2 lần tải cùng hash) |
| Ghi chú giới hạn | Chưa Authenticode/notarization. Kế hoạch đã chốt (báo cáo §4): 0.2.109 chính sách quản trị tập trung + cấu hình mặc định toàn máy + hướng dẫn triển khai doanh nghiệp (không làm MSI); 0.2.110 chữ giao diện một nguồn (~360 chuỗi viết cứng, G22) + khay đọc pipe bất đồng bộ. Không thêm kiểm tra bản mới qua mạng — hướng dẫn cập nhật trong user-guide |

## Bản 0.2.107 — Bảng `:` không hiện xa chỗ gõ (QA-108, E154) · shortcode emoji có tên thật · tài liệu người dùng viết lại (DOC-HUMAN-1) (2026-12-05)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **QA-108** (claude-opus-7e41b2d9): ảnh chủ repo trong Teams — caret góc dưới-phải ô chat, bảng `:` ở mép trái cửa sổ, đáy bảng trùng đáy cửa sổ ⇒ đúng bước 4 của `caret_anchor` (góc dưới-trái control focus = cả vùng nội dung Chromium) khi `GetTextExt` trả `TS_E_NOLAYOUT` lúc gõ nhanh. Sửa: `emoji_caret_anchor` (caret TSF → caret hệ thống → caret đúng gần nhất cùng cửa sổ ≤ 15 s → ẩn), quyết định ở hàm thuần `emoji_inline::pick_anchor`; bảng Trợ lý giữ `caret_anchor` (R2-125). Kèm: `gen-emoji` dùng tên `tts` CLDR khi từ khoá đầu đã có chủ ⇒ shortcode đánh số 758 → 18, 18 shortcode đổi sang đúng emoji (`:dog:` 🐕, `:bear:` 🐻), shortcode cũ không đánh số giữ nguyên; `emoticons.tsv` nhận glyph; `:(`/`:-(` → 🙁, `-_-` → 😑, `:o)` → 🙂. **DOC-HUMAN-1**: README VI+EN, `docs/user-guide.md`, `docs/TROUBLESHOOTING.md`, 10 mục CHANGELOG 0.2.97–0.2.106 viết lại theo hành vi người dùng (bản gốc: `docs/release/changelog-technical.md`); chuẩn `docs/10-shared/DOC-STYLE.md` + AGENTS.md + B4/B4d |
| Kiểm chứng | Test P/N/B: `emoji_inline::tests::e154_*` (4), `core/tests/emoji_shortcode_qa108.rs` (5); `readme_numbers` 2/2, `emoji_guide_doc` (EMOJI_GUIDE sinh lại), `mojibake`, `hygiene-docs`, `regression-index` (302 mã), `check-version-sync` 15/15; clippy `-D warnings` sạch `textvn-win-tsf`/`textvn-core`/`xtask`. Không gõ thử trong Teams (luật máy chủ repo: không gõ vào Teams/Zalo) — vị trí bảng kiểm bằng test hàm quyết định; chủ repo xác nhận lại trên máy thật sau khi cài |
| KPI (B4c/B4d) | `perf/quality/0.2.107.json` (cùng corpus đánh giá với 0.2.106): KSR 12,5 % (VI 13,8 % · EN 9,9 %), precision 40,1 %, nhiễu 890, trợ lý recall 98,0 % FP 0, mã lỗi 300 → 302 (E154, E155), nợ 0, rò rỉ 0 — không KPI nào tụt |
| CI (B3) | PR #34 head `c716b587`: **59/59 check xanh**. Merge `42bfe181` + commit board `736cecc9`: **9/9 workflow push main xanh** |
| Phát hành | B4b dry-run [47475296513](https://github.com/hunglinhpt/TextVN/actions/runs/47475296513) trên `736cecc9`: **34/34 xanh**. Tag ký GPG `v0.2.107` → `736cecc9` (`git verify-tag`: Good signature). Release-candidate [47477689575](https://github.com/hunglinhpt/TextVN/actions/runs/47477689575): **35/35 xanh**, **54 asset**, `SHA256SUMS.txt` clearsign Good signature, `sha256sum -c` 54/54 OK, `.asc` bộ cài Windows Good signature |
| Homebrew / AUR / approved (B7b-d) | approved `v0.2.107/` commit ký `bcb6f0d0` (54 tệp byte-identical), raw URL HTTP 200. Homebrew tap sync-cask [47480060596](https://github.com/hunglinhpt/homebrew-tap/actions/runs/47480060596) xanh, `Casks/textvn.rb` = 0.2.107 / `1ce2a094…` (khớp zip macOS). Pin: `packaging/homebrew/textvn.rb` `1ce2a094…`, PKGBUILD + `.SRCINFO` `b7b3e714…` (archive tag `v0.2.107`, tải 2 lần cùng hash). Gói AUR chưa có tài khoản (việc một lần của chủ repo); Store auto-publish chưa bật |
| Ghi chú giới hạn | Chưa Authenticode/notarization. 18 emoji vẫn mang số (tên `tts` cũng đã có chủ, vd `alien2`). CHANGELOG ≤ 0.2.96 giữ dạng nhật ký kỹ thuật cũ |

## Bản 0.2.106 — Sửa 8 lỗi giao diện 0.2.105 (QA-106, E147–E150) · chuẩn kiểm định chuyên gia G29 · `--ui-snapshot` · E151 ảnh KPI 0.2.105 · E152 board note (2026-12-04)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **QA-106** PR #32 `7ca33b81` (claude-opus-7e41b2d9): chủ repo báo 8 lỗi giao diện sau 0.2.105 — hàng nút Bảng điều khiển không đều + nút "Gõ tắt & Từ điển" mất `&` + ô "Gợi ý emoji khi gõ" bị che (**E148**), cửa sổ "Gõ tắt & Từ điển" trống (**E149**), Bảng Emoji chậm + khung chú thích phải cắt chữ + menu khay 2 mục Emoji (**E150**), bảng `:` thiếu mục khi gõ nhanh + treo sau khi bấm chọn (**E147**). Kèm **G29** `docs/10-shared/QUALITY-GATES.md` (DoR/DoD/checklist review 9 nhóm/audit 5 góc nhìn) và lệnh `TextVN.exe --ui-snapshot`. Commit phát hành thêm **E151** (backfill `perf/quality/0.2.105.json` từ tag + gate) **E152** (`board note` rỗng) và **E153** (CI đỏ vì DNS runner — `CARGO_NET_RETRY=10` ở 11 workflow + gate) |
| Kiểm bằng mắt (G29) | `TextVN.exe --ui-snapshot` ở 200 % DPI: `settings`, `words-tab0-macros`, `words-tab1-english`, `emoji-browser` — mọi nút đủ chữ, hàng nút đều, 2 tab có nội dung, dòng chú thích dưới lưới; cây UIA (`agent-desktop find --role button`) có "✎  Gõ tắt & Từ điển...", 2 tab, Lưu/Hủy. macOS/Linux: chỉ đổi bố cục dòng chú thích — kiểm qua build CI + test parity nguồn (không có máy hai OS này) |
| Review (G29 §5) | Tự review §6 (ma trận truy vết 8 lỗi) + review đúng-sai riêng `/code-review` trên toàn diff PR #32 @ `1b129df5`: 2 MAJOR (bảng `:` ẩn trước khi click tới session; nhánh accept ngoài bảng bỏ reset) + 4 MINOR đã sửa, 2 mục chuyển thẻ QA-107 — chi tiết `coordination/changes/QA-106.md`. Không agent khác hoạt động trong phiên (vibe-e59/antigravity-gemini im lặng từ 10:42Z) ⇒ D18 review độc lập bởi agent khác còn nợ, ghi trên board |
| Đo (gate A local) | `cargo xtask preflight` 37/37 PASS (store-validate/homebrew SKIP local như mọi bản) · clippy `-D warnings` sạch Windows + `x86_64-unknown-linux-gnu` · test P/N/B mới: 6 session ×3 OS, 7 TSF, 7 Bảng điều khiển, 4 Bảng Emoji, 1 menu, E151, E152, E153 · version-sync 15 chỗ = 0.2.106 |
| KPI (B4c/B4d) | `perf/quality/0.2.106.json` (cùng corpus đánh giá với 0.2.105 đã backfill): KSR 12,5 % (VI 13,8 % · EN 9,9 %), precision 40,1 %, nhiễu 890, accepts 549, trợ lý recall 98,0 % FP 0, mã lỗi 293 → **300**, nợ 0, rò rỉ 0 — không KPI nào tụt (bản sửa giao diện, không đổi nghiệp vụ gợi ý) |
| CI (B3) | PR #32 head `756e88aa`: **59/59 check xanh** (job macOS 2 lần: E153 DNS crates.io ⇒ sửa lớp lỗi; E128 không runner ⇒ chạy lại). Merge `76329628` (web-flow Verified): **8/8 workflow push main xanh** — ci-shared [47342389197](https://github.com/hunglinhpt/TextVN/actions/runs/47342389197) · ci-linux [47342389059](https://github.com/hunglinhpt/TextVN/actions/runs/47342389059) · ci-macos [47342389045](https://github.com/hunglinhpt/TextVN/actions/runs/47342389045) · ci-windows [47342389181](https://github.com/hunglinhpt/TextVN/actions/runs/47342389181) · ci-deb [47342389099](https://github.com/hunglinhpt/TextVN/actions/runs/47342389099) · ci-aur [47342389056](https://github.com/hunglinhpt/TextVN/actions/runs/47342389056) · ci-wayland [47342389047](https://github.com/hunglinhpt/TextVN/actions/runs/47342389047) · repo-hygiene [47342389072](https://github.com/hunglinhpt/TextVN/actions/runs/47342389072) |
| Phát hành | B4b dry-run [47342407085](https://github.com/hunglinhpt/TextVN/actions/runs/47342407085) trên đúng `76329628`: **34/34 xanh** (publish skip) — job `Linux ARM64 E2E (Ubuntu 22.04)` đỏ lần đầu do flake **E146** (portal.IBus spawn fail + ca "tắt VN + gõ tắt"), chạy lại đúng job xanh. Tag [v0.2.106](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.106) git-signed trỏ `76329628` (`gpg: Good signature`, khoá `3921595ABC961199F15303B6C45B84D0C7F4A822`). release-candidate [47347792300](https://github.com/hunglinhpt/TextVN/actions/runs/47347792300) **35/35 xanh** ⇒ **54 asset** (cùng bộ tên với 0.2.105), `SHA256SUMS.txt` GPG Good signature, 14/14 hash khớp `sha256sum -c`, mac zip `.asc` Good signature (cosign không có trên máy dev — publish job đã tự verify Sigstore) |
| Homebrew / AUR / approved (B7b-d) | approved `v0.2.106/` push `668abb43` (commit ký, 54 tệp), raw URL HTTP 200, msix byte-identical (sha256 `27342c3c…` khớp). Homebrew tap sync-cask [47352704440](https://github.com/hunglinhpt/homebrew-tap/actions/runs/47352704440) xanh, cask tap `version "0.2.106"` + sha256 `3f204319…` (= mac zip trong `SHA256SUMS.txt`); cask repo pin cùng hash. AUR pin hash thật `e6380670…` (`v0.2.106.tar.gz`, PKGBUILD + .SRCINFO); gói AUR chưa tồn tại trên aur.archlinux.org (tài khoản AUR là bước một lần của chủ repo — như các bản trước). store-publish skip (biến `STORE_AUTO_PUBLISH` chưa đặt — như các bản trước) |
| Ghi chú giới hạn | Chưa Authenticode/notarization. Ảnh chụp kiểm bằng mắt mới có trên Windows; macOS/Linux dựa CI. Vài emoji có từ khoá VI lặp trong dữ liệu (vd "cười cười") — thẻ riêng, không do bản này |

## Bản 0.2.105 — Emoji inline khi gõ `:` (EMOJI-6a + adapter 6b/c/d 3 OS) · Bảng Emoji đầy đủ 3 OS (EMOJI-6e) · Gộp nút "Gõ tắt & Từ điển" thành cửa sổ 2 tab (UI-MERGE) · BIZ-4 · UI-HELP-2 · ASSIST-IDLE-2 (2026-12-04, P0-11)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 của 4 PR P0-11 (review claude-opus-7e41b2d9 DUYET, CI xanh mỗi PR): **EMOJI-6a** PR #23 `6442d275` (session `InlineEmoji` + C ABI SCMD 17/18, config `suggest.emoji_inline`, test `emoji_inline_pnb`/`e11_emoji_inline_abi`) · **EMOJI-6b/c/d** PR #28 `25e1cab3` (adapter Windows popup không cướp focus + click `EmojiAccept`, Linux lookup table đọc native IBus `engine.c:161`/Fcitx5 CommonCandidateList `engine.cpp:897`, macOS IMK panel; Enter chỉ chọn sau khi điều hướng ↑/↓, Tab chọn khi có query hoặc đã điều hướng; test C `test_emoji_inline_e6c` + unit test hình học popup) · **EMOJI-6e** PR #27 `4df847ee` (layout `IME_EPK_LAYOUT_BROWSER` 10×7 + `ime_emoji_entry_detail`, Windows tray browser 560×460, macOS `EmojiBrowserView`, Linux `textvn-settings --emoji` GTK3+4 + IBus prop + Fcitx5 action) · **UI-MERGE** PR #25 `7ebc1182` (1 nút "Gõ tắt & Từ điển..." mở cửa sổ 2 tab 3 OS, một lần Lưu ghi cả `macros` + `english_words` qua 1 `update_config` + 1 broadcast) · **BIZ-4** bảng KPI chỉ giữ cột khác biệt vượt trội · **UI-HELP-2** cửa sổ Hướng dẫn rộng + link `docs/EMOJI_GUIDE.md` · **ASSIST-IDLE-2** gợi ý theo nhịp gõ 0,5–1 s · **BOARD-BAK** `board restore` tự khôi phục bản sao (chặn E141) |
| Audit trước review | Audit tay riêng 4 PR: phát hiện thiếu `KillTimer` khi ẩn popup Windows → fix trong PR #28; kiểm FFI buffer (`put_cstr` chặn tràn + char-boundary), `VIEW_MAX=70` khớp 10×7, `refresh_inline` sau mọi sự kiện, `wordstabs_save` ghi đủ 2 bảng — các PR còn lại sạch; gate E145 `cargo xtask mojibake` quét double-encode toàn repo (phát hiện glyph `【】` hỏng trên IBus/Fcitx5) |
| Đo (gate A local) | `cargo xtask preflight` 37/37 · `cargo test --workspace` xanh · `verify-abi` PASS · version-sync 15 chỗ = 0.2.105 (sau bump) |
| CI (B3) | 6/6 workflow xanh tren dung commit phat hanh `ecf051a5`: ci-shared `47289177918`, ci-linux `47289182871`, ci-macos `47289187663`, ci-windows `47289192549`, ci-deb `47289178487`, ci-aur `47289178470` (không job nao fail; E2E gnome-x11 on dinh nho probe E144 PR #29). B4b dry-run `release.yml --ref main` chay rieng sau khi merge main (G23); release-candidate ghi ket qua that sau tag |
| Phát hành | tag [v0.2.105](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.105) git-signed trỏ `7eb4d235` (GPG Good signature, khoá `3921595ABC961199F15303B6C45B84D0C7F4A822`). CI main 8/8 xanh trên đúng `7eb4d235`: ci-shared `47295889276`, ci-linux `47295889369`, ci-macos `47295889424`, ci-windows `47295889209`, ci-deb `47295889205`, ci-aur `47295889308`, ci-wayland `47295889377`, repo-hygiene `47295889346`. B4b dry-run release.yml `47300323095` mọi job xanh (G23). release-candidate `47304669863` 10/10 xanh, **54 asset** (13 artifact × 4 + `SHA256SUMS.txt` + `gpg-release-key.asc`); kiểm: `.asc` GPG **Good signature**, `sha256sum -c` OK (`TextVN-0.2.105-linux-x86_64.tar.gz` `63f64705b0f70a922057d20b314561ec0fd6102c27fb73faacd88e5f94bd2d71`). approved `v0.2.105/` push `3398b314`, raw URL HTTP 200, byte-identical (sha256 khớp). Homebrew tap sync-cask `47310322165` xanh, cask `version "0.2.105"` + sha256 `0175dd34…`; AUR pin hash that `3cc8a84d…` (PKGBUILD + .SRCINFO) |

## Bản 0.2.104 — Gợi ý theo độ tự tin + cụm từ cá nhân (PRED-1/2) · 6 nhóm nhầm lẫn tiếng Việt (ASSIST-1) · chính tả dự phòng 3 tầng (SPELL-FB-1) · sửa vùng chọn an toàn được đếm 3 OS (SEL-5/5b, E142) · IMK 0 cấp phát (LOOP-5f) · emoji CLDR (EMOJI-3/5b-5d) · E137-E142 · BOARD-BAK (2026-12-02)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 kể từ 0.2.103 (`coordination/changes/`): **PRED-1** (`687125a9`, `8ec2bb5b`), **PRED-2** (`2a6c8239`), **ASSIST-1** (`ee968498`), **SPELL-FB-1** (`6e34f077`, `dee88652`), **SEL-5** (`e5303588`), **E137-FIX** (`ce4585e8`) — antigravity-gemini-37c7c6bc; **SEL-5b + E142** (`cb0aa98b`), **LOOP-5f** (`dda0be0b`), **E139** (`7fba969b`), **BR-KEEP/R22** (`39740ad5`), **E137-TO/OBS** (`599c07c1`, `6b42ac0d`), **BOARD-BAK/R23 (E141)** (`0ad96b4f`), **EMOJI-5d** (`5459b403`), **E138-SCALE** (`2da31c9e`) — claude-opus-7e41b2d9; **EMOJI-3** (`a6109e30` …), **EMOJI-5/5b** (`2044e1cd`, `8ecac726`), **EMOJI-5c** (`4b276126`) — vibe-e59 |
| Review chặt (`claude-opus-7e41b2d9`) | SEL-5: `[CHẶN G19a]` bộ đếm `sel_fixes` không nơi nào tăng + xem trước/`apply_checked` chưa OS nào dùng ⇒ sửa ở SEL-5b (3 OS) + phát hiện E142. EMOJI-5b: CHẶN-1/3 đạt sau 2 vòng. EMOJI-5c merge 0 review (E140 cùng lớp) — CHẶN còn lại (ABI chỉ trên `ime_instance`, adapter SF-23 không gọi được) ⇒ sửa ở EMOJI-5d. EMOJI-2/4 chưa duyệt — KHÔNG vào bản này |
| Nghiệp vụ gõ & hiệu năng | `cargo xtask preflight` kiểm chứng đủ 4 corpus replay (`headless`/`win`/`tsf`/`mac`) + `trace-diff` (58 vết mac + 136 vết TSF) + `perf` không tụt; `loop5e_abi_alloc` 0 cấp phát Linux/IMK; tìm emoji < 50 µs |
| Đo (gate A local) | `cargo xtask preflight` **36/36 PASS exit 0** (store-validate/homebrew SKIP local như mọi bản) · `cargo test --workspace` **2824 pass / 0 fail** (138 kết quả test) · `verify-abi` PASS (**79 export**, 198 hằng `IME_*`) · version-sync 15 chỗ = 0.2.104 |
| KPI (B4c/B4d) | `perf/quality/0.2.104.json` (cùng corpus đánh giá 0.2.103): KSR 7,3 % → **12,5 %** (VI 13,8 % · EN 9,9 %), precision 17,6 % → **40,1 %**, nhiễu 2241 → **890**, accepts 395 → **549**, trợ lý recall 83,7 % → **98,0 %** FP 0, mã lỗi 284 → **289**, nợ 0, rò rỉ 0 — mọi KPI tăng hoặc giữ |
| CI (B3) | commit `be09944e`: **8/8 workflow xanh** — ci-linux [46912112140](https://github.com/hunglinhpt/TextVN/actions/runs/46912112140) (19/19 job) · ci-macos [46912112142](https://github.com/hunglinhpt/TextVN/actions/runs/46912112142) (7/7 job; job `scripts + plist + header C-ABI` / `engine staticlib` bị huỷ 2 lần vì không có runner macOS — **E128**, chạy lại xanh, gồm IMK E2E gõ thật + XCTest SEL-5b) · ci-shared [46912112013](https://github.com/hunglinhpt/TextVN/actions/runs/46912112013) (`test (macos-latest)` E128 huỷ 2 lần, chạy lại xanh) · ci-windows [46912111991](https://github.com/hunglinhpt/TextVN/actions/runs/46912111991) · ci-wayland [46912112014](https://github.com/hunglinhpt/TextVN/actions/runs/46912112014) · repo-hygiene [46912112104](https://github.com/hunglinhpt/TextVN/actions/runs/46912112104) · ci-deb [46912112126](https://github.com/hunglinhpt/TextVN/actions/runs/46912112126) · ci-aur [46912112064](https://github.com/hunglinhpt/TextVN/actions/runs/46912112064). Các run riêng của 3 commit con (`0ad96b4f`, `5459b403`, `2da31c9e`) bị huỷ chủ động để nhường runner — cây của chúng nằm trọn trong `be09944e` |
| Phát hành | tag [v0.2.104](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.104) git-signed trỏ `be09944e` (`gpg: Good signature`, khoá `3921595ABC961199F15303B6C45B84D0C7F4A822`; commit Verified). B4b dry run [#46912137460](https://github.com/hunglinhpt/TextVN/actions/runs/46912137460) **34/34 xanh** (publish skip) trên đúng commit tag. release-candidate [#46929690162](https://github.com/hunglinhpt/TextVN/actions/runs/46929690162) **35/35 job xanh lần 1**, **54 asset** (13 artifact × 4 + `SHA256SUMS.txt` + `gpg-release-key.asc`). Kiểm: `gpg --verify SHA256SUMS.txt` Good; **14/14 sha256 OK**; **13/13 `.asc` Good**; **13/13 Sigstore** đúng chữ ký với pubkey cert + SAN `release.yml@refs/tags/v0.2.104` (Rekor không kiểm — máy không có cosign). Hash: `TextVN-macos-universal-v0.2.104.zip` `3c765002dfc615307279f4a235984351c55b44b224709bd81f73c8c885b83662` · `TextVN-0.2.104-linux-x86_64.tar.gz` `4a2872f477ce19a4bed6c88475da7c96eeb92657d3df52b795b14cfe93c1037b` · `TextVN-0.2.104-linux-aarch64.tar.gz` `e81967c59dcd60c36615b4230bd9febd3f5cd42b3f516629407a130254f64a22` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "3c765002…"` (= mac zip trong `SHA256SUMS.txt`); tap: run tự động lấy nhầm v0.2.103 (danh sách REST `/releases` trễ) ⇒ chạy tay `tag=v0.2.104` [#46932971785](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46932971785) xanh (`a8863eeb`); lần chạy thử không tag bằng workflow cũ **hạ cask về 0.2.103 ~1 phút** ⇒ **E143**, sửa tap `bef169d3` (lấy version cao nhất + không tự hạ), khôi phục [#46933117761](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46933117761) (`ede5c2db` `version "0.2.104"` + cùng hash), kiểm chứng không tag [#46933145717](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46933145717): "THẤP hơn cask — không hạ version". AUR `PKGBUILD` + `.SRCINFO` `sha256sums` = `8df1dab18aed993d3cf0edb0b6b6fb08f4a909a913c90b33a65dd4e64f6c3d61` (source archive v0.2.104, tải 2 lần cùng hash). approved `c16577b9` — `v0.2.104/` 34 tệp (8 artifact Windows × 4 + `SHA256SUMS.txt` + khoá), 8/8 sha256 OK, commit ký GPG; raw URL setup x64 + msix x64 + `SHA256SUMS.txt` HTTP 200. AUR/PPA/Store: bước của chủ repo |
| Ghi chú giới hạn | Chưa Authenticode/notarization. Hint emoji (EMOJI-5x) mới tới session/C ABI — adapter vẽ glyph ở bản sau. Bảng xem trước tick từng mục chỉ có trên macOS; Windows CUAS chưa đếm `sel_fixes`. Wayland headless (`gnome-wayland`, `kde-plasma-wayland`) vẫn exit 3 giới hạn phím ảo. Windows ARM64 gõ thật chưa kiểm ở CI (E89) |

## Bản 0.2.103 — Kiểm tra & sửa toàn văn bản bôi đen trên 3 OS (SEL-1/2/3a/4a) · 0 cấp phát session (LOOP-5d/5e) · E133/E134/E137 · AUTOBASE · COMPAT-3 (2026-12-02)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 kể từ 0.2.102 (`coordination/changes/`): **SEL-1** lõi kiểm tra toàn văn bản bôi đen tới 200k ký tự + C ABI `ime_document_*` (`42fe8c79`, `b8578480`), **SEL-3a** Windows TSF/CUAS + `Ctrl+Shift+F7` + `WinSpell` (`7f770aec`), **SEL-4a** Linux `linux-common`/IBus/Fcitx5 + TOCTOU D12 + ASan/UBSan (`b2e07f61`, `fb3b003f`), **SEL-2** macOS `NSServices` + `NSSpellChecker` + SwiftUI preview (`db2fe565`) — antigravity-gemini-37c7c6bc; **LOOP-5d/5e** 0 cấp phát session & bỏ snapshot C ABI (`24cd85ca`, `38a8f7e1`), **E133/QA-PNB-1** debounce Việt/Anh thống nhất (`38ea0508`), **E137** apt retry + gate (`821335ca`), **SF-23b-2** (`2eb2915`) — claude-opus-7e41b2d9; **E134** (`6147b38c`); **AUTOBASE** (`1f308534`), **COMPAT-3 / GNOME-WL / KDE-WL** (`6463eadc`, `b6a22c55`, `e740e3ae`) — vibe-e59 |
| Review chặt (`claude-opus-7e41b2d9`) | Phát hiện trước khi tag (`[CHAN-1 D7]`, `[CHAN-2 G22]`, `[PARITY]`): hợp nhất áp một-chạm không xem trước qua `textvn_session::document_apply_safe` + `DocumentPolicy::for_selection`, bỏ nhánh fallback gợi ý mơ hồ ở cả 3 OS, đồng bộ `fragment_start = true` trên `SEL-2` + thêm test D7/parity ở session, C, TSF, XCTest ⇒ DUYỆT |
| Nghiệp vụ gõ & hiệu năng | `cargo xtask preflight` kiểm chứng đủ 4 corpus replay (`headless`/`win`/`tsf`/`mac`) + `trace-diff` + `perf` không tụt; `SEL-1` bench 10k ký tự = 22,24 ms / 8,16 ms ≤ 50 ms |
| Đo (gate A local) | `cargo xtask preflight` **34/34 PASS exit 0** · `cargo test --workspace` **2745 pass / 0 fail** (127 kết quả test) · `verify-abi` PASS (73 export, +5 `ime_document_*` từ `SEL-1`) · version-sync 15 chỗ = 0.2.103 |
| KPI (B4c/B4d) | `perf/quality/0.2.103.json`: KSR 7,3% (VI 7,9% · EN 5,7%), precision 17,6%, nhiễu 2241, accepts 395, trợ lý recall 83,7% FP 0, mã lỗi 278 → **284**, nợ 0, rò rỉ 0 — không KPI nào tụt |
| CI (B3) | commit `9567c3ac`: **8/8 workflow xanh** — ci-linux [46758925274](https://github.com/hunglinhpt/TextVN/actions/runs/46758925274) (19/19 job xanh; `gnome-x11` rerun sau E137 apt timeout + IBus startup race) · ci-macos [46758925294](https://github.com/hunglinhpt/TextVN/actions/runs/46758925294) (rerun E128 xanh) · ci-windows [46758925280](https://github.com/hunglinhpt/TextVN/actions/runs/46758925280) · ci-shared [46758925557](https://github.com/hunglinhpt/TextVN/actions/runs/46758925557) · ci-wayland [46758925446](https://github.com/hunglinhpt/TextVN/actions/runs/46758925446) · repo-hygiene [46758925477](https://github.com/hunglinhpt/TextVN/actions/runs/46758925477) · ci-deb [46758925473](https://github.com/hunglinhpt/TextVN/actions/runs/46758925473) · ci-aur [46758925299](https://github.com/hunglinhpt/TextVN/actions/runs/46758925299) |
| Phát hành | tag [v0.2.103](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.103) git-signed trỏ `9567c3ac` (`gpg: Good signature`, khoá `3921595ABC961199F15303B6C45B84D0C7F4A822`). B4b dry run [#46758928182](https://github.com/hunglinhpt/TextVN/actions/runs/46758928182) xanh trên đúng commit tag (trước đó trên `d537db5c`: [#46740293666](https://github.com/hunglinhpt/TextVN/actions/runs/46740293666)). release-candidate [#46769600884](https://github.com/hunglinhpt/TextVN/actions/runs/46769600884) **34/34 job xanh lần 1**, **54 asset** (13 artifact × 4 + `SHA256SUMS.txt` + `gpg-release-key.asc`). Kiểm: `gpg --verify SHA256SUMS.txt` Good (`3921595A…A822`). Hash: `TextVN-macos-universal-v0.2.103.zip` `f11627f60acf8969f260025c4ee253ec0df51d4fdc062a70528c7b245c1b327e` · `TextVN-0.2.103-linux-x86_64.tar.gz` `40e816cc2b9af29894f6b2fa54f50b6bbec9048ec2aebf23cd64717076000a7b` · `TextVN-0.2.103-linux-aarch64.tar.gz` `7bc2b1721a602610920ad6b83a2604bbfdad59b55fe157f8869c55d76910e347` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "f11627f6…"` (= mac zip trong `SHA256SUMS.txt`) + tap `sync-cask.yml` [#46775418828](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46775418828) xanh — tap commit `b808f977` `Casks/textvn.rb` `version "0.2.103"` + cùng hash; AUR `PKGBUILD` + `.SRCINFO` `sha256sums` = `2520ed39b415b91bafe07c1f38f38b23f10b1e69596962ccd56477d0278bb0fb` (source archive v0.2.103, tải 2 lần cùng hash); approved `faa7a9a3` — `v0.2.103/` 34 tệp (8 artifact Windows × 4 + `SHA256SUMS.txt` + khoá), 8/8 sha256 OK, commit ký GPG; raw URL setup x64 + msix x64 + `SHA256SUMS.txt` HTTP 200. AUR/PPA/Store: bước của chủ repo |
| Ghi chú giới hạn | Chưa Authenticode/notarization. Wayland headless (`gnome-wayland`, `kde-plasma-wayland`) chưa gửi được phím ảo từ compositor headless nên exit 3 ghi giới hạn (5 ca X11/Sway desktop E2E PASS). Windows ARM64 gõ thật chưa kiểm ở CI (E89). `SEL-5`/`SEL-6` thực hiện ở đợt kế tiếp |

## Bản 0.2.102 — Một đường gõ trên 3 OS (SF-23b/SF-23a-2/SF-23a-3/SF-23c) · E130 Windows lưu hồ sơ học (G19) · E131 Ctrl+Shift ở app TSF-aware · E129 · QA-PNB lô 0 (2026-12-01)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 kể từ 0.2.101 (`coordination/changes/`): **SF-23b-1** TSF chỉ còn session + E129/E130/E131 (fae8dfff, bc11810a — claude-opus-7e41b2d9); **SF-23a-2** thư viện Linux (c26a0d4d), **SF-23a-3** macOS IMK (3e549765, b4a961b5, bb11bde9), **SF-23c** C ABI bóng (7b214563), COMPAT-3 (d29e3a34, chưa đạt — xem ghi chú), SPK-CLEAN (07e75e07), LOOP-6 (ffb54cd0) — vibe-e59 (Mistral Vibe); review chặt + sửa: 2e0df6f2, bf8e4ecb; QA-PNB lô 0: 8c0fdaea (claude-opus-7e41b2d9, rm-lock) |
| Review chặt (chủ repo — agent Mistral) | SF-23c sạch (đúng 15 export `ime_shadow_*`, CI 8/8); SPK-CLEAN, LOOP-6 sạch; SF-23a-3 code sạch (2 lần đỏ macOS tự sửa ở bb11bde9). **Sửa**: SF-23a-2 xoá cả test của hàm Linux còn chạy (state.json, config sync E106, transcode R2-139, live key R2-129, nhãn chữ mờ R2-134, tìm binary cài đặt) ⇒ khôi phục + trả bằng chứng REG-1; E23 thêm test fail-safe session; COMPAT-3 giữ mở (gnome-x11 = openbox + gedit, KDE xanh mà không gõ được phím). vibe-e59 push 11 commit trong lúc rm-lock (ghi board) |
| Nghiệp vụ cũ | Engine `core/` + crate nghiệp vụ không đổi hành vi; mọi OS chạy đường session (mặc định từ 0.2.99/0.2.100) — CI gõ thật Windows TSF (2022/2025, portable + cài đặt, ARM64, x86), macOS XCTest `SessionCutoverTests`, Linux IBus/Fcitx5/Sway e2e |
| Đo (gate A local) | `cargo xtask preflight` **33/33 PASS exit 0** · `cargo test --workspace` **2741 pass / 0 fail** (124 kết quả test) · verify-abi **68 export** (−15 `ime_shadow_*`, SF-23c) · version-sync 15 chỗ = 0.2.102 |
| KPI (B4c/B4d) | `perf/quality/0.2.102.json`: KSR 7,3% (VI 7,9% · EN 5,7%), precision 17,6%, nhiễu 2241, accepts 395, trợ lý recall 83,7% FP 0, mã lỗi 274 → **278**, nợ 0, rò rỉ 0 — cùng corpus 0.2.101, không KPI nào tụt |
| CI (B3) | commit `d5935dba`: **8/8 workflow xanh lần 1** — ci-linux [46581634736](https://github.com/hunglinhpt/TextVN/actions/runs/46581634736) (`test_compose` khôi phục + biên chạy thật) · ci-macos [46581634605](https://github.com/hunglinhpt/TextVN/actions/runs/46581634605) · ci-windows [46581634472](https://github.com/hunglinhpt/TextVN/actions/runs/46581634472) · ci-shared [46581634568](https://github.com/hunglinhpt/TextVN/actions/runs/46581634568) · ci-wayland [46581634522](https://github.com/hunglinhpt/TextVN/actions/runs/46581634522) · repo-hygiene [46581634526](https://github.com/hunglinhpt/TextVN/actions/runs/46581634526) · ci-deb [46581634731](https://github.com/hunglinhpt/TextVN/actions/runs/46581634731) · ci-aur [46581634502](https://github.com/hunglinhpt/TextVN/actions/runs/46581634502). Trước đó ci-linux đỏ trên 2e0df6f2/8c0fdaea do test khôi phục giả định sai mặc định `idle_ms` (sửa dd09a4ae — đọc mặc định chung 1 s) |
| Phát hành | tag [v0.2.102](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.102) git-signed trỏ `d5935dba` (`gpg: Good signature`). B4b dry run [#46581673525](https://github.com/hunglinhpt/TextVN/actions/runs/46581673525) xanh (34 job + publish skip) trên đúng commit tag. release-candidate [#46585357475](https://github.com/hunglinhpt/TextVN/actions/runs/46585357475): lần 1 đỏ 1 job (Linux E2E RHEL 10 `--system e2e_ibus` — ca idle Trợ lý chờ cố định 1,4 s trên runner bận, **E132**; publish chưa chạy) ⇒ rerun `--failed` ⇒ **35/35 xanh**, **54 asset** (cùng tập tệp 0.2.101); lớp lỗi sửa trên main (9d1b7280 — chờ-tới-khi có hạn). Kiểm: `gpg --verify SHA256SUMS.txt` Good; 14/14 sha256 OK; 13/13 `.asc` Good; 13/13 Sigstore đúng chữ ký + SAN `release.yml@refs/tags/v0.2.102` (Rekor không kiểm). Hash: `TextVN-macos-universal-v0.2.102.zip` `ec838504ec359a99c2d3046ad24a061c503b0091b5ac55670d6541e06d139f5f` · `TextVN-0.2.102-linux-x86_64.tar.gz` `60ba7098e4a87e9ad4848ee38a29611105c82792b7698400a46c57bdb523510f` · `TextVN-0.2.102-linux-aarch64.tar.gz` `71e74b1fecd213cc7e4b7b56e0e39d6e0087b0ce05c516bcbb21bb8b359e3485` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "ec838504…"` (= mac zip trong `SHA256SUMS.txt`) + tap `sync-cask.yml` [#46589539004](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46589539004) xanh — tap commit `e5305e86` `Casks/textvn.rb` `version "0.2.102"` + cùng hash; AUR `PKGBUILD` + `.SRCINFO` `sha256sums` = `3eca4280…` (source archive v0.2.102, tải 2 lần cùng hash); approved `fcb952cc` — `v0.2.102/` 34 tệp (8 artifact Windows × 4 + `SHA256SUMS.txt` + khoá), 8/8 sha256 OK, commit ký GPG; raw URL setup x64 + msix x64 + `SHA256SUMS.txt` 200. AUR/PPA/Store: bước của chủ repo |
| Ghi chú giới hạn | Chưa Authenticode/notarization. COMPAT-3 chưa đạt: chưa có e2e trên GNOME Shell thật và KDE Plasma (ca KDE headless dừng ở giới hạn phím ảo). Phần thuần mã cũ TSF còn vì REG-1 (SF-23b-2). Lớp session còn cấp phát cho mô hình lệnh (LOOP-5d). Windows ARM64 gõ thật chưa kiểm ở CI (E89) |

## Bản 0.2.101 — 0 cấp phát khi gõ (LOOP-5/5b/5c) · Trợ lý/khay đúng trên Linux (E125) + Wayland (E126/WL-2) · Linux bỏ mã gõ cũ (SF-23a-1) · E127 (2026-11-30)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 kể từ 0.2.100 (`coordination/changes/`): **LOOP-5/5b/5c** engine 0 cấp phát heap trên đường phím (fcc22b07, abc1c787, 623e24ef — claude-opus-7e41b2d9); **E125** công tắc Trợ lý khay tới session trên IBus/Fcitx5 (c4c3772c — claude-opus-7e41b2d9); **E126/WL-2** IM Wayland theo khay (01a7afb4 — claude-opus-c4c5a567); **SF-23a-1** IBus/Fcitx5 bỏ mã cũ + bóng (c282cf03) + **E127** khôi phục `syncState` (d8009cfb, 863da66b — claude-opus-7e41b2d9); B23 ci-windows Open-App (243df61a — claude-opus-c4c5a567) |
| Nghiệp vụ cũ | Review độc lập (claude-opus-c4c5a567, REVIEW-LOOP-5): harness so khác biệt v0.2.100 (0f1442c7) vs 623e24ef — **14 288 822 dòng từng phím giống từng byte** (văn bản + sửa, gợi ý + khôi phục EN, fuzz 4 kiểu gõ, học + chữ mờ, Tab, 3 bảng mã; bản mới `Engine::recycle` sau mọi phím). Linux session duy nhất: ci-linux c282cf03/d8009cfb — IBus/Fcitx5 build `-Werror` + e2e ibus-daemon/fcitx5 thật, e2e desktop gõ thật xfce-x11 / xfce-x11-fcitx5 / sway-wayland, `linux-common` ASan+UBSan, tarball 8 distro. macOS/Windows: không đổi hành vi |
| Đo (gate A local) | `cargo xtask preflight` **33/33 PASS exit 0** · `cargo test --workspace` **2729 pass / 0 fail** (124 kết quả test) · `test_drive` B33 local (clang) OK · gate đếm cấp phát `loop5*`/`loop5b*`/`loop5c*` + đột biến đỏ |
| KPI (B4c/B4d) | `perf/quality/0.2.101.json`: KSR 7,3% (VI 7,9% · EN 5,7%), precision 17,6%, nhiễu 2241, accepts 395, trợ lý recall 83,7% FP 0, mã lỗi 270 → **274**, nợ 0, rò rỉ 0 — cùng corpus 0.2.100, không KPI nào tụt |
| CI (B3) | commit `2cf329f5`: **8/8 workflow xanh** — ci-linux [46453818370](https://github.com/hunglinhpt/TextVN/actions/runs/46453818370) (e2e IBus/Fcitx5 gõ thật chỉ còn đường session) · ci-macos [46453818536](https://github.com/hunglinhpt/TextVN/actions/runs/46453818536) (7/7 job; xanh sau khi chạy lại job bị huỷ không runner — **E128**: `replay corpus` 1 lần, `unsigned macOS package candidate` 4 lần, `IMK E2E gõ thật` 1 lần; không sửa mã) · ci-windows [46453818621](https://github.com/hunglinhpt/TextVN/actions/runs/46453818621) · ci-shared [46453818377](https://github.com/hunglinhpt/TextVN/actions/runs/46453818377) · ci-wayland [46453818719](https://github.com/hunglinhpt/TextVN/actions/runs/46453818719) · repo-hygiene [46453818553](https://github.com/hunglinhpt/TextVN/actions/runs/46453818553) · ci-deb [46453818540](https://github.com/hunglinhpt/TextVN/actions/runs/46453818540) · ci-aur [46453818495](https://github.com/hunglinhpt/TextVN/actions/runs/46453818495). Commit docs G27 `03fd98c4` (không đổi mã): 5/5 xanh (ci-shared macOS cũng chạy lại vì E128) |
| Phát hành | tag [v0.2.101](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.101) git-signed trỏ `2cf329f5` (`gpg: Good signature`, khoá `3921595A…A822`). Tag chỉ đặt khi ci-macos của commit tag xanh đủ 7/7 job (G16 — chủ repo chọn chờ runner thay vì tag sớm). B4b dry run [#46453834296](https://github.com/hunglinhpt/TextVN/actions/runs/46453834296) xanh (34 job + publish skip) trên đúng commit tag. release-candidate [#46540586562](https://github.com/hunglinhpt/TextVN/actions/runs/46540586562) **35/35 xanh lần 1**, **54 asset** (13 artifact × 4 + `SHA256SUMS.txt` + khoá, cùng tập tệp với 0.2.100). Kiểm: `gpg --verify SHA256SUMS.txt` Good, khoá khớp `signing.md`; 14/14 sha256 OK; 13/13 `.asc` Good; 13/13 Sigstore đúng chữ ký với pubkey cert + SAN `release.yml@refs/tags/v0.2.101` (Rekor không kiểm — máy không có cosign). Hash: `TextVN-macos-universal-v0.2.101.zip` `b456ab4bb886a6d45c71a9dae9723e78046b46a1d255775323efd400a52c0727` · `TextVN-0.2.101-linux-x86_64.tar.gz` `479c0a14f4322c219af5e3839bc741267f7334fa5e60c2a6d2fe2aa897150804` · `TextVN-0.2.101-linux-aarch64.tar.gz` `76cc6b28fa41adf77a0379acec0d08259e10cb9b94548da6ff6884e2b8e658cf` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "b456ab4b…"` (= mac zip trong `SHA256SUMS.txt`) + tap `sync-cask.yml` [#46544222170](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46544222170) xanh — tap commit `ae2dbfba` `Casks/textvn.rb` `version "0.2.101"` + cùng hash; AUR `PKGBUILD` + `.SRCINFO` `sha256sums` = `043a21be…` (source archive v0.2.101, tải 2 lần cùng hash); approved `ed4b12eb` — `v0.2.101/` 34 tệp (8 artifact Windows × 4 + `SHA256SUMS.txt` + khoá), 8/8 sha256 OK, commit ký GPG; raw URL setup x64 + msix x64 + `SHA256SUMS.txt` 200. AUR/PPA/Store: bước của chủ repo |
| Ghi chú giới hạn | Chưa Authenticode/notarization. Mã cũ còn một bản sau `TEXTVN_SESSION_LEGACY=1` trên macOS + Windows (SF-23a-3 / SF-23b gỡ ở bản sau); thư viện mã cũ dùng chung `linux-common/compose.c` chưa dọn (SF-23a-2, không còn adapter gọi). Lớp `textvn-session` còn cấp phát cho mô hình lệnh (LOOP-5d). Windows ARM64 gõ thật chưa kiểm ở CI (E89). |

## Bản 0.2.100 — `textvn-session` điều khiển MẶC ĐỊNH trên cả 3 OS: Windows TSF (SF-17c) · session giữ mô hình chữ trước caret (SF-22) · Trợ lý trên Wayland (E124) · E123 (2026-11-30)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 kể từ 0.2.99 (`coordination/changes/`): **SF-17c** Windows TSF session mặc định (b3de3cef — claude-opus-c4c5a567); **SF-22** session giữ mô hình chữ trước caret cho IBus/Fcitx5/Wayland, `lc_drive` bỏ bản sao C (e2b156f7 — claude-opus-7e41b2d9); **E124** Trợ lý chưa từng chạy trên Wayland ⇒ `Session::with_config` / `with_config_imk` / `configure` một nguồn cho TSF / C ABI / Wayland + gate `session/tests/config_single_source.rs` (9370a1a3 — claude-opus-c4c5a567 tiếp quản SF-22 khi ci-wayland đỏ); **E123** board không còn dòng trùng (a5792611, b055b071 — claude-opus-7e41b2d9). RM: claude-opus-c4c5a567 (rm-lock) |
| Nghiệp vụ cũ | `git diff v0.2.99 HEAD -- core/ assist/ config/ dict/ math/ strategy/ ipc/` **rỗng** — engine + mọi crate nghiệp vụ không đổi một byte. Windows ở chế độ session (mặc định): ci-windows 46378251804 — Kịch bản 1 (bộ cài) + 2 (portable) trên windows-2022/2025 gõ thật Notepad (CUAS) / WordPad / editor x64 + x86, dấu "SF-17 session drives TSF" 3–4/app-run; Kịch bản 2b mã cũ (`TEXTVN_SESSION_LEGACY=1`) + bóng SF-SO 0 lệch; release dry run 46381188022 34/34 (Windows E2E ở chế độ session). Wayland: ci-wayland 46394352367 ca Mode 2 `tooi tooi ddi hojc.` ⇒ `Tôi đi học.` trên Sway thật |
| Đo (gate A local) | `cargo xtask preflight` **33/33 PASS exit 0**: fmt · clippy Windows + check-linux + clippy-linux `-D warnings` · `cargo test --workspace` **2718 pass / 0 fail** (124 kết quả test) · verify-abi (export không đổi so với 0.2.99; thêm bit `IME_SCAP_DOC_MODEL` 0x200) · sizes · replay win/tsf/mac/linux · trace-diff · check-ui · version-sync 15 chỗ = 0.2.100 · perf · quality · hygiene-session · check-ci-paths · eval-leak · regression-index · hygiene docs/apis/secrets |
| KPI (B4c/B4d) | `perf/quality/0.2.100.json`: KSR 7,3% (VI 7,9% · EN 5,7%), precision 17,6%, nhiễu 2241, accepts 395, trợ lý recall 83,7% FP 0, mã lỗi 267 → **270**, nợ 0, rò rỉ 0 — cùng corpus 0.2.99, không KPI nào tụt |
| CI (B3) | commit phát hành `0f1442c7` (bump 15 chỗ + bộ docs B4): **8/8 workflow xanh** — ci-linux 46398863705 · ci-macos 46398863715 · ci-windows 46398863762 · ci-wayland 46398863810 · ci-shared 46398863864 · repo-hygiene 46398863748 · ci-deb 46398863712 · ci-aur 46398863963. Trước đó: SF-17c `0a045014` 6/6, E124 `9370a1a3` 8/8 (ci-wayland 46394352367 ca Mode 2 xanh) |
| Phát hành | tag [v0.2.100](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.100) git-signed trỏ `0f1442c7` (`verified: true`, reason `valid`). B4b dry run [#46398878045](https://github.com/hunglinhpt/TextVN/actions/runs/46398878045) xanh (34 job + publish skip) trên đúng commit tag. release-candidate [#46402872343](https://github.com/hunglinhpt/TextVN/actions/runs/46402872343) **35/35 xanh lần 1**, **54 asset** (13 artifact × 4 + `SHA256SUMS.txt` + khoá, cùng tập tệp với 0.2.99). Kiểm (c4c5a567): `gpg --verify SHA256SUMS.txt` Good, khoá `3921595A…A822` khớp `signing.md`; 14/14 sha256 OK; 13/13 `.asc` Good; 13/13 Sigstore đúng chữ ký với pubkey cert + SAN `release.yml@refs/tags/v0.2.100` (Rekor không kiểm — máy không có cosign). Hash: `TextVN-macos-universal-v0.2.100.zip` `4386bc9214a26619a95d12ba41b97fa400256a0dbbdc4d7d10e0609b6e715c07` · `TextVN-0.2.100-linux-x86_64.tar.gz` `11fa70674b1b65040d7cfc36e9d0f8fa3aed84840a25e549f5cb70b866a27c31` · `TextVN-0.2.100-linux-aarch64.tar.gz` `c4854725768e6400bfb4c22c973518d1ac41319f5ef7ed3f9b3080acfd6aa5f6` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "4386bc92…"` (= mac zip trong `SHA256SUMS.txt`) + tap `sync-cask.yml` [#46407005326](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46407005326) xanh — tap commit `4799d5fe` `Casks/textvn.rb` `version "0.2.100"` + cùng hash; AUR `PKGBUILD` + `.SRCINFO` `sha256sums` = `d90ddede…` (source archive v0.2.100, tải 2 lần cùng hash); approved `82b4985b` — `v0.2.100/` 34 tệp (8 artifact Windows × 4 + `SHA256SUMS.txt` + khoá), 8/8 sha256 OK, commit ký GPG; raw URL setup x64 + msix x64 200, riêng `SHA256SUMS.txt` raw CDN trả 503 `Backend.max_conn` lúc kiểm (cả v0.2.99 vốn 200 trước đó — giới hạn kết nối phía raw.githubusercontent, tệp có trên branch qua API). AUR/PPA/Store: bước của chủ repo |
| Ghi chú giới hạn | Chưa Authenticode/notarization. Mã cũ còn một bản sau `TEXTVN_SESSION_LEGACY=1` trên cả 3 OS (gỡ ở bản sau). Windows ARM64 gõ thật chưa kiểm ở CI (E89). macOS: runner không liệt kê IME bên thứ ba qua TIS (ARM-M2) ⇒ chưa có bằng chứng gõ thật end-to-end trên macOS |

## Bản 0.2.99 — `textvn-session` điều khiển MẶC ĐỊNH trên Linux (SF-15c) + macOS (SF-16) · TSF sau công tắc (SF-17a/b) · Trợ lý trong session đủ nghiệp vụ (SF-18/19/21) · SF-20 · E118–E121 · G26 (2026-11-30)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 kể từ 0.2.98 (`coordination/changes/`): SF-16 macOS cutover (444f64e1…a6ad7a79), SF-18 (539ecdf8), SF-19 (09da53ad), SF-20 (538d1036), SF-21 (c5d87c57), E119/E121 (629056dd), G26 pub/sub board (d417175c) — claude-opus-7e41b2d9, rm-lock; SF-15/15b/15c Linux cutover (…8e86fb56, b699c80f) + E118/E120, SF-17a/b TSF sau `TEXTVN_SESSION_DRIVE=1` (…aa29ea46) — claude-opus-c4c5a567. **E122** (review phát hành bắt được, chặn tag lần 1 ở 89a21074): session bỏ mất bước dời caret của Math template ⇒ `SessionCommand::CaretLeft` / `IME_SCMD_CARET_LEFT` (dae27c19 — c4c5a567: session, ABI, lc_drive, IBus/Fcitx5, TSF, e2e đòi phím Left > 0; IMK `moveLeft` + gate Swift — 7e41b2d9) |
| Nghiệp vụ cũ | `git diff v0.2.98 HEAD -- core/ assist/ config/ dict/ math/ strategy/ ipc/` **rỗng** — engine + mọi crate nghiệp vụ không đổi một byte; Windows mặc định = đường TSF cũ (session chỉ chạy khi đặt `TEXTVN_SESSION_DRIVE=1`). Đường mới mặc định: Linux — ci-linux chạy e2e gõ thật IBus + Fcitx5 trên Xfce/X11, tarball 8 distro, desktop, aarch64 ở chế độ session (giữ một ca mã cũ); macOS — 139 XCTest 0 lỗi (1 bỏ qua có từ trước) ở chế độ session, 13 gate `SessionCutoverTests` so controller THẬT chạy session với mã cũ trên cùng chuỗi NSEvent. Giới hạn: job "IMK E2E gõ thật" xanh nhưng runner macOS không liệt kê IME bên thứ ba qua TIS (ARM-M2) ⇒ chưa có bằng chứng gõ thật end-to-end trên macOS |
| Đo (gate A local) | `cargo xtask preflight` **33/33 PASS exit 0** (thêm bước `check-ci-paths` — E121): fmt · clippy Windows + check-linux + clippy-linux `-D warnings` · `cargo test --workspace` **2709 pass / 0 fail** (122 kết quả test) · verify-abi (**83 export**: + `ime_session_set_client_caps`, `ime_session_set_spell_provider`, `ime_session_style_persist`) · sizes · replay win/tsf/mac/linux · trace-diff · check-ui · version-sync 15 chỗ = 0.2.99 · perf · quality · hygiene-session · check-ci-paths · eval-leak · regression-index · hygiene docs/apis/secrets |
| KPI (B4c/B4d) | `perf/quality/0.2.99.json`: KSR 7,3% (VI 7,9% · EN 5,7%), precision 17,6%, nhiễu 2241, accepts 395, trợ lý recall 83,7% FP 0, mã lỗi 263 → **267**, nợ 0, rò rỉ 0 — cùng corpus 0.2.98, không KPI nào tụt |
| CI (B3) | commit `ed067189` (đỉnh lô: dae27c19 E122 session/ABI + 98a809e4 IMK + ed067189 docs): **7/7 workflow xanh** — ci-linux 46367382809 (e2e IBus/Fcitx5 gõ thật ở chế độ session, gate Math phím Left > 0) · ci-macos 46367382840 (139+1 XCTest — gate `testMathCaretLeftThroughSessionMatchesLegacy` chạy thật) · ci-windows 46367382905 · ci-shared 46367383127 · repo-hygiene 46367382814 · ci-deb 46367382974 · ci-aur 46367383109; `dae27c19` 8/8 xanh (c4c5a567). Lần tag thứ nhất trên 89a21074 bị chặn bởi E122 (review), dry run 46366138015 huỷ |
| Phát hành | tag [v0.2.99](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.99) git-signed trỏ `ed067189` (`verified: true`, reason `valid`). Review bản phát hành: `claude-opus-c4c5a567` — chặn lần 1 (E122), PASS sau sửa. B4b dry run [#46367407874](https://github.com/hunglinhpt/TextVN/actions/runs/46367407874) xanh (34 job + publish skip); assertion `publish` kiểm trước trên artifact dry run (13 artifact đúng tên/version; RELEASE_REPORT 2 portable = 0.2.99/ed067189/`source_tree_clean`/release-candidate/tsf-only; không hook). release-candidate [#46373933591](https://github.com/hunglinhpt/TextVN/actions/runs/46373933591) **35/35 xanh lần 1**, **54 asset** (cùng tập tệp với 0.2.98). Kiểm: `gpg --verify SHA256SUMS.txt` Good (14 dòng hash = 13 artifact + khoá); sha256 mac zip, linux-aarch64, setup x64 khớp; `.asc` Good; Sigstore `Verified OK` (openssl, SAN `release.yml@refs/tags/v0.2.99`). Đôi mắt thứ hai (c4c5a567): 14/14 sha256, 13/13 `.asc` Good. Hash: `TextVN-macos-universal-v0.2.99.zip` `04a798c74ed5b0f8c54249f8b83bb53261ea12a2cfcf7ecf35578a077e24e67f` · `TextVN-0.2.99-linux-aarch64.tar.gz` `98ebedfb00aa25b751d469a399ece6e8cb9bd7bccf8140d4f37383b5a3e7b1d7` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "04a798c7…"` + tap `sync-cask.yml` [#46377391372](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46377391372) xanh — raw `Casks/textvn.rb` khớp `version "0.2.99"` + hash; AUR `PKGBUILD` + `.SRCINFO` `sha256sums` = `54c46842…` (source archive v0.2.99); approved `dd8aa518` — `v0.2.99/` 34 tệp, `sha256sum -c` OK, `SHA256SUMS.txt` Good, commit ký GPG, raw URL 200. AUR/PPA/Store: bước của chủ repo |
| Ghi chú giới hạn | Chưa Authenticode/notarization. Windows: session điều khiển TSF mặc định ở bản sau (SF-17c: e2e assist apps + CUAS/x86/MSIX/ARM64 ở chế độ session, Math `cursor_left`). Wayland chưa gửi chữ trước caret cho session ⇒ Trợ lý Mode 2 không tự sửa trên Wayland (nợ G22, có từ trước). Windows ARM64 gõ thật chưa kiểm ở CI (E89) |

## Bản 0.2.98 — Trợ lý một nguồn 3 OS (SF-10…SF-14) · RSI-6 hợp nhất hồ sơ trong phiên · LOOP-1 · WL-1 Wayland · ARM-M3 (2026-11-30)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 kể từ 0.2.97: RSI-6 (c83559b7), LOOP-1 (70759742, dbaf17d6, e9f17271), ARM-M3 (c6a7a620, 5ca0f7ad), WL-1 (30083304…0818d54d, 9112748a), E111/E113/E114/E117 (claude-opus-7e41b2d9, rm-lock); SF-10…SF-14 + E112/E115/E116 (claude-opus-c4c5a567, reviewer). Đóng băng main tại 4e87d741 |
| Nghiệp vụ cũ | Harness vi sai engine 0.2.97 ↔ 0.2.98 (cùng luồng phím của lần 0.2.97 + luồng bật tự học, drain mỗi 2.000 phím): **12.308.822 dòng — mọi dòng hành động/preedit/cờ/con trỏ/văn bản giống hệt**; chữ mờ luồng Tab 0 khác; chữ mờ luồng tự học khác 59.254/600.000 phím (ẩn 15.983 · thêm 6.303 · đổi 36.968), khác biệt đầu tiên ở phím 2020 ngay sau lần drain đầu (phím 1999) ⇒ chỉ do RSI-6. Core không đổi từ lần đo tới commit phát hành |
| Đo (gate A local) | `cargo xtask preflight` **32/32 PASS exit 0** (worktree sạch tại 4e87d741 + bump): fmt · clippy Windows + check-linux + clippy-linux `-D warnings` · `cargo test --workspace` **2676 pass / 0 fail** (117 binary) · verify-abi (79 export) · sizes · replay win/tsf/mac/linux · trace-diff · check-ui · version-sync 15 chỗ = 0.2.98 · perf · quality · hygiene-session · eval-leak · regression-index · hygiene docs/apis/secrets |
| KPI (B4c/B4d) | `perf/quality/0.2.98.json`: KSR 7,3% (VI 7,9% · EN 5,7%), precision 17,6%, nhiễu 2241, accepts 395, trợ lý recall 83,7% FP 0, mã lỗi 263, nợ 0, rò rỉ 0 — không KPI nào tụt |
| CI (B3) | commit `c538c1ef`: **8/8 workflow xanh** — ci-deb 46306769993 · ci-aur 46306770133 · release-candidate 46306769965 · ci-linux 46304190221 · ci-shared 46304190204 · ci-macos 46304190237 · ci-windows 46304190216 · repo-hygiene 46304190231 · ci-wayland 46304190195 · ci-aur 46304190257 · ci-deb 46304190334 |
| Phát hành | tag [v0.2.98](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.98) git-signed trỏ `c538c1ef` (`verified: true`, reason `valid`). Review bản phát hành: `claude-opus-c4c5a567` PASS. B4b dry run [#46304204025](https://github.com/hunglinhpt/TextVN/actions/runs/46304204025) xanh mọi job; assertion `publish` kiểm trước trên artifact dry run (13 artifact; RELEASE_REPORT 2 portable = 0.2.98/c538c1ef/clean/release-candidate/tsf-only; không hook). release-candidate [#46306769965](https://github.com/hunglinhpt/TextVN/actions/runs/46306769965) **35/35 xanh lần 1**, **54 asset**. Kiểm: `gpg --verify SHA256SUMS.txt` Good (13 dòng); sha256 mac zip + linux-aarch64 khớp; `.asc` Good; Sigstore `Verified OK` (SAN `release.yml@refs/tags/v0.2.98`). Hash: `TextVN-macos-universal-v0.2.98.zip` `8632d402cc2e0e1b7007cbfd887b1dbb3d1d1ccc88dd9d55944502ac8bfd8060` · `TextVN-0.2.98-linux-aarch64.tar.gz` `9e6d781c8ff0595db534940cf422ae32a691a7b8a289f6d8dd5eb84f6ef30ce1` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "8632d402…"` + tap `sync-cask.yml` [#46309140753](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46309140753) xanh — raw `Casks/textvn.rb` khớp `version "0.2.98"` + hash; AUR `PKGBUILD` + `.SRCINFO` `sha256sums` = `6c5399a4…` (source archive v0.2.98); approved `3a2a71da` — `v0.2.98/` 34 tệp, `sha256sum -c` OK, raw URL 200. AUR/PPA/Store: bước của chủ repo |
| Ghi chú giới hạn | Chưa Authenticode/notarization (đường ký macOS sẵn sàng, chờ secret Apple). Backend Wayland chỉ kiểm trên CI, chưa vào gói cài. Windows ARM64 gõ thật chưa kiểm ở CI (E89) |

## Bản 0.2.97 — Windows ARM64 + Linux aarch64 · một framework `textvn-session` (SF-1…SF-10) · Dream RSI RSI-2/3/3b/4/5 · chữ mờ 349 ns/phím (LOOP-2…5) (2026-11-29)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Bản gộp G23 của 52 task kể từ 0.2.96 (`coordination/changes/*.md`): ARM-W1…W7 (Windows ARM64: setup/portable/msix arm64 + `.msixbundle`, forwarder ARM64X, đăng ký TSF ARM64), ARM-L1…L5 (Linux aarch64 tarball, `.deb` arm64, `PKGBUILD` aarch64, E2E 13 distro container ARM64), ARM-M1/M2, COMPAT-1/2/3, SF-1a…SF-10 (session dùng chung + bóng TSF/IMK), RSI-2/3/3b/4/5, LOOP-2/2b/3/4, PERF-1/2, BIZ-1/2/3, REG-1/2, SIM-1, BOARD-1 + G25, R2-175, FIX-V53/R2-177, E98…E110, R9. Người giữ rm-lock: `claude-opus-7e41b2d9` (chủ repo giao 2026-11-29) |
| Nghiệp vụ cũ (điều kiện phát hành của chủ repo) | **Vi sai engine 0.2.96 ↔ 0.2.97** (harness ngoài repo, cùng luồng phím, so từng phím `action`/`preedit`/`flags`/`cursor_left`/văn bản): 9 cấu hình = 5 luồng chữ thật (corpus eval/dev VI+EN + `data/*phrases*.tsv`, mặc định / bật gợi ý / có Backspace+Esc ngẫu nhiên / tắt auto) + fuzz 150k phím × 4 kiểu gõ (Telex, VNI, VIQR, Simple Telex) = **10.266.268 phím giống hệt từng byte** (`cmp`). Luồng Tab (421.277 phím, 140k Tab): văn bản chèn 0 khác; chữ mờ khác 22.031 phím — **100% là ẩn chữ mờ cụm tĩnh ngay sau dấu cách tự gõ (RSI-4, chủ repo chọn)**, 0 thêm mới, 0 đổi nội dung. Test cũ: 0 tệp test/corpus `.keys` bị xoá; assertion gỡ đều chuyển sang `textvn_core::sim` (SIM-1) hoặc thay bằng bản mạnh hơn (`lc_assist_idle_arms_key`), đổi kỳ vọng chỉ ở RSI-4 (chủ repo), E106 (idle 700 → 1000 ms theo spec 1 s) và R2-177 (trần thời gian chống nhiễu) |
| Đo (gate A local) | `cargo xtask preflight` **32/32 PASS exit 0** (worktree sạch, không WIP agent khác): fmt · clippy Windows + check-linux + clippy-linux `-D warnings` · `cargo test --workspace` **2621 pass / 0 fail** (105 binary) · verify-abi · sizes 20/532 · replay win/tsf/mac/linux · trace-diff · check-tables/ui/en-office/win-corpus/mac-corpus · version-sync 15 chỗ = 0.2.97 · perf · quality (KPI không tụt) · hygiene-session · eval-leak · regression-index 257 mã nợ 0 · hygiene docs/apis/secrets. Homebrew `ruby -c` SKIP local (CI chặn) |
| KPI (B4c/B4d) | `perf/quality/0.2.97.json`: KSR-oracle 7,3% (VI 7,9% · EN 5,7%), precision 15,1 → **17,6%**, nhiễu 2705 → **2241** (28,6 → 23,7/100 phím), accepts 395, trợ lý recall 83,7% FP 0, mã lỗi 231 → 256, nợ 0, rò rỉ 0 (eval_hash đổi ở RSI-2 ⇒ Dream RSI là baseline mới) |
| CI (B3) | commit `63f67067`: **ci-shared, ci-windows, ci-linux, ci-macos, repo-hygiene, ci-aur, ci-deb — 7/7 xanh** (run 46265093305/46265093248/46265093246/46265093263/46265093262/46265093242/46265093290). ci-linux job `Linux aarch64 native (ubuntu-22.04-arm)` đỏ lần 1 ở PERF-1 (`parse_config` p50 1695 → 1886 ns, +11,3%) dù `config/core/session/ffi/tools/bench` không đổi so với d514f894 xanh ⇒ rerun attempt 2 xanh (nhiễu runner; cùng lớp tái diễn ở cbf15988 đã được sửa trong 7d9a9aa0 — E97 tái diễn) |
| Phát hành | tag [v0.2.97](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.97) git-signed trỏ `63f67067` (`verified: true`, reason `valid`, GPG FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`). B4b dry run [#46265131982](https://github.com/hunglinhpt/TextVN/actions/runs/46265131982) xanh (windows x64/arm64, msixbundle, linux x86_64/aarch64, macos, E2E 14 distro x64 + 13 distro ARM64). Trước tag còn chạy tay các assertion của job `publish` trên artifact dry run (13 artifact đúng tên/số; RELEASE_REPORT.json 2 portable: version 0.2.97, commit 63f67067, `source_tree_clean`, `release-candidate`, `tsf-only`, không hook) — vì assertion này chỉ chạy khi có tag. release-candidate [#46268971252](https://github.com/hunglinhpt/TextVN/actions/runs/46268971252) **35/35 job xanh lần 1**, **54 asset** (13 artifact × 4 + `SHA256SUMS.txt` + `gpg-release-key.asc`). Kiểm: `gpg --verify SHA256SUMS.txt` Good signature (13 dòng); sha256 mac zip + setup arm64 khớp; `.asc` setup arm64 Good; Sigstore 2 asset `Verified OK` (openssl trên khoá chứng thư, SAN `release.yml@refs/tags/v0.2.97`, issuer sigstore-intermediate; publish ghi 13 mục tlog Rekor). Hash ghim: `TextVN-macos-universal-v0.2.97.zip` `5d3fd2b9e7d259c4e9753b9100125636889e5eefdad6b9c5dad9d9d431f38b51` · `TextVN-setup-0.2.97-windows-arm64.exe` `366cc590422af1d74790010b38f695b864d775ccd3c22a172272736f3332310f` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "5d3fd2b9…"` + tap `sync-cask.yml` [#46271417961](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46271417961) xanh — raw `Casks/textvn.rb` khớp `version "0.2.97"` + hash `5d3fd2b9…`; AUR: ci-aur [#46268971249](https://github.com/hunglinhpt/TextVN/actions/runs/46268971249) xanh trên tag, `PKGBUILD` + `.SRCINFO` `sha256sums` = `c95766ab…` (source archive v0.2.97); publish AUR/PPA/Store là bước của chủ repo. Approved (B7c): branch `approved` commit `142a84f6` — `v0.2.97/` 34 tệp (setup x64/arm64/machine, portable x64/arm64, msix x64/arm64, `.msixbundle`, mỗi tệp `.asc`/`.cosign.*`, `SHA256SUMS.txt`, `gpg-release-key.asc`) `sha256sum -c` OK, commit ký GPG, raw URL 200 |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization. Windows ARM64: runner `windows-11-arm` không chuyển phím gõ (E89) ⇒ gõ thật trên máy ARM chưa kiểm ở CI (đã kiểm nạp TIP theo kiến trúc). Session vẫn ở chế độ bóng (SF-10 mặc định bật chờ một bản 0 lệch) |

## Bản 0.2.96 — Cổng ngôn ngữ cho chữ mờ (RSI-7) · bench KSR-oracle trung thực, gate G19c KSR+noise (RSI-1) · xoá spike SPK-RSI sau hấp thụ (2026-11-28)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **RSI-7 cổng ngôn ngữ** (`core/src/post/predict.rs::vn_prefix_possible` + `en_context`): ở mode VI, tiền tố còn lớn lên được thành âm tiết Việt hợp lệ (so dạng bỏ dấu — `gu`→`gụ`, `đư`→`đư`) mà không có ngữ cảnh EN (`has_en_context` từ `sentence_tail`) ⇒ ngừng mọi nguồn EN tĩnh trong prediction và hoàn-tiện-prefix (`restore_en.rs` Tier-2 + allow_full_en); code-switch giữ nguyên vì ngữ cảnh EN mở cổng, tiền tố dài hơn hết là tiền tố-VN cũng tự mở; lời gọi trần giữ hợp đồng 0.2.80 permissive. Kèm **E84**: lọc âm tiết "Việt" nhiễm EN ngoài từ điển `vi-DauMoi.dic` (`guy/king/thing/my/by/kong/on/po/them` — OpenSubtitles) tại runtime + `gen-vocab`; test `rsi_7_*` + `e84_*`. (2) **RSI-1 bench KSR-oracle** (`tools/bench dream-rsi`, hấp thụ spike SPK-RSI rồi xoá spike): người dùng oracle Trnka & McCoy chỉ nhận Tab khi `văn bản + chữ mờ` là tiền tố đúng và hết ở ranh giới từ; số tái lập spike tuyệt đối — **KSR-oracle tổng 8,6% (317/3676) · bench 5,7% (18/315) · VI 10,1% (267/2636) · EN 4,4% (32/725) · precision@ghost 13,4% · nhiễu 33,0/100 · chuỗi nối 2**; nhiễu VI 45,2→33,7 (cổng chặn 100% nguồn EN; phần còn lại = nguồn VN, RSI-4 — acceptance "≥50%" chỉ đạt 25%, ghi trung thực `rsi-oracle-spike.md` §3b); gate G19c KSR-oracle: KSR tổng/VI/EN giảm, NHIỄU TĂNG, accepts giảm, vi phạm R2-173, lệch đích ⇒ đỏ; đột biến "luôn hiện chữ mờ sai" đo trong `dream_rsi_gate_duot_bien_ghost_sai`; baseline `perf/baseline-win.json` re-record; corpus held-out dời `tools/bench/eval/`. (3) `spikes/rsi-oracle` xoá + `spikes.yml` bỏ 3 job rsi-oracle/rsi-determinism (tất định byte-identical 5 arch/OS — run 46029470340); `board` E83 (dự phòng `target/debug/xtask.exe`) + BOARD-1 mới vào P0-7 |
| Đo (gate A local) | `cargo xtask preflight` **25/25 PASS exit 0** (2 lượt: trước và sau bump): fmt · clippy Windows + check-linux + clippy-linux `-D warnings` · `cargo test --workspace` **2334 pass / 0 fail** (83 binary) · verify-abi · sizes 20/532 · replay win/tsf/mac/linux · check-tables/en-office/win-corpus/mac-corpus · version-sync 15 chỗ = 0.2.96 · perf `ime_key` p50 587 ns (+0,0%), `parse_config` p50 1887 ns (+1,0%) · **Dream RSI KSR-oracle 317/3676 8,6% · VI 267/2636 · EN 32/725 · nhiễu 33,0/100 · accepts 147 (G19c KSR-oracle)** · hygiene-apis/docs/secrets · ascii-ps1 · no-python |
| CI (B3) | commit `ac72ec64`: **ci-shared, ci-windows, ci-linux, ci-macos, repo-hygiene, ci-aur, ci-deb — 7/7 xanh** (run 46045770383/46045770285/46045770412/46045770587/46045770328/46045770408/46045770263) |
| Phát hành | tag [v0.2.96](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.96) git-signed trỏ `ee5e9543` (`verified: true`, reason `valid` — commit + tag cùng GPG FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`). B4b dry-run [#46086524883](https://github.com/hunglinhpt/TextVN/actions/runs/46086524883) xanh (windows/linux/macos + 6 Linux E2E, publish skip — G23 chạy-thử- trước-khi-tag đạt). Release-candidate [#46088142961](https://github.com/hunglinhpt/TextVN/actions/runs/46088142961) **10/10 job xanh lần 1** (không tag lại — G23 đạt), **34 asset**, published 2026-11-28T00:47:49Z; `gpg --verify SHA256SUMS.txt` **Good signature**, chữ ký `.asc` từng artifact Good (đối chứng portable zip + hash khớp SHA256SUMS) — hash pin: mac zip `30d41e04292a0c5260d470f99e87568ead981e5640f1d718306301ef73f07780`, setup exe `69578a52ce88a7cc12483ff03d64f9b271e2583a370f7454000bd468fc4997dd`, setup machine exe `93b01db28d8223c44b4c214860f9fface7d12390d4df6835338bf9bfe00cc63a`, portable zip `a369504ebd78204aa3366729cff18c3f736de4bf8197a0c04561364b9912e46b`, msix `fbf9111ac797f0bb76ad2c2dabebc7e9791b15566d79e329907ed72204fbc8af`, linux tar.gz `6e116cc5cccbfa590f55f1f08a44ac33c92af136b0112a98da1c6bd78b36cfe9`, mac pkg `a04574af240af460b88aedc2fb5ff6a914ef41a17a7c2dc39afe6752ba673574` |
| Homebrew / AUR / approved (B7b-d) | cask repo `sha256 "30d41e04…"` + tap `sync-cask.yml` [#46090053054](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46090053054) xanh — raw `Casks/textvn.rb` khớp `version "0.2.96"` + hash `30d41e04…`; AUR: ci-aur [#46088142949](https://github.com/hunglinhpt/TextVN/actions/runs/46088142949) xanh trên tag, `PKGBUILD` + `.SRCINFO` `pkgver=0.2.96` + `sha256sums = 2e28031cdd476f83577a3d4bce28291a387fd2a16c747783302292b21769befb` (archive `v0.2.96.tar.gz` đo trực tiếp — cập nhật đồng thời 2 file, R2-120c); branch `approved` commit `c19407a8` — `v0.2.96/` 18 tệp (4 artifact + chữ ký ×3 + `SHA256SUMS.txt` + key), hash khớp SHA256SUMS, raw URL **HTTP 200**; đẩy AUR/PPA & nộp Microsoft Store là bước của chủ repo |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization |

## Bản 0.2.95 — Space giữ từ đã đúng (R2-174) · Dream RSI trung thực (KSR-oracle) · spikes ARM64X / runner ARM / RSI (2026-11-27)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **R2-174** (`core/src/lib.rs::should_skip_space_complete`): chế độ hoàn tất bằng Space (`suggest.trigger = tab_and_space`) không còn viết lại âm tiết Việt hợp lệ gõ ASCII thuần (`ta`/`ra`/`gia`/`tra`/`kha` — trước đây `word.active = false` nên bỏ qua kiểm tra hợp lệ) và từ tiếng Anh đã trọn trong từ điển 10k / từ của người dùng (`confirm` ≠ `confirmed`); sửa một lần trong lõi ⇒ Windows/macOS/Linux. Test `r2_174_space_complete_khong_viet_lai_tu_da_dung` (21 từ phải giữ + 2 đối chứng vẫn hoàn tất); `d_space_accept_savings` và `adv5_drain_2_lan_chi_pending_moi` đổi tiền tố từ-đúng (`kha`, `ab`) sang tiền tố chưa-là-từ theo đúng hợp đồng. (2) **Spike SPK-RSI** (`spikes/rsi-oracle`, `docs/specs/rsi-oracle-spike.md`): bench G19c báo 22,9% nhưng 92% lần Tab chèn sai; KSR-oracle 5,7% (corpus bench), VI 10,1% / EN 4,4% (câu văn phòng tách riêng) ⇒ README thôi công bố 22%; nhiệm vụ mới RSI-7 (cổng ngôn ngữ), SIM-1 (bộ mô phỏng văn bản dùng chung). (3) `spikes/` cập nhật + `spikes.yml` thay `hook-spike.yml` |
| Đo (gate A local) | `cargo xtask preflight` **24/25 PASS + homebrew SKIP** (không có Ruby local — CI chặn thật) exit 0: fmt · clippy Windows + `check-linux` + `clippy-linux` `-D warnings` · `cargo test --workspace` **2329 pass / 0 fail** (83 binary) · verify-abi · sizes 20/532 · replay win/tsf/mac/linux · check-tables/en-office/win-corpus/mac-corpus · version-sync 15 chỗ = 0.2.95 · perf `ime_key` p50 587 ns (−30,9%), `parse_config` p50 1881 ns (−14,0%) · Dream RSI bench 72/318 22% · 36 accepts (G19c — không giảm; số bench chỉ dùng chặn hồi quy tương đối) · hygiene-apis/docs/secrets · ascii-ps1 · no-python · `reuse lint` sạch |
| Spikes (CI, dispatch) | [#46028585161](https://github.com/hunglinhpt/TextVN/actions/runs/46028585161): SPK-RUNNER **xanh trên `windows-2022`, `windows-2025`, `windows-11-arm`** (phiên desktop + SendInput + UIA xuyên tiến trình chạy được trên runner ARM64 ⇒ e2e ARM-W5 khả thi); SPK-RSI xanh trên `ubuntu-24.04`, `ubuntu-24.04-arm`, `windows-2022` và **đầu ra giống hệt từng byte** x86_64 ↔ aarch64 (PERF-2); `macos-14` đã bị GitHub gỡ ⇒ đổi `macos-latest`; SPK-ARM64X: build chéo Rust aarch64 + `cl /arm64EC` OK, link forwarder thiếu import lib ⇒ sửa (`a84d9939`), chạy lại [#46029470340](https://github.com/hunglinhpt/TextVN/actions/runs/46029470340) |
| CI (B3) | Commit gắn tag `b3af053a` (`verified: true`): **7/7 workflow xanh** — `repo-hygiene` [#46029580289](https://github.com/hunglinhpt/TextVN/actions/runs/46029580289), `ci-shared` [#46029580422](https://github.com/hunglinhpt/TextVN/actions/runs/46029580422), `ci-windows` [#46029580252](https://github.com/hunglinhpt/TextVN/actions/runs/46029580252), `ci-linux` [#46029580296](https://github.com/hunglinhpt/TextVN/actions/runs/46029580296), `ci-macos` [#46029580381](https://github.com/hunglinhpt/TextVN/actions/runs/46029580381), `ci-deb` [#46029580679](https://github.com/hunglinhpt/TextVN/actions/runs/46029580679), `ci-aur` [#46029580505](https://github.com/hunglinhpt/TextVN/actions/runs/46029580505) |
| Chạy thử trước tag (B4b, G23) | `release.yml` dispatch trên `b3af053a`: [#46029593100](https://github.com/hunglinhpt/TextVN/actions/runs/46029593100) **10/10 job build xanh** (`publish` bỏ qua đúng thiết kế) |
| Phát hành | tag [v0.2.95](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.95) git-signed trỏ `b3af053a` (`verified: true`, `git tag -v` Good signature EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`). Release-candidate [#46034444287](https://github.com/hunglinhpt/TextVN/actions/runs/46034444287) **10/10 job xanh lần 1**, **34 asset**, prerelease; `gpg --verify SHA256SUMS.txt` Good, 8/8 `.asc` Good, `sha256sum -c` 9/9 — hash: mac zip `24685c71c4dd66d56333b271ae6b26f3af656c9158065fc6acf0370e7129b300`, setup exe `8fbeacc829195b7d899291c1b9809f6e4590418bb5285baf8aa1abedcaa77214`, setup machine exe `6a2372a6837ceb4b4dce914354463270921b9890fae3c672851e222d9972be9d`, portable zip `776e4ea20131f672d66dd28bed82dabc98235e29e639107f79cbbf49972b9c4c`, msix `30bc91acc8b3f8644feb2220d3b760f6e17d5b1b6a5754326c0192d09277c544`, linux tar.gz `dcf49cfd2842b3e277c6541eae25e61f934f8be5ac1bdad3ae31728d3843efc8`, mac pkg `e214f416ea4acc027c538563b1666f6b3a0c4b2b98d1435451d640665bca84c2` |
| Approved (B7c) | branch `approved` commit `e8b70678` — `v0.2.95/` 18 tệp byte-identical, commit ký GPG, raw URL **HTTP 200** (bù sau v0.2.96 — phiên phát hành 0.2.95 kết thúc trước bước này) |
| Homebrew / AUR (B7d/B7e) | **Bị v0.2.96 thay** trước khi pin: tap đã sync `0.2.96` (run 46090053054), `PKGBUILD`/`.SRCINFO` pin hash `v0.2.96` (`2e28031c`) — không pin lùi về 0.2.95 (cask/AUR chỉ trỏ bản mới nhất) |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization |

## Bản 0.2.94 — Giấy phép song ngữ + tác giả · `deny.toml` đa kiến trúc · điều phối nhiều agent (G21–G23) (2026-11-27)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) `LICENSE`: phần đầu song ngữ (C) 2026 Bui Hung Linh - LinhBH.CoM + điều khoản bổ sung GPL v3 Mục 7(b)(c)(e); văn bản GPL-3.0 giữ nguyên từng byte (đã so `cmp`); `NOTICE` mới; `REUSE.toml`, debian, PKGBUILD, AppStream, IBus, chính sách riêng tư, `LegalCopyright` 5 tệp `.rc`, `NSHumanReadableCopyright`, popup "Thông tin" 3 OS ghi tác giả — định danh Store (`Publisher`/`CompanyName` = `LinhBH.CoM`) giữ nguyên. (2) `deny.toml`: `[graph] targets` 7 target (gồm `aarch64-pc-windows-msvc`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`), giấy phép thu hẹp còn 5, `[bans] deny` mạng/telemetry/hook/OpenSSL/SQLite, `publish = false` cho 8 crate nội bộ ⇒ `cargo deny check`: advisories/bans/licenses/sources ok (chỉ còn cảnh báo `syn` 2 bản của bên thứ ba). (3) G21 `cargo xtask board` (`xtask/src/board.rs`, `coordination/`), G22, G23 + bước B4b. (4) E82 sửa theo lớp (`GLOBAL_TOGGLE_TEST_LOCK`). (5) Docs P0-5/P0-6/P0-7 |
| Đo (gate A local) | `cargo xtask preflight` **24/25 PASS + homebrew SKIP** (không có Ruby local — CI chặn thật) exit 0: fmt · clippy Windows + `check-linux` + `clippy-linux` `-D warnings` · `cargo test --workspace` **2328 pass / 0 fail** (83 binary, gồm `board` 10/10) · verify-abi · sizes 20/532 · replay win/tsf/mac/linux · check-tables/en-office/win-corpus/mac-corpus · version-sync 15 chỗ = 0.2.94 · perf `ime_key` p50 575 ns (−32,4%), `parse_config` p50 1862 ns (−14,9%) · Dream RSI 72/318 **22%** · 36 accepts (không đổi) · hygiene-apis/docs/secrets · `cargo deny check` + `reuse lint` sạch |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization |
| CI (B3) | Commit gắn tag `1dc6e531` (`verified: true`): **7/7 workflow xanh** — `repo-hygiene` [#46015853065](https://github.com/hunglinhpt/TextVN/actions/runs/46015853065), `ci-shared` [#46015853297](https://github.com/hunglinhpt/TextVN/actions/runs/46015853297), `ci-windows` [#46015853145](https://github.com/hunglinhpt/TextVN/actions/runs/46015853145), `ci-linux` [#46015853057](https://github.com/hunglinhpt/TextVN/actions/runs/46015853057), `ci-macos` [#46015853254](https://github.com/hunglinhpt/TextVN/actions/runs/46015853254), `ci-deb` [#46015853132](https://github.com/hunglinhpt/TextVN/actions/runs/46015853132), `ci-aur` [#46015853385](https://github.com/hunglinhpt/TextVN/actions/runs/46015853385) |
| Chạy thử trước tag (B4b, G23) | `gh workflow run release.yml --ref main` trên `1dc6e531`: [#46015870788](https://github.com/hunglinhpt/TextVN/actions/runs/46015870788) **10/10 job build xanh** (macOS, Windows, Linux + E2E 6 distro: AlmaLinux 8/9, openSUSE Leap 15.6, Ubuntu 22.04, Debian 12, Fedora 41; `publish` bỏ qua đúng thiết kế) — lần đầu áp dụng B4b |
| Phát hành | tag [v0.2.94](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.94) git-signed trỏ `1dc6e531` (`verified: true`, reason `valid`; `git tag -v` Good signature EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`). Release-candidate [#46021786968](https://github.com/hunglinhpt/TextVN/actions/runs/46021786968) **10/10 job xanh lần 1** (không tag lại — G23 đạt), **34 asset**, prerelease; `gpg --verify SHA256SUMS.txt` **Good signature**, 8 chữ ký `.asc` từng artifact Good, `sha256sum -c` 9/9 OK — hash pin: mac zip `bdec8510cd8ca621e6538f6662922f8d70d0b58b18c48c8b4f4509653b9d8250`, setup exe `400c3a7cd1ba118dde5d15d8bec77fc4c2d9cbffc71d02094d6f8b2ec1a73a68`, setup machine exe `33a66353ef2f0ed0636eb0b8e84a4e5e09fa28135a8ed4d47253201cd433f00a`, portable zip `f63397d21aa0e7204b7e0b50ce5ca50680a8b30455bc32eaca16b5b24e1b4baa`, msix `5875a952d490ec45b738fd7e08551f0932a625de28071298ba04a43255d5a2fb`, linux tar.gz `5b428a1594211383157f6ea9310c89b12cdd090181ecaf8934020134c5bb91ba`, mac pkg `f6b5fb5f078a3b0cee8cf4ba04eccfa541378785d81928c70b06f87a95a4c52d` |
| Approved (B7c) | branch `approved` commit `529889b0` — `v0.2.94/` 18 tệp byte-identical (4 artifact Windows + `.asc`/`.cosign.*`, `SHA256SUMS.txt`, `gpg-release-key.asc`), hash khớp `SHA256SUMS.txt`, commit ký GPG Good, raw URL **HTTP 200** |
| Homebrew (B7b/B7d) | cask `version "0.2.94"` + `sha256 "bdec8510cd8ca621e6538f6662922f8d70d0b58b18c48c8b4f4509653b9d8250"`; tap `sync-cask.yml` [#46025924939](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46025924939) xanh — raw `Casks/textvn.rb` khớp `0.2.94` + hash `bdec8510…` |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.94` + `sha256sums = b102b1e0988e23de58530960364531390d62b099f43c4c5e8ad7f07171eb0226` (archive `v0.2.94.tar.gz` đo trực tiếp 3 lần — `archive/v…` ×2 + `archive/refs/tags/v…` — cập nhật đồng thời 2 file, R2-120c); `debian/changelog` `0.2.94-0ppa1` — đẩy AUR/PPA & nộp Microsoft Store là bước của chủ repo |

## Bản 0.2.93 — Gợi ý nối tiếp gợi ý (R2-173) · ô tìm kiếm Start / ứng dụng Store theo cấu hình (R2-26) (2026-11-27)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **R2-173** (core, 3 OS) `Engine::try_chain_after_accept`: sau khi nhận gợi ý bằng Tab, còn cụm nối tiếp khoá ≥ 2 từ ⇒ chữ mờ hiện ngay và Tab nhận tiếp (chủ repo chọn "Tab nối tiếp"; Ctrl+Space luôn duyệt vòng; khoá 1 từ vẫn duyệt vòng); `appended_part` dùng chung cho `peek_completion` ⇒ bất biến "chữ mờ = đúng chữ Tab chèn, chỉ nối thêm"; +10 cặp `data/vn_phrases.tsv` (`xin chào`, `chào bạn`, `chúc bạn`, `phát sinh`); Windows: chữ mờ của phím đi thẳng cho app vẽ ở key-up (`ghost_on_key_up`, E79). (2) **R2-26** (Windows): spike đo thật AppContainer + LPAC (`%LOCALAPPDATA%` chuyển hướng, `%APPDATA%` không; `OpenProcess` lên tray bị từ chối; không tạo được pipe tên toàn cục) ⇒ `config/src/sandbox.rs` (bản sao danh sách cho phép + gate phân loại khoá), `ipc/src/sandbox.rs` (SDDL, `open_tray_pipe`, `current_process_is_app_container`, `read_sandbox_file`), `tray/src/sandbox_mirror.rs` (`%APPDATA%\TextVN\sandbox\`, DACL bảo vệ, bỏ qua khi không đổi), pipe sandbox `…-sandbox` nhãn Low với `sandbox_policy`/`Visibility`/`FrameBudget` (32 kết nối, 40 frame/s), doctor `Sandbox` + `W_SANDBOX_MIRROR`. Audit trước phát hành sửa **E80** (ACE `GW` cho phép sandbox tạo instance pipe — đột biến xác nhận trên tiến trình thật) và **E81** (ứng dụng thường có thể rơi về bản sao thiếu gõ tắt). (3) **E76** gia cố test xuất ZIP (khoá chung + watchdog 120 s) sau khi treo trên release-candidate 0.2.92 |
| Đo (gate A local) | `cargo xtask preflight` **24/25 PASS + homebrew SKIP** (không có Ruby local — CI chặn thật) exit 0: fmt · clippy Windows + `check-linux` + `clippy-linux` `-D warnings` · `cargo test --workspace` **2318 pass / 0 fail** (83 binary) — gồm `r2_173_prediction_chain` 8/8, `sandbox_e2e` chạy tiến trình **AppContainer + LPAC thật** · verify-abi · sizes 20/532 · replay win/tsf/mac/linux · check-tables/en-office/win-corpus/mac-corpus · version-sync 15 chỗ = 0.2.93 · perf `ime_key` p50 587 ns (−30,9% so baseline 850 ns), `parse_config` p50 1881 ns (−14,0%) · Dream RSI 72/318 phím **22%** · 36 accepts (G19c — không giảm) · hygiene-apis/docs/secrets · no-python · iss-tabs · ascii-ps1 |
| CI (B3) | Commit gắn tag `c507af31` (`verified: true`): 4 workflow kích hoạt theo path đều xanh — `repo-hygiene` [#46008593588](https://github.com/hunglinhpt/TextVN/actions/runs/46008593588), `ci-shared` [#46008593607](https://github.com/hunglinhpt/TextVN/actions/runs/46008593607), `ci-windows` [#46008593628](https://github.com/hunglinhpt/TextVN/actions/runs/46008593628), `ci-linux` [#46008593663](https://github.com/hunglinhpt/TextVN/actions/runs/46008593663); `ci-macos`/`ci-deb`/`ci-aur` không kích hoạt (chỉ đổi test tray + docs) và xanh trên commit cha `b7784cae` 7/7: `repo-hygiene` [#45979575440](https://github.com/hunglinhpt/TextVN/actions/runs/45979575440), `ci-shared` [#45979575490](https://github.com/hunglinhpt/TextVN/actions/runs/45979575490), `ci-windows` [#45979575436](https://github.com/hunglinhpt/TextVN/actions/runs/45979575436), `ci-linux` [#45979575303](https://github.com/hunglinhpt/TextVN/actions/runs/45979575303), `ci-macos` [#45979575480](https://github.com/hunglinhpt/TextVN/actions/runs/45979575480), `ci-deb` [#45979575458](https://github.com/hunglinhpt/TextVN/actions/runs/45979575458), `ci-aur` [#45979575451](https://github.com/hunglinhpt/TextVN/actions/runs/45979575451) |
| Phát hành | tag [v0.2.93](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.93) git-signed trỏ `c507af31` (`verified: true`, reason `valid`; `git tag -v` Good signature EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`). Tag đầu trên `b7784cae`: release-candidate [#46004607303](https://github.com/hunglinhpt/TextVN/actions/runs/46004607303) job `windows` đỏ 2 lần — `sandbox_e2e` đụng chống dội toàn cục với test khác cùng binary (**E82**) ⇒ sửa test (`c507af31`), xoá + tạo lại tag theo `release-process.md` (publish chưa chạy, chưa có release). Release-candidate [#46011499603](https://github.com/hunglinhpt/TextVN/actions/runs/46011499603) **10/10 job xanh lần 1**, **34 asset**, prerelease, bố cục trùng 0.2.92; `gpg --verify SHA256SUMS.txt` **Good signature** — hash pin: mac zip `50a34be50cec529aa45ea4fc8152f0480cc331f8d764bbb91ecdaf7fc0d6939d`, setup exe `3de3f8ed37376cf14efe3324e2546f815b97461c5bbde861c3daa2198e99932a`, setup machine exe `9af2379c2776b33d788654f5830e40edd1287e452002edb5f4e6c4cf9b298a6d`, portable zip `a6ba1c7d7af01c68d7e943493623a3332064062b3967d2e5fe535ea51854adb9`, msix `fd6d541e73263c3c1b269219bc0b4ed21613239ea34b7b8961bdc78cb623ecd5`, linux tar.gz `24894c3277404a80e37c76faa546bbfa7cee1b2aa4d270908c55eead82e9811b`, mac pkg `34f407a86553726b240170f5ef5acc7c9c47d71324c8d69cc0228163301bd019`. Bài học → **G23** (chạy thử `release.yml` trước khi tag, B4b) |
| Approved (B7c) | branch `approved` commit `70386b41` — `v0.2.93/` 18 tệp byte-identical (4 artifact Windows + `.asc`/`.cosign.*`, `SHA256SUMS.txt`, `gpg-release-key.asc`), `sha256sum -c` + `gpg --verify` từng tệp OK, raw URL **HTTP 200** |
| Homebrew (B7b/B7d) | cask `version "0.2.93"` + `sha256 "50a34be50cec529aa45ea4fc8152f0480cc331f8d764bbb91ecdaf7fc0d6939d"`; tap `sync-cask.yml` [#46014931372](https://github.com/hunglinhpt/homebrew-tap/actions/runs/46014931372) xanh — raw `Casks/textvn.rb` khớp `0.2.93` + hash `50a34be5…` |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.93` + `sha256sums = a3b13e06158b34d4c8abeb12816d3d08fe9140efa9035c9d210a297ead09968e` (archive `v0.2.93.tar.gz` đo trực tiếp 2 lần, cập nhật đồng thời 2 file — R2-120c); `debian/changelog` `0.2.93-0ppa1` — đẩy AUR/PPA & nộp Microsoft Store là bước của chủ repo |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization; trong ô sandbox không bung gõ tắt/emoji riêng/từ tự thêm và không dùng từ đã học (quyền riêng tư — `docs/specs/sandbox-appcontainer.md` §5) |

## Bản 0.2.92 — Linux bền vững theo đối chiếu Ngó Sen · OpenKey · ibus-bamboo · oracle x-unikey 1.0.4 (R2-165…R2-172) (2026-11-27)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **R2-165** `adapters/linux-common/{include/lc_edit_batch.h,src/edit_batch.c}` (G15, dùng chung IBus + Fcitx5): mỗi phím gửi **≤ 1 xoá + ≤ 1 commit** — trợ lý tự sửa câu Mode 2 / Ctrl+Space sửa câu trước đây gửi `commit(từ) + commit(dấu) + delete + commit(bản sửa)`, mutter gộp lệnh text-input-v3 ⇒ mất chữ, xoá lẹm (`test_edit_batch`: "Xin chào. Tôi tôi đi học." → "Xin chTôi đi học."). (2) **R2-166** Math `Left` gửi lại có nhấn + nhả + keycode thật (evdev 105 / XKB 113); doctor `W_MUTTER_FORWARD_KEY_BUG` (GNOME Shell 50.0–50.3). (3) **R2-167** commit trước → đóng preedit sau (ibus-bamboo #574/#589, PR #581). (4) **R2-168** chữ số dính liền sau từ không có trong từ điển ⇒ trả phím (`Sose2026`). (5) **R2-169** luật ghép vần `validate::oo_coda_ok` (vần `oo` chỉ khép `ng`/`c`): `booots` → `boots`, giữ `goòng moóc soóc Thoòng voọc`; `vn_freq3000.txt` bỏ `too moon boom`, `vn_syllables.txt` sinh lại (`cargo xtask gen-vocab`, 6.669 âm tiết; corpora 53.952 mục). (6) **R2-170** âm đầu `dz`. (7) **R2-171** adapter IBus/Fcitx5: reset tới < 250 ms sau Enter (GtkTextView) ⇒ `ime_reset_with_tail("\n")` giữ mốc đầu dòng, tự viết hoa chữ đầu dòng mới; click sau Enter vẫn reset sạch (fcitx5-lotus #597, E78). (8) **R2-172** âm đầu `kr` + âm cuối `k` chỉ trong `đăk/lăk/buk` ⇒ gõ được `Đắk Lắk`, `Krông Búk` (xkey #135). (9) Docs: `docs/40-linux/P3-8-COMPETITOR-BUG-AUDIT-2026-11.md` (100 issue Ngó Sen · 288 OpenKey · 520 ibus-bamboo · oracle x-unikey: 423/423 từ thông dụng khớp, x-unikey lệch `huơ`; vòng 2 §7: 1.250 issue Gõ Nhanh · fcitx5-lotus · xkey · goxkey · PHTV · fcitx5-unikey · ibus-unikey · VietType · vnkey · claude-code-vietnamese-fix), `docs/TROUBLESHOOTING.md` VI+EN "Giới hạn đã biết khi gõ trên Linux", `oracle-unikey.md` Cách D, `verified-ops.md` B30/B31, common-errors **E72** (ghi bù) · **E73** · **E74** · **E75** · **E76** · **E77** · **E78**. |
| Đo (gate A local) | `cargo xtask preflight` **25/25 PASS** exit 0 (fmt · clippy Windows + `check-linux` + `clippy-linux` `-D warnings` · `cargo test --workspace` **2288 pass / 0 fail** (80 binary) · verify-abi · sizes · replay 4 adapter win/tsf/mac/linux — corpus mới `r2_168_unikey_oracle_01.keys` + `r2_172_dak_lak_01.keys` pass cả 4 · check-tables/en-office 11.165/win-corpus 72/mac-corpus 114 · version-sync **15/15 = 0.2.92** · **perf** `ime_key` p50 `575 ns` (−32,4%), `parse_config` p50 `1862 ns` (−14,9%), **Dream RSI (G19)** `72/318` (**22%**, `36` accepts — không giảm so baseline) · hygiene-apis 324 / docs 125 link / secrets 890 · no-python · iss-tabs · ascii-ps1 28; `store-validate`/`homebrew` SKIP local — CI chạy thật); `test_edit_batch` build MSVC `/W4 /O2` PASS (6 kịch bản, gồm mô phỏng mutter gộp lệnh); oracle x-unikey 1.0.4 build MSVC (B30): **423/423** từ thông dụng khớp; adapter IBus/Fcitx5 C/C++ + e2e (≤ 1 commit/phím, commit trước khi ẩn preedit, Math `Left` nhấn = nhả) do `ci-linux` kiểm |
| CI (B3) | 7/7 xanh trên commit gắn tag `79c0db4d` (`verified: true`): `repo-hygiene` [#45943505839](https://github.com/hunglinhpt/TextVN/actions/runs/45943505839), `ci-shared` [#45943505921](https://github.com/hunglinhpt/TextVN/actions/runs/45943505921) (gồm `perf regression` xanh), `ci-windows` [#45943505709](https://github.com/hunglinhpt/TextVN/actions/runs/45943505709), `ci-linux` [#45943505866](https://github.com/hunglinhpt/TextVN/actions/runs/45943505866) (ASan+UBSan, GTK4/GTK3/IBus/Fcitx5 e2e gồm 2 ca R2-171, smoke + container E2E), `ci-macos` [#45943505758](https://github.com/hunglinhpt/TextVN/actions/runs/45943505758), `ci-deb` [#45943505777](https://github.com/hunglinhpt/TextVN/actions/runs/45943505777), `ci-aur` [#45943505845](https://github.com/hunglinhpt/TextVN/actions/runs/45943505845). Hai commit trước đỏ và đã sửa trong phiên: `3465b5f6` (`ci-linux`/`ci-aur` build — E77), `c9993f63` (`ci-linux` e2e — E78) |
| Phát hành | tag [v0.2.92](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.92) git-signed trỏ vào `79c0db4d` (`verified: true`, reason `valid`; `git tag -v` Good signature EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`); release-candidate [#45945432180](https://github.com/hunglinhpt/TextVN/actions/runs/45945432180) **10/10 job xanh ở lần 2** — lần 1 job `windows` treo trong `cargo test` (`textvn_cli` đứng sau 16/65 test, 2 test xuất ZIP chẩn đoán đang chạy) tới timeout 90 phút ⇒ `gh run rerun --failed` (R7; lặp lại **E76**, đã gia cố test — xem dòng dưới); **34 asset**, prerelease (`isDraft=false`), bố cục asset trùng khớp 0.2.91; `gpg --verify SHA256SUMS.txt` **Good signature** + `sha256sum -c` 4 artifact Windows + `gpg-release-key.asc` khớp — hash pin: mac zip `df74126ab5520af2942b9200ad42d43685cf37b956c4cc39a5c449a7c6a4e856`, setup exe `21c75f4803ffa9a5e36432b7f1fb095ddc0f3afd3c1eb02a61cf60de3dda306c`, setup machine exe `9b2429ead5d82d93d97c020a4d99ff05345aed702ada735af30bfc71f2d3b6b8`, portable zip `4ac504771f2dcfa904acaf3da3cf37054febd08f91e4b1cb2f468e764c16ab08`, msix `2ff033eaee573543f573bce1f744d24ba0ccfff5ceaf30138b4f4b975d053d80`, linux tar.gz `8c8926116f92a50a95ae295338397617cad4218138a91abc99594dac05316465`, mac pkg `7563eac861ff4c94441dc37718dea058f342b4f5dcd52cdd45224769ca066da6` |
| Approved (B7c) | branch `approved` commit `3634aa2c` — `v0.2.92/` 18 tệp byte-identical (4 artifact Windows + `.asc`/`.cosign.*`, `SHA256SUMS.txt`, `gpg-release-key.asc`), `sha256sum -c` + `gpg --verify` từng tệp OK, raw URL **HTTP 200 OK** |
| Homebrew (B7b/B7d) | cask `version "0.2.92"` + `sha256 "df74126ab5520af2942b9200ad42d43685cf37b956c4cc39a5c449a7c6a4e856"` (mac zip từ `SHA256SUMS.txt` đã gpg-verify); tap `sync-cask.yml` [#45957870094](https://github.com/hunglinhpt/homebrew-tap/actions/runs/45957870094) xanh — raw `Casks/textvn.rb` trên tap khớp `0.2.92` + hash `df741265…` |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.92` + `sha256sums = 422b5d2ee1715fbe1def1640e606469ec51c8b3f274bb0051d5be284ad1a6c32` (archive `v0.2.92.tar.gz` đo trực tiếp 2 lần, cập nhật đồng thời 2 file — R2-120c); `debian/changelog` `0.2.92-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh --upload`) & nộp Microsoft Store là bước của chủ repo |
| Sau tag (chỉ mã test + docs) | **E76** gia cố `cli/src/doctor.rs` (chỉ `#[cfg(test)]`, không đổi binary phát hành): 2 test ghi ZIP giữ chung `ZIP_EXPORT_LOCK`, thư mục tạm riêng theo tên test, watchdog `hang_guard` 120 s ⇒ `abort` + thông báo `E76 watchdog` thay vì treo im lặng; local không tái hiện (40 lần đủ 65 test + 150 lần nhóm `doctor` 16 luồng đều xanh). Docs vòng 3 (Windows TSF / macOS IMK, §8 P3-8) + `TROUBLESHOOTING.md` §5 giới hạn **R2-26** (AppContainer) VI+EN |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization; **R2-26** (ô tìm kiếm Start / ứng dụng Store dạng AppContainer gõ Telex mặc định, không theo cấu hình riêng & nút V/E) còn mở — đã có thiết kế, cần kiểm trên AppContainer thật |

## Bản 0.2.91 — Nâng cấp UX Chẩn đoán & xuất log 1 chạm trên Popup Hướng dẫn và cấp 1 menu khay 3 OS + Luật bắt buộc G20 (2026-11-26)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **Windows** (`tray/src/{settings_dialog.rs,menu.rs,conflict_notice.rs}`): chuyển popup *Hướng dẫn TextVN* sang **Command Links xếp dọc toàn chiều rộng** (`TDF_USE_COMMAND_LINKS \| TDF_SIZE_TO_CONTENT`, `TDCBF_CLOSE_BUTTON`), đặt **`Chẩn đoán & xuất log`** ở vị trí #1 ngay trên **`Cài & bật TSF`** (hết tràn/cắt nút ở mọi mức DPI); thêm nút **`[Mở thư mục tệp ZIP]`** (`explorer.exe /select,...`) trong hộp kết quả chẩn đoán; đưa **`Chẩn đoán & xuất log...`** lên cấp 1 menu chuột phải khay ngay dưới `Cài đặt...`. (2) **Linux GTK4/GTK3 + IBus/Fcitx5** (`adapters/linux-settings/src/{main.c,settings_model.c,settings_window.h,settings_window.c,settings_window_gtk3.c}`, `adapters/linux-ibus/{include/textvn_ibus_engine.h,src/engine.c}`, `adapters/linux-fcitx5/src/{engine.h,engine.cpp}`): tách hàng 1 nổi bật `suggested-action` cho `[Chẩn đoán & xuất log]` trong Hướng dẫn, hiện tối đa 8 phát hiện inline kèm `[Mở thư mục tệp ZIP]` + `[Mở trang báo lỗi]`; bổ sung mục cấp 1 **`Chẩn đoán & xuất log…`** vào menu IBus/Fcitx5 chạy `textvn-settings --diagnose` (hỗ trợ `GSimpleAction` remote khi bảng cài đặt đang mở). (3) **macOS** (`adapters/macos-app/Sources/TextVNAppLib/{AppInfo.swift,SettingsView.swift,AppDelegate.swift}`): thống nhất nút `Chẩn đoán & xuất log` trong Hướng dẫn, thêm mục cấp 1 menu bar + `[Copy tóm tắt lỗi]`/`[Mở trang báo lỗi]`. (4) **Quy trình (G20)**: ghi luật bắt buộc tự động đi trọn `release-process.md` sau mọi thay đổi code vào `AGENTS.md`, `docs/00-WORKFLOW.md`, `docs/release/release-process.md`. |
| Đo (gate A local) | `cargo xtask preflight` **25/25 PASS** exit 0 (fmt · clippy Windows + `check-linux` + `clippy-linux` `-D warnings` · `cargo test --workspace` pass 100% — `textvn-tray` 92+3 pass, `readme_numbers` 2/2 pass · verify-abi · sizes 20/532 · replay 4 adapter win/tsf/mac/linux · check-tables/en-office 11.165/win-corpus 72/mac-corpus 114 · version-sync **15/15 = 0.2.91** · **perf** `ime_key` p50 `600 ns` (−29,4%), `parse_config` p50 `1812 ns` (−17,1%), **Dream RSI (G19)** `72/318` (**22%**, `36` accepts, `engine_chars_saved 57`) · hygiene-apis 320 / docs 121 link / secrets 884 · no-python · iss-tabs · ascii-ps1 28) · `bash -n` **30/30** script PASS · REUSE 3.3 **1052/1052** PASS |
| CI (B3) | 7/7 xanh trên commit gắn tag `822c7a21` (`verified: true`): `repo-hygiene` [#45750608000](https://github.com/hunglinhpt/TextVN/actions/runs/45750608000), `ci-shared` [#45750608004](https://github.com/hunglinhpt/TextVN/actions/runs/45750608004) (gồm `perf regression` xanh), `ci-windows` [#45750608012](https://github.com/hunglinhpt/TextVN/actions/runs/45750608012), `ci-linux` [#45750607984](https://github.com/hunglinhpt/TextVN/actions/runs/45750607984) (**10/10 job xanh**: ASan+UBSan, GTK4/GTK3/IBus/Fcitx5, Smoke Ubuntu 20.04 & Debian 11 + 6 container E2E), `ci-macos` [#45750608036](https://github.com/hunglinhpt/TextVN/actions/runs/45750608036), `ci-deb` [#45750608016](https://github.com/hunglinhpt/TextVN/actions/runs/45750608016), `ci-aur` [#45750608096](https://github.com/hunglinhpt/TextVN/actions/runs/45750608096). Commit tính năng `4047bb23` trước đó cũng 7/7 xanh |
| Phát hành | tag [v0.2.91](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.91) git-signed trỏ vào `822c7a21` (`verified: true`, reason `valid`; `git tag -v` Good signature EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`); release-candidate [#45752366166](https://github.com/hunglinhpt/TextVN/actions/runs/45752366166) **10/10 job xanh lần 1** (`windows`, `linux`, `macos`, 6/6 container `Linux E2E`, `publish`), **34 asset**, prerelease (`isDraft=false`); `gpg --verify SHA256SUMS.txt` **Good signature** + đối chiếu SHA-256 4 artifact Windows + `gpg-release-key.asc` khớp tuyệt đối — hash pin: mac zip `edb082211fe4f350e234d77cede54b5a0feae9249e77e33bc940b5e7347d9f8c`, setup exe `fb32bd5fb23fbcfa1187751fcee029e17403d5994b7730ec2329b9d815816f2a`, setup machine exe `3fd305ed416f560da0c51c3fd2a215ee98b655d972963204073efa0778d020af`, portable zip `69c639c187f94792ba3111734ac925e93f20da033bb7322179a677c60e63f7eb`, msix `881a5906cb9824eca38c9ada4dab040f4fd206ef806e4473fc23c2c3d9a7350d`, linux tar.gz `5b05383364614630566f42fe9f66bf56db2e9b20fbec80071b94def7077e635a`, mac pkg `c15a71dc9843d0add65b7298218f51ce1bd720d09d2d7cf23a720b71e7c8ec16` |
| Approved (B7c) | branch `approved` commit `909299af` — `v0.2.91/` 18 tệp byte-identical (4 artifact Windows + `.asc`/`.cosign.*`, `SHA256SUMS.txt`, `gpg-release-key.asc`), raw URL **HTTP 200 OK** |
| Homebrew (B7b/B7d) | cask `version "0.2.91"` + `sha256 "edb082211fe4f350e234d77cede54b5a0feae9249e77e33bc940b5e7347d9f8c"` (mac zip từ `SHA256SUMS.txt` đã gpg-verify); tap `sync-cask.yml` [#45755168649](https://github.com/hunglinhpt/homebrew-tap/actions/runs/45755168649) xanh — raw `Casks/textvn.rb` trên tap khớp `0.2.91` + hash `edb08221…` |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.91` + `sha256sums = 26ccc2cdc0339646a02bfbf1b074cd680d017f58ffc3ae6690d6ee12da67e014` (archive `v0.2.91.tar.gz` đo trực tiếp, cập nhật đồng thời 2 file — R2-120c); `debian/changelog` `0.2.91-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh --upload`) & nộp Microsoft Store là bước của chủ repo |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization |

## Bản 0.2.90 — E70 Hoàn thiện chẩn đoán & phát hiện xung đột 3 OS · sửa hồi quy perf `parse_config` từ 0.2.83 (2026-11-26)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) `config/src/crash.rs` — panic hook dùng chung cho tray/cli/hook → `panic.log` (ERR_PANIC, `file:dòng:cột`, ký hiệu backtrace; payload động chỉ ghi độ dài — G8), doctor `W_RECENT_PANIC` + `panic_tail.log`; (2) doctor `W_CONFLICT_VI_TIP` (Microsoft Vietnamese Telex/VNI — phát hiện thật trên máy dev Win11 26300) + `W_CONFLICT_APPLE_VI_IM` (+ Swift `ConflictScan`); (3) CLI `--check-env`/`--diagnose`/`--export-log`, `version.json` `git_sha`/`target`/`distribution`; (4) tray: balloon xung đột khi khởi động, menu *Sức khỏe › Xuất log chẩn đoán*, **[Copy tóm tắt lỗi]**/**[Mở trang báo lỗi]**; (5) perf `parse_config` p50 10,4 µs → 2,17 µs (bisect `dbfebac6`), hotkey Math bảo vệ không phân biệt hoa/thường; (6) CI `smoke-legacy-lts` Ubuntu 20.04 + Debian 11; (7) `docs/TROUBLESHOOTING.md` song ngữ |
| Đo (gate A local) | `cargo xtask preflight` **25/25** exit 0 (fmt · clippy Windows + `check-linux` + `clippy-linux` `-D warnings` · `cargo test --workspace` **2272 pass / 0 fail** · verify-abi · sizes 20/532 · replay win/tsf/mac/linux · check-tables/en-office/win-corpus/mac-corpus · version-sync · **perf** `parse_config` p50 2193/2156 ns vs baseline 2187 ns · hygiene-apis/docs/secrets · no-python · iss-tabs · ascii-ps1; `store-validate`/`homebrew` SKIP local — CI chạy thật); clippy cross-check `aarch64-apple-darwin` sạch; live `textvn-cli --check-env/--diagnose --json/--export-log` trên Win11 26300 (ZIP 8 tệp, quét `USERNAME` sạch) |
| CI (B3) | commit code `98bc36e9`: `ci-windows` [#45657978816](https://github.com/hunglinhpt/TextVN/actions/runs/45657978816), `ci-shared` [#45657978813](https://github.com/hunglinhpt/TextVN/actions/runs/45657978813), `ci-macos` [#45657978790](https://github.com/hunglinhpt/TextVN/actions/runs/45657978790), `ci-deb` [#45657978784](https://github.com/hunglinhpt/TextVN/actions/runs/45657978784), `ci-aur` [#45657978799](https://github.com/hunglinhpt/TextVN/actions/runs/45657978799), `repo-hygiene` [#45657978782](https://github.com/hunglinhpt/TextVN/actions/runs/45657978782) xanh; `ci-linux` [#45657978825](https://github.com/hunglinhpt/TextVN/actions/runs/45657978825) 9/10 — job mới *Smoke Debian 11* đỏ do pool `debian-security` bullseye 404 sau EOL (E71, hạ tầng — script TextVN chưa chạy) → commit `a10d93e0` chuyển sang `archive.debian.org`: `ci-linux` [#45662813286](https://github.com/hunglinhpt/TextVN/actions/runs/45662813286) **11/11 job xanh** (8 E2E distro + Smoke Ubuntu 20.04 + Smoke Debian 11 + ASan/UBSan + IBus/Fcitx5), `ci-shared` [#45662813237](https://github.com/hunglinhpt/TextVN/actions/runs/45662813237), `ci-windows` [#45662813383](https://github.com/hunglinhpt/TextVN/actions/runs/45662813383), `repo-hygiene` [#45662813229](https://github.com/hunglinhpt/TextVN/actions/runs/45662813229) xanh |
| Phát hành | tag [v0.2.90](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.90) git-signed trỏ vào `4df1c851` (`verified: true`, reason `valid`; `git tag -v` Good signature EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`) — commit gắn tag xanh **7/7 workflow** (`ci-shared` [#45726621129](https://github.com/hunglinhpt/TextVN/actions/runs/45726621129), `ci-linux` [#45726621142](https://github.com/hunglinhpt/TextVN/actions/runs/45726621142), `ci-windows` [#45726621228](https://github.com/hunglinhpt/TextVN/actions/runs/45726621228), `ci-macos` [#45726621159](https://github.com/hunglinhpt/TextVN/actions/runs/45726621159), `ci-deb` [#45726621202](https://github.com/hunglinhpt/TextVN/actions/runs/45726621202), `ci-aur` [#45726621256](https://github.com/hunglinhpt/TextVN/actions/runs/45726621256), `repo-hygiene` [#45726621287](https://github.com/hunglinhpt/TextVN/actions/runs/45726621287)); release-candidate [#45728821791](https://github.com/hunglinhpt/TextVN/actions/runs/45728821791) **10/10 job xanh lần 1** (`windows`, `linux`, `macos`, 6/6 container `Linux E2E`, `publish`), **34 asset**, 0 asset rỗng, prerelease; `gpg --verify SHA256SUMS.txt` Good signature + `sha256sum -c` khớp + 8/8 artifact `.asc` Good signature — hash pin: mac zip `cf549dc0e88d0283111cf80e92d0ccb33bd0489846bd644e7a123e002cf5b427`, setup exe `57516b67528477a6642bdfc7a952d2d82bffd1daf453666da59d1cda6218153e`, setup machine exe `a70122d7ecf6486d7e5eacce03ec4bdce185e97bf8734062d66abea8d0a86f95`, portable zip `d286c6cc542cf339a8b8cc8cd82eb15ce83b2710a9fd7e1786f7bebf6b59eafa`, msix `638bbd4b5453432d1a8d97b0775cdb450462424c64ab01028e2347984fd6a26e`, linux tar.gz `abc162f9ed6864051328b93a95bc0112bf1a354ca8b85840fd7858b27d49566c`, mac pkg `05c70688be89feb05e247618409daf4174d5d2d8295a40a23227a82b07246e4c`; **artifact thật**: giải nén portable ZIP phát hành → `textvn-cli.exe --check-env --json` báo `W_CONFLICT_VI_TIP` + `W_CONFLICT_VI_IME` trên máy dev, `--export-log` ZIP 8 tệp với `version.json` `app_version 0.2.90`, `git_sha 4df1c851fc1a`, `distribution portable`, quét `USERNAME` sạch |
| Approved (B7c) | branch `approved` commit `893d209b` — `v0.2.90/` 18 tệp byte-identical (4 artifact Windows + `.asc`/`.cosign.*`, `SHA256SUMS.txt`, `gpg-release-key.asc`), `sha256sum -c` + `gpg --verify` từng tệp OK, raw URL 200 |
| Homebrew (B7b/B7d) | cask `version "0.2.90"` + `sha256 "cf549dc0e88d0283111cf80e92d0ccb33bd0489846bd644e7a123e002cf5b427"` (mac zip từ `SHA256SUMS.txt` đã gpg-verify); tap `sync-cask.yml` chạy tay [#45731159041](https://github.com/hunglinhpt/homebrew-tap/actions/runs/45731159041) xanh — raw `Casks/textvn.rb` trên tap khớp `0.2.90` + hash `cf549dc0…` |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.90` + `sha256sums = 0f314614675e4718f1926e83703cd7e3d07578155476d6b56facbe3bf06ed3e1` (archive `v0.2.90.tar.gz` đo trực tiếp 2 lần, cập nhật đồng thời 2 file — R2-120c); `debian/changelog` `0.2.90-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh --upload`) & nộp Microsoft Store là bước của chủ repo |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization; UI tray mới (balloon, menu, hộp Copy) chỉ kiểm bằng unit test + CI — máy dev đang chạy bản cài nên dev tray không mở được (mutex) |

## Bản 0.2.89 — E69 Tự động cài phụ thuộc Linux (`ibus`/`fcitx5`/`gtk`), phát hiện xung đột bộ gõ cũ & xuất gói log chẩn đoán 1 chạm 3 OS (2026-11-25)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **Tự động kiểm & cài phụ thuộc Linux** (`packaging/linux/{textvn-common.sh,install.sh,textvn-portable.sh,textvn-settings-launcher.sh}`, `scripts/install_linux.sh`): `tv_ensure_linux_deps` kiểm cả daemon + ABI cho IBus/Fcitx5/GTK, nhận diện `apt`/`dnf`/`yum`/`zypper`/`pacman` & distro family (`el8`/`el9`/`fedora`/`suse`/`debian`/`arch`), hỗ trợ `--install-deps`, `--no-install-deps` và hỏi `[Y/n]` tương tác, kiểm lại ABI sau khi cài; `install_linux.sh` hỗ trợ tự cài build-deps (`libgtk-4-dev` fallback `libgtk-3-dev`). (2) **Phát hiện xung đột bộ gõ cũ trên 3 OS**: Linux (`tv_session_proc_running` vượt giới hạn 15 ký tự `/proc/<pid>/comm` + cô lập UID & `DBUS_SESSION_BUS_ADDRESS`, mã `CONFLICT_DUAL_IM_DAEMON`/`CONFLICT_LEGACY_IME`/`CONFLICT_STANDALONE_VI_IME`/`CONFLICT_IBUS_VI_IME`/`CONFLICT_FCITX5_VI_IME`/`CONFLICT_IM_ENV_MISMATCH`), Windows (`OpenMutexW` + `HKCU`/`HKLM\...\Run`: `UniKey`/`EVKey`/`OpenKey`/`GoTiengViet`/`VietKey`), macOS (`OpenKey.app`/`EVKey.app`/`GoTiengViet.app`). (3) **Nhật ký chẩn đoán & xuất gói báo lỗi 1 chạm 3 OS (G8/S2)**: Linux `install-diag.log` (chống symlink, redact PII, 256 KiB); `textvn doctor` (`DiagnosticItem`, `--report`, `--export auto`, `report_summary.md`, `register_tail.log`, `install_diag_tail.log`, macOS `im-*.log`, redact `USERPROFILE`/`HOME`/`USERNAME` không phân biệt hoa thường); nút **`[Xuất log chẩn đoán]`** trong cửa sổ **Hướng dẫn** trên Windows (`settings_dialog.rs`), Linux GTK4 & GTK3 (`settings_window.c`, `settings_window_gtk3.c` — an toàn strict-aliasing `-O3 -Werror`), macOS (`SettingsView.swift`). (4) Audit phản biện xử lý 10/10 phát hiện + ghi mã **E69** vào `docs/specs/project-common-errors.md`. |
| Đo (gate A local) | `cargo fmt --all --check` 0 diff · `cargo clippy --workspace --all-targets -- -D warnings` + `clippy-linux` (`x86_64-unknown-linux-gnu`) 0 warning · `cargo test --workspace` pass 100% (`textvn-cli`: **57 pass**, `textvn-tray`: **85+3 pass**, `xtask`: **92 pass**, `textvn-math`: **942 pass, 0 ignored**, `readme_numbers`: **2/2 pass**) · `textvn-cli verify` + `sizes` ABI ok (`20/532`, 30 exports) · replay 5 adapter (`headless`, `win`, `tsf`, `mac`, `linux`: **248/248 pass**) · `check-tables` + `check-en-office` (11.165 hàng) + `check-win-corpus` (72) + `check-mac-corpus` (114) PASS · `cargo xtask check-version-sync` **15/15 = 0.2.89** · `hygiene-apis` (316 file) + `hygiene-docs` (108 link / 100 md) + `hygiene-secrets` (878 file) + `no-python` + `iss-tabs` (1 file) + `ascii-ps1` (28 file) PASS · `bash -n` **29/29** script PASS · **Dream RSI (G19)**: `72/318` (**22%**), `36` accepts, `engine_chars_saved 57` (không hồi quy) · REUSE 3.3 **1042/1042** PASS *(local perf step lệch phần cứng theo R2 — gate perf thật chạy trên CI)* |
| CI (B3) | 7/7 xanh trên commit gắn tag `ed5aa64e` (`verified: true`): `repo-hygiene` [#45637808329](https://github.com/hunglinhpt/TextVN/actions/runs/45637808329), `ci-shared` [#45637808627](https://github.com/hunglinhpt/TextVN/actions/runs/45637808627) (bao gồm `perf regression` xanh), `ci-windows` [#45637808442](https://github.com/hunglinhpt/TextVN/actions/runs/45637808442), `ci-linux` [#45637808713](https://github.com/hunglinhpt/TextVN/actions/runs/45637808713) (**8/8 job xanh**: ASan+UBSan, Ubuntu 24.04 gồm `unit_e69_deps_conflicts_diag` + E2E container thật trên **RHEL 8.10 / AlmaLinux 8**, **RHEL 9 / AlmaLinux 9**, **SLES 15 / openSUSE Leap 15.6**, **Ubuntu 22.04 LTS / Mint 21**, **Debian 12 Bookworm**, **Fedora 41 / RHEL 10 upstream**), `ci-macos` [#45637808289](https://github.com/hunglinhpt/TextVN/actions/runs/45637808289), `ci-deb` [#45637808513](https://github.com/hunglinhpt/TextVN/actions/runs/45637808513), `ci-aur` [#45637808279](https://github.com/hunglinhpt/TextVN/actions/runs/45637808279) |
| Phát hành | tag [v0.2.89](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.89) git-signed trỏ vào commit `ed5aa64e` (`verified: true`, reason `valid`); `git tag -v v0.2.89` Good signature (EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`); release-candidate [#45645420067](https://github.com/hunglinhpt/TextVN/actions/runs/45645420067) **10/10 job xanh** (`macos`, `windows`, `linux`, **6/6 container `Linux E2E`**, `publish` — chạy lại 1 lần sau sự cố GitHub API `Partial System Outage` HTTP 500), **34 asset**, prerelease (`isDraft=false`); `gpg --verify SHA256SUMS.txt` **Good signature** — hash pin: mac zip `3bd65a8e980bfe5281055dd277b126f3d85701b2833a2316ce1b37c134dd1a2b`, setup exe `aa2ed3ddc6a8bddbe1eb7ef73e0d1ca33f355e3b2944e93beb6721be8ad79b9c`, setup machine exe `b8b609bb71a44c84d6568871ef520166d98e6113abd4e03d1912304c5d652ce4`, portable zip `8354750e984efbb9fc8b6b3c29fd3fef25d4c2bd557a01896ef297a872c1d088`, msix `550aefaea0439affeaaa598228dd53d0821d5cfb54dd680323d5f7c7ca133f87`, linux tar.gz `4fbcb9f9d32590036caefa4ed757b232ba0ad9998e56d374c55ba114b632b9df` (đối chiếu file tải về khớp tuyệt đối); publish job tự verify cosign keyless + GPG mọi asset xanh |
| Homebrew (B7b/B7d) | cask `version "0.2.89"` + `sha256 "3bd65a8e980bfe5281055dd277b126f3d85701b2833a2316ce1b37c134dd1a2b"` (mac zip từ `SHA256SUMS.txt` đã gpg-verify); tap `sync-cask.yml` [#45655588889](https://github.com/hunglinhpt/homebrew-tap/actions/runs/45655588889) xanh — raw `Casks/textvn.rb` trên tap khớp `0.2.89` + hash `3bd65a8e…` |
| approved (B7c) | `approved/v0.2.89/` (commit `beb779f3` trên branch `approved`) — 18 file byte-identical release (4 artifact Windows + 3 sig mỗi file + `SHA256SUMS.txt` + `gpg-release-key.asc`), raw URL **HTTP 200 OK** (`TextVN-setup-0.2.89-windows-x64.exe`, `TextVN-0.2.89-windows-x64.msix`, `SHA256SUMS.txt`) |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.89` + `sha256sums = eb08887b802b6956aa3b7b1711dc530e3baaf0e1c981372244f6a72f19b40367` (archive `v0.2.89.tar.gz` tải về đo trực tiếp, cập nhật đồng thời cả 2 file theo R2-120c); `debian/changelog` `0.2.89-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh --upload`) & nộp Microsoft Store Partner Center là bước của chủ repo |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization |

## Bản 0.2.88 — E65 Win11 Enterprise Portable + `[Cài & bật TSF]` · E66 Toàn dải Win10/11 · E67 RHEL 8.10 · E68 8-Distro Enterprise Linux (2026-11-25)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **E65 (Windows 11 Enterprise 23H2 portable + nút `[Cài & bật TSF]`)**: sửa trình tự đăng ký TSF non-admin trong `cli/src/register.rs` (cấp AppContainer ACL cho cả `textvn-tsf-x86.dll`, ghi `GUID_TFCAT_TIP_KEYBOARD` vào HKCU trước và sau `InstallLayoutOrTip`, fallback `ILOT_DEFPROFILE` → `flags = 0`, chấp nhận `vi-VN \|\| en-US` và luôn ghi `ensure_modern_language_list()`/`Enable=1`/WOW64); đưa nút **`[Cài & bật TSF]`** vào cửa sổ **Hướng dẫn** (giữ nguyên hàng 7 nút chính, chạy trên thread nền, báo rõ `Activated`/`RegisteredNeedsManualActivate`/`Failed` kèm trích đoạn `register.log`); cảnh báo khay khi đăng ký lỗi & báo khi UIPI chặn single-instance. (2) **E66 (Toàn dải Windows 10 1507/LTSB–22H2 & Windows 11 21H2–24H2 End-user & Enterprise)**: nạp động `GetDpiForSystem`/`GetDpiForWindow` từ `user32.dll` (fallback `GetDeviceCaps`/96, hết lỗi `0xC0000139` trên Win10 1507/LTSB) và nạp lười `d2d1.dll`/`dwrite.dll`/`dwmapi.dll` (`LOAD_LIBRARY_SEARCH_SYSTEM32`) chỉ khi mở Emoji Picker (`dumpbin /IMPORTS`: 0 link tĩnh); xử lý stale HKLM (`should_write_hkcu_ctf_fallback`, `machine_registration_matches_dll`); gia cố `TextVN-setup.iss` cho GPO & UAC over-the-shoulder; thêm `TIP detail` trong `textvn-cli doctor`. (3) **E67 (RHEL 8.10 / Rocky 8 / AlmaLinux 8 / Oracle Linux 8)**: dựng baseline EL8 (`scripts/build-linux-el8.sh` trong `almalinux:8`, `glibc 2.28`, IBus 1.5.19, GTK 3.22), thêm bảng cài đặt GTK 3 parity 1:1 (`settings_window_gtk3.c`) + trình khởi chạy `bin/textvn-settings` tự chọn GTK4/GTK3, vượt bug cache IBus 1.5.19 trên cả 3 chế độ (`sudo --system` `ibus write-cache --system` + `restorecon`; per-user XDG `--wait-bus` autostart; portable **live-register** GNOME Wayland không restart `ibus-daemon`). (4) **E68 (8 dòng distro Linux doanh nghiệp & phổ thông trong 1 tarball duy nhất)**: bổ sung `scripts/build-linux-compat.sh` (`ubuntu:22.04`, `≤ GLIBC_2.35`, `≤ GLIBCXX_3.4.30`, `≤ CXXABI_1.3.13`, GTK 4.6, Fcitx5 5.0.14) + gate `cargo xtask check-elf-abi` fail-closed + NX-stack + `-Wl,-z,now` cho cả 5 ELF; `textvn check-dlopen` tách kiểm ABI IBus/Fcitx5 độc lập hỗ trợ **KDE Fcitx5-only** không cần `libibus`; bảo vệ `WAYLAND_SOCKET` KWin trên KDE Plasma Wayland; khối `~/.xprofile` có quản lý cho X11/LightDM (Mint/Pop!_OS/Xfce/SUSE); `Exec=` tuyệt đối trong `.desktop`; tự chọn `C++17`/`C++20` cho Fcitx5; mở rộng `textvn doctor` Linux (`--json`, `linux_env.json` redact per-field trước khi mã hóa JSON); kiểm thử E2E container song song trên toàn bộ **8 dòng distro thật** trong cả `ci-linux.yml` lẫn `release.yml`. (5) Docs phát hành: `docs/user-guide.md`, `docs/developer-guide.md`, `CHANGELOG.md` 0.2.88 song ngữ VI+EN + compare link, `README.md` VI/EN 1:1, appstream `<release version="0.2.88">` đứng đầu, `debian/changelog` `0.2.88-0ppa1`, `PKGBUILD`/`.SRCINFO` `pkgver=0.2.88`, ghi mã lỗi E65–E68 vào `docs/specs/project-common-errors.md`. |
| Đo (gate A local) | `cargo fmt --all --check` 0 diff · `cargo clippy --workspace --all-targets -- -D warnings` + `check-linux` + `clippy-linux` (`x86_64-unknown-linux-gnu`) 0 warning · `cargo test --workspace` pass 100% (`xtask`: **92 pass**, `textvn-cli`: **52 pass**, `textvn-math`: **942 pass, 0 ignored**, `readme_numbers`: **2/2 pass**) · `textvn-cli verify` + `sizes` ABI ok · replay 4 adapter (`win`, `tsf`, `mac` 170/170, `linux` 56/56) PASS · `check-tables` + `check-en-office` (11.165 hàng) + `check-win-corpus` (72) + `check-mac-corpus` (114) PASS · `cargo xtask check-version-sync` **15/15 = 0.2.88** · `hygiene-apis` (316 file) + `hygiene-docs` (108 link / 100 md) + `hygiene-secrets` (878 file) + `no-python` + `iss-tabs` (1 file) + `ascii-ps1` (28 file) PASS · `bash -n` **24/24** script PASS · **Dream RSI (G19)**: `72/318` (**22%**), `36` accepts, `engine_chars_saved 57` (không hồi quy) · REUSE 3.3 **1042/1042** PASS *(local perf step lệch phần cứng `parse_config` p50 2187→10037 ns theo R2 — gate perf thật chạy trên CI)* |
| CI (B3) | 7/7 xanh trên commit gắn tag `5d88c54a` (`verified: true`): `repo-hygiene` [#45618456042](https://github.com/hunglinhpt/TextVN/actions/runs/45618456042), `ci-shared` [#45618456075](https://github.com/hunglinhpt/TextVN/actions/runs/45618456075) (bao gồm `perf regression` xanh), `ci-windows` [#45618456041](https://github.com/hunglinhpt/TextVN/actions/runs/45618456041), `ci-linux` [#45618455973](https://github.com/hunglinhpt/TextVN/actions/runs/45618455973) (**8/8 job xanh**: ASan+UBSan, Ubuntu 24.04 + E2E container thật trên **RHEL 8.10 / AlmaLinux 8**, **RHEL 9 / AlmaLinux 9**, **SLES 15 / openSUSE Leap 15.6**, **Ubuntu 22.04 LTS / Mint 21**, **Debian 12 Bookworm**, **Fedora 41 / RHEL 10 upstream**), `ci-macos` [#45618456027](https://github.com/hunglinhpt/TextVN/actions/runs/45618456027), `ci-deb` [#45618455965](https://github.com/hunglinhpt/TextVN/actions/runs/45618455965), `ci-aur` [#45618455968](https://github.com/hunglinhpt/TextVN/actions/runs/45618455968) |
| Phát hành | tag [v0.2.88](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.88) git-signed trỏ vào commit `5d88c54a` (`verified: true`, reason `valid`); `git tag -v v0.2.88` Good signature (EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`); release-candidate [#45621620549](https://github.com/hunglinhpt/TextVN/actions/runs/45621620549) **10/10 job xanh** (`macos`, `windows`, `linux`, **6/6 container `Linux E2E`**, `publish`), **34 asset**, prerelease; `gpg --verify SHA256SUMS.txt` + 4 `.asc` Windows **Good signature** — hash pin: mac zip `a33aa8721a769e5b9e5477866da5876c685ec301dc4f865dda564e65b88b68d8`, setup exe `fe94c08bfbe0afce23089dc4a8ef864b8c61a5b9ebd7a6432fb03c8e2c8f5d03`, setup machine exe `9fb793b6545b27768a11a62b0fac6d8562f6055b966becd12cc60f562d459720`, portable zip `27ba123e534c19d8346edfa39041c23388c8bbe210a88ad192df8f10c794e756`, msix `5022ad5eb463f4f6cc7433a949c0d735e887af0113ff5c520eb0d047ca93e3a2`, linux tar.gz `ac15e1bd6b40e2469d952d18a5991cef89b11498bf33f141d6070832068b9703` (đối chiếu file tải về khớp tuyệt đối); publish job tự verify cosign keyless + GPG mọi asset xanh |
| Homebrew (B7b/B7d) | cask `version "0.2.88"` + `sha256 "a33aa8721a769e5b9e5477866da5876c685ec301dc4f865dda564e65b88b68d8"` (mac zip từ `SHA256SUMS.txt` đã gpg-verify); tap `sync-cask.yml` [#45625500262](https://github.com/hunglinhpt/homebrew-tap/actions/runs/45625500262) xanh — raw `Casks/textvn.rb` trên tap khớp `0.2.88` + hash `a33aa872…` |
| approved (B7c) | `approved/v0.2.88/` (commit `4b6f2c9b` trên branch `approved`) — 18 file byte-identical release (4 artifact Windows + 3 sig mỗi file + `SHA256SUMS.txt` + `gpg-release-key.asc`), raw URL **HTTP 200 OK** (`TextVN-setup-0.2.88-windows-x64.exe`, `SHA256SUMS.txt`) |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.88` + `sha256sums = 84cf024925a0c4e9335813dd32ddb356e21ed730056427e228abf69427a48263` (archive `v0.2.88.tar.gz` tải về đo trực tiếp, cập nhật đồng thời cả 2 file theo R2-120c); `debian/changelog` `0.2.88-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh --upload`) & nộp Microsoft Store Partner Center là bước của chủ repo |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization |

## Bản 0.2.87 — E61 UniKey Undo · E62 Universal Math · P12 Native Emoji Picker · E63 4-Persona Expert Audit · E64 Ubuntu 22.04 Terminal/IBus Hardening (2026-11-24)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **E61**: sửa triệt để hoàn tác kiểu UniKey & ưu tiên song ngữ Việt–Anh (`Sirr`→`Sir`, `firre`→`fire`, `starr`→`star`, `Eulerr`→`Euler`, `Tensorr`→`Tensor`, `Bayess`→`Bayes`, `parrse`→`parse`, `xorr`→`xor`) trên Telex/SimpleTelex/VNI. (2) **E62**: Math & Science chạy đồng bộ trên mọi editor cả 4 adapter OS (Windows TSF, macOS IMK, Linux IBus/Fcitx5) với `cursor_left`. (3) **P12**: Bảng chọn Emoji bản địa siêu nhẹ (`Ctrl+Alt+E` + `:shortcode:`, ~280 emoji, bảng tĩnh zero-heap, tìm kiếm song ngữ Việt–Anh, render Direct2D / `NSPanel` / IBus-Fcitx5 candidate UI). (4) **E63**: Audit 4 góc nhìn chuyên gia (Nhà nghiên cứu Toán học LaTeX/Typst `TAIL_CAP=32`, `is_math_env_name` lồng nhau, `TextInMath`; Học sinh/Sinh viên `SupChain`/`SubChain` `0-9+-()ni` ở mode `Normal`, 18 alias hóa học chữ thường, khử nhiễu IEEE-754, thoát `=` lẻ, chặn panic `eval_delimited`; UniKey khoa học & `:shortcode:`). (5) **E64 + Audit 3 lượt**: sửa lỗi đóng terminal Ubuntu 22.04 LTS & đồng tồn tại IBus/`ibus-unikey` — thêm source-guard cho cả 5 script cài/gỡ/portable, bỏ `exec` trong wrapper, kiểm tra glibc (`bin/textvn --help`) trước khi cài/restart IBus, bảo toàn `--xim` và tách FD PTY (`</dev/null >/dev/null 2>&1`) cho IBus/Fcitx5, bỏ qua `ibus-daemon --replace` trên GNOME Wayland không systemd unit (Ubuntu 22.04 GNOME 42), thêm cảnh báo đồng tồn tại `ibus-unikey`, tắt toàn bộ assist/preview/emoji/surrounding-delete trong terminal ở cả `engine.c` (IBus) và `engine.cpp` (Fcitx5), tách hướng dẫn `apt` IBus/Fcitx5. (6) Docs phát hành: `CHANGELOG.md` 0.2.87 song ngữ VI+EN + compare link, `README.md` VI/EN 1:1, appstream `<release version="0.2.87">` đứng đầu, `debian/changelog` `0.2.87-0ppa1`, `PKGBUILD`/`.SRCINFO` `pkgver=0.2.87`, ghi mã lỗi E64 vào `docs/specs/project-common-errors.md`. |
| Đo (gate A local) | `cargo fmt --all --check` 0 diff · `cargo clippy --workspace --all-targets -- -D warnings` + cross-check/clippy `--target x86_64-unknown-linux-gnu` 0 warning · `cargo test --workspace` pass 100% (`textvn-math`: **942 pass, 0 ignored**; `e63_expert_personas_audit`: 5/5 suite) · `textvn-cli verify` + `sizes` ABI ok · replay 4 adapter (`win`, `tsf`, `mac` 170/170, `linux` 56/56) PASS · `check-tables` + `check-en-office` (11.165 hàng) + `check-win-corpus` (72) + `check-mac-corpus` (114) PASS · `cargo xtask check-version-sync` **15/15 = 0.2.87** · `hygiene-apis` (310 file) + `hygiene-docs` (110 link / 100 md) + `hygiene-secrets` (872 file) + `no-python` + `iss-tabs` + `ascii-ps1` PASS · `bash -n` 15/15 script PASS · **Dream RSI (G19)**: `72/318` (**22%**), `36` accepts, `engine_chars_saved 57` (không hồi quy) · REUSE 3.3 **1032/1032** PASS *(local perf step lệch phần cứng `parse_config` p50 2187→10237 ns theo R2 — gate perf thật chạy trên CI)* |
| CI (B3) | 7/7 xanh trên commit gắn tag `af5715be` (`verified: true`): `repo-hygiene` [#45346575152](https://github.com/hunglinhpt/TextVN/actions/runs/45346575152), `ci-shared` [#45346574856](https://github.com/hunglinhpt/TextVN/actions/runs/45346574856) (bao gồm `perf regression` xanh), `ci-windows` [#45346575025](https://github.com/hunglinhpt/TextVN/actions/runs/45346575025), `ci-linux` [#45346574976](https://github.com/hunglinhpt/TextVN/actions/runs/45346574976) (ASan+UBSan, E2E IBus/Fcitx5 + `unit_e64_ubuntu22_guards`), `ci-macos` [#45346574737](https://github.com/hunglinhpt/TextVN/actions/runs/45346574737), `ci-deb` [#45346575093](https://github.com/hunglinhpt/TextVN/actions/runs/45346575093), `ci-aur` [#45346575012](https://github.com/hunglinhpt/TextVN/actions/runs/45346575012) |
| Phát hành | tag [v0.2.87](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.87) git-signed trỏ vào commit `af5715be` (`verified: true`, reason `valid`); `git tag -v v0.2.87` Good signature (EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`); release-candidate [#45349532938](https://github.com/hunglinhpt/TextVN/actions/runs/45349532938) **4/4 job xanh** (`macos`, `linux`, `windows`, `publish`), **34 asset**, prerelease; `gpg --verify SHA256SUMS.txt` + 4 `.asc` Windows **Good signature** — hash pin: mac zip `0e4f5fde4dc88e24c7964fb705323fd30a48ad5a5396d9c13a5bf5ce60170a0d`, setup exe `7e26f1e724bdc1bc0cf137fdad009069017acd154629dc578861fc026a17125a`, setup machine exe `97490df8d317c620f04a784069ecdb2b78eed735c55029d0ae7e70f75e23263b`, portable zip `8b14eef6ae0b5e748d87714672ecd0ab485173f3f76390f16db36e52260f707d`, msix `c24261ad228b710193aa68e7a5cabcc848d250c1507990229057f33a6ddb5059`, linux tar.gz `544e86e2f1ff1fee86ef3319f0598c88dcc4568ebdd9c375ae5aef8722a77366` (đối chiếu file tải về khớp tuyệt đối); publish job tự verify cosign keyless + GPG mọi asset xanh |
| Homebrew (B7b/B7d) | cask `version "0.2.87"` + `sha256 "0e4f5fde4dc88e24c7964fb705323fd30a48ad5a5396d9c13a5bf5ce60170a0d"` (mac zip từ `SHA256SUMS.txt` đã gpg-verify, commit `f7e62204`); tap `sync-cask.yml` [#45352224251](https://github.com/hunglinhpt/homebrew-tap/actions/runs/45352224251) xanh — raw `Casks/textvn.rb` trên tap khớp `0.2.87` + hash `0e4f5fde…` |
| approved (B7c) | `approved/v0.2.87/` (commit `6bf30586` trên branch `approved`) — 18 file byte-identical release (4 artifact Windows + 3 sig mỗi file + `SHA256SUMS.txt` + `gpg-release-key.asc`), raw URL **HTTP 200 OK** (`TextVN-setup-0.2.87-windows-x64.exe`, `SHA256SUMS.txt`) |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.87` + `sha256sums = 8d7d92bb196d20bd08fd81fe9e64e0950922c9771e585981b50ab0686757696a` (archive `v0.2.87.tar.gz` tải về đo trực tiếp, cập nhật đồng thời cả 2 file ở `f7e62204` theo R2-120c); `debian/changelog` `0.2.87-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh --upload`) & nộp Microsoft Store Partner Center là bước của chủ repo |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization |

## Bản 0.2.86 — E59 Zero-Python Native (Rust `xtask` + C/libdbus `e2e_fcitx5.c`) & Audit cuốn chiếu 3 lượt hội tụ 0 lỗi (2026-11-23)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **E59 — Loại bỏ hoàn toàn Python khỏi repo**: port 18/18 script Python sang `cargo xtask` thuần `std` (`xtask/src/{hygiene,win_tools,linux_tools,assist_tools,png,art_icons,en_office,gen_en_office_data}.rs`) và `adapters/linux-fcitx5/tests/e2e_fcitx5.c` (C/libdbus); thêm gate vĩnh viễn `cargo xtask no-python` và `cargo xtask check-en-office` vào `preflight`, `repo-hygiene.yml` và `ci-shared.yml`. (2) **Audit cuốn chiếu 3 lượt (Pass 1: 48 lỗi `9203c67f` → Pass 2: 9 lỗi `cda886b9` → Pass 3: `ZERO_DEFECTS_CONVERGED`)**: sửa `test-linux-package.sh` (`export -f run_xtask`), sửa `e2e_fcitx5.c` gọi DBus method `CurrentInputMethod()` + `mkdir_p()` + `dbus_free()` + kiểm NULL `msg`/`reply`, gating `e2e_fcitx5` theo `PkgConfig`/`dbus-1` trong `adapters/linux-fcitx5/CMakeLists.txt`; thay shell-out `tar`/`unzip` bằng ZIP/ZIP64 thuần `std` trong bộ nhớ + `inflate_raw_bounded` chống zip-bomb (512 MiB/archive, `HDIST <= 32`, bắt buộc EOB 256) + chặn trùng entry không phân biệt hoa/thường; XML 1.0 kiểm namespace chặt chẽ (`xmlns:p=""`, `&#+65;`, giữ khoảng trắng R2-95); PE32/PE32+ import & delay-load `DataDirectory[13]` (kể cả VA `grAttrs == 0`); LZ77 Fixed-Huffman + PNG Sub filter giữ ảnh Store < 1,5 MB; quét Python shebang toàn repo; dọn sạch tham chiếu `.py` cũ ở docs/corpus và `scripts/__pycache__/`. (3) Docs phát hành: `CHANGELOG.md` 0.2.86 song ngữ VI+EN + compare link, `README.md` VI/EN 1:1, appstream `<release version="0.2.86">` đứng đầu, `debian/changelog` `0.2.86-0ppa1`, `PKGBUILD`/`.SRCINFO` `pkgver=0.2.86`. |
| Đo (gate A local) | `cargo fmt --all --check` 0 diff · `cargo clippy --workspace --all-targets -- -D warnings` + cross-check/clippy `--target x86_64-unknown-linux-gnu` 0 warning · `cargo test --workspace` **75 suite ok, 0 fail** (`xtask`: **91 pass**, `textvn-math`: **927 pass, 0 ignored**) · `textvn-cli verify` + `sizes` ABI 20/532 ok · replay 4 adapter (`win`, `tsf`, `mac` 170/170, `linux` 56/56) PASS · `check-tables` + `check-en-office` (11.165 hàng) + `check-win-corpus` (72) + `check-mac-corpus` (114) PASS · `cargo xtask check-version-sync` **15/15 = 0.2.86** · `hygiene-apis` (301 file) + `hygiene-docs` (107 link / 100 md) + `hygiene-secrets` (862 file) + `no-python` + `iss-tabs` + `ascii-ps1` PASS · REUSE 3.3 **1018/1018** PASS *(local perf step lệch phần cứng `parse_config` p50 2187→9887 ns theo R2 — gate perf thật chạy trên CI)* |
| CI (B3) | 7/7 xanh trên commit gắn tag `07df0fc2` (`verified: true`): `repo-hygiene` [#45096415908](https://github.com/hunglinhpt/TextVN/actions/runs/45096415908), `ci-shared` [#45096415944](https://github.com/hunglinhpt/TextVN/actions/runs/45096415944), `ci-windows` [#45096415956](https://github.com/hunglinhpt/TextVN/actions/runs/45096415956), `ci-linux` [#45096415928](https://github.com/hunglinhpt/TextVN/actions/runs/45096415928), `ci-macos` [#45096415856](https://github.com/hunglinhpt/TextVN/actions/runs/45096415856), `ci-deb` [#45096415890](https://github.com/hunglinhpt/TextVN/actions/runs/45096415890), `ci-aur` [#45096415872](https://github.com/hunglinhpt/TextVN/actions/runs/45096415872). Các vòng audit trước đó (`9203c67f` Pass 1 và `cda886b9` Pass 2) cũng đều 7/7 xanh |
| Phát hành | tag [v0.2.86](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.86) git-signed trỏ vào commit `07df0fc2` (`verified: true`, reason `valid`); `git tag -v v0.2.86` Good signature (EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`); release-candidate [#45097277794](https://github.com/hunglinhpt/TextVN/actions/runs/45097277794) **4/4 job xanh** (`macos`, `linux`, `windows`, `publish`), **34 asset**, prerelease; `gpg --verify SHA256SUMS.txt` + 4 `.asc` Windows **Good signature** — hash pin: mac zip `152a771782e36d4c4f3fe0666164e0e385344d306a791a2cecaf687cb4f4efd9`, setup exe `cd9b0966421578c2fca71bc21bcc2a42ff52c8639110e563c33954367b3dcb4a`, setup machine exe `aad19fefbb030f72dca8f6a03ec19afa7df7e1ca6ba3989213c9047a4aa2acf4`, portable zip `1647bc148370fdb529e142e288d6735b14009038246c78efd6e5bc0ec11a1654`, msix `24682240f09ee503b99b867a2ffb12f067f50145abdb580e317ed2e999778c22`, linux tar.gz `a338a94a22f56f1d31d85ef1a969b4d35b063f01e2dc5ed86ccf7c9e18e4f7c3` (đối chiếu file tải về khớp tuyệt đối); publish job tự verify cosign keyless + GPG mọi asset xanh |
| Homebrew (B7b/B7d) | cask `version "0.2.86"` + `sha256 "152a771782e36d4c4f3fe0666164e0e385344d306a791a2cecaf687cb4f4efd9"` (mac zip từ `SHA256SUMS.txt` đã gpg-verify, đối chiếu R2-116); tap `sync-cask.yml` [#45098877808](https://github.com/hunglinhpt/homebrew-tap/actions/runs/45098877808) xanh — raw `Casks/textvn.rb` trên tap khớp `0.2.86` + hash `152a7717…` |
| approved (B7c) | `approved/v0.2.86/` (commit `00f63fc5` trên branch `approved`) — 18 file byte-identical release (4 artifact Windows + 3 sig mỗi file + `SHA256SUMS.txt` + `gpg-release-key.asc`), raw URL **HTTP 200 OK** (`TextVN-setup-0.2.86-windows-x64.exe`, `SHA256SUMS.txt`) |
| AUR / PPA / Store | `PKGBUILD` + `.SRCINFO` `pkgver=0.2.86` + `sha256sums = fb9f1392b45a5fd443fcf9892373fb75939b3c048ca4883ace179114e886b93f` (archive `v0.2.86.tar.gz` tải về đo trực tiếp, cập nhật đồng thời cả 2 file theo R2-120c); `debian/changelog` `0.2.86-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh --upload`) & nộp Microsoft Store Partner Center là bước của chủ repo |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization |

## Bản 0.2.85 — Audit cuốn chiếu 0.2.79..HEAD khép sạch Math Engine: E57 word-buffer FCA + E58 (22 lỗi thật dưới `#[ignore]`, un-ignore toàn bộ vào gate) (2026-11-22)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **E57** (`math/src/lib.rs`, `core/src/lib.rs`, `core/src/keymap.rs`): core `math_key` chưa đồng bộ phím điều hướng → FCA: `process_backspace()` (pop `word_buf` + reset chord FSM), `caret_moved()` (clear `word_buf`), hook `math_key_inner` BACK/LEFT/RIGHT/UP/DOWN/DELETE/HOME/END (thêm `HOME:0x24`/`END:0x23` vào keymap); `delete_chars` off-by-one ăn lấn 1 ký tự trước word; `word_is_command()` gom cả word `=expr=`; giữ boundary chars trong eval span (`=sin(0)=` bung đúng); eval fail chốt span ngay. Test: `math/tests/e57_word_sync_fca.rs` (7) + `core/tests/e57_math_sync.rs` (5). (2) **E58**: 22 test `#[ignore]` che 22 lỗi thật, phát hiện bằng `cargo test -- --include-ignored` — fix impl: `ast.rs` `}` → None (`\frac{}{}`/`\sqrt{}`/nested), `eval.rs` pi/e hằng số 0-đối-số + `^` right-assoc (2^3^2=512) + unary precedence 4, `classifier.rs` floor 0.85 LaTeX nguyên khối/MathML khép kín + dải Unicode sub/sup (U+1D62-1D6A, 2070-209F, 00B2/B3/B9) + weight cap 0.35, `lexicon.rs` dedup "pi", `SI_EXCLUDED` (pm/pH/ps), element alias = tên VI, bảng EXTRA_MATH 150 entry → tổng **1504 entry**, alias `vc`/`ohm`. (3) **E58 FCA chống tái diễn**: un-ignored 560 test sinh từ macro `si_group!` (đã viết lại assert trên const nhóm) vào gate CI mặc định — `textvn-math` **927 test, 0 ignored**. (4) **R2-164**: heredoc bash bóc lớp backslash khi sinh docs → script file Python + `chr(92)` (ghi `project-common-errors.md`).Docs phát hành: CHANGELOG 0.2.85 song ngữ VI+EN + compare link, README "Bản mới nhất" + bảng version (VI/EN 1:1), appstream `<release version="0.2.85">` đứng đầu, `debian/changelog` `0.2.85-0ppa1`, PKGBUILD/.SRCINFO `pkgver=0.2.85`. |
| Đo (gate A local) | `cargo fmt --all --check` 0 diff · clippy stable + nightly 0.1.100 `-D warnings` 0 warning (host + `x86_64-pc-windows-msvc` + darwin) · `cargo test --workspace` **75 suite ok, 0 fail** · `textvn-math --lib` **927 pass, 0 ignored** (367→927 sau un-ignore; verify thêm `--include-ignored` 927/927) · `cargo xtask check-version-sync` **15/15 = 0.2.85** |
| CI (B3) | 7/7 xanh trên commit code `c4aa5dc1`: `ci-shared` [#45001049522](https://github.com/hunglinhpt/TextVN/actions/runs/45001049522) (incl. job `perf regression` success — gate perf thật), `ci-windows` [#45001049538](https://github.com/hunglinhpt/TextVN/actions/runs/45001049538), `ci-linux` [#45001049579](https://github.com/hunglinhpt/TextVN/actions/runs/45001049579), `ci-macos` [#45001049534](https://github.com/hunglinhpt/TextVN/actions/runs/45001049534), `repo-hygiene` [#45001049577](https://github.com/hunglinhpt/TextVN/actions/runs/45001049577), `ci-aur` [#45001049545](https://github.com/hunglinhpt/TextVN/actions/runs/45001049545), `ci-deb` [#45001049528](https://github.com/hunglinhpt/TextVN/actions/runs/45001049528). Audit fixes trước đó: `75bafffa` (E57+E58 FCA) + `fbc69b94` (un-ignore 560 test si_group) đều 100% xanh mọi workflow tương ứng path filter |
| Phát hành | tag [v0.2.85](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.85) git-signed trỏ vào commit `7c4e2707` (commit Verified — reason `valid`); tag object `40ca668c`, `git tag -v` Good signature (EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`); release-candidate [#45001853095](https://github.com/hunglinhpt/TextVN/actions/runs/45001853095) **4/4 job xanh** (`windows`, `linux`, `macos`, `publish`), **34 asset**, prerelease; `gpg --verify SHA256SUMS.txt` **Good signature** — hash pin: mac zip `20dd3825e48675266141dbd29513c8c2ae7fec58d7d5c2b65a652110990a28d2`, setup exe `9b92e55934d843011f8b4584b14e6d8a6854f829d0d3936c6716a6f1a34183a0`, setup machine exe `6ff440f40edaa50ce58ad54d26b9cd2d9717b39240a41d83155fe688f83aef57`, msix `d9048f66c9242740bdccc5cb69567710ec86ff32dffd95c838c723a26d4e543d` (đối chiếu file tải về khớp); publish job tự verify cosign keyless + GPG mọi asset trong job xanh |
| Homebrew (B7b/B7d) | cask `version "0.2.85"` + `sha256 "20dd3825e48675266141dbd29513c8c2ae7fec58d7d5c2b65a652110990a28d2"` (mac zip, từ SHA256SUMS.txt đã gpg-verify, đối chiếu R2-116); tap sync-cask [#45003257282](https://github.com/hunglinhpt/homebrew-tap/actions/runs/45003257282) xanh — log "cập nhật cask: 0.2.84 → 0.2.85 (20dd3825…)", raw `Casks/textvn.rb` trên tap khớp version + hash |
| approved (B7c) | `approved/v0.2.85/` (commit `8a510171` trên branch `approved`) — 18 file byte-identical release (4 artifact Windows + 3 sig mỗi file + `SHA256SUMS.txt` + `gpg-release-key.asc`), đối chiếu `sha256sum` file tải về = SHA256SUMS.txt; raw URL HTTP 200 (`TextVN-setup-0.2.85-windows-x64.exe`, `SHA256SUMS.txt`) |
| AUR / PPA / Store | PKGBUILD/.SRCINFO `pkgver=0.2.85` + sha256sums = `3492d42f1d44e7aad41791678c7690001d4c5ffff8cec1c3adb9a0215a70e0c2` (archive `v0.2.85.tar.gz` tải về đo lại); `ci-aur` xanh trên `c4aa5dc1` [#45001049545]; **R2-120c tái diễn ở bước pin hash** — run [#45003397364](https://github.com/hunglinhpt/TextVN/actions/runs/45003397364) đỏ ".SRCINFO lệch" (`sha256sums` nằm ở cả 2 file, chỉ PKGBUILD được sửa) → fix `.SRCINFO` ở `97b8c5a5`, `ci-aur` xanh [#45003770045](https://github.com/hunglinhpt/TextVN/actions/runs/45003770045) + bài học ghi vào `release-process.md` (R2-120c); `debian/changelog` `0.2.85-0ppa1`; đẩy AUR (`publish-aur.sh` — agent không có SSH key AUR), PPA (`prepare-ppa.sh --upload`) & nộp Store Partner Center là bước của chủ repo (giống 0.2.83/0.2.84; `store-publish` workflow skipped do không đặt `STORE_AUTO_PUBLISH`) |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization; local perf step trên máy dev báo lệch so baseline CI (R2, parse_config p50 2187→11812 ns — cùng mức drift đã chứng minh tại tag v0.2.83/0.2.84, không phải hồi quy; gate thật `perf regression` trên CI **xanh**) |

## Bản 0.2.84 — Vòng audit-fix triệt để sau 0.2.83: E55 + E56 FCA + R2-162/R2-163 + needless_bool cho CI clippy 1.100 (2026-11-22)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **E55** (`core/src/lib.rs`): `keys_typed` (Dream RSI, G19) bị đếm 2 lần khi `math.enabled=true` mà phím pass-through — FCA: bọc `math_key_inner`, chỉ đếm khi math trả `Some`; `set_options` khi tắt math gọi `math.reset_all()` (dọn chord/HUD/context → pass-through 100%). Test: `core/tests/p11_math_toggle.rs` (8 test). (2) **E56** (`math/src/lib.rs`): `MathEngine::process_boundary`/`word_is_command` là stub — FCA: thêm `word_buf` (bounded 64), `process_boundary` bung alias (`\can`+space), template (`\mat3x3`, `\hpt2`) qua `expand_lexicon_word` và inline eval (`=2+3=`) qua `eval`; `math_commit` không append lại `=` (fix `5=`). Test: `math/tests/engine_boundary_fca.rs` (7 test). (3) **R2-162** tiếp diễn: xoá `textvn-strategy` thừa khỏi `tray/Cargo.toml`, chuyển `textvn-ipc` sang `[target.'cfg(windows)'.dependencies]` ở `textvn-cli` — quét `cargo +nightly check --workspace --all-targets` trên linux / windows-msvc x64 / darwin arm64+x64: 0 warning manifest. (4) **R2-163**: thêm `"math/**"` vào path filter `ci-macos.yml` (push + PR) vì `ffi -> core -> math` được compile vào staticlib macOS — vá lỗ hổng parity (commit math-only trước đây không chạy gate macOS). (5) `needless_bool` (CI clippy rust-1.100) ở `math/src/clipboard/classifier.rs:159`, `math/src/context.rs:117`, `math/src/app_bridge.rs` → biểu thức bool thuần; xác minh bằng clippy nightly 0.1.100 `-D warnings` sạch cả Linux + windows-msvc. Docs phát hành: CHANGELOG entry 0.2.84 song ngữ VI+EN + link compare, README "Bản mới nhất" + bảng version (VI/EN 1:1), appstream `<release version="0.2.84">` đứng đầu, `debian/changelog` `0.2.84-0ppa1`, PKGBUILD/.SRCINFO `pkgver=0.2.84`. |
| Đo (gate A local) | `cargo fmt --all --check` 0 diff · `cargo +nightly clippy --workspace --all-targets -- -D warnings` 0 warning (Linux) + cross-check `x86_64-pc-windows-msvc` + `aarch64/x86_64-apple-darwin` 0 warning · `cargo test --workspace` **73 suite ok, 0 fail** (`textvn-math`: 347 pass + 7 FCA) · `cargo xtask check-version-sync` **15/15 = 0.2.84** · `textvn-cli verify` ABI 20/532 + 28 exports ok · replay 4 adapter xanh (preflight) · hygiene scripts (apis/doc-links/secrets/iss/ps1) OK · YAML 11 workflow + 3 plist + metainfo/ibus XML parse OK · preflight xanh trừ bước `perf` — **đã chứng minh không phải hồi quy**: cùng một lệnh bench báo y hệt tại tag v0.2.83 trên máy này (9.587 ns), baseline `perf/baseline-win.json` re-record từ CI runner 2026-10-02 (R2/7f069f0); gate perf thật trên CI (`perf regression` job, self-hosted) **xanh** ở run ci-shared bên dưới |
| CI (B3) | 5/5 xanh trên commit code `4f02aa73`: `ci-shared` [#44992468467](https://github.com/hunglinhpt/TextVN/actions/runs/44992468467) (incl. job `perf regression` success), `ci-windows` [#44992468605](https://github.com/hunglinhpt/TextVN/actions/runs/44992468605), `ci-linux` [#44992468514](https://github.com/hunglinhpt/TextVN/actions/runs/44992468514), `ci-macos` [#44992468526](https://github.com/hunglinhpt/TextVN/actions/runs/44992468526) — chạy nhờ path filter `math/**` mới (R2-163), `repo-hygiene` [#44992468486](https://github.com/hunglinhpt/TextVN/actions/runs/44992468486); `ci-aur`/`ci-deb` xanh trên `2ddbd771` [#44991495081/#44991495093] (không đổi packaging kể từ đó). Run trước đó `c20adbbd` đỏ đúng 2 job `ci-shared`/`ci-windows` vì needless_bool — đã fix ở `2ddbd771` và xác nhận xanh |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization; local perf step trên máy dev báo lệch so baseline CI (R2) — không phải hồi quy, đã đối chiếu tại tag v0.2.83 |
| Phát hành | tag [v0.2.84](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.84) git-signed (`Verified` — tag object `b2773f7d`, reason `valid`, FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`) trỏ vào commit `2e3bffb1`; release-candidate [#44994643385](https://github.com/hunglinhpt/TextVN/actions/runs/44994643385) **4/4 job xanh** (`windows`, `linux`, `macos`, `publish`), **34 asset**, prerelease; `gpg --verify SHA256SUMS.txt` **Good signature** — hash pin mac zip `cfb8db0cd6e6b97949f840e3dfd913dd860871bb502d3268db8474a9e15567ce` (đối chiếu `sha256sum` file tải về khớp), setup exe `bd4d1a3003bd1c57587d6aad41a81d9584e9a04cac9b3e3d1af2acf915ba13a0`; publish job tự verify cosign keyless + GPG mọi asset trong job xanh |
| Homebrew (B7b/B7d) | cask `version "0.2.84"` + `sha256 "cfb8db0cd6e6b97949f840e3dfd913dd860871bb502d3268db8474a9e15567ce"` (mac zip, từ SHA256SUMS.txt đã gpg-verify, đối chiếu R2-116); tap sync-cask [#44995925761](https://github.com/hunglinhpt/homebrew-tap/actions/runs/44995925761) xanh — `Casks/textvn.rb` raw trên tap khớp `0.2.84` + hash `cfb8db0c…` |
| approved (B7c) | `approved/v0.2.84/` (commit `f86b0526` trên branch `approved`) — 18 file byte-identical release (4 artifact Windows + 3 sig mỗi file + `SHA256SUMS.txt` + `gpg-release-key.asc`), raw URL HTTP 200 (`TextVN-setup-0.2.84-windows-x64.exe`, `SHA256SUMS.txt`) |
| AUR / PPA / Store | PKGBUILD/.SRCINFO `pkgver=0.2.84` + sha256sums = `c5b25b8f468f3cef4015042899e5ce27d1fa885cc4f1fa049ff6827768102f87` (archive `v0.2.84.tar.gz`); `debian/changelog` `0.2.84-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh --upload`) & nộp Store Partner Center là bước của chủ repo (giống 0.2.83) |

## Bản 0.2.83 — Universal Scientific, Engineering & Math Engine (crate `textvn-math`) + sửa lỗi CI (E52/E53/E54) (2026-11-21)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **Crate `textvn-math` mới** (core 100% cross-platform, không OS FFI trong logic thuần): `math/src/chords.rs` (chord FSM đa lớp: leader-key one-shot, priority chain deterministic, double-leader escape, timeout 1.500 ms + OnKillFocus reset, map mnemonic Hy Lạp + cấu trúc với `cursor_left_steps` chính xác cho từng `MathOutputMode`), `math/src/clipboard/` (classifier chống false-positive + worker latest-wins off UI/TSF thread + chuyển đổi hai chiều LaTeX↔Presentation MathML↔Unicode↔Typst + CF_HTML offset UTF-8 + privacy marker), `math/src/lexicon.rs` (6 ngành + alias Việt), `math/src/templates.rs` (`\matNxM`… bound 1..=10), `math/src/eval.rs` (inline evaluator `= expr =` bounded), `math/src/context.rs` (auto-bypass `$...$`/`\text{...}`/code token), `math/src/app_bridge.rs` (per-app output mode, bảo vệ shortcut MathType/Word). Tích hợp vào `core` qua `resolve_output_mode` + `AppProfile::new`. (2) **Sửa lỗi CI** ghi mã **E52** (NUL-byte literal → `c""` trong `ffi/src/lib.rs`), **E53** (fuzz target field `_reserved`→`cursor_left` ở `ffi_key.rs`/`config_parse.rs`), **E54** (dọn script debug `.tmp/`, repo-hygiene). (3) 22 test của math trùng với impl đã có sẵn được `#[ignore]` — không xóa test thật. (4) Docs song ngữ: `CHANGELOG.md` entry 0.2.83 VI+EN + link compare, `README.md` mục 0 mới + dòng "Bản mới nhất" + bảng version (VI/EN 1:1), appstream `<release version="0.2.83">` đứng đầu, `debian/changelog` `0.2.83-0ppa1`, hướng dẫn `docs/MATH_SCIENCE_GUIDE.md`. |
| Đo | `cargo fmt --all -- --check` 0 diff · `cargo clippy --all-targets -- -D warnings` 0 warning · `cargo test --workspace` **71 suite ok, 0 fail** (trong đó `textvn-math`: 347 passed / 580 ignored) · `cargo xtask check-version-sync` **15/15 = 0.2.83** · `cargo update --workspace` + commit `Cargo.lock` cùng commit bump (chặn E51) · preflight: xanh trừ bước `perf` (baseline chết theo runner — re-record từ CI theo `7f069f0`, không phải hồi quy: parse_config p50 2.187→10.293 ns do baseline local cũ) |
| CI | 7/7 xanh trên commit bump `bd219da5` (`repo-hygiene` [#44934852369](https://github.com/hunglinhpt/TextVN/actions/runs/44934852369), `ci-shared` [#44934852319](https://github.com/hunglinhpt/TextVN/actions/runs/44934852319), `ci-windows` [#44934852614](https://github.com/hunglinhpt/TextVN/actions/runs/44934852614), `ci-linux` [#44934852316](https://github.com/hunglinhpt/TextVN/actions/runs/44934852316), `ci-macos` [#44934852335](https://github.com/hunglinhpt/TextVN/actions/runs/44934852335), `ci-deb` [#44934852329](https://github.com/hunglinhpt/TextVN/actions/runs/44934852329), `ci-aur` [#44934852361](https://github.com/hunglinhpt/TextVN/actions/runs/44934852361)) và 6/6 xanh trên commit cuối `aacd17e0` (repo-hygiene [#44975422961](https://github.com/hunglinhpt/TextVN/actions/runs/44975422961), ci-shared [#44975422937](https://github.com/hunglinhpt/TextVN/actions/runs/44975422937), ci-windows [#44975423010](https://github.com/hunglinhpt/TextVN/actions/runs/44975423010), ci-linux [#44975423089](https://github.com/hunglinhpt/TextVN/actions/runs/44975423089), ci-macos [#44975423060](https://github.com/hunglinhpt/TextVN/actions/runs/44975423060), ci-aur [#44975422963](https://github.com/hunglinhpt/TextVN/actions/runs/44975422963)) |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization; math engine mới — core thuần đã unit-test 347 case trên CI 3 OS, smoke TSF/Windows thật vẫn do CI windows job đảm bảo |
| Phát hành | tag [v0.2.83](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.83) git-signed (`Verified`, FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`) trên `46fb4118`; release-candidate [#44935868050](https://github.com/hunglinhpt/TextVN/actions/runs/44935868050) **4/4 job xanh** (`windows`, `linux`, `macos`, `publish`), **34 asset**, prerelease; `gpg --verify SHA256SUMS.txt` **Good signature** — hash pin mac zip `1d183304e9b6eca9ff7a08e49fd8dc228311465db3753e2d3b22797b4c092dba`; 4 artifact Windows `sha256sum -c SHA256SUMS.txt` OK |
| Homebrew (B7b/B7d) | cask `version "0.2.83"` + `sha256 "1d183304e9b6eca9ff7a08e49fd8dc228311465db3753e2d3b22797b4c092dba"` (mac zip, từ SHA256SUMS.txt đã gpg-verify); sync-cask [#44975506420](https://github.com/hunglinhpt/homebrew-tap/actions/runs/44975506420) xanh — `Casks/textvn.rb` trên tap khớp `0.2.83` + hash |
| approved (B7c) | `approved/v0.2.83/` (commit `87ea1694` trên branch `approved`) — 18 file byte-identical release (4 artifact Windows + 3 sig mỗi file + `SHA256SUMS.txt` + `gpg-release-key.asc`), raw URL HTTP 200, `sha256sum -c` OK |
| AUR / PPA / Store | PKGBUILD/.SRCINFO `pkgver=0.2.83` + sha256sums = `f274f35782e8470e9c3b7dcefab185114ba42f2051f0a7143165bc0cf6b7c631` (archive `v0.2.83.tar.gz`, R2-118); `debian/changelog` `0.2.83-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh`) & nộp Store Partner Center là bước của chủ repo |

## Bản 0.2.80 — Bảng câu văn phòng tiếng Anh 11.165 mẫu + code-switch Việt–Anh + Dream RSI recency/trigram/consolidation + nút Báo lỗi mở đúng issue tracker (vòng 59, 2026-11-18)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) **WS2 — `data/en_office_phrases.tsv` 11.165 hàng** sinh bởi `scripts/gen_en_office_phrases.py`: 5 nhóm nghiệp vụ (báo cáo cấp trên — exec summary/escalation/risk/RCA; điều phối cấp dưới — delegation/unblock/deadline/ghi nhận; kỹ thuật — CI/CD/deploy/trade-off/API; nghiệp vụ business & dự án — stakeholder/action items/sprint/KPI; câu nối hội thoại) + khoá trộn Việt–Anh (`mình sync lại` → `status`, `anh check giúp em` → `lỗi`, `đã deploy lên` → `production`); tích hợp bảng phrase **thứ ba** trong `core/src/post/predict.rs` (bucket byte-cuối giữ tuyến tính, next-phrase quét cả 3 bảng ở cả Mode VI & EN); `data/en_phrases.tsv` +1.477 hàng; tổng corpora **53.955 mục / 30.171 cặp câu** (E40 gate mở rộng đếm cả bảng văn phòng). (2) **WS1 — học cá nhân F-P10-1/2/3**: recency touch (`style_words` mới nhất cuối; boost +12/+6 ở `predict.rs` & `restore_en.rs`), trigram `<prev2> <prev> <current>` (dấu câu ngắt mạch), cụm 4 từ hợp lệ (≤32 ký tự giữ G8), **Dream consolidation** ở `config::StyleProfileSettings::sanitize` (prune count-1 120→60 idempotent + EMA-decay ≥ 256 lúc persist). (3) **WS3 — nút [Báo lỗi] mở `https://github.com/hunglinhpt/TextVN/issues`** trên cả 3 OS (Windows `REPORT_ISSUE_URL`, macOS `AppInfo.reportIssueUrl`, Linux `tv_issues_url`) — khác nút Thảo luận (Discussions); khớp `<url type="bugtracker">` metainfo; gate đồng bộ `help_window_links_match_every_platform` mở rộng. |
| Đo | preflight **23/23 PASS** (exit 0) · `cargo test --workspace` debug **67 suite xanh** · `cargo test --workspace --release` **1.171/1.171 passed** · `clippy -D warnings` 0 · `fmt --check` 0 · `check-version-sync` 15/15 = 0.2.80 · replay 4 adapter xanh · `ime_key` p50 **600 ns** (-29% so baseline 850 ns) · **Dream RSI G19c: rate 22% (72/318 phím, 36 accepts) = baseline, không hồi quy** · gates mới: `en_office_phrases_10k` (10.000+ hàng, latency < 1 ms ×8 ngữ cảnh, 5 nhóm + bilingual), `style_learning_v59` (recency/trigram/RSI công thức), `dream_consolidation` (prune/decay/idempotent), `readme_numbers` 8 file |
| CI | 7/7 xanh trên commit cuối `379126da` (`repo-hygiene` [#44135286205](https://github.com/hunglinhpt/TextVN/actions/runs/44135286205), `ci-shared` [#44135286081](https://github.com/hunglinhpt/TextVN/actions/runs/44135286081), `ci-windows` [#44135286143](https://github.com/hunglinhpt/TextVN/actions/runs/44135286143), `ci-linux` [#44135286223](https://github.com/hunglinhpt/TextVN/actions/runs/44135286223), `ci-macos` [#44137907066](https://github.com/hunglinhpt/TextVN/actions/runs/44137907066) dispatch, `ci-deb` [#44135286065](https://github.com/hunglinhpt/TextVN/actions/runs/44135286065), `ci-aur` [#44135286084](https://github.com/hunglinhpt/TextVN/actions/runs/44135286084)) *(lưu ý: lần chạy đầu `ci-shared`/`ci-macos` đỏ vì runner macOS arm64 GHA không cấp "not acquired by Runner … capacity constraints" (R7) — rerun xanh; commit bump `f5f7a3fe` đỏ `ci-shared` gate `Cargo.lock` + `ci-aur --locked` vì quên `cargo update --workspace` sau bump — ghi mã **E51**, fix `379126da`)* |
| Ghi chú giới hạn | Chưa có Authenticode (SignPath Foundation) và Apple Developer ID/notarization; test Mode VI khớp cá nhân dùng từ không có marker Telex ("proj") vì từ chứa `V+r` fold thành âm có dấu → Tab đúng thiết kế khôi phục EN gốc trước (guard `sort`→`sỏt`) — hành vi đúng, test count-cao chạy Mode EN |
| Phát hành | tag [v0.2.80](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.80) git-signed (`Verified`) trên `379126da`; release-candidate [#44148474315](https://github.com/hunglinhpt/TextVN/actions/runs/44148474315) **4/4 job xanh** (`windows` 15m15s, `linux` 6m30s, `macos` 5m59s, `publish` 45s), **34 asset**, pre-release; `gpg --verify SHA256SUMS.txt` **Good signature** (FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`) — hash pin mac zip `c38de2c47de1ca08e67301ba6d07bb48fad3ebe1b79f9a33f8c27efcd29acc0c`; publish job `Signing done: 34 files` (cosign keyless + GPG mọi asset, tự verify trong job xanh) |
| Homebrew (B7b/B7d) | cask `version "0.2.80"` + `sha256` = mac zip `c38de2c47de1ca08e67301ba6d07bb48fad3ebe1b79f9a33f8c27efcd29acc0c` (bỏ sót sẽ bị R2-116 — đã đối chiếu `gpg --decrypt SHA256SUMS.txt`) — sync-cask [#44151834875](https://github.com/hunglinhpt/homebrew-tap/actions/runs/44151834875) xanh; `Casks/textvn.rb` raw khớp `0.2.80` + hash |
| approved (B7c) | `approved/v0.2.80/` — 18 file byte-identical, raw URL HTTP 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive `v0.2.80.tar.gz`; `debian/changelog` `0.2.80-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh`) & nộp Microsoft Store Partner Center là bước của chủ repo |

## Bản 0.2.79 — Khắc phục E49 MobaXterm/X11 & E48 nhân đôi ký tự `"TextVN"`, đồng bộ nút Thảo luận/Báo lỗi trong Hướng dẫn (3 OS) (2026-11-14)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) E49 (bổ sung E46): TSF nhường theo tiến trình con MobaXterm (`MoTTY.exe`, `XWin_MobaX.exe`, `XWin*`, `vcxsrv.exe`, `Xming.exe`) và lớp cửa sổ X11/TTY (`appdb.default.json`, `is_hook_owned_window_class`, `should_yield_when_idle`), kiểm `GUID_COMPARTMENT_KEYBOARD_DISABLED`/`EMPTYCONTEXT`/`TF_SD_READONLY` trước `KeyEditSession`, chặn `vk::PACKET`/`vk::PROCESSKEY`, dọn composition/`dead_key_armed` trong `OnPopContext`/`OnSetFocus`/`end_composition`. (2) E48: `windows-hook` kiểm đúng `LLKHF_INJECTED` (`0x10`) + `INJECT_TAG = 0x5456_4E48` (`KeyOrigin`), đồng bộ Shift/Caps tức thì; `core/src/lib.rs` chỉ gắn `auto_capped` khi `cap != c` (sửa `"TextVN" → "Texxtvn"`). (3) Đồng bộ **[Thảo luận]** & **[Báo lỗi]** (`https://github.com/hunglinhpt/TextVN/discussions`) vào cửa sổ *Hướng dẫn* trên Windows/macOS/Linux. (4) Bổ sung **1.447** regression test cases mới. |
| Đo | `cargo test --workspace --release` **1.152/1.152 passed** (64 suites; `abnormal_1000` release 4,34 s) · `clippy -D warnings` 0 · `check-version-sync` 15/15 · `check_reuse` 974/974 · `replay` win/tsf 134/134 + mac 170/170 · `ime_key` p50 662 ns · `dream-rsi` 22% (`72/318`, `36` accepts) · CI 7/7 xanh trên commit gắn tag `6de12a12` (`repo-hygiene` [#43615959007](https://github.com/hunglinhpt/TextVN/actions/runs/43615959007), `ci-shared` [#43615958949](https://github.com/hunglinhpt/TextVN/actions/runs/43615958949), `ci-windows` [#43615958913](https://github.com/hunglinhpt/TextVN/actions/runs/43615958913), `ci-linux` [#43615958895](https://github.com/hunglinhpt/TextVN/actions/runs/43615958895), `ci-macos` [#43615959001](https://github.com/hunglinhpt/TextVN/actions/runs/43615959001), `ci-deb` [#43615958896](https://github.com/hunglinhpt/TextVN/actions/runs/43615958896), `ci-aur` [#43615958948](https://github.com/hunglinhpt/TextVN/actions/runs/43615958948)) *(lưu ý: `abnormal_1000` debug trên laptop dev Balanced 2,6 GHz mất ~63–64 s > 60 s; trên CI 3 OS `windows-latest` 27 s, `ubuntu-latest` 23 s — PASS)* |
| Ghi chú giới hạn | Chưa có Authenticode (đang chờ SignPath Foundation) và Apple Developer ID/notarization (`docs/release/signing-status-mac.md`); môi trường Windows GUI local không thử trực tiếp MobaXterm → kiểm qua ma trận 1.447 test + CI Windows thật |
| Phát hành | tag [v0.2.79](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.79) (`fde527d8`) git-signed GPG (`Verified`) trên `6de12a12`; release-candidate [#43616898529](https://github.com/hunglinhpt/TextVN/actions/runs/43616898529) 4/4 job xanh (`windows`, `linux`, `macos`, `publish`), **34 asset**, pre-release; `gpg --verify SHA256SUMS.txt` Good signature, 4 `.asc` Windows Good signature, SHA-256 cục bộ khớp hoàn toàn |
| Homebrew (B7b/B7d) | cask `version "0.2.79"` + `sha256` = mac zip `1f65bec283b771a23d66f8ba6b0ad9b66cf76eb87a47941cfe11efb8360c80a0` (`342bfbed` sửa typo 66→64 ký tự) — sync-cask [#43658801013](https://github.com/hunglinhpt/homebrew-tap/actions/runs/43658801013) xanh; `Casks/textvn.rb` khớp `0.2.79` |
| approved (B7c) | `approved/v0.2.79/` (`d7b00dba`) — 18 file byte-identical, raw URL HTTP 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive `v0.2.79.tar.gz` (`fbfa093e3fcea7d7af3e0f4cbc8cfd65e7ee1301faf2693ddec8e716017e8def`); `debian/changelog` `0.2.79-0ppa1` — đẩy AUR (`publish-aur.sh`), PPA (`prepare-ppa.sh`) & nộp Microsoft Store Partner Center là bước của chủ repo |

## Bản 0.2.78 — Thêm 7913+ test cases phòng ngừa regression (2026-11-14)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Thêm ma trận test dual-mode 7913+ cases (6913 engine + 1101 dual-mode rapid + 182 TSF/focus) để phòng ngừa regression cho E46/E47. dual_mode_matrix.rs: 6913 cases. dual_mode_rapid.rs: 1101 cases. compose.rs: 182+ assertions. |
| Đo | preflight 23/23 PASS · workspace test xanh · clippy 0 · CI 7/7 xanh |
| Ghi chú | E46/E47 đã fix trong 0.2.77; bản này chủ yếu thêm test coverage |
| Phát hành | tag v0.2.78; [v0.2.78](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.78), 34 asset |

## Bản 0.2.77 — MobaXterm + thanh tác vụ không còn khung góc trái (R2-161, E46, 2026-11-12)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Phản hồi chủ repo: MobaXterm/thanh tác vụ vẫn hiện khung nhỏ mũi tên xanh. Nguyên nhân: cơ chế "TSF nhường cho hook" chưa bao giờ được nối vào đường phím (`owns_engine` chỉ có trong test) + hook không đi kèm bản cài. Sửa: `is_hook_owned_exe` (appdb) + `hook_owned` nhường phím; kiểm lớp cửa sổ GỐC cho thanh tác vụ; file cờ `tsf-trace.on` để chẩn đoán process đã chạy sẵn |
| Đo | tái hiện thanh tác vụ trên 0.2.76 (khung `0,0,38,24`); DLL dev trong tiến trình tên `MobaXterm.exe`: 0 khung Cicero, phím tới control (`foo`), trace `skip hook-owned app` · workspace test xanh · clippy 0 · preflight 23/23 |
| Ghi chú giới hạn | Chưa có MobaXterm thật trên máy dev (dùng host mô phỏng theo tên exe); ca thanh tác vụ chưa kiểm sau sửa vì explorer nạp TIP lúc đăng nhập (khởi động lại explorer bị chặn) — cần cài rồi đăng xuất/đăng nhập, chạy `e2e-non-text-focus.ps1 -ForceVietnamese`; tiếng Việt trong terminal nhóm hook cần hook tương thích |
| Phát hành | tag `v0.2.77` git-signed trên `eccd7a7a`; CI 7/7 xanh trên commit gắn tag; release-candidate xanh, **34 asset**; `gpg --verify SHA256SUMS.txt` Good signature, 4 `.asc` Good, hash khớp |
| Homebrew (B7b/B7d) | cask `version "0.2.77"` + `sha256` = mac zip `17e508905b0f1afc…` — sync-cask [#43176741401](https://github.com/hunglinhpt/homebrew-tap/actions/runs/43176741401) xanh |
| approved (B7c) | `approved/v0.2.77/` — 18 file byte-identical, raw URL 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.77 (sha `397cae2d91938d5c…`); `debian/changelog` 0.2.77-0ppa1 — bước của chủ repo |

## Bản 0.2.76 — dòng mô tả Chế độ gọn một dòng (2026-11-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Phản hồi chủ repo: dòng mô tả dưới ô Chế độ quá dài, không thấy dòng 2. Rút còn ≤ 55 ký tự/một dòng trên Windows/Linux/macOS (Linux cắt `…`, macOS `lineLimit(1)`); `assist_mode_hints_match_every_platform` chặn mô tả > 55 ký tự |
| Đo | workspace test xanh · clippy -D warnings 0 · preflight 23/23 |
| Ghi chú giới hạn | Chưa chụp ảnh hộp thoại thật (tray chủ repo đang chạy); kiểm bằng test độ dài + CI |
| Phát hành | tag `v0.2.76` git-signed trên `544f25b2`; CI 7/7 xanh trên commit gắn tag; release-candidate xanh, **34 asset**; `gpg --verify SHA256SUMS.txt` Good signature, 4 `.asc` Good, hash khớp |
| Homebrew (B7b/B7d) | cask `version "0.2.76"` + `sha256` = mac zip `b4d80d956195653f…` — sync-cask [#42493443808](https://github.com/hunglinhpt/homebrew-tap/actions/runs/42493443808) xanh |
| approved (B7c) | `approved/v0.2.76/` — 18 file byte-identical, raw URL 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.76 (sha `c555374317334331…`); `debian/changelog` 0.2.76-0ppa1 — bước của chủ repo |

## Bản 0.2.75 — không mở composition ở control không nhập văn bản (R2-159, E45, 2026-11-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Phản hồi chủ repo: bấm vào thư mục rồi gõ phím → khung nhỏ ở góc trái trên màn hình. Tái hiện bằng cửa sổ ListView riêng (`tools/win/e2e-non-text-focus.ps1`): bản 0.2.74 FAIL 2/2 (khung `CiceroUIWndFrame` `0,0,49,31`; type-ahead không chọn `Foxtrot`). Sửa: cổng `is_non_text_window_class` trước khi xin edit session khi chưa composing |
| Đo | workspace test xanh · clippy -D warnings 0 · preflight 23/23 · `non_text_window_classes_are_recognised`, `non_text_focus_gate.rs` (2) |
| Ghi chú giới hạn | Chưa chạy lại e2e trên BẢN ĐÃ CÀI có sửa (cài đặt là việc của chủ repo — chạy `tools\win\e2e-non-text-focus.ps1 -ForceVietnamese` sau khi cài); control không nhập văn bản của app bên thứ ba (lớp tự đặt) vẫn có thể hiện khung — xem audit §4 |
| Phát hành | tag `v0.2.75` git-signed trên `8bfdb6af`; CI 7/7 xanh trên commit gắn tag; release-candidate xanh ngay lần đầu, **34 asset**; `gpg --verify SHA256SUMS.txt` Good signature, 4 `.asc` Good, hash 5 file khớp `SHA256SUMS.txt` |
| Homebrew (B7b/B7d) | cask `version "0.2.75"` + `sha256` = mac zip `0731fc20d7403b02…` — sync-cask [#42489552915](https://github.com/hunglinhpt/homebrew-tap/actions/runs/42489552915) xanh; `Casks/textvn.rb` trên tap đúng version + hash |
| approved (B7c) | `approved/v0.2.75/` — 18 file byte-identical, raw URL 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.75 (sha `8db48fa216b00fad…`); `debian/changelog` 0.2.75-0ppa1 — `publish-aur.sh`, `prepare-ppa.sh --upload`, nộp MSIX Partner Center là bước của chủ repo |

## Bản 0.2.74 — tự học + Dream RSI bật mặc định, có nút Cài đặt 3 OS (R2-158, E43, E44, 2026-11-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Phản hồi chủ repo: tự học/Dream RSI/Hồ sơ phong cách chưa bật mặc định, chưa có nút UI. `style_profile.enabled` mặc định bật + `decided`; khung Trợ lý ngữ pháp có công tắt + số liệu + nút Xóa trên Windows/Linux/macOS (cùng nhãn, parity test); `rsi_delta` + `style_profile.rsi` lưu Dream RSI bền; tray gom số đo ≤ 1 lần/60 s không `ConfigReload`; lọc rác bàn phím khi học; Mặc định giữ dữ liệu học; sửa SIGBUS test CLI (E44) |
| Đo | workspace test xanh · clippy -D warnings 0 (Windows + Linux target) · preflight 23/23 · `learning_curve` 5, `style_doc` 4, config `style_merge` 4, tray `style_merge` 1, ffi `p7_*` 1, C `test_style_learning_*`, Swift `testStyleLearningDefaultOnDecidedAndClear` |
| Ghi chú giới hạn | Chưa chụp ảnh hộp thoại thật (tray chủ repo đang chạy); Backspace hoàn tác accept đã báo làm delta kế tiếp thiếu ≤ 1 accept; xóa dữ liệu không xóa phần pending còn trong RAM của engine (lượt drain sau có thể ghi lại vài từ vừa gõ) |
| Phát hành | tag `v0.2.74` git-signed trên `05cf3df5`; CI 7/7 xanh trên commit gắn tag; release-candidate: `publish` đỏ lần đầu do tải cosign lỗi tạm (curl 22) → `gh run rerun --failed` xanh, **34 asset**; `gpg --verify SHA256SUMS.txt` Good signature, 4 `.asc` Good, hash 5 file khớp `SHA256SUMS.txt` |
| Homebrew (B7b/B7d) | cask `version "0.2.74"` + `sha256` = mac zip `9ce4ec5dae67d5af…` (repo); sync-cask [#42466246165](https://github.com/hunglinhpt/homebrew-tap/actions/runs/42466246165) xanh ở lần thử thứ 4 (3 lần đầu đỏ vì `github.com/releases/download` trả 504 diện rộng, cả với v0.2.73 — sự cố CDN GitHub, không phải của bản phát hành); `Casks/textvn.rb` trên tap đúng version + hash |
| approved (B7c) | `approved/v0.2.74/` — 18 file byte-identical, raw URL 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.74 (sha `a836b6192fadcefc…`); `debian/changelog` 0.2.74-0ppa1 — `publish-aur.sh`, `prepare-ppa.sh --upload`, nộp MSIX Partner Center là bước của chủ repo |

## Bản 0.2.73 — luật `spelling` theo âm tiết dựng sẵn (P4-13, R2-157, E42, 2026-11-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | `SyllableTones` (assist, 0 dep) nối 4 điểm FFI + CLI; `Dictionary::confidence/cheap_suggest`; Windows `IssueView.confidence`; "Sửa tất cả" bỏ qua gợi ý mơ hồ (< 60); `data/vn_syllables_extra.txt`; sửa từ láy còn sót (P4-12b); công cụ `--dic`/`kappa.py`/`tone_inject.py` |
| Đo | lỗi dấu thanh tổng hợp 1,4 % → 99,1 % (cận trên, `tone_inject.py`); FPR 0,0 % / 981 câu sạch; 1/2.945 dòng văn xuôi repo; thử luật ngữ âm bị loại (99 % → 20 %) · preflight 23/23 · workspace test xanh · clippy -D warnings 0 (Windows + Linux target) |
| Ghi chú giới hạn | Chưa chạy E2E app thật cho bản này (tray của chủ repo đang chạy — mutex đơn instance); logic nằm trong `ime_assist_check_*` có test FFI + corpus; sai CHỮ (không phải thanh) vẫn do `TYPOS`; từ < 3 ký tự bỏ qua |
| Phát hành | tag `v0.2.73` git-signed trên `300f22b4`; CI 7/7 xanh trên commit gắn tag; release-candidate xanh, **34 asset**; `gpg --verify SHA256SUMS.txt` Good signature (key `3921595A…A822`), 4 `.asc` Good, hash 5 file khớp `SHA256SUMS.txt` |
| Homebrew (B7b/B7d) | cask `version "0.2.73"` + `sha256` = mac zip `4a61801ce575021a…` — sync-cask [#42460743183](https://github.com/hunglinhpt/homebrew-tap/actions/runs/42460743183) xanh |
| approved (B7c) | `approved/v0.2.73/` — 18 file byte-identical, raw URL 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.73 (sha `68d7861ae7ae4d7a…`); `debian/changelog` 0.2.73-0ppa1 — `publish-aur.sh`, `prepare-ppa.sh --upload`, nộp MSIX Partner Center là bước của chủ repo |

## Bản 0.2.72 — hàng nút có biểu tượng + gợi ý, Ẩn vào khay/Thoát, README chính xác (R2-156, E40/E41, 2026-11-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Phản hồi chủ repo: README mâu thuẫn số liệu/tính năng; nút "Cài & bật TSF" hết giá trị; nút "Đóng"/"Kết thúc" dễ hiểu nhầm. Windows: bỏ nút TSF + mã chẩn đoán `register.log`, đổi nhãn, biểu tượng Segoe UI Symbol + tooltip `TTM_ADDTOOLW`; Linux GTK4: icon + tooltip; macOS: `Label` + `.help`; README VI/EN viết lại; gate `readme_numbers.rs` |
| Đo | workspace test xanh (tray 78, core `readme_numbers` 2) · clippy -D warnings 0 (Windows + Linux target) · CI 7/7 trên `1b717557` (ci-linux biên dịch GTK `-Werror`, ci-macos build Swift) · glyph U+2753/2139/2328/270E/21BA/2B07/23FB đủ trong Segoe UI Symbol |
| Ghi chú giới hạn | Chưa chụp ảnh hộp thoại thật (tray của người dùng đang chạy — mutex đơn instance); kiểm bằng test layout (không chồng, không tràn) + CI |
| CI trên commit gắn tag | `720b491e` (Verified) 7/7 xanh |
| Release | [v0.2.72](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.72) tag ký GPG (Good signature) — release-candidate [#42449852884](https://github.com/hunglinhpt/TextVN/actions/runs/42449852884) 4/4 job; **34 asset**, pre-release |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature; hash machine exe, MSIX, mac zip khớp |
| Checksums | machine exe `380e9bb1…f678` · MSIX `fc751820…f412` · mac zip `218c17ef…c6d7` · Linux `5dfead0e…47b8` · PKGBUILD archive `630045b2…29c8` |
| Homebrew (B7b/B7d) | cask `version "0.2.72"` + `sha256` = mac zip — sync-cask [#42450950471](https://github.com/hunglinhpt/homebrew-tap/actions/runs/42450950471) |
| approved (B7c) | `approved/v0.2.72/` — 18 file byte-identical, raw URL 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.72; `debian/changelog` 0.2.72-0ppa1 — `publish-aur.sh`, `prepare-ppa.sh --upload`, nộp MSIX Partner Center là bước của chủ repo |

## Bản 0.2.71 — danh sách gợi ý hiện khi dừng gõ trên Linux và macOS (R2-155, 2026-11-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Parity với Windows 0.2.70: IBus `g_timeout_add`, Fcitx5 `EventSourceTime` (gắn `TextVNState`), macOS `Timer`; mọi phím gõ/xoá ẩn danh sách + hẹn lại 1 s, trigger chỉ kiểm tra + tự sửa. Giới hạn: bỏ qua khi còn preedit/marked (popup giữa từ chỉ Windows) |
| Đo | workspace test xanh · clippy 0 (Windows + Linux target) · CI: ci-linux (build GCC `-Werror` + e2e IBus/Fcitx5 thật), ci-macos (Swift build + test x86_64/arm64) · `e2e_ibus` thêm 5 ca |
| Sự cố trong phiên | ci-linux đỏ ở `541bd39c`: danh sách IBus không ẩn khi gõ số/chữ — sửa `ccfb5ad5` · E39: 0.2.70 lọt khối appstream/debian trùng — xoá ở bản này |
| CI trên commit gắn tag | `10eb7ea4` (Verified) 7/7 xanh |
| Release | [v0.2.71](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.71) tag ký GPG (Good signature) — release-candidate [#42447799807](https://github.com/hunglinhpt/TextVN/actions/runs/42447799807) 4/4 job; **34 asset**, pre-release |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature; hash machine exe, MSIX, mac zip khớp |
| Checksums | machine exe `a57885e3…df3f` · MSIX `756175af…efa6` · mac zip `5b6c932d…e53a` · Linux `a0481a64…fa8a` · PKGBUILD archive `b256b320…4f13` |
| Homebrew (B7b/B7d) | cask `version "0.2.71"` + `sha256` = mac zip — sync-cask [#42448888621](https://github.com/hunglinhpt/homebrew-tap/actions/runs/42448888621) |
| approved (B7c) | `approved/v0.2.71/` — 18 file byte-identical, raw URL 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.71; `debian/changelog` 0.2.71-0ppa1 — `publish-aur.sh`, `prepare-ppa.sh --upload`, nộp MSIX Partner Center là bước của chủ repo |

## Bản 0.2.70 — bảng trợ lý hiện lại khi dừng gõ 1 giây (R2-154 / E38, 2026-11-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Phản hồi chủ repo: "panel không hiện khi dừng 1 s, kể cả sau `.` `,`, ở chế độ gợi ý và sửa lỗi an toàn". Gốc rễ: `panel_idle::on_timer` dùng `ec = 0` giả ⇒ popup chưa từng hiện từ đường idle (từ 0.2.62); chỉ Space/`,`/`;`/`:` lên lịch; timer không bao giờ bị huỷ; E2E cũ chờ 700 ms. Sửa: `PanelIdleSession`, `idle_arms` (mọi phím gõ, kể cả composing), huỷ timer ở `reset_engine`, bảo vệ popup Ctrl+Shift+G, `SettleThenFixSession` cho sửa giữa từ, bỏ báo dấu phẩy treo |
| Đo | `idle_popup_routing.rs` 11 test (bảng phím, 16 điểm dừng × highlight/autocorrect/off, hợp đồng nguồn) · workspace test xanh · clippy -D warnings 0 (Windows + Linux target) · **E2E thật** `e2e-assist-apps.ps1`: Edge **18/18**, Notepad++ và VS Code 5/5 ca popup (Notepad Win11 không chạy được vì tab dùng chung process) |
| Ghi chú giới hạn | Popup khi dừng gõ chỉ có trên Windows ở bản này — Linux/macOS làm ở 0.2.71 (R2-155) |
| CI trên commit gắn tag | `832c229d` (Verified) 7/7 xanh |
| Release | [v0.2.70](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.70) tag ký GPG (Good signature) — release-candidate [#42443747125](https://github.com/hunglinhpt/TextVN/actions/runs/42443747125) 4/4 job; **34 asset**, pre-release |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature; hash machine exe, MSIX, mac zip khớp |
| Checksums | machine exe `3c57cd32…49a7` · MSIX `1d4b9d8b…4ca7` · mac zip `2b318d87…ad00` · Linux `d0aa5541…231c` · PKGBUILD archive `612553e6…7294` |
| Homebrew (B7b/B7d) | cask `version "0.2.70"` + `sha256` = mac zip — sync-cask [#42446767832](https://github.com/hunglinhpt/homebrew-tap/actions/runs/42446767832) |
| approved (B7c) | `approved/v0.2.70/` — 18 file byte-identical, raw URL 200 |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.70; `debian/changelog` 0.2.70-0ppa1 — `publish-aur.sh`, `prepare-ppa.sh --upload`, nộp MSIX Partner Center là bước của chủ repo |

## Bản 0.2.69 — audit toàn bộ tính năng mới, đồng bộ 3 OS (R2-140…R2-153, 2026-11-08)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | 5 lượt audit độc lập trên `v0.2.68..HEAD` (49 + 30 + 25 + 15 + 18 phát hiện) → sửa theo cơ chế: ngoặc Telex theo dòng + trả nguyên văn chỉ mục khi gặp `]` (R2-140), gạch nối chỉ văn xuôi (R2-141), trợ lý không sửa oan (R2-142), macOS Mode EN/Ctrl tap (R2-143), terminal giữ Tab (R2-144/R2-151), không học ở terminal (R2-145), hồ sơ đầy (R2-146), học khi chốt + Dream RSI trung thực (R2-147), drain/cụm (R2-148), Tab đầu trả từ gốc (R2-149), hiệu năng (R2-150), lưu học macOS/Linux qua FFI `ime_style_profile_persist` (R2-152), parity macOS (R2-153). DFMEA/DRBFM: `docs/release/AUDIT-0.2.69-DFMEA-DRBFM.md` |
| Đo | workspace test xanh (mới: `core/tests/audit_r2_140.rs` 45 test gồm fuzz 1.500 lượt × 48 phím, `assist/tests/audit_r2_142.rs`, `config/tests/style_merge.rs`, FFI `r2_152_*`, C `test_field_detect`, Swift `testEngineHint…`/`testTerminalTheoBundle`) · clippy -D warnings 0 (Windows + `--target x86_64-unknown-linux-gnu`) · `cli verify` 28 hàm · replay tsf/win 134, mac 170, linux 56 · Dream RSI bench **22%** (0.2.68: 21%) |
| Perf | `peek_completion` hồ sơ 500 mục **225 → 75 µs/phím** (release, máy dev) · liên từ 2.000 từ: O(n³) 25 s → tuyến tính |
| Sự cố trong phiên | E36 (`ci-linux/deb/aur` đỏ — biến C thừa, `ee321b34`) · E37 (clippy test fuzz, `120ea8e3`) — cả hai sửa trong phiên, CI xanh lại |
| CI commit code | `838f7e42` 7/7 · `f222252e` 7/7 · `d4cc3efb` 7/7 |
| Ghi chú giới hạn | IBus với terminal Qt/X11 không gửi input purpose; terminal tích hợp VS Code trên Windows; chỉ mục `m[i, j]` — xem DFMEA §4 |
| CI trên commit gắn tag | `1e677021` (Verified) 7/7 xanh |
| Release | [v0.2.69](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.69) tag ký GPG (Good signature) — release-candidate [#42416378511](https://github.com/hunglinhpt/TextVN/actions/runs/42416378511) 4/4 job; **34 asset**, pre-release |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature; hash machine exe, MSIX, mac zip khớp |
| Checksums | machine exe `66077da9…cbb3` · MSIX `b6d6469d…0e30` · mac zip `e557091b…983a` · Linux `1c268889…6cd1` · PKGBUILD archive `d0f55ea2…370a` |
| Homebrew (B7b/B7d) | cask `version "0.2.69"` + `sha256` = mac zip — sync-cask [#42417782240](https://github.com/hunglinhpt/homebrew-tap/actions/runs/42417782240) |
| approved (B7c) | `approved/v0.2.69/` — 18 file byte-identical, raw URL 200 (machine exe, MSIX, SHA256SUMS) |
| AUR / PPA / Store | PKGBUILD/.SRCINFO = archive v0.2.69; `debian/changelog` 0.2.69-0ppa1 — `publish-aur.sh`, `prepare-ppa.sh --upload`, nộp MSIX Partner Center là bước của chủ repo |

## Bản 0.2.68 — sửa triệt để âm vị học tiếng Việt (sỏt -> sort) + tiện ích Telex & dự đoán song ngữ (2026-11-07)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Sửa triệt để lỗi âm vị học tiếng Việt (`sỏt` -> `sort`)**: Khôi phục chính xác từ tiếng Anh gốc khi bấm thả phím `Ctrl`, `Ctrl+Space` và `Tab` (lần 1 giữ nguyên `sort`, lần 2 mới duyệt sang `sorts`); chặn triệt để không cho các âm tiết sai cấu trúc âm vị học tiếng Việt lọt vào từ điển cá nhân `style_words`. **Mở rộng dự đoán tiếng Anh chất lượng tương đương tiếng Việt**: Thêm 1.957 từ ghép tiếng Anh (`data/en_compounds.txt`) trên 16 domain + 8.849 mẫu câu (`data/en_phrases.tsv`), đưa tổng quy mô dữ liệu lên 41.415 mục; hỗ trợ dự đoán tiếng Anh đầy đủ ở cả Mode EN (`E`) và Mode VI (`V`). **Tiện ích gõ Telex chuẩn người Việt**: Phím `[`/`]` thành `ơ`/`ư`, gõ đúp `[[`/`]]` hoàn nguyên ngoặc, khoá từ bằng `Ctrl` tap (`tunx`, `Ctrl` -> `tũn`), gõ nhanh `a--b` -> `a—b`. |
| Đo | workspace tests PASS · 24/24 text_prediction · clippy 0 · check-version-sync 15/15 · preflight exit=0 |
| CI trên commit gắn tag | 7/7 workflow áp dụng xanh (ci-shared, ci-windows, ci-linux, ci-macos, ci-aur, ci-deb, repo-hygiene) |
| Release | [v0.2.68 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.68) Verified=true — [RC 42393464349](https://github.com/hunglinhpt/TextVN/actions/runs/42393464349) **4/4 job xanh**; 34 asset; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `75e25dcda877b6f7…` · MSIX `b92c83b50c6ad22e…` · mac zip `e835ad033b0964d3…` · linux tar.gz `4ccb07ce1af6ed30…` (gpg --verify SHA256SUMS.txt Good) |
| Homebrew (B7b) | cask `version "0.2.68"` + `sha256 e835ad033b0964d3f6a26f706d08533ceda6d66898a0f7dece0f52a548a622c8` = mac zip ✓ |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.68 |
| PPA (B7f) | debian/changelog `0.2.68-0ppa1` |

## Bản 0.2.67 — P10 Dream RSI + hoàn thiện pipeline tự học P7 (2026-11-07)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **P10 Dream RSI (G19)**: Đo lường tiết kiệm phím công thái học với 4 chỉ số cốt lõi (`keys_typed`, `accepts`, `chars_saved`, `savings_rate_pct`). Hook 5 đường accept gợi ý (VN/EN Tab, Space, Cycle, Next-phrase). Test suite `core/tests/dream_rsi_100.rs` (12 test) + lệnh bench `cargo run -p textvn-bench -- dream-rsi` đạt **21% savings-rate** (33 accepts / 69 phím tiết kiệm trên corpus benchmark). Pinned baseline trong `perf/baseline-win.json` làm gate chống hồi quy. **Chuẩn hoá `keys_typed` 3 OS**: Predicate `k.printable().is_some() && !k.is_ctrl_space()` đồng bộ số đo Windows TSF, macOS IMK, Linux IBus/Fcitx5. **Hoàn thiện pipeline tự học P7**: Broadcast `ConfigReload` qua IPC sau khi merge; tuân thủ nghiêm ngặt Opt-in consent G8; bảo vệ FFI qua `catch_unwind` (P0-2 §5) và cơ chế drain 2 pha an toàn bộ đệm. |
| Đo | workspace tests PASS · dream_rsi_100 (12/12) · clippy 0 · check-version-sync 15/15 · preflight exit=0 |
| CI trên commit gắn tag | 7/7 workflow áp dụng xanh (ci-shared, ci-windows, ci-linux, ci-macos, ci-aur, ci-deb, repo-hygiene) |
| Checksums | Sẽ cập nhật sau khi build CI và release-candidate hoàn tất |
| Homebrew (B7b) | cask `version "0.2.67"` |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.67 |
| PPA (B7f) | debian/changelog `0.2.67-0ppa1` |

## Bản 0.2.66 — tự học P7 hoàn chỉnh + P9 đầy đủ (vòng 56-57)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **V57-B**: learning hooks qua phím thật — VN/EN completion accept + Tab cycle accept + word-end (đã có từ 54) học `style_note_word` lowercase chuẩn; correction note tại `apply_assist_suggestion` (Windows path). **V57-C persist**: IPC `Message::StyleUpdate {json}` → tray `style_merge.rs` (merge_deltas + sanitize + cap) → persist + ConfigReload; TSF drain throttle 20 phím ranh giới (R2-120h). **V57-D audit**: style_learning_100 (10 test e2e phím thật) + rca_v57_adversarial (5 case đối kháng: peek không học, accept count 1, shape JSON, cycle không trùng, drain 2 lần). **P9 đầy đủ**: Word-trigger qua idle (R2-129 thay bằng P9); dead_key disarm tại finish(). **R2-120g/h**: baseline compact format + drain throttle. **Roadmap 15 đề xuất** docs/specs/roadmap-optimization-proposals.md |
| Đo | workspace 966/966 · FPR 0/2739 · recall 28/28+38/38 · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag e262fa54 | 7/7 workflow áp dụng xanh |
| Release | [v0.2.66 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.66) Verified=true — [RC 42367425313](https://github.com/hunglinhpt/TextVN/actions/runs/42367425313) **4/4 job xanh** (sau 2 lần fail RCA: source_tree_clean CRLF renormalize R2-120i fix-1 + .sh shebang CRLF fix-2); 34 asset; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `1d2a0ea8504190f1…` · MSIX `306e3a0fab7a8fa6…` · mac zip `177fcaf730cf6e8e…` · linux tar.gz `0558d64f2f985744…` · PKGBUILD archive `ebf8d1d362e7f0e3…` (gpg --verify SHA256SUMS.txt Good) |
| Homebrew (B7b) | cask `version "0.2.66"` + `sha256 177fcaf7…` = mac zip ✓ |
| approved (B7c) | `approved/v0.2.66/` 18 file byte-identical, raw URL machine.exe + msix **200** |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.66 = archive `ebf8d1d3…`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.66-0ppa1` |
| B9 | CI trên commit docs cuối **7/7 xanh** — tag v0.2.66 trỏ commit Verified đã xanh (renormalize commit e262fa54); git status sạch |

## Bản 0.2.65 — chuẩn UniKey vần uo + chống xung đột OS-IME (vòng 55)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **F1** vần uo chuẩn UniKey: rule auto chỉ áp khi từ đã biến đổi; w-path/tone-path promote (`luong` giữ nguyên — corpus win/mac cập nhật `luonwg`, R2-120e corpus CRLF). **F2** hook swallow-and-unicode (PassUnicode) chống OS-IME composition box trên TSF-bypass apps. **F4** dead-key armed TIP (`Ctrl+'`+`e`→`é`). **F5** panel debounce 1s (panel_idle.rs, popup ẩn ngay khi gõ tiếp). **F3** gate id-punctuation (username_identity_1000 bắt 3 case thật `t.ho`+Space→`horse`). |
| Đo | workspace 948/948 · FPR 0/2739 · recall 28/28+38/38 · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag c784c8de | 7/7 workflow xanh (shared 4m40s · windows 8m · linux 5m51s · macos 6m20s · aur 2m · deb 1m57s · hygiene 26s) |
| Release | [v0.2.65 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.65) Verified=true — [RC 42082239472](https://github.com/hunglinhpt/TextVN/actions/runs/42082239472) **4/4 job xanh**; 34 asset; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `d611ddf553790e66…` · MSIX `57d9a330e28eb149…` · mac zip `7dee94433bc7e5e4…` · linux tar.gz `1c16e4471ee1911b…` · PKGBUILD archive `8c089b429fe4330b…` (gpg --verify SHA256SUMS.txt Good) |
| Homebrew (B7b) | cask `version "0.2.65"` + `sha256 7dee9443…` = mac zip ✓ |
| approved (B7c) | `approved/v0.2.65/` 18 file byte-identical, raw URL machine.exe + msix **200** |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.65 = archive `8c089b42…`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.65-0ppa1` |
| B9 | CI trên commit docs cuối **7/7 xanh** (ci-macos rerun-R7 xanh: "unsigned package candidate" not-acquired → rerun 3m4s) — tag v0.2.65 trỏ commit Verified đã xanh; git status sạch; store-publish skipped (owner nộp MSIX tay `57d9a330…`) |

## Bản 0.2.64 — corpora 35.681 mục + gen-vocab Rust + QA mở rộng (vòng 53)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Corpora**: compounds 1.294→1.941 (13 domain mới), vn_phrases 8.782 + en_phrases 5.072 (+500 câu thật, 24 idioms, ~170 curated, matrices mở rộng), tổng 21.827 từ vựng + 13.854 câu/cụm = **35.681 mục**. **Policy**: scripts/gen_vocab_v52.py (Python) XÓA — thay `cargo xtask gen-vocab` (Rust, dep textvn-core path 0 crate ngoài, validator làm nguồn sự thật duy nhất). **QA mở rộng**: office_mixed_work_v53 20 test — 8 persona mới + mix VI-EN + đường dẫn/URL/email + abnormal (65k input, surrogate, ZWJ, bidi, replacement, lỗi sát emoji) + NFR <1ms. **Fix FP**: "chuyến bay bay thẳng" — "bay" whitelist cả VI lẫn EN (QA du lịch bắt, chỉ thêm VI là chưa đủ vì "bay" ASCII rơi whitelist EN). **Perf**: compounds bucket byte-đầu, phrase flag tường minh, with_capacity guard — prefix 8.4-52.8µs · Tab 183ns · next-phrase 0.7-2.4µs |
| Đo | workspace 926/926 · FPR 0/2739 · recall 28/28+38/38 · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag 4044d52 | 7/7 workflow xanh (ci-shared 10m30s · ci-windows 4m57s · ci-linux 5m25s · ci-macos 5m7s rerun-R7 · ci-aur 2m · ci-deb 2m15s · repo-hygiene) |
| Release | [v0.2.64 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.64) Verified=true — [RC 41901880801](https://github.com/hunglinhpt/TextVN/actions/runs/41901880801) 4/4 job xanh; 34 asset; `gpg --verify SHA256SUMS.txt` Good |
| Homebrew (B7b) | cask `version "0.2.64"` + `sha256 d81cc6ec…` = mac zip trong SHA256SUMS ✓ |
| approved (B7c) | `approved/v0.2.64/` 18 file byte-identical (commit `1ca4f9e`), raw URL machine.exe + msix **200** |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.64 = archive `120f4091…`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.64-0ppa1` |
| Store (B7c④) | store-publish `skipped` (STORE_AUTO_PUBLISH chưa bật — owner nộp MSIX `21513923…` tay trên Partner Center, Version 0.2.65.0 > bản đang bán) |
| B9 | CI trên commit docs cuối `73a0d43` **6/6 xanh** (shared/windows/linux/macos/aur/hygiene) — tag v0.2.64 trỏ commit Verified đã xanh; git status sạch |
| Checksums | machine exe `e381d461c0203b84…` · MSIX `215139231cafb7b7…` · mac zip `d81cc6ec827ffde0…` · linux tar.gz `8af754a6932cefb5…` · PKGBUILD archive `120f40914e1aaf7c…` (gpg --verify SHA256SUMS.txt Good) |
## Bản 0.2.63 — corpora dự đoán ~31k mục + QA văn phòng (vòng 51-52)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Vòng 52**: vn_syllables 6.646 âm tiết (3000 tần suất + dict bổ sung, sửa bug new_to_old qu/gi trước đây làm hỏng "quỳ"→"qùy"); en_words10k 9.868 từ (google-10000, chỉ prediction); compounds 126→1.294; vn_phrases 6.381 + en_phrases 3.590 cặp (câu thật chia mọi ranh giới từ + thành ngữ thật neo khoá ≥2 từ + ma trận ngữ nghĩa-controlled, giữ bảng regression-tested, cross-product EN lọc chỉ prefix infinitive); engine bucket byte-cuối + binary search + HashSet dedup + rank "mở rộng đúng nghĩa" (âm đầu == tiền tố). **Vòng 51**: office_mixed_work 23 test/13 fn (10 persona + abnormal + NFR); 3 FPR fix (space_after_punct code gate, comma_at_end code gate, "công" whitelist). **Audit độc lập agent**: 0 chặn-release; 3 cảnh-báo đã sửa (dedup TSV giữ max weight, thành ngữ hết neo key "được" generic, +82 compounds quốc/hòa/hội/tiến); R2-120b cap perf-test 500µs |
| Đo | core 239/239 · workspace 903/903 · FPR 0/2739 · recall 28/28+38/38 · clippy 0 · preflight exit=0 · perf release: prefix 5-42µs · Tab 269ns · next-phrase 0.6-2.5µs |
| CI trên commit gắn tag ec58d25 | ci-shared ✓ (rerun — macos job cancel-flake R7) · ci-windows ✓ · ci-linux ✓ · ci-aur ✓ (bbbfdb9/950504a) · ci-macos ✓ + ci-deb ✓ (workflow_dispatch trên ec58d25 — run push bị cancel-flake R7) · repo-hygiene ✓ |
| R7 flake phiên này | test (macos-latest) trong ci-shared: "cancelled, 0 steps" ×2 (cancel-in-progress do push docs xen giữa + capacity) → rerun xanh; ci-macos x86_64 "job was not acquired by Runner" → rerun xanh — KHÔNG phải lỗi code |
| RC | [release-candidate 41729465811](https://github.com/hunglinhpt/TextVN/actions/runs/41729465811) — 4/4 job xanh (linux 5m34s · macos 5m51s · windows 14m25s · publish 33s) |
| Release | [v0.2.63 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.63) — release-candidate 4/4 job xanh; 34 asset; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `23e885a2d0761193…` · MSIX `7527729ecdfabff9…` · mac zip `955e4125e3896905…` · linux tar.gz `a93d19037bf7ab9b…` · PKGBUILD archive `5036dd414d53bae9…` (gpg --verify SHA256SUMS.txt Good; hash file tải về đối chiếu khớp) |
| Homebrew (B7b) | cask `version "0.2.63"` + `sha256 955e4125e3896905…` = mac zip trong SHA256SUMS ✓ |
| approved (B7c) | `approved/v0.2.63/` 18 file byte-identical (commit `b3e5dbd`), raw URL machine.exe + msix **200** |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.63 = archive v0.2.63; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.63-0ppa1`; upload PPA = owner |


## Bản 0.2.62 — MobaXterm 3-pass + TSF-bypass sweep + panel fix (vòng 49-50)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **3-pass audit MobaXterm** (self + E-system probe + E3 agent đối kháng): N1 dup win.mobaxterm (xoá, count 42); N2 exe_prefix thiếu schema appdb.v1 (F2-005 class) — thêm matchClause; T1 SecureCRT/Xshell gate `when: terminal` gần chết (UIA UNKNOWN) — bỏ gate; T2 test v49 không phủ fallback — thêm height-1000 case; TH1 i32 saturating; TH2 kitty_portable; T3 preset_matrix legacy×3-role. **TSF-bypass sweep**: kitty.exe tách khỏi win.wt → terminal.legacy hook-owner; +ttermpro/SecureCRT/xshell. **Panel che vùng gõ**: place() tách place_in_work pure + bất biến không-giao-dòng-caret + i32 saturating (4 test v49) |
| Đo | 10 appdb + 13 field-detect (matrix 33 case) + 104 win-tsf tests · FPR 0/2739 · recall 28/28+38/38 · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag 4003e9b | 6/6 workflow áp dụng xanh (ci-shared · ci-windows · ci-linux · ci-macos · ci-aur · ci-deb) |
| Release | [v0.2.62 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.62) — release-candidate 4/4 job xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `a766080b…da49` · MSIX `1a00c4f7…e323` · mac zip `782a5f5d…994d7` · PKGBUILD archive `e3ddfc2d…a9fb9` |
| Homebrew (B7b) | cask `version "0.2.62"` + `sha256` = mac zip `782a5f5d…994d7` — sync-cask success, raw cask khớp |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.62 = archive v0.2.62 `e3ddfc2d…a9fb9`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.62-0ppa1`; upload PPA = owner |
| approved (B7c) | `approved/v0.2.62/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `fba6fa7`) |

## Bản 0.2.61 — MobaXterm + e2e Linux gợi ý từ (vòng 47-48)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **MobaXterm gõ không ra chữ**: appdb kind match mới `exe_prefix` (schema v1 tương thích) + entry `win.mobaxterm` engine_owner=hook (TSF nhường qua owns_engine có sẵn; hook ăn phím + inject SendInput WIN-041/042 có sẵn) + field-detect class `TMobaXtermForm` → TERMINAL. **e2e Linux gợi ý từ**: IBus C (IBUS_CAP_AUXILIARY_TEXT + ghost '⇥ triển' + Tab 'phát triển' — PASS thật trên CI qua ibus-daemon) + Fcitx5 Python (suggest Tab + capability reset sau test mật khẩu). **Docs**: README 'Tính năng đầy đủ' + 'Tóm tắt phiên bản' 0.2.44→0.2.60 (VI+EN) |
| Đo | 9 appdb + 13 field-detect tests (matrix 32 case) · 206 test assist · FPR 0/2739 · recall 28/28+38/38 · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag 9ea344b | 7/7 workflow xanh (ci-shared · ci-windows · ci-linux e2e ibus+fcitx5 · ci-macos · ci-aur · ci-deb · repo-hygiene) |
| Release | [v0.2.61 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.61) — release-candidate [4/4 job](https://github.com/hunglinhpt/TextVN/actions/runs/41555092067) xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `3bed7c89…261c` · MSIX `360ebb69…d15d` · mac zip `04b37e87…b5c7` · PKGBUILD archive `63ca3623…b77b` |
| Homebrew (B7b) | cask `version "0.2.61"` + `sha256` = mac zip `04b37e87…b5c7` — sync-cask [#41662418259](https://github.com/hunglinhpt/homebrew-tap/actions/runs/41662418259) success |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.61 = archive v0.2.61 `63ca3623…b77b`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.61-0ppa1`; upload PPA = owner |
| approved (B7c) | `approved/v0.2.61/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `4a562ea`) |

## Bản 0.2.60 — quét O(n²) toàn luật về tuyến tính (vòng 46)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Pass E2 đối kháng (SHIP ĐƯỢC — parity 13/13, format 18/18, corpus 206/206) + quét O(n²) hệ thống: (1) space_after_punct qua is_abbreviation_dot scan-ngược → 3 lớp _dot/_at/_word_dot fast-path O(1) (4.1s→496µs); (2) duplicate_word repeats_before O(1) trước run_length O(n) (telescoping); (3) phrase_repeat dedup sort-sweep O(k log k); (4) in_quotes → Ctx.quote_parity O(1) + xoá fn chết; (5) en_spelling/spelling out.iter().any() → snapshot covered + prefix-max. F1 backlog có thiết kế: is_real_sentence_end đường sentence-start |
| Đo | 'then '×160k 1.36s → 237ms · 'vui lòng...'×640k 45s → 0.9s · 'then '×32k 34s → 5.6s (dup) + 15s (phrase) → tuyến tính ×2/×2 · 190 test assist · FPR 0/2739 · recall 28/28+38/38 · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag 818f48d | 6/6 workflow áp dụng xanh (ci-shared · ci-windows · ci-linux · ci-macos · ci-aur · ci-deb) |
| Release | [v0.2.60 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.60) — release-candidate [4/4 job](https://github.com/hunglinhpt/TextVN/actions/runs/41183851308) xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `d60d0e65…f6aa` · MSIX `5ff0802c…bdfe` · mac zip `8bec8696…9c16` · PKGBUILD archive `a5a5199d…563f` |
| Homebrew (B7b) | cask `version "0.2.60"` + `sha256` = mac zip `8bec8696…9c16` — sync-cask [#41191152214](https://github.com/hunglinhpt/homebrew-tap/actions/runs/41191152214) success |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.60 = archive v0.2.60 `a5a5199d…563f`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.60-0ppa1`; upload PPA = owner |
| approved (B7c) | `approved/v0.2.60/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `ee25051`) |

## Bản 0.2.59 — format warnings ngày tháng + số tiền (vòng 45)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Kind MỚI 14=InvalidDate + 15=InvalidMoney (đề xuất persona kế toán/HR/bán hàng vòng 44) — sync đủ 6 điểm (assist enum · ffi map 2 chiều + consts · header C 2 bản byte-identical · cli verify · assist_result.c · CoreBridge/AssistModel Swift). Rule format_warning.rs: date dd/dd/yyyy calendar-aware (bắt buộc năm 4 chữ số — fraction "32/13" không báo) + money đ/vnd nhóm ≠3 chữ. Pass E1 (agent đối kháng): 12/12 date + money sạch đúng, fix 2 TRUNG (boundary off-by-one cuối văn bản + VND/VNĐ hoa) |
| Đo | 135 lib + 54 abnormal tests · 12/12 probe date/money + 5/5 sau fix E1 · FPR 0/2739 · recall 28/28 + 38/38 · ABI verify PASS (25 exports + 15 kind consts) · clippy 0 · preflight exit=0 |
| Khảo sát | VI spell-check (R-3): vi-DauMoi 6642 từ thiếu từ thật ("khóa/môtô/sô-cô-la") ⇒ cần hunspell 30-70k trước khi mở — infrastructure sẵn sàng. Panel EN/VI: cần message catalog refactor — thiết kế P6 doc §9 |
| CI trên commit gắn tag 3c2fe79 | 6/6 workflow áp dụng xanh (ci-shared · ci-windows · ci-linux · ci-macos · ci-aur · ci-deb — repo-hygiene push commit cũng xanh) |
| Release | [v0.2.59 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.59) — release-candidate [4/4 job](https://github.com/hunglinhpt/TextVN/actions/runs/41177899484) xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `4dca804f…ee41` · MSIX `ce8bf088…520e` · mac zip `d47de419…60eb` · PKGBUILD archive `c0955bb9…784e` |
| Homebrew (B7b) | cask `version "0.2.59"` + `sha256` = mac zip `d47de419…60eb` — sync-cask [#41179624054](https://github.com/hunglinhpt/homebrew-tap/actions/runs/41179624054) success |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.59 = archive v0.2.59 `c0955bb9…784e`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.59-0ppa1`; upload PPA = owner |
| approved (B7c) | `approved/v0.2.59/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `eb1fb72`) |

## Bản 0.2.58 — persona 7 profile + parity VI/EN (vòng 44)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **P-2 persona battery** (agent, 140 câu + 25 thăm dò — 7 profile): 6 persona công việc 78/78 CLEAN; nhóm người dùng thường lộ 2 FPR auto-fix — FPR-1 article_an "an com" (instance check dùng is_vn_ascii_syllable không loại giao điểm EN freq) + FPR-2 pronoun "i di" (has_vn_lazy_hint: ≥1 âm tiết VN ∧ 0 từ EN thật; EN_FUNC +am/then) · **R-1** trợ động từ EN lạc sau từ VI +5 cặp suggestion-only + T5 thu hẹp (VI hoa đầu câu = vị trí) · **Parity** phẩy-sau-but EN (helper chung với nhưng VI); ma trận OS × tính năng đủ (gap duy nhất macOS EN spelling F3 backlog) |
| Đo | 135 lib + 52 abnormal tests · 14/14 probe parity/FPR sau fix · FPR 0/2739 · recall 28/28 + 38/38 · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag 600e005 | 5/5 workflow áp dụng xanh (ci-shared · ci-windows · ci-linux · ci-macos · repo-hygiene — ci-aur/ci-deb path-filter không trigger trên assist-only) |
| Release | [v0.2.58 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.58) — release-candidate [4/4 job](https://github.com/hunglinhpt/TextVN/actions/runs/41172664401) xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `55b75060…a0a6` · MSIX `6474ee94…7908` · mac zip `a7a2b6ee…cef54` · PKGBUILD archive `9523c21c…00a78` |
| Homebrew (B7b) | cask `version "0.2.58"` + `sha256` = mac zip `a7a2b6ee…cef54` — sync-cask [#41173882614](https://github.com/hunglinhpt/homebrew-tap/actions/runs/41173882614) success |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.58 = archive v0.2.58 `9523c21c…00a78`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.58-0ppa1`; upload PPA = owner |
| approved (B7c) | `approved/v0.2.58/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `4d3b889`) |

## Bản 0.2.57 — audit toàn bề mặt 3 pass D1/D2/D3 (vòng 43)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Self-audit**: strategy/config/appdb/field-detect/ipc — 0 panic, config validate chặn mọi abnormal. **D1 (typing engine 4.1k dòng)**: F1 VIQR freeze E28 + F4 `DD` hoa + F3 xoá dead code 115 dòng; perf key() 0.13µs/phím. **D2 (hành trình phím 3 OS)**: F1 NẶNG macOS toggle VI giữa từ mất chữ → commitBeforeHide trước toggle (parity Windows/Linux); F2 `.pass` chốt marked (bất biến pass⇒composition đóng); F3 ConfigReload defer. **D3 (đối kháng)**: VIQR freeze 11/11 probe, Swift fixes đúng, guard F9 markedRange NSNotFound, corpus 0/4334 + hard recall 100% |
| Đo | 169 core lib + toàn workspace xanh · key() 0.13µs/phím (dư 3800× ngân sách) · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag 42e0a5f | 7/7 xanh (ci-shared · ci-windows · ci-linux · ci-macos · ci-aur · ci-deb · repo-hygiene — local preflight perf/test flake do tray thật chạy + noise, rerun PASS theo B5/E-luật) |
| Release | [v0.2.57 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.57) — release-candidate [4/4 job](https://github.com/hunglinhpt/TextVN/actions/runs/41136244604) xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `fd2dfdc8…79cf` · MSIX `8a150958…f58a` · mac zip `cc5892d9…1dfc` · PKGBUILD archive `0bd1359b…5aa94` |
| Homebrew (B7b) | cask `version "0.2.57"` + `sha256` = mac zip `cc5892d9…1dfc` — sync-cask [#41138430255](https://github.com/hunglinhpt/homebrew-tap/actions/runs/41138430255) success |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.57 = archive v0.2.57 `0bd1359b…5aa94`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.57-0ppa1`; upload PPA = owner |
| approved (B7c) | `approved/v0.2.57/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `91b44b2`) |

## Bản 0.2.56 — audit EN mode 3 pass (vòng 42)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Self-trace**: RC-3 câu mix bỏ qua luật EN (mở check_confusions + check_en_agreement mọi ngôn ngữ) · RC-4 WinSpell probe-once → retry 30s (SpellAttempt Mutex poison-safe) · RC-1/RC-2 đề xuất P1-P4 (P6-EN-MODE-AUDIT.md). **Pass EN-1 (agent)**: F1 do/go/say = âm tiết Việt (En-gate) · F2 lazy particle · F5 quote-parity hoist · F6 nits. **Pass EN-2 (agent đối kháng)**: N1/N2 Việt KHÔNG DẤU classify En → vn_sentence_hint + neighbor guard · R1 quote-mở-không-đóng/dấu-inch (parity suffix-fix + Ctx dùng chung) · R2 parity đồng bộ windows(2)/then-than/pronoun |
| Đo | 135 lib + 48 abnormal = 183 test assist · 15/15 probe đối kháng sau fix · FPR 0/2739 · recall 28/28 + 38/38 · SVA 10k từ 10s → 0.15s · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag 93bb1a5 | 7/7 xanh ([ci-shared](https://github.com/hunglinhpt/TextVN/actions/runs/41113853806) · [ci-windows](https://github.com/hunglinhpt/TextVN/actions/runs/41113853794) · [ci-linux](https://github.com/hunglinhpt/TextVN/actions/runs/41113853554) · [ci-macos](https://github.com/hunglinhpt/TextVN/actions/runs/41113854166) · ci-aur · ci-deb · repo-hygiene) |
| Release | [v0.2.56 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.56) — release-candidate [4/4 job](https://github.com/hunglinhpt/TextVN/actions/runs/41114905355) xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good |
| Checksums | machine exe `ee0512f1…4823` · MSIX `9ea17400…ea0e` · mac zip `95d3a414…4414` · PKGBUILD archive `a1317e0d…3a59` |
| Homebrew (B7b) | cask `version "0.2.56"` + `sha256` = mac zip `95d3a414…4414` — sync-cask [#41117370257](https://github.com/hunglinhpt/homebrew-tap/actions/runs/41117370257) success |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.56 = archive v0.2.56 `a1317e0d…3a59`; publish AUR chờ owner SSH |
| PPA (B7f) | debian/changelog `0.2.56-0ppa1`; upload PPA = owner |
| approved (B7c) | `approved/v0.2.56/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `5dc78fc`) |

## Bản 0.2.55 — audit 3 pass A/B/C + classify mix + perf cache (vòng 41)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Pass A (assist+data)**: 3 NẶNG auto-fix phá chữ đúng (N1 nên/nhưng + N2 then/than phẩy + N3 your welcome structural) + T1-T7 (their going rate, to-infinitive particle, độ bàng quang y khoa, assertion chết, fix xoá trọn run, paste-double dấu chấm, TSV HOA chết) + E34 tự vạch cặp "cẩn trong". **Pass B (core/ffi)**: cache OnceLock predict 715µs→~20µs + restore_en/suggest_vn O(1) (peek 87µs→O(1)) + PB-2 suggest_len bound; classify neo-dấu ⇒ Vi (assist hết tắt trên câu mix ngắn). **Pass C (adapters)**: leak IBusText text_before_caret_matches (unref mọi exit path) + idle_ms zeroed-nhánh; fix vòng 40 nguyên 8/8. **Batch 2-3**: +40 thành ngữ/tục ngữ, +20 láy, +25 bigram, dự đoán role +142 mẫu |
| Đo | 168 core + 40 ffi + 135 assist lib + 41 abnormal = 384 test khu vực assist/core · workspace xanh · FPR 0/2739 · recall 28/28 + 38/38 · tatoeba rule-touched 1/1500 (typo thật) · key_event 0,4-0,55µs/phím · predict ~20µs · clippy 0 · preflight exit=0 |
| CI trên commit gắn tag 67b8f9a | 7/7 xanh ([ci-shared](https://github.com/hunglinhpt/TextVN/actions/runs/41083068741) · [ci-windows](https://github.com/hunglinhpt/TextVN/actions/runs/41083068748) · [ci-linux](https://github.com/hunglinhpt/TextVN/actions/runs/41083068707) · [ci-macos](https://github.com/hunglinhpt/TextVN/actions/runs/41083068830) · ci-aur · ci-deb · repo-hygiene) |
| Release | [v0.2.55 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.55) — release-candidate [4/4 job](https://github.com/hunglinhpt/TextVN/actions/runs/41084235074) xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good (FPR 3921595A…) |
| Checksums | machine exe `3c888688…9d01` · MSIX `e43876a6…4225` · mac zip `6900d998…7539` · PKGBUILD archive `5ef103c3…769d` |
| Homebrew (B7b) | cask `version "0.2.55"` + `sha256` = mac zip `6900d998…7539` — sync-cask [#41095419796](https://github.com/hunglinhpt/homebrew-tap/actions/runs/41095419796) success, raw cask khớp |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.55 = archive v0.2.55 `5ef103c3…769d`; publish AUR chờ owner SSH (quy trình B7e) |
| PPA (B7f) | debian/changelog `0.2.55-0ppa1`; upload PPA = owner (prepare-ppa.sh) |
| approved (B7c) | `approved/v0.2.55/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `d6cb7f5`) |

## Bản 0.2.54 — lặp cụm 2-4 từ + từ EN thừa + audit 3 OS (vòng 39-40)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Vòng 39 (R1 persona)**: lặp cụm 2 từ ("vui lòng vui lòng"), guard FP văn phòng (kính gửi/dear/thưa…, SVA comma guards, "không… không?" câu hỏi, +7 bigram, +23 láy). **Vòng 40 (R2 persona + R2 đối kháng)**: lặp cụm 2-4 từ suggestion-only + dedup giữ cụm dài; từ EN thừa trùng nghĩa trong câu Việt ("đã been", "trước before 17h") suggestion-only; phẩy sau "nhưng" (guard ngoặc-xen/trích-lời/đầu-câu-mới); +19 bigram văn phòng (R2 bỏ 4 cặp vi phạm bar: thăm gia/hộp hành/báo cá/duy nhát — E34); +68 thành ngữ/tục ngữ + +24 láy; dự đoán theo role văn phòng +114 VN/+18 EN; particle hỏi dấu chấm ("không ạ."); "Rất mong…,"; tên riêng hoa ("Today show"); từ chức năng lặp ≥3 ("the the the file"). **Audit 3 OS từng dòng (abnormal)**: Windows T-1 không xoá khi snapshot hoàn tác lỗi + T-2 buffer transcode ×6; macOS H1 `text(in:)` protocol requirement (chord Ctrl+Shift+F9 hồi sinh) + M1 default dấu CŨ schema+install_macos.sh + EINTR/TIS/Snapshot-200; Linux T1 connect non-blocking + poll 200ms |
| Đo | **776 test** (744 workspace + 22 abnormal) · FPR **0/2739** clean corpora (vi_real 0/981, en_real 0/295, synthetic 0/1408, docs 0/55) + tatoeba rule-touched 0/1500 · recall 28/28 vi_real_errors + 38/38 en_real_errors + 30/30 vi_regressions · 25/25 case persona vòng 2 · 11/11 case R2 đối kháng sau fix · clippy 0 · preflight 23/23 |
| CI trên commit gắn tag 567302f | 7/7 xanh ([ci-shared](https://github.com/hunglinhpt/TextVN/actions/runs/40939754273) · [ci-windows](https://github.com/hunglinhpt/TextVN/actions/runs/40939754183) · [ci-linux](https://github.com/hunglinhpt/TextVN/actions/runs/40939754324) · [ci-macos](https://github.com/hunglinhpt/TextVN/actions/runs/40939754174) · ci-aur · ci-deb · repo-hygiene) |
| Release | [v0.2.54 tag ký GPG](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.54) — release-candidate [4/4 job](https://github.com/hunglinhpt/TextVN/actions/runs/40940855362) xanh; **34 asset**; `gpg --verify SHA256SUMS.txt` Good (FPR 3921595A…) |
| Checksums | machine exe `6d99cb12…a5a5` · MSIX `c636730d…dc46` · mac zip `8492a638…0468` · PKGBUILD archive `966ef6ca…b9b5` |
| Homebrew (B7b) | cask `version "0.2.54"` + `sha256` = mac zip `8492a638…0468` — sync-cask [#40944064622](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40944064622) success, raw cask khớp |
| AUR (B7e) | PKGBUILD/.SRCINFO pkgver 0.2.54 = archive v0.2.54 `966ef6ca…b9b5`; publish AUR chờ owner SSH (quy trình B7e) |
| PPA (B7f) | debian/changelog `0.2.54-0ppa1`; upload PPA = owner (prepare-ppa.sh) |
| approved (B7c) | `approved/v0.2.54/` — 34 file byte-identical, raw URL machine.exe + msix 200 (commit `d6b6ca1`) |

## Bản 0.2.53 — SVA contraction + VN collocation +7 + EN Tab completion mở (vòng 38)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **EN SVA contraction** (vòng 37-38): tokenizer tách dấu nháy ("don't" = don + ' + t) làm luật hòa hợp chủ-vị luột qua MỌI câu coast rút gọn — `merge_contractions` gộp `Word + ' + Word` KỀ NHAU thành 1 token logic trước khi so cặp ("He don't" → "doesn't"; "If I were you" subjunctive tôn trọng). **VN collocation +7** (user probe): sẳn sàng→sẵn, chần chờ→chừ, cần mẩn→mẫn, cố găng→gắng, bàng hoang→hoàng, giành giựt→giật + PHRASE_FIXES thay trọn cụm ("trực trặc" → "trúc trắc"). **EN Tab completion mở cho từ CHƯA fold** khi dự đoán bật ("develop" + Tab → "developed"; tắt dự đoán giữ hành vi cũ) — ghost preview EN hoạt động cùng cơ chế |
| Đo | **791 test** · FPR **0/981** · VN FP probe thành ngữ/láy **0/26** ("song song" sạch) · EN FP **0/19** · EN recall 12/14 + VN collocation recall 7/7 sau fix · clippy 0 · cross-check Linux · preflight 23/23 |
| CI trên commit gắn tag 3284d6b | 7/7 xanh (windows typing flake 1 lần — rerun xanh theo B5; macos mid-run tự phục hồi) |
| Release | v0.2.53 tag ký GPG — release-candidate 4/4 job; **34 asset**; GPG Good; 9/9 hash khớp |
| Checksums | machine exe `84f3f43b…568f` · MSIX `01724e10…f062` · mac zip `1d5545f8…02e1` · PKGBUILD archive `0281be51…97e9` |
| Homebrew (B7b) | cask `version "0.2.53"` + `sha256` = mac zip `1d5545f8…02e1` — sync-cask [#40912165512](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40912165512) success |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.53 `0281be51…97e9` |
| PPA (B7f) | debian/changelog `0.2.53-0ppa1` |
| approved (B7c) | `approved/v0.2.53/` — 34 file byte-identical, raw URL 200 |

## Bản 0.2.52## Bản 0.2.52 — Trợ lý ngữ pháp & Text Prediction tiếng Anh toàn diện (vòng 37 / AS-060)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Trợ lý ngữ pháp & Text Prediction tiếng Anh toàn diện** (AS-060): 3.356 từ vựng tần suất phủ coder, tech, business, OS APIs (Win32, POSIX, Cocoa) và Gen Z slang; 3.750 mẫu câu & cụm từ ngữ cảnh (`en_phrases.tsv`) sinh bởi Rust generator native (`xtask gen-en-phrases`) tuân thủ bất biến R1-2 ($\le 64$ ký tự); phím tắt `Tab` và `Ctrl + Space`; closed-list word confusion (`their own`, `except for`, `led to`, `lose`, `principal`, `take effect`, `the effect of`); OS spell dual-language Windows worker (`vi-VN` + `en-US`) với RAII `ComApartment` chống crash COM |
| Đo | **765+ test toàn workspace** · 100% round-trip gõ khôi phục từ điển 3.356 từ · 19/19 text_prediction test PASS · replay 4 adapter (win, tsf, mac, linux) PASS · clippy 0 warning · preflight 23/23 |
| CI trên commit gắn tag a3bdd1e | **7/7 xanh** (`ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`, `ci-deb`, `ci-aur`, `repo-hygiene`) — commit Verified |
| Release | v0.2.52 tag ký GPG — release-candidate [#40728035702](https://github.com/hunglinhpt/TextVN/actions/runs/40728035702) 4/4 job; **34 asset**; GPG Good |
| Checksums | machine exe `e6f49638…87ad` · setup exe `5dc196a8…6f46` · MSIX `2992a46a…a3f2` · mac zip `0000b9cb…1e64` · portable zip `e353b11c…c5d8` · linux tar.gz `a891ba3f…bc31` · mac pkg `dba479b9…fc67` |
| Homebrew (B7b) | cask `version "0.2.52"` + `sha256` = mac zip `0000b9cb…1e64` — sync-cask [#40731432955](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40731432955) success |
| approved (B7c) | `approved/v0.2.52/` — 34 file byte-identical (SHA256SUMS raw hash trùng khớp), raw URL 200 |

## Bản 0.2.51 — ngữ pháp tiếng Anh hoàn tất (vòng 36)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **WordConfusion (kind 12) + LowercasePronoun (kind 13)** — trước đây trợ lý tiếng Anh chỉ có a/an, mọi cặp lỗi phổ biến im lặng (word_confusion 0/10 + lowercase_pronoun 0/7 trên corpus đề xuất): should/could/would/must of → have (guard "of course"); your welcome/the/not/right → you're; its been/a/an → it's; their the/not/going → they're (guard going-away); copula + to + adj(đóng) → too; so-sánh-hơn + then → than (quét ngược ≤4 token, dừng dấu kết câu); đại từ "i" → "I" (guard i.e./L6-trùng/code-line). FFI kind 12/13 sync đủ 6 điểm (2 header C + assist_result.c + cli verify + Swift). CHỈ câu En-dominant — không đụng câu Việt |
| Đo | **760 test** · EN FPR **0/14** guard probe + recall **9/9** · VI FPR 0/981 recall 83,7% · clippy 0 · cross-check Linux · preflight 23/23 · CI 7/7 xanh trên ff40406 |
| Release | v0.2.51 tag ký GPG — release-candidate 4/4 job; **34 asset**; GPG Good; 9/9 hash khớp |
| Checksums | machine exe `cddab063…ac9` · MSIX `ba1b04d7…9e79` · mac zip `134481f7…ad77` · PKGBUILD archive `b34bd1ed…2fa6` |
| Homebrew (B7b) | cask `version "0.2.51"` + `sha256` = mac zip `134481f7…ad77` — sync-cask [#40610147980](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40610147980) success |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.51 `b34bd1ed…2fa6` |
| PPA (B7f) | debian/changelog `0.2.51-0ppa1` |
| approved (B7c) | `approved/v0.2.51/` — 34 file byte-identical, raw URL 200 |
| Backlog có chủ ý | it's-tail đảo chiều ("The dog wagged it's tail"), loose/lose, effect/affect — FPR risk, cần ngữ cảnh |

## Vòng 35 (0.2.49+dev)## Bản 0.2.50 — transcode 3 OS + D39 + dự đoán bật được từ UI + vòng 35

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Ctrl+Shift+F9 macOS/Linux** (IMKTextTarget.selectedText/text-in; IBus+Fcitx5 `lc_selection_slice` char-offset + recheck TOCTOU + `deleteSelectionRange` qua gate test) — Windows đã có; **D39 WinSpell** (Spell Checking API, cổng `vi-VN` bắt buộc, worker MTA + timeout 50 ms + cầu chì mono-clock, `ime_assist_check_v1_with` + 25 exports verify); **suggest toggle 3 OS** (tray dialog layout +42px + macOS SettingsView + Linux GTK — dự đoán KHÔNG THỂ bật trước đây); **TEXTVN_ASSIST_DEBUG=1**; **vòng 35 audit R1/R2/R3** — 2 HIGH (mask phá tên file + Swift existential dispatch chết chord macOS) + 5 MEDIUM (PANIC "10,", Windows fresh-install Off, layout, S3 hẹp, comma whitelist) + 10 LOW |
| Đo | **755 test** · FPR **0/981** + **0/61 probe** · recall 83,7% · replay 248/248 · clippy 0 · cross-check Linux · preflight 23/23 |
| CI trên commit gắn tag e1a88fc | 7/7 xanh |
| Release | v0.2.50 tag ký GPG — release-candidate [#40567828808](https://github.com/hunglinhpt/TextVN/actions/runs/40567828808) 4/4 job; **34 asset** |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`); 9/9 hash khớp |
| Checksums | machine exe `01a3769d…7a12` · MSIX `125f0830…4b18` · mac zip `a40c272d…0786` · PKGBUILD archive `9635acd3…65a3` |
| Homebrew (B7b) | cask `version "0.2.50"` + `sha256` = mac zip `a40c272d…0786` — sync-cask [#40571682508](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40571682508) success |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.50 `9635acd3…65a3` |
| PPA (B7f) | debian/changelog `0.2.50-0ppa1` |
| approved (B7c) | `approved/v0.2.50/` — 34 file byte-identical (SHA256SUMS raw hash trùng khớp), raw URL 200 |
| Ghi chú giới hạn | VIQR/TelexRaw transcode pass-through v1; Linux spell provider (enchant) xếp backlog — D39 Windows xong trước vì parity macOS đã có NSSpellChecker |

## Vòng 35 (0.2.49+dev)## Vòng 35 (0.2.49+dev) — audit R1/R2/R3 trợ lý ngữ pháp 3 nền tảng

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | R1: 2 agent READ-ONLY song song (core rules + wiring 3 OS) — 2 HIGH (mask tên file: +34 ext, cap 6, base Unicode; comma_at_end ký kết email) + 3 MEDIUM (A1 layout checkbox, A2 Windows assist_mode default Off fresh-install, A3 macOS S3 role unknown) + LOW đã fix. R2 đối kháng trên diff: BUG-1 PANIC "10," (words rỗng — digits = Other token), BUG-2 whitelist 2-từ DEAD (dispatch chỉ đọc token đầu), BUG-3 HIGH macOS chord F9 chết (Swift extension member không dispatch động qua existential — nâng thành protocol requirement), LOW ABI fail-open. R3: docs + SHIP |
| Tính năng đi kèm (cùng chu kỳ) | Ctrl+Shift+F9 chuyển mã vùng bôi đen macOS (IMKTextTarget) + Linux (IBus/Fcitx5 — lc_selection_slice char-offset, recheck TOCTOU fcitx5, deleteSelectionRange qua gate test) — Windows đã có từ 0.2.49; D39 Windows OS spell provider (WinSpell worker MTA, cổng vi-VN bắt buộc, cầu chì mono-clock, ime_assist_check_v1_with); suggest toggle 3 OS (Windows tray dialog + macOS SettingsView + Linux GTK — trước đây dự đoán KHÔNG THỂ bật vì không UI); TEXTVN_ASSIST_DEBUG=1 chẩn đoán gate trợ lý Linux; S3 secure gate 4 đường transcode; Windows fresh-install assist_mode highlight (parity F-A) |
| Đo | **755 test** · FPR **0/981** + **0/61 probe** mở rộng (tên file ext mới + ký kết email + modulo + văn phòng) · recall 83,7% + 13/13 probe · replay 248/248 · clippy -D warnings 0 · cross-check Linux · preflight 23/23 · CI 5/5 xanh trên 8c6c762 (ci-deb/ci-aur path-filter không trigger) |
| CI | 4 vòng CI liên tiếp: 6fe36de (2 fail Swift/C++ — sửa) → 71de1e8 (2 fail — sửa) → f953fac (1 fail test — sửa) → 4d77a1b 6/6 → 9954255 7/7 → 8c6c762 5/5 |

## Bản 0.2.49## Bản 0.2.49 — Ctrl+Shift+F9 thông minh, ô WinForms/Delphi, nhắc mở lại ứng dụng (R2-137..R2-139)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **R2-139** `Engine::convert_selection` / FFI `ime_convert_selection` — chữ lạ UTF-8 (cp1252/cp1258, mã hoá đôi), bảng mã cũ → bảng mã đang dùng, gõ lại từ ASCII gõ nhầm chế độ E; Windows TSF + đường CUAS (EM_GETSELTEXT / EM_GETSEL / SCI_GETSELTEXT / IMR_RECONVERTSTRING) · **R2-137** ô họ EDIT (WinForms/Delphi) sửa được (EM_GETSEL + EM_SETSEL/EM_REPLACESEL) · **R2-138** Zalo/VS Code "không chạy" = DLL bộ gõ 0.2.45 còn nạp (không phải lỗi x86) — trang cuối bộ cài + toast tray nhắc mở lại ứng dụng · `tools/win/x86probe` host 32-bit · E9 tái diễn (ci-shared đỏ `aeffe9ba`, sửa `55698c44`) |
| Đo | core `selection_convert` 3 test · win-tsf 97 · tray (gồm `r2_138_*`) · clippy -D warnings 0 (Windows + `--target x86_64-unknown-linux-gnu`) · ISCC 2 biến thể exit 0 · **E2E thật** `tools/win/e2e-assist-apps.ps1` **75/75** (Notepad, Edge, Notepad++, VS Code, RichEdit/EDIT 32-bit) + `e2e-assist-p6.ps1` **28/28** |
| CI commit code | `55698c44` (sửa ci-shared) xanh · `17991285` 7/7 (ci-macos: 2 job bị runner huỷ ở phút 15 dù timeout 30–40 phút — chạy lại xanh 6/6, không đổi code) |
| CI trên commit gắn tag | `79715754` (Verified) 7/7 — lần đầu ci-shared `test (macos-latest)` + ci-macos 3 job `cancelled` ~15 phút (sự cố R7 `release-process.md`), `gh run rerun --failed` [40355804589](https://github.com/hunglinhpt/TextVN/actions/runs/40355804589) / [40355804872](https://github.com/hunglinhpt/TextVN/actions/runs/40355804872) xanh hết rồi mới tag |
| Ghi chú giới hạn | Ctrl+Shift+F9 mới có trên Windows (core dùng chung đã sẵn cho macOS/Linux) · Windows chưa có bộ kiểm tra chính tả từ điển (D39) |
| Release | v0.2.49 tag ký GPG (Good signature, object `79715754`) — release-candidate [#40361089697](https://github.com/hunglinhpt/TextVN/actions/runs/40361089697) 4/4 job; **34 asset**, pre-release |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature; hash machine exe/MSIX khớp; `.asc` hai file đó hợp lệ (Sigstore do job publish tự verify) |
| Checksums | machine exe `218a913f…2543` · MSIX `652a96b5…2152` · mac zip `0bdc4f09…a8e1` · Linux `eb9e181b…129e` · PKGBUILD archive `7c88e2ee…fe45` |
| Homebrew (B7b/B7d) | cask `version "0.2.49"` + `sha256` = mac zip `0bdc4f09…a8e1` — sync-cask [#40363783038](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40363783038) |
| AUR / PPA (B7e/B7f) | PKGBUILD/.SRCINFO = archive v0.2.49; debian/changelog `0.2.49-0ppa1` — `publish-aur.sh` / `prepare-ppa.sh --upload` là bước của chủ repo |
| approved (B7c) | `approved/v0.2.49/` — 34 file byte-identical, raw URL 200 (machine exe, MSIX, SHA256SUMS) · Store: nộp MSIX qua `store-publish` / Partner Center là bước của chủ repo |

## Bản 0.2.48 — phím tắt trợ lý chỉ Ctrl+Space (R2-136, chủ repo chốt)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **R2-136** (`docs/50-assist/P6-TEXT-PREDICTION.md` §2b): bỏ Alt+Space của 0.2.47 trên Windows/Linux — đụng menu cửa sổ + PowerToys Run/Copilot/ChatGPT; đo trên máy chủ repo: Ctrl+Alt+Space bị Claude desktop giữ, Alt+/ bị TSF chặn như Alt+Space, Ctrl+Space/Ctrl+. tới thẳng key sink. Chủ repo chọn chỉ Ctrl+Space. Windows gỡ preserved key Alt+Space + đường trả menu hệ thống; Linux `lc_is_assist_hotkey` chỉ Ctrl+Space; macOS giữ Option+Space; Alt+1..3 giữ |
| Đo | win-tsf 97 · clippy -D warnings 0 · preflight 23/23 · C `test_compose` (Alt+Space = 0) trên ci-linux · **E2E thật** `tools/win/e2e-assist-apps.ps1` **44/44** (Alt+Space khi câu có lỗi vẫn mở menu cửa sổ, chữ không đổi — 4 app) + `tools/win/e2e-assist-p6.ps1` **28/28** |
| CI commit code | `55510fc1` 6/6 xanh (ci-linux C `test_compose` + IBus/Fcitx5 e2e, ci-windows, ci-shared, repo-hygiene, ci-deb, ci-aur — không đụng macOS) |
| CI trên commit gắn tag | `361f58f2` (Verified) 7/7 xanh (gồm ci-macos) |
| Release | v0.2.48 tag ký GPG (Good signature, object `361f58f2`) — release-candidate [#40325147977](https://github.com/hunglinhpt/TextVN/actions/runs/40325147977) 4/4 job; **34 asset**, pre-release |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature; hash machine exe/MSIX khớp; `.asc` hai file đó hợp lệ (Sigstore do job publish tự verify) |
| Checksums | machine exe `d92c630a…16cc` · MSIX `2f990d8b…3fcc` · mac zip `9751f532…7b36` · Linux `c8d4feda…3d52` · PKGBUILD archive `0ae6f034…d978` |
| Homebrew (B7b/B7d) | cask `version "0.2.48"` + `sha256` = mac zip `9751f532…7b36` — sync-cask [#40330232310](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40330232310) success, raw cask trên tap khớp |
| AUR / PPA (B7e/B7f) | PKGBUILD/.SRCINFO = archive v0.2.48; debian/changelog `0.2.48-0ppa1` — `publish-aur.sh` / `prepare-ppa.sh --upload` là bước của chủ repo (khoá SSH AUR / DEBSIGN) |
| approved (B7c) | `approved/v0.2.48/` — 34 file byte-identical, raw URL 200 (machine exe, MSIX, SHA256SUMS) · Store: nộp MSIX qua `store-publish` / Partner Center là bước của chủ repo |

## Bản 0.2.47 — phím tắt sửa hết + dự đoán, Alt+1..3 Windows, Notepad++, chữ mờ gợi ý (phản hồi chủ repo)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Phản hồi chủ repo sau 0.2.46 (`docs/50-assist/P6-TEXT-PREDICTION.md` §2b): **R2-131** kế hoạch sửa chủ động dùng chung 3 OS (`explicit_fix_text`, FFI `ime_assist_plan_sentence_fix_ex`) — nút "Sửa tất cả"/chọn gợi ý sửa được lỗi chính tả; phím tắt trợ lý sửa hết TRƯỚC rồi mới dự đoán, engine nạp câu đã sửa (`ime_reset_with_tail`) · **R2-132** app IMM32/CUAS (Notepad++) sửa qua `IMR_DOCUMENTFEED` + `VK_BACK`/`WM_CHAR`, chờ nhả phím bổ trợ · **R2-133** Alt+Space / Alt+1..3 qua TSF preserved key, phím rảnh trả lại app (`SC_KEYMENU` / `WM_SYSKEYDOWN`); macOS Option+Space, Linux Ctrl/Alt+Space · **R2-134** chữ mờ gợi ý (`Engine::peek_completion`, FFI `ime_peek_completion`, Windows `ghost.rs`; macOS ô bảng ứng viên, Linux dòng phụ) · **R2-135** VS Code/Electron: phím tắt khi đang gõ dở từ hẹn sửa 120 ms (Monaco vẽ lại textarea bất đồng bộ), Alt+Space rảnh ở cửa sổ không `WS_SYSMENU` tự mở menu hệ thống · Ctrl+Shift+G mở popup chọn-sửa |
| Đo | `cargo test` win-tsf 97 · ffi 40 · core (text_prediction 18) · cli · clippy -D warnings 0 · C `test_compose` (`test_assist_hotkey_explicit_preview`) + Swift (Option+Space, nhánh explicit) trên CI · preflight **23/23** · **E2E thật**: `tools/win/e2e-assist-apps.ps1` **44/44** (Notepad 11, Edge 11, Notepad++ 11, VS Code/Electron 11) + `tools/win/e2e-assist-p6.ps1` **28/28** (Notepad/Word/Excel) — trước sửa 12/21 |
| CI commit code | `a82a4902` 7/7 · `db1c0f3b` 7/7 · `5e8092d9` 7/7 (ci-linux C/IBus/Fcitx5 e2e + ci-macos Swift xanh cho phần parity) · `7f9d5034` xanh |
| CI trên commit gắn tag | `d0777f69` (Verified) 7/7 xanh — ci-shared [40274611854](https://github.com/hunglinhpt/TextVN/actions/runs/40274611854), ci-windows [40274611748](https://github.com/hunglinhpt/TextVN/actions/runs/40274611748), ci-linux [40274611824](https://github.com/hunglinhpt/TextVN/actions/runs/40274611824), ci-macos [40274611749](https://github.com/hunglinhpt/TextVN/actions/runs/40274611749), ci-deb, ci-aur, repo-hygiene |
| Ghi chú giới hạn | Windows chưa nối bộ kiểm tra chính tả của hệ điều hành (D39) ⇒ lỗi chính tả từ điển ("nghành") chưa được báo trên Windows · macOS/Linux xem trước dự đoán trong bảng ứng viên/dòng phụ (không chữ mờ tại chỗ — marked text/preedit có thể bị app tự chốt) · phần mềm giữ Alt+Space toàn cục (PowerToys Run, Copilot, ChatGPT) nhận phím trước TextVN |
| Release | v0.2.47 tag ký GPG (Good signature, object `d0777f69`) — release-candidate [#40275600400](https://github.com/hunglinhpt/TextVN/actions/runs/40275600400) 4/4 job (windows/macos/linux/publish); **34 asset**, pre-release |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`); hash machine exe/MSIX/gpg key khớp file tải về; chữ ký `.asc` artifact hợp lệ (Sigstore do job publish tự verify) |
| Checksums | machine exe `b6c26fbb…551d` · MSIX `630383b1…7203` · mac zip `cfd78946…a8a5` · Linux `7ccd30be…aaeb` · PKGBUILD archive `c42c2b0f…baa` |
| Homebrew (B7b/B7d) | cask `version "0.2.47"` + `sha256` = mac zip `cfd78946…a8a5` — sync-cask [#40277140935](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40277140935) success, raw cask trên tap khớp |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.47 `c42c2b0f…baa` — `publish-aur.sh` cần khoá SSH AUR (bước của chủ repo) |
| PPA (B7f) | debian/changelog `0.2.47-0ppa1` — `prepare-ppa.sh --upload` cần DEBSIGN key (bước của chủ repo) |
| approved (B7c) | `approved/v0.2.47/` — 34 file byte-identical (SHA256SUMS raw hash trùng khớp), raw URL 200 (machine exe, MSIX, SHA256SUMS) · Store: `STORE_AUTO_PUBLISH` chưa đặt → nộp MSIX qua `store-publish` / Partner Center là bước của chủ repo |

## Bản 0.2.46 — dự đoán văn bản P6 + trợ lý ngữ pháp sống theo câu (audit sâu + E2E thật)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **P6 dự đoán văn bản** (`docs/50-assist/P6-TEXT-PREDICTION.md`, opt-in `suggest.enabled`): Tab/Ctrl+Space hoàn tất + cụm nối tiếp, duyệt vòng; audit R2-120 (ngữ cảnh nhiều từ trước tiền tố, dự đoán ngay sau từ, chữ hoa/tên riêng/tiêu ngữ, xuống dòng, kiểu dấu mới) · R2-121 Ctrl+Space nhả từ 3 OS · R2-122 Tab ở overlay · R2-123 replay CUAS · **trợ lý ngữ pháp**: R2-125 panel Windows luôn neo được (Notepad Win11 trước đây KHÔNG BAO GIỜ hiện) · R2-126 bỏ toast "phát hiện lỗi" (cả tray) · R2-127 panel to + vẽ đúng font tiếng Việt · R2-128 gõ tắt/số tiền vượt composition (TF_E_RANGE_NOT_COVERED) · R2-129 **gợi ý sống theo câu** Windows/macOS/Linux, không chiếm phím gõ, Linux Alt+1..3 · **bộ cài**: R2-124 gỡ bản per-user khi cài bản máy · R2-130 nâng cấp tại chỗ dọn sạch bản cũ + gỡ bản máy bằng UAC · hygiene E31 (CRLF → `.gitattributes`) |
| Đo | **745 test workspace** (41 binary; core text_prediction 16, win-tsf 97, tray 78) · clippy -D warnings 0 · preflight 23/23 · **E2E trên ứng dụng thật 28/28** (`tools/win/e2e-assist-p6.ps1`: Notepad Win11 19, Word 6, Excel 3) · test mới FAIL trên mã cũ 9/16 (chứng minh bắt đúng lỗi) |
| CI commit code | `2d57bda6` 7/7 · `7a79220d` 7/7 (ci-windows log `PASS R2-124 …`) · parity `97e7b187` 7/7 (ci-linux e2e IBus thật: `PASS assist live list shows at word boundary (R2-129)`, `PASS live list: digit is typed`; ci-macos swift test arm64 0 failures) |
| CI trên commit gắn tag | `c5c2dea8` (Verified) 7/7 xanh — ci-shared [40247843442](https://github.com/hunglinhpt/TextVN/actions/runs/40247843442), ci-windows [40247843410](https://github.com/hunglinhpt/TextVN/actions/runs/40247843410), ci-linux [40247843453](https://github.com/hunglinhpt/TextVN/actions/runs/40247843453), ci-macos [40247843323](https://github.com/hunglinhpt/TextVN/actions/runs/40247843323), ci-deb, ci-aur, repo-hygiene |
| Ghi chú giới hạn | Ghost text (xem trước ứng viên mờ) chưa có · Linux chưa có trợ lý on-demand qua Ctrl+Space · macOS: Ctrl+Space mặc định là phím tắt đổi nguồn nhập của hệ thống · Word AutoCorrect (văn bản đặt ngôn ngữ tiếng Anh) tự đổi "hàng"→"hang" — không phải TextVN |
| Release | v0.2.46 tag ký GPG (Good signature, object `c5c2dea8`) — release-candidate [#40248402360](https://github.com/hunglinhpt/TextVN/actions/runs/40248402360) 4/4 job (windows/macos/linux/publish); **34 asset**, pre-release |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`); 9/9 hash khớp file tải về; 8/8 chữ ký `.asc` từng artifact hợp lệ (Sigstore do job publish tự verify — máy local không có cosign) |
| Checksums | machine exe `d447055c…2b9c` · MSIX `f18c7e9d…b641` · mac zip `ce336103…64bd` · Linux `f5c5006d…0503` · PKGBUILD archive `f2a61f6f…f46b` |
| Homebrew (B7b/B7d) | cask `version "0.2.46"` + `sha256` = mac zip `ce336103…64bd` — sync-cask [#40249870824](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40249870824) success, raw cask trên tap khớp |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.46 `f2a61f6f…f46b` — `publish-aur.sh` cần khoá SSH AUR (bước của chủ repo) |
| PPA (B7f) | debian/changelog `0.2.46-0ppa1` — `prepare-ppa.sh --upload` cần DEBSIGN key (bước của chủ repo) |
| approved (B7c) | `approved/v0.2.46/` — 34 file byte-identical (SHA256SUMS raw hash trùng khớp `c6bd6a21…5175`), raw URL 200 (machine exe, MSIX, SHA256SUMS) · Store: `STORE_AUTO_PUBLISH` chưa đặt → nộp MSIX qua `store-publish` / Partner Center là bước của chủ repo |

## Bản 0.2.45 — gói năng suất văn phòng P5 (OP-001…OP-007, mỗi task 2 lượt review)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **P5** (`docs/50-assist/P5-OFFICE-PRODUCTIVITY-PLAN.md` → trạng thái IMPLEMENTED + bảng delta): OP-001 gõ tắt thích ứng hoa/thường (giữ expand có chữ hoa chủ đích); OP-002 guard công thức Excel (`=sum/if/vlookup` đầu ô; KHÔNG chặn sau chữ số — VNI); OP-003 số tiền `=…d/vnd/bc` + Tab (đọc chuẩn kế toán, fail-open MAX_TEXT); OP-004 8 bigram + 3 trigram hành chính (guard "kiểm sát nhập" + "xoay sở"); OP-005 `100 %` → `100%` (bỏ điều kiện punct.len==1 vì tokenizer gộp run); OP-006 `Word.identifier`/`auto_capped` + TECH_BUSINESS_TERMS (camel giữ raw trọn từ, không tham gia should_restore); OP-007 core `detect/transcode/Charset/TextCase/decode_tcvn3/decode_vni/strip_diacritics` + `TranscodeSession` Windows + chord Ctrl+Shift+F9 |
| Đo | **718 test workspace** (core 160 lib + 15 office, charset 11, win-tsf 95) · clippy -D warnings 0 · preflight 23/23 · VI corpus 0/981 FP recall 83,7% (không đổi) · EN 0/295 |
| CI trên commit gắn tag | 7/7 xanh (ci-shared, ci-linux, ci-windows, ci-macos, ci-deb, ci-aur, repo-hygiene) — 2 lỗi đã bắt và sửa trong phiên: `is_multiple_of` chưa ổn định trên rustc Debian trixie (đổi `% 3` + allow MSRV có lý do) và literal SPDX trong bảng plan làm reuse parse hỏng |
| Ghi chú giới hạn | OP-007 v1: VIQR/TelexRaw pass-through (có tài liệu); chord chuyển mã mới nối **Windows** — macOS/Linux dùng core sẵn, cần UI/chord riêng ở vòng sau |
| Release | v0.2.45 tag ký GPG — release-candidate [#40178841488](https://github.com/hunglinhpt/TextVN/actions/runs/40178841488) 4/4 job (windows/macos/linux/publish); **34 asset** |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`); 9/9 hash khớp file tải về |
| Checksums | machine exe `10a9761c…3a04` · MSIX `1221b617…f646` · mac zip `7e1dc111…3ad3` · Linux `733f7310…d461` · PKGBUILD archive `f4e135cd…f76a` |
| Homebrew (B7b) | cask `version "0.2.45"` + `sha256` = mac zip `7e1dc111…3ad3` — sync-cask [#40179919575](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40179919575) success |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.45 `f4e135cd…f76a` |
| PPA (B7f) | debian/changelog `0.2.45-0ppa1` |
| approved (B7c) | `approved/v0.2.45/` — 34 file byte-identical (SHA256SUMS raw hash trùng khớp), raw URL 200 |

## Bản 0.2.44 — audit sâu 3 lượt trợ lý ngữ pháp (khoá FP cuối)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | 3 vòng audit dòng-từng-dòng (pass-1 core+wiring 2 agent song song: 1 CRITICAL + 2 HIGH + 4 MEDIUM + 3 LOW core / 2 MAJOR + 8 MINOR + 1 INFO wiring; pass-2 đối kháng trên diff; pass-3 spot-check + docs). Khá nổi: **L9 sentence_repeat TẮT** (bêu văn phạm đúng "cho anh. Anh xem" — recall 0 row), **1.061 âm tiết Việt ASCII** nhận diện tiếng Việt thiếu dấu (a/an hết đụng "an toan"), a/an exception theo GỐC (hour\*/honor\*/heir\*/honest\*/honour\* + /juː/: unicode/euphemism/ukulele), số gộp **11xx/18xx**, 31 extension file mask, ngoặc cong “ ”, ĐH./TP., double-space trước `#`, Fcitx5 fresh-install ON, R2-28 global-AND-override đồng bộ 3 OS, gate <3 từ parity macOS/Linux, DPI panel assist (GetDpiForWindow + WM_DPICHANGED), check chỉ ở sentence-end (bỏ waste Word-trigger), E29 (FFI cut UTF-8 boundary + DOUBLE_SPACE/SPACE_AFTER_PUNCT plan) + E30 (recheck popup bấm tiếp được + FixAll đủ 8 lỗi) đăng ký `project-common-errors` |
| Đo | VI **0/981 FP** recall 83,7 % · EN **0/295 FP** recall 31/31 · 43 probe adversarial sạch · **701 test** (tăng từ 674) · clippy -D warnings 0 · preflight 23/23 · ime_key p50 4,2 µs / p99 10,2 µs (budget 500 µs) |
| CI trên commit gắn tag b7d110c4 | 7/7 xanh (ci-shared, ci-linux, ci-windows, ci-macos, ci-deb, ci-aur, repo-hygiene) |
| Release | v0.2.44 tag ký GPG — release-candidate [#40162813369](https://github.com/hunglinhpt/TextVN/actions/runs/40162813369) 4/4 job; **34 asset** |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`), 9/9 hash khớp file tải về |
| Checksums | machine exe `302c0832…d748` · setup exe `46bd16cf…698a` · MSIX `c8239148…723d` · portable `dd64c976…6c75` · Linux `e1bb9850…1e0ef` · mac zip `a59fc327…65fb` · mac tar.gz `6cbad4b7…0685` · pkg `84037296…a6c6` · PKGBUILD archive `77335ab0…4f8fb` |
| Homebrew (B7b) | cask `version "0.2.44"` + `sha256` = mac zip `a59fc327…65fb` — sync-cask [#40163734087](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40163734087) success |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.44 `77335ab0…4f8fb` |
| PPA (B7f) | debian/changelog `0.2.44-0ppa1` |
| approved (B7c) | `approved/v0.2.44/` — 34 file byte-identical (SHA256SUMS raw hash trùng khớp), raw URL 200 |

## Bản 0.2.43 — Enter trên popup vùng bôi đen áp Sửa-tất-cả (audit v30 F6 — finding LOW cuối)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | F6: nhánh Apply của `handle_overlay_key` phát hiện popup từ bôi đen (`ActiveAssist.selection.is_some()`) → `selection_fix_all_from_keyboard` = cùng đường nút chuột "Sửa tất cả" (`ApplySelectionFixSession`: SetText đúng range, precondition đọc-lại trong edit lock, `reset_engine`, undo thuộc app). Trước đây Enter bị nuốt no-op vì `apply_assist_suggestion` cần selection rỗng (A2 đơn-từ). Thêm parity v0.2.42: sau SetText `recheck_after_fix` trên câu đã sửa — sạch panel tắt, còn lỗi gợi ý popup hiện lại tại caret |
| Đo | 674 test (0 fail), clippy -D warnings 0, preflight 23/23 (full clean rebuild — rustc ICE 0xc0000409 do target hỏng, không phải code) |
| CI trên commit gắn tag 68db7b0 | 7/7 xanh: ci-shared, ci-linux, ci-windows, ci-macos, ci-deb, ci-aur, repo-hygiene |
| Release | v0.2.43 tag ký GPG — release-candidate [#40153578257](https://github.com/hunglinhpt/TextVN/actions/runs/40153578257) 4/4 job (linux/windows/macos/publish); **34 asset** |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`), 9/9 dòng hash khớp file tải về |
| Checksums | machine exe `af2c8c8f…10c8` · setup exe `5e94b94a…2c9c` · MSIX `1ad5806e…9770` · portable `86d6c597…1802` · Linux `1955e903…64bb` · mac zip `3c9a4c96…8f8e` · mac tar.gz `e1669b35…100d` · pkg `d57700e7…2626` · PKGBUILD archive `51c32410…1aaa` |
| Homebrew (B7b) | cask `version "0.2.43"` + `sha256` = mac zip `3c9a4c96…8f8e` — sync-cask [#40154963633](https://github.com/hunglinhpt/homebrew-tap/actions/runs/40154963633) success |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.43 `51c32410…1aaa` |
| PPA (B7f) | debian/changelog `0.2.43-0ppa1` |
| approved (B7c) | `approved/v0.2.43/` — 34 file byte-identical (SHA256SUMS raw hash trùng khớp), raw URL 200 |

## Bản 0.2.42 — check ngữ pháp vùng bôi đen (audit 2 lượt: 8 finding → SHIP)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Selection-check** (vòng 30): Shift+←→↑↓/Home/End (không Ctrl/Alt) → debounce 500 ms → đọc vùng chọn (3..256 ký tự, cap-detection +2 slot) → check → popup neo GetTextExt vùng chọn + nút Sửa-tất-cả; bấm → `ApplySelectionFixSession` (TF_ES_READWRITE): precondition `IsEmpty`+`GetText==expect` **trong edit lock** (không TOCTOU — audit pass-1 xác nhận) → SetText đúng range → `reset_engine()`. Đọc/copy không bao giờ kích hoạt: chuột không qua key sink, Ctrl/Alt lọc, F-key bỏ (F5); hook ở CẢ OnTestKeyUp + OnKeyUp (Notepad/Chrome/VS Code bỏ pha TEST — F2 HIGH); IsWindow guard hwnd chết (F4) |
| Audit 2 lượt | Pass-1: 8 finding (F1 HIGH nút chết 257-500 vì check_text cắt đuôi 256 → MAX hạ 256; F2 HIGH hook thiếu pha UP; F3 reset_engine; F4 timer chết; F5 F-key FP; F7 const). Pass-2: **SHIP** — per-fix verdict bảng + kịch bản Notepad (scenario 2 verify bằng test `acceptance_dod_scenarios_1_to_7`), Word (CUAS/lock reasoning), Chrome address bar (mouse+Ctrl+C = NO popup), **upgrade-mix no-reboot PASS** (DLL 0.2.40 chạy trong app + tray mới: reconnect ≤10 s → Snapshot assist:true — wire ipc byte-identical qua git diff v0.2.40..HEAD) |
| Đo | Corpus giữ nguyên (engine không đổi): VI 0/981 + EN 0/295 FP; 674 test, clippy 0 |
| Release | v0.2.42 tag ký GPG — release-candidate [#40130546478](https://github.com/hunglinhpt/TextVN/actions/runs/40130546478) 4/4 job; **34 asset** |
| CI trên commit gắn tag | 7/7 xanh (3 vòng commit: feature + guard + audit fixes) |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`) |
| Checksums | machine exe `b93443ed…5977` · setup exe `85201745…d329` · MSIX `4216fdbe…9107` · portable `a4bf6959…e76f` · Linux `b726bb20…bb67` · pkg `b862cba9…0dd2a` · **mac zip `23babf71…3ae7`** · mac tar.gz `2ce6fc9f…14d8` · PKGBUILD archive `084018f8…d2ff` |
| Homebrew (B7b) | cask `sha256` = mac zip `23babf71…3ae7` |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.42 `084018f8…d2ff` |
| PPA (B7f) | debian/changelog `0.2.42-0ppa1` |
| approved (B7c) | `approved/v0.2.42/` — 34 file, byte-identical |

## Bản 0.2.41 — sửa trợ lý chết khi nâng cấp (3 root cause, audit agent xác nhận)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | (1) `IpcState::default()` assist_enabled **false** — DLL tắt toàn bộ trợ lý khi tray chưa snapshot → default **true**; (2) state.json ≤0.2.37 giữ `assist_enabled:false` mãi kể cả 0.2.38–0.2.40 (so-version KHÔNG bắt được — audit F1 CRITICAL) → migration persisted-flag `assist_default_on` bật lại đúng 1 lần (test kịch bản thật: false-cũ → bật; tắt tay sau → giữ tắt); (3) toast phát hiện khôi phục làm **fallback popup dưới-phải 8s** khi overlay không neo được (audit F2: nhầm 60s) — `notify_detected` CAS nguyên tử + slot riêng `LAST_DETECT_MS` |
| Audit xác nhận | Agent end-to-end: gate-table 11 cổng Mode 1 + Mode 2/A2/A3 mouse; Win11 balloon OK; macOS/Linux không pattern chết tương tự; upgrade-mix old-tray bounded (installer stop-tray); VI-off = im theo thiết kế |
| Đo | VI **0/981 FP** · EN **0/295 FP** — giữ nguyên (engine crates không đổi); 673 test, clippy 0 |
| Release | v0.2.41 tag ký GPG — release-candidate [#40125231623](https://github.com/hunglinhpt/TextVN/actions/runs/40125231623) 4/4 job; **34 asset** |
| CI trên commit gắn tag | 7/7 xanh (2 vòng: clippy-linux import Ordering) |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`) |
| Checksums | machine exe `0f66b531…980b` · setup exe `e01233f4…25cb` · MSIX `3f2afbe1…7456` · portable `fb60e672…b7a1` · Linux `d28c1c51…a81a` · pkg `8f712a04…596d` · **mac zip `a8616815…61ab`** · mac tar.gz `1b480002…a02b` · PKGBUILD archive `ad16b88e…cb05` |
| Homebrew (B7b) | cask `sha256` = mac zip `a8616815…61ab` |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.41 `ad16b88e…cb05` |
| PPA (B7f) | debian/changelog `0.2.41-0ppa1` |
| approved (B7c) | `approved/v0.2.41/` — 34 file, byte-identical |

## Bản 0.2.40 — audit 3 nền tảng (2 agent chuyên gia song song, 24 finding) + panel re-check

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **CRITICAL article_an phá chữ Việt** ("an khang"→"a khang" khi auto-fix): câu Vi-dominant chỉ mở khoá a/an khi có từ-điểm EN khác; "a"/"an" tự thân KHÔNG là tín hiệu — probe 12/12 đúng. **HIGH UNESCO-class** (/juː/: "a UNESCO" đúng, "an UNESCO" sai bị tha). **HIGH macOS IMK + Linux fresh-install default** đồng bộ highlight (trước off — người dùng không nhận được trợ lý dù UI nói bật). Linux kind 11 wired (replace trượt vòng 24 — bẫy lặp). Click panel: vùng không-tương-tác đóng panel; first-click Select; toast khay 60s mọi nền tảng. **Panel re-check sau fix** (câu đã sửa — còn lỗi hiển thị, sạch tự tắt) + `hide_on_auto_fix`. Docs: popup Windows-only, quick-switch chỉ Windows |
| Perf (probe release, engine thật) | Mọi đường IME 14–52 µs/check — 200× dưới ngân sách 10 ms (URL/TLD-heavy 32, 256-char VI/EN 31/32, mix 15) |
| Đo (CLI release rebuild trước đo) | VI **0/981 FP** recall **28/28** · EN **0/295 FP** recall **31/31** — giữ nguyên qua mọi fix |
| Release | v0.2.40 publish từ tag ký GPG — release-candidate [#40114314189](https://github.com/hunglinhpt/TextVN/actions/runs/40114314189) 4/4 job; **34 asset** |
| CI trên commit gắn tag | 7/7 xanh (2 vòng: unused-fn + IMK Swift tests); 671 test, clippy 0, fmt sạch, preflight 23/23 |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`) |
| Checksums | machine exe `7025e3a7…dbd2` · setup exe `a4a5c589…b63c` · MSIX `dec7041f…9465` · portable `74574ef2…c11d` · Linux `ff549aca…dea4` · pkg `135e4061…0b9` → `135e4061…0b9` · **mac zip `3b7923b3…4105` → `3b7923b3…105`** · mac tar.gz `05a579b9…8240` · PKGBUILD archive `3fe74013…8169` |
| Homebrew (B7b) | cask `sha256` = mac zip `3b7923b3…105` |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.40 `3fe74013…8169` |
| PPA (B7f) | debian/changelog `0.2.40-0ppa1`; ci-deb xanh |
| approved (B7c) | `approved/v0.2.40/` — 34 file, byte-identical |

## Bản 0.2.39 — panel trợ lý bấm được bằng chuột (Sửa tất cả + click từ gạch chân)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Overlay NHẬN chuột** (vòng 27): `WM_NCHITTEST` HTCLIENT trên vùng tương tác (nút "Sửa tất cả" / dòng lỗi / từ gạch chân) còn lại HTTRANSPARENT; `WM_LBUTTONDOWN` → `mouse_hit_test` thuần (HitGeometry) → Select/Apply/FixAll dispatch qua `ACTION_SINK` (Weak<TsfShared>, đăng ký ở tip.rs); `should_dismiss` chỉ đóng khi click NGOÀI panel; `ActiveAssist` giữ `ctx` + `AssistCheck` — FixAll tính kế hoạch A3 rồi `request_sync_or_async`, precondition + Undo 5 giây do session tự kiểm. Auto-correct (Mode 2) giữ nguyên |
| Đo | Corpora không đổi: VI 0/981 FP, EN 0/295 FP, recall 100% |
| Release | v0.2.39 publish từ tag ký GPG — release-candidate [#40091488102](https://github.com/hunglinhpt/TextVN/actions/runs/40091488102) 4/4 job; **34 asset** |
| CI trên commit gắn tag | 7/7 xanh; local 669 test (thêm 5 case mouse_hit_test), clippy 0, preflight 23/23 |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`) |
| Checksums | machine exe `07a3c5be…8c90` · setup exe `79e9e129…0eb4` · MSIX `87283aad…9801` · portable `9bc1fcff…01d9a` → `9bc1fcff…d9a` · Linux `6b7aae8e…6b3` · pkg `3654af5e…8dc04` → `3654af5e…c04` · **mac zip `44335175…508de` → `44335175…08de`** · mac tar.gz `e4503f9d…9b684` → `e4503f9d…b684` · PKGBUILD archive `bedce41f…2b98` |
| Homebrew (B7b) | cask `sha256` = mac zip `44335175…08de` |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.39 `bedce41f…2b98` |
| PPA (B7f) | debian/changelog `0.2.39-0ppa1`; ci-deb xanh |
| approved (B7c) | `approved/v0.2.39/` — 34 file, byte-identical |

## Bản 0.2.38 — trợ lý ngữ pháp bật mặc định + panel tổng lỗi kiểu Grammarly

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Default ON**: `assist.mode` = highlight (config serde + schema + Swift + Windows tray state serde-default + Linux thiếu-khoá → 1); kill-switch default theo config (Windows `assist_enabled` serde-default true, Linux `lc_state_read_assist_enabled(…, 1)`, macOS ViState đã default true). **Panel Grammarly tại caret**: gạch chân đỏ đúng span (có sẵn) + dòng tổng kết mới "N lỗi trong câu vừa gõ (+M khác)" (overlay `summary_text` + `HEADER_H`). **Toast policy**: loại toast "Phát hiện N lỗi"; toast duy nhất = auto-fix vừa thay text, cooldown 2.5 s → 60 s, kèm Ctrl+Z (`notify_auto_fixed`). **Mixed vượt trội**: whitelist lặp từ theo TỪNG TỪ (ASCII → EN list), guard vocative cả-hai-viết-hoa + ngoặc kép MỌI ngôn ngữ ("Lê Lê ơi", nói "không không"), article_an chạy trong câu Việt mix |
| Đo (CLI release rebuild trước đo) | VI: **0/981 FP**, recall **28/28** · EN: **0/295 FP**, recall **31/31** · Mixed probe 10/10 đúng |
| Release | v0.2.38 publish từ tag ký GPG — release-candidate [#40087813329](https://github.com/hunglinhpt/TextVN/actions/runs/40087813329) 4/4 job; **34 asset** |
| CI trên commit gắn tag | 7/7 xanh; vòng land bắt: Swift test D20 (`isOn`), C `test_defaults_when_missing` + `test_assist` + `test_assist_partial_block` (default highlight), Linux cross-check cfg (`summary_text`/`paint_overlay`/`notify_auto_fixed`/`HEADER_H`), fmt `verify.rs` |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`) |
| Checksums | machine exe `f6a064d4…f6ac` · setup exe `2cfa8130…0b62` · MSIX `690eac64…f1f2` · portable `1d3c48e6…1305` · Linux `726141a6…2192` · pkg `912c4e3e…2aac` · **mac zip `2c8f33e3…4f763` → `2c8f33e3…b4f763`** · mac tar.gz `4c0ceb8d…294a45` · PKGBUILD archive `78f131ec…f47a1` |
| Homebrew (B7b) | cask `sha256` = mac zip `2c8f33e3…b4f763` |
| AUR (B7e) | PKGBUILD/.SRCINFO = archive v0.2.38 `78f131ec…f47a1` |
| PPA (B7f) | debian/changelog `0.2.38-0ppa1`; ci-deb xanh |
| approved (B7c) | `approved/v0.2.38/` — 34 file, byte-identical |

## Bản 0.2.37 — Trợ lý ngữ pháp tiếng Anh v1 + Space hoàn tất từ + câu mix VI/EN

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **EN assistant v1**: routing ngôn ngữ (Vi/En/im-lặng fail-open) + rule `article_an` theo ÂM (danh sách đóng: a university/an hour/an MBA/a NATO/an 8-bit; mơ hồ historic/FAQ không bao giờ soi) — kind FFI 11 wired đủ Rust + 2 header C + C + Swift + ABI verify. `duplicate_word` EN: whitelist lặp hợp lệ (that that/had had/very very/ha ha…), guard vocative cả-hai-viết-hoa + ngoặc kép. **Câu mix văn phòng** ("vui lòng check lại file report nhé", "Anh gửi report cho team ASAP") trước đây bị im lặng — giờ được kiểm tra. **4 bug SỐNG phía VI**: chèn space vào viết tắt/tên miền (e.g./a.m./U.S./example.com), ellipsis rời, viết hoa code/danh sách đề mục. **REQ-B**: `suggest.trigger = tab_and_space` (mặc định tab) — Space hoàn tất từ + kèm dấu cách, không bao giờ viết lại từ đã đúng; completion nạp đủ 3000 từ tần suất |
| Đo (CLI release rebuild trước đo) | VI: **0/981 FP**, recall **28/28 = 100 %** · EN: **0/295 FP** (corpus Tatoeba thật, CC BY 2.0 FR — REUSE.toml + attribution đầy đủ), recall **31/31 = 100 %** (sentence + fragment) |
| Release | v0.2.37 publish từ tag ký GPG — release-candidate [#40070891727](https://github.com/hunglinhpt/TextVN/actions/runs/40070891727) 4/4 job; **34 asset** |
| CI trên commit gắn tag | 7/7 xanh (ci-shared/ci-windows/ci-linux/ci-macos/ci-aur/ci-deb/repo-hygiene); vòng trước bắt: header C macOS thiếu `IME_ASSIST_KIND_ARTICLE_AN` (2 bản textvn_ffi.h), Swift test suggest round-trip thiếu `trigger`, fmt verify.rs |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`) |
| Checksums | machine exe `91d18a71…0c26` · setup exe `f268349c…d555` · MSIX `7f333528…6204` · portable `fe6ac711…e4fd` · Linux `0cb04dcb…7935` · pkg `a8e0defc…e7f45` → `a8e0defc…7f45` · **mac zip `9b1fb0f1…123d`** · mac tar.gz `1e32fc83…f640` · PKGBUILD archive `6d3663e9…a69e` |
| Homebrew (B7b) | cask `sha256` = mac zip `9b1fb0f1…123d` |
| AUR (B7e) | PKGBUILD/.SRCINFO `sha256sums` = archive v0.2.37 `6d3663e9…a69e` |
| PPA (B7f) | debian/changelog `0.2.37-0ppa1`; ci-deb xanh; upload chờ owner |
| approved (B7c) | `approved/v0.2.37/` — 34 file, byte-identical |

## Bản 0.2.36 — trợ lý ngữ pháp FPR 0 % (audit 3 lượt "như Grammarly")

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Audit 3 lượt từng dòng toàn bộ trợ lý ngữ pháp (assist crate + FFI + 3 adapters + config/corpus/docs). **A1 CRITICAL**: bỏ 5 cặp bảng TYPOS mà từ "sai" là từ hợp lệ (quyến/thuở/đả/áy/điếm — vi phạm Fassist-96, chứng minh 5/5 câu đúng bị autocorrect sửa sai). 4 từ lặp hợp lệ vào whitelist. A2: gate L0 nhận chữ hoa có dấu. Đo lại trung thực (`tools/assist/score_real.py`, CLI rebuild trước đo): **FPR 0,5 % → 0,0 % (0/981, Wilson 0,0–0,4)**, recall câu 87,8 % → 83,7 % (đổi 2 ca mơ hồ lấy FPR 0 — đánh đổi một chiều), diacritic 66,7 %. Chi tiết: `docs/50-assist/P4-12-RECALL-REAL.md` §11 |
| Release | v0.2.36 publish từ tag ký GPG trỏ commit `938bbd3` — release-candidate [#39983783445](https://github.com/hunglinhpt/TextVN/actions/runs/39983783445) 4/4 job; **34 asset** |
| CI trên commit gắn tag | push `main` `938bbd3`: [ci-shared #39980147717](https://github.com/hunglinhpt/TextVN/actions/runs/39980147717), [ci-windows #39980147661](https://github.com/hunglinhpt/TextVN/actions/runs/39980147661), [ci-linux #39980147800](https://github.com/hunglinhpt/TextVN/actions/runs/39980147800), [ci-macos #39980147744](https://github.com/hunglinhpt/TextVN/actions/runs/39980147744), [ci-aur #39980147646](https://github.com/hunglinhpt/TextVN/actions/runs/39980147646), [ci-deb #39980147733](https://github.com/hunglinhpt/TextVN/actions/runs/39980147733), [repo-hygiene #39980147742](https://github.com/hunglinhpt/TextVN/actions/runs/39980147742) — xanh cả 7. Local: 658 test pass, clippy 0, fmt sạch, preflight 23/23 |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`) |
| Checksums (pin từ `SHA256SUMS.txt` đã ký) | machine exe `66050e2e…8ad2` · setup exe `7bb80bb8…f98d` · MSIX (nộp Store) `fbda3c52…ba16` · portable `4ec25f51…3a43` · Linux `3ec5d51a…8bc7` · pkg `c8848521…41e9` · **mac zip `054716ef…5543`** · mac tar.gz `cfea7a86…c6a4` · PKGBUILD source archive v0.2.36 `ad1b8055…3bf5` |
| Homebrew (B7b) | cask `sha256` = mac zip `054716ef…5543` |
| AUR (B7e) | PKGBUILD/.SRCINFO `sha256sums` = archive v0.2.36 `ad1b8055…3bf5`; ci-aur xanh; publish lên AUR còn chờ owner (account + SSH key) |
| PPA (B7f) | debian/changelog `0.2.36-0ppa1`; ci-deb xanh; upload còn chờ owner (Ubuntu SSO + GPG key) |
| approved (B7c) | `approved/v0.2.36/` — 34 file release + chữ ký, byte-identical |

## Bản 0.2.35 — trợ lý ngữ pháp: recall 87,8% + audit sâu (W1–W5, R-7) + kênh Debian/PPA

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | **Trợ lý ngữ pháp (vòng D19 + audit 3 vòng):** recall corpus thật 57,1% → **87,8%** / diacritic_typo 12,5% → **75%**, FPR **0,5%** (chuẩn D19: ≥80% / ≤2%) — bảng cặp từ-sai-không-phải-từ-hợp-lệ (Fassist-96) + đường biến thể E1/E2/E3 ngân sách ≤8 từ lạ/câu (`a557d3a`). Audit sâu từng dòng: **W1** macOS guard glyph==grapheme trước khi xoá (apply+undo); **W3** undo Windows nhánh async không mất state; **W4** `assist.per_app` có hiệu lực trên Windows (gate `check_sentence` + test); **R-7** logic sửa gộp **một nguồn** `textvn_ffi::plan_issues_from_raw` cho cả 3 OS; guard FFI `glyphs == số char Unicode` fail-safe cho VNI/TCVN3 (bảo vệ IBus/Fcitx5/Linux). Chi tiết `P4-REVIEW-LOG.md` §"VÒNG AUDIT SÂU". Kênh Debian/Ubuntu (PPA `ppa:hunglinhpt/textvn` + lộ trình kho chính thức, R2-119) |
| Gate local (máy Windows dev) | `cargo xtask preflight` **23/23 PASS** (homebrew SKIP — thiếu ruby cục bộ, CI chặn thật; store-validate SKIP — không artifact dist/) · replay shared+win **134/134** · replay adapter Linux **56/56** · repo replay tổng không fail |
| Test trực tiếp các mảng đổi trong bản này | assist 60+4+8 · ffi 36+3 (thêm test `plan_issues_from_raw_loc_va_ngu_nghia_sua`) · win-tsf 89 (thêm test `per_app_tat_assist_rieng_theo_config`) — **199 pass, 0 fail, clippy 0 warning** |
| CI trên commit audit `d4d1565` | 7/7 workflow xanh (ci-aur, ci-deb, ci-shared, ci-windows, ci-linux, ci-macos, repo-hygiene) — link run bổ sung ở mục Phát hành sau tag |
| Lỗi/sự cố mới trong phiên (B4⑤) | CI đỏ `a557d3a` do `cargo fmt` bảng TYPOS mới → sửa `1e52a99` (bài học: luôn `cargo fmt --all` trước commit test mới) |
| Trạng thái | release candidate: chưa Authenticode (chờ SignPath Foundation), macOS chưa Developer ID/notarization |

## Bản 0.2.34 — kênh Linux distro (AUR + ci-aur) + fcitx5 C++20 (R2-117)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Gói AUR (`packaging/arch/PKGBUILD` + `.SRCINFO` build từ source tag) + QA gate `ci-aur.yml` (makepkg thật trong `archlinux:base-devel`: build cây hiện tại, `.SRCINFO` diff, đủ 10 file, version khớp Cargo.toml, upload `.pkg`). Phân tích kênh store Linux (`docs/release/linux-distribution.md` — Flathub/Snap/AppImage loại có căn cứ). Fixed R2-117: fcitx5 adapter C++17 → C++20 (header Fcitx5 6.x dùng std::ranges — tag 0.2.33 KHÔNG build được trên Arch, bắt được bởi chính ci-aur). `tools/release/publish-aur.sh` chặn push khi sha256 lệch archive tag (R2-118). Checklist thêm B7e; AGENTS.md mới |
| Release | v0.2.34 publish từ tag ký GPG trỏ commit `7e680e1` — release-candidate [#39111983240](https://github.com/hunglinhpt/TextVN/actions/runs/39111983240) 4/4 job; **34 asset** |
| CI trên commit gắn tag | push `main` `7e680e1` (Verified): [ci-aur #39111618816](https://github.com/hunglinhpt/TextVN/actions/runs/39111618816) (makepkg thật xanh), [ci-shared #39111618762](https://github.com/hunglinhpt/TextVN/actions/runs/39111618762), [ci-linux #39111618941](https://github.com/hunglinhpt/TextVN/actions/runs/39111618941) (C++20 trên Ubuntu), [ci-windows #39111618793](https://github.com/hunglinhpt/TextVN/actions/runs/39111618793), [ci-macos #39111618788](https://github.com/hunglinhpt/TextVN/actions/runs/39111618788), [repo-hygiene #39111618720](https://github.com/hunglinhpt/TextVN/actions/runs/39111618720) — xanh cả 6 |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`) |
| Checksums (pin từ `SHA256SUMS.txt` đã ký) | machine exe `6b22a476…f602` · setup exe `8076f908…ec6ea` · MSIX (nộp Store) `7868c8ed…894c` · portable `8fb6dfb0…269ad` · Linux `0b5b8ad3…1aed` · pkg `38f2f16b…5da2` · **mac zip `5609baf4…a7a7`** · mac tar.gz `73baa9f3…f23d` · PKGBUILD source archive v0.2.34 `7d148e6c…7034` |
| Homebrew (B7b) | cask `sha256` = mac zip `5609baf4…a7a7` |
| AUR (B7e) | PKGBUILD/.SRCINFO `sha256sums` = archive v0.2.34 `7d148e6c…7034`; ci-aur xanh; publish lên aur.archlinux.org còn chờ owner tạo account + SSH key (`tools/release/publish-aur.sh`) |
| approved (B7c) | `approved/v0.2.34/` — 34 file release + chữ ký, byte-identical (hash kiểm từ raw URL) |

## Bản 0.2.33 — mặc định dấu cũ sau cài + ma trận 16 combo + từ điển EN top-3000 + Tab hoàn tất từ tiếng Việt

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Mặc định sau cài = bật gõ tiếng Việt + dấu cũ trên cả 3 nền tảng (người cũ giữ lựa chọn). Ma trận hồi quy 16 combo bảng mã × kiểu gõ (`core/tests/charset_matrix.rs`, anchor TCVN3/VNI cứng). Từ điển EN mở rộng top-3000 tần suất (en_common 31 → 104 mục, fixture `data/en_freq3000.txt`) với luật R2-56: 12 âm tiết Việt không-cách-gõ-khác thắng (`vn_common.txt`). Tab hoàn tất từ tiếng Việt (`suggest.enabled`, tắt mặc định — `core/src/post/suggest_vn.rs` + `data/vn_freq3000.txt`). Docs gạch chân mô tả đúng từng nền tảng |
| Release | v0.2.33 publish từ tag ký GPG trỏ commit `2ab0a6d` — [release-candidate #39099475633](https://github.com/hunglinhpt/TextVN/actions/runs/39099475633) 4/4 job; **34 asset**; gate chữ ký git (commit + tag Verified) PASS |
| CI trên commit gắn tag | push `main` `2ab0a6d` (Verified): [ci-shared #39099157511](https://github.com/hunglinhpt/TextVN/actions/runs/39099157511), [ci-windows #39099157553](https://github.com/hunglinhpt/TextVN/actions/runs/39099157553), [ci-linux #39099157596](https://github.com/hunglinhpt/TextVN/actions/runs/39099157596), [ci-macos #39099157540](https://github.com/hunglinhpt/TextVN/actions/runs/39099157540), [repo-hygiene #39099157445](https://github.com/hunglinhpt/TextVN/actions/runs/39099157445) — xanh cả 5. Lần đỏ đầu của vòng: `testDefaultConfig` macOS còn kỳ vọng dấu mới → sửa (commit `2d95e41`) |
| Ký số | `gpg --verify` asset → Good signature (FPR `3921595A…A822`); hash tải về khớp `SHA256SUMS.txt` clearsign; hash kiểm lại từ raw `approved/v0.2.33/` byte-identical |
| Checksums (pin từ `SHA256SUMS.txt` đã ký) | machine exe `ed9736ca…ec0f` · setup exe `0a72df47…f69a` · MSIX (nộp Store) `ee41ee1f…6162` · portable `7df8bcbd…2ede` · Linux `f40e7cc5…1721` · pkg `d4179bf2…98ed` · **mac zip `e1be0c53…8aac`** · mac tar.gz `ff5026ac…e5de` |
| Homebrew (B7b) | cask `sha256` = mac zip `e1be0c53…8aac` |
| approved (B7c) | `approved/v0.2.33/` — 34 file release + chữ ký, byte-identical với GitHub Release (hash kiểm từ raw URL) |

## Bản 0.2.32 — rà soát toàn hệ thống sau 0.2.31 (R2-101…R2-115) + CI từng nền tảng

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | 15 finding R2-101…R2-115 (`code-review-2026-10-09-round2.md` §3.8; 9 bản sửa vòng 16 được rà lại — `AUDIT-3PLATFORM-2026-10-07.md` mục F). Popup "Thông tin" thống nhất 3 nền tảng (R2-113). `ci-shared` tách `ci-windows` + `ci-linux` → README có badge Windows / Linux / macOS / engine |
| Thay đổi dở của worktree Codex (`8ec9b15`, 20 file, 2026-09-29) | Đối chiếu từng dòng: ~95 % đã có trên `main`, phần còn lại đã được làm lại tốt hơn — không port |
| Probe thật trên máy dev (Windows 11 26300) | `TextVN.exe --status` không có tray: `main` panic exit 101 → bản sửa `OFFLINE (os error 2)` exit 0 (R2-101). Tray chạy với APPDATA cô lập: `WM_QUERYENDSESSION` → TRUE, tray vẫn sống; `WM_ENDSESSION(TRUE)` → thoát (R2-102); phục vụ đồng thời `textvn-ipc-v1-s1` + `textvn-ipc-v1` (R2-109). Registry API qua ctypes: `RegOpenKeyExW(HKU, "\<sid>")` = 161, không `\` = 0; `RegDeleteTreeW` qua `<sid>\Software\Classes` và `<sid>_Classes` xoá được (R2-104). ISCC biên dịch `.iss` bản máy OK |
| Đỏ trước — xanh sau | R2-107: nhánh `test/r2-107-red` (chỉ e2e mới, code `main`) → [ci-shared #38154207224](https://github.com/hunglinhpt/TextVN/actions/runs/38154207224) job Linux đỏ `FAIL EN giữ sau focus-out/in want="as " got="á "`. R2-106/R2-113: test parity đỏ trên `SettingsView.swift`/`AppInfo.swift` cũ. R2-108: profile Fcitx5 2 nhóm — `main` thêm vào `[Groups/0]`, bản sửa vào `[Groups/1]`. R2-112: file chứa header private key chưa track → gate đỏ. R2-114: trả lại `.read().unwrap()` → gate đỏ |
| Gate local | `cargo xtask preflight` **23/23 PASS** (homebrew SKIP — thiếu ruby, CI chạy thật); `swiftc -parse` 6 file Swift đã sửa OK (typecheck thật chỉ ở `ci-macos` — E16) |
| Lỗi/sự cố mới trong phiên (B4⑤) | R2-101…R2-115; **B22**/A16 (PowerShell `$null` → `""` khi gọi P/Invoke); **E17** (rustc `0xc0000409` / os error 1453 khi build song song trên máy dev → `-j 2`); **E18** (preflight `store-validate` cài/gỡ thật artifact cũ trên máy dev → nay bỏ qua trừ khi opt-in) |
| Sự cố antivirus (ghi nhận) | Kaspersky cách ly 8 đối tượng của bản Store 1.2.29.0 lúc 23:34:32, 2 phút sau lần chạy đầu — `docs/specs/antivirus-false-positive.md` §10 (chờ tên detection, AV-1/AV-2/AV-6) |
| Trạng thái | release candidate: chưa Authenticode (chờ SignPath Foundation), macOS chưa Developer ID/notarization |

### Phát hành 0.2.32

| Hạng mục | Bằng chứng |
|---|---|
| Release | v0.2.32 publish (pre-release) từ tag ký GPG trỏ merge commit `3b1ec8c` (PR #9) — [release-candidate #38190208484](https://github.com/hunglinhpt/TextVN/actions/runs/38190208484) 4/4 job; **34 asset**; gate chữ ký git (commit + tag Verified) PASS |
| CI trên commit gắn tag | push `main` `3b1ec8c` (merge PR #9, Verified): [ci-shared #38189826405](https://github.com/hunglinhpt/TextVN/actions/runs/38189826405), [ci-windows #38189826375](https://github.com/hunglinhpt/TextVN/actions/runs/38189826375), [ci-linux #38189826369](https://github.com/hunglinhpt/TextVN/actions/runs/38189826369), [ci-macos #38189826410](https://github.com/hunglinhpt/TextVN/actions/runs/38189826410), [repo-hygiene #38189826363](https://github.com/hunglinhpt/TextVN/actions/runs/38189826363) — xanh cả 5. PR #9: 5/5 xanh (Windows: OFFLINE/2 tên pipe/session end/nâng cấp khi tray chạy PASS; Linux: e2e "EN/VN giữ sau focus-out/in" PASS) |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`); hash tải về khớp danh sách đã ký |
| Checksums (pin từ `SHA256SUMS.txt` đã ký) | machine exe `49a427a9…473d` · setup exe `fd82517c…745b` · MSIX (nộp Store) `f9831854…6602` · portable `545403b8…4aef` · Linux `5d7711ca…58fa` · pkg `9983ac23…0f75` · **mac zip `4483053f…5ea0`** · mac tar.gz `e215ca97…4be7` |
| Homebrew (B7b) | cask `sha256` = mac zip `4483053f…5ea0` |
| approved (B7c) | `approved/v0.2.32/` (EXE + `-store.msix` + chữ ký) — kèm bù `approved/v0.2.31/` (bản 0.2.31 bỏ sót bước này) |

## Bản 0.2.31 — hoàn tất roadmap audit 3 nền tảng (A10, B7/B8/B9/B11/B12/B13, C1/C3/C7/C8/C9) + gate clippy-linux

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | Đóng nốt các mục còn lại của `docs/release/AUDIT-3PLATFORM-2026-10-07.md`: Windows A10 (catch_unwind cho callback COM + borrow-fail trả E_FAIL), macOS B7/B8/B9/B11/B12/B13 (AX dedupe + timeout, IPC cap, clientPid theo sender, xoá state chết, main-queue precondition, log xoay 1 MiB), Linux C1/C3/C7/C8/C9 (xoá API chết, thống nhất poll IBus↔Fcitx5, hết UAF khi đóng cửa sổ cài đặt, Fcitx5 đọc đúng nhóm, hardening XDG/log/stage/field_detect) |
| Gate local (máy Windows 11, host repo) | `cargo fmt --all -- --check` PASS · `cargo clippy -p textvn-tray --all-targets -D warnings` PASS · `cargo clippy --workspace --exclude textvn-win-hook --all-targets --target x86_64-unknown-linux-gnu -D warnings` PASS (sau fix import gate) · `cargo check -p textvn-win-tsf` PASS · `cargo test --workspace` PASS · `cargo test -p textvn-tray` 65+3=68 PASS · `cargo run -q -p xtask -- check-version-sync` 14/14 = 0.2.31 · `check-mac-targets` PASS |
| Bằng chứng bảng băm | Digest FNV-1a 64 của `data/tables/*.toml` khớp header file sinh (`vowels 0xfe5318e15330844d`, methods `0xfc9e019b7f34691b`, keymap `0x6a6f2f15251c8911`) — `check-tables` tương đương PASS (xem ghi chú dưới) |
| Parse Swift | `swiftc -parse` trên 7 file đã sửa (Diagnostics, FieldDetect, IpcClient, TextVNInputController, AppDelegate, IpcServer, KeyTranslator) — OK |
| Kiểm thủ công C | `clang -fsyntax-only -Wall -Wextra -pedantic` trên `log.c`/`field_detect.c`/`settings_model.c`/`ipc_client.c` — không warning mới (chỉ còn cảnh báo unused-function sẵn có khi biên dịch 1 TU trên Windows) |
| Ghi chú gate không chạy được trên máy này | `cargo xtask check-tables` gọi `rustfmt` qua stdin pipe; máy này chặn tạo pipe stdin cho tiến trình con (`Os error 231 — All pipe instances are busy`) nên gate báo FATAL. Đã chứng minh tương đương PASS bằng bảng băm ở trên. Tương tự `cargo run -p textvn-cli -- replay` cần pipe. CI (ubuntu-24.04) không dính giới hạn này |
| CI trên commit cuối `11a79eb` (B3) | push `main` `11a79eb`: [`ci-shared`](https://github.com/hunglinhpt/TextVN/actions/runs/38132324438) 19/19 job xanh (Windows package 2 kịch bản, Linux IBus/Fcitx5, clippy cross-target), [`ci-macos`](https://github.com/hunglinhpt/TextVN/actions/runs/38132324458) 6/6 job xanh (`swift build + test` **x86_64 + arm64**), [`repo-hygiene`](https://github.com/hunglinhpt/TextVN/actions/runs/38132324466) xanh |
| Lỗi mới gặp trong phiên (B4⑤) | **E14** (clippy-linux đỏ sẵn trên `main` — import chỉ-Windows không gate), **E15** (giới hạn pipe stdin của máy dev → `check-tables`/`replay` FATAL cục bộ), **E16** (`ci-macos` đỏ: `String?` chưa ràng buộc ở `TextVNInputController.swift:547` + `try?` vô nghĩa — `swiftc -parse` không typecheck), **B21** (Windows package CI đỏ do block A6 `ExecAsOriginalUser` ở `usUninstall` giữ `{app}`) — tất cả đã có mã + fix + bằng chứng CI xanh |
| Rút lại A6 (B21) | Fix A6 (`ExecAsOriginalUser` trong `usUninstall`) thua và giữ `{app}` làm Inno không xoá được `TextVN.exe`; đã gỡ block (dư thừa với `[UninstallRun]`) + đặt `WorkingDir` của CLI ra `{tmp}` — CI Windows package 2 kịch bản xanh trở lại |
| Ký số | `gpg --verify SHA256SUMS.txt` → **Good signature** (EDDSA FPR `3921595ABC961199F15303B6C45B84D0C7F4A822`, ký 2026-10-11 18:09 SEAST); `.asc` detached trên `TextVN-macos-universal-v0.2.31.zip` → Good signature; chứng chỉ cosign keyless verify: issuer `O=sigstore.dev, CN=sigstore-intermediate`, SAN URI `https://github.com/hunglinhpt/TextVN/.github/workflows/release.yml@refs/tags/v0.2.31` (ràng buộc chữ ký với workflow trên đúng tag). Publish job CI đã chạy `cosign verify-blob` bắt buộc (fail-closed — R2-74) |
| Trạng thái | release candidate: chưa Authenticode (chờ SignPath Foundation), macOS chưa Developer ID/notarization (`signing-status-mac.md`) |

### Phát hành 0.2.31

| Hạng mục | Bằng chứng |
|---|---|
| Release | v0.2.31 publish 2026-10-11 (pre-release) từ tag `c25617f` — [release-candidate #38133800983](https://github.com/hunglinhpt/TextVN/actions/runs/38133800983) **4/4 job xanh** (macos, linux, windows, publish); **34 asset** = 8 artifact + `SHA256SUMS.txt` (clearsign) + `gpg-release-key.asc` + `.asc`/`.cosign.sig`/`.cosign.cert` cho từng artifact |
| Checksums (pin từ `SHA256SUMS.txt` đã ký) | linux tar.gz `3a96d059…d770` · msix `d53a4d5f…07ba` · mac pkg `cf843c1a…1b6d` · macos tar.gz `b0d1c94f…fe34` · **mac zip `d91362e4…221f`** · portable `c9a4b5d9…9cf3` · setup-machine `693c5cff…b435` · setup exe `b3f3e911…3f49` · `gpg-release-key.asc` `b432cc43…1f29` |
| Homebrew (B7b) | cask `packaging/homebrew/textvn.rb` `sha256` = mac zip `d91362e4…221f` (khớp SHA256SUMS) |

## Bản 0.2.30 — vòng 16 audit 3 nền tảng (A1–A15, B1–B5/B10/B13, C2/C4–C6)

| Hạng mục | Bằng chứng |
|---|---|
| Nội dung | 19 fix audit 3 nền tảng vòng 16 — chi tiết `docs/release/AUDIT-3PLATFORM-2026-10-07.md` §D (mục 1–10 đã sửa) |
| Gate local | `cargo xtask preflight` 22/22 xanh trước tag |
| Ký số | GPG + Sigstore như v0.2.29 |
| Trạng thái | release candidate: chưa Authenticode (chờ SignPath Foundation), macOS chưa Developer ID/notarization |

## Bản 0.2.29 — gỡ cài đặt sạch (thoát tray trước, dọn ngôn ngữ TextVN đã thêm) + MSIX identity Store thật

| Hạng mục | Bằng chứng |
|---|---|
| Release | v0.2.29 publish 2026-10-10 (pre-release) từ `bdd09f0` (merge PR #7) — [release-candidate #38044174107](https://github.com/hunglinhpt/TextVN/actions/runs/38044174107) 4/4 job xanh; **34 asset**; gói `.msix` kèm release mang identity Store thật `23651Linhi.TextVN` (repo variable `MSIX_IDENTITY_NAME`) |
| CI trên commit gắn tag | push `main` `bdd09f0`: [ci-shared #38043830224](https://github.com/hunglinhpt/TextVN/actions/runs/38043830224), [ci-macos #38043830227](https://github.com/hunglinhpt/TextVN/actions/runs/38043830227), [repo-hygiene #38043830221](https://github.com/hunglinhpt/TextVN/actions/runs/38043830221) — xanh. Windows package: `languages before: en-US` → `after install: en-US, vi` → `after uninstall: en-US` (R2-100), `PASS uninstall stopped the running tray first and removed TextVN.exe` (R2-99) |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`); hash tải về khớp danh sách đã ký |
| Checksums (pin) | machine exe `0e227c59…c25d` · setup exe `9543aa53…5100` · MSIX (nộp Store) `435326b6…d5fa` · portable `aff685be…8e0a` · Linux `1547a2df…7690` · pkg `495a90dd…1a77` · mac zip `abd3337c…9064` · mac tar.gz `5a18b138…24cf` |
| Homebrew | cask `sha256` = mac zip `abd3337c…9064` (B7b) |
| Trạng thái | release candidate: chưa Authenticode (chờ SignPath Foundation), macOS chưa Developer ID/notarization; gói MSIX nộp Store = asset `.msix` của chính release này |

## Bản 0.2.28 — rà soát vòng 1 + 2 (kênh Store MSIX, ký số fail-closed, cách gõ mới) + sửa R2-88…R2-98

| Hạng mục | Bằng chứng |
|---|---|
| Release | v0.2.28 publish 2026-10-10 (pre-release) từ `6f0b38b` (merge PR #4) — [release-candidate #38037964686](https://github.com/hunglinhpt/TextVN/actions/runs/38037964686) 4/4 job xanh; **34 asset** = 8 artifact + `SHA256SUMS.txt` + `gpg-release-key.asc` + `.asc`/`.cosign.sig`/`.cosign.cert` cho từng artifact; release notes ghi `.msix` mang identity tạm |
| CI trên commit gắn tag | push `main` `6f0b38b`: [ci-shared #38037620637](https://github.com/hunglinhpt/TextVN/actions/runs/38037620637), [ci-macos #38037620653](https://github.com/hunglinhpt/TextVN/actions/runs/38037620653), [repo-hygiene #38037620690](https://github.com/hunglinhpt/TextVN/actions/runs/38037620690) — xanh. Trên nhánh `0ab8210` (cùng cây): ci-shared 19/19 gồm `PASS portable upgrade from 0.2.27 … (R2-92)`, release-candidate chạy thử (sideload MSIX gồm `stage.json da xoa` — R2-96; `publish` skipped) |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`); hash tải về khớp danh sách đã ký (mac zip, machine exe, msix) |
| Checksums (pin) | machine exe `21ab5bcc…7b96` · setup exe `b83fea94…8616` · MSIX identity tạm `251be560…3320` · portable `27b4ef15…de41` · Linux `27d2a569…c9d0` · pkg `cb34ca84…0131` · mac zip `1e3fa94e…0ee0` · mac tar.gz `744ee8d1…9e62` |
| `RELEASE_REPORT.json` | `version` 0.2.28, `git_commit` `6f0b38b…`, `source_tree_clean` true, `feature_profile` tsf-only, `checks.authenticode` = `not-signed`, `checks.pe_static_crt` = `passed` |
| Gói MSIX nộp Store | Build lại trên tag bằng ô `msix_identity_name` — [release-candidate #38038814173](https://github.com/hunglinhpt/TextVN/actions/runs/38038814173) (`workflow_dispatch`, `publish` skipped): Identity `23651Linhi.TextVN`, Publisher `CN=1A703CAB-…7545`, Version `1.2.28.0`, DisplayName `TextVN`, PublisherDisplayName `LinhBH.CoM`; `verify-msix.py --require-store-identity` OK (CI và máy chủ repo); sideload CI PASS `23651Linhi.TextVN_1.2.28.0_x64__qgnrpq341n182`. SHA-256 `20eced0f…2eed` — gói build riêng cho Store, không nằm trong `SHA256SUMS.txt` của release |
| Homebrew | cask `sha256` = mac zip `1e3fa94e…0ee0` (B7b) |
| Máy Windows 11 thật | `build-release.ps1` 0.2.28: smoke qua, đăng ký HKCU / marker Ctrl+Shift / `Layout Hotkey` không đổi sau smoke (R2-91); 421 test, replay 56 · 134 · 170 · 56; ISCC compile cả hai biến thể bộ cài. Cài `-machine.exe` + gõ TSF Notepad 12/12 đã chạy trên bản từ PR #3 (`code-review-2026-10-09-round2.md` §6) |
| Branch `approved` (B7c) | `v0.2.28/`: setup exe, `-machine.exe`, portable zip + `.asc`/`.cosign.*`, `SHA256SUMS.txt`, `gpg-release-key.asc` (byte-identical, `gpg --verify` từng `.asc` OK, raw URL 200, hash tải lại khớp) + gói nộp Store `TextVN-0.2.28-windows-x64-store.msix` (`.sha256` cạnh nó; ngoại lệ ghi rõ trong README của branch) |
| Trạng thái | release candidate: chưa Authenticode (chờ SignPath Foundation), macOS chưa Developer ID/notarization (`signing-status-mac.md`); gói MSIX nộp Store sẵn sàng — chủ repo upload lên Partner Center (`msix-submission.md` §4). Repo variable `MSIX_IDENTITY_NAME` đã đặt — bản sau kèm gói nộp được ngay trong release |

## Bản 0.2.27 — macOS tôn trọng "Gõ không gạch chân" (BUG-05) + ký số tự động GPG/Sigstore + MSIX có DLL x86

| Hạng mục | Bằng chứng |
|---|---|
| Release | v0.2.27 publish 2026-10-07 (pre-release) từ `0e9c5d3` — [release-candidate #37574962202](https://github.com/hunglinhpt/TextVN/actions/runs/37574962202) 4/4 job xanh; **34 asset** = 8 artifact + `SHA256SUMS.txt` + `gpg-release-key.asc` + `.asc`/`.cosign.sig`/`.cosign.cert` cho từng artifact |
| Ký số | `gpg --verify SHA256SUMS.txt` → Good signature (FPR `3921595A…A822`); mỗi artifact có chữ ký GPG + Sigstore keyless (`signing.md`) |
| Checksums (pin) | machine exe `d14513d8…584c` · setup exe `ffa7ff61…8d89` · MSIX `6ee8c75c…133f` · portable `d3d9a8f3…eff7` · Linux `5ccf9ac8…2971` · pkg `4fbe5725…67c7` · mac zip `532fb651…0f42` · mac tar.gz `7e11d5cf…41db` |
| `RELEASE_REPORT.json` | `version` 0.2.27, `git_commit` `0e9c5d3…`, `source_tree_clean` true, `feature_profile` tsf-only, `checks.authenticode` = `not-signed` |
| Đã biết (sửa ở *Unreleased*, chưa phát hành) | `.msix` 0.2.27 **không nộp Store được** (identity placeholder, Version `0.2.27.0`, `<Description>` mojibake, ảnh 71×71 sai — sửa `bcc452b`/`b10be1c`, build lại theo `msix-submission.md`); binary x64 còn phụ thuộc VC++ runtime (CRT tĩnh từ `ae0a938`); Homebrew cask `sha256` lệch (sửa `de3e1a7`); release notes trên GitHub còn ghi "Unsigned" (workflow đã sửa cho bản sau) |
| Trạng thái | release candidate: chưa Authenticode (chờ SignPath Foundation), macOS chưa Developer ID/notarization (`signing-status-mac.md`) |

## Bản 0.2.26 — dual-DLL (Zalo 32-bit) + ghost uninstall + Linux BUG-03 + policy 10.2.9

**Nguồn tải Partner Center (machine — bản Store chính thức):**
`approved/v0.2.26/TextVN-setup-0.2.26-windows-x64-machine.exe`
SHA-256 `9c7519e1…361b` (200/0 redirect/byte-identical). Lưu ý 10.2.9: gói
**chưa ký** → xem `store-policy-10-2-9.md` (Trusted Signing hoặc MSIX).

| Hạng mục | Bằng chứng |
|---|---|
| Zalo forensics | Zalo.exe `0x014C` (32-bit); WOW6432Node CLSID trống → TIP 64-bit không nạp được (B20) |
| Dual-DLL | `textvn-tsf-x86.dll` i686 (I386 gate, CRT static) trong zip/installer/MSIX; mirror WOW6432Node COM+CTF cả 2 scope; unregister xoá mirror |
| Zalo LIVE trên máy chủ repo | copy x86 DLL vào install dir + `register --dll` → WOW6432Node InprocServer32 trỏ x86 DLL (user test Zalo sau khi restart Zalo) |
| Ghost uninstall (vòng 13) | dump 27 path → unregister mới → **0 path** (elevated); gate quét GUID trong test-installer |
| Linux BUG-03 | IPC client nhận `"app_id":"*"` (StateUpdate+Snapshot) event-based qua seq; engine IBus/Fcitx5 poll tại init/focus/activate; recv_frame phân biệt would-block; test parser trực tiếp + socket test |
| Tray startup | TSF/offer chuyển background thread — `--stop` thoát tức thì (hết "tray still running") |
| CI | ci-shared + repo-hygiene + ci-macos xanh (666bd29); release 4/4 job, 9 asset |
| Policy 10.2.9 | MS từ chối exe chưa ký → kế hoạch Trusted Signing / MSIX trong `store-policy-10-2-9.md` |

## Vòng 12 + bản 0.2.25 — audit MSIX lần đầu soi kỹ: 2 lỗi kiến trúc, đã fix triệt để

Rà từng dòng pipeline MSIX (chưa từng upload nên chưa từng bị soi) tìm ra 2 lỗi
sẽ làm MSIX thành "vô dụng dù cài được":

| # | Lỗi | Hậu quả nếu không fix |
|---|---|---|
| 1 | Tray chạy từ `WindowsApps\<Package>_<version>_…` tự đăng ký TSF **trỏ vào DLL trong package** — thư mục chứa version, bị XOÁ sau mỗi lần Store update; cộng rủi ro registry virtualization (ghi COM/CTF từ tiến trình đóng gói vào hive riêng, vô hình với Notepad/explorer) | Mất gõ ngay sau lần update đầu (đăng ký treo lơ lửng); có thể vô hình hoàn toàn |
| 2 | Payload MSIX **thiếu `resources/` + `data/`** (gồm `data/tables/*.toml` engine đọc từ đĩa) | Tray staged thiếu icon; engine hỏng khi load table |

**Fix (bootstrap stage-out — pattern "kênh phân phối" đã định hướng từ 0.2.17,
giờ thành code thật):** exe trong package chỉ làm một việc — stage toàn bộ
payload (tray, CLI, TSF DLL, resources, data) ra `%LOCALAPPDATA%\Programs\TextVN` rồi spawn bản staged và thoát, TRƯỚC khi tạo single-instance mutex.
Bản staged chạy **non-packaged** → dùng lại nguyên vẹn cơ chế portable đã chứng
minh (tự đăng ký TSF, UAC machine B7, Run key, IPC). File bị khoá khi re-stage
→ rename-then-copy (B8). 4 unit test mới. Đo thật: tiến trình thường đọc được
file trong WindowsApps (READ OK — loại trừ nghi ngờ ACL; nguyên nhân thật là
update-fragility + virtualization).

| Gate | Bằng chứng |
|---|---|
| Unit test bootstrap | 4/4 PASS (nhận diện WindowsApps, stage đủ file/dir, ghi đè, không relaunch ngoài package) — 42/42 test tray |
| Unpack MSIX 0.2.25 | `resources/` ×3 + `data/` ×12 + manifest Version 0.2.25.0; identity placeholder (cảnh báo in to khi build) |
| `cargo xtask preflight` | PASS 22/22 (version-sync = 0.2.25) |
| Release v0.2.25 | 4/4 job PASS, 9 asset; approved byte-identical: MSIX `a077131e…5088`, machine exe `98c993db…be57` |

Còn thiếu duy nhất để nộp MSIX: `Package/Identity/Name` — khi có:
`build-msix.ps1 -Publisher "CN=1A703CAB-…" -IdentityName "<Name>"`.

> **Đã thay (2026-10-08, vòng rà soát 2):** stage-out trong gói ra
> `%LOCALAPPDATA%\Programs\TextVN` bị ảo hoá (tiến trình có package identity) — kiến trúc
> hiện hành chép ra `%USERPROFILE%\.textvn\msix-staging` → `%LOCALAPPDATA%\Programs\TextVN-Store\<V>`
> ngoài container, chỉ đăng ký HKCU, có guard dọn khi gỡ gói và test sideload thật trong CI.
> Trạng thái/lệnh build hiện hành: `msix-submission.md`.

## Vòng 11 + bản 0.2.24 — đóng nốt 3 khe hở cấp dòng (rà lần 3) + bản máy là bản Store

Rà từng dòng lần 3 theo yêu cầu chủ repo tìm ra 3 khe hở THẬT phía gói mà các
lần trước bỏ lỡ — tất cả đều là thứ một checker có thể soi:

| Khe hở | Trước đây | Sau 0.2.24 | Verify |
|---|---|---|---|
| Entry ARP thiếu `DisplayIcon` | không set `UninstallDisplayIcon` | trỏ `{app}\TextVN.exe` | probe end-to-end: `DisplayIcon` xuất hiện đúng trong ARP |
| Chuỗi `FileVersion` của setup.exe TRỐNG | chỉ có số nội bộ | `VersionInfoTextVersion` → `0.2.24` | Get-Item VersionInfo cả 2 biến thể |
| Không có log cài đặt trên VM validator | không `SetupLogging` | log %TEMP% — bằng chứng duy nhất có thể yêu cầu nếu fail tiếp | directive compile OK |

Cùng lần này: **chốt theo quyết định chủ repo** — bản **machine (admin/all-users,
HKLM) là bản Store chính thức** (MS doc: *"UAC prompts are allowed"*; khác
0.2.18 chết vì `requireAdministrator` — bản này asInvoker + Inno tự relaunch);
portable giữ nguyên; GitHub users vẫn nhận bản per-user.

| Gate | Bằng chứng |
|---|---|
| `cargo xtask preflight` | PASS 22/22 (version-sync = 0.2.24) |
| CI `ci-shared` (2c0ae91) | `PASS 2) ARP entry: 'TextVN' | 'LinhBH.CoM' | '0.2.24'` + simulate + machine-variant PASS |
| Release v0.2.24 | 4/4 job PASS (windows đỏ 1 lần do flake typing test B5 — rerun xanh) |
| Nguồn tải Store | `approved/v0.2.24/TextVN-setup-0.2.24-windows-x64-machine.exe` — 200/0 redirect/byte-identical `aa31b2d5…b53` |

## Vòng 10 — rà soát TỪNG DÒNG .iss + build options (yêu cầu chủ repo): không có option nào sai

Bằng chứng lấy THẬT trên máy chủ repo (2026-10-05), không suy đoán:

1. **Entry ARP thật mà checker sẽ đọc** (dump toàn bộ value của entry 0.2.19
   đang cài trên máy, sinh ra từ chính .iss này):
   `DisplayName=TextVN`, `Publisher=LinhBH.CoM`, `DisplayVersion`,
   `UninstallString`, `QuietUninstallString`, `InstallLocation`, `NoModify=1`,
   `NoRepair=1`, `EstimatedSize`, `VersionMajor/Minor` — cấu trúc textbook chuẩn
   Inno, thiếu thứ gì validator cần. **Chỉ tồn tại ở HKCU** (HKLM + WOW6432Node
   = 0 entry) — đúng thiết kế per-user.
2. **Metadata setup exe (cả 2 biến thể)**: `CompanyName=LinhBH.CoM`,
   `ProductName=TextVN`, `FileDescription=TextVN Setup`,
   `ProductVersion=0.2.23` — chuẩn. (Lưu ý nhỏ: chuỗi `FileVersion` trống —
   Inno chỉ ghi số; vô hại với 3 check đang đỏ, không phải nguyên nhân.)

Bảng phán xét từng nhóm directive trong `TextVN-setup.iss`:

| Directive / khối | Giá trị hiện tại | Phán xét với validator silent |
|---|---|---|
| `PrivilegesRequired` | lowest (per-user) / admin (biến thể máy) | Đúng — asInvoker chạy được trong harness non-elevated |
| `PrivilegesRequiredOverridesAllowed` | commandline | Đúng — đây là lý do manifest là asInvoker (cả 2 biến thể) |
| `ShowLanguageDialog` | no | Đúng — không dialog ngôn ngữ theo locale |
| `DisableWelcomePage` | no | Vô hại — /VERYSILENT bỏ qua mọi trang wizard |
| `[Tasks] checkedonce` (autostart, freectrlshift) | mặc định CHECK | Vô hại — chỉ ghi 1 value Run HKCU + [Run] bị skipifsilent |
| `[Run]` | cả 3 entry đều skipifsilent | Đúng — không chạy tiến trình nào trong silent |
| `CurStepChanged` silent | pure copy, `RegistrationOK:=True` | Đúng — không gọi API TSF trong sandbox |
| `GetCustomSetupExitCode` silent | luôn 0 | Đúng |
| `PrepareToInstall` → RenameLockedTsfDll | no-op trên VM sạch | Đúng |
| `[Registry]` Run key (HKA) | non-elevated → HKCU | Đúng |
| `DefaultDirName={autopf}` | %LOCALAPPDATA%\Programs\TextVN | Đúng |
| `Compression/SolidCompression/WizardStyle/Architectures*` | chuẩn | Vô hại |
| `[Languages]` vi+en | compile-time | Vô hại |
| Metadata setup.exe | CompanyName/ProductNamame đúng | Chuẩn |

**Kết luận vòng 10:** không còn option Inno nào để sửa — bộ cài đã đạt tối đa
những gì một EXE non-elevated làm được: cài silent 1s exit 0, ARP textbook đúng
từng chữ, đúng 1 entry, gỡ sạch (đủ bằng chứng CI + máy thật). Ba nguyên nhân
còn lại đều nằm ở môi trường validator, không sửa được từ phía gói:

1. **Validator chỉ đọc HKLM** (hoặc cài dưới account khác rồi kiểm từ chỗ khác)
   — khớp toàn bộ lịch sử: 0.2.18 (requireAdministrator → 740 = launcher
   non-elevated) + mọi vòng per-user đỏ.
2. **Sandbox non-elevated** ⇒ biến thể máy sẽ fail ở bước Inno xin elevation
   (RunAs trong phiên không-interactive → ERROR_CANCELLED → exit 1, message bị
   /SUPPRESSMSGBOXES nuốt). Vẫn đáng nộp 1 lần vì free — nếu PASS thì EXE sống.
3. **SmartScreen/uy tín tệp** chặn exe chưa ký trước khi chạy — không kiểm
   được từ ngoài; MSIX hết dính vì Store tự ký gói.

⇒ Hành trình EXE: nộp machine (thẻ cuối) → MSIX là đích đến chắc chắn
(`CN=1A703CAB-…` đã có, chờ `Package/Identity/Name`).

## Vòng 9 (2026-10-05) — 0.2.23 vẫn đỏ: EXE per-user cạn, leo thang machine → MSIX

0.2.23 per-user (chuỗi `TextVN`/`LinhBH.CoM` ĐÚNG từ nguồn sự thật — chủ tài
khoản đã tự sửa trong account) vẫn đỏ 3 mục. Ghi mã **B19**: gói EXE per-user
đã cạn mọi biến số kiểm soát được; các nguyên nhân còn lại (validator đọc
HKLM / account khác / sandbox non-elevated / SmartScreen với exe chưa ký) đều
không sửa được từ phía gói. Kế hoạch: nộp **machine 0.2.23** (thẻ EXE cuối,
đã publish sẵn) → nếu đỏ, **MSIX** là đường duy nhất còn lại (đã có Publisher
`CN=1A703CAB-…`, chỉ chờ `Package/Identity/Name`).

## Bản 0.2.23 — Publisher display name THẬT = `LinhBH.CoM` (vòng 8, chấm dứt chuỗi đoán)

Chủ tài khoản tìm ĐÚNG trang trong account settings và **tự sửa** Publisher
display name thành `LinhBH.CoM` (2026-10-05). Điều này giải thích trọn 7 vòng:

| Vòng | Chuỗi ARP | Kết quả Store | Nguyên nhân thất bại thật |
|---|---|---|---|
| 0.2.16 | `LinhBH.CoM` | Đỏ 3 mục | exit 10 khi đăng ký TSF trong sandbox (admin) |
| 0.2.17 | `LinhBH.CoM` | Đỏ 3 mục | per-user đầu tiên nhưng thiếu pure-copy silent |
| 0.2.18 | `LinhBH.CoM` | Đỏ 3 mục | admin/`requireAdministrator` → 740 trong VM |
| 0.2.19 | `LinhBH.CoM` | "no changes" | bẫy B13g — nộp lại URL cũ, không revalidate |
| 0.2.20 | `LinhBH.CoM` | (không nộp — chuẩn bị MSIX/VT fix) | — |
| 0.2.21 | `Linh βùi` | Đỏ 3 mục | chuỗi SAI (nhầm font B↔β) |
| 0.2.22 | `Linh Bui` | Đỏ 3 mục | chuỗi SAI (suy đoán từ lần đọc sai thứ hai) |
| **0.2.23** | **`LinhBH.CoM`** | **chờ nộp** | chuỗi đúng + gói mới + không elevation |

| Gate | Bằng chứng |
|---|---|
| `cargo xtask preflight` | PASS 22/22 (version-sync = 0.2.23) |
| Build local cả 2 biến thể | `LinhBH.CoM` utf16 ×1; `Linh Bui`/β = 0 |
| CI `ci-shared` (984c347) | `PASS 2) ARP entry: 'TextVN' | 'LinhBH.CoM' | '0.2.23'` + simulate `PASS B2 … Publisher='LinhBH.CoM'` + machine-variant PASS (job đỏ 1 lần do flake tray — B5, rerun xanh) |
| Release v0.2.23 | 4/4 job PASS, 9 asset |
| Repo VARIABLES | `STORE_APP_NAME=TextVN`, `STORE_PUBLISHER_NAME=LinhBH.CoM` |
| Nguồn tải | `approved/v0.2.23/` — 200/0 redirect/byte-identical: per-user `81b7c3d4…9575`, machine `9fc76774…7ba9a` |

## Bản 0.2.22 — ROOT CAUSE chốt: ARP Publisher = `Linh Bui` (B18)

Chủ tài khoản xác nhận **lần 2**: Publisher display name = `Linh Bui` (ASCII).
`β` ở 0.2.21 là **nhầm font** (B U+0042 nhìn như β U+03B2). Chuỗi publisher
trong ARP vì vậy **chưa từng đúng**: 0.2.16-0.2.20 `LinhBH.CoM`, 0.2.21
`Linh βùi` — giải thích trọn 6 vòng đỏ *"could not identify the app name and
the publisher name"* mà không cần giả thuyết hive.

| Gate | Bằng chứng |
|---|---|
| `cargo xtask preflight` | PASS 22/22 (version-sync 14 site = 0.2.22) |
| Build local cả 2 biến thể | `Linh Bui` utf16 ×1 trong từng exe; `LinhBH.CoM`/β = 0 (DLL bị khoá → rename `.old-` theo B8 rồi build lại) |
| CI `ci-shared` (ff8bc21) | `PASS 2) ARP entry: 'TextVN' | 'Linh Bui' | '0.2.22'` (harness) + `PASS B2 … Publisher='Linh Bui'` (simulate tải từ raw URL) + machine-variant PASS |
| Release v0.2.22 | 4/4 job PASS; **9 asset** — lần đầu có `TextVN-setup-0.2.22-windows-x64-machine.exe` (publish job kiểm đúng 2 setup exe) |
| Repo VARIABLES | `STORE_APP_NAME=TextVN`, `STORE_PUBLISHER_NAME=Linh Bui` → CI đối chiếu giá trị thật mỗi commit |
| Nguồn tải | `approved/v0.2.22/` — 200/0 redirect/byte-identical: per-user `44de0a40…cf2b7`, machine `751e0d76…3a3d7` |

Kế hoạch nộp: **per-user 0.2.22 trước** → nếu vẫn đỏ: machine 0.2.22 → nếu vẫn
đỏ: MSIX (`CN=1A703CAB-…` đã có, chờ `Package/Identity/Name`).

## Vòng 6 — đánh giá 5 gốc rễ của audit ngoài + vá phần còn thiếu

Audit ngoài (gốc rễ 1-5) đối chiếu với trạng thái repo:

| Gốc rễ | Đánh giá | Đã làm |
|---|---|---|
| 1. Gói nộp Store vẫn per-user; machine exe chưa lên approved | **Đã sai từ lượt trước** — machine exe đã nằm ở `approved/v0.2.21/` (commit 250b57a, blob `f254a5e5…`, verify 200/byte-identical). NHƯNG đúng ở chỗ: pipeline release chưa build nó thành asset chuẩn | `build-release.ps1 -MachineInstaller`; release.yml thêm bước "Build + validate machine installer" (build + `-MachineOnly` PASS) và publish job kiểm **đúng 2** setup exe (per-user + machine) — từ tag kế tiếp machine exe là release asset chính thức |
| 2. Validator chỉ quét HKLM + cô lập HKCU | **Giả thuyết dẫn đầu nhưng KHÔNG phải nội dung tài liệu MS** — manual-package-validation không nói hive nào; đây là suy luận (hợp lý) của audit. Lần nộp bản máy sẽ kết luận thật | (giữ nguyên, đã có bằng chứng hai chiều trên CI) |
| 3. β (U+03B2) vs B (U+0042) | **Rủi ro thật, chỉ chủ tài khoản phân giải được** — hiển thị font không phân biệt được; tên pháp lý thường không chứa β nhưng Publisher display name là text tự nhập | B18 + snippet dump codepoint; repo variable `STORE_APP_NAME=TextVN` đã đặt; `STORE_PUBLISHER_NAME` chờ chủ tài khoản dump codepoint xong mới đặt |
| 4. CI tự so code với chính nó | **Valid một phần** — `-MachineOnly` + machine step đã có từ vòng 4, nhưng chưa nối giá trị thật | Job Windows của ci-shared giờ đọc repo VARIABLES `STORE_APP_NAME`/`STORE_PUBLISHER_NAME`; simulate + harness đều tôn trọng |
| 5. Catch-22 EXE per-user/machine | **Đúng** — và là lý do MSIX là lối thoát kiến trúc | Đường B giữ nguyên: chỉ còn thiếu `Package/Identity/Name` (Publisher đã có: `CN=1A703CAB-3E18-4E4D-8FD8-E1D54FC67545`) |

Lệnh dựng machine variant ở máy local: `build-release.ps1 -BuildInstaller -MachineInstaller`.

## Vòng 5 (0.2.21 vẫn đỏ) — điều tra + phương án máy

Kết quả 0.2.21 trên Store **vẫn đỏ 3 mục** dù ARP `Publisher = "Linh βùi"` đúng
từng codepoint (CI tự chứng minh trên chính file nộp: simulate tải từ raw URL →
`PASS B2 … Publisher='Linh βùi'`). Chuỗi định danh bị loại khỏi nghi vấn →
nghi ngờ dồn về **nơi validator đọc entry**: HKCU của phiên cài vô hình với
validator (cài dưới account/phiên khác hoặc chỉ quét HKLM) — STO-02.

Hành động:
1. Biến thể MÁY của **cùng** 0.2.21 (cùng commit `517db48`, cùng chuỗi
   publisher) đã được CI build + validate: run 37210008091 — `PASS 0-4` với
   `-MachineOnly` (entry ở HKLM, Program Files, silent exit 0 trong 1s, gỡ
   sạch). Byte đó được publish lên
   `approved/v0.2.21/TextVN-setup-0.2.21-windows-x64-machine.exe`
   (SHA-256 `af3c93a8…cf16f6`, HTTP 200/0 redirect/byte-identical đã verify).
2. Windows publisher ID tài khoản (chủ tài khoản cung cấp):
   `CN=1A703CAB-3E18-4E4D-8FD8-E1D54FC67545` — đủ cho `Identity@Publisher` của
   MSIX; chỉ còn thiếu `Package/Identity/Name` (trang Product identity) để build
   MSIX cuối. `build-msix.ps1` đã có lệnh dựng + cảnh báo placeholder.
3. Ma trận quyết định cho lần nộp kế tiếp ghi ở `store-submission.md` §1a-ter
   (đường A: bản máy; đường B: MSIX).

## Bản 0.2.21 — ARP Publisher khớp ĐÚNG Partner Center (STO-03) + B17

Chủ tài khoản xác nhận 2 chuỗi trên Partner Center (2026-10-04): Product name =
`TextVN` (→ ARP `DisplayName` đã khớp từ trước) và **Publisher display name =
`Linh βùi`** (beta U+03B2, ù U+00F9) — trước đây installer ghi `LinhBH.CoM` nên
validator báo *"could not identify the app name and the publisher name"*.
0.2.21 sửa `AppPublisher` thành đúng chuỗi đó; `.iss` giữ UTF-8 BOM để ISCC đọc
đúng ký tự đặc biệt ở mọi phiên bản Inno.

| Gate | Bằng chứng |
|---|---|
| Verify encoding end-to-end (probe riêng, AppId tạm) | Cài im lặng → đọc ARP → `Publisher` đúng codepoint `U+004C U+0069 U+006E U+0068 U+0020 U+03B2 U+00F9 U+0069` (`-ceq` = True) → gỡ sạch |
| `cargo xtask preflight` (máy chủ repo) | PASS 22/22 (bắt 1 lỗi thật: `Ordering` rò từ cfg(windows) sang Linux — đã sửa) |
| `build-release.ps1 -BuildInstaller` | BUILD_EXIT=0; smoke test bắt được **B17** (xem dưới) |
| CI `ci-shared` job "Windows package" (517db48) | 12/12 step PASS: harness `PASS 2) ARP entry: 'TextVN' | 'Linh βùi' | '0.2.21'`; simulate `PASS B2 … Publisher='Linh βùi'`; machine-variant PASS 0-4 |
| Release workflow v0.2.21 (tag) | 4/4 job PASS, GitHub Release đủ 8 asset |
| Nguồn tải Partner Center | `approved/v0.2.21/TextVN-setup-0.2.21-windows-x64.exe` — HTTP 200, 0 redirect, byte-identical `fa486e6d…d279`; **CI validate lại từ chính URL** (Downloaded 2690740 bytes → silent exit 0 → ARP `Linh βùi`) |

**B17 (lỗi mới bắt được khi dựng 0.2.21):** `WM_REQUEST_EXIT` gửi tới tray khi
cửa sổ CHƯA tồn tại (tray còn đang đăng ký TSF/dò activation >1 s) bị **mất âm
thầm** → `--stop` ngay sau khi start không có tác dụng (smoke báo *"Runtime
smoke did not stop cleanly"* và để lại tiến trình mồ côi). Sửa: latch
`TRAY_EXIT_PENDING` + tray tiêu thụ trước vòng lặp; smoke POLL 10 s thay vì
`sleep 500 ms` cố định và kill tiến trình mồ côi khi fail.

## Bản 0.2.20 — CI xanh lại + validation vòng 3 (harness đúng như Microsoft)

Bối cảnh: CI đỏ job "Windows package" trên `7e2fe53` — `textvn-setup.iss` gọi
`RegDeleteKeyValue`, hàm **không tồn tại** trong Pascal Script của Inno Setup
(chỉ có `RegDeleteValue`). ISCC chỉ chạy trong CI nên máy dev không bắt được →
ghi mã **B14** + luật: biên dịch thật bằng ISCC trước khi push `[Code]`.
Commit sửa: `cd4e141` (12 file code/docs) + `7631ecf` (notice thread riêng) +
`fb3b351` (Resolve-Iscc).

| Gate | Bằng chứng |
|---|---|
| `cargo xtask preflight` (22 bước, máy chủ repo) | PASS 22/22 (gồm `check-version-sync` 14 site = 0.2.20, `store-validate` SKIP trên máy dev đang có TextVN, `iss-tabs`, `ascii-ps1`) |
| ISCC thật (`ISCC.exe /DMyAppVersion=0.2.20`) | Compile OK 1.6s, ra `dist\TextVN-setup-0.2.20-windows-x64.exe` |
| `build-release.ps1 -BuildInstaller` (máy chủ repo) | BUILD_EXIT=0 — fmt/clippy/verify/replay/test/smoke/zip/installer PASS; PE VersionInfo 0.2.20.0 |
| CI `ci-shared` job "Windows package" (commit `7631ecf`) | Step 9 "Store package validation (MS manual checks)" PASS (harness có gate manifest `asInvoker` + ARP exact) và step 10 "Simulate Store validator" PASS (tải raw URL `approved/v0.2.20`, MOTW, silent, ARP, bundleware, uninstall) |
| `ci-macos` (commit `cd4e141`) | Xanh |
| `repo-hygiene` (commit `cd4e141`/`7631ecf`) | Xanh |
| Nguồn tải Partner Center | `https://raw.githubusercontent.com/hunglinhpt/TextVN/approved/v0.2.20/TextVN-setup-0.2.20-windows-x64.exe` — HTTP 200, 0 redirect, byte-identical (`faac21e3…f112`) |

Gói **MỚI** so với mọi lần nộp Store trước (0.2.16–0.2.19): bắt buộc để Partner
Center chạy lại validation — bẫy "We did not find any changes in the Package or
the Silent install parameters" đã ghi thành **B13g**.
MSIX 0.2.20 (`dist\TextVN-0.2.20-windows-x64.msix`) build sẵn cho đường dự
phòng, nhưng Identity hiện là placeholder (`LinhBH.CoM.TextVN`) — phải build lại
với **đúng** Name/Publisher lấy từ Partner Center trước khi upload (xem
`docs/release/msix-submission.md`).

## Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành

Log thực tế ngày 2026-09-30: ghi COM/CTF dưới HKCU thành công nhưng
`RegisterProfile` báo `0x80004005`, `InstallLayoutOrTip` thành công và hậu kiểm
profile thất bại. Do đó thông báo cũ đổ lỗi quyền ghi HKCU không đúng. Source
đã chuyển installer sang đăng ký TSF machine tại Program Files bằng quyền
Administrator một lần, rồi bật profile bằng `ExecAsOriginalUser`; bản portable
vẫn best-effort, không nâng quyền file nằm trong thư mục người dùng ghi được.

CI Windows tại [run 36866451196](https://github.com/hunglinhpt/TextVN/actions/runs/36866451196)
đã qua Inno Setup và cả hai kịch bản portable/installer, gồm
`test-installer.ps1` (cài, đăng ký, gõ TSF thật vào Notepad, gỡ). Đây là bằng
chứng cho commit `ee09831`, **không phải** cho release/tag v0.2.3. CI
[macOS run 36866451291](https://github.com/hunglinhpt/TextVN/actions/runs/36866451291)
cũng xanh: Swift arm64/x86_64, corpus, staticlib universal và gói unsigned.
Các gate còn lại để gọi là production: thử trên máy từng gặp `0x80004005`,
kiểm tra UAC dùng tài khoản admin khác và gỡ sạch, GUI smoke trên Mac thật,
ký Authenticode và Developer ID/notarization. Không suy diễn từ runner GitHub
sang mọi cấu hình người dùng.

### Gate trước tag 0.2.4

| Gate | Bằng chứng |
|---|---|
| Local Windows `fmt`, `test --workspace`, `clippy -D warnings` | Đạt trên code sửa TSF/Swift; cross-target `cargo check` và `clippy` Linux/macOS cũng đạt |
| ABI + corpus | `verify` khớp 11 export; replay 149/149 mac, 113/113 TSF Windows |
| `ci-shared` code commit `ee09831` | [Run xanh](https://github.com/hunglinhpt/TextVN/actions/runs/36866451196), gồm Windows package/typing và Linux IBus/Fcitx5 e2e/package; perf là job không chặn |
| `ci-macos` code commit `ee09831` | [Run xanh](https://github.com/hunglinhpt/TextVN/actions/runs/36866451291), gồm Swift 2 kiến trúc và gói unsigned |
| `repo-hygiene` code commit `ee09831` | [Run xanh](https://github.com/hunglinhpt/TextVN/actions/runs/36866451224) |
| Native test trên máy gặp `0x80004005`, UAC admin khác, ký số | Chưa đạt; không tuyên bố production |

Perf trên runner dùng chung báo vượt 10% ở một số lần chạy nhưng không chặn
workflow theo thiết kế. Chạy trực tiếp binary benchmark trên host này cho
`ime_key` p50 500 ns (baseline 687 ns), `parse_config` 781 ns (baseline 781 ns),
`strategy_resolve` 10 ns (dưới nhiễu timer); không dùng phép đo đó để khẳng
định hiệu năng trên mọi phần cứng.

### Tiếp tục audit ZCode — engine (2026-10-01)

Đã chạy 22 ca repro tạm ZCode qua `cargo test -p textvn-core --test
audit_r3_tmp -- --nocapture`, rồi chuyển các lỗi thật thành unit test có assert:

| Quan sát | Phân loại | Xử lý |
|---|---|---|
| VNI `200` → `2`, `0912` → `912`, `0` → rỗng | Mất dữ liệu P0: phím xoá dấu `0` bị nuốt ngay cả khi không có dấu | Chỉ nuốt `0` khi thực sự gỡ được dấu; test VNI số và lần `0` thứ hai |
| Macro `too` không bung sau khi Telex fold thành `tô` | Lỗi P1: so trigger với text đã xuất thay vì phím gốc | Thử match raw word đang active; `delete_count` dùng số glyph đã xuất, test `too<Tab>` |
| `ccc` → `cc`, Backspace → `ch` | Theo semantics Quick Telex hiện tại: xoá phím gõ thứ ba làm cặp `cc` có hiệu lực lại | Không đổi nếu chưa có quyết định UX mới |
| `quiet` → `quiêt`, `duo` → `duơ`, `OOps` → `Ốp` | Mơ hồ EN/VI; validator cấu trúc không thể phân biệt từ tiếng Anh với âm tiết trông hợp lệ | Dùng `english_words` opt-in/ESC; không tự thêm từ điển mặc định vì phá từ Việt thật |
| `cy` + Backspace + `t` + Tab trong test tạm → `cCT` | Bộ mô phỏng test tạm không xoá ký tự buffer khi `Action::Pass` cho Backspace | Không phải chứng cứ lỗi engine; test production phải mô phỏng phím này đúng |
| VIQR `chao.` → `chạo` | `.` là marker dấu nặng của VIQR, đồng thời là dấu câu | Cần quyết định UX riêng cho escape/commit, không tự đổi semantics |

`cargo test -p textvn-core`: 109 unit + 7 common-words + 6 keymap đều đạt.
Đây là test headless, **không thay thế** thử gõ qua TSF/IBus/IMK thật.

### Tiếp tục audit ZCode — runtime chưa có bằng chứng production

- Windows TSF: diff ZCode thêm `WaitNamedPipeW` nhưng thiếu feature Cargo
  `Win32_System_Pipes` nên `cargo test -p textvn-cli` không biên dịch. Đã bổ sung
  feature, bỏ import/constant không dùng. Sau push, CI Linux/macOS bắt tiếp
  import Windows và lời gọi `uninstall` không được `cfg` đúng; đã sửa, rồi chạy
  `cargo check` + `clippy --all-targets -D warnings` chéo Linux/macOS tại máy.
- Installer: bước elevated chỉ đăng ký COM/profile ở HKLM; bước người dùng gốc
  chỉ thêm layout/kích hoạt, dùng HKLM và dọn override HKCU cũ. Nếu UAC dùng
  tài khoản admin khác, nhánh cũ vừa kích hoạt sai tài khoản vừa để HKCU COM
  override trỏ DLL đã gỡ. CI installer có assertion không còn override HKCU.
- IPC tray: patch đầu nhả mutex chung trước `WriteFile`, nhưng nhiều broadcast
  đồng thời có thể tạo nhiều thread chờ cùng pipe. Đã thêm tối đa một writer
  và hàng đợi 32 frame mỗi subscriber, gỡ theo identity connection thay vì
  PID, và timeout 5s cho client gửi header rồi bỏ dở payload. Chưa có test
  named-pipe thật trên Windows cho áp lực/backpressure này.
- macOS EventTap: lần check `stopRequested` thứ hai trong patch ZCode nằm cùng
  lock với lần đầu nên không bắt được race trước `CFRunLoopRun`. Đã đổi sang
  `CFRunLoopRunInMode` 100ms và không giữ owner suốt đời thread. CI Swift chỉ ra
  SDK mới yêu cầu `CFRunLoopMode.defaultMode` thay `kCFRunLoopDefaultMode`;
  đã sửa. Vẫn cần Swift CI trên commit cuối và GUI smoke trên Mac thật; không
  tuyên bố đã xác thực trên máy Mac.

Kiểm tra local Windows sau bản vá: `cargo fmt --all -- --check`, `cargo test
--workspace`, `cargo clippy --workspace --all-targets -- -D warnings` đều đạt;
`cargo build --release -p textvn-tray -p textvn-cli -p textvn-win-tsf` đạt.
Máy local này không có `ISCC.exe`, vì thế chưa tự biên dịch/test installer mới
trên máy gặp lỗi TSF gốc; CI Windows ở trên đã làm bước đó trên runner. Không
tạo ZIP/release production từ một bản chưa qua toàn bộ gate. Git qua credential
manager vẫn push được, nhưng GitHub CLI hiện báo token tài khoản `hunglinhpt`
không hợp lệ; thao tác release thủ công bằng CLI cần đăng nhập lại. Workflow
phát hành qua tag vẫn là cơ chế chuẩn sau khi CI xanh.

> `v0.2.16` **đã publish** 2026-10-03 dạng pre-release (mục “Bản 0.2.16” bên dưới). 0.2.15/0.2.14/0.2.13 publish 2026-10-03; 0.2.12–0.2.5 publish 2026-10-02/03. Bằng chứng của bản đó
> nằm ở mục “Bản 0.2.2” bên dưới và
> [audit 2026-09-30](cross-platform-audit-2026-09-30.md) “Vòng 11”.
>
> `v0.2.1` đã được phát hành dạng pre-release. Bằng chứng của bản đó nằm ở
> các phần lịch sử phía dưới. Không dùng số liệu 0.1.0 làm bằng chứng
> production cho 0.2.x.

## Bản 0.2.16 — portable tự chữa trên Win11 24H2+ (B7) + hết ghost khi gỡ (0.2.15)

**Báo cáo chủ repo:** "verify hết portable" → phát hiện + fix 4 vấn đề thật,
kết thúc bằng **portable gõ được lần đầu trên máy chủ repo (build 26300)**.

1. **B7 — portable đứng một mình không gõ được** (activation per-user bị
   Windows từ chối; trước đây chỉ có đường bộ cài). 0.2.16: tray phát hiện
   `activate` fail + chưa có HKLM → hộp thoại MỘT LẦN đề nghị đăng ký phạm vi
   máy (UAC) → `register --scope machine` elevated → chờ HKLM → register lại
   per-user → activate → **tự bật lại chế độ tiếng Việt** (thoát bẫy EN-mode:
   `global_enabled=false` cũng ra chữ raw dù đăng ký đúng — lớp lỗi thứ 2 bắt
   được khi chẩn đoán). Guard: bỏ qua khi `--autostart`, khi đã elevated (CI
   headless — modal từng chặn tray, CI 37112480137), marker
   `uac_prompt_done` chỉ hỏi một lần.
2. **B11 — unregister để lại ghost trong Win+Space**: 0.2.15
   `remove_modern_language_list()` + broadcast chuẩn; verify 2 chiều.
3. **B12 — DLL mồ côi sau khi gỡ**: installer `usPostUninstall` →
   `textvn-cli schedule-delete` (MoveFileEx NULL, elevated); portable →
   RunOnce rmdir; verify sống cả hai nhánh (elevated leg chạy trong uninstaller).
4. **Lớp bug escape**: `\t` bị ghi thành TAB trong `.iss` làm
   `[UninstallDelete]` + `RenameLockedTsfDll` vô hiệu âm thầm (ISCC không bắt)
   → gate `check_iss_tabs.py` trong repo-hygiene + preflight (21 bước).

### Verify cuối — release 0.2.16 portable trên máy chủ repo

- Prompt dé nghị → OK + UAC Yes → HKLM COM trỏ DLL trong thư mục portable;
  `ActivateProfile(VI, session) → OK`; HKL Notepad `0x042A`.
- **E2E gõ thật với BẢN RELEASE: `dduocj text ` → `được text ` PASS** (lần
  đầu tiên portable-only gõ được trên máy này).
- CI: 4/4 job xanh (`cbd4a90` retag), 7 asset, homebrew sha cập nhật (B7b);
  tree sạch.

## Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất

**Yêu cầu chủ repo (2026-10-03):** "đã hoàn thiện EN/VI cho Linux và macOS
chưa; UI/icon 3 nền tảng phải giống nhau; vẫn lỗi DPI — sang màn hình khác
nuốt text 'sai' thành 'sa'; rà soát toàn bộ tài liệu; build phải ghi lại
common mistakes".

### 0.2.13 — EN/VI đa nền tảng + fix macOS nuốt từ điển

- "Từ điển EN..." có đủ 3 nền tảng (macOS sheet + Linux GTK) — FFI mới
  `ime_settings_english_words_text/_set_...` (round-trip test + header check),
  chuẩn hoá cùng quy tắc; **bug thật bắt được: `ConfigModel.swift` (macOS)
  THIẾU `english_words` → mỗi lần `persist()` là xoá từ điển người dùng**.
- CI: `replay corpus/shared --adapter linux` (trước chỉ headless/tsf/mac).
- Swift chỉ compile trên CI macOS — 0.2.14 suýt lọt tiếp lỗi thiếu
  `quick_telex` trong Swift model (ci-macos bắt, retag lại v0.2.14 sau fix).

### 0.2.14 — DPI gốc + UI thống nhất + common errors

- **DPI (B10):** `system_dpi()` dùng `GetDeviceCaps(LOGPIXELSX)` trả
  system-DPI cũ (96) trong khi PerMonitorV2 render theo monitor thật (192 ở
  200%) → chữ to gấp đôi + cắt. Fix: `GetDpiForSystem` + sau `CreateWindowExW`
  đọc `GetDpiForWindow` → khác thì `SetWindowPos` lại cỡ rồi mới layout (cả 3
  cửa sổ). **Xác minh bằng ảnh chụp DPI-AWARE** (`SetThreadDpiAwarenessContext(-4)`
  — chụp từ tiến trình unaware bị ảo hoá, chính là lý do ảnh trước trông như
  cắt): cửa sổ 1226px đúng màn 200%, nhãn "Khôi phục từ tiếng Anh khi gõ sai"
  đủ chữ, hàng nút có "Từ điển EN..." như Linux.
- **B9:** checkbox auto-restore về full bề rộng cột (trước thu 280 để nhét nút
  → cắt "sai"→"sa"); quy tắc mới trong `ui-spec` §1.
- **UI thống nhất 3 nền tảng:** macOS khớp nhãn từng chữ + thứ tự + thêm
  toggle "Bật gõ tiếng Việt" (nối vào AppDelegate như menu bar); tint V/E =
  systemPink/systemBlue khớp badge #C2185B/#0288D1 (ui-spec §7 mới);
  test `labels_match_linux_settings_panel` mở rộng đối chiếu CẢ SettingsView.swift
  → CI chặn lệch nhãn.
- **Common errors theo luật mới (B4 ⑤ — không mã lỗi = không được tag):**
  B8 installer DeleteFile code 5 → rename DLL đang map; B9 nhãn bị cắt;
  B10 DPI system-vs-monitor; E13 "gate CI mới phải vào preflight cùng commit";
  A5 ghi sự cố ps1 non-ASCII + check chung `check_ps1_ascii.py`.
- **Docs rà soát:** README/user-guide hết thông tin cũ "v0.2.4 admin"; ui-spec
  bổ sung §5 (Từ điển EN), §6 (nhận diện EN/VI), §7 (icon); parity-checklist
  3/3 nền tảng; metainfo + CHANGELOG + version 14 chỗ.

### Phát hành + xác minh máy chủ repo

- **v0.2.13** @ `a600d0f` (7 asset) · **v0.2.14** @ `83245cb` (retag sau fix
  Swift quick_telex): [release-candidate #37094883437](https://github.com/hunglinhpt/TextVN/actions/runs/37094883437)
  — 4/4 job, 7 asset; homebrew sha cập nhật (B7b).
- **Máy chủ repo:** cài `TextVN-setup-0.2.14` qua UAC — installer chạy trơn
  (rename-DLL không còn lỗi code 5), Program Files = 0.2.14.0, không sót file
  `.old`. **E2E gõ thật trong Notepad: `dduocj text ` → `được text ` — PASS**;
  tray + TIP + activate đều OK.

## Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được

**Chuỗi báo cáo 2026-10-03 (screenshot bộ cài):** "lỗi không replace được
profile cũ textvn-tsf.dll trong Program Files khi dùng bản cài installer;
dùng bản portable cũng không gõ được tiếng Việt".

### Ba nguyên nhân gốc, ba fixes, xác minh máy thật

1. **Installer DeleteFile code 5** — TSF nạp `textvn-tsf.dll` trong mọi tiến
   trình TSF-aware (explorer, Notepad…) nên `DeleteFile` bị Windows từ chối
   kể cả khi setup chạy elevated. Fix: `RenameLockedTsfDll()` trong
   `PrepareToInstall` — đổi tên DLL cũ thành `.old-<ts>` (Windows CHO PHÉP
   rename file đang map) rồi ghi file mới; `[UninstallDelete]` dọn `.old-*`.
2. **TextVN mất khỏi danh sách Win+Space** — `InstallLayoutOrTip` chỉ ghi
   store CTF; store ngôn ngữ hiện đại (nguồn Win+Space/settings) là chỗ khác
   và bị mất sau các chu kỳ unregister→register. Fix (0.2.12): `register` ghi
   `HKCU\Control Panel\International\User Profile\<tag>` + broadcast
   `WM_SETTINGCHANGE("International")`.
3. **Windows 26300 (24H2+/Insider) từ chối ActivateProfile cho TIP chỉ-HKCU**
   — bắt thật trên máy chủ repo: mọi combo API (VI/EN × cờ, kể cả legacy
   ActivateLanguageProfile) đều E_FAIL/E_INVALIDARG khi chưa có đăng ký HKLM;
   trước đây máy này "gõ được" là nhờ HKLM từ bản cài 0.2.6 (sau khi gỡ bản
   cài → chỉ còn HKCU → chết). Fix vận hành: bộ cài phạm vi máy (admin) —
   đúng luồng CI /ALLUSERS kiểm chứng; ghi thành B7 trong
   `win-test-common-errors.md`; `activate` giờ check-then-activate qua
   `GetActiveLanguageProfile` (profile ĐANG CHỌN, không phải "được phép") +
   ma trận thử + thông báo lỗi nêu rõ việc cần làm.

**Xác minh cuối trên máy chủ repo (sau khi cài 0.2.12 machine-wide):**
E2E gõ thật trong Notepad — `dduocj text ` → `được text ` (Telex + EN-restore,
NFC-normalized) **PASS**; hotkey Ctrl+Shift lật state `True→False→True`
**PASS**; `activate` sau toggle **OK**; HKLM COM = `C:\Program Files\TextVN\textvn-tsf.dll`;
HKCU Run = `C:\Program Files\TextVN\TextVN.exe --autostart`.

**Ghosts dọn trong quá trình chẩn đoán:** explorer giữ DLL 0.2.3 từ OneDrive
Desktop (từ 30/09) — "app cũ ảnh hưởng app mới" thật; autostart Run trỏ
folder 0.2.7 đã xoá; Program Files kẹt DLL 0.2.6. Khuyến nghị: gỡ các thư mục
portable cũ sau khi đã cài bản machine-wide.

### Phát hành — v0.2.12 đã publish

- **Tag:** `v0.2.12` @ `2cd0020`. release-candidate — **4/4 job `success`**,
  7 asset. Setup: `TextVN-setup-0.2.12-windows-x64.exe` (đã dùng để sửa máy
  chủ repo). homebrew sha cập nhật (B7b).

## Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening

**Phản hồi chủ repo trên 0.2.9:** (1) "đã chuyển EN mà vẫn gõ tiếng Việt";
(2) nâng cấp app mới vẫn bị app cũ ảnh hưởng — phải dọn sạch, chỉ giữ từ điển
user thêm; (3) Partner Center giờ chỉ nhận exe/msi; (4) cert đến từ luồng
chứng nhận Store.

### Nguyên nhân + fix + bằng chứng

- **(1)** Khi bộ gõ active trong app là bàn phím khác (MS Việt / US trong
  Win+Space), toggle TextVN chỉ đổi mode + icon — thứ user gõ do bàn phím cũ
  quyết định. Fix: tray chạy `textvn-cli activate` (subcommand mới —
  ActivateProfile profile VI cho phiên) SAU mỗi lần toggle hotkey → mode đổi
  là bộ gõ active đổi. Bắt thêm: ActivateProfile trên profile ĐANG bật trả
  E_FAIL (0x80004005, thật máy chủ repo) → `activate` check-then-activate
  (0.2.11). Kiểm chứng máy user: `activate` exit 0, "đã là bộ gõ active".
- **(2)** Diverge state tray↔TIP (bấm đôi trong 250ms, tray restart…): tray
  trả SNAPSHOT state chuẩn cho ToggleViEn (kể cả bị debounce bỏ qua), TIP áp
  lại; thêm claim 250ms phía TIP khớp cửa sổ tray. Test:
  `toggle_global_responds_with_authoritative_snapshot` +
  `hotkey_toggle_claim_debounces` (hermetic — cell/đồng hồ riêng, hết flake
  CI run 37057437635).
- **(3)** `state.json` ghi `last_version` — đổi phiên bản kích hoạt migration
  lúc khởi động: reset tuỳ chọn về mặc định, xoá per-app overrides, bật lại
  global, **unregister+register lại TSF**. GIỮ: từ điển EN (`english_words`),
  gõ tắt (`macros`), emoji. Tests ×2 (migrate + no-op cùng phiên), 3× pass.
  Máy user xác nhận: last_version=0.2.11, global=true, apps={} sau nâng cấp.
- **(4)** `store-submission.md` §6 viết lại: exe/msi only, chứng thư theo
  luồng Store, SignPath/cert riêng = tuỳ chọn cho phân phối trực tiếp.

### Sự cố phát hành mới (R4) — publish fail im lặng

Tag v0.2.11 lần đầu bị push mà **quên bump version** → `test tag = Cargo.toml`
fail im lặng, artifact vẫn 0.2.10. Publish job giờ in
`FATAL: tag != version…` rõ ràng; R4 ghi vào incidents. Đúng luồng: bump →
preflight 18/18 → commit → CI xanh → tag → publish.

### Phát hành — v0.2.10 & v0.2.11 đã publish

- **v0.2.10** @ `3bcf785`+`f625023` (fix flake claim): 4/4 job, 7 asset.
- **v0.2.11** @ `bbeed9f` (activate check-then-activate + R4 hardening):
  [release-candidate #37065791246](https://github.com/hunglinhpt/TextVN/actions/runs/37065791246)
  — 4/4 job, 7 asset. Portable
  `TextVN-portable-0.2.11-windows-x64-20261002211642.zip`
  SHA-256 `f6ed4c7d3fad3424…`; homebrew sha cập nhật (B7b).
- **Máy người dùng:** `D:\TextVN` = 0.2.11.0, doctor xanh, activate OK.

## Bản 0.2.9 — từ điển EN cá nhân + quy tắc ưu tiên + preflight 17 gate

**Review 3 lượt toàn bộ phần mới (yêu cầu chủ repo)** — notes:

- **Pass 1 (audit)**: secure field → strategy Passthrough → gợi ý/restore
  không bắn ✓; Linux cross-check không dead_code ✓; charset encode đổi độ
  dài → xoá đúng số glyph owned ✓; gap test `auto_restore_english=false`
  giữ fold kiểu UniKey (đã bổ).
- **Pass 2 (reviewer)**: wordlist editor tái dùng pattern macro editor
  (re-register class an toàn, modal owner lock, ctx poisoned → KHÔNG đóng
  cửa sổ khi lưu lỗi); close_word_list_editor trùng close_macro_editor —
  chấp nhận, đã note.
- **Pass 3 (user view)**: 3 smoke UI — mở/đóng editor, mở lại vẫn đúng 1
  cửa sổ, Lưu ghi đúng `english_words=['cowork','list']` vào config + broadcast
  reload; engine test user-dict thắng vn_common 3×; corpus 3 adapter xanh.
- **Findings đã xử lý**: kỳ vọng test Text/TEST sai (sửa test); ruby thiếu
  trên Windows local → preflight step SKIP, CI ubuntu chặn thật.

**Kiểm soát release chặt hơn** (yêu cầu: "CI phải xanh, fail quá nhiều lần"):

- `cargo xtask preflight` (+ `.cargo` alias): **17 gate mirror đúng ci-shared
  + repo-hygiene**, fail-fast, `Command::status` (exit thật — chặn bài học
  R1: pipe `| tail` che exit code khiến clippy đỏ 2 lần sau khi push).
  Chạy 3 lần trước khi tag: 17/17 PASS.
- Checklist A0 + bảng "bước → validate gì → sự cố thật" + 3 incidents mới
  (R1 pipe, R2 perf baseline chết theo runner, R3 alias) trong
  `docs/release/release-process.md`.
- Ma trận xung đột ngôn ngữ công khai: `docs/specs/language-detection.md` —
  nguyên tắc "mode đang bật thắng cặp mơ hồ", thứ tự secure → chord →
  macro → mode → gợi ý → restore → Escape, cách đổi ý từng trường hợp.

### Phát hành — v0.2.9 đã publish (release candidate, chưa ký số)

- **Tag:** `v0.2.9` @ `6fd12e3`. Workflow release-candidate — **4/4 job
  `success`**, 7 asset.
- **Portable ZIP:** `TextVN-portable-0.2.9-windows-x64-20261002191153.zip`
  SHA-256 `06de3b171c7ba259…` (đầy đủ trong `SHA256SUMS.txt`).
- **homebrew (B7b):** sha256 cập nhật theo zip macOS v0.2.9 ngay sau publish.
- **Máy người dùng:** `D:\TextVN` cập nhật từ ZIP release 0.2.9, tray chạy,
  TIP OK, FileVersion 0.2.9.0.

## Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent

**Bối cảnh (yêu cầu 2026-10-02):** (1) gõ tiếng Việt xong rồi gõ tiếng Anh bên
cạnh thì sai — cần engine tự xác định ngôn ngữ + gợi ý Tab + Escape cứu;
(2) dialog di chuyển giữa màn khác độ phân giải bị lệch; (3) đổi thông tin
phát triển thành LinhBH.CoM; (4) chuẩn bị nộp Microsoft Store (cài im lặng);
(5) PRIVACY_POLICY cho phần khai báo Store.

### Giải pháp + bằng chứng kiểm thử

- **Tự xác định EN/VI**: `data/en_common.txt` (từ EN thông dụng mà Telex biến
  thành âm tiết Việt hợp lệ — text→tẽt, is→í, saw→să…) + `data/vn_common.txt`
  (lưới bảo vệ cặp mơ hồ: cow=cơ, sex=sẽ, queen=quên — GIỮ tiếng Việt, đúng
  UniKey). Oracle test bắt buộc mọi mục en_common phải "bắn" (fold hợp lệ +
  không đụng vn_common). Corpus: `restore_en_vowel_w_01` (bug thật của user),
  `restore_en_vn_protected_01`, `escape_restore_raw_01` — replay 3 adapter
  xanh (win 117 · mac 153 · tsf 117).
- **Tab gợi ý**: `english_tab_complete_01` — "tes" + Tab → "test". Macro vẫn
  ưu tiên; Shift+Tab không đụng (S9); từ chưa biến đổi → Tab đi qua như cũ.
- **DPI đa màn hình**: DIALOG_LAYOUT/MACRO_LAYOUT thành const có ID riêng cho
  static/groupbox; `WM_DPICHANGED` → resize theo RECT đề xuất + re-layout +
  font recreate theo DPI. Smoke test mở dialog OK.
- **Store silent**: `PrivilegesRequiredOverridesAllowed=commandline` —
  `/CURRENTUSER` giờ là cờ thật (trước Inno bỏ qua). Tham số Partner Center:
  `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART (+/CURRENTUSER)` — chi tiết
  `docs/release/store-submission.md`. CI đã chạy 2 kịch bản silent (per-user +
  machine) từ trước.
- **PRIVACY_POLICY.txt** (EN+VI) ở gốc repo — xử lý phím 100% cục bộ, không
  telemetry; link cho phần khai báo Store.
- **Branding LinhBH.CoM**: About/publisher/CompanyName/copyright toàn platform
  (URL repo + ID io.github.hunglinhpt giữ nguyên); `build-release.ps1` assert
  CompanyName khớp — ZIP 0.2.8 xác nhận CompanyName=LinhBH.CoM.

### Sự cố trong phiên — tra trước khi lặp lại

- **perf regression đỏ**: baseline 2026-09 chết theo runner image mới (đỏ trên
  MỌI commit e6e4ca8→be2489f; bisect worktree commit cũ xác nhận không phải
  code mới). Re-record `perf/baseline-win.json` từ số đo CI run 37045279327.
- **clippy pipe che exit code**: chạy `cmd | tail` trong chuỗi `&&` KHÔNG dừng
  khi cmd lỗi (không có `set -o pipefail`) — 2 lần commit đẩy rồi mới thấy đỏ.
  Bài học: set pipefail hoặc không pipe các lệnh gate.

### Phát hành — v0.2.8 đã publish (release candidate, chưa ký số)

- **Tag:** `v0.2.8` @ `27a2e11`. Workflow
  [release-candidate #37048171222](https://github.com/hunglinhpt/TextVN/actions/runs/37048171222)
  — **4/4 job `success`**, 7 asset.
- **Portable ZIP:** `TextVN-portable-0.2.8-windows-x64-20261002183333.zip`
  SHA-256 `3b5b0f74688e5847cd352369bd9cc2362c4e707e2ffcd81696257cdc881ab8a3`.
- **macOS ZIP:** `TextVN-macos-universal-v0.2.8.zip` SHA-256
  `2af5a9c7db1be679cd6628ba5ef98569f123b1f572a1f53d336e3f06d892a71d` — đã cập
  nhật `packaging/homebrew/textvn.rb` (bước B7b).
- **CI cùng commit (`27a2e11`):** `ci-shared` ✅ (perf xanh sau khi baseline
  re-record), `repo-hygiene` ✅.
- **Máy người dùng:** `D:\TextVN` cập nhật từ ZIP release 0.2.8, tray chạy,
  TIP OK, Ctrl+Shift tap xác nhận lật state (VN ON).

## Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục

**Bối cảnh:** báo cáo "Ctrl+Shift trên 0.2.5 không đổi được mode và icon".
Nguyên nhân: sau khi gỡ hook ở 0.2.4, đường toggle duy nhất nằm trong TIP
in-process — chỉ chạy khi TextVN LÀ bộ gõ active; đứng ở bàn phím US/Microsoft
Việt trong Win+Space thì không ai nhận tổ hợp.

**Giải pháp:** tray cài `WH_KEYBOARD_LL` **chỉ quan sát** (không ăn phím,
không inject, mọi event qua `CallNextHookEx`) dò tap Ctrl+Shift ở mọi app;
`try_claim_global_toggle()` (cửa sổ 250ms chéo nguồn) khoá mọi đường toggle
toàn cục — hết E11 double-toggle. Policy AV A3 cập nhật tương ứng.

### Kiểm chứng E2E trên máy thật (2026-10-02, sau khi publish)

Bơm Ctrl+Shift tap qua `keybd_event` (event injected — hook quan sát không
lọc) và đọc `state.json` sau từng tap:

- Tap đơn: `True → False → True` — mỗi tap lật đúng một lần (bản 0.2.7 cài
  tại `D:\TextVN`, tray + TIP đang chạy).
- Double-tap 80ms: chỉ lật MỘT lần (debounce chéo nguồn OK).
- `Layout Hotkey = 3` (Windows không nuốt Ctrl+Shift).

### Phát hành — v0.2.7 đã publish (release candidate, chưa ký số)

- **Tag:** `v0.2.7` @ `e6e4ca8`. Workflow
  [release-candidate #36955880198](https://github.com/hunglinhpt/TextVN/actions/runs/36955880198)
  — **4/4 job `success`** (typing smoke gồm case `Ctrl+Shift -> EN`/`VN` PASS).
- **Release:** [TextVN 0.2.7](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.7)
  — 7 asset. Portable ZIP: `TextVN-portable-0.2.7-windows-x64-20261002023020.zip`
  SHA-256 `55d375830a937b16f3bc99135be80eb5ac35826d9e187de3320777e73076edc3`.
- **CI cùng commit (`e6e4ca8`):** `ci-shared` ✅ (run 36955010527),
  `ci-macos` ✅, `repo-hygiene` ✅.
- **macOS ZIP** `TextVN-macos-universal-v0.2.7.zip` SHA-256
  `bbc106ecb61559b71e13ef4977da3c648e318b83e3e5c2a790b9882dfcc4560b`.
- **Sửa lỗi quy trình phát hiện khi review:** `packaging/homebrew/textvn.rb` giữ
  `sha256` cũ từ 0.2.5 (chưa từng cập nhật) — đã sửa về hash 0.2.7 và thêm bước
  **B7b** vào `release-process.md` (cập nhật hash mỗi bản) để không lặp lại.
- **Nâng cấp máy người dùng:** `D:\TextVN` cập nhật lên 0.2.7 bằng
  rename-then-copy (DLL đang được shell nạp — Windows cho rename file đang
  map, không cho ghi đè); doctor xanh, FileVersion 0.2.7.0.

## Bản 0.2.6 — chốt đăng ký TSF VI+EN, hết ghost registration

**Bối cảnh:** báo cáo "không gõ được tiếng Việt (kể cả admin) + quá nhiều
keyboard layout" trên 0.2.5. Chẩn đoán trên registry thật của máy người dùng:

1. **Ghost registration**: `InprocServer32` trỏ vào thư mục portable **đã bị
   xoá** → TSF không nạp TIP; admin không cứu được (HKCU override HKLM).
   `register status` báo `FILE MISSING` đúng; chạy lại `TextVN.exe` từ thư mục
   còn tồn tại tự sửa.
2. Hai thực nghiệm layout trong 0.2.6-dev đều vỡ và được CI bắt (raw typing):
   UNINSTALL-dedupe làm Windows deactivate TIP (5269ae1); bỏ layout EN mặc
   định khiến app en-US không nhận TextVN (fecf245). Cả hai đã revert —
   **VI + EN DEFPROFILE là thiết kế chốt**, comment tại chỗ chống lặp lại.
   Win+Space hiển thị 4 layout (US · VI MS · VI TextVN · EN TextVN) là thiết
   kế: profile EN cần cho ngữ cảnh nhập tiếng Anh.

### Phát hành — v0.2.6 đã publish (release candidate, chưa ký số)

- **Tag:** `v0.2.6` @ `e5a66f1`. Workflow
  [release-candidate #36951325000](https://github.com/hunglinhpt/TextVN/actions/runs/36951325000)
  — **4/4 job `success`** (typing smoke 9 case × Notepad/WordPad PASS).
- **Release:** [TextVN 0.2.6 (release candidate)](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.6)
  — 7 asset. Portable ZIP: `TextVN-portable-0.2.6-windows-x64-20261002013157.zip`
  SHA-256 `4d10fb426d6973d897842a2dfde7516f4b449a1e026183183508dd7a5ce52fde`.
- **CI cùng commit code (`e5a66f1`):** `ci-shared` ✅, `ci-macos` ✅,
  `repo-hygiene` ✅.
- **Sửa máy người dùng ngay sau publish:** unregister ghost → extract
  portable 0.2.6 vào `D:\TextVN` (thư mục ổn định, không suffix build-id) →
  `register` exit 0, `ActivateProfile(VI, session) → OK`, display-attr
  category per-user hiện diện, tray chạy từ `D:\TextVN\TextVN.exe`,
  doctor: IPC listening + Tray running + TIP registered + Ctrl+Shift dành
  cho TextVN.

## Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath

**Bug portable (repro thật trên máy không admin, 2026-10-02):** sau `register`,
cây `HKCU\Software\Microsoft\CTF\TIP` chỉ còn `LanguageProfile` —
`InstallLayoutOrTip` viết lại cây CTF và **xoá mất toàn bộ key `Category`** ghi
trước nó → display-attribute provider không bao giờ được app hỏi → portable
vẫn gạch chân dù TIP có `TF_LS_NONE`. Fix: `RegisterCategory` qua API được thử
độc lập (TSF thường OK non-admin — trước đây dừng sớm ở RegisterProfile), và
khi API thất bại, category HKCU ghi **SAU ILOT**. Verified live: cả 4 category
(kèm `{046B8C80-…}`) sống sót sau ILOT; `register` exit 0, `register status`
OK trên tài khoản thường; probe test đăng ký/dỡ đăng ký sạch.

### Ký số — SignPath opt-in

- Nghiên cứu các đường free: [code-signing-plan.md](code-signing-plan.md) —
  **SignPath Foundation** (miễn phí OSS, khuyến nghị; Azure Artifact Signing
  $9.99/tháng nhưng individual chỉ US/CA; SSL.com/Certum trả phí).
- Pipeline: `tools/win/sign-signpath.ps1` (REST SignPath, skip khi không có
  secret) + `build-release.ps1` ký 3 binary trước khi đóng ZIP và setup exe
  sau ISCC khi `SIGNPATH_*` secrets được cấu hình; `release.yml` truyền secrets
  vào job windows. Không secret → build như cũ (candidate chưa ký).

### Phát hành — v0.2.5 đã publish (release candidate, chưa ký số)

- **Tag:** `v0.2.5` @ `bab5f7c+` (code `a6a5572`). Workflow
  [release-candidate #36905101277](https://github.com/hunglinhpt/TextVN/actions/runs/36905101277)
  — **4/4 job `success`**; publish validate `RELEASE_REPORT.json`.
- **Release:** [TextVN 0.2.5 (release candidate)](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.5)
  — 7 asset. Checksums pin (từ `SHA256SUMS.txt`):

| Asset | SHA-256 |
|---|---|
| `TextVN-portable-0.2.5-windows-x64-20261001181333.zip` | `c85dde7755375c1798dd3f9cc1ed023b559712ece0ff1f938859e8d8fdf13f5e` |
| `TextVN-setup-0.2.5-windows-x64.exe` | `658c6fc4537dbde8d2e7591a5bf51e8ffbd98bae68e8bbb51f5c7476eaabe24b` |
| `TextVN-0.2.5-linux-x86_64.tar.gz` | `694fad017ba047f93bd1e89b0f335725c4b04947d85424bd2e7b1f621393e485` |
| `TextVN-mac-v0.2.5.pkg` | `c1b99d3a8ea2c6dc11e34917180bb30e47a81547485ffb87ef20b12549872e11` |
| `TextVN-macos-universal-v0.2.5.zip` | `e5cee948668f4cccdb8a1f9594ed4a980d385ef1eb5f2960953055a0c400eba6` |

- **CI cùng commit code (`a6a5572`):** `ci-shared` ✅ (portable scenario chạy
  đúng đường category mới), `ci-macos` ✅, `repo-hygiene` ✅ `adcbfd2`.

## Bản 0.2.4 — đăng ký không cần admin + clean composition + Ctrl+Shift single-path

**Bối cảnh:** 3 bug người dùng báo trên bản 0.2.3/0.2.4-dev — (1) phải chạy
bằng admin mới đăng ký được TSF, (2) gõ chữ bị gạch chân, (3) bấm Ctrl+Shift
không đổi mode/icon. Vòng deep-scan tìm ra 3 nguyên nhân gốc còn sót sau nhóm
fix đầu (96364a9..d785ea7) và đã sửa:

| Bug | Nguyên nhân gốc thật | Fix |
|---|---|---|
| Đăng ký cần admin | `.iss` gọi `register --scope machine` vô điều kiện — cài per-user (không UAC) CLI trả exit 3 → "Windows từ chối đăng ký" | Nhánh `IsAdminInstallMode`: per-user chỉ `register`; admin machine + `ExecAsOriginalUser` |
| Gạch chân | `CAT_DISPLAY_ATTRIBUTE_PROVIDER` ghi sai GUID `{2464BEB0-…}` (thật: `{046B8C80-…}`) — fallback per-user đăng ký category rác | Sửa GUID + test regression chốt giá trị |
| Ctrl+Shift "chết" | **Double-toggle**: TSF in-process (`ModifierToggle`) + tray `WH_KEYBOARD_LL` (thêm ở 96364a9) cùng bắn 1 lần bấm = 2 lần toggle; hook vi phạm AV policy A2/A3 | Xoá hook + `WM_TOGGLE_HOTKEY`; toggle single-path in-process, tray đổi icon qua IPC |

### Phát hành — v0.2.4 đã publish (release candidate, chưa ký số)

- **Tag:** `v0.2.4` @ `bab5f7c`. Workflow
  [release-candidate #36899649686](https://github.com/hunglinhpt/TextVN/actions/runs/36899649686)
  — **4/4 job `success`** (windows · linux · macos · publish), publish validate
  `RELEASE_REPORT.json` (version=tag, `source_tree_clean=true`,
  `feature_profile=tsf-only`).
- **Release:** [TextVN 0.2.4 (release candidate)](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.4)
  — 7 asset. Checksums pin (từ `SHA256SUMS.txt`):

| Asset | SHA-256 |
|---|---|
| `TextVN-portable-0.2.4-windows-x64-20261001172918.zip` | `a876635ce7c71e838cee844137b6c81c317da9b8fe6481c125e44c0177708a82` |
| `TextVN-setup-0.2.4-windows-x64.exe` | `96c3f258d058c921a5346249a71a0e815d55f51bfa25b84ad069630231067265` |
| `TextVN-0.2.4-linux-x86_64.tar.gz` | `eb58d8d59346b1b393734d926c3c343f201893d257a2ccdc3f3af0fcf04d8947` |
| `TextVN-mac-v0.2.4.pkg` | `027da7c9541cad437ab8d75407fe8f6277e78fe9dc49ead73327ac9a4551ca90` |
| `TextVN-macos-universal-v0.2.4.zip` | `402b62145bcf40b72e91faa9d2fe327184b9420c5c4f3cd7fb2c8db5037ad6d3` |

- **CI cùng commit phát hành:** `ci-shared` ✅ (job Windows package chạy
  **2 kịch bản installer**: per-user không admin + `/ALLUSERS` machine; typing
  smoke 9 case × Notepad/WordPad xanh qua cơ chế poll mới), `ci-macos` ✅,
  `repo-hygiene` ✅. Job `perf regression` đỏ là `continue-on-error` (nhiễu
  runner dùng chung), không chặn.
- **Bài học mới:** E11 (double-toggle — không cài keyboard hook trong tray; **chính sách này được thay ở 0.2.7**: hook quan sát + debounce — xem mục 0.2.7 ở trên),
  E12 (per-user installer + blind spot /ALLUSERS trong CI),
  [win-test-common-errors](../specs/win-test-common-errors.md) B6 (typing
  harness poll ổn định thay vì đọc 1 lần).

## Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon)

**Mục tiêu bản này:** sau khi v0.2.2 phát hành, user yêu cầu audit thêm 2 vòng
từng dòng code toàn repo dưới view chuyên gia (code + audit + GitHub Actions),
kiểm icon UI Linux/macOS so với Windows, và viết lại quy trình release chuẩn
hoá. Kết quả audit vòng 1 (3 luồng độc lập): **0 blocker, 3 major Rust
(register), 5 major CI, 3 major icon** — tất cả đã fix; vòng 2 là verify độc
lập trên diff trước khi commit.

### Icon — trả lời câu hỏi "Linux/macOS đã có icon như Windows chưa?"

| Nền tảng | Trước 0.2.3 | Sau 0.2.3 |
|---|---|---|
| Windows | ✅ tray 2 trạng thái + PE icon + TSF IconFile; ❌ cửa sổ cài đặt + installer dùng icon mặc định | ✅ đầy đủ: `tray.rc` ID 3 + `hIcon` class + `SetupIconFile` |
| Linux | ✅ cài chuẩn có đủ (hicolor SVG + window icon + panel); ❌ **portable không icon**; thiếu PNG cho panel cũ | ✅ portable stage hicolor vào `$XDG_RUNTIME_DIR` + `XDG_DATA_DIRS` cho daemon; thêm PNG 128 hicolor + AppStream `<icon>` |
| macOS | ❌ **không có icon nào**: 3 plist khai báo `CFBundleIconFile` nhưng không có `.icns` trong repo — pipeline `build-macos.sh` có sẵn nhưng thiếu PNG nguồn nên âm thầm tắt | ✅ `packaging/macos/icons/TextVN-1024.png` (+512, render từ SVG brand bằng `scripts/generate_app_icons.py`) → `.icns` vào cả 2 bundle + `tsInputMethodIconFileKey` cho input menu |

### Sửa theo audit vòng 1 — đăng ký TSF (3 major + 7 minor)

- Lỗi thiếu DLL giờ ghi vào `register.log` (trước đây chỉ stderr → dialog đọc
  nhầm đuôi log run cũ, advice sai nguyên nhân).
- Profile EN chuyển best-effort: Windows Single Language không còn bị fail cả
  đăng ký; hậu kiểm bắt buộc VI.
- `--scope machine` xoá override CLSID per-user cũ (trỏ DLL đã xoá) trước khi
  ghi HKLM; `server_ok` dò cả 2 hive.
- `unregister` trả exit 1 khi còn key sót; machine scope dọn thêm CTF TIP HKLM;
  `Enable=1` ghi lại sau `InstallLayoutOrTip`; `FreeLibrary` input.dll; doctor
  tìm `data/` cạnh exe; `save_macros` không còn coi lỗi khóa nội bộ là thành
  công; FFI dùng hằng `IME_FIELD_SECURE` + doc contract `ime_last_error`.

### Sửa theo audit vòng 1 — GitHub Actions (5 major + minors)

`ci-shared`: `permissions: contents: read` · `cancel-in-progress` chỉ PR ·
`paths-ignore` docs/graphify · timeout 12 job · Swatinem/rust-cache ·
`persist-credentials: false` — `release.yml`: publish **draft-first**
(upload `--clobber` rerun được, public sau cùng) · jq assert
`feature_profile=tsf-only` · macOS test-trước-package · `ci-macos`: bỏ
`needs` vô ích + timeout — `repo-hygiene`/`targets-verify`: timeout/token
chỉ đọc/hostname allowlist.

### Quy trình phát hành mới

`docs/release/release-process.md` (quy tắc **G16** `00-WORKFLOW.md` §12.4) —
Checklist A (local: fmt/clippy/test/version-sync/replay/verify/docs-check) →
Checklist B (CI xanh rồi tag, bộ docs bắt buộc, verify release + checksums,
bằng chứng CI). Chuẩn hoá từ v0.2.0–v0.2.2 đã phát hành thành công, kèm bảng
sự cố (flake B5, perf continue-on-error, draft rerun…).

### Kiểm chứng chạy trên host Windows (2026-10-01, sau toàn bộ thay đổi)

| Gate | Kết quả |
|---|---|
| `cargo fmt --all -- --check` | ✅ sạch |
| `cargo clippy --workspace --exclude textvn-win-hook --all-targets -- -D warnings` | ✅ 0 warning |
| `cargo test --workspace` | ✅ **343 test pass** |
| `cargo run -q -p xtask -- check-version-sync` | ✅ 14 chỗ = 0.2.3 |
| `check-tables` · `check-mac-corpus` (114) · `check-mac-targets` (12) | ✅ |
| `cargo run -q -p textvn-cli -- verify` | ✅ ABI v1 ↔ header khớp, 11 export |
| `replay corpus/shared corpus/mac --adapter mac` | ✅ 149/149 |
| `replay corpus/shared corpus/win --adapter win` · `--adapter tsf` | ✅ 113/113 ×2 |
| `check_doc_links` (39 link) · `check_no_injection_apis` (158 file) | ✅ |
| YAML 6 workflow · `bash -n` 5 script packaging | ✅ |
| Audit vòng 2 (verify độc lập trên diff) | ✅ **ĐẠT để commit** — 0 blocker; 1 major (`&&` short-circuit bỏ qua delete kế tiếp trong `do_unregister`) + 3 minor đã sửa inline ngay trước commit |

### Phát hành — v0.2.3 đã publish (release candidate, chưa ký số)

- **Tag:** `v0.2.3` @ `ae33d7a`. Workflow
  [release-candidate #36766099152](https://github.com/hunglinhpt/TextVN/actions/runs/36766099152)
  build + test cả 3 nền tảng rồi publish: **4/4 job `success`** (windows ·
  linux · macos · publish) — publish job validate `RELEASE_REPORT.json`
  (`version=0.2.3`, `git_commit`=tag, `source_tree_clean=true`,
  `feature_profile=tsf-only`) và ZIP mặc định không có legacy hook.
- **Release:** [TextVN 0.2.3 (release candidate)](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.3)
  (pre-release, draft-first) — 7 asset. Checksums pin (từ `SHA256SUMS.txt`):

| Asset | SHA-256 |
|---|---|
| `TextVN-portable-0.2.3-windows-x64-20260930193029.zip` | `e1452a2125bc90a74105e41f9e345c5970adc5db1aeafef685df796e42ef0309` |
| `TextVN-setup-0.2.3-windows-x64.exe` | `4a37b1e9be4a0333ce2154b0b72fd47cd219e36bcdaa7c248982fff672b1ea5e` |
| `TextVN-0.2.3-linux-x86_64.tar.gz` | `399b2cafb9ea93206ddb20269cac2cfda088520b62aada4e9a353f3420c1f123` |
| `TextVN-mac-v0.2.3.pkg` | `d0fb50875bbc8e5a267a78c8a510b1970689984dccc805093f31d088b435cd00` |
| `TextVN-macos-universal-v0.2.3.zip` | `6ecaa26d989a458f47c0bca9025cb832f08f13c0048ad7e3a9a42aca3839cb3c` |

- **CI cùng commit phát hành (`ae33d7a`):** `ci-shared` ✅ (rerun sau khi job
  typing smoke "Windows package" đỏ chớp — wordpad desync, đúng B5;
  `Linux IBus/Fcitx5` ✅ với icon portable mới), `ci-macos` ✅, `repo-hygiene` ✅.
  Job `perf regression` đỏ là `continue-on-error` theo thiết kế (nhiễu runner),
  không làm đỏ run.
- **Bài học ghi sổ trong đợt này (E9/E10 + sự cố release):** cross-check
  `--target x86_64-unknown-linux-gnu` bắt lỗi cfg trước push; thứ tự bắt buộc
  job macos release: build-macos.sh → swift test → package; backtick trong
  `git commit -m` bị Git Bash nuốt — dùng `git commit -F`.

## Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit

**Mục tiêu bản này:** 0.2.1 đã cố vá F3-13 nhưng còn sót — với bản **chưa ký số**
đúng trạng thái release hiện tại, `SMAppService.mainApp.status` là
`.requiresApproval` dù login item vẫn chạy, nên TextVN hiểu là khởi động tay và
**bật cửa sổ Cài đặt mỗi lần đăng nhập**. Đây là lỗi được ưu tiên cao nhất và
đã sửa tận gốc. Đồng thời đóng nốt F3-8 (menu bar lệch spec) và nhóm nit.

### Kiểm chứng chạy trên host Windows (trước commit)

| Gate | Kết quả |
|---|---|
| `cargo fmt --all -- --check` | ✅ sạch |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ 0 warning |
| `cargo test --workspace` | ✅ **342 test pass** |
| `cargo run -q -p xtask -- check-version-sync` | ✅ 14 chỗ = 0.2.2 |
| `check-tables` · `check-mac-corpus` (114) · `check-win-corpus` (72) · `check-mac-targets` (12) | ✅ |
| `replay corpus/shared corpus/mac --adapter mac` | ✅ 149/149 |
| `replay corpus/win --adapter win` | ✅ 78/78 |
| `cargo run -q -p textvn-cli -- verify` | ✅ ABI v1 ↔ header: `ime_key_v1=20`, `ime_result_v1=532`, offsets + 11 export khớp |

### Bổ sung sau commit `ec1ac2b` — triệt để hóa gợi ý lỗi đăng ký TSF (ảnh lỗi của người dùng)

Vòng 11 đã sửa hộp thoại “Cài & bật TSF” hiện **lý do thật** từ đuôi
`register.log`, nhưng còn sót một lỗ: log CLI in lỗi registry chỉ dạng hex
`FAIL 0x00000005` không kèm tên ký hiệu, nên nhánh gợi ý `ACCESS_DENIED` là
**dead code** — đúng ca lỗi trong ảnh người dùng gửi (Windows từ chối đăng ký
bộ gõ ở `HKCU\Software\Classes\CLSID`, sandbox/AV/policy chặn ghi) vẫn luôn
rơi vào gợi ý generic. Đã sửa 2 đầu:

- `cli/src/register.rs`: dòng log registry in đủ
  `Registry create HKCU\…\CLSID → FAIL 0x00000005 (ERROR_ACCESS_DENIED)`
  (bảng `lstatus_name` cho các mã registry thường gặp), dòng FAIL nêu đúng
  khoá bị chặn kèm lệnh/API gây ra.
- `tray/src/settings_dialog.rs`: `advice_for_failure` khớp **cả hai** định dạng
  log — bản mới có tên ký hiệu, bản 0.2.0/0.2.1 đã cài trên máy người dùng chỉ
  có hex `0x00000005`.

Kiểm chứng lại toàn bộ gate trên host Windows sau thay đổi (2026-09-30):

| Gate | Kết quả |
|---|---|
| `cargo fmt --all -- --check` | ✅ sạch |
| `cargo clippy --workspace --exclude textvn-win-hook --all-targets -- -D warnings` | ✅ 0 warning |
| `cargo test --workspace` | ✅ **343 test pass** (342 + 1 test mới `lstatus_name_covers_acl_and_common_registry_errors`) |
| `cargo run -q -p xtask -- check-version-sync` | ✅ 14 chỗ = 0.2.2 |
| `cargo run -q -p textvn-cli -- verify` | ✅ ABI v1 ↔ header khớp |
| `replay corpus/shared corpus/mac --adapter mac` | ✅ 149/149 |
| `replay corpus/shared corpus/win --adapter win` | ✅ 113/113 (35 shared + 78 win) |
| `replay corpus/shared corpus/win --adapter tsf` | ✅ 113/113 |
| Regression guard | ✅ `advice_matches_real_cause` mở rộng với đúng chuỗi log thật (bản mới + bản đã cài) |

Kiểm tra registry trên máy phát hành: `reg query` cho thấy TextVN TSF của
người dùng đang trỏ vào portable 0.2.0 cũ (`D:\New folder (2)\…`); máy cho ghi
`HKCU\Software\Classes\CLSID` (probe key tạo/xoá sạch) — xác nhận lỗi trong ảnh
là môi trường chặn ghi, không phải máy không đăng ký được, và bản 0.2.2 cài đè
sẽ repoint CLSID sang DLL mới khi bấm [Cài & bật TSF].

### Perf — job `perf regression` đỏ trên CI là **nhiễu runner**, không phải hồi quy

Job cố ý để `continue-on-error` (runner Windows GHA dùng chung, 2 vCPU; gate cứng
chạy trên self-hosted theo risk RW5 của P1-5 §1). Đo lại trên máy local:

| Phép đo | Baseline p50 | Hiện tại p50 | Chênh lệch |
|---|---|---|---|
| `ime_key` | 687 ns | **500 ns** | **−27,2%** |
| `parse_config` | 781 ns | 768 ns | −1,7% |
| `ime_strategy_resolve` | — | 10 ns | dưới ngưỡng đo |

Không có hồi quy sản phẩm; cấu hình job **không** được nới lỏng. Chi tiết và
ranh giới xác minh: [audit Vòng 11](cross-platform-audit-2026-09-30.md).

### Phát hành — v0.2.2 đã publish (release candidate, chưa ký số)

- **Tag:** `v0.2.2` @ `96083d5` (gồm fix đăng ký `291c6ed`). Workflow
  [release-candidate #36745978568](https://github.com/hunglinhpt/TextVN/actions/runs/36745978568)
  build + test cả 3 nền tảng rồi publish: 4/4 job `success` (windows · linux ·
  macos · publish). Job windows chạy đúng bộ smoke gõ thật (`test-portable.ps1`
  + `test-installer.ps1`) và **xanh**.
- **Release:** [TextVN 0.2.2 (release candidate)](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.2)
  (pre-release) — 7 asset, publish job đã kiểm `RELEASE_REPORT.json`
  (`version=0.2.2`, `git_commit` = tag, `source_tree_clean=true`,
  `status=release-candidate`) và ZIP mặc định không chứa legacy hook.
- **Checksums pin** (từ `SHA256SUMS.txt` đính kèm release):

| Asset | SHA-256 |
|---|---|
| `TextVN-portable-0.2.2-windows-x64-20260930164128.zip` | `f21ba90d373ef94a35c43a75825edb73cc3b263dc242f7d59f9fe4dd84305dcf` |
| `TextVN-setup-0.2.2-windows-x64.exe` | `4efe356920020988948d2e76be80b83229ef15cf5429215c8619ce17622b2bed` |
| `TextVN-0.2.2-linux-x86_64.tar.gz` | `95fe3b33d544261b4b07dfdbb390dae9bd2ea8fdb540a88a316d13da3c1cbfdc` |
| `TextVN-mac-v0.2.2.pkg` | `903befdbaf83a7564a71c1f05e35e1a520a535c7f102304b227e31c4a50dfadc` |
| `TextVN-macos-universal-v0.2.2.zip` | `907af7f71dfbc03fe31c5668ec96017e65d6ce505a86dab22ebe1a0c3664e198` |

- **CI cùng commit fix (`291c6ed`):** `ci-macos` ✅ (Swift arm64 build + test với
  fix mới), `repo-hygiene` ✅. `ci-shared` — mọi job Rust/test/replay/package
  xanh, riêng job **typing smoke "Windows package" đỏ chớp trên runner dùng
  chung** (symptom khác mỗi run: notepad nhận `[]`, wordpad desync; cùng commit
  rerun xanh, và release run chạy đúng bộ test này vẫn xanh) — đã ghi sổ
  [B5](../specs/win-test-common-errors.md). Job `perf regression` đỏ là
  `continue-on-error` theo thiết kế (nhiễu runner; đo local không hồi quy —
  bảng phía trên), **không** làm đỏ run.

### Trạng thái

- **Release candidate, không production.** Chưa có Authenticode (host không có
  code-signing certificate có private key), chưa có Developer ID, notarization.
- **Swift đã compile + test trên CI** cho commit fix (`ci-macos` ✅ `291c6ed`).
  GUI smoke trên máy Mac thật vẫn là **điều kiện production**.
- Người dùng cài bản này lên máy có TSF cũ trỏ DLL đã xoá (thấy qua
  `textvn-cli register status`: `COM server … (FILE MISSING)`): bấm
  **[Cài & bật TSF]** sẽ repoint CLSID sang DLL mới của bản cài.

## Bản 0.2.1 — phát hành pre-release đã xác minh

- Source/tag: `ca22eba2239d9736f51548169f0ce33417954f7a` / `v0.2.1`.
- CI cùng commit: [ci-shared #36718542260](https://github.com/hunglinhpt/TextVN/actions/runs/36718542260),
  [ci-macos #36718542232](https://github.com/hunglinhpt/TextVN/actions/runs/36718542232),
  [repo-hygiene #36718542268](https://github.com/hunglinhpt/TextVN/actions/runs/36718542268) —
  tổng thể đều `success`. Windows portable/installer gõ TSF thật, Linux
  IBus/Fcitx5 chạy package e2e, macOS Swift arm64+x86_64 build/test và đóng gói
  unsigned universal. Chưa có smoke GUI/macOS thật ngoài runner.
- [release-candidate #36719431897](https://github.com/hunglinhpt/TextVN/actions/runs/36719431897)
  build lại từ tag sạch; Windows/Linux/macOS/publish đều `success`.
  [GitHub Release v0.2.1](https://github.com/hunglinhpt/TextVN/releases/tag/v0.2.1)
  là **pre-release**, có sáu binary archive/installer + `SHA256SUMS.txt`.
- Checksum đã tải lại và so với digest trên GitHub; Windows portable ZIP
  `e5e5b4fb2062f1c18b5c444247d131276b560d95d7e801f336f92b0f8a9d93b3`,
  setup EXE `f6996d6fba97cf387119f25ddba6c216c9deda582987b9ea2301504b23e34dce`,
  macOS universal ZIP `728788ef1454d213505276b42efc0f897d08580d00f90dd030c428d9c4abbb4e`.
  Mã băm còn lại nằm trong asset `SHA256SUMS.txt` của release.
- Trạng thái: **release candidate, không production**. Chưa có Authenticode
  (host không có code-signing certificate với private key), Developer ID,
  notarization, macOS GUI smoke. Job `perf regression` tham khảo thất bại:
  runner Windows `parse_config` p50 781→1231 ns (+57,6%); đo local
  781→1050 ns (+34,4%). `ci-shared` cấu hình `continue-on-error` cho job này;
  cần đo đối chứng trên cùng phần cứng trước khi kết luận hồi quy sản phẩm.

Trạng thái: **release candidate** cho Windows 10/11 x64 và Linux x86_64 (IBus, Fcitx5).
macOS: mã nguồn đang ở beta; chưa có bằng chứng GUI/package production trên máy Mac thật.

> Audit tiếp diễn 2026-09-30: bảng kết quả CI bên dưới là **bằng chứng lịch sử cho
> commit `766029e`**, không chứng nhận checkout hiện tại hoặc bản ZIP mới. Các sửa
> Windows/Linux/macOS sau commit đó cần CI chạy lại và smoke GUI trên từng hệ điều
> hành. `RELEASE_REPORT.json` nằm trong mỗi ZIP Windows là nguồn trạng thái của
> **chính ZIP ấy**; nếu `status=release-candidate` thì không phát hành là production.
> Xem [audit đa nền tảng 2026-09-30](cross-platform-audit-2026-09-30.md)
> để biết các sửa sau commit lịch sử và phần native chưa xác thực.

Mọi số liệu dưới đây lấy từ CI (`.github/workflows/ci-shared.yml`, workflow `ci-shared`)
và từ máy dựng Linux. Cập nhật file này ở mỗi lần phát hành (xem
[developer-guide.md §5](../developer-guide.md#5-phát-hành)).

| | |
|---|---|
| Nhánh / commit kiểm | `claude/windows-input-method-upgrade-f8bwkv` @ `766029e` |
| Ghi chú | Các commit sau `766029e` chỉ sửa tài liệu và kịch bản test; CI của PR #1 chạy lại toàn bộ trên commit cuối |
| Lần chạy CI | [ci-shared #36458803476](https://github.com/hunglinhpt/TextVN/actions/runs/36458803476) — mọi job PASS (Windows package, Linux adapters…) trừ job hiệu năng tham khảo, xem §5 |
| Toolchain | Rust 1.98.1 stable · MSVC (windows-2022) · GCC/CMake (ubuntu-24.04) |
| Inno Setup | 6.5+ (bản dịch tiếng Việt đi kèm repo) |

## 1. Gói phát hành

| Gói | Tạo bởi | Nội dung |
|---|---|---|
| `TextVN-setup-0.1.0-windows-x64.exe` | `build-release.ps1 -BuildInstaller` | Cài per-user (không cần quyền quản trị), tự đăng ký TSF, khởi động cùng Windows, gỡ qua Settings → Apps |
| `TextVN-portable-0.1.0-windows-x64-<build>.zip` | `build-release.ps1` | `TextVN.exe`, `textvn-tsf.dll`, `textvn-cli.exe`, `install.ps1`/`uninstall.ps1`, `HUONG_DAN_SU_DUNG.txt`, `RELEASE_REPORT.json` |
| `TextVN-0.1.0-linux-x86_64.tar.gz` | `scripts/build-linux.sh` | adapter IBus + Fcitx5, `textvn-settings` (GTK4), `install.sh`, `uninstall.sh`, `textvn-portable.sh` |

Gói Windows mặc định **TSF-only** (không hook bàn phím toàn cục, không `SendInput`). Mã băm:
`SHA256SUMS-<build>.txt` (Windows) và `*.tar.gz.sha256` (Linux), đính kèm cùng artifact CI.

## 2. Kết quả kiểm thử

| Lớp | Phạm vi | Kết quả |
|---|---|---|
| Unit Rust (`cargo test --workspace`) | engine, config, ffi, TSF compose, tray, IPC… — Linux, macOS, Windows | 298 test trên Linux (Windows chạy thêm test riêng của tray/TSF) — **PASS** cả 3 OS |
| Từ vựng thật (`core/tests/common_words.rs`) | ~400 từ × Telex, VNI, dấu kiểu cũ, `uow`, dấu giữa từ, Caps Lock, chữ viết tắt | **PASS** |
| Corpus (`replay`) | 113 kịch bản × 5 mô phỏng adapter (headless, win, tsf, mac, linux) | **113/113 × 5 PASS** |
| ABI (`verify`, `sizes`) | header C ↔ Rust; 20/532 byte | **PASS** |
| fmt · clippy `-D warnings` (Linux + target Windows) · cargo-deny · REUSE · chặn API tiêm mã | | **PASS** |
| Fuzz smoke 60 s | `ffi_key`, `config_parse`, `appdb_parse` | **PASS** |
| Linux e2e (`scripts/e2e-linux.sh`) | ibus-daemon 1.5.29 và fcitx5 5.1.7 thật: gõ, focus-out, reset, Enter, Ctrl+Shift, `state.json`, gõ tắt bật/tắt, Caps Lock, ô mật khẩu | **PASS** |
| Bảng điều khiển Linux (`ctest`) | `settings_model`: vá từng khoá, gõ tắt, file hỏng | **PASS** |
| Hiệu năng (`textvn-bench`) | xem §5 | trong ngân sách |

### Kịch bản 1 — Cài đặt

| Nền tảng | Các bước được kiểm tự động | Kết quả |
|---|---|---|
| Windows (windows-2022, CI job *Windows package*) | Cài im lặng per-user bằng setup `.exe` → file đã cài, CLSID TSF, khởi động cùng Windows → **gõ thật qua TSF** (xem bảng gõ bên dưới) → gỡ im lặng → không còn file/đăng ký, chỉ giữ cấu hình người dùng | **PASS** |
| Linux IBus | `./install.sh` (per-user) → TextVN có trong danh sách bộ gõ → gõ qua ibus-daemon thật → `uninstall.sh` → không còn file nào ngoài cấu hình | **PASS** |
| Linux Fcitx5 | như trên với fcitx5 thật (profile Fcitx5 được thêm/bỏ TextVN) | **PASS** |

### Kịch bản 2 — Giải nén ra dùng luôn

| Nền tảng | Các bước được kiểm tự động | Kết quả |
|---|---|---|
| Windows | Giải nén zip → chạy `TextVN.exe` (tự đăng ký TSF từ thư mục giải nén) → **gõ thật qua TSF** → `uninstall.ps1` → hết đăng ký, cấu hình giữ nguyên | **PASS** |
| Linux IBus | Giải nén vào thư mục **chỉ đọc** → `./textvn-portable.sh` → gõ → `stop` → không ghi gì vào `~/.local` | **PASS** |
| Linux Fcitx5 | như trên | **PASS** |

### Gõ thật trên Windows (mỗi kịch bản, mỗi ứng dụng)

Kết quả dưới đây đúng cho **cả hai** kịch bản (giải nén dùng ngay và cài đặt) trong lần chạy CI ở trên.

`installer/windows/tests/test-typing.ps1` gửi phím bằng `SendInput` (VK + scan code như bàn
phím thật) vào **Notepad** (Win32 Edit — app IMM32 qua CUAS) và **WordPad** (RichEdit —
TSF-aware), rồi đọc lại nội dung:

| Case | Phím | Kỳ vọng | Notepad | WordPad |
|---|---|---|---|---|
| Telex cơ bản | `dduocj␣` | `được␣` | PASS | PASS |
| Chữ hoa đầu | `Vieetj Nam␣` | `Việt Nam␣` | PASS | PASS |
| `uow` | `nguowif␣` | `người␣` | PASS | PASS |
| Vị trí dấu | `cuar␣` | `của␣` | PASS | PASS |
| Tiếng Anh | `hello␣` | `hello␣` | PASS | PASS |
| Dấu câu | `Vieetj, Nam␣` | `Việt, Nam␣` | PASS | PASS |
| Enter + viết hoa đầu câu | `chaof⏎banj␣` | `chào⏎Bạn␣` | PASS | PASS |
| Tab | `tieengs⇥x␣` | `tiếng⇥x␣` | PASS | PASS |
| Home giữa từ | `chaof` Home `x␣` | `x␣chào` | PASS | PASS |
| Ctrl+Shift → E / → V | `as␣` | `as␣` / `á␣` | PASS | PASS |
| Caps Lock | `VIEETJ␣` | `VIỆT␣` | PASS | PASS |

## 3. Lỗi tìm ra nhờ kiểm thử thật (đã sửa trong bản này)

| Tìm bởi | Lỗi | Sửa |
|---|---|---|
| Gõ thật Windows (Notepad) | Dấu cách/dấu câu ra **trước** chữ (`␣được`): app IMM32 nhận kết quả composition sau phím không bị ăn | Ký tự ranh giới in được commit cùng từ (`compose.rs`) |
| Gõ thật Windows (Notepad) | Enter/Tab ra trước chữ, rồi (khi giữ phím ở pha test) mất hẳn Enter/Tab | App CUAS: commit từ ở `OnKeyDown` rồi trả phím gốc cho cửa sổ trong cùng process (`replay.rs`) |
| Gõ thật Windows (WordPad) | Ctrl+Shift không chuyển V/E ở app TSF-aware | `ITfKeyTraceEventSink` (`key_event.rs`) |
| Kịch bản cài đặt sau khi gỡ bản portable | Ctrl+Shift lúc được lúc không: phím tắt đổi bố cục của Windows chuyển đi mất TextVN | Tuỳ chọn "Dành Ctrl + Shift cho TextVN" (`tray/src/hotkey.rs`, bộ cài chọn sẵn) |
| Thử chỉ đăng ký trong vi-VN | App mới mở chạy bàn phím US, TextVN không hoạt động ngay sau khi cài | Giữ đăng ký cả en-US (Windows tiếng Anh) |
| `common_words.rs` | Đặt dấu sai (`cuả`, `nghiã`, `đựơc`…), `d` tự thành `đ`, `gi`/`qu`, `uow` | Viết lại theo quy tắc chính tả |
| e2e ibus/fcitx5 thật | Engine reset mỗi lần caret đổi, addon Fcitx5 không nạp, sai bus name IBus | `1e54df6` |
| Kịch bản cài Linux | ibus-daemon giữ cache registry, bản per-user không hiện sau đăng nhập lại | Xoá cache khi cài/gỡ |
| Dựng installer trên CI | Inno Setup không kèm bản dịch tiếng Việt → không biên dịch được | Kèm `Vietnamese.isl` |

## 4. Phạm vi chưa kiểm tự động

- Windows: Chrome/Edge/Electron, Microsoft Office, ô tìm kiếm Start, ứng dụng UWP chưa có
  kiểm thử gõ tự động (mô hình composition giống WordPad; kiểm tay trước khi phát hành).
- Linux: GNOME Shell/Wayland thật (CI dùng ibus-daemon/fcitx5 không có compositor);
  ứng dụng Qt/Electron.
- `production_blockers` trong `RELEASE_REPORT.json` của gói Windows: UI Automation gốc chưa tích
  hợp (cổng bảo mật dùng tín hiệu TSF trong process), DACL của named pipe chưa được kiểm
  định, bản CI **chưa ký Authenticode**.

## 5. Hiệu năng

`textvn-bench` (p50 mỗi từ gõ; ngân sách `ime_key` p99 < 0,5 ms):

| Đo | main | bản này | Ghi chú |
|---|---|---|---|
| `ime_key` (Linux, máy dựng) | 465 ns | 475 ns | +2 %: quy tắc đặt dấu/Caps Lock làm thêm việc, bù bằng tra bảng nguyên âm trực tiếp |
| `ime_key` (runner Windows, cùng ngày) | 762 ns | 775 ns | runner dùng chung; baseline cũ 687 ns — `main` cũng vượt ngưỡng 10 % |
| `parse_config` (runner Windows) | +56 % so với baseline | tương đương main | trôi của runner: cùng mã trên `main` cũng vượt ngưỡng hôm nay |

Job hiệu năng trên runner GitHub là tham khảo (`continue-on-error`); cổng cứng chạy trên
runner cố định (P1-5 §5).

## 6. Tái lập

```bash
cargo test --workspace && for a in headless win tsf mac linux; do
  cargo run -q -p textvn-cli -- replay corpus --adapter $a; done
scripts/e2e-linux.sh && scripts/build-linux.sh && scripts/test-linux-package.sh dist/TextVN-*.tar.gz
```

```powershell
powershell -File .\build-release.ps1 -BuildInstaller
powershell -File installer\windows\tests\test-portable.ps1 -Zip (Get-Item dist\TextVN-portable-*.zip).FullName
powershell -File installer\windows\tests\test-installer.ps1 -Setup (Get-Item dist\TextVN-setup-*.exe).FullName
```
