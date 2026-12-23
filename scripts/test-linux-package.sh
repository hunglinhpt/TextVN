#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# test-linux-package.sh <tarball> — kiểm thử gói Linux theo HAI kịch bản người dùng, mỗi
# kịch bản trên IBus và Fcitx5 THẬT, trong HOME tạm (không đụng máy người chạy):
#
#   A. Cài đặt:   giải nén → install.sh (per-user) → đăng nhập lại (nạp environment.d)
#                 → gõ tiếng Việt → uninstall.sh → không còn file nào.
#   B. Chạy ngay: giải nén vào thư mục CHỈ ĐỌC → textvn-portable.sh → gõ tiếng Việt
#                 → textvn-portable.sh stop → không để lại gì trong HOME.
#
# Gõ bằng chính client e2e (tests/e2e_ibus, tests/e2e_fcitx5 — C, E59) — nên cần build adapter
# trước (scripts/e2e-linux.sh hoặc scripts/build-linux.sh).

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# Fcitx5 test session hotkeys: ONE source (G22, E68/R2-175).
. "$ROOT/scripts/lib/fcitx5-test-env.sh"
export -f textvn_fcitx5_test_hotkeys
TARBALL="$(realpath "${1:?cần đường dẫn tarball}")"
BUILD="${2:-$ROOT/target/linux-adapters}"
E2E_IBUS="$BUILD/ibus/e2e_ibus"
[[ -x "$E2E_IBUS" ]] || { echo "thiếu $E2E_IBUS — chạy scripts/e2e-linux.sh trước" >&2; exit 1; }
E2E_FCITX5="$BUILD/fcitx5/e2e_fcitx5"
[[ -x "$E2E_FCITX5" ]] || { echo "thiếu $E2E_FCITX5 — chạy scripts/e2e-linux.sh trước (E59: client C thay .py)" >&2; exit 1; }
# Build xtask một lần và export hàm (bash không export được mảng vào `bash -c`).
cargo build -q --manifest-path "$ROOT/Cargo.toml" -p xtask
run_xtask() {
    cargo run -q --manifest-path "$ROOT/Cargo.toml" -p xtask -- "$@"
}
export -f run_xtask
export ROOT TARBALL BUILD E2E_IBUS E2E_FCITX5

# Môi trường HOME tạm như một người dùng mới; gsettings giả để kiểm tra bước "thêm bộ gõ".
new_home() {
    local t
    t="$(mktemp -d)"
    mkdir -p "$t/home" "$t/run" "$t/fakebin"
    chmod 0700 "$t/run"
    cat > "$t/fakebin/gsettings" <<'G'
#!/usr/bin/env bash
# gsettings giả: một schema IBus, lưu giá trị vào file.
store="$HOME/.fake-gsettings"
case "$1" in
    list-schemas) echo org.freedesktop.ibus.general ;;
    get) cat "$store" 2>/dev/null || echo "['xkb:us::eng']" ;;
    set) echo "$4" > "$store" ;;
esac
G
    chmod +x "$t/fakebin/gsettings"
    echo "$t"
}
export -f new_home

fcitx_profile() {
    mkdir -p "$XDG_CONFIG_HOME/fcitx5"
    textvn_fcitx5_test_hotkeys "$XDG_CONFIG_HOME/fcitx5"
    cat > "$XDG_CONFIG_HOME/fcitx5/profile" <<'P'
[Groups/0]
Name=Default
Default Layout=us
DefaultIM=keyboard-us

[Groups/0/Items/0]
Name=keyboard-us
Layout=

[GroupOrder]
0=Default
P
}
export -f fcitx_profile

# E146: khi đỏ, in nhật ký của bộ gõ (dòng "nap lai config.json" cho biết bộ gõ có thấy lần ghi cấu hình).
textvn_log_tail() {
    local f="${XDG_STATE_HOME:-$HOME/.local/state}/TextVN/log/textvn.log"
    if [[ -f "$f" ]]; then
        echo "--- textvn.log (80 dong cuoi, E146) ---" >&2
        tail -n 80 "$f" >&2 || true
    fi
    return 0
}
fail() { echo "FAIL: $*" >&2; textvn_log_tail; exit 1; }
export -f textvn_log_tail fail

# ---- A. Cài đặt ----------------------------------------------------------------------
scenario_install() {
    local fw="$1" t daemon_pid=""
    stop_session_daemon() {
        # dbus-run-session cô lập bus của mỗi kịch bản; dừng qua DBus xử lý cả
        # daemon đã được portable restart mà PID $! ban đầu không còn trỏ tới.
        if [[ "$fw" == ibus ]]; then
            ibus exit >/dev/null 2>&1 || true
        else
            fcitx5-remote -e >/dev/null 2>&1 || true
        fi
        if [[ -n "$daemon_pid" ]] && kill -0 "$daemon_pid" 2>/dev/null; then
            kill "$daemon_pid" 2>/dev/null || true
            wait "$daemon_pid" 2>/dev/null || true
        fi
        daemon_pid=""
    }
    trap stop_session_daemon EXIT
    t="$(new_home)"
    # XDG_CONFIG_HOME KHÁC ~/.config: bắt lệch path environment.d giữa install và
    # uninstall (review R3 major 2 — trước đây 60-textvn.conf sót lại sau khi gỡ).
    export HOME="$t/home" XDG_CONFIG_HOME="$t/home/xdg-config" XDG_DATA_HOME="$t/home/.local/share"
    export XDG_CACHE_HOME="$t/home/.cache" XDG_RUNTIME_DIR="$t/run" PATH="$t/fakebin:$PATH"
    unset IBUS_COMPONENT_PATH FCITX_ADDON_DIRS
    mkdir -p "$t/x"
    tar -C "$t/x" -xzf "$TARBALL"
    local pkg
    pkg="$(echo "$t"/x/TextVN-*)"
    [[ "$fw" == fcitx5 ]] && fcitx_profile

    "$pkg/install.sh" --no-restart >"$t/install.log" 2>&1 || { cat "$t/install.log"; fail "install.sh"; }
    local pre="$HOME/.local"
    for f in bin/textvn bin/textvn-settings lib/textvn/textvn-ibus-engine \
             lib/textvn/fcitx5/libtextvn-fcitx5.so share/ibus/component/textvn.xml \
             share/fcitx5/addon/textvn.conf share/fcitx5/inputmethod/textvn.conf \
             share/applications/textvn-settings.desktop share/applications/textvn-check-file.desktop \
             share/kio/servicemenus/textvn-check-file.desktop share/textvn/uninstall.sh \
             share/textvn/install-manifest.txt; do
        [[ -e "$pre/$f" ]] || fail "thiếu $pre/$f sau khi cài"
    done
    "$pre/bin/textvn-settings" --check-abi || fail "textvn-settings --check-abi thất bại sau cài"
    grep -q "<exec>$pre/lib/textvn/textvn-ibus-engine --ibus</exec>" "$pre/share/ibus/component/textvn.xml" ||
        fail "component IBus không trỏ vào engine đã cài"
    local envf="$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
    [[ -f "$envf" ]] || fail "thiếu $envf"
    grep -Fq "FCITX_ADDON_DIRS=$pre/lib/textvn/fcitx5:/" "$envf" ||
        fail "environment.d thiếu addon Fcitx5 per-user hoặc thư mục addon gốc của Fcitx5 (R2-45)"
    if [[ "$fw" == ibus ]]; then
        grep -q "'textvn'" "$HOME/.fake-gsettings" || fail "install.sh không thêm textvn vào IBus"
    else
        grep -qx 'Name=textvn' "$XDG_CONFIG_HOME/fcitx5/profile" || fail "install.sh không thêm textvn vào Fcitx5"
    fi

    # Regression upgrade: file chỉ còn trong manifest cũ phải bị dọn khi bản mới
    # không còn phân phối nó; nếu không nó sống sót tới nhiều lần nâng cấp/gỡ.
    stale="$pre/share/doc/textvn/legacy.md"
    mkdir -p "$(dirname "$stale")"
    printf 'old package residue\n' > "$stale"
    echo "$stale" >> "$pre/share/textvn/install-manifest.txt"
    # Manifest hỏng không được phép xóa file bất kỳ nằm trong prefix. Tên KHÔNG chứa
    # "textvn" — nếu không kiểm tra "còn sót sau khi gỡ" (-iname '*textvn*') bắt nhầm.
    sentinel="$pre/bin/user-tool-must-survive"
    printf 'must survive\n' > "$sentinel"
    echo "$sentinel" >> "$pre/share/textvn/install-manifest.txt"
    "$pkg/install.sh" --no-restart >"$t/upgrade.log" 2>&1 || { cat "$t/upgrade.log"; fail "install.sh upgrade"; }
    [[ ! -e "$stale" ]] || fail "nâng cấp để lại file stale trong manifest cũ"
    [[ -f "$sentinel" ]] || fail "manifest hỏng đã xóa file không thuộc TextVN"

    # "Đăng nhập lại": phiên mới nạp environment.d.
    set -a
    # shellcheck disable=SC1090
    . "$envf"
    set +a
    local rc=0
    if [[ "$fw" == ibus ]]; then
        ibus-daemon --panel=disable --xim=false --config=default --replace --single >"$t/d.log" 2>&1 &
        daemon_pid=$!
        sleep 2
        "$E2E_IBUS" >"$t/e2e.log" 2>&1 || rc=$?
        pgrep -af textvn-ibus-engine | grep -q "$pre/lib/textvn/textvn-ibus-engine" ||
            { rc=1; echo "engine không chạy từ bản đã cài"; }
    else
        fcitx5 --disable=all --enable=dbus,dbusfrontend,keyboard,textvn >"$t/d.log" 2>&1 &
        daemon_pid=$!
        "$E2E_FCITX5" >"$t/e2e.log" 2>&1 || rc=$?
    fi
    stop_session_daemon
    sleep 1
    [[ $rc -eq 0 ]] || { cat "$t/e2e.log" "$t/d.log"; fail "gõ sau khi cài ($fw)"; }
    tail -n1 "$t/e2e.log"

    "$pre/share/textvn/uninstall.sh" --no-restart >"$t/un.log" 2>&1 || { cat "$t/un.log"; fail "uninstall.sh"; }
    local left
    # Dữ liệu người dùng (cấu hình, nhật ký) được giữ lại khi gỡ — chỉ file cài đặt phải hết.
    left="$(find "$HOME" \( -path "$HOME/.config/TextVN" -o -path "$XDG_CONFIG_HOME/TextVN" \
        -o -path "$HOME/.local/state/TextVN" \) -prune \
        -o \( -iname '*textvn*' -print \) | grep -v fake-gsettings || true)"
    [[ -z "$left" ]] || fail "còn sót sau khi gỡ: $left"
    [[ -f "$sentinel" ]] || fail "uninstall.sh đã xóa file không thuộc TextVN (manifest hỏng)"
    if grep -q "'textvn'" "$HOME/.fake-gsettings" 2>/dev/null; then
        fail "gỡ xong vẫn còn textvn trong danh sách engine IBus"
    fi
    if [[ "$fw" == fcitx5 ]]; then
        grep -qx 'Name=textvn' "$XDG_CONFIG_HOME/fcitx5/profile" && fail "gỡ xong vẫn còn textvn trong profile Fcitx5"
    fi
    trap - EXIT
    echo "PASS kịch bản CÀI ĐẶT ($fw): cài → gõ → gỡ sạch"
}
export -f scenario_install

