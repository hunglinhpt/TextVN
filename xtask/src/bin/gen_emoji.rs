// SPDX-License-Identifier: GPL-3.0-or-later
//! gen-emoji — sinh `core/src/post/emoji_catalog.rs` từ CLDR annotations (vi + en).
//!
//! EMOJI-3 (P0-9): danh mục ĐẦY ĐỦ emoji chuẩn Unicode (mọi `cp` trong
//! `data/emoji/cldr-vi.xml` + `cldr-en.xml`, bản snapshot đã lưu trong repo — chạy offline),
//! với từ khoá tiếng Anh + tiếng Việt (có dấu và KHÔNG dấu). Zero-dep, không I/O lúc chạy
//! của sản phẩm; chạy một lần lúc build: `cargo run -p xtask --bin gen-emoji [--check]`.
//!
//! Ngân sách: file sinh tăng ≤ 300 KB so bản ~22 KB hiện tại (assert trong code + test).
//!
//! Cách dùng: `cargo run -p xtask --bin gen-emoji` (ghi file), `--check` (exit 1 nếu lệch).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Bỏ dấu tiếng Việt về không dấu (bảng đủ dùng cho từ khoá emoji thông dụng).
fn strip_vi(s: &str) -> String {
    let map: &[(char, char)] = &[
        ('à', 'a'),
        ('á', 'a'),
        ('ả', 'a'),
        ('ã', 'a'),
        ('ạ', 'a'),
        ('ă', 'a'),
        ('ằ', 'a'),
        ('ắ', 'a'),
        ('ẳ', 'a'),
        ('ẵ', 'a'),
        ('ặ', 'a'),
        ('â', 'a'),
        ('ầ', 'a'),
        ('ấ', 'a'),
        ('ẩ', 'a'),
        ('ẫ', 'a'),
        ('ậ', 'a'),
        ('đ', 'd'),
        ('è', 'e'),
        ('é', 'e'),
        ('ẻ', 'e'),
        ('ẽ', 'e'),
        ('ẹ', 'e'),
        ('ê', 'e'),
        ('ề', 'e'),
        ('ế', 'e'),
        ('ể', 'e'),
        ('ễ', 'e'),
        ('ệ', 'e'),
        ('ì', 'i'),
        ('í', 'i'),
        ('ỉ', 'i'),
        ('ĩ', 'i'),
        ('ị', 'i'),
        ('ò', 'o'),
        ('ó', 'o'),
        ('ỏ', 'o'),
        ('õ', 'o'),
        ('ọ', 'o'),
        ('ô', 'o'),
        ('ồ', 'o'),
        ('ố', 'o'),
        ('ổ', 'o'),
        ('ỗ', 'o'),
        ('ộ', 'o'),
        ('ơ', 'o'),
        ('ờ', 'o'),
        ('ớ', 'o'),
        ('ở', 'o'),
        ('ỡ', 'o'),
        ('ợ', 'o'),
        ('ù', 'u'),
        ('ú', 'u'),
        ('ủ', 'u'),
        ('ũ', 'u'),
        ('ụ', 'u'),
        ('ư', 'u'),
        ('ừ', 'u'),
        ('ứ', 'u'),
        ('ử', 'u'),
        ('ữ', 'u'),
        ('ự', 'u'),
        ('ỳ', 'y'),
        ('ý', 'y'),
        ('ỷ', 'y'),
        ('ỹ', 'y'),
        ('ỵ', 'y'),
        ('À', 'A'),
        ('Á', 'A'),
        ('Ả', 'A'),
        ('Ã', 'A'),
        ('Ạ', 'A'),
        ('Ă', 'A'),
        ('Ằ', 'A'),
        ('Ắ', 'A'),
        ('Ẳ', 'A'),
        ('Ẵ', 'A'),
        ('Ặ', 'A'),
        ('Â', 'A'),
        ('Ầ', 'A'),
        ('Ấ', 'A'),
        ('Ẩ', 'A'),
        ('Ẫ', 'A'),
        ('Ậ', 'A'),
        ('Đ', 'D'),
        ('È', 'E'),
        ('É', 'E'),
        ('Ẻ', 'E'),
        ('Ẽ', 'E'),
        ('Ẹ', 'E'),
        ('Ê', 'E'),
        ('Ề', 'E'),
        ('Ế', 'E'),
        ('Ể', 'E'),
        ('Ễ', 'E'),
        ('Ệ', 'E'),
        ('Ì', 'I'),
        ('Í', 'I'),
        ('Ỉ', 'I'),
        ('Ĩ', 'I'),
        ('Ị', 'I'),
        ('Ò', 'O'),
        ('Ó', 'O'),
        ('Ỏ', 'O'),
        ('Õ', 'O'),
        ('Ọ', 'O'),
        ('Ô', 'O'),
        ('Ồ', 'O'),
        ('Ố', 'O'),
        ('Ổ', 'O'),
        ('Ỗ', 'O'),
        ('Ộ', 'O'),
        ('Ơ', 'O'),
        ('Ờ', 'O'),
        ('Ớ', 'O'),
        ('Ở', 'O'),
        ('Ỡ', 'O'),
        ('Ợ', 'O'),
        ('Ù', 'U'),
        ('Ú', 'U'),
        ('Ủ', 'U'),
        ('Ũ', 'U'),
        ('Ụ', 'U'),
        ('Ư', 'U'),
        ('Ừ', 'U'),
        ('Ứ', 'U'),
        ('Ử', 'U'),
        ('Ữ', 'U'),
        ('Ự', 'U'),
        ('Ỳ', 'Y'),
        ('Ý', 'Y'),
        ('Ỷ', 'Y'),
        ('Ỹ', 'Y'),
        ('Ỵ', 'Y'),
    ];
    s.chars()
        .map(|c| {
            map.iter()
                .find(|(f, _)| *f == c)
                .map(|(_, t)| *t)
                .unwrap_or(c)
        })
        .collect()
}

