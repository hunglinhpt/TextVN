#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# test-linux-replace-old.sh — UPG-01/UPG-02 (E242): máy đã có TextVN cũ thì bản mới gỡ bản cũ,
# giữ cấu hình người dùng. Chạy install.sh/uninstall.sh thật với dpkg và rpm thật, ghi vào /usr
# thật, nên mọi ca nằm trong container dùng một lần.
#
#   scripts/test-linux-replace-old.sh           # kiểm nguồn + container debian:12 và fedora
#   scripts/test-linux-replace-old.sh inner     # bên trong container (không tự gọi trên máy thật)
#
# Binary trong gói thử là script giả (bài này kiểm cài/gỡ; gõ thật ở test-linux-package.sh).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fail() { echo "FAIL: $*" >&2; [[ -z "${out:-}" ]] || printf '%s\n' "$out" | sed 's/^/    /' >&2; exit 1; }
pass() { echo "PASS $*"; }
block() { sed -n '/^# UPG-02 begin/,/^# UPG-02 end/p' "$1"; }

if [[ "${1:-}" != inner ]]; then
    # Gate: hai loại gói chạy cùng một khối dọn bản tarball cũ.
    [[ "$(block "$ROOT/debian/preinst" | wc -l)" -gt 5 ]] || fail "debian/preinst thiếu khối UPG-02"
    diff <(block "$ROOT/debian/preinst") <(block "$ROOT/packaging/rpm/textvn.spec") ||
        fail "khối UPG-02 của debian/preinst và packaging/rpm/textvn.spec lệch nhau"
    pass "UPG-02 deb và rpm dùng cùng một khối dọn bản cũ"
    pids=()
    for image in debian:12 fedora:latest; do
        bash "$ROOT/scripts/docker-pull-retry.sh" "$image"
        docker run --rm -v "$ROOT:/src:ro" "$image" bash /src/scripts/test-linux-replace-old.sh inner \
            > >(sed "s/^/[$image] /") 2>&1 &
        pids+=("$!")
    done
    rc=0
    for pid in "${pids[@]}"; do wait "$pid" || rc=1; done
    [[ "$rc" == 0 ]] || { echo "FAIL: có container đỏ" >&2; exit 1; }
    echo "== Thay bản cũ trên Linux: PASS"
    exit 0
fi

[[ -f /.dockerenv && $EUID -eq 0 ]] || { echo "inner chỉ chạy bằng root trong container" >&2; exit 2; }
export LC_ALL=C.UTF-8
unset SUDO_USER PKEXEC_UID