# ---- B. Chạy ngay từ thư mục giải nén -----------------------------------------------
scenario_portable() {
    local fw="$1" t daemon_pid=""
    stop_session_daemon() {
        # Chỉ dừng daemon trên bus DBus riêng của dbus-run-session, tuyệt đối
        # không pkill IME của desktop thật ngoài kịch bản kiểm thử.
        if [[ "$fw" == ibus ]]; then
            ibus exit >/dev/null 2>&1 || true
        else
            fcitx5-remote -e >/dev/null 2>&1 || true
        fi
        if [[ -n "$daemon_pid" ]] && kill -0 "$daemon_pid" 2>/dev/null; then
            kill "$daemon_pid" 2>/dev/null || true
            wait "$daemon_pid" 2>/dev/null || true
        fi
        daemon_pid=""
    }
    trap stop_session_daemon EXIT
    t="$(new_home)"
    export HOME="$t/home" XDG_CONFIG_HOME="$t/home/.config" XDG_DATA_HOME="$t/home/.local/share"
    export XDG_CACHE_HOME="$t/home/.cache" XDG_RUNTIME_DIR="$t/run" PATH="$t/fakebin:$PATH"
    unset IBUS_COMPONENT_PATH FCITX_ADDON_DIRS
    # Giải nén vào thư mục có khoảng trắng + chữ có dấu, như "Tải về" của desktop
    # tiếng Việt: <exec> của component IBus phải được trích đúng (R2-46).
    local x="$t/Tải về"
    mkdir -p "$x"
    tar -C "$x" -xzf "$TARBALL"
    local pkg
    pkg="$(echo "$x"/TextVN-*)"
    chmod -R a-w "$pkg"   # thư mục giải nén chỉ đọc: portable không được ghi vào đó

    # Không có marker portable: stop phải là no-op, không được khởi động lại IME
    # hoặc gỡ TextVN của bản cài thường trong profile Fcitx5. Kiểm tra này được
    # lặp lại sau khi daemon nền đã chạy, vì đó mới là trường hợp dễ gây hại.
    if [[ "$fw" == fcitx5 ]]; then
        fcitx_profile
        cp "$XDG_CONFIG_HOME/fcitx5/profile" "$t/profile-before-stop"
    fi

    local rc=0
    if [[ "$fw" == ibus ]]; then
        # Phiên đang chạy IBus bình thường (chưa biết TextVN).
        ibus-daemon --panel=disable --xim=false --config=default --replace --single >"$t/d.log" 2>&1 &
        daemon_pid=$!
        sleep 2
        "$pkg/textvn-portable.sh" stop >"$t/pre-stop.log" 2>&1 || { cat "$t/pre-stop.log"; fail "portable stop khi chua bat"; }
        kill -0 "$daemon_pid" 2>/dev/null || fail "portable stop khi chua bat da dung IBus nen"
        "$pkg/textvn-portable.sh" --ibus >"$t/p.log" 2>&1 || { cat "$t/p.log"; fail "textvn-portable.sh --ibus"; }
        sleep 1
        "$E2E_IBUS" >"$t/e2e.log" 2>&1 || rc=$?
        pgrep -af textvn-ibus-engine | grep -q "$pkg/lib/textvn/textvn-ibus-engine" ||
            { rc=1; echo "engine không chạy từ thư mục giải nén"; }
    else
        fcitx_profile
        fcitx5 --disable=all --enable=dbus,dbusfrontend,keyboard,textvn >"$t/d.log" 2>&1 &
        daemon_pid=$!
        sleep 2
        "$pkg/textvn-portable.sh" stop >"$t/pre-stop.log" 2>&1 || { cat "$t/pre-stop.log"; fail "portable stop khi chua bat"; }
        kill -0 "$daemon_pid" 2>/dev/null || fail "portable stop khi chua bat da dung Fcitx5 nen"
        cmp -s "$t/profile-before-stop" "$XDG_CONFIG_HOME/fcitx5/profile" ||
            fail "portable stop khi chua bat da sua profile Fcitx5"
        "$pkg/textvn-portable.sh" --fcitx5 >"$t/p.log" 2>&1 || { cat "$t/p.log"; fail "textvn-portable.sh --fcitx5"; }
        grep -qx 'Name=textvn' "$XDG_CONFIG_HOME/fcitx5/profile" || fail "portable không thêm textvn vào nhóm Fcitx5"
        "$E2E_FCITX5" >"$t/e2e.log" 2>&1 || rc=$?
    fi
    [[ $rc -eq 0 ]] || { cat "$t/p.log" "$t/e2e.log" "$t/d.log"; fail "gõ ở chế độ portable ($fw)"; }
    tail -n1 "$t/e2e.log"
    "$pkg/textvn-portable.sh" status | grep -q "đang bật" || fail "status không báo đang bật"

    "$pkg/textvn-portable.sh" stop >"$t/s.log" 2>&1 || { cat "$t/s.log"; fail "textvn-portable.sh stop"; }
    [[ ! -e "$XDG_RUNTIME_DIR/textvn-portable-$(id -u)" ]] || fail "stop không dọn runtime dir"
    if [[ "$fw" == fcitx5 ]]; then
        grep -qx 'Name=textvn' "$XDG_CONFIG_HOME/fcitx5/profile" && fail "stop vẫn để textvn trong profile"
    fi
    local stray
    stray="$(find "$HOME/.local" -path "$HOME/.local/state/TextVN" -prune -o -iname '*textvn*' -print 2>/dev/null || true)"
    [[ -z "$stray" ]] || fail "portable đã ghi file cài đặt vào ~/.local: $stray"
    # Sau stop thường, daemon nền được portable khởi động lại. Dừng nó trên DBus
    # test để kiểm tra nhánh "portable tự mở IME từ trạng thái tắt".
    stop_session_daemon
    sleep 1
    "$pkg/textvn-portable.sh" "--$fw" >"$t/idle-start.log" 2>&1 || { cat "$t/idle-start.log"; fail "portable start khi IME dang tat"; }
    "$pkg/textvn-portable.sh" stop >"$t/idle-stop.log" 2>&1 || { cat "$t/idle-stop.log"; fail "portable stop khi IME da tat ban dau"; }
    if [[ "$fw" == ibus ]]; then
        ! ibus engine >/dev/null 2>&1 || fail "stop portable da de lai IBus khi ban dau IBus tat"
    else
        # Kiểm tiến trình, KHÔNG gọi fcitx5-remote: lệnh đó kích hoạt DBus
        # (org.fcitx.Fcitx5) → tự bật lại Fcitx5 ngay sau khi stop đã tắt đúng.
        ! pgrep -x -u "$(id -u)" fcitx5 >/dev/null 2>&1 || fail "stop portable da de lai Fcitx5 khi ban dau Fcitx5 tat"
        # TextVN có sẵn do cài thường không thuộc quyền xóa của portable.
        fcitx_profile
        printf '\n[Groups/0/Items/1]\nName=textvn\nLayout=\n' >> "$XDG_CONFIG_HOME/fcitx5/profile"
        cp "$XDG_CONFIG_HOME/fcitx5/profile" "$t/profile-preexisting-textvn"
        "$pkg/textvn-portable.sh" --fcitx5 >"$t/preexisting-start.log" 2>&1 || {
            cat "$t/preexisting-start.log"; fail "portable start voi TextVN Fcitx5 co san";
        }
        "$pkg/textvn-portable.sh" stop >"$t/preexisting-stop.log" 2>&1 || {
            cat "$t/preexisting-stop.log"; fail "portable stop voi TextVN Fcitx5 co san";
        }
        # So nội dung ngữ nghĩa, không so byte: Fcitx5 tự ghi lại profile theo định
        # dạng của nó khi thoát (xem tv_restart_fcitx5) dù TextVN vẫn nguyên.
        grep -qx 'Name=textvn' "$XDG_CONFIG_HOME/fcitx5/profile" ||
            { diff "$t/profile-preexisting-textvn" "$XDG_CONFIG_HOME/fcitx5/profile" || true;
              fail "portable da xoa TextVN Fcitx5 co san"; }
        ! pgrep -x -u "$(id -u)" fcitx5 >/dev/null 2>&1 || fail "portable preexisting da de lai Fcitx5"
    fi
    chmod -R u+w "$pkg"
    trap - EXIT
    echo "PASS kịch bản CHẠY NGAY ($fw): giải nén (chỉ đọc) → portable → gõ → stop sạch"
}
export -f scenario_portable

