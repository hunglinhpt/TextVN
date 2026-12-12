#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# TextVN — chạy ngay từ thư mục giải nén, KHÔNG cài gì vào hệ thống.
#
#   ./textvn-portable.sh            # bật TextVN cho phiên đăng nhập hiện tại
#   ./textvn-portable.sh stop       # trả IBus/Fcitx5 về như cũ
#   ./textvn-portable.sh status
#
# Tuỳ chọn: --ibus / --fcitx5 (mặc định: framework đang chạy; cả hai thì ưu tiên Fcitx5),
#           --install-deps / --no-install-deps, --force (bỏ qua cảnh báo xung đột IME đang chạy).
# Cách hoạt động: sinh component/addon trỏ vào thư mục này trong $XDG_RUNTIME_DIR, rồi khởi
# động lại IBus (IBUS_COMPONENT_PATH) hoặc Fcitx5 (FCITX_ADDON_DIRS + XDG_DATA_DIRS).
# Không có gì tồn tại qua lần đăng xuất; cấu hình ở ~/.config/TextVN dùng chung với bản cài.

if [[ "${BASH_SOURCE[0]}" != "$0" ]]; then
    echo "✗ Không dùng 'source' hay '.' với textvn-portable.sh (sẽ đóng terminal). Hãy chạy trực tiếp: ./textvn-portable.sh" >&2
    return 1
fi

set -euo pipefail

PKG_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
# shellcheck source=packaging/linux/textvn-common.sh
. "$PKG_DIR/textvn-common.sh"
# E193: tarball Linux chạy nhầm trên macOS/Windows → chỉ đúng gói ngay, trước mọi bước khác.
tv_check_host_os "$PKG_DIR" || exit 1

ACTION=start
FW=""
DEP_MODE=ask
FORCE=0
while [[ $# -gt 0 ]]; do
    case "$1" in
        start|stop|status) ACTION="$1" ;;
        --ibus) FW=ibus ;;
        --fcitx5) FW=fcitx5 ;;
        --install-deps) DEP_MODE=auto ;;
        --no-install-deps) DEP_MODE=check ;;
        --force) FORCE=1 ;;
        -h|--help) sed -n '3,14p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) tv_err "Tuỳ chọn không hợp lệ: $1"; exit 1 ;;
    esac
    shift
done

if [[ "$ACTION" == start ]]; then
    tv_ensure_linux_deps "$PKG_DIR" "$DEP_MODE" "$FW" || exit 1
else
    tv_check_package "$PKG_DIR" || exit 1
fi

RUNTIME="${XDG_RUNTIME_DIR:-/tmp}/textvn-portable-$(id -u)"
MARK="$RUNTIME/active"
RECOVERY="$RUNTIME/recovery"

runtime_put() { # <filename> <one-line value>
    printf '%s\n' "$2" > "$RUNTIME/$1"
}

runtime_get() { # <filename>
    sed -n '1p' "$RUNTIME/$1" 2>/dev/null
}

snapshot_manager_environment() { # <VARIABLE>
    local key="$1" all value
    if ! tv_systemd_user_ok; then
        runtime_put "manager-$key" unavailable
        return 0
    fi
    all="$(systemctl --user show-environment)"
    if printf '%s\n' "$all" | grep -q "^${key}="; then
        value="$(printf '%s\n' "$all" | sed -n "s/^${key}=//p" | head -n1)"
        {
            printf 'set\n'
            printf '%s\n' "$value"
        } > "$RUNTIME/manager-$key"
    else
        runtime_put "manager-$key" unset
    fi
}

restore_manager_environment() { # <VARIABLE>
    local key="$1" state value
    [[ -f "$RUNTIME/manager-$key" ]] || return 0
    state="$(runtime_get "manager-$key")"
    case "$state" in
        unavailable|"") return 0 ;;
        set)
            value="$(sed -n '2p' "$RUNTIME/manager-$key")"
            systemctl --user set-environment "$key=$value"
            ;;
        unset) systemctl --user unset-environment "$key" ;;
        *) tv_err "Snapshot môi trường portable không hợp lệ cho $key."; return 1 ;;
    esac
}

