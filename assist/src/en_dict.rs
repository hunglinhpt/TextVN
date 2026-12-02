// SPDX-License-Identifier: GPL-3.0-or-later
//! SPELL-FB-1 — Tu dien EN du phong **0 phu thuoc, 0% bao dong gia (FP)**
//! dung khi may khong co provider OS (`WinSpell`/`NSSpellChecker`/`Enchant`) va
//! khong co tu dien trinh duyet (`.bdic`/`.dic`).
//!
//! # Nguyen tac thiet ke
//!
//! Danh sach dong cac tu tieng Anh sai chinh ta pho bien nhat ma **khong** trung
//! tu hop le US/UK, **khong** trung `en_freq3000`, va **khong** trung am tiet
//! Viet khong dau (`is_vietnamese_ascii_word`):
//! - `contains(word)` chi tra `false` khi `word` nam trong bang sai nay →
//!   **0% bao dong gia** tren ten rieng, thuat ngu ky thuat (`kubernetes`,
//!   `serde`, `mmap`, `tokio`) hay tu hiem.
//! - `suggest(word, limit)` tra dung tu dung tuong ung (khoang cach
//!   Damerau-Levenshtein 1..=2 nen qua gate `en_spelling` an toan).
//! - `cheap_suggest()` = `true` (tra binary search O(log n) trong bo nho).

use crate::dict::Dictionary;
use std::sync::OnceLock;

