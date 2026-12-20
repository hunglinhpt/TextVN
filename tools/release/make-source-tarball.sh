#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# make-source-tarball.sh — MỘT nguồn tarball (crate vendored) cho mọi kênh distro
# build hộ không có Internet: Launchpad PPA, OBS (deb + rpm), Fedora COPR
# (DIST-PUB-1, docs/release/linux-distribution.md §4c).
#
#   tools/release/make-source-tarball.sh <thư-mục-ra> [git-ref]   # mặc định HEAD
#
# Ra: <thư-mục-ra>/textvn_<ver>.orig.tar.gz (thư mục gốc textvn-<ver>/), in đường
# dẫn ở dòng cuối stdout.
#
# TÁI LẬP ĐƯỢC (byte-identical khi chạy lại cùng ref): Launchpad từ chối một
# orig.tar.gz cùng tên mà khác nội dung, nên chạy lại workflow (bản PPA thứ hai,
# series mới) phải ra đúng file cũ: tar --sort=name, mtime = giờ commit, owner 0,
# gzip -n. `cargo vendor` theo Cargo.lock nên cũng xác định.
#
# Loại khỏi nguồn: graphify-out/ (cache đồ thị cho agent, ~600 MB, không dùng khi
# build). .cargo/config.toml offline CHỈ nằm trong tarball, không commit (R2-119).
set -euo pipefail

OUT="${1:?dùng: make-source-tarball.sh <thư-mục-ra> [git-ref]}"
REF="${2:-HEAD}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"

VERSION="$(git -C "$ROOT" show "$REF:Cargo.toml" |
    sed -n '/^\[workspace.package\]$/,/^\[/ s/^version = "\([^"]*\)"/\1/p' | head -n1)"
[[ -n "$VERSION" ]] || { echo "✗ không đọc được version workspace ở $REF" >&2; exit 1; }
EPOCH="$(git -C "$ROOT" log -1 --format=%ct "$REF")"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/textvn-src-XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
NAME="textvn-$VERSION"
SRC="$WORK/$NAME"
mkdir -p "$SRC"
git -C "$ROOT" archive --format=tar "$REF" -- . ':(exclude)graphify-out' | tar -x -C "$SRC"

echo "==> cargo vendor ($VERSION @ $(git -C "$ROOT" rev-parse --short "$REF"))…" >&2
(cd "$SRC" && cargo vendor --locked --versioned-dirs vendor > "$WORK/vendor-config.toml")
mkdir -p "$SRC/.cargo"
cp "$WORK/vendor-config.toml" "$SRC/.cargo/config.toml"
grep -q 'directory = "vendor"' "$SRC/.cargo/config.toml" ||
    { echo "✗ .cargo/config.toml không trỏ vendor/" >&2; exit 1; }

TARBALL="$OUT/textvn_${VERSION}.orig.tar.gz"
tar --sort=name --mtime="@$EPOCH" --owner=0 --group=0 --numeric-owner \
    --pax-option=exthdr.name=%d/PaxHeaders/%f,delete=atime,delete=ctime \
    -C "$WORK" -cf - "$NAME" | gzip -9 -n > "$TARBALL"
echo "==> $(du -h "$TARBALL" | cut -f1) $(sha256sum "$TARBALL" | cut -d' ' -f1)" >&2
echo "$TARBALL"
