# CF-01 lớp 3 (E206) — DFMEA · DRBFM · 5 Why 1 How

> Issue #429. Tiếp nối E196 và E198 (`docs/release/LINUX-PKG-0.2.118-DFMEA-DRBFM.md` mục 8 và 10).
> Mã nguồn: `config/src/doc.rs` (`update_file_cas`, `atomic_write_guarded`, `exchange_files`).

## 1. Hiện tượng

release-candidate v0.2.120, run 50713410492 lần 1, job 156493836911 (Linux ARM64 E2E, Ubuntu 24.04),
`e2e_ibus`:

```
FAIL tắt VN + gõ tắt         want="xin vieetj Việt Nam" got="xin vieetj vn"
```

Chạy lại riêng job thì xanh. Khối `--- textvn.log` của lần đỏ (mỗi lần bộ gõ nạp lại `config.json`
in một dòng `nap lai config.json: size=… ino=…`):

| Giờ (UTC) | Kích thước | Ý nghĩa |
|---|---|---|
| 02:40:49 | 94 | bản gõ tắt đầu tiên test ghi (`macros` vn → Việt Nam) — đếm lại đúng 94 byte |
| 02:40:51 | 624 | hồ sơ học gộp vào bản 94 byte khi rời ô |
| 02:40:52 → 02:40:58 | 801, 1082, 1388 | hồ sơ học tiếp tục gộp trên cùng dòng đó |
| 02:40:58 | 20 | `{"config_version":1}` của bước "trở lại VN" |

Bản 125 byte (bật `allow_macro_when_vi_off`, đếm lại đúng 125 byte) test ghi ngay sau `clear()` **không
bao giờ được nạp**. Bản 624 byte không chứa cờ đó (nếu có, gõ tắt đã bung). Vậy bản 125 byte đã bị thay
bằng "bản 94 byte + hồ sơ học" trước phím kế tiếp.

## 2. Nghiệp vụ CF-01 (bắt buộc) — lớp 3

Mọi đường đọc-gộp-ghi `config.json` của bộ gõ không được làm mất bản ghi chen của tiến trình khác
(bảng cài đặt, CLI, người dùng sửa tay), **kể cả khi bản ghi chen rơi đúng giữa bước so và bước thay tệp**.
Bước thay tệp phải là một thao tác nguyên tử trả lại đúng bản bị thay ra; bản đó khác bản mong đợi thì phải
gộp lại trên nó và đặt lại, không được để bản cũ của mình nằm lại.

## 3. 5 Why

1. Vì sao gõ tắt không bung khi tắt tiếng Việt? Bộ gõ chạy với cấu hình không có `allow_macro_when_vi_off`.
2. Vì sao? Bản 125 byte bị thay bằng hồ sơ học gộp trên bản 94 byte cũ (nhật ký ở mục 1).
3. Vì sao vẫn bị đè khi đã có E196 (so nội dung) và E198 (so sau fsync)? `update_file_cas` so rồi mới
   `rename` — hai thao tác riêng. `clear()` của test = rời ô (bộ gõ bắt đầu gộp) rồi sau 20 ms ghi bản 125
   byte bằng `g_file_set_contents` (cũng ghi tạm, fsync, rename). Rename của test lọt vào giữa bước so và
   rename của bộ gõ ⇒ rename của bộ gõ đè mất nó. Test `e206_ghi_chen_sau_buoc_so_khong_bi_de` chạy trên mã
   cũ cho đúng kết quả lỗi: `OLD94+P` thay vì `MACRO125+P`.
4. Vì sao khe vài µs lại trúng? Chưa đo được. Giả thuyết: hai bên cùng fsync trên một đĩa, ext4 gộp các
   fsync đồng thời vào một lần commit journal nên cả hai thức dậy gần như cùng lúc; runner ARM64 tải nặng.
   Dù xác suất là bao nhiêu, khe vẫn là khe: nghiệp vụ không được dựa vào việc nó hẹp.
5. Vì sao audit E198 bỏ qua? DFMEA E198 ghi rủi ro này (S6 O1 D4, "một lời gọi hệ thống, không I/O đĩa")
   và chấp nhận vì cho rằng O = 1. Không có cách kiểm tất định khe đó nên không ai thấy nó trúng thật.

## 4. 1 How

- `atomic_write_guarded(…, swap = true)`: sau bước so, thay tệp bằng **hoán đổi nguyên tử** file tạm với
  `config.json` — Linux `renameat2(RENAME_EXCHANGE)` gọi thẳng syscall (glibc < 2.28 không có hàm bọc,
  kernel ≥ 3.15), macOS `renamex_np(RENAME_SWAP)`. Sau hoán đổi, file tạm giữ ĐÚNG bản vừa bị thay ra; đọc
  rồi xoá.
