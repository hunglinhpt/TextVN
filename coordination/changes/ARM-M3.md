# ARM-M3 — ký Developer ID + notarize trong release.yml, kiểm trên CI (claude-opus-7e41b2d9) · Developer ID signing + notarization wired into release.yml, proven on CI

> Chủ repo (2026-11-29): ARM-M3 "chạy trên CI thôi". Notarize THẬT cần tài khoản Apple Developer + secret — chưa có, nên
> bản phát hành vẫn ad-hoc cho tới khi chủ repo thêm secret; mọi phần còn lại đã tự động và được CI chạy mỗi commit.

## VI

- **`scripts/macos-signing-keychain.sh` (mới)** — mảnh còn thiếu mà `build-macos.sh` đã trỏ tới (tham chiếu treo):
  `setup` tạo keychain tạm trong `$RUNNER_TEMP`, nạp `.p12` Developer ID Application/Installer từ secret
  (`APPLE_DEVELOPER_ID_APP_P12`, `APPLE_DEVELOPER_ID_INSTALLER_P12`, `APPLE_SIGNING_P12_PASSWORD`), `set-key-partition-list`
  (tránh `errSecInternalComponent`), ghi `APPLE_KEYCHAIN` / `APPLE_DEVELOPER_ID_APP` / `DEVELOPER_ID_INSTALLER` vào
  `$GITHUB_ENV`; thiếu secret ⇒ `::warning::` và không đỏ. `cleanup` xoá keychain. Không in giá trị secret. Bash 3.2.
- **`release.yml` job `macos`**: bước keychain trước build; `APPLE_NOTARY_KEY_ID/ISSUER_ID/KEY` truyền cho `build-macos.sh`
  (notarize + staple từng `.app`) và đóng gói (`--notarize` khi có cert Installer + xác thực notarytool); dọn keychain
  `if: always()`.
- **CI chạy thật (`ci-macos` packaging-lint, mỗi commit)**: `--self-test` sinh chứng thư TỰ KÝ (EKU codeSigning) ⇒ đúng
  `setup` của release ⇒ `codesign --options runtime` một bundle Mach-O ⇒ `codesign --verify --strict` + kiểm Authority và
  cờ runtime ⇒ **đột biến**: sửa 1 byte tệp đã ký ⇒ verify phải đỏ ⇒ thiếu secret ⇒ phải SKIP có cảnh báo và không tạo
  keychain. Script vào bộ lọc đường dẫn + `bash -n` + lint bash 4+.
- **E86 (lớp lỗi sót)**: `ci-macos.yml` là workflow duy nhất chưa có nhóm concurrency theo từng commit trên main (ci-linux,
  ci-shared, ci-windows đã có) — bổ sung đúng luật đó (diff mồ côi trong checkout dùng chung, không ai commit).
- `docs/release/signing-status-mac.md` §3/§4: tên secret, phần workflow đã xong, phần chủ repo còn làm (tài khoản Apple,
  tạo cert, thêm secret, kiểm `spctl`/`stapler` trên bản phát hành đầu tiên có secret).

## EN

- **`scripts/macos-signing-keychain.sh` (new)** — the missing piece `build-macos.sh` already pointed to (a dangling
  reference): `setup` creates a temporary keychain in `$RUNNER_TEMP`, imports the Developer ID Application/Installer `.p12`
  from secrets (`APPLE_DEVELOPER_ID_APP_P12`, `APPLE_DEVELOPER_ID_INSTALLER_P12`, `APPLE_SIGNING_P12_PASSWORD`), runs
  `set-key-partition-list` (avoids `errSecInternalComponent`), writes `APPLE_KEYCHAIN` / `APPLE_DEVELOPER_ID_APP` /
  `DEVELOPER_ID_INSTALLER` to `$GITHUB_ENV`; missing secrets ⇒ `::warning::`, never red. `cleanup` deletes the keychain.
  Secret values are never printed. Bash 3.2.
- **`release.yml` `macos` job**: the keychain step before the build; `APPLE_NOTARY_KEY_ID/ISSUER_ID/KEY` passed to
  `build-macos.sh` (notarize + staple each `.app`) and to packaging (`--notarize` when an Installer cert and notarytool
  credentials exist); keychain cleanup `if: always()`.
- **CI runs it for real (`ci-macos` packaging-lint, every commit)**: `--self-test` generates a SELF-SIGNED certificate (EKU
  codeSigning) ⇒ the same release `setup` ⇒ `codesign --options runtime` on a Mach-O bundle ⇒ `codesign --verify --strict` +
  Authority and runtime-flag checks ⇒ **mutation**: one byte changed in a signed file ⇒ verify must fail ⇒ missing secrets ⇒
  must SKIP with a warning and create no keychain. The script is in the path filter + `bash -n` + bash 4+ lint.
- **E86 (missed member of the error class)**: `ci-macos.yml` was the only workflow without the per-commit concurrency group
  on main (ci-linux, ci-shared, ci-windows already had it) — added the same rule (an orphan diff in the shared checkout that
  nobody committed).
- `docs/release/signing-status-mac.md` §3/§4: secret names, the workflow part that is done, what the repo owner still does
  (Apple account, create certificates, add secrets, check `spctl`/`stapler` on the first release with secrets).