# ---- Gói giả ----------------------------------------------------------------------------
make_pkg() { # <dir> <version>
    local d="$1" v="$2"
    mkdir -p "$d"/{bin,lib/textvn/fcitx5,share/ibus/component,share/fcitx5/addon,share/fcitx5/inputmethod,share/applications}
    printf '#!/bin/sh\necho "%s"\n' "$v" > "$d/bin/textvn"
    cp "$d/bin/textvn" "$d/bin/textvn-settings"
    cp "$d/bin/textvn" "$d/lib/textvn/textvn-ibus-engine"
    cp "$d/bin/textvn" "$d/lib/textvn/fcitx5/libtextvn-fcitx5.so"
    chmod 0755 "$d"/bin/* "$d"/lib/textvn/textvn-ibus-engine
    cp /src/packaging/linux/ibus/textvn.xml "$d/share/ibus/component/"
    cp /src/packaging/linux/fcitx5/addon/textvn.conf "$d/share/fcitx5/addon/"
    cp /src/packaging/linux/fcitx5/inputmethod/textvn.conf "$d/share/fcitx5/inputmethod/"
    cp /src/packaging/linux/desktop/textvn-settings.desktop "$d/share/applications/"
    install -m 0755 /src/packaging/linux/{install.sh,uninstall.sh,textvn-portable.sh} "$d/"
    install -m 0644 /src/packaging/linux/textvn-common.sh "$d/"
    echo "$v" > "$d/VERSION"
}
# install.sh đòi có ibus-daemon; bài này không gõ chữ nên một lệnh giả là đủ.
printf '#!/bin/sh\nexit 0\n' > /usr/local/bin/ibus-daemon
chmod 0755 /usr/local/bin/ibus-daemon
OLD=/opt/t/old NEW=/opt/t/new
make_pkg "$OLD" old
make_pkg "$NEW" new
chmod -R a+rX /opt/t

build_native() { # <version>
    local v="$1" w; w="$(mktemp -d)"
    if command -v dpkg-deb >/dev/null; then
        mkdir -p "$w/DEBIAN" "$w/usr/bin" "$w/usr/libexec"
        printf '#!/bin/sh\necho "pkg-%s"\n' "$v" | tee "$w/usr/bin/textvn" > "$w/usr/libexec/ibus-engine-textvn"
        chmod 0755 "$w" "$w/usr/bin/textvn" "$w/usr/libexec/ibus-engine-textvn"
        printf 'Package: textvn\nVersion: %s\nArchitecture: all\nMaintainer: t <t@example.invalid>\nDescription: t\n' "$v" > "$w/DEBIAN/control"
        grep -v '^#DEBHELPER#' /src/debian/preinst > "$w/DEBIAN/preinst"
        chmod 0755 "$w/DEBIAN/preinst"
        dpkg-deb --root-owner-group -b "$w" "/opt/t/textvn-$v.pkg" >/dev/null
    else
        { printf 'Name: textvn\nVersion: %s\nRelease: 1\nSummary: t\nLicense: GPL-3.0-or-later\nBuildArch: noarch\n%%description\nt\n' "$v"
          printf '%%install\nmkdir -p %%{buildroot}/usr/bin %%{buildroot}/usr/libexec\n'
          printf 'printf "#!/bin/sh\\necho pkg-%s\\n" | tee %%{buildroot}/usr/bin/textvn > %%{buildroot}/usr/libexec/ibus-engine-textvn\n' "$v"
          sed -n '/^%pre$/,/^exit 0$/p' /src/packaging/rpm/textvn.spec
          printf '%%files\n%%attr(0755,root,root) /usr/bin/textvn\n%%attr(0755,root,root) /usr/libexec/ibus-engine-textvn\n'
        } > "$w/t.spec"
        rpmbuild --quiet --define "_topdir $w/rb" -bb "$w/t.spec" >"$w/log" 2>&1 || { cat "$w/log"; fail rpmbuild; }
        mv "$w"/rb/RPMS/noarch/textvn-*.rpm "/opt/t/textvn-$v.pkg"
    fi
}
build_blocker() { # gói khác phụ thuộc textvn ⇒ trình quản lý gói từ chối gỡ textvn
    local w; w="$(mktemp -d)"
    if command -v dpkg-deb >/dev/null; then
        mkdir -p "$w/DEBIAN"
        chmod 0755 "$w"
        printf 'Package: needs-tv\nVersion: 1\nArchitecture: all\nDepends: textvn\nMaintainer: t <t@example.invalid>\nDescription: t\n' > "$w/DEBIAN/control"
        dpkg-deb --root-owner-group -b "$w" /opt/t/needs-tv.pkg >/dev/null
    else
        printf 'Name: needs-tv\nVersion: 1\nRelease: 1\nSummary: t\nLicense: GPL-3.0-or-later\nBuildArch: noarch\nRequires: textvn\n%%description\nt\n%%files\n' > "$w/t.spec"
        rpmbuild --quiet --define "_topdir $w/rb" -bb "$w/t.spec" >/dev/null 2>&1
        mv "$w"/rb/RPMS/noarch/needs-tv-*.rpm /opt/t/needs-tv.pkg
    fi
}
if command -v dpkg-deb >/dev/null; then
    native_install() { dpkg -i "$@" 2>&1; }
    native_remove() { dpkg -r "$@" >/dev/null 2>&1 || true; }
    native_has() { [[ "$(dpkg-query -W -f='${db:Status-Status}' textvn 2>/dev/null)" == installed ]]; }
else
    if ! command -v rpmbuild >/dev/null || ! command -v runuser >/dev/null || ! command -v sudo >/dev/null; then
        for n in 1 2 3; do
            timeout 300 dnf -y -q install rpm-build util-linux sudo >/dev/null 2>&1 && break
            [[ $n == 3 ]] && fail "dnf rpm-build util-linux sudo"
            sleep $((n * 20))
        done
    fi
    # rpm 6 (Fedora 43+) từ chối gói chưa ký; gói thử không cần chữ ký, gói thật do COPR/OBS ký.
    native_install() { rpm -U --force --nosignature "$@" 2>&1; }
    native_remove() { rpm -e "$@" >/dev/null 2>&1 || true; }
    native_has() { rpm -q textvn >/dev/null 2>&1; }
fi
build_native 1.0
build_native 2.0
build_blocker

# ---- Người dùng thử: mỗi ca một tài khoản mới, khỏi phải xoá HOME giữa các ca -------------
CASE=0
as_user() { runuser -u "$U" -- env -i HOME="$H" USER="$U" PATH="$PATH" LC_ALL=C.UTF-8 XDG_CONFIG_HOME="$H/xdg" XDG_RUNTIME_DIR="$H/run" "$@"; }
FLAGS=(--no-restart --no-activate --no-install-deps)
reset() {
    native_remove needs-tv
    native_remove textvn
    [[ ! -f /usr/share/textvn/install-manifest.txt ]] || /usr/share/textvn/uninstall.sh --no-restart >/dev/null 2>&1
    CASE=$((CASE + 1)) U="tv$((CASE + 1))"
    H="/home/$U"
    useradd -m "$U"
    as_user mkdir -p "$H/xdg/TextVN" "$H/run"
    as_user sh -c "echo '{\"macros\":[[\"vn\",\"Việt Nam\"]]}' > '$H/xdg/TextVN/config.json'; echo hoc > '$H/xdg/TextVN/learn.dat'"
    cfg_sum="$(cat "$H"/xdg/TextVN/* | sha256sum)"
    out=""
}
config_kept() { [[ "$(cat "$H"/xdg/TextVN/* | sha256sum)" == "$cfg_sum" ]] || fail "$1: cấu hình người dùng bị đổi"; }
user_copy() { [[ -f "$H/.local/share/textvn/install-manifest.txt" ]]; }
sys_copy() { [[ -f /usr/share/textvn/install-manifest.txt ]]; }

# ---- UPG-01 ------------------------------------------------------------------------------
reset
out="$(as_user "$OLD/install.sh" "${FLAGS[@]}" 2>&1)" || fail "cài bản tài khoản cũ"
grep -q 'bản cũ' <<<"$out" && fail "máy sạch mà báo có bản cũ"
[[ -f "$H/xdg/environment.d/60-textvn.conf" ]] || fail "thiếu environment.d của bản tài khoản"
out="$(SUDO_USER="$U" "$NEW/install.sh" --system "${FLAGS[@]}" 2>&1)" || fail "cài --system"
user_copy && fail "bản tài khoản cũ còn sau khi cài --system"
left="$(find "$H" -path "$H/xdg/TextVN" -prune -o -iname '*textvn*' -print | grep -v '/.local/state/' || true)"
[[ -z "$left" ]] || fail "còn sót tệp bản tài khoản cũ: $left"
[[ "$(/usr/bin/textvn)" == new ]] || fail "/usr/bin/textvn không phải bản mới"
[[ -z "$(find "$H" -user root -print -quit)" ]] || fail "root để lại tệp trong HOME người dùng"
config_kept "tài khoản → cả máy"
pass "UPG-01 bản tài khoản cũ → cài cả máy: gỡ bản cũ, giữ cấu hình"

reset
"$OLD/install.sh" --system "${FLAGS[@]}" >/dev/null 2>&1 || fail "cài bản cả máy cũ"
if command -v sudo >/dev/null; then
    echo "$U ALL=(ALL) NOPASSWD: ALL" > /etc/sudoers.d/tv-test
    out="$(as_user "$NEW/install.sh" "${FLAGS[@]}" 2>&1)" || fail "cài tài khoản (sudo)"
    sys_copy && fail "bản cả máy cũ còn sau khi cài tài khoản"
    [[ ! -e /usr/bin/textvn && ! -e /usr/lib/textvn ]] || fail "còn tệp bản cả máy cũ"
    [[ "$("$H/.local/bin/textvn")" == new ]] || fail "bản tài khoản không phải bản mới"
    config_kept "cả máy → tài khoản"
    pass "UPG-01 bản cả máy cũ → cài tài khoản có sudo: gỡ bản cũ"
    reset   # tài khoản mới, không có trong sudoers
    "$OLD/install.sh" --system "${FLAGS[@]}" >/dev/null 2>&1
fi
# Âm: không có quyền quản trị ⇒ không treo hỏi mật khẩu, vẫn cài xong, in đúng lệnh gỡ.
out="$(as_user timeout 60 "$NEW/install.sh" "${FLAGS[@]}" 2>&1 </dev/null)" || fail "không có quyền admin phải vẫn cài được"
grep -q 'W_OLD_COPY.*sudo /usr/share/textvn/uninstall.sh' <<<"$out" || fail "thiếu lệnh gỡ bản cũ"
{ sys_copy && user_copy; } || fail "không có quyền mà bản cũ/bản mới biến mất"
pass "UPG-01 không có quyền quản trị: cài xong, chỉ đúng lệnh gỡ"

reset
native_install /opt/t/textvn-1.0.pkg >/dev/null || fail "cài gói 1.0"
out="$("$NEW/install.sh" --system "${FLAGS[@]}" 2>&1)" || fail "--system khi có gói distro"
native_has && fail "gói distro còn sau --system"
[[ "$(/usr/bin/textvn)" == new && ! -e /usr/libexec/ibus-engine-textvn ]] || fail "--system không thay sạch gói distro"
pass "UPG-01 gói distro cũ → tarball cả máy: gói được gỡ bằng trình quản lý gói"

reset
native_install /opt/t/textvn-1.0.pkg >/dev/null
out="$(as_user "$NEW/install.sh" "${FLAGS[@]}" 2>&1 </dev/null)" || fail "cài tài khoản khi có gói distro"
native_has || fail "không có quyền mà gói distro biến mất"
grep -qE 'W_OLD_COPY.*sudo (dpkg -r|rpm -e) textvn' <<<"$out" || fail "thiếu lệnh gỡ gói distro"
native_install /opt/t/needs-tv.pkg >/dev/null || fail "cài gói chặn"
rc=0
out="$("$NEW/install.sh" --system "${FLAGS[@]}" 2>&1)" || rc=$?
{ [[ "$rc" -ne 0 ]] && grep -q E_OLD_PACKAGE <<<"$out"; } || fail "không gỡ được gói mà --system vẫn cài (rc=$rc)"
{ [[ "$(/usr/bin/textvn)" == pkg-1.0 ]] && ! sys_copy; } || fail "--system đã ghi đè tệp của gói"
pass "UPG-01 gói distro không gỡ được: --system dừng trước khi chép tệp"

# Biên: --prefix riêng và --keep-old không đụng bản cũ; cài lại cùng chỗ vẫn chạy.
reset
"$OLD/install.sh" --system "${FLAGS[@]}" >/dev/null 2>&1
"$NEW/install.sh" --system --prefix /opt/t/pfx "${FLAGS[@]}" >/dev/null 2>&1 || fail "--prefix"
[[ "$(/usr/bin/textvn)" == old ]] || fail "--prefix đã đụng bản ở /usr"
as_user "$OLD/install.sh" --keep-old "${FLAGS[@]}" >/dev/null 2>&1 || fail "--keep-old tài khoản"
out="$(SUDO_USER="$U" "$NEW/install.sh" --system --keep-old "${FLAGS[@]}" 2>&1)" || fail "--keep-old"
user_copy || fail "--keep-old vẫn gỡ bản tài khoản"
[[ "$(/usr/bin/textvn)" == new ]] || fail "nâng cấp cùng chỗ hỏng"
# --replace giữ TextVN trong danh sách bộ gõ và không bao giờ xoá cấu hình.
as_user mkdir -p "$H/xdg/fcitx5"
as_user sh -c "printf '[Groups/0]\nName=Default\n[Groups/0/Items/0]\nName=textvn\n' > '$H/xdg/fcitx5/profile'"
as_user "$NEW/uninstall.sh" --prefix "$H/.local" --replace --purge >/dev/null 2>&1 || fail "uninstall --replace"
user_copy && fail "--replace không gỡ tệp"
grep -qx 'Name=textvn' "$H/xdg/fcitx5/profile" || fail "--replace bỏ TextVN khỏi danh sách bộ gõ"
config_kept "--replace --purge"
pass "UPG-01 biên: --prefix, --keep-old, nâng cấp cùng chỗ, --replace giữ danh sách bộ gõ"

# Bản giải nén đang bật được tắt bằng chính script của nó.
reset
rt="$H/run/textvn-portable-$(id -u "$U")"
as_user mkdir -p "$H/zip" "$rt"
as_user sh -c "printf '#!/bin/sh\necho \"\$1\" > \"$H/zip/called\"\n' > '$H/zip/textvn-portable.sh'
    chmod +x '$H/zip/textvn-portable.sh'; echo ibus > '$rt/active'; echo '$H/zip' > '$rt/package'"
out="$(as_user "$NEW/install.sh" --no-activate --no-install-deps 2>&1 </dev/null)" || fail "cài khi bản giải nén đang bật"
[[ "$(cat "$H/zip/called" 2>/dev/null)" == stop ]] || fail "bản giải nén đang bật không được tắt"
pass "UPG-01 bản giải nén đang bật: được tắt, thư mục giữ nguyên"

# ---- UPG-02 ------------------------------------------------------------------------------
reset
"$OLD/install.sh" --system "${FLAGS[@]}" >/dev/null 2>&1
as_user "$OLD/install.sh" --keep-old "${FLAGS[@]}" >/dev/null 2>&1
export SUDO_USER="$U"
out="$(native_install /opt/t/textvn-1.0.pkg)" || fail "cài gói lên bản tarball"
unset SUDO_USER
sys_copy && fail "gói cài xong mà bản tarball cũ ở /usr còn"
[[ ! -e /usr/lib/textvn && ! -e /usr/share/textvn && ! -e /usr/share/ibus/component/textvn.xml ]] || fail "còn tệp bản tarball cũ"
[[ "$(/usr/bin/textvn)" == pkg-1.0 ]] || fail "tệp của gói bị xoá theo bản cũ"
user_copy || fail "gói đã sửa HOME người dùng"
grep -q "$U còn bản cũ" <<<"$out" || fail "gói không nhắc bản cũ trong HOME"
config_kept "tarball → gói"
out="$(native_install /opt/t/textvn-2.0.pkg)" || fail "nâng cấp gói"
[[ "$(/usr/bin/textvn)" == pkg-2.0 ]] || fail "nâng cấp gói hỏng"
grep -q 'bản cũ' <<<"$out" && fail "nâng cấp gói bình thường mà báo bản cũ"
# Biên: bản tarball hỏng (uninstall.sh lỗi) không được chặn trình quản lý gói.
native_remove textvn
mkdir -p /usr/share/textvn
echo x > /usr/share/textvn/install-manifest.txt
printf '#!/bin/sh\nexit 1\n' > /usr/share/textvn/uninstall.sh
chmod +x /usr/share/textvn/uninstall.sh
out="$(native_install /opt/t/textvn-2.0.pkg)" || fail "bản cũ hỏng làm gói không cài được"
pass "UPG-02 cài gói distro: bản tarball cũ ở /usr được gỡ, HOME chỉ nhắc, nâng cấp bình thường"
