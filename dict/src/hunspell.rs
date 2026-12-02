// SPDX-License-Identifier: GPL-3.0-or-later
//! SPELL-FB-1 — Trinh doc tu dien Hunspell (`.dic` + `.aff`) **thuan Rust, 0 `unsafe`**.
//!
//! Dung de doc tu dien da cai san tren may nguoi dung (Firefox, LibreOffice,
//! `/usr/share/hunspell`, `~/Library/Spelling`, `%APPDATA%\TextVN\dicts`) ma
//! **khong** can dong goi file tu dien ben thu ba vao repo hay ban phat hành.
//! Cung cung cap `AffixRules` va `damerau_osa` dung chung cho [`crate::bdict`].

use std::collections::{HashMap, HashSet};
use std::path::Path;

use textvn_assist::dict::Dictionary;

/// Gioi han kich thuoc tep doc vao RAM (16 MiB — chong tep loi lam treo IME).
pub(crate) const MAX_DICT_FILE_BYTES: usize = 16 * 1024 * 1024;
/// So tu toi da nap tu `.dic`.
const MAX_WORDS: usize = 500_000;
/// Gioi han so ung vien quet trong moi lan `suggest` (giu do tre < 1 ms).
const MAX_SUGGEST_SCAN: usize = 4096;

/// Khoang cach Damerau-Levenshtein (OSA, toi da 3 de cat som).
pub(crate) fn damerau_osa(a: &[char], b: &[char]) -> usize {
    let (n, m) = (a.len(), b.len());
    if n.abs_diff(m) > 2 {
        return 3;
    }
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, val) in d[0].iter_mut().enumerate() {
        *val = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }
    d[n][m]
}

/// Giai ma buffer `.dic`/`.aff`: uu tien UTF-8, neu khong hop le thi map Latin-1.
pub(crate) fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.strip_prefix('\u{feff}').unwrap_or(s).to_string(),
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    }
}

/// Che do ma hoa co trong `.dic`/`.aff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FlagMode {
    /// Mac dinh: 1 ky tu = 1 co.
    Single,
    /// `FLAG long`: 2 ky tu = 1 co.
    Long,
    /// `FLAG num`: so thap phan cach bang dau phay (`12,34`).
    Num,
    /// `FLAG UTF-8`: 1 Unicode scalar = 1 co.
    Utf8,
}

#[derive(Debug, Clone)]
pub(crate) struct AffixEntry {
    pub flag_id: u16,
    pub cross: bool,
    pub strip: String,
    pub add: String,
    pub cond: String,
}

/// Quy tac `.aff` dung chung giua Hunspell va Chromium `.bdic`.
#[derive(Debug, Clone)]
pub(crate) struct AffixRules {
    pub flag_mode: FlagMode,
    pub prefixes: Vec<AffixEntry>,
    pub suffixes: Vec<AffixEntry>,
    pub reps: Vec<(String, String)>,
    pub forbidden_flag: Option<u16>,
    pub need_affix_flag: Option<u16>,
    pub compound_only_flag: Option<u16>,
    flag_map: HashMap<String, u16>,
}

impl Default for AffixRules {
    fn default() -> Self {
        Self::new()
    }
}

impl AffixRules {
    pub(crate) fn new() -> Self {
        Self {
            flag_mode: FlagMode::Single,
            prefixes: Vec::new(),
            suffixes: Vec::new(),
            reps: Vec::new(),
            forbidden_flag: None,
            need_affix_flag: None,
            compound_only_flag: None,
            flag_map: HashMap::new(),
        }
    }

    fn intern_flag(&mut self, token: &str) -> u16 {
        if let Some(&id) = self.flag_map.get(token) {
            return id;
        }
        let next = u16::try_from(self.flag_map.len()).unwrap_or(u16::MAX - 1);
        self.flag_map.insert(token.to_string(), next);
        next
    }

