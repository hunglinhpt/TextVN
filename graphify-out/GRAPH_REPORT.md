# Graph Report - TextVN  (2026-12-11)

## Corpus Check
- 934 files · ~1,808,606 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 595 file(s) not represented in the graph (top: .jsonl 254, .keys 250, (none) 17)
- WARNING: 595 of 1588 files seen (37%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 19003 nodes · 37958 edges · 918 communities (828 shown, 90 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 2436 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e781ee0a`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SessionCutoverTests
- board/src/lib.rs
- cli/src/replay.rs
- config/src/lib.rs
- TsfShared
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
- 1. Danh sách lỗi (E-IDs)
- P2-1 — IMK ADAPTER (macOS) — Solution chi tiết
- syllables.rs
- selection_check.rs
- quality_trend.rs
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
- properties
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
- ipc_client.rs
- doctor.rs
- AssistSettings
- P3-5 — TRAY, CONFIG, IPC, PACKAGING & RELEASE (Linux) — Solution chi tiết
- cuas.rs
- T1 — IBus core (tuần 3–6) — dep: LNX-002/003/004
- settings_dialog.rs
- assist/src/lib.rs
- appdb/src/lib.rs
- M4 — Tray / Settings / Packaging (tuần 11–14) — dep: WIN-016 (IPC contract đã chốt từ P0)
- A0 — Spike & môi trường (tuần 1–2)
- A3 — Menu bar / Settings / Packaging (tuần 11–14)
- emoji_inline.rs
- Id
- textvn-ffi
- type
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
- ScrollWheelModifier
- EN
- 2. Cách lấy oracle
- png.rs
- textvn-common.sh
- art_icons.rs
- config.v1.schema.json
- Nhật ký kỹ thuật các bản 0.2.97 – 0.2.106
- crate
- M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006
- M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005
- A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006
- Ctx
- config.rs
- lc_drive
- P3-REVIEW-LOG — Phần 3 (Linux)
- Spike SPK-RSI — KSR-oracle thật của dự đoán so với số Dream RSI 22% (hấp thụ vào `tools/bench`)
- imk.rs
- document_abi.rs
- env.md — Môi trường build Windows (WIN-001)
- A2b — EventTap opt-in (tuần 8–11, song song) — dep: MAC-009
- properties
- ByteCursor<'a>
- ImeEngine
- when
- P1 — REVIEW LOG (Phần 1: Windows)
- atomic
- entry
- id
- article_an.rs
- windows-tsf/src/ui_strings_generated.rs
- AffixRules
- settings.rs
- P1-6 — TASKS Windows (WBS) — Nhận việc từng task
- P2-6 — TASKS macOS (WBS) — Nhận việc từng task
- office_productivity.rs
- merge_style_drain
- style_profile.rs
- Message
- session_abi.rs
- ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015)
- tsf-min
- loop4_no_clone_zero_alloc.rs
- Attribution dữ liệu Tatoeba (CC BY 2.0 FR)
- vni.rs
- _
- method/mod.rs
- Antivirus false positive (RW3) — Kaspersky flag build production
- IpcServerAssistTests
- win_tools.rs
- P4-10-OS-PROVIDER-SPEC.md
- store_win.rs
- ime_session_event
- tray/src/assist.rs
- guids.rs
- uia_spike.ps1
- cli/src/assist.rs
- ime_instance_free
- session_lock.rs
- autostart.rs
- common_words.rs
- Changelog
- tray/src/main.rs
- menu.rs
- NSRange
- dict.rs
- ipc_client.c
- P4-4 — Tận dụng năng lực check ngôn ngữ **có sẵn của OS/app** (OS-first) — nghiên cứu & thiết kế
- os_macos.rs
- .run
- mmap.rs
- developer-guide.md
- package_bootstrap.rs
- win32-uia.lib.ps1
- wl-textprobe.rs
- engine.cpp
- _
- en_spelling.rs
- DocumentReport
- verify_targets.ps1
- verify.rs
- Performance Audit — TextVN Windows Platform
- gen_ui.rs
- dpkg
- P4-12 — Recall trên **văn bản thật** (bộ nhớ có nhãn) + FPR
- spelling.rs
- settings_window.c
- tray.rs
- build-release.ps1
- AppDelegate
- IpcServer
- P4-1 — Đánh giá Harper (Automattic/harper) + chọn engine ngữ pháp cho TextVN
- SvcManager
- P3-3 — X11 FALLBACK (Linux, opt-in) — Solution chi tiết
- verify-evidence.md
- session/src/assist.rs
- Path
- hygiene.rs
- tone.rs
- core/tests/invariants.rs
- P3-2 — FCITX5 ADDON (Linux) — Solution chi tiết
- .strategy
- windows-tsf/src/assist.rs
- e5_emoji_ghost.rs
- imk_abi.rs
- cli/src/main.rs
- Value
- Đóng góp cho TextVN
- do_unregister
- dict/src/lib.rs
- compose.c
- macro_text.rs
- assist/src/document.rs
- enabled
- P0-5 — Nền tảng thống nhất + chip ARM (Apple M · Windows on ARM · Linux aarch64)
- phrases.rs
- field-detect/src/lib.rs
- e2e_ibus.c
- Vec
- ipc_server.rs
- e2e-assist-p6.ps1
- e2e_fcitx5.c
- _
- key_event.rs
- chords.rs
- client.rs
- ImRequest
- uninstall_linux.sh
- src/emoji.rs
- P4-0 — MASTER PLAN: Trợ lý ngữ pháp tiếng Việt (Assist) cho TextVN
- English
- IpcMessage
- .new
- ThreadState
- duplicate_word.rs
- HelpWindowTests
- foreground.rs
- gtk_compat.h
- Engine
- gen_predict_confidence.rs
- string
- ViState
- P4-8 — Baseline chất lượng engine `assist` (đo được) + công cụ `assist score`
- Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor
- properties
- IpcServer
- keymap_mac.rs
- linux_tools.rs
- windows-tsf/src/ghost.rs
- en_office.rs
- Báo cáo dựng & kiểm thử — TextVN
- string
- regression_index.rs
- EmojiPickerModel
- ime_conflict_1000.rs
- options_from_config
- emoji_inline_pnb.rs
- smoke-imk.sh
- templates.rs
- Kế hoạch ký số (code signing) — TextVN
- vn_confusions.rs
- hotkey.rs
- test-typing.ps1
- env-mac — Môi trường build macOS (MAC-001)
- MathContextFsm
- Bảng điều khiển TextVN — đặc tả UI thống nhất (Windows + Linux + macOS)
- RejectionTable
- CodingKeys
- PackageDescription
- text_prediction.rs
- 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)
- verify_full
- e2e-desktop.sh
- mem-check.sh
- soak.sh
- derive
- e2e-assist-apps.ps1
- default
- release.yml
- P2-REVIEW-LOG — Phần 2 (macOS)
- build-rust.sh
- toggle.rs
- uninstall-check.sh
- ci-aur.yml
- check_file.rs
- trace_diff.rs
- uninstall_macos.sh
- Dictionary
- on_timer
- WinSpell
- macro.rs
- compose_abi.rs
- ConfigWatcher
- r2_173_prediction_chain.rs
- FallbackSpellChain
- fs
- check_version_sync.rs
- gen_emoji.rs
- Canvas
- P4-6 — Handoff AS-021 (FFI) + AS-022 (trigger): bản đồ & recipe để thi công
- properties
- Strategy
- KeyKind
- EmojiPicker
- .new
- tsf-min/src/lib.rs
- .new
- Nộp TextVN lên Microsoft Store (bản cài .exe — silent install)
- verify-store-package.sh
- Ref
- windows-tsf/src/replay.rs
- e50_unikey_restore.rs
- read_msix_bytes
- deny-daily.yml
- Foundation
- plan_key_with
- 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT)
- emoji_catalog.rs
- ConfigWriteChangesTests
- drive.rs
- settings_model.c
- src/style_merge.rs
- run_tray_app
- dual_mode_matrix.rs
- Problem
- config/src/sandbox.rs
- loop5d_alloc.rs
- read_selection
- P0-6 — Solution spec: `textvn-session` (một nghiệp vụ cho 3 OS) + build ARM
- viqr.rs
- username_identity_1000.rs
- AppSpellProvider
- P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới
- ime_instance_new
- Hướng dẫn sử dụng TextVN
- OwnerRule
- tests/xkb.rs
- fix.rs
- 3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft
- strategy/src/lib.rs
- EngineOptions
- trace.rs
- default
- rsi
- TraceTests
- SessionCommand
- readme_numbers.rs
- TextVN — bộ gõ tiếng Việt cho Windows, macOS và Linux
- sandbox_mirror.rs
- Ký số TextVN — Sigstore, GPG/PGP, OpenSSL và đường lên Microsoft Store
- tv_snapshot
- linux-fcitx5/src/engine.h
- assist_policy_abi.rs
- fs
- Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI
- BdictDict
- prepare-ppa.sh
- AXSnapshot
- session/src/ghost.rs
- ime_context
- .new
- Json
- 3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow)
- src/xkb.rs
- e57_word_sync_fca.rs
- inflate_raw_bounded
- English
- [0.2.84] — 2026-11-22
- en_office_phrases_10k.rs
- env
- app_bridge.rs
- P4-11 — ĐO TÀI NGUYÊN ASSIST (F61) — TIP THẬT
- windowsandmessaging
- e6_emoticon_pnb.rs
- emoji_inline_click_qa106.rs
- Phân phối Linux — kênh, store và auto-update
- textvn-portable.sh
- Word
- os_windows.rs
- P3-8 — Đối chiếu lỗi của bộ gõ khác với TextVN Linux (2026-11-26/27)
- parse_ctrl_shift_marker
- P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19)
- P4-3 — SPIKES chặn (S1–S4): kết luận trước khi làm P4-3/P4-4
- style_learning_100.rs
- EmojiBrowserModel
- check_mac_targets.rs
- loop3_fuzz_audit.rs
- P6-EN-MODE-AUDIT — Trợ lý & dự đoán tiếng Anh: audit + đề xuất (vòng 42)
- InlineEmoji
- name
- ime_key
- English
- Rà soát backlog theo tài liệu kế hoạch — 2026-11-08
- eval.rs
- os_linux.rs
- PLAN — Bộ gõ tiếng Việt mã nguồn mở thế hệ mới (Win · macOS · Linux)
- sim_run_oracle
- DreamRsiStat
- display
- classifier.rs
- test_assist_result.c
- HWND
- language.rs
- MathOutputMode
- bdict.rs
- session/tests/invariants.rs
- .new
- publish-aur.sh
- pred_1_confidence.rs
- e57_math_sync.rs
- dictionary_budget.rs
- emoji_open_full_pnb.rs
- .get
- CloseHandle
- per_app
- hygiene_session.rs
- abnormal.rs
- ime_assist_issue
- trigger_keys
- core/src/lib.rs
- DialogContext
- properties
- ui_literals.rs
- `docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)
- P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05)
- ime_context
- textvn_session
- Vec
- rules_win.rs
- learning_curve.rs
- gen_vocab.rs
- check_ci_paths.rs
- caps.rs
- WinEvent
- EventTapController
- 3. Checklist REVIEW CHUYÊN GIA (người viết tự chạy trước; người review chạy ĐỘC LẬP)
- measure_assist_rss.ps1
- C. LINUX + SHARED
- ComposePolicy
- rules_linux.rs
- test-linux-distro-matrix.sh
- StylePending
- tsf-min/src/register.rs
- default
- macos-app/Sources/CTextVNFFI/include/textvn_ffi.h
- tis-select.swift
- assist_1_confusions.rs
- with
- English
- x86probe
- PendingFix
- test-linux-el8-package.sh
- os_spell.rs
- r2_171_caps_after_enter_reset.rs
- preset_matrix.rs
- conflict_notice.rs
- FieldDetect
- P0-3 — Config schema · Preset (appdb) · Strategy model · IPC
- MathEngine
- p11_math_toggle.rs
- plan_fix_pnb.rs
- dream_rsi_100.rs
- SessionInputRestorer
- Hướng dẫn Emoji & ký hiệu TextVN / TextVN Emoji & symbol guide
- eval_leak.rs
- SessionCommand
- display
- Chi tiết từng mục
- tone_inject_one
- tests/pipeline.rs
- Option
- linux-distro-matrix
- ime_result
- overlay.rs
- 5. Thẻ task
- SharedSpellProvider
- discover.rs
- field_detect_abi.rs
- non_text_focus_gate.rs
- tests/reset.rs
- idle_ms
- items
- predict_impl
- max_sentence_chars
- windows-hook/src/lib.rs
- e100_toggle_pnb.rs
- HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI)
- Vec
- P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15
- diacritic_typo.rs
- Dictionary
- suggest_vn.rs
- number_vn.rs
- EditBatch
- ime_result
- .fixSelection
- doc_style_vi.rs
- mode
- CachedFormulaStore
- selection_convert.rs
- emoji_picker.c
- src/toggle_corpus.rs
- name
- ime_session_out_v1
- do_register
- [0.2.93] — 2026-11-27
- build-linux-el8.sh
- e8_emoji_picker.rs
- cli
- jobs
- P0 — REVIEW LOG (Phần 0: Nền tảng chung)
- e7_emoji_context.rs
- WndProc
- collect_report
- compare
- P0-11 — Kế hoạch chi tiết: bảng gợi ý emoji khi gõ `:`, Bảng Emoji đầy đủ từ khay, gộp "Gõ tắt & Từ điển"
- cmd_watch
- test-linux-smoke.sh
- rca_v57_adversarial.rs
- A. WINDOWS
- FieldContext
- Khắc phục sự cố TextVN (Troubleshooting)
- English
- diag_summary.rs
- vowel_table.rs
- assist_overlay.rs
- build-linux-compat.sh
- textvn-settings-launcher.sh
- tests/assist.rs
- sim.rs
- sf23b_session_only.rs
- tray/src/ui_strings_generated.rs
- linux-arm64
- SuggestBudget
- Option
- u9b_d_os_strings.rs
- textvn_ffi
- emoji_shortcode_qa108.rs
- env
- build_sentence
- bench/src/main.rs
- assist_action.rs
- mkdir_p
- TextVNDisplayAttributeInfo_Impl
- corpus.rs
- mac_trace.rs
- e9_emoji_ghost_abi.rs
- tests/ghost.rs
- show_words_tabs_dialog
- inline_autofix.rs
- test-linux-package.sh
- Commands
- jobs
- [0.2.0] — 2026-09-30
- smoke-legacy-lts
- msix_identity_name
- publish
- spikes/README.md
- rules_mac.rs
- toggle_and_batch.rs
- rsi5_rejection_penalty.rs
- include
- EN
- e10_emoji_session_abi.rs
- loop5e_abi_alloc.rs
- ime_imk_input
- diag.rs
- save
- DictError
- with
- doc_snapshot.rs
- BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG
- EnchantVtable
- EN
- RSI-1 — Bench KSR-oracle / Bench KSR-oracle
- DocModel
- .inject
- English
- [0.2.97] — 2026-11-29
- TextVN — Hướng dẫn Math & Khoa học (Math & Science Guide)
- Op
- .new
- RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate
- apply
- Vec
- ime_imk_input
- P3-6 — TEST PLAN (Linux) — Solution chi tiết
- BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)
- EN
- WIN-008 — Báo cáo kiểm tra tên và không gian tên "TextVN"
- appdb.v1.schema.json
- macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h
- ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`)
- 00-INDEX.md
- SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5)
- [0.2.64] — 2026-11-04
- .from_result
- P0-10 — Plan + solution thực thi cho 5 đề xuất đã CHỐT (HY-PLAN-2026-12-01 → A)
- PickerLayout
- EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB)
- [0.2.116] — 2026-12-08
- 3.1. Lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift trên cả 3 hệ điều hành
- AGENTS.md — luật bắt buộc cho MỌI agent làm việc trong repo TextVN
- ime_compose_plan
- ImkStrategy
- COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`
- ◻ Đề xuất tính năng (ưu tiên theo giá trị user)
- ffi/include/textvn_ffi.h
- QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates
- [0.2.94] — 2026-11-27
- DoctorReport
- preflight.rs
- style_learning_v59.rs
- ime_compose_plan
- SessionDriver
- emoji_browser_window.c
- ime_assist_plan
- office_mixed_work_v53.rs
- ARM-L3 — Phát hành gói `TextVN-<v>-linux-aarch64.tar.gz` trong `release.yml`
- ARM-L5 — Gói `.deb arm64` và `PKGBUILD`/`.SRCINFO` `aarch64`
- ARM-W3 — Đăng ký TSF trên Windows ARM64 (IsWow64Process2, forwarder & ACL 4 DLL)
- COMPAT-2 — Mở rộng ma trận distro E2E (claude-opus-c4c5a567)
- English
- [0.2.98] — 2026-11-30
- e163_config_init_pnb.rs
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
- export_diagnostics_zip
- [0.2.100] — 2026-11-30
- ime_suggest
- engine_boundary_fca.rs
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
- loop3_ghost_cache.rs
- [0.2.103] — 2026-12-02
- style_doc.rs
- QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60
- test-macos-universal-gate.sh
- Dict
- rsi3b_decay.rs
- Option
- ARM-M2 — E2E IMK trên runner macOS arm64 — ĐẠT MỘT PHẦN, giới hạn runner (claude-opus-c4c5a567)
- COMPAT-3 — Mở rộng ma trận e2e desktop: GNOME X11 + KDE Plasma Wayland
- FIX-V53 — test ngân sách thời gian v53 chống nhiễu runner (R2-177)
- SF-9 (Phần 1 + Phần 2 / Part 1 + Part 2) — Một nguồn chữ UI & mô hình cài đặt dùng chung 3 nền tảng
- pred_2_phrase_chain.rs
- emoji_accept.rs
- ime_session_out
- [0.2.104] — 2026-12-02
- ime_imk_input
- [0.2.105] — 2026-12-04
- ARM-W7.md
- mask.rs
- lines
- [0.2.111] — 2026-12-06
- SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate
- r2_168_unikey_oracle_linux.rs
- textvn_core
- mac_corpus_cases.rs
- abi_invariants.rs
- field-detect/tests/parity_c_swift.rs
- BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)
- E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI
- P1-3 — STRATEGY ENGINE & APP PRESET trên Windows (WS4)
- regression-index.md
- simple_telex.rs
- [0.2.99] — 2026-11-30
- Spike WIN-004 — UIA latency & IsPassword (`spikes/uia-probe`)
- [0.2.91] — 2026-11-26
- P2-3 — AX FIELD DETECT & APP PRESET (macOS) — Solution chi tiết
- setup_button_per_os.rs
- Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất
- SETUP-OS — nút "Cài & bật" trong **Hướng dẫn** đổi theo hệ điều hành
- [0.2.96] — 2026-11-28
- Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon)
- SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi)
- SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`)
- ime_compose_plan
- 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU
- Văn phong tài liệu cho người dùng
- T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006
- SEL-3a — Windows TSF + CUAS kiểm tra toàn bộ vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`)
- BIZ-4 — Bảng xu hướng KPI chỉ hiện bản khác biệt vượt trội / KPI trend shows only releases with an outstanding difference
- T0 — Spike & môi trường (tuần 1–2)
- ime_result
- T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005
- P7 — User Style Profile: DFMEA + DRBFM (vòng 54)
- 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)
- Spike WIN-005 — WH_KEYBOARD_LL + SendInput + UIA trên GHA (`spikes/hook-probe`)
- resolve_baseline_path
- ime_session_event
- String
- PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms)
- macos-signing-keychain.sh
- G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast
- e168_ui_hints_match_rules.rs
- ime_assist_issue
- 2. Phương pháp
- .run
- ime_context
- ime_session_event
- wayland-im-e2e.sh
- Option
- [0.2.112] — 2026-12-07
- ime_key
- T5 — Tray / Settings / Packaging (tuần 11–14)
- T6 — Test & hardening (tuần 15–18)
- TextVNEnumDisplayAttributeInfo_Impl
- AUTOBASE.md
- ime_key
- E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches
- textvn_config
- LOOP-5 — 0 cấp phát heap khi gõ tiếng Việt (đường nóng `KeyDown`) / Zero heap allocations while typing Vietnamese
- LOOP-5b — 0 cấp phát cho Backspace trong từ và ranh giới khôi phục tiếng Anh / Zero allocations for in-word Backspace and English-restore boundaries
- ime_assist_plan
- LOOP-5f — 0 cấp phát trên đường IMK (macOS) / Zero allocations on the IMK (macOS) path
- [0.2.101] — 2026-11-30
- emoji_search_vi_e156.rs
- [0.2.3] — 2026-10-01
- ime_assist_issue
- say
- ARM-M3 — ký Developer ID + notarize trong release.yml, kiểm trên CI (claude-opus-7e41b2d9) · Developer ID signing + notarization wired into release.yml, proven on CI
- LOOP-1 phần 1 — hàng đợi đường chậm của session (P0-8 §7) · Part 1 — the session's slow-path queue
- RSI-6 phần 1 — "giấc mơ" hợp nhất hồ sơ trong phiên (P0-8 §6 M5) · Part 1 — in-session dream consolidation
- WL-1 — backend Wayland input-method-v2 cho wlroots (P0-5 §7.3) · Wayland input-method-v2 backend for wlroots
- T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007
- ime_assist_plan
- e50_audit_edge.rs
- main
- QA-PNB lô sau — E29 phần ÂM (khoảng trắng kép / sau dấu câu qua FFI)
- [0.2.109] — 2026-12-05
- 3.4.5. Điều tra chuyên sâu lần nộp v0.2.21: Vì sao Store vẫn tiếp tục từ chối ở 3 bài kiểm tra dù đã sửa Publisher và nâng phiên bản?
- doc_images.rs
- Spike WIN-003 — Đăng ký TIP per-user, elevation scope, `InstallLayoutOrTip`
- linux-arm64-distro-matrix
- steps
- P3-4 — AT-SPI FIELD DETECT & APP PRESET (Linux) — Solution chi tiết
- ime_session_cmd
- Option
- ci-linux.yml
- chord_timeout_ms
- leader_key
- E137 — apt-get trong CI có thử lại / CI apt-get retries
- selection.rs
- LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event
- check_sentence
- EMOJI-5c.md
- MockOsDict
- PRED-2.md
- ime_imk_op
- P4-9 — REVIEW (3 vòng) kết quả Agent Dict: từ điển tiếng Việt (AS-040/AS-041)
- ime_imk_plan
- ime_session_cmd
- ime_session_out
- ime_suggest
- [0.2.113] — 2026-12-07
- [0.2.102] — 2026-12-01
- Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit
- [0.2.89] — 2026-11-25
- BR-KEEP — Khai báo giữ nhánh trên board / Declaring kept branches on the board
- E137-TO — apt trong CI có timeout kết nối / CI apt connection timeouts
- emoji_6f_open_full.rs
- idle_poll.rs
- PRED-1.md
- textvn_core
- Spike SPK-ARM64X — một TIP cho tiến trình x64 giả lập và ARM64 native (`spikes/arm64x-forwarder`)
- TSF typing overhaul — sửa lỗi "không gõ được tiếng Việt" + giảm heuristic AV
- [0.2.92] — 2026-11-27
- e2e-distro-matrix
- [0.2.81] — 2026-11-18
- MacSpellProvider
- icons.rs
- SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`)
- emoji5d_session_ghost_abi.rs
- .CreateInstance
- .flagsChanged
- 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)
- [0.2.8] — 2026-10-02
- Added
- ime_imk_op
- [0.2.73] — 2026-11-08
- ime_imk_plan
- ime_session_out
- ime_suggest
- [0.2.107] — 2026-12-05
- perf-3-abs
- ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0)
- TextVNAppTests
- ipc/tests/parity_c_swift.rs
- [0.2.33] — 2026-10-18
- 12. Cập nhật 2026-11-08 — đo `spelling` bằng từ điển (P4-12a) và cảnh báo quá khớp
- HKEY
- search_emojis
- EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay
- ENT-POLICY-1 — chính sách quản trị doanh nghiệp / Enterprise admin policy
- 4. Diễn giải
- [0.2.69] — 2026-11-08
- EMOJI-5b — ghi chú thay đổi (docs roadmap đang bị giữ chỗ, ghi ở đây theo G21)
- .invalidate_ghost_cache
- e62_math_all_editors.rs
- BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard)
- E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines
- EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI
- [0.2.72] — 2026-11-08
- [0.2.110] — 2026-12-05
- EMOJI-6b/c/d — adapter vẽ bảng emoji inline (SCMD 17/18) cho 3 OS
- sel5b_rsi.rs
- 2. Kết quả kiểm thử
- QA-108 + DOC-HUMAN-1 — bảng `:` hiện xa chỗ gõ (E154), shortcode emoji, tài liệu người dùng
- SIM-1 — Một bộ mô phỏng văn bản dùng chung (claude-opus-c4c5a567, nhận lại sau hết lease R10)
- Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening
- 13. P4-13 (2026-11-08) — `spelling` theo âm tiết đã vào sản phẩm
- 2.2 Vòng 3 (2026-10-21) — mở rộng luật ngữ pháp + `--strict` / `--per-kind`
- Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành
- Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent
- 1. Cài đặt hàng loạt
- [0.2.85] — 2026-11-22
- 3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions)
- [0.2.115] — 2026-12-08
- UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A)
- tvg_dropdown_trampoline
- Spike WIN-002 — TSF-in-Rust (`spikes/tsf-min`)
- english_words
- [0.2.28] — 2026-10-10
- [0.2.32] — 2026-10-12
- [0.2.10] — 2026-10-03
- [0.2.63] — 2026-11-04
- P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist)
- [0.2.13] — 2026-10-03
- [0.2.71] — 2026-11-08
- [0.2.79] — 2026-11-14
- Targets JSON — `tools/appcomptest/targets/` (WIN-061)
- [0.2.12] — 2026-10-03
- Vec
- [0.2.108] — 2026-12-05
- U-REWORD — chữ giao diện đổi lời khi gom về `data/ui/strings.toml` (PR #320)
- 3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM"
- 4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging)
- EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20)
- [0.2.116] — 2026-12-08
- Diagnostics
- [0.2.74] — 2026-11-08
- [0.2.14] — 2026-10-03
- [0.2.15] — 2026-10-03
- [0.2.20] — 2026-10-04
- [0.2.16] — 2026-10-03
- [0.2.9] — 2026-10-02
- [0.2.55] — 2026-10-30
- [0.2.75] — 2026-11-08
- Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên
- [0.2.47] — 2026-10-26
- [0.2.50] — 2026-10-28
- [0.2.78] — 2026-11-14
- QA-109 — bảng nổi đúng DPI hai màn hình (E158) · ảnh tài liệu (E159) · chú thích emoji (E160) · bỏ đại từ "nó" (E161)
- ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2)
- [0.2.49] — 2026-10-26
- [0.2.70] — 2026-11-08
- [0.2.4] — 2026-10-01
- [0.2.54] — 2026-10-30
- [0.2.5] — 2026-10-02
- [0.2.83] — 2026-11-21
- E168 — Chữ hướng dẫn Từ điển EN / Gõ tắt khớp luật thật / UI hints match the real rules
- DreamRsi
- P3-7 — TASKS LINUX (WBS) — Nhận việc từng task
- Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được
- Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục
- Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath
- Bản 0.2.16 — portable tự chữa trên Win11 24H2+ (B7) + hết ghost khi gỡ (0.2.15)
- [0.2.67] — 2026-11-07
- Bản 0.2.31 — hoàn tất roadmap audit 3 nền tảng (A10, B7/B8/B9/B11/B12/B13, C1/C3/C7/C8/C9) + gate clippy-linux
- [0.2.42] — 2026-10-24
- Bản 0.2.32 — rà soát toàn hệ thống sau 0.2.31 (R2-101…R2-115) + CI từng nền tảng
- Bản 0.2.4 — đăng ký không cần admin + clean composition + Ctrl+Shift single-path
- Bản 0.2.6 — chốt đăng ký TSF VI+EN, hết ghost registration
- ERR-ISSUES — Mỗi lỗi mới có một GitHub Issue / Every new bug gets a GitHub Issue
- Bản 0.2.9 — từ điển EN cá nhân + quy tắc ưu tiên + preflight 17 gate
- SETTINGS_MODEL
- [0.2.114] — 2026-12-07
- U-8.md
- Security Policy
- [0.2.29] — 2026-10-10
- SETTINGS_MODEL
- [0.2.68] — 2026-11-07
- E170.md

## God Nodes (most connected - your core abstractions)
1. `Engine` - 227 edges
2. `Báo cáo dựng & kiểm thử — TextVN` - 122 edges
3. `Changelog` - 121 edges
4. `TextVNInputController` - 118 edges
5. `TsfShared` - 116 edges
6. `SessionCommand` - 111 edges
7. `EngineHost` - 98 edges
8. `Issue` - 81 edges
9. `Commands` - 77 edges
10. `AppDelegate` - 74 edges

## Surprising Connections (you probably didn't know these)
- `Round 8.2 — Audit vòng 2 (final gate, verdict PASS)` --references--> `AppInfo`  [INFERRED]
  docs/30-macos/P2-REVIEW-LOG.md → adapters/macos-app/Sources/TextVNAppLib/AppInfo.swift
- `Luồng R — Dream RSI 2.0 · vòng lặp · vòng nghiệp vụ (`P0-8-DREAM-RSI-LOOPS.md`)` --references--> `Action`  [INFERRED]
  docs/10-shared/P0-7-TASKS-ARM-SF.md → adapters/macos-imk/Sources/CoreBridge/CoreBridge.swift
- `B. Trên macOS: Cấu hình `non_preedit` bị bỏ quên trong IMK` --references--> `TextVNInputController`  [INFERRED]
  AUDIT_REPORT_PRODUCTION_READY.md → adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift
- `Added (macOS — Farch-4)` --references--> `TextVNInputController`  [INFERRED]
  CHANGELOG.md → adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift
- `Subsystem Audit Round 1 — Đúng & Đủ (IMK, Tap, Corpus & C-ABI)` --references--> `TextVNInputController`  [INFERRED]
  docs/30-macos/P2-REVIEW-LOG.md → adapters/macos-imk/Sources/IMKLib/TextVNInputController.swift

## Import Cycles
- 1-file cycle: `xtask/src/hygiene.rs -> xtask/src/hygiene.rs`
- 1-file cycle: `dict/src/mmap.rs -> dict/src/mmap.rs`
- 1-file cycle: `dict/src/os_linux.rs -> dict/src/os_linux.rs`
- 2-file cycle: `core/src/transform/vowel_table.rs -> core/src/transform/vowel_table_generated.rs -> core/src/transform/vowel_table.rs`
- 2-file cycle: `dict/src/lib.rs -> dict/src/os_linux.rs -> dict/src/lib.rs`
- 2-file cycle: `dict/src/lib.rs -> dict/src/os_windows.rs -> dict/src/lib.rs`
- 2-file cycle: `assist/src/fix.rs -> assist/src/lib.rs -> assist/src/fix.rs`
- 3-file cycle: `dict/src/discover.rs -> dict/src/os_linux.rs -> dict/src/lib.rs -> dict/src/discover.rs`

## Communities (918 total, 90 thin omitted)

### Community 0 - "SessionCutoverTests"
Cohesion: 0.06
Nodes (19): KeyTranslator, SessionCutoverTests, ShadowDoc, .text, EMOJI-6a — Bảng gợi ý emoji inline khi gõ `:` (P0-11 §1), EN, VI, EN (+11 more)

### Community 1 - "board/src/lib.rs"
Cohesion: 0.07
Nodes (23): BLOCK_SECS, BOARD_PATH, BRANCH_KEEP_MAX_SECS, e152_note_chu_vi_tri_la_noi_dung_va_note_rong_bi_tu_choi(), encode(), ev(), event_line(), G25_EPOCH (+15 more)

### Community 2 - "cli/src/replay.rs"
Cohesion: 0.06
Nodes (49): action_name(), adapter_profile(), AdapterProfile, build_json(), canonical_case_rel(), caps_bits(), Case, case_without_any_expectation_is_rejected() (+41 more)

### Community 3 - "config/src/lib.rs"
Cohesion: 0.04
Nodes (47): assist_defaults_match_p4_0_section_7(), assist_full_block_parses(), ASSIST_IDLE_MS_DEFAULT, ASSIST_TRIGGER_KEYS, AssistDisplay, AssistLanguage, AssistSettings, Config (+39 more)

### Community 4 - "TsfShared"
Cohesion: 0.04
Nodes (90): can_apply_fix(), FixPlan, FixPrecondition, ActiveAssist, apply_assist_suggestion(), apply_assist_undo(), apply_display_attribute(), apply_plan_inner() (+82 more)

### Community 5 - "abnormal_1000.rs"
Cohesion: 0.06
Nodes (26): a1000_builder_deterministic_va_id_stable(), a1000_tat_ca_case_qua_4_rao_chan(), assert_utf8(), budget_for(), build_cases(), Case, clip(), DECOMP (+18 more)

### Community 6 - "windows-hook/src/main.rs"
Cohesion: 0.08
Nodes (30): CAPS_HELD, caps_lock_bit(), CAPS_TOGGLED, CTRL_DOWN, empty_ime_result(), FocusProbe, get_active_modifiers(), get_process_name_for_window() (+22 more)

### Community 7 - "toml.rs"
Cohesion: 0.14
Nodes (11): comment_trong_chuoi_khong_bi_cat(), Doc, hex_int_cho_bang_keycode(), parse(), parse_bang_doc_day_du(), parse_value(), SAMPLE, split_kv() (+3 more)

### Community 8 - "xtask/src/main.rs"
Cohesion: 0.11
Nodes (31): banner(), emit(), format_rust(), gen_tables(), index_of(), key_char(), KEYMAP_MAC_OUT_RUST, KEYMAP_MAC_OUT_SWIFT (+23 more)

### Community 9 - "ffi/src/lib.rs"
Cohesion: 0.02
Nodes (129): check_text_kind(), assist_check_finds_vietnamese_issue(), assist_check_v1_fail_open_on_empty_null_and_bad_utf16(), assist_check_v1_matches_utf8_path(), assist_check_v1_utf16_offset_is_char_not_utf16(), assist_sentence_tail_v1_caps_in_chars_and_keeps_astral(), builtin_dict(), builtin_dictionary_flags_tone_errors_without_os_provider() (+121 more)

### Community 10 - "Equatable"
Cohesion: 0.05
Nodes (47): AssistDisplay, AssistSettings, .isOn, ConfigWriteError, rejected, EmojiEntry, LoadError, corrupt (+39 more)

### Community 11 - "vowel_table_generated.rs"
Cohesion: 0.08
Nodes (25): BREVE, CIRCUMFLEX, HORN, is_marker(), REMOVE_MARKS_KEY, STROKE_DOUBLE, STROKE_KEY, TONE_KEYS (+17 more)

### Community 12 - "IdleQueue<J>"
Cohesion: 0.08
Nodes (15): Entry, Generation, IDLE_QUEUE_CAP, IdleJob, IdleQueue, IdleQueue<J>, IdleStats, Lifetime (+7 more)

### Community 13 - "cli/src/register.rs"
Cohesion: 0.05
Nodes (31): CAT_DISPLAY_ATTRIBUTE_PROVIDER, CAT_IMMERSIVE, CAT_SYSTRAY, CAT_TIP_KEYBOARD, CLSID_INNER, clsid_key(), clsid_registry_key(), CLSID_STR (+23 more)

### Community 14 - "config/src/doc.rs"
Cohesion: 0.08
Nodes (37): atomic_write(), audit110_chi_ghi_khoa_doi(), audit110_mac_dinh_cong_ty_van_ap_sau_khi_luu(), clear_learned_removes_words_corrections_rsi_and_rejections(), create_private_dir(), default_at(), defaults(), DocKind (+29 more)

### Community 15 - "keymap.rs"
Cohesion: 0.04
Nodes (35): BACK, CAPSLOCK, CONTROL, DELETE, DOWN, END, ESCAPE, F1 (+27 more)

### Community 16 - "audit_r2_140.rs"
Cohesion: 0.08
Nodes (43): abnormal_fuzz_tong_hop_bat_bien(), abnormal_ngoac_gach_ngang_tron_chu_khong_mat_ky_tu(), abnormal_peek_khong_doi_ket_qua_phim_that(), abnormal_tu_cuc_dai_va_ngoac_lien_tiep(), char_key(), ctrl_space(), field(), learning() (+35 more)

### Community 17 - "validate.rs"
Cohesion: 0.11
Nodes (23): coda_after_nucleus_ok(), CODAS, decompose(), has_vowel(), is_valid_word(), lower(), LOWER_CAP, lower_str() (+15 more)

### Community 18 - "State"
Cohesion: 0.07
Nodes (13): caps(), enum_u32(), Keymap, KEYMAP_FORMAT_XKB_V1, load_config(), open_emoji_browser(), Pending, PURPOSE_PASSWORD (+5 more)

### Community 19 - "telex.rs"
Cohesion: 0.07
Nodes (19): char_idx(), circum_pair(), f(), fold(), fold_with(), fold_with_caps(), fold_with_caps_impl(), fold_with_caps_into() (+11 more)

### Community 20 - "P1-2 — HOOK ADAPTER (Windows) — Solution chi tiết"
Cohesion: 0.11
Nodes (17): 10. Mapping task (chi tiết `P1-6-TASKS.md`), 11. Failure modes, 1. Quyết định & phạm vi, 2. Kiến trúc tiến trình, 3. Hook callback — luật bất biến, 4. Focus & field detect (không trong callback), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (bug B1 — address bar/Excel) (+9 more)

### Community 21 - "charset.rs"
Cohesion: 0.12
Nodes (30): ansi_byte(), BASE_CHARS, Charset, decode_tcvn3(), decode_vni_windows(), detect(), enc(), encode() (+22 more)

### Community 22 - "restore_en.rs"
Cohesion: 0.05
Nodes (54): am_tiet_viet_that_khong_bi_restore(), canh_bao_cai_muc_mo_ho(), chars(), complete_word(), complete_word_candidates(), complete_word_candidates_with_meta(), data_en_common_file_fires(), data_stop_en_file_is_self_consistent() (+46 more)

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

### Community 27 - "1. Danh sách lỗi (E-IDs)"
Cohesion: 0.07
Nodes (70): adapter_hotkey_key(), candidate_clicked_inner(), clear_assist_ui(), consume_assist_ipc(), consume_global_ipc(), drive_cancel_all_timers(), drive_end_composition(), drive_focus() (+62 more)

### Community 28 - "P2-1 — IMK ADAPTER (macOS) — Solution chi tiết"
Cohesion: 0.12
Nodes (16): 10. Playbook triển khai (mapping `P2-6-TASKS.md`), 11. Chẩn đoán, 12. Failure modes, 1. Quyết định & capability, 2. Cấu trúc bundle & repo, 3. Vòng đời IMK, 4. State machine (giống `P1-1 §4`, marked text thay composition), 5. Key flow (+8 more)

### Community 29 - "syllables.rs"
Cohesion: 0.07
Nodes (16): CONFIDENCE_AMBIGUOUS, CONFIDENCE_UNAMBIGUOUS, confusable(), DATA, decompose(), dict(), dong_bat_thuong_khong_panic(), EXTRA (+8 more)

### Community 30 - "selection_check.rs"
Cohesion: 0.11
Nodes (19): TsfShared, ApplySelectionFixSession, DEBOUNCE_MS, get_selection_anchor(), is_selection_key_up(), MAX_SELECTION_CHARS, MAX_TRANSCODE_CHARS, MIN_EXPLICIT_SELECTION_CHARS (+11 more)

### Community 31 - "quality_trend.rs"
Cohesion: 0.07
Nodes (62): biz_1_ghi_va_doc_lai_tep_kpi(), biz_1_kpi_tut_thi_do_theo_huong_tot(), cli(), collect(), derived_display(), direction(), eval_hash(), k() (+54 more)

### Community 32 - "P2-2 — CGEVENTTAP FALLBACK (macOS, opt-in) — Solution chi tiết"
Cohesion: 0.12
Nodes (15): 10. Task (chi tiết `P2-6-TASKS.md`), 1. Quyết định & phạm vi, 2. Kiến trúc, 3. Callback — luật bất biến (mirror `P1-2 §3`), 4. Chọn loại tap & permission (feature-detect 3 bước — `PLAN §5.1`), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (bug B1 trên app không IMK), 5.3 `ForwardAsCommit` — chỉ chèn text, không xóa (terminal qua tap — hiếm). (+7 more)

### Community 33 - "properties"
Cohesion: 0.12
Nodes (16): type, enum, properties, enum, $ref, type, maxLength, type (+8 more)

### Community 34 - "store.rs"
Cohesion: 0.07
Nodes (27): APP_ID, ARG_AUTOSTART, ARG_GUARD, ARG_INSTALL, ARG_RELAY, build_command_line(), decide_store_run_value(), install_args() (+19 more)

### Community 35 - "ipc/src/sandbox.rs"
Cohesion: 0.10
Nodes (26): current_user_sid_string(), full_pipe_sddl_unchanged_and_has_no_appcontainer_access(), image_is_textvn_exe(), open_tray_pipe(), open_tray_pipe_from(), path_dacl_sddl(), pipe_sddl(), PipeOpen (+18 more)

### Community 36 - "EngineHost"
Cohesion: 0.05
Nodes (14): ASSIST-IDLE-2 — Người gõ nhanh thấy gợi ý sau nửa giây / Fast typists see suggestions after half a second, EN, VI, AppliedFix, without_native_boundary(), action_code(), EngineHost, fill_step() (+6 more)

### Community 37 - "windows-tsf/src/lib.rs"
Cohesion: 0.04
Nodes (41): after_request_edit_session(), classify_tsf_field(), d16_auto_capitalize_theo_config(), DllCanUnloadNow(), DllGetClassObject(), EditSessionResult, engine_session_sentence_tail_and_glyph_len(), EngineSession (+33 more)

### Community 38 - "lexicon.rs"
Cohesion: 0.08
Nodes (43): Discipline, alias_index(), alias_never_collides_with_other_trigger(), ALL_ENTRIES, all_slices(), binary_search_consistency(), CHEMISTRY, CS_AI (+35 more)

### Community 39 - "P0-4 — Test strategy · Định dạng corpus `.keys` · Replay simulator"
Cohesion: 0.15
Nodes (12): 1. 7 lớp test (chi tiết trong PLAN §4.3, bổ sung chỗ chạy), 2.1 Tổng quan, 2.2 Bảng lệnh (chính thức), 2.3 Ví dụ đầy đủ (phải chạy được ngay), 2.3b Lệnh bổ sung (bắt buộc có trong parser), 2.4 Tên phím chuẩn (case-sensitive), 2. Định dạng corpus `.keys`, 3. Simulator semantics (`cli/src/replay.rs`) — mô hình tính toán (+4 more)

### Community 40 - "properties"
Cohesion: 0.13
Nodes (15): type, $ref, $ref, matchClause, $ref, $ref, additionalProperties, minProperties (+7 more)

### Community 41 - "properties"
Cohesion: 0.05
Nodes (38): default, type, $comment, default, type, $comment, default, type (+30 more)

### Community 42 - "properties"
Cohesion: 0.10
Nodes (20): minLength, type, minLength, type, properties, action, candidate, combo (+12 more)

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

### Community 55 - "ipc_client.rs"
Cohesion: 0.09
Nodes (13): assist_state_update_and_snapshot(), CLIENT, GLOBAL_KEY, global_switch_from_tray_disables_every_app(), IpcClient, IpcState, LAST_HOTKEY_TOGGLE_MS, local_toggle_flips_immediately_without_tray() (+5 more)

### Community 56 - "doctor.rs"
Cohesion: 0.07
Nodes (22): BUILD_GIT_SHA, build_pkzip(), BUILD_TARGET, classify_distribution(), crc32(), current_distribution(), diag110_chinh_sach_trong_goi_an_noi_dung(), export_config_never_contains_user_authored_content() (+14 more)

### Community 57 - "AssistSettings"
Cohesion: 0.07
Nodes (18): AssistPolicy, UndoKey, clear, keep, undo, AssistConfigParser, AssistDisplay, AssistSettings (+10 more)

### Community 58 - "P3-5 — TRAY, CONFIG, IPC, PACKAGING & RELEASE (Linux) — Solution chi tiết"
Cohesion: 0.18
Nodes (10): 1. Tray — StatusNotifier/AppIndicator (`PLAN §3.6`), 2. IPC server (mirror `P1-4 §2`, `P2-4 §2`), 3. Settings — GTK4 (cửa sổ 1, sidebar 6 tab — parity `P1-4 §3`, `P2-4 §3`), 4. IPC/state/health (mirror `P2-4 §6`), 5. Cài đặt & gỡ — `.deb` (primary), 6. `textvn doctor` (bản Linux — `PLAN §5.3`), 7. Update — **không self-update** (quyết định riêng của Linux), 8. Phân phối (+2 more)

### Community 59 - "cuas.rs"
Cohesion: 0.11
Nodes (22): EM_GETSEL, EM_GETSELTEXT, EM_REPLACESEL, EM_SETSEL, give_up(), IMR_DOCUMENTFEED, IMR_RECONVERTSTRING, is_transitory() (+14 more)

### Community 60 - "T1 — IBus core (tuần 3–6) — dep: LNX-002/003/004"
Cohesion: 0.18
Nodes (11): LNX-010 · Component XML + engine rỗng (M) — `P3-1 §8`, LNX-011 · process_key_event → PASS (M) — `P3-1 §5`, LNX-012 · Preedit + commit ngắn (L) — `P3-1 §6.1/§7`, LNX-013 · keymap translate + đổi layout (M) — `P3-1 §5.1`, LNX-014 · SelectionReplace (L) — `P3-1 §6.2`, LNX-015 · BackspaceType qua surrounding (L) — `P3-1 §6.3`, LNX-016 · focus/commit-before-hide + instance lifecycle (M) — `P3-1 §3/§7`, LNX-017 · Secure/password → `secure=1` (M, dep: LNX-005) (+3 more)

### Community 61 - "settings_dialog.rs"
Cohesion: 0.02
Nodes (112): about_text(), about_text_matches_every_platform(), bang_dieu_khien_moi_control_trong_khung_khong_chong(), BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_DEFPUSHBUTTON (+104 more)

### Community 62 - "assist/src/lib.rs"
Cohesion: 0.07
Nodes (37): abbrev_khong_nuot_tu_2_chu_cai_va_dau_cham_ngoac_kep(), check(), check_sentence_with(), check_sentence_with_kiem_tra_ca_dau_cau_va_spelling(), check_sentence_with_style(), check_with(), check_with_bao_tu_la_theo_tu_dien(), check_with_internal() (+29 more)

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

### Community 67 - "emoji_inline.rs"
Cohesion: 0.05
Nodes (33): cmd_items(), ensure_class(), estimate_text_w(), GLYPH_COL, hide_hwnd(), hit_test(), hit_test_doc_theo_hang(), INLINE_CLASS (+25 more)

### Community 68 - "Id"
Cohesion: 0.17
Nodes (25): available_languages(), class_of(), close_spell_document(), contains_word(), handle_job(), language_match(), msg_send_available_languages(), msg_send_check_spelling() (+17 more)

### Community 69 - "textvn-ffi"
Cohesion: 0.34
Nodes (20): textvn-appdb, textvn-assist, textvn-bench, textvn-board, textvn-cli, textvn-config, textvn-core, textvn-dict (+12 more)

### Community 70 - "type"
Cohesion: 0.11
Nodes (25): items, default, items, type, items, items, additionalProperties, pattern (+17 more)

### Community 71 - "windows-tsf/src/compose.rs"
Cohesion: 0.04
Nodes (49): BACK, backspace_in_composition_matrix(), backspace_inside_word_refolds_and_empty_word_ends_composition(), CAPITAL, chromium_enter_mode(), ChromiumEnterMode, claim_hotkey_toggle_at(), composition_holds_whole_word_until_boundary() (+41 more)

### Community 72 - "P1-0 — WINDOWS MASTER PLAN (Phần 1)"
Cohesion: 0.22
Nodes (8): 1. Mục tiêu phần Windows (exit condition của Phần 1), 2. Kiến trúc 3 process (đã chốt với P0-1/P0-3), 3. Workstream & file solution tương ứng, 4. Lộ trình (Windows slice của PLAN §2.6), 5. Dependency graph (thứ tự kéo việc), 6. Rủi ro & mitigation (riêng Windows), 7. Definition of Done cho PHẦN 1, P1-0 — WINDOWS MASTER PLAN (Phần 1)

### Community 73 - "tray/src/lib.rs"
Cohesion: 0.05
Nodes (29): claim_debounced(), copy_to_wide_buf(), CTRL_SHIFT_MARKER, CTRL_SHIFT_MARKER_DECLINED, CTRL_SHIFT_MARKER_FREED, CTRL_SHIFT_MARKER_RECORD, GLOBAL_TOGGLE_TEST_LOCK, is_trusted_machine_install() (+21 more)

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
Nodes (44): IpcClient, IpcClientDelegate, MarkedState, .graphemeCount, .isEmpty, .scalarCount, .utf16Count, TextTarget (+36 more)

### Community 79 - "predict.rs"
Cohesion: 0.06
Nodes (50): adapt_capitalization(), adapt_continuation_case(), char_prefix(), complete_context_prefix_with_meta(), context1_next_words(), context2_next_words(), context_next_word_tables(), ContextPrefixMatch (+42 more)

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
Cohesion: 0.06
Nodes (32): civil_date_from_epoch(), civil_from_days(), en_abbrev_trap(), en_adjacent_words(), en_clean_sentence(), EN_EXCLUDE_IDS, EN_INTENTIONAL_REPEATS, en_is_mechanically_clean() (+24 more)

### Community 84 - "ScrollWheelModifier"
Cohesion: 0.24
Nodes (3): ScrollWheelModifier, View, WheelView

### Community 85 - "EN"
Cohesion: 0.09
Nodes (24): EN, Kết luận SF-5 — acceptance và phần chuyển sang SF-10, Pha 2a — session TỰ sở hữu engine (chủ repo chọn "Session owns engine") — XONG, Pha 2b — C ABI tạo session có engine — XONG, Pha 2c.0 — hai lệch session/adapter tìm ra khi thiết kế shadow — XONG, Pha 2c.1 — shadow ENGINE thật trong IBus + Fcitx5 — XONG, Pha 2c.2 — đo hiệu năng `session_event` có engine (P0-6 §9) — XONG, Pha 2c.3 — lệch session/TSF + shadow ENGINE trong TSF — XONG (shadow đang ở chế độ báo cáo) (+16 more)

### Community 86 - "2. Cách lấy oracle"
Cohesion: 0.18
Nodes (10): 1. Kết quả kiểm tra môi trường Windows (WIN-007), 2. Cách lấy oracle, 3. Quy tắc chung, 4. Coverage yêu cầu & Tiến độ, Cách A (khuyến nghị cho CI/Linux): x-unikey CLI, Cách B: UniKey Windows trên VM/Desktop (Áp dụng cho WIN-007), Cách C (dự phòng): Bảng Unicode chuẩn + quy tắc chính tả tiếng Việt, Cách D (đã kiểm chứng 2026-11-27, máy dev Windows): build `ukengine` x-unikey 1.0.4 bằng MSVC (+2 more)

### Community 87 - "png.rs"
Cohesion: 0.14
Nodes (25): adler32(), BitWriter, CL_ORDER, crc32_update(), decode_png_rgba(), deflate_fixed(), DIST_BASE, DIST_EXTRA (+17 more)

### Community 88 - "textvn-common.sh"
Cohesion: 0.11
Nodes (51): put(), install.sh script, usage(), textvn-common.sh script, tv_check_ime_conflicts(), tv_check_package(), tv_desktop_quote(), tv_detect_pkg_mgr() (+43 more)

### Community 89 - "art_icons.rs"
Cohesion: 0.11
Nodes (32): APP_E, APP_V, apply_rounded(), art_compose_layout_and_png_size_under_hygiene_limit(), ART_SHADOW, ART_WHITE, badge_png_valid_structure(), badge_shadow_aa_and_glyph_margin() (+24 more)

### Community 90 - "config.v1.schema.json"
Cohesion: 0.25
Nodes (7): additionalProperties, $comment, $id, required, $schema, title, type

### Community 91 - "Nhật ký kỹ thuật các bản 0.2.97 – 0.2.106"
Cohesion: 0.06
Nodes (31): [0.2.103] — 2026-12-02, [0.2.104] — 2026-12-02, [0.2.106] — 2026-12-04, [0.2.97] — 2026-11-29, [0.2.98] — 2026-11-30, Added, Added, Added (+23 more)

### Community 92 - "crate"
Cohesion: 0.06
Nodes (27): Fix, bat_dau_cau_thuong(), check(), is_sentence_start(), looks_like_code_or_list(), bat_cum_sai_va_giu_hoa_thuong(), check(), OFFICE_BIGRAMS (+19 more)

### Community 93 - "M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006"
Cohesion: 0.29
Nodes (7): M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006, WIN-030 · crate `field-detect` + rules R1–R10 (M) — `P1-3 §2`, WIN-031 · Cache + invalidation + budget 2ms (M), WIN-032 · `engine_owner` + override chain (M) — `P1-3 §4`, `P1-2 §6`, WIN-033 · appdb loader + Ed25519 verify (M) — `P0-3 §2.2`, WIN-034 · Preset 20 app + corpus ≥ 40 case (M) — `P1-3 §3`, WIN-035 · Settings: "thêm preset từ app đang chạy" (S, dep: WIN-052)

### Community 94 - "M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005"
Cohesion: 0.29
Nodes (7): M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005, WIN-040 · `textvn-hook.exe` skeleton + IPC + heartbeat (M) — `P1-2 §2`, WIN-041 · Callback theo `P1-2 §3` (L), WIN-042 · Inject engine 3 modes + modifier restore (L) — `P1-2 §5`, WIN-043 · Focus + UIA worker (M) — `P1-2 §4`, WIN-044 · Rule `engine_owner` phía hook (S, dep: WIN-032), WIN-045 · Game/legacy presets + blocklist (M) — `P1-2 §8`

### Community 95 - "A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006"
Cohesion: 0.29
Nodes (7): A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006, MAC-030 · FieldDetect rules R1–R10 + mock tests (M) — `P2-3 §2`, MAC-031 · Cache + AXObserver + budget (M), MAC-032 · Preset 20 app + corpus ≥ 40 case (M) — `P2-3 §3`, MAC-033 · Appdb loader + Ed25519 (S) — dùng `textvn-appdb`, không viết lại, MAC-034 · Override chain `P2-3 §4` (path mac) (M), MAC-035 · Settings "thêm app đang chạy" (S, dep: MAC-052)

### Community 96 - "Ctx"
Cohesion: 0.06
Nodes (34): check_confusions(), check_pronoun(), check_redundant_mix(), COMPARATIVES, COPULAS, in_quotes_span(), push_replace(), REDUNDANT_MIX_PAIRS (+26 more)

### Community 97 - "config.rs"
Cohesion: 0.07
Nodes (21): combo_signature(), ConfigError, custom_output_strips_backslash(), default_config_backward_compatible(), default_hotkeys(), e70_protected_hotkeys_case_insensitive(), HotkeySpec, MathConfig (+13 more)

### Community 98 - "lc_drive"
Cohesion: 0.05
Nodes (84): lc_drive, cfg_ctime_ns, cfg_ino, cfg_mtime_ns, cfg_seen, cfg_size, errors, events (+76 more)

### Community 99 - "P3-REVIEW-LOG — Phần 3 (Linux)"
Cohesion: 0.22
Nodes (8): Code Review Round 1 — Đúng & Đủ (Mã nguồn C/C++), Code Review Round 2 — Nhất quán & Sẵn sàng (Mã nguồn & Kiểm thử), Kiểm chứng sau fix (Review 2 cuối), Kết quả tổng, P3-REVIEW-LOG — Phần 3 (Linux), Review 1 — Đúng & Đủ, Review 2 — Nhất quán & Sẵn sàng, Rủi ro còn mở của Phần 3 (theo dõi, không phải finding)

### Community 100 - "Spike SPK-RSI — KSR-oracle thật của dự đoán so với số Dream RSI 22% (hấp thụ vào `tools/bench`)"
Cohesion: 0.25
Nodes (7): 1. Câu hỏi và tiêu chí đóng, 2. Phương pháp, 3. Kết quả (sau sửa R2-174), 3b. Sau hấp thụ — số với cổng ngôn ngữ RSI-7 + lọc E84 (0.2.96, `textvn-bench dream-rsi`), 4. Kết luận, 5. Tái lập, Spike SPK-RSI — KSR-oracle thật của dự đoán so với số Dream RSI 22% (hấp thụ vào `tools/bench`)

### Community 101 - "imk.rs"
Cohesion: 0.15
Nodes (29): all_outcomes(), all_states(), b11_commit_early_then_reset(), backspace_type(), commit_replaces_marked_range_or_only_boundary_when_app_committed_f9(), IMK_PLAN_MAX_OPS, ImkOp, ImkOpRef (+21 more)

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
Nodes (38): $comment, default, type, $comment, default, type, $comment, default (+30 more)

### Community 107 - "ImeEngine"
Cohesion: 0.03
Nodes (39): AssistIssue, FFI, ImeEngine, ImeError, invalidArg, KeyEvent, KeyOutcome, Action (+31 more)

### Community 108 - "when"
Cohesion: 0.33
Nodes (6): oneOf, field_role, when, additionalProperties, properties, type

### Community 109 - "P1 — REVIEW LOG (Phần 1: Windows)"
Cohesion: 0.40
Nodes (4): Cross-check checklist (Review 2) — kết quả, P1 — REVIEW LOG (Phần 1: Windows), REVIEW 1 — *Đúng & Đủ* (2026-09-27), REVIEW 2 — *Nhất quán & Sẵn sàng* (2026-09-27)

### Community 110 - "atomic"
Cohesion: 0.16
Nodes (6): ClassFactory, HR_CLASS_E_NOAGGREGATION, HR_E_POINTER, HR_S_OK, OBJECT_COUNT, ObjGuard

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
Nodes (347): ABOUT_DETAILS, ABOUT_TAGLINE, ALREADY_RUNNING_BODY_WIN, ALREADY_RUNNING_TITLE_WIN, ASSIST_AUTO_FIX_VALUES, ASSIST_AUTOFIXED_SENTENCE_WIN, ASSIST_AUTOFIXED_WIN, ASSIST_IDLE_MS_DEFAULT (+339 more)

### Community 115 - "AffixRules"
Cohesion: 0.11
Nodes (10): AffixEntry, AffixRules, damerau_osa(), FlagMode, HunspellDict, MAX_DICT_FILE_BYTES, MAX_SUGGEST_SCAN, MAX_WORDS (+2 more)

### Community 116 - "settings.rs"
Cohesion: 0.16
Nodes (32): assist_nested_paths_round_trip(), c(), c_api_round_trip(), cstr(), doc_err(), english_words_text_round_trip(), HEADER, ime_settings (+24 more)

### Community 119 - "office_productivity.rs"
Cohesion: 0.13
Nodes (12): apply_outcome(), hd_cty_macros(), key_for_char(), office_auto_capitalize_across_sentences_and_newlines(), office_backspace_mid_word_and_continue_typing(), office_bilingual_sentences_auto_restore_cleanly(), office_custom_english_words_and_escape_restore(), office_legacy_charsets_keep_sentence_tail_and_glyph_len_synced() (+4 more)

### Community 120 - "merge_style_drain"
Cohesion: 0.09
Nodes (17): config_path(), linux_file_path(), merge_style_drain(), parse_style_drain(), RsiTotals, StyleCorrection, StyleProfileSettings, StyleRejection (+9 more)

### Community 121 - "style_profile.rs"
Cohesion: 0.14
Nodes (17): c(), correction_for_linear(), CorrectionLookup, MAX_CORRECTIONS, MAX_ENTRY_CHARS, MAX_TOTAL_BYTES, MAX_WORDS, p7_bytes_cap_16kb() (+9 more)

### Community 122 - "Message"
Cohesion: 0.09
Nodes (29): read_next_message(), send_message(), connect_tray(), notify_assist_async(), read_next_message(), run_client_loop(), send_command_async(), send_message() (+21 more)

### Community 123 - "session_abi.rs"
Cohesion: 0.03
Nodes (109): Session qua C ABI nhận cài đặt Trợ lý, The session over the C ABI gets the assistant settings, ime_session_event(), ime_session_free(), ime_session_new(), borrow_str(), caps_from_bits(), cmd_kind() (+101 more)

### Community 124 - "ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015)"
Cohesion: 0.06
Nodes (29): ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015), English, English — E89 CONCLUSION (2026-11-28, run cb28db20 — decisive dump), English — E89 PROBE BUGFIX (2026-11-28, run 504960ff), English — E89 round 2 (2026-11-28, CI run 46111640219), English — E89 round 3 (2026-11-28, CI run 46113896660), English — Post-review fix (E89, 2026-11-28), Kiểm chứng (+21 more)

### Community 128 - "loop4_no_clone_zero_alloc.rs"
Cohesion: 0.12
Nodes (16): debug_engine_clone_count(), CountingAlloc, full_profile(), GLOBAL_ALLOC, Guard, key_down(), loop4_pure_peek_matches_real_tab_100_percent(), loop4_zero_engine_clones_on_peek_and_chain() (+8 more)

### Community 129 - "Attribution dữ liệu Tatoeba (CC BY 2.0 FR)"
Cohesion: 0.17
Nodes (12): 1. Bản attribution ngắn (để dán vào README / CHANGELOG / gói phát hành), 2. Nguồn dữ liệu, 3. Vì sao attribution là bắt buộc, 4.1. File **CÓ** dữ liệu Tatoeba ⇒ license `LicenseRef-Tatoeba` (CC BY 2.0 FR), 4.2. File corpus **KHÔNG** lấy từ Tatoeba ⇒ giữ `GPL-3.0-or-later`, 4. File nào trong repo chứa dữ liệu Tatoeba, 5. Thay đổi đã làm với dữ liệu (CC BY yêu cầu phải nêu "đã sửa"), 6. Phạm vi sử dụng (+4 more)

### Community 130 - "vni.rs"
Cohesion: 0.14
Nodes (16): late_stroke(), push_key(), fold(), fold_impl(), fold_into(), fold_steps(), free_marking_off_requires_adjacent(), n() (+8 more)

### Community 131 - "_"
Cohesion: 0.05
Nodes (41): _, CATEGORY_TABS, CELL_H, CELL_W, clamp_to_monitor(), CLASS_NAME, create_popup_window(), D2dResources (+33 more)

### Community 132 - "method/mod.rs"
Cohesion: 0.12
Nodes (24): base_keys(), DROP_SETS_MAX, f(), finish(), fold(), fold_caps(), fold_caps_into(), fold_effective_caps() (+16 more)

### Community 133 - "Antivirus false positive (RW3) — Kaspersky flag build production"
Cohesion: 0.12
Nodes (17): 10. Sự cố 2026-10-11 — Kaspersky cách ly bản cài từ Microsoft Store (MSIX 1.2.29.0), 1. Sự việc, 2. Bang trigger — đã xác minh trên code/installer, 3. SHA256 artifacts hiện tại (dùng cho AV-1 submit), 4.1. Các phương án đã cân nhắc và lý do KHÔNG làm, 4. Ke hoach xu ly (task), 5. Runbook submit Kaspersky (AV-1), 6. Ke hoach ky so (AV-2) — theo P1-4 §5 (+9 more)

### Community 134 - "IpcServerAssistTests"
Cohesion: 0.17
Nodes (3): IpcServerAssistTests, ack, pong

### Community 135 - "win_tools.rs"
Cohesion: 0.06
Nodes (35): arm_w2_def_files_va_args_hop_le(), arm_w2_pe_is_arm64x_phan_biet_arm64x_voi_arm64_thuong_va_x64(), build_synthetic_arm64x_pe(), check_pe_imports_cli(), contains_vietnamese(), decode_entities(), EXPECTED_DISPLAY_NAME, EXPECTED_PUBLISHER (+27 more)

### Community 136 - "P4-10-OS-PROVIDER-SPEC.md"
Cohesion: 0.05
Nodes (40): 0. Kết luận 1 trang, 10. Phát hiện mới (đề xuất mã — **chờ chủ `P4-TASKS` cấp số**, không tự gán `Fassist-*`), 11. TL;DR cho người code, 1.1 Trait (nguồn: `assist/src/dict.rs`), 1.2 Luật tiêu thụ trait (nguồn: `assist/src/rules/spelling.rs`), 1.3 Biên FFI hiện có (nguồn: `ffi/src/lib.rs`), 1. Điểm cắm thật trong code hiện tại, 2.1 Kiểm tra **thật** crate `windows` 0.61.3 (đã grep registry cargo) (+32 more)

### Community 138 - "store_win.rs"
Cohesion: 0.11
Nodes (33): LaunchMode, StageInfo, after_tray_start(), cmd_exe_path(), CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW, DESKTOP_APP_BREAKAWAY_ENABLE_PROCESS_TREE, detect_store_context() (+25 more)

### Community 139 - "ime_session_event"
Cohesion: 0.20
Nodes (10): ime_session_event, abi_version, arg, ch, kind, mods, now_ms, text (+2 more)

### Community 140 - "tray/src/assist.rs"
Cohesion: 0.12
Nodes (19): clean_sentence_is_silent(), decide(), enabled(), issue(), kill_switch_off_wins_over_everything(), LAST_ASSIST_TOAST_MS, long_message_is_truncated_by_chars(), notify_report() (+11 more)

### Community 142 - "guids.rs"
Cohesion: 0.31
Nodes (9): CLSID_TEXTVN_TIP, DISPATTR_TEXTVN, GUID_PRESERVED_ALT1, GUID_PRESERVED_ALT2, GUID_PRESERVED_ALT3, GUID_PRESERVED_TOGGLE, LANGID_EN, LANGID_VI (+1 more)

### Community 143 - "uia_spike.ps1"
Cohesion: 0.60
Nodes (3): Log(), Measure-It(), Test-Target()

### Community 144 - "cli/src/assist.rs"
Cohesion: 0.15
Nodes (16): ArcDict, builtin_default_flags_tone_error_and_no_dict_does_not(), cmd_assist(), cmd_score(), cmd_show(), data(), dic_flags_unknown_vietnamese_word_and_keeps_known_ones(), issue_json() (+8 more)

### Community 145 - "ime_instance_free"
Cohesion: 0.10
Nodes (40): assist_check_ignores_clean_or_english_text(), assist_check_instance_reads_sentence_buffer(), assist_plan_sentence_fix_happy_path(), assist_plan_sentence_fix_no_issues_and_rejects_bad_args(), assist_plan_sentence_fix_space_before_punct(), assist_plan_sentence_fix_tail_only_and_null_inst(), assist_rejects_bad_args(), assist_sentence_tail_and_glyph_len() (+32 more)

### Community 147 - "session_lock.rs"
Cohesion: 0.09
Nodes (23): LOCK_MEMORY, Action, e169_chon_lai_dung_ho_so_vi_hoac_en(), e169_hai_vong_khoa_doc_lap(), e169_khoa_roi_mo_khoa_chon_lai_textvn(), e169_khoa_roi_ngat_ket_noi_chi_hoi_mot_lan(), e169_khong_ep_textvn_khi_truoc_do_dung_ban_phim_khac(), e169_mo_khoa_khi_chua_tung_khoa_khong_lam_gi() (+15 more)

### Community 149 - "autostart.rs"
Cohesion: 0.10
Nodes (32): APP_RUN_VALUE_NAME, autostart_command(), autostart_disabled_by_user(), AUTOSTART_DISABLED_MARKER, autostart_disabled_marker_path(), autostart_effective(), autostart_suppressed_for(), command_points_into() (+24 more)

### Community 150 - "common_words.rs"
Cohesion: 0.13
Nodes (26): as_old_style(), charset_times_method_matrix_types_correctly(), engine(), keys_for(), tone_keys(), type_word(), vowel_parts(), WORDS (+18 more)

### Community 151 - "Changelog"
Cohesion: 0.02
Nodes (88): [0.2.11] — 2026-10-03, [0.2.17] — 2026-10-03, [0.2.18] — 2026-10-03, [0.2.19] — 2026-10-04, [0.2.1] — 2026-09-30, [0.2.21] — 2026-10-04, [0.2.22] — 2026-10-04, [0.2.23] — 2026-10-05 (+80 more)

### Community 153 - "tray/src/main.rs"
Cohesion: 0.06
Nodes (45): CloseHandle(), PHỤ LỤC — Trạng thái xử lý từng phát hiện (cập nhật 2026-10-09, sau v0.2.27 + vòng rà soát 2), current_process_is_app_container(), apply_ctrl_shift_default_once(), check_status(), elevated_register_succeeded(), ensure_hook_running(), ensure_tsf_tip_registered() (+37 more)

### Community 154 - "menu.rs"
Cohesion: 0.08
Nodes (24): add_radio_menu_item(), EMOJI_MENU_LABEL, ID_CURRENT_APP_TOGGLE, ID_DIACRITIC_NEW, ID_DIACRITIC_OLD, ID_EXIT, ID_EXPORT_DIAG, ID_HEALTH_STATUS (+16 more)

### Community 155 - "NSRange"
Cohesion: 0.05
Nodes (8): IMKTextTarget, TextCommandTarget, NSRange, CapitalizeMockTarget, AssistMockTarget, MockTextTarget, TextTargetDynamicDispatchTests, WithText

### Community 156 - "dict.rs"
Cohesion: 0.11
Nodes (10): bilingual_phan_luong_dung_vi_va_en(), BridgeDict, Budgeted, Budgeted<'a, D>, budgeted_boc_no_dictionary_fail_open(), fallback_dict_dung_primary_hoac_du_phong(), FallbackDict, NoDictionary (+2 more)

### Community 157 - "ipc_client.c"
Cohesion: 0.12
Nodes (37): client_disconnect(), get_time_ms(), handle_ipc_message(), ipc_debug_enabled(), lc_ipc_client_check_config_reload(), lc_ipc_client_free(), lc_ipc_client_get_app_override(), lc_ipc_client_get_assist_override() (+29 more)

### Community 158 - "P4-4 — Tận dụng năng lực check ngôn ngữ **có sẵn của OS/app** (OS-first) — nghiên cứu & thiết kế"
Cohesion: 0.18
Nodes (10): 0. Kết luận 1 dòng, 1. API có sẵn — đã verify (2026-10-21), 2. So sánh "OS-first" vs "tự mang từ điển", 3. Kiến trúc provider (đề xuất), 4. Quyết định mới (bổ sung D32–D37), 5. Finding mới (Fassist-67..72) — rút ra từ nghiên cứu này, 6. Tác động lộ trình, 7. Rủi ro mới (+2 more)

### Community 159 - "os_macos.rs"
Cohesion: 0.07
Nodes (20): MAX_SUGGEST_RESULTS, ObjcObject, ObjcSelector, Pool, PROBE_TIMEOUT, raw_pool_pop(), raw_pool_push(), SEL_AVAILABLE_LANGUAGES (+12 more)

### Community 160 - ".run"
Cohesion: 0.03
Nodes (55): App, EmittedCase, Event, MacTrace, TraceRecordingTarget, TraceTests, BIZ-1 — `cargo xtask quality-score`: bảng điểm chất lượng chung, Bằng chứng (+47 more)

### Community 162 - "mmap.rs"
Cohesion: 0.07
Nodes (20): CreateFileMappingW(), CreateFileW(), FILE_ATTRIBUTE_NORMAL, file_len(), FILE_MAP_READ, FILE_SHARE_READ, GENERIC_READ, INVALID_HANDLE_VALUE (+12 more)

### Community 163 - "developer-guide.md"
Cohesion: 0.09
Nodes (16): English, Enterprise deployment, 1. Đã sửa trong 0.2.108, 2. Những gì đã kiểm và đạt, 3. Còn lại — cần làm tiếp (không chặn phát hành), 4. Quyết định cho doanh nghiệp và người dùng cuối, 5. Bằng chứng, Rà soát toàn hệ thống — 2026-12-05 (AUDIT-108) (+8 more)

### Community 164 - "package_bootstrap.rs"
Cohesion: 0.25
Nodes (15): cleanup_old_backups(), copy_dir_recursive(), copy_overwrite(), dispatch(), installed_dir_for(), run_install(), run_packaged_entry(), run_relay() (+7 more)

### Community 165 - "win32-uia.lib.ps1"
Cohesion: 0.36
Nodes (4): Find-UiAElementByLocator(), Get-UiAControlType(), Initialize-TextVNUiA(), New-UiACond()

### Community 166 - "wl-textprobe.rs"
Cohesion: 0.06
Nodes (7): arg_seconds(), H, ignore!, main(), Pending, run(), St

### Community 167 - "engine.cpp"
Cohesion: 0.03
Nodes (122): lc_selection_slice(), utf8_char_len(), lc_edit_batch_begin(), lc_is_emoji_hotkey(), clearPreeditNow(), deleteBeforeCaret(), deleteSelectionRange(), DriveAssistCandidate (+114 more)

### Community 168 - "_"
Cohesion: 0.08
Nodes (44): _, e174_browser_reopen_after_pick_preserves_state_and_allows_second_pick(), e6e_browser_layout_va_entry_detail(), guarded(), ime_emoji_picker, IME_EMOJI_PICKER_ABI_VERSION, ime_emoji_picker_close_impl(), ime_emoji_picker_free_impl() (+36 more)

### Community 170 - "en_spelling.rs"
Cohesion: 0.17
Nodes (19): all_caps_va_chu_hoa_giua_khong_bao(), am_tiet_viet_khong_dau_khong_bao(), base_dict(), cau_tieng_viet_khong_chay_luat(), check(), check_text(), damerau_distance(), EN_SENTENCE (+11 more)

### Community 171 - "DocumentReport"
Cohesion: 0.12
Nodes (13): DocumentSelectionCheck, DocumentReport, DocumentStatus, apply_checked_with_mask(), ApplyPreviewError, ApplyPreviewResult, document_apply_safe(), document_check() (+5 more)

### Community 172 - "verify_targets.ps1"
Cohesion: 0.38
Nodes (10): Expand-Path(), Find-AppWindow(), Get-AppVersion(), Get-FixtureUri(), Get-ProcNameOfHwnd(), Get-ResolvedArgs(), New-ProfileDir(), Resolve-CommandPath() (+2 more)

### Community 173 - "verify.rs"
Cohesion: 0.05
Nodes (48): abi_constants(), abi_exports(), abi_structs(), default_header(), define_boc_comment_va_bo_guard(), export_dao_thu_tu_bi_phat_hien(), export_rust_dung_thu_tu_header_that(), export_thieu_ham_bi_phat_hien() (+40 more)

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

### Community 179 - "settings_window.c"
Cohesion: 0.14
Nodes (30): tv_ui_fmt(), tvg_window_destroy(), apply_policy_locks(), diag_export_thread(), find_textvn_cli_path(), finish_diag_export_idle(), is_settings_file(), on_about() (+22 more)

### Community 180 - "tray.rs"
Cohesion: 0.12
Nodes (13): handshake(), Stamp, STATE_KEY_ASSIST, STATE_KEY_VI, state_map(), tmp(), TraySync, wl2_bat_tay_ba_frame_giai_ma_duoc() (+5 more)

### Community 181 - "build-release.ps1"
Cohesion: 0.31
Nodes (6): Assert-PeMachine(), Copy-DllAllowLocked(), Sign-TextVNFile(), Write-Fail(), Write-Ok(), Write-Warn()

### Community 182 - "AppDelegate"
Cohesion: 0.05
Nodes (15): AppDelegate, .frontAppEnabled, .isVietnameseMode, UninstallOutcome, cancelled, failed, succeeded, .vietnameseModeEnabled (+7 more)

### Community 183 - "IpcServer"
Cohesion: 0.11
Nodes (9): client_app_id(), ClientSink, connected_client_pid(), FrameBudget, IpcServer, sandbox_visibility_hides_other_apps(), server_builds_valid_snapshot(), Visibility (+1 more)

### Community 184 - "P4-1 — Đánh giá Harper (Automattic/harper) + chọn engine ngữ pháp cho TextVN"
Cohesion: 0.10
Nodes (19): 0. Quyết định (TL;DR), 10. Liên kết, 1. Harper là gì — facts (đã xác minh, không suy đoán), 2. Kiến trúc `harper-core` (master, 2026-10-20) — bản đồ module, 3. Khoảng cách tiếng Việt — bảng "mượn được gì", 4.1 PO (Product Owner), 4.2 BA (Business Analyst), 4.3 SA (Solution Architect) (+11 more)

### Community 185 - "SvcManager"
Cohesion: 0.05
Nodes (21): DocError, apply_option_checkbox(), atomic_write_file(), audit110_khay_chi_ghi_muc_doi(), corrupt_config_is_backed_up_not_lost(), default_config_dir(), effective_enabled(), failed_config_save_keeps_memory_and_version_unchanged() (+13 more)

### Community 186 - "P3-3 — X11 FALLBACK (Linux, opt-in) — Solution chi tiết"
Cohesion: 0.11
Nodes (17): 10. Task (chi tiết `P3-7-TASKS.md`), 1. Quyết định & phạm vi, 2. Kiến trúc, 3. Bắt phím & callback (mirror `P1-2 §3`, `P2-2 §3`), 4. Feature detect (mirror `PLAN §5.3` — weak detection), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (B1 — app không qua framework), 5.3 `ForwardAsCommit` — chèn không xóa (terminal X11 hiếm khi cần). (+9 more)

### Community 188 - "session/src/assist.rs"
Cohesion: 0.08
Nodes (31): AssistMode, ime_assist_live_key_impl(), adaptive_idle_ms(), assist_trigger(), AssistTrigger, CTRL_SPACE_FIX_DEFER_MS, EXPLICIT_MIN_CONFIDENCE, IDLE_MS_FAST (+23 more)

### Community 189 - "Path"
Cohesion: 0.13
Nodes (23): append_log_line(), arm_w3_companion_dlls_for_acl_du_4_dll_tren_arm64(), arm_w3_select_inproc_dll_uu_tien_forwarder_tren_arm64(), companion_dlls_for_acl(), do_status(), fresh_test_dir(), host_is_arm64(), is_arm64_host() (+15 more)

### Community 190 - "hygiene.rs"
Cohesion: 0.06
Nodes (66): W, APT_MAX_TIMEOUT_S, apt_retry(), ascii_ps1(), aws_key_ranh_gioi_tu(), BANNED_APIS, bot_branches(), c_literals() (+58 more)

### Community 191 - "tone.rs"
Cohesion: 0.13
Nodes (16): DiacriticStyle, entry(), has_diacritic(), pick_tone_target(), target(), vowel_span(), apply_key(), apply_key_literal_when_no_vowel() (+8 more)

### Community 192 - "core/tests/invariants.rs"
Cohesion: 0.19
Nodes (11): apply_checked(), backspace_removes_exactly_one_visible_char(), e84_du_lieu_am_tiet_vn_khong_chua_tu_en_ngoai_tu_dien(), engine_never_overflows_result_or_eats_existing_text(), held_key_after_toned_word_keeps_previous_text(), key_event(), Lcg, letters() (+3 more)

### Community 193 - "P3-2 — FCITX5 ADDON (Linux) — Solution chi tiết"
Cohesion: 0.17
Nodes (11): 10. Failure modes, 1. Quyết định & capability, 2. Cấu trúc module, 3. Vòng đời, 4. Key flow, 5. `apply_replace` (đối chiếu `P3-1 §6` — cùng semantics, API khác), 6. Link FFI từ C++ (RL10 — spike `LNX-003`), 7. Tương thích 2 adapter song song (điều phối IBus + Fcitx5) (+3 more)

### Community 194 - ".strategy"
Cohesion: 0.05
Nodes (31): Key, OutputStrategy, backspaceType, forwardAsCommit, passthrough, preedit, selectionReplace, StrategyResolver (+23 more)

### Community 195 - "windows-tsf/src/assist.rs"
Cohesion: 0.04
Nodes (69): a2_double_space_va_space_after_punct_sua_dung(), a2_lap_tu_xoa_dung_lan_lap(), acceptance_dod_scenarios_1_to_7(), all_issue_views_giu_du_hon_3_loi_cho_mode2_va_fix_all(), apply_document_selection_fix_all(), apply_document_selection_single(), AssistCheck, AssistUndoState (+61 more)

### Community 196 - "e5_emoji_ghost.rs"
Cohesion: 0.17
Nodes (13): apply(), e2e_hint_cho_cuoi(), e2e_hint_hien_thi_them_peek_khong_doi(), e2e_khong_hint_khi_tu_khong_khop(), e2e_khong_hint_o_mat_khau(), e2e_khong_hint_o_terminal(), e2e_khong_hint_trong_math_span(), e2e_peek_van_hoat_dong_binh_thuong_khi_co_hint() (+5 more)

### Community 197 - "imk_abi.rs"
Cohesion: 0.07
Nodes (36): borrow_utf8(), IME_IMK_ABI_VERSION, IME_IMK_ARENA, IME_IMK_AT_CARET, IME_IMK_AT_MARKED_RANGE, IME_IMK_AT_SELECTION, IME_IMK_COMMIT, ime_imk_input_v1 (+28 more)

### Community 198 - "cli/src/main.rs"
Cohesion: 0.15
Nodes (21): abi_sizes(), cmd_config(), cmd_doctor(), cmd_register(), cmd_register_invalid_scope_returns_2(), cmd_register_unknown_flag_returns_2(), cmd_replay(), cmd_sizes() (+13 more)

### Community 199 - "Value"
Cohesion: 0.13
Nodes (29): apply_policy(), check_machine_policy(), collect_paths(), deep_merge(), default_config_with_policy(), display_json(), effective_config(), effective_from_config() (+21 more)

### Community 200 - "Đóng góp cho TextVN"
Cohesion: 0.11
Nodes (19): 1. Fork & Clone, 2. Tạo branch, 3. Phát triển, 4. Commit message, 5. Pull Request, 6. Phát hành version mới, Cách báo cáo lỗi (Bug Report), Cấu trúc dự án & ownership (+11 more)

### Community 201 - "do_unregister"
Cohesion: 0.22
Nodes (14): do_unregister(), icon_path(), reg_read_string(), register_wow64_mirror(), registration_owned_by(), registration_owned_by_dir(), Scope, unregister_tip() (+6 more)

### Community 202 - "dict/src/lib.rs"
Cohesion: 0.13
Nodes (20): checksum_phat_hien_hong_data(), data_assist(), dic_dau_cu_chua_hoa_khong_chua_hoa_moi(), dic_dau_moi_chua_hoa_moi_khong_chua_hoa_cu(), dic_for_each_final_tra_tat_ca_tu(), dic_vi_dau_cu_khong_chua_tu_khong_co_trong_file(), dic_vi_dau_cu_phat_hien_tat_ca_tu(), dic_vi_dau_moi_khac_vi_dau_cu() (+12 more)

### Community 203 - "compose.c"
Cohesion: 0.04
Nodes (92): lc_config_state, allow_macro_when_vi_off, assist_auto_fix, assist_idle_ms, assist_mode, auto_capitalize, ctime_ns, ino (+84 more)

### Community 204 - "macro_text.rs"
Cohesion: 0.10
Nodes (16): blank_comment_and_crlf_lines_are_ignored(), entry(), error_codes_are_distinct_and_messages_non_empty(), escape(), EXPAND_MAX, format(), MacroLineError, MacroLineErrorKind (+8 more)

### Community 205 - "assist/src/document.rs"
Cohesion: 0.10
Nodes (29): build_edit(), check_document(), check_prose_slice(), CHUNK_SOFT_MAX_CHARS, DOCUMENT_MAX_CHARS, DocumentEdit, DocumentOptions, dummy_edit() (+21 more)

### Community 206 - "enabled"
Cohesion: 0.13
Nodes (15): $comment, default, type, emoji_inline, suggest, trigger, additionalProperties, $comment (+7 more)

### Community 207 - "P0-5 — Nền tảng thống nhất + chip ARM (Apple M · Windows on ARM · Linux aarch64)"
Cohesion: 0.08
Nodes (26): 10. Rủi ro, 1. Tóm tắt khuyến nghị, 2. Nghiên cứu bộ gõ — mới & nổi tiếng (2026-11-27), 3.1 Ma trận kiến trúc, 3.2 Nghiệp vụ bị viết lại 3 lần (đo 2026-11-27), 3. Hiện trạng TextVN (0.2.93), 4. "Native từ đầu" — đánh giá theo từng OS, 5.1 Kiến trúc (+18 more)

### Community 208 - "phrases.rs"
Cohesion: 0.11
Nodes (23): drop_issues_in_protected(), EN_DATA, en_set(), is_fixed_phrase(), is_fixed_phrase_for(), is_lexical(), load(), MAX_PHRASE_WORDS (+15 more)

### Community 209 - "field-detect/src/lib.rs"
Cohesion: 0.14
Nodes (12): K, CachedProbe, current_nonsecure_probe_can_use_capability_and_preset(), linux_and_macos_probes_respect_generation_and_security_gate(), normalize_app_id(), pending_or_secure_context_never_transforms(), probe_cache_expires_and_can_be_invalidated(), ProbeCache (+4 more)

### Community 210 - "e2e_ibus.c"
Cohesion: 0.16
Nodes (25): app_handles(), check(), clear(), ctrl_shift_tap(), ctrl_tap(), idle_for(), idle_until_candidates(), is_modifier_key() (+17 more)

### Community 211 - "Vec"
Cohesion: 0.15
Nodes (20): collect_phrase_matches(), du_lieu_phrases_invariant(), en_phrase_rows(), khong_du_doan_qua_dong_moi(), loop2_next_phrase_personal_stack_words(), loop2_prefix_index_exact_parity(), may_end_two_word_phrase(), next_phrase_matches_impl() (+12 more)

### Community 212 - "ipc_server.rs"
Cohesion: 0.14
Nodes (27): broadcast_reaches_subscriber(), crash_counter_increments_atomically(), create_retry_delay(), e172_connected_client_session_matches_self(), e172_stalled_subscriber_does_not_block_shutdown_to_healthy_peer(), e172_stop_wakes_create_retry_immediately(), event_wait_client_close_releases_handler(), event_wait_closes_stalled_and_oversized_frames() (+19 more)

### Community 213 - "e2e-assist-p6.ps1"
Cohesion: 0.31
Nodes (6): Get-ViEnabled(), Norm(), NP-Case(), Report(), Set-ViEnabled(), W-Case()

### Community 214 - "e2e_fcitx5.c"
Cohesion: 0.13
Nodes (27): app_handles(), check(), clear(), ctrl_current_im(), ctrl_set_current_im(), ctrl_shift_tap(), ctrl_tap(), die_dbus() (+19 more)

### Community 215 - "_"
Cohesion: 0.05
Nodes (54): _, audit108_d_khay_khong_con_che_do_luoi_nhe(), BROWSER_COLS, BROWSER_FOOTER_H, BROWSER_HEIGHT, BROWSER_ROWS, BROWSER_WIDTH, CATEGORY_TABS (+46 more)

### Community 216 - "key_event.rs"
Cohesion: 0.10
Nodes (37): is_modifier_vk(), active_modifiers(), chromium_enter_defer(), clears_assist_undo(), compartment_i32(), context_blocks_typing(), defer_to_key_down(), deferred_key_disposition() (+29 more)

### Community 217 - "chords.rs"
Cohesion: 0.08
Nodes (33): all_symbol_chords_three_modes(), altgr_chord(), altgr_layer_full(), armed(), double_leader_literal(), dream_rsi_delta(), dream_rsi_delta_counts(), emit() (+25 more)

### Community 218 - "client.rs"
Cohesion: 0.08
Nodes (20): state_file_parsing_matches_tray_schema(), ASSIST_APP_ID, backoff_doubles_to_cap_and_resets(), ClientEffect, DEFAULT_BACKOFF_INITIAL_MS, DEFAULT_BACKOFF_MAX_MS, frame_buffer_handles_short_reads_coalesced_frames_and_oversize(), FrameBuffer (+12 more)

### Community 219 - "ImRequest"
Cohesion: 0.09
Nodes (20): Applier, ImRequest, CaretLeft, Commit, CommitString, DeleteSurrounding, EmojiOpenBrowser, ForwardKey (+12 more)

### Community 221 - "src/emoji.rs"
Cohesion: 0.16
Nodes (23): ANCHOR_CACHE_MS, CATEGORY_COUNT, e6e_browser_toan_nhom_khong_cat_36_va_dieu_huong_10_cot(), INLINE_EMOJI_MAX, INLINE_MAX, INLINE_MORE_GLYPH, opened(), QUERY_MAX_CHARS (+15 more)

### Community 222 - "P4-0 — MASTER PLAN: Trợ lý ngữ pháp tiếng Việt (Assist) cho TextVN"
Cohesion: 0.06
Nodes (31): 0. Tóm tắt điều hành, 10. Rủi ro & giảm thiểu (cập nhật sau vòng 3–5), 11.1 Vòng 2 — "Nhất quán & Sẵn sàng" (đã xong ở v1), 11.2 Vòng 3–5 — review chuyên sâu (2026-10-20, 3 lượt: SA/QA → Audit → PO/BA/Design), 11.3 Vòng 6 — CROSS-REVIEW (agent B, 2026-10-20) + phản hồi agent A, 11.4 Vòng 7–9 — review **sau khi implement P4-1** (2026-10-20), 11.5 Kết luận các lượt review, 11.6 Vòng 8–10 — review **sau khi làm 4 spike** (2026-10-20) → `P4-3-SPIKES.md` (+23 more)

### Community 223 - "English"
Cohesion: 0.17
Nodes (11): 1. Summary of Changes, 1. Tổng quan thay đổi, 2. Kiểm chứng & Bất biến, 2. Verification & Invariants, 3. Post-Comparison Bug Fix (during SF-1f), 3. Sửa bổ sung sau đối chiếu chéo (SF-1f), 4. Giới hạn phạm vi, 4. Scope Limits (+3 more)

### Community 224 - "IpcMessage"
Cohesion: 0.05
Nodes (35): AssistReportIssue, .json, Frame, frame, needMore, violation, IpcMessage, assistReport (+27 more)

### Community 225 - ".new"
Cohesion: 0.11
Nodes (16): contains_giua_cua_so_khong_reset_bo_dem(), en_us_neu_may_co_thi_provider_hoat_dong(), Job, MacSpellChecker, phuong_thuc_tat_ca_fail_open_khong_panic(), spawn_worker(), store_support(), suggest_bi_cap_so_lan_goi() (+8 more)

### Community 226 - "ThreadState"
Cohesion: 0.10
Nodes (4): config_file_path(), ThreadState, AppDb, AssistAutoFix

### Community 227 - "duplicate_word.rs"
Cohesion: 0.06
Nodes (20): bat_lap_tu_thuong(), cau_mix_whitelist_theo_tu(), check(), EN_INTENTIONAL_REPEATS, INTENTIONAL_REPEATS, is_aabb(), is_compound_then_modal(), PRONOUN_CAP_FIRE (+12 more)

### Community 228 - "HelpWindowTests"
Cohesion: 0.16
Nodes (7): AppInfo, .aboutMessage, .aboutTitle, HelpWindowTests, EN, UI-HELP-2 — Cửa sổ Hướng dẫn rộng thay vì cao + tài liệu toàn bộ emoji / Wider help window + full emoji guide, VI

### Community 229 - "foreground.rs"
Cohesion: 0.13
Nodes (8): app_id_from_image_path(), app_of_window(), ForegroundTracker, is_shell_window_class(), LAST_APP, on_foreground(), remember(), SHELL_CLASSES

### Community 230 - "gtk_compat.h"
Cohesion: 0.11
Nodes (39): tvg_add_css_class(), tvg_add_escape_closes(), tvg_box_append(), tvg_box_append_expand(), tvg_button_set_child(), tvg_check_new(), tvg_destroy_swapped(), tvg_dropdown_connect() (+31 more)

### Community 231 - "Engine"
Cohesion: 0.06
Nodes (14): appended_part(), chars_on_stack(), ContextPrefixPlan, EmoticonSuggest, EnCompletePlan, Engine, fnv1a_chars(), GhostSource (+6 more)

### Community 232 - "gen_predict_confidence.rs"
Cohesion: 0.13
Nodes (22): BucketStat, build_dev_sentences(), DEV_EN_PATH, DEV_VI_PATH, DevSentence, eval_threshold(), eval_threshold_with_breakdown(), EvalStats (+14 more)

### Community 233 - "string"
Cohesion: 0.05
Nodes (37): lc_detect_active_framework(), lc_env_check(), get_time_ms(), lc_classify_field(), lc_field_detect(), lc_is_terminal_app(), ensure_parent_dirs(), lc_log_close() (+29 more)

### Community 234 - "ViState"
Cohesion: 0.06
Nodes (16): UiFmtTests, ViState, ViStateStore, AssistIpcTests, ViStateAndHotkeyTests, TranscodeSelectionTests, Bất biến mỗi target assert (không chỉ "không panic"), Chạy (+8 more)

### Community 235 - "P4-8 — Baseline chất lượng engine `assist` (đo được) + công cụ `assist score`"
Cohesion: 0.17
Nodes (12): 1. Công cụ đo: `textvn-cli assist score --corpus <dir>`, 2.1 Vòng 2 (2026-10-21) — đo trên **văn bản thật** (đóng F80), 2.3 Vong 4 (2026-10-21) - do tren **1.500 cau that** (Tatoeba) -> 4 loi engine that, 2.4 Tu dien FST (hunspell-vi) — ket qua tra cuy (P4-4 AS-040/AS-041), 2. Kết quả đo (2026-10-21), 3. Văn bản sạch dùng để đo FPR — `corpus/assist/vi_clean_synthetic.ass`, 4.1 Finding vòng 2 (SA/QA) — phát hiện nhờ đo trên văn bản thật, 4.2 Finding vòng 3 (SA/QA) (+4 more)

### Community 236 - "Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor"
Cohesion: 0.22
Nodes (9): 0. Nguyên tắc (đã xác minh qua 3 lần phát hành), 0b. Một lần là xong (G23 — chủ repo 2026-11-27: "sửa 1 lần, giải quyết lỗi cho tất cả, không re-work"), A0. `cargo xtask preflight` — BẮT BUỘC exit 0 (thay cho chạy tay từng lệnh), Bằng chứng quy trình chạy thành công, Bộ docs của một bản phát hành — chú thích từng file, Checklist A — máy local (TRƯỚC khi commit/tag), Checklist B — repo/CI (SAU khi local xanh), Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor (+1 more)

### Community 237 - "properties"
Cohesion: 0.22
Nodes (9): properties, $comment, default, enum, $comment, default, enum, auto_fix (+1 more)

### Community 238 - "IpcServer"
Cohesion: 0.10
Nodes (8): IpcServer, AssistMessageOutcome, assistReport, toggleAssist, violation, IpcServerDelegate, (A) macOS app / IMK / packaging / CI — `F3-*`, B8. [TRUNG] `IpcServer.appStates` tăng vô hạn qua ToggleViEn app_id tuỳ ý

### Community 239 - "keymap_mac.rs"
Cohesion: 0.20
Nodes (3): MAC_KEY_COUNT, mac_to_canonical(), modifier_dung_vk_is_modifier_nhan_duoc()

### Community 240 - "linux_tools.rs"
Cohesion: 0.18
Nodes (17): check_elf_abi(), check_ibus_component(), child_text(), component_duong_dan_dac_biet(), descendant_first(), e67_check_elf_abi_accepts_glibc_228_and_blocks_newer_or_execstack(), ElfAbiInfo, format_ver_tuple() (+9 more)

### Community 241 - "windows-tsf/src/ghost.rs"
Cohesion: 0.08
Nodes (11): CLASS_NAME, COLOR_GHOST, COLOR_KEY, ghost_font(), ghost_wnd_proc(), GhostText, MAX_GHOST_CHARS, measure() (+3 more)

### Community 242 - "en_office.rs"
Cohesion: 0.17
Nodes (16): add(), add_filters_non_word_keys(), base_w(), body_matches_committed_tsv(), build_rows(), is_lowercased_word(), MAX_PRED, max_pred_filter() (+8 more)

### Community 243 - "Báo cáo dựng & kiểm thử — TextVN"
Cohesion: 0.02
Nodes (93): 1. Gói phát hành, 3. Lỗi tìm ra nhờ kiểm thử thật (đã sửa trong bản này), 4. Phạm vi chưa kiểm tự động, 5. Hiệu năng, 6. Tái lập, Báo cáo dựng & kiểm thử — TextVN, Bản 0.2.100 — `textvn-session` điều khiển MẶC ĐỊNH trên cả 3 OS: Windows TSF (SF-17c) · session giữ mô hình chữ trước caret (SF-22) · Trợ lý trên Wayland (E124) · E123 (2026-11-30), Bản 0.2.101 — 0 cấp phát khi gõ (LOOP-5/5b/5c) · Trợ lý/khay đúng trên Linux (E125) + Wayland (E126/WL-2) · Linux bỏ mã gõ cũ (SF-23a-1) · E127 (2026-11-30) (+85 more)

### Community 244 - "string"
Cohesion: 0.04
Nodes (45): lc_assist_expected_document_tail(), lc_text_ends_with(), utf8_last_char_len(), lc_log(), lc_utf32_to_utf8(), main(), test_ends_with(), test_expected_tail_committed() (+37 more)

### Community 245 - "regression_index.rs"
Cohesion: 0.10
Nodes (31): check(), check_ref(), cli(), collect_codes(), collect_tests(), data_lines(), discover(), e88_bootstrap_chi_dem_file_git_tracked() (+23 more)

### Community 246 - "EmojiPickerModel"
Cohesion: 0.04
Nodes (38): EmojiPickerCore, EmojiPickerKey, backspace, char, down, enter, escape, left (+30 more)

### Community 247 - "ime_conflict_1000.rs"
Cohesion: 0.14
Nodes (16): caps_toggle_step(), e48_classify_origin_and_keyboard_state_truth_table(), keyboard_state_for(), vk_to_unicode(), b300_engine_pass_mapping(), build_plain_matrix(), build_sequences(), c200_inject_shape() (+8 more)

### Community 248 - "options_from_config"
Cohesion: 0.11
Nodes (17): assist_idle2_am_go_cham_hoac_chua_du_mau_giu_1_giay(), assist_idle2_duong_go_nhanh_doi_nua_giay(), session(), type_with_gap(), e124_adapter_khong_dung_session_tach_doi_engine_va_tro_ly(), e124_with_config_bat_tro_ly_mode2_nhu_wayland(), MODE2, rs_files() (+9 more)

### Community 249 - "emoji_inline_pnb.rs"
Cohesion: 0.28
Nodes (18): am_esc_dismiss_va_enter_khong_query_khong_nuot(), am_inline_suggest_false_khong_show(), am_khong_show_o_secure_terminal_va_cac_rao(), am_review6a_enter_chi_chap_nhan_khi_dieu_huong_tab_khi_co_query(), am_review6a_hien_bang_picker_chen_dung_glyph(), bien_xoay_vong_backspace_xoa_dau_phay_hide(), CFG_OFF, CFG_ON (+10 more)

### Community 250 - "smoke-imk.sh"
Cohesion: 0.48
Nodes (5): clear_doc(), read_doc(), say(), smoke-imk.sh script, type_keys()

### Community 251 - "templates.rs"
Cohesion: 0.14
Nodes (19): bmat_pmat_env_names(), cell(), count_utf32(), cursor_never_exceeds_length(), det_must_be_square(), generate(), hpt_and_cases(), in_bounds() (+11 more)

### Community 252 - "Kế hoạch ký số (code signing) — TextVN"
Cohesion: 0.20
Nodes (10): 1. So sánh các đường chính thống (cập nhật 2026-10-02), 2. Lộ trình đề xuất — SignPath Foundation, 3. Smart App Control / SmartScreen — kỳ vọng thực tế, 4. Việc đã wire trong repo, Bước 1 — Nộp đơn (làm một lần, maintainer tự làm), Bước 2 — Tạo project + artifact configuration trên SignPath.io, Bước 3 — Bật ký trong GitHub Actions (đã nối sẵn — chỉ cần đặt secret), Bước 4 — Khi đã có cert riêng (Certum/SSL.com, tương lai) (+2 more)

### Community 253 - "vn_confusions.rs"
Cohesion: 0.18
Nodes (12): adjacent_next_word(), adjacent_prev_word(), check(), ConfusionClass, ConfusionRule, DenyAllDict, MIN_SCORE_MARGIN, r_next() (+4 more)

### Community 254 - "hotkey.rs"
Cohesion: 0.14
Nodes (15): CTRL_SHIFT, current(), free_ctrl_shift(), freed_configuration_leaves_other_hotkeys_alone(), hk(), language_hotkey_on_ctrl_shift_is_freed_too(), NOT_ASSIGNED, read() (+7 more)

### Community 255 - "test-typing.ps1"
Cohesion: 0.36
Nodes (4): Check(), Clear-Verified(), Codes(), Norm()

### Community 256 - "env-mac — Môi trường build macOS (MAC-001)"
Cohesion: 0.40
Nodes (4): Acceptance MAC-001, env-mac — Môi trường build macOS (MAC-001), Lệnh kiểm nhanh, Yêu cầu

### Community 257 - "MathContextFsm"
Cohesion: 0.13
Nodes (8): enter_exit_math(), escaped_block_paren_and_text_spans(), feed_dollar_toggles(), is_math_env_name(), MathContextFsm, MAX_STACK, SpanKind, TAIL_CAP

### Community 258 - "Bảng điều khiển TextVN — đặc tả UI thống nhất (Windows + Linux + macOS)"
Cohesion: 0.13
Nodes (15): 1. Bố cục, 2. Tuỳ chọn ↔ khoá cấu hình, 3. Hành vi chung, 4.1 Tab Gõ tắt, 4.2 Tab Từ điển EN (cả 3 nền tảng, 0.2.13+), 4. Cửa sổ "Gõ tắt & Từ điển" (UI-MERGE: 2 tab — tab 0 "Gõ tắt", tab 1 "Từ điển EN"; nhãn nút/tab từ `data/ui/strings.toml` qua `cargo xtask gen-ui` cho cả 3 OS), 5. Emoji — bảng đầy đủ + bảng gợi ý `:` (QA-106), 6. Nhận diện EN/VI (không có UI riêng — hành vi engine) (+7 more)

### Community 259 - "RejectionTable"
Cohesion: 0.10
Nodes (21): absorb_persisted_adds_missing_without_overwriting_or_dirty(), cap_evicts_lowest_penalty_and_g8_sanitizes(), DECAY_INTERVAL_TICKS, dirty_snapshot_only_for_persistable_changes(), explicit_reject_suppresses_immediately_and_forgive_clears(), EXPLICIT_REJECT_WEIGHT, fold_decay(), from_persisted_empty_or_roundtrip() (+13 more)

### Community 260 - "CodingKeys"
Cohesion: 0.07
Nodes (23): CodingKeys, accepts, chars_saved, corrections, count, decided, emojiInline, enabled (+15 more)

### Community 262 - "text_prediction.rs"
Cohesion: 0.16
Nodes (25): apply_outcome(), engine_with_predict(), key_ctrl_space(), key_for_char(), predict_engine(), press_key(), r2_120_khong_du_doan_qua_dong_moi(), r2_121_ctrl_space_khi_tat_tieng_viet_khong_ghi_cach_ao() (+17 more)

### Community 263 - "4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)"
Cohesion: 0.15
Nodes (13): 4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements), 4.4. Core Engine, FFI ABI, Restore English & Data, 4.5. CI/CD, Supply Chain, VirusTotal & Microsoft Store Validation, 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT), Phát hiện C-01: Hiệu năng quét từ điển `restore_en.rs`, Phát hiện C-02: Dung lượng tập từ vựng còn quá nhỏ, Phát hiện CI-01: Script ký số chưa được gắn vào quy trình Release, Phát hiện CI-02: Đóng gói Inno Setup Silent bỏ qua đăng ký TSF (+5 more)

### Community 264 - "verify_full"
Cohesion: 0.21
Nodes (14): asset_size(), find(), mini_manifest(), MsixArchive, parse_xml(), png_size(), resolve_ns(), split_qname() (+6 more)

### Community 265 - "e2e-desktop.sh"
Cohesion: 0.16
Nodes (32): assist_case(), assist_log(), ctrl_hold_case(), drive_check(), fail(), gnome_session(), gnome_wl_session(), HOME (+24 more)

### Community 266 - "mem-check.sh"
Cohesion: 0.83
Nodes (3): cpu_pct(), rss_mb(), mem-check.sh script

### Community 267 - "soak.sh"
Cohesion: 0.83
Nodes (3): pid_of(), rss_kb(), soak.sh script

### Community 268 - "derive"
Cohesion: 0.14
Nodes (28): check_report_fields(), Claim, claim_is_exclusive_until_report_is_overdue(), derive(), e(), e109_reservations_of_taken_over_or_released_task_stay_dead(), e95_missing_deps_needs_release_done(), epoch_of() (+20 more)

### Community 270 - "default"
Cohesion: 0.18
Nodes (11): additionalProperties, $comment, default, type, auto_fix, language, max_sentence_chars, mode (+3 more)

### Community 271 - "release.yml"
Cohesion: 0.14
Nodes (16): env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, name, build_swift(), build-macos.sh script, textvn_uni_archs_of(), textvn_uni_have_both_archs() (+8 more)

### Community 272 - "P2-REVIEW-LOG — Phần 2 (macOS)"
Cohesion: 0.07
Nodes (23): KeyMapMacTests, (B) Windows / xtask / Linux — `R3-*`, Code Review Round 1 — Đúng & Đủ (Mã nguồn macOS App & Packaging), Code Review Round 2 — Nhất quán & Sẵn sàng (Kiểm thử, Autostart S5 & Residue S9), Code Review Round 4 — Nhất quán & Sẵn sàng (Toàn vẹn ABI, ARM64 Memory Alignment, Quality Gate), Kiểm chứng sau fix (Review 2 cuối), Kiểm chứng vòng 10 (host Windows, trước commit), Kết quả kiểm tra sau fix (+15 more)

### Community 274 - "toggle.rs"
Cohesion: 0.05
Nodes (30): claim_debounced(), CTRL_TAP_MAX_MS, is_ctrl_vk(), is_modifier_vk(), is_shift_vk(), is_toggle_chord(), MOD_ALT, MOD_CAPS (+22 more)

### Community 277 - "ci-aur.yml"
Cohesion: 0.07
Nodes (26): env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, jobs, makepkg, container, runs-on, steps (+18 more)

### Community 278 - "check_file.rs"
Cohesion: 0.14
Nodes (17): check_text(), check_text_pnb(), cmd_check_file(), FileOutcome, Clean, Error, Fixed, SuggestionsOnly (+9 more)

### Community 279 - "trace_diff.rs"
Cohesion: 0.11
Nodes (35): ALLOWED_MD, AllowedRule, check_linux_session_freshness(), check_mac_session_freshness(), check_replay_freshness(), check_rule_values(), check_tsf_freshness(), collect_relative_jsonl() (+27 more)

### Community 281 - "Dictionary"
Cohesion: 0.08
Nodes (9): BilingualDict, BilingualDict<V, E>, BridgeDict<F>, Budgeted<'_, D>, Dictionary, FallbackDict<P, F>, is_vietnamese_word_hint(), StubDict (+1 more)

### Community 286 - "on_timer"
Cohesion: 0.10
Nodes (20): on_timer(), Còn lại, E112 — kiểm câu lúc dừng gõ: một loại kiểm cho 3 OS, E112 — the idle sentence check: one check kind for 3 OSes, EN, Fcitx5 e2e gõ thật (`xfce-x11-fcitx5`) + E115, Fcitx5 real-typing e2e (`xfce-x11-fcitx5`) + E115, Item 2 — Ctrl+Space while the last word is composing (R2-131 + R2-165 + R2-135) (+12 more)

### Community 287 - "WinSpell"
Cohesion: 0.19
Nodes (7): Job, Lang, millis_now(), os_contains(), os_suggest(), provider_init_khong_panic_va_nhat_quan(), WinSpell

### Community 289 - "macro.rs"
Cohesion: 0.15
Nodes (12): Emoji, emoji_glyph_is_multi_char(), apply_macro_case(), def(), emoji_tail_matches(), eq_ignore_case(), find(), macro_tail_matches() (+4 more)

### Community 290 - "compose_abi.rs"
Cohesion: 0.09
Nodes (24): call(), IME_CKEY_ALTGR, IME_CKEY_BACKSPACE, IME_CKEY_CHAR, IME_CKEY_CTRL_SPACE, IME_CKEY_ENTER, IME_CKEY_ESCAPE, IME_CKEY_OTHER (+16 more)

### Community 292 - "r2_173_prediction_chain.rs"
Cohesion: 0.14
Nodes (30): Analysis (DEV set `corpus/dev/`, checked against the EVAL set `corpus/eval/`), Bug caught while working (fixed before the commit), Changes (`core/src/lib.rs`, `core/src/post/predict.rs`), EN, Kiểm thử, Lỗi bắt được trong lúc làm (đã sửa trước commit), Numbers (`textvn-bench dream-rsi`, dev machine, same build), Owner's decisions (2026-11-29, AskUserQuestion) (+22 more)

### Community 294 - "fs"
Cohesion: 0.09
Nodes (11): find_rc_exe(), main(), find_rc_exe(), main(), emit_build_identity(), find_rc_exe(), main(), find_rc_exe() (+3 more)

### Community 295 - "check_version_sync.rs"
Cohesion: 0.19
Nodes (11): check_site(), debian_entries_without_trailer(), extract(), PLIST_KEY, repo_hien_tai_dong_bo(), run(), Site, SITES (+3 more)

### Community 296 - "gen_emoji.rs"
Cohesion: 0.14
Nodes (23): ALIAS_KW, category_of(), EXTRA, first_keyword_slug(), fit_words(), fold(), gen_catalog(), gen_emoticons() (+15 more)

### Community 297 - "Canvas"
Cohesion: 0.16
Nodes (9): bbox(), box_blur_1d(), Canvas, downsample2_chinh_xac_alpha_thap(), ellipse_coverage(), paste_with_mask_doc_kenh_alpha_va_khong_panic_lech_chieu_cao(), png_roundtrip_markers_and_pixels(), rounded_rect_coverage() (+1 more)

### Community 298 - "P4-6 — Handoff AS-021 (FFI) + AS-022 (trigger): bản đồ & recipe để thi công"
Cohesion: 0.13
Nodes (14): 0. Chuỗi phụ thuộc (đã xong / sắp làm), 1.1 API công khai (đề xuất, khớp D23/D27/D29), 1.2 Quy tắc bắt buộc, 1.3 Chỗ sẽ sửa (đã đọc trong repo), 1.4 Kiểm chứng, 1. AS-021 — FFI `ime_assist_*` (C-ABI), 2.1 Luồng, 2.2 Quy tắc hành vi (D11 + D12) (+6 more)

### Community 299 - "properties"
Cohesion: 0.15
Nodes (13): properties, $comment, default, type, hide_on_auto_fix, show_on_comma, show_on_sentence_end, $comment (+5 more)

### Community 300 - "Strategy"
Cohesion: 0.19
Nodes (14): downgrade(), downgrade_without_cap(), inp(), resolve(), ResolveInput, secure_field_role_passthrough(), secure_role_beats_hint_and_presets_without_secure_flag(), step1_secure_beats_everything() (+6 more)

### Community 301 - "KeyKind"
Cohesion: 0.10
Nodes (9): BoundaryPolicy, Composer, CompositionPlan, EngineStep, KeyKind, plan_key_into(), PlanMeta, text_after() (+1 more)

### Community 302 - "EmojiPicker"
Cohesion: 0.11
Nodes (7): outcome_code(), EmojiMru, EmojiPicker, EmojiSource, opened_custom(), PickerOutcome, textvn_core::Engine

### Community 303 - ".new"
Cohesion: 0.11
Nodes (8): ComApartment, replacement_of(), suggest_bi_cap_so_lan_goi(), suggest_chua_check_thi_khong_goi(), suggest_het_ngan_sach_thoi_gian(), SuggestBudget, tag_khong_hop_le_thi_khong_co_tu_dien(), WindowsSpellChecker

### Community 304 - "tsf-min/src/lib.rs"
Cohesion: 0.06
Nodes (24): ClassFactory, ClassFactory_Impl, CLSID_TEXTVN_TIP, CompSink, DllCanUnloadNow(), DllGetClassObject(), EditSession, EditSession_Impl (+16 more)

### Community 305 - ".new"
Cohesion: 0.15
Nodes (4): TextVNDisplayAttributeInfo, TextVNDisplayAttributeProvider, TextVNDisplayAttributeProvider_Impl, TextVNEnumDisplayAttributeInfo

### Community 306 - "Nộp TextVN lên Microsoft Store (bản cài .exe — silent install)"
Cohesion: 0.08
Nodes (24): Nộp TextVN lên Microsoft Store — gói MSIX, 0. Checklist S — BẮT BUỘC 100% trước khi nộp (không bỏ bước nào), 1. Điền form Partner Center — từng ô một, 1a-bis. Trạng thái kỳ vọng của "Package validation", 1a. "Provide any switches required for silent installation…", 1a-ter. Lịch sử 7 vòng + kế hoạch nộp có thứ tự, 1b. "Installer runs in silent mode but does not require switches", 1c. "Select the languages that your application supports" (+16 more)

### Community 307 - "verify-store-package.sh"
Cohesion: 0.60
Nodes (4): die(), GNUPGHOME, verify-store-package.sh script, valid_sig()

### Community 308 - "Ref"
Cohesion: 0.06
Nodes (9): ASSIST_KEYS, current_exe_name(), run_guarded(), Tip, Tip_Impl, TipInner, TOGGLE_KEY, CompSink_Impl (+1 more)

### Community 309 - "windows-tsf/src/replay.rs"
Cohesion: 0.11
Nodes (26): CHROMIUM_ENTER_DELAY_MS, CLASS_NAME, DeferredReplay, deliver(), deliver_enter_pair(), e175_replay_lparam_bits(), flush_delayed_enter(), HOPS (+18 more)

### Community 310 - "e50_unikey_restore.rs"
Cohesion: 0.17
Nodes (19): assert_matrix(), e50_after_restore_skip_further_restore(), e50_daat_space_no_duplicate(), e50_dat_space_no_duplicate(), e50_unikey_task_space_no_restore(), e60_ambiguous_vn_preserved_and_space_complete_guard(), e60_contrast_double_letters_and_triple_undo(), e60_freq3000_unikey_undo_sweep() (+11 more)

### Community 311 - "read_msix_bytes"
Cohesion: 0.18
Nodes (16): crc32(), arm_w1_pe_machine_doc_dung_kien_truc(), arm_w6_msixbundle_x64_arm64(), build_synthetic_pe(), build_zip(), fake_msix_archive(), fake_msix_zip_bytes(), fake_pe() (+8 more)

### Community 312 - "deny-daily.yml"
Cohesion: 0.10
Nodes (20): name, runs-on, steps, timeout-minutes, env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, jobs (+12 more)

### Community 313 - "Foundation"
Cohesion: 0.08
Nodes (16): GhostPolicy, LayoutCache, .current, TapMarker, AppKit, Carbon.HIToolbox, Cocoa, CoreBridge (+8 more)

### Community 315 - "plan_key_with"
Cohesion: 0.27
Nodes (17): plan_key_with(), backspace_shrinks_and_ends_when_empty(), BOTH, chars(), ctrl_space_pass_never_keeps_composition_r2_121(), delete_beyond_composition_becomes_delete_before(), enter_tab_return_real_key_without_newline_b2(), linux_overflow_commits_and_resets_c5() (+9 more)

### Community 316 - "4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT)"
Cohesion: 0.13
Nodes (15): 4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements), 4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging), 4.4. Core Engine, FFI ABI, Restore English & Data, 4.5. CI/CD, Supply Chain, VirusTotal & Microsoft Store Validation, 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT), Phát hiện C-01: Hiệu năng quét từ điển `restore_en.rs`, Phát hiện C-02: Dung lượng tập từ vựng còn quá nhỏ, Phát hiện CI-01: Script ký số chưa được gắn vào quy trình Release (+7 more)

### Community 317 - "emoji_catalog.rs"
Cohesion: 0.08
Nodes (29): apply_context_boost(), CAT_ACTIVITIES, CAT_FOOD, CAT_GESTURES, CAT_NATURE, CAT_RECENT, CAT_SMILEYS, CAT_SYMBOLS (+21 more)

### Community 318 - "ConfigWriteChangesTests"
Cohesion: 0.15
Nodes (9): DiagSummary, ConfigWriteChangesTests, DiagSummaryTests, AUDIT-110 — rà soát cuốn chiếu trước bản cuối 0.2.110, EN, Phát hiện và xử lý, Review G29 (tự review, 9 nhóm), Yêu cầu (chủ repo, 2026-12-05) (+1 more)

### Community 319 - "drive.rs"
Cohesion: 0.11
Nodes (24): Applied, chars(), ctrl_shift(), down(), Drive, e106_idle_default_matches_config_and_ui(), e130_drain_sau_cau_hoc_lai_tu_dau(), e130_o_mat_khau_khong_hoc_g8() (+16 more)

### Community 320 - "settings_model.c"
Cohesion: 0.10
Nodes (48): edit_bool(), edit_reset(), edit_str(), edit_u32(), get_bool(), get_index(), get_u32(), patch_file() (+40 more)

### Community 321 - "src/style_merge.rs"
Cohesion: 0.20
Nodes (9): e101_so_do_dang_gom_thuoc_tung_svc_va_xoa_hoc_bo_ca_phan_chua_ghi(), merge_at(), merge_from_json(), rsi5_rejections_only_drain_persists_and_clears(), RSI_FLUSH_EVERY, RSI_ONLY, rsi_only_duoc_gom_khong_reload_va_ghi_kem_khi_co_tu_hoc(), svc() (+1 more)

### Community 322 - "run_tray_app"
Cohesion: 0.14
Nodes (13): add_tray_icon(), APP_INSTANCE, copy_to_wide_buf(), run_cli_hidden(), spawn_activate_profile(), spawn_remember_active_profile(), spawn_restore_profile(), tray_ll_keyboard_proc() (+5 more)

### Community 323 - "dual_mode_matrix.rs"
Cohesion: 0.18
Nodes (24): boundary_expect(), BS, CASES, count_case(), en_common_corpus(), en_freq_corpus(), ESC, gate_total_case_count_at_least_1000() (+16 more)

### Community 324 - "Problem"
Cohesion: 0.04
Nodes (43): MacroRules, Problem, .code, emptyExpansion, emptyTrigger, expansionTooLong, .message, triggerHasSpace (+35 more)

### Community 325 - "config/src/sandbox.rs"
Cohesion: 0.17
Nodes (12): parse_style_rsi_delta(), full_config(), rsi_only_drops_words_and_caps_counters(), sandbox_config_json(), sandbox_copy_keeps_typing_options_and_learning_switch(), sandbox_copy_never_contains_user_content(), SANDBOX_KEEP_KEYS, SANDBOX_RSI_DELTA_CAP (+4 more)

### Community 326 - "loop5d_alloc.rs"
Cohesion: 0.16
Nodes (15): CountingAlloc, GLOBAL_ALLOC, Guard, loop5d_event_into_parity_and_pool_bounds(), loop5d_linux_and_tsf_steady_zero_allocs(), loop5d_noi_cap_phat(), loop5d_so_do_hien_tai(), measure() (+7 more)

### Community 327 - "read_selection"
Cohesion: 0.37
Nodes (14): class_name(), edit_selection(), edit_text_before_caret(), is_edit_family(), post(), read_selection(), reconvert_selection(), richedit_selection() (+6 more)

### Community 328 - "P0-6 — Solution spec: `textvn-session` (một nghiệp vụ cho 3 OS) + build ARM"
Cohesion: 0.11
Nodes (18): 0. Thuật ngữ, 10. An toàn & riêng tư, 11. Việc chưa chốt (ghi ADR khi chốt), 1. Mục tiêu đo được, 2. Kiến trúc, 3. Mô hình dữ liệu (Rust), 4. C ABI (`ffi/`, header `ffi/include/textvn_ffi.h`), 5. Đặc tả từng khối (nguồn hiện tại → hợp nhất → luật phải giữ) (+10 more)

### Community 329 - "viqr.rs"
Cohesion: 0.15
Nodes (7): fold(), fold_impl(), fold_into(), fold_steps(), marker_mark_index(), marker_to_tone(), n()

### Community 330 - "username_identity_1000.rs"
Cohesion: 0.22
Nodes (15): a1000_builder_deterministic_va_id_stable(), a1000_username_giu_nguyen_byte_identical(), apply_outcome(), build_cases(), cap(), Case, dd(), Expect (+7 more)

### Community 331 - "AppSpellProvider"
Cohesion: 0.06
Nodes (29): lc_is_selection_check_hotkey(), appSpellContainsCallback(), AppSpellProvider, appSpellSuggestCallback(), DocumentCheckEngine, DocumentCheckOutcome, clean, failed (+21 more)

### Community 332 - "P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới"
Cohesion: 0.14
Nodes (13): 0. Thứ tự (luật của tài liệu này), 1. Review tính năng hiện tại — đo được gì, yếu ở đâu, 2. Cải tiến tính năng hiện có (sau plan cũ), 3. Tính năng mới, 4. Thẻ thực thi (nhận qua `cargo board claim`, báo cáo G25), ASSIST-1 · Trợ lý recall 83,7 % ⇒ 98,0 % (mục tiêu ≥ 90 %), FP vẫn 0 (DONE), EMOJI · Emoji thông minh ngay khi gõ — không cần mở bảng (chủ repo 2026-12-01), P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới (+5 more)

### Community 333 - "ime_instance_new"
Cohesion: 0.17
Nodes (15): bench_field_switch_resolve(), bench_parse_config(), bench_resolve(), bench_session_event(), best_of(), best_of_giu_vong_nhanh_nhat(), best_of_per_quantile(), best_of_per_quantile_lay_min_tung_phan_vi() (+7 more)

### Community 334 - "Hướng dẫn sử dụng TextVN"
Cohesion: 0.11
Nodes (19): 10. Tiện ích văn phòng, 11. Công thức toán, lý, hoá, 12. Tệp cấu hình, 13. Sự cố thường gặp, 14. Kiểm tra tệp tải về, 1. Cài đặt, 2. Bật và tắt tiếng Việt, 3. Kiểu gõ (+11 more)

### Community 335 - "OwnerRule"
Cohesion: 0.24
Nodes (5): EngineOwner, imk, tap, OwnerRule, OwnerRuleTests

### Community 336 - "tests/xkb.rs"
Cohesion: 0.18
Nodes (5): EN, SF-12 — Ánh xạ phím Linux một nguồn / Linux key mapping from one source, VI, sf12_toolkit_ch_chi_thay_bang_unicode(), xkb_ban_c_ibus_con_dung_cac_nhanh_da_chep()

### Community 337 - "fix.rs"
Cohesion: 0.12
Nodes (12): apply_auto_fixes(), chi_giu_loi_can_sua(), plan_sentence_fix(), select_non_overlapping_fixes(), SentenceFixPlan, sua_khoang_trang(), sua_lap_tu(), test_plan_sentence_fix_lap_tu_fragment() (+4 more)

### Community 338 - "3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft"
Cohesion: 0.18
Nodes (11): 3.4.1. Giải phẫu bản chất chuỗi lỗi (Dependency Chain) trong bộ thẩm định tự động của Microsoft, 3.4.2. Bốn điểm nghẽn cốt lõi (Root Causes) khiến TextVN v0.2.20 tiếp tục bị từ chối, 3.4.3. Thiết kế bài test trên CI mô phỏng đúng 100% kỳ vọng của Microsoft Store, 3.4.4. Kế hoạch hành động dứt điểm để vượt qua Store Validation, 3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft, Gốc rễ 1: Sự ngộ nhận tai hại về HKCU (Per-User) vs HKLM (Per-Machine) trong môi trường tự động của Store, Gốc rễ 2: Lệch chuỗi định danh tuyệt đối (Exact String Mismatch) giữa Partner Center và Registry, Gốc rễ 3: Điểm mù của CI Test Harness hiện tại (`validate-store-package.ps1` & `simulate-store-validation.ps1`) (+3 more)

### Community 339 - "strategy/src/lib.rs"
Cohesion: 0.06
Nodes (23): ActionKind, IME_CAP_FIELD_DETECT, IME_CAP_INJECT_VK, IME_CAP_PREEDIT, IME_CAP_SELECTION, IME_FIELD_ADDRESS_BAR, IME_FIELD_BODY, IME_FIELD_CANDIDATE (+15 more)

### Community 340 - "EngineOptions"
Cohesion: 0.10
Nodes (33): Context, EngineOptions, boundary_expect(), BS, bug2_sentence_start_explicit_shift_textvn_never_folds_or_desyncs(), CASES, CLUSTER_BASES, count_case() (+25 more)

### Community 341 - "trace.rs"
Cohesion: 0.16
Nodes (4): dispatch_accept(), enabled(), event(), sink()

### Community 342 - "default"
Cohesion: 0.13
Nodes (15): corrections, decided, enabled, max_total_bytes, rsi, words, style_profile, accepts (+7 more)

### Community 343 - "rsi"
Cohesion: 0.09
Nodes (23): minimum, type, minimum, type, accepts, chars_saved, keys_typed, sel_fixes (+15 more)

### Community 344 - "TraceTests"
Cohesion: 0.14
Nodes (13): Còn lại, EN, Pha 3a — planner compose MỘT nguồn (TSF + Linux) — XONG trong commit này, Pha 3c-1 — mô hình soạn + phát lệnh trong session; vết TSF sinh bằng session — XONG, Pha 3c-2 — replay Linux chạy session; 58 vết `trace_compose.c` khớp từng byte — XONG, Pha 3d — luật reset R2-171/E78 vào session — XONG, Phase 3a — ONE compose planner (TSF + Linux) — DONE in this commit, Phase 3c-1 — compose model + command emission in the session; TSF traces made by the session — DONE (+5 more)

### Community 345 - "SessionCommand"
Cohesion: 0.18
Nodes (16): COMMA, deferred(), down(), e79_am_doi_o_giua_key_down_va_key_up_khong_ve_chu_co_noi_dung(), e79_am_key_up_phim_khac_khong_ve_khong_mat_luot_hoan(), e79_am_phim_moi_huy_luot_hoan_cu(), e79_bien_hai_luot_hoan_chong_nhau_chi_luot_sau(), e79_bien_key_up_khong_co_luot_hoan() (+8 more)

### Community 346 - "readme_numbers.rs"
Cohesion: 0.42
Nodes (7): comma(), count(), dot(), group(), readme_corpora_numbers_match_data_files(), readme_has_no_stale_dictionary_claims(), root()

### Community 347 - "TextVN — bộ gõ tiếng Việt cho Windows, macOS và Linux"
Cohesion: 0.08
Nodes (24): Bắt đầu trong một phút, Chất lượng đo được, Cài đặt, Các bản gần đây, Công thức toán, lý, hoá, Cấu trúc dự án, Dùng trong doanh nghiệp, Dựng từ mã nguồn (+16 more)

### Community 348 - "sandbox_mirror.rs"
Cohesion: 0.30
Nodes (9): apply_sandbox_dacl(), ensure_dir(), io_err(), mirror_dir(), mirror_dir_dacl_is_protected_and_grants_sandbox_read_only(), mirror_writes_clean_config_and_state(), temp_dir(), write_if_changed() (+1 more)

### Community 349 - "Ký số TextVN — Sigstore, GPG/PGP, OpenSSL và đường lên Microsoft Store"
Cohesion: 0.17
Nodes (12): 1. Đánh giá ba công nghệ — cái nào giải quyết vấn đề nào, 2. Vòng 15 — những gì đã triển khai trong `release.yml`, 3. Khoá ký GPG release (TextVN Release Signing), 4. Authenticode cho Microsoft Store (chưa xong — đang chờ), 4b. macOS — Developer ID + notarization, 5. Quy tắc khóa-tay (đừng lặp), 6.1. Sự cố & Nguyên nhân gốc rễ (Sự cố R6 — 2026-10-11), 6.2. Quy tắc bắt buộc cho mọi release từ v0.2.32 (+4 more)

### Community 350 - "tv_snapshot"
Cohesion: 0.08
Nodes (26): tv_snapshot, allow_macro_when_vi_off, assist_auto_fix, assist_idle_ms, assist_mode, auto_capitalize, auto_restore_english, charset (+18 more)

### Community 351 - "linux-fcitx5/src/engine.h"
Cohesion: 0.31
Nodes (11): is_cont(), lc_edit_batch_active(), lc_edit_batch_commit(), lc_edit_batch_delete(), lc_edit_batch_end(), lc_edit_batch_take(), lc_utf8_char_count(), doc_commit() (+3 more)

### Community 352 - "assist_policy_abi.rs"
Cohesion: 0.09
Nodes (17): should_feed_surrounding_on_key(), IME_ALIVE_APPLY_1, IME_ALIVE_CLOSE, IME_ALIVE_DISMISS, IME_ALIVE_KEEP, IME_ALIVE_RECALL, ime_assist_idle_arms_impl(), ime_assist_undo_key_impl() (+9 more)

### Community 353 - "fs"
Cohesion: 0.18
Nodes (5): add_splits_from(), run(), add_curated(), add_splits_from(), run()

### Community 354 - "Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI"
Cohesion: 0.25
Nodes (7): 1. Microsoft nói chính xác điều gì, 2. Điều này thay đổi nhận định gì, 3. Ba con đường (đối chiếu chi phí / rủi ro / thời gian), 4. Kế hoạch chốt (theo thứ tự ưu tiên — cập nhật 2026-10-09), 5. Hiện trạng kỹ thuật đã sẵn sàng (2026-10-09), 6. Việc cần làm — checklist, Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI

### Community 355 - "BdictDict"
Cohesion: 0.23
Nodes (7): BdictDict, parse_affix_groups(), parse_rep_pairs(), read_cstr(), u16_le(), u32_le(), decode_text()

### Community 357 - "AXSnapshot"
Cohesion: 0.25
Nodes (3): AXSnapshot, FieldRules, FieldRulesTests

### Community 358 - "session/src/ghost.rs"
Cohesion: 0.20
Nodes (12): call(), ime_ghost_label_impl(), ASSIST_VISIBLE, ghost_str(), ghost_text(), ghost_timing(), GhostTiming, preview_label() (+4 more)

### Community 359 - "ime_context"
Cohesion: 0.22
Nodes (9): ime_context, abi_version, app_id, caps, element_name, enabled, field_role, hint (+1 more)

### Community 360 - ".new"
Cohesion: 0.16
Nodes (11): entry_detail_glyph_hop_le_tra_shortcode(), entry_detail_null_glyph_khong_ub_va_tra_ok_rong(), ime_emoji_detail_v1, ime_emoji_entry_detail_impl(), ime_emoji_item_v1, ime_emoji_picker_view_impl(), ime_emoji_view_v1, put_cstr() (+3 more)

### Community 362 - "3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow)"
Cohesion: 0.20
Nodes (9): 1. Tổng quan kiến trúc, 2.1 Không đóng gói tĩnh (No Static Linking), 2.2 Nguồn gốc Upstream, 2. Tuân thủ Giấy phép LGPL (Linux — enchant-2 & libspelling), 3.1 Xử lý cục bộ & Không gửi qua mạng, 3.2 Phạm vi tiến trình (Process Boundaries), 3.3 Quyền kiểm soát & Kill-Switch, 3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow) (+1 more)

### Community 363 - "src/xkb.rs"
Cohesion: 0.18
Nodes (15): BACK, CONTROL, ESCAPE, key(), keysym_to_unicode(), keysym_to_vk_ch(), keysym_to_vk_ch_with(), MENU (+7 more)

### Community 364 - "e57_word_sync_fca.rs"
Cohesion: 0.31
Nodes (8): backspace_pops_word_buf(), backspace_resets_armed_chord(), caret_moved_clears_word(), engine_sticky(), eval_span_keeps_boundary_chars(), failed_eval_does_not_stick(), inline_eval_delete_excludes_closing_eq(), word_is_command_includes_inline_eval()

### Community 365 - "inflate_raw_bounded"
Cohesion: 0.21
Nodes (5): BitReader, BitReader<'a>, fixed_tables(), HuffTable, inflate_raw_bounded()

### Community 366 - "English"
Cohesion: 0.18
Nodes (11): 10. Performance budgets (measured, enforced by benchmarks), 1. Enable / Disable, 2. Layer A — Leader chords (`` ` ``), 3. Layer B — AltGr (opt-in), 4. Vietnamese aliases (type `\name` + Space), 5. Dynamic templates, 6. Inline calculator `=expr=`, 7. Context auto-bypass — Vietnamese stays safe (+3 more)

