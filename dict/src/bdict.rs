// SPDX-License-Identifier: GPL-3.0-or-later
//! SPELL-FB-1 — Trinh doc tu dien nhi phan Chromium `.bdic` **thuan Rust, 0 `unsafe`**.
//!
//! Ho tro dinh dang BDICT v2.0 (`third_party/hunspell/google/bdict.h` cua Chromium:
//! header 32 byte, `AffHeader` 16 byte, bang `REP`/affix, va cay trie gom
//! Leaf / Lookup 16&32-bit + 0th / List 8&16-bit). Dung de doc truc tiep cac
//! tep `.bdic` da cai san theo Chrome / Edge / Brave / Chromium / Vivaldi / VS Code.
//!
//! Moi thao tac truy cap byte deu qua `.get(..)` co kiem tra bien + gioi han do
//! sau (`MAX_TRIE_DEPTH = 64`), tep hong/tran/vong lap deu tra `None`/`false` an
//! toan (khong bao gio panic).

use std::collections::HashSet;
use std::path::Path;

use textvn_assist::dict::Dictionary;

use crate::hunspell::{decode_text, AffixRules, MAX_DICT_FILE_BYTES};

const BDIC_SIGNATURE: u32 = 0x6369_4442; // "BDic" little-endian
const BDIC_MAJOR_V2: u16 = 2;
const HEADER_LEN: usize = 32;
const AFF_HEADER_LEN: usize = 16;
const MAX_TRIE_DEPTH: usize = 64;
const MAX_AFFIXES_PER_WORD: usize = 32;

const LEAF_NODE_TYPE_MASK: u8 = 0x80;
const LEAF_NODE_TYPE_VALUE: u8 = 0x00;
const LEAF_NODE_ADDITIONAL_MASK: u8 = 0xC0;
const LEAF_NODE_ADDITIONAL_VALUE: u8 = 0x40;
const LEAF_NODE_FOLLOWING_MASK: u8 = 0xA0;
const LEAF_NODE_FOLLOWING_VALUE: u8 = 0x20;
const LEAF_NODE_FIRST_BYTE_AFFIX_MASK: u8 = 0x1F;
const FIRST_AFFIX_IS_UNUSED: u16 = 0x1FFF;
const LEAF_FOLLOWING_TERMINATOR: u16 = 0xFFFF;

const LOOKUP_NODE_TYPE_MASK: u8 = 0xFC;
const LOOKUP_NODE_TYPE_VALUE: u8 = 0xC0;
const LOOKUP_NODE_0TH_MASK: u8 = 0xFD;
const LOOKUP_NODE_0TH_VALUE: u8 = 0xC1;
const LOOKUP_NODE_32BIT_MASK: u8 = 0xFE;
const LOOKUP_NODE_32BIT_VALUE: u8 = 0xC2;

const LIST_NODE_TYPE_MASK: u8 = 0xE0;
const LIST_NODE_TYPE_VALUE: u8 = 0xE0;
const LIST_NODE_16BIT_MASK: u8 = 0xF0;
const LIST_NODE_16BIT_VALUE: u8 = 0xF0;
const LIST_NODE_COUNT_MASK: u8 = 0x0F;

/// Bang nguyen am co dau tieng Viet de sinh bien the 1-edit khi goi y.
const VI_VOWEL_GROUPS: [&str; 12] = [
    "aàáảãạăằắẳẵặâầấẩẫậ",
    "aàáảãạ",
    "ăằắẳẵặ",
    "âầấẩẫậ",
    "eèéẻẽẹêềếểễệ",
    "êềếểễệ",
    "iìíỉĩị",
    "oòóỏõọôồốổỗộơờớởỡợ",
    "ôồốổỗộ",
    "ơờớởỡợ",
    "uùúủũụưừứửữự",
    "yỳýỷỹỵ",
];

fn u16_le(data: &[u8], off: usize) -> Option<u16> {
    let b = data.get(off..off.checked_add(2)?)?;
    Some(u16::from_le_bytes([b[0], b[1]]))
}