snapshot_portable_state() { # <ibus|fcitx5>
    local fw="$1" process key value was_running=0
    case "$fw" in
        ibus) process=ibus-daemon; key=IBUS_COMPONENT_PATH ;;
        fcitx5) process=fcitx5; key=FCITX_ADDON_DIRS ;;
        *) return 1 ;;
    esac
    tv_running "$process" && was_running=1
    runtime_put framework "$fw"
    runtime_put package "$PKG_DIR"
    runtime_put was-running "$was_running"
    snapshot_manager_environment "$key"
    value="$(tv_process_environment "$process" "$key" || true)"
    runtime_put "original-$fw-environment" "$value"
    # Nếu shell bị ngắt giữa takeover và ghi `active`, lần sau vẫn có đường
    # khôi phục thay vì coi thư mục runtime là rác và xóa mất snapshot.
    runtime_put recovery "$fw"
}

session_framework() {
    local fw
    if [[ -f "$MARK" ]]; then
        fw="$(cat "$MARK")"
    else
        fw="$(cat "$RECOVERY")"
    fi
    case "$fw" in ibus|fcitx5) printf '%s\n' "$fw" ;;
        *) tv_err "Marker portable không hợp lệ."; return 1 ;;
    esac
}

restore_ibus() {
    local mode was original pid comm i force_rep
    mode="$(runtime_get ibus-mode || true)"
    if [[ "$mode" == live ]]; then
        # E67: chế độ live-register (GNOME Wayland RHEL 8.10 / Ubuntu 22.04) —
        # chỉ dừng tiến trình textvn-ibus-engine đã khởi chạy, KHÔNG đụng ibus-daemon.
        pid="$(runtime_get ibus-engine.pid || true)"
        if [[ -n "$pid" && -r "/proc/$pid/comm" ]]; then
            comm="$(cat "/proc/$pid/comm" 2>/dev/null || true)"
            if [[ "$comm" == textvn-ibus-eng* ]]; then
                kill -TERM "$pid" 2>/dev/null || true
                for i in $(seq 1 30); do
                    kill -0 "$pid" 2>/dev/null || break
                    sleep 0.1
                done
                if kill -0 "$pid" 2>/dev/null; then
                    kill -KILL "$pid" 2>/dev/null || true
                fi
            fi
        fi
        return 0
    fi
    was="$(runtime_get was-running)"
    original="$(runtime_get original-ibus-environment)"
    force_rep="$(runtime_get force-replace || true)"
    case "$was" in
        0)
            tv_stop_ibus
            restore_manager_environment IBUS_COMPONENT_PATH
            ;;
        1)
            # Khôi phục biến manager trước khi restart unit; fallback không dùng
            # manager nhận đúng biến môi trường của daemon trước portable.
            restore_manager_environment IBUS_COMPONENT_PATH
            TV_SKIP_MANAGER_ENV=1 TV_FORCE_IBUS_REPLACE="${force_rep:-0}" tv_restart_ibus "$original"
            ;;
        *) tv_err "Không đọc được trạng thái IBus trước portable."; return 1 ;;
    esac
}

restore_fcitx5() {
    local was original profile_action=""
    was="$(runtime_get was-running)"
    original="$(runtime_get original-fcitx5-environment)"
    [[ -f "$RUNTIME/fcitx-profile-added" ]] && profile_action=remove
    case "$was" in
        0)
            tv_stop_fcitx5
            [[ -z "$profile_action" ]] || tv_deactivate_fcitx5
            restore_manager_environment FCITX_ADDON_DIRS
            ;;
        1)
            restore_manager_environment FCITX_ADDON_DIRS
            TV_SKIP_MANAGER_ENV=1 tv_restart_fcitx5 "$original" "" "$profile_action"
            ;;
        *) tv_err "Không đọc được trạng thái Fcitx5 trước portable."; return 1 ;;
    esac
}

restore_portable_state() {
    case "$1" in
        ibus) restore_ibus ;;
        fcitx5) restore_fcitx5 ;;
        *) return 1 ;;
    esac
}

