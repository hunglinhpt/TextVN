<!-- TASK: ARM-W5c · agent: claude-thread-1d7p23 · 2026-12-11 -->
# ARM-W5c — Gõ chữ thật qua TIP trên Windows ARM64 mà không cần route input (E89)

## VI

**Vấn đề.** Runner `windows-11-arm` không đưa focus/phím `SendInput` tới cửa sổ nào (E89, 5 vòng bằng chứng),
nên `test-typing.ps1` phải bỏ qua toàn bộ phần gõ chữ trên ARM64. ARM-W5b mới chứng minh TIP **nạp** đúng DLL
theo kiến trúc, chưa chứng minh TIP **gõ ra chữ đúng** trong tiến trình ARM64 / x64 giả lập / x86.

**Cách làm.** `tools/win/tsf-keystroke-drive.c` (C, không phụ thuộc ngoài SDK):

1. Tạo cửa sổ + ô RichEdit (`RICHEDIT50W` + `SES_USECTF` — text store TSF thật, như WordPad).
2. `ITfInputProcessorProfileMgr::ActivateProfile(TextVN, vi-VN, TF_IPPMF_FORPROCESS)` — chỉ cho tiến trình này,
   không đổi lựa chọn bàn phím của phiên; kiểm lại bằng `GetActiveProfile`.
3. Mỗi phím: `ITfKeystrokeMgr::TestKeyDown` → `KeyDown` (và `TestKeyUp` → `KeyUp`) — đúng các hàm TSF gọi khi có
   phím thật, tới key sink của TIP TextVN đang hoạt động; TIP soạn chữ vào RichEdit bằng edit session thật. Phím
   TIP không ăn thì gửi cho ô soạn như phím thường (dấu cách, chữ thô).
4. Đọc lại bằng `WM_GETTEXT`, so với bộ case **chung** `tools/e2e/typing-cases.txt` (G22 — cùng bộ case gõ thật
   macOS/Linux, đã được oracle engine xác nhận); chờ tối đa 3 s vì edit session bất đồng bộ.
5. Kiểm DLL TIP nằm trong tiến trình đúng kiến trúc (như ARM-W5b): ARM64 ⇒ `textvn-tsf-arm64.dll`, x64 giả lập ⇒
   `textvn-tsf-x64.dll`, x86 ⇒ `textvn-tsf-x86.dll`.

Exit 0 = mọi case đúng · 1 = lỗi môi trường (COM/TSF/profile) · 2 = sai DLL · 3 = có case sai.

**CI.** `ci-windows.yml`: job ARM64 build driver arm64 + x64 + x86 (`/W4 /WX`) và đặt `TEXTVN_TSF_DRIVERS`;
job `windows-package` (windows-2022/2025) build x64 + x86 làm **đối chứng** — ở đó gõ `SendInput` thật vẫn chạy,
hai đường phải cùng xanh. `test-typing.ps1` chạy driver ngay sau khi bật tray + đăng ký profile, trước phần
`SendInput` (trên ARM64 phần `SendInput` vẫn bỏ qua theo E89).

**Đo thật trên máy x64 (2026-12-11, TextVN đã cài):** RichEdit x64 6/6, RichEdit x86 6/6 (`textvn-tsf-x86.dll`).
Ô `EDIT` (Notepad) qua CUAS **không** đi được đường này (6 case ra chữ thô): CUAS xử lý phím ở đường IMM của
message phím thật, không qua `ITfKeystrokeMgr` ⇒ driver chỉ dùng RichEdit; EDIT/Notepad vẫn chỉ kiểm được bằng
`test-typing.ps1` trên x64.

**Giới hạn còn lại (ghi trung thực).** Đường phím từ bàn phím / `SendInput` tới thread trên ARM64 vẫn không kiểm
được trên CI (do Windows lo, cùng mã với x64). Ô CUAS (Notepad, WinForms) trên ARM64 chưa có bằng chứng gõ.
Phím chuyển Ctrl+Shift, Caps Lock, Enter/Tab/Home của `test-typing.ps1` chưa có trong driver.

## EN

**Problem.** The `windows-11-arm` runner routes neither focus nor `SendInput` keys to any window (E89, five rounds of
evidence), so `test-typing.ps1` skips all typing on ARM64. ARM-W5b only proved the TIP **loads** the right DLL per
architecture, not that it **types the right text** inside ARM64 / emulated x64 / x86 processes.

**How.** `tools/win/tsf-keystroke-drive.c` (C, SDK only):

1. Creates a window + RichEdit box (`RICHEDIT50W` + `SES_USECTF` — a real TSF text store, like WordPad).
2. `ITfInputProcessorProfileMgr::ActivateProfile(TextVN, vi-VN, TF_IPPMF_FORPROCESS)` — this process only, the
   session's keyboard choice is untouched; verified with `GetActiveProfile`.
3. Per key: `ITfKeystrokeMgr::TestKeyDown` → `KeyDown` (and `TestKeyUp` → `KeyUp`) — the same calls TSF makes for a
   real key, reaching the active TextVN TIP's key sink; the TIP composes into RichEdit through real edit sessions.
   Keys the TIP does not eat go to the box as ordinary key messages (space, raw letters).
4. Reads back with `WM_GETTEXT` and compares with the **shared** case list `tools/e2e/typing-cases.txt` (G22 — the
   same real-typing cases as macOS/Linux, confirmed by the engine oracle); waits up to 3 s because edit sessions are
   asynchronous.
5. Checks the TIP DLL in the process matches the architecture (as ARM-W5b): ARM64 ⇒ `textvn-tsf-arm64.dll`,
   emulated x64 ⇒ `textvn-tsf-x64.dll`, x86 ⇒ `textvn-tsf-x86.dll`.

Exit 0 = all cases right · 1 = environment error (COM/TSF/profile) · 2 = wrong DLL · 3 = a case failed.

**CI.** `ci-windows.yml`: the ARM64 job builds arm64 + x64 + x86 drivers (`/W4 /WX`) and sets `TEXTVN_TSF_DRIVERS`;
the `windows-package` job (windows-2022/2025) builds x64 + x86 as the **control** — real `SendInput` typing still
runs there, both paths must be green. `test-typing.ps1` runs the drivers right after starting the tray and
registering the profile, before the `SendInput` part (still skipped on ARM64 per E89).

**Measured on an x64 machine (2026-12-11, TextVN installed):** RichEdit x64 6/6, RichEdit x86 6/6
(`textvn-tsf-x86.dll`). The `EDIT` box (Notepad) via CUAS does **not** work through this path (6 cases came out
raw): CUAS handles keys in the IMM path of real key messages, not through `ITfKeystrokeMgr` ⇒ the driver uses
RichEdit only; EDIT/Notepad is still only checked by `test-typing.ps1` on x64.

**Remaining limits (stated plainly).** The path from keyboard / `SendInput` to the thread on ARM64 is still not
testable on CI (handled by Windows, same code as x64). CUAS boxes (Notepad, WinForms) on ARM64 have no typing
evidence yet. Ctrl+Shift toggle, Caps Lock, Enter/Tab/Home from `test-typing.ps1` are not in the driver.
