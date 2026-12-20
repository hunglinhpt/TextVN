#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# build-deb-source.sh — sinh source package Debian (.dsc + .debian.tar.xz +
# _source.changes) cho MỘT bản phân phối từ tarball vendored của
# make-source-tarball.sh. Dùng cho Launchpad PPA (mỗi series Ubuntu một upload)
# và OBS (Debian/Ubuntu) — DIST-PUB-1, docs/release/linux-distribution.md §4c.
#
#   build-deb-source.sh <orig.tar.gz> <thư-mục-ra> <distribution> <revision> [rust-versioned]
#
#   distribution   series ghi vào debian/changelog (noble, resolute, unstable…)
#   revision       phần sau dấu '-' của version gói: 0ppa1~noble1 (PPA), 1 (OBS)
#   rust-versioned vd. 1.85: series có rustc mặc định quá cũ (Ubuntu 24.04 có
#                  rustc 1.75 — workspace cần >= 1.85) ⇒ Build-Depends dùng gói
#                  cargo-1.85/rustc-1.85 của chính series đó và debian/rules đặt
#                  /usr/lib/rust-1.85/bin lên đầu PATH. Bỏ trống = cargo/rustc mặc định.
#                  "web" (dsc của OBS, DIST-PUB-2): Build-Depends
#                  "cargo-web (>= 1.85) | cargo (>= 1.85)" (tương tự rustc) — Debian 12
#                  chỉ có Rust >= 1.85 qua rustc-web/cargo-web (cài thẳng
#                  /usr/bin/rustc, /usr/bin/cargo ⇒ không cần PATH); Ubuntu không có
#                  -web ⇒ lấy nhánh sau. KHÔNG dùng cho PPA: Launchpad chỉ xét
#                  lựa chọn đầu.
#
# Biến môi trường:
#   DEB_CHANGED_BY  "Tên <email>" thay dòng ký của entry đầu (Launchpad gửi thư
#                   kết quả build cho địa chỉ này; trống = giữ debian/changelog).
#   DEB_SIGN_KEY    fingerprint GPG ⇒ ký .dsc/.changes (debsign). Trống = không ký.
#
# Không sửa debian/ của repo: mọi khác biệt theo series chỉ nằm trong bản giải nén
# tạm (cùng nguyên tắc R2-119 với .cargo/config.toml).
set -euo pipefail

TARBALL="${1:?dùng: build-deb-source.sh <orig.tar.gz> <out> <distribution> <revision> [rust-versioned]}"
OUT="${2:?thiếu thư mục ra}"
DIST="${3:?thiếu distribution}"
REV="${4:?thiếu revision}"
RUST_VER="${5:-}"

TARBALL="$(cd "$(dirname "$TARBALL")" && pwd)/$(basename "$TARBALL")"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"

base="$(basename "$TARBALL")"
[[ "$base" =~ ^textvn_([0-9][0-9.]*)\.orig\.tar\.gz$ ]] ||
    { echo "✗ tên tarball phải là textvn_<ver>.orig.tar.gz: $base" >&2; exit 1; }
VERSION="${BASH_REMATCH[1]}"
[[ "$REV" =~ ^[0-9A-Za-z.+~]+$ ]] || { echo "✗ revision không hợp lệ: $REV" >&2; exit 1; }
[[ "$DIST" =~ ^[a-z][a-z0-9-]*$ ]] || { echo "✗ distribution không hợp lệ: $DIST" >&2; exit 1; }
[[ -z "$RUST_VER" || "$RUST_VER" == web || "$RUST_VER" =~ ^1\.[0-9]+$ ]] || { echo "✗ rust-versioned không hợp lệ: $RUST_VER" >&2; exit 1; }

WORK="$(mktemp -d "${TMPDIR:-/tmp}/textvn-deb-XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
cp "$TARBALL" "$WORK/"
tar -xzf "$TARBALL" -C "$WORK"
SRC="$WORK/textvn-$VERSION"
[[ -d "$SRC/debian" && -f "$SRC/.cargo/config.toml" ]] ||
    { echo "✗ tarball thiếu debian/ hoặc .cargo/config.toml (không phải từ make-source-tarball.sh?)" >&2; exit 1; }