### Community 367 - "[0.2.84] — 2026-11-22"
Cohesion: 0.40
Nodes (5): [0.2.84] — 2026-11-22, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing

### Community 368 - "en_office_phrases_10k.rs"
Cohesion: 0.13
Nodes (23): bang_van_phong_phu_5_nhom_va_bilingual(), predict_next_phrase_candidates(), predict_prefix_candidates(), test_predict_next_phrase_english(), test_predict_next_phrase_vietnamese(), test_predict_prefix_compounds_vietnamese(), test_predict_prefix_english(), thanh_ngu_du_doan_nua_sau() (+15 more)

### Community 369 - "env"
Cohesion: 0.12
Nodes (17): ALLOW_UNVERIFIED_GIT_SIGNATURE, APPLE_DEVELOPER_ID_APP_P12, APPLE_DEVELOPER_ID_INSTALLER_P12, APPLE_NOTARY_ISSUER_ID, APPLE_NOTARY_KEY, APPLE_NOTARY_KEY_ID, APPLE_SIGNING_P12_PASSWORD, COSIGN_YES (+9 more)

### Community 370 - "app_bridge.rs"
Cohesion: 0.17
Nodes (9): AppCategory, AppFormatKind, AppProfile, best_mode_for_app(), dream_rsi_formula(), dream_rsi_score(), is_protected_shortcut(), resolve_app() (+1 more)

