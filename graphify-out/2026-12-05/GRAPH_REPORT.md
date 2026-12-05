# Graph Report - TextVN  (2026-12-05)

## Corpus Check
- 851 files · ~1,741,974 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 589 file(s) not represented in the graph (top: .jsonl 254, .keys 250, (none) 17)

## Summary
- 17170 nodes · 35099 edges · 881 communities (755 shown, 126 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 2210 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4e7918f5`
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
- String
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
- ipc/src/lib.rs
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
- appdb.v1.schema.json
- $defs
- TextVN — Workflow & Ground Rules thống nhất cho mọi agent
- AGENT HANDBOOK — Quy ước làm việc cho mọi agent/contributor
- P1-5 — TEST PLAN (Windows) — Solution chi tiết
- M1 — TSF core (tuần 3–6) — dep: WIN-002, WIN-003
- P2-5 — TEST PLAN (macOS) — Solution chi tiết
- A1 — IMK core (tuần 3–6) — dep: MAC-002/003/004
- ipc_client.rs
- doctor.rs
- Issue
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
- EmojiBrowserModel
- EN
- 2. Cách lấy oracle
- png.rs
- textvn-common.sh
- art_icons.rs
- config.v1.schema.json
- wl.rs
- crate
- M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006
- M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005
- A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006
- .choose_restore_source
- config.rs
- lc_drive
- P3-REVIEW-LOG — Phần 3 (Linux)
- spikes/README.md
- search_emojis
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
- fs
- AffixRules
- ffi/src/settings.rs
- P1-6 — TASKS Windows (WBS) — Nhận việc từng task
- P2-6 — TASKS macOS (WBS) — Nhận việc từng task
- office_productivity.rs
- P4-10-OS-PROVIDER-SPEC.md
- style_profile.rs
- XCTestCase
- session_abi.rs
- ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015)
- tsf-min
- loop4_no_clone_zero_alloc.rs
- Attribution dữ liệu Tatoeba (CC BY 2.0 FR)
- vni.rs
- emoji_picker.rs
- method/mod.rs
- Antivirus false positive (RW3) — Kaspersky flag build production
- layout_button_row
- win_tools.rs
- bool
- store_win.rs
- ime_session_event
- tray/src/assist.rs
- guids.rs
- uia_spike.ps1
- cli/src/assist.rs
- predict_impl
- Diagnostics
- autostart.rs
- IpcServer
- Changelog
- tray/src/main.rs
- menu.rs
- SettingsController
- dict.rs
- ipc_client.c
- P4-4 — Tận dụng năng lực check ngôn ngữ **có sẵn của OS/app** (OS-first) — nghiên cứu & thiết kế
- os_macos.rs
- create_dialog_controls
- mmap.rs
- README.md
- package_bootstrap.rs
- win32-uia.lib.ps1
- St
- engine.cpp
- _
- en_spelling.rs
- bitset
- verify_targets.ps1
- verify.rs
- Performance Audit — TextVN Windows Platform
- gen_ui.rs
- shutil
- P4-12 — Recall trên **văn bản thật** (bộ nhớ có nhãn) + FPR
- spelling.rs
- ime_instance_free
- tray.rs
- build-release.ps1
- AppDelegate
- itertools
- P4-1 — Đánh giá Harper (Automattic/harper) + chọn engine ngữ pháp cho TextVN
- SvcManager
- P3-3 — X11 FALLBACK (Linux, opt-in) — Solution chi tiết
- verify-evidence.md
- session/src/assist.rs
- hotkey.rs
- hygiene.rs
- vowel_table.rs
- core/tests/invariants.rs
- P3-2 — FCITX5 ADDON (Linux) — Solution chi tiết
- .strategy
- windows-tsf/src/assist.rs
- e5_emoji_ghost.rs
- imk_abi.rs
- cli/src/main.rs
- emoji_picker.c
- Đóng góp cho TextVN
- say
- dict/src/lib.rs
- compose.c
- macro_text.rs
- assist/src/document.rs
- enabled
- P0-5 — Nền tảng thống nhất + chip ARM (Apple M · Windows on ARM · Linux aarch64)
- phrases.rs
- field-detect/src/lib.rs
- e2e_ibus.c
- tone.rs
- ipc_server.rs
- e2e-assist-p6.ps1
- e2e_fcitx5.c
- _
- key_event.rs
- chords.rs
- client.rs
- Applier
- uninstall_linux.sh
- build-linux.sh
- fromrawhandle
- English
- IpcClient
- .new
- settings_window.c
- CodingKeys
- en_confusions.rs
- foreground.rs
- settings_window_gtk3.c
- Engine
- gen_predict_confidence.rs
- Path
- dictionary_budget.rs
- P4-8 — Baseline chất lượng engine `assist` (đo được) + công cụ `assist score`
- Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor
- properties
- Ctx
- keymap_mac.rs
- linux_tools.rs
- windows-tsf/src/ghost.rs
- en_office.rs
- Báo cáo dựng & kiểm thử — TextVN
- P4 — REVIEW LOG (Phần 4: Trợ lý ngữ pháp — Assist)
- regression_index.rs
- EmojiPickerModel
- ime_conflict_1000.rs
- merge_style_drain
- emoji_inline_pnb.rs
- smoke-imk.sh
- templates.rs
- Kế hoạch ký số (code signing) — TextVN
- vn_confusions.rs
- quality_trend.rs
- test-typing.ps1
- env-mac — Môi trường build macOS (MAC-001)
- MathContextFsm
- Bảng điều khiển TextVN — đặc tả UI thống nhất (Windows + Linux + macOS)
- RejectionTable
- common_words.rs
- PackageDescription
- text_prediction.rs
- 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)
- ResetTracker
- e2e-desktop.sh
- mem-check.sh
- soak.sh
- derive
- e2e-assist-apps.ps1
- default
- build-macos.sh
- stage-linux.sh
- build-rust.sh
- toggle.rs
- postinstall
- uninstall-check.sh
- install_macos.sh
- notarize-macos.sh
- trace_diff.rs
- uninstall_macos.sh
- Dictionary
- iostream
- keysink
- settings_window
- compose_abi.rs
- ConfigWatcher
- r2_173_prediction_chain.rs
- dirent
- command
- check_version_sync.rs
- NSRange
- Canvas
- P4-6 — Handoff AS-021 (FFI) + AS-022 (trigger): bản đồ & recipe để thi công
- properties
- imk.rs
- KeyKind
- log
- read_msix_bytes
- svc.rs
- .new
- Nộp TextVN lên Microsoft Store (bản cài .exe — silent install)
- verify-store-package.sh
- FieldDetect
- Ref
- e50_unikey_restore.rs
- IpcMessage
- TapPermission
- Foundation
- sandbox_e2e.rs
- 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT)
- emoji_catalog.rs
- crash.rs
- drive.rs
- settings_model.c
- src/style_merge.rs
- SessionDriver
- dual_mode_matrix.rs
- windows-tsf/src/replay.rs
- config/src/sandbox.rs
- IpcServerAssistTests
- os
- P0-6 — Solution spec: `textvn-session` (một nghiệp vụ cho 3 OS) + build ARM
- viqr.rs
- username_identity_1000.rs
- AppSpellProvider
- P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới
- diacritic_typo.rs
- argparse
- c_void
- P4-0 — MASTER PLAN: Trợ lý ngữ pháp tiếng Việt (Assist) cho TextVN
- loop5d_alloc.rs
- 3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft
- strategy/src/lib.rs
- dual_mode_rapid.rs
- trace.rs
- default
- rsi
- macro.rs
- FallbackSpellChain
- readme_numbers.rs
- TextVN — Bộ gõ tiếng Việt thế hệ mới cho Windows, macOS và Linux
- sandbox_mirror.rs
- Ký số TextVN — Sigstore, GPG/PGP, OpenSSL và đường lên Microsoft Store
- tv_snapshot
- main
- assist_policy_abi.rs
- Hướng dẫn sử dụng TextVN
- Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI
- ConfigStore
- prepare-ppa.sh
- pe_forwarded_exports
- tests/assist.rs
- ime_context
- ime_instance
- Json
- 3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow)
- src/xkb.rs
- e57_word_sync_fca.rs
- inflate_raw_bounded
- English
- HelpWindowTests
- en_office_phrases_10k.rs
- pipe_name
- app_bridge.rs
- P4-11 — ĐO TÀI NGUYÊN ASSIST (F61) — TIP THẬT
- windowsandmessaging
- e6_emoticon_pnb.rs
- emoji_inline_click_qa106.rs
- Phân phối Linux — kênh, store và auto-update
- textvn-portable.sh script
- Word
- os_windows.rs
- P3-8 — Đối chiếu lỗi của bộ gõ khác với TextVN Linux (2026-11-26/27)
- sign-artifacts.sh
- P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19)
- P4-3 — SPIKES chặn (S1–S4): kết luận trước khi làm P4-3/P4-4
- style_learning_100.rs
- .new
- check_mac_targets.rs
- loop3_fuzz_audit.rs
- P6-EN-MODE-AUDIT — Trợ lý & dự đoán tiếng Anh: audit + đề xuất (vòng 42)
- error_success
- unmark_as_unmark_tone
- ime_key
- English
- Rà soát backlog theo tài liệu kế hoạch — 2026-11-08
- eval.rs
- src/emoji.rs
- PLAN — Bộ gõ tiếng Việt mã nguồn mở thế hệ mới (Win · macOS · Linux)
- fix.rs
- verify_full
- display
- classifier.rs
- test_assist_result.c
- HWND
- language.rs
- Bool
- bdict.rs
- session/tests/invariants.rs
- .new
- publish-aur.sh
- GhostConfidenceInput
- Strategy
- plan_key_with
- Dictionary
- ◻ Đề xuất tính năng (ưu tiên theo giá trị user)
- gen_emoji.rs
- per_app
- hygiene_session.rs
- abnormal.rs
- ime_assist_issue
- trigger_keys
- core/src/lib.rs
- Option
- properties
- phrase_repeat.rs
- `docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)
- P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05)
- ime_context
- export_diagnostics_zip
- P0-11 — Kế hoạch chi tiết: bảng gợi ý emoji khi gõ `:`, Bảng Emoji đầy đủ từ khay, gộp "Gõ tắt & Từ điển"
- rules_win.rs
- learning_curve.rs
- gen_vocab.rs
- check_ci_paths.rs
- caps.rs
- pathlib
- EventTapController
- 3. Checklist REVIEW CHUYÊN GIA (người viết tự chạy trước; người review chạy ĐỘC LẬP)
- measure_assist_rss.ps1
- shadow
- BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)
- worker_main
- test-linux-distro-matrix.sh
- StylePending
- tsf-min/src/register.rs
- default
- macos-app/Sources/CTextVNFFI/include/textvn_ffi.h
- EditBatch
- AXSnapshot
- math
- English
- x86probe
- outputcharset
- test-linux-el8-package.sh
- Vec
- r2_171_caps_after_enter_reset.rs
- entries
- conflict_notice.rs
- tsf-min/src/lib.rs
- rules_linux.rs
- MathEngine
- p11_math_toggle.rs
- os_linux.rs
- dream_rsi_100.rs
- tis-select.swift
- Hướng dẫn Emoji & ký hiệu TextVN / TextVN Emoji & symbol guide
- eval_leak.rs
- DreamRsiStat
- display
- Chi tiết từng mục
- tone_inject_one
- tests/pipeline.rs
- Option
- vn_freq_data
- ime_result
- overlay.rs
- 5. Thẻ task
- ime_assist_result_v1
- discover.rs
- field_detect_abi.rs
- non_text_focus_gate.rs
- tests/reset.rs
- idle_ms
- items
- TextVNAppTests
- max_sentence_chars
- windows-hook/src/lib.rs
- MissDetail
- HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI)
- remove_added_languages
- P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15
- BdictDict
- BuiltInEnDict
- EmojiPicker
- number_vn.rs
- toggle_and_batch.rs
- ime_result
- rules_mac.rs
- parse_ctrl_shift_marker
- mode
- CachedFormulaStore
- AppDb
- TextTarget
- src/toggle_corpus.rs
- SessionCommand
- ime_session_out_v1
- do_register
- [0.2.93] — 2026-11-27
- build-linux-el8.sh
- e8_emoji_picker.rs
- cli
- collect_windows_env_summary
- P0 — REVIEW LOG (Phần 0: Nền tảng chung)
- e7_emoji_context.rs
- P3-4 — AT-SPI FIELD DETECT & APP PRESET (Linux) — Solution chi tiết
- collect_report
- e50_audit_edge.rs
- imk_host.rs
- cmd_watch
- test-linux-smoke.sh
- rca_v57_adversarial.rs
- A. WINDOWS
- .inject
- Khắc phục sự cố TextVN (Troubleshooting)
- English
- diag_summary.rs
- OwnerRule
- assist_overlay.rs
- build-linux-compat.sh
- textvn-settings-launcher.sh
- Summary of Changes
- apply
- in_base_lexicon_lower
- ui_strings_generated.rs
- e57_math_sync.rs
- ToggleState
- sim_run_oracle
- tv_ensure_linux_deps
- string
- AutostartManager
- bz2
- dbus_mainloop_glib
- bench/src/main.rs
- assist_action.rs
- gi_repository
- importlib_util
- json
- pil
- re
- struct
- emoji5d_session_ghost_abi.rs
- inline_autofix.rs
- test-linux-package.sh
- Commands
- subprocess
- sys
- tempfile
- unicodedata
- urllib_request
- xml_etree_elementtree
- zipfile
- corpus.rs
- rsi5_persist.rs
- rsi5_rejection_penalty.rs
- .OnKeyDown
- EN
- .testDefaultConfig
- loop5e_abi_alloc.rs
- ime_imk_input
- P0-3 — Config schema · Preset (appdb) · Strategy model · IPC
- T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005
- DictError
- getdpiforwindow
- hidpi
- BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG
- EnchantVtable
- EN
- RSI-1 — Bench KSR-oracle / Bench KSR-oracle
- DocModel
- Option
- English
- [0.2.97] — 2026-11-29
- P1-3 — STRATEGY ENGINE & APP PRESET trên Windows (WS4)
- KeyOutcome
- .new
- RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate
- ScrollWheelModifier
- Vec
- ime_imk_input
- textvn_session
- P2-3 — AX FIELD DETECT & APP PRESET (macOS) — Solution chi tiết
- EN
- BilingualDict<V, E>
- Session
- macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h
- ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`)
- R2-26 — TextVN trong tiến trình sandbox Windows (AppContainer / LPAC)
- SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5)
- [0.2.64] — 2026-11-04
- error_pipe_busy
- os_spell.rs
- textvn_config
- EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB)
- coordination/ — giao nhận việc & thông báo giữa các agent (G21)
- sf23b_session_only.rs
- Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon)
- ime_compose_plan
- mac_trace.rs
- COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`
- keymap
- ffi/include/textvn_ffi.h
- .push
- [0.2.94] — 2026-11-27
- Measure
- preflight.rs
- style_learning_v59.rs
- ime_compose_plan
- TextVN — Chỉ mục tài liệu & Giao thức Review
- emoji_browser_window.c
- ime_assist_plan
- ViState
- ARM-L3 — Phát hành gói `TextVN-<v>-linux-aarch64.tar.gz` trong `release.yml`
- ARM-L5 — Gói `.deb arm64` và `PKGBUILD`/`.SRCINFO` `aarch64`
- ARM-W3 — Đăng ký TSF trên Windows ARM64 (IsWow64Process2, forwarder & ACL 4 DLL)
- COMPAT-2 — Mở rộng ma trận distro E2E (claude-opus-c4c5a567)
- English
- Option
- doc_model.rs
- ARM-W6 — `.msixbundle` x64 + arm64 (claude-opus-7e41b2d9) — phần 1 + 2
- diacritic_style.rs
- [0.2.95] — 2026-11-27
- English
- English
- collect_linux_env_summary
- ime_session_cmd
- mk
- ARM-W5b.md
- BIZ-2 — Miss report Dream RSI (claude-opus-c4c5a567)
- R2-175 — Fcitx5 5.0.x giữ Ctrl+Shift: `textvn doctor` cảnh báo (claude-opus-c4c5a567)
- REG-1 — Sổ hồi quy + gate (claude-opus-c4c5a567)
- REG-2 — Bù bằng chứng cho mã lỗi cũ (claude-opus-c4c5a567)
- SuggestBudget
- ime_imk_op
- InlineEmoji
- apply
- ime_suggest
- PickerLayout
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
- press
- Vec
- QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60
- test-macos-universal-gate.sh
- Dict
- assist_kill_switch.rs
- Option
- ARM-M2 — E2E IMK trên runner macOS arm64 — ĐẠT MỘT PHẦN, giới hạn runner (claude-opus-c4c5a567)
- COMPAT-3 — Mở rộng ma trận e2e desktop: GNOME X11 + KDE Plasma Wayland
- FIX-V53 — test ngân sách thời gian v53 chống nhiễu runner (R2-177)
- SF-9 (Phần 1 + Phần 2 / Part 1 + Part 2) — Một nguồn chữ UI & mô hình cài đặt dùng chung 3 nền tảng
- EngineOptions
- emoji_accept.rs
- ime_session_out
- [0.2.104] — 2026-12-02
- ime_imk_input
- push_key
- ARM-W7.md
- super
- lines
- save
- SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate
- P0-10 — Plan + solution thực thi cho 5 đề xuất đã CHỐT (HY-PLAN-2026-12-01 → A)
- Trạng thái ký số macOS — Developer ID, notarization, stapling
- mac_corpus_cases.rs
- ffi_key.rs
- field-detect/tests/parity_c_swift.rs
- BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)
- E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI
- [0.2.14] — 2026-10-03
- regression-index.md
- run-distro-container.sh
- [0.2.98] — 2026-11-30
- Spike WIN-004 — UIA latency & IsPassword (`spikes/uia-probe`)
- [0.2.91] — 2026-11-26
- WndProc
- toggle_debounce_pnb.rs
- 3.1. Lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift trên cả 3 hệ điều hành
- [0.2.85] — 2026-11-22
- [0.2.96] — 2026-11-28
- tip-load-probe.c
- SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi)
- SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`)
- ime_compose_plan
- engine_boundary_fca.rs
- hmodule
- EN
- SEL-3a — Windows TSF + CUAS kiểm tra toàn bộ vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`)
- BIZ-4 — Bảng xu hướng KPI chỉ hiện bản khác biệt vượt trội / KPI trend shows only releases with an outstanding difference
- T0 — Spike & môi trường (tuần 1–2)
- ime_result
- ctype
- is_modifier_vk
- strings
- itftextinputprocessor
- ime_session_event
- Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên
- PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms)
- macos-signing-keychain.sh
- G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast
- w
- ime_assist_issue
- Added
- .run
- ime_context
- ime_session_event
- wayland-im-e2e.sh
- Option
- 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU
- ime_key
- T5 — Tray / Settings / Packaging (tuần 11–14)
- T6 — Test & hardening (tuần 15–18)
- hud_pause_ms
- AUTOBASE.md
- ime_key
- E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches
- FieldDetectCore
- LOOP-5 — 0 cấp phát heap khi gõ tiếng Việt (đường nóng `KeyDown`) / Zero heap allocations while typing Vietnamese
- LOOP-5b — 0 cấp phát cho Backspace trong từ và ranh giới khôi phục tiếng Anh / Zero allocations for in-word Backspace and English-restore boundaries
- ime_assist_plan
- LOOP-5f — 0 cấp phát trên đường IMK (macOS) / Zero allocations on the IMK (macOS) path
- emoji_guide_doc.rs
- GhostCacheCell
- valid_style_entry
- ime_assist_issue
- EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20)
- ARM-M3 — ký Developer ID + notarize trong release.yml, kiểm trên CI (claude-opus-7e41b2d9) · Developer ID signing + notarization wired into release.yml, proven on CI
- LOOP-1 phần 1 — hàng đợi đường chậm của session (P0-8 §7) · Part 1 — the session's slow-path queue
- RSI-6 phần 1 — "giấc mơ" hợp nhất hồ sơ trong phiên (P0-8 §6 M5) · Part 1 — in-session dream consolidation
- WL-1 — backend Wayland input-method-v2 cho wlroots (P0-5 §7.3) · Wayland input-method-v2 backend for wlroots
- simple_telex.rs
- ime_assist_plan
- textvn_core
- main
- QA-PNB lô sau — E29 phần ÂM (khoảng trắng kép / sau dấu câu qua FFI)
- Verified Ops — sổ thao tác / tool đã kiểm chứng
- T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007
- e55_math_keys_typed_pnb.rs
- DreamRsi
- check_sentence_on_demand
- idle_arms
- P3-6 — TEST PLAN (Linux) — Solution chi tiết
- ime_session_cmd
- package_family_full_names
- e2e-linux.sh
- e62_math_all_editors.rs
- EmptyDict
- E137 — apt-get trong CI có thử lại / CI apt-get retries
- LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event
- T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006
- EMOJI-5c.md
- ime_flag_error
- PRED-2.md
- ime_imk_op
- P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist)
- ime_imk_plan
- ime_session_cmd
- ime_session_out
- ime_suggest
- 4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging)
- [0.2.0] — 2026-09-30
- Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit
- [0.2.33] — 2026-10-18
- BR-KEEP — Khai báo giữ nhánh trên board / Declaring kept branches on the board
- E137-TO — apt trong CI có timeout kết nối / CI apt connection timeouts
- [0.2.13] — 2026-10-03
- 3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM"
- PRED-1.md
- icons.rs
- [0.2.38] — 2026-10-24
- [0.2.74] — 2026-11-08
- Vec
- [0.2.75] — 2026-11-08
- [0.2.79] — 2026-11-14
- .register
- 3.4.2. Bốn điểm nghẽn cốt lõi (Root Causes) khiến TextVN v0.2.20 tiếp tục bị từ chối
- SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`)
- ghost_abi.rs
- suggest_vn.rs
- .flagsChanged
- [0.2.81] — 2026-11-18
- [0.2.8] — 2026-10-02
- [0.2.72] — 2026-11-08
- ime_imk_op
- [0.2.73] — 2026-11-08
- ime_imk_plan
- ime_session_out
- ime_suggest
- TextVNDisplayAttributeInfo_Impl
- [0.2.29] — 2026-10-10
- ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0)
- 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)
- palette_max_results
- [0.2.35] — 2026-10-23
- audit_r2_142.rs
- 3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions)
- [0.2.42] — 2026-10-24
- EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay
- [0.2.63] — 2026-11-04
- e114_config_path.rs
- [0.2.69] — 2026-11-08
- EMOJI-5b — ghi chú thay đổi (docs roadmap đang bị giữ chỗ, ghi ở đây theo G21)
- lc_key
- P3-7 — TASKS LINUX (WBS) — Nhận việc từng task
- BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard)
- E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines
- EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI
- [0.2.55] — 2026-10-30
- Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất
- QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates
- scan_run_key_for_conflicts
- 2. Kết quả kiểm thử
- CountingAlloc
- d_appai_textvn_adapters_linux_settings_src_ui_strings_generated_h
- Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening
- style_doc.rs
- CountingAlloc
- Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành
- Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent
- with_ctx
- [0.2.106] — 2026-12-04
- linux_file_path
- IMPLEMENTATION STATUS — adapter macOS (Farch-4)
- UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A)
- style_stats_text
- .CreateInstance
- .on_keymap
- .testStyleWordIdleRoundTrip
- Fnv1a
- Security Policy
- [0.2.32] — 2026-10-12
- ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2)
- [0.2.65] — 2026-11-06
- .testAssistIdleArmsBangPhim
- [0.2.10] — 2026-10-03
- [0.2.34] — 2026-10-18
- [0.2.9] — 2026-10-02
- [0.2.54] — 2026-10-30
- [0.2.68] — 2026-11-07
- Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được
- .apply_outcome
- Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath
- Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục
- wordstabs_rect
- DIAG_EXPORT_IN_PROGRESS
- pre_translate_message
- Bản 0.2.16 — portable tự chữa trên Win11 24H2+ (B7) + hết ghost khi gỡ (0.2.15)
- Bản 0.2.31 — hoàn tất roadmap audit 3 nền tảng (A10, B7/B8/B9/B11/B12/B13, C1/C3/C7/C8/C9) + gate clippy-linux
- Bản 0.2.32 — rà soát toàn hệ thống sau 0.2.31 (R2-101…R2-115) + CI từng nền tảng
- Bản 0.2.4 — đăng ký không cần admin + clean composition + Ctrl+Shift single-path
- Bản 0.2.6 — chốt đăng ký TSF VI+EN, hết ghost registration
- Bản 0.2.9 — từ điển EN cá nhân + quy tắc ưu tiên + preflight 17 gate

## God Nodes (most connected - your core abstractions)
1. `Engine` - 225 edges
2. `TextVNInputController` - 115 edges
3. `TsfShared` - 114 edges
4. `Báo cáo dựng & kiểm thử — TextVN` - 112 edges
5. `Changelog` - 109 edges
6. `EngineHost` - 96 edges
7. `SessionCommand` - 84 edges
8. `SvcManager` - 81 edges
9. `Issue` - 80 edges
10. `Commands` - 75 edges

## Surprising Connections (you probably didn't know these)
- `Changed` --references--> `lc_drive`  [INFERRED]
  CHANGELOG.md → adapters/linux-common/include/lc_drive.h
- `Changed` --references--> `lc_drive`  [INFERRED]
  CHANGELOG.md → adapters/linux-common/include/lc_drive.h
- `Thay đổi / Changed` --references--> `lc_drive`  [INFERRED]
  CHANGELOG.md → adapters/linux-common/include/lc_drive.h
- `Thay đổi / Changed` --references--> `lc_drive`  [INFERRED]
  CHANGELOG.md → adapters/linux-common/include/lc_drive.h
- `C ABI `ime_session_set_context` (296364c0)` --references--> `lc_drive`  [INFERRED]
  coordination/changes/SF-16.md → adapters/linux-common/include/lc_drive.h

## Import Cycles
- 1-file cycle: `dict/src/os_linux.rs -> dict/src/os_linux.rs`
- 1-file cycle: `dict/src/mmap.rs -> dict/src/mmap.rs`
- 2-file cycle: `core/src/transform/vowel_table.rs -> core/src/transform/vowel_table_generated.rs -> core/src/transform/vowel_table.rs`
- 2-file cycle: `dict/src/lib.rs -> dict/src/os_windows.rs -> dict/src/lib.rs`
- 2-file cycle: `dict/src/lib.rs -> dict/src/os_linux.rs -> dict/src/lib.rs`
- 3-file cycle: `dict/src/discover.rs -> dict/src/os_linux.rs -> dict/src/lib.rs -> dict/src/discover.rs`

## Communities (881 total, 126 thin omitted)

### Community 0 - "SessionCutoverTests"
Cohesion: 0.05
Nodes (37): SessionCutoverTests, ShadowDoc, .text, Bool, Data, Int, NSEvent, UInt16 (+29 more)

### Community 1 - "board/src/lib.rs"
Cohesion: 0.07
Nodes (25): BLOCK_SECS, BOARD_PATH, BRANCH_KEEP_MAX_SECS, e152_note_chu_vi_tri_la_noi_dung_va_note_rong_bi_tu_choi(), encode(), ev(), event_line(), G25_EPOCH (+17 more)

### Community 2 - "cli/src/replay.rs"
Cohesion: 0.06
Nodes (60): action_name(), adapter_profile(), AdapterProfile, build_json(), canonical_case_rel(), caps_bits(), Case, case_without_any_expectation_is_rejected() (+52 more)

### Community 3 - "config/src/lib.rs"
Cohesion: 0.04
Nodes (53): assist_defaults_match_p4_0_section_7(), assist_full_block_parses(), ASSIST_IDLE_MS_DEFAULT, ASSIST_TRIGGER_KEYS, AssistDisplay, AssistLanguage, AssistSettings, Config (+45 more)

### Community 4 - "TsfShared"
Cohesion: 0.06
Nodes (96): FixPlan, ActiveAssist, apply_assist_suggestion(), apply_assist_undo(), apply_display_attribute(), apply_plan_inner(), apply_sentence_fix_all(), ApplyAssistFixSession (+88 more)

### Community 5 - "abnormal_1000.rs"
Cohesion: 0.06
Nodes (30): a1000_builder_deterministic_va_id_stable(), a1000_tat_ca_case_qua_4_rao_chan(), assert_utf8(), budget_for(), build_cases(), Case, clip(), DECOMP (+22 more)

### Community 6 - "windows-hook/src/main.rs"
Cohesion: 0.08
Nodes (46): CAPS_HELD, caps_lock_bit(), CAPS_TOGGLED, CTRL_DOWN, empty_ime_result(), FocusProbe, get_active_modifiers(), get_process_name_for_window() (+38 more)

### Community 7 - "toml.rs"
Cohesion: 0.14
Nodes (14): fmt, comment_trong_chuoi_khong_bi_cat(), Doc, hex_int_cho_bang_keycode(), parse(), parse_bang_doc_day_du(), parse_value(), BTreeMap (+6 more)

### Community 8 - "xtask/src/main.rs"
Cohesion: 0.11
Nodes (35): Doc, banner(), emit(), format_rust(), gen_tables(), index_of(), key_char(), KEYMAP_MAC_OUT_RUST (+27 more)

### Community 9 - "ffi/src/lib.rs"
Cohesion: 0.02
Nodes (110): assist_check_v1_fail_open_on_empty_null_and_bad_utf16(), assist_check_v1_matches_utf8_path(), assist_check_v1_utf16_offset_is_char_not_utf16(), assist_sentence_tail_v1_caps_in_chars_and_keeps_astral(), builtin_dictionary_flags_tone_errors_without_os_provider(), builtin_dictionary_is_silent_on_clean_and_abnormal_input(), check_v1_issues(), copy_str_to_c_buf() (+102 more)

### Community 10 - "String"
Cohesion: 0.07
Nodes (49): AssistDisplay, AssistSettings, .isOn, EmojiEntry, MathHotkey, MathSettings, RsiTotals, .isZero (+41 more)

### Community 11 - "vowel_table_generated.rs"
Cohesion: 0.08
Nodes (26): BREVE, CIRCUMFLEX, HORN, is_marker(), REMOVE_MARKS_KEY, Option, STROKE_DOUBLE, STROKE_KEY (+18 more)

### Community 12 - "IdleQueue<J>"
Cohesion: 0.08
Nodes (22): idle, J, Entry, Generation, IDLE_QUEUE_CAP, IdleJob, IdleQueue, IdleQueue<J> (+14 more)

### Community 13 - "cli/src/register.rs"
Cohesion: 0.05
Nodes (38): CAT_DISPLAY_ATTRIBUTE_PROVIDER, CAT_IMMERSIVE, CAT_SYSTRAY, CAT_TIP_KEYBOARD, CLSID_INNER, clsid_key(), clsid_registry_key(), CLSID_STR (+30 more)

### Community 14 - "config/src/doc.rs"
Cohesion: 0.09
Nodes (36): atomic_write(), clear_learned_removes_words_corrections_rsi_and_rejections(), create_private_dir(), default_at(), defaults(), DocKind, insert_nested(), invalid_values_are_rejected_without_changing_the_doc() (+28 more)

### Community 15 - "keymap.rs"
Cohesion: 0.04
Nodes (36): BACK, CAPSLOCK, CONTROL, DELETE, DOWN, END, ESCAPE, F1 (+28 more)

### Community 16 - "audit_r2_140.rs"
Cohesion: 0.10
Nodes (32): abnormal_ngoac_gach_ngang_tron_chu_khong_mat_ky_tu(), abnormal_tu_cuc_dai_va_ngoac_lien_tiep(), field(), learning(), mode_en(), opts(), r2_140_auto_restore_tat_van_khong_pha_chi_muc(), r2_140_quick_telex_nhan_ngoac() (+24 more)

### Community 17 - "validate.rs"
Cohesion: 0.11
Nodes (27): coda_after_nucleus_ok(), CODAS, decompose(), has_vowel(), is_valid_word(), lower(), LOWER_CAP, lower_str() (+19 more)

### Community 18 - "State"
Cohesion: 0.11
Nodes (21): caps(), load_config(), Pending, Connection, Dispatch, GlobalListContents, Instant, Option (+13 more)

### Community 19 - "telex.rs"
Cohesion: 0.08
Nodes (21): codas, f(), fold(), fold_with(), fold_with_caps(), fold_with_caps_impl(), fold_with_caps_into(), fold_with_caps_steps() (+13 more)

### Community 20 - "P1-2 — HOOK ADAPTER (Windows) — Solution chi tiết"
Cohesion: 0.11
Nodes (17): 10. Mapping task (chi tiết `P1-6-TASKS.md`), 11. Failure modes, 1. Quyết định & phạm vi, 2. Kiến trúc tiến trình, 3. Hook callback — luật bất biến, 4. Focus & field detect (không trong callback), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (bug B1 — address bar/Excel) (+9 more)

### Community 21 - "charset.rs"
Cohesion: 0.13
Nodes (31): ansi_byte(), BASE_CHARS, Charset, decode_tcvn3(), decode_vni_windows(), detect(), enc(), encode() (+23 more)

### Community 22 - "restore_en.rs"
Cohesion: 0.06
Nodes (48): am_tiet_viet_that_khong_bi_restore(), canh_bao_cai_muc_mo_ho(), chars(), complete_word(), complete_word_candidates(), complete_word_candidates_with_meta(), data_en_common_file_fires(), data_stop_en_file_is_self_consistent() (+40 more)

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
Nodes (41): extract_text(), LatexParser, LatexParser<'a>, MathNode, MAX_DEPTH, MAX_TOKENS, nested_braces(), parse_ascii() (+33 more)

### Community 27 - "engine.c"
Cohesion: 0.07
Nodes (82): adapter_hotkey_key(), gboolean, gchar, gpointer, guint, IBusText, candidate_clicked_inner(), clear_assist_ui() (+74 more)

### Community 28 - "P2-1 — IMK ADAPTER (macOS) — Solution chi tiết"
Cohesion: 0.12
Nodes (16): 10. Playbook triển khai (mapping `P2-6-TASKS.md`), 11. Chẩn đoán, 12. Failure modes, 1. Quyết định & capability, 2. Cấu trúc bundle & repo, 3. Vòng đời IMK, 4. State machine (giống `P1-1 §4`, marked text thay composition), 5. Key flow (+8 more)

### Community 29 - "syllables.rs"
Cohesion: 0.07
Nodes (22): CONFIDENCE_AMBIGUOUS, CONFIDENCE_UNAMBIGUOUS, confusable(), DATA, decompose(), dict(), dong_bat_thuong_khong_panic(), EXTRA (+14 more)

### Community 30 - "selection_check.rs"
Cohesion: 0.12
Nodes (28): ApplySelectionFixSession, DEBOUNCE_MS, get_selection_anchor(), is_selection_key_up(), MAX_SELECTION_CHARS, MAX_TRANSCODE_CHARS, MIN_EXPLICIT_SELECTION_CHARS, MIN_SELECTION_CHARS (+20 more)

### Community 31 - "ipc/src/lib.rs"
Cohesion: 0.11
Nodes (20): W, send_message(), assist_messages_round_trip(), assist_report_decodes_minimal_payload(), assist_report_round_trip_has_no_sentence_text(), AssistIssue, candidate_pipe_names(), CodecError (+12 more)

### Community 32 - "P2-2 — CGEVENTTAP FALLBACK (macOS, opt-in) — Solution chi tiết"
Cohesion: 0.12
Nodes (15): 10. Task (chi tiết `P2-6-TASKS.md`), 1. Quyết định & phạm vi, 2. Kiến trúc, 3. Callback — luật bất biến (mirror `P1-2 §3`), 4. Chọn loại tap & permission (feature-detect 3 bước — `PLAN §5.1`), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (bug B1 trên app không IMK), 5.3 `ForwardAsCommit` — chỉ chèn text, không xóa (terminal qua tap — hiếm). (+7 more)

### Community 33 - "properties"
Cohesion: 0.12
Nodes (16): type, enum, properties, enum, $ref, type, maxLength, type (+8 more)

### Community 34 - "store.rs"
Cohesion: 0.07
Nodes (29): APP_ID, ARG_AUTOSTART, ARG_GUARD, ARG_INSTALL, ARG_RELAY, build_command_line(), decide_store_run_value(), install_args() (+21 more)

### Community 35 - "ipc/src/sandbox.rs"
Cohesion: 0.10
Nodes (32): current_user_sid_string(), full_pipe_sddl_unchanged_and_has_no_appcontainer_access(), image_is_textvn_exe(), open_tray_pipe(), open_tray_pipe_from(), path_dacl_sddl(), pipe_sddl(), PipeOpen (+24 more)

### Community 36 - "EngineHost"
Cohesion: 0.05
Nodes (25): compose, ASSIST-IDLE-2 — Người gõ nhanh thấy gợi ý sau nửa giây / Fast typists see suggestions after half a second, EN, VI, AppliedFix, action_code(), EngineHost, fill_step() (+17 more)

### Community 37 - "windows-tsf/src/lib.rs"
Cohesion: 0.03
Nodes (59): after_request_edit_session(), classify_tsf_field(), config_file_path(), d16_auto_capitalize_theo_config(), DllCanUnloadNow(), DllGetClassObject(), EditSessionResult, engine_session_sentence_tail_and_glyph_len() (+51 more)

### Community 38 - "lexicon.rs"
Cohesion: 0.08
Nodes (46): Discipline, alias_index(), alias_never_collides_with_other_trigger(), ALL_ENTRIES, all_slices(), binary_search_consistency(), CHEMISTRY, CS_AI (+38 more)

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
Nodes (10): all_cases(), CASES_PART1, CASES_PART2, CASES_PART3, CASES_PART4, CASES_PART5, CASES_PART6, CASES_PART7 (+2 more)

### Community 44 - "`ffi.v1` — TextVN engine C-ABI v1 (bản chú giải cho adapter)"
Cohesion: 0.22
Nodes (8): 1. Bất biến (P0-2 §0) — đọc trước khi viết adapter, 2. Header (nguyên văn — sinh từ `ffi/include/textvn_ffi.h`), 3. Chú giải: vòng đời chuẩn của adapter, 4. Lỗi thường gặp (rút từ bug B1–B13), 5. Khi nào phải bump `IME_ABI_VERSION`, `ffi.v1` — TextVN engine C-ABI v1 (bản chú giải cho adapter), Ghi chú P4-13 — từ điển dấu thanh dựng sẵn (2026-11-08), `ime_style_profile_persist` (R2-152)

### Community 45 - "P1-4 — UI, Config, IPC, Packaging & Release (Windows) — Solution chi tiết"
Cohesion: 0.17
Nodes (11): 10. Mapping task, 1. Tray — `TextVN.exe` (chạy 1 instance, notify icon), 2. IPC server (P0-3 §4) — chạy trong tray, 3. Settings — hộp thoại Win32 (`tray/src/settings_dialog.rs`), 4. Cài đặt — `TextVN-setup-<ver>-windows-x64.exe` (Inno Setup 6.5+, x86_64), 5. Ký số & nguồn gốc (RW3 — antivirus), 6. Watchdog & process orchestration (tray), 7. Updater — crate `textvn-updater` (lib, chạy trong `TextVN.exe`) (+3 more)

### Community 46 - "P2-4 — UI, Config, IPC, Packaging & Release (macOS) — Solution chi tiết"
Cohesion: 0.17
Nodes (11): 10. Task (chi tiết `P2-6-TASKS.md`), 1. Status menu — `TextVN.app` (LSUIElement, 1 instance), 2. IPC server (mirror `P1-4 §2`) — unix socket, 3. Settings — SwiftUI (cửa sổ 1, sidebar 6 tab — parity với `P2-0`/PLAN §2.3 M6), 4. Cài đặt & gỡ — `.pkg` (per-user, không sudo — PLAN §3.7), 5. Ký số & Gatekeeper (RM3), 6. Health & restart, 7. Updater (Ed25519 "Sparkle-style" — `PLAN §3.7`) (+3 more)

### Community 47 - "appdb.v1.schema.json"
Cohesion: 0.12
Nodes (15): additionalProperties, const, $comment, $id, $ref, properties, appdb_version, min_engine_version (+7 more)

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
Cohesion: 0.07
Nodes (39): read_next_message(), assist_state_update_and_snapshot(), CLIENT, connect_tray(), GLOBAL_KEY, global_switch_from_tray_disables_every_app(), IpcClient, IpcState (+31 more)

### Community 56 - "doctor.rs"
Cohesion: 0.08
Nodes (18): BUILD_GIT_SHA, build_pkzip(), BUILD_TARGET, classify_distribution(), crc32(), current_distribution(), export_config_never_contains_user_authored_content(), MS_VI_IME_CLSID (+10 more)

### Community 57 - "Issue"
Cohesion: 0.10
Nodes (27): span_len(), Issue, Span, check(), Vec, check(), check_dates(), check_money() (+19 more)

### Community 58 - "P3-5 — TRAY, CONFIG, IPC, PACKAGING & RELEASE (Linux) — Solution chi tiết"
Cohesion: 0.18
Nodes (10): 1. Tray — StatusNotifier/AppIndicator (`PLAN §3.6`), 2. IPC server (mirror `P1-4 §2`, `P2-4 §2`), 3. Settings — GTK4 (cửa sổ 1, sidebar 6 tab — parity `P1-4 §3`, `P2-4 §3`), 4. IPC/state/health (mirror `P2-4 §6`), 5. Cài đặt & gỡ — `.deb` (primary), 6. `textvn doctor` (bản Linux — `PLAN §5.3`), 7. Update — **không self-update** (quyết định riêng của Linux), 8. Phân phối (+2 more)

### Community 59 - "cuas.rs"
Cohesion: 0.09
Nodes (55): class_name(), edit_selection(), edit_text_before_caret(), EM_GETSEL, EM_GETSELTEXT, EM_REPLACESEL, EM_SETSEL, give_up() (+47 more)

### Community 60 - "T1 — IBus core (tuần 3–6) — dep: LNX-002/003/004"
Cohesion: 0.18
Nodes (11): LNX-010 · Component XML + engine rỗng (M) — `P3-1 §8`, LNX-011 · process_key_event → PASS (M) — `P3-1 §5`, LNX-012 · Preedit + commit ngắn (L) — `P3-1 §6.1/§7`, LNX-013 · keymap translate + đổi layout (M) — `P3-1 §5.1`, LNX-014 · SelectionReplace (L) — `P3-1 §6.2`, LNX-015 · BackspaceType qua surrounding (L) — `P3-1 §6.3`, LNX-016 · focus/commit-before-hide + instance lifecycle (M) — `P3-1 §3/§7`, LNX-017 · Secure/password → `secure=1` (M, dep: LNX-005) (+3 more)

### Community 61 - "settings_dialog.rs"
Cohesion: 0.02
Nodes (100): assist_mode_hints, controls, enablewindow, normalize_word_list, about_text(), about_text_matches_every_platform(), BM_GETCHECK, BM_SETCHECK (+92 more)

### Community 62 - "assist/src/lib.rs"
Cohesion: 0.07
Nodes (36): Fix, abbrev_khong_nuot_tu_2_chu_cai_va_dau_cham_ngoac_kep(), check(), check_sentence_with(), check_sentence_with_kiem_tra_ca_dau_cau_va_spelling(), check_sentence_with_style(), check_with(), check_with_bao_tu_la_theo_tu_dien() (+28 more)

### Community 63 - "appdb/src/lib.rs"
Cohesion: 0.10
Nodes (31): AppDbError, DB, documented_metadata_and_match_clause_parse(), engine_version_is_supported(), EngineOwner, Entry, FieldRoles, first_matching_entry_and_role_win() (+23 more)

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
Nodes (54): AcceptSink, cmd_items(), ensure_class(), estimate_text_w(), GLYPH_COL, hide_hwnd(), hit_test(), hit_test_doc_theo_hang() (+46 more)

### Community 68 - "Id"
Cohesion: 0.21
Nodes (26): available_languages(), class_of(), language_match(), msg_send_available_languages(), msg_send_check_spelling(), msg_send_close_spell_document(), msg_send_count(), msg_send_guesses() (+18 more)

### Community 69 - "textvn-ffi"
Cohesion: 0.34
Nodes (20): textvn-appdb, textvn-assist, textvn-bench, textvn-board, textvn-cli, textvn-config, textvn-core, textvn-dict (+12 more)

### Community 70 - "type"
Cohesion: 0.09
Nodes (29): items, default, items, type, $comment, default, items, type (+21 more)

### Community 71 - "windows-tsf/src/compose.rs"
Cohesion: 0.04
Nodes (48): BACK, backspace_in_composition_matrix(), backspace_inside_word_refolds_and_empty_word_ends_composition(), CAPITAL, claim_hotkey_toggle_at(), composition_holds_whole_word_until_boundary(), CONTROL, ctrl_space_plan_never_inserts_space_on_pass() (+40 more)

### Community 72 - "P1-0 — WINDOWS MASTER PLAN (Phần 1)"
Cohesion: 0.22
Nodes (8): 1. Mục tiêu phần Windows (exit condition của Phần 1), 2. Kiến trúc 3 process (đã chốt với P0-1/P0-3), 3. Workstream & file solution tương ứng, 4. Lộ trình (Windows slice của PLAN §2.6), 5. Dependency graph (thứ tự kéo việc), 6. Rủi ro & mitigation (riêng Windows), 7. Definition of Done cho PHẦN 1, P1-0 — WINDOWS MASTER PLAN (Phần 1)

### Community 73 - "tray/src/lib.rs"
Cohesion: 0.05
Nodes (36): ipcserver, settings, show_settings_dialog, claim_debounced(), copy_to_wide_buf(), CTRL_SHIFT_MARKER, CTRL_SHIFT_MARKER_DECLINED, CTRL_SHIFT_MARKER_FREED (+28 more)

### Community 74 - "M0 — Spike & nền (tuần 1–2)"
Cohesion: 0.22
Nodes (9): M0 — Spike & nền (tuần 1–2), WIN-001 · Chuẩn bị môi trường build (S, dep: —), WIN-002 · SPIKE: TSF-in-Rust (L, dep: WIN-001) — **ADR-005, chặn mọi task WS2**, WIN-003 · SPIKE: đăng ký TIP per-user (M, dep: WIN-002), WIN-004 · SPIKE: UIA latency & IsPassword (M, dep: WIN-001), WIN-005 · SPIKE: hook + GHA runner session (M, dep: WIN-001), WIN-006 · Corpus `corpus/win/` đầu tiên (M, dep: —, song song), WIN-007 · Xác nhận oracle UniKey (rủi ro carry-over từ Phần 0) (S, dep: —) (+1 more)

### Community 75 - "P2-0 — macOS MASTER PLAN (Phần 2)"
Cohesion: 0.22
Nodes (8): 1. Mục tiêu phần macOS (exit condition), 2. Kiến trúc process (nhất quán với `P1-0 §2`), 3. Workstream & file solution, 4. Lộ trình (macOS slice; tuần tính từ khi bắt đầu Phần 2), 5. Dependency graph, 6. Rủi ro & mitigation (riêng macOS), 7. Definition of Done cho PHẦN 2, P2-0 — macOS MASTER PLAN (Phần 2)

### Community 76 - "fst.rs"
Cohesion: 0.07
Nodes (39): I, Builder, BuildNode, BTreeMap, Option, Self, Vec, decode_node() (+31 more)

### Community 77 - "P3-0 — LINUX MASTER PLAN (Phần 3)"
Cohesion: 0.22
Nodes (8): 1. Mục tiêu phần Linux (exit condition), 2. Kiến trúc process (nhất quán `P1-0 §2` / `P2-0 §2`), 3. Workstream & file solution, 4. Lộ trình (slice Linux; tuần tính từ khi bắt đầu Phần 3), 5. Dependency graph, 6. Rủi ro & mitigation (riêng Linux), 7. Definition of Done cho PHẦN 3, P3-0 — LINUX MASTER PLAN (Phần 3)

### Community 78 - "TextVNInputController"
Cohesion: 0.06
Nodes (32): KeyEvent, Any, AssistSettings, Bool, Data, FieldContext, Int, IpcClient (+24 more)

### Community 79 - "predict.rs"
Cohesion: 0.06
Nodes (57): ContextWordMap, adapt_capitalization(), adapt_continuation_case(), char_prefix(), complete_context_prefix_with_meta(), context1_next_words(), context2_next_words(), context_next_word_tables() (+49 more)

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
Cohesion: 0.07
Nodes (28): civil_date_from_epoch(), civil_from_days(), comma_join(), EN_EXCLUDE_IDS, EN_INTENTIONAL_REPEATS, EN_MAX_LEN, EN_MAX_SENTENCES, EN_MIN_LEN (+20 more)

### Community 84 - "EmojiBrowserModel"
Cohesion: 0.08
Nodes (24): EmojiBrowserModel, EmojiBrowserView, .body, Item, Bool, Int, Int32, OpaquePointer (+16 more)

### Community 85 - "EN"
Cohesion: 0.06
Nodes (36): AssistPolicy, Bool, TimeInterval, UInt32, UndoKey, clear, keep, undo (+28 more)

### Community 86 - "2. Cách lấy oracle"
Cohesion: 0.18
Nodes (10): 1. Kết quả kiểm tra môi trường Windows (WIN-007), 2. Cách lấy oracle, 3. Quy tắc chung, 4. Coverage yêu cầu & Tiến độ, Cách A (khuyến nghị cho CI/Linux): x-unikey CLI, Cách B: UniKey Windows trên VM/Desktop (Áp dụng cho WIN-007), Cách C (dự phòng): Bảng Unicode chuẩn + quy tắc chính tả tiếng Việt, Cách D (đã kiểm chứng 2026-11-27, máy dev Windows): build `ukengine` x-unikey 1.0.4 bằng MSVC (+2 more)

### Community 87 - "png.rs"
Cohesion: 0.14
Nodes (27): adler32(), BitWriter, CL_ORDER, crc32(), crc32_update(), decode_png_rgba(), deflate_fixed(), DIST_BASE (+19 more)

### Community 88 - "textvn-common.sh"
Cohesion: 0.14
Nodes (29): put(), install.sh script, usage(), textvn-common.sh script, tv_desktop_quote(), tv_fcitx5_abi_ok(), tv_fcitx5_env_addon_dirs(), tv_fcitx5_is_kwin_wayland() (+21 more)

### Community 89 - "art_icons.rs"
Cohesion: 0.11
Nodes (35): encode_rgba, APP_E, APP_V, apply_rounded(), art_compose_layout_and_png_size_under_hygiene_limit(), ART_SHADOW, ART_WHITE, badge_png_valid_structure() (+27 more)

### Community 90 - "config.v1.schema.json"
Cohesion: 0.25
Nodes (7): additionalProperties, $comment, $id, required, $schema, title, type

### Community 91 - "wl.rs"
Cohesion: 0.13
Nodes (20): arg_seconds(), H, main(), ExitCode, run(), Keymap, KEYMAP_FORMAT_XKB_V1, PURPOSE_PASSWORD (+12 more)

### Community 92 - "crate"
Cohesion: 0.06
Nodes (31): bat_dau_cau_thuong(), check(), is_sentence_start(), Vec, bat_cum_sai_va_giu_hoa_thuong(), check(), OFFICE_BIGRAMS, OFFICE_PHRASES (+23 more)

### Community 93 - "M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006"
Cohesion: 0.29
Nodes (7): M2 — Field detect + AppDB (tuần 7–10) — dep: WIN-004, WIN-006, WIN-030 · crate `field-detect` + rules R1–R10 (M) — `P1-3 §2`, WIN-031 · Cache + invalidation + budget 2ms (M), WIN-032 · `engine_owner` + override chain (M) — `P1-3 §4`, `P1-2 §6`, WIN-033 · appdb loader + Ed25519 verify (M) — `P0-3 §2.2`, WIN-034 · Preset 20 app + corpus ≥ 40 case (M) — `P1-3 §3`, WIN-035 · Settings: "thêm preset từ app đang chạy" (S, dep: WIN-052)

### Community 94 - "M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005"
Cohesion: 0.29
Nodes (7): M3 — Hook (tuần 7–11, song song M2) — dep: WIN-005, WIN-040 · `textvn-hook.exe` skeleton + IPC + heartbeat (M) — `P1-2 §2`, WIN-041 · Callback theo `P1-2 §3` (L), WIN-042 · Inject engine 3 modes + modifier restore (L) — `P1-2 §5`, WIN-043 · Focus + UIA worker (M) — `P1-2 §4`, WIN-044 · Rule `engine_owner` phía hook (S, dep: WIN-032), WIN-045 · Game/legacy presets + blocklist (M) — `P1-2 §8`

### Community 95 - "A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006"
Cohesion: 0.29
Nodes (7): A2 — Field detect + AppDB (tuần 7–10) — dep: MAC-005/006, MAC-030 · FieldDetect rules R1–R10 + mock tests (M) — `P2-3 §2`, MAC-031 · Cache + AXObserver + budget (M), MAC-032 · Preset 20 app + corpus ≥ 40 case (M) — `P2-3 §3`, MAC-033 · Appdb loader + Ed25519 (S) — dùng `textvn-appdb`, không viết lại, MAC-034 · Override chain `P2-3 §4` (path mac) (M), MAC-035 · Settings "thêm app đang chạy" (S, dep: MAC-052)

### Community 97 - "config.rs"
Cohesion: 0.07
Nodes (30): combo_signature(), ConfigError, custom_output_strips_backslash(), default_config_backward_compatible(), default_hotkeys(), e70_protected_hotkeys_case_insensitive(), HotkeySpec, MathConfig (+22 more)

### Community 98 - "lc_drive"
Cohesion: 0.05
Nodes (89): ime_session, lc_drive, cfg_mtime_ns, cfg_seen, cfg_size, errors, events, lc_drive_ops (+81 more)

### Community 99 - "P3-REVIEW-LOG — Phần 3 (Linux)"
Cohesion: 0.22
Nodes (8): Code Review Round 1 — Đúng & Đủ (Mã nguồn C/C++), Code Review Round 2 — Nhất quán & Sẵn sàng (Mã nguồn & Kiểm thử), Kiểm chứng sau fix (Review 2 cuối), Kết quả tổng, P3-REVIEW-LOG — Phần 3 (Linux), Review 1 — Đúng & Đủ, Review 2 — Nhất quán & Sẵn sàng, Rủi ro còn mở của Phần 3 (theo dõi, không phải finding)

### Community 100 - "spikes/README.md"
Cohesion: 0.07
Nodes (24): 1. Bảng kết quả — Local vs GHA (n=1 mỗi dòng, 3 lần dispatch GHA), 2026-11-27 — mở lại thành SPK-RUNNER (ma trận runner hiện tại), 2. Findings `S5-{n}` (không xóa), 3. Quyết định nightly (acceptance `P1-5 §1/§5`), 4. Reproduce, Spike WIN-005 — WH_KEYBOARD_LL + SendInput + UIA trên GHA (`spikes/hook-probe`), 1. Câu hỏi và tiêu chí đóng, 2. Phương pháp (+16 more)

### Community 101 - "search_emojis"
Cohesion: 0.12
Nodes (14): bilingual_diacritic_insensitive_search(), bucket_for(), bucket_index(), EmojiMru, mru_bounded_and_ranks_first_in_recent(), p2_index(), HashMap, Iterator (+6 more)

### Community 102 - "document_abi.rs"
Cohesion: 0.09
Nodes (34): borrow_utf8(), IME_DOC_FLAG_AUTO_CAPITALIZE, IME_DOC_FLAG_FRAGMENT_START, IME_DOC_FLAG_INCLUDE_SUGGESTIONS, IME_DOC_STATUS_OK, IME_DOC_STATUS_TOO_LONG, IME_DOCUMENT_ABI_VERSION, ime_document_check_v1_impl() (+26 more)

### Community 103 - "env.md — Môi trường build Windows (WIN-001)"
Cohesion: 0.33
Nodes (5): 1. Build host (máy dev), 2. Tools DoD (Handbook §4 mục 4), 3. Bằng chứng acceptance (WIN-001), 4. Gap & việc cần khi lên milestone liên quan, env.md — Môi trường build Windows (WIN-001)

### Community 104 - "A2b — EventTap opt-in (tuần 8–11, song song) — dep: MAC-009"
Cohesion: 0.33
Nodes (6): A2b — EventTap opt-in (tuần 8–11, song song) — dep: MAC-009, MAC-040 · Tap thread skeleton + owner check (M) — `P2-2 §2/§3`, MAC-041 · Callback + self-disable (M) — `P2-2 §3`, MAC-042 · Inject §5 (3 modes + marker + restore) (L), MAC-043 · Permission UX + revocation poll (M) — `P2-2 §4`, MAC-044 · Rule owner `imk|tap` + IPC sync (S, dep: MAC-034)

### Community 105 - "properties"
Cohesion: 0.05
Nodes (38): $comment, default, type, $comment, default, maximum, minimum, type (+30 more)

### Community 106 - "ByteCursor<'a>"
Cohesion: 0.33
Nodes (3): ByteCursor<'a>, Option, Self

### Community 107 - "ImeEngine"
Cohesion: 0.03
Nodes (49): AssistIssue, FFI, ImeEngine, Bool, CChar, ime_result_v1, Int64, OpaquePointer (+41 more)

### Community 108 - "when"
Cohesion: 0.33
Nodes (6): oneOf, field_role, when, additionalProperties, properties, type

### Community 109 - "P1 — REVIEW LOG (Phần 1: Windows)"
Cohesion: 0.40
Nodes (4): Cross-check checklist (Review 2) — kết quả, P1 — REVIEW LOG (Phần 1: Windows), REVIEW 1 — *Đúng & Đủ* (2026-09-27), REVIEW 2 — *Nhất quán & Sẵn sàng* (2026-09-27)

### Community 110 - "atomic"
Cohesion: 0.10
Nodes (19): ClassFactory, ClassFactory_Impl, HR_CLASS_E_NOAGGREGATION, HR_E_POINTER, HR_S_OK, OBJECT_COUNT, ObjGuard, AtomicI32 (+11 more)

### Community 111 - "entry"
Cohesion: 0.50
Nodes (4): entry, additionalProperties, required, type

### Community 112 - "id"
Cohesion: 0.50
Nodes (4): maxLength, minLength, type, id

### Community 113 - "article_an.rs"
Cohesion: 0.10
Nodes (16): A_DESPITE_VOWEL_LETTER, an_despite_consonant_letter(), bat_a_an_sai(), BOTH_OK, check(), en_issues(), expected_article(), NON_NOUN_FOLLOWERS (+8 more)

### Community 114 - "fs"
Cohesion: 0.18
Nodes (11): all_cases, btreeset, fs, path, add_splits_from(), FnMut, run(), add_curated() (+3 more)

### Community 115 - "AffixRules"
Cohesion: 0.11
Nodes (20): collections, AffixEntry, AffixRules, damerau_osa(), FlagMode, HunspellDict, MAX_DICT_FILE_BYTES, MAX_SUGGEST_SCAN (+12 more)

### Community 116 - "ffi/src/settings.rs"
Cohesion: 0.15
Nodes (35): assist_nested_paths_round_trip(), c(), c_api_round_trip(), cstr(), doc_err(), english_words_text_round_trip(), HEADER, ime_settings (+27 more)

### Community 119 - "office_productivity.rs"
Cohesion: 0.13
Nodes (15): apply_outcome(), hd_cty_macros(), key_for_char(), office_auto_capitalize_across_sentences_and_newlines(), office_backspace_mid_word_and_continue_typing(), office_bilingual_sentences_auto_restore_cleanly(), office_custom_english_words_and_escape_restore(), office_legacy_charsets_keep_sentence_tail_and_glyph_len_synced() (+7 more)

### Community 120 - "P4-10-OS-PROVIDER-SPEC.md"
Cohesion: 0.05
Nodes (40): 0. Kết luận 1 trang, 10. Phát hiện mới (đề xuất mã — **chờ chủ `P4-TASKS` cấp số**, không tự gán `Fassist-*`), 11. TL;DR cho người code, 1.1 Trait (nguồn: `assist/src/dict.rs`), 1.2 Luật tiêu thụ trait (nguồn: `assist/src/rules/spelling.rs`), 1.3 Biên FFI hiện có (nguồn: `ffi/src/lib.rs`), 1. Điểm cắm thật trong code hiện tại, 2.1 Kiểm tra **thật** crate `windows` 0.61.3 (đã grep registry cargo) (+32 more)

### Community 121 - "style_profile.rs"
Cohesion: 0.14
Nodes (21): c(), correction_for_linear(), CorrectionLookup, MAX_CORRECTIONS, MAX_ENTRY_CHARS, MAX_TOTAL_BYTES, MAX_WORDS, p7_bytes_cap_16kb() (+13 more)

### Community 122 - "XCTestCase"
Cohesion: 0.04
Nodes (42): UInt32, KeyTranslator, Data, KeyEvent, NSEvent, TISInputSource, UInt16, UInt32 (+34 more)

### Community 123 - "session_abi.rs"
Cohesion: 0.03
Nodes (108): assistitem, ime_session_free(), borrow_str(), caps_from_bits(), cmd_kind(), DEGRADE_ORDER, encode_commands(), encode_commands_degrading() (+100 more)

### Community 124 - "ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015)"
Cohesion: 0.06
Nodes (29): ARM-W4 — Bộ cài Inno Setup + portable ZIP Windows ARM64 (ADR-015), English, English — E89 CONCLUSION (2026-11-28, run cb28db20 — decisive dump), English — E89 PROBE BUGFIX (2026-11-28, run 504960ff), English — E89 round 2 (2026-11-28, CI run 46111640219), English — E89 round 3 (2026-11-28, CI run 46113896660), English — Post-review fix (E89, 2026-11-28), Kiểm chứng (+21 more)

### Community 128 - "loop4_no_clone_zero_alloc.rs"
Cohesion: 0.17
Nodes (18): debug_engine_clone_count(), full_profile(), Guard, key_down(), loop4_pure_peek_matches_real_tab_100_percent(), loop4_zero_engine_clones_on_peek_and_chain(), loop5_engine_new_does_not_prealloc_hot_buffers(), loop5_recycle_khong_doi_ket_qua() (+10 more)

### Community 129 - "Attribution dữ liệu Tatoeba (CC BY 2.0 FR)"
Cohesion: 0.10
Nodes (17): 1. Mục tiêu và phạm vi kiểm tra, 2. Kết quả kiểm tra chi tiết theo kênh, 3. Khác biệt và đối chiếu với các bộ gõ tiền nhiệm, 4. Quyết định & Kết luận, WIN-008 — Báo cáo kiểm tra tên và không gian tên "TextVN", 1. Bản attribution ngắn (để dán vào README / CHANGELOG / gói phát hành), 2. Nguồn dữ liệu, 3. Vì sao attribution là bắt buộc (+9 more)

### Community 130 - "vni.rs"
Cohesion: 0.16
Nodes (13): fold(), fold_impl(), fold_into(), fold_steps(), free_marking_off_requires_adjacent(), n(), o(), push_key() (+5 more)

### Community 131 - "emoji_picker.rs"
Cohesion: 0.05
Nodes (64): CATEGORY_TABS, CELL_H, CELL_W, clamp_to_monitor(), CLASS_NAME, create_popup_window(), D2dResources, EmojiItem (+56 more)

### Community 132 - "method/mod.rs"
Cohesion: 0.12
Nodes (32): base_keys(), DROP_SETS_MAX, f(), finish(), fix_uo(), fold(), fold_caps(), fold_caps_into() (+24 more)

### Community 133 - "Antivirus false positive (RW3) — Kaspersky flag build production"
Cohesion: 0.12
Nodes (17): 10. Sự cố 2026-10-11 — Kaspersky cách ly bản cài từ Microsoft Store (MSIX 1.2.29.0), 1. Sự việc, 2. Bang trigger — đã xác minh trên code/installer, 3. SHA256 artifacts hiện tại (dùng cho AV-1 submit), 4.1. Các phương án đã cân nhắc và lý do KHÔNG làm, 4. Ke hoach xu ly (task), 5. Runbook submit Kaspersky (AV-1), 6. Ke hoach ky so (AV-2) — theo P1-4 §5 (+9 more)

### Community 134 - "layout_button_row"
Cohesion: 0.15
Nodes (13): bang_dieu_khien_moi_control_trong_khung_khong_chong(), button_row_bien_tran_va_rong(), button_row_deu_va_khong_cat_chu(), button_row_layout(), Ctl, DIALOG_LAYOUT, display_text(), hang_nut_cung_hang_va_co_bieu_tuong() (+5 more)

### Community 135 - "win_tools.rs"
Cohesion: 0.07
Nodes (34): deflate_fixed, arm_w2_def_files_va_args_hop_le(), arm_w2_pe_is_arm64x_phan_biet_arm64x_voi_arm64_thuong_va_x64(), build_synthetic_arm64x_pe(), BuildArm64xArgs, contains_vietnamese(), decode_entities(), EXPECTED_DISPLAY_NAME (+26 more)

### Community 138 - "store_win.rs"
Cohesion: 0.12
Nodes (33): appx, commandext, shellexecutew, LaunchMode, after_tray_start(), cmd_exe_path(), CREATE_BREAKAWAY_FROM_JOB, CREATE_NO_WINDOW (+25 more)

### Community 139 - "ime_session_event"
Cohesion: 0.20
Nodes (10): ime_session_event, abi_version, arg, ch, kind, mods, now_ms, text (+2 more)

### Community 140 - "tray/src/assist.rs"
Cohesion: 0.12
Nodes (22): clean_sentence_is_silent(), decide(), enabled(), issue(), kill_switch_off_wins_over_everything(), LAST_ASSIST_TOAST_MS, long_message_is_truncated_by_chars(), notify_report() (+14 more)

### Community 142 - "guids.rs"
Cohesion: 0.31
Nodes (10): CLSID_TEXTVN_TIP, DISPATTR_TEXTVN, GUID_PRESERVED_ALT1, GUID_PRESERVED_ALT2, GUID_PRESERVED_ALT3, GUID_PRESERVED_TOGGLE, LANGID_EN, LANGID_VI (+2 more)

### Community 143 - "uia_spike.ps1"
Cohesion: 0.60
Nodes (3): Log(), Measure-It(), Test-Target()

### Community 144 - "cli/src/assist.rs"
Cohesion: 0.15
Nodes (21): ArcDict, builtin_default_flags_tone_error_and_no_dict_does_not(), cmd_assist(), cmd_score(), cmd_show(), data(), dic_flags_unknown_vietnamese_word_and_keeps_known_ones(), issue_json() (+13 more)

### Community 145 - "predict_impl"
Cohesion: 0.14
Nodes (20): build_heavy_index(), compare_prefix_candidates(), is_ext_of(), loop2b_prefix_index_footprint_budget(), mode_index(), ModeIndex, PoolMode, predict_impl() (+12 more)

### Community 147 - "Diagnostics"
Cohesion: 0.05
Nodes (32): Diagnostics, .crashCount, Date, DispatchSourceTimer, Int, TimeInterval, UInt64, NSMenu (+24 more)

### Community 149 - "autostart.rs"
Cohesion: 0.10
Nodes (39): REG_SAM_FLAGS, APP_RUN_VALUE_NAME, autostart_command(), autostart_disabled_by_user(), AUTOSTART_DISABLED_MARKER, autostart_disabled_marker_path(), autostart_effective(), autostart_suppressed_for() (+31 more)

### Community 150 - "IpcServer"
Cohesion: 0.11
Nodes (18): AssistMessageOutcome, assistReport, toggleAssist, violation, IpcServer, IpcServerDelegate, Any, Bool (+10 more)

### Community 151 - "Changelog"
Cohesion: 0.02
Nodes (103): [0.2.11] — 2026-10-03, [0.2.16] — 2026-10-03, [0.2.17] — 2026-10-03, [0.2.18] — 2026-10-03, [0.2.19] — 2026-10-04, [0.2.1] — 2026-09-30, [0.2.21] — 2026-10-04, [0.2.22] — 2026-10-04 (+95 more)

### Community 153 - "tray/src/main.rs"
Cohesion: 0.06
Nodes (68): CloseHandle(), PHỤ LỤC — Trạng thái xử lý từng phát hiện (cập nhật 2026-10-09, sau v0.2.27 + vòng rà soát 2), id_exit, current_process_is_app_container(), shell, tray_icon_uid, add_tray_icon(), APP_INSTANCE (+60 more)

### Community 154 - "menu.rs"
Cohesion: 0.08
Nodes (30): HMENU, add_radio_menu_item(), EMOJI_MENU_LABEL, ID_CURRENT_APP_TOGGLE, ID_DIACRITIC_NEW, ID_DIACRITIC_OLD, ID_EXIT, ID_EXPORT_DIAG (+22 more)

### Community 155 - "SettingsController"
Cohesion: 0.11
Nodes (17): Arc, AtomicBool, BTreeMap, DiacriticStyle, Duration, Instant, IpcServer, MacroTrigger (+9 more)

### Community 156 - "dict.rs"
Cohesion: 0.11
Nodes (16): bilingual_phan_luong_dung_vi_va_en(), BridgeDict, Budgeted, Budgeted<'a, D>, budgeted_boc_no_dictionary_fail_open(), fallback_dict_dung_primary_hoac_du_phong(), FallbackDict, NoDictionary (+8 more)

### Community 157 - "ipc_client.c"
Cohesion: 0.08
Nodes (59): lc_ipc_client, client_disconnect(), get_time_ms(), handle_ipc_message(), ipc_debug_enabled(), lc_ipc_client_check_config_reload(), lc_ipc_client_free(), lc_ipc_client_get_app_override() (+51 more)

### Community 158 - "P4-4 — Tận dụng năng lực check ngôn ngữ **có sẵn của OS/app** (OS-first) — nghiên cứu & thiết kế"
Cohesion: 0.18
Nodes (10): 0. Kết luận 1 dòng, 1. API có sẵn — đã verify (2026-10-21), 2. So sánh "OS-first" vs "tự mang từ điển", 3. Kiến trúc provider (đề xuất), 4. Quyết định mới (bổ sung D32–D37), 5. Finding mới (Fassist-67..72) — rút ra từ nghiên cứu này, 6. Tác động lộ trình, 7. Rủi ro mới (+2 more)

### Community 159 - "os_macos.rs"
Cohesion: 0.08
Nodes (18): MAX_SUGGEST_RESULTS, ObjcObject, ObjcSelector, PROBE_TIMEOUT, Duration, SEL_AVAILABLE_LANGUAGES, SEL_CHECK_SPELLING, SEL_CLOSE_DOC (+10 more)

### Community 160 - "create_dialog_controls"
Cohesion: 0.18
Nodes (18): add_button_tooltips(), center_on_work_area(), create_and_show_window(), create_control(), create_control_ex(), create_dialog_controls(), dynamic_get_dpi_for_system(), dynamic_get_dpi_for_window() (+10 more)

### Community 162 - "mmap.rs"
Cohesion: 0.07
Nodes (33): CreateFileMappingW(), CreateFileW(), FILE_ATTRIBUTE_NORMAL, file_len(), FILE_MAP_READ, FILE_SHARE_READ, GENERIC_READ, INVALID_HANDLE_VALUE (+25 more)

### Community 163 - "README.md"
Cohesion: 0.14
Nodes (6): Audit tiếp diễn — TextVN, 2026-09-30, Giới hạn và rủi ro còn mở, Lệnh tái lập, 1. Bug đã biết của bộ gõ tham chiếu → cách TextVN tránh, 2. Tính năng tham chiếu → trạng thái, Đối chiếu bộ gõ tham chiếu — tính năng & bug đã biết (2026-09-28)

### Community 164 - "package_bootstrap.rs"
Cohesion: 0.27
Nodes (18): cleanup_old_backups(), copy_dir_recursive(), copy_overwrite(), dispatch(), installed_dir_for(), Option, Path, PathBuf (+10 more)

### Community 165 - "win32-uia.lib.ps1"
Cohesion: 0.36
Nodes (4): Find-UiAElementByLocator(), Get-UiAControlType(), Initialize-TextVNUiA(), New-UiACond()

### Community 166 - "St"
Cohesion: 0.15
Nodes (17): Pending, Connection, Dispatch, GlobalListContents, Option, QueueHandle, Self, State (+9 more)

### Community 167 - "engine.cpp"
Cohesion: 0.03
Nodes (142): lc_selection_slice(), utf8_char_len(), lc_edit_batch_begin(), lc_is_emoji_hotkey(), clearPreeditNow(), InputContext, KeyEvent, KeySym (+134 more)

### Community 168 - "_"
Cohesion: 0.08
Nodes (47): emoji, _, e6e_browser_layout_va_entry_detail(), guarded(), ime_emoji_picker, IME_EMOJI_PICKER_ABI_VERSION, ime_emoji_picker_close_impl(), ime_emoji_picker_free_impl() (+39 more)

### Community 170 - "en_spelling.rs"
Cohesion: 0.17
Nodes (22): all_caps_va_chu_hoa_giua_khong_bao(), am_tiet_viet_khong_dau_khong_bao(), base_dict(), cau_tieng_viet_khong_chay_luat(), check(), check_text(), damerau_distance(), EN_SENTENCE (+14 more)

### Community 172 - "verify_targets.ps1"
Cohesion: 0.38
Nodes (10): Expand-Path(), Find-AppWindow(), Get-AppVersion(), Get-FixtureUri(), Get-ProcNameOfHwnd(), Get-ResolvedArgs(), New-ProfileDir(), Resolve-CommandPath() (+2 more)

### Community 173 - "verify.rs"
Cohesion: 0.11
Nodes (31): abi_constants(), abi_exports(), abi_structs(), default_header(), define_boc_comment_va_bo_guard(), export_dao_thu_tu_bi_phat_hien(), export_rust_dung_thu_tu_header_that(), export_thieu_ham_bi_phat_hien() (+23 more)

### Community 174 - "Performance Audit — TextVN Windows Platform"
Cohesion: 0.11
Nodes (17): 1. Non-Functional Requirements (NFR), 2. Phân tích hot path, 2a. WH_KEYBOARD_LL Hook Callback, 2b. TSF Key Event Sink, 2c. IPC Named Pipe, 3. CPU Usage Analysis, 4. Memory Footprint, 5. Startup Time Budget (+9 more)

### Community 175 - "gen_ui.rs"
Cohesion: 0.08
Nodes (50): camel(), check_snake_id(), check_text(), e99_gate_bat_bieu_tuong_ngan_o_linux_common_va_imk(), hand_copies(), HAND_WRITTEN, header(), is_generated() (+42 more)

### Community 177 - "P4-12 — Recall trên **văn bản thật** (bộ nhớ có nhãn) + FPR"
Cohesion: 0.06
Nodes (34): 10. Cập nhật 2026-10-23 — nâng recall `diacritic_typo` (đóng **D19**), 11. Cập nhật 2026-10-23 (vòng 23 — audit "như Grammarly"): FPR → 0 %, 12.1 Số đo hiện tại (cùng 2 corpus, CLI debug rebuild), 12.2 Cảnh báo: recall 83,7 % KHÔNG còn là số độc lập, 12.3 Thí nghiệm bổ sung: spelling theo âm tiết bắt được gì mà bảng TYPOS không bắt?, 12.4 Công cụ cho P4-12c, 12. Cập nhật 2026-11-08 — đo `spelling` bằng từ điển (P4-12a) và cảnh báo quá khớp, 13.1 Số đo (cùng máy, build debug) (+26 more)

### Community 178 - "spelling.rs"
Cohesion: 0.22
Nodes (17): check(), check_text(), FakeDictionary, match_case(), MAX_SUGGESTIONS, MIN_WORD_CHARS, ngan_sach_suggest_het_thi_tu_la_van_duoc_bao_khong_kem_goi_y(), no_dictionary_khong_bao_gi() (+9 more)

### Community 179 - "ime_instance_free"
Cohesion: 0.12
Nodes (35): assist_check_ignores_clean_or_english_text(), assist_check_instance_reads_sentence_buffer(), assist_plan_sentence_fix_happy_path(), assist_plan_sentence_fix_no_issues_and_rejects_bad_args(), assist_plan_sentence_fix_space_before_punct(), assist_plan_sentence_fix_tail_only_and_null_inst(), assist_rejects_bad_args(), assist_sentence_tail_and_glyph_len() (+27 more)

### Community 180 - "tray.rs"
Cohesion: 0.12
Nodes (21): handshake(), BTreeMap, Default, Option, Path, PathBuf, Self, SystemTime (+13 more)

### Community 181 - "build-release.ps1"
Cohesion: 0.31
Nodes (6): Assert-PeMachine(), Copy-DllAllowLocked(), Sign-TextVNFile(), Write-Fail(), Write-Ok(), Write-Warn()

### Community 182 - "AppDelegate"
Cohesion: 0.04
Nodes (35): AppDelegate, .frontAppEnabled, .isVietnameseMode, .vietnameseModeEnabled, Bool, Date, Int, Int32 (+27 more)

### Community 184 - "P4-1 — Đánh giá Harper (Automattic/harper) + chọn engine ngữ pháp cho TextVN"
Cohesion: 0.10
Nodes (19): 0. Quyết định (TL;DR), 10. Liên kết, 1. Harper là gì — facts (đã xác minh, không suy đoán), 2. Kiến trúc `harper-core` (master, 2026-10-20) — bản đồ module, 3. Khoảng cách tiếng Việt — bảng "mượn được gì", 4.1 PO (Product Owner), 4.2 BA (Business Analyst), 4.3 SA (Solution Architect) (+11 more)

### Community 185 - "SvcManager"
Cohesion: 0.08
Nodes (20): DocError, MutexGuard, apply_option_checkbox(), effective_enabled(), persist_keeps_unknown_keys_and_reset_keeps_macros(), AtomicBool, AtomicU64, DiacriticStyle (+12 more)

### Community 186 - "P3-3 — X11 FALLBACK (Linux, opt-in) — Solution chi tiết"
Cohesion: 0.11
Nodes (17): 10. Task (chi tiết `P3-7-TASKS.md`), 1. Quyết định & phạm vi, 2. Kiến trúc, 3. Bắt phím & callback (mirror `P1-2 §3`, `P2-2 §3`), 4. Feature detect (mirror `PLAN §5.3` — weak detection), 5.1 `BackspaceType`, 5.2 `SelectionReplace` (B1 — app không qua framework), 5.3 `ForwardAsCommit` — chèn không xóa (terminal X11 hiếm khi cần). (+9 more)

### Community 188 - "session/src/assist.rs"
Cohesion: 0.06
Nodes (60): AssistMode, ime_assist_live_key_impl(), ime_assist_undo_key_impl(), adaptive_idle_ms(), assist_trigger(), AssistTrigger, check_sentence(), CheckKind (+52 more)

### Community 189 - "hotkey.rs"
Cohesion: 0.14
Nodes (22): pcwstr, registry, CTRL_SHIFT, current(), free_ctrl_shift(), freed_configuration_leaves_other_hotkeys_alone(), hk(), language_hotkey_on_ctrl_shift_is_freed_too() (+14 more)

### Community 190 - "hygiene.rs"
Cohesion: 0.05
Nodes (50): W, find_broken_c_literals, find_mojibake_lines, read, APT_MAX_TIMEOUT_S, apt_retry(), ascii_ps1(), BANNED_APIS (+42 more)

### Community 191 - "vowel_table.rs"
Cohesion: 0.12
Nodes (21): post_fixes(), promote_uo_pair(), chars(), is_nucleus(), mark_cluster(), mark_horn(), mark_horn_pair_and_single(), mark_vowel() (+13 more)

### Community 192 - "core/tests/invariants.rs"
Cohesion: 0.18
Nodes (15): apply_checked(), e84_du_lieu_am_tiet_vn_khong_chua_tu_en_ngoai_tu_dien(), engine_never_overflows_result_or_eats_existing_text(), held_key_after_toned_word_keeps_previous_text(), key_event(), Lcg, letters(), PREFIX (+7 more)

### Community 193 - "P3-2 — FCITX5 ADDON (Linux) — Solution chi tiết"
Cohesion: 0.17
Nodes (11): 10. Failure modes, 1. Quyết định & capability, 2. Cấu trúc module, 3. Vòng đời, 4. Key flow, 5. `apply_replace` (đối chiếu `P3-1 §6` — cùng semantics, API khác), 6. Link FFI từ C++ (RL10 — spike `LNX-003`), 7. Tương thích 2 adapter song song (điều phối IBus + Fcitx5) (+3 more)

### Community 194 - ".strategy"
Cohesion: 0.05
Nodes (45): Key, OutputStrategy, backspaceType, forwardAsCommit, passthrough, preedit, selectionReplace, StrategyResolver (+37 more)

### Community 195 - "windows-tsf/src/assist.rs"
Cohesion: 0.04
Nodes (79): a2_double_space_va_space_after_punct_sua_dung(), a2_lap_tu_xoa_dung_lan_lap(), acceptance_dod_scenarios_1_to_7(), all_issue_views_giu_du_hon_3_loi_cho_mode2_va_fix_all(), apply_document_selection_fix_all(), apply_document_selection_single(), AssistCheck, AssistUndoState (+71 more)

### Community 196 - "e5_emoji_ghost.rs"
Cohesion: 0.16
Nodes (18): apply(), e2e_hint_cho_cuoi(), e2e_hint_hien_thi_them_peek_khong_doi(), e2e_khong_hint_khi_tu_khong_khop(), e2e_khong_hint_o_mat_khau(), e2e_khong_hint_o_terminal(), e2e_khong_hint_trong_math_span(), e2e_peek_van_hoat_dong_binh_thuong_khi_co_hint() (+10 more)

### Community 197 - "imk_abi.rs"
Cohesion: 0.07
Nodes (38): borrow_utf8(), IME_IMK_ABI_VERSION, IME_IMK_ARENA, IME_IMK_AT_CARET, IME_IMK_AT_MARKED_RANGE, IME_IMK_AT_SELECTION, IME_IMK_COMMIT, ime_imk_input_v1 (+30 more)

### Community 198 - "cli/src/main.rs"
Cohesion: 0.10
Nodes (21): abi_sizes(), cmd_check_dlopen(), cmd_config(), cmd_doctor(), cmd_register(), cmd_replay(), cmd_sizes(), cmd_unregister() (+13 more)

### Community 199 - "emoji_picker.c"
Cohesion: 0.41
Nodes (12): ime_instance, lc_emoji_picker, drop_core(), lc_emoji_close(), lc_emoji_format_aux(), lc_emoji_handle_key(), lc_emoji_init(), lc_emoji_open() (+4 more)

### Community 200 - "Đóng góp cho TextVN"
Cohesion: 0.11
Nodes (19): 1. Fork & Clone, 2. Tạo branch, 3. Phát triển, 4. Commit message, 5. Pull Request, 6. Phát hành version mới, Cách báo cáo lỗi (Bug Report), Cấu trúc dự án & ownership (+11 more)

### Community 201 - "say"
Cohesion: 0.14
Nodes (24): activate_for_session(), activate_tip(), active_profile_is_textvn(), com_init(), delete_tree(), do_status(), do_unregister(), icon_path() (+16 more)

### Community 202 - "dict/src/lib.rs"
Cohesion: 0.12
Nodes (32): AsRef, builder, checksum_phat_hien_hong_data(), data_assist(), dic_dau_cu_chua_hoa_khong_chua_hoa_moi(), dic_dau_moi_chua_hoa_moi_khong_chua_hoa_cu(), dic_for_each_final_tra_tat_ca_tu(), dic_vi_dau_cu_khong_chua_tu_khong_co_trong_file() (+24 more)

### Community 203 - "compose.c"
Cohesion: 0.05
Nodes (84): lc_config_state, allow_macro_when_vi_off, assist_auto_fix, assist_idle_ms, assist_mode, auto_capitalize, loaded, math_enabled (+76 more)

### Community 204 - "macro_text.rs"
Cohesion: 0.13
Nodes (17): blank_comment_and_crlf_lines_are_ignored(), entry(), error_codes_are_distinct_and_messages_non_empty(), escape(), EXPAND_MAX, format(), MacroLineError, MacroLineErrorKind (+9 more)

### Community 205 - "assist/src/document.rs"
Cohesion: 0.05
Nodes (56): build_edit(), check_document(), check_prose_slice(), CHUNK_SOFT_MAX_CHARS, DOCUMENT_MAX_CHARS, DocumentEdit, DocumentOptions, DocumentReport (+48 more)

### Community 206 - "enabled"
Cohesion: 0.13
Nodes (15): $comment, default, type, $comment, default, type, emoji_inline, enabled (+7 more)

### Community 207 - "P0-5 — Nền tảng thống nhất + chip ARM (Apple M · Windows on ARM · Linux aarch64)"
Cohesion: 0.08
Nodes (26): 10. Rủi ro, 1. Tóm tắt khuyến nghị, 2. Nghiên cứu bộ gõ — mới & nổi tiếng (2026-11-27), 3.1 Ma trận kiến trúc, 3.2 Nghiệp vụ bị viết lại 3 lần (đo 2026-11-27), 3. Hiện trạng TextVN (0.2.93), 4. "Native từ đầu" — đánh giá theo từng OS, 5.1 Kiến trúc (+18 more)

### Community 208 - "phrases.rs"
Cohesion: 0.16
Nodes (18): drop_issues_in_protected(), EN_DATA, en_set(), is_fixed_phrase(), is_fixed_phrase_for(), is_lexical(), load(), MAX_PHRASE_WORDS (+10 more)

### Community 209 - "field-detect/src/lib.rs"
Cohesion: 0.12
Nodes (20): K, CachedProbe, current_nonsecure_probe_can_use_capability_and_preset(), FieldContext, linux_and_macos_probes_respect_generation_and_security_gate(), normalize_app_id(), pending_or_secure_context_never_transforms(), probe_cache_expires_and_can_be_invalidated() (+12 more)

### Community 210 - "e2e_ibus.c"
Cohesion: 0.16
Nodes (33): app_handles(), gboolean, gchar, gpointer, guint, IBusText, check(), clear() (+25 more)

### Community 211 - "tone.rs"
Cohesion: 0.20
Nodes (19): Horn, apply_key(), apply_key_literal_when_no_vowel(), apply_key_tone_and_undo(), apply_tone(), chars(), current_tone(), key_to_tone() (+11 more)

### Community 212 - "ipc_server.rs"
Cohesion: 0.08
Nodes (40): filesystem, pipes, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, broadcast_reaches_subscriber(), client_app_id(), ClientSink, connected_client_pid() (+32 more)

### Community 213 - "e2e-assist-p6.ps1"
Cohesion: 0.31
Nodes (6): Get-ViEnabled(), Norm(), NP-Case(), Report(), Set-ViEnabled(), W-Case()

### Community 214 - "e2e_fcitx5.c"
Cohesion: 0.11
Nodes (46): app_handles(), build_config_dir(), check(), clear(), ctrl_current_im(), ctrl_set_current_im(), ctrl_shift_tap(), ctrl_tap() (+38 more)

### Community 215 - "_"
Cohesion: 0.04
Nodes (81): D2D_RECT_F, GridCache, ID2D1Bitmap, snapshot_popup_hwnd, toggle_tray_emoji_popup, _, BROWSER_COLS, BROWSER_FOOTER_H (+73 more)

### Community 216 - "key_event.rs"
Cohesion: 0.10
Nodes (48): is_modifier_vk(), active_modifiers(), clears_assist_undo(), compartment_i32(), context_blocks_typing(), defer_to_key_down(), deferred_key_disposition(), DeferredKey (+40 more)

### Community 217 - "chords.rs"
Cohesion: 0.08
Nodes (50): all_symbol_chords_three_modes(), altgr_chord(), altgr_layer_full(), armed(), ChordFsm, ChordState, double_leader_literal(), dream_rsi_delta() (+42 more)

### Community 218 - "client.rs"
Cohesion: 0.06
Nodes (30): state_file_parsing_matches_tray_schema(), ASSIST_APP_ID, backoff_doubles_to_cap_and_resets(), ClientEffect, DEFAULT_BACKOFF_INITIAL_MS, DEFAULT_BACKOFF_MAX_MS, frame_buffer_handles_short_reads_coalesced_frames_and_oversize(), FrameBuffer (+22 more)

### Community 219 - "Applier"
Cohesion: 0.19
Nodes (8): Applier, ImRequest, Option, Self, Vec, tail_bytes(), TAIL_MAX_CHARS, utf16_to_byte()

### Community 223 - "English"
Cohesion: 0.17
Nodes (11): 1. Summary of Changes, 1. Tổng quan thay đổi, 2. Kiểm chứng & Bất biến, 2. Verification & Invariants, 3. Post-Comparison Bug Fix (during SF-1f), 3. Sửa bổ sung sau đối chiếu chéo (SF-1f), 4. Giới hạn phạm vi, 4. Scope Limits (+3 more)

### Community 224 - "IpcClient"
Cohesion: 0.09
Nodes (21): IpcClient, IpcClientDelegate, Bool, DispatchSourceRead, DispatchSourceTimer, TimeInterval, UInt32, [0.2.20] — 2026-10-04 (+13 more)

### Community 225 - ".new"
Cohesion: 0.13
Nodes (17): contains_giua_cua_so_khong_reset_bo_dem(), en_us_neu_may_co_thi_provider_hoat_dong(), MacSpellChecker, phuong_thuc_tat_ca_fail_open_khong_panic(), AtomicUsize, Instant, Job, Mutex (+9 more)

### Community 226 - "settings_window.c"
Cohesion: 0.10
Nodes (53): add_escape_closes(), build_macro_page(), build_words_page(), button(), gboolean, GCallback, GFile, GFileMonitor (+45 more)

### Community 227 - "CodingKeys"
Cohesion: 0.07
Nodes (26): CodingKeys, accepts, chars_saved, corrections, count, decided, emojiInline, enabled (+18 more)

### Community 228 - "en_confusions.rs"
Cohesion: 0.14
Nodes (11): check_confusions(), check_pronoun(), check_redundant_mix(), COMPARATIVES, COPULAS, in_quotes_span(), push_replace(), REDUNDANT_MIX_PAIRS (+3 more)

### Community 229 - "foreground.rs"
Cohesion: 0.13
Nodes (18): accessibility, foregroundtracker, HWINEVENTHOOK, pwstr, threading, app_id_from_image_path(), app_of_window(), ForegroundTracker (+10 more)

### Community 230 - "settings_window_gtk3.c"
Cohesion: 0.10
Nodes (55): add_escape_closes(), build_macro_page(), build_words_page(), button(), gboolean, GCallback, GFile, GFileMonitor (+47 more)

### Community 231 - "Engine"
Cohesion: 0.06
Nodes (19): appended_part(), EmoticonSuggest, EnCompletePlan, Engine, fnv1a_chars(), GhostSource, lower_into_buf(), NextPhraseMatches (+11 more)

### Community 232 - "gen_predict_confidence.rs"
Cohesion: 0.13
Nodes (26): BucketStat, build_dev_sentences(), DEV_EN_PATH, DEV_VI_PATH, DevSentence, eval_threshold(), eval_threshold_with_breakdown(), EvalStats (+18 more)

### Community 233 - "Path"
Cohesion: 0.14
Nodes (23): append_log_line(), arm_w3_companion_dlls_for_acl_du_4_dll_tren_arm64(), arm_w3_select_inproc_dll_uu_tien_forwarder_tren_arm64(), companion_dlls_for_acl(), fresh_test_dir(), host_is_arm64(), is_arm64_host(), is_arm64_native_machine() (+15 more)

### Community 234 - "dictionary_budget.rs"
Cohesion: 0.18
Nodes (16): bo_voc_dyn_dictionary_truc_tiep_giong_ctx_dict(), bridge_dict_chuyen_tiep_dung_contains_va_suggest(), bridge_dict_voi_no_dictionary_co_tich_cac_duoc(), budget_khong_cho_phep_vuot_max_suggest(), contains_di_qua_trong_suot_va_khong_ton_ngan_sach(), CountingDictionary, dict_cham_thoi_gian_do_duoc_tang_theo_so_lan_goi(), elapsed_do_duoc_thoi_gian_dung_cho_suggest() (+8 more)

### Community 235 - "P4-8 — Baseline chất lượng engine `assist` (đo được) + công cụ `assist score`"
Cohesion: 0.12
Nodes (16): 1. Công cụ đo: `textvn-cli assist score --corpus <dir>`, 2.1 Vòng 2 (2026-10-21) — đo trên **văn bản thật** (đóng F80), 2.2 Vòng 3 (2026-10-21) — mở rộng luật ngữ pháp + `--strict` / `--per-kind`, 2.3 Vong 4 (2026-10-21) - do tren **1.500 cau that** (Tatoeba) -> 4 loi engine that, 2.4 Tu dien FST (hunspell-vi) — ket qua tra cuy (P4-4 AS-040/AS-041), 2. Kết quả đo (2026-10-21), 3. Văn bản sạch dùng để đo FPR — `corpus/assist/vi_clean_synthetic.ass`, 4.1 Finding vòng 2 (SA/QA) — phát hiện nhờ đo trên văn bản thật (+8 more)

### Community 236 - "Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor"
Cohesion: 0.22
Nodes (9): 0. Nguyên tắc (đã xác minh qua 3 lần phát hành), 0b. Một lần là xong (G23 — chủ repo 2026-11-27: "sửa 1 lần, giải quyết lỗi cho tất cả, không re-work"), A0. `cargo xtask preflight` — BẮT BUỘC exit 0 (thay cho chạy tay từng lệnh), Bằng chứng quy trình chạy thành công, Bộ docs của một bản phát hành — chú thích từng file, Checklist A — máy local (TRƯỚC khi commit/tag), Checklist B — repo/CI (SAU khi local xanh), Quy trình phát hành TextVN — bắt buộc cho mọi agent và contributor (+1 more)

### Community 237 - "properties"
Cohesion: 0.22
Nodes (9): properties, $comment, default, enum, $comment, default, enum, auto_fix (+1 more)

### Community 238 - "Ctx"
Cohesion: 0.06
Nodes (35): bat_lap_tu_thuong(), cau_mix_whitelist_theo_tu(), check(), EN_INTENTIONAL_REPEATS, INTENTIONAL_REPEATS, is_aabb(), is_compound_then_modal(), PRONOUN_CAP_FIRE (+27 more)

### Community 239 - "keymap_mac.rs"
Cohesion: 0.20
Nodes (4): MAC_KEY_COUNT, mac_to_canonical(), Option, modifier_dung_vk_is_modifier_nhan_duoc()

### Community 240 - "linux_tools.rs"
Cohesion: 0.18
Nodes (20): parse_xml, check_elf_abi(), check_ibus_component(), child_text(), component_duong_dan_dac_biet(), descendant_first(), e67_check_elf_abi_accepts_glibc_228_and_blocks_newer_or_execstack(), ElfAbiInfo (+12 more)

### Community 241 - "windows-tsf/src/ghost.rs"
Cohesion: 0.09
Nodes (24): CLASS_NAME, COLOR_GHOST, COLOR_KEY, ghost_font(), ghost_wnd_proc(), GhostText, MAX_GHOST_CHARS, measure() (+16 more)

### Community 242 - "en_office.rs"
Cohesion: 0.17
Nodes (18): add(), add_filters_non_word_keys(), base_w(), body_matches_committed_tsv(), build_rows(), is_lowercased_word(), MAX_PRED, max_pred_filter() (+10 more)

### Community 243 - "Báo cáo dựng & kiểm thử — TextVN"
Cohesion: 0.02
Nodes (83): 1. Gói phát hành, 3. Lỗi tìm ra nhờ kiểm thử thật (đã sửa trong bản này), 4. Phạm vi chưa kiểm tự động, 5. Hiệu năng, 6. Tái lập, Báo cáo dựng & kiểm thử — TextVN, Bản 0.2.100 — `textvn-session` điều khiển MẶC ĐỊNH trên cả 3 OS: Windows TSF (SF-17c) · session giữ mô hình chữ trước caret (SF-22) · Trợ lý trên Wayland (E124) · E123 (2026-11-30), Bản 0.2.101 — 0 cấp phát khi gõ (LOOP-5/5b/5c) · Trợ lý/khay đúng trên Linux (E125) + Wayland (E126/WL-2) · Linux bỏ mã gõ cũ (SF-23a-1) · E127 (2026-11-30) (+75 more)

### Community 244 - "P4 — REVIEW LOG (Phần 4: Trợ lý ngữ pháp — Assist)"
Cohesion: 0.04
Nodes (55): lc_text_ends_with(), lc_log(), applyAssistCandidate(), InputContext, string, surroundingTextBeforeCaretMatches(), textBeforeCaretMatches(), DeleteCall (+47 more)

### Community 245 - "regression_index.rs"
Cohesion: 0.13
Nodes (33): check(), check_ref(), cli(), collect_codes(), collect_tests(), discover(), e88_bootstrap_chi_dem_file_git_tracked(), INDEX (+25 more)

### Community 246 - "EmojiPickerModel"
Cohesion: 0.04
Nodes (58): EmojiPickerCore, EmojiPickerKey, backspace, char, down, enter, escape, left (+50 more)

### Community 247 - "ime_conflict_1000.rs"
Cohesion: 0.17
Nodes (19): a200_is_plain_letter_matrix(), b300_engine_pass_mapping(), build_plain_matrix(), build_sequences(), c200_inject_shape(), d300_end_to_end_sequences(), e48_dual_mode_rapid_origin_matrix_140(), e48_hook_origin_guard_prevents_textvn_duplication() (+11 more)

### Community 248 - "merge_style_drain"
Cohesion: 0.09
Nodes (20): default_assist_trigger_keys(), merge_style_drain(), parse_style_drain(), parse_style_rejections(), Vec, rsi5_style_rejections_sanitize_merge_drain_and_schema(), RsiTotals, StyleCorrection (+12 more)

### Community 249 - "emoji_inline_pnb.rs"
Cohesion: 0.22
Nodes (23): am_esc_dismiss_va_enter_khong_query_khong_nuot(), am_inline_suggest_false_khong_show(), am_khong_show_o_secure_terminal_va_cac_rao(), am_review6a_enter_chi_chap_nhan_khi_dieu_huong_tab_khi_co_query(), am_review6a_hien_bang_picker_chen_dung_glyph(), bien_xoay_vong_backspace_xoa_dau_phay_hide(), CFG_OFF, CFG_ON (+15 more)

### Community 250 - "smoke-imk.sh"
Cohesion: 0.48
Nodes (5): clear_doc(), read_doc(), say(), smoke-imk.sh script, type_keys()

### Community 251 - "templates.rs"
Cohesion: 0.14
Nodes (21): bmat_pmat_env_names(), cell(), count_utf32(), cursor_never_exceeds_length(), det_must_be_square(), generate(), hpt_and_cases(), in_bounds() (+13 more)

### Community 252 - "Kế hoạch ký số (code signing) — TextVN"
Cohesion: 0.20
Nodes (10): 1. So sánh các đường chính thống (cập nhật 2026-10-02), 2. Lộ trình đề xuất — SignPath Foundation, 3. Smart App Control / SmartScreen — kỳ vọng thực tế, 4. Việc đã wire trong repo, Bước 1 — Nộp đơn (làm một lần, maintainer tự làm), Bước 2 — Tạo project + artifact configuration trên SignPath.io, Bước 3 — Bật ký trong GitHub Actions (đã nối sẵn — chỉ cần đặt secret), Bước 4 — Khi đã có cert riêng (Certum/SSL.com, tương lai) (+2 more)

### Community 253 - "vn_confusions.rs"
Cohesion: 0.09
Nodes (24): adjacent_next_word(), adjacent_prev_word(), check(), ConfusionClass, ConfusionRule, DenyAllDict, MIN_SCORE_MARGIN, r_next() (+16 more)

### Community 254 - "quality_trend.rs"
Cohesion: 0.07
Nodes (74): biz_1_ghi_va_doc_lai_tep_kpi(), biz_1_kpi_tut_thi_do_theo_huong_tot(), cli(), collect(), derived_display(), direction(), eval_hash(), k() (+66 more)

### Community 255 - "test-typing.ps1"
Cohesion: 0.36
Nodes (4): Check(), Clear-Verified(), Codes(), Norm()

### Community 256 - "env-mac — Môi trường build macOS (MAC-001)"
Cohesion: 0.40
Nodes (4): Acceptance MAC-001, env-mac — Môi trường build macOS (MAC-001), Lệnh kiểm nhanh, Yêu cầu

### Community 257 - "MathContextFsm"
Cohesion: 0.13
Nodes (11): enter_exit_math(), escaped_block_paren_and_text_spans(), feed_dollar_toggles(), is_math_env_name(), MathContextFsm, MAX_STACK, Default, Option (+3 more)

### Community 258 - "Bảng điều khiển TextVN — đặc tả UI thống nhất (Windows + Linux + macOS)"
Cohesion: 0.13
Nodes (15): 1. Bố cục, 2. Tuỳ chọn ↔ khoá cấu hình, 3. Hành vi chung, 4.1 Tab Gõ tắt, 4.2 Tab Từ điển EN (cả 3 nền tảng, 0.2.13+), 4. Cửa sổ "Gõ tắt & Từ điển" (UI-MERGE: 2 tab — tab 0 "Gõ tắt", tab 1 "Từ điển EN"; nhãn nút/tab từ `data/ui/strings.toml` qua `cargo xtask gen-ui` cho cả 3 OS), 5. Emoji — bảng đầy đủ + bảng gợi ý `:` (QA-106), 6. Nhận diện EN/VI (không có UI riêng — hành vi engine) (+7 more)

### Community 259 - "RejectionTable"
Cohesion: 0.10
Nodes (24): absorb_persisted_adds_missing_without_overwriting_or_dirty(), cap_evicts_lowest_penalty_and_g8_sanitizes(), DECAY_INTERVAL_TICKS, dirty_snapshot_only_for_persistable_changes(), explicit_reject_suppresses_immediately_and_forgive_clears(), EXPLICIT_REJECT_WEIGHT, fold_decay(), from_persisted_empty_or_roundtrip() (+16 more)

### Community 260 - "common_words.rs"
Cohesion: 0.12
Nodes (35): as_old_style(), charset_times_method_matrix_types_correctly(), encode_anchors_match_legacy_tables(), engine(), keys_for(), Method, OutputCharset, tone_keys() (+27 more)

### Community 262 - "text_prediction.rs"
Cohesion: 0.16
Nodes (29): apply_outcome(), engine_with_predict(), key_ctrl_space(), key_for_char(), predict_engine(), press_key(), r2_120_khong_du_doan_qua_dong_moi(), r2_121_ctrl_space_khi_tat_tieng_viet_khong_ghi_cach_ao() (+21 more)

### Community 263 - "4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)"
Cohesion: 0.13
Nodes (15): 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX), 4.4. Core Engine, FFI ABI, Restore English & Data, 4.5. CI/CD, Supply Chain, VirusTotal & Microsoft Store Validation, 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT), Phát hiện C-01: Hiệu năng quét từ điển `restore_en.rs`, Phát hiện C-02: Dung lượng tập từ vựng còn quá nhỏ, Phát hiện CI-01: Script ký số chưa được gắn vào quy trình Release, Phát hiện CI-02: Đóng gói Inno Setup Silent bỏ qua đăng ký TSF (+7 more)

### Community 264 - "ResetTracker"
Cohesion: 0.22
Nodes (5): ResetKind, RESET_AFTER_ENTER_MS, ResetTracker, Option, Self

### Community 265 - "e2e-desktop.sh"
Cohesion: 0.15
Nodes (31): assist_case(), assist_log(), ctrl_hold_case(), drive_check(), fail(), gnome_session(), gnome_wl_session(), HOME (+23 more)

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

### Community 271 - "build-macos.sh"
Cohesion: 0.39
Nodes (7): build_swift(), build-macos.sh script, textvn_uni_archs_of(), textvn_uni_have_both_archs(), textvn_uni_is_macho(), textvn_uni_scan_dir(), package-macos-pkg.sh script

### Community 274 - "toggle.rs"
Cohesion: 0.09
Nodes (21): CTRL_TAP_MAX_MS, MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_SHIFT, MOD_SUPER, TOGGLE_DEBOUNCE_MS, VK_CAPITAL (+13 more)

### Community 279 - "trace_diff.rs"
Cohesion: 0.11
Nodes (40): ALLOWED_MD, AllowedRule, check_linux_session_freshness(), check_mac_session_freshness(), check_replay_freshness(), check_rule_values(), check_tsf_freshness(), collect_relative_jsonl() (+32 more)

### Community 281 - "Dictionary"
Cohesion: 0.10
Nodes (6): BridgeDict<F>, Budgeted<'_, D>, Dictionary, FallbackDict<P, F>, Vec, StubDict

### Community 290 - "compose_abi.rs"
Cohesion: 0.09
Nodes (26): call(), IME_CKEY_ALTGR, IME_CKEY_BACKSPACE, IME_CKEY_CHAR, IME_CKEY_CTRL_SPACE, IME_CKEY_ENTER, IME_CKEY_ESCAPE, IME_CKEY_OTHER (+18 more)

### Community 291 - "ConfigWatcher"
Cohesion: 0.13
Nodes (14): ConfigWatcher, TimeInterval, URL, Void, EN, SF-23b-1 — Windows TSF (adapter) + E129 + E130 + E131, SF-23b-1 — Windows TSF (adapter) + E129 + E130 + E131, SF-23b-2 — phần thuần mã cũ TSF (claude-opus-7e41b2d9, 2026-12-01) (+6 more)

### Community 292 - "r2_173_prediction_chain.rs"
Cohesion: 0.14
Nodes (32): Analysis (DEV set `corpus/dev/`, checked against the EVAL set `corpus/eval/`), Bug caught while working (fixed before the commit), Changes (`core/src/lib.rs`, `core/src/post/predict.rs`), EN, Kiểm thử, Lỗi bắt được trong lúc làm (đã sửa trước commit), Numbers (`textvn-bench dream-rsi`, dev machine, same build), Owner's decisions (2026-11-29, AskUserQuestion) (+24 more)

### Community 294 - "command"
Cohesion: 0.09
Nodes (22): find_rc_exe(), main(), Option, PathBuf, find_rc_exe(), main(), Option, PathBuf (+14 more)

### Community 295 - "check_version_sync.rs"
Cohesion: 0.19
Nodes (13): check_site(), debian_entries_without_trailer(), extract(), PLIST_KEY, repo_hien_tai_dong_bo(), Option, Vec, run() (+5 more)

### Community 296 - "NSRange"
Cohesion: 0.05
Nodes (17): IMKTextTarget, Bool, Int, TextCommandTarget, NSRange, CapitalizeMockTarget, Bool, Int (+9 more)

### Community 297 - "Canvas"
Cohesion: 0.16
Nodes (10): bbox(), box_blur_1d(), Canvas, downsample2_chinh_xac_alpha_thap(), ellipse_coverage(), paste_with_mask_doc_kenh_alpha_va_khong_panic_lech_chieu_cao(), png_roundtrip_markers_and_pixels(), rounded_rect_coverage() (+2 more)

### Community 298 - "P4-6 — Handoff AS-021 (FFI) + AS-022 (trigger): bản đồ & recipe để thi công"
Cohesion: 0.13
Nodes (14): 0. Chuỗi phụ thuộc (đã xong / sắp làm), 1.1 API công khai (đề xuất, khớp D23/D27/D29), 1.2 Quy tắc bắt buộc, 1.3 Chỗ sẽ sửa (đã đọc trong repo), 1.4 Kiểm chứng, 1. AS-021 — FFI `ime_assist_*` (C-ABI), 2.1 Luồng, 2.2 Quy tắc hành vi (D11 + D12) (+6 more)

### Community 299 - "properties"
Cohesion: 0.15
Nodes (13): properties, $comment, default, type, hide_on_auto_fix, show_on_comma, show_on_sentence_end, $comment (+5 more)

### Community 300 - "imk.rs"
Cohesion: 0.15
Nodes (31): all_outcomes(), all_states(), b11_commit_early_then_reset(), backspace_type(), commit_replaces_marked_range_or_only_boundary_when_app_committed_f9(), IMK_PLAN_MAX_OPS, ImkOp, ImkOpRef (+23 more)

### Community 301 - "KeyKind"
Cohesion: 0.08
Nodes (15): Eq, PartialEq, BoundaryPolicy, Composer, CompositionPlan, EngineStep, KeyKind, plan_key_into() (+7 more)

### Community 302 - "log"
Cohesion: 0.11
Nodes (15): ITfKeyEventSink, CompSink_Impl, EditSession_Impl, log(), FnOnce, ITfComposition, ITfCompositionSink_Impl, ITfEditSession_Impl (+7 more)

### Community 303 - "read_msix_bytes"
Cohesion: 0.16
Nodes (21): arm_w1_pe_machine_doc_dung_kien_truc(), arm_w6_msixbundle_x64_arm64(), build_synthetic_pe(), build_zip(), fake_msix_archive(), fake_msix_zip_bytes(), fake_pe(), fake_png() (+13 more)

### Community 304 - "svc.rs"
Cohesion: 0.09
Nodes (18): atomic_write_file(), corrupt_config_is_backed_up_not_lost(), default_config_dir(), failed_config_save_keeps_memory_and_version_unchanged(), failed_state_save_keeps_memory_and_version_unchanged(), migration_kill_switch_bat_lai_dung_mot_lan(), Arc, BTreeMap (+10 more)

### Community 305 - ".new"
Cohesion: 0.10
Nodes (18): Cell, Default, GUID, IEnumTfDisplayAttributeInfo, ITfDisplayAttributeInfo, ITfDisplayAttributeProvider_Impl, ObjGuard, Option (+10 more)

### Community 306 - "Nộp TextVN lên Microsoft Store (bản cài .exe — silent install)"
Cohesion: 0.08
Nodes (24): Nộp TextVN lên Microsoft Store — gói MSIX, 0. Checklist S — BẮT BUỘC 100% trước khi nộp (không bỏ bước nào), 1. Điền form Partner Center — từng ô một, 1a-bis. Trạng thái kỳ vọng của "Package validation", 1a. "Provide any switches required for silent installation…", 1a-ter. Lịch sử 7 vòng + kế hoạch nộp có thứ tự, 1b. "Installer runs in silent mode but does not require switches", 1c. "Select the languages that your application supports" (+16 more)

### Community 307 - "verify-store-package.sh"
Cohesion: 0.60
Nodes (4): die(), GNUPGHOME, verify-store-package.sh script, valid_sig()

### Community 308 - "FieldDetect"
Cohesion: 0.19
Nodes (11): Entry, FieldContext, FieldDetect, FieldRules, Date, pid_t, Set, TimeInterval (+3 more)

### Community 309 - "Ref"
Cohesion: 0.07
Nodes (32): ASSIST_KEYS, current_exe_name(), Default, F, GUID, IEnumTfDisplayAttributeInfo, ITfContext, ITfDisplayAttributeInfo (+24 more)

### Community 310 - "e50_unikey_restore.rs"
Cohesion: 0.17
Nodes (21): assert_matrix(), e50_after_restore_skip_further_restore(), e50_daat_space_no_duplicate(), e50_dat_space_no_duplicate(), e50_unikey_task_space_no_restore(), e60_ambiguous_vn_preserved_and_space_complete_guard(), e60_contrast_double_letters_and_triple_undo(), e60_freq3000_unikey_undo_sweep() (+13 more)

### Community 311 - "IpcMessage"
Cohesion: 0.08
Nodes (24): AssistReportIssue, .json, Frame, frame, needMore, violation, IpcMessage, assistReport (+16 more)

### Community 312 - "TapPermission"
Cohesion: 0.22
Nodes (7): NSLock, Bool, TimeInterval, Timer, Void, TapPermission, ApplicationServices

### Community 313 - "Foundation"
Cohesion: 0.07
Nodes (28): ImeError, invalidArg, Data, Int32, GhostPolicy, UInt32, KeyTranslatorError, noChar (+20 more)

### Community 315 - "sandbox_e2e.rs"
Cohesion: 0.18
Nodes (15): duration, io, PSID, textvn_ipc, CHILD_ENV, child_in_appcontainer(), env(), own_app_id() (+7 more)

### Community 316 - "4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT)"
Cohesion: 0.13
Nodes (15): 4.2. Module macOS (IMK, CGEventTap, AppKit Menu Bar, Packaging & Entitlements), 4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging), 4.4. Core Engine, FFI ABI, Restore English & Data, 4.5. CI/CD, Supply Chain, VirusTotal & Microsoft Store Validation, 4. CHI TIẾT KIỂM TOÁN TỪNG DÒNG MÃ (MODULE-BY-MODULE AUDIT), Phát hiện C-01: Hiệu năng quét từ điển `restore_en.rs`, Phát hiện C-02: Dung lượng tập từ vựng còn quá nhỏ, Phát hiện CI-01: Script ký số chưa được gắn vào quy trình Release (+7 more)

### Community 317 - "emoji_catalog.rs"
Cohesion: 0.08
Nodes (35): apply_context_boost(), CAT_ACTIVITIES, CAT_FOOD, CAT_GESTURES, CAT_NATURE, CAT_RECENT, CAT_SMILEYS, CAT_SYMBOLS (+27 more)

### Community 318 - "crash.rs"
Cohesion: 0.14
Nodes (25): append_panic_record(), default_log_dir(), e70_append_rotates_and_stays_readable(), e70_backtrace_keeps_symbols_drops_paths(), e70_dynamic_payload_is_never_recorded(), e70_static_payload_is_kept(), find_subslice(), INSTALL (+17 more)

### Community 319 - "drive.rs"
Cohesion: 0.11
Nodes (29): Applied, chars(), ctrl_shift(), down(), Drive, e106_idle_default_matches_config_and_ui(), e130_drain_sau_cau_hoc_lai_tu_dau(), e130_o_mat_khau_khong_hoc_g8() (+21 more)

### Community 320 - "settings_model.c"
Cohesion: 0.12
Nodes (47): edit_bool(), edit_reset(), edit_str(), edit_u32(), get_bool(), get_index(), get_u32(), patch_file() (+39 more)

### Community 321 - "src/style_merge.rs"
Cohesion: 0.20
Nodes (14): MergeOutcome, e101_so_do_dang_gom_thuoc_tung_svc_va_xoa_hoc_bo_ca_phan_chua_ghi(), merge_at(), merge_from_json(), Arc, Duration, Instant, PathBuf (+6 more)

### Community 322 - "SessionDriver"
Cohesion: 0.08
Nodes (26): SessionCmd, SessionDriver, .isActive, Bool, Data, Int64, OpaquePointer, UInt32 (+18 more)

### Community 323 - "dual_mode_matrix.rs"
Cohesion: 0.18
Nodes (28): boundary_expect(), BS, CASES, count_case(), en_common_corpus(), en_freq_corpus(), ESC, gate_total_case_count_at_least_1000() (+20 more)

### Community 324 - "windows-tsf/src/replay.rs"
Cohesion: 0.13
Nodes (28): CLASS_NAME, DeferredReplay, deliver(), HOPS, MODIFIER_POLL_MAX, MODIFIER_POLL_MS, modifiers_down(), module_instance() (+20 more)

### Community 325 - "config/src/sandbox.rs"
Cohesion: 0.17
Nodes (14): parse_style_rsi_delta(), full_config(), Option, rsi_only_drops_words_and_caps_counters(), sandbox_config_json(), sandbox_copy_keeps_typing_options_and_learning_switch(), sandbox_copy_never_contains_user_content(), SANDBOX_KEEP_KEYS (+6 more)

### Community 326 - "IpcServerAssistTests"
Cohesion: 0.09
Nodes (16): ConflictScan, IpcServerAssistTests, Any, Int, Int32, IpcServer, ack, pong (+8 more)

### Community 328 - "P0-6 — Solution spec: `textvn-session` (một nghiệp vụ cho 3 OS) + build ARM"
Cohesion: 0.11
Nodes (18): 0. Thuật ngữ, 10. An toàn & riêng tư, 11. Việc chưa chốt (ghi ADR khi chốt), 1. Mục tiêu đo được, 2. Kiến trúc, 3. Mô hình dữ liệu (Rust), 4. C ABI (`ffi/`, header `ffi/include/textvn_ffi.h`), 5. Đặc tả từng khối (nguồn hiện tại → hợp nhất → luật phải giữ) (+10 more)

### Community 329 - "viqr.rs"
Cohesion: 0.12
Nodes (15): apply_key, fold(), fold_impl(), fold_into(), fold_steps(), freeze_marker_lap(), marker_mark_index(), marker_to_tone() (+7 more)

### Community 330 - "username_identity_1000.rs"
Cohesion: 0.22
Nodes (18): a1000_builder_deterministic_va_id_stable(), a1000_username_giu_nguyen_byte_identical(), apply_outcome(), build_cases(), cap(), Case, dd(), Expect (+10 more)

### Community 331 - "AppSpellProvider"
Cohesion: 0.06
Nodes (54): lc_is_selection_check_hotkey(), appSpellContainsCallback(), AppSpellProvider, appSpellSuggestCallback(), DocumentCheckEngine, DocumentCheckOutcome, clean, failed (+46 more)

### Community 332 - "P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới"
Cohesion: 0.14
Nodes (13): 0. Thứ tự (luật của tài liệu này), 1. Review tính năng hiện tại — đo được gì, yếu ở đâu, 2. Cải tiến tính năng hiện có (sau plan cũ), 3. Tính năng mới, 4. Thẻ thực thi (nhận qua `cargo board claim`, báo cáo G25), ASSIST-1 · Trợ lý recall 83,7 % ⇒ 98,0 % (mục tiêu ≥ 90 %), FP vẫn 0 (DONE), EMOJI · Emoji thông minh ngay khi gõ — không cần mở bảng (chủ repo 2026-12-01), P0-9 — Lộ trình "bộ gõ tốt nhất": review tính năng hiện tại + kế hoạch cải tiến + tính năng mới (+5 more)

### Community 333 - "diacritic_typo.rs"
Cohesion: 0.16
Nodes (15): base_group(), bat_ca_cau_corpus_that_moi_nhat(), bat_sai_dau(), check(), giu_hoa_thuong(), has_diacritic(), khong_beu_tu_hop_le_tung_o_bang_typos(), MAX_UNKNOWN_TOKENS (+7 more)

### Community 336 - "P4-0 — MASTER PLAN: Trợ lý ngữ pháp tiếng Việt (Assist) cho TextVN"
Cohesion: 0.06
Nodes (31): 0. Tóm tắt điều hành, 10. Rủi ro & giảm thiểu (cập nhật sau vòng 3–5), 11.1 Vòng 2 — "Nhất quán & Sẵn sàng" (đã xong ở v1), 11.2 Vòng 3–5 — review chuyên sâu (2026-10-20, 3 lượt: SA/QA → Audit → PO/BA/Design), 11.3 Vòng 6 — CROSS-REVIEW (agent B, 2026-10-20) + phản hồi agent A, 11.4 Vòng 7–9 — review **sau khi implement P4-1** (2026-10-20), 11.5 Kết luận các lượt review, 11.6 Vòng 8–10 — review **sau khi làm 4 spike** (2026-10-20) → `P4-3-SPIKES.md` (+23 more)

### Community 337 - "loop5d_alloc.rs"
Cohesion: 0.25
Nodes (15): hashmap, Guard, loop5d_event_into_parity_and_pool_bounds(), loop5d_linux_and_tsf_steady_zero_allocs(), loop5d_noi_cap_phat(), loop5d_so_do_hien_tai(), measure(), Drop (+7 more)

### Community 338 - "3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft"
Cohesion: 0.17
Nodes (12): 1. Bằng chứng mã nguồn: Gói nộp lên Partner Center THỰC CHẤT VẪN LÀ GÓI PER-USER (Chỉ ghi vào HKCU), 2. Cơ chế thực tế của Microsoft Store Validator: Tại sao HKCU luôn bị mù trong Sandbox?, 3.4.1. Giải phẫu bản chất chuỗi lỗi (Dependency Chain) trong bộ thẩm định tự động của Microsoft, 3.4.3. Thiết kế bài test trên CI mô phỏng đúng 100% kỳ vọng của Microsoft Store, 3.4.4. Kế hoạch hành động dứt điểm để vượt qua Store Validation, 3.4.5. Điều tra chuyên sâu lần nộp v0.2.21: Vì sao Store vẫn tiếp tục từ chối ở 3 bài kiểm tra dù đã sửa Publisher và nâng phiên bản?, 3.4. Điều tra chuyên sâu: Giải mã 3 lỗi từ chối của Microsoft Store (Silent Install, Add/Remove Programs, Bundleware) & Thiết kế bài test CI chuẩn xác theo kỳ vọng của Microsoft, 3. Lỗ hổng định danh ký tự: Nguy cơ lệch Codepoint nghiêm trọng giữa "Linh βùi" và Partner Center (+4 more)

### Community 339 - "strategy/src/lib.rs"
Cohesion: 0.06
Nodes (25): ActionKind, Option, IME_CAP_FIELD_DETECT, IME_CAP_INJECT_VK, IME_CAP_PREEDIT, IME_CAP_SELECTION, IME_FIELD_ADDRESS_BAR, IME_FIELD_BODY (+17 more)

### Community 340 - "dual_mode_rapid.rs"
Cohesion: 0.15
Nodes (34): boundary_expect(), BS, bug2_sentence_start_explicit_shift_textvn_never_folds_or_desyncs(), CASES, CLUSTER_BASES, count_case(), e48_sentence_start_and_dual_strategy_matrix_660(), e50_identifier_boundary_never_re_restores() (+26 more)

### Community 341 - "trace.rs"
Cohesion: 0.16
Nodes (11): dispatch_accept(), enabled(), event(), File, Mutex, Option, sink(), Arguments (+3 more)

### Community 342 - "default"
Cohesion: 0.11
Nodes (19): corrections, decided, enabled, max_total_bytes, rsi, words, style_profile, suggest (+11 more)

### Community 343 - "rsi"
Cohesion: 0.09
Nodes (23): minimum, type, minimum, type, accepts, chars_saved, keys_typed, sel_fixes (+15 more)

### Community 344 - "macro.rs"
Cohesion: 0.15
Nodes (15): Emoji, emoji_glyph_is_multi_char(), apply_macro_case(), def(), emoji_tail_matches(), eq_ignore_case(), find(), macro_tail_matches() (+7 more)

### Community 345 - "FallbackSpellChain"
Cohesion: 0.14
Nodes (7): DictBackend, FallbackSpellChain, Arc, Dictionary, Send, Sync, Vec

### Community 346 - "readme_numbers.rs"
Cohesion: 0.42
Nodes (8): comma(), count(), dot(), group(), readme_corpora_numbers_match_data_files(), readme_has_no_stale_dictionary_claims(), root(), Path

### Community 347 - "TextVN — Bộ gõ tiếng Việt thế hệ mới cho Windows, macOS và Linux"
Cohesion: 0.10
Nodes (20): 0. Universal Scientific, Engineering & Math Engine (mới ở 0.2.83 — crate `textvn-math`), 1. Công thái học Dream RSI & Kiểm chuẩn Hiệu năng (P10 / G19), 1. Kiến trúc In-Process thuần khiết & An toàn bộ nhớ tuyệt đối, 2. Hệ thống Dự đoán Ngữ cảnh Song ngữ & Công thái học Dream RSI (P10), 2. Mô hình Dự đoán Ngữ cảnh P6 & Hồ sơ Phong cách P7 (Corpora 53.952 mục), 3. Kiểu Gõ & Biến Đổi Âm Vị Học Chuẩn Mực, 3. Trợ lý Ngữ pháp & Ngữ cảnh On-Device (Grammarly-Grade Offline), 4. Di sản Chuẩn UniKey 20 Năm & Tiện ích Văn phòng Hiện đại (+12 more)

### Community 348 - "sandbox_mirror.rs"
Cohesion: 0.30
Nodes (14): authorization, apply_sandbox_dacl(), ensure_dir(), io_err(), mirror_dir(), mirror_dir_dacl_is_protected_and_grants_sandbox_read_only(), mirror_writes_clean_config_and_state(), Error (+6 more)

### Community 349 - "Ký số TextVN — Sigstore, GPG/PGP, OpenSSL và đường lên Microsoft Store"
Cohesion: 0.17
Nodes (12): 1. Đánh giá ba công nghệ — cái nào giải quyết vấn đề nào, 2. Vòng 15 — những gì đã triển khai trong `release.yml`, 3. Khoá ký GPG release (TextVN Release Signing), 4. Authenticode cho Microsoft Store (chưa xong — đang chờ), 4b. macOS — Developer ID + notarization, 5. Quy tắc khóa-tay (đừng lặp), 6.1. Sự cố & Nguyên nhân gốc rễ (Sự cố R6 — 2026-10-11), 6.2. Quy tắc bắt buộc cho mọi release từ v0.2.32 (+4 more)

### Community 350 - "tv_snapshot"
Cohesion: 0.08
Nodes (26): tv_snapshot, allow_macro_when_vi_off, assist_auto_fix, assist_idle_ms, assist_mode, auto_capitalize, auto_restore_english, charset (+18 more)

### Community 351 - "main"
Cohesion: 0.29
Nodes (15): lc_edit_batch, is_cont(), lc_edit_batch_active(), lc_edit_batch_commit(), lc_edit_batch_delete(), lc_edit_batch_end(), lc_edit_batch_take(), lc_utf8_char_count() (+7 more)

### Community 352 - "assist_policy_abi.rs"
Cohesion: 0.09
Nodes (24): assist, IME_ALIVE_APPLY_1, IME_ALIVE_CLOSE, IME_ALIVE_DISMISS, IME_ALIVE_KEEP, IME_ALIVE_RECALL, ime_assist_idle_arms_impl(), ime_assist_undo_valid_impl() (+16 more)

### Community 353 - "Hướng dẫn sử dụng TextVN"
Cohesion: 0.12
Nodes (17): 1. Cài đặt, 2. Bật/tắt tiếng Việt, 3. Kiểu gõ, 4. Bảng điều khiển, 5. Gõ tắt, 6. Cấu hình, 7. Xử lý sự cố, Chẩn đoán trợ lý trên Linux (nếu gợi ý không hiện) (+9 more)

### Community 354 - "Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI"
Cohesion: 0.25
Nodes (7): 1. Microsoft nói chính xác điều gì, 2. Điều này thay đổi nhận định gì, 3. Ba con đường (đối chiếu chi phí / rủi ro / thời gian), 4. Kế hoạch chốt (theo thứ tự ưu tiên — cập nhật 2026-10-09), 5. Hiện trạng kỹ thuật đã sẵn sàng (2026-10-09), 6. Việc cần làm — checklist, Microsoft Store Policy 10.2.9 — Ký số bắt buộc cho gói EXE/MSI

### Community 355 - "ConfigStore"
Cohesion: 0.06
Nodes (32): ConfigStore, .config, Void, View, ActiveAlert, about, autostartFailed, clearLearned (+24 more)

### Community 357 - "pe_forwarded_exports"
Cohesion: 0.24
Nodes (14): build_arm64x_cli(), check_pe_imports_cli(), is_crt_runtime_dll(), is_forbidden_eager_graphics_dll(), machine_code(), map_version(), pe_forwarded_exports(), pe_imports_bytes() (+6 more)

### Community 358 - "tests/assist.rs"
Cohesion: 0.07
Nodes (22): assistmode, call(), ime_ghost_label_impl(), ghost, keykind, ASSIST_VISIBLE, ghost_str(), ghost_text() (+14 more)

### Community 359 - "ime_context"
Cohesion: 0.22
Nodes (9): ime_context, abi_version, app_id, caps, element_name, enabled, field_role, hint (+1 more)

### Community 360 - "ime_instance"
Cohesion: 0.08
Nodes (41): guarded(), ime_appdb_verify(), ime_assist_glyph_len(), ime_assist_sentence_tail(), ime_convert_selection(), ime_emoji_record_use(), ime_instance, ime_instance_new() (+33 more)

### Community 361 - "Json"
Cohesion: 0.32
Nodes (3): Json, P<'a>, Option

### Community 362 - "3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow)"
Cohesion: 0.20
Nodes (9): 1. Tổng quan kiến trúc, 2.1 Không đóng gói tĩnh (No Static Linking), 2.2 Nguồn gốc Upstream, 2. Tuân thủ Giấy phép LGPL (Linux — enchant-2 & libspelling), 3.1 Xử lý cục bộ & Không gửi qua mạng, 3.2 Phạm vi tiến trình (Process Boundaries), 3.3 Quyền kiểm soát & Kill-Switch, 3. Chính sách Quyền riêng tư & Luồng Dữ liệu (Privacy & Data Flow) (+1 more)

### Community 363 - "src/xkb.rs"
Cohesion: 0.15
Nodes (17): mod_state(), BACK, CONTROL, ESCAPE, key(), keysym_to_unicode(), keysym_to_vk_ch(), keysym_to_vk_ch_with() (+9 more)

### Community 364 - "e57_word_sync_fca.rs"
Cohesion: 0.31
Nodes (10): backspace_pops_word_buf(), backspace_resets_armed_chord(), caret_moved_clears_word(), engine_sticky(), eval_span_keeps_boundary_chars(), failed_eval_does_not_stick(), inline_eval_delete_excludes_closing_eq(), word_is_command_includes_inline_eval() (+2 more)

### Community 365 - "inflate_raw_bounded"
Cohesion: 0.21
Nodes (6): BitReader, BitReader<'a>, fixed_tables(), HuffTable, inflate_raw_bounded(), Self

### Community 366 - "English"
Cohesion: 0.09
Nodes (21): 10. Performance budgets (measured, enforced by benchmarks), 1. Bật / tắt (Enable / Disable), 1. Enable / Disable, 2. Layer A — Leader chords (`` ` ``), 2. Layer A — Leader chords (phím leader `` ` ``), 3. Layer B — AltGr (opt-in), 3. Layer B — AltGr (tùy chọn), 4. Alias tiếng Việt (gõ `\tên` + Space) (+13 more)

### Community 367 - "HelpWindowTests"
Cohesion: 0.13
Nodes (11): AppInfo, .aboutMessage, .aboutTitle, NSView, HelpWindowTests, EN, UI-HELP-2 — Cửa sổ Hướng dẫn rộng thay vì cao + tài liệu toàn bộ emoji / Wider help window + full emoji guide, VI (+3 more)

### Community 368 - "en_office_phrases_10k.rs"
Cohesion: 0.13
Nodes (26): bang_van_phong_phu_5_nhom_va_bilingual(), predict_next_phrase_candidates(), predict_prefix_candidates(), test_predict_next_phrase_english(), test_predict_next_phrase_vietnamese(), test_predict_prefix_compounds_vietnamese(), test_predict_prefix_english(), thanh_ngu_du_doan_nua_sau() (+18 more)

### Community 370 - "app_bridge.rs"
Cohesion: 0.17
Nodes (12): AppCategory, AppFormatKind, AppProfile, best_mode_for_app(), dream_rsi_formula(), dream_rsi_score(), is_protected_shortcut(), resolve_app() (+4 more)

### Community 371 - "P4-11 — ĐO TÀI NGUYÊN ASSIST (F61) — TIP THẬT"
Cohesion: 0.20
Nodes (9): 1. Phương pháp, 2. Môi trường đo, 3.1 RSS ảnh DLL (phần **quy được** cho DLL), 3.2 Toàn tiến trình (giới hạn trên — **không** quy hết cho DLL), 3. Kết quả (2026-10-22), 4. So với budget (`P4-0-MASTER-PLAN.md` D25 · P4-0 §"Perf"), 5. Việc tiếp theo, 6. Dọn dẹp sau đo (đã làm) (+1 more)

### Community 373 - "windowsandmessaging"
Cohesion: 0.15
Nodes (20): gdi, libraryloader, setfocus, EDIT, main(), HWND, LPARAM, LRESULT (+12 more)

### Community 374 - "e6_emoticon_pnb.rs"
Cohesion: 0.22
Nodes (26): accept(), apply(), char_key(), e2e_accept_lan_2_tra_none_khong_xoa_nham(), e2e_accept_roi_backspace_thi_mat_goi_y(), e2e_accept_roi_go_tiep_khong_mat_chu(), e2e_accept_thay_bang_glyph_dau(), e2e_accept_theo_so() (+18 more)

### Community 376 - "emoji_inline_click_qa106.rs"
Cohesion: 0.27
Nodes (21): ALL, am_khong_co_bang_thi_click_khong_an_khong_chen(), am_sau_click_phim_ke_khong_hien_lai_bang(), bien_chi_so_ngoai_bang_khong_doi_gi(), CFG_ON, ch_key(), click(), commit_of() (+13 more)

### Community 377 - "Phân phối Linux — kênh, store và auto-update"
Cohesion: 0.10
Nodes (19): 0. Nguyên tắc (khác gì PPA), 1. Lộ trình ba bước, 2. Việc upstream đã chuẩn bị (bằng chứng cho maintainer), Bước A — RFP (nhờ cộng đồng đóng gói) hoặc ITP (tự đóng gói rồi xin sponsor), Bước B — mentors.debian.net upload (kèm ITP), Bước C — Liên hệ Debian Input Method Team (nhanh nhất), Nộp TextVN vào Debian / Ubuntu chính thức (RFP → ITP → Sponsor), 1. Ràng buộc quyết định kênh: TextVN là IME hệ thống (+11 more)

### Community 378 - "textvn-portable.sh script"
Cohesion: 0.29
Nodes (17): tv_err(), tv_print_report_hint(), tv_process_environment(), tv_stop_ibus(), fcitx5_has_textvn(), prepare_runtime(), restore_fcitx5(), restore_ibus() (+9 more)

### Community 380 - "os_windows.rs"
Cohesion: 0.07
Nodes (47): CORRECTIVE_ACTION, cached_support(), collect_issues(), collect_suggestions(), ComApartment, create_checker(), create_factory(), en_us_neu_may_co_thi_provider_hoat_dong() (+39 more)

### Community 381 - "P3-8 — Đối chiếu lỗi của bộ gõ khác với TextVN Linux (2026-11-26/27)"
Cohesion: 0.12
Nodes (15): 1. Khác biệt kiến trúc quyết định phần lớn kết luận, 2. Lỗi tương tự CÓ ở TextVN — đã sửa trong 0.2.92, 3. KHÔNG xảy ra ở TextVN (đã kiểm bằng mã + test), 4. Khác biệt CHỦ ĐÍCH (chính sách, không sửa), 5. Giới hạn đã biết của nền tảng (ghi vào `docs/TROUBLESHOOTING.md` §4), 6. Cách tái hiện oracle (G4), 7.1 Lỗi tương tự CÓ ở TextVN — đã sửa trong 0.2.92, 7.2 KHÔNG xảy ra ở TextVN (đã kiểm bằng replay / mã) (+7 more)

### Community 384 - "P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19)"
Cohesion: 0.20
Nodes (9): 1. Dream RSI là gì, 2. Các accept-point + công thức `chars_saved`, 3. Luật `keys_typed` (G19b), 4. Drain + persist, 5. Gate + bench (G19c — KSR-oracle từ 0.2.96), 6. Audit view (G19d), Bẫy đã ghi nhận (đừng lặp), P10 — Dream RSI: đo tiết kiệm phím của user nhờ prediction (vòng 58, G19) (+1 more)

### Community 385 - "P4-3 — SPIKES chặn (S1–S4): kết luận trước khi làm P4-3/P4-4"
Cohesion: 0.20
Nodes (9): 0. Tóm tắt kết luận, 1. S1 — TSF candidate list sau commit, 2. S2 — Đọc vị trí caret (precondition D12), 3. S3 — Nguồn từ điển tiếng Việt, 4. S4a — Chi phí per-process (đo thật, Windows x64), 5. S4b — `harper-core` cho tiếng Anh (v2, không chặn v1), 6. Quyết định mới từ spike, 7. Việc còn lại sau 4 spike (+1 more)

### Community 386 - "style_learning_100.rs"
Cohesion: 0.32
Nodes (18): drain_count(), learning_engine(), letter(), press(), KeyEvent, Vec, s100_cap_200_tu(), s100_correction_note_va_drain() (+10 more)

### Community 387 - ".new"
Cohesion: 0.16
Nodes (13): entry_detail_glyph_hop_le_tra_shortcode(), entry_detail_null_glyph_khong_ub_va_tra_ok_rong(), ime_emoji_detail_v1, ime_emoji_entry_detail_impl(), ime_emoji_item_v1, ime_emoji_picker_view_impl(), ime_emoji_view_v1, put_cstr() (+5 more)

### Community 388 - "check_mac_targets.rs"
Cohesion: 0.17
Nodes (22): APP_DB, appdb(), CI_APPS, collect_preset_ids(), FIELD_ROLES, good(), has_preset_id(), LOCATOR_KEYS (+14 more)

### Community 389 - "loop3_fuzz_audit.rs"
Cohesion: 0.21
Nodes (14): down(), e102_cache_khop_uncached_khi_modifier_chot_vong_du_doan(), e102_cache_khop_uncached_khi_phim_tu_bom_chot_vong_du_doan(), fuzz(), Lcg, LETTERS, loop3_audit_fuzz_nhieu_hat_giong(), loop3_audit_fuzz_phim_thuong() (+6 more)

### Community 390 - "P6-EN-MODE-AUDIT — Trợ lý & dự đoán tiếng Anh: audit + đề xuất (vòng 42)"
Cohesion: 0.15
Nodes (12): 10. Vòng 46 (tiếp) — Pass E2 đối kháng + quét O(n²) toàn luật (2026-10-31), 11. Vòng 49-50 — MobaXterm 3-pass audit + panel che vùng gõ (2026-11-03), 1. Bản đồ đường tiếng Anh (đã trace từng nhánh), 2. Root cause đã fix (vòng 42), 3. Đề xuất (cần quyết định PO — không tự ý đổi), 4. Kiểm chứng, 5. Pass EN-1 (agent audit độc lập) — finding + fix (vòng 42), 6. Pass EN-2 (đối kháng 2 commit vòng 42) — finding + fix (vòng 42, 2026-10-31) (+4 more)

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
Nodes (12): apply_func(), apply_op(), apply_unary(), eval(), eval_delimited(), MAX_DEPTH, MAX_TOKENS, precedence() (+4 more)

### Community 399 - "src/emoji.rs"
Cohesion: 0.21
Nodes (22): CATEGORY_COUNT, e6e_browser_toan_nhom_khong_cat_36_va_dieu_huong_10_cot(), INLINE_MAX, opened(), opened_custom(), PickerKey, QUERY_MAX_CHARS, QUICK_PICK_MAX (+14 more)

### Community 400 - "PLAN — Bộ gõ tiếng Việt mã nguồn mở thế hệ mới (Win · macOS · Linux)"
Cohesion: 0.04
Nodes (46): 0. Executive Summary, 1.1 Bảng tổng hợp, 1.2 Kế thừa & from-scratch — quyết định rõ ràng, 1.3 Ma trận bug kinh niên → kế hoạch xử lý (Đây là "bài toán thật" của dự án), 1. Phân tích 7 nguồn tham chiếu (Audit of sources), 2.1 Tầm nhìn & USP, 2.2 Personas & Jobs-to-be-done, 2.3 Backlog ưu tiên (MoSCoW) (+38 more)

### Community 401 - "fix.rs"
Cohesion: 0.12
Nodes (14): apply_auto_fixes(), chi_giu_loi_can_sua(), plan_sentence_fix(), Option, Vec, select_non_overlapping_fixes(), SentenceFixPlan, sua_khoang_trang() (+6 more)

### Community 402 - "verify_full"
Cohesion: 0.24
Nodes (15): asset_size(), find(), manifest_mojibake(), MsixArchive, parse_xml(), png_size(), resolve_ns(), BTreeMap (+7 more)

### Community 403 - "display"
Cohesion: 0.25
Nodes (8): idle_ms, show_on_comma, show_on_sentence_end, additionalProperties, $comment, default, type, display

### Community 404 - "classifier.rs"
Cohesion: 0.15
Nodes (10): accepts_latex_frac(), accepts_mathml(), accepts_unicode_math(), classify(), count_occurrences(), is_currency_span(), is_hard_reject(), is_unicode_math() (+2 more)

### Community 405 - "test_assist_result.c"
Cohesion: 0.12
Nodes (31): jb_cstr(), jb_json_string(), jb_raw(), jb_u32(), lc_assist_auto_capitalize_enabled(), lc_assist_filter_auto_capitalize(), lc_assist_kind_name(), lc_assist_report_json() (+23 more)

### Community 406 - "HWND"
Cohesion: 0.15
Nodes (36): HGDIOBJ, apply_dpi_change(), delete_ui_fonts(), dialog_wnd_proc(), get_chk(), handle_diag_export_done(), handle_tsf_setup_done(), populate_controls_from_config() (+28 more)

### Community 407 - "language.rs"
Cohesion: 0.08
Nodes (34): classify(), classify_tokens(), EN_FREQ_DATA, en_freq_words(), EN_FUNCTION_WORDS, EN_MIXED_INDICATORS, has_en_indicator(), has_en_indicator_tokens() (+26 more)

### Community 408 - "Bool"
Cohesion: 0.15
Nodes (10): FieldRole, Bool, UInt32, 1. File & schema, 2. Cách chạy, 3. Acceptance (WIN-061), 4. Findings, 5. Limitation / follow-up (+2 more)

### Community 409 - "bdict.rs"
Cohesion: 0.07
Nodes (29): AFF_HEADER_LEN, BDIC_MAJOR_V2, BDIC_SIGNATURE, build_test_bdict(), FIRST_AFFIX_IS_UNUSED, HEADER_LEN, LEAF_FOLLOWING_TERMINATOR, LEAF_NODE_ADDITIONAL_MASK (+21 more)

### Community 410 - "session/tests/invariants.rs"
Cohesion: 0.11
Nodes (15): APP_IDS, BEFORE_TEXTS, count_cmds(), is_commit(), is_delete(), is_hide_preedit(), is_key_decision(), is_text_output() (+7 more)

### Community 411 - ".new"
Cohesion: 0.14
Nodes (25): dl_worker_main(), DlCmd, en_us_neu_may_co_thi_provider_hoat_dong(), feature_tat_thi_fail_open_toan_phan(), handle_job(), Job, Dictionary, Option (+17 more)

### Community 413 - "GhostConfidenceInput"
Cohesion: 0.16
Nodes (19): DEV_TUNED_NOISE, DEV_TUNED_PRECISION_TENTHS, DEV_TUNED_SAVED_KEYS, PREDICT_LAMBDA_DEN, PREDICT_LAMBDA_NUM, PREDICT_MIN_CONFIDENCE, REJECTION_PENALTY_STEP, ghost_confidence_score() (+11 more)

### Community 414 - "Strategy"
Cohesion: 0.19
Nodes (16): default_for_field, downgrade(), downgrade_without_cap(), inp(), resolve(), ResolveInput, Option, secure_field_role_passthrough() (+8 more)

### Community 415 - "plan_key_with"
Cohesion: 0.27
Nodes (18): plan_key_with(), backspace_shrinks_and_ends_when_empty(), BOTH, chars(), ctrl_space_pass_never_keeps_composition_r2_121(), delete_beyond_composition_becomes_delete_before(), enter_tab_return_real_key_without_newline_b2(), linux_overflow_commits_and_resets_c5() (+10 more)

### Community 416 - "Dictionary"
Cohesion: 0.23
Nodes (5): Dictionary, EnchantSpellChecker, MacSpellChecker, Vec, WindowsSpellChecker

### Community 417 - "◻ Đề xuất tính năng (ưu tiên theo giá trị user)"
Cohesion: 0.20
Nodes (9): A. Hoàn thiện User Style Profile (P7) — vòng tiếp theo, B. Prediction chất lượng cao hơn, C. Ổn định hệ thống, D. Trải nghiệm văn phòng (persona tiếp theo), E. Chất lượng nội bộ, Thứ tự đề xuất (nếu duyệt), ✅ Đã thực hiện (0.2.65 + vòng 56), ◻ Đề xuất tính năng (ưu tiên theo giá trị user) (+1 more)

### Community 418 - "gen_emoji.rs"
Cohesion: 0.20
Nodes (17): ALIAS_KW, category_of(), EXTRA, fold(), gen_catalog(), gen_emoticons(), is_emoji_glyph(), main() (+9 more)

### Community 419 - "per_app"
Cohesion: 0.33
Nodes (6): type, additionalProperties, $comment, default, type, per_app

### Community 420 - "hygiene_session.rs"
Cohesion: 0.07
Nodes (43): btreemap, cat_tran_va_tia_duoi_count_mot(), chia_doi_khi_co_muc_dat_nguong_va_idempotent(), consolidate(), e(), gop_trung_cong_count_idle_lay_min_sap_giam_dan(), IntoIterator, Vec (+35 more)

### Community 421 - "abnormal.rs"
Cohesion: 0.02
Nodes (33): check_sentence(), crlf_va_tab_khong_panic(), cu_m_lap_sat_ranh_gioi_cau(), double_negative_abnormal(), input_cuc_dai_khong_treo_khong_panic(), ky_tu_nul_va_ky_tu_dieu_khien(), ky_tu_zero_width_va_combining(), mot_tu_lap_hang_nghin_lan() (+25 more)

### Community 422 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 423 - "trigger_keys"
Cohesion: 0.33
Nodes (6): enum, trigger_keys, $comment, default, items, type

### Community 424 - "core/src/lib.rs"
Cohesion: 0.06
Nodes (94): ACTION_COMMIT, ACTION_PASS, ACTION_REPLACE, ACTION_RESTORE, auto_capitalize_after_dot_and_enter(), auto_capitalize_needs_space_after_dot(), auto_capitalize_only_first_letter_of_word(), backspace_after_sentence_end_cancels_auto_capitalize() (+86 more)

### Community 425 - "Option"
Cohesion: 0.15
Nodes (16): advice_for_failure(), append_register_log_tail(), DIAG_EXPORT_RESULT, DIALOG_CTX, read_log_tail(), register_and_activate_tsf(), register_log_path(), register_log_tail_reads_last_lines() (+8 more)

### Community 426 - "properties"
Cohesion: 0.14
Nodes (14): default, maxItems, type, $comment, default, type, default, maximum (+6 more)

### Community 428 - "phrase_repeat.rs"
Cohesion: 0.10
Nodes (10): looks_like_code_or_list(), bat_lap_cum_2_tu_suggestion_only(), check(), check_window(), EN_SKIP_WORDS, IMPERATIVE_AFTER, PHRASE_WHITELIST, Vec (+2 more)

### Community 429 - "`docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)"
Cohesion: 0.25
Nodes (7): 0. Cách chạy 1 app (không bỏ qua bước này), 1. Windows (20 app — `P1-5 §3`), 2. macOS (20 app — `P2-5 §3`), 3. Linux (20 app — `P3-6 §3`), 4. Ghi chú bắt buộc khi điền bảng, 5. Tóm tắt release candidate, `docs/compat.md` — Ma trận tương thích app (L7, P0-4 §1)

