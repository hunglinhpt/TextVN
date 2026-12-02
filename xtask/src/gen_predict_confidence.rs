// SPDX-License-Identifier: GPL-3.0-or-later
//! PRED-1 — Sinh `core/src/post/predict_confidence_generated.rs` từ tập dev (`corpus/dev/*.txt` +
//! bench văn phòng) để tối ưu `KSR − λ·nhiễu` đạt `precision >= 35%` mà không đụng `corpus/eval/`.

use std::collections::BTreeMap;
use std::fs;

use textvn_core::{Action, Engine, EngineOptions, KeyEvent, Method};

const OUT_PATH: &str = "core/src/post/predict_confidence_generated.rs";
const SPDX_KEY: &str = "SPDX-License-Identifier";
const DEV_VI_PATH: &str = "corpus/dev/vi_office_dev.txt";
const DEV_EN_PATH: &str = "corpus/dev/en_office_dev.txt";

const LAMBDA_NUM: u64 = 1;
const LAMBDA_DEN: u64 = 6;
const MIN_DEV_PRECISION_PCT: f64 = 35.0;
const REJECTION_PENALTY_STEP: u16 = 25;

const SIM_VOWELS: [(&str, &str); 12] = [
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
const SIM_TONE_KEYS: [char; 6] = ['\0', 'f', 's', 'r', 'x', 'j'];

fn telex_keys(word: &str) -> String {
    let mut out = String::new();
    let mut tone = '\0';
    for c in word.chars() {
        if c == 'đ' {
            out.push_str("dd");
            continue;
        }
        let mut hit = false;
        for (set, base) in SIM_VOWELS {
            if let Some(pos) = set.chars().position(|v| v == c) {
                out.push_str(base);
                if pos > 0 {
                    tone = SIM_TONE_KEYS[pos];
                }
                hit = true;
                break;
            }
        }
        if !hit {
            out.push(c);
        }
    }
    if tone != '\0' {
        out.push(tone);
    }
    out
}

fn sim_opts() -> EngineOptions {
    EngineOptions {
        method: Method::Telex,
        enabled: true,
        suggest_vn_complete: true,
        suggest_space_complete: true,
        auto_restore_english: true,
        auto_capitalize: false,
        ..Default::default()
    }
}

fn press_key(e: &mut Engine, doc: &mut Vec<char>, k: &KeyEvent) {
    let out = e.key(k);
    match out.action {
        Action::Replace {
            delete_count,
            ref insert,
        }
        | Action::Restore {
            delete_count,
            ref insert,
        } => {
            let keep = doc.len().saturating_sub(delete_count as usize);
            doc.truncate(keep);
            doc.extend_from_slice(insert);
        }
        Action::Commit { ref insert } => {
            doc.extend_from_slice(insert);
        }
        Action::Pass => {
            if let Some(ch) = k.printable() {
                doc.push(ch);
            }
        }
    }
}

struct DevSentence {
    words: Vec<Vec<KeyEvent>>,
    target: Vec<char>,
    sep_end: Vec<usize>,
}

fn build_dev_sentences(text: &str, is_vi: bool) -> Vec<DevSentence> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let word_keys: Vec<Vec<KeyEvent>> = t
            .split_whitespace()
            .map(|w| {
                let s = if is_vi { telex_keys(w) } else { w.to_string() };
                s.chars().map(KeyEvent::char_down).collect()
            })
            .collect();
        let mut e = Engine::new(EngineOptions {
            suggest_vn_complete: false,
            suggest_space_complete: false,
            ..sim_opts()
        });
        let mut doc = Vec::new();
        let mut sep_end = Vec::new();
        let n = word_keys.len();
        for (i, wk) in word_keys.iter().enumerate() {
            for k in wk {
                press_key(&mut e, &mut doc, k);
            }
            let sep = if i + 1 == n {
                KeyEvent::char_down('\n')
            } else {
                KeyEvent::char_down(' ')
            };
            press_key(&mut e, &mut doc, &sep);
            sep_end.push(doc.len());
        }
        out.push(DevSentence {
            words: word_keys,
            target: doc,
            sep_end,
        });
    }
    out
}