### Community 371 - "P4-11 — ĐO TÀI NGUYÊN ASSIST (F61) — TIP THẬT"
Cohesion: 0.20
Nodes (9): 1. Phương pháp, 2. Môi trường đo, 3.1 RSS ảnh DLL (phần **quy được** cho DLL), 3.2 Toàn tiến trình (giới hạn trên — **không** quy hết cho DLL), 3. Kết quả (2026-10-22), 4. So với budget (`P4-0-MASTER-PLAN.md` D25 · P4-0 §"Perf"), 5. Việc tiếp theo, 6. Dọn dẹp sau đo (đã làm) (+1 more)

### Community 373 - "windowsandmessaging"
Cohesion: 0.13
Nodes (12): EDIT, main(), wndproc(), capture(), center(), crop_to_visible(), dwm_frame_bounds(), print_window() (+4 more)

### Community 374 - "e6_emoticon_pnb.rs"
Cohesion: 0.22
Nodes (23): accept(), apply(), char_key(), e2e_accept_lan_2_tra_none_khong_xoa_nham(), e2e_accept_roi_backspace_thi_mat_goi_y(), e2e_accept_roi_go_tiep_khong_mat_chu(), e2e_accept_thay_bang_glyph_dau(), e2e_accept_theo_so() (+15 more)