# ---- Kiểm thử đơn vị: sửa danh sách bộ gõ (GNOME input-sources, profile Fcitx5) ----------
unit_activation() {
    local t
    t="$(new_home)"
    export HOME="$t/home" XDG_CONFIG_HOME="$t/home/.config"
    cat > "$t/fakebin/gsettings" <<'G'
#!/usr/bin/env bash
store="$HOME/.fake-gsettings"
case "$1" in
    list-schemas) echo org.gnome.desktop.input-sources ;;
    get) cat "$store" ;;
    set) echo "$4" > "$store" ;;
esac
G
    export PATH="$t/fakebin:$PATH"
    # shellcheck source=packaging/linux/textvn-common.sh
    . "$ROOT/packaging/linux/textvn-common.sh"
    local store="$HOME/.fake-gsettings" in out
    for in in "[('xkb', 'us')]" "@a(ss) []" "[('xkb', 'us'), ('xkb', 'fr')]"; do
        echo "$in" > "$store"
        tv_activate_ibus >/dev/null
        tv_activate_ibus >/dev/null   # lần hai không thêm trùng
        out="$(cat "$store")"
        [[ "$(grep -o "'textvn'" <<<"$out" | wc -l)" == 1 ]] || fail "GNOME thêm sai: $in → $out"
        tv_deactivate_ibus
        out="$(cat "$store")"
        [[ "$out" == "$in" ]] || fail "GNOME gỡ sai: $in → $out"
    done
    mkdir -p "$XDG_CONFIG_HOME/fcitx5"
    printf '[Groups/0]\nName=Default\n\n[Groups/0/Items/0]\nName=keyboard-us\nLayout=\n\n[Groups/0/Items/1]\nName=unikey\nLayout=\n\n[GroupOrder]\n0=Default\n' \
        > "$XDG_CONFIG_HOME/fcitx5/profile"
    cp "$XDG_CONFIG_HOME/fcitx5/profile" "$t/orig"
    tv_activate_fcitx5 >/dev/null
    tv_activate_fcitx5 >/dev/null
    grep -q '^\[Groups/0/Items/2\]$' "$XDG_CONFIG_HOME/fcitx5/profile" || fail "Fcitx5: chỉ số item mới sai"
    [[ "$(grep -cx 'Name=textvn' "$XDG_CONFIG_HOME/fcitx5/profile")" == 1 ]] || fail "Fcitx5 thêm trùng"
    tv_deactivate_fcitx5
    diff <(grep -v '^$' "$t/orig") <(grep -v '^$' "$XDG_CONFIG_HOME/fcitx5/profile") >/dev/null ||
        fail "Fcitx5 gỡ không trả profile về như cũ"
    # R2-108: profile NHIỀU nhóm — nhóm đang dùng (GroupOrder 0=Default) nằm ở
    # [Groups/1]; TextVN phải vào ĐÚNG nhóm đó (bản C8 đoán qua DefaultIM → nhóm đầu file).
    printf '[Groups/0]\nName=Other\nDefault Layout=us\nDefaultIM=pinyin\n\n[Groups/0/Items/0]\nName=pinyin\nLayout=\n\n[Groups/1]\nName=Default\nDefault Layout=us\nDefaultIM=keyboard-us\n\n[Groups/1/Items/0]\nName=keyboard-us\nLayout=\n\n[GroupOrder]\n0=Default\n1=Other\n' \
        > "$XDG_CONFIG_HOME/fcitx5/profile"
    cp "$XDG_CONFIG_HOME/fcitx5/profile" "$t/orig-multi"
    [[ "$(tv_fcitx5_active_group "$XDG_CONFIG_HOME/fcitx5/profile")" == 1 ]] ||
        fail "Fcitx5: không nhận ra nhóm đang dùng theo GroupOrder"
    tv_activate_fcitx5 >/dev/null
    grep -q '^\[Groups/1/Items/1\]$' "$XDG_CONFIG_HOME/fcitx5/profile" ||
        fail "Fcitx5 nhiều nhóm: TextVN không vào nhóm đang dùng (GroupOrder 0)"
    grep -q '^\[Groups/0/Items/1\]$' "$XDG_CONFIG_HOME/fcitx5/profile" &&
        fail "Fcitx5 nhiều nhóm: TextVN bị thêm vào nhóm KHÔNG dùng"
    tv_deactivate_fcitx5
    diff <(grep -v '^$' "$t/orig-multi") <(grep -v '^$' "$XDG_CONFIG_HOME/fcitx5/profile") >/dev/null ||
        fail "Fcitx5 nhiều nhóm: gỡ không trả profile về như cũ"
    echo "PASS đơn vị: thêm/bỏ TextVN trong GNOME input-sources và profile Fcitx5 (1 và nhiều nhóm)"
}
export -f unit_activation

# ---- Kiểm thử đơn vị: component IBus với đường dẫn lạ (R2-46) -------------------------
# ibus-daemon tách <exec> bằng g_shell_parse_argv — shlex.split cùng quy tắc trích dẫn.
unit_ibus_component() {
    local t base
    t="$(mktemp -d)"
    mkdir -p "$t/share/ibus/component"
    cp "$ROOT/packaging/linux/ibus/textvn.xml" "$t/share/ibus/component/"
    # shellcheck source=packaging/linux/textvn-common.sh
    . "$ROOT/packaging/linux/textvn-common.sh"
    # '$HOME' và backtick dưới đây là ký tự của đường dẫn, cố ý không mở rộng.
    # shellcheck disable=SC2016
    for base in /usr "$t/Tải về/TextVN-1" "$t/A & B" "$t/it's <x> \"q\"" "$t/a|b\\c" \
                "$t/"'$HOME/`x`#y'; do
        tv_ibus_component "$t" "$base/lib/textvn/textvn-ibus-engine" "$base/bin/textvn-settings" \
            > "$t/out.xml"
        run_xtask check-ibus-component "$t/out.xml" "$base" \
            || fail "component IBus sai với đường dẫn: $base"
    done
    # Đường dẫn thường: component GIỮ NGUYÊN dạng không trích dẫn như trước.
    tv_ibus_component "$t" /usr/lib/textvn/textvn-ibus-engine /usr/bin/textvn-settings |
        cmp -s - "$ROOT/packaging/linux/ibus/textvn.xml" || fail "component IBus đổi với đường dẫn mặc định"
    rm -rf "$t"
    echo "PASS đơn vị: component IBus trích dẫn đúng đường dẫn có khoảng trắng/&/'/<>"
}
export -f unit_ibus_component