fcitx5_has_textvn() { # 0 = đã nạp IM textvn, 1 = chưa, 2 = không có công cụ DBus để kiểm
    local out=""
    # Không có tiến trình → đừng gọi DBus: gọi tới org.fcitx.Fcitx5 sẽ DBus-activate
    # một Fcitx5 mới (không có addon portable).
    tv_running fcitx5 || return 1
    if command -v gdbus >/dev/null 2>&1; then
        out="$(gdbus call --session --dest org.fcitx.Fcitx5 --object-path /controller \
            --method org.fcitx.Fcitx.Controller1.AvailableInputMethods 2>/dev/null)" || return 1
    elif command -v dbus-send >/dev/null 2>&1; then
        out="$(dbus-send --session --print-reply --dest=org.fcitx.Fcitx5 /controller \
            org.fcitx.Fcitx.Controller1.AvailableInputMethods 2>/dev/null)" || return 1
    else
        return 2
    fi
    grep -qE "['\"]textvn['\"]" <<< "$out"
}

rollback_start() { # <framework> <message>
    local fw="$1" message="$2"
    printf '%s\n' "$fw" > "$RECOVERY"
    if restore_portable_state "$fw"; then
        rm -rf -- "$RUNTIME"
    else
        tv_err "Khôi phục phiên trước portable chưa xong; chạy '$0 stop' để thử lại."
    fi
    tv_err "$message"
    exit 1
}

prepare_runtime() {
    if [[ -e "$RUNTIME" || -L "$RUNTIME" ]]; then
        if [[ -L "$RUNTIME" || ! -d "$RUNTIME" || ! -O "$RUNTIME" ]]; then
            tv_err "$RUNTIME không thuộc về bạn hoặc không phải thư mục — dừng lại vì an toàn."
            exit 1
        fi
        # Không tự xóa nội dung không có marker: có thể là dữ liệu của phiên
        # portable cũ/corrupt hoặc file người dùng. Chỉ rmdir nếu trống.
        if ! rmdir -- "$RUNTIME" 2>/dev/null; then
            tv_err "$RUNTIME có dữ liệu chưa rõ nguồn gốc; kiểm tra thủ công trước khi bật portable."
            exit 1
        fi
    fi
    mkdir -p -m 0700 "$RUNTIME"
    if [[ -L "$RUNTIME" || ! -d "$RUNTIME" || ! -O "$RUNTIME" ]]; then
        tv_err "$RUNTIME không thuộc về bạn — dừng lại vì an toàn."
        exit 1
    fi
    chmod 0700 "$RUNTIME"
}

# Marker liên kết phiên với đúng thư mục portable đã tạo nó. Bản giải nén thứ
# hai chỉ được xem trạng thái, không được dừng/restart IME của bản thứ nhất.
if [[ -f "$MARK" || -f "$RECOVERY" ]]; then
    MARK_FW="$(session_framework)" || exit 1
    MARK_PACKAGE="$(runtime_get package)"
    [[ -n "$MARK_PACKAGE" ]] || { tv_err "Thiếu nguồn gốc của phiên portable; không tự ý sửa IME."; exit 1; }
    if [[ "$ACTION" == status ]]; then
        if [[ -f "$RECOVERY" ]]; then
            tv_err "TextVN portable cần khôi phục phiên $MARK_FW từ $MARK_PACKAGE."
        else
            tv_ok "TextVN portable đang bật với $MARK_FW (từ $MARK_PACKAGE)."
        fi
        exit 0
    fi
    [[ "$MARK_PACKAGE" == "$PKG_DIR" ]] || {
        tv_err "Phiên portable đang thuộc $MARK_PACKAGE; dùng chính thư mục đó để dừng an toàn."
        exit 1
    }
    if [[ -n "$FW" && "$FW" != "$MARK_FW" ]]; then
        tv_err "Marker portable đang dùng $MARK_FW, không phải $FW."
        exit 1
    fi
    if [[ "$ACTION" == stop ]]; then
        restore_portable_state "$MARK_FW"
        rm -rf -- "$RUNTIME"
        tv_ok "Đã tắt TextVN portable và khôi phục phiên trước đó."
        exit 0
    fi
    [[ -f "$RECOVERY" ]] && {
        tv_err "Phiên trước chưa khôi phục xong; chạy '$0 stop' trước khi bật lại."
        exit 1
    }
    tv_ok "TextVN portable đã đang bật ($MARK_FW)."
    exit 0
