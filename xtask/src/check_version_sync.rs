// SPDX-License-Identifier: GPL-3.0-or-later
//! `cargo xtask check-version-sync` — mọi chỗ còn phải ghi version bằng tay phải
//! khớp `[workspace.package] version` trong Cargo.toml (review R3 F3-10 + blocker 1).
//!
//! Các file dưới đây không đọc được Cargo.toml lúc build/runtime (plist bundle
//! macOS, fallback Swift khi chạy `swift test`, manifest Win32, component IBus,
//! cask Homebrew, AppStream, fallback `.iss`). Bump chỉ Cargo.toml mà quên chúng
//! → artifact tên vX nhưng app/handshake báo vY. PE VersionInfo (`*.rc`) không
//! nằm trong danh sách: `build.rs` đã patch từ `CARGO_PKG_VERSION`.

use std::path::Path;

/// Một chỗ ghi version: tìm `anchor`, rồi lấy chuỗi giữa `open` … `close` đầu
/// tiên sau anchor. `suffix` nối vào version mong đợi (manifest Win32 = 4 số).
struct Site {
    path: &'static str,
    anchor: &'static str,
    open: &'static str,
    close: &'static str,
    suffix: &'static str,
}

const fn site(
    path: &'static str,
    anchor: &'static str,
    open: &'static str,
    close: &'static str,
) -> Site {
    Site {
        path,
        anchor,
        open,
        close,
        suffix: "",
    }
}

const PLIST_KEY: &str = "<key>CFBundleShortVersionString</key>";
const SWIFT_KEY: &str = "\"CFBundleShortVersionString\")";

const SITES: &[Site] = &[
    site(
        "packaging/macos/Info-App.plist",
        PLIST_KEY,
        "<string>",
        "</string>",
    ),
    site(
        "packaging/macos/Info-IM.plist",
        PLIST_KEY,
        "<string>",
        "</string>",
    ),
    site(
        "adapters/macos-imk/Resources/Info.plist",
        PLIST_KEY,
        "<string>",
        "</string>",
    ),
    site(
        "adapters/macos-app/Sources/TextVNAppLib/AppInfo.swift",
        SWIFT_KEY,
        "?? \"",
        "\"",
    ),
    site(
        "adapters/macos-app/Sources/TextVNAppLib/IpcServer.swift",
        SWIFT_KEY,
        "?? \"",
        "\"",
    ),
    site(
        "adapters/macos-imk/Sources/IMKLib/IpcClient.swift",
        SWIFT_KEY,
        "?? \"",
        "\"",
    ),
    site(
        "installer/windows/TextVN-setup.iss",
        "#define MyAppVersion",
        "\"",
        "\"",
    ),
    Site {
        // Debian/PPA changelog: `textvn (X.Y.Z-0ppa1) noble; urgency=medium`
        // — version upstream + đuôi revision PPA (B7f, linux-distribution.md).
        suffix: "-0ppa1",
        path: "debian/changelog",
        anchor: "textvn",
        open: "(",
        close: ")",
    },
    Site {
        suffix: ".0",
        ..site(
            "installer/windows/app.manifest",
            "<assemblyIdentity",
            "version=\"",
            "\"",
        )
    },
    Site {
        suffix: ".0",
        ..site(
            "tray/tray.manifest",
            "<assemblyIdentity",
            "version=\"",
            "\"",
        )
    },
    Site {
        suffix: ".0",
        ..site("cli/cli.manifest", "<assemblyIdentity", "version=\"", "\"")
    },
    Site {
        suffix: ".0",
        ..site(
            "adapters/windows-hook/hook.manifest",
            "<assemblyIdentity",
            "version=\"",
            "\"",
        )
    },
    site(
        "packaging/linux/ibus/textvn.xml",
        "<component>",
        "<version>",
        "</version>",
    ),
    site(
        "packaging/homebrew/textvn.rb",
        "cask \"textvn\"",
        "version \"",
        "\"",
    ),
    // Bản release mới nhất đứng đầu <releases>.
    site(
        "packaging/linux/appstream/io.github.hunglinhpt.textvn.metainfo.xml",
        "<releases>",
        "version=\"",
        "\"",
    ),
    // E270 (R2-120c): Arch AUR PKGBUILD & .SRCINFO (vị trí 16 & 17).
    site("packaging/arch/PKGBUILD", "pkgname=textvn", "pkgver=", "\n"),
    site(
        "packaging/arch/.SRCINFO",
        "pkgbase = textvn",
        "pkgver = ",
        "\n",
    ),
];