### Community 430 - "P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05)"
Cohesion: 0.25
Nodes (7): F1 — "uong" tự thành "ương" (phá chuẩn UniKey 20 năm), F2 — xung đột OS-IME trên TSF-bypass apps (MobaXterm), F3 — username `truong.giap` bị bind, F4 — dead-key Windows (`Ctrl+'`, `Ctrl+` + letter…), F5 — panel popup hiện liên tục che vùng gõ, P8/V55 — DFMEA + DRBFM: 5 fix phản hồi test thật của chủ repo (2026-11-05), Tổng hợp gate tests mới (vòng 55)

### Community 431 - "ime_context"
Cohesion: 0.22
Nodes (9): ime_context, abi_version, app_id, caps, element_name, enabled, field_role, hint (+1 more)

### Community 432 - "export_diagnostics_zip"
Cohesion: 0.38
Nodes (7): collect_linux_install_diag_tail(), collect_log_tail(), collect_windows_register_log_tail(), export_diagnostics_zip(), redact_paths_replaces_username(), redact_sensitive_paths(), replace_ascii_case_insensitive()

### Community 433 - "P0-11 — Kế hoạch chi tiết: bảng gợi ý emoji khi gõ `:`, Bảng Emoji đầy đủ từ khay, gộp "Gõ tắt & Từ điển""
Cohesion: 0.14
Nodes (13): 0. Hiện trạng (đã kiểm trên main `ea86a166`), 1.1 Khi nào HIỆN / CẬP NHẬT / ẨN, 1.2 Phím khi bảng ĐANG HIỆN (session nuốt — adapter không tự quyết), 1.3 Lệnh ra adapter, 1.4 Dream RSI (G19) + hiệu năng, 1.5 Test P/N/B (`session/tests/emoji_inline_pnb.rs`, chạy với `ComposePolicy::TSF`, `LINUX` và IMK), 1. EMOJI-6a — Máy trạng thái "gợi ý emoji khi gõ `:`" trong `textvn-session` (MỘT nguồn, 3 OS), 2. EMOJI-6b/c/d — Adapter VẼ bảng inline (chỉ vẽ + chuột; không quyết nghiệp vụ) (+5 more)