#[derive(Default, Clone, Copy)]
struct EvalStats {
    baseline_keys: u64,
    actual_keys: u64,
    shown: u64,
    good: u64,
    accepts: u64,
}

impl EvalStats {
    fn saved_keys(self) -> u64 {
        self.baseline_keys.saturating_sub(self.actual_keys)
    }
    fn noise(self) -> u64 {
        self.shown.saturating_sub(self.good)
    }
    fn precision_pct(self) -> f64 {
        if self.shown == 0 {
            100.0
        } else {
            self.good as f64 * 100.0 / self.shown as f64
        }
    }
}

fn eval_threshold(vi: &[DevSentence], en: &[DevSentence], threshold: u16) -> EvalStats {
    eval_threshold_with_breakdown(vi, en, threshold, None)
}

#[derive(Default)]
struct BucketStat {
    shown: u64,
    good: u64,
    accepts: u64,
}

fn eval_threshold_with_breakdown(
    vi: &[DevSentence],
    en: &[DevSentence],
    threshold: u16,
    mut buckets: Option<&mut BTreeMap<String, BucketStat>>,
) -> EvalStats {
    let mut st = EvalStats::default();
    let mut e = Engine::new(sim_opts());
    e.set_predict_min_confidence_override(threshold);
    for s in vi.iter().chain(en.iter()) {
        st.baseline_keys += s.words.iter().map(|w| w.len() as u64 + 1).sum::<u64>();
        let mut d: Vec<char> = Vec::new();
        let n = s.words.len();
        let (mut i, mut j) = (0usize, 0usize);
        while i < n {
            if let Some((g, input_opt, score)) = e.peek_confidence_debug() {
                if score >= threshold {
                    st.shown += 1;
                    let mut cand = d.clone();
                    cand.extend(g.chars());
                    let good = cand.len() > d.len() && s.target.starts_with(&cand);
                    let bucket_key = input_opt.map(|inp| {
                        let suf = if inp.suffix_starts_with_space {
                            "sp"
                        } else if inp.suffix_chars <= 1 {
                            "s1"
                        } else {
                            "s2+"
                        };
                        format!(
                            "{:?}|tc={}|{}|p={}|cand1={}|diac={}|val={}",
                            inp.kind,
                            inp.typed_chars.min(4),
                            suf,
                            inp.personal_count.min(2),
                            u8::from(inp.candidate_count == 1),
                            u8::from(inp.has_diacritic),
                            u8::from(inp.typed_is_valid_vn_syllable),
                        )
                    });
                    if let (Some(map), Some(ref key)) = (buckets.as_deref_mut(), bucket_key) {
                        let b = map.entry(key.clone()).or_default();
                        b.shown += 1;
                        if good {
                            b.good += 1;
                        }
                    }
                    if good {
                        st.good += 1;
                        let l = cand.len();
                        let resume = (i..n).find_map(|k| {
                            if s.sep_end[k] - 1 == l {
                                Some((k, s.words[k].len()))
                            } else if s.sep_end[k] == l && k + 1 < n {
                                Some((k + 1, 0))
                            } else {
                                None
                            }
                        });
                        if let Some((ni, nj)) = resume {
                            if let Some(map) = buckets.as_deref_mut() {
                                if let Some(inp) = input_opt {
                                    let suf = if inp.suffix_starts_with_space {
                                        "sp"
                                    } else if inp.suffix_chars <= 1 {
                                        "s1"
                                    } else {
                                        "s2+"
                                    };
                                    let key = format!(
                                        "{:?}|tc={}|{}|p={}|cand1={}|diac={}|val={}",
                                        inp.kind,
                                        inp.typed_chars.min(4),
                                        suf,
                                        inp.personal_count.min(2),
                                        u8::from(inp.candidate_count == 1),
                                        u8::from(inp.has_diacritic),
                                        u8::from(inp.typed_is_valid_vn_syllable),
                                    );
                                    if let Some(b) = map.get_mut(&key) {
                                        b.accepts += 1;
                                    }
                                }
                            }
                            press_key(
                                &mut e,
                                &mut d,
                                &KeyEvent {
                                    vk: textvn_core::keymap::vk::TAB,
                                    ch: '\t' as u32,
                                    key_down: true,
                                    ..KeyEvent::default()
                                },
                            );
                            st.actual_keys += 1;
                            st.accepts += 1;
                            if d != cand {
                                break;
                            }
                            i = ni;
                            j = nj;
                            continue;
                        }
                    }
                }
            }
            let w = &s.words[i];
            if j < w.len() {
                press_key(&mut e, &mut d, &w[j]);
                j += 1;
            } else {
                let sep = if i + 1 == n {
                    KeyEvent::char_down('\n')
                } else {
                    KeyEvent::char_down(' ')
                };
                press_key(&mut e, &mut d, &sep);
                i += 1;
                j = 0;
            }
            st.actual_keys += 1;
        }
    }
    st
}