/// `version = "x.y.z"` đầu tiên ở đầu dòng = `[workspace.package]`.
fn workspace_version(cargo_toml: &str) -> Option<&str> {
    cargo_toml.lines().find_map(|l| {
        l.strip_prefix("version = \"")
            .and_then(|rest| rest.split('"').next())
            .filter(|v| !v.is_empty())
    })
}

fn extract<'a>(text: &'a str, anchor: &str, open: &str, close: &str) -> Option<&'a str> {
    let after_anchor = &text[text.find(anchor)? + anchor.len()..];
    let after_open = &after_anchor[after_anchor.find(open)? + open.len()..];
    Some(after_open[..after_open.find(close)?].trim())
}

/// Kiểm 1 file (thuần — test không đụng filesystem). `None` = khớp.
/// R9: mỗi mục `debian/changelog` (dòng `textvn (…) …; urgency=…`) phải có dòng chữ ký
/// ` -- Tên <email>  ngày` TRƯỚC mục kế (0.2.96 thiếu — dpkg-parsechangelog gộp sai mục).
fn debian_entries_without_trailer(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let mut open: Option<&str> = None;
    for line in text.lines() {
        if !line.starts_with(' ') && line.contains("urgency=") {
            if let Some(h) = open.replace(line) {
                bad.push(h.split(';').next().unwrap_or(h).trim().to_string());
            }
        } else if line.starts_with(" -- ") {
            open = None;
        }
    }
    if let Some(h) = open {
        bad.push(h.split(';').next().unwrap_or(h).trim().to_string());
    }
    bad
}

