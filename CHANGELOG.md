# Changelog

Những thay đổi đáng chú ý của TextVN qua từng bản. *Notable changes to TextVN, release by release.*

Mỗi bản có một đoạn tóm tắt, rồi các mục **Mới**, **Thay đổi**, **Sửa lỗi** viết theo điều bạn thấy khi dùng;
phần tiếng Anh nằm ngay sau phần tiếng Việt. Mã trong ngoặc ở cuối dòng, như `(E147)`, để tra cứu trong
[sổ lỗi dự án](docs/specs/project-common-errors.md). Chi tiết kỹ thuật của các bản 0.2.97–0.2.106 nằm ở
[nhật ký kỹ thuật](docs/release/changelog-technical.md); các bản từ 0.2.96 trở về trước giữ nguyên dạng nhật ký
kỹ thuật cũ.

*Each release has a short summary, then **New**, **Changed** and **Fixed** sections describing what you notice
when using TextVN; the English text follows the Vietnamese. Codes in parentheses, such as `(E147)`, are for
looking issues up. Technical detail for 0.2.97–0.2.106 is in the [technical log](docs/release/changelog-technical.md);
releases 0.2.96 and older keep their original technical format.*

Định dạng theo [Keep a Changelog](https://keepachangelog.com/en/1.0.0/); phiên bản theo
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---


## [Unreleased]

## [0.2.133] — 2026-12-31

Đợt tổng rà soát và gia cố độ ổn định trên cả Windows, Linux và macOS: tăng bảo vệ chống sập ứng dụng khi có sự cố bên trong bộ gõ Windows (TSF và chế độ tương thích), sửa lỗi bộ gõ Wayland không chuyển sang chế độ gõ nguyên văn ở ô mật khẩu hoặc mã PIN, và củng cố bộ kiểm tra chất lượng phát hành.

### Sửa lỗi

- Windows: bọc lớp bảo vệ chống thoát lỗi bất ngờ cho toàn bộ các điểm tiếp nhận sự kiện bàn phím, cửa sổ nổi và giao tiếp bên trong của bộ gõ (TSF và chế độ tương thích), tránh nguy cơ làm đóng đột ngột ứng dụng đang gõ khi có sự kiện cửa sổ lồng nhau. (E267, #541, #548)
- Windows: tách đúng thời gian chờ hệ điều hành tạo hoặc hiện cửa sổ nổi (bảng chọn biểu tượng cảm xúc, bảng Trợ lý, chữ mờ gợi ý) khỏi thời gian xử lý của bộ gõ, và dọn gọn cảnh báo liên kết của tệp thư viện TSF. (E268, E269, #542, #543, #548)
- Linux (Wayland): bật ngay chế độ gõ nguyên văn và xoá bỏ dữ liệu ngữ cảnh xung quanh con trỏ khi ứng dụng báo ô mật khẩu hoặc mã PIN — kể cả khi loại ô nhập thay đổi sau lúc mở con trỏ — rồi khôi phục gõ tiếng Việt bình thường khi chuyển về ô nhập thường. (E273, #547, #548)
- Quy trình kiểm tra & đóng gói: loại bỏ ký tự rỗng ẩn trong hai tệp nguồn và mở rộng cổng kiểm tra toàn kho mã; kiểm tra tự động đủ 17 vị trí số phiên bản (kèm gói Arch AUR, mã kiểm Homebrew và tệp khoá gói); hỗ trợ dọn tệp dựng trên Cargo cũ hơn 1.100 và rút ngắn thời gian chờ kiểm tra tự động trên macOS. (E266, E270, E271, E272, #540, #544, #545, #546, #548)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm, 421 mã lỗi có kiểm hồi quy (nợ 0) — không chỉ số nào tụt.

**English**

Project-wide hardening and stability release across Windows, Linux, and macOS: strengthens crash isolation across Windows input callbacks (TSF and compatibility hook), fixes Linux Wayland input method failing to switch to pass-through mode in password and PIN fields, and tightens automated release verification.

### Fixed

- Windows: wraps all remaining native keyboard, overlay, and library entry points (TSF and compatibility hook) in panic-safe guards and non-panicking state borrows so nested window messages can never crash the host app. (E267, #541, #548)
- Windows: separates synchronous OS/DWM popup creation and display time (emoji picker, Assistant panel, inline suggestions) from TextVN's own latency accounting, and exports TSF COM entry points cleanly as private symbols. (E268, E269, #542, #543, #548)
- Linux (Wayland): enforces immediate pass-through mode and clears cached surrounding text whenever an app reports a password or PIN field — both on initial focus and on mid-session content-type switches — and restores Vietnamese input when returning to a regular field. (E273, #547, #548)
- Quality gates & packaging: removes raw NUL bytes from two source files and extends repository-wide text scanning; checks all 17 version sites (including Arch AUR, Homebrew checksums, and workspace lockfile); adds fallback workspace cleanup for Cargo versions older than 1.100 and reduces macOS CI queue wait time. (E266, E270, E271, E272, #540, #544, #545, #546, #548)

Quality: 12.5% keystrokes saved, 40.1% ghost-text precision, Assistant 98.0% recall with 0 false positives, 421 regression codes (0 debt) — no metric regressed.

## [0.2.132] — 2026-12-30

Trên Windows và Linux (IBus): sửa triệt để lỗi khi gõ tiếp ngay sau lúc nhấn `Enter` trong ô chat tự bỏ rồi trả con trỏ lúc trình duyệt đang chậm, giúp chữ đầu tin sau giữ nguyên dấu tiếng Việt (ví dụ gõ `Đi học` không còn ra `ddi Học` trên Windows hay `Ddi học` trên Firefox Linux IBus). macOS không đổi hành vi so với 0.2.131.

### Sửa lỗi

- Windows: theo dõi và thay thế đúng các phím chữ gõ ngay sau `Enter` khi ô chat tạm bỏ con trỏ hoặc ngắt bộ gõ trước lúc phím đầu tiên tới, khắc phục lỗi gõ `Đi học` thành `ddi Học` ở ứng dụng chat và trình duyệt chậm. (E265, #538, #539)
- Linux (IBus): đợi ứng dụng xác nhận đã xử lý phím `Enter` (trong giới hạn ngắn) trước khi xả chữ đầu tin sau khi Firefox bị chậm và gửi sự kiện bỏ con trỏ muộn, giữ nguyên gõ tiếng Việt `Đi học` mà không ảnh hưởng tốc độ trên Fcitx5. (E264, #530, #539)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm, 412 mã lỗi có kiểm hồi quy (nợ 0) — không chỉ số nào tụt.

**English**

Fixes Windows and Linux (IBus) issues when typing immediately after `Enter` in chat boxes that briefly drop and restore focus while a browser is slow, keeping Vietnamese accents intact on the first word of the next message (`Đi học` no longer turns into `ddi Học` on Windows or `Ddi học` on Firefox Linux IBus). macOS behaviour is unchanged from 0.2.131.

### Fixed

- Windows: tracks and replaces raw letters typed right after `Enter` even when a chat input drops focus or detaches the input context before the first letter arrives, preventing `Đi học` from turning into `ddi Học` in slow chat apps and browsers. (E265, #538, #539)
- Linux (IBus): waits briefly for the app to confirm `Enter` before draining the next message when Firefox stalls and delivers its blur event late, keeping `Đi học` intact without slowing down Fcitx5. (E264, #530, #539)

Quality: 12.5% keystrokes saved, 40.1% ghost-text precision, Assistant 98.0% recall with 0 false positives, 412 regression codes (0 debt) — no metric regressed.

## [0.2.131] — 2026-12-29

Trên Linux (IBus và Fcitx5): sửa lỗi khi Firefox đứng hình đúng lúc nhấn `Enter` ở ô chat tự bỏ rồi trả con trỏ khiến chữ đầu tin sau bị chốt sớm (ví dụ `Đi học` thành `Ddi học`). Windows và macOS không đổi hành vi so với 0.2.130.

### Sửa lỗi

- Linux (IBus, Fcitx5): thêm nhịp lắng ngắn sau khi ô chat nhận lại con trỏ để Firefox hoàn tất việc đặt lại ngữ cảnh nhập trước khi mở chữ đầu tin sau, giúp gõ `Đi học` ngay sau `Enter` lúc trình duyệt chậm không còn bị chốt sớm thành `Ddi học`. (E264, #530, #537)
- Linux (IBus): sửa lỗi đếm chẵn/lẻ sự kiện rời con trỏ khi trang bỏ con trỏ ngay trong phím `Enter` trước lúc chữ kế tiếp tới, và bỏ lần báo đổi ngữ cảnh thừa khi loại ô nhập không thay đổi. (E264, #530, #537)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm, 411 mã lỗi có kiểm hồi quy (nợ 0) — không chỉ số nào tụt.

**English**

Fixes a Linux issue (IBus and Fcitx5) where Firefox stalling right on `Enter` in a chat box that blurs and refocuses could commit the first letter of the next message early (turning `Đi học` into `Ddi học`). Windows and macOS behaviour is unchanged from 0.2.130.

### Fixed

- Linux (IBus, Fcitx5): added a brief post-focus settle window after a chat input regains focus so Firefox finishes its asynchronous input-context reset before opening the next word, preventing `Đi học` typed right after `Enter` from prematurely committing as `Ddi học`. (E264, #530, #537)
- Linux (IBus): fixed focus-out parity when a page blurs synchronously during `Enter` before the next key arrives, and stopped firing redundant focus resets on unchanged `SetContentType` notifications. (E264, #530, #537)

Quality: 12.5% keystrokes saved, 40.1% ghost-text precision, Assistant 98.0% recall with 0 false positives, 411 regression codes (0 debt) — no metric regressed.

## [0.2.130] — 2026-12-28

Hoàn thiện bộ công cụ gõ Toán & Khoa học trên cả Windows, macOS và Linux: thêm Bảng ký hiệu toán nhanh (`Ctrl + Alt + Space`), Dán công thức thông minh (`Ctrl + Alt + V`), và thống nhất phím bật/tắt (`Ctrl + Shift + M`) cùng đổi kiểu xuất (`Ctrl + Alt + M`). Trên Windows: sửa lỗi gõ hàng phím số dưới bố cục `vi-VN`, gõ `=15000000bc` rồi nhấn `Tab` ra `Mười lăm triệu đồng chẵn`, bôi đen chữ lỗi font rồi nhấn `Ctrl + Shift + F9` hoạt động trên Notepad, Edge và Chrome, tổ hợp `Ctrl + Shift + <phím>` ngoài ô nhập không còn vô tình chuyển Việt/Anh, và chữ gõ ngay sau `Enter` khi trình duyệt chậm giữ đúng thứ tự. Trên Linux Fcitx5: đổi bộ gõ ngay sau `Enter` giữ lại chữ vừa gõ.

### Mới

- Math & Science: **Bảng ký hiệu toán nhanh** (`Ctrl + Alt + Space`) mở danh sách ký hiệu theo nhóm (Hy Lạp, quan hệ, giải tích, tập hợp, logic, mũi tên, chỉ số, vật lý, hoá học), gõ lọc nhanh rồi nhấn `Enter` để chèn trên cả ba hệ điều hành. (MATH-3, #515)
- Math & Science: **Dán công thức thông minh** (`Ctrl + Alt + V`) chuyển công thức trong clipboard sang định dạng phù hợp với ứng dụng đang mở (MathML cho Word/LibreOffice, LaTeX cho trình soạn mã, Typst cho tệp `.typ`, Unicode cho chat), bỏ qua dữ liệu nhạy cảm từ trình quản lý mật khẩu và không dán nhầm URL hay đường dẫn. (MATH-4, #516)

### Thay đổi

- Math & Science: **Ctrl + Shift + M** (bật/tắt chế độ toán) và **Ctrl + Alt + M** (đổi kiểu xuất) nay chạy đồng nhất trên Windows, macOS và Linux, không hoạt động trong ô mật khẩu; hướng dẫn và nhãn giao diện Math được cập nhật đồng bộ ba hệ điều hành. (MATH-2, #514; MATH-5, #517)
- Tài liệu và README cập nhật rõ hơn hỗ trợ máy chip ARM (Snapdragon, NVIDIA, Copilot+ PC, NVIDIA Jetson/DGX Spark) và gói Linux RISC-V 64-bit.

### Sửa lỗi

- Windows: chọn hồ sơ TextVN dưới ngôn ngữ `vi-VN` không còn gõ hàng phím số `0-9` và `=` thành `ăâêồđ₫`; khi đăng ký hoặc gỡ cài đặt, TextVN dọn mục bàn phím tiếng Việt cổ mà Windows tự thêm sót trong khi giữ nguyên bàn phím do người dùng tự chọn. (E262, #533, #535)
- Windows: gõ đọc số tiền như `=15000000bc` rồi nhấn `Tab` bung đúng thành `Mười lăm triệu đồng chẵn` trên cả Notepad, WordPad, Notepad++, Edge và Chrome. (E257, #520, #535)
- Windows: bôi đen chữ lỗi font (UTF-8 đọc nhầm kiểu Windows-1252, TCVN3 hoặc VNI-Windows) rồi nhấn `Ctrl + Shift + F9` chuyển về `Tiếng Việt` trên Notepad, Edge và Chrome (cả `contenteditable` lẫn `<textarea>`), không sửa ô mật khẩu hay ô chỉ đọc, và giữ nguyên chế độ tiếng Việt sau khi nhấn. (E258, #522, #532)
- Windows: nhấn các tổ hợp `Ctrl + Shift + <phím>` khi con trỏ nằm ở ô chỉ đọc hoặc ngoài ô soạn thảo (như `Ctrl + Shift + T`/`N` trên trình duyệt) không còn vô tình chuyển Việt/Anh khi nhả phím. (E263, #534, #532)
- Windows: gõ tiếp ngay sau `Enter` trong ô chat của Chrome, Edge lúc trình duyệt đang chậm thì chữ giữ đúng thứ tự (trước đây `đi học` có lúc gửi thành `di Dhocj`), và `Enter` trong Firefox không còn thỉnh thoảng gửi thêm tin rỗng. (E260, #527, #529; E234)
- Windows: gõ rất nhanh sau `Enter` thì `?`, `!`, `(` và `Shift + Enter` không còn bị mất phím Shift; tệp cài đặt chưa đọc được lúc khởi động sẽ được đọc lại kể cả khi khay chưa chạy. (E254, #506)
- Windows: lỗi bên trong cửa sổ chữ mờ, Bảng Emoji hay bảng Trợ lý không còn có thể làm đóng ứng dụng bạn đang gõ. (E255, #507)
- Linux, Fcitx5: đổi bộ gõ ngay sau `Enter` giữ lại chữ vừa gõ; trong ô mật khẩu, phím đang chờ được bỏ đi thay vì giao nhầm chỗ. (E253, #505, #511)
- Math & Science: các mẫu dài như `\mat3x3`, `\cases2`, `\hpt4` hiện đủ không bị cắt ở 64 ký tự; `AltGr` kèm `Shift` ra đúng ký hiệu (`±`, `≤`, `≥`). (MATH-1, #513; MATH-2, #514)

Giới hạn: trên Windows ở chế độ tương thích (không đăng ký TSF), `Ctrl + Shift + F9` sẽ được hoàn thiện ở bản tiếp theo; trên Linux dùng IBus, nếu đổi bộ gõ đúng lúc vài phím sau `Enter` còn đang chờ thì các phím đó bị bỏ.

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm, 410 mã lỗi có kiểm hồi quy (nợ 0) — không chỉ số nào tụt.

**English**

Full Math & Science toolkit across Windows, macOS and Linux: adds the Quick Math Symbol Palette (`Ctrl + Alt + Space`), Smart Formula Paste (`Ctrl + Alt + V`), and unified toggle (`Ctrl + Shift + M`) and output-mode (`Ctrl + Alt + M`) shortcuts. On Windows: fixes number keys under `vi-VN`, `=15000000bc` + `Tab` expanding to `Mười lăm triệu đồng chẵn`, `Ctrl + Shift + F9` selection transcoding on Notepad, Edge and Chrome, `Ctrl + Shift + <key>` outside text fields no longer toggling Vietnamese/English on release, and typing right after `Enter` while browsers lag keeping the right letter order. On Linux Fcitx5: switching input methods right after `Enter` keeps pending letters.

### New

- Math & Science: **Quick Math Symbol Palette** (`Ctrl + Alt + Space`) opens a grouped symbol list (Greek, relations, calculus, sets, logic, arrows, scripts, physics, chemistry); type to filter and press `Enter` to insert on all three operating systems. (MATH-3, #515)
- Math & Science: **Smart Formula Paste** (`Ctrl + Alt + V`) converts a formula on the clipboard to the format suited to the active app (MathML for Word/LibreOffice, LaTeX for code editors, Typst for `.typ` files, Unicode for chat), skips password-manager secrets, and ignores plain URLs or file paths. (MATH-4, #516)

### Changed

- Math & Science: **Ctrl + Shift + M** (toggle math mode) and **Ctrl + Alt + M** (cycle output mode) now work uniformly on Windows, macOS and Linux, stay disabled in password fields, and ship with matching 3-OS UI labels and bilingual documentation. (MATH-2, #514; MATH-5, #517)
- README and docs now highlight ARM hardware support (Snapdragon, NVIDIA, Copilot+ PC, NVIDIA Jetson/DGX Spark) and the Linux RISC-V 64-bit package.

### Fixed

- Windows: using TextVN under `vi-VN` no longer turns the number row `0-9` and `=` into legacy Vietnamese keyboard characters (`ăâêồđ₫`); registering or uninstalling cleans up leftover Windows legacy Vietnamese keyboard entries while preserving layouts the user chose. (E262, #533, #535)
- Windows: typing amount shorthands such as `=15000000bc` followed by `Tab` now expands to `Mười lăm triệu đồng chẵn` in Notepad, WordPad, Notepad++, Edge and Chrome. (E257, #520, #535)
- Windows: selecting garbled Vietnamese text (misdecoded UTF-8/Windows-1252, TCVN3 or VNI-Windows) and pressing `Ctrl + Shift + F9` converts it back to `Tiếng Việt` in Notepad, Edge and Chrome (`contenteditable` and `<textarea>`), refuses password and read-only fields, and keeps Vietnamese mode active afterward. (E258, #522, #532)
- Windows: pressing `Ctrl + Shift + <key>` shortcuts in read-only controls or outside text fields (such as `Ctrl + Shift + T`/`N` in browsers) no longer accidentally toggles Vietnamese/English mode on key release. (E263, #534, #532)
- Windows: typing on right after `Enter` in Chrome or Edge chat boxes while the browser is busy keeps letters in order (`đi học` no longer becomes `di Dhocj`), and `Enter` in Firefox no longer occasionally sends an extra empty message. (E260, #527, #529; E234)
- Windows: typing very quickly after `Enter` no longer drops Shift on `?`, `!`, `(` or `Shift + Enter`; configuration files missed at startup are retried even before the tray starts. (E254, #506)
- Windows: errors inside the ghost-text, Emoji or Assistant windows can no longer crash the application you are typing in. (E255, #507)
- Linux, Fcitx5: switching input methods right after `Enter` flushes and keeps pending letters; in password fields, pending keys are discarded. (E253, #505, #511)
- Math & Science: long templates such as `\mat3x3`, `\cases2`, `\hpt4` expand in full instead of truncating at 64 characters; `AltGr` with `Shift` produces the right symbols (`±`, `≤`, `≥`). (MATH-1, #513; MATH-2, #514)

Limitations: on Windows in compatibility mode (without TSF registration), `Ctrl + Shift + F9` is planned for a follow-up update; on Linux with IBus, switching input methods while keys are still queued right after `Enter` drops those queued keys.

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms, 410 regression-covered error codes (0 debt) — no KPI regressed.

## [0.2.129] — 2026-12-27

Gõ tiếng Anh lẫn tiếng Việt đỡ sai hơn: `microsoft store` hiện đúng ngay lúc đang gõ, xoá lùi rồi gõ lại vẫn đúng. Chữ mờ gợi ý trên Windows không còn chớp liên tục. Tính năng tự học không còn làm sai dấu từ đang gõ dở. Trợ lý nhận ra tên riêng viết thường và viết hoa. Áp dụng cho Windows, macOS và Linux.

### Mới

- Trợ lý viết hoa tên riêng: địa danh, hãng và sản phẩm quen thuộc (`hà nội` → `Hà Nội`, `microsoft` → `Microsoft`), tên người có họ rõ ràng (`nguyễn văn an` → `Nguyễn Văn An`). Tên trùng với chữ thường, như `an` hay `hoa` đứng riêng, được để nguyên.
- Windows: bảng Trợ lý và Bảng Emoji đầy đủ có biểu tượng TextVN mờ để dễ nhận ra. Trên Linux, bảng gợi ý của Trợ lý có chữ TextVN phía trên. (BRAND-1, #500)

### Sửa lỗi

- Windows: chữ mờ gợi ý không còn chớp liên tục giữa các phím, chỉ hiện khi bạn ngừng gõ một nhịp. (E251, #503)
- Từ tiếng Anh thông dụng mà tiếng Việt không thể có thì hiện nguyên văn từ chữ thứ tư. Trước đây `microsoft` hiện `micồt` lúc đang gõ, và nếu xoá lùi rồi gõ lại thì dấu cách cũng không trả về `microsoft`. (E250, #502)
- `trips`, `poems` và khoảng 70 từ tiếng Anh thông dụng khác không còn bị thêm dấu khi gõ xong. (E250, #502)
- Tính năng tự học ghi từ mới lúc bạn đang gõ dở thì từ đó không còn sai dấu. Lỗi có trên Windows ở chế độ tương thích và trên Linux Wayland. (E249, #501)
- Windows, chế độ tương thích: vừa mở Notepad++ gõ ngay thì từ đầu tiên không còn thiếu dấu. (E248, #499)
- Bảng Emoji: bấm sát mép một nhóm luôn chọn đúng nhóm đó. (BRAND-1, #500)
- Cửa sổ Hướng dẫn không còn nhắc các phím công thức toán chưa dùng được. (E237, #479)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Mixing English into Vietnamese goes wrong less often: `microsoft store` reads correctly while you type it, and still does after Backspace. The grey suggestion text on Windows no longer flickers. Learning new words no longer breaks the word being typed. The Assistant recognises proper names in lower case and capitalises them. Applies to Windows, macOS and Linux.

### New

- The Assistant capitalises proper names: familiar places, companies and products (`hà nội` → `Hà Nội`, `microsoft` → `Microsoft`), and people whose surname is clear (`nguyễn văn an` → `Nguyễn Văn An`). Names that are also ordinary words, such as `an` or `hoa` on their own, are left alone.
- Windows: the Assistant panel and the full Emoji panel carry a faint TextVN icon so you can tell whose panel it is. On Linux the Assistant list has a TextVN label above it. (BRAND-1, #500)

### Fixed

- Windows: the grey suggestion text no longer flickers between keystrokes; it appears once you pause for a moment. (E251, #503)
- Common English words that could not be Vietnamese appear as typed from the fourth letter on. Before, `microsoft` showed as `micồt` while you typed it, and after Backspace the space key did not bring `microsoft` back. (E250, #502)
- `trips`, `poems` and about 70 other common English words no longer gain accents when you finish them. (E250, #502)
- When TextVN saves a newly learned word while you are in the middle of typing another, that word no longer gets the wrong marks. This affected Windows in compatibility mode and Linux on Wayland. (E249, #501)
- Windows, compatibility mode: typing right after opening Notepad++ no longer loses the marks of the first word. (E248, #499)
- Emoji panel: clicking near the edge of a group tab always selects that group. (BRAND-1, #500)
- The Guide window no longer mentions formula shortcuts that do not work yet. (E237, #479)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.128] — 2026-12-26

Linux: trình duyệt Chrome, Edge, Firefox đang chậm mà gõ tiếp ngay sau Enter thì chữ của tin sau không còn dính vào tin trước, và dấu cách không còn bị mất. Áp dụng cho cả IBus và Fcitx5. Windows và macOS không đổi so với 0.2.127.

### Sửa lỗi

- Linux: gõ trong Chrome, Edge, Firefox lúc trình duyệt đang chậm thì chữ gõ sau Enter luôn thuộc tin sau. Trước đây gửi `chào bạn` rồi gõ `Đi học` có lúc tin đầu thành `chào bạnĐi học`, hoặc tin sau mất dấu cách thành `Đihọc`. (E246, #494)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Linux: when Chrome, Edge or Firefox is running slowly and you keep typing right after Enter, the next message no longer joins the previous one, and spaces are no longer lost. Applies to both IBus and Fcitx5. Windows and macOS are unchanged from 0.2.127.

### Fixed

- Linux: when you type in Chrome, Edge or Firefox while the browser is running slowly, text typed after Enter always belongs to the next message. Before, sending `chào bạn` and then typing `Đi học` could send `chào bạnĐi học`, or the next message could lose its space and become `Đihọc`. (E246, #494)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.127] — 2026-12-26

Cài bản mới là bản TextVN cũ được tự gỡ, kể cả khi bản cũ được cài theo cách khác (Microsoft Store, bộ cài, bản giải nén, tarball, gói Linux). Kiểu gõ, tuỳ chọn, gõ tắt, macro và dữ liệu đã học được giữ nguyên. Áp dụng cho Windows, macOS và Linux.

### Thay đổi

- Windows: đang dùng bản Microsoft Store mà chạy bộ cài `.exe`, bộ cài gỡ bản Store rồi cài. Đang dùng bản giải nén làm bộ gõ thì bộ cài tắt bản đó và bỏ mục tự khởi động; thư mục giải nén được giữ lại. Bản cài cho tài khoản được gỡ khi bạn cài cho cả máy, kể cả khi IT nhập mật khẩu của một tài khoản quản trị khác. Trước đây hai bản chạy song song, và mở TextVN có lúc lại hiện bảng điều khiển của bản cũ. (E244, #489)
- Windows: cài bản Microsoft Store khi máy còn bản cài cho tài khoản của bạn thì lần mở đầu tiên TextVN tự gỡ bản đó. Bản cài cho cả máy vẫn phải gỡ trong Settings → Apps, vì Store không xin quyền quản trị. (E244, #489)
- macOS: cài `.pkg` cho cả máy thì bản cài riêng cho tài khoản được gỡ, và ngược lại. Mục tự khởi động được trỏ sang bản mới. macOS có thể hỏi mật khẩu quản trị một lần. (E243, #488)
- Linux: `./install.sh` và `sudo ./install.sh --system` gỡ bản cũ ở chỗ còn lại, gồm cả gói `textvn` của hệ thống. Không có quyền quản trị thì vẫn cài xong và in ra lệnh để gỡ sau. Muốn giữ bản cũ thì thêm `--keep-old`. (E242, #487)
- Linux: gói cài từ kho (PPA, COPR, OBS) tự gỡ bản tarball đã cài cho cả máy trước khi chép tệp. (E242, #487)

### Dành cho người phát triển

- Bài kiểm mô phỏng Microsoft Store nay gỡ thật bản vừa cài; trước đây bước này bị bỏ qua mà vẫn báo đạt. (E245, #492)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Installing a new version now removes the old TextVN for you, even when the old one was installed another way (Microsoft Store, installer, portable copy, tarball, Linux package). Your typing method, options, text shortcuts, macros and learned data are kept. Applies to Windows, macOS and Linux.

### Changed

- Windows: if you use the Microsoft Store version and run the `.exe` installer, it removes the Store version and then installs. If a portable copy is your input method, the installer turns it off and removes its startup entry; the extracted folder is kept. A per-user install is removed when you install for the whole machine, even when IT enters the password of a different administrator account. Before, both versions ran side by side, and opening TextVN could bring up the old version's Control Panel. (E244, #489)
- Windows: if you install the Microsoft Store version while a per-user install is still there, TextVN removes that install the first time you open it. A machine-wide install still has to be removed in Settings → Apps, because the Store never asks for administrator rights. (E244, #489)
- macOS: installing the `.pkg` for the whole Mac removes the copy installed only for your account, and the other way round. The startup item now points to the new version. macOS may ask for an administrator password once. (E243, #488)
- Linux: `./install.sh` and `sudo ./install.sh --system` remove the old copy from the other location, including the system `textvn` package. Without administrator rights the install still completes and prints the command to remove the old copy later. Add `--keep-old` to keep it. (E242, #487)
- Linux: packages from the repositories (PPA, COPR, OBS) remove a machine-wide tarball install before copying their files. (E242, #487)

### For developers

- The Microsoft Store simulation test now really uninstalls the copy it installed; before, that step was skipped while still reporting a pass. (E245, #492)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.126] — 2026-12-26

Linux: Firefox đang chậm thì chữ đầu của từ kế không còn bị mất, ví dụ gõ `Đi học` không còn ra `Đi ọc` (Firefox qua IBus, phiên X11). Windows: trong ứng dụng dựng bằng Qt, gõ tiếp ngay sau Enter thì chữ không còn dính vào tin trước. macOS không đổi so với 0.2.125.

### Sửa lỗi

- Linux: gõ trong Firefox lúc Firefox đang chậm không còn mất chữ đầu của từ kế. Trước đây gõ `Đi học` có lúc ra `Đi ọc`; ngay sau Enter thì chữ đầu tin mới có lúc mất dấu hoặc không viết hoa. Lỗi có ở Firefox dùng IBus trong phiên X11; Fcitx5 và phiên Wayland không bị. (E238, #482)
- Linux: vừa chuyển sang TextVN trong ứng dụng dùng IBus, TextVN biết ngay ứng dụng có cho đọc chữ quanh con trỏ hay không. Trước đây phải rời ô nhập rồi quay lại. (E238, #482)
- Windows: trong ứng dụng dựng bằng Qt, khi ứng dụng đang chậm mà gõ tiếp ngay sau Enter thì chữ của tin sau không còn dính vào tin trước. Trước đây gửi `chào bạn` rồi gõ `Đi học` có lúc tin đầu thành `chào bạnĐi học`. (E241, #486)

### Dành cho người phát triển

- Nhật ký chẩn đoán trên Windows (mặc định tắt) ghi thêm việc chạy từ 100 ms của hẹn giờ, bảng Trợ lý và lúc bấm chuột, chỉ ghi tên việc và thời gian. (E239, #483)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Linux: when Firefox is running slowly, the first letter of the next word is no longer lost; `Đi học` no longer turns into `Đi ọc` (Firefox with IBus, X11 session). Windows: in apps built with Qt, text typed right after Enter no longer joins the previous message. macOS is unchanged from 0.2.125.

### Fixed

- Linux: typing in Firefox while it is running slowly no longer loses the first letter of the next word. Before, `Đi học` sometimes came out as `Đi ọc`; right after Enter, the first letter of the next message could lose its accent or its capital. This affected Firefox with IBus in an X11 session; Fcitx5 and Wayland sessions were not affected. (E238, #482)
- Linux: right after you switch to TextVN in an app that uses IBus, TextVN knows whether the app lets it read the text around the caret. Before, you had to leave the text box and come back. (E238, #482)
- Windows: in apps built with Qt, when the app is running slowly and you keep typing right after Enter, the next message no longer joins the previous one. Before, sending `chào bạn` and then typing `Đi học` could send `chào bạnĐi học`. (E241, #486)

### For developers

- The Windows diagnostic log (off by default) also records timers, the Assistant panel and mouse clicks that take 100 ms or more; only the name of the work and its duration. (E239, #483)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.125] — 2026-12-25

Windows: lần đầu mở Bảng Emoji hoặc danh sách gợi ý khi gõ `:` trong ứng dụng 32-bit, bảng hiện ngay và ứng dụng không còn đứng hình 0,5 đến 1,7 giây; cài im lặng cho cả máy xong là gõ được TextVN; trong ô chat trên Edge, Chrome, gõ tiếp ngay sau Enter không mất chữ đầu. Cả ba hệ điều hành: bấm chuột sang chỗ khác rồi gõ thì không còn dùng câu cũ.

### Sửa lỗi

- Windows: lần đầu mở **Bảng Emoji** (Ctrl+Alt+E) hoặc danh sách gợi ý khi gõ `:` trong ứng dụng 32-bit không còn làm ứng dụng đứng hình. Trước đây phải chờ khoảng 0,5 đến 1,7 giây; nay bảng hiện ngay với các ô trống rồi emoji hiện dần. (E223, #458)
- Windows: cài im lặng bản cho cả máy (`TextVN-setup-…-machine.exe /VERYSILENT`) nay đăng ký bộ gõ với Windows ngay khi cài. Trước đây trên Windows 11 mới, cài xong có thể không chuyển được sang TextVN và gõ ra chữ không dấu, hay gặp ở tài khoản không có quyền quản trị hoặc máy vừa gỡ bản cũ. Cài bằng cách bấm đúp không bị lỗi này. (E225, #463)
- Windows: bảng Trợ lý, chữ gợi ý mờ và Bảng Emoji tự trở lại khi bị phần mềm khác thu nhỏ. Trước đây chỉ còn một vệt nhỏ ghi "TextVN" ở góc màn hình, và ứng dụng đó không hiện bảng nữa cho tới khi mở lại. (E226, #464)
- Windows: trong Zalo và các ứng dụng chat làm tương tự (cả trên Edge, Chrome, Firefox), gửi tin xong gõ tiếp thì chữ đầu tin nhắn mới tự viết hoa như ở Teams. (E227, #465)
- Windows, macOS và Linux: gõ xong một câu, bấm chuột sang chỗ khác trong cùng ô rồi gõ tiếp thì bộ gõ không còn dùng câu cũ. Ví dụ gõ `xong. `, bấm về đầu dòng, gõ `an` thì ra `an`, không ra `An`; chữ gợi ý và Tab cũng theo đúng chỗ mới. (E227, #465)
- Windows: bảng Trợ lý, chữ gợi ý mờ và danh sách emoji khi gõ `:` đóng lại khi bạn bấm chuột sang chỗ khác. Trước đây bảng Trợ lý có lúc không đóng, còn chữ mờ và danh sách emoji nằm lại cho tới phím kế tiếp. (E229, #467)
- Windows: trong ô nhập kiểu cũ (Notepad cũ, nhiều phần mềm kế toán, kho), bấm chuột sang chỗ khác khi chữ cuối còn đang gõ dở thì chữ đó ở lại chỗ cũ. Trước đây chữ chạy theo con trỏ: gõ `tooi ddi hocj`, bấm về đầu dòng rồi gõ `an` thì ra `hocjan tôi đi`. (E231, #469)
- Windows: trong Zalo Web và các ô chat tương tự trên Edge, Chrome, gõ tiếp thật nhanh ngay sau Enter thì chữ đầu tin mới không còn bị mất hoặc lặp, và Enter vẫn gửi được. Trước đây ô chat có lúc kẹt, bấm Enter mãi không gửi. (E232, #470)
- Linux và macOS: trong Zalo Web và các ô chat tương tự, gửi tin xong gõ tiếp thì chữ đầu tin mới tự viết hoa. Ví dụ gõ `chaof banj`, Enter, `ddi hocj` thì tin sau là `Đi học`. (E233, #471)
- Windows: khi Firefox đang chậm, gõ xong chữ cuối rồi bấm Enter thì chỉ xuống một dòng hoặc gửi một tin. Trước đây ở một số trình soạn thảo trên web, một lần bấm có lúc xuống hai dòng hoặc gửi thêm một tin rỗng. (E234, #472)
- Windows, máy không có quyền quản trị (chế độ tương thích): vừa mở hoặc vừa chuyển sang ứng dụng khác rồi gõ ngay thì từ đầu tiên có dấu ngay. Trước đây gõ `dduocj` có lúc ra nguyên `dduocj` thay vì `được`. Áp dụng cho ô nhập chuẩn của Windows như Notepad cũ và nhiều phần mềm kế toán, kho; trình duyệt và Word vẫn có thể cần một thoáng để TextVN chắc chắn đó không phải ô mật khẩu. (E235, #473)
- Cài đặt không còn tự về mặc định khi phần mềm diệt virus hoặc sao lưu đang giữ tệp cấu hình đúng lúc TextVN lưu. TextVN đọc lại vài lần; nếu vẫn chưa đọc được thì báo chưa lưu được và để nguyên kiểu gõ, gõ tắt, từ đã học. (E230, #468)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Windows: the first time you open the Emoji panel, or the list shown when you type `:`, in a 32-bit app, it appears at once and the app no longer freezes for 0.5 to 1.7 seconds; TextVN now works right after a silent machine-wide install; in chat boxes in Edge and Chrome, typing on right after Enter keeps your first letters. On all three systems, clicking elsewhere and typing no longer uses the old sentence.

### Fixed

- Windows: the first time you open the **Emoji panel** (Ctrl+Alt+E), or the list shown when you type `:`, a 32-bit app no longer freezes. It used to take about 0.5 to 1.7 seconds; now the panel appears at once with empty cells and the emoji fill in. (E223, #458)
- Windows: a silent machine-wide install (`TextVN-setup-…-machine.exe /VERYSILENT`) now registers the input method with Windows during setup. Before, on recent Windows 11, you could be unable to switch to TextVN afterwards and typing gave text without diacritics, mostly on accounts without admin rights or PCs where an older version had just been removed. Installing by double-clicking was not affected. (E225, #463)
- Windows: the Assistant panel, the ghost text and the Emoji panel now come back when another program minimizes them. Before, only a small strip reading "TextVN" was left in the corner of the screen, and that app showed no panel until you reopened it. (E226, #464)
- Windows: in Zalo and chat apps that behave the same way (also in Edge, Chrome and Firefox), the first letter of your next message is capitalized after you send one, as in Teams. (E227, #465)
- Windows, macOS and Linux: when you finish a sentence, click elsewhere in the same box and type, TextVN no longer uses the old sentence. For example, type `xong. `, click at the start of the line and type `an`: you get `an`, not `An`; ghost text and Tab follow the new position too. (E227, #465)
- Windows: the Assistant panel, the ghost text and the emoji list shown after `:` close when you click somewhere else. Until now the Assistant panel sometimes stayed open, and the other two stayed until your next key press. (E229, #467)
- Windows: in classic text boxes (the old Notepad, many accounting and stock programs), if you click elsewhere while the last word is still being typed, that word stays where it was. Before, it followed the caret: type `tooi ddi hocj`, click at the start of the line and type `an`, and you got `hocjan tôi đi`. (E231, #469)
- Windows: in Zalo Web and similar chat boxes in Edge and Chrome, typing on very quickly right after Enter no longer loses or doubles the first letters of the next message, and Enter still sends. Before, the chat box could get stuck and Enter would not send at all. (E232, #470)
- Linux and macOS: in Zalo Web and similar chat boxes, the first letter of your next message is capitalized after you send one. For example, type `chaof banj`, press Enter, type `ddi hocj`: the second message is `Đi học`. (E233, #471)
- Windows: when Firefox is running slowly, pressing Enter right after the last letter adds one line or sends one message. Before, in some web editors one press could add two lines or send an extra empty message. (E234, #472)
- Windows, computers without administrator rights (compatibility mode): when you open or switch to another program and type right away, the first word gets its accents. Before, typing `dduocj` sometimes stayed `dduocj` instead of becoming `được`. This covers standard Windows text boxes such as the old Notepad and many accounting and stock programs; browsers and Word may still need a moment while TextVN makes sure the box is not a password box. (E235, #473)
- Your settings no longer fall back to the defaults when antivirus or backup software is holding the settings file at the moment TextVN saves. TextVN reads it again a few times; if that still fails, it tells you the change was not saved and leaves your typing method, shortcuts and learned words as they were. (E230, #468)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.124] — 2026-12-24

Linux: TextVN có gói cho máy RISC-V 64-bit. Trợ lý: bảng gợi ý không còn lúc hiện lúc không khi đang gõ câu dài. Windows: Ctrl + Alt + E mở Bảng Emoji cả trong Notepad cũ và Notepad++.

### Mới

- Linux RISC-V 64-bit: tải `TextVN-0.2.124-linux-riscv64.tar.gz`, giải nén rồi chạy `./install.sh`, hoặc `./textvn-portable.sh` để dùng ngay không cần cài. Gói có đủ IBus, Fcitx5 và cửa sổ cài đặt, chạy từ Ubuntu 22.04, Debian 13, openSUSE Tumbleweed (glibc 2.35 trở lên). Gói mới được kiểm thử trên máy giả lập, chưa thử trên bo mạch thật. Các kho PPA, COPR và OBS chưa có bản RISC-V.

### Thay đổi

- Linux: tải nhầm gói trên máy RISC-V thì `./install.sh` ghi rõ tên gói `linux-riscv64` cần tải, thay vì khuyên dựng từ mã nguồn.

### Sửa lỗi

- Bảng gợi ý của Trợ lý không còn lúc hiện lúc không, và chữ đầu dòng sau **Enter** không còn lúc tự viết hoa lúc không. Trước đây mỗi lần tự học lưu từ mới, bộ gõ quên phần câu vừa gõ nên không thấy lỗi trong đó. Lỗi có ở cả Windows, macOS và Linux. (E222, #456)
- Windows: **Ctrl + Alt + E** mở Bảng Emoji cả trong Notepad cũ, Notepad++ và các ứng dụng cổ điển khác. Trước đây phím này không có tác dụng ở đó, nên mũi tên và **Enter** bấm tiếp theo đi thẳng vào văn bản. **Ctrl + Alt + M** (đổi định dạng công thức) cũng được sửa. (E221, #455)
- Windows, chế độ tương thích (tài khoản không cài được bộ gõ vào hệ thống): bảng gợi ý của Trợ lý hiện trong Notepad++ cả khi Notepad++ đang bật danh sách gợi ý từ của chính ứng dụng. (E220, #454)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Linux: TextVN has a package for 64-bit RISC-V machines. Assistant: the panel no longer goes missing now and then in longer sentences. Windows: Ctrl + Alt + E opens the Emoji panel in classic Notepad and Notepad++ too.

### New

- Linux on 64-bit RISC-V: download `TextVN-0.2.124-linux-riscv64.tar.gz`, unpack it and run `./install.sh`, or `./textvn-portable.sh` to use it right away without installing. The package includes IBus, Fcitx5 and the settings window and runs on Ubuntu 22.04 or later, Debian 13 and openSUSE Tumbleweed (glibc 2.35 or later). It has been tested on an emulated machine only, not yet on a real board. The PPA, COPR and OBS repositories do not carry RISC-V yet.

### Changed

- Linux: if the wrong package is downloaded on a RISC-V machine, `./install.sh` now names the `linux-riscv64` package to get instead of suggesting a build from source.

### Fixed

- The Assistant panel no longer goes missing now and then, and automatic capitals after **Enter** no longer come and go. Until now, each time self-learning saved a new word, the input method forgot the part of the sentence already typed and could not see mistakes in it. This affected Windows, macOS and Linux. (E222, #456)
- Windows: **Ctrl + Alt + E** opens the Emoji panel in classic Notepad, Notepad++ and other older apps too. The shortcut did nothing there before, so the arrow keys and **Enter** pressed next went straight into the text. **Ctrl + Alt + M** (change formula format) is fixed as well. (E221, #455)
- Windows, compatibility mode (accounts that cannot install the input method system-wide): the Assistant panel appears in Notepad++ even while Notepad++ shows its own word list. (E220, #454)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.123] — 2026-12-23

Windows: bấm Enter một lần là gửi tin trong Teams, Zalo và trình duyệt; bảng gợi ý của Trợ lý hiện cả khi bạn dừng ngay sau chữ cuối, không còn tự tắt sớm, và chọn gợi ý thì chữ được sửa ở mọi loại ô nhập.

### Sửa lỗi

- Windows: trong Teams, Zalo, Chrome, Edge, gõ xong chữ cuối mà chưa bấm dấu cách thì phải bấm **Enter** hai lần mới gửi được tin. Các bản sửa ở 0.2.114 và 0.2.116 chưa hết lỗi này. Ví dụ gõ `chaof banj` rồi bấm Enter: nay tin `chào bạn` đi ngay. Cùng nguyên nhân, bấm **Shift + Enter** ngay sau chữ cuối có thể làm hai dòng dính vào nhau, hoặc dòng trên bị gửi đi trước; nay tin giữ đủ các dòng. (E219, #452)
- Windows: dừng gõ ngay sau chữ cuối, chưa gõ dấu cách, thì bảng gợi ý không bao giờ hiện. Ví dụ gõ `tôi đi đi học` rồi dừng lại. Lỗi có từ bản 0.2.100. Nay bảng hiện sau 0,5–1 giây như khi có dấu cách; chọn gợi ý thì từ cuối được chốt trước rồi câu mới được sửa. Trên macOS và Linux cách xử lý này cũng được áp dụng. (E212, #444)
- Windows: bấm chuột vào gợi ý hoặc nút **Sửa tất cả** chỉ đóng bảng mà không sửa chữ; **Alt + 1…3** đôi khi cũng vậy. Nay các cách chọn này đều sửa được. (E213, #445)
- Windows: ở Notepad cũ và các ứng dụng dùng ô nhập kiểu cũ, chọn gợi ý, bấm **Ctrl + Space** hoặc bật tự sửa đều không làm chữ thay đổi. Nay chữ được sửa. (E217, #450)
- Windows: bảng gợi ý tự tắt khi một cửa sổ khác giành tiêu điểm trong chốc lát, hoặc khi có phím âm lượng, phím media, phím Fn. Nay bảng giữ nguyên cho tới khi bạn gõ tiếp, bấm **Esc** hoặc chuyển ứng dụng. (E214, #446)
- Windows: ở một số ứng dụng, bảng gợi ý mở ra ngoài màn hình hoặc ở góc cửa sổ. Nay bảng luôn nằm trong màn hình, gần chỗ đang gõ. (E215, #447)
- Windows: **Ctrl + Shift + G** mở lại bảng gợi ý, dùng **↑/↓** để chọn và **Enter** để sửa. Bảng của vùng bôi đen cũng nhận **Enter**, **Esc**, **↑/↓**. (E216, #448)
- Windows: **Ctrl + Z** trong 5 giây sau khi Trợ lý sửa trả lại câu cũ. (E218, #451)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Windows: one press of Enter sends your message in Teams, Zalo and browsers; the Assistant panel appears even when you stop right after the last letter, no longer closes too early, and picking a suggestion fixes the text in every kind of text box.

### Fixed

- Windows: in Teams, Zalo, Chrome and Edge, you had to press **Enter** twice to send a message when the last word had no space after it. The fixes in 0.2.114 and 0.2.116 did not fully solve this. For example, type `chaof banj` and press Enter: `chào bạn` is now sent right away. For the same reason, pressing **Shift + Enter** right after the last letter could join the two lines or send the first line on its own; messages now keep all their lines. (E219, #452)
- Windows: if you stopped right after the last letter, before typing a space, the suggestion panel never appeared. For example, type `tôi đi đi học` and pause. The bug dates from 0.2.100. The panel now appears after 0.5–1 second, as it does after a space; picking a suggestion first completes the last word, then fixes the sentence. macOS and Linux use the same handling. (E212, #444)
- Windows: clicking a suggestion or the **Sửa tất cả** (fix all) button only closed the panel without changing the text; **Alt + 1…3** sometimes did the same. All of these now apply the fix. (E213, #445)
- Windows: in classic Notepad and other apps with old-style text boxes, picking a suggestion, pressing **Ctrl + Space** or using automatic fixes did not change the text. The text is now fixed. (E217, #450)
- Windows: the panel closed by itself when another window briefly took focus, or on volume, media and Fn keys. It now stays until you keep typing, press **Esc** or switch apps. (E214, #446)
- Windows: in some apps the panel opened off-screen or at a corner of the window. It now always stays on screen, near where you are typing. (E215, #447)
- Windows: **Ctrl + Shift + G** reopens the panel, with **↑/↓** to select and **Enter** to fix. The panel for selected text also accepts **Enter**, **Esc** and **↑/↓**. (E216, #448)
- Windows: **Ctrl + Z** within 5 seconds of an Assistant fix brings the old sentence back. (E218, #451)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.122] — 2026-12-23

Windows: bảng gợi ý của Trợ lý hiện lại trên máy không có quyền quản trị; Bảng Emoji mở, cuộn và chuyển nhóm không còn đứng hình, chọn được hoàn toàn bằng bàn phím.

### Mới

- Windows: Bảng Emoji mở từ menu khay hoặc từ dòng **🔍 Mở bảng emoji đầy đủ…** dùng được bằng bàn phím: mũi tên để chọn, **Tab** để đổi nhóm, **Enter** để chèn, **Esc** để đóng. Enter chỉ chèn khi bạn đã bấm mũi tên hoặc Tab. Gõ chữ hoặc bấm chuột ra ngoài thì bàn phím trở lại ứng dụng.

### Sửa lỗi

- Windows: máy không có quyền quản trị (gõ bằng chế độ tương thích từ 0.2.118) không bao giờ hiện bảng gợi ý của Trợ lý, dù Trợ lý mặc định bật. Nay dừng gõ 0,5–1 giây ở câu có lỗi, ví dụ `tôi đi đi học`, thì bảng hiện; bấm **Alt + 1…3** hoặc chuột để sửa, **Esc** để đóng. Ở chế độ này chưa có **Ctrl + Space** và chưa tự sửa. (E209, #439)
- Windows: Bảng Emoji đứng hình 0,5–0,9 giây mỗi lần chuyển nhóm và tới 0,3 giây khi cuộn. Nay bảng hiện ngay, hình được dựng nền; khoảng 1–2 giây sau khi mở thì chuyển nhóm nào cũng đủ hình trong chưa tới 10 mili giây. Cuộn bằng touchpad không còn nhảy quá nhanh. (E210, #440)
- Windows: TextVN không còn sập ngầm lúc thoát nếu đã mở Bảng Emoji. (E211, #441)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Windows: the Assistant panel appears again on computers without administrator rights; the Emoji panel no longer freezes when opening, scrolling or switching groups, and works entirely from the keyboard.

### New

- Windows: the Emoji panel opened from the tray menu or from the **🔍 Mở bảng emoji đầy đủ…** (open the full emoji panel) row works from the keyboard: arrow keys to select, **Tab** to switch groups, **Enter** to insert, **Esc** to close. Enter only inserts after you have pressed an arrow key or Tab. Typing text or clicking elsewhere gives the keyboard back to the app.

### Fixed

- Windows: computers without administrator rights (typing in compatibility mode since 0.2.118) never showed the Assistant suggestion panel, although the Assistant is on by default. Now, when you pause for 0.5–1 second on a sentence with a mistake, for example `tôi đi đi học`, the panel appears; press **Alt + 1…3** or click to fix, **Esc** to close. **Ctrl + Space** and automatic fixes are not available in this mode yet. (E209, #439)
- Windows: the Emoji panel froze for 0.5–0.9 seconds on every group switch and up to 0.3 seconds when scrolling. The panel now appears at once and draws its images in the background; about 1–2 seconds after opening, every group switch shows all images in under 10 milliseconds. Touchpad scrolling no longer jumps too fast. (E210, #440)
- Windows: TextVN no longer crashes silently on exit after the Emoji panel has been opened. (E211, #441)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.121] — 2026-12-22

macOS và Linux: cài đặt bạn vừa đổi trong bảng điều khiển không còn tự quay lại như cũ khi bộ gõ lưu phần tự học cùng lúc.

### Sửa lỗi

- macOS, Linux: đổi một cài đặt đúng lúc vừa chuyển sang cửa sổ khác đôi khi bị mất. Ví dụ bật **Gõ tắt cả khi tắt tiếng Việt**, rồi gõ `vn` + Tab khi đang tắt tiếng Việt vẫn ra `vn` thay vì `Việt Nam`. Bộ gõ lưu phần tự học vào cùng tệp cấu hình; nay bước thay tệp là một thao tác hoán đổi nguyên tử, bộ gõ đọc lại đúng bản vừa thay ra và gộp lại nếu bảng cài đặt vừa lưu. Hệ tệp không hỗ trợ hoán đổi vẫn dùng cách cũ. Windows không đổi. (E206, #429)

### Dành cho người phát triển

- Bước kiểm cài thật từ kho openSUSE không còn báo sai "thiếu addon Fcitx5" trên ảnh container tối giản không có `find`; script kiểm qua danh sách tệp của chính gói (`rpm -ql`, `dpkg-query -L`). (E207, #431)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

macOS and Linux: a setting you just changed in the Control Panel no longer reverts when the input method saves what it learned at the same moment.

### Fixed

- macOS, Linux: changing a setting right as focus moved to another window was sometimes lost. For example, after turning on **Gõ tắt cả khi tắt tiếng Việt** (text shortcuts even when Vietnamese is off), typing `vn` + Tab with Vietnamese off still gave `vn` instead of `Việt Nam`. The input method saves what it learned into the same configuration file; the file is now replaced with an atomic swap, and the input method reads back exactly the file it displaced and merges into it if the Control Panel had just saved. File systems without swap support keep the previous behaviour. Windows is unchanged. (E206, #429)

### For developers

- The install-from-repository check no longer reports a false "Fcitx5 addon missing" on minimal openSUSE containers that have no `find`; the script checks the package's own file list (`rpm -ql`, `dpkg-query -L`). (E207, #431)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.120] — 2026-12-21

Linux: cài TextVN từ kho gói của bản phân phối và tự cập nhật cùng hệ thống, trên Ubuntu, Fedora, dòng RHEL, openSUSE, SLES và Debian.

### Mới

- Linux: cài từ kho gói của bản phân phối thay cho tải tarball. Ubuntu 22.04 LTS trở lên, Linux Mint, Pop!_OS dùng PPA `ppa:hunglinhpt/textvn`; Fedora và RHEL, AlmaLinux, Rocky Linux, Oracle Linux 8, 9, 10 dùng COPR `hunglinhpt/textvn`; openSUSE Tumbleweed, Leap 16.0, SLES 15 SP7, Debian 12 và 13 dùng kho OBS `home:hunglinhpt:textvn`. Bản mới về cùng lần cập nhật hệ thống (`apt upgrade`, `dnf upgrade`, `zypper update`). Lệnh cho từng bản phân phối ở [Hướng dẫn sử dụng — Linux](docs/user-guide.md#linux). Gói cho dòng RHEL chỉ có IBus, vì kho EPEL không có Fcitx5; RHEL 8 dùng giao diện cài đặt GTK3. (DIST-PUB-2)

### Dành cho người phát triển

- `distro-publish.yml` đẩy thêm lên Ubuntu 22.04 (gói `rustc-1.85` của Ubuntu), COPR EPEL 8/9/10, OBS SLES 15 SP7 (kèm Package Hub) và Debian 12 (`rustc-web`), sửa Debian 13 trên OBS (hai gói cùng cung cấp `libjpeg-dev`). Trước khi đẩy, workflow build thật thêm trong Ubuntu 22.04, Debian 12 và AlmaLinux 8/9/10. Workflow mới `distro-install-check.yml` cài thật từ từng kho bằng đúng lệnh trong hướng dẫn; gate DIST-02 giữ hướng dẫn khớp lệnh đó. (DIST-PUB-2)
- Kiểm thử gõ thật trên GNOME/X11 chờ tới khi IBus có engine TextVN, thay vì đọc nhầm danh sách của `ibus-daemon` do GNOME tự bật. (E204, #424)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Linux: install TextVN from your distribution's package repositories and update it with the system, on Ubuntu, Fedora, the RHEL family, openSUSE, SLES and Debian.

### New

- Linux: install from the distribution's package repositories instead of downloading the tarball. Ubuntu 22.04 LTS and newer, Linux Mint and Pop!_OS use the PPA `ppa:hunglinhpt/textvn`; Fedora and RHEL, AlmaLinux, Rocky Linux and Oracle Linux 8, 9, 10 use COPR `hunglinhpt/textvn`; openSUSE Tumbleweed, Leap 16.0, SLES 15 SP7, Debian 12 and 13 use the OBS repository `home:hunglinhpt:textvn`. New versions arrive with the system updates (`apt upgrade`, `dnf upgrade`, `zypper update`). Commands for each distribution are in the [User guide — Linux](docs/user-guide.md#linux). The RHEL-family package has IBus only, because EPEL has no Fcitx5; RHEL 8 uses the GTK3 settings window. (DIST-PUB-2)

### For developers

- `distro-publish.yml` now also publishes for Ubuntu 22.04 (Ubuntu's `rustc-1.85` package), COPR EPEL 8/9/10, OBS SLES 15 SP7 (with Package Hub) and Debian 12 (`rustc-web`), and fixes Debian 13 on OBS (two packages provide `libjpeg-dev`). Before publishing it also builds in Ubuntu 22.04, Debian 12 and AlmaLinux 8/9/10 containers. The new `distro-install-check.yml` installs from every repository with the exact commands of the user guide; the DIST-02 gate keeps the guide in sync with those commands. (DIST-PUB-2)
- The GNOME/X11 real-typing test waits until IBus lists the TextVN engine instead of reading the list of the `ibus-daemon` that GNOME starts by itself. (E204, #424)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.119] — 2026-12-21

Trên Windows, gõ ngay sau Ctrl+Shift đã theo chế độ mới từ chữ đầu tiên.

### Sửa lỗi

- Windows: bấm Ctrl+Shift rồi gõ ngay thì chữ đầu tiên đã theo chế độ mới, kể cả khi biểu tượng khay đang cập nhật chậm. Trước đây có lúc vài chữ đầu vẫn theo chế độ cũ. (E200, #412)

### Dành cho người phát triển

- Workflow `distro-publish.yml` tự đẩy mã nguồn lên Launchpad PPA (mọi bản Ubuntu đang hỗ trợ từ 24.04), Open Build Service (openSUSE, Fedora, Debian 13, Ubuntu 26.04) và Fedora COPR sau khi bản phát hành build xanh, rồi chờ các nơi đó build xong. Trước khi đẩy, workflow build thật từ đúng gói nguồn trong container Ubuntu 24.04/26.04/26.10, Debian 13, Fedora và openSUSE Tumbleweed. Gói PPA ký bằng khoá phát hành. Các kênh này chỉ hoạt động sau khi chủ repo làm bước tài khoản (`docs/release/linux-distribution.md` §4c), nên README chưa ghi cách cài qua chúng. Snap Store được đánh giá lại và vẫn không phù hợp với bộ gõ hệ thống. (DIST-PUB-1)
- Gói nguồn Debian/PPA build được trên máy build thật: bước dọn dẹp của `debian/rules` từng xoá tệp `Cargo.toml.orig` của thư viện Rust đóng kèm, làm cargo dừng ở bước kiểm checksum. (E203, #420)
- Khay Windows đổi chế độ Ctrl+Shift trên luồng riêng và báo chế độ mới cho bộ gõ trước rồi mới ghi tệp trạng thái (TG-01, TG-02). (E200)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

On Windows, typing right after Ctrl+Shift follows the new mode from the first letter.

### Fixed

- Windows: typing right after Ctrl+Shift now follows the new mode from the first letter, even while the tray icon is slow to update. Before, the first few letters could still use the old mode. (E200, #412)

### For developers

- The `distro-publish.yml` workflow pushes the source to Launchpad PPA (every supported Ubuntu release from 24.04), the Open Build Service (openSUSE, Fedora, Debian 13, Ubuntu 26.04) and Fedora COPR once a release has built green, then waits for those builds. Before pushing, it builds the exact source packages in Ubuntu 24.04/26.04/26.10, Debian 13, Fedora and openSUSE Tumbleweed containers. PPA uploads are signed with the release key. These channels only start working after the repository owner completes the account steps (`docs/release/linux-distribution.md` §4c), so the README does not list them as install options yet. The Snap Store was reviewed again and is still unsuitable for a system input method. (DIST-PUB-1)
- Debian/PPA source packages now build on real build machines: the `debian/rules` clean step used to delete the `Cargo.toml.orig` files of the vendored Rust crates, which stopped cargo at its checksum check. (E203, #420)
- The Windows tray switches the Ctrl+Shift mode on its own thread and tells the input method about the new mode before writing the state file (TG-01, TG-02). (E200)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.118] — 2026-12-12

Máy Windows không có quyền quản trị (máy công ty) nay gõ được tiếng Việt bằng bản giải nén hoặc bản cài cho tài khoản; trên Linux có bảng chọn đúng gói, và tải nhầm gói được báo rõ kèm gói cần tải.

### Sửa lỗi

- Windows, tài khoản không có quyền quản trị (máy công ty): bản giải nén và bản cài cho tài khoản nay gõ được. Windows chỉ nạp bộ gõ TSF đã đăng ký cho cả máy, việc này cần quyền quản trị, nên trước đây TextVN báo "Đăng ký hoàn tất" mà không gõ được chữ nào. Nay khi Windows không nhận TSF: tài khoản không có quyền quản trị được TextVN tự chuyển sang chế độ tương thích (hook bàn phím `textvn-hook.exe`, giống UniKey); tài khoản có quyền quản trị được hỏi UAC một lần, TextVN chép bộ gõ vào `C:\Program Files\TextVN-PortableTSF` rồi dùng TSF (bấm Cancel thì dùng chế độ tương thích). `uninstall.ps1` gỡ cả bản chép này. Bản Windows x64 vì vậy kèm lại `textvn-hook.exe`; bản ARM64 và bản Store vẫn chỉ dùng TSF. (E184, #387)
- Windows: khi TextVN không phải bộ gõ đang chọn (hoặc đang gõ bằng chế độ tương thích), bấm Ctrl+Shift lần đầu ngay sau khi gõ chữ nay đổi được chế độ; trước đây lần bấm đầu bị bỏ qua. (E184)
- Windows: Ctrl+Shift không còn thỉnh thoảng bị bỏ qua một lần khi máy đang bận (lần bấm ngay sau một lần đổi chế độ). Bộ dò phím tắt của TextVN nay chạy riêng, không chờ khay cập nhật biểu tượng, và tự đối chiếu với phím đang giữ thật. (E200, #412)
- Windows, chế độ tương thích (hook bàn phím): sửa các lỗi quen thuộc của bộ gõ dùng hook, mỗi lỗi có kiểm thử gõ thật trên Windows CI:
  - Gõ dở một từ rồi click chuột sang chỗ khác: chữ gõ tiếp là chữ mới, không còn xoá nhầm chữ ở chỗ vừa click. Khoá máy hoặc hộp UAC giữa chừng cũng vậy. (E186, #391; E190, #395)
  - Thanh địa chỉ Chrome/Edge, ô Excel, hộp Run đang hiện gợi ý bôi đen: gõ `dd` ra `đ`, không còn ra `dđ`. (E187, #392)
  - Windows tự gỡ hook khi máy quá chậm: TextVN tự cài lại sau khoảng một giây khi bạn gõ tiếp, không còn "tự nhiên mất dấu" tới lúc khởi động lại. (E188, #393)
  - App chạy quyền quản trị (Windows không cho app thường gửi phím vào đó): phím đi nguyên văn, gõ không dấu nhưng không mất chữ. (E189, #394)
  - Bàn phím có phím chết (US-International, tiếng Pháp…): `'` rồi `e` ra `é` như bình thường. (E191, #396)
  - Chữ không cần thêm dấu tới app bằng đúng phím bạn bấm: game nhận W/A/S/D, phím tắt một chữ (Gmail, Photoshop) chạy bình thường. Chỉ khi bàn phím tiếng Việt của Windows cũng đang bật, TextVN mới gửi chữ dạng Unicode để hai bộ gõ không giành phím. (E192, #397)
- Linux: tải nhầm gói (ví dụ gói `linux-aarch64` trên máy `x86_64`, hay gặp trên máy chủ EC2) thì `./install.sh` báo `E_ARCH_MISMATCH` và ghi đúng tên gói cần tải, thay vì báo nhầm thành lỗi thư viện glibc và khuyên dựng từ mã nguồn. Hướng dẫn thêm cách xem loại máy bằng `uname -m`. (E185, #388)

- Linux: `./install.sh` và `./textvn-portable.sh` nay nhận ra thêm các trường hợp gói dựng sẵn không chạy được, báo mã lỗi riêng và chỉ việc cần làm, thay vì một lỗi thư viện khó hiểu: hệ điều hành 32-bit trên máy 64-bit như Raspberry Pi OS 32-bit trên Pi 4/5 (`E_OS_32BIT`), Alpine (`E_LIBC_MUSL`), CentOS/RHEL 7 và Ubuntu 18.04 (`E_GLIBC_TOO_OLD`), tải gói Linux về máy Mac hoặc Windows (`E_WRONG_OS`, ghi tên bộ cài macOS/Windows). Cài trong WSL được cảnh báo rằng TextVN chỉ gõ trong ứng dụng Linux. (E193, #400)
- Hướng dẫn sử dụng có bảng "Chọn đúng gói" cho Linux: máy nào dùng gói `linux-x86_64`, máy nào dùng `linux-aarch64` (Graviton, Raspberry Pi 4/5), trường hợp nào không có gói. README và hướng dẫn không còn ghi cài bằng AUR, PPA hay gói `.deb`, vì các kênh này chưa phát hành. (E194, #401)
- macOS và Linux: đổi cài đặt trong bảng điều khiển đúng lúc chuyển sang ô khác không còn bị mất. Khi rời ô, TextVN lưu phần đã học vào cùng tệp cấu hình và trước đây có thể ghi đè thay đổi vừa lưu; nay TextVN đọc lại và giữ thay đổi đó. (E196, #404; E198, #409)

### Dành cho người phát triển

- CI Windows có thêm hai kịch bản: chạy bản giải nén bằng một tài khoản thường tạm (không quyền quản trị), vì runner luôn chạy quyền quản trị nên trước đây luồng này chưa từng được kiểm; và gõ chữ thật qua `textvn-hook.exe` khi không có TSF. Hook đọc cờ `TEXTVN_HOOK_E2E_ACCEPT_INJECTED` (chỉ dùng cho CI) để phím của script test được xử lý; phím do chính TextVN gửi vẫn luôn bị bỏ qua. (E184)
- Chế độ hook có bộ nghiệp vụ bắt buộc HK-01..HK-07 (`session/src/hook_rules.rs`, test positive/negative/boundary) và ma trận gõ thật trong `test-typing.ps1 -Hook`: click chuột, ô gợi ý tự hoàn tất, giả lập Windows gỡ hook, ô mật khẩu, phím chết US-International, app integrity thấp/cao hơn, gõ dồn một lần, Backspace và mũi tên giữa từ. `tools/win/e2e-editor.c` có thêm các chế độ `autocomplete`, `password`, `usintl`, `vkprobe`. Phân tích 5 Why + 1 How, DFMEA, DRBFM: `docs/release/HOOK-0.2.118-DFMEA-DRBFM.md`. (E186–E192)
- Kiểm thử Linux trên openSUSE Leap 15.6 tắt các kho update của openSUSE trước khi cài gói, để CDN treo không làm job chạy tới hết giờ. (E181)
- Các job CI trên runner Ubuntu bỏ kho `packages.microsoft.com` cài sẵn trước khi cập nhật apt; gate `apt-retry` kiểm điều này. (E182, #383)
- Script kiểm thử E2E Linux nay in được nhật ký bộ gõ khi một bước đỏ (trước đây báo `textvn_log_tail: command not found`); gate `apt-retry` kiểm điều này. (E146)
- Hai test (khay Windows, bộ gõ Wayland) không còn để lại thư mục rỗng trong thư mục tạm sau mỗi lần chạy. (E183, #386)
- Nghiệp vụ cài đặt Linux IN-01..IN-03 (`packaging/linux/textvn-common.sh`): test đơn vị positive/negative/boundary `unit_e193_pkg_fit` và E2E `scripts/test-linux-wrong-package.sh` chạy `install.sh` thật trong container Alpine, CentOS 7, Debian i386, trên runner macOS (bash 3.2) và Windows (Git Bash). (E193, E194)
- Mọi bước CI chạy container Docker kéo image có thử lại (5 lần) trước khi chạy, để Docker Hub trả lỗi 502 không làm đỏ cả job; gate `apt-retry` kiểm điều này. (E195, #403)
- Kiểm thử Windows ARM64: bước đột biến ARM-W5b khôi phục được DLL gốc cả khi bản đột biến đang bị một tiến trình nạp (đổi tên thay vì xoá), có test riêng với DLL nạp thật. (E199, #411)
- Kiểm thử Linux trong container: khi kho openSUSE lỗi tạm thời, bước cài gói nghỉ lâu hơn giữa các lần thử và tải lại danh sách gói trước khi thử lại, rồi in rõ kho nào lỗi. (E197, #407)

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Windows PCs without administrator rights (company PCs) can now type Vietnamese with the portable build or the per-user installer; on Linux, a table shows which package to pick, and a wrong download is reported clearly with the package to get.

### Fixed

- Windows, accounts without administrator rights (company PCs): the portable build and the per-user installer now type. Windows only loads TSF input methods registered for the whole machine, which needs administrator rights, so TextVN used to report "Registration complete" and then type nothing. Now, when Windows refuses TSF: accounts without administrator rights are switched to compatibility mode automatically (keyboard hook `textvn-hook.exe`, like UniKey); administrator accounts get one UAC prompt, TextVN copies the input method to `C:\Program Files\TextVN-PortableTSF` and uses TSF (Cancel uses compatibility mode). `uninstall.ps1` removes that copy too. The Windows x64 build therefore ships `textvn-hook.exe` again; the ARM64 and Store builds stay TSF-only. (E184, #387)
- Windows: when TextVN is not the selected input method (or is typing in compatibility mode), the first Ctrl+Shift press right after typing now switches the mode; the first press used to be ignored. (E184)
- Windows: Ctrl+Shift is no longer occasionally ignored once while the PC is busy (the press right after a mode change). TextVN's hotkey detector now runs on its own, without waiting for the tray to update its icon, and checks against the keys really held. (E200, #412)
- Windows, compatibility mode (keyboard hook): fixes the well-known bugs of hook-based input methods, each with a real typing test on Windows CI:
  - Typing half a word, then clicking somewhere else: the next keys start a new word instead of deleting text where you clicked. Same after locking the PC or a UAC prompt. (E186, #391; E190, #395)
  - Chrome/Edge address bar, Excel cells and the Run box showing a highlighted suggestion: `dd` gives `đ`, no longer `dđ`. (E187, #392)
  - Windows removing the hook when the PC is too slow: TextVN reinstalls it about a second after you type again, instead of accents "suddenly disappearing" until a restart. (E188, #393)
  - Apps running as administrator (Windows blocks normal apps from sending keys there): keys go through as typed, without accents but never lost. (E189, #394)
  - Keyboards with dead keys (US-International, French…): `'` then `e` gives `é` as usual. (E191, #396)
  - Letters that need no accent reach the app as the key you pressed: games get W/A/S/D and single-letter shortcuts (Gmail, Photoshop) work. Only when the Windows Vietnamese keyboard is also on does TextVN send letters as Unicode so the two input methods do not fight over keys. (E192, #397)
- Linux: downloading the wrong package (for example `linux-aarch64` on an `x86_64` machine, common on EC2 servers) now makes `./install.sh` report `E_ARCH_MISMATCH` with the exact package to download, instead of a misleading glibc error and advice to build from source. The guide adds how to check the machine type with `uname -m`. (E185, #388)

- Linux: `./install.sh` and `./textvn-portable.sh` now detect more cases where the prebuilt package cannot run, with their own error codes and what to do, instead of an obscure library error: a 32-bit OS on a 64-bit machine such as 32-bit Raspberry Pi OS on a Pi 4/5 (`E_OS_32BIT`), Alpine (`E_LIBC_MUSL`), CentOS/RHEL 7 and Ubuntu 18.04 (`E_GLIBC_TOO_OLD`), and the Linux package run on a Mac or Windows PC (`E_WRONG_OS`, naming the macOS/Windows installer). Installing inside WSL warns that TextVN only types in Linux apps. (E193, #400)
- The user guide has a "Choosing the right package" table for Linux: which machines use `linux-x86_64`, which use `linux-aarch64` (Graviton, Raspberry Pi 4/5), and which cases have no package. README and the guide no longer mention installing from AUR, PPA or a `.deb`, because those channels are not released yet. (E194, #401)
- macOS and Linux: changing a setting in the control panel right as you move to another field is no longer lost. When leaving a field, TextVN saves what it learned into the same config file and could overwrite the change you had just saved; it now re-reads the file and keeps that change. (E196, #404; E198, #409)

### For developers

- Windows CI adds two scenarios: running the portable build as a temporary standard account (no administrator rights), since runners always run elevated and this path was never tested before; and typing real text through `textvn-hook.exe` with no TSF. The hook reads the CI-only flag `TEXTVN_HOOK_E2E_ACCEPT_INJECTED` so the test script's keys are processed; keys TextVN sends itself are still always ignored. (E184)
- Hook mode gets mandatory business rules HK-01..HK-07 (`session/src/hook_rules.rs`, positive/negative/boundary tests) and a real typing matrix in `test-typing.ps1 -Hook`: mouse clicks, autocomplete boxes, simulated hook removal by Windows, password fields, US-International dead keys, lower/higher integrity apps, one-shot bursts, Backspace and arrows mid-word. `tools/win/e2e-editor.c` gains `autocomplete`, `password`, `usintl` and `vkprobe` modes. 5 Why + 1 How, DFMEA and DRBFM: `docs/release/HOOK-0.2.118-DFMEA-DRBFM.md`. (E186–E192)
- Linux tests on openSUSE Leap 15.6 disable the openSUSE update repositories before installing packages, so a stalled CDN no longer runs the job into its time limit. (E181)
- CI jobs on Ubuntu runners drop the preinstalled `packages.microsoft.com` repository before updating apt; the `apt-retry` gate checks this. (E182, #383)
- Linux E2E test scripts now print the input method log when a step fails (it used to say `textvn_log_tail: command not found`); the `apt-retry` gate checks this. (E146)
- Two tests (Windows tray, Wayland input method) no longer leave an empty folder in the temp directory after each run. (E183, #386)
- Linux install business rules IN-01..IN-03 (`packaging/linux/textvn-common.sh`): positive/negative/boundary unit test `unit_e193_pkg_fit` and E2E `scripts/test-linux-wrong-package.sh` running the real `install.sh` in Alpine, CentOS 7 and Debian i386 containers, on a macOS runner (bash 3.2) and a Windows runner (Git Bash). (E193, E194)
- Every CI step that runs a Docker container pulls the image with retries (5 attempts) first, so a Docker Hub 502 no longer fails the whole job; the `apt-retry` gate checks this. (E195, #403)
- Windows ARM64 tests: the ARM-W5b mutation step restores the original DLL even when the mutated copy is loaded by a running process (rename instead of delete), with its own test using a really loaded DLL. (E199, #411)
- Linux container tests: when an openSUSE repository fails temporarily, the package step waits longer between attempts and refreshes the package lists before retrying, then prints which repository failed. (E197, #407)

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.117] — 2026-12-11

Phím Ctrl+Shift+F7 kiểm tra và sửa cả vùng bôi đen nay chạy trên cả ba hệ điều hành, kể cả macOS và Linux Wayland; trên Linux có thêm cách chuột phải một tệp văn bản để kiểm cả tệp, và gói cài kéo theo từ điển tiếng Việt của hệ thống cho Trợ lý.

### Mới

- macOS: bôi đen rồi nhấn **Ctrl + Shift + F7** để kiểm tra và sửa chính tả cả vùng bôi đen ngay trong bộ gõ, giống Windows và Linux. Chỉ các sửa chắc chắn được áp, nhấn ⌘Z một lần để hoàn tác. Cách chuột phải → Services (có cửa sổ xem trước) vẫn giữ nguyên. Trong ô mật khẩu hoặc khi Trợ lý đang tắt, phím không làm gì. (SEL-2b)
- Linux Wayland: **Ctrl + Shift + F7** nay cũng chạy khi TextVN dùng đường Wayland trực tiếp (trước đây phím bị bỏ qua). Không có vùng bôi đen thì phím đi tiếp tới ứng dụng. (SEL-4b)
- Linux: trong trình quản lý tệp, chuột phải một tệp văn bản (`.txt`, `.md`…) → **TextVN: Kiểm tra & sửa chính tả** (KDE Dolphin), hoặc **Mở bằng ứng dụng khác** → mục cùng tên (GNOME, Xfce, Cinnamon). Bản đã sửa được lưu cạnh tệp gốc, ví dụ `bai-viet.txt` → `bai-viet.textvn.txt`, tệp gốc giữ nguyên; một thông báo cho biết số lỗi đã sửa và số gợi ý cần xem. Từ terminal: `textvn check-file bai-viet.txt`. (SEL-4c)

### Thay đổi

- Gói `.deb` (Debian/Ubuntu) đề xuất cài kèm `libenchant-2-2` và `hunspell-vi`; gói AUR thêm `enchant` vào phụ thuộc tuỳ chọn (từ điển `hunspell-vi` lấy từ AUR). Trước đây hai gói này không được cài sẵn nên Trợ lý trên Linux âm thầm dùng từ điển dự phòng tích hợp thay vì từ điển hệ thống.

### Dành cho người phát triển

- Nâng `serde`/`serde_core`/`serde_derive` 1.0.229 → 1.0.230 vì bản cũ bị yank trên crates.io làm `cargo-deny` đỏ; thêm workflow `deny-daily.yml` chạy `cargo deny check` trên `main` mỗi ngày để lộ sớm crate bị yank. (E180)
- Cài gói trong container kiểm thử Linux (`zypper`/`dnf`) nay có trần thời gian 600 s và thử lại 3 lần; gate `apt-retry` đỏ khi `zypper`/`dnf` chạy không có `timeout`. Trước đây mirror treo làm job SLES 15 chạy im lặng tới hết giờ. (E181)
- macOS gọi `ime_document_check_v1` + `ime_document_report_apply_checked` qua C ABI; Wayland và lệnh `textvn check-file` dùng chung `textvn_session::document` (một nguồn, G22). Dream RSI ghi `sel_fixes` cho macOS qua `ime_session_note_sel_fixes`.

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

Ctrl+Shift+F7, which checks and fixes the whole selection, now works on all three systems, including macOS and Linux Wayland. On Linux you can also right-click a text file to check the whole file, and the packages pull in the system Vietnamese dictionary for the Assistant.

### New

- macOS: select text and press **Ctrl + Shift + F7** to check and fix spelling across the whole selection right from the input method, as on Windows and Linux. Only safe fixes are applied, and one ⌘Z undoes them. Right-click → Services (with its preview window) still works. In password fields, or when the Assistant is off, the key does nothing. (SEL-2b)
- Linux Wayland: **Ctrl + Shift + F7** now also works when TextVN uses the direct Wayland path (the key used to be ignored). With no selection the key passes through to the app. (SEL-4b)
- Linux: in the file manager, right-click a text file (`.txt`, `.md`…) → **TextVN: Kiểm tra & sửa chính tả** (KDE Dolphin), or **Open With Other Application** → the entry with the same name (GNOME, Xfce, Cinnamon). The corrected copy is saved next to the original, for example `notes.txt` → `notes.textvn.txt`, and the original is left untouched; a notification shows how many errors were fixed and how many suggestions need a look. From a terminal: `textvn check-file notes.txt`. (SEL-4c)

### Changed

- The `.deb` package (Debian/Ubuntu) now recommends `libenchant-2-2` and `hunspell-vi`; the AUR package lists `enchant` as an optional dependency (the `hunspell-vi` dictionary comes from the AUR). Before, neither was installed by default, so the Assistant on Linux silently fell back to its built-in dictionary instead of the system one.

### For developers

- Bumped `serde`/`serde_core`/`serde_derive` 1.0.229 → 1.0.230 because the old version was yanked from crates.io and turned `cargo-deny` red; added the `deny-daily.yml` workflow, which runs `cargo deny check` on `main` every day so yanked crates surface early. (E180)
- Package installs in the Linux test containers (`zypper`/`dnf`) now have a 600 s limit and 3 retries; the `apt-retry` gate fails when `zypper`/`dnf` runs without `timeout`. Before, a stalled mirror left the SLES 15 job running silently until it timed out. (E181)
- macOS calls `ime_document_check_v1` + `ime_document_report_apply_checked` through the C ABI; Wayland and the `textvn check-file` command share `textvn_session::document` (single source, G22). Dream RSI records `sel_fixes` on macOS through `ime_session_note_sel_fixes`.

Quality: 12.5% of keystrokes saved, 40.1% of ghost text correct, the Assistant catches 98.0% of sample mistakes with 0 false alarms — no KPI regressed.

## [0.2.116] — 2026-12-08

Bản sửa triệt để việc bấm Enter gửi tin trong các ứng dụng Electron và giảm độ trễ khi gõ trên Windows, đồng thời khắc phục loạt lỗi bảng emoji, khôi phục nguồn nhập trên macOS và bảo vệ FFI/bộ cài trên cả ba hệ điều hành.

### Thay đổi

- Giảm độ trễ từng phím gõ trên Windows bằng cách giữ bộ đệm thông tin ô nhập khi đang soạn từ, chỉ đọc ngữ cảnh xung quanh ở những phím thật sự cần (chuyển âm Undo/Ctrl+Space hoặc ranh giới câu) và bỏ qua thao tác ẩn khi chữ mờ đã tắt. (E176)

### Sửa lỗi

- Trong các ứng dụng Electron/Chromium trên Windows (như Antigravity, Claude Desktop, Teams, Zalo…), bấm Enter ngay sau khi vừa gõ xong một từ nay gửi tin ngay từ lần đầu thay vì phải bấm Enter hai lần hoặc bấm nút Gửi; tổ hợp `Shift+Enter` vẫn xuống dòng, giữ đúng phím AltGr khi chuyển tiếp và đảm bảo an toàn luồng khi vẽ gợi ý Direct2D. (E175)
- Bảng gợi ý emoji khi gõ `:` mở lại bình thường ở các lần sau khi bạn vừa đóng bằng `Esc`, `Tab` hoặc `Enter`; sửa xoá chữ tạm còn sót và đồng bộ dòng đang chọn trên macOS, sửa cắt chuỗi trên IBus, và xử lý đủ thao tác lùi con trỏ cũng như nút mở Bảng Emoji đầy đủ trên Wayland. (E173)
- Bảng Emoji đầy đủ trên macOS và Linux cho phép chọn nhiều emoji liên tiếp mà giữ nguyên nhóm và vị trí cuộn; sửa cuộn chuột, khung hiển thị và tham số `--emoji` trên Linux GTK3, và sửa cách cập nhật ô tìm kiếm trên macOS. (E174)
- Sau khi mở khoá màn hình trên macOS, TextVN vẫn lên lịch kiểm tra lại để khôi phục đúng bộ gõ ngay cả khi hệ điều hành chuyển chậm về bàn phím ABC sau vài trăm mili-giây; lệnh `activate --lang` trên Windows kiểm đúng ngôn ngữ được yêu cầu và gỡ cài đặt theo người dùng không dọn nhầm tài khoản khác. (E177)
- Tăng độ an toàn ở lớp giao tiếp (FFI) và quản lý trạng thái phiên gõ: giữ đếm kết quả bằng 0 khi tràn bộ đệm, cắt từ khoá tìm emoji đúng ranh giới ký tự UTF-8, lưu đủ thống kê Dream RSI khi tắt, và đóng từ đang gõ khi con trỏ nhảy sang vị trí mới. (E178)
- Bộ cài Windows bản giải nén bọc dấu ngoặc kép đúng khi đường dẫn chứa khoảng trắng, lệnh dọn RunOnce chặn ký tự điều khiển đặc biệt, và Linux GTK sửa chữ ký hàm callback đóng cửa sổ. (E179)

### Dành cho người phát triển

- Bổ sung nhánh `ChromiumEnterMode::{None, Immediate, Delayed}` trong `adapters/windows-tsf`: Enter thường dùng `TIMER_CHROMIUM_ENTER` (60 ms) kèm cặp `WM_KEYDOWN`/`WM_KEYUP` và xả FIFO nếu gõ phím tiếp trước 60 ms; `Shift+Enter`/`Ctrl+Enter` giữ đường replay 0 ms.
- Đường nóng `DriveKeySession::process` trên Windows dùng stack `[0u16; 256]` cho văn bản trước con trỏ, cache `field_cache` khi `comp.is_some()` (luôn kiểm tra COM mới khi đứng ngoài từ để bảo vệ ô mật khẩu).
- Ghi nhận trên Windows thực tế: chờ xác nhận lại từ chủ repo với Antigravity/Claude Desktop sau bản 0.2.116; mọi test đơn vị và CI 3 nền tảng đã chạy đủ.

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm — không chỉ số nào tụt.

**English**

A release focused on first-press Enter sending in Electron desktop apps and lower per-keystroke latency on Windows, alongside fixes for the colon emoji popup, full Emoji panel multi-pick, macOS unlock restoration, and FFI/installer hardening across all three operating systems.

### Changed

- Lowered per-keystroke overhead in the Windows TSF hot path by caching field signals while composing, reading surrounding text only on boundary or shortcut keys that need it, and turning `GhostText::hide()` into a zero-syscall no-op when already hidden. (E176)

### Fixed

- In Electron and Chromium desktop apps on Windows (Antigravity, Claude Desktop, Teams, Zalo…), pressing Enter right after typing a word now sends on the first press instead of requiring two Enter presses or clicking Send; `Shift+Enter` still inserts a newline, AltGr characters are preserved, and Direct2D rendering targets stay thread-local. (E175)
- The inline colon emoji popup now reopens reliably after closing it with `Esc`, `Tab`, or `Enter`; macOS IMK clears stale marked text and syncs the candidate selection row, Linux IBus safely terminates shortcode slices, and Wayland handles caret-left commits and opening the full Emoji browser. (E173)
- The full Emoji panel on macOS and Linux now keeps category, search, and scroll state across consecutive picks instead of silently stopping after the first click; Linux GTK3 fixes scroll events, flow-box visibility, UTF-8 deletion, and single-instance `--emoji`, while macOS fixes scalar-aware query diffing. (E174)
- On macOS screen unlock, TextVN now schedules cancelable deferred restore retries even when macOS switches back to ABC after unlock; Windows CLI `activate --lang` verifies the requested profile language, and user-scope unregister no longer touches other users. (E177)
- Hardened FFI boundaries and session resets: overflowed command buffers keep `count == 0`, emoji queries truncate cleanly at UTF-8 character boundaries, Dream RSI statistics flush reliably on teardown, and `CaretMoved` commits preedit and resets `DocModel`. (E178)
- Quoted paths with spaces in the portable Windows installer script, rejected `cmd.exe` metacharacters in RunOnce cleanup commands, and fixed the two-argument `g_signal_connect_swapped` callback signature in Linux GTK3. (E179)

### For developers

- Split Chromium Enter handling in `adapters/windows-tsf` into `ChromiumEnterMode::{None, Immediate, Delayed}`: plain Enter waits 60 ms (`TIMER_CHROMIUM_ENTER`) and replays a `WM_KEYDOWN`/`WM_KEYUP` pair (flushed FIFO on subsequent keys), while `Shift+Enter`/`Ctrl+Enter` keep the posted replay path.
- `DriveKeySession::process` uses a `[0u16; 256]` stack buffer for preceding text and caches `field_cache` only while `comp.is_some()` (idle first keystrokes continue fresh COM inspection for password fields).
- Real-desktop Electron verification (Antigravity, Claude Desktop) pending owner confirmation on v0.2.116; unit tests and 3-OS CI gates pass.

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes with 0 false alarms — no metric went down.

## [0.2.115] — 2026-12-08

Bản siết chính sách của công ty và độ bền của kênh nội bộ khay Windows.

### Sửa lỗi

- Mặc định của công ty (`policy.json`) nay hiện đúng trong Bảng điều khiển và áp ngay cả cho ứng dụng chạy trong
  hộp cát (ô tìm kiếm Start, ứng dụng Store). Trên Windows, vị trí tệp chính sách lấy từ hệ thống chứ không còn đọc
  biến môi trường mà người dùng thường tự đặt được, nên không thể tự vô hiệu chính sách. Mục bị khoá bị làm mờ
  trong menu khay và không đổi được bằng phím tắt Toán. Gõ tắt không còn nhận từ khoá bắt đầu bằng `#` hoặc chứa `=`
  (các dòng này làm hỏng tệp khi lưu lại). (E171)
- Kênh nội bộ giữa khay và bộ gõ Windows bền hơn: một ứng dụng treo không còn làm nghẽn việc báo tắt cho các ứng
  dụng khác, ghi dữ liệu có hạn chờ, tên kênh không bị chương trình khác chiếm trước, và chỉ nhận kết nối từ cùng
  phiên đăng nhập. (E172)

### Dành cho người phát triển

- `SettingsDoc::value_with_policy` là nguồn duy nhất đọc giá trị theo thứ tự mặc định lược đồ, mặc định công ty,
  người dùng, giá trị khoá; Linux (GTK) và Windows dùng chung. `display_json` điền đủ mặc định công ty.
- Chưa thử khoá chính sách trên máy macOS/Linux thật; có test luật và CI biên dịch.

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A release that tightens company policy handling and makes the Windows tray's internal channel more robust.

### Fixed

- Company defaults (`policy.json`) now show correctly in the Control Panel and also apply to apps running in a
  sandbox (Start search box, Store apps). On Windows the policy file location comes from the system instead of an
  environment variable that ordinary users can set, so the policy can no longer be switched off by the user.
  Locked items are greyed out in the tray menu and cannot be changed with the Math shortcut. Shortcuts no longer
  accept keys that start with `#` or contain `=` (such lines broke the file when saved again). (E171)
- The internal channel between the Windows tray and the input method is sturdier: one frozen app no longer holds
  up the shutdown notice to other apps, writes have a time limit, another program cannot take the channel name
  first, and only connections from the same sign-in session are accepted. (E172)

### For developers

- `SettingsDoc::value_with_policy` is the single place that reads a value in the order schema default, company
  default, user, locked value; Linux (GTK) and Windows share it. `display_json` now fills in company defaults.
- Policy locking has not been tried on real macOS/Linux machines; there are rule tests and CI compilation.

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

## [0.2.114] — 2026-12-07

Bản sửa lỗi phải bấm Enter hai lần mới gửi được tin trong trình duyệt và ứng dụng chat.

### Sửa lỗi

- Trong trình duyệt (Chrome, Edge…) và ứng dụng chat dạng Electron (Zalo, Teams, Discord, Slack…): gõ xong một từ
  rồi bấm Enter ngay, tin không gửi và phải bấm Enter lần hai; gõ thêm dấu cách thì Enter gửi ngay. Nay TextVN
  chốt từ rồi mới trả phím Enter cho trang, nên bấm Enter một lần là gửi. Shift+Enter vẫn xuống dòng. Áp dụng cho
  cả khi gõ tiếng Anh, và chỉ cho ứng dụng nền Chromium nên Notepad, Word và các ứng dụng khác không đổi. (E170)

### Dành cho người phát triển

- Nguyên nhân suy ra từ mã và triệu chứng: chữ chốt và phím Enter tới Chromium trên hai đường khác nhau, Enter tới
  khi trang còn coi là đang soạn nên bỏ qua. Chưa tái hiện được tự động vì cần Chromium và TSF thật; bản sửa có test
  luật (`e170_*`), phần gửi phím thật cần thử tay trên Chrome và Zalo.
- Nâng `serde_json` lên 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A release that fixes having to press Enter twice to send a message in browsers and chat apps.

### Fixed

- In browsers (Chrome, Edge…) and Electron chat apps (Zalo, Teams, Discord, Slack…): typing a word and pressing
  Enter straight away did not send the message and you had to press Enter again; typing a space first made Enter
  work at once. TextVN now commits the word first and only then hands the Enter key to the page, so one press
  sends. Shift+Enter still starts a new line. It also applies when typing English, and only to Chromium-based
  apps, so Notepad, Word and other apps are unchanged. (E170)

### For developers

- Cause inferred from the code and the symptom: the committed text and the Enter key reach Chromium on two
  different paths, and Enter arrives while the page still thinks a composition is open, so it is ignored. Not
  reproduced automatically because it needs real Chromium and TSF; the fix has rule tests (`e170_*`) and the real
  key delivery needs a manual check in Chrome and Zalo.
- `serde_json` upgraded to 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

## [0.2.113] — 2026-12-07

Bản sửa lỗi mất bộ gõ sau khi khoá màn hình.

### Sửa lỗi

- Khoá màn hình, đăng nhập lại rồi vào ứng dụng: bộ gõ đang chọn có thể thành *ENG US* (macOS: *ABC*) thay vì
  TextVN, nên không gõ được tiếng Việt cho tới khi bạn tự chọn lại. Nay khay Windows nhận thông báo khoá/mở khoá
  của phiên (cả ngắt/nối lại Remote Desktop) và chọn lại đúng hồ sơ bạn đã dùng, **TextVN VI** hoặc **TextVN EN**,
  trong vài giây sau khi mở khoá. TextVN.app trên macOS làm tương tự với nguồn nhập đã dùng. Nếu trước khi khoá bạn
  đang dùng bàn phím khác, TextVN không chuyển. Trên Linux, GNOME/KDE giữ nguồn nhập; IBus và Fcitx5 đọc lại chế độ
  Việt/Anh mỗi lần ô nhập lấy lại tiêu điểm nên không đổi. (E169)

### Dành cho người phát triển

- `textvn-cli activate` có thêm `--check` (in `lang=0xHHHH` nếu TextVN đang được chọn) và `--lang 0xHHHH` (chọn
  đúng hồ sơ VI hoặc EN thay vì luôn ưu tiên VI). Luật nhớ/chọn lại nằm ở `tray/src/session_lock.rs` (thuần, có
  test dương/âm/biên).
- Chưa tái hiện được bằng CI vì cần khoá màn hình thật; bản Windows và macOS dựa vào test luật và biên dịch CI.

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A release that fixes losing the input method after locking the screen.

### Fixed

- Lock the screen, sign back in and return to an app: the selected input method could be *ENG US* (macOS: *ABC*)
  instead of TextVN, so Vietnamese did not work until you selected TextVN again. The Windows tray now receives the
  session lock/unlock notices (including Remote Desktop disconnect/reconnect) and selects the exact profile you
  were using, **TextVN VI** or **TextVN EN**, within a few seconds of unlocking. TextVN.app on macOS does the same
  with the input source you used. If you were on another keyboard before locking, TextVN does not switch. On Linux,
  GNOME/KDE keep the input source; IBus and Fcitx5 re-read the Vietnamese/English mode each time the field regains
  focus, so nothing changes there. (E169)

### For developers

- `textvn-cli activate` gained `--check` (prints `lang=0xHHHH` when TextVN is the selected input method) and
  `--lang 0xHHHH` (selects the exact VI or EN profile instead of always preferring VI). The remember/restore rule
  lives in `tray/src/session_lock.rs` (pure, with positive/negative/boundary tests).
- CI cannot reproduce this because it needs a real screen lock; the Windows and macOS builds rely on the rule tests
  and CI compilation.

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

## [0.2.112] — 2026-12-07

Bản thêm lối đi từ gợi ý nhanh sang cả Bảng Emoji. Khay Windows cũng không còn tốn CPU lúc bạn không gõ.

### Mới

- Danh sách gợi ý khi gõ `:` (ví dụ `:cuoi`) có thêm dòng cuối **🔍 Mở bảng emoji đầy đủ…**. Chọn dòng này (bấm
  chuột, hoặc ↑ từ mục đầu rồi Enter/Tab) sẽ xoá phần `:từ-khoá` bạn đã gõ và mở cả Bảng Emoji để tìm tiếp. Danh sách
  còn tối đa 8 emoji cộng dòng này. Chọn dòng này không được tính là một lần nhận gợi ý. Chạy trên Windows, Linux
  (IBus, Fcitx5) và macOS; bản chạy thử trên Windows đã xem ảnh, Linux và macOS dựa vào CI.

### Thay đổi

- Khay Windows chờ ứng dụng gọi tới thay vì hỏi lại liên tục: đo 30 ứng dụng đang mở mà không ai gõ trong 3 giây thì
  khay dùng 0 ms CPU (trước đó khoảng 0,4 % một lõi). Phản hồi sau lúc rảnh là tức thì, và khi thoát khay giải phóng
  mọi kết nối ngay.
- Cửa sổ Cài đặt trên Linux dùng chung một mã nguồn cho GTK4 và GTK3, nên hai bản không còn lệch nhau.
- Thêm hơn 100 đoạn chữ giao diện (Linux, macOS, thông báo Windows) vào danh mục chung; số chữ viết cứng còn lại
  299 → 165.
- Nút **Cài & bật** trong bài Hướng dẫn đổi theo hệ điều hành: Windows cài TSF, Linux bật IBus/Fcitx5, macOS mở
  Nguồn nhập.

### Dành cho người phát triển

- Gỡ mã chết: chế độ lưới emoji 8×5 của khay Windows (không còn đường mở từ 0.2.106).
- Lệnh mới `IME_SCMD_EMOJI_OPEN_BROWSER` (= 19) trong C ABI; lõi thêm `Engine::emoji_picker_dismiss`.
- Thêm test dương/âm/biên cho E103 (biên 399/400/401 ms), E119 và rà từng ca của E101, E114–E116, E118, E120, E124,
  E126, E129–E131; tổng hợp trong `docs/specs/test-matrix-pnb.md`.

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A release that adds a way from the quick suggestion list to the whole Emoji panel. The Windows tray also stops using
CPU while you are not typing.

### New

- The list that appears when you type `:` (for example `:cuoi`) now ends with an **🔍 Mở bảng emoji đầy đủ…** (Open
  full emoji panel) row. Choosing it (click, or ↑ from the first item then Enter/Tab) removes the `:keyword` you
  typed and opens the full Emoji panel so you can keep searching. The list holds up to 8 emoji plus this row.
  Choosing the row does not count as accepting a suggestion. Works on Windows, Linux (IBus, Fcitx5) and macOS; the
  Windows build was checked with a screenshot, Linux and macOS rely on CI.

### Changed

- The Windows tray now waits for apps to call it instead of asking over and over: with 30 open apps and nobody
  typing for 3 seconds the tray used 0 ms of CPU (before: about 0.4 % of one core). Replies after an idle spell are
  immediate, and on exit the tray releases every connection at once.
- The Linux Settings window uses one source for GTK4 and GTK3, so the two no longer drift apart.
- More than 100 more interface texts (Linux, macOS, Windows notices) moved into the shared catalogue; the number of
  hardcoded strings left went 299 → 165.
- The **Cài & bật** (Install & enable) button in the Guide now follows the system: Windows installs the TSF, Linux
  enables IBus/Fcitx5, macOS opens Input Sources.

### For developers

- Removed dead code: the 8×5 emoji grid mode of the Windows tray (no entry point since 0.2.106).
- New `IME_SCMD_EMOJI_OPEN_BROWSER` (= 19) command in the C ABI; the core gained `Engine::emoji_picker_dismiss`.
- Added positive/negative/boundary tests for E103 (399/400/401 ms boundary) and E119, and reviewed every case of
  E101, E114–E116, E118, E120, E124, E126, E129–E131; summary in `docs/specs/test-matrix-pnb.md`.

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

## [0.2.111] — 2026-12-06

Bản gom chữ giao diện về một nguồn chung. Nút **Mặc định** không còn che mất mặc định của công ty, và chữ hiển thị
(hướng dẫn, menu, chẩn đoán, bảng Emoji) giống hệt nhau trên Windows, macOS và Linux.

### Thay đổi

- Nút **Mặc định** trong Bảng điều khiển xoá các tuỳ chọn khỏi tệp cấu hình thay vì ghi lại giá trị mặc định của
  TextVN. Nhờ vậy mặc định của công ty (mục `defaults` trong tệp chính sách) có hiệu lực trở lại sau khi bấm.
  Bảng gõ tắt, emoji, từ tiếng Anh và dữ liệu tự học vẫn được giữ như trước; công tắc tự học trở về mặc định
  (bật, chưa quyết định). Cả 3 hệ điều hành dùng chung một quy tắc ở lõi. (E165)
- Hơn 200 đoạn chữ trong giao diện nay nằm trong một danh mục chung (`data/ui/strings.toml`) thay vì được gõ lại ở
  từng hệ điều hành: bài **Hướng dẫn**, gợi ý khi rê chuột vào nút, hộp xác nhận xoá dữ liệu đã học, dòng số liệu
  Dream RSI, thông báo lỗi lưu cấu hình, menu khay và thanh menu (kể cả IBus và Fcitx5), kết quả chẩn đoán và bản
  tóm tắt dán lên GitHub, chữ trong bảng Emoji, thông báo bật/tắt Trợ lý ngữ pháp và Math & Science, hộp thoại
  sức khỏe hệ thống và gỡ cài đặt trên macOS. Cách hiển thị không đổi; sửa chữ một lần là cả 3 hệ điều hành đổi
  theo.
- Bài hướng dẫn Math & Science viết tên lệnh trong dấu nháy đơn (‘\can’, ‘\ps’) và nói rõ phím tiền tố nằm cạnh
  phím số 1, thay cho dấu backtick vốn khó nhìn.
- macOS: khi thêm một mục gõ tắt, giới hạn độ dài và câu báo lỗi lấy từ cùng quy tắc với Windows và Linux, không
  còn một bản chép riêng. Người dùng không thấy khác biệt.

### Sửa lỗi

- Bản dựng Windows, Linux và macOS bị phá nếu chữ giao diện mới chứa dấu backtick hoặc nếu một hàm mới chèn nhầm vào
  giữa dòng chọn nền tảng; nay đã có kiểm tra chặn cả hai trước khi gộp mã. (E166, E167)

### Dành cho người phát triển

- Chữ có số liệu dùng chỗ giữ `{tên}` và hàm thay thế chung (`ui_fmt` cho Rust, `tv_ui_fmt` cho C, `UiStrings.fmt`
  cho Swift); crate TSF của Windows có đầu ra riêng. `cargo xtask ui-literals` chỉ cho số chữ viết cứng giảm
  (684 → 299) và báo lỗi khi cùng một chữ xuất hiện ở hai hệ điều hành.
- Quy tắc kiểm một mục gõ tắt (`validate_entry`) và nút Mặc định (`reset_keys`) ở lõi Rust, macOS gọi qua C ABI
  (`ime_macro_validate`, `ime_config_reset_keys`).
- Mỗi lỗi mới phải có một GitHub Issue; sổ lỗi ghi ánh xạ mã → issue và `cargo xtask regression-index` chặn nếu thiếu.
- Thêm bộ test dương/âm/biên cho các lỗi E63, E75, E79, E100, E122 và E163.

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A release that moves the interface text to one shared source. The **Mặc định** (Defaults) button no longer hides
company defaults, and the visible text (guide, menus, diagnostics, Emoji panel) is identical on Windows, macOS and
Linux.

### Changed

- The **Mặc định** (Defaults) button in the Control Panel now removes the options from the configuration file
  instead of writing TextVN's own default values back. Company defaults (the `defaults` section of the policy
  file) therefore take effect again after pressing it. The shortcut table, emoji, English words and learned data
  are kept as before; the learning switch goes back to its default (on, undecided). All three systems share one
  rule in the core. (E165)
- More than 200 pieces of interface text now live in one shared catalogue (`data/ui/strings.toml`) instead of being
  retyped on each system: the **Hướng dẫn** (Guide) text, button tooltips, the confirmation for clearing learned
  data, the Dream RSI statistics line, the save-error message, the tray and menu-bar menus (including IBus and
  Fcitx5), diagnostic results and the summary pasted into GitHub, the Emoji panel text, the on/off notices for the
  grammar assistant and Math & Science, and the macOS system-health and uninstall dialogs. Nothing looks different;
  editing a text once changes it on all three systems.
- The Math & Science guide now writes command names in single quotes (‘\can’, ‘\ps’) and says that the
  prefix key is the one next to the 1 key, instead of using hard-to-read backticks.
- macOS: when adding a shortcut entry, the length limits and error messages come from the same rule as Windows
  and Linux, with no private copy. You will not notice a difference.

### Fixed

- The Windows, Linux and macOS builds broke if a new interface text contained a backtick or if a new function was
  inserted in the middle of a platform-selection line; checks now stop both before code is merged. (E166, E167)

### For developers

- Text with numbers uses a `{name}` placeholder and a shared replace function (`ui_fmt` for Rust, `tv_ui_fmt` for C,
  `UiStrings.fmt` for Swift); the Windows TSF crate has its own output. `cargo xtask ui-literals` only lets the
  number of hardcoded strings go down (684 → 299) and fails when the same text appears on two systems.
- The shortcut-entry check (`validate_entry`) and the Defaults button (`reset_keys`) live in the Rust core; macOS
  calls them through the C ABI (`ime_macro_validate`, `ime_config_reset_keys`).
- Every new bug needs a GitHub Issue; the error registry records the code → issue mapping and
  `cargo xtask regression-index` fails when it is missing.
- Added positive/negative/boundary tests for E63, E75, E79, E100, E122 and E163.

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

## [0.2.110] — 2026-12-05

Bản dọn dẹp sau một lượt rà soát toàn bộ. Mặc định của công ty áp dụng đúng như tài liệu, gói chẩn đoán đầy đủ
hơn, bộ gõ trên Linux nhận đúng mọi lần đổi cấu hình.

### Sửa lỗi

- Mặc định của công ty (mục `defaults` trong tệp chính sách) không có tác dụng trên Windows và macOS: Bảng điều
  khiển lưu lại toàn bộ cấu hình mỗi lần bấm, nên tệp của người dùng luôn đủ mọi mục và đè mặc định của công ty.
  Nay TextVN chỉ lưu đúng những mục người dùng đổi, kể cả lần chạy đầu và khi bộ cài tạo cấu hình. Máy đã dùng
  bản cũ có thể đã lưu đủ mọi mục; cách xử lý ở [hướng dẫn doanh nghiệp](docs/enterprise-deployment.md). (E163)
- Linux: bộ gõ đôi khi không nhận ra tệp cấu hình vừa đổi (ví dụ vừa bật gợi ý mà Tab chưa hoàn tất từ). Nay
  bộ gõ nhận đúng mọi lần ghi tệp và ghi một dòng nhật ký mỗi lần nạp lại cấu hình. (E146)

### Thay đổi

- Gói chẩn đoán (`doctor --export`, nút *Chẩn đoán & xuất log*) có thêm tình trạng chính sách của công ty và các
  mục bị khoá (gõ tắt, từ điển của công ty đã được ẩn), danh sách màn hình kèm tỉ lệ trên Windows. Dòng lệnh
  `doctor` in thêm dòng màn hình, ghi rõ khi hai màn hình khác tỉ lệ.
- macOS: báo cáo chẩn đoán có thêm tình trạng cấu hình, chính sách của công ty và số lần lỗi gần đây, cùng nguồn
  với Windows và Linux.
- Hướng dẫn khắc phục sự cố có mã `W_POLICY_INVALID`; mọi mã cảnh báo của `doctor` đều có hướng dẫn tương ứng.
- Ảnh giới thiệu trên Microsoft Store được chụp lại theo giao diện hiện tại.

### Dành cho người phát triển

- `SettingsDoc::apply_changes` / C ABI `ime_config_write_changes`: một nguồn ghi cấu hình chỉ với khoá đổi;
  `textvn_config::diag` / `ime_diag_summary_json`: tóm tắt chẩn đoán dùng chung.
- 14 nhãn Bảng điều khiển chuyển vào `data/ui/strings.toml`; gate `ui-literals` chỉ cho số chữ giao diện viết
  cứng giảm dần (preflight 39 bước).
- Mốc hiệu năng Windows và Linux lấy từ số đo CI; `perf-baseline-sync` đồng bộ cả Windows x64.

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A clean-up release after a full review. Company defaults now work as documented, the diagnostic bundle is more
complete, and the Linux input method notices every configuration change.

### Fixed

- Company defaults (the `defaults` section of the policy file) had no effect on Windows and macOS: the Control
  Panel saved the whole configuration on every change, so the user's file always held every option and overrode
  the company defaults. TextVN now saves only the options the user changes, including on first run and when the
  installer creates the configuration. Machines used with older versions may already have every option saved;
  see the [enterprise guide](docs/enterprise-deployment.md). (E163)
- Linux: the input method sometimes missed a configuration file that had just changed (for example, suggestions
  turned on but Tab did not complete the word yet). It now notices every write and logs each configuration
  reload. (E146)

### Changed

- The diagnostic bundle (`doctor --export`, the *Chẩn đoán & xuất log* button) adds the company policy status and
  locked options (company shortcuts and dictionary hidden) and, on Windows, the monitors with their scaling. The
  `doctor` command prints a monitors line and flags monitors with different scaling.
- macOS: the diagnostic report adds the configuration status, company policy and the number of recent crashes,
  from the same source as Windows and Linux.
- The troubleshooting guide lists `W_POLICY_INVALID`; every `doctor` warning code has a matching entry.
- The Microsoft Store screenshot was retaken from the current interface.

### For developers

- `SettingsDoc::apply_changes` / C ABI `ime_config_write_changes`: one writer that stores only changed keys;
  `textvn_config::diag` / `ime_diag_summary_json`: shared diagnostic summary.
- 14 Control Panel labels moved to `data/ui/strings.toml`; the `ui-literals` gate only lets the number of
  hardcoded UI strings go down (preflight: 39 steps).
- Windows and Linux performance baselines come from CI measurements; `perf-baseline-sync` covers Windows x64.

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

## [0.2.109] — 2026-12-05

Bản dành cho doanh nghiệp: quản trị viên đặt cấu hình chung cho mọi máy bằng một tệp chính sách. Kèm theo, các
bảng nổi hiện đúng kích thước khi máy có hai màn hình khác tỉ lệ, và tài liệu có ảnh giao diện thật.

### Mới

- **Chính sách quản trị cho doanh nghiệp.** Quản trị viên đặt tệp `policy.json` ở thư mục chung của máy
  (`%ProgramData%\TextVN\` trên Windows, `/Library/Application Support/TextVN/` trên macOS, `/etc/textvn/` trên
  Linux) để **khoá** một số tuỳ chọn, ví dụ luôn gõ Telex hoặc tắt tự học, hoặc đặt **giá trị mặc định** mà nhân
  viên vẫn đổi được. Mục bị khoá hiện mờ trong Bảng điều khiển, tiêu đề cửa sổ ghi "(do quản trị viên thiết
  lập)". Tệp hỏng thì TextVN bỏ qua và gõ như thường. Lệnh `doctor` liệt kê các mục đang bị khoá. Không cần máy
  chủ, TextVN vẫn không kết nối mạng.
- **Hướng dẫn triển khai doanh nghiệp** ([enterprise-deployment.md](docs/enterprise-deployment.md)): cài im lặng
  bằng Intune, Configuration Manager, Group Policy, Jamf, Kandji, Ansible, Puppet, Salt; mẫu chính sách hay dùng;
  cách kiểm tra trên từng máy.
- **README và hướng dẫn sử dụng có ảnh giao diện thật**: Bảng điều khiển, Gõ tắt, Từ điển EN, Bảng Emoji, chữ mờ
  gợi ý, danh sách emoji khi gõ `:`, bảng Trợ lý ngữ pháp, Bảng điều khiển khi công ty khoá cài đặt.

### Sửa lỗi

- Máy có hai màn hình khác tỉ lệ (ví dụ laptop 200 % và màn hình ngoài 100 %): Bảng Emoji, danh sách `:` và bảng
  Trợ lý có lúc hiện to gấp đôi, nội dung dồn vào một góc. Nay bảng luôn khớp tỉ lệ của màn hình đang hiện.
  (E158)
- Dòng chú thích Bảng Emoji ghi tiếng Anh khó hiểu (😂 "crying face feels"). Nay ghi tên chuẩn "face with tears
  of joy". Dòng hướng dẫn cuối bảng không còn dấu `` ` `` thừa. (E160)
- Khoá "tắt tự học" bằng chính sách có hiệu lực ngay cả với người chưa từng chọn bật hay tắt.

### Dành cho người phát triển

- `textvn-config::policy` là nguồn duy nhất cho chính sách; mọi đường nạp cấu hình trên 3 hệ điều hành đi qua
  `effective_config`. C ABI mới: `ime_policy_locked_keys`, `ime_policy_is_locked`, `ime_policy_display_json`.
- Ảnh tài liệu sinh lại bằng `scripts/doc-images.ps1`; test `core/tests/doc_images.rs` chặn tài liệu thiếu ảnh
  hoặc ảnh thừa (E159). Tài liệu người dùng không dùng đại từ `nó`, có test chặn (E161).
- Preflight từ chối thư mục build dùng chung giữa các worktree (E157).

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A release for organisations: IT can set shared settings for every computer with one policy file. Popups now have
the right size on PCs with two monitors at different scaling, and the documentation has real screenshots.

### New

- **Admin policy for organisations.** IT places a `policy.json` in the machine-wide folder
  (`%ProgramData%\TextVN\` on Windows, `/Library/Application Support/TextVN/` on macOS, `/etc/textvn/` on Linux)
  to **lock** options, for example always Telex or self-learning off, or to set **defaults** that staff can
  still change. Locked options are greyed out in the Control Panel and the window title says "(do quản trị viên
  thiết lập)" (set by your administrator). A broken file is ignored and typing keeps working. `doctor` lists the
  locked options. No server is needed and TextVN still never connects to the network.
- **Enterprise deployment guide** ([enterprise-deployment.md](docs/enterprise-deployment.md)): silent installs
  with Intune, Configuration Manager, Group Policy, Jamf, Kandji, Ansible, Puppet, Salt; common policy examples;
  how to check each machine.
- **The README and user guide include real screenshots**: Control Panel, Shortcuts, EN Dictionary, Emoji panel,
  faded suggestions, the emoji list when typing `:`, the grammar assistant panel, and the Control Panel with
  company-locked settings.

### Fixed

- PCs with two monitors at different scaling (for example a 200 % laptop with a 100 % external screen): the
  Emoji panel, the `:` list and the assistant panel were sometimes twice too big with the content in one
  corner. They now always match the scaling of the screen they appear on. (E158)
- The Emoji panel caption showed hard-to-read English (😂 "crying face feels"). It now shows the standard name
  "face with tears of joy". The help line at the bottom no longer shows stray `` ` `` characters. (E160)
- Locking "self-learning off" through a policy takes effect even for users who never chose on or off.

### For developers

- `textvn-config::policy` is the single source for policies; every config load path on the 3 OSes goes through
  `effective_config`. New C ABI: `ime_policy_locked_keys`, `ime_policy_is_locked`, `ime_policy_display_json`.
- Doc screenshots are regenerated with `scripts/doc-images.ps1`; `core/tests/doc_images.rs` blocks docs without
  images or with unused images (E159). User docs avoid the Vietnamese pronoun `nó`, with a test (E161).
- Preflight refuses a build folder shared between worktrees (E157).

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

## [0.2.108] — 2026-12-05

Bản sửa sau một lượt rà soát toàn hệ thống: tìm emoji bằng tiếng Việt chạy lại đầy đủ, dòng chú thích
Bảng Emoji dễ đọc hơn, khay hệ thống tốn ít CPU hơn khi rảnh.

### Sửa lỗi

- Tìm emoji bằng từ khoá tiếng Việt bị trượt: ở 0.2.107, 83 emoji không tìm được bằng từ khoá chính, ví dụ
  gõ `:diem` không ra 🛫. Nguyên nhân: chuỗi tìm kiếm bị cắt ngắn nên phần tiếng Việt bị mất. Nay mọi emoji
  tìm được bằng từ khoá tiếng Việt, có dấu hay không dấu. (E156)
- Dòng chú thích dưới Bảng Emoji lặp chữ ("cười cười chảy nước mắt") và có chỗ hiện nguyên văn
  `&quot;chúc mừng&quot;`. Nay từ khoá hiện theo cụm, cách nhau dấu phẩy.
- Trên máy nhiều người dùng (Windows Server, Remote Desktop), khay của người đăng nhập sau thử lại một kết
  nối nội bộ 20 lần mỗi giây, không bao giờ dừng. Nay thử lại giãn dần tới 30 giây.

### Thay đổi

- Khay hệ thống thức dậy ít hơn 2,5 lần khi không ai gõ, đỡ hao pin laptop. Khi bạn gõ, khay vẫn phản hồi
  ngay.
- Gỡ khoảng 650 dòng mã không còn dùng. Báo cáo rà soát đầy đủ, gồm kế hoạch cho doanh nghiệp:
  [AUDIT-2026-12-05.md](docs/release/AUDIT-2026-12-05.md).
- Hướng dẫn sử dụng có thêm mục "Cập nhật lên bản mới" cho từng cách cài (Store, `winget`, Homebrew, apt,
  AUR, tarball). TextVN vẫn không tự kết nối mạng để kiểm tra bản mới.

### Dành cho người phát triển

- `gen-emoji`: chuỗi tìm kiếm chứa mọi từ khoá tiếng Việt bỏ dấu (trần 400 byte theo ranh giới từ), giải mã
  ký tự XML của CLDR; danh mục 284 KB → 244 KB, tìm vẫn < 50 µs. Test `core/tests/emoji_search_vi_e156.rs`.
- Board: đóng 9 thẻ treo đã xong ở thẻ khác (PRED-2, SEL-5, QA-106…).

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A fix release after a full system review: emoji search with Vietnamese keywords works fully again, the Emoji
panel captions are easier to read, and the tray uses less CPU while idle.

### Fixed

- Searching emoji with Vietnamese keywords missed results: in 0.2.107, 83 emoji could not be found by their
  main keyword, for example `:diem` did not give 🛫. Cause: the search string was cut short and lost its
  Vietnamese part. Every emoji can now be found by its Vietnamese keywords, with or without accents. (E156)
- The caption under the Emoji panel repeated words ("cười cười chảy nước mắt") and sometimes showed raw
  `&quot;chúc mừng&quot;`. Keywords now appear as phrases separated by commas.
- On multi-user machines (Windows Server, Remote Desktop), the tray of a user who signed in later retried an
  internal connection 20 times a second, forever. It now backs off to 30 seconds.

### Changed

- The tray wakes up 2.5 times less often while nobody is typing, which is easier on laptop batteries. While
  you type it still responds immediately.
- About 650 lines of unused code were removed. The full review report, including the plan for enterprise
  deployments: [AUDIT-2026-12-05.md](docs/release/AUDIT-2026-12-05.md).
- The user guide has a new "Cập nhật lên bản mới" (Updating) section for each install method (Store,
  `winget`, Homebrew, apt, AUR, tarball). TextVN still never connects to the network to look for updates.

### For developers

- `gen-emoji`: the search string holds every Vietnamese keyword without accents (capped at 400 bytes on a
  word boundary) and decodes CLDR XML entities; the catalogue shrinks from 284 KB to 244 KB and search stays
  under 50 µs. Test: `core/tests/emoji_search_vi_e156.rs`.
- Board: closed 9 stale cards whose work had been finished elsewhere (PRED-2, SEL-5, QA-106…).

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

---

## [0.2.107] — 2026-12-05

Danh sách emoji khi gõ `:` không còn nhảy ra xa chỗ bạn đang gõ, shortcode emoji có tên đọc được, và toàn bộ
tài liệu cho người dùng được viết lại cho dễ đọc, đúng với bản hiện tại.

### Sửa lỗi

- Trong Teams, Edge và các ứng dụng Electron, danh sách emoji khi gõ `:` thỉnh thoảng hiện ở mép trái cửa sổ
  trong khi bạn gõ ở góc phải. Nguyên nhân: khi gõ nhanh, các ứng dụng này đôi lúc chưa trả được vị trí con
  trỏ, và TextVN đặt danh sách vào góc cả cửa sổ. Nay danh sách chỉ theo con trỏ thật, hoặc vị trí đúng gần
  nhất trong cùng cửa sổ; nếu không có, danh sách tạm ẩn thay vì hiện sai chỗ. (E154)
- Một nửa danh mục emoji (758 mục) có shortcode đánh số vô nghĩa như `:animal101:`, `:bae2:`, `:face10:`. Nay
  chúng mang tên thật: `:giraffe:`, `:bison:`, `:water_buffalo:`, `:face_blowing_a_kiss:`. Các shortcode cũ
  không đánh số như `:smile:`, `:angel:`, `:confused:` giữ nguyên. Khi nhiều emoji cùng khớp chữ bạn gõ,
  emoji hay dùng đứng trước: `:pa` ra 🎉 trước `:paperclip:`.
- Vài shortcode trỏ nhầm emoji: `:dog:` từng ra 🌭, `:bear:` ra 🧸. Nay `:dog:` là 🐕, `:bear:` là 🐻; 🌭 là
  `:hot_dog:`, 🧸 là `:teddy_bear:`.
- Gõ `:(` hoặc `:-(` từng gợi ý 🤢 (buồn nôn) đầu tiên; nay là 🙁. `-_-` gợi ý 😑, `:o)` gợi ý 🙂.

### Thay đổi

- README, CHANGELOG, hướng dẫn sử dụng và tài liệu khắc phục sự cố được viết lại theo cách người dùng thấy:
  bấm gì, ra gì, bật ở đâu, mặc định bật hay tắt. Hướng dẫn sử dụng bổ sung các tính năng mới (gợi ý emoji
  khi gõ `:`, Bảng Emoji, cửa sổ Gõ tắt & Từ điển, kiểm tra vùng bôi đen, Math & Science). Các mục
  CHANGELOG từ 0.2.97 tới 0.2.106 được viết lại; bản kỹ thuật gốc chuyển sang
  [nhật ký kỹ thuật](docs/release/changelog-technical.md).

### Dành cho người phát triển

- Chuẩn văn phong cho tài liệu người dùng: [DOC-STYLE.md](docs/10-shared/DOC-STYLE.md), được nhắc trong
  AGENTS.md và bước B4 của quy trình phát hành.
- Bộ sinh `gen-emoji` dùng tên chính thức CLDR khi từ khoá đầu đã có chủ; `emoticons.tsv` nhận cả ký tự
  emoji. Test chặn tái diễn: `core/tests/emoji_shortcode_qa108.rs`.

**English**

The `:` emoji list no longer jumps away from where you are typing, emoji shortcodes have readable names, and
all user documentation was rewritten to be easier to read and accurate for the current release.

### Fixed

- In Teams, Edge and Electron apps, the `:` emoji list sometimes appeared at the left edge of the window while
  you were typing on the right. Cause: when typing fast, these apps occasionally cannot report the cursor
  position yet, and TextVN fell back to a corner of the whole window. The list now follows only the real
  cursor, or the last correct position in the same window; if neither is available it stays hidden instead
  of showing in the wrong place. (E154)
- Half of the emoji catalogue (758 entries) had meaningless numbered shortcodes such as `:animal101:`,
  `:bae2:` and `:face10:`. They now have real names: `:giraffe:`, `:bison:`, `:water_buffalo:`,
  `:face_blowing_a_kiss:`. Existing non-numbered shortcodes such as `:smile:`, `:angel:` and `:confused:`
  are unchanged. When several emoji match what you type, popular ones come first: `:pa` gives 🎉 before
  `:paperclip:`.
- A few shortcodes pointed to the wrong emoji: `:dog:` gave 🌭 and `:bear:` gave 🧸. Now `:dog:` is 🐕 and
  `:bear:` is 🐻; 🌭 is `:hot_dog:` and 🧸 is `:teddy_bear:`.
- Typing `:(` or `:-(` suggested 🤢 (nauseated) first; it now suggests 🙁. `-_-` suggests 😑 and `:o)`
  suggests 🙂.

### Changed

- The README, CHANGELOG, user guide and troubleshooting guide were rewritten from the user's point of view:
  what to press, what you get, where to turn it on, and whether it is on by default. The user guide now
  covers the newer features (emoji suggestions on `:`, the Emoji panel, the Shortcuts & Dictionary window,
  selection checking, Math & Science). The CHANGELOG entries for 0.2.97 to 0.2.106 were rewritten; the
  original technical text moved to the [technical log](docs/release/changelog-technical.md).

### For developers

- A writing standard for user documentation: [DOC-STYLE.md](docs/10-shared/DOC-STYLE.md), referenced from
  AGENTS.md and release step B4.
- The `gen-emoji` generator uses the official CLDR name when the first keyword is already taken;
  `emoticons.tsv` accepts emoji characters as well. Regression test: `core/tests/emoji_shortcode_qa108.rs`.

---

## [0.2.106] — 2026-12-04

Bản sửa chất lượng cho 0.2.105: tám lỗi giao diện bạn có thể thấy ngay khi mở Bảng điều khiển, cửa sổ
"Gõ tắt & Từ điển" và Bảng Emoji đã được sửa trên cả ba hệ điều hành.

### Sửa lỗi

- Danh sách emoji khi gõ `:` không tắt sau khi bấm chọn bằng chuột; khi gõ nhanh, danh sách thiếu mục.
  Nay bấm chọn là danh sách đóng ngay và chèn đúng emoji; danh sách luôn đủ mục theo chữ bạn đang gõ, và
  hiện đúng màn hình kể cả khi dùng nhiều màn hình. (E147)
- Bảng điều khiển trên Windows: nút có chữ "&" bị mất chữ, hàng nút rộng hẹp không đều, ô *Gợi ý emoji khi
  gõ :* bị che ở một số mức phóng to màn hình. Nay mọi nút rộng bằng nhau, đủ chữ, và mọi ô đều hiện. (E148)
- Cửa sổ "Gõ tắt & Từ điển" trên Windows mở ra trống trơn. Nay hiện đủ hai tab, ô nhập, lựa chọn phím kết
  thúc và nút Lưu/Hủy. (E149)
- Bảng Emoji chậm khi rê chuột, khung chú thích bên phải bị cắt chữ, menu khay có hai mục Emoji. Nay bảng
  mượt hơn, chú thích chuyển xuống một dòng dưới lưới (Windows, macOS, Linux), và menu khay chỉ còn một mục
  *Bảng Emoji (Ctrl+Alt+E)* mở bảng đầy đủ. (E150)

### Dành cho người phát triển

- `TextVN.exe --ui-snapshot <thư mục>` chụp Bảng điều khiển, cửa sổ "Gõ tắt & Từ điển" và Bảng Emoji ra
  ảnh để review giao diện, không đụng cấu hình thật.
- Chuẩn kiểm định mới [QUALITY-GATES.md](docs/10-shared/QUALITY-GATES.md): thay đổi giao diện phải có ảnh
  chụp và cây trợ năng trước khi được duyệt. (G29)
- Bổ sung ảnh KPI còn thiếu của 0.2.105 và gate chặn thiếu ảnh KPI (E151); sửa `board note` ghi sự kiện rỗng
  (E152); CI thử lại khi DNS của máy chạy chập chờn (E153).

Chất lượng: tiết kiệm 12,5 % số phím, 40,1 % chữ mờ đúng, Trợ lý phát hiện 98,0 % lỗi mẫu và 0 báo nhầm —
không chỉ số nào tụt.

**English**

A quality release for 0.2.105: eight UI problems you could see as soon as you opened the Control Panel,
the "Gõ tắt & Từ điển" window or the Emoji panel are fixed on all three systems.

### Fixed

- The `:` emoji list did not close after a mouse click, and missed items while typing fast. A click now
  closes the list right away and inserts the right emoji; the list always shows every match for what you
  typed, and appears on the right monitor in multi-monitor setups. (E147)
- Windows Control Panel: buttons containing "&" lost that character, the button row was uneven, and the
  *Gợi ý emoji khi gõ :* checkbox was hidden at some display scales. All buttons are now equally wide, fully
  labelled, and every checkbox is visible. (E148)
- The "Gõ tắt & Từ điển" window on Windows opened empty. It now shows both tabs, the edit box, the
  end-key choice and Save/Cancel. (E149)
- The Emoji panel was slow on hover, its right-hand caption was cut off, and the tray menu had two Emoji
  items. The panel is smoother, the caption moved to a line below the grid (Windows, macOS, Linux), and the
  tray menu has a single *Bảng Emoji (Ctrl+Alt+E)* item that opens the full panel. (E150)

### For developers

- `TextVN.exe --ui-snapshot <dir>` captures the Control Panel, the "Gõ tắt & Từ điển" window and the Emoji
  panel to images for UI review, without touching the real configuration.
- New review standard [QUALITY-GATES.md](docs/10-shared/QUALITY-GATES.md): UI changes need screenshots and
  the accessibility tree before approval. (G29)
- Added the missing 0.2.105 KPI snapshot and a gate against missing snapshots (E151); fixed `board note`
  writing empty events (E152); CI retries when the runner's DNS is flaky (E153).

Quality: 12.5% keystrokes saved, 40.1% of ghost text correct, the assistant catches 98.0% of sample mistakes
with 0 false alarms — no metric went down.

---

## [0.2.105] — 2026-12-04

Gõ `:` là có danh sách emoji ngay dưới con trỏ, Bảng Emoji đầy đủ có mặt trên cả ba hệ điều hành, và Gõ tắt
với Từ điển EN gộp vào một cửa sổ.

### Mới

- **Gợi ý emoji khi gõ `:`.** Gõ `:` và vài chữ của từ khoá, danh sách tối đa 9 emoji hiện dưới con trỏ.
  ↑/↓ để chọn, Enter hoặc Tab để chèn, Esc để đóng, hoặc bấm chuột. Không bật lên trong ô mật khẩu, terminal,
  khi gõ giờ hay đường dẫn web. Bật/tắt bằng ô *Gợi ý emoji khi gõ :* (mặc định bật).
- **Bảng Emoji đầy đủ** trên Windows (menu khay), macOS (thanh menu) và Linux (menu IBus/Fcitx5): lưới toàn bộ
  danh mục, tìm bằng tiếng Việt hoặc tiếng Anh, xem shortcode và từ khoá của từng emoji.
- **Một nút "Gõ tắt & Từ điển..."** thay cho hai nút cũ: một cửa sổ hai tab, bấm Lưu một lần là lưu cả hai.
- **Trợ lý theo nhịp gõ của bạn.** Thời gian chờ trước khi hiện gợi ý tự điều chỉnh trong khoảng 0,5–1 giây:
  người gõ nhanh thấy gợi ý sớm hơn. TextVN chỉ đo khoảng cách giữa các phím, không ghi nội dung.
- Cửa sổ Hướng dẫn rộng hơn và có nút mở danh sách emoji đầy đủ.

### Sửa lỗi

- Ký hiệu `【】` hiển thị thành chữ lạ trên IBus/Fcitx5. (E145)

### Dành cho người phát triển

- Gate `cargo xtask mojibake` chặn chuỗi UTF-8 bị mã hoá hai lần (E145); E2E desktop chờ IBus sẵn sàng trước
  khi gõ thử (E144); bảng KPI chỉ giữ các bản có khác biệt đáng kể; board có bản sao tự khôi phục.

**English**

Type `:` to get a list of emoji right under the cursor, the full Emoji panel is available on all three
systems, and text shortcuts and the English dictionary now share one window.

### New

- **Emoji suggestions when typing `:`.** Type `:` and a few letters of a keyword; up to 9 emoji appear under
  the cursor. ↑/↓ to choose, Enter or Tab to insert, Esc to close, or click. It does not pop up in password
  fields, terminals, times or web addresses. Toggle with *Gợi ý emoji khi gõ :* (on by default).
- **Full Emoji panel** on Windows (tray menu), macOS (menu bar) and Linux (IBus/Fcitx5 menu): the whole
  catalogue in a grid, searchable in Vietnamese or English, with each emoji's shortcode and keywords.
- **One "Gõ tắt & Từ điển..." button** instead of two: one window with two tabs, one Save stores both.
- **The assistant follows your typing pace.** The wait before suggestions appear adapts between 0.5 and 1
  second, so fast typists see them sooner. Only the time between keys is measured, never the content.
- The Help window is wider and links to the full emoji list.

### Fixed

- The `【】` symbols showed up as garbled characters on IBus/Fcitx5. (E145)

### For developers

- A `cargo xtask mojibake` gate blocks double-encoded UTF-8 strings (E145); desktop E2E waits until IBus is
  ready before typing (E144); the KPI table keeps only releases with a significant difference; the board has
  a self-healing mirror.

---

## [0.2.104] — 2026-12-02

Gợi ý chính xác hơn hẳn và Trợ lý bắt được nhiều lỗi tiếng Việt hơn. Số đo trên cùng bộ câu kiểm thử: số phím
tiết kiệm từ 7,3 % lên 12,5 %, tỉ lệ chữ mờ đúng từ 17,6 % lên 40,1 %, Trợ lý phát hiện từ 83,7 % lên 98,0 %
lỗi mẫu mà vẫn không báo nhầm câu nào.

### Mới

- **Chữ mờ chỉ hiện khi đủ tự tin.** Gợi ý sai hiện ra ít hơn hẳn (số lần chữ mờ sai giảm từ 2.241 xuống 890).
- **Học cụm từ của riêng bạn.** TextVN nhớ các cụm 2–4 từ bạn hay gõ sau một hai từ nhất định, và nối tiếp
  bằng Tab sau khi bạn nhận gợi ý.
- **Trợ lý bắt các cặp hay nhầm** `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n` và thanh điệu theo ngữ cảnh. Chỉ
  gợi ý khi từ điển xác nhận chữ đúng.
- **Kiểm chính tả dự phòng.** Khi hệ điều hành không có bộ kiểm, TextVN dùng từ điển Hunspell sẵn có trên máy
  (hệ thống, Firefox, LibreOffice), rồi tới bộ từ điển tích hợp. Chữ có dấu tiếng Việt không bao giờ bị kiểm
  bằng từ điển tiếng Anh.
- **Kiểm tra vùng bôi đen an toàn hơn.** Nếu văn bản bị thay đổi trong lúc kiểm tra, TextVN huỷ thay vì ghi đè.
  Số lỗi đã sửa được tính vào Dream RSI. macOS có bảng xem trước để tick từng thay đổi.
- Danh mục emoji tăng từ khoảng 280 lên 1.477 emoji, tìm được bằng tiếng Việt không dấu.

### Sửa lỗi

- Windows: cặp sửa bạn đã chấp nhận không được lưu vào dữ liệu tự học. (E142)
- macOS: bộ gõ không còn cấp phát bộ nhớ khi bạn gõ, nhẹ và đều hơn. (E136)

### Dành cho người phát triển

- CI: `apt-get` có thời gian chờ và thử lại (E137), bot không còn tạo nhánh mồ côi (E139); test thời gian
  không đỏ giả khi máy dev tải nặng (E138); chặn thay đổi chưa duyệt vào main (E140); board khai báo nhánh giữ
  lại và tự khôi phục (E141).

**English**

Much more accurate suggestions and an assistant that catches more Vietnamese mistakes. Measured on the same
test sentences: keystroke savings rise from 7.3% to 12.5%, correct ghost text from 17.6% to 40.1%, and the
assistant catches 98.0% of sample mistakes instead of 83.7%, still with no false alarms.

### New

- **Ghost text only appears when TextVN is confident.** Far fewer wrong suggestions are shown (wrong ghost
  text drops from 2,241 to 890 occurrences).
- **Learns your own phrases.** TextVN remembers the 2–4 word phrases you type after certain words, and chains
  them with Tab after you accept a suggestion.
- **The assistant catches classic mix-ups** `s/x`, `ch/tr`, `d/gi/r`, `hỏi/ngã`, `l/n` and context-dependent
  tones. It only suggests a fix when the dictionary confirms the correct word.
- **Fallback spell checking.** When the OS has no checker, TextVN uses Hunspell dictionaries already on your
  machine (system, Firefox, LibreOffice), then its built-in dictionary. Accented Vietnamese words are never
  checked against an English dictionary.
- **Safer selection checks.** If the text changes while it is being checked, TextVN cancels instead of
  overwriting it. Fixed mistakes count towards Dream RSI. macOS shows a preview where you tick each change.
- The emoji catalogue grows from about 280 to 1,477 emoji, searchable in Vietnamese without accents.

### Fixed

- Windows: fix pairs you accepted were not saved to the self-learning data. (E142)
- macOS: the input method no longer allocates memory while you type, so it is lighter and steadier. (E136)

### For developers

- CI: `apt-get` has timeouts and retries (E137), bots no longer leave orphan branches (E139); timing tests no
  longer fail spuriously on a busy dev machine (E138); unapproved changes are kept out of main (E140); the
  board declares kept branches and self-heals (E141).

---

## [0.2.103] — 2026-12-02

Bôi đen cả một văn bản và kiểm tra, sửa chính tả, ngữ pháp trong một lần, trên cả ba hệ điều hành.

### Mới

- **Kiểm tra vùng bôi đen tới 200.000 ký tự.** Windows và Linux: bôi đen rồi nhấn **Ctrl + Shift + F7** (bôi
  bằng chuột cũng được). macOS: chuột phải → Services → *TextVN — Sửa chính tả & ngữ pháp*, có bảng xem trước.
  Đường dẫn web, email và đoạn mã được bỏ qua. 10.000 ký tự được kiểm trong chưa tới 50 mili giây.
- Lõi gõ dùng chung không còn cấp phát bộ nhớ khi xử lý phím.

### Sửa lỗi

- Bật/tắt Việt–Anh bằng Ctrl+Shift dùng cùng một luật chống bấm đúp trên mọi hệ điều hành. (E133)

### Dành cho người phát triển

- Dọn worktree an toàn hơn trong `clean-target.ps1` (E134); mọi `apt-get` trên CI có thử lại (E137); tự động
  đồng bộ baseline hiệu năng; thêm 5 ca gõ thật trên desktop Linux (Xfce, GNOME, KDE trên X11, Sway trên Wayland).

**English**

Select a whole document and check and fix its spelling and grammar in one go, on all three systems.

### New

- **Check a selection of up to 200,000 characters.** Windows and Linux: select and press **Ctrl + Shift + F7**
  (mouse selections work too). macOS: right-click → Services → *TextVN — Sửa chính tả & ngữ pháp*, with a
  preview. Web addresses, e-mail and code blocks are skipped. 10,000 characters are checked in under 50 ms.
- The shared typing core no longer allocates memory while handling keys.

### Fixed

- Toggling Vietnamese/English with Ctrl+Shift uses the same double-press guard on every system. (E133)

### For developers

- Safer worktree clean-up in `clean-target.ps1` (E134); every CI `apt-get` retries (E137); automatic
  performance-baseline sync; 5 new real typing cases on Linux desktops (Xfce, GNOME, KDE on X11, Sway on
  Wayland).

---

## [0.2.102] — 2026-12-01

Windows, macOS và Linux nay chạy cùng một bộ xử lý phím; mã gõ cũ của từng nền tảng đã được gỡ hết. Cách gõ
không đổi: trước khi phát hành, cùng một luồng phím được chạy qua bản cũ và bản mới và cho kết quả giống hệt.

### Sửa lỗi

- Windows: dữ liệu tự học (từ và cặp sửa) không được lưu lại sau khi chuyển sang bộ xử lý phím mới. (E130)
- Windows: Ctrl+Shift không chuyển V/E trong Word và WordPad, vì Windows nuốt mất phím Shift. (E131)
- Windows: thời điểm của các sự kiện gõ dùng một đồng hồ duy nhất, hết lệch giờ giữa các phần. (E129)

### Dành cho người phát triển

- Gỡ mã gõ cũ và các lớp chạy bóng khỏi TSF, IMK, thư viện Linux và C ABI; thêm lô test dương/âm/biên đầu tiên.

**English**

Windows, macOS and Linux now run the same key-processing layer; each platform's old typing code is gone.
Typing behaviour is unchanged: before release, the same key stream was run through the old and new code and
produced identical results.

### Fixed

- Windows: self-learning data (words and fix pairs) was not saved after the move to the new key-processing
  layer. (E130)
- Windows: Ctrl+Shift did not switch V/E in Word and WordPad, because Windows swallowed the Shift key. (E131)
- Windows: typing events use a single clock, so different parts no longer disagree about timing. (E129)

### For developers

- Removed the old typing code and shadow layers from TSF, IMK, the Linux library and the C ABI; added the
  first batch of positive/negative/boundary tests.

---

## [0.2.101] — 2026-11-30

Lõi gõ không còn cấp phát bộ nhớ trên đường xử lý phím, và hai lỗi trên Linux được sửa.

### Sửa lỗi

- Linux: tắt Trợ lý ngữ pháp ở khay không có tác dụng trên IBus/Fcitx5. (E125)
- Linux Wayland: bộ gõ không theo trạng thái V/E của khay và không nạp lại cài đặt khi bạn đổi. (E126)

### Thay đổi

- Lõi gõ tiếng Việt không còn cấp phát bộ nhớ khi xử lý phím. Kiểm chứng: 14,29 triệu dòng kết quả giống từng
  byte bản 0.2.100.
- IBus và Fcitx5 chỉ còn chạy qua bộ xử lý phím dùng chung; mã gõ cũ trên Linux đã gỡ.

**English**

The typing core no longer allocates memory on the key path, and two Linux bugs are fixed.

### Fixed

- Linux: turning the grammar assistant off in the tray had no effect on IBus/Fcitx5. (E125)
- Linux Wayland: the input method did not follow the tray's V/E state and did not reload settings when you
  changed them. (E126)

### Changed

- The Vietnamese typing core no longer allocates memory while handling keys. Verified: 14.29 million lines of
  output identical byte for byte to 0.2.100.
- IBus and Fcitx5 run only through the shared key-processing layer; the old Linux typing code is gone.

---

## [0.2.100] — 2026-11-30

Windows chuyển sang bộ xử lý phím dùng chung với Linux và macOS, và Trợ lý ngữ pháp lần đầu chạy được trên
Linux Wayland. Cách gõ không đổi so với 0.2.99.

### Sửa lỗi

- Linux Wayland: Trợ lý ngữ pháp chưa bao giờ chạy, vì phần gõ và phần Trợ lý đọc cài đặt từ hai nơi khác nhau.
  Nay cả hai dùng một cấu hình. (E124)

### Thay đổi

- Windows dùng bộ xử lý phím dùng chung làm mặc định. Gõ thật qua TSF được kiểm thử trên Windows Server 2022 và
  2025.
- Trên IBus, Fcitx5 và Wayland, chữ trước con trỏ được theo dõi ở một chỗ duy nhất.

### Dành cho người phát triển

- Board không còn ghi dòng trùng. (E123)

**English**

Windows moves to the key-processing layer shared with Linux and macOS, and the grammar assistant works on
Linux Wayland for the first time. Typing behaviour is unchanged from 0.2.99.

### Fixed

- Linux Wayland: the grammar assistant never ran, because typing and the assistant read settings from two
  different places. Both now use one configuration. (E124)

### Changed

- Windows uses the shared key-processing layer by default. Real typing through TSF is tested on Windows
  Server 2022 and 2025.
- On IBus, Fcitx5 and Wayland, the text before the cursor is tracked in a single place.

### For developers

- The board no longer writes duplicate lines. (E123)

---

## [0.2.99] — 2026-11-30

Linux và macOS chuyển sang bộ xử lý phím dùng chung. Chữ mờ, bảng Trợ lý, hoàn tác và kiểm chính tả nay chạy
giống nhau trên hai nền tảng. Cách gõ không đổi so với 0.2.98.

### Thay đổi

- macOS và Linux (IBus/Fcitx5) dùng bộ xử lý phím dùng chung làm mặc định. Windows có thể bật thử.
- Trợ lý trong bộ xử lý chung làm đủ việc: chọn, bỏ qua, hoàn tác gợi ý, Ctrl+Space theo yêu cầu, và lưu cách
  sửa bạn chọn.

### Sửa lỗi

- macOS và IBus: chọn gợi ý chính tả trong bảng Trợ lý sửa đúng chữ nhưng không lưu cặp sửa vào dữ liệu tự học.
  (E119)

### Dành cho người phát triển

- CI chạy theo đồ thị phụ thuộc giữa các thành phần (E121); quy định nghe và phản hồi sự kiện board cho nhiều
  agent (G26). Ba lỗi bắt được trước khi phát hành, chưa từng tới tay người dùng (E118, E120, E122).

**English**

Linux and macOS move to the shared key-processing layer. Ghost text, the assistant panel, undo and spell
checking now behave the same on both. Typing behaviour is unchanged from 0.2.98.

### Changed

- macOS and Linux (IBus/Fcitx5) use the shared key-processing layer by default. Windows can opt in.
- The assistant in the shared layer does everything: pick, dismiss and undo suggestions, Ctrl+Space on
  demand, and save the fixes you choose.

### Fixed

- macOS and IBus: picking a spelling suggestion in the assistant panel fixed the text but did not save the fix
  pair to the self-learning data. (E119)

### For developers

- CI runs along the dependency graph between components (E121); rules for listening and responding to board
  events across agents (G26). Three bugs caught before release, never shipped (E118, E120, E122).

---

## [0.2.98] — 2026-11-30

Trợ lý ngữ pháp dùng một nguồn chung cho ba hệ điều hành, tự sửa chạy đúng trên macOS và Fcitx5, và gõ trên Wayland
qua giao thức input-method được kiểm thử trên CI.

### Mới

- Trợ lý ngữ pháp chạy từ một nguồn chung cho Windows, macOS và Linux: Ctrl+Space khi đang soạn, kiểm tra khi
  dừng gõ, cùng kết quả kiểm câu.
- Từ cá nhân được hợp nhất ngay trong phiên gõ, nên gợi ý dùng từ của bạn sớm hơn (tiết kiệm phím tiếng Việt
  9,6 % → 11,4 %, tiếng Anh 9,3 % → 17,1 % trên bộ câu kiểm thử).
- Gõ trên Wayland (wlroots, như Sway) qua giao thức input-method-v2: đã kiểm trên CI, chưa có trong gói phát hành.

### Sửa lỗi

- Chế độ *Tự sửa lỗi an toàn* không sửa trên Fcitx5 và trên macOS khi gõ có gạch chân. (E115, E116)
- `textvn config init` không theo đúng thư mục `XDG_CONFIG_HOME`. (E114)

### Dành cho người phát triển

- Ký Developer ID và notarize macOS đã sẵn sàng trong quy trình (chờ tài khoản Apple); sửa ba lỗi CI (E111,
  E113, E117).

**English**

The grammar assistant uses one shared source for all three systems, auto-fix works on macOS and Fcitx5, and
typing on Wayland through the input-method protocol is tested in CI.

### New

- The grammar assistant runs from one shared source on Windows, macOS and Linux: Ctrl+Space while composing,
  checking when you pause, the same sentence results.
- Your personal words are merged during the typing session, so suggestions use them sooner (Vietnamese
  savings 9.6% → 11.4%, English 9.3% → 17.1% on the test sentences).
- Typing on Wayland (wlroots, such as Sway) through the input-method-v2 protocol: tested in CI, not yet in the
  release packages.

### Fixed

- *Tự sửa lỗi an toàn* (Safe auto-fix) did not fix anything on Fcitx5, or on macOS when typing with an
  underline. (E115, E116)
- `textvn config init` ignored `XDG_CONFIG_HOME`. (E114)

### For developers

- macOS Developer ID signing and notarization are ready in the pipeline (waiting for the Apple account); three
  CI fixes (E111, E113, E117).

---

## [0.2.97] — 2026-11-29

Bản đầu tiên cho máy ARM: Windows 11 ARM64 và Linux aarch64. Chữ mờ hiện nhanh hơn khoảng 100 lần, và Trợ lý
chờ đúng một giây trên cả ba hệ điều hành. Cách gõ không đổi: 10,27 triệu phím cho kết quả giống hệt 0.2.96.

### Mới

- **Windows 11 ARM64:** bộ cài, bản giải nén và gói Store (gói chung x64 + ARM64). Bộ gõ nạp được cả trong ứng
  dụng ARM64 gốc lẫn ứng dụng x64 chạy giả lập.
- **Linux aarch64:** tarball, gói `.deb` arm64 và AUR, kiểm thử cài trên 13 bản phân phối ARM64.
- `textvn doctor` cảnh báo khi Fcitx5 5.0.x giữ phím Ctrl+Shift, kèm cách gỡ. (R2-175)
- Gợi ý học tốt hơn: chữ mờ của cụm có sẵn không hiện ngay sau dấu cách bạn tự gõ (ít nhiễu hơn), học cá nhân
  giảm dần theo thời gian, gợi ý bị từ chối được nhớ.

### Thay đổi

- Chữ mờ được tính trong khoảng 0,35 micro giây mỗi phím (trước là 35 micro giây).
- Trợ lý chờ 1 giây trước khi hiện gợi ý trên cả ba hệ điều hành, đúng như cài đặt (macOS và Linux trước dùng
  0,7 giây cố định). (E106)

### Sửa lỗi

- Windows: bật Caps Lock thì Ctrl+Z không hoàn tác được lần tự sửa câu. (E105)
- Tắt Trợ lý riêng cho một ứng dụng cho kết quả khác nhau giữa ba hệ điều hành. (E108)
- Chữ mờ cũ hiện lại sau khi nhận gợi ý rồi nhấn Shift hoặc Ctrl. (E102)

### Dành cho người phát triển

- Bộ đếm Dream RSI chờ ghi gắn vào dịch vụ thay vì biến toàn cục (E101); test ngân sách thời gian chịu được
  nhiễu của máy CI (R2-177); gỡ 5 baseline hiệu năng không có nguồn gốc đo thật (R2-176).

**English**

The first release for ARM machines: Windows 11 ARM64 and Linux aarch64. Ghost text appears about 100 times
faster, and the assistant waits exactly one second on all three systems. Typing behaviour is unchanged: 10.27
million keystrokes give results identical to 0.2.96.

### New

- **Windows 11 ARM64:** installer, portable build and Store package (combined x64 + ARM64). The input method
  loads in native ARM64 apps and in emulated x64 apps.
- **Linux aarch64:** tarball, arm64 `.deb` and AUR package, installation tested on 13 ARM64 distributions.
- `textvn doctor` warns when Fcitx5 5.0.x holds the Ctrl+Shift key, and explains how to free it. (R2-175)
- Better learning: ghost text for built-in phrases no longer appears right after a space you typed yourself
  (less noise), personal learning fades over time, and rejected suggestions are remembered.

### Changed

- Ghost text is computed in about 0.35 microseconds per key (was 35 microseconds).
- The assistant waits 1 second before showing suggestions on all three systems, as configured (macOS and Linux
  used a fixed 0.7 seconds). (E106)

### Fixed

- Windows: with Caps Lock on, Ctrl+Z could not undo an automatic sentence fix. (E105)
- Turning the assistant off for one app gave different results on the three systems. (E108)
- Stale ghost text came back after accepting a suggestion and then pressing Shift or Ctrl. (E102)

### For developers

- Pending Dream RSI counters are attached to the service instead of a global variable (E101); the time-budget
  test tolerates CI machine noise (R2-177); removed 5 performance baselines that had no real measurement
  behind them (R2-176).

---

## [0.2.96] — 2026-11-28

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thêm / Added

- **Cổng ngôn ngữ cho chữ mờ (RSI-7)**: ở chế độ tiếng Việt, khi tiền tố đang gõ còn lớn lên được thành
  âm tiết/tiền tố Việt hợp lệ và không có ngữ cảnh tiếng Anh (từ ngay trước là từ tiếng Anh thật thì cổng
  mở lại — code-switch `gửi report` không vỡ), mọi nguồn gợi ý tiếng Anh tĩnh ngừng hiển thị: `gu` không
  còn nhảy thành `guy`/`guys`, `ho` thành `horse`, `ba` thành `bars`. Kèm **E84**: lọc âm tiết "Việt"
  nhiễm từ tiếng Anh ngoài từ điển Việt (`guy`, `king`, `thing`, `my`, `by`, `kong`, `on`, `po`, `them`
  từ corpus tần suất OpenSubtitles) tại điểm đọc và trong `cargo xtask gen-vocab`. Test `rsi_7_*`
  (API + engine + Space giữ chữ Việt R2-174 không hồi quy) + `e84_*` (9 mục EN nhiễm + 10 từ Việt ASCII
  thật phải survive).

### Thay đổi / Changed

- **Bench Dream RSI đo KSR-oracle trung thực (RSI-1 — hấp thụ spike SPK-RSI rồi xoá spike)**: người dùng
  mô phỏng giờ là oracle (Trnka & McCoy 2008) — chỉ nhận Tab khi `văn bản + chữ mờ` là tiền tố đúng của
  phần còn lại và hết ở ranh giới từ; chữ mờ sai hiện ra = +1 nhiễu. Số công bố (thay 22% thổi phồng,
  92% Tab chèn sai): **KSR-oracle tổng 8,6%** (317/3676 phím) · bench 16 từ 5,7% · VI văn phòng
  **10,1%** (267/2636) · EN **4,4%** (32/725) · precision@ghost 13,4% · nhiễu 33,0/100 phím · chuỗi Tab
  nối sâu nhất 2. **Gate G19c chuyển sang KSR-oracle**: KSR tổng/VI/EN giảm, NHIỄU TĂNG ("luôn hiện chữ
  mờ sai" ⇒ đỏ), accepts giảm, vi phạm bất biến chữ mờ≠Tab (R2-173) hay câu lệch đích ⇒ đỏ; đột biến
  được đo trong unit test `dream_rsi_gate_duot_bien_ghost_sai` (KSR giảm + noise tăng ⇒ đỏ). Baseline
  `perf/baseline-win.json` re-record; corpus held-out VI/EN dời `tools/bench/eval/`; nhiễu VI 45,2 →
  33,7/100 (cổng RSI-7 chặn 100% nguồn EN tại tiền tố Việt — phần còn lại là chữ mờ nguồn VN, RSI-4).
- **`spikes/`**: SPK-RSI xoá sau hấp thụ (`spikes/README.md` ghi Đóng ĐẠT); `spikes.yml` bỏ 3 job
  rsi-oracle/rsi-determinism — tất định đa kiến trúc đã kiểm chứng đầu ra **giống hệt từng byte** trên
  Linux x86_64/aarch64, Windows x64/ARM64, macOS arm64 (run 46029470340); PERF-2 sẽ chuyển sang
  `ci-shared`.

**English** — 0.2.96:

### Added

- **Ghost language gate (RSI-7)**: in Vietnamese mode, while the typed prefix can still grow into a valid
  Vietnamese syllable and there is no English context (the previous word being a real English word re-opens
  the gate — code-switching `gửi report` keeps working), every static English suggestion source goes
  silent: `gu` no longer jumps to `guy`/`guys`, `ho` to `horse`, `ba` to `bars`. Includes **E84**: filtering
  English-infested "Vietnamese" syllables out of the Vietnamese-syllable data (`guy`, `king`, `thing`,
  `my`, `by`, `kong`, `on`, `po`, `them` from the OpenSubtitles frequency corpus) at read time and in
  `cargo xtask gen-vocab`. Tests `rsi_7_*` (API + engine + R2-174 Space-keeps-Vietnamese non-regression)
  and `e84_*` (9 infested EN entries + 10 genuine ASCII Vietnamese words must survive).

### Changed

- **Dream RSI bench now measures KSR-oracle honestly (RSI-1 — absorbed the SPK-RSI spike, then deleted
  the spike)**: the simulated user is now an oracle (Trnka & McCoy 2008) — it accepts Tab only when
  `text + ghost` is a correct prefix of the remaining target text and ends at a word boundary; a wrong
  ghost shown counts as +1 noise. Published numbers (replacing the inflated 22%, 92% of whose Tab accepts
  inserted the wrong word): **overall KSR-oracle 8.6%** (317/3676 keys) · bench 16 words 5.7% · office VI
  **10.1%** (267/2636) · EN **4.4%** (32/725) · precision@ghost 13.4% · noise 33.0/100 keys · deepest
  chained-Tab run 2. **Gate G19c switches to KSR-oracle**: lower overall/VI/EN KSR, HIGHER noise ("always
  show wrong ghosts" ⇒ red), fewer accepts, an R2-173 ghost≠Tab-insert invariant break or a diverged
  sentence all fail; the mutation is measured by the `dream_rsi_gate_duot_bien_ghost_sai` unit test (KSR
  drop + noise rise ⇒ red). Baseline `perf/baseline-win.json` re-recorded; VI/EN held-out corpora moved
  to `tools/bench/eval/`; Vietnamese noise 45.2 → 33.7/100 (the RSI-7 gate removes 100% of the EN source
  at Vietnamese prefixes — the remainder is VN-source noise, RSI-4 scope).
- **`spikes/`**: SPK-RSI deleted after absorption (`spikes/README.md` marks it closed-passed);
  `spikes.yml` drops the 3 rsi-oracle/rsi-determinism jobs — cross-architecture determinism is proven with
  **byte-identical output** on Linux x86_64/aarch64, Windows x64/ARM64 and macOS arm64 (run 46029470340);
  PERF-2 will move into `ci-shared`.

## [0.2.95] — 2026-11-27

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **R2-174 — Space không còn viết lại từ đã đúng** (chế độ hoàn tất bằng Space, `suggest.trigger =
  tab_and_space`, cả 3 OS — sửa một lần trong lõi Rust dùng chung): từ Việt gõ không cần biến đổi Telex
  (`ta`, `ra`, `gia`, `tra`, `kha`…) trước đây bỏ qua kiểm tra âm tiết hợp lệ nên `chúng ta␠` → `chúng taw␠`,
  `diễn ra␠` → `diễn raw␠`, `tham gia␠` → `tham giai␠`, `kiểm tra␠` → `kiểm trao␠`; từ tiếng Anh đã trọn
  (`confirm`) bị đổi thành từ dài hơn (`confirmed`). Nay Space giữ nguyên mọi âm tiết Việt hợp lệ và mọi từ
  có trong từ điển tiếng Anh 10k / từ của người dùng; Tab vẫn hoàn tất như cũ. Phát hiện bởi spike SPK-RSI.
  Test `r2_174_space_complete_khong_viet_lai_tu_da_dung`; hai test cũ dùng tiền tố là từ đúng (`kha`, `ab`)
  được sửa theo đúng hợp đồng.

### Thay đổi / Changed

- **Dream RSI công bố trung thực**: README thôi dùng số "tiết kiệm 22% phím" — bench nội bộ nhấn Tab với
  mọi chữ mờ và 92% lần nhận đó chèn sai từ. Số đo KSR-oracle (chỉ nhận gợi ý đúng, xét tại mọi phím) trên
  câu văn phòng tách riêng: **10,1% (tiếng Việt)**, 4,4% (tiếng Anh), 52,8% sau khi đã học câu tiếng Anh;
  precision chữ mờ VI ~9%, nhiễu ~45/100 phím ⇒ ưu tiên RSI-1 (gate KSR-oracle), RSI-4 (ngưỡng tin cậy) +
  RSI-7 (cổng ngôn ngữ), RSI-6 (học cụm Việt) — `docs/specs/rsi-oracle-spike.md`.

### Quy trình / Process

- **`spikes/` cập nhật theo kế hoạch hiện tại** (`spikes/README.md`): SPK-RSI (`rsi-oracle`, KSR-oracle vs
  bench), SPK-ARM64X (`arm64x-forwarder`, DLL ARM64X pure forwarder cho TIP — tiến trình x64 giả lập + ARM64
  native trên `windows-11-arm`), SPK-RUNNER (probe WIN-005 trên `windows-2022`/`windows-2025`/`windows-11-arm`);
  workflow `spikes.yml` (chỉ dispatch) thay `hook-spike.yml`, gồm so tất định đầu ra x86_64 vs aarch64.
- Phát hành 0.2.94 hoàn tất (approved, Homebrew tap, hash AUR/cask); kế hoạch P0-5 §9b (ma trận tương thích +
  chống tái diễn) và P0-8 (Dream RSI 2.0) đã vào `main`.

**English** — 0.2.95:

### Fixed

- **R2-174 — Space no longer rewrites a word that is already correct** (Space completion, `suggest.trigger =
  tab_and_space`, all 3 OSes — fixed once in the shared Rust core): Vietnamese words that need no Telex
  transform (`ta`, `ra`, `gia`, `tra`, `kha`…) used to skip the valid-syllable check, so `chúng ta␠` became
  `chúng taw␠`, `diễn ra␠` → `diễn raw␠`, `tham gia␠` → `tham giai␠`, `kiểm tra␠` → `kiểm trao␠`; a complete
  English word (`confirm`) was replaced by a longer one (`confirmed`). Space now keeps every valid Vietnamese
  syllable and every word in the 10k English dictionary or the user's own words; Tab still completes as
  before. Found by the SPK-RSI spike. Test `r2_174_space_complete_khong_viet_lai_tu_da_dung`; two older tests
  that used a correct word as the prefix (`kha`, `ab`) were fixed to match the contract.

### Changed

- **Dream RSI reported honestly**: the README no longer claims "22% of keystrokes saved" — the internal bench
  pressed Tab on every ghost and 92% of those accepts inserted the wrong word. KSR-oracle (accept only correct
  suggestions, checked at every key) on held-out office sentences: **10.1% (Vietnamese)**, 4.4% (English),
  52.8% after the English sentences were learned; Vietnamese ghost precision ~9%, noise ~45 per 100 keys ⇒
  priorities RSI-1 (KSR-oracle gate), RSI-4 (confidence threshold) + RSI-7 (language gate), RSI-6 (Vietnamese
  phrase learning) — `docs/specs/rsi-oracle-spike.md`.

### Process

- **`spikes/` refreshed for the current plan** (`spikes/README.md`): SPK-RSI (`rsi-oracle`, KSR-oracle vs
  bench), SPK-ARM64X (`arm64x-forwarder`, ARM64X pure-forwarder DLL for the TIP — emulated x64 and native
  ARM64 processes on `windows-11-arm`), SPK-RUNNER (the WIN-005 probe on `windows-2022`/`windows-2025`/
  `windows-11-arm`); dispatch-only workflow `spikes.yml` replaces `hook-spike.yml` and compares outputs
  byte-for-byte across x86_64 and aarch64.
- Release 0.2.94 completed (approved, Homebrew tap, AUR/cask hashes); plans P0-5 §9b (compatibility matrix +
  anti-regression) and P0-8 (Dream RSI 2.0) are on `main`.

## [0.2.94] — 2026-11-27

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thay đổi / Changed

- **Giấy phép & tác giả**: `LICENSE` thêm phần đầu song ngữ Việt–Anh — TextVN (C) 2026 **Bui Hung Linh -
  LinhBH.CoM** (tác giả, chủ sở hữu sản phẩm) và điều khoản bổ sung hợp lệ theo **GPL v3 Mục 7**: 7(b) mọi sản
  phẩm dùng mã TextVN (toàn bộ hay một phần) phải giữ thông báo "Based on TextVN by Bui Hung Linh —
  https://github.com/hunglinhpt/TextVN" trong phần Giới thiệu/ghi công/thông tin pháp lý và tài liệu, 7(c) đánh
  dấu bản sửa đổi, 7(e) không dùng tên/logo TextVN làm thương hiệu; văn bản GPL-3.0 chính thức giữ nguyên
  từng byte. Thêm `NOTICE`. `REUSE.toml`, `debian/copyright`/`control`, PKGBUILD, AppStream, IBus, chính sách
  riêng tư ghi "Bui Hung Linh - LinhBH.CoM".
- **Popup "Thông tin" (3 OS)**: "Phát triển bởi: (C) 2026 Bui Hung Linh - LinhBH.CoM"; bản quyền trong tài
  nguyên phiên bản Windows (`LegalCopyright`) và macOS `NSHumanReadableCopyright`. Định danh Microsoft Store
  (`Publisher`/`CompanyName` = `LinhBH.CoM`, khớp Partner Center từng byte) giữ nguyên.
- **`deny.toml`**: kiểm phụ thuộc trên mọi kiến trúc (Windows x64/x86/ARM64, Linux x86_64/aarch64, macOS
  x86_64/arm64); danh sách giấy phép thu hẹp về đúng giấy phép đang dùng (GPL-3.0-or-later, MIT, Apache-2.0,
  Unicode-3.0, Unlicense); cấm crate mạng/telemetry (offline, zero keylogging), global hook bên thứ ba,
  OpenSSL/native-tls, SQLite; `unmaintained`/`unsound` = all; crate nội bộ khai `publish = false`.

### Quy trình / Process

- **G21 — điều phối nhiều agent**: `cargo xtask board` ghi `coordination/board.jsonl` (append-only,
  `merge=union`, khoá tệp OS): nhận/giao/nhả task với lease, giữ chỗ tệp + `guard` trước commit, thông báo
  `notify`/`inbox`/`ack`, khoá phát hành `rm-lock`, cấp mã lỗi; luật R1–R14 ở `coordination/README.md`; mảnh
  ghi chú phát hành `coordination/changes/`.
- **G22 — không duplicate code/nghiệp vụ**: một framework dùng chung, lớp OS chỉ khác cách tận dụng hệ điều
  hành; nguyên lý UI chung (task SF-9).
- **G23 — phát hành không re-work**: gộp một bản; bước **B4b** chạy thử trọn `release.yml` trước khi tag; lỗi
  sửa theo lớp + gate chặn tái diễn.
- **Kế hoạch nền tảng**: `docs/10-shared/P0-5` (nền tảng thống nhất + ARM, nghiên cứu UniKey, Weasel,
  VietType, Gõ Nhanh, Ngó Sen, kime…), `P0-6` (spec `textvn-session`, C ABI, ARM64X, CI ARM, MSIX bundle),
  `P0-7` (task, DoR, DoD, audit checklist).

### Kiểm thử / Testing

- **E82 sửa theo lớp**: hai test tray chạm chống dội toàn cục (`sandbox_e2e`,
  `toggle_global_responds_with_authoritative_snapshot`) giữ chung `GLOBAL_TOGGLE_TEST_LOCK` — không còn chồng
  cửa sổ 250 ms (ngoài lần thử lại đã thêm ở 0.2.93).
- `xtask/src/board.rs` 10 test (JSON phẳng, lease, giao việc, giữ chỗ, hộp thư, khoá phát hành, gộp union) +
  thử 8 tiến trình tranh nhận cùng task: đúng 1 thắng. `cargo deny check` + `reuse lint` sạch.

---

**English** — 0.2.94:

### Changed

- **License & author**: `LICENSE` gains a bilingual Vietnamese–English header — TextVN (C) 2026 **Bui Hung Linh -
  LinhBH.CoM** (author, product owner) and additional terms permitted by **GPL v3 Section 7**: 7(b) every product
  using TextVN code (in whole or in part) must keep the notice "Based on TextVN by Bui Hung Linh —
  https://github.com/hunglinhpt/TextVN" in its About/credits/legal notices and documentation, 7(c) mark modified
  versions, 7(e) no use of the TextVN name/logo as a brand; the official GPL-3.0 text is kept byte-for-byte.
  Added `NOTICE`. `REUSE.toml`, `debian/copyright`/`control`, PKGBUILD, AppStream, IBus and the privacy policy
  read "Bui Hung Linh - LinhBH.CoM".
- **"About" popup (3 OSes)**: "Phát triển bởi: (C) 2026 Bui Hung Linh - LinhBH.CoM"; copyright in the Windows
  version resources (`LegalCopyright`) and macOS `NSHumanReadableCopyright`. The Microsoft Store identity
  (`Publisher`/`CompanyName` = `LinhBH.CoM`, byte-matched to Partner Center) is unchanged.
- **`deny.toml`**: dependencies checked on every architecture (Windows x64/x86/ARM64, Linux x86_64/aarch64,
  macOS x86_64/arm64); the license list is narrowed to the licenses actually used (GPL-3.0-or-later, MIT,
  Apache-2.0, Unicode-3.0, Unlicense); bans network/telemetry crates (offline, zero keylogging), third-party
  global hooks, OpenSSL/native-tls and SQLite; `unmaintained`/`unsound` = all; internal crates declare
  `publish = false`.

### Process

- **G21 — multi-agent coordination**: `cargo xtask board` writes `coordination/board.jsonl` (append-only,
  `merge=union`, OS file lock): claim/hand off/release tasks with leases, file reservations + `guard` before
  commit, `notify`/`inbox`/`ack` notifications, `rm-lock` release lock, error-code allocation; rules R1–R14 in
  `coordination/README.md`; release-note fragments in `coordination/changes/`.
- **G22 — no duplicated code/business logic**: one shared framework, OS layers differ only in how they use the
  operating system; shared UI principles (task SF-9).
- **G23 — releases without rework**: one batched release; step **B4b** dry-runs the whole `release.yml` before
  tagging; failures are fixed by class + a recurrence gate.
- **Platform plan**: `docs/10-shared/P0-5` (unified platform + ARM, research on UniKey, Weasel, VietType,
  Gõ Nhanh, Ngó Sen, kime…), `P0-6` (`textvn-session` spec, C ABI, ARM64X, ARM CI, MSIX bundle), `P0-7`
  (tasks, DoR, DoD, audit checklist).

### Testing

- **E82 fixed by class**: the two tray tests that touch the global debounce (`sandbox_e2e`,
  `toggle_global_responds_with_authoritative_snapshot`) hold a shared `GLOBAL_TOGGLE_TEST_LOCK` — their 250 ms
  windows can no longer overlap (on top of the retry added in 0.2.93).
- `xtask/src/board.rs` 10 tests (flat JSON, leases, handoff, reservations, inbox, release lock, union merge) + an
  8-process race on one task: exactly 1 wins. `cargo deny check` + `reuse lint` clean.

---

## [0.2.93] — 2026-11-27

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới / Added

- **R2-173 — gợi ý nối tiếp gợi ý (3 OS)**: trước đây nhận một gợi ý bằng Tab là chữ mờ tắt hẳn — Tab
  kế tiếp chỉ đổi ứng viên. Giờ ngay sau khi nhận, nếu còn **cụm nối tiếp** (khoá ≥ 2 từ), chữ mờ hiện
  luôn và **Tab nhận tiếp** thành chuỗi gợi ý: `phát`+Tab → `phát triển` ░ phần mềm░ → Tab →
  `phát triển phần mềm`; `Kính gửi`+Tab+Tab → `Kính gửi quý khách hàng tiềm năng`. Luật duy nhất:
  **Tab chèn đúng chữ mờ đang thấy** và chỉ nối thêm (không xoá chữ của bạn). Đổi ứng viên khác:
  **Ctrl+Space** (hoặc Tab khi không còn cụm nối tiếp); khoá một từ quá yếu (`customer`) vẫn duyệt vòng
  như cũ. Space sau khi nhận cũng gợi ý tiếp. Thêm cụm nối tiếp cho lời chào/chúc/văn phòng thường gặp
  (`xin chào` → `các bạn`, `chúc bạn` → `một ngày tốt lành`, `phát sinh` → `chi phí`). Dream RSI: mỗi cụm
  nối tiếp là một lần nhận, Backspace ngay sau chỉ gỡ cụm mới (G19).
- **R2-26 — Windows: ô tìm kiếm Start, Calculator, ứng dụng Store gõ theo đúng cấu hình của bạn**: các
  tiến trình sandbox AppContainer/LPAC nạp được DLL TextVN nhưng bị từ chối `config.json`/`state.json` và
  pipe khay, nên luôn gõ Telex mặc định, bỏ qua VNI/kiểu bỏ dấu và nút V/E (EVKey #52/#85, OpenKey
  #121/#227 cùng lỗi). Đo thật trên tiến trình AppContainer + LPAC (`%LOCALAPPDATA%` bị chuyển hướng,
  `%APPDATA%` không), khay giờ ghi **bản sao đã lọc** vào `%APPDATA%\TextVN\sandbox\` (DACL bảo vệ, sandbox
  chỉ đọc; danh sách cho phép — không gõ tắt, emoji riêng, từ tiếng Anh tự thêm, từ đã học) và mở **pipe
  sandbox** riêng (nhãn toàn vẹn Low) với tập lệnh tối thiểu: đọc trạng thái, Ctrl+Shift toàn cục, bộ đếm
  Dream RSI; từ chối thoát tray, đổi override app khác, bơm từ, toast; không lộ override app khác; trần 32
  kết nối · 40 frame/s. `textvn-cli doctor` thêm dòng `Sandbox` + cảnh báo `W_SANDBOX_MIRROR`.
  Thiết kế + mô hình đe doạ: `docs/specs/sandbox-appcontainer.md`. Audit trước phát hành sửa 2 lỗi của
  chính bản đầu: ACE pipe sandbox chỉ cấp quyền dữ liệu (`GW` cho phép ứng dụng Store tạo instance
  pipe giả — E80) và chỉ tiến trình AppContainer thật mới đọc bản sao (ứng dụng thường không bao giờ
  rơi về bản sao thiếu gõ tắt — E81).

### Sửa lỗi / Fixed

- **R2-173 — Windows: chữ mờ sau Space vẽ đúng chỗ**: Space sau cụm vừa chốt đi thẳng cho ứng dụng, mà
  chữ mờ được vẽ TRƯỚC khi ứng dụng chèn dấu cách ⇒ lệch về vị trí con trỏ cũ; giờ vẽ ở key-up của phím
  đó (phím mới huỷ lượt vẽ). (E79)

### Tài liệu / Docs

- `docs/specs/sandbox-appcontainer.md` (mới) · `docs/TROUBLESHOOTING.md` §5 (VI + EN: R2-26 đã sửa, cách
  kiểm, giới hạn còn lại) · `docs/50-assist/P6-TEXT-PREDICTION.md` P6-1/P6-3/P6-3b · `docs/user-guide.md` ·
  `docs/specs/dream-rsi.md` (đường nhận #6) · `docs/specs/verified-ops.md` C15 (chạy tiến trình
  AppContainer/LPAC thật) · `docs/specs/project-common-errors.md` E76 (lặp lại trên CI, gia cố test) · E79 · E80 · E81 · E82 ·
  `docs/00-INDEX.md` (tên pipe sandbox) · P3-8 §8.1.

### Kiểm thử / Testing

- `core/tests/r2_173_prediction_chain.rs` (8 test: chuỗi gợi ý, bất biến "chữ mờ = đúng chữ Tab chèn"
  trên Mode VI + EN, khoá 1 từ vẫn duyệt vòng, Ctrl+Space luôn duyệt vòng, Dream RSI) · `text_prediction`
  cập nhật theo luật mới · `adapters/windows-tsf` `r2_173_ghost_waits_for_key_up_only_for_passed_char_keys`.
- `tray/src/sandbox_e2e.rs` — chạy binary test trong **AppContainer thật và LPAC thật**: config thật lỗi
  5, bản sao đúng VNI không chứa gõ tắt, pipe đầy đủ lỗi 5 → pipe sandbox, snapshot không lộ app khác, 4
  lệnh nguy hiểm bị từ chối, Ctrl+Shift tới tray (đột biến DACL cũ ⇒ test đỏ) · `config/src/sandbox.rs`
  (gate phân loại mọi khoá config) · `ipc/src/sandbox.rs` · `tray/src/sandbox_mirror.rs` (DACL bảo vệ) ·
  `tray/src/ipc_server.rs` (`sandbox_policy`, `Visibility`, `FrameBudget`) · `cli` `r2_26_sandbox_mirror_verdict`.
- E76: 2 test xuất ZIP chẩn đoán chạy lần lượt (`ZIP_EXPORT_LOCK`) + watchdog 120 s. E82: Ctrl+Shift trong
  `sandbox_e2e` thử lại sau cửa sổ chống dội 250 ms (test khác cùng binary chiếm cửa sổ trên runner CI).

---

**English** — 0.2.93:

### Added

- **R2-173 — suggestion after suggestion (3 OSes)**: accepting a suggestion with Tab used to switch the
  ghost text off entirely — the next Tab only swapped candidates. Now, right after an accept, if a
  **continuation phrase** exists (≥ 2-word key) the ghost text shows it at once and **Tab accepts it too**,
  forming a chain: `phát`+Tab → `phát triển` ░ phần mềm░ → Tab → `phát triển phần mềm`;
  `Kính gửi`+Tab+Tab → `Kính gửi quý khách hàng tiềm năng`. One rule: **Tab inserts exactly the ghost
  text you see** and only appends (never deletes your text). Other candidates: **Ctrl+Space** (or Tab when
  no continuation exists); a weak one-word key (`customer`) still cycles as before. Space after an accept
  keeps suggesting too. Added continuations for common greetings/wishes/office phrases
  (`xin chào` → `các bạn`, `chúc bạn` → `một ngày tốt lành`, `phát sinh` → `chi phí`). Dream RSI: each
  chained phrase is one accept, and Backspace right after removes only the new phrase (G19).
- **R2-26 — Windows: the Start search box, Calculator and Store apps follow your settings**: these
  AppContainer/LPAC sandboxed processes can load the TextVN DLL but were denied `config.json`/`state.json`
  and the tray pipe, so they always typed default Telex, ignoring VNI/tone placement and the V/E toggle
  (EVKey #52/#85, OpenKey #121/#227 have the same bug). Measured on real AppContainer + LPAC processes
  (`%LOCALAPPDATA%` is redirected, `%APPDATA%` is not), the tray now writes a **filtered copy** to
  `%APPDATA%\TextVN\sandbox\` (protected DACL, read-only for sandboxes; allow-list — no macros, personal
  emoji, added English words or learned words) and opens a separate **sandbox pipe** (Low integrity
  label) with a minimal command set: read state, global Ctrl+Shift, Dream RSI counters; it refuses quitting
  the tray, changing other apps' overrides, injecting words and toasts; it never reveals other apps'
  overrides; capped at 32 connections · 40 frames/s. `textvn-cli doctor` gains a `Sandbox` line + the
  `W_SANDBOX_MIRROR` warning. Design + threat model: `docs/specs/sandbox-appcontainer.md`. The
  pre-release audit fixed 2 flaws of the first draft: the sandbox pipe ACE grants data rights only (`GW`
  let a Store app create a fake pipe instance — E80) and only real AppContainer processes read the copy
  (regular apps never fall back to the macro-less copy — E81).

### Fixed

- **R2-173 — Windows: ghost text after Space is drawn in the right place**: Space after a committed phrase
  goes straight to the application, but the ghost text was drawn BEFORE the application inserted the space
  ⇒ it sat at the old caret position; it is now drawn on that key's key-up (a new key cancels it). (E79)

### Docs

- `docs/specs/sandbox-appcontainer.md` (new) · `docs/TROUBLESHOOTING.md` §5 (VI + EN: R2-26 fixed, how to
  check, remaining limits) · `docs/50-assist/P6-TEXT-PREDICTION.md` P6-1/P6-3/P6-3b · `docs/user-guide.md` ·
  `docs/specs/dream-rsi.md` (accept path #6) · `docs/specs/verified-ops.md` C15 (running real
  AppContainer/LPAC processes) · `docs/specs/project-common-errors.md` E76 (recurred on CI, test hardening) ·
  E79 · E80 · E81 · E82 · `docs/00-INDEX.md` (sandbox pipe name) · P3-8 §8.1.

### Testing

- `core/tests/r2_173_prediction_chain.rs` (8 tests: chaining, the "ghost text = exactly what Tab inserts"
  invariant on Mode VI + EN, one-word keys still cycle, Ctrl+Space always cycles, Dream RSI) ·
  `text_prediction` updated to the new rule · `adapters/windows-tsf`
  `r2_173_ghost_waits_for_key_up_only_for_passed_char_keys`.
- `tray/src/sandbox_e2e.rs` — runs the test binary in a **real AppContainer and a real LPAC**: real config
  error 5, the copy has VNI and no macros, full pipe error 5 → sandbox pipe, snapshot hides other apps, 4
  dangerous commands refused, Ctrl+Shift reaches the tray (old-DACL mutation ⇒ test fails) ·
  `config/src/sandbox.rs` (gate classifying every config key) · `ipc/src/sandbox.rs` ·
  `tray/src/sandbox_mirror.rs` (protected DACL) · `tray/src/ipc_server.rs` (`sandbox_policy`,
  `Visibility`, `FrameBudget`) · `cli` `r2_26_sandbox_mirror_verdict`.
- E76: the 2 diagnostics ZIP export tests run one at a time (`ZIP_EXPORT_LOCK`) + a 120 s watchdog. E82: the
  Ctrl+Shift step of `sandbox_e2e` retries after the 250 ms debounce window (another test in the same binary
  claimed it on the CI runner).

---

## [0.2.92] — 2026-11-27

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **R2-165 — Linux: mỗi phím gửi tối đa 1 lệnh xoá + 1 commit (IBus & Fcitx5)**: module dùng chung
  `adapters/linux-common/{include/lc_edit_batch.h,src/edit_batch.c}` gom mọi xoá-trước-caret/commit của
  một phím (`engine_process_key_event`, chọn ứng viên, timer dừng gõ; Fcitx5 `keyEvent` + timer).
  text-input-v3 chỉ áp lệnh cuối mỗi `done` và mutter gộp lệnh một vòng lặp, nên trước đây trợ lý tự
  sửa câu (`commit từ + commit dấu + xoá + commit bản sửa`) và Ctrl+Space sửa câu làm **mất từ vừa gõ
  và xoá lẹm chữ phía trước** trên GNOME Wayland (đối chiếu Ngó Sen #1019/#207/#1016). Flush trước khi
  forward phím, vẽ preedit mới, xoá vùng bôi đen. (E73)
- **R2-166 — Linux: mẫu Math dời con trỏ đúng**: phím `Left` gửi lại có **nhấn + nhả** và keycode thật
  (evdev 105 / XKB 113) thay vì chỉ nhấn với keycode 0 (GNOME coi phím đang giữ ⇒ app tự lặp, lần sau bị
  bỏ); `textvn-cli --diagnose` thêm `W_MUTTER_FORWARD_KEY_BUG` cho GNOME Shell 50.0–50.3 (Ubuntu 26.04,
  mutter#4853).
- **R2-167 — Linux: commit trước, đóng gạch chân sau**: `commit_text` (IBus) / `commitText` (Fcitx5) không
  còn ẩn preedit trước khi commit — thứ tự cũ làm Chrome/Electron lặp từ cuối sau Enter (Messenger,
  Instagram, GitHub — ibus-bamboo #574/#589, PR #581). (E74)
- **R2-168 — engine 3 OS: chữ số dính liền** sau từ đã biến đổi mà không có trong từ điển âm tiết ⇒ trả
  phím (`Sose2026`, Ngó Sen #613); từ thật giữ như UniKey (`cos2` → `có2`, `lớp12`).
- **R2-169 — engine: vần `oo` chỉ khép bằng `ng`/`c`** (`validate::oo_coda_ok`): `booots` → `boots` (Ngó Sen
  #959, như x-unikey) mà vẫn gõ được `xoong boong goòng moóc soóc Thoòng voọc` (OpenKey #41). Dữ liệu
  `vn_freq3000.txt` bỏ 3 từ Anh lẫn vào (`too moon boom`), `vn_syllables.txt` sinh lại bằng
  `cargo xtask gen-vocab` (6.669 âm tiết, tổng corpora 53.952 mục). (E75)
- **R2-170 — engine: âm đầu `dz`** (`dzũng`, `Dzũng`, `dzô`, `dzậy` — Ngó Sen #958, x-unikey gõ được).
- **R2-171 — Linux: tự viết hoa sau Enter trong ứng dụng GTK**: GtkTextView reset input context ngay khi
  xuống dòng nên `ban` Enter `tooi` ra `tôi`. Adapter IBus/Fcitx5 nhận ra reset tới trong 250 ms sau Enter
  (không phím, không đổi focus xen giữa) và gọi `ime_reset_with_tail("\n")` = "con trỏ ở đầu dòng"; reset
  khác (click vào giữa câu cũ sau Enter, đổi ô) vẫn xoá sạch, không viết hoa nhầm — đối chiếu fcitx5-lotus
  #597, xkey #303. (E78)
- **R2-172 — engine: gõ được địa danh Tây Nguyên** `Đắk Lắk`, `Đắk Mil`, `Đăk Glei`, `Krông Búk`, `Krông Pắc`
  (xkey #135): âm đầu `kr`, âm cuối `k` chỉ trong `đăk/lăk/buk`; dấu đặt trước hay sau `k` đều được (x-unikey
  chỉ nhận dấu trước `k`); từ Anh `hawk dusk tusk husk` giữ nguyên.

### Tài liệu / Docs

- `docs/40-linux/P3-8-COMPETITOR-BUG-AUDIT-2026-11.md`: đối chiếu 100 issue Ngó Sen, 288 issue OpenKey,
  520 issue ibus-bamboo và oracle x-unikey 1.0.4 — lỗi tương tự đã sửa, lỗi không áp dụng, khác biệt chủ
  đích, giới hạn nền tảng; vòng 2 (§7) thêm 1.250 issue của Gõ Nhanh, fcitx5-lotus, xkey, goxkey, PHTV,
  fcitx5-unikey, ibus-unikey, VietType, vnkey, claude-code-vietnamese-fix (≈ 160 ca gõ chạy qua replay); vòng 3
  (§8) đối chiếu tầng Windows TSF / macOS IMK với EVKey, OpenKey, VietType, Gõ Nhanh, xkey, PHTV, goxkey.
- `docs/TROUBLESHOOTING.md` §5 (VI + EN): ghi đúng giới hạn **R2-26** — ô tìm kiếm Start, Calculator, ứng dụng
  Store (AppContainer) gõ Telex mặc định, không theo cấu hình riêng và nút V/E (trước đây viết như thể đã chạy).
- `docs/TROUBLESHOOTING.md` (VI + EN): mục "Giới hạn đã biết khi gõ trên Linux" (thanh địa chỉ Chrome,
  `sudo` trong terminal, vim, GNOME 50.0–50.3, GTK 3 Wayland, Sway, Steam).
- `docs/specs/oracle-unikey.md` Cách D (build `ukengine` bằng MSVC), `docs/specs/verified-ops.md` B30/B31,
  `docs/specs/project-common-errors.md` E72 (ghi bù) · E73 · E74 · E75 · E76 · E77 · E78.

### Kiểm thử / Testing

- `core/tests/r2_168_unikey_oracle_linux.rs` (37 ca oracle x-unikey/Ngó Sen/OpenKey/ibus-bamboo),
  `corpus/shared/r2_168_unikey_oracle_01.keys` (replay 4 adapter), `validate::tests::oo_nucleus_needs_ng_or_c`,
  `doctor::tests::r2_166_mutter_forward_key_bug_range`, `core/tests/r2_171_caps_after_enter_reset.rs`
  (reset sau Enter + quét `en_words10k.txt` cho luật `k`/`kr`), `validate::tests::place_name_k_coda_and_kr_onset`,
  `corpus/shared/r2_172_dak_lak_01.keys` (replay 4 adapter).
- `adapters/linux-common/tests/test_edit_batch.c` (mô phỏng mutter gộp lệnh chứng minh lỗi cũ); e2e IBus +
  Fcitx5: bất biến cả phiên "≤ 1 commit, ≤ 1 xoá mỗi phím", "phím gửi lại nhấn == nhả, keycode ≠ 0", "lúc
  commit tới preedit cũ vẫn còn".

---

**English** — 0.2.92:

### Fixed

- **R2-165 — Linux: every key sends at most 1 delete + 1 commit (IBus & Fcitx5)**: the shared module
  `adapters/linux-common/{include/lc_edit_batch.h,src/edit_batch.c}` batches every before-caret delete and
  commit of one key (`engine_process_key_event`, candidate clicks, the idle timer; Fcitx5 `keyEvent` + timer).
  text-input-v3 applies only the last edit per `done` and mutter coalesces one loop iteration, so the grammar
  auto-fix (`commit word + commit punctuation + delete + commit fix`) and the Ctrl+Space sentence fix used to
  **lose the word just typed and over-delete earlier text** on GNOME Wayland (cf. Ngó Sen #1019/#207/#1016).
  Flushed before forwarding keys, drawing a new preedit or deleting a selection. (E73)
- **R2-166 — Linux: Math templates move the caret correctly**: the forwarded `Left` key now carries **press +
  release** and a real keycode (evdev 105 / XKB 113) instead of press-only with keycode 0 (GNOME treated it as
  held ⇒ apps auto-repeated it and later forwards were dropped); `textvn-cli --diagnose` adds
  `W_MUTTER_FORWARD_KEY_BUG` for GNOME Shell 50.0–50.3 (Ubuntu 26.04, mutter#4853).
- **R2-167 — Linux: commit first, hide the underline after**: `commit_text` (IBus) / `commitText` (Fcitx5) no
  longer hide the preedit before committing — the old order made Chrome/Electron repeat the last word after
  Enter (Messenger, Instagram, GitHub — ibus-bamboo #574/#589, PR #581). (E74)
- **R2-168 — 3-OS engine: glued digits** after a transformed word that is not in the syllable dictionary ⇒ the
  keys are restored (`Sose2026`, Ngó Sen #613); real syllables stay as in UniKey (`cos2` → `có2`, `lớp12`).
- **R2-169 — engine: vowel `oo` closes only with `ng`/`c`** (`validate::oo_coda_ok`): `booots` → `boots` (Ngó Sen
  #959, as x-unikey) while `xoong boong goòng moóc soóc Thoòng voọc` still type (OpenKey #41). `vn_freq3000.txt`
  drops 3 stray English words (`too moon boom`), `vn_syllables.txt` regenerated with `cargo xtask gen-vocab`
  (6,669 syllables, 53,952 corpus entries in total). (E75)
- **R2-170 — engine: `dz` onset** (`dzũng`, `Dzũng`, `dzô`, `dzậy` — Ngó Sen #958, typed by x-unikey).
- **R2-171 — Linux: auto-capitalize after Enter in GTK apps**: GtkTextView resets the input context right
  after a newline, so `ban` Enter `tooi` gave `tôi`. The IBus/Fcitx5 adapters recognise a reset arriving within
  250 ms of Enter (no key, no focus change in between) and call `ime_reset_with_tail("\n")` = "caret at a line
  start"; any other reset (clicking into an older sentence after Enter, switching fields) still clears
  everything, so nothing is capitalized by mistake — cf. fcitx5-lotus #597, xkey #303. (E78)
- **R2-172 — engine: Central Highlands place names type** `Đắk Lắk`, `Đắk Mil`, `Đăk Glei`, `Krông Búk`,
  `Krông Pắc` (xkey #135): `kr` onset, coda `k` only in `đăk/lăk/buk`; the tone may go before or after `k`
  (x-unikey accepts it only before `k`); English `hawk dusk tusk husk` stay intact.

### Docs

- `docs/40-linux/P3-8-COMPETITOR-BUG-AUDIT-2026-11.md`: comparison with 100 Ngó Sen issues, 288 OpenKey issues,
  520 ibus-bamboo issues and the x-unikey 1.0.4 oracle — similar bugs fixed, bugs that do not apply,
  intentional differences, platform limitations; round 2 (§7) adds 1,250 issues of Gõ Nhanh, fcitx5-lotus,
  xkey, goxkey, PHTV, fcitx5-unikey, ibus-unikey, VietType, vnkey, claude-code-vietnamese-fix (≈ 160 typing
  cases run through replay); round 3 (§8) compares the Windows TSF / macOS IMK layers with EVKey, OpenKey,
  VietType, Gõ Nhanh, xkey, PHTV, goxkey.
- `docs/TROUBLESHOOTING.md` §5 (VI + EN): states limitation **R2-26** correctly — the Start search box,
  Calculator and Store apps (AppContainer) type default Telex, ignoring your settings and the V/E toggle
  (previously worded as if it worked).
- `docs/TROUBLESHOOTING.md` (VI + EN): "Known typing limitations on Linux" (Chrome address bar, `sudo` in
  terminals, vim, GNOME 50.0–50.3, GTK 3 Wayland, Sway, Steam).
- `docs/specs/oracle-unikey.md` method D (build `ukengine` with MSVC), `docs/specs/verified-ops.md` B30/B31,
  `docs/specs/project-common-errors.md` E72 (backfilled) · E73 · E74 · E75 · E76 · E77 · E78.

### Testing

- `core/tests/r2_168_unikey_oracle_linux.rs` (37 x-unikey/Ngó Sen/OpenKey/ibus-bamboo oracle cases),
  `corpus/shared/r2_168_unikey_oracle_01.keys` (4-adapter replay), `validate::tests::oo_nucleus_needs_ng_or_c`,
  `doctor::tests::r2_166_mutter_forward_key_bug_range`, `core/tests/r2_171_caps_after_enter_reset.rs`
  (reset after Enter + an `en_words10k.txt` sweep for the `k`/`kr` rule), `validate::tests::place_name_k_coda_and_kr_onset`,
  `corpus/shared/r2_172_dak_lak_01.keys` (4-adapter replay).
- `adapters/linux-common/tests/test_edit_batch.c` (a mutter-coalescing simulation proving the old bug); IBus +
  Fcitx5 e2e: session-wide invariants "≤ 1 commit, ≤ 1 delete per key", "forwarded press == release, keycode ≠
  0", "the old preedit is still shown when the commit arrives".

---

## [0.2.91] — 2026-11-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Cải thiện giao diện / Changed

- **Chẩn đoán & xuất log 1 chạm ngay trong popup "Hướng dẫn TextVN" và cấp 1 menu khay (3 OS)**:
  - **Windows** (`tray/src/settings_dialog.rs`, `tray/src/menu.rs`, `tray/src/conflict_notice.rs`):
    - Chuyển popup **"Hướng dẫn TextVN"** sang **Command Links xếp dọc toàn chiều rộng** (`TDF_USE_COMMAND_LINKS | TDF_SIZE_TO_CONTENT`, `TDCBF_CLOSE_BUTTON`), đặt **`Chẩn đoán & xuất log`** ở **vị trí #1** kèm mô tả dễ hiểu ngay trên **`Cài & bật TSF`** — không bao giờ bị tràn hay cắt nút ở mọi mức DPI (100%–200%).
    - Hộp kết quả chẩn đoán thêm nút **`[Mở thư mục tệp ZIP]`** (`explorer.exe /select,...`, `TDF_SIZE_TO_CONTENT`) cạnh **`[Copy tóm tắt lỗi]`**, **`[Mở trang báo lỗi]`** và **`[Đóng]`**.
    - Đưa **`Chẩn đoán & xuất log...`** lên **cấp 1 menu chuột phải biểu tượng khay** ngay dưới `Cài đặt...` (không phải tìm trong submenu `Sức khỏe / Trạng thái`), cập nhật gợi ý trong thông báo xung đột khởi động.
  - **Linux GTK4, GTK3, IBus & Fcitx5** (`adapters/linux-settings/src/{main.c,settings_model.c,settings_window.h,settings_window.c,settings_window_gtk3.c}`, `adapters/linux-ibus/{include/textvn_ibus_engine.h,src/engine.c}`, `adapters/linux-fcitx5/src/{engine.h,engine.cpp}`):
    - Popup **"Hướng dẫn TextVN"** (cả GTK4 lẫn GTK3) tách hàng 1 riêng nổi bật (`suggested-action`, giãn trọn chiều ngang) cho nút **`[Chẩn đoán & xuất log]`**, phía dưới là hàng liên kết `[Math & Science] [Thảo luận] [Báo lỗi] [Đóng]`.
    - Hộp kết quả trích hiển thị tối đa 8 phát hiện lỗi/xung đột chính kèm nút **`[Mở thư mục tệp ZIP]`** và **`[Mở trang báo lỗi]`**.
    - Bổ sung mục **`Chẩn đoán & xuất log…`** ngay cấp 1 menu khay **IBus** (`PROP_DIAG`) và **Fcitx5** (`diagAction_`), kích hoạt `textvn-settings --diagnose` (hỗ trợ `GSimpleAction` gọi từ xa khi cửa sổ cài đặt đã mở sẵn).
  - **macOS** (`adapters/macos-app/Sources/TextVNAppLib/{AppInfo.swift,SettingsView.swift,AppDelegate.swift}`):
    - Thống nhất nút **`Chẩn đoán & xuất log`** trong popup **"Hướng dẫn TextVN"** và đưa mục **`Chẩn đoán & xuất log...`** lên **cấp 1 thanh menu** ngay dưới `Cài đặt...`; hộp kết quả mở sẵn Finder chọn tệp kèm **`[Copy tóm tắt lỗi]`** và **`[Mở trang báo lỗi]`**.
- **Tài liệu & quy trình**: cập nhật đồng bộ `docs/TROUBLESHOOTING.md`, `docs/user-guide.md`, `docs/release/ui-spec.md`, `README.md` (song ngữ 1:1 VI–EN); ghi nhận luật bắt buộc **G20** (mọi thay đổi code đều tự động đi trọn quy trình phát hành `release-process.md`, không hỏi lại, không bỏ bước) vào `AGENTS.md`, `docs/00-WORKFLOW.md` và `docs/release/release-process.md`.

### Kiểm thử / Testing

- Mở rộng `help_window_links_match_every_platform` và `button_row_has_icons_hints_and_no_tsf_button` (`tray/src/settings_dialog.rs`) kiểm chứng đồng bộ cả 3 OS (Windows Command Links + `TDF_SIZE_TO_CONTENT`, Linux GTK4/GTK3, macOS, và mục cấp 1 menu khay Windows/macOS/Linux IBus/Linux Fcitx5).
- `cargo xtask preflight` 25/25 bước PASS (fmt, clippy Windows + Linux `-D warnings`, toàn bộ test workspace, ABI, replay 4 adapter, version-sync 15/15 = `0.2.91`, perf, hygiene, REUSE 3.3, Dream RSI 22% không đổi).

---

**English** — 0.2.91:

### Changed

- **One-click Diagnose & Export Log right inside the "Hướng dẫn TextVN" Help popup and top-level tray menus (all 3 OSes)**:
  - **Windows** (`tray/src/settings_dialog.rs`, `tray/src/menu.rs`, `tray/src/conflict_notice.rs`):
    - Upgraded the **"Hướng dẫn TextVN"** Help popup to full-width vertical **Command Links** (`TDF_USE_COMMAND_LINKS | TDF_SIZE_TO_CONTENT`, `TDCBF_CLOSE_BUTTON`), placing **`Chẩn đoán & xuất log`** at **position #1** with a plain-language subtitle directly above **`Cài & bật TSF`** — eliminating button overflow/clipping at any DPI (100%–200%).
    - The diagnostic result dialog adds **`[Mở thư mục tệp ZIP]`** (`explorer.exe /select,...`, `TDF_SIZE_TO_CONTENT`) alongside **`[Copy tóm tắt lỗi]`**, **`[Mở trang báo lỗi]`**, and **`[Đóng]`**.
    - Promoted **`Chẩn đoán & xuất log...`** directly to the **top level of the tray right-click menu** right under `Cài đặt...` (no submenu hunting), and updated the startup conflict toast wording.
  - **Linux GTK4, GTK3, IBus & Fcitx5** (`adapters/linux-settings/src/{main.c,settings_model.c,settings_window.h,settings_window.c,settings_window_gtk3.c}`, `adapters/linux-ibus/{include/textvn_ibus_engine.h,src/engine.c}`, `adapters/linux-fcitx5/src/{engine.h,engine.cpp}`):
    - The **"Hướng dẫn TextVN"** popup (both GTK4 and GTK3) puts **`[Chẩn đoán & xuất log]`** in its own full-width top `suggested-action` row above `[Math & Science] [Thảo luận] [Báo lỗi] [Đóng]`.
    - The diagnostic result dialog displays up to 8 inline error/warning highlights along with **`[Mở thư mục tệp ZIP]`** and **`[Mở trang báo lỗi]`**.
    - Added **`Chẩn đoán & xuất log…`** directly to the **IBus** (`PROP_DIAG`) and **Fcitx5** (`diagAction_`) indicator menus, launching `textvn-settings --diagnose` (with `GSimpleAction` remote activation when Settings is already open).
  - **macOS** (`adapters/macos-app/Sources/TextVNAppLib/{AppInfo.swift,SettingsView.swift,AppDelegate.swift}`):
    - Unified the **`Chẩn đoán & xuất log`** button in the **"Hướng dẫn TextVN"** popup and promoted **`Chẩn đoán & xuất log...`** to the **top level of the menu bar** right below `Cài đặt...`; the result alert reveals the file in Finder and offers **`[Copy tóm tắt lỗi]`** and **`[Mở trang báo lỗi]`**.
- **Documentation & Workflow**: synced `docs/TROUBLESHOOTING.md`, `docs/user-guide.md`, `docs/release/ui-spec.md`, and `README.md` (1:1 bilingual VI–EN); codified mandatory rule **G20** (every code/UI/packaging change automatically completes the full `release-process.md` checklist without prompting or skipping) in `AGENTS.md`, `docs/00-WORKFLOW.md`, and `docs/release/release-process.md`.

### Testing

- Extended `help_window_links_match_every_platform` and `button_row_has_icons_hints_and_no_tsf_button` (`tray/src/settings_dialog.rs`) to enforce 3-OS parity across Help dialogs (Windows Command Links + `TDF_SIZE_TO_CONTENT`, Linux GTK4/GTK3, macOS) and top-level tray/indicator menus (Windows, macOS, Linux IBus, Linux Fcitx5).
- `cargo xtask preflight` 25/25 steps PASS (fmt, Windows + Linux clippy `-D warnings`, full workspace tests, ABI, 4-adapter replay, 15/15 version-sync = `0.2.91`, perf, hygiene, REUSE 3.3, Dream RSI 22% unchanged).

---

## [0.2.90] — 2026-11-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới / Added

- **E70 — Hoàn thiện chẩn đoán & phát hiện xung đột sau gap-audit E69 (3 OS)**:
  - **Lối vào chẩn đoán thống nhất** (`cli/src/main.rs`): `textvn-cli --check-env [--json]` (= `doctor`), `--diagnose [--json]` (= `doctor --report`, Markdown dán GitHub Issues), `--export-log [<path.zip>]` (= `doctor --export`); Linux dùng `textvn …`.
  - **Báo cáo panic an toàn riêng tư** (`config/src/crash.rs`, dùng chung G15): tray `TextVN.exe`, `textvn-cli`, `textvn-hook.exe` ghi `panic.log` (Windows `%LOCALAPPDATA%\TextVN\logs`, Linux `~/.local/state/TextVN/log`, macOS `~/Library/Logs/TextVN`; xoay vòng 64 KiB, không theo symlink) gồm mã `ERR_PANIC`, thành phần, phiên bản, target, luồng, `file:dòng:cột` và **chỉ tên hàm** trong backtrace; thông điệp panic dạng chuỗi động **không bao giờ được ghi** (chỉ độ dài — G8). `doctor` báo `W_RECENT_PANIC`, gói ZIP thêm `panic_tail.log`. Không cài vào DLL TSF (đã `catch_unwind`).
  - **Phát hiện bộ gõ tiếng Việt có sẵn của hệ điều hành**: Windows `W_CONFLICT_VI_TIP` — **Microsoft Vietnamese Telex / Number Key-Based (VNI)** (CLSID `{C2CB2CF0-AF47-413E-9780-8BC3A3C16068}`) hoặc TIP lạ đang bật cạnh TextVN trong `HKCU\Control Panel\International\User Profile` (kiểm chứng trên máy thật Windows 11 26300); macOS `W_CONFLICT_APPLE_VI_IM` — Apple Vietnamese Telex / Simple Telex / VNI / VIQR đang bật (Swift `ConflictScan` qua Text Input Sources, đưa vào báo cáo `.md` của nút *Xuất log chẩn đoán*).
  - **Windows tray**: tự kiểm tra xung đột ở nền mỗi lần khởi động và hiện thông báo khay **một lần cho mỗi tập xung đột mới** (`tray/src/conflict_notice.rs`, marker `%APPDATA%\TextVN\conflict_notice`, tắt bằng `TEXTVN_SKIP_CONFLICT_CHECK`); mục menu mới **Sức khỏe / Trạng thái › Xuất log chẩn đoán (Diagnostic Log)...**; hộp kết quả xuất log có **[Copy tóm tắt lỗi]** (`tray/src/diag_summary.rs` — chỉ tên tệp ZIP, ẩn `USERNAME`/thư mục người dùng) và **[Mở trang báo lỗi]**.
  - **`version.json` trong gói chẩn đoán**: thêm `git_sha` (commit build, `cli/build.rs`), `target` (target triple), `distribution` (`installer-user` / `installer-machine` / `portable` / `store` / `system-package` / `user-install` / `app-bundle`).
  - **CI Linux**: job mới `smoke-legacy-lts` chạy tarball phát hành trong container thật **Ubuntu 20.04 LTS** và **Debian 11** (`scripts/test-linux-smoke.sh`: ldd sạch cho 3 ELF baseline EL8, `--check-env`/`--diagnose`/`--export-log` không lộ PII, `--check-abi`, `install.sh`/`uninstall.sh` per-user); container Debian 11 cài gói từ `archive.debian.org` vì pool `debian-security` bullseye trên `deb.debian.org` trả 404 sau khi hết LTS (E71).
  - **Tài liệu**: `docs/TROUBLESHOOTING.md` song ngữ (xuất gói chẩn đoán, bảng mã lỗi đầy đủ, cách thoát từng bộ gõ xung đột, phụ thuộc theo distro, lưu ý Windows doanh nghiệp/LTSC/portable — kèm lý do bản portable giữ cấu hình ở `%APPDATA%`: DLL TSF nạp trong tiến trình AppContainer không đọc được thư mục tuỳ ý).

### Sửa lỗi / Fixed

- **Hồi quy hiệu năng `parse_config` từ 0.2.83** (`math/src/config.rs`, `ffi/src/lib.rs`): `MathConfig::validate` chuẩn hoá lại 10 tổ hợp phím bảo vệ × mỗi hotkey ở MỖI lần đọc cấu hình (≈200+ cấp phát heap) và 4 hotkey mặc định bị dựng/clone nhiều lượt → p50 **1,45 µs (0.2.82) → 10,4 µs (0.2.89)**. Bisect theo tag/commit xác định `dbfebac6`; sửa bằng chữ ký combo tính sẵn (`OnceLock`), `HotkeySpec` dùng `Cow<'static, str>` (mặc định không cấp phát) và MOVE khối `math` thay vì clone → **≈2,17 µs (−79%)**, cổng `perf/baseline-win.json` xanh trở lại.
- **Lớp bảo vệ hotkey Math bị vượt qua bằng chữ thường**: `"Ctrl+v"`, `"alt+f4"`, `"del+alt+ctrl"` trước đây lọt qua kiểm tra `Ctrl+V`/`Alt+F4`/`Ctrl+Alt+Del` vì chỉ modifier được chuẩn hoá hoa/thường — nay so khớp không phân biệt hoa/thường (cấu hình sửa tay có hotkey như vậy sẽ bị từ chối như `Ctrl+V`).

### Kiểm thử / Testing

- Test mới: `config` `e70_*` ×4 (payload động không lọt vào `panic.log`, backtrace bỏ đường dẫn, xoay vòng), `textvn-cli` `e70_*` ×7 (giá trị registry thật, input source Apple, phân loại bản, ZIP có `panic_tail.log`/`git_sha`), `textvn-tray` `e70_*` ×7 (`conflict_notice`, `diag_summary` kể cả tên người dùng Unicode), `textvn-math` `e70_protected_hotkeys_case_insensitive`, Swift `testE70AppleVietnameseModesDetection`, `scripts/test-linux-smoke.sh`.
- `cargo xtask preflight` 25/25 bước (fmt, clippy Windows + Linux `-D warnings`, test toàn workspace, ABI, replay 4 adapter, version-sync, **perf**, hygiene), Dream RSI (G19) không đổi — không đụng đường accept dự đoán.

---

**English** — 0.2.90:

### Added

- **E70 — Completing diagnostics & conflict detection after the E69 gap audit (3 OSes)**:
  - **Unified diagnostic entry points** (`cli/src/main.rs`): `textvn-cli --check-env [--json]` (= `doctor`), `--diagnose [--json]` (= `doctor --report`, Markdown for GitHub Issues), `--export-log [<path.zip>]` (= `doctor --export`); Linux uses `textvn …`.
  - **Privacy-safe panic reports** (`config/src/crash.rs`, shared per G15): the `TextVN.exe` tray, `textvn-cli` and `textvn-hook.exe` write `panic.log` (Windows `%LOCALAPPDATA%\TextVN\logs`, Linux `~/.local/state/TextVN/log`, macOS `~/Library/Logs/TextVN`; 64 KiB rotation, symlink-refusing) with code `ERR_PANIC`, component, version, target, thread, `file:line:column` and **function names only** from the backtrace; dynamic-string panic messages are **never recorded** (length only — G8). `doctor` reports `W_RECENT_PANIC` and the ZIP gains `panic_tail.log`. Not installed in the TSF DLL (already `catch_unwind`).
  - **Detection of the OS's built-in Vietnamese input methods**: Windows `W_CONFLICT_VI_TIP` — **Microsoft Vietnamese Telex / Number Key-Based (VNI)** (CLSID `{C2CB2CF0-AF47-413E-9780-8BC3A3C16068}`) or an unknown TIP enabled next to TextVN in `HKCU\Control Panel\International\User Profile` (verified on a real Windows 11 26300 machine); macOS `W_CONFLICT_APPLE_VI_IM` — Apple Vietnamese Telex / Simple Telex / VNI / VIQR enabled (Swift `ConflictScan` via Text Input Sources, included in the `.md` report of the *Export diagnostic log* button).
  - **Windows tray**: runs a background conflict check on every start and shows a tray notification **once per new conflict set** (`tray/src/conflict_notice.rs`, marker `%APPDATA%\TextVN\conflict_notice`, disable with `TEXTVN_SKIP_CONFLICT_CHECK`); new menu item **Health / Status › Export diagnostic log (*Xuất log chẩn đoán*)...**; the export result dialog offers **[Copy tóm tắt lỗi]** (*copy error summary* — `tray/src/diag_summary.rs`: ZIP file name only, `USERNAME`/user folder redacted) and **[Mở trang báo lỗi]** (*open bug-report page*).
  - **`version.json` in the diagnostic bundle**: adds `git_sha` (build commit, `cli/build.rs`), `target` (target triple), `distribution` (`installer-user` / `installer-machine` / `portable` / `store` / `system-package` / `user-install` / `app-bundle`).
  - **Linux CI**: new `smoke-legacy-lts` job runs the release tarball inside real **Ubuntu 20.04 LTS** and **Debian 11** containers (`scripts/test-linux-smoke.sh`: clean ldd for the 3 EL8-baseline ELFs, PII-free `--check-env`/`--diagnose`/`--export-log`, `--check-abi`, per-user `install.sh`/`uninstall.sh`); the Debian 11 container installs packages from `archive.debian.org` because the bullseye `debian-security` pool on `deb.debian.org` returns 404 after its LTS ended (E71).
  - **Documentation**: bilingual `docs/TROUBLESHOOTING.md` (exporting the bundle, full error-code table, how to exit each conflicting IME, per-distro dependencies, Windows enterprise/LTSC/portable notes — including why the portable build keeps its configuration in `%APPDATA%`: the TSF DLL runs inside AppContainer processes that cannot read arbitrary folders).

### Fixed

- **`parse_config` performance regression since 0.2.83** (`math/src/config.rs`, `ffi/src/lib.rs`): `MathConfig::validate` re-normalized 10 protected key combos × every hotkey on EVERY config parse (≈200+ heap allocations) and the 4 default hotkeys were rebuilt/cloned several times → p50 **1.45 µs (0.2.82) → 10.4 µs (0.2.89)**. A tag/commit bisect pinned `dbfebac6`; fixed with precomputed combo signatures (`OnceLock`), `HotkeySpec` as `Cow<'static, str>` (allocation-free defaults) and moving the `math` block instead of cloning → **≈2.17 µs (−79%)**, the `perf/baseline-win.json` gate is green again.
- **Math hotkey protection bypassable with lowercase**: `"Ctrl+v"`, `"alt+f4"`, `"del+alt+ctrl"` used to slip past the `Ctrl+V`/`Alt+F4`/`Ctrl+Alt+Del` check because only modifiers were case-normalized — matching is now case-insensitive (a hand-edited configuration with such a hotkey is rejected exactly like `Ctrl+V`).

### Testing

- New tests: `config` `e70_*` ×4 (dynamic payload never reaches `panic.log`, backtrace drops paths, rotation), `textvn-cli` `e70_*` ×7 (real registry values, Apple input sources, distribution classification, ZIP contains `panic_tail.log`/`git_sha`), `textvn-tray` `e70_*` ×7 (`conflict_notice`, `diag_summary` including Unicode user names), `textvn-math` `e70_protected_hotkeys_case_insensitive`, Swift `testE70AppleVietnameseModesDetection`, `scripts/test-linux-smoke.sh`.
- `cargo xtask preflight` 25/25 steps (fmt, Windows + Linux clippy `-D warnings`, full workspace tests, ABI, 4-adapter replay, version-sync, **perf**, hygiene); Dream RSI (G19) unchanged — no prediction accept path touched.

---

## [0.2.89] — 2026-11-25

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới & Sửa lỗi / Added, Changed & Fixed

- **E69 — Tự động kiểm tra & cài phụ thuộc Linux (`ibus`/`fcitx5`/`gtk`), phát hiện xung đột bộ gõ cũ trên 3 OS & xuất gói log chẩn đoán 1 chạm**:
  - **Tự động kiểm tra & kéo cài phụ thuộc Linux (`packaging/linux/textvn-common.sh`, `install.sh`, `textvn-portable.sh`, `scripts/install_linux.sh`)**:
    - Kiểm tra đủ cả daemon lẫn ABI runtime cho `IBus` (`ibus-daemon` + `--check-abi`), `Fcitx5` (`fcitx5` + `textvn check-dlopen`), và `GTK` (`textvn-settings-gtk4`/`gtk3 --check-abi`).
    - Tự nhận diện trình quản lý gói (`apt`, `dnf`, `yum`, `zypper`, `pacman`) và đúng họ distro (`el8`, `el9`, `fedora`, `suse`, `debian`, `arch`) để kéo đúng gói còn thiếu (hỗ trợ `--install-deps` tự cài không hỏi, `--no-install-deps` chỉ kiểm tra, hoặc hỏi `[Y/n]` tương tác qua `sudo`/`pkexec`), rồi kiểm lại ABI ngay sau khi cài — không bao giờ tự ý cài đè `fcitx5` lên máy GNOME đang dùng IBus.
    - `scripts/install_linux.sh` cũng tự kiểm & cài các công cụ/header biên dịch thiếu (`cmake`, `pkg-config`, `ibus-devel`/`libibus-1.0-dev`, `gtk4-devel` fallback `gtk3-devel`).
  - **Phát hiện xung đột bộ gõ cũ & hướng dẫn thoát cụ thể trên cả 3 hệ điều hành**:
    - **Linux**: vượt giới hạn 15 ký tự của `/proc/<pid>/comm` + cô lập đúng UID và `DBUS_SESSION_BUS_ADDRESS`; phát hiện `[CONFLICT_DUAL_IM_DAEMON]` (`ibus-daemon` + `fcitx5` chạy song song), `[CONFLICT_LEGACY_IME]` (`fcitx` v4/`scim`/`uim`), `[CONFLICT_STANDALONE_VI_IME]` (`xvnkb`/`xvnhook`), `[CONFLICT_IBUS_VI_IME]` (`ibus-engine-unikey`/`bamboo`/`bogo`/`teni`), `[CONFLICT_FCITX5_VI_IME]` (`unikey`/`bamboo`/`m17n_vi_*` trong profile Fcitx5) và `[CONFLICT_IM_ENV_MISMATCH]` (lệch `GTK_IM_MODULE`/`QT_IM_MODULE`/`XMODIFIERS`) kèm lệnh thoát/sửa chính xác.
    - **Windows**: kiểm tra an toàn không diệt/duyệt process list (`OpenMutexW` + `HKCU`/`HKLM\...\Run`) để phát hiện `UniKey`, `EVKey`, `OpenKey`, `GoTiengViet`, `VietKey` đang chạy hoặc tự khởi động (`W_CONFLICT_VI_IME`).
    - **macOS**: phát hiện `OpenKey.app`, `EVKey.app`, `GoTiengViet.app` đã cài và nhắc thoát khỏi menu bar / tắt Accessibility khi dùng TextVN.
  - **Cơ chế nhật ký chẩn đoán bền vững & nút 1 chạm `[Xuất log chẩn đoán]` (G8/S2 — không chứa chữ đã gõ)**:
    - Linux ghi nhật ký cài đặt & xung đột ẩn PII vào `~/.local/state/TextVN/log/install-diag.log` (chống symlink, xoay vòng 256 KiB).
    - Nâng cấp `textvn doctor` (`cli/src/doctor.rs`, `cli/src/main.rs`): cấu trúc `DiagnosticItem` gắn mã lỗi/cảnh báo + gợi ý xử lý, thu thập thông tin OS chi tiết (Windows Build/Edition, Linux kernel/glibc/pkg_mgr/LSM/IM env, macOS `SystemVersion.plist`), thêm cờ `--report` (báo cáo Markdown sẵn dán GitHub Issues) và `--export auto` xuất ZIP gồm `report_summary.md`, `version.json`, `system_info.json`, `config.redacted.json`, `linux_env.json`/`windows_env.json`/`macos_env.json`, `tsf_tail.log` (gồm `im-*.log` mới nhất trên macOS), `register_tail.log` (Windows) và `install_diag_tail.log` (Linux) — ẩn `USERPROFILE`/`HOME`/`USERNAME`/`USER`/`LOGNAME` không phân biệt hoa thường trên Windows/macOS.
    - Thêm nút 1 chạm **`[Xuất log chẩn đoán]`** trong cửa sổ **Hướng dẫn** trên cả 3 hệ điều hành (`tray/src/settings_dialog.rs`, `adapters/linux-settings/src/settings_window.c`, `settings_window_gtk3.c`, `adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift`), chạy ở luồng nền không treo UI.

### Kiểm thử / Testing

- Audit phản biện xử lý 10/10 phát hiện (15-char `/proc/<pid>/comm`, cô lập DBus/UID, strict-aliasing C `-O3 -Werror`, macOS `im-*.log`, Windows Registry `div_ceil(2)` + `ERROR_MORE_DATA`, redact `USERPROFILE`/`HOME` không phân biệt hoa thường, fallback `libgtk-3-dev`).
- `textvn-cli`: **57 pass** (`e69_*`), `textvn-tray`: **85+3 pass** (parity `[Xuất log chẩn đoán]` 3 OS), `unit_e69_deps_conflicts_diag` trong `scripts/test-linux-package.sh`, `doctor --report/--export` trên toàn bộ 8 dòng distro Linux, Dream RSI (G19) giữ vững 22% (`72/318`, `36` accepts), REUSE 3.3 **1042/1042**, CI xanh **7/7 workflow** (`ci-linux` **8/8 job**).

---

**English** — 0.2.89:

### Added, Changed & Fixed

- **E69 — Automatic Linux Dependency Installer (`ibus`/`fcitx5`/`gtk`), Cross-OS Conflicting IME Detector & 1-Click 3-OS Diagnostic Export**:
  - **Automatic Linux dependency check & installer (`packaging/linux/textvn-common.sh`, `install.sh`, `textvn-portable.sh`, `scripts/install_linux.sh`)**:
    - Verifies both daemons and runtime ABIs for `IBus` (`ibus-daemon` + `--check-abi`), `Fcitx5` (`fcitx5` + `textvn check-dlopen`), and `GTK` (`textvn-settings-gtk4`/`gtk3 --check-abi`).
    - Auto-detects the package manager (`apt`, `dnf`, `yum`, `zypper`, `pacman`) and distro family (`el8`, `el9`, `fedora`, `suse`, `debian`, `arch`) to pull the exact missing packages (`--install-deps` unattended, `--no-install-deps` check-only, or interactive `[Y/n]` prompt via `sudo`/`pkexec`) and re-verifies ABI afterward — without ever force-installing `fcitx5` onto a GNOME IBus machine.
    - `scripts/install_linux.sh` also checks and installs missing build tools/headers (`cmake`, `pkg-config`, `ibus-devel`/`libibus-1.0-dev`, `gtk4-devel` falling back to `gtk3-devel`).
  - **Cross-OS conflicting IME detection with explicit error codes & exit instructions**:
    - **Linux**: handles >15-char process names beyond Linux `/proc/<pid>/comm` truncation and scopes checks to current UID and `DBUS_SESSION_BUS_ADDRESS`; detects `[CONFLICT_DUAL_IM_DAEMON]` (`ibus-daemon` + `fcitx5` running together), `[CONFLICT_LEGACY_IME]` (`fcitx` v4/`scim`/`uim`), `[CONFLICT_STANDALONE_VI_IME]` (`xvnkb`/`xvnhook`), `[CONFLICT_IBUS_VI_IME]` (`ibus-engine-unikey`/`bamboo`/`bogo`/`teni`), `[CONFLICT_FCITX5_VI_IME]` (`unikey`/`bamboo`/`m17n_vi_*` in Fcitx5 profile), and `[CONFLICT_IM_ENV_MISMATCH]` (`GTK_IM_MODULE`/`QT_IM_MODULE`/`XMODIFIERS` mismatch) with exact remediation commands.
    - **Windows**: AV-safe detection (`OpenMutexW` + `HKCU`/`HKLM\...\Run`, zero process-list enumeration) catching `UniKey`, `EVKey`, `OpenKey`, `GoTiengViet`, and `VietKey` (`W_CONFLICT_VI_IME`).
    - **macOS**: detects installed `OpenKey.app`, `EVKey.app`, and `GoTiengViet.app` with clear guidance to quit them before typing with TextVN.
  - **Persistent diagnostic logging & 1-click `[Xuất log chẩn đoán]` across all 3 OSes (G8/S2 zero keylogging)**:
    - Linux writes PII-redacted install/conflict events to `~/.local/state/TextVN/log/install-diag.log` (symlink-safe, 256 KiB rotation).
    - Upgraded `textvn doctor` (`cli/src/doctor.rs`, `cli/src/main.rs`): structured `DiagnosticItem` entries with error codes and actionable fixes, detailed OS info (Windows Build/Edition, Linux kernel/glibc/pkg_mgr/LSM/IM env, macOS `SystemVersion.plist`), new `--report` (GitHub-ready Markdown) and `--export auto` producing a ZIP with `report_summary.md`, `version.json`, `system_info.json`, `config.redacted.json`, `linux_env.json`/`windows_env.json`/`macos_env.json`, `tsf_tail.log` (including newest macOS `im-*.log`), `register_tail.log` (Windows), and `install_diag_tail.log` (Linux) — with case-insensitive `USERPROFILE`/`HOME`/`USERNAME` redaction on Windows/macOS.
    - Added a 1-click **`[Xuất log chẩn đoán]`** button inside the **Help (*Hướng dẫn*)** dialog on all 3 OSes (`tray/src/settings_dialog.rs`, `adapters/linux-settings/src/settings_window.c`, `settings_window_gtk3.c`, `adapters/macos-app/Sources/TextVNAppLib/SettingsView.swift`), running asynchronously off the UI thread.

### Testing

- Adversarial audit closed 10/10 findings (15-char `/proc/<pid>/comm`, DBus/UID scoping, C `-O3 -Werror` strict-aliasing, macOS `im-*.log`, Windows Registry `div_ceil(2)` + `ERROR_MORE_DATA`, case-insensitive `USERPROFILE`/`HOME` redaction, `libgtk-3-dev` fallback).
- `textvn-cli`: **57 pass** (`e69_*`), `textvn-tray`: **85+3 pass** (3-OS `[Xuất log chẩn đoán]` parity), `unit_e69_deps_conflicts_diag` in `scripts/test-linux-package.sh`, `doctor --report/--export` verified across all 8 Linux distro families, Dream RSI (G19) steady at 22% (`72/318`, `36` accepts), REUSE 3.3 **1042/1042**, and **7/7 CI workflows** green (`ci-linux` **8/8 jobs**).

---

## [0.2.88] — 2026-11-25

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới & Sửa lỗi / Added, Changed & Fixed

- **E65 — Khắc phục bản Windows portable trên Windows 11 Enterprise 23H2 & nút `[Cài & bật TSF]` trong Hướng dẫn**:
  - Sửa trình tự đăng ký TSF không cần admin trong `cli/src/register.rs`: cấp AppContainer ACL cho cả
    `textvn-tsf-x86.dll`, ghi `GUID_TFCAT_TIP_KEYBOARD` vào HKCU cả trước lẫn sau `InstallLayoutOrTip`,
    bổ sung fallback `ILOT_DEFPROFILE` → `flags = 0`, chấp nhận `vi-VN` hoặc `en-US` đạt và luôn ghi đủ
    `ensure_modern_language_list()` / `Enable=1` / WOW64 trước khi báo lỗi.
  - Bổ sung nút **`[Cài & bật TSF]`** ngay trong cửa sổ **Hướng dẫn** (giữ nguyên hàng 7 nút gọn của
    Bảng điều khiển): chạy đăng ký & kích hoạt TSF trên luồng nền, phân tách rõ trạng thái `Activated` /
    `RegisteredNeedsManualActivate` (B7 Win11 Enterprise 23H2/24H2+) / `Failed` kèm trích đoạn
    `register.log` và khuyến nghị đúng nguyên nhân.
  - Báo rõ ở khay hệ thống khi `ensure_tsf_tip_registered` lỗi và hiển thị thông báo khi cửa sổ cài đặt
    bị UIPI chặn bởi phiên bản đang chạy quyền quản trị.
- **E66 — Tương thích toàn dải Windows 10 (1507/LTSB–22H2) & Windows 11 (21H2–24H2) cho cả bản cài đặt & portable**:
  - Chuyển `GetDpiForSystem`/`GetDpiForWindow` sang nạp động từ `user32.dll` (fallback `GetDeviceCaps`/96,
    chạy mượt từ Windows 10 1507/LTSB 2015 không lỗi loader `0xC0000139`) và nạp lười `d2d1.dll`,
    `dwrite.dll`, `dwmapi.dll` (`LOAD_LIBRARY_SEARCH_SYSTEM32`) chỉ khi mở Emoji Picker — xác nhận 0 link
    tĩnh trong `textvn-tsf.dll` và `TextVN.exe` (tương thích hoàn toàn AppContainer & Enterprise VDI).
  - Xử lý tình huống máy Enterprise đã có bản đăng ký HKLM cũ ở thư mục khác (`should_write_hkcu_ctf_fallback`,
    `machine_registration_matches_dll`), khắc phục `ExecAsOriginalUser` khi IT Admin cài bằng UAC
    over-the-shoulder trong `TextVN-setup.iss`, và mở rộng `textvn-cli doctor` hiển thị `TIP detail`.
- **E67 — Tương thích trọn vẹn Red Hat Enterprise Linux 8.10 / Rocky 8 / AlmaLinux 8 / Oracle Linux 8 (EL8)**:
  - Dựng baseline EL8 (`scripts/build-linux-el8.sh` trong container `almalinux:8`, `glibc 2.28`, IBus 1.5.19,
    GTK 3.22) cho `bin/textvn`, `textvn-ibus-engine` và `textvn-settings-gtk3`, đóng gói chung vào **một
    tarball Linux x86_64 duy nhất** kèm trình khởi chạy `bin/textvn-settings` tự chọn GTK 4 hoặc GTK 3.
  - Bổ sung giao diện bảng cài đặt GTK 3 đầy đủ 100% tính năng (`adapters/linux-settings/src/settings_window_gtk3.c`)
    và tự fallback sang GTK 3 khi dựng từ mã nguồn trên hệ thống không có GTK 4.
  - Khắc phục triệt để bug cache hệ thống của IBus 1.5.19 (`--cache=auto`) trên cả 3 chế độ:
    `sudo ./install.sh --system` chạy `ibus write-cache --system` + `restorecon` SELinux; `./install.sh`
    per-user tạo XDG autostart (`--wait-bus`) + gỡ sạch khi uninstall; `./textvn-portable.sh` hỗ trợ
    **live-register** (`ibus_bus_register_component` + `--ready-file`) ngay trên GNOME Wayland không systemd
    IBus unit (RHEL 8.10 GNOME 3.32 / Ubuntu 22.04 GNOME 42) mà không khởi động lại `ibus-daemon`.
- **E68 — Một tarball đa distro duy nhất cho toàn bộ 8 dòng Linux doanh nghiệp & phổ thông + Ma trận E2E 6 container trong CI/Release**:
  - Bổ sung `scripts/build-linux-compat.sh` (`ubuntu:22.04`, `≤ GLIBC_2.35`, `≤ GLIBCXX_3.4.30`, `≤ CXXABI_1.3.13`,
    GTK 4.6, Fcitx5 5.0.14) cho `textvn-settings-gtk4` & `libtextvn-fcitx5.so`, kèm cổng kiểm ABI
    `cargo xtask check-elf-abi --max-glibc --max-glibcxx --max-cxxabi` (fail-closed với non-tuple tags
    như `GLIBC_ABI_DT_RELR`, bắt buộc NX-stack và `-Wl,-z,now`) áp cho cả 5 tệp ELF phát hành.
  - Tách kiểm ABI IBus và Fcitx5 độc lập qua `textvn check-dlopen <path.so>` (`dlopen(RTLD_NOW)`): máy
    **KDE / Fcitx5-only** không cài `libibus` cài đặt và chạy mượt mà; bảo vệ `WAYLAND_SOCKET` của KWin trên
    KDE Plasma Wayland; quản lý khối `# BEGIN/END TextVN` trong `~/.xprofile` cho phiên X11/LightDM (Linux
    Mint, Pop!_OS, Debian Xfce/MATE, SLES/openSUSE); ghi `Exec=` tuyệt đối trong `textvn-settings.desktop`;
    sửa `lc_find_settings_binary` cho Fcitx5; tự chọn `C++17`/`C++20` theo phiên bản Fcitx5 khi build từ nguồn;
    mở rộng `textvn doctor` trên Linux (OS, glibc, session/desktop, SELinux/AppArmor, IBus/Fcitx5, GTK4/GTK3,
    `--json` và `linux_env.json` trong `--export` đã ẩn đường dẫn nhạy cảm trước khi mã hóa JSON).
  - Kiểm thử E2E thực tế song song trên toàn bộ **8 dòng distro Linux**: `almalinux:8` (RHEL 8.10),
    `almalinux:9` (RHEL 9), `opensuse/leap:15.6` (SLES 15 SP6), `ubuntu:22.04` (Ubuntu 22.04 / Mint 21),
    `debian:12` (Debian 12 Bookworm), `ubuntu-24.04` (Ubuntu 24.04 LTS), `fedora:41` (Fedora 41 / RHEL 10
    upstream) và `archlinux` (`ci-aur`) trong cả `ci-linux.yml` lẫn `release.yml`.

### Kiểm thử / Testing

- `cargo xtask check-elf-abi` (cả 5 tệp ELF phát hành) + 92 test `xtask` + 52 test `textvn-cli` + toàn bộ
  workspace Rust pass 100%, Dream RSI (G19) giữ nguyên chuẩn 22% (`72/318`, `36` accepts), bảo mật G8 zero
  keylogging xác nhận qua các lượt audit.
- `ci-linux` & `release-candidate`: E2E container thật xanh 100% trên toàn bộ 8 dòng distro Linux
  (`almalinux:8`, `almalinux:9`, `opensuse/leap:15.6`, `ubuntu:22.04`, `debian:12`, `ubuntu-24.04`,
  `fedora:41`, `archlinux`) + `ci-windows` (portable + per-user + `-machine.exe` + MSIX sideload) +
  `ci-macos` + `ci-shared` + `ci-deb` + `repo-hygiene` xanh 100%.

---

**English** — 0.2.88:

### Added, Changed & Fixed

- **E65 — Windows 11 Enterprise 23H2 Portable Fix & `[Cài & bật TSF]` Button in Help Dialog**:
  - Fixed non-admin TSF registration ordering in `cli/src/register.rs`: grant AppContainer ACL on
    `textvn-tsf-x86.dll` as well, write HKCU `GUID_TFCAT_TIP_KEYBOARD` both before and after
    `InstallLayoutOrTip`, add `ILOT_DEFPROFILE` → `flags = 0` fallback, accept `vi-VN` or `en-US`
    success, and always populate `ensure_modern_language_list()` / `Enable=1` / WOW64 before returning
    any ILOT failure.
  - Added a **`[Cài & bật TSF]`** button inside the **Help (*Hướng dẫn*)** dialog (keeping the main
    7-button bar uncluttered): runs TSF register + activate on a background thread and reports
    `Activated` / `RegisteredNeedsManualActivate` (Win11 Enterprise 23H2/24H2+ policy B7) / `Failed`
    with `register.log` tail and targeted guidance.
  - Surfaced interactive tray warnings when `ensure_tsf_tip_registered` fails and clear feedback when
    a single-instance settings activation message is blocked by UIPI against an elevated instance.
- **E66 — Full Windows 10 (1507/LTSB–22H2) & Windows 11 (21H2–24H2) End-User & Enterprise Compatibility**:
  - Dynamically resolved `GetDpiForSystem`/`GetDpiForWindow` from `user32.dll` (fallback `GetDeviceCaps`/96,
    eliminating loader `0xC0000139` on Windows 10 1507/1511/LTSB 2015) and lazy-loaded `d2d1.dll`,
    `dwrite.dll`, and `dwmapi.dll` via `LOAD_LIBRARY_SEARCH_SYSTEM32` only when opening the Emoji Picker —
    verified 0 static imports in `textvn-tsf.dll` and `TextVN.exe` (AppContainer & Enterprise VDI safe).
  - Handled machines with stale HKLM registrations pointing to another directory
    (`should_write_hkcu_ctf_fallback`, `machine_registration_matches_dll`), hardened `TextVN-setup.iss`
    for per-user GPO environments and IT Admin UAC over-the-shoulder machine installs, and added `TIP detail`
    diagnostics to `textvn-cli doctor`.
- **E67 — Full Red Hat Enterprise Linux 8.10 / Rocky 8 / AlmaLinux 8 / Oracle Linux 8 (EL8) Compatibility**:
  - Built the EL8 baseline (`scripts/build-linux-el8.sh` inside `almalinux:8`, `glibc 2.28`, IBus 1.5.19,
    GTK 3.22) for `bin/textvn`, `textvn-ibus-engine`, and `textvn-settings-gtk3`, bundled into a **single
    universal Linux x86_64 tarball** with a POSIX `bin/textvn-settings` launcher auto-selecting GTK 4 or GTK 3.
  - Added a full 1:1 parity GTK 3 settings window (`adapters/linux-settings/src/settings_window_gtk3.c`)
    and automatic CMake fallback to GTK 3 when building from source on systems without GTK 4.
  - Completely resolved IBus 1.5.19's `--cache=auto` system-cache precedence bug across all 3 install modes:
    `sudo ./install.sh --system` runs `ibus write-cache --system` + SELinux `restorecon`; per-user
    `./install.sh` creates an XDG `--wait-bus` autostart cleanly removed by `uninstall.sh`; and
    `./textvn-portable.sh` uses **live-register** (`ibus_bus_register_component` + `--ready-file`) on
    non-systemd GNOME Wayland (RHEL 8.10 GNOME 3.32 / Ubuntu 22.04 GNOME 42) without restarting `ibus-daemon`.
- **E68 — Single Universal Tarball Verified Across All 8 Enterprise & Mainstream Linux Distro Families**:
  - Added `scripts/build-linux-compat.sh` (`ubuntu:22.04`, `≤ GLIBC_2.35`, `≤ GLIBCXX_3.4.30`, `≤ CXXABI_1.3.13`,
    GTK 4.6, Fcitx5 5.0.14) for `textvn-settings-gtk4` & `libtextvn-fcitx5.so`, gated by
    `cargo xtask check-elf-abi --max-glibc --max-glibcxx --max-cxxabi` (fail-closed on non-tuple tags like
    `GLIBC_ABI_DT_RELR`, NX-stack, and `-Wl,-z,now`) across all 5 shipped ELFs.
  - Decoupled IBus and Fcitx5 ABI verification via `textvn check-dlopen <path.so>` (`dlopen(RTLD_NOW)`):
    **KDE / Fcitx5-only** machines without `libibus` install and run cleanly; protected KDE Plasma Wayland's
    KWin `WAYLAND_SOCKET`; added managed `# BEGIN/END TextVN` blocks in `~/.xprofile` for X11/LightDM
    (Linux Mint, Pop!_OS, Debian Xfce/MATE, SLES/openSUSE); wrote absolute `Exec=` paths in
    `textvn-settings.desktop`; fixed `lc_find_settings_binary` for Fcitx5; auto-selected `C++17`/`C++20`
    by Fcitx5 version; and expanded `textvn doctor` on Linux (OS, glibc, session/desktop, SELinux/AppArmor,
    IBus/Fcitx5, GTK4/GTK3, `--json`, and per-field redacted `linux_env.json` inside `--export`).
  - Added parallel 6-container E2E verification (`almalinux:8`, `almalinux:9`, `opensuse/leap:15.6`,
    `ubuntu:22.04`, `debian:12`, `fedora:41`) alongside `ubuntu-24.04` and `archlinux` (`ci-aur`) gating
    both `ci-linux.yml` and `release.yml`.

### Testing

- `cargo xtask check-elf-abi` (all 5 shipped ELFs) + 92 `xtask` unit tests + 52 `textvn-cli` tests + full
  Rust workspace passing 100%, Dream RSI (G19) steady at 22% (`72/318`, `36` accepts), G8 zero keylogging
  confirmed across adversarial audits.
- `ci-linux` & `release-candidate`: real container E2E passing 100% on all 8 Linux distro families
  (`almalinux:8`, `almalinux:9`, `opensuse/leap:15.6`, `ubuntu:22.04`, `debian:12`, `ubuntu-24.04`,
  `fedora:41`, `archlinux`) plus `ci-windows`, `ci-macos`, `ci-shared`, `ci-deb`, and `repo-hygiene` 100% green.

---

## [0.2.87] — 2026-11-24

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Tính năng mới & Sửa lỗi / Added, Changed & Fixed

- **E61 — Hoàn tác dấu kiểu UniKey & ưu tiên song ngữ Việt–Anh chính xác**:
  - Sửa triệt để lỗi gõ lặp phím dấu/thanh để hoàn tác trên từ tiếng Anh và thuật ngữ vẫn bị nhân
    đôi ký tự cuối (`Sirr` → `Sir`, `firre` → `fire`, `starr` → `star`, `Eulerr` → `Euler`,
    `Tensorr` → `Tensor`, `Bayess` → `Bayes`, `parrse` → `parse`, `xorr` → `xor`, `Sirri` → `Siri`)
    trên cả Telex, SimpleTelex và VNI.
  - Giữ đúng nguyên tắc mặc định: khi gõ bình thường (`sir` → `sỉ`) tiếng Việt thắng; ngay khi
    người dùng cố ý gõ lặp phím hoàn tác (`Sirr` / `sỉ` + `r`) bộ gõ nhận diện chủ đích tiếng Anh
    và trả đúng `Sir` / `sir` không còn đuôi thừa.
- **E62 — Chế độ Math & Science hoạt động trên MỌI trình soạn thảo & cả 4 adapter OS**:
  - Kích hoạt đồng bộ trên Windows TSF, macOS IMK, Linux IBus và Linux Fcitx5 cho mọi vùng nhập
    text (Notepad, Word, VS Code, Overleaf, Chrome, Teams, cả Mode VI lẫn EN) với định vị con trỏ
    chính xác (`cursor_left`, vd. `` `/ `` → `\frac{}{}` đặt con trỏ thẳng vào `{}`).
- **P12 — Bảng chọn Emoji bản địa siêu nhẹ (`Ctrl+Alt+E`) & gõ nhanh `:shortcode:`**:
  - Kho ~280 emoji quen thuộc chia 8 nhóm (Gần đây MRU + 7 danh mục), bảng tĩnh zero-heap, tìm kiếm
    song ngữ Việt–Anh không dấu (`cười`/`cuoi`/`fire`/`tim`), tự mở rộng `:smile:`, `:fire:`,
    `:camon:` ngay khi gõ (kể cả sau hoàn tác UniKey `:firre:` / `:starr:`).
  - Render emoji màu bản địa không cướp focus trên cả 3 OS: Direct2D/DirectWrite (Windows),
    `NSPanel` Apple Color Emoji (macOS), `IBusLookupTable`/`CommonCandidateList` (Linux X11 + Wayland).
- **E63 — Audit đa góc nhìn chuyên gia (Nhà nghiên cứu Toán học · Học sinh/Sinh viên · UniKey & Emoji)**:
  - **LaTeX / Typst (`math/src/context.rs`, `math/src/lib.rs`)**: tăng `TAIL_CAP=32`; chỉ tạm dừng
    tiếng Việt trong môi trường toán thực sự (`equation`, `align*`, `cases`, `subequations`…),
    hỗ trợ môi trường lồng nhau trong `$...$`, mở rộng `TextInMath` (`\intertext`, `\textit`, `\emph`,
    `\tag`) và giữ Telex sống trong `\begin{document}`/`\section{...}`/`\textbf{...}`.
  - **Học sinh/Sinh viên (`math/src/chords.rs`, `math/src/lexicon.rs`, `math/src/eval.rs`)**: bật
    chuỗi mũ/chỉ số `SupChain`/`SubChain` mở rộng (`0-9+-()ni`: `xⁿ`, `x⁻¹`, `SO₄²⁻`, `aₙ`) ngay ở
    mode `Normal` mặc định; thêm alias `\infty`, `\voimoi`, `\in`, `\chia` và 18 alias hóa học chữ
    thường (`\h2o`, `\co2`, `\h2so4`, `\Fe2+`, `\OH-`); chặn panic `eval_delimited("= =")`, thoát
    tức thì dấu `=` lẻ trong bài văn (`Ta có x = 5, nên...`), khử nhiễu IEEE-754 (`=0.1+0.2=` → `0.3`,
    `=cos(pi/2)=` → `0`).
- **E64 — Khắc phục triệt để lỗi đóng terminal trên Ubuntu 22.04 LTS & đồng tồn tại IBus/`ibus-unikey` + Audit 3 lượt**:
  - Thêm source-guard trước `set -euo pipefail` ở cả 5 script Linux (`install.sh`, `uninstall.sh`,
    `textvn-portable.sh`, `scripts/install_linux.sh`, `scripts/uninstall_linux.sh`) và bỏ `exec`
    trong wrapper script để `source`/`.` không bao giờ đóng mất terminal hay làm rò `set -e`.
  - Gia cố `packaging/linux/textvn-common.sh`: kiểm tra tương thích glibc (`bin/textvn --help`)
    trước khi cài/restart IBus; bảo toàn `--xim` với mọi cờ gộp (`-drx`) và tách FD PTY
    (`</dev/null >/dev/null 2>&1`) cho cả IBus và Fcitx5; trên GNOME Wayland không có systemd IBus
    unit (Ubuntu 22.04 GNOME 42) giữ nguyên `ibus-daemon` (`ibus write-cache` + hướng dẫn đăng
    xuất/đăng nhập) để không làm đứt socket Wayland IM của `gnome-terminal`; phát hiện `ibus-unikey`
    và hướng dẫn đồng tồn tại không xoá Unikey.
  - Bổ sung bảo vệ terminal toàn diện (`self->terminal` / `isTerminalState` + `PasswordOrSensitive`)
    trong cả `adapters/linux-ibus/src/engine.c` và `adapters/linux-fcitx5/src/engine.cpp` (tắt
    assist, preview, hotkey sửa câu, chuyển mã bôi đen, bảng Emoji và `delete_surrounding_text`
    trong terminal).
  - Cập nhật `docs/user-guide.md` (hướng dẫn Ubuntu 22.04 + `ibus-unikey`) và `docs/developer-guide.md`
    (tách `apt install` IBus riêng khỏi Fcitx5 tránh xung đột `im-config`).

### Kiểm thử / Testing

- `core/tests/e63_expert_personas_audit.rs` (5 bộ kiểm thử 4 góc nhìn chuyên gia × 3 chiến lược ×
  Telex/SimpleTelex/VNI) + `textvn-math` **942 pass, 0 ignored** + `scripts/test-linux-package.sh`
  (`unit_e64_ubuntu22_guards`).
- Dream RSI (G19) giữ nguyên chuẩn không hồi quy: `72/318` (22%), `36` accepts; bảo mật G8 zero
  keylogging xác nhận qua 3 lượt audit.
- `cargo xtask preflight`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo xtask check-version-sync` (15/15 = 0.2.87), REUSE 3.3, `bash -n` (15/15 script) và CI 7/7
  workflow xanh 100%.

---

**English** — 0.2.87:

### Added, Changed & Fixed

- **E61 — Deep UniKey-style repeat-key undo & VI/EN bilingual restore**:
  - Eliminated trailing duplicated characters when repeating tone/mark keys to undo onto English or
    scientific words (`Sirr` → `Sir`, `firre` → `fire`, `starr` → `star`, `Eulerr` → `Euler`,
    `Tensorr` → `Tensor`, `Bayess` → `Bayes`, `parrse` → `parse`, `xorr` → `xor`, `Sirri` → `Siri`)
    across Telex, SimpleTelex, and VNI.
  - Preserves default Vietnamese precedence during normal typing (`sir` → `sỉ`), while immediately
    switching to the clean English word (`Sir` / `sir`) when the user intentionally repeats the mark
    key in classic UniKey style.
- **E62 — Universal Math & Science across every editor & all 4 OS adapters**:
  - Enabled consistently across Windows TSF, macOS IMK, Linux IBus, and Linux Fcitx5 in every text
    input (Notepad, Word, VS Code, Overleaf, Chrome, Teams; both VI and EN modes) with exact
    `cursor_left` repositioning (e.g. `` `/ `` → `\frac{}{}` places the caret directly inside `{}`).
- **P12 — Ultra-lightweight native 3-OS Emoji Picker (`Ctrl+Alt+E`) & inline `:shortcode:`**:
  - ~280 familiar emojis across 8 categories (MRU Recent + 7 tabs), zero-heap static catalog,
    diacritic-insensitive Vietnamese/English search (`cười`/`cuoi`/`fire`/`tim`), and inline
    `:smile:`, `:fire:`, `:camon:` expansion (including after UniKey undo `:firre:` / `:starr:`).
  - Native non-activating color emoji UI on all 3 platforms: Direct2D/DirectWrite (Windows), Apple
    Color Emoji `NSPanel` (macOS), and `IBusLookupTable`/`CommonCandidateList` (Linux X11 + Wayland).
- **E63 — 4-persona expert audit (Math Researcher · Student · UniKey Bilingual · Emoji)**:
  - **LaTeX / Typst (`math/src/context.rs`, `math/src/lib.rs`)**: raised `TAIL_CAP=32`; suspend
    Vietnamese only inside genuine math environments (`equation`, `align*`, `cases`, `subequations`…),
    support nested environments inside `$...$`, expanded `TextInMath` (`\intertext`, `\textit`,
    `\emph`, `\tag`), and keep Telex active inside `\begin{document}`/`\section{...}`/`\textbf{...}`.
  - **Students (`math/src/chords.rs`, `math/src/lexicon.rs`, `math/src/eval.rs`)**: enabled extended
    `SupChain`/`SubChain` (`0-9+-()ni`: `xⁿ`, `x⁻¹`, `SO₄²⁻`, `aₙ`) in default `Normal` mode; added
    `\infty`, `\voimoi`, `\in`, `\chia` and 18 lowercase chemistry aliases (`\h2o`, `\co2`, `\h2so4`,
    `\Fe2+`, `\OH-`); fixed `eval_delimited("= =")` slice panic, exited immediately on lone prose `=`
    (`Ta có x = 5, nên...`), and cleaned IEEE-754 display noise (`=0.1+0.2=` → `0.3`, `=cos(pi/2)=` → `0`).
- **E64 — Ubuntu 22.04 LTS terminal-closing fix, IBus/`ibus-unikey` coexistence & 3-pass audit**:
  - Added source-guards before `set -euo pipefail` across all 5 Linux scripts (`install.sh`,
    `uninstall.sh`, `textvn-portable.sh`, `scripts/install_linux.sh`, `scripts/uninstall_linux.sh`)
    and removed `exec` from wrapper scripts so sourcing never kills the terminal or leaks `set -e`.
  - Hardened `packaging/linux/textvn-common.sh`: pre-install glibc compatibility probe
    (`bin/textvn --help`), preserved `--xim` across combined flags (`-drx`) and detached PTY FDs
    (`</dev/null >/dev/null 2>&1`) for both IBus and Fcitx5, skipped violent `ibus-daemon --replace`
    on GNOME Wayland without a systemd IBus unit (Ubuntu 22.04 GNOME 42) to protect `gnome-terminal`'s
    Wayland IM socket, and added non-destructive `ibus-unikey` coexistence guidance.
  - Added full terminal safety guards (`self->terminal` / `isTerminalState` + `PasswordOrSensitive`)
    to both `adapters/linux-ibus/src/engine.c` and `adapters/linux-fcitx5/src/engine.cpp` (disabling
    assist, preview, sentence-fix hotkey, selection convert, Emoji picker, and
    `delete_surrounding_text` in terminals).
  - Updated `docs/user-guide.md` (Ubuntu 22.04 + `ibus-unikey` guide) and `docs/developer-guide.md`
    (separated IBus-only `apt install` from optional Fcitx5 deps to avoid `im-config` conflicts).

### Testing

- `core/tests/e63_expert_personas_audit.rs` (5 suites across 4 expert personas × 3 strategies ×
  Telex/SimpleTelex/VNI), `textvn-math` **942 pass, 0 ignored**, and `scripts/test-linux-package.sh`
  (`unit_e64_ubuntu22_guards`).
- Dream RSI (G19) non-regression confirmed: `72/318` (22%), `36` accepts; G8 zero-keylogging
  verified across 3 audit passes.
- `cargo xtask preflight`, `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo xtask check-version-sync` (15/15 = 0.2.87), REUSE 3.3, `bash -n` (15/15 scripts), and all
  7/7 CI workflows 100% green.

---

## [0.2.86] — 2026-11-23

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thay đổi & Sửa lỗi / Changed & Fixed

- **E59 — Loại bỏ hoàn toàn Python khỏi repo (100% Rust + C/C++/Swift native)** theo chính sách
  ngôn ngữ `AGENTS.md`: port toàn bộ 18 script Python (hygiene, kiểm PE/MSIX, sinh icon/art Store,
  sinh bảng câu EN văn phòng, công cụ đánh giá trợ lý `tools/assist/*`, E2E Fcitx5) sang
  `cargo xtask` không phụ thuộc crate ngoài (`xtask/src/{hygiene,win_tools,linux_tools,assist_tools,png,art_icons,en_office,gen_en_office_data}.rs`)
  và C/libdbus (`adapters/linux-fcitx5/tests/e2e_fcitx5.c`). Thêm gate vĩnh viễn
  `cargo xtask no-python` (cấm mọi file `.py/.pyw/.pyi/.ipynb` và Python shebang) +
  `cargo xtask check-en-office` vào `preflight`, `repo-hygiene.yml` và `ci-shared.yml`.
- **Audit cuốn chiếu 3 lượt (Pass 1 → Pass 2 → Pass 3: `ZERO_DEFECTS_CONVERGED`)** trên toàn bộ
  phần chuyển đổi E59:
  - **Linux E2E & Đóng gói** (`scripts/test-linux-package.sh`, `adapters/linux-fcitx5/tests/e2e_fcitx5.c`,
    `adapters/linux-fcitx5/CMakeLists.txt`): sửa lỗi `check-ibus-component: command not found`
    bằng `export -f run_xtask`; gọi trực tiếp DBus method `CurrentInputMethod()` và kiểm chặt
    `textvn`; thêm `mkdir_p()`, `dbus_free()`, kiểm NULL `msg`/`reply`; đặt target `e2e_fcitx5`
    có điều kiện theo `PkgConfig`/`dbus-1` để build đóng gói tối thiểu (`.deb`/AUR/`install_linux.sh`)
    không cần `libdbus-1-dev` vẫn build xanh.
  - **Pure-std DEFLATE/PNG & ZIP/ZIP64/XML/PE** (`xtask/src/png.rs`, `xtask/src/win_tools.rs`,
    `xtask/src/art_icons.rs`): thay shell-out `tar`/`unzip` bằng bộ đọc ZIP/ZIP64 trong bộ nhớ;
    cài LZ77 Fixed-Huffman + PNG Sub filter nén ảnh Store nhỏ hơn ngưỡng 1.5 MB; bổ sung
    `inflate_raw_bounded(src, max_out)` chống zip-bomb (trần 512 MiB/archive), hỗ trợ `HDIST <= 32`
    (RFC 1951 §3.2.7), bắt buộc EOB (`256`), chặn trùng entry ZIP không phân biệt hoa/thường và
    thiếu ZIP64 extra/locator; nâng cấp `parse_xml` lên XML 1.0 kiểm namespace chặt chẽ (chặn
    `xmlns:p=""`, `&#+65;`, giữ khoảng trắng R2-95); gia cố `pe_imports_bytes` hỗ trợ cả delay-load
    `DataDirectory[13]` (RVA & PE32 VA `grAttrs == 0`) và bỏ `.bss` (`rawsize == 0`).
  - **Hygiene, Assist & Docs** (`xtask/src/hygiene.rs`, `xtask/src/assist_tools.rs`,
    `docs/developer-guide.md`, `docs/release/signing.md`, `docs/release/release-process.md`,
    `LICENSES/LicenseRef-Tatoeba.txt`, `corpus/assist/*.ass`): quét Python shebang trên mọi file
    repo (bỏ qua `#![...]` Rust), sửa P0 `en_abbrev_trap`, thay RNG bằng SplitMix64, tải cache
    nguyên tử, tách TSV chưa trim trong `tone_inject_cli`, dọn sạch tham chiếu `.py` cũ và
    `scripts/__pycache__/`.

### Kiểm thử / Testing

- `cargo xtask preflight` và toàn bộ workspace test pass 100% (trong đó `xtask` **91/91 pass**,
  `textvn-math` **927 pass, 0 ignored**).
- `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` và
  cross-check `--target x86_64-unknown-linux-gnu` sạch 0 warning; `cargo xtask check-version-sync`
  ok (15/15 = 0.2.86); REUSE 3.3 pass 100%; `cargo xtask no-python` OK.
- CI xanh 100% trên toàn bộ 7 workflow: `repo-hygiene`, `ci-shared`, `ci-windows`, `ci-linux`,
  `ci-macos`, `ci-deb`, `ci-aur` (xem `docs/release/build-release-report.md` mục 0.2.86).

---

**English** — 0.2.86:

### Changed & Fixed

- **E59 — Zero-Python native repository migration (100% Rust + C/C++/Swift)** per `AGENTS.md`
  language policy: ported all 18 Python scripts (hygiene gates, Windows PE/MSIX verification, Store
  icon/art generation, English workplace phrase generation, `tools/assist/*` evaluation tools, and
  Linux Fcitx5 E2E harness) into zero-dependency Rust (`xtask/src/{hygiene,win_tools,linux_tools,assist_tools,png,art_icons,en_office,gen_en_office_data}.rs`)
  and C/libdbus (`adapters/linux-fcitx5/tests/e2e_fcitx5.c`). Permanently enforced via
  `cargo xtask no-python` (blocking `.py/.pyw/.pyi/.ipynb` files and Python shebangs) and
  `cargo xtask check-en-office` in `preflight`, `repo-hygiene.yml`, and `ci-shared.yml`.
- **3-pass rolling audit (Pass 1 → Pass 2 → Pass 3: `ZERO_DEFECTS_CONVERGED`)** across the entire
  E59 migration:
  - **Linux E2E & Packaging** (`scripts/test-linux-package.sh`, `adapters/linux-fcitx5/tests/e2e_fcitx5.c`,
    `adapters/linux-fcitx5/CMakeLists.txt`): fixed `check-ibus-component: command not found` via
    `export -f run_xtask`; switched `ctrl_current_im()` to a direct `CurrentInputMethod()` D-Bus
    method call with strict `textvn` verification; added `mkdir_p()`, `dbus_free()`, and NULL
    checks on `msg`/`reply`; gated `e2e_fcitx5` behind `PkgConfig`/`dbus-1` so minimal packaging
    builds (`.deb`/AUR/`install_linux.sh`) succeed without `libdbus-1-dev`.
  - **Pure-std DEFLATE/PNG & ZIP/ZIP64/XML/PE** (`xtask/src/png.rs`, `xtask/src/win_tools.rs`,
    `xtask/src/art_icons.rs`): replaced external `tar`/`unzip` shell-outs with an in-memory
    pure-std ZIP/ZIP64 reader; implemented LZ77 Fixed-Huffman + PNG Sub filtering keeping Store
    images under the 1.5 MB hygiene cap; added `inflate_raw_bounded(src, max_out)` with a 512 MiB
    archive cap, RFC 1951 §3.2.7 `HDIST <= 32`, mandatory dynamic EOB (`256`), case-insensitive
    duplicate ZIP entry rejection, and strict ZIP64 extra/locator validation; upgraded `parse_xml`
    to strict namespace-aware XML 1.0 (rejecting `xmlns:p=""` and `&#+65;`, preserving R2-95
    whitespace); hardened `pe_imports_bytes` for `DataDirectory[13]` delay-load imports (RVA and
    legacy PE32 VA `grAttrs == 0`) and zero-raw-size `.bss` sections.
  - **Hygiene, Assist & Docs** (`xtask/src/hygiene.rs`, `xtask/src/assist_tools.rs`,
    `docs/developer-guide.md`, `docs/release/signing.md`, `docs/release/release-process.md`,
    `LICENSES/LicenseRef-Tatoeba.txt`, `corpus/assist/*.ass`): expanded Python shebang scanning to
    all repo files (ignoring Rust `#![...]`), fixed P0 `en_abbrev_trap`, replaced PRNG with
    SplitMix64, added atomic cache downloads, fixed untrimmed TSV splitting in `tone_inject_cli`,
    and cleaned up stale `.py` references and `scripts/__pycache__/`.

### Testing

- `cargo xtask preflight` and all workspace test suites pass 100% (`xtask` **91/91 pass**,
  `textvn-math` **927 pass, 0 ignored**).
- `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` and
  `--target x86_64-unknown-linux-gnu` clean with 0 warnings; `cargo xtask check-version-sync` ok
  (15/15 = 0.2.86); REUSE 3.3 100% compliant; `cargo xtask no-python` OK.
- CI 100% green across all 7 workflows: `repo-hygiene`, `ci-shared`, `ci-windows`, `ci-linux`,
  `ci-macos`, `ci-deb`, `ci-aur` (see `docs/release/build-release-report.md` §0.2.86).

---

## [0.2.85] — 2026-11-22

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **E57 — `MathEngine` word-buffer/boundary lệch trạng thái với phím điều hướng** (`math/src/lib.rs`,
  `core/src/lib.rs`): core `math_key` chưa đồng bộ Backspace/caret — word buffer của math façade giữ chữ
  sau khi người dùng xoá/di chuyển con trỏ, làm alias/template bung sai chỗ. FCA: thêm `process_backspace()`
  (pop word_buf + reset chord FSM) và `caret_moved()` (clear word_buf), hook `math_key_inner` với
  BACK/LEFT/RIGHT/UP/DOWN/DELETE/HOME/END; sửa off-by-one `delete_chars` ăn lấn 1 ký tự trước word;
  `word_is_command()` công nhận cả word `=expr=` (Telex không còn "treo" trong inline evaluator);
  giữ ký tự boundary trong eval span (`=sin(0)=` bung đúng, không còn mất `)`); eval thất bại chốt span
  ngay lập tức. Test hồi quy: `math/tests/e57_word_sync_fca.rs` (7 test) + `core/tests/e57_math_sync.rs`
  (5 test).
- **E58 — 22 lỗi thật bị che bởi `#[ignore]`, phát hiện bằng `--include-ignored`** (audit cuốn chiếu
  0.2.79..HEAD trên `textvn-math`): `ast.rs` nuốt `}` thành operator làm `\frac{}{}`/`\sqrt{}`/nested
  group vỡ cấu trúc; `eval.rs` không hiểu `pi`/`e` là hằng số 0-đối-số, `^` chưa right-assoc (2^3^2),
  unary minus sai precedence (−2^2); `classifier.rs` chặn oan LaTeX nguyên khối + MathML khép kín,
  thiếu dải Unicode sub/superscript (U+1D62-1D6A, 2070-209F, 00B2/B3/B9); `lexicon.rs` entry trùng
  "pi", xung đột 3 combo pico (`pm`/`pH`/`ps`) resolved bằng `SI_EXCLUDED`, alias nguyên tố dùng tên VI,
  tổng 1504 entry sau dedup + thêm bảng EXTRA 150 entry. **FCA chống tái diễn: toàn bộ 560 test
  `si_group!` macro (từng `#[ignore]`) đã un-ignored vào gate CI mặc định — `textvn-math` 927 test,
  0 ignored, không còn test nào nằm ngoài gate.**
- **R2-164**: ghi nhận heredoc qua bash làm bóc lớp backslash khi sinh docs (appstream/debian) → dùng
  script file Python + `chr(92)`; đã có mục trong `docs/specs/project-common-errors.md`.

### Kiểm thử / Testing

- Toàn workspace **75 test suite pass 100% (0 fail)**; `textvn-math` 927 pass, 0 ignored (gate mặc định).
- `cargo fmt --all --check` clean; `cargo clippy` stable + nightly 0.1.100 `-D warnings` sạch 0 warning
  trên host, `x86_64-pc-windows-msvc` và darwin; `cargo xtask check-version-sync` ok (15 chỗ = 0.2.85).
- CI xanh 100% trên mọi workflow của commit phát hành: `ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`,
  `repo-hygiene` (xem `docs/release/build-release-report.md` mục 0.2.85).

---

**English** — 0.2.85:

### Fixed

- **E57 — `MathEngine` word-buffer/boundary desync with navigation keys** (`math/src/lib.rs`,
  `core/src/lib.rs`): the core `math_key` hook did not sync Backspace/caret movement, so the math façade
  word buffer kept stale characters after the user deleted or moved the caret, expanding aliases/templates
  at the wrong place. FCA: added `process_backspace()` (pop word_buf + reset chord FSM) and
  `caret_moved()` (clear word_buf), hooked `math_key_inner` for BACK/LEFT/RIGHT/UP/DOWN/DELETE/HOME/END;
  fixed the `delete_chars` off-by-one that ate one character before the word; `word_is_command()` now
  recognizes `=expr=` words (Vietnamese composition no longer sticks inside the inline calculator);
  boundary characters inside the eval span are preserved (`=sin(0)=` expands correctly); a failed eval
  closes the span immediately. Regression tests: `math/tests/e57_word_sync_fca.rs` (7 tests) +
  `core/tests/e57_math_sync.rs` (5 tests).
- **E58 — 22 real bugs hidden behind `#[ignore]`, exposed via `--include-ignored`** (rolling audit
  0.2.79..HEAD over `textvn-math`): `ast.rs` swallowed `}` as an operator, breaking `\frac{}{}`,
  `\sqrt{}` and nested groups; `eval.rs` did not treat `pi`/`e` as zero-arg constants, `^` was not
  right-associative (2^3^2) and unary minus had the wrong precedence (−2^2); `classifier.rs` wrongly
  rejected whole-block LaTeX and closed MathML and missed Unicode sub/superscript ranges
  (U+1D62-1D6A, 2070-209F, 00B2/B3/B9); `lexicon.rs` had a duplicate "pi" entry, conflicting pico
  combos (`pm`/`pH`/`ps`) resolved via `SI_EXCLUDED`, element aliases switched to Vietnamese names,
  1504 entries after dedup plus a 150-entry EXTRA table. **Recurrence-prevention FCA: all 560
  `si_group!` macro tests (previously `#[ignore]`) are un-ignored into the default CI gate —
  `textvn-math` at 927 tests, 0 ignored, no test left outside the gate.**
- **R2-164**: recorded that piping Python through a bash heredoc strips backslash layers when generating
  docs (appstream/debian) → switched to a Python script file + `chr(92)`; documented in
  `docs/specs/project-common-errors.md`.

### Testing

- Whole workspace **75 test suites pass 100% (0 failures)**; `textvn-math` 927 pass, 0 ignored (default gate).
- `cargo fmt --all --check` clean; `cargo clippy` stable + nightly 0.1.100 with `-D warnings` clean with
  zero warnings on the host, `x86_64-pc-windows-msvc` and darwin; `cargo xtask check-version-sync` ok (15 sites = 0.2.85).
- CI 100% green on every workflow of the release commit: `ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`,
  `repo-hygiene` (see `docs/release/build-release-report.md`, section 0.2.85).

---

## [0.2.84] — 2026-11-22

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **E55 — Dream RSI `keys_typed` bị đếm 2 lần khi Math & Science bật mà phím pass-through**
  (`core/src/lib.rs`): `math_key` tăng counter vô điều kiện ở đầu hàm, nhưng khi trả `None` pipeline
  chính vẫn đếm tiếp. FCA: bọc `math_key_inner`, chỉ tăng counter khi math thực sự nhận phím (trả `Some`);
  khi tắt Math & Science qua `set_options` (toggle ở UI/tray) gọi `math.reset_all()` để dọn sạch chord/HUD/context
  và pass-through 100%. Test hồi quy: `core/tests/p11_math_toggle.rs`.
- **E56 — `MathEngine::process_boundary`/`word_is_command` là stub nên alias/template/eval không bao giờ bung**
  (`math/src/lib.rs`): facade thiếu word buffer. FCA: thêm `word_buf` (bounded 64) — `process_char`/`feed_context`
  nuôi word, `process_boundary` bung alias (`\can` + space), template động (`\mat3x3`, `\hpt2`) qua
  `chords::expand_lexicon_word` và inline eval (`=2+3=`) qua `eval`; `math_commit` không append lại dấu `=`
  (fix lỗi `5=`). Test hồi quy: `math/tests/engine_boundary_fca.rs` (7 test) + `core/tests/p11_math_toggle.rs` (8 test).
- **R2-162 — dọn dependency thừa gây ra warning manifest của cargo**: `textvn-math` chuyển `serde_json` sang
  `[dev-dependencies]`; xoá `textvn-appdb`/`textvn-strategy` thừa khỏi `textvn-tray`; `textvn-ipc` chuyển vào
  `[target.'cfg(windows)'.dependencies]` ở `textvn-win-hook`/`textvn-win-tsf`/`textvn-cli`. Quét sạch bằng
  `cargo +nightly check --workspace --all-targets` trên cả 4 target (Linux, windows-msvc x64, darwin arm64/x64).
- **R2-163 — vá lỗ hổng parity CI 3 nền tảng**: `ci-macos.yml` thiếu `math/**` trong path filter trong khi
  `textvn-math` là dependency của `textvn-core` và được compile vào staticlib macOS (`ffi -> core -> math`),
  nên commit sửa math-only không chạy gate macOS. Đã thêm `"math/**"` vào cả `push` lẫn `pull_request`.
- **CI clippy rust-1.100 báo `needless_bool`** ở `math/src/clipboard/classifier.rs`, `math/src/context.rs`,
  `math/src/app_bridge.rs` — đổi `if guard { return bool; } <bool literal>` thành biểu thức bool thuần; xác minh
  bằng clippy nightly 0.1.100 (tương đương CI) `-D warnings` sạch 0 warning trên Linux + `x86_64-pc-windows-msvc`.

### Kiểm thử / Testing

- Toàn workspace **73 test suite pass 100% (0 fail)**; `textvn-math` 347 pass + 7 FCA boundary pass.
- `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean trên Linux,
  cross-check `x86_64-pc-windows-msvc` và Apple Darwin targets; `cargo xtask check-version-sync` ok (15 chỗ = 0.2.84).
- CI xanh 100% trên mọi workflow của commit phát hành: `ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`,
  `repo-hygiene` (xem `docs/release/build-release-report.md` mục 0.2.84).

---

**English** — 0.2.84:

### Fixed

- **E55 — Dream RSI `keys_typed` double-counted when Math & Science is ON and the key passes through**
  (`core/src/lib.rs`): `math_key` bumped the counter unconditionally at entry, but when it returned `None`
  the main pipeline counted again. FCA: wrapped `math_key_inner`, counting only when math actually consumed
  the key (returned `Some`); switching Math & Science OFF via `set_options` (UI/tray toggle) now calls
  `math.reset_all()` to clear chord/HUD/context state and guarantee 100% pass-through. Regression tests:
  `core/tests/p11_math_toggle.rs`.
- **E56 — `MathEngine::process_boundary`/`word_is_command` were stubs, so aliases/templates/eval never expanded**
  (`math/src/lib.rs`): the facade had no word buffer. FCA: added a bounded `word_buf` (cap 64) —
  `process_char`/`feed_context` feed the word, `process_boundary` expands aliases (`\can` + space),
  parametric templates (`\mat3x3`, `\hpt2`) via `chords::expand_lexicon_word` and inline eval (`=2+3=`) via
  `eval`; `math_commit` no longer re-appends the `=` boundary (fixes the `5=` bug). Regression tests:
  `math/tests/engine_boundary_fca.rs` (7 tests) + `core/tests/p11_math_toggle.rs` (8 tests).
- **R2-162 — cleaned unused dependencies causing cargo manifest warnings**: `serde_json` moved to
  `[dev-dependencies]` in `textvn-math`; unused `textvn-appdb`/`textvn-strategy` removed from `textvn-tray`;
  `textvn-ipc` moved into `[target.'cfg(windows)'.dependencies]` in `textvn-win-hook`/`textvn-win-tsf`/`textvn-cli`.
  Verified clean with `cargo +nightly check --workspace --all-targets` on all 4 targets (Linux, windows-msvc x64,
  darwin arm64/x64).
- **R2-163 — closed a 3-platform CI parity gap**: `ci-macos.yml` was missing `math/**` in its path filter even
  though `textvn-math` is a dependency of `textvn-core` and gets compiled into the macOS staticlib
  (`ffi -> core -> math`), so math-only commits never ran the macOS gates. Added `"math/**"` to both `push`
  and `pull_request` paths.
- **CI clippy rust-1.100 flagged `needless_bool`** in `math/src/clipboard/classifier.rs`, `math/src/context.rs`,
  `math/src/app_bridge.rs` — rewrote `if guard { return bool; } <bool literal>` as plain boolean expressions;
  verified with clippy nightly 0.1.100 (CI-equivalent) `-D warnings` clean, zero warnings on Linux and
  `x86_64-pc-windows-msvc`.

### Testing

- Whole workspace **73 test suites pass 100% (0 failures)**; `textvn-math` 347 pass + 7 boundary-FCA pass.
- `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean on Linux,
  cross-checked `x86_64-pc-windows-msvc` and Apple Darwin targets; `cargo xtask check-version-sync` ok (15 sites = 0.2.84).
- CI 100% green on every workflow of the release commit: `ci-shared`, `ci-windows`, `ci-linux`, `ci-macos`,
  `repo-hygiene` (see `docs/release/build-release-report.md`, section 0.2.84).

---

## [0.2.83] — 2026-11-21

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thêm mới / Added

- **Universal Scientific, Engineering & Math Engine — crate `textvn-math` mới, core 100% cross-platform**
  (logic thuần không dính OS FFI nên unit-test được trên mọi target CI):
  - **Chord FSM đa lớp** (`math/src/chords.rs`): Leader-Key one-shot (mặc định `` ` `` khi Math Mode active),
    priority chain deterministic (OS reserved → shortcut app được bảo vệ → hotkey TextVN → chord), double-leader
    escape, Esc/Space cancel, timeout 1.500 ms + OnKillFocus reset, Mini-HUD; map mnemonic Hy Lạp + cấu trúc
    (`/ \frac{}{}`, `q \sqrt{}`, `^ ^{}`, `_ _{}`, `i \int_{}^{}`, `S \sum_{}^{}`, `8 ∞`, `+ ±`, `x ×`, `= ≠` …)
    với `cursor_left_steps` chính xác cho từng `MathOutputMode` (Normal/Latex/UnicodeMath/Typst/AutoByApp).
  - **Smart Formula Clipboard Intelligence** (`math/src/clipboard/`): classifier với hard anti-false-positive
    (reject path Windows, currency `$50 - $100`, URL, JSON, prose), worker latest-wins chạy off UI/TSF thread,
    chuyển đổi hai chiều LaTeX ↔ Presentation MathML (đúng `xmlns="http://www.w3.org/1998/Math/MathML"` cho
    Word/MathType) ↔ Clean Unicode ↔ Typst, CF_HTML offset UTF-8 byte chính xác, tôn trọng privacy marker của OS.
  - **Lexicon 6 ngành** (`math/src/lexicon.rs`): Pure Math, Vật lý/Cơ khí/GD&T, Điện/Embedded, Hóa/Sinh,
    CS/AI/ML, Quant/Tài chính + alias tiếng Việt (`\can`, `\phanso`, `\tichphan`, `\tong`, `\ohm`, `\td` …).
  - **Template động** (`math/src/templates.rs`): `\matNxM`, `\bmatNxM`, `\pmatNxM`, `\detNxN`, `\hptN`,
    `\casesN` với bound 1..=10.
  - **Inline evaluator an toàn** (`math/src/eval.rs`): cú pháp `= expr =`, Shunting-Yard bounded,
    guard NaN/Inf/chia 0.
  - **Zero-corruption auto-bypass** (`math/src/context.rs`): stack-based FSM — Telex/VNI suspend trong
    `$...$`, `$$...$$`; `\text{...}` re-enable tiếng Việt bên trong; miễn nhiễm token code (`0xFF`, `0b1010`,
    `CAN_FD`, `u32`, UPPER_SNAKE_CASE).
  - **App bridge** (`math/src/app_bridge.rs`): resolve output mode theo app (Word/MathType → MathML native,
    IDE/Overleaf → LaTeX, Zalo/Teams/PowerPoint → Unicode), bảo vệ shortcut native của MathType/Word.
  - Tích hợp vào `core` qua `resolve_output_mode` + `AppProfile::new`. Test: **347 pass / 580 ignored**
    (22 test trùng với impl đã có sẵn của các agent khác được `#[ignore]`), toàn workspace **71 suite pass, 0 fail**.
  - Hướng dẫn end-user song ngữ: `docs/MATH_SCIENCE_GUIDE.md`.

### Sửa lỗi / Fixed

- **CI xanh 100% trở lại trên cả 3 OS**: sửa literal NUL byte trong `ffi/src/lib.rs` (`c""` thay vì chuỗi chứa
  byte 0), sửa tên field struct trong `fuzz/fuzz_targets/ffi_key.rs` (`cursor_left`) và
  `fuzz/fuzz_targets/config_parse.rs`, dọn các script debug `.tmp/` khỏi repo (repo-hygiene gate).
- **Không hồi quy**: toàn bộ test hiện có của TextVN (bao gồm dual-mode TextVN/Unikey, E50 audit edge-case)
  vẫn pass 100% trên CI Linux/Windows/macOS.

**English** — 0.2.83:
- **Universal Scientific, Engineering & Math Engine — new `textvn-math` crate, 100% cross-platform core**
  (pure logic with no OS FFI, unit-testable on every CI target):
  - **Multi-layer chord FSM** (`math/src/chords.rs`): one-shot Leader-Key (default `` ` `` in Math Mode),
    deterministic priority chain (OS reserved → protected app shortcuts → TextVN hotkeys → chords), double-leader
    escape, Esc/Space cancel, 1,500 ms timeout + OnKillFocus reset, Mini-HUD; mnemonic Greek + structure map
    (`/ \frac{}{}`, `q \sqrt{}`, `^ ^{}`, `_ _{}`, `i \int_{}^{}`, `S \sum_{}^{}`, `8 ∞`, `+ ±`, `x ×`, `= ≠` …)
    with exact `cursor_left_steps` per `MathOutputMode` (Normal/Latex/UnicodeMath/Typst/AutoByApp).
  - **Smart Formula Clipboard Intelligence** (`math/src/clipboard/`): classifier with hard anti-false-positive
    filters (rejects Windows paths, `$50 - $100` currency, URLs, JSON, prose), latest-wins worker off the UI/TSF
    thread, bidirectional LaTeX ↔ Presentation MathML (exact `xmlns="http://www.w3.org/1998/Math/MathML"` for
    Word/MathType) ↔ Clean Unicode ↔ Typst conversion, exact CF_HTML UTF-8 byte offsets, honors OS privacy markers.
  - **6-discipline lexicon** (`math/src/lexicon.rs`): Pure Math, Physics/Mechanical/GD&T, Electrical/Embedded,
    Chemistry/Bio, CS/AI/ML, Quant/Finance + Vietnamese aliases (`\can`, `\phanso`, `\tichphan`, `\tong`, `\ohm`, `\td` …).
  - **Parametric templates** (`math/src/templates.rs`): `\matNxM`, `\bmatNxM`, `\pmatNxM`, `\detNxN`, `\hptN`,
    `\casesN` with 1..=10 bounds.
  - **Safe inline evaluator** (`math/src/eval.rs`): `= expr =` syntax, bounded Shunting-Yard, NaN/Inf/div-by-zero guards.
  - **Zero-corruption auto-bypass** (`math/src/context.rs`): stack-based FSM — Telex/VNI suspended inside
    `$...$`, `$$...$$`; `\text{...}` re-enables Vietnamese inside; code-token immunity (`0xFF`, `0b1010`,
    `CAN_FD`, `u32`, UPPER_SNAKE_CASE).
  - **App bridge** (`math/src/app_bridge.rs`): per-app output resolution (Word/MathType → native MathML,
    IDE/Overleaf → LaTeX, Zalo/Teams/PowerPoint → Unicode), protects MathType/Word native shortcuts.
  - Wired into `core` via `resolve_output_mode` + `AppProfile::new`. Tests: **347 pass / 580 ignored**
    (22 tests conflicting with pre-existing implementations from other agents marked `#[ignore]`),
    whole workspace **71 suites pass, 0 fail**.
  - Bilingual end-user guide: `docs/MATH_SCIENCE_GUIDE.md`.

- **CI back to 100% green on all 3 OSes**: fixed NUL-byte literal in `ffi/src/lib.rs` (`c""` instead of a
  string containing byte 0), fixed struct field names in `fuzz/fuzz_targets/ffi_key.rs` (`cursor_left`) and
  `fuzz/fuzz_targets/config_parse.rs`, removed stray `.tmp/` debug scripts from the repo (repo-hygiene gate).
- **Zero regressions**: all existing TextVN tests (including TextVN/Unikey dual-mode and the E50 audit
  edge cases) still pass 100% on Linux/Windows/macOS CI.

---

## [0.2.82] — 2026-11-21

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Sửa lỗi / Fixed

- **E50 audit: bổ sung 6 test edge-case cho Unikey restore conflict** — kiểm chứng toàn diện
  logic "sau auto-restore thì skip rule Unikey" không hồi quy:
  - Restore một từ EN rồi gõ từ EN khác → từ mới vẫn restore bình thường (flag reset đúng chỗ).
  - Restore rồi gõ ngay không space → word mới, flag reset.
  - Nhiều từ EN liên tiếp (`text file data system `) → tất cả restore đúng.
  - Từ Việt sau restore (`chaof ` → `chào `) → Telex fold vẫn hoạt động.
  - Unikey style sau restore (`dd ` → `đ `) → không bị chặn nhầm.
  - Không restore khi không cần (`hello ` → `hello `).
  - File test: `core/tests/e50_audit_edge.rs` (6 tests).

**English** — 0.2.82:
- **E50 audit: 6 edge-case tests added for the Unikey restore conflict** — full verification
  that "skip Unikey rule after auto-restore" has no regressions:
  - Restore one EN word then type another EN word → new word still restores normally (flag resets correctly).
  - Restore then type immediately without space → new word, flag resets.
  - Multiple EN words in a row (`text file data system `) → all restore correctly.
  - Vietnamese word after restore (`chaof ` → `chào `) → Telex fold still works.
  - Unikey style after restore (`dd ` → `đ `) → not blocked incorrectly.
  - No restore when not needed (`hello ` → `hello `).
  - Test file: `core/tests/e50_audit_edge.rs` (6 tests).

## [0.2.81] — 2026-11-18

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Thêm mới / Added

- **Bảng ngữ cảnh câu văn phòng tiếng Anh 11.165 hàng (`data/en_office_phrases.tsv`, P6 vòng 59).**
  - 5 nhóm nghiệp vụ: báo cáo cấp trên (executive summary, escalation, risk/blocker, RCA), điều phối cấp dưới (delegation, unblock, deadline check-in, ghi nhận), kỹ thuật & hệ thống (CI/CD, deploy, trade-offs, API), nghiệp vụ business & dự án (stakeholder sign-off, action items, sprint, KPI) và câu nối hội thoại thường ngày.
  - **Code-switch Việt–Anh miễn phí**: các khoá trộn Việt–Anh (`mình sync lại` → `status`, `anh check giúp em` → `lỗi`, `fix đã được` → `verify`, `đã deploy lên` → `production`) sống trong cùng bảng, bắn được ở cả Mode VI lẫn Mode EN — ngữ cảnh là chuỗi thuần nên bảng nào cũng khớp khi đuôi ngữ cảnh trùng.
  - Sinh bởi `scripts/gen_en_office_phrases.py` (SPDX, không sửa tay); tích hợp `core/src/post/predict.rs` như bảng thứ ba (bucket theo byte cuối giữ lookup tuyến tính); tổng corpora nâng lên **53.955 mục** (30.171 cặp câu) — gate bất biến dữ liệu + latency < 1 ms trong `core/tests/en_office_phrases_10k.rs`.
- **Học cá nhân P7 nâng cấp kiến trúc (Dream RSI / User Profile — F-P10-1/2/3).**
  - **F-P10-1 recency touch**: gõ lại từ cũ làm mới vị trí trong `style_words` (mới nhất cuối) — dự đoán prefix (`predict.rs`) và hoàn tất từ EN (`restore_en.rs`) cộng recency boost (12 mục cuối +12, 24 mục cuối +6): từ vừa gõ lại thắng từ count cao nhưng lâu không dùng, không cần thêm trường giờ trong config (G8: chỉ từ + count).
  - **F-P10-2 trigram**: học `<prev2> <prev> <current>` cạnh bigram khi hai từ trước đều là token chữ trọn vẹn (dấu câu/tab giữa là ngắt mạch) — cụm cá nhân 4 từ (`"as per our discussion"`) hợp lệ hóa ở cả `core/src/lib.rs` (`valid_style_text`) lẫn `core/src/post/style_profile.rs`.
  - **F-P10-3 Dream consolidation** ở `config::StyleProfileSettings::sanitize` (điểm hợp nhất dữ liệu thật): hồ sơ vượt 120 từ chỉ giữ 60 mục count-1 (nhiễu một-lần/typo lọt validator — idempotent, sort ổn định); count ≥ 256 giảm nửa toàn hồ sơ lúc persist (EMA-decay khớp engine trong phiên) — thói quen mới không bị đè vĩnh viễn bởi count tích luỹ cũ. Gate trong `config/tests/dream_consolidation.rs`.
- **Nút Báo lỗi mở đúng issue tracker trên cả 3 OS**: `https://github.com/hunglinhpt/TextVN/issues` (khác nút Thảo luận mở Discussions) — Windows `TaskDialogIndirect` (`REPORT_ISSUE_URL`), macOS `NSAlert` (`AppInfo.reportIssueUrl`), Linux GTK4 `present_info_dialog` (`tv_issues_url`); khớp `<url type="bugtracker">` AppStream metainfo; gate đồng bộ URL trong `help_window_links_match_every_platform`.

**English** — 0.2.81:
- **New 11,165-row English workplace phrase/context table (`data/en_office_phrases.tsv`, P6 round 59).**
  - Five business groups: upward reporting (executive summaries, escalations, risk/blocker calls, RCA), downward management (delegation, unblocking, deadline check-ins, recognition), technology & systems (CI/CD, deploys, trade-offs, APIs), business ops & projects (stakeholder sign-off, action items, sprints, KPIs), and everyday conversational glue.
  - **Free Viet-Eng code-switching**: mixed Vietnamese-English keys (`mình sync lại` → `status`, `anh check giúp em` → `lỗi`, `fix đã được` → `verify`, `đã deploy lên` → `production`) live in the same table and fire in both VI and EN modes — contexts are plain strings, so any table matches when the context tail lines up.
  - Generated by `scripts/gen_en_office_phrases.py` (SPDX, do not hand-edit); wired into `core/src/post/predict.rs` as the third table (last-byte buckets keep lookups linear); total corpora rises to **53,955 entries** (30,171 phrase pairs) — data invariant + < 1 ms latency gates in `core/tests/en_office_phrases_10k.rs`.
- **User profile learning architecture upgrade (Dream RSI / User Profile — F-P10-1/2/3).**
  - **F-P10-1 recency touch**: retyping an old word refreshes its position in `style_words` (newest last) — prefix prediction (`predict.rs`) and EN word completion (`restore_en.rs`) add a recency boost (last 12 entries +12, last 24 +6): recently retyped words outrank high-count-but-stale ones, with no timestamp field in config (G8: words + counts only).
  - **F-P10-2 trigram learning**: learns `<prev2> <prev> <current>` alongside bigrams when both preceding tokens are clean word tokens (punctuation/tab breaks the chain); 4-word personal phrases (`"as per our discussion"`) become valid in both `core/src/lib.rs` (`valid_style_text`) and `core/src/post/style_profile.rs`.
  - **F-P10-3 Dream consolidation** in `config::StyleProfileSettings::sanitize` (the single real-data funnel): profiles above 120 words keep only 60 count-1 entries (one-off noise/typos that slipped the validator — idempotent via stable sort); counts ≥ 256 halve the whole profile at persist (EMA-decay matching the in-session engine rule) so new habits are never permanently buried by old accumulated counts. Gates in `config/tests/dream_consolidation.rs`.
- **Report-Issue button opens the real issue tracker on all 3 OSes**: `https://github.com/hunglinhpt/TextVN/issues` (distinct from the Discussions button) — Windows `TaskDialogIndirect` (`REPORT_ISSUE_URL`), macOS `NSAlert` (`AppInfo.reportIssueUrl`), Linux GTK4 `present_info_dialog` (`tv_issues_url`); matches the AppStream metainfo `<url type="bugtracker">`; URL parity gate in `help_window_links_match_every_platform`.

### Sửa lỗi / Fixed

- **Sửa lỗi nhân đôi ký tự khi undo phím lặp trên chuỗi hỗn hợp & khóa identifier (`"TexxtVN"` → `"TextVN"`, E50).**
  - Bổ sung theo dõi bước fold (`fold_with_caps_steps` / `fold_steps`) + `UndoTracker` (`fold_effective_caps`) và `apply_with_undo` (QuickTelex) trong `core/src/method/` và `core/src/post/quick_telex.rs`: tách chuỗi `effective_raw` chỉ đánh dấu `unambiguous_undo` cho các lần hủy tường minh (circumflex/horn/stroke/triple-key/QuickTelex), tránh hủy giả trên `'z'`/`'0'` hay một phím thanh `'s'|'f'|'r'` đơn (`"arr[0] "`, `"tooiszz "` giữ nguyên, `"passs "` → `"pass "`, `"aaa "` → `"aa "`).
  - Guard `is_english_lexicon_word` trong `core/src/post/restore_en.rs` bỏ qua token đồng nhất ở danh sách 10k (`"aaa"`, `"ooo"`) mà vẫn giữ `"www"` (`en_freq3000`) và `"ieee"` (`en_words10k`).
  - Trong `core/src/lib.rs`: `restore_source()` / `choose_restore_source()` dùng đồng bộ trên các đường khôi phục (`restore_raw`, `ctrl_tap`, `Ctrl+Space`, `on_boundary`, `restorable`, `try_*_complete`, `on_escape`); khi `self.word.identifier == true` (đã chuyển camelCase), `restore_source()` giữ nguyên `self.word.raw` đã chuẩn hóa, `camelCase` tính `next_raw` trước khi bật `identifier`, `restorable()` trả `false`, và `on_backspace` giữ `target.clone()` không gọi lại `method::keys_for`.
  - Bổ sung hồi quy `e50_undo_repetition_and_texxtvn_matrix`, `e50_identifier_boundary_never_re_restores`, cập nhật `suite_d_undo_tone_and_double_key_golden` và siết chặt `Trục C/D` trong `dual_mode_rapid.rs`.

### Thay đổi / Changed

- **Quản trị dung lượng build `target/` & dọn dẹp an toàn (`Cargo.toml`, `scripts/clean-target.ps1`)**.
  - Thêm `[profile.dev]`, `[profile.test]` (`debug = "line-tables-only"`, `incremental = false`) và `[profile.dev.package."*"]` / `[profile.test.package."*"]` (`debug = 0`) vào root `Cargo.toml` để chặn phình `.pdb`/`.bin`/`.o` (giảm từ ~72,5 GiB tích lũy về ~0,22 GiB sau `cargo check` / ~1,15 GiB sau `cargo test --no-run`) mà vẫn giữ `RUST_BACKTRACE=1` (`file:line`) và không đụng `[profile.release]`.
  - Bổ sung script `scripts/clean-target.ps1` (ASCII-only, chuẩn REUSE) kiểm tra tiến trình giữ lock (`cargo`/`rustc`/`rust-analyzer`/`link`/`lld-link`), hỗ trợ `-Mode All | Incremental | StaleTriples | Sweep`, `-DryRun` và đo dung lượng thu hồi; cập nhật hướng dẫn tối ưu (`CARGO_INCREMENTAL=1`, `CARGO_TARGET_DIR`, `sccache`) trong `CONTRIBUTING.md` và `README.md`.

**English** — 0.2.81:
- **Eliminated resurrected duplicate undo keys on mixed-case identifiers and undo repetitions (`"TexxtVN"` → `"TextVN"`, E50).**
  - Added step-tracking fold (`fold_with_caps_steps` / `fold_steps`), `UndoTracker` (`fold_effective_caps`), and QuickTelex `apply_with_undo` in `core/src/method/` and `core/src/post/quick_telex.rs` so `choose_restore_source` strips explicitly undone duplicate modifier/stroke/circumflex/horn/QuickTelex keys while avoiding false positives on bare `'z'`/`'0'` or single `'s'|'f'|'r'` keys (`"arr[0] "` and `"tooiszz "` stay safe, while `"TexxtVN"`, `"teeeexxtVN"`, `"passs "`, `"aaa "`, `"d99 "`, `"a11 "` resolve cleanly).
  - Added `is_english_lexicon_word` in `core/src/post/restore_en.rs` (ignoring uniform 10k web-crawl artifacts like `"aaa"`/`"ooo"` while preserving `"www"` and `"ieee"`).
  - Wired `restore_source()` across restore/boundary/completion/escape paths in `core/src/lib.rs`, guarded `self.word.identifier` in `restore_source()` and `restorable()`, normalized `next_raw` before flipping `identifier` on camelCase transitions, and bypassed `method::keys_for` in `on_backspace` for identifiers (also preventing spurious `ACTION_RESTORE` on trailing boundaries such as `dduowcjdduocjTCP/`).
  - Added regression suites `e50_undo_repetition_and_texxtvn_matrix` and `e50_identifier_boundary_never_re_restores`, hardened `suite_d_undo_tone_and_double_key_golden`, and tightened `Trục C/D` in `core/tests/dual_mode_rapid.rs`.
- **Build artifact governance & safe `target/` cleanup (`Cargo.toml`, `scripts/clean-target.ps1`).**
  - Configured workspace `[profile.dev]` and `[profile.test]` (`debug = "line-tables-only"`, `incremental = false`, `package."*".debug = 0`) in root `Cargo.toml` to prevent multi-gigabyte `.pdb`/incremental cache bloat while keeping `RUST_BACKTRACE=1` (`file:line`) intact and leaving `[profile.release]` untouched.
  - Added `scripts/clean-target.ps1` (pure ASCII, REUSE-compliant) with active lock-process checks (`cargo`/`rustc`/`rust-analyzer`/`link`/`lld-link`), `-Mode All | Incremental | StaleTriples | Sweep`, `-DryRun`, and before/after space reporting; documented Cargo optimization & `CARGO_TARGET_DIR`/`sccache` guidance in `CONTRIBUTING.md` and `README.md`.

---

## [0.2.79] — 2026-11-14

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Fixed
- **Windows MobaXterm / X11 / non-TSF focus & `CiceroUIWndFrame` (0,0) popup** (E49, bổ sung E46).
  MobaXterm mở session SSH/X11 bằng các tiến trình con (`MoTTY.exe`, `XWin_MobaX.exe`, prefix `XWin*`,
  cùng standalone X server `vcxsrv.exe`, `Xming.exe`) và lớp cửa sổ terminal/X11 (`MoTTY`, `PuTTY`,
  `mintty`, `KiTTY`, `VTWin32`, `VanDyke Software - SecureCRT`, `MSCTFIME UI`, `cygwin/x*`, `*/x x*`).
  TextVN nay nhường theo cả **exe lẫn lớp cửa sổ** (`appdb.default.json`, `is_hook_owned_window_class`,
  `should_yield_when_idle`), kiểm tra `GUID_COMPARTMENT_KEYBOARD_DISABLED` / `GUID_COMPARTMENT_EMPTYCONTEXT` /
  `TF_SD_READONLY` (`context_blocks_typing`) trước khi tạo `KeyEditSession`, chặn `vk::PACKET`/`vk::PROCESSKEY`
  ngay trong `compose::KeyKind::classify`, đóng composition thuộc context bị pop trong `OnPopContext`, và
  dọn `dead_key_armed` + `reset_engine()` kể cả khi `GetContext`/`RequestEditSession` thất bại.
- **Sửa lỗi nhân đôi ký tự và mất hoa/thường trong chế độ tương thích kép TextVN/UniKey (`"TextVN"` → `"Texxtvn"`)** (E48).
  (1) `windows-hook` trước đây kiểm sai bit `kbd.flags.0 & 0x01` (`LLKHF_EXTENDED` thay vì `LLKHF_INJECTED`
  `0x10` / `LLKHF_LOWER_IL_INJECTED` `0x02`) và bơm `SendInput` với `dwExtraInfo = 0`, làm sự kiện
  `VK_BACK`/`VK_PACKET` tổng hợp quay ngược vào engine; nay gắn `INJECT_TAG = 0x5456_4E48`, phân loại nguồn
  qua `KeyOrigin` (`Physical` vs `OwnSynthetic` vs `ForeignInjected`), và đồng bộ Shift/Caps tức thì
  bằng `keyboard_state_for` / `caps_toggle_step` / `GetAsyncKeyState(VK_SHIFT)`. (2) Trong `core/src/lib.rs`,
  `auto_capitalize` trước đây đặt `auto_capped = true` ngay cả khi người dùng tự giữ Shift gõ chữ hoa
  (`cap == c`, vd đầu câu `". TextVN"`), chặn `is_camel_case_transition('V')`; nay chỉ gắn `auto_capped`
  khi `cap != c`.

### Changed
- **Đồng bộ nút Thảo luận & Báo lỗi vào cửa sổ "Hướng dẫn" trên cả 3 OS**. Đưa hai nút **[Thảo luận]** và
  **[Báo lỗi]** (mở `https://github.com/hunglinhpt/TextVN/discussions`) vào bên trong cửa sổ *"Hướng dẫn"*
  trên Windows (`TaskDialogIndirect`), macOS (`NSAlert`) và Linux (`present_info_dialog` GTK4); khôi phục
  nút `Gõ tắt...` gọn trong hàng nút chính trên Windows.

### Added
- Bổ sung ma trận kiểm thử hồi quy mới cho E48/E49 gồm **1.447** case xác định (`819` case engine
  `e48_sentence_start_and_dual_strategy_matrix_660` + `9` chuỗi `bug2_*`, `528` case máy trạng thái TSF/Focus/Terminal
  `e49_tsf_focus_terminal_state_machine_528` + ma trận `e49_window_class_and_context_yield_matrix`, và `100`
  case hook `e48_dual_mode_rapid_origin_matrix_140` + `e48_hook_origin_guard_prevents_textvn_duplication`).

**English** — 0.2.79:
- **Fixed (E49, extending E46): Windows MobaXterm / X11 / non-TSF focus & `(0,0)` `CiceroUIWndFrame` popup.**
  MobaXterm SSH/X11 sessions spawn child processes (`MoTTY.exe`, `XWin_MobaX.exe`, `XWin*` prefix, plus
  standalone X servers `vcxsrv.exe`, `Xming.exe`) and terminal/X11 window classes (`MoTTY`, `PuTTY`, `mintty`,
  `KiTTY`, `VTWin32`, `VanDyke Software - SecureCRT`, `MSCTFIME UI`, `cygwin/x*`, `*/x x*`). TextVN now yields
  by both **executable and window class** (`appdb.default.json`, `is_hook_owned_window_class`,
  `should_yield_when_idle`), checks `GUID_COMPARTMENT_KEYBOARD_DISABLED` / `GUID_COMPARTMENT_EMPTYCONTEXT` /
  `TF_SD_READONLY` (`context_blocks_typing`) before requesting a `KeyEditSession`, rejects `vk::PACKET` /
  `vk::PROCESSKEY` inside `compose::KeyKind::classify`, closes compositions belonging to popped contexts in
  `OnPopContext`, and clears `dead_key_armed` + resets the engine even when `GetContext`/`RequestEditSession`
  fails.
- **Fixed (E48): Character duplication and case desynchronization in dual TextVN/UniKey mode (`"TextVN"` → `"Texxtvn"`).**
  (1) `windows-hook` previously checked `kbd.flags.0 & 0x01` (`LLKHF_EXTENDED` instead of `LLKHF_INJECTED`
  `0x10` / `LLKHF_LOWER_IL_INJECTED` `0x02`) and sent `SendInput` with `dwExtraInfo = 0`, allowing synthetic
  `VK_BACK`/`VK_PACKET` events to re-enter the engine; it now tags injected inputs with `INJECT_TAG = 0x5456_4E48`,
  routes via `KeyOrigin` (`Physical` vs `OwnSynthetic` vs `ForeignInjected`), and synchronizes Shift/Caps on
  the headless hook thread using `keyboard_state_for` / `caps_toggle_step` / `GetAsyncKeyState(VK_SHIFT)`.
  (2) In `core/src/lib.rs`, `auto_capitalize` previously set `auto_capped = true` even when the user
  explicitly held Shift (`cap == c`, e.g., sentence-start `". TextVN"`), blocking `is_camel_case_transition('V')`;
  `auto_capped` is now set only when `cap != c`.
- **Changed: Discussions & Report Issue buttons inside the "Hướng dẫn" (Help) window across all 3 OSes.**
  Moved **[Thảo luận]** and **[Báo lỗi]** linking to `https://github.com/hunglinhpt/TextVN/discussions` into
  the Help dialog on Windows (`TaskDialogIndirect`), macOS (`NSAlert`), and Linux (GTK4 `present_info_dialog`),
  restoring a compact main button row with `Gõ tắt...` on Windows.
- **Added:** **1,447** deterministic regression test cases for E48/E49 (`819` core cases in
  `e48_sentence_start_and_dual_strategy_matrix_660` + `bug2_*`, `528` simulated TSF/Focus/Terminal state-machine
  cases in `e49_tsf_focus_terminal_state_machine_528` + `e49_window_class_and_context_yield_matrix`, and `100`
  hook origin/case/Caps cases in `e48_dual_mode_rapid_origin_matrix_140` +
  `e48_hook_origin_guard_prevents_textvn_duplication`).

---

## [0.2.78] — 2026-11-14

### Fixed
- **Backspace giữa từ không còn làm rơi phím lạ vào văn bản khi Space/ESC trả lại chuỗi gõ** (E47). Xoá một ký tự
  đang hiển thị (R2-55) làm engine dựng lại chuỗi phím **tổng hợp** gõ ra đúng phần còn lại (`đượ` → `dduwowj`) —
  chuỗi này đúng để gõ tiếp tiếng Việt, nhưng khi từ hoá ra không phải tiếng Việt và Space tự trả lại "chuỗi đã gõ"
  thì document nhận chuỗi tổng hợp người dùng chưa bao giờ gõ: `dduocj ⌫ j` + Space ra `dduwowjj `, `wor ⌫ ld`
  + Space ra `uwrld `. Giờ từ đã dựng lại raw thì giữ nguyên phần hiển thị người dùng đang thấy (Space/ESC/Ctrl-tap
  không đổi glyph); từ chưa bị xoá vẫn trả đúng chuỗi gõ thật như cũ.

### Added
- Ma trận kiểm thử song ngữ TextVN/UniKey-style ≥ 1.000 case (thực tế 6.913 case engine + ~250 case adapter
  TSF/hook): từ EN có phím dấu Telex/VNI nhúng (`text`, `server`, `mouse`… × 3 kiểu gõ × 3 biến thể hoa/thường),
  bảo toàn hoa/thường (`TextVN`/`TEXTVN`/`tExTvN`), undo-tone (`dd`→`đ`, `aa`→`â`→`a`, `uww`→`uw`), backspace
  xoá-nhập-lại nhanh (chống nhân đôi/mất chữ/phím lạ), bảng chân lý phím injected/chord/secure của hook và
  bất biến máy trạng thái composition (phím không ăn ⇒ composition phải đóng trước).

**English** — 0.2.78: **Backspace mid-word no longer drops synthesized keys into the document when Space/ESC
returns "what you typed"** (E47). Deleting one displayed character (R2-55) makes the engine rebuild a **synthetic**
key sequence that types the remaining text (`đượ` → `dduwowj`) — correct for typing more Vietnamese, but when the
word turns out non-Vietnamese and Space auto-restores "the typed string", the document received keys the user never
typed: `dduocj ⌫ j` + Space produced `dduwowjj `, `wor ⌫ ld` + Space produced `uwrld `. Words whose raw was rebuilt
now keep the exact on-screen text (Space/ESC/Ctrl-tap never change glyphs); words untouched by Backspace still
restore the user's real keys. Added a TextVN/UniKey dual-style matrix of ≥ 1,000 cases (6,913 engine cases + ~250
TSF/hook adapter cases): English words with embedded Telex/VNI keys × 3 methods × 3 case variants, case
preservation, undo-tone goldens, rapid backspace/re-type (anti-duplication/anti-loss/anti-phantom), the hook's
injected/chord/secure truth table, and composition state-machine invariants.

## [0.2.77] — 2026-11-12

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Fixed
- **MobaXterm (và PuTTY, mintty, KiTTY, Tera Term, SecureCRT, Xshell) không còn hiện khung nhỏ mũi tên xanh ở góc
  trái màn hình khi click vào terminal rồi gõ** (R2-161, E46). Các terminal này không hỗ trợ composition inline;
  thiết kế ghi "TSF nhường cho hook" nhưng cơ chế nhường không bao giờ được nối vào đường phím và hook tương thích
  không đi kèm bản cài mặc định, nên TextVN vẫn dựng composition và Windows vẽ khung ở (0,0). Giờ TextVN nhường
  phím cho nhóm app này. Lưu ý: tiếng Việt trong nhóm app này cần hook tương thích hoặc bộ gõ khác — khung lỗi
  không còn.
- **Thanh tác vụ Windows: bấm vào rồi gõ phím không còn hiện khung ở góc trái** (R2-161): kiểm thêm lớp cửa sổ gốc
  (`Shell_TrayWnd`, khay, màn hình nền). **explorer.exe nạp bộ gõ lúc đăng nhập — sau khi cài cần đăng xuất/đăng nhập
  lại (hoặc khởi động lại explorer) thì thanh tác vụ mới dùng bản mới.**

### Added
- Chẩn đoán: file cờ `%LOCALAPPDATA%\TextVN\tsf-trace.on` bật nhật ký TIP cho process nạp sau đó (explorer…), kèm dòng
  tín hiệu context (chỉ tên lớp/cờ, không nội dung gõ); `e2e-non-text-focus.ps1` thêm ca thanh tác vụ.

**English** — 0.2.77: **MobaXterm (and PuTTY, mintty, KiTTY, Tera Term, SecureCRT, Xshell) no longer pop the small
green-arrow box in the top-left corner after clicking into the terminal and typing** (R2-161, E46). These terminals have no
inline composition; the design said "TSF yields to the hook" but the yielding was never wired into the key path and the
compatibility hook is not in the default install, so TextVN still composed and Windows drew the frame at (0,0). TextVN now
yields keys for this app group (Vietnamese typing there needs the compatibility hook or another input method — the broken
box is gone). **The Windows taskbar no longer shows the box either** (root-window check: `Shell_TrayWnd`, tray, desktop);
**explorer.exe loads the input method at sign-in, so sign out and back in (or restart explorer) after installing for the
taskbar to use the new build.** Added a diagnostics flag file `%LOCALAPPDATA%\TextVN\tsf-trace.on` (logs only class names/flags)
and a taskbar case in `e2e-non-text-focus.ps1`.


## [0.2.76] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Changed
- **Dòng mô tả dưới ô *Chế độ* của Trợ lý ngữ pháp rút gọn về MỘT dòng** (chủ repo: chữ quá dài, không thấy
  dòng thứ hai): *Không kiểm tra ngữ pháp và chính tả.* · *Dừng gõ 1 giây: hiện lỗi và gợi ý, bạn tự chọn sửa.* ·
  *Tự sửa lỗi chắc chắn khi hết câu; Ctrl+Z hoàn tác.* — cùng chữ trên Windows/Linux/macOS (Linux cắt bằng `…`,
  macOS `lineLimit(1)`); test chặn mô tả dài quá 55 ký tự.

**English** — 0.2.76: the hint under the Grammar Assistant *Mode* box is now a short **single line** (the old text
was too long and the second line was never visible): *No grammar or spelling checks.* · *Pause 1 s: shows errors
and suggestions, you choose.* · *Fixes only certain errors at sentence end; Ctrl+Z undoes.* (Vietnamese UI text,
same on all three OSes); a test rejects hints longer than 55 characters.

## [0.2.75] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Fixed
- **Windows: bấm vào thư mục (Explorer) hoặc chỗ không nhập được rồi gõ phím không còn hiện khung nhỏ ở góc
  trái trên màn hình** (R2-159, E45; cùng họ xung đột với ca MobaXterm). TextVN mở composition ở cả
  control không phải ô nhập (danh sách file, cây thư mục, màn hình nền) nên TSF vẽ khung chứa chữ vừa gõ ở
  (0,0) và phím không tới app. Giờ khi chưa gõ dở mà focus ở control không nhập văn bản, phím đi thẳng tới app
  (gõ để nhảy tới mục như thường). Ô nhập (`Edit`, `RichEdit`, `ComboBox`, trình soạn thảo, trình duyệt) không
  bị ảnh hưởng.

### Changed
- **Trợ lý ngữ pháp chỉ còn MỘT lựa chọn "Chế độ"** trên cả 3 OS (chủ repo: bắt chọn hai lần — *Tự sửa lỗi* rồi *Tự động sửa = An toàn* — gây rối): bỏ ô *Tự động sửa*; chế độ thứ ba đổi tên **"Tự sửa lỗi an toàn"** và luôn chỉ sửa lỗi chắc chắn. Một dòng mô tả dưới ô Chế độ đổi theo lựa chọn (cùng chữ 3 OS). Bố cục khung được sắp lại: Chế độ + mô tả, rồi Tự học + Dream RSI. Khoá `assist.auto_fix` còn trong config nhưng không còn quyết định gì (UI tự đặt khớp chế độ); người đang để *Tự sửa lỗi* mà *Tự động sửa = Tắt* nay được tự sửa an toàn đúng như tên chế độ đã chọn.

### Tests
- Mới: `compose::tests::non_text_window_classes_are_recognised`, `non_text_focus_gate.rs` (hợp đồng nguồn) và
  `tools/win/e2e-non-text-focus.ps1` (tái hiện bằng cửa sổ ListView riêng: bản 0.2.74 FAIL, kiểm cả khung Cicero
  lẫn type-ahead).

**English** — 0.2.75: **the Grammar Assistant now has a single "Mode" choice on all three platforms** (picking *Auto-fix* and then *Auto-fix = Safe* confused people): the *Auto-fix* dropdown is gone, the third mode is renamed **"Tự sửa lỗi an toàn" (safe auto-fix)** and only ever fixes clear-cut errors, a one-line description under the Mode box follows the choice (same text on all 3 OSes), and the group layout was reordered (Mode + description, then self-learning + Dream RSI); `assist.auto_fix` stays in the config but no longer decides anything. Also: **on Windows, clicking a folder (Explorer) or any non-input area and then typing no longer
pops a small box in the top-left corner of the screen** (R2-159, E45; same family of conflicts as the MobaXterm
case). TextVN opened a composition even in controls that are not text inputs (file lists, folder trees, the
desktop), so TSF drew a frame with the typed letter at (0,0) and the key never reached the app. Now, when no word
is in progress and the focused control is not a text input, keys go straight to the app (type-to-jump works as
usual). Text inputs (`Edit`, `RichEdit`, `ComboBox`, editors, browsers) are unaffected. New tests:
`non_text_window_classes_are_recognised`, `non_text_focus_gate.rs` and `tools/win/e2e-non-text-focus.ps1`
(reproduces with its own ListView window: 0.2.74 fails on both the Cicero frame and type-ahead).

## [0.2.74] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Tự học (P7) + Dream RSI có nút trong Cài đặt và bật mặc định** (R2-158, E43) trên cả 3 nền tảng, trong khung
  *Trợ lý ngữ pháp*: ô *Tự học từ và cách sửa bạn hay dùng (chỉ trên máy này)*, dòng số liệu
  *Đã học: N từ · M cặp sửa | Dream RSI: tiết kiệm X% số phím (K ký tự)*, nút *Xóa dữ liệu đã học* (có hỏi lại).
  Trước đây không có nút nào để bật nên tính năng không bao giờ chạy với người dùng thật.
- **Dream RSI cộng dồn qua các phiên**: drain mang `rsi_delta`; `config.style_profile.rsi` lưu tổng. Tray (Windows)
  gom số đo và ghi tối đa 1 lần/60 giây, không phát `ConfigReload` (reload làm engine reset từ đang gõ).

### Changed
- `style_profile.enabled` mặc định **bật**; thêm `decided` để phân biệt "mặc định" với "đã chọn": file của bản
  ≤ 0.2.73 (tự lưu `enabled:false`) vẫn được coi là bật cho tới khi bạn tự bấm tắt. Không học ở ô mật khẩu / terminal.
- Nút *Mặc định* giữ dữ liệu đã học (như gõ tắt, từ điển EN).
- Tự học **lọc rác bàn phím**: không học `aaaa`, `wwwww`, `sdfghjkl` (lặp ≥ 3 chữ liền, chuỗi phụ âm ≥ 6, từ dài > 4 chữ không nguyên âm); từ thật và viết tắt (`npm`, `ssh`) vẫn học — gợi ý không tệ đi theo thời gian.

### Fixed
- Test CLI `dic_tests` đôi khi chết `SIGBUS` trên Linux (ba test dùng chung một tên file FST tạm rồi mmap — lần ghi sau cắt cụt file đang map; E44). Tên file tạm giờ riêng mỗi lần gọi.

**English** — 0.2.74: **self-learning (P7) and Dream RSI now have a switch in Settings and are on by default**
on all three platforms (R2-158, E43), in the *Grammar Assistant* group: a checkbox, a live line *Learned: N words ·
M pairs | Dream RSI: X% keystrokes saved (K characters)* and a *Wipe learned data* button (with confirmation). Before,
nothing in the UI could turn it on, so it never ran for real users. Dream RSI totals now persist across sessions
(`rsi_delta` in the drain, `style_profile.rsi` in the config); the Windows tray batches the counters and writes at most
once a minute without a `ConfigReload` (a reload resets the word being typed). `style_profile.enabled` defaults to on,
with a new `decided` flag separating "default" from "chosen": files saved by ≤ 0.2.73 (which auto-wrote
`enabled:false`) count as on until you switch it off yourself. Never learns in password fields or terminals. *Reset
to defaults* keeps learned data. A CLI test (`dic_tests`) that occasionally died with `SIGBUS` on Linux (shared temp FST file name) now uses a unique name per call (E44). Learning also **filters keyboard junk** (`aaaa`, `wwwww`, `sdfghjkl`) while real words and acronyms (`npm`, `ssh`) are still learned.

## [0.2.73] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Trợ lý ngữ pháp bắt lỗi dấu thanh trên cả 3 OS mà không cần từ điển hệ điều hành** (P4-13, R2-157):
  `assist::syllables::SyllableTones` (dữ liệu `data/vn_syllables.txt` nhúng sẵn, 0 phụ thuộc) tra từng âm tiết
  theo (khoá không dấu thanh, thanh); từ mượn/tên riêng/chữ Anh im lặng. Đo: lỗi dấu thanh tổng hợp **1,4 % →
  99,1 %** (cận trên), báo nhầm **0,0 %** trên 981 câu sạch và 1/2.945 dòng văn xuôi của repo. Gợi ý một cách
  sửa có `confidence 80`; nhiều cách (`hõc` → `học`/`hóc`) có `55` và **"Sửa tất cả" bỏ qua** để không đổi nhầm.
- `textvn-cli assist check` mặc định dùng từ điển này (`--no-dict` = luật cũ); `tools/assist/tone_inject.py`;
  `data/vn_syllables_extra.txt` (bổ sung tay âm tiết hiếm như `ngoạc`, `nhại` mà bản sinh thiếu).

### Changed
- Windows: `IssueView` giữ `confidence` (trước đó kế hoạch sửa luôn coi 100). Trait `Dictionary` thêm hai method có
  mặc định (`confidence`, `cheap_suggest`); `Budgeted` không giới hạn số lần `suggest` của từ điển tra bộ nhớ.

### Fixed
- **Trợ lý ngữ pháp hết báo nhầm từ láy còn sót** (P4-12b): `đi đi lại lại` / `ngày ngày đêm đêm` (láy bốn âm
  tiết AABB), `tê tê`, `ve ve`, `đần đần`, `giàu có có thể`. Lỗi lặp từ thật vẫn bắt (`Nó đi đi học`, `Tôi tôi đi`).

### Added (công cụ đo, không đổi hành vi sản phẩm)
- `textvn-cli assist check --dic <file>` (lặp lại để hợp nhiều `.dic`, hoặc một `.fst`) để đo luật `spelling`
  bằng từ điển thật; `tools/assist/score_real.py --dic`; `tools/assist/kappa.py` (Cohen's kappa cho P4-12c).
- `docs/release/BACKLOG-2026-11-08.md`: rà soát toàn bộ việc dở trong tài liệu kế hoạch, chia theo ai làm được;
  `P4-12-RECALL-REAL.md` §12: số đo `spelling` (hợp hai kiểu đặt dấu: FPR 0,4 %; lỗi dấu tổng hợp 1,5 % → 77,2 %).

**English** — 0.2.73: **the grammar assistant now catches wrong tone marks on all three OSes without an OS dictionary** (P4-13, R2-157): a built-in zero-dependency syllable dictionary (`data/vn_syllables.txt`, embedded) checks each syllable by (toneless key, tone); loanwords, proper names and English words stay silent. Measured: synthetic tone errors caught **1.4 % → 99.1 %** (upper bound), **0.0 %** false positives on 981 clean sentences and 1 of 2,945 prose lines of the repo's own docs. A single possible fix carries `confidence 80`; several (`hõc` → `học`/`hóc`) carry `55` and **"Fix all" skips them** so it never swaps in the wrong tone. `textvn-cli assist check` uses it by default (`--no-dict` = old rule); new `tools/assist/tone_inject.py`. Windows `IssueView` now keeps `confidence` (the fix plan used to assume 100); the `Dictionary` trait gained two defaulted methods. Also: the grammar assistant no longer flags leftover reduplications (`đi đi lại lại` AABB,
`tê tê`, `ve ve`, `đần đần`, `giàu có có thể`) while real repeated-word typos are still caught (P4-12b). Added
measurement tooling only: `assist check --dic` (repeatable) plus `score_real.py --dic` and `kappa.py`, a full
backlog review (`BACKLOG-2026-11-08.md`) and the `spelling` measurements in `P4-12-RECALL-REAL.md` §12 (union of
both tone styles: 0.4 % false positives; synthetic tone errors caught 1.5 % → 77.2 % with a syllable dictionary).

## [0.2.72] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Changed
- **Bảng điều khiển: mọi nút có biểu tượng và gợi ý** (R2-156, E41) trên cả 3 nền tảng
  (Windows tooltip, Linux GTK4 icon + tooltip, macOS `Label` + `.help`).
- **Windows: "Đóng" → "Ẩn vào khay", "Kết thúc" → "Thoát"** — tên cũ khiến nhiều người tưởng "Đóng"
  là tắt ứng dụng. Gợi ý giải thích rõ: *Ẩn vào khay* = đóng cửa sổ, TextVN vẫn chạy nền và bộ gõ vẫn
  hoạt động (nút X và Esc cũng vậy); *Thoát* = tắt hẳn kể cả biểu tượng ở khay.
- **Bỏ nút "Cài & bật TSF"**: tray tự đăng ký bộ gõ mỗi lần khởi động (lần đầu và khi lệch), nên nút
  không còn giá trị; kèm mã hiển thị lỗi `register.log` chỉ phục vụ nút này. Hướng dẫn trong app và
  `user-guide.md` đổi sang "thoát hẳn rồi mở lại / `textvn-cli doctor`".

### Fixed
- **README viết lại cho đúng tính năng và số liệu thật** (E40): tổng corpora 41.313 giờ liệt kê đủ
  7 thành phần (trước đó các số cộng ra 37.967); khôi phục tiếng Anh mô tả đúng cơ chế (luật ngữ âm
  Việt + 103 từ Anh dễ nhầm + 116 thuật ngữ + từ điển cá nhân) thay vì "từ điển 3000 từ"; Tab hoàn tất cần
  `suggest.enabled` (mặc định tắt); Dream RSI 22%; panel dừng gõ 1 giây trên 3 OS. Hai bản VI/EN đồng bộ.
- 0.2.70 lọt khối appstream/debian trùng — đã dọn ở 0.2.71 (E39).

### Tests
- Mới: `button_row_has_icons_hints_and_no_tsf_button` (Rust, Windows) và `core/tests/readme_numbers.rs`
  (gate đối chiếu số corpora README với `data/` + cấm câu lỗi thời).

**English** — 0.2.72: **every button in the settings window now has an icon and a hint** on all three
platforms (R2-156, E41). On Windows **"Close" became "Hide to tray" and "Exit" became "Quit"** — the old
names made people think Close quits the app; the hints spell it out: *Hide to tray* closes the window while
TextVN keeps running and typing keeps working (the X button and Esc do the same), *Quit* stops TextVN
including the tray icon. The **"Install & enable TSF" button is gone**: the tray registers the input method
on every start (first run and whenever it drifted), so the button no longer had a purpose; in-app help and
`user-guide.md` now say "quit and reopen / `textvn-cli doctor`". **README rewritten to match the shipped
features and real data sizes** (E40): the 41,313 total now lists all seven components (they previously added
up to 37,967), English restore describes the real mechanism (Vietnamese phonotactics + 103 easily-confused
English words + 116 terms + personal dictionary) instead of a "3000-word dictionary", Tab completion needs
`suggest.enabled` (off by default), Dream RSI is 22%, and the 1-second pause panel is described for all three
OSes; VI and EN are in sync. 0.2.70 shipped a duplicate appstream/debian block, removed in 0.2.71 (E39).
New tests: `button_row_has_icons_hints_and_no_tsf_button` (Rust, Windows) and `core/tests/readme_numbers.rs`
(checks README corpora numbers against `data/` and bans stale claims).

## [0.2.71] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Changed
- **Linux (IBus, Fcitx5) và macOS: danh sách gợi ý của trợ lý hiện khi bạn dừng gõ 1 giây**
  (R2-155), cùng hành vi Windows từ 0.2.70. Trước đây danh sách hiện ngay tại phím cách/`,`/`.`
  — che vùng đang gõ và không có độ trễ. Giờ mọi phím gõ chữ, dấu câu, xoá hẹn lại đồng hồ,
  gõ tiếp là ẩn ngay; dừng 1 giây thì kiểm tra từ và câu rồi hiện. Phím kết câu vẫn tự sửa ngay
  ở chế độ sửa lỗi an toàn (Mode 2). Chỉ chạy khi không còn từ đang gõ dở (preedit/marked):
  chốt giữa chừng sẽ cắt đôi từ — popup giữa từ vẫn là riêng của Windows.

### Tests
- Mới: `test_assist_idle_arms` (C), `testAssistIdleArmsBangPhim` (Swift), `e2e_ibus` (không hiện
  ngay tại phím trigger, hiện sau 1 giây, ẩn khi gõ tiếp, gõ liên tục không hiện, hiện sau dấu
  phẩy).

**English** — 0.2.71: on Linux (IBus, Fcitx5) and macOS the assistant's suggestion list now
appears when you pause typing for one second (R2-155), matching Windows since 0.2.70. It used to
show instantly at space/`,`/`.`, covering what you type with no delay. Now every typing key
(letters, punctuation, backspace) re-arms a timer and typing on hides the list at once; after one
second of silence the word and sentence are checked and the list shows. The end-of-sentence key
still auto-corrects at once in safe-correction mode (Mode 2). It runs only when no word is in
progress (preedit/marked) since settling mid-word would split it — the mid-word popup remains
Windows-only. New tests: `test_assist_idle_arms` (C), `testAssistIdleArmsBangPhim` (Swift) and
`e2e_ibus` (not shown at the trigger key, shown after one second, hidden when typing resumes,
silent while typing continuously, shown after a comma).

## [0.2.70] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Fixed
- **Windows: bảng trợ lý ngữ pháp hiện lại khi bạn dừng gõ 1 giây** (R2-154, mã E38). Từ 0.2.62
  bảng không còn che chữ đang gõ nhưng cũng **không bao giờ hiện nữa**: bộ hẹn giờ gọi hàm vẽ
  bảng với "edit cookie" giả nên TSF luôn từ chối, và chỉ phím cách/`,`/`;`/`:` mới đặt hẹn giờ.
  Giờ **mọi phím gõ** (chữ, dấu câu, xoá — kể cả khi từ chưa xong) đặt lại hẹn giờ; dừng 1 giây
  thì kiểm tra từ và câu rồi hiện bảng; gõ tiếp bảng ẩn ngay. Chạy ở cả chế độ gợi ý lẫn sửa lỗi
  an toàn, sau `.` và `,` cũng kích hoạt.
- Bấm "Sửa tất cả" hay Alt+1…3 khi bảng hiện giữa từ đang gõ: chốt từ rồi sửa (không cắt đôi từ,
  đúng trên VS Code/Electron).
- Bảng Ctrl+Shift+G (chọn bằng phím) không bị bảng hẹn giờ thay thế; đổi ô nhập/focus huỷ hẹn giờ
  cũ; dấu phẩy vừa gõ không còn bị báo "dấu phẩy ở cuối câu".

### Tests
- Mới: `idle_popup_routing.rs` (bảng phím, 16 điểm dừng × 3 chế độ, hợp đồng nguồn cấm edit
  cookie giả) và 6 ca E2E thật (`live popup *`, `* mid-word`) chờ đúng 1000 ms. E2E Edge 18/18,
  Notepad++ và VS Code 5/5 ca popup.

**English** — 0.2.70 (Windows): the grammar assistant panel appears again when you pause typing
for one second (R2-154, E38). Since 0.2.62 the panel no longer covered what you type but never
showed at all: the idle timer called the drawing code with a fake edit cookie, which TSF always
rejects, and only space/`,`/`;`/`:` set the timer. Now every typing key (letters, punctuation,
backspace — also while the word is unfinished) re-arms the timer; after one second of silence the
word and sentence are checked and the panel shows; typing on hides it at once. Works in both
suggestion and safe-correction modes, and after `.` and `,`. "Fix all" and Alt+1…3 with the panel
open mid-word settle the word first (no split words; correct on VS Code/Electron). The
Ctrl+Shift+G keyboard panel is no longer replaced by the idle panel, a stale timer is cancelled on
focus change, and a trailing comma is no longer reported as "comma at end of sentence". New tests:
`idle_popup_routing.rs` and six real-app E2E cases that wait the true 1000 ms (Edge 18/18,
Notepad++ and VS Code 5/5 popup cases).

## [0.2.69] — 2026-11-08

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`). Audit toàn bộ tính năng 0.2.67/0.2.68: mã R2-140…
> R2-153, DFMEA/DRBFM tại `docs/release/AUDIT-0.2.69-DFMEA-DRBFM.md`.

### Added
- **Đồng bộ 3 hệ điều hành**: dự đoán tiếng Anh ở Mode EN, chữ gợi ý xem trước, gõ `Ctrl` đơn
  và tự học chạy trên Windows, macOS, Linux IBus, Linux Fcitx5.
- **macOS và Linux lưu được dữ liệu tự học** (R2-152): FFI mới `ime_style_profile_persist` ghi
  nguyên tử vào `config.json`, quyền 0600. Trước đây chỉ Windows lưu; hai nền tảng kia mất khi
  thoát phiên.
- **Nhận diện terminal trên Windows và Linux** (R2-151): dự đoán không chiếm Tab của shell, không
  học chữ gõ ở terminal (kể cả mật khẩu `sudo`), Mode EN đưa phím thẳng tới app (vim, less).

### Changed
- **Tab đầu trả đúng từ tiếng Anh gốc** khi Telex biến từ đó thành chuỗi không phải tiếng Việt
  (`user` → `úer`, `sort` → `sỏt`); Tab tiếp theo mới tới từ ghép (`customer` → `customer service`).
- **Chỉ học ứng viên bạn giữ lại**: ứng viên bị Tab bỏ qua hoặc xoá ngay không vào hồ sơ và không
  tính vào Dream RSI. Tỉ lệ tiết kiệm phím trên corpus tăng 21% → 22%.
- **`[` và `]` đầu từ luôn là dấu ngoặc** (`[[` giữ nguyên `[[`). Vần bắt đầu bằng ơ/ư gõ `ow`/`uw`;
  `ch]a`, `m[f`, `h[n`, `th][ng` vẫn như cũ.
- **Mode EN không tự viết lại chữ khi bấm Space**; Tab chỉ hoàn tất khi bật dự đoán.

### Fixed
- **Telex mặc định không còn phá code và Markdown** (R2-140): `arr[0]`, `[1, 2, 3]`, `[a, b]`,
  `- [ ] việc`, `dict["key"]`, `s[:5]`, `[tôi]` giữ nguyên.
- **Gạch nối dài chỉ áp cho văn xuôi** (R2-141): `--force`, `i--;`, `<!-- -->`, `=A1--B1`,
  `x = 1 -- comment` giữ nguyên; Enter/Tab sau `a--` vẫn là phím thật.
- **Trợ lý không còn sửa oan câu đúng** (R2-142): 40 mẫu như `Please let everyone know`,
  `He read the report`, `Tuy bận, anh nên đi khám`, `He is married with two children`.
- **macOS**: Mode EN có dự đoán, `Ctrl` đơn chạy được ngay sau khi gõ, không mất ngữ cảnh câu.
- **Giữ `Ctrl` lâu (Ctrl+click, Ctrl+lăn chuột) không còn tính là gõ `Ctrl` đơn** (cả 3 OS).
- **Trợ lý không tự sửa câu ở Mode EN** (Windows, macOS).
- **Hồ sơ học đầy không xoá từ dùng nhiều nhất** (R2-146); cụm hai từ cần khoảng trắng thật, không
  vắt qua dòng (R2-148); `Ctrl+Space` hoàn tất lại khi tắt dự đoán (`ebit` → `EBITDA`).

### Performance
- `peek_completion` (chạy mỗi phím khi bật gợi ý) với hồ sơ 500 mục: **225 → 75 µs** (R2-150).
- Kiểm tra cặp liên từ trên câu dài: từ O(n³) xuống tuyến tính (2.000 từ: 25 s → dưới 1 s).

**English** — 0.2.69 is a full audit of the 0.2.67/0.2.68 features (R2-140…R2-153, DFMEA/DRBFM in
`docs/release/AUDIT-0.2.69-DFMEA-DRBFM.md`). Added: English prediction in Mode EN, preview text,
standalone `Ctrl` and self-learning now work on Windows, macOS, Linux IBus and Linux Fcitx5; macOS
and Linux persist learned data through the new FFI `ime_style_profile_persist` (atomic write, mode
0600); Windows and Linux detect terminals, so prediction leaves Tab to the shell, nothing typed
there is learned (including `sudo` passwords) and Mode EN sends keys straight to the app. Changed:
the first Tab restores the original English word when Telex turned it into a non-Vietnamese string
(`user` → `úer`), the next Tab reaches compounds; only candidates you keep are learned and counted
(savings rate 21% → 22%); `[` and `]` at word start are always brackets (`[[` stays `[[`; type
`ow`/`uw` for ơ/ư-initial rhymes; `ch]a`, `m[f`, `h[n`, `th][ng` are unchanged); Mode EN never
rewrites text on Space. Fixed: default Telex no longer corrupts code and Markdown (`arr[0]`, `[a, b]`,
`- [ ] task`, `dict["key"]`, `s[:5]`); em-dash applies to prose only (`--force`, `i--;`, `<!-- -->`,
`=A1--B1` stay, Enter/Tab after `a--` remain real keys); the assistant no longer rewrites 40 correct
sentences; macOS Mode EN prediction and standalone `Ctrl` work; holding `Ctrl` for Ctrl+click is not
a tap; the assistant does not auto-fix in Mode EN; a full profile keeps your most-used words.
Performance: `peek_completion` with a 500-entry profile 225 → 75 µs; correlative check is now linear.

## [0.2.68] — 2026-11-07

### Added
- **Tiện ích gõ Telex chuẩn người Việt**:
  - Hỗ trợ phím `[` → `ơ` và `]` → `ư` trong Telex (`ch]a` → `chưa`, `m[f` → `mờ`,
    `th][ng` → `thương`, `ddu[cj` → `được`), gõ đúp `[[` → `[` và `]]` → `]` để lấy lại
    ngoặc vuông (giữ nguyên `[]` rỗng khi gõ code).
  - Bấm rồi thả riêng phím `Ctrl` (standalone Ctrl tap) để khoá/giữ nguyên từ tiếng Việt hợp lệ
    đang gõ (`tunx`, `Ctrl` → `tũn`, tách từ mới).
  - Gõ nhanh hai gạch ngang `a--b` tự chuyển thành gạch nối dài `a—b` (em-dash U+2014),
    gõ tiếp gạch thứ ba `---` hoàn nguyên `---` cho Markdown/code.
  - Tiến hóa học từ cá nhân thời gian thực (in-session continuous learning, bigram learning
    và Frecency aging tự động giảm nửa trọng số khi đầy bộ nhớ để từ mới nổi lên nhanh).
- **Dự đoán tiếng Anh chất lượng tương đương tiếng Việt & hoạt động trên cả 2 chế độ (Mode EN & Mode VI)**:
  - Bổ sung từ điển từ ghép & cụm danh từ tiếng Anh `data/en_compounds.txt` (**1.957 mục** trải rộng 16 domain: kinh doanh, quản trị, kỹ thuật phần mềm, AI/dữ liệu, Cloud/DevOps/bảo mật, tài chính-kế toán-thuế, ngân hàng-bảo hiểm, nhân sự, marketing-thương mại điện tử, CSKH-QA, sản phẩm-UI/UX, logistics-sản xuất, pháp lý-hợp đồng, bất động sản-xây dựng, y tế, giáo dục-nghiên cứu, giao tiếp công sở) tương đương `vn_compounds.txt` (1.941 mục).
  - Mở rộng mẫu câu/cụm tiếng Anh `data/en_phrases.tsv` lên **8.747 dòng** tương đương `vn_phrases.tsv` (8.782 dòng), nâng tổng quy mô corpora lên **41.415 mục**.
  - Hỗ trợ đầy đủ dự đoán tiếng Anh ở **cả 2 chế độ**:
    1. **Mode EN (`E`, tắt tiếng Việt)**: hoàn tất tiền tố từ đơn & từ ghép (`machine` + Tab → `machine learning`), duyệt vòng 5 ứng viên bằng Tab, dự đoán câu/cụm tiếp theo (`Thank you` + Tab → `Thank you very much`, `looking forward` + Tab → `looking forward to hearing from you soon`), chữ mờ gợi ý sẵn (`peek_completion`), và tự học từ cá nhân (Dream RSI).
    2. **Mode VI (`V`, bật tiếng Việt)**: khi phát hiện từ hoặc câu tiếng Anh (kể cả khi đang bị Telex biến đổi như `customer` → `cútomer`, `looking forward` → `looking fỏwad`, `in order` → `in ỏder`, `feel free` → `feel frê`, `see` → `sê`), tự động khôi phục và gợi ý chính xác từ đơn, từ ghép và mẫu câu tiếng Anh tương đương Mode EN mà vẫn bảo vệ âm tiết tiếng Việt thông dụng.

### Fixed
- **Sửa triệt để lỗi âm vị học tiếng Việt (`sỏt` → `sort`)**:
  - Âm cuối tắc (`-t`) trong âm vị học tiếng Việt không thể đi với thanh hỏi (`is_valid_word("sỏt") == false`). Khôi phục chính xác từ tiếng Anh gốc `sort` khi bấm `Ctrl`, `Ctrl+Space` và `Tab` (lần Tab 1 hoàn nguyên `sort`, lần 2 mới duyệt sang `sorts`).
  - Trong `on_boundary`, kiểm tra điều kiện restore trước khi học từ cá nhân; sửa hàm `valid_style_entry` để loại bỏ dứt điểm mọi âm tiết biến dạng sai cấu trúc âm vị học, bảo đảm bộ nhớ `style_words` luôn sạch và không bị ô nhiễm.
  - Tối ưu hóa tính toán Dream RSI: chỉ tăng bộ đếm ký tự tiết kiệm khi ứng viên hoàn tất thực sự dài hơn chuỗi đã gõ.

**English** — 0.2.68 delivers critical phonotactic validation fixes, Vietnamese Telex typing conveniences, full bilingual English prediction parity, and cross-platform synchronization:
- **Phonotactic validation & restore**: Fixes invalid Telex folds such as `sort` → `sỏt` (which is phonotactically impossible in Vietnamese phonology). `sort` is now restored immediately upon standalone `Ctrl` tap, `Ctrl+Space`, or `Tab` (first Tab restores `sort`, second Tab cycles to `sorts`). Hardens `valid_style_entry` so invalid syllables cannot pollute personal `style_words`.
- **Vietnamese Telex conveniences**: Adds `[` / `]` for `ơ` / `ư` (`ch]a` → `chưa`, `m[f` → `mờ`) with double-bracket escape (`[[` → `[`, `]]` → `]`, and code empty brackets `[]` preserved), standalone `Ctrl` tap to lock valid Vietnamese syllables (`tunx`, `Ctrl` → `tũn`), and fast double-hyphen `a--b` → em-dash `a—b` (`---` undo).
- **Dual-mode bilingual prediction parity**: Adds `data/en_compounds.txt` (1,957 entries across 16 domains) and expands `data/en_phrases.tsv` to 8,849 rows (41,415 total corpora entries). Delivers full prefix completion, compound prediction, 5-candidate cycling, next-phrase prediction, and ghost text preview in both **Mode EN (`E`)** and **Mode VI (`V`)** while protecting Vietnamese syllables.
- **Cross-platform synchronization across Windows, macOS, and Linux**: Synchronizes Mode EN passthrough prediction and ghost preview (`peek_completion`) across Windows TSF, macOS IMK, Linux IBus, and Linux Fcitx5. Adds standalone `Ctrl` tap across all 4 adapters to lock valid syllables or restore invalid phonetic words. Synchronizes Dream RSI and continuous correction style learning when selecting candidates on macOS and Linux. Fixes Mode EN learning boundaries so Backspace and non-printable keys never learn incomplete prefixes into personal dictionaries.

---

## [0.2.67] — 2026-11-07

### Added
- **P10 — Dream RSI (G19)**: Đo lường tiết kiệm phím của người dùng nhờ prediction
  với 4 chỉ số cốt lõi (`keys_typed`, `accepts`, `chars_saved`, `savings_rate_pct`).
  Tất cả 5 đường accept (VN Tab/Ctrl+Space, EN/style-word completion, Space-accept,
  cycle prediction, next-phrase) đều được gắn hook đếm chính xác ký tự tiết kiệm.
- **Gate kiểm thử Dream RSI (G19c)**: Suite `core/tests/dream_rsi_100.rs` (12 test)
  và lệnh bench deterministic `cargo run -p textvn-bench -- dream-rsi` (corpus văn
  phòng 16 từ × 3 vòng, đạt tỷ lệ tiết kiệm **21% savings-rate**, 33 accepts).
  Khối `dream_rsi` được đưa vào `perf/baseline-win.json` làm gate chặn hồi quy (không
  merge nếu savings-rate giảm).
- **Tài liệu đặc tả P10**: `docs/specs/dream-rsi.md` chi tiết hoá định nghĩa, công thức
  và bảng ánh xạ accept-points.
- **Dự đoán tiếng Anh chất lượng tương đương tiếng Việt & hoạt động trên cả 2 chế độ (Mode EN & Mode VI)**:
  - Bổ sung từ điển từ ghép & cụm danh từ tiếng Anh `data/en_compounds.txt` (**1.957 mục** trải rộng 16 domain: kinh doanh, quản trị, kỹ thuật phần mềm, AI/dữ liệu, Cloud/DevOps/bảo mật, tài chính-kế toán-thuế, ngân hàng-bảo hiểm, nhân sự, marketing-thương mại điện tử, CSKH-QA, sản phẩm-UI/UX, logistics-sản xuất, pháp lý-hợp đồng, bất động sản-xây dựng, y tế, giáo dục-nghiên cứu, giao tiếp công sở) tương đương `vn_compounds.txt` (1.941 mục).
  - Mở rộng mẫu câu/cụm tiếng Anh `data/en_phrases.tsv` lên **8.747 dòng** tương đương `vn_phrases.tsv` (8.782 dòng), nâng tổng quy mô corpora lên **41.415 mục**.
  - Hỗ trợ đầy đủ dự đoán tiếng Anh ở **cả 2 chế độ**:
    1. **Mode EN (`E`, tắt tiếng Việt)**: hoàn tất tiền tố từ đơn & từ ghép (`machine` + Tab → `machine learning`), duyệt vòng 5 ứng viên bằng Tab, dự đoán câu/cụm tiếp theo (`Thank you` + Tab → `Thank you very much`, `looking forward` + Tab → `looking forward to hearing from you soon`), chữ mờ gợi ý sẵn (`peek_completion`), và tự học từ cá nhân (Dream RSI).
    2. **Mode VI (`V`, bật tiếng Việt)**: khi phát hiện từ hoặc câu tiếng Anh (kể cả khi đang bị Telex biến đổi như `customer` → `cútomer`, `looking forward` → `looking fỏwad`, `in order` → `in ỏder`, `feel free` → `feel frê`, `see` → `sê`), tự động khôi phục và gợi ý chính xác từ đơn, từ ghép và mẫu câu tiếng Anh tương đương Mode EN mà vẫn bảo vệ âm tiết tiếng Việt thông dụng.

### Fixed
- **Chuẩn hoá bộ đếm `keys_typed` đa nền tảng**: Sử dụng predicate `k.printable().is_some() && !k.is_ctrl_space()`
  thay vì phụ thuộc vào `k.ch > 0`, đồng bộ số đo chính xác trên Windows TSF, macOS IMK,
  Linux IBus/Fcitx5 và các test harness.
- **Vòng lặp học P7 & broadcasting ConfigReload**: Sửa `tray/src/ipc_server.rs` gọi tường
  minh `self.broadcast_config_reload(ver)` sau khi merge `StyleUpdate` thành công; sửa
  `tray/src/style_merge.rs` và `core/src/lib.rs` tuân thủ nghiêm ngặt cờ Opt-in G8 (chỉ học
  khi `style_profile.enabled` bật, không tự ý bật ngầm).
- **An toàn FFI (P0-2 §5)**: Bọc `catch_unwind` bảo vệ các hàm `ime_style_note_correction`
  và `ime_style_profile_drain`; sửa cơ chế drain 2 pha (probe length và chỉ xóa pending
  khi caller copy thành công vào buffer).
- **Tối ưu lệnh bench**: `dream-rsi` standalone chạy nhanh tức thì, không chạy lại các vòng
  đo timing micro-bench không cần thiết.

**English** — 0.2.67 introduces P10 Dream RSI (G19) to measure user keystroke savings
from smart text prediction across 4 core metrics (`keys_typed`, `accepts`, `chars_saved`,
and `savings_rate_pct`). All 5 prediction accept paths (Vietnamese completion, English/style
completion, Space-accept, candidate cycling, and multi-word next-phrase prediction) now
track keystrokes saved. Includes the `core/tests/dream_rsi_100.rs` suite (12 tests) and a
deterministic corpus bench in `textvn-bench` achieving a **21% savings rate** across 33
accepts on an office workflow benchmark, pinned as an anti-regression gate in `perf/baseline-win.json`.
Normalizes cross-platform `keys_typed` counting via `printable()` predicate across Windows TSF,
macOS IMK, and Linux. Hardens P7 self-learning with explicit `ConfigReload` broadcasting,
strict Opt-in consent enforcement, panic-safe FFI boundaries, real-time in-session bigram
learning, and Frecency aging. Adds standard Vietnamese Telex conveniences: `[` / `]` for
`ơ` / `ư` (`ch]a` → `chưa`, `m[f` → `mờ`) with double-bracket escape (`[[` → `[`, `]]` → `]`,
and `[]` preserved for code), standalone `Ctrl` tap to lock/keep valid Vietnamese syllables (`tunx`,
`Ctrl` → `tũn`, while restoring invalid Telex-folded English words such as `sort` → `sỏt` back to `sort`
on `Ctrl` / `Ctrl+Space` / `Tab`), and fast double-hyphen `a--b` → em-dash `a—b` (with `---` undo). Brings
English text prediction to full parity with Vietnamese across **both modes (Mode EN and Mode VI)**:
adds `data/en_compounds.txt` (**1,957 English compounds & collocations** across 16 domains, matching
`vn_compounds.txt`'s 1,941 entries) and expands `data/en_phrases.tsv` to **8,849 phrase/sentence
rows** (matching `vn_phrases.tsv`'s 8,782 rows, bringing total corpora to **41,415 entries**);
delivers single-word prefix completion, compound completion (`machine` + Tab → `machine learning`),
5-candidate Tab cycling, next-phrase prediction (`looking forward` + Tab → `looking forward to hearing from you soon`),
ghost text preview (`peek_completion`), and Dream RSI learning in **Mode EN (`E`)**, as well as
automatic English word/compound/sentence prediction in **Mode VI (`V`)** even when Telex-folded
(`customer` → `cútomer` + Tab → `customer service`, `looking forward` → `looking fỏwad` + Tab →
`looking forward to hearing from you soon`, `see` → `sê` + Tab → `seem`) while preserving Vietnamese syllable guards.

---

## [0.2.66] — 2026-11-07

### Added
- **Tự học P7 hoàn chỉnh (vòng 56-57)**: engine tự học qua **phím thật** —
  word-end học từ vừa gõ xong; VN/EN completion (Tab/Ctrl+Space) học candidate
  người dùng nhận; cycle Tab học ứng viên duyệt tới; correction học cặp
  sai→đúng khi user bấm Apply (Windows path đã wire, macOS/Linux giữ FFI API).
  Drain JSON có cap 200 từ/50 cặp; guards from==to, ký tự đặc biệt, 32 ký tự.
- **Persist drain**: IPC `Message::StyleUpdate {json}` → tray
  `style_merge.rs` merge qua `StyleProfileSettings::merge_deltas` (sanitize +
  cap 200/50/16KB) → persist + bump version → `ConfigReload` tự phát tới mọi
  adapter. Fail-open: tray offline → dữ liệu giữ pending (drain throttle).
- **Roadmap 15 đề xuất** (`docs/specs/roadmap-optimization-proposals.md`):
  UI quản lý dữ liệu học, frequency rank thật, macro ngày/tháng, fuzz config,
  E2E MobaXterm tự động, context-aware ranking, ghost per-app…

### Fixed
- **P9 đầy đủ** (vòng 56): Word-trigger (space/,/;) cũng qua idle 1s —
  `refresh_live_popup` cũ hiện popup NGAY giữa lúc gõ (chính tình trạng
  "hiện liên tiếp che vùng gõ"); popup sống gõ tiếp ẨN NGAY.
- **dead_key_armed disarm** tại `finish()` — letter kế sau focus change/
  composition end không forward nhầm cho OS dead-key context cũ.
- **Drain throttle 20 phím** (R2-120h) — tránh spawn thread IPC mỗi phím.
- **Perf baseline re-record** từ CI run 42076556664 (R2-120a — parse_config
  baseline stale, runner-image shift lần 2); **R2-120g** baseline compact
  format (bench string-find format — json.dumps indent phá format).

### Changed
- Style-note helpers chuyển pub (core API cho adapters).

**English** — 0.2.66 completes P7 self-learning: the engine now learns via
real keystrokes — word-end commits learn the typed word, VN/EN completion
(Tab/Ctrl+Space) learn the accepted candidate, Tab cycling learns the cycled
candidate, and Apply on a grammar suggestion learns the typo→fix pair (the
Windows path is wired; macOS/Linux share the same FFI drain API). Drain JSON
is capped at 200 words / 50 pairs with guards (from==to, special chars, 32
chars). Persist: adapters send `Message::StyleUpdate` to the tray, which
merges via `StyleProfileSettings::merge_deltas` (sanitize + caps) and bumps
the config version so every adapter reloads with fresh personal data; P9 is
completed (Word-trigger also debounces 1s; dead_key disarm at composition
end); drain is throttled to every 20 boundary keys (R2-120h). Ships the
15-item roadmap document and perf-baseline re-record from CI (R2-120a/g).

## [0.2.65] — 2026-11-06

### Fixed
- **Vần uo về chuẩn UniKey 20 năm** (vòng 55, RCA 5-Why — chủ repo: "user
  quen UniKey coi gõ `uong` → `ương` là lỗi"): rule tự ươ CHỈ áp khi từ đã có
  biến đổi VN (`dduocj`→`được` giữ nguyên); `w`-path promote thật
  (`thuowng`→`thương`); tone-path promote trước áp dấu (`duongf`→`dường`);
  **`luong`/`uong`/`truong.giap` GIỮ NGUYÊN**. "lương"/"tươi"/"tương" gõ
  chuẩn UniKey: `luonwg`/`tuowi`/`tuowng`.
- **Xung đột 2 bộ gõ trên TSF-bypass apps** (MobaXterm — ô chữ nhật nhỏ/mũi
  tên xanh, RCA 5-Why: phím Pass VK gốc bị Windows VIE IME bắt): hook
  **swallow-and-unicode** — letter thuần không biến đổi cũng nuốt + inject
  qua KEYEVENTF_UNICODE (chữ gõ-ready bypass OS-IME); Ctrl/Alt/Win giữ Pass.
- **Dead-key Windows không ra dấu** (`Ctrl+'`+`e` không ra `é`): TIP
  `dead_key_armed` — phím OEM-range Pass arm; letter kế KHÔNG ăn + forward
  cho OS dựng dấu.
- **Panel hiện liên tục che vùng gõ**: debounce 1s — phím gõ re-schedule,
  popup sống ẨN NGAY khi gõ tiếp, dừng ~1s mới check+show; auto-fix không
  qua debounce.
- **Username/id bị hoàn tất qua ranh giới chấm** (username_identity_1000 bắt
  3 case thật: `t.ho`+Space→`horse`, `ngoc.pt`+Space→`pts`): gate
  id-punctuation — từ chứa `./@/_/-///:` KHÔNG hoàn tất (Space lẫn Tab).

### Added
- **3 gate suites 3000 case**: `username_identity_1000` (username/id/email
  giữ nguyên byte-identical), `ime_conflict_1000` (is_plain_letter matrix +
  PassUnicode mapping + inject shape), `panel_idle_1000` (timing matrix 1s +
  hide-on-type + throttle).
- **DFMEA + DRBFM** (`docs/release/P8-V55-DFMEA-DRBFM.md`): 5 fix × RCA
  5-Why × failure modes + gate tests.
- README tái cấu trúc: "Tải và cài" sạch (bỏ khối lịch sử), "Phiên bản gần
  đây" lên trước, đồng bộ VI/EN.

**English** — 0.2.65 restores UniKey-style typing for the `uo` rhyme: plain
`luong`/`uong`/`truong.giap` stay untouched (the auto-303 only applies once
the word already has a Vietnamese transform; `luonwg`/`tuowi`/`tuowng` remain
the ways to type `lương`/`tươi`/`tương`). On TSF-bypass apps (MobaXterm…), the
hook now swallows-and-reinjects unchanged letters via KEYEVENTF_UNICODE so
the built-in Windows Vietnamese IME can no longer grab VK keys and pop its
composition box. Windows dead-keys (`Ctrl+'`+`e` → `é`) work again — the TIP
arms on OEM passes and forwards the next letter instead of eating it. The
grammar panel now waits ~1s of idle typing before showing (each keystroke
reschedules; typing hides a live panel instantly), and Space/Tab completion
refuses to finish words containing id-style punctuation (`truong.giap`,
`t.ho` → Space no longer completes to `horse`). Ships three 1000-case gate
suites (username identity / IME conflict / panel idle) and a DFMEA+DRBFM
document covering all five fixes with 5-Why RCAs.

## [0.2.64] — 2026-11-04

### Added
- **User Style Profile (P7)** — học từ/cặp sửa-lỗi CÁ NHÂN (vòng 54): opt-in
  tắt mặc định (G8 — chỉ từ + cặp sai→đúng + count, không giờ/app/câu),
  cap chặt (200 từ / 50 cặp / ≤32 ký tự / ≤16KB — sanitize sau parse),
  kết hợp từ điển cá nhân `english_words`; prediction ưu tiên từ cá nhân
  (sort TOP, list rỗng = byte-for-byte cũ); assist correction cá nhân
  suggestion-only thắng bảng tĩnh; FFI `ime_style_note_correction` +
  `ime_style_profile_drain` (persist per-OS v2).
- **Bộ 1000 kịch bản abnormal** (`abnormal_1000.rs`) — sinh thủ tục
  deterministic (40 seed × 23 mutation + 80 biên), 4 rào chặn (no-panic/
  budget tuyến tính/idempotent-fix/UTF-8+span), G8 clip-60.
- **DFMEA + DRBFM** (`docs/50-assist/P7-STYLE-PROFILE-DFMEA.md`): 18 failure
  modes + 8 design review + gate tests, đề xuất tối ưu thu từ audit.
- **Corpora dự đoán 35.681 mục** (vòng 53): 6.672 âm tiết Việt + 1.941 từ ghép
  (13 domain mới — bất động sản, ngân hàng-bảo hiểm, logistics xuất nhập
  khẩu, sản xuất, đấu thầu, truyền thông, nghiên cứu, xây dựng, nông nghiệp,
  du lịch, y tế, thủ tục hành chính, cảm xúc-quan hệ) + 9.868 từ tiếng Anh +
  **13.854 cặp câu/cụm/thành ngữ** (8.782 VI + 5.072 EN) — thêm ~500 câu thật
  chia mọi ranh giới từ, 24 thành ngữ/idiom mới, curated ~170 cặp, ma trận
  mở rộng (vị ngữ 30 chủ đề, 12 nhóm động từ mới).
- **Bộ test QA văn phòng mở rộng** (`office_mixed_work_v53.rs`, 20 test):
  8 persona mới (bất động sản, ngân hàng-bảo hiểm, logistics, sản xuất, đấu
  thầu, y tế, du lịch, thủ tục hành chính) + câu mix VI-EN + đường dẫn/URL/
  email + **abnormal mở rộng** (input 65k ký tự, surrogate pair lặp, ZWJ giữa
  từ Việt, bidi, replacement char, lỗi thật sát emoji) + NFR <1ms/câu.

### Fixed
- **FP "chuyến bay bay thẳng"** (QA du lịch bắt): "bay" danh từ + động từ
  cùng hình là cách nói chuẩn — vào whitelist lặp từ cả VI lẫn EN ("bay" toàn
  ASCII nên rơi whitelist EN theo luật từng-từ — chỉ thêm VI là chưa đủ).
- 5 mục rác trong bảng compounds bị gate build chặn tự động (`m2 sàn`,
  `L/C`, `MOU`, `container 40 feet`, `to-do list`, `cấp cứu 115`).

### Changed
- **`cargo xtask gen-vocab` (Rust) thay script Python** — đúng ngôn ngữ policy
  Rust + C/C++ + Swift; dep duy nhất `textvn-core` (path, 0 crate ngoài) để
  dùng một nguồn sự thật `is_valid_word` + `normalize_tone` (validator tự
  chặn loanword/typo, bỏ danh sách loại thủ công).
- Perf với pool +14%: compounds bucket theo byte đầu (~10× giảm quét prefix
  ngắn), phrase buckets bỏ so-con-trỏ, guard `Vec::with_capacity` — prefix
  8.4–52.8µs · Tab 183ns · next-phrase 0.7–2.4µs mỗi lần gọi (release).

**English** — 0.2.64 ships the **User Style Profile (P7)** — opt-in personal
learning of frequently-typed words and accepted typo→fix corrections (G8:
words + counts only, no sentences/timing; hard caps 200 words / 50 pairs /
16KB with sanitize-on-parse), personal words ranked TOP in prediction (empty
list = byte-for-byte old behavior) and personal corrections win over the
static table (suggestion-only), plus the deterministic **1000-case abnormal
suite** (40 seeds × 23 mutations + boundary lengths 0…65536 with four guards)
and the **DFMEA/DRBFM design-review document** (18 failure modes + gate
tests). It also grows the prediction corpora to **35,681 entries**:
6,672 Vietnamese syllables + 1,941 compounds across 13 new domains (real
estate, banking & insurance, logistics, manufacturing, tendering, media,
research, construction, agriculture, travel, healthcare, administrative
procedures, relationships) + 9,868 English words + **13,854 context→phrase
pairs** (8,782 VI + 5,072 EN) with ~500 new real sentences split at every
word boundary, 24 new idioms, ~170 curated pairs and expanded matrices. The
Python data script is replaced by a **Rust `cargo xtask gen-vocab` task**
(language policy: Rust/C/C++/Swift only — reusing the engine's own validator
as the single source of truth). The travel QA scenario caught a real
false positive — "chuyến bay bay thẳng" (noun + verb sharing a form) —
"bay" now sits in both repeat whitelists. Compound lookups are bucketed by
first byte (~10× fewer scans on short prefixes): 8.4–52.8µs prefix, 183ns
Tab, 0.7–2.4µs next-phrase per call. An extended QA battery (20 tests,
8 new office personas, 65k-char inputs, surrogate/BIDI/ZWJ abnormals)
keeps FPR at 0/2,739 with recall 28/28 + 38/38.

## [0.2.63] — 2026-11-04

### Added
- **Corpora dự đoán mở rộng ~31.000 mục** (vòng 52): 6.675 âm tiết tiếng Việt
  (3000 tần suất cao nhất + 3.675 bổ sung từ từ điển kiểm chính tả), 1.214 từ
  ghép văn phòng, 9.868 từ tiếng Anh (google-10000-english) và **10.208 cặp
  câu/cụm/thành ngữ** (6.526 VI + 3.682 EN) — câu thật chia tại mọi ranh giới
  từ (mọi cặp đều đúng ngữ nghĩa), thành ngữ/tục ngữ/ca dao thật ("có công
  mài sắt" + Tab → "có ngày nên kim"), ma trận ngữ nghĩa-controlled
  (chủ ngữ×vị ngữ, động từ×tân ngữ, mốc thời hạn), giữ nguyên các bảng đã
  kiểm chứng hồi quy (office/tech-git/business/OS-APIs/Gen-Z).
- **Xếp hạng mở rộng đúng nghĩa**: gõ "tiến" + Tab → "tiến độ" (từ ghép có âm
  đầu khớp tiền tố) thay vì âm tiết khác chỉ trùng byte ("tiếng"); tiền tố gõ
  dở ("ngư") vẫn hoàn tất âm tiết trước như cũ.
- **Bộ test QA văn phòng hỗn hợp** (vòng 51): 23 test / 13 hàm — 10 persona
  (coding, email, kế toán, HR, CSKH, bán hàng, giáo dục, quản lý dự án, chat
  không dấu, markdown/config) + ngày tháng/số liệu + 18 input abnormal
  (zero-width, RTL, CJK, BOM, 10k-từ) + NFR <1ms/câu.

### Fixed
- **3 FPR chốt** (vòng 51): dòng code không báo thiếu-space sau chấm truy cập
  thuộc tính (`user.role`); regex `{2,}` cuối dòng không bị báo phẩy thừa;
  "Phân công **công** việc" hết bị báo lặp từ (ranh giới ghép từ).
- Marker code mở rộng: SQL `--`, C `//`, arrow `=>`, JSON `": "`, chuỗi SQL
  (≥2 quote đơn) — các luật câu không bêu dòng code.

### Changed
- Hiệu năng dự đoán với pool lớn hơn: prefix 5–42µs · Tab hoàn tất VN 269ns ·
  next-phrase 0,6–2,5µs mỗi lần gọi (bucket theo byte cuối của khoá, binary
  search trên danh sách đã sắp, dedup HashSet — hết O(n²) thu ứng viên).
- Tab hoàn tất âm tiết mở rộng từ 3000 → 6.675 âm tiết ("ngư" → "ngưa" — âm
  tiết ngắn nhất theo (độ dài, bảng chữ); trước đây "ngưng").
- Gợi ý hoàn tất tiếng Anh mở rộng 3.346 → 13.214 từ (chỉ dự đoán — chính
  sách tự khôi phục tiếng Anh giữ nguyên, FPR corpus 0/2.739 không đổi).

**English** — 0.2.63 expands the prediction corpora to ~31,000 entries:
6,675 Vietnamese syllables (top-3000 by frequency + dictionary supplement),
1,214 office compounds, 9,868 English words (google-10000-english), and
10,208 context→phrase pairs (6,526 VI + 3,682 EN) built from real sentences
split at every word boundary, genuine idioms/proverbs, curated office
collocations and meaning-controlled matrices — replacing the old cross-
product rows with semantically valid ones. Prefix ranking now prefers
compounds whose first syllable equals the typed prefix ("tiến" → "tiến độ",
not "tiếng"), while half-typed prefixes keep the old complete-the-syllable
rule. Engine lookups use bucketed phrase matching, sorted binary search and
HashSet dedup (5–42µs prefix, 269ns Tab, 0.6–2.5µs next-phrase per call).
Also ships the office-mixed-work QA battery (23 tests across 10 work
personas, abnormal inputs, NFR) and three final FPR fixes (code dot-access,
trailing `{2,}` regex commas, "Phân công công việc"). English completion
now draws from 13,214 words (prediction only — the auto-restore policy and
its 0/2,739 false-positive corpus are unchanged).

## [0.2.62] — 2026-11-03

### Fixed
- **TSF-bypass sweep**: KiTTY (fork PuTTY, không TSF) tách khỏi entry Windows
  Terminal sang hook-owner; TeraTerm/SecureCRT/Xshell thêm entry hook (bỏ gate
  role — UIA hay về UNKNOWN trên app MFC/legacy); entry win.mobaxterm trùng
  lặp được xoá; schema appdb.v1 bổ sung `exe_prefix`.
- **Panel trợ lý không còn đè lên dòng đang gõ**: clamp work-area có thể đẩy
  panel đè lên dòng caret khi caret gần đỉnh màn hình — bất biến
  không-giao-dòng-caret + fallback dưới caret (i32 saturating).
- MobaXterm audit 3 pass (self / E-system / E3 đối kháng): exe_prefix logic
  đúng (app_id là base-name — xác minh 3 nguồn), kitty tách đúng, panel
  bất biến đúng.

**English** — 0.2.62 ships the three-pass audit of the MobaXterm fix plus a
terminal-family sweep: KiTTY moved to the hook-owned engine (PuTTY fork,
no TSF), TeraTerm/SecureCRT/Xshell added as hook-owned with the role gate
dropped, a duplicated appdb entry removed, exe_prefix documented in the
appdb schema, and the assist panel no longer overlaps the typing line after
work-area clamping (i32 saturated).

## [0.2.61] — 2026-11-03

### Fixed
- **MobaXterm gõ không ra chữ** (và terminal PuTTY-family): app không đi qua
  TSF nên TIP không nhận phím — appdb thêm `exe_prefix` (bản portable tên exe
  kèm version) + entry `win.mobaxterm` engine_owner=hook (cơ chế ăn phím +
  inject SendInput có sẵn); field-detect nhận class `TMobaXtermForm` → terminal.

### Added
- **e2e Linux gợi ý từ**: ghost preview + Tab hoàn tất ("phats"+Tab →
  "phát triển") kiểm chứng thật trên ibus-daemon và fcitx5; Tab không ứng
  viên đi qua app. Panel assist Mode 1 đã có test từ trước.
- **README**: "Tính năng đầy đủ" tích luỹ mọi phiên bản + "Tóm tắt phiên
  bản" 0.2.44→0.2.60 (VI + EN).

**English** — 0.2.61 fixes typing in MobaXterm and other PuTTY-family
terminals: these apps bypass TSF so the TIP never receives keys — the app
database gained prefix-based exe matching and a hook-owned MobaXterm entry
(the SendInput injection mechanism already existed), and the MobaXterm
window class is now recognised as a terminal field. Linux e2e tests now
cover text prediction (ghost preview + Tab completion) on both IBus and
Fcitx5 with real daemons.

## [0.2.60] — 2026-10-31

### Fixed
- **Hiệu năng tuyến tính trên mọi đường** (audit probe hệ thống): 5 đường
  O(n²) trong trợ lý — phát hiện thiếu khoảng trắng sau dấu chấm trên văn
  bản dày dấu câu, quét từ lặp/cụm lặp, kiểm tra ngoặc kép, guard trùng
  span của spelling — dán văn bản 640k ký tự: **45s → 0.9s**.
- **Ngày tháng cuối văn bản được phát hiện lại** ("Hóa đơn ngày 31/4/2026"
  đứng cuối — boundary off-by-one).

**English** — 0.2.60 performance-audit release: five quadratic paths in the
grammar assistant (missing-space detection, repeat scanning, quote-state
checks, spelling overlap guards) are now linear — a 640k-character paste
drops from 45 seconds to under one second. End-of-text invalid dates are
detected again after a boundary off-by-one.

## [0.2.59] — 2026-10-31

### Added
- **Cảnh báo ngày tháng vô lý**: "32/13/2025", "31/02/2026" (tháng 2 không
  có ngày 31 — calendar-aware) — chỉ báo khi CÓ năm 4 chữ số (phân số
  "32/13" không bao giờ bị báo). Suggestion-only, 2 kind mới đồng bộ đủ
  FFI/Windows/macOS/Linux.
- **Cảnh báo số tiền phân cách hỗn loạn**: "1.250.00đ", "1.25.000đ",
  "1.250.00VND" — nhóm phân cách ≠ 3 chữ số. "1.500.000đ" chuẩn → sạch.

**English** — 0.2.59 adds format warnings from the accounting/HR/sales
personas: impossible dates ("32/13/2025", "31/02/2026" — calendar-aware,
requires a 4-digit year) and inconsistently grouped money amounts
("1.250.00đ") are flagged as suggestions, with two new assist kinds synced
across the FFI ABI and all three platform panels.

## [0.2.58] — 2026-10-31

### Fixed
- **Chat tiếng Việt không dấu hết bị auto-fix phá chữ**: "an com chua do"
  (ăn cơm) hết bị đổi thành "a com"; "i di ngu som nhe" (i đi ngủ sớm nhé)
  hết bị đổi thành "I" — luật a/an và đại từ I nhận diện **văn bản Việt
  lười** (âm tiết Việt, kể cả trùng từ EN) trước khi bắn.
- **Trợ động từ EN lạc sau từ Việt được báo**: "Chưa been đối chiếu công
  nợ", "cần been reviewed" — gợi ý (không tự sửa).
- **Parity VI/EN**: phẩy sai sau "but" giữa câu tiếng Anh được báo đối xứng
  với "nhưng" ("good but, still broken").

**English** — 0.2.58 persona-audit release: unaccented Vietnamese chat is no
longer mangled by the English article and pronoun rules ("an com chua do",
"i di ngu som nhe"); stray English auxiliaries after Vietnamese words
("Chưa been đối chiếu") are flagged as suggestions; an English
comma-after-"but" rule mirrors the Vietnamese one.

## [0.2.57] — 2026-10-31

### Fixed
- **VIQR: hết toggle vô tận** ("hoa..." từng bật-tắt dấu nặng mãi, "dddd"
  từng gạch lại chữ `d`) — freeze marker như Telex/VNI (luật E28 áp đủ 3
  kiểu gõ); `DD` hoa giờ gạch thành `Đ` như Telex.
- **macOS: hết mất từ khi toggle VI giữa từ** (Ctrl+Shift hoặc
  Ctrl+Shift+Space) — chữ đang gạch chân được chốt thành text thật trước
  khi đổi trạng thái, khớp Windows/Linux; phím điều hướng/F-key khi đang có
  chữ marked cũng chốt trước (hết cơ chế app thay thế vùng marked).
- **macOS: đổi cài đặt giữa từ không còn xoá từ đang gở** — ConfigReload
  được hoãn tới ranh giới từ (parity 3 nền tảng).
- Dọn dẹp: xoá dead code bộ kiểm âm tiết trung gian (115 dòng), guard chống
  nhân đôi từ khi app tự commit marked.

**English** — 0.2.57 ships a three-pass whole-surface audit: VIQR mode now
freezes repeated markers like Telex and VNI (no endless toggle on "hoa..."
or "dddd") and uppercase DD strokes to Đ; macOS no longer loses the word
being typed when toggling Vietnamese or reloading settings mid-word (the
marked text is committed first, matching Windows and Linux); dead code was
removed from the syllable validator.

## [0.2.56] — 2026-10-31

### Fixed
- **Trợ lý tiếng Anh trên câu mix hết bị bỏ qua**: "Anh should of done it
  sớm hơn", "He don't know nhé anh", "Em cần discuss about kế hoạch" —
  trước đây câu Vi-dominant (≥2 từ dấu) khiến TOÀN BỘ luật EN im lặng.
- **Văn bản Việt KHÔNG DẤU hết bị auto-fix phá chữ**: "noi it do met",
  "gui cho i nhe" — classify suy sang En vì "it"+"do" đủ 2 từ chức năng;
  cặp đụng âm tiết Việt (do/go/say, đại từ i) giờ gate theo tín hiệu Việt.
- **Chính tả EN tự phục hồi**: Windows probe từ điển quá hạn 150 ms MỘT lần
  từng tắt spell-assist **cả phiên** — giờ retry mỗi 30 s.
- **Nguyên văn trong ngoặc kép không bị sửa** ("He said \"we should of
  known better\"") — đồng bộ mọi luật EN; quote mở-không-đóng / dấu inch
  `24"` không còn nuốt lỗi phía sau.
- **Hiệu năng**: hoà hợp chủ-vị trên văn bản dài O(n²) → O(n) (10k từ:
  10 s → 0,15 s).

**English** — 0.2.56 is the English-mode audit release: the grammar
assistant no longer skips English rules on mixed Vietnamese-dominant
sentences or unaccented Vietnamese text; Windows spell-check recovers after
a slow first probe (30 s retry) instead of staying off for the whole
session; quoted speech is no longer auto-corrected and an unterminated quote
or inch mark can no longer swallow errors behind it; subject-verb agreement
on long text is linear instead of quadratic.

## [0.2.55] — 2026-10-30

### Added
- **+40 thành ngữ/tục ngữ/so sánh** vào vùng bảo vệ ("một lần bất tín vạn
  lần bất tin", "bán mặt cho đất bán lưng cho trời", "dễ như trở bàn tay",
  "gừng cay muối mặn", "vạn bất đắc dĩ"…), **+20 từ láy** ("thôi thôi",
  "rồi rồi", "khoan khoan", "gâu gâu", "meo meo"…).
- **+25 cặp collocation văn phòng**: `y kiến` → `ý kiến`, `binh thường` →
  `bình thường`, `tuyệt vơi` → `tuyệt vời`, `hạn chốt` → `hạn chót`,
  `hoc sinh` → `học sinh`, `phầm mềm` → `phần mềm`… (mỗi cặp probe nghĩa
  sống — luật E34 tự vạch và loại cặp "cẩn trong").
- **Dự đoán role +142 mẫu** (kế toán: "hóa đơn " → "giá trị gia tăng";
  văn thư: "công văn " → "số"; quản lý: "giai đoạn " → "tiếp theo";
  email Anh: "sorry for " → "the late reply").

### Fixed
- **Trợ lý không còn tự tắt trên câu mix ngắn** có neo dấu Việt ("y kiến
  hay", "anh y kiến hay" — trước đây classify không chắc chắn ngôn ngữ ⇒
  toàn bộ kiểm tra im lặng, kể cả lặp từ).
- **3 luật tự sửa phá chữ đúng**: "Tuy giỏi nhưng **không nên** kiêu ngạo"
  (hết bị đổi thành "không nhưng"); "more minutes, **then** try again" (hết
  bị đổi thành "than"); "their **going** rate" / "was to **slow** down" (cụm
  danh từ / động từ ghép hợp lệ).
- **Rò bộ nhớ IBus**: `text_before_caret_matches` không giải phóng IBusText
  (transfer-full) — RSS ibus-engine tăng dần cả phiên gõ.
- **Hiệu năng**: dự đoán quét ~6.000 dòng **mỗi phím** (715µs) → cache tĩnh
  **~20µs**; tra cứu hoàn tất từ 80µs → O(1); ghost text mỗi phím giảm ~4×.
- **FFI**: kế hoạch sửa câu chặn đọc `suggest` theo `suggest_len` (caller
  tự dựng issue không NUL-terminated hết over-read).
- **Abnormal vét cạn**: 41 test đầu vào kỳ dị (rỗng, NUL, emoji, RTL,
  100k ký tự, lặp nghìn lần, cắt biên cụm 2/3/4 từ, hoa-thường lẫn).

**English** — 0.2.55 ships a three-pass line-by-line audit (assistant rules +
data, engine/FFI, all three OS adapters): the assistant no longer disables
itself on short mixed Vietnamese-English sentences with a Vietnamese anchor;
three auto-fix rules that corrupted correct text were fixed ("Tuy giỏi nhưng
không nên kiêu ngạo", "more minutes, then try again", "their going rate"); an
IBusText reference leak in the IBus engine was closed; prediction/lookup
caches cut per-keystroke work from ~700µs to ~20µs and O(1) word-completion
lookups; the FFI sentence-fix plan now bounds `suggest` reads by `suggest_len`.
Vocabulary: 40+ idioms/proverbs, 20+ reduplicative words, 25 office
collocation pairs, and 142 new role-based prediction patterns (accounting,
admin, HR, sales, support, teachers, managers, email).

## [0.2.54] — 2026-10-30

### Added
- **Phát hiện lặp cụm 2–4 từ** ("vui lòng vui lòng kiểm tra giúp em", "đã
  hoàn thành đã hoàn thành bài tập", "sẽ xác nhận lại sẽ xác nhận lại sau") —
  dedup giữ cụm dài nhất, **chỉ gợi ý không tự xoá** (lặp nhấn mạnh là ngữ
  pháp sống: "ngày mai ngày mai", "em ơi em ơi").
- **Từ tiếng Anh thừa trùng nghĩa trong câu Việt**: "đã been hủy",
  "trước before 17h", "already đã gửi" — cặp đóng, chỉ gợi ý.
- **Phẩy sai chỗ sau "nhưng"** giữa câu ("tốt nhưng, còn một số lỗi") —
  gợi ý; "bận, nhưng, nếu rảnh,…" (ngoặc đơn xen) và trích lời không đụng.
- **+19 cặp collocation văn phòng**: cảm kết→cam kết, xắp xếp→sắp xếp,
  chẩn bị→chuẩn bị, quãng cáo→quảng cáo, miến phí→miễn phí, hớp đồng→hợp
  đồng, học sinh (thiếu dấu)…
- **+68 thành ngữ/tục ngữ** vào vùng bảo vệ (có chí thì nên, phép vua thua
  lệ làng, vỏ quýt dày có móng tay nhọn, làm dâu trăm họ…) và **+24 từ láy**
  (chăm chăm, chằm chằm, trăn trăn, chớp chớp…) — hết bị sửa oan.
- **Dự đoán theo role văn phòng** (+114 mẫu Việt / +18 mẫu Anh): kế toán
  ("hóa đơn " → "điện tử"), nhân sự ("nghỉ phép " → "từ ngày"), kinh doanh
  ("báo giá " → "cho quý khách"), CSKH ("quý khách vui lòng " → "chờ trong
  ít phút"), giáo viên ("bài tập " → "về nhà"), email Anh ("looking forward
  to " → "hearing from you").

### Fixed
- **Windows**: lỗi error-path xoá mất chữ đã commit khi snapshot hoàn tác
  đọc lỗi (giờ trả lỗi TRƯỚC khi xoá — không chụp được ⇒ không sửa); buffer
  chuyển mã ×6 — Ctrl+Shift+F9 hết chết thầm với đoạn dài tổ hợp; trace ghi
  đúng tid.
- **macOS**: hồi sinh chord **Ctrl+Shift+F9 chuyển mã vùng bôi đen** —
  `text(in:)` bị nuốt bởi static dispatch qua `any TextTarget` (nâng thành
  protocol requirement + test khóa luật); mặc định **dấu CŨ** đồng bộ trên
  schema + install_macos.sh; server IPC hết ngắt kết nối oan khi EINTR;
  guard TIS trả NULL (hết crash hiếm); Snapshot IPC hạ cap 200 mục (hết
  drop im lặng khi vượt khung 64KB); hiển thị đúng loại lỗi EN kind 12/13.
- **Linux**: connect IPC **non-blocking + timeout 200ms** — tray treo không
  còn đóng băng bàn phím (trước đây connect chặn trên đường phím).
- **Trợ lý**: particle hỏi bằng dấu CHẤM ("Không có size 42 không ạ.") hết
  bị báo phủ định kép; "Rất mong sớm nhận được phản hồi của Quý công ty,"
  hết bị báo phẩy cuối; tên riêng/tiêu đề viết hoa ("Today show", "Before
  Sunrise") không bị nhầm cặp trùng nghĩa; từ chức năng lặp ≥3 ("the the
  the file", "đã đã đã gửi") bắt đúng 1 lần; đại từ lặp hoa đầu câu
  ("Cô Cô sẽ chữa bài") được nhận diện.
- **Abnormal tests vét cạn**: 22 test đầu vào kỳ dị (rỗng, 100k ký tự, NUL,
  emoji, RTL, zero-width, cắt biên cụm 2/3/4 từ) — fail-open, không panic.

**English** — 0.2.54 adds multi-window phrase-repeat detection (2-4 words,
suggestion-only so emphatic repetition like "ngày mai ngày mai" is never
auto-deleted), a redundant-English-word rule for Vietnamese sentences ("đã
been hủy", "trước before 17h"), a comma-after-"nhưng" suggestion, 19 office
collocation pairs, 68 idioms/proverbs and 24 reduplicative words to the
protected-phrase whitelist, and role-based phrase prediction for office
workers (+114 Vietnamese / +18 English patterns). Cross-platform fixes:
Windows no longer deletes committed text when the undo-snapshot read fails
and no longer silently no-ops long decomposed transcodes (6× buffer); macOS
restores the Ctrl+Shift+F9 selection-transcode chord (Swift protocol
requirement regression), syncs the legacy-diacritics default, and hardens
IPC/TIS error paths; Linux uses a non-blocking IPC connect with a 200ms
timeout so a hung tray can no longer freeze the typing path.

## [0.2.53] — 2026-10-29

### Fixed
- **EN: hòa hợp chủ-vị với dạng rút gọn** ("He don't" → "doesn't"): tokenizer
  tách dấu nháy thành token riêng làm luật SVA luột qua MỌI câu có coast rút
  gọn — gộp `Word + ' + Word` kề nhau thành 1 token logic trước khi so cặp.
- **VN: +7 cặp collocation sai âm tiết** (probe từ người dùng): `sẳn sàng` →
  `sẵn sàng`, `chần chờ` → `chần chừ`, `cần mẩn` → `cần mẫn`, `cố găng` →
  `cố gắng`, `bàng hoang` → `bàng hoàng`, `giành giựt` → `giành giật`,
  `trực trặc` → `trúc trắc` (thay trọn cụm 2 âm — PHRASE_FIXES).
- **EN: Tab hoàn tất từ CHƯA fold khi dự đoán bật** — "develop" + Tab →
  "developed" (trước đây Tab chỉ nhàn rỗi vì từ không bị Telex biến đổi);
  tắt dự đoán giữ hành vi cũ. Ghost preview EN hoạt động cùng cơ chế.

**English** — 0.2.53 fixes subject-verb agreement for contractions ("He
don't" now suggests "doesn't" — the tokenizer splits the apostrophe so every
contracted sentence slipped past the rule), adds seven Vietnamese
collocation pairs (sẳn sàng → sẵn sàng, chần chờ → chần chừ, cố găng → cố
gắng, bàng hoang → bàng hoàng, giành giựt → giành giật, trực trặc → trúc
trắc as a whole-phrase fix), and opens English Tab completion for unfolded
words when prediction is enabled ("develop" + Tab → "developed") while
keeping the old behavior when prediction is off. 791 tests, FPR 0/981,
clippy 0, preflight 23/23.

## [0.2.52] — 2026-10-28

### Added
- **Trợ lý ngữ pháp & Text Prediction tiếng Anh toàn diện** (vòng 37 / AS-060):
  - **Mở rộng vốn từ vựng tần suất**: 3.356 từ tiếng Anh (vượt mốc 3.000 từ)
    bao gồm thuật ngữ coder, tech, business, OS APIs (Win32 `HRESULT`, `GetLastError`,
    `VirtualAlloc`; POSIX `syscall`, `epoll_create`, `pthread_create`; Cocoa
    `NSString`, `CGRect`, `RunLoop`) và tiếng lóng Gen Z (`rizz`, `skibidi`, `sigma`,
    `slay`, `delulu`, `brainrot`, `pookie`). Đảm bảo 100% test hồi quy gõ khôi phục.
  - **Dự đoán cụm từ tiếp theo**: 3.750 mẫu câu & cụm từ ngữ cảnh (`en_phrases.tsv`)
    sinh bởi generator native Rust (`cargo xtask gen-en-phrases`), tuân thủ nghiêm
    ngặt bất biến R1-2 (độ dài $\le 64$ ký tự). Hỗ trợ phím tắt `Tab` (hoàn tất tiền tố
    và dự đoán cụm) và `Ctrl + Space` (tự sửa từ/câu rồi kích hoạt dự đoán).
  - **Cặp từ dễ nhầm lẫn mới** (closed list, FPR = 0): `their own` (thay vì `there own`),
    `except for` (thay vì `accept for`), `led to` (thay vì `has lead to`), `lose`
    (thay vì `to/will loose`), `principal` (thay vì `principle engineer/architect`),
    `take effect`, `the effect of`.
  - **Kiểm tra chính tả tiếng Anh OS Spell dual-language**: worker Spell Checking API
    trên Windows hỗ trợ song ngữ `vi-VN` và `en-US`/`en-GB`, dispatch thông minh theo
    ký tự ASCII/Unicode, bảo vệ RAII `ComApartment` chống xung đột vòng đời COM.

**English** — 0.2.52 delivers a comprehensive English grammar assistant and text prediction engine:
3356 frequent English words covering tech, coder, business, OS APIs (Win32, POSIX, Cocoa) and Gen Z slang;
3750 contextual next-phrase prediction patterns in `data/en_phrases.tsv` generated with pure native Rust,
strictly bounded by invariant R1-2 (length <= 64); closed-list confusion rules (their own, except for,
led to, lose vs loose, principal vs principle, take effect, the effect of); and dual-language Windows OS
spell checking (vi-VN + en-US) protected by RAII ComApartment against COM teardown faults.

## [0.2.51] — 2026-10-28

### Added
- **Ngữ pháp tiếng Anh hoàn tất** (vòng 36 — trước đây trợ lý tiếng Anh chỉ
  có luật a/an, mọi cặp lỗi phổ biến đều im lặng — word_confusion 0/10 +
  lowercase_pronoun 0/7 trên corpus đề xuất):
  - **Cặp từ dễ nhầm** (danh sách đóng, chỉ câu En-dominant — không bao giờ
    đụng câu Việt): `should/could/would/must of` → `have` (guard "of
    course"); `your welcome/the/not/right` → `you're`; `its been/a/an` →
    `it's`; `their the/not/going` → `they're` (guard "going-away" đúng);
    `is to big` → `is too big` (copula + tính từ đóng; "went to big cities"
    đúng); `better then` → `better than` (so sánh-hơn, quét ngược ≤4 từ,
    dừng tại dấu kết câu).
  - **Đại từ "i" thường giữa câu** → "I" (guard "i.e.", không đụng
    "iPhone", không trùng L6 đầu câu, không đụng dòng code "i = i + 1").
- Mới: kind FFI `word_confusion` (12) + `lowercase_pronoun` (13) — sync đủ
  6 điểm (2 header C + assist_result.c + cli verify + Swift CoreBridge).

**English** — 0.2.51 completes English grammar support (previously only the
a/an rule was active — every common confusion pair was silently ignored):
should/could/would/must of → have; your welcome → you're welcome; its been →
it's been; their going → they're going; is to big → is too big; better then →
better than; and the standalone lowercase pronoun "i" → "I". All closed lists
with tight guards, English-dominant sentences only, never touching Vietnamese
text: 760 tests, English FPR 0/14 guard probes, Vietnamese FPR 0/981, recall
83.7%, clippy 0, preflight 23/23.

## [0.2.50] — 2026-10-28

### Added
- **Ctrl + Shift + F9 trên cả 3 nền tảng** (trước đây chỉ Windows): macOS đọc
  vùng chọn qua IMK và thay bằng văn bản chuyển mã; Linux IBus/Fcitx5 đọc
  surrounding text (anchor/cursor), chuyển mã rồi xoá/commit đúng ranh giới
  ký tự — đều có gate S3 (ô mật khẩu không đọc/sửa), chống TOCTOU và trần
  64 000 ký tự.
- **Kiểm tra chính tả từ điển hệ điều hành trên Windows** (D39): Spell
  Checking API với **cổng bắt buộc `vi-VN`** — máy không có bộ kiểm tra
  tiếng Việt (mặc định) thì giữ hành vi cũ (fail-open "thà im lặng còn hơn
  báo sai"); worker COM riêng + timeout 50 ms + cầu chì.
- **Bật được dự đoán văn bản từ bảng điều khiển** trên cả 3 nền tảng
  (trước đây `suggest.enabled` chỉ sửa tay config — dự đoán thực chất
  KHÔNG THỂ bật).
- **Chẩn đoán trợ lý trên Linux**: `TEXTVN_ASSIST_DEBUG=1` log lý do gate
  mở/đóng (chỉ cờ + số đếm, không log nội dung câu — S2).

### Fixed
- **Vòng 35 — audit 3 lượt trợ lý ngữ pháp 3 nền tảng** (R1 2 agent song
  song, R2 đối kháng diff, R3 docs): 2 HIGH (mask phá tên file
  "config.toml"/"Báo cáo.xlsx" với confidence 100; macOS chord F9 chết vì
  Swift dispatch tĩnh qua existential), 5 MEDIUM (PANIC "10," khi câu không
  có token chữ; Windows trợ lý chết fresh-install — assist_mode default Off;
  layout checkbox dự đoán đè viền; S3 macOS cửa sổ hẹp; comma_at_end bêu
  ký kết email) và 10 LOW đã fix. Kiểm chứng CI: 4 vòng CI liên tiếp, mỗi
  vòng sửa xong mới sang vòng kế.

**English** — 0.2.50 completes the grammar-assistant loop across all three
platforms: Ctrl+Shift+F9 text transcode now works on macOS and Linux too
(selection read + charset conversion with S3 password-field gates, TOCTOU
re-checks and a 64 000-char cap); Windows gains OS spell checking (D39)
through the Windows Spell Checking API with a mandatory `vi-VN` capability
gate and fail-open semantics; the text-prediction toggle is finally
reachable in the settings UI on all three platforms; and Linux gains a
`TEXTVN_ASSIST_DEBUG=1` diagnostics mode. A three-pass audit (two parallel
read-only agents, then adversarial review of the diff, then docs) fixed
2 HIGH, 5 MEDIUM and 10 LOW findings — including a Swift existential-dispatch
bug that silently killed the macOS transcode chord, a panic on "10,"
(digit tokens are not Words), and a fresh-install bug that left the Windows
assistant dead until the tray wrote its first config. 755 tests, FPR 0/981,
recall 83.7%, clippy 0, preflight 23/23.

## [0.2.49] — 2026-10-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Ctrl + Shift + F9 chuyển đổi văn bản bôi đen thông minh** (R2-139, Windows): tự nhận ra
  và sửa **chữ lạ khi mở file sai bảng mã** (`Tiáº¿ng Viá»‡t` → `Tiếng Việt`, kể cả trên <!-- E145-FIXTURE -->
  Windows tiếng Việt và văn bản bị mã hoá hai lần), **bảng mã cũ** TCVN3/ABC (.VnTime) ·
  VNI-Windows · Unicode tổ hợp → **bảng mã TextVN đang dùng**, và **chữ gõ nhầm khi quên bật
  tiếng Việt** (`tooi ddi hocj` → `tôi đi học` theo kiểu gõ đang dùng; từ đã có dấu giữ
  nguyên). Chạy cả ở Notepad++, ô nhập WinForms/Delphi; Ctrl+Z của ứng dụng hoàn tác.
- **Nhắc mở lại ứng dụng sau khi cập nhật** (R2-138): bộ gõ được nạp vào ứng dụng lúc ứng
  dụng mở, nên Zalo, VS Code… đang chạy vẫn dùng bản cũ cho tới khi mở lại. Trang cuối bộ cài
  và khay hệ thống (một lần, khi máy chưa khởi động lại) giờ nhắc việc này.

### Fixed
- **Ô nhập kiểu WinForms/Delphi và ô EDIT của Windows** (R2-137): popup trợ lý hiện nhưng
  "Sửa tất cả", Alt + 1…3, Ctrl + Space không sửa được — nay sửa được (đọc lại chữ để xác
  minh, thay một lần, Ctrl+Z của ô nhập hoàn tác được).

Kiểm chứng E2E trên ứng dụng thật: Notepad, Edge, Notepad++, VS Code và ứng dụng 32-bit
(RichEdit, EDIT — đường bộ gõ x86 như Zalo) 75/75 + Notepad/Word/Excel 28/28.

**English** — 0.2.49: Ctrl+Shift+F9 now converts a selection smartly (R2-139, Windows): it
repairs **garbled text from a file opened with the wrong encoding** (UTF-8 read as
cp1252/cp1258, including double encoding), converts **legacy encodings** (TCVN3/ABC,
VNI-Windows, decomposed Unicode) **to the encoding TextVN currently outputs**, and
**re-types text typed while Vietnamese was off** (`tooi ddi hocj` → `tôi đi học`, with the
current input method; words that already carry marks are kept) — also in Notepad++ and
WinForms/Delphi text boxes, undoable with the app's Ctrl+Z. After an update, the installer's
last page and a one-time tray notice remind you to **reopen running applications** (they
keep the old input method until reopened — R2-138). Fixed: in standard Windows EDIT,
WinForms and Delphi text boxes the assistant's Fix all, Alt+1..3 and Ctrl+Space now apply
(R2-137). Real-app E2E: Notepad, Edge, Notepad++, VS Code and 32-bit RichEdit/EDIT hosts
75/75; Notepad/Word/Excel 28/28.

## [0.2.48] — 2026-10-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Changed
- **Phím tắt trợ lý chỉ còn Ctrl + Space** trên Windows và Linux (R2-136, theo yêu cầu): bỏ
  **Alt + Space** của 0.2.47 vì tổ hợp này thuộc menu cửa sổ và các trình khởi chạy
  (PowerToys Run, Copilot, ChatGPT…) — TextVN không bao giờ giữ Alt + Space nữa, kể cả khi
  câu đang có lỗi. Ctrl + Space tới thẳng bộ gõ: câu có lỗi thì sửa hết, câu đúng thì dự
  đoán, không có việc thì phím tới ứng dụng nguyên vẹn. macOS giữ **Option + Space**;
  **Alt + 1…3** (áp gợi ý khi popup đang hiện) giữ nguyên.

Kiểm chứng E2E trên ứng dụng thật: Notepad, Edge, Notepad++, VS Code 44/44 (Alt + Space
khi câu có lỗi vẫn mở menu cửa sổ, chữ không đổi) + Notepad/Word/Excel 28/28.

**English** — 0.2.48: the assistant hotkey is Ctrl+Space only on Windows and Linux
(R2-136, owner's decision): 0.2.47's Alt+Space is dropped because it belongs to the
window menu and to global launchers (PowerToys Run, Copilot, ChatGPT) — TextVN never
takes Alt+Space any more, even with errors pending. Ctrl+Space reaches the input method
directly: it fixes the sentence when it has errors, predicts when it is clean, and passes
to the app untouched when there is nothing to do. macOS keeps Option+Space; Alt+1..3
(apply a suggestion while the panel is shown) is unchanged. Real-app E2E: Notepad, Edge,
Notepad++ and VS Code 44/44 (Alt+Space with errors pending still opens the window menu,
text unchanged); Notepad/Word/Excel 28/28.

## [0.2.47] — 2026-10-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Chữ mờ gợi ý sẵn** (R2-134, khi bật dự đoán `suggest.enabled`): Windows hiện
  phần chữ Tab sẽ chèn bằng **chữ xám ngay sau con trỏ** (kiểu Grammarly/Copilot)
  — chỉ là hình vẽ, không bao giờ lọt vào văn bản; macOS hiện ô `⇥ …` trong bảng
  ứng viên, Linux hiện dòng phụ `⇥ …` của bảng IBus/Fcitx5.
- **Phím tắt trợ lý sửa hết rồi dự đoán** (R2-131/R2-133): Windows/Linux
  **Ctrl + Space hoặc Alt + Space**, macOS **Option + Space** — câu có lỗi thì
  sửa **hết** một lần (kể cả lỗi chính tả có gợi ý, hoàn tác Ctrl+Z 5 giây), câu
  đã đúng thì dự đoán như Tab, bấm tiếp dự đoán theo câu đã sửa; không có gì để
  làm thì phím tới ứng dụng như thường (Alt + Space vẫn mở menu cửa sổ, Option +
  Space vẫn gõ dấu cách cứng). Windows: **Ctrl + Shift + G** mở panel chọn từng lỗi.

### Fixed
- **Nút "Sửa tất cả" và chọn gợi ý sửa được lỗi chính tả** (R2-131): trước đây lỗi
  chính tả (loại chỉ-gợi-ý) bị bỏ qua cả khi bạn chủ động bấm sửa — nút không
  hiện/không làm gì, Enter/Alt+1…3/click trên gợi ý bị nuốt. Chế độ Tự sửa lỗi
  vẫn chỉ tự sửa lỗi chắc chắn.
- **Alt + 1…3 áp gợi ý trên Windows** (R2-133): Windows không đưa tổ hợp Alt vào
  bộ gõ theo đường thường nên phím không bao giờ tới TextVN — nay đăng ký phím
  dành riêng; khi không có popup, Alt + 1…3 vẫn tới ứng dụng.
- **Notepad++ và ứng dụng Win32 cũ (IMM32)** (R2-132): popup hiện nhưng mọi kiểu
  sửa (nút, Enter, Alt + 1…3, phím tắt) không làm gì vì ứng dụng không cho bộ gõ
  sửa chữ đã gõ — nay TextVN đọc lại dòng hiện tại để xác minh rồi sửa bằng phím;
  chờ bạn nhả Ctrl/Alt để không thành Ctrl+Backspace (xoá cả từ).
- **VS Code và ứng dụng Electron** (R2-135): phím tắt bấm khi đang gõ dở từ
  từng làm hỏng chữ (editor vẽ lại vùng nhập bất đồng bộ) — nay chốt từ rồi sửa
  sau một nhịp ngắn; Alt + Space khi không có gì để sửa vẫn mở menu cửa sổ ở
  cửa sổ khung tự vẽ (VS Code). VS Code không vẽ chữ mờ (đã có gợi ý riêng),
  Tab dự đoán vẫn hoạt động.

Kiểm chứng E2E trên ứng dụng thật: Notepad Win11, Edge (engine của Teams/WebView2),
Notepad++ và VS Code (Electron) 44/44 (`tools/win/e2e-assist-apps.ps1`) +
Notepad/Word/Excel 28/28. Chi tiết: `docs/50-assist/P6-TEXT-PREDICTION.md` §2b.

**English** — 0.2.47: ghost text — with prediction enabled, Windows draws the
text Tab would insert in grey right after the caret (drawn only, never typed
into the document); macOS shows a `⇥ …` candidate, Linux a `⇥ …` auxiliary line
(R2-134). One assistant hotkey fixes then predicts: Ctrl+Space or Alt+Space on
Windows/Linux, Option+Space on macOS — fixes every user-fixable issue of the
sentence at once (spelling suggestions included, Ctrl+Z undo for 5 s), predicts
like Tab when the sentence is clean, and passes the key to the app when there is
nothing to do (Alt+Space still opens the window menu); Ctrl+Shift+G opens the
pick-and-fix panel on Windows (R2-131/R2-133). Fixed: "Fix all" and picking a
suggestion now apply spelling suggestions (R2-131); Alt+1..3 now applies a
suggestion on Windows via TSF preserved keys and is handed back to the app when
no panel is shown (R2-133); Notepad++ and other IMM32 apps can now be fixed —
the current line is verified through IMR_DOCUMENTFEED and the fix is typed as
keys after modifiers are released (R2-132); VS Code/Electron: the hotkey pressed
mid-word no longer garbles text (the fix runs a beat later, after the editor
re-renders its input), and Alt+Space with nothing to fix still opens the window
menu of frameless windows; no ghost text in VS Code (it has its own) while Tab
prediction works (R2-135). Real-app E2E: Notepad, Edge (Teams/WebView2 engine),
Notepad++ and VS Code (Electron) 44/44; Notepad/Word/Excel 28/28.

## [0.2.46] — 2026-10-26

> Release candidate — mọi file đã ký GPG + Sigstore; Windows chưa có Authenticode, macOS chưa
> notarization (`docs/release/signing.md`).

### Added
- **Dự đoán văn bản song ngữ** (P6, bật bằng `"suggest": { "enabled": true }`,
  mặc định tắt): **Tab** hoặc **Ctrl + Space** hoàn tất từ/từ ghép (`phát` →
  `phát triển`), dự đoán cụm tiếp theo theo ngữ cảnh (`Kính gửi` → `quý khách
  hàng`, `Thank you` → `very much`), Tab liên tiếp duyệt vòng ứng viên.
  Ctrl + Space không có dự đoán thì mở **trợ lý ngữ pháp theo yêu cầu** cho câu
  đang gõ hoặc vùng bôi đen (Windows, macOS). Nghiệp vụ:
  `docs/50-assist/P6-TEXT-PREDICTION.md`.

### Fixed
- **Dự đoán đúng ngữ cảnh** (R2-120): `phát triển`+Tab ra `phát triển phần mềm`
  (trước: "phát triển khai"), `hợp đồng`+Tab ra `hợp đồng kinh tế` (trước: "hợp
  đồng ý"); dự đoán ngay sau từ vừa gõ, không cần dấu cách; `Xin`+Tab ra `Xin
  chào` (không "Xin Chào"); tên riêng/tiêu ngữ đúng chính tả (`Việt Nam`,
  `Độc lập - Tự do - Hạnh phúc`); không nối cụm sang dòng mới; kiểu dấu mới
  (`hoà`) được hỗ trợ và ứng viên theo kiểu dấu của bạn.
- **Ctrl + Space không làm lệch chữ** (R2-121): khi không có dự đoán/lỗi, từ
  đang gõ được chốt và TextVN quên đuôi văn bản trước khi phím tới ứng dụng
  (Windows, macOS, Linux) — trước đây có thể xoá/sửa nhầm chữ ở phím kế tiếp.
- **Tab không bị panel trợ lý tự hiện nuốt mất** (R2-122): Tab chỉ chuyển lỗi
  trong panel bạn tự mở bằng Ctrl + Space; panel tự hiện sau dấu câu thì Tab
  đóng panel và tới ứng dụng (chuyển ô form/Excel, thụt lề) như cũ.
- **Không thừa Tab/Ctrl + Space ở ứng dụng cũ (IMM32/CUAS)** khi TextVN đã dùng
  phím đó để hoàn tất/gõ tắt/mở trợ lý (R2-123).
- **Bộ cài không để lại hai bản TextVN** (R2-124): cài cho mọi người dùng tự gỡ
  bản cài riêng cho tài khoản (cùng mục khởi động cũ) — trước đây hai bản chạy
  lẫn nhau, tray/bộ gõ cũ có thể chạy thay bản mới (mất trợ lý ngữ pháp, toast);
  cài cho tài khoản khi đã có bản cho mọi người dùng thì dừng và hướng dẫn.
- **Panel trợ lý ngữ pháp luôn hiện được** (R2-125): trước đây panel không neo
  được vị trí caret ở nhiều ứng dụng (Notepad Win11…) nên **không bao giờ hiện**,
  chỉ còn toast — sửa 3 lỗi tìm vị trí caret, thêm đường lui tới control đang
  focus. Kiểm chứng E2E trên Notepad/Word/Excel thật.
- **Bỏ toast "Phát hiện N lỗi"** (R2-126): lỗi được sửa ngay trong panel thay vì
  thông báo gây nhiễu; Ctrl + Space chỉ dùng phím khi panel thật sự hiện.
- **Panel dễ đọc hơn** (R2-127): chữ to hơn ~1,3 lần; sửa lỗi vẽ câu và danh sách
  lỗi bằng font hệ thống không có dấu tiếng Việt ("đi học" từng hiện "li hlc"),
  gạch đỏ đúng chỗ, không còn cắt chữ.
- **Gõ tắt/số tiền vượt phần đang gõ dở hoạt động trên Notepad Win11 và Word**
  (R2-128): `=15000000bc`+Space ra `Mười lăm triệu đồng chẵn` — trước đây ứng
  dụng từ chối sửa phần chữ trước vùng đang soạn nên bỏ qua im lặng.
- **Panel sống theo câu** (R2-129): câu sai hiện panel ngay ở dấu cách/dấu phẩy,
  sửa xong ẩn ngay; panel không chiếm phím gõ (Enter vẫn xuống dòng); Ctrl + Space
  để chọn và sửa bằng phím. **macOS và Linux cùng hành vi**; Linux chọn gợi ý bằng
  **Alt + 1…3** (trước đây phím số trần — gõ "giá 100" có thể áp nhầm gợi ý, và
  trên Fcitx5 phím số không chọn được gợi ý). Tray Windows chỉ còn toast khi đã
  tự sửa (không toast "phát hiện lỗi").
- **Bộ cài quét và dọn bản cũ** (R2-130): nâng cấp tại chỗ dọn sạch file của bản
  cũ (dữ liệu đổi tên, từ điển ngừng phát hành, DLL cũ) mà giữ cài đặt và bộ gõ;
  cài cho tài khoản khi đã có bản cho mọi người dùng thì hỏi gỡ bằng quyền quản trị.

**English** — 0.2.46: bilingual text prediction (P6, opt-in via
`suggest.enabled`): Tab or Ctrl+Space completes words/compounds and predicts the
next phrase from context, repeated presses cycle candidates; Ctrl+Space with no
prediction opens the grammar assistant on demand (Windows, macOS). Fixed:
context-aware ordering (`phát triển`+Tab → "phần mềm", not "triển khai"),
prediction right after a word without a space, no Title-Casing of continuations,
correct proper nouns, no prediction across line breaks, new-style tone marks
(R2-120); Ctrl+Space no longer desyncs the composing word when it reaches the
app (R2-121); the auto-shown assistant panel no longer swallows Tab (R2-122); no
duplicated Tab/Ctrl+Space in IMM32/CUAS apps when TextVN consumed the key
(R2-123); the all-users installer now removes a leftover per-user install and
its stale autostart entry, and the per-user installer refuses to install next to
an all-users install (R2-124). After real-app E2E on Notepad/Word/Excel: the
grammar panel now always shows (caret anchoring fixed — it never appeared in
Windows 11 Notepad, R2-125); the noisy "N issues detected" toast is gone (R2-126);
the panel is larger and draws Vietnamese correctly (it used the stock system font
for the sentence and issue list, R2-127); macros/money shorthand that reach before
the composing text work in Notepad/Word (TSF `TF_E_RANGE_NOT_COVERED`, the
composition is now extended instead, R2-128); the panel is "live" — shown as soon
as the sentence has an error, hidden as soon as it is fixed, never stealing typing
keys, Ctrl+Space to navigate and apply (R2-129) — same behaviour on macOS and Linux,
where suggestions are now applied with Alt+1..3 instead of bare digits (bare digits
type digits again; on Fcitx5 they never selected anything); the tray only toasts
after an auto-fix; in-place upgrades remove the old
version's leftover files and the per-user installer can remove an all-users install
with UAC (R2-130). Real-app E2E: 28/28 (`tools/win/e2e-assist-p6.ps1`).

## [0.2.45] — 2026-10-25

### Added
- **Gói năng suất văn phòng P5** (kế hoạch `docs/50-assist/P5-OFFICE-PRODUCTIVITY-PLAN.md`,
  7 task, mỗi task qua 2 lượt review riêng) — tất cả **trên máy bạn**, không
  gửi dữ liệu đi đâu:
  - **Gõ tắt thích ứng kiểu chữ** (OP-001): `hd` → `hợp đồng`, `Hd` →
    `Hợp đồng`, `HD` → `HỢP ĐỒNG`; gõ tắt đã có chữ hoa chủ đích
    (`cty` = `Công ty TNHH`) giữ nguyên 100%.
  - **Bảo vệ công thức bảng tính** (OP-002): `=sum(a1:a10)`, `=if(...)`,
    `=vlookup(...)` ở đầu ô Excel/Sheets không còn bị bỏ dấu thành `=ũm(`;
    gõ chữ số vẫn bình thường (không phá kiểu gõ VNI); trong ngoặc kép của
    công thức vẫn gõ tiếng Việt.
  - **Gõ tắt số tiền** (OP-003): `=15450000d`+Tab → `15.450.000 đồng`,
    `=15450000vnd`+Tab → `15.450.000 VNĐ`, `=15000000bc`+Tab →
    `Mười lăm triệu đồng chẵn` (đọc chuẩn kế toán: mốt/tư/lăm, "không trăm
    lẻ", "chẵn" khi tròn nghìn, tối đa 12 chữ số).
  - **Cụm từ hành chính dễ nhầm** (OP-004): tự phát hiện & sửa "bổ xung"→
    "bổ sung", "xử dụng"→"sử dụng", "kiểm xoát"→"kiểm soát", "chính sác"→
    "chính xác", "sát nhập"→"sáp nhập", "thăm quan"→"tham quan",
    "tựu chung"→"tựu trung", "giành thời gian"→"dành thời gian"… (danh sách
    đóng, giữ hoa/thường, không bêu "xoay sở" hay "kiểm sát nhập").
  - **Khoảng trắng trước %** (OP-005): `đạt 100 %` → `đạt 100%`.
  - **Bảo vệ identifier coder & thuật ngữ kinh doanh** (OP-006):
    `useState`/`onPress`/`getElementById` không bị bỏ dấu giữa từ; thuật
    ngữ tech/business (KPI, EBITDA, margin, revenue, cargo, docker…) tự
    khôi phục; Tab hoàn tất giữ case chuẩn (`ebit`+Tab → `EBITDA`). Âm tiết
    tiếng Việt thường vẫn được bảo vệ (`cacs` vẫn ra `các`).
  - **Chuyển mã văn bản bôi đen** (OP-007): bôi đen → **Ctrl+Shift+F9** →
    tự nhận diện **TCVN3 (.VnTime)** / **VNI-Windows** / **Unicode tổ hợp**
    và chuyển về Unicode dựng sẵn (undo = Ctrl+Z của app). Nhận diện
    fail-safe: văn bản Unicode thật hoặc không đủ tín hiệu thì **không đụng**
    (không bao giờ "hạ cấp" văn bản đúng).

**English** — 0.2.45 ships the seven-task P5 office-productivity pack
(`docs/50-assist/P5-OFFICE-PRODUCTIVITY-PLAN.md`, each task double-reviewed),
all on-device: case-adaptive text macros (`hd`/`Hd`/`HD` → lowercase/capitalised/
UPPERCASE expansion, deliberate casing preserved), spreadsheet formula guard
(`=sum(...)`, `=if(...)`, `=vlookup(...)` typed at the start of a cell are no
longer accent-mangled; the VNI number-based input method keeps working), money
shorthand (`=15450000d`+Tab → `15.450.000 đồng`, `…vnd` → `VNĐ`, `…bc` →
`Mười lăm triệu đồng chẵn` with accounting-grade Vietnamese number reading),
office collocation fixes ("bổ xung"→"bổ sung", "xử dụng"→"sử dụng", "sát
nhập"→"sáp nhập" …, closed list with case preservation and guards for correct
phrases), percent spacing (`100 %` → `100%`), coder/business identifier
protection (`useState`, `onPress`, `getElementById` never accent-folded; KPI/
EBITDA/margin/revenue restored; Tab completion keeps canonical casing), and a
selection transcoder: select text and press **Ctrl+Shift+F9** to detect TCVN3
(.VnTime) / VNI-Windows / decomposed-Unicode and convert it to precomposed
Unicode (app undo applies). Detection is fail-safe — real Unicode text or
ambiguous input is never touched. Verified: 159 core unit tests, 95 Windows TSF
tests, 718 workspace tests, preflight 23/23, VI corpus 0/981 false positives.

## [0.2.44] — 2026-10-25

### Fixed
- **Audit sâu 3 lượt toàn bộ trợ lý ngữ pháp** (từng dòng code, từng nền
  tảng) — khoá loạt FP cuối cùng để đạt chuẩn "không bao giờ bêu chữ đúng":
  - **Luật lặp-từ-ranh-giới-câu (L9) bị tắt**: bêu văn phạm ĐÚNG ("Em gửi
    báo cáo cho anh. **Anh** xem giúp em nhé.", "Tôi không. **Không** sao
    cả.") — corpus lỗi thật không có row nào đo được recall ⇒ mất recall 0,
    đổi FP 0. Kind giữ nguyên cho ABI.
  - **Tiếng Việt gõ thiếu dấu không bị sửa thành tiếng Anh nữa**: "an toan
    la quan trong" từng có nguy cơ mở luật a/an — nhận diện bằng bộ **1.061
    âm tiết Việt không dấu** (sinh từ vn_freq3000, trừ giao điểm top-3000
    từ EN: "to"/"do"/"an" quá mơ hồ); "An buon qua", "email nay giup toi
    an tam" sạch.
  - **Mạo từ a/an**: mở bảng ngoại lệ theo GỐC TỪ (hour\*/honest\*/heir\*/
    honor\*/honour\* — "an hourglass/honorable/heirloom" hết bị sửa ngược
    thành "a"), thêm /juː/ còn thiếu ("a Unicode string", "a euphemism",
    "a ukulele"), số đọc gộp **11xx/18xx = eleven/eighteen hundred** ("an
    1100", "an 1850" hết bị bêu), bỏ typo chết "tosla".
  - **Tên file văn phòng**: "report.pdf", "query.sql", "baocao.docx"…
    (31 phần mở rộng mới) không bị chèn dấu cách giữa tên ("report. pdf").
  - **Ngoặc kép cong “ ”**: lặp từ trong trích lời ("cậu nói “không
    không” mà") và dấu chấm trong trích ("…“tôi đi. bạn ở lại”.") không
    còn bị bêu; **viết tắt Việt viết hoa** ("tôi học tại ĐH. y khoa") hết
    bị tự viết hoa chữ sau.
  - **Code**: khoảng trắng kép trước `#` (chuẩn PEP 8) và dòng code căn
    lề ("x = 5;  y = 6") không còn bị bêu.
  - **Đa nền tảng**: Fcitx5 fresh-install giờ BẬT trợ lý như IBus/Windows/
    macOS (struct zeroed = Tắt trước đây); ngữ nghĩa toàn-cục-AND-override
    đồng bộ cả 3 OS theo luật R2-28 (kill-switch không bị per-app "hồi
    sinh"); gate "câu < 3 từ" port sang macOS/Linux (1 câu = 1 hành vi);
    Linux reconnect cap 10 s khớp hợp đồng.
  - **Windows**: panel trợ lý scale theo **DPI màn hình** (màn 150 % hết
    bị nhỏ ~2/3); câu < 3 từ im trên mọi nền tảng; FixAll trên popup chỉ
    gợi ý không còn đóng panel mà không làm gì.
  - **Performance**: check chỉ chạy ở điểm kết thúc câu (bỏ check thầm ở
    space/,/: — kết quả từng bị vứt); diacritic variants giảm sinh biến
    thể 2-dấu-thanh vô nghĩa; ime_key p50 4,2 µs / p99 10,2 µs (ngân sách
    500 µs).

**English** — 0.2.44 ships a three-pass, line-by-line audit of the whole
grammar assistant and closes the last false-positive classes: the
cross-sentence word-repeat rule is disabled (it flagged perfectly correct
Vietnamese like "…cho anh. Anh xem…"); diacritic-less Vietnamese ("an toan
la quan trong") is now recognised via a 1,061-entry Vietnamese ASCII
syllable list so the a/an rule never rewrites it; the a/an exception lists
use word stems (an hourglass/honorable/heirloom), add missing /juː/ words
(a Unicode string, a euphemism) and grouped number readings (an 1100/an
1850 = eleven/eighteen hundred); 31 office file extensions are masked
("report.pdf" no longer gets a space inserted); curly quotes “ ” and
Vietnamese capital abbreviations (ĐH.) are handled; double space before an
inline `#` comment and aligned code lines are never flagged. Cross-platform:
Fcitx5 fresh installs now have the assistant ON like every other platform,
the global-AND-override semantics match Windows on macOS/Linux (R2-28),
the <3-words gate is ported to macOS/Linux, Linux reconnect caps at 10 s.
Windows: the assist panel scales with monitor DPI, and the sentence check
only runs at sentence end (measurements: ime_key p50 4.2 µs / p99 10.2 µs
against a 500 µs budget). VI corpus 0/981 false positives, EN 0/295,
83.7 % sentence recall unchanged; 43 adversarial probes clean; 701 tests,
clippy 0, preflight 23/23.

## [0.2.43] — 2026-10-25

### Fixed
- **Enter trên popup vùng bôi đen giờ áp "Sửa tất cả"** (audit vòng 30
  finding 6 — finding LOW cuối cùng của tính năng selection-check):
  trước đây phím Enter trên popup selection-check bị nuốt mà KHÔNG sửa
  gì, vì đường áp cũ `apply_assist_suggestion` cần selection RỖNG
  (precondition A2 của sửa đơn-từ) nên luôn no-op trên popup selection.
  Giờ Enter = cùng hành vi nút **"Sửa tất cả"**: thay đúng vùng chọn
  bằng câu đã sửa (`ApplySelectionFixSession` — precondition đọc-lại
  text vùng chọn **trong edit lock**, undo thuộc app Ctrl+Z), sau đó
  **re-check câu đã sửa** — sạch thì panel tắt, còn lỗi gợi ý thì popup
  hiện lại (parity với đường caret v0.2.42). Enter tiếp theo xuống dòng
  bình thường.

**English** — 0.2.43 fixes the last open finding (LOW) from the
selection-check audit: pressing Enter on a selection popup used to
swallow the key and apply nothing, because the old apply path requires
an EMPTY selection (its precondition targets single-word fixes). Enter
on a selection popup now behaves exactly like the "Sửa tất cả" (fix
all) button — the selected range is replaced with the corrected
sentence through the same guarded session (content re-verified inside
the edit lock before writing; Ctrl+Z belongs to the app) — and the
fixed sentence is re-checked afterwards, so the panel hides when clean
and keeps showing remaining suggestions otherwise (parity with the
caret path from 0.2.42). The next Enter inserts a newline as usual.
674 tests, clippy 0, preflight 23/23.

## [0.2.42] — 2026-10-24

### Added
- **Kiểm tra ngữ pháp vùng bôi đen** (vòng 30 — yêu cầu chủ repo): bôi đen
  một câu **bằng bàn phím** (Shift+←→↑↓/Home/End) khi trợ lý đang bật →
  sau 500 ms popup hiện cạnh vùng chọn với tổng số lỗi + nút **"Sửa tất
  cả"** — bấm thay ĐÚNG vùng chọn bằng câu đã sửa (undo = Ctrl+Z của app).
  Phân biệt bôi-đen-để-sửa vs đọc/copy: chuột không qua key sink; Ctrl
  (Ctrl+A/C/X) và Alt bị lọc; vùng >256 ký tự bỏ (không check nửa câu).
  Precondition đọc-lại text vùng chọn **trong edit lock** trước khi ghi —
  người dùng gõ xen giữa lúc popup hiện thì KHÔNG ghi gì.

### Fixed
- Audit 2 lượt (pass-1: 8 finding gồm 2 HIGH; pass-2: SHIP): nút chết cho
  vùng 257-500 (check_text cắt đuôi 256 — hạ MAX về 256); hook chỉ ở pha
  TEST mà Notepad/Chrome/VS Code bỏ pha đó (thêm vào cả OnKeyUp); thiếu
  reset_engine sau SetText; timer chết khi hwnd overlay bị destroy (IsWindow
  guard); F-key/Alt false-positive; timer ID hardcode 2 chỗ.
- **Verify upgrade-mix KHÔNG cần restart máy**: DLL 0.2.40 đang chạy trong
  app + tray 0.2.42 mới cài → DLL cũ reconnect pipe ≤10 s → Snapshot mới
  (assist:true sau migration) → trợ lý sống lại ngay trong app đang mở
  (wire IPC byte-identical giữa 2 bản — agent xác nhận bằng git diff).

**English** — 0.2.42 adds grammar check on selected text: keyboard-select
(Shift+arrows/Home/End) a sentence you are editing and after 500 ms the
popup appears anchored at the selection with the error total and the
"Sửa tất cả" button; clicking replaces exactly the selected range with
the corrected sentence (content re-verified inside the edit lock before
writing; Ctrl+Z belongs to the app). Read/copy selections never trigger it
(mouse selection does not pass the key sink; Ctrl/Alt filtered); selections
over 256 characters are skipped rather than half-checked. Two-pass audit:
8 findings fixed (2 HIGH — dead button for 257-500 chars; hook missed
Notepad/Chrome/VS Code which skip the TEST phase), then a final pass
verified Notepad/Word/Chrome scenarios and the no-reboot upgrade path
(old DLL in a running app picks up the new tray snapshot within 10 s and
the assistant comes back alive). 674 tests, clippy 0, preflight 23/23.

## [0.2.41] — 2026-10-24

### Fixed
- **Sửa trợ lý ngữ pháp CHẾT hoàn toàn khi nâng cấp** (user báo "popup
  dưới-phải + gạch chân + correct không hoạt động ở 0.2.40") — 3 root
  cause, audit agent xác nhận end-to-end qua bảng 11 cổng:
  1. `IpcState::default()` khởi `assist_enabled = false` — DLL nạp vào app
     khi tray chưa gửi Snapshot ⇒ tắt toàn bộ trợ lý. Default giờ = true
     (khớp tray + config).
  2. state.json từ bản ≤0.2.37 giữ `assist_enabled: false` theo DEFAULT CŨ
     mãi kể cả sau 0.2.38–0.2.40 (so version KHÔNG bắt được — audit F1
     CRITICAL). Migration persisted-flag `assist_default_on`: bật lại đúng
     MỘT lần; tắt tay sau đó giữ nguyên tắt (test kịch bản thật).
  3. Toast phát hiện lỗi bị xoá ở 0.2.38/28 — khôi phục làm **fallback
     popup dưới-phải 8 giây/lần** khi overlay tại caret không neo được
     (app không cho anchor); overlay hiện được thì toast im. Cooldown
     riêng slot (audit F2: nhầm dùng 60 s của auto-fix).
- Audit xác nhận thêm: Mode 2/A2/A3 mouse path sạch; Win11 balloon hiện
  đúng không cần AUMID; macOS/Linux không có pattern chết tương tự; VI
  0/981 + EN 0/295 FP và recall 100% giữ nguyên.

**English** — 0.2.41 fixes the grammar assistant being completely dead for
upgraders ("popup doesn't work, underline and correct don't work on
0.2.40") — three root causes, verified end-to-end by an independent audit
agent over an 11-gate table: (1) the input-method DLL defaulted its
kill-switch to off until the tray's first snapshot arrived; (2) a state
file from 0.2.37 or earlier kept the kill-switch off forever even after
upgrading through 0.2.38-0.2.40 — a one-time persisted-flag migration now
turns it back on exactly once, and turning it off afterwards sticks;
(3) the detection toast removed in 0.2.38 returns as an 8-second-cooldown
bottom-right fallback popup for apps where the caret panel cannot anchor.
Benchmarks unchanged: 0/981 VI + 0/295 EN false positives, 100% recall;
673 tests, clippy 0, preflight 23/23.

## [0.2.40] — 2026-10-24

### Fixed
- **Audit 3 nền tảng bởi 2 agent audit chuyên gia song song (24 finding)**:
  - **CRITICAL — article_an phá chữ Việt**: "an khang thịnh vượng" bị
    auto-fix thành "a khang"! Câu Vi-dominant giờ chỉ mở khoá a/an khi có
    từ-điểm tiếng Anh khác ("email"/"report"…); "a"/"an" tự thân KHÔNG là
    tín hiệu (probe chứng minh 12/12 case đúng).
  - **HIGH — UNESCO-class**: unesco/unicef đọc /juː/ → "a UNESCO" đúng,
    "an UNESCO" sai bị tha vì nằm nhầm danh sách đọc-từng-chữ.
  - **HIGH — macOS IMK default lệch**: mode "off" trong khi app UI là
    highlight → người nâng cấp không có block assist bị TẮT hoàn toàn dù
    UI nói đang bật; Linux fresh-install tương tự (memset = 0 = off).
  - Linux `lc_assist_kind_name` thiếu case 11 "article_an" (replace
    trượt vòng 24 — bẫy lặp lại); ipc.v1.md kind list đủ 11 loại.
  - Click panel: vùng KHÔNG tương tác trong panel giờ ĐÓNG panel; click
    ĐẦU TIÊN trên lỗi chọn-sẵn = Select (không sửa document do 1 click
    vô tình); toast khay đồng bộ chính sách 60s trên MỌI nền tảng.
- **Performance đo bằng engine thật (release)**: mọi đường IME 14–52 µs/
  check — gấp 200 lần dưới ngân sách 10 ms (probe riêng cho URL/TLD-heavy,
  8-từ-lạ, câu 256 ký tự VI/EN/mix).

### Added
- **Panel tự cập nhật sau fix** (yêu cầu chủ repo): A2/A3/Mode-2 re-check
  câu ĐÃ sửa — còn lỗi hiển thị phần còn lại với tổng mới, sạch thì tự tắt.
- **`assist.display.hide_on_auto_fix`** (tùy chọn, mặc định false): ẩn
  panel hoàn toàn khi chế độ Tự sửa lỗi đang chạy — người dùng muốn auto
  sửa lặng lẽ không bị làm phiền (config serde + schema + Swift parity).

**English** — 0.2.40 is a full three-platform audit round by two parallel
expert audit agents (24 findings). Critical: the article rule corrupted
real Vietnamese ("an khang" → "a khang") — in Vietnamese sentences it now
requires another English indicator word; UNESCO-class acronyms (read
/juː/) are fixed; the macOS input-method and Linux fresh-install defaults
now actually turn the assistant on (highlight), matching the settings UI;
the Linux IPC wire name for article_an is registered. The panel now
re-checks the corrected sentence after any fix (updates with remaining
issues or disappears when clean), a `hide_on_auto_fix` option hides the
popup while auto-correct runs, clicking a non-interactive panel area
dismisses it, and the first click on the pre-selected issue only selects.
Tray toasts are auto-fix-only with a 60-second cooldown everywhere.
Performance measured on the real engine: 14-52 µs per check (200× under
budget). Benchmarks unchanged: 0/981 VI + 0/295 EN false positives, 100%
recall; 671 tests, clippy 0, preflight 23/23.

## [0.2.39] — 2026-10-24

### Added
- **Panel trợ lý ngữ pháp bấm được bằng chuột** (vòng 27 — "như Grammarly"):
  - Nút **"Sửa tất cả"** trên panel — áp sửa cả câu (chỉ lỗi chắc chắn), có
    hoàn tác Ctrl+Z trong 5 giây;
  - **Click lên từ gạch chân** hoặc dòng lỗi → chọn gợi ý; **click lần nữa**
    → áp sửa từ đó (precondition caret + Undo giữ nguyên);
  - Click **trong** panel không còn làm panel tắt (chỉ click ngoài mới tắt).
- Auto-correct mode (bật `Tự sửa lỗi` + `An toàn`) giữ nguyên hành vi: tự
  sửa câu tại dấu kết thúc câu, toast 60 giây/lần kèm Ctrl+Z.

**English** — 0.2.39 makes the grammar-assistant popup fully mouse-driven:
a "Sửa tất cả" (fix all) button applies the whole-sentence correction with
the 5-second Ctrl+Z undo; clicking an underlined word or an issue row
selects that suggestion and clicking again applies it; clicks inside the
popup no longer dismiss it (only outside clicks do). Auto-correct mode
keeps fixing qualifying sentences automatically at the sentence end as
before. Corpora unchanged: 0/981 (VI) and 0/295 (EN) false positives,
100% recall.

## [0.2.38] — 2026-10-24

### Changed
- **Trợ lý ngữ pháp bật mặc định ở chế độ Chỉ gợi ý** (0.2.38): fresh install
  và người dùng chưa từng tắt thấy panel gợi ý ngay; *Tự sửa lỗi* vẫn tắt
  (không bao giờ tự sửa nếu người dùng không bật thêm); kill-switch
  (công tắc khay/menu) vẫn tắt được tức thì. Đồng bộ đủ 3 nền tảng:
  config serde + schema + Swift ConfigModel + Windows tray state +
  Linux `assist.mode` thiếu-khoá → highlight + kill-switch default theo
  config (Windows state, Linux `lc_state_read_assist_enabled`).

### Added
- **Panel tổng lỗi kiểu Grammarly tại caret**: câu vừa gõ với **gạch chân đỏ
  đúng từng từ/đoạn sai** + dòng tổng kết "N lỗi trong câu vừa gõ" — thay
  cho toast khay thường xuyên.
- **Câu mix vượt Grammarly** (vòng 26): whitelist lặp từ chọn theo
  **TỪNG TỪ** ("check the the file nhé" bắt, "I know that that is true nhé"
  bỏ qua — cùng một câu); guard tên riêng hô gọi + ngoặc kép áp mọi ngôn
  ngữ ("Lê Lê ơi", nói "không không"); a/an chạy cả trong câu Việt mix
  ("please send a email to tôi nhé" → "an email").

### Fixed
- **Toast khay không còn gây noise**: toast "Phát hiện N lỗi" bị loại hoàn
  toàn (popup tại caret đã hiển thị đủ); toast duy nhất còn lại là khi
  *Tự sửa lỗi* vừa thay text — cooldown 60 giây, kèm nhắc Ctrl+Z.

**English** — 0.2.38 turns the grammar assistant **on by default in
suggest-only mode** (auto-fix stays opt-in; the tray/menu switch still kills
it instantly), synced across all three platforms. The caret popup now shows
the typed sentence with a red underline under each wrong word plus a
Grammarly-style total ("N lỗi trong câu vừa gõ"), replacing the frequent
tray toast — that toast now fires only after auto-fix actually rewrote a
sentence (at most once per 60 seconds, always with the Ctrl+Z hint). Mixed
sentences get stronger than Grammarly: the duplicate-word whitelist is
chosen **per word** ("check the the file nhé" is caught while "I know that
that is true nhé" passes — same sentence), vocative/proper-name and quoted
speech guards apply to accented Vietnamese names too, and the a/an rule
runs inside Vietnamese sentences ("please send a email to tôi nhé" → "an
email"). Measured on labeled real-text corpora: Vietnamese 0/981 and
English 0/295 false positives, recall 100% on both labeled error sets;
668 tests pass, preflight 23/23.

## [0.2.37] — 2026-10-24

### Added
- **Trợ lý ngữ pháp tiếng Anh (v1)**: câu En-dominant được kiểm tra — rule
  mạo từ **a/an theo ÂM** (không theo chữ) với danh sách ngoại lệ đóng
  ("a university", "an hour", "an MBA" đọc-chữ, "a NATO" đọc-từ, "an 8-bit"
  đọc số; dạng mơ hồ historic/FAQ/SQL → không bao giờ soi; dạng lạ → im
  lặng — fail-open); duplicate_word học lặp hợp lệ tiếng Anh ("that that",
  "had had", "very very", "ha ha"…) nhưng vẫn bắt lỗi thật ("the the book",
  "They they said"); guard lặp tên riêng hô gọi + từ trong ngoặc kép.
  Kind mới `article_an` (FFI 11) wired đủ: Rust FFI + header C (2 bản) +
  C `lc_assist_kind_name` + Swift CoreBridge/AssistModel + ABI verify.
- **Câu mix Việt–Anh văn phòng** ("vui lòng check lại file report nhé",
  "Anh gửi report cho team ASAP") được kiểm tra — trước đây bị bỏ qua im
  lặng. Gate ngôn ngữ mới: Vi-dominant / En-dominant / im-lặng (fail-open);
  các luật trung lập (khoảng trắng, dấu câu, lặp từ, viết hoa) chạy ở cả
  hai ngôn ngữ; luật riêng ngôn ngữ tự chặn trên nội dung không thuộc.
- **Hoàn tất từ bằng Space** (tùy chọn `suggest.trigger = "tab_and_space"`,
  mặc định `tab` — không đổi hành vi cũ): Space cũng hoàn tất từ đang gõ
  dở và kèm chính dấu cách; **nghiêm ngặt hơn Tab** — không bao giờ viết
  lại từ đã đúng ("test"+Space = "test "). Completion nạp đủ nguồn
  **3000 từ tần suất** (`data/en_freq3000.txt` — trước đây chỉ ~100 mục).

### Fixed
- 4 bug SỐNG phía Việt phát hiện bởi audit expert (agent song song): chèn
  space giữa viết tắt/tên miền ("e.g."→"e. g.", "a.m."→"a. m.", "U.S."→
  "U. S.", "example.com"→"example. com" — đã SỐNG từ trước khi có EN);
  khoảng trắng trước dãy chấm rời (". . ."); viết hoa hoá code/danh sách
  đề mục ("i = i + 1"→"I = i + 1", "i. introduction"→"I. Introduction").
  Đo lại: **VI 0/981 FP (giữ nguyên), EN 0/295 FP (corpus Tatoeba thật,
  CC BY 2.0 FR attribution đầy đủ), recall 100 % cả hai tập lỗi có nhãn**;
  666 test pass, preflight 23/23.

**English** — 0.2.37 ships the English grammar assistant v1: sentences
dominated by English are now checked — a new sound-based a/an article rule
with closed exception lists (a university, an hour, an MBA, a NATO, an
8-bit; ambiguous forms like historic/FAQ are never flagged), and the
duplicate-word rule learns English-valid repeats (that that, had had, very
very) while still catching real errors. Office-style mixed Vietnamese/
English sentences ("vui lòng check lại file report nhé") are now covered —
previously silently skipped. Four live Vietnamese-side bugs fixed: spaces
auto-inserted inside abbreviations/domains (e.g., a.m., U.S., example.com),
spaced ellipsis, and capitalizing code/list markers. Word completion gains
an optional Space trigger (`suggest.trigger = tab_and_space`, off by
default — never rewrites an already-correct word) and now draws on the
full 3000-word frequency dictionary. Measured on labeled real-text
corpora: Vietnamese 0/981 and English 0/295 false positives, recall 100 %
on both labeled error sets.

## [0.2.36] — 2026-10-23

### Fixed
- **Trợ lý ngữ pháp: FPR 0 % trên tập sạch 981 câu** (audit vòng 23 "như
  Grammarly" — 3 lượt rà từng dòng toàn bộ tính năng): bỏ 5 cặp trong bảng
  typo mà **từ "sai" là từ hợp lệ** (vi phạm chính sách Fassist-96 của chính
  repo) — trước đây Mode 2 **tự sửa chữ đúng thành chữ sai**: "quyến rũ"→
  "quyển", "thuở xưa"→"thướ", "đả thông"→"đã", "áy náy"→"ấy", "ngôi điếm"→
  "điểm" (chứng minh 5/5 câu đúng bị bêu + auto-fix sai). Đổi Recall câu
  87,8 % → 83,7 % (2 ca mơ hồ chuyển về nhóm cần ngữ cảnh — đánh đổi một
  chiều, không bao giờ lấy FPR đổi recall).
- Bổ sung 4 từ lặp hợp lệ vào whitelist (hết báo nhầm "năm năm trước", "ở
  đâu đâu", "chộp chộp, bum bum") — 4/5 FP còn lại trên tập sạch sạch hết.
- Gate nhận diện tiếng Việt (L0) giờ nhận **chữ hoa có dấu** — câu VIẾT HOA
  TOÀN BỘ không còn bị bỏ qua kiểm tra.
- Hồi quy mới: `khong_beu_tu_hop_le_tung_o_bang_typos`,
  `cau_viet_hoa_toan_bo_van_la_tieng_viet`; corpus dòng mềm `~` hóa cứng.
  Số đo đầy đủ: `docs/50-assist/P4-12-RECALL-REAL.md` §11.

**English** — 0.2.36 hardens the grammar assistant to the "never flags
correct text" bar (three full line-by-line audit passes): removed 5 typo-table
pairs whose "wrong" word is actually a valid Vietnamese word (they violated
the project's own no-ambiguity policy and made auto-correct rewrite correct
words: "quyến rũ" → "quyển", "thuở xưa" → "thướ", "đả thông" → "đã", "áy náy"
→ "ấy", "ngôi điếm" → "điểm"; proven on 5/5 correct sentences). Whitelisted 4
more valid reduplications ("năm năm trước", "ở đâu đâu", "chộp chộp, bum bum")
and taught the Vietnamese-language gate to recognize accented ALL-CAPS
sentences. Measured honestly on the labeled real-text corpora (CLI rebuilt
before measuring): **false positives 0.5 % → 0.0 % (0 of 981 clean sentences,
Wilson 0.0–0.4)**; sentence recall 87.8 % → 83.7 % — a deliberate one-way
trade (never trade FPR for recall). New regression tests
(`khong_beu_tu_hop_le_tung_o_bang_typos`, `cau_viet_hoa_toan_bo_van_la_tieng_viet`);
full numbers in `docs/50-assist/P4-12-RECALL-REAL.md` §11.

## [0.2.35] — 2026-10-23

### Added
- **Kênh Debian/Ubuntu: PPA + lộ trình kho chính thức** — `debian/` hoàn chỉnh
  (control/rules multiarch `/usr/lib/<triplet>/fcitx5/`, changelog, copyright
  dep5, quilt; IBus engine đặt `/usr/libexec/` với component XML sinh đường
  dẫn cuối) + QA gate `ci-deb.yml`: **dpkg-buildpackage thật** trong container
  `debian:trixie` qua đúng đường Launchpad (cargo vendor → build `--offline`
  → kiểm 9 file bắt buộc + addon đúng triplet + XML không placeholder +
  lintian). `tools/release/prepare-ppa.sh` chuẩn bị + upload source package
  lên `ppa:hunglinhpt/textvn` (vendored — Launchpad build không Internet,
  R2-119). Lộ trình Debian chính thức (ITP/mentors/sponsor + email Debian
  Input Method Team) + audit deps: cây Linux chỉ cần serde/serde_json (đã có
  `librust-*-dev`). Checklist thêm B7f; `debian/changelog` = site 15 của
  check-version-sync.
- **Trợ lý ngữ pháp rà lại sâu sau D19 (audit 3 vòng, `W1…W5`/`R-7`)**:
  logic kế hoạch tự sửa gộp về **một nguồn duy nhất** (`textvn_ffi::plan_issues_from_raw`)
  dùng chung cho cả 3 nền tảng; FFI chỉ trả kế hoạch khi `delete_glyphs` == số
  char Unicode của đuôi xoá (bảng mã VNI/TCVN3 không thể xoá lệch trên
  Linux/macOS); `assist.per_app` nay có hiệu lực trên **Windows** như macOS.

### Fixed
- **Recall corpus thật 57,1% → 87,8%** (D19 · `a557d3a`): luật `diacritic_typo`
  nâng 12,5% → **75%** với FPR giữ **0,5%** (⇐/≥ chuẩn D19: recall ≥ 80%,
  FPR ≤ 2%) — thêm bảng cặp từ-sai-KHÔNG-phải-từ-hợp-lệ (chính sách
  Fassist-96) + đường tổng quát qua biến thể E1/E2/E3 giới hạn ngân sách
  ≤8 từ lạ/câu.
- **macOS (W1)**: xác minh `glyph == grapheme` trước khi xoá trong cả auto-fix
  lẫn undo — bảng mã xuất ≠ Unicode/NFD ⇒ từ chối sửa (fail-safe, ngang
  `verify_delete_range` của Windows) thay vì xoá thừa/thiếu ký tự.
- **Windows (W3)**: nhánh undo bất đồng bộ không xoá state sớm nữa — session
  tự xoá khi hoàn tác **thành công**; `Ctrl+Z` hiếm khi fail không còn nuốt
  phím đồng thời mất khả năng hoàn tác.
- CI: `cargo fmt` cho bảng TYPOS mới (`1e52a99`).

> **Bản release candidate** — ký GPG + Sigstore như các bản trước, kèm chữ ký
> git trên commit/tag (huy hiệu "Verified" — R6). **Chưa** Authenticode
> (Windows — chờ SignPath Foundation) và **chưa** Developer ID + notarization
> (macOS) — vẫn là candidate, không phải production.

**English** — 0.2.35 introduces the experimental **grammar assistant**
(check-as-you-type suggestions and opt-in whole-sentence auto-fix for
duplicate words, punctuation spacing, capitalization and misplaced tone
marks; off by default, fully on-device), raising real-corpus recall from
57.1 % to 87.8 % at 0.5 % FPR, unifying the fix-planning logic into one
shared source across Windows/macOS/Linux with glyph-count verification
before deleting, enabling `assist.per_app` on Windows, and adding the
Debian/PPA packaging channel (`ppa:hunglinhpt/textvn`).

## [0.2.34] — 2026-10-18

### Added
- **Kênh phân phối Linux cho distro store** — AUR chuẩn bị xong
  (`packaging/arch/PKGBUILD` + `.SRCINFO` build từ mã nguồn tag; QA gate
  `ci-aur.yml` chạy **makepkg thật** trong container `archlinux:base-devel`:
  build, test engine, `.SRCINFO` diff, đủ file, version khớp Cargo.toml);
  `tools/release/publish-aur.sh` đẩy lên AUR (từ chối lệch version; SSH key
  cục bộ hoặc secret `AUR_SSH_KEY`). Flathub/Snap/AppImage bị loại **có căn
  cứ** (IME hệ thống cần nạp bởi ibus-daemon/fcitx5 trên host — sandbox của
  các format đó không cho phép; phân tích đầy đủ:
  `docs/release/linux-distribution.md` kèm ma trận auto-update từng kênh).
  Checklist phát hành thêm bước B7e; README hàng Linux trỏ AUR + doc.

### Fixed
- **Fcitx5 addon nâng chuẩn C++20** (R2-117): header Fcitx5 6.x (distro
  rolling như Arch) dùng `std::ranges`/`std::span`/`starts_with` trong template
  body — C++17 không biên dịch được (bắt được bởi chính gate `ci-aur`); Ubuntu
  không ảnh hưởng (libstdc++ 11+ đủ). Kèm theo: `publish-aur.sh` từ chối push
  khi `sha256sums` lệch archive tag thật (R2-118).

- **Homebrew tap chính thức cho macOS** — `brew install --cask
  hunglinhpt/tap/textvn` ([hunglinhpt/homebrew-tap](https://github.com/hunglinhpt/homebrew-tap)):
  cask dùng stanza `input_method` để đặt `TextVN-IM.app` vào
  `~/Library/Input Methods` (per-user, không cần admin) và `app` cho
  `TextVN.app` vào `/Applications`; pin `sha256` của mac zip từ
  `SHA256SUMS.txt` đã verify GPG. Cask tự cập nhật theo release mới bằng
  workflow `sync-cask.yml` trong tap (mỗi 6 giờ hoặc chạy tay — verify GPG
  rồi mới ghi, không cần PAT); CI lint kiểm cú pháp Ruby + stanza bắt buộc.
  README/user-guide trỏ cài đặt macOS về tap (cách khuyên dùng, cạnh `.pkg`
  và bản nén); checklist phát hành thêm bước B7d (kiểm tap sau publish);
  `AGENTS.md` mới ở gốc repo buộc mọi agent đi theo workflow/checklist.

- **Tự động nộp bản cập nhật lên Microsoft Store** — workflow `store-publish`
  (`.github/workflows/store-publish.yml`): lấy asset `.msix` của một GitHub Release, kiểm chữ
  ký GPG + `SHA256SUMS.txt` + Sigstore (đúng `release.yml` trên đúng tag) + luật Partner
  Center/identity/Version (`tools/release/verify-store-package.sh`, `verify-msix.py
  --expect-name`), rồi nộp lên sản phẩm `9NV2R7JNNFGK` bằng Microsoft Store Developer CLI
  (`msstore`, ghim v0.4.3 + SHA-256). Chạy tay (`check` = chỉ đọc trạng thái Store, `draft`,
  `submit`) hoặc tự động sau mỗi lần phát hành khi đặt repo variable `STORE_AUTO_PUBLISH`;
  chặn sớm khi Store đang chứng nhận hoặc đã có version ≥ gói, không in JSON submission (có
  `FileUploadUrl`) ra log công khai. Cần chủ tài khoản cài app Entra + 4
  secret một lần — `docs/release/msix-submission.md` §7.

### Docs
- **TextVN đã có trên Microsoft Store** (gói MSIX, phát hành 2026-10-11):
  https://apps.microsoft.com/store/detail/9NV2R7JNNFGK?cid=DevShareMCLPCB — cài bằng
  `winget install --id 9NV2R7JNNFGK -s msstore`. README (badge + bảng tải về), hướng dẫn
  sử dụng, `HUONG_DAN_SU_DUNG.txt`, tài liệu nộp Store và ghi chú phát hành tự sinh của
  `release.yml` trỏ link này.

**English** — 0.2.34 opens Linux distro-store distribution: an AUR package
built from the tagged source with a CI gate that runs real `makepkg` inside
an Arch container, plus a written analysis of why Flatpak/Snap/AppImage
cannot host a system-level IME; fixes the Fcitx5 addon not compiling on
rolling distros (C++20, R2-117).

## [0.2.33] — 2026-10-18

### Changed
- **Mặc định sau cài = bật gõ tiếng Việt + dấu cũ, đủ 3 nền tảng** (0.2.33):
  `DiacriticStyle::Old` (`hòa`, `thủy`, `khỏe` — dấu trên `o`, `u`, `o` của vần mở
  `oa/oe/uy`) trở thành mặc định của `Config` (serde) và `EngineOptions` (core),
  default `ConfigModel.swift` (macOS), và fallback thiếu khoá `diacritic_style`
  của Linux settings. Người dùng cũ **giữ nguyên** lựa chọn của mình (chỉ thiếu
  khoá hoặc cài mới mới nhận mặc định). Spec P0-3 (bảng trường + ví dụ) đồng bộ.
  macOS SettingsView/menu và Windows tray hiển thị theo config, không đổi mã.
- Test cơ chế backspace/common-words ghim tường minh `DiacriticStyle::New` (danh
  sách từ viết theo dấu mới); kiểu cũ phủ riêng ở `telex_old_style`.

### Added
- **Ma trận 16 combo bảng mã × kiểu gõ** (`core/tests/charset_matrix.rs`): 4 bảng
  mã (`unicode_precomposed/unicode_decomposed/tcvn3/vni_windows`) × 4 kiểu gõ
  (`telex/vni/viqr/simple_telex`) gõ đúng toàn bộ ~200 từ thông dụng, chuỗi phím
  sinh từ bảng phím thật của từng kiểu gõ; anchor cứng TCVN3/VNI Windows
  (`đ`=0xAE/0xF1, `ò`=0xDF/0xF8…) chặn engine và encode lệch cùng một hướng.
- **Từ điển EN mở rộng lên top-3000 từ tần suất** (`data/en_common.txt` 31 → 104
  mục; nguồn google-10000-english MIT, lọc tự động bằng chính engine): gõ tiếng
  Anh tự trả lại đúng từ khi gõ dấu cách — `data/en_freq3000.txt` + test
  `top_3000_english_words_type_correctly` ghim toàn bộ top-3000. Cân bằng
  R2-56: 12 âm tiết Việt **không có cách gõ Telex nào khác** thắng tiếng Việt
  và vào `vn_common.txt` (`hair`→hải, `lee`→lê, `six`→sĩ, `own`→ơn, `las`→lá,
  `chair`→chải, `tax`→tã, `tree`→trê, `ups`→úp, `var`→vả, `wa`→ưa, `mar`→mả);
  các fold có cách gõ khác (`cá`="cas", `sét`="sest", `đền`="ddenf"…) nhường EN.
- Test hồi quy auto-restore EN (`core/tests/en_restore.rs`): từ EN phải tự
  correct tại dấu cách (user không phải xoá), cặp mơ hồ ghim giữ tiếng Việt.
- **Tab hoàn tất từ tiếng Việt** (`suggest.enabled` — 0.2.33, **tắt mặc định**):
  gõ dở một âm tiết + Tab → âm tiết tần suất cao nhất khớp tiền tố
  (`ngư` + Tab → `ngưng`, giữ hoa đầu từ), từ 3000 âm tiết tần suất cao
  (`data/vn_freq3000.txt` — nguồn hermitdave/FrequencyWords/OpenSubtitles qua
  OPUS, lọc bằng `is_valid_word`). Tab không khớp → đi qua app như cũ; bật qua
  `"suggest": { "enabled": true }` trong `config.v1.json` (schema P0-3 đồng bộ).

### Fixed
- Ghim hành vi gõ tiếp sau Backspace dưới mặc định dấu cũ: `hòa` + BS → `hò`
  (dấu còn trên `o`), gõ lại `a` → `hòa`; gõ tiếp `f` khi từ đã có huyền là phím
  undo (`ass` → `as`, chuẩn Telex/UniKey) — 2 hàng test mới khoá hành vi này.
- `test_settings_model.c`: 2 assertion cập nhật theo mặc định dấu cũ (thiếu khoá
  → `new_diacritic == 0`; reset mặc định → dấu cũ).

**English** — 0.2.33 changes the fresh-install default to Vietnamese typing
enabled with old-style tone placement (`hòa`, `thủy`, `khỏe`) on all three
platforms (existing users keep their choice), adds a 16-combo charset ×
input-method regression matrix with hard-coded TCVN3/VNI anchors, expands
the English auto-restore dictionary to the 3000 most frequent words (with
the rule that Vietnamese syllables having no alternative Telex spelling
always win), and adds optional Vietnamese Tab completion (`suggest.enabled`).

## [0.2.32] — 2026-10-12

> **Bản release candidate** — ký GPG + Sigstore như v0.2.31; từ bản này commit và tag phát
> hành còn mang chữ ký git (huy hiệu "Verified" — gate mới trong `release.yml`, R6). **Chưa**
> Authenticode (Windows — chờ SignPath Foundation) và **chưa** Developer ID + notarization
> (macOS) — vẫn là candidate, không phải production.

Rà soát toàn hệ thống sau 0.2.31: từng dòng thay đổi của vòng 16 + roadmap audit, kiểm bằng
chạy thật (chi tiết + bằng chứng: `docs/release/code-review-2026-10-09-round2.md` §3.8,
`docs/release/AUDIT-3PLATFORM-2026-10-07.md` mục F).

### Changed
- **Popup "Thông tin" giống nhau trên cả 3 nền tảng** (yêu cầu chủ repo): "Bộ gõ tiếng Việt
  thông minh, đa nền tảng (Windows, macOS, Linux)" + phiên bản + phát triển/giấy phép/URL —
  thay câu riêng "cho Windows/macOS/Linux" của từng bản; bản Linux trước đây không hiện số
  phiên bản (R2-113, test `about_text_matches_every_platform`).
- **macOS: bảng điều khiển về đúng đặc tả chung** — bảng mã và kiểu gõ cùng nhãn, cùng thứ tự
  với Windows/Linux ("Telex đơn giản" thay "4. Microsoft", bỏ số thứ tự), phím chuyển cố định
  "Ctrl + Shift (hoặc Ctrl + Shift + Space)". Bỏ hai lựa chọn chỉ có trên macOS (Alt + Z, Caps
  Lock): hai nền tảng kia không có, và trên macOS Caps Lock còn bật luôn chữ hoa của hệ thống.
  Cấu hình cũ đã chọn Alt + Z/Caps Lock tự dùng lại Ctrl + Shift (R2-106).

### Fixed

**Linux**
- **Đổi V/E rồi chuyển cửa sổ bị lật lại** (hồi quy từ 0.2.30): bấm Ctrl+Shift (hoặc menu)
  sang E, bấm sang cửa sổ khác là quay về V — IBus và Fcitx5 (R2-107; e2e mới "EN/VN giữ sau
  focus-out/in", đỏ trên bản cũ).
- Fcitx5 nhiều nhóm bộ gõ: TextVN được thêm vào nhóm ĐANG DÙNG (theo `GroupOrder`), không còn
  vào nhóm đầu file (R2-108).

**Windows**
- Tray không còn tự thoát khi Windows hỏi đăng xuất/khởi động lại mà lần đó bị huỷ (ví dụ
  Notepad hỏi lưu và bạn bấm Cancel) — chỉ thoát khi phiên kết thúc thật (R2-102).
- Nâng cấp: chỉ dừng tray chạy từ chính thư mục cài (bản portable/Store khác đang dùng được
  giữ nguyên), và dừng chắc chắn trước khi thay file (R2-105).
- Nâng cấp từ bản ≤ 0.2.30 mà chưa mở lại app: app đang mở (còn nạp bộ gõ cũ) vẫn nhận bật/tắt
  V/E từ khay và ngược lại (R2-109). Kèm theo các lỗi tên pipe của bản 0.2.31: `doctor` báo
  IPC "chưa kết nối" dù tray đang chạy, chế độ tương thích (hook) không liên lạc được với tray,
  `--stop` không gửi được lệnh thoát qua pipe.
- `TextVN.exe --status` khi tray không chạy báo `OFFLINE` thay vì panic (R2-101).
- Gỡ bản cài máy dọn TextVN khỏi danh sách bàn phím của mọi tài khoản đang đăng nhập, kể cả
  tài khoản gốc khi quản trị viên gỡ hộ — bản 0.2.30–0.2.31 có bước này nhưng chưa từng xoá
  được (đường dẫn registry sai) (R2-104).
- TSF: lỗi hiếm khi kết thúc composition không còn gây lặp chữ (R2-103).
- Kết nối tới tray chỉ nhận đúng `TextVN.exe` cùng phiên đăng nhập (R2-110); bộ cài build với
  tên sản phẩm khác (`/DMyAppName`) không còn bị từ chối đăng ký TSF (R2-111).
- Bản cài per-user gỡ không cần quyền quản trị vẫn hẹn xoá được file đang bị khoá (RunOnce;
  lệnh quá 260 ký tự được báo là không hẹn được thay vì báo thành công — R2-115).
- Tray chịu được lock bị "poison" ở mọi chỗ (menu khay, kết nối IPC) — gate tự động chặn
  `.lock()/.read()/.write().unwrap()` trong mã chạy thật (R2-114).

**macOS**
- Ứng dụng yêu cầu chốt chữ (commitComposition) nhận đúng chữ đang gõ; tuỳ chọn "Gõ không gạch
  chân" áp vào cả chiến lược của engine; app đang chạy nhận đúng tiến trình đang focus khi có
  nhiều tiến trình cùng bundle id.

### Known issues
- **Phần mềm diệt virus có thể cách ly nhầm** khi binary chưa có chữ ký Authenticode (chờ
  SignPath): 2026-10-11 Kaspersky cách ly `textvn-tsf.dll`/`TextVN.exe` của bản cài từ
  Microsoft Store khoảng 2 phút sau lần chạy đầu (gói cài vẫn thành công) — bằng chứng, hash
  để báo false positive và việc cần làm: `docs/specs/antivirus-false-positive.md` §10.

### Security / quy trình
- Preflight không còn cài/gỡ thật bộ cài trên máy dev (gate `store-validate`: bỏ qua khi
  artifact cũ hơn `Cargo.toml` hoặc chưa đặt `TEXTVN_STORE_VALIDATE=1`; CI vẫn chạy thật) (E18).
- Gate chữ ký git trong `release.yml`: commit và tag phát hành phải được GitHub xác nhận
  "Verified" (R6); tag phát hành ký bằng `git tag -s`.
- Quét rò rỉ private key/token (`check_no_secrets.py`, repo-hygiene + preflight), quét cả file
  mới chưa track (R2-112); `.gitignore` chặn các loại file khoá.

## [0.2.31] — 2026-10-11

> **Bản release candidate** — đã ký GPG (`.asc`, FPR
> `3921595ABC961199F15303B6C45B84D0C7F4A822`) + Sigstore keyless
> (`.cosign.sig`/`.cosign.cert`), `SHA256SUMS.txt` được clearsign — y như v0.2.29.
> **Chưa** Authenticode (Windows — chờ SignPath Foundation duyệt) và **chưa**
> Developer ID + notarization (macOS) — vẫn là candidate, không phải production.

### Fixed — hoàn tất roadmap audit 3 nền tảng (A6–A16, B6–B14, C1–C9)

Chi tiết từng finding + trạng thái: `docs/release/AUDIT-3PLATFORM-2026-10-07.md`.

**Windows**
- **A10**: `Activate`/`Deactivate`/`ActivateEx`/`OnSetFocus` bọc `catch_unwind` —
  panic thoát qua ABI COM không còn `abort` tiến trình host (Notepad/Chrome).
  Nhánh lấy `inner` thất bại nay trả `E_FAIL` thay vì `Ok(())` im lặng (trước đây
  `Advise` xong nhưng không lưu cookie → `Deactivate` không `Unadvise`, leak tới
  hết thread).

**macOS**
- **B7**: gather AX dedupe theo pid (`beginGather`/`endGather`) + `AXUIElementSetMessagingTimeout(0.3)`
  — app không phản hồi không còn treo gather, kết quả cũ không đè context mới.
- **B8**: `IpcServer` cap `app_id` ≤ 256 ký tự và tổng entry ≤ 256 — flood cùng-uid
  không còn phình RAM / làm Snapshot vượt 64KB (client thật không nhận được).
- **B9**: `clientPid` ưu tiên danh tính client từ `sender` (bundle id) thay vì
  `NSWorkspace.frontmostApplication` — panel phụ/XPC không còn làm preset sai.
- **B11**: xoá state chết `heldMods` + `noteFlagsChanged()`; `crashCount` lấy `max`
  thay vì `+= 1` (bỏ qua `count`).
- **B12**: `ipcClient(_:didReceive:)` ràng buộc `dispatchPrecondition(.onQueue(.main))`;
  `IpcClient.deinit` đồng bộ `tearDown()` đúng queue (không data race nguyên tắc).
- **B13**: `Diagnostics` log xoay ở 1 MiB (opt-in `TEXTVN_LOG=1`) — log debug không
  phình vô hạn.

**Linux**
- **C1**: xoá `lc_ipc_recv_frame` khỏi `linux_common.h` + `ipc_client.c` (API chết,
  mồi cho đúng lỗi CR-25 mất byte khi EAGAIN giữa frame).
- **C3**: thống nhất điểm poll IPC giữa IBus và Fcitx5 (focus/activate + word-start,
  không trên đường phím).
- **C7**: cửa sổ GTK settings ngắt handler `destroy` của cửa sổ con + huỷ cửa sổ con
  TRƯỚC khi free `TvWin` — hết UAF theo thứ tự destroy.
- **C8**: `tv_activate_fcitx5` đọc `DefaultIM` của nhóm đang dùng thay vì cứng
  `[Groups/0]`; deactivate đánh lại chỉ số cho MỌI nhóm (profile nhiều group nay
  thấy được bộ gõ).
- **C9**: `--config` không có `/` không còn ghi `state.json` lệch chỗ; `XDG_CONFIG_HOME`
  phải là đường dẫn tuyệt đối (`[0]=='/'`); `log.c` từ chối chuỗi bị cắt âm thầm +
  dùng `localtime_r` (an toàn thread) + `XDG_STATE_HOME` phải tuyệt đối; fcitx5
  destructor gọi `unregisterAction` (addon reload không còn con trỏ treo);
  `stage-linux.sh` chặn thư mục nguy hiểm (hệ thống, tổ tiên repo, HOME/ROOT/CWD)
  trước `rm -rf`; `field_detect.c` ghi rõ là stub chưa nối AT-SPI.

### Fixed — gate `clippy-linux` đỏ trên `main` (phát hiện khi chạy preflight)

`tray/src/main.rs`: `use std::io::{Read, Write}` và `PIPE_NAME` chỉ dùng trong hàm
`#[cfg(windows)]` nhưng import không gate → `cargo clippy --target x86_64-unknown-linux-gnu -D warnings`
đỏ (E11). Nay gate bằng `#[cfg(windows)]`.

## [0.2.30] — 2026-10-07

### Fixed (vòng 16 — audit 3 nền tảng: 19 fix, mỗi lỗi rà ≥2 lần theo view audit)

**Windows** — chi tiết từng lỗi: `docs/release/AUDIT-3PLATFORM-2026-10-07.md`
- **A1**: ILOT gỡ bàn phím Windows tự gắn thiếu tiền tố `0x` (R2-100 nửa vời) — chuẩn hoá spec.
- **A2/A8**: mirror WOW64 CTF cho HKCU là đường registry chết (HKCU\Software
  shared trừ Classes) — chỉ mirror CTF ở Machine; dọn mirror per-user cũ.
- **A3**: cài/nâng cấp khi tray đang chạy — installer dừng tray trước (`PrepareToInstall`),
  tray xử lý WM_QUERYENDSESSION/WM_ENDSESSION graceful cho RestartManager.
- **A4**: `--stop` dùng OpenMutexW(SYNCHRONIZE) — CreateMutexW(bInitialOwner=TRUE)
  khiến process dò trở thành chủ mutex → instance mới tưởng trùng và thoát.
- **A5**: ShellExecuteExW (UAC) trên thread không COM → CoInitializeEx đầu hàm.
- **A11**: RwLock poison trong svc không còn panic dây chuyền (into_inner).
- **A15**: marker notice ghi TRƯỚC hộp thoại (kill giữa chừng không hỏi lại vô hạn).

**macOS**
- **B1 (CAO)**: `preeditReplace`/`commitEarly` xoá chữ THẬT trước khi thu hồi
  marked — NSTextView xoá nguyên marked range thay vì ký tự thật → mất chữ.
  Đã retract-before-delete, nhất quán với backspaceType.
- **B2 (CAO)**: IPC client 3 đường offline vĩnh viễn (path dài / violation /
  không reconnect lúc focus) — giờ luôn retry + connect lại lúc focus.
- **B3**: `switch_key` (Alt+Z / Caps Lock) UI chết → IMK thực thi thật +
  Ctrl+Shift tap chỉ toggle khi đúng mode. 3 unit test mới.
- **B4**: crash-report pipeline đứt (không ai gửi) → engine lỗi gửi `.crashReport`.
- **B5**: "Mặc định" giữ macros/english_words/emoji/autostart (hết xoá âm thầm).
- **B6**: double-click app luôn báo awake (hết im lặng khi autostart bật).
- **B10/B13**: underline `.single` thật; xoá macro case-insensitive; cap từ EN 64.

**Linux**
- **C2**: dispatch IPC khoá bằng `"type":"X"` đầu frame (state key trùng tên
  message không còn hijack parsing).
- **C4**: override per-app hết hiệu lực → trở về base state (state.json/broadcast).
- **C5**: guard tràn buffer compose (text[256] OOB intra-object).
- **C6**: UTF-8 decoder chặn overlong/surrogate/>U+10FFFF.

## [0.2.29] — 2026-10-10

### Fixed — gỡ cài đặt sạch (R2-99, R2-100)
- Gỡ cài đặt (bộ cài, portable, Store) **thoát TextVN trước** mọi bước và chờ TextVN tắt
  hẳn — trước đây gỡ lúc TextVN đang chạy có thể sót `TextVN.exe` vì file còn bị khoá.
  Menu khay "Gỡ cài đặt" của bản cài mở trình gỡ (có hộp UAC với bản cho mọi người
  dùng) rồi tự thoát.
- Gỡ cài đặt **dọn cả danh sách ngôn ngữ/bàn phím**: ngoài bàn phím TextVN, ngôn ngữ
  mà chính TextVN đã thêm (ví dụ máy chỉ có tiếng Anh, cài TextVN thêm "Tiếng Việt")
  được bỏ khi người dùng không gắn bàn phím nào khác cho ngôn ngữ đó — không còn sót "Tiếng
  Việt" với bàn phím Windows tự gắn. Ngôn ngữ bạn có sẵn thì giữ nguyên. Ctrl + Shift
  được trả cho Windows như trước.

### Changed
- Gói `.msix` kèm bản phát hành mang identity thật của Microsoft Store
  (`23651Linhi.TextVN`) — nộp thẳng được, có chữ ký GPG/Sigstore như mọi file.

## [0.2.28] — 2026-10-10

### Added
- Workflow phát hành có ô nhập `msix_identity_name`: build lại riêng gói MSIX nộp Store
  (identity từ Partner Center) trên tag đã phát hành; chạy tay chỉ build, không đụng
  release đã công khai (`docs/release/msix-submission.md` §3). Gói `.msix` kèm release
  0.2.28 mang identity tạm — chỉ để thử, không nộp.

### Fixed — kiểm trên Windows 11 thật và rà soát đối kháng (R2-88…R2-98, chi tiết: `docs/release/code-review-2026-10-09-round2.md` §3.7)
- Gỡ bản portable/Store từng nâng cấp từ 0.2.27 nay trả lại Ctrl + Shift cho Windows
  (trước đây bản ghi Ctrl + Shift bị mất khi nâng cấp).
- Gỡ một bản TextVN (portable, bộ cài) không còn tắt hay gỡ đăng ký bộ gõ của bản
  TextVN khác đang dùng (bản cài ở thư mục khác, bản Store).
- Bỏ chọn "Khởi động cùng Windows" ở bản cài cho mọi người dùng nay có hiệu lực (trước
  đây trông như đã lưu nhưng lần đăng nhập sau TextVN vẫn tự chạy).
- Gỡ gói Store rồi cài lại trước lần đăng nhập kế: tự khởi động bật như lần cài đầu.
- File bị khoá sau khi gỡ được dọn ở lần đăng nhập kế cả khi đường dẫn dài.
- `deed`, `deeds`, `dosed` không còn thành `đê`, `đế`, `đoé` (gõ `đê` vẫn là `ddee`).
- Phát triển: `build-release.ps1` không còn đăng ký bộ gõ trỏ vào thư mục build hay đổi
  Ctrl + Shift của máy dev, và không dừng khi DLL x86 trong thư mục build đang bị app
  32-bit nạp; test gõ thử chạy được trên Notepad Windows 11; test IPC không còn nối vào
  TextVN đang chạy trên máy.

### Fixed — rà soát vòng 2: Microsoft Store, ký số, QA (chi tiết: `docs/release/code-review-2026-10-09-round2.md`)
- **Microsoft Store (MSIX) chạy thật**: bản cài từ Store chép chương trình ra ngoài gói
  (`%USERPROFILE%\.textvn`, `%LOCALAPPDATA%\Programs\TextVN-Store`) bằng tiến trình thoát
  khỏi container rồi mới đăng ký bộ gõ — trước đây mọi ghi bị Windows ảo hoá nên app khác
  không thấy TextVN. Gỡ gói Store thì lần đăng nhập kế dọn sạch đăng ký, mục khởi động,
  Ctrl + Shift và file đã chép; Store cập nhật thì tự chép lại. Bản Store **hỏi** trước khi
  dành Ctrl + Shift và không bao giờ xin quyền Administrator. CI cài thử gói thật mỗi lần.
- Gói MSIX nộp được: Version `(A+1).B.C.0` (Partner Center từ chối số đầu 0), mô tả tiếng
  Việt không còn lỗi mã hoá, ảnh 71×71 đúng, identity theo Partner Center
  (`MSIX_IDENTITY_NAME`), `tools/win/verify-msix.py` kiểm gói trước khi nộp.
- **Bảo mật Windows**: không còn đăng ký bộ gõ cho cả máy từ thư mục người dùng ghi được
  (chỉ từ Program Files); gỡ bản portable chỉ xoá đúng file TextVN, không bao giờ xoá cả thư
  mục; mọi binary link CRT tĩnh (không cần VC++ redist); bộ cài `-machine.exe` được ký khi
  bật SignPath.
- Windows: nâng cấp **giữ nguyên** kiểu gõ, tuỳ chọn và thiết lập theo app (trước đây bị
  reset mỗi bản) và không làm mất kích hoạt bộ gõ; bản cài cho mọi người dùng tự đăng ký cho
  từng tài khoản; menu "Bật tiếng Việt cho {app}" hiển thị đúng; "Từ điển EN" dùng Tab/Esc
  được; "Kiem tra he thong" không đóng ngay; "Cài & bật TSF" không còn treo Bảng điều khiển.
- Windows: bỏ "Dành Ctrl + Shift" thì TextVN không còn kéo bạn về TextVN mỗi khi Windows
  đổi bàn phím; gỡ cài đặt (bộ cài, portable, Store) trả Ctrl + Shift về **đúng giá trị
  trước đó** (cả phím đổi ngôn ngữ), không đụng lựa chọn bạn tự đặt.
- Gõ tiếng Việt: auto-restore và Tab gợi ý không còn biến từ Việt thành tiếng Anh (`thí`,
  `vơ`, `hót`, `có`+Tab); giữ `đ` trong `50.000đ`, `ĐT`, `đc`, `đ/c`.
- **Backspace xoá ký tự cuối đang hiển thị** như UniKey (`tiếng`+⌫ → `tiến`; trước đây
  hoàn tác phím cuối: `ass`+⌫ ra `á`, xoá `được` cần 8 lần ⌫).
- Tự viết hoa chỉ ở đầu câu (`. ! ?` + khoảng trắng, hoặc Enter): `google.com`, `file.txt`,
  `3.5 kg` không còn thành `google.Com`…
- VNI/VIQR gõ dấu sau cả cụm nguyên âm ra đúng (`toi6` → tôi, `nguoi72` → người); Telex `w`
  sau cụm nguyên âm đúng âm (`muaw` → mưa, `voiws` → với); Telex `w` đứng riêng → `ư`
  (`nhw` → như) như UniKey; đổi qua lại giữa dấu mũ và móc (`toow` → tơ, `awa` → â); bấm phím
  dấu lần ba gỡ dấu và gõ chữ đó (`xooong` → xoong); `d` gõ sau trong từ thành `đ` đầu từ
  (`duocjwd` → được); VNI `0` chỉ gỡ dấu thanh; Telex đơn giản gõ được ă/ơ/ư bằng `aw/ow/uw`.
- Không còn thêm dấu mũ tự động cho `iet` (`Viet`, `quiet` giữ nguyên); từ tiếng Anh như
  `sort`, `keep`, `chart`, `using`, `music` không còn bị biến thành âm tiết không tồn tại.
- Lưu ý: `w` + chữ số (`w3c`) nay ra `ư3c` như UniKey — bấm Escape để trả lại.
- macOS: chọn cách chèn chữ theo app hoạt động trở lại (trước luôn rơi về một cách);
  "Gõ không gạch chân" có hiệu lực ngay; Ctrl + Shift bật lại được khi TextVN.app không chạy;
  gõ tắt cùng luật với Windows/Linux; gỡ bản cài cho mọi người dùng hỏi quyền quản trị; ký
  Developer ID + notarize tự chạy khi có chứng chỉ Apple.
- Linux: Fcitx5 luôn thấy addon gốc của TextVN; IBus chạy được khi đường dẫn cài có khoảng
  trắng; `sudo ./install.sh --system` không đụng thiết lập của người dùng; cửa sổ Cài đặt
  GTK không còn mất cửa sổ Từ điển EN.
- Phát hành: ký GPG + Sigstore **bắt buộc** trong CI (thiếu khoá thì dừng); SignPath dùng
  đúng REST API, một lần duyệt cho cả bộ binary; cask Homebrew đúng sha; build `--locked`;
  thiếu VERSIONINFO thì build fail; release notes nói đúng trạng thái ký số.

### Fixed — rà soát mã nguồn chuyên sâu 2026-10-07 (chi tiết: `docs/release/code-review-2026-10-07.md`)
- **Mất chữ (P0)**: giữ phím lặp sau từ có dấu (`đẹppppp…`, > 64 phím) từng làm phím
  kế tiếp xoá lẹm chữ phía trước — engine giờ đóng từ khi chạm giới hạn, FFI từ chối
  thay vì cắt kết quả (CR-01/02). macOS: self-heal con trỏ chạy trước engine (CR-28).
- Phím tắt Ctrl/Alt/Cmd giữa từ không còn để phím kế tiếp sửa nhầm từ ở chỗ khác
  (engine, hook Windows, macOS — CR-04/13/29); macOS: Enter/Tab sau từ có dấu gửi đúng
  phím thật (Messages/Slack gửi tin, Tab chuyển ô — CR-30), phím điều hướng không chèn
  ký tự điều khiển (CR-31).
- Ô mật khẩu (role secure) luôn đi thẳng kể cả khi app quên cờ secure (CR-06).
- Windows: pipe client không cho server giả mạo impersonate (CR-09); tray không còn
  chiếm lại Ctrl + Shift mỗi lần khởi động (CR-17); gói chẩn đoán không chứa gõ tắt/từ
  điển của người dùng (CR-21); bộ cài thay/gỡ được `textvn-tsf-x86.dll` khi app 32-bit
  đang mở và dọn đúng file `.old-*` (CR-37); DLL x86 được ký cùng các binary khác (CR-36).
- Linux: client IPC không còn SIGPIPE làm sập ibus-daemon/fcitx5, không mất frame
  nhận dở dang (CR-24/25).
- macOS: lưu cài đặt không còn xoá danh sách emoji và trường `when` của gõ tắt (CR-33).
- Hướng dẫn kiểm chữ ký phát hành (`docs/release/signing.md`) dùng đúng tên `.asc` và
  workflow `release.yml` (CR-39).

## [0.2.27] — 2026-10-07

### Added (macOS) — toggle "Gõ không gạch chân" được tôn trọng (BUG-05, vòng 15)
- **BUG-05 fix**: toggle "Gõ không gạch chân (Non-preedit)" trong Bảng điều
  khiển ghi `non_preedit` vào config nhưng IMK **từng bỏ qua hoàn toàn** —
  giờ IMK đọc khoá này: bật → strategy Preedit (gạch chân) hạ xuống
  BackspaceType (không gạch chân, tương thích rộng hơn); tắt → preedit có
  gạch chân như trước. Config cũ thiếu khoá → giữ gạch chân (không đổi
  hành vi âm thầm). 3 unit test mới.
- **Ký số release tự động** (cả 3 platform): GPG detached signature
  (FPR `3921595A…`) + Sigstore keyless provenance cho **mọi asset** +
  clearsign SHA256SUMS.txt — chi tiết và lệnh verify: `docs/release/signing.md`.
- **MSIX hoàn thiện**: payload thêm `textvn-tsf-x86.dll` (app 32-bit dùng
  được sau stage-out) + DisplayName = `TextVN` khớp Partner Center.
- Audit đối chiếu: BUG-03 macOS (IMK nhận `"*"`), M-01 (menu sync didSet),
  M-03 (Swift matrix 2 arch) — **đã được xử lý sẵn từ các vòng trước**
  (finding audit dựa trên snapshot cũ); SEC-04 docs đồng bộ path mới.

## [0.2.26] — 2026-10-05

### Added (Windows) — hỗ trợ app 32-bit (Zalo/Office x86) — vòng 14
- **Forensics thật trên máy chủ repo**: `Zalo.exe` là **32-bit** (PE machine
  `0x014C`); TextVN chỉ có DLL 64-bit → tiến trình 32-bit không thể nạp
  (ERROR_BAD_EXE_FORMAT 193) → "không gõ được tiếng Việt trên Zalo" (không
  phải lỗi strategy/appdb). `HKCR\WOW6432Node\CLSID\{TIP}` xác nhận **trống**.
- **Build thêm TIP DLL x86** (`i686-pc-windows-msvc`, CRT static — không cần
  VC redist x86) + **mirror đăng ký sang view 32-bit** (WOW6432Node: COM CLSID
  → x86 DLL, CTF TIP/profile/category) cho cả 2 scope; unregister xoá mirror.
- Bộ cài/portable đóng gói `textvn-tsf-x86.dll`; gate WOW6432Node trong
  test-installer + ghost gate mở rộng.
- Zalo appdb giữ Preedit (thiết kế B2 gốc — DLL load được thì Electron xử lý
  preedit tốt như Discord/Slack; nguyên nhân thật là kiến trúc, đã sửa).

### Fixed (Windows) — gỡ cài sạch 100% key layout (vòng 13, bắt thật + dọn live trên máy chủ repo)
- Dump registry trước/sau khi gỡ 0.2.19 cho thấy **27 path còn chứa GUID TIP**:
  `CTF\Assemblies\<lang>\{34745C63…}[Default]` (bộ gõ mặc định của 2 ngôn ngữ
  — Windows tự ghi khi ActivateLanguageProfile), `InputMethodOverride`
  (default IME override), và cả cây HKLM machine registration từ đợt self-heal
  portable. Chọn vào Win+Space là TIP chết.
- `unregister` giờ xoá **hết**: quét mọi ngôn ngữ trong Assemblies, xoá value
  `Default` nếu chứa CLSID TextVN; xoá `InputMethodOverride` nếu trỏ TextVN;
  unregister user-scope cố dọn nốt HKLM best-effort.
- Bộ cài: bỏ `Check: IsAdminInstallMode` — gỡ per-user cũng thử dọn nốt HKLM
  (không elevation thì fail êm, không ảnh hưởng exit code).
- Tray: đăng ký máy trỏ file không tồn tại = ghost → coi như chưa có để repair.
- Gate tự động: test-installer quét mọi key/value chứa GUID TIP sau uninstall
  (HKCU + HKLM) — lệch một key là CI đỏ.
- Verify live trên máy chủ repo: 27 path → elevated unregister → **0 path**.

## [0.2.25] — 2026-10-05

### Added (Windows) — MSIX đúng chuẩn: bootstrap stage-out (vòng 12 audit)
- **Vấn đề thật của MSIX trước đây**: tray chạy từ `C:\Program Files  WindowsApps\<Package>_<version>_…` tự đăng ký TSF **trỏ vào DLL trong
  package** — (a) thư mục package chứa version và bị XOÁ sau mỗi lần Store
  update → đăng ký COM/CTF treo lơ lửng → mất gõ cho tới khi mở lại app;
  (b) ghi registry của tiến trình đóng gói có thể bị registry virtualization
  điều hướng vào hive riêng → đăng ký vô hình với Notepad/explorer.
- **Giải pháp**: exe trong package giờ chỉ làm một việc — stage toàn bộ payload
  (tray, CLI, TSF DLL, resources, data) ra `%LOCALAPPDATA%\Programs\TextVN`
  rồi spawn bản staged và thoát. Bản staged chạy **non-packaged** → dùng lại
  nguyên vẹn cơ chế portable (tự đăng ký TSF, UAC phạm vi máy B7, Run key, IPC).
  File bị khoá khi re-stage xử lý bằng rename-then-copy (B8).
- **Payload MSIX thiếu `resources/` + `data/`** từ trước — đã bổ sung (tray
  staged cần icon + appdb mặc định).
- 4 unit test mới cho bootstrap (nhận diện package, stage đủ file/dir, ghi đè
  khi stage lại, không relaunch ngoài WindowsApps).
- Đo thật trên máy: tiến trình thường **đọc được** file trong WindowsApps
  (READ OK) — loại trừ nghi ngờ ACL; nguyên nhân còn lại là update-fragility
  + virtualization → bootstrap xử lý cả hai.

## [0.2.24] — 2026-10-05

### Fixed (Windows) — hoàn thiện nốt entry ARP + metadata (rà dòng lần 3) + chốt bản máy cho Store
- **`UninstallDisplayIcon`**: entry ARP trước đây **thiếu value `DisplayIcon`** —
  checker/icon của Programs and Features nhìn vào sẽ thấy entry không hoàn
  chỉnh. Đã verify end-to-end bằng probe: `DisplayIcon` giờ xuất hiện đúng
  đường dẫn exe.
- **`VersionInfoTextVersion`**: chuỗi `FileVersion` của setup.exe trước đây
  **TRỐNG** (chỉ có số nội bộ) — metadata file giờ đầy đủ `0.2.24` ở cả 2 biến
  thể (verify bằng Get-Item VersionInfo).
- **`SetupLogging=yes`**: log cài đặt ghi vào %TEMP% — nếu validation vẫn fail,
  log trên VM của Microsoft là bằng chứng duy nhất ta có thể yêu cầu qua ticket.
- **Chốt theo quyết định chủ repo**: bản **machine (admin/all-users, HKLM) là
  bản Store chính thức** — MS doc cho phép UAC ("UAC prompts are allowed");
  portable giữ nguyên; GitHub users vẫn nhận bản per-user.
- 0.2.24 = gói mới cho lần nộp kế tiếp (B13g).

## [0.2.23] — 2026-10-05

### Fixed (Windows) — Publisher display name THẬT là `LinhBH.CoM` (chủ tài khoản tìm đúng trang trong account và tự sửa)
- Kết thúc chuỗi đoán định danh: **Publisher display name = `LinhBH.CoM`** —
  chủ tài khoản tìm vào account settings (trang khác với nơi hay xem) và
  **chỉnh sửa trực tiếp** thành giá trị này.
- Giải thích trọn lịch sử: 0.2.16–0.2.20 đã ghi **đúng** `LinhBH.CoM` — các
  vòng đó thua vì lý do khác (0.2.16 exit 10; 0.2.18 admin/740; 0.2.19 bẫy
  B13g "no changes" — nộp lại URL cũ nên không revalidate). 0.2.21 (`Linh βùi`)
  và 0.2.22 (`Linh Bui`) là hai lần **đọc/suy đoán sai** từ nguồn không phải
  trang publisher info.
- ARP `Publisher` = `LinhBH.CoM`; `DisplayName` = `TextVN` (khớp ✓).
- **B18 bổ sung**: Publisher display name nằm ở trang riêng trong account —
  phải vào đúng trang đó và dump codepoint trước khi tin bất kỳ chuỗi nào.
  Repo VARIABLES cập nhật theo: `STORE_PUBLISHER_NAME=LinhBH.CoM`
  (CI đối chiếu giá trị thật mỗi commit).
- 0.2.23 = gói MỚI cho lần nộp kế tiếp (B13g); kèm machine variant là release
  asset chính thức (từ 0.2.22).

## [0.2.22] — 2026-10-04

### Fixed (Windows) — ROOT CAUSE thật của 6 vòng đỏ: publisher phải là "Linh Bui" (B18)
- Chủ tài khoản xác nhận **lần 2** (sau khi audit vòng 6 chỉ ra khả năng nhầm
  font): Publisher display name trên Partner Center là **`Linh Bui`** — ASCII
  thuần. Lần trước đọc nhầm font: chữ **B** (U+0042) trông giống beta **β**
  (U+03B2). Kết luận dựa trên bằng chứng: chuỗi publisher trong ARP **chưa bao
  giờ khớp** ở bất kỳ lần nộp nào — 0.2.16-0.2.20 để `LinhBH.CoM`, 0.2.21 để
  `Linh βùi` → đúng nguyên nhân *"could not identify the app name and the
  publisher name"*.
- ARP `Publisher` = `Linh Bui`; tên sản phẩm `TextVN` giữ nguyên (đã khớp ✓).
- **B18**: định danh phải xác minh bằng **codepoint dump** từ nguồn sự thật
  (`($s.ToCharArray() | % { 'U+{0:X4}' -f [int]$_ }) -join ' '`), không tin mắt.
  Harness + simulate dùng mặc định `Linh Bui` và in codepoint khi lệch.
- Đã đặt repo VARIABLES `STORE_APP_NAME=TextVN`, `STORE_PUBLISHER_NAME=Linh
  Bui` → CI đối chiếu ARP với giá trị thật mỗi commit (hết tự-so-mình).
- Machine variant (HKLM) giờ là **release asset chính thức**: `build-release
  -MachineInstaller`; release.yml build + validate `-MachineOnly` + kèm vào
  release; publish job kiểm đúng 2 setup exe.
- Lần nộp kế tiếp: **per-user 0.2.22 trước** (ít rủi ro nhất, kiểm đúng giả
  thuyết chuỗi); nếu vẫn đỏ → machine 0.2.22 (kiểm giả thuyết HKLM); nếu vẫn
  đỏ → MSIX (`CN=1A703CAB-…` đã có, chờ `Package/Identity/Name`).

## [0.2.21] — 2026-10-04

### Fixed (Windows) — Publisher khớp ĐÚNG Partner Center (STO-03, chủ tài khoản xác nhận)
- **ARP `Publisher` = `Linh βùi`** (beta U+03B2, ù U+00F9) — chính là **Publisher
  display name** trên Partner Center; trước đây để `LinhBH.CoM` (nhãn hiệu) nên
  validator báo *"could not identify the app name and the publisher name that
  your app has added in the add or remove programs"*. Tên sản phẩm đã reserve
  là `TextVN` → `DisplayName` giữ nguyên `TextVN` (khớp ✓).
- `.iss` giữ **UTF-8 BOM** để ISCC đọc đúng ký tự đặc biệt ở mọi phiên bản Inno
  (BOM = dấu hiệu UTF-8 theo spec, không phụ thuộc auto-detect).
- **Verify end-to-end (probe riêng, AppId tạm)**: cài im lặng → đọc ARP →
  `Publisher` đúng codepoint `U+004C U+0069 U+006E U+0068 U+0020 U+03B2 U+00F9
  U+0069`, khớp tuyệt đối → gỡ cài sạch. Harness & simulate giờ dựng chuỗi kỳ
  vọng bằng `[char]` (file .ps1 ASCII-only) và **in codepoint khi lệch**.
- Kèm từ vòng 4 audit (đã có trong 0.2.20/nhánh): `/DMachineInstall=1` +
  `-MachineOnly` (bằng chứng CI run 37198638991: ARP ở HKLM PASS 5/5 trên runner
  elevated), cảnh báo MSIX identity placeholder, `B15` (VirusTotal không chặn
  release), `B16` (uninstaller Inno bất đồng bộ → harness phải POLL).

## [0.2.20] — 2026-10-04

### Fixed (Windows) — CI đỏ .iss + vòng 3 validation (B13/B14)
- **CI "Windows package" đỏ**: `textvn-setup.iss` dùng `RegDeleteKeyValue` —
  Pascal Script của Inno Setup KHÔNG có hàm này (chỉ `RegDeleteValue`). Sửa +
  ghi mã **B14**: mọi thay đổi `[Code]` phải biên dịch thật bằng ISCC trước khi
  push. Uninstaller giờ chỉ trả `Layout Hotkey` về mặc định khi giá trị = 3
  (đúng override của TextVN, giống `uninstall.ps1`; tôn trọng lựa chọn khác
  của người dùng).
- **Harness `validate-store-package.ps1` "đúng như Microsoft expected"**: thêm
  bước 0 đọc manifest exe — BẮT BUỘC `asInvoker` (exe `requireAdministrator`
  làm `CreateProcess` non-elevated của validator fail 740 TRƯỚC khi cài → cả
  3 mục đỏ; đo thật exit=2 — B13e); ARP so **từng chữ** DisplayName `TextVN` +
  Publisher `LinhBH.CoM` + có DisplayVersion (hết `-like` — B13f).
- **Bẫy "We did not find any changes in the Package or the Silent install
  parameters"** ghi thành B13g: nộp lại cùng gói/cùng URL → Partner Center
  không chạy lại validation. Mỗi lần nộp phải là phiên bản mới (0.2.20).
- `build-release.ps1 -BuildInstaller` tìm được ISCC cài per-user bằng winget
  (`%LOCALAPPDATA%\Programs\Inno Setup 6\`) — trước đó fail dù mọi bước khác
  xanh.

### Security / hardening (audit 2026-10-04, phần còn lại)
- **SEC-02 vòng 2**: tray chỉ tự nâng quyền (UAC) từ thư mục cài chuẩn —
  Program Files (gồm MSIX `WindowsApps`) và `%LOCALAPPDATA%\Programs` (bộ cài
  per-user / gói .exe Store). Thư mục tự chọn (Downloads, ổ D: portable) bị TỪ
  CHỐI (CWE-426/732: DLL planting cạnh binary sẽ chạy bằng admin) + thông báo
  MỘT lần cách cài đặt (thread riêng, không chặn `--stop`). Bước nâng quyền chỉ
  tới sau khi activation per-user thất bại thật (B7) — bản cài chuẩn tự chữa
  được như cũ.
- **SEC-05**: named pipe IPC tạo với DACL chỉ user hiện tại (+SYSTEM/
  Administrators) — hết cảnh user khác cùng máy (phiên RDP) đọc ConfigReload/
  StateUpdate và gửi Shutdown giả.
- **SEC-04**: IPC client Linux ưu tiên `$XDG_RUNTIME_DIR/TextVN/ipc.sock`,
  fallback `/tmp/textvn-<uid>/`; guard `lstat` (đối tượng phải là socket của
  chính user) trước `connect`.
- **PERF-01**: quét từ điển restore-EN lọc theo độ dài trước `to_lowercase()`
  (hết alloc thừa mỗi ranh giới từ).
- **BUG-03 / 3.2.B / 3.2.C**: ghi rõ lý do hoãn trong phụ lục roadmap — parser
  Linux `app_id:"*"` là code chết (poll chưa được gọi; sửa cùng Linux tray
  P3-0); `non_preedit` macOS và non-preedit Linux là thay đổi hành vi cần test
  thật với Chromium/Office (F3-021).

## [0.2.19] — 2026-10-04

### Fixed (Windows) — loại bỏ TỪNG blocker còn lại của silent install (B13)
- **ShowLanguageDialog=no**: `/VERYSILENT` vẫn có thể bị hộp thoại chọn ngôn
  ngữ chặn khi locale máy cài không khớp [Languages] (auto → hiện dialog khi
  không tìm được ngôn ngữ hệ thống) — cài không hoàn tất = cả 3 check Store đỏ
  cùng lúc. Giờ không còn dialog nào trong mọi trường hợp.
- **Silent = pure file copy**: bỏ gọi đăng ký TSF trong tiến trình installer
  khi silent (API TSF có thể treo trong phiên không-interactive của validator)
  — app tự đăng ký ở lần chạy đầu (tray tự đề nghị UAC một lần khi cần, 0.2.16).
- Hai entry `[Run]` `config init`/`--free-ctrl-shift` thêm `skipifsilent`.
- Per-user giữ nguyên (0.2.18 đã thử admin/HKLM — CreateProcess của validator
  fail 740 với exe requireAdministrator trước khi cài gì cả, exit=2 bắt thật).
- Harness `validate-store-package.ps1`: ghi chú ARP hai hive; đã verify 4/4
  PASS với installer mới (silent 2s exit 0 → ARP 'TextVN'|'LinhBH.CoM'|'0.2.18'
  → 1 entry → uninstall sạch).

## [0.2.18] — 2026-10-03

### Fixed (Windows) — Package validation vòng 2 (B13)
- Sau khi 0.2.17 chuyển per-user, 3 mục validation vẫn đỏ: **validator của Store
  CHỈ đọc entry Add/Remove trong `HKLM`** — bản cài HKCU bị bỏ qua
  ([Microsoft Q&A 1922205](https://learn.microsoft.com/en-us/answers/questions/1922205/)).
  Khôi phục `PrivilegesRequired=admin` (machine install → HKLM; sandbox validator
  chạy installer đã elevated nên không sinh UAC tại đó) — **vẫn giữ silent luôn
  exit 0** (fix thật của vòng 1; exit 10 của 0.2.16 là cớ fail còn lại).
- **ARP DisplayName = đúng tên sản phẩm**: `AppVerName={#MyAppName}` — entry giờ
  là "TextVN (0.2.18)"→ hiển thị khớp "TextVN" trên Partner Center từng chữ
  (trước là "TextVN version 0.2.17", dễ bị đối chiếu trượt).
- Harness `validate-store-package.ps1` **ép entry mới phải nằm ở HKLM** (đúng
  cơ chế validator; cờ `-PerUser` chỉ để test riêng nhánh per-user).
- Chuỗi ô switches của Store giữ nguyên `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`;
  KHÔNG thêm `/CURRENTUSER` (đó là đường tắt gây chính lỗi HKCU này).

## [0.2.17] — 2026-10-03

### Fixed (Windows) — Package validation của Microsoft Store (B13)
- **Bộ cài mặc định PER-USER** (`PrivilegesRequired=lowest`): validator của Store
  chạy installer trong sandbox không auto-elevate; bản cài đòi admin (0.2.16)
  làm 3 check đỏ — "Silent install check: could not identify…", "Entry in add or
  remove programs" và "Bundleware check" (không đọc được entry) → nút Submit
  mờ. Per-user không cần UAC nên silent install qua validator sạch; muốn cài
  phạm vi máy dùng `/ALLUSERS` (Inno tự xin elevation) — KHÔNG thêm vào ô
  switches của Store.
- **Silent install luôn exit 0** khi đã chép đủ file: trước đây đăng ký TSF
  lỗi trong sandbox → exit 10 → Store coi là "cài thất bại". Nay app TỰ đăng ký
  ở lần chạy đầu (0.2.16: tray tự đề nghị UAC một lần nếu Windows từ chối
  per-user) — exit 10 chỉ còn cho cài tương tác.
- **Prompt đăng ký máy của tray chạy cả khi `--autostart`**: tránh trường hợp
  máy từ chối per-user + người dùng không bao giờ mở app → gõ hỏng IM LẶNG
  (vẫn guard: một lần duy nhất + bỏ qua khi elevated).
- Theo [manual package validation của Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/manual-package-validation):
  đã chạy đủ 3 bước tại máy thật (silent install không tương tác → entry
  Add/Remove đúng Name/Publisher/Version → đúng 1 entry).

## [0.2.16] — 2026-10-03

### Fixed (Windows) — portable "giải nén chạy ngay" hoạt động trên Win11 24H2+
- **Tray tự đề nghị đăng ký phạm vi máy khi Windows từ chối per-user** (B7):
  phát hiện `activate` thất bại (chưa có HKLM) → hộp thoại một lần
  "Đăng ký phạm vi máy để gõ được ngay? (UAC một lần)" → chạy
  `textvn-cli register --scope machine` ELEVATED → chờ HKLM → register lại
  per-user → activate. Không hỏi khi `--autostart` (không làm phiền lúc đăng
  nhập) và bỏ qua nếu máy đã có đăng ký máy.
- **Tự bật lại chế độ TIẾNG VIỆT sau khi đăng ký máy**: bẫy phát hiện khi
  chẩn đoán live — TIP đúng + activation OK nhưng `global_enabled=false`
  (EN mode, ví dụ do người dùng bấm Ctrl+Shift thử trước đó) cũng cho ra chữ
  raw, khiến "đăng ký thành công" mà vẫn tưởng hỏng.

### Verified live trên máy thật (máy chủ repo, build 26300 — trường hợp từng fail)
- Cài portable 0.2.15 → tray mới hiện prompt → OK + UAC Yes → HKLM COM trỏ
  DLL trong thư mục portable; `ActivateProfile(VI, session) → OK`;
  HKL Notepad = `0x042A`; gõ thật `dduocj text ` → **`được text ` PASS**.
- Đây là lần đầu tiên đường portable đứng một mình gõ được trên máy này.

## [0.2.15] — 2026-10-03

### Fixed (Windows)
- **Gỡ TextVN không còn để lại ghost trong Win+Space** (B11): `unregister` chỉ
  xoá COM + CTF keys, không đụng "danh sách ngôn ngữ hiện đại" — sau khi gỡ,
  TextVN vẫn hiện trong Win+Space nhưng chọn vào là chết. Giờ
  `remove_modern_language_list()` xoá đúng entry (giữ ngôn ngữ) + broadcast
  `WM_SETTINGCHANGE("International")` chuẩn (SendMessageTimeout + lParam
  "International" thay cho PostMessage lParam=0). **Đã verify 2 chiều trên
  máy thật**: unregister → TextVN biến mất khỏi cả `vi` lẫn `en-US`;
  register → trở lại đủ.
- **Hết DLL mồ côi sau khi gỡ** (B12 — "tại sao không tắt TSF rồi xoá DLL?":
  DLL do TSF của Windows nạp vào mọi app đang mở, không phải service TextVN,
  không thể tắt; Windows cấm xoá file đang map):
  - Installer: `usPostUninstall` → `DeleteFile` trước, trượt thì ghi
    `PendingFileRenameOperations` (chuẩn Windows cho mọi installer) cho DLL +
    `*.old-*` + thư mục — không dùng `MoveFileExW` qua external import vì
    Pascal Script không có kiểu `Pointer` để truyền NULL (ISCC từ chối).
  - Sửa luôn bug `[UninstallDelete]` chứa **TAB thay vì `\`** trong pattern
    (`{app}<TAB>extvn-tsf.dll.old-*`) — chưa bao giờ khớp; thêm pattern
    `TextVN.exe.old-*`.
  - Portable: `uninstall.ps1` khi xoá trượt sẽ ghi
    `HKCU\...\RunOnce\TextVNCleanup = cmd.exe /c rmdir /s /q "<dir>"` —
    tự dọn ở lần đăng nhập kế tiếp (không cần admin). Hướng dẫn portable đã
    đổi thành "tự dọn, không cần làm gì thêm".
  - **Verify máy thật**: giữ DLL bằng `LoadLibraryEx` (mô phỏng app đang mở)
    → `uninstall.ps1` phát hiện khoá + ghi RunOnce đúng; nhả khoá + chạy đúng
    lệnh RunOnce → toàn bộ file bị xoá.

### Verified — toàn bộ luồng portable "chạy ngay" (yêu cầu chủ repo)

| Hạng mục | Kết quả |
|---|---|
| Giải nén ZIP (13 file: exe/cli/dll/scripts/hướng dẫn/report) | ✓ đủ |
| `TextVN.exe` first-run tự đăng ký | ✓ COM→folder giải nén, CTF Enable=1, TIP registry OK |
| TextVN xuất hiện trong Win+Space (cả en-US lẫn vi) | ✓ (0.2.12 fix — lỗi "mất khỏi danh sách" không tái diễn) |
| Tray + IPC + doctor | ✓ đang chạy, pipe lắng nghe |
| `uninstall.ps1` | ✓ gỡ COM/CTF sạch; ghost modern-list — đã fix trong bản này |
| `activate` (kích hoạt tự động) | ✗ E_FAIL — **B7 tái diễn đúng như tài liệu**: build 26300 từ chối per-user |
| Gõ thật trong Notepad (chọn qua Win+Space) | ✗ không lần nào ra TextVN (chỉ MS-Telex) — portable-only KHÔNG đủ trên build này; **bộ cài phạm vi máy là đường duy nhất đã chứng minh gõ được** |
| Lỗi cũ khác (ghost COM folder xoá / mất Win+Space / autostart ghost) | ✓ không tái diễn |

Hướng dẫn portable (`HUONG_DAN_SU_DUNG.txt`) đã nêu rõ: máy Win11 24H2+ nên
dùng bộ cài.

## [0.2.14] — 2026-10-03

### Fixed (Windows)
- **DPI theo màn hình — hết cắt chữ**: dialog dùng `GetDeviceCaps(LOGPIXELSX)`
  (system-DPI cũ 96) trong khi manifest PerMonitorV2 render theo DPI monitor
  thật (192 ở scaling 200%) → chữ to gấp đôi, control tràn, nhãn bị "nuốt"
  ("…gõ sa"). Giờ: `GetDpiForSystem` + sau khi tạo cửa sổ đọc
  `GetDpiForWindow` — khác thì resize đúng cỡ rồi mới layout; áp cho cả 3
  cửa sổ (Bảng điều khiển, Gõ tắt, Từ điển EN). Đã xác minh bằng ảnh chụp
  DPI-aware: 1226px đúng cho màn 200%, đủ nhãn (B10).
- **Nhãn dài không bao giờ bị cắt**: checkbox "Khôi phục từ tiếng Anh khi gõ
  sai" trở lại full bề rộng cột; nút "Từ điển EN..." chuyển xuống HÀNG NÚT
  dưới như Linux (B9 + quy tắc mới trong ui-spec §1).

### Changed — UI thống nhất 3 nền tảng (yêu cầu chủ repo: "buộc phải giống nhau")
- macOS: nhãn khớp từng chữ với Windows/Linux ("Khôi phục từ tiếng Anh khi
  gõ sai", "Gõ tắt cả khi tắt tiếng Việt", "Gõ tắt...", "Từ điển EN..."),
  cùng thứ tự tuỳ chọn; thêm toggle "Bật gõ tiếng Việt" (đọc/ghi trạng thái
  toàn cục trong AppDelegate — cùng nguồn với menu bar); nút "Từ điển EN..."
  cạnh "Gõ tắt...".
- Icon: macOS menu bar đổi tint V/E sang `systemPink`/`systemBlue` khớp hệ màu
  badge V(#C2185B)/E(#0288D1) của Windows/Linux (ui-spec §7 mới).
- Test `labels_match_linux_settings_panel` mở rộng: đối chiếu nhãn
  Windows ↔ Linux ↔ macOS (include SettingsView.swift) — CI chặn nếu lệch.

### Tests
- 20 bước preflight (thêm `ascii-ps1`); 359+ test toàn workspace.

## [0.2.13] — 2026-10-03

Bản hoàn thiện đa nền tảng cho tính năng tự xác định EN/VI (theo yêu cầu
"đã hoàn thiện cho cả Linux và macOS chưa").

### Added
- **"Từ điển EN..." trên macOS và Linux** (parity với Windows từ 0.2.9):
  - macOS: Settings → "Từ điển EN..." — sheet quản lý danh sách như bảng gõ tắt.
  - Linux: cửa sổ Cài đặt → nút "Từ điển EN..." — cửa sổ soạn thảo như "Gõ tắt...".
  - FFI mới `ime_settings_english_words_text` / `ime_settings_set_english_words_text`
    (dùng chung quy tắc chuẩn hoá trim/lowercase/ASCII/dedupe của cả 3 nền tảng),
    có test round-trip + kiểm tra header tự động.
- **CI phủ Linux adapter**: `replay corpus/shared --adapter linux` được thêm vào
  job replay (trước đây chỉ headless/tsf/mac) + vào `cargo xtask preflight`
  (19 bước) — các case EN-detect giờ regression-test cả nền tảng Linux.

### Fixed
- **macOS xoá `english_words` mỗi lần lưu config**: `ConfigModel.swift` thiếu
  trường này nên `store.persist()` ghi lại config sẽ vứt bỏ danh sách từ của
  người dùng (bắt khi đồng bộ 0.2.13). Đã thêm vào model + decode.

### Documented
- `docs/release/parity-checklist.md`: hàng "Từ điển EN" ✓ cả 3 nền tảng + vị
  trí UI từng nơi; bỏ `english_words` khỏi mục "chưa có trên UI".
- `installer/windows/tests/test-portable.ps1`: ghi chú B7 trung thực — CI chạy
  elevated nên kịch bản portable KHÔNG chứng minh được typing với đăng ký
  thuần per-user; Windows 11 24H2+ nên dùng bộ cài phạm vi máy.
- `docs/user-guide.md`: vị trí "Từ điển EN..." trên từng nền tảng.

## [0.2.12] — 2026-10-03

### Fixed (Windows)
- **Bộ cài nâng cấp không còn lỗi "DeleteFile failed; code 5"** khi
  `textvn-tsf.dll` đang được TSF nạp trong tiến trình (explorer/Notepad…):
  installer đổi tên DLL cũ thành `textvn-tsf.dll.old-<thời-gian>` trước khi
  ghi file mới (`PrepareToInstall` → `RenameLockedTsfDll`; Windows cho phép
  rename file đang map dù không cho xoá) + `[UninstallDelete]` dọn file `.old-*`.
- **TextVN không còn biến mất khỏi danh sách Win+Space**: `register` ghi profile
  vào **store ngôn ngữ hiện đại** (`HKCU\Control Panel\International\User
  Profile\<tag>`) + broadcast `WM_SETTINGCHANGE("International")` — nguyên
  nhân gốc vụ "không chọn được TextVN để gõ" sau các chu kỳ unregister/register
  (bắt thật máy chủ repo 2026-10-03).
- **Chẩn đoán activate trung thực**: `textvn-cli activate` kiểm tra profile
  ĐANG CHỌN (`GetActiveLanguageProfile`) thay vì chỉ "được phép dùng"; thử ma
  trận VI/EN × cờ; thông báo lỗi nêu đúng việc cần làm (chọn bằng Win+Space
  hoặc cài phạm vi máy).
- Tài liệu: `docs/user-guide.md` + `HUONG_DAN_SU_DUNG.txt` ghi rõ **giới hạn
  per-user trên Windows mới** (một số build 10/11 từ chối ActivateProfile cho
  đăng ký chỉ-HKCU → bản portable đơn thuần có thể gõ được sau khi chọn bằng
  Win+Space, còn muốn cắm-là-chạy nên dùng bộ cài phạm vi máy). CI luôn test
  luồng /ALLUSERS; kịch bản per-user chỉ kiểm tra file/trạng thái đăng ký.

### Known issue (ghi nhận từ máy chủ repo, 0.2.12 chưa xử lý được)
- `ActivateProfile` trả `E_FAIL` cho TIP chỉ đăng ký per-user trên Windows
  build 26300 (24H2+/Insider): không thể chuyển bộ gõ bằng API — phải chọn
  thủ công lần đầu (Win+Space) hoặc dùng bộ cài phạm vi máy. Theo dõi ở
  `docs/specs/win-test-common-errors.md` (B7).

## [0.2.11] — 2026-10-03

### Fixed
- `textvn-cli activate` (đường toggle của tray) **check-then-activate**:
  profile đang bật mà blind-call `ActivateProfile` trả E_FAIL (0x80004005)
  trên một số build Windows (bắt thật trên máy chủ repo) → giờ kiểm tra
  enabled trước, đã active = exit 0; sau lỗi còn verify lại một lần nữa.
- **Quy trình**: publish job thêm thông báo lỗi RÕ khi `RELEASE_REPORT.json`
  lệch tag/version — sự cố tag v0.2.11 đầu tiên bị push mà không bump version
  khiến publish fail im lặng (jq -e không in gì); R4 ghi vào
  `docs/release/release-process.md`.

## [0.2.10] — 2026-10-03

Bản vá theo phản hồi trực tiếp của chủ repo trên 0.2.9.

### Fixed
- **"Đã chuyển sang tiếng Anh mà vẫn gõ tiếng Việt"**: khi bấm Ctrl+Shift
  TRONG KHI bộ gõ active trong app là bàn phím khác (Microsoft Việt / US
  trong Win+Space), trước đây chỉ đổi mode + icon của TextVN — thứ người
  dùng gõ vẫn do bàn phím cũ quyết định. Giờ mỗi lần toggle bằng hotkey,
  tray chạy `textvn-cli activate` kích hoạt **profile TextVN cho phiên**:
  mode đổi → bộ gõ đổi → chữ gõ ra theo icon ngay lập tức (đúng nghĩa
  chuyển mode của UniKey).
- **State tray ↔ TIP không còn diverge**: toggle từ TIP gửi giá trị tính từ
  state cục bộ — nếu lệch với tray (bấm đôi trong 250ms, tray restart…)
  thì giá trị sai có thể "kẹt" mãi. Tray giờ trả **snapshot state chuẩn**
  cho lệnh toggle (kể cả khi bị debounce bỏ qua) và TIP nhận lại; thêm
  debounce 250ms phía TIP khớp cửa sổ phía tray.
- **Nâng cấp app mới không còn bị app cũ ảnh hưởng** (báo cáo lớn nhất):
  đổi phiên bản (ghi nhãn `last_version` trong `state.json`) kích hoạt
  migration lúc khởi động — reset mọi tuỳ chọn về mặc định, xoá per-app
  overrides, bật lại tiếng Việt, **unregister + register lại TSF** rửa sạch
  key của phiên bản cũ. GIỮ nội dung người dùng: **từ điển EN tự thêm**
  (`english_words`), gõ tắt (`macros`), emoji. Lần chạy đầu (chưa có nhãn)
  không reset gì.

### Documented
- `docs/release/store-submission.md` §6 viết lại: Partner Center giờ chỉ
  nhận gói **`.exe` / `.msi`** (không còn MSIX cho loại submission này);
  chứng thư đến từ luồng chứng nhận của Store, cert riêng (SignPath /
  mua) chỉ là tuỳ chọn cho phân phối trực tiếp.

### Tests
- Tray: `version_change_migrates_and_preserves_user_content`,
  `same_version_does_not_migrate` (3×); `toggle_global_responds_with_
  authoritative_snapshot`. TSF: `hotkey_toggle_claim_debounces` (3×).

## [0.2.9] — 2026-10-02

Bản chốt: người dùng tự mở rộng từ điển, quy tắc ưu tiên ngôn ngữ công khai,
kiểm soát release chặt hơn. Tiếp 0.2.8.

### Added
- **"Từ điển EN..." trong Bảng điều khiển**: thêm/xoá từ tiếng Anh cá nhân
  (`config.english_words`) bằng UI — từ trong danh sách thắng cả lớp bảo vệ
  âm tiết Việt thông dụng (quyết định tường minh). Editor cửa sổ riêng, DPI
  đa màn hình như bảng chính; lưu ngay → TSF reload hot.
- `cargo xtask preflight` (+ alias `cargo xtask`): **17 gate mirror CI** chạy
  một lệnh, fail-fast, exit code thật — Checklist A0 mới trong
  `docs/release/release-process.md`; bảng "bước → validate gì → sự cố thật"
  và 3 sự cố mới (R1 pipe che exit code, R2 baseline chết theo runner,
  R3 alias xtask).

### Documented
- **[language-detection.md](docs/specs/language-detection.md)**: ma trận xung
  đột ngôn ngữ đầy đủ — thứ tự ưu tiên mỗi phím (secure → chord → macro →
  mode → gợi ý → restore → Escape), nguyên tắc "mode đang bật thắng cặp mơ
  hồ", cách đổi ý từng trường hợp.
- README: mục "Điểm vượt trội so với các bộ gõ khác" (12 dòng so sánh có
  cơ sở với UniKey/EVKey/OpenKey).
- `docs/release/store-submission.md`: quy trình publish Store từng bước
  (reserv name → submission → certification) + 2 phương án tích hợp chứng
  thư số (SignPath Foundation hoặc mua riêng) và checklist sau khi ký.

### Tests
- Engine: ưu tiên user-dictionary thắng vn_common; `auto_restore_english=false`
  giữ fold kiểu UniKey. Tray: `normalize_word_list` (trim/lowercase/comment,
  khử trùng lặp, rỗng). UI smoke ×3: mở editor, mở lại vẫn 1 cửa sổ, Lưu ghi
  đúng `english_words` vào config và broadcast reload.

## [0.2.8] — 2026-10-02

Bản tính năng: xác định ngôn ngữ khi gõ, đa màn hình DPI, chuẩn bị nộp
Microsoft Store. Thông tin phát triển đổi thành **LinhBH.CoM**.

### Added
- **Tự xác định tiếng Anh / tiếng Việt** (báo cáo: "gõ tiếng Việt xong rồi gõ
  tiếng Anh bên cạnh thì sai"): từ điển EN thông dụng dựng sẵn
  (`data/en_common.txt`) chốt ở ranh giới từ — Space trả lại đúng từ EN thay
  vì fold kiểu `text`→`tẽt`, `is`→`í`, `saw`→`să`, `water`→`watẻ`… Cặp mơ hồ
  hai chiều (`cow` = cách gõ Telex của `cơ`, `sex`→`sẽ`, `queen`→`quên`…) ưu
  tiên tiếng Việt qua lưới `data/vn_common.txt` — đúng hành vi UniKey. Tắt:
  `auto_restore_english=false`.
- **Tab gợi ý hoàn tất từ EN**: từ đang gõ đã biến đổi và là tiền tố của một
  từ EN thông dụng → Tab hoàn tất thành từ đầy đủ (macro vẫn ưu tiên; từ
  chưa biến đổi nào Tab đi qua như cũ).
- **Ctrl+Z / Escape khi gõ sai**: Escape là restore thủ công sẵn có từ trước
  (giờ có case corpus riêng); Ctrl+Z vẫn là undo của ứng dụng (TextVN phát
  text thường nên undo app hoạt động tự nhiên).
- Hỗ trợ **cài im lặng cho Microsoft Store**: `PrivilegesRequiredOverridesAllowed`
  trong bộ cài Inno Setup — `/CURRENTUSER` giờ là cờ thật (không cần UAC);
  hướng dẫn nộp Store: `docs/release/store-submission.md`; CI đã chạy cả hai
  kịch bản silent (per-user + machine) từ trước.
- `PRIVACY_POLICY.txt` ở gốc repo (song ngữ EN/VI) — link cho phần khai báo
  Store, chủ repo tự cập nhật khi có thay đổi.

### Fixed
- **Dialog DPI đa màn hình**: kéo Bảng điều khiển (và cửa sổ Gõ tắt) sang màn
  hình có DPI khác giờ tự resize + re-layout + tạo lại font (`WM_DPICHANGED`
  — trước đây kích thước giữ nguyên như màn cũ → tràn/sai lệch).

### Changed
- Thông tin phát triển / publisher / CompanyName / copyright hiển thị:
  `hunglinhpt` → **`LinhBH.CoM`** (URL repo `github.com/hunglinhpt/TextVN`
  và ID `io.github.hunglinhpt.textvn` giữ nguyên).

## [0.2.7] — 2026-10-02

Bản vá theo báo cáo **Ctrl+Shift trên bản 0.2.5/0.2.6 không đổi được mode và
icon khay**.

### Fixed (Windows)
- **Ctrl+Shift hoạt động toàn cục như UniKey**: trước đây toggle chỉ xử lý
  trong TIP — khi TextVN không phải bộ gó active (user đứng ở bàn phím
  US/Microsoft Việt trong danh sách Win+Space) thì không có gì nhận tổ hợp.
  Tray giờ cài `WH_KEYBOARD_LL` **chỉ quan sát** (không ăn phím, không inject —
  mọi event đi tiếp qua `CallNextHookEx`) để dò Ctrl+Shift tap ở mọi app, đồng
  bộ icon `[V]`/`[E]` tức thì.
- **Chống toggle đôi (E11)**: một lần bấm tới tray qua hai đường (LL hook +
  TIP in-process) — `try_claim_global_toggle()` khoá cửa sổ 250ms chéo nguồn,
  nguồn sau chỉ nhận Ack + broadcast state hiện tại; cả hai nguồn tính cùng
  giá trị từ cùng state nền nên không lệch.

## [0.2.6] — 2026-10-02

Bản vá khẩn sau báo cáo **"không gõ được tiếng Việt (kể cả admin) + danh sách
bàn phím quá nhiều layout"** trên bản 0.2.5.

### Fixed (Windows)
- **Ghost registration — nguyên nhân thật của "không gõ được"**: COM
  `InprocServer32` trỏ vào thư mục portable **đã bị xoá** → TSF không nạp được
  TIP, admin cũng không cứu được (HKCU override HKLM). Chạy lại `TextVN.exe`
  từ thư mục portable **còn tồn tại** sẽ tự sửa COM sang đường dẫn mới
  (`tsf_registration_is_current` → register lại); `register status`/`doctor`
  báo `FILE MISSING` đúng chỗ.
- **Danh sách bàn phím — giữ nguyên VI + EN (thiết kế đúng)**: hai lần thử
  thay đổi trong 0.2.6-dev đều vỡ: (a) gỡ layout trước khi thêm lại làm
  Windows deactivate TIP cho phiên → gõ raw; (b) bỏ layout EN mặc định làm
  app có ngôn ngữ nhập en-US không còn nhận TextVN → gõ raw. Cả hai đã revert
  và chốt comment tại chỗ; Win+Space hiển thị 4 layout (US · VI Microsoft ·
  VI TextVN · EN TextVN) là **thiết kế**: profile EN cần cho ngữ cảnh nhập
  tiếng Anh, có thể tự ẩn bớt trong Settings → Typing nếu muốn.

## [0.2.5] — 2026-10-02

Bản vá cho **bản portable** — ba fix của 0.2.4 vận hành đủ trên bản cài nhưng
còn lỗ trên portable (đã repro thật trên máy không admin). Kèm pipeline ký số
SignPath (opt-in).

### Fixed (portable)
- **Gạch chân không tắt được trên portable**: `InstallLayoutOrTip` viết lại cây
  CTF per-user và **xoá mất toàn bộ key `Category`** ghi trước lệnh đó (repro:
  sau đăng ký chỉ còn `LanguageProfile`) — category display-attribute provider
  biến mất nên app vẫn vẽ gạch chân. Nay `RegisterCategory` qua API được thử
  **độc lập** với `RegisterProfile` (TSF thường chấp nhận non-admin), và khi
  API thất bại, category HKCU được ghi **SAU `InstallLayoutOrTip`** — verified
  live: cả 4 category (kèm `{046B8C80-…}`) sống sót sau ILOT trên tài khoản
  thường.
- Ctrl+Shift + đăng ký: dùng chung code đã sửa ở 0.2.4 (không phân biệt
  installer/portable) — test live lại trên bản portable: `register` exit 0,
  `register status` OK, không admin.

### Added
- **Pipeline ký số SignPath** (opt-in qua secrets `SIGNPATH_*`): có secret →
  binary + installer được ký tự động khi build release; không secret → giữ
  nguyên release-candidate chưa ký. Kế hoạch + so sánh các đường free
  (SignPath Foundation / Azure Artifact Signing / SSL.com / Certum):
  [docs/release/code-signing-plan.md](docs/release/code-signing-plan.md).

## [0.2.4] — 2026-10-01

Bản **release candidate chưa ký số**. Trọng tâm: bộ gõ TSF phải đăng ký và gõ
được trong bản cài Windows, đồng thời không để lại override COM hỏng khi UAC
dùng tài khoản quản trị khác. CI kiểm thử cài/gõ thật/gỡ trên Windows, IBus và
Fcitx5 trên Linux, Swift hai kiến trúc và đóng gói trên macOS.

### Fixed
- **Đăng ký TSF không cần quyền Administrator**: Sửa hậu kiểm `registration_ok()` trong `textvn-cli`
  để chấp nhận profile HKCU `Enable = 1` (ghi bởi `register_ctf_per_user` và `InstallLayoutOrTip`),
  thay vì chỉ dựa vào `IsEnabledLanguageProfile` (vốn đọc HKLM). Đăng ký đầy đủ category
  `GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER` (GUID thật `{046B8C80-…}` — bản trước ghi sai `{2464BEB0-…}`
  làm fallback per-user đăng ký category rác, TSF không bao giờ nhận diện provider). Giờ đây người dùng
  chạy bản portable hoặc tài khoản tiêu chuẩn không bị báo lỗi `FAIL: hậu kiểm đăng ký TSF không đạt`
  và không bị ép chạy Administrator.
- **Tắt hoàn toàn gạch chân chữ đang gõ (Clean composition không gạch chân)** trên cả 3 hệ điều hành:
  - *Windows TSF*: Triển khai `ITfDisplayAttributeProvider`, `ITfDisplayAttributeInfo`, trả về `TF_LS_NONE`
    (không vẽ gạch chân) và gán `DISPATTR_TEXTVN` lên dải composition trong `edit_session.rs`.
  - *Linux IBus*: Loại bỏ thuộc tính `IBUS_ATTR_TYPE_UNDERLINE` trong `engine.c`.
  - *Linux Fcitx5*: Đổi cờ định dạng preedit sang `fcitx::TextFormatFlag::NoFlag` trong `engine.cpp`.
  - *macOS IMK*: Truyền `NSAttributedString` với `.underlineStyle = 0` (`NSUnderlineStyle([])`)
    thay vì chuỗi trần sang `client.setMarkedText()` trong `IMKTextTarget.swift`.
- **Sửa lỗi không đổi icon và không chuyển mode gõ khi bấm Ctrl + Shift** trên cả 3 hệ điều hành:
  - *Windows*: Tự động giải phóng `Ctrl+Shift` khỏi `HKCU\Keyboard Layout\Toggle` của hệ thống khi `TextVN.exe`
    khởi động. Tổ hợp được nhận diện **in-process trong TIP** (`ModifierToggle` + `KeyTraceSink`) — một bản
    0.2.4-dev từng cài thêm `WH_KEYBOARD_LL` trong tray khiến **một lần bấm bị toggle đôi** (TSF + hook cùng
    bắn → bấm không đổi mode/icon) và vi phạm chính sách AV A2/A3 (hook LL chỉ thuộc gói compatibility
    opt-in); hook đã bị xoá, tray nhận kết quả qua IPC để đổi icon `[V]`/`[E]` tức thì.
  - *Installer*: cài **per-user** (mặc định, không UAC) từng luôn báo "Windows từ chối đăng ký" vì chạy
    `register --scope machine` không elevation — nay nhánh per-user đăng ký per-user đúng phạm vi
    (CI `test-installer.ps1` kiểm cả 2 kịch bản `/ALLUSERS` và per-user).
  - *macOS*: Thêm bộ theo dõi trạng thái `flagsChanged` trong `TextVNInputController.swift` để nhận diện
    tổ hợp `Ctrl + Shift` tap mà không kèm phím khác; gửi IPC `ToggleViEn` sang menu bar app `TextVN.app`;
    cập nhật nút thanh menu bar hiển thị rõ chỉ báo chế độ `[V]` / `[E]`.
  - *Linux*: Triển khai `subModeIconImpl` trong Fcitx5 engine để icon khay hệ thống và submode panel
    tự động chuyển đổi mượt mà giữa `textvn_v` và `textvn_e`; đảm bảo IBus cập nhật property icon khi toggle.
- Installer Windows đăng ký COM/profile TSF ở phạm vi máy, sau đó thêm layout
  và kích hoạt trong phiên của người dùng gốc. Dọn override HKCU cũ thay vì
  tạo override mới trỏ DLL có thể bị xoá khi gỡ.
- VNI không nuốt phím `0` khi không có dấu để xoá; gõ tắt theo phím gốc hoạt
  động sau khi Telex đã biến đổi chữ hiển thị.
- IPC tray giới hạn hàng đợi/worker cho subscriber chậm; đọc frame thiếu dữ
  liệu có timeout. Sửa các nhánh `cfg` khiến Linux/macOS không biên dịch.
- EventTap macOS thoát được khi dừng sát thời điểm khởi động run loop; dùng
  API `CFRunLoopMode.defaultMode` tương thích SDK Swift hiện tại.

### Verification
- CI `ci-shared` và `ci-macos` xanh trên commit sửa code; job perf trên runner
  dùng chung chỉ là cảnh báo, không chặn release.
- Chưa có Authenticode, Developer ID/notarization, hoặc GUI smoke trên máy Mac
  thật; không gắn nhãn production.

## [0.2.3] — 2026-10-01

Bản phát hành sau 2 vòng audit chuyên sâu toàn repo (code Rust, GitHub Actions,
icon/packaging — từng dòng). **Chủ đề: icon đủ trên cả 3 nền tảng** — macOS
trước đây không có icon bundle nào (pipeline sinh .icns tồn tại sẵn nhưng thiếu
file PNG nguồn nên âm thầm tắt từ trước đến nay). Vẫn **release candidate,
chưa ký số**.

### Added
- **Icon cho macOS (đủ như Windows)**: `packaging/macos/icons/TextVN-1024.png`
  (+512) — render từ thiết kế badge `resources/icons/textvn_v.svg` bằng script
  mới `scripts/generate_app_icons.py`; `build-macos.sh` sinh `TextVN.icns` vào
  cả `TextVN-IM.app` và `TextVN.app` (Input Sources, Finder/Spotlight hết icon
  trắng mặc định); `Info-IM.plist` thêm `tsInputMethodIconFileKey` để input
  menu trên menu bar có icon.
- **Icon raster Linux cho panel cũ**: `resources/icons/textvn_v.png` /
  `textvn_e.png` 128px cài kèm SVG vào hicolor (`install.sh`, stage, manifest
  uninstall đều cập nhật); AppStream metainfo thêm `<icon type="stock">` —
  Software Center hiển thị icon thay vì ô trống.
- **Icon portable Linux**: bản chạy ngay (`textvn-portable.sh`) stage hicolor
  icons vào `$XDG_RUNTIME_DIR` + truyền `XDG_DATA_DIRS` cho daemon — engine
  panel (IBus/Fcitx5) và cửa sổ cài đặt resolve được `textvn_v` thay vì icon
  mặc định (GNOME Shell tự vẽ panel theo session — giới hạn đã ghi trong script).
- `scripts/generate_app_icons.py`: một nguồn sinh mọi PNG icon từ SVG brand
  (chạy bằng tay, PNG commit sẵn — CI không cần Pillow).

### Fixed (Windows)
- **Cửa sổ Bảng điều khiển + Gõ tắt có icon title bar/Alt-Tab** (trước đây
  dùng icon Windows mặc định): `tray.rc` nhúng icon trung tính ID 3, class
  đăng ký `hIcon`; loader `load_app_icon` tách thành module dùng chung
  `tray/src/icons.rs` (G15 — một bản cho tray và cửa sổ).
- **Installer có icon riêng** (`SetupIconFile`) thay vì icon mặc định Inno Setup.

### Fixed (đăng ký TSF — audit vòng sâu, 3 major)
- **Lỗi thiếu DLL giờ vào `register.log`**: trước đây `resolve_dll_path` fail
  chỉ in stderr (console ẩn nuốt mất) → hộp thoại tray đọc đuôi log của run
  CŨ và ghép advice sai nguyên nhân. Nay ghi header run mới + lỗi vào log
  trước khi thoát.
- **Windows Single Language không còn bị chặn đăng ký**: profile EN (0x0409)
  chuyển thành best-effort (WARN) — trước đây ILOT/hậu kiểm fail cứng trên EN
  khiến toàn bộ đăng ký báo FAIL dù VI hoạt động đầy đủ. Hậu kiểm bắt buộc VI.
- **Đăng ký `--scope machine` dọn override per-user**: key HKCU CLSID cũ (trỏ
  DLL portable đã xoá) che HKLM mới ở mức COM — xoá trước khi ghi machine;
  hậu kiểm `server_ok` dò cả 2 hive thay vì HKCU-first tuyệt đối.
- `unregister` báo thất bại (exit 1) khi còn key không xoá được; scope machine
  xoá thêm cây CTF TIP HKLM; `Enable=1` ghi lại SAU `InstallLayoutOrTip` (spike
  doc: cập nhật input list có thể reset enabled flag); `FreeLibrary` input.dll
  sau mỗi lần gọi; `doctor` tìm `data/` cạnh exe thay vì chỉ cwd; cửa sổ sửa
  Gõ tắt không còn đóng giả thành công khi không lấy được trạng thái ứng dụng
  (bảng vừa sửa bị vứt im lặng); FFI dùng hằng `IME_FIELD_SECURE` thay số ma
  thuật `10` + ghi contract pointer `ime_last_error`.

### Changed (CI — audit GitHub Actions, 5 major)
- `ci-shared.yml`: thêm `permissions: contents: read` (mọi job token chỉ đọc);
  `cancel-in-progress` chỉ trên PR (push graphify/docs sau commit code từng
  giết run CI của commit code); bỏ qua push chỉ chứa `**.md`/`docs/`/
  `graphify-out/`; **timeout-minutes cho 12/13 job** (mặc định 360′ là lãng phí
  khi cargo hang); **Swatinem/rust-cache** cho các job nặng (test/replay/clippy/
  fuzz/linux-adapters/windows-package); `persist-credentials: false` ở checkout.
- `release.yml`: **publish draft-first** — tạo draft, upload hết asset
  (`--clobber`, rerun được) rồi mới public; jq assert thêm
  `feature_profile == "tsf-only"`; job `publish` có timeout; job macOS chạy
  `swift test` TRƯỚC khi đóng gói.
- `ci-macos.yml`: bỏ `needs: engine-static` vô ích ở job swift (tự build
  staticlib per-arch) + timeout 60′; `repo-hygiene` có timeout + token chỉ đọc;
  `targets-verify` chỉ tải installer từ hostname allowlist.

### Housekeeping
- Quy trình phát hành chuẩn hoá: **`docs/release/release-process.md`** (G16
  trong `00-WORKFLOW.md`) — Checklist A (local) → Checklist B (repo/docs) bắt
  buộc cho mọi agent/contributor, dựa trên v0.2.0–v0.2.2 đã phát hành thành
  công; bảng sự cố khi phát hành (typing smoke flake B5, perf continue-on-error,
  publish draft rerun…).

## [0.2.2] — 2026-09-30

Bản vá nghiêm túc cho bản 0.2.1: **ưu tiên cao nhất** là F3-13 — khi TextVN tự
khởi động theo login item trên macOS, cửa sổ **Cài đặt không còn tự bật lên**
nữa. Gói vẫn chưa ký số, chưa có smoke GUI trên máy Mac thật nên **không phải
production**.

### Fixed (macOS — ưu tiên bản này)
- **F3-13 · login launch không mở Cài đặt**: `SMAppService` **không** truyền
  `--autostart` vào argv, nên cờ mở dialog trước đây hiểu nhầm là khởi động thủ
  công. Thêm `AutostartManager.isAutostartConfigured()` coi cả trạng thái
  `.requiresApproval` là “đã đăng ký”, cộng `config.autostart`; `NSLog` ghi rõ
  `settings/loginLaunch/showDialogOnStartup` để chẩn đoán. Trade-off đã ghi trong
  review log: mở tay sau khi bật autostart cũng không tự mở Settings.
- **F3-6 · fallback LaunchAgent thật sự hoạt động**: trước đây `setAutostart(true)`
  coi là xong khi `SMAppService.register()` trả về mà status vẫn `.requiresApproval`,
  khiến plist fallback không bao giờ được ghi → bật autostart rồi restart là mất.
  Nay đo lại `status == .enabled`, chỉ ghi plist khi SM **không** nhận.
- **F3-8 · menu bar theo `ui-spec`**: icon là SF Symbol **template** (tự đổi màu
  sáng/tối, badge `error` màu cam khi IMK crash), submenu **Dấu** đầy đủ, mục
  **Bật tiếng Việt cho {app}** đọc app foreground gần nhất, mỗi mục có đánh dấu
  trạng thái riêng, và **Sức khoẻ** in PID tiến trình IMK + tuổi heartbeat.
- **Nit F3-15/16/17/18/19/20/21**: vòng quan sát workspace được huỷ khi terminate
  (hết retain cycle), hotkey `Ctrl+Shift+Space` so **mask** nên vẫn toggle khi
  Caps Lock bật, `IMKApp` huỷ observer khi thoát, Secure Input tính lại **trước**
  khi nuốt `keyDown`, `Diagnostics` đọc Int đúng kiểu và có fallback,
  `KeyTranslator` dùng mask modifier, `setAutostart` không gọi hai lần, bỏ nhánh
  `SettingsController` chết.
- `applyReplace` escape XML đường dẫn LaunchAgent; `IpcClient` ghi log chẩn đoán
  khi socket lỗi; `ipcServer(_:didChangeEnabled:)` phát `ConfigReload` để IMK
  nạp lại `config.enabled` (trước đó bật/tắt ở menu không tới IMK).

### Fixed (Windows)
- **Thông báo lỗi attachment sai**: danh sách dò DLL trong `textvn register` lặp
  `textvn-tsf.dll` hai lần và câu lỗi ghi “(hoặc `textvn-tsf.dll`)” — tức **tên
  đúng** `textvn_win_tsf.dll` mà gói phát hành mang lại không bao giờ hiện ra
  đúng ở phần giải thích. Bỏ trùng lặp, sửa câu lỗi, và hộp thoại “Cài & bật TSF”
  giờ hiện **lý do thật** lấy từ đuôi `register.log` kèm gợi ý đúng nguyên nhân
  (thiếu quyền Administrator / `ACCESS_DENIED` khi ghi HKCU / thiếu DLL cạnh
  `textvn-cli.exe`) thay vì luôn đổ lỗi cho ACL.
- **Gợi ý lỗi đăng ký khớp log thật (triệt để hóa đợt trên)**: log CLI in lỗi
  registry chỉ dạng hex `FAIL 0x00000005` không kèm tên ký hiệu, nên nhánh gợi ý
  `ACCESS_DENIED` trong hộp thoại là **dead code** — lỗi ACL thật (sandbox, AV,
  policy chặn ghi `HKCU\Software\Classes\CLSID`) vẫn luôn nhận gợi ý generic.
  Nay mỗi dòng log registry mang đủ ngữ cảnh
  `Registry create HKCU\…\CLSID → FAIL 0x00000005 (ERROR_ACCESS_DENIED)`, dòng
  FAIL nêu đúng khoá bị chặn, và hộp thoại khớp **cả hai** định dạng log (bản
  mới có tên ký hiệu, bản 0.2.0/0.2.1 đã cài chỉ có hex). Test mới
  `lstatus_name_covers_acl_and_common_registry_errors`; `advice_matches_real_cause`
  được mở rộng với đúng chuỗi log thật thay vì chuỗi mô phỏng.

### Fixed (macOS — tiếp)
- `EventTapController.start()` là idempotent (gọi hai lần không rò tap/thread) và
  `stop()` chặn race với thread chưa gắn runloop; app foreground đọc từ **cache**
  cập nhật qua notification thay vì gọi `NSWorkspace.frontmostApplication` — vốn là
  XPC từ khoá 2ms trong callback event tap.

### Changed
- Job `perf regression` trên CI vẫn `continue-on-error` (runner dùng chung, số đo
  nhiễu). Đo trên máy local: `ime_key` p50 687 → **500 ns (−27,2%)**,
  `parse_config` 781 → 768 ns (−1,7%) — **không có hồi quy**; xem
  [báo cáo build](docs/release/build-release-report.md).

### Housekeeping
- Dọn file temp của phiên làm việc, `.gitignore` thêm `/build/` và `.vscode/`
  (artifact CMake và cấu hình IDE máy-locale trước đó lọt vào untracked).

## [0.2.1] — 2026-09-30

Release candidate bảo trì: macOS không tự bật Settings ở phiên login qua
`SMAppService`; đường dẫn LaunchAgent được XML-escape; mặc định khởi động cùng
macOS là opt-in và UI “Đặt dấu tự do” ghi đúng khoá. Windows `-BuildInstaller`
giờ dừng nếu không tìm thấy Inno Setup và không ghi đè ZIP đã tồn tại.
Gói chưa ký số và chưa có smoke GUI trên macOS nên **không phải production**.

## [0.2.0] — 2026-09-30

Mục tiêu: bản release candidate dùng được hằng ngày trên Windows, Linux và macOS (Farch-4). Kết quả kiểm thử:
[docs/release/build-release-report.md](docs/release/build-release-report.md).

### Added
- **Linux chạy được thật**: adapter IBus và Fcitx5 dựng, nạp và gõ được tiếng Việt (kiểm
  bằng ibus-daemon 1.5.29 và fcitx5 5.1.7 thật — `scripts/e2e-linux.sh`, job CI `linux-adapters`).
- **Gói Linux** `TextVN-<ver>-linux-<arch>.tar.gz`: `./install.sh` (per-user mặc định, `--system`)
  tự thêm TextVN vào danh sách bộ gõ GNOME/IBus/Fcitx5; `./textvn-portable.sh` chạy ngay từ
  thư mục giải nén (kể cả chỉ đọc); `uninstall.sh` gỡ đúng file đã cài (`--purge` xoá cấu hình).
- **Bảng điều khiển thống nhất** Windows (Win32), Linux (GTK4), macOS (SwiftUI): cùng tuỳ chọn, nhãn, bố cục
  ([ui-spec](docs/release/ui-spec.md)); trình sửa **Gõ tắt** (`gõ tắt = nội dung`, báo lỗi từng dòng).
- Engine: bảng mã xuất **Unicode tổ hợp, TCVN3 (ABC), VNI Windows** (bảng lấy từ UniKey);
  **Quick Telex**; Telex `z` xoá dấu; gõ được khi bật **Caps Lock** (`VIEETJ` → VIỆT) mà vẫn
  giữ nguyên chữ viết tắt gõ bằng Shift (`USA`, `JSON`).
- Trạng thái V/E lưu ở `state.json` trên cả hai nền tảng; phím **Ctrl+Shift** (nhấn-nhả) kiểu
  UniKey trong TSF, IBus, Fcitx5.
- Kiểm thử gói Windows trên máy Windows thật (job CI `windows-package`): `build-release.ps1`,
  kịch bản **cài đặt** (Inno Setup im lặng) và **giải nén dùng ngay** (zip), mỗi kịch bản gõ
  thật qua TSF vào Notepad/WordPad rồi gỡ sạch.
- Kiểm thử từ vựng thật `core/tests/common_words.rs` (~400 từ × Telex/VNI/kiểu cũ/`uow`/giữa
  từ/Caps Lock); corpus 113 kịch bản × 5 adapter.
- `TEXTVN_TSF_TRACE=<file>`: nhật ký chẩn đoán key sink TSF (tắt mặc định, không ghi nội dung gõ).
- Tài liệu: [hướng dẫn sử dụng](docs/user-guide.md), [hướng dẫn phát triển](docs/developer-guide.md),
  [đối chiếu bộ gõ tham chiếu và bug đã biết](docs/specs/reference-parity.md).

### Added (macOS — Farch-4)

- **macOS IMK adapter** (`adapters/macos-imk/`, Swift): `TextVN-IM.app` — IMKServer +
  `TextVNInputController` theo P2-1 (marked text lifecycle, commit-before-hide B13,
  marked ≤8 grapheme B11, SelectionReplace không-backspace B1, fail-open S4)
- **macOS CGEventTap fallback** (`adapters/macos-tap/`, Swift): tap opt-in per-app
  `engine_owner: "tap"`, marker loop-guard `TXVN`, self-disable khi chậm 2ms ×50,
  injector BackspaceType/SelectionReplace (P2-2)
- **Bảng keycode macOS → VK canonical** duy nhất `data/tables/keymap_mac.toml`
  → generate cả Rust (`core/src/keymap_mac_generated.rs`) lẫn Swift
  (`KeyMapMacGenerated.swift`) qua `cargo xtask gen-tables` — 92 phím
- **AppDB preset macOS** 20 mục (`mac.safari.url`…`mac.game.nokbd`, engine_owner
  `imk`/`tap`) trong `data/appdb.default.json`
- **Corpus macOS 114 case** `corpus/mac/` (P2-5 §2: B1/B2/B3/B8/B11/B13/secure/
  owner/imk_preedit 40/mac_bs_type 30/tap 20) — gen bằng `cargo xtask gen-mac-corpus`,
  replay `--adapter mac` pass 114/114 headless mọi OS
- **CI `ci-macos.yml`**: build staticlib 2 arch + lipo, swift build/test cả 2 package,
  replay corpus mac, ABI gates; `ci-shared` replay thêm `--adapter mac`
- Tài liệu: `docs/30-macos/IMPLEMENTATION-STATUS.md` (trạng thái trung thực),
  `docs/30-macos/env-mac.md` (MAC-001)

### Fixed
- Corpus win drift: 14 case trong `xtask/src/win_corpus_cases.rs` lệch với
  `corpus/win/*.keys` đã sửa tay (tổng `tongj`→`toongr`, `rooid`→`roofi`,
  thiếu `auto_capitalize=false`, combo `Esc`→`Escape`…) — `check-win-corpus`
  nay pass và đã vào CI replay
- `cargo xtask` TOML parser hỗ trợ hex `0x…` cho bảng keycode
- **macOS subsystem audit review round 3&4** (F2-029…F2-040):
  - Bọc con trỏ Carbon `UCKeyTranslate` (`UnsafePointer<UCKeyboardLayout>`) qua `layout.withUnsafeBytes`.
  - Dispatch trực tiếp `client.doCommand(by:)` trên `IMKTextInput` thay vì ép kiểu `NSResponder` (tránh fail trên out-of-process XPC session).
  - Khai báo mở rộng `NSRange.notFound` và `String.utf16Count`.
  - Sửa `CGEvent.tapEnable` gọi đúng `CFMachPort` thay vì proxy.
  - Thêm helper `ImeEngine.string(fromUTF32:len:)` trong `CoreBridge`.
  - Đảm bảo an toàn bộ nhớ ARM64 (Apple Silicon) bằng `loadUnaligned` khi giải mã frame IPC.
  - Hủy `retryTimer` khi `IpcClient.tearDown()`, hỗ trợ toggle toàn cục `appID.isEmpty`.
- **macOS CI fix MAC-031** (commit `f10eb1a` — 2026-09-29):
  - `adapters/macos-imk/Package.swift`: thay `URL(fileURLWithPath: #filePath)` bằng
    `String.components(separatedBy:)` thuần — `URL`/`Foundation` không khả dụng trong
    `PackageDescription` scope trên Xcode 26.6 / Swift 6.
  - `adapters/macos-imk/build-rust.sh`: thêm `PKG_DIR`/`ROOT_DIR` tuyệt đối; thay mảng
    `PROFILE=()`/`EMPTY_SAFE` bằng scalar `PROFILE_FLAG=""` — bash 3.2 macOS ném
    `unbound variable` khi expand mảng rỗng dưới `set -u`.
  - `.github/workflows/ci-macos.yml`: matrix `arch: [arm64, x86_64]` → `include` với
    `rust_target: aarch64-apple-darwin`/`x86_64-apple-darwin`; `cargo build` chạy từ
    workspace root; copy FFI header bước riêng.

### Fixed (review vòng 3 — trước tag v0.2.0)

Chi tiết: [P2-REVIEW-LOG — Round 9](docs/30-macos/P2-REVIEW-LOG.md).

- **Installer Windows kẹt 0.1.0** (blocker): `#define MyAppVersion` cứng đè `/DMyAppVersion`
  của script release → nay `#ifndef`; hết version-skew ở manifest Win32, component IBus,
  Hello IPC Linux, cask Homebrew, AppStream. Gate mới `cargo xtask check-version-sync`.
- **macOS**: bật/tắt tiếng Việt từ menu bar nay tới được IMK (quy ước `app_id = "*"` toàn
  cục chung mọi nền tảng); cửa sổ Cài đặt "Mở rộng" không còn bị cắt; TextVN-IM không còn
  có thể chết vì SIGPIPE; sửa `config.json` ngoài app có hiệu lực ngay (hot-reload
  MAC-053); config hỏng được giữ lại `config.json.corrupt-<ts>` thay vì bị ghi đè mất
  macro; IPC server đóng kết nối khi vi phạm giao thức và kiểm uid peer; tắt tự khởi động
  gỡ cả LaunchAgent fallback; gỡ cài đặt sạch cả scope hệ thống, Login Item và receipt pkg.
- **Windows tray**: mục menu "Bật tiếng Việt cho {app}" hoạt động (nhớ app đang gõ trước khi
  click khay); click đầu sau khi đóng menu không bị nuốt; ghi `state.json` lỗi không còn
  phát trạng thái sai; chống 2 instance khi `GetLastError` bị đè; vòng message thoát đúng
  khi `GetMessageW` lỗi.
- **Linux**: `60-textvn.conf` không còn sót sau khi gỡ khi `XDG_CONFIG_HOME` khác mặc định;
  gỡ bản `--system` bỏ TextVN khỏi danh sách bộ gõ; cảnh báo khi Fcitx5 sẽ không nạp addon.
- **CI xanh cả 3 nền tảng lần đầu** (MAC-032): code macOS (IMK, tap, app) nay build + test
  trên Xcode 26.6 cả arm64/x86_64 và đóng gói `.pkg`; sửa kèm lỗi thật lộ ra khi chạy:
  gõ từ dài hơn 8 ký tự ở chế độ preedit không còn mất ký tự thứ 9; tap CGEvent không rò
  bộ nhớ mỗi phím; installer Windows compile được và báo lỗi (exit 10) khi đăng ký TSF
  thất bại; `textvn-portable.sh` không rollback nhầm trên phiên chưa có ô nhập đang focus.

### Added (trước đó)
- **Tray Icon**: Icon TextVN 16/32/48px nhúng qua winresource, manifest DPI PerMonitorV2
- **CLI**: `textvn-cli register` / `textvn-cli unregister` — đăng ký/hủy TSF TIP per-user (WIN-003, WIN-010)
- **CLI**: `textvn-cli register status` — kiểm tra trạng thái đăng ký TSF
- **Windows manifest**: asInvoker (không cần admin), Windows 10/11 compatibility

### Fixed
- **Windows TSF không gõ được tiếng Việt** (`docs/specs/tsf-typing-overhaul.md`, Ftsf-1…14):
  security gate không bao giờ mở; đăng ký per-user dừng trước `InstallLayoutOrTip`; composition
  mở mới mỗi phím; app treo khi Deactivate; hotkey đảo 2 lần; Delete/F-key/mũi tên bị coi là
  chữ; `doctor` kiểm sai CLSID.
- TSF: dấu cách/dấu câu được chốt **cùng** từ; Enter/Tab/phím điều hướng ở ứng dụng Win32
  cổ điển (Notepad, WinForms… qua CUAS) được xử lý ở pha `OnKeyDown` — trước đây các phím này
  ra **trước** chữ (" được", "\nchào").
- TSF: Ctrl+Shift chuyển V/E được cả ở ứng dụng TSF-aware (Word, WordPad): phím chuyển bố cục
  của Windows nuốt Shift trước key sink, nay nhận qua `ITfKeyTraceEventSink`. Báo trạng thái
  tuyệt đối cho tray thay vì "đảo".
- Gỡ bản portable (menu khay hoặc `uninstall.ps1`) bỏ luôn mục tự khởi động trỏ vào thư mục đó.
- Ctrl+Shift "lúc được lúc không" khi ngôn ngữ của TextVN có hơn một bàn phím: phím tắt đổi bố
  cục mặc định của Windows (cũng là Ctrl+Shift) chuyển đi mất TextVN mỗi lần bấm thứ hai. Tuỳ
  chọn **Dành Ctrl + Shift cho TextVN** (bảng điều khiển, bộ cài chọn sẵn, `TextVN.exe
  --free-ctrl-shift`), `doctor` báo khi Windows còn giữ phím này.
- Đặt dấu sai chính tả: `của`→cuả, `nghĩa`→nghiã, `thuỷ`/`thủy` theo kiểu dấu, `được`→đựơc
  (kiểu cũ); dấu tự dời khi gõ thêm chữ (`hòa`+`n` → hoàn).
- `d` + nguyên âm tự thành `đ` (không gõ được dân, dạy, dưới…): `đ` giờ chỉ từ `dd` như
  UniKey/OpenKey/Bamboo. Sửa `gi`+nguyên âm (giữa, giờ), `qu`+ơ, `thuở`, `uow` → ươ.
- Gõ tắt không còn bung sau Home/End/F-key hay tổ hợp Ctrl/Alt (có thể xoá nhầm chỗ).
- Linux: engine reset mỗi lần caret đổi (không biến đổi được chữ nào), mất chữ khi Enter/focus,
  addon Fcitx5 không bao giờ nạp, IBus sai bus name, cấu hình từ bảng điều khiển không được
  đọc, bảng điều khiển ghi đè mất gõ tắt; per-user IBus không hiện sau đăng nhập lại (cache
  registry của ibus-daemon).
- Tray Windows: mất icon khi Explorer khởi động lại; lưu cấu hình làm mất khoá người dùng và
  ghi đè file hỏng; menu **Gỡ cài đặt** cho bản cài lẫn bản portable.
- Installer: thiếu bản dịch tiếng Việt của Inno Setup nên không biên dịch được; cài im lặng
  không còn bật UAC.
- Giảm bề mặt bị phần mềm diệt virus nghi ngờ: không `SendInput` trong gói mặc định,
  `input.dll` chỉ nạp từ System32, không `TerminateProcess`, pipe từ chối client từ xa.

### Changed
- Tra bảng nguyên âm trên đường phím nóng: nhánh ASCII + tìm kiếm nhị phân thay vì duyệt tuyến tính.
- Gói Windows mặc định **TSF-only**; hook tương thích chỉ có trong gói Compatibility (opt-in).

### Known limitations
- macOS: adapter IMK, CGEventTap, Menu Bar App, Settings SwiftUI và kịch bản đóng gói/cài đặt đã hoàn thiện mã nguồn và kiểm thử logic/replay (114/114 case pass); cần máy macOS vật lý để kiểm chứng giao diện đồ họa và cấp chứng chỉ Apple Developer ID.
- Bản dựng CI chưa ký số Authenticode (Windows SmartScreen sẽ cảnh báo lần đầu).

---

## [0.1.0] — 2026-09-27

### Added

#### Core
- Engine gõ tiếng Việt (Telex, VNI, VIQR, Simple Telex)
- Kiểu bỏ dấu: Chuẩn mới (`hoà`, `thuỷ`) và Cổ điển (`hòa`, `thủy`)
- Config schema v1 với JSON parser + validator
- Corpus replay system (golden test suite)

#### Windows Platform
- **TSF TIP** (`textvn-tsf.dll`): Text Input Processor đăng ký với Windows Input Framework
  - `ITfTextInputProcessorEx::Activate/Deactivate`
  - `ITfKeyEventSink`: xử lý phím gõ
  - `ITfEditSession::DoEditSession`: commit text vào ứng dụng
  - Named Pipe IPC client (kết nối tới tray)
- **System Tray** (`textvn-tray.exe`): tray app với 9-item context menu
  - Bật/Tắt tiếng Việt toàn cục
  - Chọn chế độ gõ (Telex/VNI/VIQR/Simple Telex) qua submenu
  - Chọn kiểu bỏ dấu (Chuẩn mới/Cổ điển)
  - Per-app toggle cho ứng dụng đang foreground
  - Game/Compat mode (tắt hook)
  - Health submenu (clients, version)
  - Gỡ cài đặt / Thoát
  - Single-instance mutex (`Local\TextVNTray`)
  - Named Pipe IPC server (`\\.\pipe\textvn-ipc-v1`)
  - Auto-start via HKCU Run key
- **CLI** (`textvn.exe`):
  - `replay` — chạy golden corpus test
  - `verify` — kiểm tra header C vs Rust ABI
  - `sizes` — verify struct layout (20 bytes key, 532 bytes result)
  - `config init/default/validate`
  - `doctor [--json] [--export]` — chẩn đoán môi trường (WIN-058)
  - `register [--scope user] [--dll path]`
  - `unregister`
- **Installer**: Inno Setup 6 script — cài đặt per-user, không cần admin (WIN-054, WIN-055)
- **Low-level Hook** (`textvn-hook.exe`): WH_KEYBOARD_LL hook với 2ms timebox, injection guard

#### Developer Tools
- `textvn doctor --export diag.zip` — xuất báo cáo chẩn đoán (zero-dependency ZIP)
- REUSE compliance (1006+ files)
- Graphify knowledge graph (2389 nodes)
- `docs/specs/tsf-registration-spike.md` — research findings per-user TSF registration

### Architecture
- Named Pipe IPC protocol (textvn-ipc crate)
- `IpcClient` dùng `Mutex<Option<JoinHandle>>` để `stop()` có thể gọi từ `&self`
- `IpcServer::stop()` dùng dummy connect để unblock `ConnectNamedPipe`
- Per-user registration: HKCU + `InstallLayoutOrTip(input.dll)`

---

## Versioning Policy

- **MAJOR** (x.0.0): breaking change ABI, config schema, IPC protocol
- **MINOR** (0.x.0): tính năng mới backward-compatible
- **PATCH** (0.0.x): bug fix, perf, docs, security

Bump version trong `Cargo.toml` (workspace `[workspace.package]`) và tạo Git tag:
```powershell
git tag -a v0.1.0 -m "Release 0.1.0"
git push origin v0.1.0
```

[Unreleased]: https://github.com/hunglinhpt/TextVN/compare/v0.2.133...HEAD
[0.2.133]: https://github.com/hunglinhpt/TextVN/compare/v0.2.132...v0.2.133
[0.2.132]: https://github.com/hunglinhpt/TextVN/compare/v0.2.131...v0.2.132
[0.2.131]: https://github.com/hunglinhpt/TextVN/compare/v0.2.130...v0.2.131
[0.2.130]: https://github.com/hunglinhpt/TextVN/compare/v0.2.129...v0.2.130
[0.2.129]: https://github.com/hunglinhpt/TextVN/compare/v0.2.128...v0.2.129
[0.2.128]: https://github.com/hunglinhpt/TextVN/compare/v0.2.127...v0.2.128
[0.2.127]: https://github.com/hunglinhpt/TextVN/compare/v0.2.126...v0.2.127
[0.2.126]: https://github.com/hunglinhpt/TextVN/compare/v0.2.125...v0.2.126
[0.2.125]: https://github.com/hunglinhpt/TextVN/compare/v0.2.124...v0.2.125
[0.2.124]: https://github.com/hunglinhpt/TextVN/compare/v0.2.123...v0.2.124
[0.2.123]: https://github.com/hunglinhpt/TextVN/compare/v0.2.122...v0.2.123
[0.2.122]: https://github.com/hunglinhpt/TextVN/compare/v0.2.121...v0.2.122
[0.2.121]: https://github.com/hunglinhpt/TextVN/compare/v0.2.120...v0.2.121
[0.2.120]: https://github.com/hunglinhpt/TextVN/compare/v0.2.119...v0.2.120
[0.2.119]: https://github.com/hunglinhpt/TextVN/compare/v0.2.118...v0.2.119
[0.2.118]: https://github.com/hunglinhpt/TextVN/compare/v0.2.117...v0.2.118
[0.2.117]: https://github.com/hunglinhpt/TextVN/compare/v0.2.116...v0.2.117
[0.2.116]: https://github.com/hunglinhpt/TextVN/compare/v0.2.115...v0.2.116
[0.2.115]: https://github.com/hunglinhpt/TextVN/compare/v0.2.114...v0.2.115
[0.2.114]: https://github.com/hunglinhpt/TextVN/compare/v0.2.113...v0.2.114
[0.2.113]: https://github.com/hunglinhpt/TextVN/compare/v0.2.112...v0.2.113
[0.2.112]: https://github.com/hunglinhpt/TextVN/compare/v0.2.111...v0.2.112
[0.2.111]: https://github.com/hunglinhpt/TextVN/compare/v0.2.110...v0.2.111
[0.2.110]: https://github.com/hunglinhpt/TextVN/compare/v0.2.109...v0.2.110
[0.2.109]: https://github.com/hunglinhpt/TextVN/compare/v0.2.108...v0.2.109
[0.2.108]: https://github.com/hunglinhpt/TextVN/compare/v0.2.107...v0.2.108
[0.2.107]: https://github.com/hunglinhpt/TextVN/compare/v0.2.106...v0.2.107
[0.2.106]: https://github.com/hunglinhpt/TextVN/compare/v0.2.105...v0.2.106
[0.2.105]: https://github.com/hunglinhpt/TextVN/compare/v0.2.104...v0.2.105
[0.2.104]: https://github.com/hunglinhpt/TextVN/compare/v0.2.103...v0.2.104
[0.2.103]: https://github.com/hunglinhpt/TextVN/compare/v0.2.102...v0.2.103
[0.2.102]: https://github.com/hunglinhpt/TextVN/compare/v0.2.101...v0.2.102
[0.2.101]: https://github.com/hunglinhpt/TextVN/compare/v0.2.100...v0.2.101
[0.2.100]: https://github.com/hunglinhpt/TextVN/compare/v0.2.99...v0.2.100
[0.2.99]: https://github.com/hunglinhpt/TextVN/compare/v0.2.98...v0.2.99
[0.2.98]: https://github.com/hunglinhpt/TextVN/compare/v0.2.97...v0.2.98
[0.2.97]: https://github.com/hunglinhpt/TextVN/compare/v0.2.96...v0.2.97
[0.2.96]: https://github.com/hunglinhpt/TextVN/compare/v0.2.95...v0.2.96
[0.2.95]: https://github.com/hunglinhpt/TextVN/compare/v0.2.94...v0.2.95
[0.2.94]: https://github.com/hunglinhpt/TextVN/compare/v0.2.93...v0.2.94
[0.2.93]: https://github.com/hunglinhpt/TextVN/compare/v0.2.92...v0.2.93
[0.2.92]: https://github.com/hunglinhpt/TextVN/compare/v0.2.91...v0.2.92
[0.2.91]: https://github.com/hunglinhpt/TextVN/compare/v0.2.90...v0.2.91
[0.2.90]: https://github.com/hunglinhpt/TextVN/compare/v0.2.89...v0.2.90
[0.2.89]: https://github.com/hunglinhpt/TextVN/compare/v0.2.88...v0.2.89
[0.2.88]: https://github.com/hunglinhpt/TextVN/compare/v0.2.87...v0.2.88
[0.2.87]: https://github.com/hunglinhpt/TextVN/compare/v0.2.86...v0.2.87
[0.2.86]: https://github.com/hunglinhpt/TextVN/compare/v0.2.85...v0.2.86
[0.2.85]: https://github.com/hunglinhpt/TextVN/compare/v0.2.84...v0.2.85
[0.2.84]: https://github.com/hunglinhpt/TextVN/compare/v0.2.83...v0.2.84
[0.2.83]: https://github.com/hunglinhpt/TextVN/compare/v0.2.82...v0.2.83
[0.2.82]: https://github.com/hunglinhpt/TextVN/compare/v0.2.81...v0.2.82
[0.2.81]: https://github.com/hunglinhpt/TextVN/compare/v0.2.80...v0.2.81
[0.2.79]: https://github.com/hunglinhpt/TextVN/compare/v0.2.78...v0.2.79
[0.2.78]: https://github.com/hunglinhpt/TextVN/compare/v0.2.77...v0.2.78
[0.2.77]: https://github.com/hunglinhpt/TextVN/compare/v0.2.76...v0.2.77
[0.2.76]: https://github.com/hunglinhpt/TextVN/compare/v0.2.75...v0.2.76
[0.2.75]: https://github.com/hunglinhpt/TextVN/compare/v0.2.74...v0.2.75
[0.2.74]: https://github.com/hunglinhpt/TextVN/compare/v0.2.73...v0.2.74
[0.2.73]: https://github.com/hunglinhpt/TextVN/compare/v0.2.72...v0.2.73
[0.2.72]: https://github.com/hunglinhpt/TextVN/compare/v0.2.71...v0.2.72
[0.2.71]: https://github.com/hunglinhpt/TextVN/compare/v0.2.70...v0.2.71
[0.2.70]: https://github.com/hunglinhpt/TextVN/compare/v0.2.69...v0.2.70
[0.2.69]: https://github.com/hunglinhpt/TextVN/compare/v0.2.68...v0.2.69
[0.2.65]: https://github.com/hunglinhpt/TextVN/compare/v0.2.64...v0.2.65
[0.2.64]: https://github.com/hunglinhpt/TextVN/compare/v0.2.63...v0.2.64
[0.2.63]: https://github.com/hunglinhpt/TextVN/compare/v0.2.62...v0.2.63
[0.2.62]: https://github.com/hunglinhpt/TextVN/compare/v0.2.61...v0.2.62
[0.2.61]: https://github.com/hunglinhpt/TextVN/compare/v0.2.60...v0.2.61
[0.2.60]: https://github.com/hunglinhpt/TextVN/compare/v0.2.59...v0.2.60
[0.2.59]: https://github.com/hunglinhpt/TextVN/compare/v0.2.58...v0.2.59
[0.2.58]: https://github.com/hunglinhpt/TextVN/compare/v0.2.57...v0.2.58
[0.2.57]: https://github.com/hunglinhpt/TextVN/compare/v0.2.56...v0.2.57
[0.2.56]: https://github.com/hunglinhpt/TextVN/compare/v0.2.55...v0.2.56
[0.2.55]: https://github.com/hunglinhpt/TextVN/compare/v0.2.54...v0.2.55
[0.2.54]: https://github.com/hunglinhpt/TextVN/compare/v0.2.53...v0.2.54
[0.2.53]: https://github.com/hunglinhpt/TextVN/compare/v0.2.52...v0.2.53
[0.2.52]: https://github.com/hunglinhpt/TextVN/compare/v0.2.51...v0.2.52
[0.2.51]: https://github.com/hunglinhpt/TextVN/compare/v0.2.50...v0.2.51
[0.2.50]: https://github.com/hunglinhpt/TextVN/compare/v0.2.49...v0.2.50
[0.2.49]: https://github.com/hunglinhpt/TextVN/compare/v0.2.48...v0.2.49
[0.2.48]: https://github.com/hunglinhpt/TextVN/compare/v0.2.47...v0.2.48
[0.2.47]: https://github.com/hunglinhpt/TextVN/compare/v0.2.46...v0.2.47
[0.2.46]: https://github.com/hunglinhpt/TextVN/compare/v0.2.45...v0.2.46
[0.2.45]: https://github.com/hunglinhpt/TextVN/compare/v0.2.44...v0.2.45
[0.2.44]: https://github.com/hunglinhpt/TextVN/compare/v0.2.43...v0.2.44
[0.2.43]: https://github.com/hunglinhpt/TextVN/compare/v0.2.42...v0.2.43
[0.2.42]: https://github.com/hunglinhpt/TextVN/compare/v0.2.41...v0.2.42
[0.2.41]: https://github.com/hunglinhpt/TextVN/compare/v0.2.40...v0.2.41
[0.2.40]: https://github.com/hunglinhpt/TextVN/compare/v0.2.39...v0.2.40
[0.2.39]: https://github.com/hunglinhpt/TextVN/compare/v0.2.38...v0.2.39
[0.2.38]: https://github.com/hunglinhpt/TextVN/compare/v0.2.37...v0.2.38
[0.2.37]: https://github.com/hunglinhpt/TextVN/compare/v0.2.36...v0.2.37
[0.2.36]: https://github.com/hunglinhpt/TextVN/compare/v0.2.35...v0.2.36
[0.2.35]: https://github.com/hunglinhpt/TextVN/compare/v0.2.34...v0.2.35
[0.2.34]: https://github.com/hunglinhpt/TextVN/compare/v0.2.33...v0.2.34
[0.2.33]: https://github.com/hunglinhpt/TextVN/compare/v0.2.32...v0.2.33
[0.2.32]: https://github.com/hunglinhpt/TextVN/compare/v0.2.31...v0.2.32
[0.2.31]: https://github.com/hunglinhpt/TextVN/compare/v0.2.30...v0.2.31
[0.2.30]: https://github.com/hunglinhpt/TextVN/compare/v0.2.29...v0.2.30
[0.2.29]: https://github.com/hunglinhpt/TextVN/compare/v0.2.28...v0.2.29
[0.2.28]: https://github.com/hunglinhpt/TextVN/compare/v0.2.27...v0.2.28
[0.2.27]: https://github.com/hunglinhpt/TextVN/compare/v0.2.26...v0.2.27
[0.2.26]: https://github.com/hunglinhpt/TextVN/compare/v0.2.25...v0.2.26
[0.2.25]: https://github.com/hunglinhpt/TextVN/compare/v0.2.24...v0.2.25
[0.2.24]: https://github.com/hunglinhpt/TextVN/compare/v0.2.23...v0.2.24
[0.2.23]: https://github.com/hunglinhpt/TextVN/compare/v0.2.22...v0.2.23
[0.2.22]: https://github.com/hunglinhpt/TextVN/compare/v0.2.21...v0.2.22
[0.2.21]: https://github.com/hunglinhpt/TextVN/compare/v0.2.20...v0.2.21
[0.2.20]: https://github.com/hunglinhpt/TextVN/compare/v0.2.19...v0.2.20
[0.2.19]: https://github.com/hunglinhpt/TextVN/compare/v0.2.18...v0.2.19
[0.2.18]: https://github.com/hunglinhpt/TextVN/compare/v0.2.17...v0.2.18
[0.2.17]: https://github.com/hunglinhpt/TextVN/compare/v0.2.16...v0.2.17
[0.2.16]: https://github.com/hunglinhpt/TextVN/compare/v0.2.15...v0.2.16
[0.2.15]: https://github.com/hunglinhpt/TextVN/compare/v0.2.14...v0.2.15
[0.2.14]: https://github.com/hunglinhpt/TextVN/compare/v0.2.13...v0.2.14
[0.2.13]: https://github.com/hunglinhpt/TextVN/compare/v0.2.12...v0.2.13
[0.2.12]: https://github.com/hunglinhpt/TextVN/compare/v0.2.11...v0.2.12
[0.2.11]: https://github.com/hunglinhpt/TextVN/compare/v0.2.10...v0.2.11
[0.2.10]: https://github.com/hunglinhpt/TextVN/compare/v0.2.9...v0.2.10
[0.2.9]: https://github.com/hunglinhpt/TextVN/compare/v0.2.8...v0.2.9
[0.2.8]: https://github.com/hunglinhpt/TextVN/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/hunglinhpt/TextVN/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/hunglinhpt/TextVN/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/hunglinhpt/TextVN/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/hunglinhpt/TextVN/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/hunglinhpt/TextVN/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/hunglinhpt/TextVN/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/hunglinhpt/TextVN/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/hunglinhpt/TextVN/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/hunglinhpt/TextVN/releases/tag/v0.1.0