fn format_generated(threshold: u16, stats: EvalStats) -> String {
    let precision_tenths = (stats.precision_pct() * 10.0).round() as u64;
    format!(
        "// {SPDX_KEY}: GPL-3.0-or-later\n\
         //! PRED-1 — Ngưỡng & trọng số tin cậy cho chữ mờ (ghost text), sinh tự động từ\n\
         //! `cargo xtask gen-predict-confidence` (P0-9 §2 PRED-1, G22 — không hằng số tay rời rạc).\n\
         //!\n\
         //! Nguồn học: chỉ tập `corpus/dev/*.txt` (`eval-leak` cấm tuyệt đối `corpus/eval/`).\n\
         //! Đừng sửa tay tệp này — chạy lại `cargo xtask gen-predict-confidence`.\n\
         \n\
         /// Ngưỡng tin cậy tối thiểu `[0..=1000]` để hiển thị chữ mờ (học từ `corpus/dev/`).\n\
         pub const PREDICT_MIN_CONFIDENCE: u16 = {threshold};\n\
         \n\
         /// Độ phạt cho mỗi điểm `RejectionTable::penalty_for(...)` (RSI-5).\n\
         pub const REJECTION_PENALTY_STEP: u16 = {REJECTION_PENALTY_STEP};\n\
         \n\
         /// Tham số đánh giá dùng lúc sinh `PREDICT_MIN_CONFIDENCE` trên dev (ghi provenance).\n\
         pub const PREDICT_LAMBDA_NUM: u64 = {LAMBDA_NUM};\n\
         pub const PREDICT_LAMBDA_DEN: u64 = {LAMBDA_DEN};\n\
         pub const DEV_TUNED_PRECISION_TENTHS: u64 = {precision_tenths};\n\
         pub const DEV_TUNED_SAVED_KEYS: u64 = {saved};\n\
         pub const DEV_TUNED_NOISE: u64 = {noise};\n",
        saved = stats.saved_keys(),
        noise = stats.noise(),
    )
}

