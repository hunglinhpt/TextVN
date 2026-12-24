# SPDX-License-Identifier: GPL-3.0-or-later
# run-distro-container.sh — MỘT nguồn cho khối docker-run E2E distro (G22, review ARM-L4:
# bản arm64 y nguyên bản x86_64 chỉ khác 1 dòng assert arch ⇒ sửa phụ thuộc distro ở một
# bên sẽ trôi bên kia). Dùng chung cho job linux-distro-matrix (x86_64) và phần arm64
# trong release.yml; luật deps dnf/zypper/apt + machine-id + user tester chỉ nằm ở đây.
#
# Cú pháp:
#   run-distro-container.sh <image> <tag> <mode> <tarball> <helpers-dir> <expect-arch|->
#     image       ảnh container (almalinux:8, debian:12, …)
#     tag         DISTRO_TAG (almalinux-8, ubuntu-22-04, …)
#     mode        el8 | matrix
#     tarball     đường dẫn gói TextVN-*-linux-*.tar.gz cần kiểm
#     helpers-dir thư mục chứa e2e_ibus / e2e_fcitx5 (đã tải từ artifact)
#     expect-arch "-" (không kiểm) hoặc aarch64 (container + runner phải đúng arch)

set -euo pipefail

IMAGE="$1"; TAG="$2"; MODE="$3"; TARBALL="$4"; HELPERS="$5"; EXPECT_ARCH="$6"

if [[ ! -s "$TARBALL" ]]; then
  echo "run-distro-container: không thấy gói $TARBALL" >&2
  exit 1
fi

chmod +x "$HELPERS/e2e_ibus" "$HELPERS/e2e_fcitx5" 2>/dev/null || true
TARBALL_NAME="$(basename "$TARBALL")"
HOST_UID="$(id -u)"
HOST_GID="$(id -g)"

