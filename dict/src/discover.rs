// SPDX-License-Identifier: GPL-3.0-or-later
//! SPELL-FB-1 — Tu dong phat hien tu dien **3 tang** (khong can dong goi tu dien
//! ngoai vao repo/release, khong log duong dan/noi dung nguoi dung — G8):
//!
//! 1. **Tang 1 — OS / Runtime lib**: Windows Spell Checking API (`WinSpell`),
//!    macOS `NSSpellChecker`, Linux `libenchant-2` (`dlopen` luc chay).
//! 2. **Tang 2 — Tu dien trinh duyet / he thong da cai san**:
//!    Chromium `.bdic` (Chrome, Edge, Brave, Chromium, Vivaldi, VS Code) va
//!    Hunspell `.dic`/`.aff` (Firefox profiles, LibreOffice, `/usr/share/hunspell`,
//!    `~/Library/Spelling`, `%APPDATA%\TextVN\dicts`, `TEXTVN_DICT_DIR`).
//! 3. **Tang 3 — Du phong tich hop san (0 phu thuoc)**:
//!    [`SyllableTones::builtin`](textvn_assist::syllables::SyllableTones::builtin)
//!    cho tieng Viet va [`BuiltInEnDict::builtin`](textvn_assist::en_dict::BuiltInEnDict::builtin)
//!    cho tieng Anh (0% bao dong gia).
//!
//! Khoi tao luoi qua [`OnceLock`] chi tai lan kiem tra chinh ta dau tien —
//! tao session hay go tung phim tren duong nong **0 I/O, 0 cap phat**.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use textvn_assist::dict::{is_vietnamese_word_hint, Dictionary};
use textvn_assist::en_dict::BuiltInEnDict;
use textvn_assist::syllables::SyllableTones;

use crate::bdict::BdictDict;
use crate::hunspell::HunspellDict;

/// Nguon tu dien da chon cho mot ngon ngu (chi nhan tinh — khong chua duong dan hay PII, G8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellSource {
    /// Dich vu enchant-2 nap dong luc chay tren Linux.
    LinuxEnchantRuntime,
    /// Tep `.bdic` cua trinh duyet Chromium / Electron.
    ChromiumBdict(&'static str),
    /// Tep `.dic`/`.aff` Hunspell (he thong, Firefox, LibreOffice, hoac thu muc nguoi dung).
    HunspellDic(&'static str),
    /// Tu dien tich hop san cua TextVN (`SyllableTones` / `BuiltInEnDict`).
    Builtin,
}

impl SpellSource {
    /// Mo ta ngan an toan cho `textvn doctor` / diagnostics (G8: 0 duong dan ca nhan).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LinuxEnchantRuntime => "linux-enchant-runtime",
            Self::ChromiumBdict(label) | Self::HunspellDic(label) => label,
            Self::Builtin => "builtin (SyllableTones + BuiltInEnDict)",
        }
    }
}

/// Dinh dang duong dan quet trong discovery (dung cho test dinh tuyen sach).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirKind {
    /// Thu muc chua Chromium `.bdic`.
    ChromiumBdict,
    /// Thu muc chua Hunspell `.dic`/`.aff`.
    Hunspell,
    /// Thu muc hon hop (`TEXTVN_DICT_DIR` / thu muc TextVN nguoi dung): ho tro ca `.bdic` lan `.dic`.
    Mixed,
}

/// Mot diem quet tu dien voi nhan tinh an toan (khong log path that).
#[derive(Debug, Clone)]
pub struct SearchDir {
    /// Loai dinh dang trong thu muc.
    pub kind: DirKind,
    /// Nhan nguon hien thi trong diagnostics (G8).
    pub label: &'static str,
    /// Duong dan thu muc.
    pub path: PathBuf,
}