### Community 376 - "emoji_inline_click_qa106.rs"
Cohesion: 0.32
Nodes (17): ALL, am_khong_co_bang_thi_click_khong_an_khong_chen(), am_sau_click_phim_ke_khong_hien_lai_bang(), bien_chi_so_ngoai_bang_khong_doi_gi(), CFG_ON, ch_key(), click(), commit_of() (+9 more)

### Community 377 - "Phân phối Linux — kênh, store và auto-update"
Cohesion: 0.10
Nodes (19): 0. Nguyên tắc (khác gì PPA), 1. Lộ trình ba bước, 2. Việc upstream đã chuẩn bị (bằng chứng cho maintainer), Bước A — RFP (nhờ cộng đồng đóng gói) hoặc ITP (tự đóng gói rồi xin sponsor), Bước B — mentors.debian.net upload (kèm ITP), Bước C — Liên hệ Debian Input Method Team (nhanh nhất), Nộp TextVN vào Debian / Ubuntu chính thức (RFP → ITP → Sponsor), 1. Ràng buộc quyết định kênh: TextVN là IME hệ thống (+11 more)

### Community 378 - "textvn-portable.sh"
Cohesion: 0.38
Nodes (10): fcitx5_has_textvn(), restore_fcitx5(), restore_ibus(), restore_manager_environment(), restore_portable_state(), rollback_start(), runtime_get(), runtime_put() (+2 more)

### Community 380 - "os_windows.rs"
Cohesion: 0.12
Nodes (23): cached_support(), collect_issues(), collect_suggestions(), create_checker(), create_factory(), en_us_neu_may_co_thi_provider_hoat_dong(), handle_job(), is_actionable() (+15 more)

### Community 381 - "P3-8 — Đối chiếu lỗi của bộ gõ khác với TextVN Linux (2026-11-26/27)"
Cohesion: 0.12
Nodes (15): 1. Khác biệt kiến trúc quyết định phần lớn kết luận, 2. Lỗi tương tự CÓ ở TextVN — đã sửa trong 0.2.92, 3. KHÔNG xảy ra ở TextVN (đã kiểm bằng mã + test), 4. Khác biệt CHỦ ĐÍCH (chính sách, không sửa), 5. Giới hạn đã biết của nền tảng (ghi vào `docs/TROUBLESHOOTING.md` §4), 6. Cách tái hiện oracle (G4), 7.1 Lỗi tương tự CÓ ở TextVN — đã sửa trong 0.2.92, 7.2 KHÔNG xảy ra ở TextVN (đã kiểm bằng replay / mã) (+7 more)

### Community 382 - "parse_ctrl_shift_marker"
Cohesion: 0.21
Nodes (13): compatibility_hook_path(), ctrl_shift_marker_path(), ctrl_shift_marker_record_round_trip(), ctrl_shift_marker_says_freed(), format_ctrl_shift_marker(), give_ctrl_shift_back_to_windows(), legacy_freed_layout_hotkey(), merge_ctrl_shift_record() (+5 more)

### Community 384 - "P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19)"
Cohesion: 0.20
Nodes (9): 1. Dream RSI là gì, 2. Các accept-point + công thức `chars_saved`, 3. Luật `keys_typed` (G19b), 4. Drain + persist, 5. Gate + bench (G19c — KSR-oracle từ 0.2.96), 6. Audit view (G19d), Bẫy đã ghi nhận (đừng lặp), P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19) (+1 more)

