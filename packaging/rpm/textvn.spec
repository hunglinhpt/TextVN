# SPDX-License-Identifier: GPL-3.0-or-later
# textvn.spec — gói RPM cho Fedora COPR và OBS (Fedora, openSUSE) — DIST-PUB-1.
#
# KHÔNG build trực tiếp file này: @VERSION@/@CHANGELOG_DATE@ do
# tools/release/build-srpm.sh điền từ Cargo.toml của tag (không thêm "site
# version" thứ 16 cho check-version-sync). Source0 là tarball vendored của
# tools/release/make-source-tarball.sh (máy build COPR/OBS không có Internet —
# .cargo/config.toml trong tarball ép cargo dùng vendor/).
#
# Bố cục cài đặt giống debian/rules: engine IBus ở libexec (component XML trỏ
# đường dẫn cuối; `textvn doctor` đã biết ../libexec/ibus-engine-textvn), addon
# Fcitx5 ở %{_libdir}/fcitx5 mà fcitx5 của distro nạp.

# Engine Rust là staticlib liên kết vào adapter C/C++; debuginfo Rust qua
# CMake không ổn định giữa Fedora/openSUSE ⇒ tắt gói debuginfo.
%global debug_package %{nil}

# Bản doanh nghiệp (DIST-PUB-2, COPR chroot epel-8/9/10): không nhánh EPEL nào
# có fcitx5-devel (packages.fedoraproject.org/pkgs/fcitx5 — chỉ Fedora) ⇒ RHEL,
# Alma, Rocky, Oracle chỉ có engine IBus (bộ gõ mặc định của RHEL). RHEL 8
# không có GTK4 ⇒ ứng dụng cài đặt build GTK3 (adapters/linux-settings
# TEXTVN_GTK_MAJOR=3, giống tarball EL8 của release.yml).
%if 0%{?rhel}
%global with_fcitx5 0
%else
%global with_fcitx5 1
%endif
%if 0%{?rhel} && 0%{?rhel} < 9
%global gtk_major 3
%global gtk_devel gtk3-devel
%else
%global gtk_major 4
%global gtk_devel gtk4-devel
%endif

Name:           textvn
Version:        @VERSION@
Release:        1%{?dist}
Summary:        Vietnamese input method (Telex, VNI, VIQR) for IBus and Fcitx5
License:        GPL-3.0-or-later
URL:            https://github.com/hunglinhpt/TextVN
Source0:        textvn_%{version}.orig.tar.gz

ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.85
BuildRequires:  rust >= 1.85
BuildRequires:  cmake
BuildRequires:  gcc
BuildRequires:  gcc-c++
BuildRequires:  make
BuildRequires:  pkgconfig
BuildRequires:  ibus-devel
%if %{with_fcitx5}
BuildRequires:  fcitx5-devel
%endif
BuildRequires:  %{gtk_devel}
%if 0%{?suse_version}
# openSUSE kiểm thư mục không có chủ sau build: icons/hicolor thuộc gói này.
BuildRequires:  hicolor-icon-theme
%endif

%if %{with_fcitx5}
Recommends:     (ibus or fcitx5)
%else
Requires:       ibus
%endif
%if 0%{?suse_version}
Recommends:     libenchant-2-2
%else
Recommends:     enchant2
Recommends:     hunspell-vi
%endif

%description
TextVN converts keystrokes into Vietnamese with tone marks (Telex, VNI, VIQR
and Simple Telex styles) using a shared Rust engine on Windows, macOS and
Linux. This package provides the IBus engine, the Fcitx5 addon and the GTK4
settings application.

The input method is loaded by the session's ibus-daemon or fcitx5, so this
package installs it system-wide.

%prep
%autosetup -n textvn-%{version}

%build
export RUSTUP_TOOLCHAIN=system
cargo build --release --offline --locked -p textvn-ffi
cargo build --release --offline --locked -p textvn-cli
adapters="ibus settings"
%if %{with_fcitx5}
adapters="ibus fcitx5 settings"
%endif
for a in $adapters; do
    cmake -S adapters/linux-$a -B build-$a -DCMAKE_BUILD_TYPE=Release -DTEXTVN_GTK_MAJOR=%{gtk_major}
    cmake --build build-$a -j%{?_smp_build_ncpus}%{!?_smp_build_ncpus:2}
done

%install
install -Dm755 target/release/textvn-cli %{buildroot}%{_bindir}/textvn
install -Dm755 build-settings/textvn-settings %{buildroot}%{_bindir}/textvn-settings
install -Dm755 build-ibus/textvn-ibus-engine %{buildroot}%{_libexecdir}/ibus-engine-textvn
mkdir -p %{buildroot}%{_datadir}/ibus/component
sed -e 's|/usr/lib/textvn/textvn-ibus-engine|%{_libexecdir}/ibus-engine-textvn|' \
    packaging/linux/ibus/textvn.xml > %{buildroot}%{_datadir}/ibus/component/textvn.xml