enum DictBackend {
    Bdict(BdictDict),
    Hunspell(HunspellDict),
    #[cfg(target_os = "linux")]
    LinuxEnchant(crate::os_linux::RuntimeEnchantChecker),
    BuiltinVi(&'static SyllableTones),
    BuiltinEn(&'static BuiltInEnDict),
}

impl DictBackend {
    fn contains(&self, word: &str) -> bool {
        match self {
            Self::Bdict(d) => d.contains(word),
            Self::Hunspell(d) => d.contains(word),
            #[cfg(target_os = "linux")]
            Self::LinuxEnchant(d) => d.contains(word),
            Self::BuiltinVi(d) => d.contains(word),
            Self::BuiltinEn(d) => d.contains(word),
        }
    }

    fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
        match self {
            Self::Bdict(d) => d.suggest(word, limit),
            Self::Hunspell(d) => d.suggest(word, limit),
            #[cfg(target_os = "linux")]
            Self::LinuxEnchant(d) => d.suggest(word, limit),
            Self::BuiltinVi(d) => d.suggest(word, limit),
            Self::BuiltinEn(d) => d.suggest(word, limit),
        }
    }

    fn confidence(&self, word: &str, suggestions: &[String]) -> u8 {
        match self {
            Self::Bdict(d) => d.confidence(word, suggestions),
            Self::Hunspell(d) => d.confidence(word, suggestions),
            #[cfg(target_os = "linux")]
            Self::LinuxEnchant(d) => d.confidence(word, suggestions),
            Self::BuiltinVi(d) => d.confidence(word, suggestions),
            Self::BuiltinEn(d) => d.confidence(word, suggestions),
        }
    }

    fn cheap_suggest(&self) -> bool {
        match self {
            Self::Bdict(d) => d.cheap_suggest(),
            Self::Hunspell(d) => d.cheap_suggest(),
            #[cfg(target_os = "linux")]
            Self::LinuxEnchant(d) => d.cheap_suggest(),
            Self::BuiltinVi(d) => d.cheap_suggest(),
            Self::BuiltinEn(d) => d.cheap_suggest(),
        }
    }
}

/// Chuoi du phong song ngu doc lap cho `vi` va `en`.
pub struct FallbackSpellChain {
    vi: DictBackend,
    vi_source: SpellSource,
    en: DictBackend,
    en_source: SpellSource,
}

impl FallbackSpellChain {
    /// Instance tinh dung chung toan process, khoi tao luoi khi goi lan dau.
    #[must_use]
    pub fn shared() -> &'static FallbackSpellChain {
        static CHAIN: OnceLock<FallbackSpellChain> = OnceLock::new();
        CHAIN.get_or_init(Self::discover_system)
    }

    /// Handle `Arc<dyn Dictionary + Send + Sync>` dung chung cho `textvn-session`.
    /// Chi clone con tro static sau `OnceLock` => **0 doc dia luc tao session**.
    #[must_use]
    pub fn shared_arc() -> Arc<dyn Dictionary + Send + Sync> {
        struct LazySharedHandle;
        impl Dictionary for LazySharedHandle {
            fn contains(&self, word: &str) -> bool {
                FallbackSpellChain::shared().contains(word)
            }

            fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
                FallbackSpellChain::shared().suggest(word, limit)
            }

            fn confidence(&self, word: &str, suggestions: &[String]) -> u8 {
                FallbackSpellChain::shared().confidence(word, suggestions)
            }

            fn cheap_suggest(&self) -> bool {
                // `FallbackSpellChain` chi tra `false` neu goi runtime lib ngoai;
                // khong khoi tao som chi de hoi `cheap_suggest`.
                FallbackSpellChain::shared().cheap_suggest()
            }
        }
        static HANDLE: OnceLock<Arc<dyn Dictionary + Send + Sync>> = OnceLock::new();
        Arc::clone(HANDLE.get_or_init(|| Arc::new(LazySharedHandle)))
    }

    /// Quet he thong (co ton trong `TEXTVN_DISABLE_EXTERNAL_DICTS=1`).
    fn discover_system() -> Self {
        if std::env::var_os("TEXTVN_DISABLE_EXTERNAL_DICTS").is_some_and(|v| v == "1") {
            return Self::builtin_only();
        }
        let dirs = collect_system_dirs();
        Self::from_sources(&dirs, false)
    }

    /// Chuoi chi dung tang 3 tich hop san (0 doc dia).
    #[must_use]
    pub fn builtin_only() -> Self {
        Self {
            vi: DictBackend::BuiltinVi(SyllableTones::builtin()),
            vi_source: SpellSource::Builtin,
            en: DictBackend::BuiltinEn(BuiltInEnDict::builtin()),
            en_source: SpellSource::Builtin,
        }
    }

    /// Tao chuoi tu danh sach thu muc chi dinh (dung cho test don vi P/N/B).
    #[must_use]
    pub fn from_sources(dirs: &[SearchDir], disable_runtime_enchant: bool) -> Self {
        let (vi, vi_source) = resolve_lang(dirs, LangKind::Vi, disable_runtime_enchant);
        let (en, en_source) = resolve_lang(dirs, LangKind::En, disable_runtime_enchant);
        Self {
            vi,
            vi_source,
            en,
            en_source,
        }
    }

    /// Nhan nguon `(vi, en)` phuc vu `textvn doctor` (khong chua path ca nhan).
    #[must_use]
    pub fn diagnostics(&self) -> (SpellSource, SpellSource) {
        (self.vi_source, self.en_source)
    }

    /// Kiem tra tu co dau tieng Viet bang nhanh VI (hoac `SyllableTones`).
    #[must_use]
    pub fn contains_vi(&self, word: &str) -> bool {
        self.vi.contains(word)
    }

    /// Goi y thay the cho tu tieng Viet bang nhanh VI.
    #[must_use]
    pub fn suggest_vi(&self, word: &str, limit: usize) -> Vec<String> {
        self.vi.suggest(word, limit)
    }

    /// Kiem tra tu thuan ASCII bang nhanh EN (hoac `BuiltInEnDict`).
    #[must_use]
    pub fn contains_en(&self, word: &str) -> bool {
        self.en.contains(word)
    }

    /// Goi y thay the cho tu tieng Anh bang nhanh EN.
    #[must_use]
    pub fn suggest_en(&self, word: &str, limit: usize) -> Vec<String> {
        self.en.suggest(word, limit)
    }
}

