#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# publish-obs.sh — đẩy source lên Open Build Service (build.opensuse.org) qua
# REST API, chờ build xong và báo kết quả theo từng repo — DIST-PUB-1,
# docs/release/linux-distribution.md §4c.
#
#   publish-obs.sh <thư-mục-nguồn>
#
# <thư-mục-nguồn> chứa: textvn_<ver>.orig.tar.gz, textvn_<ver>-1.dsc,
# textvn_<ver>-1.debian.tar.xz (gói deb cho repo Debian/Ubuntu) và textvn.spec
# (đã điền — repo Fedora/openSUSE). OBS tự chọn công thức theo loại repo.
#
# Env bắt buộc: OBS_USERNAME, OBS_PASSWORD (tài khoản openSUSE).
# Env tuỳ chọn:
#   OBS_API      (mặc định https://api.opensuse.org)
#   OBS_PROJECT  (mặc định home:<OBS_USERNAME>:textvn — tạo nếu chưa có)
#   OBS_REPOSITORIES  mỗi dòng "<tên-repo> <project>/<repo>[,<project>/<repo>…] <arch,arch>"
#                (nhiều path = thứ tự tìm gói, vd. SLES cần thêm PackageHub
#                openSUSE:Backports cho Fcitx5); repo có một project gốc không
#                tồn tại trên OBS bị bỏ qua (cảnh báo).
#   OBS_PRJCONF  nội dung _config của project (mặc định: Prefer: libjpeg62-turbo-dev)
#   OBS_WAIT_MINUTES  (mặc định 150; 0 = không chờ kết quả build)
set -euo pipefail

SRC="${1:?dùng: publish-obs.sh <thư-mục-nguồn>}"
: "${OBS_USERNAME:?thiếu OBS_USERNAME}" "${OBS_PASSWORD:?thiếu OBS_PASSWORD}"
API="${OBS_API:-https://api.opensuse.org}"
PRJ="${OBS_PROJECT:-home:$OBS_USERNAME:textvn}"
PKG="textvn"
WAIT="${OBS_WAIT_MINUTES:-150}"
DEFAULT_REPOS="openSUSE_Tumbleweed openSUSE:Factory/snapshot x86_64
openSUSE_Leap_16.0 openSUSE:Leap:16.0/standard x86_64
Fedora_45 Fedora:45/standard x86_64
Fedora_44 Fedora:44/standard x86_64
Fedora_43 Fedora:43/standard x86_64
SLE_15_SP7 openSUSE:Backports:SLE-15-SP7/standard,SUSE:SLE-15-SP7:Update/standard x86_64
Debian_13 Debian:13/standard x86_64
Debian_12 Debian:12/standard x86_64
xUbuntu_26.04 Ubuntu:26.04/universe x86_64"
REPOS="${OBS_REPOSITORIES:-$DEFAULT_REPOS}"

