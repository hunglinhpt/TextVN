#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# test-macos-replace-old.sh <TextVN-mac-v*.pkg> — UPG-03 (E243): .pkg thật cài bằng `installer`
# thật; bản mới gỡ bản cũ ở phạm vi khác và giữ cấu hình. Chỉ chạy trên runner CI (cần sudo).
set -euo pipefail

PKG="${1:?cần đường dẫn .pkg}"
[ "${CI:-}" = true ] || { echo "chỉ chạy trên CI: bài này cài và gỡ TextVN thật trên máy" >&2; exit 2; }
H="${HOME:?}"
USER_IM="$H/Library/Input Methods/TextVN-IM.app"
USER_APP="$H/Applications/TextVN.app"
SYS_IM="/Library/Input Methods/TextVN-IM.app"
SYS_APP="/Applications/TextVN.app"
CFG="$H/Library/Application Support/TextVN"
AGENT="$H/Library/LaunchAgents/vn.textvn.app.plist"
fail() { echo "FAIL $*" >&2; grep 'TextVN p' /var/log/install.log | tail -n 30 >&2 || true; exit 1; }
agent_exe() { /usr/libexec/PlistBuddy -c 'Print :ProgramArguments:0' "$AGENT"; }
no_receipt() { ! pkgutil --volume "$H" --pkg-info vn.textvn.pkg >/dev/null 2>&1; }

for p in "$USER_IM" "$USER_APP" "$SYS_IM" "$SYS_APP"; do
    [ ! -e "$p" ] || fail "runner không sạch: đã có $p"
done
mkdir -p "$CFG" "$(dirname "$AGENT")"
echo '{"macros":[["vn","Việt Nam"]]}' > "$CFG/upg03.json"
sum="$(shasum "$CFG/upg03.json")"

# 1. Máy sạch, cài cho riêng tài khoản.
installer -pkg "$PKG" -target CurrentUserHomeDirectory | tail -n 2
{ [ -d "$USER_IM" ] && [ -d "$USER_APP" ]; } || fail "cài cho tài khoản không ra đủ hai app"
echo "PASS cài cho tài khoản trên máy sạch"

# 2. Bản tài khoản cũ → cài cả máy: bản cũ mất, mục tự khởi động trỏ sang app mới.
/usr/libexec/PlistBuddy -c 'Add :Label string vn.textvn.app' -c 'Add :ProgramArguments array' \
    -c "Add :ProgramArguments:0 string $USER_APP/Contents/MacOS/TextVN" \
    -c 'Add :ProgramArguments:1 string --autostart' "$AGENT" >/dev/null
sudo installer -pkg "$PKG" -target / | tail -n 2
{ [ -d "$SYS_IM" ] && [ -d "$SYS_APP" ]; } || fail "cài cả máy không ra đủ hai app"
{ [ ! -e "$USER_IM" ] && [ ! -e "$USER_APP" ]; } || fail "bản cũ của tài khoản còn sau khi cài cả máy"
no_receipt || fail "biên nhận của bản tài khoản còn"
[ "$(agent_exe)" = "$SYS_APP/Contents/MacOS/TextVN" ] || fail "tự khởi động vẫn trỏ $(agent_exe)"
[ "$(shasum "$CFG/upg03.json")" = "$sum" ] || fail "cấu hình bị đổi"
echo "PASS bản tài khoản cũ → cài cả máy: gỡ bản cũ, giữ cấu hình và tự khởi động"

# 3. Cài lại cùng phạm vi (nâng cấp thường) vẫn chạy, không đụng gì khác.
sudo installer -pkg "$PKG" -target / | tail -n 1
{ [ -d "$SYS_IM" ] && [ "$(agent_exe)" = "$SYS_APP/Contents/MacOS/TextVN" ]; } || fail "nâng cấp cùng phạm vi hỏng"
echo "PASS nâng cấp cùng phạm vi"

# 4. Âm: không có quyền quản trị (dòng lệnh) → không treo hỏi mật khẩu, vẫn cài xong, bản cả máy
#    còn nguyên và nhật ký chỉ cách gỡ.
installer -pkg "$PKG" -target CurrentUserHomeDirectory | tail -n 1
{ [ -d "$USER_IM" ] && [ -d "$SYS_IM" ]; } || fail "cài cho tài khoản khi có bản cả máy"
grep -q 'CHƯA gỡ được bản cũ' /var/log/install.log || fail "nhật ký không báo bản cả máy còn"
echo "PASS không có quyền quản trị: cài xong và báo rõ bản cũ còn"

# Trả máy về sạch cho bước gõ thật phía sau.
sudo installer -pkg "$PKG" -target / >/dev/null
[ ! -e "$USER_IM" ] || fail "lần cài cả máy cuối không gỡ bản tài khoản"
/bin/rm -f "$AGENT" "$CFG/upg03.json"
echo "== UPG-03: PASS"