impl Dictionary for FallbackSpellChain {
    fn contains(&self, word: &str) -> bool {
        if is_vietnamese_word_hint(word) {
            self.vi.contains(word)
        } else {
            self.en.contains(word)
        }
    }

    fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
        if is_vietnamese_word_hint(word) {
            self.vi.suggest(word, limit)
        } else {
            self.en.suggest(word, limit)
        }
    }

    fn confidence(&self, word: &str, suggestions: &[String]) -> u8 {
        if is_vietnamese_word_hint(word) {
            self.vi.confidence(word, suggestions)
        } else {
            self.en.confidence(word, suggestions)
        }
    }

    fn cheap_suggest(&self) -> bool {
        self.vi.cheap_suggest() && self.en.cheap_suggest()
    }
}

#[derive(Clone, Copy)]
enum LangKind {
    Vi,
    En,
}

fn resolve_lang(
    dirs: &[SearchDir],
    lang: LangKind,
    _disable_runtime_enchant: bool,
) -> (DictBackend, SpellSource) {
    // Uu tien 1: `TEXTVN_DICT_DIR` / thu muc TextVN nguoi dung (Mixed).
    for d in dirs.iter().filter(|d| d.kind == DirKind::Mixed) {
        if let Some(hit) = scan_dir_for_lang(d, lang) {
            return hit;
        }
    }

    // Uu tien 2 (Linux): runtime `dlopen("libenchant-2.so.2")` neu may cai san.
    #[cfg(target_os = "linux")]
    if !_disable_runtime_enchant {
        let tags: &[&str] = match lang {
            LangKind::Vi => &["vi-VN", "vi"],
            LangKind::En => &["en-US", "en-GB", "en"],
        };
        for tag in tags {
            if let Some(checker) = crate::os_linux::RuntimeEnchantChecker::try_new(tag) {
                return (
                    DictBackend::LinuxEnchant(checker),
                    SpellSource::LinuxEnchantRuntime,
                );
            }
        }
    }

    // Uu tien 3: Tu dien `.bdic` cua Chromium / Edge / Brave / Electron va Hunspell.
    for d in dirs.iter().filter(|d| d.kind != DirKind::Mixed) {
        if let Some(hit) = scan_dir_for_lang(d, lang) {
            return hit;
        }
    }

    // Tang 3: Du phong tich hop san (0 phu thuoc, 0% FP).
    match lang {
        LangKind::Vi => (
            DictBackend::BuiltinVi(SyllableTones::builtin()),
            SpellSource::Builtin,
        ),
        LangKind::En => (
            DictBackend::BuiltinEn(BuiltInEnDict::builtin()),
            SpellSource::Builtin,
        ),
    }
}