### Community 434 - "rules_win.rs"
Cohesion: 0.16
Nodes (13): address_or_search(), classify(), contains(), ControlType, known(), lower(), ProbeResult, role() (+5 more)

### Community 435 - "learning_curve.rs"
Cohesion: 0.42
Nodes (13): delta(), engine(), khong_hoc_rac_ban_phim_nhung_hoc_tu_that_va_viet_tat(), peek_khong_tieu_thu_delta(), press(), KeyEvent, Vec, rsi_delta_cac_luot_drain_cong_lai_bang_snapshot() (+5 more)

### Community 436 - "gen_vocab.rs"
Cohesion: 0.18
Nodes (12): diacriticstyle, is_known_en_word, normalize_tone, check_en_words10k(), EN_COMPOUND_GROUPS, gen_en_compounds(), gen_vn_compounds(), gen_vn_syllables() (+4 more)

### Community 437 - "check_ci_paths.rs"
Cohesion: 0.19
Nodes (15): closure_ffi_that_co_session_va_core(), covered(), crate_closure(), doc_danh_sach_paths_push_va_pr(), filter_lists(), missing(), normalize(), path_deps() (+7 more)

### Community 438 - "caps.rs"
Cohesion: 0.31
Nodes (4): is_closer(), is_sentence_end(), sentence_start(), starts()

