#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# build-srpm.sh — điền packaging/rpm/textvn.spec theo tarball vendored rồi tạo
# SRPM (Fedora COPR) — DIST-PUB-1, docs/release/linux-distribution.md §4c.
#
#   build-srpm.sh <textvn_<ver>.orig.tar.gz> <thư-mục-ra>
#
# Ra: <thư-mục-ra>/textvn.spec (đã điền — OBS dùng thẳng file này cùng tarball)
#     và <thư-mục-ra>/textvn-<ver>-1.src.rpm. In đường dẫn SRPM ở dòng cuối.
# Spec lấy từ CHÍNH tarball (tức của tag) nếu có, không thì từ repo hiện tại
# (tag cũ hơn DIST-PUB-1 chưa có packaging/rpm/).
set -euo pipefail

TARBALL="${1:?dùng: build-srpm.sh <orig.tar.gz> <thư-mục-ra>}"
OUT="${2:?thiếu thư mục ra}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TARBALL="$(cd "$(dirname "$TARBALL")" && pwd)/$(basename "$TARBALL")"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"

base="$(basename "$TARBALL")"
[[ "$base" =~ ^textvn_([0-9][0-9.]*)\.orig\.tar\.gz$ ]] ||
    { echo "✗ tên tarball phải là textvn_<ver>.orig.tar.gz: $base" >&2; exit 1; }
VERSION="${BASH_REMATCH[1]}"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/textvn-rpm-XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
if tar -xzf "$TARBALL" -C "$WORK" "textvn-$VERSION/packaging/rpm/textvn.spec" 2>/dev/null; then
    SPEC_IN="$WORK/textvn-$VERSION/packaging/rpm/textvn.spec"
else
    SPEC_IN="$ROOT/packaging/rpm/textvn.spec"
    echo "==> tarball chưa có packaging/rpm/textvn.spec — dùng bản của repo" >&2
fi
# Ngày changelog = giờ mtime của tarball (= giờ commit, tái lập được).
EPOCH="$(tar -tvzf "$TARBALL" --full-time "textvn-$VERSION/Cargo.toml" | awk '{print $4" "$5}')"
CL_DATE="$(LC_ALL=C date -u -d "$EPOCH" '+%a %b %d %Y')"
sed -e "s/@VERSION@/$VERSION/g" -e "s/@CHANGELOG_DATE@/$CL_DATE/g" "$SPEC_IN" > "$OUT/textvn.spec"
if grep -q '@[A-Z_]*@' "$OUT/textvn.spec"; then
    echo "✗ spec còn placeholder chưa điền" >&2; exit 1
fi
rpmbuild -bs --define "_sourcedir $(dirname "$TARBALL")" --define "_srcrpmdir $OUT" \
    --define "_topdir $WORK/rpmbuild" --define "dist %{nil}" "$OUT/textvn.spec" >&2
SRPM="$OUT/textvn-$VERSION-1.src.rpm"
[[ -f "$SRPM" ]] || { echo "✗ không thấy $SRPM" >&2; exit 1; }
echo "$SRPM"
