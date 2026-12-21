#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# check-repo-install.sh — cài TextVN THẬT từ kho gói của distro bằng ĐÚNG các lệnh
# trong docs/user-guide.md §Linux (Cách 1), rồi kiểm phiên bản + tệp then chốt —
# DIST-PUB-2 (luật DIST-02: hướng dẫn cài từ kho phải chạy được nguyên văn).
#
#   check-repo-install.sh <kênh> <phiên-bản>
#
# <kênh>: ppa | copr | obs-deb:<repo> | obs-zypper:<repo>
#   (vd. obs-deb:Debian_13, obs-zypper:openSUSE_Tumbleweed — tên repo OBS như
#   DEFAULT_REPOS trong tools/release/publish-obs.sh)
# Chạy với quyền root trong container sạch của distro (CI: distro-install-check.yml).
# Kho vừa build xong có thể chưa publish ⇒ thử lại tới REPO_WAIT_MINUTES (mặc định 60).
#
# Mỗi lệnh `sudo …` dưới đây phải có NGUYÊN VĂN trong docs/user-guide.md — gate
# unit_e193_pkg_fit (scripts/test-linux-package.sh) so từng dòng có đánh dấu `# doc`.
set -euo pipefail

CH="${1:?dùng: check-repo-install.sh <ppa|copr|obs-deb:<repo>|obs-zypper:<repo>> <phiên-bản>}"
VER="${2:?thiếu phiên bản, vd. 0.2.119}"
WAIT="${REPO_WAIT_MINUTES:-60}"
OBS="https://download.opensuse.org/repositories/home:/hunglinhpt:/textvn"

# Container chạy root, thường không có sudo: chạy thẳng lệnh như người dùng gõ.
command -v sudo >/dev/null || sudo() { "$@"; }
export DEBIAN_FRONTEND=noninteractive

installed_version() {
    if command -v dpkg-query >/dev/null && [[ "$CH" != copr && "$CH" != obs-zypper:* ]]; then
        dpkg-query -W -f '${Version}' textvn 2>/dev/null || true
    else
        rpm -q --qf '%{VERSION}-%{RELEASE}' textvn 2>/dev/null || true
    fi
}

setup_repo() {
    case "$CH" in
        ppa)
            # Ảnh container tối giản không có add-apt-repository (máy desktop Ubuntu/Mint có sẵn).
            apt-get -o Acquire::Retries=5 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 update
            apt-get -o Acquire::Retries=5 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 install -y --no-install-recommends software-properties-common gpg-agent
            sudo add-apt-repository -y ppa:hunglinhpt/textvn # doc
            ;;
        copr)
            sudo dnf install -y 'dnf-command(copr)' # doc
            sudo dnf copr enable -y hunglinhpt/textvn # doc
            ;;
        obs-deb:*)
            local r="${CH#obs-deb:}"
            apt-get -o Acquire::Retries=5 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 update
            sudo apt install -y curl gpg # doc
            sudo install -d -m 0755 /etc/apt/keyrings # doc
            curl -fsSL "$OBS/$r/Release.key" | sudo gpg --dearmor --yes -o /etc/apt/keyrings/textvn.gpg
            echo "deb [signed-by=/etc/apt/keyrings/textvn.gpg] $OBS/$r/ /" | sudo tee /etc/apt/sources.list.d/textvn.list
            ;;
        obs-zypper:*)
            local r="${CH#obs-zypper:}"
            sudo zypper --non-interactive addrepo --refresh "$OBS/$r/home:hunglinhpt:textvn.repo"
            ;;
        *) echo "✗ kênh không hợp lệ: $CH" >&2; exit 2 ;;
    esac
}

try_install() {
    case "$CH" in
        ppa|obs-deb:*)
            sudo apt update # doc
            sudo apt install -y textvn # doc
            ;;
        copr)
            timeout 1200 dnf --refresh -y install textvn
            ;;
        obs-zypper:*)
            timeout 1200 zypper --non-interactive --gpg-auto-import-keys refresh
            timeout 1200 zypper --non-interactive install textvn
            ;;
    esac
}

setup_repo
deadline=$(( $(date +%s) + WAIT * 60 ))
while :; do
    try_install || true
    got="$(installed_version)"
    [[ "$got" == "$VER"-* ]] && break
    if [[ "$(date +%s)" -ge "$deadline" ]]; then
        echo "✗ $CH: sau ${WAIT} phút kho vẫn chưa có textvn $VER (đang có: ${got:-không có})" >&2
        exit 1
    fi
    echo "… $CH: chưa có $VER (đang có: ${got:-không có}) — thử lại sau 2 phút"
    sleep 120
done
echo "==> $CH: đã cài textvn $got"

# Tệp then chốt: CLI, ứng dụng cài đặt, engine IBus + component XML trỏ đúng engine.
test -x /usr/bin/textvn
test -x /usr/bin/textvn-settings
xml=/usr/share/ibus/component/textvn.xml
test -f "$xml"
engine="$(sed -n 's:.*<exec>\([^< ]*\).*:\1:p' "$xml" | head -n1)"
test -x "$engine" || { echo "✗ component XML trỏ tới engine không có: $engine" >&2; exit 1; }
textvn --help >/dev/null
# Fcitx5: mọi distro trừ RHEL/Alma/Rocky/Oracle (EPEL không có Fcitx5 — chỉ IBus).
if [[ "$CH" != copr ]] || ! grep -qiE '^ID_LIKE=.*(rhel|centos)|^ID="?(rhel|almalinux|rocky|ol|centos)' /etc/os-release; then
    # Luật DIST-03 (E207): hỏi danh sách tệp của chính gói, không dùng `find` —
    # ảnh openSUSE tối giản không có findutils, và gói phải tự mang addon.
    if command -v dpkg-query >/dev/null && [[ "$CH" != copr && "$CH" != obs-zypper:* ]]; then
        files="$(dpkg-query -L textvn)"
    else
        files="$(rpm -ql textvn)"
    fi
    so="$(grep -E '/fcitx5/libtextvn-fcitx5\.so$' <<<"$files" | head -n1)"
    [[ -n "$so" && -f "$so" ]] || { echo "✗ thiếu addon Fcitx5 trong gói textvn" >&2; exit 1; }
fi
echo "✓ $CH: cài từ kho theo hướng dẫn OK ($got)"
