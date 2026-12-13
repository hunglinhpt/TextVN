<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# 0.2.118 — Nghiệp vụ bắt buộc, 5 Why + 1 How, DFMEA, DRBFM cho mọi sửa lỗi (2026-12-12)

> Yêu cầu chủ repo (2026-12-12): chế độ hook cho bản portable không quyền quản trị phải được
> kiểm thử hoàn chỉnh với **toàn bộ lỗi và nghiệp vụ của UniKey và các bộ gõ dùng hook khác**,
> chặn triệt để; **mọi sửa lỗi thành nghiệp vụ bắt buộc**, có test positive / negative /
> boundary và end-to-end, kèm **DFMEA, DRBFM, 5 Why + 1 How**; review và audit cuốn chiếu tới
> khi hết lỗi.
>
> Phạm vi: E184 (portable không quyền quản trị: TSF khi có quyền, hook khi không), 2 lỗi E2E lộ
> ra trong E184, E185 (Linux tải nhầm kiến trúc), và 7 lỗi kinh điển của bộ gõ hook E186–E192
> (nghiệp vụ HK-01..HK-07). Logic thuần của HK nằm ở `session/src/hook_rules.rs`; nối
> Win32 ở `adapters/windows-hook/src/main.rs`.
>
> Thang S/O/D 1–10 (S = mức nghiêm trọng với người dùng, O = khả năng xảy ra SAU khi sửa,
> D = khả năng KHÔNG phát hiện được trước phát hành sau khi có gate). RPN = S×O×D; RPN > 100
> hoặc S ≥ 9 với O ≥ 3 phải có hành động thêm.

## 1. Danh mục lỗi đã biết của bộ gõ hook và đối chiếu

Nguồn: hiện tượng người dùng UniKey/EVKey/OpenKey quen gặp (diễn đàn, tài liệu tùy chọn của
chính các bộ gõ đó: "Sửa lỗi gợi ý trình duyệt", "Gửi từng phím", "Chạy với quyền quản trị",
"Tự khởi động lại khi mất hook"), đối chiếu từng dòng với code `textvn-hook` trước khi sửa.

| # | Lỗi kinh điển | Trạng thái trước 0.2.118 | Nghiệp vụ | Mã lỗi |
|---|---|---|---|---|
| 1 | Click chuột giữa từ rồi gõ dấu: xoá nhầm chữ ở chỗ mới | **Dính** (không có hook chuột) | HK-01 | E186 |
| 2 | Thanh địa chỉ Chrome/Edge, Excel, hộp Run: `dd` ra `dđ` | **Dính** | HK-02 | E187 |
| 3 | Windows gỡ hook âm thầm, "tự nhiên mất dấu" | **Dính** (không watchdog) | HK-03 | E188 |
| 4 | App chạy quyền quản trị: mất chữ / gõ không được | **Dính** (nuốt phím rồi bơm hụt có thể xảy ra) | HK-04 | E189 |
| 5 | Khoá máy/UAC giữa từ: phím dấu đầu tiên xoá nhầm | **Dính** | HK-05 | E190 |
| 6 | Dead key layout quốc tế không ghép được | **Dính** | HK-06 | E191 |
| 7 | Game không nhận WASD, phím tắt một chữ hỏng | **Dính** (P8 bơm Unicode mọi chữ) | HK-07 | E192 |
| 8 | Ô mật khẩu bị biến đổi | Đã chặn (UIA `IsPassword`, gate an toàn chờ probe) | HK-08 | — (E2E mới) |
| 9 | Gõ nhanh: đảo thứ tự / mất chữ khi đang bơm | Đã chặn (bơm trong callback, `INJECT_TAG`, E48) | HK-09 | — (E2E mới) |
| 10 | Backspace / mũi tên / Home giữa từ | Đã chặn trong engine (`on_backspace`, `Tail::Clear`) | HK-10 | — (E2E mới) |
| 11 | Hai bộ gõ cùng bật (Windows Telex + bộ gõ hook) ra chữ đôi | Đã chặn (P8, giữ nguyên trong HK-07 cho layout tiếng Việt) | HK-07 | — |
| 12 | Phím tự bơm bị chính hook xử lý lại (`Tex`+`x` nhân đôi) | Đã chặn (E48) | — | E48 |
| 13 | Ctrl/Alt/Win + phím, AltGr | Đã chặn (chord đi nguyên, bỏ từ) | — | B6 |
| 14 | Caps Lock / Shift (VIEETJ, USA) | Đã chặn (theo dõi Caps riêng) | — | E2E có sẵn |
| 15 | Từ đầu tiên sau khi đổi cửa sổ ra nguyên văn | Sửa trong E184 (probe lúc đổi focus) | E184-b | E184 |
| 16 | Ctrl+Shift lần đầu sau khi gõ chữ không đổi chế độ | Sửa trong E184 (`CtrlShiftTap`) | E184-c | E184 |

