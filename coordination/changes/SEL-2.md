# SEL-2 — Kiểm tra & sửa toàn văn bản bôi đen qua macOS Services menu (`NSServices`)

- **Phạm vi**: `packaging/macos/Info-App.plist`, `packaging/macos/pkg-scripts/postinstall`, `scripts/build-macos.sh`, `.github/workflows/ci-macos.yml`, `adapters/macos-app/Package.swift`, `adapters/macos-app/Sources/CTextVNFFI/`, `adapters/macos-app/Sources/TextVNAppLib/DocumentCheckService.swift`, `adapters/macos-app/Sources/TextVNAppLib/AppDelegate.swift`, `adapters/macos-app/Tests/TextVNAppTests/DocumentCheckServiceTests.swift`
- **Tóm tắt**:
  - Khai báo `NSServices` (`NSMessage = fixSpellingAndGrammar`, `public.utf8-plain-text`) trong `Info-App.plist` và cập nhật `postinstall` để đăng ký `TextVN.app` + làm mới `pbs`.
  - Gắn module `CTextVNFFI` (`ffi/include/textvn_ffi.h`) và staticlib universal `libtextvn_ffi.a` cho `TextVNAppLib` trong `adapters/macos-app`, đồng bộ kiểm tra header C-ABI trong `ci-macos.yml` và `build-macos.sh`.
  - Cài đặt `DocumentCheckEngine` (bao bọc `ime_document_check_v1` / `get_edit` / `apply`), `AppSpellProvider` (`NSSpellChecker` fail-open), `DocumentPreviewView`/`DocumentPreviewSheet` (SwiftUI chọn từng mục sửa), và `TextVNServicesProvider` gắn vào `NSApp.servicesProvider` + `NSUpdateDynamicServices()`.
  - Bảo toàn G8 (không log văn bản người dùng) và G22 (dùng chung lõi Rust `SEL-1`).
  - Test XCTest QA-PNB (dương > 300B + chọn mục, âm sạch/URL/code/huỷ/rỗng, biên `fragmentStart` + `maxChars` + `AppSpellProvider` fail-open).

---

# English

- **Scope**: `packaging/macos/Info-App.plist`, `packaging/macos/pkg-scripts/postinstall`, `scripts/build-macos.sh`, `.github/workflows/ci-macos.yml`, `adapters/macos-app/Package.swift`, `adapters/macos-app/Sources/CTextVNFFI/`, `adapters/macos-app/Sources/TextVNAppLib/DocumentCheckService.swift`, `adapters/macos-app/Sources/TextVNAppLib/AppDelegate.swift`, `adapters/macos-app/Tests/TextVNAppTests/DocumentCheckServiceTests.swift`
- **Summary**:
  - Declared `NSServices` (`NSMessage = fixSpellingAndGrammar`, `public.utf8-plain-text`) in `Info-App.plist` and updated `postinstall` to register `TextVN.app` and refresh `pbs`.
  - Exposed `CTextVNFFI` (`ffi/include/textvn_ffi.h`) and universal `libtextvn_ffi.a` to `TextVNAppLib` in `adapters/macos-app`, keeping header sync enforced in `ci-macos.yml` and `build-macos.sh`.
  - Implemented `DocumentCheckEngine` (`ime_document_check_v1` / `get_edit` / `apply`), `AppSpellProvider` (fail-open `NSSpellChecker`), `DocumentPreviewView`/`DocumentPreviewSheet` (SwiftUI per-edit selection panel), and `TextVNServicesProvider` wired into `NSApp.servicesProvider` + `NSUpdateDynamicServices()`.
  - Preserved G8 (no user text logging) and G22 (single shared `SEL-1` Rust core).
  - Added QA-PNB XCTests covering positive (> 300B + partial selection), negative (clean/URL/fenced code/cancel/empty), and boundary (`fragmentStart`, `maxChars`, fail-open `AppSpellProvider`) cases.