### Community 385 - "P4-3 — SPIKES chặn (S1–S4): kết luận trước khi làm P4-3/P4-4"
Cohesion: 0.20
Nodes (9): 0. Tóm tắt kết luận, 1. S1 — TSF candidate list sau commit, 2. S2 — Đọc vị trí caret (precondition D12), 3. S3 — Nguồn từ điển tiếng Việt, 4. S4a — Chi phí per-process (đo thật, Windows x64), 5. S4b — `harper-core` cho tiếng Anh (v2, không chặn v1), 6. Quyết định mới từ spike, 7. Việc còn lại sau 4 spike (+1 more)

### Community 386 - "style_learning_100.rs"
Cohesion: 0.32
Nodes (16): drain_count(), learning_engine(), letter(), press(), s100_cap_200_tu(), s100_correction_note_va_drain(), s100_matrix_92_pairs(), s100_prediction_accept_hoc() (+8 more)

### Community 387 - "EmojiBrowserModel"
Cohesion: 0.05
Nodes (35): ConfigStore, .config, EmojiBrowserView, ActiveAlert, about, autostartFailed, clearLearned, .id (+27 more)

### Community 388 - "check_mac_targets.rs"
Cohesion: 0.17
Nodes (21): APP_DB, appdb(), CI_APPS, collect_preset_ids(), FIELD_ROLES, good(), has_preset_id(), LOCATOR_KEYS (+13 more)

### Community 389 - "loop3_fuzz_audit.rs"
Cohesion: 0.21
Nodes (13): down(), e102_cache_khop_uncached_khi_modifier_chot_vong_du_doan(), e102_cache_khop_uncached_khi_phim_tu_bom_chot_vong_du_doan(), fuzz(), Lcg, LETTERS, loop3_audit_fuzz_nhieu_hat_giong(), loop3_audit_fuzz_phim_thuong() (+5 more)

### Community 390 - "P6-EN-MODE-AUDIT — Trợ lý & dự đoán tiếng Anh: audit + đề xuất (vòng 42)"
Cohesion: 0.15
Nodes (12): 10. Vòng 46 (tiếp) — Pass E2 đối kháng + quét O(n²) toàn luật (2026-10-31), 11. Vòng 49-50 — MobaXterm 3-pass audit + panel che vùng gõ (2026-11-03), 1. Bản đồ đường tiếng Anh (đã trace từng nhánh), 2. Root cause đã fix (vòng 42), 3. Đề xuất (cần quyết định PO — không tự ý đổi), 4. Kiểm chứng, 5. Pass EN-1 (agent audit độc lập) — finding + fix (vòng 42), 6. Pass EN-2 (đối kháng 2 commit vòng 42) — finding + fix (vòng 42, 2026-10-31) (+4 more)

### Community 393 - "InlineEmoji"
Cohesion: 0.17
Nodes (5): InlineEmoji, InlineKey, InlineRefresh, is_more_row(), pick_anchor()

### Community 394 - "name"
Cohesion: 0.22
Nodes (16): linux, steps, runs-on, steps, timeout-minutes, steps, steps, continue-on-error (+8 more)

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

### Community 399 - "os_linux.rs"
Cohesion: 0.18
Nodes (10): BACKEND_ORDERING, DL_INIT_TIMEOUT, DL_PROBE_TIMEOUT, DL_WORK_TIMEOUT, MAX_SUGGEST_RESULTS, PROBE_TIMEOUT, SUGGEST_BUDGET, SUGGEST_CALLS_PER_CHECK (+2 more)

### Community 400 - "PLAN — Bộ gõ tiếng Việt mã nguồn mở thế hệ mới (Win · macOS · Linux)"
Cohesion: 0.04
Nodes (46): 0. Executive Summary, 1.1 Bảng tổng hợp, 1.2 Kế thừa & from-scratch — quyết định rõ ràng, 1.3 Ma trận bug kinh niên → kế hoạch xử lý (Đây là "bài toán thật" của dự án), 1. Phân tích 7 nguồn tham chiếu (Audit of sources), 2.1 Tầm nhìn & USP, 2.2 Personas & Jobs-to-be-done, 2.3 Backlog ưu tiên (MoSCoW) (+38 more)

### Community 401 - "sim_run_oracle"
Cohesion: 0.18
Nodes (12): learn_run(), len_bucket(), MissAgg, OracleStat, saved_on(), Sentence, sim_baseline_keys(), sim_run_oracle() (+4 more)

### Community 402 - "DreamRsiStat"
Cohesion: 0.21
Nodes (12): base_run(), check_dream_rsi(), dream_rsi_gate_duot_bien_ghost_sai(), dream_rsi_oracle_run(), dream_rsi_report(), dream_rsi_sim_deterministic(), dream_rsi_sim_khong_lech_dich_va_giu_bat_bien(), DreamRsiStat (+4 more)

### Community 403 - "display"
Cohesion: 0.25
Nodes (8): idle_ms, show_on_comma, show_on_sentence_end, additionalProperties, $comment, default, type, display

### Community 404 - "classifier.rs"
Cohesion: 0.15
Nodes (9): accepts_latex_frac(), accepts_mathml(), accepts_unicode_math(), classify(), count_occurrences(), is_currency_span(), is_hard_reject(), is_unicode_math() (+1 more)

### Community 405 - "test_assist_result.c"
Cohesion: 0.13
Nodes (28): jb_cstr(), jb_json_string(), jb_raw(), jb_u32(), lc_assist_filter_auto_capitalize(), lc_assist_kind_name(), lc_assist_report_json(), check_corpus_sentence() (+20 more)

### Community 406 - "HWND"
Cohesion: 0.11
Nodes (46): add_button_tooltips(), apply_dpi_change(), apply_policy_locks(), copy_text_to_clipboard(), create_control(), create_control_ex(), create_dialog_controls(), delete_ui_fonts() (+38 more)

### Community 407 - "language.rs"
Cohesion: 0.06
Nodes (26): bang_du_lieu_dung_bat_bien_sap_xep_va_khong_chong_lan(), BuiltInEnDict, COMMON_EN_MISSPELLINGS, CONFIDENCE_BUILTIN_EN, damerau_osa(), qa_pnb_end_to_end_en_spelling_va_khong_bao_dong_gia(), classify(), classify_tokens() (+18 more)

### Community 408 - "MathOutputMode"
Cohesion: 0.20
Nodes (13): ChordFsm, ChordState, frac_cursor_latex(), fsm(), hud_due_after_pause(), latex_mode_no_chain(), sqrt_typst(), sym_by_mode() (+5 more)

### Community 409 - "bdict.rs"
Cohesion: 0.07
Nodes (29): AFF_HEADER_LEN, BDIC_MAJOR_V2, BDIC_SIGNATURE, build_test_bdict(), FIRST_AFFIX_IS_UNUSED, HEADER_LEN, LEAF_FOLLOWING_TERMINATOR, LEAF_NODE_ADDITIONAL_MASK (+21 more)

### Community 410 - "session/tests/invariants.rs"
Cohesion: 0.11
Nodes (14): APP_IDS, BEFORE_TEXTS, count_cmds(), is_commit(), is_delete(), is_hide_preedit(), is_key_decision(), is_text_output() (+6 more)

### Community 411 - ".new"
Cohesion: 0.17
Nodes (16): dl_worker_main(), DlCmd, en_us_neu_may_co_thi_provider_hoat_dong(), handle_job(), Job, runtime_tx(), RuntimeEnchantChecker, spawn_worker() (+8 more)

### Community 413 - "pred_1_confidence.rs"
Cohesion: 0.16
Nodes (18): DEV_TUNED_NOISE, DEV_TUNED_PRECISION_TENTHS, DEV_TUNED_SAVED_KEYS, PREDICT_LAMBDA_DEN, PREDICT_LAMBDA_NUM, PREDICT_MIN_CONFIDENCE, REJECTION_PENALTY_STEP, ghost_confidence_score() (+10 more)

### Community 414 - "e57_math_sync.rs"
Cohesion: 0.31
Nodes (10): backspace(), buf_str(), e57a_arrow_clears_math_word(), e57a_backspace_syncs_math_word(), e57a_template_still_expands_without_backspace(), e57b_inline_eval_no_delete_overflow(), e57c_telex_suspended_inside_eval_word(), left() (+2 more)

### Community 415 - "dictionary_budget.rs"
Cohesion: 0.18
Nodes (10): bo_voc_dyn_dictionary_truc_tiep_giong_ctx_dict(), bridge_dict_chuyen_tiep_dung_contains_va_suggest(), bridge_dict_voi_no_dictionary_co_tich_cac_duoc(), budget_khong_cho_phep_vuot_max_suggest(), contains_di_qua_trong_suot_va_khong_ton_ngan_sach(), CountingDictionary, dict_cham_thoi_gian_do_duoc_tang_theo_so_lan_goi(), elapsed_do_duoc_thoi_gian_dung_cho_suggest() (+2 more)

### Community 416 - "emoji_open_full_pnb.rs"
Cohesion: 0.26
Nodes (18): ALL, am_chon_emoji_that_khong_mo_bang_day_du(), am_esc_va_khong_co_goi_y_khong_mo(), am_mo_bang_day_du_khong_tinh_dream_rsi(), bien_dang_chon_dong_mo_gap_emoji_trung_glyph_van_giu_dong_mo(), bien_go_tiep_sau_khi_mo_van_binh_thuong(), bien_toi_da_9_dong_va_chi_so_ngoai_bang(), commits() (+10 more)

### Community 417 - ".get"
Cohesion: 0.24
Nodes (13): build_arm64x_cli(), BuildArm64xArgs, manifest_mojibake(), map_version(), parse_build_arm64x_args(), pe_forwarded_exports(), pe_imports_bytes(), pe_is_arm64x() (+5 more)

### Community 418 - "CloseHandle"
Cohesion: 0.23
Nodes (7): CHILD_ENV, child_in_appcontainer(), env(), own_app_id(), run_in_appcontainer(), sandbox_appcontainer_end_to_end(), SECRET

### Community 419 - "per_app"
Cohesion: 0.33
Nodes (6): type, additionalProperties, $comment, default, type, per_app

### Community 420 - "hygiene_session.rs"
Cohesion: 0.07
Nodes (33): cat_tran_va_tia_duoi_count_mot(), chia_doi_khi_co_muc_dat_nguong_va_idempotent(), consolidate(), e(), gop_trung_cong_count_idle_lay_min_sap_giam_dan(), STYLE_DECAY_AT, STYLE_ONEOFF_KEEP, STYLE_ONEOFF_TRIGGER (+25 more)

### Community 421 - "abnormal.rs"
Cohesion: 0.03
Nodes (33): check_sentence(), khong_beu_tu_hop_le_tung_o_bang_typos(), crlf_va_tab_khong_panic(), cu_m_lap_sat_ranh_gioi_cau(), double_negative_abnormal(), EmptyDict, input_cuc_dai_khong_treo_khong_panic(), ky_tu_nul_va_ky_tu_dieu_khien() (+25 more)

### Community 422 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 423 - "trigger_keys"
Cohesion: 0.33
Nodes (6): enum, trigger_keys, $comment, default, items, type

### Community 424 - "core/src/lib.rs"
Cohesion: 0.06
Nodes (88): ACTION_COMMIT, ACTION_PASS, ACTION_REPLACE, ACTION_RESTORE, auto_capitalize_after_dot_and_enter(), auto_capitalize_needs_space_after_dot(), auto_capitalize_only_first_letter_of_word(), backspace_after_sentence_end_cancels_auto_capitalize() (+80 more)

### Community 425 - "DialogContext"
Cohesion: 0.09
Nodes (19): advice_for_failure(), append_register_log_tail(), button_row_bien_tran_va_rong(), button_row_deu_va_khong_cat_chu(), button_row_layout(), DIAG_EXPORT_RESULT, DiagExportSuccess, DIALOG_CTX (+11 more)

### Community 426 - "properties"
Cohesion: 0.11
Nodes (18): default, maxItems, type, $comment, default, type, $comment, default (+10 more)

### Community 428 - "ui_literals.rs"
Cohesion: 0.15
Nodes (20): audit110_banh_coc_chi_duoc_giam(), audit110_repo_khong_tang(), BASELINE, collect_files(), compare(), count_vi_literals(), cross_os_duplicates(), current() (+12 more)

### Community 429 - "`docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)"
Cohesion: 0.25
Nodes (7): 0. Cách chạy 1 app (không bỏ qua bước này), 1. Windows (20 app — `P1-5 §3`), 2. macOS (20 app — `P2-5 §3`), 3. Linux (20 app — `P3-6 §3`), 4. Ghi chú bắt buộc khi điền bảng, 5. Tóm tắt release candidate, `docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)

### Community 430 - "P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05)"
Cohesion: 0.25
Nodes (7): F1 — "uong" tự thành "ương" (phá chuẩn UniKey 20 năm), F2 — xung đột OS-IME trên TSF-bypass apps (MobaXterm), F3 — username `truong.giap` bị bind, F4 — dead-key Windows (`Ctrl+'`, `Ctrl+` + letter…), F5 — panel popup hiện liên tục che vùng gõ, P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05), Tổng hợp gate tests mới (vòng 55)

### Community 431 - "ime_context"
Cohesion: 0.22
Nodes (9): ime_context, abi_version, app_id, caps, element_name, enabled, field_role, hint (+1 more)

### Community 432 - "textvn_session"
Cohesion: 0.27
Nodes (6): commit(), pre(), wl1_preedit_byte_offset_va_commit_cuoi_lo(), wl1_ranh_gioi_commit_chu_roi_moi_forward_phim(), wl1_thu_hoi_preedit_va_lenh_khong_doi_van_ban(), wl1_xoa_truoc_caret_doi_ky_tu_sang_byte_theo_van_ban_da_biet()

### Community 433 - "Vec"
Cohesion: 0.23
Nodes (10): biz2_dot_bien_ghost_sai_moi_tu_bo_lo(), biz2_miss_report_tat_dinh_va_heldout_chi_co_so(), biz2_tap_dev_tai_lap_duoc(), build_bench_corpus(), build_heldout(), miss_report_run(), MissDetail, MissReport (+2 more)

### Community 434 - "rules_win.rs"
Cohesion: 0.17
Nodes (10): address_or_search(), classify(), contains(), ControlType, known(), lower(), ProbeResult, role() (+2 more)

### Community 435 - "learning_curve.rs"
Cohesion: 0.42
Nodes (11): delta(), engine(), khong_hoc_rac_ban_phim_nhung_hoc_tu_that_va_viet_tat(), peek_khong_tieu_thu_delta(), press(), rsi_delta_cac_luot_drain_cong_lai_bang_snapshot(), space(), tab() (+3 more)

### Community 436 - "gen_vocab.rs"
Cohesion: 0.18
Nodes (9): check_en_words10k(), EN_COMPOUND_GROUPS, gen_en_compounds(), gen_vn_compounds(), gen_vn_syllables(), NEW_COMPOUND_GROUPS, RESERVED_FIRST_WORDS, run() (+1 more)

### Community 437 - "check_ci_paths.rs"
Cohesion: 0.19
Nodes (12): closure_ffi_that_co_session_va_core(), covered(), crate_closure(), doc_danh_sach_paths_push_va_pr(), filter_lists(), missing(), normalize(), path_deps() (+4 more)

### Community 438 - "caps.rs"
Cohesion: 0.31
Nodes (4): is_closer(), is_sentence_end(), sentence_start(), starts()

### Community 439 - "WinEvent"
Cohesion: 0.21
Nodes (6): PipeFrame, PipeHandle, PipeReader, PipeWriter, ReadWait, WinEvent

### Community 440 - "EventTapController"
Cohesion: 0.04
Nodes (25): CGFlagMapper, EventTapController, .currentFrontAppID, .isActive, .isSelfDisabled, TapCallback, TapDecision, pass (+17 more)

### Community 441 - "3. Checklist REVIEW CHUYÊN GIA (người viết tự chạy trước; người review chạy ĐỘC LẬP)"
Cohesion: 0.11
Nodes (18): 0. Vì sao có tệp này — bài học 0.2.105 (QA-106, E147–E150), 1. Thang mức độ & phán quyết, 2. Definition of Ready (DoR) — chỉ `board claim` khi ĐỦ, 3.1 Nghiệp vụ (Business) — "làm đúng việc", 3.2 Đúng & bền (Correctness / Robustness), 3.3 Giao diện (UI — nhìn thấy), 3.4 Trải nghiệm (UX — dùng thấy), 3.5 Hiệu năng (Performance) — đo bằng số, không cảm tính (+10 more)

### Community 443 - "C. LINUX + SHARED"
Cohesion: 0.13
Nodes (14): Báo cáo audit 3 nền tảng — TextVN v0.2.29 (HEAD `2fa6103`), C2. [TRUNG] Parser IPC dispatch bằng `strstr` toàn JSON → nhầm nhánh khi, C3. [TRUNG — kiến trúc] IPC Linux là dead path: không tồn tại server, C4. [TRUNG — latent] Override per-app "dính" sang app kế tiếp (ibus, C5. [THẤP] compose.c:92-94 — `cur->len == LC_COMP_MAX` → ghi, C7. [THẤP] GTK settings (settings_window.c:483,214-250) — `TvWin` free, C8. [THẤP] `tv_activate_fcitx5` (textvn-common.sh:355-363) thêm TextVN, C9. [THẤP] Phụ: settings_model.c:58-63 (`--config` không `/` → ghi CWD); (+6 more)

### Community 444 - "ComposePolicy"
Cohesion: 0.13
Nodes (20): ComposePolicy, .LINUX, .TSF, doc(), key(), run(), session(), type_str() (+12 more)

### Community 445 - "rules_linux.rs"
Cohesion: 0.25
Nodes (15): ATSPI_FLAG_PASSWORD, AtspiSnapshot, chat_apps_and_elements_select_backspace_type(), classify(), has_word_icase(), is_terminal_app(), LinuxProbeResult, none_snapshot_is_fail_safe_unknown() (+7 more)

### Community 446 - "test-linux-distro-matrix.sh"
Cohesion: 0.47
Nodes (9): cleanup(), distro_fcitx5_e2e(), distro_ibus_install(), distro_ibus_portable(), distro_system_install(), fail(), new_test_home(), test-linux-distro-matrix.sh script (+1 more)

### Community 448 - "tsf-min/src/register.rs"
Cohesion: 0.20
Nodes (16): activate(), clsid_key(), com_init(), dll_path(), guid_str(), ILOT_DEFPROFILE, install(), install_layout_or_tip() (+8 more)

### Community 449 - "default"
Cohesion: 0.13
Nodes (15): altgr_enabled, chord_timeout_ms, clipboard_smart_paste, custom_keybindings, hotkeys, hud_pause_ms, leader_key, output_mode (+7 more)

### Community 450 - "macos-app/Sources/CTextVNFFI/include/textvn_ffi.h"
Cohesion: 0.12
Nodes (16): ime_assist_result, abi_version, count, issues, ime_document_report, ime_emoji_picker, ime_instance, ime_os_spell (+8 more)

### Community 451 - "tis-select.swift"
Cohesion: 0.17
Nodes (9): 1. Targets JSON — cùng schema với `tools/appcomptest/targets/` (WIN-061), 2. `ax-driver` (MAC-060) — thiết kế, chưa code, 3. Việc còn lại trên máy thật (cập nhật 2026-10-09), tools/mac — harness macOS (MAC-060…063, P2-5 §4/§5/§6), allSources(), boolProperty(), fail(), sources() (+1 more)

### Community 452 - "assist_1_confusions.rs"
Cohesion: 0.22
Nodes (5): check_vi(), gate_corpus_recall_tren_90_phan_tram_va_fp_bang_khong(), qa_pnb_nhom_ngu_canh_thanh_va_ranh_gioi(), read_ass_lines(), suggestions_of()

### Community 453 - "with"
Cohesion: 0.13
Nodes (15): linux-arm64, name, runs-on, steps, timeout-minutes, with, components, if-no-files-found (+7 more)

### Community 454 - "English"
Cohesion: 0.08
Nodes (24): At a glance, Build from source, Contributing and license, Emoji, English, Features, For organisations, Get started in one minute (+16 more)

### Community 456 - "PendingFix"
Cohesion: 0.30
Nodes (8): finish_plan(), PendingFix, plan_auto_fix(), plan_fix(), plan_pick_fix(), plan_user_fix(), report_issues(), TypingRhythm

### Community 457 - "test-linux-el8-package.sh"
Cohesion: 0.47
Nodes (9): cleanup(), el8_install(), el8_portable(), el8_system_install(), el8_wayland_live_portable(), fail(), new_el8_home(), test-linux-el8-package.sh script (+1 more)

### Community 458 - "os_spell.rs"
Cohesion: 0.09
Nodes (15): BREAKER_COOLDOWN_MS, breaker_trip_va_phuc_hoi(), CALL_TIMEOUT_MS, ComApartment, create_checkers(), EN_LANG_TAGS, first_error_start(), handle_job() (+7 more)

### Community 459 - "r2_171_caps_after_enter_reset.rs"
Cohesion: 0.29
Nodes (13): auto_capitalize_off_is_untouched(), caps_after_enter_survives_toolkit_reset(), caps_after_enter_without_reset_unchanged(), double_reset_after_enter_still_capitalizes(), enter(), enter_then_click_elsewhere_does_not_capitalize(), opts(), other_tails_with_control_chars_still_rejected() (+5 more)

### Community 460 - "preset_matrix.rs"
Cohesion: 0.26
Nodes (13): b1_url_search_selection_replace(), body_preedit(), candidate_selection_replace(), caps_missing_downgrades(), db(), disabled_app_passthrough(), finder_rename_editbox(), MAC_CAPS (+5 more)

### Community 461 - "conflict_notice.rs"
Cohesion: 0.22
Nodes (11): balloon_text(), ConflictSummary, e70_balloon_text_fits_shell_limit(), e70_notify_once_per_conflict_set(), e70_summarize_keeps_only_conflicts_and_skips_ctrl_shift(), HANDLED_ELSEWHERE, JSON, MARKER_FILE (+3 more)

### Community 463 - "P0-3 — Config schema · Preset (appdb) · Strategy model · IPC"
Cohesion: 0.12
Nodes (15): 1.1 Bảng trường (bắt buộc đánh số version để migrate), 1.2 Ví dụ đầy đủ, 1. Config người dùng — đường dẫn per-OS (1 nơi duy nhất cho mỗi OS), 2.1 Cấu trúc, 2.2 Ký số & cập nhật, 2. Preset theo ứng dụng — `appdb` (`schemas/appdb.v1.schema.json`), 3.1 Quy tắc phân quyền (đọc từ trên xuống, match là dừng), 3.2 Bảng lỗi đã biết → strategy kỳ vọng (dùng làm test oracle) (+7 more)

### Community 464 - "MathEngine"
Cohesion: 0.19
Nodes (6): AppGuard, is_math_boundary(), is_non_text_latex_cmd(), is_word_boundary(), MathEngine, MAX_WORD_BUF

### Community 465 - "p11_math_toggle.rs"
Cohesion: 0.35
Nodes (10): math_default_off_normal_typing_unchanged(), math_enabled_passthrough_counts_keys_typed_once(), math_span_suspends_telex_and_counts_once(), math_sticky_boundary_expands_alias(), math_sticky_command_suspends_telex(), math_sticky_inline_eval(), math_toggle_off_resets_armed_chord(), opts_with_math() (+2 more)

### Community 466 - "plan_fix_pnb.rs"
Cohesion: 0.22
Nodes (11): explicit_fix_text(), plan_issues(), PlanIssue, apply(), bien_cau_rong_khong_loi_loi_o_cuoi(), chi_sua_phan_duoi_tu_loi_dau_tien(), e26_nhieu_loi_objective_sua_het_mot_lan(), l3_xoa_khoang_trang_khong_chen_goi_y_khong_nhan_doi_dau_cau() (+3 more)

### Community 467 - "dream_rsi_100.rs"
Cohesion: 0.29
Nodes (18): ctrl_space(), d100_sweep_tab_accept_tich_luy(), d_drain_json_words_va_rsi_song_chung(), d_en_accept_savings(), d_engine_moi_zero_va_no_div(), d_g8_chi_counter_khong_noi_dung(), d_keys_typed_loai_phim_khong_phai_go_chu(), d_khong_accept_thi_rate_0() (+10 more)

### Community 468 - "SessionInputRestorer"
Cohesion: 0.10
Nodes (14): LockInputAction, none, restore, LockInputMemory, SessionInputRestorer, SessionInputRestoreTests, Carbon, AUDIT-114 Batch 4 — `E177`, `E178` & `E179` (`#365`, `#366`, `#367`) (+6 more)

### Community 469 - "Hướng dẫn Emoji & ký hiệu TextVN / TextVN Emoji & symbol guide"
Cohesion: 0.18
Nodes (11): Biểu tượng (165), Công việc (242), Cảm xúc (167), Cử chỉ (178), Emoticon ASCII / ASCII emoticons, EN, Hoạt động (479), Hướng dẫn Emoji & ký hiệu TextVN / TextVN Emoji & symbol guide (+3 more)

### Community 470 - "eval_leak.rs"
Cohesion: 0.25
Nodes (12): biz2_eval_leak_quet_ca_corpus_dev(), biz_1_scan_quet_cay_dem_dung_ro_ri_va_loi_khi_mat_tap_danh_gia(), cli(), content_lines(), data_ngrams(), LEAK_N, leak_sources(), leaks() (+4 more)

### Community 471 - "SessionCommand"
Cohesion: 0.12
Nodes (30): assist_show(), commit(), inline_show(), ipc(), loop5e_am_lenh_thiet_yeu_khong_vua_thi_loi_khong_bo(), loop5e_bien_arena_va_so_lenh(), loop5e_duong_vua_cho_khong_bo_gi(), loop5e_tran_bo_dan_khong_thiet_yeu_theo_thu_tu() (+22 more)

### Community 472 - "display"
Cohesion: 0.40
Nodes (5): display, hide_on_auto_fix, idle_ms, show_on_comma, show_on_sentence_end

### Community 473 - "Chi tiết từng mục"
Cohesion: 0.18
Nodes (11): #10 — SendInput đến app elevated (UIPI), #1 — `CoCreateInstance` trong DLL, #2 — `ITfKeystrokeMgr::AdviseKeyEventSink`, #3 — `GetStart` / `GetSelection` (+ finding), #4 — `StartComposition` → `SetText` → `EndComposition`, #5 — Bảng `OnTestKeyDown` vs `OnKeyDown`, #6 — Đăng ký scope=user không admin, #7 — Win+Space + `ActivateProfile` (+3 more)

### Community 474 - "tone_inject_one"
Cohesion: 0.26
Nodes (9): &T, is_combining_mark(), Rng, rng_deterministic_and_sample_distinct(), strip_tone(), tone_inject_one(), tone_tables(), tone_tables_base_complete() (+1 more)

### Community 475 - "tests/pipeline.rs"
Cohesion: 0.10
Nodes (49): Còn lại, EN, Item 1b — Linux on the shared comparator (owner approved 2026-11-29), Item 2a — ghost text emitted from `Session::event` (2026-11-29), Item 2b-2 — idle timer + show/hide of the suggestion panel in the session (DONE 2026-11-29), Item 2b-3 — Mode 2 whole-sentence auto-fix in the session (DONE 2026-11-29), Item 2b-4 — one-step undo + Ctrl+Space fix-then-predict in the session (DONE 2026-11-29), Kế hoạch mục 2b — Trợ lý trong session (khảo sát 2026-11-29) (+41 more)

### Community 476 - "Option"
Cohesion: 0.19
Nodes (13): check_instance_mutex(), collect_windows_env_summary(), detect_windows_conflict_name(), fcitx5_ctrl_shift_taken(), fcitx5_key_is_ctrl_shift(), format_windows_version(), linux_fcitx5_ctrl_shift_taken(), parse_fcitx5_version() (+5 more)

### Community 477 - "linux-distro-matrix"
Cohesion: 0.15
Nodes (14): image, label, mode, tag, linux-distro-matrix, strategy, name, needs (+6 more)

### Community 478 - "ime_result"
Cohesion: 0.20
Nodes (10): ime_result, abi_version, action, cursor_left, delete_count, flags, insert, insert_len (+2 more)

### Community 479 - "overlay.rs"
Cohesion: 0.05
Nodes (46): CandidateOverlay, COLOR_BG, COLOR_BORDER, COLOR_ERROR, COLOR_MUTED, COLOR_SELECTED_BG, COLOR_TEXT, create_font() (+38 more)

### Community 480 - "5. Thẻ task"
Cohesion: 0.07
Nodes (28): 1. Vai trò, 2. Definition of Ready (DoR) — chỉ `claim` khi ĐỦ, 3. Definition of Done (DoD) — task chỉ `release --status done` khi ĐỦ, 4.1 Đúng (correctness), 4.2 Nhất quán 3 OS (parity), 4.3 Bảo mật & riêng tư, 4.4 Hiệu năng & Dream RSI, 4.5 ARM (+20 more)

### Community 481 - "SharedSpellProvider"
Cohesion: 0.11
Nodes (14): CSpellProvider, e29_am_double_space_auto_fixable_moi_vao_plan(), e29_am_end_bang_len_hop_le_con_end_len1_bi_bo(), e29_am_plan_issues_bo_raw_hong_khong_panic(), explicit_fix_all_skips_ambiguous_spelling_but_applies_confident_ones(), ime_style_profile_persist(), persist_style_profile(), plan_issues_from_raw() (+6 more)

### Community 482 - "discover.rs"
Cohesion: 0.19
Nodes (13): collect_system_dirs(), DirKind, LangKind, matches_lang_file(), push_firefox_profile_dirs(), push_libreoffice_ext_dirs(), qa_pnb_builtin_chain_va_uu_tien_hunspell_cach_ly_vi_en(), reorder_preferred() (+5 more)

### Community 483 - "field_detect_abi.rs"
Cohesion: 0.11
Nodes (17): cstr_opt(), ime_field_classify_linux_impl(), ime_field_classify_mac_impl(), ime_field_is_terminal_linux_impl(), ime_field_is_terminal_mac_impl(), ime_field_normalize_app_id_mac_impl(), sf6_abi_macos_terminal_classify_and_normalize(), write_cstr() (+9 more)

### Community 485 - "tests/reset.rs"
Cohesion: 0.11
Nodes (14): ResetKind, RESET_AFTER_ENTER_MS, ResetTracker, down(), e78_app_and_plain_resets_clear(), ENTER, KEY_A, r2_171_any_key_in_between_clears_even_modifier() (+6 more)

### Community 486 - "idle_ms"
Cohesion: 0.40
Nodes (5): $comment, default, minimum, type, idle_ms

### Community 487 - "items"
Cohesion: 0.25
Nodes (8): $comment, default, items, type, items, maxItems, minItems, custom_keybindings

### Community 488 - "predict_impl"
Cohesion: 0.14
Nodes (16): build_heavy_index(), compare_prefix_candidates(), is_ext_of(), loop2b_prefix_index_footprint_budget(), mode_index(), ModeIndex, PoolMode, predict_impl() (+8 more)

### Community 489 - "max_sentence_chars"
Cohesion: 0.40
Nodes (5): $comment, default, minimum, type, max_sentence_chars

### Community 490 - "windows-hook/src/lib.rs"
Cohesion: 0.07
Nodes (31): a_fast_callback_resets_slow_streak(), auto_only_processes_hook_owned_nonsecure_focus(), callback_budget_matrix(), CallbackDecision, classify_origin(), decide_full_truth_table(), empty_result(), engine_never_transforms_when_policy_says_pass() (+23 more)

### Community 491 - "e100_toggle_pnb.rs"
Cohesion: 0.35
Nodes (14): commits(), composing(), CTRL_SHIFT, e100_am_che_do_anh_khong_soan(), e100_am_ipc_dat_lai_dung_che_do_hien_tai_la_no_op(), e100_am_khong_dang_soan_thi_khong_chot(), e100_bien_doi_hai_lan_roi_go_lai_binh_thuong(), e100_bien_mot_ky_tu() (+6 more)

### Community 492 - "HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI)"
Cohesion: 0.15
Nodes (12): Bằng chứng, Các phương án, Evidence, HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI), HY-PLAN-2026-12-01 — Minutes of the consultation & decision on 5 post-COMPAT-3 proposals (EN), Hành động tiếp theo, Kết quả biểu quyết (hạn 2026-12-01T10:30:00Z), Next actions (+4 more)

### Community 493 - "Vec"
Cohesion: 0.27
Nodes (10): argv(), languages_added_marker_path(), languages_missing(), languages_without(), parse_languages_marker(), read_languages_added(), record_languages_added(), reg_read_multi_sz() (+2 more)

### Community 494 - "P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15"
Cohesion: 0.25
Nodes (7): 0. Kết quả đối chiếu với handoff, 1. Vòng 16 — SA/QA, 2. Vòng 17 — Audit (license/privacy/AV), 3. Vòng 18 — PO/UX, 4.1 Bổ sung (2026-10-21, sau khi CI báo đỏ), 4. Kết luận, P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15

### Community 495 - "diacritic_typo.rs"
Cohesion: 0.09
Nodes (17): base_group(), bat_ca_cau_corpus_that_moi_nhat(), bat_sai_dau(), check(), giu_hoa_thuong(), has_diacritic(), MAX_UNKNOWN_TOKENS, push_issue() (+9 more)

### Community 496 - "Dictionary"
Cohesion: 0.19
Nodes (5): Dictionary, EnchantSpellChecker, GLOBAL, MacSpellChecker, WindowsSpellChecker

### Community 497 - "suggest_vn.rs"
Cohesion: 0.14
Nodes (8): complete_vn_word(), v(), VN_SYLLABLES_DATA, vn_syllables_sorted(), loop3_peek_completion_continuous_typing_perf(), peek_completion_ho_so_day_ngan_sach_moi_phim(), prediction_perf_ngan_sach_moi_phim(), time_n()

### Community 498 - "number_vn.rs"
Cohesion: 0.15
Nodes (9): civil_from_days(), days_since_epoch_now(), DIGITS, find_date_shorthand(), find_number_shorthand(), ngay_thang_nam_din_hinh(), read_triple(), read_vnd_words() (+1 more)

### Community 500 - "ime_result"
Cohesion: 0.20
Nodes (10): ime_result, abi_version, action, cursor_left, delete_count, flags, insert, insert_len (+2 more)

### Community 501 - ".fixSelection"
Cohesion: 0.21
Nodes (6): SelectionCheckTests, EN, Kiểm thử / Testing, Tài liệu / Docs, VI, Bản 0.2.117 — Ctrl+Shift+F7 trên macOS IMK + Linux Wayland, chuột phải tệp Linux (SEL-2b/4b/4c) · gói Linux kèm enchant/hunspell-vi · serde bị yank (E180) (2026-12-11)