## 2. Từng thay đổi: nghiệp vụ, 5 Why + 1 How, DFMEA, DRBFM, test

### HK-01 (E186) — click chuột giữa từ

**Nghiệp vụ bắt buộc.** Mọi nút chuột bấm xuống (trái, phải, giữa, X, cả vùng non-client) có thể
làm con trỏ văn bản nhảy; phím tiếp theo phải được coi là đầu từ mới. Di chuột, cuộn, nhả nút
không đổi từ đang gõ.

**5 Why.** (1) Gõ `ab vie`, click đầu dòng, gõ `e` ra `êab vie`. (2) Hook gửi Backspace + `ê`
tại con trỏ mới. (3) Engine tin `vie` vẫn nằm trước con trỏ. (4) Hook không thấy chuột, chỉ có
`WH_KEYBOARD_LL`. (5) Thiết kế hook ban đầu chỉ cho app console (ít dùng chuột giữa từ), chưa
được xét lại khi hook thành đường gõ chính cho tài khoản không quyền quản trị.
**1 How (chặn tái diễn).** Nghiệp vụ HK-01 trong `session/src/hook_rules.rs` + E2E click thật trong CI; mọi
nguồn thay đổi con trỏ mà hook không thấy phải đi qua cùng cờ `WORD_RESET_PENDING`.

**Thiết kế.** `WH_MOUSE_LL` chỉ quan sát: đặt cờ nguyên tử, không mượn `HOOK_CTX`, không IPC/IO;
cờ được tiêu thụ ở phím kế tiếp (`engine.reset()`).

| Item | Failure mode | Effect | S | Cause | O | Kiểm soát | D | RPN |
|---|---|---|---|---|---|---|---|---|
| Hook chuột | Callback chậm làm chuột giật | UX tệ toàn hệ thống | 7 | IO/khoá trong callback | 1 | Callback chỉ 2 store nguyên tử; review | 2 | 14 |
| Hook chuột | Không cài được | Như bản cũ (lỗi E186 còn) | 6 | Policy/AV | 2 | `unwrap_or_default`, watchdog HK-03 cài lại | 3 | 36 |
| Bỏ từ | Click thanh cuộn giữa từ cũng bỏ từ | Từ bị tách (gõ tiếp không thêm dấu được vào phần trước) | 3 | Không phân biệt vùng click | 4 | Hành vi giống UniKey/EVKey; ghi tài liệu | 2 | 24 |
| Mượn ctx | Callback chuột chạy lồng trong callback phím | Panic `BorrowMut` | 9 | Dùng `HOOK_CTX` trong mouse proc | 1 | Không dùng ctx (thiết kế) | 2 | 18 |

**DRBFM.** Thay đổi: thêm một hook hệ thống (chuột). Điểm lo: độ trễ chuột, tương tác với
watchdog (dùng chung `LAST_SEEN_INPUT` — có lợi: chuột cũng chứng minh hook sống). Xác minh:
unit `hk01_mouse_messages` (8 thông điệp bấm, 8 thông điệp không bấm, biên 0/0x206/0xA0); E2E
HK-01 có đối chứng (không click → `viêt`), ca chính (click → chữ mới, không `ê`), ca biên (click
về đầu dòng rồi gõ cả từ có dấu ở chỗ mới).

### HK-02 (E187) — ô có gợi ý tự hoàn tất

**Nghiệp vụ bắt buộc.** Khi thay chữ (có xoá), hook phải xoá đúng các ký tự engine sở hữu kể cả
khi ô đang bôi đen phần gợi ý; không bao giờ để lại ký tự thừa.

**5 Why.** (1) Thanh địa chỉ Chrome gõ `dd` ra `dđ`. (2) Backspace đầu tiên chỉ xoá phần gợi ý
bôi đen. (3) Hook gửi đúng `delete_count` Backspace, giả định không có vùng chọn. (4) Hook không
đọc được vùng chọn (không có TSF/document). (5) Thiết kế lấy giả định của trình soạn thảo thường.
**1 How.** Ký tự đệm trước Backspace là một phần cố định của `plan_injection` (thuần, có test),
E2E editor có gợi ý bôi đen thật.

**Thiết kế.** `Unicode(U+202F)` rồi `delete_count + 1` Backspace rồi chuỗi chèn. Ký tự đệm thay
vùng chọn nếu có; không có thì bị xoá bởi Backspace thêm.