# ---- Kiểm thử đơn vị: cài khi CHƯA có Fcitx5 (R2-45) ----------------------------------
# FCITX_ADDON_DIRS thay thế thư mục addon gốc: không dò ra Fcitx5 vẫn phải ghi mọi
# thư mục ứng viên, nếu không cài Fcitx5 sau đó sẽ mất keyboard/frontend.
unit_fcitx5_absent() {
    local t pkg envf
    t="$(new_home)"
    export HOME="$t/home" XDG_CONFIG_HOME="$t/home/.config" XDG_CACHE_HOME="$t/home/.cache"
    export PATH="$t/fakebin:$PATH" TV_FCITX5_ADDON_CANDIDATES="$t/none/fcitx5"
    mkdir -p "$t/x"
    tar -C "$t/x" -xzf "$TARBALL"
    pkg="$(echo "$t"/x/TextVN-*)"
    "$pkg/install.sh" --no-restart --no-activate >"$t/install.log" 2>&1 ||
        { cat "$t/install.log"; fail "install.sh (chưa có Fcitx5)"; }
    envf="$XDG_CONFIG_HOME/environment.d/60-textvn.conf"
    # Dòng environment.d chứa ${...} nguyên văn (systemd mở rộng lúc đăng nhập).
    # shellcheck disable=SC2016
    grep -Fqx "FCITX_ADDON_DIRS=$HOME/.local/lib/textvn/fcitx5:$t/none/fcitx5"'${FCITX_ADDON_DIRS:+:$FCITX_ADDON_DIRS}' "$envf" ||
        { cat "$envf"; fail "chưa có Fcitx5: FCITX_ADDON_DIRS thiếu thư mục addon ứng viên của Fcitx5"; }
    "$HOME/.local/share/textvn/uninstall.sh" --no-restart >"$t/un.log" 2>&1 ||
        { cat "$t/un.log"; fail "uninstall.sh (chưa có Fcitx5)"; }
    [[ ! -e "$envf" ]] || fail "gỡ xong còn $envf"
    rm -rf "$t"
    echo "PASS đơn vị: cài khi chưa có Fcitx5 vẫn giữ thư mục addon gốc trong FCITX_ADDON_DIRS"
}
export -f unit_fcitx5_absent

# ---- Kiểm thử đơn vị: --system dưới root không đụng thiết lập người dùng (R2-54) -------
unit_system_root() {
    local t pkg out
    local -a as_root=()
    if [[ $EUID -ne 0 ]]; then
        if sudo -n true 2>/dev/null; then
            as_root=(sudo -n)
        else
            echo "SKIP đơn vị --system: không có root/sudo không mật khẩu"
            return 0
        fi
    fi
    t="$(new_home)"
    mkdir -p "$t/x" "$t/sysaddon/fcitx5" "$t/roothome/.config/TextVN"
    : > "$t/sysaddon/fcitx5/libkeyboard.so"
    tar -C "$t/x" -xzf "$TARBALL"
    pkg="$(echo "$t"/x/TextVN-*)"
    out="$("${as_root[@]}" env PATH="$t/fakebin:$PATH" HOME="$t/roothome" \
        TV_FCITX5_ADDON_CANDIDATES="$t/sysaddon/fcitx5" \
        "$pkg/install.sh" --system --prefix "$t/sysprefix" 2>&1)" ||
        { echo "$out"; fail "install.sh --system"; }
    grep -q "Chạy bằng root" <<<"$out" || { echo "$out"; fail "--system không in hướng dẫn cho người dùng"; }
    [[ ! -e "$t/roothome/.fake-gsettings" ]] || fail "--system dưới root vẫn gọi gsettings"
    [[ -f "$t/sysaddon/fcitx5/libtextvn-fcitx5.so" ]] || fail "--system không đặt addon vào thư mục Fcitx5 hệ thống"
    out="$("${as_root[@]}" env PATH="$t/fakebin:$PATH" HOME="$t/roothome" \
        TV_FCITX5_ADDON_CANDIDATES="$t/sysaddon/fcitx5" \
        "$t/sysprefix/share/textvn/uninstall.sh" --purge 2>&1)" ||
        { echo "$out"; fail "uninstall.sh --system"; }
    [[ -d "$t/roothome/.config/TextVN" ]] || fail "--purge dưới root đã xoá cấu hình (của root)"
    [[ ! -e "$t/sysaddon/fcitx5/libtextvn-fcitx5.so" ]] || fail "gỡ --system còn addon Fcitx5"
    "${as_root[@]}" rm -rf "$t"
    echo "PASS đơn vị: --system dưới root chỉ cài/gỡ file hệ thống, in hướng dẫn per-user"
}
export -f unit_system_root

# ---- Kiểm thử đơn vị: E64 bảo vệ terminal Ubuntu 22.04 (source-guard & ibus-unikey) ----
unit_e64_ubuntu22_guards() {
    local t out
    t="$(new_home)"
    export HOME="$t/home" XDG_CONFIG_HOME="$t/home/.config"
    # 1. `source`/`.` các script cài đặt KHÔNG ĐƯỢC đóng shell hay rò `set -e`.
    for sc in "$ROOT/packaging/linux/install.sh" "$ROOT/packaging/linux/textvn-portable.sh" \
              "$ROOT/packaging/linux/uninstall.sh" "$ROOT/scripts/install_linux.sh" \
              "$ROOT/scripts/uninstall_linux.sh"; do
        out="$(bash -c "source '$sc' 2>&1; echo SHELL_ALIVE" || true)"
        grep -q 'SHELL_ALIVE' <<<"$out" || fail "E64: source $sc đã đóng mất shell: $out"
    done
    # 2. Máy Ubuntu có sẵn ibus-unikey: thêm TextVN không phá Unikey và in hướng dẫn chuyển đổi.
    cat > "$t/fakebin/gsettings" <<'G'
#!/usr/bin/env bash
store="$HOME/.fake-gsettings"
case "$1" in
    list-schemas) echo org.gnome.desktop.input-sources ;;
    get) cat "$store" ;;
    set) echo "$4" > "$store" ;;
esac
G
    chmod +x "$t/fakebin/gsettings"
    export PATH="$t/fakebin:$PATH"
    # shellcheck source=packaging/linux/textvn-common.sh
    . "$ROOT/packaging/linux/textvn-common.sh"
    echo "[('xkb', 'us'), ('ibus', 'Unikey')]" > "$HOME/.fake-gsettings"
    out="$(tv_activate_ibus 2>&1)"
    grep -q 'ibus-unikey' <<<"$out" || fail "E64: thiếu cảnh báo đồng tồn tại ibus-unikey: $out"
    grep -Fq "('ibus', 'Unikey'), ('ibus', 'textvn')" "$HOME/.fake-gsettings" ||
        fail "E64: danh sách nguồn nhập GNOME sau cài sai: $(cat "$HOME/.fake-gsettings")"
    # 3. GNOME Wayland (không systemd IBus unit — RHEL 8.10 / Ubuntu 22.04): không replace thô ibus-daemon đang chạy.
    out="$( ( tv_running() { return 0; }; XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=ubuntu:GNOME TV_SKIP_MANAGER_ENV=1 tv_restart_ibus "" ) 2>&1)"
    grep -q 'GNOME Wayland' <<<"$out" || fail "E64: không kích hoạt nhánh an toàn GNOME Wayland: $out"
    rm -rf "$t"
    echo "PASS đơn vị: E64 source-guard, tương thích ibus-unikey và bảo vệ GNOME Wayland Ubuntu 22.04"
}
export -f unit_e64_ubuntu22_guards

