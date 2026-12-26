#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# TextVN — gỡ bản đã cài bằng install.sh (đọc install-manifest.txt, gỡ đúng file đã cài).
#
#   ~/.local/share/textvn/uninstall.sh          # bản cài per-user
#   sudo /usr/share/textvn/uninstall.sh         # bản cài hệ thống
#
# Tuỳ chọn: --prefix DIR (mặc định: thư mục cài chứa script này), --no-restart,
#           --purge (xoá luôn cấu hình ~/.config/TextVN và nhật ký — mặc định GIỮ LẠI),
#           --replace (install.sh dùng khi thay bản cũ: chỉ gỡ tệp cài đặt, giữ TextVN trong
#           danh sách bộ gõ và không khởi động lại IBus/Fcitx5).

if [[ "${BASH_SOURCE[0]}" != "$0" ]]; then
    echo "✗ Không dùng 'source' hay '.' với uninstall.sh (sẽ đóng terminal). Hãy chạy trực tiếp: ./uninstall.sh" >&2
    return 1
fi

set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=packaging/linux/textvn-common.sh
. "$HERE/textvn-common.sh"

PREFIX=""
RESTART=1
PURGE=0
REPLACE=0
while [[ $# -gt 0 ]]; do
    case "$1" in
        --prefix) PREFIX="${2:?--prefix cần thư mục}"; shift ;;
        --user) PREFIX="$HOME/.local" ;;
        --system) PREFIX=/usr ;;
        --no-restart) RESTART=0 ;;
        --purge) PURGE=1 ;;
        --replace) REPLACE=1; RESTART=0 ;;
        -h|--help) sed -n '3,11p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) tv_err "Tuỳ chọn không hợp lệ: $1"; exit 1 ;;
    esac
    shift
done
# Script nằm ở <prefix>/share/textvn/ khi đã cài.
[[ -z "$PREFIX" ]] && PREFIX="$(cd "$HERE/../.." && pwd)"
[[ "$PREFIX" == / ]] || PREFIX="${PREFIX%/}"
MANIFEST="$PREFIX/share/textvn/install-manifest.txt"
if [[ ! -f "$MANIFEST" ]]; then
    tv_err "Không tìm thấy $MANIFEST — TextVN chưa được cài ở $PREFIX?"
    exit 1
fi
if [[ ! -w "$MANIFEST" ]]; then
    tv_err "Không có quyền gỡ ở $PREFIX (bản cài hệ thống cần sudo)."
    exit 1
fi

[[ "$REPLACE" == 1 ]] && PURGE=0

tv_say "Gỡ TextVN khỏi $PREFIX"
had_ibus=0
had_fcitx5=0
grep -q '/ibus/component/textvn.xml$' "$MANIFEST" && had_ibus=1
grep -q 'libtextvn-fcitx5.so$' "$MANIFEST" && had_fcitx5=1

