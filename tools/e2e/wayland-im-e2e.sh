#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# WL-1c — e2e gõ tiếng Việt THẬT qua Wayland input-method-v2 trên CI (chủ repo 2026-11-29: chỉ CI):
#   Sway headless (wlroots, renderer pixman) → textvn-wayland-im (input method) → wl-textprobe (app text-input-v3)
#   ← wtype (bàn phím ảo gõ phím Telex). So văn bản app nhận được với kết quả mong đợi.
#
#   tools/e2e/wayland-im-e2e.sh [thư-mục-bin]     # mặc định target/debug
#
# Văn bản là chuỗi phím giả lập của CI (G8 không áp cho dữ liệu thử). Log của từng tiến trình in khi đỏ.
set -euo pipefail

BIN="${1:-target/debug}"
for b in textvn-wayland-im wl-textprobe; do
    [ -x "$BIN/$b" ] || { echo "FATAL: thiếu $BIN/$b (cargo build -p textvn-wayland-im --bins)" >&2; exit 2; }
done
for t in sway wtype; do
    command -v "$t" >/dev/null || { echo "FATAL: thiếu $t (apt install sway wtype)" >&2; exit 2; }
done

# E113: trap chạy khi tiến trình thoát — chỉ dùng biến toàn cục với `${..:-}`.
E2E_WORK="$(mktemp -d)"
E2E_PIDS=""
cleanup() {
    for p in ${E2E_PIDS:-}; do kill "$p" 2>/dev/null || true; done
    rm -rf "${E2E_WORK:-/nonexistent-textvn-e2e}"
}
trap cleanup EXIT

export XDG_RUNTIME_DIR="$E2E_WORK/run"
mkdir -p "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
printf 'output HEADLESS-1 resolution 800x600\n' >"$E2E_WORK/sway.conf"

WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
    sway -c "$E2E_WORK/sway.conf" >"$E2E_WORK/sway.log" 2>&1 &
E2E_PIDS="$E2E_PIDS $!"
sock=""
for _ in $(seq 1 100); do
    sock="$(find "$XDG_RUNTIME_DIR" -maxdepth 1 -name 'wayland-*' ! -name '*.lock' -print -quit)"
    [ -n "$sock" ] && break
    sleep 0.1
done
if [ -z "$sock" ]; then
    echo "FATAL: sway không tạo socket Wayland" >&2
    cat "$E2E_WORK/sway.log" >&2
    exit 1
fi
export WAYLAND_DISPLAY="${sock##*/}"
echo "sway headless: $WAYLAND_DISPLAY"

fail=0
run_case() { # run_case <phím Telex> <kỳ vọng>
    local keys="$1" want="$2" out="$E2E_WORK/out.txt"
    "$BIN/wl-textprobe" --seconds 6 >"$out" 2>"$E2E_WORK/probe.log" &
    local probe=$!
    sleep 1.5
    wtype -d 15 "$keys"
    wait "$probe" || true
    local got
    got="$(cat "$out")"
    if [ "$got" = "$want" ]; then
        echo "ok   '$keys' → '$got' ($(grep -o 'keymap.*' "$E2E_WORK/probe.log" || true))"
    else
        echo "FAIL '$keys' → '$got' (mong đợi '$want')"
        sed 's/^/  probe: /' "$E2E_WORK/probe.log"
        fail=$((fail + 1))
    fi
}

IM_PID=""
CFG_N=0
start_im() { # start_im <config.json> — config riêng qua XDG_CONFIG_HOME (E114: textvn_config::config_path)
    CFG_N=$((CFG_N + 1))
    export XDG_CONFIG_HOME="$E2E_WORK/cfg$CFG_N"
    mkdir -p "$XDG_CONFIG_HOME/TextVN"
    printf '%s\n' "$1" >"$XDG_CONFIG_HOME/TextVN/config.json"
    "$BIN/textvn-wayland-im" >"$E2E_WORK/im.log" 2>&1 &
    IM_PID=$!
    E2E_PIDS="$E2E_PIDS $IM_PID"
    for _ in $(seq 1 50); do
        grep -q 'sẵn sàng' "$E2E_WORK/im.log" && break
        sleep 0.1
    done
    grep -q 'sẵn sàng' "$E2E_WORK/im.log" || { echo "FATAL: bộ gõ không khởi động" >&2; cat "$E2E_WORK/im.log" >&2; exit 1; }
}
stop_im() {
    kill "$IM_PID" 2>/dev/null || true
    wait "$IM_PID" 2>/dev/null || true
    sleep 0.5
}

# Đối chứng (E94 — gate phải đỏ được): bộ gõ chạy nhưng TẮT tiếng Việt ⇒ mọi phím đi qua bàn phím ảo của bộ gõ
# tới app nguyên văn. Ca sau (bật tiếng Việt) mới chứng minh biến đổi do engine/session, không do app thử.
start_im '{"config_version":1,"enabled":false,"auto_capitalize":false}'
run_case "tieengs " "tieengs "
stop_im

# Bật tiếng Việt (mặc định); tắt tự viết hoa để kỳ vọng ổn định.
start_im '{"config_version":1,"auto_capitalize":false}'

run_case "tieengs vieejt " "tiếng việt "
run_case "xin chaof cacs banj." "xin chào các bạn."
run_case "dduowngf phoos " "đường phố "
stop_im

# SF-22: Trợ lý Mode 2 tự sửa ở `.` — D12 cần chữ trước caret: input-method-v2 báo `surrounding_text` bất đồng bộ ⇒ session giữ
# mô hình (nền client + phần chốt + phím đã forward). Trước SF-22 Wayland không báo gì cho session ⇒ ca này ra "tôi tôi đi học.".
# E124: Trợ lý chỉ bật khi IM dựng session bằng `Session::with_config` (engine + `config.assist`) — trước đó IM dùng
# `with_engine` và không có cài đặt Trợ lý ⇒ ca này đỏ dù mô hình đúng.
start_im '{"config_version":1,"auto_capitalize":false,"assist":{"mode":"autocorrect","auto_fix":"safe"}}'
run_case "tooi tooi ddi hojc." "Tôi đi học."

# WL-2 (E126): IM theo KHAY qua `state.json` (cùng tệp IBus/Fcitx5/khay ghi) — trước WL-2 IM Wayland không đọc khay: tắt Trợ lý /
# tắt tiếng Việt ở khay không có tác dụng. Mỗi `run_case` mở ô mới ⇒ session mới ⇒ IM đọc lại `state.json`.
printf '{"global_enabled":true,"assist_enabled":false}\n' >"$XDG_CONFIG_HOME/TextVN/state.json"
run_case "tooi tooi ddi hojc." "tôi tôi đi học."
printf '{"global_enabled":false,"assist_enabled":true}\n' >"$XDG_CONFIG_HOME/TextVN/state.json"
run_case "tieengs " "tieengs "
stop_im

if [ "$fail" -ne 0 ]; then
    echo "--- im.log"; cat "$E2E_WORK/im.log"
    echo "--- sway.log (cuối)"; tail -40 "$E2E_WORK/sway.log"
    echo "::error::WL-1 e2e Wayland: $fail ca đỏ"
    exit 1
fi
echo "✅ WL-1 e2e Wayland input-method-v2: đối chứng (tắt tiếng Việt ⇒ phím thô) + 3/3 ca gõ Telex + Trợ lý Mode 2 tự sửa (SF-22) + theo khay qua state.json: tắt Trợ lý / tắt tiếng Việt (WL-2) (Sway headless + text-input-v3 + wtype)"