unit_e69_deps_conflicts_diag() {
    local t out rc diag_log
    t="$(new_home)"
    export HOME="$t/home" XDG_CONFIG_HOME="$t/home/.config" XDG_STATE_HOME="$t/home/.local/state"
    # shellcheck source=packaging/linux/textvn-common.sh
    . "$ROOT/packaging/linux/textvn-common.sh"

    # 1. Ánh xạ gói runtime cho 5 dòng trình quản lý gói Linux doanh nghiệp & phổ thông.
    out="$(tv_runtime_dep_packages dnf el8 1 0 1 | tr '\n' ' ')"
    grep -q 'ibus' <<<"$out" && grep -q 'gtk3' <<<"$out" || fail "E69: gói EL8 sai: $out"
    out="$(tv_runtime_dep_packages dnf fedora 0 1 1 | tr '\n' ' ')"
    grep -q 'fcitx5' <<<"$out" && grep -q 'gtk4' <<<"$out" || fail "E69: gói Fedora KDE sai: $out"
    out="$(tv_runtime_dep_packages zypper suse 1 0 1 | tr '\n' ' ')"
    grep -q 'libibus-1_0-5' <<<"$out" && grep -q 'libgtk-3-0' <<<"$out" || fail "E69: gói SUSE sai: $out"
    out="$(tv_runtime_dep_packages pacman arch 0 1 1 | tr '\n' ' ')"
    grep -q 'fcitx5' <<<"$out" && grep -q 'gtk4' <<<"$out" || fail "E69: gói Arch sai: $out"

    # 2. Thiếu thư viện IBus/Fcitx5 → tv_ensure_linux_deps (check) báo [E_DEP_MISSING], in lệnh cài + doctor --export
    #    và ghi nhật ký chẩn đoán bền vững install-diag.log đã ẩn HOME/USER (G8/S2).
    local fpkg="$t/fakepkg"
    mkdir -p "$fpkg/bin" "$fpkg/lib/textvn/fcitx5"
    cat > "$fpkg/bin/textvn" <<'B'
#!/usr/bin/env bash
case "${1:-}" in
    --help) exit 0 ;;
    check-dlopen) echo "libFcitx5Core.so.7: cannot open shared object file" >&2; exit 1 ;;
esac
exit 0
B
    cat > "$fpkg/lib/textvn/textvn-ibus-engine" <<'B'
#!/usr/bin/env bash
echo "libibus-1.0.so.5: cannot open shared object file" >&2
exit 1
B
    touch "$fpkg/lib/textvn/fcitx5/libtextvn-fcitx5.so"
    chmod +x "$fpkg/bin/textvn" "$fpkg/lib/textvn/textvn-ibus-engine"

    rc=0
    out="$(TV_PKG_MGR_OVERRIDE=dnf TV_DISTRO_FAMILY_OVERRIDE=el8 tv_ensure_linux_deps "$fpkg" check 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] || fail "E69: thiếu cả IBus lẫn Fcitx5 phải fail"
    grep -q 'E_DEP_MISSING' <<<"$out" || fail "E69: thiếu mã lỗi E_DEP_MISSING: $out"
    grep -q 'sudo dnf install -y ibus ibus-libs' <<<"$out" || fail "E69: thiếu lệnh cài đúng distro EL8: $out"
    grep -q 'doctor --export' <<<"$out" || fail "E69: thiếu hướng dẫn xuất log chẩn đoán: $out"
    diag_log="$XDG_STATE_HOME/TextVN/log/install-diag.log"
    [[ -f "$diag_log" ]] || fail "E69: chưa ghi $diag_log"
    grep -q 'E_DEP_MISSING' "$diag_log" || fail "E69: install-diag.log thiếu E_DEP_MISSING"
    if [[ -n "${USER:-}" && "${#USER}" -ge 3 ]]; then
        ! grep -Fq "$USER" "$diag_log" || fail "E69/G8: install-diag.log lộ tên USER!"
    fi

    # 3. Tự động kéo gói về cài (mode=auto với giả lập sudo + apt-get → cài xong ABI đạt!).
    local marker="$t/installed.ok"
    cat > "$fpkg/lib/textvn/textvn-ibus-engine" <<B
#!/usr/bin/env bash
[[ -f "$marker" ]] && exit 0
echo "libibus-1.0.so.5: missing" >&2
exit 1
B
    chmod +x "$fpkg/lib/textvn/textvn-ibus-engine"
    cat > "$t/fakebin/sudo" <<B
#!/usr/bin/env bash
touch "$marker"
exit 0
B
    cat > "$t/fakebin/apt-get" <<B
#!/usr/bin/env bash
touch "$marker"
exit 0
B
    chmod +x "$t/fakebin/sudo" "$t/fakebin/apt-get"
    out="$(PATH="$t/fakebin:$PATH" TV_PKG_MGR_OVERRIDE=apt TV_DISTRO_FAMILY_OVERRIDE=debian tv_ensure_linux_deps "$fpkg" auto ibus 2>&1)" || {
        echo "$out"; fail "E69: auto-install deps thất bại"
    }
    [[ -f "$marker" ]] || fail "E69: tv_ensure_linux_deps auto không gọi cài gói"
    grep -q 'DEP_INSTALL_OK' "$diag_log" || fail "E69: install-diag.log thiếu DEP_INSTALL_OK"

    # 4. Phát hiện xung đột IME: hai daemon chạy song song, xvnkb, ibus-engine-unikey, fcitx5 profile, lệch IM env.
    rc=0
    out="$( ( tv_running() { [[ "$1" == ibus-daemon || "$1" == fcitx5 ]]; }; tv_check_ime_conflicts ibus ) 2>&1)" || rc=$?
    [[ "$rc" -eq 2 ]] || fail "E69: dual daemon phải trả mã xung đột cứng 2 (nhận $rc)"
    grep -q 'CONFLICT_DUAL_IM_DAEMON' <<<"$out" || fail "E69: thiếu mã CONFLICT_DUAL_IM_DAEMON: $out"
    grep -q 'fcitx5-remote -e' <<<"$out" || fail "E69: thiếu hướng dẫn thoát fcitx5: $out"

    rc=0
    out="$( ( tv_running() { [[ "$1" == xvnkb ]]; }; tv_check_ime_conflicts ibus ) 2>&1)" || rc=$?
    [[ "$rc" -eq 2 ]] || fail "E69: xvnkb phải trả mã xung đột cứng 2 (nhận $rc)"
    grep -q 'CONFLICT_STANDALONE_VI_IME' <<<"$out" || fail "E69: thiếu mã CONFLICT_STANDALONE_VI_IME: $out"

    mkdir -p "$XDG_CONFIG_HOME/fcitx5"
    printf '[Groups/0/Items/0]\nName=unikey\n[Groups/0/Items/1]\nName=textvn\n' > "$XDG_CONFIG_HOME/fcitx5/profile"
    out="$( ( tv_running() { [[ "$1" == ibus-daemon || "$1" == ibus-engine-unikey ]]; }; GTK_IM_MODULE=fcitx tv_check_ime_conflicts ibus ) 2>&1)"
    grep -q 'CONFLICT_IBUS_VI_IME' <<<"$out" || fail "E69: thiếu cảnh báo ibus-engine-unikey: $out"
    grep -q 'CONFLICT_FCITX5_VI_IME' <<<"$out" || fail "E69: thiếu cảnh báo fcitx5 unikey: $out"
    grep -q 'CONFLICT_IM_ENV_MISMATCH' <<<"$out" || fail "E69: thiếu cảnh báo lệch GTK_IM_MODULE: $out"

    # 5. Kiểm tra `textvn doctor --report` & `--export` trên gói thật (bao gồm report_summary.md & install_diag_tail.log).
    mkdir -p "$t/realpkg"
    tar -C "$t/realpkg" -xzf "$TARBALL"
    local rpkg
    rpkg="$(echo "$t"/realpkg/TextVN-*)"
    "$rpkg/bin/textvn" doctor --report >"$t/report.md" || true
    grep -q '# Báo cáo chẩn đoán TextVN' "$t/report.md" || fail "E69: doctor --report thiếu tiêu đề"
    "$rpkg/bin/textvn" doctor --export "$t/diag.zip" >"$t/exp.out" || true
    [[ -s "$t/diag.zip" ]] || fail "E69: doctor --export không tạo được ZIP"
    grep -a -q 'report_summary.md' "$t/diag.zip" || fail "E69: ZIP thiếu report_summary.md"
    grep -a -q 'install_diag_tail.log' "$t/diag.zip" || fail "E69: ZIP thiếu install_diag_tail.log"
    grep -a -q 'linux_env.json' "$t/diag.zip" || fail "E69: ZIP thiếu linux_env.json"

    rm -rf "$t"
    echo "PASS đơn vị: E69 auto-install deps, phát hiện xung đột IME và gói log chẩn đoán (G8/S2)"
}
export -f unit_e69_deps_conflicts_diag