| Item | Failure mode | Effect | S | Cause | O | Kiểm soát | D | RPN |
|---|---|---|---|---|---|---|---|---|
| Ký tự đệm | Ô đã đầy `maxlength` từ chối U+202F | Backspace thừa xoá 1 chữ thật | 7 | Ô giới hạn độ dài đang đầy | 2 | Chỉ khi thay chữ ở ký tự cuối cùng ô cho phép; ghi Troubleshooting; giống OpenKey | 5 | 70 |
| Ký tự đệm | Ô chỉ nhận số (`ES_NUMBER`) | Như trên | 6 | Ô số không có chữ để biến đổi | 1 | Không có từ tiếng Việt trong ô số | 3 | 18 |
| Ký tự đệm | Ứng dụng phản ứng với ký tự (gợi ý @, autocorrect) | Popup chớp | 3 | Ký tự lạ | 2 | U+202F không kích hoạt autocorrect/mention | 4 | 24 |
| Kế hoạch | `delete_count` rác lớn | Xoá lẹm văn bản | 9 | Lỗi engine | 1 | Cap 64 + engine SIM-1 bất biến | 2 | 18 |
| Kế hoạch | Chèn PASS lại có Backspace | Mất chữ | 9 | Nhầm action | 1 | `replaces=false` ⇒ không xoá (test âm) | 1 | 9 |

**DRBFM.** Thay đổi: mỗi lần thay chữ thêm 2 sự kiện (ký tự đệm + 1 Backspace). Điểm lo: nháy chữ,
terminal, ô giới hạn độ dài. Xác minh: `hk02_positive_*` (1..10 ký tự xoá), `hk02_negative_*`
(không xoá ⇒ không đệm; PASS không bao giờ xoá), `hk02_boundary_*` (cap 64, `\n` cuối/giữa,
surrogate, scalar hỏng, cap con trỏ); E2E editor `autocomplete`: đối chứng gợi ý thật sự hiện,
`dd`→`đường`, gợi ý giữa từ `vie`→`việt`, ca âm `hello`. Toàn bộ ca E2E cũ (Notepad, WordPad,
editor x64/x86) chạy lại với ký tự đệm.

### HK-03 (E188) — Windows gỡ hook âm thầm

**Nghiệp vụ bắt buộc.** Hook phải tự phát hiện bị Windows gỡ và tự cài lại trong ≤ 2 giây sau khi
người dùng gõ lại, không cần thao tác.

**5 Why.** (1) Đang gõ thì mất dấu tới khi khởi động lại. (2) Callback không còn được gọi. (3)
Windows 7+ gỡ hook cấp thấp khi callback quá `LowLevelHooksTimeout`, không báo. (4) Máy chậm/swap
làm một callback vượt ngưỡng dù code nhanh. (5) Không có watchdog vì giả định hook sống suốt đời.
**1 How.** Watchdog thuần (`hook_needs_reinstall`) + E2E giả lập gỡ hook đúng như Windows (gỡ
không báo cho ai).

**Thiết kế.** `SetTimer` 500 ms trên thread hook; `LAST_SEEN_INPUT` = giờ sự kiện mới nhất của
hook bàn phím (mọi nguồn, cả phím tự bơm) hoặc chuột; `GetLastInputInfo` mới hơn quá 50 ms và đã
yên ≥ 1 s ⇒ gỡ + cài lại cả hai hook, bỏ từ, cách nhau ≥ 2 s.

| Item | Failure mode | Effect | S | Cause | O | Kiểm soát | D | RPN |
|---|---|---|---|---|---|---|---|---|
| Phát hiện | Báo nhầm khi đang gõ | Bỏ từ giữa chừng | 6 | Lệch đồng hồ | 1 | Chỉ khi đã yên ≥ 1 s; dung sai 50 ms | 3 | 18 |
| Phát hiện | Input không qua hook (desktop bảo mật, app quyền cao, cảm ứng) | Cài lại mỗi 2 s | 2 | Bản chất Windows | 5 | Vô hại: đích đó hook không bơm; rate limit 2 s | 3 | 30 |
| Phát hiện | Tick quay vòng 49,7 ngày | Không bao giờ/luôn cài lại | 7 | So u32 trực tiếp | 1 | `tick_diff` i32 có dấu, test quay vòng | 1 | 7 |
| Cài lại | `SetWindowsHookEx` thất bại | Như trước khi có watchdog | 6 | Tài nguyên | 1 | Thử lại ở nhịp kế tiếp | 4 | 24 |
| E2E | Event giả lập lọt vào bản phát hành | Ai đó tắt hook từ xa | 8 | Event có ở mọi bản | 1 | Chỉ tạo khi cờ E2E `=1` (CI) | 2 | 16 |