/// fold về chữ thường không dấu (dùng cho tìm kiếm).
fn fold(s: &str) -> String {
    strip_vi(&s.to_lowercase())
}

/// `true` nếu chuỗi là glyph emoji (không phải ký tự thường/ASCII).
fn is_emoji_glyph(s: &str) -> bool {
    let Some(c) = s.chars().next() else {
        return false;
    };
    if (c as u32) < 0x2000 {
        return false;
    }
    if c.is_alphabetic() || c.is_numeric() {
        return false;
    }
    matches!(c as u32,
        0x203C | 0x2049 | 0x2122 | 0x2139 | 0x2194..=0x21AA | 0x231A..=0x231B
        | 0x2328 | 0x23CF..=0x23FA | 0x24C2 | 0x25AA..=0x25FE | 0x2600..=0x27BF
        | 0x2934..=0x2935 | 0x2B00..=0x2BFF | 0x3030 | 0x303D | 0x3297 | 0x3299
        | 0x1F000..=0x1FAFF | 0xFE0F)
}

/// Phân category thô theo codepoint đầu (7 nhóm hiện có).
fn category_of(s: &str) -> u8 {
    let Some(c) = s.chars().next() else { return 3 };
    match c as u32 {
        0x1F600..=0x1F64F | 0x2600..=0x26FF => 1, // smileys
        0x1F44D..=0x1F4FF => 2,                   // gestures/people
        0x2190..=0x21FF | 0x2B00..=0x2BFF | 0x1F500..=0x1F5FF => 3, // symbols
        0x1F300..=0x1F33F => 4,                   // nature/animals
        0x1F340..=0x1F3FF => 5,                   // food
        0x1F900..=0x1F9FF => 6,                   // work/supplemental
        _ => 7,                                   // activities/other
    }
}

/// Trích các annotation default (bỏ `type="tts"`) từ file CLDR: (cp, text).
fn parse_annotations(path: &Path) -> BTreeMap<String, String> {
    parse_annotations_kind(path, false)
}

/// QA-108: tên chính thức (`type="tts"`, vd 🦒 → "giraffe") — dùng làm shortcode khi từ khoá đầu
/// (CLDR xếp theo alphabet: "animal", "arrow", "face"…) bị nhiều emoji dùng chung.
fn parse_tts(path: &Path) -> BTreeMap<String, String> {
    parse_annotations_kind(path, true)
}