/// Bang cap `(tu_sai_lowercase, tu_dung)` sap xep tang dan theo khoa.
///
/// Moi khoa deu: thuan ASCII thuong, do dai >= 4 (khop `en_spelling`), khong
/// trung tu hop le US/UK, khong trung `en_freq3000`, khong trung
/// `vn_ascii_syllables`, va co khoang cach Damerau-Levenshtein 1..=2 toi `tu_dung`.
const COMMON_EN_MISSPELLINGS: &[(&str, &str)] = &[
    ("absense", "absence"),
    ("acceptible", "acceptable"),
    ("accidentaly", "accidentally"),
    ("accomodate", "accommodate"),
    ("acheive", "achieve"),
    ("achievment", "achievement"),
    ("acknowlege", "acknowledge"),
    ("acquaintence", "acquaintance"),
    ("adress", "address"),
    ("alot", "a lot"),
    ("amature", "amateur"),
    ("anniversery", "anniversary"),
    ("aparent", "apparent"),
    ("apparant", "apparent"),
    ("apreciate", "appreciate"),
    ("aquire", "acquire"),
    ("arguement", "argument"),
    ("athiest", "atheist"),
    ("availible", "available"),
    ("awfull", "awful"),
    ("basicly", "basically"),
    ("becuase", "because"),
    ("begining", "beginning"),
    ("beleive", "believe"),
    ("bellweather", "bellwether"),
    ("benefical", "beneficial"),
    ("buisness", "business"),
    ("bussiness", "business"),
    ("calender", "calendar"),
    ("camoflage", "camouflage"),
    ("carribean", "caribbean"),
    ("catagory", "category"),
    ("cemetary", "cemetery"),
    ("changable", "changeable"),
    ("cheif", "chief"),
    ("collegue", "colleague"),
    ("comming", "coming"),
    ("commitee", "committee"),
    ("committment", "commitment"),
    ("comparision", "comparison"),
    ("compatability", "compatibility"),
    ("competant", "competent"),
    ("completly", "completely"),
    ("conceed", "concede"),
    ("concious", "conscious"),
    ("congradulate", "congratulate"),
    ("consistant", "consistent"),
    ("controll", "control"),
    ("critisize", "criticize"),
    ("curiousity", "curiosity"),
    ("decieve", "deceive"),
    ("definate", "definite"),
    ("definately", "definitely"),
    ("desparate", "desperate"),
    ("developement", "development"),
    ("diffrence", "difference"),
    ("dilema", "dilemma"),
    ("disapear", "disappear"),
    ("disapoint", "disappoint"),
    ("disasterous", "disastrous"),
    ("disipline", "discipline"),
    ("documentry", "documentary"),
    ("drunkeness", "drunkenness"),
    ("dumbell", "dumbbell"),
    ("ecstacy", "ecstasy"),
    ("efort", "effort"),
    ("eligable", "eligible"),
    ("embarass", "embarrass"),
    ("enviroment", "environment"),
    ("equiped", "equipped"),
    ("equiptment", "equipment"),
    ("exagerate", "exaggerate"),
    ("excellant", "excellent"),
    ("existance", "existence"),
    ("experiance", "experience"),
    ("explaination", "explanation"),
    ("extreem", "extreme"),
    ("familar", "familiar"),
    ("finaly", "finally"),
    ("flourescent", "fluorescent"),
    ("foriegn", "foreign"),
    ("forseeable", "foreseeable"),
    ("fourty", "forty"),
    ("freind", "friend"),
    ("futher", "further"),
    ("gaurd", "guard"),
    ("generaly", "generally"),
    ("goverment", "government"),
    ("grammer", "grammar"),
    ("gratefull", "grateful"),
    ("greatful", "grateful"),
    ("guage", "gauge"),
    ("happend", "happened"),
    ("harrass", "harass"),
    ("heigth", "height"),
    ("heros", "heroes"),
    ("humerous", "humorous"),
    ("hygene", "hygiene"),
    ("hypocrasy", "hypocrisy"),
    ("ignorence", "ignorance"),
    ("immediatly", "immediately"),
    ("incidently", "incidentally"),
    ("independant", "independent"),
    ("indispensible", "indispensable"),
    ("innoculate", "inoculate"),
    ("inteligence", "intelligence"),
    ("interupt", "interrupt"),
    ("intresting", "interesting"),
    ("irresistable", "irresistible"),
    ("knowlege", "knowledge"),
    ("labratory", "laboratory"),
    ("lenght", "length"),
    ("liason", "liaison"),
    ("libary", "library"),
    ("lisence", "license"),
    ("littel", "little"),
    ("maintainance", "maintenance"),
    ("maintenence", "maintenance"),
    ("managment", "management"),
    ("manuever", "maneuver"),
    ("medeval", "medieval"),
    ("millenium", "millennium"),
    ("miniscule", "minuscule"),
    ("mispell", "misspell"),
    ("momento", "memento"),
    ("neccessary", "necessary"),
    ("noticable", "noticeable"),
    ("occassion", "occasion"),
    ("occured", "occurred"),
    ("occurence", "occurrence"),
    ("occurrance", "occurrence"),
    ("oficial", "official"),
    ("omision", "omission"),
    ("origional", "original"),
    ("outragous", "outrageous"),
    ("parrallel", "parallel"),
    ("particulary", "particularly"),
    ("passtime", "pastime"),
    ("peice", "piece"),
    ("percieve", "perceive"),
    ("performence", "performance"),
    ("permanant", "permanent"),
    ("persistant", "persistent"),
    ("personel", "personnel"),
    ("posession", "possession"),
    ("possiblity", "possibility"),
    ("potatoe", "potato"),
    ("preceed", "precede"),
    ("prefered", "preferred"),
    ("presance", "presence"),
    ("priviledge", "privilege"),
    ("probaly", "probably"),
    ("profesional", "professional"),
    ("promiss", "promise"),
    ("pronounciation", "pronunciation"),
    ("publically", "publicly"),
    ("realy", "really"),
    ("recieve", "receive"),
    ("recieved", "received"),
    ("recieving", "receiving"),
    ("recomend", "recommend"),
    ("recomended", "recommended"),
    ("referance", "reference"),
    ("refered", "referred"),
    ("relevent", "relevant"),
    ("religous", "religious"),
    ("rember", "remember"),
    ("repetion", "repetition"),
    ("resistence", "resistance"),
    ("responsability", "responsibility"),
    ("restaraunt", "restaurant"),
    ("rythm", "rhythm"),
    ("sargent", "sergeant"),
    ("scedule", "schedule"),
    ("seige", "siege"),
    ("sence", "sense"),
    ("sentance", "sentence"),
    ("seperate", "separate"),
    ("seperated", "separated"),
    ("seperately", "separately"),
    ("similiar", "similar"),
    ("sincerly", "sincerely"),
    ("speach", "speech"),
    ("strenght", "strength"),
    ("succesful", "successful"),
    ("sucess", "success"),
    ("sucessful", "successful"),
    ("supercede", "supersede"),
    ("suprise", "surprise"),
    ("suprised", "surprised"),
    ("temperture", "temperature"),
    ("tendancy", "tendency"),
    ("thier", "their"),
    ("threshhold", "threshold"),
    ("tommorow", "tomorrow"),
    ("tommorrow", "tomorrow"),
    ("tounge", "tongue"),
    ("truely", "truly"),
    ("unforseen", "unforeseen"),
    ("unfortunatly", "unfortunately"),
    ("untill", "until"),
    ("upcomming", "upcoming"),
    ("usefull", "useful"),
    ("vaccum", "vacuum"),
    ("vegtable", "vegetable"),
    ("vehical", "vehicle"),
    ("visable", "visible"),
    ("wether", "whether"),
    ("wich", "which"),
    ("wierd", "weird"),
    ("writting", "writing"),
];

/// Confidence cho loi spelling tim thay boi [`BuiltInEnDict`].
pub const CONFIDENCE_BUILTIN_EN: u8 = 75;

/// Tu dien tieng Anh du phong tich hop san (0 phu thuoc, 0% FP).
pub struct BuiltInEnDict {
    _private: (),
}