### Community 502 - "doc_style_vi.rs"
Cohesion: 0.40
Nodes (3): DOCS, e161_tai_lieu_khong_dung_dai_tu_no(), pronoun_hits()

### Community 503 - "mode"
Cohesion: 0.50
Nodes (4): $comment, default, enum, mode

### Community 504 - "CachedFormulaStore"
Cohesion: 0.19
Nodes (7): CachedFormula, CachedFormulaStore, clear_works(), ClipboardWatcher, latest_wins(), MAX_PAYLOAD, store_and_get()

### Community 505 - "selection_convert.rs"
Cohesion: 0.23
Nodes (9): convert(), cp1252(), cp1258(), engine(), mojibake(), r2_139_bang_ma_cu_ve_bang_ma_dang_dung(), r2_139_go_lai_chu_go_nham_che_do_e(), r2_139_khoi_phuc_chu_la_cp1252_cp1258_va_ma_hoa_doi() (+1 more)

### Community 506 - "emoji_picker.c"
Cohesion: 0.41
Nodes (10): drop_core(), lc_emoji_close(), lc_emoji_format_aux(), lc_emoji_handle_key(), lc_emoji_init(), lc_emoji_open(), lc_emoji_pick_index(), map_key() (+2 more)

### Community 507 - "src/toggle_corpus.rs"
Cohesion: 0.13
Nodes (14): CorpusEvent, CorpusKey, CorpusStep, DEFAULT_GAP_MS, events(), parse(), parse_step(), run_session() (+6 more)

### Community 508 - "name"
Cohesion: 0.26
Nodes (13): steps, steps, linux-common-sanitizers, steps, steps, name, runs-on, steps (+5 more)

### Community 509 - "ime_session_out_v1"
Cohesion: 0.26
Nodes (17): ime_session_cmd_v1, ime_session_out_v1, cmd_text(), am_emoji_inline_tat_bang_config_khong_show(), am_khong_show_sau_a_hai_cham_va_secure(), cmd_text(), cmds_of(), ctx_ok() (+9 more)

### Community 510 - "do_register"
Cohesion: 0.18
Nodes (19): call_layout_or_tip(), com_init(), ctf_category_keys(), ctf_layout_matches_tsf_registry_schema(), ctf_profile_key(), ctf_tip_key(), do_register(), install_layout_with_fallback() (+11 more)

### Community 511 - "[0.2.93] — 2026-11-27"
Cohesion: 0.22
Nodes (9): [0.2.93] — 2026-11-27, Added, Docs, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing, Tài liệu / Docs (+1 more)

### Community 514 - "e8_emoji_picker.rs"
Cohesion: 0.23
Nodes (15): am_gio_12_30(), am_ky_tu_truoc_colon_la_chu(), am_math_span(), am_o_mat_khau_terminal_passthrough(), am_shortcode_da_dong(), am_std_scope_va_url(), apply(), bien_1_ky_tu_sau_colon_van_mo() (+7 more)

### Community 515 - "cli"
Cohesion: 0.15
Nodes (18): agent_of(), allowed_flags(), append(), append_round_trip_on_temp_board(), Args, board_lines_text(), cli(), cmd_branches() (+10 more)

### Community 516 - "jobs"
Cohesion: 0.15
Nodes (13): jobs, macos, windows-2025-e2e, windows-arm64, runs-on, timeout-minutes, name, needs (+5 more)

### Community 517 - "P0 — REVIEW LOG (Phần 0: Nền tảng chung)"
Cohesion: 0.33
Nodes (5): Cross-check checklist (Review 2) — kết quả, P0 — REVIEW LOG (Phần 0: Nền tảng chung), REVIEW 1 — *Đúng & Đủ* (2026-09-27), REVIEW 2 — *Nhất quán & Sẵn sàng* (2026-09-27), Review tổng thể đợt 3 (full sweep 34 file docs + tiếp nhận scaffold) — 2026-09-27

### Community 518 - "e7_emoji_context.rs"
Cohesion: 0.26
Nodes (8): apply(), e2e_emoticon_cung_hoc_ngu_canh(), e2e_hoc_ngu_canh_va_boost(), e2e_khong_hoc_tu_1_ky_tu_hoac_so(), e2e_search_binh_thuong_khong_doi_khi_khong_co_ctx(), e2e_tu_khac_khong_boost(), engine(), type_str()

### Community 519 - "WndProc"
Cohesion: 0.12
Nodes (4): WndProc(), wWinMain(), arch(), wmain()

### Community 520 - "collect_report"
Cohesion: 0.16
Nodes (11): abi_sizes(), check_pipe_listening(), collect_report(), config_path(), count_panic_records(), default_export_path(), e70_export_contains_panic_tail_and_build_identity(), export_diagnostics_zip_creates_zip_file_without_user_text() (+3 more)

### Community 521 - "compare"
Cohesion: 0.27
Nodes (11): check_session_budget(), compare(), compare_bao_thieu_baseline(), compare_bat_hoi_quy_qua_nguong(), compare_bat_vuot_ngan_sach(), dream(), dream_rsi_check_hoi_quy(), dream_rsi_json_co_dinh_dang() (+3 more)

### Community 522 - "P0-11 — Kế hoạch chi tiết: bảng gợi ý emoji khi gõ `:`, Bảng Emoji đầy đủ từ khay, gộp "Gõ tắt & Từ điển""
Cohesion: 0.14
Nodes (13): 0. Hiện trạng (đã kiểm trên main `ea86a166`), 1.1 Khi nào HIỆN / CẬP NHẬT / ẨN, 1.2 Phím khi bảng ĐANG HIỆN (session nuốt — adapter không tự quyết), 1.3 Lệnh ra adapter, 1.4 Dream RSI (G19) + hiệu năng, 1.5 Test P/N/B (`session/tests/emoji_inline_pnb.rs`, chạy với `ComposePolicy::TSF`, `LINUX` và IMK), 1. EMOJI-6a — Máy trạng thái "gợi ý emoji khi gõ `:`" trong `textvn-session` (MỘT nguồn, 3 OS), 2. EMOJI-6b/c/d — Adapter VẼ bảng inline (chỉ vẽ + chuột; không quyết nghiệp vụ) (+5 more)

### Community 523 - "cmd_watch"
Cohesion: 0.26
Nodes (11): cmd_watch(), e123_append_khong_bao_gio_ghi_dong_trung(), g26_line(), g26_tep_bi_viet_lai_thi_dung_ts_khong_danh_thuc_ca_lich_su(), g26_watch_chi_danh_thuc_su_kien_moi_cua_agent_khac(), json_roundtrip_with_vietnamese_quotes_and_control_chars(), needs_reply(), new_lines() (+3 more)

### Community 525 - "rca_v57_adversarial.rs"
Cohesion: 0.41
Nodes (10): adv1_peek_khong_hoc(), adv2_tab_accept_count_1(), adv3_drain_shape_json_chuan(), adv4_cycle_hoc_dung_candidate(), adv5_drain_2_lan_chi_pending_moi(), engine(), letter(), press() (+2 more)

### Community 526 - "A. WINDOWS"
Cohesion: 0.11
Nodes (18): A10. [TRUNG] COM callback `ActivateEx`/`Deactivate`/`OnSetFocus` không bọc `catch_unwind` (tip.rs:90-124,174-183) — panic thoát qua ABI = abort host (Notepad/Chrome). Nhánh `try_borrow_mut` fail tại ActivateEx: Advise đã thực hiện nhưng cookie không lưu → Deactivate không Unadvise (leak tới hết thread). **Fix:** catch_unwind như `DoEditSession`; borrow-fail trả `Err(E_FAIL)`., A11. [TRUNG] `svc.rs:135-235` — `RwLock.write().unwrap()`: poison → panic dây chuyền trong `wnd_proc`. **Fix:** `unwrap_or_else(|e| e.into_inner())`., A12. [TRUNG] Uninstaller per-user non-elevated: `schedule-delete` (PFO) luôn ACCESS_DENIED → `.old-*` sót vĩnh viễn (register.rs:793-834). **Fix:** RunOnce như uninstall.ps1 portable đã làm., A13. [THẤP] Đa user với bản máy: user B còn per-user override trỏ DLL đã xoá; CLI cũng bị xoá → không tự lành (main.rs:601-603 return sớm). Fix dài hạn: marker machine-level yêu cầu tray user B tự unregister khi thấy path chết., A14. [THẤP] `reg_value_names` buffer 512 u16 — value dài hơn 511 ký tự, A15. [THẤP] `show_activation_refused_notice_once` (main.rs:337-351) ghi marker, A16. [THẤP] `compose`/`replay` — (đã soát, chỉ ghi nhận) replay post đúng, A1. [CAO] ILOT spec cho bàn phím Windows tự gắn thiếu tiền tố `0x` (R2-100) 🔎 (+10 more)

### Community 527 - "FieldContext"
Cohesion: 0.24
Nodes (5): FieldContext, FieldRole, 1. Nguồn `FieldContext` trên Windows, 1. Nguồn `FieldContext` trên macOS, 1. Nguồn `FieldContext` trên Linux

### Community 528 - "Khắc phục sự cố TextVN (Troubleshooting)"
Cohesion: 0.20
Nodes (10): 1. Bắt đầu: xuất gói chẩn đoán (30 giây), 2. Xung đột bộ gõ (gõ lặp chữ, mất dấu, phím V/E không phản hồi), 3. Bảng mã lỗi đầy đủ, 4. Linux: phụ thuộc theo distro, 5. Windows: doanh nghiệp, LTSC, portable, quyền quản trị, 6. Báo lỗi, Giới hạn đã biết khi gõ trên Linux, Gói ZIP chứa gì (+2 more)

### Community 529 - "English"
Cohesion: 0.20
Nodes (10): 1. Start here: export a diagnostic bundle (30 seconds), 2. IME conflicts (doubled characters, lost diacritics, V/E toggle not responding), 3. Complete error-code table, 4. Linux: dependencies per distribution, 5. Windows: enterprise, LTSC, portable, administrator rights, 6. Reporting a bug, English, Known typing limitations on Linux (+2 more)

### Community 530 - "diag_summary.rs"
Cohesion: 0.36
Nodes (7): build_issue_summary(), current_user_tokens(), e70_redact_handles_unicode_usernames(), e70_summary_keeps_only_zip_name_and_redacts_user(), e70_summary_without_findings(), redact_token(), redact_user_tokens()

### Community 531 - "vowel_table.rs"
Cohesion: 0.11
Nodes (23): fix_uo(), Horn, post_fixes(), promote_uo_pair(), push_key(), remove_tone(), strip_tone(), tone_of() (+15 more)

### Community 532 - "assist_overlay.rs"
Cohesion: 0.24
Nodes (11): item_from_issue(), AssistItem, CFG, check_items(), DOC, idle(), on_demand(), session() (+3 more)

### Community 536 - "tests/assist.rs"
Cohesion: 0.18
Nodes (3): MOD_ALT, MOD_CTRL, MOD_SHIFT

### Community 537 - "sim.rs"
Cohesion: 0.47
Nodes (6): apply(), apply_from(), key(), sim1_pass_backspace_ctrl_space_va_ky_tu_dieu_khien(), sim1_replace_commit(), sim1_xoa_lem_text_co_san_la_loi()

### Community 538 - "sf23b_session_only.rs"
Cohesion: 0.18
Nodes (11): code(), DRIVE, e129_moi_su_kien_session_dung_mot_dong_ho(), e130_phim_qua_session_drain_ho_so_hoc_len_khay(), e131_session_la_may_trang_thai_ctrl_shift_duy_nhat_ke_ca_key_trace(), EDIT_SESSION, fn_body(), KEY_EVENT (+3 more)

### Community 539 - "tray/src/ui_strings_generated.rs"
Cohesion: 0.01
Nodes (347): ABOUT_DETAILS, ABOUT_TAGLINE, ALREADY_RUNNING_BODY_WIN, ALREADY_RUNNING_TITLE_WIN, ASSIST_AUTO_FIX_VALUES, ASSIST_AUTOFIXED_SENTENCE_WIN, ASSIST_AUTOFIXED_WIN, ASSIST_IDLE_MS_DEFAULT (+339 more)

### Community 540 - "linux-arm64"
Cohesion: 0.24
Nodes (11): strategy, strategy, linux-arm64, name, runs-on, strategy, timeout-minutes, os (+3 more)

### Community 541 - "SuggestBudget"
Cohesion: 0.16
Nodes (8): contains_khong_reset_cua_so_con_han(), EnchantSpellChecker, feature_tat_thi_fail_open_toan_phan(), runtime_enchant_probe_nhieu_ngon_ngu_lien_tiep_khong_crash(), suggest_bi_cap_so_lan_goi(), suggest_chua_contains_thi_khong_goi(), suggest_het_ngan_sach_thoi_gian(), SuggestBudget

### Community 542 - "Option"
Cohesion: 0.31
Nodes (9): activate_for_session(), activate_tip(), active_profile_is_textvn(), active_profile_lang(), active_profile_satisfies(), fallback_lang_order(), parse_lang_arg(), runonce_cleanup_command() (+1 more)

### Community 543 - "u9b_d_os_strings.rs"
Cohesion: 0.26
Nodes (10): CASES, catalog(), MAC, placeholders(), u9b_d_linux_hai_tep_gtk_khong_chep_chu_va_aux_emoji_giu_cau_cu(), u9b_d_linux_khong_con_printf_hay_backtick(), u9b_d_linux_moi_muc_co_mat_va_cho_giu_khop_ma_goi(), u9b_d_mac_cho_giu_khop_ma_swift_va_khong_printf_backtick() (+2 more)

### Community 544 - "textvn_ffi"
Cohesion: 0.07
Nodes (11): lc_key, ch, kind, lc_selection_info, byte_len, char_len, del_offset, start_byte (+3 more)

### Community 545 - "emoji_shortcode_qa108.rs"
Cohesion: 0.22
Nodes (6): emoticon_lookup(), p_emoticon_lookup_duoi_chuoi(), numbered(), qa108_am_emoticon_dung_nghia(), qa108_am_khong_con_shortcode_danh_so_hang_loat(), qa108_duong_shortcode_theo_ten_chinh_thuc()

### Community 546 - "env"
Cohesion: 0.18
Nodes (11): SIGNPATH_API_TOKEN, SIGNPATH_ARTIFACT_CONFIGURATION, SIGNPATH_ORGANIZATION_ID, SIGNPATH_POLICY, SIGNPATH_PROJECT_KEY, SIGNPATH_PROJECT_SLUG, windows, env (+3 more)

### Community 547 - "build_sentence"
Cohesion: 0.29
Nodes (9): build_sentence(), enter_key(), learn_opts(), MissReason, sim_opts(), sim_press(), space_key(), special_key() (+1 more)

### Community 548 - "bench/src/main.rs"
Cohesion: 0.08
Nodes (21): compact_json(), CONFIRM_PASSES, DEV_EN, DEV_VI, e164_baseline_nhieu_dong_doc_duoc(), HELDOUT_EN, HELDOUT_VI, host_target_triple() (+13 more)

### Community 549 - "assist_action.rs"
Cohesion: 0.27
Nodes (15): act(), apply(), CFG, DOC, edits(), key(), Os, session() (+7 more)

### Community 550 - "mkdir_p"
Cohesion: 0.27
Nodes (10): build_config_dir(), die(), mkdir_p(), write_textvn_file(), [0.2.86] — 2026-11-23, Changed & Fixed, Kiểm thử / Testing, Testing (+2 more)

### Community 552 - "corpus.rs"
Cohesion: 0.33
Nodes (4): corpus_co_du_lop_hieu_biet(), corpus_files(), corpus_vi_basic_passes(), parse_corpus()

### Community 553 - "mac_trace.rs"
Cohesion: 0.29
Nodes (6): engine_options(), IMK_CAPS, non_preedit(), resolve_hint(), run_emitted(), u32_of()

### Community 554 - "e9_emoji_ghost_abi.rs"
Cohesion: 0.49
Nodes (8): ime_peek_completion(), am_secure_va_tu_khong_khop(), bien_cap_qua_nho_va_null(), duong_hint_sau_prefix_emoji(), ghost_hint(), new_inst(), set_ctx(), type_str()

### Community 556 - "show_words_tabs_dialog"
Cohesion: 0.27
Nodes (10): center_on_work_area(), create_and_show_window(), dynamic_get_dpi_for_system(), dynamic_get_dpi_for_window(), register_class(), show_words_tabs_dialog(), snapshot_open_words(), system_dpi() (+2 more)

### Community 557 - "inline_autofix.rs"
Cohesion: 0.13
Nodes (20): autofix_armed(), imk_session(), SENTENCE, sf16c_khoa_sao_van_la_che_do_viet_anh(), sf16c_kill_switch_tat_khong_hen_tu_sua_va_bat_lai_nhu_cu(), sf16c_tat_sau_khi_hen_thi_timer_khong_sua(), state(), typed() (+12 more)

### Community 558 - "test-linux-package.sh"
Cohesion: 0.27
Nodes (15): tv_runtime_dep_packages(), fail(), fcitx_profile(), new_home(), run_xtask(), scenario_install(), scenario_portable(), stop_session_daemon() (+7 more)

### Community 559 - "Commands"
Cohesion: 0.06
Nodes (10): ASSIST_CHECK_COST_US, ASSIST_STATE_KEY, Caps, Commands, KeyContext, POOL_MAX_CAP, POOL_MAX_STRINGS, Session (+2 more)

### Community 560 - "jobs"
Cohesion: 0.20
Nodes (10): name, needs, runs-on, timeout-minutes, jobs, e2e-desktop, linux-adapters, name (+2 more)

### Community 561 - "[0.2.0] — 2026-09-30"
Cohesion: 0.22
Nodes (9): [0.2.0] — 2026-09-30, Added, Added (macOS — Farch-4), Added (trước đó), Changed, Fixed, Fixed, Fixed (review vòng 3 — trước tag v0.2.0) (+1 more)

### Community 562 - "smoke-legacy-lts"
Cohesion: 0.22
Nodes (9): APT_ARCHIVE, DISTRO_IMAGE, smoke-legacy-lts, name, needs, runs-on, steps, timeout-minutes (+1 more)

### Community 563 - "msix_identity_name"
Cohesion: 0.22
Nodes (9): msix_identity_name, default, description, required, on, push, workflow_dispatch, tags (+1 more)

### Community 564 - "publish"
Cohesion: 0.22
Nodes (9): publish, permissions, contents, id-token, if, needs, permissions, runs-on (+1 more)

### Community 566 - "spikes/README.md"
Cohesion: 0.25
Nodes (5): Chạy, Danh mục, English, Luật spike (bổ sung G1–G23), spikes/ — mã thăm dò (không phát hành)

### Community 567 - "rules_mac.rs"
Cohesion: 0.16
Nodes (12): probe_focused_element(), FieldContext, SecurityState, AxSnapshot, classify(), first_hint(), is_terminal_hint(), MacProbeResult (+4 more)

### Community 568 - "toggle_and_batch.rs"
Cohesion: 0.23
Nodes (5): kd(), ku(), sf2_standalone_ctrl_tap_gioi_han_400ms_r2_143(), sf2_toggle_ctrl_shift_space_va_capslock_adr011_va_debounce_250ms(), sf2_toggle_huy_khi_co_phim_khac_alt_super_hoac_focus_reset()

### Community 569 - "rsi5_rejection_penalty.rs"
Cohesion: 0.19
Nodes (21): opts_math(), opts_plain(), type_stream(), type_stream_with_strategy(), view1_math_researcher_latex_paper_and_delimiters(), view2_student_math_physics_chemistry_normal_mode(), view3_bilingual_vi_default_wins_vs_unikey_undo_en_wins(), view3_scientific_dev_terms_continuations_and_unikey_habits() (+13 more)

### Community 570 - "include"
Cohesion: 0.25
Nodes (8): apt_archive, de, image, label, mode, pkgs, tag, include

### Community 571 - "EN"
Cohesion: 0.14
Nodes (13): Analysis (input to Part 2), Baseline numbers (Windows x86_64 dev machine, `--release`, held-out VI 6,598 / EN 2,556 keys), EN, Kiểm thử Phần 1, Part 1 testing, Part 1 — the "personal learning" KPI in `textvn-bench` (P0-8 §4), Part 2 — the WEAK personal tier (design W, `core/src/post/predict.rs`), Phân tích (đầu vào Phần 2) (+5 more)

### Community 572 - "e10_emoji_session_abi.rs"
Cohesion: 0.13
Nodes (23): ime_session_emoji_accept_suggestion(), ime_session_emoji_ghost_hint(), ime_session_emoji_picker_committed_len(), ime_session_emoji_picker_query(), ime_session_emoji_picker_suggestions(), ime_session_emoticon_suggest_len(), ime_session_emoticon_suggestions(), ime_session_note_sel_fixes() (+15 more)

### Community 573 - "loop5e_abi_alloc.rs"
Cohesion: 0.20
Nodes (8): CountingAlloc, GLOBAL_ALLOC, loop5e_c_abi_khong_anh_chup_cap_phat_on_dinh(), loop5e_noi_cap_phat_imk(), note_site(), SENTENCE, session(), type_sentence()

### Community 574 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 575 - "diag.rs"
Cohesion: 0.32
Nodes (9): config_status(), count_panic_records(), diag110_am_cau_hinh_hong_khong_lo_noi_dung(), diag110_bien_thieu_tep(), diag110_duong_tom_tat_cau_hinh_hop_le(), redact_home(), summary_json(), summary_json_default() (+1 more)

### Community 576 - "save"
Cohesion: 0.20
Nodes (9): gen_app_icons_cli(), gen_store_art_cli(), gen_tray_icons_cli(), ico_eight_frames_header(), out_dir(), repo_root(), save(), encode_ico() (+1 more)

### Community 578 - "with"
Cohesion: 0.25
Nodes (8): with, if-no-files-found, key, name, path, persist-credentials, restore-keys, shared-key

### Community 579 - "doc_snapshot.rs"
Cohesion: 0.10
Nodes (25): assist_view(), bmi(), compose(), create_editor(), crop_to_visible(), EDITOR_H, editor_proc(), EDITOR_W (+17 more)

### Community 580 - "BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG"
Cohesion: 0.14
Nodes (13): BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG, Conservative decisions when the spec was open (recorded as required), EN, Kiểm thử / Testing, Làm gì, Một nguồn sự thật (G22 — không sao chép logic), Quyết định conservative khi spec không chốt (ghi rõ theo yêu cầu), Single source of truth (G22 — no copied logic) (+5 more)

### Community 582 - "EN"
Cohesion: 0.14
Nodes (13): 17a — done, 17a — đã làm, 17b-1 — chữ trước caret + timer + chữ mờ từ lệnh session, 17b-1 — text before caret + timers + ghost from session commands, 17b-2 — assistant list + IPC from session commands, 17b-2 — bảng Trợ lý + IPC từ lệnh session, 17c — session điều khiển TSF MẶC ĐỊNH, 17c — the session drives TSF BY DEFAULT (+5 more)

### Community 583 - "RSI-1 — Bench KSR-oracle / Bench KSR-oracle"
Cohesion: 0.50
Nodes (3): EN, RSI-1 — Bench KSR-oracle / Bench KSR-oracle, VI

### Community 584 - "DocModel"
Cohesion: 0.32
Nodes (5): DOC_MAX_BYTES, DocModel, gioi_han_byte_cat_dung_bien_ky_tu(), khong_biet_khi_doi_caret_chord_enter_xoa_qua(), nen_cong_commit_phim_forward_tru_xoa()

### Community 586 - "English"
Cohesion: 0.14
Nodes (13): Design & Calibration, English, Hiệu chuẩn `K` & kết quả `dream-rsi` (Windows x86_64 `--release`, không hồi quy G19c), `K` Calibration & `dream-rsi` Results (Windows x86_64 `--release`, zero G19c regressions), Kiểm thử Phần 1, Part 1 Verification, Part 2b — persisting the penalty table through config (taken over by `claude-opus-7e41b2d9`, 2026-11-29), Phạm vi Phần 1 (`textvn-core`) (+5 more)

### Community 587 - "[0.2.97] — 2026-11-29"
Cohesion: 0.22
Nodes (9): [0.2.97] — 2026-11-29, Changed, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi (+1 more)

