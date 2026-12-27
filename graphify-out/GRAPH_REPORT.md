# Graph Report - TextVN  (2026-12-27)

## Corpus Check
- 1036 files · ~1,967,183 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 597 file(s) not represented in the graph (top: .jsonl 254, .keys 250, (none) 17)
- WARNING: 597 of 1700 files seen (35%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 21149 nodes · 42108 edges · 1041 communities (930 shown, 111 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 2893 edges (avg confidence: 0.87)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ac6e4f4c`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- gtk_compat.h
- board/src/lib.rs
- cli/src/replay.rs
- config/src/lib.rs
- ImkHost
- abnormal_1000.rs
- windows-hook/src/main.rs
- toml.rs
- xtask/src/main.rs
- ffi/src/lib.rs
- Equatable
- vowel_table_generated.rs
- IdleQueue<J>
- cli/src/register.rs
- config/src/doc.rs
- keymap.rs
- audit_r2_140.rs
- validate.rs
- State
- telex.rs
- P1-2 — HOOK ADAPTER (Windows) — Solution chi tiết
- charset.rs
- restore_en.rs
- P0-2 — Hợp đồng FFI v1 (nguồn sự thật duy nhất)
- P1-1 — TSF ADAPTER (Windows) — Solution chi tiết
- P3-1 — IBUS ADAPTER (Linux) — Solution chi tiết
- converter.rs
- engine.c
- P2-1 — IMK ADAPTER (macOS) — Solution chi tiết
- syllables.rs
- selection_check.rs
- quality_score.rs
- P2-2 — CGEVENTTAP FALLBACK (macOS, opt-in) — Solution chi tiết
- properties
- store.rs
- ipc/src/sandbox.rs
- EngineHost
- windows-tsf/src/lib.rs
- lexicon.rs
- P0-4 — Test strategy · Định dạng corpus `.keys` · Replay simulator
- properties
- properties
- EmojiBrowserView
- win_corpus_cases.rs
- `ffi.v1` — TextVN engine C-ABI v1 (bản chú giải cho adapter)
- P1-4 — UI, Config, IPC, Packaging & Release (Windows) — Solution chi tiết
- P2-4 — UI, Config, IPC, Packaging & Release (macOS) — Solution chi tiết
- properties
- $defs
- TextVN — Workflow & Ground Rules thống nhất cho mọi agent
- AGENT HANDBOOK — Quy ước làm việc cho mọi agent/contributor
- P1-5 — TEST PLAN (Windows) — Solution chi tiết
- M1 — TSF core (tuần 3–6) — dep: WIN-002, WIN-003
- P2-5 — TEST PLAN (macOS) — Solution chi tiết
- A1 — IMK core (tuần 3–6) — dep: MAC-002/003/004
- NSRange
- doctor.rs
- P4-10-OS-PROVIDER-SPEC.md
- P3-5 — TRAY, CONFIG, IPC, PACKAGING & RELEASE (Linux) — Solution chi tiết
- cuas.rs
- T1 — IBus core (tuần 3–6) — dep: LNX-002/003/004
- settings_dialog.rs
- Issue
- appdb/src/lib.rs
- M4 — Tray / Settings / Packaging (tuần 11–14) — dep: WIN-016 (IPC contract đã chốt từ P0)
- A0 — Spike & môi trường (tuần 1–2)
- A3 — Menu bar / Settings / Packaging (tuần 11–14)
- EmojiPicker
- SettingsDoc
- textvn-ffi
- properties
- windows-tsf/src/compose.rs
- P1-0 — WINDOWS MASTER PLAN (Phần 1)
- tray/src/lib.rs
- M0 — Spike & nền (tuần 1–2)
- P2-0 — macOS MASTER PLAN (Phần 2)
- fst.rs
- P3-0 — LINUX MASTER PLAN (Phần 3)
- TextVNInputController
- predict.rs
- 1. Chi tiết Giải pháp & Mã nguồn Từng Task (Turnkey Implementation Recipes)
- M5 — Test automation & hardening (tuần 15–18, kéo dài đến RC)
- A4 — Test & hardening (tuần 15–18)
- assist_tools.rs
- src/emoji.rs
- textvn_ffi
- 2. Cách lấy oracle
- png.rs
- textvn-common.sh
- art_icons.rs
- SvcManager
- run_install
- crate
- M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006
- M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005
- A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006
- TsfShared
- config.rs
- lc_drive
- P3-REVIEW-LOG — Phần 3 (Linux)
- Chi tiết từng mục
- render.rs
- document_abi.rs
- env.md — Môi trường build Windows (WIN-001)
- A2b — EventTap opt-in (tuần 8–11, song song) — dep: MAC-009
- properties
- ByteCursor<'a>
- EN
- when
- P1 — REVIEW LOG (Phần 1: Windows)
- EmojiBrowserModel
- entry
- id
- article_an.rs
- windows-tsf/src/ui_strings_generated.rs
- AffixRules
- settings.rs
- P1-6 — TASKS Windows (WBS) — Nhận việc từng task
- P2-6 — TASKS macOS (WBS) — Nhận việc từng task
- office_productivity.rs
- hook_rules.rs
- style_profile.rs
- hotkey.rs
- session_abi.rs
- ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015)
- tsf-min
- loop4_no_clone_zero_alloc.rs
- Attribution dữ liệu Tatoeba (CC BY 2.0 FR)
- gen_emoji.rs
- _
- method/mod.rs
- Antivirus false positive (RW3) — Kaspersky flag build production
- with
- win_tools.rs
- e233_focus_back_pnb.rs
- store_win.rs
- ime_session_event
- tray/src/assist.rs
- guids.rs
- uia_spike.ps1
- Ctx
- settings_window.c
- session_lock.rs
- autostart.rs
- U-9b — chữ chỉ có ở một hệ điều hành → `data/ui/strings.toml` (hậu tố `_win` / `_mac`)
- Changelog
- tray/src/main.rs
- menu.rs
- SessionCutoverTests
- IpcServer
- ipc_client.c
- P4-4 — Tận dụng năng lực check ngôn ngữ **có sẵn của OS/app** (OS-first) — nghiên cứu & thiết kế
- os_macos.rs
- Diagnostics
- mmap.rs
- developer-guide.md
- package_bootstrap.rs
- win32-uia.lib.ps1
- St
- engine.cpp
- _
- click_away.rs
- DocumentPreview
- verify_targets.ps1
- verify.rs
- Performance Audit — TextVN Windows Platform
- gen_ui.rs
- dpkg
- P4-12 — Recall trên **văn bản thật** (bộ nhớ có nhãn) + FPR
- spelling.rs
- src/pipeline.rs
- tray.rs
- build-release.ps1
- AppDelegate
- Path
- P4-1 — Đánh giá Harper (Automattic/harper) + chọn engine ngữ pháp cho TextVN
- fake_app_pnb.rs
- P3-3 — X11 FALLBACK (Linux, opt-in) — Solution chi tiết
- verify-evidence.md
- session/src/assist.rs
- .flagsChanged
- hygiene.rs
- valid_style_entry
- IpcServerAssistTests
- P3-2 — FCITX5 ADDON (Linux) — Solution chi tiết
- .strategy
- windows-tsf/src/assist.rs
- loop5d_alloc.rs
- imk_abi.rs
- cli/src/main.rs
- policy.rs
- Đóng góp cho TextVN
- ui_literals.rs
- dict/src/lib.rs
- compose.c
- macro_text.rs
- assist/src/document.rs
- enabled
- Session
- phrases.rs
- field-detect/src/lib.rs
- e2e_ibus.c
- ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2)
- ipc_server.rs
- e2e-assist-p6.ps1
- e2e_fcitx5.c
- _
- key_event.rs
- chords.rs
- client.rs
- with
- uninstall_linux.sh
- windows-tsf/src/replay.rs
- String
- English
- IpcClient
- MacSpellProvider
- assist_ui.rs
- en_spelling.rs
- TileKey
- foreground.rs
- Commands
- vni.rs
- gen_emoji.rs
- Message
- Canvas
- P4-8 — Baseline chất lượng engine `assist` (đo được) + công cụ `assist score`
- Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor
- properties
- verify_full
- keymap_mac.rs
- test_assist_result.c
- windows-tsf/src/ghost.rs
- en_office.rs
- Báo cáo dựng & kiểm thử — TextVN
- test_delete_surrounding.cpp
- regression_index.rs
- EmojiPickerPanel
- ime_conflict_1000.rs
- assist_overlay.rs
- emoji_inline_pnb.rs
- Engine
- templates.rs
- Kế hoạch ký số (code signing) — TextVN
- vn_confusions.rs
- env
- test-typing.ps1
- env-mac — Môi trường build macOS (MAC-001)
- MathContextFsm
- Bảng điều khiển TextVN — đặc tả UI thống nhất (Windows + Linux + macOS)
- RejectionTable
- Measurement
- PackageDescription
- text_prediction.rs
- 4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements)
- Issue
- e2e-desktop.sh
- mem-check.sh
- soak.sh
- derive
- e2e-assist-apps.ps1
- default
- ci-macos.yml
- emoji_inline.rs
- build-rust.sh
- atomic
- uninstall-check.sh
- ci-aur.yml
- check_file.rs
- trace_diff.rs
- uninstall_macos.sh
- Vec
- test-installer.ps1
- ime_session
- assist
- test-linux-replace-old.sh
- compose_abi.rs
- ConfigWatcher
- r2_173_prediction_chain.rs
- ImeEngine
- command
- check_version_sync.rs
- duplicate_word.rs
- loop3_ghost_cache.rs
- P4-6 — Handoff AS-021 (FFI) + AS-022 (trigger): bản đồ & recipe để thi công
- display
- dream_rsi_100.rs
- KeyKind
- sys.rs
- tests/assist.rs
- ChordFsm
- .new
- Nộp TextVN lên Microsoft Store (bản cài .exe — silent install)
- verify-store-package.sh
- tip.rs
- tv_snapshot
- e50_unikey_restore.rs
- toggle.rs
- deny-daily.yml
- Foundation
- assist_policy_abi.rs
- 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT)
- emoji_catalog.rs
- dict.rs
- drive.rs
- settings_model.c
- src/style_merge.rs
- e5_emoji_ghost.rs
- dual_mode_matrix.rs
- do_register
- config/src/sandbox.rs
- loop5e_abi_alloc.rs
- quality_trend.rs
- P0-6 — Solution spec: `textvn-session` (một nghiệp vụ cho 3 OS) + build ARM
- crash.rs
- username_identity_1000.rs
- tone.rs
- P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới
- distro-publish.yml
- Hướng dẫn sử dụng TextVN
- PanelKeys
- string
- 2. Từng thay đổi: nghiệp vụ, 5 Why + 1 How, DFMEA, DRBFM, test
- 3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft
- resolve.rs
- EngineOptions
- brand.rs
- default
- rsi
- EN
- GlobalHookContext
- readme_numbers.rs
- TextVN — bộ gõ tiếng Việt cho Windows, macOS và Linux
- sandbox_mirror.rs
- Ký số TextVN — Sigstore, GPG/PGP, OpenSSL và đường lên Microsoft Store
- tsf-min/src/lib.rs
- main
- wnd_proc
- style_learning_v59.rs
- Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI
- check_ci_paths.rs
- prepare-ppa.sh
- AXSnapshot
- ghost_abi.rs
- ime_context
- hygiene_session.rs
- Json
- 3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow)
- src/xkb.rs
- HWND
- inflate_raw_bounded
- English
- strategy/src/lib.rs
- predict_next_phrase_candidates
- env
- app_bridge.rs
- P4-11 — ĐO TÀI NGUYÊN ASSIST (F61) — TIP THẬT
- ui_snapshot.rs
- e6_emoticon_pnb.rs
- emoji_inline_click_qa106.rs
- Phân phối Linux — kênh, store và auto-update
- Op
- tests/reset.rs
- os_windows.rs
- P3-8 — Đối chiếu lỗi của bộ gõ khác với TextVN Linux (2026-11-26/27)
- e212_panel_composing_pnb.rs
- P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19)
- P4-3 — SPIKES chặn (S1–S4): kết luận trước khi làm P4-3/P4-4
- macro.rs
- e100_toggle_pnb.rs
- check_mac_targets.rs
- loop3_fuzz_audit.rs
- P6-EN-MODE-AUDIT — Trợ lý & dự đoán tiếng Anh: audit + đề xuất (vòng 42)
- BdictDict
- name
- ime_key
- English
- Rà soát backlog theo tài liệu kế hoạch — 2026-11-08
- eval.rs
- CloseHandle
- PLAN — Bộ gõ tiếng Việt mã nguồn mở thế hệ mới (Win · macOS · Linux)
- sim_run_oracle
- TextVNServicesProvider
- EmojiPickerCore
- classifier.rs
- wl.rs
- cli/src/assist.rs
- language.rs
- rules_mac.rs
- bdict.rs
- Ref
- env
- publish-aur.sh
- GhostConfidenceInput
- worker_main
- dictionary_budget.rs
- SessionCommand
- assist_1_confusions.rs
- verify-rpm
- style_learning_100.rs
- P6 — Dự đoán văn bản song ngữ (Tab / Ctrl + Space): nghiệp vụ & audit
- abnormal.rs
- ime_assist_issue
- rsi5_rejection_penalty.rs
- core/src/lib.rs
- register_and_activate_tsf
- properties
- GhostSource
- `docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)
- P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05)
- ime_context
- Dictionary
- store_notes.rs
- rules_win.rs
- learning_curve.rs
- gen_vocab.rs
- register_wow64_mirror
- DocumentPreviewState
- path
- EventTapController
- 3. Checklist REVIEW CHUYÊN GIA (người viết tự chạy trước; người review chạy ĐỘC LẬP)
- measure_assist_rss.ps1
- DreamRsiStat
- assist_on_demand.rs
- os_spell.rs
- test-linux-distro-matrix.sh
- AppSpellProvider
- tsf-min/src/register.rs
- default
- macos-app/Sources/CTextVNFFI/include/textvn_ffi.h
- emoji_picker.c
- inputs
- with
- English
- x86probe
- assist_kill_switch.rs
- test-linux-el8-package.sh
- phrase_repeat.rs
- e163_config_init_pnb.rs
- predict_impl
- conflict_notice.rs
- syllable_spelling.rs
- lc_key_gate
- MathEngine
- p11_math_toggle.rs
- outputs
- read_msix_bytes
- .new
- Hướng dẫn Emoji & ký hiệu TextVN / TextVN Emoji & symbol guide
- eval_leak.rs
- BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)
- CF-01 lớp 3 (E206) — DFMEA · DRBFM · 5 Why 1 How
- .get
- ime_os_spell_v1
- options_from_config
- Option
- linux-distro-matrix
- ime_result
- overlay.rs
- P0-7 — TASKS: `textvn-session` + ARM (WBS cho nhiều agent)
- press
- discover.rs
- field_detect_abi.rs
- non_text_focus_gate.rs
- SessionEvent
- P3-6 — TEST PLAN (Linux) — Solution chi tiết
- items
- ComposePolicy
- style_consolidate.rs
- windows-hook/src/lib.rs
- Id
- HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI)
- remove_added_languages
- P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15
- diacritic_typo.rs
- common_words.rs
- DocumentEditItem
- number_vn.rs
- EditBatch
- rsi3b_decay.rs
- P0-11 — Kế hoạch chi tiết: bảng gợi ý emoji khi gõ `:`, Bảng Emoji đầy đủ từ khay, gộp "Gõ tắt & Từ điển"
- rules_linux.rs
- readme_download_links.rs
- CachedFormulaStore
- r2_171_caps_after_enter_reset.rs
- lookup_shortcode
- src/toggle_corpus.rs
- name
- ime_session_out_v1
- reg_read_string
- [0.2.93] — 2026-11-27
- build-linux-el8.sh
- e8_emoji_picker.rs
- cli
- jobs
- P0 — REVIEW LOG (Phần 0: Nền tảng chung)
- e7_emoji_context.rs
- os_linux.rs
- e50_audit_edge.rs
- next_phrase_matches_impl
- linux-arm64
- cmd_watch
- test-linux-smoke.sh
- e79_ghost_keyup_pnb.rs
- A. WINDOWS
- e57_word_sync_fca.rs
- Khắc phục sự cố TextVN (Troubleshooting)
- English
- diag_summary.rs
- vk
- EmojiPickerKey
- build-linux-compat.sh
- textvn-settings-launcher.sh
- ScrollWheelModifier
- ThreadState
- sf23b_session_only.rs
- tray/src/ui_strings_generated.rs
- ime_result
- ObjGuard
- simple_telex.rs
- u9b_d_os_strings.rs
- InlineEmoji
- emoji_shortcode_qa108.rs
- env
- .run
- bench/src/main.rs
- assist_action.rs
- ITfEditSession_Impl
- e222_reload_keeps_sentence_pnb.rs
- office_mixed_work_v53.rs
- P0-3 — Config schema · Preset (appdb) · Strategy model · IPC
- .inject
- e57_math_sync.rs
- ◻ Đề xuất tính năng (ưu tiên theo giá trị user)
- linux_tools.rs
- Gõ ký hiệu toán, lý, hoá với TextVN
- en_office_phrases_10k.rs
- SessionInputRestorer
- ci-windows.yml
- collect_report
- msix_identity_name
- publish
- ime_assist_issue
- preset_matrix.rs
- steps
- Event
- P0-10 — Plan + solution thực thi cho 5 đề xuất đã CHỐT (HY-PLAN-2026-12-01 → A)
- .spawn
- EN
- tsf-keystroke-drive.c
- pred_2_phrase_chain.rs
- ime_imk_input
- Rà soát vòng 2 — audit · QA · chuyên gia — 2026-10-08/09
- windows-package
- macos-signing-keychain.sh
- rsi6_consolidate.rs
- emoji_picker.rs
- BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG
- EnchantVtable
- EN
- RSI-1 — Bench KSR-oracle / Bench KSR-oracle
- .apply
- gen_vocab.rs
- English
- [0.2.97] — 2026-11-29
- EN
- SessionDriver
- linux-settings/src/main.c
- RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate
- Option
- Vec
- ime_imk_input
- [0.2.74] — 2026-11-08
- [0.2.111] — 2026-12-06
- EN
- WIN-008 — Báo cáo kiểm tra tên và không gian tên "TextVN"
- worker_main
- macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h
- ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`)
- R2-26 — TextVN trong tiến trình sandbox Windows (AppContainer / LPAC)
- SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5)
- EmojiPickerModel
- [0.2.34] — 2026-10-18
- DictError
- steps
- EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB)
- KeyEvent
- ime_key
- ARM-W5c — Gõ chữ thật qua TIP trên Windows ARM64 mà không cần route input (E89)
- ime_compose_plan
- E206 — cài đặt vừa lưu không còn bị bộ gõ đè mất / Settings saved while typing are no longer overwritten
- COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`
- appdb.v1.schema.json
- ffi/include/textvn_ffi.h
- SessionCommand
- [0.2.94] — 2026-11-27
- GNOME-WL / KDE-WL — Gõ thật trên GNOME Wayland và KDE Plasma Wayland trong CI
- preflight.rs
- Applier
- ime_compose_plan
- tvg_destroy_swapped
- emoji_browser_window.c
- ime_assist_plan
- diag.rs
- ARM-L3 — Phát hành gói `TextVN-<v>-linux-aarch64.tar.gz` trong `release.yml`
- ARM-L5 — Gói `.deb arm64` và `PKGBUILD`/`.SRCINFO` `aarch64`
- ARM-W3 — Đăng ký TSF trên Windows ARM64 (IsWow64Process2, forwarder & ACL 4 DLL)
- COMPAT-2 — Mở rộng ma trận distro E2E (claude-opus-c4c5a567)
- English
- [0.2.98] — 2026-11-30
- TapPermission
- ARM-W6 — `.msixbundle` x64 + arm64 (claude-opus-7e41b2d9) — phần 1 + 2
- English
- [0.2.95] — 2026-11-27
- English
- English
- collect_linux_env_summary
- ime_session_cmd
- [0.2.106] — 2026-12-04
- ARM-W5b.md
- BIZ-2 — Miss report Dream RSI (claude-opus-c4c5a567)
- R2-175 — Fcitx5 5.0.x giữ Ctrl+Shift: `textvn doctor` cảnh báo (claude-opus-c4c5a567)
- REG-1 — Sổ hồi quy + gate (claude-opus-c4c5a567)
- REG-2 — Bù bằng chứng cho mã lỗi cũ (claude-opus-c4c5a567)
- u8_linux_settings_single_source.rs
- ime_imk_op
- collect_report
- [0.2.100] — 2026-11-30
- ime_suggest
- Vec
- ime_imk_plan
- ARM-L1 + ARM-L2 — CI Linux aarch64 native + gate `char` không dấu (claude-opus-c4c5a567)
- ARM-M1.md
- ARM-W1 — Build + test native Windows ARM64 (claude-opus-c4c5a567)
- ARM-W2 — Forwarder ARM64X cho TSF (`textvn-tsf.dll`) (antigravity-gemini-37c7c6bc)
- BOARD-1.md
- LOOP-2 — Chỉ mục tiền tố top-K cho `predict_prefix_candidates` (antigravity-gemini-37c7c6bc)
- RSI-2 — Corpus đánh giá Dream RSI tách tập + gate chống rò rỉ (claude-opus-c4c5a567)
- SF-1b.md
- State
- SuggestBudget
- [0.2.103] — 2026-12-02
- apply
- QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60
- engine_boundary_fca.rs
- Dict
- emoji_accept.rs
- Option
- ARM-M2 — E2E IMK trên runner macOS arm64 — ĐẠT MỘT PHẦN, giới hạn runner (claude-opus-c4c5a567)
- COMPAT-3 — Mở rộng ma trận e2e desktop: GNOME X11 + KDE Plasma Wayland
- FIX-V53 — test ngân sách thời gian v53 chống nhiễu runner (R2-177)
- SF-9 (Phần 1 + Phần 2 / Part 1 + Part 2) — Một nguồn chữ UI & mô hình cài đặt dùng chung 3 nền tảng
- e9_emoji_ghost_abi.rs
- audit_r2_142.rs
- ime_session_out
- [0.2.104] — 2026-12-02
- ime_imk_input
- [0.2.105] — 2026-12-04
- ARM-W7.md
- doc_style_vi.rs
- lines
- .new
- SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate
- Verified Ops — sổ thao tác / tool đã kiểm chứng
- super
- mac_corpus_cases.rs
- Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon)
- field-detect/tests/parity_c_swift.rs
- BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)
- E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI
- store-publish.yml
- regression-index.md
- Rà soát toàn hệ thống — 2026-12-05 (AUDIT-108)
- [0.2.99] — 2026-11-30
- on
- [0.2.91] — 2026-11-26
- plan_fix_pnb.rs
- setup_button_per_os.rs
- EditProc
- Vec
- [0.2.3] — 2026-10-01
- env
- SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi)
- SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`)
- BilingualDict<V, E>
- [0.2.122] — 2026-12-23
- BIZ-1 — `cargo xtask quality-score`: bảng điểm chất lượng chung
- PERF-1 — Baseline hiệu năng theo target triple (`perf/baseline-<triple>.json`)
- SEL-3a — Windows TSF + CUAS kiểm tra toàn bộ vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`)
- BIZ-4 — Bảng xu hướng KPI chỉ hiện bản khác biệt vượt trội / KPI trend shows only releases with an outstanding difference
- T0 — Spike & môi trường (tuần 1–2)
- with
- T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005
- repo_root
- copr
- P4-0 — MASTER PLAN: Trợ lý ngữ pháp tiếng Việt (Assist) cho TextVN
- mac_trace.rs
- TSF typing overhaul — sửa lỗi "không gõ được tiếng Việt" + giảm heuristic AV
- PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms)
- EmojiPickerSnapshot
- G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast
- e168_ui_hints_match_rules.rs
- ime_compose_plan
- 2. Phương pháp
- 3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM"
- ime_session_event
- ime_session_event
- wayland-im-e2e.sh
- apply
- [0.2.112] — 2026-12-07
- e227_context_check_pnb.rs
- T5 — Tray / Settings / Packaging (tuần 11–14)
- T6 — Test & hardening (tuần 15–18)
- [0.2.124] — 2026-12-24
- AUTOBASE.md
- ime_key
- E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches
- keymap
- LOOP-5 — 0 cấp phát heap khi gõ tiếng Việt (đường nóng `KeyDown`) / Zero heap allocations while typing Vietnamese
- LOOP-5b — 0 cấp phát cho Backspace trong từ và ranh giới khôi phục tiếng Anh / Zero allocations for in-word Backspace and English-restore boundaries
- [0.2.118] — 2026-12-12
- LOOP-5f — 0 cấp phát trên đường IMK (macOS) / Zero allocations on the IMK (macOS) path
- [0.2.101] — 2026-11-30
- emoji_search_vi_e156.rs
- math_guide_examples.rs
- ime_assist_issue
- hud_pause_ms
- ARM-M3 — ký Developer ID + notarize trong release.yml, kiểm trên CI (claude-opus-7e41b2d9) · Developer ID signing + notarization wired into release.yml, proven on CI
- LOOP-1 phần 1 — hàng đợi đường chậm của session (P0-8 §7) · Part 1 — the session's slow-path queue
- RSI-6 phần 1 — "giấc mơ" hợp nhất hồ sơ trong phiên (P0-8 §6 M5) · Part 1 — in-session dream consolidation
- WL-1 — backend Wayland input-method-v2 cho wlroots (P0-5 §7.3) · Wayland input-method-v2 backend for wlroots
- ENT-POLICY-1 — chính sách quản trị doanh nghiệp / Enterprise admin policy
- ime_assist_plan
- emoji_guide_doc.rs
- main
- QA-PNB lô sau — E29 phần ÂM (khoảng trắng kép / sau dấu câu qua FFI)
- [0.2.109] — 2026-12-05
- Spike SPK-RSI — KSR-oracle thật của dự đoán so với số Dream RSI 22% (hấp thụ vào `tools/bench`)
- doc_images.rs
- 3.2. Lỗi gõ chữ bị gạch chân (Underline / Preedit Artifacts) trên Windows, macOS và Linux
- ime_context
- include
- textvn_core
- ime_instance_free
- ime_key
- release.yml
- EN
- 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)
- E137 — apt-get trong CI có thử lại / CI apt-get retries
- selection.rs
- LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event
- Văn phong tài liệu cho người dùng
- EMOJI-5c.md
- MockOsDict
- PRED-2.md
- 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)
- 3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions)
- 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU
- ime_session_cmd
- .hide
- Spike WIN-004 — UIA latency & IsPassword (`spikes/uia-probe`)
- atomic
- jobs
- ime_result
- [0.2.89] — 2026-11-25
- BR-KEEP — Khai báo giữ nhánh trên board / Declaring kept branches on the board
- E137-TO — apt trong CI có timeout kết nối / CI apt connection timeouts
- emoji_6f_open_full.rs
- idle_poll.rs
- PRED-1.md
- [0.2.14] — 2026-10-03
- ime_assist_plan
- x86probe/src/main.rs
- [0.2.81] — 2026-11-18
- [0.2.128] — 2026-12-26
- export_diagnostics_zip
- run_tray_app
- SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`)
- T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007
- tag
- coordination/ — giao nhận việc & thông báo giữa các agent (G21)
- suggestions_for
- verify-ubuntu
- Mutex
- ime_imk_op
- [0.2.73] — 2026-11-08
- ime_imk_plan
- [0.2.38] — 2026-10-24
- ime_suggest
- [0.2.107] — 2026-12-05
- macSpellContainsCallback
- ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0)
- Báo lỗ hổng bảo mật
- [0.2.119] — 2026-12-21
- [0.2.33] — 2026-10-18
- 12. Cập nhật 2026-11-08 — đo `spelling` bằng từ điển (P4-12a) và cảnh báo quá khớp
- HKEY
- English
- EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay
- MathOutputMode
- 4. Diễn giải
- E212-E215.md
- EMOJI-5b — ghi chú thay đổi (docs roadmap đang bị giữ chỗ, ghi ở đây theo G21)
- .CreateInstance
- Vec
- BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard)
- E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines
- EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI
- RISCV-1.md
- [0.2.110] — 2026-12-05
- WIN-E212-E215-DFMEA-DRBFM.md
- env
- ViState
- QA-108 + DOC-HUMAN-1 — bảng `:` hiện xa chỗ gõ (E154), shortcode emoji, tài liệu người dùng
- repo-hygiene.yml
- kwin-fake-keys.c
- 13. P4-13 (2026-11-08) — `spelling` theo âm tiết đã vào sản phẩm
- 2.2 Vòng 3 (2026-10-21) — mở rộng luật ngữ pháp + `--strict` / `--per-kind`
- Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit
- compare
- 1. Cài đặt hàng loạt
- [0.2.85] — 2026-11-22
- smoke-legacy-lts
- UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A)
- [0.2.9] — 2026-10-02
- linux-distro-matrix
- env
- [0.2.28] — 2026-10-10
- [0.2.32] — 2026-10-12
- ime_session_cmd
- on
- with
- config.v1.schema.json
- [0.2.125] — 2026-12-25
- caps.rs
- distro-install-check.yml
- ubuntu-series.sh
- include
- [0.2.108] — 2026-12-05
- U-REWORD — chữ giao diện đổi lời khi gom về `data/ui/strings.toml` (PR #320)
- [0.2.70] — 2026-11-08
- windows-2025-e2e
- spikes/README.md
- e63_expert_personas_audit.rs
- [0.2.117] — 2026-12-11
- submit
- emoji5d_session_ghost_abi.rs
- UI-STRINGS — kế hoạch hợp nhất chữ giao diện về một nguồn (G22)
- Word
- test-macos-replace-old.sh script
- textvn_session
- tag
- verify
- PickerLayout
- E248
- wnd_proc
- check-repo-install.sh
- QA-109 — bảng nổi đúng DPI hai màn hình (E158) · ảnh tài liệu (E159) · chú thích emoji (E160) · bỏ đại từ "nó" (E161)
- publish-obs.sh script
- [0.2.71] — 2026-11-08
- [0.2.127] — 2026-12-26
- install
- plan
- ime_imk_op
- E168 — Chữ hướng dẫn Từ điển EN / Gõ tắt khớp luật thật / UI hints match the real rules
- ime_imk_plan
- ime_session_out
- 0.2.118 — Chọn đúng gói Linux, cài nhầm gói: nghiệp vụ IN-01..IN-03, 5 Why + 1 How, DFMEA, DRBFM (2026-12-12)
- [0.2.129] — 2026-12-27
- [0.2.47] — 2026-10-26
- E249
- E250
- Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất
- words
- ime_suggest
- ime_session_out
- ERR-ISSUES — Mỗi lỗi mới có một GitHub Issue / Every new bug gets a GitHub Issue
- ime_assist_result
- ime_session_config
- [0.2.114] — 2026-12-07
- U-8.md
- ime_assist_result
- [0.2.83] — 2026-11-21
- ime_session_config
- [0.2.121] — 2026-12-22
- [0.2.84] — 2026-11-22
- SETTINGS_MODEL
- EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20)
- DIST-PUB-1 — Tự động đẩy gói lên Launchpad PPA, OBS, Fedora COPR / Automatic publishing to Launchpad PPA, OBS, Fedora COPR
- E241-DFMEA-DRBFM.md
- 2. Kết quả kiểm thử
- E170.md
- jobs
- Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening
- on
- [0.2.102] — 2026-12-01
- with
- smoke-imk.sh
- [0.2.113] — 2026-12-07
- [0.2.120] — 2026-12-21
- E251
- E242, E243, E244: bản mới tự gỡ bản cũ rồi cài (2026-12-26, issue #487, #488, #489)
- tip-load-probe.c
- ime_assist_result
- ime_session_config
- [0.2.96] — 2026-11-28
- test-macos-universal-gate.sh
- PhraseAsk
- make-source-tarball.sh
- Tail
- chat_app
- ime_os_spell
- ime_os_spell
- QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates
- [0.2.15] — 2026-10-03
- clippy-windows
- P0-1 — Repo layout, crate responsibilities, Build/Test/CI workflow
- [0.2.46] — 2026-10-26
- 11. Audit
- windows-arm64
- P4-9 — REVIEW (3 vòng) kết quả Agent Dict: từ điển tiếng Việt (AS-040/AS-041)
- Targets JSON — `tools/appcomptest/targets/` (WIN-061)
- [0.2.126] — 2026-12-26
- Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được
- Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath
- Báo cáo audit 3 nền tảng — TextVN v0.2.29 (HEAD `2fa6103`)
- ime_os_spell
- [0.2.50] — 2026-10-28
- Bản 0.2.16 — portable tự chữa trên Win11 24H2+ (B7) + hết ghost khi gỡ (0.2.15)
- Bản 0.2.31 — hoàn tất roadmap audit 3 nền tảng (A10, B7/B8/B9/B11/B12/B13, C1/C3/C7/C8/C9) + gate clippy-linux
- Bản 0.2.32 — rà soát toàn hệ thống sau 0.2.31 (R2-101…R2-115) + CI từng nền tảng
- Bản 0.2.4 — đăng ký không cần admin + clean composition + Ctrl+Shift single-path
- Bản 0.2.6 — chốt đăng ký TSF VI+EN, hết ghost registration
- Bản 0.2.9 — từ điển EN cá nhân + quy tắc ưu tiên + preflight 17 gate
- [0.2.54] — 2026-10-30
- PreviewPanelWindowDelegate
- style_doc.rs
- CountingAlloc
- e2e-distro-matrix
- perf-3-abs
- E246 — chữ gõ sau Enter không còn dính vào tin trước khi trình duyệt chậm / Text typed after Enter no longer joins the previous message
- P3-7 — TASKS LINUX (WBS) — Nhận việc từng task
- test-clean-target.ps1
- MsixArchive
- E248-E251-DFMEA-DRBFM.md
- [0.2.64] — 2026-11-04
- [0.2.12] — 2026-10-03
- no_secrets
- Added
- TextVN — Chỉ mục tài liệu & Giao thức Review
- [0.2.35] — 2026-10-23
- [0.2.42] — 2026-10-24
- [0.2.5] — 2026-10-02
- [0.2.92] — 2026-11-27
- E246-DFMEA-DRBFM.md
- P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist)
- Rà soát mã nguồn chuyên sâu — 2026-10-07 (v0.2.27)
- CountingAlloc
- env
- mode
- TextVN IPC v1
- scan_injection_line
- cli/build.rs
- .validate
- .compute_emoticon_suggest
- collect_md
- [0.2.63] — 2026-11-04
- BRAND-1 — Biểu tượng TextVN mờ ở bảng Trợ lý và Bảng Emoji / Faint TextVN icon on the assistant and Emoji panels
- Fnv1a
- 4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements)
- [0.2.16] — 2026-10-03
- [0.2.26] — 2026-10-05
- [0.2.49] — 2026-10-26
- Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên
- E259 — Dọn `target/` đúng với Cargo 1.100 trở lên (#523)
- DreamRsi
- StylePending
- ui-snapshot-ci.ps1
- E237.md
- Common errors khi test spike Windows (WIN-002/003) — đừng lặp lại
- CtrlShiftTap
- e93_workflow_khong_co_echo_chuyen_huong_handle_so
- [0.2.75] — 2026-11-08
- [0.2.79] — 2026-11-14
- 3. Strategy model — cách chọn cách xuất chữ
- [0.2.123] — 2026-12-23
- math_guide_examples.rs
- [0.2.55] — 2026-10-30
- [0.2.61] — 2026-11-03
- [0.2.65] — 2026-11-06
- 5. Bộ luật tiếng Việt
- Project Common Errors — Sổ lỗi chung toàn dự án
- Đối chiếu bộ gõ tham chiếu — tính năng & bug đã biết (2026-09-28)
- T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006
- P0-5 — Nền tảng thống nhất + chip ARM (Apple M · Windows on ARM · Linux aarch64)
- E209-E210.md
- [0.2.10] — 2026-10-03
- AGENTS.md — luật bắt buộc cho MỌI agent làm việc trong repo TextVN
- [0.2.8] — 2026-10-02
- [0.2.13] — 2026-10-03
- Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành
- on
- Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent
- [0.2.115] — 2026-12-08
- [0.2.69] — 2026-11-08
- Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục

## God Nodes (most connected - your core abstractions)
1. `Engine` - 236 edges
2. `TsfShared` - 138 edges
3. `SessionCommand` - 135 edges
4. `TextVNInputController` - 118 edges
5. `EngineHost` - 100 edges
6. `Commands` - 82 edges
7. `SvcManager` - 79 edges
8. `TextVNState` - 77 edges
9. `TextVNEngine` - 77 edges
10. `lc_drive` - 72 edges

## Surprising Connections (you probably didn't know these)
- `C. Trên Linux: IPC Client bỏ qua Broadcast toàn cục `app_id: "*"`` --references--> `handle_ipc_message()`  [INFERRED]
  docs/release/AUDIT_AND_PRODUCTION_ROADMAP_v0.2.19.md → adapters/linux-common/src/ipc_client.c
- `B. Trên macOS: Cấu hình `non_preedit` bị bỏ quên trong IMK` --references--> `TextVNInputController`  [INFERRED]
  docs/release/AUDIT_AND_PRODUCTION_ROADMAP_v0.2.19.md → adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift
- `C ABI `ime_session_set_context` (296364c0)` --references--> `lc_drive`  [INFERRED]
  coordination/changes/SF-16.md → adapters/linux-common/include/lc_drive.h
- `C ABI `ime_session_set_context` (296364c0)` --references--> `lc_drive`  [INFERRED]
  coordination/changes/SF-16.md → adapters/linux-common/include/lc_drive.h
- `Bản 0.2.100 — `textvn-session` điều khiển MẶC ĐỊNH trên cả 3 OS: Windows TSF (SF-17c) · session giữ mô hình chữ trước caret (SF-22) · Trợ lý trên Wayland (E124) · E123 (2026-11-30)` --references--> `lc_drive`  [INFERRED]
  docs/release/build-release-report.md → adapters/linux-common/include/lc_drive.h

## Import Cycles
- 1-file cycle: `adapters/windows-tsf/src/emoji_picker.rs -> adapters/windows-tsf/src/emoji_picker.rs`
- 1-file cycle: `tray/src/emoji_popup.rs -> tray/src/emoji_popup.rs`
- 1-file cycle: `adapters/windows-ui/src/brand.rs -> adapters/windows-ui/src/brand.rs`
- 1-file cycle: `session/src/emoji.rs -> session/src/emoji.rs`
- 1-file cycle: `tray/src/settings_dialog.rs -> tray/src/settings_dialog.rs`
- 1-file cycle: `dict/src/mmap.rs -> dict/src/mmap.rs`
- 1-file cycle: `adapters/windows-tsf/src/emoji_inline.rs -> adapters/windows-tsf/src/emoji_inline.rs`
- 1-file cycle: `dict/src/os_linux.rs -> dict/src/os_linux.rs`
- 1-file cycle: `adapters/windows-tsf/src/selection_check.rs -> adapters/windows-tsf/src/selection_check.rs`
- 1-file cycle: `adapters/windows-tsf/src/trace.rs -> adapters/windows-tsf/src/trace.rs`
- 1-file cycle: `cli/src/verify.rs -> cli/src/verify.rs`
- 2-file cycle: `core/src/transform/vowel_table.rs -> core/src/transform/vowel_table_generated.rs -> core/src/transform/vowel_table.rs`
- 2-file cycle: `dict/src/lib.rs -> dict/src/os_linux.rs -> dict/src/lib.rs`
- 2-file cycle: `dict/src/lib.rs -> dict/src/os_windows.rs -> dict/src/lib.rs`
- 2-file cycle: `ffi/src/lib.rs -> ffi/src/session_abi.rs -> ffi/src/lib.rs`
- 2-file cycle: `core/src/post/predict.rs -> core/src/post/restore_en.rs -> core/src/post/predict.rs`
- 2-file cycle: `assist/src/fix.rs -> assist/src/lib.rs -> assist/src/fix.rs`
- 3-file cycle: `dict/src/discover.rs -> dict/src/os_linux.rs -> dict/src/lib.rs -> dict/src/discover.rs`
- 3-file cycle: `adapters/windows-tsf/src/class.rs -> adapters/windows-tsf/src/tip.rs -> adapters/windows-tsf/src/edit_session.rs -> adapters/windows-tsf/src/class.rs`
- 3-file cycle: `adapters/windows-tsf/src/class.rs -> adapters/windows-tsf/src/tip.rs -> adapters/windows-tsf/src/key_event.rs -> adapters/windows-tsf/src/class.rs`

## Communities (1041 total, 111 thin omitted)

### Community 0 - "gtk_compat.h"
Cohesion: 0.14
Nodes (36): tvg_add_css_class(), tvg_add_escape_closes(), tvg_box_append(), tvg_box_append_expand(), tvg_button_set_child(), tvg_check_new(), tvg_dropdown_connect(), tvg_dropdown_get() (+28 more)

### Community 1 - "board/src/lib.rs"
Cohesion: 0.08
Nodes (18): BLOCK_SECS, BOARD_PATH, BRANCH_KEEP_MAX_SECS, G25_EPOCH, L_A, L_B, L_L1, L_L2 (+10 more)

### Community 2 - "cli/src/replay.rs"
Cohesion: 0.07
Nodes (49): action_name(), adapter_profile(), AdapterProfile, build_json(), canonical_case_rel(), caps_bits(), Case, case_without_any_expectation_is_rejected() (+41 more)

### Community 3 - "config/src/lib.rs"
Cohesion: 0.03
Nodes (91): assist_defaults_match_p4_0_section_7(), assist_full_block_parses(), ASSIST_IDLE_MS_DEFAULT, ASSIST_TRIGGER_KEYS, AssistDisplay, AssistLanguage, Auto, En (+83 more)

### Community 4 - "ImkHost"
Cohesion: 0.10
Nodes (6): ALL_STRATEGIES, ImkHost, MarkedChange, MAX_MARKED_GRAPHEMES, without_native_boundary(), ImkStrategy

### Community 5 - "abnormal_1000.rs"
Cohesion: 0.06
Nodes (26): a1000_builder_deterministic_va_id_stable(), a1000_tat_ca_case_qua_4_rao_chan(), assert_utf8(), budget_for(), build_cases(), Case, clip(), DECOMP (+18 more)

### Community 6 - "windows-hook/src/main.rs"
Cohesion: 0.07
Nodes (48): apply_assist(), apply_wait_proc(), assist_config(), assist_key(), ASSIST_ON, ASSIST_PICK_WAIT_ALT, begin_apply(), cancel_apply_wait() (+40 more)

### Community 7 - "toml.rs"
Cohesion: 0.14
Nodes (11): comment_trong_chuoi_khong_bi_cat(), Doc, hex_int_cho_bang_keycode(), parse(), parse_bang_doc_day_du(), parse_value(), SAMPLE, split_kv() (+3 more)

### Community 8 - "xtask/src/main.rs"
Cohesion: 0.12
Nodes (33): banner(), emit(), format_rust(), gen_tables(), index_of(), key_char(), KEYMAP_MAC_OUT_RUST, KEYMAP_MAC_OUT_SWIFT (+25 more)

### Community 9 - "ffi/src/lib.rs"
Cohesion: 0.02
Nodes (127): assist_view(), assist_check_finds_vietnamese_issue(), assist_check_v1_fail_open_on_empty_null_and_bad_utf16(), assist_check_v1_matches_utf8_path(), assist_check_v1_utf16_offset_is_char_not_utf16(), assist_sentence_tail_v1_caps_in_chars_and_keeps_astral(), builtin_dict(), check_kind() (+119 more)

### Community 10 - "Equatable"
Cohesion: 0.02
Nodes (91): AssistDisplay, AssistSettings, .isOn, CodingKeys, accepts, chars_saved, corrections, count (+83 more)

### Community 11 - "vowel_table_generated.rs"
Cohesion: 0.08
Nodes (25): BREVE, CIRCUMFLEX, HORN, is_marker(), REMOVE_MARKS_KEY, STROKE_DOUBLE, STROKE_KEY, TONE_KEYS (+17 more)

### Community 12 - "IdleQueue<J>"
Cohesion: 0.07
Nodes (17): Entry, Generation, IDLE_QUEUE_CAP, IdleJob, IdleQueue, IdleQueue<J>, IdleStats, Lifetime (+9 more)

### Community 13 - "cli/src/register.rs"
Cohesion: 0.05
Nodes (32): arm_w3_companion_dlls_for_acl_du_4_dll_tren_arm64(), arm_w3_select_inproc_dll_uu_tien_forwarder_tren_arm64(), CAT_DISPLAY_ATTRIBUTE_PROVIDER, CAT_IMMERSIVE, CAT_SYSTRAY, CAT_TIP_KEYBOARD, CLSID_INNER, clsid_registry_key() (+24 more)

### Community 14 - "config/src/doc.rs"
Cohesion: 0.07
Nodes (52): atomic_write(), atomic_write_guarded(), audit110_chi_ghi_khoa_doi(), audit110_mac_dinh_cong_ty_van_ap_sau_khi_luu(), BUSY_RETRY_MS, CAS_ATTEMPTS, CAS_REPAIR_ATTEMPTS, CasHooks (+44 more)

### Community 15 - "keymap.rs"
Cohesion: 0.06
Nodes (34): BACK, CAPSLOCK, CONTROL, DELETE, DOWN, END, ESCAPE, F1 (+26 more)

### Community 16 - "audit_r2_140.rs"
Cohesion: 0.11
Nodes (43): abnormal_ngoac_gach_ngang_tron_chu_khong_mat_ky_tu(), abnormal_tu_cuc_dai_va_ngoac_lien_tiep(), field(), learning(), letters(), mode_en(), opts(), r2_140_auto_restore_tat_van_khong_pha_chi_muc() (+35 more)

### Community 17 - "validate.rs"
Cohesion: 0.11
Nodes (24): is_vowel(), coda_after_nucleus_ok(), CODAS, decompose(), has_vowel(), is_valid_word(), lower(), LOWER_CAP (+16 more)

### Community 18 - "State"
Cohesion: 0.09
Nodes (7): caps(), enum_u32(), load_config(), open_emoji_browser(), Pending, run(), State

### Community 19 - "telex.rs"
Cohesion: 0.08
Nodes (20): char_idx(), circum_pair(), f(), fold(), fold_with(), fold_with_caps(), fold_with_caps_impl(), fold_with_caps_into() (+12 more)

### Community 20 - "P1-2 — HOOK ADAPTER (Windows) — Solution chi tiết"
Cohesion: 0.11
Nodes (17): 10. Mapping task (chi tiết `P1-6-TASKS.md`), 11. Failure modes, 1. Quyết định & phạm vi, 2. Kiến trúc tiến trình, 3. Hook callback — luật bất biến, 4. Focus & field detect (không trong callback), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (bug B1 — address bar/Excel) (+9 more)

### Community 21 - "charset.rs"
Cohesion: 0.13
Nodes (29): ansi_byte(), BASE_CHARS, Charset, decode_tcvn3(), decode_vni_windows(), detect(), enc(), encode() (+21 more)

### Community 22 - "restore_en.rs"
Cohesion: 0.06
Nodes (68): am_tiet_viet_that_khong_bi_restore(), canh_bao_cai_muc_mo_ho(), cap_mo_ho_giu_tien_g_viet(), chars(), complete_word(), complete_word_candidates(), complete_word_candidates_with_meta(), danh_sach_nguoi_dung_thang_moi_phong_doan() (+60 more)

### Community 23 - "P0-2 — Hợp đồng FFI v1 (nguồn sự thật duy nhất)"
Cohesion: 0.18
Nodes (10): 0. Bất biến (invariants), 1. Header (bản 1:1 với `ffi/include/textvn_ffi.h`), 2. Ngữ nghĩa `action` — adapter PHẢI làm đúng bảng này, 3. Vòng đời & thread model, 4. Mapping sang adapter preedit-vs-replace (quan trọng), 5. Mã lỗi & hành vi khi lỗi, 6. Versioning & kiểm chứng bằng CI, 7. Adapter walkthrough (Windows TSF — mẫu để adapter khác làm theo) (+2 more)

### Community 24 - "P1-1 — TSF ADAPTER (Windows) — Solution chi tiết"
Cohesion: 0.11
Nodes (17): 10. Playbook triển khai (mapping sang task — chi tiết ở `P1-6-TASKS.md`), 11. Chế độ test & chẩn đoán, 12. Failure modes & xử lý, 1. Tổng quan & quyết định, 2. Cấu trúc file (bám đúng `P0-1 §1`), 3. Vòng đời COM (lifecycle), 4. State machine của ThreadState, 5. Key flow (+9 more)

### Community 25 - "P3-1 — IBUS ADAPTER (Linux) — Solution chi tiết"
Cohesion: 0.11
Nodes (18): 10. Playbook triển khai (mapping `P3-7-TASKS.md`), 11. Chẩn đoán, 12. Failure modes, 1. Quyết định & capability, 2. Cấu trúc module & repo, 3. Vòng đời IBus, 4. State machine (giống `P1-1 §4`, preedit thay composition), 5.1 Translate `keyval` → `ime_key_v1` (SPIKE `LNX-004` — RL1) (+10 more)

### Community 26 - "converter.rs"
Cohesion: 0.08
Nodes (35): extract_text(), LatexParser, LatexParser<'a>, MathNode, MAX_DEPTH, MAX_TOKENS, nested_braces(), parse_frac() (+27 more)

### Community 27 - "engine.c"
Cohesion: 0.07
Nodes (81): adapter_hotkey_key(), candidate_clicked_inner(), clear_assist_ui(), consume_assist_ipc(), consume_global_ipc(), drive_cancel_all_timers(), drive_client_caps(), drive_end_composition() (+73 more)

### Community 28 - "P2-1 — IMK ADAPTER (macOS) — Solution chi tiết"
Cohesion: 0.11
Nodes (17): 10. Playbook triển khai (mapping `P2-6-TASKS.md`), 11. Chẩn đoán, 12. Failure modes, 1. Quyết định & capability, 2. Cấu trúc bundle & repo, 3. Vòng đời IMK, 4. State machine (giống `P1-1 §4`, marked text thay composition), 5. Key flow (+9 more)

### Community 29 - "syllables.rs"
Cohesion: 0.07
Nodes (16): CONFIDENCE_AMBIGUOUS, CONFIDENCE_UNAMBIGUOUS, confusable(), DATA, decompose(), dict(), dong_bat_thuong_khong_panic(), EXTRA (+8 more)

### Community 30 - "selection_check.rs"
Cohesion: 0.06
Nodes (26): focus_is_password_edit(), input_scopes(), read_field_signals(), ApplySelectionFixSession, ApplySelectionFixSession_Impl, cancel_pending(), chi_selection_key_khong_ctrl(), DEBOUNCE_MS (+18 more)

### Community 31 - "quality_score.rs"
Cohesion: 0.17
Nodes (27): biz_1_chon_ban_so_sanh_theo_write(), biz_1_ghi_va_doc_lai_tep_kpi(), biz_1_kpi_tut_thi_do_theo_huong_tot(), cli(), collect(), derived_display(), direction(), e151_ban_phat_hanh_thieu_anh_kpi_bi_bat() (+19 more)

### Community 32 - "P2-2 — CGEVENTTAP FALLBACK (macOS, opt-in) — Solution chi tiết"
Cohesion: 0.12
Nodes (15): 10. Task (chi tiết `P2-6-TASKS.md`), 1. Quyết định & phạm vi, 2. Kiến trúc, 3. Callback — luật bất biến (mirror `P1-2 §3`), 4. Chọn loại tap & permission (feature-detect 3 bước — `PLAN §5.1`), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (bug B1 trên app không IMK), 5.3 `ForwardAsCommit` — chỉ chèn text, không xóa (terminal qua tap — hiếm). (+7 more)

### Community 33 - "properties"
Cohesion: 0.12
Nodes (16): type, enum, properties, enum, $ref, type, maxLength, type (+8 more)

### Community 34 - "store.rs"
Cohesion: 0.07
Nodes (44): APP_ID, ARG_AUTOSTART, ARG_GUARD, ARG_INSTALL, ARG_RELAY, build_command_line(), decide_store_run_value(), guard_decision() (+36 more)

### Community 35 - "ipc/src/sandbox.rs"
Cohesion: 0.10
Nodes (26): current_user_sid_string(), full_pipe_sddl_unchanged_and_has_no_appcontainer_access(), image_is_textvn_exe(), open_tray_pipe(), open_tray_pipe_from(), path_dacl_sddl(), pipe_sddl(), PipeOpen (+18 more)

### Community 36 - "EngineHost"
Cohesion: 0.05
Nodes (10): ASSIST-IDLE-2 — Người gõ nhanh thấy gợi ý sau nửa giây / Fast typists see suggestions after half a second, EN, VI, AppliedFix, PendingFix, EngineHost, is_modifier_vk(), linux_ctrl_space() (+2 more)

### Community 37 - "windows-tsf/src/lib.rs"
Cohesion: 0.05
Nodes (39): after_request_edit_session(), d16_auto_capitalize_theo_config(), DllCanUnloadNow(), DllGetClassObject(), EditSessionResult, engine_session_sentence_tail_and_glyph_len(), EngineSession, external_edit_clears_ownership_before_next_replace() (+31 more)

### Community 38 - "lexicon.rs"
Cohesion: 0.07
Nodes (49): Discipline, ChemistryBio, ComputerScienceAi, ElectricalEmbedded, PhysicsMech, PureMath, QuantFinance, alias_index() (+41 more)

### Community 39 - "P0-4 — Test strategy · Định dạng corpus `.keys` · Replay simulator"
Cohesion: 0.15
Nodes (12): 1. 7 lớp test (chi tiết trong PLAN §4.3, bổ sung chỗ chạy), 2.1 Tổng quan, 2.2 Bảng lệnh (chính thức), 2.3 Ví dụ đầy đủ (phải chạy được ngay), 2.3b Lệnh bổ sung (bắt buộc có trong parser), 2.4 Tên phím chuẩn (case-sensitive), 2. Định dạng corpus `.keys`, 3. Simulator semantics (`cli/src/replay.rs`) — mô hình tính toán (+4 more)

### Community 40 - "properties"
Cohesion: 0.13
Nodes (15): type, $ref, $ref, matchClause, $ref, $ref, additionalProperties, minProperties (+7 more)

### Community 41 - "properties"
Cohesion: 0.05
Nodes (38): default, type, $comment, default, type, $comment, default, type (+30 more)

### Community 42 - "EmojiBrowserView"
Cohesion: 0.06
Nodes (31): [0.2.101] — 2026-11-30, [0.2.104] — 2026-12-02, [0.2.106] — 2026-12-04, [0.2.97] — 2026-11-29, [0.2.98] — 2026-11-30, Added, Added, Added (+23 more)

### Community 43 - "win_corpus_cases.rs"
Cohesion: 0.33
Nodes (9): all_cases(), CASES_PART1, CASES_PART2, CASES_PART3, CASES_PART4, CASES_PART5, CASES_PART6, CASES_PART7 (+1 more)

### Community 44 - "`ffi.v1` — TextVN engine C-ABI v1 (bản chú giải cho adapter)"
Cohesion: 0.22
Nodes (8): 1. Bất biến (P0-2 §0) — đọc trước khi viết adapter, 2. Header (nguyên văn — sinh từ `ffi/include/textvn_ffi.h`), 3. Chú giải: vòng đời chuẩn của adapter, 4. Lỗi thường gặp (rút từ bug B1–B13), 5. Khi nào phải bump `IME_ABI_VERSION`, `ffi.v1` — TextVN engine C-ABI v1 (bản chú giải cho adapter), Ghi chú P4-13 — từ điển dấu thanh dựng sẵn (2026-11-08), `ime_style_profile_persist` (R2-152)

### Community 45 - "P1-4 — UI, Config, IPC, Packaging & Release (Windows) — Solution chi tiết"
Cohesion: 0.17
Nodes (11): 10. Mapping task, 1. Tray — `TextVN.exe` (chạy 1 instance, notify icon), 2. IPC server (P0-3 §4) — chạy trong tray, 3. Settings — hộp thoại Win32 (`tray/src/settings_dialog.rs`), 4. Cài đặt — `TextVN-setup-<ver>-windows-x64.exe` (Inno Setup 6.5+, x86_64), 5. Ký số & nguồn gốc (RW3 — antivirus), 6. Watchdog & process orchestration (tray), 7. Updater — crate `textvn-updater` (lib, chạy trong `TextVN.exe`) (+3 more)

### Community 46 - "P2-4 — UI, Config, IPC, Packaging & Release (macOS) — Solution chi tiết"
Cohesion: 0.17
Nodes (11): 10. Task (chi tiết `P2-6-TASKS.md`), 1. Status menu — `TextVN.app` (LSUIElement, 1 instance), 2. IPC server (mirror `P1-4 §2`) — unix socket, 3. Settings — SwiftUI (cửa sổ 1, sidebar 6 tab — parity với `P2-0`/PLAN §2.3 M6), 4. Cài đặt & gỡ — `.pkg` (per-user, không sudo — PLAN §3.7), 5. Ký số & Gatekeeper (RM3), 6. Health & restart, 7. Updater (Ed25519 "Sparkle-style" — `PLAN §3.7`) (+3 more)

### Community 47 - "properties"
Cohesion: 0.17
Nodes (12): const, items, type, $ref, $ref, properties, appdb_version, entries (+4 more)

### Community 48 - "$defs"
Cohesion: 0.17
Nodes (12): maxLength, minLength, type, $defs, appIdentifier, fieldRole, matcher, semver (+4 more)

### Community 49 - "TextVN — Workflow & Ground Rules thống nhất cho mọi agent"
Cohesion: 0.10
Nodes (19): 10. Dọn dẹp — checklist trước khi đóng phiên / tick Done, 11. Cập nhật docs & nghiệp vụ — checklist khi "xong", 12.1 Workflow hiện có, 12.2 11 check của `repo-hygiene`, 12.3 Tham chiếu Marketplace (yêu cầu user 2026-09-27), 12.4 Workflow phát hành (`release-candidate`), 12. GitHub Actions — giữ repo sạch sau mỗi lần code, 1. Ground rules (G-IDs) — áp dụng mọi lúc (+11 more)

### Community 50 - "AGENT HANDBOOK — Quy ước làm việc cho mọi agent/contributor"
Cohesion: 0.18
Nodes (10): 1. Nguyên tắc bất di bất dịch (vi phạm = reject PR), 2. Cấu trúc thư mục & nơi đặt tài liệu, 3. Git & commit, 4. Definition of Done (DoD) cho một TASK, 5. Checklist Review (dùng cho cả 2 lượt — chi tiết hóa theo lượt), 6. Security rules khi dev & test, 7. Template ADR, 8. Thuật ngữ (giữ đúng, không dịch lung tung) (+2 more)

### Community 51 - "P1-5 — TEST PLAN (Windows) — Solution chi tiết"
Cohesion: 0.18
Nodes (10): 1. Ma trận test (test pyramid), 2. Corpus Windows — `corpus/win/` (mục tiêu ≥ 300 case), 3. App matrix (bằng chứng `PLAN §5.4` — Windows subset 20 app), 4.1 Smoke script (PR không cần app matrix), 4. UIA harness — `tools/appcomptest` (crate `textvn-appcomptest`), 5. Perf (ngưỡng — liên kết `PLAN §5.5`), 6. Release gate (cổng ra RC), 7. Manual checklist (trước RC — ai đó chạy tay, ghi kết quả vào `docs/release/rc-checklist-win.md`) (+2 more)

### Community 52 - "M1 — TSF core (tuần 3–6) — dep: WIN-002, WIN-003"
Cohesion: 0.18
Nodes (11): M1 — TSF core (tuần 3–6) — dep: WIN-002, WIN-003, WIN-010 · TIP skeleton + COM lifecycle (L), WIN-011 · Key sink + engine PASS (M), WIN-012 · ReplaceEditSession `BackspaceType` (L) — `P1-1 §6.1`, WIN-013 · Composition + preedit + display attribute (L) — `P1-1 §7`, WIN-014 · Focus/commit-before-hide + `ime_reset` (M) — `P1-1 §3/§4`, WIN-015 · Hotkey preserve: toggle EN/VN `Ctrl+Shift+Space` + mặc định app EN (M), WIN-016 · ipc_client trong TSF (M) — `P1-1 §3` (bước 5–6) (+3 more)

### Community 53 - "P2-5 — TEST PLAN (macOS) — Solution chi tiết"
Cohesion: 0.18
Nodes (10): 1. Ma trận test, 2. Corpus macOS — `corpus/mac/` (mục tiêu ≥ 300 case, định dạng `P0-4`), 3. App matrix macOS (20 app — bằng chứng `PLAN §5.4` slice mac), 4.1 Smoke (PR, không cần matrix), 4. AX harness — `tools/mac/ax-driver` (Swift executable), 5. Perf (ngưỡng — `PLAN §5.5`), 6. Release gate (RC macOS), 7. Manual checklist (trước RC — ghi `docs/release/rc-checklist-mac.md`; bản Windows: `rc-checklist-win.md`) (+2 more)

### Community 54 - "A1 — IMK core (tuần 3–6) — dep: MAC-002/003/004"
Cohesion: 0.18
Nodes (11): A1 — IMK core (tuần 3–6) — dep: MAC-002/003/004, MAC-010 · Bundle + IMKServer + controller rỗng (M), MAC-011 · handle → `ime_key` PASS (M), MAC-012 · Preedit qua marked + commit ngắn (L) — `P2-1 §6.1/§7`, MAC-013 · KeyTranslator (UCKeyTranslate) + đổi layout (M), MAC-014 · SelectionReplace `P2-1 §6.2` (L), MAC-015 · BackspaceType theo MAC-004 + RESTORE (L) — `P2-1 §6.3`, MAC-016 · Focus/commit-before-hide + reset (M) — `P2-1 §3/§4` (+3 more)

### Community 55 - "NSRange"
Cohesion: 0.05
Nodes (8): IMKTextTarget, TextCommandTarget, NSRange, CapitalizeMockTarget, AssistMockTarget, MockTextTarget, TextTargetDynamicDispatchTests, WithText

### Community 56 - "doctor.rs"
Cohesion: 0.07
Nodes (19): BUILD_GIT_SHA, build_pkzip(), BUILD_TARGET, classify_distribution(), crc32(), current_distribution(), diag110_chinh_sach_trong_goi_an_noi_dung(), format_monitors() (+11 more)

### Community 57 - "P4-10-OS-PROVIDER-SPEC.md"
Cohesion: 0.05
Nodes (40): 0. Kết luận 1 trang, 10. Phát hiện mới (đề xuất mã — **chờ chủ `P4-TASKS` cấp số**, không tự gán `Fassist-*`), 11. TL;DR cho người code, 1.1 Trait (nguồn: `assist/src/dict.rs`), 1.2 Luật tiêu thụ trait (nguồn: `assist/src/rules/spelling.rs`), 1.3 Biên FFI hiện có (nguồn: `ffi/src/lib.rs`), 1. Điểm cắm thật trong code hiện tại, 2.1 Kiểm tra **thật** crate `windows` 0.61.3 (đã grep registry cargo) (+32 more)

### Community 58 - "P3-5 — TRAY, CONFIG, IPC, PACKAGING & RELEASE (Linux) — Solution chi tiết"
Cohesion: 0.18
Nodes (10): 1. Tray — StatusNotifier/AppIndicator (`PLAN §3.6`), 2. IPC server (mirror `P1-4 §2`, `P2-4 §2`), 3. Settings — GTK4 (cửa sổ 1, sidebar 6 tab — parity `P1-4 §3`, `P2-4 §3`), 4. IPC/state/health (mirror `P2-4 §6`), 5. Cài đặt & gỡ — `.deb` (primary), 6. `textvn doctor` (bản Linux — `PLAN §5.3`), 7. Update — **không self-update** (quyết định riêng của Linux), 8. Phân phối (+2 more)

### Community 59 - "cuas.rs"
Cohesion: 0.08
Nodes (47): class_name(), committed_before(), edit_selection(), edit_text_before_caret(), EM_GETSEL, EM_GETSELTEXT, EM_REPLACESEL, EM_SETSEL (+39 more)

### Community 60 - "T1 — IBus core (tuần 3–6) — dep: LNX-002/003/004"
Cohesion: 0.18
Nodes (11): LNX-010 · Component XML + engine rỗng (M) — `P3-1 §8`, LNX-011 · process_key_event → PASS (M) — `P3-1 §5`, LNX-012 · Preedit + commit ngắn (L) — `P3-1 §6.1/§7`, LNX-013 · keymap translate + đổi layout (M) — `P3-1 §5.1`, LNX-014 · SelectionReplace (L) — `P3-1 §6.2`, LNX-015 · BackspaceType qua surrounding (L) — `P3-1 §6.3`, LNX-016 · focus/commit-before-hide + instance lifecycle (M) — `P3-1 §3/§7`, LNX-017 · Secure/password → `secure=1` (M, dep: LNX-005) (+3 more)

### Community 61 - "settings_dialog.rs"
Cohesion: 0.01
Nodes (143): about_text(), about_text_matches_every_platform(), bang_dieu_khien_moi_control_trong_khung_khong_chong(), BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_DEFPUSHBUTTON (+135 more)

### Community 62 - "Issue"
Cohesion: 0.04
Nodes (51): Dictionary, apply_auto_fixes(), chi_giu_loi_can_sua(), Fix, plan_sentence_fix(), select_non_overlapping_fixes(), SentenceFixPlan, sua_khoang_trang() (+43 more)

### Community 63 - "appdb/src/lib.rs"
Cohesion: 0.10
Nodes (25): AppDbError, DB, documented_metadata_and_match_clause_parse(), engine_version_is_supported(), EngineOwner, Entry, FieldRoles, first_matching_entry_and_role_win() (+17 more)

### Community 64 - "M4 — Tray / Settings / Packaging (tuần 11–14) — dep: WIN-016 (IPC contract đã chốt từ P0)"
Cohesion: 0.20
Nodes (10): M4 — Tray / Settings / Packaging (tuần 11–14) — dep: WIN-016 (IPC contract đã chốt từ P0), WIN-050 · Tray skeleton + menu 9 mục (M) — `P1-4 §1`, WIN-051 · IPC server + state/watch + watchdog hook (L) — `P1-4 §2/§6`, WIN-052 · Settings egui 6 tab + parity checklist (L) — `P1-4 §3`, WIN-053 · Autostart + config init + hot-reload (M), WIN-054 · Installer 2 mode + uninstall sạch (L) — `P1-4 §4`, WIN-055 · uiAccess + ký số SignPath (M) — `P1-4 §5/§7`, `P1-2 §7`, WIN-056 · Updater + rollback (L) — `P1-4 §7` (+2 more)

### Community 65 - "A0 — Spike & môi trường (tuần 1–2)"
Cohesion: 0.20
Nodes (10): A0 — Spike & môi trường (tuần 1–2), MAC-001 · Môi trường build mac (S, dep: —), MAC-002 · SPIKE: IMK tối thiểu (L, dep: MAC-001) — **chặn mọi task WS1**, MAC-003 · SPIKE: Swift ↔ Rust staticlib (L, dep: MAC-001) — **RM1**, MAC-004 · SPIKE: cơ chế xóa/phím + selection (M, dep: MAC-002) — **RM2**, MAC-005 · SPIKE: AX + TCC (M, dep: MAC-002), MAC-006 · Corpus `corpus/mac/` đầu tiên (M, dep: —, song song), MAC-007 · SPIKE: đăng ký input source + GHA GUI/TCC (M, dep: MAC-002) (+2 more)

### Community 66 - "A3 — Menu bar / Settings / Packaging (tuần 11–14)"
Cohesion: 0.20
Nodes (10): A3 — Menu bar / Settings / Packaging (tuần 11–14), MAC-050 · TextVN.app skeleton + status menu 9 mục (M) — `P2-4 §1`, MAC-051 · IPC server unix socket + watcher + health (L) — `P2-4 §2/§6`, MAC-052 · Settings SwiftUI 6 tab + parity checklist (L) — `P2-4 §3`, MAC-053 · Login item + config init + hot-reload (M), MAC-054 · `.pkg` cài/gỡ sạch (L) — `P2-4 §4`, dep: MAC-007, MAC-055 · Developer ID + hardened runtime + notarization (M, dep: MAC-008) — **RM3**, MAC-056 · Updater Ed25519 + rollback (L) — `P2-4 §7` (+2 more)

### Community 67 - "EmojiPicker"
Cohesion: 0.09
Nodes (12): outcome_code(), EmojiMru, EmojiPicker, EmojiSource, opened_custom(), PickerOutcome, Closed, Commit (+4 more)

### Community 68 - "SettingsDoc"
Cohesion: 0.11
Nodes (13): redact_config_map(), default_at(), defaults(), insert_nested(), lookup_nested(), normalize_english_words(), remove_nested(), same_kind() (+5 more)

### Community 69 - "textvn-ffi"
Cohesion: 0.33
Nodes (21): textvn-appdb, textvn-assist, textvn-bench, textvn-board, textvn-cli, textvn-config, textvn-core, textvn-dict (+13 more)

### Community 70 - "properties"
Cohesion: 0.05
Nodes (49): items, default, items, type, $comment, default, items, type (+41 more)

### Community 71 - "windows-tsf/src/compose.rs"
Cohesion: 0.03
Nodes (76): BACK, backspace_in_composition_matrix(), backspace_inside_word_refolds_and_empty_word_ends_composition(), CAPITAL, chromium_enter_mode(), ChromiumEnterMode, Delayed, Immediate (+68 more)

### Community 72 - "P1-0 — WINDOWS MASTER PLAN (Phần 1)"
Cohesion: 0.22
Nodes (8): 1. Mục tiêu phần Windows (exit condition của Phần 1), 2. Kiến trúc 3 process (đã chốt với P0-1/P0-3), 3. Workstream & file solution tương ứng, 4. Lộ trình (Windows slice của PLAN §2.6), 5. Dependency graph (thứ tự kéo việc), 6. Rủi ro & mitigation (riêng Windows), 7. Definition of Done cho PHẦN 1, P1-0 — WINDOWS MASTER PLAN (Phần 1)

### Community 73 - "tray/src/lib.rs"
Cohesion: 0.04
Nodes (49): ActivationFallback, ActivationFallbackInput, claim_debounced(), compatibility_hook_path(), copy_to_wide_buf(), CTRL_SHIFT_MARKER, CTRL_SHIFT_MARKER_DECLINED, CTRL_SHIFT_MARKER_FREED (+41 more)

### Community 74 - "M0 — Spike & nền (tuần 1–2)"
Cohesion: 0.22
Nodes (9): M0 — Spike & nền (tuần 1–2), WIN-001 · Chuẩn bị môi trường build (S, dep: —), WIN-002 · SPIKE: TSF-in-Rust (L, dep: WIN-001) — **ADR-005, chặn mọi task WS2**, WIN-003 · SPIKE: đăng ký TIP per-user (M, dep: WIN-002), WIN-004 · SPIKE: UIA latency & IsPassword (M, dep: WIN-001), WIN-005 · SPIKE: hook + GHA runner session (M, dep: WIN-001), WIN-006 · Corpus `corpus/win/` đầu tiên (M, dep: —, song song), WIN-007 · Xác nhận oracle UniKey (rủi ro carry-over từ Phần 0) (S, dep: —) (+1 more)

### Community 75 - "P2-0 — macOS MASTER PLAN (Phần 2)"
Cohesion: 0.22
Nodes (8): 1. Mục tiêu phần macOS (exit condition), 2. Kiến trúc process (nhất quán với `P1-0 §2`), 3. Workstream & file solution, 4. Lộ trình (macOS slice; tuần tính từ khi bắt đầu Phần 2), 5. Dependency graph, 6. Rủi ro & mitigation (riêng macOS), 7. Definition of Done cho PHẦN 2, P2-0 — macOS MASTER PLAN (Phần 2)

### Community 76 - "fst.rs"
Cohesion: 0.07
Nodes (30): I, Builder, BuildNode, decode_node(), decode_trans(), encode_node(), encode_trans(), fnv1a64() (+22 more)

### Community 77 - "P3-0 — LINUX MASTER PLAN (Phần 3)"
Cohesion: 0.22
Nodes (8): 1. Mục tiêu phần Linux (exit condition), 2. Kiến trúc process (nhất quán `P1-0 §2` / `P2-0 §2`), 3. Workstream & file solution, 4. Lộ trình (slice Linux; tuần tính từ khi bắt đầu Phần 3), 5. Dependency graph, 6. Rủi ro & mitigation (riêng Linux), 7. Definition of Done cho PHẦN 3, P3-0 — LINUX MASTER PLAN (Phần 3)

### Community 78 - "TextVNInputController"
Cohesion: 0.03
Nodes (47): KeyEvent, MarkedState, .graphemeCount, .isEmpty, .scalarCount, .utf16Count, TextTarget, Result (+39 more)

### Community 79 - "predict.rs"
Cohesion: 0.06
Nodes (71): adapt_capitalization(), adapt_continuation_case(), char_prefix(), compare_prefix_candidates(), complete_context_prefix_with_meta(), context1_next_words(), context2_next_words(), context_next_word_tables() (+63 more)

### Community 80 - "1. Chi tiết Giải pháp & Mã nguồn Từng Task (Turnkey Implementation Recipes)"
Cohesion: 0.05
Nodes (36): 0. Tổng quan Kiến trúc & Thứ tự Thi công (Dependency Graph), 1.1 Bài toán & Hành vi mục tiêu, 1.2 Mã nguồn cần thêm, 1. Chi tiết Giải pháp & Mã nguồn Từng Task (Turnkey Implementation Recipes), 1b. Trạng thái triển khai (2026-10-25), 2.1 Bài toán & Hành vi mục tiêu, 2.2 Quy tắc chính xác & Phát hiện từ Review 2, 2.3 Mã nguồn cần thêm trong `core/src/lib.rs` (+28 more)

### Community 81 - "M5 — Test automation & hardening (tuần 15–18, kéo dài đến RC)"
Cohesion: 0.25
Nodes (8): M5 — Test automation & hardening (tuần 15–18, kéo dài đến RC), WIN-060 · `appcomptest` harness (L) — `P1-5 §4`, WIN-061 · Targets JSON cho 12 app CI (M), WIN-062 · Perf bench + baseline (M) — `P1-5 §5`, WIN-063 · Soak 24h script (M), WIN-064 · CI jobs (M) — `P1-5 §8`, WIN-065 · Fuzz + ASan/TSan job Windows (M), WIN-066 · Security + license checklist Phần 1 (M) — Handbook §8

### Community 82 - "A4 — Test & hardening (tuần 15–18)"
Cohesion: 0.25
Nodes (8): A4 — Test & hardening (tuần 15–18), MAC-060 · AX harness `tools/mac/ax-driver` (L) — `P2-5 §4`, MAC-061 · Targets JSON 12 app (cùng format Windows) (M), MAC-062 · Perf bench + `perf/baseline-mac.json` (M) — `P2-5 §5`, MAC-063 · Soak 24h script (M), MAC-064 · CI jobs macos (M) — `P2-5 §8`, MAC-065 · Fuzz + ASan job mac (S), MAC-066 · Security + license checklist Phần 2 (M) — Handbook §8 + audit tap (P2-2 §7)

### Community 83 - "assist_tools.rs"
Cohesion: 0.05
Nodes (69): ArcDict, build_candidates_cli(), civil_date_from_epoch(), civil_from_days(), cli(), comma_join(), comma_sorted_join(), en_adjacent_words() (+61 more)

### Community 84 - "src/emoji.rs"
Cohesion: 0.12
Nodes (31): ANCHOR_CACHE_MS, CachedAnchor, CATEGORY_COUNT, e154_am_khong_co_caret_tin_cay_thi_khong_hien(), e154_bien_han_nho_caret(), e154_duong_app_tam_khong_tra_caret_dung_caret_gan_nhat(), e154_duong_caret_do_duoc_luon_thang(), e6e_browser_toan_nhom_khong_cat_36_va_dieu_huong_10_cot() (+23 more)

### Community 85 - "textvn_ffi"
Cohesion: 0.07
Nodes (4): TextVNEngineFactory, bus_disconnected(), make_component(), on_term_signal()

### Community 86 - "2. Cách lấy oracle"
Cohesion: 0.18
Nodes (10): 1. Kết quả kiểm tra môi trường Windows (WIN-007), 2. Cách lấy oracle, 3. Quy tắc chung, 4. Coverage yêu cầu & Tiến độ, Cách A (khuyến nghị cho CI/Linux): x-unikey CLI, Cách B: UniKey Windows trên VM/Desktop (Áp dụng cho WIN-007), Cách C (dự phòng): Bảng Unicode chuẩn + quy tắc chính tả tiếng Việt, Cách D (đã kiểm chứng 2026-11-27, máy dev Windows): build `ukengine` x-unikey 1.0.4 bằng MSVC (+2 more)

### Community 87 - "png.rs"
Cohesion: 0.12
Nodes (29): adler32(), bbox(), BitWriter, CL_ORDER, crc32(), crc32_update(), decode_png_rgba(), deflate_fixed() (+21 more)

### Community 88 - "textvn-common.sh"
Cohesion: 0.06
Nodes (100): put(), install.sh script, usage(), textvn-common.sh script, tv_arch_bits(), tv_as_root(), tv_check_host_libc(), tv_check_host_os() (+92 more)

### Community 89 - "art_icons.rs"
Cohesion: 0.09
Nodes (45): APP_E, APP_V, apply_rounded(), art_compose_layout_and_png_size_under_hygiene_limit(), ART_SHADOW, ART_WHITE, badge_png_valid_structure(), badge_shadow_aa_and_glyph_margin() (+37 more)

### Community 90 - "SvcManager"
Cohesion: 0.05
Nodes (25): DocError, apply_option_checkbox(), atomic_write_file(), audit110_khay_chi_ghi_muc_doi(), corrupt_config_is_backed_up_not_lost(), default_config_dir(), e230_khay_khoi_dong_khi_tep_dang_bi_giu(), effective_enabled() (+17 more)

### Community 91 - "run_install"
Cohesion: 0.16
Nodes (28): set_hkcu_string(), set_runonce_value(), write_run_value(), dispatch(), installed_dir_for(), run_install(), run_packaged_entry(), run_relay() (+20 more)

### Community 92 - "crate"
Cohesion: 0.06
Nodes (24): bat_dau_cau_thuong(), check(), is_sentence_start(), looks_like_code_or_list(), bat_cum_sai_va_giu_hoa_thuong(), check(), OFFICE_BIGRAMS, OFFICE_PHRASES (+16 more)

### Community 93 - "M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006"
Cohesion: 0.29
Nodes (7): M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006, WIN-030 · crate `field-detect` + rules R1–R10 (M) — `P1-3 §2`, WIN-031 · Cache + invalidation + budget 2ms (M), WIN-032 · `engine_owner` + override chain (M) — `P1-3 §4`, `P1-2 §6`, WIN-033 · appdb loader + Ed25519 verify (M) — `P0-3 §2.2`, WIN-034 · Preset 20 app + corpus ≥ 40 case (M) — `P1-3 §3`, WIN-035 · Settings: "thêm preset từ app đang chạy" (S, dep: WIN-052)

### Community 94 - "M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005"
Cohesion: 0.29
Nodes (7): M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005, WIN-040 · `textvn-hook.exe` skeleton + IPC + heartbeat (M) — `P1-2 §2`, WIN-041 · Callback theo `P1-2 §3` (L), WIN-042 · Inject engine 3 modes + modifier restore (L) — `P1-2 §5`, WIN-043 · Focus + UIA worker (M) — `P1-2 §4`, WIN-044 · Rule `engine_owner` phía hook (S, dep: WIN-032), WIN-045 · Game/legacy presets + blocklist (M) — `P1-2 §8`

### Community 95 - "A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006"
Cohesion: 0.29
Nodes (7): A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006, MAC-030 · FieldDetect rules R1–R10 + mock tests (M) — `P2-3 §2`, MAC-031 · Cache + AXObserver + budget (M), MAC-032 · Preset 20 app + corpus ≥ 40 case (M) — `P2-3 §3`, MAC-033 · Appdb loader + Ed25519 (S) — dùng `textvn-appdb`, không viết lại, MAC-034 · Override chain `P2-3 §4` (path mac) (M), MAC-035 · Settings "thêm app đang chạy" (S, dep: MAC-052)

### Community 96 - "TsfShared"
Cohesion: 0.04
Nodes (76): anchor_for(), FixPlan, ActiveAssist, apply_assist_index(), apply_assist_suggestion(), apply_assist_undo(), apply_display_attribute(), apply_plan_inner() (+68 more)

### Community 97 - "config.rs"
Cohesion: 0.08
Nodes (26): combo_signature(), ConfigError, DuplicateTrigger, InvalidLeader, InvalidTimeout, InvalidTrigger, ProtectedHotkeyConflict, custom_output_strips_backslash() (+18 more)

### Community 98 - "lc_drive"
Cohesion: 0.05
Nodes (96): lc_drive, cfg_ctime_ns, cfg_ino, cfg_mtime_ns, cfg_seen, cfg_size, ctx_after, ctx_before (+88 more)

### Community 99 - "P3-REVIEW-LOG — Phần 3 (Linux)"
Cohesion: 0.22
Nodes (8): Code Review Round 1 — Đúng & Đủ (Mã nguồn C/C++), Code Review Round 2 — Nhất quán & Sẵn sàng (Mã nguồn & Kiểm thử), Kiểm chứng sau fix (Review 2 cuối), Kết quả tổng, P3-REVIEW-LOG — Phần 3 (Linux), Review 1 — Đúng & Đủ, Review 2 — Nhất quán & Sẵn sàng, Rủi ro còn mở của Phần 3 (theo dõi, không phải finding)

### Community 100 - "Chi tiết từng mục"
Cohesion: 0.13
Nodes (14): #10 — SendInput đến app elevated (UIPI), #1 — `CoCreateInstance` trong DLL, #2 — `ITfKeystrokeMgr::AdviseKeyEventSink`, #3 — `GetStart` / `GetSelection` (+ finding), #4 — `StartComposition` → `SetText` → `EndComposition`, #5 — Bảng `OnTestKeyDown` vs `OnKeyDown`, #6 — Đăng ký scope=user không admin, #7 — Win+Space + `ActivateProfile` (+6 more)

### Community 101 - "render.rs"
Cohesion: 0.06
Nodes (16): Dib, draw_tile(), e210_dung_o_emoji_mau_nen_trong_suot(), PIXEL_FORMAT, PoolShared, PoolState, software_dc_target(), TEXT (+8 more)

### Community 102 - "document_abi.rs"
Cohesion: 0.08
Nodes (29): borrow_utf8(), IME_DOC_FLAG_AUTO_CAPITALIZE, IME_DOC_FLAG_FRAGMENT_START, IME_DOC_FLAG_INCLUDE_SUGGESTIONS, IME_DOC_STATUS_OK, IME_DOC_STATUS_TOO_LONG, IME_DOCUMENT_ABI_VERSION, ime_document_check_v1_impl() (+21 more)

### Community 103 - "env.md — Môi trường build Windows (WIN-001)"
Cohesion: 0.33
Nodes (5): 1. Build host (máy dev), 2. Tools DoD (Handbook §4 mục 4), 3. Bằng chứng acceptance (WIN-001), 4. Gap & việc cần khi lên milestone liên quan, env.md — Môi trường build Windows (WIN-001)

### Community 104 - "A2b — EventTap opt-in (tuần 8–11, song song) — dep: MAC-009"
Cohesion: 0.33
Nodes (6): A2b — EventTap opt-in (tuần 8–11, song song) — dep: MAC-009, MAC-040 · Tap thread skeleton + owner check (M) — `P2-2 §2/§3`, MAC-041 · Callback + self-disable (M) — `P2-2 §3`, MAC-042 · Inject §5 (3 modes + marker + restore) (L), MAC-043 · Permission UX + revocation poll (M) — `P2-2 §4`, MAC-044 · Rule owner `imk|tap` + IPC sync (S, dep: MAC-034)

### Community 105 - "properties"
Cohesion: 0.05
Nodes (40): $comment, default, type, $comment, default, maximum, minimum, type (+32 more)

### Community 107 - "EN"
Cohesion: 0.06
Nodes (33): AssistPolicy, UndoKey, clear, keep, undo, Item 5 — one `assist.per_app` rule for 3 OSes (E108), Mục 5 — `assist.per_app` một luật cho 3 OS (E108), EN (+25 more)

### Community 108 - "when"
Cohesion: 0.33
Nodes (6): oneOf, field_role, when, additionalProperties, properties, type

### Community 109 - "P1 — REVIEW LOG (Phần 1: Windows)"
Cohesion: 0.40
Nodes (4): Cross-check checklist (Review 2) — kết quả, P1 — REVIEW LOG (Phần 1: Windows), REVIEW 1 — *Đúng & Đủ* (2026-09-27), REVIEW 2 — *Nhất quán & Sẵn sàng* (2026-09-27)

### Community 110 - "EmojiBrowserModel"
Cohesion: 0.04
Nodes (35): EmojiBrowserModel, EmojiBrowserView, .body, Item, ActiveAlert, about, autostartFailed, clearLearned (+27 more)

### Community 111 - "entry"
Cohesion: 0.50
Nodes (4): entry, additionalProperties, required, type

### Community 112 - "id"
Cohesion: 0.50
Nodes (4): maxLength, minLength, type, id

### Community 113 - "article_an.rs"
Cohesion: 0.10
Nodes (14): A_DESPITE_VOWEL_LETTER, an_despite_consonant_letter(), bat_a_an_sai(), BOTH_OK, check(), en_issues(), expected_article(), NON_NOUN_FOLLOWERS (+6 more)

### Community 114 - "windows-tsf/src/ui_strings_generated.rs"
Cohesion: 0.01
Nodes (349): ABOUT_DETAILS, ABOUT_TAGLINE, ALREADY_RUNNING_BODY_WIN, ALREADY_RUNNING_TITLE_WIN, ASSIST_AUTO_FIX_VALUES, ASSIST_AUTOFIXED_SENTENCE_WIN, ASSIST_AUTOFIXED_WIN, ASSIST_IDLE_MS_DEFAULT (+341 more)

### Community 115 - "AffixRules"
Cohesion: 0.12
Nodes (10): AffixEntry, AffixRules, damerau_osa(), FlagMode, HunspellDict, MAX_DICT_FILE_BYTES, MAX_SUGGEST_SCAN, MAX_WORDS (+2 more)

### Community 116 - "settings.rs"
Cohesion: 0.16
Nodes (32): assist_nested_paths_round_trip(), c(), c_api_round_trip(), cstr(), doc_err(), english_words_text_round_trip(), HEADER, ime_settings (+24 more)

### Community 119 - "office_productivity.rs"
Cohesion: 0.13
Nodes (12): apply_outcome(), hd_cty_macros(), key_for_char(), office_auto_capitalize_across_sentences_and_newlines(), office_backspace_mid_word_and_continue_typing(), office_bilingual_sentences_auto_restore_cleanly(), office_custom_english_words_and_escape_restore(), office_legacy_charsets_keep_sentence_tail_and_glyph_len_synced() (+4 more)

### Community 120 - "hook_rules.rs"
Cohesion: 0.05
Nodes (51): hook_watchdog_proc(), e231_chi_o_edit_that_pnb(), bs(), dead_key_step(), DeadKeyStep, Normal, PassRaw, e220_danh_sach_goi_y_noi_khong_phai_doi_o() (+43 more)

### Community 121 - "style_profile.rs"
Cohesion: 0.14
Nodes (17): c(), correction_for_linear(), CorrectionLookup, MAX_CORRECTIONS, MAX_ENTRY_CHARS, MAX_TOTAL_BYTES, MAX_WORDS, p7_bytes_cap_16kb() (+9 more)

### Community 122 - "hotkey.rs"
Cohesion: 0.14
Nodes (15): CTRL_SHIFT, current(), free_ctrl_shift(), freed_configuration_leaves_other_hotkeys_alone(), hk(), language_hotkey_on_ctrl_shift_is_freed_too(), NOT_ASSIGNED, read() (+7 more)

### Community 123 - "session_abi.rs"
Cohesion: 0.03
Nodes (131): IME_ERR_ABI, IME_ERR_CONFIG, IME_ERR_INTERNAL, IME_ERR_INVALID_ARG, IME_OK, ime_session_emoji_ghost_hint(), ime_session_emoji_picker_committed_len(), ime_session_emoticon_suggest_len() (+123 more)

### Community 124 - "ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015)"
Cohesion: 0.06
Nodes (29): ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015), English, English — E89 CONCLUSION (2026-11-28, run cb28db20 — decisive dump), English — E89 PROBE BUGFIX (2026-11-28, run 504960ff), English — E89 round 2 (2026-11-28, CI run 46111640219), English — E89 round 3 (2026-11-28, CI run 46113896660), English — Post-review fix (E89, 2026-11-28), Kiểm chứng (+21 more)

### Community 128 - "loop4_no_clone_zero_alloc.rs"
Cohesion: 0.16
Nodes (14): debug_engine_clone_count(), full_profile(), Guard, key_down(), loop4_pure_peek_matches_real_tab_100_percent(), loop4_zero_engine_clones_on_peek_and_chain(), loop5_engine_new_does_not_prealloc_hot_buffers(), loop5_recycle_khong_doi_ket_qua() (+6 more)

### Community 129 - "Attribution dữ liệu Tatoeba (CC BY 2.0 FR)"
Cohesion: 0.17
Nodes (12): 1. Bản attribution ngắn (để dán vào README / CHANGELOG / gói phát hành), 2. Nguồn dữ liệu, 3. Vì sao attribution là bắt buộc, 4.1. File **CÓ** dữ liệu Tatoeba ⇒ license `LicenseRef-Tatoeba` (CC BY 2.0 FR), 4.2. File corpus **KHÔNG** lấy từ Tatoeba ⇒ giữ `GPL-3.0-or-later`, 4. File nào trong repo chứa dữ liệu Tatoeba, 5. Thay đổi đã làm với dữ liệu (CC BY yêu cầu phải nêu "đã sửa"), 6. Phạm vi sử dụng (+4 more)

### Community 130 - "gen_emoji.rs"
Cohesion: 0.14
Nodes (23): ALIAS_KW, category_of(), EXTRA, first_keyword_slug(), fit_words(), fold(), gen_catalog(), gen_emoticons() (+15 more)

### Community 131 - "_"
Cohesion: 0.05
Nodes (36): clamp_to_monitor(), ClickCallback, D2dResources, do_bang_emoji_tsf(), e210_dung_san_trang_dau_moi_nhom(), EmojiItem, EmojiPicker, EmojiPickerState (+28 more)

### Community 132 - "method/mod.rs"
Cohesion: 0.12
Nodes (24): base_keys(), DROP_SETS_MAX, f(), finish(), fold(), fold_caps(), fold_caps_into(), fold_effective_caps() (+16 more)

### Community 133 - "Antivirus false positive (RW3) — Kaspersky flag build production"
Cohesion: 0.12
Nodes (17): 10. Sự cố 2026-10-11 — Kaspersky cách ly bản cài từ Microsoft Store (MSIX 1.2.29.0), 1. Sự việc, 2. Bang trigger — đã xác minh trên code/installer, 3. SHA256 artifacts hiện tại (dùng cho AV-1 submit), 4.1. Các phương án đã cân nhắc và lý do KHÔNG làm, 4. Ke hoach xu ly (task), 5. Runbook submit Kaspersky (AV-1), 6. Ke hoach ky so (AV-2) — theo P1-4 §5 (+9 more)

### Community 134 - "with"
Cohesion: 0.05
Nodes (57): name, runs-on, steps, timeout-minutes, name, runs-on, steps, timeout-minutes (+49 more)

### Community 135 - "win_tools.rs"
Cohesion: 0.08
Nodes (26): arm_w2_pe_is_arm64x_phan_biet_arm64x_voi_arm64_thuong_va_x64(), build_synthetic_arm64x_pe(), check_pe_imports_cli(), EXPECTED_DISPLAY_NAME, EXPECTED_PUBLISHER, EXPECTED_PUBLISHER_DISPLAY, is_crt_runtime_dll(), is_forbidden_eager_graphics_dll() (+18 more)

### Community 136 - "e233_focus_back_pnb.rs"
Cohesion: 0.67
Nodes (8): after_focus_back(), e233_di_qua_o_tam_cua_ibus(), e233_khong_ap_dung(), e233_session_moi_nhan_lai_moc_enter(), feed(), focus(), session(), text()

### Community 138 - "store_win.rs"
Cohesion: 0.04
Nodes (33): apps_folder_target(), LaunchMode, Autostart, GuardOnly, Normal, stage_json_roundtrip_and_validation(), StageInfo, cmd_exe_path() (+25 more)

### Community 139 - "ime_session_event"
Cohesion: 0.20
Nodes (10): ime_session_event, abi_version, arg, ch, kind, mods, now_ms, text (+2 more)

### Community 140 - "tray/src/assist.rs"
Cohesion: 0.12
Nodes (19): clean_sentence_is_silent(), decide(), enabled(), issue(), kill_switch_off_wins_over_everything(), LAST_ASSIST_TOAST_MS, long_message_is_truncated_by_chars(), notify_report() (+11 more)

### Community 142 - "guids.rs"
Cohesion: 0.27
Nodes (11): CLSID_TEXTVN_TIP, DISPATTR_TEXTVN, GUID_PRESERVED_ALT1, GUID_PRESERVED_ALT2, GUID_PRESERVED_ALT3, GUID_PRESERVED_EMOJI, GUID_PRESERVED_MATH_MODE, GUID_PRESERVED_TOGGLE (+3 more)

### Community 143 - "uia_spike.ps1"
Cohesion: 0.60
Nodes (3): Log(), Measure-It(), Test-Target()

### Community 144 - "Ctx"
Cohesion: 0.05
Nodes (48): NoDictionary, check_confusions(), check_pronoun(), check_redundant_mix(), COMPARATIVES, COPULAS, in_quotes_span(), kinds() (+40 more)

### Community 145 - "settings_window.c"
Cohesion: 0.14
Nodes (30): tv_ui_fmt(), tvg_window_destroy(), apply_policy_locks(), diag_export_thread(), find_textvn_cli_path(), finish_diag_export_idle(), is_settings_file(), on_about() (+22 more)

### Community 147 - "session_lock.rs"
Cohesion: 0.09
Nodes (22): Action, e169_chon_lai_dung_ho_so_vi_hoac_en(), e169_hai_vong_khoa_doc_lap(), e169_khoa_roi_mo_khoa_chon_lai_textvn(), e169_khoa_roi_ngat_ket_noi_chi_hoi_mot_lan(), e169_khong_ep_textvn_khi_truoc_do_dung_ban_phim_khac(), e169_mo_khoa_khi_chua_tung_khoa_khong_lam_gi(), e169_ngat_roi_ket_noi_lai_cung_chon_lai() (+14 more)

### Community 149 - "autostart.rs"
Cohesion: 0.10
Nodes (36): APP_RUN_VALUE_NAME, autostart_command(), autostart_disabled_by_user(), AUTOSTART_DISABLED_MARKER, autostart_disabled_marker_path(), autostart_effective(), autostart_effective_honours_per_user_disable_of_machine_entry(), autostart_owner_check_matches_only_that_folder() (+28 more)

### Community 150 - "U-9b — chữ chỉ có ở một hệ điều hành → `data/ui/strings.toml` (hậu tố `_win` / `_mac`)"
Cohesion: 0.33
Nodes (5): Lô A — thông báo "Cài & bật TSF" (Windows, `tray/src/settings_dialog.rs`), Lô B — hộp thông báo khay, kênh Microsoft Store (Windows), Lô C — trợ lý, Math, nhắc cập nhật, hộp gỡ cài đặt (Windows), Lô D — Linux (GTK4 + GTK3, bảng emoji) và macOS (menu bar, gỡ cài đặt, quyền, xem trước tài liệu), U-9b — chữ chỉ có ở một hệ điều hành → `data/ui/strings.toml` (hậu tố `_win` / `_mac`)

### Community 151 - "Changelog"
Cohesion: 0.02
Nodes (91): [0.2.11] — 2026-10-03, [0.2.17] — 2026-10-03, [0.2.18] — 2026-10-03, [0.2.19] — 2026-10-04, [0.2.1] — 2026-09-30, [0.2.20] — 2026-10-04, [0.2.21] — 2026-10-04, [0.2.22] — 2026-10-04 (+83 more)

### Community 153 - "tray/src/main.rs"
Cohesion: 0.07
Nodes (48): PHỤ LỤC — Trạng thái xử lý từng phát hiện (cập nhật 2026-10-09, sau v0.2.27 + vòng rà soát 2), apply_ctrl_shift_default_once(), ask_and_register_machine(), can_elevate(), check_status(), effective_tsf_dll(), elevated_register_succeeded(), ensure_hook_running() (+40 more)

### Community 154 - "menu.rs"
Cohesion: 0.08
Nodes (24): add_radio_menu_item(), EMOJI_MENU_LABEL, ID_CURRENT_APP_TOGGLE, ID_DIACRITIC_NEW, ID_DIACRITIC_OLD, ID_EXIT, ID_EXPORT_DIAG, ID_HEALTH_STATUS (+16 more)

### Community 155 - "SessionCutoverTests"
Cohesion: 0.06
Nodes (17): KeyTranslator, SessionCutoverTests, ShadowDoc, .text, EMOJI-6a — Bảng gợi ý emoji inline khi gõ `:` (P0-11 §1), EN, VI, EN (+9 more)

### Community 156 - "IpcServer"
Cohesion: 0.08
Nodes (14): client_app_id(), ClientSink, connected_client_pid(), FrameBudget, IpcServer, PipeFrame, PipeHandle, PipeReader (+6 more)

### Community 157 - "ipc_client.c"
Cohesion: 0.07
Nodes (51): client_disconnect(), get_time_ms(), handle_ipc_message(), ipc_debug_enabled(), lc_ipc_client_check_config_reload(), lc_ipc_client_free(), lc_ipc_client_get_app_override(), lc_ipc_client_get_assist_override() (+43 more)

### Community 158 - "P4-4 — Tận dụng năng lực check ngôn ngữ **có sẵn của OS/app** (OS-first) — nghiên cứu & thiết kế"
Cohesion: 0.18
Nodes (10): 0. Kết luận 1 dòng, 1. API có sẵn — đã verify (2026-10-21), 2. So sánh "OS-first" vs "tự mang từ điển", 3. Kiến trúc provider (đề xuất), 4. Quyết định mới (bổ sung D32–D37), 5. Finding mới (Fassist-67..72) — rút ra từ nghiên cứu này, 6. Tác động lộ trình, 7. Rủi ro mới (+2 more)

### Community 159 - "os_macos.rs"
Cohesion: 0.08
Nodes (18): MAX_SUGGEST_RESULTS, ObjcObject, ObjcSelector, PROBE_TIMEOUT, SEL_AVAILABLE_LANGUAGES, SEL_CHECK_SPELLING, SEL_CLOSE_DOC, SEL_COUNT (+10 more)

### Community 160 - "Diagnostics"
Cohesion: 0.04
Nodes (43): AppInfo, .aboutMessage, .aboutTitle, HelpWindowTests, Diagnostics, .crashCount, [0.2.2] — 2026-09-30, [0.2.31] — 2026-10-11 (+35 more)

### Community 162 - "mmap.rs"
Cohesion: 0.09
Nodes (19): CreateFileMappingW(), CreateFileW(), FILE_ATTRIBUTE_NORMAL, file_len(), FILE_MAP_READ, FILE_SHARE_READ, GENERIC_READ, INVALID_HANDLE_VALUE (+11 more)

### Community 163 - "developer-guide.md"
Cohesion: 0.13
Nodes (8): English, Enterprise deployment, Built-in suggestion data, Chất lượng đo được, Dữ liệu gợi ý có sẵn, English, Numbers for each release, Số liệu theo từng bản

### Community 164 - "package_bootstrap.rs"
Cohesion: 0.36
Nodes (10): cleanup_old_backups(), copy_dir_recursive(), copy_overwrite(), stage_package_payload(), stage_payload_copy_du_file_va_dir(), stage_payload_fallback_ten_build_va_ghi_de_khi_stage_lai(), stage_version_dir(), stage_version_dir_is_atomic_and_idempotent() (+2 more)

### Community 165 - "win32-uia.lib.ps1"
Cohesion: 0.36
Nodes (4): Find-UiAElementByLocator(), Get-UiAControlType(), Initialize-TextVNUiA(), New-UiACond()

### Community 167 - "engine.cpp"
Cohesion: 0.03
Nodes (86): lc_selection_slice(), utf8_char_len(), lc_edit_batch_begin(), clearPreeditNow(), TextVNEngine::consumeAssistIpc(), TextVNState::TextVNState(), deleteSelectionRange(), DriveAssistCandidate (+78 more)

### Community 168 - "_"
Cohesion: 0.06
Nodes (54): _, e174_browser_reopen_after_pick_preserves_state_and_allows_second_pick(), e6e_browser_layout_va_entry_detail(), entry_detail_glyph_hop_le_tra_shortcode(), entry_detail_null_glyph_khong_ub_va_tra_ok_rong(), guarded(), ime_emoji_detail_v1, ime_emoji_entry_detail_impl() (+46 more)

### Community 170 - "click_away.rs"
Cohesion: 0.05
Nodes (27): Anchor, cancel_composition(), CancelSession, CancelSession_Impl, capture(), CaretWatch, e231_vi_tri_con_tro_sau_khi_tra_tu_ve_cho_cu_pnb(), EM_GETFIRSTVISIBLELINE (+19 more)

### Community 171 - "DocumentPreview"
Cohesion: 0.08
Nodes (19): DocumentReport, DocumentStatus, apply_checked_with_mask(), ApplyPreviewError, ApplyPreviewResult, document_apply_safe(), document_check(), document_check_with() (+11 more)

### Community 172 - "verify_targets.ps1"
Cohesion: 0.38
Nodes (10): Expand-Path(), Find-AppWindow(), Get-AppVersion(), Get-FixtureUri(), Get-ProcNameOfHwnd(), Get-ResolvedArgs(), New-ProfileDir(), Resolve-CommandPath() (+2 more)

### Community 173 - "verify.rs"
Cohesion: 0.11
Nodes (30): abi_constants(), abi_exports(), abi_structs(), default_header(), define_boc_comment_va_bo_guard(), export_dao_thu_tu_bi_phat_hien(), export_giu_thu_tu_bo_type_va_chiu_xuong_dong(), export_rust_dung_thu_tu_header_that() (+22 more)

### Community 174 - "Performance Audit — TextVN Windows Platform"
Cohesion: 0.11
Nodes (17): 1. Non-Functional Requirements (NFR), 2. Phân tích hot path, 2a. WH_KEYBOARD_LL Hook Callback, 2b. TSF Key Event Sink, 2c. IPC Named Pipe, 3. CPU Usage Analysis, 4. Memory Footprint, 5. Startup Time Budget (+9 more)

### Community 175 - "gen_ui.rs"
Cohesion: 0.07
Nodes (51): C_FMT_HELPER, camel(), check_snake_id(), check_text(), e99_gate_bat_bieu_tuong_ngan_o_linux_common_va_imk(), hand_copies(), HAND_WRITTEN, header() (+43 more)

### Community 176 - "dpkg"
Cohesion: 0.06
Nodes (33): container, name, runs-on, steps, strategy, timeout-minutes, env, CARGO_HTTP_TIMEOUT (+25 more)

### Community 177 - "P4-12 — Recall trên **văn bản thật** (bộ nhớ có nhãn) + FPR"
Cohesion: 0.14
Nodes (14): 10. Cập nhật 2026-10-23 — nâng recall `diacritic_typo` (đóng **D19**), 11. Cập nhật 2026-10-23 (vòng 23 — audit "như Grammarly"): FPR → 0 %, 1.1 Recall theo loại lỗi, 1.2 FPR theo loại (5 câu sạch bị gắn cờ trong mẫu), 1. Kết quả (số thật, chạy 2026-10-21), 3.1 `corpus/assist/vi_real_errors.ass` — 49 câu, 3.2 `corpus/assist/vi_real_clean.ass` — 981 câu, 3. File dữ liệu (+6 more)

### Community 178 - "spelling.rs"
Cohesion: 0.22
Nodes (13): check(), check_text(), FakeDictionary, match_case(), MAX_SUGGESTIONS, MIN_WORD_CHARS, ngan_sach_suggest_het_thi_tu_la_van_duoc_bao_khong_kem_goi_y(), no_dictionary_khong_bao_gi() (+5 more)

### Community 179 - "src/pipeline.rs"
Cohesion: 0.10
Nodes (19): DOC_MAX_BYTES, DocModel, e238_ung_dung_con_cham_pnb(), Echo, ECHO_BYTES, EchoState, Enter, Sent (+11 more)

### Community 180 - "tray.rs"
Cohesion: 0.12
Nodes (13): handshake(), Stamp, STATE_KEY_ASSIST, STATE_KEY_VI, state_map(), tmp(), TraySync, wl2_bat_tay_ba_frame_giai_ma_duoc() (+5 more)

### Community 181 - "build-release.ps1"
Cohesion: 0.31
Nodes (6): Assert-PeMachine(), Copy-DllAllowLocked(), Sign-TextVNFile(), Write-Fail(), Write-Ok(), Write-Warn()

### Community 182 - "AppDelegate"
Cohesion: 0.03
Nodes (25): AppDelegate, .frontAppEnabled, .isVietnameseMode, .vietnameseModeEnabled, UninstallOutcome, cancelled, failed, succeeded (+17 more)

### Community 183 - "Path"
Cohesion: 0.14
Nodes (29): append_log_line(), companion_dlls_for_acl(), copy_dlls_to_program_files(), e184_portable_copy_paths(), files_identical(), host_is_arm64(), is_portable_copy_path(), is_portable_copy_root() (+21 more)

### Community 184 - "P4-1 — Đánh giá Harper (Automattic/harper) + chọn engine ngữ pháp cho TextVN"
Cohesion: 0.10
Nodes (19): 0. Quyết định (TL;DR), 10. Liên kết, 1. Harper là gì — facts (đã xác minh, không suy đoán), 2. Kiến trúc `harper-core` (master, 2026-10-20) — bản đồ module, 3. Khoảng cách tiếng Việt — bảng "mượn được gì", 4.1 PO (Product Owner), 4.2 BA (Business Analyst), 4.3 SA (Solution Architect) (+11 more)

### Community 185 - "fake_app_pnb.rs"
Cohesion: 0.20
Nodes (20): App, autocorrect(), BACK, BEFORE, config(), dung_go_lau_thi_im_han(), e249_cau_hinh_moi_co_hieu_luc_tu_tu_ke_tiep(), e249_nap_lai_cau_hinh_o_moi_vi_tri_khong_doi_chu() (+12 more)

### Community 186 - "P3-3 — X11 FALLBACK (Linux, opt-in) — Solution chi tiết"
Cohesion: 0.11
Nodes (17): 10. Task (chi tiết `P3-7-TASKS.md`), 1. Quyết định & phạm vi, 2. Kiến trúc, 3. Bắt phím & callback (mirror `P1-2 §3`, `P2-2 §3`), 4. Feature detect (mirror `PLAN §5.3` — weak detection), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (B1 — app không qua framework), 5.3 `ForwardAsCommit` — chèn không xóa (terminal X11 hiếm khi cần). (+9 more)

### Community 188 - "session/src/assist.rs"
Cohesion: 0.04
Nodes (67): AssistMode, Autocorrect, Highlight, Off, ime_assist_live_key_impl(), assist_trigger(), AssistTrigger, None (+59 more)

### Community 189 - ".flagsChanged"
Cohesion: 0.05
Nodes (37): KeyMapMacGenerated, MacModifierTap, Outcome, ctrlTap, none, toggle, EN, LOOP-5c — 0 cấp phát khi học hồ sơ kiểu gõ + phía engine của session / Zero allocations for style learning + the engine side of the session (+29 more)

### Community 190 - "hygiene.rs"
Cohesion: 0.05
Nodes (9): APT_MAX_TIMEOUT_S, BANNED_APIS, CARGO_MIN_NET_RETRY, INJECTION_CODE_SUFFIXES, MS_DROP, OK, PYTHON_EXTS, SECRET_EXTS (+1 more)

### Community 191 - "valid_style_entry"
Cohesion: 0.50
Nodes (4): chars_into(), plausible_ascii_word(), valid_style_entry(), valid_style_text()

### Community 192 - "IpcServerAssistTests"
Cohesion: 0.15
Nodes (3): IpcServerAssistTests, ack, pong

### Community 193 - "P3-2 — FCITX5 ADDON (Linux) — Solution chi tiết"
Cohesion: 0.17
Nodes (11): 10. Failure modes, 1. Quyết định & capability, 2. Cấu trúc module, 3. Vòng đời, 4. Key flow, 5. `apply_replace` (đối chiếu `P3-1 §6` — cùng semantics, API khác), 6. Link FFI từ C++ (RL10 — spike `LNX-003`), 7. Tương thích 2 adapter song song (điều phối IBus + Fcitx5) (+3 more)

### Community 194 - ".strategy"
Cohesion: 0.05
Nodes (40): Key, OutputStrategy, backspaceType, forwardAsCommit, passthrough, preedit, selectionReplace, StrategyResolver (+32 more)

### Community 195 - "windows-tsf/src/assist.rs"
Cohesion: 0.04
Nodes (68): a2_double_space_va_space_after_punct_sua_dung(), a2_lap_tu_xoa_dung_lan_lap(), acceptance_dod_scenarios_1_to_7(), all_issue_views_giu_du_hon_3_loi_cho_mode2_va_fix_all(), apply_document_selection_fix_all(), apply_document_selection_single(), AssistCheck, AssistUndoState (+60 more)

### Community 196 - "loop5d_alloc.rs"
Cohesion: 0.25
Nodes (12): Guard, loop5d_event_into_parity_and_pool_bounds(), loop5d_linux_and_tsf_steady_zero_allocs(), loop5d_noi_cap_phat(), loop5d_so_do_hien_tai(), measure(), SENTENCE, session() (+4 more)

### Community 197 - "imk_abi.rs"
Cohesion: 0.05
Nodes (65): borrow_utf8(), IME_IMK_ABI_VERSION, IME_IMK_ARENA, IME_IMK_AT_CARET, IME_IMK_AT_MARKED_RANGE, IME_IMK_AT_SELECTION, IME_IMK_COMMIT, ime_imk_input_v1 (+57 more)

### Community 198 - "cli/src/main.rs"
Cohesion: 0.10
Nodes (17): abi_sizes(), cmd_check_dlopen(), cmd_config(), cmd_doctor(), cmd_register(), cmd_replay(), cmd_sizes(), cmd_unregister() (+9 more)

### Community 199 - "policy.rs"
Cohesion: 0.13
Nodes (27): Config, apply_policy(), check_machine_policy(), collect_paths(), default_config_with_policy(), display_json(), effective_config(), effective_from_config() (+19 more)

### Community 200 - "Đóng góp cho TextVN"
Cohesion: 0.11
Nodes (19): 1. Fork & Clone, 2. Tạo branch, 3. Phát triển, 4. Commit message, 5. Pull Request, 6. Phát hành version mới, Cách báo lỗi, Cấu trúc dự án & ownership (+11 more)

### Community 201 - "ui_literals.rs"
Cohesion: 0.15
Nodes (20): audit110_banh_coc_chi_duoc_giam(), audit110_repo_khong_tang(), BASELINE, collect_files(), compare(), count_vi_literals(), cross_os_duplicates(), current() (+12 more)

### Community 202 - "dict/src/lib.rs"
Cohesion: 0.11
Nodes (21): checksum_phat_hien_hong_data(), data_assist(), dic_dau_cu_chua_hoa_khong_chua_hoa_moi(), dic_dau_moi_chua_hoa_moi_khong_chua_hoa_cu(), dic_for_each_final_tra_tat_ca_tu(), dic_vi_dau_cu_khong_chua_tu_khong_co_trong_file(), dic_vi_dau_cu_phat_hien_tat_ca_tu(), dic_vi_dau_moi_khac_vi_dau_cu() (+13 more)

### Community 203 - "compose.c"
Cohesion: 0.04
Nodes (85): lc_config_state, allow_macro_when_vi_off, assist_auto_fix, assist_idle_ms, assist_mode, auto_capitalize, ctime_ns, ino (+77 more)

### Community 204 - "macro_text.rs"
Cohesion: 0.10
Nodes (16): blank_comment_and_crlf_lines_are_ignored(), entry(), error_codes_are_distinct_and_messages_non_empty(), escape(), EXPAND_MAX, format(), MacroLineError, MacroLineErrorKind (+8 more)

### Community 205 - "assist/src/document.rs"
Cohesion: 0.10
Nodes (29): build_edit(), check_document(), check_prose_slice(), CHUNK_SOFT_MAX_CHARS, DOCUMENT_MAX_CHARS, DocumentEdit, DocumentOptions, dummy_edit() (+21 more)

### Community 206 - "enabled"
Cohesion: 0.13
Nodes (15): $comment, default, type, $comment, default, type, emoji_inline, enabled (+7 more)

### Community 207 - "Session"
Cohesion: 0.06
Nodes (8): Caps, KeyContext, Session, e227_con_tro_quay_ve_o_vua_enter_pnb(), FOCUS_RETURN_AFTER_ENTER_MS, LATE_RESET_MS, RESET_AFTER_ENTER_MS, ResetTracker

### Community 208 - "phrases.rs"
Cohesion: 0.16
Nodes (15): drop_issues_in_protected(), EN_DATA, en_set(), is_fixed_phrase(), is_fixed_phrase_for(), is_lexical(), load(), MAX_PHRASE_WORDS (+7 more)

### Community 209 - "field-detect/src/lib.rs"
Cohesion: 0.11
Nodes (14): K, CachedProbe, current_nonsecure_probe_can_use_capability_and_preset(), FieldContext, linux_and_macos_probes_respect_generation_and_security_gate(), normalize_app_id(), pending_or_secure_context_never_transforms(), probe_cache_expires_and_can_be_invalidated() (+6 more)

### Community 210 - "e2e_ibus.c"
Cohesion: 0.17
Nodes (29): app_handles(), check(), check_keys_behind_enter(), check_late_reset(), check_right_after_enter(), clear(), ctrl_shift_tap(), ctrl_tap() (+21 more)

### Community 211 - "ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2)"
Cohesion: 0.40
Nodes (4): ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2), Bảng quy tắc được duyệt / Approved Diff Rules, Ghi chú / Notes, SF-2 · corpus phím chuyển `corpus/toggle/toggle.cases` / SF-2 · toggle corpus

### Community 212 - "ipc_server.rs"
Cohesion: 0.13
Nodes (28): broadcast_reaches_subscriber(), crash_counter_increments_atomically(), create_retry_delay(), e172_connected_client_session_matches_self(), e172_stalled_subscriber_does_not_block_shutdown_to_healthy_peer(), e172_stop_wakes_create_retry_immediately(), event_wait_client_close_releases_handler(), event_wait_closes_stalled_and_oversized_frames() (+20 more)

### Community 213 - "e2e-assist-p6.ps1"
Cohesion: 0.31
Nodes (6): Get-ViEnabled(), Norm(), NP-Case(), Report(), Set-ViEnabled(), W-Case()

### Community 214 - "e2e_fcitx5.c"
Cohesion: 0.11
Nodes (39): app_handles(), build_config_dir(), check(), check_keys_behind_enter(), check_right_after_enter(), clear(), ctrl_current_im(), ctrl_set_current_im() (+31 more)

### Community 215 - "_"
Cohesion: 0.03
Nodes (71): create_popup_window(), dpi_at_anchor(), lazy_dwm_round_corners(), window_dpi_safe(), first_page_glyphs(), audit108_d_khay_khong_con_che_do_luoi_nhe(), BROWSER_COLS, BROWSER_FOOTER_H (+63 more)

### Community 216 - "key_event.rs"
Cohesion: 0.09
Nodes (43): is_modifier_vk(), active_modifiers(), chromium_enter_defer(), clears_assist_undo(), compartment_i32(), context_blocks_typing(), defer_to_key_down(), deferred_key_disposition() (+35 more)

### Community 217 - "chords.rs"
Cohesion: 0.08
Nodes (38): all_symbol_chords_three_modes(), altgr_chord(), altgr_layer_full(), armed(), double_leader_literal(), dream_rsi_delta(), dream_rsi_delta_counts(), emit() (+30 more)

### Community 218 - "client.rs"
Cohesion: 0.07
Nodes (22): state_file_parsing_matches_tray_schema(), ASSIST_APP_ID, backoff_doubles_to_cap_and_resets(), ClientEffect, DEFAULT_BACKOFF_INITIAL_MS, DEFAULT_BACKOFF_MAX_MS, frame_buffer_handles_short_reads_coalesced_frames_and_oversize(), FrameBuffer (+14 more)

### Community 219 - "with"
Cohesion: 0.14
Nodes (26): steps, PPA, ppa, steps, steps, env, if, needs (+18 more)

### Community 221 - "windows-tsf/src/replay.rs"
Cohesion: 0.04
Nodes (65): batch_len(), CHROMIUM_ENTER_DELAY_MS, claim_for_queue(), CLASS_NAME, DeferredReplay, deliver(), deliver_enter_pair(), e175_replay_lparam_bits() (+57 more)

### Community 222 - "String"
Cohesion: 0.05
Nodes (24): IpcServer, AssistMessageOutcome, assistReport, toggleAssist, violation, IpcServerDelegate, UiSettingsModel, UiSettingSpec (+16 more)

### Community 223 - "English"
Cohesion: 0.17
Nodes (11): 1. Summary of Changes, 1. Tổng quan thay đổi, 2. Kiểm chứng & Bất biến, 2. Verification & Invariants, 3. Post-Comparison Bug Fix (during SF-1f), 3. Sửa bổ sung sau đối chiếu chéo (SF-1f), 4. Giới hạn phạm vi, 4. Scope Limits (+3 more)

### Community 224 - "IpcClient"
Cohesion: 0.03
Nodes (59): AssistReportIssue, .json, IpcClient, Frame, frame, needMore, violation, IpcClientDelegate (+51 more)

### Community 225 - "MacSpellProvider"
Cohesion: 0.18
Nodes (4): MacSpellProvider, MacSpellProviderTests, 3.7 Kiểm trên máy Windows thật và rà soát đối kháng trước 0.2.28 (2026-10-10), B. Gửi phím & focus (dạng sai gây "phím bay vào app của user")

### Community 226 - "assist_ui.rs"
Cohesion: 0.07
Nodes (20): AssistUi, Event, has_issue(), lock(), msaa_caret(), on_mouse(), OVERLAY_HWND, panel_visible() (+12 more)

### Community 227 - "en_spelling.rs"
Cohesion: 0.17
Nodes (19): all_caps_va_chu_hoa_giua_khong_bao(), am_tiet_viet_khong_dau_khong_bao(), base_dict(), cau_tieng_viet_khong_chay_luat(), check(), check_text(), damerau_distance(), EN_SENTENCE (+11 more)

### Community 228 - "TileKey"
Cohesion: 0.10
Nodes (17): GRID_TILE, TAB_TILE, e210_b_tran_dung_luong_khong_dung_di_dung_lai(), e210_n_doi_dpi_va_khoa_trung(), e210_p_o_dang_thay_truoc_va_dung_mot_lan(), Entry, keys(), ONE (+9 more)

### Community 229 - "foreground.rs"
Cohesion: 0.13
Nodes (8): app_id_from_image_path(), app_of_window(), ForegroundTracker, is_shell_window_class(), LAST_APP, on_foreground(), remember(), SHELL_CLASSES

### Community 231 - "vni.rs"
Cohesion: 0.08
Nodes (23): late_stroke(), fold(), fold_impl(), fold_into(), fold_steps(), marker_mark_index(), marker_to_tone(), n() (+15 more)

### Community 232 - "gen_emoji.rs"
Cohesion: 0.13
Nodes (22): BucketStat, build_dev_sentences(), DEV_EN_PATH, DEV_VI_PATH, DevSentence, eval_threshold(), eval_threshold_with_breakdown(), EvalStats (+14 more)

### Community 233 - "Message"
Cohesion: 0.05
Nodes (42): read_next_message(), send_ipc_to_tray(), send_message(), assist_state_update_and_snapshot(), CLIENT, connect_tray(), GLOBAL_KEY, global_switch_from_tray_disables_every_app() (+34 more)

### Community 234 - "Canvas"
Cohesion: 0.18
Nodes (7): box_blur_1d(), Canvas, downsample2_chinh_xac_alpha_thap(), paste_with_mask_doc_kenh_alpha_va_khong_panic_lech_chieu_cao(), png_roundtrip_markers_and_pixels(), rounded_rect_coverage(), rounded_rect_va_rasterizer_khong_panic_va_giu_hang_dau()

### Community 235 - "P4-8 — Baseline chất lượng engine `assist` (đo được) + công cụ `assist score`"
Cohesion: 0.17
Nodes (12): 1. Công cụ đo: `textvn-cli assist score --corpus <dir>`, 2.1 Vòng 2 (2026-10-21) — đo trên **văn bản thật** (đóng F80), 2.3 Vong 4 (2026-10-21) - do tren **1.500 cau that** (Tatoeba) -> 4 loi engine that, 2.4 Tu dien FST (hunspell-vi) — ket qua tra cuy (P4-4 AS-040/AS-041), 2. Kết quả đo (2026-10-21), 3. Văn bản sạch dùng để đo FPR — `corpus/assist/vi_clean_synthetic.ass`, 4.1 Finding vòng 2 (SA/QA) — phát hiện nhờ đo trên văn bản thật, 4.2 Finding vòng 3 (SA/QA) (+4 more)

### Community 236 - "Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor"
Cohesion: 0.22
Nodes (9): 0. Nguyên tắc (đã xác minh qua 3 lần phát hành), 0b. Một lần là xong (G23 — chủ repo 2026-11-27: "sửa 1 lần, giải quyết lỗi cho tất cả, không re-work"), A0. `cargo xtask preflight` — BẮT BUỘC exit 0 (thay cho chạy tay từng lệnh), Bằng chứng quy trình chạy thành công, Bộ docs của một bản phát hành — chú thích từng file, Checklist A — máy local (TRƯỚC khi commit/tag), Checklist B — repo/CI (SAU khi local xanh), Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor (+1 more)

### Community 237 - "properties"
Cohesion: 0.07
Nodes (30): type, properties, $comment, default, enum, enum, $comment, default (+22 more)

### Community 238 - "verify_full"
Cohesion: 0.19
Nodes (18): asset_size(), contains_vietnamese(), decode_entities(), find(), find_tag_end(), is_valid_xml_char(), manifest_mojibake(), map_version() (+10 more)

### Community 239 - "keymap_mac.rs"
Cohesion: 0.20
Nodes (3): MAC_KEY_COUNT, mac_to_canonical(), modifier_dung_vk_is_modifier_nhan_duoc()

### Community 240 - "test_assist_result.c"
Cohesion: 0.13
Nodes (28): jb_cstr(), jb_json_string(), jb_raw(), jb_u32(), lc_assist_filter_auto_capitalize(), lc_assist_kind_name(), lc_assist_report_json(), check_corpus_sentence() (+20 more)

### Community 241 - "windows-tsf/src/ghost.rs"
Cohesion: 0.08
Nodes (15): CARET, CLASS_NAME, COLOR_GHOST, COLOR_KEY, e251_go_lien_tuc_khong_chop_ngung_tay_moi_hien_pnb(), ghost_font(), ghost_wnd_proc(), GhostText (+7 more)

### Community 242 - "en_office.rs"
Cohesion: 0.17
Nodes (16): add(), add_filters_non_word_keys(), base_w(), body_matches_committed_tsv(), build_rows(), is_lowercased_word(), MAX_PRED, max_pred_filter() (+8 more)

### Community 243 - "Báo cáo dựng & kiểm thử — TextVN"
Cohesion: 0.02
Nodes (109): 1. Gói phát hành, 3. Lỗi tìm ra nhờ kiểm thử thật (đã sửa trong bản này), 4. Phạm vi chưa kiểm tự động, 5. Hiệu năng, 6. Tái lập, Báo cáo dựng & kiểm thử — TextVN, Bản 0.2.100 — `textvn-session` điều khiển MẶC ĐỊNH trên cả 3 OS: Windows TSF (SF-17c) · session giữ mô hình chữ trước caret (SF-22) · Trợ lý trên Wayland (E124) · E123 (2026-11-30), Bản 0.2.101 — 0 cấp phát khi gõ (LOOP-5/5b/5c) · Trợ lý/khay đúng trên Linux (E125) + Wayland (E126/WL-2) · Linux bỏ mã gõ cũ (SF-23a-1) · E127 (2026-11-30) (+101 more)

### Community 244 - "test_delete_surrounding.cpp"
Cohesion: 0.05
Nodes (24): lc_key, ch, kind, lc_log(), applyAssistCandidate(), deleteBeforeCaret(), surroundingTextBeforeCaretMatches(), textBeforeCaretMatches() (+16 more)

### Community 245 - "regression_index.rs"
Cohesion: 0.10
Nodes (31): check(), check_ref(), cli(), collect_codes(), collect_tests(), data_lines(), discover(), e88_bootstrap_chi_dem_file_git_tracked() (+23 more)

### Community 246 - "EmojiPickerPanel"
Cohesion: 0.14
Nodes (4): EmojiCanvasView, .isFlipped, EmojiPickerPanel, .isVisible

### Community 247 - "ime_conflict_1000.rs"
Cohesion: 0.16
Nodes (15): caps_toggle_step(), e48_classify_origin_and_keyboard_state_truth_table(), keyboard_state_for(), b300_engine_pass_mapping(), build_plain_matrix(), build_sequences(), c200_inject_shape(), d300_end_to_end_sequences() (+7 more)

### Community 248 - "assist_overlay.rs"
Cohesion: 0.24
Nodes (10): AssistItem, CFG, check_items(), DOC, idle(), on_demand(), session(), sf21_bang_mang_cau_span_kind_va_chi_so_khop_select() (+2 more)

### Community 249 - "emoji_inline_pnb.rs"
Cohesion: 0.26
Nodes (20): am_esc_dismiss_va_enter_khong_query_khong_nuot(), am_inline_suggest_false_khong_show(), am_khong_show_o_secure_terminal_va_cac_rao(), am_review6a_enter_chi_chap_nhan_khi_dieu_huong_tab_khi_co_query(), am_review6a_hien_bang_picker_chen_dung_glyph(), bien_xoay_vong_backspace_xoa_dau_phay_hide(), CFG_OFF, CFG_ON (+12 more)

### Community 250 - "Engine"
Cohesion: 0.04
Nodes (21): appended_part(), chars_on_stack(), ContextPrefixPlan, CyclePlan, EnCompletePlan, Engine, fnv1a_chars(), GhostCacheCell (+13 more)

### Community 251 - "templates.rs"
Cohesion: 0.14
Nodes (19): bmat_pmat_env_names(), cell(), count_utf32(), cursor_never_exceeds_length(), det_must_be_square(), generate(), hpt_and_cases(), in_bounds() (+11 more)

### Community 252 - "Kế hoạch ký số (code signing) — TextVN"
Cohesion: 0.20
Nodes (10): 1. So sánh các đường chính thống (cập nhật 2026-10-02), 2. Lộ trình đề xuất — SignPath Foundation, 3. Smart App Control / SmartScreen — kỳ vọng thực tế, 4. Việc đã wire trong repo, Bước 1 — Nộp đơn (làm một lần, maintainer tự làm), Bước 2 — Tạo project + artifact configuration trên SignPath.io, Bước 3 — Bật ký trong GitHub Actions (đã nối sẵn — chỉ cần đặt secret), Bước 4 — Khi đã có cert riêng (Certum/SSL.com, tương lai) (+2 more)

### Community 253 - "vn_confusions.rs"
Cohesion: 0.18
Nodes (12): adjacent_next_word(), adjacent_prev_word(), check(), ConfusionClass, ConfusionRule, DenyAllDict, MIN_SCORE_MARGIN, r_next() (+4 more)

### Community 254 - "env"
Cohesion: 0.08
Nodes (25): CFG, COPR_CONFIG, COPR_PROJECT, DEB_CHANGED_BY, EVENT, GH_TOKEN, IN_CHANNELS, IN_DRY (+17 more)

### Community 255 - "test-typing.ps1"
Cohesion: 0.15
Nodes (13): Assist-Record(), Assist-Text(), Assist-Within(), Check(), Clear-Sentence(), Clear-Verified(), Codes(), Ensure-Focus() (+5 more)

### Community 256 - "env-mac — Môi trường build macOS (MAC-001)"
Cohesion: 0.40
Nodes (4): Acceptance MAC-001, env-mac — Môi trường build macOS (MAC-001), Lệnh kiểm nhanh, Yêu cầu

### Community 257 - "MathContextFsm"
Cohesion: 0.13
Nodes (8): enter_exit_math(), escaped_block_paren_and_text_spans(), feed_dollar_toggles(), is_math_env_name(), MathContextFsm, MAX_STACK, SpanKind, TAIL_CAP

### Community 258 - "Bảng điều khiển TextVN — đặc tả UI thống nhất (Windows + Linux + macOS)"
Cohesion: 0.12
Nodes (16): 1. Bố cục, 2. Tuỳ chọn ↔ khoá cấu hình, 3. Hành vi chung, 4.1 Tab Gõ tắt, 4.2 Tab Từ điển EN (cả 3 nền tảng, 0.2.13+), 4. Cửa sổ "Gõ tắt & Từ điển" (UI-MERGE: 2 tab — tab 0 "Gõ tắt", tab 1 "Từ điển EN"; nhãn nút/tab từ `data/ui/strings.toml` qua `cargo xtask gen-ui` cho cả 3 OS), 5. Emoji — bảng đầy đủ + bảng gợi ý `:` (QA-106), 6. Nhận diện EN/VI (không có UI riêng — hành vi engine) (+8 more)

### Community 259 - "RejectionTable"
Cohesion: 0.10
Nodes (21): absorb_persisted_adds_missing_without_overwriting_or_dirty(), cap_evicts_lowest_penalty_and_g8_sanitizes(), DECAY_INTERVAL_TICKS, dirty_snapshot_only_for_persistable_changes(), explicit_reject_suppresses_immediately_and_forgive_clears(), EXPLICIT_REJECT_WEIGHT, fold_decay(), from_persisted_empty_or_roundtrip() (+13 more)

### Community 260 - "Measurement"
Cohesion: 0.14
Nodes (17): ime_instance_new(), bench_field_switch_resolve(), bench_ime_key(), bench_parse_config(), bench_resolve(), best_of(), best_of_giu_vong_nhanh_nhat(), best_of_per_quantile() (+9 more)

### Community 262 - "text_prediction.rs"
Cohesion: 0.20
Nodes (30): apply_outcome(), engine_with_predict(), key_ctrl_space(), key_for_char(), predict_engine(), press_key(), r2_120_chu_hoa_cum_noi_tiep(), r2_120_duyet_vong_uu_tien_hon_go_tat() (+22 more)

### Community 263 - "4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements)"
Cohesion: 0.15
Nodes (13): 4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging), 4.4. Core Engine, FFI ABI, Restore English & Data, 4.5. CI/CD, Supply Chain, VirusTotal & Microsoft Store Validation, 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT), Phát hiện C-01: Hiệu năng quét từ điển `restore_en.rs`, Phát hiện C-02: Dung lượng tập từ vựng còn quá nhỏ, Phát hiện CI-01: Script ký số chưa được gắn vào quy trình Release, Phát hiện CI-02: Đóng gói Inno Setup Silent bỏ qua đăng ký TSF (+5 more)

### Community 264 - "Issue"
Cohesion: 0.11
Nodes (21): Issue, Span, check(), check(), check_dates(), check_money(), days_in_month(), is_digit() (+13 more)

### Community 265 - "e2e-desktop.sh"
Cohesion: 0.14
Nodes (39): assist_case(), assist_log(), chat_session(), ctrl_hold_case(), drive_check(), fail(), fcitx5_select_textvn_ready(), find_window() (+31 more)

### Community 266 - "mem-check.sh"
Cohesion: 0.83
Nodes (3): cpu_pct(), rss_mb(), mem-check.sh script

### Community 267 - "soak.sh"
Cohesion: 0.83
Nodes (3): pid_of(), rss_kb(), soak.sh script

### Community 268 - "derive"
Cohesion: 0.18
Nodes (22): append_round_trip_on_temp_board(), Claim, claim_is_exclusive_until_report_is_overdue(), derive(), e(), e109_reservations_of_taken_over_or_released_task_stay_dead(), e95_missing_deps_needs_release_done(), g25_blocks_report_extend_max_three() (+14 more)

### Community 270 - "default"
Cohesion: 0.12
Nodes (16): additionalProperties, $comment, default, type, auto_fix, display, language, max_sentence_chars (+8 more)

### Community 271 - "ci-macos.yml"
Cohesion: 0.14
Nodes (16): concurrency, cancel-in-progress, group, name, permissions, contents, build_swift(), build-macos.sh script (+8 more)

### Community 272 - "emoji_inline.rs"
Cohesion: 0.03
Nodes (41): AcceptSink, cmd_items(), dispatch_accept(), ensure_class(), estimate_text_w(), GLYPH_COL, hide_hwnd(), hit_test() (+33 more)

### Community 274 - "atomic"
Cohesion: 0.16
Nodes (11): e223_lam_nong_that(), e223_nap_cham_khong_giu_luong_goi(), e223_nap_hong_van_bao_xong(), e223_nap_nhanh_xong_trong_han_cho(), Finish, GRACE, leak(), Once (+3 more)

### Community 277 - "ci-aur.yml"
Cohesion: 0.07
Nodes (26): env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, jobs, makepkg, container, runs-on, steps (+18 more)

### Community 278 - "check_file.rs"
Cohesion: 0.18
Nodes (12): check_text(), check_text_pnb(), cmd_check_file(), FileOutcome, MAX_FILE_BYTES, MAX_PRINT, notify(), output_path() (+4 more)

### Community 279 - "trace_diff.rs"
Cohesion: 0.11
Nodes (35): ALLOWED_MD, AllowedRule, check_linux_session_freshness(), check_mac_session_freshness(), check_replay_freshness(), check_rule_values(), check_tsf_freshness(), collect_relative_jsonl() (+27 more)

### Community 281 - "Vec"
Cohesion: 0.11
Nodes (4): BridgeDict<F>, Budgeted<'_, D>, FallbackDict<P, F>, StubDict

### Community 286 - "ime_session"
Cohesion: 0.25
Nodes (13): ime_session_emoji_accept_suggestion(), ime_session_emoji_picker_query(), ime_session_emoji_picker_suggestions(), ime_session_emoticon_suggestions(), am_secure_null_cap_nho_va_a_bo_dau_hai_cham(), ctx_ok(), duong_emoticon_suggestions_va_accept_qua_pipeline(), duong_picker_query_va_committed_len() (+5 more)

### Community 287 - "assist"
Cohesion: 0.10
Nodes (14): TypingRhythm, APPLY_WAIT_TICK_MS, APPLY_WAIT_TICKS, HookAssist, HookPanel, plan_fix_injection(), TERMINAL_EXES, BAD (+6 more)

### Community 289 - "test-linux-replace-old.sh"
Cohesion: 0.23
Nodes (17): as_user(), block(), build_blocker(), build_native(), config_kept(), fail(), LC_ALL, make_pkg() (+9 more)

### Community 290 - "compose_abi.rs"
Cohesion: 0.09
Nodes (24): call(), IME_CKEY_ALTGR, IME_CKEY_BACKSPACE, IME_CKEY_CHAR, IME_CKEY_CTRL_SPACE, IME_CKEY_ENTER, IME_CKEY_ESCAPE, IME_CKEY_OTHER (+16 more)

### Community 291 - "ConfigWatcher"
Cohesion: 0.13
Nodes (8): ConfigWatcher, EN, SF-23b-1 — Windows TSF (adapter) + E129 + E130 + E131, SF-23b-1 — Windows TSF (adapter) + E129 + E130 + E131, SF-23b-2 — phần thuần mã cũ TSF (claude-opus-7e41b2d9, 2026-12-01), SF-23b-2 — pure leftovers of the legacy TSF path (claude-opus-7e41b2d9, 2026-12-01), SF-23b — Gỡ mã cũ TSF sau công tắc / Remove the legacy TSF path behind the switch, VI

### Community 292 - "r2_173_prediction_chain.rs"
Cohesion: 0.51
Nodes (15): chain_works_for_formal_letter_phrases(), ctrl_space(), ctrl_space_always_cycles_after_accept(), dream_rsi_counts_each_chained_accept_once(), engine(), ghost_is_exactly_what_tab_inserts_across_chains(), greeting_and_office_contexts_chain(), key() (+7 more)

### Community 293 - "ImeEngine"
Cohesion: 0.03
Nodes (38): Action, commit, pass, replace, restore, AssistIssue, FFI, ImeEngine (+30 more)

### Community 294 - "command"
Cohesion: 0.10
Nodes (8): find_rc_exe(), main(), find_rc_exe(), main(), find_rc_exe(), main(), find_rc_exe(), main()

### Community 295 - "check_version_sync.rs"
Cohesion: 0.19
Nodes (11): check_site(), debian_entries_without_trailer(), extract(), PLIST_KEY, repo_hien_tai_dong_bo(), run(), Site, SITES (+3 more)

### Community 296 - "duplicate_word.rs"
Cohesion: 0.11
Nodes (14): bat_lap_tu_thuong(), cau_mix_whitelist_theo_tu(), check(), EN_INTENTIONAL_REPEATS, INTENTIONAL_REPEATS, is_aabb(), is_compound_then_modal(), PRONOUN_CAP_FIRE (+6 more)

### Community 297 - "loop3_ghost_cache.rs"
Cohesion: 0.36
Nodes (8): check_parity_sequence(), full_profile_words(), key_down_char(), key_up_char(), loop3_continuous_shift_fires_en_and_vi_personal_and_vn_accented(), loop3_differential_parity_corpus_and_follow_ghost_chains(), loop3_invalidation_paths_never_serve_stale_ghost(), loop3_keyup_and_modifiers_do_not_invalidate_cache()

### Community 298 - "P4-6 — Handoff AS-021 (FFI) + AS-022 (trigger): bản đồ & recipe để thi công"
Cohesion: 0.13
Nodes (14): 0. Chuỗi phụ thuộc (đã xong / sắp làm), 1.1 API công khai (đề xuất, khớp D23/D27/D29), 1.2 Quy tắc bắt buộc, 1.3 Chỗ sẽ sửa (đã đọc trong repo), 1.4 Kiểm chứng, 1. AS-021 — FFI `ime_assist_*` (C-ABI), 2.1 Luồng, 2.2 Quy tắc hành vi (D11 + D12) (+6 more)

### Community 299 - "display"
Cohesion: 0.08
Nodes (26): idle_ms, show_on_comma, show_on_sentence_end, additionalProperties, $comment, default, properties, type (+18 more)

### Community 300 - "dream_rsi_100.rs"
Cohesion: 0.29
Nodes (18): ctrl_space(), d100_sweep_tab_accept_tich_luy(), d_drain_json_words_va_rsi_song_chung(), d_en_accept_savings(), d_engine_moi_zero_va_no_div(), d_g8_chi_counter_khong_noi_dung(), d_keys_typed_loai_phim_khong_phai_go_chu(), d_khong_accept_thi_rate_0() (+10 more)

### Community 301 - "KeyKind"
Cohesion: 0.08
Nodes (24): BoundaryPolicy, Composer, CompositionPlan, EngineStep, plan_key_into(), plan_key_with(), PlanMeta, RawEngineResult (+16 more)

### Community 302 - "sys.rs"
Cohesion: 0.10
Nodes (10): Clicks, ClickWatch, guarded(), keep_unminimized(), lazy_d2d1_create_factory(), minimize(), mouse_down(), plain() (+2 more)

### Community 303 - "tests/assist.rs"
Cohesion: 0.11
Nodes (5): MOD_ALT, MOD_CTRL, MOD_SHIFT, r2_173_ghost_equals_what_tab_inserts_on_real_engine(), type_and_check()

### Community 304 - "ChordFsm"
Cohesion: 0.23
Nodes (11): ChordFsm, ChordState, frac_cursor_latex(), fsm(), hud_due_after_pause(), latex_mode_no_chain(), sqrt_typst(), text_of() (+3 more)

### Community 305 - ".new"
Cohesion: 0.08
Nodes (6): TextVNDisplayAttributeInfo, TextVNDisplayAttributeInfo_Impl, TextVNDisplayAttributeProvider, TextVNDisplayAttributeProvider_Impl, TextVNEnumDisplayAttributeInfo, TextVNEnumDisplayAttributeInfo_Impl

### Community 306 - "Nộp TextVN lên Microsoft Store (bản cài .exe — silent install)"
Cohesion: 0.08
Nodes (24): Nộp TextVN lên Microsoft Store — gói MSIX, 0. Checklist S — BẮT BUỘC 100% trước khi nộp (không bỏ bước nào), 1. Điền form Partner Center — từng ô một, 1a-bis. Trạng thái kỳ vọng của "Package validation", 1a. "Provide any switches required for silent installation…", 1a-ter. Lịch sử 7 vòng + kế hoạch nộp có thứ tự, 1b. "Installer runs in silent mode but does not require switches", 1c. "Select the languages that your application supports" (+16 more)

### Community 307 - "verify-store-package.sh"
Cohesion: 0.60
Nodes (4): die(), GNUPGHOME, verify-store-package.sh script, valid_sig()

### Community 308 - "tip.rs"
Cohesion: 0.11
Nodes (7): ASSIST_KEYS, CTRL_ALT_KEYS, current_exe_name(), left_alt_chord(), Tip, TipInner, TOGGLE_KEY

### Community 309 - "tv_snapshot"
Cohesion: 0.08
Nodes (26): tv_snapshot, allow_macro_when_vi_off, assist_auto_fix, assist_idle_ms, assist_mode, auto_capitalize, auto_restore_english, charset (+18 more)

### Community 310 - "e50_unikey_restore.rs"
Cohesion: 0.17
Nodes (19): assert_matrix(), e50_after_restore_skip_further_restore(), e50_daat_space_no_duplicate(), e50_dat_space_no_duplicate(), e50_unikey_task_space_no_restore(), e60_ambiguous_vn_preserved_and_space_complete_guard(), e60_contrast_double_letters_and_triple_undo(), e60_freq3000_unikey_undo_sweep() (+11 more)

### Community 311 - "toggle.rs"
Cohesion: 0.05
Nodes (28): claim_debounced(), is_ctrl_vk(), is_modifier_vk(), is_shift_vk(), is_toggle_chord(), MOD_ALT, MOD_CAPS, MOD_CTRL (+20 more)

### Community 312 - "deny-daily.yml"
Cohesion: 0.10
Nodes (20): name, runs-on, steps, timeout-minutes, env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, jobs (+12 more)

### Community 313 - "Foundation"
Cohesion: 0.03
Nodes (43): DiagSummary, PolicyLock, View, DiagSummaryTests, UiFmtTests, ImeError, invalidArg, GhostPolicy (+35 more)

### Community 315 - "assist_policy_abi.rs"
Cohesion: 0.08
Nodes (20): should_feed_surrounding_on_key(), IME_ALIVE_APPLY_1, IME_ALIVE_CLOSE, IME_ALIVE_DISMISS, IME_ALIVE_KEEP, IME_ALIVE_RECALL, ime_assist_idle_arms_impl(), ime_assist_undo_key_impl() (+12 more)

### Community 316 - "4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT)"
Cohesion: 0.13
Nodes (15): 4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements), 4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging), 4.4. Core Engine, FFI ABI, Restore English & Data, 4.5. CI/CD, Supply Chain, VirusTotal & Microsoft Store Validation, 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT), Phát hiện C-01: Hiệu năng quét từ điển `restore_en.rs`, Phát hiện C-02: Dung lượng tập từ vựng còn quá nhỏ, Phát hiện CI-01: Script ký số chưa được gắn vào quy trình Release (+7 more)

### Community 317 - "emoji_catalog.rs"
Cohesion: 0.07
Nodes (27): bilingual_diacritic_insensitive_search(), bucket_for(), bucket_index(), CAT_ACTIVITIES, CAT_FOOD, CAT_GESTURES, CAT_NATURE, CAT_RECENT (+19 more)

### Community 318 - "dict.rs"
Cohesion: 0.14
Nodes (8): bilingual_phan_luong_dung_vi_va_en(), BridgeDict, Budgeted, Budgeted<'a, D>, budgeted_boc_no_dictionary_fail_open(), fallback_dict_dung_primary_hoac_du_phong(), FallbackDict, P

### Community 319 - "drive.rs"
Cohesion: 0.11
Nodes (25): Applied, chars(), ctrl_shift(), down(), Drive, e106_idle_default_matches_config_and_ui(), e130_drain_sau_cau_hoc_lai_tu_dau(), e130_o_mat_khau_khong_hoc_g8() (+17 more)

### Community 320 - "settings_model.c"
Cohesion: 0.09
Nodes (52): edit_bool(), edit_reset(), edit_str(), edit_u32(), get_bool(), get_index(), get_u32(), patch_file() (+44 more)

### Community 321 - "src/style_merge.rs"
Cohesion: 0.20
Nodes (9): e101_so_do_dang_gom_thuoc_tung_svc_va_xoa_hoc_bo_ca_phan_chua_ghi(), merge_at(), merge_from_json(), rsi5_rejections_only_drain_persists_and_clears(), RSI_FLUSH_EVERY, RSI_ONLY, rsi_only_duoc_gom_khong_reload_va_ghi_kem_khi_co_tu_hoc(), svc() (+1 more)

### Community 322 - "e5_emoji_ghost.rs"
Cohesion: 0.17
Nodes (13): apply(), e2e_hint_cho_cuoi(), e2e_hint_hien_thi_them_peek_khong_doi(), e2e_khong_hint_khi_tu_khong_khop(), e2e_khong_hint_o_mat_khau(), e2e_khong_hint_o_terminal(), e2e_khong_hint_trong_math_span(), e2e_peek_van_hoat_dong_binh_thuong_khi_co_hint() (+5 more)

### Community 323 - "dual_mode_matrix.rs"
Cohesion: 0.19
Nodes (24): boundary_expect(), BS, CASES, count_case(), en_common_corpus(), en_freq_corpus(), ESC, gate_total_case_count_at_least_1000() (+16 more)

### Community 324 - "do_register"
Cohesion: 0.16
Nodes (24): broadcast_international(), call_layout_or_tip(), call_layout_or_tip_spec(), clsid_key(), ctf_tip_key(), delete_tree(), do_register(), do_unregister() (+16 more)

### Community 325 - "config/src/sandbox.rs"
Cohesion: 0.17
Nodes (12): parse_style_rsi_delta(), full_config(), rsi_only_drops_words_and_caps_counters(), sandbox_config_json(), sandbox_copy_keeps_typing_options_and_learning_switch(), sandbox_copy_never_contains_user_content(), SANDBOX_KEEP_KEYS, SANDBOX_RSI_DELTA_CAP (+4 more)

### Community 326 - "loop5e_abi_alloc.rs"
Cohesion: 0.20
Nodes (8): CountingAlloc, GLOBAL_ALLOC, loop5e_c_abi_khong_anh_chup_cap_phat_on_dinh(), loop5e_noi_cap_phat_imk(), note_site(), SENTENCE, session(), type_sentence()

### Community 327 - "quality_trend.rs"
Cohesion: 0.14
Nodes (41): arrow(), bang_lines(), biz_3_bang_xu_huong_dung_gia_tri_va_huong(), biz_3_baseline_bang_0_hang_nhieu_la_gach(), biz_3_derived_display_khop_cong_thuc_cli(), biz_3_eval_hash_khac_bo_mui_ten_rsi(), biz_3_kpi_thieu_o_ban_cu(), biz_3_kpi_tut_bao_loi_va_exit() (+33 more)

### Community 328 - "P0-6 — Solution spec: `textvn-session` (một nghiệp vụ cho 3 OS) + build ARM"
Cohesion: 0.11
Nodes (18): 0. Thuật ngữ, 10. An toàn & riêng tư, 11. Việc chưa chốt (ghi ADR khi chốt), 1. Mục tiêu đo được, 2. Kiến trúc, 3. Mô hình dữ liệu (Rust), 4. C ABI (`ffi/`, header `ffi/include/textvn_ffi.h`), 5. Đặc tả từng khối (nguồn hiện tại → hợp nhất → luật phải giữ) (+10 more)

### Community 329 - "crash.rs"
Cohesion: 0.16
Nodes (16): append_panic_record(), default_log_dir(), e70_append_rotates_and_stays_readable(), e70_backtrace_keeps_symbols_drops_paths(), e70_dynamic_payload_is_never_recorded(), e70_static_payload_is_kept(), find_subslice(), install_panic_hook() (+8 more)

### Community 330 - "username_identity_1000.rs"
Cohesion: 0.22
Nodes (15): a1000_builder_deterministic_va_id_stable(), a1000_username_giu_nguyen_byte_identical(), apply_outcome(), build_cases(), cap(), Case, dd(), Expect (+7 more)

### Community 331 - "tone.rs"
Cohesion: 0.07
Nodes (37): fix_uo(), Horn, post_fixes(), promote_uo_pair(), DiacriticStyle, entry(), has_diacritic(), pick_tone_target() (+29 more)

### Community 332 - "P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới"
Cohesion: 0.14
Nodes (13): 0. Thứ tự (luật của tài liệu này), 1. Review tính năng hiện tại — đo được gì, yếu ở đâu, 2. Cải tiến tính năng hiện có (sau plan cũ), 3. Tính năng mới, 4. Thẻ thực thi (nhận qua `cargo board claim`, báo cáo G25), ASSIST-1 · Trợ lý recall 83,7 % ⇒ 98,0 % (mục tiêu ≥ 90 %), FP vẫn 0 (DONE), EMOJI · Emoji thông minh ngay khi gõ — không cần mở bảng (chủ repo 2026-12-01), P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới (+5 more)

### Community 333 - "distro-publish.yml"
Cohesion: 0.10
Nodes (17): concurrency, cancel-in-progress, group, defaults, run, env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY (+9 more)

### Community 334 - "Hướng dẫn sử dụng TextVN"
Cohesion: 0.10
Nodes (21): 10. Tiện ích văn phòng, 11. Công thức toán, lý, hoá, 12. Tệp cấu hình, 13. Sự cố thường gặp, 14. Kiểm tra tệp tải về, 1. Cài đặt, 2. Bật và tắt tiếng Việt, 3. Kiểu gõ (+13 more)

### Community 335 - "PanelKeys"
Cohesion: 0.09
Nodes (23): is_modifier(), Mode, PanelKey, PanelKeys, slot(), PickerKey, Backspace, Down (+15 more)

### Community 336 - "string"
Cohesion: 0.04
Nodes (59): lc_assist_expected_document_tail(), lc_text_ends_with(), utf8_last_char_len(), lc_detect_active_framework(), lc_env_check(), get_time_ms(), lc_classify_field(), lc_field_detect() (+51 more)

### Community 337 - "2. Từng thay đổi: nghiệp vụ, 5 Why + 1 How, DFMEA, DRBFM, test"
Cohesion: 0.12
Nodes (16): 0.2.118 — Nghiệp vụ bắt buộc, 5 Why + 1 How, DFMEA, DRBFM cho mọi sửa lỗi (2026-12-12), 1. Danh mục lỗi đã biết của bộ gõ hook và đối chiếu, 2. Từng thay đổi: nghiệp vụ, 5 Why + 1 How, DFMEA, DRBFM, test, 3. Vòng review/audit cuốn chiếu, E184 — portable không quyền quản trị (đã gộp PR #389), E185 — Linux tải nhầm kiến trúc, E200 — Ctrl+Shift bị bỏ qua một lần (lộ ra ở E2E 2c, PR #410), E200 vòng 4 — Ctrl+Shift tới hook trễ vì chờ luồng UI của khay (+8 more)

### Community 338 - "3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft"
Cohesion: 0.12
Nodes (17): 1. Bằng chứng mã nguồn: Gói nộp lên Partner Center THỰC CHẤT VẪN LÀ GÓI PER-USER (Chỉ ghi vào HKCU), 2. Cơ chế thực tế của Microsoft Store Validator: Tại sao HKCU luôn bị mù trong Sandbox?, 3.4.1. Giải phẫu bản chất chuỗi lỗi (Dependency Chain) trong bộ thẩm định tự động của Microsoft, 3.4.2. Bốn điểm nghẽn cốt lõi (Root Causes) khiến TextVN v0.2.20 tiếp tục bị từ chối, 3.4.3. Thiết kế bài test trên CI mô phỏng đúng 100% kỳ vọng của Microsoft Store, 3.4.4. Kế hoạch hành động dứt điểm để vượt qua Store Validation, 3.4.5. Điều tra chuyên sâu lần nộp v0.2.21: Vì sao Store vẫn tiếp tục từ chối ở 3 bài kiểm tra dù đã sửa Publisher và nâng phiên bản?, 3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft (+9 more)

### Community 339 - "resolve.rs"
Cohesion: 0.14
Nodes (16): downgrade(), downgrade_without_cap(), inp(), resolve(), ResolveInput, secure_field_role_passthrough(), secure_role_beats_hint_and_presets_without_secure_flag(), step1_secure_beats_everything() (+8 more)

### Community 340 - "EngineOptions"
Cohesion: 0.11
Nodes (34): EngineOptions, boundary_expect(), BS, bug2_sentence_start_explicit_shift_textvn_never_folds_or_desyncs(), CASES, CLUSTER_BASES, count_case(), e48_sentence_start_and_dual_strategy_matrix_660() (+26 more)

### Community 341 - "brand.rs"
Cohesion: 0.14
Nodes (13): brand1_alpha_nhan_san_hop_le(), brand1_du_khung_cho_moi_ti_le_man_hinh(), brand1_mo_nhung_van_nhan_ra(), draw_d2d(), draw_gdi(), faint(), frame(), FRAMES (+5 more)

### Community 342 - "default"
Cohesion: 0.11
Nodes (19): corrections, decided, enabled, max_total_bytes, rsi, words, style_profile, suggest (+11 more)

### Community 343 - "rsi"
Cohesion: 0.09
Nodes (23): minimum, type, minimum, type, accepts, chars_saved, keys_typed, sel_fixes (+15 more)

### Community 344 - "EN"
Cohesion: 0.12
Nodes (15): Analysis (DEV set `corpus/dev/`, checked against the EVAL set `corpus/eval/`), Bug caught while working (fixed before the commit), Changes (`core/src/lib.rs`, `core/src/post/predict.rs`), EN, Kiểm thử, Lỗi bắt được trong lúc làm (đã sửa trước commit), Numbers (`textvn-bench dream-rsi`, dev machine, same build), Owner's decisions (2026-11-29, AskUserQuestion) (+7 more)

### Community 345 - "GlobalHookContext"
Cohesion: 0.11
Nodes (16): E2E_DIAG, focus_event_proc(), FocusProbe, get_process_name_for_window(), GlobalHookContext, is_popup_list_event(), keyboard_focus_of(), native_edit_password() (+8 more)

### Community 346 - "readme_numbers.rs"
Cohesion: 0.47
Nodes (8): comma(), count(), dot(), group(), quality_doc_corpora_numbers_match_data_files(), readme_has_no_stale_dictionary_claims(), readme_hon_10_000_cau(), root()

### Community 347 - "TextVN — bộ gõ tiếng Việt cho Windows, macOS và Linux"
Cohesion: 0.10
Nodes (21): Biểu tượng cảm xúc (emoji), Bắt đầu gõ, Cài trên Linux, Cài trên macOS, Cài trên Windows, Cài đặt, Các bản gần đây, Câu hỏi thường gặp (+13 more)

### Community 348 - "sandbox_mirror.rs"
Cohesion: 0.30
Nodes (9): apply_sandbox_dacl(), ensure_dir(), io_err(), mirror_dir(), mirror_dir_dacl_is_protected_and_grants_sandbox_read_only(), mirror_writes_clean_config_and_state(), temp_dir(), write_if_changed() (+1 more)

### Community 349 - "Ký số TextVN — Sigstore, GPG/PGP, OpenSSL và đường lên Microsoft Store"
Cohesion: 0.17
Nodes (12): 1. Đánh giá ba công nghệ — cái nào giải quyết vấn đề nào, 2. Vòng 15 — những gì đã triển khai trong `release.yml`, 3. Khoá ký GPG release (TextVN Release Signing), 4. Authenticode cho Microsoft Store (chưa xong — đang chờ), 4b. macOS — Developer ID + notarization, 5. Quy tắc khóa-tay (đừng lặp), 6.1. Sự cố & Nguyên nhân gốc rễ (Sự cố R6 — 2026-10-11), 6.2. Quy tắc bắt buộc cho mọi release từ v0.2.32 (+4 more)

### Community 350 - "tsf-min/src/lib.rs"
Cohesion: 0.06
Nodes (24): ClassFactory, ClassFactory_Impl, CLSID_TEXTVN_TIP, CompSink, CompSink_Impl, DllCanUnloadNow(), DllGetClassObject(), EditSession (+16 more)

### Community 351 - "main"
Cohesion: 0.29
Nodes (11): is_cont(), lc_edit_batch_active(), lc_edit_batch_commit(), lc_edit_batch_delete(), lc_edit_batch_end(), lc_edit_batch_take(), lc_utf8_char_count(), doc_commit() (+3 more)

### Community 352 - "wnd_proc"
Cohesion: 0.20
Nodes (12): add_tray_icon(), copy_to_wide_buf(), post_toggle_ui(), run_cli_hidden(), spawn_activate_profile(), spawn_remember_active_profile(), spawn_restore_profile(), tray_ll_keyboard_proc() (+4 more)

### Community 353 - "style_learning_v59.rs"
Cohesion: 0.35
Nodes (12): learning_opts(), letter(), recency_khong_boost_danh_sach_count_desc_sau_load(), recency_khong_xoa_lich_su_count_cao(), recency_touch_thang_hon_count_lau_quan(), rsi_next_phrase_office_en_dung_cong_thuc(), space(), tab() (+4 more)

### Community 354 - "Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI"
Cohesion: 0.25
Nodes (7): 1. Microsoft nói chính xác điều gì, 2. Điều này thay đổi nhận định gì, 3. Ba con đường (đối chiếu chi phí / rủi ro / thời gian), 4. Kế hoạch chốt (theo thứ tự ưu tiên — cập nhật 2026-10-09), 5. Hiện trạng kỹ thuật đã sẵn sàng (2026-10-09), 6. Việc cần làm — checklist, Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI

### Community 355 - "check_ci_paths.rs"
Cohesion: 0.19
Nodes (12): closure_ffi_that_co_session_va_core(), covered(), crate_closure(), doc_danh_sach_paths_push_va_pr(), filter_lists(), missing(), normalize(), path_deps() (+4 more)

### Community 357 - "AXSnapshot"
Cohesion: 0.05
Nodes (33): AXSnapshot, Entry, FieldContext, FieldDetect, FieldRole, FieldRules, FieldRulesTests, 1. Nguồn `FieldContext` trên Windows (+25 more)

### Community 358 - "ghost_abi.rs"
Cohesion: 0.15
Nodes (13): call(), ime_ghost_label_impl(), KeyKind, ASSIST_VISIBLE, ghost_str(), ghost_text(), ghost_timing(), GhostTiming (+5 more)

### Community 359 - "ime_context"
Cohesion: 0.22
Nodes (9): ime_context, abi_version, app_id, caps, element_name, enabled, field_role, hint (+1 more)

### Community 360 - "hygiene_session.rs"
Cohesion: 0.19
Nodes (16): BASELINE, compare(), count_all(), count_matches(), format_baseline(), list_adapter_sources(), OS_MARK, parse_baseline() (+8 more)

### Community 362 - "3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow)"
Cohesion: 0.20
Nodes (9): 1. Tổng quan kiến trúc, 2.1 Không đóng gói tĩnh (No Static Linking), 2.2 Nguồn gốc Upstream, 2. Tuân thủ Giấy phép LGPL (Linux — enchant-2 & libspelling), 3.1 Xử lý cục bộ & Không gửi qua mạng, 3.2 Phạm vi tiến trình (Process Boundaries), 3.3 Quyền kiểm soát & Kill-Switch, 3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow) (+1 more)

### Community 363 - "src/xkb.rs"
Cohesion: 0.18
Nodes (15): BACK, CONTROL, ESCAPE, key(), keysym_to_unicode(), keysym_to_vk_ch(), keysym_to_vk_ch_with(), MENU (+7 more)

### Community 364 - "HWND"
Cohesion: 0.07
Nodes (66): MacroTrigger, Space, Tab, add_button_tooltips(), apply_dpi_change(), apply_policy_locks(), center_on_work_area(), copy_text_to_clipboard() (+58 more)

### Community 365 - "inflate_raw_bounded"
Cohesion: 0.21
Nodes (5): BitReader, BitReader<'a>, fixed_tables(), HuffTable, inflate_raw_bounded()

### Community 366 - "English"
Cohesion: 0.20
Nodes (10): 1. Turn it on, 2. Type symbols with the `` ` `` key, 3. Superscripts and subscripts, 4. Type by name: `\name`, then Space, 5. Matrices and systems of equations, 6. Quick calculations, 7. Write LaTeX or Typst, 8. Type with the AltGr key (optional) (+2 more)

### Community 367 - "strategy/src/lib.rs"
Cohesion: 0.09
Nodes (20): IME_CAP_FIELD_DETECT, IME_CAP_INJECT_VK, IME_CAP_PREEDIT, IME_CAP_SELECTION, IME_FIELD_ADDRESS_BAR, IME_FIELD_BODY, IME_FIELD_CANDIDATE, IME_FIELD_COMBO (+12 more)

### Community 368 - "predict_next_phrase_candidates"
Cohesion: 0.12
Nodes (19): bang_van_phong_phu_5_nhom_va_bilingual(), khong_du_doan_qua_dong_moi(), predict_next_phrase_candidates(), predict_next_phrase_matches(), predict_prefix_candidates(), test_predict_next_phrase_english(), test_predict_prefix_compounds_vietnamese(), test_predict_prefix_english() (+11 more)

### Community 369 - "env"
Cohesion: 0.12
Nodes (17): ALLOW_UNVERIFIED_GIT_SIGNATURE, APPLE_DEVELOPER_ID_APP_P12, APPLE_DEVELOPER_ID_INSTALLER_P12, APPLE_NOTARY_ISSUER_ID, APPLE_NOTARY_KEY, APPLE_NOTARY_KEY_ID, APPLE_SIGNING_P12_PASSWORD, COSIGN_YES (+9 more)

### Community 370 - "app_bridge.rs"
Cohesion: 0.17
Nodes (9): AppCategory, AppFormatKind, AppProfile, best_mode_for_app(), dream_rsi_formula(), dream_rsi_score(), is_protected_shortcut(), resolve_app() (+1 more)

### Community 371 - "P4-11 — ĐO TÀI NGUYÊN ASSIST (F61) — TIP THẬT"
Cohesion: 0.20
Nodes (9): 1. Phương pháp, 2. Môi trường đo, 3.1 RSS ảnh DLL (phần **quy được** cho DLL), 3.2 Toàn tiến trình (giới hạn trên — **không** quy hết cho DLL), 3. Kết quả (2026-10-22), 4. So với budget (`P4-0-MASTER-PLAN.md` D25 · P4-0 §"Perf"), 5. Việc tiếp theo, 6. Dọn dẹp sau đo (đã làm) (+1 more)

### Community 373 - "ui_snapshot.rs"
Cohesion: 0.09
Nodes (11): snapshot_open_browser_at(), snapshot_settings_hwnd(), capture(), center(), crop_to_visible(), dwm_frame_bounds(), print_window(), pump() (+3 more)

### Community 374 - "e6_emoticon_pnb.rs"
Cohesion: 0.22
Nodes (23): accept(), apply(), char_key(), e2e_accept_lan_2_tra_none_khong_xoa_nham(), e2e_accept_roi_backspace_thi_mat_goi_y(), e2e_accept_roi_go_tiep_khong_mat_chu(), e2e_accept_thay_bang_glyph_dau(), e2e_accept_theo_so() (+15 more)

### Community 376 - "emoji_inline_click_qa106.rs"
Cohesion: 0.27
Nodes (19): ALL, am_khong_co_bang_thi_click_khong_an_khong_chen(), am_sau_click_phim_ke_khong_hien_lai_bang(), bien_chi_so_ngoai_bang_khong_doi_gi(), CFG_ON, ch_key(), click(), commit_of() (+11 more)

### Community 377 - "Phân phối Linux — kênh, store và auto-update"
Cohesion: 0.07
Nodes (25): 0. Nguyên tắc (khác gì PPA), 1. Lộ trình ba bước, 2. Việc upstream đã chuẩn bị (bằng chứng cho maintainer), Bước A — RFP (nhờ cộng đồng đóng gói) hoặc ITP (tự đóng gói rồi xin sponsor), Bước B — mentors.debian.net upload (kèm ITP), Bước C — Liên hệ Debian Input Method Team (nhanh nhất), Nộp TextVN vào Debian / Ubuntu chính thức (RFP → ITP → Sponsor), 1. Ràng buộc quyết định kênh: TextVN là IME hệ thống (+17 more)

### Community 378 - "Op"
Cohesion: 0.06
Nodes (29): ImkPlanner, Op, clearMarkedState, deleteBackward, insertAtCaret, insertAtMarkedRange, insertAtSelection, resetEngine (+21 more)

### Community 379 - "tests/reset.rs"
Cohesion: 0.22
Nodes (11): down(), e78_app_and_plain_resets_clear(), ENTER, KEY_A, r2_171_any_key_in_between_clears_even_modifier(), r2_171_enter_mark_survives_toolkit_reset_like_legacy(), r2_171_focus_change_clears(), r2_171_late_reset_clears() (+3 more)

### Community 380 - "os_windows.rs"
Cohesion: 0.07
Nodes (31): cached_support(), collect_issues(), collect_suggestions(), ComApartment, create_checker(), create_factory(), en_us_neu_may_co_thi_provider_hoat_dong(), handle_job() (+23 more)

### Community 381 - "P3-8 — Đối chiếu lỗi của bộ gõ khác với TextVN Linux (2026-11-26/27)"
Cohesion: 0.12
Nodes (15): 1. Khác biệt kiến trúc quyết định phần lớn kết luận, 2. Lỗi tương tự CÓ ở TextVN — đã sửa trong 0.2.92, 3. KHÔNG xảy ra ở TextVN (đã kiểm bằng mã + test), 4. Khác biệt CHỦ ĐÍCH (chính sách, không sửa), 5. Giới hạn đã biết của nền tảng (ghi vào `docs/TROUBLESHOOTING.md` §4), 6. Cách tái hiện oracle (G4), 7.1 Lỗi tương tự CÓ ở TextVN — đã sửa trong 0.2.92, 7.2 KHÔNG xảy ra ở TextVN (đã kiểm bằng replay / mã) (+7 more)

### Community 382 - "e212_panel_composing_pnb.rs"
Cohesion: 0.19
Nodes (18): act(), ALL, commits(), deletes(), DOC, e212_am_cau_sach_hoac_qua_ngan_khong_hien(), e212_am_chu_truoc_caret_da_doi_khong_sua(), e212_bien_tu_dang_go_do_khong_bi_bao_loi() (+10 more)

### Community 384 - "P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19)"
Cohesion: 0.20
Nodes (9): 1. Dream RSI là gì, 2. Các accept-point + công thức `chars_saved`, 3. Luật `keys_typed` (G19b), 4. Drain + persist, 5. Gate + bench (G19c — KSR-oracle từ 0.2.96), 6. Audit view (G19d), Bẫy đã ghi nhận (đừng lặp), P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19) (+1 more)

### Community 385 - "P4-3 — SPIKES chặn (S1–S4): kết luận trước khi làm P4-3/P4-4"
Cohesion: 0.20
Nodes (9): 0. Tóm tắt kết luận, 1. S1 — TSF candidate list sau commit, 2. S2 — Đọc vị trí caret (precondition D12), 3. S3 — Nguồn từ điển tiếng Việt, 4. S4a — Chi phí per-process (đo thật, Windows x64), 5. S4b — `harper-core` cho tiếng Anh (v2, không chặn v1), 6. Quyết định mới từ spike, 7. Việc còn lại sau 4 spike (+1 more)

### Community 386 - "macro.rs"
Cohesion: 0.16
Nodes (11): Emoji, emoji_glyph_is_multi_char(), apply_macro_case(), def(), emoji_tail_matches(), eq_ignore_case(), find(), macro_tail_matches() (+3 more)

### Community 387 - "e100_toggle_pnb.rs"
Cohesion: 0.35
Nodes (14): commits(), composing(), CTRL_SHIFT, e100_am_che_do_anh_khong_soan(), e100_am_ipc_dat_lai_dung_che_do_hien_tai_la_no_op(), e100_am_khong_dang_soan_thi_khong_chot(), e100_bien_doi_hai_lan_roi_go_lai_binh_thuong(), e100_bien_mot_ky_tu() (+6 more)

### Community 388 - "check_mac_targets.rs"
Cohesion: 0.17
Nodes (21): APP_DB, appdb(), CI_APPS, collect_preset_ids(), FIELD_ROLES, good(), has_preset_id(), LOCATOR_KEYS (+13 more)

### Community 389 - "loop3_fuzz_audit.rs"
Cohesion: 0.21
Nodes (13): down(), e102_cache_khop_uncached_khi_modifier_chot_vong_du_doan(), e102_cache_khop_uncached_khi_phim_tu_bom_chot_vong_du_doan(), fuzz(), Lcg, LETTERS, loop3_audit_fuzz_nhieu_hat_giong(), loop3_audit_fuzz_phim_thuong() (+5 more)

### Community 390 - "P6-EN-MODE-AUDIT — Trợ lý & dự đoán tiếng Anh: audit + đề xuất (vòng 42)"
Cohesion: 0.15
Nodes (12): 10. Vòng 46 (tiếp) — Pass E2 đối kháng + quét O(n²) toàn luật (2026-10-31), 11. Vòng 49-50 — MobaXterm 3-pass audit + panel che vùng gõ (2026-11-03), 1. Bản đồ đường tiếng Anh (đã trace từng nhánh), 2. Root cause đã fix (vòng 42), 3. Đề xuất (cần quyết định PO — không tự ý đổi), 4. Kiểm chứng, 5. Pass EN-1 (agent audit độc lập) — finding + fix (vòng 42), 6. Pass EN-2 (đối kháng 2 commit vòng 42) — finding + fix (vòng 42, 2026-10-31) (+4 more)

### Community 393 - "BdictDict"
Cohesion: 0.23
Nodes (7): BdictDict, parse_affix_groups(), parse_rep_pairs(), read_cstr(), u16_le(), u32_le(), decode_text()

### Community 394 - "name"
Cohesion: 0.19
Nodes (18): windows-msixbundle, steps, steps, steps, continue-on-error, if, name, run (+10 more)

### Community 395 - "ime_key"
Cohesion: 0.22
Nodes (9): ime_key, abi_version, ch, is_injected, is_repeat, key_down, mods, _reserved (+1 more)

### Community 396 - "English"
Cohesion: 0.20
Nodes (9): 1. Summary of Changes, 1. Tổng quan thay đổi, 2. Kiểm chứng, 2. Verification, 3. Giới hạn phạm vi, 3. Scope Limits, English, SF-1d · Ghi vết vàng adapter Linux (`trace_compose.c`) (+1 more)

### Community 397 - "Rà soát backlog theo tài liệu kế hoạch — 2026-11-08"
Cohesion: 0.29
Nodes (6): 1. Đã xử lý trong lượt rà soát này, 2. Cần chủ repo / bên ngoài (agent không tự làm được), 3. Cần người / thiết bị thật, 4. Rủi ro/hoãn đã ghi (không đổi, chờ điều kiện), 5. Tính năng mới đáng làm tiếp (agent làm được) — theo thứ tự đề xuất, Rà soát backlog theo tài liệu kế hoạch — 2026-11-08

### Community 398 - "eval.rs"
Cohesion: 0.14
Nodes (10): apply_func(), apply_op(), apply_unary(), eval(), eval_delimited(), MAX_DEPTH, MAX_TOKENS, precedence() (+2 more)

### Community 399 - "CloseHandle"
Cohesion: 0.16
Nodes (12): CloseHandle(), current_process_is_app_container(), CHILD_ENV, child_in_appcontainer(), env(), is_app_container(), own_app_id(), recv() (+4 more)

### Community 400 - "PLAN — Bộ gõ tiếng Việt mã nguồn mở thế hệ mới (Win · macOS · Linux)"
Cohesion: 0.04
Nodes (46): 0. Executive Summary, 1.1 Bảng tổng hợp, 1.2 Kế thừa & from-scratch — quyết định rõ ràng, 1.3 Ma trận bug kinh niên → kế hoạch xử lý (Đây là "bài toán thật" của dự án), 1. Phân tích 7 nguồn tham chiếu (Audit of sources), 2.1 Tầm nhìn & USP, 2.2 Personas & Jobs-to-be-done, 2.3 Backlog ưu tiên (MoSCoW) (+38 more)

### Community 401 - "sim_run_oracle"
Cohesion: 0.21
Nodes (11): learn_run(), len_bucket(), OracleStat, saved_on(), Sentence, sim_baseline_keys(), sim_run_oracle(), word_start() (+3 more)

### Community 402 - "TextVNServicesProvider"
Cohesion: 0.18
Nodes (3): rsi, TextVNServicesProvider, DocumentCheckServiceTests

### Community 403 - "EmojiPickerCore"
Cohesion: 0.14
Nodes (6): EmojiPickerCore, EmojiPickerResult, closed, commit, notOpen, redraw

### Community 404 - "classifier.rs"
Cohesion: 0.15
Nodes (9): accepts_latex_frac(), accepts_mathml(), accepts_unicode_math(), classify(), count_occurrences(), is_currency_span(), is_hard_reject(), is_unicode_math() (+1 more)

### Community 405 - "wl.rs"
Cohesion: 0.10
Nodes (11): arg_seconds(), H, main(), run(), Keymap, KEYMAP_FORMAT_XKB_V1, PURPOSE_PASSWORD, PURPOSE_PIN (+3 more)

### Community 406 - "cli/src/assist.rs"
Cohesion: 0.15
Nodes (16): ArcDict, builtin_default_flags_tone_error_and_no_dict_does_not(), cmd_assist(), cmd_score(), cmd_show(), data(), dic_flags_unknown_vietnamese_word_and_keeps_known_ones(), issue_json() (+8 more)

### Community 407 - "language.rs"
Cohesion: 0.06
Nodes (26): bang_du_lieu_dung_bat_bien_sap_xep_va_khong_chong_lan(), BuiltInEnDict, COMMON_EN_MISSPELLINGS, CONFIDENCE_BUILTIN_EN, damerau_osa(), qa_pnb_end_to_end_en_spelling_va_khong_bao_dong_gia(), classify(), classify_tokens() (+18 more)

### Community 408 - "rules_mac.rs"
Cohesion: 0.24
Nodes (9): AxSnapshot, classify(), first_hint(), is_terminal_hint(), MacProbeResult, none_ax_snapshot_is_fail_safe_unknown(), normalize_mac_app_id(), r1_through_r10_matrix_matches_swift() (+1 more)

### Community 409 - "bdict.rs"
Cohesion: 0.07
Nodes (29): AFF_HEADER_LEN, BDIC_MAJOR_V2, BDIC_SIGNATURE, build_test_bdict(), FIRST_AFFIX_IS_UNUSED, HEADER_LEN, LEAF_FOLLOWING_TERMINATOR, LEAF_NODE_ADDITIONAL_MASK (+21 more)

### Community 410 - "Ref"
Cohesion: 0.16
Nodes (3): run_guarded(), Tip_Impl, Ref

### Community 411 - "env"
Cohesion: 0.09
Nodes (22): AUTO_MODE, BLOCK, COMMIT, EVENT, GH_TOKEN, INPUT_MODE, INPUT_TAG, LISTING (+14 more)

### Community 413 - "GhostConfidenceInput"
Cohesion: 0.10
Nodes (24): DEV_TUNED_NOISE, DEV_TUNED_PRECISION_TENTHS, DEV_TUNED_SAVED_KEYS, PREDICT_LAMBDA_DEN, PREDICT_LAMBDA_NUM, PREDICT_MIN_CONFIDENCE, REJECTION_PENALTY_STEP, ghost_confidence_score() (+16 more)

### Community 414 - "worker_main"
Cohesion: 0.21
Nodes (9): en_us_neu_may_co_thi_provider_hoat_dong(), handle_job(), Job, MacSpellChecker, spawn_worker(), support_cached(), vi_neu_may_co_thi_duong_goi_khong_panic(), Worker (+1 more)

### Community 415 - "dictionary_budget.rs"
Cohesion: 0.18
Nodes (10): bo_voc_dyn_dictionary_truc_tiep_giong_ctx_dict(), bridge_dict_chuyen_tiep_dung_contains_va_suggest(), bridge_dict_voi_no_dictionary_co_tich_cac_duoc(), budget_khong_cho_phep_vuot_max_suggest(), contains_di_qua_trong_suot_va_khong_ton_ngan_sach(), CountingDictionary, dict_cham_thoi_gian_do_duoc_tang_theo_so_lan_goi(), elapsed_do_duoc_thoi_gian_dung_cho_suggest() (+2 more)

### Community 416 - "SessionCommand"
Cohesion: 0.05
Nodes (50): assist_show(), commit(), inline_show(), ipc(), loop5e_am_lenh_thiet_yeu_khong_vua_thi_loi_khong_bo(), loop5e_bien_arena_va_so_lenh(), loop5e_duong_vua_cho_khong_bo_gi(), loop5e_tran_bo_dan_khong_thiet_yeu_theo_thu_tu() (+42 more)

### Community 417 - "assist_1_confusions.rs"
Cohesion: 0.22
Nodes (5): check_vi(), gate_corpus_recall_tren_90_phan_tram_va_fp_bang_khong(), qa_pnb_nhom_ngu_canh_thanh_va_ranh_gioi(), read_ass_lines(), suggestions_of()

### Community 418 - "verify-rpm"
Cohesion: 0.14
Nodes (16): image, name, verify-rpm, include, suite, fail-fast, matrix, strategy (+8 more)

### Community 419 - "style_learning_100.rs"
Cohesion: 0.32
Nodes (16): drain_count(), learning_engine(), letter(), press(), s100_cap_200_tu(), s100_correction_note_va_drain(), s100_matrix_92_pairs(), s100_prediction_accept_hoc() (+8 more)

### Community 420 - "P6 — Dự đoán văn bản song ngữ (Tab / Ctrl + Space): nghiệp vụ & audit"
Cohesion: 0.40
Nodes (4): 1. Nghiệp vụ (hành vi chốt), 2. Audit 2026-10-25 — finding, 3. Kiểm chứng, P6 — Dự đoán văn bản song ngữ (Tab / Ctrl + Space): nghiệp vụ & audit

### Community 421 - "abnormal.rs"
Cohesion: 0.03
Nodes (30): abbrev_khong_nuot_tu_2_chu_cai_va_dau_cham_ngoac_kep(), check_sentence(), crlf_va_tab_khong_panic(), cu_m_lap_sat_ranh_gioi_cau(), double_negative_abnormal(), EmptyDict, input_cuc_dai_khong_treo_khong_panic(), ky_tu_nul_va_ky_tu_dieu_khien() (+22 more)

### Community 422 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 423 - "rsi5_rejection_penalty.rs"
Cohesion: 0.39
Nodes (12): accept_forgives_existing_penalty(), deterministic_integer_decay_releases_suppression(), explicit_reject_backspace_and_esc_suppresses_and_respects_r2_147(), find_prefix_with_ghost(), g8_privacy_blocks_recording_in_secure_terminal_passthrough_and_learning_off(), next_phrase_rejection_and_r2_173_ghost_equals_real_tab_parity(), opts_learning(), persistence_round_trip_via_snapshot_and_with_rejections() (+4 more)

### Community 424 - "core/src/lib.rs"
Cohesion: 0.06
Nodes (92): Action, ACTION_COMMIT, ACTION_PASS, ACTION_REPLACE, ACTION_RESTORE, auto_capitalize_after_dot_and_enter(), auto_capitalize_needs_space_after_dot(), auto_capitalize_only_first_letter_of_word() (+84 more)

### Community 425 - "register_and_activate_tsf"
Cohesion: 0.18
Nodes (16): activation_failure_text(), advice_for_failure(), advice_matches_real_cause(), append_register_log_tail(), e184_activation_failure_text_matches_cli_log(), is_e184_run(), read_log_tail(), register_and_activate_tsf() (+8 more)

### Community 426 - "properties"
Cohesion: 0.11
Nodes (18): default, maxItems, type, $comment, default, type, default, maximum (+10 more)

### Community 428 - "GhostSource"
Cohesion: 0.25
Nodes (8): GhostSource, EnModeStatic, EnModeTier0, Unshiftable, ViModeEnStatic, ViModeEnTier0, ViModeVnPersonal, ViModeVnStatic

### Community 429 - "`docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)"
Cohesion: 0.25
Nodes (7): 0. Cách chạy 1 app (không bỏ qua bước này), 1. Windows (20 app — `P1-5 §3`), 2. macOS (20 app — `P2-5 §3`), 3. Linux (20 app — `P3-6 §3`), 4. Ghi chú bắt buộc khi điền bảng, 5. Tóm tắt release candidate, `docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)

### Community 430 - "P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05)"
Cohesion: 0.25
Nodes (7): F1 — "uong" tự thành "ương" (phá chuẩn UniKey 20 năm), F2 — xung đột OS-IME trên TSF-bypass apps (MobaXterm), F3 — username `truong.giap` bị bind, F4 — dead-key Windows (`Ctrl+'`, `Ctrl+` + letter…), F5 — panel popup hiện liên tục che vùng gõ, P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05), Tổng hợp gate tests mới (vòng 55)

### Community 431 - "ime_context"
Cohesion: 0.22
Nodes (9): ime_context, abi_version, app_id, caps, element_name, enabled, field_role, hint (+1 more)

### Community 432 - "Dictionary"
Cohesion: 0.13
Nodes (5): Dictionary, EnchantSpellChecker, MacSpellChecker, WindowsSpellChecker, Mapping

### Community 433 - "store_notes.rs"
Cohesion: 0.17
Nodes (20): clip(), compose(), is_code(), keeps_windows_and_common_lines_only(), last_entry_and_missing_version(), limit_cuts_at_block_then_sentence(), MAX_DESCRIPTION, MAX_NOTES (+12 more)

### Community 434 - "rules_win.rs"
Cohesion: 0.16
Nodes (10): address_or_search(), classify(), contains(), ControlType, known(), lower(), ProbeResult, role() (+2 more)

### Community 435 - "learning_curve.rs"
Cohesion: 0.42
Nodes (11): delta(), engine(), khong_hoc_rac_ban_phim_nhung_hoc_tu_that_va_viet_tat(), peek_khong_tieu_thu_delta(), press(), rsi_delta_cac_luot_drain_cong_lai_bang_snapshot(), space(), tab() (+3 more)

### Community 436 - "gen_vocab.rs"
Cohesion: 0.22
Nodes (4): complete_vn_word(), v(), VN_SYLLABLES_DATA, vn_syllables_sorted()

### Community 437 - "register_wow64_mirror"
Cohesion: 0.24
Nodes (11): icon_path(), register_wow64_mirror(), registration_owned_by(), registration_owned_by_dir(), Scope, unregister_wow64_mirror(), unregister_wow64_mirror_if_owned(), wow_clsid_key() (+3 more)

### Community 438 - "DocumentPreviewState"
Cohesion: 0.16
Nodes (13): DocumentPreviewSheet, DocumentPreviewState, DocumentPreviewView, .body, [0.2.66] — 2026-11-07, Added, Changed, Fixed (+5 more)

### Community 439 - "path"
Cohesion: 0.14
Nodes (9): e255_all_win32_callbacks_guarded_by_catch_unwind_and_try_borrow_pnb(), has_catch_unwind_near(), prod_source(), src_dir(), add_splits_from(), run(), add_curated(), add_splits_from() (+1 more)

### Community 440 - "EventTapController"
Cohesion: 0.05
Nodes (22): CGFlagMapper, EventTapController, .currentFrontAppID, .isActive, .isSelfDisabled, TapCallback, TapDecision, pass (+14 more)

### Community 441 - "3. Checklist REVIEW CHUYÊN GIA (người viết tự chạy trước; người review chạy ĐỘC LẬP)"
Cohesion: 0.11
Nodes (18): 0. Vì sao có tệp này — bài học 0.2.105 (QA-106, E147–E150), 1. Thang mức độ & phán quyết, 2. Definition of Ready (DoR) — chỉ `board claim` khi ĐỦ, 3.1 Nghiệp vụ (Business) — "làm đúng việc", 3.2 Đúng & bền (Correctness / Robustness), 3.3 Giao diện (UI — nhìn thấy), 3.4 Trải nghiệm (UX — dùng thấy), 3.5 Hiệu năng (Performance) — đo bằng số, không cảm tính (+10 more)

### Community 443 - "DreamRsiStat"
Cohesion: 0.21
Nodes (12): base_run(), check_dream_rsi(), dream_rsi_gate_duot_bien_ghost_sai(), dream_rsi_oracle_run(), dream_rsi_report(), dream_rsi_sim_deterministic(), dream_rsi_sim_khong_lech_dich_va_giu_bat_bien(), DreamRsiStat (+4 more)

### Community 444 - "assist_on_demand.rs"
Cohesion: 0.34
Nodes (12): ctrl_space(), decisions(), down(), MOD_CTRL, Os, reports(), session(), sf19_cau_sach_va_o_mat_khau_khong_bang() (+4 more)

### Community 445 - "os_spell.rs"
Cohesion: 0.07
Nodes (22): BREAKER_COOLDOWN_MS, breaker_trip_va_phuc_hoi(), CALL_TIMEOUT_MS, ComApartment, create_checkers(), EN_LANG_TAGS, first_error_start(), handle_job() (+14 more)

### Community 446 - "test-linux-distro-matrix.sh"
Cohesion: 0.47
Nodes (9): cleanup(), distro_fcitx5_e2e(), distro_ibus_install(), distro_ibus_portable(), distro_system_install(), fail(), new_test_home(), test-linux-distro-matrix.sh script (+1 more)

### Community 447 - "AppSpellProvider"
Cohesion: 0.23
Nodes (3): appSpellContainsCallback(), AppSpellProvider, appSpellSuggestCallback()

### Community 448 - "tsf-min/src/register.rs"
Cohesion: 0.20
Nodes (16): activate(), clsid_key(), com_init(), dll_path(), guid_str(), ILOT_DEFPROFILE, install(), install_layout_or_tip() (+8 more)

### Community 449 - "default"
Cohesion: 0.13
Nodes (15): altgr_enabled, chord_timeout_ms, clipboard_smart_paste, custom_keybindings, hotkeys, hud_pause_ms, leader_key, output_mode (+7 more)

### Community 450 - "macos-app/Sources/CTextVNFFI/include/textvn_ffi.h"
Cohesion: 0.09
Nodes (22): ime_assist_plan_v1, ime_assist_result_v1, ime_compose_plan_v1, ime_context_v1, ime_document_edit_v1, ime_document_policy_v1, ime_document_report, ime_emoji_detail_v1 (+14 more)

### Community 451 - "emoji_picker.c"
Cohesion: 0.28
Nodes (11): drop_core(), lc_emoji_close(), lc_emoji_format_aux(), lc_emoji_handle_key(), lc_emoji_init(), lc_emoji_open(), lc_emoji_pick_index(), lc_is_emoji_hotkey() (+3 more)

### Community 452 - "inputs"
Cohesion: 0.11
Nodes (18): default, description, required, default, description, type, channels, dry_run (+10 more)

### Community 453 - "with"
Cohesion: 0.14
Nodes (14): linux, runs-on, steps, timeout-minutes, with, components, if-no-files-found, merge-multiple (+6 more)

### Community 454 - "English"
Cohesion: 0.10
Nodes (21): Contributing and license, Emoji, English, Everyday shortcuts, Frequently asked questions, How is it different from UniKey, EVKey and OpenKey?, Install, Install on Linux (+13 more)

### Community 456 - "assist_kill_switch.rs"
Cohesion: 0.27
Nodes (8): autofix_armed(), imk_session(), SENTENCE, sf16c_khoa_sao_van_la_che_do_viet_anh(), sf16c_kill_switch_tat_khong_hen_tu_sua_va_bat_lai_nhu_cu(), sf16c_tat_sau_khi_hen_thi_timer_khong_sua(), state(), typed()

### Community 457 - "test-linux-el8-package.sh"
Cohesion: 0.47
Nodes (9): cleanup(), el8_install(), el8_portable(), el8_system_install(), el8_wayland_live_portable(), fail(), new_el8_home(), test-linux-el8-package.sh script (+1 more)

### Community 458 - "phrase_repeat.rs"
Cohesion: 0.11
Nodes (7): bat_lap_cum_2_tu_suggestion_only(), check(), check_window(), EN_SKIP_WORDS, IMPERATIVE_AFTER, PHRASE_WHITELIST, VI_SKIP_WORDS

### Community 459 - "e163_config_init_pnb.rs"
Cohesion: 0.38
Nodes (6): config_file(), e163_am_init_khong_ghi_de_tep_nguoi_dung(), e163_bien_tep_rong_van_la_da_ton_tai_va_init_lap_khong_doi(), e163_duong_init_tao_tep_toi_thieu_va_mac_dinh_cong_ty_ap_duoc(), run(), sandbox()

### Community 460 - "predict_impl"
Cohesion: 0.16
Nodes (17): build_heavy_index(), HeavyIndex, is_ext_of(), mode_index(), ModeIndex, PoolMode, EnOnly, VnOnly (+9 more)

### Community 461 - "conflict_notice.rs"
Cohesion: 0.22
Nodes (11): balloon_text(), ConflictSummary, e70_balloon_text_fits_shell_limit(), e70_notify_once_per_conflict_set(), e70_summarize_keeps_only_conflicts_and_skips_ctrl_shift(), HANDLED_ELSEWHERE, JSON, MARKER_FILE (+3 more)

### Community 462 - "syllable_spelling.rs"
Cohesion: 0.18
Nodes (14): check_sentence_with(), check_sentence_with_kiem_tra_ca_dau_cau_va_spelling(), abnormal_inputs_never_panic_and_stay_silent_on_unknowns(), CLEAN, clean_corpus_fpr_at_most_half_percent(), clean_sentences(), EXTRA, injected_tone_errors_are_caught() (+6 more)

### Community 463 - "lc_key_gate"
Cohesion: 0.19
Nodes (23): lc_gate_key, code, state, sym, lc_key_gate, count, enter, forwarded (+15 more)

### Community 464 - "MathEngine"
Cohesion: 0.15
Nodes (7): AppGuard, MathConfig, is_math_boundary(), is_non_text_latex_cmd(), is_word_boundary(), MathEngine, MAX_WORD_BUF

### Community 465 - "p11_math_toggle.rs"
Cohesion: 0.35
Nodes (10): math_default_off_normal_typing_unchanged(), math_enabled_passthrough_counts_keys_typed_once(), math_span_suspends_telex_and_counts_once(), math_sticky_boundary_expands_alias(), math_sticky_command_suspends_telex(), math_sticky_inline_eval(), math_toggle_off_resets_armed_chord(), opts_with_math() (+2 more)

### Community 466 - "outputs"
Cohesion: 0.18
Nodes (11): plan, channels, ppa_revision, publish, ref, series, tag, if (+3 more)

### Community 467 - "read_msix_bytes"
Cohesion: 0.16
Nodes (18): arm_w1_pe_machine_doc_dung_kien_truc(), arm_w6_msixbundle_x64_arm64(), build_synthetic_pe(), build_zip(), fake_msix_archive(), fake_msix_zip_bytes(), fake_pe(), fake_png() (+10 more)

### Community 468 - ".new"
Cohesion: 0.14
Nodes (19): dl_worker_main(), DlCmd, en_us_neu_may_co_thi_provider_hoat_dong(), feature_tat_thi_fail_open_toan_phan(), handle_job(), Job, runtime_enchant_probe_nhieu_ngon_ngu_lien_tiep_khong_crash(), runtime_tx() (+11 more)

### Community 469 - "Hướng dẫn Emoji & ký hiệu TextVN / TextVN Emoji & symbol guide"
Cohesion: 0.18
Nodes (11): Biểu tượng (165), Công việc (242), Cảm xúc (167), Cử chỉ (178), Emoticon ASCII / ASCII emoticons, EN, Hoạt động (479), Hướng dẫn biểu tượng cảm xúc (emoji) và ký hiệu / TextVN Emoji & symbol guide (+3 more)

### Community 470 - "eval_leak.rs"
Cohesion: 0.25
Nodes (12): biz2_eval_leak_quet_ca_corpus_dev(), biz_1_scan_quet_cay_dem_dung_ro_ri_va_loi_khi_mat_tap_danh_gia(), cli(), content_lines(), data_ngrams(), LEAK_N, leak_sources(), leaks() (+4 more)

### Community 471 - "BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)"
Cohesion: 0.14
Nodes (14): 1.1. Hiện trạng Git & Trạng thái nhánh, 1.2. Nhận định từ Chuyên gia Kiểm toán, 1. TỔNG QUAN TÌNH TRẠNG REPOSITORY & CÁC COMMIT MỚI NHẤT, 2. MA TRẬN ĐÁNH GIÁ RỦI RO & BẢNG TỔNG HỢP DEFECTS, 5.1. Ký số Windows (Authenticode qua SignPath Foundation / Azure Trusted Signing), 5.2. Ký số & Notarization macOS (Apple Developer ID Application & Installer), 5.3. Ký số & Phân phối Linux (GPG, PPA, COPR, AUR, Flatpak), 5. LỘ TRÌNH KÝ SỐ CHÍNH THỨC & SẴN SÀNG CHO MỌI NGƯỜI DÙNG (+6 more)

### Community 472 - "CF-01 lớp 3 (E206) — DFMEA · DRBFM · 5 Why 1 How"
Cohesion: 0.22
Nodes (8): 1. Hiện tượng, 2. Nghiệp vụ CF-01 (bắt buộc) — lớp 3, 3. 5 Why, 4. 1 How, 5. Test (P/N/B + xuyên suốt), 6. DFMEA, 7. DRBFM, CF-01 lớp 3 (E206) — DFMEA · DRBFM · 5 Why 1 How

### Community 473 - ".get"
Cohesion: 0.29
Nodes (11): arm_w2_def_files_va_args_hop_le(), build_arm64x_cli(), BuildArm64xArgs, parse_build_arm64x_args(), pe_forwarded_exports(), pe_imports_bytes(), pe_is_arm64x(), PeView<'a> (+3 more)

### Community 474 - "ime_os_spell_v1"
Cohesion: 0.10
Nodes (16): builtin_dictionary_flags_tone_errors_without_os_provider(), builtin_dictionary_is_silent_on_clean_and_abnormal_input(), check_v1_issues(), CSpellProvider, e29_am_double_space_auto_fixable_moi_vao_plan(), e29_am_end_bang_len_hop_le_con_end_len1_bi_bo(), e29_am_plan_issues_bo_raw_hong_khong_panic(), explicit_fix_all_skips_ambiguous_spelling_but_applies_confident_ones() (+8 more)

### Community 475 - "options_from_config"
Cohesion: 0.07
Nodes (62): Còn lại, EN, Item 1b — Linux on the shared comparator (owner approved 2026-11-29), Item 2a — ghost text emitted from `Session::event` (2026-11-29), Item 2b-2 — idle timer + show/hide of the suggestion panel in the session (DONE 2026-11-29), Item 2b-3 — Mode 2 whole-sentence auto-fix in the session (DONE 2026-11-29), Item 2b-4 — one-step undo + Ctrl+Space fix-then-predict in the session (DONE 2026-11-29), Kế hoạch mục 2b — Trợ lý trong session (khảo sát 2026-11-29) (+54 more)

### Community 476 - "Option"
Cohesion: 0.19
Nodes (13): check_instance_mutex(), collect_windows_env_summary(), detect_windows_conflict_name(), fcitx5_ctrl_shift_taken(), fcitx5_key_is_ctrl_shift(), format_windows_version(), linux_fcitx5_ctrl_shift_taken(), parse_fcitx5_version() (+5 more)

### Community 477 - "linux-distro-matrix"
Cohesion: 0.15
Nodes (14): image, label, mode, tag, linux-arm64-distro-matrix, name, needs, runs-on (+6 more)

### Community 478 - "ime_result"
Cohesion: 0.20
Nodes (10): ime_result, abi_version, action, cursor_left, delete_count, flags, insert, insert_len (+2 more)

### Community 479 - "overlay.rs"
Cohesion: 0.04
Nodes (61): MAX_OVERLAY_SENTENCE_CHARS, OVERLAY_IDLE_MS, ActionSink, Anchor, AWAY_TICKS, brand1_chu_tong_ket_dung_truoc_nut_sua_tat_ca(), CandidateOverlay, COLOR_BG (+53 more)

### Community 480 - "P0-7 — TASKS: `textvn-session` + ARM (WBS cho nhiều agent)"
Cohesion: 0.10
Nodes (21): 1. Vai trò, 2. Definition of Ready (DoR) — chỉ `claim` khi ĐỦ, 3. Definition of Done (DoD) — task chỉ `release --status done` khi ĐỦ, 4.1 Đúng (correctness), 4.2 Nhất quán 3 OS (parity), 4.3 Bảo mật & riêng tư, 4.4 Hiệu năng & Dream RSI, 4.5 ARM (+13 more)

### Community 481 - "press"
Cohesion: 0.26
Nodes (11): abnormal_fuzz_tong_hop_bat_bien(), abnormal_peek_khong_doi_ket_qua_phim_that(), char_key(), ctrl_space(), learned_words(), press(), r2_141_co_het_han_sau_mot_phim(), r2_144_ctrl_space_khi_du_doan_tat_van_hoan_tat_theo_yeu_cau() (+3 more)

### Community 482 - "discover.rs"
Cohesion: 0.10
Nodes (15): collect_system_dirs(), DictBackend, DirKind, FallbackSpellChain, LangKind, matches_lang_file(), push_firefox_profile_dirs(), push_libreoffice_ext_dirs() (+7 more)

### Community 483 - "field_detect_abi.rs"
Cohesion: 0.11
Nodes (17): cstr_opt(), ime_field_classify_linux_impl(), ime_field_classify_mac_impl(), ime_field_is_terminal_linux_impl(), ime_field_is_terminal_mac_impl(), ime_field_normalize_app_id_mac_impl(), sf6_abi_macos_terminal_classify_and_normalize(), write_cstr() (+9 more)

### Community 485 - "SessionEvent"
Cohesion: 0.07
Nodes (30): ResetKind, App, Focus, FocusReturn, Toolkit, ToolkitUnseen, SessionEvent, AssistAction (+22 more)

### Community 486 - "P3-6 — TEST PLAN (Linux) — Solution chi tiết"
Cohesion: 0.18
Nodes (10): 1. Ma trận test, 2. Corpus Linux — `corpus/linux/` (mục tiêu ≥ 300 case, định dạng `P0-4`), 3. App matrix Linux (20 app — đủ 3 framework), 4.1 Smoke (PR), 4. AT-SPI driver — `tools/linux/atspi-driver`, 5. Perf (ngưỡng — `PLAN §5.5`), 6. Release gate (RC Linux), 7. Manual checklist (trước RC — ghi `docs/release/rc-checklist-linux.md`) (+2 more)

### Community 487 - "items"
Cohesion: 0.25
Nodes (8): $comment, default, items, type, items, maxItems, minItems, custom_keybindings

### Community 488 - "ComposePolicy"
Cohesion: 0.08
Nodes (35): ComposePolicy, .LINUX, .TSF, BOTH, doc(), key(), run(), session() (+27 more)

### Community 489 - "style_consolidate.rs"
Cohesion: 0.30
Nodes (11): cat_tran_va_tia_duoi_count_mot(), chia_doi_khi_co_muc_dat_nguong_va_idempotent(), consolidate(), e(), gop_trung_cong_count_idle_lay_min_sap_giam_dan(), STYLE_DECAY_AT, STYLE_ONEOFF_KEEP, STYLE_ONEOFF_TRIGGER (+3 more)

### Community 490 - "windows-hook/src/lib.rs"
Cohesion: 0.06
Nodes (36): a_fast_callback_resets_slow_streak(), auto_only_processes_hook_owned_nonsecure_focus(), callback_budget_matrix(), CallbackDecision, classify_origin(), classify_origin_for_run(), decide_full_truth_table(), e209_phim_alt_khong_lam_mat_cau() (+28 more)

### Community 491 - "Id"
Cohesion: 0.21
Nodes (15): available_languages(), msg_send_available_languages(), msg_send_check_spelling(), msg_send_close_spell_document(), msg_send_count(), msg_send_guesses(), msg_send_object_at(), msg_send_responds_to() (+7 more)

### Community 492 - "HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI)"
Cohesion: 0.15
Nodes (12): Bằng chứng, Các phương án, Evidence, HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI), HY-PLAN-2026-12-01 — Minutes of the consultation & decision on 5 post-COMPAT-3 proposals (EN), Hành động tiếp theo, Kết quả biểu quyết (hạn 2026-12-01T10:30:00Z), Next actions (+4 more)

### Community 493 - "remove_added_languages"
Cohesion: 0.22
Nodes (15): added_language_removable(), argv(), is_input_method_value(), languages_added_marker_path(), languages_missing(), languages_without(), parse_languages_marker(), read_languages_added() (+7 more)

### Community 494 - "P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15"
Cohesion: 0.25
Nodes (7): 0. Kết quả đối chiếu với handoff, 1. Vòng 16 — SA/QA, 2. Vòng 17 — Audit (license/privacy/AV), 3. Vòng 18 — PO/UX, 4.1 Bổ sung (2026-10-21, sau khi CI báo đỏ), 4. Kết luận, P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15

### Community 495 - "diacritic_typo.rs"
Cohesion: 0.16
Nodes (13): base_group(), bat_ca_cau_corpus_that_moi_nhat(), bat_sai_dau(), check(), giu_hoa_thuong(), has_diacritic(), khong_beu_tu_hop_le_tung_o_bang_typos(), MAX_UNKNOWN_TOKENS (+5 more)

### Community 496 - "common_words.rs"
Cohesion: 0.12
Nodes (27): as_old_style(), charset_times_method_matrix_types_correctly(), encode_anchors_match_legacy_tables(), engine(), keys_for(), tone_keys(), type_word(), vowel_parts() (+19 more)

### Community 497 - "DocumentEditItem"
Cohesion: 0.17
Nodes (10): DocumentCheckEngine, DocumentCheckOutcome, clean, failed, hasEdits, tooLong, DocumentEditItem, EN (+2 more)

### Community 498 - "number_vn.rs"
Cohesion: 0.15
Nodes (9): civil_from_days(), days_since_epoch_now(), DIGITS, find_date_shorthand(), find_number_shorthand(), ngay_thang_nam_din_hinh(), read_triple(), read_vnd_words() (+1 more)

### Community 500 - "rsi3b_decay.rs"
Cohesion: 0.39
Nodes (6): count(), profile(), rsi3b_doi_chu_de_tu_moi_vuot_tu_cu_bo_hang(), rsi3b_dung_lai_reset_idle_khong_dung_thi_chia_doi_sau_moi_chu_ky(), rsi3b_idle_qua_tep_cau_hinh_va_tep_cu_khong_co_idle(), with_idle()

### Community 501 - "P0-11 — Kế hoạch chi tiết: bảng gợi ý emoji khi gõ `:`, Bảng Emoji đầy đủ từ khay, gộp "Gõ tắt & Từ điển""
Cohesion: 0.14
Nodes (13): 0. Hiện trạng (đã kiểm trên main `ea86a166`), 1.1 Khi nào HIỆN / CẬP NHẬT / ẨN, 1.2 Phím khi bảng ĐANG HIỆN (session nuốt — adapter không tự quyết), 1.3 Lệnh ra adapter, 1.4 Dream RSI (G19) + hiệu năng, 1.5 Test P/N/B (`session/tests/emoji_inline_pnb.rs`, chạy với `ComposePolicy::TSF`, `LINUX` và IMK), 1. EMOJI-6a — Máy trạng thái "gợi ý emoji khi gõ `:`" trong `textvn-session` (MỘT nguồn, 3 OS), 2. EMOJI-6b/c/d — Adapter VẼ bảng inline (chỉ vẽ + chuột; không quyết nghiệp vụ) (+5 more)

### Community 502 - "rules_linux.rs"
Cohesion: 0.25
Nodes (15): ATSPI_FLAG_PASSWORD, AtspiSnapshot, chat_apps_and_elements_select_backspace_type(), classify(), has_word_icase(), is_terminal_app(), LinuxProbeResult, none_snapshot_is_fail_safe_unknown() (+7 more)

### Community 503 - "readme_download_links.rs"
Cohesion: 0.38
Nodes (10): check_half(), DOWNLOAD, download_link_check_catches_mixed_or_missing_files(), e237_docs_do_not_advertise_unwired_math_keys(), links(), read(), readme_download_links_point_to_one_released_version(), stated_version() (+2 more)

### Community 504 - "CachedFormulaStore"
Cohesion: 0.19
Nodes (7): CachedFormula, CachedFormulaStore, clear_works(), ClipboardWatcher, latest_wins(), MAX_PAYLOAD, store_and_get()

### Community 505 - "r2_171_caps_after_enter_reset.rs"
Cohesion: 0.29
Nodes (13): auto_capitalize_off_is_untouched(), caps_after_enter_survives_toolkit_reset(), caps_after_enter_without_reset_unchanged(), double_reset_after_enter_still_capitalizes(), enter(), enter_then_click_elsewhere_does_not_capitalize(), opts(), other_tails_with_control_chars_still_rejected() (+5 more)

### Community 506 - "lookup_shortcode"
Cohesion: 0.16
Nodes (12): EmojiUiState, apply_context_boost(), emoji_ghost_for_chars(), emoji_ghost_for_prefix(), EmojiContext, EMPTY_EMOJI_CTX, fold_char(), fold_search_key() (+4 more)

### Community 507 - "src/toggle_corpus.rs"
Cohesion: 0.13
Nodes (14): CorpusEvent, CorpusKey, CorpusStep, DEFAULT_GAP_MS, events(), parse(), parse_step(), run_session() (+6 more)

### Community 508 - "name"
Cohesion: 0.26
Nodes (13): steps, steps, linux-common-sanitizers, steps, steps, name, runs-on, steps (+5 more)

### Community 509 - "ime_session_out_v1"
Cohesion: 0.27
Nodes (16): ime_session_set_context(), ime_session_cmd_v1, cmd_text(), am_emoji_inline_tat_bang_config_khong_show(), am_khong_show_sau_a_hai_cham_va_secure(), cmd_text(), cmds_of(), ctx_ok() (+8 more)

### Community 510 - "reg_read_string"
Cohesion: 0.17
Nodes (16): ctf_category_keys(), ctf_layout_matches_tsf_registry_schema(), ctf_profile_key(), do_status(), is_arm64_host(), is_arm64_native_machine(), machine_profile_metadata_ok(), profile_metadata_ok() (+8 more)

### Community 511 - "[0.2.93] — 2026-11-27"
Cohesion: 0.22
Nodes (9): [0.2.93] — 2026-11-27, Added, Docs, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing, Tài liệu / Docs (+1 more)

### Community 514 - "e8_emoji_picker.rs"
Cohesion: 0.23
Nodes (15): am_gio_12_30(), am_ky_tu_truoc_colon_la_chu(), am_math_span(), am_o_mat_khau_terminal_passthrough(), am_shortcode_da_dong(), am_std_scope_va_url(), apply(), bien_1_ky_tu_sau_colon_van_mo() (+7 more)

### Community 515 - "cli"
Cohesion: 0.18
Nodes (16): agent_of(), allowed_flags(), append(), Args, board_lines_text(), cli(), cmd_branches(), copy_flags() (+8 more)

### Community 516 - "jobs"
Cohesion: 0.12
Nodes (16): jobs, linux-arm64, linux-riscv64, macos, windows-arm64, name, runs-on, steps (+8 more)

### Community 517 - "P0 — REVIEW LOG (Phần 0: Nền tảng chung)"
Cohesion: 0.33
Nodes (5): Cross-check checklist (Review 2) — kết quả, P0 — REVIEW LOG (Phần 0: Nền tảng chung), REVIEW 1 — *Đúng & Đủ* (2026-09-27), REVIEW 2 — *Nhất quán & Sẵn sàng* (2026-09-27), Review tổng thể đợt 3 (full sweep 34 file docs + tiếp nhận scaffold) — 2026-09-27

### Community 518 - "e7_emoji_context.rs"
Cohesion: 0.26
Nodes (8): apply(), e2e_emoticon_cung_hoc_ngu_canh(), e2e_hoc_ngu_canh_va_boost(), e2e_khong_hoc_tu_1_ky_tu_hoac_so(), e2e_search_binh_thuong_khong_doi_khi_khong_co_ctx(), e2e_tu_khac_khong_boost(), engine(), type_str()

### Community 519 - "os_linux.rs"
Cohesion: 0.16
Nodes (12): BACKEND_ORDERING, DL_INIT_TIMEOUT, DL_PROBE_TIMEOUT, DL_WORK_TIMEOUT, dlsym(), MAX_SUGGEST_RESULTS, PROBE_TIMEOUT, SUGGEST_BUDGET (+4 more)

### Community 520 - "e50_audit_edge.rs"
Cohesion: 0.36
Nodes (8): e50_multiple_en_words_in_sequence(), e50_no_restore_when_not_needed(), e50_restore_then_another_en_word(), e50_restore_then_immediate_typing(), e50_unikey_dd_after_restore(), e50_vietnamese_after_restore(), type_and_get(), type_keys()

### Community 521 - "next_phrase_matches_impl"
Cohesion: 0.17
Nodes (19): collect_phrase_matches(), du_lieu_phrases_invariant(), en_phrase_rows(), loop2_next_phrase_personal_stack_words(), may_end_two_word_phrase(), next_phrase_matches_impl(), office_phrase_rows(), parse_phrase_rows() (+11 more)

### Community 522 - "linux-arm64"
Cohesion: 0.24
Nodes (11): strategy, strategy, linux-arm64, name, runs-on, strategy, timeout-minutes, os (+3 more)

### Community 523 - "cmd_watch"
Cohesion: 0.36
Nodes (7): cmd_watch(), g26_line(), g26_tep_bi_viet_lai_thi_dung_ts_khong_danh_thuc_ca_lich_su(), g26_watch_chi_danh_thuc_su_kien_moi_cua_agent_khac(), new_lines(), print_event(), WatchCursor

### Community 525 - "e79_ghost_keyup_pnb.rs"
Cohesion: 0.18
Nodes (16): COMMA, deferred(), down(), e79_am_doi_o_giua_key_down_va_key_up_khong_ve_chu_co_noi_dung(), e79_am_key_up_phim_khac_khong_ve_khong_mat_luot_hoan(), e79_am_phim_moi_huy_luot_hoan_cu(), e79_bien_hai_luot_hoan_chong_nhau_chi_luot_sau(), e79_bien_key_up_khong_co_luot_hoan() (+8 more)

### Community 526 - "A. WINDOWS"
Cohesion: 0.12
Nodes (17): A10. [TRUNG] COM callback `ActivateEx`/`Deactivate`/`OnSetFocus` không bọc `catch_unwind` (tip.rs:90-124,174-183) — panic thoát qua ABI = abort host (Notepad/Chrome). Nhánh `try_borrow_mut` fail tại ActivateEx: Advise đã thực hiện nhưng cookie không lưu → Deactivate không Unadvise (leak tới hết thread). **Fix:** catch_unwind như `DoEditSession`; borrow-fail trả `Err(E_FAIL)`., A12. [TRUNG] Uninstaller per-user non-elevated: `schedule-delete` (PFO) luôn ACCESS_DENIED → `.old-*` sót vĩnh viễn (register.rs:793-834). **Fix:** RunOnce như uninstall.ps1 portable đã làm., A13. [THẤP] Đa user với bản máy: user B còn per-user override trỏ DLL đã xoá; CLI cũng bị xoá → không tự lành (main.rs:601-603 return sớm). Fix dài hạn: marker machine-level yêu cầu tray user B tự unregister khi thấy path chết., A14. [THẤP] `reg_value_names` buffer 512 u16 — value dài hơn 511 ký tự, A15. [THẤP] `show_activation_refused_notice_once` (main.rs:337-351) ghi marker, A16. [THẤP] `compose`/`replay` — (đã soát, chỉ ghi nhận) replay post đúng, A1. [CAO] ILOT spec cho bàn phím Windows tự gắn thiếu tiền tố `0x` (R2-100) 🔎, A2. [CAO] Mirror WOW64 CTF cho **HKCU** là đường registry chết 🔎 (+9 more)

### Community 527 - "e57_word_sync_fca.rs"
Cohesion: 0.31
Nodes (8): backspace_pops_word_buf(), backspace_resets_armed_chord(), caret_moved_clears_word(), engine_sticky(), eval_span_keeps_boundary_chars(), failed_eval_does_not_stick(), inline_eval_delete_excludes_closing_eq(), word_is_command_includes_inline_eval()

### Community 528 - "Khắc phục sự cố TextVN (Troubleshooting)"
Cohesion: 0.18
Nodes (11): 1. Xuất gói chẩn đoán (30 giây), 2. Xung đột bộ gõ (gõ lặp chữ, mất dấu, phím V/E không phản hồi), 3. Bảng mã lỗi đầy đủ, 4. Linux: phụ thuộc theo distro, 5. Windows: doanh nghiệp, LTSC, portable, quyền quản trị, 6. Báo lỗi, Giới hạn đã biết khi gõ trên Linux, Gói ZIP chứa gì (+3 more)

### Community 529 - "English"
Cohesion: 0.18
Nodes (11): 1. Export a diagnostic bundle (30 seconds), 2. IME conflicts (doubled characters, lost diacritics, V/E toggle not responding), 3. Complete error-code table, 4. Linux: dependencies per distribution, 5. Windows: enterprise, LTSC, portable, administrator rights, 6. Reporting a bug, English, Known typing limitations on Linux (+3 more)

### Community 530 - "diag_summary.rs"
Cohesion: 0.43
Nodes (6): build_issue_summary(), e70_redact_handles_unicode_usernames(), e70_summary_keeps_only_zip_name_and_redacts_user(), e70_summary_without_findings(), redact_token(), redact_user_tokens()

### Community 531 - "vk"
Cohesion: 0.18
Nodes (11): apply_checked(), backspace_removes_exactly_one_visible_char(), e84_du_lieu_am_tiet_vn_khong_chua_tu_en_ngoai_tu_dien(), engine_never_overflows_result_or_eats_existing_text(), held_key_after_toned_word_keeps_previous_text(), key_event(), Lcg, letters() (+3 more)

### Community 532 - "EmojiPickerKey"
Cohesion: 0.18
Nodes (11): EmojiPickerKey, backspace, char, down, enter, escape, left, right (+3 more)

### Community 536 - "ScrollWheelModifier"
Cohesion: 0.24
Nodes (3): ScrollWheelModifier, View, WheelView

### Community 537 - "ThreadState"
Cohesion: 0.08
Nodes (6): config_file_path(), ThreadState, AppDb, AssistAutoFix, Off, Safe

### Community 538 - "sf23b_session_only.rs"
Cohesion: 0.18
Nodes (11): code(), DRIVE, e129_moi_su_kien_session_dung_mot_dong_ho(), e130_phim_qua_session_drain_ho_so_hoc_len_khay(), e131_session_la_may_trang_thai_ctrl_shift_duy_nhat_ke_ca_key_trace(), EDIT_SESSION, fn_body(), KEY_EVENT (+3 more)

### Community 539 - "tray/src/ui_strings_generated.rs"
Cohesion: 0.01
Nodes (336): ALREADY_RUNNING_BODY_WIN, ALREADY_RUNNING_TITLE_WIN, ASSIST_AUTO_FIX_VALUES, ASSIST_AUTOFIXED_SENTENCE_WIN, ASSIST_AUTOFIXED_WIN, ASSIST_IDLE_MS_DEFAULT, ASSIST_KEYS_HINT, ASSIST_KEYS_HINT_ALL (+328 more)

### Community 540 - "ime_result"
Cohesion: 0.20
Nodes (10): ime_result, abi_version, action, cursor_left, delete_count, flags, insert, insert_len (+2 more)

### Community 541 - "ObjGuard"
Cohesion: 0.21
Nodes (4): ClassFactory, ObjGuard, KeySink, KeyTraceSink

### Community 543 - "u9b_d_os_strings.rs"
Cohesion: 0.26
Nodes (10): CASES, catalog(), MAC, placeholders(), u9b_d_linux_hai_tep_gtk_khong_chep_chu_va_aux_emoji_giu_cau_cu(), u9b_d_linux_khong_con_printf_hay_backtick(), u9b_d_linux_moi_muc_co_mat_va_cho_giu_khop_ma_goi(), u9b_d_mac_cho_giu_khop_ma_swift_va_khong_printf_backtick() (+2 more)

### Community 544 - "InlineEmoji"
Cohesion: 0.13
Nodes (10): InlineEmoji, InlineKey, Accept, Eat, Pass, InlineRefresh, Hide, Same (+2 more)

### Community 545 - "emoji_shortcode_qa108.rs"
Cohesion: 0.22
Nodes (6): emoticon_lookup(), p_emoticon_lookup_duoi_chuoi(), numbered(), qa108_am_emoticon_dung_nghia(), qa108_am_khong_con_shortcode_danh_so_hang_loat(), qa108_duong_shortcode_theo_ten_chinh_thuc()

### Community 546 - "env"
Cohesion: 0.18
Nodes (11): SIGNPATH_API_TOKEN, SIGNPATH_ARTIFACT_CONFIGURATION, SIGNPATH_ORGANIZATION_ID, SIGNPATH_POLICY, SIGNPATH_PROJECT_KEY, SIGNPATH_PROJECT_SLUG, windows, env (+3 more)

### Community 547 - ".run"
Cohesion: 0.05
Nodes (34): ViStateAndHotkeyTests, App, EmittedCase, Event, MacTrace, TraceRecordingTarget, TraceTests, English (+26 more)

### Community 548 - "bench/src/main.rs"
Cohesion: 0.07
Nodes (24): compact_json(), CONFIRM_PASSES, DEV_EN, DEV_VI, e164_baseline_nhieu_dong_doc_duoc(), HELDOUT_EN, HELDOUT_VI, host_target_triple() (+16 more)

### Community 549 - "assist_action.rs"
Cohesion: 0.17
Nodes (21): AssistAction, Dismiss, FixAll, Recall, Select, Undo, act(), apply() (+13 more)

### Community 550 - "ITfEditSession_Impl"
Cohesion: 0.14
Nodes (10): ApplyAssistFixSession_Impl, ApplyAssistUndoSession_Impl, ApplySentenceFixSession_Impl, DriveApplySession_Impl, DriveAssistActionSession_Impl, DriveKeySession_Impl, DriveTimerSession_Impl, EmojiCommitSession_Impl (+2 more)

### Community 551 - "e222_reload_keeps_sentence_pnb.rs"
Cohesion: 0.34
Nodes (11): BASE, config(), e222_am_nap_lai_khong_tao_loi_hay_chu_hoa_moi(), e222_bien_doi_bang_ma_thi_quen_cau_cu(), e222_nap_lai_giua_cau_bang_tro_ly_van_hien(), e222_nap_lai_sau_enter_chu_dau_dong_van_viet_hoa(), LEARNED, panel_shows() (+3 more)

### Community 552 - "office_mixed_work_v53.rs"
Cohesion: 0.06
Nodes (8): corpus_co_du_lop_hieu_biet(), corpus_files(), corpus_vi_basic_passes(), parse_corpus(), v53_abnormal_mo_rong_khong_panic_khong_treo(), v53_nfr_check_câu_văn_phòng_dưới_1ms(), STRATEGY_MAX_ID, assert_issues_valid()

### Community 553 - "P0-3 — Config schema · Preset (appdb) · Strategy model · IPC"
Cohesion: 0.17
Nodes (11): 1.1 Bảng trường (bắt buộc đánh số version để migrate), 1.2 Ví dụ đầy đủ, 1. Config người dùng — đường dẫn per-OS (1 nơi duy nhất cho mỗi OS), 2.1 Cấu trúc, 2.2 Ký số & cập nhật, 2. Preset theo ứng dụng — `appdb` (`schemas/appdb.v1.schema.json`), 4. State đồng bộ giữa các process, 5. IPC — `\\.\pipe\textvn-ipc-v1` (`schemas/ipc.v1.md`) (+3 more)

### Community 555 - "e57_math_sync.rs"
Cohesion: 0.31
Nodes (10): backspace(), buf_str(), e57a_arrow_clears_math_word(), e57a_backspace_syncs_math_word(), e57a_template_still_expands_without_backspace(), e57b_inline_eval_no_delete_overflow(), e57c_telex_suspended_inside_eval_word(), left() (+2 more)

### Community 556 - "◻ Đề xuất tính năng (ưu tiên theo giá trị user)"
Cohesion: 0.20
Nodes (9): A. Hoàn thiện User Style Profile (P7) — vòng tiếp theo, B. Prediction chất lượng cao hơn, C. Ổn định hệ thống, D. Trải nghiệm văn phòng (persona tiếp theo), E. Chất lượng nội bộ, Thứ tự đề xuất (nếu duyệt), ✅ Đã thực hiện (0.2.65 + vòng 56), ◻ Đề xuất tính năng (ưu tiên theo giá trị user) (+1 more)

### Community 557 - "linux_tools.rs"
Cohesion: 0.18
Nodes (17): check_elf_abi(), check_ibus_component(), child_text(), component_duong_dan_dac_biet(), descendant_first(), e67_check_elf_abi_accepts_glibc_228_and_blocks_newer_or_execstack(), ElfAbiInfo, format_ver_tuple() (+9 more)

### Community 558 - "Gõ ký hiệu toán, lý, hoá với TextVN"
Cohesion: 0.20
Nodes (10): 1. Bật tính năng, 2. Gõ ký hiệu bằng phím `` ` ``, 3. Số mũ và chỉ số, 4. Gõ bằng tên: `\tên` rồi dấu cách, 5. Ma trận và hệ phương trình, 6. Tính nhanh, 7. Viết LaTeX hoặc Typst, 8. Gõ bằng phím AltGr (tuỳ chọn) (+2 more)

### Community 559 - "en_office_phrases_10k.rs"
Cohesion: 0.31
Nodes (10): che_do_en_mo_rong_cau_van_phong(), che_do_vi_code_switch_ban_goi_y_en(), letter(), office_rows(), press(), so_hang_va_bat_bien_du_lieu(), space(), tab() (+2 more)

### Community 560 - "SessionInputRestorer"
Cohesion: 0.07
Nodes (22): LockInputAction, none, restore, LockInputMemory, SessionInputRestorer, SessionInputRestoreTests, Carbon, AUDIT-114 Batch 4 — `E177`, `E178` & `E179` (`#365`, `#366`, `#367`) (+14 more)

### Community 561 - "ci-windows.yml"
Cohesion: 0.17
Nodes (11): concurrency, cancel-in-progress, group, jobs, perf-3-abs, name, name, runs-on (+3 more)

### Community 562 - "collect_report"
Cohesion: 0.28
Nodes (6): collect_macos_env_summary(), DoctorReport, e69_markdown_report_renders_diagnostics_safely(), MacOsEnvSummary, parse_plist_string_value(), print_linux_env_summary()

### Community 563 - "msix_identity_name"
Cohesion: 0.22
Nodes (9): msix_identity_name, default, description, required, on, push, workflow_dispatch, tags (+1 more)

### Community 564 - "publish"
Cohesion: 0.22
Nodes (9): publish, permissions, contents, id-token, if, needs, permissions, runs-on (+1 more)

### Community 565 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 566 - "preset_matrix.rs"
Cohesion: 0.26
Nodes (13): b1_url_search_selection_replace(), body_preedit(), candidate_selection_replace(), caps_missing_downgrades(), db(), disabled_app_passthrough(), finder_rename_editbox(), MAC_CAPS (+5 more)

### Community 567 - "steps"
Cohesion: 0.31
Nodes (11): steps, steps, continue-on-error, if, name, run, shell, timeout-minutes (+3 more)

### Community 568 - "Event"
Cohesion: 0.24
Nodes (14): check_report_fields(), e152_note_chu_vi_tri_la_noi_dung_va_note_rong_bi_tu_choi(), encode(), epoch_of(), ev(), event_line(), field(), inbox() (+6 more)

### Community 569 - "P0-10 — Plan + solution thực thi cho 5 đề xuất đã CHỐT (HY-PLAN-2026-12-01 → A)"
Cohesion: 0.14
Nodes (13): 1. HY-P0-9 — Đưa P0-9 thành các task chính thức trên board, 2. HY-GNOME-WL — Ca e2e GNOME Wayland thật (COMPAT-3 phần còn thiếu), 3. HY-AUTOBASE — Tự động commit baseline perf từ CI artifact, 4. HY-KDE-WL — KDE Plasma Wayland thật (nếu khả thi), 5. HY-B23 — Xác nhận đóng B23, Cập nhật 2026-12-01: HY-AUTOBASE DONE (main 1f308534), Cập nhật 2026-12-01 (HY-KDE-WL): giới hạn môi trường thật, đã lên main (40c8571b), Cập nhật 2026-12-01 (sau vòng 1): HY-GNOME-WL đã lên main ở trạng thái "giới hạn môi trường" (+5 more)

### Community 570 - ".spawn"
Cohesion: 0.16
Nodes (8): global_toggle_claim_debounces_within_window(), GLOBAL_TOGGLE_TEST_LOCK, tg01_giu_thu_tu_va_so_lan_bam(), tg01_toggle_khong_cho_luong_ui(), tg01_worker_chet_thi_bao_fallback(), ToggleWorker, TOGGLE_WORKER, spawn_detached()

### Community 571 - "EN"
Cohesion: 0.14
Nodes (13): Analysis (input to Part 2), Baseline numbers (Windows x86_64 dev machine, `--release`, held-out VI 6,598 / EN 2,556 keys), EN, Kiểm thử Phần 1, Part 1 testing, Part 1 — the "personal learning" KPI in `textvn-bench` (P0-8 §4), Part 2 — the WEAK personal tier (design W, `core/src/post/predict.rs`), Phân tích (đầu vào Phần 2) (+5 more)

### Community 572 - "tsf-keystroke-drive.c"
Cohesion: 0.29
Nodes (8): arch(), press(), print_utf8(), pump(), read_text(), set_shift(), type_ascii(), wmain()

### Community 573 - "pred_2_phrase_chain.rs"
Cohesion: 0.49
Nodes (8): opts_en(), opts_vi(), pred2_boundary_4word_len32_vs_5word_and_diacritic_styles(), pred2_negative_guards_url_terminal_secure_disabled_and_rejection(), pred2_positive_4word_learning_and_tab_accept_bigram_learning(), pred2_positive_personal_chaining_max_chain_and_context_prefix_vi_en(), press_char(), type_str()

### Community 574 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 575 - "Rà soát vòng 2 — audit · QA · chuyên gia — 2026-10-08/09"
Cohesion: 0.14
Nodes (13): 0. Kết luận, 1. Phương pháp, 2. Bằng chứng CI, 3.1 Microsoft Store / MSIX, 3.2 Bảo mật Windows, 3.3 QA Windows (tray, CLI, bộ cài), 3.5 Tiếng Việt / engine, 3.6 CI, ký số, phát hành (+5 more)

### Community 576 - "windows-package"
Cohesion: 0.18
Nodes (11): STORE_APP_NAME, STORE_PUBLISHER_NAME, windows-package, os, fail-fast, matrix, env, name (+3 more)

### Community 577 - "macos-signing-keychain.sh"
Cohesion: 0.53
Nodes (8): available(), cleanup(), emit(), identity_matching(), import_p12(), self_test(), setup(), macos-signing-keychain.sh script

### Community 578 - "rsi6_consolidate.rs"
Cohesion: 0.31
Nodes (8): churned_engine(), count_of(), distinct_words(), learn_opts(), rsi6_drain_dung_lai_ho_so_bang_count_that_va_dung_luat_hop_nhat(), rsi6_drain_lan_sau_cong_tren_goc_da_hop_nhat_khong_dem_doi(), rsi6_ho_so_phien_bi_xao_mat_tan_suat_truoc_khi_drain(), rsi6_tat_tu_hoc_thi_drain_khong_dung_ho_so()

### Community 579 - "emoji_picker.rs"
Cohesion: 0.03
Nodes (42): bmi(), compose(), create_editor(), crop_to_visible(), EDITOR_H, editor_proc(), EDITOR_W, font() (+34 more)

### Community 580 - "BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG"
Cohesion: 0.14
Nodes (13): BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG, Conservative decisions when the spec was open (recorded as required), EN, Kiểm thử / Testing, Làm gì, Một nguồn sự thật (G22 — không sao chép logic), Quyết định conservative khi spec không chốt (ghi rõ theo yêu cầu), Single source of truth (G22 — no copied logic) (+5 more)

### Community 582 - "EN"
Cohesion: 0.14
Nodes (13): 17a — done, 17a — đã làm, 17b-1 — chữ trước caret + timer + chữ mờ từ lệnh session, 17b-1 — text before caret + timers + ghost from session commands, 17b-2 — assistant list + IPC from session commands, 17b-2 — bảng Trợ lý + IPC từ lệnh session, 17c — session điều khiển TSF MẶC ĐỊNH, 17c — the session drives TSF BY DEFAULT (+5 more)

### Community 583 - "RSI-1 — Bench KSR-oracle / Bench KSR-oracle"
Cohesion: 0.50
Nodes (3): EN, RSI-1 — Bench KSR-oracle / Bench KSR-oracle, VI

### Community 584 - ".apply"
Cohesion: 0.13
Nodes (14): can_apply_fix(), FixPrecondition, ApplySentenceFixSession, assist_buffer_is_ours(), backspace_shift(), e30_recheck_van_sua_tiep_khi_buffer_da_doi(), expected_tail(), FixOutcome (+6 more)

### Community 585 - "gen_vocab.rs"
Cohesion: 0.20
Nodes (9): check_en_words10k(), EN_COMPOUND_GROUPS, gen_en_compounds(), gen_vn_compounds(), gen_vn_syllables(), NEW_COMPOUND_GROUPS, RESERVED_FIRST_WORDS, run() (+1 more)

### Community 586 - "English"
Cohesion: 0.14
Nodes (13): Design & Calibration, English, Hiệu chuẩn `K` & kết quả `dream-rsi` (Windows x86_64 `--release`, không hồi quy G19c), `K` Calibration & `dream-rsi` Results (Windows x86_64 `--release`, zero G19c regressions), Kiểm thử Phần 1, Part 1 Verification, Part 2b — persisting the penalty table through config (taken over by `claude-opus-7e41b2d9`, 2026-11-29), Phạm vi Phần 1 (`textvn-core`) (+5 more)

### Community 587 - "[0.2.97] — 2026-11-29"
Cohesion: 0.22
Nodes (9): [0.2.97] — 2026-11-29, Changed, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi (+1 more)

### Community 588 - "EN"
Cohesion: 0.14
Nodes (13): Còn lại, EN, Pha 3a — planner compose MỘT nguồn (TSF + Linux) — XONG trong commit này, Pha 3c-1 — mô hình soạn + phát lệnh trong session; vết TSF sinh bằng session — XONG, Pha 3c-2 — replay Linux chạy session; 58 vết `trace_compose.c` khớp từng byte — XONG, Pha 3d — luật reset R2-171/E78 vào session — XONG, Phase 3a — ONE compose planner (TSF + Linux) — DONE in this commit, Phase 3c-1 — compose model + command emission in the session; TSF traces made by the session — DONE (+5 more)

### Community 589 - "SessionDriver"
Cohesion: 0.08
Nodes (20): SessionCmd, SessionDriver, .isActive, .sessionDriver, EN, Kiểm thử / Testing, Tài liệu / Docs, VI (+12 more)

### Community 590 - "linux-settings/src/main.c"
Cohesion: 0.24
Nodes (4): on_action_diagnose(), on_action_emoji(), on_app_activate(), textvn_settings_trigger_diag()

### Community 591 - "RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate"
Cohesion: 0.50
Nodes (3): EN, RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate, VI

### Community 592 - "Option"
Cohesion: 0.23
Nodes (12): activate_for_session(), activate_tip(), active_profile_is_textvn(), active_profile_lang(), active_profile_satisfies(), com_init(), ctrl_shift_taken_by_windows(), fallback_lang_order() (+4 more)

### Community 593 - "Vec"
Cohesion: 0.22
Nodes (11): collect_linux_diagnostics(), collect_macos_diagnostics(), collect_windows_diagnostics(), detect_apple_vi_input_sources(), detect_linux_im_env_mismatch(), detect_other_vi_tips(), DiagnosticItem, e70_detect_other_vi_tips_from_user_profile_values() (+3 more)

### Community 594 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 595 - "[0.2.74] — 2026-11-08"
Cohesion: 0.50
Nodes (4): [0.2.74] — 2026-11-08, Added, Changed, Fixed

### Community 596 - "[0.2.111] — 2026-12-06"
Cohesion: 0.29
Nodes (7): [0.2.111] — 2026-12-06, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 597 - "EN"
Cohesion: 0.17
Nodes (11): ARM-W5 — E2E ma trận tiến trình (gõ TSF thật đa kiến trúc), Bằng chứng & giới hạn còn lại (cho `ARM-W5b`), EN, Evidence & remaining limitation (handed off to `ARM-W5b`), Goal (P0-7 acceptance), Kết hợp với E89, Làm gì, Mục tiêu (Acceptance P0-7) (+3 more)

### Community 598 - "WIN-008 — Báo cáo kiểm tra tên và không gian tên "TextVN""
Cohesion: 0.22
Nodes (5): 1. Mục tiêu và phạm vi kiểm tra, 2. Kết quả kiểm tra chi tiết theo kênh, 3. Khác biệt và đối chiếu với các bộ gõ tiền nhiệm, 4. Quyết định & Kết luận, WIN-008 — Báo cáo kiểm tra tên và không gian tên "TextVN"

### Community 599 - "worker_main"
Cohesion: 0.32
Nodes (4): Pool, raw_pool_pop(), raw_pool_push(), store_support()

### Community 600 - "macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h"
Cohesion: 0.09
Nodes (22): ime_assist_plan_v1, ime_assist_result_v1, ime_compose_plan_v1, ime_context_v1, ime_document_edit_v1, ime_document_policy_v1, ime_document_report, ime_emoji_detail_v1 (+14 more)

### Community 601 - "ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`)"
Cohesion: 0.18
Nodes (10): ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`), Bằng chứng cuối (G23 dry-run), English, English — Post-review fix (G22, 2026-11-28), Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi (+2 more)

### Community 602 - "R2-26 — TextVN trong tiến trình sandbox Windows (AppContainer / LPAC)"
Cohesion: 0.20
Nodes (9): 1. Vấn đề, 2. Số đo thật (spike 2026-11-27, Windows 11 26300, tiến trình con AppContainer + LPAC), 3.1 Bản sao cấu hình (`%APPDATA%\TextVN\sandbox\`), 3.2 Pipe sandbox `\\.\pipe\textvn-ipc-v1-s<phiên>-sandbox`, 3. Thiết kế, 4. Mô hình đe doạ (mọi ứng dụng Store của người dùng nối được pipe sandbox và đọc bản sao), 5. Giới hạn còn lại, 6. Kiểm thử (+1 more)

### Community 603 - "SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5)"
Cohesion: 0.50
Nodes (3): English, SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5), Tiếng Việt

### Community 604 - "EmojiPickerModel"
Cohesion: 0.13
Nodes (12): EmojiPickerModel, .category, .firstVisible, .query, .selected, .total, .visible, .visibleItems (+4 more)

### Community 605 - "[0.2.34] — 2026-10-18"
Cohesion: 0.50
Nodes (4): [0.2.34] — 2026-10-18, Added, Docs, Fixed

### Community 607 - "steps"
Cohesion: 0.19
Nodes (14): continue-on-error, id, if, name, run, uses, with, steps (+6 more)

### Community 608 - "EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB)"
Cohesion: 0.18
Nodes (10): EMOJI-1 (core) + fix fuzz/perf từ CI, EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB), EMOJI-4 (cùng nhánh) + perf gate, Fix review claude-opus-7e41b2d9 (2026-12-02T05:10Z), Kết quả local, Perf fix lan 2 (CI arm64 van +11.8% sau lan 1), Perf fix triet de (CI windows-arm64 ime_key +11.8%), Pull model (perf arm64 con +12%) (+2 more)

### Community 610 - "ime_key"
Cohesion: 0.09
Nodes (22): fill_result(), ime_key(), ime_key_v1, abi_invariants_giu_duoi_input_ngau_nhien(), apply_doc(), assert_sane(), config_paths_fail_open_va_khong_echo_text(), new_result() (+14 more)

### Community 611 - "ARM-W5c — Gõ chữ thật qua TIP trên Windows ARM64 mà không cần route input (E89)"
Cohesion: 0.50
Nodes (3): ARM-W5c — Gõ chữ thật qua TIP trên Windows ARM64 mà không cần route input (E89), EN, VI

### Community 612 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 613 - "E206 — cài đặt vừa lưu không còn bị bộ gõ đè mất / Settings saved while typing are no longer overwritten"
Cohesion: 0.50
Nodes (3): E206 — cài đặt vừa lưu không còn bị bộ gõ đè mất / Settings saved while typing are no longer overwritten, EN, VI

### Community 614 - "COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`"
Cohesion: 0.20
Nodes (9): COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`, English, English — Post-review fixes (2026-11-28), Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi, Verification (+1 more)

### Community 615 - "appdb.v1.schema.json"
Cohesion: 0.25
Nodes (7): additionalProperties, $comment, $id, required, $schema, title, type

### Community 616 - "ffi/include/textvn_ffi.h"
Cohesion: 0.09
Nodes (22): ime_assist_plan_v1, ime_assist_result_v1, ime_compose_plan_v1, ime_context_v1, ime_document_edit_v1, ime_document_policy_v1, ime_document_report, ime_emoji_detail_v1 (+14 more)

### Community 617 - "SessionCommand"
Cohesion: 0.21
Nodes (21): ALL, am_chon_emoji_that_khong_mo_bang_day_du(), am_esc_va_khong_co_goi_y_khong_mo(), am_mo_bang_day_du_khong_tinh_dream_rsi(), bien_dang_chon_dong_mo_gap_emoji_trung_glyph_van_giu_dong_mo(), bien_go_tiep_sau_khi_mo_van_binh_thuong(), bien_toi_da_9_dong_va_chi_so_ngoai_bang(), commits() (+13 more)

### Community 618 - "[0.2.94] — 2026-11-27"
Cohesion: 0.29
Nodes (7): [0.2.94] — 2026-11-27, Changed, Kiểm thử / Testing, Process, Quy trình / Process, Testing, Thay đổi / Changed

### Community 619 - "GNOME-WL / KDE-WL — Gõ thật trên GNOME Wayland và KDE Plasma Wayland trong CI"
Cohesion: 0.50
Nodes (3): EN, GNOME-WL / KDE-WL — Gõ thật trên GNOME Wayland và KDE Plasma Wayland trong CI, VI

### Community 620 - "preflight.rs"
Cohesion: 0.18
Nodes (10): baseline_path_for(), local_build_jobs(), local_time_scale(), PERF_ATTEMPTS, run(), run_perf_check(), Step, STEPS (+2 more)

### Community 621 - "Applier"
Cohesion: 0.18
Nodes (4): Applier, tail_bytes(), TAIL_MAX_CHARS, utf16_to_byte()

### Community 622 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 623 - "tvg_destroy_swapped"
Cohesion: 0.15
Nodes (6): tvg_destroy_swapped(), tvg_dropdown_ctx_free(), tvg_dropdown_trampoline(), tvg_on_key_press_close(), tvg_toggle_get(), tvg_toggle_set()

### Community 624 - "emoji_browser_window.c"
Cohesion: 0.17
Nodes (9): eb_copy(), eb_on_close(), eb_on_destroy(), eb_on_pick(), eb_refresh(), eb_scroll(), eb_search_changed(), eb_switch_category() (+1 more)

### Community 625 - "ime_assist_plan"
Cohesion: 0.25
Nodes (8): ime_assist_plan, abi_version, delete_chars, delete_from, delete_glyphs, fixed_count, original_tail, replacement

### Community 626 - "diag.rs"
Cohesion: 0.32
Nodes (9): config_status(), count_panic_records(), diag110_am_cau_hinh_hong_khong_lo_noi_dung(), diag110_bien_thieu_tep(), diag110_duong_tom_tat_cau_hinh_hop_le(), redact_home(), summary_json(), summary_json_default() (+1 more)

### Community 627 - "ARM-L3 — Phát hành gói `TextVN-<v>-linux-aarch64.tar.gz` trong `release.yml`"
Cohesion: 0.25
Nodes (7): ARM-L3 — Phát hành gói `TextVN-<v>-linux-aarch64.tar.gz` trong `release.yml`, English, Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi, Verification

### Community 628 - "ARM-L5 — Gói `.deb arm64` và `PKGBUILD`/`.SRCINFO` `aarch64`"
Cohesion: 0.25
Nodes (7): ARM-L5 — Gói `.deb arm64` và `PKGBUILD`/`.SRCINFO` `aarch64`, English, Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi, Verification

### Community 629 - "ARM-W3 — Đăng ký TSF trên Windows ARM64 (IsWow64Process2, forwarder & ACL 4 DLL)"
Cohesion: 0.25
Nodes (7): ARM-W3 — Đăng ký TSF trên Windows ARM64 (IsWow64Process2, forwarder & ACL 4 DLL), English, Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi, Verification

### Community 630 - "COMPAT-2 — Mở rộng ma trận distro E2E (claude-opus-c4c5a567)"
Cohesion: 0.25
Nodes (7): COMPAT-2 — Mở rộng ma trận distro E2E (claude-opus-c4c5a567), EN, Part 1 — `9a0c101f` (pushed), Part 2 — `release.yml` + `scripts/run-distro-container.sh`, Phần 1 — `9a0c101f` (đã đẩy), Phần 2 — `release.yml` + `scripts/run-distro-container.sh`, VI

### Community 631 - "English"
Cohesion: 0.25
Nodes (7): English, Kiểm chứng, PERF-2 — Gate tất định đa kiến trúc (`x86_64` vs `aarch64`) trong `ci-shared`, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi, Verification

### Community 632 - "[0.2.98] — 2026-11-30"
Cohesion: 0.29
Nodes (7): [0.2.98] — 2026-11-30, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 633 - "TapPermission"
Cohesion: 0.22
Nodes (3): NSLock, TapPermission, ApplicationServices

### Community 634 - "ARM-W6 — `.msixbundle` x64 + arm64 (claude-opus-7e41b2d9) — phần 1 + 2"
Cohesion: 0.29
Nodes (6): ARM-W6 — `.msixbundle` x64 + arm64 (claude-opus-7e41b2d9) — phần 1 + 2, Bằng chứng / Evidence, EN, Kiểm thử / Testing, Tài liệu / Docs, VI

### Community 635 - "English"
Cohesion: 0.20
Nodes (9): ADR-016 — Cửa sổ Cài đặt Linux: một nguồn cho GTK4 và GTK3, Bối cảnh, Consequences, Context, Decision, English, Hệ quả, Quyết định (+1 more)

### Community 636 - "[0.2.95] — 2026-11-27"
Cohesion: 0.29
Nodes (7): [0.2.95] — 2026-11-27, Changed, Fixed, Process, Quy trình / Process, Sửa lỗi / Fixed, Thay đổi / Changed

### Community 637 - "English"
Cohesion: 0.20
Nodes (9): 1. Summary of Changes, 1. Tóm tắt thay đổi, 2. Before / After Performance & Dream RSI (`--release`, dev machine), 2. Số đo hiệu năng & Dream RSI trước/sau (`--release`, máy dev), 3. Kiểm thử & kiểm định đột biến, 3. Tests & Mutation Verification, English, LOOP-3 — Cache chữ mờ liên tục (`Engine::peek_completion`) (+1 more)

### Community 638 - "English"
Cohesion: 0.20
Nodes (9): 1. Summary of Changes, 1. Tóm tắt thay đổi, 2. Before / After Performance, Allocations & Dream RSI (`--release`, dev machine), 2. Số đo hiệu năng, cấp phát & Dream RSI trước/sau (`--release`, máy dev), 3. Kiểm thử & kiểm định đột biến, 3. Tests & Mutation Verification, English, LOOP-4/5 — Dự đoán thuần không `Engine::clone()` & 0 cấp phát đường nóng (+1 more)

### Community 639 - "collect_linux_env_summary"
Cohesion: 0.22
Nodes (10): collect_linux_env_summary(), command_on_path(), current_euid(), detect_fcitx5_profile_conflicts(), detect_linux_glibc(), detect_linux_lsm(), detect_linux_pkg_mgr(), e69_fcitx5_profile_conflicts_detection() (+2 more)

### Community 640 - "ime_session_cmd"
Cohesion: 0.33
Nodes (6): ime_session_cmd, arg0, arg1, kind, text_len, text_off

### Community 641 - "[0.2.106] — 2026-12-04"
Cohesion: 0.40
Nodes (5): [0.2.106] — 2026-12-04, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 642 - "ARM-W5b.md"
Cohesion: 0.33
Nodes (5): Bằng chứng / Evidence, EN, Giới hạn / Limits, Tài liệu / Docs, VI

### Community 643 - "BIZ-2 — Miss report Dream RSI (claude-opus-c4c5a567)"
Cohesion: 0.33
Nodes (5): BIZ-2 — Miss report Dream RSI (claude-opus-c4c5a567), EN, Kiểm thử + đột biến, Tests + mutations, VI

### Community 644 - "R2-175 — Fcitx5 5.0.x giữ Ctrl+Shift: `textvn doctor` cảnh báo (claude-opus-c4c5a567)"
Cohesion: 0.33
Nodes (5): EN, Kiểm thử / Testing, R2-175 — Fcitx5 5.0.x giữ Ctrl+Shift: `textvn doctor` cảnh báo (claude-opus-c4c5a567), Tài liệu / Docs, VI

### Community 645 - "REG-1 — Sổ hồi quy + gate (claude-opus-c4c5a567)"
Cohesion: 0.33
Nodes (5): EN, Kiểm thử / Testing, REG-1 — Sổ hồi quy + gate (claude-opus-c4c5a567), Tài liệu / Docs, VI

### Community 646 - "REG-2 — Bù bằng chứng cho mã lỗi cũ (claude-opus-c4c5a567)"
Cohesion: 0.33
Nodes (5): EN, Kiểm thử / Testing, REG-2 — Bù bằng chứng cho mã lỗi cũ (claude-opus-c4c5a567), Tài liệu / Docs, VI

### Community 647 - "u8_linux_settings_single_source.rs"
Cohesion: 0.39
Nodes (6): dir(), read(), tvg_idents(), u8_chi_con_mot_tep_cua_so_va_cmake_dung_chung(), u8_moi_ham_boc_duoc_dinh_nghia_va_co_du_hai_nhanh(), u8_tep_chinh_khong_co_api_rieng_cua_mot_ban_gtk()

### Community 648 - "ime_imk_op"
Cohesion: 0.40
Nodes (5): ime_imk_op, arg, kind, text_len, text_off

### Community 649 - "collect_report"
Cohesion: 0.16
Nodes (11): abi_sizes(), check_pipe_listening(), collect_report(), config_path(), count_panic_records(), default_export_path(), e70_export_contains_panic_tail_and_build_identity(), export_diagnostics_zip_creates_zip_file_without_user_text() (+3 more)

### Community 650 - "[0.2.100] — 2026-11-30"
Cohesion: 0.29
Nodes (7): [0.2.100] — 2026-11-30, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 651 - "ime_suggest"
Cohesion: 0.40
Nodes (5): ime_suggest, abi_version, count, items, lens

### Community 652 - "Vec"
Cohesion: 0.17
Nodes (8): biz2_dot_bien_ghost_sai_moi_tu_bo_lo(), biz2_miss_report_tat_dinh_va_heldout_chi_co_so(), dream_rsi_json_co_dinh_dang(), miss_report_run(), MissAgg, MissDetail, MissReason, MissReport

### Community 653 - "ime_imk_plan"
Cohesion: 0.33
Nodes (6): ime_imk_op_v1, ime_imk_plan, abi_version, arena, count, ops

### Community 654 - "ARM-L1 + ARM-L2 — CI Linux aarch64 native + gate `char` không dấu (claude-opus-c4c5a567)"
Cohesion: 0.40
Nodes (4): ARM-L1 + ARM-L2 — CI Linux aarch64 native + gate `char` không dấu (claude-opus-c4c5a567), EN, Kiểm thử / Testing, VI

### Community 655 - "ARM-M1.md"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, Tài liệu / Docs, VI

### Community 656 - "ARM-W1 — Build + test native Windows ARM64 (claude-opus-c4c5a567)"
Cohesion: 0.40
Nodes (4): ARM-W1 — Build + test native Windows ARM64 (claude-opus-c4c5a567), EN, Kiểm thử / Testing, VI

### Community 657 - "ARM-W2 — Forwarder ARM64X cho TSF (`textvn-tsf.dll`) (antigravity-gemini-37c7c6bc)"
Cohesion: 0.40
Nodes (4): ARM-W2 — Forwarder ARM64X cho TSF (`textvn-tsf.dll`) (antigravity-gemini-37c7c6bc), EN, Kiểm thử / Testing, VI

### Community 658 - "BOARD-1.md"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, Tài liệu / Docs, VI

### Community 659 - "LOOP-2 — Chỉ mục tiền tố top-K cho `predict_prefix_candidates` (antigravity-gemini-37c7c6bc)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, LOOP-2 — Chỉ mục tiền tố top-K cho `predict_prefix_candidates` (antigravity-gemini-37c7c6bc), VI

### Community 660 - "RSI-2 — Corpus đánh giá Dream RSI tách tập + gate chống rò rỉ (claude-opus-c4c5a567)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, RSI-2 — Corpus đánh giá Dream RSI tách tập + gate chống rò rỉ (claude-opus-c4c5a567), VI

### Community 661 - "SF-1b.md"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, Tài liệu / Docs, VI

### Community 662 - "State"
Cohesion: 0.27
Nodes (10): branch_verdict(), BranchKeep, BranchVerdict, guard_conflicts(), norm_path(), path_matches(), print_status(), Reservation (+2 more)

### Community 663 - "SuggestBudget"
Cohesion: 0.20
Nodes (5): contains_khong_reset_cua_so_con_han(), EnchantSpellChecker, suggest_bi_cap_so_lan_goi(), suggest_het_ngan_sach_thoi_gian(), SuggestBudget

### Community 664 - "[0.2.103] — 2026-12-02"
Cohesion: 0.29
Nodes (7): [0.2.103] — 2026-12-02, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 665 - "apply"
Cohesion: 0.41
Nodes (10): adv1_peek_khong_hoc(), adv2_tab_accept_count_1(), adv3_drain_shape_json_chuan(), adv4_cycle_hoc_dung_candidate(), adv5_drain_2_lan_chi_pending_moi(), engine(), letter(), press() (+2 more)

### Community 666 - "QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60"
Cohesion: 0.50
Nodes (3): EN, QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60, VI

### Community 667 - "engine_boundary_fca.rs"
Cohesion: 0.35
Nodes (9): boundary_expands_dynamic_template_mat2x2(), boundary_expands_vn_alias_can(), engine_sticky(), eval_div_zero_stays_literal(), inline_eval_compact_syntax(), inline_eval_spaced_syntax(), reset_all_clears_word_buf(), type_chars() (+1 more)

### Community 668 - "Dict"
Cohesion: 0.13
Nodes (15): Broker, Dict, EnchantBroker, EnchantDict, raw_broker_free(), raw_broker_init(), raw_dict_check(), raw_dict_exists() (+7 more)

### Community 669 - "emoji_accept.rs"
Cohesion: 0.32
Nodes (11): am_khong_co_goi_y_thi_khong_sinh_lenh_sua(), CFG, commit_text(), delete_before(), duong_accept_emoticon_chi_xoa_phan_da_commit_ca_linux_va_imk(), duong_accept_picker_theo_os_linux_commit_het_imk_con_preedit(), key(), last_preedit() (+3 more)

### Community 670 - "Option"
Cohesion: 0.19
Nodes (15): append_at(), decode(), e123_append_khong_bao_gio_ghi_dong_trung(), json_roundtrip_with_vietnamese_quotes_and_control_chars(), lock_board_merged(), LockedBoard, open_locked(), parse_span() (+7 more)

### Community 671 - "ARM-M2 — E2E IMK trên runner macOS arm64 — ĐẠT MỘT PHẦN, giới hạn runner (claude-opus-c4c5a567)"
Cohesion: 0.50
Nodes (3): ARM-M2 — E2E IMK trên runner macOS arm64 — ĐẠT MỘT PHẦN, giới hạn runner (claude-opus-c4c5a567), EN, VI

### Community 672 - "COMPAT-3 — Mở rộng ma trận e2e desktop: GNOME X11 + KDE Plasma Wayland"
Cohesion: 0.22
Nodes (8): COMPAT-3 — Mở rộng ma trận e2e desktop: GNOME X11 + KDE Plasma Wayland, English, HY-GNOME-WL (2026-12-01, nhánh vibe/gnome-wayland → main 64ef375e, run 46623192914), HY-KDE-WL (2026-12-01, nhánh vibe/kde-wayland → main 40c8571b, run 46669989305), Round 2 (after the RM v0.2.102 review, 2026-12-01): cases must TYPE FOR REAL, not just be green, Round 3-7 (2026-12-01, CI runs 46590801589 -> 46602796769): tat ca 5 ca desktop deu PASS that, Tiếng Việt, Vòng 2 (sau review RM v0.2.102, 2026-12-01): các ca phải GÕ THẬT, không chỉ xanh ma trận

### Community 673 - "FIX-V53 — test ngân sách thời gian v53 chống nhiễu runner (R2-177)"
Cohesion: 0.50
Nodes (3): EN, FIX-V53 — test ngân sách thời gian v53 chống nhiễu runner (R2-177), VI

### Community 674 - "SF-9 (Phần 1 + Phần 2 / Part 1 + Part 2) — Một nguồn chữ UI & mô hình cài đặt dùng chung 3 nền tảng"
Cohesion: 0.40
Nodes (4): Audit chéo / Cross-audit (claude-opus-7e41b2d9, 2026-11-28), EN, SF-9 (Phần 1 + Phần 2 / Part 1 + Part 2) — Một nguồn chữ UI & mô hình cài đặt dùng chung 3 nền tảng, VI

### Community 675 - "e9_emoji_ghost_abi.rs"
Cohesion: 0.31
Nodes (8): ime_peek_completion(), am_secure_va_tu_khong_khop(), bien_cap_qua_nho_va_null(), duong_hint_sau_prefix_emoji(), ghost_hint(), new_inst(), set_ctx(), type_str()

### Community 676 - "audit_r2_142.rs"
Cohesion: 0.19
Nodes (5): check(), cap_lien_tu_tuyen_tinh_tren_cau_dai(), cau_dung_khong_bi_sua(), fixes(), loi_that_van_bat_duoc()

### Community 677 - "ime_session_out"
Cohesion: 0.33
Nodes (6): ime_session_cmd_v1, ime_session_out, abi_version, arena, cmds, count

### Community 678 - "[0.2.104] — 2026-12-02"
Cohesion: 0.29
Nodes (7): [0.2.104] — 2026-12-02, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 679 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 680 - "[0.2.105] — 2026-12-04"
Cohesion: 0.29
Nodes (7): [0.2.105] — 2026-12-04, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 682 - "doc_style_vi.rs"
Cohesion: 0.23
Nodes (12): DOCS, e161_bo_bat_dai_tu_am_va_bien(), e161_tai_lieu_khong_dung_dai_tu_no(), e247_bo_bat_gach_dau_dong_am_va_bien(), e247_gach_dau_dong_viet_hoa_dau_cau(), e252_bo_bat_tu_ky_thuat_am_va_bien(), e252_tu_ky_thuat_duoc_giai_thich_lan_dau(), LIST_DOCS (+4 more)

### Community 683 - "lines"
Cohesion: 0.20
Nodes (14): board_bak_am_khong_thieu_dong_thi_giu_nguyen_tung_byte(), board_bak_bien_tep_rong_dau_tep_trung_dong_va_crlf(), board_bak_duong_khoi_phuc_dong_bi_reset_go_dung_thu_tu(), board_bak_io_pnb_append_tu_khoi_phuc_va_ban_sao_la_tap_cha(), cargo_subcommand_args(), check_dor(), duplicate_lines(), lines() (+6 more)

### Community 684 - ".new"
Cohesion: 0.21
Nodes (6): contains_giua_cua_so_khong_reset_bo_dem(), phuong_thuc_tat_ca_fail_open_khong_panic(), suggest_bi_cap_so_lan_goi(), suggest_chua_contains_thi_khong_goi(), suggest_het_ngan_sach_thoi_gian(), SuggestBudget

### Community 685 - "SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate"
Cohesion: 0.33
Nodes (5): Done, EN, SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate, VI, Đã làm

### Community 686 - "Verified Ops — sổ thao tác / tool đã kiểm chứng"
Cohesion: 0.29
Nodes (6): A. Repo · Git · Graphify, B. Build · Test · Script, C. Windows platform (chi tiết → spike specs), D. Môi trường máy dev (snapshot 2026-09-27) — khỏi kiểm tra lại, E. Fixture / app test sẵn có (không dựng lại), Verified Ops — sổ thao tác / tool đã kiểm chứng

### Community 687 - "super"
Cohesion: 0.10
Nodes (15): che_email(), che_url(), expand_non_space(), expand_word(), is_word_char(), masked_ranges(), masked_ranges_chars(), context_matches() (+7 more)

### Community 689 - "mac_corpus_cases.rs"
Cohesion: 0.58
Nodes (8): all_cases(), bs(), case(), CorpusCase, du_nhom_case_theo_p2_5(), imk(), tap(), ten_case_la_duy_nhat_va_dung_chuan()

### Community 690 - "Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon)"
Cohesion: 0.29
Nodes (7): Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon), Icon — trả lời câu hỏi "Linux/macOS đã có icon như Windows chưa?", Kiểm chứng chạy trên host Windows (2026-10-01, sau toàn bộ thay đổi), Phát hành — v0.2.3 đã publish (release candidate, chưa ký số), Quy trình phát hành mới, Sửa theo audit vòng 1 — GitHub Actions (5 major + minors), Sửa theo audit vòng 1 — đăng ký TSF (3 major + 7 minor)

### Community 691 - "field-detect/tests/parity_c_swift.rs"
Cohesion: 0.29
Nodes (3): C_SRC, SWIFT_CTRL, SWIFT_FD

### Community 692 - "BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)"
Cohesion: 0.13
Nodes (13): 1.1. Hiện trạng Git & Trạng thái nhánh, 1.2. Nhận định từ Chuyên gia Kiểm toán, 1. TỔNG QUAN TÌNH TRẠNG REPOSITORY & CÁC COMMIT MỚI NHẤT, 5.1. Ký số Windows (Authenticode qua SignPath Foundation / Azure Trusted Signing), 5.2. Ký số & Notarization macOS (Apple Developer ID Application & Installer), 5.3. Ký số & Phân phối Linux (GPG, PPA, COPR, AUR, Flatpak), 5.4. MA TRẬN ĐỐI CHIẾU TOÀN DIỆN 3 NỀN TẢNG (WINDOWS · MACOS · LINUX), 5. LỘ TRÌNH KÝ SỐ CHÍNH THỨC & SẴN SÀNG CHO MỌI NGƯỜI DÙNG (+5 more)

### Community 693 - "E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI"
Cohesion: 0.50
Nodes (3): E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI, EN, VI

### Community 694 - "store-publish.yml"
Cohesion: 0.17
Nodes (11): concurrency, cancel-in-progress, group, env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, STORE_PRODUCT_ID, jobs (+3 more)

### Community 696 - "Rà soát toàn hệ thống — 2026-12-05 (AUDIT-108)"
Cohesion: 0.33
Nodes (6): 1. Đã sửa trong 0.2.108, 2. Những gì đã kiểm và đạt, 3. Còn lại — cần làm tiếp (không chặn phát hành), 4. Quyết định cho doanh nghiệp và người dùng cuối, 5. Bằng chứng, Rà soát toàn hệ thống — 2026-12-05 (AUDIT-108)

### Community 698 - "[0.2.99] — 2026-11-30"
Cohesion: 0.29
Nodes (7): [0.2.99] — 2026-11-30, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 699 - "on"
Cohesion: 0.29
Nodes (7): on, pull_request, push, workflow_dispatch, paths, branches, paths

### Community 700 - "[0.2.91] — 2026-11-26"
Cohesion: 0.40
Nodes (5): [0.2.91] — 2026-11-26, Changed, Cải thiện giao diện / Changed, Kiểm thử / Testing, Testing

### Community 701 - "plan_fix_pnb.rs"
Cohesion: 0.35
Nodes (8): apply(), bien_cau_rong_khong_loi_loi_o_cuoi(), chi_sua_phan_duoi_tu_loi_dau_tien(), e26_nhieu_loi_objective_sua_het_mot_lan(), l3_xoa_khoang_trang_khong_chen_goi_y_khong_nhan_doi_dau_cau(), loi_chi_goi_y_khong_tu_sua_nhung_nguoi_dung_chu_dong_thi_sua(), q2_l6_giua_doan_thay_ky_tu_khong_xoa(), raw()

### Community 702 - "setup_button_per_os.rs"
Cohesion: 0.46
Nodes (6): catalog(), OSES, setup_khong_lan_thanh_phan_giua_cac_he_dieu_hanh(), setup_nhan_khac_nhau_va_chu_loi_chi_o_linux(), setup_nut_moi_he_dieu_hanh_co_nhan_goi_y_va_bai_huong_dan_goi_dung_ten(), vi_of()

### Community 703 - "EditProc"
Cohesion: 0.26
Nodes (4): EditProc(), update_title(), WndProc(), wWinMain()

### Community 704 - "Vec"
Cohesion: 0.31
Nodes (11): biz2_tap_dev_tai_lap_duoc(), build_bench_corpus(), build_heldout(), build_sentence(), enter_key(), sim_keys(), sim_press(), space_key() (+3 more)

### Community 705 - "[0.2.3] — 2026-10-01"
Cohesion: 0.33
Nodes (6): [0.2.3] — 2026-10-01, Added, Changed (CI — audit GitHub Actions, 5 major), Fixed (Windows), Fixed (đăng ký TSF — audit vòng sâu, 3 major), Housekeeping

### Community 706 - "env"
Cohesion: 0.17
Nodes (13): CH, GH_TOKEN, IN_TAG, RUN_TITLE, SINCE, VER, steps, steps (+5 more)

### Community 707 - "SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi)"
Cohesion: 0.50
Nodes (3): English, SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi), Tiếng Việt

### Community 708 - "SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`), VI

### Community 709 - "BilingualDict<V, E>"
Cohesion: 0.29
Nodes (4): BilingualDict, BilingualDict<V, E>, is_vietnamese_word_hint(), E

### Community 710 - "[0.2.122] — 2026-12-23"
Cohesion: 0.40
Nodes (5): [0.2.122] — 2026-12-23, Fixed, Mới, New, Sửa lỗi

### Community 711 - "BIZ-1 — `cargo xtask quality-score`: bảng điểm chất lượng chung"
Cohesion: 0.17
Nodes (11): BIZ-1 — `cargo xtask quality-score`: bảng điểm chất lượng chung, Bằng chứng, EN, English — Post-review fixes (2026-11-28), Evidence, Làm gì, Sửa kèm, Touched files (+3 more)

### Community 712 - "PERF-1 — Baseline hiệu năng theo target triple (`perf/baseline-<triple>.json`)"
Cohesion: 0.17
Nodes (11): English, English — Follow-up: real numbers from CI (2026-11-28), English — Post-review fix (R2-176, 2026-11-28), Kiểm chứng, PERF-1 — Baseline hiệu năng theo target triple (`perf/baseline-<triple>.json`), Summary of Changes, Tiếng Việt, Tóm tắt thay đổi (+3 more)

### Community 713 - "SEL-3a — Windows TSF + CUAS kiểm tra toàn bộ vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, SEL-3a — Windows TSF + CUAS kiểm tra toàn bộ vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`), VI

### Community 714 - "BIZ-4 — Bảng xu hướng KPI chỉ hiện bản khác biệt vượt trội / KPI trend shows only releases with an outstanding difference"
Cohesion: 0.50
Nodes (3): BIZ-4 — Bảng xu hướng KPI chỉ hiện bản khác biệt vượt trội / KPI trend shows only releases with an outstanding difference, EN, VI

### Community 715 - "T0 — Spike & môi trường (tuần 1–2)"
Cohesion: 0.20
Nodes (10): LNX-001 · Môi trường build Linux (S, dep: —), LNX-002 · SPIKE: IBus engine C tối thiểu (L, dep: LNX-001) — **chặn WS1**, LNX-003 · SPIKE: link `libtextvn_ffi.a` từ C và C++ (M, dep: LNX-001) — **RL10**, LNX-004 · SPIKE: keyval/shift + selection + surrounding (M, dep: LNX-002) — **RL1/RL5**, LNX-005 · SPIKE: AT-SPI + a11y permission (M, dep: LNX-002), LNX-006 · SPIKE: Fcitx5 addon API + version pin (L, dep: LNX-003) — **RL2**, LNX-007 · SPIKE: XGrabKeyboard + XTEST glyph + Wayland detect (L, dep: LNX-001) — **RL3/B10**, LNX-008 · SPIKE: GHA xvfb + AT-SPI trên runner (M, dep: LNX-002/005) (+2 more)

### Community 716 - "with"
Cohesion: 0.25
Nodes (8): with, components, if-no-files-found, name, path, persist-credentials, shared-key, targets

### Community 717 - "T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005"
Cohesion: 0.29
Nodes (7): LNX-030 · `lc_field_detect` R1–R10 + mock tests (M) — `P3-4 §2`, LNX-031 · Cache + AT-SPI event invalidate + budget (M), LNX-032 · Preset 20 app + corpus ≥ 40 case (M) — `P3-4 §3`, LNX-033 · Appdb loader + `ime_appdb_verify` (S) — P0-2 §1, không viết lại, LNX-034 · Override chain `P3-4 §6` (path Linux) (M), LNX-035 · `doctor` env matrix + framework auto (M) — `P3-4 §7`, `P3-5 §6`, T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005

### Community 718 - "repo_root"
Cohesion: 0.27
Nodes (12): ascii_ps1(), bot_branches(), c_literals(), git_list(), has_python_shebang(), is_python_interpreter(), is_python_path(), iss_tabs() (+4 more)

### Community 719 - "copr"
Cohesion: 0.33
Nodes (6): container, if, needs, runs-on, timeout-minutes, copr

### Community 721 - "P4-0 — MASTER PLAN: Trợ lý ngữ pháp tiếng Việt (Assist) cho TextVN"
Cohesion: 0.17
Nodes (11): 0. Tóm tắt điều hành, 10. Rủi ro & giảm thiểu (cập nhật sau vòng 3–5), 12. Việc cần làm ngay, 13. Liên kết, 1. Bối cảnh & mapping với PLAN hiện có, 2. Mục tiêu & phiêu miêu, 6. Giao diện người dùng (Design view), 7. Cấu hình (schema) (+3 more)

### Community 722 - "mac_trace.rs"
Cohesion: 0.25
Nodes (7): engine_options(), IMK_CAPS, non_preedit(), resolve_hint(), run_emitted(), u32_of(), output_strategy()

### Community 723 - "TSF typing overhaul — sửa lỗi "không gõ được tiếng Việt" + giảm heuristic AV"
Cohesion: 0.40
Nodes (4): 1. Nguyên nhân gốc (Findings — G6, giữ ID), 2. Mô hình composition (quyết định kiến trúc), 3. Giảm heuristic AV (bổ sung `antivirus-false-positive.md` §9), TSF typing overhaul — sửa lỗi "không gõ được tiếng Việt" + giảm heuristic AV

### Community 724 - "PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms)"
Cohesion: 0.50
Nodes (3): EN, PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms), Review round 2 (CHAN-1 + CHAN-2)

### Community 726 - "G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast"
Cohesion: 0.50
Nodes (3): EN, G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast, VI

### Community 727 - "e168_ui_hints_match_rules.rs"
Cohesion: 0.48
Nodes (4): catalog(), e168_chu_huong_dan_go_tat_co_cach_bung_va_gioi_han_dung(), e168_chu_huong_dan_tu_dien_en_khop_luat(), vi_of()

### Community 728 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 729 - "2. Phương pháp"
Cohesion: 0.33
Nodes (6): 2.1 Quần thể, 2.2 Lấy mẫu, 2.3 Gán nhãn tay (không lấy output engine), 2.4 Kiểm chứng "bộ nhớ" bằng chính engine, 2.5 Quy ước tiền tố `~` (mở rộng có kiểm soát), 2. Phương pháp

### Community 730 - "3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM""
Cohesion: 0.29
Nodes (7): 1. Giải mã toàn diện lịch sử 10 vòng thử nghiệm thất bại trên Microsoft Store, 2. Bằng chứng thép từ Vòng 9: Sự thất bại của bản Per-user 0.2.23 chứng minh dứt điểm giả thuyết "Validator chỉ đọc HKLM", 3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM", 3. Đánh giá kỹ thuật về Bản cài đặt Máy (Machine-Install Variant), 4. Kế hoạch hành động dứt điểm theo thứ tự ưu tiên, Bước 1: Nộp bản Machine `TextVN-setup-0.2.23-windows-x64-machine.exe`, Bước 2: Chuyển sang MSIX Full-Trust nếu Bản Máy bị chặn UAC

### Community 731 - "ime_session_event"
Cohesion: 0.20
Nodes (10): ime_session_event, abi_version, arg, ch, kind, mods, now_ms, text (+2 more)

### Community 732 - "ime_session_event"
Cohesion: 0.20
Nodes (10): ime_session_event, abi_version, arg, ch, kind, mods, now_ms, text (+2 more)

### Community 733 - "wayland-im-e2e.sh"
Cohesion: 0.36
Nodes (6): run_case(), wayland-im-e2e.sh script, start_im(), stop_im(), WAYLAND_DISPLAY, XDG_RUNTIME_DIR

### Community 734 - "apply"
Cohesion: 0.25
Nodes (4): apply(), apply_with_undo(), expansion(), q()

### Community 735 - "[0.2.112] — 2026-12-07"
Cohesion: 0.29
Nodes (7): [0.2.112] — 2026-12-07, Changed, Dành cho người phát triển, For developers, Mới, New, Thay đổi

### Community 736 - "e227_context_check_pnb.rs"
Cohesion: 0.29
Nodes (5): e227_bam_chuot_cho_khac_khong_dung_cau_cu(), e227_chi_doi_chieu_khi_can(), e227_o_chat_bo_roi_tra_con_tro_sau_khi_gui(), options(), Typist

### Community 737 - "T5 — Tray / Settings / Packaging (tuần 11–14)"
Cohesion: 0.25
Nodes (8): LNX-050 · Tray SNI + menu 9 mục + single instance (M) — `P3-5 §1`, LNX-051 · IPC server + watcher + health (L) — `P3-5 §2/§4`, LNX-052 · Settings GTK4 6 tab + parity checklist (L) — `P3-5 §3`, LNX-053 · systemd user unit + config init + hot-reload (M), LNX-054 · `.deb` cài/gỡ sạch (L) — `P3-5 §5`, LNX-055 · `doctor` full (M) — `P3-5 §6`, LNX-056 · Update-notify + `.rpm` + AUR (M) — `P3-5 §7/§8`, T5 — Tray / Settings / Packaging (tuần 11–14)

### Community 738 - "T6 — Test & hardening (tuần 15–18)"
Cohesion: 0.25
Nodes (8): LNX-060 · AT-SPI driver `tools/linux/atspi-driver` (L) — `P3-6 §4`, LNX-061 · Targets JSON 12 app (cùng format 3 OS) (M), LNX-062 · Perf bench + `perf/baseline-linux.json` (M) — `P3-6 §5`, LNX-063 · Soak 24h script × 2 (X11 + Wayland VM) (M), LNX-064 · CI jobs linux + dist matrix (M) — `P3-6 §8`, LNX-065 · Fuzz + ASan/valgrind job (S), LNX-066 · Security + license checklist Phần 3 (M) — Handbook §8 + audit x11 (P3-3 §7), T6 — Test & hardening (tuần 15–18)

### Community 739 - "[0.2.124] — 2026-12-24"
Cohesion: 0.29
Nodes (7): [0.2.124] — 2026-12-24, Changed, Fixed, Mới, New, Sửa lỗi, Thay đổi

### Community 741 - "ime_key"
Cohesion: 0.22
Nodes (9): ime_key, abi_version, ch, is_injected, is_repeat, key_down, mods, _reserved (+1 more)

### Community 742 - "E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches"
Cohesion: 0.50
Nodes (3): E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches, EN, VI

### Community 743 - "keymap"
Cohesion: 0.29
Nodes (6): down(), Lcg, LETTERS, opts_variant(), r2_173_chu_mo_bang_tab_that_o_moi_phim_fuzz(), SEEDS

### Community 744 - "LOOP-5 — 0 cấp phát heap khi gõ tiếng Việt (đường nóng `KeyDown`) / Zero heap allocations while typing Vietnamese"
Cohesion: 0.50
Nodes (3): EN, LOOP-5 — 0 cấp phát heap khi gõ tiếng Việt (đường nóng `KeyDown`) / Zero heap allocations while typing Vietnamese, VI

### Community 745 - "LOOP-5b — 0 cấp phát cho Backspace trong từ và ranh giới khôi phục tiếng Anh / Zero allocations for in-word Backspace and English-restore boundaries"
Cohesion: 0.50
Nodes (3): EN, LOOP-5b — 0 cấp phát cho Backspace trong từ và ranh giới khôi phục tiếng Anh / Zero allocations for in-word Backspace and English-restore boundaries, VI

### Community 746 - "[0.2.118] — 2026-12-12"
Cohesion: 0.40
Nodes (5): [0.2.118] — 2026-12-12, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 747 - "LOOP-5f — 0 cấp phát trên đường IMK (macOS) / Zero allocations on the IMK (macOS) path"
Cohesion: 0.50
Nodes (3): EN, LOOP-5f — 0 cấp phát trên đường IMK (macOS) / Zero allocations on the IMK (macOS) path, VI

### Community 748 - "[0.2.101] — 2026-11-30"
Cohesion: 0.40
Nodes (5): [0.2.101] — 2026-11-30, Changed, Fixed, Sửa lỗi, Thay đổi

### Community 749 - "emoji_search_vi_e156.rs"
Cohesion: 0.33
Nodes (3): e156_am_chu_thich_khong_lap_cum_khong_thuc_the_xml(), e156_duong_moi_emoji_tim_duoc_bang_tu_khoa_viet_dau_tien(), first_vi_word()

### Community 750 - "math_guide_examples.rs"
Cohesion: 0.20
Nodes (14): apply(), apply_from(), key(), sim1_pass_backspace_ctrl_space_va_ky_tu_dieu_khien(), sim1_replace_commit(), sim1_xoa_lem_text_co_san_la_loi(), check(), checker_catches_wrong_examples() (+6 more)

### Community 751 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 752 - "hud_pause_ms"
Cohesion: 0.33
Nodes (6): $comment, default, maximum, minimum, type, hud_pause_ms

### Community 753 - "ARM-M3 — ký Developer ID + notarize trong release.yml, kiểm trên CI (claude-opus-7e41b2d9) · Developer ID signing + notarization wired into release.yml, proven on CI"
Cohesion: 0.50
Nodes (3): ARM-M3 — ký Developer ID + notarize trong release.yml, kiểm trên CI (claude-opus-7e41b2d9) · Developer ID signing + notarization wired into release.yml, proven on CI, EN, VI

### Community 754 - "LOOP-1 phần 1 — hàng đợi đường chậm của session (P0-8 §7) · Part 1 — the session's slow-path queue"
Cohesion: 0.50
Nodes (3): EN, LOOP-1 phần 1 — hàng đợi đường chậm của session (P0-8 §7) · Part 1 — the session's slow-path queue, VI

### Community 755 - "RSI-6 phần 1 — "giấc mơ" hợp nhất hồ sơ trong phiên (P0-8 §6 M5) · Part 1 — in-session dream consolidation"
Cohesion: 0.50
Nodes (3): EN, RSI-6 phần 1 — "giấc mơ" hợp nhất hồ sơ trong phiên (P0-8 §6 M5) · Part 1 — in-session dream consolidation, VI

### Community 756 - "WL-1 — backend Wayland input-method-v2 cho wlroots (P0-5 §7.3) · Wayland input-method-v2 backend for wlroots"
Cohesion: 0.50
Nodes (3): EN, VI, WL-1 — backend Wayland input-method-v2 cho wlroots (P0-5 §7.3) · Wayland input-method-v2 backend for wlroots

### Community 757 - "ENT-POLICY-1 — chính sách quản trị doanh nghiệp / Enterprise admin policy"
Cohesion: 0.40
Nodes (4): EN, ENT-POLICY-1 — chính sách quản trị doanh nghiệp / Enterprise admin policy, Review G29 (tự review, 9 nhóm), VI

### Community 758 - "ime_assist_plan"
Cohesion: 0.25
Nodes (8): ime_assist_plan, abi_version, delete_chars, delete_from, delete_glyphs, fixed_count, original_tail, replacement

### Community 759 - "emoji_guide_doc.rs"
Cohesion: 0.16
Nodes (7): vi_display_keywords(), category_labels(), cell(), emoji_guide_doc_khop_danh_muc(), emoji_guide_doc_pnb(), render(), repo_root()

### Community 762 - "[0.2.109] — 2026-12-05"
Cohesion: 0.29
Nodes (7): [0.2.109] — 2026-12-05, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 763 - "Spike SPK-RSI — KSR-oracle thật của dự đoán so với số Dream RSI 22% (hấp thụ vào `tools/bench`)"
Cohesion: 0.29
Nodes (7): 1. Câu hỏi và tiêu chí đóng, 2. Phương pháp, 3. Kết quả (sau sửa R2-174), 3b. Sau hấp thụ — số với cổng ngôn ngữ RSI-7 + lọc E84 (0.2.96, `textvn-bench dream-rsi`), 4. Kết luận, 5. Tái lập, Spike SPK-RSI — KSR-oracle thật của dự đoán so với số Dream RSI 22% (hấp thụ vào `tools/bench`)

### Community 764 - "doc_images.rs"
Cohesion: 0.44
Nodes (10): DOCS, e159_bo_doc_duong_dan_anh(), e159_khong_anh_thua_va_khong_qua_nang(), e159_readme_vi_en_cung_bo_anh(), e159_tai_lieu_co_anh_va_anh_ton_tai(), e247_nut_tai_cung_co(), image_refs(), read() (+2 more)

### Community 765 - "3.2. Lỗi gõ chữ bị gạch chân (Underline / Preedit Artifacts) trên Windows, macOS và Linux"
Cohesion: 0.33
Nodes (6): 3.2. Lỗi gõ chữ bị gạch chân (Underline / Preedit Artifacts) trên Windows, macOS và Linux, 3.3. Vấn đề phải chạy bằng quyền Administrator mới đăng ký được TSF trên Windows 11, 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU, A. Trên Windows: Thiếu sót đăng ký Display Attribute Provider với Category Manager, B. Trên macOS: Cấu hình `non_preedit` bị bỏ quên trong IMK, C. Trên Linux: Chỉ sử dụng Client Preedit tiêu chuẩn

### Community 766 - "ime_context"
Cohesion: 0.22
Nodes (9): ime_context, abi_version, app_id, caps, element_name, enabled, field_role, hint (+1 more)

### Community 767 - "include"
Cohesion: 0.25
Nodes (8): apt_archive, de, image, label, mode, pkgs, tag, include

### Community 768 - "textvn_core"
Cohesion: 0.05
Nodes (34): e119_am_dau_cach_thua_ky_tu_la_trung_va_tat_hoc(), e119_bien_do_dai_va_so_tu(), e119_bien_lap_cung_cap_khong_nhan_ban(), e119_duong_cap_hop_le_vao_ho_so(), engine(), pairs(), e55_am_khong_dem_key_up_phim_bom_chord_dieu_huong_khi_math_bat(), e55_bien_leader_bi_nuot_van_la_mot_phim_that() (+26 more)

### Community 769 - "ime_instance_free"
Cohesion: 0.12
Nodes (34): assist_check_ignores_clean_or_english_text(), assist_check_instance_reads_sentence_buffer(), assist_plan_sentence_fix_happy_path(), assist_plan_sentence_fix_no_issues_and_rejects_bad_args(), assist_plan_sentence_fix_space_before_punct(), assist_plan_sentence_fix_tail_only_and_null_inst(), assist_rejects_bad_args(), assist_sentence_tail_and_glyph_len() (+26 more)

### Community 770 - "ime_key"
Cohesion: 0.22
Nodes (9): ime_key, abi_version, ch, is_injected, is_repeat, key_down, mods, _reserved (+1 more)

### Community 771 - "release.yml"
Cohesion: 0.06
Nodes (31): concurrency, cancel-in-progress, group, env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, CARGO_TERM_COLOR, RUST_BACKTRACE (+23 more)

### Community 772 - "EN"
Cohesion: 0.50
Nodes (4): EN, SF-12 — Ánh xạ phím Linux một nguồn / Linux key mapping from one source, VI, sf12_toolkit_ch_chi_thay_bang_unicode()

### Community 773 - "4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)"
Cohesion: 0.33
Nodes (6): 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX), Phát hiện W-01: Hook bàn phím toàn cục `WH_KEYBOARD_LL` trong Tray, Phát hiện W-02: Lỗ hổng nâng quyền Portable UAC, Phát hiện W-03: Sửa đổi Registry Windows Hotkey thiếu hoàn trả, Phát hiện W-04: Thiếu kiểm soát truy cập (DACL) trên Named Pipe IPC, Phát hiện W-05: Đóng gói MSIX và bài toán Full-Trust

### Community 774 - "E137 — apt-get trong CI có thử lại / CI apt-get retries"
Cohesion: 0.50
Nodes (3): E137 — apt-get trong CI có thử lại / CI apt-get retries, EN, VI

### Community 775 - "selection.rs"
Cohesion: 0.15
Nodes (14): ImRequest, exact_output_matches_linux_c_path(), fixes_repeated_word_both_caret_ends(), hotkey_pnb(), is_selection_check_hotkey(), long_selection_over_old_cap(), mods(), plan_selection_fix() (+6 more)

### Community 776 - "LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event"
Cohesion: 0.50
Nodes (3): EN, LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event, VI

### Community 777 - "Văn phong tài liệu cho người dùng"
Cohesion: 0.29
Nodes (7): 1. Viết cho ai, 2. Nên, 3. Tránh, 4. CHANGELOG, 5. Chữ trong giao diện (không chỉ tài liệu), 6. Tự kiểm trước khi commit, Văn phong tài liệu cho người dùng

### Community 781 - "4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)"
Cohesion: 0.29
Nodes (7): 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX), Phát hiện W-01: Hook bàn phím toàn cục `WH_KEYBOARD_LL` trong Tray, Phát hiện W-02: Lỗ hổng nâng quyền Portable UAC, Phát hiện W-03: Sửa đổi Registry Windows Hotkey thiếu hoàn trả, Phát hiện W-04: Thiếu kiểm soát truy cập (DACL) trên Named Pipe IPC, Phát hiện W-05: Đóng gói MSIX và bài toán Full-Trust, Phát hiện W-06: Điểm mù kiến trúc 32-bit WOW64 — Zalo PC và toàn bộ ứng dụng x86 không thể nạp TSF DLL 64-bit

### Community 782 - "3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions)"
Cohesion: 0.33
Nodes (6): 1. Đánh giá thành quả: Đập tan hoàn toàn 3 lỗi kiểm duyệt tự động cố hữu, 2. Giải mã thông báo mới từ Store: Chính sách 10.2.9 (Security - Package Submissions), 3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions), 3. Hai phương án xử lý do chính Microsoft đề xuất và lộ trình hành động chi tiết, Phương án 1: Ký số cho file EXE bằng chứng thư số tin cậy (Giữ luồng Win32 EXE), Phương án 2 (Khuyến nghị hàng đầu): Repackage sang MSIX Full-Trust (Microsoft Ký số Miễn phí)

### Community 783 - "3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU"
Cohesion: 0.33
Nodes (6): 3.2. Lỗi gõ chữ bị gạch chân (Underline / Preedit Artifacts) trên Windows, macOS và Linux, 3.3. Vấn đề phải chạy bằng quyền Administrator mới đăng ký được TSF trên Windows 11, 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU, A. Trên Windows: Thiếu sót đăng ký Display Attribute Provider với Category Manager, B. Trên macOS: Cấu hình `non_preedit` bị bỏ quên trong IMK, C. Trên Linux: Chỉ sử dụng Client Preedit tiêu chuẩn

### Community 784 - "ime_session_cmd"
Cohesion: 0.33
Nodes (6): ime_session_cmd, arg0, arg1, kind, text_len, text_off

### Community 785 - ".hide"
Cohesion: 0.15
Nodes (11): [0.2.116] — 2026-12-08, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi, AUDIT-114 Batch 3 — `E175` & `E176` (`#362`, `#363`) (+3 more)

### Community 786 - "Spike WIN-004 — UIA latency & IsPassword (`spikes/uia-probe`)"
Cohesion: 0.22
Nodes (9): §1.1 Chạy lại từ repo — validate reproduce (09:53 cùng ngày, n=20), 1. Bảng ms/query — 10 phần tử (n=20/query), 2. Property cold/warm, 3. ControlType id — ground truth runtime (39 static, dump bằng `controltype_ids.ps1`), 4. Findings `S4-{n}` (không xóa — bổ sung `docs/specs/win-test-common-errors.md` khi là lỗi script), 5. Kết luận cache strategy (acceptance `P1-3 §2`), 6. Limitation & follow-up, 7. Reproduce (+1 more)

### Community 787 - "atomic"
Cohesion: 0.28
Nodes (4): HR_CLASS_E_NOAGGREGATION, HR_E_POINTER, HR_S_OK, OBJECT_COUNT

### Community 788 - "jobs"
Cohesion: 0.20
Nodes (10): name, needs, runs-on, timeout-minutes, jobs, e2e-desktop, linux-adapters, name (+2 more)

### Community 789 - "ime_result"
Cohesion: 0.20
Nodes (10): ime_result, abi_version, action, cursor_left, delete_count, flags, insert, insert_len (+2 more)

### Community 790 - "[0.2.89] — 2026-11-25"
Cohesion: 0.40
Nodes (5): [0.2.89] — 2026-11-25, Added, Changed & Fixed, Kiểm thử / Testing, Testing, Tính năng mới & Sửa lỗi / Added, Changed & Fixed

### Community 791 - "BR-KEEP — Khai báo giữ nhánh trên board / Declaring kept branches on the board"
Cohesion: 0.50
Nodes (3): BR-KEEP — Khai báo giữ nhánh trên board / Declaring kept branches on the board, EN, VI

### Community 792 - "E137-TO — apt trong CI có timeout kết nối / CI apt connection timeouts"
Cohesion: 0.50
Nodes (3): E137-TO — apt trong CI có timeout kết nối / CI apt connection timeouts, EN, VI

### Community 793 - "emoji_6f_open_full.rs"
Cohesion: 0.46
Nodes (6): e6f_kind_19_khop_bon_noi(), e6f_luat_nhan_dien_dong_mo_mot_nguon(), e6f_moi_os_co_duong_mo_bang_day_du(), e6f_nhan_dong_cuoi_chi_tu_danh_muc_chung(), read(), root()

### Community 794 - "idle_poll.rs"
Cohesion: 0.36
Nodes (10): CAU_LOI, loop1_bat_duong_cham_timer_chi_xep_viec_poll_moi_hien(), loop1_dau_vao_moi_huy_ket_qua_cu(), loop1_mac_dinh_timer_chay_ngay_nhu_cu(), loop1_ngan_sach_nho_hon_chi_phi_thi_hoan_khong_bo(), loop1_tat_duong_cham_xoa_viec_dang_cho(), mk(), shows() (+2 more)

### Community 796 - "[0.2.14] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.14] — 2026-10-03, Changed — UI thống nhất 3 nền tảng (yêu cầu chủ repo: "buộc phải giống nhau"), Fixed (Windows), Tests

### Community 797 - "ime_assist_plan"
Cohesion: 0.25
Nodes (8): ime_assist_plan, abi_version, delete_chars, delete_from, delete_glyphs, fixed_count, original_tail, replacement

### Community 798 - "x86probe/src/main.rs"
Cohesion: 0.22
Nodes (3): EDIT, main(), wndproc()

### Community 800 - "[0.2.81] — 2026-11-18"
Cohesion: 0.50
Nodes (4): [0.2.81] — 2026-11-18, Sửa lỗi / Fixed, Thay đổi / Changed, Thêm mới / Added

### Community 801 - "[0.2.128] — 2026-12-26"
Cohesion: 0.67
Nodes (3): [0.2.128] — 2026-12-26, Fixed, Sửa lỗi

### Community 802 - "export_diagnostics_zip"
Cohesion: 0.24
Nodes (10): collect_linux_install_diag_tail(), collect_log_tail(), collect_windows_register_log_tail(), export_config_never_contains_user_authored_content(), export_diagnostics_zip(), redact_paths_replaces_username(), redact_sensitive_paths(), redact_user_content() (+2 more)

### Community 803 - "run_tray_app"
Cohesion: 0.29
Nodes (4): IDI_ICON_E, IDI_ICON_T, IDI_ICON_V, load_app_icon()

### Community 804 - "SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Verification, SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`), VI

### Community 805 - "T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007"
Cohesion: 0.33
Nodes (6): LNX-040 · Process skeleton + focus watch + grab per-app (M) — `P3-3 §2/§4`, LNX-041 · Callback + self-disable (M) — `P3-3 §3`, LNX-042 · Injection theo spike LNX-007 + marker (L) — `P3-3 §5/§6`, LNX-043 · Watchdog + ipc + health (M) — `P3-5 §4`, LNX-044 · Wayland guard + `docs/security/x11-grant.md` (S), T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007

### Community 806 - "tag"
Cohesion: 0.20
Nodes (10): tag, on, workflow_dispatch, workflow_run, default, description, required, inputs (+2 more)

### Community 807 - "coordination/ — giao nhận việc & thông báo giữa các agent (G21)"
Cohesion: 0.29
Nodes (6): 1. Một nguồn sự thật: `coordination/board.jsonl`, 2. Định danh agent, 3. Quy tắc giao nhận việc (R1–R20), 4. Mảnh ghi chú phát hành `coordination/changes/<TASK>.md`, 5. Ví dụ một vòng, coordination/ — giao nhận việc & thông báo giữa các agent (G21)

### Community 808 - "suggestions_for"
Cohesion: 0.38
Nodes (9): class_of(), close_spell_document(), contains_word(), language_match(), ns_string_from(), probe(), sel_of(), Session (+1 more)

### Community 809 - "verify-ubuntu"
Cohesion: 0.29
Nodes (7): verify-ubuntu, container, name, needs, runs-on, steps, timeout-minutes

### Community 810 - "Mutex"
Cohesion: 0.19
Nodes (9): APP_INSTANCE, apply_toggle_tap(), HOTKEY_TAP, LOCK_MEMORY, persist_state_now(), spawn_state_persister(), STATE_PERSISTER, TAP_DIAG (+1 more)

### Community 811 - "ime_imk_op"
Cohesion: 0.40
Nodes (5): ime_imk_op, arg, kind, text_len, text_off

### Community 812 - "[0.2.73] — 2026-11-08"
Cohesion: 0.40
Nodes (5): [0.2.73] — 2026-11-08, Added, Added (công cụ đo, không đổi hành vi sản phẩm), Changed, Fixed

### Community 813 - "ime_imk_plan"
Cohesion: 0.33
Nodes (6): ime_imk_op_v1, ime_imk_plan, abi_version, arena, count, ops

### Community 814 - "[0.2.38] — 2026-10-24"
Cohesion: 0.50
Nodes (4): [0.2.38] — 2026-10-24, Added, Changed, Fixed

### Community 815 - "ime_suggest"
Cohesion: 0.40
Nodes (5): ime_suggest, abi_version, count, items, lens

### Community 816 - "[0.2.107] — 2026-12-05"
Cohesion: 0.29
Nodes (7): [0.2.107] — 2026-12-05, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 818 - "ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0)"
Cohesion: 0.33
Nodes (5): ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0), English, Summary, Tiếng Việt, Tóm tắt

### Community 819 - "Báo lỗ hổng bảo mật"
Cohesion: 0.50
Nodes (4): Báo lỗ hổng bảo mật, Cách báo, Phiên bản được hỗ trợ, TextVN bảo vệ bạn thế nào

### Community 820 - "[0.2.119] — 2026-12-21"
Cohesion: 0.40
Nodes (5): [0.2.119] — 2026-12-21, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 821 - "[0.2.33] — 2026-10-18"
Cohesion: 0.50
Nodes (4): [0.2.33] — 2026-10-18, Added, Changed, Fixed

### Community 822 - "12. Cập nhật 2026-11-08 — đo `spelling` bằng từ điển (P4-12a) và cảnh báo quá khớp"
Cohesion: 0.40
Nodes (5): 12.1 Số đo hiện tại (cùng 2 corpus, CLI debug rebuild), 12.2 Cảnh báo: recall 83,7 % KHÔNG còn là số độc lập, 12.3 Thí nghiệm bổ sung: spelling theo âm tiết bắt được gì mà bảng TYPOS không bắt?, 12.4 Công cụ cho P4-12c, 12. Cập nhật 2026-11-08 — đo `spelling` bằng từ điển (P4-12a) và cảnh báo quá khớp

### Community 823 - "HKEY"
Cohesion: 0.24
Nodes (12): delete_reg_value(), enum_subkeys(), is_service_profile_sid(), reg_read_named(), remove_ctf_assembly_defaults(), remove_input_method_override(), root_label(), unregister_cleanup_all_users() (+4 more)

### Community 824 - "English"
Cohesion: 0.50
Nodes (4): English, How TextVN protects you, How to report, Supported versions

### Community 825 - "EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay"
Cohesion: 0.50
Nodes (3): EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay, EN, VI

### Community 826 - "MathOutputMode"
Cohesion: 0.21
Nodes (11): e62_en_mode_winword_autobyapp_esc_and_altgr(), e62_immediate_chords_aliases_and_eval_without_sticky(), e62_math_spans_and_text_exit_preserve_vietnamese(), opts_math(), type_stream(), MathOutputMode, AutoByApp, Latex (+3 more)

### Community 827 - "4. Diễn giải"
Cohesion: 0.40
Nodes (5): 4.1 Luật khoảng trắng / hoa đầu câu: đáng tin trên văn bản thật, 4.2 `diacritic_typo` chỉ đạt **12,5 %** — bảng tra cứu ≠ kiểm tra chính tả, 4.3 Precision thật chỉ **56 %** — FPR thấp không có nghĩa ít báo nhầm, 4.4 Vì sao recall trên tập nhãn **không** phải recall quần thể, 4. Diễn giải

### Community 831 - "Vec"
Cohesion: 0.25
Nodes (10): apt_retry(), cargo_net_retry_missing(), find_apt_without_retries(), find_broken_c_literals(), find_docker_run_without_pull(), find_host_update_without_ms_drop(), find_mojibake_lines(), find_pkg_without_timeout() (+2 more)

### Community 832 - "BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard)"
Cohesion: 0.50
Nodes (3): BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard), EN, VI

### Community 833 - "E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines"
Cohesion: 0.50
Nodes (3): E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines, EN, VI

### Community 834 - "EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI"
Cohesion: 0.50
Nodes (3): EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI, EN, VI

### Community 836 - "[0.2.110] — 2026-12-05"
Cohesion: 0.29
Nodes (7): [0.2.110] — 2026-12-05, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 838 - "env"
Cohesion: 0.33
Nodes (6): env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, CARGO_TERM_COLOR, RUST_BACKTRACE, RUST_LOG

### Community 839 - "ViState"
Cohesion: 0.10
Nodes (14): ViState, ViStateStore, EnableGatingTests, 0. Thiết kế tóm tắt (Design Intent), 1. DFMEA (Design Failure Mode and Effects Analysis), 2. DRBFM (Design Review Based on Failure Mode), 3. Quyết định mở cho chủ repo (câu hỏi), 4. Đề xuất tối ưu thu được khi audit (thêm theo yêu cầu chủ repo) (+6 more)

### Community 840 - "QA-108 + DOC-HUMAN-1 — bảng `:` hiện xa chỗ gõ (E154), shortcode emoji, tài liệu người dùng"
Cohesion: 0.50
Nodes (3): QA-108 + DOC-HUMAN-1 — bảng `:` hiện xa chỗ gõ (E154), shortcode emoji, tài liệu người dùng, Review G29 (tự review, 9 nhóm), Yêu cầu (chủ repo)

### Community 841 - "repo-hygiene.yml"
Cohesion: 0.07
Nodes (34): concurrency, cancel-in-progress, group, env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, GH_TOKEN, PR (+26 more)

### Community 842 - "kwin-fake-keys.c"
Cohesion: 0.29
Nodes (4): key_for_char(), key_for_keysym(), main(), send_key()

### Community 843 - "13. P4-13 (2026-11-08) — `spelling` theo âm tiết đã vào sản phẩm"
Cohesion: 0.50
Nodes (4): 13.1 Số đo (cùng máy, build debug), 13.2 Thử nghiệm bị loại: "ngữ âm cho phép mọi thanh ở âm tiết mở", 13.3 Test khoá, 13. P4-13 (2026-11-08) — `spelling` theo âm tiết đã vào sản phẩm

### Community 844 - "2.2 Vòng 3 (2026-10-21) — mở rộng luật ngữ pháp + `--strict` / `--per-kind`"
Cohesion: 0.50
Nodes (4): 2.2 Vòng 3 (2026-10-21) — mở rộng luật ngữ pháp + `--strict` / `--per-kind`, Công cụ đo mở rộng (F81), Luật mới (loại **chỉ gợi ý**, không tự sửa — Fassist-90), Số đo sau khi thêm 3 luật

### Community 845 - "Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit"
Cohesion: 0.33
Nodes (6): Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit, Bổ sung sau commit `ec1ac2b` — triệt để hóa gợi ý lỗi đăng ký TSF (ảnh lỗi của người dùng), Kiểm chứng chạy trên host Windows (trước commit), Perf — job `perf regression` đỏ trên CI là **nhiễu runner**, không phải hồi quy, Phát hành — v0.2.2 đã publish (release candidate, chưa ký số), Trạng thái

### Community 846 - "compare"
Cohesion: 0.36
Nodes (10): check_session_budget(), compare(), compare_bao_thieu_baseline(), compare_bat_hoi_quy_qua_nguong(), compare_bat_vuot_ngan_sach(), dream(), dream_rsi_check_hoi_quy(), m() (+2 more)

### Community 847 - "1. Cài đặt hàng loạt"
Cohesion: 0.20
Nodes (10): 1. Cài đặt hàng loạt, 2. Chính sách quản trị, 3. Riêng tư và bảo mật, Kiểm tra, Linux, macOS, Triển khai TextVN cho doanh nghiệp, Ví dụ hay dùng (+2 more)

### Community 848 - "[0.2.85] — 2026-11-22"
Cohesion: 0.40
Nodes (5): [0.2.85] — 2026-11-22, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing

### Community 849 - "smoke-legacy-lts"
Cohesion: 0.22
Nodes (9): APT_ARCHIVE, DISTRO_IMAGE, smoke-legacy-lts, name, needs, runs-on, steps, timeout-minutes (+1 more)

### Community 851 - "UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A)"
Cohesion: 0.50
Nodes (3): EN, UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A), VI

### Community 852 - "[0.2.9] — 2026-10-02"
Cohesion: 0.50
Nodes (4): [0.2.9] — 2026-10-02, Added, Documented, Tests

### Community 853 - "linux-distro-matrix"
Cohesion: 0.33
Nodes (6): linux-distro-matrix, name, needs, runs-on, steps, timeout-minutes

### Community 854 - "env"
Cohesion: 0.33
Nodes (6): env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, CARGO_TERM_COLOR, RUST_BACKTRACE, RUST_LOG

### Community 855 - "[0.2.28] — 2026-10-10"
Cohesion: 0.40
Nodes (5): [0.2.28] — 2026-10-10, Added, Fixed — kiểm trên Windows 11 thật và rà soát đối kháng (R2-88…R2-98, chi tiết: `docs/release/code-review-2026-10-09-round2.md` §3.7), Fixed — rà soát mã nguồn chuyên sâu 2026-10-07 (chi tiết: `docs/release/code-review-2026-10-07.md`), Fixed — rà soát vòng 2: Microsoft Store, ký số, QA (chi tiết: `docs/release/code-review-2026-10-09-round2.md`)

### Community 856 - "[0.2.32] — 2026-10-12"
Cohesion: 0.40
Nodes (5): [0.2.32] — 2026-10-12, Changed, Fixed, Known issues, Security / quy trình

### Community 857 - "ime_session_cmd"
Cohesion: 0.33
Nodes (6): ime_session_cmd, arg0, arg1, kind, text_len, text_off

### Community 858 - "on"
Cohesion: 0.33
Nodes (6): on, pull_request, push, workflow_dispatch, branches, paths-ignore

### Community 859 - "with"
Cohesion: 0.25
Nodes (8): with, if-no-files-found, key, name, path, persist-credentials, restore-keys, shared-key

### Community 860 - "config.v1.schema.json"
Cohesion: 0.25
Nodes (7): additionalProperties, $comment, $id, required, $schema, title, type

### Community 861 - "[0.2.125] — 2026-12-25"
Cohesion: 0.67
Nodes (3): [0.2.125] — 2026-12-25, Fixed, Sửa lỗi

### Community 862 - "caps.rs"
Cohesion: 0.31
Nodes (4): is_closer(), is_sentence_end(), sentence_start(), starts()

### Community 863 - "distro-install-check.yml"
Cohesion: 0.25
Nodes (7): defaults, run, jobs, name, permissions, contents, shell

### Community 864 - "ubuntu-series.sh"
Cohesion: 0.57
Nodes (6): lp_get(), published_rustc(), published_version(), rust_num(), ubuntu-series.sh script, ver_num()

### Community 865 - "include"
Cohesion: 0.25
Nodes (8): channel, image, name, since, strategy, include, fail-fast, matrix

### Community 866 - "[0.2.108] — 2026-12-05"
Cohesion: 0.29
Nodes (7): [0.2.108] — 2026-12-05, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 867 - "U-REWORD — chữ giao diện đổi lời khi gom về `data/ui/strings.toml` (PR #320)"
Cohesion: 0.40
Nodes (4): Cách kiểm lại, Không còn là chữ giao diện (đã chuyển sang test theo id), U-REWORD — chữ giao diện đổi lời khi gom về `data/ui/strings.toml` (PR #320), Đổi lời có chủ ý (theo `DOC-STYLE.md`: nói với người dùng, bỏ mã nội bộ)

### Community 868 - "[0.2.70] — 2026-11-08"
Cohesion: 0.67
Nodes (3): [0.2.70] — 2026-11-08, Fixed, Tests

### Community 869 - "windows-2025-e2e"
Cohesion: 0.40
Nodes (5): windows-2025-e2e, name, needs, runs-on, timeout-minutes

### Community 870 - "spikes/README.md"
Cohesion: 0.07
Nodes (21): 1. Câu hỏi và tiêu chí đóng, 2. Thiết kế, 3. Kết quả CI, Spike SPK-ARM64X — một TIP cho tiến trình x64 giả lập và ARM64 native (`spikes/arm64x-forwarder`), 1. Bảng kết quả — Local vs GHA (n=1 mỗi dòng, 3 lần dispatch GHA), 2026-11-27 — mở lại thành SPK-RUNNER (ma trận runner hiện tại), 2. Findings `S5-{n}` (không xóa), 3. Quyết định nightly (acceptance `P1-5 §1/§5`) (+13 more)

### Community 871 - "e63_expert_personas_audit.rs"
Cohesion: 0.22
Nodes (9): opts_math(), opts_plain(), type_stream(), type_stream_with_strategy(), view1_math_researcher_latex_paper_and_delimiters(), view2_student_math_physics_chemistry_normal_mode(), view3_bilingual_vi_default_wins_vs_unikey_undo_en_wins(), view3_scientific_dev_terms_continuations_and_unikey_habits() (+1 more)

### Community 872 - "[0.2.117] — 2026-12-11"
Cohesion: 0.29
Nodes (7): [0.2.117] — 2026-12-11, Changed, Dành cho người phát triển, For developers, Mới, New, Thay đổi

### Community 873 - "submit"
Cohesion: 0.20
Nodes (10): run, name, url, submit, shell, defaults, environment, needs (+2 more)

### Community 874 - "emoji5d_session_ghost_abi.rs"
Cohesion: 0.49
Nodes (8): emoji5d_am_secure_tu_khong_khop_va_khong_engine(), emoji5d_bien_cap_vua_khit_thieu_mot_byte_va_null(), emoji5d_duong_session_tra_hint_trung_ban_instance(), hint(), LINUX, session(), set_secure(), type_str()

### Community 875 - "UI-STRINGS — kế hoạch hợp nhất chữ giao diện về một nguồn (G22)"
Cohesion: 0.22
Nodes (7): 1. Nguyên tắc, 2. Hiện trạng đo được (2026-12-06, sau thẻ U-0), 3. Các cụm chép tay cần hợp nhất (kết quả rà soát), 4. Thẻ việc, 5. Quy tắc làm việc chung, 6. Tiêu chí hoàn thành toàn bộ, UI-STRINGS — kế hoạch hợp nhất chữ giao diện về một nguồn (G22)

### Community 877 - "test-macos-replace-old.sh script"
Cohesion: 0.70
Nodes (4): agent_exe(), fail(), no_receipt(), test-macos-replace-old.sh script

### Community 878 - "textvn_session"
Cohesion: 0.07
Nodes (28): commit(), pre(), wl1_preedit_byte_offset_va_commit_cuoi_lo(), wl1_ranh_gioi_commit_chu_roi_moi_forward_phim(), wl1_thu_hoi_preedit_va_lenh_khong_doi_van_ban(), wl1_xoa_truoc_caret_doi_ky_tu_sang_byte_theo_van_ban_da_biet(), assist_idle2_am_go_cham_hoac_chua_du_mau_giu_1_giay(), assist_idle2_duong_go_nhanh_doi_nua_giay() (+20 more)

### Community 880 - "tag"
Cohesion: 0.20
Nodes (10): tag, on, workflow_dispatch, workflow_run, description, required, type, inputs (+2 more)

### Community 881 - "verify"
Cohesion: 0.20
Nodes (10): verify, mode, pkg_name, sha256, tag, version, if, outputs (+2 more)

### Community 882 - "PickerLayout"
Cohesion: 0.25
Nodes (5): PickerLayout, .BROWSER, .GRID, .LIST, sf7_dong_thi_khong_xu_ly_phim()

### Community 883 - "E248"
Cohesion: 0.50
Nodes (3): E248, EN, VI

### Community 884 - "wnd_proc"
Cohesion: 0.22
Nodes (3): E255 — Windows TSF bọc `catch_unwind` và `try_borrow*` cho mọi Win32 callback (#507), A11. [TRUNG] `svc.rs:135-235` — `RwLock.write().unwrap()`: poison → panic dây chuyền trong `wnd_proc`. **Fix:** `unwrap_or_else(|e| e.into_inner())`., wnd_proc()

### Community 885 - "check-repo-install.sh"
Cohesion: 0.52
Nodes (6): DEBIAN_FRONTEND, installed_version(), setup_repo(), check-repo-install.sh script, sudo(), try_install()

### Community 886 - "QA-109 — bảng nổi đúng DPI hai màn hình (E158) · ảnh tài liệu (E159) · chú thích emoji (E160) · bỏ đại từ "nó" (E161)"
Cohesion: 0.40
Nodes (4): EN, QA-109 — bảng nổi đúng DPI hai màn hình (E158) · ảnh tài liệu (E159) · chú thích emoji (E160) · bỏ đại từ "nó" (E161), Review G29 (tự review, 9 nhóm), Yêu cầu (chủ repo, 2026-12-05)

### Community 887 - "publish-obs.sh script"
Cohesion: 0.83
Nodes (3): publish-obs.sh script, status_of(), xml_escape()

### Community 888 - "[0.2.71] — 2026-11-08"
Cohesion: 0.67
Nodes (3): [0.2.71] — 2026-11-08, Changed, Tests

### Community 889 - "[0.2.127] — 2026-12-26"
Cohesion: 0.40
Nodes (5): [0.2.127] — 2026-12-26, Changed, Dành cho người phát triển, For developers, Thay đổi

### Community 890 - "install"
Cohesion: 0.33
Nodes (6): container, name, needs, runs-on, timeout-minutes, install

### Community 891 - "plan"
Cohesion: 0.33
Nodes (6): plan, version, if, outputs, runs-on, timeout-minutes

### Community 893 - "ime_imk_op"
Cohesion: 0.40
Nodes (5): ime_imk_op, arg, kind, text_len, text_off

### Community 894 - "E168 — Chữ hướng dẫn Từ điển EN / Gõ tắt khớp luật thật / UI hints match the real rules"
Cohesion: 0.50
Nodes (3): E168 — Chữ hướng dẫn Từ điển EN / Gõ tắt khớp luật thật / UI hints match the real rules, EN, VI

### Community 895 - "ime_imk_plan"
Cohesion: 0.33
Nodes (6): ime_imk_op_v1, ime_imk_plan, abi_version, arena, count, ops

### Community 896 - "ime_session_out"
Cohesion: 0.33
Nodes (6): ime_session_cmd_v1, ime_session_out, abi_version, arena, cmds, count

### Community 897 - "0.2.118 — Chọn đúng gói Linux, cài nhầm gói: nghiệp vụ IN-01..IN-03, 5 Why + 1 How, DFMEA, DRBFM (2026-12-12)"
Cohesion: 0.14
Nodes (13): 0.2.118 — Chọn đúng gói Linux, cài nhầm gói: nghiệp vụ IN-01..IN-03, 5 Why + 1 How, DFMEA, DRBFM (2026-12-12), 10. E198 — bản sửa E196 còn hở khe fsync, 11. E199 — đột biến ARM-W5b không khôi phục được DLL đang bị nạp (CI Windows ARM64), 12. E202 — e2e-desktop: phím đầu đi thô trước khi Fcitx5 nạp addon, 1. Bản đồ phân mảnh Linux và gói tương ứng, 2. Nghiệp vụ bắt buộc, 3. 5 Why + 1 How, 4. DFMEA (+5 more)

### Community 898 - "[0.2.129] — 2026-12-27"
Cohesion: 0.40
Nodes (5): [0.2.129] — 2026-12-27, Fixed, Mới, New, Sửa lỗi

### Community 900 - "[0.2.47] — 2026-10-26"
Cohesion: 0.67
Nodes (3): [0.2.47] — 2026-10-26, Added, Fixed

### Community 901 - "E249"
Cohesion: 0.50
Nodes (3): E249, EN, VI

### Community 902 - "E250"
Cohesion: 0.50
Nodes (3): E250, EN, VI

### Community 904 - "Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất"
Cohesion: 0.50
Nodes (4): 0.2.13 — EN/VI đa nền tảng + fix macOS nuốt từ điển, 0.2.14 — DPI gốc + UI thống nhất + common errors, Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất, Phát hành + xác minh máy chủ repo

### Community 905 - "words"
Cohesion: 0.39
Nodes (5): decay_count_lon_giam_nua(), ho_so_nho_khong_prune(), merge_delta_va_prune(), prune_mot_lan_khi_ho_so_truong_thanh(), words()

### Community 906 - "ime_suggest"
Cohesion: 0.40
Nodes (5): ime_suggest, abi_version, count, items, lens

### Community 907 - "ime_session_out"
Cohesion: 0.33
Nodes (6): ime_session_cmd_v1, ime_session_out, abi_version, arena, cmds, count

### Community 908 - "ERR-ISSUES — Mỗi lỗi mới có một GitHub Issue / Every new bug gets a GitHub Issue"
Cohesion: 0.50
Nodes (3): EN, ERR-ISSUES — Mỗi lỗi mới có một GitHub Issue / Every new bug gets a GitHub Issue, VI

### Community 909 - "ime_assist_result"
Cohesion: 0.40
Nodes (5): ime_assist_issue_v1, ime_assist_result, abi_version, count, issues

### Community 910 - "ime_session_config"
Cohesion: 0.40
Nodes (5): ime_session_config, abi_version, caps, config_json, config_len

### Community 911 - "[0.2.114] — 2026-12-07"
Cohesion: 0.40
Nodes (5): [0.2.114] — 2026-12-07, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 913 - "ime_assist_result"
Cohesion: 0.40
Nodes (5): ime_assist_issue_v1, ime_assist_result, abi_version, count, issues

### Community 914 - "[0.2.83] — 2026-11-21"
Cohesion: 0.67
Nodes (3): [0.2.83] — 2026-11-21, Sửa lỗi / Fixed, Thêm mới / Added

### Community 915 - "ime_session_config"
Cohesion: 0.40
Nodes (5): ime_session_config, abi_version, caps, config_json, config_len

### Community 917 - "[0.2.121] — 2026-12-22"
Cohesion: 0.40
Nodes (5): [0.2.121] — 2026-12-22, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 918 - "[0.2.84] — 2026-11-22"
Cohesion: 0.40
Nodes (5): [0.2.84] — 2026-11-22, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing

### Community 920 - "EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20)"
Cohesion: 0.40
Nodes (4): EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20), EN, Review round 3 claude-opus-7e41b2d9 (CHAN-1/2/3) — accept đi qua pipeline như sự kiện session, Review round 4 (CHAN-4 + NIT)

### Community 921 - "DIST-PUB-1 — Tự động đẩy gói lên Launchpad PPA, OBS, Fedora COPR / Automatic publishing to Launchpad PPA, OBS, Fedora COPR"
Cohesion: 0.33
Nodes (5): DIST-PUB-1 — Tự động đẩy gói lên Launchpad PPA, OBS, Fedora COPR / Automatic publishing to Launchpad PPA, OBS, Fedora COPR, Kỹ thuật / Technical, Mới, New, Đề xuất dòng CHANGELOG (cho agent giữ rm-lock bản kế) / Proposed CHANGELOG lines

### Community 923 - "2. Kết quả kiểm thử"
Cohesion: 0.50
Nodes (4): 2. Kết quả kiểm thử, Gõ thật trên Windows (mỗi kịch bản, mỗi ứng dụng), Kịch bản 1 — Cài đặt, Kịch bản 2 — Giải nén ra dùng luôn

### Community 926 - "jobs"
Cohesion: 0.12
Nodes (16): jobs, obs, source, verify-debian, if, needs, runs-on, timeout-minutes (+8 more)

### Community 927 - "Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening"
Cohesion: 0.50
Nodes (4): Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening, Nguyên nhân + fix + bằng chứng, Phát hành — v0.2.10 & v0.2.11 đã publish, Sự cố phát hành mới (R4) — publish fail im lặng

### Community 928 - "on"
Cohesion: 0.33
Nodes (6): on, pull_request, workflow_run, paths, types, workflows

### Community 929 - "[0.2.102] — 2026-12-01"
Cohesion: 0.40
Nodes (5): [0.2.102] — 2026-12-01, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 930 - "with"
Cohesion: 0.67
Nodes (3): with, persist-credentials, sparse-checkout

### Community 931 - "smoke-imk.sh"
Cohesion: 0.48
Nodes (5): clear_doc(), read_doc(), say(), smoke-imk.sh script, type_keys()

### Community 932 - "[0.2.113] — 2026-12-07"
Cohesion: 0.40
Nodes (5): [0.2.113] — 2026-12-07, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 933 - "[0.2.120] — 2026-12-21"
Cohesion: 0.40
Nodes (5): [0.2.120] — 2026-12-21, Dành cho người phát triển, For developers, Mới, New

### Community 934 - "E251"
Cohesion: 0.50
Nodes (3): E251, EN, VI

### Community 937 - "ime_assist_result"
Cohesion: 0.40
Nodes (5): ime_assist_issue_v1, ime_assist_result, abi_version, count, issues

### Community 938 - "ime_session_config"
Cohesion: 0.40
Nodes (5): ime_session_config, abi_version, caps, config_json, config_len

### Community 939 - "[0.2.96] — 2026-11-28"
Cohesion: 0.40
Nodes (5): [0.2.96] — 2026-11-28, Added, Changed, Thay đổi / Changed, Thêm / Added

### Community 940 - "test-macos-universal-gate.sh"
Cohesion: 0.60
Nodes (4): ng(), ok(), test-macos-universal-gate.sh script, TEXTVN_UNI_LIPO

### Community 941 - "PhraseAsk"
Cohesion: 0.50
Nodes (4): PhraseAsk, CtrlSpace, Peek, Tab

### Community 943 - "Tail"
Cohesion: 0.50
Nodes (4): Tail, Clear, Pop, Replace

### Community 944 - "chat_app"
Cohesion: 0.71
Nodes (7): chat_app(), chat_close(), chat_late_reset(), chat_reset(), chat_slow_browser(), chat_title(), chat_wait()

### Community 945 - "ime_os_spell"
Cohesion: 0.67
Nodes (3): ime_os_spell, abi_version, ctx

### Community 946 - "ime_os_spell"
Cohesion: 0.67
Nodes (3): ime_os_spell, abi_version, ctx

### Community 947 - "QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates"
Cohesion: 0.29
Nodes (7): EN, QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates, Review QA-106 @ claude/qa105 — claude-opus-7e41b2d9 (tự review, chờ review độc lập D18) — 2026-12-04, Review đúng-sai lần 2 @ 1b129df5 — `/code-review` (tác nhân review riêng, chưa có agent khác hoạt động) — 2026-12-04, Tự review G29 / G29 self-review, VI, qa106_menu_chi_mot_muc_emoji_mo_bang_day_du()

### Community 948 - "[0.2.15] — 2026-10-03"
Cohesion: 0.67
Nodes (3): [0.2.15] — 2026-10-03, Fixed (Windows), Verified — toàn bộ luồng portable "chạy ngay" (yêu cầu chủ repo)

### Community 949 - "clippy-windows"
Cohesion: 0.50
Nodes (4): name, runs-on, timeout-minutes, clippy-windows

### Community 950 - "P0-1 — Repo layout, crate responsibilities, Build/Test/CI workflow"
Cohesion: 0.25
Nodes (7): 1. Workspace layout (nguồn sự thật — mọi agent phải tôn trọng), 2. Trách nhiệm từng crate & ranh giới, 3. Lệnh chuẩn (mọi agent dùng đúng, không bịa), 4. CI (GitHub Actions), 5. Versioning & branching, 6. Tham chiếu ngược, P0-1 — Repo layout, crate responsibilities, Build/Test/CI workflow

### Community 951 - "[0.2.46] — 2026-10-26"
Cohesion: 0.67
Nodes (3): [0.2.46] — 2026-10-26, Added, Fixed

### Community 952 - "11. Audit"
Cohesion: 0.25
Nodes (8): 11.1 Vòng 2 — "Nhất quán & Sẵn sàng" (đã xong ở v1), 11.2 Vòng 3–5 — review chuyên sâu (2026-10-20, 3 lượt: SA/QA → Audit → PO/BA/Design), 11.3 Vòng 6 — CROSS-REVIEW (agent B, 2026-10-20) + phản hồi agent A, 11.4 Vòng 7–9 — review **sau khi implement P4-1** (2026-10-20), 11.5 Kết luận các lượt review, 11.6 Vòng 8–10 — review **sau khi làm 4 spike** (2026-10-20) → `P4-3-SPIKES.md`, 11.7 Vòng 11 — review **bản đồ 13 call site** (chuẩn bị P4-2a, 2026-10-20), 11. Audit

### Community 953 - "windows-arm64"
Cohesion: 0.50
Nodes (4): windows-arm64, name, runs-on, timeout-minutes

### Community 954 - "P4-9 — REVIEW (3 vòng) kết quả Agent Dict: từ điển tiếng Việt (AS-040/AS-041)"
Cohesion: 0.25
Nodes (7): 0. Scope thực tế của agent Dict, 1. Vòng 1 — SA / QA, 2. Vòng 2 — Audit (license) — **phát hiện nghiêm trọng**, 3. Vòng 3 — PO / QA (giá trị & phạm vi), 4. Kết luận & trạng thái, 5. Fassist-104 (major) — CI đỏ: **không được tự khai báo symbol `open`**, P4-9 — REVIEW (3 vòng) kết quả Agent Dict: từ điển tiếng Việt (AS-040/AS-041)

### Community 955 - "Targets JSON — `tools/appcomptest/targets/` (WIN-061)"
Cohesion: 0.25
Nodes (7): 1. File & schema, 2. Cách chạy, 3. Acceptance (WIN-061), 4. Findings, 5. Limitation / follow-up, Locator keys (AND trong 1 locator, OR = thứ tự mảng), Targets JSON — `tools/appcomptest/targets/` (WIN-061)

### Community 956 - "[0.2.126] — 2026-12-26"
Cohesion: 0.40
Nodes (5): [0.2.126] — 2026-12-26, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 957 - "Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được"
Cohesion: 0.67
Nodes (3): Ba nguyên nhân gốc, ba fixes, xác minh máy thật, Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được, Phát hành — v0.2.12 đã publish

### Community 958 - "Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath"
Cohesion: 0.67
Nodes (3): Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath, Ký số — SignPath opt-in, Phát hành — v0.2.5 đã publish (release candidate, chưa ký số)

### Community 959 - "Báo cáo audit 3 nền tảng — TextVN v0.2.29 (HEAD `2fa6103`)"
Cohesion: 0.33
Nodes (5): Báo cáo audit 3 nền tảng — TextVN v0.2.29 (HEAD `2fa6103`), D. ƯU TIÊN XỬ LÝ ĐỀ XUẤT (top 10, ghép 3 platform), E. Ghi chú quy trình, F. Rà lại các bản sửa sau 0.2.31 (2026-10-11) — sửa ở 0.2.32, Tổng quan

### Community 960 - "ime_os_spell"
Cohesion: 0.67
Nodes (3): ime_os_spell, abi_version, ctx

### Community 961 - "[0.2.50] — 2026-10-28"
Cohesion: 0.67
Nodes (3): [0.2.50] — 2026-10-28, Added, Fixed

### Community 968 - "[0.2.54] — 2026-10-30"
Cohesion: 0.67
Nodes (3): [0.2.54] — 2026-10-30, Added, Fixed

### Community 970 - "style_doc.rs"
Cohesion: 0.48
Nodes (6): bam_cong_tac_ghi_decided_va_ton_trong_lua_chon(), doc(), file_cu_enabled_false_chua_decided_van_bat(), mac_dinh_giu_du_lieu_hoc_va_tra_cong_tac_ve_bat(), OLD_FILE, xoa_du_lieu_hoc_giu_cong_tac_va_khoa_khac()

### Community 971 - "CountingAlloc"
Cohesion: 0.36
Nodes (3): CountingAlloc, GLOBAL_ALLOC, note_alloc()

### Community 972 - "e2e-distro-matrix"
Cohesion: 0.40
Nodes (5): name, needs, runs-on, timeout-minutes, e2e-distro-matrix

### Community 973 - "perf-3-abs"
Cohesion: 0.40
Nodes (5): perf-3-abs, name, runs-on, steps, timeout-minutes

### Community 974 - "E246 — chữ gõ sau Enter không còn dính vào tin trước khi trình duyệt chậm / Text typed after Enter no longer joins the previous message"
Cohesion: 0.50
Nodes (3): E246 — chữ gõ sau Enter không còn dính vào tin trước khi trình duyệt chậm / Text typed after Enter no longer joins the previous message, EN, VI

### Community 977 - "MsixArchive"
Cohesion: 0.25
Nodes (4): MsixArchive, pick_arm64_vcvars_arch(), read_msix_file(), strip_win_verbatim()

### Community 979 - "[0.2.64] — 2026-11-04"
Cohesion: 0.50
Nodes (4): [0.2.64] — 2026-11-04, Added, Changed, Fixed

### Community 980 - "[0.2.12] — 2026-10-03"
Cohesion: 0.67
Nodes (3): [0.2.12] — 2026-10-03, Fixed (Windows), Known issue (ghi nhận từ máy chủ repo, 0.2.12 chưa xử lý được)

### Community 981 - "no_secrets"
Cohesion: 0.29
Nodes (5): find_aws_keys(), find_github_tokens(), find_private_key_headers(), no_secrets(), read_text_file_if_non_binary()

### Community 982 - "Added"
Cohesion: 0.29
Nodes (6): [0.1.0] — 2026-09-27, Added, Architecture, Core, Developer Tools, Windows Platform

### Community 983 - "TextVN — Chỉ mục tài liệu & Giao thức Review"
Cohesion: 0.33
Nodes (6): 0. Tài liệu cho người dùng & phát hành, 1. Trạng thái các phần, 2. Thứ tự đọc cho agent mới (bắt buộc), 3. Giao thức Review (bắt buộc cho mọi phần), 4. Quy ước đặt tên (không đổi sau khi đã viết docs), TextVN — Chỉ mục tài liệu & Giao thức Review

### Community 984 - "[0.2.35] — 2026-10-23"
Cohesion: 0.67
Nodes (3): [0.2.35] — 2026-10-23, Added, Fixed

### Community 985 - "[0.2.42] — 2026-10-24"
Cohesion: 0.67
Nodes (3): [0.2.42] — 2026-10-24, Added, Fixed

### Community 986 - "[0.2.5] — 2026-10-02"
Cohesion: 0.67
Nodes (3): [0.2.5] — 2026-10-02, Added, Fixed (portable)

### Community 987 - "[0.2.92] — 2026-11-27"
Cohesion: 0.29
Nodes (7): [0.2.92] — 2026-11-27, Docs, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing, Tài liệu / Docs

### Community 989 - "P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist)"
Cohesion: 0.33
Nodes (5): Chi tiết P4-1 (đã xong), P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist), Recipe P4-2a — refactor buffer trong `core` (đọc trước khi code), Task mở (chi tiết acceptance & phân công Agent), Trạng thái tổng quan

### Community 990 - "Rà soát mã nguồn chuyên sâu — 2026-10-07 (v0.2.27)"
Cohesion: 0.33
Nodes (5): 0. Baseline (trước khi sửa), 1. Kế hoạch (thứ tự theo rủi ro: engine chạy trong process của mọi app → FFI → adapter), 3. Nhật ký tiến độ, 4. Kết quả cuối (P11), Rà soát mã nguồn chuyên sâu — 2026-10-07 (v0.2.27)

### Community 992 - "env"
Cohesion: 0.33
Nodes (6): MODE, MSSTORE_CLI_SHA256, MSSTORE_CLI_VERSION, PKG_NAME, VERSION, env

### Community 993 - "mode"
Cohesion: 0.33
Nodes (6): mode, default, description, options, required, type

### Community 994 - "TextVN IPC v1"
Cohesion: 0.33
Nodes (5): Implementation, Messages, TextVN IPC v1, Trợ lý ngữ pháp (P4-2 · AS-023/D20), Wire framing

### Community 995 - "scan_injection_line"
Cohesion: 0.50
Nodes (5): W, contains_set_hook_call(), contains_word(), injection_ll_boundary_va_non_utf8(), scan_injection_line()

### Community 996 - "cli/build.rs"
Cohesion: 0.47
Nodes (3): emit_build_identity(), find_rc_exe(), main()

### Community 997 - ".validate"
Cohesion: 0.10
Nodes (21): ConflictScan, [0.2.90] — 2026-11-26, Added, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing, Tính năng mới / Added (+13 more)

### Community 999 - "collect_md"
Cohesion: 0.40
Nodes (4): collect_md(), doc_link_targets(), doc_links_bat_ca_dang_target(), docs_links()

### Community 1000 - "[0.2.63] — 2026-11-04"
Cohesion: 0.50
Nodes (4): [0.2.63] — 2026-11-04, Added, Changed, Fixed

### Community 1001 - "BRAND-1 — Biểu tượng TextVN mờ ở bảng Trợ lý và Bảng Emoji / Faint TextVN icon on the assistant and Emoji panels"
Cohesion: 0.50
Nodes (3): BRAND-1 — Biểu tượng TextVN mờ ở bảng Trợ lý và Bảng Emoji / Faint TextVN icon on the assistant and Emoji panels, EN, VI

### Community 1003 - "4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements)"
Cohesion: 0.33
Nodes (6): 4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements), Phát hiện M-01: Không đồng bộ giao diện Menu Bar khi nhận IPC, Phát hiện M-02: Quyền Hardened Runtime (Entitlements) thừa thãi, Phát hiện M-03: Thử nghiệm kiểm thử CI thiếu kiến trúc x86_64, Phát hiện M-04: Thử nghiệm thực tế trên phần cứng macOS vật lý (Real Hardware & TCC Permissions Gap), Phát hiện M-05: Cấu hình `non_preedit` chưa liên kết vào IMK (Gõ chữ bị gạch chân)

### Community 1004 - "[0.2.16] — 2026-10-03"
Cohesion: 0.67
Nodes (3): [0.2.16] — 2026-10-03, Fixed (Windows) — portable "giải nén chạy ngay" hoạt động trên Win11 24H2+, Verified live trên máy thật (máy chủ repo, build 26300 — trường hợp từng fail)

### Community 1005 - "[0.2.26] — 2026-10-05"
Cohesion: 0.67
Nodes (3): [0.2.26] — 2026-10-05, Added (Windows) — hỗ trợ app 32-bit (Zalo/Office x86) — vòng 14, Fixed (Windows) — gỡ cài sạch 100% key layout (vòng 13, bắt thật + dọn live trên máy chủ repo)

### Community 1006 - "[0.2.49] — 2026-10-26"
Cohesion: 0.67
Nodes (3): [0.2.49] — 2026-10-26, Added, Fixed

### Community 1007 - "Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên"
Cohesion: 0.33
Nodes (5): 1. Thứ tự xử lý mỗi phím (engine `core/src/lib.rs`), 2. Thứ tự con tại ranh giới từ (`restore_en::should_restore`), 3. Bảng xung đột có thể xảy ra và cách giải, 4. Nguyên tắc điều chỉnh thiết kế (ghi để không lặp tranh luận), Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên

### Community 1013 - "Common errors khi test spike Windows (WIN-002/003) — đừng lặp lại"
Cohesion: 0.33
Nodes (5): C. UIA & ứng dụng test, Common errors khi test spike Windows (WIN-002/003) — đừng lặp lại, D. Build & DLL, E. TSF API (đã mắc thật — xem chi tiết trong 2 file spec), F. Quy trình

### Community 1015 - "CtrlShiftTap"
Cohesion: 0.47
Nodes (3): CtrlShiftTap, e184_ctrl_shift_tap_after_typing(), e200_lo_su_kien_nha_khong_nuot_tap_sau()

### Community 1017 - "[0.2.75] — 2026-11-08"
Cohesion: 0.50
Nodes (4): [0.2.75] — 2026-11-08, Changed, Fixed, Tests

### Community 1018 - "[0.2.79] — 2026-11-14"
Cohesion: 0.50
Nodes (4): [0.2.79] — 2026-11-14, Added, Changed, Fixed

### Community 1019 - "3. Strategy model — cách chọn cách xuất chữ"
Cohesion: 0.50
Nodes (4): 3.1 Quy tắc phân quyền (đọc từ trên xuống, match là dừng), 3.2 Bảng lỗi đã biết → strategy kỳ vọng (dùng làm test oracle), 3.3 Chi phí (budget mọi adapter phải tuân), 3. Strategy model — cách chọn cách xuất chữ

### Community 1020 - "[0.2.123] — 2026-12-23"
Cohesion: 0.67
Nodes (3): [0.2.123] — 2026-12-23, Fixed, Sửa lỗi

### Community 1021 - "math_guide_examples.rs"
Cohesion: 0.18
Nodes (7): e250_moi_am_tiet_tieng_viet_hien_nhu_cu_o_tung_phim(), e250_tieng_anh_khong_the_la_tieng_viet_hien_nguyen_van(), shown(), telex(), TONE_KEYS, VOWELS, ActionKind

### Community 1022 - "[0.2.55] — 2026-10-30"
Cohesion: 0.67
Nodes (3): [0.2.55] — 2026-10-30, Added, Fixed

### Community 1023 - "[0.2.61] — 2026-11-03"
Cohesion: 0.67
Nodes (3): [0.2.61] — 2026-11-03, Added, Fixed

### Community 1024 - "[0.2.65] — 2026-11-06"
Cohesion: 0.67
Nodes (3): [0.2.65] — 2026-11-06, Added, Fixed

### Community 1025 - "5. Bộ luật tiếng Việt"
Cohesion: 0.67
Nodes (3): 5.1 V1 — objective (đều auto-fix được), 5.2 Từ điển (P4-4) — chỉ bắt đầu sau spike S3 (D18), 5. Bộ luật tiếng Việt

### Community 1027 - "Đối chiếu bộ gõ tham chiếu — tính năng & bug đã biết (2026-09-28)"
Cohesion: 0.67
Nodes (3): 1. Bug đã biết của bộ gõ tham chiếu → cách TextVN tránh, 2. Tính năng tham chiếu → trạng thái, Đối chiếu bộ gõ tham chiếu — tính năng & bug đã biết (2026-09-28)

### Community 1079 - "T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006"
Cohesion: 0.29
Nodes (7): LNX-020 · Addon skeleton + lifecycle (M) — `P3-2 §3`, LNX-021 · keyEvent → PASS (M) — `P3-2 §4`, LNX-022 · Preedit + commit + word boundary (L) — `P3-2 §5`, LNX-023 · SelectionReplace + BackspaceType/surrounding (M) — `P3-2 §5`, LNX-024 · focus/commit-before-hide (M) — `P3-2 §3`, LNX-025 · Framework switch + chống đôi (M) — `P3-2 §7`, T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006

### Community 1080 - "P0-5 — Nền tảng thống nhất + chip ARM (Apple M · Windows on ARM · Linux aarch64)"
Cohesion: 0.07
Nodes (26): 10. Rủi ro, 1. Tóm tắt khuyến nghị, 2. Nghiên cứu bộ gõ — mới & nổi tiếng (2026-11-27), 3.1 Ma trận kiến trúc, 3.2 Nghiệp vụ bị viết lại 3 lần (đo 2026-11-27), 3. Hiện trạng TextVN (0.2.93), 4. "Native từ đầu" — đánh giá theo từng OS, 5.1 Kiến trúc (+18 more)

### Community 1085 - "[0.2.10] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.10] — 2026-10-03, Documented, Fixed, Tests

### Community 1089 - "AGENTS.md — luật bắt buộc cho MỌI agent làm việc trong repo TextVN"
Cohesion: 0.33
Nodes (5): 0. Đọc trước khi làm bất cứ việc gì (trình tự), 1. Luật không được phá (vi phạm = task chưa xong), 2. Chiến lược phát hành — các mốc bắt buộc theo thứ tự, 3. Kiến trúc & ràng buộc kỹ thuật cốt lõi, AGENTS.md — luật bắt buộc cho MỌI agent làm việc trong repo TextVN

### Community 1092 - "[0.2.8] — 2026-10-02"
Cohesion: 0.50
Nodes (4): [0.2.8] — 2026-10-02, Added, Changed, Fixed

### Community 1094 - "[0.2.13] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.13] — 2026-10-03, Added, Documented, Fixed

### Community 1096 - "Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành"
Cohesion: 0.50
Nodes (4): Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành, Gate trước tag 0.2.4, Tiếp tục audit ZCode — engine (2026-10-01), Tiếp tục audit ZCode — runtime chưa có bằng chứng production

### Community 1097 - "on"
Cohesion: 0.33
Nodes (6): on, pull_request, push, workflow_dispatch, branches, paths-ignore

### Community 1098 - "Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent"
Cohesion: 0.50
Nodes (4): Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent, Giải pháp + bằng chứng kiểm thử, Phát hành — v0.2.8 đã publish (release candidate, chưa ký số), Sự cố trong phiên — tra trước khi lặp lại

### Community 1100 - "[0.2.115] — 2026-12-08"
Cohesion: 0.40
Nodes (5): [0.2.115] — 2026-12-08, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 1101 - "[0.2.69] — 2026-11-08"
Cohesion: 0.40
Nodes (5): [0.2.69] — 2026-11-08, Added, Changed, Fixed, Performance

### Community 1125 - "Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục"
Cohesion: 0.67
Nodes (3): Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục, Kiểm chứng E2E trên máy thật (2026-10-02, sau khi publish), Phát hành — v0.2.7 đã publish (release candidate, chưa ký số)

## Knowledge Gaps
- **796 isolated node(s):** `config`, `state`, `charset`, `method`, `vi_enabled` (+791 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 8439 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **111 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `1. Danh sách lỗi (E-IDs)` connect `lc_drive` to `Equatable`, `engine.c`, `NSRange`, `TextVNInputController`, `config.rs`, `EN`, `EmojiBrowserModel`, `engine.cpp`, `IpcServerAssistTests`, `cli/src/main.rs`, `compose.c`, `e2e_ibus.c`, `e2e_fcitx5.c`, `test_delete_surrounding.cpp`, `EmojiPickerPanel`, `trace_diff.rs`, `ImeEngine`, `drive.rs`, `settings_model.c`, `dual_mode_matrix.rs`, `cli/src/assist.rs`, `syllable_spelling.rs`, `vk`, `sf23b_session_only.rs`, `.run`, `assist_action.rs`, `SessionInputRestorer`, `tsf-keystroke-drive.c`, `Option`, `tvg_destroy_swapped`, `emoji_browser_window.c`, `collect_report`, `Option`, `.hide`, `wnd_proc`, `.validate`, `Project Common Errors — Sổ lỗi chung toàn dự án`?**
  _High betweenness centrality (0.135) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Engine` (e.g. with `Word` and `EmojiMru`) actually correct?**
  _`Engine` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `config`, `state`, `charset` to the rest of the system?**
  _796 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `gtk_compat.h` be split into smaller, more focused modules?**
  _Cohesion score 0.14174972314507198 - nodes in this community are weakly interconnected._
- **Why does `String` connect `String` to `Equatable`, `NSRange`, `TextVNInputController`, `EN`, `EmojiBrowserModel`, `SessionCutoverTests`, `Diagnostics`, `AppDelegate`, `IpcServerAssistTests`, `.strategy`, `IpcClient`, `MacSpellProvider`, `EmojiPickerPanel`, `ConfigWatcher`, `ImeEngine`, `Foundation`, `AXSnapshot`, `Op`, `TextVNServicesProvider`, `EmojiPickerCore`, `EventTapController`, `AppSpellProvider`, `DocumentEditItem`, `.run`, `.inject`, `SessionInputRestorer`, `SessionDriver`, `EmojiPickerModel`, `EmojiPickerSnapshot`, `.hide`, `ViState`, `.validate`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Are the 14 inferred relationships involving `TsfShared` (e.g. with `CaretWatch` and `Drive`) actually correct?**
  _`TsfShared` has 14 INFERRED edges - model-reasoned connections that need verification._
- **Should `board/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07936507936507936 - nodes in this community are weakly interconnected._