/// AUDIT-108: giải mã thực thể XML của CLDR — trước đây `&quot;chúc mừng&quot;` hiện nguyên văn ở
/// dòng chú thích Bảng Emoji và lọt vào chuỗi tìm kiếm (`quotchuc`). `&amp;` giải cuối cùng.
fn xml_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn parse_annotations_kind(path: &Path, tts: bool) -> BTreeMap<String, String> {
    let xml = fs::read_to_string(path).unwrap_or_else(|e| panic!("đọc {:?}: {e}", path));
    let mut out = BTreeMap::new();
    let mut rest = xml.as_str();
    while let Some(pos) = rest.find("<annotation cp=\"") {
        rest = &rest[pos + 16..];
        let Some(end_cp) = rest.find('"') else { break };
        let cp = &rest[..end_cp];
        rest = &rest[end_cp + 1..];
        // bỏ qua nếu có type="tts": tìm '>' gần nhất, kiểm tra có type= trước đó
        let Some(gt) = rest.find('>') else { break };
        let head = &rest[..gt];
        rest = &rest[gt + 1..];
        if head.contains("type=\"tts\"") != tts {
            continue;
        }
        let Some(close) = rest.find("</annotation>") else {
            break;
        };
        let text = xml_unescape(&rest[..close]);
        rest = &rest[close + 13..];
        out.insert(xml_unescape(cp), text);
    }
    out
}

/// Alias công khai (giống SHORTCODE_ALIASES ở sản phẩm) — từ khoá alias được thêm vào entry canonical
/// để search theo alias (vd "tim") cũng ra ❤️.
const ALIAS_KW: &[(&str, &str)] = &[
    ("+1", "thumbsup"),
    ("-1", "thumbsdown"),
    ("like", "thumbsup"),
    ("dislike", "thumbsdown"),
    ("tim", "heart"),
    ("love", "heart"),
    ("cuoi", "smile"),
    ("haha", "joy"),
    ("lol", "joy"),
    ("khoc", "cry"),
    ("buon", "cry"),
    ("gian", "angry"),
    ("ngau", "sunglasses"),
    ("cool", "sunglasses"),
    ("lua", "fire"),
    ("hot", "fire"),
    ("sao", "star"),
    ("tada", "party"),
    ("chucmung", "party"),
    ("camon", "pray"),
    ("thanks", "pray"),
    ("ty", "pray"),
    ("votay", "clap"),
    ("cafe", "coffee"),
    ("caphe", "coffee"),
    ("bia", "beer"),
    ("trasua", "boba"),
    ("pho", "ramen"),
    ("vietnam", "vn"),
    ("done", "check"),
    ("yes", "check"),
    ("no", "x"),
    ("warn", "warning"),
    ("idea", "bulb"),
    ("think", "thinking"),
];

/// Emoji không có annotation trong CLDR (cờ quốc gia...) — thêm tay với từ khoá.
const EXTRA: &[(&str, &str, &str, &str)] =
    &[("🇻🇳", "vn", "vietnam co vn quoc ky", "vietnam flag vn")];

/// Shortcode phổ biến giữ nguyên để SHORTCODE_ALIASES công khai không vỡ (tim->heart, lua->fire...).
/// Mọi canonical của SHORTCODE_ALIASES đều phải có ở đây.
const OVERRIDES: &[(&str, &str)] = &[
    ("👍", "thumbsup"),
    ("👎", "thumbsdown"),
    ("❤️", "heart"),
    ("😄", "smile"),
    ("😍", "heart_eyes"),
    ("👌", "ok"),
    ("😂", "joy"),
    ("😢", "cry"),
    ("😠", "angry"),
    ("😎", "sunglasses"),
    ("🔥", "fire"),
    ("⭐", "star"),
    ("🎉", "party"),
    ("🙏", "pray"),
    ("👏", "clap"),
    ("☕", "coffee"),
    ("🍺", "beer"),
    ("🧋", "boba"),
    ("🍜", "ramen"),
    ("🇻🇳", "vn"),
    ("✅", "check"),
    ("❌", "x"),
    ("⚠️", "warning"),
    ("💡", "bulb"),
    ("🤔", "thinking"),
    ("👋", "wave"),
    ("💯", "100"),
    ("😮", "astonished"),
    ("💻", "laptop"),
    ("🚀", "rocket"),
];

/// Slug ASCII của một cụm tiếng Anh: "thumbs up" -> "thumbsup", "water buffalo" -> "waterbuffalo".
fn slug(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("")
}