**DRBFM.** Thay đổi: thêm timer và đường cài lại hook. Điểm lo: vòng cài lại, bỏ từ sai lúc.
Xác minh: `hk03_reinstall_positive_negative_boundary` (đúng/không thấy, input quá mới 999 ms,
biên 1000 ms, dung sai 50/51 ms, rate limit 1999/2000 ms, quay vòng tick); E2E: gỡ hook giả lập ⇒
đối chứng `dd` ra nguyên văn (chứng minh hook đã chết) ⇒ chờ ⇒ `dduocj` ra `được`.

### HK-04 (E189) — app chạy quyền quản trị

**Nghiệp vụ bắt buộc.** Hook không bao giờ nuốt phím khi không chắc bơm được: cửa sổ có integrity
cao hơn hook, hoặc không đọc được integrity, thì phím đi nguyên (gõ không dấu, không mất chữ).

**5 Why.** (1) App quyền quản trị có thể mất chữ. (2) Phím gốc bị nuốt, phím thay không tới. (3)
UIPI chặn `SendInput` vào integrity cao hơn mà không báo lỗi phân biệt. (4) Hook không kiểm
integrity đích. (5) Trước E184, hook ít khi chạy quyền thường cạnh app quyền cao.
**1 How.** `injection_allowed` thuần + E2E hai chiều integrity trong CI.

| Item | Failure mode | Effect | S | Cause | O | Kiểm soát | D | RPN |
|---|---|---|---|---|---|---|---|---|
| Đọc integrity hook | Thất bại | Hook không bao giờ bơm (mất tiếng Việt) | 9 | API lỗi | 1 | Mọi ca E2E cùng mức sẽ đỏ | 1 | 9 |
| Đọc integrity đích | Tiến trình bảo vệ/khác phiên | Gõ không dấu ở app đó | 3 | Không mở được token | 2 | An toàn hơn mất chữ; ghi tài liệu | 3 | 18 |
| Thời điểm | App tự nâng quyền mà giữ HWND | Kết luận cũ | 4 | Chỉ đọc khi đổi cửa sổ | 1 | Hiếm; đổi focus đọc lại | 5 | 20 |

**DRBFM.** Xác minh: `hk04_injection_allowed_matrix` (cùng mức, thấp hơn, cao hơn, uiAccess,
không đọc được); E2E: app integrity thấp (runas `/trustlevel:0x20000`) vẫn có dấu; hook quyền
thường + app quyền cao ⇒ đối chứng hook thường gõ được app thường, ca chính ra đúng nguyên văn.

### HK-05 (E190) — đổi desktop

**Nghiệp vụ bắt buộc.** Đổi desktop (Win+L, UAC, Ctrl+Alt+Del) bỏ từ đang gõ và trạng thái dead key.

**5 Why.** (1) Quay lại sau khoá máy, phím dấu đầu xoá nhầm. (2) Engine giữ từ cũ. (3) Phím ở
desktop kia hook không thấy. (4) Không nghe `EVENT_SYSTEM_DESKTOPSWITCH`. (5) Cùng gốc HK-01: thiếu
danh mục "nguồn đổi con trỏ hook không thấy". **1 How.** Mọi nguồn như vậy đi qua
`WORD_RESET_PENDING` (một chỗ).

DFMEA: S 6 · O 1 · D 6 (không tái hiện desktop bảo mật trên runner) · RPN 36 — chấp nhận: code
3 dòng dùng chung cờ đã có E2E qua HK-01. DRBFM: không đổi đường phím, chỉ thêm một WinEvent.

### HK-06 (E191) — dead key

**Nghiệp vụ bắt buộc.** Dead key của layout và phím ghép ngay sau nó luôn tới OS nguyên vẹn;
modifier ở giữa không phá trạng thái chờ; sau đó gõ tiếng Việt bình thường.

**5 Why.** (1) US-International `'`+`e` không ra `é`. (2) Phím `e` bị nuốt, bơm lại bằng Unicode.
(3) `VK_PACKET` không ghép với dead key đang chờ. (4) Hook không biết có dead key. (5) TSF có cờ
riêng, hook thì không (thiếu nghiệp vụ dùng chung). **1 How.** `dead_key_step` thuần + E2E layout
US-International thật.