unit_e185_arch_mismatch() {
    local t out rc fpkg
    t="$(new_home)"
    export HOME="$t/home" XDG_CONFIG_HOME="$t/home/.config" XDG_STATE_HOME="$t/home/.local/state"
    # shellcheck source=packaging/linux/textvn-common.sh
    . "$ROOT/packaging/linux/textvn-common.sh"
    fpkg="$t/armpkg"
    mkdir -p "$fpkg/bin" "$fpkg/lib/textvn"
    # Header ELF64 little-endian tối thiểu, e_machine = 183 (aarch64) — không chạy được trên x86_64.
    printf '\177ELF\002\001\001\000\000\000\000\000\000\000\000\000\002\000\267\000' >"$fpkg/bin/textvn"
    printf '0.0.1\n' >"$fpkg/VERSION"
    cp "$fpkg/bin/textvn" "$fpkg/lib/textvn/textvn-ibus-engine"
    chmod +x "$fpkg/bin/textvn" "$fpkg/lib/textvn/textvn-ibus-engine"

    # Dương: gói aarch64 trên máy x86_64 → [E_ARCH_MISMATCH] + đúng tên gói cần tải, KHÔNG báo glibc.
    [[ "$(tv_elf_arch "$fpkg/bin/textvn")" == aarch64 ]] || fail "E185: đọc sai e_machine aarch64"
    rc=0
    out="$(TV_HOST_ARCH_OVERRIDE=x86_64 tv_ensure_linux_deps "$fpkg" check 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] || fail "E185: sai kiến trúc phải fail"
    grep -q 'E_ARCH_MISMATCH' <<<"$out" || fail "E185: thiếu mã E_ARCH_MISMATCH: $out"
    grep -q 'TextVN-0.0.1-linux-x86_64.tar.gz' <<<"$out" || fail "E185: không chỉ đúng gói x86_64: $out"
    ! grep -q 'E_GLIBC_INCOMPAT' <<<"$out" || fail "E185: còn báo nhầm thành lỗi glibc: $out"
    grep -q 'E_ARCH_MISMATCH' "$XDG_STATE_HOME/TextVN/log/install-diag.log" || fail "E185: install-diag.log thiếu E_ARCH_MISMATCH"
    # Âm: cùng kiến trúc (amd64/arm64 là tên khác của cùng CPU) → qua bước kiểm kiến trúc.
    TV_HOST_ARCH_OVERRIDE=arm64 tv_check_pkg_arch "$fpkg" || fail "E185: arm64 == aarch64 phải qua"
    # Biên: kiến trúc chưa có gói dựng sẵn → khuyên dựng từ mã nguồn; tệp không phải ELF → bỏ qua.
    out="$(TV_HOST_ARCH_OVERRIDE=ppc64le tv_check_pkg_arch "$fpkg" 2>&1)" && fail "E185: ppc64le phải fail"
    grep -q 'install_linux.sh' <<<"$out" || fail "E185: thiếu hướng dẫn dựng từ mã nguồn: $out"
    # RISC-V: có gói dựng sẵn → chỉ đúng tên gói; glibc tối thiểu 2.35 (hai kiến trúc kia vẫn 2.28).
    out="$(TV_HOST_ARCH_OVERRIDE=riscv64 tv_check_pkg_arch "$fpkg" 2>&1)" && fail "riscv64: gói aarch64 phải fail"
    grep -q 'TextVN-0.0.1-linux-riscv64.tar.gz' <<<"$out" || fail "riscv64: không chỉ đúng gói: $out"
    out="$(TV_HOST_ARCH_OVERRIDE=riscv64 TV_LIBC_OVERRIDE='glibc 2.34' tv_check_host_libc 2>&1)" && fail "riscv64: glibc 2.34 phải fail"
    grep -q 'cần glibc 2.35' <<<"$out" || fail "riscv64: thiếu mốc glibc 2.35: $out"
    TV_HOST_ARCH_OVERRIDE=riscv64 TV_LIBC_OVERRIDE='glibc 2.35' tv_check_host_libc || fail "riscv64: glibc 2.35 phải qua"
    TV_HOST_ARCH_OVERRIDE=x86_64 TV_LIBC_OVERRIDE='glibc 2.28' tv_check_host_libc || fail "x86_64: glibc 2.28 vẫn phải qua"
    printf '#!/bin/sh\nexit 0\n' >"$fpkg/bin/textvn"
    TV_HOST_ARCH_OVERRIDE=x86_64 tv_check_pkg_arch "$fpkg" || fail "E185: script (không phải ELF) phải bỏ qua"
    [[ "$(TV_HOST_ARCH_OVERRIDE=amd64 tv_host_arch)" == x86_64 ]] || fail "E185: amd64 phải chuẩn hoá thành x86_64"

    rm -rf "$t"
    echo "PASS đơn vị: E185 gói sai kiến trúc CPU báo E_ARCH_MISMATCH và chỉ đúng gói cần tải"
}
export -f unit_e185_arch_mismatch