/// Slug nối bằng `_` cho tên chính thức nhiều từ: "face blowing a kiss" -> "face_blowing_a_kiss"
/// (kiểu GitHub/Slack — dễ đọc hơn "faceblowingakiss").
fn slug_underscore(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
}

/// Cắt slug `a_b_c` theo ranh giới `_` để dài tối đa `max` byte (từ đầu dài hơn `max` ⇒ cắt cứng).
fn fit_words(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut out = String::new();
    for w in s.split('_') {
        let extra = if out.is_empty() { w.len() } else { w.len() + 1 };
        if out.len() + extra > max {
            break;
        }
        if !out.is_empty() {
            out.push('_');
        }
        out.push_str(w);
    }
    if out.is_empty() {
        s.chars().take(max).collect()
    } else {
        out
    }
}

/// Slug của cụm tiếng Anh đầu tiên có chữ cái trong danh sách từ khoá CLDR.
fn first_keyword_slug(en_text: &str) -> String {
    let first = en_text
        .split('|')
        .map(|p| p.trim())
        .find(|p| p.chars().any(|c| c.is_ascii_alphabetic()))
        .unwrap_or("emoji");
    slug(first)
}

/// slug từ cụm tiếng Anh đầu tiên có chữ cái: "thumbs up" -> "thumbsup".
/// QA-108: từ khoá đầu đã có chủ ⇒ dùng tên chính thức `tts` ("giraffe") thay vì đánh số
/// (`animal101` — người dùng không đoán được, thấy trong bảng gợi ý `:`).
fn shortcode(
    glyph: &str,
    en_text: &str,
    tts: Option<&str>,
    used: &mut std::collections::HashSet<String>,
) -> String {
    if let Some((_, sc)) = OVERRIDES.iter().find(|(g, _)| *g == glyph) {
        return sc.to_string(); // đã reserve sẵn trong `used`
    }
    let first_slug = first_keyword_slug(en_text);
    // QA-108: chỉ khi từ khoá đầu ĐÃ có chủ (trước đây ⇒ `animal101`) mới dùng tên chính thức;
    // shortcode cũ không đánh số giữ nguyên để không phá thói quen `:angel:`, `:confused:`.
    if used.contains(&first_slug) {
        // C ABI `IME_EPK_TEXT_MAX` = 32 byte (kể cả NUL) ⇒ tối đa 31: cắt theo ranh giới từ.
        let tts_slug = tts
            .map(|n| fit_words(&slug_underscore(n), 31))
            .unwrap_or_default();
        if !tts_slug.is_empty()
            && tts_slug.chars().any(|c| c.is_ascii_alphabetic())
            && !used.contains(&tts_slug)
        {
            used.insert(tts_slug.clone());
            return tts_slug;
        }
    }
    let base = if first_slug.is_empty() {
        "emoji".to_string()
    } else {
        first_slug
    };
    let mut sc = base.clone();
    let mut n = 2;
    while used.contains(&sc) {
        sc = format!("{base}{n}");
        n += 1;
    }
    used.insert(sc.clone());
    sc
}

/// Trần chuỗi tìm kiếm `hay` (byte) — đủ cho mọi từ khoá VI + EN sau khi bỏ trùng.
const HAY_MAX: usize = 400;

/// E156: chuỗi tìm kiếm fold không dấu, từ duy nhất theo thứ tự xuất hiện, cắt ở ranh giới từ.
fn search_hay(parts: &[&str]) -> String {
    let mut out = String::new();
    let mut seen = std::collections::HashSet::new();
    for part in parts {
        // Dấu câu (ngoặc kép cong “ ”, ngoặc, chấm phẩy) ⇒ khoảng trắng: chỉ mục khớp ĐÚNG từ
        // (`chuc`) không bỏ sót mục có từ dính dấu (`“chuc`, ㊗). Giữ `_` `-` `+` của shortcode/alias.
        let clean: String = fold(part)
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || matches!(c, '_' | '-' | '+') {
                    c
                } else {
                    ' '
                }
            })
            .collect();
        for w in clean.split_whitespace() {
            if !seen.insert(w.to_string()) {
                continue;
            }
            let extra = if out.is_empty() { w.len() } else { w.len() + 1 };
            if out.len() + extra > HAY_MAX {
                return out;
            }
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(w);
        }
    }
    out
}