### Community 588 - "TextVN — Hướng dẫn Math & Khoa học (Math & Science Guide)"
Cohesion: 0.20
Nodes (10): 1. Bật / tắt (Enable / Disable), 2. Layer A — Leader chords (phím leader `` ` ``), 3. Layer B — AltGr (tùy chọn), 4. Alias tiếng Việt (gõ `\tên` + Space), 5. Template động, 6. Tính nhanh `=expr=`, 7. Bypass ngữ cảnh — tiếng Việt không bị phá, 8. Dán công thức thông minh (Ctrl+Alt+V) (+2 more)

### Community 589 - "Op"
Cohesion: 0.15
Nodes (11): ImkPlanner, Op, clearMarkedState, deleteBackward, insertAtCaret, insertAtMarkedRange, insertAtSelection, resetEngine (+3 more)

### Community 590 - ".new"
Cohesion: 0.10
Nodes (31): ArcDict, build_candidates_cli(), cli(), comma_join(), comma_sorted_join(), EngineDict, fetch_cache_bytes(), gen_en_tatoeba_cli() (+23 more)

### Community 591 - "RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate"
Cohesion: 0.50
Nodes (3): EN, RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate, VI

### Community 592 - "apply"
Cohesion: 0.25
Nodes (4): apply(), apply_with_undo(), expansion(), q()

### Community 593 - "Vec"
Cohesion: 0.22
Nodes (11): collect_linux_diagnostics(), collect_macos_diagnostics(), collect_windows_diagnostics(), detect_apple_vi_input_sources(), detect_linux_im_env_mismatch(), detect_other_vi_tips(), DiagnosticItem, e70_detect_other_vi_tips_from_user_profile_values() (+3 more)

### Community 594 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 595 - "P3-6 — TEST PLAN (Linux) — Solution chi tiết"
Cohesion: 0.18
Nodes (10): 1. Ma trận test, 2. Corpus Linux — `corpus/linux/` (mục tiêu ≥ 300 case, định dạng `P0-4`), 3. App matrix Linux (20 app — đủ 3 framework), 4.1 Smoke (PR), 4. AT-SPI driver — `tools/linux/atspi-driver`, 5. Perf (ngưỡng — `PLAN §5.5`), 6. Release gate (RC Linux), 7. Manual checklist (trước RC — ghi `docs/release/rc-checklist-linux.md`) (+2 more)

### Community 596 - "BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)"
Cohesion: 0.14
Nodes (12): 1.1. Hiện trạng Git & Trạng thái nhánh, 1.2. Nhận định từ Chuyên gia Kiểm toán, 1. TỔNG QUAN TÌNH TRẠNG REPOSITORY & CÁC COMMIT MỚI NHẤT, 5.1. Ký số Windows (Authenticode qua SignPath Foundation / Azure Trusted Signing), 5.2. Ký số & Notarization macOS (Apple Developer ID Application & Installer), 5.3. Ký số & Phân phối Linux (GPG, PPA, COPR, AUR, Flatpak), 5. LỘ TRÌNH KÝ SỐ CHÍNH THỨC & SẴN SÀNG CHO MỌI NGƯỜI DÙNG, 6. PHƯƠNG ÁN XỬ LÝ TRIỆT ĐỂ (STEP-BY-STEP REMEDIATION BLUEPRINT) (+4 more)

### Community 597 - "EN"
Cohesion: 0.17
Nodes (11): ARM-W5 — E2E ma trận tiến trình (gõ TSF thật đa kiến trúc), Bằng chứng & giới hạn còn lại (cho `ARM-W5b`), EN, Evidence & remaining limitation (handed off to `ARM-W5b`), Goal (P0-7 acceptance), Kết hợp với E89, Làm gì, Mục tiêu (Acceptance P0-7) (+3 more)

### Community 598 - "WIN-008 — Báo cáo kiểm tra tên và không gian tên "TextVN""
Cohesion: 0.22
Nodes (5): 1. Mục tiêu và phạm vi kiểm tra, 2. Kết quả kiểm tra chi tiết theo kênh, 3. Khác biệt và đối chiếu với các bộ gõ tiền nhiệm, 4. Quyết định & Kết luận, WIN-008 — Báo cáo kiểm tra tên và không gian tên "TextVN"

### Community 599 - "appdb.v1.schema.json"
Cohesion: 0.25
Nodes (7): additionalProperties, $comment, $id, required, $schema, title, type

### Community 600 - "macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h"
Cohesion: 0.12
Nodes (16): ime_assist_result, abi_version, count, issues, ime_document_report, ime_emoji_picker, ime_instance, ime_os_spell (+8 more)

### Community 601 - "ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`)"
Cohesion: 0.18
Nodes (10): ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`), Bằng chứng cuối (G23 dry-run), English, English — Post-review fix (G22, 2026-11-28), Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi (+2 more)

### Community 602 - "00-INDEX.md"
Cohesion: 0.07
Nodes (21): 1. Một nguồn sự thật: `coordination/board.jsonl`, 2. Định danh agent, 3. Quy tắc giao nhận việc (R1–R20), 4. Mảnh ghi chú phát hành `coordination/changes/<TASK>.md`, 5. Ví dụ một vòng, coordination/ — giao nhận việc & thông báo giữa các agent (G21), 0. Tài liệu cho người dùng & phát hành, 1. Trạng thái các phần (+13 more)

### Community 603 - "SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5)"
Cohesion: 0.50
Nodes (3): English, SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5), Tiếng Việt

### Community 604 - "[0.2.64] — 2026-11-04"
Cohesion: 0.50
Nodes (4): [0.2.64] — 2026-11-04, Added, Changed, Fixed

### Community 606 - "P0-10 — Plan + solution thực thi cho 5 đề xuất đã CHỐT (HY-PLAN-2026-12-01 → A)"
Cohesion: 0.15
Nodes (12): 1. HY-P0-9 — Đưa P0-9 thành các task chính thức trên board, 2. HY-GNOME-WL — Ca e2e GNOME Wayland thật (COMPAT-3 phần còn thiếu), 3. HY-AUTOBASE — Tự động commit baseline perf từ CI artifact, 4. HY-KDE-WL — KDE Plasma Wayland thật (nếu khả thi), 5. HY-B23 — Xác nhận đóng B23, Cập nhật 2026-12-01: HY-AUTOBASE DONE (main 1f308534), Cập nhật 2026-12-01 (HY-KDE-WL): giới hạn môi trường thật, đã lên main (40c8571b), Cập nhật 2026-12-01 (sau vòng 1): HY-GNOME-WL đã lên main ở trạng thái "giới hạn môi trường" (+4 more)

### Community 607 - "PickerLayout"
Cohesion: 0.43
Nodes (4): PickerLayout, .BROWSER, .GRID, .LIST

### Community 608 - "EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB)"
Cohesion: 0.18
Nodes (10): EMOJI-1 (core) + fix fuzz/perf từ CI, EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB), EMOJI-4 (cùng nhánh) + perf gate, Fix review claude-opus-7e41b2d9 (2026-12-02T05:10Z), Kết quả local, Perf fix lan 2 (CI arm64 van +11.8% sau lan 1), Perf fix triet de (CI windows-arm64 ime_key +11.8%), Pull model (perf arm64 con +12%) (+2 more)

### Community 609 - "[0.2.116] — 2026-12-08"
Cohesion: 0.29
Nodes (7): [0.2.116] — 2026-12-08, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 610 - "3.1. Lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift trên cả 3 hệ điều hành"
Cohesion: 0.22
Nodes (9): 3.1. Lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift trên cả 3 hệ điều hành, 3.2. Lỗi gõ chữ bị gạch chân (Underline / Preedit Artifacts) trên Windows, macOS và Linux, 3.3. Vấn đề phải chạy bằng quyền Administrator mới đăng ký được TSF trên Windows 11, 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU, A. Trên Windows: Hiện tượng "Toggle Đôi" (Double-Toggle Race Condition), A. Trên Windows: Thiếu sót đăng ký Display Attribute Provider với Category Manager, B. Trên macOS: Cấu hình `non_preedit` bị bỏ quên trong IMK, C. Trên Linux: Chỉ sử dụng Client Preedit tiêu chuẩn (+1 more)

### Community 611 - "AGENTS.md — luật bắt buộc cho MỌI agent làm việc trong repo TextVN"
Cohesion: 0.33
Nodes (5): 0. Đọc trước khi làm bất cứ việc gì (trình tự), 1. Luật không được phá (vi phạm = task chưa xong), 2. Chiến lược phát hành — các mốc bắt buộc theo thứ tự, 3. Kiến trúc & ràng buộc kỹ thuật cốt lõi, AGENTS.md — luật bắt buộc cho MỌI agent làm việc trong repo TextVN

### Community 612 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 613 - "ImkStrategy"
Cohesion: 0.12
Nodes (6): ALL_STRATEGIES, ImkHost, MarkedChange, MAX_MARKED_GRAPHEMES, output_strategy(), ImkStrategy

### Community 614 - "COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`"
Cohesion: 0.20
Nodes (9): COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`, English, English — Post-review fixes (2026-11-28), Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi, Verification (+1 more)

### Community 615 - "◻ Đề xuất tính năng (ưu tiên theo giá trị user)"
Cohesion: 0.20
Nodes (9): A. Hoàn thiện User Style Profile (P7) — vòng tiếp theo, B. Prediction chất lượng cao hơn, C. Ổn định hệ thống, D. Trải nghiệm văn phòng (persona tiếp theo), E. Chất lượng nội bộ, Thứ tự đề xuất (nếu duyệt), ✅ Đã thực hiện (0.2.65 + vòng 56), ◻ Đề xuất tính năng (ưu tiên theo giá trị user) (+1 more)

### Community 616 - "ffi/include/textvn_ffi.h"
Cohesion: 0.12
Nodes (16): ime_assist_result, abi_version, count, issues, ime_document_report, ime_emoji_picker, ime_instance, ime_os_spell (+8 more)

### Community 617 - "QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates"
Cohesion: 0.29
Nodes (7): EN, QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates, Review QA-106 @ claude/qa105 — claude-opus-7e41b2d9 (tự review, chờ review độc lập D18) — 2026-12-04, Review đúng-sai lần 2 @ 1b129df5 — `/code-review` (tác nhân review riêng, chưa có agent khác hoạt động) — 2026-12-04, Tự review G29 / G29 self-review, VI, qa106_menu_chi_mot_muc_emoji_mo_bang_day_du()

### Community 618 - "[0.2.94] — 2026-11-27"
Cohesion: 0.29
Nodes (7): [0.2.94] — 2026-11-27, Changed, Kiểm thử / Testing, Process, Quy trình / Process, Testing, Thay đổi / Changed

### Community 619 - "DoctorReport"
Cohesion: 0.28
Nodes (6): collect_macos_env_summary(), DoctorReport, e69_markdown_report_renders_diagnostics_safely(), MacOsEnvSummary, parse_plist_string_value(), print_linux_env_summary()

### Community 620 - "preflight.rs"
Cohesion: 0.18
Nodes (10): baseline_path_for(), local_build_jobs(), local_time_scale(), PERF_ATTEMPTS, run(), run_perf_check(), Step, STEPS (+2 more)

### Community 621 - "style_learning_v59.rs"
Cohesion: 0.31
Nodes (12): learning_opts(), letter(), recency_khong_boost_danh_sach_count_desc_sau_load(), recency_khong_xoa_lich_su_count_cao(), recency_touch_thang_hon_count_lau_quan(), rsi_next_phrase_office_en_dung_cong_thuc(), space(), tab() (+4 more)

### Community 622 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 623 - "SessionDriver"
Cohesion: 0.12
Nodes (12): SessionCmd, SessionDriver, .isActive, Changes, E119, E119, EN, SF-18 — Session: chọn / bỏ / hoàn tác gợi ý Trợ lý + lưu hồ sơ học / Session: pick / dismiss / undo assistant suggestions + persist learning (+4 more)

### Community 624 - "emoji_browser_window.c"
Cohesion: 0.10
Nodes (14): eb_copy(), eb_on_close(), eb_on_destroy(), eb_on_pick(), eb_refresh(), eb_scroll(), eb_search_changed(), eb_switch_category() (+6 more)

### Community 625 - "ime_assist_plan"
Cohesion: 0.25
Nodes (8): ime_assist_plan, abi_version, delete_chars, delete_from, delete_glyphs, fixed_count, original_tail, replacement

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

### Community 633 - "e163_config_init_pnb.rs"
Cohesion: 0.38
Nodes (6): config_file(), e163_am_init_khong_ghi_de_tep_nguoi_dung(), e163_bien_tep_rong_van_la_da_ton_tai_va_init_lap_khong_doi(), e163_duong_init_tao_tep_toi_thieu_va_mac_dinh_cong_ty_ap_duoc(), run(), sandbox()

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

### Community 649 - "export_diagnostics_zip"
Cohesion: 0.31
Nodes (8): collect_linux_install_diag_tail(), collect_log_tail(), collect_windows_register_log_tail(), export_diagnostics_zip(), redact_paths_replaces_username(), redact_sensitive_paths(), replace_ascii_case_insensitive(), run_doctor_ext()

### Community 650 - "[0.2.100] — 2026-11-30"
Cohesion: 0.29
Nodes (7): [0.2.100] — 2026-11-30, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 651 - "ime_suggest"
Cohesion: 0.40
Nodes (5): ime_suggest, abi_version, count, items, lens

### Community 652 - "engine_boundary_fca.rs"
Cohesion: 0.35
Nodes (9): boundary_expands_dynamic_template_mat2x2(), boundary_expands_vn_alias_can(), engine_sticky(), eval_div_zero_stays_literal(), inline_eval_compact_syntax(), inline_eval_spaced_syntax(), reset_all_clears_word_buf(), type_chars() (+1 more)

### Community 653 - "ime_imk_plan"
Cohesion: 0.40
Nodes (5): ime_imk_plan, abi_version, arena, count, ops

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

### Community 663 - "loop3_ghost_cache.rs"
Cohesion: 0.36
Nodes (8): check_parity_sequence(), full_profile_words(), key_down_char(), key_up_char(), loop3_continuous_shift_fires_en_and_vi_personal_and_vn_accented(), loop3_differential_parity_corpus_and_follow_ghost_chains(), loop3_invalidation_paths_never_serve_stale_ghost(), loop3_keyup_and_modifiers_do_not_invalidate_cache()

### Community 664 - "[0.2.103] — 2026-12-02"
Cohesion: 0.29
Nodes (7): [0.2.103] — 2026-12-02, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 665 - "style_doc.rs"
Cohesion: 0.48
Nodes (6): bam_cong_tac_ghi_decided_va_ton_trong_lua_chon(), doc(), file_cu_enabled_false_chua_decided_van_bat(), mac_dinh_giu_du_lieu_hoc_va_tra_cong_tac_ve_bat(), OLD_FILE, xoa_du_lieu_hoc_giu_cong_tac_va_khoa_khac()

### Community 666 - "QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60"
Cohesion: 0.50
Nodes (3): EN, QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60, VI

### Community 667 - "test-macos-universal-gate.sh"
Cohesion: 0.60
Nodes (4): ng(), ok(), test-macos-universal-gate.sh script, TEXTVN_UNI_LIPO

### Community 668 - "Dict"
Cohesion: 0.11
Nodes (20): cmd_check_dlopen(), probe_dlopen(), Broker, Dict, dlopen(), dlsym(), EnchantBroker, EnchantDict (+12 more)

### Community 669 - "rsi3b_decay.rs"
Cohesion: 0.39
Nodes (6): count(), profile(), rsi3b_doi_chu_de_tu_moi_vuot_tu_cu_bo_hang(), rsi3b_dung_lai_reset_idle_khong_dung_thi_chia_doi_sau_moi_chu_ky(), rsi3b_idle_qua_tep_cau_hinh_va_tep_cu_khong_co_idle(), with_idle()

### Community 670 - "Option"
Cohesion: 0.27
Nodes (11): append_at(), decode(), lock_board_merged(), LockedBoard, open_locked(), read_all(), read_hex4(), read_str() (+3 more)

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

### Community 675 - "pred_2_phrase_chain.rs"
Cohesion: 0.49
Nodes (8): opts_en(), opts_vi(), pred2_boundary_4word_len32_vs_5word_and_diacritic_styles(), pred2_negative_guards_url_terminal_secure_disabled_and_rejection(), pred2_positive_4word_learning_and_tab_accept_bigram_learning(), pred2_positive_personal_chaining_max_chain_and_context_prefix_vi_en(), press_char(), type_str()

### Community 676 - "emoji_accept.rs"
Cohesion: 0.32
Nodes (11): am_khong_co_goi_y_thi_khong_sinh_lenh_sua(), CFG, commit_text(), delete_before(), duong_accept_emoticon_chi_xoa_phan_da_commit_ca_linux_va_imk(), duong_accept_picker_theo_os_linux_commit_het_imk_con_preedit(), key(), last_preedit() (+3 more)

### Community 677 - "ime_session_out"
Cohesion: 0.40
Nodes (5): ime_session_out, abi_version, arena, cmds, count

### Community 678 - "[0.2.104] — 2026-12-02"
Cohesion: 0.29
Nodes (7): [0.2.104] — 2026-12-02, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 679 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 680 - "[0.2.105] — 2026-12-04"
Cohesion: 0.29
Nodes (7): [0.2.105] — 2026-12-04, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 682 - "mask.rs"
Cohesion: 0.36
Nodes (7): che_email(), che_url(), expand_non_space(), expand_word(), is_word_char(), masked_ranges(), masked_ranges_chars()

### Community 683 - "lines"
Cohesion: 0.18
Nodes (15): board_bak_am_khong_thieu_dong_thi_giu_nguyen_tung_byte(), board_bak_bien_tep_rong_dau_tep_trung_dong_va_crlf(), board_bak_duong_khoi_phuc_dong_bi_reset_go_dung_thu_tu(), board_bak_io_pnb_append_tu_khoi_phuc_va_ban_sao_la_tap_cha(), cargo_subcommand_args(), check_dor(), duplicate_lines(), lines() (+7 more)

### Community 684 - "[0.2.111] — 2026-12-06"
Cohesion: 0.29
Nodes (7): [0.2.111] — 2026-12-06, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 685 - "SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate"
Cohesion: 0.33
Nodes (5): Done, EN, SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate, VI, Đã làm

### Community 686 - "r2_168_unikey_oracle_linux.rs"
Cohesion: 0.38
Nodes (4): CASES, r2_168_170_matches_unikey_oracle_or_documented_policy(), run(), type_stream()

### Community 687 - "textvn_core"
Cohesion: 0.16
Nodes (7): type_stream(), down(), Lcg, LETTERS, opts_variant(), r2_173_chu_mo_bang_tab_that_o_moi_phim_fuzz(), SEEDS

### Community 689 - "mac_corpus_cases.rs"
Cohesion: 0.49
Nodes (8): all_cases(), bs(), case(), CorpusCase, du_nhom_case_theo_p2_5(), imk(), tap(), ten_case_la_duy_nhat_va_dung_chuan()

### Community 690 - "abi_invariants.rs"
Cohesion: 0.09
Nodes (23): fill_result(), ime_key(), ime_key_v1, abi_invariants_giu_duoi_input_ngau_nhien(), apply_doc(), assert_sane(), config_paths_fail_open_va_khong_echo_text(), new_result() (+15 more)

### Community 691 - "field-detect/tests/parity_c_swift.rs"
Cohesion: 0.29
Nodes (3): C_SRC, SWIFT_CTRL, SWIFT_FD

### Community 692 - "BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)"
Cohesion: 0.15
Nodes (13): 1.1. Hiện trạng Git & Trạng thái nhánh, 1.2. Nhận định từ Chuyên gia Kiểm toán, 1. TỔNG QUAN TÌNH TRẠNG REPOSITORY & CÁC COMMIT MỚI NHẤT, 5.1. Ký số Windows (Authenticode qua SignPath Foundation / Azure Trusted Signing), 5.2. Ký số & Notarization macOS (Apple Developer ID Application & Installer), 5.3. Ký số & Phân phối Linux (GPG, PPA, COPR, AUR, Flatpak), 5.4. MA TRẬN ĐỐI CHIẾU TOÀN DIỆN 3 NỀN TẢNG (WINDOWS · MACOS · LINUX), 5. LỘ TRÌNH KÝ SỐ CHÍNH THỨC & SẴN SÀNG CHO MỌI NGƯỜI DÙNG (+5 more)

### Community 693 - "E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI"
Cohesion: 0.50
Nodes (3): E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI, EN, VI

### Community 694 - "P1-3 — STRATEGY ENGINE & APP PRESET trên Windows (WS4)"
Cohesion: 0.25
Nodes (7): 2. Bảng UIA → `IME_FIELD_*` (rules_engine: `field-detect/src/rules_win.rs`), 3. App preset mặc định — `data/appdb.default.json` (phần Windows), 4. Override & state người dùng (nhắc lại P0-3 §3.1 + §4), 5. Tích hợp với adapter — API nội bộ chung, 6. Test & bằng chứng, 7. Mapping task, P1-3 — STRATEGY ENGINE & APP PRESET trên Windows (WS4)

### Community 698 - "[0.2.99] — 2026-11-30"
Cohesion: 0.29
Nodes (7): [0.2.99] — 2026-11-30, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 699 - "Spike WIN-004 — UIA latency & IsPassword (`spikes/uia-probe`)"
Cohesion: 0.22
Nodes (9): §1.1 Chạy lại từ repo — validate reproduce (09:53 cùng ngày, n=20), 1. Bảng ms/query — 10 phần tử (n=20/query), 2. Property cold/warm, 3. ControlType id — ground truth runtime (39 static, dump bằng `controltype_ids.ps1`), 4. Findings `S4-{n}` (không xóa — bổ sung `docs/specs/win-test-common-errors.md` khi là lỗi script), 5. Kết luận cache strategy (acceptance `P1-3 §2`), 6. Limitation & follow-up, 7. Reproduce (+1 more)

### Community 700 - "[0.2.91] — 2026-11-26"
Cohesion: 0.40
Nodes (5): [0.2.91] — 2026-11-26, Changed, Cải thiện giao diện / Changed, Kiểm thử / Testing, Testing

### Community 701 - "P2-3 — AX FIELD DETECT & APP PRESET (macOS) — Solution chi tiết"
Cohesion: 0.25
Nodes (7): 2. Bảng AX → `IME_FIELD_*` (module `FieldDetect.swift`, mirror `P1-3 §2`), 3. App preset mặc định — `data/appdb.default.json` (phần macOS), 4. Override & state (khớm `P0-3 §3.1` — cùng bảng với `P1-3 §4`, khác path macOS), 5. API nội bộ (dùng chung IMK + tap), 6. Test, 7. Task, P2-3 — AX FIELD DETECT & APP PRESET (macOS) — Solution chi tiết

### Community 702 - "setup_button_per_os.rs"
Cohesion: 0.46
Nodes (6): catalog(), OSES, setup_khong_lan_thanh_phan_giua_cac_he_dieu_hanh(), setup_nhan_khac_nhau_va_chu_loi_chi_o_linux(), setup_nut_moi_he_dieu_hanh_co_nhan_goi_y_va_bai_huong_dan_goi_dung_ten(), vi_of()

### Community 703 - "Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất"
Cohesion: 0.50
Nodes (4): 0.2.13 — EN/VI đa nền tảng + fix macOS nuốt từ điển, 0.2.14 — DPI gốc + UI thống nhất + common errors, Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất, Phát hành + xác minh máy chủ repo

### Community 704 - "SETUP-OS — nút "Cài & bật" trong **Hướng dẫn** đổi theo hệ điều hành"
Cohesion: 0.47
Nodes (5): tv_pick_input_method_tool(), on_setup_input_method(), make_tool(), test_pick_input_method_tool(), SETUP-OS — nút "Cài & bật" trong **Hướng dẫn** đổi theo hệ điều hành

### Community 705 - "[0.2.96] — 2026-11-28"
Cohesion: 0.40
Nodes (5): [0.2.96] — 2026-11-28, Added, Changed, Thay đổi / Changed, Thêm / Added

### Community 706 - "Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon)"
Cohesion: 0.29
Nodes (7): Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon), Icon — trả lời câu hỏi "Linux/macOS đã có icon như Windows chưa?", Kiểm chứng chạy trên host Windows (2026-10-01, sau toàn bộ thay đổi), Phát hành — v0.2.3 đã publish (release candidate, chưa ký số), Quy trình phát hành mới, Sửa theo audit vòng 1 — GitHub Actions (5 major + minors), Sửa theo audit vòng 1 — đăng ký TSF (3 major + 7 minor)

### Community 707 - "SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi)"
Cohesion: 0.50
Nodes (3): English, SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi), Tiếng Việt

### Community 708 - "SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`), VI

### Community 709 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 710 - "3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU"
Cohesion: 0.22
Nodes (9): 3.1. Lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift trên cả 3 hệ điều hành, 3.2. Lỗi gõ chữ bị gạch chân (Underline / Preedit Artifacts) trên Windows, macOS và Linux, 3.3. Vấn đề phải chạy bằng quyền Administrator mới đăng ký được TSF trên Windows 11, 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU, A. Trên Windows: Hiện tượng "Toggle Đôi" (Double-Toggle Race Condition), A. Trên Windows: Thiếu sót đăng ký Display Attribute Provider với Category Manager, B. Trên macOS: Cấu hình `non_preedit` bị bỏ quên trong IMK, C. Trên Linux: Chỉ sử dụng Client Preedit tiêu chuẩn (+1 more)

### Community 711 - "Văn phong tài liệu cho người dùng"
Cohesion: 0.29
Nodes (7): 1. Viết cho ai, 2. Nên, 3. Tránh, 4. CHANGELOG, 5. Chữ trong giao diện (không chỉ tài liệu), 6. Tự kiểm trước khi commit, Văn phong tài liệu cho người dùng

### Community 712 - "T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006"
Cohesion: 0.29
Nodes (7): LNX-020 · Addon skeleton + lifecycle (M) — `P3-2 §3`, LNX-021 · keyEvent → PASS (M) — `P3-2 §4`, LNX-022 · Preedit + commit + word boundary (L) — `P3-2 §5`, LNX-023 · SelectionReplace + BackspaceType/surrounding (M) — `P3-2 §5`, LNX-024 · focus/commit-before-hide (M) — `P3-2 §3`, LNX-025 · Framework switch + chống đôi (M) — `P3-2 §7`, T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006

### Community 713 - "SEL-3a — Windows TSF + CUAS kiểm tra toàn bộ vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, SEL-3a — Windows TSF + CUAS kiểm tra toàn bộ vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`), VI

### Community 714 - "BIZ-4 — Bảng xu hướng KPI chỉ hiện bản khác biệt vượt trội / KPI trend shows only releases with an outstanding difference"
Cohesion: 0.50
Nodes (3): BIZ-4 — Bảng xu hướng KPI chỉ hiện bản khác biệt vượt trội / KPI trend shows only releases with an outstanding difference, EN, VI

### Community 715 - "T0 — Spike & môi trường (tuần 1–2)"
Cohesion: 0.20
Nodes (10): LNX-001 · Môi trường build Linux (S, dep: —), LNX-002 · SPIKE: IBus engine C tối thiểu (L, dep: LNX-001) — **chặn WS1**, LNX-003 · SPIKE: link `libtextvn_ffi.a` từ C và C++ (M, dep: LNX-001) — **RL10**, LNX-004 · SPIKE: keyval/shift + selection + surrounding (M, dep: LNX-002) — **RL1/RL5**, LNX-005 · SPIKE: AT-SPI + a11y permission (M, dep: LNX-002), LNX-006 · SPIKE: Fcitx5 addon API + version pin (L, dep: LNX-003) — **RL2**, LNX-007 · SPIKE: XGrabKeyboard + XTEST glyph + Wayland detect (L, dep: LNX-001) — **RL3/B10**, LNX-008 · SPIKE: GHA xvfb + AT-SPI trên runner (M, dep: LNX-002/005) (+2 more)

### Community 716 - "ime_result"
Cohesion: 0.20
Nodes (10): ime_result, abi_version, action, cursor_left, delete_count, flags, insert, insert_len (+2 more)

### Community 717 - "T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005"
Cohesion: 0.29
Nodes (7): LNX-030 · `lc_field_detect` R1–R10 + mock tests (M) — `P3-4 §2`, LNX-031 · Cache + AT-SPI event invalidate + budget (M), LNX-032 · Preset 20 app + corpus ≥ 40 case (M) — `P3-4 §3`, LNX-033 · Appdb loader + `ime_appdb_verify` (S) — P0-2 §1, không viết lại, LNX-034 · Override chain `P3-4 §6` (path Linux) (M), LNX-035 · `doctor` env matrix + framework auto (M) — `P3-4 §7`, `P3-5 §6`, T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005

### Community 718 - "P7 — User Style Profile: DFMEA + DRBFM (vòng 54)"
Cohesion: 0.29
Nodes (6): 0. Thiết kế tóm tắt (Design Intent), 1. DFMEA (Design Failure Mode and Effects Analysis), 2. DRBFM (Design Review Based on Failure Mode), 3. Quyết định mở cho chủ repo (câu hỏi), 4. Đề xuất tối ưu thu được khi audit (thêm theo yêu cầu chủ repo), P7 — User Style Profile: DFMEA + DRBFM (vòng 54)

### Community 719 - "4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)"
Cohesion: 0.29
Nodes (7): 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX), Phát hiện W-01: Hook bàn phím toàn cục `WH_KEYBOARD_LL` trong Tray, Phát hiện W-02: Lỗ hổng nâng quyền Portable UAC, Phát hiện W-03: Sửa đổi Registry Windows Hotkey thiếu hoàn trả, Phát hiện W-04: Thiếu kiểm soát truy cập (DACL) trên Named Pipe IPC, Phát hiện W-05: Đóng gói MSIX và bài toán Full-Trust, Phát hiện W-06: Điểm mù kiến trúc 32-bit WOW64 — Zalo PC và toàn bộ ứng dụng x86 không thể nạp TSF DLL 64-bit

### Community 720 - "Spike WIN-005 — WH_KEYBOARD_LL + SendInput + UIA trên GHA (`spikes/hook-probe`)"
Cohesion: 0.29
Nodes (6): 1. Bảng kết quả — Local vs GHA (n=1 mỗi dòng, 3 lần dispatch GHA), 2026-11-27 — mở lại thành SPK-RUNNER (ma trận runner hiện tại), 2. Findings `S5-{n}` (không xóa), 3. Quyết định nightly (acceptance `P1-5 §1/§5`), 4. Reproduce, Spike WIN-005 — WH_KEYBOARD_LL + SendInput + UIA trên GHA (`spikes/hook-probe`)

### Community 721 - "resolve_baseline_path"
Cohesion: 0.29
Nodes (4): json_str(), num_str(), resolve_baseline_path(), validate_baseline()

### Community 722 - "ime_session_event"
Cohesion: 0.20
Nodes (10): ime_session_event, abi_version, arg, ch, kind, mods, now_ms, text (+2 more)

### Community 723 - "String"
Cohesion: 0.04
Nodes (22): EmojiBrowserModel, .body, Item, PolicyLock, View, UiSettingsModel, UiSettingSpec, UiStrings (+14 more)

### Community 724 - "PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms)"
Cohesion: 0.50
Nodes (3): EN, PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms), Review round 2 (CHAN-1 + CHAN-2)

### Community 725 - "macos-signing-keychain.sh"
Cohesion: 0.53
Nodes (8): available(), cleanup(), emit(), identity_matching(), import_p12(), self_test(), setup(), macos-signing-keychain.sh script

### Community 726 - "G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast"
Cohesion: 0.50
Nodes (3): EN, G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast, VI

### Community 727 - "e168_ui_hints_match_rules.rs"
Cohesion: 0.48
Nodes (4): catalog(), e168_chu_huong_dan_go_tat_co_cach_bung_va_gioi_han_dung(), e168_chu_huong_dan_tu_dien_en_khop_luat(), vi_of()

### Community 728 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 729 - "2. Phương pháp"
Cohesion: 0.33
Nodes (6): 2.1 Quần thể, 2.2 Lấy mẫu, 2.3 Gán nhãn tay (không lấy output engine), 2.4 Kiểm chứng "bộ nhớ" bằng chính engine, 2.5 Quy ước tiền tố `~` (mở rộng có kiểm soát), 2. Phương pháp

### Community 730 - ".run"
Cohesion: 0.32
Nodes (3): ApplySelectionFixSession_Impl, SelectionCheckSession_Impl, TranscodeSession_Impl

### Community 731 - "ime_context"
Cohesion: 0.22
Nodes (9): ime_context, abi_version, app_id, caps, element_name, enabled, field_role, hint (+1 more)

### Community 732 - "ime_session_event"
Cohesion: 0.20
Nodes (10): ime_session_event, abi_version, arg, ch, kind, mods, now_ms, text (+2 more)

### Community 733 - "wayland-im-e2e.sh"
Cohesion: 0.36
Nodes (6): run_case(), wayland-im-e2e.sh script, start_im(), stop_im(), WAYLAND_DISPLAY, XDG_RUNTIME_DIR

### Community 734 - "Option"
Cohesion: 0.30
Nodes (8): guard_decision(), GuardAction, is_valid_pfn(), parse_install_args(), parse_relay_args(), parse_version_quad(), prunable_version_dir(), version_from_package_full_name()

### Community 735 - "[0.2.112] — 2026-12-07"
Cohesion: 0.29
Nodes (7): [0.2.112] — 2026-12-07, Changed, Dành cho người phát triển, For developers, Mới, New, Thay đổi

### Community 736 - "ime_key"
Cohesion: 0.22
Nodes (9): ime_key, abi_version, ch, is_injected, is_repeat, key_down, mods, _reserved (+1 more)

### Community 737 - "T5 — Tray / Settings / Packaging (tuần 11–14)"
Cohesion: 0.25
Nodes (8): LNX-050 · Tray SNI + menu 9 mục + single instance (M) — `P3-5 §1`, LNX-051 · IPC server + watcher + health (L) — `P3-5 §2/§4`, LNX-052 · Settings GTK4 6 tab + parity checklist (L) — `P3-5 §3`, LNX-053 · systemd user unit + config init + hot-reload (M), LNX-054 · `.deb` cài/gỡ sạch (L) — `P3-5 §5`, LNX-055 · `doctor` full (M) — `P3-5 §6`, LNX-056 · Update-notify + `.rpm` + AUR (M) — `P3-5 §7/§8`, T5 — Tray / Settings / Packaging (tuần 11–14)

### Community 738 - "T6 — Test & hardening (tuần 15–18)"
Cohesion: 0.25
Nodes (8): LNX-060 · AT-SPI driver `tools/linux/atspi-driver` (L) — `P3-6 §4`, LNX-061 · Targets JSON 12 app (cùng format 3 OS) (M), LNX-062 · Perf bench + `perf/baseline-linux.json` (M) — `P3-6 §5`, LNX-063 · Soak 24h script × 2 (X11 + Wayland VM) (M), LNX-064 · CI jobs linux + dist matrix (M) — `P3-6 §8`, LNX-065 · Fuzz + ASan/valgrind job (S), LNX-066 · Security + license checklist Phần 3 (M) — Handbook §8 + audit x11 (P3-3 §7), T6 — Test & hardening (tuần 15–18)

### Community 741 - "ime_key"
Cohesion: 0.22
Nodes (9): ime_key, abi_version, ch, is_injected, is_repeat, key_down, mods, _reserved (+1 more)

### Community 742 - "E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches"
Cohesion: 0.50
Nodes (3): E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches, EN, VI

### Community 743 - "textvn_config"
Cohesion: 0.13
Nodes (13): decay_count_lon_giam_nua(), ho_so_nho_khong_prune(), merge_delta_va_prune(), prune_mot_lan_khi_ho_so_truong_thanh(), words(), rsi6_ho_so_engine_sau_drain_khop_ho_so_config_luu(), words(), key() (+5 more)

### Community 744 - "LOOP-5 — 0 cấp phát heap khi gõ tiếng Việt (đường nóng `KeyDown`) / Zero heap allocations while typing Vietnamese"
Cohesion: 0.50
Nodes (3): EN, LOOP-5 — 0 cấp phát heap khi gõ tiếng Việt (đường nóng `KeyDown`) / Zero heap allocations while typing Vietnamese, VI

### Community 745 - "LOOP-5b — 0 cấp phát cho Backspace trong từ và ranh giới khôi phục tiếng Anh / Zero allocations for in-word Backspace and English-restore boundaries"
Cohesion: 0.50
Nodes (3): EN, LOOP-5b — 0 cấp phát cho Backspace trong từ và ranh giới khôi phục tiếng Anh / Zero allocations for in-word Backspace and English-restore boundaries, VI

### Community 746 - "ime_assist_plan"
Cohesion: 0.25
Nodes (8): ime_assist_plan, abi_version, delete_chars, delete_from, delete_glyphs, fixed_count, original_tail, replacement

### Community 747 - "LOOP-5f — 0 cấp phát trên đường IMK (macOS) / Zero allocations on the IMK (macOS) path"
Cohesion: 0.50
Nodes (3): EN, LOOP-5f — 0 cấp phát trên đường IMK (macOS) / Zero allocations on the IMK (macOS) path, VI

### Community 748 - "[0.2.101] — 2026-11-30"
Cohesion: 0.40
Nodes (5): [0.2.101] — 2026-11-30, Changed, Fixed, Sửa lỗi, Thay đổi

### Community 749 - "emoji_search_vi_e156.rs"
Cohesion: 0.29
Nodes (4): vi_display_keywords(), e156_am_chu_thich_khong_lap_cum_khong_thuc_the_xml(), e156_duong_moi_emoji_tim_duoc_bang_tu_khoa_viet_dau_tien(), first_vi_word()

### Community 750 - "[0.2.3] — 2026-10-01"
Cohesion: 0.33
Nodes (6): [0.2.3] — 2026-10-01, Added, Changed (CI — audit GitHub Actions, 5 major), Fixed (Windows), Fixed (đăng ký TSF — audit vòng sâu, 3 major), Housekeeping

### Community 751 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 752 - "say"
Cohesion: 0.17
Nodes (20): added_language_removable(), broadcast_international(), call_layout_or_tip_spec(), delete_tree(), ensure_modern_language_list(), grant_appcontainer_read(), hkey_users_relative_paths_reach_the_loaded_hive(), is_input_method_value() (+12 more)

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

### Community 757 - "T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007"
Cohesion: 0.33
Nodes (6): LNX-040 · Process skeleton + focus watch + grab per-app (M) — `P3-3 §2/§4`, LNX-041 · Callback + self-disable (M) — `P3-3 §3`, LNX-042 · Injection theo spike LNX-007 + marker (L) — `P3-3 §5/§6`, LNX-043 · Watchdog + ipc + health (M) — `P3-5 §4`, LNX-044 · Wayland guard + `docs/security/x11-grant.md` (S), T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007

### Community 758 - "ime_assist_plan"
Cohesion: 0.25
Nodes (8): ime_assist_plan, abi_version, delete_chars, delete_from, delete_glyphs, fixed_count, original_tail, replacement

### Community 759 - "e50_audit_edge.rs"
Cohesion: 0.36
Nodes (8): e50_multiple_en_words_in_sequence(), e50_no_restore_when_not_needed(), e50_restore_then_another_en_word(), e50_restore_then_immediate_typing(), e50_unikey_dd_after_restore(), e50_vietnamese_after_restore(), type_and_get(), type_keys()

### Community 762 - "[0.2.109] — 2026-12-05"
Cohesion: 0.29
Nodes (7): [0.2.109] — 2026-12-05, Dành cho người phát triển, Fixed, For developers, Mới, New, Sửa lỗi

### Community 763 - "3.4.5. Điều tra chuyên sâu lần nộp v0.2.21: Vì sao Store vẫn tiếp tục từ chối ở 3 bài kiểm tra dù đã sửa Publisher và nâng phiên bản?"
Cohesion: 0.33
Nodes (6): 1. Bằng chứng mã nguồn: Gói nộp lên Partner Center THỰC CHẤT VẪN LÀ GÓI PER-USER (Chỉ ghi vào HKCU), 2. Cơ chế thực tế của Microsoft Store Validator: Tại sao HKCU luôn bị mù trong Sandbox?, 3.4.5. Điều tra chuyên sâu lần nộp v0.2.21: Vì sao Store vẫn tiếp tục từ chối ở 3 bài kiểm tra dù đã sửa Publisher và nâng phiên bản?, 3. Lỗ hổng định danh ký tự: Nguy cơ lệch Codepoint nghiêm trọng giữa "Linh βùi" và Partner Center, 4. Nghịch lý bế tắc (Catch-22) của gói Raw Win32 EXE trên Microsoft Store, 5. Khuyến nghị dứt điểm: Dừng nộp file `.exe` và chuyển ngay sang nộp gói MSIX Full-Trust

### Community 764 - "doc_images.rs"
Cohesion: 0.29
Nodes (8): DOCS, e159_khong_anh_thua_va_khong_qua_nang(), e159_readme_vi_en_cung_bo_anh(), e159_tai_lieu_co_anh_va_anh_ton_tai(), image_refs(), read(), resolve(), root()

### Community 765 - "Spike WIN-003 — Đăng ký TIP per-user, elevation scope, `InstallLayoutOrTip`"
Cohesion: 0.33
Nodes (6): 1. Bảng scope — API nào cần elevation?, 2. Fallback đã chứng minh cho `--scope user`, 3. Kết quả verify Win+Space / registry, 4. Finding (bắt buộc áp cho impl), 5. Exit, Spike WIN-003 — Đăng ký TIP per-user, elevation scope, `InstallLayoutOrTip`

### Community 766 - "linux-arm64-distro-matrix"
Cohesion: 0.33
Nodes (6): linux-arm64-distro-matrix, name, needs, runs-on, steps, timeout-minutes

### Community 767 - "steps"
Cohesion: 0.33
Nodes (6): windows-msixbundle, name, needs, runs-on, steps, timeout-minutes

### Community 768 - "P3-4 — AT-SPI FIELD DETECT & APP PRESET (Linux) — Solution chi tiết"
Cohesion: 0.20
Nodes (9): 2. Bảng AT-SPI → `IME_FIELD_*` (module trong `linux-common/src/field_detect.c`), 3. App preset mặc định — `data/appdb.default.json` (phần Linux), 4. Permission & fallback (RL4), 5. Module dùng chung `libtextvn-linux-common.a` (C), 6. Override & state (khớm `P0-3 §3.1` — path Linux), 7. Env matrix & detect framework (dùng cho `textvn doctor` — `PLAN §5.3`), 8. Test, 9. Task (chi tiết `P3-7-TASKS.md`) (+1 more)

### Community 769 - "ime_session_cmd"
Cohesion: 0.33
Nodes (6): ime_session_cmd, arg0, arg1, kind, text_len, text_off

### Community 770 - "Option"
Cohesion: 0.17
Nodes (9): current_package_family_name(), current_package_full_name(), message_box(), open_apps_settings(), package_family_full_names(), read_package_string(), report_error(), spawn_with_desktop_app_breakaway() (+1 more)

### Community 771 - "ci-linux.yml"
Cohesion: 0.07
Nodes (25): concurrency, cancel-in-progress, group, env, CARGO_HTTP_TIMEOUT, CARGO_NET_RETRY, CARGO_TERM_COLOR, RUST_BACKTRACE (+17 more)

### Community 772 - "chord_timeout_ms"
Cohesion: 0.33
Nodes (6): $comment, default, maximum, minimum, type, chord_timeout_ms

### Community 773 - "leader_key"
Cohesion: 0.33
Nodes (6): $comment, default, maxLength, minLength, type, leader_key

### Community 774 - "E137 — apt-get trong CI có thử lại / CI apt-get retries"
Cohesion: 0.50
Nodes (3): E137 — apt-get trong CI có thử lại / CI apt-get retries, EN, VI

### Community 775 - "selection.rs"
Cohesion: 0.15
Nodes (18): clean_and_empty(), exact_output_matches_linux_c_path(), fixes_repeated_word_both_caret_ends(), hotkey_pnb(), is_selection_check_hotkey(), long_selection_over_old_cap(), mods(), plan_selection_fix() (+10 more)

### Community 776 - "LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event"
Cohesion: 0.50
Nodes (3): EN, LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event, VI

### Community 777 - "check_sentence"
Cohesion: 0.53
Nodes (5): check_sentence(), CheckKind, enough_words(), keep_issue(), word_count()

### Community 781 - "ime_imk_op"
Cohesion: 0.40
Nodes (5): ime_imk_op, arg, kind, text_len, text_off

### Community 782 - "P4-9 — REVIEW (3 vòng) kết quả Agent Dict: từ điển tiếng Việt (AS-040/AS-041)"
Cohesion: 0.25
Nodes (7): 0. Scope thực tế của agent Dict, 1. Vòng 1 — SA / QA, 2. Vòng 2 — Audit (license) — **phát hiện nghiêm trọng**, 3. Vòng 3 — PO / QA (giá trị & phạm vi), 4. Kết luận & trạng thái, 5. Fassist-104 (major) — CI đỏ: **không được tự khai báo symbol `open`**, P4-9 — REVIEW (3 vòng) kết quả Agent Dict: từ điển tiếng Việt (AS-040/AS-041)

### Community 783 - "ime_imk_plan"
Cohesion: 0.40
Nodes (5): ime_imk_plan, abi_version, arena, count, ops

### Community 784 - "ime_session_cmd"
Cohesion: 0.33
Nodes (6): ime_session_cmd, arg0, arg1, kind, text_len, text_off