fn u32_le(data: &[u8], off: usize) -> Option<u32> {
    let b = data.get(off..off.checked_add(4)?)?;
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn read_cstr(data: &[u8], off: usize) -> Option<(&[u8], usize)> {
    let tail = data.get(off..)?;
    let nul_pos = tail.iter().position(|&b| b == 0)?;
    Some((&tail[..nul_pos], off + nul_pos + 1))
}

fn parse_affix_groups(data: &[u8], start: usize, end_hint: usize) -> Vec<String> {
    let limit = if end_hint > start && end_hint <= data.len() {
        end_hint
    } else {
        data.len()
    };
    let mut out = Vec::new();
    let mut off = start;
    while off < limit {
        let Some((slice, next)) = read_cstr(data, off) else {
            break;
        };
        if slice.is_empty() && !out.is_empty() {
            break;
        }
        out.push(decode_text(slice));
        off = next;
        if out.len() >= 65_536 {
            break;
        }
    }
    out
}

fn parse_rep_pairs(data: &[u8], start: usize) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut off = start;
    while let Some((src, n1)) = read_cstr(data, off) {
        if src.is_empty() {
            break;
        }
        let Some((dst, n2)) = read_cstr(data, n1) else {
            break;
        };
        let from = decode_text(src).to_lowercase();
        let to = decode_text(dst).to_lowercase();
        if !from.is_empty() && from != to {
            out.push((from, to));
        }
        off = n2;
        if out.len() >= 4096 {
            break;
        }
    }
    out
}

/// Tu dien Chromium `.bdic` da nap vao bo nho.
pub struct BdictDict {
    data: Vec<u8>,
    dic_offset: usize,
    affix_groups: Vec<String>,
    aff: AffixRules,
}

impl BdictDict {
    /// Doc tep `.bdic` tu o cung. Tra `None` neu tep hong, rong hoac qua 16 MiB.
    pub fn load_path(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        if meta.len() == 0 || meta.len() as usize > MAX_DICT_FILE_BYTES {
            return None;
        }
        let bytes = std::fs::read(path).ok()?;
        Self::from_bytes(bytes)
    }

    /// Tao tu buffer `.bdic` v2.0 (thuan in-memory).
    pub fn from_bytes(data: Vec<u8>) -> Option<Self> {
        if data.len() < HEADER_LEN || data.len() > MAX_DICT_FILE_BYTES {
            return None;
        }
        let sig = u32_le(&data, 0)?;
        let major = u16_le(&data, 4)?;
        if sig != BDIC_SIGNATURE || major != BDIC_MAJOR_V2 {
            return None;
        }
        let aff_offset = u32_le(&data, 8)? as usize;
        let dic_offset = u32_le(&data, 12)? as usize;
        if aff_offset < HEADER_LEN
            || aff_offset.checked_add(AFF_HEADER_LEN)? > data.len()
            || dic_offset < HEADER_LEN
            || dic_offset >= data.len()
        {
            return None;
        }

        let affix_group_offset = u32_le(&data, aff_offset)? as usize;
        let affix_rule_offset = u32_le(&data, aff_offset + 4)? as usize;
        let rep_offset = u32_le(&data, aff_offset + 8)? as usize;
        let other_offset = u32_le(&data, aff_offset + 12)? as usize;

        if affix_group_offset >= data.len()
            || affix_rule_offset >= data.len()
            || rep_offset >= data.len()
            || other_offset >= data.len()
        {
            return None;
        }

        let affix_groups = parse_affix_groups(&data, affix_group_offset, affix_rule_offset);

        let mut aff = AffixRules::new();
        if let Some((other_bytes, _)) = read_cstr(&data, other_offset) {
            aff.parse_aff(&decode_text(other_bytes));
        }
        if let Some((rule_bytes, _)) = read_cstr(&data, affix_rule_offset) {
            aff.parse_aff(&decode_text(rule_bytes));
        }
        for (from, to) in parse_rep_pairs(&data, rep_offset) {
            if aff.reps.len() < 4096 {
                aff.reps.push((from, to));
            }
        }

        Some(Self {
            data,
            dic_offset,
            affix_groups,
            aff,
        })
    }