fn scan_dir_for_lang(dir: &SearchDir, lang: LangKind) -> Option<(DictBackend, SpellSource)> {
    let entries = std::fs::read_dir(&dir.path).ok()?;
    let mut bdic_paths: Vec<PathBuf> = Vec::new();
    let mut dic_paths: Vec<PathBuf> = Vec::new();
    for ent in entries.flatten() {
        let path = ent.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !matches_lang_file(name, lang) {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".bdic") && matches!(dir.kind, DirKind::ChromiumBdict | DirKind::Mixed) {
            bdic_paths.push(path);
        } else if lower.ends_with(".dic") && matches!(dir.kind, DirKind::Hunspell | DirKind::Mixed)
        {
            dic_paths.push(path);
        }
    }
    bdic_paths.sort();
    dic_paths.sort();

    // Uu tien `en-US` / `en_US` hoac `vi_VN` / `vi` dung truoc.
    reorder_preferred(&mut bdic_paths, lang);
    reorder_preferred(&mut dic_paths, lang);

    for p in bdic_paths {
        if let Some(dict) = BdictDict::load_path(&p) {
            return Some((
                DictBackend::Bdict(dict),
                SpellSource::ChromiumBdict(dir.label),
            ));
        }
    }
    for p in dic_paths {
        let aff = p.with_extension("aff");
        let aff_opt = aff.is_file().then_some(aff.as_path());
        if let Some(dict) = HunspellDict::load_paths(&p, aff_opt) {
            return Some((
                DictBackend::Hunspell(dict),
                SpellSource::HunspellDic(dir.label),
            ));
        }
    }
    None
}

fn matches_lang_file(filename: &str, lang: LangKind) -> bool {
    let lower = filename.to_ascii_lowercase();
    let stem = lower
        .strip_suffix(".bdic")
        .or_else(|| lower.strip_suffix(".dic"))
        .unwrap_or("");
    if stem.is_empty() {
        return false;
    }
    match lang {
        LangKind::Vi => {
            stem == "vi"
                || stem == "vi_vn"
                || stem == "vi-vn"
                || stem.starts_with("vi-")
                || stem.starts_with("vi_")
        }
        LangKind::En => stem == "en" || stem.starts_with("en-") || stem.starts_with("en_"),
    }
}

fn reorder_preferred(paths: &mut [PathBuf], lang: LangKind) {
    let score = |p: &Path| -> u8 {
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match lang {
            LangKind::Vi => {
                if name.starts_with("vi_vn") || name.starts_with("vi-vn") {
                    0
                } else {
                    1
                }
            }
            LangKind::En => {
                if name.starts_with("en_us") || name.starts_with("en-us") {
                    0
                } else if name.starts_with("en_gb") || name.starts_with("en-gb") {
                    1
                } else {
                    2
                }
            }
        }
    };
    paths.sort_by_key(|p| score(p));
}

fn push_firefox_profile_dirs(base: PathBuf, label: &'static str, out: &mut Vec<SearchDir>) {
    let Ok(entries) = std::fs::read_dir(base) else {
        return;
    };
    let mut subs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    subs.sort();
    for prof in subs {
        let dict_dir = prof.join("dictionaries");
        if dict_dir.is_dir() {
            out.push(SearchDir {
                kind: DirKind::Hunspell,
                label,
                path: dict_dir,
            });
        }
    }
}

fn push_libreoffice_ext_dirs(base: PathBuf, out: &mut Vec<SearchDir>) {
    let Ok(entries) = std::fs::read_dir(base) else {
        return;
    };
    let mut subs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("dict-"))
        })
        .collect();
    subs.sort();
    for dir in subs {
        out.push(SearchDir {
            kind: DirKind::Hunspell,
            label: "hunspell (LibreOffice)",
            path: dir,
        });
    }
}

