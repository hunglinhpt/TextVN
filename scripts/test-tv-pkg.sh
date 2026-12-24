#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# test-tv-pkg.sh — E181/E197: kiểm hàm tv_pkg của scripts/run-distro-container.sh (thử lại trình quản lý
# gói trong container E2E) bằng zypper/dnf giả, không cần mạng hay Docker.
#   P: zypper lỗi 2 lần rồi được ⇒ rc 0, nghỉ 30 rồi 60 s, refresh --force trước lần 2 và 3.
#   N: lỗi cả 3 lần ⇒ rc 1, không nghỉ sau lần cuối; dnf lỗi không bao giờ gọi zypper refresh.
#   B: được ngay lần 1 ⇒ không refresh, không nghỉ.
#   E224: Tumbleweed chạy `zypper dup` đúng một lần, trước lần thử cuối.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fn="$(sed -n '/^    tv_pkg() {/,/^    }/p' "$ROOT/scripts/run-distro-container.sh" | sed 's/sleep "\$pause"/echo "SLEEP $pause" >>"$T\/log"/')"
[[ -n "$fn" ]] || { echo "FAIL: không tìm thấy tv_pkg trong run-distro-container.sh" >&2; exit 1; }
fails=0
run_case() { # <label> <tool> <fail_times> <want_rc> <want_log>
    local label="$1" tool="$2" nfail="$3" want_rc="$4" want="$5" rc got
    T="$(mktemp -d)"
    export T
    for t in zypper dnf; do
        cat >"$T/$t" <<F
#!/bin/bash
case "\$*" in
  *install*) n=\$(cat "$T/n" 2>/dev/null || echo 0); n=\$((n+1)); echo \$n >"$T/n"
             echo "$t install \$n" >>"$T/log"; [ \$n -gt $nfail ] && exit 0; echo "No provider of 'ibus' found."; exit 104;;
  *dup*) echo "$t dup" >>"$T/log"; exit 0;;
  *refresh*) echo "$t refresh" >>"$T/log"; exit 0;;
  *) exit 0;;
esac
F
        chmod +x "$T/$t"
    done
    rc=0
    DISTRO_TAG="${DISTRO_TAG:-}" PATH="$T:$PATH" bash -euo pipefail -c "$fn
tv_pkg $tool --non-interactive install ibus" >/dev/null 2>&1 || rc=$?
    got="$(tr '\n' ';' <"$T/log")"
    if [[ "$rc" == "$want_rc" && "$got" == "$want" ]]; then
        echo "PASS $label"
    else
        echo "FAIL $label: rc=$rc (muốn $want_rc) log=$got (muốn $want)"
        fails=$((fails + 1))
    fi
    rm -rf "$T"
}
run_case "P: zypper lỗi 2 lần rồi được" zypper 2 0 "zypper install 1;SLEEP 30;zypper refresh;zypper install 2;SLEEP 60;zypper refresh;zypper install 3;"
run_case "N: zypper lỗi cả 3 lần" zypper 9 1 "zypper install 1;SLEEP 30;zypper refresh;zypper install 2;SLEEP 60;zypper refresh;zypper install 3;"
run_case "N: dnf lỗi không gọi zypper refresh" dnf 9 1 "dnf install 1;SLEEP 30;dnf install 2;SLEEP 60;dnf install 3;"
DISTRO_TAG=opensuse-tumbleweed run_case "P: Tumbleweed đồng bộ bộ gói trước lần cuối (E224)" zypper 2 0 "zypper install 1;SLEEP 30;zypper refresh;zypper install 2;SLEEP 60;zypper refresh;zypper dup;zypper install 3;"
run_case "B: được ngay lần 1" zypper 0 0 "zypper install 1;"
if [[ "$fails" -ne 0 ]]; then
    echo "E197: $fails ca FAIL" >&2
    exit 1
fi
echo "E197: tv_pkg mọi ca PASS"
