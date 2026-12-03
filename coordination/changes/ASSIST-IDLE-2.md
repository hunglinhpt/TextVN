# ASSIST-IDLE-2 — Người gõ nhanh thấy gợi ý sau nửa giây / Fast typists see suggestions after half a second

Agent: claude-opus-7e41b2d9 · Ngày / Date: 2026-12-03 · Yêu cầu chủ repo / Owner request (2026-12-03)

## VI

**Yêu cầu**: dừng gõ 1 giây rồi mới hiện gợi ý là đúng (không làm phiền; ≥ 2 giây quá xa) — "đối với người có tốc độ gõ
nhanh có thể ở mức nửa giây".

**Hành vi mới (3 OS, một chỗ trong session)**: TextVN đo nhịp gõ của chính người dùng (chỉ khoảng thời gian giữa các phím, không
ghi chữ — G8, chỉ trong bộ nhớ). Thời gian dừng gõ trước khi Trợ lý hiện gợi ý = **4 × khoảng cách phím điển hình**, kẹp trong
**0,5 s … 1 s**:
- gõ ~8 phím/giây trở lên ⇒ 0,5 s;
- gõ ~4 phím/giây trở xuống ⇒ 1 s như cũ;
- ở giữa ⇒ tỉ lệ thuận, ví dụ 150 ms/phím ⇒ 0,6 s.

Mới gõ vài phím (< 8 khoảng cách) ⇒ 1 s. Khoảng nghỉ > 1,5 s (lúc suy nghĩ) không tính vào nhịp; đồng hồ lùi / trùng mốc bị bỏ qua
(E133). Mức 1 s trong cấu hình là trần (không bao giờ đợi lâu hơn).

**Mã**: `session/src/assist.rs` (`TypingRhythm` vòng tròn 16 khoảng cách không cấp phát, `adaptive_idle_ms`),
`session/src/pipeline.rs::assist_after_down` (nơi DUY NHẤT phát `TimerStart` dừng gõ cho TSF/IMK/IBus/Fcitx5).

**Kiểm (P/N/B)** `session/tests/assist_idle_rhythm_pnb.rs`:
- dương: 100 ms ⇒ 0,5 s; 150 ms ⇒ 0,6 s;
- âm: 300 ms ⇒ 1 s; chưa đủ mẫu ⇒ 1 s; nghỉ 2 s không kéo chậm;
- biên: 124/125/249/250 ms; cấu hình 700 ms là trần; cấu hình ≤ 0,5 s giữ nguyên; `u32::MAX` không tràn; đồng hồ lùi; đúng 7/8
  khoảng cách.

173 test session cũ giữ nguyên (mốc thời gian cố định ⇒ chưa có nhịp ⇒ 1 s). **Tài liệu**: P0-3 (`display.idle_ms` là trần).
Kèm: định dạng rustfmt cho dòng test tray của 2a50856f.

## EN

**Request**: pausing 1 second before suggestions appear is right (not disturbing; ≥ 2 seconds is too long), but "for people who
type fast it could be half a second".

**New behaviour (3 OSes, one place in the session)**: TextVN measures the user's own typing rhythm (only the time between keys, never
the text — G8, memory only). The pause before the assistant shows suggestions is **4 × the typical key gap**, clamped to
**0.5 s … 1 s**:
- typing ~8+ keys per second ⇒ 0.5 s;
- typing ~4 or fewer keys per second ⇒ 1 s as before;
- in between ⇒ proportional, for example 150 ms per key ⇒ 0.6 s.

After only a few keys (< 8 gaps) the pause stays 1 s. Pauses over 1.5 s (thinking) do not count toward the rhythm, and a clock
going backwards or a repeated timestamp is ignored (E133). The 1 s config value is the ceiling, so the pause is never longer.

**Code**: `session/src/assist.rs` (`TypingRhythm`, a 16-gap ring buffer with no allocation, and `adaptive_idle_ms`),
`session/src/pipeline.rs::assist_after_down` (the ONLY place that emits the idle `TimerStart` for TSF/IMK/IBus/Fcitx5).

**Testing (P/N/B)** in `session/tests/assist_idle_rhythm_pnb.rs`:
- positive: 100 ms ⇒ 0.5 s; 150 ms ⇒ 0.6 s;
- negative: 300 ms ⇒ 1 s; too few samples ⇒ 1 s; a 2 s pause does not slow the rhythm;
- boundary:
  - 124/125/249/250 ms;
  - a 700 ms config value acts as the ceiling;
  - a config ≤ 0.5 s is kept;
  - `u32::MAX` does not overflow;
  - a clock going backwards;
  - exactly 7/8 gaps.

The 173 existing session tests are unchanged: with fixed timestamps there is no rhythm yet, so the pause stays 1 s.

**Docs**: P0-3 (`display.idle_ms` is a ceiling). Also: rustfmt formatting for the tray test line from 2a50856f.