fn check_site(site: &Site, text: &str, version: &str) -> Option<String> {
    let expected = format!("{version}{}", site.suffix);
    match extract(text, site.anchor, site.open, site.close) {
        Some(found) if found == expected => None,
        Some(found) => Some(format!(
            "{}: version `{found}` ≠ `{expected}` (Cargo.toml)",
            site.path
        )),
        None => Some(format!(
            "{}: không tìm thấy version sau `{}`",
            site.path, site.anchor
        )),
    }
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// E270 + E51: kiểm tra chéo URL `source` + khớp `sha256sums` giữa `PKGBUILD` và `.SRCINFO`,
/// định dạng 64-hex của `packaging/homebrew/textvn.rb`, và version của workspace crate trong `Cargo.lock`.
fn check_aur_homebrew_and_lock(
    version: &str,
    pkgbuild: &str,
    srcinfo: &str,
    homebrew_rb: &str,
    cargo_lock: &str,
) -> Vec<String> {
    let mut problems = Vec::new();

    // 1. `.SRCINFO` dòng `source = textvn-<ver>.tar.gz::.../v<ver>.tar.gz`.
    let expected_src = format!(
        "textvn-{version}.tar.gz::https://github.com/hunglinhpt/TextVN/archive/refs/tags/v{version}.tar.gz"
    );
    match extract(srcinfo, "pkgbase = textvn", "source = ", "\n") {
        Some(found) if found == expected_src => {}
        Some(found) => problems.push(format!(
            "packaging/arch/.SRCINFO: source `{found}` ≠ `{expected_src}` (E270/R2-120c)"
        )),
        None => problems.push("packaging/arch/.SRCINFO: thiếu dòng `source = ...`".to_string()),
    }

    // 2. `sha256sums` trong `PKGBUILD` và `.SRCINFO` phải cùng là 64-hex chữ thường và khớp nhau.
    let pkg_sha = extract(pkgbuild, "pkgname=textvn", "sha256sums=('", "')");
    let src_sha = extract(srcinfo, "pkgbase = textvn", "sha256sums = ", "\n");
    match (pkg_sha, src_sha) {
        (Some(p), Some(s)) => {
            if !is_sha256_hex(p) {
                problems.push(format!(
                    "packaging/arch/PKGBUILD: sha256sums `{p}` không phải 64 ký tự hex chữ thường (E270)"
                ));
            }
            if !is_sha256_hex(s) {
                problems.push(format!(
                    "packaging/arch/.SRCINFO: sha256sums `{s}` không phải 64 ký tự hex chữ thường (E270)"
                ));
            }
            if p != s {
                problems.push(format!(
                    "packaging/arch/.SRCINFO: sha256sums `{s}` ≠ PKGBUILD `{p}` (E270/R2-120c)"
                ));
            }
        }
        (None, _) => problems.push("packaging/arch/PKGBUILD: thiếu `sha256sums=('...')`".into()),
        (_, None) => problems.push("packaging/arch/.SRCINFO: thiếu `sha256sums = ...`".into()),
    }

    // 3. `packaging/homebrew/textvn.rb` phải có `sha256 "<64-hex>"`.
    match extract(homebrew_rb, "cask \"textvn\"", "sha256 \"", "\"") {
        Some(h) if is_sha256_hex(h) => {}
        Some(h) => problems.push(format!(
            "packaging/homebrew/textvn.rb: sha256 `{h}` không phải 64 ký tự hex chữ thường (E270)"
        )),
        None => problems.push("packaging/homebrew/textvn.rb: thiếu `sha256 \"...\"`".into()),
    }

    // 4. `Cargo.lock` phải đã chạy `cargo update --workspace` cho `textvn-core` (E51).
    match extract(cargo_lock, "name = \"textvn-core\"", "version = \"", "\"") {
        Some(v) if v == version => {}
        Some(v) => problems.push(format!(
            "Cargo.lock: textvn-core version `{v}` ≠ `{version}` (chạy `cargo update --workspace` — E51/E270)"
        )),
        None => problems.push("Cargo.lock: không tìm thấy package `textvn-core`".into()),
    }

    problems
}

pub fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("không xác định được thư mục gốc workspace")?;
    let read =
        |rel: &str| std::fs::read_to_string(root.join(rel)).map_err(|e| format!("đọc {rel}: {e}"));
    let cargo = read("Cargo.toml")?;
    let version = workspace_version(&cargo).ok_or("Cargo.toml: thiếu `version = \"…\"`")?;

    let mut problems = Vec::new();
    for s in SITES {
        match read(s.path) {
            Ok(text) => problems.extend(check_site(s, &text, version)),
            Err(e) => problems.push(e),
        }
    }
    // R9: mục debian/changelog thiếu dòng chữ ký ` -- ` (định dạng Debian).
    if let Ok(text) = read("debian/changelog") {
        for h in debian_entries_without_trailer(&text) {
            problems.push(format!(
                "debian/changelog: mục `{h}` thiếu dòng ` -- Tên <email>  ngày` (R9)"
            ));
        }
    }
    // E270 + E51: đối chiếu chéo PKGBUILD <-> .SRCINFO, Homebrew sha256 và Cargo.lock.
    if let (Ok(pkgbuild), Ok(srcinfo), Ok(brew), Ok(lock)) = (
        read("packaging/arch/PKGBUILD"),
        read("packaging/arch/.SRCINFO"),
        read("packaging/homebrew/textvn.rb"),
        read("Cargo.lock"),
    ) {
        problems.extend(check_aur_homebrew_and_lock(
            version, &pkgbuild, &srcinfo, &brew, &lock,
        ));
    }
    if problems.is_empty() {
        println!(
            "ok  {} chỗ ghi version khớp Cargo.toml = {version}",
            SITES.len()
        );
        Ok(())
    } else {
        Err(format!(
            "lệch version ({}):\n  {}",
            problems.len(),
            problems.join("\n  ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R9: mục debian thiếu dòng chữ ký bị bắt (giữa file và cuối file); mục đủ thì không.
    #[test]
    fn r9_debian_changelog_moi_muc_co_dong_chu_ky() {
        let ok = "textvn (0.2.2-0ppa1) noble; urgency=medium\n\n  * a\n\n -- A <a@b>  Fri, 27 Nov 2026 23:30:00 +0700\n\ntextvn (0.2.1-0ppa1) noble; urgency=medium\n\n  * b\n\n -- A <a@b>  Fri, 27 Nov 2026 22:00:00 +0700\n";
        assert!(debian_entries_without_trailer(ok).is_empty());
        let mid = "textvn (0.2.3-0ppa1) noble; urgency=medium\n\n  * c\n\ntextvn (0.2.2-0ppa1) noble; urgency=medium\n\n  * a\n\n -- A <a@b>  Fri, 27 Nov 2026 23:30:00 +0700\n";
        assert_eq!(
            debian_entries_without_trailer(mid),
            vec!["textvn (0.2.3-0ppa1) noble".to_string()]
        );
        let tail = "textvn (0.2.2-0ppa1) noble; urgency=medium\n\n  * a\n";
        assert_eq!(debian_entries_without_trailer(tail).len(), 1);
    }

    #[test]
    fn workspace_version_lay_dong_dau_tien() {
        let toml = "[workspace.package]\nedition = \"2021\"\nversion = \"0.2.0\"\n\n[dependencies]\nserde = { version = \"1\" }\n";
        assert_eq!(workspace_version(toml), Some("0.2.0"));
        assert_eq!(workspace_version("[package]\nname = \"x\"\n"), None);
    }

    #[test]
    fn plist_va_manifest_bo_qua_version_xml() {
        let plist = "<?xml version=\"1.0\"?><dict><key>CFBundleShortVersionString</key>\n\t<string>0.2.0</string></dict>";
        assert_eq!(check_site(&SITES[0], plist, "0.2.0"), None);
        assert!(check_site(&SITES[0], plist, "0.3.0").is_some());

        // `<?xml version="1.0"` đứng trước assemblyIdentity không được bắt nhầm.
        let manifest = "<?xml version=\"1.0\"?>\n<assemblyIdentity\n    version=\"0.2.0.0\"\n    name=\"TextVN\"/>";
        let m = SITES
            .iter()
            .find(|s| s.path == "tray/tray.manifest")
            .unwrap();
        assert_eq!(check_site(m, manifest, "0.2.0"), None);
        assert!(check_site(m, &manifest.replace("0.2.0.0", "0.1.0.0"), "0.2.0").is_some());
    }

    #[test]
    fn swift_fallback_iss_va_thieu_anchor() {
        let swift = "// comment\nstatic let v: String =\n    Bundle.main.object(forInfoDictionaryKey: \"CFBundleShortVersionString\") as? String\n    ?? \"0.2.0\"\n";
        assert_eq!(check_site(&SITES[3], swift, "0.2.0"), None);

        let iss = SITES.iter().find(|s| s.path.ends_with(".iss")).unwrap();
        let text = "#ifndef MyAppVersion\n  #define MyAppVersion \"0.1.0\"\n#endif\n";
        let err = check_site(iss, text, "0.2.0").expect("0.1.0 phải bị bắt");
        assert!(err.contains("0.1.0"), "{err}");
        assert!(check_site(iss, "; không có define\n", "0.2.0")
            .unwrap()
            .contains("không tìm thấy"));
    }

    #[test]
    fn repo_hien_tai_dong_bo() {
        run().expect("mọi chỗ ghi version phải khớp Cargo.toml");
    }

    #[test]
    fn e270_arch_aur_homebrew_and_cargo_lock_checks_pnb() {
        assert_eq!(
            SITES.len(),
            17,
            "E270: SITES phải phủ đủ 17 vị trí (gồm PKGBUILD và .SRCINFO)"
        );

        let good_h = "a".repeat(64);
        let other_h = "b".repeat(64);
        let pkgbuild = format!("pkgname=textvn\npkgver=0.2.132\nsha256sums=('{good_h}')\n");
        let srcinfo = format!(
            "pkgbase = textvn\n\tpkgver = 0.2.132\n\tsource = textvn-0.2.132.tar.gz::https://github.com/hunglinhpt/TextVN/archive/refs/tags/v0.2.132.tar.gz\n\tsha256sums = {good_h}\n"
        );
        let brew =
            format!("cask \"textvn\" do\n  version \"0.2.132\"\n  sha256 \"{other_h}\"\nend\n");
        let lock = "[[package]]\nname = \"textvn-core\"\nversion = \"0.2.132\"\n";

        // P: toàn bộ khớp -> không có lỗi.
        assert!(
            check_aur_homebrew_and_lock("0.2.132", &pkgbuild, &srcinfo, &brew, lock).is_empty()
        );

        // N1: lệch dòng `source` trong .SRCINFO (quên đổi URL tag vX.Y.Z — R2-120c).
        let bad_src = srcinfo.replace("v0.2.132.tar.gz", "v0.2.131.tar.gz");
        assert!(
            !check_aur_homebrew_and_lock("0.2.132", &pkgbuild, &bad_src, &brew, lock).is_empty(),
            "E270: phải bắt .SRCINFO source lệch version"
        );

        // N2: lệch `sha256sums` giữa PKGBUILD và .SRCINFO (R2-120c v0.2.85).
        let bad_src_hash = srcinfo.replace(&good_h, &other_h);
        assert!(
            !check_aur_homebrew_and_lock("0.2.132", &pkgbuild, &bad_src_hash, &brew, lock)
                .is_empty(),
            "E270: phải bắt PKGBUILD sha256sums != .SRCINFO sha256sums"
        );

        // N3: sha256 trong Homebrew cask không phải 64 ký tự hex chữ thường.
        let bad_brew = "cask \"textvn\" do\n  version \"0.2.132\"\n  sha256 \"TODO\"\nend\n";
        assert!(
            !check_aur_homebrew_and_lock("0.2.132", &pkgbuild, &srcinfo, bad_brew, lock).is_empty(),
            "E270: phải bắt Homebrew sha256 không hợp lệ"
        );

        // B: quên `cargo update --workspace` làm Cargo.lock giữ version cũ (E51).
        let bad_lock = "[[package]]\nname = \"textvn-core\"\nversion = \"0.2.131\"\n";
        assert!(
            !check_aur_homebrew_and_lock("0.2.132", &pkgbuild, &srcinfo, &brew, bad_lock)
                .is_empty(),
            "E270/E51: phải bắt Cargo.lock chưa bump version workspace"
        );
    }
}