/// QA-107 #3: cụm VI để hiển thị — thường hoá, bỏ trùng, bỏ cụm nằm trọn (theo từ) trong cụm
/// khác, nối ", ".
fn vi_display_phrases(vi_text: &str) -> String {
    let mut phrases: Vec<String> = Vec::new();
    for p in vi_text.split('|').map(|p| p.trim().to_lowercase()) {
        if !p.is_empty() && !phrases.contains(&p) {
            phrases.push(p);
        }
    }
    let inside =
        |small: &str, big: &str| small != big && format!(" {big} ").contains(&format!(" {small} "));
    phrases
        .iter()
        .filter(|p| !phrases.iter().any(|q| inside(p, q)))
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}

/// Sinh nội dung CATALOG mới (phần giữa file emoji_catalog.rs).
/// Đọc SHORTCODE_ALIASES từ file đích hiện tại: [(alias, canonical)].
fn read_aliases_from_target(root: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Ok(cur) = fs::read_to_string(root.join("core/src/post/emoji_catalog.rs")) else {
        return out;
    };
    let Some(pos) = cur.find("static SHORTCODE_ALIASES") else {
        return out;
    };
    for cap in cur[pos..].split("(\"").skip(1) {
        let Some(end) = cap.find("\")") else { break };
        let Some((a, c)) = cap[..end].split_once("\", \"") else {
            continue;
        };
        out.push((a.trim().to_string(), c.trim().to_string()));
    }
    out
}