unit_e193_pkg_fit() {
    local t out rc fpkg
    t="$(new_home)"
    export HOME="$t/home" XDG_CONFIG_HOME="$t/home/.config" XDG_STATE_HOME="$t/home/.local/state"
    # shellcheck source=packaging/linux/textvn-common.sh
    . "$ROOT/packaging/linux/textvn-common.sh"
    fpkg="$t/pkg"
    mkdir -p "$fpkg/bin"
    printf '9.9.9\n' >"$fpkg/VERSION"
    # Header ELF64 tối thiểu e_machine = 62 (x86_64) và 183 (aarch64).
    printf '\177ELF\002\001\001\000\000\000\000\000\000\000\000\000\002\000\076\000' >"$fpkg/bin/textvn"
    chmod +x "$fpkg/bin/textvn"

    # --- Nghiệp vụ IN-01: gói phải đúng HỆ ĐIỀU HÀNH (E_WRONG_OS) ---
    # Dương: Linux → qua; macOS/Windows → fail và chỉ ĐÚNG tên gói của OS đó.
    TV_OS_OVERRIDE=Linux TV_WSL_OVERRIDE=0 tv_check_host_os "$fpkg" 2>/dev/null || fail "E193: Linux phải qua tv_check_host_os"
    rc=0; out="$(TV_OS_OVERRIDE=Darwin tv_check_host_os "$fpkg" 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] || fail "E193: tarball Linux trên macOS phải fail"
    grep -q 'E_WRONG_OS' <<<"$out" && grep -q 'TextVN-mac-v9.9.9.pkg' <<<"$out" && grep -q 'brew install --cask hunglinhpt/tap/textvn' <<<"$out" \
        || fail "E193: macOS phải chỉ đúng gói .pkg/Homebrew: $out"
    for os in MINGW64_NT-10.0 MSYS_NT-10.0 CYGWIN_NT-10.0; do
        rc=0; out="$(TV_OS_OVERRIDE=$os tv_check_host_os "$fpkg" 2>&1)" || rc=$?
        [[ "$rc" -ne 0 ]] && grep -q 'TextVN-setup-9.9.9-windows-x64.exe' <<<"$out" && grep -q 'windows-arm64.exe' <<<"$out" \
            || fail "E193: $os phải chỉ đúng bộ cài Windows: $out"
    done
    # Biên: OS lạ (FreeBSD) → fail, không bịa tên gói; WSL → chỉ CẢNH BÁO (rc 0) và chỉ bộ cài Windows.
    rc=0; out="$(TV_OS_OVERRIDE=FreeBSD tv_check_host_os "$fpkg" 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] && grep -q 'E_WRONG_OS' <<<"$out" && ! grep -q 'TextVN-setup' <<<"$out" || fail "E193: FreeBSD: $out"
    out="$(TV_OS_OVERRIDE=Linux TV_WSL_OVERRIDE=1 tv_check_host_os "$fpkg" 2>&1)" || fail "E193: WSL chỉ được cảnh báo, không chặn: $out"
    grep -q 'W_WSL' <<<"$out" && grep -q 'TextVN-setup-9.9.9-windows-x64.exe' <<<"$out" || fail "E193: WSL thiếu cảnh báo/gói Windows: $out"
    # Âm: gói không có VERSION → vẫn chỉ đúng mẫu tên, không in tên rỗng "TextVN-mac-v.pkg".
    mv "$fpkg/VERSION" "$fpkg/VERSION.bak"
    out="$(TV_OS_OVERRIDE=Darwin tv_check_host_os "$fpkg" 2>&1)" || true
    ! grep -q 'TextVN-mac-v.pkg' <<<"$out" && grep -q 'TextVN-mac-v<phiên bản>.pkg' <<<"$out" || fail "E193: thiếu VERSION in tên rỗng: $out"
    mv "$fpkg/VERSION.bak" "$fpkg/VERSION"

    # --- Nghiệp vụ IN-02: hệ điều hành phải 64-bit (E_OS_32BIT) — nhân 64-bit, userland 32-bit ---
    rc=0; out="$(TV_HOST_ARCH_OVERRIDE=x86_64 TV_USERLAND_ARCH_OVERRIDE=i386 tv_check_pkg_arch "$fpkg" 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] && grep -q 'E_OS_32BIT' <<<"$out" && grep -q 'amd64' <<<"$out" && grep -q 'TextVN-9.9.9-linux-x86_64.tar.gz' <<<"$out" \
        || fail "E193: x86_64 + userland i386 phải báo E_OS_32BIT: $out"
    ! grep -q 'E_ARCH_MISMATCH' <<<"$out" || fail "E193: OS 32-bit không được báo thành tải nhầm CPU: $out"
    printf '\177ELF\002\001\001\000\000\000\000\000\000\000\000\000\002\000\267\000' >"$fpkg/bin/textvn"
    rc=0; out="$(TV_HOST_ARCH_OVERRIDE=aarch64 TV_USERLAND_ARCH_OVERRIDE=arm tv_check_pkg_arch "$fpkg" 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] && grep -q 'E_OS_32BIT' <<<"$out" && grep -q 'Raspberry Pi OS 64-bit' <<<"$out" && grep -q 'arm64' <<<"$out" \
        || fail "E193: Pi 64-bit nhân + Raspberry Pi OS 32-bit phải báo E_OS_32BIT: $out"
    grep -q 'E_OS_32BIT' "$XDG_STATE_HOME/TextVN/log/install-diag.log" || fail "E193: install-diag.log thiếu E_OS_32BIT"
    # Âm: userland khớp nhân → qua. Biên: máy 32-bit thuần (nhân + userland i386) → E_ARCH_MISMATCH + nói rõ không có gói 32-bit.
    TV_HOST_ARCH_OVERRIDE=aarch64 tv_check_pkg_arch "$fpkg" || fail "E193: aarch64 thuần phải qua"
    rc=0; out="$(TV_HOST_ARCH_OVERRIDE=i686 tv_check_pkg_arch "$fpkg" 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] && grep -q 'E_ARCH_MISMATCH' <<<"$out" && grep -q 'chỉ có gói 64-bit' <<<"$out" || fail "E193: máy i686: $out"
    # Userland thật của runner đọc được từ ELF của bash và khớp uname -m (không override).
    [[ "$(env -u TV_HOST_ARCH_OVERRIDE -u TV_USERLAND_ARCH_OVERRIDE bash -c ". '$ROOT/packaging/linux/textvn-common.sh'; tv_userland_arch")" == "$(tv_host_arch)" ]] \
        || fail "E193: tv_userland_arch thật lệch uname -m trên runner 64-bit"

    # --- Nghiệp vụ IN-03: thư viện C phải là glibc >= TV_MIN_GLIBC (E_LIBC_MUSL / E_GLIBC_TOO_OLD) ---
    rc=0; out="$(TV_LIBC_OVERRIDE=musl tv_check_host_libc 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] && grep -q 'E_LIBC_MUSL' <<<"$out" && grep -q 'Alpine' <<<"$out" || fail "E193: musl: $out"
    rc=0; out="$(TV_LIBC_OVERRIDE='glibc 2.17' tv_check_host_libc 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] && grep -q 'E_GLIBC_TOO_OLD' <<<"$out" && grep -q 'glibc 2.17' <<<"$out" || fail "E193: glibc 2.17: $out"
    # Biên: 2.27 fail, 2.28 qua (đúng mức tối thiểu), 2.100 > 2.28 (so số, không so chuỗi), 3.0 qua.
    TV_LIBC_OVERRIDE='glibc 2.27' tv_check_host_libc 2>/dev/null && fail "E193: glibc 2.27 phải fail"
    TV_LIBC_OVERRIDE='glibc 2.28' tv_check_host_libc || fail "E193: glibc 2.28 (biên) phải qua"
    TV_LIBC_OVERRIDE='glibc 2.100' tv_check_host_libc || fail "E193: glibc 2.100 phải qua (so số)"
    TV_LIBC_OVERRIDE='glibc 3.0' tv_check_host_libc || fail "E193: glibc 3.0 phải qua"
    TV_LIBC_OVERRIDE='glibc 2.08' tv_check_host_libc 2>/dev/null && fail "E193: glibc 2.08 phải fail (08 không phải bát phân)"
    # Âm: không nhận ra libc → không chặn (để bước chạy thử binary quyết định).
    TV_LIBC_OVERRIDE=unknown tv_check_host_libc || fail "E193: libc unknown không được chặn"
    # libc thật của runner (glibc) phải qua.
    tv_check_host_libc || fail "E193: glibc thật của runner phải qua"
    # Mức tối thiểu trong installer PHẢI khớp --max-glibc của bước ghép EL8 khi dựng gói.
    grep -q -- "^EL8_MAX_GLIBC=$TV_MIN_GLIBC\$" "$ROOT/scripts/build-linux.sh" \
        && grep -qF -- 'check-elf-abi --max-glibc "$EL8_MAX_GLIBC"' "$ROOT/scripts/build-linux.sh" \
        || fail "E193: TV_MIN_GLIBC=$TV_MIN_GLIBC lệch --max-glibc EL8 trong scripts/build-linux.sh"
    grep -q -- "^    EL8_MAX_GLIBC=$(TV_HOST_ARCH_OVERRIDE=riscv64 tv_min_glibc) " "$ROOT/scripts/build-linux.sh" \
        || fail "riscv64: tv_min_glibc lệch EL8_MAX_GLIBC trong scripts/build-linux.sh"
    # Thứ tự: musl được báo TRƯỚC khi chạy thử binary (không còn lẫn vào E_GLIBC_INCOMPAT).
    printf '\177ELF\002\001\001\000\000\000\000\000\000\000\000\000\002\000\267\000' >"$fpkg/bin/textvn"
    mkdir -p "$fpkg/lib/textvn"; cp "$fpkg/bin/textvn" "$fpkg/lib/textvn/textvn-ibus-engine"; chmod +x "$fpkg/lib/textvn/textvn-ibus-engine"
    rc=0; out="$(TV_HOST_ARCH_OVERRIDE=aarch64 TV_LIBC_OVERRIDE=musl tv_ensure_linux_deps "$fpkg" check 2>&1)" || rc=$?
    [[ "$rc" -ne 0 ]] && grep -q 'E_LIBC_MUSL' <<<"$out" && ! grep -q 'E_GLIBC_INCOMPAT' <<<"$out" || fail "E193: musl phải báo trước bước chạy thử: $out"

    # --- E194: tài liệu chỉ được chỉ tới kênh cài Linux ĐANG phát hành ---
    # AUR và tệp .deb tải trực tiếp chưa phát hành: mọi dòng nhắc lệnh cài từ kênh đó trong README/hướng
    # dẫn là chỉ sai. PPA/COPR/OBS phát hành tự động từ 0.2.119 (DIST-PUB-1/2, distro-publish.yml) nên
    # được phép — và phải khớp kênh thật (luật DIST-02 bên dưới). Kênh mới lên ⇒ cập nhật danh sách này.
    local bad
    bad="$(grep -nE 'paru -S(yu)? textvn|yay -S textvn|gói `\.deb`|arm64 `\.deb`' \
        "$ROOT/README.md" "$ROOT/docs/user-guide.md" "$ROOT/docs/enterprise-deployment.md" || true)"
    [[ -z "$bad" ]] || fail "E194: tài liệu chỉ tới kênh cài Linux chưa phát hành: $bad"
    # --- DIST-02: lệnh cài từ kho trong hướng dẫn = đúng lệnh mà distro-install-check.yml chạy thật ---
    local line n=0
    while IFS= read -r line; do
        line="${line%% # doc}"; line="${line#"${line%%[![:space:]]*}"}"
        grep -qxF -- "$line" "$ROOT/docs/user-guide.md" || fail "DIST-02: hướng dẫn thiếu dòng lệnh cài từ kho '$line' (tools/release/check-repo-install.sh)"
        n=$((n + 1))
    done < <(grep -E ' # doc$' "$ROOT/tools/release/check-repo-install.sh")
    [[ "$n" -ge 7 ]] || fail "DIST-02: check-repo-install.sh chỉ có $n dòng '# doc' (mong đợi ≥ 7)"
    # Âm: một lệnh không có trong hướng dẫn phải bị bắt (gate không được luôn xanh).
    grep -qxF -- "sudo dnf copr enable -y hunglinhpt/khong-co" "$ROOT/docs/user-guide.md" && fail "DIST-02: kiểm âm hỏng"
    # Tên kho trong hướng dẫn/README phải là kho thật mà workflow đẩy lên.
    grep -q "LAUNCHPAD_PPA || 'hunglinhpt/textvn'" "$ROOT/.github/workflows/distro-publish.yml" \
        || fail "DIST-02: PPA mặc định của distro-publish.yml không còn là hunglinhpt/textvn"
    local r
    for r in $(grep -oE 'textvn/(openSUSE_[A-Za-z0-9._]+|SLE_[0-9A-Z_]+|Debian_[0-9]+)' "$ROOT/docs/user-guide.md" "$ROOT/README.md" "$ROOT/docs/enterprise-deployment.md" | sed 's:.*textvn/::' | sort -u) \
             $(grep -oE '`(openSUSE_[A-Za-z0-9._]+|SLE_[0-9A-Z_]+|Debian_[0-9]+)`' "$ROOT/docs/user-guide.md" | tr -d '`' | sort -u); do
        grep -qE "(^|\")$r " "$ROOT/tools/release/publish-obs.sh" || fail "DIST-02: hướng dẫn nhắc kho OBS '$r' nhưng publish-obs.sh không đẩy lên kho đó"
    done
    # --- DIST-03 (E207): check-repo-install.sh chạy trong ảnh distro tối giản (openSUSE không có
    # findutils/which/file) ⇒ không gọi các lệnh đó; addon kiểm qua danh sách tệp của gói.
    local dist03_re='(^|[;&|(]|then|do|\$\()[[:space:]]*(find|xargs|which|file|locate)[[:space:]]'
    grep -vE '^[[:space:]]*#' "$ROOT/tools/release/check-repo-install.sh" | grep -qE "$dist03_re" \
        && fail "DIST-03: check-repo-install.sh gọi find/xargs/which/file/locate — ảnh openSUSE tối giản không có (E207)"
    grep -q 'rpm -ql textvn' "$ROOT/tools/release/check-repo-install.sh" && grep -q 'dpkg-query -L textvn' "$ROOT/tools/release/check-repo-install.sh" \
        || fail "DIST-03: check-repo-install.sh phải kiểm addon Fcitx5 qua rpm -ql / dpkg-query -L của gói textvn"
    printf '    find /usr/lib* -name x | grep -q .\n' | grep -qE "$dist03_re" || fail "DIST-03: kiểm âm hỏng (không bắt được find)"
    printf '    files="$(rpm -ql textvn)"\n' | grep -qE "$dist03_re" && fail "DIST-03: kiểm biên hỏng (bắt nhầm rpm -ql)"
    printf '    so="$(grep -E /fcitx5/libtextvn-fcitx5.so <<<x)"\n' | grep -qE "$dist03_re" && fail "DIST-03: kiểm biên hỏng (bắt nhầm chữ fcitx5/file trong đường dẫn)"
    # Tên gói trong hướng dẫn khớp đúng tên tài sản release.yml kiểm (linux-x86_64 / linux-aarch64 / linux-riscv64).
    for a in x86_64 aarch64 riscv64; do
        grep -q "TextVN-\*-linux-$a.tar.gz" "$ROOT/.github/workflows/release.yml" || fail "E194: release.yml không còn tài sản linux-$a"
        grep -q "TextVN-<phiên bản>-linux-$a.tar.gz" "$ROOT/docs/user-guide.md" || fail "E194: hướng dẫn thiếu gói linux-$a"
    done

    rm -rf "$t"
    echo "PASS đơn vị: E193 gói sai hệ điều hành / OS 32-bit / musl / glibc cũ báo đúng mã và chỉ đúng gói; DIST-02 lệnh cài từ kho khớp hướng dẫn; DIST-03 không phụ thuộc findutils"
}
export -f unit_e193_pkg_fit