# 1. Entry đầu của debian/changelog → đúng version + distribution của upload này.
CL="$SRC/debian/changelog"
grep -q "^textvn ($VERSION-" <<<"$(head -n1 "$CL")" ||
    { echo "✗ debian/changelog ($(head -n1 "$CL")) không khớp version $VERSION" >&2; exit 1; }
sed -i "1s/^textvn ([^)]*) [^;]*;/textvn ($VERSION-$REV) $DIST;/" "$CL"
if [[ -n "${DEB_CHANGED_BY:-}" ]]; then
    [[ "$DEB_CHANGED_BY" =~ ^[^\<\>]+\ \<[^\<\>@\ ]+@[^\<\>\ ]+\>$ ]] ||
        { echo "✗ DEB_CHANGED_BY phải dạng 'Tên <email>'" >&2; exit 1; }
    first_sig="$(grep -n '^ -- ' "$CL" | head -n1 | cut -d: -f1)"
    date_part="$(sed -n "${first_sig}p" "$CL" | sed 's/^ -- .*>  //')"
    esc="$(printf '%s' "$DEB_CHANGED_BY" | sed 's/[&|\\]/\\&/g')"
    sed -i "${first_sig}s|^ -- .*\$| -- ${esc}  ${date_part}|" "$CL"
fi

# 1b. E203: tag cũ chưa có override_dh_clean ⇒ dh_clean xoá vendor/*/Cargo.toml.orig
#     trên máy build (cargo --offline lỗi checksum). Chèn vào bản tạm.
if ! grep -q '^override_dh_clean:' "$SRC/debian/rules"; then
    printf '\n# E203 (chèn bởi build-deb-source.sh)\noverride_dh_clean:\n\tdh_clean -Xvendor/\n' >> "$SRC/debian/rules"
fi
grep -q 'dh_clean -Xvendor/' "$SRC/debian/rules" ||
    { echo "✗ debian/rules có override_dh_clean nhưng không giữ vendor/ (E203)" >&2; exit 1; }

# 2. Rust theo series (Build-Depends + PATH) — chỉ trong bản tạm.
if [[ -n "$RUST_VER" ]]; then
    grep -qx ' cargo,' "$SRC/debian/control" && grep -qx ' rustc,' "$SRC/debian/control" ||
        { echo "✗ debian/control không có dòng ' cargo,' / ' rustc,' để thay" >&2; exit 1; }
fi
if [[ "$RUST_VER" == web ]]; then
    sed -i -e 's/^ cargo,$/ cargo-web (>= 1.85) | cargo (>= 1.85),/' \
        -e 's/^ rustc,$/ rustc-web (>= 1.85) | rustc (>= 1.85),/' "$SRC/debian/control"
elif [[ -n "$RUST_VER" ]]; then
    sed -i -e "s/^ cargo,\$/ cargo-$RUST_VER,/" -e "s/^ rustc,\$/ rustc-$RUST_VER,/" "$SRC/debian/control"
    awk -v d="/usr/lib/rust-$RUST_VER/bin" '
        { print }
        /^export RUSTUP_TOOLCHAIN/ && !done { print "export PATH := " d ":$(PATH)"; done = 1 }
        END { if (!done) exit 1 }' "$SRC/debian/rules" > "$WORK/rules" ||
        { echo "✗ debian/rules không có dòng export RUSTUP_TOOLCHAIN để chèn PATH" >&2; exit 1; }
    install -m755 "$WORK/rules" "$SRC/debian/rules"
fi

# 3. Source package (-d: không đòi Build-Depends trên máy tạo nguồn; -sa: kèm orig).
(cd "$SRC" && dpkg-buildpackage -S -d -sa -us -uc -nc >&2)
CHANGES="$WORK/textvn_${VERSION}-${REV}_source.changes"
[[ -f "$CHANGES" ]] || { echo "✗ không thấy $CHANGES" >&2; exit 1; }
if [[ -n "${DEB_SIGN_KEY:-}" ]]; then
    debsign --no-re-sign -k"$DEB_SIGN_KEY" "$CHANGES" >&2
fi
for f in "$WORK"/textvn_"$VERSION"*; do
    [[ -f "$f" ]] && cp "$f" "$OUT/"
done
echo "$OUT/$(basename "$CHANGES")"
