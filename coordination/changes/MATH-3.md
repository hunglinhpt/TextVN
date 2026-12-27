# MATH-3 — Quick Math Symbol Palette (`Ctrl+Alt+Space`) trên cả 3 OS + Dream RSI

## Thay đổi chính
- **Máy trạng thái `session/src/math_palette.rs` (G22, 0 I/O)**:
  - Tìm kiếm trực tiếp trên `textvn_math::lexicon::palette_search` với `ScoreContext` (xếp hạng ưu tiên ký hiệu đã dùng gần đây trong phiên, không lưu văn bản người dùng — G8).
  - Mở bằng `Ctrl+Alt+Space` (hoặc tổ hợp tuỳ chỉnh `action = "palette"` trong `config.math.hotkeys[]`) khi `math.enabled || math.palette_enabled`; hỗ trợ lọc tức thì theo query, điều hướng `↑`/`↓`, chọn nhanh `1..9` khi ô tìm rỗng, `Enter`/`Tab`/click chuột chấp nhận, `Esc`/`Backspace` (ô rỗng)/mất focus thu hồi preedit (`RetractPreedit`) không chốt chữ tìm tạm.
  - Kết xuất đúng theo chế độ Math hiện hành (`Normal`/`UnicodeMath` → Unicode, `Latex` → `\alpha`, `Typst` → `alpha`, tôn trọng `AutoByApp`).
  - Wayland wlroots (`inline_emoji_supported == false`): hiển thị và xoay ứng viên trực tiếp trên preedit (`∑ <query> → <glyph> (<trigger>)`).
- **Dream RSI (`core/src/lib.rs`, G19)**:
  - Thêm `Engine::math_palette_record_accept(output, query_chars)` cộng `accepts` (+1) và `chars_saved` (`>= 1`) mà không làm nhiễu `keys_typed` (G19b); thêm `Engine::effective_math_mode()`.
- **Đồng bộ 3 OS (tái sử dụng popup inline, 0 đổi C ABI)**:
  - `session/src/xkb.rs`: ánh xạ `0xff52` (`Up`) / `0xff54` (`Down`) sang `vk::UP` / `vk::DOWN` để mũi tên lên/xuống hoạt động trên Linux IBus, Fcitx5 và Wayland.
  - Windows TSF (`guids.rs`, `tip.rs`, `key_event.rs`, `emoji_inline.rs`): đăng ký preserved key `GUID_PRESERVED_MATH_PALETTE` (`Ctrl+Alt+Space`), chuyển phím palette qua `DriveKeySession`, giữ nguyên nhãn `\...` không bọc `:...:`.
  - Linux IBus (`adapters/linux-ibus/src/engine.c`) & Fcitx5 (`adapters/linux-fcitx5/src/engine.cpp`): giữ nguyên nhãn `\...` không bọc `:...:`.
  - macOS IMK: hoạt động sẵn qua `isMathSessionChord` + `IMKCandidates` (`SessionCutoverTests.swift` kiểm chứng end-to-end qua `SessionDriver`).

## Kiểm chứng
- `session/tests/math_palette_pnb.rs` (4 nhóm ca P/N/B: 3 OS + Dream RSI + Latex/Typst/quick-pick/click/MRU + Wayland fallback + secure/disabled/chord fail-open).
- `SessionCutoverTests.swift` (mở/chọn palette qua `SessionDriver`).
- `emoji_inline.rs` (nhãn `\alpha` vs `:smile:`).
