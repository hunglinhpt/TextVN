#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# prepare-ppa.sh — đường TAY (dự phòng) để tạo + upload source package lên PPA
# Launchpad (ppa:hunglinhpt/textvn) từ máy Ubuntu/WSL. Đường CHÍNH là workflow
# `distro-publish.yml` (tự chạy sau mỗi release, ký bằng khoá phát hành) — xem
# docs/release/linux-distribution.md §4c. Cả hai dùng CHUNG
# make-source-tarball.sh + build-deb-source.sh (G22: một cách đóng gói).
#
#   ./tools/release/prepare-ppa.sh [series…]            # mặc định: noble
#   ./tools/release/prepare-ppa.sh --upload noble resolute
#
# Env: DEBSIGN_KEYID (fingerprint khoá đã đăng ký Launchpad — trống = không ký),
#      DEB_CHANGED_BY, PPA (mặc định hunglinhpt/textvn), PPA_REVISION (mặc định 1).
# Series 24.04 (noble) dùng rustc-1.85 của Ubuntu (rustc mặc định 1.75 quá cũ).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
UPLOAD=0
if [[ "${1:-}" == "--upload" ]]; then UPLOAD=1; shift; fi
SERIES=("$@")
[[ ${#SERIES[@]} -gt 0 ]] || SERIES=(noble)
PPA="${PPA:-hunglinhpt/textvn}"
REV="${PPA_REVISION:-1}"

VERSION="$(sed -n '/^\[workspace.package\]$/,/^\[/ s/^version = "\([^"]*\)"/\1/p' "$ROOT/Cargo.toml" | head -n1)"
DEB_VER="$(head -n1 "$ROOT/debian/changelog" | sed -n 's/^textvn (\([^-]*\)-.*$/\1/p')"
if [[ "$VERSION" != "$DEB_VER" ]]; then
    echo "✗ debian/changelog ($DEB_VER) ≠ Cargo.toml ($VERSION) — bump cả hai" >&2
    exit 1
fi
echo "==> Version $VERSION (khớp changelog). CI ci-deb + distro-publish phải xanh trước khi upload."

OUT="$ROOT/dist/ppa-$VERSION"
mkdir -p "$OUT"
TARBALL="$("$ROOT/tools/release/make-source-tarball.sh" "$OUT" HEAD)"
for s in "${SERIES[@]}"; do
    rust=""
    [[ "$s" == noble ]] && rust="1.85"
    CHANGES="$(DEB_SIGN_KEY="${DEBSIGN_KEYID:-}" \
        "$ROOT/tools/release/build-deb-source.sh" "$TARBALL" "$OUT" "$s" "0ppa${REV}~${s}1" ${rust:+"$rust"})"
    echo "==> $CHANGES"
    if [[ "$UPLOAD" == 1 ]]; then
        dput "ppa:$PPA" "$CHANGES"
    fi
done
if [[ "$UPLOAD" == 1 ]]; then
    echo "✓ Đã upload. Launchpad build amd64 + arm64 (~10-30 phút):"
    echo "  https://launchpad.net/~${PPA%%/*}/+archive/ubuntu/${PPA##*/}/+packages"
else
    echo "✓ Source package ở $OUT — kiểm tra rồi chạy lại với --upload để dput."
fi