fi

# `status`/`stop` không được đoán framework: một thư mục portable chưa từng bật
# không có quyền khởi động lại IBus/Fcitx hoặc sửa profile của bản cài thường.
if [[ "$ACTION" == status ]]; then
    echo "TextVN portable đang tắt."
    exit 0
fi
if [[ "$ACTION" == stop ]]; then
    tv_ok "TextVN portable đã tắt (không có phiên portable đang hoạt động)."
    exit 0
fi

if [[ -z "$FW" ]]; then
    if tv_running fcitx5 && tv_fcitx5_abi_ok "$PKG_DIR"; then
        FW=fcitx5
    elif tv_running ibus-daemon && tv_ibus_abi_ok "$PKG_DIR"; then
        FW=ibus
    elif command -v fcitx5 >/dev/null 2>&1 && tv_fcitx5_abi_ok "$PKG_DIR"; then
        FW=fcitx5
    elif command -v ibus-daemon >/dev/null 2>&1 && tv_ibus_abi_ok "$PKG_DIR"; then
        FW=ibus
    else
        tv_err "Không thấy IBus hay Fcitx5 khả dụng (hoặc thiếu thư viện runtime)."
        tv_err "  • RHEL 8/9 / Rocky / Alma / Fedora : sudo dnf install -y ibus ibus-libs gtk3"
        tv_err "  • SLES 15 / openSUSE Leap          : sudo zypper install -y ibus libibus-1_0-5 gtk3"
        tv_err "  • Ubuntu / Debian / Mint           : sudo apt install -y ibus libibus-1.0-5"
        tv_err "  • Arch / Manjaro                   : sudo pacman -S ibus (hoặc fcitx5)"
        exit 1
    fi
fi
if [[ "$FW" == ibus ]] && ! tv_ibus_abi_ok "$PKG_DIR"; then
    err="$("$PKG_DIR/lib/textvn/textvn-ibus-engine" --check-abi 2>&1 >/dev/null || true)"
    tv_err "Engine IBus không nạp được trên máy này: ${err:-thiếu libibus}"
    exit 1
fi
if [[ "$FW" == fcitx5 ]] && ! tv_fcitx5_abi_ok "$PKG_DIR"; then
    err="$("$PKG_DIR/bin/textvn" check-dlopen "$PKG_DIR/lib/textvn/fcitx5/libtextvn-fcitx5.so" 2>&1 || true)"
    tv_err "Addon Fcitx5 không nạp được trên máy này: ${err:-thiếu libFcitx5Core}"
    tv_err "Thử dùng IBus ('./textvn-portable.sh --ibus') hoặc dựng từ nguồn ('./scripts/install_linux.sh')."
    exit 1
fi
if [[ "$FW" == fcitx5 ]] && tv_fcitx5_is_kwin_wayland; then
    tv_err "[E_KWIN_WAYLAND] KDE Plasma Wayland đang quản lý Fcitx5 trực tiếp qua WAYLAND_SOCKET — bản portable không thể restart fcitx5 mà không ngắt bàn phím ảo."
    tv_err "Hãy cài đặt bằng './install.sh' (hoặc dùng IBus: './textvn-portable.sh --ibus')."
    tv_diag_log ERROR E_KWIN_WAYLAND "Refused portable fcitx5 restart on KDE Plasma Wayland"
    tv_print_report_hint "$PKG_DIR/bin/textvn"
    exit 1
fi

CONFLICT_RC=0
tv_check_ime_conflicts "$FW" || CONFLICT_RC=$?
if [[ "$CONFLICT_RC" == 2 && "$FORCE" != 1 ]]; then
    tv_err "Dừng khởi động portable để tránh xung đột với bộ gõ cũ đang chạy (xem hướng dẫn thoát ở trên, hoặc thêm '--force' để ép chạy)."
    tv_print_report_hint "$PKG_DIR/bin/textvn"
    exit 1
fi

prepare_runtime
SETTINGS="$PKG_DIR/bin/textvn-settings"

