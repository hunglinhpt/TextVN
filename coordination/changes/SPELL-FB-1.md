# SPELL-FB-1 — Chuỗi dự phòng kiểm tra chính tả 3 tầng đa nền tảng (`antigravity-gemini-37c7c6bc`)

<!-- TASK: SPELL-FB-1 · agent: antigravity-gemini-37c7c6bc -->

## VI

- **Mục tiêu (chỉ đạo chủ repo 2026-12-02)**: khi một OS/máy thiếu bộ kiểm chính tả bản địa (`ISpellChecker` thiếu `vi-VN` trên Windows, Linux không có `libenchant-2-dev` lúc build, hoặc chưa bật từ điển hệ thống), TextVN tự tìm thư viện chuẩn tốt trên máy lúc chạy hoặc dùng sẵn từ điển của trình duyệt phổ biến đã cài, rồi rơi an toàn xuống bộ dự phòng tích hợp sẵn.
- **Tầng lõi thuần logic (`textvn-assist`, `assist/src/dict.rs`, `assist/src/en_dict.rs`, `assist/src/lib.rs`)**:
  - Thêm `is_vietnamese_word_hint`, `BilingualDict<V, E>` (định tuyến từ có dấu Việt sang nhánh `vi`, từ thuần ASCII sang nhánh `en` — không bao giờ dùng checker EN cho chữ Việt) và `FallbackDict<P, F>`.
  - Thêm `BuiltInEnDict::builtin()` (0 phụ thuộc, binary search bảng lỗi EN phổ biến, không trùng `en_freq3000`/`vn_ascii_syllables`, Damerau-Levenshtein 1..=2, **0% báo động giả** trên từ lạ/tên riêng/thuật ngữ kỹ thuật) và helper `default_bilingual_builtin()`.
- **Tầng đọc & tự phát hiện (`textvn-dict`, `dict/src/hunspell.rs`, `dict/src/bdict.rs`, `dict/src/os_linux.rs`, `dict/src/discover.rs`, `dict/src/lib.rs`)**:
  - `HunspellDict` (Rust thuần, 0 `unsafe`): đọc `.dic`/`.aff` (UTF-8 / Latin-1, `SFX`/`PFX`/cross-product/`REP`, giới hạn 16 MiB) cho từ điển hệ thống, Firefox, LibreOffice, `~/Library/Spelling`, `%APPDATA%\TextVN\dicts`, `TEXTVN_DICT_DIR`; chia sẻ `AffixRules` & `damerau_osa` dùng chung (G22).
  - `BdictDict` (Rust thuần, 0 `unsafe`): parse nhị phân Chromium BDICT v2.0 (Leaf, Lookup 16/32-bit + 0th, List 8/16-bit, `AffHeader` `SFX`/`PFX`/`REP`, bounded trie depth = 64, fail-open khi tệp lỗi) đọc `.bdic` cài sẵn của Chrome, Edge, Brave, Chromium, Vivaldi, VS Code.
  - `RuntimeEnchantChecker` trên Linux (`dlopen("libenchant-2.so.2")` / `"libenchant-2.so"` trên 1 worker thread timeout 50 ms, không cần `libenchant-2-dev` lúc compile).
  - `FallbackSpellChain`: chuỗi 3 tầng độc lập `VI` & `EN` (Tầng 1: OS/`dlopen` enchant → Tầng 2: Chromium `.bdic` / Firefox / LibreOffice / system Hunspell → Tầng 3: `SyllableTones::builtin()` + `BuiltInEnDict::builtin()`). Khởi tạo lười `OnceLock` ở lần kiểm tra đầu tiên (0 I/O / 0 cấp phát lúc tạo session hay gõ phím, giữ gate `LOOP-5e` = 0); chỉ đọc file cài sẵn trên máy (không đóng gói từ điển ngoài vào repo/release), không log đường dẫn/username/chữ gõ (G8).
