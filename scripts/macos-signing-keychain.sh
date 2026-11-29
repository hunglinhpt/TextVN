#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# ARM-M3 — keychain tạm cho ký Developer ID trên runner macOS (docs/release/signing-status-mac.md §3/§4).
#
#   scripts/macos-signing-keychain.sh --available   # exit 0 nếu đủ secret để ký (không in giá trị)
#   scripts/macos-signing-keychain.sh setup         # nạp .p12 vào keychain tạm, ghi biến cho bước sau
#   scripts/macos-signing-keychain.sh cleanup       # xoá keychain tạm (gọi với if: always())
#   scripts/macos-signing-keychain.sh --self-test   # CI: chứng thư TỰ KÝ ⇒ setup ⇒ codesign ⇒ verify ⇒ cleanup
#
# Biến vào (GitHub secrets — không bao giờ in ra):
#   APPLE_DEVELOPER_ID_APP_P12        base64 của .p12 "Developer ID Application: <Tên> (<TEAMID>)"
#   APPLE_DEVELOPER_ID_INSTALLER_P12  base64 của .p12 "Developer ID Installer: <Tên> (<TEAMID>)" (tuỳ chọn)
#   APPLE_SIGNING_P12_PASSWORD        mật khẩu chung của các .p12
# Biến ra (ghi vào $GITHUB_ENV nếu có, luôn in tên identity — tên identity không phải bí mật):
#   APPLE_KEYCHAIN, APPLE_DEVELOPER_ID_APP, DEVELOPER_ID_INSTALLER  (scripts/build-macos.sh,
#   scripts/package-macos-pkg.sh đọc đúng các tên này).
#
# Giữ tương thích bash 3.2 (macOS /bin/bash): không mảng kết hợp, không cú pháp đổi hoa/thường của bash 4.
set -euo pipefail

KC_DIR="${RUNNER_TEMP:-${TMPDIR:-/tmp}}"
KC_PATH="$KC_DIR/textvn-signing.keychain-db"
KC_PASS_FILE="$KC_DIR/textvn-signing.pass"

emit() { # emit NAME VALUE — cho bước sau của job + stdout (chỉ dùng cho giá trị không bí mật)
    if [ -n "${GITHUB_ENV:-}" ]; then
        printf '%s=%s\n' "$1" "$2" >>"$GITHUB_ENV"
    fi
    printf '%s=%s\n' "$1" "$2"
}

available() {
    [ -n "${APPLE_DEVELOPER_ID_APP_P12:-}" ] && [ -n "${APPLE_SIGNING_P12_PASSWORD:-}" ]
}

import_p12() { # import_p12 <base64> <tên tệp tạm>
    local p12="$KC_DIR/$2.p12"
    printf '%s' "$1" | base64 --decode >"$p12"
    security import "$p12" -k "$KC_PATH" -P "$APPLE_SIGNING_P12_PASSWORD" \
        -T /usr/bin/codesign -T /usr/bin/productsign -T /usr/bin/security >/dev/null
    rm -f "$p12"
}

identity_matching() { # identity_matching <tiền tố CN> — tên identity đầu tiên trong keychain tạm
    # Không dùng `-v`: chứng thư tự ký của --self-test là "không tin cậy" nhưng vẫn ký được; với
    # Developer ID thật codesign/spctl tự kiểm độ tin cậy ở bước sau.
    security find-identity "$KC_PATH" 2>/dev/null |
        sed -n "s/^ *[0-9][0-9]*) [0-9A-F]\{40\} \"\($1[^\"]*\)\".*\$/\1/p" | head -1
}

setup() {
    if ! available; then
        echo "::warning title=ARM-M3::Thiếu secret APPLE_DEVELOPER_ID_APP_P12/APPLE_SIGNING_P12_PASSWORD — bundle ký AD-HOC, .pkg chưa ký, chưa notarize (signing-status-mac.md §4)."
        return 0
    fi
    local kc_pass
    kc_pass="$(openssl rand -hex 24)"
    printf '%s' "$kc_pass" >"$KC_PASS_FILE"
    chmod 600 "$KC_PASS_FILE"
    rm -f "$KC_PATH"
    security create-keychain -p "$kc_pass" "$KC_PATH"
    security set-keychain-settings -lut 21600 "$KC_PATH"
    security unlock-keychain -p "$kc_pass" "$KC_PATH"
    import_p12 "$APPLE_DEVELOPER_ID_APP_P12" app
    if [ -n "${APPLE_DEVELOPER_ID_INSTALLER_P12:-}" ]; then
        import_p12 "$APPLE_DEVELOPER_ID_INSTALLER_P12" installer
    fi
    # codesign/productsign dùng khoá không hỏi mật khẩu (thiếu bước này ⇒ errSecInternalComponent trên CI).
    security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$kc_pass" "$KC_PATH" >/dev/null
    # Thêm vào danh sách tìm kiếm (giữ keychain cũ của user).
    # shellcheck disable=SC2046
    security list-keychains -d user -s "$KC_PATH" $(security list-keychains -d user | tr -d '"')
    local app inst
    app="${APPLE_DEVELOPER_ID_APP:-$(identity_matching "${TEXTVN_APP_IDENTITY_PREFIX:-Developer ID Application}")}"
    if [ -z "$app" ]; then
        echo "FATAL: .p12 không chứa identity '${TEXTVN_APP_IDENTITY_PREFIX:-Developer ID Application}'" >&2
        return 1
    fi
    emit APPLE_KEYCHAIN "$KC_PATH"
    emit APPLE_DEVELOPER_ID_APP "$app"
    inst="${DEVELOPER_ID_INSTALLER:-$(identity_matching "Developer ID Installer")}"
    if [ -n "$inst" ]; then
        emit DEVELOPER_ID_INSTALLER "$inst"
    fi
}