# Icon hicolor vào XDG data của phiên: engine panel (thuộc cây ibus-daemon/
# fcitx5, kế thừa XDG_DATA_DIRS dưới đây) và textvn-settings resolve được
# "textvn_v" thay vì rơi về icon mặc định. Giới hạn đã biết: GNOME Shell tự vẽ
# panel theo XDG_DATA_DIRS của shell session — icon portable không hiện ở đó
# (chỉ bản `./install.sh` cài vào ~/.local/share mới có); đây là lựa chọn thiết
# kế của portable: không ghi gì vào thư mục bền của người dùng.
mkdir -p "$RUNTIME/data/icons"
cp -R "$PKG_DIR/share/icons/." "$RUNTIME/data/icons/"
# cp -R sao chép cả mode nguồn — gói portable có thể là thư mục CHỈ ĐỌC
# (kịch bản chuẩn, harness chmod -R a-w): không trả quyền ghi cho cây thì
# `stop` rm -rf không unlink được (thư mục cha thiếu w).
chmod -R u+w "$RUNTIME/data/icons"

if [[ "$FW" == ibus ]]; then
    [[ -x "$PKG_DIR/lib/textvn/textvn-ibus-engine" ]] || { tv_err "Gói không có engine IBus."; exit 1; }
    snapshot_portable_state ibus
    if tv_ibus_needs_live_register; then
        # E67: GNOME Wayland không có systemd IBus unit (RHEL 8.10 GNOME 3.32, Ubuntu 22.04 GNOME 42):
        # đăng ký component sống qua ibus_bus_register_component() mà KHÔNG restart ibus-daemon
        # (giữ nguyên socket Wayland IM và không đóng terminal).
        runtime_put ibus-mode live
        rm -f -- "$RUNTIME/live.ready"
        XDG_DATA_DIRS="$RUNTIME/data:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}" \
            nohup "$PKG_DIR/lib/textvn/textvn-ibus-engine" --setup "$SETTINGS" --ready-file "$RUNTIME/live.ready" </dev/null >/dev/null 2>&1 &
        eng_pid=$!
        disown "$eng_pid" 2>/dev/null || true
        runtime_put ibus-engine.pid "$eng_pid"
    else
        runtime_put ibus-mode component
        [[ "${TV_FORCE_IBUS_REPLACE:-0}" == 1 ]] && runtime_put force-replace 1
        mkdir -p "$RUNTIME/ibus/component"
        tv_ibus_component "$PKG_DIR" "$PKG_DIR/lib/textvn/textvn-ibus-engine" "$SETTINGS" \
            > "$RUNTIME/ibus/component/textvn.xml"
        # Icon "textvn_v" resolve được cho cây tiến trình ibus-daemon khởi động lại
        # bên dưới (nhánh systemd dùng IBUS_COMPONENT_PATH riêng, nhánh fallback kế
        # thừa env này).
        XDG_DATA_DIRS="$RUNTIME/data:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}" \
            tv_restart_ibus "$RUNTIME/ibus/component:/usr/share/ibus/component" ||
            rollback_start ibus "Không thể khởi động lại IBus cho TextVN portable."
    fi
    # Bắt buộc: daemon đã nạp engine TextVN — chế độ live kiểm file ready do engine ghi
    # ngay sau ibus_bus_register_component() thành công (vì IBus 1.5.19 lưu component live
    # trong register_engine_list, không hiện trong `ibus list-engine`); chế độ component
    # kiểm `ibus list-engine`.
    registered=0
    if [[ "$(runtime_get ibus-mode || true)" == live ]]; then
        for _ in $(seq 1 50); do
            if ! kill -0 "${eng_pid:-0}" 2>/dev/null; then
                break
            fi
            if [[ -f "$RUNTIME/live.ready" ]]; then
                registered=1
                break
            fi
            sleep 0.2
        done
    else
        for _ in 1 2 3 4 5 6 7 8 9 10; do
            if ibus list-engine 2>/dev/null | grep -qw textvn; then
                registered=1
                break
            fi
            sleep 1
        done
    fi
    if [[ "$registered" != 1 ]]; then
        rollback_start ibus "IBus không nạp được engine TextVN; không đánh dấu phiên portable là thành công."
    fi
    # Chọn TextVN cho phiên này (không sửa danh sách bộ gõ lâu dài) — best-effort:
    # phiên không có ô nhập đang focus (headless/CI) hoặc GNOME tự quản input
    # source có thể từ chối `ibus engine` dù TextVN vẫn chọn được từ menu bộ gõ.
    if ibus engine textvn >/dev/null 2>&1 && [[ "$(ibus engine 2>/dev/null)" == textvn ]]; then
        tv_ok "Đã chọn TextVN cho phiên này."
    else
        tv_say "IBus đã nạp TextVN — chọn TextVN trong menu bộ gõ nếu chưa tự chuyển."
    fi
