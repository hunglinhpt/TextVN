// SPDX-License-Identifier: GPL-3.0-or-later
//! E250: hiện nguyên văn từ tiếng Anh lúc đang gõ không được đụng tới tiếng Việt. Gõ mọi âm tiết trong
//! `data/vn_syllables.txt`, dấu thanh gõ ngay sau nguyên âm và gõ cuối từ; sau từng phím, chữ hiện ra phải y như khi tắt
//! "Khôi phục từ tiếng Anh".

use textvn_core::{Action, Engine, EngineOptions, KeyEvent, Method};

const VOWELS: [(&str, &str); 12] = [
    ("aàáảãạ", "a"),
    ("ăằắẳẵặ", "aw"),
    ("âầấẩẫậ", "aa"),
    ("eèéẻẽẹ", "e"),
    ("êềếểễệ", "ee"),
    ("iìíỉĩị", "i"),
    ("oòóỏõọ", "o"),
    ("ôồốổỗộ", "oo"),
    ("ơờớởỡợ", "ow"),
    ("uùúủũụ", "u"),
    ("ưừứửữự", "uw"),
    ("yỳýỷỹỵ", "y"),
];
const TONE_KEYS: [char; 6] = ['\0', 'f', 's', 'r', 'x', 'j'];

fn telex(word: &str, tone_early: bool) -> String {
    let (mut out, mut tone) = (String::new(), None);
    for c in word.chars() {
        let vowel = VOWELS
            .iter()
            .find_map(|(set, keys)| set.chars().position(|v| v == c).map(|t| (keys, t)));
        match vowel {
            Some((keys, t)) => {
                out.push_str(keys);
                if t > 0 && tone_early {
                    out.push(TONE_KEYS[t]);
                } else if t > 0 {
                    tone = Some(TONE_KEYS[t]);
                }
            }
            None if c == 'đ' => out.push_str("dd"),
            None => out.push(c),
        }
    }
    out.extend(tone);
    out
}

/// Chữ hiện ra sau từng phím.
fn shown(keys: &str, restore: bool) -> Vec<String> {
    let mut e = Engine::new(EngineOptions {
        method: Method::Telex,
        auto_restore_english: restore,
        auto_capitalize: false,
        ..Default::default()
    });
    let mut doc: Vec<char> = Vec::new();
    keys.chars()
        .map(|c| {
            match e.key(&KeyEvent::char_down(c)).action {
                Action::Pass => doc.push(c),
                Action::Commit { insert } => doc.extend(insert),
                Action::Replace {
                    delete_count,
                    insert,
                }
                | Action::Restore {
                    delete_count,
                    insert,
                } => {
                    doc.truncate(doc.len() - usize::from(delete_count));
                    doc.extend(insert);
                }
            }
            doc.iter().collect()
        })
        .collect()
}

#[test]
fn e250_moi_am_tiet_tieng_viet_hien_nhu_cu_o_tung_phim() {
    let data = include_str!("../../data/vn_syllables.txt");
    let mut wrong = Vec::new();
    for word in data
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .filter(|w| !w.starts_with('#'))
    {
        for tone_early in [false, true] {
            let keys = telex(word, tone_early);
            if shown(&keys, true) != shown(&keys, false) {
                wrong.push(format!("{word} ({keys})"));
            }
        }
    }
    // `buys` là từ tiếng Anh thật, `búy` không phải phần đầu của âm tiết nào (dấu đúng nằm ở `ý`): gõ tiếp `t` là ra `buýt`.
    assert_eq!(wrong, ["buýt (buyst)"]);
}

/// Âm của bài trên: bản có dấu không dẫn tới âm tiết nào thì mới hiện nguyên văn.
#[test]
fn e250_tieng_anh_khong_the_la_tieng_viet_hien_nguyen_van() {
    for word in [
        "sort", "text", "customer", "world", "google", "using", "during", "person", "desk",
    ] {
        assert_eq!(shown(word, true).last().map(String::as_str), Some(word));
        assert_ne!(shown(word, false).last().map(String::as_str), Some(word));
    }
}