- `update_file_cas`: bản bị thay ra = bản mong đợi ⇒ xong. Khác ⇒ có người ghi chen: gộp lại trên bản của
  họ, lần này mong đợi ở tệp đích là bản mình vừa đặt, rồi hoán đổi tiếp. `f` không còn gì để gộp (vd. họ
  vừa tắt tự học) ⇒ trả nguyên bản của họ về chỗ cũ, `Ok(false)`. Tối đa `CAS_REPAIR_ATTEMPTS` = 8 lượt;
  hết lượt ⇒ ghi lại bản của người khác bằng `rename`, trả `WouldBlock`, phần học giữ trong bộ nhớ cho lần sau.
- Không hoán đổi được (`ENOSYS`, `EINVAL`, `ENOTSUP`/`EOPNOTSUPP`, `EPERM`, tệp đích vừa bị xoá; Windows,
  BSD) ⇒ `rename` như E198.

## 5. Test (P/N/B + xuyên suốt)

| Loại | Ca | Nơi |
|---|---|---|
| P | ghi chen ngay sau bước so ⇒ kết quả `MACRO125+P`, gộp lần hai đúng trên bản ghi chen, không rác file tạm | `e206_ghi_chen_sau_buoc_so_khong_bi_de` |
| N | không ai ghi chen ⇒ một lần so, một lần thay | như trên |
| N | ghi chen TRÙNG nội dung ⇒ không tính là xung đột | như trên |
| B | bản ghi chen làm `f` trả `None` ⇒ trả nguyên bản đó về, `Ok(false)` | như trên |
| B | ghi chen ở mọi lượt ⇒ `WouldBlock` sau 8 lượt, bản cuối của người khác còn nguyên, không rác | như trên |
| B | OS/hệ tệp không hoán đổi được ⇒ đường `rename` vẫn ghi đúng | như trên |
| Tải thật | hai luồng đua thật 300 vòng: cuối mỗi vòng là `NEW` hoặc `NEW+P`, không bao giờ `OLD+P` | `e206_dua_that_hai_luong_khong_mat_ban_ghi` |
| E2E | `e2e_ibus`: sau ca "tắt VN + gõ tắt", `config.json` còn `allow_macro_when_vi_off` | `adapters/linux-ibus/tests/e2e_ibus.c` |
| Hồi quy | E196, E198 giữ nguyên và vẫn xanh | `config/src/doc.rs` |

Đã chạy: `cargo test -p textvn-config` (toàn bộ xanh), `cargo test -p textvn-ffi -p textvn-session` xanh,
`cargo clippy -p textvn-config --all-targets -D warnings` cho x86_64/aarch64 Linux, aarch64 macOS,
x86_64 Windows.

## 6. DFMEA

| Chế độ hỏng | Ảnh hưởng | S | O | D | RPN | Chặn |
|---|---|---|---|---|---|---|
| Ghi chen giữa bước so và bước thay (khe E206) | đổi cài đặt xong bị quay lại | 6 | 1 | 1 | 6 | hoán đổi nguyên tử + kiểm bản bị thay ra; test tất định |
| Ghi chen tiếp ngay sau khi mình vừa đè (người đọc thấy bản cũ trong khoảnh khắc) | bảng cài đặt đọc lại đúng lúc đó thấy bản cũ vài µs | 3 | 1 | 3 | 9 | lượt sửa ngay sau đó; người ghi sau là bản mới nhất (thứ tự hợp lệ) |
| Ghi chen liên tục 8 lượt | hồ sơ học bỏ lượt này | 2 | 1 | 2 | 4 | bản người khác được trả về; phần học giữ trong bộ nhớ |
| Hệ tệp không hỗ trợ hoán đổi (NFS, FAT, overlayfs cũ) | quay về mức E198 | 6 | 1 | 4 | 24 | `rename` dự phòng; `config.json` nằm trong `$HOME` cục bộ ở gần như mọi máy |
| Hoán đổi lỗi thật (quyền, I/O) | không lưu được hồ sơ học lượt này | 2 | 1 | 2 | 4 | trả lỗi, phần học giữ trong bộ nhớ, xoá file tạm |
| File tạm sót lại sau hoán đổi | rác `.config.json.<pid>.tmp` | 2 | 1 | 1 | 2 | xoá ở mọi nhánh trừ `rename` thành công; test kiểm |

## 7. DRBFM

| Thay đổi | Lo ngại | Kết luận |
|---|---|---|
| Thêm crate `libc` (chỉ Unix) cho `textvn-config` | thêm phụ thuộc | `libc 0.2.191` đã có trong `Cargo.lock`; không thêm runtime |
| `update_file_cas` dùng hoán đổi | caller hiểu sai kết quả | Hợp đồng giữ nguyên: `Ok(true)` = phần của mình đã xuống đĩa, `Ok(false)` = không có gì để ghi, `WouldBlock` = để lần sau. Caller: `persist_style_profile`, `ime_style_add_sel_fixes` (macOS, Linux IBus/Fcitx5/Wayland) |
| `atomic_write` (bảng cài đặt, `state.json`) | đổi hành vi | Không đổi: vẫn `rename`, guard luôn đúng |
| Windows | — | Không đổi: khay là tiến trình duy nhất ghi `config.json` (cài đặt và gộp hồ sơ học cùng `SvcManager`) |
| Quyền tệp | hoán đổi giữ inode của file tạm (0600) | Như `rename` trước đây |