    /// Tim `word` (UTF-8) trong trie `.bdic`; tra ve danh sach `affix_group_id` neu khop.
    fn find_trie_raw(&self, word: &[u8]) -> Option<Vec<u16>> {
        let mut node_off = self.dic_offset;
        let mut depth = 0usize;

        for step in 0..=MAX_TRIE_DEPTH {
            if step == MAX_TRIE_DEPTH {
                return None;
            }
            let id = *self.data.get(node_off)?;

            if (id & LEAF_NODE_TYPE_MASK) == LEAF_NODE_TYPE_VALUE {
                return self.match_leaf(node_off, depth, word);
            }

            if (id & LOOKUP_NODE_TYPE_MASK) == LOOKUP_NODE_TYPE_VALUE {
                let is_32 = (id & LOOKUP_NODE_32BIT_MASK) == LOOKUP_NODE_32BIT_VALUE;
                let has_0th = (id & LOOKUP_NODE_0TH_MASK) == LOOKUP_NODE_0TH_VALUE;
                let first_char = *self.data.get(node_off + 1)?;
                let num_chars = *self.data.get(node_off + 2)? as usize;
                let zeroth_off = node_off + 3;
                let entry_size = if is_32 { 4 } else { 2 };
                let table_off = if has_0th {
                    zeroth_off.checked_add(entry_size)?
                } else {
                    zeroth_off
                };

                let next_byte = word.get(depth).copied().unwrap_or(0);
                if next_byte == 0 && has_0th {
                    let child = if is_32 {
                        u32_le(&self.data, zeroth_off)? as usize
                    } else {
                        node_off.checked_add(u16_le(&self.data, zeroth_off)? as usize)?
                    };
                    if child >= self.data.len() {
                        return None;
                    }
                    node_off = child;
                    continue;
                }

                let idx = (next_byte as isize) - (first_char as isize);
                if idx < 0 || (idx as usize) >= num_chars {
                    return None;
                }
                let entry_off = table_off.checked_add((idx as usize).checked_mul(entry_size)?)?;
                let child = if is_32 {
                    let v = u32_le(&self.data, entry_off)? as usize;
                    if v == 0 {
                        return None;
                    }
                    v
                } else {
                    let rel = u16_le(&self.data, entry_off)? as usize;
                    if rel == 0 {
                        return None;
                    }
                    node_off.checked_add(rel)?
                };
                if child >= self.data.len() {
                    return None;
                }
                let found_ch = first_char.wrapping_add(idx as u8);
                if found_ch != 0 {
                    depth += 1;
                }
                node_off = child;
                continue;
            }

            if (id & LIST_NODE_TYPE_MASK) == LIST_NODE_TYPE_VALUE {
                let is_16 = (id & LIST_NODE_16BIT_MASK) == LIST_NODE_16BIT_VALUE;
                let count = (id & LIST_NODE_COUNT_MASK) as usize;
                let list_begin = node_off + 1;
                let item_size = if is_16 { 3 } else { 2 };
                let children_begin = list_begin.checked_add(count.checked_mul(item_size)?)?;
                if children_begin > self.data.len() {
                    return None;
                }
                let next_byte = word.get(depth).copied().unwrap_or(0);
                let mut matched = None;
                for i in 0..count {
                    let item_off = list_begin + i * item_size;
                    let ch = *self.data.get(item_off)?;
                    if ch == next_byte {
                        let rel = if is_16 {
                            u16_le(&self.data, item_off + 1)? as usize
                        } else {
                            *self.data.get(item_off + 1)? as usize
                        };
                        let child = children_begin.checked_add(rel)?;
                        if child >= self.data.len() {
                            return None;
                        }
                        matched = Some((ch, child));
                        break;
                    }
                }
                let (found_ch, child) = matched?;
                if found_ch != 0 {
                    depth += 1;
                }
                node_off = child;
                continue;
            }

            return None;
        }
        None
    }

    fn match_leaf(&self, node_off: usize, depth: usize, word: &[u8]) -> Option<Vec<u16>> {
        let id = *self.data.get(node_off)?;
        let low = *self.data.get(node_off + 1)?;
        let first_affix = (((id & LEAF_NODE_FIRST_BYTE_AFFIX_MASK) as u16) << 8) | (low as u16);
        let has_add = (id & LEAF_NODE_ADDITIONAL_MASK) == LEAF_NODE_ADDITIONAL_VALUE;
        let has_follow = (id & LEAF_NODE_FOLLOWING_MASK) == LEAF_NODE_FOLLOWING_VALUE;

        let additional_bytes = if has_add {
            let (tail, next_off) = read_cstr(&self.data, node_off + 2)?;
            if depth.checked_add(tail.len())? != word.len() {
                return None;
            }
            if word.get(depth..)? != tail {
                return None;
            }
            next_off - (node_off + 2)
        } else {
            if depth != word.len() {
                return None;
            }
            0
        };

        let mut affixes = Vec::new();
        if first_affix != FIRST_AFFIX_IS_UNUSED {
            affixes.push(first_affix);
        }
        if has_follow || first_affix == FIRST_AFFIX_IS_UNUSED {
            let start = node_off + 2 + additional_bytes;
            let list_off = usize::from(first_affix != FIRST_AFFIX_IS_UNUSED);
            for i in 0..(MAX_AFFIXES_PER_WORD - list_off) {
                let entry = u16_le(&self.data, start + i * 2)?;
                if entry == LEAF_FOLLOWING_TERMINATOR {
                    break;
                }
                affixes.push(entry);
            }
        }
        Some(affixes)
    }