%if %{with_fcitx5}
install -Dm755 build-fcitx5/libtextvn-fcitx5.so %{buildroot}%{_libdir}/fcitx5/libtextvn-fcitx5.so
install -Dm644 packaging/linux/fcitx5/addon/textvn.conf %{buildroot}%{_datadir}/fcitx5/addon/textvn.conf
install -Dm644 packaging/linux/fcitx5/inputmethod/textvn.conf %{buildroot}%{_datadir}/fcitx5/inputmethod/textvn.conf
%endif
for icon in textvn_v textvn_e; do
    install -Dm644 resources/icons/$icon.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/$icon.svg
    install -Dm644 resources/icons/$icon.png %{buildroot}%{_datadir}/icons/hicolor/128x128/apps/$icon.png
done
install -Dm644 packaging/linux/desktop/textvn-settings.desktop %{buildroot}%{_datadir}/applications/textvn-settings.desktop
install -Dm644 packaging/linux/desktop/textvn-check-file.desktop %{buildroot}%{_datadir}/applications/textvn-check-file.desktop
install -Dm644 packaging/linux/kio/textvn-check-file.desktop %{buildroot}%{_datadir}/kio/servicemenus/textvn-check-file.desktop
install -Dm644 packaging/linux/appstream/io.github.hunglinhpt.textvn.metainfo.xml \
    %{buildroot}%{_datadir}/metainfo/io.github.hunglinhpt.textvn.metainfo.xml
grep -q '%{_libexecdir}/ibus-engine-textvn' %{buildroot}%{_datadir}/ibus/component/textvn.xml
! grep -q '/usr/lib/textvn/' %{buildroot}%{_datadir}/ibus/component/textvn.xml

%check
export RUSTUP_TOOLCHAIN=system
cargo test --release --offline --locked -p textvn-core

# Giống hệt khối UPG-02 trong debian/preinst (gate: scripts/test-linux-replace-old.sh).
# `exit 0`: scriptlet lỗi làm rpm dừng cả lần cài.
%pre
# UPG-02 begin (E242): bản tarball cài bằng "sudo ./install.sh --system" cùng nằm ở /usr. Gỡ nó
# trước khi trình quản lý gói chép tệp, bằng chính uninstall.sh của nó (cấu hình được giữ).
old=/usr/share/textvn
if [ -f "$old/install-manifest.txt" ] && [ -x "$old/uninstall.sh" ]; then
    echo "TextVN: gỡ bản cũ cài bằng tarball ở /usr trước khi cài gói."
    "$old/uninstall.sh" --no-restart >/dev/null 2>&1 ||
        echo "TextVN: chưa gỡ hết bản tarball cũ ở /usr, tiếp tục cài gói." >&2
fi
# Gói không sửa thư mục HOME của ai: bản trong ~/.local chỉ được nhắc kèm lệnh gỡ.
if [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != root ]; then
    home="$(getent passwd "$SUDO_USER" | cut -d: -f6)" || home=""
    if [ -n "$home" ] && [ -f "$home/.local/share/textvn/install-manifest.txt" ]; then
        echo "TextVN: tài khoản $SUDO_USER còn bản cũ trong ~/.local và máy sẽ dùng bản đó."
        echo "TextVN: gỡ bằng lệnh (không dùng sudo): ~/.local/share/textvn/uninstall.sh"
    fi
fi
# UPG-02 end
exit 0

%files
%license LICENSE
%doc README.md CHANGELOG.md docs/user-guide.md
%{_bindir}/textvn
%{_bindir}/textvn-settings
%{_libexecdir}/ibus-engine-textvn
%dir %{_datadir}/ibus
%dir %{_datadir}/ibus/component
%{_datadir}/ibus/component/textvn.xml
%if %{with_fcitx5}
%dir %{_libdir}/fcitx5
%{_libdir}/fcitx5/libtextvn-fcitx5.so
%dir %{_datadir}/fcitx5
%dir %{_datadir}/fcitx5/addon
%dir %{_datadir}/fcitx5/inputmethod
%{_datadir}/fcitx5/addon/textvn.conf
%{_datadir}/fcitx5/inputmethod/textvn.conf
%endif
%{_datadir}/icons/hicolor/scalable/apps/textvn_v.svg
%{_datadir}/icons/hicolor/scalable/apps/textvn_e.svg
%{_datadir}/icons/hicolor/128x128/apps/textvn_v.png
%{_datadir}/icons/hicolor/128x128/apps/textvn_e.png
%{_datadir}/applications/textvn-settings.desktop
%{_datadir}/applications/textvn-check-file.desktop
%dir %{_datadir}/kio
%dir %{_datadir}/kio/servicemenus
%{_datadir}/kio/servicemenus/textvn-check-file.desktop
%{_datadir}/metainfo/io.github.hunglinhpt.textvn.metainfo.xml

%changelog
* @CHANGELOG_DATE@ Bui Hung Linh <hunglinhpt@users.noreply.github.com> - @VERSION@-1
- TextVN @VERSION@: https://github.com/hunglinhpt/TextVN/blob/v@VERSION@/CHANGELOG.md