pub fn run(write: bool, report: bool) -> Result<(), String> {
    let root = crate::quality_score::repo_root();
    let vi_text =
        fs::read_to_string(root.join(DEV_VI_PATH)).map_err(|e| format!("{DEV_VI_PATH}: {e}"))?;
    let en_text =
        fs::read_to_string(root.join(DEV_EN_PATH)).map_err(|e| format!("{DEV_EN_PATH}: {e}"))?;
    let vi = build_dev_sentences(&vi_text, true);
    let en = build_dev_sentences(&en_text, false);

    let mut buckets: BTreeMap<String, BucketStat> = BTreeMap::new();
    let baseline = eval_threshold_with_breakdown(&vi, &en, 0, report.then_some(&mut buckets));
    let mut table: BTreeMap<u16, EvalStats> = BTreeMap::new();
    for t in (0..=800u16).step_by(10) {
        let st = eval_threshold(&vi, &en, t);
        table.insert(t, st);
    }

    if report {
        println!(
            "dev baseline (T=0): saved={} accepts={} shown={} good={} noise={} prec={:.1}%",
            baseline.saved_keys(),
            baseline.accepts,
            baseline.shown,
            baseline.good,
            baseline.noise(),
            baseline.precision_pct()
        );
        let mut rows: Vec<(String, BucketStat)> = buckets.into_iter().collect();
        rows.sort_by_key(|a| std::cmp::Reverse(a.1.shown));
        println!("=== DEV BUCKETS (sorted by shown) ===");
        for (k, b) in rows {
            let p = if b.shown == 0 {
                0.0
            } else {
                b.good as f64 * 100.0 / b.shown as f64
            };
            println!(
                "  shown={:>4} good={:>3} acc={:>3} prec={:>5.1}% | {k}",
                b.shown, b.good, b.accepts, p
            );
        }
        for (t, st) in &table {
            let obj = (st.saved_keys() * LAMBDA_DEN) as i64 - (st.noise() * LAMBDA_NUM) as i64;
            println!(
                "  T={t:>3}: saved={:>3} accepts={:>3} shown={:>4} good={:>3} noise={:>4} prec={:>5.1}% obj={obj}",
                st.saved_keys(),
                st.accepts,
                st.shown,
                st.good,
                st.noise(),
                st.precision_pct(),
            );
        }
    }

    let eligible = table.iter().filter(|(_, st)| {
        st.precision_pct() >= MIN_DEV_PRECISION_PCT && st.saved_keys() >= baseline.saved_keys()
    });
    let best = eligible
        .max_by_key(|(t, st)| {
            let obj = (st.saved_keys() * LAMBDA_DEN) as i64 - (st.noise() * LAMBDA_NUM) as i64;
            (obj, st.precision_pct() as i64, *t)
        })
        .or_else(|| {
            table
                .iter()
                .filter(|(_, st)| st.precision_pct() >= MIN_DEV_PRECISION_PCT)
                .max_by_key(|(_, st)| {
                    (st.saved_keys() * LAMBDA_DEN) as i64 - (st.noise() * LAMBDA_NUM) as i64
                })
        })
        .ok_or_else(|| "khong tim thay nguong dat precision >= 35% tren corpus/dev/".to_string())?;

    let generated = format_generated(*best.0, *best.1);
    let out_file = root.join(OUT_PATH);
    if write {
        fs::write(&out_file, generated).map_err(|e| format!("{OUT_PATH}: {e}"))?;
        println!(
            "gen-predict-confidence: PREDICT_MIN_CONFIDENCE={} (dev saved={} accepts={} prec={:.1}% noise={})",
            best.0,
            best.1.saved_keys(),
            best.1.accepts,
            best.1.precision_pct(),
            best.1.noise()
        );
    } else {
        let existing = fs::read_to_string(&out_file).map_err(|e| format!("{OUT_PATH}: {e}"))?;
        let norm = |s: &str| s.replace("\r\n", "\n");
        if norm(&existing) != norm(&generated) {
            return Err(format!(
                "{OUT_PATH} lech voi ket qua gen-predict-confidence — chay `cargo xtask gen-predict-confidence`"
            ));
        }
        println!(
            "check-predict-confidence: OK (PREDICT_MIN_CONFIDENCE={})",
            best.0
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_spdx_header_and_reuse_safe_template() {
        let out = format_generated(530, EvalStats::default());
        assert!(out.starts_with(&format!("// {SPDX_KEY}: GPL-3.0-or-later\n")));
        let tag = format!("{SPDX_KEY}:");
        let lines: Vec<usize> = include_str!("gen_predict_confidence.rs")
            .lines()
            .enumerate()
            .filter_map(|(idx, line)| line.contains(&tag).then_some(idx + 1))
            .collect();
        assert_eq!(lines, vec![1]);
    }
}