### Community 440 - "EventTapController"
Cohesion: 0.05
Nodes (40): CGFlagMapper, EventTapController, .currentFrontAppID, .isActive, .isSelfDisabled, Bool, Int, NSObjectProtocol (+32 more)

### Community 441 - "3. Checklist REVIEW CHUYÊN GIA (người viết tự chạy trước; người review chạy ĐỘC LẬP)"
Cohesion: 0.11
Nodes (18): 0. Vì sao có tệp này — bài học 0.2.105 (QA-106, E147–E150), 1. Thang mức độ & phán quyết, 2. Definition of Ready (DoR) — chỉ `board claim` khi ĐỦ, 3.1 Nghiệp vụ (Business) — "làm đúng việc", 3.2 Đúng & bền (Correctness / Robustness), 3.3 Giao diện (UI — nhìn thấy), 3.4 Trải nghiệm (UX — dùng thấy), 3.5 Hiệu năng (Performance) — đo bằng số, không cảm tính (+10 more)

### Community 444 - "BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)"
Cohesion: 0.14
Nodes (12): 1.1. Hiện trạng Git & Trạng thái nhánh, 1.2. Nhận định từ Chuyên gia Kiểm toán, 1. TỔNG QUAN TÌNH TRẠNG REPOSITORY & CÁC COMMIT MỚI NHẤT, 5.1. Ký số Windows (Authenticode qua SignPath Foundation / Azure Trusted Signing), 5.2. Ký số & Notarization macOS (Apple Developer ID Application & Installer), 5.3. Ký số & Phân phối Linux (GPG, PPA, COPR, AUR, Flatpak), 5. LỘ TRÌNH KÝ SỐ CHÍNH THỨC & SẴN SÀNG CHO MỌI NGƯỜI DÙNG, 6. PHƯƠNG ÁN XỬ LÝ TRIỆT ĐỂ (STEP-BY-STEP REMEDIATION BLUEPRINT) (+4 more)