# PPA-01 (E208): upload PPA thử lại khi FTP Launchpad trả 550; hết lượt ⇒ đỏ.
unit_ppa01_upload_retry() {
    local t; t="$(mktemp -d)"
    local up="$ROOT/tools/release/ppa-upload.sh"
    : > "$t/x_source.changes"
    cat > "$t/fake-dput" <<'FAKE'
#!/usr/bin/env bash
n=$(( $(cat "$FAKE_DIR/calls" 2>/dev/null || echo 0) + 1 )); echo "$n" > "$FAKE_DIR/calls"
echo "$*" >> "$FAKE_DIR/args"
[[ "$n" -gt "${FAKE_FAIL_FIRST:-0}" ]]
FAKE
    chmod +x "$t/fake-dput"
    run_up() { : > "$t/args"; printf 0 > "$t/calls"; FAKE_DIR="$t" DPUT="$t/fake-dput" PPA_UPLOAD_BACKOFF="0" "$@"; }
    # Dương: lỗi 2 lần rồi được ⇒ 0, gọi đúng 3 lần, có -f và ppa:<owner/ppa>.
    run_up env FAKE_FAIL_FIRST=2 bash "$up" o/p "$t/x_source.changes" >/dev/null || fail "PPA-01: lỗi 2 lần rồi được mà vẫn đỏ"
    [[ "$(cat "$t/calls")" == 3 ]] || fail "PPA-01: mong 3 lần gọi dput, có $(cat "$t/calls")"
    grep -qx -- "-f ppa:o/p $t/x_source.changes" "$t/args" || fail "PPA-01: dput thiếu -f hoặc sai đích: $(head -1 "$t/args")"
    # Âm: luôn lỗi ⇒ đỏ sau đúng PPA_UPLOAD_TRIES lần.
    run_up env FAKE_FAIL_FIRST=99 PPA_UPLOAD_TRIES=3 bash "$up" o/p "$t/x_source.changes" >/dev/null 2>&1 && fail "PPA-01: luôn lỗi mà vẫn xanh"
    [[ "$(cat "$t/calls")" == 3 ]] || fail "PPA-01: luôn lỗi phải dừng sau 3 lần, gọi $(cat "$t/calls")"
    # Biên: 1 lượt ⇒ 1 lần gọi; lần đầu được ⇒ 1 lần gọi; 0 lượt / thiếu tệp ⇒ mã 2, không gọi dput.
    run_up env FAKE_FAIL_FIRST=99 PPA_UPLOAD_TRIES=1 bash "$up" o/p "$t/x_source.changes" >/dev/null 2>&1 && fail "PPA-01: 1 lượt lỗi mà xanh"
    [[ "$(cat "$t/calls")" == 1 ]] || fail "PPA-01: 1 lượt phải gọi 1 lần"
    run_up env FAKE_FAIL_FIRST=0 bash "$up" o/p "$t/x_source.changes" >/dev/null || fail "PPA-01: được ngay mà đỏ"
    [[ "$(cat "$t/calls")" == 1 ]] || fail "PPA-01: được ngay mà vẫn gọi lại"
    local rc=0; run_up env PPA_UPLOAD_TRIES=0 bash "$up" o/p "$t/x_source.changes" >/dev/null 2>&1 || rc=$?
    [[ "$rc" == 2 && "$(cat "$t/calls")" == 0 ]] || fail "PPA-01: PPA_UPLOAD_TRIES=0 phải trả 2 và không gọi dput (rc=$rc)"
    rc=0; run_up bash "$up" o/p "$t/khong-co_source.changes" >/dev/null 2>&1 || rc=$?
    [[ "$rc" == 2 && "$(cat "$t/calls")" == 0 ]] || fail "PPA-01: thiếu tệp .changes phải trả 2 (rc=$rc)"
    # Gate: workflow upload qua ppa-upload.sh, không gọi dput trần.
    grep -q 'bash tools/release/ppa-upload.sh "$PPA" "$c"' "$ROOT/.github/workflows/distro-publish.yml" || fail "PPA-01: distro-publish.yml không upload qua ppa-upload.sh"
    grep -E '^[[:space:]]+dput ' "$ROOT/.github/workflows/distro-publish.yml" && fail "PPA-01: distro-publish.yml còn gọi dput trần (không thử lại)"
    rm -rf -- "${t:?}"
    echo "PASS đơn vị: PPA-01 upload PPA thử lại khi Launchpad lỗi tạm, hết lượt thì đỏ"
}
export -f unit_ppa01_upload_retry

bash -c unit_activation
bash -c unit_ibus_component
bash -c unit_fcitx5_absent
bash -c unit_system_root
bash -c unit_e64_ubuntu22_guards
bash -c unit_e69_deps_conflicts_diag
bash -c unit_e185_arch_mismatch
bash -c unit_e193_pkg_fit
bash -c unit_ppa01_upload_retry

for fw in ibus fcitx5; do
    dbus-run-session -- bash -c "scenario_install $fw" 2> >(grep -v 'fd limit' >&2)
    dbus-run-session -- bash -c "scenario_portable $fw" 2> >(grep -v 'fd limit' >&2)
done
echo "== Gói Linux: 4/4 kịch bản PASS (cài + chạy ngay × IBus + Fcitx5) + kiểm thử đơn vị (kích hoạt, component IBus, chưa có Fcitx5, --system)"
