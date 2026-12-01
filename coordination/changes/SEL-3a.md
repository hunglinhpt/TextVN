# SEL-3a — Windows TSF + CUAS kiểm tra toàn bộ vùng bôi đen qua SEL-1 (`antigravity-gemini-37c7c6bc`)

## VI

- **Nối Windows TSF với SEL-1 (`adapters/windows-tsf`)**:
  - `os_spell.rs`: cài `textvn_assist::dict::Dictionary` trực tiếp cho `WinSpell` (`ISpellChecker` dual-language `vi-VN` + `en-US`) để `textvn_session::document_check_with` dùng từ điển OS trên vùng chọn dài.
  - `selection_check.rs`: bỏ trần `256` ký tự, dùng chung `MAX_SELECTION_CHARS = textvn_session::DOCUMENT_MAX_CHARS` (`200 000`), đọc vùng chọn `ITfRange` theo từng đoạn `4096` UTF-16 code unit qua `Clone()` + `TF_TF_MOVESTART` không cấp phát sẵn bộ đệm khổng lồ và giữ nguyên kiểm tra bảo mật S3 (`SecurityState::NonSecure` + `!read_only`) và precondition D12 trên toàn bộ chuỗi trước khi `SetText`.
  - `assist.rs` & `edit_session.rs`: thêm `check_document_selection`, `document_report_to_overlay`, `apply_document_selection_fix_all`, `apply_document_selection_single`, trường `document_report` trong `ActiveAssist` để bấm từng lỗi (`Alt+1..3`/click) hay "Sửa tất cả" (`Enter`/nút) đều thay vùng chọn chỉ bằng 1 lần `SetText` (1 bước `Ctrl+Z` của ứng dụng), đồng thời học cặp từ sửa (`style_note_correction`).
- **Phím tắt `Ctrl+Shift+F7` cho cả bôi đen bằng chuột và app CUAS (`key_event.rs`, `cuas.rs`)**:
  - `is_selection_check_chord(vk, mods)` bắt `Ctrl+Shift+F7` (loại `Alt`/`Win`), chạy cho cả bôi đen bằng chuột trong TSF (`request_selection_check`) lẫn các app CUAS (`Notepad++`, `EDIT`, `WinForms`, `Delphi`) qua `cuas::schedule_selection_convert` (nâng `MAX_SELECTION_UNITS` lên `64 * 1024`).

## EN

- **Wiring Windows TSF to SEL-1 (`adapters/windows-tsf`)**:
  - `os_spell.rs`: implemented `textvn_assist::dict::Dictionary` on `WinSpell` (`ISpellChecker` dual-language `vi-VN` + `en-US`) so `textvn_session::document_check_with` leverages OS spellchecking across full documents.
  - `selection_check.rs`: lifted the old `256`-char cap to `MAX_SELECTION_CHARS = textvn_session::DOCUMENT_MAX_CHARS` (`200,000`), reads `ITfRange` selections in `4096`-unit chunks using `Clone()` + `TF_TF_MOVESTART` without upfront multi-hundred-KB allocations, and preserves S3 security (`SecurityState::NonSecure` + `!read_only`) and full-text D12 TOCTOU preconditions prior to `SetText`.
  - `assist.rs` & `edit_session.rs`: added `check_document_selection`, `document_report_to_overlay`, `apply_document_selection_fix_all`, `apply_document_selection_single`, and `ActiveAssist::document_report` so single-edit (`Alt+1..3`/click) and Fix-All (`Enter`/button) apply cleanly via a single `SetText` (single app `Ctrl+Z` step) while recording style corrections.
- **`Ctrl+Shift+F7` chord for mouse selections & CUAS apps (`key_event.rs`, `cuas.rs`)**:
  - `is_selection_check_chord(vk, mods)` handles `Ctrl+Shift+F7` (rejecting `Alt`/`Win`) for both mouse-dragged TSF selections (`request_selection_check`) and CUAS controls (`Notepad++`, `EDIT`, `WinForms`, `Delphi`) via `cuas::schedule_selection_convert` (`MAX_SELECTION_UNITS` raised to `64 * 1024`).

## Kiểm thử / Testing

- `cargo fmt --check` & `cargo clippy --workspace --all-targets -- -D warnings`: PASS (0 warnings).
- `cargo test -p textvn-win-tsf`: PASS (bao gồm `sel3a_selection_check_chord_pnb` và `sel3a_document_selection_check_pnb` dương/âm/biên).
- `cargo run --release -p textvn-bench -- dream-rsi`: PASS (0 hồi quy).
- `cargo xtask preflight`: PASS.
