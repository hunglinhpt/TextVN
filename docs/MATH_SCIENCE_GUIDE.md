# Gõ ký hiệu toán, lý, hoá với TextVN

**Tiếng Việt** · [English](#english)

Tính năng Math & Science giúp bạn gõ `α`, `≤`, `x²`, `H₂SO₄` hay lệnh LaTeX ngay trong Word, Zalo, trình duyệt mà
không cần mở bảng ký hiệu. Mọi thứ chạy trên máy bạn, không cần mạng.

## 1. Bật tính năng

Tính năng này mặc định **tắt**. Bạn bật bằng một trong các cách sau:

- Mở Bảng điều khiển và chọn ô **Math & Science** trong nhóm *Tùy chọn gõ*.
- Chọn **Math & Science** trong menu của biểu tượng TextVN (Windows: chuột phải biểu tượng; macOS: thanh menu).
- Nhấn **Ctrl + Shift + M** (Windows, macOS, Linux) để bật/tắt nhanh.

Tính năng chạy cả khi bạn đang gõ tiếng Việt lẫn khi đang gõ tiếng Anh. Khi tắt, cách gõ của bạn không thay đổi gì.

## 2. Gõ ký hiệu bằng phím `` ` ``

Phím `` ` `` nằm ở góc trên bên trái bàn phím, dưới phím Esc. Nhấn phím này rồi nhấn thêm một phím nữa. Ví dụ
`` `a `` ra `α`, `` `< `` ra `≤`. Chữ hoa và chữ thường cho kết quả khác nhau.

| Nhóm | Phím nhấn sau `` ` `` |
|---|---|
| **Hy Lạp thường** | `a` α · `b` β · `g` γ · `d` δ · `e` ε · `z` ζ · `h` η · `t` θ · `k` κ · `l` λ · `m` µ · `p` π · `r` ρ · `s` σ · `f` φ · `c` χ · `y` ψ · `w` ω |
| **Hy Lạp hoa** | `B` Β · `G` Γ · `D` Δ · `T` Θ · `L` Λ · `P` Π · `F` Φ · `Y` Ψ · `W` Ω · `X` Ξ |
| **Phép tính, so sánh** | `+` ± · `x` × · `/` ÷ · `.` · · `=` ≠ · `~` ≈ · `<` ≤ · `>` ≥ |
| **Ký hiệu khác** | `8` ∞ · `o` ° · `O` ∅ · `n` ∇ · `N` ∂ · `A` ∀ · `E` ∃ · `q` √ · `i` ∫ · `I` ∬ · `S` ∑ |

- Muốn gõ chính dấu `` ` ``: nhấn phím này hai lần.
- Lỡ nhấn `` ` ``: nhấn **Esc**, hoặc chờ khoảng một giây rưỡi rồi gõ tiếp.

## 3. Số mũ và chỉ số

Nhấn `` ` `` rồi `^` để viết số mũ, `` ` `` rồi `_` để viết chỉ số dưới.

| Bạn gõ | Kết quả |
|---|---|
| ``x`^2`` | `x²` |
| ``x`^-1`` | `x⁻¹` |
| ``x`^(n+1)`` | `x⁽ⁿ⁺¹⁾` |
| ``a`_n-1`` | `aₙ₋₁` |
| ``H`_2SO`_4`` | `H₂SO₄` |

Dùng được với chữ số, `+`, `-`, ngoặc tròn, `n` và `i`. Nhấn dấu cách để quay lại chữ thường. Nếu gõ `x^2` hay `H2SO4`
mà không có dấu `` ` `` thì chữ giữ nguyên.

## 4. Gõ bằng tên: `\tên` rồi dấu cách

Không nhớ phím nào? Gõ dấu `\`, tên ký hiệu bằng tiếng Việt không dấu, rồi nhấn dấu cách.

| Gõ | Kết quả | Gõ | Kết quả |
|---|---|---|---|
| `\can` | `√x` | `\phanso` hoặc `\ps` | `a/b` |
| `\tong` | ∑ | `\tichphan` hoặc `\tp` | ∫ |
| `\vocuc` hoặc `\inf` | ∞ | `\voimoi` | ∀ |
| `\thuoc` | ∈ | `\suyra` | ⇒ |
| `\tuongduonglogic` | ⇔ | `\khac` | ≠ |
| `\nhohon` | ≤ | `\lonhon` | ≥ |
| `\nhan` | × | `\chia` | ÷ |
| `\vuonggoc` | ⊥ | `\songsong` | ∥ |
| `\goc` | ∠ | `\do` | ° |
| `\duongkinh` | Ø | `\ohm` | Ω |
| `\vecto` | a⃗ | `\thuannghich` | A⁻¹ |

**Hoá học:** `\h2o` → H₂O, `\co2` → CO₂, `\h2so4` → H₂SO₄, `\Fe2+` → Fe²⁺, `\OH-` → OH⁻, `\SO4-2` → SO₄²⁻.

## 5. Ma trận và hệ phương trình

Gõ tên kèm kích thước rồi nhấn dấu cách, sau đó sửa từng ô.

| Gõ | Kết quả |
|---|---|
| `\mat2x2` | `[a11  a12; a21  a22]` |
| `\hpt3` | `x1 = 0; x2 = 0; x3 = 0` |

Ở kiểu xuất LaTeX, `\mat2x2`, `\mat3x3`, `\mat4x4`, `\det3`, `\hpt3` hay `\cases3` tự bung thành khối `\begin{matrix} … \end{matrix}`, `\begin{vmatrix} … \end{vmatrix}` hoặc `\begin{cases} … \end{cases}` (hỗ trợ mẫu tới 512 ký tự) và đặt sẵn con trỏ vào ô đầu tiên.

## 6. Tính nhanh

Gõ phép tính giữa hai dấu `=`:

| Bạn gõ | Kết quả |
|---|---|
| `=0.1+0.2=` | `0.3` |
| `=2^10=` | `1024` |
| `=sin(pi/6)=` | `0.5` |

Dùng được `+ - * / ^ %`, ngoặc, `sqrt sin cos tan ln log10 abs`, `pi` và `e`. Phép tính sai hoặc chia cho 0 thì chữ giữ
nguyên. Dấu `=` trong câu văn bình thường không bị ảnh hưởng.

## 7. Viết LaTeX hoặc Typst

Mặc định TextVN chèn ký tự dùng được ở mọi nơi. Nếu bạn soạn LaTeX hoặc Typst, hãy đổi kiểu xuất:

- **Phím tắt (Windows, macOS, Linux):** nhấn **Ctrl + Alt + M** để lần lượt chuyển qua *tự chọn theo ứng dụng*, *ký tự thường*, *LaTeX*,
  *UnicodeMath* và *Typst*.
- **Cấu hình cố định:** mở [tệp cấu hình](user-guide.md#12-tệp-cấu-hình) và đặt `output_mode` trong mục `math` thành
  `"Normal"`, `"Latex"`, `"UnicodeMath"`, `"Typst"` hoặc `"AutoByApp"`.

Ví dụ phím `` `/ `` ra `÷` ở kiểu ký tự thường, `\frac{}{}` ở LaTeX và `frac(, )` ở Typst.

Khi bạn viết trong `$...$`, `\(...\)` hay môi trường toán của LaTeX, tiếng Việt tự tạm dừng để không làm hỏng công thức.
Trong `\text{...}`, `\section{...}` và phần văn bản, bạn vẫn gõ tiếng Việt như thường. Các từ trong mã như `0xFF`, `u32`,
`CAN_FD` giữ nguyên.

## 8. Gõ bằng phím AltGr (tuỳ chọn)

Đặt `"altgr_enabled": true` trong mục `math` của tệp cấu hình, rồi giữ **Ctrl + Alt** (hoặc **Ctrl + Alt + Shift** với
`+`, `<`, `>`) trên Windows, macOS hay Linux và nhấn một phím:
`a` α · `p` π · `m` µ · `o` Ω · `=` ≠ · `+` ± · `2` ² · `3` ³ · `d` ° · `x` × · `/` ÷ · `q` √ · `<` ≤ · `>` ≥ · `8` ∞.

## 9. Bảng ký hiệu nhanh và dán công thức theo ứng dụng

Khi Math & Science đang bật, hai phím tắt sau hoạt động trên cả Windows, macOS và Linux:

- **Ctrl + Alt + Space** — mở bảng ký hiệu nhanh (`∑ `): gõ tên tiếng Việt không dấu hoặc tên lệnh LaTeX để lọc,
  dùng **↑** / **↓** để chọn, nhấn **Enter** / **Tab**, phím số **1–9** (khi ô tìm còn trống) hoặc bấm chuột để chèn
  đúng kiểu xuất hiện hành; nhấn **Esc** để đóng mà không chèn.
- **Ctrl + Alt + V** — đọc công thức từ bộ nhớ tạm (chỉ đọc, không ghi đè bộ nhớ tạm) và chèn trực tiếp tại con trỏ
  theo ứng dụng đang mở (LaTeX trong trình soạn mã / Overleaf, cú pháp Typst trong tệp Typst, ký tự Unicode gọn trong
  Word, tài liệu và ứng dụng trò chuyện). TextVN tự bỏ qua mục được trình quản lý mật khẩu đánh dấu riêng tư (đóng an
  toàn khi không kiểm tra được cờ riêng tư), đường dẫn, liên kết mạng và văn bản thường.

Cả bốn tổ hợp phím (**Ctrl + Shift + M**, **Ctrl + Alt + M**, **Ctrl + Alt + Space**, **Ctrl + Alt + V**) đều có thể đổi
lại trong mảng `math.hotkeys` của [tệp cấu hình](user-guide.md#12-tệp-cấu-hình).

---

# English

Math & Science lets you type `α`, `≤`, `x²`, `H₂SO₄` or LaTeX commands directly in Word, chat apps and the browser, with no
symbol table to open. Everything runs on your computer, with no network needed.

## 1. Turn it on

This feature is **off** by default. Turn it on in one of these ways:

- Open the Control Panel and tick **Math & Science** under *Tùy chọn gõ* (Typing options).
- Choose **Math & Science** in the TextVN icon menu (Windows: right-click the icon; macOS: menu bar).
- Press **Ctrl + Shift + M** (Windows, macOS, Linux) to switch it on or off quickly.

It works whether you are typing Vietnamese or English. When it is off, your typing does not change at all.

## 2. Type symbols with the `` ` `` key

The `` ` `` key is at the top left of the keyboard, below Esc. Press it, then press one more key. For example, `` `a `` gives
`α` and `` `< `` gives `≤`. Upper-case and lower-case letters give different results.

| Group | Key to press after `` ` `` |
|---|---|
| **Greek, lower case** | `a` α · `b` β · `g` γ · `d` δ · `e` ε · `z` ζ · `h` η · `t` θ · `k` κ · `l` λ · `m` µ · `p` π · `r` ρ · `s` σ · `f` φ · `c` χ · `y` ψ · `w` ω |
| **Greek, upper case** | `B` Β · `G` Γ · `D` Δ · `T` Θ · `L` Λ · `P` Π · `F` Φ · `Y` Ψ · `W` Ω · `X` Ξ |
| **Arithmetic, comparison** | `+` ± · `x` × · `/` ÷ · `.` · · `=` ≠ · `~` ≈ · `<` ≤ · `>` ≥ |
| **Other symbols** | `8` ∞ · `o` ° · `O` ∅ · `n` ∇ · `N` ∂ · `A` ∀ · `E` ∃ · `q` √ · `i` ∫ · `I` ∬ · `S` ∑ |

- To type the `` ` `` character itself, press the key twice.
- Pressed `` ` `` by mistake? Press **Esc**, or wait about a second and a half and carry on typing.

## 3. Superscripts and subscripts

Press `` ` `` then `^` for a superscript, or `` ` `` then `_` for a subscript.

| You type | Result |
|---|---|
| ``x`^2`` | `x²` |
| ``x`^-1`` | `x⁻¹` |
| ``x`^(n+1)`` | `x⁽ⁿ⁺¹⁾` |
| ``a`_n-1`` | `aₙ₋₁` |
| ``H`_2SO`_4`` | `H₂SO₄` |

This works with digits, `+`, `-`, round brackets, `n` and `i`. Press Space to go back to normal text. If you type `x^2` or
`H2SO4` without the `` ` `` key, the text stays as it is.

## 4. Type by name: `\name`, then Space

Cannot remember the key? Type `\`, the Vietnamese name of the symbol without accents, then Space.

| Type | Result | Type | Result |
|---|---|---|---|
| `\can` (root) | `√x` | `\phanso` or `\ps` (fraction) | `a/b` |
| `\tong` (sum) | ∑ | `\tichphan` or `\tp` (integral) | ∫ |
| `\vocuc` or `\inf` (infinity) | ∞ | `\voimoi` (for all) | ∀ |
| `\thuoc` (element of) | ∈ | `\suyra` (implies) | ⇒ |
| `\tuongduonglogic` (if and only if) | ⇔ | `\khac` (not equal) | ≠ |
| `\nhohon` (at most) | ≤ | `\lonhon` (at least) | ≥ |
| `\nhan` (times) | × | `\chia` (divide) | ÷ |
| `\vuonggoc` (perpendicular) | ⊥ | `\songsong` (parallel) | ∥ |
| `\goc` (angle) | ∠ | `\do` (degree) | ° |
| `\duongkinh` (diameter) | Ø | `\ohm` | Ω |
| `\vecto` (vector) | a⃗ | `\thuannghich` (inverse) | A⁻¹ |

**Chemistry:** `\h2o` → H₂O, `\co2` → CO₂, `\h2so4` → H₂SO₄, `\Fe2+` → Fe²⁺, `\OH-` → OH⁻, `\SO4-2` → SO₄²⁻.

## 5. Matrices and systems of equations

Type the name with its size, press Space, then edit each cell.

| Type | Result |
|---|---|
| `\mat2x2` | `[a11  a12; a21  a22]` |
| `\hpt3` | `x1 = 0; x2 = 0; x3 = 0` |

With LaTeX output, `\mat2x2`, `\mat3x3`, `\mat4x4`, `\det3`, `\hpt3` and `\cases3` expand to `\begin{matrix} … \end{matrix}`, `\begin{vmatrix} … \end{vmatrix}` or `\begin{cases} … \end{cases}` (templates up to 512 characters) and place the cursor inside the first cell.

## 6. Quick calculations

Type a calculation between two `=` signs:

| You type | Result |
|---|---|
| `=0.1+0.2=` | `0.3` |
| `=2^10=` | `1024` |
| `=sin(pi/6)=` | `0.5` |

You can use `+ - * / ^ %`, brackets, `sqrt sin cos tan ln log10 abs`, `pi` and `e`. If the calculation is invalid or divides
by zero, the text stays as typed. An `=` sign in ordinary sentences is not affected.

## 7. Write LaTeX or Typst

By default TextVN inserts characters that work everywhere. If you write LaTeX or Typst, change the output style:

- **Shortcut (Windows, macOS, Linux):** press **Ctrl + Alt + M** to step through *by application*, *plain characters*, *LaTeX*, *UnicodeMath* and
  *Typst*.
- **Fixed setting:** open the [configuration file](user-guide.md#12-tệp-cấu-hình) and set `output_mode` in the `math` section to
  `"Normal"`, `"Latex"`, `"UnicodeMath"`, `"Typst"` or `"AutoByApp"`.

For example, `` `/ `` gives `÷` with plain characters, `\frac{}{}` in LaTeX and `frac(, )` in Typst.

Inside `$...$`, `\(...\)` or a LaTeX math environment, Vietnamese typing pauses so that it does not break your formula. Inside
`\text{...}`, `\section{...}` and ordinary text you can type Vietnamese as usual. Code words such as `0xFF`, `u32` and `CAN_FD`
stay as they are.

## 8. Type with the AltGr key (optional)

Set `"altgr_enabled": true` in the `math` section of the configuration file, then hold **Ctrl + Alt** (or **Ctrl + Alt + Shift**
for `+`, `<`, `>`) on Windows, macOS or Linux and press a key:
`a` α · `p` π · `m` µ · `o` Ω · `=` ≠ · `+` ± · `2` ² · `3` ³ · `d` ° · `x` × · `/` ÷ · `q` √ · `<` ≤ · `>` ≥ · `8` ∞.

## 9. Quick symbol palette and smart formula paste

When Math & Science is on, both shortcuts below work on Windows, macOS and Linux:

- **Ctrl + Alt + Space** — opens the quick symbol palette (`∑ `): type a Vietnamese or LaTeX name to filter, use **↑** / **↓**
  to select, press **Enter** / **Tab**, digits **1–9** (while the search query is empty) or click to insert in the active output
  style; press **Esc** to close without inserting.
- **Ctrl + Alt + V** — reads a formula from the clipboard (read-only, without overwriting your clipboard) and inserts
  it directly at the caret formatted for the active app (LaTeX for code editors / Overleaf, Typst syntax for Typst
  files, clean Unicode symbols for Word, documents and chat apps). TextVN automatically skips clipboard items marked
  private by password managers (failing closed when privacy metadata cannot be verified), as well as URLs, file paths
  and ordinary text.

All four shortcuts (**Ctrl + Shift + M**, **Ctrl + Alt + M**, **Ctrl + Alt + Space**, **Ctrl + Alt + V**) can be remapped in
the `math.hotkeys` array of the [configuration file](user-guide.md#12-tệp-cấu-hình).