    /// Tim `stem` trong trie (thu lowercase truoc, roi TitleCase cho danh tu rieng)
    /// va chuyen `affix_group_id` sang danh sach co cua [`AffixRules`].
    fn lookup_stem_flags(&self, stem: &str) -> Option<Vec<u16>> {
        let group_ids = if let Some(ids) = self.find_trie_raw(stem.as_bytes()) {
            ids
        } else {
            let mut chars = stem.chars();
            let first = chars.next()?;
            let titled: String = first.to_uppercase().chain(chars).collect();
            if titled == stem {
                return None;
            }
            self.find_trie_raw(titled.as_bytes())?
        };

        let mut out = Vec::new();
        for gid in group_ids {
            if let Some(group_str) = self.affix_groups.get(gid as usize) {
                for f in self.aff.parse_flags_existing(group_str) {
                    if !out.contains(&f) {
                        out.push(f);
                    }
                }
            }
        }
        Some(out)
    }
}

impl Dictionary for BdictDict {
    fn contains(&self, word: &str) -> bool {
        if word.is_empty() {
            return true;
        }
        let lower = word.to_lowercase();
        self.aff.check_with_lookup(&lower, |stem| {
            self.lookup_stem_flags(stem).map(std::borrow::Cow::Owned)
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
        let mut seen: HashSet<String> = results.iter().cloned().collect();
        seen.insert(lower.clone());
        if results.len() >= limit {
            return results;
        }

        let chars: Vec<char> = lower.chars().collect();
        if chars.len() > 32 {
            return results;
        }

        let mut push_cand = |cand: String, out: &mut Vec<String>| {
            if out.len() < limit && seen.insert(cand.clone()) && self.contains(&cand) {
                out.push(cand);
            }
        };

        // 1) Hoan vi 2 ky tu lien ke (loi pho bien nhat: "recieve" -> "receive").
        for i in 0..chars.len().saturating_sub(1) {
            let mut v = chars.clone();
            v.swap(i, i + 1);
            push_cand(v.into_iter().collect(), &mut results);
            if results.len() >= limit {
                return results;
            }
        }

        // 2) Xoa 1 ky tu ("tommorrow" -> "tomorrow").
        if chars.len() > 2 {
            for i in 0..chars.len() {
                let cand: String = chars[..i].iter().chain(&chars[i + 1..]).collect();
                push_cand(cand, &mut results);
                if results.len() >= limit {
                    return results;
                }
            }
        }

        // 3) Doi dau nguyen am Viet (neu co) hoac thay 1 chu cai ASCII.
        for i in 0..chars.len() {
            let orig = chars[i];
            if !orig.is_ascii() {
                for grp in VI_VOWEL_GROUPS {
                    if grp.chars().any(|c| c == orig) {
                        for rep in grp.chars() {
                            if rep != orig {
                                let mut v = chars.clone();
                                v[i] = rep;
                                push_cand(v.into_iter().collect(), &mut results);
                                if results.len() >= limit {
                                    return results;
                                }
                            }
                        }
                    }
                }
            } else {
                for rep in 'a'..='z' {
                    if rep != orig {
                        let mut v = chars.clone();
                        v[i] = rep;
                        push_cand(v.into_iter().collect(), &mut results);
                        if results.len() >= limit {
                            return results;
                        }
                    }
                }
            }
        }

        // 4) Chen 1 ky tu ASCII tai tung vi tri ("seprate" -> "separate").
        if lower.is_ascii() {
            for i in 0..=chars.len() {
                for ins in 'a'..='z' {
                    let mut v = Vec::with_capacity(chars.len() + 1);
                    v.extend_from_slice(&chars[..i]);
                    v.push(ins);
                    v.extend_from_slice(&chars[i..]);
                    push_cand(v.into_iter().collect(), &mut results);
                    if results.len() >= limit {
                        return results;
                    }
                }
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

    /// Tao buffer BDICT v2.0 toi gian hop le voi 1 List-16 node o goc + cac Leaf node.
    fn build_test_bdict(
        affix_groups: &[&str],
        affix_rules: &str,
        reps: &[(&str, &str)],
        entries: &[(&str, u16)],
    ) -> Vec<u8> {
        let mut buf = vec![0u8; HEADER_LEN + AFF_HEADER_LEN];

        let affix_group_off = buf.len() as u32;
        for g in affix_groups {
            buf.extend_from_slice(g.as_bytes());
            buf.push(0);
        }
        buf.push(0);

        let affix_rule_off = buf.len() as u32;
        buf.extend_from_slice(affix_rules.as_bytes());
        buf.push(0);

        let rep_off = buf.len() as u32;
        for (a, b) in reps {
            buf.extend_from_slice(a.as_bytes());
            buf.push(0);
            buf.extend_from_slice(b.as_bytes());
            buf.push(0);
        }
        buf.push(0);

        let other_off = buf.len() as u32;
        buf.extend_from_slice(b"SET UTF-8\n");
        buf.push(0);

        let dic_off = buf.len() as u32;
        // Root List-16 node: chon byte dau tien moi tu tro vao Leaf co additional string.
        assert!(entries.len() < 16);
        buf.push(LIST_NODE_16BIT_VALUE | (entries.len() as u8));
        let pair_table_start = buf.len();
        buf.resize(pair_table_start + entries.len() * 3, 0);
        let children_begin = buf.len();

        for (idx, (word, gid)) in entries.iter().enumerate() {
            let wb = word.as_bytes();
            assert!(!wb.is_empty());
            let rel = (buf.len() - children_begin) as u16;
            buf[pair_table_start + idx * 3] = wb[0];
            buf[pair_table_start + idx * 3 + 1..pair_table_start + idx * 3 + 3]
                .copy_from_slice(&rel.to_le_bytes());

            // Leaf voi additional string (`wb[1..]`), 13-bit affix ID = gid.
            let hi = LEAF_NODE_ADDITIONAL_VALUE | (((gid >> 8) as u8) & 0x1F);
            let lo = (gid & 0xFF) as u8;
            buf.push(hi);
            buf.push(lo);
            buf.extend_from_slice(&wb[1..]);
            buf.push(0);
        }

        // Dien Header (32 B) + AffHeader (16 B).
        buf[0..4].copy_from_slice(&BDIC_SIGNATURE.to_le_bytes());
        buf[4..6].copy_from_slice(&BDIC_MAJOR_V2.to_le_bytes());
        buf[6..8].copy_from_slice(&0u16.to_le_bytes());
        let aff_off = HEADER_LEN as u32;
        buf[8..12].copy_from_slice(&aff_off.to_le_bytes());
        buf[12..16].copy_from_slice(&dic_off.to_le_bytes());

        let ah = HEADER_LEN;
        buf[ah..ah + 4].copy_from_slice(&affix_group_off.to_le_bytes());
        buf[ah + 4..ah + 8].copy_from_slice(&affix_rule_off.to_le_bytes());
        buf[ah + 8..ah + 12].copy_from_slice(&rep_off.to_le_bytes());
        buf[ah + 12..ah + 16].copy_from_slice(&other_off.to_le_bytes());
        buf
    }

    #[test]
    fn qa_pnb_bdict_parse_list16_affix_rep_va_chong_corrupt() {
        let raw = build_test_bdict(
            &["", "D"],
            "SFX D Y 1\nSFX D 0 ed .\n",
            &[("f", "ph")],
            &[("receive", 0), ("walk", 1), ("phone", 0), ("trường", 0)],
        );
        let dict = BdictDict::from_bytes(raw).expect("parse bdict v2 ok");

        // Duong: goc, chia SFX, UTF-8 Viet, hoan vi ("recieve"), REP ("fone").
        assert!(dict.contains("receive"));
        assert!(dict.contains("walk"));
        assert!(dict.contains("walked"));
        assert!(dict.contains("trường"));
        assert!(!dict.contains("recieve"));
        assert_eq!(dict.suggest("recieve", 3), vec!["receive".to_string()]);
        assert_eq!(dict.suggest("fone", 3), vec!["phone".to_string()]);
        assert!(dict.suggest("trươnf", 3).is_empty()); // >2 edits
        assert!(dict.suggest("trưòng", 3).contains(&"trường".to_string()));

        // Am & bien: magic sai, header cut, offset ngoai bien -> None, khong panic.
        assert!(BdictDict::from_bytes(b"NOPE_BAD_MAGIC_HEADER_0000000000".to_vec()).is_none());
        assert!(BdictDict::from_bytes(vec![0u8; 10]).is_none());
        let mut bad_off = build_test_bdict(&[""], "", &[], &[("ok", 0)]);
        bad_off[12..16].copy_from_slice(&0x7FFF_FFFFu32.to_le_bytes());
        assert!(BdictDict::from_bytes(bad_off).is_none());
        assert!(dict.suggest("recieve", 0).is_empty());
    }
}