### Community 445 - "worker_main"
Cohesion: 0.21
Nodes (12): Job, Pool, raw_pool_pop(), raw_pool_push(), c_void, Drop, Receiver, SyncSender (+4 more)

### Community 446 - "test-linux-distro-matrix.sh"
Cohesion: 0.56
Nodes (8): cleanup(), distro_fcitx5_e2e(), distro_ibus_install(), distro_ibus_portable(), distro_system_install(), fail(), new_test_home(), test-linux-distro-matrix.sh script

### Community 447 - "StylePending"
Cohesion: 0.40
Nodes (4): BTreeMap, Debug, Formatter, StylePending

### Community 448 - "tsf-min/src/register.rs"
Cohesion: 0.20
Nodes (20): ITfInputProcessorProfiles, activate(), clsid_key(), com_init(), dll_path(), guid_str(), ILOT_DEFPROFILE, install() (+12 more)

### Community 449 - "default"
Cohesion: 0.13
Nodes (15): altgr_enabled, chord_timeout_ms, clipboard_smart_paste, custom_keybindings, hotkeys, hud_pause_ms, leader_key, output_mode (+7 more)

### Community 450 - "macos-app/Sources/CTextVNFFI/include/textvn_ffi.h"
Cohesion: 0.12
Nodes (16): ime_assist_result, abi_version, count, issues, ime_document_report, ime_emoji_picker, ime_instance, ime_os_spell (+8 more)

### Community 451 - "EditBatch"
Cohesion: 0.19
Nodes (3): EditBatch, Option, Self

### Community 454 - "English"
Cohesion: 0.10
Nodes (20): 0. Universal Scientific, Engineering & Math Engine (new in 0.2.83 — `textvn-math` crate), 1. Dream RSI Ergonomic Metrics & Performance Benchmarks (P10 / G19), 1. Pure In-Process Architecture & Uncompromising Memory Safety, 2. Contextual Bilingual Prediction & Dream RSI Ergonomics (P10), 2. Contextual Prediction Model P6 & User Style Profile P7 (53,952-Entry Corpora), 3. On-Device Grammar & Context Assistant (Grammarly-Grade Offline), 3. Typing Engines & Phonotactic Transformation Standard, 4. 20-Year UniKey Heritage Standard & Modern Office Utilities (+12 more)

### Community 457 - "test-linux-el8-package.sh"
Cohesion: 0.56
Nodes (8): cleanup(), el8_install(), el8_portable(), el8_system_install(), el8_wayland_live_portable(), fail(), new_el8_home(), test-linux-el8-package.sh script

### Community 458 - "Vec"
Cohesion: 0.15
Nodes (24): collect_phrase_matches(), du_lieu_phrases_invariant(), en_phrase_rows(), khong_du_doan_qua_dong_moi(), loop2_next_phrase_personal_stack_words(), loop2_prefix_index_exact_parity(), may_end_two_word_phrase(), next_phrase_matches_impl() (+16 more)

### Community 459 - "r2_171_caps_after_enter_reset.rs"
Cohesion: 0.29
Nodes (14): auto_capitalize_off_is_untouched(), caps_after_enter_survives_toolkit_reset(), caps_after_enter_without_reset_unchanged(), double_reset_after_enter_still_capitalizes(), enter(), enter_then_click_elsewhere_does_not_capitalize(), opts(), other_tails_with_control_chars_still_rejected() (+6 more)

### Community 460 - "entries"
Cohesion: 0.50
Nodes (4): items, type, $ref, entries

### Community 461 - "conflict_notice.rs"
Cohesion: 0.23
Nodes (12): balloon_text(), ConflictSummary, e70_balloon_text_fits_shell_limit(), e70_notify_once_per_conflict_set(), e70_summarize_keeps_only_conflicts_and_skips_ctrl_shift(), HANDLED_ELSEWHERE, JSON, MARKER_FILE (+4 more)

### Community 462 - "tsf-min/src/lib.rs"
Cohesion: 0.17
Nodes (18): ClassFactory, CompSink, DllCanUnloadNow(), DllGetClassObject(), HR_CLASSNOTAVAILABLE, HR_E_NOTIMPL, HR_E_POINTER, HR_S_FALSE (+10 more)

### Community 463 - "rules_linux.rs"
Cohesion: 0.25
Nodes (16): ATSPI_FLAG_PASSWORD, AtspiSnapshot, chat_apps_and_elements_select_backspace_type(), classify(), has_word_icase(), is_terminal_app(), LinuxProbeResult, none_snapshot_is_fail_safe_unknown() (+8 more)

### Community 464 - "MathEngine"
Cohesion: 0.14
Nodes (8): AppGuard, is_math_boundary(), is_non_text_latex_cmd(), is_word_boundary(), MathEngine, MAX_WORD_BUF, Option, Self

### Community 465 - "p11_math_toggle.rs"
Cohesion: 0.35
Nodes (11): math_default_off_normal_typing_unchanged(), math_enabled_passthrough_counts_keys_typed_once(), math_span_suspends_telex_and_counts_once(), math_sticky_boundary_expands_alias(), math_sticky_command_suspends_telex(), math_sticky_inline_eval(), math_toggle_off_resets_armed_chord(), opts_with_math() (+3 more)

### Community 466 - "os_linux.rs"
Cohesion: 0.16
Nodes (15): BACKEND_ORDERING, DL_INIT_TIMEOUT, DL_PROBE_TIMEOUT, DL_WORK_TIMEOUT, dlsym(), MAX_SUGGEST_RESULTS, PROBE_TIMEOUT, c_void (+7 more)

### Community 467 - "dream_rsi_100.rs"
Cohesion: 0.29
Nodes (20): ctrl_space(), d100_sweep_tab_accept_tich_luy(), d_drain_json_words_va_rsi_song_chung(), d_en_accept_savings(), d_engine_moi_zero_va_no_div(), d_g8_chi_counter_khong_noi_dung(), d_keys_typed_loai_phim_khong_phai_go_chu(), d_khong_accept_thi_rate_0() (+12 more)

### Community 468 - "tis-select.swift"
Cohesion: 0.16
Nodes (15): Carbon, CFString, Never, 1. Targets JSON — cùng schema với `tools/appcomptest/targets/` (WIN-061), 2. `ax-driver` (MAC-060) — thiết kế, chưa code, 3. Việc còn lại trên máy thật (cập nhật 2026-10-09), tools/mac — harness macOS (MAC-060…063, P2-5 §4/§5/§6), allSources() (+7 more)

### Community 469 - "Hướng dẫn Emoji & ký hiệu TextVN / TextVN Emoji & symbol guide"
Cohesion: 0.17
Nodes (11): Biểu tượng (165), Công việc (242), Cảm xúc (167), Cử chỉ (178), Emoticon ASCII / ASCII emoticons, EN, Hoạt động (479), Hướng dẫn Emoji & ký hiệu TextVN / TextVN Emoji & symbol guide (+3 more)

### Community 470 - "eval_leak.rs"
Cohesion: 0.25
Nodes (17): biz2_eval_leak_quet_ca_corpus_dev(), biz_1_scan_quet_cay_dem_dung_ro_ri_va_loi_khi_mat_tap_danh_gia(), cli(), content_lines(), data_ngrams(), LEAK_N, leak_sources(), leaks() (+9 more)

### Community 471 - "DreamRsiStat"
Cohesion: 0.13
Nodes (15): base_run(), check_dream_rsi(), dream_rsi_check_hoi_quy(), dream_rsi_gate_duot_bien_ghost_sai(), dream_rsi_json_co_dinh_dang(), dream_rsi_oracle_run(), dream_rsi_report(), dream_rsi_sim_deterministic() (+7 more)

### Community 472 - "display"
Cohesion: 0.40
Nodes (5): display, hide_on_auto_fix, idle_ms, show_on_comma, show_on_sentence_end

