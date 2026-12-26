// SPDX-License-Identifier: GPL-3.0-or-later
//! E40 — số liệu corpora trong `docs/quality.md` (VI và EN) phải khớp số dòng thật của `data/`.
//! Trước đây tổng `41.313` đứng cạnh các thành phần cộng ra 37.967 và README ghi "từ điển
//! 3000 từ" trong khi file có 3.346 dòng.

use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn count(file: &str) -> usize {
    std::fs::read_to_string(root().join("data").join(file))
        .unwrap_or_else(|e| panic!("{file}: {e}"))
        .lines()
        .filter(|l| {
            let t = l.trim();
            !t.is_empty() && !t.starts_with('#')
        })
        .count()
}

fn dot(n: usize) -> String {
    group(n, '.')
}

fn comma(n: usize) -> String {
    group(n, ',')
}

fn group(n: usize, sep: char) -> String {
    // Không dùng `%`/`is_multiple_of`: clippy mới đòi cái sau, rustc Debian trixie chưa có (R2-120h).
    let mut out: Vec<char> = Vec::new();
    let mut run = 0;
    for c in n.to_string().chars().rev() {
        if run == 3 {
            out.push(sep);
            run = 0;
        }
        out.push(c);
        run += 1;
    }
    out.iter().rev().collect()
}

#[test]
fn quality_doc_corpora_numbers_match_data_files() {
    let doc = std::fs::read_to_string(root().join("docs/quality.md")).unwrap();
    let parts = [
        count("vn_syllables.txt"),
        count("vn_compounds.txt"),
        count("en_freq3000.txt"),
        count("en_words10k.txt"),
        count("en_compounds.txt"),
        count("vn_phrases.tsv"),
        count("en_phrases.tsv"),
        // Vòng 59: bảng câu văn phòng EN (10k+) — bắt buộc khớp số trong tài liệu.
        count("en_office_phrases.tsv"),
    ];
    let total: usize = parts.iter().sum();
    assert!(
        doc.contains(&format!("{} mục", dot(total))),
        "docs/quality.md (VI) phải ghi tổng {} mục",
        dot(total)
    );
    assert!(
        doc.contains(&format!("{}-entry", comma(total))),
        "docs/quality.md (EN) phải ghi tổng {}-entry",
        comma(total)
    );
    for n in parts {
        assert!(
            doc.contains(&dot(n)),
            "docs/quality.md (VI) thiếu số {}",
            dot(n)
        );
        assert!(
            doc.contains(&comma(n)),
            "docs/quality.md (EN) thiếu số {}",
            comma(n)
        );
    }
    let phrases = parts[5] + parts[6] + parts[7];
    assert!(
        doc.contains(&format!("{} cặp", dot(phrases))),
        "tổng cặp câu (VI)"
    );
    assert!(
        doc.contains(&format!("{} context→phrase pairs", comma(phrases))),
        "tổng cặp câu (EN)"
    );
}

#[test]
fn readme_has_no_stale_dictionary_claims() {
    let readme = std::fs::read_to_string(root().join("README.md")).unwrap();
    // Phần "Lịch sử phiên bản" ghi số của từng bản đã phát hành — chỉ kiểm phần mô tả hiện tại.
    let current: String = readme
        .lines()
        .filter(|l| !l.starts_with("| [0.2."))
        .collect::<Vec<_>>()
        .join("\n");
    for stale in [
        "từ điển 3000 từ",
        "Từ điển EN 3000 từ",
        "3000 từ tần suất",
        "3000 most frequent",
        "3000-word English",
        "3000 frequency words",
        "tiếng Anh luôn bật",
        "English always on",
        "21% savings",
        "~21%",
    ] {
        assert!(
            !current.contains(stale),
            "README còn câu lỗi thời: `{stale}`"
        );
    }
}

/// README ghi "hơn 10.000 câu và cụm từ": đếm câu khác nhau, bỏ câu chỉ là phần đầu của câu dài hơn
/// (dữ liệu cắt mỗi câu ở nhiều chỗ, đếm số dòng sẽ ra gấp ba).
#[test]
fn readme_hon_10_000_cau() {
    let mut all = std::collections::BTreeSet::new();
    for file in ["vn_phrases.tsv", "en_phrases.tsv", "en_office_phrases.tsv"] {
        let text = std::fs::read_to_string(root().join("data").join(file)).unwrap();
        for l in text
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        {
            let mut cols = l.split('\t');
            let (a, b) = (cols.next().unwrap(), cols.next().unwrap());
            all.insert(format!("{} {}", a.trim(), b.trim()).to_lowercase());
        }
    }
    let list: Vec<_> = all.iter().collect();
    let full = list
        .iter()
        .enumerate()
        .filter(|(i, s)| {
            list.get(i + 1)
                .is_none_or(|n| !n.starts_with(&format!("{s} ")))
        })
        .count();
    let readme = std::fs::read_to_string(root().join("README.md")).unwrap();
    assert!(readme.contains("hơn 10.000 câu và cụm từ"));
    assert!(readme.contains("more than 10,000 sentences and phrases"));
    // Mô tả trên Microsoft Store dùng cùng con số.
    for (lang, want) in [
        ("vi", "hơn 10.000 câu và cụm từ"),
        ("en", "More than 10,000"),
    ] {
        let path = root().join(format!("store/listing/description.{lang}.txt"));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(want), "{}: thiếu \"{want}\"", path.display());
    }
    assert!(full > 10_000, "chỉ còn {full} câu khác nhau");
}