- **Nối C ABI, Windows TSF & CLI (`ffi/`, `adapters/windows-tsf/`, `cli/src/doctor.rs`)**:
  - `ffi`: `builtin_dict()`, `spell_dictionary(NULL)`, `ime_session_new*` nối `FallbackSpellChain::shared()` / `shared_arc()`.
  - `adapters/windows-tsf/src/os_spell.rs`: khi `WinSpell` thiếu `vi-VN` (`has_vi = false`), thiếu `en`, hoặc cầu chì hở ⇒ fallback sang `FallbackSpellChain` thay vì im lặng bỏ qua lỗi dấu tiếng Việt.
  - `cli/src/doctor.rs`: in nhãn nguồn chính tả `VI`/`EN` đang dùng (không in path/PII).

## EN

- **Goal (repo owner direction 2026-12-02)**: whenever an OS lacks native spell-check (`ISpellChecker` missing `vi-VN` on Windows, Linux without compile-time `libenchant-2-dev`, or unconfigured desktop spell service), TextVN discovers good runtime libraries or existing installed browser/system dictionaries on the machine and falls back safely to a zero-FP built-in dictionary.
- **Pure-logic core layer (`textvn-assist`, `assist/src/dict.rs`, `assist/src/en_dict.rs`, `assist/src/lib.rs`)**:
  - Added `is_vietnamese_word_hint`, `BilingualDict<V, E>` (routes non-ASCII Vietnamese tokens to `vi` and pure-ASCII tokens to `en`, never letting an EN checker judge Vietnamese words), and `FallbackDict<P, F>`.
  - Added `BuiltInEnDict::builtin()` (zero-dep binary search over unambiguous common EN misspellings, disjoint from `en_freq3000` and `vn_ascii_syllables`, OSA distance 1..=2, guaranteed 0% FP on rare/technical words) and `default_bilingual_builtin()`.
- **Discovery & parser layer (`textvn-dict`, `dict/src/hunspell.rs`, `dict/src/bdict.rs`, `dict/src/os_linux.rs`, `dict/src/discover.rs`, `dict/src/lib.rs`)**:
  - `HunspellDict` (pure Rust, 0 `unsafe`): parses installed `.dic`/`.aff` files (UTF-8 / Latin-1, `SFX`/`PFX`/cross-product/`REP`, 16 MiB cap) for system Hunspell, Firefox profiles, LibreOffice extensions, `~/Library/Spelling`, user TextVN dicts, and `TEXTVN_DICT_DIR`; shares `AffixRules` and `damerau_osa` (G22).
  - `BdictDict` (pure Rust, 0 `unsafe`): parses Chromium BDICT v2.0 binaries (Leaf, Lookup 16/32-bit + 0th, List 8/16-bit, `AffHeader` `SFX`/`PFX`/`REP`, bounded depth 64, fail-open on corrupt input) directly from installed Chrome, Edge, Brave, Chromium, Vivaldi, and VS Code dictionaries.
  - Linux `RuntimeEnchantChecker` using runtime `dlopen("libenchant-2.so.2")` / `"libenchant-2.so"` on a single worker thread with 50 ms timeout (no build-time `libenchant-2-dev` dependency).
  - `FallbackSpellChain`: independent `VI` & `EN` 3-tier resolution, lazily initialized via `OnceLock` on first spell check (0 I/O / 0 allocs on session init or keystrokes, preserving `LOOP-5e` 0 steady allocs), reading only pre-installed user dictionaries (zero third-party dicts bundled) and never logging paths/usernames/text (G8).
- **C ABI, Windows TSF & CLI wiring (`ffi/`, `adapters/windows-tsf/`, `cli/src/doctor.rs`)**:
  - `ffi`: `builtin_dict()`, `spell_dictionary(NULL)`, and `ime_session_new*` now wire `FallbackSpellChain::shared()` / `shared_arc()`.
  - `adapters/windows-tsf/src/os_spell.rs`: when `WinSpell` lacks `vi-VN` (`has_vi = false`), lacks `en`, or its breaker is open, delegates to `FallbackSpellChain` instead of silently passing Vietnamese tone errors.
  - `cli/src/doctor.rs`: prints the active `VI`/`EN` fallback source labels (zero paths/PII).

## Kiểm thử / Verification

- `cargo test -p textvn-assist -p textvn-dict -p textvn-ffi -p textvn-win-tsf -p textvn-cli`
- `cargo test -p textvn-ffi --test loop5e_abi_alloc` (`0` steady allocs)
- `cargo xtask preflight`