### Community 473 - "Chi tiết từng mục"
Cohesion: 0.13
Nodes (14): #10 — SendInput đến app elevated (UIPI), #1 — `CoCreateInstance` trong DLL, #2 — `ITfKeystrokeMgr::AdviseKeyEventSink`, #3 — `GetStart` / `GetSelection` (+ finding), #4 — `StartComposition` → `SetText` → `EndComposition`, #5 — Bảng `OnTestKeyDown` vs `OnKeyDown`, #6 — Đăng ký scope=user không admin, #7 — Win+Space + `ActivateProfile` (+6 more)

### Community 474 - "tone_inject_one"
Cohesion: 0.26
Nodes (10): &T, is_combining_mark(), Rng, rng_deterministic_and_sample_distinct(), Option, strip_tone(), tone_inject_one(), tone_tables() (+2 more)

### Community 475 - "tests/pipeline.rs"
Cohesion: 0.09
Nodes (52): Còn lại, EN, Item 1b — Linux on the shared comparator (owner approved 2026-11-29), Item 2a — ghost text emitted from `Session::event` (2026-11-29), Item 2b-2 — idle timer + show/hide of the suggestion panel in the session (DONE 2026-11-29), Item 2b-3 — Mode 2 whole-sentence auto-fix in the session (DONE 2026-11-29), Item 2b-4 — one-step undo + Ctrl+Space fix-then-predict in the session (DONE 2026-11-29), Kế hoạch mục 2b — Trợ lý trong session (khảo sát 2026-11-29) (+44 more)

### Community 476 - "Option"
Cohesion: 0.33
Nodes (10): fcitx5_ctrl_shift_taken(), fcitx5_key_is_ctrl_shift(), linux_fcitx5_ctrl_shift_taken(), parse_fcitx5_version(), Option, Path, run_doctor(), run_doctor_ext() (+2 more)

### Community 478 - "ime_result"
Cohesion: 0.20
Nodes (10): ime_result, abi_version, action, cursor_left, delete_count, flags, insert, insert_len (+2 more)

### Community 479 - "overlay.rs"
Cohesion: 0.05
Nodes (67): ActionSink, Anchor, CandidateOverlay, COLOR_BG, COLOR_BORDER, COLOR_ERROR, COLOR_MUTED, COLOR_SELECTED_BG (+59 more)

### Community 480 - "5. Thẻ task"
Cohesion: 0.10
Nodes (20): 1. Vai trò, 2. Definition of Ready (DoR) — chỉ `claim` khi ĐỦ, 3. Definition of Done (DoD) — task chỉ `release --status done` khi ĐỦ, 4.1 Đúng (correctness), 4.2 Nhất quán 3 OS (parity), 4.3 Bảo mật & riêng tư, 4.4 Hiệu năng & Dream RSI, 4.5 ARM (+12 more)

### Community 481 - "ime_assist_result_v1"
Cohesion: 0.11
Nodes (27): assist_check_finds_vietnamese_issue(), builtin_dict(), check_kind(), CSpellProvider, explicit_fix_text(), fill_assist_result(), ime_assist_check(), ime_assist_check_instance() (+19 more)

### Community 482 - "discover.rs"
Cohesion: 0.19
Nodes (17): collect_system_dirs(), DirKind, LangKind, matches_lang_file(), push_firefox_profile_dirs(), push_libreoffice_ext_dirs(), qa_pnb_builtin_chain_va_uu_tien_hunspell_cach_ly_vi_en(), reorder_preferred() (+9 more)

### Community 483 - "field_detect_abi.rs"
Cohesion: 0.17
Nodes (20): cstring, ffi, cstr_opt(), ime_field_classify_linux_impl(), ime_field_classify_mac_impl(), ime_field_is_terminal_linux_impl(), ime_field_is_terminal_mac_impl(), ime_field_normalize_app_id_mac_impl() (+12 more)

### Community 485 - "tests/reset.rs"
Cohesion: 0.22
Nodes (13): reset_after_enter_ms, down(), e78_app_and_plain_resets_clear(), ENTER, KEY_A, r2_171_any_key_in_between_clears_even_modifier(), r2_171_enter_mark_survives_toolkit_reset_like_legacy(), r2_171_focus_change_clears() (+5 more)

### Community 486 - "idle_ms"
Cohesion: 0.40
Nodes (5): $comment, default, minimum, type, idle_ms

### Community 487 - "items"
Cohesion: 0.25
Nodes (8): $comment, default, items, type, items, maxItems, minItems, custom_keybindings

### Community 488 - "TextVNAppTests"
Cohesion: 0.05
Nodes (35): LoadError, corrupt, missing, MacroEntry, .id, MacroRules, Problem, emptyExpansion (+27 more)

### Community 489 - "max_sentence_chars"
Cohesion: 0.40
Nodes (5): $comment, default, minimum, type, max_sentence_chars

### Community 490 - "windows-hook/src/lib.rs"
Cohesion: 0.07
Nodes (35): a_fast_callback_resets_slow_streak(), auto_only_processes_hook_owned_nonsecure_focus(), callback_budget_matrix(), caps_toggle_step(), classify_origin(), decide_full_truth_table(), e48_classify_origin_and_keyboard_state_truth_table(), engine_never_transforms_when_policy_says_pass() (+27 more)

### Community 491 - "MissDetail"
Cohesion: 0.25
Nodes (5): MissAgg, MissDetail, MissReason, MissReport, BTreeMap

### Community 492 - "HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI)"
Cohesion: 0.15
Nodes (12): Bằng chứng, Các phương án, Evidence, HY-PLAN-2026-12-01 — Biên bản hội ý & chốt 5 đề xuất sau COMPAT-3 (VI), HY-PLAN-2026-12-01 — Minutes of the consultation & decision on 5 post-COMPAT-3 proposals (EN), Hành động tiếp theo, Kết quả biểu quyết (hạn 2026-12-01T10:30:00Z), Next actions (+4 more)

### Community 493 - "remove_added_languages"
Cohesion: 0.24
Nodes (14): added_language_removable(), call_layout_or_tip_spec(), is_input_method_value(), languages_added_marker_path(), languages_missing(), languages_without(), parse_languages_marker(), read_languages_added() (+6 more)

### Community 494 - "P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15"
Cohesion: 0.25
Nodes (7): 0. Kết quả đối chiếu với handoff, 1. Vòng 16 — SA/QA, 2. Vòng 17 — Audit (license/privacy/AV), 3. Vòng 18 — PO/UX, 4.1 Bổ sung (2026-10-21, sau khi CI báo đỏ), 4. Kết luận, P4-7 — Review độc lập AS-021/AS-022 (code của agent song song) — vòng 15

### Community 495 - "BdictDict"
Cohesion: 0.23
Nodes (12): BdictDict, parse_affix_groups(), parse_rep_pairs(), read_cstr(), Dictionary, Option, Path, Self (+4 more)

### Community 496 - "BuiltInEnDict"
Cohesion: 0.14
Nodes (10): bang_du_lieu_dung_bat_bien_sap_xep_va_khong_chong_lan(), BuiltInEnDict, COMMON_EN_MISSPELLINGS, CONFIDENCE_BUILTIN_EN, damerau_osa(), qa_pnb_end_to_end_en_spelling_va_khong_bao_dong_gia(), Dictionary, Option (+2 more)

### Community 497 - "EmojiPicker"
Cohesion: 0.10
Nodes (9): outcome_code(), EmojiMru, EmojiPicker, EmojiSource, PickerOutcome, Default, EmojiEntry, Vec (+1 more)

### Community 498 - "number_vn.rs"
Cohesion: 0.15
Nodes (11): civil_from_days(), days_since_epoch_now(), DIGITS, find_date_shorthand(), find_number_shorthand(), ngay_thang_nam_din_hinh(), read_triple(), read_vnd_words() (+3 more)

### Community 499 - "toggle_and_batch.rs"
Cohesion: 0.23
Nodes (6): kd(), ku(), sf2_standalone_ctrl_tap_gioi_han_400ms_r2_143(), sf2_toggle_ctrl_shift_space_va_capslock_adr011_va_debounce_250ms(), sf2_toggle_huy_khi_co_phim_khac_alt_super_hoac_focus_reset(), utf8_char_count

### Community 500 - "ime_result"
Cohesion: 0.20
Nodes (10): ime_result, abi_version, action, cursor_left, delete_count, flags, insert, insert_len (+2 more)

### Community 501 - "rules_mac.rs"
Cohesion: 0.26
Nodes (10): AxSnapshot, classify(), first_hint(), is_terminal_hint(), MacProbeResult, none_ax_snapshot_is_fail_safe_unknown(), normalize_mac_app_id(), r1_through_r10_matrix_matches_swift() (+2 more)

### Community 502 - "parse_ctrl_shift_marker"
Cohesion: 0.21
Nodes (17): compatibility_hook_path(), ctrl_shift_marker_path(), ctrl_shift_marker_record_round_trip(), ctrl_shift_marker_says_freed(), format_ctrl_shift_marker(), give_ctrl_shift_back_to_windows(), legacy_freed_layout_hotkey(), merge_ctrl_shift_record() (+9 more)

### Community 503 - "mode"
Cohesion: 0.50
Nodes (4): $comment, default, enum, mode

### Community 504 - "CachedFormulaStore"
Cohesion: 0.19
Nodes (11): CachedFormula, CachedFormulaStore, clear_works(), ClipboardWatcher, latest_wins(), MAX_PAYLOAD, Default, Mutex (+3 more)

### Community 505 - "AppDb"
Cohesion: 0.13
Nodes (23): CallbackDecision, empty_result(), EngineOutcome, is_hook_owned(), is_plain_letter(), KeyEvent, ime_result_v1, Option (+15 more)

### Community 506 - "TextTarget"
Cohesion: 0.03
Nodes (75): TextTarget, App, EmittedCase, Event, MacTrace, Bool, Int, UInt32 (+67 more)

### Community 507 - "src/toggle_corpus.rs"
Cohesion: 0.13
Nodes (17): CorpusEvent, CorpusKey, CorpusStep, DEFAULT_GAP_MS, events(), parse(), parse_step(), Option (+9 more)

### Community 508 - "SessionCommand"
Cohesion: 0.16
Nodes (27): assist_show(), commit(), inline_show(), ipc(), loop5e_am_lenh_thiet_yeu_khong_vua_thi_loi_khong_bo(), loop5e_bien_arena_va_so_lenh(), loop5e_duong_vua_cho_khong_bo_gi(), loop5e_tran_bo_dan_khong_thiet_yeu_theo_thu_tu() (+19 more)

### Community 509 - "ime_session_out_v1"
Cohesion: 0.14
Nodes (32): ime_session_emoji_accept_suggestion(), ime_session_set_context(), ime_session_cmd_v1, ime_session_out_v1, Default, am_secure_null_cap_nho_va_a_bo_dau_hai_cham(), cmd_text(), ctx_ok() (+24 more)

### Community 510 - "do_register"
Cohesion: 0.17
Nodes (20): call_layout_or_tip(), ctf_category_keys(), ctf_layout_matches_tsf_registry_schema(), ctf_profile_key(), ctf_tip_key(), do_register(), install_layout_with_fallback(), layout_install_accepted() (+12 more)

### Community 511 - "[0.2.93] — 2026-11-27"
Cohesion: 0.22
Nodes (9): [0.2.93] — 2026-11-27, Added, Docs, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing, Tài liệu / Docs (+1 more)

### Community 514 - "e8_emoji_picker.rs"
Cohesion: 0.23
Nodes (19): am_gio_12_30(), am_ky_tu_truoc_colon_la_chu(), am_math_span(), am_o_mat_khau_terminal_passthrough(), am_shortcode_da_dong(), am_std_scope_va_url(), apply(), bien_1_ky_tu_sau_colon_van_mo() (+11 more)

### Community 515 - "cli"
Cohesion: 0.15
Nodes (19): agent_of(), allowed_flags(), append(), append_round_trip_on_temp_board(), Args, board_lines_text(), cli(), cmd_branches() (+11 more)

### Community 516 - "collect_windows_env_summary"
Cohesion: 0.19
Nodes (11): collect_macos_env_summary(), collect_windows_env_summary(), DoctorReport, e69_markdown_report_renders_diagnostics_safely(), format_windows_version(), MacOsEnvSummary, parse_plist_string_value(), print_linux_env_summary() (+3 more)

### Community 517 - "P0 — REVIEW LOG (Phần 0: Nền tảng chung)"
Cohesion: 0.33
Nodes (5): Cross-check checklist (Review 2) — kết quả, P0 — REVIEW LOG (Phần 0: Nền tảng chung), REVIEW 1 — *Đúng & Đủ* (2026-09-27), REVIEW 2 — *Nhất quán & Sẵn sàng* (2026-09-27), Review tổng thể đợt 3 (full sweep 34 file docs + tiếp nhận scaffold) — 2026-09-27

### Community 518 - "e7_emoji_context.rs"
Cohesion: 0.26
Nodes (11): apply(), e2e_emoticon_cung_hoc_ngu_canh(), e2e_hoc_ngu_canh_va_boost(), e2e_khong_hoc_tu_1_ky_tu_hoac_so(), e2e_search_binh_thuong_khong_doi_khi_khong_co_ctx(), e2e_tu_khac_khong_boost(), engine(), Action (+3 more)

### Community 519 - "P3-4 — AT-SPI FIELD DETECT & APP PRESET (Linux) — Solution chi tiết"
Cohesion: 0.20
Nodes (9): 1. Nguồn `FieldContext` trên Linux, 2. Bảng AT-SPI → `IME_FIELD_*` (module trong `linux-common/src/field_detect.c`), 3. App preset mặc định — `data/appdb.default.json` (phần Linux), 4. Permission & fallback (RL4), 5. Module dùng chung `libtextvn-linux-common.a` (C), 6. Override & state (khớm `P0-3 §3.1` — path Linux), 7. Env matrix & detect framework (dùng cho `textvn doctor` — `PLAN §5.3`), 8. Test (+1 more)

### Community 520 - "collect_report"
Cohesion: 0.15
Nodes (15): abi_sizes(), check_instance_mutex(), check_pipe_listening(), collect_report(), config_path(), count_panic_records(), default_export_path(), e70_export_contains_panic_tail_and_build_identity() (+7 more)

### Community 521 - "e50_audit_edge.rs"
Cohesion: 0.36
Nodes (9): e50_multiple_en_words_in_sequence(), e50_no_restore_when_not_needed(), e50_restore_then_another_en_word(), e50_restore_then_immediate_typing(), e50_unikey_dd_after_restore(), e50_vietnamese_after_restore(), Vec, type_and_get() (+1 more)

### Community 522 - "imk_host.rs"
Cohesion: 0.14
Nodes (7): ImkHost, MarkedChange, MAX_MARKED_GRAPHEMES, Option, Outcome, Self, without_native_boundary()

### Community 523 - "cmd_watch"
Cohesion: 0.26
Nodes (12): cmd_watch(), e123_append_khong_bao_gio_ghi_dong_trung(), g26_line(), g26_tep_bi_viet_lai_thi_dung_ts_khong_danh_thuc_ca_lich_su(), g26_watch_chi_danh_thuc_su_kien_moi_cua_agent_khac(), json_roundtrip_with_vietnamese_quotes_and_control_chars(), needs_reply(), new_lines() (+4 more)

### Community 525 - "rca_v57_adversarial.rs"
Cohesion: 0.41
Nodes (12): adv1_peek_khong_hoc(), adv2_tab_accept_count_1(), adv3_drain_shape_json_chuan(), adv4_cycle_hoc_dung_candidate(), adv5_drain_2_lan_chi_pending_moi(), engine(), letter(), press() (+4 more)

### Community 526 - "A. WINDOWS"
Cohesion: 0.08
Nodes (23): A10. [TRUNG] COM callback `ActivateEx`/`Deactivate`/`OnSetFocus` không bọc `catch_unwind` (tip.rs:90-124,174-183) — panic thoát qua ABI = abort host (Notepad/Chrome). Nhánh `try_borrow_mut` fail tại ActivateEx: Advise đã thực hiện nhưng cookie không lưu → Deactivate không Unadvise (leak tới hết thread). **Fix:** catch_unwind như `DoEditSession`; borrow-fail trả `Err(E_FAIL)`., A11. [TRUNG] `svc.rs:135-235` — `RwLock.write().unwrap()`: poison → panic dây chuyền trong `wnd_proc`. **Fix:** `unwrap_or_else(|e| e.into_inner())`., A12. [TRUNG] Uninstaller per-user non-elevated: `schedule-delete` (PFO) luôn ACCESS_DENIED → `.old-*` sót vĩnh viễn (register.rs:793-834). **Fix:** RunOnce như uninstall.ps1 portable đã làm., A13. [THẤP] Đa user với bản máy: user B còn per-user override trỏ DLL đã xoá; CLI cũng bị xoá → không tự lành (main.rs:601-603 return sớm). Fix dài hạn: marker machine-level yêu cầu tray user B tự unregister khi thấy path chết., A14. [THẤP] `reg_value_names` buffer 512 u16 — value dài hơn 511 ký tự, A15. [THẤP] `show_activation_refused_notice_once` (main.rs:337-351) ghi marker, A16. [THẤP] `compose`/`replay` — (đã soát, chỉ ghi nhận) replay post đúng, A1. [CAO] ILOT spec cho bàn phím Windows tự gắn thiếu tiền tố `0x` (R2-100) 🔎 (+15 more)

### Community 527 - ".inject"
Cohesion: 0.51
Nodes (5): Bool, CGEventSource, Int, UInt16, TapInjector

### Community 528 - "Khắc phục sự cố TextVN (Troubleshooting)"
Cohesion: 0.20
Nodes (10): 1. Bắt đầu: xuất gói chẩn đoán (30 giây), 2. Xung đột bộ gõ (gõ lặp chữ, mất dấu, phím V/E không phản hồi), 3. Bảng mã lỗi đầy đủ, 4. Linux: phụ thuộc theo distro, 5. Windows: doanh nghiệp, LTSC, portable, quyền quản trị, 6. Báo lỗi, Giới hạn đã biết khi gõ trên Linux (0.2.92), Gói ZIP chứa gì (+2 more)

### Community 529 - "English"
Cohesion: 0.20
Nodes (10): 1. Start here: export a diagnostic bundle (30 seconds), 2. IME conflicts (doubled characters, lost diacritics, V/E toggle not responding), 3. Complete error-code table, 4. Linux: dependencies per distribution, 5. Windows: enterprise, LTSC, portable, administrator rights, 6. Reporting a bug, English, Known typing limitations on Linux (0.2.92) (+2 more)

### Community 530 - "diag_summary.rs"
Cohesion: 0.36
Nodes (8): build_issue_summary(), current_user_tokens(), e70_redact_handles_unicode_usernames(), e70_summary_keeps_only_zip_name_and_redacts_user(), e70_summary_without_findings(), redact_token(), redact_user_tokens(), Vec

### Community 531 - "OwnerRule"
Cohesion: 0.24
Nodes (6): EngineOwner, imk, tap, OwnerRule, Bool, OwnerRuleTests

### Community 532 - "assist_overlay.rs"
Cohesion: 0.11
Nodes (27): composepolicy, options_from_config, item_from_issue(), AssistItem, assist_idle2_am_go_cham_hoac_chua_du_mau_giu_1_giay(), assist_idle2_duong_go_nhanh_doi_nua_giay(), session(), type_with_gap() (+19 more)

### Community 536 - "Summary of Changes"
Cohesion: 0.18
Nodes (8): English, Kiểm chứng, SF-6 (Phần 1): Luật nhận diện ô nhập Linux/macOS & Client IPC dùng chung, `SF-6` Status, Summary of Changes, Tiếng Việt, Trạng thái `SF-6`, Verification

### Community 537 - "apply"
Cohesion: 0.47
Nodes (9): apply(), apply_from(), key(), Action, KeyEvent, Vec, sim1_pass_backspace_ctrl_space_va_ky_tu_dieu_khien(), sim1_replace_commit() (+1 more)

### Community 538 - "in_base_lexicon_lower"
Cohesion: 0.21
Nodes (15): en_common_set(), en_freq_set(), in_base_lexicon_lower(), in_undo_exact_lexicon(), in_undo_part_lexicon(), is_cvc_single_sfr(), is_doubled_consonant_inflection(), is_english_lexicon_word() (+7 more)

### Community 539 - "ui_strings_generated.rs"
Cohesion: 0.06
Nodes (34): ABOUT_DETAILS, ABOUT_TAGLINE, ASSIST_AUTO_FIX_VALUES, ASSIST_IDLE_MS_DEFAULT, ASSIST_MODE_HINTS, ASSIST_MODE_LABELS, ASSIST_MODE_VALUES, BTN_WORDS (+26 more)

### Community 540 - "e57_math_sync.rs"
Cohesion: 0.31
Nodes (12): backspace(), buf_str(), e57a_arrow_clears_math_word(), e57a_backspace_syncs_math_word(), e57a_template_still_expands_without_backspace(), e57b_inline_eval_no_delete_overflow(), e57c_telex_suspended_inside_eval_word(), left() (+4 more)

### Community 541 - "ToggleState"
Cohesion: 0.16
Nodes (9): is_ctrl_vk(), is_modifier_vk(), is_shift_vk(), is_toggle_chord(), Option, Self, ToggleOutcome, ToggleState (+1 more)

### Community 542 - "sim_run_oracle"
Cohesion: 0.14
Nodes (28): biz2_dot_bien_ghost_sai_moi_tu_bo_lo(), biz2_miss_report_tat_dinh_va_heldout_chi_co_so(), biz2_tap_dev_tai_lap_duoc(), build_bench_corpus(), build_heldout(), build_sentence(), enter_key(), learn_opts() (+20 more)

### Community 543 - "tv_ensure_linux_deps"
Cohesion: 0.21
Nodes (14): tv_check_ime_conflicts(), tv_check_package(), tv_detect_pkg_mgr(), tv_diag_log(), tv_diag_log_path(), tv_diag_sanitize(), tv_distro_family(), tv_ensure_linux_deps() (+6 more)

### Community 544 - "string"
Cohesion: 0.04
Nodes (69): lc_assist_expected_document_tail(), utf8_last_char_len(), lc_detect_active_framework(), lc_env_check(), get_time_ms(), lc_classify_field(), lc_field_detect(), lc_is_terminal_app() (+61 more)

### Community 545 - "AutostartManager"
Cohesion: 0.27
Nodes (4): AutostartManager, Bool, URL, Fixed (macOS — ưu tiên bản này)

### Community 548 - "bench/src/main.rs"
Cohesion: 0.06
Nodes (43): black_box, bench_field_switch_resolve(), bench_parse_config(), bench_resolve(), bench_session_event(), best_of(), best_of_giu_vong_nhanh_nhat(), best_of_per_quantile() (+35 more)

### Community 549 - "assist_action.rs"
Cohesion: 0.27
Nodes (16): act(), apply(), CFG, DOC, edits(), key(), Os, Vec (+8 more)

### Community 556 - "emoji5d_session_ghost_abi.rs"
Cohesion: 0.17
Nodes (22): c_char, cstr, ime_session_emoji_ghost_hint(), am_secure_va_tu_khong_khop(), bien_cap_qua_nho_va_null(), duong_hint_sau_prefix_emoji(), ghost_hint(), new_inst() (+14 more)

### Community 557 - "inline_autofix.rs"
Cohesion: 0.27
Nodes (15): apply(), autofix_timer(), CFG, count(), dot(), down(), MOD_CTRL, Fn (+7 more)

### Community 558 - "test-linux-package.sh"
Cohesion: 0.26
Nodes (16): tv_runtime_dep_packages(), fail(), fcitx_profile(), new_home(), run_xtask(), scenario_install(), scenario_portable(), test-linux-package.sh script (+8 more)

### Community 559 - "Commands"
Cohesion: 0.06
Nodes (19): document, IntoIter, ALL_STRATEGIES, ImkStrategy, ASSIST_CHECK_COST_US, ASSIST_STATE_KEY, Caps, Commands (+11 more)

### Community 567 - "corpus.rs"
Cohesion: 0.33
Nodes (7): corpus_co_du_lop_hieu_biet(), corpus_files(), corpus_vi_basic_passes(), parse_corpus(), Path, PathBuf, Vec

### Community 568 - "rsi5_persist.rs"
Cohesion: 0.31
Nodes (8): key(), learning(), penalty(), persist(), KeyEvent, Option, rsi5_tu_choi_luu_xuong_dia_nap_lai_va_ban_ra_ha_diem_tren_dia(), typ()

### Community 569 - "rsi5_rejection_penalty.rs"
Cohesion: 0.39
Nodes (14): accept_forgives_existing_penalty(), deterministic_integer_decay_releases_suppression(), explicit_reject_backspace_and_esc_suppresses_and_respects_r2_147(), find_prefix_with_ghost(), g8_privacy_blocks_recording_in_secure_terminal_passthrough_and_learning_off(), next_phrase_rejection_and_r2_173_ghost_equals_real_tab_parity(), opts_learning(), persistence_round_trip_via_snapshot_and_with_rejections() (+6 more)

### Community 570 - ".OnKeyDown"
Cohesion: 0.25
Nodes (10): CLSID_TEXTVN_TIP, EditSession, KeySink_Impl, PROFILE_GUID, BOOL, GUID, ITfContext, ITfKeyEventSink_Impl (+2 more)

### Community 571 - "EN"
Cohesion: 0.14
Nodes (13): Analysis (input to Part 2), Baseline numbers (Windows x86_64 dev machine, `--release`, held-out VI 6,598 / EN 2,556 keys), EN, Kiểm thử Phần 1, Part 1 testing, Part 1 — the "personal learning" KPI in `textvn-bench` (P0-8 §4), Part 2 — the WEAK personal tier (design W, `core/src/post/predict.rs`), Phân tích (đầu vào Phần 2) (+5 more)

### Community 572 - ".testDefaultConfig"
Cohesion: 0.13
Nodes (12): 0. Đọc trước khi làm bất cứ việc gì (trình tự), 1. Luật không được phá (vi phạm = task chưa xong), 2. Chiến lược phát hành — các mốc bắt buộc theo thứ tự, 3. Kiến trúc & ràng buộc kỹ thuật cốt lõi, AGENTS.md — luật bắt buộc cho MỌI agent làm việc trong repo TextVN, 0. Thiết kế tóm tắt (Design Intent), 1. DFMEA (Design Failure Mode and Effects Analysis), 2. DRBFM (Design Review Based on Failure Mode) (+4 more)

### Community 573 - "loop5e_abi_alloc.rs"
Cohesion: 0.20
Nodes (12): alloc, CountingAlloc, GLOBAL_ALLOC, loop5e_c_abi_khong_anh_chup_cap_phat_on_dinh(), loop5e_noi_cap_phat_imk(), note_site(), GlobalAlloc, ime_session (+4 more)

### Community 574 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 575 - "P0-3 — Config schema · Preset (appdb) · Strategy model · IPC"
Cohesion: 0.12
Nodes (15): 1.1 Bảng trường (bắt buộc đánh số version để migrate), 1.2 Ví dụ đầy đủ, 1. Config người dùng — đường dẫn per-OS (1 nơi duy nhất cho mỗi OS), 2.1 Cấu trúc, 2.2 Ký số & cập nhật, 2. Preset theo ứng dụng — `appdb` (`schemas/appdb.v1.schema.json`), 3.1 Quy tắc phân quyền (đọc từ trên xuống, match là dừng), 3.2 Bảng lỗi đã biết → strategy kỳ vọng (dùng làm test oracle) (+7 more)

### Community 576 - "T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005"
Cohesion: 0.29
Nodes (7): LNX-030 · `lc_field_detect` R1–R10 + mock tests (M) — `P3-4 §2`, LNX-031 · Cache + AT-SPI event invalidate + budget (M), LNX-032 · Preset 20 app + corpus ≥ 40 case (M) — `P3-4 §3`, LNX-033 · Appdb loader + `ime_appdb_verify` (S) — P0-2 §1, không viết lại, LNX-034 · Override chain `P3-4 §6` (path Linux) (M), LNX-035 · `doctor` env matrix + framework auto (M) — `P3-4 §7`, `P3-5 §6`, T3 — Field detect + AppDB (tuần 7–10) — dep: LNX-005

### Community 577 - "DictError"
Cohesion: 0.25
Nodes (6): DictError, Display, Error, Formatter, From, Self

### Community 580 - "BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG"
Cohesion: 0.14
Nodes (13): BIZ-3 — `cargo xtask quality-trend`: bảng xu hướng KPI theo bản cho README/CHANGELOG, Conservative decisions when the spec was open (recorded as required), EN, Kiểm thử / Testing, Làm gì, Một nguồn sự thật (G22 — không sao chép logic), Quyết định conservative khi spec không chốt (ghi rõ theo yêu cầu), Single source of truth (G22 — no copied logic) (+5 more)

### Community 581 - "EnchantVtable"
Cohesion: 0.22
Nodes (9): EnchantVtable, FnBrokerFree, FnBrokerInit, FnDictCheck, FnDictExists, FnDictSuggest, FnFreeList, FnRequestDict (+1 more)

### Community 582 - "EN"
Cohesion: 0.14
Nodes (13): 17a — done, 17a — đã làm, 17b-1 — chữ trước caret + timer + chữ mờ từ lệnh session, 17b-1 — text before caret + timers + ghost from session commands, 17b-2 — assistant list + IPC from session commands, 17b-2 — bảng Trợ lý + IPC từ lệnh session, 17c — session điều khiển TSF MẶC ĐỊNH, 17c — the session drives TSF BY DEFAULT (+5 more)

### Community 583 - "RSI-1 — Bench KSR-oracle / Bench KSR-oracle"
Cohesion: 0.50
Nodes (3): EN, RSI-1 — Bench KSR-oracle / Bench KSR-oracle, VI

### Community 584 - "DocModel"
Cohesion: 0.32
Nodes (6): DOC_MAX_BYTES, DocModel, gioi_han_byte_cat_dung_bien_ky_tu(), khong_biet_khi_doi_caret_chord_enter_xoa_qua(), nen_cong_commit_phim_forward_tru_xoa(), Option

### Community 585 - "Option"
Cohesion: 0.21
Nodes (14): stage_json_roundtrip_and_validation(), StageInfo, current_package_family_name(), current_package_full_name(), detect_store_context(), read_package_string(), read_stage(), Fn (+6 more)

### Community 586 - "English"
Cohesion: 0.14
Nodes (13): Design & Calibration, English, Hiệu chuẩn `K` & kết quả `dream-rsi` (Windows x86_64 `--release`, không hồi quy G19c), `K` Calibration & `dream-rsi` Results (Windows x86_64 `--release`, zero G19c regressions), Kiểm thử Phần 1, Part 1 Verification, Part 2b — persisting the penalty table through config (taken over by `claude-opus-7e41b2d9`, 2026-11-29), Phạm vi Phần 1 (`textvn-core`) (+5 more)

### Community 587 - "[0.2.97] — 2026-11-29"
Cohesion: 0.22
Nodes (9): [0.2.97] — 2026-11-29, Added, Changed, Fixed, Housekeeping, Nội bộ / Housekeeping, Sửa / Fixed, Thay đổi / Changed (+1 more)

### Community 588 - "P1-3 — STRATEGY ENGINE & APP PRESET trên Windows (WS4)"
Cohesion: 0.22
Nodes (8): 1. Nguồn `FieldContext` trên Windows, 2. Bảng UIA → `IME_FIELD_*` (rules_engine: `field-detect/src/rules_win.rs`), 3. App preset mặc định — `data/appdb.default.json` (phần Windows), 4. Override & state người dùng (nhắc lại P0-3 §3.1 + §4), 5. Tích hợp với adapter — API nội bộ chung, 6. Test & bằng chứng, 7. Mapping task, P1-3 — STRATEGY ENGINE & APP PRESET trên Windows (WS4)

### Community 589 - "KeyOutcome"
Cohesion: 0.07
Nodes (27): Action, commit, pass, replace, restore, KeyOutcome, .isConsumed, .isError (+19 more)

### Community 590 - ".new"
Cohesion: 0.14
Nodes (29): build_candidates_cli(), cli(), comma_sorted_join(), en_adjacent_words(), en_clean_sentence(), en_is_mechanically_clean(), en_lone_i(), en_missing_space_after() (+21 more)