| Item | Failure mode | Effect | S | Cause | O | Kiểm soát | D | RPN |
|---|---|---|---|---|---|---|---|---|
| Phát hiện | `ToUnicodeEx` đổi trạng thái dead key của thread | Ký tự rác | 7 | Cờ 0x4 không hỗ trợ (Win10 < 1607) | 1 | Trạng thái thuộc thread hook, không phải app | 3 | 21 |
| Phím ghép | Telex cần phím đó (`'`+`s`) | Không thêm dấu sắc ngay sau dead key | 3 | Ưu tiên layout | 2 | Giống UniKey; ghi tài liệu | 3 | 18 |

**DRBFM.** Xác minh: `hk06_dead_key_sequences` (dead→chữ, Shift giữa, hai dead liên tiếp, count 0/2,
`i32::MIN`); E2E editor `usintl`: `'e vieetj` ⇒ `é việt`.

### HK-07 (E192) — giữ VK thật cho chữ không biến đổi

**Nghiệp vụ bắt buộc.** Chữ engine không biến đổi tới app bằng chính phím thật (game, phím tắt một
chữ, dead key); chỉ khi layout/IME tiếng Việt của Windows đang bật ở cửa sổ đích mới bơm Unicode
(chặn hai bộ gõ giành phím — P8).

**5 Why.** (1) Game không đi được, phím tắt một chữ không chạy khi TextVN hook bật. (2) App nhận
`VK_PACKET` thay vì `W`. (3) P8 nuốt mọi chữ rồi bơm Unicode. (4) P8 nhắm đúng ca Windows VIE IME
nhưng áp vô điều kiện. (5) Lúc P8, hook chỉ chạy ở vài app TSF không phủ. **1 How.** Điều kiện
thuần `letter_needs_unicode_pass(langid)` + E2E đếm `VK_PACKET`.

| Item | Failure mode | Effect | S | Cause | O | Kiểm soát | D | RPN |
|---|---|---|---|---|---|---|---|---|
| Điều kiện | Windows Telex bật nhưng HKL báo khác | Ô composition (P8 quay lại) | 6 | IME tiếng Việt luôn mang LANG 0x2A | 1 | `ime_conflict_1000` + test langid | 3 | 18 |
| Thứ tự | Phím thật đi sau chuỗi bơm trước | Đảo chữ | 8 | Hàng đợi | 1 | `SendInput` chèn đồng bộ trước khi callback trả | 2 | 16 |

**DRBFM.** Xác minh: `hk07_unicode_pass_only_for_vietnamese_layout` (vi-VN mọi sublang; en-US,
Pháp, Đức, Nhật, Trung; 0, 0x2B/0x29, 0xFFFF); E2E `vkprobe`: `hello` = 0 `VK_PACKET`, `as` vẫn `á`.

### E184 — portable không quyền quản trị (đã gộp PR #389)

**Nghiệp vụ bắt buộc.** Bản portable chạy ngay cho mọi tài khoản: có quyền quản trị ⇒ hỏi UAC một
lần, chép DLL vào Program Files, dùng TSF; không có (hoặc từ chối) ⇒ tự chạy hook bàn phím; ARM64
(không có hook) ⇒ thông báo rõ. Không bao giờ in "Đăng ký hoàn tất" khi không gõ được.

**5 Why.** (1) Portable 0.2.116 không gõ được trên máy công ty. (2) Mọi `ActivateProfile` E_FAIL.
(3) Windows chỉ nạp TIP có profile HKLM. (4) Tài khoản thường không ghi được HKLM, bản 0.2.20
(SEC-02) bỏ UAC từ thư mục người dùng. (5) CI chỉ chạy elevated nên không thấy. **1 How.** Kịch bản
CI 2b (tài khoản thường thật) + 2c (gõ thật qua hook) bắt buộc; ma trận `plan_activation_fallback`.

DFMEA rút gọn: UAC hỏi lặp (S5·O1·D2, marker + `portable_copy_stale`), HKLM trỏ thư mục người dùng
(S9·O1·D1, chép vào Program Files + so byte), gỡ cài để lại bản chép (S4·O2·D3, `--if-owned-by`),
hook không có trong gói (S9·O1·D1, `release.yml` đòi hook x64). DRBFM: thay đổi đường kích hoạt
tray; xác minh `e184_*` (tray/cli/hook) + 2b + 2c.

**E184-b (lỗi E2E lộ ra): từ đầu tiên sau khi đổi cửa sổ ra nguyên văn.** 5 Why: probe UIA chỉ bắt
đầu ở phím đầu tiên ⇒ phím chờ probe đi nguyên ⇒ thiết kế cổng an toàn đúng nhưng điểm khởi động
probe sai. 1 How: probe tại `EVENT_SYSTEM_FOREGROUND`/`EVENT_OBJECT_FOCUS`, E2E ca đầu tiên mỗi app.