# Danh sách bộ gõ (gsettings, profile Fcitx5), daemon IBus/Fcitx5 và cấu hình là của
# TỪNG người dùng. Dưới root (sudo, bản cài hệ thống) mọi bước đó chỉ chạm vào root
# — HOME=/root, không có session bus — mà vẫn báo thành công (R2-54): bỏ qua, in
# lệnh để người dùng tự chạy trong phiên của mình.
PER_USER_STEPS=1
[[ $EUID -eq 0 ]] && PER_USER_STEPS=0
ENV_FILE=""
if [[ "$PER_USER_STEPS" == 1 ]]; then
    if [[ "$REPLACE" == 1 ]]; then
        # Chạy qua sudo thì XDG_CONFIG_HOME của phiên không còn: lấy lại từ manifest, chỉ nhận
        # đường dẫn nằm trong HOME.
        old_env="$(grep -m1 '/environment\.d/60-textvn\.conf$' "$MANIFEST" || true)"
        if [[ "$old_env" == "$HOME"/* && "$old_env" != *"/../"* ]]; then
            export XDG_CONFIG_HOME="${old_env%/environment.d/60-textvn.conf}"
        fi
    fi
    ENV_FILE="${XDG_CONFIG_HOME:-$HOME/.config}/environment.d/60-textvn.conf"
fi

# Bỏ khỏi danh sách bộ gõ trước — đối xứng với tv_activate_ibus của install.sh
# (chỉ chạy khi không phải root, như install.sh).
[[ "$REPLACE" == 0 && "$PER_USER_STEPS" == 1 && "$had_ibus" == 1 ]] && tv_deactivate_ibus

# Manifest là dữ liệu trên đĩa, không phải danh sách lệnh xoá được tin cậy. Chỉ
# gỡ các path install.sh có thể đã tạo; một manifest hỏng không được phép xoá
# file bất kỳ của người dùng hay của hệ thống.
while IFS= read -r f; do
    [[ -n "$f" ]] || continue
    if tv_textvn_install_path "$PREFIX" "$f" "$ENV_FILE"; then
        rm -f -- "$f"
    else
        tv_err "Bỏ qua path không thuộc TextVN trong manifest: $f"
    fi
done < "$MANIFEST"
for d in "$PREFIX/lib/textvn/fcitx5" "$PREFIX/lib/textvn" "$PREFIX/share/textvn" \
         "$PREFIX/share/doc/textvn"; do
    rmdir "$d" 2>/dev/null || true
done

if [[ "$PER_USER_STEPS" == 0 ]]; then
    if [[ "$had_ibus" == 1 && "$PREFIX" == /usr ]] && command -v ibus >/dev/null 2>&1; then
        env -u IBUS_COMPONENT_PATH ibus write-cache --system >/dev/null 2>&1 || true
    fi
    if [[ "$REPLACE" == 1 ]]; then
        tv_ok "Đã gỡ bản cũ ở $PREFIX."
        exit 0
    fi
    tv_say "Chạy bằng root: KHÔNG sửa danh sách bộ gõ, daemon hay cấu hình của người dùng."
    echo "  Mỗi người dùng chạy trong phiên của mình (không dùng sudo):"
    [[ "$had_ibus" == 1 ]] &&
        echo "    • IBus  : bỏ 'TextVN' trong Cài đặt → Bàn phím → Nguồn nhập, rồi: ibus restart"
    [[ "$had_fcitx5" == 1 ]] &&
        echo "    • Fcitx5: bỏ 'TextVN' trong fcitx5-configtool, rồi: fcitx5 -r -d"
    if [[ "$PURGE" == 1 ]]; then
        # --purge dưới root từng xoá /root/.config/TextVN mà báo ~/.config/TextVN.
        echo "    • --purge: rm -rf ~/.config/TextVN ~/.local/state/TextVN"
        PURGE=0
        PURGE_SKIPPED=1
    fi
else
    tv_xprofile_remove
    if [[ "$REPLACE" == 1 ]]; then
        [[ "$had_ibus" == 1 && "$PREFIX" != /usr ]] && tv_ibus_clear_cache
        tv_ok "Đã gỡ bản cũ ở $PREFIX. Cấu hình ở ~/.config/TextVN được giữ nguyên."
        exit 0
    fi
    if [[ "$had_ibus" == 1 ]]; then
        tv_stop_wait_bus_engine "$PREFIX/lib/textvn/textvn-ibus-engine"
    fi
    [[ "$had_ibus" == 1 && "$PREFIX" != /usr ]] && tv_ibus_clear_cache
    if [[ "$RESTART" == 1 ]]; then
        if [[ "$had_ibus" == 1 ]] && tv_running ibus-daemon; then
            tv_restart_ibus ""
        fi
    fi
    if [[ "$had_fcitx5" == 1 ]]; then
        if [[ "$RESTART" == 1 ]]; then
            tv_restart_fcitx5 "" "" remove
        elif ! tv_running fcitx5; then
            tv_deactivate_fcitx5
        fi
    fi
fi

if [[ "$PURGE" == 1 ]]; then
    rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/TextVN" "${XDG_STATE_HOME:-$HOME/.local/state}/TextVN"
    tv_ok "Đã xoá cấu hình ~/.config/TextVN và nhật ký ~/.local/state/TextVN."
fi
tv_ok "Đã gỡ TextVN."
if [[ "${PURGE_SKIPPED:-0}" == 1 ]]; then
    echo "  Chưa xoá cấu hình người dùng (--purge cần chạy bằng chính người dùng đó, xem trên)."
elif [[ "$PURGE" != 1 ]]; then
    echo "  Cấu hình (gõ tắt, tuỳ chọn) được giữ ở ~/.config/TextVN — thêm --purge để xoá."
fi