# E195: kéo image có thử lại (Docker Hub 502 làm đỏ cả job).
bash "$(dirname "${BASH_SOURCE[0]}")/docker-pull-retry.sh" "$IMAGE"
docker run --rm \
  -v "$PWD:/src:ro" \
  -e DISTRO_TAG="$TAG" \
  -e TEST_MODE="$MODE" \
  -e TARBALL_NAME="$TARBALL_NAME" \
  -e HOST_UID="$HOST_UID" \
  -e HOST_GID="$HOST_GID" \
  -e EXPECT_ARCH="$EXPECT_ARCH" \
  "$IMAGE" bash -euo pipefail -c '
    # E181: zypper/dnf không có trần thời gian — mirror treo làm job im lặng tới hết giờ (30 phút).
    # tv_pkg: mỗi lần tối đa 420 s, thử lại 3 lần (3 × 420 s + nghỉ < 25 phút, dưới timeout 30 phút của job);
    # lỗi thì in 20 dòng cuối thay vì nuốt hết đầu ra.
    # E197: kho openSUSE Tumbleweed có lúc trả metadata hỏng/đang đồng bộ trong vài phút — zypper BỎ QUA kho
    # lỗi rồi báo "No provider of ..." (exit 104) chỉ sau vài giây; ba lần thử cách nhau 15 s rơi gọn trong
    # cùng sự cố (release.yml 48974165082). Nghỉ tăng dần 30/60 s (trần cả hàm 3 × 420 + 90 + 2 × 150 + 120 s < 30 phút, dưới timeout job) và trước lần thử lại zypper xoá metadata cũ
    # + refresh ép buộc; in lỗi refresh (trước đây bị đẩy khỏi 20 dòng cuối).
    tv_pkg() {
      local n rc pause=30
      for n in 1 2 3; do
        if [[ "$n" -gt 1 && "$1" == zypper ]]; then
          timeout 60 zypper --non-interactive clean --metadata >/dev/null 2>&1 || true
          timeout 90 zypper --non-interactive --gpg-auto-import-keys refresh --force >/tmp/tv-refresh.log 2>&1 \
            || { echo "run-distro-container: zypper refresh lỗi:" >&2; grep -iE "error|fail|invalid" /tmp/tv-refresh.log | tail -n 10 >&2 || true; }
          # E224: ảnh Tumbleweed có lúc mới hơn mirror nên gói đòi đúng phiên bản không cài được; lần cuối đưa
          # ảnh về đúng bộ gói mà mirror đang có.
          if [[ "$n" -eq 3 && "${DISTRO_TAG:-}" == *tumbleweed* ]]; then
            timeout 120 zypper --non-interactive dup --no-recommends >/dev/null 2>&1 || true
          fi
        fi
        timeout 420 "$@" >/tmp/tv-pkg.log 2>&1 && return 0
        rc=$?
        echo "run-distro-container: $1 lần $n/3 thất bại (exit $rc; 124 = treo quá 420 s)" >&2
        grep -iE "error|invalid|skipping repository" /tmp/tv-pkg.log | tail -n 10 >&2 || true
        tail -n 20 /tmp/tv-pkg.log >&2 || true
        [[ "$n" -lt 3 ]] && sleep "$pause"
        pause=$((pause * 2))
      done
      return 1
    }
    if [[ "$EXPECT_ARCH" != "-" ]]; then
      test "$(uname -m)" = "$EXPECT_ARCH"
    fi
    case "$DISTRO_TAG" in
      almalinux-8|almalinux-9)
        tv_pkg dnf install -y --setopt=install_weak_deps=False \
          ibus gtk3 dbus-daemon dbus-tools procps-ng gawk dconf xkeyboard-config diffutils findutils tar gzip shadow-utils util-linux
        ;;
      almalinux-10)
        # EL10: không có fcitx5 ở kho gốc (EPEL) — chỉ IBus như EL9; GTK4 có sẵn.
        tv_pkg dnf install -y --setopt=install_weak_deps=False \
          ibus gtk4 dbus-daemon dbus-tools procps-ng gawk dconf xkeyboard-config diffutils findutils tar gzip shadow-utils util-linux
        ;;
      fedora-41|fedora-42|fedora-43)
        tv_pkg dnf install -y --setopt=install_weak_deps=False \
          ibus fcitx5 gtk4 dbus-daemon dbus-tools procps-ng gawk dconf xkeyboard-config diffutils findutils tar gzip shadow-utils util-linux
        if [[ ! -s /etc/machine-id ]]; then
          dbus-uuidgen > /etc/machine-id
          chmod 0444 /etc/machine-id
        fi
        ;;
      opensuse-leap-15-6)
        # E181 (lần 2, tag v0.2.117): CDN cdn.opensuse.org treo ở metadata các kho update/backports/sle
        # (deltainfo.xml.gz timeout) suốt nhiều giờ, mỗi lần zypper refresh hết 10 phút. Gói kiểm thử
        # đều có trong kho OSS gốc ⇒ tắt các kho update trước khi cài.
        timeout 60 zypper --non-interactive modifyrepo --disable repo-update repo-backports-update repo-sle-update >/dev/null 2>&1 || true
        tv_pkg zypper --non-interactive install --no-recommends \
          ibus libgtk-3-0 dbus-1 procps gawk dconf xkeyboard-config diffutils findutils tar gzip glib2-tools shadow util-linux
        ;;
      opensuse-tumbleweed)
        # E197: chỉ cần kho OSS; non-oss/openh264 (codecs.opensuse.org) chỉ thêm điểm hỏng mạng.
        timeout 60 zypper --non-interactive modifyrepo --disable repo-non-oss repo-openh264 >/dev/null 2>&1 || true
        tv_pkg zypper --non-interactive install --no-recommends \
          ibus fcitx5 libgtk-4-1 dbus-1 dbus-1-daemon procps gawk dconf xkeyboard-config diffutils findutils tar gzip glib2-tools shadow util-linux
        if [[ ! -s /etc/machine-id ]]; then
          dbus-uuidgen > /etc/machine-id
          chmod 0444 /etc/machine-id
        fi
        ;;
      ubuntu-22-04|ubuntu-24-04|ubuntu-26-04|mint-22|debian-12|debian-13)
        export DEBIAN_FRONTEND=noninteractive
        apt-get -o Acquire::Retries=5 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 update -qq
        apt-get -o Acquire::Retries=5 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 install -y -qq --no-install-recommends \
          ibus fcitx5 fcitx5-modules libgtk-4-1 dbus dbus-x11 procps gawk dconf-cli xkb-data diffutils findutils tar gzip libdbus-1-3 >/dev/null
        ;;
      *)
        echo "run-distro-container: DISTRO_TAG lạ: $DISTRO_TAG" >&2
        exit 1
        ;;
    esac
    groupadd -f -g "$HOST_GID" tester || true
    useradd -m -u "$HOST_UID" -g "$HOST_GID" -o tester
    if [[ "$TEST_MODE" == el8 ]]; then
      su -s /bin/bash tester -c "LC_ALL=C.UTF-8 LANG=C.UTF-8 bash /src/scripts/test-linux-el8-package.sh /src/dist/$TARBALL_NAME /src/e2e-helpers/e2e_ibus"
      LC_ALL=C.UTF-8 LANG=C.UTF-8 bash /src/scripts/test-linux-el8-package.sh --system-only /src/dist/$TARBALL_NAME /src/e2e-helpers/e2e_ibus
    else
      su -s /bin/bash tester -c "LC_ALL=C.UTF-8 LANG=C.UTF-8 bash /src/scripts/test-linux-distro-matrix.sh $DISTRO_TAG /src/dist/$TARBALL_NAME /src/e2e-helpers/e2e_ibus /src/e2e-helpers/e2e_fcitx5"
      LC_ALL=C.UTF-8 LANG=C.UTF-8 bash /src/scripts/test-linux-distro-matrix.sh --system-only "$DISTRO_TAG" "/src/dist/$TARBALL_NAME" /src/e2e-helpers/e2e_ibus /src/e2e-helpers/e2e_fcitx5
    fi
  '