**E184-c: Ctrl+Shift lần đầu sau khi gõ chữ không đổi chế độ.** 5 Why: cờ "phím khác" chỉ xoá khi
nhả hết modifier ⇒ gõ chữ đặt cờ ⇒ Ctrl+Shift sau đó bị coi là tổ hợp. 1 How: `CtrlShiftTap` thuần
(`e184_ctrl_shift_tap_after_typing`), E2E Ctrl+Shift sau khi gõ ở mọi app.

### E200 — Ctrl+Shift bị bỏ qua một lần (lộ ra ở E2E 2c, PR #410)

**Nghiệp vụ HK-08b (bắt buộc).** Mỗi lần Ctrl+Shift (nhấn rồi nhả cặp, không kèm phím khác) đổi chế độ
đúng một lần ở mọi app, kể cả khi máy bận hay khay đang cập nhật; lỡ một sự kiện phím không được làm
mất lần bấm sau.

**5 Why.** (1) Vì sao `Ctrl+Shift -> VN` vẫn ra `as`? Khay không phát tap. (2) Vì sao? `CtrlShiftTap` còn
cờ Ctrl từ lần trước + cờ "phím khác" do gõ `as `. (3) Vì sao cờ Ctrl kẹt? Callback LL cho Ctrl up không
được gọi. (4) Vì sao? LL hook nằm trên luồng UI, luồng UI đang xử lý lần đổi chế độ vừa rồi (state.json,
IPC, `Shell_NotifyIcon`) ⇒ quá `LowLevelHooksTimeout`, Windows bỏ qua callback. (5) Vì sao chưa thấy?
Chỉ lộ khi runner/máy chậm; TSF che vì TIP tự bắt tổ hợp trong tiến trình app.

**1 How.** (a) Luồng riêng `textvn-ctrl-shift` chỉ bơm message cho LL hook; callback chỉ chạy máy trạng
thái + PostMessage. (b) `step_synced` đối chiếu cờ với `GetAsyncKeyState` (trạng thái trước sự kiện,
theo hợp đồng LL hook) nên cờ kẹt tự xoá. Test `e200_lo_su_kien_nha_khong_nuot_tap_sau`: tái hiện lỗi
gốc với `step` cũ; P — lỡ Ctrl up rồi gõ chữ, tap sau vẫn đổi; N — Ctrl+Shift+S không phải tap; B — lỡ
Shift up khi Ctrl vẫn giữ thật trong Ctrl+Shift+S, không tạo tap giả. E2E 2c Ctrl+Shift EN/VN mọi app.

DFMEA: luồng hook không tạo được (S6·O1·D2 — log lỗi, Ctrl+Shift vẫn qua TIP khi TSF active), luồng hook
chết khi thoát (S2·O1·D2 — WM_QUIT + join), `GetAsyncKeyState` lệch khi app khác inject modifier (S3·O1·D3
— chỉ XOÁ cờ, không bao giờ tạo tap). DRBFM: đổi luồng chạy bộ dò và thêm đối chiếu trạng thái; máy trạng
thái và debounce 250 ms giữ nguyên; xác minh `e184_ctrl_shift_tap_after_typing` + `e200_*` + 2c.

### E200 vòng 4 — Ctrl+Shift tới hook trễ vì chờ luồng UI của khay

**Nghiệp vụ TG-01 (bắt buộc).** Lần bấm Ctrl+Shift đã claim phải tới bộ gõ (hook/TSF) mà không chờ luồng
UI của khay; mỗi lần bấm được áp dụng đúng một lần, đúng thứ tự; worker hỏng thì luồng UI tự đổi (không
mất lần bấm).

**5 Why.** (1) Vì sao `Ctrl+Shift -> VN` ra `as` dù bộ dò phát + claim đúng? Hook nhận `ipc state vi=true`
266 ms sau lúc nhả Shift, chữ `as` gõ sau 80 ms. (2) Vì sao trễ? Đổi trạng thái + broadcast nằm trong
`WM_TOGGLE_HOTKEY` của luồng UI. (3) Vì sao luồng UI trễ? Nó còn làm `Shell_NotifyIconW` (chờ Explorer),
làm mới bảng điều khiển, ghi state.json của lần trước. (4) Vì sao thiết kế vậy? Vòng 1 chỉ chuyển LL hook
ra luồng riêng, còn phần áp dụng vẫn PostMessage về UI. (5) Vì sao không thấy sớm? Chẩn đoán vòng 2–3 chưa
có mốc thời gian phía hook; TSF đọc trạng thái qua cùng IPC nên cũng chịu trễ nhưng ít bị đo.