impl BuiltInEnDict {
    /// Instance tinh dung chung toan process.
    pub fn builtin() -> &'static BuiltInEnDict {
        static CELL: OnceLock<BuiltInEnDict> = OnceLock::new();
        CELL.get_or_init(|| BuiltInEnDict { _private: () })
    }

    /// Tra tu dung cho mot loi chinh ta trong bang; `None` neu khong nam trong bang.
    pub fn correction_of(word_lower: &str) -> Option<&'static str> {
        let idx = COMMON_EN_MISSPELLINGS
            .binary_search_by_key(&word_lower, |&(wrong, _)| wrong)
            .ok()?;
        Some(COMMON_EN_MISSPELLINGS[idx].1)
    }

    /// So muc tu sai da biet trong bang (dung cho test/chan doan).
    pub fn entry_count() -> usize {
        COMMON_EN_MISSPELLINGS.len()
    }
}

impl Dictionary for BuiltInEnDict {
    fn contains(&self, word: &str) -> bool {
        Self::correction_of(word).is_none()
    }

    fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
        if limit == 0 {
            return Vec::new();
        }
        Self::correction_of(word)
            .map(|c| vec![c.to_string()])
            .unwrap_or_default()
    }

    fn confidence(&self, _word: &str, _suggestions: &[String]) -> u8 {
        CONFIDENCE_BUILTIN_EN
    }

    fn cheap_suggest(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::language::{en_freq_words, is_vietnamese_ascii_word};
    use crate::{check_with, IssueKind};

    fn damerau_osa(a: &str, b: &str) -> usize {
        let a: Vec<char> = a.chars().collect();
        let b: Vec<char> = b.chars().collect();
        let (n, m) = (a.len(), b.len());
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

    #[test]
    fn bang_du_lieu_dung_bat_bien_sap_xep_va_khong_chong_lan() {
        let freq = en_freq_words();
        assert!(COMMON_EN_MISSPELLINGS.len() >= 180);
        for (idx, &(wrong, right)) in COMMON_EN_MISSPELLINGS.iter().enumerate() {
            assert!(
                wrong.len() >= 4 && wrong.chars().all(|c| c.is_ascii_lowercase()),
                "khoa khong hop le: {wrong}"
            );
            assert_ne!(wrong, right, "cap trung nhau: {wrong}");
            assert!(
                !freq.contains(wrong),
                "khoa {wrong} trung en_freq3000 (khong duoc bao sai tu dung)"
            );
            assert!(
                !is_vietnamese_ascii_word(wrong),
                "khoa {wrong} trung am tiet Viet khong dau"
            );
            let dist = damerau_osa(wrong, right);
            assert!(
                (1..=2).contains(&dist),
                "cap ({wrong}, {right}) co khoang cach {dist} ngoai 1..=2"
            );
            if idx > 0 {
                let prev = COMMON_EN_MISSPELLINGS[idx - 1].0;
                assert!(
                    prev < wrong,
                    "bang khong tang dan nghiem ngat tai {idx}: {prev} >= {wrong}"
                );
            }
        }
    }

    #[test]
    fn qa_pnb_end_to_end_en_spelling_va_khong_bao_dong_gia() {
        let d = BuiltInEnDict::builtin();

        // Duong: bat dung 3 loi EN pho bien trong mot cau.
        let issues = check_with("I will recieve the seperate report tommorrow.", d);
        let spelling: Vec<_> = issues
            .iter()
            .filter(|i| i.kind == IssueKind::Spelling)
            .collect();
        assert_eq!(spelling.len(), 3, "phai bat du 3 loi EN: {issues:?}");
        assert_eq!(spelling[0].suggestions, vec!["receive"]);
        assert_eq!(spelling[1].suggestions, vec!["separate"]);
        assert_eq!(spelling[2].suggestions, vec!["tomorrow"]);
        assert!(!spelling[0].auto_fixable, "spelling chi goi y");

        // Am: cau sach, tu ky thuat la, URL, cau tieng Viet -> 0 bao loi.
        let clean = check_with(
            "Please deploy kubernetes serde mmap tokio via https://example.com/recieve",
            d,
        );
        assert!(
            clean.is_empty(),
            "khong duoc bao sai tu ky thuat/URL: {clean:?}"
        );
        let vn = check_with("Hôm nay trời đẹp quá.", d);
        assert!(vn.is_empty(), "cau tieng Viet sach khong bi dung: {vn:?}");

        // Bien: limit=0 tra rong; tu dung chinh ta khong co trong bang tra true.
        assert!(d.contains("receive"));
        assert!(d.suggest("recieve", 0).is_empty());
        assert_eq!(d.suggest("receive", 3), Vec::<String>::new());
    }
}
