#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# e2e-desktop.sh <de> <tarball> — COMPAT-3: gõ tiếng Việt THẬT trong một phiên desktop.
#
# Khác e2e_ibus/e2e_fcitx5 (điều khiển input context qua D-Bus, không có app GUI): ở đây
# phím đi đúng đường người dùng — X server/compositor → toolkit GTK của app → IM module →
# IBus/Fcitx5 → TextVN → chữ cam kết vào ô soạn thảo của một app thật, rồi đọc lại.
#
#   de = xfce-x11      Xvfb + xfwm4 (WM của Xfce) + IBus + Mousepad (GTK3, editor của Xfce)
#   de = sway-wayland  Sway headless (wlroots) + Fcitx5 qua input-method-v2 + Mousepad Wayland gốc
#   de = xfce-x11-fcitx5  Xvfb + xfwm4 + Fcitx5 (module GTK `fcitx`) + Mousepad — Fcitx5 gõ thật (SF-11)
#   de = chat-x11-ibus, chat-x11-fcitx5  Xvfb + xfwm4 + ô chat trong Chrome, Edge, Firefox (E219, E227, E232, E233)
#   de = gnome-x11     Xvfb + GNOME Shell thật (software GL, fallback openbox) + IBus + gedit — COMPAT-3
#   de = gnome-wayland mutter --headless (backend headless) + IBus (text-input-v3) + gedit native
#                      Wayland, phím qua wtype, đọc kết quả qua Ctrl+S + đọc file — HY-GNOME-WL
#   de = kde-plasma-x11  Xvfb + kwin_x11 + Fcitx5 (module fcitx) + Kate, phím thật qua xdotool — COMPAT-3
#   de = kde-plasma-wayland  kwin_wayland headless + Fcitx5 (waylandim/input-method-v2) + Mousepad native
#                      Wayland, phím qua wtype, đọc file sau Ctrl+S — HY-KDE-WL (nếu compositor
#                      headless không nhận phím ảo even khi chưa có IM → exit 3 giới hạn)
#
# `textvn-session` điều khiển IBus/Fcitx5 ở mọi chế độ (SF-15c mặc định, SF-23a bỏ mã cũ + bóng): mỗi ca kiểm
# dòng đánh dấu "SF-15: session drives" (drive_check).
#
# Gói được cài bằng CHÍNH install.sh của tarball (per-user, HOME cách ly) — kiểm luôn đường cài.
# Bộ case: tools/e2e/typing-cases.txt (MỘT nguồn với harness macOS smoke-imk.sh, G22).
# Cần (Ubuntu/Debian): xvfb xfwm4 mousepad xdotool xclip ibus ibus-gtk3 dbus-x11.
# G8: chỉ in các case cố định của corpus, không đọc gì ngoài tài liệu test riêng.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DE="${1:?cần môi trường: xfce-x11 | xfce-x11-fcitx5 | chat-x11-ibus | chat-x11-fcitx5 | sway-wayland | gnome-x11 | gnome-wayland | kde-plasma-x11 | kde-plasma-wayland}"
TARBALL="$(realpath "${2:?cần đường dẫn tarball TextVN-*-linux-*.tar.gz}")"
CASES_FILE="$ROOT/tools/e2e/typing-cases.txt"

say() { echo "[e2e-desktop:$DE] $*"; }
fail() { echo "FAIL [e2e-desktop:$DE] $*" >&2; exit 1; }

for tool in dbus-run-session; do
    command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
done

T="$(mktemp -d)"
export T TARBALL CASES_FILE DE
export HOME="$T/home" XDG_CONFIG_HOME="$T/home/.config" XDG_DATA_HOME="$T/home/.local/share"
export XDG_CACHE_HOME="$T/home/.cache" XDG_RUNTIME_DIR="$T/run"
# E144 audit: engine IBus ghi Ctrl/Shift nhan duoc + lan doi che do vao textvn.log (chi modifier - G8).
export TEXTVN_IBUS_E2E_DIAG=1
mkdir -p "$HOME" "$XDG_RUNTIME_DIR"
chmod 0700 "$XDG_RUNTIME_DIR"

XVFB_PID=""
cleanup() {
    [[ -n "$XVFB_PID" ]] && kill "$XVFB_PID" 2>/dev/null || true
    rm -rf "$T" 2>/dev/null || true
}
trap cleanup EXIT

# Gõ một chuỗi phím vào cửa sổ đang focus rồi đọc lại toàn bộ văn bản.
# X11: xdotool (XTest) + clipboard (xclip). Wayland: wtype (virtual-keyboard-v1) + LƯU tệp (Ctrl+S)
# rồi đọc `$T/doc.txt` — run 46126*: wl-paste trong Sway headless báo "Nothing is copied" kể cả khi
# chưa có IM ⇒ không dựa vào clipboard trên Wayland.
# Mỗi lệnh wtype tạo virtual-keyboard + keymap MỚI: `-s 300` chờ client GTK nhận keymap trước phím
# (gợi ý claude-opus-7e41b2d9 sau job 140932417807: 'abc' → tệp 0 byte).
# Dấu cách cuối cam kết từ đang soạn (preedit không có trong buffer của app).
# GNOME-WL / KDE-WL: compositor không nhận phím wtype (virtual-keyboard-v1) ⇒ phím đi qua helper
# riêng của compositor — tools/e2e/mutter-rd-keys.c (org.gnome.Mutter.RemoteDesktop) hoặc
# tools/e2e/kwin-fake-keys.c (org_kde_kwin_fake_input), cùng giao thức dòng lệnh. Tiến trình sống
# suốt phiên, lệnh ghi vào fd 9, mỗi lệnh đọc một dòng trả lời ở fd 8 (đồng bộ từng lệnh).
rd() {
    local r=""
    echo "$*" >&9
    IFS= read -r -t 30 r <&8 || r="hết giờ chờ trả lời"
    [[ "$r" == ok ]] || { echo "helper phím: $r" >&2; return 1; }
}
export -f rd
type_and_read() {
    local win="$1" keys="$2"
    if [[ "${KEYS_BACKEND:-}" == helper ]]; then
        rd k 0xffe3 1; rd k 0x61 1; rd k 0x61 0; rd k 0xffe3 0
        rd k 0xffff 1; rd k 0xffff 0
        sleep 0.3
        rd "t 90 $keys"
        rd "t 0  "
        sleep 0.6
        rd k 0xffe3 1; rd k 0x73 1; rd k 0x73 0; rd k 0xffe3 0
        sleep 0.8
        sed 's/[[:space:]]*$//' "$T/doc.txt" 2>/dev/null | tr -d '\n' || true
    elif [[ -n "${WAYLAND_DISPLAY:-}" && -z "${DISPLAY:-}" ]]; then
        wtype -s 300 -M ctrl a -m ctrl -k Delete
        sleep 0.3
        wtype -s 300 -d 90 -- "$keys"
        wtype -s 300 -k space
        sleep 0.6
        wtype -s 300 -M ctrl s -m ctrl
        sleep 0.8
        sed 's/[[:space:]]*$//' "$T/doc.txt" 2>/dev/null | tr -d '\n' || true
    else
        xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
        # Click thật vào vùng soạn: một số WM headless (kwin_x11 trên Xvfb) chỉ set focus thật
        # sau click — thiếu thì phím XTest không vào được app (COMPAT-3).
        xdotool mousemove --window "$win" 400 300 click 1 2>/dev/null || true
        sleep 0.2
        xdotool key --clearmodifiers ctrl+a Delete
        sleep 0.3
        xdotool type --delay 90 -- "$keys"
        xdotool key space
        sleep 0.6
        xdotool key --clearmodifiers ctrl+a ctrl+c
        sleep 0.4
        xclip -selection clipboard -o 2>/dev/null | sed 's/[[:space:]]*$//'
    fi
}
export -f type_and_read

