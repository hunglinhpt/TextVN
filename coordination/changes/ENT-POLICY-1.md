# ENT-POLICY-1 — chính sách quản trị doanh nghiệp / Enterprise admin policy

Agent: claude-opus-7e41b2d9 · 2026-12-05 · nhánh `claude/ent-policy` · phát hành 0.2.109

## VI

**Yêu cầu** (chủ repo, rà soát sâu 2026-12-05): "optimize … đặc biệt là các version enduser hay dùng và các bản
enterprise cho người dùng doanh nghiệp". Phát hiện của AUDIT-108: doanh nghiệp cài hàng loạt được nhưng không có cách
đặt cấu hình chung (khoá kiểu gõ, tắt tự học…) ⇒ mỗi máy tự chỉnh tay, nhân viên đổi lại được.

**Làm**:
- Tệp `policy.json` toàn máy (`%ProgramData%\TextVN\`, `/Library/Application Support/TextVN/`, `/etc/textvn/`):
  `{"policy_version":1, "locked":{…}, "defaults":{…}}` cùng cấu trúc `config.v1`. Thứ tự gộp: `defaults` ← người dùng
  ← `locked`.
- MỘT nguồn trong `textvn-config::policy` (G22). Mọi đường nạp cấu hình trên 3 OS đều đi qua `effective_config`:
  FFI (macOS IMK, Linux IBus/Fcitx5), TSF, hook, Wayland. Không thêm logic ở lớp OS.
- Hỏng/quá lớn/sai phiên bản/làm cấu hình không hợp lệ ⇒ bỏ qua (fail-open), `doctor` báo `W_POLICY_INVALID`.
  Đọc một lần mỗi tiến trình, không có biến môi trường ghi đè.
- Khoá `style_profile.enabled` tự đặt `decided=true`. Nếu không, tự học vẫn bật với người chưa từng chọn — lỗi này bắt
  được qua ảnh chụp.
- UI: Windows làm mờ 15 điều khiển và thêm tiêu đề "(do quản trị viên thiết lập)". macOS `.policyLocked()` trên 14 mục,
  giá trị hiển thị qua `ime_policy_display_json`. Linux GTK3/GTK4 `apply_policy_locks` (14 mục, `ime_policy_is_locked`),
  bảng cài đặt đọc giá trị khoá qua `ime_settings_get_*`.
- C ABI: `ime_policy_locked_keys`, `ime_policy_is_locked`, `ime_policy_display_json` (3 header giống nhau).
- `doctor`: "chính sách quản trị: N mục khoá (…)". Tài liệu: `docs/enterprise-deployment.md` (VI+EN), README
  "Dùng trong doanh nghiệp", user-guide §12.

## Review G29 (tự review, 9 nhóm)

| Nhóm | Kết luận | Bằng chứng |
|---|---|---|
| Nghiệp vụ | Đạt | Khoá thắng người dùng; mặc định chỉ áp khi người dùng chưa đặt; tệp hỏng ⇒ như không có; khoá "tắt tự học" thật sự tắt (`effective_enabled`) |
| Đúng / bền | Đạt | 7 test `ent_policy_*` (P/N/B): khoá, mặc định, hỏng, biên 64 KB / `policy_version` ≠ 1 / khoá cha khoá con, hiển thị, giữ khoá riêng OS, tắt tự học |
| UI | Đạt (Windows) · CI (macOS/Linux) | `TextVN.exe --ui-snapshot` với `policy.json` tạm, 2 DPI: 200 % (1226 px) và 100 % (`__COMPAT_LAYER=DpiUnaware`, 616 px). Kiểu gõ Telex, Gợi ý emoji, Chế độ trợ lý Tắt, Tự học đều mờ với đúng giá trị; không cắt chữ. Mờ bằng `EnableWindow(false)` ⇒ UIA báo `IsEnabled=false` (không chạy `agent-desktop` riêng). SwiftUI/GTK chỉ biên dịch + test trên CI |
| UX | Đạt | Mục khác vẫn đổi được; tiêu đề + tooltip "Do quản trị viên thiết lập" giải thích vì sao mờ; tệp người dùng không bị ghi đè |
| Hiệu năng | Đạt | Đọc tệp một lần (`OnceLock`); không có chính sách ⇒ đường nạp như cũ (bản đồ rỗng, không gộp). Không trên đường phím |
| Bảo mật / G8 | Đạt | Tệp ở thư mục chỉ admin ghi (hướng dẫn `icacls`/`chmod 644 root`); giới hạn 64 KB; không biến môi trường ghi đè; không chữ người dùng |
| Test | Đạt | 7 test config + 3 test ABI + `ent_policy_bang_control_khop_schema` (tray) + E157 gate preflight |
| Mã | Đạt | Một nguồn Rust; lớp OS chỉ gọi C ABI và làm mờ widget; clippy `-D warnings` sạch |
| Tài liệu | Đạt | `docs/enterprise-deployment.md` (Intune, SCCM, GPO, Store, Jamf/Kandji, Ansible/Puppet/Salt, kiểm tra), README VI+EN 1:1, user-guide, CHANGELOG 0.2.109 |

Kèm **E157**: `CARGO_TARGET_DIR` dùng chung giữa worktree làm cargo chạy nhầm mã của worktree khác (test xanh giả). Preflight
giờ từ chối target nằm trong repo khác (`target_dir_outside_repo`, test `e157_*`).

Còn mở (không chặn): chưa có ADMX/Configuration Profile (.mobileconfig) — quản trị viên đặt tệp JSON bằng script.

## EN

**Request** (owner deep audit 2026-12-05): "optimize … especially the end-user builds and the enterprise builds for
business users". AUDIT-108 found that organisations could mass-install TextVN but had no way to set shared settings
(lock the typing method, turn off self-learning…), so every PC was configured by hand and staff could change it back.

**Done**:
- A machine-wide `policy.json` (`%ProgramData%\TextVN\`, `/Library/Application Support/TextVN/`, `/etc/textvn/`):
  `{"policy_version":1, "locked":{…}, "defaults":{…}}` with the same shape as `config.v1`. Merge order: `defaults` ←
  user ← `locked`.
- ONE source in `textvn-config::policy` (G22). Every config load path on all 3 OSes goes through `effective_config`:
  FFI (macOS IMK, Linux IBus/Fcitx5), TSF, hook, Wayland. No logic added to OS layers.
- Broken / too large / wrong version / makes the config invalid ⇒ ignored (fail-open), `doctor` reports
  `W_POLICY_INVALID`. Read once per process, no environment override.
- Locking `style_profile.enabled` also sets `decided=true`. Without it, self-learning stayed on for users who had never
  chosen — caught by the screenshot.
- UI: Windows greys out 15 controls and adds "(do quản trị viên thiết lập)" to the title. macOS `.policyLocked()` on 14
  items, displayed values via `ime_policy_display_json`. Linux GTK3/GTK4 `apply_policy_locks` (14 items,
  `ime_policy_is_locked`); the settings model reads locked values through `ime_settings_get_*`.
- C ABI: `ime_policy_locked_keys`, `ime_policy_is_locked`, `ime_policy_display_json` (3 identical headers).
- `doctor`: "chính sách quản trị: N mục khoá (…)". Docs: `docs/enterprise-deployment.md` (VI+EN), README
  "For organisations", user-guide §12.

**Review G29** (self-review, 9 groups): all pass, see the VI table. Windows UI checked with `--ui-snapshot` at 200 % and
100 % DPI; macOS SwiftUI and Linux GTK are compiled and tested on CI only. **E157** gate added to preflight.

Still open (not blocking): no ADMX / .mobileconfig profile yet — admins place the JSON file with a script.