fn collect_system_dirs() -> Vec<SearchDir> {
    let mut out = Vec::new();

    if let Some(custom) = std::env::var_os("TEXTVN_DICT_DIR") {
        let p = PathBuf::from(custom);
        if p.is_dir() {
            out.push(SearchDir {
                kind: DirKind::Mixed,
                label: "hunspell/bdic (TEXTVN_DICT_DIR)",
                path: p,
            });
        }
    }

    #[cfg(windows)]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let ap = PathBuf::from(&appdata);
            out.push(SearchDir {
                kind: DirKind::Mixed,
                label: "hunspell/bdic (User)",
                path: ap.join("TextVN").join("dicts"),
            });
            out.push(SearchDir {
                kind: DirKind::ChromiumBdict,
                label: "browser-bdic (VS Code)",
                path: ap.join("Code").join("Dictionaries"),
            });
            push_firefox_profile_dirs(
                ap.join("Mozilla").join("Firefox").join("Profiles"),
                "hunspell (Firefox)",
                &mut out,
            );
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let lp = PathBuf::from(&local);
            for (rel, label) in [
                (
                    "Google\\Chrome\\User Data\\Dictionaries",
                    "browser-bdic (Chrome)",
                ),
                (
                    "Microsoft\\Edge\\User Data\\Dictionaries",
                    "browser-bdic (Edge)",
                ),
                (
                    "BraveSoftware\\Brave-Browser\\User Data\\Dictionaries",
                    "browser-bdic (Brave)",
                ),
                (
                    "Chromium\\User Data\\Dictionaries",
                    "browser-bdic (Chromium)",
                ),
                ("Vivaldi\\User Data\\Dictionaries", "browser-bdic (Vivaldi)"),
            ] {
                out.push(SearchDir {
                    kind: DirKind::ChromiumBdict,
                    label,
                    path: lp.join(rel),
                });
            }
        }
        if let Some(pf) = std::env::var_os("ProgramFiles") {
            let pfp = PathBuf::from(pf);
            out.push(SearchDir {
                kind: DirKind::Hunspell,
                label: "hunspell (Firefox)",
                path: pfp.join("Mozilla Firefox").join("dictionaries"),
            });
            push_libreoffice_ext_dirs(
                pfp.join("LibreOffice").join("share").join("extensions"),
                &mut out,
            );
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let hp = PathBuf::from(&home);
            let app_sup = hp.join("Library").join("Application Support");
            out.push(SearchDir {
                kind: DirKind::Mixed,
                label: "hunspell/bdic (User)",
                path: app_sup.join("TextVN").join("dicts"),
            });
            for (rel, label) in [
                ("Google/Chrome/Dictionaries", "browser-bdic (Chrome)"),
                ("Microsoft Edge/Dictionaries", "browser-bdic (Edge)"),
                (
                    "BraveSoftware/Brave-Browser/Dictionaries",
                    "browser-bdic (Brave)",
                ),
                ("Chromium/Dictionaries", "browser-bdic (Chromium)"),
                ("Vivaldi/Dictionaries", "browser-bdic (Vivaldi)"),
                ("Code/Dictionaries", "browser-bdic (VS Code)"),
            ] {
                out.push(SearchDir {
                    kind: DirKind::ChromiumBdict,
                    label,
                    path: app_sup.join(rel),
                });
            }
            push_firefox_profile_dirs(
                app_sup.join("Firefox").join("Profiles"),
                "hunspell (Firefox)",
                &mut out,
            );
            out.push(SearchDir {
                kind: DirKind::Hunspell,
                label: "hunspell (macOS Spelling)",
                path: hp.join("Library").join("Spelling"),
            });
        }
        out.push(SearchDir {
            kind: DirKind::Hunspell,
            label: "hunspell (System)",
            path: PathBuf::from("/Library/Spelling"),
        });
        push_libreoffice_ext_dirs(
            PathBuf::from("/Applications/LibreOffice.app/Contents/Resources/extensions"),
            &mut out,
        );
    }

    #[cfg(target_os = "linux")]
    {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|h| h.join(".local").join("share")));
        let cfg_home = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|h| h.join(".config")));

        if let Some(dh) = &data_home {
            out.push(SearchDir {
                kind: DirKind::Mixed,
                label: "hunspell/bdic (User)",
                path: dh.join("TextVN").join("dicts"),
            });
            out.push(SearchDir {
                kind: DirKind::Hunspell,
                label: "hunspell (User)",
                path: dh.join("hunspell"),
            });
        }
        if let Some(ch) = &cfg_home {
            for (rel, label) in [
                ("google-chrome/Dictionaries", "browser-bdic (Chrome)"),
                ("microsoft-edge/Dictionaries", "browser-bdic (Edge)"),
                (
                    "BraveSoftware/Brave-Browser/Dictionaries",
                    "browser-bdic (Brave)",
                ),
                ("chromium/Dictionaries", "browser-bdic (Chromium)"),
                ("vivaldi/Dictionaries", "browser-bdic (Vivaldi)"),
                ("Code/Dictionaries", "browser-bdic (VS Code)"),
            ] {
                out.push(SearchDir {
                    kind: DirKind::ChromiumBdict,
                    label,
                    path: ch.join(rel),
                });
            }
        }
        if let Some(h) = &home {
            push_firefox_profile_dirs(
                h.join(".mozilla").join("firefox"),
                "hunspell (Firefox)",
                &mut out,
            );
        }
        for (p, label) in [
            ("/usr/share/hunspell", "hunspell (System)"),
            ("/usr/share/myspell/dicts", "hunspell (System)"),
            ("/usr/share/myspell", "hunspell (System)"),
        ] {
            out.push(SearchDir {
                kind: DirKind::Hunspell,
                label,
                path: PathBuf::from(p),
            });
        }
        push_libreoffice_ext_dirs(
            PathBuf::from("/usr/lib/libreoffice/share/extensions"),
            &mut out,
        );
        push_libreoffice_ext_dirs(
            PathBuf::from("/usr/share/libreoffice/share/extensions"),
            &mut out,
        );
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let n = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let p = std::env::temp_dir().join(format!("textvn-{tag}-{}-{n}", std::process::id()));
            std::fs::create_dir_all(&p).expect("create temp dir");
            Self(p)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn qa_pnb_builtin_chain_va_uu_tien_hunspell_cach_ly_vi_en() {
        // 1. Khi khong co thu muc ngoai -> dung Tang 3 Builtin cho ca VI + EN.
        let builtin = FallbackSpellChain::from_sources(&[], true);
        assert_eq!(
            builtin.diagnostics(),
            (SpellSource::Builtin, SpellSource::Builtin)
        );
        assert!(builtin.contains("trường"));
        assert!(!builtin.contains("chềt")); // SyllableTones bat sai thanh
        assert!(builtin.contains("receive"));
        assert!(!builtin.contains("recieve")); // BuiltInEnDict bat sai EN
        assert_eq!(builtin.suggest("recieve", 3), vec!["receive".to_string()]);
        assert!(builtin.contains("kubernetes")); // 0% FP tu ky thuat

        // 2. Khi co Firefox `en_US.dic` (khong co `vi`) -> EN nang cap len Hunspell, VI giu Builtin.
        let tmp = TempDir::new("spellfb");
        std::fs::write(tmp.0.join("en_US.dic"), "2\nhello\nworld\n").unwrap();
        // Tao 1 file en_UK khong dung vao `vi` + 1 file `.bdic` hong de kiem fail-open.
        std::fs::write(tmp.0.join("vi-VN-broken.bdic"), b"NOT_A_BDIC").unwrap();

        let chain = FallbackSpellChain::from_sources(
            &[SearchDir {
                kind: DirKind::Mixed,
                label: "hunspell (Firefox-test)",
                path: tmp.0.clone(),
            }],
            true,
        );
        assert_eq!(
            chain.diagnostics(),
            (
                SpellSource::Builtin,
                SpellSource::HunspellDic("hunspell (Firefox-test)")
            )
        );
        assert!(chain.contains("hello"));
        assert!(!chain.contains("helo"));
        assert_eq!(chain.suggest("helo", 3), vec!["hello".to_string()]);
        // VI khong bi anh huong boi en_US.dic va khong chet vi .bdic hong:
        assert!(chain.contains("trường"));
        assert!(!chain.contains("chềt"));
    }
}