### Community 785 - "ime_session_out"
Cohesion: 0.40
Nodes (5): ime_session_out, abi_version, arena, cmds, count

### Community 786 - "ime_suggest"
Cohesion: 0.40
Nodes (5): ime_suggest, abi_version, count, items, lens

### Community 787 - "[0.2.113] — 2026-12-07"
Cohesion: 0.40
Nodes (5): [0.2.113] — 2026-12-07, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 788 - "[0.2.102] — 2026-12-01"
Cohesion: 0.40
Nodes (5): [0.2.102] — 2026-12-01, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 789 - "Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit"
Cohesion: 0.33
Nodes (6): Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit, Bổ sung sau commit `ec1ac2b` — triệt để hóa gợi ý lỗi đăng ký TSF (ảnh lỗi của người dùng), Kiểm chứng chạy trên host Windows (trước commit), Perf — job `perf regression` đỏ trên CI là **nhiễu runner**, không phải hồi quy, Phát hành — v0.2.2 đã publish (release candidate, chưa ký số), Trạng thái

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
Cohesion: 0.19
Nodes (15): e38_am_phim_khong_go_chu_va_o_mat_khau_khong_hen_timer(), e38_duong_va_bien_idle_ms_toi_timer_dung_gia_tri(), idle_starts(), key(), session(), CAU_LOI, loop1_bat_duong_cham_timer_chi_xep_viec_poll_moi_hien(), loop1_dau_vao_moi_huy_ket_qua_cu() (+7 more)

### Community 796 - "textvn_core"
Cohesion: 0.11
Nodes (18): e119_am_dau_cach_thua_ky_tu_la_trung_va_tat_hoc(), e119_bien_do_dai_va_so_tu(), e119_bien_lap_cung_cap_khong_nhan_ban(), e119_duong_cap_hop_le_vao_ho_so(), engine(), pairs(), e55_am_khong_dem_key_up_phim_bom_chord_dieu_huong_khi_math_bat(), e55_bien_leader_bi_nuot_van_la_mot_phim_that() (+10 more)

### Community 797 - "Spike SPK-ARM64X — một TIP cho tiến trình x64 giả lập và ARM64 native (`spikes/arm64x-forwarder`)"
Cohesion: 0.40
Nodes (4): 1. Câu hỏi và tiêu chí đóng, 2. Thiết kế, 3. Kết quả CI, Spike SPK-ARM64X — một TIP cho tiến trình x64 giả lập và ARM64 native (`spikes/arm64x-forwarder`)

### Community 798 - "TSF typing overhaul — sửa lỗi "không gõ được tiếng Việt" + giảm heuristic AV"
Cohesion: 0.40
Nodes (4): 1. Nguyên nhân gốc (Findings — G6, giữ ID), 2. Mô hình composition (quyết định kiến trúc), 3. Giảm heuristic AV (bổ sung `antivirus-false-positive.md` §9), TSF typing overhaul — sửa lỗi "không gõ được tiếng Việt" + giảm heuristic AV

### Community 799 - "[0.2.92] — 2026-11-27"
Cohesion: 0.29
Nodes (7): [0.2.92] — 2026-11-27, Docs, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing, Tài liệu / Docs

### Community 800 - "e2e-distro-matrix"
Cohesion: 0.40
Nodes (5): name, needs, runs-on, timeout-minutes, e2e-distro-matrix

### Community 801 - "[0.2.81] — 2026-11-18"
Cohesion: 0.50
Nodes (4): [0.2.81] — 2026-11-18, Sửa lỗi / Fixed, Thay đổi / Changed, Thêm mới / Added

### Community 802 - "MacSpellProvider"
Cohesion: 0.05
Nodes (34): macSpellContainsCallback(), MacSpellProvider, macSpellSuggestCallback(), MacSpellProviderTests, 2b-5 — shadow so kết quả kiểm câu của Trợ lý, 2b-5 — the shadow compares the assistant's sentence-check result, 1. Workspace layout (nguồn sự thật — mọi agent phải tôn trọng), 2. Trách nhiệm từng crate & ranh giới (+26 more)

### Community 803 - "icons.rs"
Cohesion: 0.29
Nodes (4): IDI_ICON_E, IDI_ICON_T, IDI_ICON_V, load_app_icon()

### Community 804 - "SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Verification, SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`), VI

### Community 805 - "emoji5d_session_ghost_abi.rs"
Cohesion: 0.42
Nodes (8): emoji5d_am_secure_tu_khong_khop_va_khong_engine(), emoji5d_bien_cap_vua_khit_thieu_mot_byte_va_null(), emoji5d_duong_session_tra_hint_trung_ban_instance(), hint(), LINUX, session(), set_secure(), type_str()

### Community 807 - ".flagsChanged"
Cohesion: 0.05
Nodes (36): KeyMapMacGenerated, MacModifierTap, Outcome, ctrlTap, none, toggle, EN, LOOP-5c — 0 cấp phát khi học hồ sơ kiểu gõ + phía engine của session / Zero allocations for style learning + the engine side of the session (+28 more)

### Community 808 - "4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)"
Cohesion: 0.33
Nodes (6): 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX), Phát hiện W-01: Hook bàn phím toàn cục `WH_KEYBOARD_LL` trong Tray, Phát hiện W-02: Lỗ hổng nâng quyền Portable UAC, Phát hiện W-03: Sửa đổi Registry Windows Hotkey thiếu hoàn trả, Phát hiện W-04: Thiếu kiểm soát truy cập (DACL) trên Named Pipe IPC, Phát hiện W-05: Đóng gói MSIX và bài toán Full-Trust

### Community 809 - "[0.2.8] — 2026-10-02"
Cohesion: 0.50
Nodes (4): [0.2.8] — 2026-10-02, Added, Changed, Fixed

### Community 810 - "Added"
Cohesion: 0.33
Nodes (6): [0.1.0] — 2026-09-27, Added, Architecture, Core, Developer Tools, Windows Platform

### Community 811 - "ime_imk_op"
Cohesion: 0.40
Nodes (5): ime_imk_op, arg, kind, text_len, text_off

### Community 812 - "[0.2.73] — 2026-11-08"
Cohesion: 0.40
Nodes (5): [0.2.73] — 2026-11-08, Added, Added (công cụ đo, không đổi hành vi sản phẩm), Changed, Fixed

### Community 813 - "ime_imk_plan"
Cohesion: 0.40
Nodes (5): ime_imk_plan, abi_version, arena, count, ops

### Community 814 - "ime_session_out"
Cohesion: 0.40
Nodes (5): ime_session_out, abi_version, arena, cmds, count

### Community 815 - "ime_suggest"
Cohesion: 0.40
Nodes (5): ime_suggest, abi_version, count, items, lens

### Community 816 - "[0.2.107] — 2026-12-05"
Cohesion: 0.29
Nodes (7): [0.2.107] — 2026-12-05, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 817 - "perf-3-abs"
Cohesion: 0.40
Nodes (5): perf-3-abs, name, runs-on, steps, timeout-minutes

### Community 818 - "ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0)"
Cohesion: 0.33
Nodes (5): ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0), English, Summary, Tiếng Việt, Tóm tắt

### Community 819 - "TextVNAppTests"
Cohesion: 0.06
Nodes (11): AutostartManager, TextVNAppTests, EN, RSI-3b — bán rã hồ sơ từ cá nhân theo chu kỳ học (P0-8 §6 M2) · Learning-cycle decay of the personal word profile, VI, Lô A — thông báo "Cài & bật TSF" (Windows, `tray/src/settings_dialog.rs`), Lô B — hộp thông báo khay, kênh Microsoft Store (Windows), Lô C — trợ lý, Math, nhắc cập nhật, hộp gỡ cài đặt (Windows) (+3 more)

### Community 821 - "[0.2.33] — 2026-10-18"
Cohesion: 0.50
Nodes (4): [0.2.33] — 2026-10-18, Added, Changed, Fixed

### Community 822 - "12. Cập nhật 2026-11-08 — đo `spelling` bằng từ điển (P4-12a) và cảnh báo quá khớp"
Cohesion: 0.40
Nodes (5): 12.1 Số đo hiện tại (cùng 2 corpus, CLI debug rebuild), 12.2 Cảnh báo: recall 83,7 % KHÔNG còn là số độc lập, 12.3 Thí nghiệm bổ sung: spelling theo âm tiết bắt được gì mà bảng TYPOS không bắt?, 12.4 Công cụ cho P4-12c, 12. Cập nhật 2026-11-08 — đo `spelling` bằng từ điển (P4-12a) và cảnh báo quá khớp

### Community 823 - "HKEY"
Cohesion: 0.22
Nodes (13): ctrl_shift_taken_by_windows(), delete_reg_value(), enum_subkeys(), is_service_profile_sid(), reg_read_named(), remove_ctf_assembly_defaults(), remove_input_method_override(), root_label() (+5 more)

### Community 824 - "search_emojis"
Cohesion: 0.12
Nodes (9): bilingual_diacritic_insensitive_search(), bucket_for(), bucket_index(), EmojiMru, mru_bounded_and_ranks_first_in_recent(), p2_index(), search_emojis(), bench_tim_moi_phim_duoi_50us() (+1 more)

### Community 825 - "EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay"
Cohesion: 0.50
Nodes (3): EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay, EN, VI

### Community 826 - "ENT-POLICY-1 — chính sách quản trị doanh nghiệp / Enterprise admin policy"
Cohesion: 0.40
Nodes (4): EN, ENT-POLICY-1 — chính sách quản trị doanh nghiệp / Enterprise admin policy, Review G29 (tự review, 9 nhóm), VI

### Community 827 - "4. Diễn giải"
Cohesion: 0.40
Nodes (5): 4.1 Luật khoảng trắng / hoa đầu câu: đáng tin trên văn bản thật, 4.2 `diacritic_typo` chỉ đạt **12,5 %** — bảng tra cứu ≠ kiểm tra chính tả, 4.3 Precision thật chỉ **56 %** — FPR thấp không có nghĩa ít báo nhầm, 4.4 Vì sao recall trên tập nhãn **không** phải recall quần thể, 4. Diễn giải

### Community 828 - "[0.2.69] — 2026-11-08"
Cohesion: 0.40
Nodes (5): [0.2.69] — 2026-11-08, Added, Changed, Fixed, Performance

### Community 830 - ".invalidate_ghost_cache"
Cohesion: 0.14
Nodes (7): chars_into(), EmojiUiState, plausible_ascii_word(), style_base_of(), style_has_3word_phrases(), valid_style_entry(), valid_style_text()

### Community 831 - "e62_math_all_editors.rs"
Cohesion: 0.67
Nodes (5): e62_en_mode_winword_autobyapp_esc_and_altgr(), e62_immediate_chords_aliases_and_eval_without_sticky(), e62_math_spans_and_text_exit_preserve_vietnamese(), opts_math(), type_stream()

### Community 832 - "BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard)"
Cohesion: 0.50
Nodes (3): BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard), EN, VI

### Community 833 - "E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines"
Cohesion: 0.50
Nodes (3): E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines, EN, VI

### Community 834 - "EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI"
Cohesion: 0.50
Nodes (3): EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI, EN, VI

### Community 835 - "[0.2.72] — 2026-11-08"
Cohesion: 0.50
Nodes (4): [0.2.72] — 2026-11-08, Changed, Fixed, Tests

### Community 836 - "[0.2.110] — 2026-12-05"
Cohesion: 0.29
Nodes (7): [0.2.110] — 2026-12-05, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 837 - "EMOJI-6b/c/d — adapter vẽ bảng emoji inline (SCMD 17/18) cho 3 OS"
Cohesion: 0.50
Nodes (3): EMOJI-6b/c/d — adapter vẽ bảng emoji inline (SCMD 17/18) cho 3 OS, Kiểm tra, Windows (EMOJI-6b) — `adapters/windows-tsf/src/emoji_inline.rs` (mới)

### Community 838 - "sel5b_rsi.rs"
Cohesion: 0.43
Nodes (5): engine(), field(), sel5b_sel_fixes_am_khong_tao_drain_va_khong_noi_dung(), sel5b_sel_fixes_bien_bao_hoa_va_peek_clear(), sel5b_sel_fixes_qua_drain_duong()

### Community 839 - "2. Kết quả kiểm thử"
Cohesion: 0.50
Nodes (4): 2. Kết quả kiểm thử, Gõ thật trên Windows (mỗi kịch bản, mỗi ứng dụng), Kịch bản 1 — Cài đặt, Kịch bản 2 — Giải nén ra dùng luôn

### Community 840 - "QA-108 + DOC-HUMAN-1 — bảng `:` hiện xa chỗ gõ (E154), shortcode emoji, tài liệu người dùng"
Cohesion: 0.50
Nodes (3): QA-108 + DOC-HUMAN-1 — bảng `:` hiện xa chỗ gõ (E154), shortcode emoji, tài liệu người dùng, Review G29 (tự review, 9 nhóm), Yêu cầu (chủ repo)

### Community 841 - "SIM-1 — Một bộ mô phỏng văn bản dùng chung (claude-opus-c4c5a567, nhận lại sau hết lease R10)"
Cohesion: 0.50
Nodes (3): EN, SIM-1 — Một bộ mô phỏng văn bản dùng chung (claude-opus-c4c5a567, nhận lại sau hết lease R10), VI

### Community 842 - "Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening"
Cohesion: 0.50
Nodes (4): Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening, Nguyên nhân + fix + bằng chứng, Phát hành — v0.2.10 & v0.2.11 đã publish, Sự cố phát hành mới (R4) — publish fail im lặng

### Community 843 - "13. P4-13 (2026-11-08) — `spelling` theo âm tiết đã vào sản phẩm"
Cohesion: 0.50
Nodes (4): 13.1 Số đo (cùng máy, build debug), 13.2 Thử nghiệm bị loại: "ngữ âm cho phép mọi thanh ở âm tiết mở", 13.3 Test khoá, 13. P4-13 (2026-11-08) — `spelling` theo âm tiết đã vào sản phẩm

### Community 844 - "2.2 Vòng 3 (2026-10-21) — mở rộng luật ngữ pháp + `--strict` / `--per-kind`"
Cohesion: 0.50
Nodes (4): 2.2 Vòng 3 (2026-10-21) — mở rộng luật ngữ pháp + `--strict` / `--per-kind`, Công cụ đo mở rộng (F81), Luật mới (loại **chỉ gợi ý**, không tự sửa — Fassist-90), Số đo sau khi thêm 3 luật

### Community 845 - "Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành"
Cohesion: 0.50
Nodes (4): Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành, Gate trước tag 0.2.4, Tiếp tục audit ZCode — engine (2026-10-01), Tiếp tục audit ZCode — runtime chưa có bằng chứng production

### Community 846 - "Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent"
Cohesion: 0.50
Nodes (4): Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent, Giải pháp + bằng chứng kiểm thử, Phát hành — v0.2.8 đã publish (release candidate, chưa ký số), Sự cố trong phiên — tra trước khi lặp lại

### Community 847 - "1. Cài đặt hàng loạt"
Cohesion: 0.20
Nodes (10): 1. Cài đặt hàng loạt, 2. Chính sách quản trị, 3. Riêng tư và bảo mật, Kiểm tra, Linux, macOS, Triển khai TextVN cho doanh nghiệp, Ví dụ hay dùng (+2 more)

### Community 848 - "[0.2.85] — 2026-11-22"
Cohesion: 0.40
Nodes (5): [0.2.85] — 2026-11-22, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing

### Community 849 - "3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions)"
Cohesion: 0.33
Nodes (6): 1. Đánh giá thành quả: Đập tan hoàn toàn 3 lỗi kiểm duyệt tự động cố hữu, 2. Giải mã thông báo mới từ Store: Chính sách 10.2.9 (Security - Package Submissions), 3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions), 3. Hai phương án xử lý do chính Microsoft đề xuất và lộ trình hành động chi tiết, Phương án 1: Ký số cho file EXE bằng chứng thư số tin cậy (Giữ luồng Win32 EXE), Phương án 2 (Khuyến nghị hàng đầu): Repackage sang MSIX Full-Trust (Microsoft Ký số Miễn phí)

### Community 850 - "[0.2.115] — 2026-12-08"
Cohesion: 0.40
Nodes (5): [0.2.115] — 2026-12-08, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 851 - "UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A)"
Cohesion: 0.50
Nodes (3): EN, UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A), VI

### Community 853 - "Spike WIN-002 — TSF-in-Rust (`spikes/tsf-min`)"
Cohesion: 0.50
Nodes (3): Bảng kết quả 10 mục, Spike WIN-002 — TSF-in-Rust (`spikes/tsf-min`), Điều kiện exit & liên quan

### Community 854 - "english_words"
Cohesion: 0.50
Nodes (4): $comment, default, type, english_words

### Community 855 - "[0.2.28] — 2026-10-10"
Cohesion: 0.40
Nodes (5): [0.2.28] — 2026-10-10, Added, Fixed — kiểm trên Windows 11 thật và rà soát đối kháng (R2-88…R2-98, chi tiết: `docs/release/code-review-2026-10-09-round2.md` §3.7), Fixed — rà soát mã nguồn chuyên sâu 2026-10-07 (chi tiết: `docs/release/code-review-2026-10-07.md`), Fixed — rà soát vòng 2: Microsoft Store, ký số, QA (chi tiết: `docs/release/code-review-2026-10-09-round2.md`)

### Community 856 - "[0.2.32] — 2026-10-12"
Cohesion: 0.40
Nodes (5): [0.2.32] — 2026-10-12, Changed, Fixed, Known issues, Security / quy trình

### Community 857 - "[0.2.10] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.10] — 2026-10-03, Documented, Fixed, Tests

### Community 858 - "[0.2.63] — 2026-11-04"
Cohesion: 0.50
Nodes (4): [0.2.63] — 2026-11-04, Added, Changed, Fixed

### Community 859 - "P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist)"
Cohesion: 0.33
Nodes (5): Chi tiết P4-1 (đã xong), P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist), Recipe P4-2a — refactor buffer trong `core` (đọc trước khi code), Task mở (chi tiết acceptance & phân công Agent), Trạng thái tổng quan

### Community 860 - "[0.2.13] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.13] — 2026-10-03, Added, Documented, Fixed

### Community 861 - "[0.2.71] — 2026-11-08"
Cohesion: 0.67
Nodes (3): [0.2.71] — 2026-11-08, Changed, Tests

### Community 862 - "[0.2.79] — 2026-11-14"
Cohesion: 0.50
Nodes (4): [0.2.79] — 2026-11-14, Added, Changed, Fixed

### Community 863 - "Targets JSON — `tools/appcomptest/targets/` (WIN-061)"
Cohesion: 0.25
Nodes (7): 1. File & schema, 2. Cách chạy, 3. Acceptance (WIN-061), 4. Findings, 5. Limitation / follow-up, Locator keys (AND trong 1 locator, OR = thứ tự mảng), Targets JSON — `tools/appcomptest/targets/` (WIN-061)

### Community 864 - "[0.2.12] — 2026-10-03"
Cohesion: 0.67
Nodes (3): [0.2.12] — 2026-10-03, Fixed (Windows), Known issue (ghi nhận từ máy chủ repo, 0.2.12 chưa xử lý được)

### Community 865 - "Vec"
Cohesion: 0.11
Nodes (7): Action, CyclePlan, GhostCache, GhostCacheCell, GhostCacheStats, OutPool, PredictCycle

### Community 866 - "[0.2.108] — 2026-12-05"
Cohesion: 0.29
Nodes (7): [0.2.108] — 2026-12-05, Changed, Dành cho người phát triển, Fixed, For developers, Sửa lỗi, Thay đổi

### Community 867 - "U-REWORD — chữ giao diện đổi lời khi gom về `data/ui/strings.toml` (PR #320)"
Cohesion: 0.40
Nodes (4): Cách kiểm lại, Không còn là chữ giao diện (đã chuyển sang test theo id), U-REWORD — chữ giao diện đổi lời khi gom về `data/ui/strings.toml` (PR #320), Đổi lời có chủ ý (theo `DOC-STYLE.md`: nói với người dùng, bỏ mã nội bộ)

### Community 868 - "3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM""
Cohesion: 0.29
Nodes (7): 1. Giải mã toàn diện lịch sử 10 vòng thử nghiệm thất bại trên Microsoft Store, 2. Bằng chứng thép từ Vòng 9: Sự thất bại của bản Per-user 0.2.23 chứng minh dứt điểm giả thuyết "Validator chỉ đọc HKLM", 3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM", 3. Đánh giá kỹ thuật về Bản cài đặt Máy (Machine-Install Variant), 4. Kế hoạch hành động dứt điểm theo thứ tự ưu tiên, Bước 1: Nộp bản Machine `TextVN-setup-0.2.23-windows-x64-machine.exe`, Bước 2: Chuyển sang MSIX Full-Trust nếu Bản Máy bị chặn UAC

### Community 869 - "4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging)"
Cohesion: 0.40
Nodes (5): 4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging), Phát hiện L-01: Bộ phân tích JSON IPC thủ công bằng `strstr`, Phát hiện L-02: Đường dẫn Socket không an toàn trong `/tmp`, Phát hiện L-03: Thiếu định dạng đóng gói chuẩn của các bản phân phối Linux, Phát hiện L-04: Xung đột Wayland vs X11 và Cơ chế Surrounding Text trên Chat Apps

### Community 870 - "EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20)"
Cohesion: 0.40
Nodes (4): EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20), EN, Review round 3 claude-opus-7e41b2d9 (CHAN-1/2/3) — accept đi qua pipeline như sự kiện session, Review round 4 (CHAN-4 + NIT)

### Community 872 - "[0.2.116] — 2026-12-08"
Cohesion: 0.29
Nodes (7): [0.2.117] — 2026-12-11, Changed, Dành cho người phát triển, For developers, Mới, New, Thay đổi

### Community 873 - "Diagnostics"
Cohesion: 0.06
Nodes (24): Diagnostics, .crashCount, [0.2.2] — 2026-09-30, [0.2.31] — 2026-10-11, Changed, Fixed — gate `clippy-linux` đỏ trên `main` (phát hiện khi chạy preflight), Fixed — hoàn tất roadmap audit 3 nền tảng (A6–A16, B6–B14, C1–C9), Fixed (macOS — ưu tiên bản này) (+16 more)

### Community 874 - "[0.2.74] — 2026-11-08"
Cohesion: 0.50
Nodes (4): [0.2.74] — 2026-11-08, Added, Changed, Fixed

### Community 875 - "[0.2.14] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.14] — 2026-10-03, Changed — UI thống nhất 3 nền tảng (yêu cầu chủ repo: "buộc phải giống nhau"), Fixed (Windows), Tests

### Community 876 - "[0.2.15] — 2026-10-03"
Cohesion: 0.67
Nodes (3): [0.2.15] — 2026-10-03, Fixed (Windows), Verified — toàn bộ luồng portable "chạy ngay" (yêu cầu chủ repo)

### Community 877 - "[0.2.20] — 2026-10-04"
Cohesion: 0.67
Nodes (3): [0.2.20] — 2026-10-04, Fixed (Windows) — CI đỏ .iss + vòng 3 validation (B13/B14), Security / hardening (audit 2026-10-04, phần còn lại)

### Community 878 - "[0.2.16] — 2026-10-03"
Cohesion: 0.67
Nodes (3): [0.2.16] — 2026-10-03, Fixed (Windows) — portable "giải nén chạy ngay" hoạt động trên Win11 24H2+, Verified live trên máy thật (máy chủ repo, build 26300 — trường hợp từng fail)

### Community 879 - "[0.2.9] — 2026-10-02"
Cohesion: 0.50
Nodes (4): [0.2.9] — 2026-10-02, Added, Documented, Tests

### Community 880 - "[0.2.55] — 2026-10-30"
Cohesion: 0.67
Nodes (3): [0.2.55] — 2026-10-30, Added, Fixed

### Community 881 - "[0.2.75] — 2026-11-08"
Cohesion: 0.50
Nodes (4): [0.2.75] — 2026-11-08, Changed, Fixed, Tests

### Community 882 - "Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên"
Cohesion: 0.33
Nodes (5): 1. Thứ tự xử lý mỗi phím (engine `core/src/lib.rs`), 2. Thứ tự con tại ranh giới từ (`restore_en::should_restore`), 3. Bảng xung đột có thể xảy ra và cách giải, 4. Nguyên tắc điều chỉnh thiết kế (ghi để không lặp tranh luận), Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên

### Community 883 - "[0.2.47] — 2026-10-26"
Cohesion: 0.67
Nodes (3): [0.2.47] — 2026-10-26, Added, Fixed

### Community 884 - "[0.2.50] — 2026-10-28"
Cohesion: 0.67
Nodes (3): [0.2.50] — 2026-10-28, Added, Fixed

### Community 885 - "[0.2.78] — 2026-11-14"
Cohesion: 0.67
Nodes (3): [0.2.78] — 2026-11-14, Added, Fixed

### Community 886 - "QA-109 — bảng nổi đúng DPI hai màn hình (E158) · ảnh tài liệu (E159) · chú thích emoji (E160) · bỏ đại từ "nó" (E161)"
Cohesion: 0.40
Nodes (4): EN, QA-109 — bảng nổi đúng DPI hai màn hình (E158) · ảnh tài liệu (E159) · chú thích emoji (E160) · bỏ đại từ "nó" (E161), Review G29 (tự review, 9 nhóm), Yêu cầu (chủ repo, 2026-12-05)

### Community 887 - "ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2)"
Cohesion: 0.40
Nodes (4): ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2), Bảng quy tắc được duyệt / Approved Diff Rules, Ghi chú / Notes, SF-2 · corpus phím chuyển `corpus/toggle/toggle.cases` / SF-2 · toggle corpus

### Community 888 - "[0.2.49] — 2026-10-26"
Cohesion: 0.67
Nodes (3): [0.2.49] — 2026-10-26, Added, Fixed

### Community 889 - "[0.2.70] — 2026-11-08"
Cohesion: 0.67
Nodes (3): [0.2.70] — 2026-11-08, Fixed, Tests

### Community 890 - "[0.2.4] — 2026-10-01"
Cohesion: 0.67
Nodes (3): [0.2.4] — 2026-10-01, Fixed, Verification

### Community 891 - "[0.2.54] — 2026-10-30"
Cohesion: 0.67
Nodes (3): [0.2.54] — 2026-10-30, Added, Fixed

### Community 892 - "[0.2.5] — 2026-10-02"
Cohesion: 0.67
Nodes (3): [0.2.5] — 2026-10-02, Added, Fixed (portable)

### Community 893 - "[0.2.83] — 2026-11-21"
Cohesion: 0.67
Nodes (3): [0.2.83] — 2026-11-21, Sửa lỗi / Fixed, Thêm mới / Added

### Community 894 - "E168 — Chữ hướng dẫn Từ điển EN / Gõ tắt khớp luật thật / UI hints match the real rules"
Cohesion: 0.50
Nodes (3): E168 — Chữ hướng dẫn Từ điển EN / Gõ tắt khớp luật thật / UI hints match the real rules, EN, VI

### Community 897 - "Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được"
Cohesion: 0.67
Nodes (3): Ba nguyên nhân gốc, ba fixes, xác minh máy thật, Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được, Phát hành — v0.2.12 đã publish

### Community 898 - "Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục"
Cohesion: 0.67
Nodes (3): Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục, Kiểm chứng E2E trên máy thật (2026-10-02, sau khi publish), Phát hành — v0.2.7 đã publish (release candidate, chưa ký số)

### Community 900 - "Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath"
Cohesion: 0.67
Nodes (3): Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath, Ký số — SignPath opt-in, Phát hành — v0.2.5 đã publish (release candidate, chưa ký số)

### Community 902 - "[0.2.67] — 2026-11-07"
Cohesion: 0.67
Nodes (3): [0.2.67] — 2026-11-07, Added, Fixed

### Community 904 - "[0.2.42] — 2026-10-24"
Cohesion: 0.67
Nodes (3): [0.2.42] — 2026-10-24, Added, Fixed

### Community 908 - "ERR-ISSUES — Mỗi lỗi mới có một GitHub Issue / Every new bug gets a GitHub Issue"
Cohesion: 0.50
Nodes (3): EN, ERR-ISSUES — Mỗi lỗi mới có một GitHub Issue / Every new bug gets a GitHub Issue, VI

### Community 911 - "[0.2.114] — 2026-12-07"
Cohesion: 0.40
Nodes (5): [0.2.114] — 2026-12-07, Dành cho người phát triển, Fixed, For developers, Sửa lỗi

### Community 916 - "Security Policy"
Cohesion: 0.50
Nodes (4): Báo cáo lỗ hổng bảo mật, Các phiên bản được hỗ trợ, Security Design, Security Policy

### Community 918 - "[0.2.29] — 2026-10-10"
Cohesion: 0.67
Nodes (3): [0.2.29] — 2026-10-10, Changed, Fixed — gỡ cài đặt sạch (R2-99, R2-100)

### Community 922 - "[0.2.68] — 2026-11-07"
Cohesion: 0.67
Nodes (3): [0.2.68] — 2026-11-07, Added, Fixed

## Knowledge Gaps
- **585 isolated node(s):** `DeleteSurrounding`, `SetPreedit`, `Commit`, `ForwardKey`, `TimerStart` (+580 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 7573 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **90 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `1. Danh sách lỗi (E-IDs)` connect `lc_drive` to `collect_report`, `Equatable`, `cmd_watch`, `cli/src/assist.rs`, `trace_diff.rs`, `sf23b_session_only.rs`, `1. Danh sách lỗi (E-IDs)`, `NSRange`, `on_timer`, `Option`, `.run`, `developer-guide.md`, `assist_action.rs`, `mkdir_p`, `engine.cpp`, `AssistSettings`, `ConfigWriteChangesTests`, `drive.rs`, `settings_model.c`, `assist/src/lib.rs`, `core/tests/invariants.rs`, `dual_mode_matrix.rs`, `Problem`, `cli/src/main.rs`, `compose.c`, `TextVNInputController`, `e2e_ibus.c`, `String`, `SessionInputRestorer`, `config.rs`, `gtk_compat.h`, `ImeEngine`, `emoji_browser_window.c`, `string`, `EmojiPickerModel`?**
  _High betweenness centrality (0.112) - this node is a cross-community bridge._
- **What connects `DeleteSurrounding`, `SetPreedit`, `Commit` to the rest of the system?**
  _585 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SessionCutoverTests` be split into smaller, more focused modules?**
  _Cohesion score 0.056535504296698326 - nodes in this community are weakly interconnected._
- **Why does `String` connect `String` to `SessionCutoverTests`, `EmojiBrowserModel`, `CodingKeys`, `IpcServerAssistTests`, `Equatable`, `FieldContext`, `NSRange`, `.run`, `MacSpellProvider`, `ConfigWatcher`, `TextVNAppTests`, `AppDelegate`, `EventTapController`, `Foundation`, `AssistSettings`, `ConfigWriteChangesTests`, `.strategy`, `tis-select.swift`, `Problem`, `.inject`, `AppSpellProvider`, `Op`, `TextVNInputController`, `FieldDetect`, `OwnerRule`, `SessionInputRestorer`, `IpcMessage`, `HelpWindowTests`, `AXSnapshot`, `string`, `ViState`, `ImeEngine`, `IpcServer`, `SessionDriver`, `.fixSelection`, `EmojiPickerModel`?**
  _High betweenness centrality (0.046) - this node is a cross-community bridge._
- **Should `board/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07196969696969698 - nodes in this community are weakly interconnected._
- **Why does `Changelog` connect `Changelog` to `mkdir_p`, `[0.2.0] — 2026-09-30`, `[0.2.97] — 2026-11-29`, `[0.2.64] — 2026-11-04`, `[0.2.116] — 2026-12-08`, `[0.2.94] — 2026-11-27`, `[0.2.98] — 2026-11-30`, `[0.2.95] — 2026-11-27`, `[0.2.106] — 2026-12-04`, `[0.2.100] — 2026-11-30`, `[0.2.103] — 2026-12-02`, `developer-guide.md`, `[0.2.104] — 2026-12-02`, `engine.cpp`, `[0.2.105] — 2026-12-04`, `[0.2.111] — 2026-12-06`, `[0.2.99] — 2026-11-30`, `[0.2.91] — 2026-11-26`, `[0.2.96] — 2026-11-28`, `compose.c`, `[0.2.112] — 2026-12-07`, `[0.2.101] — 2026-11-30`, `[0.2.3] — 2026-10-01`, `[0.2.109] — 2026-12-05`, `[0.2.113] — 2026-12-07`, `[0.2.102] — 2026-12-01`, `[0.2.89] — 2026-11-25`, `[0.2.92] — 2026-11-27`, `[0.2.81] — 2026-11-18`, `[0.2.8] — 2026-10-02`, `Added`, `[0.2.73] — 2026-11-08`, `[0.2.107] — 2026-12-05`, `[0.2.33] — 2026-10-18`, `[0.2.69] — 2026-11-08`, `[0.2.72] — 2026-11-08`, `[0.2.110] — 2026-12-05`, `Problem`, `AppSpellProvider`, `[0.2.85] — 2026-11-22`, `[0.2.115] — 2026-12-08`, `[0.2.28] — 2026-10-10`, `[0.2.32] — 2026-10-12`, `[0.2.10] — 2026-10-03`, `[0.2.63] — 2026-11-04`, `[0.2.13] — 2026-10-03`, `[0.2.71] — 2026-11-08`, `[0.2.79] — 2026-11-14`, `[0.2.12] — 2026-10-03`, `[0.2.108] — 2026-12-05`, `[0.2.116] — 2026-12-08`, `Diagnostics`, `[0.2.74] — 2026-11-08`, `[0.2.14] — 2026-10-03`, `[0.2.15] — 2026-10-03`, `[0.2.20] — 2026-10-04`, `[0.2.16] — 2026-10-03`, `[0.2.84] — 2026-11-22`, `[0.2.55] — 2026-10-30`, `[0.2.75] — 2026-11-08`, `[0.2.9] — 2026-10-02`, `[0.2.47] — 2026-10-26`, `[0.2.50] — 2026-10-28`, `[0.2.78] — 2026-11-14`, `[0.2.49] — 2026-10-26`, `[0.2.70] — 2026-11-08`, `[0.2.4] — 2026-10-01`, `[0.2.54] — 2026-10-30`, `[0.2.5] — 2026-10-02`, `[0.2.83] — 2026-11-21`, `[0.2.67] — 2026-11-07`, `[0.2.42] — 2026-10-24`, `[0.2.114] — 2026-12-07`, `test_assist_result.c`, `[0.2.29] — 2026-10-10`, `[0.2.68] — 2026-11-07`, `[0.2.93] — 2026-11-27`?**
  _High betweenness centrality (0.044) - this node is a cross-community bridge._
- **Should `cli/src/replay.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06302521008403361 - nodes in this community are weakly interconnected._