**1 How.** `ToggleWorker` (luồng `textvn-toggle`): `apply_toggle_tap` đổi + broadcast rồi mới
PostMessage(WPARAM=1) để UI đổi biểu tượng; không có/hỏng worker ⇒ WPARAM=0, UI tự đổi như cũ. Test
P/N/B `tg01_*`; E2E 2c đo lại; chẩn đoán `toggle … lag_ms= persist_ms= path=worker|ui`.

DFMEA: worker không tạo được (S5·O1·D2 — fallback UI, vẫn đổi), worker panic (S5·O1·D2 — `submit` trả
false ⇒ fallback, test N), hai luồng cùng toggle (menu/IPC trên luồng khác — S3·O2·D3, `SvcManager` khoá
`RwLock` + version tăng đơn điệu nên client lấy bản mới nhất), ghi state.json chậm vẫn làm trễ broadcast
(S4·O2·D2 — `persist_ms` đo được, vòng sau quyết định nếu cần). DRBFM: chỉ đổi luồng chạy phần áp dụng;
luật debounce 250 ms, "lưu xong mới tăng version", máy trạng thái bộ dò giữ nguyên; xác minh `e200_*`,
`e184_ctrl_shift_tap_after_typing`, `tg01_*`, 2c.

### E200 vòng 5 — broadcast vẫn chờ ghi state.json

**Nghiệp vụ TG-02 (bắt buộc).** Đổi chế độ bằng Ctrl+Shift có hiệu lực cho bộ gõ trước khi ghi đĩa; đĩa
ghi sau, luôn là bản mới nhất; ghi lỗi không lật lại chế độ người dùng đã thấy; thoát tray ghi bù.

**5 Why.** (1) Vì sao vẫn đỏ sau TG-01? `notepad Ctrl+Shift -> EN` ra `á`. (2) Chẩn đoán: `lag_ms=0`
(worker chạy ngay) nhưng `persist_ms=281`. (3) Vì sao broadcast chờ? `toggle_global_enabled` theo luật
cũ "lưu xong mới tăng version" (review R3 minor 8). (4) Vì sao ghi lâu? `atomic_write` fsync + ghi bản sao
sandbox, runner bận. (5) Vì sao luật cũ không tính? Nó nhắm cấu hình (đúng), còn công tắc Việt/Anh là
tương tác thời gian thực.

**1 How.** `toggle_global_enabled_live` + `persist_latest_state` (khoá `state_persist` + version đã ghi);
luồng `textvn-state-save` gộp yêu cầu; menu/IPC/fallback giữ luật cũ. DFMEA: bản cũ đè bản mới
(S5·O2·D1 — so version, test B), ghi lỗi (S3·O1·D2 — log, RAM giữ, test N), tray bị kill trước khi ghi
(S3·O1·D3 — mất lần đổi cuối khi khởi động lại; thoát bình thường ghi bù), deadlock (S8·O1·D2 — thứ tự
khoá state → state_persist; đường live thả khoá state trước). DRBFM: chỉ đường Ctrl+Shift của khay đổi
thứ tự broadcast/ghi; xác minh `failed_state_save_keeps_memory_and_version_unchanged` (luật cũ cho
menu/IPC) + `tg01_*` + `tg02_*` + 2c.

### E185 — Linux tải nhầm kiến trúc

**Nghiệp vụ bắt buộc.** Cài gói sai kiến trúc CPU báo `[E_ARCH_MISMATCH]` kèm tên gói đúng, không
bao giờ báo thành lỗi glibc. 5 Why: `Exec format error` bị gom vào nhánh lỗi glibc ⇒ không đọc
`e_machine` ⇒ giả định gói luôn đúng máy. 1 How: `tv_check_pkg_arch` chạy trước mọi lần chạy thử,
`unit_e185_arch_mismatch` P/N/B. DFMEA: ELF hỏng/ngắn (S4·O1·D2 → "không xác định", không chặn).

## 3. Vòng review/audit cuốn chiếu