### Community 591 - "RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate"
Cohesion: 0.50
Nodes (3): EN, RSI-7 — Cổng ngôn ngữ cho chữ mờ / Ghost language gate, VI

### Community 592 - "ScrollWheelModifier"
Cohesion: 0.27
Nodes (8): ScrollWheelModifier, CGFloat, NSCoder, NSEvent, NSView, Void, WheelView, NSViewRepresentable

### Community 593 - "Vec"
Cohesion: 0.24
Nodes (11): collect_linux_diagnostics(), collect_macos_diagnostics(), collect_windows_diagnostics(), detect_apple_vi_input_sources(), detect_linux_im_env_mismatch(), detect_other_vi_tips(), DiagnosticItem, e70_detect_other_vi_tips_from_user_profile_values() (+3 more)

### Community 594 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 595 - "textvn_session"
Cohesion: 0.13
Nodes (17): commit(), pre(), wl1_preedit_byte_offset_va_commit_cuoi_lo(), wl1_ranh_gioi_commit_chu_roi_moi_forward_phim(), wl1_thu_hoi_preedit_va_lenh_khong_doi_van_ban(), wl1_xoa_truoc_caret_doi_ky_tu_sang_byte_theo_van_ban_da_biet(), e124_adapter_khong_dung_session_tach_doi_engine_va_tro_ly(), e124_with_config_bat_tro_ly_mode2_nhu_wayland() (+9 more)

### Community 596 - "P2-3 — AX FIELD DETECT & APP PRESET (macOS) — Solution chi tiết"
Cohesion: 0.22
Nodes (8): 1. Nguồn `FieldContext` trên macOS, 2. Bảng AX → `IME_FIELD_*` (module `FieldDetect.swift`, mirror `P1-3 §2`), 3. App preset mặc định — `data/appdb.default.json` (phần macOS), 4. Override & state (khớm `P0-3 §3.1` — cùng bảng với `P1-3 §4`, khác path macOS), 5. API nội bộ (dùng chung IMK + tap), 6. Test, 7. Task, P2-3 — AX FIELD DETECT & APP PRESET (macOS) — Solution chi tiết

### Community 597 - "EN"
Cohesion: 0.17
Nodes (11): ARM-W5 — E2E ma trận tiến trình (gõ TSF thật đa kiến trúc), Bằng chứng & giới hạn còn lại (cho `ARM-W5b`), EN, Evidence & remaining limitation (handed off to `ARM-W5b`), Goal (P0-7 acceptance), Kết hợp với E89, Làm gì, Mục tiêu (Acceptance P0-7) (+3 more)

### Community 598 - "BilingualDict<V, E>"
Cohesion: 0.25
Nodes (6): BilingualDict, BilingualDict<V, E>, is_vietnamese_word_hint(), default_bilingual_builtin(), E, V

### Community 599 - "Session"
Cohesion: 0.38
Nodes (6): close_spell_document(), contains_word(), handle_job(), msg_send_responds_to(), Session, ObjcBool

### Community 600 - "macos-imk/Sources/CTextVNFFI/include/textvn_ffi.h"
Cohesion: 0.12
Nodes (16): ime_assist_result, abi_version, count, issues, ime_document_report, ime_emoji_picker, ime_instance, ime_os_spell (+8 more)

### Community 601 - "ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`)"
Cohesion: 0.18
Nodes (10): ARM-L4 — E2E 6 distro Linux trên container ARM64 (`release.yml`), Bằng chứng cuối (G23 dry-run), English, English — Post-review fix (G22, 2026-11-28), Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi (+2 more)