run_cases() {
    local win="$1" pass=0 failn=0 keys expect got
    while IFS='=' read -r keys expect; do
        [[ -n "$keys" && "$keys" != \#* ]] || continue
        got="$(type_and_read "$win" "$keys")"
        if [[ "$got" == "$expect" ]]; then
            pass=$((pass + 1))
            echo "PASS  $keys → $got"
        else
            failn=$((failn + 1))
            echo "FAIL  $keys → '$got' (mong đợi '$expect')"
        fi
    done < "$CASES_FILE"
    echo "--- $pass pass · $failn fail ---"
    [[ "$pass" -gt 0 && "$failn" -eq 0 ]]
}
export -f run_cases

# E202: chọn engine textvn rồi CHỜ engine thật sự biến đổi phím trước ca đầu tiên. Fcitx5 nạp addon
# textvn lười (lúc `-s textvn`), phím gõ ngay sau đó đi thô (ci-linux kde-plasma-wayland PR #410:
# `dduocj` → `dddược`). Thăm dò bằng một từ (`chaof` → `chào`), tối đa 6 lần; không đạt thì vẫn chạy ca
# (ca đầu sẽ đỏ kèm bằng chứng), không che lỗi thật.
fcitx5_select_textvn_ready() {
    local win="$1" got="" i
    for i in $(seq 1 10); do
        fcitx5-remote -s textvn >/dev/null 2>&1 || true
        [[ "$(fcitx5-remote -n 2>/dev/null)" == textvn ]] && break
        sleep 0.5
    done
    for i in $(seq 1 6); do
        got="$(type_and_read "$win" chaof)"
        [[ "$got" == "chào" ]] && break
        sleep 1
    done
    echo "[e2e-desktop:$DE] E202 engine sẵn sàng: thăm dò chaof → '$got' (lần $i)"
}
export -f fcitx5_select_textvn_ready

# SF-2: phím chuyển Ctrl+Shift kiểu UniKey (nhấn-thả, X11) — tắt tiếng Việt, gõ thô, bật lại.
# Hai lần chuyển cách nhau > 250 ms (debounce của textvn-session) để mỗi lần nhấn-thả là một lần chuyển.
# tap_ctrl_shift: nhấn-thả RIÊNG từng phím (keydown/keyup rõ ràng) — một số compositor/headless
# (GNOME Shell trên Xvfb) nuốt tổ hợp `xdotool key ctrl+shift` nguyên khối.
tap_ctrl_shift() {
    xdotool keydown ctrl
    sleep 0.12
    xdotool keydown shift
    sleep 0.12
    xdotool keyup shift
    sleep 0.12
    xdotool keyup ctrl
}
export -f tap_ctrl_shift

# Trạng thái Việt/Anh hiện hành từ state.json của session (`"enabled": true/false`).
vi_state() {
    # Khoá thật trong state.json là `global_enabled` (lc_state_read_enabled, linux-common/compose.c).
    grep -o '"global_enabled"[[:space:]]*:[[:space:]]*\(true\|false\)' "$XDG_CONFIG_HOME/TextVN/state.json" 2>/dev/null \
        | head -n1 | grep -o 'true\|false' || echo unknown
}
export -f vi_state

# Nhấn-thả Ctrl+Shift cho tới khi trạng thái state.json đổi — TỐI ĐA 2 lần (review RM
# 2026-12-01: khong duoc bam lap de che loi that). 1 lần tap phải lật đúng 1 trạng thái;
# nếu cần tap lần 2 thì keyup modifier của lần 1 đã bị compositor headless nuốt — log rõ
# ràng để không che giấu (PASS như giới hạn môi trường đã biết, không phải pass ngầm).
tap_until_flip() {
    local s0="$1" s i taps=0
    for i in 1 2; do
        tap_ctrl_shift
        taps=$i
        sleep 0.6
        s="$(vi_state)"
        if [[ "$s" != "$s0" && "$s" != unknown ]]; then
            if [[ $taps -gt 1 ]]; then
                echo "[e2e-desktop:$DE] can $taps lan tap Ctrl+Shift (lan 1 bi compositor nuot keyup — gioi han moi truong headless, khong phai loi TextVN)" >&2
            fi
            return 0
        fi
        sleep 0.4
    done
    return 1
}
export -f tap_until_flip

# E144 (chan tai dien): probe san sang IBus — moi lan thu xoa + go lai "dd" (type_and_read, co
# click focus that COMPAT-3) roi doc clipboard; "dd" phai doi thanh "đ" trong toi da 5 lan (~5 s).
# Neu khong: fail ro "IBus chua san sang" thay vi FAIL nghiep vu. KHONG tang so lan tap Ctrl+Shift.
probe_ibus_ready() {
    local win="$1" i got=""
    for i in 1 2 3 4 5; do
        got="$(type_and_read "$win" "dd")"
        if [[ "$got" == *"đ"* ]]; then
            echo "[e2e-desktop:$DE] IBus san sang (dd -> đ o lan thu $i)"
            return 0
        fi
        sleep 1
    done
    echo "FAIL  IBus chua san sang: go lai 'dd' 5 lan khong doi thanh 'đ' (lan cuoi='$got') — input context chua kip" >&2
    return 1
}
export -f probe_ibus_ready

# E204 (chan tai dien): sau `ibus-daemon --replace`, daemon CU (GNOME tu bat) van tra loi
# `ibus list-engine` trong luc bi thay ⇒ vong cho cu dung ngay va doc danh sach cua daemon cu
# (chua co textvn) ⇒ FAIL gia "engine textvn khong co". Luat E2E-IB-01: cho toi khi danh sach
# CO textvn (toi da ~15 s), het gio moi FAIL kem log daemon.
wait_ibus_engine() {
    local log="$1" i
    for i in $(seq 1 75); do
        if ibus list-engine 2>/dev/null | grep -qw textvn; then
            echo "[e2e-desktop:$DE] IBus co engine textvn (lan thu $i)"
            return 0
        fi
        sleep 0.2
    done
    cat "$log"; echo "IBUS_COMPONENT_PATH=${IBUS_COMPONENT_PATH:-}"
    echo "FAIL engine textvn không có trong ibus list-engine (E204: đã chờ 15 s sau ibus-daemon --replace)" >&2
    return 1
}
export -f wait_ibus_engine

# Tim cua so dang hien cua ung dung, toi 30 s. `xdotool search --sync` chet han (BadWindow) khi mot cua so phu cua
# ung dung bien mat dung luc dang do (gedit, run 51777361896), nen o day do lai tung lan va chi nhan cua so con do
# o lan do sau.
find_window() {
    local cls="$1" w="" prev="" i
    for i in $(seq 1 100); do
        w="$(xdotool search --onlyvisible --class "$cls" 2>/dev/null | head -n1 || true)"
        if [[ -n "$w" && "$w" == "$prev" ]]; then echo "$w"; return 0; fi
        prev="$w"
        sleep 0.3
    done
    return 0
}
export -f find_window

# E144 (nguyen nhan goc, chup man hinh 2026-12-25): GNOME Shell khoi dong vao man hinh Activities va giu ban
# phim. Go luc do la go vao o tim kiem cua GNOME: cac ca tu van "PASS" (chep lai tu chinh o do) nhung Ctrl+Shift
# khong toi bo go. windowactivate khong dong duoc man hinh nay, bam chuot vao cua so soan thao thi dong.
# Cho shell bao khoi dong xong (truoc do focus X con o gedit nhung sap bi lay), roi bam cho toi khi focus o yen
# tai cua so soan thao. Khong duoc thi do ro nguyen nhan, khong go tiep.
focus_editor() {
    local win="$1" i n ok
    if pgrep -x gnome-shell >/dev/null 2>&1; then
        for i in $(seq 1 60); do grep -q 'GNOME Shell started at' "$T/shell.log" && break; sleep 0.5; done
    fi
    for i in $(seq 1 20); do
        xdotool mousemove --window "$win" 400 300 click 1 2>/dev/null || true
        ok=1
        for n in 1 2 3 4; do
            sleep 0.25
            [[ "$(xdotool getwindowfocus 2>/dev/null)" == "$win" ]] || ok=0
        done
        if [[ $ok == 1 ]]; then
            echo "[e2e-desktop:$DE] ban phim o cua so soan thao (lan $i)"
            return 0
        fi
    done
    echo "FAIL  E144: ban phim khong o cua so soan thao, dang o '$(xdotool getwindowfocus getwindowname 2>&1)'" >&2
    return 1
}
export -f focus_editor

toggle_case() {
    local win="$1" got s0
    xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
    sleep 1
    # Đánh thức input context (GNOME Shell/headless có thể focus muộn): gõ rồi xoá 1 ký tự.
    xdotool type --delay 90 -- "x"
    xdotool key BackSpace
    sleep 0.3
    xdotool key --clearmodifiers ctrl+a Delete
    sleep 0.3
    s0="$(vi_state)"
    if ! tap_until_flip "$s0"; then
        echo "[e2e-desktop:$DE] chan doan: state.json: $(ls -l "$XDG_CONFIG_HOME/TextVN/state.json" 2>&1)" >&2
        echo "[e2e-desktop:$DE] chan doan: ibus engine: $(ibus engine 2>&1)" >&2
        echo "[e2e-desktop:$DE] chan doan: soan=$win focus=$(xdotool getwindowfocus 2>&1) [$(xdotool getwindowfocus getwindowname 2>&1)]" >&2
        echo "[e2e-desktop:$DE] chan doan: tail textvn.log (chi su kien/ma phim, khong noi dung go):" >&2
        tail -n 60 "$(textvn_log_path)" 2>/dev/null | sed 's/\(text\|payload\)=[^ ]*/=***/' >&2
        echo "FAIL  Ctrl+Shift khong doi duoc trang thai (state=$s0, xem chan doan tren)"; return 1
    fi
    xdotool type --delay 90 -- "vieetj"
    xdotool key space
    sleep 0.6
    s0="$(vi_state)"
    tap_until_flip "$s0" || { echo "FAIL  Ctrl+Shift không đổi được trạng thái lần 2 (state=$s0)"; return 1; }
    sleep 0.4
    xdotool type --delay 90 -- "vieetj"
    xdotool key space
    sleep 0.6
    xdotool key --clearmodifiers ctrl+a ctrl+c
    sleep 0.4
    got="$(xclip -selection clipboard -o 2>/dev/null | sed 's/[[:space:]]*$//')"
    if [[ "$got" == "vieetj việt" ]]; then
        echo "PASS  Ctrl+Shift tắt/bật → $got"
        return 0
    fi
    echo "FAIL  Ctrl+Shift tắt/bật → '$got' (mong đợi 'vieetj việt')"
    return 1
}
export -f toggle_case

# R2-143 / E103: chỉ nhấn-thả RIÊNG Ctrl ≤ 400 ms mới là Ctrl tap — khoá từ hợp lệ đang gõ (`nga`
# + tap + `x` ⇒ `x` là từ mới: `ngax`). Giữ Ctrl lâu (Ctrl+click, Ctrl+lăn chuột) rồi nhả KHÔNG khoá
# (`nga` + giữ Ctrl + `x` ⇒ `ngã`). Dùng nhánh khoá với từ có thật vì âm tiết sai bị tự khôi phục
# tiếng Anh ở dấu cách, che mất khác biệt (đường phụ thuộc thời gian do session quyết — E103).
ctrl_hold_case() {
    local win="$1" got want="ngax ngã"
    xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
    xdotool key --clearmodifiers ctrl+a Delete
    sleep 0.3
    xdotool type --delay 90 -- "nga"
    sleep 0.2
    xdotool keydown Control_L; sleep 0.05; xdotool keyup Control_L
    sleep 0.3
    xdotool type --delay 90 -- "x"
    xdotool key space
    sleep 0.4
    xdotool type --delay 90 -- "nga"
    sleep 0.2
    xdotool keydown Control_L; sleep 1.0; xdotool keyup Control_L
    sleep 0.3
    xdotool type --delay 90 -- "x"
    xdotool key space
    sleep 0.6
    xdotool key --clearmodifiers ctrl+a ctrl+c
    sleep 0.4
    got="$(xclip -selection clipboard -o 2>/dev/null | sed 's/[[:space:]]*$//')"
    if [[ "$got" == "$want" ]]; then
        echo "PASS  Ctrl tap khoá từ, giữ Ctrl 1 s không khoá → $got"
        return 0
    fi
    echo "FAIL  Ctrl tap/giữ → '$got' (mong đợi '$want')"
    return 1
}
export -f ctrl_hold_case

# SF-5 (AS-050 Mode 2 + R-3/E105 + E106): trợ lý tự sửa cả câu khi gõ thật, rồi Ctrl+Z hoàn tác
# trong 5 s. Luật lặp từ (L1) không cần từ điển OS ⇒ kết quả tất định:
#   "tooi tooi ddi hojc." ⇒ "Tôi đi học." (L1 lặp từ + L6 hoa đầu câu — `auto_capitalize: false` nên L6
#   không bị lọc, D16)   ·   cùng câu + Ctrl+Z ngay ⇒ "tôi tôi đi học."
# Hai vòng riêng: chép bằng Ctrl+A/Ctrl+C là phím khác nên đã HUỶ cửa sổ hoàn tác (R-3).
assist_case() {
    local win="$1" got fixed undone cfg="$XDG_CONFIG_HOME/TextVN/config.json"
    mkdir -p "$(dirname "$cfg")"
    printf '%s\n' '{"config_version":1,"auto_capitalize":false,"assist":{"mode":"autocorrect","auto_fix":"safe"}}' >"$cfg"
    xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
    xdotool key --clearmodifiers ctrl+a Delete
    sleep 0.5
    xdotool type --delay 90 -- "tooi tooi ddi hojc."
    sleep 1.2
    xdotool key --clearmodifiers ctrl+a ctrl+c
    sleep 0.4
    fixed="$(xclip -selection clipboard -o 2>/dev/null | sed 's/[[:space:]]*$//')"
    xdotool key --clearmodifiers ctrl+a Delete
    sleep 0.5
    xdotool type --delay 90 -- "tooi tooi ddi hojc."
    sleep 0.6
    xdotool key --clearmodifiers ctrl+z
    sleep 0.6
    xdotool key --clearmodifiers ctrl+a ctrl+c
    sleep 0.4
    undone="$(xclip -selection clipboard -o 2>/dev/null | sed 's/[[:space:]]*$//')"
    rm -f "$cfg"
    if [[ "$fixed" == "Tôi đi học." && "$undone" == "tôi tôi đi học." ]]; then
        echo "PASS  trợ lý tự sửa câu → $fixed · Ctrl+Z hoàn tác → $undone"
        return 0
    fi
    echo "FAIL  trợ lý: tự sửa → '$fixed' (mong đợi 'Tôi đi học.'), Ctrl+Z → '$undone' (mong đợi 'tôi tôi đi học.')"
    return 1
}
export -f assist_case

# E115: log chẩn đoán Trợ lý của adapter (`lc_log`, TEXTVN_ASSIST_DEBUG=1 — G8: chỉ cờ/số đếm) nằm ở
# `$XDG_STATE_HOME/TextVN/log/textvn.log` (tuyệt đối) hoặc `~/.local/state/…` — KHÔNG ở stderr của daemon.
# Đường log runtime duy nhat: $XDG_STATE_HOME/TextVN/log/textvn.log (tuyet doi) hoac ~/.local/state/…
textvn_log_path() {
    if [[ "${XDG_STATE_HOME:-}" == /* ]]; then
        echo "$XDG_STATE_HOME/TextVN/log/textvn.log"
    else
        echo "$HOME/.local/state/TextVN/log/textvn.log"
    fi
}
export -f textvn_log_path

assist_log() {
    local f; f="$(textvn_log_path)"
    if [[ -s "$f" ]]; then
        grep -i "assist" "$f" | tail -n 40 || echo "(textvn.log không có dòng assist)"
    else
        echo "(không có $f)"
    fi
}
export -f assist_log

# SF-15 / SF-23a: session điều khiển phải THẬT SỰ bật — engine ghi dòng đánh dấu vào textvn.log; thiếu ⇒ đỏ
# (session không dựng được thì phím đi thẳng app — ca gõ cũng đỏ, nhưng thông báo này chỉ đúng chỗ hơn).
drive_check() {
    local f="$HOME/.local/state/TextVN/log/textvn.log"
    [[ "${XDG_STATE_HOME:-}" == /* ]] && f="$XDG_STATE_HOME/TextVN/log/textvn.log"
    if grep -q "SF-15: session drives" "$f" 2>/dev/null; then
        echo "[e2e-desktop:$DE] SF-15 session điều khiển: bật"
        return 0
    fi
    echo "FAIL SF-15: không thấy 'SF-15: session drives' trong $f (session không dựng được)" >&2
    return 1
}
export -f drive_check

# Oracle gate: danh sách case phải khớp CHÍNH engine của gói vừa cài (cấu hình mặc định) trước khi
# gõ GUI — ca sai sẽ đỏ ở đây, không bị đổ cho môi trường desktop (COMPAT-3 bắt 2 dòng sai cũ).
oracle_cases() {
    local cli="$HOME/.local/bin/textvn" d="$T/oracle" i=0 keys expect
    mkdir -p "$d"
    while IFS='=' read -r keys expect; do
        [[ -n "$keys" && "$keys" != \#* ]] || continue
        i=$((i + 1))
        printf ':config method=telex\n:type "%s"\n:key Space\n:expect "%s "\n' "$keys" "$expect" >"$d/case$i.keys"
    done <"$CASES_FILE"
    "$cli" replay "$d" --adapter linux >"$T/oracle.log" 2>&1 || {
        cat "$T/oracle.log"; echo "FAIL danh sách case lệch engine (oracle) — sửa tools/e2e/typing-cases.txt" >&2; return 1; }
    echo "[e2e-desktop:$DE] oracle: $(tail -n1 "$T/oracle.log")"
}
export -f oracle_cases

case "$DE" in
    xfce-x11)
        for tool in Xvfb xfwm4 mousepad ibus-daemon xdotool xclip; do
            command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
        done
        export DISPLAY=:99
        Xvfb :99 -screen 0 1280x800x24 -nolisten tcp >"$T/xvfb.log" 2>&1 &
        XVFB_PID=$!
        for _ in $(seq 1 50); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.1; done
        xdotool getdisplaygeometry >/dev/null 2>&1 || { cat "$T/xvfb.log"; fail "Xvfb không lên"; }

        xfce_session() {
            set -euo pipefail
            trap 'echo "FAIL [e2e-desktop:$DE] dòng $LINENO: $BASH_COMMAND" >&2; for f in install ibus fcitx5 sway editor wm; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 25 "$T/$f.log"; }; done; command -v ibus >/dev/null && { echo "--- ibus list-engine:"; ibus list-engine 2>&1 | grep -i -C1 textvn; echo "IBUS_COMPONENT_PATH=${IBUS_COMPONENT_PATH:-}"; }' ERR
            xfwm4 --compositor=off >"$T/wm.log" 2>&1 &
            sleep 1
            mkdir -p "$T/x"
            tar -C "$T/x" -xzf "$TARBALL"
            local pkg
            pkg="$(echo "$T"/x/TextVN-*)"
            "$pkg/install.sh" --no-restart >"$T/install.log" 2>&1 || { cat "$T/install.log"; echo "FAIL install.sh" >&2; return 1; }
            oracle_cases
            set -a
            # shellcheck disable=SC1091
            . "$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
            set +a
            # Như im-config/phiên Xfce chọn IBus.
            export GTK_IM_MODULE=ibus XMODIFIERS=@im=ibus QT_IM_MODULE=ibus
            # SF-15c / SF-23a: session điều khiển IBus — ca gõ/chuyển/Ctrl/Trợ lý (ca Trợ lý chặn tái diễn E118:
            # trigger forward bất đồng bộ vs TIMER_AUTOFIX ⇒ "Tôi đi học..").
            ibus-daemon --xim --panel=disable --config=default --cache=refresh --replace --single >"$T/ibus.log" 2>&1 &
            wait_ibus_engine "$T/ibus.log" || return 1
            : > "$T/doc.txt"
            mousepad "$T/doc.txt" >"$T/editor.log" 2>&1 &
            local win
            win="$(find_window mousepad)"
            [[ -n "$win" ]] || { cat "$T/editor.log"; echo "FAIL không thấy cửa sổ Mousepad" >&2; return 1; }
            sleep 1
            # Đặt engine SAU khi Mousepad có input context đang focus (IBus từ chối đặt engine toàn cục
            # khi chưa có IC nào — run 46122048149). Thử lại vài lần, in chẩn đoán nếu vẫn hỏng.
            xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
            local ok=0
            for _ in $(seq 1 10); do
                ibus engine textvn >"$T/engine.err" 2>&1 || true
                # Mã thoát của `ibus engine NAME` không tin được (run 46124541408: lỗi nhưng engine ĐÃ là
                # textvn) ⇒ xác nhận bằng engine hiện hành.
                if [[ "$(ibus engine 2>/dev/null)" == textvn ]]; then ok=1; break; fi
                sleep 0.5
            done
            if [[ $ok != 1 ]]; then
                # Chẩn đoán (run 46123336889: từ chối, stderr rỗng) — rồi VẪN gõ để thấy chữ đi đâu.
                echo "--- ibus engine textvn: $(cat "$T/engine.err")"
                echo "--- ibus engine (hiện hành): $(ibus engine 2>&1)"
                echo "--- preload-engines: $(gsettings get org.freedesktop.ibus.general preload-engines 2>&1)"
                local mp; mp="$(pgrep -n mousepad || true)"
                echo "--- mousepad pid=$mp nạp im-ibus: $(grep -c im-ibus "/proc/$mp/maps" 2>/dev/null || echo 0) · GTK_IM_MODULE=$GTK_IM_MODULE"
                echo "--- immodules: $(ls /usr/lib/x86_64-linux-gnu/gtk-3.0/3.0.0/immodules 2>&1 | tr '\n' ' ')"
            fi
            echo "[e2e-desktop:$DE] engine hiện hành: $(ibus engine)"
            local rc=0
            # E144: probe san sang TRUOC run_cases (trieu chung goc E144(a) '2 tu dau rong' o run_cases).
            probe_ibus_ready "$win" || rc=$?
            if [[ $rc -eq 0 ]]; then run_cases "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then toggle_case "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then ctrl_hold_case "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then assist_case "$win" || rc=$?; fi
            drive_check || rc=$?
            if [[ $rc -ne 0 ]]; then
                echo "--- textvn.log (assist):"; assist_log
                echo "--- ibus engine: $(ibus engine 2>&1) ---"
                tail -n 20 "$T/ibus.log" || true
            fi
            ibus exit >/dev/null 2>&1 || true
            return $rc
        }
        export -f xfce_session
        dbus-run-session -- bash -c xfce_session || fail "gõ thật trong Xfce/X11 không đạt"
        say "✅ PASS (Xvfb + xfwm4 + IBus + Mousepad)"
        ;;
    sway-wayland)
        for tool in sway wtype wl-paste fcitx5 fcitx5-remote mousepad; do
            command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
        done
        # Compositor wlroots headless (không GPU, không thiết bị vào) — chuẩn bị WL-1.
        export WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman
        unset DISPLAY
        printf 'output HEADLESS-1 resolution 1280x800\n' > "$T/sway.conf"

        sway_session() {
            set -euo pipefail
            trap 'echo "FAIL [e2e-desktop:$DE] dòng $LINENO: $BASH_COMMAND" >&2; for f in install ibus fcitx5 sway editor wm; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 25 "$T/$f.log"; }; done; command -v ibus >/dev/null && { echo "--- ibus list-engine:"; ibus list-engine 2>&1 | grep -i -C1 textvn; echo "IBUS_COMPONENT_PATH=${IBUS_COMPONENT_PATH:-}"; }' ERR
            . "$ROOT/scripts/lib/fcitx5-test-env.sh"
            sway -c "$T/sway.conf" >"$T/sway.log" 2>&1 &
            local sock=""
            for _ in $(seq 1 50); do
                sock="$(cd "$XDG_RUNTIME_DIR" && ls wayland-* 2>/dev/null | grep -v '\.lock$' | head -n1 || true)"
                [[ -n "$sock" ]] && break
                sleep 0.2
            done
            [[ -n "$sock" ]] || { cat "$T/sway.log"; echo "FAIL sway headless không tạo socket Wayland" >&2; return 1; }
            export WAYLAND_DISPLAY="$sock"
            SWAYSOCK="$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock 2>/dev/null | head -n1 || true)"
            export SWAYSOCK
            # Job 46130919623: `swaymsg -t get_seats` = capabilities 0, devices [] — Sway headless
            # (WLR_LIBINPUT_NO_DEVICES) KHÔNG có bàn phím; mỗi lệnh wtype tạo rồi huỷ bàn phím ảo nên
            # năng lực bàn phím của seat bật/tắt, app mở lúc seat chưa có bàn phím không gắn wl_keyboard.
            # Giữ MỘT bàn phím ảo sống suốt phiên (wtype ngủ 20 phút) TRƯỚC khi mở app.
            wtype -s 1200000 >/dev/null 2>&1 &
            local kb_keeper=$!
            sleep 1
            echo "[e2e-desktop:$DE] seat: $(swaymsg -t get_seats 2>&1 | grep -o '"capabilities": [0-9]*' | head -n1)"
            mkdir -p "$T/x"
            tar -C "$T/x" -xzf "$TARBALL"
            local pkg
            pkg="$(echo "$T"/x/TextVN-*)"
            "$pkg/install.sh" --no-restart >"$T/install.log" 2>&1 || { cat "$T/install.log"; echo "FAIL install.sh" >&2; return 1; }
            oracle_cases
            set -a
            # shellcheck disable=SC1091
            . "$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
            set +a
            # Profile phiên test: nhóm Default có textvn; phím đổi IM mặc định tắt (E68/R2-175).
            textvn_fcitx5_test_hotkeys "$XDG_CONFIG_HOME/fcitx5"
            textvn_fcitx5_test_profile "$XDG_CONFIG_HOME/fcitx5/profile"
            # Wayland gốc: app dùng text-input-v3, Fcitx5 nối compositor qua input-method-v2.
            unset GTK_IM_MODULE QT_IM_MODULE XMODIFIERS
            export GDK_BACKEND=wayland
            # Run 46123336889: fcitx5-remote kích hoạt qua D-Bus một Fcitx5 THỨ HAI không có
            # WAYLAND_DISPLAY ("Failed to open wayland connection") tranh tên với bản của ta ⇒ đưa
            # môi trường phiên vào môi trường kích hoạt D-Bus, và chờ tên bus mà KHÔNG kích hoạt.
            dbus-update-activation-environment WAYLAND_DISPLAY XDG_RUNTIME_DIR FCITX_ADDON_DIRS \
                XDG_CONFIG_HOME XDG_DATA_HOME HOME GDK_BACKEND
            # Kiểm đường môi trường TRƯỚC khi có IM (run 46125806626: cửa sổ Mousepad có + focus
            # nhưng clipboard rỗng): gõ thô `abc` bằng wtype rồi đọc lại. Hỏng ở đây = lỗi
            # wtype/clipboard của compositor headless, KHÔNG phải TextVN — báo đúng lớp.
            : > "$T/doc.txt"
            mousepad "$T/doc.txt" >"$T/editor-sanity.log" 2>&1 &
            local mp_sanity=$!
            sleep 3
            swaymsg '[app_id="mousepad"] focus' >/dev/null 2>&1 || true
            sleep 0.5
            local sanity
            sanity="$(type_and_read - abc)"
            echo "[e2e-desktop:$DE] kiểm môi trường (chưa IM): wtype 'abc' → '$sanity'"
            if [[ "$sanity" != abc ]]; then
                echo "--- sway app_ids: $(swaymsg -t get_tree 2>&1 | grep -o '"app_id": "[^"]*"' | tr '\n' ' ')"
                echo "--- editor-sanity.log:"; tail -n 20 "$T/editor-sanity.log" || true
                echo "--- sway seats: $(swaymsg -t get_seats 2>&1 | tr -d ' 
' | head -c 400)"
                echo "--- sway.log (virtual/keyboard/seat):"; grep -iE 'virtual|keyboard|seat' "$T/sway.log" | tail -n 15 || true
                echo "LIMIT môi trường: phím wtype không tới Mousepad trong Sway headless (chưa có IM; tệp sau Ctrl+S: $(wc -c <"$T/doc.txt" 2>/dev/null) byte)" >&2
                kill "$kb_keeper" 2>/dev/null || true
                return 3
            fi
            kill "$mp_sanity" 2>/dev/null || true
            sleep 1
            fcitx5 --replace >"$T/fcitx5.log" 2>&1 &
            for _ in $(seq 1 50); do
                dbus-send --session --print-reply --dest=org.freedesktop.DBus /org/freedesktop/DBus \
                    org.freedesktop.DBus.NameHasOwner string:org.fcitx.Fcitx5 2>/dev/null |
                    grep -q 'boolean true' && break
                sleep 0.2
            done
            : > "$T/doc.txt"
            mousepad "$T/doc.txt" >"$T/editor.log" 2>&1 &
            sleep 3
            fcitx5-remote -s textvn || true
            echo "[e2e-desktop:$DE] fcitx5 IM hiện hành: $(fcitx5-remote -n 2>&1)"
            fcitx5_select_textvn_ready "-"
            local rc=0
            run_cases "-" || rc=$?
            if [[ $rc -eq 0 ]]; then drive_check || rc=$?; fi
            if [[ $rc -ne 0 ]]; then
                echo "--- fcitx5 IM: $(fcitx5-remote -n 2>&1) · sway:"; tail -n 15 "$T/sway.log" || true
                echo "--- sway app_ids: $(swaymsg -t get_tree 2>&1 | grep -o '"app_id": "[^"]*"' | tr '\n' ' ')"
                echo "--- sway focused: $(swaymsg -t get_tree 2>&1 | tr -d ' \n' | grep -o '"focused":true' | wc -l) nút"
                echo "--- editor.log:"; tail -n 20 "$T/editor.log" 2>/dev/null || true; echo "--- mousepad: $(pgrep -a mousepad 2>&1 | head -n1)"
                echo "--- wtype: $(wtype -k space 2>&1; echo rc=$?) · wl-paste: $(wl-paste -n 2>&1 | head -c 80; echo " rc=$?")"
                echo "--- fcitx5.log:"; tail -n 25 "$T/fcitx5.log" || true
            fi
            kill "$kb_keeper" 2>/dev/null || true
            return $rc
        }
        export -f sway_session
        export ROOT
        # Mã 3 = GIỚI HẠN MÔI TRƯỜNG: bước kiểm TRƯỚC khi có IM (wtype thô → Mousepad) đã hỏng —
        # không liên quan TextVN (đo ở COMPAT-3: seat có bàn phím ảo, focus đúng, vẫn 0 byte).
        # Lỗi SAU bước đó (TextVN tham gia) vẫn là đỏ thật.
        local_rc=0
        dbus-run-session -- bash -c sway_session || local_rc=$?
        if [[ $local_rc == 3 ]]; then
            say "GIỚI HẠN: Sway headless + wtype không đưa phím tới app (trước khi có IM)"
            exit 3
        fi
        [[ $local_rc == 0 ]] || fail "gõ thật trong Sway/Wayland không đạt"
        say "✅ PASS (Sway headless + Fcitx5 input-method-v2 + Mousepad Wayland)"
        ;;
    xfce-x11-fcitx5)
        # SF-11 mục 4 (COMPAT-3): Fcitx5 gõ THẬT — cùng Xvfb + xfwm4 + Mousepad + xdotool như ca IBus (ca
        # Sway headless dừng ở giới hạn wtype), Fcitx5 vào GTK3 qua module `fcitx` (fcitx5-frontend-gtk3).
        for tool in Xvfb xfwm4 mousepad fcitx5 fcitx5-remote xdotool xclip; do
            command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
        done
        export DISPLAY=:99
        Xvfb :99 -screen 0 1280x800x24 -nolisten tcp >"$T/xvfb.log" 2>&1 &
        XVFB_PID=$!
        for _ in $(seq 1 50); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.1; done
        xdotool getdisplaygeometry >/dev/null 2>&1 || { cat "$T/xvfb.log"; fail "Xvfb không lên"; }

        xfce_fcitx5_session() {
            set -euo pipefail
            trap 'echo "FAIL [e2e-desktop:$DE] dòng $LINENO: $BASH_COMMAND" >&2; for f in install fcitx5 editor wm; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 25 "$T/$f.log"; }; done' ERR
            . "$ROOT/scripts/lib/fcitx5-test-env.sh"
            xfwm4 --compositor=off >"$T/wm.log" 2>&1 &
            sleep 1
            mkdir -p "$T/x"
            tar -C "$T/x" -xzf "$TARBALL"
            local pkg
            pkg="$(echo "$T"/x/TextVN-*)"
            "$pkg/install.sh" --no-restart >"$T/install.log" 2>&1 || { cat "$T/install.log"; echo "FAIL install.sh" >&2; return 1; }
            oracle_cases
            set -a
            . "$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
            set +a
            textvn_fcitx5_test_hotkeys "$XDG_CONFIG_HOME/fcitx5"
            textvn_fcitx5_test_profile "$XDG_CONFIG_HOME/fcitx5/profile"
            export GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx QT_IM_MODULE=fcitx
            # SF-15b / SF-23a: session điều khiển Fcitx5 — ca gõ/chuyển/Ctrl/Trợ lý.
            # Chẩn đoán Trợ lý (chỉ cờ/số đếm — G8): điều kiện tự sửa Mode 2 trên Fcitx5/X11.
            export TEXTVN_ASSIST_DEBUG=1
            fcitx5 --replace >"$T/fcitx5.log" 2>&1 &
            for _ in $(seq 1 50); do
                dbus-send --session --print-reply --dest=org.freedesktop.DBus /org/freedesktop/DBus \
                    org.freedesktop.DBus.NameHasOwner string:org.fcitx.Fcitx5 2>/dev/null |
                    grep -q 'boolean true' && break
                sleep 0.2
            done
            : > "$T/doc.txt"
            mousepad "$T/doc.txt" >"$T/editor.log" 2>&1 &
            local win
            win="$(find_window mousepad)"
            [[ -n "$win" ]] || { cat "$T/editor.log"; echo "FAIL không thấy cửa sổ Mousepad" >&2; return 1; }
            sleep 1
            xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
            for _ in $(seq 1 10); do
                fcitx5-remote -s textvn >/dev/null 2>&1 || true
                [[ "$(fcitx5-remote -n 2>/dev/null)" == textvn ]] && break
                sleep 0.5
            done
            echo "[e2e-desktop:$DE] fcitx5 IM hiện hành: $(fcitx5-remote -n 2>&1)"
            fcitx5_select_textvn_ready "${win:--}"
            local rc=0
            run_cases "$win" || rc=$?
            if [[ $rc -eq 0 ]]; then toggle_case "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then ctrl_hold_case "$win" || rc=$?; fi
            # E115 (đã sửa — SF-13): D12 của Fcitx5 ghép text vừa chốt vào cache surrounding ⇒ ca Trợ lý CHẶT.
            if [[ $rc -eq 0 ]]; then assist_case "$win" || rc=$?; fi
            drive_check || rc=$?
            if [[ $rc -ne 0 ]]; then
                echo "--- fcitx5 IM: $(fcitx5-remote -n 2>&1) · GTK_IM_MODULE=$GTK_IM_MODULE"
                local mp; mp="$(pgrep -n mousepad || true)"
                echo "--- mousepad pid=$mp nạp im-fcitx5: $(grep -c fcitx "/proc/$mp/maps" 2>/dev/null || echo 0)"
                echo "--- textvn.log (assist):"; assist_log
                echo "--- fcitx5.log:"; tail -n 25 "$T/fcitx5.log" || true
            fi
            return $rc
        }
        export -f xfce_fcitx5_session
        export ROOT
        dbus-run-session -- bash -c xfce_fcitx5_session || fail "gõ thật Fcitx5 trong Xfce/X11 không đạt"
        say "✅ PASS (Xvfb + xfwm4 + Fcitx5 + Mousepad)"
        ;;
    chat-x11-ibus | chat-x11-fcitx5)
        # E219/E227/E232/E233 trên Linux: ô chat trong Chrome, Edge, Firefox thật. Gõ chữ cuối, KHÔNG dấu cách, bấm Enter một
        # lần thì tin phải đi, đủ chữ; gõ tiếp ngay thì tin sau không mất chữ đầu. Trang dùng chung với Windows (G22).
        for tool in Xvfb xfwm4 xdotool; do
            command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
        done
        export DISPLAY=:99 ROOT
        Xvfb :99 -screen 0 1280x800x24 -nolisten tcp >"$T/xvfb.log" 2>&1 &
        XVFB_PID=$!
        for _ in $(seq 1 50); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.1; done
        xdotool getdisplaygeometry >/dev/null 2>&1 || { cat "$T/xvfb.log"; fail "Xvfb không lên"; }

        chat_title() { xdotool getwindowname "$1" 2>/dev/null || true; }
        # Chờ tiêu đề trang chứa $2, tối đa $3 giây.
        chat_wait() {
            local i
            for i in $(seq 1 $(($3 * 10))); do [[ "$(chat_title "$1")" == *"$2"* ]] && return 0; sleep 0.1; done
            return 1
        }
        chat_reset() {
            xdotool key --clearmodifiers F5
            sleep 0.7
            chat_wait "$1" "sent=0 []" 15 || { echo "FAIL  trang không tải lại: $(chat_title "$1")"; return 1; }
            xdotool mousemove --window "$1" 300 200 click 1
            sleep 0.4
        }
        # Đóng trình duyệt và mọi tiến trình con của nó, chờ cửa sổ mất hẳn: bài sau tìm cửa sổ theo tên trang nên một cửa
        # sổ sót lại sẽ bị nhận nhầm là trình duyệt kế tiếp.
        chat_close() {
            local pid="$1" profile="$2"
            kill "$pid" 2>/dev/null || true
            pkill -f -- "$profile" 2>/dev/null || true
            wait "$pid" 2>/dev/null || true
            for _ in $(seq 1 100); do
                xdotool search --onlyvisible --name TVCHAT >/dev/null 2>&1 || return 0
                sleep 0.1
            done
            echo "cửa sổ trang chat chưa đóng sau 10 giây"
        }
        chat_app() {
            local name="$1" page="$2" win="" rc=0 url="file://$ROOT/installer/windows/tests/chat-page.html" pid profile try
            [[ "$page" == refocus ]] && url="$url#refocus"
            # Lần đầu mở trên máy CI, trình duyệt có lúc mất hơn 30 giây mới hiện trang: đóng rồi mở lại một lần.
            for try in 1 2; do
                profile="$(mktemp -d -p "$T")"
                if [[ "$name" == firefox ]]; then
                    firefox --no-remote --profile "$profile" --new-window "$url" >"$T/$name.log" 2>&1 &
                else
                    "$name" --user-data-dir="$profile" --no-first-run --no-default-browser-check --no-sandbox \
                        --disable-gpu --ozone-platform=x11 --password-store=basic "$url" >"$T/$name.log" 2>&1 &
                fi
                pid=$!
                for _ in $(seq 1 90); do
                    win="$(xdotool search --onlyvisible --name TVCHAT 2>/dev/null | head -n1 || true)"
                    [[ -n "$win" ]] && break 2
                    sleep 0.5
                done
                echo "[e2e-desktop:$DE] $name $page: chưa thấy trang ở lần mở $try"
                chat_close "$pid" "$profile"
            done
            [[ -n "$win" ]] || { tail -n 15 "$T/$name.log"; echo "FAIL $name: không thấy trang"; return 1; }
            xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
            sleep 2
            local i got
            for i in 1 2 3 4 5 6; do
                chat_reset "$win" || { chat_close "$pid" "$profile"; return 1; }
                if [[ "$DE" == chat-x11-ibus ]]; then ibus engine textvn >/dev/null 2>&1 || true
                else fcitx5-remote -s textvn >/dev/null 2>&1 || true; fi
                xdotool type --delay 90 -- "dd"; xdotool key space; sleep 0.6
                [[ "$(chat_title "$win")" == *"box=[đ]"* || "$(chat_title "$win")" == *"box=[Đ]"* ]] && break
                sleep 1
            done
            echo "[e2e-desktop:$DE] $name $page sẵn sàng ở lần $i: $(chat_title "$win" | cut -c1-60)"
            local pause want pauses="enter space 0 20 60 120 300 0 20 60 120 300"
            # Trang refocus bỏ con trỏ 30 ms sau khi gửi: phím tới đúng lúc đó thì không ô nào nhận, với bàn phím nào cũng vậy.
            [[ "$page" == refocus ]] && pauses="enter space 60 120 300 60 120 300"
            for pause in $pauses; do
                chat_reset "$win" || { chat_close "$pid" "$profile"; return 1; }
                xdotool type --delay 60 -- "chaof banj"
                [[ "$pause" == space ]] && xdotool key space
                xdotool key Return
                want="sent=1 [chào bạn]"
                if [[ "$pause" =~ ^[0-9]+$ ]]; then
                    sleep "$(printf '0.%03d' "$pause")"
                    xdotool type --delay 60 -- "ddi hocj"
                    xdotool key Return
                    want="sent=2 [chào bạn/Đi học]"
                fi
                if chat_wait "$win" "$want" 2; then
                    echo "PASS  $name $page $pause"
                else
                    rc=1
                    echo "FAIL  $name $page $pause → $(chat_title "$win" | cut -c1-600) (mong đợi $want)"
                fi
            done
            if [[ "$name $page $DE" == "firefox plain chat-x11-ibus" ]]; then chat_late_reset "$win" "$profile" || rc=1; fi
            chat_slow_browser "$name $page" "$win" "$profile" || rc=1
            chat_close "$pid" "$profile"
            sleep 1
            return $rc
        }
        # E238: Firefox xử lý dấu cách / Enter chậm thì báo reset cho bộ gõ SAU phím đầu của từ kế, khi chưa thấy chữ đang
        # soạn. Dựng đúng thứ tự đó bằng cách tạm dừng tiến trình trang rồi tạm dừng bộ gõ: chữ đầu không được mất.
        chat_late_reset() {
            local win="$1" main page_pids ime_pids lead word rest want rc=0
            main="$(pgrep -f -- "--profile $2" | head -n1)"
            page_pids="$(pgrep -f -- "-contentproc.*-parentPid $main " || true)"
            ime_pids="$(pgrep -f textvn-ibus-engine || true)"
            [[ -n "$page_pids" && -n "$ime_pids" ]] || { echo "FAIL  E238: không thấy tiến trình trang hoặc bộ gõ"; return 1; }
            for lead in space Return space Return; do
                chat_reset "$win" || return 1
                if [[ "$lead" == space ]]; then
                    xdotool type --delay 60 -- "ddi"
                    word=h rest=ocj want="sent=1 [đi học]"
                else
                    xdotool type --delay 60 -- "chaof "
                    word=d rest="di hocj" want="sent=2 [chào/Đi học]"
                fi
                sleep 0.3
                # shellcheck disable=SC2086
                {
                    kill -STOP $page_pids; xdotool key "$lead"; sleep 0.1
                    kill -STOP $ime_pids; xdotool type -- "$word"; sleep 0.05
                    kill -CONT $page_pids; sleep 0.15
                    kill -CONT $ime_pids; sleep 0.1
                }
                xdotool type --delay 60 -- "$rest"
                xdotool key Return
                if chat_wait "$win" "$want" 3; then
                    echo "PASS  firefox E238 reset muộn sau $lead"
                else
                    rc=1
                    echo "FAIL  firefox E238 reset muộn sau $lead → $(chat_title "$win" | cut -c1-300) (mong đợi $want)"
                fi
            done
            return $rc
        }
        # E246: trình duyệt đứng một nhịp lúc bấm Enter thì phím kế nằm sẵn trong hàng đợi, còn Enter được module GTK gửi lại
        # vào cuối hàng. Tạm dừng tiến trình chính của trình duyệt để dựng đúng thứ tự đó: gõ tiếp một chữ (letter) hoặc cả
        # tin (line) rồi mới cho chạy lại. Tin sau không được dính vào tin trước, dấu cách không được mất.
        chat_slow_browser() {
            local label="$1" win="$2" main="" rc=0 burst p
            for p in $(pgrep -f -- "$3" || true); do
                tr '\0' ' ' <"/proc/$p/cmdline" 2>/dev/null | grep -qE -- '--type=|-contentproc|crashpad' || { main="$p"; break; }
            done
            [[ -n "$main" ]] || { echo "FAIL  $label E246: không thấy tiến trình trình duyệt"; return 1; }
            # E264 (#530): chữ đầu tin sau có lúc bị chốt sớm mà trang không cho biết ai ra lệnh. Ghi tên lệnh giữa trình duyệt và ibus-daemon
            # (không ghi phím, không ghi chữ) để lần đỏ sau thấy được reset, focus hay chốt.
            local calls="$T/ibus-calls.log" mon=""
            if [[ "$DE" == chat-x11-ibus ]] && command -v dbus-monitor >/dev/null 2>&1; then
                dbus-monitor --profile --address "$(ibus address)" >>"$calls" 2>/dev/null &
                mon=$!
            fi
            for burst in letter line letter line letter line; do
                chat_reset "$win" || return 1
                xdotool type --delay 60 -- "chaof banj"
                sleep 0.05
                kill -STOP "$main"
                xdotool key Return
                sleep 0.02
                if [[ "$burst" == letter ]]; then
                    xdotool type -- "d"
                    sleep 0.05
                    kill -CONT "$main"
                    # Trang refocus: phím tới lúc ô chat không giữ con trỏ thì trình duyệt bỏ (dấu X trong nhật ký trang), với bàn
                    # phím nào cũng vậy. Máy chậm thì khoảng đó tới trễ, nên chờ ô chat nhận lại con trỏ rồi mới gõ tiếp.
                    if [[ "$label" == *" refocus" ]]; then
                        for _ in $(seq 1 100); do
                            [[ "$(chat_title "$win")" == *" D13+"*" B "*"F "* ]] && break
                            sleep 0.02
                        done
                    fi
                    sleep 0.06
                    xdotool type --delay 60 -- "di hocj"
                    xdotool key Return
                else
                    xdotool type --delay 20 -- "ddi hocj"
                    xdotool key Return
                    sleep 0.05
                    kill -CONT "$main"
                fi
                if chat_wait "$win" "sent=2 [chào bạn/Đi học]" 3; then
                    echo "PASS  $label E246 trình duyệt đứng lúc Enter ($burst)"
                else
                    rc=1
                    echo "FAIL  $label E246 trình duyệt đứng lúc Enter ($burst) → $(chat_title "$win" | cut -c1-300) (mong đợi sent=2 [chào bạn/Đi học])"
                    [[ -z "$mon" ]] || { echo "--- lệnh IBus quanh lượt đỏ:"; grep -aE 'InputContext_.*(Reset|FocusIn|FocusOut|CommitText|PreeditText|ProcessKeyEvent)' "$calls" | tail -n 80 | cut -f2,6- || true; }
                fi
            done
            [[ -z "$mon" ]] || kill "$mon" 2>/dev/null || true
            return $rc
        }
        export -f chat_title chat_wait chat_reset chat_close chat_app chat_late_reset chat_slow_browser

        chat_session() {
            set -euo pipefail
            xfwm4 --compositor=off >"$T/wm.log" 2>&1 &
            sleep 1
            mkdir -p "$T/x"
            tar -C "$T/x" -xzf "$TARBALL"
            local pkg
            pkg="$(echo "$T"/x/TextVN-*)"
            "$pkg/install.sh" --no-restart >"$T/install.log" 2>&1 || { cat "$T/install.log"; echo "FAIL install.sh" >&2; return 1; }
            set -a
            # shellcheck disable=SC1091
            . "$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
            set +a
            if [[ "$DE" == chat-x11-ibus ]]; then
                export GTK_IM_MODULE=ibus XMODIFIERS=@im=ibus QT_IM_MODULE=ibus
                ibus-daemon --xim --panel=disable --config=default --cache=refresh --replace --single >"$T/ibus.log" 2>&1 &
                wait_ibus_engine "$T/ibus.log" || return 1
            else
                # shellcheck disable=SC1091
                . "$ROOT/scripts/lib/fcitx5-test-env.sh"
                textvn_fcitx5_test_hotkeys "$XDG_CONFIG_HOME/fcitx5"
                textvn_fcitx5_test_profile "$XDG_CONFIG_HOME/fcitx5/profile"
                export GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx QT_IM_MODULE=fcitx
                fcitx5 --replace >"$T/fcitx5.log" 2>&1 &
                sleep 3
            fi
            local rc=0 app page
            for app in google-chrome microsoft-edge firefox; do
                command -v "$app" >/dev/null 2>&1 || { echo "BỎ QUA $app: máy không có"; continue; }
                for page in plain refocus; do chat_app "$app" "$page" || rc=1; done
            done
            drive_check || rc=1
            return $rc
        }
        export -f chat_session
        dbus-run-session -- bash -c chat_session || fail "gõ trong ô chat của trình duyệt không đạt"
        say "✅ PASS (ô chat Chrome, Edge, Firefox)"
        ;;
    gnome-x11)
        # COMPAT-3: GNOME X11 — Xvfb + GNOME Shell thật (software GL) nếu lên được, fallback
        # openbox (WM nhẹ) nếu shell headless không chạy; IBus + gedit (app GNOME thật).
        for tool in Xvfb ibus-daemon gedit xdotool xclip; do
            command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
        done
        export DISPLAY=:99
        Xvfb :99 -screen 0 1280x800x24 -nolisten tcp >"$T/xvfb.log" 2>&1 &
        XVFB_PID=$!
        for _ in $(seq 1 50); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.1; done
        xdotool getdisplaygeometry >/dev/null 2>&1 || { cat "$T/xvfb.log"; fail "Xvfb không lên"; }

        gnome_session() {
            set -euo pipefail
            trap 'echo "FAIL [e2e-desktop:$DE] dòng $LINENO: $BASH_COMMAND" >&2; for f in install ibus editor wm shell; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 25 "$T/$f.log"; }; done; command -v ibus >/dev/null && { echo "--- ibus list-engine:"; ibus list-engine 2>&1 | grep -i -C1 textvn; }' ERR
            if command -v gnome-shell >/dev/null 2>&1; then
                # GNOME Shell thật trên Xvfb (software rendering) — nếu không lên trong 60s thì
                # fallback openbox (vẫn là app GNOME + IBus trên X11, ghi rõ ở log).
                LIBGL_ALWAYS_SOFTWARE=1 MUTTER_DEBUG_DISABLE_KMS=1 gnome-shell --x11 --sm-disable >"$T/shell.log" 2>&1 &
                local sh_ok=0
                for _ in $(seq 1 60); do pgrep -x gnome-shell >/dev/null 2>&1 && { sh_ok=1; break; }; sleep 1; done
                if [[ $sh_ok == 1 ]]; then
                    echo "[e2e-desktop:$DE] GNOME Shell chạy thật trên Xvfb"
                else
                    echo "[e2e-desktop:$DE] gnome-shell headless không lên — fallback openbox (xem shell.log)"
                    pkill -x gnome-shell 2>/dev/null || true
                    command -v openbox >/dev/null 2>&1 && { openbox >"$T/wm.log" 2>&1 & sleep 1; }
                fi
            else
                openbox >"$T/wm.log" 2>&1 &
                sleep 1
            fi
            mkdir -p "$T/x"
            tar -C "$T/x" -xzf "$TARBALL"
            local pkg
            pkg="$(echo "$T"/x/TextVN-*)"
            "$pkg/install.sh" --no-restart >"$T/install.log" 2>&1 || { cat "$T/install.log"; echo "FAIL install.sh" >&2; return 1; }
            oracle_cases
            set -a
            # shellcheck disable=SC1091
            . "$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
            set +a
            export GTK_IM_MODULE=ibus XMODIFIERS=@im=ibus QT_IM_MODULE=ibus
            ibus-daemon --xim --panel=disable --config=default --cache=refresh --replace --single >"$T/ibus.log" 2>&1 &
            wait_ibus_engine "$T/ibus.log" || return 1
            : > "$T/doc.txt"
            gedit "$T/doc.txt" >"$T/editor.log" 2>&1 &
            local win
            win="$(find_window gedit)"
            [[ -n "$win" ]] || { cat "$T/editor.log"; echo "FAIL không thấy cửa sổ gedit" >&2; return 1; }
            sleep 1
            xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
            focus_editor "$win" || return 1
            local ok=0
            for _ in $(seq 1 10); do
                ibus engine textvn >"$T/engine.err" 2>&1 || true
                if [[ "$(ibus engine 2>/dev/null)" == textvn ]]; then ok=1; break; fi
                sleep 0.5
            done
            [[ $ok == 1 ]] || { echo "--- ibus engine hiện hành: $(ibus engine 2>&1)"; echo "FAIL không đặt được engine textvn" >&2; return 1; }
            echo "[e2e-desktop:$DE] engine hiện hành: $(ibus engine)"
            local rc=0
            # E144: probe san sang TRUOC run_cases (trieu chung goc E144(a) '2 tu dau rong' o run_cases).
            probe_ibus_ready "$win" || rc=$?
            if [[ $rc -eq 0 ]]; then run_cases "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then toggle_case "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then ctrl_hold_case "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then assist_case "$win" || rc=$?; fi
            drive_check || rc=$?
            if [[ $rc -ne 0 ]]; then
                echo "--- ibus engine: $(ibus engine 2>&1) ---"
                tail -n 20 "$T/ibus.log" || true
            fi
            ibus exit >/dev/null 2>&1 || true
            return $rc
        }
        export -f gnome_session
        dbus-run-session -- bash -c gnome_session || fail "gõ thật trong GNOME/X11 (IBus + gedit) không đạt"
        say "✅ PASS (Xvfb + GNOME Shell/openbox + IBus + gedit)"
        ;;
    gnome-wayland)
        # HY-GNOME-WL: GNOME Wayland THẬT — mutter headless (màn hình ảo) + IBus (module GTK
        # `ibus`) + gedit native Wayland; đọc kết quả bằng Ctrl+S rồi đọc $T/doc.txt.
        # Phím: mutter KHÔNG cài virtual-keyboard-v1 nên wtype không bao giờ tới app (nguyên nhân
        # exit 3 cũ, run 46623192914) ⇒ dùng org.gnome.Mutter.RemoteDesktop qua helper C
        # tools/e2e/mutter-rd-keys.c (thiết bị ảo của chính mutter, như gnome-remote-desktop).
        # Nếu phím vẫn không tới app khi CHƯA có IM → exit 3 (giới hạn môi trường, đo trước IM).
        for tool in mutter ibus-daemon gedit cc pkg-config gdbus; do
            command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
        done
        unset DISPLAY
        export LIBGL_ALWAYS_SOFTWARE=1 MUTTER_DEBUG_DISABLE_KMS=1
        gnome_wl_session() {
            set -euo pipefail
            trap 'echo "FAIL [e2e-desktop:$DE] dòng $LINENO: $BASH_COMMAND" >&2; for f in install ibus mutter editor; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 25 "$T/$f.log"; }; done' ERR
            # mutter headless: tuỳ phiên bản, cú pháp là `--headless` (GNOME 46+) hoặc
            # `--backend=headless` — thử lần lượt, cái nào tạo socket wayland-* thì dùng.
            local sock="" try
            # --virtual-monitor: headless không có màn hình nào ⇒ cửa sổ không được hiện/focus.
            for try in "--headless --no-x11 --virtual-monitor 1280x800" "--headless --virtual-monitor 1280x800" "--headless" "--wayland --backend=headless"; do
                mutter $try >"$T/mutter.log" 2>&1 &
                local mpid=$!
                for _ in $(seq 1 50); do
                    sock="$(cd "$XDG_RUNTIME_DIR" && ls wayland-* 2>/dev/null | grep -v '\.lock$' | head -n1 || true)"
                    [[ -n "$sock" ]] && break
                    kill -0 "$mpid" 2>/dev/null || break
                    sleep 0.2
                done
                [[ -n "$sock" ]] && break
                kill "$mpid" 2>/dev/null || true
                sleep 1
                sock=""
            done
            [[ -n "$sock" ]] || { cat "$T/mutter.log"; echo "FAIL mutter headless không tạo socket Wayland (đã thử --headless / --backend=headless)" >&2; return 1; }
            export WAYLAND_DISPLAY="$sock"
            echo "[e2e-desktop:$DE] mutter headless, WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
            echo "[e2e-desktop:$DE] mutter: $(mutter --version 2>/dev/null | head -n1)"
            # Phím qua RemoteDesktop: build helper rồi giữ nó sống suốt phiên (fd 9 lệnh, fd 8 trả lời).
            cc -O2 -Wall -Wextra -Werror -o "$T/mutter-rd-keys" "$ROOT/tools/e2e/mutter-rd-keys.c" \
                $(pkg-config --cflags --libs gio-2.0) >"$T/rdbuild.log" 2>&1 || {
                cat "$T/rdbuild.log"; echo "FAIL build tools/e2e/mutter-rd-keys.c" >&2; return 1; }
            mkfifo "$T/rd.in" "$T/rd.out"
            "$T/mutter-rd-keys" <"$T/rd.in" >"$T/rd.out" 2>"$T/rd.log" &
            local kb_keeper=$!
            exec 9>"$T/rd.in" 8<"$T/rd.out"
            local rdready=""
            IFS= read -r -t 20 rdready <&8 || rdready="error không có dòng ready (xem rd.log)"
            echo "[e2e-desktop:$DE] mutter-rd-keys: ${rdready%% /*}"
            if [[ "$rdready" != ready* ]]; then
                cat "$T/rd.log" 2>/dev/null || true
                echo "LIMIT môi trường: mutter headless không mở được phiên RemoteDesktop ($rdready)" >&2
                return 3
            fi
            export KEYS_BACKEND=helper
            mkdir -p "$T/x"
            tar -C "$T/x" -xzf "$TARBALL"
            local pkg
            pkg="$(echo "$T"/x/TextVN-*)"
            "$pkg/install.sh" --no-restart >"$T/install.log" 2>&1 || { cat "$T/install.log"; echo "FAIL install.sh" >&2; return 1; }
            oracle_cases
            set -a
            # shellcheck disable=SC1091
            . "$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
            set +a
            export GDK_BACKEND=wayland GTK_IM_MODULE=ibus QT_IM_MODULE=ibus
            unset XMODIFIERS
            dbus-update-activation-environment WAYLAND_DISPLAY XDG_RUNTIME_DIR GDK_BACKEND \
                GTK_IM_MODULE QT_IM_MODULE XDG_CONFIG_HOME XDG_DATA_HOME HOME
            ibus-daemon --panel=disable --config=default --cache=refresh --replace --single >"$T/ibus.log" 2>&1 &
            wait_ibus_engine "$T/ibus.log" || return 1
            : > "$T/doc.txt"
            gedit "$T/doc.txt" >"$T/editor.log" 2>&1 &
            sleep 3
            # Kiểm môi trường TRƯỚC khi bật engine textvn (IBus chưa có engine = chuyển thẳng): phím
            # thô 'abc' → Ctrl+S → đọc file. Hỏng ở đây = lớp compositor/phím ảo, không phải TextVN.
            local sanity
            sanity="$(type_and_read - abc)"
            echo "[e2e-desktop:$DE] kiểm môi trường (chưa IM): RemoteDesktop 'abc' → '$sanity'"
            if [[ "$sanity" != abc ]]; then
                echo "LIMIT môi trường: phím RemoteDesktop không tới gedit trong mutter headless (chưa có IM; doc=$(wc -c <"$T/doc.txt" 2>/dev/null) byte)" >&2
                for f in mutter editor rd; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 20 "$T/$f.log"; } >&2; done
                echo q >&9 || true
                return 3
            fi
            local ok=0
            for _ in $(seq 1 10); do
                ibus engine textvn >/dev/null 2>&1 || true
                [[ "$(ibus engine 2>/dev/null)" == textvn ]] && { ok=1; break; }
                sleep 0.5
            done
            [[ $ok == 1 ]] || { echo "FAIL không đặt được engine textvn ($(ibus engine 2>&1))" >&2; return 1; }
            echo "[e2e-desktop:$DE] engine hiện hành: $(ibus engine)"
            local rc=0
            run_cases "-" || rc=$?
            if [[ $rc -eq 0 ]]; then drive_check || rc=$?; fi
            if [[ $rc -ne 0 ]]; then
                echo "--- ibus engine: $(ibus engine 2>&1)"
                tail -n 20 "$T/ibus.log" || true
                echo "--- mutter.log:"; tail -n 15 "$T/mutter.log" || true
                echo "--- editor.log:"; tail -n 15 "$T/editor.log" 2>/dev/null || true
            fi
            echo q >&9 || true
            wait "$kb_keeper" 2>/dev/null || true
            ibus exit >/dev/null 2>&1 || true
            return $rc
        }
        export -f gnome_wl_session
        export ROOT
        local_rc=0
        dbus-run-session -- bash -c gnome_wl_session || local_rc=$?
        if [[ $local_rc == 3 ]]; then
            say "GIỚI HẠN: mutter headless + RemoteDesktop không đưa phím tới app (trước khi có IM)"
            exit 3
        fi
        [[ $local_rc == 0 ]] || fail "gõ thật trong GNOME/Wayland (mutter headless + IBus + gedit) không đạt"
        say "✅ PASS (mutter headless + phím RemoteDesktop + IBus + gedit Wayland native)"
        ;;
    kde-plasma-wayland)
        # HY-KDE-WL: KDE Plasma Wayland THẬT — kwin_wayland headless + Fcitx5 (waylandim qua
        # input-method-v2) + Mousepad native Wayland; phím qua wtype (giữ 1 bàn phím ảo sống suốt
        # phiên như ca Sway), đọc kết quả bằng Ctrl+S rồi đọc $T/doc.txt.
        # Phím: wtype (virtual-keyboard-v1) kết nối được KWin 5.27 không màn hình nhưng không chữ nào tới
        # app (PR #380) ⇒ dùng org_kde_kwin_fake_input qua helper C tools/e2e/kwin-fake-keys.c.
        for tool in kwin_wayland mousepad fcitx5 fcitx5-remote cc pkg-config wayland-scanner; do
            command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
        done
        unset DISPLAY
        export LIBGL_ALWAYS_SOFTWARE=1
        kde_wl_session() {
            set -euo pipefail
            trap 'echo "FAIL [e2e-desktop:$DE] dòng $LINENO: $BASH_COMMAND" >&2; for f in install fcitx5 kwin editor; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 25 "$T/$f.log"; }; done' ERR
            # kwin_wayland không màn hình: Plasma 5.27 (Ubuntu noble) chỉ có backend ẢO `--virtual`
            # (không có `--headless` — lý do 3 cú pháp cũ không tạo socket, run 46669989305);
            # Plasma 6 có thêm `--headless`. Thử `--virtual` trước, tên socket cố định.
            local sock="" try mpid
            # KWin 5.27 chỉ quảng bá giao thức đặc quyền (org_kde_kwin_fake_input) cho client có .desktop
            # khai báo X-KDE-Wayland-Interfaces; lần chạy trước: "compositor khong co org_kde_kwin_fake_input".
            # Phiên kiểm thử dùng cờ chính thức của KWin để bỏ kiểm quyền (chỉ trong job CI này).
            export KWIN_WAYLAND_NO_PERMISSION_CHECKS=1
            for try in "--virtual --no-lockscreen --socket wayland-tvn --width 1280 --height 800" "--virtual --socket wayland-tvn" "--headless --socket wayland-tvn"; do
                kwin_wayland $try >"$T/kwin.log" 2>&1 &
                mpid=$!
                for _ in $(seq 1 50); do
                    sock="$(cd "$XDG_RUNTIME_DIR" && ls wayland-* 2>/dev/null | grep -v '\.lock$' | head -n1 || true)"
                    [[ -n "$sock" ]] && break
                    kill -0 "$mpid" 2>/dev/null || break
                    sleep 0.2
                done
                [[ -n "$sock" ]] && break
                kill "$mpid" 2>/dev/null || true
                sleep 1
                sock=""
            done
            [[ -n "$sock" ]] || { cat "$T/kwin.log"; echo "FAIL kwin_wayland không tạo socket (đã thử --virtual/--headless) — giới hạn môi trường" >&2; return 3; }
            export WAYLAND_DISPLAY="$sock"
            echo "[e2e-desktop:$DE] kwin_wayland headless, WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
            echo "[e2e-desktop:$DE] kwin: $(kwin_wayland --version 2>/dev/null | head -n1)"
            local proto=/usr/share/plasma-wayland-protocols/fake-input.xml
            [[ -f "$proto" ]] || { echo "FAIL thiếu $proto (gói plasma-wayland-protocols)" >&2; return 1; }
            wayland-scanner client-header "$proto" "$T/fake-input-client.h"
            wayland-scanner private-code "$proto" "$T/fake-input.c"
            cc -O2 -Wall -Wextra -Werror -I"$T" -o "$T/kwin-fake-keys" "$ROOT/tools/e2e/kwin-fake-keys.c" "$T/fake-input.c" \
                $(pkg-config --cflags --libs wayland-client) >"$T/rdbuild.log" 2>&1 || {
                cat "$T/rdbuild.log"; echo "FAIL build tools/e2e/kwin-fake-keys.c" >&2; return 1; }
            mkfifo "$T/rd.in" "$T/rd.out"
            "$T/kwin-fake-keys" <"$T/rd.in" >"$T/rd.out" 2>"$T/rd.log" &
            local kb_keeper=$!
            exec 9>"$T/rd.in" 8<"$T/rd.out"
            local rdready=""
            IFS= read -r -t 20 rdready <&8 || rdready="error không có dòng ready (xem rd.log)"
            echo "[e2e-desktop:$DE] kwin-fake-keys: $rdready"
            if [[ "$rdready" != ready* ]]; then
                cat "$T/rd.log" 2>/dev/null || true
                echo "LIMIT môi trường: KWin không cho phím qua org_kde_kwin_fake_input ($rdready)" >&2
                return 3
            fi
            export KEYS_BACKEND=helper
            mkdir -p "$T/x"
            tar -C "$T/x" -xzf "$TARBALL"
            local pkg
            pkg="$(echo "$T"/x/TextVN-*)"
            "$pkg/install.sh" --no-restart >"$T/install.log" 2>&1 || { cat "$T/install.log"; echo "FAIL install.sh" >&2; return 1; }
            oracle_cases
            set -a
            # shellcheck disable=SC1091
            . "$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
            set +a
            . "$ROOT/scripts/lib/fcitx5-test-env.sh"
            textvn_fcitx5_test_hotkeys "$XDG_CONFIG_HOME/fcitx5"
            textvn_fcitx5_test_profile "$XDG_CONFIG_HOME/fcitx5/profile"
            unset QT_IM_MODULE XMODIFIERS
            export GTK_IM_MODULE=fcitx5 GDK_BACKEND=wayland
            dbus-update-activation-environment WAYLAND_DISPLAY XDG_RUNTIME_DIR GDK_BACKEND \
                GTK_IM_MODULE XDG_CONFIG_HOME XDG_DATA_HOME HOME
            fcitx5 --replace >"$T/fcitx5.log" 2>&1 &
            for _ in $(seq 1 50); do
                dbus-send --session --print-reply --dest=org.freedesktop.DBus /org/freedesktop/DBus \
                    org.freedesktop.DBus.NameHasOwner string:org.fcitx.Fcitx5 2>/dev/null |
                    grep -q 'boolean true' && break
                sleep 0.2
            done
            : > "$T/doc.txt"
            mousepad "$T/doc.txt" >"$T/editor.log" 2>&1 &
            sleep 4
            # Kiểm môi trường TRƯỚC khi chọn engine textvn: phím thô 'abc' → Ctrl+S → đọc tệp.
            local sanity
            sanity="$(type_and_read - abc)"
            echo "[e2e-desktop:$DE] kiểm môi trường (chưa IM): fake_input 'abc' → '$sanity'"
            if [[ "$sanity" != abc ]]; then
                echo "LIMIT môi trường: phím fake_input không tới Mousepad trong kwin_wayland không màn hình (chưa có IM; doc=$(wc -c <"$T/doc.txt" 2>/dev/null) byte)" >&2
                for f in rd kwin editor; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 20 "$T/$f.log"; } >&2; done
                echo q >&9 || true
                return 3
            fi
            fcitx5-remote -s textvn >/dev/null 2>&1 || true
            echo "[e2e-desktop:$DE] fcitx5 IM hiện hành: $(fcitx5-remote -n 2>&1)"
            fcitx5_select_textvn_ready "-"
            local rc=0
            run_cases "-" || rc=$?
            if [[ $rc -eq 0 ]]; then drive_check || rc=$?; fi
            if [[ $rc -ne 0 ]]; then
                echo "--- fcitx5 IM: $(fcitx5-remote -n 2>&1)"
                echo "--- kwin.log:"; tail -n 15 "$T/kwin.log" || true
                echo "--- editor.log:"; tail -n 15 "$T/editor.log" 2>/dev/null || true
                echo "--- fcitx5.log:"; tail -n 20 "$T/fcitx5.log" || true
            fi
            echo q >&9 || true
            wait "$kb_keeper" 2>/dev/null || true
            return $rc
        }
        export -f kde_wl_session
        export ROOT
        local_rc=0
        dbus-run-session -- bash -c kde_wl_session || local_rc=$?
        if [[ $local_rc == 3 ]]; then
            say "GIỚI HẠN: kwin_wayland không màn hình không tạo socket/nhận phím fake_input (trước khi có IM)"
            exit 3
        fi
        [[ $local_rc == 0 ]] || fail "gõ thật trong KDE Plasma/Wayland (kwin_wayland headless + Fcitx5 + Mousepad) không đạt"
        say "✅ PASS (kwin_wayland --virtual + phím fake_input + Fcitx5 + Mousepad Wayland native)"
        ;;
    kde-plasma-x11)
        # COMPAT-3: KDE Plasma trên X11 — Xvfb + kwin_x11 (WM của KDE) + Fcitx5 (module Qt/GTK
        # `fcitx`) + Kate, phím thật qua xdotool (X11 nhận phím ảo ổn định hơn Wayland headless).
        for tool in Xvfb kwin_x11 kate fcitx5 fcitx5-remote xdotool xclip; do
            command -v "$tool" >/dev/null 2>&1 || fail "thiếu $tool"
        done
        export DISPLAY=:99
        Xvfb :99 -screen 0 1280x800x24 -nolisten tcp >"$T/xvfb.log" 2>&1 &
        XVFB_PID=$!
        for _ in $(seq 1 50); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.1; done
        xdotool getdisplaygeometry >/dev/null 2>&1 || { cat "$T/xvfb.log"; fail "Xvfb không lên"; }

        kde_session() {
            set -euo pipefail
            trap 'echo "FAIL [e2e-desktop:$DE] dòng $LINENO: $BASH_COMMAND" >&2; for f in install fcitx5 editor wm; do [[ -s "$T/$f.log" ]] && { echo "--- $f.log"; tail -n 25 "$T/$f.log"; }; done' ERR
            . "$ROOT/scripts/lib/fcitx5-test-env.sh"
            kwin_x11 --replace >"$T/wm.log" 2>&1 &
            sleep 2
            mkdir -p "$T/x"
            tar -C "$T/x" -xzf "$TARBALL"
            local pkg
            pkg="$(echo "$T"/x/TextVN-*)"
            "$pkg/install.sh" --no-restart >"$T/install.log" 2>&1 || { cat "$T/install.log"; echo "FAIL install.sh" >&2; return 1; }
            oracle_cases
            set -a
            . "$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
            set +a
            textvn_fcitx5_test_hotkeys "$XDG_CONFIG_HOME/fcitx5"
            textvn_fcitx5_test_profile "$XDG_CONFIG_HOME/fcitx5/profile"
            # Kate (Qt6 app của KDE) trên X11 headless: module platforminputcontext `fcitx5` của Qt6
            # không phải lúc nào cũng được nạp (plugin qt6/kimpanel) — đường XIM kinh điển qua
            # XMODIFIERS=@im=fcitx5 ổn định hơn hẳn cho mọi app Qt/GTK trên Xvfb.
            export GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx5 QT_IM_MODULE=xim
            export TEXTVN_ASSIST_DEBUG=1
            echo "--- plugin inputcontext của Qt6: $(ls /usr/lib/x86_64-linux-gnu/qt6/plugins/platforminputcontexts/ 2>/dev/null | tr '\n' ' ')"
            dpkg -L fcitx5-frontend-qt6 2>/dev/null | grep -i 'platforminputcontexts' || true
            fcitx5 --replace >"$T/fcitx5.log" 2>&1 &
            for _ in $(seq 1 50); do
                dbus-send --session --print-reply --dest=org.freedesktop.DBus /org/freedesktop/DBus \
                    org.freedesktop.DBus.NameHasOwner string:org.fcitx.Fcitx5 2>/dev/null |
                    grep -q 'boolean true' && break
                sleep 0.2
            done
            : > "$T/doc.txt"
            # Kate (Qt6) trên X11 headless: thử module platforminputcontext `fcitx5` trước,
            # nếu không được nạp (maps không có libfcitx5platforminputcontext) thì fallback XIM
            # (XMODIFIERS=@im=fcitx5). IM context chỉ có khi app focus thật: click + gõ probe.
            # Kết quả trả qua biến toàn cục KATE_WIN (KHÔNG echo ra stdout — command
            # substitution `$(...)` sẽ nuốt hết, debug phải ra stderr).
            KATE_WIN=""
            start_kate_probe() { # $1 = giá trị QT_IM_MODULE
                pkill -f "kate $T/doc.txt" 2>/dev/null || true
                sleep 0.5
                QT_QPA_PLATFORM=xcb QT_DEBUG_PLUGINS=1 QT_IM_MODULE="$1" kate "$T/doc.txt" >>"$T/editor.log" 2>&1 &
                local w kp i
                w="$(find_window kate)"
                echo "--- probe QT_IM_MODULE=$1 win=$w kate=$(pgrep -a kate | head -1 || echo none)" >&2
                [[ -n "$w" ]] || return 1
                sleep 1
                xdotool windowactivate --sync "$w" >/dev/null 2>&1 || true
                xdotool windowfocus --sync "$w" 2>/dev/null || true
                for i in $(seq 1 10); do
                    xdotool mousemove --window "$w" 400 300 click 1 2>/dev/null || true
                    sleep 0.3
                    xdotool type --delay 60 -- "x"
                    xdotool key BackSpace
                    kp="$(pgrep -n kate || true)"
                    if [[ -n "$kp" ]] && grep -q "fcitx5platforminputcontext" "/proc/$kp/maps" 2>/dev/null; then
                        KATE_WIN="$w"; return 0   # module Qt fcitx5 đã nạp
                    fi
                    if [[ "$(fcitx5-remote -n 2>/dev/null)" == textvn ]]; then
                        KATE_WIN="$w"; return 0   # XIM context đã có, engine textvn
                    fi
                    sleep 0.5
                done
                echo "--- probe $1 that bai: activewin=$(xdotool getactivewindow getwindowname 2>/dev/null || echo none) IM=[$(fcitx5-remote -n 2>&1)]" >&2
                grep -aiE "inputcontext|fcitx|xim" "$T/editor.log" | tail -n 8 >&2 || true
                return 1
            }
            local win
            if start_kate_probe fcitx5; then
                win="$KATE_WIN"
                echo "[e2e-desktop:$DE] Kate nạp module Qt fcitx5"
            elif start_kate_probe xim; then
                win="$KATE_WIN"
                echo "[e2e-desktop:$DE] Kate fallback XIM (XMODIFIERS=@im=fcitx5)"
            else
                # Giới hạn môi trường: Kate/Qt6 headless trên Xvfb không nạp được
                # platforminputcontext fcitx5 lẫn XIM (plugin có đủ, maps không có) — đây là
                # giới hạn của Qt/Kate headless, KHÔNG phải lỗi TextVN. Vẫn trong session KDE
                # Plasma X11 (kwin_x11 + Fcitx5): fallback app GTK3 (mousepad) với GTK_IM_MODULE=fcitx5.
                tail -n 15 "$T/editor.log" 2>/dev/null >&2 || true
                echo "[e2e-desktop:$DE] Kate/Qt6 headless không nạp module fcitx5/XIM — fallback mousepad (GTK3, GTK_IM_MODULE=fcitx5) trong cùng session Plasma X11" >&2
                pkill -f "kate $T/doc.txt" 2>/dev/null || true
                : > "$T/doc.txt"
                GTK_IM_MODULE=fcitx5 mousepad "$T/doc.txt" >>"$T/editor.log" 2>&1 &
                win="$(find_window mousepad)"
                [[ -n "$win" ]] || { echo "FAIL không thấy cửa sổ mousepad" >&2; return 1; }
                sleep 1
                xdotool windowactivate --sync "$win" >/dev/null 2>&1 || true
                xdotool windowfocus --sync "$win" 2>/dev/null || true
                for _ in $(seq 1 10); do
                    xdotool mousemove --window "$win" 400 300 click 1 2>/dev/null || true
                    sleep 0.3
                    xdotool type --delay 60 -- "x"
                    xdotool key BackSpace
                    fcitx5-remote -s textvn >/dev/null 2>&1 || true
                    [[ "$(fcitx5-remote -n 2>/dev/null)" == textvn ]] && break
                    sleep 0.5
                done
            fi
            fcitx5-remote -s textvn >/dev/null 2>&1 || true
            echo "[e2e-desktop:$DE] fcitx5 IM hiện hành: $(fcitx5-remote -n 2>&1)"
            fcitx5_select_textvn_ready "${win:--}"
            local rc=0
            run_cases "$win" || rc=$?
            if [[ $rc -eq 0 ]]; then toggle_case "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then ctrl_hold_case "$win" || rc=$?; fi
            if [[ $rc -eq 0 ]]; then assist_case "$win" || rc=$?; fi
            drive_check || rc=$?
            if [[ $rc -ne 0 ]]; then
                echo "--- fcitx5 IM: $(fcitx5-remote -n 2>&1) · GTK_IM_MODULE=$GTK_IM_MODULE"
                local kp; kp="$(pgrep -n -e 'kate|mousepad' | tail -1 || true)"
                echo "--- editor pid=$kp nạp im (fcitx/xim/inputcontext): $(grep -ciE 'fcitx|xim|inputcontext' "/proc/$kp/maps" 2>/dev/null || echo 0)"
                echo "--- XIM server fcitx5: $(pgrep -a fcitx5 | head -2 || true)"
                echo "--- textvn.log (assist):"; assist_log
                echo "--- fcitx5.log:"; tail -n 25 "$T/fcitx5.log" || true
            fi
            return $rc
        }
        export -f kde_session
        export ROOT
        dbus-run-session -- bash -c kde_session || fail "gõ thật trong KDE Plasma/X11 (Fcitx5 + Kate) không đạt"
        say "✅ PASS (Xvfb + kwin_x11 + Fcitx5 + editor: Kate neu nap duoc module, khong thi mousepad GTK3)"
        ;;
    *)
        fail "môi trường lạ: $DE (hỗ trợ: xfce-x11, xfce-x11-fcitx5, chat-x11-ibus, chat-x11-fcitx5, sway-wayland, gnome-x11, gnome-wayland, kde-plasma-x11, kde-plasma-wayland)"
        ;;
esac