else
    [[ -f "$PKG_DIR/lib/textvn/fcitx5/libtextvn-fcitx5.so" ]] || { tv_err "Gói không có addon Fcitx5."; exit 1; }
    snapshot_portable_state fcitx5
    mkdir -p "$RUNTIME/data/fcitx5/addon" "$RUNTIME/data/fcitx5/inputmethod"
    cp "$PKG_DIR/share/fcitx5/addon/textvn.conf" "$RUNTIME/data/fcitx5/addon/"
    cp "$PKG_DIR/share/fcitx5/inputmethod/textvn.conf" "$RUNTIME/data/fcitx5/inputmethod/"
    sys="$(tv_fcitx5_system_addon_dir)"
    # Kèm thư mục addon gốc của Fcitx5 (hoặc mọi ứng viên khi không dò ra): biến này
    # thay thế thư mục mặc định, thiếu nó Fcitx5 mất keyboard/frontend (R2-45).
    addon_dirs="$(tv_fcitx5_env_addon_dirs "$PKG_DIR/lib/textvn/fcitx5" "$sys")"
    was_running="$(runtime_get was-running)"
    profile_action=add
    if grep -qx 'Name=textvn' "$(tv_fcitx5_profile)" 2>/dev/null; then
        profile_action=""
    else
        : > "$RUNTIME/fcitx-profile-added"
    fi
    tv_restart_fcitx5 "$addon_dirs" "$RUNTIME/data" "$profile_action" ||
        rollback_start fcitx5 "Không thể khởi động lại Fcitx5 cho TextVN portable."
    if [[ "$was_running" == 0 ]]; then
        FCITX_ADDON_DIRS="$addon_dirs" \
            XDG_DATA_DIRS="$RUNTIME/data:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}" \
            setsid fcitx5 -d >/dev/null 2>&1 || true
        sleep 1
    fi
    # Bắt buộc: Fcitx5 đã nạp IM textvn (Controller1.AvailableInputMethods — cùng
    # interface e2e dùng). Không có gdbus/dbus-send thì không kiểm được → bỏ qua.
    registered=0
    for _ in 1 2 3 4 5 6 7 8 9 10; do
        rc=0
        fcitx5_has_textvn || rc=$?
        if [[ "$rc" == 0 || "$rc" == 2 ]]; then
            registered=1
            break
        fi
        sleep 1
    done
    if [[ "$registered" != 1 ]]; then
        rollback_start fcitx5 "Fcitx5 không nạp được TextVN; không đánh dấu phiên portable là thành công."
    fi
    # Chuyển IM hiện tại — best-effort như IBus: phiên không có ô nhập đang focus
    # (headless/CI) từ chối `fcitx5-remote -s` dù TextVN chọn được từ menu.
    if command -v fcitx5-remote >/dev/null 2>&1 && fcitx5-remote -s textvn >/dev/null 2>&1 &&
        fcitx5-remote -n 2>/dev/null | grep -qi '^textvn$'; then
        tv_ok "Đã chọn TextVN cho phiên này."
    else
        tv_say "Fcitx5 đã nạp TextVN — chọn TextVN trong menu bộ gõ nếu chưa tự chuyển."
    fi
fi
echo "$FW" > "$MARK"
rm -f -- "$RECOVERY"

tv_ok "TextVN đang chạy từ $PKG_DIR ($FW) — không cài gì vào hệ thống."
echo "  • Bật/tắt tiếng Việt: nhấn rồi nhả Ctrl + Shift (hoặc Ctrl + Shift + Space)."
[[ -x "$SETTINGS" ]] && echo "  • Bảng điều khiển: $SETTINGS"
echo "  • Tắt bản portable: $0 stop   (đăng xuất cũng tự tắt)."