cleanup() {
    if [ -f "$KC_PATH" ]; then
        security delete-keychain "$KC_PATH" || true
    fi
    rm -f "$KC_PASS_FILE"
}

self_test() {
    # Chứng thư TỰ KÝ (không phải Developer ID — không notarize được): kiểm đúng đường keychain tạm →
    # codesign hardened runtime → verify mà release.yml dùng khi có secret thật. LibreSSL hệ thống
    # (/usr/bin/openssl) xuất .p12 mà `security import` đọc được.
    local work cn ossl
    work="$(mktemp -d)"
    # E113: trap chạy SAU khi hàm đã trả về (biến `local` không còn) ⇒ dùng biến toàn cục, không lỗi với `set -u`.
    SELF_TEST_WORK="$work"
    trap 'cleanup; rm -rf "${SELF_TEST_WORK:-}"' EXIT
    ossl=/usr/bin/openssl
    [ -x "$ossl" ] || ossl=openssl
    cn="TextVN CI Self-Test Code Signing"
    cat >"$work/req.cnf" <<EOF
[req]
distinguished_name = dn
x509_extensions = ext
prompt = no
[dn]
CN = $cn
[ext]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
EOF
    "$ossl" req -x509 -newkey rsa:2048 -nodes -days 1 -config "$work/req.cnf" \
        -keyout "$work/key.pem" -out "$work/cert.pem" 2>/dev/null
    local pw
    pw="$("$ossl" rand -hex 12)"
    "$ossl" pkcs12 -export -inkey "$work/key.pem" -in "$work/cert.pem" -name "$cn" \
        -passout "pass:$pw" -out "$work/self.p12"
    APPLE_DEVELOPER_ID_APP_P12="$(base64 <"$work/self.p12" | tr -d '\n')"
    APPLE_SIGNING_P12_PASSWORD="$pw"
    export APPLE_DEVELOPER_ID_APP_P12 APPLE_SIGNING_P12_PASSWORD
    unset APPLE_DEVELOPER_ID_APP DEVELOPER_ID_INSTALLER APPLE_DEVELOPER_ID_INSTALLER_P12
    available || { echo "FATAL: --available sai khi đã có secret" >&2; return 1; }
    local out
    out="$(GITHUB_ENV='' TEXTVN_APP_IDENTITY_PREFIX="$cn" setup)"
    echo "$out" | grep -q "^APPLE_KEYCHAIN=$KC_PATH\$" || { echo "FATAL: setup không xuất APPLE_KEYCHAIN" >&2; return 1; }
    echo "$out" | grep -q "^APPLE_DEVELOPER_ID_APP=$cn\$" || { echo "FATAL: setup không tìm ra identity" >&2; return 1; }
    # Bundle mẫu: một tệp thực thi Mach-O thật (bản sao /usr/bin/true) trong cấu trúc .app tối thiểu.
    local app="$work/Probe.app"
    mkdir -p "$app/Contents/MacOS"
    cp /usr/bin/true "$app/Contents/MacOS/Probe"
    cat >"$app/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>io.github.hunglinhpt.textvn.signprobe</string>
<key>CFBundleExecutable</key><string>Probe</string>
<key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
EOF
    codesign --force --options runtime --timestamp=none --keychain "$KC_PATH" -s "$cn" "$app"
    codesign --verify --strict --verbose=2 "$app"
    codesign -dvv "$app" 2>&1 | grep -q "Authority=$cn" || { echo "FATAL: chữ ký không mang identity tự ký" >&2; return 1; }
    codesign -dvv "$app" 2>&1 | grep -q 'flags=.*runtime' || { echo "FATAL: thiếu hardened runtime" >&2; return 1; }
    # Đột biến: sửa 1 byte trong tệp đã ký ⇒ verify PHẢI đỏ (gate không được xanh vô điều kiện — E94).
    printf 'x' >>"$app/Contents/MacOS/Probe"
    if codesign --verify --strict "$app" 2>/dev/null; then
        echo "FATAL: verify vẫn xanh sau khi sửa tệp đã ký" >&2
        return 1
    fi
    # Thiếu secret ⇒ setup chỉ cảnh báo, không lỗi, không tạo keychain.
    cleanup
    if ! (unset APPLE_DEVELOPER_ID_APP_P12; GITHUB_ENV='' setup | grep -q 'ARM-M3'); then
        echo "FATAL: thiếu secret phải SKIP có cảnh báo" >&2
        return 1
    fi
    [ ! -f "$KC_PATH" ] || { echo "FATAL: SKIP vẫn tạo keychain" >&2; return 1; }
    echo "✅ ARM-M3 self-test: keychain tạm → codesign hardened runtime → verify → đột biến bị bắt → SKIP khi thiếu secret"
}

case "${1:-}" in
    --available) available ;;
    setup) setup ;;
    cleanup) cleanup ;;
    --self-test) self_test ;;
    *)
        echo "usage: $0 --available|setup|cleanup|--self-test" >&2
        exit 2
        ;;
esac