### Community 602 - "R2-26 — TextVN trong tiến trình sandbox Windows (AppContainer / LPAC)"
Cohesion: 0.22
Nodes (9): 1. Vấn đề, 2. Số đo thật (spike 2026-11-27, Windows 11 26300, tiến trình con AppContainer + LPAC), 3.1 Bản sao cấu hình (`%APPDATA%\TextVN\sandbox\`), 3.2 Pipe sandbox `\\.\pipe\textvn-ipc-v1-s<phiên>-sandbox`, 3. Thiết kế, 4. Mô hình đe doạ (mọi ứng dụng Store của người dùng nối được pipe sandbox và đọc bản sao), 5. Giới hạn còn lại, 6. Kiểm thử (+1 more)

### Community 603 - "SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5)"
Cohesion: 0.50
Nodes (3): English, SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5), Tiếng Việt

### Community 604 - "[0.2.64] — 2026-11-04"
Cohesion: 0.50
Nodes (4): [0.2.64] — 2026-11-04, Added, Changed, Fixed

### Community 606 - "os_spell.rs"
Cohesion: 0.07
Nodes (40): BREAKER_COOLDOWN_MS, breaker_trip_va_phuc_hoi(), CALL_TIMEOUT_MS, ComApartment, create_checkers(), EN_LANG_TAGS, first_error_start(), handle_job() (+32 more)

### Community 607 - "textvn_config"
Cohesion: 0.14
Nodes (18): decay_count_lon_giam_nua(), ho_so_nho_khong_prune(), merge_delta_va_prune(), prune_mot_lan_khi_ho_so_truong_thanh(), StyleWord, Vec, words(), count() (+10 more)

### Community 608 - "EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB)"
Cohesion: 0.18
Nodes (10): EMOJI-1 (core) + fix fuzz/perf từ CI, EMOJI-2 — Emoticon ASCII → gợi ý emoji (QA-PNB), EMOJI-4 (cùng nhánh) + perf gate, Fix review claude-opus-7e41b2d9 (2026-12-02T05:10Z), Kết quả local, Perf fix lan 2 (CI arm64 van +11.8% sau lan 1), Perf fix triet de (CI windows-arm64 ime_key +11.8%), Pull model (perf arm64 con +12%) (+2 more)

### Community 609 - "coordination/ — giao nhận việc & thông báo giữa các agent (G21)"
Cohesion: 0.33
Nodes (6): 1. Một nguồn sự thật: `coordination/board.jsonl`, 2. Định danh agent, 3. Quy tắc giao nhận việc (R1–R20), 4. Mảnh ghi chú phát hành `coordination/changes/<TASK>.md`, 5. Ví dụ một vòng, coordination/ — giao nhận việc & thông báo giữa các agent (G21)

### Community 610 - "sf23b_session_only.rs"
Cohesion: 0.18
Nodes (11): code(), DRIVE, e129_moi_su_kien_session_dung_mot_dong_ho(), e130_phim_qua_session_drain_ho_so_hoc_len_khay(), e131_session_la_may_trang_thai_ctrl_shift_duy_nhat_ke_ca_key_trace(), EDIT_SESSION, fn_body(), KEY_EVENT (+3 more)

### Community 611 - "Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon)"
Cohesion: 0.29
Nodes (7): Bản 0.2.3 — icon đủ 3 nền tảng + audit sâu 2 vòng (code/CI/icon), Icon — trả lời câu hỏi "Linux/macOS đã có icon như Windows chưa?", Kiểm chứng chạy trên host Windows (2026-10-01, sau toàn bộ thay đổi), Phát hành — v0.2.3 đã publish (release candidate, chưa ký số), Quy trình phát hành mới, Sửa theo audit vòng 1 — GitHub Actions (5 major + minors), Sửa theo audit vòng 1 — đăng ký TSF (3 major + 7 minor)

### Community 612 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 613 - "mac_trace.rs"
Cohesion: 0.25
Nodes (10): engine_options(), IMK_CAPS, non_preedit(), resolve_hint(), Vec, run_emitted(), u32_of(), Line (+2 more)

### Community 614 - "COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`"
Cohesion: 0.20
Nodes (9): COMPAT-1 — Ma trận Windows `windows-2022` + `windows-2025` + `windows-11-arm`, English, English — Post-review fixes (2026-11-28), Kiểm chứng, Summary of Changes, Tiếng Việt, Tóm tắt thay đổi, Verification (+1 more)

### Community 615 - "keymap"
Cohesion: 0.11
Nodes (9): type_stream(), down(), Lcg, LETTERS, opts_variant(), r2_173_chu_mo_bang_tab_that_o_moi_phim_fuzz(), KeyEvent, SEEDS (+1 more)

### Community 616 - "ffi/include/textvn_ffi.h"
Cohesion: 0.12
Nodes (16): ime_assist_result, abi_version, count, issues, ime_document_report, ime_emoji_picker, ime_instance, ime_os_spell (+8 more)

### Community 617 - ".push"
Cohesion: 0.13
Nodes (14): Data, [0.2.84] — 2026-11-22, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing, E121 — Bộ lọc `paths:` của CI không theo đồ thị phụ thuộc / CI `paths:` filters did not follow the dependency graph, EN (+6 more)

### Community 618 - "[0.2.94] — 2026-11-27"
Cohesion: 0.29
Nodes (7): [0.2.94] — 2026-11-27, Changed, Kiểm thử / Testing, Process, Quy trình / Process, Testing, Thay đổi / Changed

### Community 619 - "Measure"
Cohesion: 0.16
Nodes (15): ArcDict, ArcDict, EngineDict, kind_str(), load_dic_paths(), Measure, measure_report(), render_json_measures() (+7 more)

### Community 620 - "preflight.rs"
Cohesion: 0.19
Nodes (11): ExitStatus, baseline_path_for(), local_time_scale(), PERF_ATTEMPTS, Option, Path, run(), run_perf_check() (+3 more)

### Community 621 - "style_learning_v59.rs"
Cohesion: 0.35
Nodes (13): learning_opts(), letter(), recency_khong_boost_danh_sach_count_desc_sau_load(), recency_khong_xoa_lich_su_count_cao(), recency_touch_thang_hon_count_lau_quan(), KeyEvent, rsi_next_phrase_office_en_dung_cong_thuc(), space() (+5 more)

### Community 622 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 623 - "TextVN — Chỉ mục tài liệu & Giao thức Review"
Cohesion: 0.33
Nodes (6): 0. Tài liệu cho người dùng & phát hành, 1. Trạng thái các phần, 2. Thứ tự đọc cho agent mới (bắt buộc), 3. Giao thức Review (bắt buộc cho mọi phần), 4. Quy ước đặt tên (không đổi sau khi đã viết docs), TextVN — Chỉ mục tài liệu & Giao thức Review

### Community 624 - "emoji_browser_window.c"
Cohesion: 0.10
Nodes (27): gboolean, gpointer, GtkApplication, GtkButton, GtkWidget, GtkWindow, eb_copy(), eb_on_close() (+19 more)

### Community 625 - "ime_assist_plan"
Cohesion: 0.25
Nodes (8): ime_assist_plan, abi_version, delete_chars, delete_from, delete_glyphs, fixed_count, original_tail, replacement

### Community 626 - "ViState"
Cohesion: 0.05
Nodes (30): TimeInterval, Bool, ViState, ViStateStore, AssistIpcTests, EnableGatingTests, B10. [THẤP] `IMKTextTarget.swift:40-42` — `NSUnderlineStyle([]).rawValue` = 0, B11. [THẤP] Dead code/state chết: `heldMods` (chỉ ghi), `noteFlagsChanged()` (+22 more)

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

### Community 632 - "Option"
Cohesion: 0.14
Nodes (23): broadcast_international(), ctrl_shift_taken_by_windows(), delete_reg_value(), ensure_modern_language_list(), enum_subkeys(), grant_appcontainer_read(), hkey_users_relative_paths_reach_the_loaded_hive(), reg_read_multi_sz() (+15 more)

### Community 633 - "doc_model.rs"
Cohesion: 0.40
Nodes (9): apply(), CFG, down(), linux(), Session, Vec, sf22_khong_biet_thi_khong_sua(), sf22_mo_hinh_cung_cap_d12_cho_mode2_va_hoan_tac() (+1 more)

### Community 634 - "ARM-W6 — `.msixbundle` x64 + arm64 (claude-opus-7e41b2d9) — phần 1 + 2"
Cohesion: 0.29
Nodes (6): ARM-W6 — `.msixbundle` x64 + arm64 (claude-opus-7e41b2d9) — phần 1 + 2, Bằng chứng / Evidence, EN, Kiểm thử / Testing, Tài liệu / Docs, VI

### Community 635 - "diacritic_style.rs"
Cohesion: 0.24
Nodes (9): DiacriticStyle, entry(), has_diacritic(), pick_tone_target(), Option, target(), vowel_span(), is_vowel (+1 more)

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

### Community 641 - "mk"
Cohesion: 0.36
Nodes (12): CAU_LOI, loop1_bat_duong_cham_timer_chi_xep_viec_poll_moi_hien(), loop1_dau_vao_moi_huy_ket_qua_cu(), loop1_mac_dinh_timer_chay_ngay_nhu_cu(), loop1_ngan_sach_nho_hon_chi_phi_thi_hoan_khong_bo(), loop1_tat_duong_cham_xoa_viec_dang_cho(), mk(), Session (+4 more)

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

### Community 647 - "SuggestBudget"
Cohesion: 0.20
Nodes (8): contains_khong_reset_cua_so_con_han(), EnchantSpellChecker, AtomicUsize, Instant, Job, suggest_bi_cap_so_lan_goi(), suggest_het_ngan_sach_thoi_gian(), SuggestBudget

### Community 648 - "ime_imk_op"
Cohesion: 0.40
Nodes (5): ime_imk_op, arg, kind, text_len, text_off

### Community 649 - "InlineEmoji"
Cohesion: 0.27
Nodes (4): InlineEmoji, InlineKey, InlineRefresh, Option

### Community 650 - "apply"
Cohesion: 0.25
Nodes (7): apply, apply(), apply_with_undo(), expansion(), q(), Option, Vec

### Community 651 - "ime_suggest"
Cohesion: 0.40
Nodes (5): ime_suggest, abi_version, count, items, lens

### Community 652 - "PickerLayout"
Cohesion: 0.43
Nodes (5): PickerLayout, .BROWSER, .GRID, .LIST, Self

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
Nodes (11): branch_verdict(), BranchKeep, BranchVerdict, guard_conflicts(), norm_path(), path_matches(), print_status(), Reservation (+3 more)

### Community 663 - "loop3_ghost_cache.rs"
Cohesion: 0.36
Nodes (10): check_parity_sequence(), full_profile_words(), key_down_char(), key_up_char(), loop3_continuous_shift_fires_en_and_vi_personal_and_vn_accented(), loop3_differential_parity_corpus_and_follow_ghost_chains(), loop3_invalidation_paths_never_serve_stale_ghost(), loop3_keyup_and_modifiers_do_not_invalidate_cache() (+2 more)

### Community 664 - "press"
Cohesion: 0.23
Nodes (13): abnormal_fuzz_tong_hop_bat_bien(), abnormal_peek_khong_doi_ket_qua_phim_that(), char_key(), ctrl_space(), press(), r2_141_co_het_han_sau_mot_phim(), r2_144_ctrl_space_khi_du_doan_tat_van_hoan_tat_theo_yeu_cau(), r2_147_mot_ung_vien_xoa_ngay_cung_la_tu_choi() (+5 more)

### Community 665 - "Vec"
Cohesion: 0.14
Nodes (6): Action, ContextPrefixPlan, CyclePlan, PredictCycle, EmojiEntry, Vec

### Community 666 - "QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60"
Cohesion: 0.50
Nodes (3): EN, QA-PNB-2 — Test dương / âm / biên cho mã E31–E60 / Positive / negative / boundary tests for codes E31–E60, VI

### Community 667 - "test-macos-universal-gate.sh"
Cohesion: 0.60
Nodes (4): ng(), ok(), test-macos-universal-gate.sh script, TEXTVN_UNI_LIPO

### Community 668 - "Dict"
Cohesion: 0.13
Nodes (19): Broker, Dict, EnchantBroker, EnchantDict, raw_broker_free(), raw_broker_init(), raw_dict_check(), raw_dict_exists() (+11 more)

### Community 669 - "assist_kill_switch.rs"
Cohesion: 0.24
Nodes (12): imkstrategy, autofix_armed(), imk_session(), Session, Vec, SENTENCE, sf16c_khoa_sao_van_la_che_do_viet_anh(), sf16c_kill_switch_tat_khong_hen_tu_sua_va_bat_lai_nhu_cu() (+4 more)

### Community 670 - "Option"
Cohesion: 0.27
Nodes (16): append_at(), decode(), lock_board_merged(), LockedBoard, open_locked(), read_all(), read_hex4(), read_str() (+8 more)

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

### Community 675 - "EngineOptions"
Cohesion: 0.12
Nodes (26): Context, EngineOptions, Default, DiacriticStyle, MacroTrigger, Method, OutputCharset, opts_math() (+18 more)

### Community 676 - "emoji_accept.rs"
Cohesion: 0.32
Nodes (12): am_khong_co_goi_y_thi_khong_sinh_lenh_sua(), CFG, commit_text(), delete_before(), duong_accept_emoticon_chi_xoa_phan_da_commit_ca_linux_va_imk(), duong_accept_picker_theo_os_linux_commit_het_imk_con_preedit(), key(), last_preedit() (+4 more)

### Community 677 - "ime_session_out"
Cohesion: 0.40
Nodes (5): ime_session_out, abi_version, arena, cmds, count

### Community 678 - "[0.2.104] — 2026-12-02"
Cohesion: 0.40
Nodes (5): [0.2.104] — 2026-12-02, Added, Changed & Fixed, Thay đổi & Sửa / Changed & Fixed, Thêm / Added

### Community 679 - "ime_imk_input"
Cohesion: 0.17
Nodes (12): ime_imk_input, abi_version, action, delete_count, insert, insert_len, marked, marked_len (+4 more)

### Community 680 - "push_key"
Cohesion: 0.35
Nodes (12): char_idx(), circum_pair(), late_stroke(), push_key(), Option, push_key(), stroke(), is_plain_d() (+4 more)

### Community 682 - "super"
Cohesion: 0.21
Nodes (11): che_email(), che_url(), expand_non_space(), expand_word(), is_word_char(), masked_ranges(), masked_ranges_chars(), Vec (+3 more)

### Community 683 - "lines"
Cohesion: 0.18
Nodes (16): board_bak_am_khong_thieu_dong_thi_giu_nguyen_tung_byte(), board_bak_bien_tep_rong_dau_tep_trung_dong_va_crlf(), board_bak_duong_khoi_phuc_dong_bi_reset_go_dung_thu_tu(), board_bak_io_pnb_append_tu_khoi_phuc_va_ban_sao_la_tap_cha(), cargo_subcommand_args(), check_dor(), duplicate_lines(), lines() (+8 more)

### Community 684 - "save"
Cohesion: 0.20
Nodes (11): gen_app_icons_cli(), gen_store_art_cli(), gen_tray_icons_cli(), ico_eight_frames_header(), out_dir(), repo_root(), Path, PathBuf (+3 more)

### Community 685 - "SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate"
Cohesion: 0.33
Nodes (5): Done, EN, SF-8 — Gate "nghiệp vụ chỉ trong session" / "Business logic only in the session" gate, VI, Đã làm

### Community 686 - "P0-10 — Plan + solution thực thi cho 5 đề xuất đã CHỐT (HY-PLAN-2026-12-01 → A)"
Cohesion: 0.15
Nodes (12): 1. HY-P0-9 — Đưa P0-9 thành các task chính thức trên board, 2. HY-GNOME-WL — Ca e2e GNOME Wayland thật (COMPAT-3 phần còn thiếu), 3. HY-AUTOBASE — Tự động commit baseline perf từ CI artifact, 4. HY-KDE-WL — KDE Plasma Wayland thật (nếu khả thi), 5. HY-B23 — Xác nhận đóng B23, Cập nhật 2026-12-01: HY-AUTOBASE DONE (main 1f308534), Cập nhật 2026-12-01 (HY-KDE-WL): giới hạn môi trường thật, đã lên main (40c8571b), Cập nhật 2026-12-01 (sau vòng 1): HY-GNOME-WL đã lên main ở trạng thái "giới hạn môi trường" (+4 more)

### Community 687 - "Trạng thái ký số macOS — Developer ID, notarization, stapling"
Cohesion: 0.40
Nodes (5): 1. Tóm tắt, 2. Ảnh hưởng tới người dùng, 3. Tooling đã nối (chỉ chạy khi có secret), 4. Việc còn lại để bật (chủ repo), Trạng thái ký số macOS — Developer ID, notarization, stapling

### Community 689 - "mac_corpus_cases.rs"
Cohesion: 0.49
Nodes (9): all_cases(), bs(), case(), CorpusCase, du_nhom_case_theo_p2_5(), imk(), Vec, tap() (+1 more)

### Community 690 - "ffi_key.rs"
Cohesion: 0.17
Nodes (11): STRATEGY_MAX_ID, apply_doc(), assert_result_sane(), ByteCursor, MAX_KEYS, ime_result_v1, VK_BACK, VK_RETURN (+3 more)

### Community 691 - "field-detect/tests/parity_c_swift.rs"
Cohesion: 0.29
Nodes (3): C_SRC, SWIFT_CTRL, SWIFT_FD

### Community 692 - "BÁO CÁO KIỂM TOÁN CHUYÊN SÂU & LỘ TRÌNH ĐẠT CHUẨN PRODUCTION VÀ KÝ SỐ TOÀN DIỆN (v0.2.19)"
Cohesion: 0.15
Nodes (13): 1.1. Hiện trạng Git & Trạng thái nhánh, 1.2. Nhận định từ Chuyên gia Kiểm toán, 1. TỔNG QUAN TÌNH TRẠNG REPOSITORY & CÁC COMMIT MỚI NHẤT, 5.1. Ký số Windows (Authenticode qua SignPath Foundation / Azure Trusted Signing), 5.2. Ký số & Notarization macOS (Apple Developer ID Application & Installer), 5.3. Ký số & Phân phối Linux (GPG, PPA, COPR, AUR, Flatpak), 5.4. MA TRẬN ĐỐI CHIẾU TOÀN DIỆN 3 NỀN TẢNG (WINDOWS · MACOS · LINUX), 5. LỘ TRÌNH KÝ SỐ CHÍNH THỨC & SẴN SÀNG CHO MỌI NGƯỜI DÙNG (+5 more)

### Community 693 - "E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI"
Cohesion: 0.50
Nodes (3): E111 — baseline perf aarch64 re-record từ CI (claude-opus-7e41b2d9) · aarch64 perf baseline re-recorded from CI, EN, VI

### Community 694 - "[0.2.14] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.14] — 2026-10-03, Changed — UI thống nhất 3 nền tảng (yêu cầu chủ repo: "buộc phải giống nhau"), Fixed (Windows), Tests

### Community 698 - "[0.2.98] — 2026-11-30"
Cohesion: 0.29
Nodes (7): [0.2.98] — 2026-11-30, Added, Changed, Fixed, Sửa / Fixed, Thay đổi / Changed, Thêm / Added

### Community 699 - "Spike WIN-004 — UIA latency & IsPassword (`spikes/uia-probe`)"
Cohesion: 0.22
Nodes (9): §1.1 Chạy lại từ repo — validate reproduce (09:53 cùng ngày, n=20), 1. Bảng ms/query — 10 phần tử (n=20/query), 2. Property cold/warm, 3. ControlType id — ground truth runtime (39 static, dump bằng `controltype_ids.ps1`), 4. Findings `S4-{n}` (không xóa — bổ sung `docs/specs/win-test-common-errors.md` khi là lỗi script), 5. Kết luận cache strategy (acceptance `P1-3 §2`), 6. Limitation & follow-up, 7. Reproduce (+1 more)

### Community 700 - "[0.2.91] — 2026-11-26"
Cohesion: 0.40
Nodes (5): [0.2.91] — 2026-11-26, Changed, Cải thiện giao diện / Changed, Kiểm thử / Testing, Testing

### Community 701 - "WndProc"
Cohesion: 0.18
Nodes (10): HINSTANCE, HWND, LPARAM, LRESULT, PWSTR, WPARAM, WndProc(), wWinMain() (+2 more)

### Community 702 - "toggle_debounce_pnb.rs"
Cohesion: 0.17
Nodes (6): arc, atomicu64, claim_debounced(), AtomicU64, e11_nhieu_luong_cung_luc_chi_mot_thang(), W

### Community 703 - "3.1. Lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift trên cả 3 hệ điều hành"
Cohesion: 0.22
Nodes (9): 3.1. Lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift trên cả 3 hệ điều hành, 3.2. Lỗi gõ chữ bị gạch chân (Underline / Preedit Artifacts) trên Windows, macOS và Linux, 3.3. Vấn đề phải chạy bằng quyền Administrator mới đăng ký được TSF trên Windows 11, 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU, A. Trên Windows: Hiện tượng "Toggle Đôi" (Double-Toggle Race Condition), A. Trên Windows: Thiếu sót đăng ký Display Attribute Provider với Category Manager, B. Trên macOS: Cấu hình `non_preedit` bị bỏ quên trong IMK, C. Trên Linux: Chỉ sử dụng Client Preedit tiêu chuẩn (+1 more)

### Community 704 - "[0.2.85] — 2026-11-22"
Cohesion: 0.40
Nodes (5): [0.2.85] — 2026-11-22, Fixed, Kiểm thử / Testing, Sửa lỗi / Fixed, Testing

### Community 705 - "[0.2.96] — 2026-11-28"
Cohesion: 0.40
Nodes (5): [0.2.96] — 2026-11-28, Added, Changed, Thay đổi / Changed, Thêm / Added

### Community 706 - "tip-load-probe.c"
Cohesion: 0.20
Nodes (11): [0.2.89] — 2026-11-25, Added, Changed & Fixed, Kiểm thử / Testing, Testing, Tính năng mới & Sửa lỗi / Added, Changed & Fixed, Bản 0.2.89 — E69 Tự động cài phụ thuộc Linux (`ibus`/`fcitx5`/`gtk`), phát hiện xung đột bộ gõ cũ & xuất gói log chẩn đoán 1 chạm 3 OS (2026-11-25), objbase, arch() (+3 more)

### Community 707 - "SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi)"
Cohesion: 0.50
Nodes (3): English, SF-23c — Gỡ ABI bóng `ime_shadow_*` và `session::shadow` (không còn adapter nào gọi), Tiếng Việt

### Community 708 - "SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Testing, SEL-1 — Kiểm tra chính tả/ngữ pháp toàn văn bản & C ABI dùng chung (`antigravity-gemini-37c7c6bc`), VI

### Community 709 - "ime_compose_plan"
Cohesion: 0.20
Nodes (10): ime_compose_plan, abi_version, cursor_left, delete_before, eaten, end, has_text, reset_engine (+2 more)

### Community 710 - "engine_boundary_fca.rs"
Cohesion: 0.35
Nodes (10): boundary_expands_dynamic_template_mat2x2(), boundary_expands_vn_alias_can(), engine_sticky(), eval_div_zero_stays_literal(), inline_eval_compact_syntax(), inline_eval_spaced_syntax(), reset_all_clears_word_buf(), Option (+2 more)

### Community 712 - "EN"
Cohesion: 0.17
Nodes (11): Còn lại, EN, Fcitx5 e2e gõ thật (`xfce-x11-fcitx5`) + E115, Fcitx5 real-typing e2e (`xfce-x11-fcitx5`) + E115, Item 2 — Ctrl+Space while the last word is composing (R2-131 + R2-165 + R2-135), Mục 2 — Ctrl+Space khi từ cuối còn đang soạn (R2-131 + R2-165 + R2-135), Remaining, Session qua C ABI nhận cài đặt Trợ lý (+3 more)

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

### Community 722 - "ime_session_event"
Cohesion: 0.20
Nodes (10): ime_session_event, abi_version, arg, ch, kind, mods, now_ms, text (+2 more)

### Community 723 - "Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên"
Cohesion: 0.40
Nodes (5): 1. Thứ tự xử lý mỗi phím (engine `core/src/lib.rs`), 2. Thứ tự con tại ranh giới từ (`restore_en::should_restore`), 3. Bảng xung đột có thể xảy ra và cách giải, 4. Nguyên tắc điều chỉnh thiết kế (ghi để không lặp tranh luận), Xác định ngôn ngữ khi gõ — ma trận xung đột và thứ tự ưu tiên

### Community 724 - "PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms)"
Cohesion: 0.50
Nodes (3): EN, PERF-3 — Ngân sách độ trễ đầu-cuối phần TextVN (p99 ≤ 1 ms), Review round 2 (CHAN-1 + CHAN-2)

### Community 725 - "macos-signing-keychain.sh"
Cohesion: 0.53
Nodes (8): available(), cleanup(), emit(), identity_matching(), import_p12(), self_test(), setup(), macos-signing-keychain.sh script

### Community 726 - "G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast"
Cohesion: 0.50
Nodes (3): EN, G26 — Pub/sub board: mọi agent nghe mọi thay đổi và phản hồi nhanh / Board pub/sub: every agent hears every change and replies fast, VI

### Community 727 - "w"
Cohesion: 0.30
Nodes (12): copy_text_to_clipboard(), DiagExportSuccess, open_url(), present_diag_export_outcome(), present_diag_export_success(), reveal_file_in_explorer(), run_diag_export_cli(), show_help() (+4 more)

### Community 728 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 729 - "Added"
Cohesion: 0.33
Nodes (6): [0.1.0] — 2026-09-27, Added, Architecture, Core, Developer Tools, Windows Platform

### Community 730 - ".run"
Cohesion: 0.32
Nodes (4): ApplySelectionFixSession_Impl, ITfEditSession_Impl, SelectionCheckSession_Impl, TranscodeSession_Impl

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
Nodes (10): guard_decision(), GuardAction, is_valid_pfn(), parse_install_args(), parse_relay_args(), parse_version_quad(), prunable_version_dir(), Option (+2 more)

### Community 735 - "3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU"
Cohesion: 0.22
Nodes (9): 3.1. Lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift trên cả 3 hệ điều hành, 3.2. Lỗi gõ chữ bị gạch chân (Underline / Preedit Artifacts) trên Windows, macOS và Linux, 3.3. Vấn đề phải chạy bằng quyền Administrator mới đăng ký được TSF trên Windows 11, 3. ĐIỀU TRA GỐC RỄ (ROOT-CAUSE ANALYSIS) CÁC LỖI TRỌNG YẾU ĐƯỢC NÊU, A. Trên Windows: Hiện tượng "Toggle Đôi" (Double-Toggle Race Condition), A. Trên Windows: Thiếu sót đăng ký Display Attribute Provider với Category Manager, B. Trên macOS: Cấu hình `non_preedit` bị bỏ quên trong IMK, C. Trên Linux: Chỉ sử dụng Client Preedit tiêu chuẩn (+1 more)

### Community 736 - "ime_key"
Cohesion: 0.22
Nodes (9): ime_key, abi_version, ch, is_injected, is_repeat, key_down, mods, _reserved (+1 more)

### Community 737 - "T5 — Tray / Settings / Packaging (tuần 11–14)"
Cohesion: 0.25
Nodes (8): LNX-050 · Tray SNI + menu 9 mục + single instance (M) — `P3-5 §1`, LNX-051 · IPC server + watcher + health (L) — `P3-5 §2/§4`, LNX-052 · Settings GTK4 6 tab + parity checklist (L) — `P3-5 §3`, LNX-053 · systemd user unit + config init + hot-reload (M), LNX-054 · `.deb` cài/gỡ sạch (L) — `P3-5 §5`, LNX-055 · `doctor` full (M) — `P3-5 §6`, LNX-056 · Update-notify + `.rpm` + AUR (M) — `P3-5 §7/§8`, T5 — Tray / Settings / Packaging (tuần 11–14)

### Community 738 - "T6 — Test & hardening (tuần 15–18)"
Cohesion: 0.25
Nodes (8): LNX-060 · AT-SPI driver `tools/linux/atspi-driver` (L) — `P3-6 §4`, LNX-061 · Targets JSON 12 app (cùng format 3 OS) (M), LNX-062 · Perf bench + `perf/baseline-linux.json` (M) — `P3-6 §5`, LNX-063 · Soak 24h script × 2 (X11 + Wayland VM) (M), LNX-064 · CI jobs linux + dist matrix (M) — `P3-6 §8`, LNX-065 · Fuzz + ASan/valgrind job (S), LNX-066 · Security + license checklist Phần 3 (M) — Handbook §8 + audit x11 (P3-3 §7), T6 — Test & hardening (tuần 15–18)

### Community 739 - "hud_pause_ms"
Cohesion: 0.33
Nodes (6): $comment, default, maximum, minimum, type, hud_pause_ms

### Community 741 - "ime_key"
Cohesion: 0.22
Nodes (9): ime_key, abi_version, ch, is_injected, is_repeat, key_down, mods, _reserved (+1 more)

### Community 742 - "E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches"
Cohesion: 0.50
Nodes (3): E139 — perf-baseline-sync không còn để nhánh mồ côi / perf-baseline-sync no longer leaves orphan branches, EN, VI

### Community 743 - "FieldDetectCore"
Cohesion: 0.29
Nodes (5): FieldDetectCore, Bool, CChar, UInt32, UnsafePointer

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

### Community 748 - "emoji_guide_doc.rs"
Cohesion: 0.36
Nodes (8): category_labels(), emoji_guide_doc_khop_danh_muc(), emoji_guide_doc_pnb(), render(), repo_root(), PathBuf, Vec, write_as

### Community 749 - "GhostCacheCell"
Cohesion: 0.33
Nodes (6): Clone, GhostCache, GhostCacheCell, GhostCacheStats, OutPool, RefCell

### Community 750 - "valid_style_entry"
Cohesion: 0.47
Nodes (5): chars_into(), plausible_ascii_word(), Iterator, valid_style_entry(), valid_style_text()

### Community 751 - "ime_assist_issue"
Cohesion: 0.22
Nodes (9): ime_assist_issue, auto_fixable, confidence, end, kind, message, start, suggest (+1 more)

### Community 752 - "EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20)"
Cohesion: 0.40
Nodes (4): EMOJI-2b — nối EMOJI-2/4 ra `textvn_session` + C ABI `ime_session_*` (đóng CHAN-3 của review PR #20), EN, Review round 3 claude-opus-7e41b2d9 (CHAN-1/2/3) — accept đi qua pipeline như sự kiện session, Review round 4 (CHAN-4 + NIT)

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

### Community 757 - "simple_telex.rs"
Cohesion: 0.38
Nodes (4): fold(), n(), DiacriticStyle, Vec

### Community 758 - "ime_assist_plan"
Cohesion: 0.25
Nodes (8): ime_assist_plan, abi_version, delete_chars, delete_from, delete_glyphs, fixed_count, original_tail, replacement

### Community 759 - "textvn_core"
Cohesion: 0.13
Nodes (15): ambiguous_pairs_keep_vietnamese(), en_words_auto_restore_on_space(), top_3000_english_words_type_correctly(), type_word(), CASES, r2_168_170_matches_unikey_oracle_or_documented_policy(), run(), type_stream() (+7 more)

### Community 762 - "Verified Ops — sổ thao tác / tool đã kiểm chứng"
Cohesion: 0.29
Nodes (6): A. Repo · Git · Graphify, B. Build · Test · Script, C. Windows platform (chi tiết → spike specs), D. Môi trường máy dev (snapshot 2026-09-27) — khỏi kiểm tra lại, E. Fixture / app test sẵn có (không dựng lại), Verified Ops — sổ thao tác / tool đã kiểm chứng

### Community 763 - "T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007"
Cohesion: 0.33
Nodes (6): LNX-040 · Process skeleton + focus watch + grab per-app (M) — `P3-3 §2/§4`, LNX-041 · Callback + self-disable (M) — `P3-3 §3`, LNX-042 · Injection theo spike LNX-007 + marker (L) — `P3-3 §5/§6`, LNX-043 · Watchdog + ipc + health (M) — `P3-5 §4`, LNX-044 · Wayland guard + `docs/security/x11-grant.md` (S), T4 — X11 fallback opt-in (tuần 8–11, song song) — dep: LNX-007

### Community 764 - "e55_math_keys_typed_pnb.rs"
Cohesion: 0.61
Nodes (7): e55_am_khong_dem_key_up_phim_bom_chord_dieu_huong_khi_math_bat(), e55_bien_leader_bi_nuot_van_la_mot_phim_that(), e55_duong_va_am_math_tat_hay_bat_deu_dem_mot_lan(), engine(), keys_typed(), press(), KeyEvent

### Community 768 - "P3-6 — TEST PLAN (Linux) — Solution chi tiết"
Cohesion: 0.20
Nodes (9): 1. Ma trận test, 2. Corpus Linux — `corpus/linux/` (mục tiêu ≥ 300 case, định dạng `P0-4`), 3. App matrix Linux (20 app — đủ 3 framework), 4.1 Smoke (PR), 4. AT-SPI driver — `tools/linux/atspi-driver`, 6. Release gate (RC Linux), 7. Manual checklist (trước RC — ghi `docs/release/rc-checklist-linux.md`), 8. CI jobs (+1 more)

### Community 769 - "ime_session_cmd"
Cohesion: 0.33
Nodes (6): ime_session_cmd, arg0, arg1, kind, text_len, text_off

### Community 770 - "package_family_full_names"
Cohesion: 0.24
Nodes (10): MESSAGEBOX_RESULT, MESSAGEBOX_STYLE, message_box(), open_apps_settings(), package_family_full_names(), report_error(), PWSTR, Vec (+2 more)

### Community 772 - "e62_math_all_editors.rs"
Cohesion: 0.67
Nodes (5): e62_en_mode_winword_autobyapp_esc_and_altgr(), e62_immediate_chords_aliases_and_eval_without_sticky(), e62_math_spans_and_text_exit_preserve_vietnamese(), opts_math(), type_stream()

### Community 773 - "EmptyDict"
Cohesion: 0.40
Nodes (3): EmptyDict, Dictionary, Vec

### Community 774 - "E137 — apt-get trong CI có thử lại / CI apt-get retries"
Cohesion: 0.50
Nodes (3): E137 — apt-get trong CI có thử lại / CI apt-get retries, EN, VI

### Community 776 - "LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event"
Cohesion: 0.50
Nodes (3): EN, LOOP-5e — C ABI không còn ảnh chụp `Session` mỗi sự kiện / The C ABI no longer snapshots the `Session` on every event, VI

### Community 777 - "T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006"
Cohesion: 0.29
Nodes (7): LNX-020 · Addon skeleton + lifecycle (M) — `P3-2 §3`, LNX-021 · keyEvent → PASS (M) — `P3-2 §4`, LNX-022 · Preedit + commit + word boundary (L) — `P3-2 §5`, LNX-023 · SelectionReplace + BackspaceType/surrounding (M) — `P3-2 §5`, LNX-024 · focus/commit-before-hide (M) — `P3-2 §3`, LNX-025 · Framework switch + chống đôi (M) — `P3-2 §7`, T2 — Fcitx5 addon (tuần 5–8, song song) — dep: LNX-006

### Community 781 - "ime_imk_op"
Cohesion: 0.40
Nodes (5): ime_imk_op, arg, kind, text_len, text_off

### Community 782 - "P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist)"
Cohesion: 0.33
Nodes (5): Chi tiết P4-1 (đã xong), P4-TASKS — Bảng task Phần 4 "Trợ lý ngữ pháp" (Assist), Recipe P4-2a — refactor buffer trong `core` (đọc trước khi code), Task mở (chi tiết acceptance & phân công Agent), Trạng thái tổng quan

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

### Community 787 - "4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging)"
Cohesion: 0.40
Nodes (5): 4.3. Module Linux (Common IPC, IBus, Fcitx5, GTK4 Settings & Packaging), Phát hiện L-01: Bộ phân tích JSON IPC thủ công bằng `strstr`, Phát hiện L-02: Đường dẫn Socket không an toàn trong `/tmp`, Phát hiện L-03: Thiếu định dạng đóng gói chuẩn của các bản phân phối Linux, Phát hiện L-04: Xung đột Wayland vs X11 và Cơ chế Surrounding Text trên Chat Apps

### Community 788 - "[0.2.0] — 2026-09-30"
Cohesion: 0.22
Nodes (9): [0.2.0] — 2026-09-30, Added, Added (macOS — Farch-4), Added (trước đó), Changed, Fixed, Fixed, Fixed (review vòng 3 — trước tag v0.2.0) (+1 more)

### Community 789 - "Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit"
Cohesion: 0.33
Nodes (6): Bản 0.2.2 — vá F3-13 (mở nhầm Cài đặt lúc login) + F3-8, nit, Bổ sung sau commit `ec1ac2b` — triệt để hóa gợi ý lỗi đăng ký TSF (ảnh lỗi của người dùng), Kiểm chứng chạy trên host Windows (trước commit), Perf — job `perf regression` đỏ trên CI là **nhiễu runner**, không phải hồi quy, Phát hành — v0.2.2 đã publish (release candidate, chưa ký số), Trạng thái

### Community 790 - "[0.2.33] — 2026-10-18"
Cohesion: 0.50
Nodes (4): [0.2.33] — 2026-10-18, Added, Changed, Fixed

### Community 791 - "BR-KEEP — Khai báo giữ nhánh trên board / Declaring kept branches on the board"
Cohesion: 0.50
Nodes (3): BR-KEEP — Khai báo giữ nhánh trên board / Declaring kept branches on the board, EN, VI

### Community 792 - "E137-TO — apt trong CI có timeout kết nối / CI apt connection timeouts"
Cohesion: 0.50
Nodes (3): E137-TO — apt trong CI có timeout kết nối / CI apt connection timeouts, EN, VI

### Community 793 - "[0.2.13] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.13] — 2026-10-03, Added, Documented, Fixed

### Community 794 - "3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM""
Cohesion: 0.29
Nodes (7): 1. Giải mã toàn diện lịch sử 10 vòng thử nghiệm thất bại trên Microsoft Store, 2. Bằng chứng thép từ Vòng 9: Sự thất bại của bản Per-user 0.2.23 chứng minh dứt điểm giả thuyết "Validator chỉ đọc HKLM", 3.4.6. Điều tra chuyên sâu với Siêu dữ liệu Định danh đã xác thực: Product Name = "TextVN" & Publisher Display Name = "LinhBH.CoM", 3. Đánh giá kỹ thuật về Bản cài đặt Máy (Machine-Install Variant), 4. Kế hoạch hành động dứt điểm theo thứ tự ưu tiên, Bước 1: Nộp bản Machine `TextVN-setup-0.2.23-windows-x64-machine.exe`, Bước 2: Chuyển sang MSIX Full-Trust nếu Bản Máy bị chặn UAC

### Community 796 - "icons.rs"
Cohesion: 0.29
Nodes (6): HICON, IDI_ICON_E, IDI_ICON_T, IDI_ICON_V, load_app_icon(), HINSTANCE

### Community 797 - "[0.2.38] — 2026-10-24"
Cohesion: 0.50
Nodes (4): [0.2.38] — 2026-10-24, Added, Changed, Fixed

### Community 798 - "[0.2.74] — 2026-11-08"
Cohesion: 0.50
Nodes (4): [0.2.74] — 2026-11-08, Added, Changed, Fixed

### Community 799 - "Vec"
Cohesion: 0.32
Nodes (12): check_session_budget(), compare(), compare_bao_thieu_baseline(), compare_bat_hoi_quy_qua_nguong(), compare_bat_vuot_ngan_sach(), compare_confirmed(), dream(), e97_compare_confirmed_retries_noise_but_keeps_real_regression() (+4 more)

### Community 800 - "[0.2.75] — 2026-11-08"
Cohesion: 0.50
Nodes (4): [0.2.75] — 2026-11-08, Changed, Fixed, Tests

### Community 801 - "[0.2.79] — 2026-11-14"
Cohesion: 0.50
Nodes (4): [0.2.79] — 2026-11-14, Added, Changed, Fixed

### Community 802 - ".register"
Cohesion: 0.04
Nodes (61): AnyObject, UnsafePointer, macSpellContainsCallback(), MacSpellProvider, macSpellSuggestCallback(), Bool, CChar, Int (+53 more)

### Community 803 - "3.4.2. Bốn điểm nghẽn cốt lõi (Root Causes) khiến TextVN v0.2.20 tiếp tục bị từ chối"
Cohesion: 0.40
Nodes (5): 3.4.2. Bốn điểm nghẽn cốt lõi (Root Causes) khiến TextVN v0.2.20 tiếp tục bị từ chối, Gốc rễ 1: Sự ngộ nhận tai hại về HKCU (Per-User) vs HKLM (Per-Machine) trong môi trường tự động của Store, Gốc rễ 2: Lệch chuỗi định danh tuyệt đối (Exact String Mismatch) giữa Partner Center và Registry, Gốc rễ 3: Điểm mù của CI Test Harness hiện tại (`validate-store-package.ps1` & `simulate-store-validation.ps1`), Gốc rễ 4: Bẫy lưu đệm (Caching Trap B13g) của Partner Center

### Community 804 - "SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`)"
Cohesion: 0.40
Nodes (4): EN, Kiểm thử / Verification, SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`), VI

### Community 805 - "ghost_abi.rs"
Cohesion: 0.22
Nodes (6): IME_GHOST_ASSIST_VISIBLE, IME_GHOST_SECURE, IME_GHOST_SUGGEST_OFF, IME_GHOST_TERMINAL, IME_GHOST_TEXT_AFTER_CARET, panic

### Community 806 - "suggest_vn.rs"
Cohesion: 0.14
Nodes (13): complete_vn_word, complete_vn_word(), Option, v(), VN_SYLLABLES_DATA, vn_syllables_sorted(), loop3_peek_completion_continuous_typing_perf(), peek_completion_ho_so_day_ngan_sach_moi_phim() (+5 more)

### Community 807 - ".flagsChanged"
Cohesion: 0.04
Nodes (46): KeyMapMacGenerated, MacModifierTap, Outcome, ctrlTap, none, toggle, Bool, TimeInterval (+38 more)

### Community 808 - "[0.2.81] — 2026-11-18"
Cohesion: 0.50
Nodes (4): [0.2.81] — 2026-11-18, Sửa lỗi / Fixed, Thay đổi / Changed, Thêm mới / Added

### Community 809 - "[0.2.8] — 2026-10-02"
Cohesion: 0.50
Nodes (4): [0.2.8] — 2026-10-02, Added, Changed, Fixed

### Community 810 - "[0.2.72] — 2026-11-08"
Cohesion: 0.50
Nodes (4): [0.2.72] — 2026-11-08, Changed, Fixed, Tests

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

### Community 816 - "TextVNDisplayAttributeInfo_Impl"
Cohesion: 0.29
Nodes (4): TextVNDisplayAttributeInfo_Impl, BSTR, ITfDisplayAttributeInfo_Impl, TF_DISPLAYATTRIBUTE

### Community 817 - "[0.2.29] — 2026-10-10"
Cohesion: 0.67
Nodes (3): [0.2.29] — 2026-10-10, Changed, Fixed — gỡ cài đặt sạch (R2-99, R2-100)

### Community 818 - "ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0)"
Cohesion: 0.33
Nodes (5): ASSIST-1 — Bộ xếp hạng n-gram nhầm lẫn tiếng Việt 6 nhóm (recall 83,7 % → 98,0 %, FP = 0), English, Summary, Tiếng Việt, Tóm tắt

### Community 819 - "4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX)"
Cohesion: 0.33
Nodes (6): 4.1. Module Windows (TSF, Hook, Tray, CLI Register, Installer & MSIX), Phát hiện W-01: Hook bàn phím toàn cục `WH_KEYBOARD_LL` trong Tray, Phát hiện W-02: Lỗ hổng nâng quyền Portable UAC, Phát hiện W-03: Sửa đổi Registry Windows Hotkey thiếu hoàn trả, Phát hiện W-04: Thiếu kiểm soát truy cập (DACL) trên Named Pipe IPC, Phát hiện W-05: Đóng gói MSIX và bài toán Full-Trust

### Community 820 - "palette_max_results"
Cohesion: 0.33
Nodes (6): $comment, default, maximum, minimum, type, palette_max_results

### Community 821 - "[0.2.35] — 2026-10-23"
Cohesion: 0.67
Nodes (3): [0.2.35] — 2026-10-23, Added, Fixed

### Community 822 - "audit_r2_142.rs"
Cohesion: 0.36
Nodes (5): cap_lien_tu_tuyen_tinh_tren_cau_dai(), cau_dung_khong_bi_sua(), fixes(), loi_that_van_bat_duoc(), Vec

### Community 823 - "3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions)"
Cohesion: 0.33
Nodes (6): 1. Đánh giá thành quả: Đập tan hoàn toàn 3 lỗi kiểm duyệt tự động cố hữu, 2. Giải mã thông báo mới từ Store: Chính sách 10.2.9 (Security - Package Submissions), 3.4.7. Bước ngoặt lịch sử trên v0.2.24: Vượt qua hoàn toàn 3 bài kiểm tra Silent/ARP/Bundleware & Giải phẫu Thông báo Chính sách 10.2.9 (Security - Package Submissions), 3. Hai phương án xử lý do chính Microsoft đề xuất và lộ trình hành động chi tiết, Phương án 1: Ký số cho file EXE bằng chứng thư số tin cậy (Giữ luồng Win32 EXE), Phương án 2 (Khuyến nghị hàng đầu): Repackage sang MSIX Full-Trust (Microsoft Ký số Miễn phí)

### Community 824 - "[0.2.42] — 2026-10-24"
Cohesion: 0.67
Nodes (3): [0.2.42] — 2026-10-24, Added, Fixed

### Community 825 - "EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay"
Cohesion: 0.50
Nodes (3): EMOJI-6e (Windows adapter) — "Bảng Emoji đầy đủ" từ menu khay, EN, VI

### Community 826 - "[0.2.63] — 2026-11-04"
Cohesion: 0.50
Nodes (4): [0.2.63] — 2026-11-04, Added, Changed, Fixed

### Community 828 - "[0.2.69] — 2026-11-08"
Cohesion: 0.40
Nodes (5): [0.2.69] — 2026-11-08, Added, Changed, Fixed, Performance

### Community 830 - "lc_key"
Cohesion: 0.13
Nodes (19): lc_key, ch, kind, mapFcitxKey(), classify(), KeySym, guint, lc_modifier (+11 more)

### Community 832 - "BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard)"
Cohesion: 0.50
Nodes (3): BOARD-BAK — Bản sao board tự khôi phục (chặn E141) / Self-healing board mirror (E141 guard), EN, VI

### Community 833 - "E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines"
Cohesion: 0.50
Nodes (3): E138-SCALE — Hệ số thời gian cho test 1000 case trên máy dev / Time factor for the 1000-case test on dev machines, EN, VI

### Community 834 - "EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI"
Cohesion: 0.50
Nodes (3): EMOJI-5d — `ime_session_emoji_ghost_hint`: hint emoji cho adapter dùng session / Emoji ghost hint on the session ABI, EN, VI

### Community 835 - "[0.2.55] — 2026-10-30"
Cohesion: 0.67
Nodes (3): [0.2.55] — 2026-10-30, Added, Fixed

### Community 836 - "Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất"
Cohesion: 0.50
Nodes (4): 0.2.13 — EN/VI đa nền tảng + fix macOS nuốt từ điển, 0.2.14 — DPI gốc + UI thống nhất + common errors, Bản 0.2.13 + 0.2.14 — hoàn thiện 3 nền tảng, DPI theo màn hình, UI thống nhất, Phát hành + xác minh máy chủ repo

### Community 837 - "QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates"
Cohesion: 0.29
Nodes (7): EN, QA-106 — Sửa 8 lỗi giao diện bản 0.2.105 + chuẩn kiểm định G29 / Fix 8 UI defects of 0.2.105 + G29 quality gates, Review QA-106 @ claude/qa105 — claude-opus-7e41b2d9 (tự review, chờ review độc lập D18) — 2026-12-04, Review đúng-sai lần 2 @ 1b129df5 — `/code-review` (tác nhân review riêng, chưa có agent khác hoạt động) — 2026-12-04, Tự review G29 / G29 self-review, VI, qa106_menu_chi_mot_muc_emoji_mo_bang_day_du()

### Community 838 - "scan_run_key_for_conflicts"
Cohesion: 0.67
Nodes (3): detect_windows_conflict_name(), HKEY, scan_run_key_for_conflicts()

### Community 839 - "2. Kết quả kiểm thử"
Cohesion: 0.50
Nodes (4): 2. Kết quả kiểm thử, Gõ thật trên Windows (mỗi kịch bản, mỗi ứng dụng), Kịch bản 1 — Cài đặt, Kịch bản 2 — Giải nén ra dùng luôn

### Community 840 - "CountingAlloc"
Cohesion: 0.36
Nodes (5): CountingAlloc, GLOBAL_ALLOC, note_alloc(), GlobalAlloc, Layout

### Community 842 - "Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening"
Cohesion: 0.50
Nodes (4): Bản 0.2.10 + 0.2.11 — toggle = activate bộ gõ, migration nâng cấp, publish hardening, Nguyên nhân + fix + bằng chứng, Phát hành — v0.2.10 & v0.2.11 đã publish, Sự cố phát hành mới (R4) — publish fail im lặng

### Community 843 - "style_doc.rs"
Cohesion: 0.48
Nodes (6): bam_cong_tac_ghi_decided_va_ton_trong_lua_chon(), doc(), file_cu_enabled_false_chua_decided_van_bat(), mac_dinh_giu_du_lieu_hoc_va_tra_cong_tac_ve_bat(), OLD_FILE, xoa_du_lieu_hoc_giu_cong_tac_va_khoa_khac()

### Community 844 - "CountingAlloc"
Cohesion: 0.38
Nodes (4): CountingAlloc, GLOBAL_ALLOC, GlobalAlloc, Layout

### Community 845 - "Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành"
Cohesion: 0.50
Nodes (4): Bản 0.2.4 — hoàn tất code gate, chờ workflow phát hành, Gate trước tag 0.2.4, Tiếp tục audit ZCode — engine (2026-10-01), Tiếp tục audit ZCode — runtime chưa có bằng chứng production

### Community 846 - "Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent"
Cohesion: 0.50
Nodes (4): Bản 0.2.8 — tự xác định EN/VI + Tab gợi ý + DPI đa màn hình + Store silent, Giải pháp + bằng chứng kiểm thử, Phát hành — v0.2.8 đã publish (release candidate, chưa ký số), Sự cố trong phiên — tra trước khi lặp lại

### Community 847 - "with_ctx"
Cohesion: 0.43
Nodes (7): DialogContext, Arc, FnOnce, IpcServer, save_config_change(), show_settings_dialog(), with_ctx()

### Community 848 - "[0.2.106] — 2026-12-04"
Cohesion: 0.33
Nodes (6): [0.2.106] — 2026-12-04, Added, Added / Thêm, Fixed, Fixed / Sửa lỗi, Quality per release / Chất lượng theo bản

### Community 849 - "linux_file_path"
Cohesion: 0.60
Nodes (6): config_path(), linux_file_path(), Option, OsStr, PathBuf, textvn_file_path()

### Community 850 - "IMPLEMENTATION STATUS — adapter macOS (Farch-4)"
Cohesion: 0.33
Nodes (5): Còn mở (2026-10-09), IMPLEMENTATION STATUS — adapter macOS (Farch-4), Tiếp theo (tuần tự), Trạng thái (2026-10-09), Đã triển khai (bảng thành phần)

### Community 851 - "UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A)"
Cohesion: 0.50
Nodes (3): EN, UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A), VI

### Community 853 - ".CreateInstance"
Cohesion: 0.33
Nodes (4): ClassFactory_Impl, c_void, IClassFactory_Impl, IUnknown

### Community 854 - ".on_keymap"
Cohesion: 0.40
Nodes (4): enum_u32(), KeymapFormat, OwnedFd, WEnum

### Community 855 - ".testStyleWordIdleRoundTrip"
Cohesion: 0.50
Nodes (3): EN, RSI-3b — bán rã hồ sơ từ cá nhân theo chu kỳ học (P0-8 §6 M2) · Learning-cycle decay of the personal word profile, VI

### Community 857 - "Security Policy"
Cohesion: 0.50
Nodes (4): Báo cáo lỗ hổng bảo mật, Các phiên bản được hỗ trợ, Security Design, Security Policy

### Community 858 - "[0.2.32] — 2026-10-12"
Cohesion: 0.40
Nodes (5): [0.2.32] — 2026-10-12, Changed, Fixed, Known issues, Security / quy trình

### Community 859 - "ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2)"
Cohesion: 0.40
Nodes (4): ALLOWED_DIFF — Khác biệt hợp lệ giữa 3 adapter (`SF-1f`, P0-6 §6.2), Bảng quy tắc được duyệt / Approved Diff Rules, Ghi chú / Notes, SF-2 · corpus phím chuyển `corpus/toggle/toggle.cases` / SF-2 · toggle corpus

### Community 860 - "[0.2.65] — 2026-11-06"
Cohesion: 0.67
Nodes (3): [0.2.65] — 2026-11-06, Added, Fixed

### Community 861 - ".testAssistIdleArmsBangPhim"
Cohesion: 0.50
Nodes (3): [0.2.71] — 2026-11-08, Changed, Tests

### Community 862 - "[0.2.10] — 2026-10-03"
Cohesion: 0.50
Nodes (4): [0.2.10] — 2026-10-03, Documented, Fixed, Tests

### Community 863 - "[0.2.34] — 2026-10-18"
Cohesion: 0.50
Nodes (4): [0.2.34] — 2026-10-18, Added, Docs, Fixed

### Community 864 - "[0.2.9] — 2026-10-02"
Cohesion: 0.50
Nodes (4): [0.2.9] — 2026-10-02, Added, Documented, Tests

### Community 865 - "[0.2.54] — 2026-10-30"
Cohesion: 0.67
Nodes (3): [0.2.54] — 2026-10-30, Added, Fixed

### Community 866 - "[0.2.68] — 2026-11-07"
Cohesion: 0.67
Nodes (3): [0.2.68] — 2026-11-07, Added, Fixed

### Community 867 - "Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được"
Cohesion: 0.67
Nodes (3): Ba nguyên nhân gốc, ba fixes, xác minh máy thật, Bản 0.2.12 — hết lỗi nâng cấp DLL khoá + Win+Space store + xác minh máy thật gõ lại được, Phát hành — v0.2.12 đã publish

### Community 868 - ".apply_outcome"
Cohesion: 0.07
Nodes (19): can_apply_fix(), FixPrecondition, ApplyAssistFixSession_Impl, ApplyAssistUndoSession_Impl, ApplySentenceFixSession_Impl, AssistRecallSession_Impl, backspace_shift(), CompSink_Impl (+11 more)

### Community 869 - "Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath"
Cohesion: 0.67
Nodes (3): Bản 0.2.5 — vá bản portable (gạch chân) + pipeline ký SignPath, Ký số — SignPath opt-in, Phát hành — v0.2.5 đã publish (release candidate, chưa ký số)

### Community 870 - "Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục"
Cohesion: 0.67
Nodes (3): Bản 0.2.7 — Ctrl+Shift đổi mode + icon toàn cục, Kiểm chứng E2E trên máy thật (2026-10-02, sau khi publish), Phát hành — v0.2.7 đã publish (release candidate, chưa ký số)

### Community 871 - "wordstabs_rect"
Cohesion: 0.67
Nodes (3): wordstabs_design_rect(), wordstabs_hinh_hoc_trong_khung(), wordstabs_rect()

### Community 873 - "DIAG_EXPORT_IN_PROGRESS"
Cohesion: 0.67
Nodes (3): DIAG_EXPORT_IN_PROGRESS, AtomicBool, TSF_SETUP_IN_PROGRESS

## Knowledge Gaps
- **4083 isolated node(s):** `kind`, `ch`, `mtime_ns`, `size`, `loaded` (+4078 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 6414 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **126 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `1. Danh sách lỗi (E-IDs)` connect `lc_drive` to `SessionCutoverTests`, `collect_report`, `String`, `cmd_watch`, `cli/src/assist.rs`, `OwnerRule`, `trace_diff.rs`, `engine.c`, `.register`, `assist_action.rs`, `engine.cpp`, `NSRange`, `assist/src/lib.rs`, `drive.rs`, `core/tests/invariants.rs`, `dual_mode_matrix.rs`, `IpcServerAssistTests`, `cli/src/main.rs`, `compose.c`, `TextVNInputController`, `e2e_ibus.c`, `EN`, `e2e_fcitx5.c`, `config.rs`, `sf23b_session_only.rs`, `ConfigStore`, `TextVNAppTests`, `.push`, `ImeEngine`, `P4 — REVIEW LOG (Phần 4: Trợ lý ngữ pháp — Assist)`, `EmojiPickerModel`, `TextTarget`?**
  _High betweenness centrality (0.150) - this node is a cross-community bridge._
- **Why does `String` connect `String` to `SessionCutoverTests`, `.inject`, `OwnerRule`, `IpcServer`, `Bool`, `Summary of Changes`, `AutostartManager`, `.register`, `ConfigWatcher`, `NSRange`, `FieldDetect`, `AppDelegate`, `IpcMessage`, `EventTapController`, `Foundation`, `SessionDriver`, `.strategy`, `AXSnapshot`, `IpcServerAssistTests`, `AppSpellProvider`, `KeyOutcome`, `TextVNInputController`, `EmojiBrowserModel`, `tis-select.swift`, `IpcClient`, `CodingKeys`, `ConfigStore`, `FieldDetectCore`, `TextVNAppTests`, `.push`, `ImeEngine`, `HelpWindowTests`, `TextTarget`, `ViState`, `EmojiPickerModel`, `XCTestCase`?**
  _High betweenness centrality (0.063) - this node is a cross-community bridge._
- **Why does `Changelog` connect `Changelog` to `SessionCutoverTests`, `[0.2.0] — 2026-09-30`, `test_assist_result.c`, `[0.2.33] — 2026-10-18`, `[0.2.13] — 2026-10-03`, `engine.c`, `[0.2.38] — 2026-10-24`, `[0.2.74] — 2026-11-08`, `[0.2.75] — 2026-11-08`, `[0.2.79] — 2026-11-14`, `.register`, `README.md`, `[0.2.104] — 2026-12-02`, `.flagsChanged`, `[0.2.81] — 2026-11-18`, `engine.cpp`, `[0.2.72] — 2026-11-08`, `[0.2.8] — 2026-10-02`, `[0.2.73] — 2026-11-08`, `[0.2.29] — 2026-10-10`, `FieldDetect`, `[0.2.35] — 2026-10-23`, `[0.2.14] — 2026-10-03`, `EventTapController`, `[0.2.42] — 2026-10-24`, `[0.2.63] — 2026-11-04`, `[0.2.98] — 2026-11-30`, `[0.2.69] — 2026-11-08`, `[0.2.91] — 2026-11-26`, `[0.2.85] — 2026-11-22`, `[0.2.96] — 2026-11-28`, `.strategy`, `[0.2.55] — 2026-10-30`, `tip-load-probe.c`, `SessionDriver`, `IpcServerAssistTests`, `AppSpellProvider`, `compose.c`, `[0.2.97] — 2026-11-29`, `[0.2.106] — 2026-12-04`, `EmojiBrowserModel`, `e2e_fcitx5.c`, `Added`, `[0.2.32] — 2026-10-12`, `[0.2.64] — 2026-11-04`, `[0.2.65] — 2026-11-06`, `[0.2.10] — 2026-10-03`, `[0.2.34] — 2026-10-18`, `IpcClient`, `[0.2.54] — 2026-10-30`, `lc_drive`, `[0.2.68] — 2026-11-07`, `.testAssistIdleArmsBangPhim`, `[0.2.9] — 2026-10-02`, `.push`, `[0.2.94] — 2026-11-27`, `[0.2.95] — 2026-11-27`, `[0.2.93] — 2026-11-27`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Are the 22 inferred relationships involving `TextVNInputController` (e.g. with `KeyTranslator` and `MarkedState`) actually correct?**
  _`TextVNInputController` has 22 INFERRED edges - model-reasoned connections that need verification._
- **What connects `kind`, `ch`, `mtime_ns` to the rest of the system?**
  _4083 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SessionCutoverTests` be split into smaller, more focused modules?**
  _Cohesion score 0.05060882800608828 - nodes in this community are weakly interconnected._
- **Should `board/src/lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07196969696969698 - nodes in this community are weakly interconnected._