CURL=(curl -fsS --retry 5 --retry-delay 5 --retry-all-errors --max-time 900 -u "$OBS_USERNAME:$OBS_PASSWORD")
xml_escape() { sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g' -e 's/"/\&quot;/g'; }
status_of() { curl -s -o /dev/null -w '%{http_code}' --max-time 60 -u "$OBS_USERNAME:$OBS_PASSWORD" "$API$1"; }

[[ "$PRJ" =~ ^[A-Za-z0-9:._-]+$ ]] || { echo "✗ OBS_PROJECT không hợp lệ: $PRJ" >&2; exit 1; }
shopt -s nullglob
files=("$SRC"/textvn_*.orig.tar.gz "$SRC"/textvn_*-1.dsc "$SRC"/textvn_*-1.debian.tar.xz "$SRC"/textvn.spec)
[[ ${#files[@]} -eq 4 ]] || { echo "✗ $SRC phải có đúng orig.tar.gz, -1.dsc, -1.debian.tar.xz, textvn.spec (thấy ${#files[@]})" >&2; exit 1; }

# 0. Đăng nhập được không (lỗi rõ ràng thay vì 401 giữa chừng).
code="$(status_of "/person/$OBS_USERNAME")"
[[ "$code" == 200 ]] || { echo "✗ OBS đăng nhập thất bại (HTTP $code) — kiểm secret OBS_USERNAME/OBS_PASSWORD" >&2; exit 1; }

# 1. Project + repo (chỉ repo có project gốc tồn tại).
repo_xml=""
while read -r name path arches; do
    [[ -n "${name:-}" ]] || continue
    paths="" missing=""
    for p in ${path//,/ }; do
        base="${p%/*}"; brepo="${p##*/}"
        if [[ "$(status_of "/source/$base/_meta")" != 200 ]]; then missing="$base"; break; fi
        paths+="<path project=\"$base\" repository=\"$brepo\"/>"
    done
    if [[ -n "$missing" ]]; then
        echo "::warning::OBS: không có project gốc $missing — bỏ repo $name" >&2
        continue
    fi
    repo_xml+="  <repository name=\"$name\">$paths"
    for a in ${arches//,/ }; do repo_xml+="<arch>$a</arch>"; done
    repo_xml+="</repository>"$'\n'
done <<<"$REPOS"
[[ -n "$repo_xml" ]] || { echo "✗ không còn repo OBS nào hợp lệ" >&2; exit 1; }

printf '<project name="%s">\n  <title>TextVN</title>\n  <description>Bộ gõ tiếng Việt TextVN (IBus, Fcitx5) — https://github.com/hunglinhpt/TextVN</description>\n  <person userid="%s" role="maintainer"/>\n%s</project>\n' \
    "$PRJ" "$(printf '%s' "$OBS_USERNAME" | xml_escape)" "$repo_xml" > /tmp/obs-prj-meta.xml
"${CURL[@]}" -X PUT -T /tmp/obs-prj-meta.xml "$API/source/$PRJ/_meta" >/dev/null
# prjconf: Debian có hai gói cùng cung cấp libjpeg-dev (gdk-pixbuf/libtiff kéo
# theo) ⇒ OBS báo unresolvable "have choice for libjpeg-dev" (Debian_13, 0.2.119)
# nếu không chỉ định. Prefer gói không tồn tại ở distro khác thì OBS bỏ qua.
printf '%s\n' "${OBS_PRJCONF:-Prefer: libjpeg62-turbo-dev}" > /tmp/obs-prjconf
"${CURL[@]}" -X PUT -T /tmp/obs-prjconf "$API/source/$PRJ/_config" >/dev/null
printf '<package name="%s" project="%s">\n  <title>TextVN</title>\n  <description>Vietnamese input method (Telex, VNI, VIQR) for IBus and Fcitx5</description>\n  <url>https://github.com/hunglinhpt/TextVN</url>\n</package>\n' \
    "$PKG" "$PRJ" > /tmp/obs-pkg-meta.xml
"${CURL[@]}" -X PUT -T /tmp/obs-pkg-meta.xml "$API/source/$PRJ/$PKG/_meta" >/dev/null
echo "==> OBS project $PRJ (repo: $(grep -c '<repository' /tmp/obs-prj-meta.xml))"

# 2. Upload vào kho tạm (rev=repository) rồi commitfilelist một lần = một
#    revision, file cũ của bản trước tự rơi khỏi danh sách.
list="<directory>"
for f in "${files[@]}"; do
    b="$(basename "$f")"
    echo "==> upload $b ($(du -h "$f" | cut -f1))"
    "${CURL[@]}" -X PUT -T "$f" "$API/source/$PRJ/$PKG/$b?rev=repository" >/dev/null
    list+="<entry name=\"$b\" md5=\"$(md5sum "$f" | cut -d' ' -f1)\"/>"
done
list+="</directory>"
ver="$(basename "$SRC"/textvn_*.orig.tar.gz | sed 's/^textvn_\(.*\)\.orig\.tar\.gz$/\1/')"
"${CURL[@]}" -X POST -H 'Content-Type: application/xml' --data "$list" \
    "$API/source/$PRJ/$PKG?cmd=commitfilelist&comment=TextVN+$ver" >/dev/null
echo "==> đã commit TextVN $ver lên $PRJ/$PKG"
echo "    https://build.opensuse.org/package/show/$PRJ/$PKG"

# 3. Chờ build: mọi (repo, arch) về trạng thái cuối; failed/unresolvable/broken = đỏ.
[[ "$WAIT" -gt 0 ]] || exit 0
deadline=$(( $(date +%s) + WAIT * 60 ))
sleep 60
while :; do
    res="$("${CURL[@]}" "$API/build/$PRJ/_result?package=$PKG&multibuild=1&locallink=1" || true)"
    lines="$(grep -o '<result [^>]*>\|<status [^>]*code="[a-z]*"' <<<"$res" |
        sed -n 's/.*repository="\([^"]*\)".*arch="\([^"]*\)".*/R \1\/\2/p; s/.*code="\([a-z]*\)".*/S \1/p' |
        awk '/^R /{r=$2} /^S /{print r, $2}')"
    pending="$(awk '$2 !~ /^(succeeded|failed|unresolvable|broken|excluded|disabled)$/' <<<"$lines")"
    dirty="$(grep -c 'dirty="true"' <<<"$res" || true)"
    if [[ -n "$lines" && -z "$pending" && "$dirty" == 0 ]]; then break; fi
    if [[ "$(date +%s)" -ge "$deadline" ]]; then
        echo "✗ quá ${WAIT} phút OBS chưa build xong:"; echo "$lines"; exit 1
    fi
    sleep 60
done
echo "$lines"
bad="$(awk '$2 ~ /^(failed|unresolvable|broken)$/' <<<"$lines")"
if [[ -n "$bad" ]]; then
    echo "✗ OBS build lỗi:" >&2; echo "$bad" >&2
    while read -r ra code; do
        if [[ "$code" == unresolvable || "$code" == broken ]]; then
            # Không có log build — lý do (gói thiếu) nằm trong <details> của _result.
            echo "--- $ra $code: $("${CURL[@]}" "$API/build/$PRJ/_result?package=$PKG&repository=${ra%/*}&arch=${ra#*/}" 2>/dev/null |
                sed -n 's:.*<details>\(.*\)</details>.*:\1:p' | head -5)" >&2
            continue
        fi
        echo "--- log $ra (cuối) ---" >&2
        "${CURL[@]}" "$API/build/$PRJ/${ra%/*}/${ra#*/}/$PKG/_log?nostream=1&start=-12000" 2>/dev/null | tail -60 >&2 || true
    done <<<"$bad"
    exit 1
fi
echo "✓ OBS build xong mọi repo."