fn gen_catalog(
    vi: &BTreeMap<String, String>,
    en: &BTreeMap<String, String>,
    en_tts: &BTreeMap<String, String>,
    file_aliases: &[(String, String)],
) -> String {
    let mut used = std::collections::HashSet::new();
    // reserve trước các shortcode override để glyph khác không sinh ra trùng
    for (_g, sc) in OVERRIDES {
        used.insert(sc.to_string());
    }
    let mut rows: Vec<(String, String, u8, String, String, String)> = Vec::new();
    // union glyph của en + vi; fallback bỏ VS16 (❤️ -> ❤ có annotation)
    let lookup = |map: &BTreeMap<String, String>, cp: &str| -> Option<String> {
        if let Some(t) = map.get(cp) {
            return Some(t.clone());
        }
        let stripped = cp.replace('\u{FE0F}', "");
        map.get(&stripped).cloned()
    };
    let mut glyphs: Vec<String> = en.keys().chain(vi.keys()).cloned().collect();
    // chuẩn hoá: glyph cơ bản (❤, ☠...) thêm luôn bản có VS16 (❤️) để khớp glyph phổ biến
    let bases: Vec<String> = glyphs.clone();
    for g in bases {
        let with_vs = format!("{g}\u{FE0F}");
        // chỉ thêm bản có VS16 cho glyph phổ biến (OVERRIDES/EXTRA) để không tràn ngân sách
        if !g.contains('\u{FE0F}')
            && is_emoji_glyph(&g)
            && (OVERRIDES.iter().any(|(o, _)| *o == with_vs)
                || EXTRA.iter().any(|(o, _, _, _)| *o == with_vs))
        {
            glyphs.push(with_vs);
        }
    }
    for (g, _, _, _) in EXTRA {
        glyphs.push(g.to_string());
    }
    glyphs.sort();
    glyphs.dedup();
    // duyệt theo thứ tự alphabet của en text để shortcode phổ biến nhận trước
    let mut items: Vec<(String, String)> = glyphs
        .into_iter()
        .map(|cp| {
            let en_text = lookup(en, &cp).unwrap_or_default();
            (cp, en_text)
        })
        .collect();
    items.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    for (cp, en_text) in items {
        if !is_emoji_glyph(&cp) {
            continue;
        }
        // Bỏ sequence phức tạp (ZWJ: 👨‍🚀...) trừ glyph phổ biến — giảm kích thước về ngân sách 300 KB
        let is_override =
            OVERRIDES.iter().any(|(g, _)| *g == cp) || EXTRA.iter().any(|(g, _, _, _)| *g == cp);
        if cp.contains('\u{200D}') && !is_override {
            continue;
        }
        let vi_text = lookup(vi, &cp).unwrap_or_default();
        let has_override =
            OVERRIDES.iter().any(|(g, _)| *g == cp) || EXTRA.iter().any(|(g, _, _, _)| *g == cp);
        // EXTRA (cờ VN...): không có annotation CLDR — lấy text từ EXTRA
        let (en_text, vi_text) =
            if let Some((_, _, vi_x, en_x)) = EXTRA.iter().find(|(g, _, _, _)| *g == cp) {
                (en_x.to_string(), vi_x.to_string())
            } else {
                (en_text, vi_text)
            };
        // từ khoá: các cụm cách nhau bằng '|', fold không dấu, ghép cách nhau bằng dấu cách
        let kw = |text: &str| -> String {
            text.split('|')
                .map(|p| fold(p.trim()))
                .filter(|p| !p.is_empty())
                .take(3)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let en_kw = kw(&en_text);
        // AUDIT-108 (QA-107 #3): `vi` CHỈ để hiển thị — các cụm cách nhau ", ", bỏ cụm đã nằm trọn
        // trong cụm khác ("cười" ⊂ "cười chảy nước mắt") ⇒ hết "cười cười …"; không chép bản không dấu
        // (tìm kiếm dùng `hay`).
        let vi_kw = vi_display_phrases(&vi_text);
        if en_kw.is_empty() && vi_kw.is_empty() && !has_override {
            continue;
        }
        let tts = lookup(en_tts, &cp);
        let sc = shortcode(&cp, &en_text, tts.as_deref(), &mut used);
        // `hay`: chuỗi fold gộp để tìm kiếm (bench ≤ 50 µs). E156: trước cắt cứng 50 byte ⇒ từ
        // khoá tiếng Việt (đứng cuối) bị mất, shortcode dài (0.2.107) càng đẩy ra ngoài. Nay: MỌI từ
        // khoá VI bỏ dấu, bỏ từ trùng, trần `HAY_MAX` theo ranh giới từ.
        let hay = search_hay(&[&sc, &en_kw, &vi_text.replace('|', " ")]);
        // `en` CHỈ để hiển thị: tên chuẩn CLDR ("face with tears of joy") thay vì 3 từ khoá đầu theo vần
        // ("crying face feels" — vô nghĩa ở dòng chú thích Bảng Emoji); không có tên ⇒ từ khoá như cũ.
        let en_disp = tts
            .as_deref()
            .map(|n| xml_unescape(n.trim()).to_lowercase())
            .filter(|n| !n.is_empty())
            .unwrap_or(en_kw);
        rows.push((cp.clone(), sc, category_of(&cp), vi_kw, en_disp, hay));
    }
    // sort theo shortcode để lookup_shortcode có thể binary search (giữ ổn định)
    rows.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    // thêm từ khoá alias vào entry canonical (search "tim" phải ra ❤️)
    for (alias, canonical) in ALIAS_KW {
        if let Some(row) = rows.iter_mut().find(|r| r.1 == *canonical) {
            // E156: alias để TÌM (`hay`), không chèn vào chữ hiển thị `vi`.
            let a = fold(alias);
            if !a.is_empty() && !row.5.split(' ').any(|w| w == a) {
                row.5 = format!("{} {}", row.5, a);
            }
        }
    }
    // Mọi canonical trong SHORTCODE_ALIASES của file đích phải tồn tại trong CATALOG —
    // assert thay vì tự gán (tránh gán nhầm glyph như rocket -> 👨‍🚀).
    for (_a, canonical) in file_aliases {
        assert!(
            rows.iter().any(|r| r.1 == *canonical),
            "alias canonical `{canonical}` không có trong CATALOG — thêm vào OVERRIDES với đúng glyph"
        );
    }
    let mut out = String::new();
    out.push_str("pub static CATALOG: &[EmojiEntry] = &[\n");
    for (glyph, sc, cat, vi, en, hay) in &rows {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        out.push_str(&format!(
            "    em!(\"{}\", \"{}\", {cat}, \"{}\", \"{}\", \"{}\"),\n",
            esc(glyph),
            esc(sc),
            esc(vi),
            esc(en),
            esc(hay)
        ));
    }
    out.push_str("];\n");
    out
}

/// Đọc `data/emoji/emoticons.tsv` (emoticon<TAB>shortcode1,shortcode2,...), validate mọi
/// shortcode có trong CATALOG vừa sinh, sinh khối EMOTICONS (sắp độ dài giảm dần).
fn gen_emoticons(root: &Path, catalog_src: &str) -> String {
    let tsv = root.join("data/emoji/emoticons.tsv");
    let content = fs::read_to_string(&tsv).unwrap_or_else(|e| panic!("đọc {:?}: {e}", tsv));
    let mut rows: Vec<(String, Vec<String>)> = Vec::new();
    for line in content.lines() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (emo, scs) = line
            .split_once("	")
            .unwrap_or_else(|| panic!("dòng TSV sai: {line:?}"));
        let emo = emo.trim();
        if emo.len() < 2 {
            panic!("emoticon quá ngắn: {emo:?}");
        }
        let scs: Vec<String> = scs
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect();
        assert!(!scs.is_empty(), "emoticon {emo:?} không có shortcode");
        let mut glyphs: Vec<String> = Vec::new();
        // CATALOG dùng macro em!("glyph", "shortcode", ...) — build map shortcode -> glyph
        let mut sc2glyph: Vec<(String, String)> = Vec::new();
        let mut rest = catalog_src;
        while let Some(p) = rest.find("em!(\"") {
            let after = &rest[p + 5..]; // bắt đầu bằng glyph (đã mở ngoặc kép)
            let gend = after.find('"').expect("glyph không đóng");
            let glyph = &after[..gend];
            let mut tail = after[gend + 1..].trim_start(); // `, "shortcode", ...`
            tail = tail.strip_prefix(',').unwrap_or(tail).trim_start();
            tail = tail.strip_prefix('"').expect("mở shortcode");
            let send = tail.find('"').expect("đóng shortcode");
            let sc = &tail[..send];
            sc2glyph.push((sc.to_string(), glyph.to_string()));
            rest = &tail[send + 1..];
        }
        for sc in &scs {
            // QA-108: chấp nhận cả glyph (không đổi khi shortcode được đặt lại tên)
            if let Some((_, glyph)) = sc2glyph.iter().find(|(x, g)| x == sc || g == sc) {
                glyphs.push(glyph.clone());
            } else {
                panic!("shortcode `{sc}` (emoticon {emo:?}) không có trong CATALOG");
            }
        }
        rows.push((emo.to_string(), glyphs));
    }
    // độ dài giảm dần để lookup khớp chuỗi dài trước
    rows.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(&b.0)));
    // Dạng rustfmt (không dấu phẩy thừa trước `)`): `cargo fmt` không sửa tệp sinh ⇒ `--check` không lệch.
    let mut out = String::from("pub static EMOTICONS: &[(&str, &[&str])] = &[");
    for (emo, glyphs) in &rows {
        let lits: Vec<String> = glyphs.iter().map(|g| format!("\"{g}\"")).collect();
        out.push_str(&format!(
            "
    (\"{emo}\", &[{}]),",
            lits.join(", ")
        ));
    }
    out.push_str("\n];\n");
    // EMOJI-2 perf gate: tap ky tu KET THUC cua moi emoticon — hot path chi can 1 phep
    // `contains` tren ky tu cuoi `recent` truoc khi duyet so khop suffix.
    let mut ends: Vec<char> = rows.iter().filter_map(|(e, _)| e.chars().last()).collect();
    ends.sort();
    ends.dedup();
    let ends_lit: Vec<String> = ends.iter().map(|c| format!("'{c}'")).collect();
    out.push_str(&format!(
        "/// EMOJI-2: cac ky tu co the la ky tu CUOI cua mot emoticon (perf gate cho hot path).\npub static EMOTICON_END_CHARS: &[char] = &[{}];\n",
        ends_lit.join(", ")
    ));
    // Dạng rustfmt: đối số dài hơn `fn_call_width` (60) thì xuống dòng — `cargo fmt` không sửa tệp sinh.
    let pats = ends_lit.join(" | ");
    let call = if format!("c, {pats}").len() > 60 {
        format!("matches!(\n        c,\n        {pats}\n    )")
    } else {
        format!("matches!(c, {pats})")
    };
    out.push_str(&format!(
        "/// EMOJI-2: gate O(1) cho hot path — `matches!` biên dịch thành jump-table.\npub const fn is_emoticon_end_char(c: char) -> bool {{\n    {call}\n}}\n"
    ));
    out
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let vi = parse_annotations(&root.join("data/emoji/cldr-vi.xml"));
    let en = parse_annotations(&root.join("data/emoji/cldr-en.xml"));
    let en_tts = parse_tts(&root.join("data/emoji/cldr-en.xml"));
    eprintln!("CLDR: {} annotation en, {} vi", en.len(), vi.len());
    let file_aliases = read_aliases_from_target(&root);
    let catalog = gen_catalog(&vi, &en, &en_tts, &file_aliases);

    let target = root.join("core/src/post/emoji_catalog.rs");
    let cur = fs::read_to_string(&target).unwrap_or_else(|e| panic!("đọc {:?}: {e}", target));
    let marker = cur
        .find("pub static CATALOG: &[EmojiEntry] = &[")
        .expect("không thấy CATALOG");
    // cắt hết khối comment /// ngay trước CATALOG (tránh lặp header mỗi lần gen)
    let head = cur[..marker].trim_end();
    let mut cut = head.len();
    loop {
        let nl = head[..cut].rfind('\n').map(|i| i + 1).unwrap_or(0);
        if head[nl..cut].trim_start().starts_with("///") && nl < cut {
            cut = nl;
        } else {
            break;
        }
    }
    let start = cut;
    let end_marker = "\n];\n";
    let end = cur[start..]
        .find(end_marker)
        .expect("không thấy hết CATALOG")
        + start
        + end_marker.len();
    let new_file = format!(
        "{}
{}
{}",
        cur[..start].trim_end(),
        catalog.trim_end(),
        &cur[end..]
    );

    // Ngân sách kích thước: phần CATALOG mới không quá 300 KB.
    const MAX_CATALOG_BYTES: usize = 300 * 1024;
    assert!(
        catalog.len() <= MAX_CATALOG_BYTES,
        "CATALOG {} byte > ngân sách {} byte",
        catalog.len(),
        MAX_CATALOG_BYTES
    );

    // EMOJI-2: sinh bảng EMOTICONS từ data/emoji/emoticons.tsv
    let emoticons = gen_emoticons(&root, &catalog);
    let mut new_file = new_file;
    let emo_marker = "pub static EMOTICONS: &[(&str, &[&str])] = &[";
    if let Some(mi) = new_file.find(emo_marker) {
        // cắt từ đầu EMOTICONS tới hết khối: nếu đã có EMOTICON_END_CHARS thì tới dấu `;`
        // của nó, còn không thì tới hết `];` của EMOTICONS.
        let ei = match new_file[mi..].find("pub static EMOTICON_END_CHARS") {
            Some(off) => {
                let p = mi + off;
                let mut e = p
                    + new_file[p..]
                        .find(';')
                        .expect("không thấy hết EMOTICON_END_CHARS")
                    + 1;
                // khối mới có thêm const fn is_emoticon_end_char — cắt tới ';' thứ 2
                if let Some(off) = new_file[e..].find("pub const fn is_emoticon_end_char") {
                    e += off
                        + new_file[e + off..]
                            .find('}')
                            .expect("không thấy hết is_emoticon_end_char")
                        + 1;
                }
                // bỏ các newline thừa sau khối để gen idempotent (block mới đã kết thúc bằng \n)
                while new_file[e..].starts_with('\n') {
                    e += 1;
                }
                e
            }
            None => {
                let end_m = "\n];\n";
                mi + new_file[mi..]
                    .find(end_m)
                    .expect("không thấy hết EMOTICONS")
                    + end_m.len()
            }
        };
        new_file = format!("{}{}{}", &new_file[..mi], emoticons, &new_file[ei..]);
    }

    if std::env::args().any(|a| a == "--check") {
        if new_file == cur {
            println!("gen-emoji: emoji_catalog.rs đã khớp nguồn CLDR");
            return;
        }
        eprintln!("gen-emoji: LỆCH — chạy `cargo run -p xtask --bin gen-emoji` để sinh lại");
        std::process::exit(1);
    }
    fs::write(&target, &new_file).unwrap_or_else(|e| panic!("ghi {:?}: {e}", target));
    println!(
        "gen-emoji: đã sinh {} ({} byte CATALOG)",
        target.display(),
        catalog.len()
    );
}
