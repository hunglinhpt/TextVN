#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# test-linux-wrong-package.sh — E2E nghiệp vụ IN-01..IN-03 (E193): người dùng cài NHẦM gói Linux
# phải được báo đúng mã lỗi và chỉ đúng gói cần tải, chạy bằng ./install.sh THẬT.
#
#   scripts/test-linux-wrong-package.sh containers <TextVN-*-linux-x86_64.tar.gz>
#       Chạy install.sh của tarball thật trong container Docker:
#         bash:5.2 (Alpine, musl)                   → E_LIBC_MUSL
#         centos:7         (glibc 2.17)               → E_GLIBC_TOO_OLD
#         i386/debian:12   (hệ điều hành 32-bit trên nhân 64-bit) → E_OS_32BIT
#         debian:12        (đối chứng: máy hợp gói)   → KHÔNG có mã E193 nào
#   scripts/test-linux-wrong-package.sh host-os <Darwin|Windows>
#       Chạy install.sh + textvn-portable.sh từ một thư mục gói giả lập (script thật của
#       packaging/linux) trên runner macOS (bash 3.2) hoặc Windows (Git Bash) → E_WRONG_OS và
#       đúng tên gói của hệ điều hành đó. Khoá luôn việc bash 3.2 nạp được textvn-common.sh.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mode="${1:?containers|host-os}"
fails=0

expect() { # <label> <rc> <out> <must-have...> -- <must-not-have...>
    local label="$1" rc="$2" out="$3" neg=0 p ok=1
    shift 3
    for p in "$@"; do
        if [[ "$p" == -- ]]; then neg=1; continue; fi
        if [[ "$neg" == 0 ]] && ! grep -qF -- "$p" <<<"$out"; then ok=0; echo "  thiếu: $p"; fi
        if [[ "$neg" == 1 ]] && grep -qF -- "$p" <<<"$out"; then ok=0; echo "  không được có: $p"; fi
    done
    if [[ "$ok" == 1 ]]; then
        echo "PASS $label (rc=$rc)"
    else
        echo "FAIL $label (rc=$rc). Đầu ra:"
        # shellcheck disable=SC2001
        printf '%s\n' "$out" | sed 's/^/    /'
        fails=$((fails + 1))
    fi
}

case "$mode" in
containers)
    tarball="$(cd "$(dirname "${2:?thiếu tarball}")" && pwd)/$(basename "$2")"
    ver="$(basename "$tarball" | sed -E 's/^TextVN-([^-]+)-linux-.*/\1/')"
    run_in() { # <image> <platform> <prep>
        bash "$ROOT/scripts/docker-pull-retry.sh" "$1" "$2" >&2 || echo "rc=pull-failed"
        docker run --rm --platform "$2" -v "$tarball:/pkg.tar.gz:ro" "$1" sh -c "
            $3
            mkdir -p /t && cd /t && tar xzf /pkg.tar.gz && cd TextVN-*/
            echo \"uname-m=\$(uname -m)\"
            ./install.sh --no-install-deps --no-restart --no-activate 2>&1; echo \"rc=\$?\"" 2>&1 || true
    }
    # Image chính thức `bash` dựng trên Alpine (musl) và có sẵn bash — không cần mạng apk.
    out="$(run_in bash:5.2 linux/amd64 ':')"
    rc="$(sed -n 's/^rc=//p' <<<"$out")"
    [[ "$rc" != 0 ]] || out+=$'\n(rc=0 sai: musl phải bị chặn)'
    expect "IN-03 musl (Alpine)" "$rc" "$out" "[E_LIBC_MUSL]" "Alpine" -- "E_GLIBC_INCOMPAT" "rc=0"

    # centos:7 đã EOL, kho yum không còn — chỉ cần bash/tar/gzip có sẵn trong image.
    out="$(run_in centos:7 linux/amd64 ':')"
    rc="$(sed -n 's/^rc=//p' <<<"$out")"
    expect "IN-03 glibc 2.17 (CentOS 7)" "$rc" "$out" "[E_GLIBC_TOO_OLD]" "glibc 2.17" -- "E_GLIBC_INCOMPAT" "rc=0"

    out="$(run_in i386/debian:12 linux/386 ':')"
    rc="$(sed -n 's/^rc=//p' <<<"$out")"
    if grep -q '^uname-m=x86_64' <<<"$out"; then
        # Nhân 64-bit, userland 32-bit: đúng gói theo uname -m mà vẫn không chạy được.
        expect "IN-02 OS 32-bit trên CPU 64-bit (i386/debian)" "$rc" "$out" "[E_OS_32BIT]" "TextVN-$ver-linux-x86_64.tar.gz" "amd64" -- "E_ARCH_MISMATCH" "E_GLIBC_INCOMPAT" "rc=0"
    else
        # Docker đặt personality linux32 (uname -m = i686): máy 32-bit thuần.
        expect "IN-02 máy 32-bit (i386/debian, uname i686)" "$rc" "$out" "[E_ARCH_MISMATCH]" "chỉ có gói 64-bit" -- "E_GLIBC_INCOMPAT" "rc=0"
    fi

    out="$(run_in debian:12 linux/amd64 ':')"
    rc="$(sed -n 's/^rc=//p' <<<"$out")"
    expect "Đối chứng debian:12 (máy hợp gói)" "$rc" "$out" "uname-m=x86_64" -- "E_LIBC_MUSL" "E_GLIBC_TOO_OLD" "E_OS_32BIT" "E_ARCH_MISMATCH" "E_WRONG_OS" "E_GLIBC_INCOMPAT"
    ;;
host-os)
    want="${2:?Darwin|Windows}"
    pkg="$(mktemp -d)/TextVN-9.9.9-linux-x86_64"
    mkdir -p "$pkg/bin"
    cp "$ROOT"/packaging/linux/{install.sh,textvn-portable.sh,textvn-common.sh} "$pkg/"
    printf '9.9.9\n' >"$pkg/VERSION"
    printf '\177ELF\002\001\001\000\000\000\000\000\000\000\000\000\002\000\076\000' >"$pkg/bin/textvn"
    chmod +x "$pkg"/*.sh "$pkg/bin/textvn"
    echo "bash: $BASH_VERSION, uname -s: $(uname -s)"
    for s in install.sh textvn-portable.sh; do
        rc=0
        out="$(cd "$pkg" && "$BASH" "./$s" 2>&1)" || rc=$?
        [[ "$rc" != 0 ]] || out+=$'\n(rc=0 sai)'
        if [[ "$want" == Darwin ]]; then
            expect "IN-01 $s trên macOS" "$rc" "$out" "[E_WRONG_OS]" "TextVN-mac-v9.9.9.pkg" "brew install --cask hunglinhpt/tap/textvn" -- "(rc=0 sai)" "syntax error" "command not found"
        else
            expect "IN-01 $s trên Windows" "$rc" "$out" "[E_WRONG_OS]" "TextVN-setup-9.9.9-windows-x64.exe" "windows-arm64.exe" -- "(rc=0 sai)" "syntax error" "command not found"
        fi
    done
    rm -rf "$(dirname "$pkg")"
    ;;
*)
    echo "chế độ không hợp lệ: $mode" >&2
    exit 2
    ;;
esac

if [[ "$fails" -ne 0 ]]; then
    echo "E193: $fails ca FAIL" >&2
    exit 1
fi
echo "E193: mọi ca PASS"