| Vòng | Phạm vi | Phát hiện | Xử lý |
|---|---|---|---|
| 1 | Đối chiếu danh mục §1 với code hook | 7 lỗi E186–E192 | Sửa + nghiệp vụ HK-01..07 |
| 2 | Review diff `main.rs` | Báo nhầm watchdog nếu hai đồng hồ lệch vài tick (bỏ từ sai lúc) | Dung sai `HOOK_INPUT_SLACK_MS` = 50 + test biên 50/51 |
| 2 | Review diff `main.rs` | Tên event E2E viết `\\` trong raw string (event không bao giờ khớp) | Sửa `r"Local\TextVNHookE2EDropHooks"` |
| 3 | CI Windows 2022 lần 1 (E2E ma trận, run 48944438927) | Từ đầu tiên ngay sau khi mở cửa sổ mới ra nguyên văn (`vieet`): probe UIA tạo COM + `IUIAutomation` mới mỗi lần đổi focus, chậm vài trăm ms | Worker UIA thường trực (tạo một lần, dồn yêu cầu lấy thế hệ mới nhất); worker bận > `PROBE_WORKER_STUCK_MS` (app treo) thì probe ở thread riêng |
| 3 | như trên | Editor test không nhận chế độ (`wcscmp` với dòng lệnh do trình khởi chạy dựng) — 5 ca HK không kiểm được gì | `wcsstr` + test tự dừng khi tiêu đề không đổi theo chế độ |
| 3 | như trên | Ca không kết thúc bằng dấu cách để lại từ trong engine sang ca sau (Check xoá ô bằng `WM_SETTEXT`, hook không thấy) | Mọi ca HK kết thúc bằng dấu cách |
| 3 | như trên | Ca HK-04 quyền cao không chứng minh được thứ tự integrity của runner | Test đọc integrity thật của hook và app, in ra; không đủ thứ tự thì cảnh báo và dựa vào unit `hk04_*` |
| 4 | CI lần 2 (run 48945494312) | 5 ca editor đã chạy đúng chế độ và xanh (HK-02, HK-07, HK-08…); layout US-International không kích hoạt được khi thread chưa có cửa sổ | Kích hoạt layout SAU khi tạo cửa sổ (`KLF_SETFORPROCESS`) |
| 4 | như trên | `runas /trustlevel:0x20000` không hạ integrity trên runner (vẫn 0x3000) — ca HK-04 "thấp hơn" không thật | Test tạo tiến trình medium bằng token nhân đôi hạ nhãn (`StartAtIntegrity`, mẫu MSDN) + ca đối chứng đòi IL = 0x2000 |
| 4 | như trên | Từ đầu tiên ở editor đầu tiên vẫn ra nguyên văn | Nhật ký chẩn đoán E2E của hook (chỉ thế hệ focus/lý do, không mã phím — G8) để tìm gốc |
| 5 | CI lần 3 (run 48946584233) | 19/20 ca xanh trên Windows 2022 (cả HK-04 thật: hook IL 0x2000, app IL 0x3000 → phím nguyên văn; HK-06 `'e` → `é`). Ca còn lại: kỳ vọng sai của chính test — `vieet` + Space đúng ra `vieet` (engine trả nguyên văn từ không phải tiếng Việt), nhật ký hook xác nhận không phím nào bị chặn | Đổi ca đối chứng thành `vieetj` → `Việt` (đã kiểm bằng `core::sim`) |
| 6 | CI lần 4 (head 641d63f) | **21/21 ca HK xanh trên Windows Server 2022 và 2025**, toàn bộ 59 check CI xanh; không còn BLOCKER/MAJOR | Đóng vòng audit |
| 7 | CI PR #410 (run 48990870808, 48994274117) | E200: Ctrl+Shift mất một lần ở 2c windows-2025; sau bản sửa luồng riêng + `step_synced` vẫn mất một lần (lần đầu ở e2e-editor-x86) — chưa rõ gốc. E201: e2e-editor hiện cửa sổ trước khi đặt tiêu đề chế độ | E200 mở tiếp: chẩn đoán bộ dò của khay (`TEXTVN_TRAY_E2E_DIAG`, G8) để lần đỏ sau kết luận được. E201: test chờ tiêu đề 5 s; thử hiện cửa sổ sau khi đặt tiêu đề làm hỏng HK-06 (Windows đưa thread về layout chung khi cửa sổ lên foreground) ⇒ giữ thứ tự cũ, ghi chú trong editor |
| 8 | Main sau PR #415/#416 (run 49027709585, 49026515425) | E200 vòng 4: chẩn đoán IPC cho thấy hook nhận trạng thái 266 ms (≥ 719 ms trên windows-2025) sau lúc nhả Shift | TG-01: đổi + broadcast trên `ToggleWorker`, UI chỉ đổi biểu tượng |
| 9 | Main b91b0afd (run 49060875183) | E200 vòng 5: `lag_ms=0` nhưng `persist_ms=281` — broadcast còn chờ ghi đĩa | TG-02: broadcast trước, ghi đĩa sau trên luồng riêng |

Mọi BLOCKER/MAJOR phải đóng trước khi tag; vòng mới chạy sau mỗi commit sửa.