    /// Parse noi dung `.aff` (hoac phan affix rules + rep tu `.bdic`).
    pub(crate) fn parse_aff(&mut self, text: &str) {
        let mut active_kind: Option<(bool, u16, bool)> = None; // (is_pfx, flag_id, cross)
        let mut remaining = 0usize;

        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }
            match parts[0] {
                "FLAG" if parts.len() >= 2 => {
                    self.flag_mode = match parts[1] {
                        "long" => FlagMode::Long,
                        "num" => FlagMode::Num,
                        "UTF-8" | "utf-8" => FlagMode::Utf8,
                        _ => FlagMode::Single,
                    };
                }
                "FORBIDDENWORD" if parts.len() >= 2 => {
                    self.forbidden_flag = Some(self.intern_flag(parts[1]));
                }
                "NEEDAFFIX" | "PSEUDOROOT" if parts.len() >= 2 => {
                    self.need_affix_flag = Some(self.intern_flag(parts[1]));
                }
                "ONLYINCOMPOUND" if parts.len() >= 2 => {
                    self.compound_only_flag = Some(self.intern_flag(parts[1]));
                }
                "REP" if parts.len() >= 3 && !parts[1].chars().all(|c| c.is_ascii_digit()) => {
                    let from = parts[1].replace('_', " ").to_lowercase();
                    let to = parts[2].replace('_', " ").to_lowercase();
                    if !from.is_empty() && from != to && self.reps.len() < 4096 {
                        self.reps.push((from, to));
                    }
                }
                "PFX" | "SFX" if parts.len() >= 4 => {
                    let is_pfx = parts[0] == "PFX";
                    if remaining > 0 {
                        if let Some((k_pfx, flag_id, cross)) = active_kind {
                            if k_pfx == is_pfx && parts.len() >= 5 {
                                let strip_raw = if parts[2] == "0" { "" } else { parts[2] };
                                let add_full = parts[3].split('/').next().unwrap_or("");
                                let add_raw = if add_full == "0" { "" } else { add_full };
                                let entry = AffixEntry {
                                    flag_id,
                                    cross,
                                    strip: strip_raw.to_lowercase(),
                                    add: add_raw.to_lowercase(),
                                    cond: parts[4].to_lowercase(),
                                };
                                if is_pfx {
                                    if self.prefixes.len() < 16_384 {
                                        self.prefixes.push(entry);
                                    }
                                } else if self.suffixes.len() < 16_384 {
                                    self.suffixes.push(entry);
                                }
                                remaining -= 1;
                                if remaining == 0 {
                                    active_kind = None;
                                }
                                continue;
                            }
                        }
                    }
                    if let Ok(count) = parts[3].parse::<usize>() {
                        let flag_id = self.intern_flag(parts[1]);
                        let cross = parts[2].eq_ignore_ascii_case("Y");
                        active_kind = if count > 0 {
                            Some((is_pfx, flag_id, cross))
                        } else {
                            None
                        };
                        remaining = count;
                    }
                }
                _ => {}
            }
        }
    }

    /// Chuyen chuoi co (VD `"DS"` hay `"12,34"`) thanh danh sach `flag_id`.
    pub(crate) fn parse_flags_existing(&self, raw: &str) -> Vec<u16> {
        if raw.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        match self.flag_mode {
            FlagMode::Single | FlagMode::Utf8 => {
                let mut buf = [0u8; 4];
                for ch in raw.chars() {
                    let s = ch.encode_utf8(&mut buf);
                    if let Some(&id) = self.flag_map.get(s) {
                        out.push(id);
                    }
                }
            }
            FlagMode::Long => {
                let mut chars = raw.chars();
                while let Some(a) = chars.next() {
                    if let Some(b) = chars.next() {
                        let mut s = String::with_capacity(2);
                        s.push(a);
                        s.push(b);
                        if let Some(&id) = self.flag_map.get(&s) {
                            out.push(id);
                        }
                    }
                }
            }
            FlagMode::Num => {
                for tok in raw.split(',') {
                    if let Some(&id) = self.flag_map.get(tok.trim()) {
                        out.push(id);
                    }
                }
            }
        }
        out
    }

    /// Kiem tra dieu kien duoi (SFX) hoac dau (PFX) don gian cua Hunspell.
    fn matches_cond(text: &str, cond: &str, from_start: bool) -> bool {
        if cond == "." || cond.is_empty() {
            return true;
        }
        let mut tokens: Vec<&str> = Vec::new();
        let bytes = cond.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'[' {
                if let Some(rel_end) = cond[i..].find(']') {
                    tokens.push(&cond[i..=i + rel_end]);
                    i += rel_end + 1;
                    continue;
                }
            }
            if let Some(ch) = cond[i..].chars().next() {
                tokens.push(&cond[i..i + ch.len_utf8()]);
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        let text_chars: Vec<char> = text.chars().collect();
        if text_chars.len() < tokens.len() {
            return false;
        }
        let slice = if from_start {
            &text_chars[..tokens.len()]
        } else {
            &text_chars[text_chars.len() - tokens.len()..]
        };
        for (&ch, &pat) in slice.iter().zip(tokens.iter()) {
            if pat == "." {
                continue;
            }
            if pat.starts_with('[') && pat.ends_with(']') {
                let inner = &pat[1..pat.len() - 1];
                if let Some(neg) = inner.strip_prefix('^') {
                    if neg.chars().any(|c| c == ch) {
                        return false;
                    }
                } else if !inner.chars().any(|c| c == ch) {
                    return false;
                }
            } else if !pat.starts_with(ch) {
                return false;
            }
        }
        true
    }

    pub(crate) fn allows_bare(&self, flags: &[u16]) -> bool {
        if let Some(f) = self.forbidden_flag {
            if flags.contains(&f) {
                return false;
            }
        }
        if let Some(f) = self.need_affix_flag {
            if flags.contains(&f) {
                return false;
            }
        }
        if let Some(f) = self.compound_only_flag {
            if flags.contains(&f) {
                return false;
            }
        }
        true
    }

    /// Kiem tra `word` qua stem goc + cac quy tac SFX/PFX (bao gom 1 lop cross-product).
    pub(crate) fn check_with_lookup<'a, F>(&self, word: &str, lookup: F) -> bool
    where
        F: Fn(&str) -> Option<std::borrow::Cow<'a, [u16]>>,
    {
        if let Some(flags) = lookup(word) {
            if self.allows_bare(&flags) {
                return true;
            }
        }

        // Thu cat hau to (SFX).
        for sfx in &self.suffixes {
            if let Some(stem_core) = word.strip_suffix(sfx.add.as_str()) {
                let mut cand = String::with_capacity(stem_core.len() + sfx.strip.len());
                cand.push_str(stem_core);
                cand.push_str(&sfx.strip);
                if Self::matches_cond(&cand, &sfx.cond, false) {
                    if let Some(flags) = lookup(&cand) {
                        if flags.contains(&sfx.flag_id)
                            && !self.forbidden_flag.is_some_and(|f| flags.contains(&f))
                        {
                            return true;
                        }
                    }
                    if sfx.cross {
                        for pfx in &self.prefixes {
                            if !pfx.cross {
                                continue;
                            }
                            if let Some(rest) = cand.strip_prefix(pfx.add.as_str()) {
                                let mut base = String::with_capacity(pfx.strip.len() + rest.len());
                                base.push_str(&pfx.strip);
                                base.push_str(rest);
                                if Self::matches_cond(&base, &pfx.cond, true) {
                                    if let Some(flags) = lookup(&base) {
                                        if flags.contains(&sfx.flag_id)
                                            && flags.contains(&pfx.flag_id)
                                            && !self
                                                .forbidden_flag
                                                .is_some_and(|f| flags.contains(&f))
                                        {
                                            return true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Thu cat tien to (PFX).
        for pfx in &self.prefixes {
            if let Some(rest) = word.strip_prefix(pfx.add.as_str()) {
                let mut cand = String::with_capacity(pfx.strip.len() + rest.len());
                cand.push_str(&pfx.strip);
                cand.push_str(rest);
                if Self::matches_cond(&cand, &pfx.cond, true) {
                    if let Some(flags) = lookup(&cand) {
                        if flags.contains(&pfx.flag_id)
                            && !self.forbidden_flag.is_some_and(|f| flags.contains(&f))
                        {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    /// Sinh goi y tu bang `REP` va kiem tra bang `contains`.
    pub(crate) fn suggest_from_reps<F>(&self, word: &str, limit: usize, contains: F) -> Vec<String>
    where
        F: Fn(&str) -> bool,
    {
        if limit == 0 || self.reps.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for (from, to) in &self.reps {
            if out.len() >= limit {
                break;
            }
            for (idx, _) in word.match_indices(from.as_str()) {
                let mut cand = String::with_capacity(word.len() - from.len() + to.len());
                cand.push_str(&word[..idx]);
                cand.push_str(to);
                cand.push_str(&word[idx + from.len()..]);
                if cand != word && seen.insert(cand.clone()) && contains(&cand) {
                    out.push(cand);
                    if out.len() >= limit {
                        break;
                    }
                }
            }
        }
        out
    }
}

/// Tu dien Hunspell nap tu `.dic` (+ tuy chon `.aff`).
pub struct HunspellDict {
    words: HashMap<Box<str>, Vec<u16>>,
    buckets: HashMap<u8, Vec<Box<str>>>,
    aff: AffixRules,
}

impl HunspellDict {
    /// Nap tu duong dan `.dic` (va `.aff` neu co). Tra `None` neu tep qua lon hoac rong.
    pub fn load_paths(dic_path: &Path, aff_path: Option<&Path>) -> Option<Self> {
        let meta = std::fs::metadata(dic_path).ok()?;
        if meta.len() as usize > MAX_DICT_FILE_BYTES || meta.len() == 0 {
            return None;
        }
        let dic_bytes = std::fs::read(dic_path).ok()?;
        let aff_bytes = match aff_path {
            Some(p) => match std::fs::metadata(p) {
                Ok(m) if (m.len() as usize) <= MAX_DICT_FILE_BYTES => std::fs::read(p).ok(),
                _ => None,
            },
            None => None,
        };
        Self::from_bytes(&dic_bytes, aff_bytes.as_deref())
    }

    /// Tao tu buffer `.dic` + `.aff` (thuan in-memory, dung duoc cho test).
    pub fn from_bytes(dic_bytes: &[u8], aff_bytes: Option<&[u8]>) -> Option<Self> {
        if dic_bytes.is_empty() || dic_bytes.len() > MAX_DICT_FILE_BYTES {
            return None;
        }
        let mut aff = AffixRules::new();
        if let Some(ab) = aff_bytes {
            let aff_text = decode_text(ab);
            aff.parse_aff(&aff_text);
        }

        let dic_text = decode_text(dic_bytes);
        let mut words: HashMap<Box<str>, Vec<u16>> = HashMap::new();
        let mut buckets: HashMap<u8, Vec<Box<str>>> = HashMap::new();

        for (idx, raw) in dic_text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            if idx == 0 && !line.contains('/') && line.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if words.len() >= MAX_WORDS {
                break;
            }
            // Bo chu thich hinh thai sau tab (theo chuan Hunspell `.dic`).
            let main_part = line.split('\t').next().unwrap_or("").trim();
            if main_part.is_empty() {
                continue;
            }
            let (stem_raw, flags_raw) = split_unescaped_slash(main_part);
            let stem = stem_raw.replace("\\/", "/").to_lowercase();
            if stem.is_empty() || stem.chars().any(char::is_whitespace) {
                continue;
            }
            let flags = aff.parse_flags_existing(flags_raw);
            let boxed: Box<str> = stem.into_boxed_str();
            let char_len = boxed.chars().count().min(63) as u8;
            words
                .entry(boxed.clone())
                .and_modify(|existing| {
                    for &f in &flags {
                        if !existing.contains(&f) {
                            existing.push(f);
                        }
                    }
                })
                .or_insert_with(|| {
                    buckets.entry(char_len).or_default().push(boxed);
                    flags
                });
        }

        if words.is_empty() {
            return None;
        }
        Some(Self {
            words,
            buckets,
            aff,
        })
    }

    /// So stem da nap tu `.dic`.
    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// `true` neu khong co muc nao.
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

fn split_unescaped_slash(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == b'/' {
            return (&s[..i], &s[i + 1..]);
        }
        i += 1;
    }
    (s, "")
}

impl Dictionary for HunspellDict {
    fn contains(&self, word: &str) -> bool {
        let lower = word.to_lowercase();
        self.aff.check_with_lookup(&lower, |stem| {
            self.words
                .get(stem)
                .map(|v| std::borrow::Cow::Borrowed(v.as_slice()))
        })
    }

    fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
        if limit == 0 || word.is_empty() {
            return Vec::new();
        }
        let lower = word.to_lowercase();
        let mut results = self
            .aff
            .suggest_from_reps(&lower, limit, |c| self.contains(c));
        if results.len() >= limit {
            return results;
        }

        let target_chars: Vec<char> = lower.chars().collect();
        let target_len = target_chars.len();
        let lo = target_len.saturating_sub(2).min(63) as u8;
        let hi = (target_len + 2).min(63) as u8;

        let mut scored: Vec<(usize, &str)> = Vec::new();
        let mut scanned = 0usize;
        'outer: for len_key in lo..=hi {
            if let Some(list) = self.buckets.get(&len_key) {
                for cand in list {
                    if scanned >= MAX_SUGGEST_SCAN {
                        break 'outer;
                    }
                    scanned += 1;
                    let c_str = cand.as_ref();
                    if c_str == lower {
                        continue;
                    }
                    let c_chars: Vec<char> = c_str.chars().collect();
                    let dist = damerau_osa(&target_chars, &c_chars);
                    if dist <= 2 {
                        scored.push((dist, c_str));
                    }
                }
            }
        }
        scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        for (_, cand) in scored {
            if results.len() >= limit {
                break;
            }
            if !results.iter().any(|r| r == cand) {
                results.push(cand.to_string());
            }
        }
        results
    }

    fn confidence(&self, _word: &str, suggestions: &[String]) -> u8 {
        if suggestions.len() == 1 {
            65
        } else {
            60
        }
    }

    fn cheap_suggest(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qa_pnb_hunspell_sfx_rep_va_utf8_viet() {
        let aff = br"
SET UTF-8
REP 1
REP ph f
SFX D Y 1
SFX D 0 ed .
";
        let dic = "4\nwalk/D\nphone\ntrường\ntiếng\n".as_bytes();
        let dict = HunspellDict::from_bytes(dic, Some(aff)).expect("load hunspell ok");

        // Duong: stem goc, chia SFX, UTF-8 Viet, va goi y REP ph->f.
        assert!(dict.contains("walk"));
        assert!(dict.contains("walked"));
        assert!(dict.contains("trường"));
        assert!(dict.contains("tiếng"));
        assert!(!dict.contains("trưởg"));
        assert_eq!(dict.suggest("fone", 3), vec!["phone".to_string()]);
        assert!(dict.suggest("tiểng", 3).contains(&"tiếng".to_string()));

        // Am & bien: rong / qua lon / limit=0.
        assert!(HunspellDict::from_bytes(b"", None).is_none());
        assert!(dict.suggest("fone", 0).is_empty());
        assert!(dict.cheap_suggest());
    }
}
